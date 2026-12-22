# Rust for JavaScript Programmers: Complete Training Guide

This book teaches Rust to people who already write JavaScript or TypeScript — in Node, in the browser,
or both — and have never used Rust. It assumes no Rust at all. Almost every topic starts with the
JavaScript (or TypeScript) you could write today and then shows the Rust way to do the same thing.

## What You Need Before You Start

- **JavaScript, and Node.js to run the examples.** You need variables, functions, objects, arrays, `try`/`catch` and `async`/`await`.
  TypeScript is not required; the book shows it only where it helps a comparison.
- **The Rust toolchain and an editor.** Chapter 2 shows how to install Rust and set up VS Code (with rust-analyzer) or RustRover.
  Until then, the [Rust Playground](https://play.rust-lang.org/) runs Rust in a browser.

## How to Read This Book

Nearly every topic is a pair of code blocks: JavaScript first, Rust directly after it, no text in
between. The first comment of each block names the language, and the comments carry most of the
explanation. Here is one pair, only to show the marks — you do not need to understand it yet.

```js
// JavaScript — a missing value is noticed only at run time
const user = { id: 1, name: "Ada" };
console.log(user.email);               // undefined — nothing complains
// console.log(user.email.length);     // ❌ in Node: TypeError: Cannot read properties of undefined (reading 'length')
```

```rust
// Rust — "there is no value" is part of the type
let email: Option<String> = None;               // None means "no value"
// println!("{}", email.length());              // ❌ error[E0599]: no method named `length` found for enum `Option<T>`
match email {                                   // ✅ the compiler insists on both cases
    Some(address) => println!("{address}"),
    None => println!("no email"),
}
```

In the Rust block, `Option<String>` says that the value may be absent, and the compiler refuses the
program until both cases are handled (Chapter 6 explains how). Two marks are used throughout the book:

- ❌ marks a wrong line. It is almost always commented out, and its comment says what goes wrong.
- ✅ marks the right way, when it contrasts with a wrong one just above it.

Except for this introduction, every chapter opens with a **What you'll learn** box and a **Difficulty** line.
Every chapter with a whole number, from 1 to 16, ends with **Exercises**; each exercise hides its solution:
click **Solution** to expand it, after you have tried it. Chapter 17, the capstone project, has no exercises: you build
it step by step. Chapters with a decimal number (2.1, 7.2) are shorter; only 10.1 and 13.1 have exercises, the others
have none. All chapters but this one carry one of three difficulty levels:

- 🟢 **Beginner** — you need only JavaScript; the Rust idea has a close JavaScript counterpart.
- 🟡 **Intermediate** — an idea JavaScript has no exact equivalent for: enums with data, ownership, traits, `Result`.
- 🔴 **Advanced** — a topic that makes sense only after the intermediate chapters feel normal: lifetimes, concurrency, `unsafe`.

## Table of Contents

**Introduction**

This page: who the book is for, what you need before you start, how to read it, and the chapters with a suggested pace. [Introduction](ch00-introduction.md)

### Part I — Foundations

**1. Introduction and Motivation 🟢**

Why learn Rust when you already write JavaScript: predictable performance, memory safety without a garbage collector (a part of the JavaScript engine that frees memory that nothing refers to any more), types the compiler enforces, WebAssembly (binary code that browsers and Node can run), the tools of your daily work that are already written in Rust — and when to stay with JavaScript. [Ch. 1 — Introduction and Motivation](ch01-introduction-and-motivation.md)

**2. Getting Started 🟢**

Installing Rust with rustup, the first program (`console.log` versus `println!`), `cargo new`, the project layout, Cargo side by side with npm, and reading command-line arguments and environment variables. [Ch. 2 — Getting Started](ch02-getting-started.md)

**2.1 Essential Keywords Reference 🟢**

Optional reading: the Rust keywords you will meet, grouped by purpose, each with a short example and the nearest JavaScript equivalent. [Ch. 2.1 — Essential Keywords Reference](ch02-1-essential-keywords-reference.md)

**3. Built-in Types and Variables 🟢**

`let` and `mut` versus `const` and `let`, the number types (`i32`, `f64`, `usize`), type inference, `String` versus `&str`, and printing with `println!`. [Ch. 3 — Built-in Types and Variables](ch03-built-in-types-and-variables.md)

**4. Control Flow 🟢**

Functions, `if`/`else` without parentheses, conditions that must be `bool`, a first look at `match`, and the loops `for`, `while` and `loop`. [Ch. 4 — Control Flow](ch04-control-flow.md)

**5. Data Structures and Collections 🟢**

Tuples, arrays and slices, structs versus objects, `Vec` versus arrays, `HashMap` versus objects and `Map`, and `HashSet` versus `Set`. [Ch. 5 — Data Structures and Collections](ch05-data-structures-and-collections.md)

**6. Enums and Pattern Matching 🟡**

Enums whose variants carry data, compared with TypeScript's discriminated unions; `match`, which the compiler checks for missing cases; and `Option<T>` in place of `null` and `undefined`. [Ch. 6 — Enums and Pattern Matching](ch06-enums-and-pattern-matching.md)

**6.1 Exhaustive Matching and Null Safety 🟡**

Why a `match` that forgets a variant does not compile, how `Option<T>` takes the place of `null` and `undefined`, and combinators such as `and_then` and `filter` that replace optional chaining and `||`. [Ch. 6.1 — Exhaustive Matching and Null Safety](ch06-1-exhaustive-matching-and-null-safety.md)

**7. Ownership and Borrowing 🟡**

The idea everything else builds on: every value has one owner, assignment moves it, a reference (`&`, `&mut`) lends it, and ownership replaces garbage collection. [Ch. 7 — Ownership and Borrowing](ch07-ownership-and-borrowing.md)

**7.1 Shared Values: Rc, RefCell, and Arc 🔴**

How to get JavaScript-like sharing back when you truly need it: several owners for one value (`Rc`, `Arc`), changing a value that others share (`RefCell`, `Mutex`), and a back-link that does not keep a value alive (`Weak`). [Ch. 7.1 — Shared Values: Rc, RefCell, and Arc](ch07-1-shared-values-smart-pointers.md)

**7.2 Lifetimes Deep Dive 🔴**

The second borrowing rule — a reference may never outlive the value it points to — how lifetime annotations such as `<'a>` state it, when you may leave them out, and what `'static` means. [Ch. 7.2 — Lifetimes Deep Dive](ch07-2-lifetimes-deep-dive.md)

**8. Crates and Modules 🟢**

ES modules (`import`, `export`) versus `mod`, `use` and `pub`, crates versus npm packages, and Cargo workspaces versus monorepos. [Ch. 8 — Crates and Modules](ch08-crates-and-modules.md)

**8.1 Package Management: Cargo vs npm 🟢**

`Cargo.toml` versus `package.json`, version rules and `Cargo.lock`, `cargo add` versus `npm install`, and publishing. [Ch. 8.1 — Package Management: Cargo vs npm](ch08-1-package-management-cargo-vs-npm.md)

**9. Error Handling 🟡**

`throw` and `try`/`catch` versus `Result<T, E>` as a value, the `?` operator, and custom error types with `thiserror` and `anyhow`. [Ch. 9 — Error Handling](ch09-error-handling.md)

**9.1 Crate-Level Error Types and Result Aliases 🟡**

One error enum for a whole crate with a `Result<T>` alias, when to choose `thiserror` or `anyhow`, and recovering from an error instead of passing it on. [Ch. 9.1 — Crate-Level Error Types and Result Aliases](ch09-1-crate-level-error-types-and-result-alias.md)

**10. Traits and Generics 🟡**

TypeScript interfaces versus Rust traits: defining and implementing a trait, accepting "any type that can do X" with `impl Trait` or `<T: Trait>`, generic structs, and when to use `Box<dyn Trait>`. [Ch. 10 — Traits and Generics](ch10-traits-and-generics.md)

**10.1 Generic Constraints 🔴**

Long trait constraints with a `where` clause, the details of `impl Trait`, associated types such as the `Item` of an `Iterator`, blanket implementations and the new-type pattern. [Ch. 10.1 — Generic Constraints](ch10-1-generic-constraints.md)

**11. From and Into Traits 🟡**

Type conversions: `Number(x)`, `parseInt` and the coercion of `==` versus `From`, `Into`, `TryFrom`, the casts with `as` and `parse()`. [Ch. 11 — From and Into Traits](ch11-from-and-into-traits.md)

**12. Closures and Iterators 🟡**

Arrow functions versus closures (`|x| x * 2`), how a closure captures the variables around it, and array methods (`map`, `filter`, `reduce`) versus lazy iterators that end in `collect`. [Ch. 12 — Closures and Iterators](ch12-closures-and-iterators.md)

**12.1 Macros Primer 🟡**

What the `!` in `println!` and `vec!` means: how to recognise a macro, a small `macro_rules!` macro, and derive macros such as `#[derive(Debug)]`. [Ch. 12.1 — Macros Primer](ch12-1-macros-primer.md)

### Part II — Async and Concurrency

**13. Concurrency 🔴**

Threads (independent sequences of steps inside one program) and how they differ from the event loop and Web Workers: starting one with `thread::spawn`, sharing a value with `Arc` and `Mutex`, passing messages through a channel, and why the compiler refuses a program in which two threads can corrupt the same value. [Ch. 13 — Concurrency](ch13-concurrency.md)

**13.1 Async Programming: Promises vs Futures 🔴**

Promises versus `Future` and `.await`, running several futures at once with `tokio::join!`, background tasks with `tokio::spawn`, and timeouts and cancellation. [Ch. 13.1 — Async Programming: Promises vs Futures](ch13-1-promises-vs-futures.md)

**14. Unsafe Rust and WebAssembly 🔴**

What `unsafe` is and when you need it, and how to compile Rust to WebAssembly and call it from JavaScript in the browser or in Node. [Ch. 14 — Unsafe Rust and WebAssembly](ch14-unsafe-rust-and-webassembly.md)

**14.1 Testing 🟡**

Jest and Vitest versus `#[test]`, `assert_eq!` and `cargo test`; tests next to the code or in a `tests/` folder; and using traits where JavaScript uses mocks. [Ch. 14.1 — Testing](ch14-1-testing.md)

### Part III — Migration and Best Practices

**15. Migration Patterns and Case Studies 🟡**

How familiar patterns translate: a class becomes a struct with `impl`, inheritance becomes composition with traits, middleware becomes composed functions — with an Express route, a command-line tool and an image-processing loop as case studies. [Ch. 15 — Migration Patterns and Case Studies](ch15-migration-patterns-and-case-studies.md)

**15.1 Essential Crates for JavaScript Developers 🟡**

A map from npm packages to crates, then the ones that matter most: serde for reading and writing JSON, reqwest for HTTP requests and axum for a server. [Ch. 15.1 — Essential Crates for JavaScript Developers](ch15-1-essential-crates-for-javascript-developers.md)

**15.2 Incremental Adoption Strategy 🟡**

Where Rust fits next to an existing JavaScript code base — a WebAssembly module, a build tool or command-line tool, a backend service — and how to get there step by step. [Ch. 15.2 — Incremental Adoption Strategy](ch15-2-incremental-adoption-strategy.md)

**16. Best Practices 🟡**

How to think in Rust: mindset shifts, an error-handling strategy, the mistakes JavaScript developers make, and what to do when the compiler refuses your code. [Ch. 16 — Best Practices](ch16-best-practices.md)

**16.1 Learning Path and Resources 🟢**

What to do after this book, advanced topics to look at later, the official documentation and other resources, and a recap of the pitfalls for JavaScript developers. [Ch. 16.1 — Learning Path and Resources](ch16-1-learning-path-and-resources.md)

**16.2 Rust Tooling for JavaScript Developers 🟢**

The Rust tools next to the JavaScript ones you know: rustc and `tsc`, cargo and npm, rustfmt and Prettier, clippy and ESLint, `cargo test` and Jest. [Ch. 16.2 — Rust Tooling for JavaScript Developers](ch16-2-rust-tooling-ecosystem.md)

### Capstone

**17. Capstone Project: Build a URL Shortener API 🟡**

A small web service that shortens URLs: the Express application you would write first, then the same service rebuilt in Rust with axum, step by step, with tests. [Ch. 17 — Capstone Project: Build a URL Shortener API](ch17-capstone-project.md)

## Pacing Guide

The times are rough estimates; if Rust is new to you, read the parts in order, because the chapters build on one another.

| Part | Chapters | Suggested time | What you can do at the end |
|---|---|---|---|
| Part I — Foundations | 1–12 | 12–16 hours | Write and run small Rust programs with structs, enums, `Vec` and `HashMap`; handle errors with `Result` and `?`; explain why the compiler refuses a value after it was moved |
| Part II — Async and Concurrency | 13–14 | 5–7 hours | Run code on several threads, write an `async` function, export a function to WebAssembly, and test your code with `cargo test` |
| Part III — Migration and Best Practices | 15–16 | 6–8 hours | Translate a typical JavaScript or TypeScript pattern into Rust, read and write JSON with serde, make HTTP requests with reqwest, and avoid the common mistakes |
| Capstone | 17 | 4–6 hours | Build and test a small web service — a URL shortener API — with axum |

A Chinese edition of this book is available too: a translation of this edition, written for readers with
no background in computing at all. Use the language switch (EN / 中文) at the top of the page to move between the two.

***
