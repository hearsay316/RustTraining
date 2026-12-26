## From and Into Traits

> **What you'll learn:** how Rust replaces JavaScript's automatic conversions with explicit ones: the
> traits `From`, `Into` and `TryFrom`, a parameter that takes several types with `impl Into<T>`, number
> casts with `as`, and `Display` and `FromStr` behind `to_string()` and `parse()`.
>
> **Difficulty:** 🟡 Intermediate

JavaScript converts values for you all the time: `"5" * "2"` is `10`, `"" == 0` is `true`, and a template
literal turns a number into text. The rules are long, and a conversion that cannot work gives `NaN`
instead of an error. Rust converts nothing unless you say so. This chapter shows how: `From` and `Into`
for conversions that always work, `TryFrom` for those that can fail, `as` for numbers, `Display` and `FromStr` for text.

### JavaScript's Conversion Rules

```js
// JavaScript — the language converts values by itself, by rules you have to know
console.log(Number("42"));          // 42 — text becomes a number
console.log(Number(""));            // 0 — an empty string counts as zero
console.log(Number("42px"));        // NaN — a failed conversion is still a number
console.log(parseInt("42px"));      // 42 — parseInt reads the digits and stops at "px"
console.log(+"42");                 // 42 — the unary plus does what Number() does
console.log("42" == 42);            // true — == converts the string before it compares
console.log(`Total: ${9.99}`);      // Total: 9.99 — a number becomes text
```

```rust
// Rust — every conversion is written out, and one that can fail says so in its type
fn main() {
    let price: f64 = "9.99".parse().expect("not a number");   // text → number: parse() returns a Result
    let whole = price as i32;                                 // f64 → i32: a cast with `as`
    let text = format!("Total: {whole}");                     // number → text: through Display
    println!("{price} {whole} {text}");                       // 9.99 9 Total: 9
    // let sum = "42" + 1;                                    // ❌ error[E0369]: cannot add `{integer}` to `&str`
    // let same = "42" == 42;                                 // ❌ error[E0277]: can't compare `&str` with `{integer}`
}
```

`Number(value)` applies the whole rulebook: text is trimmed and must be a number as a whole, so `""`
gives `0` and `"42px"` gives `NaN`; `null` gives `0`, `undefined` gives `NaN`, `true` gives `1`, an
empty array gives `0`, and `[7]` gives `7`. `parseInt` is more forgiving: it skips leading spaces,
reads as many digits as it finds and ignores the rest (`NaN` when there are none). The unary `+` does
what `Number()` does, and the loose `==` may convert one side before it compares (`===` never
converts). `String(x)` turns anything into text (`String([1, 2])` is `"1,2"`), and `NaN` is an ordinary
value that flows into every later calculation (`NaN + 1` is `NaN`): nothing stops the program. The last
two lines of the Rust block do not compile: text and numbers are never added, and `==` never converts.
Where JavaScript produces `NaN`, Rust gives you a `Result` — `parse()` returns `Ok(9.99)` or an `Err`,
and there is no way to the number without dealing with the `Err`
([Ch. 9 — Error Handling](ch09-error-handling.md)).

***

## From and Into

The two traits at the centre of this chapter say the same thing in two directions: a value of type `A`
can be turned into a value of type `B`, and this never fails. `From<A>` has one method,
`fn from(value: A) -> Self`; `Into<B>` has the mirror method, `fn into(self) -> B`. You have been calling
the first one since [Ch. 3 — Built-in Types and Variables](ch03-built-in-types-and-variables.md):
`String::from("hello")` is `from` in the standard library's `impl From<&str> for String`.

### A Parameter That Accepts Several Types

In JavaScript a function does not say what it takes, so it is normal to accept a string *or* a number and
convert inside.

```js
// JavaScript — one function, two kinds of input: it converts whatever it gets
function shout(value) {
  return `${String(value).toUpperCase()}!`;
}
console.log(shout("rust"));         // RUST!
console.log(shout(42));             // 42!
```

```rust
// Rust — impl Into<String> accepts every type that can become a String, and nothing else
fn shout(text: impl Into<String>) -> String {
    let text: String = text.into();         // the conversion happens here, once
    format!("{}!", text.to_uppercase())
}

fn main() {
    println!("{}", shout("rust"));                  // RUST!
    println!("{}", shout(String::from("rust")));    // RUST! — a String is moved in, nothing is copied
    // println!("{}", shout(42));          // ❌ error[E0277]: the trait bound `String: From<{integer}>` is not satisfied
}
```

- `impl Into<String>` means "any type that can be converted into a `String`". It is a generic parameter
  with a constraint, as in Chapter 10; the long form is `fn shout<T: Into<String>>(text: T)`. Take it
  for parameters — their type is what tells `into()` what to produce — and convert on the first line,
  as here; from then on the function works with one type.
- What it accepts is decided by the `From` implementations that exist — among them `&str` and `String`,
  but not `i32`, because there is no `From<i32> for String`: turning a number into text is printing,
  not converting. For "anything that can become text", take `impl std::fmt::Display` instead and call
  `to_string()` on it; that parameter accepts `42` as well.
- You almost never write `impl Into<…>` yourself. A blanket implementation in the standard library
  ([Ch. 10.1 — Generic Constraints](ch10-1-generic-constraints.md)) gives every `From` an `Into`:
  `impl<T, U> Into<U> for T` holds whenever `U: From<T>`. For a type of your own you write the `From`,
  as the `UserId` below does; `fn find_user(id: impl Into<UserId>)` then takes a `u32` or a `UserId`.

***

## TryFrom: Conversions That Can Fail

`From` promises that the conversion always works, so there are conversions it cannot describe: `70000`
does not fit in a `u16`. `TryFrom` is the version with a failure case.

```js
// JavaScript — a number is not confined to a range like a u16's, and a failed conversion is NaN
console.log(Number("70000") + 1);    // 70001 — nothing fails, nothing wraps
console.log(Number("http") + 1);     // NaN — and nothing stops the calculation
```

```rust
// Rust — TryFrom returns a Result, so a value that does not fit cannot slip through
#[derive(Debug)]
struct Hour(u8);                       // an hour of the day: 0 to 23
impl TryFrom<i32> for Hour {
    type Error = String;               // this implementation reports a failure as text

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        if value >= 0 && value < 24 {
            Ok(Hour(value as u8))      // safe here: the check above shows that value fits in a u8
        } else {
            Err(format!("{value} is not an hour of the day"))
        }
    }
}

fn main() {
    println!("{}", u16::try_from(70000_i32).unwrap_err());   // number too large to fit in target type
    println!("{:?}", Hour::try_from(9));                     // Ok(Hour(9))
    println!("{}", Hour::try_from(24).unwrap_err());         // 24 is not an hour of the day
    // let port = u16::from(70000_i32);      // ❌ error[E0277]: the trait bound `u16: From<i32>` is not satisfied
}
```

In JavaScript the failed conversion is `NaN`, a value that moves on into every later calculation. Rust
takes another road for every conversion that can fail: a `Result` you have to deal with before there is
a value ([Ch. 9 — Error Handling](ch09-error-handling.md)). `TryFrom<A>` has one method,
`fn try_from(value: A) -> Result<Self, Self::Error>`, and it declares the error type with `type Error`,
so each implementation chooses its own: the standard library uses `TryFromIntError` for numbers, `Hour`
uses a `String`. `TryInto` is `TryFrom` in method form: `70000_i32.try_into()` gives a `Result<u16, _>`
once the target type is known, and every `TryFrom` brings its `TryInto` with it.

### Conversion Chains with `?`

Real code converts several times in a row: text from the command line becomes a number, which is then
checked and narrowed. Each step returns a `Result`, so the steps join with `?` — and `?` itself uses
`From`: an error of another type is converted into the error type of the function.

```rust
// Rust — a chain of fallible conversions joined with ?; From converts each error on the way out
use std::error::Error;

fn config_from(args: &[&str]) -> Result<(String, u16), Box<dyn Error>> {
    let port: i32 = args[1].parse()?;      // text → i32: an Err leaves the function here
    let port = u16::try_from(port)?;       // i32 → u16: an Err leaves here
    Ok((args[0].into(), port))             // &str → String, through From
}

fn main() {
    for args in [
        ["localhost", "8080"],     // localhost on port 8080
        ["localhost", "http"],     // error: invalid digit found in string
        ["localhost", "70000"],    // error: number too large to fit in target type
    ] {
        match config_from(&args) {
            Ok((host, port)) => println!("{host} on port {port}"),
            Err(error) => println!("error: {error}"),
        }
    }
}
```

Four conversions are in `config_from`: `&str` to `i32` through `parse()`, `i32` to `u16` through
`TryFrom`, `&str` to `String` through `From`, and — only when something fails — the error to
`Box<dyn Error>`, through `From` as well. That last one is why the two `?` need no `map_err`: `?` turns
the error it got into the error type of the function through `From`, and `Box<dyn Error>` (Chapter 9)
can be built from every error type. The `#[from]` attribute of `thiserror` (Chapter 9) uses the same
mechanism: it writes an `impl From<ParseIntError> for ConfigError`, and `?` calls it. `"http"` fails at
`parse`, `"70000"` at `try_from`, and each failure stops the function at once.

***

## Numeric Casts with `as`

`From` exists only where nothing is lost, which is why there is no `From<i32> for u16`. To go from a wider
type to a narrower one, or from a float to an integer, Rust has the cast operator `as`. A cast never
fails, so the value is made to fit instead.

```js
// JavaScript — one number type: nothing to convert to, except by cutting or wrapping on purpose
console.log(Number("300.7"));        // 300.7 — Number() keeps the decimals
console.log(Math.trunc(300.7));      // 300 — the decimals are cut off
console.log(Math.trunc(-300.7));     // -300 — towards zero; Math.floor would give -301
console.log(-1 >>> 0);               // 4294967295 — as 32 bits without a sign, -1 is all ones
console.log(300 & 255);              // 44 — only the lowest 8 bits are kept
```

```rust
// Rust — as between number types: it cuts, it wraps, and it never fails
fn main() {
    println!("{}", 300.7_f64 as i32);          // 300 — the decimals are cut off, towards zero
    println!("{}", -300.7_f64 as i32);         // -300 — like Math.trunc, not like Math.floor
    println!("{}", -1_i32 as u8);              // 255 — only the lowest 8 bits are kept
    println!("{}", 300_i32 as u8);             // 44 — the same as JavaScript's `300 & 255`
    println!("{}", 70000_i32 as u16);          // 4464 — 70000 - 65536: it wraps, silently
    println!("{}", f64::NAN as i32);           // 0 — a float that is not a number becomes 0
}
```

Three rules cover the block. A float becomes an integer by cutting the decimals off towards zero, as
`Math.trunc` does. An integer that does not fit keeps only the bits the target type has, so it wraps
around — the same thing JavaScript's bitwise operators do; `300 & 255` is `44` in both languages. A
float that is `NaN` becomes `0`, and a float beyond the range of the target type stops at the nearest
limit. None of this is checked: `16777217_u32 as f32` is `16777216`, because an `f32` cannot hold
every `u32` exactly. When the value has to be right, use:

- Small to wide: `i64::from(42_i32)` and `f64::from(42_i32)` cannot lose anything, and `.into()` does the
  same.
- Wide to narrow, with a check: `70000_i32.try_into()` is an `Err`; `70000_i32 as u16` would be `4464`.
- Another kind of rounding: round first, then cast — `300.7_f64.round() as i32` is `301` and
  `(-300.7_f64).floor() as i32` is `-301`.
- TypeScript's `as` is not a conversion: `value as number` is a promise to the compiler, and the value
  is unchanged at run time. Rust's `as` really changes the value.

***

## A Domain Type: From, Display and FromStr

A new type ([Ch. 10.1 — Generic Constraints](ch10-1-generic-constraints.md)) wraps a plain value to give it
a meaning: a `UserId` is a number, but a function that takes a `UserId` can no longer be handed an order
number by mistake. `From` is the door through which plain values go in; `Display` and `FromStr` are the
standard traits for text in both directions — `to_string()` and `parse()` work through them.

```rust
// Rust — a domain type with From and Display; parse() and to_string() work through the two traits
use std::fmt::{self, Display};

struct UserId(u32);

impl From<u32> for UserId {            // every u32 is a valid id, so this conversion cannot fail
    fn from(id: u32) -> Self {
        UserId(id)                     // Self is UserId: this is where the number is wrapped
    }
}

impl Display for UserId {              // → to_string() and {} work for UserId
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "user-{}", self.0)   // the one place that decides what a UserId looks like as text
    }
}

fn main() {
    let id: UserId = 7.into();                        // into() exists because From exists; the type must be written
    println!("{id} {}", id.to_string());              // user-7 user-7 — {} and to_string() both run fmt above
    let n = "42".parse::<i32>().unwrap();             // parse() calls FromStr on i32; ::<i32> names the type
    println!("{id} {} {}", n, 9.99_f64.to_string());     // user-7 42 9.99 — number types have FromStr and Display
}
```

- `impl From<u32> for UserId` reads "here is how to make a `UserId` from a `u32`", and `Self` inside
  is `UserId`. Every `u32` is a valid id, so `From` is the right trait. A type with a rule — an id
  above `0`, a port from 1 to 65535 — needs `TryFrom` instead, so that a bad value is an `Err`.
  `7.into()` works because `From` exists; the annotation is needed because `into()` does not say what
  it produces. A function taking `impl Into<UserId>` has only `UserId` inside; the number is `id.0`.
- `to_string()` belongs to the trait `ToString`, which the standard library implements for every
  type that implements `Display` — another blanket implementation. So: **implement `Display`, and
  `to_string()` works**; `format!` and the `{}` in `println!` call the same `fmt` method. `Display`
  says how a value looks for people, `Debug` (`{:?}`, Chapter 3) how it looks for programmers.
  Numbers, `bool`, `char` and `String` have `Display`; a `Vec`, a `HashMap` or your own struct does
  not until you write it, and `{}` then refuses to print it. The `<'_>` in `Formatter<'_>` is a
  lifetime ([Ch. 7.2 — Lifetimes Deep Dive](ch07-2-lifetimes-deep-dive.md)): copy the signature as it is.
- `FromStr` is the trait for types that can be built from text. `"42".parse::<i32>()` calls its
  method on `i32` and gives `Ok(42)`; `"42px"` gives `Err(ParseIntError)`. `parse()` is written
  after the string, but the logic belongs to the *target* type, so it must be told the type: by the
  annotation on the variable or by `::<i32>`. All number types implement `FromStr`, and so do `bool`
  (only `"true"` and `"false"`; `"1"` is an error), `char` and `String`; a type of your own implements
  it in the same shape as `TryFrom` above. `parse` is strict: `Number(" 42 ")` and `parseInt("42px")`
  succeed where `" 42".parse::<i32>()` and `"42px".parse::<i32>()` are errors.

***

## Quick Reference

| JavaScript | Rust |
|---|---|
| `Number("42")`, `+"42"` → `42` or `NaN` | `"42".parse::<i32>()` → `Ok(42)` or `Err(ParseIntError)` |
| `String(x)`, `` `${x}` `` — any value | `x.to_string()` — types that implement `Display` |
| a function takes a string or a number | `fn f(x: impl Into<String>)` for `&str` and `String`; `fn f(x: impl Display)` for anything printable |
| validation is code you write, which throws | `impl TryFrom<T> for MyType` → `Ok` or `Err` |
| `300 & 255` → `44`, `-1 >>> 0` → `4294967295` | `300_i32 as u8` → `44`, `-1_i32 as u32` → `4294967295` |
| `70000` is an ordinary number | `u16::try_from(70000_i32)` is an `Err`; `70000_i32 as u16` is `4464` |
| `1n + 1` throws: convert with `Number(…)` or `BigInt(…)` | `1_i64 + 1_i32` does not compile: convert with `i64::from(n)`, `n.try_into()?` or `n as i64` |

> 📌 **See also**: [Ch. 9 — Error Handling](ch09-error-handling.md) explains `?`, `map_err` and `Box<dyn Error>`;
> [Ch. 10.1 — Generic Constraints](ch10-1-generic-constraints.md) goes deeper into blanket implementations;
> [Ch. 14 — Unsafe Rust and WebAssembly](ch14-unsafe-rust-and-webassembly.md) covers `unsafe`, needed to read through the raw pointers `as` can make.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Two temperature types</strong> (click to expand)</summary>

**Challenge**: model temperatures with two new types that convert into each other.

1. Define `struct Celsius(f64)` and `struct Fahrenheit(f64)`.
2. Implement `From<Celsius> for Fahrenheit` (F = C × 9 / 5 + 32) and `From<Fahrenheit> for Celsius`
   (C = (F − 32) × 5 / 9).
3. From `main`, turn `Celsius(100.0)` into a `Fahrenheit` with `.into()` and `Fahrenheit(41.0)` into a
   `Celsius` with `from`, and print both numbers.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — a From in each direction: from and into both work, both ways
struct Celsius(f64);
struct Fahrenheit(f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

impl From<Fahrenheit> for Celsius {
    fn from(f: Fahrenheit) -> Self {
        Celsius((f.0 - 32.0) * 5.0 / 9.0)
    }
}

fn main() {
    let boiling: Fahrenheit = Celsius(100.0).into();   // into() needs the target type
    println!("{} {}", boiling.0, Celsius::from(Fahrenheit(41.0)).0);   // 212 5 — the other way round uses from
}
```

**Key takeaway**: a `From` in each direction gives `into()` in each direction. A conversion that
cannot fail is written with `From`.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: A port number that cannot be wrong</strong> (click to expand)</summary>

**Challenge**: make a `Port` type that can only be built from valid input, with `TryFrom`.

1. Define `struct Port(u16)`.
2. Implement `TryFrom<&str>` for `Port` with `type Error = String`: `trim()` the text, `parse()` it as a
   `u16`, turn the `ParseIntError` into a `String` with `map_err`, and reject a number below `1` — a
   port runs from 1 to 65535.
3. From `main`, print the outcome for `" 8080 "`, `"0"`, `"http"` and `"70000"`.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — TryFrom<&str> for Port: parsing and the range check live in one place
struct Port(u16);

impl TryFrom<&str> for Port {
    type Error = String;

    fn try_from(text: &str) -> Result<Self, Self::Error> {
        let number: u16 = text.trim().parse()   // " 8080 " → "8080", then text → u16
            .map_err(|error| format!("{text:?} is not a port number: {error}"))?;
        if number < 1 { return Err(format!("{number} is too small: a port is 1 to 65535")); }
        Ok(Port(number))
    }
}

fn main() {
    for text in [
        " 8080 ",   // " 8080 " -> listening on port 8080
        "0",        // "0" -> 0 is too small: a port is 1 to 65535
        "http",     // "http" -> "http" is not a port number: invalid digit found in string
        "70000",    // "70000" -> "70000" is not a port number: number too large to fit in target type
    ] {
        match Port::try_from(text) {
            Ok(port) => println!("{text:?} -> listening on port {}", port.0),
            Err(error) => println!("{text:?} -> {error}"),
        }
    }
}
```

**Key takeaway**: `TryFrom<&str>` puts the parsing and the range check in one place. Every later
`Port::try_from(text)?` gets both, and a `Port` built that way is always a valid port.

</details>
</details>

***
