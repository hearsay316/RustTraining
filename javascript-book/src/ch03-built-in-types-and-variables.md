## Built-in Types and Variables

> **What you'll learn:** declare variables with `let`, `mut` and `const`, and shadow them; choose between
> `i32`, `u32`, `i64`, `f64` and `usize`, deal with overflow and division; use `String`, `&str` and `char`
> where JavaScript has one `string`; and print any value with `println!`, `{:?}` and `dbg!`.
>
> **Difficulty:** 🟢 Beginner

JavaScript is dynamically typed; Rust has a precise type for every value and works most of them out for you.
This chapter shows the Rust counterpart of the numbers, booleans and strings you use every day.

## Variables

### Immutable by Default

In JavaScript, `const` and `let` differ in whether a variable can be assigned again. In Rust there is only
`let`; a variable cannot change unless you add `mut`, short for *mutable*.

```js
// JavaScript — const blocks reassignment, let allows it
const taxRate = 0.08;
let total = 100;
total += 50;                    // fine: `total` was declared with let
// taxRate = 0.1;               // ❌ TypeError: Assignment to constant variable
const cart = ["apple"];         // const protects the variable, not the array
cart.push("milk");              // so changing the array is allowed
console.log(total, taxRate, cart);   // 150 0.08 [ 'apple', 'milk' ]
```

```rust
// Rust — a variable cannot change unless it is declared with mut
fn main() {
    let tax_rate = 0.08;
    let mut total = 100;
    total += 50;                // fine: `total` is mutable
    // tax_rate = 0.1;          // ❌ error[E0384]: cannot assign twice to immutable variable `tax_rate`
    let cart = vec!["apple"];   // a Vec is Rust's growable array (Chapter 5)
    // cart.push("milk");       // ❌ error[E0596]: cannot borrow `cart` as mutable, as it is not declared as mutable
    println!("{} {} {}", total, tax_rate, cart.len());   // 150 0.08 1
}
```

A JavaScript `const` array can still be changed, because `const` only stops you from pointing the variable at
another value; a Rust variable without `mut` cannot be changed, not even through a method (the few exceptions
are special types, Chapter 7.1). There is no `var` and no hoisting either: a variable exists only from its
`let` onwards, and using it one line too early is ``error[E0425]: cannot find value `name` in this scope``.
Variables are block-scoped, as in JavaScript.

### Shadowing

JavaScript refuses a second `let` with the same name in the same block, so you convert a value in place.
Rust allows the second `let`: from that line on, the name refers to the new variable. This is **shadowing**,
and the new variable may have a different type.

```rust
// Rust — a new let with the same name shadows the old variable
const TAX_RATE: f64 = 0.08;                    // a const is computed at compile time; its type is required

fn main() {
    let price = "9.99";                        // price is a &str (borrowed text)
    let price: f64 = price.parse().unwrap();   // a new `price`, now an f64
    let price = price * (1.0 + TAX_RATE);      // shadow it again: still an f64
    println!("{price:.2}");                    // 10.79
}
```

`"9.99".parse()` turns text into a number. The `: f64` is required: without it the compiler stops with
`error[E0284]: type annotations needed`, because `parse` can produce many number types. `.unwrap()` takes
the number out, or stops the program if the text was not a number (Chapter 9 shows the proper way). The
first line of the program declares a `const`, which is not "a variable that cannot change" (that is a plain
`let`): a `const` names a value that is already computed when the program is compiled, so it must have a
type, its name is written in `UPPER_SNAKE_CASE`, and it cannot be the result of a function that runs later.
An array length, for example, must be a `const` or a literal, never a `let`.

***

## Primitive Types

JavaScript has seven primitive types: `number`, `bigint`, `boolean`, `string`, `symbol`, `undefined` and
`null`. Rust has no `undefined`, `null` or `symbol`, it splits `number` into many integer and float types,
and it has a separate type for a single character.

| JavaScript | Rust | What it is, and when to use it |
|---|---|---|
| `number` (whole) | `i32` | The default integer. From -2147483648 to 2147483647. Use it for ordinary whole numbers. |
| `number` (whole) | `i64` | A wider integer, up to about 9.2 × 10^18. Use it for timestamps and very large ids. |
| `number` (whole) | `u32` | Unsigned (never negative), up to 4294967295. Use it for values that cannot be negative, such as a user id. |
| `number` (whole) | `usize` | Unsigned and as wide as a memory address. `len()` returns it, and indexes use it. |
| `number` (decimal) | `f64` | The same IEEE 754 double as JavaScript's `number`. Use it for decimals. |
| `number` (decimal) | `f32` | A smaller float with fewer digits of precision. Use it only when a file format or a library asks for it. |
| `bigint` | `i128`, `u128` | Integers of 128 bits: `u128` goes up to about 3.4 × 10^38. A `bigint` has no upper limit. |
| `boolean` | `bool` | `true` or `false`. Nothing else counts as a `bool`. |
| a one-letter `string` | `char` | One Unicode scalar value in single quotes: `'A'`, `'é'`, `'😀'`. |
| `string` | `String`, `&str` | Two types, covered in the next part of this chapter. |

The letter in the name says signed (`i`) or unsigned (`u`); the number says how many bits the value takes.
The rest of the family is `i8`, `i16`, `u8`, `u16`, `u64` and `isize`; use them only when a file format or a library
requires exactly that size. `bool` has exactly the two values `true` and `false`, but there is no truthiness:
`if count` does not compile, so you write `if count != 0` or `if !items.is_empty()` (Chapter 4 goes into this).

### Integer Overflow

A JavaScript integer cannot overflow: past `Number.MAX_SAFE_INTEGER` (9007199254740991) a `number` just
loses precision silently (`2 ** 53 + 1 === 2 ** 53` is `true`). A Rust integer has a fixed size, so it has a
largest value, and Rust makes that visible.

```rust
// Rust — uncomment the line marked ❌, then run the program
fn main() {
    let max = i32::MAX;                        // 2147483647, the largest i32
    println!("{:?}", max.checked_add(1));      // None — the result does not fit, so the overflow becomes a value
    let mut population = 1_000_000_000_u32;    // one billion
    for _ in 0..10 {                           // ten times; `_` ignores the counter (loops: Chapter 4)
        // population = population + population;   // ❌ a debug build panics at the third doubling
    }
    println!("{population}");                  // 1000000000 for now; the `mut` warning disappears when you uncomment
}
```

`None` is the empty value of `Option`, the type Rust uses instead of `null` and `undefined` (Chapter 6).
Every integer type also has `wrapping_add` (wrap around on purpose) and `saturating_add` (stop at the
maximum), so an overflow is always a value you can handle. A plain `+` behaves differently in the two kinds
of build. In a **debug build** (`cargo run`, `cargo build`) the program stops with a **panic**: Rust's word
for a crash that prints a message and quits. Here the message is `attempt to add with overflow`. In a
**release build** (`cargo run --release`) the value wraps around silently to the other end of the range,
and the program prints `1797783552`. The population grows inside a loop, so the compiler cannot tell in
advance; when it *can* see an overflow, it refuses to compile: `let next = i32::MAX + 1;` gives
`error: this arithmetic operation will overflow` when you build or run (`cargo check` alone does not
report it).

### Integer Division and Floats

JavaScript has one `number` for whole numbers and decimals, and `/` is always float division (`7 / 2` is
`3.5`). Rust has separate types, so `7 / 2` depends on the types of the two values, and the two kinds
never mix by themselves. `f64` is the same IEEE 754 double as JavaScript's `number`.

```rust
// Rust — integers and floats are different types
fn main() {
    println!("{}", 7 / 2);               // 3 — integer division cuts off the decimals
    println!("{}", 7.0 / 2.0);           // 3.5 — both values are floats
    // println!("{}", 1 + 1.5);          // ❌ error[E0277]: cannot add a float to an integer
    println!("{}", 0.1 + 0.2);           // 0.30000000000000004 — f64 is the same IEEE 754 double as number
    println!("{}", 0.1 + 0.2 == 0.3);    // false
    let root = (-1.0_f64).sqrt();        // the square root of a negative number is NaN ...
    println!("{} {}", root.is_nan(), root == root);   // true false — ... and NaN is not equal to itself
}
```

To mix the two kinds, convert first: `3 as f64 / 2.0` is `1.5`. `as` truncates towards zero, so `7.9 as i32`
is `7`. A float divided by zero is infinity, as in JavaScript (`10.0 / 0.0` is `inf`), but an integer divided
by zero is not: at run time it panics with `attempt to divide by zero`. Chapter 11 covers conversions.

### Type Inference

TypeScript infers a type from the value you assign, and so does Rust: `let count = 5` is a `number` there
and an `i32` here. In both languages a parameter has no initial value to infer from, so you write its type.

```ts
// TypeScript — inferred from the initial value
let count = 5;         // number
function double(n) {   // ❌ error TS7006 (strict): Parameter 'n' implicitly has an 'any' type
  return n * 2;
}
```

```rust
// Rust — inferred from the initial value
fn double(n: i32) -> i32 {        // the parameter and the return type are always written out
    n * 2
}

fn main() {
    let count = 5;                // i32 — the default for a whole-number literal
    let price = 9.99;             // f64 — the default for a decimal literal (2.5_f32 picks another type)
    println!("{} {}", double(count), price);   // 10 9.99
}
```

The same goes for every field of a struct (Chapter 5), where TypeScript has a property in an `interface`.
A variable keeps its type for its whole life: after `let mut count = 5;`, `count = "five";` is
`error[E0308]: mismatched types` (plain JavaScript allows it; TypeScript reports an error too). A Rust
function that returns a value must say so: `fn double(n: i32)` without `-> i32` does not compile.

***

## String Types: `String` vs `&str`

A JavaScript string is a sequence of 16-bit code units. Characters beyond the first 65536 Unicode code
points — most emoji among them — take two code units, a *surrogate pair*. So `length` and `[i]` count
code units, not characters. A Rust `String` is a growable buffer of UTF-8 bytes, in which a character
takes 1 to 4 bytes: `len()` counts bytes and `chars()` walks characters.

```js
// JavaScript — a string is a list of UTF-16 code units
const greeting = "héllo";
console.log(greeting.length);               // 5
console.log("😀".length);                   // 2 — one emoji, two code units
console.log(JSON.stringify("😀"[0]));       // "\ud83d" — half of the emoji
// greeting[0] = "H";                       // ❌ TypeError in strict mode: Cannot assign to read only property '0'
```

```rust
// Rust — a String is UTF-8: len() counts bytes, chars() walks characters
fn main() {
    let greeting = String::from("héllo");
    println!("{}", greeting.len());               // 6 — é takes two bytes in UTF-8
    println!("{}", greeting.chars().count());     // 5 — the number of characters
    println!("{:?}", greeting.chars().nth(1));    // Some('é') — nth returns an Option
    let emoji: char = '😀';                       // a char is one Unicode scalar value
    println!("{}", emoji.len_utf8());             // 4 — the bytes it takes inside a string
    // let first = greeting[0];                   // ❌ error[E0277]: the type `str` cannot be indexed by `{integer}`
}
```

There is no `[i]` for a Rust string, because finding the nth character means walking the bytes first:
`chars().nth(n)` does exactly that, and `for c in text.chars()` visits every character. A slice such as
`&greeting[0..3]` cuts bytes (here `"hé"`, because `é` takes two of them), so it must start and end between
characters, or it panics. A `char` is not a one-letter string and not a byte: it is one
**Unicode scalar value**, written with single quotes, and it takes 4 bytes on its own. JavaScript has no
separate character type: `"A"` is a string of length 1. In Rust `"A"` is a `&str` and `'A'` is a `char`, and
giving one where the other is expected is a compile error (``expected `char`, found `&str` ``).

### `String` Owns Its Text, `&str` Borrows It

Rust has two main string types. A `String` owns a buffer of UTF-8 bytes and can grow and change. A `&str`
is a **borrowed** view of text that belongs to someone else: a string literal, or a `String`. The `&`
means "lend me the value; I will not take it" — Chapter 7 explains references in depth.

```rust
// Rust — String owns its text, &str borrows it
fn main() {
    let owned: String = String::from("Hello");   // a String owns its buffer
    let view: &str = &owned;                     // lend the String as a &str
    let copy: String = "World".to_string();      // make an owned String from a &str
    println!("{view} {copy}");                   // Hello World
}
```

Which one to use: a function that only reads text takes `&str`, which accepts a literal and a `String`
passed as `&name`; a value that you build up or change, and a field of a struct (Chapter 5), uses
`String`. `let text = "…"` gives a `&str`; call `.to_string()` or `String::from(…)` when you need a `String`.

### Building Strings

A template literal such as `` `${item} costs $${price}!` `` becomes the `format!` macro in Rust. It takes
a format string with the same `{name}` placeholders as `println!`, and it returns a `String`.

```rust
// Rust — format! is the template literal
fn main() {
    let item = "milk";
    let price = 1.5;
    let message = format!("{item} costs ${price}!");      // a String; format! only borrows its arguments
    let mut basket = String::from("apple");               // start with an owned String ...
    basket.push_str(", bread");                           // ... and append a &str
    let shout = basket.to_uppercase() + "!";              // + appends a &str to a String
    println!("{message} | {basket} {shout}");             // milk costs $1.5! | apple, bread APPLE, BREAD!
    // let broken = "1" + 1;                              // ❌ error[E0369]: cannot add `{integer}` to `&str`
}
```

`+` moves the `String` on its left: after `let full = basket + "!";` the variable `basket` can no longer be
used (Chapter 7). `format!` only borrows its arguments, so prefer it.

***

## Printing Values

`console.log` accepts anything and joins its arguments with spaces: `console.log("Price:", 1.5)` prints
`Price: 1.5`. `println!` takes a **format string** whose `{}` placeholders are replaced by the arguments
in order, or by the variable named inside the braces.

```rust
// Rust — println! takes a format string
fn main() {
    let price = 1.5;
    let pair = ("milk", price);
    println!("Price: {price}, or {:.2}", price);      // Price: 1.5, or 1.50
    // println!("{}", pair);                          // ❌ error[E0277]: `(&str, {float})` doesn't implement `std::fmt::Display`
    println!("{:?}", pair);                           // ("milk", 1.5)
    println!("{}", dbg!(price * 4.0));                // dbg! prints the value to stderr and returns it: 6
}
```

`{}` formats a value for the reader (**Display**): plain text. `{:?}` formats it for the programmer (**Debug**):
strings get quotes, a float keeps its decimal point (`1.0`, not `1`), and your own structs need
`#[derive(Debug)]` above them (Chapter 5); `{:#?}` prints the same over several indented lines. Inside the
braces, `:` starts a specification: `{:.2}` rounds to two decimals, `{:>10}` right-aligns in ten characters,
`{:<10}` left-aligns, `{:^10}` centres, and `{{` prints a literal `{`. `dbg!(expression)` prints the file,
the line, the source text of the expression and its value — like `console.log("price", price)` with the line
number added — writes to standard error, and returns the value, so you can wrap it around a value inside a
larger expression; take it out again once the bug is found. `print!` is `println!` without the line break,
and `eprintln!` writes to standard error.

## Comments and Documentation

The everyday comment is `//` in both languages, and both have `/* … */` block comments (in Rust they may
nest). Where JavaScript documents a function with a JSDoc comment (`/** … @param {number} x … */`),
Rust uses `///` doc comments.

```rust
// Rust — a line comment, a block comment and a doc comment

/* A block comment, which may /* contain another */ one. */

/// Converts degrees Celsius to degrees Fahrenheit.
///
/// The text is Markdown; `cargo doc` turns it into HTML pages.
fn to_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}

fn main() {
    println!("{}", to_fahrenheit(100.0));   // 212
}
```

A `///` comment documents the item right below it, and `//!` documents the whole module. In a library
crate, the code examples inside doc comments are compiled and run as tests by `cargo test`. `cargo doc`
builds HTML pages like those of the standard library at https://doc.rust-lang.org/std/ (Chapter 8 covers it).

> 📌 **See also**: [Ch. 4 — Control Flow](ch04-control-flow.md) replaces truthiness with plain `bool` conditions, [Ch. 7 — Ownership and Borrowing](ch07-ownership-and-borrowing.md) explains owning and borrowing, and [Ch. 11 — From and Into Traits](ch11-from-and-into-traits.md) covers conversions.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Temperature converter</strong> (click to expand)</summary>

**Challenge**: Write `fn celsius_to_fahrenheit(celsius: f64) -> f64` and the reverse
`fahrenheit_to_celsius`, and print two lines with them.

1. The formulas: °F = °C × 9/5 + 32 and °C = (°F − 32) × 5/9. Write `9.0` and `5.0`, not `9` and `5`.
2. Put `37.0` in a `const` named `BODY_TEMPERATURE` and print `37.0 C = 98.6 F`; then print `98.6 F = 37.0 C`
   from the literal `98.6`. Both lines show exactly one decimal.

<details>
<summary>🔑 Solution</summary>

```rust
fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}

fn fahrenheit_to_celsius(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) * 5.0 / 9.0
}

fn main() {
    const BODY_TEMPERATURE: f64 = 37.0;
    println!("{:.1} C = {:.1} F", BODY_TEMPERATURE, celsius_to_fahrenheit(BODY_TEMPERATURE));
    println!("{:.1} F = {:.1} C", 98.6, fahrenheit_to_celsius(98.6));
}
```

**Key takeaway**: `f64` arithmetic needs float literals; `{:.1}` rounds the printed value without touching the number.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: A formatted receipt</strong> (click to expand)</summary>

**Challenge**: Build a receipt as one `String` and print it: a `RECEIPT` line, three item rows, a line of
17 `-`, then the total row with 8 % tax added. Every price has two decimals and is right-aligned.

1. Write `fn line(name: &str, price: f64) -> String` that returns one row: the name fills 10 characters
   on the left, the price 7 on the right with two decimals, then a line break (`\n`). Use `format!`.
2. Join the rows with `push_str`, and put the tax rate in a `const`.

<details>
<summary>🔑 Solution</summary>

```rust
fn line(name: &str, price: f64) -> String {
    format!("{name:<10}{price:>7.2}\n")   // name on the left, price on the right, then a line break
}

fn main() {
    const TAX_RATE: f64 = 0.08;
    let total = (1.5 + 2.25 + 3.1) * (1.0 + TAX_RATE);
    let mut receipt = String::from("RECEIPT\n");
    receipt.push_str(&line("milk", 1.5));        // push_str takes a &str; a &String is accepted too
    receipt.push_str(&line("bread", 2.25));
    receipt.push_str(&line("eggs", 3.1));
    receipt.push_str(&"-".repeat(17));
    receipt.push('\n');
    receipt.push_str(&line("total", total));
    println!("{receipt}");
}
```

**Key takeaway**: `format!` with `{:<10}` and `{:>7.2}` lines up columns like `padEnd` and `padStart` in JavaScript.

</details>
</details>

***
