# Introduction

This book teaches Rust to people who already write JavaScript or TypeScript — in Node, in the browser,
or both — and have never used Rust. It assumes no Rust at all. Almost every topic starts with the
JavaScript (or TypeScript) you could write today and then shows the Rust way to do the same thing.

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Rust**: the programming language this book teaches.
> - **Programming language**: a set of rules for talking to a computer. You write down what you want it to do,
>   following the rules, and it does it.
> - **Code**: a piece of text written in a programming language that makes the computer do something.
> - **Value**: one piece of data held in a program, such as a number or a piece of text.
> - **JavaScript**: the language this book compares Rust with. Almost all the buttons, menus and animations of
>   a web page are written in it.
> - **TypeScript**: a way of adding type annotations to JavaScript. A type is a label that says what kind of
>   thing a value is, such as "number" or "piece of text"; a type annotation writes that label out in plain sight.
> - **Node.js**: the program that runs JavaScript programs. With it, JavaScript runs straight on the computer,
>   without opening a browser. Below, it is called Node for short.
> - **Browser**: software such as Chrome or Edge that you use to look at web pages. It is what runs the
>   JavaScript inside a page.

## What You Need Before You Start

- **JavaScript, and Node.js to run the examples.** You need variables, functions, objects, arrays, `try`/`catch` and `async`/`await`.
  TypeScript is not required; the book shows it only where it helps a comparison.
- **The Rust toolchain and an editor.** Chapter 2 shows how to install Rust and set up VS Code (with rust-analyzer) or RustRover.
  Until then, the [Rust Playground](https://play.rust-lang.org/) runs Rust in a browser.

> **📖 Glossary** (the words used above)
> - **Example**: a small program the book uses to show something.
> - **Toolchain**: the whole set of tools that comes with Rust when you install it. It contains the compiler
>   (the program that translates your code into instructions a computer can execute); Chapter 2 introduces
>   these tools one by one.
> - **Editor**: the software you write code in. VS Code is one of them; RustRover is the one made specially
>   for writing Rust.
> - **Extension**: a small program that adds a feature to a piece of software; also called a plug-in.
>   rust-analyzer is an extension of VS Code: while you write Rust, it checks and hints for you.
> - **Rust Playground**: a Rust compiler that lives in a web page. Open the page, write a few lines and run
>   them, without installing anything on your own computer.

Whenever you get stuck, the section "What to Do When You Are Stuck" at the end of this chapter has a fixed
routine to follow.

## How to Read This Book

Nearly every topic is a pair of code blocks: JavaScript first, Rust directly after it, no text in
between. The first comment of each block names the language, and the comments carry most of the
explanation.

> **📖 Glossary** (three words to know before you look at the code)
> - **Code block**: one piece of code that the book sets apart on its own.
> - **Comment**: a note in the code, written for people. In JavaScript and Rust, the text behind `//` is a
>   comment; the computer does not execute it.
> - **Print**: when a program shows a piece of text on the screen for you to see. JavaScript prints with
>   `console.log(…)`, Rust with `println!(…)`.

> **💡 Analogy**
> This book is like a phrase book with two languages side by side: the same phrase, one language on the left,
> the other on the right. Read the left first, and you know what the phrase is about; read the right, and you
> see what the same thing looks like in the other language.
>
> In program terms: on the left is the JavaScript (or TypeScript) block, on the right the Rust block that
> comes right after it. The two blocks do the same thing, so that you can compare them and see the differences.

Here is one pair, only to show the marks — you do not need to understand it yet.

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

What the Rust code above does: the first line declares a variable `email`. Its type is `Option<String>` and
its value is `None`, which means "there is no email address right now". `Option` is Rust's type for "there
may be a value, or there may not": `Some(…)` means "there is" and `None` means "there is not". The
commented-out line tries to call a method named `length` on `email` (a method is an action a kind of data can
perform, such as taking a length), but `Option` has no such method, so the compiler refuses it before the
program ever runs and reports the error E0599. The `match` in the last lines is the "deal with each case in
turn" construct: with an email address (`Some`) it prints the address, without one (`None`) it prints
`no email`.

> **💡 Analogy**
> Rust's compiler is like a strict inspector: as long as one box of your form is still empty, the inspector
> will not accept it. On the JavaScript side nobody checks like that: the form is accepted first, and the
> empty box is noticed only when that box is really needed.
>
> In program terms: the form is the value `email`. The form has one compulsory question — "is there an email
> address, or is there not?" — and after each answer there is a box for what to do in that case. `match` fills
> in both boxes, and only then does the inspector let the program through. JavaScript finds out that there is
> no email only when the program runs and really needs it.

In the Rust block, `Option<String>` says that the value may be absent, and the compiler refuses the
program until both cases are handled (Chapter 6 explains how). Two marks are used throughout the book:

- ❌ marks a wrong line. It is almost always commented out, and its comment says what goes wrong.
- ✅ marks the right way, when it contrasts with a wrong one just above it.

> **📖 Glossary** (terms of this section)
> - **Compiler**: the program that translates your code into instructions a computer can execute. Rust's
>   compiler is strict: before translating, it checks the code, and it does not let a problem through.
> - **Compile time / run time**: reading the recipe before cooking is compile time — the program is not
>   running yet, and the compiler is checking your code. Firing up the stove and stir-frying is run time —
>   the program is running.
> - **Method**: an action a kind of data "can perform", such as taking the length of a piece of text.
> - **Error message**: what the compiler, or a program that stops half-way, says to tell you "something is
>   wrong here". The Rust compiler also gives every kind of error a number, such as E0599.
> - **`match`**: Rust's "deal with each case in turn" construct: it lists every case a value can be in, each
>   with the thing to do then. Chapter 6 goes into it.

The first pair was only there to show the marks. Here is a second pair, and this time what it says matters:
**who decides what a piece of data looks like.**

> **📖 Glossary** (words in the next pair of blocks)
> - **Property**: one item of an object, such as `name` and `score` in a player object.
> - **Struct**: Rust's way of packing several pieces of data into one; the closest thing to a JavaScript
>   object. Chapter 5 goes into it.
> - **Field**: one item of a struct, the counterpart of a property of an object. Which fields a struct has
>   has to be written down beforehand.
> - **`mut`**: written in front of a variable, it says that the value may change later. A variable without
>   `mut` cannot be changed once it has been created.

> **💡 Analogy**
> A JavaScript object is like a sticky note: whenever something comes to mind you add a line, and when you no
> longer need a line you cross it out; how many lines the note has in total is settled as you go. A Rust struct
> is like a printed form: which boxes it has was fixed when the form was printed. You can only fill in the
> boxes; no box can appear out of thin air.
>
> In program terms: the note is the object and the form is the struct; the boxes of the form are the fields.
> Adding a property to an object is like adding a line to the note, which you can do at any time; adding a
> field to a struct means changing the form itself first, that is, the lines that define the `struct`.

```js
// JavaScript — an object can gain and lose properties after it is created
const player = { name: "Ada", score: 90 };
player.level = 3;              // add a property after the object was created
player.score = 100;            // an existing property can be changed
delete player.name;            // a property you do not want can be removed
console.log(player);           // { score: 100, level: 3 }
```

```rust
// Rust — which fields a struct has is fixed in advance
struct Player {
    name: String,
    score: i32,
}

fn main() {
    let mut player = Player {
        name: String::from("Ada"),
        score: 90,
    };
    player.score = 100;                            // an existing field can be changed
    // player.level = 3;                           // ❌ error[E0609]: no field `level` on type `Player`
    println!("{} {}", player.name, player.score);  // Ada 100
}
```

What the Rust code above does: `struct Player { … }` states first what data every player (`Player`) is made
of: `name` and `score`. Each of these is called a **field**, and a type like this is called a **struct**;
`String` is a piece of text, `i32` is a kind of integer, and `String::from("Ada")` builds the piece of text
`"Ada"`. `let mut player = Player { … }` creates a player following that pattern. `player.score = 100`
changes an existing field; there is nothing wrong with that line, because `score` is a box the form has. The
commented-out line, however, tries to add a `level` field: the form has no such box, so the compiler refuses
it before the program ever runs, with E0609. To give the player a "level" in Rust, you cannot just add a line
in whichever function you are in; you go back to `struct Player` and add `level` to the list of fields. Once
you have, the compiler reports every place that has to change with it: each place that builds a `Player` the
old way, without a value for `level`, fails to pass.

That is the difference between the note and the form. It is a kind of difference this book comes back to
again and again: data in JavaScript grows as you write, data in Rust is declared first and used afterwards.
The declaration sits in the types, and the compiler checks against them, item by item. Structs themselves
are explained in detail in Chapter 5.

Except for this introduction, every chapter opens with a **What you'll learn** box and a **Difficulty** line.
The chapters with a whole number — that is, Chapters 1 to 16, 18 and 19 — each end with **Exercises**, and
every exercise hides its solution: click **Solution** to expand it, after you have tried the exercise
yourself. Chapter 17 is the capstone project, and it has no exercises: you build the project step by step,
following the book, and it ends with a section called "Try It Yourself", a few changes to make that give
hints but no answers. Chapters with a decimal number (7.2, 13.1) are usually shorter. Of these, 2.1, 16.1 and
16.2 are reference material to consult at any time: they have no Exercises section, and at most a few
self-tests in the text; all the others have exercises too. All chapters but this one carry one of three
difficulty levels:

- 🟢 **Beginner** — you need only JavaScript; the Rust idea has a close JavaScript counterpart.
- 🟡 **Intermediate** — an idea JavaScript has no exact equivalent for: enums with data, ownership, traits, `Result`.
- 🔴 **Advanced** — a topic that makes sense only after the intermediate chapters feel normal: lifetimes, concurrency, `unsafe`.

> **📖 Glossary** (the words the three levels mention; for now you only need to recognize them)
> - **Enum**: a "pick one of these" box: a value can be only one of its cases. An "enum with data" is one in
>   which each case (called a variant) can carry some data along.
> - **Ownership**: every value has exactly one owner; once the owner has handed it over (a move), the owner
>   can no longer use it.
> - **Trait**: a list of abilities that says "what something can do". A type implements a trait when it can
>   do the things on the list.
> - **`Result`**: a box that holds either the success (`Ok`) or the failure (`Err`) of an operation.
> - **Lifetime**: a marker for "how long a borrow lasts", which makes sure that a borrowed thing is not thrown
>   away by its owner while it is still in use. Borrowing means using something for a while; it still belongs
>   to its owner.
> - **Concurrency**: one worker switching back and forth between several tasks, which looks like doing them
>   at the same time; parallelism is several workers really working at the same time.
> - **`unsafe`**: a small area with the safety rails taken off: the compiler no longer checks for you, and
>   when something goes wrong, it is your responsibility.

## Table of Contents

**Introduction**

This page: who the book is for, what you need before you start, how to read it, the chapters with a suggested
pace, how the chapters depend on one another, and what to do when you are stuck.
[Introduction](ch00-introduction.md)

You do not need to understand many of the names in the table of contents yet; each chapter explains them when
it gets there. First, meet the words that keep coming back.

> **📖 Glossary** (words that keep coming back in the table of contents)
> - **crate, Cargo and npm**: a crate is Rust's "package", a ready-made piece of code you can use; Cargo is
>   Rust's butler, which downloads dependencies, compiles and runs tests for you. On the JavaScript side, the
>   counterparts are npm's "packages" and the npm tool itself. A **dependency** is code written by somebody
>   else that your project uses.
> - **Module**: one of the "drawers" that keep code sorted into kinds.
> - **Keyword**: a word a language keeps for itself, with a fixed meaning.
> - **Generic**: a code template with blanks in it; you fill in the concrete types when you use it.
> - **Interface**: the TypeScript name for a "shape": it states which fields and which methods such an
>   object has.
> - **Union type**: a TypeScript annotation for "this value can be any one of these types".
>   **Discriminated union**: several kinds of object with different fields listed as "pick one", where a
>   common field (such as `kind`) shows which one it is.
> - **Closure**: a small function you can store and call later, which also remembers the variables it uses
>   from outside.
> - **Iterator**: a conveyor belt that hands out one item at a time until there are none left.
> - **Macro**: code that writes code, like a rubber stamp: before compiling, it stamps out an identical piece
>   of code for you.
> - **Memory**: where a program keeps its data while it runs; think of a row of numbered lockers.
> - **Garbage collection**: the cleaner inside the JavaScript engine (the program that runs JavaScript code).
>   Now and then it makes its rounds, and when it finds a value that nobody uses any more, it takes back the
>   memory. The part that does this job is called the garbage collector.
> - **WebAssembly**: a format for compiled programs that browsers and Node can both run. Rust code can be
>   compiled to it, so that functions written in Rust can be called from a web page and from Node.

### Part I — Foundations

**1. Introduction and Motivation 🟢**

Why learn Rust when you already write JavaScript: predictable performance, memory safety without a garbage collector (a part of the JavaScript engine that frees memory that nothing refers to any more), types the compiler enforces, WebAssembly (binary code that browsers and Node can run), the tools of your daily work that are already written in Rust — and when to stay with JavaScript. [Ch. 1 — Introduction and Motivation](ch01-introduction-and-motivation.md)

**2. Getting Started 🟢**

Installing Rust with rustup, the first program (`console.log` versus `println!`), `cargo new`, the project layout, Cargo side by side with npm, and reading command-line arguments and environment variables. [Ch. 2 — Getting Started](ch02-getting-started.md)

**2.1 Essential Keywords Reference (optional) 🟢**

Optional reading: the Rust keywords you will meet, grouped by purpose, each with a short example and the nearest JavaScript equivalent, with a few self-tests in between. [Ch. 2.1 — Essential Keywords Reference *(optional)*](ch02-1-essential-keywords-reference.md)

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

The idea everything else builds on: every value has one owner, assignment moves it, a reference (`&`, `&mut`) borrows it, and ownership replaces garbage collection. [Ch. 7 — Ownership and Borrowing](ch07-ownership-and-borrowing.md)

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

> **📖 Glossary** (words of Part II)
> - **Thread**: one independent line of work inside a program; think of it as a worker.
> - **Event loop**: JavaScript's dispatcher: your code lines up in a queue, and the loop takes one item at a
>   time to process.
> - **Worker**: a small program that works in the background in a browser or in Node.
> - **Channel**: a conveyor belt for parcels: put in at one end, taken out at the other.
> - **Async**: after starting something, not standing there waiting for it; coming back to deal with it when
>   it has a result.
> - **Promise**: JavaScript's "the result comes later" ticket.
> - **Future**: Rust's counterpart of the "order slip you get at the counter": it stands for something whose
>   result comes later.
> - **Testing**: writing code on purpose to check that other code does the right thing. **Test framework**:
>   the program that runs all your tests for you and reports "which passed, which failed"; the ones
>   JavaScript uses most are Jest and Vitest.
> - **Mock (stand-in)**: a fake part that stands in for the real one during a test.

### Part II — Async and Concurrency

**13. Concurrency 🔴**

Threads (independent sequences of steps inside one program) and how they differ from the event loop and Web Workers: starting one with `thread::spawn`, sharing a value with `Arc` and `Mutex`, passing messages through a channel, and why the compiler refuses a program in which two threads can corrupt the same value. [Ch. 13 — Concurrency](ch13-concurrency.md)

**13.1 Async Programming: Promises vs Futures 🔴**

Promises versus `Future` and `.await`, running several futures at once with `tokio::join!`, background tasks with `tokio::spawn`, and timeouts and cancellation. [Ch. 13.1 — Async Programming: Promises vs Futures](ch13-1-promises-vs-futures.md)

**14. Unsafe Rust and WebAssembly 🔴**

What `unsafe` is and when you need it, and how to compile Rust to WebAssembly and call it from JavaScript in the browser or in Node. [Ch. 14 — Unsafe Rust and WebAssembly](ch14-unsafe-rust-and-webassembly.md)

**14.1 Testing 🟡**

Jest and Vitest versus `#[test]`, `assert_eq!` and `cargo test`; tests next to the code or in a `tests/` folder; and using traits where JavaScript uses mocks. [Ch. 14.1 — Testing](ch14-1-testing.md)

> **📖 Glossary** (words of Part III)
> - **Migration**: rewriting a piece of code from one language into another. In this book, migrating means
>   rewriting JavaScript code as Rust code.
> - **Class**: JavaScript's way of packing data and functions together, from which you can create many
>   objects. **Inheritance**: letting one class use, just as it is, the code another class has already
>   written.
> - **Middleware**: a piece of code that sits between "a request comes in" and "the real handling".
> - **Route**: a rule on a server: "requests for this address go to this piece of code". **Express**: a
>   framework for writing web servers in JavaScript, that is, a set of tools that sets up the skeleton for
>   you.
> - **JSON**: a format for writing data as text.
> - **HTTP**: the set of rules by which a browser (or another program) and a web server exchange messages.
>   Sending an HTTP request is asking the server to do something.
> - **Backend service**: a program that runs on a server and does nothing but receive requests and send data
>   back, such as the part behind a web site that handles "logging in" and "placing an order".
> - **Build tool**: the program that does the work for you in the whole process of turning a project into a
>   program or package you can use. **Command line**: the way of operating a computer by typing text,
>   instead of clicking in windows with the mouse.
> - **Best practices**: the good ways of doing things that people agree on after trying them; following them
>   keeps you out of many pits.
> - **Formatter and lint tool**: a formatter tidies up the layout of your code for you; a lint tool finds the
>   places that are not well written.
> - **API**: the "service window" a program offers to other programs. **Capstone project**: the big project
>   at the end of a course, in which you use together everything you have learned.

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

The Rust tools next to the JavaScript ones you know: rustc and `tsc`, cargo and npm, rustfmt and Prettier, Clippy and ESLint, `cargo test` and Jest. [Ch. 16.2 — Rust Tooling for JavaScript Developers](ch16-2-rust-tooling-ecosystem.md)

> **📖 Glossary** (words of the last two parts)
> - **Serialize / deserialize**: packing data into text (JSON here) and unpacking that text back into data.
>   serde is the Rust crate in charge of both.
> - **API**: here, a service a server offers to the outside, such as "create a short link" or "delete a
>   short link". The caller sends a request by the rules; the server does the work and sends back a response.
> - **Command-line tool**: a small program you run in a terminal (a window where you type commands). You type
>   one command, it does one thing, and it prints the result.
> - **Crawler**: a program that visits web pages by itself and writes down what it finds. To *crawl* is to
>   visit a page and bring its content back.
> - **Status code**: a three-digit number at the start of a server's reply, for example `200` for success and
>   `404` for "there is no such thing".
> - **Timeout**: a time limit fixed in advance; when the time is up and the work is not done, you stop
>   waiting for it. **Retry**: trying again a little while after a failure.

### Capstone

**17. Capstone Project: Build a URL Shortener API 🟡**

A small web service that shortens URLs: the Express application you would write first, then the same service rebuilt in Rust with axum, step by step, with tests. [Ch. 17 — Capstone Project: Build a URL Shortener API](ch17-capstone-project.md)

**17.1 Capstone Project, Continued: Save to a File, Delete Short Links and More Tests 🟡**

The sequel to Chapter 17. There, all the links live in memory, and they are all gone as soon as the program
stops. This chapter first shows how the Express version saves its links as a JSON file, then gives the Rust
shortener the same ability: pack the links into text and save them in a file, and read them back at the next
start; add an endpoint for deleting a short link; and write a few more tests.
[Ch. 17.1 — Capstone Project, Continued: Save to a File, Delete Short Links and More Tests](ch17-1-capstone-next-steps.md)

### More Projects

**18. Project: Build a To-Do Command-Line Tool 🟡**

A small tool you can really use; it puts what you learned before together into one complete program. You see
the JavaScript version first, then rebuild it in Rust step by step: type `todo add "buy groceries"` and it
notes the task down; type `todo list` and it lists them all; type `todo done 2` and it marks the second one
as done; type `todo remove 1` and it deletes the first one. Everything is stored in a file `tasks.json`, so
nothing is lost when you close the terminal. Along the way you use structs, reading and writing files, an
error type of your own and reading command-line arguments, and at the end you write unit tests for them
(tests that check one small function).
[Ch. 18 — Project: Build a To-Do Command-Line Tool](ch18-project-todo-cli.md)

**19. Project: A Small Concurrent Web Crawler 🟡**

The second small project. You give it one page to start from; it fetches that page, finds the other pages of
the same site in it, fetches those too, and at the end reports which ones it got and which it did not.
Waiting for pages takes a long time, so it has to learn to send several requests at once: fetch many pages
at the same time with `join_all` (the counterpart of JavaScript's `Promise.all`); give each request a time
limit; retry after a failure; and limit how many requests run at the same time, so that you do not slow
down somebody else's site. At the end it shows how to crawl politely: read the site's `robots.txt` first (a
file many sites keep in their root directory, which says where not to crawl), do not crawl too fast, and say
who you are. [Ch. 19 — Project: A Small Concurrent Web Crawler](ch19-project-web-scraper.md)

## Pacing Guide

The times are rough estimates; if Rust is new to you, read the parts in order, because the chapters build on one another.

| Part | Chapters | Suggested time | What you can do at the end |
|---|---|---|---|
| Part I — Foundations | 1–12 | 12–16 hours | Write and run small Rust programs with structs, enums, `Vec` and `HashMap`; handle errors with `Result` and `?`; explain why the compiler refuses a value after it was moved |
| Part II — Async and Concurrency | 13–14 | 5–7 hours | Run code on several threads, write an `async` function, export a function to WebAssembly, and test your code with `cargo test` |
| Part III — Migration and Best Practices | 15–16 | 6–8 hours | Translate a typical JavaScript or TypeScript pattern into Rust, read and write JSON with serde, make HTTP requests with reqwest, and avoid the common mistakes |
| Capstone | 17, 17.1 | It varies; the point is to finish | Build and test a small web service — a URL shortener API — with axum; then make it save its links to a file and add an endpoint for deleting short links |
| More Projects | 18–19 | It varies; the point is to finish | Build two small programs that work, from scratch: a to-do command-line tool and a small concurrent web crawler |

## How the Chapters Depend on One Another

Reading in order is the safest way, but chapters are not all the same kind: some are the foundation of what
comes later, and if you skip them you cannot read on; others are only reference material, which you can look
at whenever you like. The next paragraphs separate the two kinds, and then say what to do if you want to get
to a topic quickly.

**Read in order: Chapters 3 to 12 of Part I.** These ten chapters form a chain, and later chapters use what
the earlier ones teach. Chapter 7 opens with the `Vec` and slices of Chapter 5; Chapter 9 teaches `Result` as
an enum from Chapter 6, and compares it with `Option`; Chapter 12 teaches iterators, which need the traits of
Chapter 10. Parts II and III are layered in the same way, and chapters are tied together more than their
titles suggest: testing (Chapter 14.1) needs the trait objects of Chapter 10 and the attributes of Chapter
12.1 (notes for the compiler, written inside `#[…]`); the capstone project (Chapter 17) needs the `Arc` and
`Mutex` of Chapter 13 and the `async` of Chapter 13.1. So read the first pass in the order of the table of
contents, and do not skip whole chapters.

**You can put these off:** the chapters below do not affect the chapter that comes right after them; come
back to them when you need them.

- **2.1 Essential Keywords Reference.** It is a reference table, and its title says "optional". When you
  meet a keyword you do not know, come back and look it up.
- **7.1 and 7.2.** They take ownership one level deeper, and they are marked 🔴. A rough read is enough the
  first time. But come back and finish them before Chapter 13: it uses `Arc`, `Mutex` and `'static` directly.
- **14.1 Testing.** It uses almost nothing beyond Part I. If you want to learn to write tests early, you can
  read it right after Part I. Only the section "Async Tests" needs Chapter 13.1; just skip that section for
  now.
- **16.1 Learning Path and Resources.** It is about what comes after this book. Do Chapter 17 before you
  read it, at the very least.
- **16.2 Rust Tooling for JavaScript Developers.** It is a reference table of tools. Once Rust is
  installed, you can look at it at any time; look up whichever tool you want to use.

**When to do the last four project chapters.** Chapter 17 and its sequel, Chapter 17.1, come after the three
parts because they use the most chapters: Chapter 13, Chapter 13.1, Chapter 14.1 and Chapter 15.1 all have
to be read first. Chapters 18 and 19 come after Chapter 17, but their content does not depend on it.
Chapter 18 uses what Part I teaches, plus Chapter 8.1 (adding dependencies), the tests of Chapter 14.1, the
command-line case study of Chapter 15 and the serde of Chapter 15.1, so once Part III is read, you can do it
before Chapter 17. Chapter 19 needs the `async` of Chapter 13.1 and the reqwest of Chapter 15.1; once those
two are read, you can do it.

**If you want to get to a topic quickly.** Chapter 1 can be read fast; it is about why to learn Rust. The
minimum is to make Part I solid first, especially Chapters 3 to 7, plus Chapter 9: the later chapters all
take these for granted, and they often also use the modules of Chapter 8 and the closures and iterators of
Chapter 12. When you come to a place that says a chapter has covered something, and you skipped that
chapter, go back and make it up.

**If you are not in a hurry.** Read in order and skip no chapter. The 🟡 chapters (the enums of Chapter 6,
the ownership of Chapter 7, the traits of Chapter 10) teach ideas that JavaScript does not have, so it is
normal to read them slowly; do the exercises before you go on. The 🔴 chapters need not be completely clear
on the first pass: if you can do the exercises, go on, and come back to read them thoroughly the second time.

## What to Do When You Are Stuck

Everybody gets stuck while learning to program: a piece of code does not compile, an exercise gives you no
idea where to start, a paragraph makes no sense even after reading it twice. This section is a fixed routine:
work through it from top to bottom. You do not need to remember it now; come back and look when you are stuck.

First, an analogy.

> **💡 Analogy**
> As said before, Rust's compiler is like a strict inspector. When the inspector sends a form back, it is not
> with a bare "no": the box with the problem is circled, a note says which form and which line it is, the
> reason for sending it back is written down, and when the inspector knows how to fix it, a slip of paper
> with the fix is attached.
>
> In program terms: the form you hand in is your code; what the inspector writes on the form is the compiler's
> error message; "which form, which line" is `--> src/main.rs:13:12`; the circled box is the `level` that the
> `^^^^^` points at; the reason is what comes after the colon on the first line; the slip of paper with the
> fix is the lines that start with `note:` or `help:`. Reading an error message means looking for these
> things in this order.

> **📖 Glossary** (terms of this section)
> - **Line number and column number**: the position of a line of code, counted from the top of the file, is
>   the line number; the position of a character within that line is the column number. The numbers in front
>   of every line in your editor are the line numbers.
> - **Error code**: the number the compiler gives each kind of error, such as `E0609`. The same problem has
>   the same number in anybody's program.
> - **Terminal**: a window in which you type one command and press Enter, and the computer runs that line.
>   Chapter 2 shows how to open it.
> - **Warning**: what the compiler says to tell you "there may be a problem here". A warning does not hold
>   the program back: it still compiles and runs. An error is different: until you fix it, the program
>   cannot be built.
> - **Panic**: the program compiled, but half-way through running it finds that it cannot go on, so it
>   prints an explanation and stops.
> - **Documentation**: the manual written for the people who use something. It records which methods a type
>   has and how to use a tool.
> - **Edition**: the set of language rules that Rust updates every few years, such as the 2024 edition.

### Reading an Error Message: Where to Look First

First look at a real error message. Go back to the second Rust block in the section "How to Read This Book",
delete the `//` at the start of the line marked ❌ together with the one space after it (the line is no longer
a comment then), and run again. The program no longer prints `Ada 100`; the compiler prints what is below.
Only the lines that talk about the problem are copied here.

```text
error[E0609]: no field `level` on type `Player`
  --> src/main.rs:13:12
   |
13 |     player.level = 3;
   |            ^^^^^ unknown field
   |
   = note: available fields are: `name`, `score`

For more information about this error, try `rustc --explain E0609`.
```

You do not have to read it from the first character to the last. However long an error message is, look for
four things, in this order.

1. **The place: the line that starts with `-->`.** `src/main.rs` is the name of the file; on your own Windows
   computer it is written `src\main.rs` — the slashes point the other way, but it is the same file. The
   `13:12` after it means "line 13, column 12". Line numbers are counted from the top; the column number
   says where the character that is the problem stands within its line. Your editor shows the line number in
   front of every line, so go to line 13 first. In the Rust Playground, the `-->` line is a link: click it,
   and the cursor in the editor jumps to the place of the error.
2. **What the arrow points at.** The `^^^^^` on the line under line 13 points at the `level` that is the
   problem. The problem is not always the very word the arrow points at, but it is always connected to it, so
   look at that word first.
3. **The first line: the error code and one sentence.** The `E0609` in `error[E0609]` is the error code;
   every kind of error has one number, and the number never changes. The sentence after the colon says what
   the problem is: the type `Player` has no field named `level`. If that sentence does not tell you enough,
   the error code can be looked up; "How to Look Things Up in the Documentation" below shows how.
4. **The lines that start with `note:` and `help:`.** At the end of an error message, the compiler often
   adds a few lines. Here `= note: available fields are: …` means "the fields that exist are `name` and
   `score`": one look tells you whether a field name is misspelled, or the field was never defined at all.
   When you see a line that starts with `help:`, it is usually a fix from the compiler; some of them contain
   the corrected code.

With these four found, one error message is all you need: the place tells you where to look, the arrow tells
you which word to look at, the first line tells you what is wrong, and `note:` and `help:` tell you which way
to change it. When you write code on your own computer with rust-analyzer installed (Chapter 2), the editor
does the same check automatically when you save a file, and marks the error right on the line that has the
problem.

There are three more things to know now, so that they do not alarm you when you meet them.

- **A dozen errors at once.** Look only at the top one, fix it, and compile again. The ones below are often
  caused by the first; once the first is fixed, they go away too.
- **`error` and `warning`.** What starts with `error` has to be fixed; until it is, the program does not
  compile. What starts with `warning` is a warning: the program still compiles and runs, but it is best to
  have a look, because what it points out is often a hidden problem.
- **The kind that shows up only when the program runs.** The program compiled, and half-way through running
  it stops. The screen shows the words `panicked at`, followed by a file name, a line number and a column
  number, and the next line is the reason. It is not the same thing as a compiler error: a compiler error
  means "you may not run"; this means "it stopped half-way". Find that line, and think about which value in
  it is not the one you wanted.

### Using the Rust Playground

Until Chapter 2, the Rust code of the book can be tried in the [Rust Playground](https://play.rust-lang.org/):
a Rust compiler that lives in a web page, so you need to install nothing on your own computer. Use it like
this:

1. Open the page. The editor already holds a short piece of example code. Select all of it, delete it, and
   paste in the code from the book, the whole block starting from the first comment line. Only when the line
   numbers match does the `src/main.rs:13:12` in an error message agree with the one in the book.
2. Click **RUN** at the top left. It compiles the code first, and runs it only when it compiles.
3. Look at the output pane (below the editor, or next to it). It has two parts. **Standard Error** holds
   what the compiler complains about, and the explanation a program prints when it stops half-way;
   **Standard Output** holds what the program prints. Every "prints …" in a comment of this book is found
   in that part.

The Rust blocks of the book that bring their own `fn main()` can be run just like this. Some blocks are only
the lines inside the `main` function, such as the first Rust block in "How to Read This Book". Pasted in as
it is, that one does not run: the compiler reports an error, because `let` cannot be written directly
outside a function. To run it on its own, first put those lines between a pair of `fn main() {` and `}`.
The `main` function is where a program starts running; Chapter 2 covers it.

Three things to know in advance save a lot of trouble.

- **Leave the settings as they are.** When the page opens, it already uses stable (Rust's official release),
  debug mode and the 2024 edition, and the code of the book is written for that edition. If you really want
  to change it, click the **…** button to the right of **STABLE** (the text that appears when the mouse is
  over it says Advanced compilation flags), and choose in the Edition field.
- **Your code stays.** The last code you typed is saved automatically in this browser. Close the page and
  open it next time, and it is still there; on another computer or in another browser, it does not come
  along.
- **You can share your code.** Click **SHARE** at the top right. It uploads your current code to GitHub (a
  public web site for storing code), stores it as a web page called a gist, and generates a link: anybody
  who gets that link can see your code. Do not share anything this way that you do not want others to see.

There are things it cannot do: it has no network access, each program gets only a limited running time, and
only the most common crates are available. So from Chapter 2 on, do the examples of the book on your own
computer. The Playground has one job: to let you run a few lines of code and see what happens, without
installing anything.

### How to Look Things Up in the Documentation

When you understand the error message but still do not know what to write, look it up in the documentation.
Rust's documentation is very complete; start by remembering how to look in these places.

- **Error codes: let the compiler explain.** Every error code has a page of its own: one sentence on what
  the error is, a wrong example, and a corrected one. The line For more information about this error at the
  end of the error message above asks you to run `rustc --explain E0609`; that is the page it means. Once
  Rust is installed, type that line in a terminal and the page is printed right there (it may be shown one
  screen at a time; press Space for the next screen); just replace `E0609` with your own error code.
  Without a terminal at hand, open the [Rust error index](https://doc.rust-lang.org/error_codes/error-index.html)
  and find your error code on the page. In the Rust Playground, the error code on the first line of an error
  is usually a link, and it opens the same page.
- **How to write something: the standard library documentation.** Everything Rust brings along, such as
  `String` and `Vec`, has every one of its methods in the
  [standard library documentation](https://doc.rust-lang.org/std/), each followed by a small example you
  can run. There is a search box at the top of the page: type the name of a method, and you jump to its
  page.
- **This book.** Many chapters end with a quick reference, and "See also" tells you the chapters that are
  related to them. When an error has to do with what a chapter teaches, go back to that chapter and read the
  section about it once more.

Chapter 16.1 has a complete table of which other documentation there is, and when to use each.

### Before You Ask Someone, Try This

Try the following in order, until the problem is solved.

1. **Read the error message to the end.** Especially the last lines: a line that starts with `help:` is
   often the fix itself. Change the code the way it says once, and compile again.
2. **Change one place at a time, and compile again after each change.** Change five places at once, and
   when the error message changes, you do not know which of them did it.
3. **Go back to where the book teaches the topic.** The error code tells you what kind of problem it is.
   Most chapters of the book have a section called "Common Mistakes", which collects the pits that chapter
   is most likely to make you fall into; read it once, and you will often recognize your own code in it.
4. **Make the example smaller.** Comment out your code a piece at a time (put `//` at the start of the
   line), and compile once after each piece. The piece after which the error disappears holds the cause.
   It works the other way round too: create a new, empty file, copy in only the lines that go wrong, and
   see whether the error is still reported. A program that reproduces the problem and is as small as can
   be is called a "minimal example"; it is also what you bring along when you ask somebody.
5. **Search for the exact text of the error message.** Paste the sentence after the colon of the first
   line as it is (you can replace the variable names you made up with other words), and add the word
   rust. For most error messages you meet, somebody got there first, and somebody has already answered.
6. **When a paragraph does not make sense, do something first.** Run the code of that paragraph, change
   a number or a name, and see how the result changes. If it still does not make sense, read on for now,
   and come back after doing the exercises of the chapter. When an exercise defeats you, open the
   solution and understand it; then close the solution and write it yourself from the beginning. Do not
   spend a whole day on one exercise: skip it for now, and try again in a couple of days.

When you really do ask somebody, bring three things along; then the other person does not have to guess, and
can help. First, the complete text of the error message: copy and paste it, do not take a screenshot. Second,
a minimal example that reproduces the problem: use the **SHARE** button of the Playground to generate a link.
Third, what you expected to happen, what actually happened, and what you have already tried. Where to ask:
the resources table in Chapter 16.1 lists the forum where you can ask questions.

A Chinese edition of this book is available too: a translation of this edition, written for readers with
no background in computing at all. Use the language switch (`EN / 中文`) at the top of the page to move
between the two.

***
