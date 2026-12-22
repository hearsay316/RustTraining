## Getting Started

> **What you'll learn:** how to install Rust with rustup and set up an editor, how to create a project with
> `cargo new`, run it with `cargo run` and check it with `cargo check`, how Cargo compares to npm, and how to
> read command-line arguments with `std::env::args()` and environment variables with `std::env::var()`.
>
> **Difficulty:** 🟢 Beginner

This chapter puts Rust on your machine and takes you from an empty folder to a small program that reads the
command line. You do what you already do with Node, and see where Cargo works like npm and where it does not.

***
## Installing Rust
You install Node from an installer on nodejs.org or through a version manager such as nvm. Rust has one official
way on every operating system: **rustup**. It installs the compiler and its tools, and it updates them and
switches between versions. Go to https://rustup.rs and follow the page.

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
`cargo --version`. Rust publishes a new stable version every six weeks; `rustup update` gets it.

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

Three things are new in the Rust version:

- `fn main() { … }` is a function called `main`. Every Rust program starts by running `main`; without it
  the compiler stops with ``error[E0601]: `main` function not found in crate `hello` ``.
- `println!` prints one line, like `console.log`. The `!` marks a **macro** — code that is expanded into
  other code when the program is compiled — which is why `println!` can take any number of arguments
  ([Ch. 12.1 — Macros Primer](ch12-1-macros-primer.md)).
- Every statement ends with `;`. In JavaScript the semicolon is optional; in Rust leaving it out is an error,
  or changes what the line means ([Ch. 4 — Control Flow](ch04-control-flow.md)).

Rust code has to be compiled before it runs: `cargo run` first turns the source into an executable file in the
`target` folder, then starts that file. `node index.js` reads the file every time you start it. The first
`cargo run` takes a moment; a later run is quick when nothing has changed.

***
## Creating a Project: cargo new vs npm init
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

`cargo new hello` creates the folder, writes `Cargo.toml`, `src/main.rs` with the "Hello, world!" program and a `.gitignore`; it also
starts a git repository, unless the folder is already inside one. The new folder looks like this:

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

***
## Cargo vs npm
### Cargo.toml vs package.json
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
project starts at `0.1.0`. Cargo needs no `scripts`: its commands are built in. `edition` selects the
generation of the language rules; a new edition comes out every three years, and old projects keep compiling.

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

The version in quotes is a range: `"1.0.157"` means any version from 1.0.157 up to, but not including, 2.0, like `^1.0.157` in npm,
and `"1"` means the same range starting at 1.0.0. Cargo records the exact version it picked in `Cargo.lock`, which it writes as soon
as you add a dependency or build. The file does the job of `package-lock.json`, so commit it with your project.

### Debug and Release Builds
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

### Arguments: process.argv vs std::env::args()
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

Both lists start with the program itself, so the first real argument is not at index 0. In Node,
`process.argv[1]` is the script, so the arguments start at index 2. In Rust there is no script in the middle:
`std::env::args()` gives the path of the program first, and the arguments start at index 1.

`.nth(1)` takes the element at index 1 and returns an `Option` — `Some(value)` if the argument was given,
`None` if not. `unwrap_or` hands back the value, or its own argument when there is none, like `??` in
JavaScript ([Ch. 6 — Enums and Pattern Matching](ch06-enums-and-pattern-matching.md)).

### Environment Variables: process.env vs std::env::var()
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

***
## A First Look at clap
`process.argv` and `std::env::args()` give you raw words. As soon as a tool has options such as `--times 3`, you
stop parsing by hand: in JavaScript you reach for commander or yargs, in Rust for **clap**, the most widely used
argument parser. Add it to `Cargo.toml`:

```toml
[dependencies]
clap = { version = "4", features = ["derive"] }
```

`cargo add clap --features derive` writes this line with the full current version number. `features` switches
on optional parts of a crate; `derive` lets clap build the parser from a struct definition.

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

> 📌 **See also**: [Ch. 8.1 — Package Management: Cargo vs npm](ch08-1-package-management-cargo-vs-npm.md) goes deeper into versions and `Cargo.lock`,
> and [Ch. 16.2 — Rust Tooling for JavaScript Developers](ch16-2-rust-tooling-ecosystem.md) compares each Rust tool with its JavaScript counterpart.

---
## Exercises

<details>
<summary><strong>🏋️ Exercise: A greet program</strong> (click to expand)</summary>

**Challenge**: Write a program `greet` that prints `Hello, <name>!`. The name is the first command-line
argument, or else the environment variable `USER_NAME`, or else `world`.

1. Create the project with `cargo new greet`.
2. Use `std::env::args().nth(1)`, `std::env::var("USER_NAME")` and `unwrap_or`. No `if` is needed.
3. Test all three cases: `cargo run -- Ada`, then `USER_NAME=Grace cargo run`, then `cargo run`.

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

***
