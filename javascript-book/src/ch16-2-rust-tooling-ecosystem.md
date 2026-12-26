## Rust Tooling for JavaScript Developers

> **What you'll learn:** which Rust tool does the job of `tsc`, Prettier, ESLint, typedoc and nodemon; how to run `cargo check`,
> `cargo fmt` and `cargo clippy`; how to read Clippy's output, switch one lint off with `#[allow(...)]` and make a warning fail a
> CI build with `-D warnings`; and which extra tools and VS Code extensions are worth installing.
>
> **Difficulty:** 🟢 Beginner

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Tooling ecosystem**: the whole set of programs that help you while you write software: the compiler, the
> formatter, the linter, the test tools and so on. "Ecosystem" says that each of them does its own job and that
> they work together, like a small society.
> - **`tsc`**: TypeScript's compiler (a compiler is the program that translates code into instructions a computer
> can run); it reports the type errors.
> - **Prettier**: the formatter most used in the JavaScript world. Formatting means: the code keeps its meaning, and
> only the indentation, the spaces and the line breaks are tidied up.
> - **ESLint**: a linter often used in JavaScript: it points out bad habits and error-prone places, but the program
> still compiles and runs.
> - **typedoc**: a tool that builds documentation (web pages) for a TypeScript project automatically.
> - **nodemon**: a small program that watches your JavaScript files and runs the program again whenever one changes.
> - **`cargo check`, `cargo fmt`, `cargo clippy`**: three commands of Cargo (Rust's butler): check the code
> only, without building a program; format; run Clippy.
> - **Clippy**: the linter that comes with Rust. It points out code that is not idiomatic and warns about it, but
> the program still compiles and runs. Chapter 16 introduced it.
> - **Output**: what a command prints on the screen when it has run.
> - **CI (continuous integration)**: the setup in which a server compiles and tests the code automatically every
> time the code is handed in. A CI build is one such run.
> - **VS Code**: a widely used code editor (the program you write code in). An extension is a plugin that adds a
> feature to it.

In JavaScript you put the tool chain together yourself: a compiler, a bundler, a formatter, a linter and a test runner, each
installed from npm, each with a configuration file of its own. Rust ships with most of that in one installation: rustup brings
the compiler `rustc`, the build tool `cargo`, the formatter `rustfmt` and the linter Clippy, and they work without any
configuration. This chapter puts a tool you know next to the Rust tool that does the same job.

### When to Use Which Tool

> **📖 Glossary** (terms of this section)
> - **`cargo test`**: Cargo's built-in test command; it runs the tests of the project. It comes later in this chapter.
> - **`cargo build --release`**: builds the finished product for users, the release build.
> - **Commit**: recording the current changes in the history with git. git is the tool that keeps the history of the
> changes to the code.

You do not have to run all of these tools every time. Pick one by what you are doing:

| What you are doing | What to run | Why this one |
|:---|:---|:---|
| Writing code and wanting to know whether it is right | `cargo check` | It only checks, without building a program, so it is faster than `cargo build` |
| Wanting the code to be more idiomatic | `cargo clippy` | One more round on how the code is written, beyond what the compiler has already reported |
| A piece of code is finished | `cargo fmt` | It tidies up the layout |
| A function, or its `///` documentation, has changed | `cargo test` | The examples in the documentation run too (see the `cargo doc` section below) |
| About to commit | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` | The same commands as in CI, so the problems show up locally first |
| Handing the program over to users | `cargo build --release` | It builds the optimized finished product |

Day to day, `cargo check` and `cargo fmt` are the ones you type most. The one with `-D warnings` can wait until you are
about to commit. When `cargo clippy` reports a warning while you work, the best thing is to fix it there and then before you
go on: as Chapter 16 said, treat them as you treat the errors from `tsc`. A warning that really has to wait must still be
gone by the time you commit, so that this command does not find a single one.

### `rustc` and `tsc`

> **📖 Glossary** (terms of this section)
> - **npm**: the package manager most used in the JavaScript world (a package manager is the program that looks after
> packages for you: it downloads them, remembers their versions and removes them when you no longer want them).
> - **yarn and pnpm**: two other package managers for JavaScript; they do the same job as npm.
> - **Build tool**: the program that runs the whole job of building: downloading the dependencies, calling the compiler and
> putting the result where it belongs.
> - **Machine code**: instructions that the computer's processor can run directly. An executable is a file that holds
> machine code and that the computer can run as it is; on Windows its name ends in `.exe`.
> - **npm script**: a named command in `package.json`, run with `npm run name`.
> - **Node**: the program that runs JavaScript on a computer directly, without a browser (its full name is Node.js).

`tsc` is a package from npm with one job: turn TypeScript into JavaScript and report type errors. `rustc` is the compiler
itself; it comes with rustup, and cargo calls it, as an npm script calls `tsc`. It goes further than `tsc`: it produces machine
code, an executable file, not another language for Node or the browser to compile again at run time.

### `cargo` and npm

`cargo` is Rust's npm, yarn and pnpm in one tool, and its build tool and test runner too.
[Ch. 8.1 — Package Management: Cargo vs npm](ch08-1-package-management-cargo-vs-npm.md) covers `Cargo.toml`, versions,
`Cargo.lock`, registries and publishing; this chapter only looks at the tools around it.

### `cargo check` and `tsc --noEmit`

> **📖 Glossary** (terms of this section)
> - **Type error**: using a value of one type as if it were of another, for example adding a piece of text to a
> number. Chapter 3 covered types.
> - **Borrow error**: an error that breaks a borrowing rule, for example changing something while somebody else is
> borrowing it just to look at it. Chapter 7 covered borrowing.

`tsc --noEmit` type-checks a project and writes nothing. `cargo check` does the same for Rust: it compiles the code far enough
to find every type error and every borrow error, then stops before machine code is generated, so it writes no executable. An
error looks as in a full build, and when everything is right the last line is `Finished`. You run it while you write, and
rust-analyzer (below) runs it for you every time you save a file. (The command outputs in this chapter come from a project made
with `cargo new cart`; `…` stands for what differs from run to run.)

### `cargo fmt` and Prettier

> **📖 Glossary** (terms of this section)
> - **Exit code**: the number a program hands to the system when it ends. 0 means all is well; any other number means
> something went wrong.
> - **diff**: the "before" and the "after" shown together; a line that starts with `-` was removed, a line that starts
> with `+` was added.
> - **Nightly toolchain**: the "trial version" of Rust, released every day, which comes with options that are not
> stable yet; the stable toolchain you normally install does not have them.

Prettier ends the discussions about layout by rewriting every file one way: `prettier --write .` formats the whole project, the
editor does it on save, and `.prettierrc` holds the few options there are. [rustfmt](https://github.com/rust-lang/rustfmt) plays
the same part in Rust, and `cargo fmt` runs it on every file of the project. Put this in `src/main.rs`:

> **💡 Analogy**
> What you hand in is a hastily written draft: the words are crammed together and the spacing between the lines varies. A
> scribe copies it out again without changing a single sentence, only laying it out in a fixed format. From then on every
> piece of work in the class is copied by him, and nobody needs to argue any more about whether the opening brace should go
> on its own line.
>
> In program terms: the draft is the code you wrote; the scribe is rustfmt (`cargo fmt`); the fixed format is its few
> options, written in `rustfmt.toml`.

```rust
// Rust — typed quickly: it compiles, it runs, and its layout is a mess
fn add(cart:&mut Vec<String>,item:&str){cart.push(item.to_string());}
fn main(){
    let mut cart=vec![String::from("apple")];
    add(&mut cart,"bread");add(&mut cart,"milk");
    println!("{} {:?}",cart.len(),cart);
}
```

What the Rust code above does: `add` is a function that puts one item into the shopping cart `cart`. `main` first makes
a cart that holds only `"apple"`, then uses `add` to put in `"bread"` and `"milk"`, and finally prints the number of items
and the whole list. It compiles and it runs; it is just all crammed together.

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
the ones the current toolchain has). And rustfmt never touches the inside of a string literal: a long message stays on one long
line — break it up yourself.

**Changing the value of an option.** When the default does not suit you, make a `rustfmt.toml` in the project folder (next to
`Cargo.toml`) and write one option per line. Try `max_width` first:

```toml
max_width = 80
```

In the code below, the `let subtotal = …` line is 87 characters wide, which does not exceed the default of 100, so `cargo fmt`
leaves it alone:

```rust
// Rust — the middle line is 87 characters wide, shorter than the default max_width (100)
fn main() {
    let subtotal = 3 * 4 + 1 * 20 + 2 * 35 + 5 * 12 + 10 * 3 + 4 * 15 + 7 * 6 + 2 * 25;
    println!("{subtotal}"); // 344
}
```

With `max_width = 80` in the file, run `cargo fmt` again: rustfmt breaks the line after the equals sign, and the program does
what it did before:

```rust
// Rust — what cargo fmt does with max_width = 80 in rustfmt.toml
fn main() {
    let subtotal =
        3 * 4 + 1 * 20 + 2 * 35 + 5 * 12 + 10 * 3 + 4 * 15 + 7 * 6 + 2 * 25;
    println!("{subtotal}"); // 344
}
```

Two more small things. First, when you misspell an option's name, rustfmt does not report an error; it only prints
`Warning: Unknown configuration option`, followed by the name it does not know, and then formats with that option left at its
default — so after changing the configuration, look at the screen for that line. Second, to keep one item (an item is a
self-contained piece of code, such as a function) in the layout you gave it by hand, write `#[rustfmt::skip]` above it, the
counterpart of Prettier's `// prettier-ignore`: rustfmt skips the item right below it.

### Clippy and ESLint

> **📖 Glossary** (terms of this section)
> - **Dev dependency**: a package used only while you write and test the program; it is not needed once the program has been
> handed to users.
> - **Config file**: a file full of settings that tells a tool how to do its work.
> - **Lint**: one rule of a linter. Each Clippy lint has a name, for example `clippy::needless_return`.
> - **Warning**: a line with which a tool says "this is not well written". It is not an error: the program still compiles
> and runs.
> - **git repository and commit**: git is the tool that keeps the history of the changes to the code; a project folder that
> it manages is a git repository; a commit records the current changes in the history.
> - **Item**: a self-contained piece of code, such as a function or a struct.
> - **Attribute**: a marker written in `#[…]` above an item, saying "there is something special about this".
> - **Index**: the number of an element in an array, counting from 0.
> - **Level**: how strictly a lint is enforced: allow (ignore it), warn (report it, but let it pass), deny (stop it as an
> error).

ESLint needs a dev dependency, a config file (`.eslintrc.*`, or `eslint.config.js` since version 9) and a choice of rules such
as `eslint:recommended` before it reports anything. Clippy needs none of that: it is part of the toolchain (`rustup component add
clippy` if it is missing), nothing has to be configured before it works, and its default set — the lint group `clippy::all` —
is already switched on at the warning level. As ESLint leaves the layout to Prettier, Clippy leaves it to rustfmt and looks at
the code only.

Here is code a JavaScript developer writes without a second thought; the outputs below come from saving it as `src/main.rs` of
that `cart` project, with the second warning left out. Paths are shown as on macOS and Linux; Windows prints `src\main.rs`.
Clippy's wording differs a little from version to version, and which lints fire and in which order can differ too: what is on
your own screen is what counts.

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

What the Rust code above does: the `total` function adds up a list of prices, stores the result in `sum` and returns it with
`return sum;`. `main` makes a cart, puts in a third item and then, as long as the cart holds more than 0 items, prints `60`,
the sum of the three prices (10, 20 and 30). There is nothing wrong with this code: it compiles and it runs; Clippy just has
two remarks about it.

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

> **💡 Analogy**
> Chapter 16 compared Clippy to a language teacher marking essays. The teacher's notes follow a fixed form: first what is
> wrong, "this sentence is wordy", with the page and the position written next to it; then the sentence is copied out with a
> line drawn under it; then the rule that was applied is signed, and whoever does not understand can look it up in the book of
> rules; and at the end comes the correction — the old sentence crossed out, the new one in its place. That the teacher has
> marked it does not mean the essay failed: you can still hand it in.
>
> In program terms: the note is a Clippy warning; "which page, which position" is `src/main.rs:5:5`; the sentence copied out
> and underlined is the line with the `^^^^`; the rule the teacher signed is the lint's name in the `= note:` line, and the
> book of rules is the URL above it; the correction is the diff after `help:`; "you can still hand it in" is that the program
> still runs.

Read one warning in four steps. A warning starts with what is wrong; `src/main.rs:5:5` is the file, the line and the column —
line 5, column 5 (paste the whole code block above, first comment line included, into `src/main.rs`, and the line numbers line
up exactly). The excerpt repeats that line, with carets (`^^^^`) under the part it is about. `= note:` names the lint — the name
you need for `#[allow(...)]` — and the URL above it is the lint's documentation. `help:` shows the fix as a diff: `-` the old
line, `+` the new one. Nothing has failed: Clippy only warned, and the program still runs and prints `60`.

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

What the Rust code above does: `total` now returns the result of `prices.iter().sum()` directly, instead of first storing it
in `sum` and then writing `return`; the condition in `main` has become `!cart.is_empty()` (read it as "the cart is not
empty"), which is more to the point than "the length is greater than 0".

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

What the Rust code above does: the `submit` function takes eight parameters — an id, a name, an email address, whether the
customer is active, a street, a city, a zip code and a country — and uses `format!` to join them into one line, separated by
spaces, which it returns. The `#[allow(clippy::too_many_arguments)]` above the function is an attribute that means "for the
function below, do not bring up 'too many arguments'"; the comment at the end of the line gives the reason.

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

**Setting a number for a lint.** Some lints have a number behind them. For "too many arguments" the default limit is 7, which
is why the warning says `this function has too many arguments (8/7)`: before the slash is the actual number of parameters, after
it the limit. On the JavaScript side, such numbers are written in ESLint's config file together with the level:

```js
// JavaScript — eslint.config.js: ESLint's config file, one rule per line
export default [
  {
    rules: {
      "no-unused-vars": "warn",   // a variable that is defined but never used: warn
      "max-params": ["warn", 3],  // more than 3 parameters: warn
    },
  },
];
```

Rust keeps the level and the number apart. You have seen the level written in two places: in the code (`#[allow]`, `#[warn]`,
`#[deny]`) and on the command line (`-A`, `-W`, `-D`). It can also go into the project's config file, as with ESLint: into a
`[lints.clippy]` table in `Cargo.toml`:

```toml
[lints.clippy]
unwrap_used = "warn"       # switch on a lint that is off by default
needless_return = "deny"   # turn the default warning into an error
```

It covers all the code of the project. The Clippy lints in the table are used only by `cargo clippy`; `cargo build` ignores
them. The number goes into another file, `clippy.toml` (also in the project folder, next to `Cargo.toml`):

```toml
too-many-arguments-threshold = 3
```

With this line in place, run `cargo clippy`: the eight-parameter `submit` (with the `#[allow(...)]` removed) now gets
`this function has too many arguments (8/3)`: the limit after the slash has gone from 7 to 3. Watch out for a small habit of
Cargo: when only `clippy.toml` has changed and not one character of the source files, `cargo clippy` simply reuses the result
of the last run, and you see no change; change `src/main.rs` a little and run again (or run `cargo clean` first), and it checks
again. There are two ways to find out what each setting is called. One is to run `cargo clippy --explain too_many_arguments`:
the end of the output names the setting, `too-many-arguments-threshold`, and its default value, 7. The other: a misspelled
name is nothing to be afraid of. Write `too-many-arguments-treshold`, say, and Clippy reports `error: unknown field name`,
asks whether you meant `too-many-arguments-threshold`, and lists all the names there are underneath.

***

## Tools Around the Compiler

`cargo test` is the counterpart of Jest and Vitest, with no dev dependency and no configuration to install;
[Ch. 14.1 — Testing](ch14-1-testing.md) shows `#[test]`, `assert_eq!` and how to read the output.

### rust-analyzer and the TypeScript Language Server

> **📖 Glossary** (terms of this section)
> - **Language server**: a program that keeps reading your whole project in the background. It does not show anything on the
> screen itself; it passes the information to the editor, which shows it for you — the "go-between" behind the editor. The
> TypeScript language server is the one that gives an editor its TypeScript support.
> - **Completion**: you type the first letters, and the editor fills in the rest for you.
> - **Go to definition, find references, rename**: click a name to jump to where it is defined; find every place that uses
> it; change the name everywhere at once.
> - **trait, `match`, struct literal**: a trait (a list of capabilities) says "what can be done"; `match` branches by case; a
> struct literal makes a value by writing `Name { field: value }`. Chapter 10, Chapter 6 and Chapter 5 covered them.
> - **Debugger**: a tool that lets a program run step by step, slowly, and stop whenever you want to look at what is inside the
> variables.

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

> **💡 Analogy**
> A teaching assistant pulls up a chair and sits down next to you, with all the notes of your course spread out on the desk.
> Every time you put your pen down, he reads through the page you have just written and says quietly, "that word is
> misspelled"; when you ask "where was this name defined?", he turns to that page and points at it; when you stop halfway
> through a sentence, he carries on where you left off and suggests the next words.
>
> In program terms: the notes are your whole project; putting the pen down is saving the file; the assistant reading the page
> is rust-analyzer running `cargo check` for you; the quiet remarks are the error messages that appear right in the editor;
> turning to the page with the definition is go-to-definition; carrying on with your sentence is completion.

### `cargo doc` and typedoc

> **📖 Glossary** (terms of this section)
> - **Doc comment**: a comment written in the code that says what something is for. In TypeScript it is written `/** … */`, in
> Rust after `///`. A tool can collect them and build a documentation website from them.
> - **Library**: the part of the code that is there for others to call. The things marked `pub` in a crate are public and
> others can use them; the ones without it are private.

typedoc turns the `/** … */` comments of a TypeScript project into a documentation website. `cargo doc` does the same for the
`///` comments of a Rust crate; `cargo doc --open` also shows the result in the browser and ends with a line such as
`Opening …/target/doc/cart/index.html`. For a library crate only `pub` items appear; `--document-private-items` shows the rest
(for a program's `main.rs`, cargo does that by default), and `cargo test` runs the code blocks in `///` comments as tests.

A doc comment can also hold an example. typedoc puts the example that follows `@example` into the page as it is, but does not
run it; on the Rust side `cargo test` runs the example as a test, called a documentation test. Here is the JavaScript way first:

```js
// JavaScript — an example in a JSDoc comment: typedoc puts it into the documentation, but does not run it
/**
 * Adds up the prices.
 * @param {number[]} prices a list of prices
 * @returns {number} the sum
 * @example
 * total([10, 20, 30]); // 60
 */
function total(prices) {
  return prices.reduce((sum, price) => sum + price, 0);
}

console.log(total([10, 20, 30])); // 60
```

The Rust version goes into the `src/lib.rs` of a library (a project made with `cargo new shop --lib` has that file).
Documentation tests only run on a library; the ones in a program's `main.rs` do not count:

```rust
// Rust — src/lib.rs: an example in a doc comment, which cargo test runs as a test
/// Adds up the prices.
///
/// ```
/// let sum = shop::total(&[10, 20, 30]);
/// assert_eq!(sum, 60);
/// ```
pub fn total(prices: &[i32]) -> i32 {
    prices.iter().sum()
}
```

What the Rust code above does: the lines that start with `///` are doc comments. Inside the comment, three backticks mark off
a code block: `cargo doc` prints it on the page as the example, and `cargo test` copies it out and compiles and runs it on its
own. The example calls `total` through the library's name, `shop`, and checks with `assert_eq!` (assert that both sides are
equal) that the result is 60. To run only the documentation tests, use `cargo test --doc`. Run it in the `shop` project and the
output looks like this (`src\lib.rs` on Windows):

```text
   Compiling shop v0.1.0 (…)
    Finished `test` profile [unoptimized + debuginfo] target(s) in …
   Doc-tests shop

running 1 test
test src/lib.rs - total (line 4) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …

all doctests ran in …; merged doctests compilation took …
```

`(line 4)` says that the example was copied from line 4 of the file. If the example is wrong by accident, 61 instead of 60, say,
the line becomes `test src/lib.rs - total (line 4) ... FAILED`, and underneath it lists `left: 60` and `right: 61`, as a normal
failing test does. So after changing a function, remember to let the examples in the documentation run too.

### `cargo build --release` and the Production Build

> **📖 Glossary** (terms of this section)
> - **Debug build / release build**: the two finished forms of the same code. A debug build is for the developer; a release
> build is for users. Chapter 2 covered them.
> - **Optimisation**: what the compiler does to make the program run faster, at the price of a slower compile.

`cargo build --release` is the production build: the optimisations are on, and the result is one executable in
`target/release/` (`cart.exe` on Windows) that contains your code and every dependency — nothing to bundle. It takes longer to
compile than the debug build; [Ch. 2 — Getting Started](ch02-getting-started.md) explains the two.

### Tools Worth Knowing: bacon, `cargo expand`, `cargo bench`, `cargo audit`

> **📖 Glossary** (terms of this section)
> - **Dependency**: the packages and crates your project needs but that you did not write yourself.
> - **Macro**: code that writes code, like a rubber stamp: before compiling, it stamps out an identical piece of code for
> you. Chapter 12.1 covers it.
> - **Benchmark**: a test that times a piece of code and compares which way of writing it is faster.
> - **Vulnerability**: a flaw in a package or crate that somebody can exploit to do damage. Once it is found, it is entered on
> a public list.
> - **RustSec**: the team of the Rust community that collects and publishes these security vulnerabilities.

Only `cargo bench` is built in; install the others with `cargo install <name>`, which compiles them once for all projects.

> **💡 Analogy**
> In a restaurant, a few helpers are at work all the time. A doorman sits by the entrance: whenever anything in the room gets
> moved, he goes through the whole room again and reports a problem at once. The recipe book is folded up; someone unfolds it
> completely, so that the full text of every page can be read. Someone with a stopwatch times each dish from the order to the
> serving. And someone checks every ingredient in the store room against a "recall list".
>
> In program terms: the doorman is bacon, something being moved is a file changing, and going through the room again is
> running `cargo check` again; the one who unfolds the recipe book is cargo expand, the folded-up content is the macros, and
> the full text after unfolding is the code after the macros have been expanded; the stopwatch is cargo bench and criterion;
> the recall list is RustSec's vulnerability advisory database, and checking against the list is cargo audit.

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

### Common Mistakes

When you use a tool the wrong way, its error message rarely says "you are using it wrong" outright. The two pitfalls below are
the easiest to fall into.

**Mistake 1: `-D warnings` written in front of `--`.**

```bash
$ cargo clippy -D warnings
```

```text
error: unexpected argument '-D' found

Usage: cargo.exe check [OPTIONS]

For more information, try '--help'.
```

The three lines say: an argument `-D` that is not known was found; the usage is `cargo check` plus some options; for more, try
`--help`. This is the output on Windows, which is why it says `cargo.exe`; on macOS and Linux the middle line reads
`Usage: cargo check [OPTIONS]`.

Why it is wrong: `--` is a dividing line. The options in front of it are read by Cargo itself; only the ones behind it are
passed on to Clippy. `-D` was written in front, so Cargo itself read it, but `-D` is not among Cargo's options, hence the
error. The fix is to add the `--`:

```bash
$ cargo clippy -- -D warnings
```

From now on, when you see `unexpected argument`, first ask whether an option should have gone after the `--`. In the same way,
the `--release` in `cargo run --release` is Cargo's option; to hand it to your own program, write `cargo run -- --release`
([Ch. 2 — Getting Started](ch02-getting-started.md) covered this). Who owns each side of the `--` is what the Going Deeper
section at the end of this chapter explains.

**Mistake 2: spelling the lint's name from the title of the warning.**

```rust
// Rust — ❌ the lint's name is spelled wrong: the old warning is still there, and a new one has joined it
// the title of the warning is "unneeded `return` statement", so the name was spelled from the title
#[allow(clippy::unneeded_return)]
fn total(prices: &[i32]) -> i32 {
    let sum: i32 = prices.iter().sum();
    return sum;
}

fn main() {
    println!("{}", total(&[10, 20, 30])); // 60
}
```

Run `cargo clippy` and you get two warnings. The first is copied below; the second is the ``unneeded `return` statement`` seen
earlier, left out here:

```text
warning: unknown lint: `clippy::unneeded_return`
 --> src/main.rs:3:9
  |
3 | #[allow(clippy::unneeded_return)]
  |         ^^^^^^^^^^^^^^^^^^^^^^^ help: did you mean: `clippy::needless_return`
  |
  = note: `#[warn(unknown_lints)]` on by default

warning: unneeded `return` statement
…
```

Why it is wrong: the lint's name is not in the title but on the `= note:` line, and it is `needless_return`, not
`unneeded_return`. The name did not match, so `#[allow(...)]` switched nothing off, and the old warning is still there.

The first warning means "unknown lint": there is no lint with that name at all. After `did you mean` comes its guess at the
closest name. This time the guess is right, but it can be wrong (when `too_many_arguments` is misspelled as `too_many_args`, it
guesses `too_many_lines`), so do not follow the guess; follow the `= note:` line:

```rust
// Rust — ✅ the name copied from the = note: line
#[allow(clippy::needless_return)] // only to show the syntax: the warning is right, so removing the return as above is better
fn total(prices: &[i32]) -> i32 {
    let sum: i32 = prices.iter().sum();
    return sum;
}

fn main() {
    println!("{}", total(&[10, 20, 30])); // 60
}
```

Now `cargo clippy` prints only `Checking cart v0.1.0 (…)` and a `Finished` line.

By the way, one more small pitfall. `cargo clippy --fix` has to change your files, so it refuses to run when the project is not
in a git repository or has uncommitted changes; the error starts with `error: no VCS found for this package` (the project is
not in a git repository) or `error: the working directory of this package has uncommitted changes` (there are uncommitted
changes), and the matching option follows right after: `--allow-no-vcs` and `--allow-dirty`. The safest way is to commit first
and then run it.

### Going Deeper: What Happens Behind `cargo clippy`

> **📖 Glossary** (terms of this section)
> - **Subcommand**: the word that comes after `cargo`, for example `build` in `cargo build`.
> - **Wrapper**: a layer around another program. It lets the program inside do its work as usual and adds its own work before
> and after.

> **💡 Analogy**
> A courier company's sorter only understands the items on his own form: express, insured, cash on delivery. There is an "open
> and inspect" service, for which a pickier inspector comes to take the shift of the usual one: he first goes through the usual
> inspector's whole procedure without skipping a detail, and then checks a few more points against an extra list of his own. A
> line is drawn on the parcel: what is written in front of the line is meant for the sorter; what is written behind it the
> sorter does not read at all and hands to the inspector unopened.
>
> In program terms: the sorter is Cargo; the inspector who takes over is Clippy, standing in for the compiler `rustc`; the
> usual inspector's procedure is the compiler's own checks, and the extra list is Clippy's lints; the line on the parcel is
> `--`. Who the inspector is and what he received can be seen by adding `-v`.

In the error of Mistake 1, the middle line says `Usage: cargo.exe check [OPTIONS]`: what `cargo clippy` runs underneath turns
out to be a `cargo check`. Following this clue shows two things.

**First: Cargo does not know Clippy.** Subcommands such as `build` and `check` are Cargo's own; `clippy` is not among them.
When you type `cargo clippy`, all Cargo does is look for a program called `cargo-clippy` and hand the job to it once it has
found one. `cargo --list` lists every command it can run; once Clippy is installed there is a line `clippy` in it.

It is the same with the tools you install with `cargo install`: when the program's name starts with `cargo-`, you run it as
`cargo name`, as with cargo-expand; when it does not, as with bacon, you just type its name. If you insist on typing
`cargo bacon` when it is not installed, you get ``error: no such command: `bacon` ``, followed by two `help:` lines, one of
which tells you to look with `cargo search cargo-bacon`.

**Second: Clippy works in the compiler's place.** What `cargo-clippy` runs for you is a `cargo check` in which "the compiler"
has been swapped from `rustc` to `clippy-driver`. Add `-v` (verbose, which prints the commands that really run, one per line)
after `cargo clippy` and you can see the line below. This is the output on Windows: the backslashes in the paths are the
Windows way of writing them, and `…` stands for what is left out:

```text
     Running `…\bin\clippy-driver.exe '…\bin\rustc.exe' --crate-name cart --edition=2024 'src\main.rs' …`
```

`clippy-driver` is a wrapper: the thing right after it on the command line is the real `rustc`. It first does all the checks the
compiler is supposed to do, and then adds its own. That explains three things.

First, Clippy's warnings look exactly like the compiler's, because the same program reports them. Second, the warnings of
`cargo clippy` have two sources. In the code below the compiler reports one and Clippy another:

```rust
// Rust — the same code: the compiler and Clippy each report a warning
fn total(prices: &[i32], member: bool) -> i32 {
    let sum: i32 = prices.iter().sum();
    return sum;
}

fn main() {
    println!("{}", total(&[10, 20, 30], true)); // 60
}
```

| Command | Result |
|:---|:---|
| `cargo build` | 1 warning: the compiler says that the parameter `member` is unused |
| `cargo clippy` | 2: that one, plus Clippy's "unneeded `return` statement" |
| `cargo clippy -- -D warnings` | 2 errors; the compile fails |

The `= note:` line of each warning tells you who reported it: a name with `clippy::` in it is Clippy's; one without is the
compiler's own.

Third, `-D warnings` covers both kinds, because `warnings` is a group built into the compiler that simply means "all warnings".
`cargo check` and `cargo build` cannot be followed by `-- -D warnings`, though: they do not pass options on for you as
`cargo clippy` does, and when Cargo reads `-D` it reports the `unexpected argument` seen before.

By now the meaning of `--` is clear: what comes before it, Cargo reads itself; what comes behind it, Cargo does not look at and
passes on to the program that the command calls in the end. `cargo run` hands it to your program, `cargo test` to the test
binary, `cargo clippy` to clippy-driver. `-A`, `-W` and `-D` are exactly how the compiler sets a lint's level, which is why they
have to go behind the line.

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
