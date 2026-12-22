## Essential Crates for JavaScript Developers

> **What you'll learn:** which crates do the work of the npm packages you use every day; how to read and
> write JSON with `serde` and `serde_json` (`#[derive(Serialize, Deserialize)]`, `serde_json::from_str`,
> `to_string_pretty`, `#[serde(rename_all)]`, `Option` for optional fields, `#[serde(tag = "kind")]`); how
> to make an HTTP request with `reqwest` and start a server with `axum`.
>
> **Difficulty:** 🟡 Intermediate

You know the language now, but not yet its ecosystem: which crate replaces `axios`, which one replaces
`express`? This chapter gives you the map, then covers JSON and HTTP, the two things most programs do.

### A Crate Map for npm Users

Some of what npm gives you is built into Rust and cargo; for the rest there is usually one crate that
most people use. These are the ones you are most likely to reach for:

| In JavaScript you use | In Rust you use |
|---|---|
| `fetch` (built in), axios | `reqwest` — an HTTP client |
| Express | `axum` — an HTTP server with routes |
| `JSON.parse`, `JSON.stringify` (built in) | `serde` with `serde_json` — JSON checked against your types |
| zod | `serde` — the struct is the schema; data that does not fit it is an `Err` |
| lodash | iterator methods of the standard library (Chapter 12); `itertools` for a few extras |
| `Date` (built in), date-fns, dayjs | `chrono` or `time` |
| commander, yargs | `clap` (Chapter 2) |
| Jest, Vitest | `cargo test`, built into cargo (Chapter 14.1) |
| uuid | `uuid` |
| the event loop (built in) | `tokio`, the async runtime (Chapter 13.1) |
| `throw` and error classes | `thiserror` and `anyhow` (Chapter 9) |
| `console.log` (built in), pino, winston | `tracing` — structured logging |
| `RegExp` (built in) | `regex` |
| `Math.random` (built in) | `rand` |

Crates are published on https://crates.io and documented on https://docs.rs; Chapter 8.1 shows how to
add one with `cargo add`. The rest of this chapter covers `serde`, `reqwest` and `axum`.

***

## Serde Deep Dive: JSON for JavaScript Developers

In JavaScript, JSON has no connection to your types: `JSON.parse` gives you an object, and an interface
or an `as` cast is only a promise. In Rust the struct decides what a read accepts and what a write produces.
`serde` turns a struct or an enum into data and back, `serde_json` speaks JSON, and the `derive` feature
switches on `#[derive(Serialize, Deserialize)]`. Make a project and add the crates this chapter needs:

```bash
$ cargo new crates-demo
$ cd crates-demo
$ cargo add serde --features derive
$ cargo add serde_json
$ cargo add tokio --features full
$ cargo add reqwest --features json,query
$ cargo add axum
```

### A Struct Instead of an Interface

```ts
// TypeScript — an interface describes the shape; JSON.parse does not check it
interface User {
  id: number;
  fullName: string;
  email?: string;            // optional: the key may be missing
  tags?: string[];           // optional too: missing, or an array of strings
  isActive: boolean;
}
const text = '{"id": 7, "fullName": "Ada Lovelace", "isActive": true}';
const user = JSON.parse(text) as User;       // `as` is a promise to the compiler, not a check
console.log(user.fullName);                  // Ada Lovelace
console.log(user.email, user.tags);          // undefined undefined
console.log(JSON.stringify(user));           // {"id":7,"fullName":"Ada Lovelace","isActive":true}
console.log(JSON.stringify(user, null, 2));  // the same data, indented by two spaces
```

```rust
// Rust — the struct is the schema: serde reads the JSON into it and writes it back
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]           // Serialize: struct → JSON; Deserialize: JSON → struct
#[serde(rename_all = "camelCase")]          // full_name and is_active become fullName and isActive
struct User {
    id: u32,
    full_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]   // None: leave the key out, like an undefined property
    email: Option<String>,                              // key missing or null: None
    #[serde(default)]                         // key missing: an empty Vec, like a default of []
    tags: Vec<String>,
    is_active: bool,
}

fn main() -> Result<(), serde_json::Error> {
    let text = r#"{"id": 7, "fullName": "Ada Lovelace", "isActive": true}"#;
    let user: User = serde_json::from_str(text)?;        // JSON.parse, but checked against the struct
    println!("{}", user.full_name);                      // Ada Lovelace
    println!("{:?} {:?}", user.email, user.tags);        // None []
    println!("{}", serde_json::to_string(&user)?);       // {"id":7,"fullName":"Ada Lovelace","tags":[],"isActive":true}
    println!("{}", serde_json::to_string_pretty(&user)?);   // like JSON.stringify(user, null, 2)
    Ok(())
}
```

`#[derive(Serialize, Deserialize)]` makes the compiler write the conversion both ways (Chapter 12.1).
`serde_json::from_str` is `JSON.parse` with one difference: it returns `Err` not only for text that is
not JSON, but also for JSON that does not fit the struct — a missing `isActive`, or a string where `id`
should be a number. Keys the struct does not have, such as `"role"`, are simply ignored.

- **Names.** Web APIs use camelCase, Rust code uses snake_case. `#[serde(rename_all = "camelCase")]` renames
  every field in both directions; for one field, write `#[serde(rename = "createdAt")]` above it.
- **Optional fields.** `email: Option<String>` is `email?: string`: a missing key or `"email": null` gives
  `None`. Without `skip_serializing_if`, writing would turn `None` into `null`.
- **Defaults.** `#[serde(default)]` gives `tags` an empty `Vec` when its key is missing; `null` stays an error.

### An Enum Instead of a Discriminated Union

```ts
// TypeScript — a discriminated union: the `kind` value says which other fields exist
type Shape =
  | { kind: "circle"; radius: number }
  | { kind: "rectangle"; width: number; height: number };

const text = '{"kind": "circle", "radius": 2}';
const shape = JSON.parse(text) as Shape;     // trusted, never checked
if (shape.kind === "circle") {
  console.log(shape.radius);                 // 2
}
const other = JSON.parse('{"kind": "triangle", "size": 2}') as Shape;
console.log(other.kind);                     // triangle — nothing objected
```

```rust
// Rust — an enum with a tag: the same JSON, and a name that matches no variant is an error
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]     // {"kind": "circle", "radius": 2.0}
enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
}

fn main() {
    let text = r#"{"kind": "circle", "radius": 2}"#;
    let shape: Shape = serde_json::from_str(text).unwrap();        // like the `as Shape` cast, but checked
    println!("{}", serde_json::to_string(&shape).unwrap());        // {"kind":"circle","radius":2.0}
    if let Err(error) = serde_json::from_str::<Shape>(r#"{"kind": "triangle", "size": 2}"#) {
        println!("{error}");   // unknown variant `triangle`, expected `circle` or `rectangle` at line 1 column 19
    }
}
```

`#[serde(tag = "kind")]` writes the name of the variant into the key `kind` and puts the fields next to
it — exactly the shape of the TypeScript union; `rename_all = "camelCase"` on the enum turns the variant
names into camelCase, so `Circle` is written as `circle`. Reading is the part JavaScript cannot do:
`{"kind": "triangle", …}` matches no variant, so `from_str` returns an `Err`, where the `as Shape` cast
would have accepted it (Chapter 6.1).

For JSON whose shape you do not know, parse into `serde_json::Value`, the type for "any JSON":
`payload["user"]["name"]` is a null `Value` when the key is missing, and `as_str()`, `as_u64()` and
`as_array()` return an `Option` in case the value has another type. Prefer a struct when you know the shape.

***

## HTTP: reqwest and axum

The standard library has no HTTP, so both ends of a request come from crates: `reqwest` makes requests,
like `fetch`, and `axum` answers them, like Express. Both have async APIs, so both need `tokio` as the
runtime (Chapter 13.1); `.json()` needs the `json` feature of `reqwest`, and since 0.13 `.query()` the `query` feature.
Since version 0.13 `reqwest` encrypts HTTPS with rustls, a TLS library written in Rust. Up to 0.12 it used the
TLS library of the system — OpenSSL on Linux, which needs its header files to build — and a project on 0.12
switches to rustls with `cargo add reqwest@0.12 --no-default-features --features json,rustls-tls`.

### A Request Like fetch

```js
// JavaScript — fetch resolves for every status; response.json() returns whatever the body says
async function main() {
  const response = await fetch("https://jsonplaceholder.typicode.com/users/1");
  if (!response.ok) throw new Error(`HTTP ${response.status}`);   // a 404 does not reject by itself
  const user = await response.json();                             // any JSON: nothing checks its shape
  console.log(user.id, user.name, user.email);                    // 1 Leanne Graham Sincere@april.biz
}
main();
```

```rust
// Rust — reqwest: the same request; .json() checks the body against the struct
use serde::Deserialize;
use std::error::Error;

#[derive(Deserialize)]                   // Deserialize only: the program reads users, it never writes one
struct User {
    id: u32,
    name: String,
    email: String,
}

#[tokio::main]                           // an async main needs the tokio runtime (Chapter 13.1)
async fn main() -> Result<(), Box<dyn Error>> {
    let url = "https://jsonplaceholder.typicode.com/users/1";
    let response = reqwest::get(url).await?.error_for_status()?;    // a 404 becomes an Err
    println!("{}", response.status());                             // 200 OK
    let user: User = response.json().await?;                       // like response.json(), but checked
    println!("{} {} {}", user.id, user.name, user.email);          // 1 Leanne Graham Sincere@april.biz
    Ok(())
}
```

The output in the comments is a sample: the service answers with whatever it has today. As with `fetch`,
a `404` is not a failure: `reqwest::get` hands you the response and you look at `status()` yourself, or
write `error_for_status()?`, the one-line version of `if (!response.ok) throw …`. The difference is in
the body: `response.json()` gives you whatever the text says, while `response.json().await?` typed as
`User` does what `from_str` did above — a body that is not JSON, or does not fit the struct, is an `Err`.

Every failure is the same `reqwest::Error`, and `Box<dyn Error>` in `main` lets `?` work on all of them
(Chapter 9). For more than a plain `GET`, keep a `reqwest::Client`:
`client.get(url).query(&[("page", "2")]).send().await?` adds a query string, `.header("authorization", token)`
a header, and `client.post(url).json(&new_user).send().await?` sends a struct with `Serialize` as a JSON body.

### A Server Like Express

```js
// JavaScript — an Express route: read req.params, answer with res.json
import express from "express";

const app = express();
app.get("/users/:id", (req, res) => {
  const id = Number(req.params.id);                 // path parameters arrive as strings
  res.json({ id, name: id === 7 ? "Ada" : "unknown" });
});
app.listen(3000, () => console.log("Listening on http://localhost:3000"));
```

```rust
// Rust — the same route with axum: a handler is an async fn that returns the response
use axum::{extract::Path, routing::get, Json, Router};
use serde_json::json;

async fn user(Path(id): Path<u32>) -> Json<serde_json::Value> {    // /users/7 → id is 7
    let name = if id == 7 { "Ada" } else { "unknown" };
    Json(json!({ "id": id, "name": name }))         // res.json(…): json! builds a serde_json::Value
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/users/{id}", get(user));           // app.get("/users/:id", user); :id is written {id} in axum 0.8
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("Listening on http://127.0.0.1:3000"); // Listening on http://127.0.0.1:3000
    axum::serve(listener, app).await.unwrap();      // answers requests until you stop it with Ctrl+C
}
```

A handler is a function that returns the response: `Json(value)` sends any value with `Serialize`, like
`res.json(value)`. `Router::new().route(path, get(handler))` is `app.get(path, handler)`; `post`, `put`
and `delete` from `axum::routing` are there for the other methods. `{id}` is what `:id` is in Express. The
handler receives it as `Path(id): Path<u32>` — already a number — and axum answers a path such as
`/users/seven` with `400` by itself. `bind` and `axum::serve` are `async`, hence `#[tokio::main]`.

Start the program with `cargo run` and open http://127.0.0.1:3000/users/7 in a browser: you get
`{"id":7,"name":"Ada"}`. This is the smallest useful server: shared state, reading a JSON body, error
responses and tests are what [Ch. 17 — Capstone Project: Build a URL Shortener API](ch17-capstone-project.md)
builds step by step; middleware (`tower` layers) is the topic of Chapter 15.

> 📌 **See also**: [Ch. 15 — Migration Patterns and Case Studies](ch15-migration-patterns-and-case-studies.md) rewrites
> JavaScript patterns in Rust, an Express route among them;
> [Ch. 16.2 — Rust Tooling for JavaScript Developers](ch16-2-rust-tooling-ecosystem.md) compares the tools.
> The crates are documented at https://serde.rs, https://docs.rs/reqwest and https://docs.rs/axum.

***
