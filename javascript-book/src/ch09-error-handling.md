## Error Handling

> **What you'll learn:** how `throw`, `try`/`catch` and rejected promises map onto `Result<T, E>` and
> `panic!`, how to handle a `Result` with `match`, `?` and methods such as `unwrap_or_else`, and how to
> write error types with `thiserror` (for libraries) and `anyhow` (for applications).
>
> **Difficulty:** 🟡 Intermediate

You handle errors every day in JavaScript: `try`/`catch` around code that may throw, `.catch()` on a
promise, `instanceof` to tell one error from another. Rust handles the same problems with a different
tool: **errors are values** — a function that can fail returns the failure, and the type says so.

### Exceptions in JavaScript

```js
// JavaScript — a function reports failure by throwing
function parsePort(text) {
  const port = Number(text);
  if (!Number.isInteger(port) || port < 0 || port > 65535) {
    throw new RangeError(`not a port: ${text}`);
  }
  return port;
}

try {
  console.log(parsePort("8080"));              // 8080
  parsePort("http");                           // throws: the rest of the block is skipped
} catch (error) {
  if (error instanceof RangeError) {
    console.log("handled:", error.message);    // handled: not a port: http
  } else {
    throw error;                               // not mine to handle: pass it on
  }
} finally {
  console.log("always runs");                  // always runs
}
```

```rust
// Rust — a function that can fail returns Result; match does the job of catch
fn parse_port(text: &str) -> Result<u16, String> {
    match text.parse::<u16>() {
        Ok(port) => Ok(port),
        Err(_) => Err(format!("not a port: {text}")),    // like throw, but returned
    }
}

fn main() {
    for text in ["8080", "http"] {
        match parse_port(text) {
            Ok(port) => println!("listening on {port}"),     // listening on 8080
            Err(message) => println!("problem: {message}"),  // problem: not a port: http
        }
    }
    // match parse_port("http") { Ok(port) => println!("listening on {port}") }
    // ❌ error[E0004]: non-exhaustive patterns: `Err(_)` not covered
}
```

`Result` is an enum (Chapter 6 covers enums) with two variants: `Ok(value)` for success and `Err(error)`
for failure, and `-> Result<u16, String>` reads as "a `u16`, or a `String` that says what went wrong".
The error type can be anything — a `String`, a struct, an enum. Three things follow:

- **The signature tells you.** `parse_port` can fail, and the signature says so. In JavaScript a function
  that throws looks like any other; TypeScript cannot list what a function can throw.
- **A forgotten case does not compile.** Leave out the `Err` arm and the program will not build. A
  JavaScript `catch` decides by hand which errors it handles and which it passes on.
- **There is no `finally`.** Values clean up after themselves when they go out of scope (the `Drop`
  trait, Chapter 7), so a file or a connection cannot be left open by mistake.

### Errors in Async Code

An `async` function — or any function that returns a promise — does not throw to its caller. It returns
a promise that is **rejected**, and that rejection follows different rules — a second kind of failure.

```js
// JavaScript — a rejected promise: .catch() catches it; try/catch needs await
function loadSetting(name) {
  return Promise.reject(new Error(`unknown setting: ${name}`));
}

loadSetting("theme").catch((error) => console.log("caught:", error.message));   // caught: unknown setting: theme

async function main() {
  try {
    const value = await loadSetting("theme");     // await turns the rejection into a throw at this line
    console.log("value:", value);
  } catch (error) {
    console.log("caught:", error.message);        // caught: unknown setting: theme
  }
}

main();

// loadSetting("theme");   // ❌ no .catch, no await: an unhandled rejection
```

Uncomment the last line and Node prints `Error: unknown setting: theme` and exits with code 1: an
*unhandled rejection* (a browser only logs it). It is an easy mistake: `loadSetting` looks like any
other function, and only `await` brings its rejection within reach of `try`/`catch`. Rust has no second
kind of failure — in synchronous code and in async code alike (Chapter 13.1 covers async Rust), a failed
call gives you an `Err`, an ordinary value, and nothing is thrown.

### panic! Is for Bugs

JavaScript uses exceptions for everything: for bad input a user typed and for programming errors alike.
Rust splits the two: **expected failures return a `Result`; bugs panic.**

```rust
// Rust — a bug panics: the program stops at that line
fn main() {
    let names = vec!["Ada", "Grace"];
    println!("{}", names[0]);                     // Ada
    // println!("{}", names[5]);                  // ❌ panics: index out of bounds: the len is 2 but the index is 5
    // panic!("this should never happen");        // ❌ stops the program with this message
    // let port: u16 = "http".parse().unwrap();   // ❌ panics: called `Result::unwrap()` on an `Err` value
}
```

A panic prints the message and where it happened (`… panicked at …`, then the file and the line) and
ends the program; ordinary code does not catch it, because a bug is not something a caller can repair.
Return a `Result` whenever the caller could handle the failure — a missing file, text that is not a
number, a server that is down — and leave panics for states that should be impossible.

`unwrap()` and `expect("message")` — on an `Option` too — give you the value inside an `Ok` (a `Some`)
and panic on an `Err` (a `None`), the second one with your message. They are acceptable where a panic
would be acceptable: in tests, where it simply fails the test (Chapter 14.1); in examples and prototypes;
when you know more than the compiler, for a literal you just typed or a value checked on the line above;
and when a failure really would be a bug. They are not acceptable for anything that comes from a user,
a file or the network. Prefer `expect`, because its message says why the call was meant to be safe.

***

## The ? Operator

In JavaScript passing an error on is automatic: a `parsePorts` that just calls `parsePort` twice writes
nothing about errors, yet every `throw` from `parsePort` leaves it by itself.

```rust
// Rust — every call that can fail carries a ?
fn parse_port(text: &str) -> Result<u16, String> {
    match text.parse::<u16>() {
        Ok(port) => Ok(port),
        Err(_) => Err(format!("not a port: {text}")),
    }
}

fn parse_ports(a: &str, b: &str) -> Result<(u16, u16), String> {
    // let a = match parse_port(a) {          // without ?, every call needs this
    //     Ok(port) => port,
    //     Err(message) => return Err(message),
    // };
    let a = parse_port(a)?;       // Ok: just the u16 — Err: return Err(message) at once
    let b = parse_port(b)?;
    Ok((a, b))
}

fn main() {
    println!("{:?}", parse_ports("80", "443"));       // Ok((80, 443))
    println!("{:?}", parse_ports("8080", "http"));    // Err("not a port: http")
}
```

`expression?` works in one of two ways. If `expression` is `Ok(value)`, the whole `expression?` evaluates
to `value` and the function goes on. If it is `Err(error)`, the function returns `Err(error)` on that
line and the rest does not run. The difference from a `throw` is that you can see it: apart from a panic,
`parse_ports` can fail at exactly two places, and both carry a `?`.

`?` only works in a function that returns `Result` (or `Option`), because it needs something to return.
In a `main` that returns nothing the compiler refuses it: ``error[E0277]: the `?` operator can only be
used in a function that returns `Result` or `Option` …``.

### When the Error Type Does Not Match: `map_err` and `Box<dyn Error>`

`?` passes the error on, so the function must return an error type that fits it: the same type, or one
the error turns into by itself. Where it does not, `map_err` converts the error on the way — like
catching an error and throwing a new one with more context — while `Box<dyn Error>` stands for "some
error, any error" and takes every type that implements `Error`.

```rust
// Rust — convert the error with map_err, or accept any error with Box<dyn Error>
use std::error::Error;

fn port_setting(text: &str) -> Result<u16, String> {
    let port = text
        .parse::<u16>()
        .map_err(|error| format!("the port setting is invalid: {error}"))?;   // ParseIntError → String
    Ok(port)
}

fn main() -> Result<(), Box<dyn Error>> {       // main returns a Result, so ? is allowed here
    println!("{:?}", port_setting("http"));      // Err("the port setting is invalid: invalid digit found in string")
    let port: u16 = "8080".parse()?;            // any error that implements Error becomes a Box<dyn Error>
    println!("{port}");                         // 8080
    Ok(())
}
```

`map_err` takes a closure — an arrow function; Chapter 12 covers them — and turns the
`Result<u16, ParseIntError>` from `parse` into the `Result<u16, String>` that `?` needs. `Error` is a
trait (an interface; Chapter 10 covers traits) that error types implement, `dyn Error` means "any type
that implements it", and `Box` is needed because the compiler does not know that type's size — read
`Box<dyn Error>` as one word. It can be built from every error type, so the last `?` needs no `map_err`.
A `main` that returns an `Err` prints `Error: …` and exits with code 1. The weakness: the caller cannot
easily tell which kind of error it got — fine for a script, not a library.

***

## Handling a Result in One Expression

`match` is not the only way to deal with a `Result`: its methods handle the error in a single expression,
much as `.then` and `.catch` do for promises. `Option<T>` (Chapter 6) is for a value that may simply be
missing, such as a key a `HashMap` lookup does not find; `Result<T, E>` is for an operation that failed
and can say why. When a function must explain every way it can fail, `ok_or` turns a `None` into an `Err`:

```rust
// Rust — methods that handle a Result in one expression
use std::collections::HashMap;

fn main() {
    let settings = HashMap::from([("port".to_string(), "8080".to_string())]);
    let host: Option<&String> = settings.get("host");              // None — a missing key is not a failure
    println!("{:?}", host.ok_or("there is no host setting"));      // Err("there is no host setting") — Option → Result
    println!("{:?}", "http".parse::<u16>().ok());                  // None — Result → Option; the error is dropped
    println!("{}", "http".parse::<u16>().unwrap_or(3000));         // 3000 — a default value
    println!("{}", "http".parse::<u16>().unwrap_or_else(|error| {
        println!("why: {error}");                                  // why: invalid digit found in string
        3000
    }));                                                           // 3000 — computed from the error
    println!("{}", "8080".parse::<u16>().unwrap_or(3000));         // 8080 — the Ok value, untouched
}
```

The other direction is `ok()`: `Ok(v)` becomes `Some(v)` and every `Err` becomes `None`. These methods
use up the value they are called on — it is moved, as Chapter 7 says — so each line builds a new one.

***

## Custom Error Types with thiserror

So far the error type was a `String`. That works, but a `String` cannot be told apart: a caller who
wants to handle one kind of failure and not another has to read the text. A JavaScript project solves
this with classes, Rust with an enum. To follow along, run `cargo add thiserror`.

```js
// JavaScript — a project's own error types are classes
class MissingError extends Error {}
try {
  throw new MissingError("the setting port is missing");
} catch (error) {
  console.log(error instanceof MissingError, error instanceof Error);   // true true
  console.log(error.message);                  // the setting port is missing
}
```

```rust
// Rust — a custom error type: an enum with one variant per way to fail
use std::num::ParseIntError;
use thiserror::Error;

#[derive(Debug, Error)]            // thiserror writes the Error implementation
enum ConfigError {
    #[error("the setting {0} is missing")]       // the message; {0} is the first field
    Missing(String),
    #[error("the port is not a number: {0}")]
    NotANumber(#[from] ParseIntError),           // #[from]: ? turns a ParseIntError into this variant
}

fn parse_port(text: Option<&str>) -> Result<u16, ConfigError> {
    let text = text.ok_or(ConfigError::Missing("port".to_string()))?;   // None → Err(Missing(…))
    Ok(text.parse()?)          // Err(ParseIntError) → Err(NotANumber(…)), automatic
}

fn main() {
    println!("{:?}", parse_port(Some("8080")));      // Ok(8080)
    println!("{:?}", parse_port(None));              // Err(Missing("port"))
    if let Err(error) = parse_port(Some("http")) {
        println!("{error}");           // the port is not a number: invalid digit found in string
    }
}
```

`#[derive(Debug, Error)]` makes thiserror write three things for you: the message of each variant, the
implementation of the `Error` trait, and for a variant with `#[from]` a conversion from that inner type.
`?` uses such a conversion whenever the error it gets is not the function's error type, so
`text.parse()?` turns a `ParseIntError` into `ConfigError::NotANumber` with no `map_err` — once per
error type instead of once per call — and keeps the original error as its **source**.

To handle one variant and pass the rest on — `if (e instanceof MissingError) { … } else { throw e; }`
in JavaScript — write a `match` whose last arm is `Err(error) => return Err(error)`.

***

## anyhow for Applications

An application — a binary — has no caller that matches on its errors, so the `anyhow` crate gives it one
error type that accepts everything. Add it with `cargo add anyhow`.

```rust
// Rust — anyhow: one error type for the whole program
use anyhow::{Context, Result};

fn parse_port(text: &str) -> Result<u16> {        // Result<T> here means Result<T, anyhow::Error>
    let port: u16 = text.parse().context("the port setting is not a number")?;
    Ok(port)
}

fn main() -> Result<()> {                         // ? is allowed in main now: main returns a Result
    let port = parse_port("8080")?;
    println!("{port}");                           // 8080
    let port = parse_port("http")?;
    println!("{port}");
    Ok(())
}
```

The program prints `8080`, then `Error: the port setting is not a number`, a `Caused by:` line and
`invalid digit found in string`, and exits with code 1. `anyhow::Error` holds almost any error type —
anything that implements `Error` — so `?` works on a library's `Result` with no conversion of your own:
the library's `ConfigError` becomes an `anyhow::Error`.
`.context("…")` wraps an error in a message saying what you were doing; the cause is kept and printed.
`anyhow!("message")` creates an error from a message, and `bail!("message")` is the shortcut for
`return Err(anyhow!("message"))`.

**A library** — code that other people call — returns its own error type, written with `thiserror`:
callers can match on the variants, and you do not force `anyhow` on them. **An application** — `main`
and the code that only it calls — uses `anyhow`: nobody matches on its errors, they are only printed.
The two work together: a binary written with `anyhow` calls a library written with `thiserror` and
simply writes `?`.

### Quick Reference: Error Handling in JavaScript and Rust

| JavaScript | Rust |
|---|---|
| `throw new Error("message")` | `return Err(MyError::Variant(…))` |
| `try { … } catch (error) { … }` | `match result { Ok(value) => …, Err(error) => … }` |
| A `throw` passes through by itself | `?` at every call that can fail |
| `if (e instanceof MyError) { … } else { throw e; }` | `Err(MyError::Variant(…)) => …` and `Err(e) => return Err(e)` |
| `catch { return fallback; }` | `.unwrap_or(fallback)`, `.unwrap_or_else(\|e\| …)` |
| `try { … } catch {}` — the error is dropped | `.ok()`, which gives `None` for any error |
| A rejected promise, `.catch()`, an unhandled rejection | the same `Err` — async code has no second kind of failure |
| Custom error classes | an error enum with `thiserror` in a library; `anyhow` in a binary |

> 📌 **See also**: [Ch. 9.1 — Crate-Level Error Types and Result Aliases](ch09-1-crate-level-error-types-and-result-alias.md)
> shows how a whole crate shares one error type and a `Result` alias;
> [Ch. 13.1 — Async Programming: Promises vs Futures](ch13-1-promises-vs-futures.md) covers async Rust.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: A time-out setting with a custom error</strong> (click to expand)</summary>

**Challenge**: Write `fn parse_timeout(text: &str) -> Result<u64, ConfigError>` that reads a time-out in
seconds, and a `main` that prints the outcome for `"soon"`, `"0"`, `"301"` and `"30"`.

1. `ConfigError` is an enum with `#[derive(Debug, Error)]` (thiserror) and two variants: `NotANumber`,
   holding a `ParseIntError` with `#[from]`, and `OutOfRange { value: u64 }`.
2. A time-out is from 1 to 300 seconds; use `?` for the parse, with no `map_err`.

<details>
<summary>🔑 Solution</summary>

```rust
use thiserror::Error;

#[derive(Debug, Error)]
enum ConfigError {
    #[error("the timeout setting is not a number: {0}")]
    NotANumber(#[from] std::num::ParseIntError),
    #[error("the timeout {value} must be from 1 to 300 seconds")]
    OutOfRange { value: u64 },
}

fn parse_timeout(text: &str) -> Result<u64, ConfigError> {
    let value: u64 = text.parse()?;              // ParseIntError → NotANumber, through #[from]
    match value {
        1..=300 => Ok(value),
        _ => Err(ConfigError::OutOfRange { value }),
    }
}

fn main() {
    for text in ["soon", "0", "301", "30"] {
        match parse_timeout(text) {
            Ok(seconds) => println!("{text:?} -> {seconds} seconds"),
            Err(error) => println!("{text:?} -> {error}"),
        }
    }
}
```

**Key takeaway**: `#[from]` lets `?` turn the library's error into a variant of your own, so the
function deals only with the failures that belong to it, and the caller can match on the variants.

</details>
</details>

***
