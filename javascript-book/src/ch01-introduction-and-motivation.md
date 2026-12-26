## Introduction and Motivation

> **What you'll learn:** where Rust's speed and safety come from (compiled ahead of time, no garbage collector,
> types checked by the compiler), how `Option<T>`, `Result<T, E>` and `&mut` remove mistakes you know from
> JavaScript, when to pick Rust, JavaScript or both, and which tools of your daily work are already written in Rust.
>
> **Difficulty:** 🟢 Beginner

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Motivation**: the reasons for doing something. This chapter is about "why learn Rust?".
> - **Rust**: a programming language, that is, a set of rules for talking to a computer. It is fast, and it is
>   hard to get wrong.
> - **JavaScript**: the language you already know, and the one this book compares Rust with. Nearly every button,
>   menu and animation on a web page is written in it, and with Node.js it also runs on a computer outside the browser.
> - **Node.js**: a program for running JavaScript; below, it is called Node for short.
> - **Compile**: translating the whole of the code, before the program runs, into instructions the computer can
>   execute directly. The program that does this is the **compiler**. Rust's compiler is strict: when the code
>   has a problem, it does not let it through.
> - **Run time**: the time while a program is running. When this book says "a run-time error", it means an error
>   that shows up only in the middle of a run.
> - **Garbage collection**: JavaScript's way of taking back the memory of values nobody uses any more. The part
>   that does this is called the garbage collector.
> - **Memory**: where a program keeps its data while it runs; think of it as a row of numbered lockers.
> - **Value**: one piece of data a program keeps, such as a number or a piece of text.
> - **Type**: the label that says which kind a value belongs to, such as "number" or "text". With the label, the
>   program knows what can be done with the value.
> - **Function**: a named piece of code that can be run again and again.
> - **Object**: a few values packed together.
> - **`Option<T>`**: the Rust type for "there may be a value, or there may be none".
> - **`Result<T, E>`**: the Rust type for "this either succeeds or fails".
> - **`&mut`**: a way of writing in Rust that means "the value is borrowed, and the borrower may change it".

You know JavaScript or TypeScript, and you know how it fails: a value that is `undefined`, a promise that rejects
with nobody listening, an object that a function changed behind your back. This chapter is not about syntax
(Chapter 2 starts that); it shows what Rust does differently and where it fits next to the JavaScript you have.

First, an analogy. It is used all through this chapter.

> **💡 Analogy**
> Reading the recipe through before you start to cook is **compile time**: the program is not running yet, and the
> compiler is checking your code. Lighting the stove and actually cooking is **run time**: the program is running.
> JavaScript is like a cook who reads the recipe while cooking: a mistake in the recipe is noticed only when that
> step is reached. Rust is like going through the recipe first, making sure every step is written so that it works,
> and only then starting to cook.
>
> In program terms: the recipe is your code; the one who checks the recipe is the compiler; cooking is the program
> running.

### How This Guide Is Organised

The book has five parts.

- **Part I** (Chapters 1 to 12) teaches the Rust language itself. For every topic it shows the JavaScript (or
  TypeScript) way first, and then the Rust way.
- **Part II** (Chapters 13 and 14) covers threads, `async`/`await` against promises, `unsafe` code, WebAssembly
  and testing.
- **Part III** (Chapters 15 and 16) shows how to move a JavaScript project to Rust step by step and which crates
  (Rust packages) to reach for.
- The **capstone** (Chapter 17, and its follow-up, Chapter 17.1) has you build the API of a URL shortener.
- **More Projects** (Chapters 18 and 19) walks you through two complete projects from scratch: a to-do
  command-line tool, and a small concurrent web crawler.

A chapter with a decimal number (Chapter 7.1, say) adds to the chapter with the whole number before it, and is
usually shorter than that one.

In the code, ❌ marks a line that is wrong or would fail — it is almost always commented out (it has `//` in front
of it, and the computer does not execute it), and its comment says what goes wrong — and ✅ marks the right way
when it follows a wrong one.

> **📖 Glossary** (the words used in the paragraphs above; for now it is enough to have seen them)
> - **TypeScript**: a way of adding type annotations to JavaScript. You give variables (the names of values) and
>   functions a type, and a checker program goes over the code for you before it runs.
> - **Thread**: one independent line of work inside a program; think of it as one worker. Chapter 13 shows how
>   several workers work together.
> - **Promise**: JavaScript's ticket for "the result comes later". You start something that has to wait, JavaScript
>   hands you a ticket at once, and you collect the result with it when the work is done.
> - **`async` / `await`**: the two JavaScript keywords (words the language keeps for itself, with a fixed meaning)
>   for things that have to wait. `async` marks a function that can pause and wait in the middle; `await` means
>   "stand here and wait for its result".
> - **`unsafe` code**: a small place where the safety rails are taken down. Inside it the compiler no longer
>   checks for you, and when something goes wrong it is your responsibility (Chapter 14).
> - **WebAssembly**: a format for compiled programs that browsers and Node.js can both run. There is a section on
>   it below.
> - **Testing**: writing code on purpose, to check that other code does the right thing.
> - **crate**: a Rust "package", that is, a piece of code that is written and ready to use.
> - **API**: the "service window" a program opens to other programs. For example, other programs ask the URL
>   shortener of Chapter 17, through its API, to turn a long URL into a short one.

***

## The Case for Rust

> **📖 Glossary** (terms of this section)
> - **JavaScript engine**: the program that actually runs JavaScript code. Node.js uses V8, and so do browsers
>   such as Chrome.
> - **Machine code**: the instructions a computer chip can execute directly. Compiling means translating the code
>   a person wrote into machine code.
> - **Just-in-time compilation (JIT)**: translating code into machine code while the program is already running.
> - **Warm-up**: when a program has just started, the often-used code is not translated into machine code yet; the
>   program has to run for a while before it reaches its normal speed.
> - **CPU-bound / I/O-bound**: the CPU is the part of the computer that does the calculations. When a program spends
>   its time mostly on calculating, it is CPU-bound; when it spends it mostly on waiting for data from outside
>   (reading a database, waiting for a network), it is I/O-bound. I/O is short for "input/output".
> - **Memory safety**: a program never touches memory it should not touch, such as a block that was freed and may
>   already be used by something else.
> - **Ownership**: in Rust every value has exactly one owner. When the owner goes away, the memory of the value is
>   freed (Chapter 7).
> - **Module**: a piece of code that can be used on its own.
> - **Front end**: the part of an application that the user sees and clicks in the browser.
> - **DOM**: the tree of objects the browser builds for a web page; every button and every piece of text on the
>   page is an object in that tree.

### Predictable Performance

Node hands your file to V8, the JavaScript engine. V8 starts running it at once and compiles the functions that are
used most to machine code while the program runs; that is just-in-time compilation (JIT). So a Node program needs
**time to warm up**, and V8's **garbage collector** — the part that frees the memory of objects nobody uses any
more — runs from time to time, and while parts of that work run, the program has to wait.

Rust is compiled ahead of time: `cargo build` turns the whole program into machine code before anybody runs it.
Nothing warms up, there is no garbage collector, and a value is freed when its owner disappears (Chapter 7).

> **💡 Analogy**
> Think of a conference with simultaneous interpreters: a speaker talks, the interpreters translate as they go, and
> the sentences that come up often go more and more smoothly as the talk goes on. That is like JavaScript's
> just-in-time compilation and warm-up. Halfway through the meeting, somebody comes in with a trolley to collect the
> waste paper, and everybody has to wait a moment: that is like garbage collection. Rust's way is to translate the
> whole script before the meeting, print it as a booklet and give one to everybody, so that at the meeting it is
> simply read out. And every thing in the room carries its owner's name on it; the owner takes it along when
> leaving, so nobody has to come and collect anything.
>
> In program terms: the script is your code; the simultaneous interpreter is V8; the printed booklet is the machine
> code; the waste-paper trolley is the garbage collector; the things with names on them are the values with owners,
> and "the owner takes it along when leaving" is ownership freeing memory.

For CPU-bound work — work that is mostly calculation — Rust is usually faster than Node: by a lot in some cases and
by a little in others. For I/O-bound work (waiting for a database or a network) the difference is often small,
since both spend most of their time waiting. Measure your own case instead of trusting anybody, and compare a
release build (`cargo run --release`, Chapter 2): debug builds are much slower and no fair comparison.

### Memory Safety Without a Garbage Collector

JavaScript is memory-safe: the garbage collector keeps every object alive as long as something can reach it. Rust is
memory-safe without one: in safe Rust the compiler refuses any program that would read memory after it was freed or
free the same memory twice (`unsafe` code, Chapter 14, can break these rules). The price is that you tell the
compiler who owns each value (Chapter 7), the part of Rust that takes longest to learn.

### Types That Are Enforced

TypeScript checks your types when you compile with `tsc`, and then it removes them: the JavaScript it emits has no
types left in it, and from then on nothing checks a value at run time. Plain JavaScript does have types —
`string`, `number`, `boolean`, `object` and a few more — but they belong to the values, not to the variables; the
engine notices a wrong type while the program is running, and then it converts the value or throws.

Rust types are gone at run time as well, but in another sense: the compiler has already checked them, and they have
shaped the program. A type decides how many bytes a value occupies, which methods it has and which code is
generated for it — once, before the program runs, instead of again and again while it is running.

> **💡 Analogy**
> A JavaScript value is like a storage box without a label: you find out what is inside only by opening it.
> TypeScript is like putting a label on every box while packing, and then tearing all the labels off before
> shipping, so that at the destination each box still has to be opened to see what it holds. Rust is like having
> the boxes made to order from their labels: the label decides how big the box is and what fits into it, and every
> box was checked one by one before it left the factory.
>
> In program terms: the boxes are values; the labels are types; the one who tears the labels off is `tsc`, which
> deletes the types once it has checked them; the inspector at the factory is the Rust compiler.

To make it concrete: JavaScript has an operator of its own, `typeof`, for asking "what type is this value?". Its
answers are sometimes odd.

> **📖 Glossary** (the words of the next two examples)
> - **`typeof`**: a JavaScript operator that means "ask what type this value is". The answer is a piece of text,
>   such as `"number"`.
> - **Operator**: a symbol in code that does one small thing, such as the plus sign `+`, or `===`, which compares
>   two values.
> - **`null`**: a special value in JavaScript that means "there is no value here". It and `undefined` both mean
>   "there is no value here", but they are two different values: `undefined` is "it was never mentioned at all",
>   for example a property the object does not have; `null` is "the data says outright: nothing".

```js
// JavaScript — a variable holds anything; to know what you have, you can only ask typeof at run time
let value = 3;
console.log(typeof value);        // "number"
value = "three";                  // the same variable now holds a piece of text: nobody stops it
console.log(typeof value);        // "string"
value = null;                     // null means "there is no value here"
console.log(typeof value);        // "object" — it means "no value", yet it is called an "object"
console.log(typeof NaN);          // "number" — NaN means "not a number", yet its type is called "number"
console.log(typeof [1, 2]);       // "object" — an array (an ordered list of values) is called an "object" too
```

`value` goes from a number to a piece of text to `null` in one and the same variable, and `typeof` answers
`"object"` for `null` and `"number"` for `NaN`. To rely on `typeof` for knowing what you are holding, you have to
learn these exceptions one by one.

```rust
// Rust — a variable has one type from beginning to end, so there is nothing to ask
fn main() {
    let count: u32 = 3;                   // count is a u32 (a kind of integer), and it always will be
    let name: &str = "Ada";               // name is a piece of text, and it always will be
    println!("{count} {name}");           // 3 Ada
    // count = "three";
    // ❌ error[E0308]: mismatched types (count can only hold an integer; a piece of text does not fit)
    // name = 3;
    // ❌ error[E0308]: mismatched types (name can only hold a piece of text; an integer does not fit)
}
```

What the Rust code above does: the `: u32` in `let count: u32 = 3` says in plain words that `count` is a `u32`, a
kind of integer; `name` has the type `&str`, a piece of text. From that line to the end of the program, `count` is a
`u32` and `name` is text. Give `count` a piece of text, or `name` a number, and the compiler reports `E0308`:
mismatched types.

So Rust has no need for `typeof`: a variable has one type, it never changes, and the compiler has known it all
along, so you do not have to ask. The two oddities of `typeof null` and `typeof NaN` have no place in Rust either:
no value that means "nothing" fits into `count` ("no value" is expressed by a type in Rust, as the `Option` later in
this chapter shows), and NaN only exists in floats, so it does not fit into an integer (Chapter 3).

### WebAssembly: Rust in the Browser and in Node

WebAssembly (Wasm) is a binary format for compiled programs that browsers and Node can run. It is not tied to one
language, and Rust has some of the best tools for it. So Rust can run where your front end runs: a slow part of a
web application, such as resizing an image or running a parser, can be a Rust module that your JavaScript calls
like a function. WebAssembly cannot touch the page itself: the DOM, the browser's tree of objects that represents
the page, is only reachable from JavaScript, so the interface stays in JavaScript. Chapter 14 builds such a module.

***

## JavaScript Pain Points, and What Rust Does About Them

> **📖 Glossary** (the words you need to read the code below)
> - **bug**: a mistake in a program.
> - **Variable**: a value with a name, such as `cart`.
> - **Parameter**: the input a function receives.
> - **Return value**: the result a function hands back when it is done.
> - **Property**: one entry of an object.
> - **Array**: several values in order, in one row.
> - **String**: a piece of text.
> - **JSON**: a common text format for data; servers often send it to a web page.
> - **`console.log`**: the JavaScript way of printing a line on the screen.
> - **`println!`**: the Rust way of doing the same thing.
> - **`match`**: the Rust way of listing every case of a value and writing down what to do in each one.
> - **`Option` / `Result`**: two "one out of two" boxes. `Option` is either `Some` (with a value inside) or `None`
>   (no value); `Result` is either `Ok` (success, with the result inside) or `Err` (failure, with the error inside).

Six bugs you have probably met follow, each shown the JavaScript way and then the Rust way.

### Run-Time Type Errors

A JavaScript function accepts any argument, and a wrong type often does not even throw: the value is converted and
the wrong result travels on. TypeScript catches the mistake when it is written in the source; the data that
`JSON.parse` or the `.json()` method of a `fetch` response returns has the type `any` until you check it.

```js
// JavaScript — the types are whatever the caller passes
function total(cart) {
  let sum = 0;
  for (const item of cart) sum += item.price;
  return sum;
}
console.log(total([{ price: 10 }, { price: "2" }]));   // "102" — no error, wrong answer
```

> **💡 Analogy**
> A JavaScript function is like a cashier who accepts anything: you hand over a slip of paper with "2" written on
> it, and they do not say no; they put it next to the 10 dollars and tell you that the total is "102". A Rust
> function is like a printed form in which every box says "numbers only here": write text in a box, and the form is
> handed back to you before it is accepted.
>
> In program terms: the cashier and the form are both functions; "numbers only" on the box is the type `f64`; the
> one who hands the form back is the compiler.

```rust
// Rust — the mistake is a compile error, and data from outside is checked when it is parsed
#[derive(serde::Deserialize)]
struct Item { price: f64 }

fn main() {
    // let item = Item { price: "2" };
    // ❌ error[E0308]: mismatched types (the line under the arrow reads expected `f64`, found `&str`: an f64 was needed here, you gave a piece of text)
    let cart: Result<Vec<Item>, _> = serde_json::from_str(r#"[{"price": 10}, {"price": "2"}]"#);
    match cart {
        Ok(items) => println!("{}", items[0].price),
        Err(error) => println!("{error}"),      // invalid type: string "2", expected f64 …
    }
}
```

What the Rust code above does: `struct Item { price: f64 }` defines a struct `Item`. A struct is Rust's way of
packing a few pieces of data together; it is the counterpart of a JavaScript object. `Item` has one entry, `price`:
an entry of an object is called a property, an entry of a struct is called a field. The type of `price` is `f64`, a
number with a decimal point. This is the Rust counterpart of a TypeScript `interface Item { price: number }` — an
interface is TypeScript's way of fixing what a value of this kind must look like: it must have a `price`, and that
must be a number. A Rust struct is stricter: an `Item` has exactly the fields written here, no more and no fewer.
The commented-out line tries to make an item whose price is a piece of text, and the compiler reports `E0308`:
mismatched types — an `f64` was needed here, and you gave a piece of text (`&str`).

`#[derive(serde::Deserialize)]` makes the `serde` crate generate the code that turns JSON into an `Item`. In the
JSON that `serde_json::from_str` reads, the price of the second item is the string `"2"` again. It does not force
an `Item` into existence; it returns a `Result`: `Ok` with the list of items, or `Err` with an error message, because
`"2"` is not a number. This time the result is an `Err`, so what is printed is the error message: `"2"` is a string,
not an `f64`. (`r#"…"#` is a string in which quotation marks need no escapes; `serde`: Chapter 15.1.)

Note one point that is easy to get wrong: JSON is read only while the program runs, so the compiler cannot know in
advance what it looks like. For data that comes from outside, Rust's answer is therefore not "stopped at compile
time" but "this may fail", written into the return type of `serde_json::from_str`, which forces you to deal with it.

### `null` and `undefined`

In JavaScript any property can be missing, and a missing value is noticed only when something tries to use it.

```js
// JavaScript — find() returns undefined when nothing matches
const users = [{ id: 1, name: "Ada" }];
const user = users.find((candidate) => candidate.id === 2);
console.log(users[0].name);   // "Ada"
// console.log(user.name);    // ❌ TypeError: Cannot read properties of undefined (reading 'name')
```

```rust
// Rust — "there is no value" is part of the type: Option<T> is either Some(value) or None
fn name_of(id: u32) -> Option<String> {
    match id {
        1 => Some(String::from("Ada")),
        _ => None,
    }
}

fn main() {
    match name_of(1) {
        Some(name) => println!("hello {name}"),     // hello Ada
        None => println!("no such user"),
    }
    // println!("{}", name_of(2).to_uppercase());
    // ❌ error[E0599]: no method named `to_uppercase` found for enum `Option<T>` in the current scope (there is no such method on Option; the type here is `Option<String>`)
}
```

What the Rust code above does: `name_of` takes an id and returns an `Option<String>`. `Option` is a Rust enum, that
is, a box that holds one out of several things: either `Some`, with a value inside, or `None`, with nothing. The `T`
in `Option<T>` is a placeholder that is replaced by the real type in use, so `Option<String>` means "either a
string, or nothing". For id 1, `name_of` returns `Some("Ada")`; for any other id, it returns `None`. The `match` in
`main` lists both cases: with a name it prints `hello Ada`, without one it prints `no such user`. The commented-out
line tries to call `to_uppercase()` (which turns letters into capitals) directly on the result of `name_of(2)`, and
the compiler reports `E0599` for it: there is no such method on `Option`.

`Option<T>` has two variants: `Some`, with a value inside, and `None`. `to_uppercase` is a method of the `String`
inside, so you cannot call it without deciding what happens for `None`; `match` is the most direct way to decide.
Rust has neither `undefined` nor `null`, so `Cannot read properties of undefined` cannot exist. TypeScript's strict
mode already makes you check the result of `find()`; it cannot know that a field is missing in the JSON a server
sends you. Chapter 6 covers `Option`; a missing JSON field becomes a `None` when the struct declares that field as
an `Option` (Chapter 15.1).

> **💡 Analogy**
> In JavaScript, you reach into a box to take something out, and only once it is open do you find that it is empty
> (`undefined`) — and that reach has already caused the damage. In Rust, the box carries a label saying "there may
> be something in it, or there may be nothing": before you take anything out, you have to look at the label first
> and say what happens when the box is empty.
>
> In program terms: the box is `Option`; "something" on the label is `Some`, "nothing" is `None`; "look at the
> label before you reach in" is `match`.

### Implicit Coercion

JavaScript converts values silently when an operation needs another type — consistently, but often surprisingly.

```js
// JavaScript — ==, + and the arithmetic operators convert their operands
console.log(1 == "1");          // true
console.log(1 + "1");           // "11"
console.log("5" - 1);           // 4
console.log(Number("abc"));     // NaN — "not a number", a value of type number
console.log(NaN == NaN);        // false
```

```rust
// Rust — a conversion is written out, and one that can fail returns Result
fn main() {
    let a = 1;
    let b = "1";
    // println!("{}", a == b);
    // ❌ error[E0277]: can't compare `{integer}` with `&str`
    println!("{}", a.to_string() + b);              // "11"
    // println!("{}", b - a);
    // ❌ error[E0369]: cannot subtract `{integer}` from `&str`
    let n: i32 = "5".parse().expect("a number");
    println!("{}", n - 1);                          // 4
    println!("{}", "abc".parse::<i32>().is_err());  // true — an Err, not a NaN
}
```

What the Rust code above does: `a` is the number 1 and `b` is the text `"1"`. Writing `a == b` outright gets `E0277`
from the compiler: an integer cannot be compared with a piece of text. Writing `b - a` gets `E0369`: an integer
cannot be subtracted from a piece of text. Whatever conversion you want, you have to write it out yourself:
`a.to_string()` turns the number into text in plain sight, and joining it to `b` gives the string `"11"`.

Rust does not convert for you: `1 == "1"` and `"5" - 1` do not compile. To turn text into a number you call
`parse`, and because `"abc"` cannot become one, `parse` returns a `Result`: `Ok(5)` or `Err`. The last line,
`is_err()`, asks "is this an `Err`?", and the answer is `true`: what you have here is an `Err`, not a NaN. An integer
in Rust can never be NaN; Rust's `f64` is the same floating-point type as JavaScript's `number`, so NaN exists there
too (Chapter 3). `expect` returns the value of an `Ok` and stops the program on an `Err`; Chapter 9 shows better ways.

### Errors Across Async Boundaries

> **📖 Glossary** (terms of this section)
> - **Async**: starting something and not standing there waiting for it; you come back and deal with it once it has
>   a result.
> - **Resolve / reject**: the two endings of a promise. When the thing gets done, the promise is resolved; when it
>   fails, it is rejected.
> - **Console**: the place in a browser or in Node.js where what a program prints is shown.
> - **Signature**: the first line of a function, which says what the function is called, what it takes and what it
>   returns.

An `async` function does not throw where you call it: it returns a rejected promise, and nobody may be waiting.

```js
// JavaScript — an async function turns its error into a rejected promise, and try/catch does not catch that
async function loadUser(id) {
  if (id !== 1) throw new Error(`user ${id} not found`);
  return { id, name: "Ada" };
}
try {
  // loadUser(2);           // ❌ no await and no catch: this try/catch never sees the rejected promise
  console.log("still running");
} catch (error) {
  console.log("never reached");
}
```

```rust
// Rust — the signature of a function says that it can fail
fn load_user(id: u32) -> Result<String, String> {
    if id != 1 {
        return Err(format!("user {id} not found"));
    }
    Ok(String::from("Ada"))
}

fn main() {
    match load_user(2) {
        Ok(name) => println!("hello {name}"),
        Err(message) => println!("error: {message}"),   // error: user 2 not found
    }
}
```

What the Rust code above does: the signature of `load_user` says that its return value is a `Result<String, String>`:
on success there is a string inside, on failure a piece of error message. For an id other than 1 it returns an `Err`
holding `user 2 not found`; for id 1 it returns an `Ok` holding `Ada`. `main` uses a `match` to write out both
cases. This time the result is an `Err`, so `error: user 2 not found` is printed.

`Result<T, E>` is either `Ok` with a value or `Err` with an error, and it is written in the signature, so a caller
that ignores it gets a warning from the compiler. In the browser the JavaScript example only prints an error to the
console; in Node it ends the process. Rust's `async` functions follow the same rule: the failure is written into the
type they return, so it cannot hide (Chapter 13.1).

> **💡 Analogy**
> You order a meal at a fast-food counter, and the clerk hands you a pickup ticket first: that is the promise. When
> the meal is ready, the ticket is made good; when the dish is sold out, the ticket is void, and that is the
> rejection. If you stuff the ticket into your pocket, neither standing at the pickup counter to wait (`await`) nor
> telling the clerk "let me know if it sells out" (`.catch(…)`), that void ticket is nobody's business any more.
>
> In program terms: the pickup ticket is the promise; ordering is calling `loadUser`; "sold out" is the rejected
> promise. Rust's way is more like a clerk who writes "success" or "failure" on the order slip and puts it into your
> hand there and then, so that you cannot pretend not to see it: that slip is the `Result`.

### Shared Mutable State

> **📖 Glossary** (terms of this section)
> - **Reference**: a "signpost" that says "the thing is over there"; it is not the thing itself.
> - **Borrow**: leaving the ownership where it is and only borrowing the thing from its owner for a while. Written
>   `&`, it is a shared reference: you can look, but not change. Written `&mut`, it is a mutable reference: you can
>   change the value.
> - **`Vec`**: a list that can grow and shrink; Chapter 5 covers it.

In JavaScript, `const` only means that the variable cannot be assigned again; the object it points to can still be
changed by any function that receives it.

```js
// JavaScript — a function that receives an object can change it
const cart = ["bread", "apple"];
function process(items) {
  items.sort();                // a change the caller did not ask for
}
process(cart);
console.log(cart);             // ["apple", "bread"] — changed behind the caller's back
```

`sort()` sorts the array in place and makes no copy, so after `process(cart)` the caller's cart is sorted, although
nobody asked for that.

> **💡 Analogy**
> You have a notebook, and a classmate wants to borrow it. JavaScript's way: whoever holds it can read it and write
> in it, and you never know who wrote what. Rust's way: when it is borrowed, it has to be said whether this is
> "just looking" (`&`) or "writing in it" (`&mut`). Somebody who said "just looking" and then picks up a pen is
> stopped on the spot.
>
> In program terms: the notebook is the two items in `cart`; the classmates who come to borrow are the functions
> `process` and `count`; `&` is "just looking" and `&mut` is "writing in it"; the one who stops it on the spot is
> the compiler.

```rust
// Rust — a function changes its argument only through &mut, which the caller must write too
fn process(items: &mut Vec<String>) -> usize {
    items.sort();                  // allowed: the parameter is &mut
    items.len()
}

fn count(items: &[String]) -> usize {
    // items.sort();
    // ❌ error[E0596]: cannot borrow `*items` as mutable, as it is behind a `&` reference (it is only a shared reference, and cannot be used as a mutable one)
    items.len()
}

fn main() {
    let mut cart = vec![String::from("bread"), String::from("apple")];
    println!("{} {}", process(&mut cart), count(&cart));   // 2 2 — `&mut` says: this call may change `cart`
}
```

What the Rust code above does: the parameter of `process` is written `&mut Vec<String>`, which means "borrow a
`Vec`, and allow changes", so calling `items.sort()` inside it is allowed. The parameter of `count` is written
`&[String]`, with only a `&`, which means "borrow it just to read"; if it called `items.sort()` inside, the compiler
would report `E0596`: it is only a shared reference and cannot be used as a mutable one. In `main`,
`process(&mut cart)` is called first and then `count(&cart)`. Both functions return the length of the list, so `2 2`
is printed.

`&mut` in the parameter and `&mut` at the call site: a function cannot change the data it borrows unless both
places say `&mut`, so every call that may change its argument is easy to find. A binding without `mut` cannot be
reassigned or changed, which is why `cart` needs `let mut`. The same rule stops two pieces of code from changing
the same value at once (Chapters 7 and 13).

There is a problem that hides even better: you do not even need a function. As soon as an object is assigned to
one more variable, it is shared.

```js
// JavaScript — assigning an object to another variable only adds a name: change one, and all of them change
const defaults = { theme: "light", fontSize: 14 };
const ada = defaults;            // no copy: ada and defaults are the same object
const grace = defaults;          // grace points to this same object too
ada.theme = "dark";              // Ada only wants to change her own settings…
console.log(grace.theme);        // "dark" — …and Grace's settings have changed as well
console.log(ada === defaults);   // true — different names, one object
```

`const ada = defaults` copies nothing: `defaults`, `ada` and `grace` are three names for one and the same object,
so the change made through `ada` shows up through `grace`.

```rust
// Rust — an assignment is not "one more name" but handing the value over: this is called a move
struct Settings {
    theme: String,
    font_size: u32,
}

fn main() {
    let defaults = Settings {
        theme: String::from("light"),
        font_size: 14,
    };
    let ada = defaults;                    // this value belongs to ada now
    // println!("{}", defaults.theme);     // ❌ error[E0382]: borrow of moved value: `defaults` (defaults has been handed to ada and cannot be used any more)
    println!("{} {}", ada.theme, ada.font_size);   // light 14
}
```

What the Rust code above does: `Settings` is a struct, the counterpart of a JavaScript object. It has two entries,
that is, two fields: `theme` and `font_size`. `let ada = defaults` does not mean what it means in JavaScript: it
does not give the value one more name; it hands the whole value in `defaults` over to `ada`. This is called a
**move**. After the hand-over, `defaults` cannot be used any more: the commented-out line wants to print
`defaults.theme`, and the compiler reports `E0382`: you used a value that has been moved. `ada` has everything, so
`light 14` is printed.

> **💡 Analogy**
> A thing is kept in a shared storage room, and whoever needs it is given a signpost that says "the thing is in
> locker 3". That is JavaScript's way: the signpost can be copied many times, everybody holds one, and anybody who
> holds one can go and change what is in the locker; whoever changed it, everybody else sees the change the next
> time they open the locker. Rust's way is to put the thing straight into the other person's hands: once it is in
> their hands, your own hands are empty, and two people can never change the same thing at the same time.
>
> In program terms: the thing in locker 3 is the object `{ theme: "light", fontSize: 14 }`; the signposts are the
> variables `defaults`, `ada` and `grace`, which all point at the same object; "putting the thing into the other
> person's hands" is `let ada = defaults`, the move; the rule that every value has exactly one owner is called
> ownership.

Sometimes you do want several settings, each changing on its own. Rust does not secretly copy for you, but you can
say so.

```rust
// Rust — when you want several independent settings, copy one for each, in plain sight
#[derive(Clone)]
struct Settings {
    theme: String,
    font_size: u32,
}

fn main() {
    let defaults = Settings {
        theme: String::from("light"),
        font_size: 14,
    };
    let mut ada = defaults.clone();        // a copy, handed to ada
    let grace = defaults.clone();          // another copy, handed to grace
    ada.theme = String::from("dark");      // what changes is ada's own copy
    println!("{} {} {}", defaults.theme, ada.theme, grace.theme);   // light dark light
    println!("{}", grace.font_size);       // 14
}
```

What the Rust code above does: `#[derive(Clone)]` asks the compiler to write, for `Settings`, the code that says
"how to make a copy"; `defaults.clone()` then really makes a new, independent value. The `mut` in `let mut ada` was
mentioned above: a variable without `mut` cannot be changed, and `ada`'s theme is about to change, so it has to be
there. After `ada` changes to dark, `defaults` and `grace` are still light; the three do not affect one another, so
`light dark light` is printed.

The three variables each change on their own, and what makes that so is not luck but the `.clone()` you wrote with
your own hands. Leave it out, write `let mut ada = defaults;`, and the line that prints `defaults.theme` no longer
compiles: `defaults` has already been handed to `ada`. The compiler reminds you in its message that you can make a
copy. Moving and borrowing are both part of ownership, which Chapter 7 covers in detail.

### Heavy Dependencies

> **📖 Glossary** (terms of this section)
> - **Dependency**: a package written by somebody else that your code uses.
> - **npm**: the package manager on the JavaScript side; it downloads and manages packages.
> - **Cargo**: Rust's butler. It downloads dependencies, compiles, runs and tests, all for you.
> - **Build**: the process of turning source code into an executable. An **executable** is a program file that the
>   computer can run directly.
> - **Framework**: code that sets up the skeleton of a program for you, so that you only fill in your own logic.
> - **Server**: a program that keeps running and waits for requests to answer. A **port** is the "door number" that
>   each program on the same computer keeps to itself.

A Node application carries its dependencies with it: `npm install` fills `node_modules` with every package your
code imports and with everything those packages import in turn, and the program loads them from that folder every
time it starts. A Rust project has dependencies too, but Cargo, Rust's package manager, compiles them into your
program at build time: after `cargo build --release` the result is one executable that starts without loading
anything from a package folder. That does not make the dependency list shorter; it makes the running program
independent of it.

```js
// JavaScript — the dependencies must be in node_modules when the program starts
import express from "express";
const app = express();
app.get("/", (request, response) => response.send("hello"));
app.listen(3000);
```

```rust
// Rust — the same server with axum, a Rust web framework, compiled into one executable; a preview of Chapter 15
use axum::{routing::get, Router};

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(|| async { "hello" }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
```

What the Rust code above does: with `axum`, a Rust web framework, this builds the same server.
`Router::new().route("/", get(…))` registers the same rule: a visit to `/` is answered with `hello`.
`TcpListener::bind("127.0.0.1:3000")` makes the server wait on port 3000, and the last line starts receiving
visitors; it does not stop by itself. The `async`, `.await` and `#[tokio::main]` in it are Rust's way of dealing with
"things that have to wait"; Chapter 13.1 covers them.

The Rust block previews Chapter 15: the same server, not much longer than the Express one, answering `hello` on
http://localhost:3000.

You do not need to run it yet; wait until Chapter 2 has installed Rust and set up a project. It uses two crates,
`axum` and `tokio`, which you add with `cargo add axum` and `cargo add tokio --features full` (`#[tokio::main]`
needs tokio to work). When you run `cargo run`, the program prints nothing once it has compiled, and that is normal:
it only waits on port 3000 for visitors. Open http://localhost:3000 in a browser at that moment, and what you see is
`hello`. To stop it, press Ctrl+C in the terminal window that runs it.

> **💡 Analogy**
> A Node.js program is like a picnic party that has to bring the whole pantry along every time: all the ingredients
> are in the pantry (`node_modules`), one missing item means no meal, so the whole thing has to be loaded on the
> cart every time they go out. A Rust program is like a bento box made in advance: the ingredients are already
> cooked into the box, and one box (the executable) is all you take.
>
> In program terms: the ingredients are the dependencies; what cooks them into the bento is Cargo's build; the bento
> is the executable. There are not fewer ingredients; they just do not have to be carried along every time.

***

## When to Choose Rust, and When to Stay with JavaScript

> **📖 Glossary** (terms of this section)
> - **Runtime**: the program that runs the code of a certain language. Node.js and Deno are both JavaScript runtimes.
>   This is not the same thing as the "run time" from before (the time while a program is running); in English the
>   two differ only by a space.
> - **Back end**: the part of a program that runs on a server and that the user never sees.
> - **SDK**: a ready-made toolkit that the provider of a service gives out, so that your program can use the service
>   without trouble.
> - **Command-line tool**: a program you use by typing commands. You type a command, press Enter, and it runs and
>   prints the result for you.
> - **Script**: a piece of code that is written once and then run by the computer, step by step.

### Choose Rust When

- A part of your application is CPU-bound and Node is not fast enough: image or audio processing, parsing large
  files, compression, cryptography.
- A program must start at once and run without a runtime installed, such as a command-line tool.
- Correctness matters more than the time it takes to write the code: a parser for untrusted input (data from outside
  that may hide bad content), a service where a crash costs money.
- You need WebAssembly in the browser, or a service that must use little memory: a Rust process holds no
  JavaScript engine and no garbage-collected heap (measure it).

### Stay with JavaScript or TypeScript When

- The work is the user interface: the DOM is JavaScript's home, and so are the front-end frameworks.
- The application mostly moves data between a database and an API, and the speed of Node has never been a problem.
- You need an npm package that has no Rust equivalent, such as the SDK of a particular service.
- The code changes every day, or depends on dynamic tricks such as `Proxy` (a "middleman" put in front of an object,
  through which every operation on it passes first), or on objects whose shape changes while the program runs:
  prototypes, scripts, internal tools.

### Consider Both

The common pattern is a split rather than a choice: Rust for a WebAssembly module or a service that has to be fast
or must not fail, JavaScript for the interface and everything around it. A back end can stay on Node while a single
service is written in Rust. [Ch. 15.2 — Incremental Adoption Strategy](ch15-2-incremental-adoption-strategy.md)
shows how to introduce Rust into an existing project one step at a time.

***

## Real-World Impact

> **📖 Glossary** (terms of this section)
> - **Tool chain**: the whole set of tools used while developing, such as the compiler, the bundler and the linter.
> - **Bundler**: a tool that combines many code files into one (or a few) files.
> - **Parser**: a program that reads a piece of text into a structure, following rules.
> - **Linter**: a tool that finds suspicious ways of writing in the code.
> - **Formatter**: a tool that tidies up the indentation, spaces and line breaks of the code without changing what
>   the code means.
> - **JSX**: a way of writing the structure of a page directly inside JavaScript code.
> - **Next.js / Parcel**: two JavaScript tools. Next.js is a framework for web applications; Parcel is a bundler.

If you work with Next.js or Parcel, you have been running Rust for years without noticing: a part of the
JavaScript tool chain is written in it.

| Tool | What it does for you | Written in |
|---|---|---|
| Deno | a runtime for JavaScript and TypeScript | Rust, around the V8 engine |
| SWC | a compiler for JavaScript, TypeScript and JSX | Rust |
| Turbopack | the bundler behind Next.js | Rust |
| Parcel | a bundler for web applications | Rust |
| Oxc | a parser, linter, formatter and more for JavaScript | Rust |
| Biome | a formatter and linter for web code | Rust |

Companies use it too. Cloudflare, the company behind the Cloudflare network and its Workers platform (a service
that runs your code on its servers), uses Rust in its own infrastructure. npm, the company behind the package
registry (the place where all npm packages are kept), uses Rust for its authorisation service, which decides what a
user may do with a package, for example whether they may publish it.

***

## Language Philosophy: A Comparison

**JavaScript leans towards running instead of complaining.** A missing value is `undefined` rather than an error, a
wrong type is converted, and an object can get a new field at any time. The engine works out what your code means
while it runs, which makes the language quick to start with and very flexible, and moves the surprises to run time.

**Rust decides everything before the program runs.** The compiler wants to know every type and the owner of every
value, and it wants every failure a function can report written into its return type. You pay with a longer time
to the first working version and a steeper start; you get a program whose behaviour does not change in production
because the data looked different from expected.

Rust does not make bugs impossible — your logic can still be wrong, and a program can still stop with a panic — and
it is not only for operating systems: a web service, a command-line tool or a WebAssembly module is ordinary Rust.

> **💡 Analogy**
> A trip you set off on with no planning is like JavaScript: the things are thrown into the bag first, and whatever
> is missing or wrong gets sorted out when you arrive. A trip with a checklist, booked tickets and checked passports
> before departure is like Rust: more work during the preparation, fewer surprises on the road. Of course, however
> careful the checklist, you may still book the wrong date — that is your own logic going wrong.
>
> In program terms: the checklist is types and ownership; the checks before departure are the compiler's work; the
> surprises found on the road are run-time bugs; booking the wrong date is your logic error, which Rust cannot do
> anything about.

### Common Mistakes

> **📖 Glossary** (terms of this section)
> - **Placeholder**: a gap left in the first piece of text of `println!` to be filled in, written `{}`. The values
>   after it are filled in, in order.
> - **Format string**: the first piece of text inside the parentheses of `println!`. It decides what the printed line
>   looks like.
> - **Error message**: what the compiler prints when it refuses to let your code through. It carries the line number
>   of the problem, and often a way to fix it.

While reading this chapter you probably want to paste the code into the Rust Playground and try it. The first few
times you do, the two errors below are the easiest to run into. They have the same root: a JavaScript habit brought
over as it is.

**Mistake 1: using `println!` the way `console.log` is written.**

JavaScript's `console.log("Total:", total)` prints as many values as you like, separated by commas. Writing
`println!` in the same way:

```rust,ignore
// Rust — ❌ written like console.log("Total:", total): the values are handed straight to println!
fn main() {
    let total = 7 + 3;
    println!("Total:", total);
}
```

```text
error: argument never used
 --> src/main.rs:4:24
  |
4 |     println!("Total:", total);
  |              --------  ^^^^^ argument never used
  |              |
  |              formatting specifier missing
  |
help: format specifiers use curly braces, consider adding a format specifier
  |
4 |     println!("Total:{}", total);
  |                     ++
```

This is a complete compiler message (`src/main.rs` is the file that holds this code). You do not need to read all of
it; look at three places. The first line is the conclusion: ``argument never used`` (one of the arguments is not
used). The `--------` in the middle points at `"Total:"`, and the line under it, ``formatting specifier missing``,
says that the format specifier is missing — that is, the placeholder. `^^^^^` points at `total`: that is the
argument that is not used. The `help` at the bottom gives the fix straight away: add a `{}` to the text, and `++`
is the two characters it suggests you add.

Why it goes wrong: unlike `console.log`, `println!` does not print the comma-separated values one by one; it only
knows the `{}` in the first piece of text. With no `{}` at all in the text, the `total` after it has nowhere to go.
The fix: write a `{}` at the place where you want the value to show.

```rust
// Rust — ✅ put a {} in the text, and the value is filled in at that place
fn main() {
    let total = 7 + 3;
    println!("Total: {}", total);   // Total: 10
}
```

Whenever you see ``argument never used``, first count: how many `{}` are there in the text, and how many values after
it? When you try it yourself, you will find that the compiler adds a warning after this message:
``unused variable: `total` ``, meaning that the variable `total` is not used. It has the same cause, and once you
have fixed things the way above, this warning is gone too.

**Mistake 2: using the `Result` box as if it were the number inside.**

In JavaScript, `Number("17") + 1` is simply `18`: once the text has become a number, you can add 1 to it right away.
Writing Rust in the same way:

```rust,ignore
// Rust — ❌ parse hands back a Result box, not a number
fn main() {
    let age_text = "17";
    let next_age = age_text.parse::<i32>() + 1;
    println!("{next_age}");
}
```

```text
error[E0369]: cannot add `{integer}` to `Result<i32, ParseIntError>`
   --> src/main.rs:4:44
    |
  4 |     let next_age = age_text.parse::<i32>() + 1;
    |                    ----------------------- ^ - {integer}
    |                    |
    |                    Result<i32, ParseIntError>
```

Look only at the arrows. The first line is the conclusion: you cannot add an integer to a `Result`. The `^` points
at the plus sign. The long line on the left points at `age_text.parse::<i32>()`, and the note under it says that
this is not a number but a `Result<i32, ParseIntError>`, that is, a box; the short line on the right points at `1`,
which is the integer.

Why it goes wrong: as said earlier in this chapter, `parse` can fail, so it hands back not a number but a `Result`:
only when it succeeds does the box hold a number. A box cannot be added directly. The fix: first take the number
out of the box. Here `expect` is used: if the box is an `Ok`, it hands over the number inside; if it is an `Err`, it
stops the program.

```rust
// Rust — ✅ take the number out of the box first, then add
fn main() {
    let age_text = "17";
    let age = age_text.parse::<i32>().expect("a number");
    println!("{}", age + 1);   // 18
}
```

`ParseIntError` is the kind of error that goes into the box when `parse` fails: something went wrong while turning
a piece of text into an integer. Stopping the program is not the only way; Chapter 9 shows how to handle a failure
properly.

### Going Deeper: What the Compiler Catches and What It Does Not

> **📖 Glossary** (terms of this section)
> - **Precision**: how many significant digits a number keeps. With too little precision, a calculated result is
>   off by that little bit.
> - **Logic**: the arrangement in a program of "what is done first, what comes next, and which way to go in which
>   case". Logic that is written wrong is called a logic error.

By now you may feel that with a compiler, a Rust program cannot go wrong. That is not so. The compiler is capable,
but it only sees your code: it does not see the things that arrive only while the program runs, and still less the
result you have in mind. Put the examples of this chapter in order by "at which step the mistake is noticed", and
it becomes clear.

> **💡 Analogy**
> Back to the person who checks the recipe before the stove is lit. The recipe is in front of them from beginning to
> end, so they can find every mistake written in it: step 3 says "two spoons of sugar", and you wrote a phone number
> where the sugar jar should be. But whether the eggs in the fridge are fresh is something they cannot see from where
> they stand; that is known only when the cook opens the fridge — which is why they insist that the recipe says "what
> to do if the eggs have gone off". Nor can they fix your scales: if the scales themselves are only accurate to 0.1
> grams, all their care cannot help with the number they show. As for whether the dish suits the guest's taste, only
> the guest knows after eating it.
>
> In program terms: the recipe is your code; the one who checks it is the compiler; "a phone number where the sugar
> should go" is text put where a number belongs; the eggs in the fridge are data that arrives only while the program
> runs, such as the contents of a file, data sent by a server, what the user types; "what if the eggs have gone
> off" is `Result` and `Option`; the imperfect scales are the float type `f64`; whether it suits the taste is your
> logic.

**Layer 1: the compiler stops it.** Every mistake that can be seen from the code alone is stopped before the program
runs: using text as a number, calling a method that does not exist, sorting a list that is only borrowed for
reading, using a value that has been moved. In the Rust code of this chapter, every comment with a ❌ is about this
layer. The ❌ in the JavaScript code is another matter: those mistakes show up only while the program runs.

**Layer 2: it cannot stop it, but it makes you face it.** Some data arrives only while the program runs: whether
the price written in a file is a number, whether the JSON a server sends has a certain field. The compiler cannot
know in advance, so it takes another way: it writes "may go wrong" into the type. `parse` hands back a `Result`,
and the counterpart of a lookup hands back an `Option`. To take the value out of the box and use it, you first have
to say what happens in the "failed" case and the "nothing" case, or it does not compile; leave a `Result` lying
around unattended, and the compiler warns you. The error can still happen at run time, but it does not slip past
quietly.

**Layer 3: it cannot stop it; the program stops at run time.** Some problems the compiler really cannot see, such
as taking the 6th item of a list that has only two. JavaScript quietly gives you an `undefined` and runs on; a Rust
program stops, and tells you plainly why. This "the program stops on the spot when something happens that should
not" is called a panic (Chapters 5 and 9).

**Layer 4: nobody can stop it.** When your calculation is wrong, the compiler does not know. A common example is
decimals:

```js
// JavaScript — three small donations added up, and the total is not what you get by hand
const sum = 0.1 + 0.2 + 0.3;
console.log(sum);                // 0.6000000000000001
console.log(sum === 0.6);        // false
const cents = 10 + 20 + 30;      // another way: count in cents, with integers
console.log(cents);              // 60
```

Three donations of 0.1, 0.2 and 0.3 add up to 0.6 by hand, but `sum` prints `0.6000000000000001`, so
`sum === 0.6` is `false`. Counted in cents, as the integers 10, 20 and 30, the total is `60`, exactly.

```rust
// Rust — the same decimals, the same flaw: here the compiler cannot help
fn main() {
    let sum = 0.1 + 0.2 + 0.3;
    println!("{sum}");                    // 0.6000000000000001
    println!("{}", sum == 0.6);           // false
    let cents = 10 + 20 + 30;             // another way: count in cents, with integers
    println!("{cents}");                  // 60
}
```

What the Rust code above does: exactly the same as in JavaScript. `sum` prints `0.6000000000000001` again, and
`sum == 0.6` is `false` again. The program breaks no rule, and the compiler lets it through without a single
warning. Counted in cents, as integers, both sides calculate exactly.

Decimals do not add up exactly because the way a computer stores them carries a small error of its own. Rust's
`f64` and JavaScript's `number` use the same method, so they have exactly the same flaw. What the compiler checks is
"did you break a rule", not "is the answer right". Why decimals have errors, and what to do about it, is covered in
detail in Chapter 3.

So Rust's promise is not "the program will have no bugs", but this: a mistake that can be seen in the code is told
to you before the program runs; a mistake that cannot be seen but can be expected is handed to you as a value, so
that you cannot pretend not to see it. The rest, such as wrong logic and inexact decimals, is still up to you.
Knowing what it can and cannot do is what lets you use it in the right place.

***

## Quick Reference: Rust vs JavaScript

| Topic | JavaScript | Rust |
|---|---|---|
| When the code is checked | while it runs | by the compiler, before it runs |
| Memory | garbage collected | freed by the rules of ownership (Chapter 7) |
| Missing value | `null`, `undefined` | `Option<T>`: `Some(value)` or `None` |
| Failure | `throw`, a rejected promise | `Result<T, E>`: `Ok(value)` or `Err(error)` |
| `1 == "1"` | `true` | a compile error |
| Changing an argument | always possible for objects | only through `&mut` |
| Runs in | the browser, Node, Deno | a native executable, or the browser and Node as WebAssembly |

> 📌 **See also**: [Ch. 2 — Getting Started](ch02-getting-started.md) installs Rust and shows the first program;
> [Ch. 15.2 — Incremental Adoption Strategy](ch15-2-incremental-adoption-strategy.md) adds Rust to a running project.

---

## Exercises

The first exercise only needs you to read code and think. The other two have you write programs, and you can do that
right now: you have not installed Rust on your own computer yet, but you can use the
[Rust Playground](https://play.rust-lang.org/). It is a Rust compiler that runs in a web page. Paste the code in and
click the **RUN** button at the top left; what the program prints appears in the output area (when this book was
written, that was below the editor or beside it; the interface may change), and when the code has an error, what
appears there is the compiler's message. The programs you write below use nothing but what comes with Rust. The two
examples in this chapter that use `serde` and `axum` need other crates; run them after Chapter 2 has set up a
project and shown how to add crates to it.

<details>
<summary><strong>🏋️ Exercise: What Does Each Language Do?</strong> (click to expand)</summary>

**Challenge**: For each situation, say what JavaScript does at run time and what Rust does before the program runs.

1. A function reads `.name` of the result of `find()` when no element matched.
2. A function calls `loadUser(2)` without `await` and without `catch`, and the promise rejects.
3. A function whose parameter is `items: &[String]` calls `items.sort()`.

<details>
<summary>🔑 Solution</summary>

1. **JavaScript** throws `TypeError: Cannot read properties of undefined (reading 'name')`. **Rust** refuses to
   compile: the lookup returns an `Option`, and the value inside is only reached by handling the `None` case.
2. **JavaScript** runs on; later Node reports an unhandled rejection and exits, and a browser only logs the error.
   **Rust** has no hidden rejection: the function returns a `Result`, and ignoring it draws a compiler warning.
3. **JavaScript** sorts the caller's array without anybody noticing. **Rust** refuses to compile: `&[String]` is a
   shared reference, it borrows the values for reading only, and sorting needs `&mut`.

**Key takeaway**: JavaScript discovers each of these while the program is running. Rust refuses most of them before
it starts, and hands you the rest as a value (`Option`, `Result`) that you cannot overlook.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Three Lines of JavaScript That Go Wrong</strong> (click to expand)</summary>

**Challenge**: The JavaScript program below records what a class fund collected: the math class paid in 5 dollars,
the art class paid in 3 dollars, but that was written down as the string `"3"`. It has only three lines of
`console.log`, and each of them has a problem. Find them first, then write a Rust program in which the same mistakes
are stopped at compile time.

```js
// JavaScript — three lines of console.log, each with a problem
const fee = { math: 5, art: "3" };
console.log(fee.math + fee.art);
console.log(fee.science * 2);
console.log(fee.teacher.name);
```

The object `fee` has only two entries, `math` and `art`. The three lines are meant to print, in order: the total
collected by the two classes, twice the money of the science class, and the name of the class teacher.

1. Do not run it yet. Say line by line what will happen: which line prints a wrong answer without any error, which
   line gives `NaN`, which line crashes the program. Think it through, then run it and compare. (Only the first two
   lines really print anything.)
2. In the Rust Playground, define a struct `Fee` with three fields: `math: u32`, `art: u32` and
   `teacher: Option<String>`. The name of the class teacher may not be known yet, so `teacher` sits in an `Option`.
3. Make a `fee`: `math` is `5`, `art` is `3`, `teacher` is `None`. Print `fee.math + fee.art`; it should be `8`.
4. Deliberately get it wrong twice, and see how the compiler stops you: first make a `Fee` whose `art` is `"3"`
   (write `Fee { math: 5, art: "3", teacher: None }`); then try to print `fee.science` (`Fee` has no such field at
   all). Each time, read the first line of the error and the place the arrow points at, and then comment those lines
   out.
5. Use `match` to deal with both cases of `teacher`: with a name, print `teacher: name`; without one, print
   `no teacher`. Then change `teacher` to `Some(String::from("Linus"))`, run it once and see which branch the
   program takes; then change it back to `None`.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — the fields and their types are fixed in the struct: a wrong place does not get past the compiler
struct Fee {
    math: u32,
    art: u32,
    teacher: Option<String>,
}

fn main() {
    // let wrong = Fee { math: 5, art: "3", teacher: None };
    // ❌ error[E0308]: mismatched types (art needs a u32; you gave a piece of text)
    let fee = Fee {
        math: 5,
        art: 3,
        teacher: None,
    };
    // println!("{}", fee.science * 2);
    // ❌ error[E0609]: no field `science` on type `Fee` (Fee has no field called science)
    println!("{}", fee.math + fee.art);   // 8 — both fields are numbers, so the plus sign really adds
    match fee.teacher {
        Some(name) => println!("teacher: {name}"),
        None => println!("no teacher"),   // teacher is None, so the program takes this line
    }
}
```

What the Rust code above does: put the two commented-out places back, and each of them stops the program from
compiling. `art: "3"` puts text where a `u32` is needed, and reports `E0308`; `fee.science` reads a field that `Fee`
does not have, and reports `E0609`. The three fields of `fee` are written correctly, so `fee.math + fee.art` is a
real addition and prints `8`. `teacher` is `None`, so the program takes the `None` branch of the `match` and prints
`no teacher`; with `Some(…)` it takes the other branch and prints `teacher: Linus`.

None of the three JavaScript problems can do any harm here: the first two are stopped by the compiler, so the
program does not even start; the third one, "there may be no class teacher", has become an `Option`, and the `match`
makes you write down what to do when there is none.

**Key takeaway**: a struct fixes the name and the type of every field: a wrong type, or reading a field the struct
does not have, does not get past the compiler. Something that "may be missing" is an `Option`, and the compiler makes
you deal with both cases.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: An Account of Their Own</strong> (click to expand)</summary>

**Challenge**: A web site keeps a "template" for new accounts. In JavaScript, the two accounts made from the template
are in fact the same object. Write a Rust program in which `ada` and `grace` each have an account of their own.

```js
// JavaScript — two new accounts, both made from the same "template" object
const template = { nick: "guest", level: 1 };
const ada = template;
const grace = template;
ada.level = 99;
console.log(ada.level, grace.level, template.level);   // 99 99 99 — only ada was changed, and all three changed
```

`template` is an object with two entries: the nick `"guest"` and the level `1`. `ada` and `grace` were both "made
from the template", but in fact they are only two more names for the same object. After `ada.level` is changed to
`99`, all three names see the level `99`.

1. Define a struct `Account` with two fields: `nick: String` and `level: u32`. Add `#[derive(Clone)]` on the line
   above `struct Account`, so that it can be copied.
2. Make a `template`: `nick` is `"guest"`, `level` is `1`.
3. Use `.clone()` to give `ada` and `grace` a copy each. Think: `ada` is about to be changed, so what one extra
   word does its declaration need?
4. Change `ada.level` to `99`. Print the `level` of all three accounts, separated by spaces; it should be `1 99 1`.
   Then print the three `nick`s the same way; it should be `guest guest guest`.
5. Finally try a plain assignment: add `let taken = template;` at the end of the program and print `template.level`.
   Read the first line of the error and the place the arrow points at, and work out who handed the value to whom;
   when you understand it, comment these two lines out.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — one copy per person: change your own copy, and nobody else is affected
#[derive(Clone)]
struct Account {
    nick: String,
    level: u32,
}

fn main() {
    let template = Account {
        nick: String::from("guest"),
        level: 1,
    };
    let mut ada = template.clone();   // ada's copy
    let grace = template.clone();     // grace's copy
    ada.level = 99;
    println!("{} {} {}", template.level, ada.level, grace.level);   // 1 99 1
    println!("{} {} {}", template.nick, ada.nick, grace.nick);      // guest guest guest

    // let taken = template;
    // println!("{}", template.level);
    // ❌ error[E0382]: borrow of moved value: `template` (template has been handed to taken)
}
```

What the Rust code above does: `template.clone()` makes two copies of the account, so after `ada` changes her own
level to `99`, the levels of `template` and `grace` are still `1`; the three `nick`s are all still `"guest"` as
well. The answer to step 3 is `mut`: `ada` is going to be changed, so it is declared as `let mut ada`. The two
commented-out lines at the end show what a plain assignment without a copy looks like: `template` hands the value to
`taken`, and printing `template.level` after that reports `E0382`. In its `help`, the compiler reminds you: when you
want two copies, write `template.clone()`.

**Key takeaway**: in Rust, `let b = a` is not one more name for the same value; it hands the value over. When you
want several variables to have a copy each, you have to copy with `.clone()`, in plain sight. How many copies were
made, and who changes which one, can all be read from the code.

</details>
</details>

***
