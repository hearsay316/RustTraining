## Closures and Iterators

> **What you'll learn:** how to write a Rust closure (`|x| x * 2`) where you would write an arrow
> function, how it captures the variables around it and what `move` changes, how to accept and return
> closures with `impl Fn(i32) -> i32` and `Box<dyn Fn(i32) -> i32>`, and how to replace the array
> methods with lazy iterator chains that end in `collect`.
>
> **Difficulty:** 🟡 Intermediate

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **JavaScript**: another programming language. This book shows its way of writing things first, and then Rust's way next to it.
> - **Function and variable**: a function is a piece of code that is written once and can be called whenever you like; to call it is to run it. A variable is a named place that holds a value.
> - **Array**: a row of values in order, for example `[1, 2, 3]`.
> - **Compiler**: the program that translates your code into instructions a computer can run. The Rust compiler is strict: before translating, it checks that the code breaks none of the rules.
> - **Arrow function**: a short way of writing a function in JavaScript, `(x) => x * 2`: the parameters are on the left of the arrow, the computed result on the right.
> - **Closure**: a small function you can store and call later, which also remembers the variables around it that it uses. In Rust it is written `|x| x * 2`, with the parameters between two vertical bars.
> - **Capture**: a closure "takes note of" the variables around it that it uses, and keeps them for its own use. That is called capturing.
> - **Borrow and move**: to borrow is to use a value without taking ownership, only borrowing it from its owner for a while; to move is to make somebody else the owner of a value, after which the old owner can no longer use it. Chapter 7 covered this.
> - **`move` closure**: a closure with `move` in front of it. It hands the variables it uses over properly, so that the closure owns them itself.
> - **Trait**: a list of abilities that says "which things it can do". `Fn`, `FnMut` and `FnOnce` are three such lists; they say how many times this closure can be called, and whether calling it changes anything. Chapter 10 covered traits.
> - **`impl Trait` and `Box<dyn Trait>`**: two ways of writing "a type that can do a certain thing". `impl Trait` in parameter position means "any type that can do it is accepted"; in return position it can only stand for one concrete type. `Box<dyn Trait>` is an envelope (a `Box`) holding "some value that can do the things on the list", and several different types fit in it. Chapter 10 covered this.
> - **Iterator**: a conveyor belt that hands out one element at a time until there are none left.
> - **Iterator chain**: a row of methods such as `map` and `filter`, joined with dots.
> - **Array methods**: methods in JavaScript such as `map`, `filter` and `reduce`, written after an array. Each one runs the moment you call it and returns its result at once; nothing is put off.
> - **Lazy**: it only notes what should be done, and acts only when the result is really needed.
> - **Consuming method**: a method that stands at the end of the belt and takes the elements away, such as `collect` or `sum`. Only when it steps in does the whole belt really start moving.
> - **`collect`**: gathers the elements on the belt into a container, for example a `Vec`.

If you have written `users.filter((u) => u.active).map((u) => u.name)`, you already know most of what this
chapter is about: that expression keeps the active users and then takes their names. Rust has **closures** —
functions written in place, parameters between two `|` — and **iterators**, which do the work of the array
methods.

First, an analogy.

> **💡 Analogy**
> A closure is a small function you can store and call later, which also remembers the variables around it
> that it uses. Think of it as a note that says "what to do": besides the steps, it also jots down a few
> phone numbers that are often needed. Later on, whoever holds the note can dial those numbers.
>
> An iterator is a conveyor belt that hands out one element at a time until there are none left. The
> array methods of JavaScript are like emptying a whole crate of parts, finishing one step on all of them,
> packing them into a new crate and handing the whole crate to the next step; a Rust iterator only sets
> up one station after another along the belt, and the parts pass through one at a time, with no crate
> in between.
>
> In program terms: the "steps to do" on the note are the closure's code, and the "phone numbers jotted
> down" are the variables it captured; the belt is the iterator, and the stations are methods such as
> `map` and `filter`.

Two habits take longer. First, a Rust closure either borrows the variables it uses or owns them (the
ownership rules of Chapter 7 apply here too). Second, the iterator methods are **lazy**: a chain does
nothing until something consumes it.

### From Arrow Functions to Closures

In JavaScript a function is a value you write where you need it. The Rust value for that job is a
closure: the parameters go between `|…|`, the body follows, and the types are usually left out.

```js
// JavaScript — arrow functions: one expression, two parameters, a block with `return`
const double = (x) => x * 2;
const add = (a, b) => a + b;
const formatPrice = (cents) => {
  return `€${(cents / 100).toFixed(2)}`;   // a block body needs `return`
};
console.log(double(21), add(1, 2), formatPrice(4200));   // 42 3 €42.00
```

```rust
// Rust — closures: the parameters go between |…| and the body follows
fn main() {
    let double = |x| x * 2;                       // one parameter: no parentheses, no type
    let add = |a, b| a + b;
    let format_price = |cents: i32| -> String {   // a block body; the last expression is the value
        let euros = cents as f64 / 100.0;
        format!("€{:.2}", euros)
    };
    println!("{} {} {}", double(21), add(1, 2), format_price(4200));   // 42 3 €42.00
    // let identity = |x| x;                     // ❌ error[E0282]: type annotations needed — nothing says what `x` is
}
```

What the Rust code above does: the same as the JavaScript, and it prints `42 3 €42.00` too. Two things
differ:

- `|x| x * 2` and `|a, b| a + b` are `x => x * 2` and `(a, b) => a + b`; with every type written
  out: `|x: i32| -> i32 { x * 2 }`. A closure with several statements has braces, and its last
  expression is its value — `return` only leaves early, as with `fn` (Chapter 4).
- The parameter types are inferred from the first call and are fixed from then on (a second call
  with another type is an error); when nothing reveals the type, write it yourself: `|x: i32| x`.
  The commented-out line is such a case: `|x| x` hands `x` back as it is, but nothing says what type
  `x` is, so the compiler has no choice but to report an error.

### Capturing Variables: Borrow or Move

> **📖 Glossary** (terms of this section)
> - **Mutable reference**: a borrow that says "I want to change it". Only one borrower can have it at a time. Chapter 7 covered this.
> - **`mut`**: written in front of a variable, it means "the value of this variable may change". Calling a closure that changes something counts as changing the variable too, so the variable that holds the closure has to be `mut`.
> - **`Copy`**: the small things in Rust that can simply be photocopied, such as numbers and booleans. Chapter 7 covered this.
> - **Thread**: one independent line of work inside a program; think of it as one worker. Chapter 13 covers it.

A JavaScript closure reads and changes the variables around it, and they stay shared with the code outside.
A Rust closure does the same under the ownership rules of Chapter 7: it **borrows** what it only reads,
borrows mutably what it changes, and must **own** what it moves out — and `move` tells it to own everything it uses.

> **💡 Analogy**
> The JavaScript way is like everybody sharing one drawer: whoever needs something reaches in, takes it,
> puts it back, and nobody asks whose it is. The Rust way is a tool sign-out sheet: when a closure needs
> something from outside, it either borrows it from the owner — just looking is a borrow, writing on it
> is a mutable reference — or it takes the thing over as its own property, and that is `move`.
>
> In program terms: the things shared in the drawer are the variables outside the closure; borrowing to
> use is a borrow, borrowing to change is a mutable reference, and "taking it over" is a `move` closure.

```js
// JavaScript — a closure reads and changes the variables around it; nothing is copied
let count = 0;
const increment = () => { count += 1; };
increment();
increment();
console.log(count);                      // 2 — the closure changed the outer variable
```

```rust
// Rust — a closure borrows what it uses, or owns it with `move`
fn main() {
    let mut count = 0;
    let mut increment = || count += 1;          // changes `count`: borrows it mutably, so `increment` is `mut`
    increment();
    // println!("{count}");                     // ❌ error[E0502]: cannot borrow `count` as immutable because it is also borrowed as mutable
    increment();
    println!("{count}");                        // 2 — fine: `increment` is never used again
    let name = String::from("Ada");
    let greet = move || println!("hi {name}");  // move: the closure owns `name`
    // println!("{name}");                      // ❌ error[E0382]: borrow of moved value: `name`
    greet();                                    // hi Ada
}
```

What the Rust code above does: the closure `increment` adds 1 to `count`, so it borrows `count`
mutably. The mutable reference lasts as long as `increment` can still be called, hence the refused
`println!` between the calls: at any one moment, somebody cannot borrow `count` to change it while
somebody else borrows it to read. Once `increment` is never used again, `count` is free, and the
`println!` after the second call prints 2. Next, `greet` is a `move` closure: it takes `name` over as
its own, so the outer code can no longer print `name`, while calling `greet()` still prints `hi Ada`.

`move` matters for values that are not `Copy`, such as a `String`: the closure owns
the value and the outer variable can no longer use it; with a `Copy` type such as `i32`, `move` copies
the value: the closure remembers the copy as it was when the closure was written, and the outer variable
goes on working. You need `move` whenever the closure must outlive the place it was written in: when it is
returned from a function (`make_adder` below) or handed to a thread ([Ch. 13 — Concurrency](ch13-concurrency.md)).

### `Fn`, `FnMut` and `FnOnce`

What a closure does with the values it captures decides which of three traits it implements.

> **📖 Glossary** (terms of this section)
> - **`Fn`**: one list of abilities. It means "this closure only reads what it captured, and it can be called as many times as you like".
> - **`FnMut`**: another list. It means "this closure changes what it captured; it can be called many times, but each call may change the captured values".
> - **`FnOnce`**: the third list. It means "this closure hands what it captured over to somebody else, so it can be called only once".
> - **Implement** (`impl` for short): to actually do, for a type, the things on the list. Chapter 10 covered this.

> **💡 Analogy**
> An `Fn` closure is like borrowing a book to read: the book is as it was when you are done, and you may
> read it as often as you like. An `FnMut` closure is like borrowing a notebook you are allowed to write
> in: every time you write, the notebook has changed; you may write as often as you like, but whoever
> holds it has to announce first "the one in my hands is for writing in". An `FnOnce` closure is like
> giving something away: once it is given away, your hands are empty.
>
> In program terms: the book, the notebook and the thing given away are the variables the closure
> captured; reading, writing and giving away are what the closure does with them. "Announcing that the
> one in my hands is for writing in" is writing `mut` on the variable that holds the closure.

```rust
// Rust — read, change, give away: three closures with three different traits
fn call_twice(f: impl Fn()) { f(); f(); }

fn main() {
    let name = String::from("Ada");
    let greet = || println!("hi {name}");       // Fn — it only reads `name`, which stays ours
    call_twice(greet);                          // hi Ada, twice
    let mut count = 0;
    let mut tick = || count += 1;               // FnMut — it changes `count`
    tick();
    tick();
    // call_twice(tick);                        // ❌ error[E0525]: expected a closure that implements the `Fn` trait, but this closure only implements `FnMut`
    println!("{count}");                        // 2
    let give_away = || name;                    // FnOnce — it hands `name` over, so it has to own it
    println!("{}", give_away());                // Ada
    // give_away();                             // ❌ error[E0382]: use of moved value: `give_away`
}
```

What the Rust code above does: `call_twice` is an ordinary function that takes a closure and calls it
twice. `greet` only reads `name`, so it is an `Fn` closure; it can go into `call_twice` and prints
`hi Ada` twice. `tick` adds 1 to `count` on every call, so it is an `FnMut` closure; `call_twice` asks
for `Fn`, so that line has to stay commented out. `give_away` hands over `name` itself — the moment it
is called, `name` is given away — so it is an `FnOnce` closure, and a second call does not work.

An `Fn` closure can be called any number of times; an `FnMut` closure too, but the variable that holds
it must be `mut`, because every call may change what it captured. An `FnOnce` closure can be called
exactly once: the call uses it up. The traits build on each other — every `Fn` closure is also `FnMut`
and `FnOnce`, and every `FnMut` closure is also `FnOnce` — so a parameter that asks for `FnOnce`
accepts any closure, and one that asks for `Fn` only closures that merely read. A plain `fn` implements
all three. A parameter can also ask for `impl FnMut(i32) -> i32` or `impl FnOnce(i32) -> i32`.

### Closures as Parameters and Return Values

```js
// JavaScript — a function is a value: pass it in, return it
function apply(f, x) {              // TypeScript: function apply(f: (x: number) => number, x: number)
  return f(x);
}
console.log(apply((x) => x * 2, 21));     // 42
function makeAdder(n) {             // every call returns a new function that remembers `n`
  return (x) => x + n;
}
console.log(makeAdder(5)(1), makeAdder(10)(1));     // 6 11
```

```rust
// Rust — "any function from i32 to i32" is written impl Fn(i32) -> i32
fn apply(f: impl Fn(i32) -> i32, x: i32) -> i32 { f(x) }

fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    // |x| x + n                    // ❌ error[E0373]: closure may outlive the current function, but it borrows `n`
    move |x| x + n                  // ✅ move: the closure owns its own copy of `n`
}

fn make_operation(kind: &str) -> Box<dyn Fn(i32) -> i32> {
    // the two closures have different types; `impl Fn` allows one type, `Box<dyn Fn>` allows both
    if kind == "double" { Box::new(|x| x * 2) } else { Box::new(|x| x + 2) }
}

fn main() {
    println!("{} {}", apply(|x| x * 2, 21), make_adder(5)(1));         // 42 6
    println!("{}", make_operation("double")(21));                       // 42
}
```

What the Rust code above does: the first parameter of `apply` is written `impl Fn(i32) -> i32`, read as
"any closure that takes an `i32` and returns an `i32`". `make_adder` returns a closure of that kind too.
The commented-out line has no `move`: the closure only borrows `n`, but `n` is gone when the function
ends while the closure lives on, and the compiler does not allow that — `E0373`. With `move`, the closure
has an `n` of its own and the problem is gone. `make_operation` returns one of two closures, depending on
`kind`: the two have different types, and `impl Fn` can only stand for one, so the return type has to be
`Box<dyn Fn(i32) -> i32>` — put the closure in an envelope, and both kinds fit.

- `impl Fn(i32) -> i32` is the `impl Trait` of Chapter 10, the counterpart of TypeScript's
  `(x: number) => number`; the long form is `fn apply<F: Fn(i32) -> i32>(f: F, x: i32)`.
- A returned closure must not borrow anything that dies with the function, hence `move`. With
  `-> impl Fn(i32) -> i32` the function returns one concrete kind of closure; for several kinds, a
  list (`Vec<Box<dyn Fn(i32) -> i32>>`) or a struct field, the type is `Box<dyn Fn(i32) -> i32>`, as
  in Chapter 10.

### Example: Each Counter Remembers Its Own Number

The closure returned by `make_adder` only reads the `n` it remembered. Another common use is a returned
closure that has to **change** what it remembered. A classic JavaScript example is the counter: a
function whose job is to "make functions", and the function it makes returns a number one higher than
the time before on every call.

```js
// JavaScript — every call to makeCounter makes a new counter, independent of the others
function makeCounter() {
  let count = 0;                     // every call to makeCounter makes a new count, starting from 0
  return () => { count += 1; return count; };
}
const a = makeCounter();
const b = makeCounter();
console.log(a(), a(), b());          // 1 2 1
console.log(a(), b());               // 3 2 — a and b each count on their own
```

`a` and `b` come from two separate calls, so each has a `count` of its own: `a` has been called three
times and gives 1, 2, 3; `b` has been called twice and gives 1, 2. They do not get in each other's way.

```rust
// Rust — the returned closure changes the count it remembers: it is FnMut, so whoever holds it writes mut
fn make_counter() -> impl FnMut() -> i32 {
    let mut count = 0;             // the closure changes this copy, so it has to be `mut`
    move || {                      // move: count now belongs to the closure
        count += 1;                // what changes is the closure's own copy
        count
    }
}

fn main() {
    let mut a = make_counter();    // a changes each time it is called, so a has to be `mut` too
    let mut b = make_counter();
    println!("{} {} {}", a(), a(), b());   // 1 2 1
    println!("{} {}", a(), b());           // 3 2
}
```

What the Rust code above does: the same as the JavaScript, and it prints `1 2 1` and `3 2` too. Compared
with `make_adder` above, four things are different, all because "the closure has to change something":

- The return type is `impl FnMut() -> i32`, not `impl Fn() -> i32`: the closure changes `count`, so the
  list it implements is `FnMut`.
- `count` has to be declared `let mut count`: the closure may only change the copy it takes over if the
  original variable could be changed.
- `a` and `b` have to be `let mut` as well: calling an `FnMut` closure is changing it.
- `move` is still needed. `count` is an `i32`, a `Copy` type, so on every call to `make_counter()` `move`
  copies the 0 and hands the copy to the newly made closure. Each counter has its own copy, so each counts
  on its own.

Leave out any one of the three `mut`s and the compiler reports an error, with a hint that tells you which
line to add the `mut` back to.

***

## Iterators vs Array Methods

> **📖 Glossary** (terms of this section)
> - **Adapter**: a method such as `map` or `filter` that sits on the belt of an iterator to work on the elements. It only notes "what should be done" and does nothing itself.
> - **Callback**: a function handed to a method for that method to call, such as `(x) => x * 2` handed to `map`.
> - **Generator**: a special kind of function in JavaScript, written `function*`. Calling it does not run the code inside at once; it returns an object that you can ask for "the next one", one at a time.

In JavaScript, `map`, `filter` and the rest run the moment you call them: `map` walks the array and
returns a new one, and the next method walks that one. In Rust the same names are **adapters**: `map`
and `filter` only record what should happen, and nothing runs until a **consuming method** such as
`collect`, `sum` or `count` — or a `for` loop — asks for the elements. Then the whole chain runs once,
element by element, without building a list on the way. (Generators are lazy too, but the array methods are not.)

> **💡 Analogy**
> The array methods of JavaScript are like machines on a line that each work on "a whole crate at a time":
> `map` empties a whole crate of parts, works on every one, and packs them into a new crate; `filter`
> empties that crate, goes through it, and packs yet another. A Rust iterator is like a real conveyor
> belt: `map` and `filter` are the stations beside it, and the parts pass through one at a time. The key
> point: with nobody standing at the end of the belt to take things, the belt does not move.
>
> In program terms: the crates are arrays, the stations are adapters, and the one standing at the end
> taking things is the consuming method (such as `collect`).

```js
// JavaScript — each array method runs at once and hands the next one a new array
const nums = [1, 2, 3, 4, 5, 6];
const doubled = nums.map((x) => x * 2);              // a second array exists from here on
const big = doubled.filter((x) => x > 5);            // and a third
const total = big.reduce((sum, x) => sum + x, 0);    // callback first, start value second
console.log(doubled, big, total);                    // [ 2, 4, 6, 8, 10, 12 ] [ 6, 8, 10, 12 ] 36
```

```rust
// Rust — map and filter only describe the steps; collect and fold run them
fn main() {
    let nums = vec![1, 2, 3, 4, 5, 6];
    let doubled: Vec<i32> = nums.iter().map(|x| x * 2).collect();          // collect: run the chain, build a Vec
    let big: Vec<i32> = doubled.iter().copied().filter(|x| *x > 5).collect();   // copied: the numbers themselves
    let total = big.iter().copied().fold(0, |sum, x| sum + x);             // fold: start value first, closure second
    println!("{doubled:?} {big:?} {total}");                               // [2, 4, 6, 8, 10, 12] [6, 8, 10, 12] 36
    let loud = nums.iter().map(|x| { println!("mapping {x}"); x * 2 });    // a lazy plan: prints nothing yet
    println!("nothing has run yet");                                       // this line comes first
    let again: Vec<i32> = loud.collect();                                  // only now: "mapping 1" … "mapping 6"
    println!("{again:?}");                                                 // [2, 4, 6, 8, 10, 12]
}
```

What the Rust code above does: the first half is the JavaScript block over again — `map`, `filter` and
`collect` build `doubled` and `big`, `fold` works out 36, and the printed result is the same to the last
digit. The second half is there to show "lazy": `loud` is an iterator chain that is only a plan so far,
one that prints `mapping …` for every element it maps; yet once it is built it prints nothing, and the
`nothing has run yet` that comes after it appears first. Only when `loud.collect()` really asks for the
elements do the six `mapping` lines come out in one go.

`reduce` and `fold` do the same job — a function with two parameters, the accumulator first — but
the arguments come in the opposite order: `reduce(callback, start)` and `fold(start, closure)`.
`fold` always needs the start value; `reduce` falls back to the first element and throws on an
empty array. Leave out the `collect` and nothing runs: the compiler notices that the iterator is never
used, and reports an error or a warning (see Common Mistakes below).

### `iter()`, `into_iter()` and `iter_mut()`

> **📖 Glossary** (terms of this section)
> - **`Vec`**: a list that can grow and shrink. Chapter 5 covered it.
> - **`&i32` and `&mut i32`**: references to a number — signposts. `&i32` only reads, `&mut i32` can be borrowed to make changes. Chapter 7 covered these.
> - **`Iterator` trait**: the list of abilities that says "how to be an iterator". Chapter 10.1 covered it.
> - **`Option<T>`**: a box that may hold a `T` or nothing at all (`Some` / `None`). Chapter 6 covered it.

```rust
// Rust — three ways to get an iterator over a Vec; they differ in what the elements are
fn main() {
    let mut nums = vec![1, 2, 3];
    let sum: i32 = nums.iter().sum();                  // iter(): elements are &i32 — the Vec is only borrowed
    for n in nums.iter_mut() {                  // iter_mut(): elements are &mut i32 — same as `for n in &mut nums`
        *n *= 10;
    }
    println!("{sum} {nums:?}");                        // 6 [10, 20, 30]
    println!("{}", nums.into_iter().sum::<i32>());     // 60 — into_iter(): elements are i32; the Vec is used up
    // println!("{nums:?}");                           // ❌ error[E0382]: borrow of moved value: `nums`
}
```

What the Rust code above does: there are three ways to turn the same `Vec` into an iterator, and they
differ in what comes down the belt. `iter()` hands out a reference to each number, `&i32`: the `Vec` is
only borrowed and stays in your hands, so it can be used afterwards. `iter_mut()` hands out a reference
that can be borrowed to make changes, `&mut i32`; the `*n *= 10` in the loop multiplies every element by
10, and `nums` becomes `[10, 20, 30]`; this works exactly like `for n in &mut nums`. `into_iter()` hands
out the numbers themselves, `i32`: they are carried out of the `Vec` one by one, the `Vec` is used up,
and when the code tries to print `nums` afterwards, the compiler reports `E0382`. The sum of the three
numbers is 6 at first, and 60 after they are multiplied by 10.

All of them return an **iterator**: a value implementing the `Iterator` trait, whose core is one
method, `fn next(&mut self) -> Option<Self::Item>` — the next element, or `None` at the end
(`Self::Item` means "the type of the elements this iterator hands out"). A `for` loop and every method
below pull their elements from `next`.

Three rules hold throughout the chapter:

1. `map`, `position`, `any` and `all` pass the element to their closure, while `filter` and `find` pass a
   *reference* to it (that is the `*x`).
2. `.iter().copied()` turns each `&T` into a copy of the `T` itself (`Copy` types only). Without it
   `filter` hands the closure a `&&i32`: `*x > 5` compares a `&i32` with a number and does not compile
   (`**x > 5` would), and `collect` builds a `Vec<&i32>`.
3. `collect` and `sum` need to know the type they produce: write it on the `let`, as in
   `let doubled: Vec<i32>`, or on the method, as in `.collect::<Vec<_>>()` (`::<type>` after the method
   name says "produce this type", and `_` means "infer the type for this spot yourself").

Also, `for n in &nums` is `iter()`; `for n in nums` is `into_iter()`.

> **💡 Analogy**
> `iter()` hands out signposts that say "the number is over there". `.copied()` follows each signpost,
> photocopies the number, and hands you the photocopy itself — the photocopy is yours, so you can do any
> calculation you like with it.
>
> In program terms: the signposts are `&i32`, the photocopies are `i32`. Numbers and other `Copy` types
> photocopy for next to nothing, so this can be done; a big thing such as a `String` cannot.

### Searching, Testing and Folding

```rust
// Rust — each consuming method pulls the elements through the iterator and returns one value
fn main() {
    let nums = vec![4, 8, 15, 16, 23, 42];
    let found = nums.iter().copied().find(|x| *x > 20);          // find: nums.find(x => x > 20)
    println!("{found:?}");                                       // Some(23) — or None, where find gives undefined
    println!("{:?}", nums.iter().copied().position(|x| x > 20)); // Some(4) — or None; findIndex and indexOf give -1
    println!("{} {}", nums.iter().copied().any(|x| x % 2 == 1), nums.iter().copied().all(|x| x > 0)); // true true
    println!("{}", nums.iter().copied().filter(|x| *x > 15).count());   // 3 — filter(...).length
    println!("{}", nums.iter().copied().sum::<i32>());           // 108 — the type goes in the turbofish here
    let product = nums.iter().copied().fold(1, |acc, x| acc * x);   // any start value, any step
    println!("{product}");                                       // 7418880
}
```

What the Rust code above does: the methods are looked at next to the JavaScript array methods, one by
one.

- `find` is JavaScript's `arr.find(f)`: it searches from the start and returns the first element for which
  the callback gives `true`, or `undefined` when there is none. Rust's `find` returns an `Option`:
  `Some(23)` when something is found, `None` when nothing is.
- `position` is `findIndex`: it returns the index of the first element that matches, here 4. When nothing
  matches, `findIndex` and `indexOf` give `-1`, and Rust gives `None`. (`indexOf` looks the index up by
  value; `findIndex` looks it up by a condition.)
- `any` is `some` ("does at least one match?"), and `all` is `every` ("does every one match?"). The list
  has an odd number, so `any` is `true`; all of them are positive, so `all` is `true` too.
- `filter(…).count()` is `arr.filter(f).length`: keep the elements above 15, then count them — 3.
- `sum` adds all the elements: 108. Like `collect`, it has to know what type to produce, and this time the
  type is written in `::<i32>`; the `::<type>` written after a method name has a name of its own, the
  turbofish.
- `fold(1, |acc, x| acc * x)` starts from 1 and multiplies all the elements together, which gives 7418880.

`any` and `all` are `some` and `every`; like them, they stop at the first element that decides the
answer. `sum` adds; `fold` is the most general of them: `sum` and `count` are special cases of it.

### Example: When to Stop, and What Not Found Looks Like

The code in the previous section only printed the answers. This section adds a print inside each
callback, so that you can see for yourself when the array methods on one side and the iterators on the
other stop.

```js
// JavaScript — some and every stop at the element that settles the answer; not found gives undefined and -1
const nums = [1, 3, 5, 8, 10];
const hasEven = nums.some((x) => { console.log(`checking ${x}`); return x % 2 === 0; });
console.log(hasEven);                            // true — it stopped at 8; 10 was never checked
const allOdd = nums.every((x) => { console.log(`checking ${x}`); return x % 2 === 1; });
console.log(allOdd);                             // false — it stopped at 8; 10 was not checked either
console.log(nums.find((x) => x > 100));          // undefined — there is no such number
console.log(nums.findIndex((x) => x > 100));     // -1 — there is no such number
try {
  [].reduce((sum, x) => sum + x);                // an empty array, and no start value: throws
} catch (e) {
  console.log(e instanceof TypeError, e.message);   // true Reduce of empty array with no initial value
}
```

`some` and `every` stop as soon as the answer is settled — here at 8 — and a `reduce` without a start
value throws on an empty array. The Rust block below prints the same `checking` lines, the same `true`
and the same `false`, and only differs in what comes after.

```rust
// Rust — any and all also stop early; not found and an empty list are answered by Option and the start value
fn main() {
    let nums = vec![1, 3, 5, 8, 10];
    let has_even = nums.iter().any(|x| { println!("checking {x}"); x % 2 == 0 });
    println!("{has_even}");                           // true — it stopped at 8; 10 was never checked
    let all_odd = nums.iter().all(|x| { println!("checking {x}"); x % 2 == 1 });
    println!("{all_odd}");                            // false — it stopped at 8
    println!("{:?}", nums.iter().copied().find(|x| *x > 100));   // None — there is no such number
    println!("{:?}", nums.iter().position(|x| *x > 100));        // None — no -1 here either
    let empty: Vec<i32> = Vec::new();
    println!("{} {}", empty.iter().sum::<i32>(), empty.iter().fold(0, |sum, x| sum + x));   // 0 0
}
```

What the Rust code above does: `any` and `all` behave exactly like `some` and `every` — both sides print
the same `checking` lines, the same `true` and the same `false`, and they stop at 8 too. The difference
comes later. When nothing is found, `find` and `position` return neither `undefined` nor `-1` but an
`Option`: `Some(…)` when something is found, `None` when nothing is. An empty list does not go wrong
either: `sum` gives 0 and `fold` gives the start value you wrote, because there is always a starting point.

The difference between these two kinds of "nothing" is worth remembering. In JavaScript, the `undefined`
that `find` returns when it finds nothing does not look like a normal answer, but the program does not
remind you to check for it first; the `-1` that `findIndex` returns is an ordinary integer, and if you
forget to check it and use it as an index straight away, you get `undefined` — again without any warning.
In Rust, `None` sits inside the `Option` box, and no number comes out until the box is opened, so the
compiler makes you answer "what if it is not found?" first. The tools are the ones from Chapter 6:
`match`, `if let`, or `unwrap_or(fallback value)`.

### Shaping the Sequence

```rust
// Rust — the adapters that reshape a sequence: all lazy, and none changes `nums` or `names`
fn main() {
    let nums = vec![1, 2, 3, 4, 5];
    let names = ["Ada", "Grace", "Linus"];
    let first: Vec<i32> = nums.iter().copied().take(3).collect();          // take(3): nums.slice(0, 3)
    let rest: Vec<i32> = nums.iter().copied().skip(2).collect();           // skip(2): nums.slice(2)
    let joined: Vec<i32> = nums.iter().copied().chain([6, 7]).collect();   // chain: [1, 2].concat([3, 4])
    let backwards: Vec<i32> = nums.iter().copied().rev().collect();        // rev: [...nums].reverse()
    let numbered: Vec<(usize, &i32)> = nums.iter().enumerate().collect(); // enumerate: (index, element), as entries()
    let pairs: Vec<(i32, &str)> = nums.iter().copied().zip(names).collect();   // zip: pairs — arrays have no zip
    println!("{first:?} {rest:?} {joined:?} {backwards:?}"); // [1, 2, 3] [3, 4, 5] [1, 2, 3, 4, 5, 6, 7] [5, 4, 3, 2, 1]
    println!("{numbered:?}");                                 // [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5)]
    println!("{pairs:?}");                                    // [(1, "Ada"), (2, "Grace"), (3, "Linus")]
}
```

What the Rust code above does: this group of adapters leaves each element itself alone and changes the
shape of the sequence instead. Next to the JavaScript ways of writing it:

- `take(3)` takes only the first 3, like `arr.slice(0, 3)`; `skip(2)` skips the first 2, like
  `arr.slice(2)`.
- `chain([6, 7])` attaches another sequence at the end, like `[1, 2].concat([3, 4])`.
- `rev()` makes the belt run backwards, so the elements come out in reverse order, like
  `[...nums].reverse()` (the spread operator copies the array first, and `reverse` then flips that
  copy). Because it only walks backwards, `collect` builds a new list, and the original `Vec` stays as it
  was.
- `enumerate()` gives each element its index and hands out `(index, element)` pairs, like
  `arr.entries()`. The `usize` in the type is the kind of integer used for counting and for indexes.
- `zip(names)` walks two belts side by side and takes one element from each to make a pair: the first
  number with the first name, the second with the second. Arrays in JavaScript have no `zip` method, so
  you usually have to write your own.

`zip` stops at the end of the shorter sequence: `names` has only three, so only three pairs come out.

### Filtering Out Failed Results: `filter_map`

The chains so far all work on the elements that are already there. A very common step in real projects is
"conversion": reading a piece of text as a number, which works for some items and fails for others. Two
things have to happen together: keep the ones that convert, drop the ones that do not.

```js
// JavaScript — map, then filter: drop the items that do not parse (NaN)
const inputs = ["12", "7", "oops", "40"];
const numbers = inputs.map((s) => Number.parseInt(s, 10)).filter((n) => !Number.isNaN(n));
console.log(numbers);                            // [ 12, 7, 40 ]
```

`parseInt` gives `NaN` for `"oops"`, and the `filter` after the `map` drops it.

```rust
// Rust — filter_map: "convert, and drop the ones that fail" in one step
fn main() {
    let inputs = ["12", "7", "oops", "40"];
    let numbers: Vec<i32> = inputs.iter()
        .filter_map(|s| s.parse::<i32>().ok())   // parse gives a Result; ok() turns it into an Option
        .collect();
    println!("{numbers:?}");                      // [12, 7, 40]
}
```

What the Rust code above does: the same as the JavaScript, and the result is `[12, 7, 40]` too, but the
chain uses only one step, `filter_map`. `filter_map` hands every element to the closure and wants an
`Option` back: `Some(value)` means "keep this value", `None` means "drop it". `s.parse::<i32>()`
(Chapter 11) returns a `Result`: `Ok(number)` when the text reads as a number, `Err(error)` when it does
not. With `.ok()` added (Chapter 9), it becomes an `Option`: `Ok(number)` turns into `Some(number)`, and
`Err` turns into `None`. So "convert" and "filter" are done in one step, and the item that does not read
as a number is dropped quietly.

When to use it: when the method you have "may succeed or fail" — it returns an `Option` or a `Result` —
and you do not care about the failures, so dropping them is fine. When failures must not be dropped, do
not write `.ok()`: use a `for` loop with a `match` instead and deal with every case (Chapter 9). The
JavaScript block drops `"oops"` just as quietly; to tell the user "item 3 cannot be read", both sides have
to switch to a `for` loop.

### `collect` into a `Vec`, a `HashMap` or a `String`

> **📖 Glossary** (terms of this section)
> - **`HashMap`**: a table you look values up in by key. Chapter 5 covered it.
> - **`&str` and `String`**: a piece of text that is borrowed, and a piece of text you own yourself. Chapter 3 covered these.
> - **`FromIterator`**: a list of abilities meaning "can take in the elements that come down a conveyor belt".

```rust
// Rust — collect builds whatever you name: a Vec, a HashMap, a String
use std::collections::HashMap;

struct User { id: u32, name: String }

fn main() {
    let users = vec![User { id: 1, name: String::from("Ada") }, User { id: 2, name: String::from("Grace") }];
    // the compiler cannot guess the target type: name it on the `let` (Object.fromEntries in JavaScript)
    let by_id: HashMap<u32, &str> = users.iter().map(|u| (u.id, u.name.as_str())).collect();   // (key, value) pairs
    println!("{:?}", by_id.get(&2));                   // Some("Grace")
    // let by_id = users.iter().map(|u| (u.id, u.name.as_str())).collect(); // ❌ error[E0283]: type annotations needed
    let names = users.iter().map(|u| u.name.clone()).collect::<Vec<_>>();   // or name it in the call: ::<Vec<_>>
    println!("{names:?}");                            // ["Ada", "Grace"]
    let words = ["rust", "is", "fun"];
    let glued: String = words.iter().copied().collect();          // &str pieces, glued like words.join("")
    println!("{glued}");                                // rustisfun
}
```

What the Rust code above does: `collect` is like a container at the end of the belt — name the container
you want, and it gathers the elements into that one. The block uses it in three places. In the first, `map`
turns every user into an `(id, name)` pair (`u.name.as_str()` borrows the name as a `&str`), and
`collect` gathers those pairs into a `HashMap`, so `by_id.get(&2)` looks up id 2, finds `"Grace"`, and
returns `Some("Grace")`. This is a lot like JavaScript's `Object.fromEntries(pairs)`, which gathers
key-value pairs into a plain object. The commented-out line does not name the target type; the compiler
cannot guess whether you want a `HashMap` or something else, and reports `E0283`. In the second, the type
is written on the method: `::<Vec<_>>` says "collect into a `Vec`", and the `_` inside means "infer the
type of the elements yourself". In the third, the elements on the belt are pieces of text, `&str`, and
`collect` glues them one after the other into a `String`; the result is `rustisfun`, the same as
`words.join("")` in JavaScript.

`collect` works for any type with a `FromIterator` implementation: `Vec`, `HashMap` (from
`(key, value)` pairs), `HashSet`, `String` (from `char` and `&str`) and more. To join string pieces
with a separator, collect them into a `Vec` first and call `join` on it, as in JavaScript.

Write a chain as a list of steps, one adapter per line, with the consuming method last (the first
exercise shows it). No step builds a list, so a long chain needs none of the intermediate arrays of
a chain of array methods; whether that is faster in your case is something to measure. When a chain
gets hard to follow, name a middle result with a `let`, or use a `for` loop. Sorting is not an
iterator method: `vec.sort_by(|a, b| b.cmp(a))` sorts a `Vec` biggest first, like `arr.sort((a, b) => b - a)`
(`cmp` compares two values and says which one is bigger; written as `b.cmp(a)`, the bigger one comes first).

### Common Mistakes

Most of the errors in this chapter come from two things: forgetting that iterators are lazy, and
forgetting that what comes down the belt may be a borrow. Almost everyone runs into both of these once.

**Mistake 1: writing the `map` and forgetting the consuming method.**

In JavaScript, `arr.map(f)` gives an array. With that in mind, it is easy to write Rust like this:

```rust,ignore
// Rust — ❌ map is written, but the collect at the end is missing
fn main() {
    let nums = vec![1, 2, 3];
    let doubled: Vec<i32> = nums.iter().map(|x| x * 2);
    println!("{doubled:?}");
}
```

```text
error[E0308]: mismatched types
 --> src/main.rs:4:29
  |
4 |     let doubled: Vec<i32> = nums.iter().map(|x| x * 2);
  |                  --------   ^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Vec<i32>`, found `Map<Iter<'_, {integer}>, {closure@...}>`
  |                  |
  |                  expected due to this
  |
  = note: expected struct `Vec<i32>`
             found struct `Map<std::slice::Iter<'_, {integer}>, {closure@src/main.rs:4:45: 4:48}>`
help: consider using `.collect()` to convert the `Iterator` into a `Vec<i32>`
  |
4 |     let doubled: Vec<i32> = nums.iter().map(|x| x * 2).collect();
  |                                                       ++++++++++
```

Look only at the arrows: they point at the right-hand side of the `=`, and the sentence says "you said
`doubled` is a `Vec<i32>`, but what is handed out here has a type called `Map<…>`". `Map` is not a list;
it is a belt that has already been hooked up at the `map` station and has not started moving — in other
words, the iterator this chapter keeps talking about. An adapter only notes "what to do"; it does not hand
out a list by itself. To get a list, the belt has to be made to move, which means putting `collect` at
the end. The compiler is helpful: under `help` it has already written out the fix.

```rust
// Rust — ✅ with collect at the end of the chain, it becomes a Vec
fn main() {
    let nums = vec![1, 2, 3];
    let doubled: Vec<i32> = nums.iter().map(|x| x * 2).collect();
    println!("{doubled:?}");           // [2, 4, 6]
    println!("{nums:?}");              // [1, 2, 3] — the original Vec has not changed
}
```

Without even a `let`, as a lone statement `nums.iter().map(|x| x * 2);`, the compiler reports no error,
only a warning: its first line is ``unused `Map` that must be used``, and below it comes
`iterators are lazy and do nothing unless consumed`. When you see that sentence, go to the end of the
chain: what is missing is a consuming method such as `collect` or `sum`.

**Mistake 2: the belt delivers a borrow, but you want the thing itself.**

In the examples so far, what came down the belt was mostly numbers, and copying one costs next to
nothing. With a `String` it goes wrong:

```rust,ignore
// Rust — ❌ starting from a Vec<String>, but trying to collect a new Vec<String>
fn main() {
    let words = vec![String::from("apple"), String::from("fig"), String::from("banana")];
    let short: Vec<String> = words.iter().filter(|w| w.len() < 5).collect();
    println!("{short:?}");
}
```

```text
error[E0277]: a value of type `Vec<String>` cannot be built from an iterator over elements of type `&String`
    --> src/main.rs:4:67
     |
   4 |     let short: Vec<String> = words.iter().filter(|w| w.len() < 5).collect();
     |                                                                   ^^^^^^^ value of type `Vec<String>` cannot be built from `std::iter::Iterator<Item=&String>`
     |
help: the trait `FromIterator<&String>` is not implemented for `Vec<String>`
      but trait `FromIterator<String>` is implemented for it
```

The first line is the answer: you want to build a `Vec` of `String`s, but the elements on the belt are
`&String` — signposts pointing at those strings, not the strings themselves. The cause is `iter()`: it
only **borrows** what is in `words`, and `collect` cannot put borrowed things into a new list as if
they were its own. There are two fixes, depending on whether you still need the original `words`:

```rust
// Rust — ✅ wanting the String itself: add cloned(), or switch to into_iter()
fn main() {
    let words = vec![String::from("apple"), String::from("fig"), String::from("banana")];
    let short: Vec<String> = words.iter().filter(|w| w.len() < 5).cloned().collect();   // cloned: every String is copied
    println!("{short:?} {words:?}");       // ["fig"] ["apple", "fig", "banana"] — words is still there
    let short: Vec<String> = words.into_iter().filter(|w| w.len() < 5).collect();        // into_iter: words is used up
    println!("{short:?}");                 // ["fig"]
}
```

If you still need `words`, add `cloned()` after the `filter`: it and `.copied()` are a pair, and the
difference is that `cloned()` copies big things such as a `String`, which cannot simply be photocopied
(it is the `clone()` of Chapter 7). If `words` is not needed afterwards, write `into_iter()` directly:
the elements are carried out of `words` one by one, and what comes down the belt is the `String` itself.

### Going Deeper: One Element Goes All the Way, Then the Next

The start of this chapter made a claim: the array methods of JavaScript work crate by crate, and Rust's
iterators pass the elements one by one. This section looks at that assembly line closely, and then watches
it run.

> **💡 Analogy**
> The JavaScript way is like three people each sitting in a room of their own: the first checks a whole
> crate of parts, packs them into a new crate and sends it to the second room; the second works on the
> whole crate and sends it on to the third, even when only one part is needed in the end. A Rust
> iterator is like three people sitting along the same conveyor belt: the first part is checked by the
> first person, worked on by the second and passed to the third, and only then does the second part come
> along. When the third person says "enough", the belt stops.
>
> In program terms: the three people are the three steps of the chain (`filter`, `map`, `take`), and the
> parts are the elements; "sending a whole crate over" is the intermediate arrays the array methods
> build, and "passing them one by one" is `next()` being called one after another.

> **📖 Glossary** (terms of this section)
> - **`next()`**: the most central method of the `Iterator` trait; it means "give me the next element". Every time `next` is called on an iterator, the iterator moves one step forward.
> - **`inspect`**: a method of iterator chains, like a little mirror beside the belt: it lets you glance at each element as it passes. You can print there; it does not change the element.

JavaScript first. Let every element report in as it passes:

```js
// JavaScript — the array methods work stage by stage: filter looks at everything before map starts
const nums = [1, 2, 3, 4, 5];
const taken = nums
  .filter((x) => { console.log(`filter sees ${x}`); return x % 2 === 0; })
  .map((x) => { console.log(`map sees ${x}`); return x * 10; })
  .slice(0, 1);                              // keep only the first
console.log(taken);                          // [ 20 ]
// order of the lines: filter sees 1 to filter sees 5, and only then map sees 2, map sees 4
```

The five `filter sees` lines come first, and only then the two `map sees` lines: `filter` finishes the
whole array and hands over `[2, 4]` before `map` starts. The second `map` result, 40, is worked out for
nothing, because `slice` keeps only 20.

```rust
// Rust — an iterator chain goes one element at a time: inspect glances at each element as it passes, without changing it
fn main() {
    let nums = vec![1, 2, 3, 4, 5];
    let taken: Vec<i32> = nums.iter().copied()
        .inspect(|x| println!("filter sees {x}"))
        .filter(|x| x % 2 == 0)
        .inspect(|x| println!("map sees {x}"))
        .map(|x| x * 10)
        .take(1)                            // take only the first
        .collect();
    println!("{taken:?}");                  // [20]
    // order of the lines: filter sees 1, filter sees 2, map sees 2, and only then [20]
}
```

What the Rust code above does: the same three steps, and again the only result is 20, but the process is
quite different — it is the belt of the analogy. `collect` stands at the end of the belt and calls
"next!" for the first time; the call goes through `take` and `map` down to `filter`. `filter` asks `nums`
for 1, sees that it is odd, does not want it, and asks for another straight away: 2 is even, and is let
through. The 2 moves on, passes the second mirror, is turned into 20 by `map`, and `take(1)` takes it —
its quota is full. When `collect` calls a second time, `take` simply answers "nothing left", and the belt
stops: 3, 4 and 5 never got onto the belt.

When does the difference matter? When the back half of the chain needs only a small part of what the
front half produces. The JavaScript block worked out 40 for nothing and built two intermediate arrays;
the Rust block does only the work that is needed and builds nothing in between. The other way round,
when every step of the chain has to process all the elements and all of them are collected in the end,
the two approaches cost about the same amount of work, and the chain is then useful only because it is
shorter to write and easier to read.

When should you not use a chain? When the closure has to "do something on the side", such as printing
or changing a variable outside. The elements flow through all the stations one by one, so the order in
which things happen is not what you would guess: the two blocks above are the same "program", yet the
lines come out in a different order. At such times a `for` loop, written out step by step, is easier to
read. When you are debugging a chain you cannot follow, `inspect` is very useful: it changes nothing; it
only shows you when each element reaches which station.

Finally, the reveal: under the hood, the `for` loop and every consuming method do the same thing — call
`next()` again and again.

```rust
// Rust — what the for loop really is: asking for "the next one" over and over
fn main() {
    let nums = vec![1, 2, 3];
    let mut belt = nums.iter();        // calling next moves the belt forward, so belt has to be `mut`
    println!("{:?}", belt.next());     // Some(1)
    println!("{:?}", belt.next());     // Some(2)
    println!("{:?}", belt.next());     // Some(3)
    println!("{:?}", belt.next());     // None — the belt is empty
    for n in &nums {                   // the for loop does the same as above: ask for one, deal with one, until None
        println!("{n}");
    }
}
```

Every call of `belt.next()` returns an `Option`: `Some(element)` while there are elements, `None` once
the belt is empty. `for n in &nums { … }` is the "keep calling `next`: go into the braces on a `Some`,
stop on a `None`" loop, written for you by the compiler. Every method on a chain keeps the same rule:
when `next` is called on `filter`, it asks its upstream source for an element, checks it, and then
decides whether to hand it out or to ask for another; `map` and `take` are nested layers in the same
way. So the elements always flow one at a time from the most upstream point of the chain to the most
downstream one — that is what lazy really means.

### Quick Reference: Array Methods and Iterators

| JavaScript | Rust |
|---|---|
| `(x) => x * 2` / `(x) => { …; return y; }` | `\|x\| x * 2` / `\|x\| { …; y }` |
| parameter typed `(x: number) => number` (TypeScript) | parameter `f: impl Fn(i32) -> i32` |
| a function that returns a function | `-> impl Fn(i32) -> i32`, or `Box<dyn Fn(i32) -> i32>` for several kinds |
| `arr.map(f)` / `arr.filter(f)` — run at once | `.iter().map(f)` / `.filter(f)` — lazy, until a consuming method |
| `arr.reduce((acc, x) => …, start)` | `.fold(start, \|acc, x\| …)` |
| `arr.find(f)` → element or `undefined`; `findIndex` / `indexOf` → `-1` | `.find(f)` → `Option<T>`; `.position(f)` → `Option<usize>` |
| `arr.some(f)` / `arr.every(f)` | `.any(f)` / `.all(f)` |
| `arr.filter(f).length` / `arr.reduce((s, x) => s + x, 0)` | `.filter(f).count()` / `.sum()` |
| `arr.slice(0, n)` / `arr.slice(n)` | `.take(n)` / `.skip(n)` |
| `arr.map((x, i) => …)` / no `zip` on arrays | `.enumerate()` / `.zip(other)` |
| `arr1.concat(arr2)` / `[...arr].reverse()` | `.chain(other)` / `.rev()` |
| `arr.join("")` / `Object.fromEntries(pairs)` | `.collect::<String>()` / `.collect::<HashMap<_, _>>()` |

> 📌 **See also**: [Ch. 10.1 — Generic Constraints](ch10-1-generic-constraints.md) covers associated types — `Item` in the `Iterator` trait is one — and implements `Iterator` for a type by hand; [Ch. 13 — Concurrency](ch13-concurrency.md) covers handing `move` closures to threads.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: A Pipeline over Transactions</strong> (click to expand)</summary>

**Challenge**: Answer three questions about a list of bank transactions, each with one iterator chain.

1. Collect the descriptions of the outgoing transactions (`amount` below 0) into a `Vec<&str>`.
2. Compute the total spent: a positive `i32`, from one chain ending in `sum`.
3. Find the `id` of the first transaction that moves more than 2_000 cents out (an `Option<u32>`, from `position`).

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — three questions, three chains
struct Transaction {
    id: u32,
    description: &'static str,   // a string literal: text that lives as long as the program
    amount: i32,                 // in cents; negative when money leaves the account
}

fn main() {
    let transactions = vec![
        Transaction { id: 1, description: "salary", amount: 90_000 },
        Transaction { id: 2, description: "groceries", amount: -420 },
        Transaction { id: 3, description: "rent", amount: -120_000 },
    ];
    let outgoing: Vec<&str> = transactions.iter()   // 1. filter keeps the outgoing ones, map takes the description
        .filter(|t| t.amount < 0)
        .map(|t| t.description)
        .collect();
    println!("{outgoing:?}");                        // ["groceries", "rent"]
    let spent: i32 = transactions.iter().filter(|t| t.amount < 0).map(|t| -t.amount).sum();   // 2. the total spent
    println!("{spent}");                             // 120420
    let first_big = transactions.iter().position(|t| t.amount < -2_000).map(|i| transactions[i].id);
    println!("{first_big:?}");                       // 3. Some(3): position gives the index, map makes it an id
}
```

Running it prints `["groceries", "rent"]`, then `120420`, then `Some(3)`.

**Key takeaway**: the adapters (`filter`, `map`) describe the steps, and the last method (`collect`,
`sum`, `position`) runs them and decides the shape of the answer.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Word Frequencies with `fold`</strong> (click to expand)</summary>

**Challenge**: Count how often each word occurs in a sentence.

1. Write `fn word_counts(text: &str) -> HashMap<&str, i32>` with `fold` over `text.split_whitespace()`
   (it cuts the sentence into words at the whitespace and returns an iterator).
2. Count each word with the entry API from Chapter 5: `*map.entry(word).or_insert(0) += 1`.
3. In `main`, print how often `"the"` occurs and how many different words there are.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — fold turns an iterator into one accumulated value: here a HashMap
use std::collections::HashMap;

fn word_counts(text: &str) -> HashMap<&str, i32> {
    text.split_whitespace()                        // start value first, closure second
        .fold(HashMap::new(), |mut counts, word| {
            *counts.entry(word).or_insert(0) += 1;
            counts                                 // the closure returns the accumulator for the next word
        })
}

fn main() {
    let text = "the quick brown fox jumps over the lazy dog the end";
    let counts = word_counts(text);
    println!("{} {}", counts.get("the").copied().unwrap_or(0), counts.len());   // 3 9
}
```

Running it prints `3 9`: `"the"` occurs 3 times, and there are 9 different words in all.

**Key takeaway**: `fold` takes a start value and a closure that returns the next accumulator; with a
`HashMap` as the accumulator and `entry` in the closure, it becomes a word counter. A `for` loop with
the entry API does the same job and is easier to read here; `fold` earns its place for a short step.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Rewriting Between an Iterator Chain and a Loop</strong> (click to expand)</summary>

**Challenge**: The same job written two ways. First turn the `for` loop below into an iterator chain,
then turn the chain back into a loop. The output must be the same as the original every time.

The loop to rewrite (keep the odd numbers, multiply by 3, collect into a `Vec`):

```rust
let nums = vec![4, 7, 2, 9, 5, 8, 11];
let mut tripled = Vec::new();
for n in &nums {
    if n % 2 == 1 {
        tripled.push(n * 3);
    }
}
println!("{tripled:?}");   // [21, 27, 15, 33]
```

1. Write it as a chain with `filter` and `map`, ending in `collect`, into a `Vec<i32>`.
2. Add `take(3)` to the chain to keep only the first three: the result is `[21, 27, 15]`.
3. The other way round: write out what `take(3)` does with a `for` loop — leave the loop with `break` as
   soon as three are collected (Chapter 4 covered `break`).

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — the same job two ways: a loop and a chain
fn main() {
    let nums = vec![4, 7, 2, 9, 5, 8, 11];
    let tripled: Vec<i32> = nums.iter().filter(|n| *n % 2 == 1).map(|n| n * 3).collect();   // 1.
    println!("{tripled:?}");                    // [21, 27, 15, 33]
    let first_three: Vec<i32> = nums.iter().filter(|n| *n % 2 == 1).map(|n| n * 3).take(3).collect();   // 2.
    println!("{first_three:?}");                // [21, 27, 15]
    let mut first_three_loop = Vec::new();      // 3.
    for n in &nums {
        if n % 2 == 1 {
            first_three_loop.push(n * 3);
            if first_three_loop.len() == 3 {
                break;
            }
        }
    }
    println!("{first_three_loop:?}");           // [21, 27, 15]
}
```

Running it prints `[21, 27, 15, 33]`, then `[21, 27, 15]` twice.

**Key takeaway**: every iterator chain in this chapter can be rewritten as a loop: `filter` is an `if` in
the loop, `map` is one line of calculation in the loop, and `take(n)` is "`break` as soon as n are
collected". When you turn a loop into a chain, do not forget the consuming method at the end.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: A Piggy-Bank Closure</strong> (click to expand)</summary>

**Challenge**: Following the counter in this chapter, write a function `make_piggy_bank()`. It returns a
closure that takes a number, adds it to "the total so far", and returns the new total. It is like a piggy
bank: every time you drop money in, it tells you how much is in it altogether.

1. The return type of the function is `impl FnMut(i32) -> i32`: the closure changes the total it remembers.
2. The total starts at 0 and lives only inside the closure: write `let mut total = 0;` and add `move` to
   the closure. Nobody outside the function can get at it.
3. The closure adds the number it receives to `total`, and then returns `total`.
4. In `main`, make two piggy banks. Drop in 5 and then 10 in the first, and 100 in the second. The three
   calls return `5`, `15` and `100` in order; print them on one line.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — every piggy bank has a total of its own
fn make_piggy_bank() -> impl FnMut(i32) -> i32 {
    let mut total = 0;
    move |amount| {
        total += amount;
        total
    }
}

fn main() {
    let mut mine = make_piggy_bank();
    let mut yours = make_piggy_bank();
    println!("{} {} {}", mine(5), mine(10), yours(100));   // 5 15 100
}
```

Running it prints `5 15 100`. Now change the return type in step 1 to `impl Fn(i32) -> i32` and try it:
it does not compile, with `E0594` — cannot assign to `total`, as it is a captured variable in a `Fn`
closure. A closure that changes what it remembers is never `Fn`.

**Key takeaway**: a closure that changes what it remembers is `FnMut`. When you return it, the return type
has to say `FnMut`, and the variable of whoever calls it has to be `mut` too. Every call to
`make_piggy_bank()` makes a new `total`, so two piggy banks do not get in each other's way.

</details>
</details>

***
