## Capstone Project: Build a URL Shortener API

> **What you'll learn:** how to build and test a complete web service with axum: a `Link` struct with
> serde, an `ApiError` enum that implements `IntoResponse`, shared state of type
> `Arc<Mutex<HashMap<String, Link>>>`, handlers that take `State`, `Json` and `Path` extractors, short
> codes in base62, and tests with `tower::ServiceExt::oneshot`.
>
> **Difficulty:** 🟡 Intermediate

This is the last chapter, and it uses almost everything you have learned. You will build a URL
shortener: a service that stores a long address under a short code, sends the browser to the long
address when the short one is requested, and counts how often that happens. `POST /links` creates a
link, `GET /{id}` redirects to it, and `GET /stats/{id}` returns it with the number of visits. You see
it written with Express first, then rebuilt in Rust with axum, step by step, with tests at the end.

### The Express Version

Here is the whole service as a JavaScript developer writes it. Save it as `server.mjs` (Node treats a
`.mjs` file as an ES module), run `npm install express`, then `node server.mjs`. The Rust version has
the same parts: a store, a code generator, a check of the target, and one function per endpoint.

```js
// JavaScript — the whole service with Express
import express from "express";

const app = express();
app.use(express.json());                // parses a JSON body into req.body
const links = new Map();                // id → { id, target, visits }
let counter = 0;
const isHttpUrl = (text) => /^https?:\/\/[^/]/.test(text);   // "http://" or "https://", then a host
const ALPHABET = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
function encode(number) {              // 0 → "0", 61 → "Z", 62 → "10"
  let code = "";
  do {
    code = ALPHABET[number % 62] + code;
    number = Math.floor(number / 62);
  } while (number > 0);
  return code;
}

app.post("/links", (req, res) => {
  const { target } = req.body ?? {};   // without a JSON body, req.body is undefined in Express 5
  if (typeof target !== "string" || !isHttpUrl(target)) {
    return res.status(400).json({ error: "target must be an http or https URL" });
  }
  const link = { id: encode(counter++), target, visits: 0 };
  links.set(link.id, link);
  res.status(201).json(link);
});

app.get("/:id", (req, res) => {
  const link = links.get(req.params.id);
  if (!link) return res.status(404).json({ error: "no such link" });
  link.visits += 1;
  res.redirect(307, link.target);
});

app.get("/stats/:id", (req, res) => {
  const link = links.get(req.params.id);
  if (!link) return res.status(404).json({ error: "no such link" });
  res.json(link);
});

app.listen(3000, () => console.log("listening on port 3000"));
```

Node runs every handler on one thread, and none of these handlers awaits anything, so `links` and
`counter` are plain variables that nothing can change between two of your lines. `express.json()`
parses the body of a request into `req.body`, and answers `400` by itself when the body is not valid
JSON. `res.redirect(307, link.target)` sends the browser on with the status 307, "Temporary Redirect".

### What You Already Know

| Part of the Rust version | Chapter |
|---|---|
| `Link` and `CreateLink`, with `#[derive(Serialize)]` and `#[derive(Deserialize)]` | [Ch. 5 — Data Structures and Collections](ch05-data-structures-and-collections.md), [Ch. 15.1 — Essential Crates for JavaScript Developers](ch15-1-essential-crates-for-javascript-developers.md) |
| `ApiError`, `Result`, `?`, `thiserror` | [Ch. 6 — Enums and Pattern Matching](ch06-enums-and-pattern-matching.md), [Ch. 9 — Error Handling](ch09-error-handling.md) |
| `Arc<Mutex<HashMap<String, Link>>>` | [Ch. 5 — Data Structures and Collections](ch05-data-structures-and-collections.md), [Ch. 13 — Concurrency](ch13-concurrency.md) |
| `async fn`, `.await`, `#[tokio::main]` | [Ch. 13.1 — Async Programming: Promises vs Futures](ch13-1-promises-vs-futures.md) |
| `#[test]`, `#[tokio::test]`, `#[cfg(test)]` | [Ch. 14.1 — Testing](ch14-1-testing.md) |

***

## Building It in Rust

### Step 1: Create the Project

```bash
$ cargo new url-shortener
$ cd url-shortener
$ cargo add axum
$ cargo add tokio --features full
$ cargo add serde --features derive
$ cargo add serde_json
$ cargo add thiserror
$ cargo add --dev tower --features util
```

`tower` is only needed by the tests, so `--dev` puts it under `[dev-dependencies]`, the counterpart of
`devDependencies` (Chapter 8.1). `cargo add` writes the full current version number of every crate; the
file below shows the same dependencies in the shorter form. `Cargo.lock` pins the exact versions.

```toml
[package]
name = "url-shortener"
version = "0.1.0"
edition = "2024"

[dependencies]
axum = "0.8"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "2"
tokio = { version = "1", features = ["full"] }

[dev-dependencies]
tower = { version = "0.5", features = ["util"] }
```

### Step 2: The Data Model

In Express a link is an object literal; nothing but the code records its shape. In Rust you write the
shape down once, and the compiler checks every place that uses it. The block also defines the error
type — the two things that can go wrong, and how each one becomes an HTTP answer — and `encode`, which
writes the counter in base 62, with the digits `0`–`9`, `a`–`z` and `A`–`Z` as in the Express version.

```rust
// Rust — the data model: links, errors, and short codes
use axum::{http::StatusCode, response::IntoResponse, Json};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize)]
struct Link {
    id: String,
    target: String,
    visits: u64,
}

#[derive(Deserialize)]                 // only what the client sends: the id and the count are ours to set
struct CreateLink {
    target: String,
}

#[derive(Debug, thiserror::Error)]      // Display comes from the #[error] texts (Chapter 9)
enum ApiError {
    #[error("target must be an http or https URL")]
    InvalidUrl,
    #[error("no such link")]
    NotFound,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let status = match self {
            ApiError::InvalidUrl => StatusCode::BAD_REQUEST,
            ApiError::NotFound => StatusCode::NOT_FOUND,
        };
        let body = Json(serde_json::json!({ "error": self.to_string() }));
        (status, body).into_response()      // a status code and a body make one response
    }
}

const ALPHABET: &str = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

fn encode(mut number: usize) -> String {
    let mut digits = Vec::new();
    loop {
        digits.push(ALPHABET.as_bytes()[number % 62] as char);   // the last digit, as a character
        number /= 62;                                            // drop it
        if number == 0 { break; }
    }
    digits.reverse();                      // the digits came out last one first
    digits.into_iter().collect()           // a Vec<char> collected into a String (Chapter 12)
}

fn main() {
    let request: CreateLink = serde_json::from_str(r#"{"target":"https://www.rust-lang.org"}"#).unwrap();
    let link = Link { id: encode(12345), target: request.target, visits: 0 };
    println!("{}", serde_json::to_string(&link).unwrap());
    // {"id":"3d7","target":"https://www.rust-lang.org","visits":0}
    println!("{}", ApiError::InvalidUrl);                            // target must be an http or https URL
    println!("{}", ApiError::NotFound.into_response().status());     // 404 Not Found
}
```

- `Link` is what the store holds and the service sends back; `#[derive(Serialize)]` lets serde turn it
  into JSON. `CreateLink` is what a client may send: only `target`, because the service assigns the
  `id` and starts `visits` at zero. `#[derive(Deserialize)]` lets `serde_json::from_str` parse the
  body: a field the client adds is ignored, a missing `target` makes the parse fail.
- `ApiError` is an enum with one variant per thing that can go wrong (Chapter 6). `thiserror` gives it
  `Display`, so `error.to_string()` is the text of its `#[error]` attribute (Chapter 9).
- `IntoResponse` is axum's trait for "can become an HTTP answer", and a handler may return anything
  that implements it: `Json(value)` serialises to JSON, `(StatusCode, body)` adds the status code, and
  `Result<T, E>` answers with `T` or with the response of an `E` that implements the trait too. So a
  handler returning `Result<Json<Link>, ApiError>` needs no `try`/`catch`: `?` picks the branch.
- `encode` takes the last digit with `number % 62` and removes it with `number /= 62`, so the digits
  come out last one first; `reverse` and `collect` turn them into a `String` (Chapter 12). Three
  characters are enough for 62³ = 238,328 codes.

### Step 3: The Complete Service

Now everything comes together in one file, `src/main.rs`; the explanations below follow its order. The
`mod tests` at the end belongs to Step 4, because `cargo run` never compiles it.

```rust
// Rust — src/main.rs: the complete service, with its tests at the end
use axum::{extract::{Path, State}, http::StatusCode, response::{IntoResponse, Redirect}, routing::{get, post}, Json, Router};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone, Serialize)]
struct Link {
    id: String,
    target: String,
    visits: u64,
}

#[derive(Deserialize)]
struct CreateLink {
    target: String,
}

#[derive(Debug, thiserror::Error)]
enum ApiError {
    #[error("target must be an http or https URL")]
    InvalidUrl,
    #[error("no such link")]
    NotFound,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let status = match self {
            ApiError::InvalidUrl => StatusCode::BAD_REQUEST,
            ApiError::NotFound => StatusCode::NOT_FOUND,
        };
        let body = Json(serde_json::json!({ "error": self.to_string() }));
        (status, body).into_response()
    }
}

const ALPHABET: &str = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

fn encode(mut number: usize) -> String {
    let mut digits = Vec::new();
    loop {
        digits.push(ALPHABET.as_bytes()[number % 62] as char);   // the last digit, as a character
        number /= 62;                                            // drop it
        if number == 0 { break; }
    }
    digits.reverse();                      // the digits came out last one first
    digits.into_iter().collect()           // a Vec<char> collected into a String (Chapter 12)
}

fn validate(target: &str) -> Result<(), ApiError> {
    let after_scheme = target.strip_prefix("https://").or_else(|| target.strip_prefix("http://"));
    match after_scheme {
        Some(rest) if !rest.is_empty() && !rest.starts_with('/') => Ok(()),
        _ => Err(ApiError::InvalidUrl),
    }
}

type Store = Arc<Mutex<HashMap<String, Link>>>;

async fn create_link(State(store): State<Store>, Json(body): Json<CreateLink>) -> Result<(StatusCode, Json<Link>), ApiError> {
    validate(&body.target)?;
    let mut links = store.lock().unwrap();
    let id = encode(links.len());
    let link = Link { id: id.clone(), target: body.target, visits: 0 };
    links.insert(id, link.clone());
    // Ok(Json(link))                        // ❌ not the return type: a Json on its own answers with the status 200
    Ok((StatusCode::CREATED, Json(link)))      // ✅ the status code is part of the answer
}

async fn redirect(State(store): State<Store>, Path(id): Path<String>) -> Result<Redirect, ApiError> {
    let mut links = store.lock().unwrap();
    let link = links.get_mut(&id).ok_or(ApiError::NotFound)?;
    link.visits += 1;
    Ok(Redirect::temporary(&link.target))
}

async fn stats(State(store): State<Store>, Path(id): Path<String>) -> Result<Json<Link>, ApiError> {
    let links = store.lock().unwrap();
    let link = links.get(&id).ok_or(ApiError::NotFound)?;
    Ok(Json(link.clone()))
}

fn app() -> Router {
    let store = Arc::new(Mutex::new(HashMap::new()));
    Router::new()
        .route("/links", post(create_link))
        .route("/{id}", get(redirect))
        .route("/stats/{id}", get(stats))
        .with_state(store)
}

#[tokio::main]
async fn main() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("listening on http://127.0.0.1:3000");
    axum::serve(listener, app()).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;                 // brings `oneshot` into scope

    async fn body_of(response: axum::response::Response) -> String {
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    #[test]
    fn base62_counts_like_a_number_system() {
        assert_eq!(encode(0), "0");
        assert_eq!(encode(61), "Z");
        assert_eq!(encode(62), "10");
        assert_eq!(encode(12345), "3d7");
    }

    #[tokio::test]
    async fn create_redirect_and_stats() {
        let app = app();
        let request = Request::builder()
            .method("POST")
            .uri("/links")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"target":"https://www.rust-lang.org"}"#))
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);
        assert_eq!(body_of(response).await, r#"{"id":"0","target":"https://www.rust-lang.org","visits":0}"#);

        let request = Request::builder().uri("/0").body(Body::empty()).unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::TEMPORARY_REDIRECT);
        assert_eq!(response.headers()["location"], "https://www.rust-lang.org");

        let request = Request::builder().uri("/stats/0").body(Body::empty()).unwrap();
        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(body_of(response).await, r#"{"id":"0","target":"https://www.rust-lang.org","visits":1}"#);
    }

    #[tokio::test]
    async fn errors_carry_a_status_and_a_message() {
        let request = Request::builder().uri("/nope").body(Body::empty()).unwrap();
        let response = app().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert_eq!(body_of(response).await, r#"{"error":"no such link"}"#);

        let request = Request::builder().method("POST").uri("/links").header("content-type", "application/json")
            .body(Body::from(r#"{"target":"not a url"}"#)).unwrap();
        let response = app().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_eq!(body_of(response).await, r#"{"error":"target must be an http or https URL"}"#);
    }
}
```

**The store.** axum may run handlers on several threads at the same time, so a shared map needs the
`Arc<Mutex<T>>` pattern of Chapter 13: `Arc` gives every handler its own handle to the same map, and
`Mutex` lets only one handler in at a time; `type Store = …` is a type alias for the whole type. No
handler `.await`s while it holds the lock, so the ordinary `Mutex` of the standard library is the right
one, and `lock()` is an `Err` only after a handler panicked while holding the lock — hence `unwrap()`.

**The handlers.** The parameters of a handler are *extractors*: each one takes one piece out of the
request. `State(store)` is a clone of the `Arc` the router was given — a clone of an `Arc` is a second
handle, not a copy of the map. `Json(body)` parses the body as `CreateLink`; it must be the last
parameter, because it reads the whole body. `Path(id)` is the `{id}` part of the path. When the body is
unusable, the `Json` extractor answers by itself: `415` when the header `Content-Type: application/json`
is missing, `400` for text that is not valid JSON, and `422` for JSON that does not fit `CreateLink`.

- `validate` is the same small check as `isHttpUrl` in the Express version; a service in production
  would parse the target instead, with `new URL` in Node or the `url` crate in Rust.
- `create_link` calls `validate(&body.target)?`: on failure, `?` returns `ApiError::InvalidUrl` and
  the handler stops. `links.len()` is the number of links so far, and so the next code. The map owns
  its copy of the link and the answer needs another one, hence `link.clone()`. To answer `201` instead
  of `200`, return the pair `(StatusCode::CREATED, Json(link))`.
- `redirect` calls `get_mut`, which lends the link for writing and returns an `Option`; `ok_or` turns
  `None` into `ApiError::NotFound`, and `?` returns that error. `Redirect::temporary` answers with the
  status 307 and the `Location` header, like `res.redirect(307, …)`. axum's other redirects are
  `Redirect::to` with 303 and `Redirect::permanent` with 308. `stats` is its read-only twin: `get`
  lends the link, and `Json` must own what it sends, so the link is cloned out of the map.

**The router and `main`.** `Router::new().route(path, method(handler))` is axum's `app.get` and
`app.post`: `post(create_link)` registers a handler for `POST`, `get(redirect)` one for `GET`. In axum
0.8 a path parameter is written `{id}`: `/{id}` matches `/0`, while `/stats/0` has two path segments
and matches only `/stats/{id}`. `with_state(store)` hands the store to the router, and `app()` is a
function so that every test starts with an empty store. `main` is `async` because `TcpListener::bind`
and `axum::serve` are: `bind` opens port 3000, and `serve` answers requests until you stop it with Ctrl+C.

Start it with `cargo run` (it prints `listening on http://127.0.0.1:3000`), keep it running, and try
the service from a second terminal (headers shortened):

```bash
$ curl -i -X POST http://127.0.0.1:3000/links -H "content-type: application/json" -d '{"target":"https://www.rust-lang.org"}'
HTTP/1.1 201 Created
{"id":"0","target":"https://www.rust-lang.org","visits":0}
$ curl -i http://127.0.0.1:3000/0
HTTP/1.1 307 Temporary Redirect
location: https://www.rust-lang.org
$ curl http://127.0.0.1:3000/stats/0
{"id":"0","target":"https://www.rust-lang.org","visits":1}
```

### Step 4: Tests

The `#[cfg(test)]` module `tests` at the end of `src/main.rs` is compiled only by `cargo test`
(Chapter 14.1); `use super::*` brings in everything from the file above. It holds a unit test for
`encode` and two tests that send requests through the router:

- `tower::ServiceExt::oneshot` takes a router and one request, and gives back the response — without
  opening a port or a network connection. axum is built on `tower`, so a router can be used this way;
  the `use` line brings `oneshot` into scope. `oneshot` takes the router by value, so clone the router
  before each request. The clones share the same store, because only the `Arc` inside is copied.
- `Request::builder()` describes a request the way the options object of `fetch` does: method, path,
  headers, body. `Body::from("…")` is the body of a `POST`; `Body::empty()` is the body of a `GET`.
- `oneshot` is `async`, so these two tests are `#[tokio::test]` instead of `#[test]`. `body_of` reads a
  response body with `axum::body::to_bytes` (its second argument is the maximum number of bytes to
  read) and turns it into a `String`, so `assert_eq!` can compare it with the JSON.

```bash
$ cargo test
running 3 tests
test tests::base62_counts_like_a_number_system ... ok
test tests::create_redirect_and_stats ... ok
test tests::errors_carry_a_status_and_a_message ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

***

## Where to Go From Here

The finished project is the layout of Chapter 2 with a single source file: `Cargo.toml`, `Cargo.lock`
and `src/main.rs`. The service is small on purpose. Ideas to take it further:

- **Keep the links when the service stops.** Give `Link` a `#[derive(Deserialize)]` too, write the map
  with `serde_json::to_string_pretty` when the service stops, and read it back with `serde_json::from_str`.
- **Let clients choose a code.** Make `id` an `Option<String>` in `CreateLink` (Chapter 6), and add a
  variant `ApiError::Taken` that answers with the status 409.
- **Add `DELETE /links/{id}`** with `axum::routing::delete`. Then `links.len()` is no longer a safe
  source of new codes, because a deleted link lowers it; keep your own counter instead.
- **Add middleware, a database or a front end.** A `tower` layer (`Router::layer`) is what Express
  calls middleware; a database can replace the `HashMap`; a front end in WebAssembly (Chapter 14) can call the API.

You started this book with `console.log("Hello, world!")` and you end it with a tested web service.
Model the data, define the errors, share the state, test through the router: the same four steps are
how you start your next service.

> 📌 **See also**: [Ch. 15 — Migration Patterns and Case Studies](ch15-migration-patterns-and-case-studies.md) rewrites an Express route as an axum handler, and [Ch. 15.1 — Essential Crates for JavaScript Developers](ch15-1-essential-crates-for-javascript-developers.md) goes deeper into serde and axum. The axum documentation, with many more examples, is at https://docs.rs/axum.

***
