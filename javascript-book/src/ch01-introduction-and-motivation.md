## Introduction and Motivation

> **What you'll learn:** where Rust's speed and safety come from (compiled ahead of time, no garbage collector,
> types checked by the compiler), how `Option<T>`, `Result<T, E>` and `&mut` remove mistakes you know from
> JavaScript, when to pick Rust, JavaScript or both, and which tools of your daily work are already written in Rust.
>
> **Difficulty:** 🟢 Beginner

You know JavaScript or TypeScript, and you know how it fails: a value that is `undefined`, a promise that rejects
with nobody listening, an object that a function changed behind your back. This chapter is not about syntax
(Chapter 2 starts that); it shows what Rust does differently and where it fits next to the JavaScript you have.

### How This Guide Is Organised

The book has four parts. **Part I** (Chapters 1 to 12) teaches the language, with the JavaScript or TypeScript way
shown next to the Rust way for every topic. **Part II** (Chapters 13 and 14) covers threads, `async`/`await`
against promises, `unsafe` code, WebAssembly and testing. **Part III** (Chapters 15 and 16) shows how to move a
JavaScript project to Rust step by step and which crates (Rust packages) to reach for. The **capstone** (Chapter 17)
builds a URL shortener API. In the code, ❌ marks a line that is wrong or would fail — it is almost always commented out,
and its comment says what goes wrong — and ✅ marks the right way when it follows a wrong one.

***

## The Case for Rust

### Predictable Performance

Node hands your file to V8, the JavaScript engine. V8 starts running it at once and compiles the functions that are
used most to machine code while the program runs; that is just-in-time compilation (JIT). So a Node program needs
**time to warm up**, and V8's **garbage collector** — the part that frees the memory of objects nobody uses any
more — runs from time to time, and while parts of that work run, the program has to wait.

Rust is compiled ahead of time: `cargo build` turns the whole program into machine code before anybody runs it.
Nothing warms up, there is no garbage collector, and a value is freed when its owner disappears (Chapter 7).

For CPU-bound work — work that is mostly calculation — Rust is usually faster than Node: by a lot in some cases and
by a little in others. For I/O-bound work (waiting for a database or a network) the difference is often small,
since both spend most of their time waiting. Measure your own case instead of trusting anybody, and compare a
release build (`cargo run --release`, Chapter 2): debug builds are much slower and no fair comparison.

### Memory Safety Without a Garbage Collector

JavaScript is memory-safe: the garbage collector keeps every object alive as long as something can reach it. Rust is
memory-safe without one: in safe Rust the compiler refuses any program that would read memory after it was freed or
free the same memory twice (`unsafe` code, Chapter 14, can break these rules). The price is that you tell the
compiler who owns each value (Chapter 7), the part of Rust that takes longest to learn.

### Types That Are Enforced

TypeScript checks your types when you compile with `tsc`, and then it removes them: the JavaScript it emits has no
types left in it, and from then on nothing checks a value at run time. Plain JavaScript does have types —
`string`, `number`, `boolean`, `object` and a few more — but they belong to the values, not to the variables; the
engine notices a wrong type while the program is running, and then it converts the value or throws.

Rust types are gone at run time as well, but in another sense: the compiler has already checked them, and they have
shaped the program. A type decides how many bytes a value occupies, which methods it has and which code is
generated for it — once, before the program runs, instead of again and again while it is running.

### WebAssembly: Rust in the Browser and in Node

WebAssembly (Wasm) is a binary format for compiled programs that browsers and Node can run. It is not tied to one
language, and Rust has some of the best tools for it. So Rust can run where your front end runs: a slow part of a
web application, such as resizing an image or running a parser, can be a Rust module that your JavaScript calls
like a function. WebAssembly cannot touch the page itself: the DOM, the browser's tree of objects that represents
the page, is only reachable from JavaScript, so the interface stays in JavaScript. Chapter 14 builds such a module.

***

## JavaScript Pain Points, and What Rust Does About Them

Six bugs you have probably met follow, each shown the JavaScript way and then the Rust way.

### Run-Time Type Errors

A JavaScript function accepts any argument, and a wrong type often does not even throw: the value is converted and
the wrong result travels on. TypeScript catches the mistake when it is written in the source; the data that
`JSON.parse` or the `.json()` method of a `fetch` response returns has the type `any` until you check it.

```js
// JavaScript — the types are whatever the caller passes
function total(cart) {
  let sum = 0;
  for (const item of cart) sum += item.price;
  return sum;
}
console.log(total([{ price: 10 }, { price: "2" }]));   // "102" — no error, wrong answer
```

```rust
// Rust — the mistake is a compile error, and data from outside is checked when it is parsed
#[derive(serde::Deserialize)]
struct Item { price: f64 }

fn main() {
    // let item = Item { price: "2" };
    // ❌ error[E0308]: mismatched types: expected `f64`, found `&str`
    let cart: Result<Vec<Item>, _> = serde_json::from_str(r#"[{"price": 10}, {"price": "2"}]"#);
    match cart {
        Ok(items) => println!("{}", items[0].price),
        Err(error) => println!("{error}"),      // invalid type: string "2", expected f64 …
    }
}
```

`struct Item { price: f64 }` is the Rust counterpart of a TypeScript `interface Item { price: number }`: a value
of this type has that field and no other. `#[derive(serde::Deserialize)]` makes the `serde` crate generate the code
that turns JSON into an `Item`, and `serde_json::from_str` returns a `Result`: `Ok` with the items, or `Err`,
because `"2"` is not a number. (`r#"…"#` is a string in which quotation marks need no escapes; `serde`: Chapter 15.1.)

### `null` and `undefined`

In JavaScript any property can be missing, and a missing value is noticed only when something tries to use it.

```js
// JavaScript — find() returns undefined when nothing matches
const users = [{ id: 1, name: "Ada" }];
const user = users.find((candidate) => candidate.id === 2);
console.log(users[0].name);   // "Ada"
// console.log(user.name);    // ❌ TypeError: Cannot read properties of undefined (reading 'name')
```

```rust
// Rust — "there is no value" is part of the type: Option<T> is either Some(value) or None
fn name_of(id: u32) -> Option<String> {
    match id {
        1 => Some(String::from("Ada")),
        _ => None,
    }
}

fn main() {
    match name_of(1) {
        Some(name) => println!("hello {name}"),     // hello Ada
        None => println!("no such user"),
    }
    // println!("{}", name_of(2).to_uppercase());
    // ❌ error[E0599]: no method named `to_uppercase` found for enum `std::option::Option<T>` — here `Option<String>`
}
```

`Option<T>` has two variants: `Some`, with a value inside, and `None`. `to_uppercase` is a method of the `String`
inside, so you cannot call it without deciding what happens for `None`; `match` is the most direct way to decide.
Rust has neither `undefined` nor `null`, so `Cannot read properties of undefined` cannot exist. TypeScript's strict
mode already makes you check the result of `find()`; it cannot know that a field is missing in the JSON a server
sends you. Chapter 6 covers `Option`; a missing JSON field becomes a `None` (Chapter 15.1).

### Implicit Coercion

JavaScript converts values silently when an operation needs another type — consistently, but often surprisingly.

```js
// JavaScript — ==, + and the arithmetic operators convert their operands
console.log(1 == "1");          // true
console.log(1 + "1");           // "11"
console.log("5" - 1);           // 4
console.log(Number("abc"));     // NaN — "not a number", a value of type number
console.log(NaN == NaN);        // false
```

```rust
// Rust — a conversion is written out, and one that can fail returns Result
fn main() {
    let a = 1;
    let b = "1";
    // println!("{}", a == b);
    // ❌ error[E0277]: can't compare `{integer}` with `&str`
    println!("{}", a.to_string() + b);              // "11"
    // println!("{}", b - a);
    // ❌ error[E0369]: cannot subtract `{integer}` from `&str`
    let n: i32 = "5".parse().expect("a number");
    println!("{}", n - 1);                          // 4
    println!("{}", "abc".parse::<i32>().is_err());  // true — an Err, not a NaN
}
```

Rust does not convert for you: `1 == "1"` and `"5" - 1` do not compile. To turn text into a number you call
`parse`, and because `"abc"` cannot become one, `parse` returns a `Result`: `Ok(5)` or `Err`. An integer in Rust can
never be NaN; Rust's `f64` is the same floating-point type as JavaScript's `number`, so NaN exists there too
(Chapter 3). `expect` returns the value of an `Ok` and stops the program on an `Err`; Chapter 9 shows better ways.

### Errors Across Async Boundaries

An `async` function does not throw where you call it: it returns a rejected promise, and nobody may be waiting.

```js
// JavaScript — an async function turns its error into a rejected promise, and try/catch does not catch that
async function loadUser(id) {
  if (id !== 1) throw new Error(`user ${id} not found`);
  return { id, name: "Ada" };
}
try {
  // loadUser(2);           // ❌ no await and no catch: this try/catch never sees the rejected promise
  console.log("still running");
} catch (error) {
  console.log("never reached");
}
```

```rust
// Rust — the signature of a function says that it can fail
fn load_user(id: u32) -> Result<String, String> {
    if id != 1 {
        return Err(format!("user {id} not found"));
    }
    Ok(String::from("Ada"))
}

fn main() {
    match load_user(2) {
        Ok(name) => println!("hello {name}"),
        Err(message) => println!("error: {message}"),   // error: user 2 not found
    }
}
```

`Result<T, E>` is either `Ok` with a value or `Err` with an error, and it is written in the signature, so a caller
that ignores it gets a warning from the compiler. In the browser the JavaScript example only prints an error to the
console; in Node it ends the process. `async` functions (Chapter 13) follow the same rule.

### Shared Mutable State

In JavaScript, `const` only means that the variable cannot be assigned again; the object it points to can still be
changed by any function that receives it.

```js
// JavaScript — a function that receives an object can change it
const cart = ["bread", "apple"];
function process(items) {
  items.sort();                // a change the caller did not ask for
}
process(cart);
console.log(cart);             // ["apple", "bread"] — changed behind the caller's back
```

```rust
// Rust — a function changes its argument only through &mut, which the caller must write too
fn process(items: &mut Vec<String>) -> usize {
    items.sort();                  // allowed: the parameter is &mut
    items.len()
}

fn count(items: &[String]) -> usize {
    // items.sort();
    // ❌ error[E0596]: cannot borrow `*items` as mutable, as it is behind a `&` reference
    items.len()
}

fn main() {
    let mut cart = vec![String::from("bread"), String::from("apple")];
    println!("{} {}", process(&mut cart), count(&cart));   // 2 2 — `&mut` says: this call may change `cart`
}
```

`&mut` in the parameter and `&mut` at the call site: a function cannot change the data it borrows unless both
places say `&mut`, so every call that may change its argument is easy to find. A binding without `mut` cannot be
reassigned or changed, which is why `cart` needs `let mut`. The same rule stops two pieces of code from changing
the same value at once (Chapters 7 and 13).

### Heavy Dependencies

A Node application carries its dependencies with it: `npm install` fills `node_modules` with every package your
code imports and with everything those packages import in turn, and the program loads them from that folder every
time it starts. A Rust project has dependencies too, but Cargo, Rust's package manager, compiles them into your
program at build time: after `cargo build --release` the result is one executable that starts without loading
anything from a package folder. That does not make the dependency list shorter; it makes the running program
independent of it.

```js
// JavaScript — the dependencies must be in node_modules when the program starts
import express from "express";
const app = express();
app.get("/", (request, response) => response.send("hello"));
app.listen(3000);
```

```rust
// Rust — the same server with axum, a Rust web framework, compiled into one executable; a preview of Chapter 15
use axum::{routing::get, Router};

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(|| async { "hello" }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
```

The Rust block previews Chapter 15: the same server, not much longer, answering `hello` on http://localhost:3000.

***

## When to Choose Rust, and When to Stay with JavaScript

### Choose Rust when

- A part of your application is CPU-bound and Node is not fast enough: image or audio processing, parsing large
  files, compression, cryptography.
- A program must start at once and run without a runtime installed, such as a command-line tool.
- Correctness matters more than the time it takes to write the code: a parser for untrusted input, a service
  where a crash costs money.
- You need WebAssembly in the browser, or a service that must use little memory: a Rust process holds no
  JavaScript engine and no garbage-collected heap (measure it).

### Stay with JavaScript or TypeScript when

- The work is the user interface: the DOM is JavaScript's home, and so are the front-end frameworks.
- The application mostly moves data between a database and an API, and the speed of Node has never been a problem.
- You need an npm package that has no Rust equivalent, such as the SDK of a particular service.
- The code changes every day, or depends on dynamic tricks such as `Proxy` and on objects whose shape changes
  while the program runs: prototypes, scripts, internal tools.

### Consider Both

The common pattern is a split rather than a choice: Rust for a WebAssembly module or a service that has to be fast
or must not fail, JavaScript for the interface and everything around it. A back end can stay on Node while a single
service is written in Rust. [Ch. 15.2 — Incremental Adoption Strategy](ch15-2-incremental-adoption-strategy.md)
shows how to introduce Rust into an existing project one step at a time.

***

## Real-World Impact

If you work with Next.js or Parcel, you have been running Rust for years without noticing: a part of the
JavaScript tool chain is written in it.

| Tool | What it does for you | Written in |
|---|---|---|
| Deno | a runtime for JavaScript and TypeScript | Rust, around the V8 engine |
| SWC | a compiler for JavaScript, TypeScript and JSX | Rust |
| Turbopack | the bundler behind Next.js | Rust |
| Parcel | a bundler for web applications | Rust |
| Oxc | a parser, linter, formatter and more for JavaScript | Rust |
| Biome | a formatter and linter for web code | Rust |

Companies use it too. Cloudflare, the company behind the Cloudflare network and its Workers platform, uses Rust in
its own infrastructure. npm, the company behind the package registry, uses Rust for its authorisation service,
which decides what a user may do with a package.

***

## Language Philosophy: A Comparison

**JavaScript leans towards running instead of complaining.** A missing value is `undefined` rather than an error, a
wrong type is converted, and an object can get a new field at any time. The engine works out what your code means
while it runs, which makes the language quick to start with and very flexible, and moves the surprises to run time.

**Rust decides everything before the program runs.** The compiler wants to know every type and the owner of every
value, and it wants every failure a function can report written into its return type. You pay with a longer time
to the first working version and a steeper start; you get a program whose behaviour does not change in production
because the data looked different from expected.
Rust does not make bugs impossible — your logic can still be wrong, and a program can still stop with a panic — and
it is not only for operating systems: a web service, a command-line tool or a WebAssembly module is ordinary Rust.

***

## Quick Reference: Rust vs JavaScript

| Topic | JavaScript | Rust |
|---|---|---|
| When the code is checked | while it runs | by the compiler, before it runs |
| Memory | garbage collected | freed by the rules of ownership (Chapter 7) |
| Missing value | `null`, `undefined` | `Option<T>`: `Some(value)` or `None` |
| Failure | `throw`, a rejected promise | `Result<T, E>`: `Ok(value)` or `Err(error)` |
| `1 == "1"` | `true` | a compile error |
| Changing an argument | always possible for objects | only through `&mut` |
| Runs in | the browser, Node, Deno | a native executable, or the browser and Node as WebAssembly |

> 📌 **See also**: [Ch. 2 — Getting Started](ch02-getting-started.md) installs Rust and shows the first program;
> [Ch. 15.2 — Incremental Adoption Strategy](ch15-2-incremental-adoption-strategy.md) adds Rust to a running project.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: What does each language do?</strong> (click to expand)</summary>

**Challenge**: For each situation, say what JavaScript does at run time and what Rust does before the program runs.

1. A function reads `.name` of the result of `find()` when no element matched.
2. A function calls `loadUser(2)` without `await` and without `catch`, and the promise rejects.
3. A function whose parameter is `items: &[String]` calls `items.sort()`.

<details>
<summary>🔑 Solution</summary>

1. **JavaScript** throws `TypeError: Cannot read properties of undefined (reading 'name')`. **Rust** refuses to
   compile: the lookup returns an `Option`, and the value inside is only reached by handling the `None` case.
2. **JavaScript** runs on; later Node reports an unhandled rejection and exits, and a browser only logs the error.
   **Rust** has no hidden rejection: the function returns a `Result`, and ignoring it draws a compiler warning.
3. **JavaScript** sorts the caller's array without anybody noticing. **Rust** refuses to compile: `&[String]` lends
   the values for reading only, and sorting needs `&mut`.

**Key takeaway**: JavaScript discovers each of these while the program is running. Rust refuses most of them before
it starts, and hands you the rest as a value (`Option`, `Result`) that you cannot overlook.

</details>
</details>

***
