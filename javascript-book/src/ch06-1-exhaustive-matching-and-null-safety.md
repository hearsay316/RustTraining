## Exhaustive Matching and Null Safety

> **What you'll learn:** why a `match` that forgets an enum variant does not compile (`E0004`) and why a `_` arm
> switches that check off; how `Option<T>` takes the place of `null` and `undefined`; the combinators `and_then`,
> `filter`, `map_or`, `zip` and `unwrap_or`; and how `?` returns `None` for you inside a function that returns an `Option`.
>
> **Difficulty:** 🟡 Intermediate

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Exhaustive matching**: when you write a `match`, you list every case of an enum and leave none out.
>   Rust's compiler checks that for you, and refuses to compile if a case is missing.
> - **Null safety**: the program cannot crash halfway through because "there was no value here after all".
>   Rust has no `null`; "there may be no value" is written right into the type.
> - **Enum**: a box with a fixed set of choices: a value is exactly one of the listed cases. Each listed case
>   is called a **variant**, for example `Active` or `Banned`.
> - **`match` and arm**: `match` is Rust's "case by case" statement. Each "case => result" line inside it is
>   called an arm.
> - **`_`**: a catch-all pattern that means "every other case lands here".
> - **`Option<T>`**: a box that may hold something, or nothing. When there is something it is written
>   `Some(value)`; when there is nothing, `None`.
> - **`null` / `undefined`**: the two special values JavaScript uses to say "there is no value here".
> - **Combinator**: one of the small tools that come with an `Option`, such as `map`, `and_then` and
>   `filter`; they can be strung together one after another.
> - **`?`**: a symbol written after an `Option`. If the box is empty, it makes the function return `None` for
>   you at once.
> - **Compiler**: the program that translates the code you write into instructions a computer can
>   execute. Rust's compiler is strict: before translating, it checks whether the code breaks any rules.

Chapter 6 introduced enums, `match` and `Option`. This chapter looks closer at what they give you: a compiler
that refuses to let you forget a case, and a language without `null`, so `Cannot read properties of undefined` cannot happen.
That message is one of the most famous errors in JavaScript; it means "you tried to read something out of an
`undefined`". Later in this chapter you will see why it cannot happen in Rust.

> **💡 Analogy**
> A teacher holds a list with the names of the 4 students in a class. Your job is to call the roll: read out a
> name and say how that person is today. After 3 names you would like to leave, but the teacher will not let
> you: there is still one name on the list you have not called. Only when all 4 have been called does the
> teacher let you go. And whenever a new name is added to the list later, the teacher calls back everybody who
> has ever called the roll and has each of them catch up, one by one.
>
> In program terms: the list is the enum, and each name on it is a variant; every sentence spoken during the
> roll call is a `match` arm; the teacher who refuses to let you leave is the compiler.

### A `match` Must Cover Every Variant

> **📖 Glossary** (the TypeScript used in this section)
> - **TypeScript**: a way of writing JavaScript with type annotations added. You can give variables and
>   functions types, and a checker program then looks for mistakes for you before anything runs.
> - **`const` and functions**: `const` declares a variable, like Rust's `let`.
>   `function label(status: Status): string { … }` defines a function: it takes a parameter of type `Status`
>   and returns a string (`string`).
> - **Union type**: TypeScript's way of writing "one of these values and nothing else", for example
>   `"active" | "inactive" | "banned"`. It is very much like a Rust enum.
> - **`switch`, `case`, `default`**: `switch` is JavaScript's "case by case" statement, the counterpart of
>   Rust's `match`. It compares a value with the value after each `case`, from top to bottom, and runs that
>   block when they are equal; `default` is the fallback branch for "none of them matched", the counterpart
>   of Rust's `_`.
> - **`tsc`**: the TypeScript compiler, the name of that checker program.
> - **`never`**: a TypeScript type that "cannot hold any value".
> - **Reference**: a signpost that says "the thing is over there"; it is not the thing itself, and it is
>   written with `&`. Chapter 7 explains it in detail.

Suppose your product adds a new status. In TypeScript a `switch` can check that it handles every value, but only
if you add the `never` trick by hand:

```ts
// TypeScript — a switch checks itself only if you add the `never` trick
type Status = "active" | "inactive" | "banned";
function label(status: Status): string {
  switch (status) {
    case "active": return "Active";
    case "inactive": return "Inactive";
    case "banned": return "Banned";
    default: {
      const exhaustive: never = status;   // ✅ fine while every value has a case
      return exhaustive;                  // add "suspended" to the type and tsc rejects this line
    }
  }
}
```

Add `"suspended"` to the type without adding a `case`, and `tsc` stops on that line with
`error TS2322: Type '"suspended"' is not assignable to type 'never'`. Rust needs no trick:

```rust,ignore
// Rust — ❌ this does not compile: `Suspended` is in the enum, but not in the match
enum Status {
    Active,
    Inactive,
    Banned,
    Suspended,
}

impl Status {
    fn label(&self) -> &str {
        match self {
            Status::Active => "Active",
            Status::Inactive => "Inactive",
            Status::Banned => "Banned",
        }
    }
}
```

```text
error[E0004]: non-exhaustive patterns: `&Status::Suspended` not covered
11 |         match self {
   |               ^^^^ pattern `&Status::Suspended` not covered
```

What the Rust code above does: it defines the enum `Status` with 4 variants, then gives it a method `label`
that uses a `match` to return a text for each status. But the `match` has only 3 arms, so `Suspended` is left
unhandled.

The first three Rust examples in this chapter (this failing one and the two that follow) contain only the enum
and its method, no `main`. When you compile them yourself, the first error you see is a different one:
``error[E0601]: `main` function not found in crate …`` (there is no `main` function in the program, as
Chapter 2 said). That is not a mistake of yours: just scroll down to the `E0004` part. The next two examples
have no other error, so `E0601` is the only error left when you compile them.

You do not need to read the whole `E0004` message; look only at the markers. On the first line, `error[E0004]`
is the error code and `non-exhaustive patterns` means "the patterns do not cover every case"; what follows
names the culprit outright: `Status::Suspended` is not covered. The `^^^^` underneath points at the place where
the problem is: the `match` on line 11.

The compiler refuses to build the program and names the variant you forgot (the `&` in front of it is there
because the method reads the status through `&self`, a reference; Chapter 7 explains references). The fix is one
arm. Note that `match` is an expression: the value of the matching arm becomes the method's return value.

```rust
// Rust — every arm is checked against every variant
enum Status {
    Active,
    Inactive,
    Banned,
    Suspended,
}

impl Status {
    fn label(&self) -> &str {
        match self {
            Status::Active => "Active",
            Status::Inactive => "Inactive",
            Status::Banned => "Banned",
            Status::Suspended => "Suspended",   // the arm that was missing
        }
    }
}
```

What the Rust code above does: once the arm `Status::Suspended => "Suspended"` has been added, all 4 cases
have a place to go, the compiler is satisfied, and the program compiles.

In TypeScript the check exists only because somebody wrote the `default` branch this way: an ordinary
`default: return "Unknown";` passes, and the new status quietly becomes `Unknown`. In plain JavaScript there is
no check at all. In Rust every `match` on `Status` in the whole program is checked, not only the one you
remembered to update, so a new variant produces one compile error for each place that must change. Put the
behaviour of an enum in methods like `label`. Data from outside the program, such as JSON, gets this guarantee
only once it has been parsed into the enum: with serde (a library covered in Chapter 15.1 that converts between
text such as JSON and the values of a program) an unknown name fails while it is read.

### `_`: The Wildcard That Switches the Check Off

> **💡 Analogy**
> Back to the roll call. This time you say: "I'll call the first name; everyone else counts as that one." The
> teacher sees that everybody on the list has an answer, and lets you go. But the new student added to the list
> later has been swept into "everyone else" as well — you never looked at how he is doing.
>
> In program terms: "everyone else counts as that one" is `_`; the teacher being fooled is the exhaustiveness
> check being switched off; the new student is the `Suspended` variant that was added later, which quietly
> falls into the arm that was written for `Inactive` only.

`_` is Rust's `default:` branch: it matches anything. That makes the `match` compile, and that is the problem,
because the exhaustiveness check is switched off:

```rust
// Rust — compiles fine, and `label` returns "Inactive" for a suspended user: wrong, and nothing told you
enum Status {
    Active,
    Inactive,
    Suspended,           // added later
}

impl Status {
    fn label(&self) -> &str {
        match self {
            Status::Active => "Active",
            _ => "Inactive",          // written for Inactive only — Suspended lands here too
        }
    }
}
```

What the Rust code above does: `Suspended` was added to the enum later, but the `match` has only two arms:
`Active` returns `"Active"`, and everything else returns `"Inactive"`. So a suspended user gets the label
"Inactive". The program compiles, the result is wrong, and nothing tells you.

The same `switch` in JavaScript, with a `default` that returns `"Inactive"`, behaves the same way: a new status
quietly takes the fallback, with no error and no warning. `_` is the right tool when the value really can be
anything, such as a string or a number (`match day { "sat" | "sun" => true, _ => false }`), because you cannot
list every case. On your own enums, prefer listing every variant and leaving `_` out: the compiler will then
tell you where a new variant must be handled. Note that `_` does not bind the value: name the arm `other` if the arm needs it.

### No `null`, No "Cannot read properties of undefined"

> **📖 Glossary** (the JavaScript used in this section)
> - **Object**: the thing in JavaScript that packs a few values together, written like
>   `{ name: "Ada", email: null }`; each entry in it is called a field. It is a bit like an instance of a Rust
>   struct, but nothing guarantees that a given field is there.
> - **`console.log(…)`**: prints what is inside the parentheses; the counterpart of Rust's `println!`.
> - **Optional chaining `?.`**: a question mark written in front of a `.`, meaning "if what comes before it is
>   `null` or `undefined`, do not read on: the whole expression is simply `undefined`".
> - **`||`**: JavaScript's "use the right-hand side if the left-hand side has nothing" operator. Its idea of
>   "nothing" is wide: the falsy values, such as `0`, `""` and `false`, all count as nothing.
> - **`??`**: another "use the right-hand side if the left-hand side has nothing" operator, but it recognizes
>   only `null` and `undefined` as "nothing".

> **💡 Analogy**
> Picture two kinds of box. With a JavaScript box you cannot tell from the outside whether there is something
> in it, and you reach straight in; if the box happens to be empty, your hand grabs nothing — the program
> stops with an error on that line. A Rust box has a label: "there is definitely something", or "there may be,
> or there may not" (`Option`). When a box carries the second kind of label, the rule is to open it and look
> first: if there is something inside (`Some`), take it; if it is empty (`None`), do the other thing you
> decided on in advance. Nobody may reach straight in without opening the box.
>
> In program terms: the box is the value; the label is the type (`Option<String>` means "there may be a
> `String`, or there may not"); "open it and look" is `match`, `unwrap_or` and the other ways of dealing with
> `None`; "no reaching straight in" is a rule the compiler enforces.

In JavaScript a missing value can turn up anywhere, and the two fallback operators disagree about what "missing" means:

```js
// JavaScript — missing values turn up at run time; || and ?? disagree about "missing"
const order = { id: 7 };                        // no `user` field at all
const user = { name: "Ada", email: null };
console.log(user.email?.toUpperCase());         // undefined
console.log(order.user?.name);                  // undefined
// console.log(order.user.name);                // ❌ TypeError: Cannot read properties of undefined (reading 'name')
const count = 0;
console.log(count || 10);                       // 10 — 0 is falsy, so the real answer is thrown away
console.log(count ?? 10);                       // 0 — ?? replaces only null and undefined
```

Optional chaining, `?.`, helps, but only on the lines where you remembered to write it. TypeScript in strict mode
marks many such accesses as errors before run time, yet a value from `JSON.parse` or `response.json()` has the
type `any` unless you give it a better one, and nothing is checked about an `any`. Rust has neither `null` nor
`undefined`. A value that may be absent has the type `Option<T>`, and the compiler refuses to hand you the `T`
until you have said what happens for `None`:

```rust
// Rust — a missing value is a None, and you cannot read through a None
struct User {
    name: String,
    email: Option<String>,       // "maybe no email" is part of the type
}

fn main() {
    let ada = User { name: String::from("Ada"), email: Some(String::from("ada@example.com")) };
    let grace = User { name: String::from("Grace"), email: None };
    // println!("{}", ada.email.to_uppercase());     // ❌ error[E0599]: no method named `to_uppercase` found for enum `Option<T>`
    // println!("{}", grace.email.to_uppercase());   // ❌ the same error: the type is Option<String> either way
    println!("{}: {}", ada.name, ada.email.unwrap_or(String::from("no email")));     // Ada: ada@example.com
    println!("{}: {}", grace.name, grace.email.unwrap_or(String::from("no email"))); // Grace: no email
}
```

What the Rust code above does: the `email` field of the `User` struct has the type `Option<String>` — "maybe
no email" is written into the type. `ada` has an email, wrapped in `Some(...)`; `grace` has none, written
`None`. The two commented-out `println!` lines would call `to_uppercase()` directly on the email; switched
back on, they make the compiler report `E0599`: there is no such method on `Option<T>` — for `ada`'s line as
well, even though she does have an email. The last two lines use `unwrap_or`: if the box holds a value, they
take the value out; if it is `None`, they use the default you supply, `"no email"`. So they print
`Ada: ada@example.com` and `Grace: no email`.

Not even `ada.email` can be read directly, because its type is `Option<String>` whether or not Ada has an email.
So the `TypeError` above has no Rust counterpart: no access can hit a missing value by accident. And `unwrap_or`
is Rust's `??`: it replaces only `None`. No operator in Rust does what `||` does, because nothing is falsy:
`Some(0)` and `Some("")` are values, so that bug cannot be written.

### Combinators and `?` in a Function That Returns an `Option`

> **📖 Glossary** (the new faces in this section)
> - **`HashMap`**: Rust's "dictionary": give it a key, and it looks up the matching value. Chapter 5 covered
>   it; its `get` returns an `Option`: `Some` when the key is found, `None` when it is not.
> - **`u8`**: a small integer type that can hold only 0 and positive integers.
> - **Closure**: a small function that can be stored and called later, and that remembers the variables it
>   uses from outside. It is written `|parameter| expression`.
> - **Predicate**: a small function that only answers `true` or `false`, for example "is the age at least 18?".
> - **`flatMap`**: a method of JavaScript arrays: it calls on each element a function that returns an array,
>   and then flattens the results into one layer.
> - **`Result`**: the success or failure of an operation (`Ok` / `Err`), the main character of Chapter 9.

Chapter 6 showed `match`, `if let`, `map` and `unwrap_or` on an `Option`. For a chain of steps, think of an `Option<T>` as
an array that holds either one element or none: `map` is `map`, `and_then` is `flatMap`, and `filter` is `filter`.

```js
// JavaScript — a lookup in three steps, each of which may be undefined
const users = { ada: { age: 36 }, kid: { age: 9 }, grace: {} };   // grace has no age
function adultAge(key) {
  const user = users[key];
  if (user === undefined) return undefined;        // no such user
  if (user.age === undefined) return undefined;    // no age
  return user.age >= 18 ? user.age : undefined;    // not an adult
}
console.log(adultAge("ada"), adultAge("kid"), adultAge("grace"), adultAge("nobody"));   // 36 undefined undefined undefined
```

> **💡 Analogy**
> You are cooking from a recipe in three steps: get the pan, get the ingredients, turn on the heat, and each
> step needs what the step before it produced. The JavaScript version writes, by hand, one "if I did not get
> it, stop here" line after every step. `?` is like an assistant standing beside you: at each step it asks
> "did you get it?" for you, and if not, it announces right away "this dish is off", and goes back with the
> result "not made".
>
> In program terms: each step is a line of the function; "did not get it" is `None`; "going back with 'not
> made'" is the function returning `None` at once.

```rust
// Rust — the same chain with and_then and filter, then with ?
use std::collections::HashMap;

struct User {
    age: Option<u8>,
}

fn adult_age(users: &HashMap<&str, User>, key: &str) -> Option<u8> {
    users.get(key)                      // Option<&User>: is there a user with this key?
        .and_then(|user| user.age)      // Option<u8>: the closure returns an Option, so nothing is nested
        .filter(|&age| age >= 18)       // Option<u8>: keep the value only if the predicate holds
}

fn adult_age_with_q(users: &HashMap<&str, User>, key: &str) -> Option<u8> {
    let user = users.get(key)?;      // None: return None from the function right here
    let age = user.age?;             // None: return None from the function right here
    if age < 18 {
        return None;                 // a condition is still an ordinary `if`
    }
    Some(age)
}

fn main() {
    let mut users = HashMap::new();
    users.insert("ada", User { age: Some(36) });
    users.insert("kid", User { age: Some(9) });
    users.insert("grace", User { age: None });
    println!("{:?}", adult_age(&users, "ada"));     // Some(36)
    println!("{:?}", adult_age(&users, "kid"));     // None — the age is there, but filter rejects it
    println!("{:?}", adult_age(&users, "grace"));   // None — no age, so filter never runs
    println!("{:?}", adult_age(&users, "nobody"));  // None — no user, so nothing after get() runs
    for key in ["ada", "kid", "grace", "nobody"] {
        println!("{} {:?}", key, adult_age_with_q(&users, key));   // ada Some(36), then None for kid, grace and nobody
    }

    let count: Option<u32> = None;
    println!("{}", count.map_or("Empty".to_string(), |n| format!("Items: {n}")));   // Empty — a default plus a function
    println!("{:?}", Some(10).zip(Some(20)));   // Some((10, 20)) — zip pairs two values and needs both
    println!("{:?}", count.zip(Some(20)));      // None — one missing part makes the whole pair None
}
```

What the Rust code above does: the `HashMap` holds the same three people, with ages of type `Option<u8>`.
`adult_age` chains the three steps: `users.get(key)` looks up the person and gives an `Option<&User>`;
`and_then` then takes the age, and since the closure `|user| user.age` itself returns an `Option`, nothing ends
up nested; `filter` keeps the value only if the condition holds — the `&age` in `|&age| age >= 18` means "what
comes in is a reference: take the number the reference points to and call it `age`". The four results printed
are `Some(36)`, `None`, `None` and `None`. `adult_age_with_q` writes the same logic with `?`, one `?` per step.
The last three lines show `map_or` (if the box holds a value, apply the function to it; if it is `None`, use
the default `"Empty"`) and `zip` (pair up two `Option`s; only when both hold a value is the result `Some`).

Nothing runs on a `None`: `and_then` and `filter` pass it along untouched, as `?.` does in JavaScript. The
difference is that the compiler makes you start with an `Option` (`HashMap::get` returns one, Chapter 5) and
handle it at the end. `?` writes the early return for you: if the `Option` is `Some`, you get the value inside;
if it is `None`, the function returns `None` at once. It only works in a function whose return type is an
`Option` — in `main`, which returns nothing, a line such as `let value = saved?;` is a compile error (`E0277`).
Use `?` when a `None` should end the function, and the combinators when a chain should read as one expression.
In `map_or`, the default and the function's result must have the same type, hence `"Empty".to_string()`.
`ok_or` turns a `None` into an error value, a `Result`; Chapter 9 covers that type and `?` on it.

### Missing Is an Error Too: `ok_or` and `zip`

> **📖 Glossary** (the new faces in this section)
> - **`Result<T, E>`**: a box that holds "the outcome of an operation", with only two cases: success is
>   written `Ok(value)`, failure is written `Err(error)`. `T` is the type of the success value, `E` is the
>   type of the error. It is an enum as well; Chapter 9 goes into it.
> - **`ok_or`**: the method that turns an `Option` into a `Result`: `Some(value)` becomes `Ok(value)`, and
>   `None` becomes `Err(the reason you supply)`.
> - **`throw` and `new Error(…)`**: `throw` is how JavaScript reports an error, called throwing an
>   exception: the function stops on that very line. `new Error("a sentence")` builds an error object that
>   carries that sentence.
> - **`try` / `catch`**: JavaScript's way of catching an error. `try` holds the code that may fail; when an
>   error is thrown, the program jumps into `catch`, and the `error` in the parentheses is the error that
>   was caught.

So far this chapter has handled `None` in two ways: give it a default value (`unwrap_or`, `map_or`), or return
the `None` to the caller (`?`, `and_then`). But some values must not be missing. When one is, you should
neither quietly put a stand-in in its place nor return only a `None`; the caller should be told "something
went wrong here, and this is what is missing".

> **💡 Analogy**
> You ask a librarian whether the library has a certain book. The librarian shrugs and says "no". You know
> where you stand, and that is that; nothing has gone wrong. But if it is the book the teacher set as required
> reading, "no" has to be said differently: the librarian writes out an official note saying "this book is not
> in the library", and you take it to the teacher.
>
> In program terms: the shrug is `None`; the official note is `Err`, and what is written on it is the reason
> you hand to `ok_or`; what `ok_or` does is to swap the shrug for a note when the box is empty.

First look at how JavaScript reports that something is missing:

```js
// JavaScript — a required value is missing: throw an error that says what
const sizes = { width: 3, height: 4 };
const partial = { width: 3 };                           // height is missing

function area(shape) {
  if (shape.width === undefined) throw new Error("width is missing");    // missing: throw, and the function stops on this line
  if (shape.height === undefined) throw new Error("height is missing");
  return shape.width * shape.height;
}

console.log(area(sizes));        // 12
try {
  area(partial);                 // this throws: area stops at once, and the rest of the code in the try is skipped
} catch (error) {
  console.log("problem: " + error.message);   // problem: height is missing
}
```

Rust has no `throw`. It turns "a value is missing" into an ordinary value and returns it to the caller:

```rust
// Rust — a required value is missing: ok_or turns a None into an Err that says what
use std::collections::HashMap;

fn area(material: &HashMap<&str, i32>) -> Result<i32, String> {
    match material.get("width").copied().zip(material.get("height").copied()) {
        Some((width, height)) => Ok(width * height),                    // both there: success
        None => Err(String::from("width or height is missing")),        // either one missing: failure
    }
}

fn width_of(material: &HashMap<&str, i32>) -> Result<i32, String> {
    material.get("width").copied().ok_or(String::from("width is missing"))   // Option<i32> → Result<i32, String>
}

fn main() {
    let sizes = HashMap::from([("width", 3), ("height", 4)]);
    let partial = HashMap::from([("width", 3)]);
    for material in [&sizes, &partial] {
        match area(material) {
            Ok(value) => println!("area: {value}"),            // area: 12
            Err(message) => println!("problem: {message}"),    // problem: width or height is missing
        }
    }
    println!("{:?}", width_of(&sizes));               // Ok(3) — the width is there
    println!("{:?}", width_of(&HashMap::new()));      // Err("width is missing") — no width
}
```

What the Rust code above does: the return type of `area` is `Result<i32, String>`, read as "either an `i32`,
or a piece of text that says what went wrong". It needs two values: `material.get("width").copied()` and
`material.get("height").copied()` each give an `Option<i32>`, and `zip` pairs them up: only when both hold a
value is the result `Some((width, height))`; if either one is missing, it is `None`. The two arms of the
`match` give the two outcomes: `Ok(width * height)` when the values are there, and `Err(String::from(…))` when
one is missing — what goes inside the parentheses is the sentence you write. `width_of` needs only one value,
so it simply puts `.ok_or(String::from("width is missing"))` after the `Option`. `main` handles the results
with `match` and prints `area: 12`, `problem: width or height is missing`, `Ok(3)` and
`Err("width is missing")` in that order.

Three things to point out:

- How `Option` and `Result` divide the work. When "no value" is one of the normal outcomes (the user did not
  fill in a nickname), use `Option`; when "no value" means something went wrong and you should say why (the
  book needed for the homework is not in the library, of all things), use `Result`. `ok_or` is the bridge from
  the first to the second.
- `Result` is an enum as well, so a `match` on it must be complete too: write only the `Ok` arm and leave out
  the `Err` arm, and the compiler reports `E0004` just the same. The `?` from earlier in this chapter can be
  written after a `Result` too, where it returns the `Err` for you; that part is left for Chapter 9.
- The reason inside `ok_or(reason)`, like the default of `unwrap_or`, is built up front, even when the box is
  not empty. When the reason takes some work to put together (say a sentence built with `format!`), use
  `ok_or_else(closure)` instead: it runs the closure only when the value is `None`.

### No `unwrap()` in Production Code

> **📖 Glossary**
> - **Crash (panic)**: the program stops by itself while it is running, on a certain line, reports "something
>   went wrong", and none of the code after that line runs.
> - **Production code**: the program that is really handed to users. Its opposite is tests, exercises and the
>   small examples in this book.

`unwrap()` hands you the value or crashes: on a `None` it panics. `expect("…")` is the same crash with your
own message. Both are fine in tests and in small examples; in production code they are the same bet as
`order.user.name` without `?.` above. Prefer `match`, `if let`, `?` or the combinators. Despite their names,
`unwrap_or`, `unwrap_or_default` and `unwrap_or_else` never panic: they return a default instead.

### A Few More Combinators: `or`, `is_some_and` and `unwrap_or_else`

> **📖 Glossary** (the new tools in this section)
> - **`or`**: if the box on the left holds a value, use the left one; only when the left is `None` does it
>   switch to the box given on the right.
> - **`.ok()`**: the method that turns a `Result` into an `Option`: success (`Ok`) becomes `Some`, failure
>   (`Err`) becomes `None`, and the reason for the failure is dropped.
> - **`is_some_and`**: asks "does the box hold a value, and does the value inside satisfy the condition?" The
>   answer is only ever `true` or `false`.
> - **`unwrap_or_else`**: gives a default value, like `unwrap_or`. The difference is that the default is
>   computed by a closure, and only computed when the box is `None`.
> - **Port**: a number a program uses when it talks to other programs over the network.
> - **`u32`**: an integer type much bigger than `u8`, which likewise holds only 0 and positive integers.

The `adult_age` chain earlier was short. Real lookups are often longer: first see whether the user set the
value themselves, and only fall back to the default if not; once something is found, it still has to be turned
into a form the program can use; and what comes out of that still has to be checked to see whether it is valid.

> **💡 Analogy**
> Coming home from school, you find you have forgotten your key. First you pat your own pockets: nothing. Then
> you dig through your school bag: nothing. Only then do you knock on the neighbours' door and ask whether they
> have a spare key. Note the order: if you had found a key in your pocket, even an old one that no longer opens
> the door, you would not have dug through the bag — you have "found" it; it just does not work.
>
> In program terms: the pocket is the user's own setting, `mine`; the school bag is the default that ships
> with the program, `defaults`; searching one place after another is `or`. "Found a key, but it does not open
> the door" corresponds to finding a setting that cannot be used: `and_then` plus `.ok()` turn it into `None`
> when it is not a number, and `filter` turns it into `None` when it is not positive. Knocking on the
> neighbours' door at the end corresponds to `unwrap_or_else`: only when neither of the first two places has
> it is a default computed on the spot.

First the JavaScript version:

```js
// JavaScript — find the setting first, then turn it into a number: every step has to ask "is it there?"
const mine = { port: "8080", retries: "abc" };                     // the user's own settings
const defaults = { port: "3000", retries: "3", timeout: "60" };    // the defaults that ship with the program

function numberSetting(name) {
  const text = mine[name] ?? defaults[name];       // the user did not set it, so use the default
  if (text === undefined) return undefined;        // neither place has it
  const number = Number(text);                     // turn the text into a number; NaN if it cannot
  if (Number.isInteger(number) && number > 0) return number;   // found only if it is a positive integer
  return undefined;                                // not a number, or not positive
}

for (const name of ["port", "retries", "timeout", "host"]) {
  console.log(name, numberSetting(name));          // port 8080, retries undefined, timeout 60, host undefined
}

const port = numberSetting("port");
console.log(port !== undefined && port > 1024);   // true — there is a value, and the condition holds

function defaultPort() {
  console.log("computing the default");            // prints this when called
  return 3000;
}
console.log(port ?? defaultPort());                // 8080 — port has a value, the right side never runs
console.log(numberSetting("host") ?? defaultPort());   // computing the default, then 3000
```

Rust strings the same three steps into one chain:

```rust
// Rust — the same chain: or supplies a fallback, and_then converts, filter checks
use std::collections::HashMap;

fn number_setting(mine: &HashMap<&str, &str>, defaults: &HashMap<&str, &str>, name: &str) -> Option<u32> {
    mine.get(name)                                   // Option<&&str>: did the user set it?
        .or(defaults.get(name))                      // Option<&&str>: not set, so use the default
        .and_then(|text| text.parse::<u32>().ok())   // Option<u32>: parse returns a Result, and ok() turns it into an Option
        .filter(|number| *number > 0)                // Option<u32>: keep only positive numbers
}

fn default_port() -> u32 {
    println!("computing the default");   // prints this when called
    3000
}

fn main() {
    let mine = HashMap::from([("port", "8080"), ("retries", "abc")]);
    let defaults = HashMap::from([("port", "3000"), ("retries", "3"), ("timeout", "60")]);
    for name in ["port", "retries", "timeout", "host"] {
        println!("{} {:?}", name, number_setting(&mine, &defaults, name));   // port Some(8080), retries None, timeout Some(60), host None
    }

    let port = number_setting(&mine, &defaults, "port");
    println!("{}", port.is_some_and(|number| number > 1024));   // true — there is a value, and the condition holds
    println!("{}", port.unwrap_or(default_port()));             // computing the default, then 8080: the default was computed first, but not used
    println!("{}", port.unwrap_or_else(|| default_port()));     // 8080 — it is a Some, so the closure never runs
    println!("{}", number_setting(&mine, &defaults, "host").unwrap_or_else(|| default_port()));   // computing the default, then 3000
}
```

What the Rust code above does: the four lines of `number_setting` correspond to the three steps of the
JavaScript version, with the `??` of the first step getting a line of its own here. `mine.get(name)` looks up
the user's setting; `.or(defaults.get(name))` switches to the default only when the left side is `None`;
`.and_then(|text| text.parse::<u32>().ok())` turns the text into a number — `parse` returns a `Result`, and
`.ok()` turns it into an `Option`, so `"abc"` becomes `None`; the final `.filter(|number| *number > 0)` keeps
only positive numbers. The four results printed are `port Some(8080)`, `retries None`, `timeout Some(60)` and
`host None`, one for one with the JavaScript version. Next, `port.is_some_and(|number| number > 1024)` asks
"does it hold a value, and is it greater than 1024?" and gives `true`. The last three lines compare two ways of
writing a default. In `unwrap_or(default_port())` the parentheses are part of the call, so `default_port()` is
called first (it prints `computing the default`); only then does it turn out that `port` holds a value, and the
default goes unused; `8080` is printed. `unwrap_or_else(|| default_port())` hands over a closure, which runs
only when the box is `None`, so that line prints nothing but `8080`; on the `host` line the box really is
`None`, and only then does the closure run.

The `Option<&&str>` in the comments has two `&`: the value stored in the table is itself borrowed text
(`&str`), and `get` borrows it out once more, so it is "a reference to a `&str`". Do not let that scare you;
just write it the same way.

Four things to remember here:

- The difference between `and_then` and `map` lies in what the closure returns. The closure of `map` returns
  an ordinary value; the closure of `and_then` returns an `Option` itself, which simply takes the place of the
  outer layer, so no box ends up inside a box. Use `and_then` for a conversion that "may have no result"
  (such as `parse`).
- `or`, like `??`, means "use the right-hand side only when the left has nothing"; and when the left holds a
  value, the left is used for certain, even if `filter` rejects that value right afterwards.
- `is_some_and` only answers `true` or `false`: when the box is `None` it gives `false` at once, and the
  closure does not run.
- JavaScript's `??` computes the right-hand side only when it is needed; Rust's `unwrap_or` and `or` compute
  what is inside the parentheses first. When the default takes a lot of work to compute, switch to the versions
  with `_else` (`unwrap_or_else`, `or_else`): they take a closure, which runs only on `None`.

### Common Mistakes

> **📖 Glossary** (the types used in this section)
> - **`u16`**: an integer type one size up from `u8`, which holds only the integers from 0 to 65535. Port
>   numbers fall exactly inside that range, so it is often used for them.

After a while with `?` and the combinators, almost everybody makes each of the two mistakes below once.

**Mistake 1: using `map` where `and_then` was needed.**

`port_of` receives a piece of text that may be missing and has to turn it into a port number. `parse` may
fail, so the closure returns an `Option`, but the outer call uses `map`:

```rust,ignore
// Rust — ❌ the closure returns an Option, and map wraps another layer around it
fn port_of(text: Option<&str>) -> Option<u16> {
    text.map(|text| text.parse::<u16>().ok())   // the closure returns Option<u16>, so the result has two layers
}

fn main() {
    let text = Some("8080");
    println!("{:?}", port_of(text));
}
```

```text
error[E0308]: mismatched types
 --> src/main.rs:3:5
  |
2 | fn port_of(text: Option<&str>) -> Option<u16> {
  |                                   ----------- expected `Option<u16>` because of return type
3 |     text.map(|text| text.parse::<u16>().ok())   // the closure returns Option<u16>, so the result has two layers
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Option<u16>`, found `Option<Option<u16>>`
  |
  = note: expected enum `Option<u16>`
             found enum `Option<Option<u16>>`
help: use the `?` operator to extract the `Option<Option<u16>>` value, propagating an `Option::None` value to the caller
  |
3 |     text.map(|text| text.parse::<u16>().ok())?   // the closure returns Option<u16>, so the result has two layers
  |                                              +
```

You do not need to read the whole message; look only at the two places. The first is the line with `^^^^`:
``expected `Option<u16>`, found `Option<Option<u16>>``, which means "an `Option<u16>` was wanted, but an
`Option<Option<u16>>` was returned". The function promised to return "a `u16` that may or may not be there",
but what it actually returns is "a `u16` that may or may not be there, and may or may not be there": a box
inside a box. The cause is `map`: it only puts what the closure returns back into the box as is, and does not
flatten the two layers for you. The second place is the `help` at the end: the compiler suggests adding a `?`
at the end of the line. With the `?` added, the code does compile and gives the same result: `?` unwraps the
outer box, and what comes out is exactly an `Option<u16>`, which matches the return type. A more direct fix,
though, is to replace `map` with `and_then`, because the closure already returns an `Option`:

```rust
// Rust — ✅ and_then uses the Option the closure returns and replaces the outer layer
fn port_of(text: Option<&str>) -> Option<u16> {
    text.and_then(|text| text.parse::<u16>().ok())   // Option<u16>: only one layer now
}

fn main() {
    println!("{:?} {:?}", port_of(Some("8080")), port_of(Some("example.com")));   // Some(8080) None
}
```

`and_then` takes the `Option` that the closure returns and uses it in place of the outer layer, so the result
has only one layer. If you have already written `map`, there is a way out as well: append a `.flatten()`,
which flattens an `Option<Option<T>>` into an `Option<T>`. Here, though, using `and_then` directly is handier.
(The box inside a box here is put there by `map`; for data that comes with two boxes of its own, see the
Going Deeper section of Chapter 6.)

**Mistake 2: dropping a `?` into `main`.**

You are looking something up in a table and, to save trouble, you drop a `?` into `main`:

```rust,ignore
// Rust — ❌ main does not return an Option, so ? has nowhere to return a None
use std::collections::HashMap;

fn main() {
    let ages = HashMap::from([("ada", 36)]);
    let age = ages.get("ada")?;      // you want the value directly; but main does not return an Option
    println!("{age}");
}
```

```text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> src/main.rs:6:30
  |
4 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
5 |     let ages = HashMap::from([("ada", 36)]);
6 |     let age = ages.get("ada")?;      // you want the value directly; but main does not return an Option
  |                              ^ cannot use the `?` operator in a function that returns `()`
```

Look only at the two places. The line with `-----` says ``this function should return `Result` or `Option` to
accept `?` ``: to use `?`, the function has to return a `Result` or an `Option`. The line with `^` says
``cannot use the `?` operator in a function that returns `()` ``: `()` is read as "empty" and means "no return
value", and `main` is exactly the function that returns nothing. What `?` does is "make the function return at
once", but `main` has no result to hand back, so there is nowhere to return to.

Either fix will do. The first: stay in `main` and deal with the `None` on the spot. The `match`,
`if let` and `unwrap_or` you learned earlier all work:

```rust
// Rust — ✅ stay in main: write both cases out with match
use std::collections::HashMap;

fn main() {
    let ages = HashMap::from([("ada", 36)]);
    match ages.get("ada") {
        Some(age) => println!("Ada is {age}"),           // Ada is 36
        None => println!("Ada is not in the table"),
    }
}
```

The second: move the code that uses `?` into a function that returns an `Option`, then deal with the result it
returns in `main`. `adult_age_with_q` from the `?` part earlier is written exactly that way, and `main` prints
the `Option` it returns with `{:?}`.

### Going Deeper: What `?` Really Is, and How Much Room `None` Takes

> **📖 Glossary** (terms of this section)
> - **Shorthand**: a notation that replaces a long sentence with a few simple symbols, and that is expanded
>   back into the full words when the notes are written up.
> - **Byte**: the unit the computer measures memory in. A byte holds 8 bits, and a bit is a single 0 or 1.
> - **`size_of`**: a tool in the standard library that tells you how many bytes a value of a type takes. It
>   is written `size_of::<Type>()`.

By now this chapter has used `?` and `Option` with a touch of mystery about them: how can `?` make a function
return? What exactly is `None`? This section lifts the lid for a look. First, an analogy.

> **💡 Analogy**
> A reporter interviewing somebody takes shorthand: the notebook holds only a few simple symbols, and when
> the piece is written up, each symbol is expanded back into a complete sentence. `?` is a shorthand symbol
> in Rust: you write one question mark, and the compiler expands it into a complete `match` that says in so
> many words "if it is `None`, return".
>
> In program terms: the shorthand symbol is `?`; the expanded full words are a `match` plus `return None`;
> the reporter is the compiler.

First, expand `?`. The two functions below do exactly the same thing; the second only writes both `?` out in
full:

```rust
// Rust — ? expanded: a match plus an early return
struct User {
    age: Option<u8>,
}

// the version with ?
fn age_with_q(person: Option<&User>) -> Option<u8> {
    let user = person?;       // person is None: the function returns None on this line
    let age = user.age?;      // user.age is None: the function returns None on this line
    Some(age)
}

// the same logic, with both ? expanded into match
fn age_with_match(person: Option<&User>) -> Option<u8> {
    let user = match person {
        Some(user) => user,        // Some: hand over the value in the box
        None => return None,       // None: the function returns None on this line
    };
    let age = match user.age {
        Some(age) => age,
        None => return None,
    };
    Some(age)
}

fn main() {
    let ada = User { age: Some(36) };
    let grace = User { age: None };
    let people = [Some(&ada), Some(&grace), None];
    for person in people {
        println!("{:?} {:?}", age_with_q(person), age_with_match(person));
    }
    // Some(36) Some(36), then two lines of None None
}
```

In the three lines printed, the left and the right are exactly the same. So there is no magic in `?` at all:
it is simply a `match`. With `Some(value)` it hands the value over and goes on; with `None` it is a
`return None`. This is also why a `?` written after an `Option` can only be used in a function that returns
an `Option`: the expanded `return None` requires the return type of the function to be an `Option`.

Now look at what `None` is. `Option` is really just an ordinary enum; Chapter 6 copied out its definition:
`enum Option<T> { None, Some(T) }`. `None` is not a special value that can turn up anywhere, the way
JavaScript's `null` is: it can only live inside an `Option`; it is one variant of that enum, the same kind of
thing as `Status::Active`. So how much room does an `Option` value take?

> **💡 Analogy**
> The student ID numbers of a class run from 1 to 50, and number 0 is free: nobody uses it. To note "this
> student did not bring their ID" on the roll sheet, you simply write 0; there is no need for an extra column
> saying "brought it or not". But if the numbers started from 0, every number would belong to a real student,
> there would be no spare number for "did not bring it", and you would have to add an extra column.
>
> In program terms: the ID numbers are the addresses stored in references; "number 0 is free" corresponds to
> a reference always pointing at something that really exists, so the address is never 0; so the `None` of
> `Option<&T>` simply borrows "the address is 0" and takes no extra room. Every bit pattern of an `i32` is
> some valid number, which is like the numbers starting from 0, so `Option<i32>` has to take a little extra
> room to note down "is there a value or not".

Measure it with the `size_of` of the standard library:

```rust
// Rust — how much room None takes: a box holding a reference borrows the unused pattern "address 0" to represent None
use std::mem::size_of;

fn main() {
    println!("{}", size_of::<i32>());            // 4
    println!("{}", size_of::<Option<i32>>());    // 8 — the extra room records "is there a value"
    println!("{}", size_of::<&i32>());           // 8
    println!("{}", size_of::<Option<&i32>>());   // 8 — the same size as the reference; None takes no extra room
}
```

On a 64-bit computer this prints `4`, `8`, `8`, `8`. An `i32` takes 4 bytes and an `Option<i32>` takes 8:
every bit pattern of an `i32` is some valid number, so there is no unused pattern left over that could stand
for `None`, and an extra record has to be carried along. A reference is different: a reference is an address,
and a Rust reference always points at something that really exists, so the address is never 0. So `None` can
borrow "the address is 0", a pattern nobody uses anyway, and `Option<&i32>` is the same size as `&i32`. Rust
guarantees this in so many words: when `T` is a reference, or a type such as `Box` (a kind of box that holds
a value, covered in later chapters), `Option<T>` takes the same room as `T`. You do not need to memorize how
much room the other types take.

### Quick Reference: Exhaustive Matching and Null Safety

| Situation | JavaScript / TypeScript | Rust |
|---|---|---|
| Cover every case | `switch`; complete only with the `never` trick | `match`; checked by the compiler (`E0004`) |
| Catch-all | `default: …` | `_ => …` (switches the check off) |
| Fallback | `a ?? fallback` | `opt.unwrap_or(fallback)` |
| Fallback with a falsy trap | `a \|\| fallback` | no equivalent: nothing is falsy |
| Default plus a function | `a !== undefined ? f(a) : d` | `opt.map_or(d, f)` |
| Keep only if a condition holds | `a !== undefined && f(a) ? a : undefined` | `opt.filter(f)` |
| Early return when absent | `if (a === undefined) return undefined;` | `let a = opt?;` |
| Crash if absent | `a.b` on `undefined` | `opt.unwrap()` |

> 📌 **See also**: [Ch. 7 — Ownership and Borrowing](ch07-ownership-and-borrowing.md) explains the `&` in `&self` and `&User`, and [Ch. 9 — Error Handling](ch09-error-handling.md) introduces `Result`.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Looking Up a Setting Layer by Layer</strong> (click to expand)</summary>

**Challenge**: A setting may be recorded in two tables: `user`, which the user has changed themselves, and
`defaults`, which ships with the program. Write a function that looks in `user` first and in `defaults` only
when that fails; the text it finds has to become a port number (a `u16`), and it has to be greater than 0. If
neither table has it, or the text is not valid, the result is `None`.

1. Write `fn port_setting(user: &HashMap<&str, &str>, defaults: &HashMap<&str, &str>, name: &str) -> Option<u16>`.
   Use only one chain: `get` looks in `user`; `or` switches to the result from `defaults` when that fails;
   `and_then` turns the text into a number (`parse::<u16>()` returns a `Result`, which has to become an
   `Option` with `.ok()`); `filter` keeps only numbers greater than 0.
2. Write `fn port_or_default(user: &HashMap<&str, &str>, defaults: &HashMap<&str, &str>, name: &str) -> u16`:
   call the function from step 1, and use `8080` when it is `None` (with `unwrap_or`).
3. In `main`, build two tables: the user's settings are `port` set to `"abc"` and `timeout` set to `"30"`; the
   defaults are `port` set to `"8080"`, `timeout` set to `"60"` and `retries` set to `"3"`. Call the function
   from step 1 once each for `"port"`, `"timeout"`, `"retries"` and `"host"` and print the results; finally
   print the result for `host` with the function from step 2.

<details>
<summary>🔑 Solution</summary>

```rust
use std::collections::HashMap;

fn port_setting(user: &HashMap<&str, &str>, defaults: &HashMap<&str, &str>, name: &str) -> Option<u16> {
    user.get(name)                                   // Option<&&str>
        .or(defaults.get(name))                      // Option<&&str>: the user did not set it, so use the default
        .and_then(|text| text.parse::<u16>().ok())   // Option<u16>: the text became a number, or None
        .filter(|port| *port > 0)                    // Option<u16>: 0 does not count as a port number
}

fn port_or_default(user: &HashMap<&str, &str>, defaults: &HashMap<&str, &str>, name: &str) -> u16 {
    port_setting(user, defaults, name).unwrap_or(8080)   // None, so use 8080
}

fn main() {
    let user = HashMap::from([("port", "abc"), ("timeout", "30")]);
    let defaults = HashMap::from([("port", "8080"), ("timeout", "60"), ("retries", "3")]);
    for name in ["port", "timeout", "retries", "host"] {
        println!("{} {:?}", name, port_setting(&user, &defaults, name));   // port None, timeout Some(30), retries Some(3), host None
    }
    println!("host: {}", port_or_default(&user, &defaults, "host"));       // host: 8080
}
```

Think it over: why does `"port"` give `None`, and not the default `8080`? Because the user really did set
`port`; `or` sees that the left-hand box holds a value and never looks at the default; then `"abc"` cannot
become a number, and the whole chain is `None`. Not falling back to the default here is deliberate: "the user
typed it wrong" and "the user did not fill it in" are two different things, and if the default were quietly
swapped in, the user would think their own setting had taken effect.

**Key takeaway**: `or` only looks at whether the left-hand box is empty; it does not care whether the value
inside is valid. When you look something up layer by layer, leave "is it there" to `or`, and "is it valid" to
`and_then` and `filter`.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Saying What Is Missing</strong> (click to expand)</summary>

**Challenge**: The width and height of a rectangular piece of cloth are stored in a `HashMap<&str, i32>`, and
without either one the area cannot be computed. Write a function: when one of them is missing, the error
message says which one is missing; when both are there, return the area.

1. Write `fn area(material: &HashMap<&str, i32>) -> Result<i32, String>`.
2. Take the width out with `get` and `copied`, and append `ok_or(String::from("width is missing"))` to turn
   "no width" into an `Err`. Then handle it with `match`: if it is `Ok(width)`, go on with the calculation; if
   it is `Err(message)`, `return Err(message)`.
3. Do the same for the height (with the message changed to `"height is missing"`), then return
   `Ok(width * height)`.
4. In `main`, build three tables: `width` 3 and `height` 4; only `width` 3; and an empty table. Call the
   function once on each, and print the results with `match`.

<details>
<summary>🔑 Solution</summary>

```rust
use std::collections::HashMap;

fn area(material: &HashMap<&str, i32>) -> Result<i32, String> {
    let width = match material.get("width").copied().ok_or(String::from("width is missing")) {
        Ok(width) => width,
        Err(message) => return Err(message),     // no width: hand the message back as it is
    };
    let height = match material.get("height").copied().ok_or(String::from("height is missing")) {
        Ok(height) => height,
        Err(message) => return Err(message),     // no height
    };
    Ok(width * height)
}

fn main() {
    for material in [
        HashMap::from([("width", 3), ("height", 4)]),
        HashMap::from([("width", 3)]),
        HashMap::new(),
    ] {
        match area(&material) {
            Ok(value) => println!("area: {value}"),           // area: 12
            Err(message) => println!("problem: {message}"),   // problem: height is missing, then problem: width is missing
        }
    }
}
```

The output, in order, is `area: 12`, `problem: height is missing`, `problem: width is missing`. The two
`match` blocks look the same: both say "if it is an `Err`, hand the message back as it is". As Chapter 9 will
explain, each `match` here can be replaced by a `?`.

**Key takeaway**: `ok_or` turns "no value" into "a failure that carries a message"; you write the message
yourself, so you can say exactly what is missing. The two cases of a `Result` have to be covered by `match`
too, and leaving out `Err` reports `E0004` just the same.

</details>
</details>

***
