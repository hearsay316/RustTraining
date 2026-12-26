## Essential Crates for JavaScript Developers

> **What you'll learn:** which crates do the work of the npm packages you use every day; how to read and
> write JSON with `serde` and `serde_json` (`#[derive(Serialize, Deserialize)]`, `serde_json::from_str`,
> `to_string_pretty`, `#[serde(rename_all)]`, `Option` for optional fields, `#[serde(tag = "kind")]`); how
> to make an HTTP request with `reqwest` and start a server with `axum`.
>
> **Difficulty:** 🟡 Intermediate

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **npm**: the package manager of JavaScript, that is, the butler that downloads packages for you and
>   keeps track of them. The **packages** it manages are pieces of code that someone else has written and
>   published, ready to be used as they are.
> - **crate**: the Rust word for what npm calls a package. Same idea: on the JavaScript side it is called a
>   package, on the Rust side a crate. To keep the two apart, this chapter says crate for everything from
>   Rust, and package only for a package from npm.
> - **JSON**: a format for writing data as text. It looks like a JavaScript object, for example
>   `{"id": 7, "name": "Ada"}`. It is the most common format for data that programs pass to each other.
> - **Serialization**: packing a value of your program (a struct, for example) into text or bytes, so that
>   it can be stored or sent over the network. **Deserialization** is the way back: unpacking the text into
>   a value of your program again.
> - **`serde`**: the crate in Rust that is all about "how to pack, how to unpack". It knows no concrete
>   format by itself and needs a partner: **`serde_json`** takes care of JSON.
> - **`#[derive(Serialize, Deserialize)]`**: a marker written above a struct that makes the compiler write
>   the "packing" (`Serialize`) and "unpacking" (`Deserialize`) code for it (`derive` is the derive macro
>   of Chapter 12.1).
> - **Struct**: a type that holds several related pieces of data together, the Rust counterpart of a
>   JavaScript object; each piece inside is called a **field**. An **enum** is a box that says "one of
>   these": a value is exactly one of the cases listed.
> - **`Option`**: the type for "the box may hold something, or nothing": `Some(value)` when there is
>   something, `None` when there is not.
> - **HTTP**: the rules browsers and servers use to talk to each other on the network. One side sends a
>   **request**, the other answers with a **response**. The program that stays up, waits for others to ask
>   and does nothing but answer is the **server**; the side that asks is the **client**.
> - **`reqwest`**: the crate for sending HTTP requests in Rust, that is, a client. **`axum`**: the crate
>   for writing servers in Rust, programs that answer HTTP requests.

You know the language now, but not yet its ecosystem: which crate replaces `axios`, which one replaces
`express`? This chapter gives you the map, then covers JSON and HTTP, the two things most programs do.

### A Crate Map for npm Users

Some of what npm gives you is built into Rust and cargo; for the rest there is usually one crate that
most people use. These are the ones you are most likely to reach for:

> **📖 Glossary** (terms of this section)
> - **Dependency**: a package or crate written by someone else that your program uses. "Adding a
>   dependency" means "using one more ready-made package or crate".
> - **`axios`**: a JavaScript package for sending HTTP requests. **Express**: the package most commonly
>   used for writing servers in JavaScript.
> - **zod**: a package that checks the shape of data. You write a "specification" first, and data that does
>   not fit it is turned away.
> - **lodash**: a big bag of ready-made little functions for arrays and objects.
> - **date-fns, dayjs**: two packages for handling dates and times.
> - **commander, yargs**: two packages for parsing command-line arguments when you write a command-line
>   tool.
> - **Jest, Vitest**: two test frameworks, that is, tools that help you write tests and run them.
> - **uuid**: a package that generates "universally unique identifiers". An identifier is a string of
>   characters that is almost never repeated, often used as an id number for each piece of data.
> - **Event loop**: the dispatcher in JavaScript that puts things in a queue and deals with them one at a
>   time.
> - **pino, winston**: two packages for writing logs. A log is the record a program keeps of what happened
>   while it ran.
> - **`RegExp`**: regular expressions — a notation that uses symbols to describe "what the text looks
>   like", used to find and match text.
> - **Structured logging**: every log line carries fixed columns (time, level, event name) instead of being
>   a free-form piece of text, which makes it easy for programs to search and count them.
> - **Iterator**: a conveyor belt that hands out one item at a time. The Rust standard library has a large
>   set of methods that hang off the belt (Chapter 12).
> - **Async and runtime**: async means "start something and do not stand there waiting for it; come back
>   and deal with it when there is a result". Async code does not run by itself: a runtime has to push it
>   along behind the scenes, like the service counter that chases up orders (Chapter 13.1).
> - **Route**: an entry that says "a request like this goes to this function".
> - **`Err`**: the half of `Result` that means "it failed"; the other half is `Ok`.

| In JavaScript you use | In Rust you use |
|---|---|
| `fetch` (built in), axios | `reqwest` — an HTTP client |
| Express | `axum` — an HTTP server with routes |
| `JSON.parse`, `JSON.stringify` (built in) | `serde` with `serde_json` — JSON checked against your types |
| zod | `serde` — the struct is the schema; data that does not fit it is an `Err` |
| lodash | iterator methods of the standard library (Chapter 12); `itertools` for a few extras |
| `Date` (built in), date-fns, dayjs | `chrono` or `time` |
| commander, yargs | `clap` (Chapter 2) |
| Jest, Vitest | `cargo test`, built into cargo (Chapter 14.1) |
| uuid | `uuid` |
| the event loop (built in) | `tokio`, the async runtime (Chapter 13.1) |
| `throw` and error classes | `thiserror` and `anyhow` (Chapter 9) |
| `console.log` (built in), pino, winston | `tracing` — structured logging |
| `RegExp` (built in) | `regex` |
| `Math.random` (built in) | `rand` |

Crates are published on https://crates.io and documented on https://docs.rs; Chapter 8.1 shows how to
add one with `cargo add`. The rest of this chapter covers `serde`, `reqwest` and `axum`.

***

## Serde Deep Dive: JSON for JavaScript Developers

> **📖 Glossary**
> - **TypeScript**: a way of writing JavaScript with type annotations: you can state the type of every
>   value in the code and let the compiler check it for you. The `interface` and `as` in the code below are
>   TypeScript.
> - **Interface**: the TypeScript way of describing "which fields an object should have, and of which
>   types". It is only a note for the compiler; once the program runs, it no longer exists.
> - **`as` assertion**: writing `value as Type` means "trust me, it is this type". It is a promise, and
>   nothing is checked.
> - **Key and value**: every entry in JSON and in a JavaScript object is a "name: value" pair. The name is
>   the **key**, for example `"email"`; what follows it is the **value**. An **array** is a list of values
>   in order, for example `[1, 2, 3]`.
> - **API**: the "service window" a program opens to other programs. Here it means the URL of a web site
>   that is meant for programs and answers with data.
> - **Feature**: a small part of a crate's functionality that can be switched on or off on its own.
>   Features you do not need stay off, and compiling is faster.

> **💡 Analogy**
> Think of a struct as a form printed with fixed fields. Writing JSON is like reading the form out as a
> string of text, so that it fits into an envelope and can be mailed (packing); reading JSON is like
> filling in the form again from that string (unpacking). In JavaScript the letter that arrives is read
> out and copied into the form just the same, but nobody checks whether what is written in matches the
> fields. In Rust the fields of the form are fixed, and unpacking checks them one by one: whatever does not
> match is not accepted.
>
> In program terms: the form is the struct; packing is serialization and unpacking is deserialization; the
> rules of the one-by-one check are written in the definition of the struct, and `serde` carries them out.

In JavaScript, JSON has no connection to your types: `JSON.parse` gives you an object, and an interface
or an `as` cast is only a promise. In Rust the struct decides what a read accepts and what a write produces.
`serde` turns a struct or an enum into data and back, `serde_json` speaks JSON, and the `derive` feature
switches on `#[derive(Serialize, Deserialize)]`. Make a project and add the crates this chapter needs:

```bash
$ cargo new crates-demo
$ cd crates-demo
$ cargo add serde --features derive
$ cargo add serde_json
$ cargo add tokio --features full
$ cargo add reqwest --features json,query
$ cargo add axum
```

The lists after `--features` in these commands are the features you switch on along with the crate, such as
`derive` for `serde`. The five crates are all added at once, and the first examples do not use all of them,
so a recent cargo (1.100 at the time of writing) warns about an `unused dependency` (a dependency that is
declared but not used yet) during the build. These warnings change nothing about the run; they go away once
a later example uses the crate, so do not follow their advice and delete it.

### A Struct Instead of an Interface

```ts
// TypeScript — an interface describes the shape; JSON.parse does not check it
interface User {
  id: number;
  fullName: string;
  email?: string;            // optional: the key may be missing
  tags?: string[];           // optional too: missing, or an array of strings
  isActive: boolean;
}
const text = '{"id": 7, "fullName": "Ada Lovelace", "isActive": true}';
const user = JSON.parse(text) as User;       // `as` is a promise to the compiler, not a check
console.log(user.fullName);                  // Ada Lovelace
console.log(user.email, user.tags);          // undefined undefined
console.log(JSON.stringify(user));           // {"id":7,"fullName":"Ada Lovelace","isActive":true}
console.log(JSON.stringify(user, null, 2));  // the same data, indented by two spaces
```

```rust
// Rust — the struct is the schema: serde reads the JSON into it and writes it back
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]           // Serialize: struct → JSON; Deserialize: JSON → struct
#[serde(rename_all = "camelCase")]          // full_name and is_active become fullName and isActive
struct User {
    id: u32,
    full_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]   // None: leave the key out, like an undefined property
    email: Option<String>,                              // key missing or null: None
    #[serde(default)]                         // key missing: an empty Vec, like a default of []
    tags: Vec<String>,
    is_active: bool,
}

fn main() -> Result<(), serde_json::Error> {
    let text = r#"{"id": 7, "fullName": "Ada Lovelace", "isActive": true}"#;
    let user: User = serde_json::from_str(text)?;        // JSON.parse, but checked against the struct
    println!("{}", user.full_name);                      // Ada Lovelace
    println!("{:?} {:?}", user.email, user.tags);        // None []
    println!("{}", serde_json::to_string(&user)?);       // {"id":7,"fullName":"Ada Lovelace","tags":[],"isActive":true}
    println!("{}", serde_json::to_string_pretty(&user)?);   // like JSON.stringify(user, null, 2)
    Ok(())
}
```

What the Rust code above does: the same as the TypeScript side, step for step, with one difference: the
JSON it writes has one extra entry, `"tags":[]`. On the Rust side `tags` is not "may be missing" but
"missing means an empty list". `#[derive(Serialize, Deserialize)]` makes the compiler write the conversion
both ways (Chapter 12.1). `serde_json::from_str` is `JSON.parse` with one difference: it returns `Err` not
only for text that is not JSON, but also for JSON that does not fit the struct — a missing `isActive`, or a
string where `id` should be a number. Keys the struct does not have, such as `"role"`, are simply ignored.

- **Names.** Web APIs use camelCase, Rust code uses snake_case. `#[serde(rename_all = "camelCase")]` renames
  every field in both directions; for one field, write `#[serde(rename = "createdAt")]` above it.
- **Optional fields.** `email: Option<String>` is `email?: string`: a missing key or `"email": null` gives
  `None`. Without `skip_serializing_if`, writing would turn `None` into `null`.
- **Defaults.** `#[serde(default)]` gives `tags` an empty `Vec` when its key is missing; `null` stays an error.

### A Default Value for Missing Fields

> **📖 Glossary** (terms of this section)
> - **`null` and `undefined`**: the two JavaScript ways of saying "there is no value here". `null` is the
>   data stating outright that there is nothing; `undefined` means it was never mentioned at all, for
>   example an object without that property.
> - **`NaN`**: Not a Number. In JavaScript, adding `undefined` to a number gives you this; the program does
>   not complain and goes on calculating with it.
> - **Nullish coalescing operator (`??`)**: read it as "if the left side is `null` or `undefined`, use the
>   right side".

In the last example `email` may be missing, and a missing `tags` counts as an empty list. Real data is
messier: some fields are there one time and gone the next, and some simply say `null`. JavaScript has no
single place to write down "what to do when it is missing"; you patch it up yourself every time you read
the value.

```js
// JavaScript — a missing field can only be patched up, one place at a time
const book = JSON.parse('{"title": "Learn Rust", "pages": null}');
const pages = book.pages ?? 100;        // ?? reads as "if the left side is null or undefined, use the right side"
console.log(pages + 100);               // 200

const other = JSON.parse('{"title": "Rust in Action"}');
console.log(other.pages ?? 100);        // 100 — another object, so you patch it again

const forgot = JSON.parse('{"title": "The Rust Book"}');
console.log(forgot.pages + 100);        // NaN — this time it was forgotten: the result is no longer a number
```

```rust
// Rust — the default is written on the struct: write it once, and it counts for every read from then on
use serde::{Deserialize, Serialize};

fn default_pages() -> u32 {               // called by serde when the pages key is missing
    100
}

#[derive(Serialize, Deserialize)]
struct Book {
    title: String,
    #[serde(rename = "type")]             // the JSON key is type; type is a Rust keyword and cannot be a field name
    kind: String,
    #[serde(default = "default_pages")]   // key missing: call default_pages() and use what it returns
    pages: u32,
    #[serde(default)]                     // key missing: the default of Vec, which is an empty list
    tags: Vec<String>,
}

fn main() -> Result<(), serde_json::Error> {
    let text = r#"{"title": "Rust in Action", "type": "book"}"#;   // no pages and no tags
    let book: Book = serde_json::from_str(text)?;
    println!("{} {} {}", book.pages, book.tags.len(), book.kind);   // 100 0 book
    println!("{}", serde_json::to_string(&book)?);   // {"title":"Rust in Action","type":"book","pages":100,"tags":[]}

    // the key is there and the value is null: that does not count as missing, so the default does not apply
    let nulled = r#"{"title": "Learn Rust", "type": "book", "pages": null}"#;
    if let Err(error) = serde_json::from_str::<Book>(nulled) {
        println!("{error}");   // invalid type: null, expected u32 at line 1 column 53
    }
    Ok(())
}
```

What the Rust code above does: what differs from the JavaScript version is that "what to do when it is
missing" is written on the struct, once. From then on, whoever reads this struct fills the gaps by the same
rule. To stay with the form analogy: a default is a line of small print added next to a field when the form
is printed — "count as 100 if left blank" — so that nobody filling in the form has to remember it.

- **The type's own default.** `#[serde(default)]` means "when the key is missing, use the default value of
  the field's type": for `Vec` an empty list, for `String` an empty string, for a number 0.
- **A default you choose.** If you want 100 rather than 0, write a function yourself and give its name to
  serde with `#[serde(default = "default_pages")]`. The function name goes in quotes.
- **`null` is not "missing".** `default` only applies when the key is missing. With `"pages": null` the key
  is there, so the last lines still cannot read it in, and the error is a type error. To accept both
  "missing" and "written as `null`", change the type to `Option<u32>`: both are read as `None`, and
  `unwrap_or(100)` fills it in.

One more thing to notice: the JSON key is called `type`, and `type` is a Rust keyword (Chapter 2.1), so it
cannot be a field name. That is why the field is called `kind`, with a line `#[serde(rename = "type")]`
saying "in the JSON this field is called `type`". Use the same trick for keys with a hyphen in them (such as
`"isbn-13"`) and for keys that happen to be keywords (`type`, `use`, `ref`).

### An Enum Instead of a Discriminated Union

> **📖 Glossary**
> - **Discriminated union**: a TypeScript construct. It lists objects with different fields as "one of
>   these", and a field they all share (here `kind`) tells you which one you have.

> **💡 Analogy**
> What a train ticket has printed on it, "high-speed" or "stopping service", is its kind. Once you see the
> kind, you know which fields the ticket should have. If someone hands you a ticket that says "rocket", the
> ticket system has no such ticket at all: it should refuse it, not force it into one of the kinds it does
> have.
>
> In program terms: the ticket is a JSON object; the kind is the value of the `"kind"` entry; the fields
> of each kind of train are one variant of the enum; "refusing it" is `from_str` returning an `Err`.

```ts
// TypeScript — a discriminated union: the `kind` value says which other fields exist
type Shape =
  | { kind: "circle"; radius: number }
  | { kind: "rectangle"; width: number; height: number };

const text = '{"kind": "circle", "radius": 2}';
const shape = JSON.parse(text) as Shape;     // trusted, never checked
if (shape.kind === "circle") {
  console.log(shape.radius);                 // 2
}
const other = JSON.parse('{"kind": "triangle", "size": 2}') as Shape;
console.log(other.kind);                     // triangle — nothing objected
```

```rust
// Rust — an enum with a tag: the same JSON, and a name that matches no variant is an error
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]     // {"kind": "circle", "radius": 2.0}
enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
}

fn main() {
    let text = r#"{"kind": "circle", "radius": 2}"#;
    let shape: Shape = serde_json::from_str(text).unwrap();        // like the `as Shape` cast, but checked
    println!("{}", serde_json::to_string(&shape).unwrap());        // {"kind":"circle","radius":2.0}
    if let Err(error) = serde_json::from_str::<Shape>(r#"{"kind": "triangle", "size": 2}"#) {
        println!("{error}");   // unknown variant `triangle`, expected `circle` or `rectangle` at line 1 column 19
    }
}
```

What the Rust code above does: `#[serde(tag = "kind")]` writes the name of the variant into the
key `kind` and puts the fields next to it — exactly the shape of the TypeScript union; `rename_all =
"camelCase"` on the enum turns the variant names into camelCase, so `Circle` is written as `circle`.
Reading is where the two sides differ: `{"kind": "triangle", …}` matches no variant, so `from_str`
returns an `Err`, where the `as Shape` cast would have accepted it (Chapter 14: a type assertion only tells
the compiler to believe you, and then it does not check).

For JSON whose shape you do not know, parse into `serde_json::Value`, the type for "any JSON":
`payload["user"]["name"]` is a null `Value` when the key is missing, and `as_str()`, `as_u64()` and
`as_array()` return an `Option` in case the value has another type. Prefer a struct when you know the shape.

***

## HTTP: `reqwest` and `axum`

> **📖 Glossary**
> - **Standard library**: the basic code that comes with Rust itself; nothing to download.
> - **HTTPS and TLS**: HTTPS is HTTP with encryption added. TLS is the set of rules (the protocol) for that
>   encryption; OpenSSL and rustls are two libraries that implement those rules.
> - **Header file**: the "interface manual" that comes with a library written in C (another programming
>   language). Some Rust crates need to read one while compiling.

> **💡 Analogy**
> An HTTP request is like ordering in a restaurant. You (the client) write down what you want on a slip and
> hand it over: that is the request. The kitchen (the server) cooks from the slip and brings the dish back:
> that is the response. The HTTPS version is like putting both the slip and the dish into a locked box
> before they are passed on: locking and unlocking take a special set of tools, and that set of tools is
> the TLS library.
>
> In program terms: writing the slip and waiting for the dish is `reqwest`; taking the slip and cooking is
> `axum`; the locking and unlocking tools are the TLS library, and since version 0.13 `reqwest` uses rustls
> for it.

The standard library has no HTTP, so both ends of a request come from crates: `reqwest` makes requests,
like `fetch`, and `axum` answers them, like Express. Both have async APIs, so both need `tokio` as the
runtime (Chapter 13.1); `.json()` needs the `json` feature of `reqwest`, and since 0.13 `.query()` the `query` feature.

Since version 0.13 `reqwest` encrypts HTTPS with rustls, a TLS library written in Rust. Up to 0.12 it used the
TLS library of the system — OpenSSL on Linux, which needs its header files to build — and a project on 0.12
switches to rustls with `cargo add reqwest@0.12 --no-default-features --features json,rustls-tls`.

### A Request Like `fetch`

> **📖 Glossary**
> - **`fetch`**: the function that JavaScript comes with for sending HTTP requests.
> - **`GET`**: a kind of HTTP request that means "give me the content of this URL"; also the most common
>   request method.
> - **Status code**: the three-digit number at the start of a response that says how it went: `200` is
>   success, `404` is "not found".
> - **Body**: the part of the response that actually holds the content, for example a piece of JSON.

> **💡 Analogy**
> You mail in an application, and the other side always sends back an envelope: stamped on it is a number
> (the status code), and on the sheet inside is the content (the body). Whether the number says "accepted"
> or "no such person", the envelope is delivered just the same; it is not dropped on the way because the
> number is a bad one. `fetch` is like that: whatever the number, it hands you the envelope; whether to
> treat a bad number as a failure is your own decision.
>
> In program terms: the number on the envelope is the status code, which you look at with `status()`; the
> sheet is the body; "treating a bad number as a failure" is `error_for_status()?`.

```js
// JavaScript — fetch resolves for every status; response.json() returns whatever the body says
async function main() {
  const response = await fetch("https://jsonplaceholder.typicode.com/users/1");
  if (!response.ok) throw new Error(`HTTP ${response.status}`);   // a 404 does not reject by itself
  const user = await response.json();                             // any JSON: nothing checks its shape
  console.log(user.id, user.name, user.email);                    // 1 Leanne Graham Sincere@april.biz
}
main();
```

```rust
// Rust — reqwest: the same request; .json() checks the body against the struct
use serde::Deserialize;
use std::error::Error;

#[derive(Deserialize)]                   // Deserialize only: the program reads users, it never writes one
struct User {
    id: u32,
    name: String,
    email: String,
}

#[tokio::main]                           // an async main needs the tokio runtime (Chapter 13.1)
async fn main() -> Result<(), Box<dyn Error>> {
    let url = "https://jsonplaceholder.typicode.com/users/1";
    let response = reqwest::get(url).await?.error_for_status()?;    // a 404 becomes an Err
    println!("{}", response.status());                             // 200 OK
    let user: User = response.json().await?;                       // like response.json(), but checked
    println!("{} {} {}", user.id, user.name, user.email);          // 1 Leanne Graham Sincere@april.biz
    Ok(())
}
```

A word of warning first: both blocks above (the JavaScript one and the Rust one) have a `main` of their own,
and running them really does go onto the network, to ask the test site in the URL for data, so connect your
computer first. Offline they do not print what the comments say: the Rust program's `main` gets an `Err`,
prints a line `Error: …` and ends (Chapter 9 showed that this is how a `main` that returns `Err` finishes);
the JavaScript one fails with a `fetch failed` error.

The output in the comments is a sample: the service answers with whatever it has today. As with `fetch`,
a `404` is not a failure: `reqwest::get` hands you the response and you look at `status()` yourself, or
write `error_for_status()?`, the one-line version of `if (!response.ok) throw …`. The difference is in
the body: `response.json()` gives you whatever the text says, while `response.json().await?` typed as
`User` does what `from_str` did above — a body that is not JSON, or does not fit the struct, is an `Err`.

Every failure is the same `reqwest::Error`, and `Box<dyn Error>` in `main` lets `?` work on all of them
(Chapter 9). For more than a plain `GET`, keep a `reqwest::Client`:
`client.get(url).query(&[("page", "2")]).send().await?` adds a query string, `.header("authorization", token)`
a header, and `client.post(url).json(&new_user).send().await?` sends a struct with `Serialize` as a JSON body.

### Requests with Query Parameters and Headers

> **📖 Glossary** (terms of this section)
> - **Query string**: the part of a URL after the question mark, for example `?userId=1&_limit=3`. Each entry
>   in it (such as `userId=1`) is a **query parameter**, written as "name=value", with several joined by
>   `&`; they tell the server "which part of the data I want".
> - **`URLSearchParams`**: the JavaScript tool for building a query string. Give it an object and it puts
>   together text such as `userId=1&_limit=3` for you.

The `.query()` and `.header()` of the previous paragraph, written out in full. On the JavaScript side
`fetch` does neither of these for you: you build the query string yourself with `URLSearchParams` and attach
it to the URL, and the headers go into an object. reqwest makes each of them a method. This example needs the
network too. Unlike the earlier examples, which carry their own `main`, the book does not put `main` and the
function into one code block here: the block below only has the function `print_posts`; the `main` that calls
it is in a plain-text block further down (it looks like a code block, only the text is all one colour), and
you need to copy both. The test site has 100 posts in all; this example only asks for the first 3 by user 1:

```rust
// Rust — reqwest: a query parameter and a header are one method call each; .json() checks every item against the struct
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]       // userId in the JSON is the field user_id
struct Post {
    user_id: u32,
    id: u32,
    title: String,
}

async fn print_posts() -> Result<(), Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();              // make a client and keep it for reuse
    let response = client
        .get("https://jsonplaceholder.typicode.com/posts")
        .query(&[("userId", "1"), ("_limit", "3")])   // ?userId=1&_limit=3 is appended to the URL
        .header("accept", "application/json")         // add a request header
        .send()                                       // only here is it really sent
        .await?
        .error_for_status()?;
    let posts: Vec<Post> = response.json().await?;    // the body is an array: every item is checked against Post
    for post in &posts {
        println!("{} {} {}", post.user_id, post.id, post.title);
    }
    Ok(())
}
```

The function prints these three lines (a sample; the data of the test site is fixed, so it comes out the same
every time):

```text
1 1 sunt aut facere repellat provident occaecati excepturi optio reprehenderit
1 2 qui est esse
1 3 ea molestias quasi exercitationem repellat qui ipsa sit aut
```

Three things to notice in this code:

- **Fill in the slip first, send at the end.** `client.get(url)` only starts filling in a request slip;
  nothing is sent at this point. The `.query(…)`, `.header(…)` that follow each change the slip, and each one
  hands the slip on to the next method; it is only at `.send()` that it really goes out, which is why the `?`
  is written after it.
- **You do not build the query string yourself.** `.query(&[("userId", "1"), ("_limit", "3")])` takes a
  list of "name, value" pairs, and reqwest turns them into a query string for you, like `URLSearchParams`.
  `&[…]` lets `query` borrow the list of pairs to read it (Chapter 7).
- **When the body is an array, the type is `Vec<Post>`.** Saying you want a `Vec<Post>` means every item
  of the array is checked against `Post`; if any one of them does not fit, the result is an `Err`. Each post
  on this site has several more fields such as `body`; keys that `Post` does not have are all skipped.

Many real APIs also ask you to show a pass: `.bearer_auth(token)` adds an `authorization` header to the
request whose value is `Bearer` followed by your token (a token is a string that proves who you are).

To run `print_posts` yourself: copy the whole code block above into `src/main.rs`, append the `main` below to
it, and run `cargo run`. If you copy only the function and not `main`, `cargo run` reports error `E0601`,
which says it cannot find the `main` function (`main` function not found in crate).

```text
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    print_posts().await?;
    Ok(())
}
```

### A Server Like Express

> **📖 Glossary**
> - **Handler**: the function that actually produces the response.
> - **`Router`**: the "book" in axum that holds all the registered routes.
> - **Port**: the number that gives each program on a machine a door of its own; port 3000 is one of them.
> - **Query string**: the part of a URL after the question mark, for example `?page=2`.
> - **Header**: extra information sent along with a request; each entry is a "name: value" pair.
> - **Middleware**: code that sits between "request received" and "the real handling", for example a check
>   of whether the caller has brought the right pass. In axum it is called a **layer**.

```js
// JavaScript — an Express route: read req.params, answer with res.json
import express from "express";

const app = express();
app.get("/users/:id", (req, res) => {
  const id = Number(req.params.id);                 // path parameters arrive as strings
  res.json({ id, name: id === 7 ? "Ada" : "unknown" });
});
app.listen(3000, () => console.log("Listening on http://localhost:3000"));
```

```rust
// Rust — the same route with axum: a handler is an async fn that returns the response
use axum::{extract::Path, routing::get, Json, Router};
use serde_json::json;

async fn user(Path(id): Path<u32>) -> Json<serde_json::Value> {    // /users/7 → id is 7
    let name = if id == 7 { "Ada" } else { "unknown" };
    Json(json!({ "id": id, "name": name }))         // res.json(…): json! builds a serde_json::Value
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/users/{id}", get(user));           // app.get("/users/:id", user); :id is written {id} in axum 0.8
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("Listening on http://127.0.0.1:3000"); // Listening on http://127.0.0.1:3000
    axum::serve(listener, app).await.unwrap();      // answers requests until you stop it with Ctrl+C
}
```

What the Rust code above does: the difference from Express is that a handler is a function that returns the
response: `Json(value)` sends any value with `Serialize`, like `res.json(value)`.
`Router::new().route(path, get(handler))` is `app.get(path, handler)`; `post`, `put` and `delete` from
`axum::routing` are there for the other methods.
`{id}` is what `:id` is in Express. The handler receives it as `Path(id): Path<u32>` — already a number — and
axum answers a path such as `/users/seven` with `400` by itself. `bind` and `axum::serve` are `async`, hence
`#[tokio::main]`.

Start the program with `cargo run` and open http://127.0.0.1:3000/users/7 in a browser: you get
`{"id":7,"name":"Ada"}`. This is the smallest useful server: shared state, reading a JSON body, error
responses and tests are what [Ch. 17 — Capstone Project: Build a URL Shortener API](ch17-capstone-project.md)
builds step by step; middleware (`tower` layers) is the topic of Chapter 15. The server keeps running and
does not end by itself; to run another program in the same terminal window, stop it first with Ctrl+C.

### Reading Query Parameters, Answering with a Struct

The last route used the `{id}` in the path. Another common kind of URL carries a query string, such as
`/search?q=rust&page=2`, which is what a search box submits. Express reads it from `req.query`:

```js
// JavaScript — Express reads query parameters: everything in req.query is a string, and checking it is up to you
import express from "express";

const app = express();
app.get("/search", (req, res) => {
  const keyword = req.query.q ?? "";            // ?q=rust → req.query.q is "rust"
  const page = Number(req.query.page ?? 1);     // no page: use 1; with one: turn "2" into 2
  res.json({
    keyword,
    page,
    results: page === 1 ? ["rust-lang.org", "docs.rs"] : [],
  });
});
app.listen(3000, () => console.log("Listening on http://localhost:3000"));
```

```rust
// Rust — axum: the query parameters are read into a struct too, and what goes back is a struct as well
use axum::{extract::Query, routing::get, Json, Router};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]                  // ?q=rust&page=2 → SearchParams { q: "rust", page: Some(2) }
struct SearchParams {
    q: String,                          // required: without it, 400
    page: Option<u32>,                  // optional: without it, None; with it, already a number
}

#[derive(Serialize)]                    // the page sent back: the field names are the keys of the JSON
struct SearchPage {
    keyword: String,
    page: u32,
    results: Vec<&'static str>,         // a list of texts hard-coded in the program
}

async fn search(Query(params): Query<SearchParams>) -> Json<SearchPage> {
    let page = params.page.unwrap_or(1);                 // like Number(req.query.page ?? 1)
    let results = if page == 1 { vec!["rust-lang.org", "docs.rs"] } else { vec![] };
    Json(SearchPage { keyword: params.q, page, results })
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/search", get(search));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3001").await.unwrap();
    println!("Listening on http://127.0.0.1:3001");   // Listening on http://127.0.0.1:3001 (the line the program prints)
    axum::serve(listener, app).await.unwrap();        // listens on port 3001 until you stop it with Ctrl+C
}
```

This server listens on port 3001, not on the 3000 of the previous example. Two programs cannot use the same
port at the same time: if the previous server is still running, it keeps port 3000 occupied, and a second
program that also wants 3000 stops with an error as soon as it starts (the message contains `AddrInUse`,
which means "this address is already in use"). On separate ports the two servers do not get in each other's
way. This one keeps running too: press Ctrl+C to stop it when you are done.

Run it with `cargo run` and open these URLs in a browser: the address is `http://127.0.0.1:3001` followed by
the path in the left-hand column. The responses look like this (the browser does not show the status code, so
it is added in the middle column):

```text
/search?q=rust            200   {"keyword":"rust","page":1,"results":["rust-lang.org","docs.rs"]}
/search?q=rust&page=2     200   {"keyword":"rust","page":2,"results":[]}
/search                   400   Failed to deserialize query string: missing field `q`
/search?q=rust&page=two   400   Failed to deserialize query string: page: invalid digit found in string
```

What the Rust code above does: what differs from the Express version is that someone else does the checking:

- **The query parameters are read into a struct.** `Query(params): Query<SearchParams>` is the same kind of
  thing as `Path(id): Path<u32>` in the previous example: a parameter of the handler whose job is to take one
  thing out of the request (Chapter 15 calls such parameters extractors). `Query<SearchParams>` hands the
  query string after the question mark to serde, which reads it as `SearchParams`, so `q=rust&page=2` becomes
  `SearchParams { q: "rust", page: Some(2) }`.
- **Requests that do not measure up are turned away by axum itself.** Without `q`, a required field is
  missing; with `page=two`, the text does not fit a `u32`. In both cases the handler never runs: axum answers
  `400` straight away, with the reason attached. Express answers both of these URLs with `200` all the same:
  for the first, `keyword` is the empty string; for the second, `Number("two")` is `NaN`, which `res.json`
  writes as `null` (this Express code was run once each on 4.22 and 5.3; the results were the same).
- **What goes back is a struct too.** The previous example hand-built a `Value` with the `json!` macro; here
  `SearchPage` is defined, given `#[derive(Serialize)]`, and wrapped in `Json(…)` to make the response.
  Whatever types the fields have, that is what the JSON looks like. The type of `results`, `Vec<&'static str>`,
  reads as "a list of texts that are hard-coded in the program and live for the whole run".

### Common Mistakes

The errors of this chapter come from two places: from serde while the program runs (the data does not fit),
and from the compiler at compile time (the types do not fit).

**Mistake 1: the JSON does not fit the struct.**

This is the error you meet most easily in this chapter. The check takes place while the program runs, so it
is not a compile error: `from_str` returns an `Err`. The next block tries out two common kinds of not fitting,
one after the other:

```rust
// Rust — the same struct, two pieces of JSON that do not fit: look at line and column in the message
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct User {
    id: u32,
    full_name: String,
    is_active: bool,
}

fn main() {
    let inputs = [
        r#"{
  "id": 7,
  "fullname": "Ada Lovelace",
  "isActive": true
}"#,                                   // piece 1: the key is misspelled — fullName, not fullname
        r#"{
  "id": "seven",
  "fullName": "Ada Lovelace",
  "isActive": true
}"#,                                   // piece 2: id should be a number, but it is written as a string
    ];
    for text in inputs {
        if let Err(error) = serde_json::from_str::<User>(text) {
            println!("{error}");
        }
    }
}
```

```text
missing field `fullName` at line 5 column 1
invalid type: string "seven", expected u32 at line 2 column 15
```

You do not need to read the whole sentence; look at three things only:

1. **The first few words** say which kind of error it is. `missing field`: a required field is absent;
   `invalid type`: the value has the wrong type; `unknown variant`: the enum has no such value (seen above).
2. **The name in the middle** says who it concerns: `fullName`, `"seven"`, `u32`.
3. **The `at line N column N` at the end** says where serde stopped. Lines and columns are both counted
   from 1. When the type is wrong, it stops on the last character of the value at fault: line 2 of the
   second piece is `  "id": "seven",`, and the closing quote of `"seven"` is exactly column 15. When a field
   is missing, it stops on the closing brace at the end of the object: the `}` of the first piece is on line
   5, column 1 — the whole object has to be read before it can be sure that one entry is missing.

If the data is wrong, fix the data; if the struct is wrong, fix the struct. Here it is the data that is
wrong: correct the key name and the type:

```json
{
  "id": 7,
  "fullName": "Ada Lovelace",
  "isActive": true
}
```

With the corrections, hand this text to `from_str::<User>` in the program above, and what is read in is a
`User` with `id` 7, `full_name` `Ada Lovelace` and `is_active` `true`.

**Mistake 2: forgetting `#[derive(…)]`.**

```rust,ignore
// Rust — ❌ the struct is missing #[derive(Deserialize)] above it
use serde::Deserialize;

struct User {
    id: u32,
    full_name: String,
}

fn main() -> Result<(), serde_json::Error> {
    let user: User = serde_json::from_str(r#"{"id": 7, "full_name": "Ada"}"#)?;
    println!("{}", user.full_name);
    Ok(())
}
```

```text
error[E0277]: the trait bound `User: serde::Deserialize<'de>` is not satisfied
    --> src/main.rs:10:22
     |
  10 |     let user: User = serde_json::from_str(r#"{"id": 7, "full_name": "Ada"}"#)?;
     |                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
     |
help: the trait `Deserialize<'_>` is not implemented for `User`
    --> src/main.rs:4:1
     |
   4 | struct User {
     | ^^^^^^^^^^^
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `User` type
     = note: for types from other crates check whether the crate offers a `serde` feature flag
     … (a long list of other types follows, and a note that `from_str` is what requires the trait; left out here)
```

Look only at the arrows. The topmost arrow points at line 10, where the problem is; the error code `E0277`
means "this type does not have the ability required here". The arrow under `help:` points straight at
`struct User`, and the first line under it already tells you what to change: consider adding
`#[derive(serde::Deserialize)]` to your `User` type. Fixed:

```rust
// Rust — ✅ with the use and the derive added: the compiler writes the "unpacking" code for User
use serde::Deserialize;

#[derive(Deserialize)]
struct User {
    id: u32,
    full_name: String,
}

fn main() -> Result<(), serde_json::Error> {
    let user: User = serde_json::from_str(r#"{"id": 7, "full_name": "Ada"}"#)?;
    println!("{}", user.full_name);      // Ada
    Ok(())
}
```

If it is only `Serialize` you forgot, the error looks the same, except that the first line says that `User`
does not have the `Serialize` list of abilities, and the arrow points at the `to_string` line. There is a
related error too: forgetting the `?` after `from_str`. The compiler reports `E0308` and says "expected
`User`, found `Result<_, Error>`": the box has not been opened yet; `User` is what is inside.

### Going Deeper: One List of Abilities for Three Crates

Looking back over this chapter, the three crates really do the same thing: `serde_json::from_str`, reqwest's
`.json()`, axum's `Query<SearchParams>` and `Json<SearchPage>` all mean "you give me a type, and I check the
data against it". The reason given with the `400` above says that the field `q` is missing, in exactly the
same words as the error when reading JSON (`missing field` both times). Why is that?

> **💡 Analogy**
> A small factory ships goods out. It does not care whether a parcel goes by sea, by air or by courier: it
> packs and labels everything by one nationwide list. Three shipping companies take the parcels, look only
> at that label, and treat a parcel from anyone the same way. Any item that was not packed according to the
> list is turned away at the receiving counter, whichever company it was handed to.
>
> In program terms: the factory is the struct you write; the shared list is the two lists of abilities,
> `Serialize` and `Deserialize` (traits, Chapter 10); "packing by the list" is the code that
> `#[derive(Serialize, Deserialize)]` makes the compiler write for you (derive macros were covered in
> Chapter 12.1); the three shipping companies are `serde_json`, `reqwest` and `axum`; "turned away at the
> receiving counter" is the `Err` you get when data cannot be read in, or the compile error when
> `#[derive(…)]` is missing.

reqwest and axum do not read JSON themselves. They only carry the data over and leave all the checking to
serde: reqwest says "here is the response body, please unpack it as `Post`"; axum says "here is the query
string, please unpack it as `SearchParams`", and also "pack `SearchPage` into JSON, I want to send it back".
The line `#[derive(…)]` you write on a struct tells serde "this type can be packed and unpacked", so all
three crates know it. A query string (`q=rust&page=2`) looks nothing like JSON, yet `SearchParams` uses the
very same `#[derive(Deserialize)]`.

This approach has one condition: you must know the shape of the data in advance. If you do not — say an API
answers with a dozen kinds of message, with more to come, each with different fields — it is hard to write
the structs ahead of time. JavaScript has no such worry, because the object `JSON.parse` gives back does not
have to be known first:

```js
// JavaScript — the object JSON.parse gives back is "look at whichever key you like" to begin with
const text = '{"name": "Ada", "age": 36, "tags": ["math", "computing"]}';
const data = JSON.parse(text);
console.log(data.name, data.age);            // Ada 36
console.log(data.tags[0]);                   // math
console.log(data.hobby);                     // undefined — no such key
console.log(typeof data.name === "number");  // false — to learn a value's type, you have to ask yourself
```

```rust
// Rust — Value when the shape is not known: it holds any JSON, but you have to ask field by field
use serde_json::Value;

fn main() -> Result<(), serde_json::Error> {
    let text = r#"{"name": "Ada", "age": 36, "tags": ["math", "computing"]}"#;
    let data: Value = serde_json::from_str(text)?;

    println!("{}", data["name"]);                       // "Ada" — printed the way JSON writes it, so with the quotes
    println!("{}", data["name"].as_str().unwrap());     // Ada — asking: are you really a string? Yes, so hand it over
    println!("{:?}", data["age"].as_u64());             // Some(36) — a non-negative integer: handed over
    println!("{:?}", data["name"].as_u64());            // None — it is a string, not an integer
    println!("{}", data["hobby"]);                      // null — no such key: you get null, and nothing crashes
    println!("{}", data["tags"][0]);                    // "math" — arrays are indexed just the same
    Ok(())
}
```

What the Rust code above does: `serde_json::Value` is a type that comes with serde_json; think of it as "a
JSON value written in Rust": it can be an object, an array, a string, a number, `true` / `false` or `null`.
Nothing is checked against a specification while reading, so any JSON at all can be read in. The price is
that it guarantees nothing: a misspelled key (say `data["hoby"]`) is not an error, it only gives `null`; you
have to ask every value about its type first, with questions such as `as_str()` and `as_u64()`; what comes
back is an `Option`, and dealing with that is up to you. This is in fact the situation of a JavaScript object.
One more thing: the keys of an object inside a `Value` are sorted by default (roughly alphabetical, with
uppercase letters before lowercase), so reading a piece of JSON into a `Value` and writing it back out may
put the keys in a different order from the original.

So the rule is: whenever you know the shape beforehand, use a struct and let serde check for you; only use
`Value` when the shape really is uncertain. The two can be combined as well: write the parts with a fixed
shape as structs, and catch only the small item that varies with a `Value`.

> 📌 **See also**: [Ch. 15 — Migration Patterns and Case Studies](ch15-migration-patterns-and-case-studies.md) rewrites
> JavaScript patterns in Rust, an Express route among them;
> [Ch. 16.2 — Rust Tooling for JavaScript Developers](ch16-2-rust-tooling-ecosystem.md) compares the tools.
> The crates are documented at https://serde.rs, https://docs.rs/reqwest and https://docs.rs/axum.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Reading JSON with Optional Fields</strong> (click to expand)</summary>

**Challenge**: The API of a book service answers you with two pieces of data:

```json
{"title": "Learn Rust", "subtitle": null, "pageCount": 320}
```

```json
{"title": "Rust in Action", "translator": "Ming Li"}
```

Write the struct `Book` that matches them, read both pieces in, and write the second book back out as JSON.

1. The struct carries `#[derive(Serialize, Deserialize)]` and has four fields: `title` (`String`),
   `subtitle`, `pages` (`u32`) and `translator`. `subtitle` and `translator` are "may be missing, and may
   also be `null`" fields.
2. The JSON key is `pageCount` and the field name is `pages`: find a way to make them match.
3. A missing `pages` counts as 100 (write a default-value function yourself).
4. Read both pieces of JSON as `Book` and print the `title` and `pages` of each book.
5. Write the second book out with `to_string_pretty`, leaving out the fields whose value is `None`.

<details>
<summary>🔑 Solution</summary>

```rust
use serde::{Deserialize, Serialize};

fn default_pages() -> u32 {
    100
}

#[derive(Serialize, Deserialize)]
struct Book {
    title: String,
    #[serde(skip_serializing_if = "Option::is_none")]   // the value is None: leave this field out when writing
    subtitle: Option<String>,
    #[serde(rename = "pageCount")]                      // the JSON key is pageCount
    #[serde(default = "default_pages")]                 // key missing: use 100
    pages: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    translator: Option<String>,
}

fn main() -> Result<(), serde_json::Error> {
    let first: Book = serde_json::from_str(r#"{"title": "Learn Rust", "subtitle": null, "pageCount": 320}"#)?;
    let second: Book = serde_json::from_str(r#"{"title": "Rust in Action", "translator": "Ming Li"}"#)?;
    println!("{} {}", first.title, first.pages);       // Learn Rust 320
    println!("{} {}", second.title, second.pages);     // Rust in Action 100
    println!("{}", serde_json::to_string_pretty(&second)?);   // writes title, pageCount (with the filled-in 100) and translator; subtitle is None, so it does not appear
    Ok(())
}
```

**Key takeaway**: `Option<T>` catches both "key missing" and "value is `null`"; `default` only handles "key
missing", and for another default value you write a function and hand it over; `rename` works in both
directions, reading and writing, so the key written out is still `pageCount`.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Writing a Struct for an API Response</strong> (click to expand)</summary>

**Challenge**: The test API `/users/1` answers with the data below (taken from a real response, with the
layout squeezed and only one entry kept from `company`). Write a struct for it, read the data in, and print a
sentence.

```json
{
  "id": 1, "name": "Leanne Graham", "username": "Bret", "email": "Sincere@april.biz",
  "phone": "1-770-736-8031 x56442", "website": "hildegard.org",
  "address": {
    "street": "Kulas Light", "suite": "Apt. 556", "city": "Gwenborough",
    "geo": { "lat": "-37.3159", "lng": "81.1496" }
  },
  "company": { "name": "Romaguera-Crona" }
}
```

1. Write two structs. `User` has `id` (`u32`), `name` (`String`), `address`, `phone` and `website`; the type
   of `address` is the other struct, `Address`, which has only `street` and `city`. `phone` and `website` may
   be missing, and may also be `null`.
2. The data has many more keys that are not in the structs, such as `username`, `email`, the `geo` inside
   `address`, and the whole of `company`. When reading, they should simply be skipped, without an error.
3. Use `serde_json::from_str` to read the JSON above as a `User`, and print the line
   `Leanne Graham lives in Gwenborough`.
4. Then read a piece of JSON you write yourself: with `id`, `name` and `address`, without `phone` and
   `website`. Check that both are read in as `None`.

<details>
<summary>🔑 Solution</summary>

```rust
use serde::Deserialize;

#[derive(Deserialize)]
struct Address {
    street: String,
    city: String,
}

#[derive(Deserialize)]
struct User {
    id: u32,
    name: String,
    address: Address,               // an object inside an object: catch it with another struct
    phone: Option<String>,
    website: Option<String>,
}

fn main() -> Result<(), serde_json::Error> {
    let text = r#"{
  "id": 1, "name": "Leanne Graham", "username": "Bret", "email": "Sincere@april.biz",
  "phone": "1-770-736-8031 x56442", "website": "hildegard.org",
  "address": {
    "street": "Kulas Light", "suite": "Apt. 556", "city": "Gwenborough",
    "geo": { "lat": "-37.3159", "lng": "81.1496" }
  },
  "company": { "name": "Romaguera-Crona" }
}"#;
    let user: User = serde_json::from_str(text)?;
    println!("{} lives in {}", user.name, user.address.city);   // Leanne Graham lives in Gwenborough

    let brief: User = serde_json::from_str(
        r#"{"id": 2, "name": "Ervin Howell", "address": {"street": "Victor Plains", "city": "Wisokyburgh"}}"#,
    )?;
    println!("{:?} {:?}", brief.phone, brief.website);           // None None
    Ok(())
}
```

**Key takeaway**: a struct can hold another struct, matching an object inside an object in the JSON; keys
that are not in the struct are skipped, so the API can send extra entries without causing an error; for a
field that may or may not be there, use `Option<T>`.

</details>
</details>

***
