## Capstone Project: Build a URL Shortener API

> **What you'll learn:** how to build and test a complete web service with axum: a `Link` struct with
> serde, an `ApiError` enum that implements `IntoResponse`, shared state of type
> `Arc<Mutex<HashMap<String, Link>>>`, handlers that take `State`, `Json` and `Path` extractors, short
> codes in base62, and tests with `tower::ServiceExt::oneshot`.
>
> **Difficulty:** 🟡 Intermediate

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **URL shortener**: a program that keeps running. You give it a long address, and it gives back a short code of only a few characters; when somebody asks for that short code later, it sends them to the long address and notes down that somebody came.
> - **Web service**: a program that keeps running and gives an answer to every request it is sent. The side that sends the requests (a browser, for example) is the **client**, the side that answers is the **server**; a web service is the kind of program that runs on the server.
> - **Request / response**: the message a client sends to a server, and the message the server sends back. The rules both sides write by are called **HTTP**; every response, for example, starts with a status code.
> - **API**: the few "ways in" that a program leaves open to others, each one called an **endpoint**. The service of this chapter has three endpoints: create a link, redirect, and statistics.
> - **Route**: a rule that says "requests like this one go to that handler". All the routes together make up a table of who does what, and the thing that manages that table is the **router**.
> - **Handler**: the function that answers the requests of one endpoint.
> - **Status code**: a three-digit number at the start of a response that tells the result at a glance: `200` is "fine", `201` is "created", `404` is "not found".
> - **Redirect**: the server does not send the content itself; it only answers "what you want is at another address", and the client goes there by itself.
> - **JSON**: a general text format for data, easy to read for people and for programs, for example `{"id":"0","visits":3}`.
> - **axum**: a crate (package) of Rust, made for writing web services.
> - **Struct**: a type you define yourself that packs a few related pieces of data together. This chapter uses `Link` for one link.
> - **Enum**: a box with "one out of many": a value can only be one of the cases that are listed. This chapter uses `ApiError` to list what can go wrong.
> - **trait**: a list of abilities that says "what can be done". `IntoResponse` is a trait of axum that means "can become an HTTP response".
> - **serde**: a crate of Rust that converts between structs and JSON, in both directions.
> - **Shared state**: the data that all handlers share; here the **store** that holds the links. `Arc` lets several threads share one thing, and `Mutex` is a room that only one person can be in at a time.
> - **Extractor**: something written in the parameter list of a handler. When axum sees it, it takes the matching piece out of the request and fills it in.
> - **base62**: base sixty-two, a way of writing numbers with 62 characters (`0`–`9`, `a`–`z`, `A`–`Z`); here it is used to generate the short codes.
> - **Test**: a small program that checks automatically whether code does the right thing. `tower::ServiceExt::oneshot` is the tool a test uses to "hand one request straight to the router".

This chapter is the big summary of the whole book, and it uses almost everything you have learned. You
will build a URL shortener: a service that stores a long address under a short code, sends the browser
to the long address when the short one is requested, and counts how often that happens. `POST /links`
creates a link, `GET /{id}` redirects to it, and `GET /stats/{id}` returns it with the number of
visits. You see it written with Express first, then rebuilt in Rust with axum, step by step, with tests
at the end.

### The Express Version

> **📖 Glossary** (the JavaScript used in this section)
> - **Express**: a very common JavaScript package for writing web services. It runs on **Node.js**, the program that lets JavaScript run without a browser; Node.js is often used for the server side.
> - **ES module**: a way of writing a JavaScript file in which `import` brings in other packages. A file whose name ends in `.mjs` is treated as an ES module by Node.
> - **Method**: the word in a request that says "what I want to do". `GET` is "show me something", `POST` is "here is something for you to take".
> - **Path**: the part of a request that says "which one", for example `/stats/0` in the address `http://127.0.0.1:3000/stats/0`.
> - **Header / body**: the envelope and the letter of a request. The headers carry the notes (which format the body is in, for example), and the body is the data that goes along. A response has an envelope of its own, called **response headers**.
> - **Port**: a number like a house number on a computer. A service waits on a port, and a client connects only when it finds the right one. `127.0.0.1` is a special address that means "this very computer".
> - **Listen**: a service waits on a port for others to connect; that is called listening.

First, an analogy.

> **💡 Analogy**
> Think of a web service as the front desk of a restaurant. A guest (the client, a browser for example) hands in an order (a request): on it are what they want done (the method) and which thing they want (the path, `/links` for example). The front desk has a table of who does what (the table the router manages), and by "method plus path" it passes the order to the right member of staff (the handler). The member of staff does the work and hands back something (the response) with a three-digit receipt number on it (the status code): `200` means "done, here you are", `404` means "we have no such thing". Sometimes the front desk hands nothing back and only writes on the receipt, "what you want is at our branch in the next street" (the `Location` response header); the guest goes there on their own, and that is called a redirect.
>
> In program terms: the order is the request; the table of who does what is the table the router manages, and each line of it is a route; the members of staff are the handlers; what is handed back is the response; the receipt number is the status code; "at our branch in the next street" is the `Location` response header of a redirect response.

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

> **📖 Glossary**
> - **Data model**: the types a program uses to represent a thing, for example "which pieces of data a link has".
> - **Object literal**: an object written out on the spot in JavaScript, like `{ id: "0", visits: 0 }`: the contents are written directly between the braces.
> - **Serialize / deserialize**: packing data into text (JSON here) so that it can be sent and saved; and unpacking that text back into data.
> - **`#[derive(…)]` (derive macro)**: an attribute written above a type that means "compiler, please write this part of the code for me".
> - **`cargo add`**: the command that adds a dependency to `Cargo.toml`.
> - **features**: the parts of a crate that can be switched on separately. `--features derive` and `--features util` switch on only the one called `derive` or `util`; `--features full` switches on the one tokio calls `full`, and it means "all the features of tokio".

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

> **💡 Analogy**
> A short code is like the number ticket you get when you queue, only the "number" on it is not written with ten symbols but with sixty-two. In decimal, one digit first counts 0 to 9, and when all of them are used it carries one place over; in base 62, one digit first counts 0 to 9, then a to z, then A to Z, and only when all sixty-two are used does it carry over. So the ticket of number 61 is written `Z`, and the ticket of number 62 is written `10`.
>
> In program terms: the number ticket is the short code that `encode` works out; each digit is picked from `ALPHABET` with `number % 62`; and dropping the digit that is done, so that the next higher place is next, is `number /= 62`.

To see it run first: delete everything that is in `src/main.rs`, paste in the whole block below, and run
`cargo run`. The results printed by the three `println!` lines in `main` at the end are in the comments.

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
    // {"id":"3d7","target":"https://www.rust-lang.org","visits":0} (printed by the line above)
    println!("{}", ApiError::InvalidUrl);                            // target must be an http or https URL (printed by the line above)
    println!("{}", ApiError::NotFound.into_response().status());     // 404 Not Found (printed by the line above)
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

### Decoding: Turning a Code Back into a Number

`encode` writes a number as a short code. The other way round, reading a short code back into a number,
is called **decoding**. It is like reading a number of several digits: seeing `10`, you read the 1 first
and keep 1 in mind; then you read the 0, multiply the number in your mind by the base (62 here) and add
the 0, which gives 62. Decoding also helps you to check a short code: when somebody visits an address
like `/a-`, the short code is whatever the client typed, and it still reaches the handler; read it once
with `decode`, and you know whether it contains a character that should not be there (the second idea
under "Where to Go From Here" at the end of the chapter makes use of this). The JavaScript version first.

```js
// JavaScript — turning a short code back into a number
const ALPHABET = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";   // the same alphabet as in server.mjs; written again so this snippet runs on its own

function decode(code) {
  let number = 0;
  for (const ch of code) {                  // one character at a time
    number = number * 62 + ALPHABET.indexOf(ch);
  }
  return number;
}

for (const code of ["0", "Z", "10", "3d7", "1000"]) {
  console.log(code, "→", decode(code));
}
console.log(decode("a-"));                   // 619 — "-" is not in the alphabet, but there is no error: the answer is silently wrong
```

The line that matters is `number = number * 62 + ALPHABET.indexOf(ch)`, and the trap is in the last
line: `indexOf` returns `-1` for a character it cannot find, so `decode("a-")` quietly gives a wrong
number (10 × 62 − 1 = 619) instead of an error.

The Rust version differs in one place only, the "character not found" case: it does not give `-1`, it
says "none" plainly. The block below does not need axum, so it also runs when you paste it into the Rust
Playground (introduced in the Introduction).

```rust
// Rust — turning a short code back into a number
const ALPHABET: &str = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

fn decode(code: &str) -> Option<usize> {
    let mut number = 0;
    for ch in code.chars() {                      // one character at a time
        let digit = ALPHABET.find(ch)?;           // the character is not in the alphabet: find gives None, and ? hands the None back (Chapter 6.1)
        number = number * 62 + digit;
    }
    Some(number)
}

fn main() {
    for code in ["0", "Z", "10", "3d7", "1000"] {
        println!("{code} → {:?}", decode(code));  // prints the following five lines, one after the other
    }
    // 0 → Some(0)
    // Z → Some(61)
    // 10 → Some(62)
    // 3d7 → Some(12345)
    // 1000 → Some(238328)
    println!("{:?}", decode("a-"));               // None
}
```

Compare the two versions:

- JavaScript's `indexOf` gives `-1` when it finds nothing, and the calculation after it simply goes on;
  Rust's `find` gives `None` (the `Option` of Chapter 6), and `?` makes the function return `None` at
  once (Chapter 6.1). That is why the return type of `decode` is `Option<usize>`: a caller that gets
  `None` cannot go on calculating with it as if it were a number.
- `Some(0)` and `None` are what `{:?}` prints (Chapter 3). To take the number out, use `match` or
  `if let` (Chapter 6).
- The five numbers also answer "how many short codes are there of each length": one-character codes run
  from `0` to `Z`, 62 in all; `10` is the first two-character code (number 62); `1000` is the first
  four-character code, number 62³ = 238,328. So there are 238,328 codes of up to three characters, the
  same count as in Step 2.
- `number * 62` overflows when the short code is very long (Chapter 3: in a debug build the program
  panics). To be on the safe side, first change `let mut number = 0;` to `let mut number = 0usize;`,
  then replace that line with `number = number.checked_mul(62)?.checked_add(digit)?;`: when the number
  does not fit, they give `None`, and `?` hands it out as before. (The `usize` has to be written out
  first because `number` has not been in any calculation yet: the compiler does not know which kind of
  integer it is, and so it cannot find the method `checked_mul`.)

### Step 3: The Complete Service

> **📖 Glossary**
> - **`Router`**: the thing in axum that manages the table of who does what; it remembers which path goes with which handler.
> - **Header**: a note that goes along with a request, one per line. For example, `Content-Type: application/json` means "the body is in JSON format".
> - **curl**: a command-line tool that sends requests to a server from the terminal.

> **💡 Analogy**
> The whole service has only one register. It records the long address and the number of visits of each short code, and every member of staff has to look in it and write in it. So that two people never scribble on the same line at the same time, the register sits in a room that only one person can be in at a time (the `Mutex`): you take the key on the way in and give it back on the way out. Every member of staff holds a handle that points to this room (an `Arc`), and they all point at the same room and the same register.
>
> In program terms: the register is the `HashMap<String, Link>` in the store; the room is the `Mutex`; the handle is the `Arc`; `store.lock().unwrap()` is taking the key and going in; and when the handler is done, the key goes back by itself.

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
A way to remember them: `415` is "the order is not in a format we accept", `400` is "the format is
right, but it is written so messily that it cannot be read", and `422` is "we can read it, but it does
not fit our form (a required field is missing, for example)".

- `validate` is the same small check as `isHttpUrl` in the Express version; a service in production
  would parse the target instead, with `new URL` in Node or the `url` crate in Rust.
- `create_link` calls `validate(&body.target)?`: on failure, `?` returns `ApiError::InvalidUrl` and
  the handler stops. `links.len()` is the number of links so far, and so the next code. The map owns
  its copy of the link and the answer needs another one, hence `link.clone()`. To answer `201` instead
  of `200`, return the pair `(StatusCode::CREATED, Json(link))`.
- `redirect` calls `get_mut`, which borrows the link for writing and returns an `Option`; `ok_or` turns
  `None` into `ApiError::NotFound`, and `?` returns that error. `Redirect::temporary` answers with the
  status 307 and the `Location` header, like `res.redirect(307, …)`. axum's other redirects are
  `Redirect::to` with 303 and `Redirect::permanent` with 308. `stats` is its read-only twin: `get`
  borrows the link, and `Json` must own what it sends, so the link is cloned out of the map.

**The router and `main`.** `Router::new().route(path, method(handler))` is axum's `app.get` and
`app.post`: `post(create_link)` registers a handler for `POST`, `get(redirect)` one for `GET`. In axum
0.8 a path parameter is written `{id}`: `/{id}` matches `/0`, while `/stats/0` has two path segments
and matches only `/stats/{id}`. `with_state(store)` hands the store to the router, and `app()` is a
function so that every test starts with an empty store. `main` is `async` because `TcpListener::bind`
and `axum::serve` are: `bind` opens port 3000, and `serve` answers requests until you stop it with Ctrl+C.

The first time you do this project, this is the order in which the four steps fit together:

1. The eight commands of Step 1: create the project, go into its folder, add the dependencies.
2. Delete everything that is in `src/main.rs` and paste in the whole block above. Note that the block
   of Step 2 is a demo on its own, with a `fn main` of its own; this block is the complete
   `src/main.rs`, and the two cannot go into one file together.
3. Run `cargo run`. The first time, all the dependencies have to be compiled, which takes a while; when
   it is done, it prints `listening on …`, and then the cursor stays where it is and the command prompt
   does not come back. That is not a crash: the service is waiting for requests.
4. Open a second terminal window to send requests. `curl` does not have to run in the project folder;
   only the `cargo` commands do.
5. Go back to the first window and press Ctrl+C; only then does the service stop and the command prompt
   come back. From now on, every time you change the code, stop the old service like this first, then
   run `cargo run` again.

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

A few options of `curl`: `-i` makes it print the response headers too, `-X POST` says to use the `POST`
method, `-H` adds a request header, and what follows `-d` is the request body. The three requests, one
after the other: create a link, and get `201`; visit `/0`, and get `307` with the long address; ask for
`/stats/0`, and the number of visits has become 1.

### Adding One More Endpoint: The Most-Visited Links

All three endpoints work, so add a fourth one for practice: `GET /top` answers with the three
most-visited links. It differs from the first three in two ways: the answer is a list, and it has to be
sorted first.

> **💡 Analogy**
> The boss wants to look at the register and have the three most-visited entries ranked. A member of staff goes into the room that only one person can be in at a time, copies every line of the register onto a sheet of paper of their own, and comes out at once to give back the key. The ranking is done at their own desk, not while they keep the room occupied.
>
> In program terms: the list copied onto the paper is a `Vec` of copies of the links; going into the room and giving back the key are `lock()` and releasing the lock; ranking at one's own desk is `sort_by`.

The Express version first: add the lines below to `server.mjs`. Where you put them matters: they go
before the `app.get("/:id", …)` part. Express looks through the routes in the order they were
registered, and when `/:id` comes first, `/top` is treated as a short code and gets a `404`.

```js
// JavaScript — one more endpoint: the three most-visited links
app.get("/top", (req, res) => {
  const top = [...links.values()]            // spread all the links of the map into an array
    .sort((a, b) => b.visits - a.visits)     // the most-visited first
    .slice(0, 3);                            // only the first three
  res.json(top);                             // answers with a JSON array and the status 200
});
```

Three steps in a chain: the spread syntax copies all the links of the map into an array, the comparator
`b.visits - a.visits` puts the most-visited first (a positive result moves `a` behind `b`), and
`res.json(top)` sends the array as JSON — with visit counts of 5, 2 and 9, that is
`[{"id":"2",…},{"id":"0",…},{"id":"1",…}]`.

The Rust version writes the same three steps into one handler. The block below runs on its own: `main`
first puts three links into the map, then calls the handler directly to see what it answers.

```rust
// Rust — one more handler: the three most-visited links
use axum::{extract::State, Json};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone, Serialize)]
struct Link {
    id: String,
    target: String,
    visits: u64,
}

type Store = Arc<Mutex<HashMap<String, Link>>>;

async fn top(State(store): State<Store>) -> Json<Vec<Link>> {
    let mut all: Vec<Link> = store.lock().unwrap().values().cloned().collect();   // lock, and copy every link once; the lock is released at the end of this line
    all.sort_by(|a, b| b.visits.cmp(&a.visits));                                 // the most-visited first
    // all.sort_by(|a, b| b.visits - a.visits);                                  // ❌ error[E0308]: mismatched types (copying the JavaScript line does not compile: expected `Ordering`, found `u64`)
    all.truncate(3);                                                             // only the first three
    Json(all)
}

#[tokio::main]
async fn main() {
    let mut links = HashMap::new();
    for (id, target, visits) in [
        ("0", "https://www.rust-lang.org", 5),
        ("1", "https://docs.rs", 2),
        ("2", "https://crates.io", 9),
    ] {
        links.insert(id.to_string(), Link { id: id.to_string(), target: target.to_string(), visits });
    }
    let Json(list) = top(State(Arc::new(Mutex::new(links)))).await;              // a handler is an ordinary async function, so it can be called directly without starting the service; the Json(list) on the left takes the result out of its wrapper
    println!("{}", serde_json::to_string(&list).unwrap());
    // [{"id":"2","target":"https://crates.io","visits":9},{"id":"0","target":"https://www.rust-lang.org","visits":5},{"id":"1","target":"https://docs.rs","visits":2}] (printed by the line above)
}
```

Compare the two versions:

- `[...links.values()]` corresponds to `values().cloned().collect()`. Rust's `values()` hands out one
  link at a time, and `collect` gathers them into a `Vec` (Chapter 12). The links in the map belong to
  the map and cannot be moved out, so `cloned()` first makes a copy of each. The guard (Chapter 13) is
  not given to any variable: as soon as the line ends it is dropped, and the lock is released.
- `.sort((a, b) => …)` corresponds to `sort_by`. A JavaScript comparator returns "the sign of a
  number"; Rust's `sort_by` wants an `Ordering`, which is the three outcomes of comparing: `Less`,
  `Equal` and `Greater`. The `cmp` method that numbers come with gives exactly one of these three, hence
  `b.visits.cmp(&a.visits)` (mentioned in Chapter 12).
- `.slice(0, 3)` corresponds to `truncate(3)`: everything from the fourth element on is dropped.
- `Json<Vec<Link>>` becomes a JSON array, in the same format as what `res.json(top)` sends.

It takes two changes to connect it to the service: copy only the one function `top` into `src/main.rs`
(after `stats`; your file already has `Link` and `Store`), and add the line `.route("/top", get(top))`
to `app()` (axum does not look at the order of registration: `/top`, a route that matches the path
exactly, takes precedence over the route with the parameter `/{id}`, so it does not matter where the
line goes). Run `cargo run`
again, create two links the way you did before (with the targets `https://www.rust-lang.org` and
`https://docs.rs`), visit `/0` twice and `/1` once, and then:

```bash
$ curl http://127.0.0.1:3000/top
[{"id":"0","target":"https://www.rust-lang.org","visits":2},{"id":"1","target":"https://docs.rs","visits":1}]
```

The one visited twice is indeed the first. When the map holds fewer than three links, `truncate` drops
nothing, and the answer has as many links as there are.

### Step 4: Tests

> **📖 Glossary**
> - **Unit test**: a test that checks one small function, here for example whether `encode` calculates correctly.
> - **`oneshot`**: a method that tower provides; the name means "do it once": hand one request to the service and get the response back, without opening a port and without the network.

> **💡 Analogy**
> To find out whether the table of who does what at the front desk works, you do not have to open the restaurant for real. Hand a written order straight to the front desk and see what it gives back; that is enough. Does every try need a new table? No. The table can be photocopied, and behind the photocopy there is still the same register.
>
> In program terms: not opening the restaurant is not opening a port and not connecting to the network; the order handed over is a request built by `Request::builder()`; what comes back is the response; photocopying the table is `app.clone()`; and it is "still the same register", because cloning the router only copies the `Arc` inside it.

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

Every test is followed by `ok`, and the `3 passed` of the last line means that all three passed. The
order of the three names may differ from one run to the next; do not mind it.

***

### Common Mistakes

The code of this chapter is long, and its error messages look scarier than those of the chapters before.
When something does not run, check it against the three cases below first.

**Mistake 1: the code of Step 2 and of Step 3 pasted into one file.** Each of the two blocks has a `fn
main` of its own, and each defines names such as `Link` and `encode`. Paste them together and run
`cargo run`, and you get 11 errors at once; the last one looks like this:

```text
error[E0428]: the name `main` is defined multiple times
   --> src/main.rs:150:7
    |
 49 | fn main() {
    | --------- previous definition of the value `main` here
...
150 | async fn main() {
    |       ^^^^^^^^^ `main` redefined here
    |
    = note: `main` must be defined only once in the value namespace of this module

error: could not compile `url-shortener` (bin "url-shortener") due to 11 previous errors
```

The line numbers are those of the two blocks stuck together end to end with no blank line in between;
yours may be one or two lines off, which does not matter. Look at two things only: the `E0428` of the
first line, which means "a name is defined twice", and the two annotations marked by the dashes and the
arrow, which say "the previous definition is here" and "it is defined a second time here". The other 10
errors all say the same thing, only with other names such as `ALPHABET`, `encode` and `Link`; five of
them have the code `E0252`, which says that the `use` lines of the two blocks bring in the same name
twice. So there is no line to fix: go back to item 2 of the list above that puts the four steps
together, and leave only the whole block of Step 3 in `src/main.rs`.

**Mistake 2: `Json` is not the last parameter.** Swap the two parameters of `create_link`, and the
compiler reports:

```text
error[E0277]: the trait bound `fn(Json<CreateLink>, State<Arc<_>>) -> _ {create_link}: Handler<_, _>` is not satisfied
   --> src/main.rs:87:31
    |
 87 |         .route("/links", post(create_link))
    |                          ---- ^^^^^^^^^^^ the trait `Handler<_, _>` is not implemented for fn item `fn(Json<CreateLink>, State<Arc<Mutex<_>>>) -> _ {create_link}`
    |                          |
    |                          required by a bound introduced by this call
    |
    = note: Consider using `#[axum::debug_handler]` to improve the error message
```

This text is hard to read, so look at two things only. The arrow points at `create_link`, and that is
where the problem is: `Handler` is axum's list of abilities for "a function that can serve as a
handler", and the sentence says that `create_link` does not qualify right now. The error also prints
the parameter list of the function, `fn(Json<CreateLink>, State<Arc<_>>)`, with `Json` in front. The
reason was explained above: `Json` has to read the whole request body, so it must be the last
parameter. Swap the two parameters back, and all is well.

The `#[axum::debug_handler]` that the last line suggests really helps too, but first run
`cargo add axum --features macros` to switch on the `macros` feature of axum, and then write that
attribute on a line of its own right above `create_link`. Now the first of the errors says it plainly:
`` `Json<_>` consumes the request body and thus must be the last argument to the handler function ``
(`Json` uses up the request body, so it must be the last parameter of the handler).

**Mistake 3: the previous service is still running, and you run it again.** The service in the first
terminal window is still running, and in a second window you `cargo run` once more; the program crashes
(panics) as soon as it starts:

```text
thread 'main' (13112) panicked at src/main.rs:95:74:
called `Result::unwrap()` on an `Err` value: Os { code: 10048, kind: AddrInUse, message: "Only one usage of each socket address (protocol/network address/port) is normally permitted." }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

Two services cannot listen on the same port at the same time: `bind` fails, and the `unwrap()` after it
stops the program. The line number depends on your file; the number in parentheses after `'main'` is
the id of the thread, different on every run (some Rust versions do not print it); the number after
`code` and the system message in quotes depend on your system (above is the Windows wording). What you
should recognize is the `AddrInUse` in the middle (the address is already in use). Go back to the first
window, stop the old service with Ctrl+C, and run it again.

***

## Try It Yourself

Building the project by following the book is the first pass. You really learn it in the second pass:
change one part, and see whether the tests and `curl` still give what you expected. The three tasks
below go from easy to hard, and they only give hints, no answers. After each change do two things:
`cargo test` still shows its 3 `ok`, and after `cargo run` you try the new behaviour with `curl`. The
two bigger changes (saving to a file, deleting short links) are in the next chapter.

### Task 1: Add an Overview Endpoint

**What you should get**: a new endpoint `GET /stats` answers with an overview: `links` is the total
number of links, and `visits` is the number of visits of all the links added up. For example, after
creating two links with 3 visits in total, it answers `{"links":2,"visits":3}`.

**Hints**:

1. Try it first: as things are, a request to `/stats` lands in the `/{id}` route, is treated as the
   short code `stats`, and gets `404` with `{"error":"no such link"}`. Try again once you are done; the
   answer should have changed.
2. There is no need to define a struct for it. The `serde_json::json!({ "error": … })` of the error
   responses is the way to "write out a JSON object on the spot"; wrap it in `Json(…)` as usual, and
   give the handler the return type `Json<serde_json::Value>`; `Value` means "any JSON value".
3. The total number is `links.len()`. You can add up the visits with a `for` loop, or with the iterators
   of Chapter 12: `values()` hands out the links one by one, `map` takes the `visits` of each, and `sum`
   adds them up. As in Chapter 12, write the type after the `let` (`let visits: u64 = …;`), otherwise
   `sum` does not know which kind of number to add up to.
4. Do not forget to register it in `app()`: `.route("/stats", get(summary))` (name the handler as you
   like). It can exist together with `/stats/{id}`; the route that matches the path exactly takes
   precedence.

**How to check**: `curl http://127.0.0.1:3000/stats`.

### Task 2: Read the Port from a Command-Line Argument

**What you should get**: `cargo run` still listens on port 3000; `cargo run -- 3001` listens on port
3001 and prints `listening on http://127.0.0.1:3001`. When the argument is not a port number (with
`cargo run -- abc`, for example), it prints a message you can understand and then exits normally,
without a panic.

**Hints**:

1. Chapter 2 used `std::env::args().nth(1)` to read the first argument; it gives an `Option<String>`:
   `None` when there is no argument.
2. To turn the text into a number, use `parse::<u16>()`, the `parse` you know from Chapter 11; it gives
   a `Result`. The port is a `u16`, because 65535 is the largest port.
3. A `Result` sits inside an `Option`, and "no argument" and "an argument that is not a number" have to
   be told apart: one nested `match` is enough (Chapter 6).
4. The address to listen on is no longer a hard-coded string; build it with `format!` instead, and the
   line that prints has to change with it.
5. The `--` in `cargo run -- 3001` tells Cargo that what follows, the `3001`, is for the program, not
   for Cargo (Chapter 2).

**How to check**: run `cargo run`, `cargo run -- 3001` and `cargo run -- abc` once each. After the port
changes, the address in your `curl` commands has to change with it.

### Task 3: Do Not Create the Same Link Twice

**What you should get**: when the target that `POST /links` receives is already in the map, no new link
is created; the link that exists is sent back to the client instead. The status code changes with it:
`201` for a newly created link, `200` for "it was already there" (`StatusCode::OK`).

**Hints**:

1. In `create_link`, look in the map first, before the short code is generated. The `find` of Chapter 12
   fits exactly: `links.values().find(|link| link.target == body.target)` gives `Some(…)` when it finds
   one and `None` when it does not.
2. The link that was found is borrowed from the map (Chapter 7), and the copy in the map cannot be moved
   out, so make a copy of it before sending it to the client.
3. When you find one, `return` early; the code below that generates the short code can stay as it is.
4. The original 3 tests should still pass. One more thing to think about: how can you send the same
   `POST` one more time in `create_redirect_and_stats` and check that the second answer is `200`? (More
   about writing tests is in the next chapter.)

**How to check**: send the same `curl -i -X POST …` command twice in a row: the first answer is `201`,
the second is `200`, and both have the same `"id"`. Then send a target the service has not seen before:
`201` again, and the short code is `1`.

When you have done these three, go on to the ideas of the next section.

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
[Ch. 17.1 — Capstone Project, Continued: Save to a File, Delete Short Links and More Tests](ch17-1-capstone-next-steps.md)
adds saving to a file, deleting short links and more tests to this service.

***
