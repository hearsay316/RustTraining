## Rust Tooling for JavaScript Developers

> **What you'll learn:** which Rust tool does the job of `tsc`, Prettier, ESLint, typedoc and nodemon; how to run `cargo check`,
> `cargo fmt` and `cargo clippy`; how to read Clippy's output, switch one lint off with `#[allow(...)]` and make a warning fail a
> CI build with `-D warnings`; and which extra tools and VS Code extensions are worth installing.
>
> **Difficulty:** 🟢 Beginner

In JavaScript you put the tool chain together yourself: a compiler, a bundler, a formatter, a linter and a test runner, each
installed from npm, each with a configuration file of its own. Rust ships with most of that in one installation: rustup brings
the compiler `rustc`, the build tool `cargo`, the formatter `rustfmt` and the linter Clippy, and they work without any
configuration. This chapter puts a tool you know next to the Rust tool that does the same job.

### rustc and tsc

`tsc` is a package from npm with one job: turn TypeScript into JavaScript and report type errors. `rustc` is the compiler
itself; it comes with rustup, and cargo calls it, as an npm script calls `tsc`. It goes further than `tsc`: it produces machine
code, an executable file, not another language for Node or the browser to compile again at run time.

### cargo and npm

`cargo` is Rust's npm, yarn and pnpm in one tool, and its build tool and test runner too.
[Ch. 8.1 — Package Management: Cargo vs npm](ch08-1-package-management-cargo-vs-npm.md) covers `Cargo.toml`, versions,
`Cargo.lock`, registries and publishing; this chapter only looks at the tools around it.

### cargo check and tsc --noEmit

`tsc --noEmit` type-checks a project and writes nothing. `cargo check` does the same for Rust: it compiles the code far enough
to find every type error and every borrow error, then stops before machine code is generated, so it writes no executable. An
error looks as in a full build, and when everything is right the last line is `Finished`. You run it while you write, and
rust-analyzer (below) runs it for you every time you save a file. (The command outputs in this chapter come from a project made
with `cargo new cart`; `…` stands for what differs from run to run.)

### cargo fmt and Prettier

Prettier ends the discussions about layout by rewriting every file one way: `prettier --write .` formats the whole project, the
editor does it on save, and `.prettierrc` holds the few options there are. [rustfmt](https://github.com/rust-lang/rustfmt) plays
the same part in Rust, and `cargo fmt` runs it on every file of the project. Put this in `src/main.rs`:

```rust
// Rust — typed quickly: it compiles, it runs, and its layout is a mess
fn add(cart:&mut Vec<String>,item:&str){cart.push(item.to_string());}
fn main(){
    let mut cart=vec![String::from("apple")];
    add(&mut cart,"bread");add(&mut cart,"milk");
    println!("{} {:?}",cart.len(),cart);
}
```

After `cargo fmt` the same file looks like this and still prints `3 ["apple", "bread", "milk"]`: rustfmt only changes the
layout — spaces, line breaks, the position of braces — and sorts the `use` lines; it never changes what the code does.

```rust
// Rust — the same file after cargo fmt
fn add(cart: &mut Vec<String>, item: &str) {
    cart.push(item.to_string());
}
fn main() {
    let mut cart = vec![String::from("apple")];
    add(&mut cart, "bread");
    add(&mut cart, "milk");
    println!("{} {:?}", cart.len(), cart);
}
```

`cargo fmt --check` is the one for CI, like `prettier --check .`: it rewrites nothing, prints a diff and ends with exit code 1
when a file is not formatted. Like Prettier, rustfmt keeps its options few, all of them about layout: `max_width` (100 by
default) is Prettier's `printWidth`, `tab_spaces` (4 by default) is its `tabWidth`, and many of the others exist only on the
nightly toolchain. They go into a file `rustfmt.toml` or `.rustfmt.toml` in the project folder (`rustfmt --help=config` lists
them). And rustfmt never touches the inside of a string literal: a long message stays on one long line — break it up yourself.

### Clippy and ESLint

ESLint needs a dev dependency, a config file (`.eslintrc.*`, or `eslint.config.js` since version 9) and a choice of rules such
as `eslint:recommended` before it reports anything. Clippy needs none of that: it is part of the toolchain (`rustup component add
clippy` if it is missing), nothing has to be configured before it works, and its default set — the lint group `clippy::all` —
is already switched on at the warning level. As ESLint leaves the layout to Prettier, Clippy leaves it to rustfmt and looks at
the code only.

Here is code a JavaScript developer writes without a second thought; the outputs below come from saving it as `src/main.rs` of
that `cart` project, with the second warning left out. Paths are shown as on macOS and Linux; Windows prints `src\main.rs`.

```rust
// Rust — code a JavaScript developer writes: it compiles and runs, and Clippy has two remarks
fn total(prices: &[i32]) -> i32 {
    let sum: i32 = prices.iter().sum();
    // Clippy: unneeded `return` statement — help: remove `return`
    return sum;
}

fn main() {
    let mut cart = vec!["apple", "bread"];
    cart.push("milk");
    // Clippy: length comparison to zero — help: using `!is_empty` is clearer and more explicit: `!cart.is_empty()`
    if cart.len() > 0 {
        println!("{}", total(&[10, 20, 30])); // 60
    }
}
```

```bash
$ cargo clippy
```

```text
    Checking cart v0.1.0 (…)
warning: unneeded `return` statement
 --> src/main.rs:5:5
  |
5 |     return sum;
  |     ^^^^^^^^^^
  |
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-…/index.html#needless_return
  = note: `#[warn(clippy::needless_return)]` on by default
help: remove `return`
  |
5 -     return sum;
5 +     sum
  |

…

warning: `cart` (bin "cart") generated 2 warnings (run `cargo clippy --fix --bin "cart" -p cart -- ` to apply 2 suggestions)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in …
```

Read one warning in four steps. A warning starts with what is wrong; `src/main.rs:5:5` is the file, the line and the column.
The excerpt repeats that line, with carets (`^^^^`) under the part it is about. `= note:` names the lint — the name you need for
`#[allow(...)]` — and the URL above it is the lint's documentation. `help:` shows the fix as a diff: `-` the old line, `+` the
new one. Nothing has failed: Clippy only warned, and the program still runs and prints `60`.

```rust
// Rust — both remarks applied: cargo clippy is silent now
fn total(prices: &[i32]) -> i32 {
    prices.iter().sum()
}

fn main() {
    let mut cart = vec!["apple", "bread"];
    cart.push("milk");
    if !cart.is_empty() {
        println!("{}", total(&[10, 20, 30])); // 60
    }
}
```

Now `cargo clippy` prints only `Checking cart v0.1.0 (…)` and a `Finished` line. Two more things to know:

- A `for` loop over an index, as JavaScript writes it (`for i in 0..prices.len()`), gets `clippy::needless_range_loop` and the
  advice to iterate over the values directly ([Ch. 12 — Closures and Iterators](ch12-closures-and-iterators.md)).
- `cargo clippy --fix` applies the suggestions that are safe to apply by itself, as `eslint --fix` does — here both. It refuses
  to run outside a git repository or with uncommitted changes, so that you can always undo the result.

**Switching a lint off.** Fix the code when Clippy is right, which is nearly always. When a warning is wrong for your case,
switch that one lint off for the smallest item that needs it, and write the reason next to it:

```rust
// Rust — #[allow(...)] turns one lint off for the item right below it
#[allow(clippy::too_many_arguments)] // the eight values are dictated by the report format; grouping them would not help
pub fn submit(
    id: u32, name: &str, email: &str, active: bool, street: &str, city: &str, zip: &str, country: &str,
) -> String {
    format!("{id} {name} {email} {active} {street} {city} {zip} {country}")
}
```

Without the attribute, Clippy reports `this function has too many arguments (8/7)`. The attribute has two scopes:
`#[allow(clippy::…)]` for the item right below it, and `#![allow(clippy::…)]`, with the exclamation mark, at the top of `main.rs`
or `lib.rs`, for the whole crate. In both places the name can also be a whole group: `#![allow(clippy::all)]` switches off the
default group everywhere — that one switches Clippy off. `warn` and `deny` take the same places: `#![warn(clippy::unwrap_used)]`
switches on a lint that is off by default and reports every `unwrap()`, the rule of
[Ch. 6.1 — Exhaustive Matching and Null Safety](ch06-1-exhaustive-matching-and-null-safety.md).

**Levels for one run.** After `--` the same words set a level on the command line: `-A` allows, `-W` warns, `-D` denies.
`cargo clippy -- -W clippy::pedantic` switches on the stricter group `clippy::pedantic`, whose lints have more false positives,
and `cargo clippy -- -D warnings` turns every warning into an error — the command to put in CI, with `--all-targets` so that
the tests are checked too:

```bash
$ cargo clippy --all-targets -- -D warnings
```

On the code before the fix, the two warnings come back as `error:` and the command ends with `error: could not compile …`, so
the pipeline step fails. Cargo 1.97 and later can do the same without a flag: `[build] warnings = "deny"` in
`.cargo/config.toml`. `cargo clippy --explain len_zero` prints the documentation of a lint; the whole list is at
https://clippy.rust-lang.org/main/index.html, the project at https://github.com/rust-lang/rust-clippy.

***

## Tools Around the Compiler

`cargo test` is the counterpart of Jest and Vitest, with no dev dependency and no configuration to install;
[Ch. 14.1 — Testing](ch14-1-testing.md) shows `#[test]`, `assert_eq!` and how to read the output.

### rust-analyzer and the TypeScript Language Server

[rust-analyzer](https://rust-analyzer.github.io/) does for Rust what the TypeScript language server does for VS Code, and
you install it the same way, as the extension `rust-lang.rust-analyzer` ([Ch. 2 — Getting Started](ch02-getting-started.md));
it brings the program with it. It reads the whole project and feeds the editor completions, error messages, go-to-definition,
find-references, rename and the documentation on hover. It goes further: it shows the inferred type of a `let` binding and the
names of arguments right in the code, offers to implement missing trait methods, to add the missing arms of a `match` or to
fill in the fields of a struct literal, and puts `Run` and `Debug` buttons above `fn main` and above every test. Three settings in
VS Code's `settings.json` make it work like the tools you know: `"editor.formatOnSave": true` together with
`"[rust]": { "editor.defaultFormatter": "rust-lang.rust-analyzer" }` runs rustfmt on save, as the Prettier extension does, and
`"rust-analyzer.check.command": "clippy"` shows Clippy's lints in the editor, as the ESLint extension does (`clippy` is slower
than `check`). For debugging install a debugger extension, for example **CodeLLDB** (`vadimcn.vscode-lldb`): the `Debug` buttons
need one. **Even Better TOML** (`tamasfe.even-better-toml`) helps with `Cargo.toml`.

### cargo doc and typedoc

typedoc turns the `/** … */` comments of a TypeScript project into a documentation website. `cargo doc` does the same for the
`///` comments of a Rust crate; `cargo doc --open` also shows the result in the browser and ends with a line such as
`Opening …/target/doc/cart/index.html`. For a library crate only `pub` items appear; `--document-private-items` shows the rest
(for a program's `main.rs`, cargo does that by default), and `cargo test` runs the code blocks in `///` comments as tests.

### cargo build --release and the Production Build

`cargo build --release` is the production build: the optimisations are on, and the result is one executable in
`target/release/` (`cart.exe` on Windows) that contains your code and every dependency — nothing to bundle. It takes longer to
compile than the debug build; [Ch. 2 — Getting Started](ch02-getting-started.md) explains the two.

### Tools Worth Knowing: bacon, cargo expand, cargo bench, cargo audit

Only `cargo bench` is built in; install the others with `cargo install <name>`, which compiles them once for all projects.

- **bacon** (`cargo install --locked bacon`) watches the project and re-runs `cargo check` whenever a file changes, in a
  terminal next to your editor; `bacon clippy` and `bacon test` switch to those jobs. It is the counterpart of nodemon, which
  restarts a Node process on change. The older `cargo watch` is no longer updated. https://github.com/Canop/bacon
- **cargo expand** (`cargo install cargo-expand`) prints a file after all macros have been expanded: what `#[derive(Debug)]` and
  `println!` turn into ([Ch. 12.1 — Macros Primer](ch12-1-macros-primer.md)). https://github.com/dtolnay/cargo-expand
- **cargo bench** is built in and runs the benchmarks of a project. The compiler's own `#[bench]` attribute needs the nightly
  toolchain, so on stable the usual choice is the `criterion` crate in the `benches/` folder — the counterpart of benchmark.js
  or Vitest's `bench`. https://docs.rs/criterion
- **cargo audit** (`cargo install cargo-audit`) reads `Cargo.lock` and lists the dependencies with an entry in the RustSec
  advisory database — `npm audit` for Rust. https://rustsec.org/

***

### Quick Reference: JavaScript Tools and Their Rust Equivalents

| What you need | JavaScript / TypeScript | Rust |
|:---|:---|:---|
| Compile | `tsc` | `rustc`, called by cargo |
| Packages, build, run | `npm`, `yarn`, `pnpm` | Cargo: `cargo build`, `cargo run` |
| Type-check only | `tsc --noEmit` | `cargo check` |
| Format | Prettier: `prettier --write .` | rustfmt: `cargo fmt`, `cargo fmt --check` |
| Lint | ESLint: `eslint --fix` | Clippy: `cargo clippy`, `cargo clippy --fix` |
| Tests | Jest, Vitest: `npm test` | the built-in runner: `cargo test` |
| Documentation | typedoc | rustdoc: `cargo doc --open` |
| Production build | `npm run build` | `cargo build --release` |
| Re-run on change | nodemon | bacon: `bacon`, `bacon test` |
| Audit the dependencies | `npm audit` | `cargo audit` |
| Benchmarks | benchmark.js, Vitest `bench` | `cargo bench` with `criterion` |
| Editor support | TypeScript language server | rust-analyzer |

> 📌 **See also**: [Ch. 8.1 — Package Management: Cargo vs npm](ch08-1-package-management-cargo-vs-npm.md) goes through Cargo's
> package commands; [Ch. 14.1 — Testing](ch14-1-testing.md) covers `cargo test`; the [Cargo Book](https://doc.rust-lang.org/cargo/)
> has every cargo command.

***
