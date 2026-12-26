## Best Practices

> **What you'll learn:** how to design with types so that a wrong value cannot be written (`enum`,
> `Option`, `Result`), how to choose an error-handling strategy (`unwrap`, `thiserror`, `anyhow`),
> which JavaScript habits to unlearn, and what to do when the compiler rejects your code
> (`rustc --explain E0382`, named steps, narrower borrows).
>
> **Difficulty:** 🟡 Intermediate

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Best practices**: good ways of working that other people arrived at after making the mistakes themselves. Following them saves you detours.
> - **Type**: a statement of which kind a value is, for example "this is a number" or "this is a piece of text". Chapter 3 covered the basic Rust types.
> - **Enum**: a box that holds exactly one of several choices: a value can only be one of the cases listed. Chapter 6 covered enums.
> - **`Option`**: a box that may hold something or nothing (`Some` / `None`).
> - **`Result`**: the success or failure of one operation (`Ok` / `Err`).
> - **`unwrap()`**: a way of opening an `Option` or a `Result`. If it holds `None` or `Err`, the program stops right there.
> - **`panic!`**: Rust's way of calling a halt when it finds a bug (a mistake by the programmer): it prints a message and ends the program.
> - **thiserror and anyhow**: two crates (packages) written by the Rust community, both for handling errors. thiserror helps you write an error type of your own; anyhow gives you one type that holds any error.
> - **Compiler**: the program that translates your code into instructions a computer can run. Rust's compiler is strict: before translating, it checks whether the code breaks a rule. Its name is `rustc`.
> - **Error code**: the number the compiler gives when it rejects your code, for example `E0382`. The command `rustc --explain E0382` means "compiler, please explain what `E0382` is about".
> - **Borrow**: using a value without taking ownership, only borrowing it from its owner for a while. It goes back afterwards, and the value stays the owner's. Chapter 7 covered this.

The earlier chapters taught you the pieces; this one is about putting them together: how to think
before you type, how to handle errors, which habits to drop, and what to do when the compiler says no.

***

## Think in Rust: Let the Types Do the Work

In JavaScript a value can be almost anything at run time, so the code checks: `if (!user)`,
`if (typeof x === "number")`. TypeScript adds checks before run time, but only where you wrote the
types, and `any` switches them off. Rust lets you move the checks into the types.

### Only These Cases Are Possible

> **📖 Glossary** (the JavaScript used in this section)
> - **Object**: a way of packing a few related pieces of data together, for example a user with a name and a state.
> - **Field**: one entry of an object, written `name: value`.
> - **Boolean**: a type with only two values, `true` (yes) and `false` (no).
> - **`const`**: declares a name that cannot be made to point somewhere else afterwards. The name itself is fixed, but the object it points to can still be changed, for example by giving one of its entries a new value.
> - **`&&`**: read as "and". The result is `true` only when both sides are `true`.
> - **`console.log(…)`**: prints what is inside the brackets; the counterpart of Rust's `println!`.
> - **Variant**: one of the cases listed in an enum, for example `Active` of `Status`.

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

What the Rust code above does: `enum Status { … }` defines an enum with exactly three cases (variants):
`Active`, `Inactive` and `Banned`. `struct User` has only two fields, a name and a `status`: one field
where the JavaScript version had two loose booleans. `can_log_in` decides with a `match` on the status:
only `Active` returns `true`. `main` builds a banned user called `Ada`, so it prints
`Ada: can log in = false`. The commented-out `Status::Paused` at the end tries to build a fourth state,
"paused"; the enum does not have it, and the compiler refuses it with `E0599`. When you run this
yourself, the compiler also prints a warning, ``variants `Active` and `Inactive` are never
constructed``: this little program only ever builds the banned `Ada`. It is not an error: a real project
builds users in every state, and the warning goes away.

> **💡 Analogy**
> A fan's dial points at exactly one of three positions: off, low and high. With the dial on "low" it
> cannot be "high" at the same time, and there is no need for a note that checks "are two settings on at
> once?". With a few independent switches instead, a combination that should never exist — low and high
> pressed together — can happen.
>
> In program terms: the dial is the field `status`, whose type is the enum `Status`; the three positions
> are the three variants; the independent switches are the two loose booleans of the JavaScript version
> (`isActive` and `isBanned`); and the check you no longer write is the `if` you would have written in
> JavaScript ("if active, and not banned") — with the dial, it is not needed.

The pattern is called **making invalid states unrepresentable**: "active and banned" is not a value
anybody can build, so the check you would have written is not needed and no test can forget it. And
`can_log_in` must handle every variant — leave one out and the program does not compile. `Option<T>`
and `Result<T, E>` are the same idea for "maybe nothing" and "it failed". So write a function's
signature first and ask whether a caller could pass something meaningless; if so, change the type
until the answer is no — an enum instead of a `String`, a `struct UserId(u32)` instead of a `u32`.

### Each State Carries Only the Data It Needs

The three variants of `Status` are only names. More often, each state carries data of its own: a parcel
that is on its way must have a tracking number, and one that has been delivered must have the name of
whoever signed for it. In JavaScript the easiest way is to put every field into the same object,
whatever the state is now.

```js
// JavaScript — one record holds every field, whatever the state is
const parcel = { state: "moving", tracking: null, signedBy: null };   // on its way, yet no tracking number
function describe(parcel) {
  if (parcel.state === "waiting") return "not shipped yet";
  if (parcel.state === "moving") return "on its way: " + parcel.tracking;
  return "signed by " + parcel.signedBy;
}
console.log(describe(parcel));   // on its way: null — no error, but a wrong sentence is handed out
```

Nothing goes wrong as far as JavaScript is concerned: no error is thrown, yet the sentence handed out
is wrong, because nothing ties `tracking` to the state. It is the same illness as the "active and
banned" user at the start of the chapter: a few fields, each on their own, add up to a combination
that should not exist.

```rust
// Rust — each variant carries only the data that state needs; a required field cannot be left out
enum Parcel {
    Waiting,                             // waiting to be collected: nothing to carry
    Moving { tracking: String },         // on its way: must carry a tracking number
    Delivered { signed_by: String },     // delivered: must carry whoever signed for it
}

fn describe(parcel: &Parcel) -> String {
    match parcel {
        Parcel::Waiting => String::from("not shipped yet"),
        Parcel::Moving { tracking } => format!("on its way: {tracking}"),
        Parcel::Delivered { signed_by } => format!("signed by {signed_by}"),
    }
}

fn main() {
    let parcels = [
        Parcel::Waiting,
        Parcel::Moving { tracking: String::from("SF123") },
        Parcel::Delivered { signed_by: String::from("Ada") },
    ];
    for parcel in &parcels {
        println!("{}", describe(parcel));   // not shipped yet, then on its way: SF123, then signed by Ada
    }
    // let broken = Parcel::Moving { };   // ❌ error[E0063]: missing field `tracking`
}
```

What the Rust code above does: the three variants of the enum `Parcel` each carry their own data:
`Waiting` (waiting to be collected) carries nothing; `Moving { tracking: String }` (on its way) must
carry a tracking number; `Delivered { signed_by: String }` (delivered) must carry the name of whoever
signed. `describe` branches with a `match`, and `Parcel::Moving { tracking }` matches the variant and,
at the same time, hands the tracking number inside it to the variable `tracking` (variants with data
were covered in Chapter 6). `main` builds three parcels and prints `not shipped yet`,
`on its way: SF123` and `signed by Ada` in turn. The commented-out `Parcel::Moving { }` at the end
tries to build a parcel that is on its way without a tracking number: the compiler reports `E0063`,
a missing field `tracking`.

What you save is the check you would otherwise write: "if it is on its way, is the tracking number
there?". The data has moved into the variants, and the question no longer exists. The other way round,
if you write this record as a struct — a `state` field plus two `Option<String>` fields — the problem
is back: a `Some` can still sit next to a state it does not belong to. That struct is what "an enum in
disguise" means in the section Three More in Brief below.

### An Opponent First, Then an Ally

> **📖 Glossary** (the new faces in this section)
> - **TypeScript**: a way of writing JavaScript with added type annotations. It adds a compile step that catches many errors before the program runs.
> - **esbuild and Babel**: two common tools in the JavaScript world. They translate code written in newer syntax into JavaScript that browsers can run. They only translate; they do not check types.

At first the compiler turns down most of what you write. First it is your **opponent**: you put a rule
into a type, and the compiler lists every place that breaks it; that list is the work. Then it is an
**ally**: the rule is checked again on every compile. Add a variant to `Status`, and every `match` that
forgets it stops compiling, with file names and line numbers
([Ch. 6.1 — Exhaustive Matching and Null Safety](ch06-1-exhaustive-matching-and-null-safety.md));
rename a field, and every use is an error until it is fixed. In JavaScript you search and hope. TypeScript
gives you a similar list, but its check is a separate tool that only reports: the JavaScript runs anyway,
and tools such as esbuild and Babel remove the types without checking them. In Rust the check is the compiler.

> **💡 Analogy**
> A teacher marks essays against a fixed set of criteria. When the first essay is handed in, the teacher
> lists every place that fails the criteria in red pen, and that list is what you have to work through.
> Once you have fixed them all, every essay you write from then on is marked against the same criteria
> again, and not one point is skipped.
>
> In program terms: the criteria are the rules you put into the types; the list in red pen is the
> compiler's error messages, with file names and line numbers; "marked again with every essay" means
> that every compile checks the rules afresh. JavaScript has no such teacher: you have to search
> sentence by sentence yourself.

***

## An Error-Handling Strategy

> **📖 Glossary** (the new faces in this section)
> - **Strategy**: the broad direction decided in advance. The direction of this section is one sentence long.
> - **Literal**: a value written directly in the code, such as `"8080"` or `10`.
> - **Argument**: a value handed to a program when it starts, or to a function when it is called.
> - **Default**: the value used automatically when none is given.
> - **Command-line tool**: a program you run by typing in a terminal.
> - **crate**: the unit a Rust library or program is packed up as; the counterpart of a JavaScript package. `clap` is a crate dedicated to handling command-line arguments (Chapter 2).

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

What the Rust code above does: `"8080".parse().unwrap()` turns the text `"8080"` into a `u16` (an
integer type). The text is written right there, so it can only fail to become a number if the program
is wrong, and `unwrap()` is fine. Next, `std::env::args().nth(1)` takes the first argument the program
was started with; when the user gives none, it is `None`. The commented-out line calls `unwrap()` on it
directly: started without an argument, the program stops right there. `unwrap_or_else` instead uses the
argument when there is one, and otherwise the default value that the small function behind it works
out, `"guest"`. So, started without an argument, the program prints `8080 guest`.

> **💡 Analogy**
> There is a parcel in a parcel locker. If you put it in yourself a moment ago, you know what is
> inside and can take it away without looking. If somebody else sent it, you cannot say what is inside
> without opening it and looking: it might be an empty box.
>
> In program terms: the parcel you put in yourself is a literal written down in the code (such as
> `"8080"`), or something you have already checked on the lines above; a parcel from somebody else is
> input from outside the program (an argument from the user, a file, the network); opening it and
> looking before you decide is returning a `Result` or giving a default value; saying what is inside
> without opening it is `unwrap()`; and the empty box is `None` or `Err`.

For input from outside there are three honest answers: return a `Result` and let the caller decide;
give a default with `unwrap_or`, `unwrap_or_else` or `unwrap_or_default`; or, in a small
command-line tool, end the program with a message that says what to do (`expect("usage: …")` does
that, and `clap` does it properly, Chapter 2). Where `unwrap()` is fine, `expect("…")` is better:
its message says why you believed the call was safe.

### Failure Is a Value, Not a Broken Normal Value

The three answers have one thing in common: the failure has to be something you can see first. That is
where JavaScript trips you up.

```js
// JavaScript — text that is not a number gives no error but a NaN, and it travels through every later calculation
function readAge(text) {
  return Number(text);         // Number("soon") is not an error but NaN: "not a number"
}
const age = readAge("soon");
console.log(age, age + 1, age > 0);   // NaN NaN false — nowhere does it stop
```

Nothing stops anywhere: `Number("soon")` is `NaN`, and `NaN` passes through every later calculation.
A `try` / `catch` does not help (Chapter 9): no error is thrown, so there is nothing to catch.

```rust
// Rust — failure is a value (Err): until you deal with it, you cannot get at the number inside
fn read_age(text: &str) -> Result<u8, String> {
    match text.parse::<u8>() {
        Ok(age) if age <= 120 => Ok(age),               // a guard: it also has to be a plausible age
        Ok(_) => Err(format!("{text} is not a possible age")),
        Err(_) => Err(format!("{text} is not a number")),
    }
}

fn main() {
    let age = read_age("soon");                         // a Result: there is no "number" in it yet
    // println!("{}", age + 1);                         // ❌ error[E0369]: cannot add `{integer}` to `Result<u8, String>`
    println!("{:?}", age);                              // Err("soon is not a number")
    println!("{}", read_age("soon").unwrap_or(18));     // 18 — the second answer: a default value
    println!("{}", read_age("12").unwrap_or(18));       // 12 — on success, the default is not needed
}
```

What the Rust code above does: `read_age` returns `Result<u8, String>`; whether it can fail is written
plainly in the signature. This is the first answer: hand the failure back and let the caller decide.
It first turns the text into a number with `parse::<u8>()`, and returns `Err` when that fails; the
guard `if age <= 120` adds one more rule: even when the text parses, it has to be a plausible age. In
`main`, `read_age("soon")` hands back the whole `Result`, and the commented-out line tries to add 1 to
it directly; the compiler reports `E0369`: you cannot add 1 to a `Result`. The caller has to choose a
path first. `println!("{:?}", age)` prints the whole result: `Err("soon is not a number")`.
`read_age("soon").unwrap_or(18)` is the second answer, a default value, so it prints `18`; on success
the default is not needed, and `read_age("12")` gives `12`.

That is exactly what the strategy means: **expected failures are values**. A user typing text that is
not a number is something you saw coming, so it is an ordinary value, `Err(…)`, which can be
inspected, returned and swapped for a default just like `Ok(12)`. It is not a bad value hiding among
the normal ones, as `NaN` is, and it is not a crash. The third answer is to end the program and leave
a message; one way to write it is to let `main` return a `Result` too: when an `Err` reaches it, it
prints `Error: …` and exits with code 1 (the exit code is the number a program hands to the system
when it ends: 0 means all is well, any other number means something went wrong). The program in the
next section is written that way.

### Libraries Use `thiserror`, Applications Use `anyhow`

> **📖 Glossary** (the JavaScript used in this section)
> - **class and `extends`**: the JavaScript way of packing data and functions together. `class MissingFieldError extends Error {}` defines a new class that comes after `Error` (JavaScript's own error class), so it is an error too.
> - **`throw`**: throws an exception. Execution jumps out right here, to the place set up to catch it.
> - **`try` / `catch`**: `try` holds the code that may go wrong; `catch` receives the error that was thrown.
> - **`instanceof`**: asks "was this thing made by a certain class?"; the answer is `true` or `false`.
> - **`in`**: `field in config` asks "does the object `config` have an entry called `field`?".
> - **Template literal**: a piece of text wrapped in backticks; the `${…}` places are filled in with the values of variables.
> - **Context**: what you were doing when the error happened, for example "reading the configuration". anyhow's `.context("…")` adds that sentence to the error.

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

What the Rust code above does: `enum ConfigError` is the library half. `#[derive(Error)]` is what
thiserror provides; it makes `ConfigError` a proper error type, with one variant per way to fail,
`Missing` (the entry is missing) and `NotANumber` (the entry is not a number), and `#[error("…")]`
gives each variant its message. The function `read_number` returns `Result<u16, ConfigError>`: when
`config.get(field)` does not find the entry, `ok_or(...)` turns the `None` into the `Missing` error and
`?` hands it back at once; when the entry is found but `parse()` fails, `map_err` turns the error into
`NotANumber`. `main` is the application half: it returns `anyhow::Result<()>` and calls `read_number`
with `.context("reading the configuration")` attached. In the configuration, `port` is `"8080"`, which
reads fine, and `timeout` is `"soon"`, which is not a number.

Running it prints `port 8080`, then `Error: reading the configuration`, `Caused by:` and
`the field timeout is not a number`, and exits with code 1. The library says exactly what can go
wrong: a caller matches on the variants — the `instanceof` test of the JavaScript version, except
that the compiler refuses a `match` that forgets one. The application says what it was doing:
`.context("…")` wraps an error without losing its cause. Never return `anyhow::Result` from a
library: it forces the `anyhow` crate on every caller and takes away the variants to match on
([Ch. 9.1 — Crate-Level Error Types and Result Aliases](ch09-1-crate-level-error-types-and-result-alias.md)).

> **💡 Analogy**
> The returns desk of a department store hands customers slips printed with sorted reasons: "wrong
> size", "faulty", "wrong item sent". One glance at the reason tells the customer what to do next.
> Behind the desk there is the store's own notebook, where everything is written down in one book, for
> the store's eyes only; nobody needs it sorted by reason.
>
> In program terms: the desk is the library, the slips are the error type it writes with thiserror,
> `ConfigError`, and the customers are the code that calls it, which can react differently to each
> variant; the notebook is the `anyhow::Error` the application keeps for itself, recording only what it
> was doing at the time (`.context("…")`) and the cause.

***

## Habits to Leave Behind

Seven habits travel with you from JavaScript, and most of them compile in Rust without a word, which
is what makes them hard to notice.

### Cloning Everywhere

> **📖 Glossary** (the JavaScript used in this section)
> - **Array**: a list of values in order, for example `["apple", "bread"]`.
> - **`.push(…)`**: adds an item to the end of an array.
> - **`.length`**: how many items an array has.
> - **Reference**: a signpost that says "the thing is over there"; it is not the thing itself. In JavaScript, handing an array to another variable hands over that signpost.
> - **`clone()`**: in Rust, makes a separate copy of a value.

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
    let text = receipt(&cart);                 // ✅ borrows the list; `cart` is still yours
    println!("{text} | {} items", cart.len());  // apple, bread | 2 items
}
```

What the Rust code above does: the parameter of `receipt` is `&[String]`, a reference to a slice (a
borrowed view of "a run of values", Chapter 7), which means "let me borrow the list to look at". It uses
`join(", ")` to join the items with commas into a new piece of text and hands that back; the list
itself is not copied. In `main`, the commented-out line first copies the whole list with `clone()`
and then passes it in. It compiles, but it copies everything for nothing. The line that is not
commented out simply writes `&cart`: the list is only borrowed, `cart` is still yours, so you can go on to
print `cart.len()`, which is 2.

> **💡 Analogy**
> Your desk neighbour wants to look at one word in your dictionary. There is no need to photocopy the
> whole dictionary (that costs paper and time, and leaves you with a copy that is soon useless); a
> "let me borrow it" is enough. Of course, if they want to make their own marks in the book, they do
> need a copy of their own.
>
> In program terms: the dictionary is `cart`; "let me borrow it" is passing the reference `&cart`; the
> photocopy is `clone()`; wanting to make your own marks is the case where the function must keep a
> copy of its own.

Write the call without `clone()` first. When the compiler answers `error[E0382]` — a value used after
it was moved — it is asking whether the function must keep the value. If it only reads, change the
parameter to a reference. If it must keep it, pass the value and let it move. Reach for `clone()`
only when the caller needs the value again *and* the function needs its own copy.

### Passing `String` Where `&str` Would Do

In JavaScript a string is just a string; in Rust somebody owns it. The rule is short. A function that
only reads takes `&str`; a caller lets the function borrow its `String` by writing `&text`. A function that builds new
text returns `String`; a struct that must keep text owns a `String`; fixed text is a `&'static str`
literal. `fn shout(text: String)` compiles, but it makes every caller give up a whole `String`, and
Clippy's `ptr_arg` warns about `&String` and `&Vec` parameters where `&str` or `&[T]` would do.

### Index Loops, and Ignoring Clippy

> **📖 Glossary** (the new faces in this section)
> - **Clippy**: the code-checking tool (a linter) that comes with Rust. It looks for code that is not idiomatic and warns about it, but the program still compiles and runs.
> - **Slice**: a borrowed view of "a run of values", written `&[T]` (`T` is any type). Chapter 7 covered slices.
> - **Index**: the number of an element in an array, counting from 0.
> - **Iterator**: a conveyor belt that hands out one element at a time until there are none left. Chapter 12 covers iterators.
> - **`tsc`**: the TypeScript compiler; it reports type errors.
> - **CI (continuous integration)**: the setup in which a server compiles and tests the code automatically every time code is handed in.
> - **git**: a tool that records the history of changes to code. A project made with `cargo new` is a git repository by default; to "commit" is to record the current changes in that history.

`cargo build` accepts the next program and it runs. Clippy, the linter that comes with Rust, has a
remark on each of the four marked lines — and the second function is the same thing without them.

```rust
// Rust — the first function compiles and runs; Clippy objects to the four marked lines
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

What the Rust code above does: the first `total` function walks the prices one index at a time with
`for i in 0..cart.len()` (`0..cart.len()` is the run of indexes from 0 to "length minus 1") and adds
up the ones below 50; when `active` is true it returns the sum, otherwise 0. `main` calls it with
`active` as `true`; 30 and 45 are below 50, so it prints `75`. `total_clean` does the same thing: the
parameter is a slice, an iterator chain replaces the loop (`filter` keeps only the prices below 50,
`sum` adds them up), and a final `if` expression replaces `return`; the call has `active` as `false`,
so it prints `0`.

Clippy's four warnings: *the loop variable `i` is only used to index `cart`*, *equality checks against
true are unnecessary*, *unneeded `return` statement*, and *writing `&Vec` instead of `&[_]` involves
a new object where a slice will do*. Clippy's wording differs a little between versions, and which
warnings come, and in what order, may differ too: trust what is on your own screen. The index loop is
a habit of its own: an iterator chain uses the same `map` and `filter` you use on arrays in
JavaScript, with no index to go out of bounds
([Ch. 12 — Closures and Iterators](ch12-closures-and-iterators.md)). Treat Clippy warnings as you
treat errors from `tsc`: fix them before you move on. `cargo clippy --fix` applies only the
suggestions that need no editing (`== true` and the last `return` here) and leaves the rest; since it
edits files, it refuses to run unless the package sits in a clean git working copy — commit first, or
pass `--allow-dirty`; when the project is not in a git repository at all, pass `--allow-no-vcs`
instead. Many projects run `cargo clippy -- -D warnings` in CI so that a warning fails the build
([Ch. 16.2 — Rust Tooling for JavaScript Developers](ch16-2-rust-tooling-ecosystem.md)).

> **💡 Analogy**
> When an essay is handed in, the gatekeeper only checks that it arrived on time; the teacher circles
> the sentences that are "wordy", "repeated" or "not by the rules". Some typos the teacher corrects for
> you; some bad sentences can only be circled, for you to rewrite. And the class rules can go further:
> "one circle, and it does not count as handed in".
>
> In program terms: the gatekeeper is `cargo build`, which only cares whether the program compiles and
> runs; the teacher is Clippy's warnings; the typos the teacher corrects for you are the suggestions
> `cargo clippy --fix` applies; the sentences circled for you to fix yourself are the suggestions it
> leaves; and "one circle means not handed in" is `cargo clippy -- -D warnings` in CI.

### Three More in Brief

> **📖 Glossary** (the new faces in this paragraph)
> - **Borrow checker**: the part of the compiler that checks the borrowing rules: at any one moment, either many people borrow read-only, or exactly one person borrows to write. Chapter 7 covered these two rules.
> - **`Rc` and `RefCell`**: two smart pointers (boxes with extra management built in). `Rc` lets several people share one thing; `RefCell` moves the check of the borrowing rules from compile time to when the program runs. Chapter 7.1 covered them.
> - **Field and method**: each entry of a struct is a field; a function written inside `impl` is a method. Chapter 5 covered this.
> - **Trait** (a list of abilities): it says what a type can do. When a type implements a trait, it can do the things on the list. Chapter 10 covered traits.
> - **Base class**: the class that `extends` inherits from — the "parent class".

- **Fighting the borrow checker.** When a borrow error appears, do not just add `clone()`, `Rc` or
  `RefCell` until it goes away: `RefCell` moves the same check to run time, where a violation
  panics, and the design that caused the problem stays. The compiler is asking who may change a
  value, and for how long; the section Name the Steps, Then Shrink the Borrow further down shows
  the moves that answer it.
- **One giant struct.** The class that holds the whole application becomes a struct with thirty
  fields and thirty methods. Split it by concept — one small `struct` and `impl` per concept — and
  let a function take the part it needs (an `&Address`), not the whole (`&Customer`). Fields that
  are `Option` because they matter in only some states are an enum in disguise; see the first section.
- **Copying class inheritance.** There is no `extends`. An `Admin` owns a `User`
  (`struct Admin { user: User }`), and when several types must go through one function, a trait
  does what the base class did ([Ch. 10 — Traits and Generics](ch10-traits-and-generics.md));
  [Ch. 15 — Migration Patterns and Case Studies](ch15-migration-patterns-and-case-studies.md)
  shows a class with `extends` rewritten as a trait.

> **💡 Analogy**
> The first is like the rule in a library's reading room: while somebody else is borrowing a
> directory of yours to read it, you cannot tear out one of its pages and swap it at the same time.
> Rather than find a way to swap it quietly — nobody stops you at the door, but inside somebody is
> watching, and the moment you reach for a page you are shown out — or photocopy the whole book, think
> it over: how long does the reader really need it? Could you copy just the page they want and hand
> them that? The second is like a school bag stuffed with the books of every subject, the stationery
> and a water bottle: finding an eraser takes ages; with a small pouch per subject, you take only the
> maths pouch for maths homework. The third is like the role of "administrator": an administrator is
> not another kind of person, only an ordinary user with an extra admin badge; who may enter the
> computer room depends not on "whose child you are" but on whether the box on your "can operate a
> computer" certificate is ticked.
>
> In program terms: the directory is the borrowed value, tearing out and swapping a page is wanting to
> borrow it for writing at the same time, photocopying the whole book is `clone()`, and `RefCell` moves
> "the check at the door" into the room, where somebody watches on the spot and calls a halt on a
> violation (the program panics); the big school bag is the giant struct that holds the whole
> application, the small pouches are the small `struct`s it is split into by concept, and taking only
> one pouch is letting a function take a part such as `&Address` rather than the whole `&Customer`; the
> ordinary user is `User`, and the extra admin badge is the `struct Admin { user: User }` wrapped
> around it; the "can operate a computer" certificate is a trait (a list of abilities), and the "who
> are you related to" approach of `extends` is replaced in Rust by "what can you do".

***

## When the Compiler Says No

> **📖 Glossary** (the new faces in this section)
> - **Error message**: what the compiler prints when it rejects your code; it contains the error code, the place that went wrong, and often a suggestion.
> - **Fix**: changing the place the error message points at so that it is right.
> - **`HashMap`**: Rust's "dictionary", a table you look up by key: give a key, get a value, like a JavaScript object with names as keys. Chapter 5 covered it.

The compiler will refuse your code several times a day, for as long as you write Rust; each refusal
is a bug that will not reach a user. What matters is how fast you get from the message to the fix.

### Read the Error Code

> **📖 Glossary** (the JavaScript used in this section)
> - **Adding an entry to an object**: writing `scores.linus = 30` gives the object `scores` an entry `linus`.
> - **Reading an entry of an object**: writing `scores.ada` gives the value of the `ada` entry.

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

What the Rust code above does: `scores.get("ada")` hands out a borrowed value; after `unwrap()`, `ada`
has the type `&i32`, and it is still tied to `scores` (a borrow). If the three commented-out lines
were switched on: while you still hold that borrow, you call `insert` (add an entry to the
collection), which amounts to borrowing `scores` for writing, and the compiler refuses. Switched on,
this is the whole message (the comment at the end of each line is not copied):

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

You do not need to read the whole message; look only at the markers. The first line is the headline:
`error[E0502]` at the start is the error code, and
`cannot borrow … as mutable because it is also borrowed as immutable` after it says "you cannot borrow
`scores` for writing, because it is already borrowed for reading". The arrow on the next line,
`--> src/main.rs:7:5`, points at the place where it went wrong: line 7, column 5 (paste the whole code
block above, first comment line included, into `src/main.rs` and the line numbers line up exactly).
Paths in this chapter are written the way macOS and Linux print them; on Windows you get
`src\main.rs`, only the direction of the slashes differs. `------` points at the first borrow, `^^^^`
at the borrow that conflicts with it, and `---` at the later use of the borrow.

> **💡 Analogy**
> A medical check-up report. The first line is the conclusion and its number; the underlines and
> arrows are the places circled in the report — where the problem started and what was affected later;
> the "advice" column is the doctor's next step. And when you do not understand the number, you can
> look the number up in the reference manual.
>
> In program terms: the report is the compiler's error message; the conclusion is the first line,
> `error[E0502]: …`; the circled places are the lines with `---` and `^^^`; the doctor's advice is the
> `help:` line; the manual is what `rustc --explain E0502` prints.

Read it in three steps. **The first line** is the headline and the code. The code is an index into a
manual: `rustc --explain E0502` (or `E0382`, the other error you will see daily) prints the rule, a
wrong example and the ways out; the same pages are at https://doc.rust-lang.org/error_codes/error-index.html.
`E0382` is a value used after it was moved, `E0502` two borrows that conflict, `E0599` a method or
variant that does not exist, `E0308` two types that do not match. **The lines with `---` and `^^^`**
are the places: the first borrow, the borrow that conflicts with it, and the later use that keeps the
first one alive. **A `help:` line**, when there is one, is the compiler's suggestion, often the fix.

### Name the Steps, Then Shrink the Borrow

> **💡 Analogy**
> Solving a long arithmetic problem, if it all sits crammed into one line and goes wrong, it is hard to
> tell which step is at fault. Write each step on a line of its own, labelled "this is the unit price"
> and "this is the quantity" beside it, and a wrong step stands out at a glance.
>
> In program terms: the long calculation crammed together is a long expression; a line on its own is a
> `let`; the "unit price" and "quantity" written beside it are variable names; the units written down
> are type annotations, such as `: u16`.

A long expression is hard to argue with: the compiler can only point at a column inside it. Split it
into `let` lines and every step gets a name, a line of its own, and — if you write it — a type.

```rust
// Rust — parse() can produce many number types, so something has to say which one
use std::collections::HashMap;

fn main() {
    let config = HashMap::from([("port", "8080")]);
    // let port = config.get("port").unwrap().parse().unwrap();   // ❌ error[E0284]: type annotations needed
    let text = config.get("port").copied().unwrap();   // &str
    let port: u16 = text.parse().unwrap();             // ✅ one step per line, each with a type
    println!("{}", port + 1);                          // 8081
}
```

What the Rust code above does: the commented-out line does three things in one go: it takes `"8080"`
out of the configuration, calls `unwrap()`, and turns the text into a number with `parse()`; the
compiler will not take it. Split up, the `text` line takes out the text (its type is `&str`), and the
`port` line writes `: u16` on its own, saying which kind of number to make, so the program prints
`8081`.

The compiler marks `.parse()` inside the chain and asks for a type: the error code is `E0284`, which
means type annotations are needed — it wants a type. After the split the question lands on a short
line, and the answer is the annotation `: u16` — or the turbofish `text.parse::<u16>()` from Chapter 12
(the turbofish is the `::<Type>` spelling: "use `u16` here"). The same split helps with borrow errors:
a `let` whose type is `Option<&User>` shows which variable keeps a borrow alive, and a step can only
be moved to where it belongs once it has a line of its own.

`E0502` then means a borrow lives longer than it needs to, and four moves fix nearly every case.
**End it earlier**: copy the small value out with `copied()`, `clone()` or `to_string()`, as `ada`
does above. **Keep an index** instead of a reference into a collection. **Return owned data** — a
`String`, not a `&str` — so that the borrow ends at `return`. **Make a list first**: collect what you
need to change, then change the collection, as `Object.keys` does in JavaScript. When none of them
fits, surround the code with a pair of braces `{ … }` to make a block: every borrow declared inside
the block ends at the closing brace.

> **💡 Analogy**
> You have borrowed a thick directory from the library, and your finger stays on the page for
> "Lovelace"; the librarian cannot insert a new page and renumber while you do. There are four ways
> out: copy the few lines you need onto a note and give the book back; remember "page 57" and turn to
> it again when you need it; copy a whole page and take it with you; or first list on paper all the
> pages that need changing, and once the book is returned, ask the librarian to make the changes from
> your list.
>
> In program terms: the directory is the borrowed collection (such as `scores`); the page you keep a
> finger on is the borrow; copying a few lines is getting a small value out with `copied()`, `clone()`
> or `to_string()`; remembering the page number is using an index instead of a reference; copying a
> whole page to take along is returning a `String` you own; making the list first and changing
> afterwards is the `Object.keys` approach of "collect first, then modify"; and the moment the book
> goes back is where the borrow ends.

### Common Mistakes

Two mistakes from this chapter are made by almost everybody once.

**Mistake 1: forgetting the `?`.** You call a function that returns a `Result` and leave out the `?`:

```rust,ignore
// Rust — ❌ this code does not compile: a ? is missing
fn read_port() -> Result<u16, String> {
    Err(String::from("the port setting is missing"))      // pretend this was read from a configuration file
}

fn main() -> Result<(), String> {
    let port = read_port();                               // the ? is missing here: port is the whole Result, not the port
    println!("listening on {port}");                      // the compiler only notices here
    Ok(())
}
```

What the Rust code above does: `read_port` hands back a `Result<u16, String>`, here an `Err`. The
line in `main` is missing the `?`, so `port` holds the whole `Result`, not the port. The compiler
does not stop on that line; it reports the error on the next line (paste the whole code block, first
comment line included, into `src/main.rs` and the line numbers line up exactly):

```text
error[E0277]: `Result<u16, String>` doesn't implement `std::fmt::Display`
 --> src/main.rs:8:28
  |
8 |     println!("listening on {port}");                      // the compiler only notices here
  |                            ^^^^^^ `Result<u16, String>` cannot be formatted with the default formatter
  |
  = help: the trait `std::fmt::Display` is not implemented for `Result<u16, String>`
  = note: in format strings you may be able to use `{:?}` (or `{:#?}` for pretty-print) instead
For more information about this error, try `rustc --explain E0277`.
```

Not one word of it mentions `?`. It talks about Display (turning a value into text for people to
read, Chapter 3): the type `Result<u16, String>` does not support this format, so it cannot go
straight into `{}`. The `note:` tells you to switch to `{:?}`; that really does compile, but what gets
printed is `listening on Err("the port setting is missing")` — the failure has still not been dealt
with. When you cannot see what to do next, go back to the first line and look for the type:
`Result<u16, String>`. You wanted a `u16`, but what you have is a `Result`, which means there is a
result somewhere that was not handled. What was missing is the `?`:

```rust
// Rust — with the ? added, the failure ends the way a failure should
fn read_port() -> Result<u16, String> {
    Err(String::from("the port setting is missing"))
}

fn main() -> Result<(), String> {
    let port = read_port()?;                              // Err: main returns at once with this error
    println!("listening on {port}");                      // this line is never reached
    Ok(())
}
```

What the Rust code above does: the `?` sees the `Err` and makes `main` return at once with that
error; the line `listening on …` is never reached. Rust prints the error to standard error (stderr,
Chapter 3) for `main`: `Error: "the port setting is missing"`, and the program exits with code 1.
That is what a failure should look like: it says why, and it leaves a trace.

**Mistake 2: comparing enums with `==`.** The state used to be a string, and a comparison such as
`status === "active"` is everyday JavaScript. In Rust:

```rust,ignore
// Rust — ❌ this code does not compile
enum Status { Active, Banned }

fn can_log_in(status: Status) -> bool {
    status == Status::Active        // ❌ error[E0369]: binary operation `==` cannot be applied to type `Status`
}

fn main() {
    println!("{}", can_log_in(Status::Active));
}
```

Why it is wrong: `Status` is a type you defined yourself, and by nature it does not know how to
compare; to use `==`, you first have to say how two `Status` values count as equal. The `help:` line
at the end of the error is the fix: add `#[derive(PartialEq)]` above `enum Status`, and the compiler
writes `==` for the enum (Chapter 6 covered this). Think one step further: why do you want to
compare? Most of the time you want to "do different things depending on the state", and then a
`match` is what to write; the `can_log_in` at the start of this chapter is the fixed version. `match`
has one more advantage: add a variant to `Status` later, and it stops compiling, to remind you to
catch up; `==` does not.

### Going Deeper

> **💡 Analogy**
> The entrance of an amusement park does one thing: it measures height once. Anyone 140 cm or taller
> gets a red wristband, anyone shorter gets a yellow one. The staff of every ride inside only look at
> the colour of the wristband; nobody gets a ruler out again. If every ride measured for itself, it
> would not only be slow: as soon as one ride forgot to measure, someone too small would get in.
>
> In program terms: the entrance is the one place in the program that touches raw data, such as the
> function that receives user input; measuring the height is the check; the wristband is the type you
> get after the check, `Ticket`, and red and yellow are its two variants; the staff who only look at
> the wristband are all the other functions — their parameter is that type, so none of them has to
> check again.

So far the examples have all been about "building values that cannot go wrong". One step deeper: where
does the check itself live? In JavaScript a check has no fixed home; the common style is that every
function checks again for itself.

```js
// JavaScript — nothing promises that what comes in is a "checked height", so every function checks again
function canRide(height) {
  if (typeof height !== "number") return false;      // not sure: first confirm that it is a number
  return height >= 140;
}
function price(height) {
  if (typeof height !== "number" || height < 0) return null;   // check again: the last check does not count
  return canRide(height) ? 50 : 20;
}
console.log(price("150"), price(-3), price(150));    // null null 50
```

The three calls return `null`, `null` and `50`: the text `"150"` and the negative `-3` are both
stopped, by two separate checks in two functions.

```rust
// Rust — check once at the door and put the result into a type; the functions behind only take that type
enum Ticket { Tall, Short }                  // only two wristbands: a third cannot be built

fn check(height: u32) -> Result<Ticket, String> {      // the door: the only place that has to check
    if height > 250 {
        Err(format!("{height} cm is not a real height"))
    } else if height >= 140 {
        Ok(Ticket::Tall)
    } else {
        Ok(Ticket::Short)
    }
}

fn price(ticket: Ticket) -> u32 {            // inside: it takes a Ticket, so the height is not checked again
    match ticket {
        Ticket::Tall => 50,
        Ticket::Short => 20,
    }
}

fn main() {
    for height in [150, 120, 300] {
        match check(height) {
            Ok(ticket) => println!("{height} cm: {} dollars", price(ticket)),   // 150 cm: 50 dollars, then 120 cm: 20 dollars
            Err(message) => println!("{message}"),                           // 300 cm is not a real height
        }
    }
    // price(150);   // ❌ error[E0308]: mismatched types
}
```

What the Rust code above does: `check` is the door. It takes a raw height as a `u32` and hands back
`Result<Ticket, String>`: for a height above 250 cm, an `Err` with the message `300 cm is not a real
height`; for 140 or more, `Ticket::Tall` (the red wristband); below that, `Ticket::Short` (the yellow
wristband). `price` is a ride inside: its parameter is a `Ticket`, not a number, so the function has
not one line of checking; it only sets a price by variant. `main` tries 150, 120 and 300, and prints
`150 cm: 50 dollars`, `120 cm: 20 dollars` and `300 cm is not a real height` in turn. The commented-out
`price(150)` at the end tries to skip the door and put a number straight in; the compiler reports
`E0308`: it wants a `Ticket` and an integer arrived.

Compared with the JavaScript version, the checks have gone from two places to one, and that one
place has moved to the very front. "Is it a number?" and "is it negative?" have disappeared
altogether: the parameter of `check` is a `u32`, so text and negative numbers cannot get in at all —
that is a check the type does for you. Only a rule the type cannot express (is the height plausible)
is written in the function, and on failure it returns `Err`. This is a pattern you can copy: ask
"where does the raw data come in", write one checking function there, put every check inside it and
let it return a result type; the functions behind it only take that type. The `Parcel` from an
earlier example and the `Ticket` here are both like a "checked already" voucher: with it in hand,
there is no need to check again. When the type wraps a number with rules (an id must be above 0, a
score must go from 0 to 100), write it with `TryFrom` as in Chapter 11, and return `Err` when the
conversion fails.

The pattern has a cost too: one more type to define, one more function to write. In a small script
that runs once, giving every value a type does not pay. Before you start, ask one question: if this
value goes wrong, will it travel far and be hard to trace? If yes, give it a type; if not, a plain
`u32` will do.

> 📌 **See also**: [Ch. 7 — Ownership and Borrowing](ch07-ownership-and-borrowing.md) explains the moves
> and borrows behind `E0382` and `E0502`; [Ch. 9 — Error Handling](ch09-error-handling.md) covers
> `Result`, `?` and panics in full; [Ch. 12 — Closures and Iterators](ch12-closures-and-iterators.md)
> has the table of array methods and their Rust counterparts.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Rewrite a Translation</strong> (click to expand)</summary>

**Challenge**: Rewrite a line-by-line translation of a JavaScript program. It compiles:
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

What the Rust code above does: the state of `User` is no longer a boolean but the enum `Status`.
`label` only borrows `&User` and uses a `match` to build a sentence by state as its result; there is
no `clone()` and no `return`, and `main` simply writes `label(&user)`. `Ada` is `Active`, so it
prints `Ada is active`.

**Key takeaway**: the type carries the state and the function borrows instead of copying — a boolean
instead of an enum, `clone()`, a by-value parameter and an early `return`, four habits gone at once.
The compiler may add one warning: ``variant `Banned` is never constructed``. This exercise only
builds active users, so that reminder appears; it is not an error.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Types Instead of Boolean Parameters</strong> (click to expand)</summary>

**Challenge**: The program below takes two booleans as parameters. At the call site,
`ship("Wuhan", true, false)` tells nobody what that `true` means, and nothing warns you when the two
arguments are swapped. Replace the booleans with types.

```rust
// Rust — it works, but the true and false at the call site tell nobody what they mean
fn ship(city: &str, express: bool, insured: bool) -> String {
    let mut plan = String::from("ship to ");
    plan.push_str(city);
    if express {
        plan.push_str(" by express");
    } else {
        plan.push_str(" by truck");
    }
    if insured {
        plan.push_str(", insured");
    }
    plan
}

fn main() {
    println!("{}", ship("Wuhan", true, false));   // ship to Wuhan by express
    println!("{}", ship("Xi'an", false, true));   // ship to Xi'an by truck, insured
}
```

1. Define two enums: `Speed` (how it travels), with the variants `Truck` and `Express`; and `Cover`
   (insured or not), with the variants `Plain` (not insured) and `Insured`.
2. Replace the two boolean parameters of `ship` with these two types. Inside the function, use
   `match` to decide which sentence to build; do not use `==`.
3. Rewrite the two calls in `main` so that what is printed is exactly what it was.
4. Add one more variant to `Speed`, `Ship` (by ship). Leave the `match` alone and compile once, to
   see where the error points; then add `by ship` and print the result for delivery by ship.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — types instead of boolean parameters: readable at the call site, and impossible to swap
enum Speed { Truck, Express, Ship }
enum Cover { Plain, Insured }

fn ship(city: &str, speed: Speed, cover: Cover) -> String {
    let how = match speed {
        Speed::Truck => "by truck",
        Speed::Express => "by express",
        Speed::Ship => "by ship",
    };
    match cover {
        Cover::Plain => format!("ship to {city} {how}"),
        Cover::Insured => format!("ship to {city} {how}, insured"),
    }
}

fn main() {
    println!("{}", ship("Wuhan", Speed::Express, Cover::Plain));     // ship to Wuhan by express
    println!("{}", ship("Xi'an", Speed::Truck, Cover::Insured));      // ship to Xi'an by truck, insured
    println!("{}", ship("Chongqing", Speed::Ship, Cover::Insured));   // ship to Chongqing by ship, insured
}
```

What the Rust code above does: the parameters of `ship` are now `Speed` and `Cover`. The first
`match` turns the way of travelling into a sentence and hands it to the variable `how`; the second
`match` builds the complete sentence depending on whether it is insured. The call sites now read
plainly: `Speed::Express` is express delivery and `Cover::Plain` is not insured. The first two lines
print exactly what they did before; the third is the new delivery by ship.

**Key takeaway**: a boolean parameter only says `true` or `false`, and a reader has to look up the
function's definition to know what it asks; an enum parameter writes the answer in its name. Two
independent booleans become two enums. The place the compiler points you to in step 4 is the
"opponent first, then an ally" of this chapter: it keeps track of every case for you.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Design an Error Type for a Function That Parses Scores</strong> (click to expand)</summary>

**Challenge**: Write a function that parses a score, `fn parse_score(text: &str) -> Result<u8, ScoreError>`,
and use an error type of your own to keep the two kinds of failure apart. Run `cargo add thiserror`
first.

1. Define `ScoreError` with thiserror, with two variants: `NotANumber`, with the message
   `not a number`, and `TooLarge(u8)`, with the message `{0} is more than 100`.
2. `parse_score` turns the text into a `u8`: when it is not a number, return `NotANumber`; when it
   is a number above 100, return `TooLarge` with that number; otherwise return `Ok`.
3. `main` returns `Result<(), ScoreError>`. Call `parse_score` once each with `"85"`, `"130"` and
   `"abc"`: on success print `score` and the score; `TooLarge` is the only failure to handle — print
   a reminder, then count it as full marks and print `score 100`; any other failure is passed on
   unchanged with `return Err(error)`.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — an error type of your own: handle one kind of failure, pass on the rest
use thiserror::Error;

#[derive(Debug, Error)]
enum ScoreError {
    #[error("not a number")]
    NotANumber,
    #[error("{0} is more than 100")]
    TooLarge(u8),
}

fn parse_score(text: &str) -> Result<u8, ScoreError> {
    match text.parse::<u8>() {
        Ok(score) if score <= 100 => Ok(score),          // a guard: the score must go from 0 to 100
        Ok(score) => Err(ScoreError::TooLarge(score)),
        Err(_) => Err(ScoreError::NotANumber),
    }
}

fn main() -> Result<(), ScoreError> {
    for text in ["85", "130", "abc"] {
        let score = match parse_score(text) {
            Ok(score) => score,                          // success: use this score
            Err(ScoreError::TooLarge(value)) => {        // handle only this one: too large counts as full marks
                println!("{value} is more than 100, using 100");
                100
            }
            Err(error) => return Err(error),             // any other failure: pass it on unchanged
        };
        println!("score {score}");                       // score 85 first, score 100 last
    }
    Ok(())
}
```

What the Rust code above does: `#[derive(Debug, Error)]` and the two `#[error("…")]` let thiserror
write the messages of the two failures for `ScoreError`. `parse_score` branches three ways with a
`match` that has a guard. In `main`, `Ok(score) => score` simply takes out the score;
`Err(ScoreError::TooLarge(value)) => { … }` catches only this one failure, prints a reminder, and
gives `100` as the value of this `match`; the last arm, `Err(error) => return Err(error)`, passes
every other failure on unchanged. So it prints `score 85`, `130 is more than 100, using 100` and
`score 100` in turn, and when `"abc"` comes round it leaves the loop with the error.

The last line, `Error: NotANumber`, is not printed by you: when `main` returns an `Err`, Rust
prints it to standard error for you, in the `Debug` format (the form for programmers, Chapter 3), so
what you see is the name of the variant, not the sentence from `#[error("…")]`. The program exits
with code 1.

**Key takeaway**: an error type lists the ways things can fail as variants, so a caller can handle
only the one it can do something about and pass on the rest with `return Err(error)`. No failure is
swallowed silently — the exact opposite of an empty `catch`, as in `try { … } catch {}`.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Fix Three Clippy Warnings</strong> (click to expand)</summary>

**Challenge**: Paste the program below into the `src/main.rs` of a new project. `cargo run` is
perfectly fine and prints the three lines `12 not allowed`, `15 welcome` and `18 welcome`;
`cargo clippy` has three remarks: `comparison to empty slice` (comparing with an empty string),
``this `if` statement can be collapsed`` (the two `if`s can be merged into one) and
``useless use of `vec!` `` (`vec!` is not needed here). Clippy's wording differs a little between
versions, so the sentences you see may differ by a few words from these, and the count may differ
too: trust what is on your own screen. Fix all of them, and keep what is printed the same.

```rust
// Rust — it compiles and runs; Clippy has three remarks about it
fn verdict(age: u8, name: &str, has_ticket: bool) -> String {
    let mut result = String::from("not allowed");
    if age >= 13 {
        if has_ticket {
            result = String::from("welcome");
        }
    }
    if name == "" {
        result = String::from("no name");
    }
    result
}

fn main() {
    let ages = vec![12, 15, 18];
    for age in ages.iter() {
        println!("{} {}", age, verdict(*age, "Ada", true));
    }
}
```

1. Run `cargo clippy` and, using the place each warning gives (file name and line number) and its
   `help:`, find the line it refers to.
2. Fix all three as suggested, until `cargo clippy` no longer prints a single warning.
3. Run `cargo run` again and check that it still prints the same three lines.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — all three remarks fixed: what is printed is exactly what it was
fn verdict(age: u8, name: &str, has_ticket: bool) -> String {
    let mut result = String::from("not allowed");
    if age >= 13 && has_ticket {                            // the two ifs merged into one
        result = String::from("welcome");
    }
    if name.is_empty() {                                    // ask directly: is it empty?
        result = String::from("no name");
    }
    result
}

fn main() {
    let ages = [12, 15, 18];                                // only read once from start to end: an array is enough
    for age in ages.iter() {
        println!("{} {}", age, verdict(*age, "Ada", true));   // 12 not allowed, then 15 welcome, then 18 welcome
    }
}
```

**Key takeaway**: Clippy's warnings are not errors, but every one of them says "you wrote more than
you need". Fix them by the place and the `help:`, then run `cargo clippy` and `cargo run` once more:
the first confirms that no warning is left, the second that what the program does has not changed.

</details>
</details>

***
