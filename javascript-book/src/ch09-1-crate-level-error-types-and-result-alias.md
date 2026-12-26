## Crate-Level Error Types and Result Aliases

> **What you'll learn:** define one error enum for a whole crate with `#[derive(thiserror::Error)]`,
> write its messages with `#[error("…")]`, let `#[from]` and `?` wrap lower-level errors automatically,
> and shorten every signature with `pub type Result<T> = std::result::Result<T, Error>;`.
>
> **Difficulty:** 🟡 Intermediate

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Crate**: a whole program, or a library — what a package is to npm in a JavaScript project. The code you write yourself is one crate, and every library you use is a crate too.
> - **Error type**: the kind of value a function returns when it fails. In this chapter it is an enum, called `AppError` in the first sections.
> - **Enum and variant**: a box with a fixed set of choices: a value is exactly one of the cases listed, and each case is called a variant. Chapter 6 covered them.
> - **`Result`**: the success or failure of one operation. Success is written `Ok(value)`, failure `Err(error)`. Chapter 9 covered it.
> - **Type alias**: a short name for a type that is long and often used. It creates no new type; it is only another way of calling it.
> - **thiserror**: a crate written by someone else, made to help you write error types.
> - **`#[derive(…)]` (derive macro)**: an attribute written above a type that means "please write this part of the code for me". It is a kind of macro (code that writes code); Chapter 12.1 covers them.
> - **`#[error("…")]` and `#[from]`**: two attributes thiserror understands. One gives each kind of error a message; the other says "an error of another type can turn into this variant automatically". Chapter 9 covered them.
> - **`?`**: the sign written after a call that may fail. On success it hands you the value inside `Ok`; on failure it makes the function return `Err` at once. Chapter 9 covered it.
> - **Signature**: a function's name, parameters and return type — a line such as `fn find_user(id: u32) -> Result<String, AppError>`.

Chapter 9 showed how a function returns a `Result` and how `?` passes an error up. A real crate has many
functions that fail in many ways. This chapter shows a pattern you will meet in many Rust crates: one
error enum for the whole crate, a short `Result` alias, and automatic wrapping of errors from other code.

> **💡 Analogy**
> A parcel depot has one "problem parcel register" with a fixed set of columns: recipient not found, wrong address, damaged in transit. No matter at which step a parcel goes wrong, the member of staff who handles it does not make up a new form; they only tick the matching column and pin the original delivery slip to the back.
>
> In program terms: the register is the error enum `AppError`, and each column is a variant; the member of staff is a function you wrote; "ticking the matching column" is the step that puts the lower-level error into that variant, which `?` does for you; the slip pinned to the back is the original error, and `err.source()` can still take it out. The whole crate uses only this one form, and that is what this chapter does.

### One Error Type for the Whole Crate

> **📖 Glossary** (the TypeScript used in this section)
> - **TypeScript**: a way of adding type annotations to JavaScript. You can label variables and functions with types, and a checker program looks for mistakes before anything runs.
> - **Class and inheritance**: a class is the template for one kind of thing. `class NotFoundError extends Error` defines a class called `NotFoundError`; `extends Error` means "it is a kind of the built-in class `Error`", and it can do everything `Error` can. `constructor` is the constructor: it runs first each time you make something with the class, and the `super(…)` inside it calls the constructor of the parent class `Error` (the class after `extends`) and hands it the message.
> - **Type annotation**: the notation TypeScript uses to say "this is of such a type", as in `id: number`, which says `id` is a number.
> - **Template literal**: text between backticks, where `${…}` is filled in with the value of a variable.
> - **Union type**: TypeScript's way of writing "one of these only"; the vertical bar `|` reads as "or". It is a lot like a Rust enum.
> - **Generics and `<T>`**: a "blank" in a type. When you write `Result<T>`, the place of `T` is filled in later with a concrete type, for example `Result<string>`.
> - **Interface**: a name TypeScript gives to a "shape", such as "something with a `greet()` method". The closest thing in Rust is a trait.
> - **Arrow function**: one of JavaScript's ways of defining a function: `(parameters) => result`. `const findUser = …` makes the name `findUser` point to this function; `const` declares a name that cannot be changed later.
> - **Object**: several values packed together, written like `{ ok: true, value: "Ada" }`; an item inside it, such as `ok` or `value`, is called a property (the counterpart in a Rust struct or enum variant is called a field). `console.log(…)` prints what is in the parentheses; it is Rust's `println!`.
> - **`instanceof`**: asks "was this thing made by that class?" and answers `true` or `false`.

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

What the Rust code above does: the enum `AppError` has two variants: `NotFound` carries a number `id`, and
`Invalid` carries a string `field`. The return type of `find_user` is `Result<String, AppError>`: a
`String` on success, an `AppError` on failure. `find_user(0)` always fails, and `unwrap_err()` takes the
error out of the `Err` and hands it to `err` (if the result were `Ok`, it would panic, so use it only when
you are sure of a failure). Then three lines are printed: the first is the error message; the second
shows the variant's name and its field in `Debug` format (the view for programmers); the third makes an
`Invalid` error on the spot and prints its message.

The union of classes has become an enum of variants; `match` on a variant replaces the `instanceof` check,
and the compiler refuses a `match` that forgets a variant. This is what the attributes do:

- `use thiserror::Error;` brings thiserror's **derive** (a derive macro) into scope. A derive macro is an
  attribute that writes an implementation for you (Chapter 12.1 explains how). With it,
  `#[derive(Debug, Error)]` and `#[derive(Debug, thiserror::Error)]` mean the same.
- `#[derive(Debug, Error)]` makes the enum a real error by implementing the trait `std::error::Error`. A
  trait is a list of what a type must be able to do, like a TypeScript interface (Chapter 10 explains
  traits). JavaScript has an `Error` class to extend; Rust has only this trait, and implementing it is
  what makes a type an error. The trait requires `Debug` too, so the derive without `Debug` is refused.
- `#[error("…")]` gives each variant its message, the text that `println!("{err}")` prints. It can be
  printed like this because thiserror implements `Display` for you from that sentence (Chapter 3 said
  that the format `{}` prints with is called Display). `{id}` names a field of the variant; a variant
  with unnamed fields uses positions, so `{0}` is its first field.

### How the Caller Reacts to a Variant

> **📖 Glossary** (the new faces in this section)
> - **Caller**: the code that calls a function. For a library, the caller is the program outside the library.
> - **`function findUser(id) { … }`**: the ordinary way to define a function; it is the same thing as the arrow function above: the name follows `function`, the parameters are in the parentheses, and what it does is in the braces.
> - **`if (condition) statement;`**: when the condition holds, the statement after it runs; otherwise it is skipped.
> - **`throw`, `try` / `catch`**: how JavaScript deals with errors. `throw error` throws an error, and the program jumps away from that line. `try { … }` holds the code that may go wrong; as soon as it throws, the program jumps into `catch (e) { … }`, and the error is handed to the `e` in the parentheses.
> - **`this.id = id`**: adds an item to an object. `this` is "the error object being made right now"; `this.id = id` notes a property called `id` on it, with the value of the `id` that was passed in. So whoever receives the error can read it as `e.id`.
> - **`throw e`**: throws the error that `catch` received once more, meaning "this error is not mine to handle: pass it on as it is".

It was said above that `match` on a variant can replace the `instanceof` check. Saying so is not enough,
so here is a place where it is really used: the code calling this crate receives an error, wants to react
only to `NotFound`, and passes everything else on as before.

```js
// JavaScript — the caller tells the errors apart with instanceof and handles each one
class NotFoundError extends Error {
  constructor(id) { super(`no user with id ${id}`); this.id = id; }   // the id is stored on the error, so the receiver can read it
}
class InvalidError extends Error {}

function findUser(id) {
  if (id === 0) throw new NotFoundError(id);
  if (id > 1000) throw new InvalidError("id is invalid");
  return "Ada";
}

function greet(id) {
  try {
    return `hello, ${findUser(id)}`;
  } catch (e) {
    if (e instanceof NotFoundError) return `hello, guest (${e.id})`;   // this one is recognized: use another greeting
    throw e;                                    // other errors are not mine to handle: throw them on as they are
  }
}

console.log(greet(7));     // hello, Ada
console.log(greet(0));     // hello, guest (0)
// greet(5000);            // uncomment and run: InvalidError passes through greet, nobody catches it, the program stops here
```

```rust
// Rust — the caller picks a variant with match and can take the fields out of it
use thiserror::Error;

#[derive(Debug, Error)]
enum AppError {
    #[error("no user with id {id}")]
    NotFound { id: u32 },
    #[error("{field} is invalid")]
    Invalid { field: String },
}

fn find_user(id: u32) -> Result<String, AppError> {
    if id == 0 {
        return Err(AppError::NotFound { id });
    }
    if id > 1000 {
        return Err(AppError::Invalid { field: String::from("id") });
    }
    Ok(String::from("Ada"))
}

fn greet(user_id: u32) -> Result<String, AppError> {      // greet can fail too, so it returns Result as well
    match find_user(user_id) {
        Ok(name) => Ok(format!("hello, {name}")),
        Err(AppError::NotFound { id }) => Ok(format!("hello, guest ({id})")),   // catch only this one, and take the id out on the way
        Err(other) => Err(other),                         // the other errors are not mine to handle: pass them on as they are
    }
}

fn main() {
    println!("{}", greet(7).unwrap());                    // hello, Ada
    println!("{}", greet(0).unwrap());                    // hello, guest (0)
    println!("{}", greet(5000).unwrap_err());             // id is invalid
}
```

What the Rust code above does: the enum still has the same two variants, and `find_user` has one more way
to fail: for `id > 1000` it returns `Err(AppError::Invalid { … })`. `greet` is the caller, and it can
fail itself, so its return type is `Result<String, AppError>` too. It matches on the result of
`find_user(user_id)`, and the three arms stand for the three cases. `Ok(name)` is success: it builds
`hello, {name}` and returns it inside an `Ok`. `Err(AppError::NotFound { id })` matches only the `NotFound`
variant; the `id` in the braces takes out the number stored in the variant, and the default greeting
`hello, guest ({id})` is returned — note that it is returned as an `Ok`, because as far as `greet` is
concerned, "greet with the default name" got done. `Err(other)` matches the remaining variants; `other` is
that error, and `Err(other)` returns it unchanged (Chapter 9 wrote this as `return Err(other)`; it means
the same, because here the `match` is the last line of the function, so its value is the value the
function returns). The first two lines of `main` print `hello, Ada` and `hello, guest (0)`;
`greet(5000).unwrap_err()` takes out exactly the `Invalid` error that was returned unchanged, whose
message is `id is invalid`.

Why not write `let name = find_user(user_id)?;` in `greet`? Because `?` does not pick: as soon as it
meets an `Err`, whichever variant it is, it returns at once. To "catch one kind and pass on the rest",
you have to write the `match` yourself, with the last arm `Err(other) => Err(other)`. There is one more
difference: `instanceof` can only ask "is it this class?"; to use the data inside the error, the class
has to store a copy itself (`this.id = id`). A Rust variant can hold data from the start, and the
pattern `NotFound { id }` does "recognize which kind it is" and "take out what is inside" in one step.

### Wrapping Lower-Level Errors with `#[from]`

> **📖 Glossary** (the new faces in this section)
> - **Lower-level error**: an error returned by the layer of code nearer to the system, such as "the file does not exist" or "this text is not valid JSON".
> - **Node.js**: the program that runs JavaScript outside a browser. It comes with a module for reading and writing files.
> - **Module and `import`**: a module is a block that keeps related code together, ready to be used. `import` means "bring a module in".
> - **JSON**: a format that writes data as text; `["Ada", "Grace"]` is a JSON array holding two names.
> - **Standard library**: the code Rust comes with; `std::io::Error` and `std::fs` are in it, and nothing has to be installed.
> - **serde_json**: a crate made for reading and writing JSON in Rust.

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
use thiserror::Error;                        // the derive macro: same name, another kind of item, no clash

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

What the Rust code above does: the two lines at the top each `use` something called `Error`; the name is
the same, the kind is not: `std::error::Error` is a trait of the standard library and `thiserror::Error`
is a derive macro, so the two do not clash. The enum `AppError` has two variants: `Io` holds a
`std::io::Error`, and `Json` holds a `serde_json::Error`. The two `#[from]`s each prepare the conversion
"put it into the matching variant" for one lower-level error. The function `parse_names` parses a text
into a list of names (a `Vec<String>`); when the parse fails, the `?` there returns
`AppError::Json(error)`. The function `read_names` reads the file first — when the read fails, `?`
returns `AppError::Io(error)` — and hands the text to `parse_names` when it succeeds. In `main` the
first call parses fine, and `unwrap()[0]` takes out the first item of the list, `Ada`. The second call
reads a file that does not exist, and `unwrap_err()` takes out the error; `err.source()` takes out the
`io::Error` wrapped inside, so `is_some()` (which asks "is there one?") answers `true`.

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

> **💡 Analogy**
> A school's full name can be long, say "Rivertown Number One Middle School". Teachers and students just say "Number One" from day to day. Everyone knows "Number One" means that school: the short name has not created a new school; it is only another way of calling it.
>
> In program terms: the full name is `Result<T, AppError>`, the short name is `Result<T>`, and the line that gives the short name is the type alias. The error type `AppError` is fixed inside the short name, so every function signature needs only a short name such as `Result<String>`.

> **📖 Glossary** (the new faces in this section)
> - **`mod` and module**: how Rust divides code into blocks. `mod error { … }` makes the code in the braces into one module; Chapter 8 covered it.
> - **`use crate::error::{AppError, Result};`**: brings the `AppError` and `Result` of the `error` module into the current module, to be used there. `crate::` means "start looking from the root of the current crate".
> - **anyhow**: another crate that deals with errors. It has only one error type, `anyhow::Error`, which holds any error at all. Chapter 9 covered it; it is for applications.
> - **Library and application**: the library is the part written for other code to call, here the two modules `error` and `users`; the application is the part that calls the library, here `run` and `main`.
> - **`.context("…")`**: a method anyhow provides. It wraps an error with a layer that adds a note of "what was going on at the time"; the original error is still kept.
> - **`.downcast_ref::<T>()`**: looks inside an `anyhow::Error` for "is there an error of type `T` in there?"; if it finds one, it returns a reference to it (wrapped in `Some`), and if not, `None`.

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

What the Rust code above does: the whole crate is condensed into one file, in three parts.
`mod error { … }` is the first: it defines the enum `AppError`, then the type alias `Result<T>`, whose
full name `std::result::Result<T, AppError>` is written on the right of the equals sign.
`mod users { … }` is the second: its first line brings in the enum and the type alias, and then both
functions write only the short `Result<String>` as their return type. Last comes the application's part:
`run` returns `anyhow::Result<()>`, not the type alias. It calls `users::find_user(0)`, which always
fails; `.context("could not start")` adds a note to the error, and `?` returns it. In `main`, the error
from the failed file read is printed first, then the error `run` returned and its note; the
`.downcast_ref` in the last line looks inside the `anyhow::Error` for "is there still an `AppError` in
there?", and the answer is `true`.

The full path `std::result::Result` is needed because, inside its own definition, the name `Result`
already refers to the alias. In the `users` module the alias hides the standard `Result`: `Result<T>`
there always means `Result<T, AppError>`, and a result with another error type is written
`std::result::Result<T, E>`. Chapter 8 covers modules; what matters here is the layout. The enum and the
alias are defined once, in `error`, and every other module begins with `use crate::error::{AppError,
Result};`. So every function fails with the same type, `?` passes errors between them without conversion
code, the enum is a table of contents of everything that can go wrong, and signatures stay short. The
standard library uses this pattern itself: `std::io::Result<T>` is a type alias for
`Result<T, std::io::Error>`. Many crates call the type just `Error`; `AppError` is used here to keep it
apart from `std::error::Error`.

### Example: A Small Library with Three Ways to Fail

> **📖 Glossary** (the new faces in this section)
> - **`JSON.parse(…)`**: a function JavaScript comes with; it turns JSON text into an array or an object. When the text is not valid, it does not return a result but throws a `SyntaxError`.
> - **`SyntaxError`**: one of JavaScript's built-in errors; it means "this text breaks the rules of the grammar".
> - **`.length`**: the length of an array or a string, that is, how many items are in it.
> - **`e.code`**: a property that many built-in errors carry, usually a short piece of text; `"ENOENT"`, for example, means "there is no such file".
> - **`usize`**: an integer type that holds only 0 and positive numbers, often used for "how many". Chapter 3 covered it.
> - **Business rule**: a rule you set for this project, such as "a group has at most 4 members". Data that breaks it can still be read from the file and is still valid JSON; it is only your program that considers it unreasonable.

In the examples so far, every enum held only two failures. A real small library often has three kinds of
places that can go wrong: the file cannot be read, the text does not follow the rules, or the data breaks
a business rule you set. In the end they all become variants of one enum; here is how both sides write it.

```js
// JavaScript — a small library with three places that can fail, throwing three unrelated kinds of error
import fs from "node:fs";

class GroupFullError extends Error {           // third place: a rule you set; an error of your own needs a class of its own
  constructor(count) { super(`a group can have at most 4 members, but this list has ${count}`); }
}

function loadGroup(path) {                     // reads a JSON file holding a group list, such as ["Ada", "Grace"]
  const text = fs.readFileSync(path, "utf8");  // first place: reading the file. When it fails, fs throws its own Error
  const names = JSON.parse(text);              // second place: parsing the JSON. When it fails, it throws a SyntaxError
  if (names.length > 4) {
    throw new GroupFullError(names.length);
  }
  return names;
}

try {
  loadGroup("missing.json");
} catch (e) {
  console.log(e instanceof GroupFullError, e instanceof SyntaxError, e.code);   // false false ENOENT
}
```

```rust
// Rust — the same three places, collected in one enum; the whole small library shares one Result alias
use std::error::Error;                           // the trait: lets us call err.source()

mod error {                                      // part one: the error type and the type alias, written once, here only
    use thiserror::Error;

    #[derive(Debug, Error)]
    pub enum GroupError {
        #[error("could not read the group file")]
        Io(#[from] std::io::Error),              // first place: the file
        #[error("the group file is not valid JSON")]
        Json(#[from] serde_json::Error),         // second place: the JSON
        #[error("a group can have at most 4 members, but this list has {count}")]
        TooMany { count: usize },                // third place: your own rule. It does not come from another error, so no #[from]
    }

    pub type Result<T> = std::result::Result<T, GroupError>;   // the short name of this small library: the error type is fixed as GroupError
}

mod group {                                      // part two: the small library itself
    use crate::error::{GroupError, Result};

    pub fn parse(text: &str) -> Result<Vec<String>> {
        let names: Vec<String> = serde_json::from_str(text)?;      // second place: serde_json::Error → GroupError::Json
        if names.len() > 4 {
            return Err(GroupError::TooMany { count: names.len() });   // third place: the rule is yours, so you make the error yourself
        }
        Ok(names)
    }

    pub fn load(path: &str) -> Result<Vec<String>> {
        let text = std::fs::read_to_string(path)?;                 // first place: io::Error → GroupError::Io
        parse(&text)
    }
}

fn main() {
    println!("{}", group::load("missing.json").unwrap_err());      // could not read the group file
    println!("{}", group::parse("not json").unwrap_err());         // the group file is not valid JSON
    let err = group::parse(r#"["Ada", "Grace", "Alan", "Edsger", "Barbara"]"#).unwrap_err();
    println!("{err}");                                             // a group can have at most 4 members, but this list has 5
    println!("{}", err.source().is_some());                        // false — this variant was made by hand: there is no lower-level error inside
}
```

What the Rust code above does: the small library is in two modules. `error` is the first part; the enum
`GroupError` lists all three failures, no more and no fewer: `Io` holds a `std::io::Error`, `Json` holds
a `serde_json::Error`, and both carry `#[from]`; `TooMany { count: usize }` is your own rule, it does not
come from another error, so there is no `#[from]` and none is needed. The type alias `Result<T>` is
defined only here, once. `group` is the second part: `parse` parses the JSON first, and when that fails
`?` puts the `serde_json::Error` into `Json`; when the list has more than 4 names, it makes a
`TooMany { count }` by hand and returns it. `load` reads the file first — when that fails, `?` puts the
`io::Error` into `Io` — and hands the text to `parse` when it succeeds. `main` triggers each of the
three failures once: the errors the first two `unwrap_err()`s take out have messages that come from
their own `#[error("…")]`; the message of the third has `{count}` filled in, which is 5. The last line
is new in this section: `err.source().is_some()` is `false`, because `TooMany` did not arrive wrapped
around another error; there is no lower-level error inside.

Compare the two sides. On the JavaScript side, the three errors come from three places, each speaking
its own language, and the caller can only recognize them one by one with `instanceof` and `code`. On the
Rust side, one look at the definition of `GroupError` tells you which three errors the small library can
produce and what the message of each is. To add a new rule to the library, you only add a variant: not
one line of the library that uses `?` has to change. As for the caller, it depends on how its `match` is
written: with a catch-all arm such as `Err(other)` in `greet` above, the new error is passed on
automatically; a `match` that lists every variant on its own is now missing a case, and the compiler
reports `E0004` (Chapter 6.1 covered it) to remind the caller to decide what to do with the new error.
And remember the two cases of `source()`: for a variant with `#[from]`, `source()` takes out the
original lower-level error; for a variant you made yourself, `source()` is `None`.

***

## `thiserror` or `anyhow`?

Chapter 9 introduced `anyhow` for applications. `thiserror` gives you an error type of your own, as a
project's own `Error` subclasses do, and callers can check it. `anyhow` gives you one error type for
everything, which carries a message and keeps the original error, as `throw new Error("…", { cause: e })`
does. In the last block only the top-level `run` uses `anyhow::Result`; the modules return `AppError`.

> **💡 Analogy**
> A counter that serves the public hands out slips of only a few fixed kinds: "out of stock", "wrong address", "signed for". A customer glances at the slip and knows what to do next. The notebook you keep at home has no such rules; one line like "the parcel did not arrive, because the house number was wrong" is enough.
>
> In program terms: the counter is a library crate, the slips are its `thiserror` error enum, and the customers are the code that calls it, which can react differently to each variant; the notebook at home is the `anyhow::Error` a program uses for itself, which only records a message and a cause — nobody needs to tell its kinds apart.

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

> **📖 Glossary** (the new faces in this section)
> - **Fallback value**: the value used instead when something did not work, for example 8080 when the port cannot be read.
> - **Parse**: reading a text as data by the rules, for example reading `"8081"` as the number 8081. When it cannot be read, the parse has failed.
> - **Port**: the number a program uses to talk to other programs over the network.
> - **`NaN`**: JavaScript's special value for "this is not a number", short for Not a Number.
> - **Closure**: a small function that can be stored and called later, and it remembers the variables used outside it. It is written `|err| …`, the counterpart of JavaScript's `(err) => …`. Chapter 12 covers closures.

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

What the Rust code above does: all three places call `parse::<u16>()`, which parses a text into a `u16`
(an integer type); the result is a `Result`. `"oops".parse::<u16>().unwrap_or(8080)` fails to parse and
takes the fallback 8080 straight away, without so much as a look at the error.
`unwrap_or_else(|err| { … })` hands the error to a closure: the closure prints the error first, then
returns 8080. The last one, `map_or`, works on `"8081"`, which parses fine: the closure receives 8081,
and because it is not less than 1024, it returns `"open"`.

`unwrap_or(value)` returns the `Ok` value or, for any `Err`, the given value. `unwrap_or_else(|err| …)`
computes the fallback with a closure — an inline function, written `|err| …` like `(err) => …` (Chapter 12
covers them) — so it can look at the error. `map_or(default, |value| …)` turns the `Ok` value into
something else and returns the default for an `Err`. To recover from one variant and pass on the rest,
`match` on it and end with the arm `Err(err) => Err(err)`.

### Common Mistakes

Most of the errors in this chapter come from `?`: it wants to pass an error up, but finds no way.

**Mistake 1: the enum has no variant that can hold this error.**

```rust,ignore
// Rust — ❌ the enum can hold an io::Error, but there is no column for a ParseIntError
use thiserror::Error;

#[derive(Debug, Error)]
enum ConfigError {
    #[error("could not read the config file")]
    Io(#[from] std::io::Error),
    #[error("the port must be from 1024 to 65535")]
    Reserved,
}

fn read_port(text: &str) -> Result<u16, ConfigError> {
    let port: u16 = text.parse()?;      // when text.parse() fails it returns a ParseIntError: which variant should that become?
    Ok(port)
}

fn main() {}
```

```text
error[E0277]: `?` couldn't convert the error to `ConfigError`
  --> src/main.rs:13:33
   |
12 | fn read_port(text: &str) -> Result<u16, ConfigError> {
   |                             ------------------------ expected `ConfigError` because of this
13 |     let port: u16 = text.parse()?;      // when text.parse() fails it returns a ParseIntError: which variant should that become?
   |                          -------^ the trait `From<ParseIntError>` is not implemented for `ConfigError`
   |                          |
   |                          this can't be annotated with `?` because it has type `Result<_, ParseIntError>`
   |
note: `ConfigError` needs to implement `From<ParseIntError>`
  --> src/main.rs:5:1
   |
 5 | enum ConfigError {
   | ^^^^^^^^^^^^^^^^
   = note: the question mark operation (`?`) implicitly performs a conversion on the error value using the `From` trait
help: the trait `From<ParseIntError>` is not implemented for `ConfigError`
      but trait `From<std::io::Error>` is implemented for it
  --> src/main.rs:7:10
   |
 7 |     Io(#[from] std::io::Error),
   |          ^^^^
   = help: for that trait implementation, expected `std::io::Error`, found `ParseIntError`
```

Look only at the arrows. The first line is the conclusion:
``?` couldn't convert the error to `ConfigError`` (`?` has no way to turn this error into a `ConfigError`).
The first `-->` points at the position of the `?` on line 13, and the underlined sentence under the code
is the reason: ``the trait `From<ParseIntError>` is not implemented for `ConfigError``, that is, "there is
no way to turn a `ParseIntError` into a `ConfigError`". The last `help` puts it more plainly:
``expected `std::io::Error`, found `ParseIntError`` — the enum has only one path of conversion,
`Io(#[from] std::io::Error)`; it recognizes only `io::Error`, and what it meets is a `ParseIntError`.

Why this happens: `#[from]` means "one lower-level error type, one variant". When `text.parse()` fails it
returns a `ParseIntError`; the enum has no variant for it, so `?` does not know where to put it. The fix
is to add a column for it:

```rust
// Rust — ✅ add a variant with #[from] for this lower-level error
use thiserror::Error;

#[derive(Debug, Error)]
enum ConfigError {
    #[error("could not read the config file")]
    Io(#[from] std::io::Error),
    #[error("the port is not a number: {0}")]
    NotANumber(#[from] std::num::ParseIntError),      // the new column: ParseIntError now has a place to go
    #[error("the port must be from 1024 to 65535")]
    Reserved,
}

fn read_port(text: &str) -> Result<u16, ConfigError> {
    let port: u16 = text.parse()?;      // not one character of this line changes
    if port < 1024 {
        return Err(ConfigError::Reserved);
    }
    Ok(port)
}

fn main() {
    println!("{}", read_port("8080").unwrap());               // 8080
    println!("{}", read_port("http").unwrap_err());           // the port is not a number: invalid digit found in string
    println!("{}", read_port("80").unwrap_err());             // the port must be from 1024 to 65535
}
```

Not one character of that line in `read_port` changes: once the new variant is in, `?` recognizes
`ParseIntError`. Next time you see a `couldn't convert the error` message, first look at two things: the
error type in the function's return type, and the type of the error to the left of `?`; then look in the
enum for a variant with `#[from]` that holds the latter.

**Mistake 2: using `.context("…")` in a library function.**

Chapter 9 taught that `.context("…")` adds a note to an error. But it is an anyhow method, and putting it
into the library's half causes trouble:

```rust,ignore
// Rust — ❌ .context turns the io::Error into an anyhow::Error, but this function promised to return an AppError
use anyhow::Context;
use thiserror::Error;

#[derive(Debug, Error)]
enum AppError {
    #[error("could not read the user file")]
    Io(#[from] std::io::Error),
}

fn read_user_file(path: &str) -> Result<String, AppError> {
    Ok(std::fs::read_to_string(path).context("could not read the user file")?)
}

fn main() {}
```

```text
error[E0277]: `?` couldn't convert the error to `AppError`
  --> src/main.rs:12:77
   |
11 | fn read_user_file(path: &str) -> Result<String, AppError> {
   |                                  ------------------------ expected `AppError` because of this
12 |     Ok(std::fs::read_to_string(path).context("could not read the user file")?)
   |        ----------------------------- ---------------------------------------^ the trait `From<anyhow::Error>` is not implemented for `AppError`
   |        |                             |
   |        |                             this can't be annotated with `?` because it has type `Result<_, anyhow::Error>`
   |        this has type `Result<_, std::io::Error>`
   |
note: `AppError` needs to implement `From<anyhow::Error>`
  --> src/main.rs:6:1
   |
 6 | enum AppError {
   | ^^^^^^^^^^^^^
   = note: the question mark operation (`?`) implicitly performs a conversion on the error value using the `From` trait
help: the trait `From<anyhow::Error>` is not implemented for `AppError`
      but trait `From<std::io::Error>` is implemented for it
  --> src/main.rs:8:10
   |
 8 |     Io(#[from] std::io::Error),
   |          ^^^^
   = help: for that trait implementation, expected `std::io::Error`, found `anyhow::Error`
```

Again `error[E0277]`, and again the same reason: there is no way from `anyhow::Error` to `AppError`. The
compiler tells the whole story clearly; look at the two notes under line 12 of the code (the `_` in
`Result<_, some error>` means "the type the success holds; you do not care here"): `read_to_string(path)`
returns ``Result<_, std::io::Error>`` to begin with, and the `.context("…")` put in the middle turns it
into ``Result<_, anyhow::Error>``, which `?` does not recognize. Adding a variant with `#[from]` for
`anyhow::Error` really does make the error go away, but do not do it: the library now depends on anyhow,
and callers are forced to use it too. The right division of work is: in the library only `?`, and the
note goes into the variant's `#[error("…")]`; `.context` is for functions that return `anyhow::Result`,
the application's half.

```rust
// Rust — ✅ in the library write only ?, and put the note into the variant's message; leave .context to functions that return anyhow::Result
use anyhow::Context;
use thiserror::Error;

#[derive(Debug, Error)]
enum AppError {
    #[error("could not read the user file")]
    Io(#[from] std::io::Error),
}

fn read_user_file(path: &str) -> Result<String, AppError> {
    Ok(std::fs::read_to_string(path)?)          // only ? here: the io::Error goes into the Io variant by itself
}

fn run() -> anyhow::Result<()> {                 // the application's half: this is where .context belongs
    let text = read_user_file("missing.json").context("could not start")?;
    println!("{text}");
    Ok(())
}

fn main() {
    println!("{}", read_user_file("missing.json").unwrap_err());   // could not read the user file
    if let Err(err) = run() {
        println!("{err}");                        // could not start
    }
}
```

There are two more small traps, and the first line of the message gives each away. When you add a new
variant to the enum and forget `#[error("…")]`, thiserror reports
`error: missing #[error("...")] display attribute` and draws a row of `^` under that variant. In a
module that has imported the type alias, writing `Result<u16, AppError>` as in the first half of this
chapter makes the compiler report
`error[E0107]: type alias takes 1 generic argument but 2 generic arguments were supplied` (the type
alias takes only one type parameter, and you gave two): write `Result<u16>` then; if you really need
another error type, write the full name `std::result::Result<u16, OtherError>`.

### Going Deeper: `#[from]`, `map_err`, or `.context`?

> **💡 Analogy**
> The register has no column for some kind of trouble, yet the member of staff on duty receives exactly that kind of delivery slip. There are three ways out. First, add a fixed column to the register that says "all slips of this kind go here"; from then on, whoever receives such a slip files it in that column automatically, with the original slip pinned to the back. Second, leave the register alone: the person on duty fills in a slip of this depot's own, writing whatever they like; whether to pin the original on as well is up to them. Third, do not register it at all: just note in your own notebook "something went wrong with so-and-so's parcel just now", and tuck the slip into the notebook; the notebook is for yourself and is not shown to anyone.
>
> In program terms: the member of staff is the function that writes `?`, and the slip is the error the lower layer returns; the register is the crate's error enum; adding a column is adding a variant with `#[from]`; filling in a slip of your own is `map_err`; the notebook is `anyhow::Error`, and writing one line of "what was going on at the time" is `.context("…")`.

In this chapter, every time `?` returns an error it may first have to "change the type": turn the error
returned on its left into the type written in the function's return type. So far this has been done by
`#[from]`, but it is not the only way. The `map_err` you met in Chapter 9 and anyhow's `.context("…")`
can do it too. Below all three are put into one program: the same failure, "the port is not a number",
goes three ways, and what you end up with is not the same.

```rust
// Rust — the same failed parse, three ways to "change the type"
use anyhow::Context;
use std::error::Error;
use thiserror::Error;

#[derive(Debug, Error)]
enum SettingError {
    #[error("the port is not a number")]
    Port(#[from] std::num::ParseIntError),         // way one: #[from] writes the conversion, and the original error stays as source()
    #[error("{name} is not a number: {text}")]
    Setting { name: String, text: String },        // the variant for way two: it holds what is only known at the call that failed
}

fn port_with_from(text: &str) -> Result<u16, SettingError> {
    Ok(text.parse::<u16>()?)                       // one ? is enough
}

fn port_with_map_err(name: &str, text: &str) -> Result<u16, SettingError> {
    let port = text
        .parse::<u16>()
        .map_err(|_| SettingError::Setting {       // every call writes its own; the ParseIntError the closure receives is thrown away
            name: String::from(name),
            text: String::from(text),
        })?;
    Ok(port)
}

fn run() -> anyhow::Result<()> {                   // way three: .context returns an anyhow::Error, so this function returns anyhow::Result
    let port = port_with_from("http").context("could not read the port")?;
    println!("{port}");
    Ok(())
}

fn main() {
    let err = port_with_from("http").unwrap_err();
    println!("{err}");                             // the port is not a number
    println!("{}", err.source().is_some());        // true — the original ParseIntError is still there
    let err = port_with_map_err("port", "http").unwrap_err();
    println!("{err}");                             // port is not a number: http
    println!("{}", err.source().is_some());        // false — the original ParseIntError was thrown away
    if let Err(err) = run() {
        println!("{err}");                         // could not read the port
        println!("{err:#}");                       // could not read the port: the port is not a number: invalid digit found in string
    }
}
```

What the Rust code above does: the enum `SettingError` has two variants. `Port` carries `#[from]`, so
it can hold a `ParseIntError`; it is for way one. `Setting { name, text }` holds two pieces of
information (which setting, and the text that was passed at the time); it is for way two.
`port_with_from` writes only one `?`. `port_with_map_err` converts by hand with `map_err`: between the
two vertical bars of the closure `|_|` there would be the parameter's name; here it is `_`, meaning
"there is a parameter, but I have no use for it". That parameter is the original `ParseIntError`, and
that is how it gets thrown away. `run` returns `anyhow::Result<()>` and adds a note to the error with
`.context("could not read the port")`. `main` prints each of the three results: for the first two
errors, `source().is_some()` is `true` for one and `false` for the other; the last two lines are the
same error `run` returned, printed in two formats.

The three ways each look different; here are the trade-offs.

- **`#[from]`**: written on the enum, once per lower-level error type, and every `?` in the crate uses
  it automatically. The original error stays as `source()`, and callers can still `match` the variant.
  Weakness: the conversion is generated for you by thiserror, and the variant can hold only the
  lower-level error itself — not "information known only at the call when things went wrong", such as
  which text was passed or which setting it was.
- **`map_err`**: every call writes its own, and you can put whatever information you like into the
  variant. Weakness: it is wordy, and the original `ParseIntError` is thrown away as described above, so
  `source()` is `None`. To keep the original cause, the variant needs one more field, and you store it
  there by hand.
- **`.context("…")`**: one line adds the note, and the cause is kept. The `{err:#}` in the last line is
  another of anyhow's print formats: it joins the note and the chain of causes behind it into one line
  with colons; the three parts are, in order, the note written in `.context`, the variant's message, and
  the message of the original `ParseIntError`. Weakness: it is an anyhow method, and what it returns is
  already an `anyhow::Error`; to go on writing `?`, the function's return type has to be able to hold
  this error, most commonly `anyhow::Result`. In other words, it is mainly for the application's half.

So you can choose like this: when there are only a few lower-level error types, simply use `#[from]`;
when you want to put information that is only known at the call into the error, or when the function's
error type is something as simple as a `String` (the example in Chapter 9), use `map_err`; when the code
is already in the application, near `main`, and you only want to add a line of "what was going on at the
time" to the error without caring about anything else, use `.context`. The library and the application
each use their own, as the section "`thiserror` or `anyhow`?" says.

One small detail in passing: if the variant's message already contains `{0}` (printing the lower-level
error's message once), then printing the whole chain of causes with `{err:#}` shows that sentence twice,
because its source (`source()`) is printed once more.

> 📌 **See also**: [Ch. 9 — Error Handling](ch09-error-handling.md) introduces `Result`, `?` and the first
> look at `thiserror` and `anyhow`; [Ch. 11 — From and Into Traits](ch11-from-and-into-traits.md) explains
> `From`, the conversion that `#[from]` writes for you.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Design an Error Type for a Game-Coin Shop</strong> (click to expand)</summary>

**Challenge**: Write a small library `shop` with a single function `buy`. `buy` takes two things: the
price of an item as text (such as `"50"`) and the number of game coins you have; on success it returns
how many coins are left after the purchase. Both of its failures go into one error enum, and the whole
small library shares one `Result` type alias.

1. In `mod error { … }`, define the enum `ShopError` with `#[derive(Debug, Error)]` and two variants:
   `NotANumber(#[from] std::num::ParseIntError)`, with the message `the price is not a number: {0}`; and
   `TooExpensive { price: u32, coins: u32 }`, with a message of your own that prints both `price` and
   `coins`.
2. In the same module, define the type alias `pub type Result<T> = std::result::Result<T, ShopError>;`.
3. In `mod shop { … }`, write `pub fn buy(price: &str, coins: u32) -> Result<u32>`: parse `price` with
   `?`, not with `map_err`; when the price is more than the coins, return
   `Err(ShopError::TooExpensive { price, coins })`.
4. In `main`, call it three times: `("50", 100)` prints the coins left; `("abc", 100)` prints the error
   message; `("500", 100)` picks out `TooExpensive` with a `match`, takes out both fields and prints how
   many more coins are needed. `main` is outside the two modules — think: to mention `ShopError` there,
   what do you have to do first?

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — the small library in two halves: error holds the error type and the type alias, shop holds the function
mod error {
    use thiserror::Error;

    #[derive(Debug, Error)]
    pub enum ShopError {
        #[error("the price is not a number: {0}")]
        NotANumber(#[from] std::num::ParseIntError),          // the type of a failed parse: #[from] lets ? put it in automatically
        #[error("the price {price} is more than your {coins} coins")]
        TooExpensive { price: u32, coins: u32 },              // a rule of your own: there is no lower-level error inside
    }

    pub type Result<T> = std::result::Result<T, ShopError>;   // the short name the whole small library shares
}

mod shop {
    use crate::error::{Result, ShopError};

    pub fn buy(price: &str, coins: u32) -> Result<u32> {
        let price: u32 = price.parse()?;                      // ParseIntError → ShopError::NotANumber
        if price > coins {
            return Err(ShopError::TooExpensive { price, coins });
        }
        Ok(coins - price)
    }
}

use crate::error::ShopError;      // main is outside the modules: to match on this enum, bring it in first

fn main() {
    println!("{}", shop::buy("50", 100).unwrap());            // 50 — 100 minus 50: this many coins are left
    println!("{}", shop::buy("abc", 100).unwrap_err());       // the price is not a number: invalid digit found in string
    match shop::buy("500", 100) {
        Ok(left) => println!("{left} coins left"),
        Err(ShopError::TooExpensive { price, coins }) => {
            println!("{price} costs more than {coins}: you need {} more", price - coins);   // 500 costs more than 100: you need 400 more
        }
        Err(other) => println!("{other}"),
    }
}
```

**Key takeaway**: a crate's error type must list everything that can go wrong: failures from the lower
layer go into variants with `#[from]`, and rules of your own go into variants that carry data. The enum
and the type alias are defined once, in the `error` module; functions inside the library use the short
`Result<T>`, and code outside the library uses `match` to pick out the one it cares about.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Give Each Error a Code</strong> (click to expand)</summary>

**Challenge**: When writing logs, people often give each kind of error a fixed short code, such as
`[user-not-found]`: it is shorter than the whole message, and it does not change when the message is
reworded later. Below is this crate's `AppError`. Write a method that returns the code, and a function
that joins the code and the message into one line.

```rust
// Rust — this crate's error type
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("no user with id {id}")]
    NotFound { id: u32 },
    #[error("could not read the user file")]
    Io(#[from] std::io::Error),
}
```

1. Write `impl AppError { … }` with one method, `fn code(&self) -> &str`, that uses `match self` to
   return the code of each variant: `"user-not-found"` for `NotFound` and `"file-unreadable"` for `Io`.
   Write one arm for each of the two variants; do not use a catch-all arm such as `_`.
2. Write the function `fn describe(error: &AppError) -> String`, which returns a line of the form
   `[code] message`, such as `[user-not-found] no user with id 7`.
3. In `main`, call `describe` once for each of the two errors and print the result. You can get the `Io`
   error like this: read a file that does not exist, take out the `io::Error` with `unwrap_err()`, and
   put it into `AppError::Io(…)` by hand.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — the codes live together in the code method: one line per variant
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("no user with id {id}")]
    NotFound { id: u32 },
    #[error("could not read the user file")]
    Io(#[from] std::io::Error),
}

impl AppError {
    fn code(&self) -> &str {
        match self {
            AppError::NotFound { id: _ } => "user-not-found",   // a field you do not need is written `field_name: _`
            AppError::Io(_) => "file-unreadable",
        }
    }
}

fn describe(error: &AppError) -> String {
    format!("[{}] {}", error.code(), error)                   // the code, a space, then the message from #[error]
}

fn main() {
    let missing = AppError::NotFound { id: 7 };
    println!("{}", describe(&missing));                       // [user-not-found] no user with id 7
    let io_error = std::fs::read_to_string("missing.json").unwrap_err();
    let unreadable = AppError::Io(io_error);                  // put the io::Error into the Io variant by hand
    println!("{}", describe(&unreadable));                    // [file-unreadable] could not read the user file
}
```

Once a new variant is added to the enum, the `match` in `code` is missing a case; the compiler reports
`E0004` (Chapter 6.1 covered it) and points here to make you add a code.

**Key takeaway**: writing a method on the enum gathers the rule about each kind of error (here, its
code) in one place. `code` lists every variant, and when a new variant is added later, the compiler
reminds you to come back and add it.

</details>
</details>

***
