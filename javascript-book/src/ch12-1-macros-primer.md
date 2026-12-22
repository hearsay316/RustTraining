## Macros Primer

> **What you'll learn:** what a macro is and how to recognise one by its `!` suffix, how to write a
> small macro with `macro_rules!` (fragments such as `$x:expr`, repetition with `$( … ),*`), what
> `#[derive(Debug, Clone, PartialEq)]`, `#[tokio::main]` and `#[cfg(test)]` do, and how to use `dbg!()`.
>
> **Difficulty:** 🟡 Intermediate

You have been calling macros since your first `println!` in Chapter 2. This chapter explains what a
macro is, why Rust has them, and how to write a small one yourself.

## Why Rust Has Macros

In the JavaScript world, several tools write code for you. In TypeScript, a **decorator** such as
Angular's `@Injectable()` is a function that runs while the class is being defined, so a library can
attach information to the class or change it. A code generator such as `prisma generate` writes a typed
database client from a schema file before anything is compiled, and a TypeScript **transformer**
rewrites the syntax tree while the code is compiled.

Rust moves all of this into the compiler — and it has to, because Rust has almost no **run-time
reflection**: at run time, no function can look inside a value of a type the compiler does not know.
JavaScript prints, copies and serialises objects without being told about them; Rust has to generate
that code for every struct ahead of time. The tool that generates code is a **macro**: code that runs
while the program is compiled and writes the code that runs later. Rust has two kinds:

- **Declarative macros**, written with `macro_rules!`, describe the code they accept with patterns.
  `println!`, `format!`, `vec!` and `dbg!` are declarative macros of the standard library.
- **Procedural macros** are Rust functions that the compiler runs while it builds your program: derive
  macros such as `#[derive(Debug)]`, attribute macros such as `#[tokio::main]`, and function-like
  macros such as `serde_json::json!`.

***

## Recognising a Macro: the `!` Suffix

A declarative macro is called like a function, but with `!` right after its name.

```js
// JavaScript — console.log takes any number of arguments; the two literals build a string and a list
console.log("Price:", 1.5, "for", "milk");   // Price: 1.5 for milk
const text = `${3} items`;
const list = [1, 2, 3];
```

```rust
// Rust — the ! marks a macro: println!, format! and vec! are not functions
fn main() {
    println!("Price: {} for {}", 1.5, "milk");   // Price: 1.5 for milk — any number of arguments
    let text = format!("{} items", 3);           // a String: "3 items"
    let list = vec![1, 2, 3];                   // code that builds a Vec with three elements
    println!("{text}: {:?}", list);              // 3 items: [1, 2, 3]
    // println("Price: {} for {}", 1.5, "milk");   // ❌ error[E0423]: cannot find function `println` in this scope
    // println!("{} {}", 3);   // ❌ error: 2 positional arguments in format string, but there is 1 argument
}
```

They are macros rather than functions because no Rust function can take any number of arguments, and
because `println!` checks its format string against its arguments at compile time: a `{}` without an
argument is an error, and so is an argument without a `{}` (`error: argument never used`).

***

## Writing a Macro with `macro_rules!`

You will rarely need to write a macro. When you do, it is usually to regain a convenience that
JavaScript has and Rust lacks:

```js
// JavaScript — a rest parameter: one function, as many arguments as you like
function total(...numbers) {
  return numbers.reduce((sum, n) => sum + n, 0);
}
console.log(total(4, 1, 9, 3));     // 17
```

```rust
// Rust — no function can do this; a macro writes one line per argument
macro_rules! total {
    ( $( $x:expr ),* ) => {{
        let mut sum = 0;
        $( sum += $x; )*
        sum
    }};
}

fn main() {
    println!("{}", total!(4, 1, 9, 3));     // 17
}
```

A definition is a list of **rules**, each written `(pattern) => { replacement }` and ending with `;`.
The pattern describes the code the macro accepts; the replacement is what the compiler puts in its
place. The rule above contains:

- `$x:expr`, a **fragment**: "any expression; call it `$x`". Other kinds are `$name:ident` (a name),
  `$t:ty` (a type) and `$l:literal` (a value written out, such as `3`).
- `$( … ),*`, a **repetition**: "zero or more of what is inside, separated by commas". `+` means one
  or more.
- In the replacement, `$( sum += $x; )*` repeats its content once per argument, with `$x` replaced by
  that argument — for `total!(4, 1, 9, 3)` the compiler writes `sum += 4;`, `sum += 1;` and so on.
- `{{ … }}` is a block, so the macro produces a value: its last line, `sum`, as in Chapter 4. The
  braces are doubled because the outer pair belongs to the rule.

The compiler tries the rules in order and uses the first whose pattern fits the call, like the arms
of a `match`. A call that fits no rule is a compile error: for `total!(4; 1)` it says
``no rules expected `;` ``. A trailing comma does not fit either; to accept one, add `$(,)?` after
the repetition (an optional comma). A macro can be used only in the file where it is defined, and only
after its definition. To use it in another file, write `#[macro_export]` above `macro_rules!` and
`use crate::total;` in that file ([Ch. 8 — Crates and Modules](ch08-crates-and-modules.md)). To see
the code a macro really produces, use `cargo expand`
([Ch. 16.2 — Rust Tooling for JavaScript Developers](ch16-2-rust-tooling-ecosystem.md)).

***

## Derive Macros: Rust's Decorators

The macros you use most are the **derive** macros. They are the closest Rust has to a decorator.

```ts
// TypeScript — a decorator is a function that is called when the class is defined
function sealed(constructor: Function) {
  Object.seal(constructor);
}

@sealed
class User {}

console.log(Object.isSealed(User));    // true — sealed() has already run
```

```rust
// Rust — a derive is an attribute above a struct; the compiler writes code for the struct
#[derive(Debug, Clone, PartialEq)]
struct User {
    id: u32,
    name: String,
}

fn main() {
    let user = User { id: 1, name: String::from("Ada") };
    println!("{:?}", user);         // Debug: User { id: 1, name: "Ada" }
    let copy = user.clone();        // Clone: an independent copy
    println!("{}", user == copy);   // true — PartialEq compares field by field
    // println!("{}", user);        // ❌ error[E0277]: `User` doesn't implement `std::fmt::Display`
}
```

Both are a short annotation above a type that acts on it. The difference is *when* it runs. `sealed`
is an ordinary function: JavaScript calls it at run time, while the class is being defined.
`#[derive(…)]` is a **procedural macro**: the compiler calls it while compiling, hands it the
definition of `User` — its name and its fields — and puts the code it returns after the struct. For
`Debug` that is an `impl Debug for User` block (Chapter 10) whose function prints `User` and every
field with `{:?}`; for `PartialEq`, the `==` that compares field by field.

JavaScript needs no annotation to print or copy an object, because its run time can look inside it.
Comparing is different: for two objects, `===` only asks whether they are the same object. In Rust each
struct brings its own code, and a derive spares you from writing it by hand. A derive works only when
every field of the struct implements the trait, and the derive macro must be in scope: the standard ones
always are; for serde's `Serialize` you write `#[derive(serde::Serialize)]` or `use
serde::Serialize;` first. Derives from other crates do the same job: clap's `#[derive(Parser)]`
(Chapter 2) writes the code that fills your struct from the command-line arguments, and
[Ch. 15.1 — Essential Crates for JavaScript Developers](ch15-1-essential-crates-for-javascript-developers.md)
covers serde's `Serialize` and `Deserialize`.

### Attribute Macros and Function-Like Macros

A derive leaves the struct as it is and adds code after it. An **attribute macro** rewrites the item
below it instead — JavaScript has no language feature that rewrites your code like this:

```rust
// Rust — an attribute macro: tokio rewrites main into code that starts its runtime (Ch. 13.1)
#[tokio::main]
async fn main() {
    println!("Hello from an async main");
}
```

`#[tokio::main]` turns `async fn main` into an ordinary `main` that starts the tokio runtime and
runs the async body inside it; [Ch. 13.1 — Async Programming: Promises vs Futures](ch13-1-promises-vs-futures.md)
covers `async`. A **function-like macro** such as `serde_json::json!(…)` is called like a `macro_rules!`
macro but written as a Rust function. Writing a procedural macro is advanced, and this book does not do
it; [Ch. 16.1 — Learning Path and Resources](ch16-1-learning-path-and-resources.md) says where to learn
it. Not every attribute is a macro: `#[cfg(test)]` in the next section is an instruction that the
compiler handles itself.

***

## Conditional Compilation: `#[cfg(test)]`

JavaScript has no conditional compilation: a test lives in its own file, and a test runner loads it.

```js
// JavaScript — tests live in their own file (double.test.js); a test runner such as Vitest runs them
import { test, expect } from "vitest";
import { double } from "./double.js";

test("doubles a number", () => expect(double(4)).toBe(8));
```

```rust
// Rust — the test sits in the same file, in a module that only cargo test compiles
fn double(x: i32) -> i32 {
    x * 2
}

fn main() {
    println!("{}", double(4));       // 8
}

#[cfg(test)]
mod tests {
    use super::double;               // super is the module around: the file itself

    #[test]
    fn doubles_a_number() {
        assert_eq!(double(4), 8);    // runs only under cargo test
    }
}
```

`#[cfg(test)]` is **conditional compilation**: the compiler includes the module only when it builds
tests, which happens when you run `cargo test`. With `cargo run` or `cargo build` the module does not
exist. No `if` is evaluated at run time — the code is simply not part of the program. That is why the
test can live next to the code it tests and call its private functions. `#[test]` marks one test, and
`assert_eq!(left, right)` is a macro that fails the test when the two values differ. The program
prints `8`; `cargo test` reports `test tests::doubles_a_number ... ok`. The same attribute takes other
conditions, such as `#[cfg(target_os = "windows")]`. [Ch. 14.1 — Testing](ch14-1-testing.md) covers
the rest.

***

## Debugging with `dbg!()`

`dbg!` is the macro you will use most while learning: `console.log` with the position of the call and the
text of the expression added.

```js
// JavaScript — the label is typed by hand; console.log prints neither the position nor the expression
const sum = 1.5 + 2.0 + 0.5;
console.log("sum * 4", sum * 4);     // sum * 4 16
```

```rust
// Rust — dbg! prints the position, the expression and its value to stderr, then returns the value
fn main() {
    let sum = 1.5 + 2.0 + 0.5;
    let total = dbg!(sum * 4.0);     // to stderr: [src/main.rs:4:17] sum * 4.0 = 16.0
    println!("total: {}", total);    // total: 16
}
```

- `[src/main.rs:4:17]` is the file, the line and the column of the call (Windows writes `src\main.rs`);
  `sum * 4.0` is the expression as you wrote it, and `16.0` its value in `Debug` format.
- `dbg!(…)` goes to **standard error**, the channel of `console.error`, and returns the value it
  printed, so `total` gets `16.0` and the program goes on. The expression is evaluated once.
- The type must implement `Debug`: put `#[derive(Debug)]` on your own structs. They print over several
  lines, one field per line.
- `dbg!(a, b)` prints each value on its own line; `dbg!()` prints only the position.

It is a macro and not a function because only a macro can read the file, the line and the text of its
argument while the program compiles. Take the `dbg!` calls out again when the bug is found.

***
