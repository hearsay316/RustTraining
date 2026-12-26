## Best Practices

> **What you'll learn:** how to design with types so that a wrong value cannot be written (`enum`,
> `Option`, `Result`), how to choose an error-handling strategy (`unwrap`, `thiserror`, `anyhow`),
> which JavaScript habits to unlearn, and what to do when the compiler rejects your code
> (`rustc --explain E0382`, named steps, narrower borrows).
>
> **Difficulty:** 🟡 Intermediate

The earlier chapters taught you the pieces; this one is about putting them together: how to think
before you type, how to handle errors, which habits to drop, and what to do when the compiler says no.

***

## Think in Rust: Let the Types Do the Work

In JavaScript a value can be almost anything at run time, so the code checks: `if (!user)`,
`if (typeof x === "number")`. TypeScript adds checks before run time, but only where you wrote the
types, and `any` switches them off. Rust lets you move the checks into the types.

### Only These Cases Are Possible

A JavaScript object describes its state with loose fields, and nothing stops two of them from
contradicting each other. You find out when the program runs.

```js
// JavaScript — three loose fields, and one combination that should never exist
const user = { name: "Ada", isActive: true, isBanned: false };
user.isBanned = true;                          // a banned user who is still active
console.log(user.isActive && user.isBanned);   // true — a state that should be impossible, and nothing stopped it
```

```rust
// Rust — an enum has exactly three variants, so a fourth state cannot be written
enum Status { Active, Inactive, Banned }

struct User {
    name: String,
    status: Status,       // one field instead of two booleans that can disagree
}

fn can_log_in(user: &User) -> bool {
    match user.status {
        Status::Active => true,
        Status::Inactive | Status::Banned => false,
    }
}

fn main() {
    let user = User { name: String::from("Ada"), status: Status::Banned };
    println!("{}: can log in = {}", user.name, can_log_in(&user));   // Ada: can log in = false
    // let other = Status::Paused;   // ❌ error[E0599]: no variant, associated function, or constant named `Paused` found for enum `Status`
}
```

The pattern is called **making invalid states unrepresentable**: "active and banned" is not a value
anybody can build, so the check you would have written is not needed and no test can forget it. And
`can_log_in` must handle every variant — leave one out and the program does not compile. `Option<T>`
and `Result<T, E>` are the same idea for "maybe nothing" and "it failed". So write a function's
signature first and ask whether a caller could pass something meaningless; if so, change the type
until the answer is no — an enum instead of a `String`, a `struct UserId(u32)` instead of a `u32`.

### An Opponent First, Then an Ally

At first the compiler turns down most of what you write. First it is your **opponent**: you put a rule
into a type, and the compiler lists every place that breaks it; that list is the work. Then it is an
**ally**: the rule is checked again on every compile. Add a variant to `Status`, and every `match` that
forgets it stops compiling, with file names and line numbers
([Ch. 6.1 — Exhaustive Matching and Null Safety](ch06-1-exhaustive-matching-and-null-safety.md));
rename a field, and every use is an error until it is fixed. In JavaScript you search and hope. TypeScript
gives you a similar list, but its check is a separate tool that only reports: the JavaScript runs anyway,
and tools such as esbuild and Babel remove the types without checking them. In Rust the check is the compiler.

***

## An Error-Handling Strategy

Chapter 9 showed the mechanics: `Result<T, E>`, `?`, `panic!`. The strategy is one sentence:
**expected failures are values, bugs are panics.** Anything a user, a file or the network can cause —
a missing setting, text that is not a number, a server that is down — comes back as an `Err`. A
panic is for a state that should be impossible; `unwrap()` and `expect("…")` are panics in disguise.

### When `unwrap` Is Acceptable

`unwrap()` says: "if this is `None` or `Err`, the program is wrong, so stop it". That is true in
tests, where the panic fails the test, for a literal you have just typed, and for a rule you have
proved on the lines above. It is false for anything that comes from outside the program.

```rust
// Rust — unwrap is fine where a failure means "the program is wrong", not "the input was bad"
fn main() {
    let port: u16 = "8080".parse().unwrap();              // ✅ a literal: if this fails, the program is wrong
    let arg = std::env::args().nth(1);
    // let arg = arg.unwrap();                            // ❌ started without an argument: panics
    let arg = arg.unwrap_or_else(|| String::from("guest"));   // ✅ expected: a real answer
    println!("{port} {arg}");                             // 8080 guest
}
```

For input from outside there are three honest answers: return a `Result` and let the caller decide;
give a default with `unwrap_or`, `unwrap_or_else` or `unwrap_or_default`; or, in a small
command-line tool, end the program with a message that says what to do (`expect("usage: …")` does
that, and `clap` does it properly, Chapter 2). Where `unwrap()` is fine, `expect("…")` is better:
its message says why you believed the call was safe.

### Libraries Use thiserror, Applications Use anyhow

Ask who calls the code. A library — code other people call — returns its own error type, so a
caller can react to one kind of failure and pass on the rest. An application — code that only
`main` calls — has nobody left to react: one error type that holds everything is enough.

```js
// JavaScript — a package throws its own error class; the application catches it at the top
class MissingFieldError extends Error {}
function readNumber(config, field) {
  if (!(field in config)) throw new MissingFieldError(`the field ${field} is missing`);
  return Number(config[field]);
}
try {
  readNumber({}, "port");
} catch (error) {
  console.log(error instanceof MissingFieldError, error.message);   // true the field port is missing
}
```

```rust
// Rust — the library returns its own error type; the application adds context and prints it
use anyhow::Context;
use std::collections::HashMap;
use thiserror::Error;

#[derive(Debug, Error)]
enum ConfigError {                                   // the library: one variant per way to fail
    #[error("the field {0} is missing")]
    Missing(&'static str),
    #[error("the field {0} is not a number")]
    NotANumber(&'static str),
}

fn read_number(config: &HashMap<&str, String>, field: &'static str) -> Result<u16, ConfigError> {
    let text = config.get(field).ok_or(ConfigError::Missing(field))?;
    text.parse().map_err(|_| ConfigError::NotANumber(field))
}

fn main() -> anyhow::Result<()> {                    // the application: anyhow::Result, plus context
    let config = HashMap::from([("port", String::from("8080")), ("timeout", String::from("soon"))]);
    println!("port {}", read_number(&config, "port").context("reading the configuration")?);
    println!("timeout {}", read_number(&config, "timeout").context("reading the configuration")?);
    Ok(())
}
```

Running it prints `port 8080`, then `Error: reading the configuration`, `Caused by:` and
`the field timeout is not a number`, and exits with code 1. The library says exactly what can go
wrong: a caller matches on the variants — the `instanceof` test of the JavaScript version, except
that the compiler refuses a `match` that forgets one. The application says what it was doing:
`.context("…")` wraps an error without losing its cause. Never return `anyhow::Result` from a
library: it forces the `anyhow` crate on every caller and takes away the variants to match on
([Ch. 9.1 — Crate-Level Error Types and Result Aliases](ch09-1-crate-level-error-types-and-result-alias.md)).

***

## Habits to Leave Behind

Seven habits travel with you from JavaScript, and most of them compile in Rust without a word, which
is what makes them hard to notice.

### Cloning Everywhere

```js
// JavaScript — giving an array a second name copies nothing
const cart = ["apple", "bread"];
const receipt = cart;          // a second name for the same array
receipt.push("milk");
console.log(cart.length);      // 3 — `cart` changed too
```

```rust
// Rust — a function that only reads takes a reference; nothing is copied
fn receipt(cart: &[String]) -> String {
    cart.join(", ")
}

fn main() {
    let cart = vec![String::from("apple"), String::from("bread")];
    // let text = receipt(&cart.clone());      // compiles — and copies the whole list for nothing
    let text = receipt(&cart);                 // ✅ lends the list; `cart` is still yours
    println!("{text} | {} items", cart.len());  // apple, bread | 2 items
}
```

Write the call without `clone()` first. When the compiler answers `error[E0382]` — a value used after
it was moved — it is asking whether the function must keep the value. If it only reads, change the
parameter to a reference. If it must keep it, pass the value and let it move. Reach for `clone()`
only when the caller needs the value again *and* the function needs its own copy.

### Passing `String` Where `&str` Would Do

In JavaScript a string is just a string; in Rust somebody owns it. The rule is short. A function that
only reads takes `&str`; a caller lends its `String` by writing `&text`. A function that builds new
text returns `String`; a struct that must keep text owns a `String`; fixed text is a `&'static str`
literal. `fn shout(text: String)` compiles, but it makes every caller give up a whole `String`, and
clippy's `ptr_arg` warns about `&String` and `&Vec` parameters where `&str` or `&[T]` would do.

### Index Loops, and Ignoring Clippy

`cargo build` accepts the next program and it runs. Clippy, the linter that comes with Rust, has a
remark on each of the four marked lines — and the second function is the same thing without them.

```rust
// Rust — the first function compiles and runs; clippy objects to the four marked lines
fn total(cart: &Vec<u32>, active: bool) -> u32 {     // `&Vec` where a slice will do
    let mut total = 0;
    for i in 0..cart.len() {                         // the loop only uses `i` to index `cart`
        if cart[i] < 50 {
            total += cart[i];
        }
    }
    if active == true {                              // `active` says the same
        return total;
    }
    return 0;                                        // an unneeded `return`
}

fn total_clean(cart: &[u32], active: bool) -> u32 {   // ✅ a slice, an iterator chain, no `return`
    let sum: u32 = cart.iter().copied().filter(|price| *price < 50).sum();
    if active { sum } else { 0 }
}

fn main() {
    let cart = vec![30, 45, 120];
    println!("{} {}", total(&cart, true), total_clean(&cart, false));    // 75 0
}
```

Clippy's four warnings: *the loop variable `i` is only used to index `cart`*, *equality checks against
true are unnecessary*, *unneeded `return` statement*, and *writing `&Vec` instead of `&[_]` involves
a new object where a slice will do*. The index loop is a habit of its own: an iterator chain uses the
same `map` and `filter` you use on arrays in JavaScript, with no index to go out of bounds
([Ch. 12 — Closures and Iterators](ch12-closures-and-iterators.md)). Treat clippy warnings as you
treat errors from `tsc`: fix them before you move on. `cargo clippy --fix` applies only the
suggestions that need no editing (`== true` and the last `return` here) and leaves the rest; since it
edits files, it refuses to run unless the package sits in a clean git working copy — commit first, or
pass `--allow-dirty`. Many projects run `cargo clippy -- -D warnings` in CI so that a warning fails
the build ([Ch. 16.2 — Rust Tooling for JavaScript Developers](ch16-2-rust-tooling-ecosystem.md)).

### Three More in Brief

- **Fighting the borrow checker.** When a borrow error appears, do not just add `clone()`, `Rc` or
  `RefCell` until it goes away: `RefCell` moves the same check to run time, where a violation
  panics, and the design that caused the problem stays. The compiler is asking who may change a
  value, and for how long; the last section of this chapter shows the moves that answer it.
- **One giant struct.** The class that holds the whole application becomes a struct with thirty
  fields and thirty methods. Split it by concept — one small `struct` and `impl` per concept — and
  let a function take the part it needs (an `&Address`), not the whole (`&Customer`). Fields that
  are `Option` because they matter in only some states are an enum in disguise; see the first section.
- **Copying class inheritance.** There is no `extends`. An `Admin` owns a `User`
  (`struct Admin { user: User }`), and when several types must go through one function, a trait
  does what the base class did ([Ch. 10 — Traits and Generics](ch10-traits-and-generics.md));
  [Ch. 15 — Migration Patterns and Case Studies](ch15-migration-patterns-and-case-studies.md)
  shows a class with `extends` rewritten as a trait.

***

## When the Compiler Says No

The compiler will refuse your code several times a day, for as long as you write Rust; each refusal
is a bug that will not reach a user. What matters is how fast you get from the message to the fix.

### Read the Error Code

```js
// JavaScript — reading a value out of an object and then adding to it is unremarkable
const scores = { ada: 10, grace: 20 };
const ada = scores.ada;
scores.linus = 30;
console.log(ada);            // 10
```

```rust
// Rust — switch the three ❌ lines on and the program no longer compiles
use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::from([("ada", 10), ("grace", 20)]);
    // let ada = scores.get("ada").unwrap();          // ❌ a &i32: a borrow of `scores`
    // scores.insert("linus", 30);                   // ❌ error[E0502]: cannot borrow `scores` as mutable
    // println!("{ada}");                            // ❌ …because it is also borrowed as immutable
    let ada = scores.get("ada").copied().unwrap();   // ✅ an i32: the borrow ends on this line
    scores.insert("linus", 30);
    println!("{ada} {}", scores.len());              // 10 3
}
```

With the three ❌ lines switched on, this is the whole message:

```text
error[E0502]: cannot borrow `scores` as mutable because it is also borrowed as immutable
 --> src/main.rs:7:5
  |
6 |     let ada = scores.get("ada").unwrap();
  |               ------ immutable borrow occurs here
7 |     scores.insert("linus", 30);
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
8 |     println!("{ada}");
  |                --- immutable borrow later used here

For more information about this error, try `rustc --explain E0502`.
```

Read it in three steps. **The first line** is the headline and the code. The code is an index into a
manual: `rustc --explain E0502` (or `E0382`, the other error you will see daily) prints the rule, a
wrong example and the ways out; the same pages are at https://doc.rust-lang.org/error_codes/error-index.html.
`E0382` is a value used after it was moved, `E0502` two borrows that conflict, `E0599` a method or
variant that does not exist, `E0308` two types that do not match. **The lines with `---` and `^^^`**
are the places: the first borrow, the borrow that conflicts with it, and the later use that keeps the
first one alive. **A `help:` line**, when there is one, is the compiler's suggestion, often the fix.

### Name the Steps, Then Shrink the Borrow

A long expression is hard to argue with: the compiler can only point at a column inside it. Split it
into `let` lines and every step gets a name, a line of its own, and — if you write it — a type.

```rust
// Rust — parse() can produce many number types, so something has to say which one
use std::collections::HashMap;

fn main() {
    let config = HashMap::from([("port", "8080")]);
    // let port = config.get("port").unwrap().parse().unwrap();   // ❌ error: type annotations needed
    let text = config.get("port").copied().unwrap();   // &str
    let port: u16 = text.parse().unwrap();             // ✅ one step per line, each with a type
    println!("{}", port + 1);                          // 8081
}
```

The compiler marks `.parse()` inside the chain and asks for a type. After the split the question lands
on a short line, and the answer is the annotation `: u16` — or the turbofish `text.parse::<u16>()` from
Chapter 11. The same split helps with borrow errors: a `let` whose type is `Option<&User>` shows which
variable keeps a borrow alive, and a step can only be moved to where it belongs once it has a line of its own.

`E0502` then means a borrow lives longer than it needs to, and four moves fix nearly every case.
**End it earlier**: copy the small value out with `copied()`, `clone()` or `to_string()`, as `ada`
does above. **Keep an index** instead of a reference into a collection. **Return owned data** — a
`String`, not a `&str` — so that the borrow ends at `return`. **Make a list first**: collect what you
need to change, then change the collection, as `Object.keys` does in JavaScript. When none of them
fits, a block `{ … }` ends every borrow declared inside it at the closing brace.

> 📌 **See also**: [Ch. 7 — Ownership and Borrowing](ch07-ownership-and-borrowing.md) explains the moves
> and borrows behind `E0382` and `E0502`; [Ch. 9 — Error Handling](ch09-error-handling.md) covers
> `Result`, `?` and panics in full; [Ch. 12 — Closures and Iterators](ch12-closures-and-iterators.md)
> has the table of array methods and their Rust counterparts.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Rewrite a translation</strong> (click to expand)</summary>

**Challenge**: rewrite a line-by-line translation of a JavaScript program. It compiles:
`#[derive(Clone)] struct User { name: String, is_banned: bool }`; `fn label(user: User) -> String`,
which starts with `let user = user.clone();`, returns `format!("{} is banned", user.name)` early when
`is_banned` is set, otherwise `format!("{} is active", user.name)`; `main` prints `label(user.clone())`.

1. Replace the boolean with `enum Status { Active, Banned }` and give `User` a `status: Status`.
2. Make `label` take `&User`, decide with one `match`, and drop both `clone()` calls and the `return`.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — the state is an enum, the function borrows, and nothing is copied
enum Status { Active, Banned }

struct User {
    name: String,
    status: Status,
}

fn label(user: &User) -> String {
    match user.status {
        Status::Active => format!("{} is active", user.name),
        Status::Banned => format!("{} is banned", user.name),
    }
}

fn main() {
    let user = User { name: String::from("Ada"), status: Status::Active };
    println!("{}", label(&user));    // Ada is active
}
```

**Key takeaway**: the type carries the state and the function borrows instead of copying — a boolean
instead of an enum, `clone()`, a by-value parameter and an early `return`, four habits gone at once.

</details>
</details>

***
