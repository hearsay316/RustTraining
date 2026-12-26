## Migration Patterns and Case Studies

> **What you'll learn:** how a class, `extends` and Express middleware translate into Rust, which crate
> replaces which npm package, and how to rebuild three small programs with axum, clap and plain Rust.
>
> **Difficulty:** 🟡 Intermediate

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Migration**: rewriting a program written in JavaScript in Rust. A **migration pattern** is a recipe that comes up again and again while you do it: you see one JavaScript way of writing things, and you know which Rust way to reach for.
> - **Case study**: one complete small example, followed from its JavaScript version all the way to its Rust version. This chapter has three.
> - **Class**: the JavaScript construct that packs a few related pieces of data (the items of a cart, say) together with the functions that work on them.
> - **`extends`** (inheritance): lets a class use the code another class has already written, as it is. The subclass "inherits" from its parent class.
> - **Express**: the library people usually reach for to write a server on Node.js. A server is the program that keeps running, waits for someone to ask for something, and gives it when they do.
> - **Node.js**: the program that runs JavaScript outside the browser. Servers and command-line tools written in JavaScript both depend on it.
> - **TypeScript**: JavaScript with type annotations added (Chapter 10). The JavaScript side of the "Inheritance Becomes a Trait" section below is written in it.
> - **Middleware**: a piece of code that sits between "a request has arrived" and "the real work": a check that the sender carries the right pass, for example.
> - **crate**: Rust's "package": a library that someone else has written and you can use as it is, or a whole program.
> - **npm**: the package manager of JavaScript, in charge of JavaScript packages. The tool in charge of crates on the Rust side is called Cargo.
> - **axum**: a web framework for writing servers in Rust (it sets up the skeleton of the program and you fill in the logic); it does roughly the job of Express.
> - **clap**: the crate used in Rust to read command-line arguments; it does roughly the job of commander (a Node.js package that parses command-line arguments).

You know JavaScript, and by now you know most of Rust. What is missing is the bridge: faced with a
TypeScript file, which Rust shape do you reach for? Each pattern below answers that next to your code.

First, an analogy.

> **💡 Analogy**
> When you move house, your things are still the same things; each one just has a new place in the new
> home. The books went from the bedside to the shelf, the pots from the floor into a cupboard. An old
> friend visits for the first time and asks out of habit, "Aren't the scissors in the second drawer of the
> TV cabinet?" — and will not find them there. They have to learn where things go in the new home.
>
> In program terms: moving house is rewriting the program from JavaScript to Rust. The things are the
> data and the operations on it, and they themselves do not change; what changes is where they are kept
> and what they are called. A JavaScript `class` moves into Rust as "a struct plus an impl block";
> `extends` moves over and becomes a trait. This chapter is the "where it was in the old home, where it
> is in the new one" table.

### A Class Becomes a Struct and an `impl` Block

> **📖 Glossary**
> - **Constructor**: the function that runs by itself when you write `new Cart("Ada")`; its job is to build a new object and fill in the data.
> - **Method**: a function written inside a class and called with a dot, `cart.add("apple")` for example.
> - **Struct**: the Rust way of packing a few pieces of data together (Chapter 5).
> - **impl block**: the piece of Rust code that holds the methods of one struct.
> - **Associated function**: a function written inside an `impl` block whose first parameter is not `self`. You call it with `::`, as in `Cart::new`. It belongs to the type, not to one particular cart (Chapter 5).
> - **Module**: one of the files or sections Rust divides code into. Everything inside a module is, by default, for the module's own use only (Chapter 8).

A class bundles state with the methods that read and change it. Rust splits the two: the fields go
into a `struct`, the methods into an `impl` block, and the constructor becomes an associated function.

```js
// JavaScript — a class with a constructor, a private field and a method
class Cart {
  #items = [];                                // private: only the methods of this class can touch it
  constructor(user) { this.user = user; }
  add(item) {                                 // returns the new number of items
    this.#items.push(item);
    return this.#items.length;
  }
}
const cart = new Cart("Ada");
console.log(cart.add("apple"), cart.add("bread"));   // 1 2
```

```rust
// Rust — the fields go into a struct, the methods into an impl block, the constructor into new()
struct Cart {
    user: String,
    items: Vec<String>,            // private: a field without `pub` can only be used inside its module
}

impl Cart {
    fn new(user: &str) -> Self {   // the constructor: an associated function (Chapter 5)
        Cart { user: user.to_string(), items: Vec::new() }
    }

    fn add(&mut self, item: &str) -> usize {    // &mut self: the method changes the cart
        self.items.push(item.to_string());
        self.items.len()
    }
}

fn main() {
    let mut cart = Cart::new("Ada");        // `let mut`: the cart will be changed
    let first = cart.add("apple");
    let second = cart.add("bread");
    println!("{} {} {}", cart.user, first, second);   // Ada 1 2
}
```

What the Rust code above does: it first defines the struct `Cart`, which has two fields, `user` and
`items`. `impl Cart { … }` holds two functions. `new` is the constructor: it takes some borrowed text
(`&str`), uses `to_string()` to make a `String` of it, adds an empty `Vec`, and puts the two together
into a `Cart`, which it returns. `add` is a method: it pushes the item into `items` and returns the
length of `items`. In `main` the cart is built, `add` is called twice, and at the end the user name and
the two return values are printed: `Ada 1 2`.

A few differences are worth your attention:

- `new Cart("Ada")` becomes `Cart::new("Ada")`: `new` is not a keyword, just the usual name of the
  function that builds a value.
- `this` is `self`: `&mut self` lets a method change the cart, `&self` only read it, and the compiler
  enforces the difference — JavaScript makes no such check.
- The variable has to be `let mut cart`, or `cart.add(…)` does not compile: `add` changes the cart,
  which amounts to taking a mutable reference to it (Chapter 7).
- A field without `pub` is private to its module.

### Inheritance Becomes a Trait

> **📖 Glossary**
> - **Abstract class**: a class that is only partly written and deliberately leaves a few methods empty. You cannot `new` it directly; it can only be a parent class, and its subclasses fill in the empty methods.
> - **Subclass**: the class that `extends` another one, `Rect` in `class Rect extends Shape`.
> - **trait**: a list of abilities, saying "what you can do". When a type implements a trait, it can do the things on the list (Chapter 10).
> - **Default method**: a method that comes with a body inside the trait. A type that implements the trait can use it without writing it (Chapter 10).
> - **Trait object** (`dyn Trait`): a value of which you only know "it can do the things on the list", not exactly which type it is.

`extends` has two uses: sharing code between classes, and letting a function accept any subclass.
A trait does both: its default methods are the shared code, and `impl Trait` is the "any subclass" parameter.

```ts
// TypeScript — an abstract class holds the shared code; each subclass fills in the rest
abstract class Shape {
  abstract area(): number;                  // every subclass must write this method
  describe(): string { return `a shape of area ${this.area()}`; }   // written once, used by every subclass
}
class Rect extends Shape {
  constructor(public width: number, public height: number) { super(); }   // super() runs the constructor of Shape
  area() { return this.width * this.height; }
}
console.log(new Rect(3, 4).describe());     // a shape of area 12
```

```rust
// Rust — there is no `extends`: a trait holds the shared code, and each type implements it
trait Shape {
    fn area(&self) -> f64;                 // no body: every type that implements Shape writes this
    fn describe(&self) -> String {         // a default method, written once like describe() above
        format!("a shape of area {}", self.area())
    }
}

struct Rect {
    width: f64,
    height: f64,
}

impl Shape for Rect {
    fn area(&self) -> f64 {                // provides what the trait asks for
        self.width * self.height
    }
}

fn main() {
    let rect = Rect { width: 3.0, height: 4.0 };
    println!("{}", rect.describe());       // a shape of area 12
}
```

What the Rust code above does: `trait Shape` is a list of abilities. `area` has no body, so whoever
wants to be a `Shape` writes it themselves; `describe` has a body and is a default method. The struct
`Rect` declares two fields of its own, `width` and `height`. `impl Shape for Rect` fills in `area`.
`main` builds a 3 by 4 rectangle and calls `describe()`, which prints exactly what the TypeScript
version prints: `a shape of area 12`.

- `abstract area()` becomes a trait method without a body; `describe()` becomes a **default method**
  (Chapter 10); `class Rect extends Shape` becomes `impl Shape for Rect`.
- In Rust, fields are never inherited — `Rect` declares its own. So when many types need the same
  fields, put those in a small struct and give each type a field of that struct. This is called
  **composition**: instead of inheriting, you put things inside.
- A parameter `shape: Shape`, which accepts any subclass, becomes `shape: &impl Shape`; use
  `Box<dyn Shape>` when the concrete type is chosen at run time, or one list must hold different shapes.

> **💡 Analogy**
> Inheritance is like "a child uses the parents' whole tool set just like that": convenient, but when
> the parents replace a tool, the one in the child's hand changes with it, and the child cannot pick and
> choose. Composition is like "packing your own tool box with whatever you need": every tool in it
> stands on its own, and you can swap any one of them.
>
> In program terms: the parents' whole tool set is the parent class `Shape` and its methods. Rust has no
> way to "inherit a tool set": shared code lives in the trait's default methods, and whoever implements
> that list of abilities can use it. The tool box you packed yourself is the struct you declare; putting
> what you need into it as a field (a small struct, say) is composition.

### When the Parent Class Holds Data: Use Composition, Not Inheritance

> **📖 Glossary** (terms of this section)
> - **Composition**: instead of inheriting, you put what you need (a small struct with the shared data, for example) into your own type as a field.
> - **`Box<T>`**: an envelope that holds something of any size; whoever holds the envelope does not need to know how big the thing inside is (Chapter 10).
> - **`instanceof`**: a question you ask in JavaScript: "was this thing made by that class?" The answer is `true` or `false`.

The `Shape` above stores no data of its own, so one trait is enough. In a real project, though, a
parent class often comes with data — every product has a name and a price, say — and there is usually
more than one subclass, mixed together in one list. How do those two things translate to Rust? The
JavaScript way first.

```js
// JavaScript — the parent class stores the shared data and each subclass has its own; one array mixes different subclasses
class Product {
  constructor(name, price) {
    this.name = name;                  // the shared data lives in the parent class: the subclasses need not write it again
    this.price = price;
  }
  label() {                            // shared code: every subclass uses it as it is
    return `${this.name} ($${this.price}), ${this.describe()}`;
  }
  describe() {                         // the parent class does not know what it is: it leaves the answer to a subclass
    throw new Error("subclass must implement describe()");
  }
}
class Book extends Product {
  constructor(name, price, pages) {
    super(name, price);                // run the constructor of the parent class first: it stores name and price
    this.pages = pages;                // the book's own data
  }
  describe() { return `a book of ${this.pages} pages`; }
}
class Movie extends Product {
  constructor(name, price, minutes) {
    super(name, price);
    this.minutes = minutes;            // the movie's own data
  }
  describe() { return `a movie of ${this.minutes} minutes`; }
}
const cart = [new Book("Rust for beginners", 20, 300), new Movie("Ownership", 10, 120)];   // two different classes mixed in one array
for (const item of cart) console.log(item.label(), item instanceof Movie);
// Rust for beginners ($20), a book of 300 pages false
// Ownership ($10), a movie of 120 minutes true
```

```rust
// Rust — the class is split in two: the data is a struct, the methods are a trait; the shared data moves into a small struct
struct Info {                          // the two things the constructor of the parent class stored, moved into this small group
    name: String,
    price: u32,
}

trait Product {
    fn info(&self) -> &Info;           // a trait cannot hold data: it can only ask each type to hand over its group of Info
    fn describe(&self) -> String;      // no body: each type answers with its own data

    fn label(&self) -> String {        // the shared code is written once; it cannot read fields, only call the two methods above
        let info = self.info();        // borrow that group of data
        format!("{} (${}), {}", info.name, info.price, self.describe())
    }
}

struct Book {
    info: Info,                        // composition: not inheriting, but putting the shared data in as a field
    pages: u32,                        // the book's own data
}

struct Movie {
    info: Info,
    minutes: u32,
}

impl Product for Book {
    fn info(&self) -> &Info { &self.info }       // hand out a reference to the field info: borrow it, do not give away ownership
    fn describe(&self) -> String { format!("a book of {} pages", self.pages) }
}

impl Product for Movie {
    fn info(&self) -> &Info { &self.info }
    fn describe(&self) -> String { format!("a movie of {} minutes", self.minutes) }
}

fn main() {
    let cart: Vec<Box<dyn Product>> = vec![    // the list mixes two types: each item sits in a Box and counts only as one product
        Box::new(Book { info: Info { name: String::from("Rust for beginners"), price: 20 }, pages: 300 }),
        Box::new(Movie { info: Info { name: String::from("Ownership"), price: 10 }, minutes: 120 }),
    ];
    for item in &cart {
        println!("{}", item.label());           // Rust for beginners ($20), a book of 300 pages, then Ownership ($10), a movie of 120 minutes
    }
}
```

What the Rust code above does: the JavaScript `class Product` is split into two here. The data is the
struct `Info`, which has only the two fields `name` and `price` — exactly what the constructor of the
parent class used to store. The methods are the trait `Product`, which has three items. `info()` has no
body; each type uses it to hand out the group of `Info` it stores. `describe()` has no body either;
each type answers with its own data. `label()` is a default method, written once. `Book` and `Movie`
are two ordinary structs: each has an `info` field holding the shared data, and its own data, `pages`
or `minutes`, lives in its own struct as usual. The two `impl Product for …` blocks fill in the two
items of the list that have no body. In `main`, `cart` has the type `Vec<Box<dyn Product>>`: a list in
which every item sits in a `Box` and counts only as "one product", which is why a book and a movie
can sit together. The loop calls `label()` on each of them and prints exactly what the JavaScript
version prints.

- **Where the parent's fields go: composition.** A JavaScript subclass gets the fields of its parent
  through `extends`, just like that; Rust has no such thing. The way out is to move the shared fields
  into a small struct (`Info` here) and give each type a field of that struct. This is the composition
  from before: "pack your own tool box, and put in whatever you need".
- **A default method cannot read fields.** `label()` cannot say `self.name`: `Product` is a list of
  abilities, and it does not know which fields `Book` has inside. So the list gets one more item,
  `info()`, and each type hands out its data through it; `label()` then fetches it with `self.info()`.
  Those few extra lines are the price of not inheriting fields.
- **There is no `super`.** A JavaScript subclass can write `super.describe()` to call the version the
  parent class wrote; Rust has no such channel (Rust's `super::` is something else: it means the module
  one level up, Chapter 8). When a few types should share a piece of code, write it as a default
  method, or as an ordinary function that whoever needs it calls.
- **A list that mixes types uses `Box<dyn Trait>`.** A `Vec` holds only one type (Chapter 10), and
  `Book` and `Movie` are two. `Box<dyn Product>` reads as "a product in an envelope, one that can do
  what the `Product` list asks", and it holds both. A function that takes one type only can still
  write `&impl Product` for its parameter and need not switch to `dyn`; to mix different types in one
  place, you need `Box<dyn Product>`.
- **There is no counterpart to `instanceof`.** Through a `Box<dyn Product>` you can only call the
  methods on the list; there is no way to ask "are you a book or a movie?". If the program often has
  to act differently depending on "which kind is it", do not use a trait: use an enum and `match`
  (Chapter 6). Chapter 9 rewrote a few error classes as one enum, using exactly that.

### Middleware Becomes Composed Functions

> **📖 Glossary**
> - **Request** (`req` for short): the message a browser or another program sends to a server, meaning "I want what is at this address".
> - **Response** (`res` for short): what the server sends back. It starts with a **status code**: `200` means "success", `401` means "you did not identify yourself properly", `404` means "not found".
> - **Route**: the registration of "which address goes to which functions", the address `/report` for example.
> - **Handler**: the function that actually produces the response.
> - **JSON**: a common text format for data. `{"revenue":42}` means "the revenue is 42".
> - **Token**: a string of characters that only your own side knows; it works like a pass. Only with the right pass do you get to see the data.
> - **Arrow function**: a function written the `(req, res, next) => { … }` way, with the `function` keyword left out.

In Express, a middleware is a function `(req, res, next)` that may change the request, answer by
itself, or call `next()` to pass the request on; a route is a list of such functions. The same design
works in plain Rust: a handler is a function from a request to a response, and a middleware wraps one.

> **💡 Analogy**
> In a service hall, a visitor first gets past the guard at the door. The guard checks passes: with the
> wrong pass, the visitor is turned away at the door and never reaches the counter; with the right pass,
> the guard waves them in, and only then does the visitor walk up to the counter, where the clerk gives
> the answer. The hall can have two checkpoints as well: the first logs the visit, the second checks
> the pass, and only after both comes the counter.
>
> In program terms: the visitor is the request (`Request`), and the pass in their hand is the token
> (the `token` field); the guard is the middleware `require_token`, and the wave that says "go in" is
> `next()`; the clerk at the counter is the handler `report`. Two checkpoints and a counter, lined up,
> make `logger(require_token(report))`.

```js
// JavaScript — Express middleware between the request and the handler (`app` is an Express application)
const requireToken = (req, res, next) => {
  if (req.query.token !== "secret") {       // the value of ?token=… in the URL
    return res.status(401).json({ error: "missing token" });   // answer here: no next()
  }
  next();                                   // pass the request on to the next handler
};
app.get("/report", requireToken, (req, res) => res.json({ revenue: 42 }));
```

```rust
// Rust — a handler is a function from a request to a response; a middleware is a function that wraps one
struct Request {
    token: Option<String>,                 // the value of ?token=…, if there is one
}

fn require_token(next: impl Fn(&Request) -> (u16, String)) -> impl Fn(&Request) -> (u16, String) {
    move |req| match req.token.as_deref() {          // as_deref: Option<String> becomes Option<&str>
        Some("secret") => next(req),                 // the closure captures next, so it needs move
        _ => (401, String::from(r#"{"error":"missing token"}"#)),   // answer here: next is not called
    }
}

fn report(_: &Request) -> (u16, String) { (200, String::from(r#"{"revenue":42}"#)) }

fn main() {
    let app = require_token(report);         // one composed handler: the check, then the report
    let ok = Request { token: Some(String::from("secret")) };
    let denied = Request { token: None };
    for request in [&ok, &denied] {
        let (status, body) = app(request);
        println!("{status} {body}");          // 200 {"revenue":42}, then 401 {"error":"missing token"}
    }
}
```

What the Rust code above does: the `Request` struct has one field only, `token`: with a token it is
`Some(…)`, without one it is `None`. `require_token` is the middleware: it takes the handler inside it,
`next`, and returns a new function (a closure). When the new function receives a request it looks at
the token: with `"secret"` it hands the request to `next` unchanged, otherwise it answers `(401, …)`
itself. `report` is the real handler: it does not look at the request (which is why the parameter is
`_`) and simply returns `(200, …)`. What comes back is a pair: the status code and the body of the
response. In `main` the two layers are wrapped together into `app`, two requests are built — one with
the right token, one without — and both are handed to `app`, so `200 {"revenue":42}` is printed first
and `401 {"error":"missing token"}` after it.

- The request reaches `report` only if `require_token` did not answer first, as in the list of
  `app.get`.
- A second middleware is the same idea once more: `logger(require_token(report))`, with `logger`
  outermost.
- Two pitfalls. First, the closure is returned and has to go on living after the function has ended,
  so `next` must be moved into it with `move` (Chapter 12). Second, `as_deref()` turns
  `Option<String>` into `Option<&str>`, so that it can be compared with `"secret"` directly, without
  copying the string.

axum calls this a **layer**: `Router::layer` wraps every route added to the router before the call, and
`axum::middleware::from_fn` turns an `async fn` into one. Layers come from the `tower` crate.

***

## JavaScript to Rust Concept Mapping

> **📖 Glossary** (the JavaScript patterns this section mentions)
> - **Dependency**: something a piece of code relies on someone else to provide — "what time is it" relies on a clock.
> - **Constructor injection**: the class does not build its own dependencies; they are passed in through the constructor when the object is built.
> - **Singleton**: an object of which the whole program has only one, shared by everyone. **Module-level** means it sits at the top level of a file, inside no function.
> - **Fluent builder**: calling methods one after another, building an object up piece by piece. Every method returns "itself", so you can keep chaining.
> - **`EventEmitter`**: a "broadcasting station" in Node.js: others first register "tell me when this happens", and when it does, it notifies them one by one.
> - **Callback**: a function you hand over beforehand, for the other side "to call when the time comes".
> - **Channel**: a conveyor belt: you put in at one end and take out at the other (Chapter 13).
> - **`static`**: the value written after it exists for as long as the program runs, and there is only one of it.
> - **`OnceLock<T>`**: a slot in Rust's standard library that can be filled only once. The first time, you put a value in; from then on, whenever you ask, it only gives you the value that is already there.

**Constructor injection** — a dependency passed in through the constructor — becomes a type parameter
bounded by a trait, `struct Greeter<C: Clock>`, or a trait object `Box<dyn Clock>` chosen at run time
(Chapter 10). A **module-level singleton** becomes a `static` of type `OnceLock<T>`, whose
`get_or_init` fills the place on first use and returns a reference to the value. A **fluent builder**
stays a builder struct whose methods take `self` by value and return `Self`. An **`EventEmitter`**
has no counterpart: use a callback `impl Fn(&Event)` or `mpsc::channel` (Chapter 13).

| JavaScript / TypeScript | Rust | Explained in |
|---|---|---|
| `class` with a constructor and methods | `struct` + `impl` block, with a `new()` function | this chapter, [Ch. 5 — Data Structures and Collections](ch05-data-structures-and-collections.md) |
| `extends`, `interface` | a `trait`, with default methods for shared code | this chapter, [Ch. 10 — Traits and Generics](ch10-traits-and-generics.md) |
| a union type with data, such as a discriminated union | an `enum` whose variants carry data | [Ch. 6 — Enums and Pattern Matching](ch06-enums-and-pattern-matching.md) |
| `Promise<T>`, `async`/`await` | `async fn` returning `Result<T, E>`, `.await` | [Ch. 13.1 — Async Programming: Promises vs Futures](ch13-1-promises-vs-futures.md) |
| `JSON.parse`, `JSON.stringify` | `serde_json::from_str`, `serde_json::to_string` | [Ch. 15.1 — Essential Crates for JavaScript Developers](ch15-1-essential-crates-for-javascript-developers.md) |
| `fetch` | `reqwest` | [Ch. 15.1 — Essential Crates for JavaScript Developers](ch15-1-essential-crates-for-javascript-developers.md) |
| Express: routes and middleware | axum: `Router`, handlers, layers from `tower` | this chapter, [Ch. 17 — Capstone Project: Build a URL Shortener API](ch17-capstone-project.md) |
| npm | cargo | [Ch. 8.1 — Package Management: Cargo vs npm](ch08-1-package-management-cargo-vs-npm.md) |

***

## Case Studies

### Case Study 1: An Express Route as an `axum` Handler

> **📖 Glossary**
> - **GET**: a kind of request, meaning "I want to read this".
> - **Path parameter**: the part of an address that changes, the `1` of `/users/1` and the `99` of `/users/99`.
> - **Router**: the table in charge of "which path goes to which handler".
> - **Extractor**: what stands in the parameter list of an axum handler. Each one says "I want this part of the request", and axum takes it out for you.
> - **State**: a piece of data handed to the router to keep; when a handler needs it, the router passes it in.
> - **`Arc`**: the way for several owners to share one thing, with a note of "how many are using it now" attached (Chapter 7.1). Picture it as handles on the thing: whoever needs it takes a handle of their own; one more handle does not copy the thing itself.
> - **`Serialize`**: a list of abilities from the serde crate: it can "pack itself up as text or bytes" (serialization), into JSON for example.

A typical read route: `GET /users/:id` answers with a user as JSON, or with a 404 and an error message.

> **💡 Analogy**
> At a service counter there are two styles. An Express handler is like "you are handed a whole folder
> (`req`), you look through it yourself for what you need, and when you are done you write the result
> into another folder (`res`)". An axum handler is like "ticking boxes on a form: I want the id number,
> I want the shared papers"; the clerk (axum) takes one look and hands you those things in advance. If
> what you ticked is wrong — the id box is not a number, say — the clerk rejects the form on the spot,
> and your counter never opens.
>
> In program terms: the ticks on the form are the extractors. `Path(id): Path<u32>` is "I want the
> `id` from the path", `State(users)` is "I want those shared papers"; the papers were handed in
> beforehand with `with_state`; "rejected on the spot" is the 400 that axum sends on its own.

```js
// JavaScript — an Express route that answers with JSON, or with a 404
import express from "express";
const users = new Map([[1, { id: 1, name: "Ada" }]]);
const app = express();
app.get("/users/:id", (req, res) => {
  const id = Number(req.params.id);          // path parameters arrive as strings: "1", not 1
  const user = users.get(id);
  if (!user) {
    return res.status(404).json({ error: `user ${id} not found` });
  }
  res.json(user);                            // sends the object as JSON with the status 200
});
app.listen(3000);
```

```rust
// Rust — the same route with axum (crates: axum, tokio, serde, serde_json): a router, a handler, the data
use axum::{extract::{Path, State}, http::StatusCode, response::Json, routing::get, Router};
use serde::Serialize;
use std::{collections::HashMap, sync::Arc};

#[derive(Clone, Serialize)]
struct User {
    id: u32,
    name: String,
}

async fn get_user(
    Path(id): Path<u32>,                               // req.params.id, already a number
    State(users): State<Arc<HashMap<u32, User>>>,      // the data, handed over by the router
) -> Result<Json<User>, (StatusCode, Json<serde_json::Value>)> {
    match users.get(&id) {
        Some(user) => Ok(Json(user.clone())),          // res.json(user); Json owns what it sends
        None => Err((StatusCode::NOT_FOUND, Json(serde_json::json!({ "error": format!("user {id} not found") })))),
    }
}

#[tokio::main]
async fn main() {
    let ada = User { id: 1, name: String::from("Ada") };
    let router = Router::new()
        .route("/users/{id}", get(get_user))           // axum 0.8 writes a path parameter as {id}
        .with_state(Arc::new(HashMap::from([(1, ada)])));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("listening on http://127.0.0.1:3000");
    axum::serve(listener, router).await.unwrap();
}
```

What the Rust code above does: `User` is a struct, and `#[derive(Clone, Serialize)]` lets it be copied
and packed into JSON. `get_user` is the handler: in its parameters, `Path(id): Path<u32>` takes the
`id` out of the path and `State(users)` takes out the map (a `HashMap`). It returns a `Result`: when
the user is found, `Ok(Json(…))` packs the user into JSON; when not, `Err(…)` holds the status code 404
(`StatusCode::NOT_FOUND`) and a piece of JSON that the `serde_json::json!` macro builds. In `main` a
router (`Router`) is built, one route `/users/{id}` is registered, and the map is handed to it with
`with_state`. Then port 3000 is opened, and `axum::serve` goes on answering requests.

- **The route.** `app.get("/users/:id", …)` becomes `Router::new().route("/users/{id}", get(get_user))`:
  one line per route, and `get`, `post` or `delete` names the method.
- **The handler.** An Express handler receives `req` and `res` and reads what it needs; an axum handler
  declares what it needs as **extractors**: `Path(id): Path<u32>` is the `{id}` part of the path, already
  parsed (a request for `/users/abc` gets a 400 before the handler runs; Express does not check, so the
  route above answers 404 with `user NaN not found`), `req.query` would be `Query<T>`, and `State(users)`
  is a clone of the value given to `with_state` — an `Arc`, so a pointer, not a copy of the map. A handler
  that is a free function like `get_user` cannot reach a variable of `main`, so the data travels in the state.
- **The answer.** `res.json(user)` becomes `Ok(Json(user.clone()))`; `res.status(404).json({…})` becomes
  an `Err` holding the status and the JSON. `/users/1` answers `{"id":1,"name":"Ada"}`; `/users/99`
  answers 404 with `{"error":"user 99 not found"}`. `app.listen(3000)` becomes `TcpListener::bind`,
  which opens the port, and `axum::serve`, which answers requests until you stop the program; both are
  `async`, so `main` carries `#[tokio::main]` (Chapter 13.1).

To try it yourself: create a new project and add the crates listed in the comment with `cargo add`
(Chapter 8.1): `cargo add axum`, `cargo add serde`, `cargo add serde_json`; tokio needs the `full` set
of features, written `cargo add tokio --features full` (without the features, `#[tokio::main]` does not
work). Save the code as `src/main.rs` and run `cargo run`. Once you see
`listening on http://127.0.0.1:3000`, open http://127.0.0.1:3000/users/1 in a browser and you get
`{"id":1,"name":"Ada"}`. The server keeps running until you press Ctrl+C in the terminal window that
runs it; until you stop it, it keeps port 3000 to itself. Every axum example later in this chapter runs
in a project like this one; Chapter 15.1 goes on to show more of axum and serde.

### Query Parameters: From `req.query` to `Query<T>`

> **📖 Glossary** (terms of this section)
> - **Query parameter**: the part of an address after the question mark. Each one is written `name=value`, and `&` separates them: in `/search?q=safe&limit=1` they are `q=safe` and `limit=1`.
> - **`Deserialize`**: a list of abilities from the serde crate: it can "unpack itself from text or bytes" (deserialization), building the field `q` back from `q=safe` in the address, for example. Chapter 1 used it to unpack JSON. It is the exact opposite of `Serialize` in Case Study 1.
> - **`oneshot`**: a method provided by tower whose name means "do it once": hand one request straight to the router and get the response back. No port is opened and no network is used.

Case Study 1 used the part of the path that changes, the `1` in `/users/1`. An address has one more
place where data often goes: after the question mark. `/search?q=safe&limit=1`, for example, means
"search for `safe`, keep 1 result". Express puts this part in `req.query`; axum takes it with an
extractor, `Query<T>`. This example also uses a small tool called `oneshot`, which lets you try a route
without opening a port. The Express way first.

```js
// JavaScript — query parameters in Express (`app` is an Express application)
const notes = ["rust is fast", "rust is safe", "javascript is flexible"];
app.get("/search", (req, res) => {
  const q = (req.query.q ?? "").toLowerCase();      // you get text, not a number; with no q it is undefined, and ?? swaps in the empty string
  const limit = Number(req.query.limit ?? 10);      // you convert to a number yourself, and you give the default of 10 yourself
  const hits = notes.filter((note) => note.includes(q)).slice(0, limit);
  res.json({ q, limit, hits });                     // { q, limit, hits } is short for { q: q, limit: limit, hits: hits }
});
// GET /search?q=safe&limit=1  →  {"q":"safe","limit":1,"hits":["rust is safe"]}
// GET /search?q=safe           →  {"q":"safe","limit":10,"hits":["rust is safe"]}
// GET /search?limit=abc        →  {"q":"","limit":null,"hits":[]}   "abc" does not convert to a number, and nothing warns you
```

```rust
// Rust — the query parameters are declared as a struct, and axum takes them out, turns them into numbers and checks them for you (crates: axum, tokio, serde, tower)
use axum::{body::{to_bytes, Body}, extract::Query, http::Request, response::Json, routing::get, Router};
use serde::{Deserialize, Serialize};
use tower::ServiceExt;                 // brings oneshot into scope

const NOTES: [&str; 3] = ["rust is fast", "rust is safe", "javascript is flexible"];

#[derive(Deserialize)]                 // with it, axum can rebuild SearchQuery from the text in the address
struct SearchQuery {
    q: String,                         // required: with no q in the address, axum answers 400 outright
    limit: Option<u32>,                // optional: with no limit in the address, it is None
}

#[derive(Serialize)]                   // with it, SearchResults can be packed into JSON and sent
struct SearchResults {
    q: String,
    limit: u32,
    hits: Vec<String>,
}

async fn search(Query(query): Query<SearchQuery>) -> Json<SearchResults> {
    let limit = query.limit.unwrap_or(10);              // like req.query.limit ?? 10
    let q = query.q.to_lowercase();                     // like q.toLowerCase()
    let hits = NOTES.iter()
        .filter(|note| note.to_lowercase().contains(&q))    // like notes.filter(…)
        .take(limit as usize)                           // like .slice(0, limit): keep only the first limit notes
        .map(|note| note.to_string())
        .collect();
    Json(SearchResults { q, limit, hits })
}

#[tokio::main]
async fn main() {
    let router = Router::new().route("/search", get(search));
    for uri in ["/search?q=safe&limit=1", "/search?q=safe", "/search?limit=abc", "/search"] {
        let request = Request::builder().uri(uri).body(Body::empty()).unwrap();   // build a request: only the address, no body
        let response = router.clone().oneshot(request).await.unwrap();            // straight to the router, no port opened
        let status = response.status().as_u16();                                  // the status code, 200 for example
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();     // read the body of the response
        println!("{uri} -> {status} {}", String::from_utf8_lossy(&body));
    }
    // /search?q=safe&limit=1 -> 200 {"q":"safe","limit":1,"hits":["rust is safe"]}
    // /search?q=safe -> 200 {"q":"safe","limit":10,"hits":["rust is safe"]}
    // /search?limit=abc -> 400 Failed to deserialize query string: limit: invalid digit found in string
    // /search -> 400 Failed to deserialize query string: missing field `q`
}
```

What the Rust code above does: `SearchQuery` is a small struct, and `#[derive(Deserialize)]` lets it be
rebuilt from the text in the address. The handler `search` has one parameter only:
`Query(query): Query<SearchQuery>`. axum looks at that type, takes every item from after the question
mark, matches each one to a field by name and turns what it can into numbers; only when everything
matches does it call `search` and hand it the filled-in `SearchQuery`. The body of the function
corresponds to the Express version one to one: `unwrap_or(10)` is "10 when it is not written",
`to_lowercase()`, `filter(…)` and `take(…)` each do their own job, and at the end the result is put
into `Json(…)` and returned — that is `res.json(…)`. `main` opens no port:
`Request::builder().uri(…)` builds a request, `oneshot` hands it straight to the router and gets the
response back, and the status code and the body are printed. The results of the four requests are in
the comment at the end of the code.

- **What does not fit does not get through.** `q: String` means "`q` is required"; `limit: Option<u32>`
  means "`limit` is optional, and when it is there it must be an integer". The last two requests both
  break the declaration, so axum answers 400 outright and the handler never runs; the body states the
  reason (the exact text is in the comment at the end of the code): in one, `limit` holds text that is
  not an integer; in the other, `q` is missing. The Express version answers 200 to both and says
  nothing. If you want to allow a missing `q` as well, declare the field `q: Option<String>` and give
  the default yourself.
- **`??` corresponds to `unwrap_or`.** Both mean "no value, so use the default". The difference is that
  on the Rust side there is no `limit` that "is there, but is not a number": such a request is stopped
  before it enters the function. Express's `req.query` holds text and does not turn it into numbers by
  itself; converting, defaulting and checking for errors are all yours to write.
- **You can try a route without opening a port.** The server of Case Study 1 has to keep running while
  you visit it from a browser. `oneshot` makes trying a route as easy as calling a function: build a
  request, hand it over, look at the response. `oneshot` comes from the `tower` crate, so the project
  needs `cargo add tower` first; otherwise the compiler cannot find `tower` at the line
  `use tower::ServiceExt;`. `Body::empty()` says that the request has no body; `to_bytes(…)` reads the
  body of the response. `oneshot` takes the router (moves it), so each round starts with
  `router.clone()` and hands over the copy, keeping the original `router` for the next round. Chapter 17
  uses this method to test a server.

A last word on versions. Express behaves as shown here on Express 4, which is what this chapter was
tried on; with Express 5, the requests in this book give the same results. Express 5 did change the
rules for parsing query parameters, though: for a form with square brackets such as `?a[b]=c`, the two
versions read different values. When your result does not match the book, first check which version you
have installed.

### Case Study 2: A `commander` Tool with `clap`

> **📖 Glossary**
> - **Subcommand**: the word after the tool's name on the command line; it decides what happens this time. `celsius` (convert to Celsius) and `fahrenheit` (convert to Fahrenheit), for example.
> - **Variant**: one case of an enum. The enum `Command` has two variants: `Celsius` and `Fahrenheit`.
> - **Derive macro**: write `#[derive(…)]` in front of a type and the compiler writes a piece of code for you (Chapter 12.1). `#[derive(Debug, Clone, PartialEq)]` in Chapter 10 is the same mechanism.

A small tool converts temperatures: `convert celsius 212` prints `100`. With commander every subcommand
is a call on `program` with a function; with clap the subcommands are the variants of an enum.

```js
// JavaScript — a converter with commander: one call per subcommand
import { Command } from "commander";
const program = new Command();
program.command("celsius <f>").action((f) => console.log(((Number(f) - 32) * 5) / 9));
program.command("fahrenheit <c>").action((c) => console.log((Number(c) * 9) / 5 + 32));
program.parse();
```

```rust
// Rust — the same tool with clap: a struct for the program, an enum for its subcommands
use clap::{Parser, Subcommand};

#[derive(Parser)]
struct Args {
    #[command(subcommand)]               // one subcommand is required
    command: Command,
}

#[derive(Subcommand)]                    // each variant is one subcommand
enum Command {
    Celsius { fahrenheit: f64 },         // convert celsius <FAHRENHEIT>
    Fahrenheit { celsius: f64 },         // convert fahrenheit <CELSIUS>
}

fn main() {
    let result = match Args::parse().command {        // Args::parse() reads the command line
        Command::Celsius { fahrenheit } => (fahrenheit - 32.0) * 5.0 / 9.0,
        Command::Fahrenheit { celsius } => celsius * 9.0 / 5.0 + 32.0,
    };
    println!("{result}");
}
```

What the Rust code above does: `Args` is a struct, and `#[derive(Parser)]` tells clap that "it describes
the arguments of the whole program". It has one field only, `command`, marked `#[command(subcommand)]`,
which means "a subcommand goes here". `Command` is an enum, and `#[derive(Subcommand)]` makes each
variant one subcommand: `Celsius { fahrenheit: f64 }` is the subcommand `celsius`, with a value that
must be a number; `Fahrenheit { celsius: f64 }` likewise. In `main`, `Args::parse()` reads the command
line and fills in `Args`, `match` looks at which variant it is, and the result is computed and printed.

To run it: create a new project, `cargo add clap --features derive` (Chapter 2), save the code as
`src/main.rs` and run `cargo run -- celsius 212`. The words after `--` are arguments for the program
itself (Chapter 2), so this prints `100`. A plain `cargo run` with no arguments makes clap print a usage
message and exit.

- commander chains calls, `program.command("celsius <f>")`; clap derives the same information from
  types: `#[derive(Parser)]` describes the program, `#[command(subcommand)]` marks the field that
  holds the subcommand, and `#[derive(Subcommand)]` makes each variant of the enum one subcommand.
- commander hands over the string `"212"` and `Number(f)` is your job, so `convert celsius abc` does
  not fail: it prints `NaN`. With clap, a field of type `f64` makes it turn the text into a number;
  faced with `abc`, it refuses outright and prints an error of its own:
  `error: invalid value 'abc' for '<FAHRENHEIT>': invalid float literal`.
- `program.parse()` reads `process.argv`; `Args::parse()` reads the command line. Both print an error
  message and stop the program when the arguments are wrong, and both write the help text for `--help`.

### Case Study 3: A Per-Pixel Image Loop

> **📖 Glossary**
> - **Canvas**: an area of a web page that code can draw on.
> - **Pixel**: one small square of an image. An image is many pixels laid out in rows.
> - **`ImageData`**: "all the pixels of one image", as the browser hands them over.
> - **Byte**: a small slot in a computer; here each slot holds an integer from 0 to 255.
> - **`Uint8ClampedArray`**: a JavaScript array made for bytes. Each slot holds only an integer from 0 to 255; a number that is out of range is "clamped" back into range, and one with decimals is rounded.
> - **Grayscale**: only light and dark, no colour. You make it by replacing the red, green and blue values with their average.
> - **Overflow**: a number goes past what its type can hold — two `u8` values adding up past 255, for example.
> - **Debug build**: the version of the program that `cargo run` builds by default. It carries extra checks and makes the program stop (panic) when it finds an integer overflow.

The last program is not a framework but a loop. A canvas in the browser hands out its pixels as an
`ImageData` whose `data` is a `Uint8ClampedArray` with four bytes per pixel: red, green, blue and alpha.

> **💡 Analogy**
> Picture the long strip of bytes as the seats of a cinema: row after row, and every seat takes exactly
> four small slots (red, green, blue, alpha). To find the slots of "row `y`, seat `x`", you first count
> past `y` whole rows, then past the `x` seats before it in that row, and finally multiply by 4,
> because each seat has four slots.
>
> In program terms: the hall is the long strip of bytes, `pixels` (or `data`); the row number is `y`,
> the seat number `x`; the number of a pixel is `y * width + x`, and times 4 it is the index `i` of its
> red byte.

```js
// JavaScript — a per-pixel loop over the pixels of a canvas (an ImageData): four bytes per pixel
function grayscale(image) {
  const data = image.data;                  // r, g, b, a, r, g, b, a, … row by row
  for (let y = 0; y < image.height; y++) {
    for (let x = 0; x < image.width; x++) {
      const i = (y * image.width + x) * 4;  // index of the red byte of pixel (x, y)
      const average = (data[i] + data[i + 1] + data[i + 2]) / 3;
      data[i] = data[i + 1] = data[i + 2] = average;   // the alpha byte at i + 3 is left alone
    }
  }
}
```

```rust
// Rust — the same loop over a flat buffer of bytes: four bytes per pixel, row by row
fn grayscale(pixels: &mut [u8], width: usize, height: usize) {   // &mut: changed in place, nothing copied
    for y in 0..height {
        for x in 0..width {
            let i = (y * width + x) * 4;                    // index of the red byte of pixel (x, y)
            let red = u16::from(pixels[i]);                 // widen to u16 first: three u8 values can add up past 255
            let green = u16::from(pixels[i + 1]);
            let blue = u16::from(pixels[i + 2]);
            let average = ((red + green + blue) / 3) as u8;
            pixels[i] = average;
            pixels[i + 1] = average;
            pixels[i + 2] = average;                        // the alpha byte at i + 3 is left alone
        }
    }
}

fn main() {
    let mut pixels = vec![255, 0, 0, 255, 0, 200, 100, 255];   // two pixels: red, and a green-blue mix
    grayscale(&mut pixels, 2, 1);
    println!("{:?}", pixels);               // [85, 85, 85, 255, 100, 100, 100, 255]
}
```

What the Rust code above does: `grayscale` takes three things: `pixels`, a long strip of bytes that may
be changed (`&mut [u8]`), and the width and the height. The loop and the index arithmetic are exactly
those of the JavaScript version. What is different: each byte is first widened into a bigger number
with `u16::from`, the three numbers are added and divided by 3, and `as u8` turns the result back into
a byte. In `main` two pixels are prepared: `255, 0, 0, 255` is pure red (opaque), average 85;
`0, 200, 100, 255` is a mix of green and blue, average 100. So `[85, 85, 85, 255, 100, 100, 100, 255]`
is printed.

- The index arithmetic is the same in both languages: `(y * width + x) * 4` finds the red byte of
  pixel `(x, y)`, because the pixels are stored row by row with four bytes each.
- `data[i] + data[i + 1] + data[i + 2]` adds JavaScript numbers. In Rust the bytes are `u8`, which
  cannot hold more than 255: added as `u8` they would overflow and panic in a debug build (Chapter 3),
  so `u16::from` widens each byte first and `as u8` turns the result back into a byte. JavaScript divides
  numbers, so `average` may have decimals, which a `Uint8ClampedArray` rounds when the value is stored
  (halfway values go to the even number); Rust's `/` on integers cuts them off. When red, green and
  blue add up to 254, for example, the average is about 84.67: JavaScript stores 85, Rust gets 84.
- Each `pixels[i]` is checked at run time and would panic on a bad index (Chapter 5); this loop cannot
  produce one. When you do not need `x` and `y`, drop the loops: `pixels.chunks_exact_mut(4)` borrows
  four bytes at a time, one pixel each, and there is no index left to get wrong. Do not take a
  speed-up for granted — measure, with `cargo run --release`, on your own images. To run such a loop
  for a web page, compile it to WebAssembly and call it from JavaScript (Chapter 14).

### Common Mistakes

The habits of JavaScript trip you up most easily in the two places below.

**Mistake 1: you wrote `area`, but did not say that it was written for `Shape`.**

```rust,ignore
// Rust — ❌ wants to call describe() from the trait, but area sits in a block that has nothing to do with Shape
trait Shape {
    fn area(&self) -> f64;
    fn describe(&self) -> String {
        format!("a shape of area {}", self.area())
    }
}

struct Triangle {
    base: f64,
    height: f64,
}

impl Triangle {                        // this says impl Triangle, not impl Shape for Triangle
    fn area(&self) -> f64 {
        self.base * self.height / 2.0
    }
}

fn main() {
    let triangle = Triangle { base: 6.0, height: 4.0 };
    println!("{}", triangle.describe());
}
```

```text
error[E0599]: no method named `describe` found for struct `Triangle` in the current scope
  --> src/main.rs:22:29
   |
 9 | struct Triangle {
   | --------------- method `describe` not found for this struct
...
22 |     println!("{}", triangle.describe());
   |                             ^^^^^^^^ method not found in `Triangle`
   |
   = help: items from traits can only be used if the trait is implemented and in scope
note: `Shape` defines an item `describe`, perhaps you need to implement it
  --> src/main.rs:2:1
   |
 2 | trait Shape {
   | ^^^^^^^^^^^
```

You need not read the whole message; look at two places. The first is the `^^^^^^^^` in the middle: it
sits under the `println!` on line 22, right below `describe` in `triangle.describe()`, and says that no
such method was found on `Triangle` (the `--> src/main.rs:22:29` above means line 22, column 29). The
last `note` even tells you the fix: `Shape` has an item `describe`; perhaps you need to implement it for
this type. The cause is the heading `impl Triangle { … }`: it only hangs `area` on `Triangle` itself and
has nothing to do with the `Shape` list. "Filling in an item of the list" can only happen inside
`impl Shape for Triangle { … }`.

```rust
// Rust — ✅ move area into impl Shape for Triangle: describe comes along
trait Shape {
    fn area(&self) -> f64;
    fn describe(&self) -> String {
        format!("a shape of area {}", self.area())
    }
}

struct Triangle {
    base: f64,
    height: f64,
}

impl Shape for Triangle {              // this line says: Triangle can do what the Shape list asks
    fn area(&self) -> f64 {
        self.base * self.height / 2.0
    }
}

fn main() {
    let triangle = Triangle { base: 6.0, height: 4.0 };
    println!("{}", triangle.describe());    // a shape of area 12
}
```

Not one character of the code of `area` changed; it only moved house, from `impl Triangle` into
`impl Shape for Triangle`. In JavaScript, a method belongs to the class as soon as it is written inside
the class's curly braces. In Rust, whether a method is the type's own (`impl Triangle`) or sits on a
list of abilities (`impl Shape for Triangle`) depends entirely on the heading of the `impl` block it is
in; the default methods of a list are open only to types that implement it.

**Mistake 2: following the Express habit and writing the path as `/users/:id`.**

Here the compiler cannot help: the program compiles, and it crashes (panics) as soon as it reaches that
line.

```rust,ignore
// Rust — ❌ following the Express habit: the path is written /users/:id
use axum::{routing::get, Router};

async fn get_user() -> &'static str {
    "Ada"
}

#[tokio::main]
async fn main() {
    let router: Router = Router::new().route("/users/:id", get(get_user));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("listening on http://127.0.0.1:3000");
    axum::serve(listener, router).await.unwrap();
}
```

```text
thread 'main' panicked at src/main.rs:10:40:
Path segments must not start with `:`. For capture groups, use `{capture}`. If you meant to literally match a segment starting with a colon, call `without_v07_checks` on the router.
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

Your output may differ from this in two places, and neither matters: after `'main'` there may be a
number in brackets (different on every run), and on Windows the slashes in the path point the other
way, `src\main.rs`. Look only at the second line: after `Path segments must not start with` comes a
colon, meaning "a segment of the path must not start with a colon". Further along the same line,
`use {capture}` is the hint: to mark "this segment changes", use curly braces. Express writes `:id`;
axum 0.8 changed it to `{id}`. A path is a piece of text, checked only when the program runs and
registers the route, so the compiler cannot stop it, and the line `listening on …` is never printed.
Swap the colon for curly braces:

```rust
// Rust — ✅ in axum 0.8 the changing segment is written {id}; send one request with oneshot to try it
use axum::{body::{to_bytes, Body}, extract::Path, http::Request, routing::get, Router};
use tower::ServiceExt;

async fn get_user(Path(id): Path<u32>) -> String {
    format!("user {id}")
}

#[tokio::main]
async fn main() {
    let router: Router = Router::new().route("/users/{id}", get(get_user));
    let request = Request::builder().uri("/users/1").body(Body::empty()).unwrap();
    let response = router.oneshot(request).await.unwrap();
    let status = response.status().as_u16();                                // note the status code first
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();    // then read the body: response is used up here
    println!("{status} {}", String::from_utf8_lossy(&body));                // 200 user 1
}
```

This route registers, `/users/1` reaches the handler, and the answer is `200` and `user 1`. To see the
result right away, `main` here sends one request with `oneshot` instead of opening a port. Remember the
pairing: Express's `/users/:id` is written `/users/{id}` in axum 0.8.

### Going Deeper: How a Chain of Middleware Is Layered On

The `require_token(report)` above wraps only one layer. Once there are more middleware to add, or "which
ones, in what order" is known only at run time (it may depend on whether logging is turned on in the
settings), you can no longer write the layers out by hand. The way out is to put the middleware into a
list first and let the program wrap them itself. In Express, you write that list straight on the route.

> **💡 Analogy**
> Going out in winter, you wear three layers: a shirt, a sweater, a coat. You can only put them on from
> the inside out: shirt first, then the sweater over it, and the coat last. But the list you write on
> paper is in "the order others see": coat, sweater, shirt. To dress from the list, you have to read it
> backwards.
>
> In program terms: the shirt is the handler `report`, the sweater is `require_token`, the coat is
> `logger` (a middleware that logs the request and then passes it on). The list on paper is the list of
> middleware, written in the order the requests pass through them: a request meets the coat `logger`
> first and reaches the shirt `report` last. When the program "gets dressed" for you, it starts with the
> sweater right next to the shirt and works outwards, layer by layer — that is, it walks the list
> backwards.

```js
// JavaScript — Express: a chain of middleware on one route, one after another in the order written (`app` is an Express application, `requireToken` is the middleware from before)
const logger = (req, res, next) => {
  console.log(`${req.method} ${req.path}`);       // log it: what kind of request this is (GET), and which path it asks for
  next();                                         // then pass it on
};
app.get("/report", logger, requireToken, (req, res) => res.json({ revenue: 42 }));
// GET /report?token=secret  →  prints GET /report first, then answers {"revenue":42}
// GET /report               →  prints GET /report first, then answers 401 (the last function does not run)
```

```rust
// Rust — the middleware go into a list, then wrap the handler layer by layer from the back
struct Request {
    token: Option<String>,
    path: String,
}

type Handler = Box<dyn Fn(&Request) -> (u16, String)>;      // handler: from request to response
type Middleware = Box<dyn Fn(Handler) -> Handler>;          // middleware: wraps a handler into a new handler

fn logger(next: Handler) -> Handler {
    Box::new(move |req| {
        println!("{} came in", req.path);                  // log it first
        next(req)                                          // then pass it on, like next()
    })
}

fn require_token(next: Handler) -> Handler {
    Box::new(move |req| match req.token.as_deref() {
        Some("secret") => next(req),
        _ => (401, String::from(r#"{"error":"missing token"}"#)),
    })
}

fn report(req: &Request) -> (u16, String) {
    (200, format!(r#"{{"path":"{}"}}"#, req.path))
}

fn main() {
    let middlewares: Vec<Middleware> = vec![Box::new(logger), Box::new(require_token)];   // queued in the order written, like Express
    let mut app: Handler = Box::new(report);               // the innermost layer is the handler
    for middleware in middlewares.into_iter().rev() {      // start with the last middleware and wrap one at a time
        app = middleware(app);
    }
    let ok = Request { token: Some(String::from("secret")), path: String::from("/report") };
    let denied = Request { token: None, path: String::from("/report") };
    for request in [&ok, &denied] {
        let (status, body) = app(request);
        println!("{status} {body}");
    }
    // four lines in turn: /report came in, 200 {"path":"/report"}, /report came in, 401 {"error":"missing token"}
}
```

What the Rust code above does: `type Handler = …` and `type Middleware = …` give two long types a short
name each; that is called a type alias (Chapter 9.1). `Handler` is "a function in an envelope, from a
request to a response"; `Middleware` is "a function in an envelope that wraps a `Handler` into a new
`Handler`". `logger` and `require_token` are written as before — they take a handler and return a
closure — only the type they return changes from `impl Fn(…)` to `Handler`. In `main` the two
middleware first go into a `Vec` in order; then, starting from `report`, `rev()` walks the list
backwards, and each turn of the loop, `app = middleware(app)`, wraps what it holds in one more layer.
At the end `app` is "`logger` wrapped around (`require_token` wrapped around `report`)". The two
requests handed to it go through the same order as in the Express version: each is logged first
(`/report came in`), then one gets `200` and the other is turned away with `401`. The wording printed
here is not quite that of the Express version: this `Request` has no "kind of request" field, so
`logger` only notes the path, and `report` answers with the path, not the revenue. It is the order that
is being compared.

- **Why switch to `Box<dyn Fn(…)>`.** A `Vec` holds only one type, and the two closures that `logger`
  and `require_token` return have different types. `impl Fn(…)` stands for one type at a time, so they
  cannot go into one list; `Box<dyn Fn(…)>` means "some function that can do this", and it holds both
  (Chapter 12). It is the same idea as the `Vec<Box<dyn Product>>` above.
- **Why the order matches.** Wrapped back to front, the `logger` that was written first ends up
  outermost, and requests pass through it first, in the same order as in Express. Forget `rev()`, and
  `require_token` becomes the outermost layer: a request with the wrong token is no longer logged, and
  the log comes up short.
- **When not to use a list.** When the middleware are a fixed two or three, writing
  `logger(require_token(report))` out right away is shorter and easier to read, and the compiler knows
  the exact type of every layer (Chapter 10: this is called static dispatch). A list earns its keep
  when things are "decided at run time": `logger` goes into the list only when logging is turned on in
  the settings, for example. The layers of axum (layer, as mentioned before) do the same "wrap one
  layer" job for you.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: A Third Shape</strong> (click to expand)</summary>

**Challenge**: Add a `Square` to the shapes of this chapter: a struct with a field `side: f64` that
implements `Shape`, so that `describe()` prints `a shape of area 9` for a square of side 3.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — a third type joins the trait; describe is still written only once
trait Shape {
    fn area(&self) -> f64;

    fn describe(&self) -> String {
        format!("a shape of area {}", self.area())
    }
}

struct Square {
    side: f64,
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
}

fn main() {
    let square = Square { side: 3.0 };
    println!("{}", square.describe());    // a shape of area 9
}
```

**Key takeaway**: a new type joins the others by implementing the trait; nothing else changes.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Move a Class Hierarchy to Rust</strong> (click to expand)</summary>

**Challenge**: The JavaScript below is a set of classes: the parent class `Vehicle` stores the shared
data, the two subclasses each answer "who am I", and then they are mixed together in one array.
Following the method of the section "When the Parent Class Holds Data", rewrite it in Rust, print the
two lines in the comment, and then print a total number of wheels.

1. Move the shared data, `wheels`, into a small struct (the solution calls it `Info`); `Bike` and `Car`
   each have a field of it, and the car's own `seats` lives in `Car`.
2. Write a trait `Vehicle` with three items: `info()` hands out its own group of `Info`; `name()` has
   no body, and each of the two types implements it; `describe()` is a default method, written once.
3. `garage` has the type `Vec<Box<dyn Vehicle>>`, and the loop prints `bike, 2 wheels` and
   `car with 5 seats, 4 wheels`.
4. Also write an ordinary function `fn total_wheels(garage: &[Box<dyn Vehicle>]) -> u32` that returns
   the total number of wheels; `main` prints it, and the result is `6`.

```js
// JavaScript — a set of classes: the parent stores the shared data, the two subclasses each answer "who am I"
class Vehicle {
  constructor(wheels) {
    this.wheels = wheels;                       // the shared data lives in the parent class
  }
  describe() {                                  // shared code
    return `${this.name()}, ${this.wheels} wheels`;
  }
  name() {                                      // left for the subclasses to answer
    throw new Error("subclass must implement name()");
  }
}
class Bike extends Vehicle {
  constructor() { super(2); }
  name() { return "bike"; }
}
class Car extends Vehicle {
  constructor(seats) {
    super(4);
    this.seats = seats;                         // the car's own data
  }
  name() { return `car with ${this.seats} seats`; }
}
const garage = [new Bike(), new Car(5)];        // two different classes in one array
for (const vehicle of garage) console.log(vehicle.describe());
// bike, 2 wheels
// car with 5 seats, 4 wheels
```

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — the parent's data moves into the small struct Info; the shared code is a default method of the trait
struct Info {
    wheels: u32,                          // what used to be in the parent class
}

trait Vehicle {
    fn info(&self) -> &Info;              // each type hands out its own group of shared data
    fn name(&self) -> String;             // each type answers "who am I" itself

    fn describe(&self) -> String {        // the shared code is written once
        format!("{}, {} wheels", self.name(), self.info().wheels)
    }
}

struct Bike {
    info: Info,
}

struct Car {
    info: Info,
    seats: u32,                           // the car's own data
}

impl Vehicle for Bike {
    fn info(&self) -> &Info { &self.info }
    fn name(&self) -> String { String::from("bike") }
}

impl Vehicle for Car {
    fn info(&self) -> &Info { &self.info }
    fn name(&self) -> String { format!("car with {} seats", self.seats) }
}

fn total_wheels(garage: &[Box<dyn Vehicle>]) -> u32 {
    garage.iter().map(|vehicle| vehicle.info().wheels).sum()   // through a Box<dyn Vehicle> you can only call the methods of the trait
}

fn main() {
    let garage: Vec<Box<dyn Vehicle>> = vec![
        Box::new(Bike { info: Info { wheels: 2 } }),
        Box::new(Car { info: Info { wheels: 4 }, seats: 5 }),
    ];
    for vehicle in &garage {
        println!("{}", vehicle.describe());     // bike, 2 wheels, then car with 5 seats, 4 wheels
    }
    println!("{}", total_wheels(&garage));      // 6
}
```

**Key takeaway**: the fields of a parent class cannot be inherited: either every type writes its own
copy, or they move into a small struct that every type stores a copy of. A default method that needs
that data has to fetch it through a method of the trait; `total_wheels`, faced with a
`Box<dyn Vehicle>`, can likewise only call `info()`. With one field, the two ways are about the same
amount of work; the more fields there are to share, the more the small struct pays off.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Move an Express Route to `axum`</strong> (click to expand)</summary>

**Challenge**: The Express route below looks up prices: the path holds the item, the query string holds
the quantity. Rewrite it for axum, send three requests with `oneshot`, and print the status codes and
bodies given in the comments.

1. The path is `/prices/{item}`. The handler takes that part of the path with
   `Path(item): Path<String>` and the query parameters with `Query(query): Query<Quantity>`;
   `Quantity` has one field only, `quantity: Option<u32>`, and carries `#[derive(Deserialize)]`.
2. The price list is an ordinary function, `fn price(item: &str) -> Option<u32>`, consulted with a
   `match` (so `State` is not needed for now).
3. Price found: answer 200 and JSON (the struct for the response carries `#[derive(Serialize)]`);
   `total` is the unit price times the quantity, and a missing quantity counts as 1. Price not found:
   answer 404 and `{"error":"no price for pear"}`. Do it as in Case Study 1: the return type is
   `Result<Json<…>, (StatusCode, Json<serde_json::Value>)>`.
4. `main` opens no port: build three requests, hand each one to `router.clone().oneshot(…)`, and print
   the status code and the body.

```js
// JavaScript — an Express route that looks up a price (`app` is an Express application)
const prices = { apple: 4, bread: 6 };          // the price list
app.get("/prices/:item", (req, res) => {
  const quantity = Number(req.query.quantity ?? 1);            // ?quantity=3; 1 when it is missing
  const price = prices[req.params.item];                       // the part of the path is the name: look up the unit price with it
  if (price === undefined) {
    return res.status(404).json({ error: `no price for ${req.params.item}` });
  }
  res.json({ item: req.params.item, total: price * quantity });
});
// GET /prices/apple?quantity=3  →  {"item":"apple","total":12}
// GET /prices/apple             →  {"item":"apple","total":4}
// GET /prices/pear              →  404 {"error":"no price for pear"}
```

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — the path parameter comes through Path, the query parameters through Query; not found means 404
use axum::{body::{to_bytes, Body}, extract::{Path, Query}, http::{Request, StatusCode}, response::Json, routing::get, Router};
use serde::{Deserialize, Serialize};
use tower::ServiceExt;

#[derive(Deserialize)]
struct Quantity {
    quantity: Option<u32>,               // ?quantity=3; None when it is missing
}

#[derive(Serialize)]
struct Bill {
    item: String,
    total: u32,
}

fn price(item: &str) -> Option<u32> {    // the price list: None when there is no price
    match item {
        "apple" => Some(4),
        "bread" => Some(6),
        _ => None,
    }
}

async fn get_price(
    Path(item): Path<String>,            // the {item} in the path
    Query(query): Query<Quantity>,       // the part after the question mark
) -> Result<Json<Bill>, (StatusCode, Json<serde_json::Value>)> {
    match price(&item) {
        Some(price) => {
            let total = price * query.quantity.unwrap_or(1);       // like req.query.quantity ?? 1
            Ok(Json(Bill { item, total }))
        }
        None => Err((StatusCode::NOT_FOUND, Json(serde_json::json!({ "error": format!("no price for {item}") })))),
    }
}

#[tokio::main]
async fn main() {
    let router = Router::new().route("/prices/{item}", get(get_price));
    for uri in ["/prices/apple?quantity=3", "/prices/apple", "/prices/pear"] {
        let request = Request::builder().uri(uri).body(Body::empty()).unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        let status = response.status().as_u16();
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        println!("{uri} -> {status} {}", String::from_utf8_lossy(&body));
    }
    // /prices/apple?quantity=3 -> 200 {"item":"apple","total":12}
    // /prices/apple -> 200 {"item":"apple","total":4}
    // /prices/pear -> 404 {"error":"no price for pear"}
}
```

**Key takeaway**: Express leaves all the checking to you — converting to numbers, defaulting, testing
for a missing value — and a forgotten step raises no error. axum's way is to write "what this route
needs" into the types of the extractors: one `Option<u32>` says "optional, and when it is there it must
be an integer", and axum answers 400 to a request that does not fit. The rest of the logic (looking up
the table, computing the total, answering 404) corresponds to the Express version one to one.

</details>
</details>

***
