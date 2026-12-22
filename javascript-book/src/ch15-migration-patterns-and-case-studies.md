## Migration Patterns and Case Studies

> **What you'll learn:** how a class, `extends` and Express middleware translate into Rust, which crate
> replaces which npm package, and how to rebuild three small programs with axum, clap and plain Rust.
>
> **Difficulty:** 🟡 Intermediate

You know JavaScript, and by now you know most of Rust. What is missing is the bridge: faced with a
TypeScript file, which Rust shape do you reach for? Each pattern below answers that next to your code.

### A Class Becomes a Struct and an impl Block

A class bundles state with the methods that read and change it. Rust splits the two: the fields go
into a `struct`, the methods into an `impl` block, and the constructor becomes an associated function.

```js
// JavaScript — a class with a constructor, a private field and a method
class Cart {
  #items = [];                                // private: only the methods of this class can touch it
  constructor(user) { this.user = user; }
  add(item) {                                 // returns the new number of items
    this.#items.push(item);
    return this.#items.length;
  }
}
const cart = new Cart("Ada");
console.log(cart.add("apple"), cart.add("bread"));   // 1 2
```

```rust
// Rust — the fields go into a struct, the methods into an impl block, the constructor into new()
struct Cart {
    user: String,
    items: Vec<String>,            // private: a field without `pub` can only be used inside its module
}

impl Cart {
    fn new(user: &str) -> Self {   // the constructor: an associated function (Chapter 5)
        Cart { user: user.to_string(), items: Vec::new() }
    }

    fn add(&mut self, item: &str) -> usize {    // &mut self: the method changes the cart
        self.items.push(item.to_string());
        self.items.len()
    }
}

fn main() {
    let mut cart = Cart::new("Ada");        // `let mut`: the cart will be changed
    let first = cart.add("apple");
    let second = cart.add("bread");
    println!("{} {} {}", cart.user, first, second);   // Ada 1 2
}
```

`new Cart("Ada")` becomes `Cart::new("Ada")`: `new` is not a keyword, just the usual name of the
function that builds a value. `this` is `self`: `&mut self` lets a method change the cart, `&self`
only read it, and the compiler enforces the difference. A field without `pub` is private to its module.

### Inheritance Becomes a Trait

`extends` has two uses: sharing code between classes, and letting a function accept any subclass.
A trait does both: its default methods are the shared code, and `impl Trait` is the "any subclass" parameter.

```ts
// TypeScript — an abstract class holds the shared code; each subclass fills in the rest
abstract class Shape {
  abstract area(): number;                  // every subclass must write this method
  describe(): string { return `a shape of area ${this.area()}`; }   // written once, used by every subclass
}
class Rect extends Shape {
  constructor(public width: number, public height: number) { super(); }   // super() runs the constructor of Shape
  area() { return this.width * this.height; }
}
console.log(new Rect(3, 4).describe());     // a shape of area 12
```

```rust
// Rust — there is no `extends`: a trait holds the shared code, and each type implements it
trait Shape {
    fn area(&self) -> f64;                 // no body: every type that implements Shape writes this
    fn describe(&self) -> String {         // a default method, written once like describe() above
        format!("a shape of area {}", self.area())
    }
}

struct Rect {
    width: f64,
    height: f64,
}

impl Shape for Rect {
    fn area(&self) -> f64 {                // provides what the trait asks for
        self.width * self.height
    }
}

fn main() {
    let rect = Rect { width: 3.0, height: 4.0 };
    println!("{}", rect.describe());       // a shape of area 12
}
```

- `abstract area()` becomes a trait method without a body; `describe()` becomes a **default method**
  (Chapter 10); `class Rect extends Shape` becomes `impl Shape for Rect`. Fields are never inherited —
  `Rect` declares its own — so when many types need the same fields, put those in a small struct and
  give each type a field of that struct: **composition**.
- A parameter `shape: Shape`, which accepts any subclass, becomes `shape: &impl Shape`; use
  `Box<dyn Shape>` when the concrete type is chosen at run time, or one list must hold different shapes.

### Middleware Becomes Composed Functions

In Express, a middleware is a function `(req, res, next)` that may change the request, answer by
itself, or call `next()` to pass the request on; a route is a list of such functions. The same design
works in plain Rust: a handler is a function from a request to a response, and a middleware wraps one.

```js
// JavaScript — Express middleware between the request and the handler (`app` is an Express application)
const requireToken = (req, res, next) => {
  if (req.query.token !== "secret") {       // the value of ?token=… in the URL
    return res.status(401).json({ error: "missing token" });   // answer here: no next()
  }
  next();                                   // pass the request on to the next handler
};
app.get("/report", requireToken, (req, res) => res.json({ revenue: 42 }));
```

```rust
// Rust — a handler is a function from a request to a response; a middleware is a function that wraps one
struct Request {
    token: Option<String>,                 // the value of ?token=…, if there is one
}

fn require_token(next: impl Fn(&Request) -> (u16, String)) -> impl Fn(&Request) -> (u16, String) {
    move |req| match req.token.as_deref() {          // as_deref: Option<String> becomes Option<&str>
        Some("secret") => next(req),                 // the closure captures next, so it needs move
        _ => (401, String::from(r#"{"error":"missing token"}"#)),   // answer here: next is not called
    }
}

fn report(_: &Request) -> (u16, String) { (200, String::from(r#"{"revenue":42}"#)) }

fn main() {
    let app = require_token(report);         // one composed handler: the check, then the report
    let ok = Request { token: Some(String::from("secret")) };
    let denied = Request { token: None };
    for request in [&ok, &denied] {
        let (status, body) = app(request);
        println!("{status} {body}");          // 200 {"revenue":42}, then 401 {"error":"missing token"}
    }
}
```

The request reaches `report` only if `require_token` did not answer first, as in the list of
`app.get`; a second middleware is the same idea once more, `logger(require_token(report))`. axum calls
this a **layer**: `Router::layer` wraps every route added to the router before the call, and
`axum::middleware::from_fn` turns an `async fn` into one. Layers come from the `tower` crate.

***

## JavaScript to Rust Concept Mapping

**Constructor injection** — a dependency passed in through the constructor — becomes a type parameter
bounded by a trait, `struct Greeter<C: Clock>`, or a trait object `Box<dyn Clock>` chosen at run time
(Chapter 10). A **module-level singleton** becomes a `static` of type `OnceLock<T>`, whose
`get_or_init` fills the place on first use and returns a reference to the value. A **fluent builder**
stays a builder struct whose methods take `self` by value and return `Self`. An **`EventEmitter`**
has no counterpart: use a callback `impl Fn(&Event)` or `mpsc::channel` (Chapter 13).

| JavaScript / TypeScript | Rust | Explained in |
|---|---|---|
| `class` with a constructor and methods | `struct` + `impl` block, with a `new()` function | this chapter, [Ch. 5 — Data Structures and Collections](ch05-data-structures-and-collections.md) |
| `extends`, `interface` | a `trait`, with default methods for shared code | this chapter, [Ch. 10 — Traits and Generics](ch10-traits-and-generics.md) |
| a union type with data, such as a discriminated union | an `enum` whose variants carry data | [Ch. 6 — Enums and Pattern Matching](ch06-enums-and-pattern-matching.md) |
| `Promise<T>`, `async`/`await` | `async fn` returning `Result<T, E>`, `.await` | [Ch. 13.1 — Async Programming: Promises vs Futures](ch13-1-promises-vs-futures.md) |
| `JSON.parse`, `JSON.stringify` | `serde_json::from_str`, `serde_json::to_string` | [Ch. 15.1 — Essential Crates for JavaScript Developers](ch15-1-essential-crates-for-javascript-developers.md) |
| `fetch` | `reqwest` | [Ch. 15.1 — Essential Crates for JavaScript Developers](ch15-1-essential-crates-for-javascript-developers.md) |
| Express: routes and middleware | axum: `Router`, handlers, layers from `tower` | this chapter, [Ch. 17 — Capstone Project: Build a URL Shortener API](ch17-capstone-project.md) |
| npm | cargo | [Ch. 8.1 — Package Management: Cargo vs npm](ch08-1-package-management-cargo-vs-npm.md) |

***

## Case Studies

### Case Study 1: An Express Route as an axum Handler

A typical read route: `GET /users/:id` answers with a user as JSON, or with a 404 and an error message.

```js
// JavaScript — an Express route that answers with JSON, or with a 404
import express from "express";
const users = new Map([[1, { id: 1, name: "Ada" }]]);
const app = express();
app.get("/users/:id", (req, res) => {
  const id = Number(req.params.id);          // path parameters arrive as strings: "1", not 1
  const user = users.get(id);
  if (!user) {
    return res.status(404).json({ error: `user ${id} not found` });
  }
  res.json(user);                            // sends the object as JSON with the status 200
});
app.listen(3000);
```

```rust
// Rust — the same route with axum (crates: axum, tokio, serde, serde_json): a router, a handler, the data
use axum::{extract::{Path, State}, http::StatusCode, response::Json, routing::get, Router};
use serde::Serialize;
use std::{collections::HashMap, sync::Arc};

#[derive(Clone, Serialize)]
struct User {
    id: u32,
    name: String,
}

async fn get_user(
    Path(id): Path<u32>,                               // req.params.id, already a number
    State(users): State<Arc<HashMap<u32, User>>>,      // the data, handed over by the router
) -> Result<Json<User>, (StatusCode, Json<serde_json::Value>)> {
    match users.get(&id) {
        Some(user) => Ok(Json(user.clone())),          // res.json(user); Json owns what it sends
        None => Err((StatusCode::NOT_FOUND, Json(serde_json::json!({ "error": format!("user {id} not found") })))),
    }
}

#[tokio::main]
async fn main() {
    let ada = User { id: 1, name: String::from("Ada") };
    let router = Router::new()
        .route("/users/{id}", get(get_user))           // axum 0.8 writes a path parameter as {id}
        .with_state(Arc::new(HashMap::from([(1, ada)])));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("listening on http://127.0.0.1:3000");
    axum::serve(listener, router).await.unwrap();
}
```

- **The route.** `app.get("/users/:id", …)` becomes `Router::new().route("/users/{id}", get(get_user))`:
  one line per route, and `get`, `post` or `delete` names the method.
- **The handler.** An Express handler receives `req` and `res` and reads what it needs; an axum handler
  declares what it needs as **extractors**: `Path(id): Path<u32>` is the `{id}` part of the path, already
  parsed (a request for `/users/abc` gets a 400 before the handler runs; Express does not check, so the
  route above answers 404 with `user NaN not found`), `req.query` would be `Query<T>`, and `State(users)`
  is a clone of the value given to `with_state` — an `Arc`, so a pointer, not a copy of the map. A handler
  that is a free function like `get_user` cannot reach a variable of `main`, so the data travels in the state.
- **The answer.** `res.json(user)` becomes `Ok(Json(user.clone()))`; `res.status(404).json({…})` becomes
  an `Err` holding the status and the JSON. `/users/1` answers `{"id":1,"name":"Ada"}`; `/users/99`
  answers 404 with `{"error":"user 99 not found"}`. `app.listen(3000)` becomes `TcpListener::bind`,
  which opens the port, and `axum::serve`, which answers requests until you stop the program; both are
  `async`, so `main` carries `#[tokio::main]` (Chapter 13.1).

### Case Study 2: A commander Tool with clap

A small tool converts temperatures: `convert celsius 212` prints `100`. With commander every subcommand
is a call on `program` with a function; with clap the subcommands are the variants of an enum.

```js
// JavaScript — a converter with commander: one call per subcommand
import { Command } from "commander";
const program = new Command();
program.command("celsius <f>").action((f) => console.log(((Number(f) - 32) * 5) / 9));
program.command("fahrenheit <c>").action((c) => console.log((Number(c) * 9) / 5 + 32));
program.parse();
```

```rust
// Rust — the same tool with clap: a struct for the program, an enum for its subcommands
use clap::{Parser, Subcommand};

#[derive(Parser)]
struct Args {
    #[command(subcommand)]               // one subcommand is required
    command: Command,
}

#[derive(Subcommand)]                    // each variant is one subcommand
enum Command {
    Celsius { fahrenheit: f64 },         // convert celsius <FAHRENHEIT>
    Fahrenheit { celsius: f64 },         // convert fahrenheit <CELSIUS>
}

fn main() {
    let result = match Args::parse().command {        // Args::parse() reads the command line
        Command::Celsius { fahrenheit } => (fahrenheit - 32.0) * 5.0 / 9.0,
        Command::Fahrenheit { celsius } => celsius * 9.0 / 5.0 + 32.0,
    };
    println!("{result}");
}
```

- commander chains calls, `program.command("celsius <f>")`; clap derives the same information from
  types: `#[derive(Parser)]` describes the program, `#[command(subcommand)]` marks the field that
  holds the subcommand, and `#[derive(Subcommand)]` makes each variant of the enum one subcommand.
- commander hands over the string `"212"` and `Number(f)` is your job; a field of type `f64` makes clap
  turn the text into a number and reject `abc` with a message of its own.
- `program.parse()` reads `process.argv`; `Args::parse()` reads the command line. Both print an error
  message and stop the program when the arguments are wrong, and both write the help text for `--help`.

### Case Study 3: A Per-Pixel Image Loop

The last program is not a framework but a loop. A canvas in the browser hands out its pixels as an
`ImageData` whose `data` is a `Uint8ClampedArray` with four bytes per pixel: red, green, blue and alpha.

```js
// JavaScript — a per-pixel loop over the pixels of a canvas (an ImageData): four bytes per pixel
function grayscale(image) {
  const data = image.data;                  // r, g, b, a, r, g, b, a, … row by row
  for (let y = 0; y < image.height; y++) {
    for (let x = 0; x < image.width; x++) {
      const i = (y * image.width + x) * 4;  // index of the red byte of pixel (x, y)
      const average = (data[i] + data[i + 1] + data[i + 2]) / 3;
      data[i] = data[i + 1] = data[i + 2] = average;   // the alpha byte at i + 3 is left alone
    }
  }
}
```

```rust
// Rust — the same loop over a flat buffer of bytes: four bytes per pixel, row by row
fn grayscale(pixels: &mut [u8], width: usize, height: usize) {   // &mut: changed in place, nothing copied
    for y in 0..height {
        for x in 0..width {
            let i = (y * width + x) * 4;                    // index of the red byte of pixel (x, y)
            let red = u16::from(pixels[i]);                 // widen to u16 first: three u8 values can add up past 255
            let green = u16::from(pixels[i + 1]);
            let blue = u16::from(pixels[i + 2]);
            let average = ((red + green + blue) / 3) as u8;
            pixels[i] = average;
            pixels[i + 1] = average;
            pixels[i + 2] = average;                        // the alpha byte at i + 3 is left alone
        }
    }
}

fn main() {
    let mut pixels = vec![255, 0, 0, 255, 0, 200, 100, 255];   // two pixels: red, and a green-blue mix
    grayscale(&mut pixels, 2, 1);
    println!("{:?}", pixels);               // [85, 85, 85, 255, 100, 100, 100, 255]
}
```

- The index arithmetic is the same in both languages: `(y * width + x) * 4` finds the red byte of
  pixel `(x, y)`, because the pixels are stored row by row with four bytes each.
- `data[i] + data[i + 1] + data[i + 2]` adds JavaScript numbers. In Rust the bytes are `u8`, which
  cannot hold more than 255: added as `u8` they would overflow and panic in a debug build (Chapter 3),
  so `u16::from` widens each byte first and `as u8` turns the result back into a byte. JavaScript divides
  numbers, so `average` may have decimals, which a `Uint8ClampedArray` rounds when the value is stored
  (halfway values go to the even number); Rust's `/` on integers cuts them off.
- Each `pixels[i]` is checked at run time and would panic on a bad index (Chapter 5); this loop cannot
  produce one. When you do not need `x` and `y`, drop the loops: `pixels.chunks_exact_mut(4)` lends
  four bytes at a time, one pixel each, and there is no index left to get wrong. Do not take a
  speed-up for granted — measure, with `cargo run --release`, on your own images. To run such a loop
  for a web page, compile it to WebAssembly and call it from JavaScript (Chapter 14).

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: A third shape</strong> (click to expand)</summary>

**Challenge**: add a `Square` to the shapes of this chapter: a struct with a field `side: f64` that
implements `Shape`, so that `describe()` prints `a shape of area 9` for a square of side 3.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — a third type joins the trait; describe is still written only once
trait Shape {
    fn area(&self) -> f64;

    fn describe(&self) -> String {
        format!("a shape of area {}", self.area())
    }
}

struct Square {
    side: f64,
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
}

fn main() {
    let square = Square { side: 3.0 };
    println!("{}", square.describe());    // a shape of area 9
}
```

**Key takeaway**: a new type joins the others by implementing the trait; nothing else changes.

</details>
</details>

***
