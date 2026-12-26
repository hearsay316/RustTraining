## Package Management: Cargo vs npm

> **What you'll learn:** declare dependencies in `Cargo.toml` and add or remove them with `cargo add` and
> `cargo remove`; read a Cargo version requirement (`"1"`, `"^"`, `"~"`, `"="`); handle `Cargo.lock` the way
> you handle `package-lock.json`; and find the Cargo command behind `npm run`, `npx` and `npm publish`.
>
> **Difficulty:** 🟢 Beginner

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Package**: a set of code that somebody else has written and wrapped up, ready for you to use: a package that
>   handles dates, a package that draws charts.
> - **Package manager**: the program that manages packages for you. It writes the packages you need on a list,
>   downloads them, remembers which version of each one is in use, and removes them when you no longer want them.
>   That job is called package management.
> - **npm**: the package manager JavaScript developers use most; it is installed together with Node.js (the program
>   that runs JavaScript straight on your computer, without a browser).
> - **crate**: the Rust counterpart of an npm package: every library you use is a crate, and the program you write
>   yourself is one too. To keep the two apart, this chapter says "package" for npm and "crate" for Rust.
> - **Cargo**: Rust's butler. It downloads dependencies, compiles and runs the tests; managing crates is
>   its job too.
> - **Dependency**: a package or crate your project needs but did not write itself. "Dependency" means "it depends
>   on it to run".
> - **`Cargo.toml`**: the manifest of a Rust project: the project's name, its version and the crates it uses. You
>   met it in Chapter 2, when `cargo new` created a project. The npm counterpart is `package.json`.
> - **Version number**: every package and crate has a number such as `1.2.3`; each new release gets a new one.
> - **Version requirement**: the line you write in the manifest, saying "the version number of this package (or
>   crate) must fall into this range".
> - **Lockfile**: the record of which version of each package and crate was actually used this time. npm's is
>   `package-lock.json`, Cargo's is `Cargo.lock`.
> - **`npm run`, `npx`, `npm publish`**: three npm commands: run a named command of the project, run a tool once,
>   and put your package online.

You know the workflow from npm: write a package name and a version into a manifest, install it, lock the
versions, run scripts, publish. Cargo has a counterpart for every step; this chapter maps them and points
out where the two tools behave differently.

First, an analogy.

> **💡 Analogy**
> Before you cook a whole meal, you write a shopping list: eggs, flour, and behind each item a requirement, such as
> "the eggs must be from this week". A shopper takes the list to the supermarket. Once the things are home, the
> receipt shows which batch each of them actually came from. To cook exactly the same meal next time, buy what the
> receipt says.
>
> In program terms: the shopping list is the manifest file (`package.json` for npm, `Cargo.toml` for Cargo); "from
> this week" is a version requirement; the shopper is the package manager (npm or Cargo); the receipt is the lockfile
> (`package-lock.json`, `Cargo.lock`).

### Declaring Dependencies: `package.json` vs `Cargo.toml`

> **📖 Glossary** (terms of this section)
> - **JSON**: a common format for writing data as text. It looks like this: `{"name": "my-app"}`: inside the braces,
>   "name: value" pairs separated by commas.
> - **TOML**: another format for writing data as text, one `key = value` per line; it reads more like a person's notes
>   than JSON does.
> - **Manifest**: the manifest file just described: a table that says what the project is and what it needs.
> - **Library and program**: the library is the part of the code meant for other people, who "call" it; the program is
>   the part you can run yourself. A package can be a library only, a program only, or both.

Here are the two manifests side by side: first the npm `package.json`, then the Cargo `Cargo.toml`.

```json
{
  "name": "my-app",
  "version": "0.1.0",
  "private": true,
  "dependencies": {
    "lodash": "^4.18.1"
  },
  "devDependencies": {
    "vitest": "^5.1.2"
  }
}
```

```toml
# Cargo.toml — the manifest of the package
[package]
name = "my-app"
version = "0.1.0"
edition = "2024"
publish = false               # like "private": true — `cargo publish` refuses this package

[dependencies]
serde_json = "1.0.157"        # not an exact version: a requirement (see below)

[dev-dependencies]
pretty_assertions = "1.4.1"   # compiled only for the tests, examples and benchmarks of this package
```

`[dependencies]` is the `dependencies` object and `[dev-dependencies]` is `devDependencies`: packages
for the developers of this project only, such as test runners and linters. Two things are new:

- **TOML instead of JSON.** A `[table]` header starts a section; inside it, each line is `key = value`. A
  dependency with options becomes an inline table, like `serde = { version = "1", features = ["derive"] }`.
- **`edition`** says which Rust edition the package is written for. An edition is a set of language rules that Rust
  renews every few years (Chapter 2 said one comes out every three years); old projects keep compiling all the same.
  `cargo new` fills in the current one, `2024` here.
  There is no `main` or `exports` field: Cargo finds the library at `src/lib.rs` and the program at
  `src/main.rs` by their names (Chapter 8 explains the layout).

### Adding and Removing Dependencies

> **📖 Glossary** (terms of this section)
> - **Terminal and prompt**: the terminal is the window in which you type commands. The `$` at the start of a line is
>   the command prompt: it means "what follows is what you type", and you do not type it yourself; what comes after
>   `#` is a remark, which you do not type either.
> - **Download and compile**: downloading brings the source code of a package or crate from the internet to your
>   computer; compiling translates source code into a program the computer can run directly.
> - **Feature**: an optional extra of a crate. The author of the crate builds it as a named switch, and whoever uses
>   the crate decides whether to switch it on.
> - **Peer dependency**: a kind of dependency in npm: a package does not carry a package it works with, but expects
>   the project that uses it to install that one itself. When it is written as optional, the user of the package
>   decides whether to install it.
> - **git repository**: a project folder that git manages and whose history of changes it records (Chapter 2 covered
>   git), often kept online on a site such as GitHub. Dependencies that start with `--git` or `github:` are downloaded
>   straight from a repository, not from the public package registry.

You need not edit the manifest by hand: both tools have commands that do it for you. First the three npm commands,
then the four Cargo ones.

```bash
$ npm install lodash              # adds lodash to "dependencies" and installs it
$ npm install --save-dev vitest   # adds vitest to "devDependencies" and installs it
$ npm uninstall lodash            # removes it from package.json and from node_modules
```

```bash
$ cargo add serde_json                # adds serde_json to [dependencies]
$ cargo add --dev pretty_assertions   # adds it to [dev-dependencies]
$ cargo add serde --features derive   # switch a feature on while adding
$ cargo remove serde_json             # removes the line from Cargo.toml
```

- **`cargo add` edits `Cargo.toml` (a recent Cargo also updates the lockfile on the way); it downloads and compiles
  nothing.** The build happens the next time you run `cargo build`, `cargo run` or `cargo test`. If your code does not
  use the crate yet at that point, a recent Cargo warns `unused dependency` (a dependency that is declared but not
  used) and suggests removing it; Cargo 1.100, the version this chapter was checked with, does. The warning does not
  stop the build; do not remove a dependency just because you have not used it yet: once the code uses it, the
  warning is gone. Cargo has no separate install step: `npm install` on its own is closest to `cargo fetch`, which
  only downloads, while `cargo build` both downloads and compiles.
- **Cargo writes the full number of the newest version**, `"1.0.157"` here; npm puts a `^` in front of
  the number it found. Both lines are ranges. `cargo add serde_json@1.0.100` only moves the lower bound
  of the range (the lockfile still takes the newest `1.x`); to pin one version exactly, write the `=`
  yourself: `cargo add serde_json@=1.0.100` writes `serde_json = "=1.0.100"` (next section).
- **Local and git dependencies exist in both tools.** `cargo add my-utils --path ../my-utils` and
  `cargo add my-utils --git https://github.com/user/repo` replace the `"file:../my-utils"` and
  `"github:user/repo"` entries of `package.json`. A third table, `[build-dependencies]`, has no npm counterpart:
  libraries for the build script `build.rs` only, such as a crate that compiles C code (`cargo add --build`).
- **Features** are optional extras that the user of a package switches on, much like an optional peer
  dependency in npm. The author of a crate declares named switches, and you choose among them in the
  dependency line. `serde` needs its `derive` feature for the example further down, so its line carries
  `features = ["derive"]` (the inline table shown above); `cargo add serde --features derive` writes it for you.

### Version Requirements: What `"1"` Means

> **📖 Glossary** (terms of version numbers)
> - **Semantic versioning**: a common way of writing version numbers: `MAJOR.MINOR.PATCH`. When a change is big enough
>   to break old versions, the major number goes up; when a feature is added and everything stays compatible, the
>   minor number goes up; when only small faults are fixed, the patch number goes up.
> - **`^` (caret) and `~` (tilde)**: two symbols written in front of a version number. Both mean "a range"; only the
>   size of the range differs, see the table below.
> - **`>=` and `<`**: `>=` reads as "not lower than", `<` as "lower than", and the comma in between as "and".
>   `>=1.2.3, <2.0.0` is "not lower than 1.2.3, and lower than 2.0.0".
> - **Pre-release**: a test version put out before the official one; its version number carries a hyphen, such as
>   `2.0.0-rc.1` (`rc` is release candidate).
> - **`*` (asterisk)**: a wildcard meaning "any version will do".

Both ecosystems use semantic versioning (`MAJOR.MINOR.PATCH`), and `^` and `~` mean the same in both.
A bare version does not:

| You write | npm installs | Cargo accepts |
|---|---|---|
| `1.2.3` | exactly `1.2.3` | `>=1.2.3, <2.0.0` |
| `1.2` | `>=1.2.0, <1.3.0` | `>=1.2.0, <2.0.0` |
| `1` | `>=1.0.0, <2.0.0` | `>=1.0.0, <2.0.0` |
| `^1.2.3` | `>=1.2.3, <2.0.0` | `>=1.2.3, <2.0.0` |
| `^0.2.3` | `>=0.2.3, <0.3.0` | `>=0.2.3, <0.3.0` |
| `~1.2.3` | `>=1.2.3, <1.3.0` | `>=1.2.3, <1.3.0` |
| `=1.2.3` | exactly `1.2.3` | exactly `1.2.3` |

In Cargo a bare version is a **caret requirement** in disguise: `"1.2.3"` and `"^1.2.3"` mean the same
thing, which is why `cargo add` writes no caret. npm is the opposite: a bare full version is an exact
pin, so npm adds the `^` for you. In a `0.x` version the second number is the breaking one, in both
tools: `^0.2.3` (and Cargo's bare `"0.2.3"`) allows `>=0.2.3, <0.3.0`, so it does not even reach `0.3.0`,
let alone `1.0.0`. Pre-releases such as `2.0.0-rc.1` match only a requirement that itself names a pre-release
of the same `MAJOR.MINOR.PATCH`.
And in Cargo, avoid `*` ("any version"): crates.io refuses to publish a package that uses it.

### Try It: Add `serde_json` and Use It

> **📖 Glossary** (terms of this section)
> - **Serialization and deserialization**: packing something into text (or bytes) so that it can be stored and sent,
>   and unpacking it to get it back. Turning JSON text into a value of the program is unpacking (deserialization); the
>   other way round is packing (serialization).
> - **`serde` and `serde_json`**: two crates, both libraries written by other people. `serde_json` understands JSON
>   text; `serde` says how to convert between JSON and the types you define yourself. The `derive` feature of `serde`
>   lets the compiler write the converting code for you.
> - **`#[derive(…)]`**: an attribute written above a type, meaning "compiler, please write this part of the code for
>   me". It is a kind of macro; Chapter 12.1 covers macros.
> - **`Result`, `Ok`, `Err` and `?`**: the success or failure of an operation. Success is written `Ok(value)`, failure
>   `Err(error)`; a `?` written after a call reads as "on an error, hand it upward". Chapter 9 goes into it.

Run `cargo add serde_json`, then `cargo add serde --features derive`.

What did the two commands do? Run them in a project that `cargo new` has just created, and the screen looks like
this:

```bash
$ cargo add serde_json
    Updating crates.io index
      Adding serde_json v… to dependencies
             Features:
             …
    Updating crates.io index
     Locking … packages to highest Rust … compatible versions
$ cargo add serde --features derive
    Updating crates.io index
      Adding serde v… to dependencies
             Features:
             + derive
             + serde_derive
             + std
             - alloc
             - rc
             - unstable
```

One convention for the terminal output in this chapter: whatever changes over time (version numbers, your folder
path, how many seconds it took) is replaced by `…`. The output above falls into three parts:

- **`Updating crates.io index`**: the "catalogue" of crates.io is brought up to date first, to look up the newest
  version of the crate. If your computer downloads from a mirror instead, this line names the mirror (for example
  `rsproxy-sparse`).
- **`Adding serde_json v… to dependencies`**: `serde_json` is written into the `[dependencies]` table, with the newest
  version that was found. When the line says `to dev-dependencies` instead, the crate went into the
  `[dev-dependencies]` table of the manifest at the start of the chapter.
- **The list under `Features:`**: all the features of the crate. The ones with a `+` in front are switched on this
  time, the ones with a `-` are off. `serde_json` was added without `--features`, so only its default `std` is on;
  `serde` was given `--features derive`, hence the `+` in front of `derive`.

The first command ends with one more line, `Locking … packages`: Cargo went ahead and recorded in the lockfile
`Cargo.lock` (covered below) the version it chose for each crate this time. Switching on one more feature for a crate
that is already in (the second command above) has no such line: no new crate has to be recorded in the lockfile.
Up to this point Cargo has neither downloaded a crate nor compiled one.

With both crates added, the `[dependencies]` table of `Cargo.toml` looks like this:

```toml
[dependencies]
serde = { version = "…", features = ["derive"] }
serde_json = "…"
```

The `serde` line is the inline table from above: a version requirement plus one more thing, a `features` list.

```js
// JavaScript — JSON.parse returns untyped data
const text = '{"id": 7, "name": "Ada", "is_active": true}';
const user = JSON.parse(text);            // any well-formed JSON is accepted
console.log(user.name.toUpperCase());     // ADA
console.log(JSON.stringify(user));        // {"id":7,"name":"Ada","is_active":true}
// JSON.parse("{not json");              // ❌ throws a SyntaxError
```

```rust
// Rust — serde_json turns JSON text into a type you declared, and back
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct User {
    id: u32,
    name: String,
    is_active: bool,
}

fn run() -> Result<(), serde_json::Error> {
    let text = r#"{"id": 7, "name": "Ada", "is_active": true}"#;
    let user: User = serde_json::from_str(text)?;    // the text must fit the struct, or you get an Err
    println!("{} {} {}", user.id, user.name.to_uppercase(), user.is_active);   // 7 ADA true
    println!("{}", serde_json::to_string(&user)?);   // {"id":7,"name":"Ada","is_active":true}
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("invalid JSON: {error}");
    }
}
```

What the Rust code above does: first it declares a struct `User` with three fields, `id`, `name` and `is_active`
(structs were covered in Chapter 5). `r#"…"#` is a way of writing a string in Rust, called a raw string: what is
inside is taken as text exactly as it stands, so the double quotes of the JSON need no special handling. When
`serde_json::from_str(text)` unpacks, the text must fit the struct; if it does not, an `Err` is returned.
`serde_json::to_string(&user)?` packs `user` back into JSON text. The two `?` read as "on an error, hand it upward":
when that step fails, the error is handed to the place that called `run`. The `if let Err(error) = run()` in `main`
(`if let` was covered in Chapter 6) is waiting for it: when it gets `Err(error)`, it prints the error with
`eprintln!` (seen in Chapter 3; it writes to the standard error); when it gets `Ok(())`, it does nothing.

`#[derive(Serialize, Deserialize)]` is what the `derive` feature pays for: the compiler writes the code
that converts between JSON and `User`. JavaScript declares nothing, so a wrong shape is noticed only at
run time; here `from_str` returns an `Err` at once. For "any JSON", parse into `serde_json::Value`.

### First Run: What `cargo run` Downloaded and Compiled

Save the Rust program above as `src/main.rs` and run `cargo run`. This is the first build, so a lot more lines appear
on the screen (this is the output on macOS and Linux; on Windows the `Running` line says `target\debug\my-app.exe`):

```bash
$ cargo run
 Downloading crates ...
  Downloaded itoa v…
  Downloaded proc-macro2 v…
  …
   Compiling proc-macro2 v…
  …
   Compiling my-app v0.1.0 (…)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in …s
     Running `target/debug/my-app`
7 ADA true
{"id":7,"name":"Ada","is_active":true}
```

What `cargo add` did not download is downloaded now (`Downloading`, `Downloaded`), and then compiled (`Compiling`).
You added only two crates, yet about ten came down: `serde` and `serde_json` need other crates themselves, and those
came along. When everything is compiled, the two lines after `Running` are what your program prints. Run it again and
it is quick, because nothing has to be compiled again:

```bash
$ cargo run
    Finished `dev` profile [unoptimized + debuginfo] target(s) in …s
     Running `target/debug/my-app`
7 ADA true
{"id":7,"name":"Ada","is_active":true}
```

Exactly which crates came along? `cargo tree` (`tree` is "a tree") draws "who uses whom" as a tree; it is the command
the Quick Reference lists for `npm ls`:

```bash
$ cargo tree --depth 2
my-app v0.1.0 (…)
├── serde v…
│   ├── serde_core v…
│   └── serde_derive v… (proc-macro)
└── serde_json v…
    ├── itoa v…
    ├── memchr v…
    ├── serde_core v…
    └── zmij v…
```

`--depth 2` makes it draw two levels only; leave it out and you get the whole tree. The `my-app` at the top is your
project; the two branches below it are the two crates you added, and each branch grows the crates it needs itself.
The `serde_derive` hanging under `serde` (marked `proc-macro`, which says it is a kind of "code that writes code",
Chapter 12.1) comes with the `derive` feature: without that feature there is no such branch.

### Test-Only Dependencies: `[dev-dependencies]` and Tests

> **📖 Glossary** (terms of this section)
> - **Test**: a small, dedicated piece of code. It takes no part in the normal work of the program; it only checks
>   that another piece of code computes the right thing.
> - **Test runner**: the program that runs all the tests for you and then reports which ones passed and which ones
>   failed.
> - **Assertion**: a line in a test that says "I claim this holds", such as "the result must equal 950". When an
>   assertion does not hold, the test fails.
> - **`#[test]`**: an attribute written above a function, meaning "this is a test". Chapter 14.1 goes into tests.

Both manifests have a slot for dependencies that are used only while developing: npm's `devDependencies` and Cargo's
`[dev-dependencies]`; the most common use is tests. On the npm side, the usual way is to install a test framework as a
dev dependency, such as `npm install --save-dev vitest`. Here is the simplest possible test. Save it as
`total.test.js` (vitest finds the files whose names end in `.test.js` by itself):

```js
// JavaScript — a vitest test: the test framework vitest is a dev dependency
import { test, expect } from "vitest";

function total(prices) {
  let sum = 0;
  for (const price of prices) {
    sum += price;
  }
  return sum;
}

test("adds up three prices", () => {
  expect(total([300, 250, 400])).toBe(950);
});
```

Run `npx vitest run` and it reports 1 test passed.

```rust
// Rust — tests are written next to the function they check, and cargo test runs them
fn total(prices: &[u32]) -> u32 {
    let mut sum = 0;
    for price in prices {
        sum += price;
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::total;

    #[test]
    fn total_adds_up_three_prices() {
        assert_eq!(total(&[300, 250, 400]), 950);
    }
}

fn main() {
    println!("{}", total(&[300, 250, 400]));
}
```

What the Rust code above does: `total` is the same function as the JavaScript one, only with types written out:
`prices: &[u32]` is a borrowed list of `u32` (non-negative integers), that is, a slice (Chapter 5), and the result is
a `u32`. `#[cfg(test)] mod tests { … }` opens a small module that holds tests only; the attribute above it means
"include it only when the tests are compiled", so when the program runs normally, not one line of the code in that
module exists. Inside the module, the function marked `#[test]` is a test; `use super::total;` brings `total` in from
the level above (`super`); `assert_eq!(a, b)` asserts that `a` and `b` are equal, the counterpart of
`expect(a).toBe(b)`. The `fn main` at the end lets the program itself run too; it prints `950`.

Compare it with the JavaScript side: no test framework needs installing, `cargo test` is built in. So when does Rust
need `[dev-dependencies]`? Not for the test framework, but some crates make tests easier to write. Take
`pretty_assertions` from the manifest at the start of the chapter: when an assertion fails, it shows in colour exactly
where the two sides differ. Add it with `--dev`, just as vitest was added (first `cargo new shop` for a new project,
and save the program above into it):

```bash
$ cargo add --dev pretty_assertions
    Updating crates.io index
      Adding pretty_assertions v… to dev-dependencies
             Features:
             + std
             - alloc
             - unstable
    Updating crates.io index
     Locking … packages to highest Rust … compatible versions
```

`to dev-dependencies` says that the crate was written into the `[dev-dependencies]` table. To use it, add
`use pretty_assertions::assert_eq;` as the first line of `mod tests`; from then on the `assert_eq!` in the tests is
its version, and nothing else changes. With that done, compare the output of the two commands (this is the output on
Windows, with backslashes in the paths; on macOS and Linux the paths use slashes and read slightly differently):

```bash
$ cargo build
   Compiling shop v0.1.0 (…)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in …s
$ cargo test
 Downloading crates ...
  …
   Compiling diff v…
   Compiling yansi v…
   Compiling pretty_assertions v…
   Compiling shop v0.1.0 (…)
    Finished `test` profile [unoptimized + debuginfo] target(s) in …s
     Running unittests src\main.rs (…)

running 1 test
test tests::total_adds_up_three_prices ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …
```

`cargo build` compiles your program only: `pretty_assertions` and the two crates it uses itself (`diff`, `yansi`) do
not appear at all; `cargo test` is what compiles them in. That is what a dev dependency is: it is included only when
the tests are compiled. The other way round, if `use pretty_assertions::assert_eq;` is written outside the test
module, `cargo run` fails with an error that it cannot find the crate (it is the `E0432` of the Common Mistakes
below), while `cargo test` passes, with just one more warning that says the import is not used. So a crate that only
tests use goes into `[dev-dependencies]`; a crate the program itself uses must go into `[dependencies]`.

### Where the Files Go: `node_modules`, `target/` and `Cargo.lock`

> **📖 Glossary** (terms of this section)
> - **`node_modules`**: npm's folder, inside the project; the packages it installs are all copied into it.
> - **`target/`**: Cargo's folder, inside the project too; everything it compiles goes there.
> - **git repository, commit and `.gitignore`**: git is a tool that records the history of changes to files; the
>   folder it manages, whose history it records, is called a git repository (Chapter 2 said so). A commit saves the
>   current version into git's records. `.gitignore` is a list of the files that must not be saved into the records,
>   because they can be generated again at any time.
> - **Resolving dependencies**: putting together all the version requirements you wrote and the versions that can be
>   found online, and working out which version of each package and crate to use, so that they do not conflict. Your
>   project uses dependencies, those use other dependencies, and so on, level by level; that is called the dependency
>   tree. The result is written into the lockfile.
> - **Checksum**: a string of characters computed from the contents of a file. Change one character of the contents
>   and the checksum changes completely, so it can be used to verify that "what was downloaded has not been tampered
>   with".
> - **CI (continuous integration)**: a service that automatically builds and tests your code on a clean machine every
>   time you commit it.

npm copies every package your project needs, directly or indirectly, into `node_modules` inside the
project. Cargo does not copy sources into the project: it downloads each crate once per machine, into
`~/.cargo/registry` (`C:\Users\your-name\.cargo\registry` on Windows), and compiles everything into
`target/` in the project: `target/debug/` by default, `target/release/` with `--release`. Like
`node_modules`, `target/` is generated, never committed (`cargo new` adds it to `.gitignore`), and
`cargo clean` deletes it.

`Cargo.lock` does the job of `package-lock.json`. Cargo writes it the first time it resolves your
dependencies — with a recent Cargo that is already `cargo add`, with an older one it is the first build.
It holds one `[[package]]` block per crate in the whole tree with its exact version, source and checksum —
the dependencies of your dependencies included. You never edit it. From then on Cargo keeps using the
recorded versions as long as they satisfy `Cargo.toml`; when you add a dependency, only that part is
resolved again. Two commands matter:

- **`cargo update`** is `npm update`: every crate moves to the newest version its requirement allows;
  `cargo update serde_json --precise 1.0.157` moves one crate to one version that its requirement still allows.
  To find out which dependencies have a newer version, npm has `npm outdated`; Cargo has no built-in counterpart, so
  you rely on a third-party tool such as `cargo outdated` (install it first with
  `cargo install --locked cargo-outdated`).
- **`cargo build --locked`** is the closest thing to `npm ci`: the build stops with an error if `Cargo.lock`
  is missing or would change. Use it in CI, where you want exactly the committed versions.

> **💡 Analogy**
> A cookbook (a library) says "you need flour", and it states requirements for the flour. The author's own shopping
> receipt records which brand of flour was bought while testing the recipes. When you follow the cookbook and cook a
> whole meal (an application), which brand of flour you buy is decided by your own shopping receipt; the author's
> receipt has no say over you. You have only one receipt, and it lists everything this meal needs, the flour from the
> cookbook included.
>
> In program terms: the cookbook is the library, its requirements for the flour are the version ranges in its
> manifest, the author's receipt is the library's own lockfile; your receipt is the lockfile at the very top
> (`Cargo.lock` or `package-lock.json`), and only it counts.

**Libraries and applications.** In both worlds only the lockfile at the top of the tree counts. When your
package is installed as a dependency, its own lockfile is ignored; the ranges in its manifest are all that
the outside world sees. That leads to one rule and one choice:

- **An application** (a binary, a web server, a command-line tool) should always commit its lockfile, so
  that every machine and every CI run builds the same versions. `cargo new` does not ignore `Cargo.lock`.
- **A library** may commit its lockfile or not. The projects that use the library ignore it, so the
  Cargo documentation leaves the decision to you; committing it still makes the library's own builds and
  tests reproducible. npm's documentation recommends committing `package-lock.json` in any case.

### Running Things: `npm run`, `npx` and Their Cargo Counterparts

> **📖 Glossary** (terms of this section)
> - **Script**: a command that was written down in advance and given a name, such as "start the project" or "lint the
>   code".
> - **Object**: in JavaScript, a thing that holds "name: value" pairs together. The `scripts` of `package.json` is an
>   object, and each entry is a script.
> - **Alias**: a short name for a long command.
> - **`PATH`**: the list of folders in which the operating system looks for commands. A program inside a folder on the
>   `PATH` can be run by typing its name.
> - **Formatter and linter**: a formatter puts the indentation and blank space of the code into one consistent style; a
>   linter finds the places where the code is not right, which is called linting. Rust's are rustfmt and Clippy.
> - **Toolchain**: the whole set of tools that come with installing Rust: the compiler, Cargo, rustfmt and Clippy are
>   all in it.
> - **`npx`**: a command that comes with npm, used to run the program inside a package once.

`npm run <name>` runs an entry of the `scripts` object in `package.json`, such as `"start": "node index.js"`
or `"lint": "eslint ."`. Cargo has no scripts object: its built-in subcommands cover the standard jobs,
and you can add shortcuts as **aliases** in a file named `.cargo/config.toml` inside the project.

```toml
# .cargo/config.toml — project-wide settings for Cargo; aliases live here
[alias]
start = "run"                                 # `cargo start` runs `cargo run`
lint = "clippy --all-targets -- -D warnings"  # `cargo lint` runs clippy with these options
```

```bash
$ npm start              # start and test are so common that `run` may be left out
$ cargo start            # the alias from above
$ cargo run              # builds the binary from src/main.rs if needed, then runs it
$ cargo run --release    # the optimised build, from target/release
$ cargo run -- Ada 42    # everything after -- goes to your program
$ cargo test             # the built-in test runner
```

The TOML table above defines two aliases: `cargo start` really runs `cargo run`, and `cargo lint` runs Clippy with the
options behind it.

An npm script can call the binaries of dev dependencies (`eslint`, `vitest`) by name, because npm puts
`node_modules/.bin` on the `PATH` while a script runs. Rust's formatter and linter ship with the toolchain
as `cargo fmt` and `cargo clippy`, so no dev dependency is needed for them. An alias cannot replace a
built-in command: Cargo ignores an alias called `test` or `build` with a warning. Anything typed after
an alias is passed on: `cargo start --release` runs `cargo run --release`.

`npx create-vite my-app` runs the binary of a package once and leaves `package.json` unchanged; `npx`
asks before downloading a package that is not in the project. Cargo has no built-in equivalent. The
nearest command, `cargo install --locked bacon` (`bacon` is a tool that re-checks your code every time you
change it), is really the counterpart of `npm install -g typescript` (`--locked` makes the build stick to
the versions in bacon's own `Cargo.lock`): it builds the tool from
source, which takes longer than npm's download, and puts it into `~/.cargo/bin` for all projects. To run
something once, clone its repository and use `cargo run` there.

### Registries and Publishing

> **📖 Glossary** (terms of this section)
> - **Registry**: the public store online that holds all the packages, where the package manager downloads them from.
>   npm's registry is called the npm registry; Cargo uses crates.io by default.
> - **Namespace**: the "area" a name lives in. Inside one area there cannot be two packages or crates with the same
>   name.
> - **Documentation**: the pages that say how to use a package or crate. The API documentation lists the types and
>   functions it offers; the site `docs.rs` builds it automatically for every version published on crates.io.
> - **Login**: proving "I am me" with your account. You log in before you publish.
> - **Private registry**: a registry open to one company only; a password is needed to get in.

npm downloads from the npm registry; Cargo downloads from crates.io by default. Both host open-source
packages that anyone can publish to after creating an account. Three differences are worth knowing:

- **Names.** npm has scopes (`@babel/core`); crates.io has one flat namespace, so related crates share a
  prefix instead: `serde`, `serde_json`, `serde_derive`.
- **Documentation.** crates.io links every published version to `docs.rs`, where its API documentation is
  built automatically.
- **Private registries.** Both tools can be pointed to a company-internal registry (`.npmrc` for npm,
  `.cargo/config.toml` for Cargo).

Publishing is one command in both worlds, once you have logged in (`npm login`, `cargo login`) and given
the package a `version` that does not exist yet: neither registry lets you overwrite a published version.
`"private": true` and `publish = false` make `npm publish` and `cargo publish` refuse the package. What the
two tools do before the upload differs: `npm publish` automatically runs the scripts with fixed names in
`package.json` (such as `prepublishOnly`, in which many people run the tests once more); `cargo publish` has
no such publish scripts. Before uploading, it builds the packaged crate on its own, to make sure it compiles.
`cargo publish --dry-run` runs every check just like that, only without uploading.

When a release turns out to be broken, `cargo yank my-crate@1.0.1` hides the version from new projects
but keeps it downloadable, so projects whose `Cargo.lock` already names it keep building.
`npm unpublish my-package@1.0.1` removes the version from the registry, and
`npm deprecate my-package@1.0.1 "broken on Windows"` only prints a warning when it is installed.

> **💡 Analogy**
> A batch of soy sauce turns out to be faulty only after it has left the factory. The maker can take it off the
> shelves, but the people who have already bought it go on using it; it can destroy the batch completely, so that
> nobody can get it any more; or it can just stick a notice on the bottle saying "something is wrong with this
> batch", and people still buy it, only they see the reminder.
>
> In program terms: a batch of soy sauce is a version (say `1.0.1`); the shelf is the registry, where new projects
> look for packages and crates; the three ways are, in order, `cargo yank`, `npm unpublish` and `npm deprecate`.
> "The people who have already bought it go on using it" corresponds to: projects whose lockfile already records
> that version can still download it and build.

### Common Mistakes

The errors of this chapter mostly come from the code and the manifest not matching: the code uses a crate that the
manifest does not list, or the manifest lists it without the right feature switched on.

**Mistake 1: the code uses a crate that the manifest does not list.**

The program below wants to tell whether a piece of text contains a digit. `regex` is the crate Rust uses for regular
expressions (a regular expression is a notation for describing "what the text looks like"; `[0-9]+` means "one or
more digits"). The program is written, but `cargo add regex` was forgotten:

```rust,ignore
// Rust — ❌ uses the regex crate without running cargo add regex
use regex::Regex;

fn main() {
    let pattern = Regex::new(r"[0-9]+").unwrap();
    println!("{}", pattern.is_match("abc123"));   // meant to print true
}
```

Run `cargo build`, and this is what you get:

```text
error[E0432]: unresolved import `regex`
 --> src/main.rs:2:5
  |
2 | use regex::Regex;
  |     ^^^^^ use of unresolved module or unlinked crate `regex`
  |
  = help: if you wanted to use a crate named `regex`, use `cargo add regex` to add it to your `Cargo.toml`
```

Why it fails: Rust does not guess "you probably mean that crate" for you, and it does not download for you either.
Every crate that appears in the code has to be registered in `Cargo.toml` first; only then does the compiler hand it
to you. The `unresolved import` (the import cannot be found) and the `unlinked crate` (a crate that was not linked
in) of the error both say just that. If for the examples of this chapter you ran only `cargo add serde_json` and
forgot `serde`, the first error is the same code, `E0432`, with the name changed to `serde` (other errors follow
behind it; deal with the first one first).

Look only at the arrow and at the last line, `= help:`: the compiler wrote out the exact command to type. Follow it:

```bash
$ cargo add regex
    Updating crates.io index
      Adding regex v… to dependencies
             Features:
             …
    Updating crates.io index
     Locking … packages to highest Rust … compatible versions
$ cargo run
 Downloading crates ...
  …
   Compiling regex v…
  …
   Compiling digits v0.1.0 (…)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in …s
     Running `target/debug/digits`
true
```

(`digits` is the name of this project.) Not one character of the code changed; the manifest did. From now on, when
you see `E0432`, or `E0433` (also a crate not found, only at a place that has no `use` and writes
`regex::Regex::new(…)` straight away), look for the `= help:` line first.

**Mistake 2: `serde` was added, but the `derive` feature is not switched on.**

The second mistake is harder to spot: the manifest clearly lists `serde`, yet the compiler says it cannot find
`Serialize`. Say you edited `Cargo.toml` by hand and wrote:

```toml
[dependencies]
serde = "1"
serde_json = "1"
```

Then run the program of the "Try It" section. The first error of `cargo build` looks like this (`…` leaves out a few
more lines of build information and a very long path):

```bash
$ cargo build
   Compiling serde v…
  …
error: cannot find derive macro `Serialize` in this scope
   --> src/main.rs:4:17
    |
  4 | #[derive(Debug, Serialize, Deserialize)]
    |                 ^^^^^^^^^
    |
note: `Serialize` is a trait, not a derive macro
   --> …\serde_core-…\src\ser\mod.rs:234:1
    |
234 | pub trait Serialize {
    | ^^^^^^^^^^^^^^^
    = help: consider implementing `Serialize` for your type manually
```

Why it fails: the crate `serde` did arrive, but the "let the compiler write the converting code" part is not among
its default functions; it is there only when the `derive` feature is switched on. The compiler sees only a trait of
the same name (a list of abilities; Chapter 10 covers traits) called `Serialize`, and no derive macro of that name,
so it says `cannot find derive macro` (the derive macro cannot be found). It suggests that you "implement
`Serialize` for your type manually": do not do that, it takes a long piece of code; the real cause is the feature
that is not switched on.

The fix is to go back to `cargo add` and switch on one more feature for a crate that is already there. It rewrites
that line as an inline table:

```bash
$ cargo add serde --features derive
    Updating crates.io index
      Adding serde v1 to dependencies
             Features as of v1.0.0:
             + derive
             + serde_derive
             + std
             - alloc
             - collections
             - playground
             - rc
             - unstable
```

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

This output differs slightly from the earlier one: the `1` in `Adding serde v1` copies the version requirement you
wrote; `Features as of v1.0.0` says that `"1"` does not spell out all three numbers, that the earliest version this
range accepts is 1.0.0, and that Cargo lists the features of that old version. It is enough to see that `derive` has
a `+` in front of it.

From now on, when you see `cannot find derive macro` and the crate has clearly been added, ask yourself first: are
its features switched on? `cargo info crate-name` lists all its features (see Going Deeper below).

There is one more small pitfall, mentioned in Chapter 2: running `cargo` in the wrong folder gives an error that
starts with `error: could not find` and ends with `or any parent directory`. `cd` into the project folder first, then
run the command.

### Going Deeper: What Is Behind a Feature

> **💡 Analogy**
> When you buy an oven, besides the bare machine the maker offers a list of optional extras: a rotisserie, a steam
> box, a built-in thermometer. Each extra has a name, and you tick the ones you need. The maker also sets a few
> "factory defaults", say the baking tray; only those who tick "no defaults" get the bare machine alone.
> Several households in one building share one and the same oven: as soon as one household ticks the rotisserie,
> that oven has a rotisserie, and nobody gets the one "without a rotisserie".
>
> In program terms: the oven is a crate; the optional extras are its features; ticking is the `features = […]` in the
> dependency line; the "factory defaults" are the default features; the shared oven is this crate, compiled only once
> in a build.

**A crate registers its features in its own manifest.** The author of a crate registers all the switches in a
`[features]` table in the crate's own `Cargo.toml`. Here is a part of the manifest of `serde` (the version I looked
at; a few more lines are left out):

```toml
[features]
default = ["std"]
derive = ["serde_derive"]
```

`derive = ["serde_derive"]` reads as "switching on `derive` brings `serde_derive` along": `serde_derive` is an
optional dependency of `serde`, and with the feature off it is not included. `default = ["std"]` reads as "`std` is on
by default": when the dependency line does not say `default-features = false`, `std` is on. In the "First Run" section
above, the `serde_derive` hanging under `serde` in the output of `cargo tree --depth 2` was brought in by this very
line.

In the source code of `serde`, the line that passes the two macros `Serialize` and `Deserialize` on has
`#[cfg(feature = "serde_derive")]` on top of it. `#[cfg(…)]` is a conditional switch: when the condition in the
brackets holds, the line is compiled in; when it does not, it is as if it were not there. Switching on a feature
really does nothing but turn a few pieces of code like this from "not there" to "there". That is why the compiler
cannot find the macro when the feature is off.

**Default features, and "the bare machine only".** When the dependency line does not say
`default-features = false`, the default features are on, even when you also wrote `features = […]`. To see which
features a crate has and which ones are default, use `cargo info` (the page of every crate on docs.rs has a Feature
flags section too):

```bash
$ cargo info serde
serde #serde #serialization #no_std
A generic serialization/deserialization framework
version: …
license: MIT OR Apache-2.0
rust-version: …
documentation: https://docs.rs/serde
homepage: https://serde.rs
repository: https://github.com/serde-rs/serde
crates.io: https://crates.io/crates/serde/…
features:
 +default      = [std]
  std          = [serde_core/std]
  alloc        = [serde_core/alloc]
  derive       = [serde_derive]
  rc           = [serde_core/rc]
  serde_derive = [dep:serde_derive]
  unstable     = [serde_core/unstable]
note: to see how you depend on serde, run `cargo tree --invert serde@…`
```

Under `features:` each line is one feature; the right side of the equals sign is what it brings along; the `default`
with a `+` in front of it is the default feature, and it contains only `std`. The line
`serde_derive = [dep:serde_derive]` is a little special: it is not a switch the author made up in addition, it is
the name that comes with the optional dependency `serde_derive` itself (`dep:` means "dependency"), and switching it
on brings that dependency along. `cargo info` also tells you along the way what the crate is for and where its
documentation is. To leave out the default ones too, add `--no-default-features`, and the line in the manifest
gains `default-features = false`; to switch on several at once, separate them with commas: `--features a,b`.

**`cargo tree` knows which ones are on.** Features bring one another along: switching one on may switch on other
features it lists, and those in turn pull in new crates. Add `-e features` to `cargo tree` and you can see it
clearly:

```bash
$ cargo tree -e features -i serde --depth 1
serde v…
├── serde feature "default"
├── serde feature "derive"
├── serde feature "serde_derive"
└── serde feature "std"
```

`-i serde` (`i` is for invert) draws the tree upside down: not who `serde` uses, but which features are switched on
for `serde` in this build; `--depth 1` makes it list one level only. Of the four switches, `default` and `derive`
are what your manifest asked for; `serde_derive` and `std` came along with them: `derive` brings `serde_derive`, and
`default` brings `std`.

**A switch can only be switched on, never off.** This is the most easily misunderstood thing about features. In one
build, each crate is compiled only once (except when two versions are too far apart to be compatible; then they count
as two different crates). Everything in this build that uses the crate shares that one copy: as soon as one place
switches a feature on, the feature is on, and all the code that uses the crate sees the switched-on version. So
writing `default-features = false` on your own line only means "I did not ask for the default features"; when another
crate asks for them, the default features are on all the same. A function you want is guaranteed once you put it in
`features`; a function you do not want cannot be guaranteed to be absent.

When should a feature be switched on? When you use it. Each extra one often means a few more crates to compile, and
the program may grow with them. That is exactly why crate authors turn the functions not everybody needs into
switches that are off by default.

### Quick Reference: npm Commands and Their Cargo Equivalents

| Task | npm | Cargo |
|---|---|---|
| Create a project | `npm init` | `cargo new`, `cargo init` |
| Add or remove a dependency | `npm install lodash`, `npm uninstall lodash` | `cargo add serde_json`, `cargo remove serde_json` |
| Install the dependencies | `npm install` | `cargo build` (`cargo fetch` only downloads) |
| Install exactly the locked versions | `npm ci` | `cargo build --locked` |
| Update within the allowed ranges | `npm update` | `cargo update` |
| Show the dependency tree | `npm ls` | `cargo tree` |
| Run and test | `npm start`, `npm test` | `cargo run`, `cargo test` |
| Custom named commands | `"scripts"` in `package.json` | `[alias]` in `.cargo/config.toml` |
| Run a tool once | `npx create-vite` | no built-in equivalent |
| Install a tool for all projects | `npm install -g typescript` | `cargo install bacon` |
| Publish | `npm publish` | `cargo publish` |

> 📌 **See also**: [Ch. 8 — Crates and Modules](ch08-crates-and-modules.md) explains what a package, a library
> and a binary are, and how several packages share one lockfile in a workspace;
> [Ch. 15.1 — Essential Crates for JavaScript Developers](ch15-1-essential-crates-for-javascript-developers.md)
> goes deeper into `serde`; [Ch. 16.2 — Rust Tooling for JavaScript Developers](ch16-2-rust-tooling-ecosystem.md)
> covers Clippy, rustfmt, `cargo audit` and the other tools. Official references: [the Cargo Book](https://doc.rust-lang.org/cargo/),
> especially its page on [specifying dependencies](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html),
> and the [semantic versioning guide for npm](https://github.com/npm/node-semver).
> The tests this chapter touched on (`#[test]`, assertions, how to read a failure message) are covered in detail in
> [Ch. 14.1 — Testing](ch14-1-testing.md).

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Add a Dependency and Read a Report Card</strong> (click to expand)</summary>

**Challenge**: The JSON text below is a report card: the whole thing is an array, and each item is an object. Create a
project, add the two crates this chapter used, read the text into Rust, and find the highest score.

```json
[{"name": "Ada", "points": 91}, {"name": "Grace", "points": 97}, {"name": "Linus", "points": 85}]
```

1. Create the project with `cargo new scores`, go into the `scores` folder, and add the dependencies with two
   commands: `cargo add serde_json` and `cargo add serde --features derive`.
2. Define a struct `Score` with two fields, `name` (`String`) and `points` (`u32`), with
   `#[derive(Debug, Serialize, Deserialize)]`.
3. Read the text above into a `Vec<Score>`; when it cannot be read in, print the error the way this chapter's example
   does.
4. Write the function `fn highest(scores: &[Score]) -> u32`, returning the highest score; return 0 when the list is
   empty.
5. Print how many people are in the report card, and on the next line the highest score.
6. Write a test that checks `highest` returns 0 on an empty list (an empty list is written `&[]`, as in the exercises
   of Chapter 7). Run `cargo test`; everything must pass.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — src/main.rs
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Score {
    name: String,
    points: u32,
}

fn highest(scores: &[Score]) -> u32 {
    let mut top = 0;
    for score in scores {
        if score.points > top {
            top = score.points;
        }
    }
    top
}

fn run() -> Result<(), serde_json::Error> {
    let text = r#"[{"name": "Ada", "points": 91}, {"name": "Grace", "points": 97}, {"name": "Linus", "points": 85}]"#;
    let scores: Vec<Score> = serde_json::from_str(text)?;
    println!("{}", scores.len());     // 3
    println!("{}", highest(&scores)); // 97
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("invalid JSON: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::highest;

    #[test]
    fn an_empty_report_has_no_points() {
        assert_eq!(highest(&[]), 0);
    }
}
```

`cargo run` prints `3` and `97`; `cargo test` reports 1 test passed.

**Key takeaway**: adding a crate takes two steps: first `cargo add` writes it into the manifest, and only then can
the code `use` it; to use `#[derive(Serialize, Deserialize)]`, `serde` has to come with the `derive` feature. When
the JSON is an array whose items are objects, the Rust type is `Vec<Struct>`, and `from_str` checks the items one by
one against the struct.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Fix a Broken `Cargo.toml`</strong> (click to expand)</summary>

**Challenge**: Below are the `Cargo.toml` and `src/main.rs` of a project. The program itself is fine; the manifest has
two mistakes. Run it, read the errors, then change `Cargo.toml` only, so that both `cargo run` and `cargo test` pass.

```toml
[package]
name = "quiz"
version = "0.1.0"
edition = "2024"

[dependencies]
serde = "1"

[dev-dependencies]
serde_json = "1"
```

```rust
// Rust — src/main.rs
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Question {
    prompt: String,
    answer: u32,
}

fn run() -> Result<(), serde_json::Error> {
    let text = r#"[{"prompt": "6 times 7", "answer": 42}]"#;
    let questions: Vec<Question> = serde_json::from_str(text)?;
    println!("{} {}", questions[0].prompt, questions[0].answer);
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("invalid JSON: {error}");
    }
}
```

1. Create the project with `cargo new quiz` and save the two pieces above as `Cargo.toml` and `src/main.rs`.
2. Run `cargo run`. Look only at the first error, and think about which line of the manifest it corresponds to.
3. Run `cargo test` as well, and compare: which errors are gone, and which ones are still there? What do the ones
   that are gone tell you?
4. Change `Cargo.toml` only (not one character of the code), so that `cargo run` prints `6 times 7 42`.
5. Add a test module at the end of `src/main.rs` with one test: read the same JSON into `Vec<Question>` and assert
   that the `answer` of the first item is 42. Run `cargo test`; everything must pass.

<details>
<summary>🔑 Solution</summary>

The repaired `Cargo.toml`:

```toml
[package]
name = "quiz"
version = "0.1.0"
edition = "2024"

[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

The two mistakes are: `serde` does not have its `derive` feature switched on, so both `cargo run` and `cargo test`
report `cannot find derive macro`; `serde_json` was put into `[dev-dependencies]`, while the program itself (not a
test) uses it, so `cargo run` reports that it cannot find `serde_json` and `cargo test` does not: dev dependencies
are included only when the tests are compiled. The `cargo test` run has one more error, `E0277`, saying that
`Question` does not implement the trait `Deserialize`: it has the same cause as `cannot find derive macro`, and it
disappears too once the feature is switched on. Move `serde_json` to `[dependencies]` and rewrite the `serde` line
as an inline table, and it is fixed.

After step 5, `src/main.rs` looks like this (the first half is the same as in the task; only the test module at the
end is new):

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Question {
    prompt: String,
    answer: u32,
}

fn run() -> Result<(), serde_json::Error> {
    let text = r#"[{"prompt": "6 times 7", "answer": 42}]"#;
    let questions: Vec<Question> = serde_json::from_str(text)?;
    println!("{} {}", questions[0].prompt, questions[0].answer);
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("invalid JSON: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::Question;

    #[test]
    fn reads_the_first_question() {
        let text = r#"[{"prompt": "6 times 7", "answer": 42}]"#;
        let questions: Vec<Question> = serde_json::from_str(text).unwrap();
        assert_eq!(questions[0].answer, 42);
    }
}
```

`cargo test` reports 1 test passed.

**Key takeaway**: when reading errors, look at the first one, then find the line it corresponds to in the manifest:
a crate not found means it is not registered, or registered in the wrong table; a derive macro not found means a
feature is not switched on. When `cargo run` fails and `cargo test` does not, most likely that crate sits in
`[dev-dependencies]`.

</details>
</details>

***
