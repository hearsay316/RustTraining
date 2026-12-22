## Crate-Level Error Types and Result Aliases

> **What you'll learn:** define one error enum for a whole crate with `#[derive(thiserror::Error)]`,
> write its messages with `#[error("…")]`, let `#[from]` and `?` wrap lower-level errors automatically,
> and shorten every signature with `pub type Result<T> = std::result::Result<T, Error>;`.
>
> **Difficulty:** 🟡 Intermediate

Chapter 9 showed how a function returns a `Result` and how `?` passes an error up. A real crate has many
functions that fail in many ways. This chapter shows a pattern you will meet in many Rust crates: one
error enum for the whole crate, a short `Result` alias, and automatic wrapping of errors from other code.

### One Error Type for the Whole Crate

One way to make errors visible in TypeScript is to stop throwing: write an error class for each kind of
failure, collect them in one union type, and return that union in a result object instead.

```ts
// TypeScript — the project's own error classes, collected in one union
class NotFoundError extends Error {
  constructor(id: number) { super(`no user with id ${id}`); }
}
class InvalidError extends Error {}

type AppError = NotFoundError | InvalidError;    // everything this project fails with
type Result<T> = { ok: true; value: T } | { ok: false; error: AppError };

const findUser = (id: number): Result<string> =>
  id === 0 ? { ok: false, error: new NotFoundError(id) } : { ok: true, value: "Ada" };

const user = findUser(0);
if (!user.ok) console.log(user.error instanceof NotFoundError);   // true — the class can be checked
```

```rust
// Rust — the same design: an enum with one variant per kind of failure
use thiserror::Error;

// #[derive(Error)]                           // ❌ error[E0277]: `AppError` doesn't implement `Debug`
#[derive(Debug, Error)]
enum AppError {
    #[error("no user with id {id}")]          // the message of this variant
    NotFound { id: u32 },
    #[error("{field} is invalid")]
    Invalid { field: String },
}

fn find_user(id: u32) -> Result<String, AppError> {
    if id == 0 {
        return Err(AppError::NotFound { id });
    }
    Ok(String::from("Ada"))
}

fn main() {
    let err = find_user(0).unwrap_err();
    println!("{err}");                        // no user with id 0 — the message from #[error(…)]
    println!("{err:?}");                      // NotFound { id: 0 } — the developer view, from Debug
    println!("{}", AppError::Invalid { field: String::from("email") });   // email is invalid
}
```

The union of classes has become an enum of variants; `match` on a variant replaces the `instanceof` check,
and the compiler refuses a `match` that forgets a variant. This is what the attributes do:

- `use thiserror::Error;` brings thiserror's **derive** into scope. A derive is an attribute that writes an
  implementation for you (Chapter 12.1 explains how). With it, `#[derive(Debug, Error)]` and
  `#[derive(Debug, thiserror::Error)]` mean the same.
- `#[derive(Debug, Error)]` makes the enum a real error by implementing the trait `std::error::Error`. A
  trait is a list of what a type must be able to do, like a TypeScript interface (Chapter 10 explains
  traits). JavaScript has an `Error` class to extend; Rust has only this trait, and implementing it is
  what makes a type an error. The trait requires `Debug` too, so the derive without `Debug` is refused.
- `#[error("…")]` gives each variant its message, the text that `println!("{err}")` prints. `{id}` names a
  field of the variant; a variant with unnamed fields uses positions, so `{0}` is its first field.

### Wrapping Lower-Level Errors with `#[from]`

The variants so far describe failures of your own code. Other failures come from code you call: reading a
file fails with a `std::io::Error`, parsing JSON with a `serde_json::Error`. In JavaScript such errors
travel up through your code unchanged unless you wrap each one by hand.

```js
// JavaScript — wrapping a lower-level error is manual work, at every call
import fs from "node:fs";

function readUserFile(path) {
  try {
    return fs.readFileSync(path, "utf8");   // a missing file throws an Error whose code is "ENOENT"
  } catch (e) {
    throw new Error("could not read the user file", { cause: e });   // wrap by hand: e is kept as `cause`
  }
}
```

```rust
// Rust — #[from] gives each lower-level error a variant; ? does the wrapping
use std::error::Error;                       // the trait: lets us call err.source()
use thiserror::Error;                        // the derive: same name, another kind of item, no clash

#[derive(Debug, Error)]
enum AppError {
    #[error("could not read the user file")]
    Io(#[from] std::io::Error),              // a std::io::Error is stored in this variant
    #[error("the user file is not valid JSON")]
    Json(#[from] serde_json::Error),         // a serde_json::Error is stored in this one
}

fn parse_names(text: &str) -> Result<Vec<String>, AppError> {
    Ok(serde_json::from_str(text)?)          // on Err: AppError::Json(error) is returned
}

fn read_names(path: &str) -> Result<Vec<String>, AppError> {
    let text = std::fs::read_to_string(path)?;      // on Err: AppError::Io(error) is returned
    parse_names(&text)
}

fn main() {
    println!("{}", parse_names(r#"["Ada", "Grace"]"#).unwrap()[0]);    // Ada
    let err = read_names("missing.json").unwrap_err();
    println!("{err}");                              // could not read the user file
    println!("{}", err.source().is_some());         // true — the original io::Error is kept inside
}
```

`?` does more than pass an error up. When it meets an `Err(e)` in a function that returns
`Result<Vec<String>, AppError>`, it first turns `e` into an `AppError` with a `From` conversion (Chapter 11
covers `From`) and returns that. `#[from]` writes this conversion — for the `Io` variant, a function that
takes a `std::io::Error` and returns `AppError::Io(error)` — and it also records the field as the cause of
the error, which is what `err.source()` returns. So a function can call code that fails with several
different error types and still return one `AppError`, with nothing but `?` at each call.

***

## One `Result` Alias for the Whole Crate

The crate has a single error type, so the second type parameter of `Result<T, AppError>` never changes,
and a **type alias** can fix it once. It does what the TypeScript `type Result<T> = …` at the top of this
chapter does: it gives a type a shorter name and creates no new type.

```rust
// Rust — the whole crate, condensed into one file
use anyhow::Context;                             // the program's part; the library's part follows

mod error {                                      // lives in src/error.rs in a real project
    use thiserror::Error;

    #[derive(Debug, Error)]
    pub enum AppError {
        #[error("no user with id {id}")]
        NotFound { id: u32 },
        #[error("could not read the user file")]
        Io(#[from] std::io::Error),
    }

    pub type Result<T> = std::result::Result<T, AppError>;   // the error type is fixed; T stays free
}

mod users {                                      // lives in src/users.rs in a real project
    use crate::error::{AppError, Result};        // per module: the enum and the alias

    pub fn find_user(id: u32) -> Result<String> {      // short for Result<String, AppError>
        if id == 0 {
            return Err(AppError::NotFound { id });
        }
        Ok(String::from("Ada"))
    }

    pub fn read_user_file(path: &str) -> Result<String> {
        Ok(std::fs::read_to_string(path)?)       // io::Error → AppError::Io
    }
}

fn run() -> anyhow::Result<()> {                  // the program: anyhow::Result, not the alias
    let name = users::find_user(0).context("could not start")?;   // AppError → anyhow::Error
    println!("{name}");
    Ok(())
}

fn main() {
    println!("{}", users::read_user_file("missing.json").unwrap_err());   // could not read the user file
    if let Err(err) = run() {
        println!("{err}");                       // could not start
        println!("{}", err.downcast_ref::<error::AppError>().is_some());   // true — the original is still inside
    }
}
```

The full path `std::result::Result` is needed because, inside its own definition, the name `Result`
already refers to the alias. In the `users` module the alias hides the standard `Result`: `Result<T>`
there always means `Result<T, AppError>`, and a result with another error type is written
`std::result::Result<T, E>`. Chapter 8 covers modules; what matters here is the layout. The enum and the
alias are defined once, in `error`, and every other module begins with `use crate::error::{AppError,
Result};`. So every function fails with the same type, `?` passes errors between them without conversion
code, the enum is a table of contents of everything that can go wrong, and signatures stay short. Many
crates call the type just `Error`; `AppError` is used here to keep it apart from `std::error::Error`.

***

## thiserror or anyhow?

Chapter 9 introduced `anyhow` for applications. `thiserror` gives you an error type of your own, as a
project's own `Error` subclasses do, and callers can check it. `anyhow` gives you one error type for
everything, which carries a message and keeps the original error, as `throw new Error("…", { cause: e })`
does. In the last block only the top-level `run` uses `anyhow::Result`; the modules return `AppError`.

| | `thiserror` | `anyhow` |
|---|---|---|
| You write | an error enum with a message per variant | no error type: `anyhow::Error` holds any error |
| The caller | can `match` on the variants | gets a message and the chain of causes |
| Message on the way up | a new variant, by hand | `.context("…")` |
| Made for | library crates that other code calls | binaries, scripts, prototypes |

**Rule of thumb:** code that other code calls — a library crate — returns its own `thiserror` type, so
that callers can react to a single variant. A program uses `anyhow::Result` in the functions near `main`
and calls the library with plain `?`, or with `.context("…")?` when a message should be added, as `run`
does: `anyhow::Error` can be built from every error type that implements `std::error::Error` (as long as
it is also `Send + Sync + 'static`, a technical condition that the types here satisfy). The conversion in
`run` needs no code of yours only because `AppError` derives `Error`.

***

## Recovering with a Fallback

Most errors go up with `?`. When any error should give the same fallback, `Result` has shortcuts for it.

```js
// JavaScript — a fallback when parsing fails
function parsePort(text) {
  const port = Number.parseInt(text, 10);
  return Number.isNaN(port) ? 8080 : port;    // a failed parse gives the fallback
}

console.log(parsePort("8081"));     // 8081
console.log(parsePort("oops"));     // 8080
```

```rust
// Rust — unwrap_or, unwrap_or_else and map_or: fallbacks without unwrap()'s panic
fn main() {
    let safe = "oops".parse::<u16>().unwrap_or(8080);          // the Ok value, or the fallback
    let logged = "oops".parse::<u16>().unwrap_or_else(|err| {  // the fallback may use the error
        println!("using the default port: {err}");             // using the default port: invalid digit found in string
        8080
    });
    println!("{safe} {logged}");                               // 8080 8080
    let label = "8081".parse::<u16>().map_or("closed", |p| if p < 1024 { "system" } else { "open" });
    println!("{label}");                                     // open
}
```

`unwrap_or(value)` returns the `Ok` value or, for any `Err`, the given value. `unwrap_or_else(|err| …)`
computes the fallback with a closure — an inline function, written `|err| …` like `(err) => …` (Chapter 12
covers them) — so it can look at the error. `map_or(default, |value| …)` turns the `Ok` value into
something else and returns the default for an `Err`. To recover from one variant and pass on the rest,
`match` on it and end with the arm `Err(err) => Err(err)`.

> 📌 **See also**: [Ch. 9 — Error Handling](ch09-error-handling.md) introduces `Result`, `?` and the first
> look at `thiserror` and `anyhow`; [Ch. 11 — From and Into Traits](ch11-from-and-into-traits.md) explains
> `From`, the conversion that `#[from]` writes for you.

***
