## Error Handling

> **What you'll learn:** how `throw`, `try`/`catch` and rejected promises map onto `Result<T, E>` and
> `panic!`, how to handle a `Result` with `match`, `?` and methods such as `unwrap_or_else`, and how to
> write error types with `thiserror` (for libraries) and `anyhow` (for applications).
>
> **Difficulty:** 🟡 Intermediate

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Error handling**: what a program does when something goes wrong — the user typed something that is not a number, the file to read does not exist, the network is down.
> - **Error type**: the kind of value that says what went wrong. When a Rust function fails, the value it returns is of this type.
> - **Exception**: how JavaScript reports an error. The code that runs into a problem throws an error object, and the program jumps from that line to the place set up to catch it.
> - **Throw**: the act of handing an error over — like shouting "something went wrong!" and then stopping what you were doing.
> - **`try` / `catch` / `finally`**: the three JavaScript keywords for dealing with exceptions. `try` holds the code that may run into trouble; `catch` receives the error that was thrown; whatever is in `finally` runs no matter what.
> - **`instanceof`**: asks "was this thing made by that class?" and answers `true` or `false`.
> - **Promise**: JavaScript's ticket for "a result that comes later". When the thing does not get done, the promise is called *rejected*.
> - **`Result`**: the success or failure of one operation, written `Ok(value)` or `Err(error)`. It is an enum, a box that holds one of a fixed list of choices.
> - **`panic!`**: how Rust stops when it finds a bug (a slip by the programmer): it prints a message and ends the program.
> - **`?`**: the sign written after a call that may fail. On success it hands you the value; on failure it makes the function return the error at once.
> - **`match`**: the way to branch on "which case is this", covered in Chapter 6.
> - **`unwrap_or_else`**: a method of `Result`. On failure it does not deal with the error; it runs the code you pass in to work out a value in its place, so the program can go on. It comes later in this chapter.
> - **thiserror and anyhow**: two crates written by the Rust community (a Rust crate is what a package is to npm), both for handling errors. thiserror helps you write your own error type; anyhow gives you one type that holds any error.
> - **Library and application**: a library is code written for other code to call; an application is the thing that actually runs, such as a command-line tool.

You handle errors every day in JavaScript: `try`/`catch` around code that may throw, `.catch()` on a
promise, `instanceof` to tell one error from another. Rust handles the same problems with a different
tool: **errors are values** — a function that can fail returns the failure, and the type says so.

First, an analogy.

> **💡 Analogy**
> In a small restaurant a waiter hands an order to the kitchen. The kitchen finds that one dish cannot be made, and there are two ways to tell the front of the house. One is to shout: whoever hears it drops what they are doing and deals with it, and if the shout reaches the manager and nobody has taken it, it counts as an incident. The other is to write it on the slip: done or not, the slip goes back as it is, saying "done" or "not done, because …".
>
> In program terms: the shout is JavaScript's `throw`; whoever hears it and deals with it is `catch`; the manager is the outermost layer — when an error gets there and nobody has caught it, the program reports it as an unhandled error. The slip is Rust's `Result`: `Ok(value)` means "done", `Err(error)` means "not done, because …". The function hands the slip back, and the caller only has to glance at it to know the result.

### Exceptions in JavaScript

> **📖 Glossary** (the JavaScript used in this section)
> - **`const`**: declares a name that cannot be reassigned later, as in `const port = …`.
> - **`console.log(…)`**: prints what is in the parentheses, the counterpart of Rust's `println!`; several values are printed with a space between them.
> - **Template literal**: text between backticks, where `${…}` is filled in with the value of a variable.
> - **`Number(…)` and `NaN`**: `Number(text)` turns text into a number; when it cannot, the result is `NaN`, "not a number".
> - **`!` and `||`**: `!` reads as "not" (`!a` means "a is not true"); `||` reads as "or".
> - **`Error` and `RangeError`**: two built-in classes. `Error` is the ancestor of every error object, and `new Error("message")` makes one with a message; `RangeError` is a kind of it, for "a value is out of range".
> - **Port**: the number a program uses to talk to other programs over the network.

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

What the Rust code above does: `parse_port` returns a `Result<u16, String>`. `text.parse::<u16>()` tries to
turn the text into a `u16` (`::<u16>` says which type to parse into; a `u16` holds whole numbers from 0
to 65535), and it returns a `Result` too. The `match` branches on which of the two it is: on success the
number goes back as it is (`Ok(port)`); on failure `format!` builds a message and it goes back inside an
`Err`. Nothing is shouted and nothing jumps away — a value is simply returned. In `main`, the `for` loop
calls the function once for each of the two texts and handles success and failure with another `match`.

The `match` commented out at the end of the code lists only the `Ok` case on purpose. The compiler
refuses it: it reports `E0004` (non-exhaustive patterns, "a case is missing") and points out `Err(_)`
not covered, which is "the `Err` case is not handled".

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

> **📖 Glossary** (the new faces in this section)
> - **Async**: starting something without standing still until it is done, and coming back to it when the result arrives. Asking a website for a file takes a while, and the program can do other things in the meantime.
> - **`async` and `await`**: `async` marks a function that "can pause on the way and wait"; `await`, written in front of a promise, means "stand here and wait for its result".
> - **Rejected**: the thing a promise stands for did not get done. It is a different kind of failure from `throw`.
> - **Arrow function**: the JavaScript way of writing a function: `(parameter) => what to do`.
> - **Callback**: a function handed over in advance for the other side "to call when the time comes". `.catch(callback)` says "call it when the promise is rejected".
> - **Node.js**: the program that runs JavaScript outside a browser. A browser is the software you open web pages with, and it runs JavaScript too.
> - **Exit code**: the number a program hands to the system when it ends; 0 means all is well, any other number means something went wrong.

An `async` function — or any function that returns a promise — does not throw to its caller. It returns
a promise that is **rejected**, and that rejection follows different rules — a second kind of failure.

> **💡 Analogy**
> You ask a classmate about a problem. Asked in person, he does not know and tells you so on the spot, and you know at once. Asking by text message is different: you send the question, turn to something else, and the answer comes back later. If the reply is "I don't know" and you neither stood there waiting for it nor said in advance "tell me if he says he doesn't know", that reply reaches nobody.
>
> In program terms: asking in person and hearing "I don't know" on the spot is an ordinary function's `throw`, and the caller knows at once; the text message is calling a function that returns a promise; the "I don't know" that arrives later is that promise being rejected; `await` is "standing there waiting for the reply", so that when it arrives the `try`/`catch` next to it can catch it; `.catch(…)` is saying in advance "if it is rejected, call this function"; doing neither is an unhandled rejection.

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

### `panic!` Is for Bugs

> **📖 Glossary** (the new faces in this section)
> - **Bug**: a place where the programmer got the code wrong.
> - **Panic**: what a Rust program does when it finds a bug in itself: print a message and the place it happened, then end.
> - **`unwrap()` and `expect("message")`**: the two methods that force the value out of an `Ok` (or a `Some`). On an `Err` (or a `None`) they make the program panic.
> - **Test**: a small program whose only job is to check that code is right; Chapter 14.1 covers tests.
> - **Literal**: a value written straight into the code, such as the number 3000 or the text `"8080"`.

JavaScript uses exceptions for everything: for bad input a user typed and for programming errors alike.
Rust splits the two: **expected failures return a `Result`; bugs panic.**

> **💡 Analogy**
> A parcel station receives a parcel with a wrong address on it. That is not an incident: stick a "wrong address" return slip on it and send it back by the rules. But if the station's own price list is misprinted, so that the cashier cannot work out the right postage from it, it is not a problem with one parcel: the rules of the shop are broken. The only thing to do is close the checkout and call the manager.
>
> In program terms: the wrong address is input from a user, and the return slip is an `Err`; the misprinted price list is a bug in the program, and "close the checkout, call the manager" is a panic.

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

What the Rust code above does: `vec![…]` builds a list `names` with two items, `names[0]` takes out the first
one, and `Ada` is printed. The next three lines are commented out, because the program panics once you
uncomment them. `names[5]` asks for a sixth item that the list does not have; Rust does not quietly give
you an `undefined` as JavaScript would, it stops and reports "index out of bounds". `panic!(…)` is you
stopping the program yourself, with a message to yourself in the parentheses. `unwrap()` forces the
success value out of a `Result`, but `"http"` does not parse into a number, so it gets an `Err` — and
panics.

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

## The `?` Operator

> **📖 Glossary** (the new faces in this section)
> - **Signature**: a function's name, parameters and return type, as in the line `fn parse_ports(a: &str, b: &str) -> Result<(u16, u16), String>`.
> - **`return`**: ends the function at once and hands back the value after it. In Rust the value on a function's last line is handed back automatically too, which is why there has been no `return` so far.

In JavaScript passing an error on is automatic: a `parsePorts` that just calls `parsePort` twice writes
nothing about errors, yet every `throw` from `parsePort` leaves it by itself.

> **💡 Analogy**
> In a company an application form needs a stamp from several departments in turn. Each department that receives the papers first looks at the receipt from the previous one: if it says "approved", it goes on with its own part; if it says "not approved", there is nothing left for it to do, and that receipt goes back up to the level above as it is.
>
> In program terms: the departments are functions and the receipts are `Result` values; "take a look, and hand it back untouched if it is not approved" is `?`. JavaScript has no "take a look" step: an error travels up through the departments by itself, like a shout. In Rust every call that can fail has a `?` on it, in plain sight.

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

What the Rust code above does: `parse_ports` has to call `parse_port` twice. The four commented-out lines are
the version without `?`: every call needs a `match` to look at the result, and on failure a
`return Err(message)`. With `?`, two lines are enough: on success the value of `parse_port(a)?` is the
`u16`; on failure the function returns the `Err` right there. The `(u16, u16)` in the return type is "a
pair of port numbers". `main` prints the results with `{:?}` (a format that shows values the way a
programmer wants to see them): the first call succeeds both times and gives `Ok((80, 443))`; the second
fails on its second port and gives `Err("not a port: http")`.

`expression?` works in one of two ways. If `expression` is `Ok(value)`, the whole `expression?` evaluates
to `value` and the function goes on. If it is `Err(error)`, the function returns `Err(error)` on that
line and the rest does not run. The difference from a `throw` is that you can see it: apart from a panic,
`parse_ports` can fail at exactly two places, and both carry a `?`.

`?` only works in a function that returns `Result` (or `Option`), because it needs something to return.
In a `main` that returns nothing the compiler refuses it: ``error[E0277]: the `?` operator can only be
used in a function that returns `Result` or `Option` …``. The two also have to match: a `?` after a
`Result` only works in a function that returns a `Result`, and a `?` after an `Option` (you used it in
Chapter 6.1) only in a function that returns an `Option`; mixing them is an `E0277` as well. To return a
`None` as an `Err`, first use `ok_or`, later in this chapter.

### When the Error Type Does Not Match: `map_err` and `Box<dyn Error>`

> **📖 Glossary** (the new faces in this section)
> - **Trait**: a list of capabilities, "what a type can do". A type that implements a trait can do what is on the list. Chapter 10 covers traits.
> - **`Error`**: a trait from the Rust standard library that error types such as `ParseIntError` implement.
> - **`dyn Error`**: "any type that implements `Error`"; `dyn` means "dynamic".
> - **`Box`**: an envelope. Something of any size fits inside, and whoever holds the envelope does not need to know what is in it or how big it is.
> - **Closure**: a small function you can store and call later, which can also remember the variables it used from outside. It is written `|error| …`, the counterpart of a JavaScript arrow function. Chapter 12 covers them.
> - **`map_err`**: a method of `Result` that uses a closure to turn the error in the `Err` into another type.

`?` passes the error on, so the function must return an error type that fits it: the same type, or one
the error turns into by itself. Where it does not, `map_err` converts the error on the way — like
catching an error and throwing a new one with more context — while `Box<dyn Error>` stands for "some
error, any error" and takes every type that implements `Error`.

> **💡 Analogy**
> Each department has its own form. Another department sends a slip in their format, and you have two choices. One is to copy it onto your form, adding a line at the top such as "received while processing the onboarding". The other is to keep a big envelope labelled just "papers" and put any kind of slip into it. The envelope is less work; the drawback is that whoever receives it cannot tell which kind of slip is inside without opening it.
>
> In program terms: the department's form is the error type your function returns; copying is `map_err`, which uses a closure to turn the error into your type; the envelope is `Box<dyn Error>`: `Box` is the envelope itself, and `dyn Error` means "any kind of error". The envelope takes any kind of slip, and the matching fact is that every error type turns into a `Box<dyn Error>` automatically.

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

What the Rust code above does: `parse::<u16>()` returns a `Result<u16, ParseIntError>`, but the error type
`port_setting` has to return is a `String`, so they do not match. `.map_err(|error| format!(…))`
rewrites that `ParseIntError` as text, and only then can `?` return the `Err`. `main` is different: its
return type is `Result<(), Box<dyn Error>>`, so `?` can be used in it. If the parse fails, `?` has a
`ParseIntError` while the function wants a `Box<dyn Error>`, and it packs the error into one
automatically.

`map_err` takes a closure — an arrow function; Chapter 12 covers them — and turns the
`Result<u16, ParseIntError>` from `parse` into the `Result<u16, String>` that `?` needs. `Error` is a
trait (an interface; Chapter 10 covers traits) that error types such as `ParseIntError` implement,
`dyn Error` means "any type that implements it", and `Box` is needed because the compiler does not know
that type's size — read `Box<dyn Error>` as one word. It can be built from every error type, so the last
`?` needs no `map_err`. A `main` that returns an `Err` prints `Error: …` and exits with code 1. The
weakness: the caller cannot easily tell which kind of error it got — fine for a script, not a library.

***

## Handling a `Result` in One Expression

> **📖 Glossary** (the new faces in this section)
> - **`Option`**: a box that may or may not hold a value: `Some(value)` if it does, `None` if it does not. Chapter 6 covered it.
> - **`HashMap`**: Rust's "dictionary": give it a key and it gives you the value, as Chapter 5 showed. Its `get` returns `None` when it finds nothing.
> - **Fallback value**: the value used instead when something did not work, such as 3000 when the port cannot be read.
> - **Expression**: a piece of code that works out to a value, such as `host.ok_or("…")`.
> - **`ok_or`, `ok`, `unwrap_or`, `unwrap_or_else`**: methods that come with `Result` and `Option`; each is explained below.

`match` is not the only way to deal with a `Result`: its methods handle the error in a single expression,
much as `.then` and `.catch` do for promises. `Option<T>` (Chapter 6) is for a value that may simply be
missing, such as a key a `HashMap` lookup does not find; `Result<T, E>` is for an operation that failed
and can say why. When a function must explain every way it can fail, `ok_or` turns a `None` into an `Err`:

> **💡 Analogy**
> You ask a warehouse for an item, and the receipt comes back saying "we do not have it". You can react in several ways: not look at the reason and simply use the spare one; or look at the reason on the receipt first and then decide what to use instead; or not care about the reason at all and just put a mark on the list, "not received".
>
> In program terms: the receipt is the `Result`; using the fallback value straight away is `unwrap_or(fallback)`; looking at the reason and then deciding is `unwrap_or_else(|error| …)`; only marking "not received" is `ok()`, which turns the `Err` into a `None`. `ok_or(error)` is the exact reverse: all you have is "there is none" (`None`), but you have to say why there is none, so it turns that bare "there is none" into an `Err` that carries an explanation.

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

What the Rust code above does: `settings` is a small dictionary with a single entry, `port`.
`settings.get("host")` does not find `host` and returns `None` — that is only "there is none", not yet a
failure; with `.ok_or("there is no host setting")` after it, it becomes an `Err` that carries an
explanation.

The remaining lines show `unwrap_or` and `unwrap_or_else`. `unwrap_or(3000)` does not look at the error
and uses 3000; `unwrap_or_else(|error| { … })` hands the error to a closure, which can look at it and
then work out the value to use; the last parse is of `"8080"`, which succeeds this time, and
`unwrap_or` hands out the 8080 inside the `Ok` untouched.

The other direction is `ok()`: `Ok(v)` becomes `Some(v)` and every `Err` becomes `None`. These methods
use up the value they are called on — it is moved, as Chapter 7 says — so each line builds a new one.

***

## Custom Error Types with `thiserror`

> **📖 Glossary** (the new faces in this section)
> - **Class and inheritance**: a class is the template for a kind of thing. `class MissingError extends Error {}` defines a class called `MissingError`; `extends Error` means "it is a kind of the built-in class `Error`", and it can do everything `Error` can.
> - **Variant**: each of the cases listed in an enum.
> - **`#[derive(…)]` (derive macro)**: an attribute written above a type that means "please write this part of the code for me". It is a kind of macro (code that writes code); Chapter 12.1 covers them.
> - **`#[error("…")]` and `#[from]`**: two attributes thiserror understands. One gives the error message; the other says "errors of another type can turn into this variant automatically".
> - **Source**: the original error behind an error.
> - **`cargo add`**: a command of Rust's package manager Cargo that adds a crate to your project, the counterpart of `npm install` in a JavaScript project.

So far the error type was a `String`. That works, but a `String` cannot be told apart: a caller who
wants to handle one kind of failure and not another has to read the text. A JavaScript project solves
this with classes, Rust with an enum. To follow along, run `cargo add thiserror`.

> **💡 Analogy**
> The triage desk of a hospital keeps only a few fixed forms, such as "registration information missing" and "wrong ID number". Each form has its heading printed in advance, and the nurse only fills in a line on the right one; the original report that another department sent is stapled behind that form.
>
> In program terms: the few fixed forms are the variants of the enum `ConfigError` (`Missing`, `NotANumber`); the printed headings are the messages written in `#[error("…")]`; stapling the original report behind the right form is what `#[from]` lets `?` do for you. JavaScript's error classes (such as `MissingError`) also put errors into kinds — only each kind needs a class of its own.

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

What the Rust code above does: the enum `ConfigError` has two variants: `Missing` carries the name of a
setting, and `NotANumber` carries a `ParseIntError`. The `text` that `parse_port` receives is an
`Option<&str>`: the caller may not have passed anything. `ok_or(…)` turns "nothing was passed" into an
`Err(Missing(…))` that says so, and `?` returns it. The `?` in `text.parse()?` gets a `ParseIntError`,
sees that the function wants a `ConfigError`, and packs it into the `NotANumber` variant as the
`#[from]` attribute says. The last place uses `if let Err(error) = …`, which does something only on
failure: it prints the message.

`#[derive(Debug, Error)]` makes thiserror write three things for you: the message of each variant, the
implementation of the `Error` trait, and for a variant with `#[from]` a conversion from that inner type.
Such a conversion is called `From` (Chapter 11 covers it), and `#[from]` is named after it.
`?` uses such a conversion whenever the error it gets is not the function's error type, so
`text.parse()?` turns a `ParseIntError` into `ConfigError::NotANumber` with no `map_err` — once per
error type instead of once per call — and keeps the original error as its **source**.

To handle one variant and pass the rest on — `if (e instanceof MissingError) { … } else { throw e; }`
in JavaScript — write a `match` whose last arm is `Err(error) => return Err(error)`.

### Handling One Error and Passing On the Rest

> **📖 Glossary** (the new faces in this section)
> - **Constructor**: the method that runs first when `new` makes an object of the class. The `super(…)` in its braces hands the message to the parent class, the one after `extends`.
> - **`this`**: "this object that was just made". `this.limit = limit` stores one more piece of data on it, called `limit`.
> - **`===`**: reads as "strictly equal". `size === 0` asks "is `size` 0?" and the answer is `true` or `false`.
> - **`for (const size of […]) { … }`**: takes the items of the array one at a time and runs the code in the braces for each. It is the counterpart of Rust's `for size in […]`.
> - **Variant with named fields**: a variant such as `TooLarge { limit: u32 }`, which holds data with names, written the way a struct is. Chapter 6 covered it.

In the code above, `if let Err(error) = …` does the same thing for every failure: it prints the error.
But a caller often wants to handle only the one kind of failure it knows and pass the rest on. JavaScript
tells one error from another with `instanceof`, and it can store extra data on the error object for
whoever catches it. In Rust the enum does both jobs: one kind of failure is one variant, and the fields
of the variant are the data it carries.

> **💡 Analogy**
> In a company every form that has run into a problem ends up at the admin office. The admin office knows only one kind of them, say "office supplies out of stock": when it sees one, it fills in a form for a substitute itself; the other forms it does not force its way through, and passes them up to the level above as they are.
>
> In program terms: the admin office is the caller, and the kinds of form are the variants of the enum; the kind it knows is the `Err(UploadError::TooLarge { … })` arm, and filling in the substitute form is what that arm does; passing it up is `Err(other) => return Err(other)`.

```js
// JavaScript — catch only the error you know and read the data it carries; throw the rest on as it is
class TooLargeError extends Error {
  constructor(limit) {                                // the constructor: it runs first when `new` makes the error
    super(`the file is larger than ${limit} bytes`);  // hands the message to the parent class Error
    this.limit = limit;                               // stores one more piece of data on the error object
  }
}

function checkSize(size) {
  if (size === 0) throw new Error("the file is empty");
  if (size > 1000) throw new TooLargeError(1000);
  return size;
}

function upload(size) {
  try {
    return `stored ${checkSize(size)} bytes`;
  } catch (error) {
    if (error instanceof TooLargeError) {
      return `resized to ${error.limit} bytes`;       // it knows this kind: read the limit it carries
    }
    throw error;                                      // the rest: throw it on as it is
  }
}

for (const size of [300, 5000, 0]) {
  try {
    console.log(size, "->", upload(size));
  } catch (error) {
    console.log(size, "-> failed:", error.message);   // 0 -> failed: the file is empty
  }
}
```

`TooLargeError` is an error class with a constructor: it hands the message up to `Error` with `super(…)`
and stores the limit on the error object as `this.limit`, so the error carries a number with it. `upload`
handles only that kind — it reads `error.limit` — and re-throws anything else, so the plain `Error` for
an empty file travels on to the `try`/`catch` around the loop.

```rust
// Rust — handle one variant and take out its data; pass the rest on as it is
use thiserror::Error;

#[derive(Debug, Error)]
enum UploadError {
    #[error("the file is empty")]
    Empty,
    #[error("the file is larger than {limit} bytes")]   // {limit} is filled in with the value of limit in this variant
    TooLarge { limit: u32 },
}

fn check_size(size: u32) -> Result<u32, UploadError> {
    if size == 0 {
        return Err(UploadError::Empty);
    }
    if size > 1000 {
        return Err(UploadError::TooLarge { limit: 1000 });
    }
    Ok(size)
}

fn upload(size: u32) -> Result<String, UploadError> {
    match check_size(size) {
        Ok(size) => Ok(format!("stored {size} bytes")),
        Err(UploadError::TooLarge { limit }) => Ok(format!("resized to {limit} bytes")),   // it knows this kind: take out limit
        Err(other) => return Err(other),                                                  // the rest: pass it on as it is
    }
}

fn main() {
    for size in [300, 5000, 0] {
        match upload(size) {
            Ok(text) => println!("{size} -> {text}"),             // 300 -> stored 300 bytes; 5000 -> resized to 1000 bytes
            Err(error) => println!("{size} -> failed: {error}"),   // 0 -> failed: the file is empty
        }
    }
    // let limit = match check_size(0) {                  // only TooLarge is listed
    //     Ok(size) => size,
    //     Err(UploadError::TooLarge { limit }) => limit,
    // };
    // ❌ error[E0004]: non-exhaustive patterns: `Err(UploadError::Empty)` not covered
}
```

What the Rust code above does: `UploadError` is a custom error type with two variants. `Empty` carries
nothing; `TooLarge { limit: u32 }` carries a named field, `limit`. `check_size` makes the same decisions
as the JavaScript `checkSize`, only it does not `throw` but `return Err(…)`:
`UploadError::TooLarge { limit: 1000 }` makes a "too large" error that stores 1000.

The `match` in `upload` has three arms, one for each of the three cases. `Ok(size) => …` is success.
`Err(UploadError::TooLarge { limit }) => …` matches only the "too large" failure, and it takes the
`limit` out for the code after the arrow to use. Every other failure lands in
`Err(other) => return Err(other)`: the error gets the name `other` and goes back as it is. That is the
counterpart of `throw error`.

This `match` has to account for every case — `Ok`, `TooLarge` and "the rest" — not one may be missing.
The `match` commented out at the end of the code lists only `Ok` and `TooLarge` on purpose, so the
compiler reports `E0004` and names `Err(UploadError::Empty)` not covered. In JavaScript, if you forget
the `throw error` in a `catch`, the error you do not know is swallowed quietly, the program runs on, and
nobody tells you.

A catch-all arm such as `Err(other)` matches all the remaining variants. When you add a new kind of
failure to `UploadError` later, it is passed on automatically too and is never swallowed quietly. If you
would rather have the compiler remind you to make a decision at each place whenever a kind of failure is
added, leave out the catch-all arm and list each variant on its own.

***

## `anyhow` for Applications

> **📖 Glossary** (the new faces in this section)
> - **anyhow**: a crate that deals with errors. It has only one error type, `anyhow::Error`, and it holds any error.
> - **`.context("…")`**: a method anyhow provides. It wraps an error in a layer that says "what you were doing at the time", and the original error is still kept.
> - **`anyhow!("message")` and `bail!("message")`**: two shortcuts. The first makes an error from a message; the second is the same as `return Err(anyhow!("message"))`.
> - **Binary**: the program you can run directly once it is compiled.

An application — a binary — has no caller that matches on its errors, so the `anyhow` crate gives it one
error type that accepts everything. Add it with `cargo add anyhow`.

> **💡 Analogy**
> A counter that serves the public issues slips in only a few fixed kinds, and a customer knows what to do at a glance. The notebook you keep at home has no such rules: when something happens, one line is enough — "the parcel did not arrive, because the house number was wrong" — first what you were doing at the time, and the reason attached after it.
>
> In program terms: the counter is a library, the slips are the error enum it writes with thiserror, and the customers are the code that calls it; the notebook at home is the `anyhow::Error` the program uses for itself; `.context("…")` is the first line, "what you were doing at the time", and the reason attached after it is the original error. Nobody needs to tell its entries apart by kind, so it is only printed.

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

What the Rust code above does: `use anyhow::{Context, Result};` brings in anyhow's own `Result` and the
`Context` trait. Here `Result<u16>` is short for `Result<u16, anyhow::Error>`. When `text.parse()` fails
it returns a `ParseIntError`; `.context("the port setting is not a number")` wraps a message around it,
and `?` hands it to the caller. `main` returns a `Result<()>` too, so `?` can be used in it: the second
call fails, and `?` makes `main` return with that error.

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

### Adding What You Were Doing as an Error Travels Up

> **📖 Glossary** (the new faces in this section)
> - **`{ cause: error }`**: the second item in `new Error("message", { cause: error })`, meaning "this error was caused by `error`". On the new error that is made, `error.cause` is the original error.

When `parse_port` fails it only says "not a number". But in a real program the same failure can come
from many places: the settings file cannot be read, the text in the settings is wrong, the port is taken
by another program… With only "not a number" printed, you do not know where to look. JavaScript's answer
is for each layer to catch the error, wrap a new error around it that says what that layer was doing,
and throw that. anyhow's answer is `.context("…")`.

> **💡 Analogy**
> An application form gets stuck at the innermost department. On the way back, at each department it passes, the person there adds a line, "this is what my step was doing". By the time it reaches you, the top line was written by the outermost layer, and you read all the way down to the last line to find the original reason.
>
> In program terms: adding a line is `.context("…")` in Rust and wrapping a new error around the old one in JavaScript; the top line is what follows `Error:`; the lines below it are under `Caused by:`, each with a number, and the highest number is the original error.

```js
// JavaScript — as an error goes up, each layer catches it with try/catch, wraps a new one around it and throws that
function parsePort(text) {
  const port = Number(text);
  if (!Number.isInteger(port)) {
    throw new Error("invalid digit found in string");   // the original error
  }
  return port;
}

function readPortSetting(text) {
  try {
    return parsePort(text);
  } catch (error) {
    throw new Error("the port setting is not a number", { cause: error });   // wrap a layer: the original error goes into cause
  }
}

function startServer(text) {
  try {
    const port = readPortSetting(text);
    return `listening on ${port}`;
  } catch (error) {
    throw new Error("could not start the server", { cause: error });         // wrap another layer
  }
}

try {
  console.log(startServer("http"));
} catch (error) {
  console.log(error.message);                              // could not start the server — the outermost line
  console.log("caused by:", error.cause.message);          // caused by: the port setting is not a number
  console.log("root cause:", error.cause.cause.message);   // root cause: invalid digit found in string — the original error
}
```

`parsePort` here is a cut-down version of the one at the start of the chapter: it only checks for a whole
number, and its message is deliberately the one Rust's `parse` uses, so that the two sides line up.
`readPortSetting` and `startServer` each catch the error, wrap a new `Error` around it with
`{ cause: error }`, and throw the new one, so the error that reaches the outermost `catch` has three
layers: `error.message`, `error.cause.message` and `error.cause.cause.message`.

```rust
// Rust — anyhow's .context: as an error goes up, each layer adds a line saying what it was doing
use anyhow::{Context, Result};

fn read_port_setting(text: &str) -> Result<u16> {
    let port: u16 = text.parse().context("the port setting is not a number")?;   // wrap a layer
    Ok(port)
}

fn start_server(text: &str) -> Result<()> {
    let port = read_port_setting(text).context("could not start the server")?;   // wrap another layer
    println!("listening on {port}");
    Ok(())
}

fn main() -> Result<()> {
    start_server("http")
}
```

What the Rust code above does: the original error is still the `ParseIntError` that `parse` returns, the
counterpart of the error `parsePort` throws in the JavaScript example. `read_port_setting` needs no
`try`/`catch`: `.context("the port setting is not a number")` wraps an explanation around the error, and
the `?` right after it hands the wrapped error back. `start_server` does the same and wraps another
layer, `could not start the server`, around it. `main` does not handle the error: it hands it back as it
is. Run the program and this is what it prints:

```text
Error: could not start the server

Caused by:
    0: the port setting is not a number
    1: invalid digit found in string
```

The program exits with code 1. Compare the two approaches. In JavaScript, `readPortSetting` and
`startServer` each have to write four things by hand — `try`, `catch`, `new Error` and `throw` — and the
first line of the function does not show that it adds an explanation to errors. In Rust both are in plain
sight: the return type of both functions is `Result`, which says that errors travel up through them;
each layer writes only one more `.context("…")`, and whichever call it is attached to, that is the call
it tells about. The innermost reason is kept all along: it is the line with the highest number under
`Caused by:`.

`.context("…")` is anyhow's tool for applications. A library's error type is written with thiserror, with
the explanation of each kind of failure in `#[error("…")]`, so that callers can handle it variant by
variant. That was covered earlier.

### Common Mistakes

The two easiest mistakes in this chapter: one only shows up when the program runs, the other does not get
past the compiler.

**Mistake 1: calling `unwrap()` on something the user gave you.**

```rust,ignore
// Rust — ❌ a user can type anything, yet this forces the value out
fn read_year(text: &str) -> u16 {
    text.parse().unwrap()
}

fn main() {
    println!("born in {}", read_year("2010"));
    println!("born in {}", read_year("twenty ten"));
}
```

This code compiles. Run it: it prints `born in 2010` first; when the second call comes, the program
panics, and what follows on the screen is:

```text
thread 'main' panicked at …
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
```

In the first line, `…` stands for the file name, the line and the column of the error, left out here (on
Windows the slashes in the path point the other way: `src\main.rs`). Newer Rust versions (from 1.91) also
print a number in brackets after `'main'`: that is the id of the thread (a thread is one independent line
of work in a program; Chapter 13 covers them), it is different on every run, and you can ignore it. What
that line looks like changes with the version and the machine; look for `panicked at`. The second line is
what matters: ``called `Result::unwrap()` on an `Err` value`` means "`unwrap()` was called on an `Err`",
and what follows the colon is what the error looks like. There is also a last line starting with `note:`
that tells you how to print a trace of the run; you can ignore it for now.

What is wrong: `"twenty ten"` does not parse into a number, so `parse` returns an `Err`, and `unwrap()`
panics on an `Err`. The compiler does not stop it, because there is nothing wrong with the `unwrap()` call
itself; what is wrong is using it on something the user gave you. As said before, anything that comes
from a user, a file or the network can be wrong, and for those you return a `Result`. After the panic the
program exits with code 101 and everything after it stops. The fix is to let the function hand the failure
back and leave the decision to the caller:

```rust
// Rust — ✅ a failure is a result too: hand it back and let the caller decide
fn read_year(text: &str) -> Result<u16, std::num::ParseIntError> {
    let year: u16 = text.parse()?;         // not a number: hand the Err back as it is
    Ok(year)
}

fn main() {
    for text in ["2010", "twenty ten"] {
        match read_year(text) {
            Ok(year) => println!("born in {year}"),                 // born in 2010
            Err(error) => println!("that is not a year: {error}"),  // that is not a year: invalid digit found in string
        }
    }
}
```

**Mistake 2: using `?` in a function that returns nothing.**

```rust,ignore
// Rust — ❌ main returns nothing, so ? has nowhere to hand the error back
fn parse_port(text: &str) -> Result<u16, String> {
    text.parse().map_err(|error| format!("not a port: {error}"))
}

fn main() {
    let port = parse_port("8080")?;
    println!("listening on {port}");
}
```

```text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> src/main.rs:7:34
  |
6 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
7 |     let port = parse_port("8080")?;
  |                                  ^ cannot use the `?` operator in a function that returns `()`
  |
help: consider adding return type
  |
6 ~ fn main() -> Result<(), Box<dyn std::error::Error>> {
7 |     let port = parse_port("8080")?;
8 |     println!("listening on {port}");
9 +     Ok(())
  |
```

Look at two marks only. The `---------` is drawn under `fn main() {`, and the key sentence follows it:
this function should return `Result` or `Option` to accept `?`, which means "to use `?`, this function has
to return a `Result` or an `Option`". The `^` points at the `?` and says that the function it is in
returns `()`, which is nothing.

What is wrong: what `?` does is "on failure, `return Err(…)` for you". But a function that does not return
a `Result` has nowhere to put that `Err`. Every `main` you have met in the chapters before was
`fn main() {`, so the first time you try `?` in a program of your own, you will most likely run into this
error first. The easiest fix is the one given after `help:`: make `main` return a `Result` and add `Ok(())`
at the end. The error type it suggests, `Box<dyn std::error::Error>`, is the `Box<dyn Error>` you saw
earlier written out in full; the error type is your choice, and here it is the `String` this chapter has
used all along:

```rust
// Rust — ✅ make main return a Result, and ? has somewhere to hand the error back
fn parse_port(text: &str) -> Result<u16, String> {
    text.parse().map_err(|error| format!("not a port: {error}"))
}

fn main() -> Result<(), String> {
    let port = parse_port("8080")?;
    println!("listening on {port}");      // listening on 8080
    let port = parse_port("http")?;       // fails here: main returns with this Err
    println!("listening on {port}");
    Ok(())
}
```

With the fix, the program prints `listening on 8080` first; the second call fails, and `?` makes `main`
return with `Err("not a port: invalid digit found in string")`. It is printed as
`Error: "not a port: invalid digit found in string"` (the quotes are the way it is shown to programmers),
and then the program exits with code 1. If you want the program to go on after an error, do not use `?`:
handle it yourself with a `match`, as in the fix for Mistake 1.

### Going Deeper: Why JavaScript Has Two Kinds of Failure and Rust Has One

As said at the start of this chapter, a JavaScript `throw` and a rejected promise are two different kinds
of failure. The second is easy to trip over. Thinking it through also shows why Rust insists on only one.

> **💡 Analogy**
> You ask a classmate to bring you back lunch. If he knows on the spot that he cannot (say he is not getting food today), he tells you at once, and you can make other plans right away. But if he only finds out after he has gone into the canteen and out of your sight, he cannot tell you "on the spot". He can only carry the words "could not get it" with him, and hand them to you when you come and ask. If you neither waited for him nor said in advance "message me if you cannot get it", those words reach nobody.
>
> In program terms: going out of sight is an `async` function that has started running while its caller is not standing there waiting; "the words he carries" are the rejected promise; "when you come and ask" is `await` or `.catch(…)`; the words reaching nobody is an unhandled rejection. Rust's `.await` is "standing there and waiting for him to come back with the food", so what it waits for can only be a `Result`, the same kind of thing an ordinary function returns.

First look at a behaviour that is easy to get wrong.

```js
// JavaScript — a throw inside an async function is still a "rejection" to its caller
async function loadSetting(name) {
  throw new Error(`unknown setting: ${name}`);   // no await: it looks like a throw on the spot
}

async function main() {
  try {
    const setting = loadSetting("theme");        // no await: this line does not throw
    console.log("this line runs first");         // this line runs first
    await setting;                              // stand here and wait: at this line the rejection becomes a throw
  } catch (error) {
    console.log("caught:", error.message);       // caught: unknown setting: theme
  }
}

main();
```

`loadSetting` throws then and there, without so much as an `await` before the `throw`, so it looks no
different from the `parsePort` that throws on the spot at the start of the chapter (it does the same
thing as the `loadSetting` earlier: it returns a rejected promise). Yet the line that calls it does not
throw anything: the program goes on and prints `this line runs first`. There is only one reason: once
`async` stands in front of a function, what the caller gets is no longer an ordinary value but a promise,
and a `throw` anywhere in the function body only rejects that promise. Not until `await setting` does the
rejection become a `throw`, caught by the `catch` next to it.

So the two kinds of failure in JavaScript were not designed at random. A `throw` assumes that "the caller
is still standing there": the moment the error is thrown, the program can jump straight into the nearest
`catch`. But an `async` function can pause on the way and wait, and its caller has long walked off; by
the time it finds that it has failed, nobody is standing there anymore to catch that `throw`. The failure
can only come back later, as a result. A promise treats that as a special state, and that brings an extra
set of rules: it takes `.catch(…)` or `await` to receive it, and when nobody does, it is an unhandled
rejection.

Rust leaves no second shape for failure. An async function is written `async fn`, and what it hands back
is not a ready-made value either but a ticket you take at a counter (Chapter 13.1 calls it a Future): it
says "the result comes later", and `.await` is standing there and waiting it out. What it waits for is
exactly the `Result` written in the function's signature. Just get the shape of the code below for now:
`async`, `.await` and `#[tokio::main]` are not explained in detail until Chapter 13.1; for now only look
at the `Result` part.

```rust
// Rust — when an async function fails, what it returns is still a Result
async fn load_setting(name: &str) -> Result<String, String> {
    if name == "port" {
        return Ok(String::from("8080"));
    }
    Err(format!("unknown setting: {name}"))       // failure: return Err, exactly like an ordinary function
}

async fn start_server(name: &str) -> Result<(), String> {
    let port = load_setting(name).await?;         // .await waits for the result; ? takes a look and returns if it is an Err
    println!("listening on {port}");
    Ok(())
}

#[tokio::main]
async fn main() {
    for name in ["port", "theme"] {
        match start_server(name).await {          // what it waits for is an ordinary Result: match on it as usual
            Ok(()) => println!("the server stopped"),
            Err(message) => println!("problem: {message}"),   // problem: unknown setting: theme
        }
    }
}
```

What the Rust code above does: `load_setting` is an `async fn` whose return type is `Result<String, String>`:
for the setting name `"port"` it returns `Ok`; for any other name it returns `Err` with an explanation in
it. In `start_server`, `load_setting(name).await` waits for that `Result`, and the `?` right after it
does what you already know: if it is an `Err`, hand it back. The `#[tokio::main]` in front of `main` lets
`main` be `async` too: async code only moves forward when something pushes it from behind, tokio is the
crate that does the pushing, and this attribute sets it up for you (to run it yourself, add the tokio
dependency line to `Cargo.toml`; Chapter 13.1 shows how it is written). The two `.await` calls in `main`
both wait for a `Result`, and a `match` handles each as usual: the first prints `listening on 8080`, the
second prints `problem: unknown setting: theme`.

Compare the two. In JavaScript the same `throw` means something completely different to the caller when
it is written in an ordinary function and when it is written in an `async` function, so every `catch` has
to work out "was this thrown on the spot, or did a rejection turn into it?". Rust has no such
distinction: a failure is always an `Err`, only it does not arrive until `.await`; how to handle it once
it has arrived is all covered in this chapter. That is what the quick reference means by matching "a
rejected promise, `.catch()`, an unhandled rejection" with the same `Err`.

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
<summary><strong>🏋️ Exercise: A Time-Out Setting with a Custom Error</strong> (click to expand)</summary>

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

<details>
<summary><strong>🏋️ Exercise: Turn "There Is None" into an Error That Says Why</strong> (click to expand)</summary>

**Challenge**: A score table `HashMap<&str, u32>` holds the scores of a few classmates. Write a lookup
function: when it finds a score, return it; when it does not, return an error that says who has no score,
instead of a bare `None`.

1. Define the error enum `ScoreError` with thiserror. It has one variant, `Missing { name: String }`, and
   the error message is `there is no score for {name}`.
2. Write `fn score_of(scores: &HashMap<&str, u32>, name: &str) -> Result<u32, ScoreError>`: look the name
   up with `get` first, then turn "not found" into an `Err` with `ok_or(…)` and `?`. Note that `get`
   returns an `Option<&u32>`; put a `.copied()` after it first to copy the number out, which gives an
   `Option<u32>` (Chapter 6 used it).
3. In `main`, build a score table with two people in it, call the function once for someone in the table
   and once for someone who is not, and print the score and the error message with a `match`.

<details>
<summary>🔑 Solution</summary>

```rust
use std::collections::HashMap;
use thiserror::Error;

#[derive(Debug, Error)]
enum ScoreError {
    #[error("there is no score for {name}")]
    Missing { name: String },          // the variant carries the name: the error message uses it
}

fn score_of(scores: &HashMap<&str, u32>, name: &str) -> Result<u32, ScoreError> {
    let score = scores
        .get(name)                                                  // Option<&u32>: found, a reference to the number
        .copied()                                                   // Option<u32>: copy the number itself out
        .ok_or(ScoreError::Missing { name: name.to_string() })?;    // None → Err(Missing { … })
    Ok(score)
}

fn main() {
    let scores = HashMap::from([("Ada", 95), ("Grace", 88)]);
    for name in ["Ada", "Alan"] {
        match score_of(&scores, name) {
            Ok(score) => println!("{name} scored {score}"),   // Ada scored 95
            Err(error) => println!("{error}"),                 // there is no score for Alan
        }
    }
}
```

**Key takeaway**: `None` only says "there is none"; it cannot say why, or who is missing. `ok_or` lets
you write the explanation at the very step where "there is none" becomes an `Err`; the explanation is
given in one place by `#[error("…")]`, and the caller can still handle it by variant.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Try Again After a Failure</strong> (click to expand)</summary>

**Challenge**: You ask a settings service for a setting, and it sometimes fails because the network is
bad. Write a "try at most this many times" function: on success, return the value; after each failure,
print a line that says so and then try again; only when every try has failed, return an `Err`.

This on-and-off function is given by the exercise; do not change it (it pretends that the first two calls
always fail):

```rust
fn fetch_setting(name: &str, attempt: u32) -> Result<String, String> {
    if attempt < 3 {
        Err(String::from("the network is down"))
    } else {
        Ok(format!("{name} is ready"))
    }
}
```

1. Write `fn fetch_with_retry(name: &str, attempts: u32) -> Result<String, String>`: with
   `for attempt in 1..=attempts`, call `fetch_setting` at most that many times.
2. When one try succeeds, leave the function with the value at once, using `return Ok(value)`; when one
   fails, print a line such as `attempt 1 for port failed: the network is down`, and then try again.
3. If the loop finishes without a success, return an `Err` whose message is a sentence such as
   `gave up on port after 2 attempts`.
4. In `main`, call `fetch_with_retry("port", 3)` and `fetch_with_retry("host", 2)`, and print the
   results with `{:?}`.

<details>
<summary>🔑 Solution</summary>

```rust
fn fetch_setting(name: &str, attempt: u32) -> Result<String, String> {
    if attempt < 3 {
        Err(String::from("the network is down"))
    } else {
        Ok(format!("{name} is ready"))
    }
}

fn fetch_with_retry(name: &str, attempts: u32) -> Result<String, String> {
    for attempt in 1..=attempts {
        match fetch_setting(name, attempt) {
            Ok(value) => return Ok(value),                    // it worked: leave the function with the value
            Err(error) => println!("attempt {attempt} for {name} failed: {error}"),
        }
    }
    Err(format!("gave up on {name} after {attempts} attempts"))   // every try failed
}

fn main() {
    println!("{:?}", fetch_with_retry("port", 3));    // Ok("port is ready")
    println!("{:?}", fetch_with_retry("host", 2));    // Err("gave up on host after 2 attempts")
}
```

Run it: it first prints the two failures for `port` and `Ok("port is ready")`, then the two failures for
`host` and `Err("gave up on host after 2 attempts")`.

**Key takeaway**: a failure is an ordinary value, so "retrying" is an ordinary loop: leave with
`return Ok(…)` on success, note the failure and try again otherwise, and at the end hand "tried, and it
still does not work" back to the caller. In JavaScript the same thing takes a `try`/`catch` around every
call.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Check a Username and Handle Only One Error</strong> (click to expand)</summary>

**Challenge**: A site rules that a username must not be empty and must not be more than 12 characters
long. Write a check function that reports the two violations as two different errors; then write a
function that uses `guest` when the username is empty and passes a too-long one on as it is.

1. Define `UsernameError` with thiserror. It has two variants: `Empty` (it carries nothing; the message
   is `the username is empty`) and `TooLong { length: usize }` (the message is
   `the username has {length} characters, at most 12`).
2. Write `fn check_username(text: &str) -> Result<String, UsernameError>`: for an empty one return
   `Err(UsernameError::Empty)`; count the characters with `text.chars().count()` (Chapter 3 used it), and
   if there are more than 12 return `Err(UsernameError::TooLong { length })`; otherwise return
   `Ok(text.to_string())`.
3. Write `fn username_or_guest(text: &str) -> Result<String, UsernameError>`: handle the result of
   `check_username` with a `match`. Turn the empty one into `Ok(String::from("guest"))`; pass every other
   error on as it is with `return Err(…)`.
4. In `main`, call `username_or_guest` once each for `"ada"`, `""` and `"gracehopperlovelace"`, and print
   the name that comes back or the error message.

<details>
<summary>🔑 Solution</summary>

```rust
use thiserror::Error;

#[derive(Debug, Error)]
enum UsernameError {
    #[error("the username is empty")]
    Empty,
    #[error("the username has {length} characters, at most 12")]
    TooLong { length: usize },
}

fn check_username(text: &str) -> Result<String, UsernameError> {
    if text.is_empty() {
        return Err(UsernameError::Empty);
    }
    let length = text.chars().count();          // count the characters
    if length > 12 {
        return Err(UsernameError::TooLong { length });
    }
    Ok(text.to_string())
}

fn username_or_guest(text: &str) -> Result<String, UsernameError> {
    match check_username(text) {
        Ok(name) => Ok(name),
        Err(UsernameError::Empty) => Ok(String::from("guest")),   // empty: use guest instead
        Err(other) => return Err(other),                          // the rest: pass it on as it is
    }
}

fn main() {
    for text in ["ada", "", "gracehopperlovelace"] {
        match username_or_guest(text) {
            Ok(name) => println!("{text:?} -> {name}"),     // "ada" -> ada; "" -> guest
            Err(error) => println!("{text:?} -> {error}"),  // "gracehopperlovelace" -> the username has 19 characters, at most 12
        }
    }
}
```

**Key takeaway**: one kind of failure is one variant, and a field of the variant (`length`) brings "how
wrong it was" to the caller. `match` lets you catch only the kind you can handle and pass the rest up in
plain sight with `return Err(…)`, the counterpart of `if (e instanceof …) { … } else { throw e; }` in
JavaScript.

</details>
</details>

***
