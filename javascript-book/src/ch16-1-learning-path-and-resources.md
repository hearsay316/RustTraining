## Learning Path and Resources

> **What you'll learn:** a route for the weeks after this book — extend the capstone, read the parts of
> *The Rust Programming Language* that this book left out, practise with Rustlings and Exercism, then
> build a project of your own; which advanced topics to save for later and where each one is documented;
> what the official documentation is for; and a recap of the mistakes JavaScript developers make most.
>
> **Difficulty:** 🟢 Beginner

This chapter teaches no new Rust. It is the map for the time after the book: what to do in the coming
weeks, what to leave for later, where the good documentation is, and which habits from JavaScript to
watch out for. If you have not built the URL shortener yet, do that first —
[Ch. 17 — Capstone Project: Build a URL Shortener API](ch17-capstone-project.md) — and come back here.

## A Learning Path

The route has four stages. The weeks are a rough guide for someone who spends a few evenings a week on
Rust; the order matters more than the dates.

### Stage 1 — Consolidate: Extend the Capstone (Week 1)

Reading about ownership is one thing; making a design decision of your own is another. Before you read
anything new, go back to the URL shortener and change it, one change at a time, running `cargo test`
after each. The ideas at the end of Chapter 17 are the start: keep the links in a file, let clients
choose a code, add `DELETE /links/{id}`. Two more follow from this book: split the one source file into
a library crate with a module each for the data types, the store and the handlers (Chapter 8), and read
the settings from environment variables (Chapter 2). When the changes feel easy, delete the folder and
build the service again from an empty one, without looking at the book. That second build makes the
ideas yours.

### Stage 2 — Continue: Read What This Book Left Out (Weeks 2–3)

*The Rust Programming Language* — "the Book" — is the official introduction, free at
[doc.rust-lang.org/book](https://doc.rust-lang.org/book/) and sold in print. It is the book the Rust
project points beginners to, so it is also the shared vocabulary: when a post says "the Book" or names
one of its chapters, this is what it means. This book taught most of it from a JavaScript angle:
ownership, structs, enums, modules, collections, errors, generics, closures and iterators are Chapters
3 to 12 here, and tests are Chapter 14.1. Open those parts only when a topic feels shaky, and read
these instead, by title:

- **Smart Pointers.** `Box<T>` for a value on the heap, the `Deref` trait that lets a smart pointer be
  used where the value inside it is expected, and `Drop`. Chapter 7.1 covered the shared pointers `Rc`,
  `RefCell`, `Arc` and `Weak`; the Book's chapter adds the rest.
- **Fearless Concurrency.** The ground of Chapter 13, without the event loop as the comparison.
- **Fundamentals of Asynchronous Programming: Async, Await, Futures, and Streams.** Read it for
  *streams*, the async counterpart of iterators, and for the traits behind `async`.
- **Patterns and Matching.** Skim the pattern syntax for what Chapters 6 and 2.1 did not show.
- **More about Cargo and Crates.io.** The section on release profiles, which decide what
  `cargo build --release` does.
- **The two projects.** *An I/O Project: Building a Command Line Program* (a small search tool called
  `minigrep`) and the *Final Project: Building a Multithreaded Web Server* (a server with a thread pool
  — a fixed group of threads that take the requests as they come — built by hand). Build each one
  yourself first, then read the chapter to compare.

The *Advanced Features* chapter can wait; the list of advanced topics below says when.

### Stage 3 — Practise: Exercises (Weeks 3–4)

**Rustlings** ([github.com/rust-lang/rustlings](https://github.com/rust-lang/rustlings)) is a set of
small exercises sorted by topic, made to be done in parallel with the Book. Most exercise files contain
an error that keeps them from compiling; some have tests that must pass. Your task is marked in the
file, and you fix it — inside the running program, `h` shows a hint and `l` lists the exercises. It
needs the latest stable Rust (`rustup update`). The setup from its website,
[rustlings.rust-lang.org](https://rustlings.rust-lang.org/), is at the time of writing:

```bash
$ cargo install rustlings     # downloads and compiles the exercise program
$ rustlings init              # creates the folder rustlings/ with the exercises
$ cd rustlings
$ rustlings                   # starts the exercises: the current one is re-checked whenever you save
```

If an exercise takes more than a few minutes, go back to the chapter here that covers the topic.

**Exercism** ([exercism.org/tracks/rust](https://exercism.org/tracks/rust)) is a free website with
exercises for many programming languages. The Rust track has exercises of growing size, each a small
project with tests that your solution must pass. Your code is analysed automatically, and you can
submit a solution for feedback from volunteers. Start with the easy ones even if they look trivial:
the point is to write Rust until the syntax is automatic.

### Stage 4 — Build Your Own Project (From Week 5)

Nothing teaches Rust like a project that is yours. Choose something you have already written in
JavaScript, so that you know exactly what it has to do and can compare the two versions: a command-line
tool with `clap` that does one thing to a file, a web service with `axum` smaller than the capstone, a
WebAssembly module that does one computation which is slow in JavaScript (Chapter 14), or a program
that calls an API with `reqwest`. Chapter 15.2 shows where such a project fits next to an existing
JavaScript code base. A few rules keep a first project enjoyable:

- Write the types first — the structs and enums of your data — and let the compiler list what is missing.
- Add a test with every feature (Chapter 14.1).
- Use one error enum for the whole project and `?` everywhere, and no `unwrap()` outside tests
  (Chapters 9.1 and 16).
- Run `cargo clippy` before every commit (Chapter 16.2).
- Keep a note of every error message that surprised you; the list stays short, and reading it later
  shows how far you have come.

When a piece of the project is useful on its own, make it a crate and publish it to crates.io
(Chapter 8.1). Before you do, read the [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/):
recommendations for the public API of a crate, written largely by the Rust library team.

***

## Advanced Topics to Look at Later

You need none of these to write useful Rust. Each is a tool for a particular job, with a document that
opens it; come back when the job appears.

- **Macros.** Chapter 12.1 showed `macro_rules!`. The next step is **procedural macros**: small
  programs that run at compile time and generate code — derive macros such as `#[derive(Serialize)]`,
  attribute macros such as `#[tokio::main]`, and function-like macros. They live in a separate crate
  of the type `proc-macro`. Start with the macros section of the Book's *Advanced Features*.
- **`unsafe` in depth.** Chapter 14 showed what `unsafe` allows. Deeper work is about the rules behind
  it: which references may point to the same memory, how to handle memory that is not yet initialised,
  how to implement `Send` and `Sync` by hand, and how to call C without breaking Rust's guarantees.
  [The Rustonomicon](https://doc.rust-lang.org/nomicon/) is the book on this; it warns that it is
  incomplete.
- **Inside async.** Chapter 13.1 showed that a runtime polls futures and hands each one a `Waker`. The
  layer below explains how to write a `Future` yourself: what `poll` does with the `Waker`, what the
  state machine behind an `async fn` looks like, and why `Pin` exists — a future may hold references
  to its own fields, so it must not move after its first poll. The
  [async book](https://rust-lang.github.io/async-book/) has chapters on the `Future` trait, on wake-ups
  with the `Waker` and on `Pin`.
- **Allocators.** Every `Box`, `String` and `Vec` gets its memory from a **global allocator**, the part
  of a running program that hands out memory and takes it back. With `#[global_allocator]` and the
  trait `GlobalAlloc` you can replace the default one, which comes from the operating system — for one
  that serves your program better (measure it), or for a platform without an operating system. Look
  into this when a profiler shows that allocating costs; `std::alloc` in the standard library
  documentation explains how.
- **Embedded Rust and `no_std`.** `#![no_std]` turns the standard library off: only `core`, the part
  that needs neither an operating system nor a heap, is left. The types and the ownership rules stay
  the same; files, networking and threads go away. [The Embedded Rust Book](https://doc.rust-lang.org/embedded-book/)
  starts with an emulator, so you can try it without buying hardware.
- **Advanced traits and types.** The Book's *Advanced Features* has what Chapter 10.1 left out: fully
  qualified syntax such as `<Article as Summary>::summarize()` for when two traits share a method name,
  supertraits, the never type `!`, dynamically sized types and the `Sized` bound, and function pointers
  such as `fn(i32) -> i32`. Beyond the Book: const generics (`[T; N]`) and generic associated types.

***

## Official Documentation and Resources

The Rust project publishes its documentation on one site, `doc.rust-lang.org`, and `rustup` installs a
copy on your machine: `rustup doc --book`, `rustup doc --std` and `rustup doc --reference` open the
Book, the standard library documentation and the Reference in your browser, without a network connection.

| Resource | What it is | Reach for it when |
|---|---|---|
| [The Rust Programming Language](https://doc.rust-lang.org/book/) | the official introduction, free online and sold in print | you want a topic explained once more, or a chapter this book left out (Stage 2) |
| [Rust by Example](https://doc.rust-lang.org/rust-by-example/) | short runnable examples, from primitive types to traits, error handling and `unsafe`; you can edit and run each one on the page | you know what you want and need to see it once: a `match` guard, an iterator chain, a `HashMap` built with `collect` |
| [Standard library documentation](https://doc.rust-lang.org/std/) | every type, trait, function and macro of `std`, with examples that open in the Playground | you look for a method, need the exact rule of a function, or want to know which types implement a trait |
| [The Rust Reference](https://doc.rust-lang.org/reference/) | the rules of the language in detail, though not a formal specification: grammar, expressions, patterns, the type system, the memory model, macros, `unsafe` | the compiler does something you cannot explain, or you want the rule rather than an explanation |
| [Rustlings](https://github.com/rust-lang/rustlings) | small broken exercises sorted by topic (Stage 3) | you want to practise a topic you have just read |
| [Exercism, Rust track](https://exercism.org/tracks/rust) | exercises of growing size with tests; free, with automatic analysis and feedback from volunteers (Stage 3) | you want to write whole small programs and get comments on them |
| [This Week in Rust](https://this-week-in-rust.org/) | a weekly newsletter: announcements, blog posts, news from the teams of the Rust project, calls for testing, events | you want to know what the community is talking about |
| [Rust Users Forum](https://users.rust-lang.org/) | questions and answers, with sections for help, code review and tutorials | you are stuck and searching did not help |
| [Rust Playground](https://play.rust-lang.org/) | a compiler in the browser | you want to try a snippet, or share one with a question |

Three habits get the most out of these pages:

- **Search, do not browse.** The standard library documentation has a search box: type `vec`,
  `HashMap` or a method name and jump to its page. The page of a trait lists every type that
  implements it.
- **Read the source.** On the page of an item, the `src` link shows the code of the standard library.
  It is good Rust, and reading it teaches idioms that no chapter can.
- **Ask well.** A good forum question contains the whole error message and a small program that shows
  the problem; the Playground gives you a link to share.

For the JavaScript side of Rust there are two more books. [Rust and WebAssembly](https://rustwasm.github.io/docs/book/)
describes how to use the two together, in a tutorial that builds a Game of Life and publishes it to
npm — the next step after Chapter 14. A banner on that site says it is no longer maintained, but its
pages are still online. [The `wasm-bindgen` Guide](https://wasm-bindgen.github.io/wasm-bindgen/)
is the reference for `#[wasm_bindgen]` and for the types that cross the border between Rust and
JavaScript.

***

## Pitfalls for JavaScript Developers: A Recap

These are the habits that JavaScript developers bring to Rust most often. Each has a chapter; the table
is for the day when the compiler refuses your code and you do not know why.
[Ch. 16 — Best Practices](ch16-best-practices.md) goes at length through the ones that compile without
a word, such as cloning everywhere.

| Habit from JavaScript | In Rust | Explained in |
|---|---|---|
| `if (x)` with any value: `0`, `""` and `null` are falsy | a condition is a `bool`; write `x > 0` or `!x.is_empty()` | [Ch. 4 — Control Flow](ch04-control-flow.md) |
| `==`, `+` and `Number()` convert strings and numbers on their own | nothing converts by itself: `parse()`, `to_string()`, `as`, `From`, `TryFrom` | [Ch. 11 — From and Into Traits](ch11-from-and-into-traits.md) |
| any value can be `null` or `undefined` | `Option<T>`; the compiler refuses code that ignores `None` | [Ch. 6 — Enums and Pattern Matching](ch06-enums-and-pattern-matching.md), [Ch. 6.1 — Exhaustive Matching and Null Safety](ch06-1-exhaustive-matching-and-null-safety.md) |
| errors are exceptions, handled with `try`/`catch` | errors are values: `Result<T, E>` and `?`; `panic!` only for bugs | [Ch. 9 — Error Handling](ch09-error-handling.md) |
| a variable keeps working after you passed its object to a function | assignment moves a value; lend it with `&` instead | [Ch. 7 — Ownership and Borrowing](ch07-ownership-and-borrowing.md) |
| any function can change any object, at any time | one `&mut` or many `&`, never both; `RefCell` and `Mutex` for a shared value that changes | [Ch. 7.1 — Shared Values: Rc, RefCell, and Arc](ch07-1-shared-values-smart-pointers.md), [Ch. 13 — Concurrency](ch13-concurrency.md) |
| a string can be indexed like an array | a `String` is UTF-8 and cannot be indexed; use `chars()`, and `len()` counts bytes | [Ch. 3 — Built-in Types and Variables](ch03-built-in-types-and-variables.md) |
| `cart[10]` gives `undefined` | indexing panics; `.get(10)` returns an `Option` | [Ch. 5 — Data Structures and Collections](ch05-data-structures-and-collections.md) |
| one `number`, and `/` gives fractions | `i32`, `u64`, `f64`; integer division cuts off the fraction; overflow panics in debug builds | [Ch. 3 — Built-in Types and Variables](ch03-built-in-types-and-variables.md) |
| `.map()` and `.filter()` run at once and build new arrays | iterators are lazy; nothing runs until `collect` or a `for` loop | [Ch. 12 — Closures and Iterators](ch12-closures-and-iterators.md) |
| `this`, classes and inheritance | `self` in an `impl` block; traits and composition instead of inheritance | [Ch. 10 — Traits and Generics](ch10-traits-and-generics.md), [Ch. 15 — Migration Patterns and Case Studies](ch15-migration-patterns-and-case-studies.md) |
| a `Promise` starts running when it is created, and `.catch()` at the end deals with errors | a future does nothing until `.await`; its errors come back in a `Result` | [Ch. 13.1 — Async Programming: Promises vs Futures](ch13-1-promises-vs-futures.md) |
| no error case to handle and no copy to think about: `unwrap()` to get on with it, `clone()` to silence the borrow checker | handle `None` and `Err` where they happen; restructure instead of copying | [Ch. 16 — Best Practices](ch16-best-practices.md) |

### Check Yourself

One pair of blocks with four of these habits. Cover the comments and explain each ❌ line before you
read why it is refused.

```js
// JavaScript — four habits; the last one fails only while the program is running
let visits = "3";
visits++;                                 // "3" quietly becomes the number 4
if (visits) visits += 1;                  // a number other than 0 is truthy
const name = "Ada";
console.log(name[0]);                     // "A" — one 16-bit code unit, which is not always a character
const email = undefined;
// console.log(email.toUpperCase());      // ❌ TypeError: Cannot read properties of undefined
console.log(email ?? "no email");         // no email — undefined can turn up in any value
```

```rust
// Rust — the same four habits. Each ❌ line is refused by the compiler; the line after it is the way out
fn main() {
    let visits = "3";
    // let more = visits + 1;                 // ❌ error[E0369]: cannot add `{integer}` to `&str`
    let more = visits.parse::<i32>().unwrap_or(0) + 1;    // ✅ the conversion is a step of its own
    // if more {                               // ❌ error[E0308]: mismatched types — expected `bool`, found integer
    //     println!("some visits");
    // }
    if more > 0 {                             // ✅ the condition says what it compares
        println!("some visits");
    }
    let name = "Ada";
    // let initial = name[0];                 // ❌ error[E0277]: the type `str` cannot be indexed by `{integer}`
    let initial = name.chars().next();        // ✅ Some('A') — a character, never half of one
    println!("{:?}", initial);
    let email: Option<&str> = None;
    // println!("{}", email.to_uppercase());  // ❌ error[E0599]: no method named `to_uppercase` for `Option<T>`
    println!("{}", email.unwrap_or("no email"));         // ✅ "no value" is a case you write out
}
```

Running the Rust program prints `some visits`, `Some('A')` and `no email`. If you could explain all four
❌ lines, you are ready for the route above.

***

## Final Tips

- **Read the whole error message.** Its last lines often name the fix; Chapter 7 shows how to read one.
- **Let the types do the work.** An enum instead of a string, `Option` instead of a missing field: tests
  you would write in JavaScript become compile errors.
- **Keep the loop short.** `cargo check` every few lines; `cargo clippy` and `cargo fmt` before each commit.
- **Port what pays.** Measure before you move a module from JavaScript to Rust, and keep in JavaScript
  what reads better there (Chapter 1).
- **Read Rust written by others**: the standard library and small crates show the idioms you meet everywhere.

> 📌 **See also**: [Ch. 16 — Best Practices](ch16-best-practices.md) discusses more JavaScript habits to
> leave behind, and what to do when the compiler refuses your code. On this site,
> [Async Rust](../async-book/), [Rust Patterns](../rust-patterns-book/) and
> [Rust Engineering Practices](../engineering-book/) continue where this book stops.

***
