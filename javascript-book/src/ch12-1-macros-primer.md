## Macros Primer

> **What you'll learn:** what a macro is and how to recognise one by its `!` suffix, how to write a
> small macro with `macro_rules!` (fragments such as `$x:expr`, repetition with `$( … ),*`), what
> `#[derive(Debug, Clone, PartialEq)]`, `#[tokio::main]` and `#[cfg(test)]` do, and how to use `dbg!()`.
>
> **Difficulty:** 🟡 Intermediate

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Macro**: code that writes code. It works like a rubber stamp: before the program runs, it stamps out the
>   same piece of code for you at every place you used it. Anything with a `!` after its name, such as
>   `println!`, is a macro.
> - **Compile time**: the time before the program runs, while the compiler is still checking and translating the
>   code — like reading the recipe before you start cooking. Macros do their work during this time.
> - **Run time**: the time while the program is running — like actually cooking over the heat.
> - **`macro_rules!`**: the tool Rust gives you for writing the simplest kind of macro. You tell it "what counts
>   as valid code" and "what to replace valid code with".
> - **Fragment**: a blank left in the "what counts as valid" part. `$x:expr` means "any expression fits here;
>   call it `$x` for now". An expression is a piece of code that works out to a value, such as `3`.
> - **Repetition**: there can be more than one of these blanks. `$( … ),*` means "what is inside the parentheses
>   can appear zero or more times, separated by commas".
> - **Derive macro**: the attribute written above a struct that starts with `#[derive(…)]`. It makes the compiler
>   write a few ready-made abilities for the struct.
> - **Attribute macro**: another kind of macro, written `#[some_name]` and placed above a piece of code; it
>   rewrites the whole piece of code below it into something else. `#[tokio::main]` is an attribute macro.
> - **Conditional compilation**: whether a piece of code is compiled into the program is settled at compile
>   time. `#[cfg(test)]` means "compile what follows only when building the tests".
> - **`dbg!()`**: a macro for debugging. Debugging means finding what is wrong in a program. It prints the
>   position, the text and the value of an expression, and then returns the value unchanged.

You have been calling macros since your first `println!` in Chapter 2. This chapter explains what a
macro is, why Rust has them, and how to write a small one yourself.

> **💡 Analogy**
> A sentence is carved into a rubber stamp. When ten forms all need this sentence in the same place, you do not
> copy it out ten times by hand: you stamp each of the ten places once. Every stamped copy is exactly the same,
> and they are all stamped before the forms are finalized.
>
> In program terms: the stamp is a macro, such as `println!`; each place where you write `println!(…)` is
> where the stamp comes down; the stamping happens at compile time, before the program runs. The real code it
> produces is not run until run time.

## Why Rust Has Macros

> **📖 Glossary** (the tools on the JavaScript side)
> - **Decorator**: a marker in TypeScript, written above a piece of code and starting with `@`. It is really a
>   function that JavaScript calls by itself at the moment the class is defined, so a library can use it to
>   record information about the class or change it.
> - **Code generation**: having a tool write code for you. For example, the command `prisma generate` reads a
>   file that describes a database (a schema file) and writes a database client with type hints.
> - **Transformer**: a kind of plugin for the TypeScript compiler. While the compiler translates your code, it
>   can ask a transformer to rewrite the structure of the code first.
> - **Reflection**: the ability of a running program to look inside a value and see "which fields it has, and
>   of which types". JavaScript has it; Rust hardly has it at all.
> - **Serialize**: packing data into text or bytes so that it can be saved and sent, for example turning an
>   object into JSON text.
> - **Declarative macro**: a macro written with `macro_rules!`, described by "what counts as valid code".
> - **Procedural macro**: a real Rust function that the compiler calls while it builds your program. Derive
>   macros, attribute macros and function-like macros are all procedural macros.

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
  macros such as the `html!` macro of the web framework Yew.

***

## Recognising a Macro: the `!` Suffix

> **📖 Glossary** (two words of printing)
> - **Format string**: a string template with blanks in it. The `{}` in `"{} items"` is a blank; the value that
>   comes after the string fills it in when you print.
> - **Placeholder**: another name for that blank `{}`. Chapter 3 covered `{name}` and `{:?}`; they are
>   placeholders too.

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

What the Rust code above does: the three names with a `!` are all macros. In `println!`,
`"Price: {} for {}"` is a format string, and the two `{}` are filled in turn by `1.5` and `"milk"` that
follow. `format!` does not print: it hands the string it has built to `text` as a `String`.
`vec![1, 2, 3]` is replaced by a piece of code that builds a `Vec` (a list that can grow and shrink)
holding three elements. In the line `println!("{text}: {:?}", list)`, `{text}` fills in the value of
the variable `text`, and `{:?}` prints the whole `Vec` in the Debug format from Chapter 3, so it
prints `3 items: [1, 2, 3]`. The two ❌ lines can only stay in comments: without the `!`, the compiler
looks for a function called `println`, does not find it, and reports `E0423`; and a format string with
two `{}` that is given only one value does not compile either.

They are macros rather than functions because no Rust function can take any number of arguments, and
because `println!` checks its format string against its arguments at compile time: a `{}` without an
argument is an error, and so is an argument without a `{}` (`error: argument never used`).

***

## Writing a Macro with `macro_rules!`

> **📖 Glossary** (the words you need to write a macro)
> - **Rule**: one entry of a macro definition, written `(pattern) => { replacement }`. The `pattern` says "what
>   counts as valid code"; the `replacement` says "what to replace it with once it is valid".
> - **Expression**: a piece of code that works out to a value, such as `3`, `price` or `1 + 2`.
> - **Type**: the kind of a value, such as `i32` (an integer) or `String` (a string).
> - **Identifier**: a name you give something, such as the variable name `sum`.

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

What the Rust code above does: no function can do this in Rust, so a macro is used instead.
`macro_rules! total { … }` defines a macro called `total`. When `total!(4, 1, 9, 3)` is called, the
compiler follows its rule and replaces that one call with a piece of real code: first
`let mut sum = 0;`, then one line `sum += …;` for each argument, and at the end it returns `sum`. So
`17` is printed.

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
the repetition (an optional comma). By default a macro can be used only in the module where it is
defined (modules are the topic of [Ch. 8 — Crates and Modules](ch08-crates-and-modules.md); submodules
written after the definition count too), and only after its definition. To let other modules of the same
crate use it, write `#[macro_export]` above `macro_rules!` and `use crate::total;` in that module.
To see the code a macro really produces, use `cargo expand`
([Ch. 16.2 — Rust Tooling for JavaScript Developers](ch16-2-rust-tooling-ecosystem.md)).

### Several Rules: Calling It Without an Argument Works Too

> **📖 Glossary** (terms of this section)
> - **Default value**: the value a parameter takes by itself when a call leaves it out. A JavaScript function can
>   give a parameter a default value; a Rust function cannot.

> **💡 Analogy**
> A few notes are pinned up at the library's help desk, and the clerk reads them from top to bottom. The
> first says: "Came with nothing: give them a temporary card." The second says: "Came with a student ID: one
> look and let them through." When a student arrives, the first note that fits their situation is the one
> that is followed; the notes below it are not read.
>
> In program terms: the notes are the rules of a macro; "came with nothing" and "came with a student ID"
> are the two patterns `( )` and `($name:expr)`; the clerk reading from top to bottom is the compiler
> trying the rules in order.

`total!` has one rule only. The macros of the standard library often have several, with each kind of
call matching one of them. First look at how JavaScript handles "the argument can be left out":

```js
// JavaScript — a default value for the parameter: without name it is "guest"
function greet(name = "guest") {
  console.log(`Hello, ${name}!`);
}

greet();        // Hello, guest!
greet("Ada");   // Hello, Ada!
```

Rust functions have no default values. The usual way is the one Chapter 6 covered: make the
parameter an `Option`, and the caller passes `None` to say "not given". A macro can do it too, with
two rules:

```rust
// Rust — two rules: empty parentheses match the first rule; one expression matches the second
macro_rules! greet {
    () => { println!("Hello, guest!") };
    ($name:expr) => { println!("Hello, {}!", $name) };
}

fn main() {
    greet!();        // Hello, guest!
    greet!("Ada");   // Hello, Ada!
}
```

What the Rust code above does: when `greet!()` is called, the compiler tries the first rule; the
parentheses are empty, it fits, so it is used and the second rule is not looked at. When
`greet!("Ada")` is called, the first rule does not fit (it wants the parentheses to be empty), so the
second is tried, and it fits. Each rule is on its own line, with a `;` between them.

Because the first rule that fits is the one used, the order matters: the most permissive rule goes
last. Suppose the second rule were written `$( $name:expr ),*` (zero or more names) and placed before
the `( )` rule: then even `greet!()` would be taken by it first, and the rule after it, the one meant
for "no argument", would never get its turn. The standard library's `vec!` has several rules too:
`vec![1, 2, 3]` (listed one by one) and `vec![0; 4]` (`0` repeated 4 times) match different rules.

### Using a Macro to Stamp Out a Function

A function can only run a piece of code when you call it. A macro can do more: at compile time it can
write a piece of code, and even the definition of a function.

> **💡 Analogy**
> The layout of a letter of introduction is carved into a rubber stamp, with two blanks left in the middle:
> the name of the person it is addressed to, and what it has to say. Each stamping fills the two blanks
> with different content, and a new letter is the result. The stamping is all done before the papers are
> finalized; open the final version and you see one ordinary letter after another, with nothing to show
> that they were stamped.
>
> In program terms: the layout of the letter is the piece `fn $name() -> String { … }`; the two blanks are
> `$name` and `$word`; each call of `make_greeter!` makes the compiler write one function following the
> layout. In the compiled program these functions are no different from hand-written ones.

```js
// JavaScript — makeGreeter is a "function that makes functions": each call builds a new one
function makeGreeter(word) {
  return function () {
    return `${word}!`;
  };
}

const hello = makeGreeter("Hello");
const goodbye = makeGreeter("Goodbye");
console.log(hello());     // Hello!
console.log(goodbye());   // Goodbye!
```

```rust
// Rust — what the macro writes is the definition of a function itself: two calls, two functions
macro_rules! make_greeter {
    ($name:ident, $word:expr) => {
        fn $name() -> String {
            format!("{}!", $word)
        }
    };
}

make_greeter!(hello, "Hello");
make_greeter!(goodbye, "Goodbye");
// make_greeter!("hello", "Hello");   // ❌ error: no rules expected `"hello"` (a name cannot be in quotes)

fn main() {
    println!("{}", hello());     // Hello!
    println!("{}", goodbye());   // Goodbye!
}
```

What the Rust code above does: the rule has two fragments. `$name:ident` takes a name, and
`$word:expr` takes an expression. When the compiler sees `make_greeter!(hello, "Hello")`, it replaces
`$name` in the replacement with `hello` and `$word` with `"Hello"`, and writes a function
`fn hello() -> String { format!("{}!", "Hello") }` in that very place. The next line writes `goodbye`.
So `main` can call `hello()` directly, like any other function. The ❌ line can only stay in a
comment: `"hello"` is in quotes, so it is a string, not a name, and it does not fit `$name:ident`.

The difference between the two is a matter of timing. `makeGreeter("Hello")` builds its function at
run time; `make_greeter!(hello, "Hello")` has the definition of the function written into the code at
compile time, and at run time it is simply called. This is "a macro writes code" at its plainest:
want ten greeting functions, and you stamp ten times. In real projects, code that has the same shape
and differs only in a name is often handed to a macro to write like this, to save copying and
pasting. This time the outermost braces of the replacement are a single pair, because it is not a
block that has to work out to a value: it is a definition.

***

## Derive Macros: Rust's Decorators

> **📖 Glossary**
> - **Derive**: making the compiler implement a trait (a list of abilities) for a struct by itself. You write
>   `#[derive(…)]` above the struct.
> - **Attribute**: a marker written `#[…]` and attached to the code below it; it is a note for the compiler.
>   `#[derive(…)]` and `#[tokio::main]` are macros; `#[cfg(test)]` is not.
> - **Scope**: the places where a name can be found. "In scope" means "the name can be used here".

The macros you use most are the **derive** macros. They are the closest Rust has to a decorator.

> **💡 Analogy**
> Before a form is handed in, you stick a note above it: "Please set this form up with three features:
> printing, copying and comparing." The person who receives the form follows the note and attaches the
> three matching instruction sheets behind the form; the form itself is not changed by a single word.
>
> In program terms: the form is the struct, here `User`; the note is the
> `#[derive(Debug, Clone, PartialEq)]` above it; the person receiving the form is the compiler; the three
> attached sheets are the three pieces of code it generates, for printing, copying and comparing.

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

What the Rust code above does: `#[derive(Debug, Clone, PartialEq)]` makes the compiler write three
pieces of code for `User`. `Debug` is in charge of printing, so `{:?}` can print
`User { id: 1, name: "Ada" }`; `Clone` is in charge of `.clone()`, which makes an independent copy;
`PartialEq` is in charge of `==`, comparing field by field, so `user == copy` is `true`. The last ❌
line can only stay in a comment: `User` has no `Display` (the `{}` format from Chapter 3), so
printing it with `{}` is the compile error `E0277`.

Both are a short marker above a type that acts on it. The difference is *when* it runs. `sealed`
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
below it instead. Decorators can only go on classes and class members; an attribute macro can also sit
on a function or a module and replace the whole of it with other code — JavaScript has no language
feature that does this:

```rust
// Rust — an attribute macro: tokio rewrites main into code that starts its runtime (Ch. 13.1)
#[tokio::main]
async fn main() {
    println!("Hello from an async main");
}
```

When it runs, this code prints only one line, `Hello from an async main` (to run it yourself, add
`tokio` to your dependencies first; Chapter 13.1 shows how). The `println!` inside `async fn main` is
unchanged; what changes is the layer around it. `#[tokio::main]` turns `async fn main` into an
ordinary `main` that starts the tokio runtime — think of it as the help desk that pushes async tasks
forward, step by step — and runs the async body inside it. `async` means "asynchronous": start
something and do not stand there waiting for it; come back for the result when there is one.
[Ch. 13.1 — Async Programming: Promises vs Futures](ch13-1-promises-vs-futures.md)
covers `async`. A **function-like macro** such as `html! { … }` of the web framework Yew is called
like a `macro_rules!` macro, but it is written as a Rust function: you write the structure of the page
directly between the braces, the function turns it into a piece of Rust code, and at run time that
code builds the page. Writing a procedural macro is advanced, and this book does not do it;
[Ch. 16.1 — Learning Path and Resources](ch16-1-learning-path-and-resources.md) says where to learn
it. Not every attribute is a macro: `#[cfg(test)]` in the next section is an instruction that the
compiler handles itself.

***

## Conditional Compilation: `#[cfg(test)]`

> **📖 Glossary**
> - **Module**: a named box around a piece of code, written `mod name { … }`. Chapter 8 goes into it in detail.
> - **Test runner**: the tool that finds the tests, runs them and reports the results; in JavaScript, Jest and
>   Vitest are the ones in common use.
> - **Test**: a small piece of code that checks whether a function gives the right answer.

> **💡 Analogy**
> A workbook is printed in two editions: the student's and the teacher's. The teacher's edition has one extra
> page: the answers. The student's edition does not black the answers out; the page is simply not printed at
> all. Open the student's edition, and you will not find it however hard you look.
>
> In program terms: printing is compiling; the two editions are two builds — `cargo test` prints the
> "teacher's edition", `cargo run` and `cargo build` print the "student's edition"; the answer page is the
> module `mod tests { … }`; `#[cfg(test)]` is the attribute that says "print this page in the teacher's
> edition only".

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
    use super::double;               // super is the module around it: the file itself

    #[test]
    fn doubles_a_number() {
        assert_eq!(double(4), 8);    // runs only under cargo test
    }
}
```

What the Rust code above does: `double`, the function being tested, and its test live in the same
file. `#[cfg(test)]` is **conditional compilation**: the compiler includes the module only when it
builds tests, which happens when you run `cargo test`. With `cargo run` or `cargo build` the module
does not exist. No `if` is evaluated at run time — the code is simply not part of the program.
Because the test module is not compiled into the real program, the test can sit right next to the code
it tests without any worry. It can call private functions (such as `double`, which has no `pub`)
because `tests` is a module nested inside this file: as Chapter 8 covered, a nested module can see the
private items of the module that contains it. `#[test]` marks one test, and `assert_eq!(left, right)` is a
macro that fails the test when the two values differ. The program prints `8`; `cargo test` reports
`test tests::doubles_a_number ... ok` (which means "this test passed"). The same attribute takes other
conditions, such as `#[cfg(target_os = "windows")]` (compiled on Windows only).
[Ch. 14.1 — Testing](ch14-1-testing.md) covers the rest.

***

## Debugging with `dbg!()`

> **📖 Glossary**
> - **Standard output / standard error**: the two channels a program prints text to. The one `println!` prints
>   to is called standard output; the other is called standard error (stderr) and is reserved for diagnostic
>   messages. `console.error` in JavaScript goes there too.

> **💡 Analogy**
> You are working out a problem on scratch paper and want to check that a step in the middle came out right,
> so you pencil a note in the margin — "step 2: 16" — and carry on. The pencil note sits to one side and
> takes up no room on the sheet itself, and you keep on using the number you worked out.
>
> In program terms: the sheet is standard output, where `println!` prints; the pencil note in the margin
> is what `dbg!` writes to standard error; the number you keep on using is the value that `dbg!` returns
> unchanged after printing it.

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

What the Rust code above does: `dbg!(sum * 4.0)` prints all of this by itself:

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

### Common Mistakes

The only thing in this chapter that you write yourself is a `macro_rules!` macro, so the common
mistakes are all about it. Here are two that almost everyone meets once.

**Mistake 1: the repetition is missing from the replacement.** You want a macro that multiplies each
number it is given by 2 and prints the result. It is easy to write this:

```rust,ignore
// Rust — ❌ does not compile: the rule says $x may stand for many values, but the replacement uses it once
macro_rules! doubled {
    ( $( $x:expr ),* ) => {
        println!("{}", $x * 2);
    };
}

fn main() {
    doubled!(4, 1, 9, 3);
}
```

The full error message is:

```text
error: variable `x` is still repeating at this depth
 --> src/main.rs:4:24
  |
4 |         println!("{}", $x * 2);
  |                        ^^
```

Look only at the arrow: it points at the `$x` in the replacement. The message means "`$x` repeats in
the rule, so there may be 4 values here, and you give them only one place"; the compiler does not
know which one to pick. The fix is to wrap the line that uses `$x` in `$( … )*` so that it repeats
too:

```rust
// Rust — ✅ as many repetitions as the rule has: that many println! lines are written
macro_rules! doubled {
    ( $( $x:expr ),* ) => {
        $( println!("{}", $x * 2); )*
    };
}

fn main() {
    doubled!(4, 1, 9, 3);   // 8 2 18 6 (one number per line)
}
```

This macro does not produce a value; it stamps out four `println!` lines, so one pair of braces on
the outside is enough. Remember it like this: `$x` is written inside `$( … )*` in the rule of the
macro, so in the replacement it has to be written inside `$( … )*` too.

**Mistake 2: the macro is used before its definition.** A Rust function can be called before it is
defined: putting `fn main` at the very top of the file is perfectly fine. A macro cannot. Try moving
`total!` after `main`:

```rust,ignore
// Rust — ❌ does not compile: the call of total! is written before the definition of the macro
fn main() {
    println!("{}", total!(4, 1, 9, 3));
}

macro_rules! total {
    ( $( $x:expr ),* ) => {{
        let mut sum = 0;
        $( sum += $x; )*
        sum
    }};
}
```

```text
error: cannot find macro `total` in this scope
 --> src/main.rs:3:20
  |
3 |     println!("{}", total!(4, 1, 9, 3));
  |                    ^^^^^ consider moving the definition of `total` before this call
  |
note: a macro with the same name exists, but it appears later
 --> src/main.rs:6:14
  |
6 | macro_rules! total {
  |              ^^^^^
```

Again, look only at the arrows: the first one points at the call of `total!`, and the text to the
right of it already says how to fix it — move the definition of `total` before this call. The arrow
under the `note` tells you where the macro is now. The fixed code is the same, with the whole of
`macro_rules! total { … }` moved in front of `fn main`:

```rust
// Rust — ✅ define first, use after
macro_rules! total {
    ( $( $x:expr ),* ) => {{
        let mut sum = 0;
        $( sum += $x; )*
        sum
    }};
}

fn main() {
    println!("{}", total!(4, 1, 9, 3));   // 17
}
```

Remember it like this: a macro only exists from the line where it is defined onwards, like a
variable made with `let`. To use it in another module you have to bring it there first too
(`#[macro_export]` plus `use crate::total;`, as explained above), for the same reason.

### Going Deeper

> **💡 Analogy**
> The note you hand in says "Please set up these two features for the form: printing and comparing". The
> person who deals with it actually has a fixed template: they copy each field of the form once and write
> an instruction sheet that says "field one against field one, field two against field two, …". You have
> the same template. Without sticking on the note, you can write the sheet out by hand from the template,
> and the result is the same; the good thing about writing it by hand is that you can change any line you
> like.
>
> In program terms: the person and the template are the derive macro inside the compiler; the sheet you
> write yourself is an `impl … for …` block of your own; a change you want, such as "print it shorter",
> can only be made by hand.

Back to the `#[derive(Debug, Clone, PartialEq)]` from before: what does it actually stamp out? The
most direct way to find out is to write it by hand once. The code below uses no derive; it writes
`Debug` and `PartialEq` for `User` by hand:

> **📖 Glossary** (terms of this section)
> - **`fmt`**: the only method of the `Debug` trait. When you print a value with `{:?}`, this is what gets
>   called.
> - **`Formatter`**: the second parameter, `f`, that `fmt` receives; think of it as "the sheet to write on".
>   `f.debug_struct(…)` and `write!(f, …)` are both ways of writing on that sheet.
> - **`Self`**: inside an `impl` block, it is the type that block is written for, here `User` (Chapter 5
>   covered it).

```rust
// Rust — Debug and PartialEq written by hand, no derive: this is roughly what the derive macro writes for you
use std::fmt;

struct User {
    id: u32,
    name: String,
}

impl PartialEq for User {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.name == other.name
    }
}

impl fmt::Debug for User {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("User").field("id", &self.id).field("name", &self.name).finish()
    }
}

fn main() {
    let user = User { id: 1, name: String::from("Ada") };
    let copy = User { id: 1, name: String::from("Ada") };
    println!("{:?}", user);         // User { id: 1, name: "Ada" }
    println!("{}", user == copy);   // true
}
```

Compared with the derived version earlier, the output is exactly the same. Take `user == copy`:
`self` is the `user` on the left of `==`, and `other` is the `copy` on the right; `eq` compares the two
fields once each and joins the results with `&&`. `fmt` first opens with `f.debug_struct("User")`,
adds one field for each call of `.field(name, value)`, and closes with `.finish()`, which puts
together exactly `User { id: 1, name: "Ada" }`. You saw the same signature when `Display` was written
by hand in Chapter 11; the `'_` in `Formatter<'_>` is a lifetime annotation, and copying it as it is
will do. `Clone` is simpler: what it stamps out is a `clone()` method that copies each field once.

The derive macro only writes "the most common kind". If you want a different printed look, or
different rules for comparing, you have to write it yourself. The two ways can also be mixed:

```rust
// Rust — PartialEq is still derived; Debug is written by hand, so that {:?} prints something shorter
use std::fmt;

#[derive(PartialEq)]
struct User {
    id: u32,
    name: String,
}

impl fmt::Debug for User {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{} {}", self.id, self.name)   // write! is a macro too: it writes the finished text to f
    }
}

fn main() {
    let user = User { id: 1, name: String::from("Ada") };
    println!("{:?}", user);   // #1 Ada
}
```

Here `PartialEq` is still left to derive, and `Debug` is written by hand. `write!` is another macro:
it puts text together like `println!`, but instead of printing it, it writes the finished text to `f`,
so `{:?}` prints the short `#1 Ada`. Note that for one trait it is either-or: with `#[derive(Debug)]`
above and an `impl fmt::Debug for User` below, the compiler reports `E0119` (the same trait
implemented twice).

### Quick Reference: Some Common Macros Side by Side

The macros this chapter used, plus a few of the same family, in one table for comparison. `print!` and
`eprintln!` were mentioned in passing in Chapter 3.

| What you want to do | JavaScript | Rust macro | What it does |
|---|---|---|---|
| Print a line | `console.log(…)` | `println!(…)` | Writes to standard output, with a newline at the end |
| Print without a newline | `process.stdout.write(…)` (Node) | `print!(…)` | Writes to standard output, no newline at the end |
| Report an error message | `console.error(…)` | `eprintln!(…)` | Writes to standard error, with a newline at the end |
| Only build a string | A template string, such as `` `${a} items` `` | `format!("{} items", a)` | Gives a `String`, does not print |
| Look at a value while debugging | `console.log("label", a)` | `dbg!(a)` | Writes the position, the expression and the value to standard error, then returns the value unchanged |
| Make a list that can grow and shrink | `[1, 2, 3]` | `vec![1, 2, 3]` | Gives a `Vec` |
| Compare two values in a test | `expect(a).toBe(b)` | `assert_eq!(a, b)` | The test fails when the two values are not equal |
| Add an ability to a type of your own | A decorator `@…` | `#[derive(…)]` | Writes an `impl … for …` block after the type |

> 📌 **See also**: [Ch. 10 — Traits and Generics](ch10-traits-and-generics.md) explains how `impl … for …`
> is written, and that is the kind of block a derive macro stamps out;
> [Ch. 14.1 — Testing](ch14-1-testing.md) has more uses of `#[test]` and `assert_eq!`;
> [Ch. 16.2 — Rust Tooling for JavaScript Developers](ch16-2-rust-tooling-ecosystem.md) introduces
> `cargo expand`, which prints the code after a macro has expanded it.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: A Macro That Finds the Largest Number</strong> (click to expand)</summary>

**Challenge**: Write a macro `max!` that takes one or more integers and returns the largest of them.
For example, `max!(3, 9, 2)` gives `9`.

1. Use `$( … ),+` for the repetition in the rule (one or more). Then `max!()` with no number at all
   does not compile, and the error is `unexpected end of macro invocation`.
2. In the replacement, first put the numbers it was given into a `Vec` with `vec![…]`, then find the
   largest with a `for` loop.
3. The macro has to produce a value, so the outermost braces of the replacement are `{{ … }}`.

<details>
<summary>🔑 Solution</summary>

```rust
macro_rules! max {
    ( $( $x:expr ),+ ) => {{
        let numbers = vec![ $( $x ),* ];   // the rule already asks for at least one, so * is enough here
        let mut best = numbers[0];
        for n in numbers {
            if n > best {
                best = n;
            }
        }
        best
    }};
}

fn main() {
    println!("{}", max!(3, 9, 2));      // 9
    println!("{}", max!(7));            // 7 — with only one number, it is the largest
    println!("{}", max!(2, 8, 5, 8));   // 8
}
```

**Key takeaway**: whether the rule says `+` or `*` decides how many arguments have to be passed at
the very least; the repetition sign in the rule and in the replacement can differ, as long as the
replacement expands according to the actual count.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Two Fragments in One Repetition</strong> (click to expand)</summary>

**Challenge**: In JavaScript, writing `{ apple: 3, milk: 5 }` gives you an object that you look things
up in by key. Rust's `HashMap` (the key lookup table from Chapter 5) has to be written as
`HashMap::from([("apple", 3), ("milk", 5)])`, which is not that short. Write a macro `prices!` that
makes `prices!("apple" => 3, "milk" => 5)` give a `HashMap<&str, i32>`.

1. Put two fragments in one repetition: `$k:expr` (the key) and `$v:expr` (the value), separated by
   `=>`; each pair is separated by a comma.
2. Turn these `(key, value)` pairs into a `HashMap` with `HashMap::from([…])`.
3. `prices["milk"]` must give `5`, and the length of the table must be `2`.

<details>
<summary>🔑 Solution</summary>

```rust
use std::collections::HashMap;

macro_rules! prices {
    ( $( $k:expr => $v:expr ),* ) => {
        HashMap::from([ $( ($k, $v) ),* ])
    };
}

fn main() {
    let prices = prices!("apple" => 3, "milk" => 5);
    println!("{}", prices["milk"]);   // 5
    println!("{}", prices.len());     // 2
}
```

**Key takeaway**: one repetition `$( … ),*` can hold more than one fragment; they have to come in
groups, and the comma separates the groups; in the replacement each group can be wrapped into a
tuple. Also, the replacement here is one expression, which is a value by itself, so one pair of
braces is enough; `{{ … }}` is only needed when the replacement has to be a block of several
statements, as the `max!` of the previous exercise was.

</details>
</details>

***
