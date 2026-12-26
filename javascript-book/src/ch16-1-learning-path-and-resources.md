## Learning Path and Resources

> **What you'll learn:** a route for the weeks after this book — extend the capstone, read the parts of
> *The Rust Programming Language* that this book left out, practise with Rustlings and Exercism, then
> build a project of your own; which advanced topics to save for later and where each one is documented;
> what the official documentation is for; and a recap of the mistakes JavaScript developers make most.
>
> **Difficulty:** 🟢 Beginner

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Resource**: here, anything you can use while learning — a book, a website, exercises or a tool.
> - **Documentation**: the instructions written for the people who use something, saying how a tool is used or how a function is called. Each chapter of this book teaches you to write code; the documentation is the reference you open whenever you need it later.
> - **Official**: written and maintained by the Rust project, the group of people who develop the Rust language together.
> - **Standard library** (usually written `std`): the whole set of ready-made parts that comes with Rust, such as `String`, `Vec` and `HashMap`. Nothing to download: every Rust program can use them directly.
> - **crate**: Rust's word for a package. It may be a whole program, or a library for other people to use.
> - **Capstone project**: the URL shortener built in Chapter 17, which puts everything this book taught to use at once.
> - **Test**: a small program whose only job is to check that code is right. `cargo test` is the command that runs them.

This chapter teaches no new Rust. It is the map for the time after the book: what to do in the coming
weeks, what to leave for later, where the good documentation is, and which habits from JavaScript to
watch out for. If you have not built the URL shortener yet, do that first —
[Ch. 17 — Capstone Project: Build a URL Shortener API](ch17-capstone-project.md) — and come back here.

An analogy first.

> **💡 Analogy**
> Think of this book as a swimming course: the coach stands at the poolside and swims lap after lap with
> you. This chapter is the sheet of paper the coach hands you on the last day. It says: first get the
> strokes right in the pool you know, then learn a few strokes the course did not teach, then pick a route
> of your own and swim it. It also says: which manual to open when you get a cramp, and which bad habits
> from teaching yourself to swim you need to unlearn.
>
> In program terms: getting the strokes right is changing the capstone project of Chapter 17; learning
> new strokes is reading *The Rust Programming Language*; picking your own route is building a project of
> your own; the manuals are the official documentation coming up below; the bad habits are the ones
> brought from JavaScript.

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

**Checklist for this stage.** Each item says what counts as done. Do all of them before Stage 2.

- **Links in a file**: stop the server with `Ctrl+C` and start it again. The short links made last time
  still redirect, and their visit counts are still there.
- **Clients choose the code**: when the request that creates a link carries an `id`, use it; when that
  code is already taken, answer with the status code 409 ("Conflict").
- **The delete endpoint**: delete a link with `DELETE /links/{id}`. Visiting that code afterwards gives
  404 ("Not Found"); deleting it a second time gives 404 too.
- **The source file split**: split the one source file into a library crate (the half that only holds
  code for others to call and cannot run on its own), with a module each for the data types, the store
  and the handlers. Run `cargo test` after each piece you move; it is done only when all of them pass.
- **Reading the environment**: read the port from an environment variable. When it is not set, use a
  default, and write a test that proves it.

"Saving to a file", "the delete endpoint" and their tests are what
[Ch. 17.1 — Capstone Project, Continued: Save to a File, Delete Short Links and More Tests](ch17-1-capstone-next-steps.md)
walks you through, step by step. Try them yourself for a day or two before you read it: by then you know
how *you* did it, and comparing the two is where the gain is.

For that final rebuild, do not open the editor yet. Take a sheet of paper first and write down three
things: which kinds of data there are (structs and enums), which routes there are (the rule of which
request goes to which function), and which handler each route calls. That sheet is your design. While
you write the code, work from that sheet alone and do not open the book; wherever you get stuck, make a
note on the sheet. That is the part to reread before your next rebuild.

### Stage 2 — Continue: Read What This Book Left Out (Weeks 2–3)

*The Rust Programming Language* — "the Book" — is the official introduction, free at
[doc.rust-lang.org/book](https://doc.rust-lang.org/book/) and sold in print. It is the book the Rust
project points beginners to, so it is also the shared vocabulary: when a post says "the Book" or names
one of its chapters, this is what it means. This book taught most of it from a JavaScript angle:
ownership, structs, enums, modules, collections, errors, generics, closures and iterators are Chapters
3 to 12 here, and tests are Chapter 14.1. Open those parts only when a topic feels shaky, and read
these instead, by title:

- **Smart Pointers.** `Box<T>` for a value on the heap, the `Deref` trait that lets a smart pointer be
  used where the value inside it is expected, and `Drop` (which says what happens when a value is
  dropped). Chapter 7.1 covered the shared pointers `Rc`, `RefCell`, `Arc` and `Weak`; the Book's
  chapter adds the rest.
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

**Checklist for this stage.**

- **Run every chapter you read**: type the Book's examples into an empty project made with `cargo new`
  and run them. Then change one value, guess how the output changes, and run to confirm.
- **Close the Book and write three sentences**: which problem the chapter solves, which means it uses,
  and when you should not use it. If you cannot write them, you have not understood it yet: go back and
  reread that section.
- **Build the two projects before you read them**: each project opens with a paragraph that says what it
  does. Read that paragraph, close the Book and build it yourself; only when you are stuck for more than
  half an hour, look at the section for that step. Afterwards compare: where does the Book's way differ
  from yours, and why.
- **Compare with this book once**: reread the sentences in
  [Ch. 7.1 — Shared Values: Rc, RefCell, and Arc](ch07-1-shared-values-smart-pointers.md) that you did not
  fully understand at the time, then read the paragraphs of the Book's *Smart Pointers* about the same
  thing. Reading the two side by side is faster than reading either alone.

When you open the Book's table of contents, you probably want to know which chapters you can skip. The
table below lists, by the titles of the Book's chapters, where this book covers each one. It goes by
title rather than by number because the numbers change when the Book is revised, while the titles usually
stay. The rows that say "not covered" or "partly covered" are the ones to read in Stage 2.

| Chapter of the Book (look it up by title) | Where this book covers it |
|---|---|
| Getting Started | [Ch. 2 — Getting Started](ch02-getting-started.md) |
| Programming a Guessing Game | Not covered on its own. It strings the material of Chapters 3 and 4 into a small game, so you can read it straight away |
| Common Programming Concepts | [Ch. 3 — Built-in Types and Variables](ch03-built-in-types-and-variables.md), [Ch. 4 — Control Flow](ch04-control-flow.md) |
| Understanding Ownership | [Ch. 7 — Ownership and Borrowing](ch07-ownership-and-borrowing.md), [Ch. 7.2 — Lifetimes Deep Dive](ch07-2-lifetimes-deep-dive.md) |
| Using Structs to Structure Related Data | [Ch. 5 — Data Structures and Collections](ch05-data-structures-and-collections.md) |
| Enums and Pattern Matching | [Ch. 6 — Enums and Pattern Matching](ch06-enums-and-pattern-matching.md), [Ch. 6.1 — Exhaustive Matching and Null Safety](ch06-1-exhaustive-matching-and-null-safety.md) |
| Packages, Crates, and Modules | [Ch. 8 — Crates and Modules](ch08-crates-and-modules.md) |
| Common Collections | [Ch. 5 — Data Structures and Collections](ch05-data-structures-and-collections.md); strings are in [Ch. 3 — Built-in Types and Variables](ch03-built-in-types-and-variables.md) |
| Error Handling | [Ch. 9 — Error Handling](ch09-error-handling.md), [Ch. 9.1 — Crate-Level Error Types and Result Aliases](ch09-1-crate-level-error-types-and-result-alias.md) |
| Generic Types, Traits, and Lifetimes | [Ch. 10 — Traits and Generics](ch10-traits-and-generics.md), [Ch. 10.1 — Generic Constraints](ch10-1-generic-constraints.md), [Ch. 7.2 — Lifetimes Deep Dive](ch07-2-lifetimes-deep-dive.md) |
| Writing Automated Tests | [Ch. 14.1 — Testing](ch14-1-testing.md) |
| An I/O Project: Building a Command Line Program | Not covered; read it. The project of the same kind in this book is [Ch. 18 — Project: Build a To-Do Command-Line Tool](ch18-project-todo-cli.md) |
| Functional Language Features: Iterators and Closures | [Ch. 12 — Closures and Iterators](ch12-closures-and-iterators.md) |
| More about Cargo and Crates.io | [Ch. 8.1 — Package Management: Cargo vs npm](ch08-1-package-management-cargo-vs-npm.md), [Ch. 16.2 — Rust Tooling for JavaScript Developers](ch16-2-rust-tooling-ecosystem.md); the section on release profiles is not in this book |
| Smart Pointers | Partly covered: [Ch. 7.1 — Shared Values: Rc, RefCell, and Arc](ch07-1-shared-values-smart-pointers.md); read the rest |
| Fearless Concurrency | [Ch. 13 — Concurrency](ch13-concurrency.md). Chapter 13 covers all of it, only with JavaScript as the comparison throughout; Stage 2 still recommends reading it once |
| Fundamentals of Asynchronous Programming: Async, Await, Futures, and Streams | Partly covered: [Ch. 13.1 — Async Programming: Promises vs Futures](ch13-1-promises-vs-futures.md); read it for streams and the traits |
| Object Oriented Programming Features | Partly covered: trait objects are in [Ch. 10 — Traits and Generics](ch10-traits-and-generics.md), turning classes and inheritance into traits is in [Ch. 15 — Migration Patterns and Case Studies](ch15-migration-patterns-and-case-studies.md) |
| Patterns and Matching | [Ch. 6 — Enums and Pattern Matching](ch06-enums-and-pattern-matching.md), [Ch. 2.1 — Essential Keywords Reference *(optional)*](ch02-1-essential-keywords-reference.md); read it for the full pattern syntax |
| Advanced Features | Partly covered: `unsafe` in [Ch. 14 — Unsafe Rust and WebAssembly](ch14-unsafe-rust-and-webassembly.md), `macro_rules!` in [Ch. 12.1 — Macros Primer](ch12-1-macros-primer.md), associated types and the newtype pattern in [Ch. 10.1 — Generic Constraints](ch10-1-generic-constraints.md), type aliases in [Ch. 9.1 — Crate-Level Error Types and Result Aliases](ch09-1-crate-level-error-types-and-result-alias.md); read the rest |
| Final Project: Building a Multithreaded Web Server | Not covered; read it. This book's own capstone project is [Ch. 17 — Capstone Project: Build a URL Shortener API](ch17-capstone-project.md) |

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

What the four commands mean: `cargo install rustlings` downloads Rustlings and compiles it (turns the
source code into a program you can run); `rustlings init` creates a folder called `rustlings` and puts
the exercises in it; `cd rustlings` goes into that folder; and `rustlings` on its own starts the
exercises — whenever you save a file, it checks the current exercise again automatically. The setup may
change: before you start, go by what the website says that day.

If an exercise takes more than a few minutes, go back to the chapter here that covers the topic.

A few more things are worth knowing while you do Rustlings:

- The exercises are sorted by topic into subfolders under `exercises/`. Each topic also has a
  `README.md` that says what to read first; read it before you start.
- The places to change are marked: a capital `TODO` in a comment ("to do"), and a `todo!()` left in the
  code (a macro that stops the program with an error when the program reaches it). Search a file for
  `todo` with the search set to ignore case, and you find both marks.
- Besides `h` and `l` there are two more keys. Select an exercise in the list and press `c` to jump to
  it, so you can skip one for now or go back to an earlier one; press `r` to reset its file and its
  progress to the untouched state.
- If it does not check again automatically when you save (this can happen in some containers and virtual
  machines), start it with `rustlings --manual-run` instead, and press `r` in the terminal to run the
  current exercise again by hand. That `r` means "run again"; it is not the `r` of the list.
- On Windows, the Rustlings website recommends Windows Terminal (Microsoft's terminal program).

**Exercism** ([exercism.org/tracks/rust](https://exercism.org/tracks/rust)) is a free website with
exercises for many programming languages. The Rust track has exercises of growing size, each a small
project with tests that your solution must pass. Your code is analysed automatically, and you can
submit a solution for feedback from volunteers. Start with the easy ones even if they look trivial:
the point is to write Rust until the syntax is automatic.

**Checklist for this stage.**

- **Follow the order Rustlings sets**: the order it walks you through when it starts is arranged for
  newcomers; later exercises use what the earlier ones taught.
- **Think before you ask**: try each exercise for a few minutes on your own. Stuck? Press `h` for a
  hint. If the hint does not help either, go back to the chapter here that covers the topic, read it and
  come back.
- **Really stuck? Skip it for now**: press `l` to open the exercise list, select the next one and press
  `c` to jump to it. Come back to the skipped one in a day or two; do not spend a whole day on one
  exercise.
- **Finish Rustlings, then go to Exercism**: start with the easiest exercises, even if they make you
  laugh.
- **Submit every Exercism exercise twice**: the first time to get the tests passing. Once you submit, a
  program analyses your code at once and comments where it has something to say; you can also ask a
  mentor (a volunteer who gives feedback) to look, but there is a queue, and waiting a few hours or even
  days is normal. When the comments arrive, change the code accordingly and submit again.
- **Write one exercise in two versions**: one with a `for` loop, one with an iterator chain
  ([Ch. 12 — Closures and Iterators](ch12-closures-and-iterators.md)). When both give the same answer,
  you know which style you prefer.

There is only one criterion for done: when you see an exercise, the first thing that comes to mind is
"which types do I need", not "which line do I start on".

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

**Checklist for this stage.** Once you have started, go in this order:

1. **Write three sentences first**: what it reads, and from where (the input); what it writes (the
   output); and what it does not do. The narrower the first version, the better; the "does not do" items
   can wait for the next project.
2. **Write the types, then the function names**: put the data into structs and enums; in `main`, write
   the names of the functions you plan to call, and leave the functions themselves unwritten. Then run
   `cargo check`: the compiler reports every function that does not exist yet (`E0425`, cannot find
   function). That list of errors is your to-do list: cross one off as you write each function.
3. **Get one minimal path working first**: only the "read, process, write" line, until it runs. Every
   other feature waits until that line works.
4. **Add a test before each feature**: write a test that fails first, then the code that makes it pass
   ([Ch. 14.1 — Testing](ch14-1-testing.md)).
5. **Run three commands before you stop for the day**: `cargo fmt`, `cargo clippy` and `cargo test`.
   Commit when all three are clean.
6. **When it is done, write a `README.md`**: how to install it, how to use it, and two examples. Write it
   so that someone else — or you in three months — can get the program running from it alone.

If you do not know what to pick, the three chapters after Chapter 17 are ready-made models.
[Ch. 17.1 — Capstone Project, Continued: Save to a File, Delete Short Links and More Tests](ch17-1-capstone-next-steps.md)
takes the capstone project one step further;
[Ch. 18 — Project: Build a To-Do Command-Line Tool](ch18-project-todo-cli.md) and
[Ch. 19 — Project: A Small Concurrent Web Crawler](ch19-project-web-scraper.md) each walk you through a
small, usable project from start to finish. After following one, change it into a version of your own —
a different place to store the data, one more command, one more kind of page to fetch — and that is
your first project.

***

## Advanced Topics to Look at Later

> **📖 Glossary** (terms of this section)
> - **Macro**: code that writes code. It is like a rubber stamp: before compiling, it stamps out an identical piece of code for you. Chapter 12.1 covered macros written with `macro_rules!`.
> - **Heap**: the large store whose space a program asks for only while it runs — plenty of room, but every request has to be recorded. The data of `Box`, `String` and `Vec` lives here.
> - **Allocator**: the manager of that store, who hands out space and takes it back when it is no longer used.
> - **Embedded**: writing programs for the chips inside small devices, such as a microwave oven or a sensor. These chips usually have no operating system.
> - **Emulator**: a program that pretends, on your computer, to be that chip. With one, you can try things without buying hardware.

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
  trait `GlobalAlloc` you can replace the default one with another. Which allocator the default one is,
  the standard library documentation leaves unspecified (its word is *unspecified*); you do not need to
  know it for everyday programming. You replace it for one that serves your program better (measure it),
  or for a platform without an operating system. Look into this when a profiler shows that allocating
  costs; `std::alloc` in the standard library documentation explains how.
- **Embedded Rust and `no_std`.** `#![no_std]` turns the standard library off: only `core`, the part
  that needs neither an operating system nor a heap, is left. The types and the ownership rules stay
  the same; files, networking and threads go away. [The Embedded Rust Book](https://doc.rust-lang.org/embedded-book/)
  starts with an emulator, so you can try it without buying hardware.
- **Advanced traits and types.** The Book's *Advanced Features* has what Chapter 10.1 left out: fully
  qualified syntax such as `<Article as Summary>::summarize()` for when two traits share a method name,
  supertraits, the never type `!` (a type that never has a value), dynamically sized types and the
  `Sized` bound, and function pointers such as `fn(i32) -> i32`. Beyond the Book: const generics
  (`[T; N]`) and generic associated types.

The table below says more concretely when each item's turn comes and where to take the first step. The
chapter numbers are this book's; the titles in italics are chapters and sections of the Book.

| Topic | When its turn comes | What to know first, and the first step |
|---|---|---|
| Macros | the same boilerplate is already repeated on a third type; or you want a `#[derive(...)]` of your own | Know [Ch. 12.1 — Macros Primer](ch12-1-macros-primer.md) well. Then follow the Book's *Macros* section to write your first derive macro: it has you build two crates, one for the trait and one for the macro itself, and ends with `#[derive(HelloMacro)]` making a struct announce its own name |
| `unsafe` in depth | you need to call a C library; or you measured, and the standard library's checks really do slow the program down at a hot spot | Know [Ch. 14 — Unsafe Rust and WebAssembly](ch14-unsafe-rust-and-webassembly.md) and the borrowing rules ([Ch. 7 — Ownership and Borrowing](ch07-ownership-and-borrowing.md)) well. Then read the Book's *Unsafe Rust* section and install Miri as it says. Miri is an official tool: it runs your program or your tests and looks specifically for places where `unsafe` code breaks the rules. It needs the nightly toolchain (the experimental release that comes out once a day; Chapter 16.2 covered it) |
| Inside async | you need to write a `Future` of your own, a timer for example; or a future that should complete never does | Know [Ch. 13.1 — Async Programming: Promises vs Futures](ch13-1-promises-vs-futures.md) well. Then read the Book's *A Closer Look at the Traits for Async*: it has three sections, on the `Future` trait, on the `Pin` type and on the `Stream` trait. The async book is being rewritten, and its own front page says that it is work in progress, that much is missing, and that what exists is a bit rough. Read it with the Book at your side |
| Allocators | you measured, and allocating costs time; or the program has to run on a platform without an operating system | Know ownership well (Chapter 7), and remember that the data of a `String` or a `Vec` lives on the heap. Then open [the documentation of `std::alloc`](https://doc.rust-lang.org/std/alloc/index.html) and look at the `#[global_allocator]` example: it is only a thin shell around the system allocator `System`, which still does the work of handing memory out and taking it back. Type it out once, and you know at which layer to step in |
| Embedded Rust and `no_std` | you have a small development board in your hands; or you want the library you are writing to be usable on small devices too | Know [Ch. 14 — Unsafe Rust and WebAssembly](ch14-unsafe-rust-and-webassembly.md) well. Then start at *Getting started* in [The Embedded Rust Book](https://doc.rust-lang.org/embedded-book/): it gets the first program running on the QEMU emulator before anything else; only the section on hardware needs a real device |
| Advanced traits and types | two traits have methods with the same name, and the compiler reports an error that several methods with that name are available; or you want a type that "never has a value", to mark a branch that cannot happen | Know [Ch. 10 — Traits and Generics](ch10-traits-and-generics.md) and [Ch. 10.1 — Generic Constraints](ch10-1-generic-constraints.md) well. Then read the section *Disambiguating Between Identically Named Methods* in *Advanced Traits*, and *The Never Type That Never Returns* in *Advanced Types* |

***

## Official Documentation and Resources

> **📖 Glossary** (terms of this table)
> - **The Reference**: the document that lists the rules of the Rust language one by one. It is not an introduction; it is for looking rules up.
> - **Newsletter**: an email that arrives regularly and sums up the news of the week.
> - **Forum**: a question-and-answer notice board on the web. You post a question, and whoever sees it answers; old questions and answers stay, so you can search first.
> - **Community**: the people who use and develop Rust and talk to each other on the web, including the places where they talk.
> - **Rust Playground**: a Rust compiler in a web page. Open the page, write a few lines and run them, without installing anything on your own machine.

The Rust project publishes its documentation on one site, `doc.rust-lang.org`, and `rustup` installs a
copy on your machine: `rustup doc --book`, `rustup doc --std` and `rustup doc --reference` open the
Book, the standard library documentation and the Reference in your browser, without a network connection.

The same installation brings offline copies of a few more books: `rustup doc --rust-by-example` opens
Rust by Example, `rustup doc --nomicon` opens The Rustonomicon and `rustup doc --embedded-book` opens
The Embedded Rust Book. `rustup doc --help` lists every book this command can open.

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

> **💡 Analogy**
> The standard library documentation is like a dictionary. Nobody reads it from the first page to the
> last; you turn to the word you need. Each entry also lists "see also" at the end, which corresponds to
> the list on a trait's page of which types implement it. Asking on the forum is like going to the
> doctor: bring the whole set of symptoms (the whole error message) and say clearly when it hurts (the
> small program that reproduces the problem), and only then can others help.
>
> In program terms: the dictionary is the standard library documentation; turning to a word is typing
> into the search box; the "see also" of an entry is the implementers list on a trait's page; "bringing
> the symptoms" is pasting the whole error message.

For the JavaScript side of Rust there are two more books. [Rust and WebAssembly](https://rustwasm.github.io/docs/book/)
describes how to use the two together, in a tutorial that builds a Game of Life and publishes it to
npm — the next step after Chapter 14. A banner on that site says it is no longer maintained, but its
pages are still online. [The `wasm-bindgen` Guide](https://wasm-bindgen.github.io/wasm-bindgen/)
is the reference for `#[wasm_bindgen]` and for the types that cross the border between Rust and
JavaScript.

### Going Deeper

> **📖 Glossary** (terms of this section)
> - **Signature**: the name of a function or method, the parameters it takes (each with its type) and the type it returns, written together on the first line.
> - **Generics**: code templates with blanks in them, where the concrete types are filled in at use (Chapter 10).
> - **Associated type**: a blank left in a trait, filled in with a concrete type when the trait is implemented (Chapter 10.1).
> - **Assert**: a check that says "I claim this holds". When it does not hold, the program panics.

> **💡 Analogy**
> Every entry of a dictionary is laid out the same way: first the part of speech, then the definition;
> where a word is easy to misread or misuse, a [Note] marks it separately; and at the end come one or
> two example sentences, so that you see the word in a sentence. Learn to read one entry, and the next
> page needs no new learning.
>
> In program terms: the page of each method in the standard library documentation is made of fixed
> parts as well. The first line is the signature, which is the part of speech; next comes a paragraph of
> description, the definition; the dangerous parts get a `Panics` section of their own, the [Note]; and
> last comes `Examples`, the example sentences.

"Search, do not browse" is easy to say; open a page for real, and it is often a signature you cannot
read plus a few paragraphs. The standard library documentation was compared to a dictionary above;
this section is about how to read one entry. Take `remove` on `Vec` as the example: open
[the page of `Vec`](https://doc.rust-lang.org/std/vec/struct.Vec.html), click `remove` in the long
list of methods, and the page jumps to its section. From top to bottom, the section has four parts.

1. **Signature**: `pub fn remove(&mut self, index: usize) -> T`. Read it from left to right. The leading
   `pub fn` says that this is a public function (that is what `pub` means; Chapter 8) named `remove`.
   `&mut self` says that it borrows the `Vec` to change it (a mutable reference, Chapter 7), because it
   has to move the elements. `index: usize` says that you hand it a `usize`, that is, a non-negative
   integer. The final `-> T` says that it returns a `T`: the value itself, of the type the `Vec` holds.
2. **Description**: the first sentence is "Removes and returns the element at position `index` within the
   vector, shifting all elements after it to the left." The `Note:` below reminds you: moving elements
   takes time, and the longer the list, the slower; when the order does not have to be kept, use
   `swap_remove`. A `Note` like this is the part most worth reading: it says when not to use the method.
3. **`Panics`**: one sentence only: "Panics if `index` is out of bounds." Whatever method you read,
   look for this section first: it tells you in advance when the method stops the program.
4. **`Examples`**: the example is only a few lines; apart from one `let` that prepares the data, it is
   all `assert_eq!(left, right)`: an assertion that the two sides are equal, and a panic when they are
   not (Chapter 14.1 used it in tests). Nearly all examples in the documentation are written this way,
   without `fn main` and without printing, because before a release they are run as tests, one by one,
   automatically.

Trying what the page says with your own hands sticks better than reading it ten times:

```rust
// Rust — trying what the documentation page says, with your own hands
fn main() {
    let mut queue = vec!["Ada", "Grace", "Linus"];
    let first = queue.remove(0);          // removes the element at index 0 and returns it; the elements after it move up
    println!("{first} {:?}", queue);      // Ada ["Grace", "Linus"]
    println!("{:?}", queue.get(10));      // None — the page of get says: out of bounds gives None
    println!("{}", queue.len());          // 2
    // queue.remove(10);                  // ❌ the page says "panics if index is out of bounds", and it does: removal index (is 10) should be < len (is 2)
}
```

What the Rust code above does: `queue.remove(0)` takes the element at the front, `"Ada"`, and hands it
to the variable `first`; the two that remain move up, so the queue printed is `["Grace", "Linus"]`.
`queue.get(10)` is another method; its page says that an index out of bounds gives `None`, so this
prints `None` and the program does not stop. The last line is commented out: remove the comment and run
it, and the program panics; the `removal index (is 10)` and `len (is 2)` in the panic message are what
the page's "Panics if `index` is out of bounds" looks like for this one call.

Sometimes the signature does not make sense, for example that of `get`:
`pub fn get<I>(&self, index: I) -> Option<&<I as SliceIndex<[T]>>::Output>`, followed by half a line of
`where`. The `<I>` is a generic, the `::Output` an associated type. When you cannot read it, jump to its
`Examples` first:

```rust
// Rust — the example from the page of get, copied as it is
let v = [10, 40, 30];
assert_eq!(Some(&40), v.get(1));
assert_eq!(Some(&[10, 40][..]), v.get(0..2));
assert_eq!(None, v.get(3));
assert_eq!(None, v.get(0..4));
```

The example shows the two uses of `get`. Hand it an index, `v.get(1)` for example, and it returns an
element; hand it a range, `v.get(0..2)`, and it returns a short section. Out of bounds, both return
`None`: `v.get(3)` and `v.get(0..4)` both do. The long string in the signature exists so that one and
the same method can take both. The rule: the use you see most often in the examples is the one you need
now; the rest can wait until you need it, and then you look back at the signature.

Further down the page of a type there are more large sections. **Implementations** holds all of its own
methods. For `Vec`, an extra section sits next to it, `Methods from Deref<Target = [T]>`: the methods
it lists really belong to the slice (Chapter 7), but a `Vec` can be used as a slice, so they are listed
here too. **Trait Implementations** lists the traits it implements, each name a link to that trait's
page. The Auto Trait Implementations and Blanket Implementations further down can be skipped for now.

So to look up a method, you do not need the whole page; search in this order: the signature first, then
`Panics`, and `Examples` last.

***

## Pitfalls for JavaScript Developers: A Recap

> **📖 Glossary** (terms of this table)
> - **Falsy**: a value that JavaScript treats as "not true" in an `if`, such as `0`, the empty string `""` and `null`.
> - **Panic**: the program reports an error and stops. Rust does this when something that should not happen does, an index out of bounds for example.
> - **Debug build**: the version `cargo build` makes by default, with extra checks, meant for use while developing.
> - **Borrow checker**: the part of the compiler that checks the borrowing rules.
> - **Lazy**: it notes what to do first, and only acts when the result is really needed.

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
| a variable keeps working after you passed its object to a function | assignment moves a value; borrow it with `&` instead | [Ch. 7 — Ownership and Borrowing](ch07-ownership-and-borrowing.md) |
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
    // if more {                               // ❌ error[E0308]: mismatched types (expected `bool`, found `i32`)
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
    // println!("{}", email.to_uppercase());  // ❌ error[E0599]: no method named `to_uppercase` found for enum `Option<T>` in the current scope
    println!("{}", email.unwrap_or("no email"));         // ✅ "no value" is a case you write out
}
```

What the Rust code above does: `visits` is still the string `"3"`, but Rust does not convert for you,
so `visits + 1` does not compile at all (`E0369`). The way out is `visits.parse::<i32>()`: say
explicitly "parse it into an `i32`", put 0 in its place with `unwrap_or(0)` when it does not parse, and
then add 1. `if more {` does not work either, because the condition has to be a `bool` (`E0308`); write
`more > 0`. A string cannot be indexed (`E0277`); take its characters one at a time with `chars()`, and
`.next()` gives the first one, `Some('A')`. `email` has the type `Option<&str>` and the value `None`;
`Option` has no method `to_uppercase` (`E0599`), so you have to deal with "maybe there is a value, maybe
there is not" first — here `unwrap_or("no email")` gives the answer for when there is no value.

Running the Rust program prints `some visits`, `Some('A')` and `no email`. If you could explain all four
❌ lines, you are ready for the route above.

### Habits the Compiler Lets Through: Let Clippy Find Them

> **📖 Glossary** (terms of this section)
> - **Clippy**: the linter that comes with Rust. It picks out code that is not idiomatic and warns, but the program still compiles and runs. Chapter 16.2 goes into it.
> - **Warning**: a line from a tool saying "this is not written well". It is not an error: the program still compiles and runs.
> - **Lint**: one of the rules a linter works with. Each Clippy lint has a name, such as the `clippy::unnecessary_unwrap` you meet in this section.

The compiler lets none of the four habits above through. The troublesome kind is another: habits that
compile and run in Rust without a word. "Check the flag first, then take the value" is one. When a
JavaScript programmer does not want to throw an exception, the function often returns an object with a
flag on it:

```js
// JavaScript — a function returns "found or not found"; the caller checks the flag first, then takes the value
const SCORES = { ada: 90, grace: 85 };        // the score table: an object, names on the left, scores on the right

function lookup(name) {
  if (name in SCORES) {                       // in: asks "is there an entry called name in the table?"
    return { ok: true, score: SCORES[name] }; // found: return an object with the score
  }
  return { ok: false, error: name + " has no score yet" };   // not found: return an object with an error
}

for (const name of ["ada", "linus"]) {
  const result = lookup(name);
  if (result.ok) {                            // step one: check the flag
    console.log(result.score);                // step two: take the value — 90
  } else {
    console.log(result.error);                // linus has no score yet
  }
}
console.log(lookup("linus").score);           // the value taken without checking the flag: undefined
```

This style has two holes. First, nothing stops you from reading `score` without looking at `ok`, as in
the last line. Second, "checking the flag" and "taking the value" are two steps, and several lines may
lie between them; when the code changes later, it is easy to move one step away and leave the other
where it was. Bring the habit to Rust, and this is what you write:

```rust
// Rust — the first draft translated from that idea: it compiles, and it runs
use std::collections::HashMap;

fn lookup(scores: &HashMap<&str, u32>, name: &str) -> Result<u32, String> {
    match scores.get(name) {
        Some(score) => Ok(*score),
        None => Err(format!("{name} has no score yet")),
    }
}

fn main() {
    let scores = HashMap::from([("ada", 90), ("grace", 85)]);
    for name in ["ada", "linus"] {
        let result = lookup(&scores, name);
        if result.is_ok() {                                   // step one: ask "is it Ok?"
            println!("{}", result.unwrap());                  // step two: pull the value out by force — 90
        } else {
            println!("{}", result.unwrap_err());              // when not found: pull the message out by force
        }
    }
}
```

What the Rust code above does: the score table is a `HashMap` this time (a table you look up by key;
Chapter 5). The function `lookup` returns `Result<u32, String>` (Chapter 9): `Ok(score)` when the name
was found, `Err(message)` when it was not. `scores.get(name)` returns `None` when it finds nothing, so
the two arms of the `match` are exactly the two cases; in the `Some(score)` arm, `score` is a reference,
and `*score` is the score it points to. `main` looks up `"ada"` and `"linus"` in turn.
`result.is_ok()` asks "is this an `Ok`?" and gets `true` or `false` back. If it is an `Ok`,
`result.unwrap()` pulls the score out by force and prints it; if not, `result.unwrap_err()` pulls the
message out by force and prints it. Run it, and it prints `90` first, then `linus has no score yet`.

This code has no bug, yet it is the same old story: `is_ok()` and `unwrap()` are two steps, and neither
is tied to the other. If someone deletes the `is_ok()` step, the program does not quietly hand out an
`undefined`; it panics when it reaches `unwrap()`. That is better, but the program changed this way is
still wrong, and you only find out when it runs. The compiler cannot see anything wrong here; Clippy
can. Here is what it prints in a project made with `cargo new scores`: save the whole code block above,
first line of comment included, as `src/main.rs`, and run `cargo clippy`. The path is shown as on macOS
and Linux; on Windows it prints `src\main.rs`. The `…` stands for the parts that change with the
version and the machine, and the second warning is left out. Clippy's wording varies a little from
version to version, so the sentences you see may differ by a few words: go by what is on your own
screen.

```bash
$ cargo clippy
```

```text
    Checking scores v0.1.0 (…)
warning: called `unwrap` on `result` after checking its variant with `is_ok`
  --> src/main.rs:16:28
   |
15 |         if result.is_ok() {                                   // step one: ask "is it Ok?"
   |         ----------------- help: try: `if let Ok(<item>) = result`
16 |             println!("{}", result.unwrap());                  // step two: pull the value out by force — 90
   |                            ^^^^^^^^^^^^^^^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-…/index.html#unnecessary_unwrap
   = note: `#[warn(clippy::unnecessary_unwrap)]` on by default

…

warning: `scores` (bin "scores") generated 2 warnings
    Finished `dev` profile [unoptimized + debuginfo] target/s in …
```

You need not read the whole thing; look at three places. The `src/main.rs:16:28` on the `-->` line
means line 16, column 28: exactly where `result.unwrap()` is. The `warning:` at the start states the
problem in one sentence: the code checked whether the value is an `Ok`, and then calls `unwrap` anyway.
The most important line is the one with `help: try:`: it gives the fix directly, `if let Ok(<item>) =
result`. `<item>` is a placeholder; you pick the name for the value taken out.

What Clippy means: since you split "it is an `Ok`" from "it is not", let each case carry its own value.
Its suggestion says `if let`; here both cases have work to do, so a `match` writes it up more neatly and
means the same. Change it as Clippy says:

```rust
// Rust — changed as Clippy suggests: one match, which makes "which case" and "take the value" a single step
use std::collections::HashMap;

fn lookup(scores: &HashMap<&str, u32>, name: &str) -> Result<u32, String> {
    match scores.get(name) {
        Some(score) => Ok(*score),
        None => Err(format!("{name} has no score yet")),
    }
}

fn main() {
    let scores = HashMap::from([("ada", 90), ("grace", 85)]);
    for name in ["ada", "linus"] {
        match lookup(&scores, name) {
            Ok(score) => println!("{score}"),                 // 90
            Err(message) => println!("{message}"),            // linus has no score yet
        }
    }
}
```

What the Rust code above does: `match lookup(&scores, name)` does two things in one expression: it
sees which case the result is, and it takes out the value inside and hands it to the name in that arm.
Only in the `Ok(score)` arm do you hold `score`; in the `Err(message)` arm you hold only `message`, and
`score` cannot be used there: the compiler does not know that name. The program still prints `90` and
`linus has no score yet`, and `cargo clippy` says nothing at all.

One more thing to know: there is nothing wrong with `is_ok()` itself. When you only want to know whether
the call succeeded and do not need the value inside — `assert!(result.is_ok())` in a test, for example —
it is exactly right; what Clippy objects to is only the combination "ask with `is_ok()` first, then pull
the value out with `unwrap()`".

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
