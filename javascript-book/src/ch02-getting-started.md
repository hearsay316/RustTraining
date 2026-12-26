## Getting Started

> **What you'll learn:** how to install Rust with rustup and set up an editor, how to create a project with
> `cargo new`, run it with `cargo run` and check it with `cargo check`, how Cargo compares to npm, and how to
> read command-line arguments with `std::env::args()` and environment variables with `std::env::var()`.
>
> **Difficulty:** 🟢 Beginner

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Rust**: a programming language, that is, a set of rules for "talking" to a computer. You write instructions by the rules, and the computer carries them out.
> - **JavaScript**: another programming language, written for web pages at first. Node.js lets it run straight on a computer too.
> - **Node.js**: the program that runs JavaScript programs. The command that starts it is `node`.
> - **Terminal / command line**: a window. You type a command in it, press Enter, and the computer runs that line.
> - **Installing**: putting a program onto your computer so that it can run.
> - **rustup**: Rust's official installer. It puts Rust onto your computer, and it is also what you use to update it and switch versions later.
> - **Cargo**: Rust's butler. It creates projects for you, compiles, runs and tests them, and downloads dependencies.
> - **Dependency**: a package written by somebody else that your program needs.
> - **npm**: the tool on the JavaScript side that is most like Cargo: the package manager that comes with Node.js (it downloads and manages packages).
> - **Package**: a piece of code that is written and ready to use, usually published by somebody else.
> - **Project**: a folder that holds all the files needed to make one program.
> - **Running**: making a program actually go. **Checking**: before running, letting a tool look over the code for errors.
> - **Editor**: the program you write code in.
> - **Command-line argument**: the words that follow the command when you run a program. For example, when you run `node index.js Ada`, `Ada` is an argument you hand to the program.
> - **Environment variable**: a list of "name = value" notes that the operating system keeps for every program; a program can look a value up in it by name.
> - **Standard library (`std`)**: the whole set of tool code that comes with Rust; it is there as soon as Rust is installed. `std::env::args()` reads the command-line arguments, and `std::env::var()` reads an environment variable.

This chapter puts Rust on your machine and takes you from an empty folder to a small program that reads the
command line. You do what you already do with Node, and see where Cargo works like npm and where it does not.

This chapter uses the **terminal** from beginning to end, so two things come first.

How to open a terminal: on Windows, open the Start menu, type `PowerShell` or `cmd` and press Enter; on macOS,
open the Utilities folder inside Applications and double-click Terminal; on Linux, for example Ubuntu, press
Ctrl+Alt+T, or search for "Terminal" in your applications.

How to use a terminal: it is a window where you type a command, press Enter, and the computer runs that line.
In this book's examples, the `$` at the start of a line stands for the terminal's prompt (it means "you can
type now"). You do not type it, and on a real terminal it may look different — in PowerShell it looks like
`PS C:\>`. What comes after the `$` is what you type; the other lines that appear after you press Enter are
what the command and the program print.

***
## Installing Rust
You install Node from an installer on nodejs.org or through a version manager such as nvm. Rust has one official
way on every operating system: **rustup**. It installs the compiler and its tools, and it updates them and
switches between versions. Go to https://rustup.rs and follow the page.

> **📖 Glossary** (words you meet while installing)
> - **Compiler**: the program that translates the code you write into instructions a computer can run directly. Rust's compiler is called `rustc`.
> - **Version manager**: a tool that installs several versions of a program for you and switches between them.
> - **Script**: a list of commands written down in advance, which the computer runs one after another.
> - **Executable file**: a program file the computer can run directly, such as `hello.exe`.
> - **Linker**: the program that joins the pieces of compiled code into one executable file.

### Linux and macOS
Open a terminal and run the one command the page shows:

```bash
$ curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

This downloads a script and runs it; press Enter to accept the default choices. Rust also needs a **linker**, the
program that joins the compiled code into one executable file. On macOS it comes with the Xcode command line
tools (`xcode-select --install`); on Ubuntu or Debian install it with `sudo apt install build-essential`.

### Windows
Download `rustup-init.exe` from https://rustup.rs and run it. Press Enter to accept the default choices. The
installer may offer to install the Microsoft C++ Build Tools too: Rust needs them to create an executable file
on Windows, so accept. With WSL, the Windows Subsystem for Linux, you follow the Linux instructions inside it
instead.

### Check the Installation
Open a new terminal window: the installer adds Rust to the `PATH` — the list of folders where the terminal looks
for programs — and a window that was already open does not see the change. Then run `rustc --version` and
`cargo --version`; each command prints a version number. Rust publishes a new stable version every six weeks;
`rustup update` gets it.

***
## The Tools, Compared with Node
rustup installed a few programs; these five are the ones you meet. You type `cargo` all day and rarely the others.

| Tool | What it does | Nearest Node tool |
|---|---|---|
| `rustup` | installs, updates and switches between Rust versions | nvm or fnm |
| `rustc` | the compiler | none as a separate program: `node` compiles inside the running process |
| `cargo` | creates, builds, runs and tests projects and manages dependencies | `npm` plus a build tool and a test runner |
| `rustfmt` | formats your code | Prettier |
| `clippy` | the linter | ESLint |

> **📖 Glossary** (terms of this section)
> - **Process**: a program that is running.
> - **Build**: the step that turns source code into a program that can run.
> - **Formatting**: changing only the indentation, spaces and line breaks, not what the code means. Prettier is the formatter JavaScript programmers use most.
> - **Linter**: a tool that points out bad style and places where mistakes are easy to make. ESLint is one that JavaScript programmers use a lot.
> - **Test runner**: the program that runs the tests for you and reports the results.
> - **crate**: Rust's word for "package", that is, a piece of code that is ready to use, usually a library or a program.
> - **Type**: a label stuck on a value that says what kind of thing it is — a number, a piece of text, or something else. TypeScript is a way of adding type annotations to JavaScript, and `tsc` is its compiler.

> **💡 Analogy**
> A rack holds a whole set of tools: the compiler, the formatter, the linter. rustup is the person who looks
> after the rack: putting the whole set up, replacing worn-out tools, swapping in new versions. When you work,
> you call the butler, cargo, and it takes the tools off the rack and does the job for you.
>
> In program terms: the rack holds `rustc`, `rustfmt` and `clippy`; rustup manages the rack; the butler is
> `cargo`, which calls `rustc` for you.

Two differences matter. `rustc` is a program of its own that writes an executable file before anything runs;
`node` compiles JavaScript inside the running process. You rarely call `rustc` yourself: `cargo` calls
it, as an npm script calls `tsc`. And where `npx` runs a package's command once, `cargo install some-tool` downloads a
crate — a Rust package — compiles it and keeps the command for good in the `bin` folder of `.cargo`, in your home folder.

### Setting Up an Editor
In VS Code, install the extension **rust-analyzer** from the Extensions view. RustRover, a dedicated Rust IDE from
JetBrains, needs no setup at all. rust-analyzer is a language server, like the one that gives VS Code its
TypeScript support: a program that reads the whole project and feeds completions, error messages and
go-to-definition to the editor. Whenever you save a file it runs the same check as `cargo check` in the
background, so errors appear in the editor before you run anything.

***
## Hello, World
```js
// JavaScript — index.js, run with: node index.js
console.log("Hello, world!");
```

```rust
// Rust — src/main.rs of a Cargo project, run with: cargo run
fn main() {
    // println("Hello, world!");   // ❌ error[E0423]: cannot find function `println` in this scope
    println!("Hello, world!");      // ✅ the ! makes it a macro call
}
```

The Rust program does exactly what the JavaScript does: it prints `Hello, world!`. Only the way of writing it is
different.

> **📖 Glossary**
> - **Source code**: the code you write yourself, such as the contents of `main.rs`.
> - **Function**: a piece of code with a name, which you can run by that name.
> - **Statement**: one "do something" step in the code.
> - **Macro**: code that writes code. Before the program is compiled, it "stamps out" a piece of real code for you.

Three things are new in the Rust version:

- `fn main() { … }` is a function called `main`. Every Rust program starts by running `main`; without it
  the compiler stops with ``error[E0601]: `main` function not found in crate `hello` ``.
- `println!` prints one line, like `console.log`. The `!` marks a **macro** — code that is expanded into
  other code when the program is compiled — which is why `println!` can take any number of arguments
  ([Ch. 12.1 — Macros Primer](ch12-1-macros-primer.md)).
- Every statement ends with `;`. In JavaScript the semicolon is optional; in Rust leaving it out is an error,
  or changes what the line means ([Ch. 4 — Control Flow](ch04-control-flow.md)).

> **💡 Analogy**
> Reading the recipe through before you start to cook is compile time (the program is not running yet; the
> compiler is checking). Actually lighting the stove and frying is run time (the program is running). Node.js
> is a cook who reads the recipe while cooking: every time the dish is made, the recipe is read on the spot.
> Rust checks the recipe through first and turns it into a printed instruction card; from then on, every time
> the dish is made, the cook follows the card.
>
> In program terms: the recipe is the source code; the one who checks the recipe and prints the card is the
> compiler `rustc`; the card is the executable file in the `target` folder; cooking from the card is running
> the program.

Rust code has to be compiled before it runs: `cargo run` first turns the source into an executable file in the
`target` folder, then starts that file. `node index.js` reads the file every time you start it. The first
`cargo run` takes a moment; a later run is quick when nothing has changed.

***
## Creating a Project: `cargo new` vs `npm init`
With Node you make a folder, run `npm init` inside it and write `index.js` yourself. `npm init` asks a few
questions and writes `package.json`; with `-y` it takes the defaults. Cargo does all of this in one command:

```bash
$ mkdir hello
$ cd hello
$ npm init -y
```

```bash
$ cargo new hello
$ cd hello
```

`cargo new hello` creates the folder, writes `Cargo.toml`, `src/main.rs` with the "Hello, world!" program and a `.gitignore`
(the list of files that git should leave alone; git is the tool that records the history of your changes); it also starts a git
repository, unless the folder is already inside one. Cargo also prints ``Creating binary (application) `hello` package`` ("an
application called `hello` has been made"), sometimes followed by a line that starts with `note:`; you need to read neither.
The new folder looks like this:

```text
hello/
├── .gitignore
├── Cargo.toml
└── src/
    └── main.rs
```

`Cargo.toml` is the counterpart of `package.json` and `src/main.rs` of `index.js`. Cargo expects exactly these
names — the program sits in the `src` folder and is called `main.rs` — so `cargo run` finds it without
configuration. `npm start`, in contrast, needs a `start` script in `package.json`.

`cargo run` builds the project into the `target` folder — the build output, like a `dist` folder, and the only
thing the generated `.gitignore` excludes — and starts the result:

```bash
$ cargo run
   Compiling hello v0.1.0 (/home/ada/hello)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.26s
     Running `target/debug/hello`
Hello, world!
```

The first three lines come from Cargo (the third says `target\debug\hello.exe` on Windows), the last from your program. The examples
from here on leave Cargo's three lines out.

### Everything in the Project Folder

After the first `cargo run`, the `hello` folder holds two things more than when it was created: `Cargo.lock` and `target`.
This table says what each thing in it is for:

| File or folder | When it appears | What it is for |
|---|---|---|
| `Cargo.toml` | `cargo new` | The project's "info card": name, version and edition. The crates you use later are written down here too. |
| `src/main.rs` | `cargo new` | Your program. Every `cargo run` starts by looking for this file. |
| `.gitignore` | `cargo new` | The list of files git should leave alone. `cargo new` writes only the line `/target`. |
| `.git/` | `cargo new` | Where git keeps its record of changes. It is there only when `cargo new` started a git repository; you do not touch it. |
| `target/` | The first build | What the build produced. The compiled program is in the `debug` folder inside it: called `hello` on macOS and Linux, `hello.exe` on Windows. |
| `Cargo.lock` | The first build | A "receipt" that records which version of every dependency is actually used; it comes later in this chapter. |

Keep apart what you write yourself and what the tools generate: `src/main.rs` is written by you; `Cargo.toml` is normally
changed for you by Cargo (when you add a dependency later, for example); `target/` and `Cargo.lock` are both generated, and you
do not change them by hand.

Remember the "printed instruction card"? The compiled program is a file of its own, and it runs without cargo. Go into the
`hello` folder and run `./target/debug/hello` on macOS and Linux, or `.\target\debug\hello.exe` in PowerShell on Windows: it
prints `Hello, world!` just the same.

***
## Cargo vs npm

> **📖 Glossary** (the packages and versions of this section)
> - **Registry**: the public store that holds all the packages, like an app store. npm's registry is at npmjs.com; Cargo's default registry is crates.io.
> - **Cache**: the place where things that were downloaded once are kept. Next time they are taken from there, with no new download.
> - **Debug build / release build**: two finished versions of the same code. A debug build is for the developers themselves; a release build is for the users.

### `Cargo.toml` vs `package.json`
`Cargo.toml` describes the project, as `package.json` does, but in TOML, a format made for configuration files.
The first file is what you write by hand after `npm init`; the second is what `cargo new` wrote.

```json
{
  "name": "hello",
  "version": "1.0.0",
  "scripts": { "start": "node index.js" }
}
```

```toml
[package]
name = "hello"
version = "0.1.0"
edition = "2024"

[dependencies]
```

`name` and `version` mean the same in both; in Rust the name is also the name of the executable, and a new
project starts at `0.1.0`. Cargo needs no `scripts`: its commands are built in. `edition` selects the set of
language rules the project is written for; a new edition comes out every three years, and old projects keep compiling.

### Common Commands
| Task | npm | Cargo |
|---|---|---|
| Create a project | `npm init` | `cargo new hello` |
| Add a dependency | `npm install lodash` | `cargo add serde_json` |
| Download dependencies and build | `npm install` | `cargo build` |
| Check the code without building | `tsc --noEmit` | `cargo check` |
| Run | `npm start` | `cargo run` |
| Run tests | `npm test` | `cargo test` |
| Format the code | `prettier --write .` | `cargo fmt` |
| Lint | `npm run lint` | `cargo clippy` |
| Build the documentation | `typedoc` | `cargo doc --open` |

One row needs a closer look: `cargo check` compiles your code far enough to report every type error but
writes no executable, so it is fast. You run it while you write, and rust-analyzer runs it for you in the
editor. `cargo doc --open` turns `///` comments into HTML pages, as typedoc does for TypeScript.

Write `--` before your program's arguments. Everything after `--` belongs to the program; before it, Cargo
reads the options itself, so `cargo run --release` is a Cargo option while `cargo run -- --release` hands
`--release` to the program. `npm start -- …` works the same way.

### Where Dependencies Come From
npm downloads packages from the npm registry at npmjs.com. Cargo downloads **crates** — the Rust word for
packages — from https://crates.io, the default registry.

`npm install lodash` adds a line to `package.json` and fills `node_modules` at once. `cargo add serde_json` adds the line
`serde_json = "1.0.157"` under `[dependencies]`, with the current version number; nothing is downloaded until the next build. A Rust
project has no `node_modules` folder: Cargo keeps downloaded crates in a cache, the `registry` folder inside `.cargo` in your home
folder, and shares it between all your projects.

> **💡 Analogy**
> The recipe only says "soy sauce; any version that starts with 1 will do". The first time you make the dish,
> the version you actually buy is 1.0.157. So that the dish tastes exactly the same next time, you write "soy
> sauce, version 1.0.157" on the receipt, and from then on you buy what the receipt says.
>
> In program terms: the recipe is `Cargo.toml`, which only gives the range of versions; the receipt is
> `Cargo.lock`, which records which version every dependency actually is; in npm the receipt is called
> `package-lock.json`.

The version in quotes is a range: `"1.0.157"` means any version from 1.0.157 up to, but not including, 2.0, like `^1.0.157` in npm,
and `"1"` means the same range starting at 1.0.0. Cargo records the exact version it picked in `Cargo.lock`. That file is written
the first time you build — `cargo build`, `cargo run` and `cargo check` all count — and not by `cargo add` on its own. The file
does the job of `package-lock.json`, so commit it with your project.

### Debug and Release Builds

> **💡 Analogy**
> You write a draft of an essay first: it is written fast, but the handwriting is messy and it is still full of
> notes to yourself. The final version has to be copied out neatly; that is slower, but the version you hand
> in reads best.
>
> In program terms: the draft is the debug build in `target/debug/`, the final version is the release build in
> `target/release/`; the "notes" are the extra checks that are switched on in a debug build, such as stopping
> the program when a number goes past its maximum.

In Node you set `NODE_ENV=production` to put your libraries into production mode. It is a convention that
libraries read; nothing in the `node` command changes. In Rust the compiler makes two programs. `cargo build`
makes a **debug build** in `target/debug/`: fast to compile, slower to run, and with extra checks on — when a
number grows beyond its maximum, the program stops. `cargo build --release` makes a **release build** in
`target/release/`: slower to compile, optimised, faster to run, and without those checks. `cargo run` uses the
debug build and `cargo run --release` the release one. Use debug while you develop and release when you ship.

***
## Command-Line Arguments and Environment Variables
`std` is Rust's standard library: the modules that come with every installation, like `fs` and `path` in Node.
Its module `std::env` knows the command line and the environment.

> **📖 Glossary**
> - **Array**: a row of values lined up in order. Each place has a number, called its **index**, and counting starts at 0.
> - **`Option`**: a box that may hold a value or not: with a value it is `Some(value)`, without one it is `None`.
> - **`Result`**: the success or failure of an operation: success is `Ok(value)`, failure is `Err(error)`.
> - **Template literal**: a string written in backticks; `${…}` inside it can hold a variable, which is replaced by the variable's value.

> **💡 Analogy**
> Command-line arguments are like a note you hand to the courier in person: the requests on it are written down line by line, in
> order, and it can only be read in that order. Environment variables are like notes pinned to the notice board in the hallway:
> before the courier sets out, you pin them up, and anyone who wants to can take a look.
>
> In program terms: the note is the words typed on the command line, which the program reads in order through `process.argv` or
> `std::env::args()`; the notice board is the environment variables, which the program looks up by name through `process.env` or
> `std::env::var()`.

### Arguments: `process.argv` vs `std::env::args()`
```js
// JavaScript — process.argv holds the command line as an array
// const name = process.argv[1];   // ❌ that is the path of index.js, not the first argument
const name = process.argv[2] ?? "world";   // [0] is node, [1] is the script, [2] is the first argument
console.log(`Hello, ${name}!`);
```

```rust
// Rust — std::env::args() yields the command line one word at a time
fn main() {
    let name = std::env::args().nth(1).unwrap_or(String::from("world"));
    println!("Hello, {}!", name);   // each {} is a placeholder for the next value
}
```

```bash
$ node index.js Ada
Hello, Ada!
$ cargo run -- Ada
Hello, Ada!
$ cargo run
Hello, world!
```

The Rust program does the same thing: it takes the first argument, uses `"world"` when there is none, and prints. And
`const name = …` and `let name = …` do the same job on the two sides: they make a variable called `name` and put the
worked-out value into it (Rust's `let` is explained in Chapter 3).

Both lists start with the program itself, so the first real argument is not at index 0. In Node,
`process.argv[1]` is the script, so the arguments start at index 2. In Rust there is no script in the middle:
`std::env::args()` gives the path of the program first, and the arguments start at index 1.

`.nth(1)` takes the element at index 1 and returns an `Option` — `Some(value)` if the argument was given,
`None` if not. `unwrap_or` hands back the value, or its own argument when there is none, like `??` in
JavaScript ([Ch. 6 — Enums and Pattern Matching](ch06-enums-and-pattern-matching.md)). The `String::from("world")` inside
`unwrap_or(…)` means "make a piece of text `"world"`"; `String` is Rust's type for a piece of text (Chapter 3).

### Environment Variables: `process.env` vs `std::env::var()`
```js
// JavaScript — process.env holds the environment variables
const greeting = process.env.GREETING || "Hello";
const name = process.argv[2] ?? "world";
console.log(`${greeting}, ${name}!`);
```

```rust
// Rust — std::env::var() looks up one variable
fn main() {
    let greeting = std::env::var("GREETING").unwrap_or(String::from("Hello"));
    let name = std::env::args().nth(1).unwrap_or(String::from("world"));
    println!("{}, {}!", greeting, name);
}
```

The Rust program does the same thing, only with `std::env::var` in place of `process.env`.

On Linux and macOS you set a variable for one command by writing it in front of the command. In PowerShell,
set it first with `$env:GREETING = "Hi"`; in cmd.exe, with `set GREETING=Hi`:

```bash
$ GREETING=Hi node index.js Ada
Hi, Ada!
$ GREETING=Hi cargo run -- Ada
Hi, Ada!
```

`process.env.GREETING` is `undefined` when the variable is not set; `std::env::var("GREETING")` returns a
`Result` — `Ok(value)` when it exists, `Err` when it does not. A `Result` is Rust's way of returning either a
value or an error, and `unwrap_or` works on it as on an `Option` ([Ch. 9 — Error Handling](ch09-error-handling.md)).
To walk over every variable, use `std::env::vars()`, like `Object.entries(process.env)`.

### Arguments Are Text: `Number()` vs `parse()`

> **📖 Glossary** (terms of this section)
> - **`String`**: Rust's type for "a piece of text". Command-line arguments and the values of environment variables are both `String`s.
> - **`parse()`**: reading a piece of text as the type you name and turning it into a number. It fails when the text is not a number, so what it returns is a `Result`.
> - **`i32`**: the integer type Rust uses most; it can be negative.

The arguments and environment variables you read above were printed as they were. But the words on the command line are often
numbers: an age, a count, a price. Here is a more practical example: read an age and work out how old somebody is next year.

```js
// JavaScript — an argument from the command line is text, not a number
const age = process.argv[2] ?? "17";   // the first argument; "17" when there is none
console.log(age + 1);                  // 171
console.log(Number(age) + 1);          // 18
```

```rust
// Rust — arguments are Strings: to use one as a number, parse() first
fn main() {
    let age_text = std::env::args().nth(1).unwrap_or(String::from("17"));
    // println!("{}", age_text + 1);   // ❌ error[E0308]: mismatched types (a piece of text cannot be added to an integer)
    let age = age_text.parse::<i32>().unwrap_or(0);
    println!("{}", age + 1);   // cargo run -- 17 → 18
}
```

What the Rust code above does: it starts by taking the first argument, `"17"` when there is none; at that point `age_text`
is still text. The commented-out line tries to add `1` to it directly, and that does not compile. Then `parse()` is called to
turn it into a number: `parse` can produce several kinds of number, so `::<i32>` says which one is wanted. Only the last line
does the real addition, and it prints `18`.

Compared with JavaScript, two things are different. The first: forgetting the conversion. JavaScript quietly puts together
`171`, and you only notice when you look at the result; Rust does not compile. Put the commented-out line back, and the compiler
reports `E0308`: in Rust, `+` after a piece of text means "attach another piece of text", so the compiler expects `1` to be text
as well. The second: when the text cannot become a number. Run `node index.js x`, and `Number("x")` gives `NaN` ("not a number",
seen in Chapter 1), so the result is still `NaN`. Rust's `parse` returns a `Result`: when the text is not a number it is an
`Err`, and `unwrap_or(0)` then uses the default value `0`, exactly as it works on `std::env::var()`. The default value is yours
to choose; here it is `0`, and another number would do as well.

```bash
$ node index.js x
x1
NaN
$ cargo run -- x
1
$ cargo run -- -5
-4
```

The last one, `-5`, shows that an argument starting with a dash can be passed in too: with `--` written, it goes to your
program, and Cargo does not take it for one of its own options.

***
## A First Look at `clap`

> **📖 Glossary**
> - **Argument parser**: a tool that organizes the words on the command line into variables of your program, by rules you set.
> - **Option**: an argument on the command line that starts with a dash, such as `--times 3`.
> - **Struct**: a data type you define yourself, with a few named fields.
> - **Trait**: a list of abilities that says what a type "can do".
> - **Attribute**: a note written in `#[…]` and attached to the item of code below it.

> **💡 Analogy**
> Without a form, the receptionist has to stand at the door and ask everybody one question at a time: "Your
> name? How many times?" Every question asked wrongly or left out is on the receptionist. With a printed form,
> the guests fill it in themselves; when a required field is empty, or somebody writes letters in the number
> field, the form points it out on the spot.
>
> In program terms: the form is `struct Args`; the required "name" field is the field `name`, and the "times"
> field is the field `times`; `#[derive(Parser)]` makes clap generate, from this form, the code that "takes
> the form in and checks it"; `Args::parse()` is the step that takes it in and checks it.

`process.argv` and `std::env::args()` give you raw words. As soon as a tool has options such as `--times 3`, you
stop parsing by hand: in JavaScript you reach for commander or yargs, in Rust for **clap**, the most widely used
argument parser. Add it to `Cargo.toml`:

```toml
[dependencies]
clap = { version = "4", features = ["derive"] }
```

`cargo add clap --features derive` writes this line with the full current version number. `features` switches
on optional parts of a crate; `derive` lets clap build the parser from a struct definition.

Recent versions of cargo (1.100 is one) warn about a dependency that is declared but not used yet —
`unused dependency` — and suggest removing it. So if you add clap and run `cargo run` before you have put the Rust
code below in place of the old one, you see a line ``warning: unused dependency `clap` ``. It does not stop the
run, and do not do what it says: the Rust code below is about to use clap.

```js
// JavaScript — commander describes the arguments in a chain of calls
import { program } from "commander";
program
  .argument("<name>", "the name to greet")
  .option("-t, --times <number>", "repeat the greeting", "1")
  .action((name, options) => {
    for (let i = 0; i < Number(options.times); i++) console.log(`Hello, ${name}!`);
  });
program.parse();
```

```rust
// Rust — clap describes the arguments as struct fields
use clap::Parser;

/// Greet someone by name.
#[derive(Parser)]
struct Args {
    /// The name to greet.
    name: String,

    /// Repeat the greeting this many times.
    #[arg(short, long, default_value_t = 1)]
    times: u32,
}

fn main() {
    let args = Args::parse();       // stops the program with a message when an argument is missing or wrong
    for _ in 0..args.times {          // runs the body args.times times
        println!("Hello, {}!", args.name);
    }
}
```

The Rust version does not use a chain of calls: the arguments are written as the fields of a struct. The three comment
lines that start with `///` have a job of their own: clap takes them as the help text, and those are the sentences in the
`--help` output below.

Line by line:

- `use clap::Parser;` is an import, like `import { … } from "commander"`. It brings in a trait — a set of
  methods a type can have ([Ch. 10 — Traits and Generics](ch10-traits-and-generics.md)).
- A `struct` is a data type with named fields, like a TypeScript interface
  ([Ch. 5 — Data Structures and Collections](ch05-data-structures-and-collections.md)).
- `#[derive(Parser)]` is an attribute — a note written with `#[…]` and attached to the line below it — that
  tells clap to generate the parsing code for the struct ([Ch. 12.1 — Macros Primer](ch12-1-macros-primer.md)).
- Each field becomes one argument. `name` is **positional**: you write it without a dash. `times` gets
  `--times`, `-t` and the default `1` from its `#[arg(…)]`. The `///` comments become the help text.
- `u32` is a 32-bit whole number that cannot be negative. clap turns `--times` into one and rejects a value
  like `x` with an error message.
- `Args::parse()` reads the command line, fills the struct and stops the program with a message when an
  argument is missing or wrong.

```bash
$ cargo run -- Ada --times 3
Hello, Ada!
Hello, Ada!
Hello, Ada!
$ cargo run -- --help
Greet someone by name

Usage: hello [OPTIONS] <NAME>

Arguments:
  <NAME>  The name to greet

Options:
  -t, --times <TIMES>  Repeat the greeting this many times [default: 1]
  -h, --help           Print help
```

On Windows the usage line says `hello.exe`. You never wrote a help text or the error message for a missing
name; clap made both from the struct. [Ch. 15 — Migration Patterns and Case Studies](ch15-migration-patterns-and-case-studies.md) rewrites a commander tool with clap.

### Common Mistakes

The code in this chapter is short, and what holds people up is often one small thing. Almost everyone runs into
these two once.

**Mistake 1: the placeholders of `println!` do not match the arguments.**

```rust,ignore
// Rust — ❌ three placeholders in the format string, but only one argument after it
fn main() {
    let a = 3;
    let b = 4;
    println!("{} + {} = {}", a + b);
}
```

```text
error: 3 positional arguments in format string, but there is 1 argument
 --> src/main.rs:5:15
  |
5 |     println!("{} + {} = {}", a + b);
  |               ^^   ^^   ^^   -----
```

This is a complete compiler message. You need not read all of it; look only at the arrows. `src/main.rs:5:15` says
where it happened: line 5, column 15. The line under that copies out the offending line of code: three `^^` point
at the three placeholders, and `-----` points at the one and only argument after them, `a + b`. The first line is
the conclusion: the format string has 3 positional arguments, but only 1 argument follows. A positional argument
here means a placeholder such as `{}` that carries no name and is matched with the values after it by position.
It only shares its name with the "positional arguments" of the clap section above (arguments on the command line
written without a dash); the two are not the same thing. The compiler's message ends here; cargo then adds a line
``error: could not compile `hello` (bin "hello") due to 1 previous error``, which only says "no program could be
built" — it is not another error.

Why it goes wrong: every `{}` needs a value to fill it, so three `{}` need three values. `a + b` is worked out into
one value first and then handed to `println!`, so it counts as one. The fix: pass `a`, `b` and `a + b` separately,
as three values.

```rust
// Rust — ✅ three placeholders, followed by three arguments
fn main() {
    let a = 3;
    let b = 4;
    println!("{} + {} = {}", a, b, a + b);   // 3 + 4 = 7
}
```

Whenever you meet a compiler message from now on, first find the line number on the `-->` line, and then the
place the arrows point at.

**Mistake 2: writing the program's options in front of `--`.**

Keep using the program with `--times` from above:

```bash
$ cargo run --times 3
error: unexpected argument '--times' found

  tip: a similar argument exists: '--timings'
  tip: to pass '--times' as a value, use '-- --times'

Usage: cargo.exe run --timings [ARGS]...

For more information, try '--help'.
```

(This is the output on Windows. On macOS and Linux the `Usage` line says `cargo run --timings [ARGS]...`. The
wording of these lines can differ a little from one cargo version to the next.)

This message has no arrows to read; look at the second `tip:` instead: `to pass '--times' as a value, use '-- --times'`
(to hand `--times` over as a value, write `-- --times`). Why it goes wrong: the options before `--` are read by Cargo
itself, and Cargo has no option `--times`, so it complains and your program is never run. The fix: put `--` in front
of your program's arguments:

```bash
$ cargo run -- Grace --times 2
Hello, Grace!
Hello, Grace!
```

The easiest way is to write `--` every time; then you never have to think about whether Cargo will take a word for
itself.

You will probably meet one more message as well. With a terminal just opened, or after leaving the `hello`
folder by mistake, `cargo run` makes Cargo say ``could not find `Cargo.toml` in `/home/ada` or any parent directory``
(there is no `Cargo.toml` in `/home/ada` or in any folder above it; on Windows the path is written like
`C:\Users\ada`). Nothing is lost; you are simply standing in the wrong folder: `cd hello` first, then run.

### Going Deeper: `std::env::args()` Is a Conveyor Belt You Can Walk Only Once

> **📖 Glossary** (terms of this section)
> - **Iterator**: a conveyor belt that hands out one value at a time until there are none left. Chapter 12 goes into it. What `std::env::args()` returns is an iterator.
> - **`mut`**: written after `let`, it says that this variable can be changed. Variables in Rust cannot be changed by default; Chapter 3 covers that.

You have written `std::env::args().nth(1)` several times in this chapter, and it has never been a problem. But when
you want to read the second argument, many people write `nth(1)` once more after it, get something other than what
they wanted, and the program reports no error. The reason lies in one property of `args()`.

> **💡 Analogy**
> The conveyor belt of a sushi bar passes in front of you, plate by plate, slot by slot. You have taken a fancy
> to the plate in slot 1: you watch the slots in front of it go by first, and then you take it. Once it is
> taken, that slot is empty. Now shout "count one slot ahead, take a plate" once more, and the belt does not
> run backwards: it counts on from the plate that is passing in front of you now — it lets that one pass, and
> gives you the one after it. To count from the start again, you have to wait for the staff to put on a new belt.
>
> In program terms: the belt is the iterator that `std::env::args()` returns; each plate is one word of the
> command line; `nth(1)` is "let one slot pass, then take what is on the next slot"; "a new belt" is one more
> call to `std::env::args()`.

First look at JavaScript. `process.argv` is not a conveyor belt but a list written out in full, and the same place
can be looked at as many times as you like:

```js
// JavaScript — process.argv is an array: the same index can be read as many times as you like
const args = process.argv;
console.log(args[2]);   // Ada
console.log(args[2]);   // Ada — the same index, read once more, still there
console.log(args[3]);   // Grace
```

On the Rust side, switch to the conveyor belt. Every time before this, the code was `std::env::args().nth(1)`: take a
new belt, take one thing off it, and the belt is thrown away. This time the belt itself is kept in a variable, and
then taken from twice (the next few Rust blocks do not use clap: if you are still in the `hello` project, cargo
warns `unused dependency`; as said before, you can ignore it):

```rust
// Rust — args() is a conveyor belt: a slot that has passed is empty
fn main() {
    let mut args = std::env::args();   // a new conveyor belt. With mut it can move forward
    let first = args.nth(1).unwrap_or(String::from("(none)"));
    let again = args.nth(1).unwrap_or(String::from("(none)"));
    println!("{} {}", first, again);   // cargo run -- Ada Grace Hopper → Ada Hopper
}
```

What the Rust code above does: the first `nth(1)` lets slot 0 pass (that is the path of the program itself) and
takes `Ada` from slot 1. This also explains what was said before, that "the arguments start at index 1". The belt
is now standing in front of `Grace`. The second `nth(1)` counts on from where it stopped: it lets `Grace` pass, and
takes `Hopper` from the next slot. So it prints `Ada Hopper`, and `Grace` is gone. The program reports no error; it
quietly gave you a wrong result, and that kind of mistake is harder to find than an error.

So, to read the first two arguments, you need a different way of writing it. The simplest one: every call to
`std::env::args()` is a new belt, and each takes its own:

```rust
// Rust — the first two arguments: every call to args() is a new conveyor belt
fn main() {
    let first = std::env::args().nth(1).unwrap_or(String::from("(none)"));
    let second = std::env::args().nth(2).unwrap_or(String::from("(none)"));
    println!("{} {}", first, second);   // cargo run -- Ada Grace → Ada Grace
}
```

The other way is to use only one belt: after the first is taken, `next()` takes the next slot.

```rust
// Rust — or use only one conveyor belt: after the first is taken, next() takes the next slot
fn main() {
    let mut args = std::env::args();
    let first = args.nth(1).unwrap_or(String::from("(none)"));
    let second = args.next().unwrap_or(String::from("(none)"));
    println!("{} {}", first, second);   // cargo run -- Ada Grace → Ada Grace
}
```

Both are right. The first types `std::env::args()` once more and reads most plainly; use it when there are only
two or three arguments. The second takes the arguments in order, and however many there are, nothing has to be
counted from the start again. But once there are many arguments, above all with options such as `--times`, both
ways soon become hard to read and easy to get wrong. That is the moment for clap: the struct earlier in this
chapter is how you let clap read the command line and check the arguments for you.

> 📌 **See also**: [Ch. 8.1 — Package Management: Cargo vs npm](ch08-1-package-management-cargo-vs-npm.md) goes deeper into versions and `Cargo.lock`,
> and [Ch. 16.2 — Rust Tooling for JavaScript Developers](ch16-2-rust-tooling-ecosystem.md) compares each Rust tool with its JavaScript counterpart.

---
## Exercises

<details>
<summary><strong>🏋️ Exercise: A Greet Program</strong> (click to expand)</summary>

**Challenge**: Write a program `greet` that prints `Hello, <name>!`. The name is the first command-line
argument, or else the environment variable `USER_NAME`, or else `world`.

1. Create the project with `cargo new greet`.
2. Use `std::env::args().nth(1)`, `std::env::var("USER_NAME")` and `unwrap_or`. No `if` is needed.
3. Test all three cases: `cargo run -- Ada`, then `USER_NAME=Grace cargo run`, then `cargo run`. (Writing
   "variable=value" in front of the command is how it is done in the Linux and macOS terminals; in PowerShell and
   cmd.exe on Windows, use the forms given earlier in the Environment Variables section.)

<details>
<summary>🔑 Solution</summary>

```rust
fn main() {
    // the environment variable, or "world" when it is not set
    let from_env = std::env::var("USER_NAME").unwrap_or(String::from("world"));
    // the first argument, or the value from the environment
    let name = std::env::args().nth(1).unwrap_or(from_env);
    println!("Hello, {}!", name);
}
```

**Key takeaway**: `nth(1)` returns an `Option` and `var()` a `Result`, but both have `unwrap_or`, so one
default replaces a chain of `||` and `??`.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Adding Two Numbers</strong> (click to expand)</summary>

**Challenge**: Write a program `add` that adds two numbers given on the command line and prints a sum, such as
`3 + 4 = 7`.

1. Create the project with `cargo new add`.
2. Read the 1st and the 2nd argument. Hint: `std::env::args().nth(1)` and `std::env::args().nth(2)`; every call to
   `args()` is a new conveyor belt.
3. The arguments are text. Turn them into numbers with `parse::<i32>()`. When an argument is missing, or is not a
   number, treat it as `0`.
4. Print `a + b = sum` with one `println!`; the line holds three numbers.
5. Test it: `cargo run -- 3 4` prints `3 + 4 = 7`; `cargo run -- 3` prints `3 + 0 = 3`; `cargo run -- 3 x` prints
   `3 + 0 = 3`; `cargo run -- -5 2` prints `-5 + 2 = -3`.

<details>
<summary>🔑 Solution</summary>

```rust
fn main() {
    // read the two arguments; "0" when one is missing
    let a_text = std::env::args().nth(1).unwrap_or(String::from("0"));
    let b_text = std::env::args().nth(2).unwrap_or(String::from("0"));
    // text into numbers; ones that do not turn into a number (such as "x") count as 0 too
    let a = a_text.parse::<i32>().unwrap_or(0);
    let b = b_text.parse::<i32>().unwrap_or(0);
    println!("{} + {} = {}", a, b, a + b);   // cargo run -- 3 4 → 3 + 4 = 7
}
```

**Key takeaway**: arguments on the command line are always text. To use them as numbers you must `parse()` first,
and decide what to do when no number can be made; here that is `unwrap_or(0)`.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: A Weather Report</strong> (click to expand)</summary>

**Challenge**: Write a program `weather` that prints a line such as `friend, Beijing today: sunny.` The name comes
from the first argument, the city from the environment variable `CITY`, and the weather from the environment
variable `WEATHER`. Environment variables are like notes pinned to a notice board: the program stays the same to
the letter, and when you change the note, the output changes with it.

1. Create the project with `cargo new weather`.
2. Read the name with `std::env::args().nth(1)`; when no argument is given, use `friend`.
3. Read `CITY` and `WEATHER` with `std::env::var(…)`; when they are not set, use `Beijing` and `sunny`. No `if` is
   needed.
4. Print the three of them in one line like the one above, with a single `println!`.
5. Test it: `cargo run -- Amy` prints `Amy, Beijing today: sunny.`; `CITY=Shanghai WEATHER=rain cargo run -- Amy`
   prints `Amy, Shanghai today: rain.`; `cargo run` prints `friend, Beijing today: sunny.` (That is how it is
   written in the Linux and macOS terminals; on Windows, use the PowerShell or cmd forms from the Environment
   Variables section earlier.)

<details>
<summary>🔑 Solution</summary>

```rust
fn main() {
    // the name: the first argument; "friend" when there is none
    let name = std::env::args().nth(1).unwrap_or(String::from("friend"));
    // the city and the weather: environment variables; the defaults when they are not set
    let city = std::env::var("CITY").unwrap_or(String::from("Beijing"));
    let weather = std::env::var("WEATHER").unwrap_or(String::from("sunny"));
    println!("{}, {} today: {}.", name, city, weather);   // cargo run -- Amy → Amy, Beijing today: sunny.
}
```

**Key takeaway**: reading an argument gives an `Option`, reading an environment variable gives a `Result`, and
both take a default from `unwrap_or`. When you want a program to change its behaviour without a change to the
code, an environment variable is the simplest way.

</details>
</details>

***
