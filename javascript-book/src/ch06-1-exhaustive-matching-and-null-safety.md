## Exhaustive Matching and Null Safety

> **What you'll learn:** why a `match` that forgets an enum variant does not compile (`E0004`) and why a `_` arm
> switches that check off; how `Option<T>` takes the place of `null` and `undefined`; the combinators `and_then`,
> `filter`, `map_or`, `zip` and `unwrap_or`; and how `?` returns `None` for you inside a function that returns an `Option`.
>
> **Difficulty:** 🟡 Intermediate

Chapter 6 introduced enums, `match` and `Option`. This chapter looks closer at what they give you: a compiler
that refuses to let you forget a case, and a language without `null`, so `Cannot read properties of undefined` cannot happen.

### A `match` Must Cover Every Variant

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

In TypeScript the check exists only because somebody wrote the `default` branch this way: an ordinary
`default: return "Unknown";` passes, and the new status quietly becomes `Unknown`. In plain JavaScript there is
no check at all. In Rust every `match` on `Status` in the whole program is checked, not only the one you
remembered to update, so a new variant produces one compile error for each place that must change. Put the
behaviour of an enum in methods like `label`. Data from outside the program, such as JSON, gets this guarantee
only once it has been parsed into the enum: with serde (Chapter 15.1) an unknown name fails while it is read.

### `_`: The Wildcard That Switches the Check Off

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

The same `switch` in JavaScript, with a `default` that returns `"Inactive"`, behaves the same way: a new status
quietly takes the fallback, with no error and no warning. `_` is the right tool when the value really can be
anything, such as a string or a number (`match day { "sat" | "sun" => true, _ => false }`), because you cannot
list every case. On your own enums, prefer listing every variant and leaving `_` out: the compiler will then
tell you where a new variant must be handled. Note that `_` does not bind the value: name the arm `other` if the arm needs it.

### No `null`, No "Cannot read properties of undefined"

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

Not even `ada.email` can be read directly, because its type is `Option<String>` whether or not Ada has an email.
So the `TypeError` above has no Rust counterpart: no access can hit a missing value by accident. And `unwrap_or`
is Rust's `??`: it replaces only `None`. No operator in Rust does what `||` does, because nothing is falsy:
`Some(0)` and `Some("")` are values, so that bug cannot be written.

### Combinators and `?` in a Function That Returns an `Option`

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

Nothing runs on a `None`: `and_then` and `filter` pass it along untouched, as `?.` does in JavaScript. The
difference is that the compiler makes you start with an `Option` (`HashMap::get` returns one, Chapter 5) and
handle it at the end. `?` writes the early return for you: if the `Option` is `Some`, you get the value inside;
if it is `None`, the function returns `None` at once. It only works in a function whose return type is an
`Option` — in `main`, which returns nothing, a line such as `let value = saved?;` is a compile error (`E0277`).
Use `?` when a `None` should end the function, and the combinators when a chain should read as one expression.
In `map_or`, the default and the function's result must have the same type, hence `"Empty".to_string()`.
`ok_or` turns a `None` into an error value, a `Result`; Chapter 9 covers that type and `?` on it.

### No `unwrap()` in Production Code

`unwrap()` hands you the value or crashes: on a `None` it panics. `expect("…")` is the same crash with your
own message. Both are fine in tests and in small examples; in production code they are the same bet as
`order.user.name` without `?.` above. Prefer `match`, `if let`, `?` or the combinators. Despite their names,
`unwrap_or`, `unwrap_or_default` and `unwrap_or_else` never panic: they return a default instead.

### Quick Reference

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

***
