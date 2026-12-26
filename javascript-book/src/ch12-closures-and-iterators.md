## Closures and Iterators

> **What you'll learn:** how to write a Rust closure (`|x| x * 2`) where you would write an arrow
> function, how it captures the variables around it and what `move` changes, how to accept and return
> closures with `impl Fn(i32) -> i32` and `Box<dyn Fn(i32) -> i32>`, and how to replace the array
> methods with lazy iterator chains that end in `collect`.
>
> **Difficulty:** 🟡 Intermediate

If you have written `users.filter((u) => u.active).map((u) => u.name)`, you know most of what this chapter
is about. Rust has **closures** — functions written in place, parameters between two `|` — and **iterators**,
which do the work of the array methods. Two habits take longer: a Rust closure either borrows or owns the
variables it uses, and the iterator methods are **lazy** — a chain does nothing until something consumes it.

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

- `|x| x * 2` and `|a, b| a + b` are `x => x * 2` and `(a, b) => a + b`; with every type written
  out: `|x: i32| -> i32 { x * 2 }`. A closure with several statements has braces, and its last
  expression is its value — `return` only leaves early, as with `fn` (Chapter 4).
- The parameter types are inferred from the first call and are fixed from then on (a second call
  with another type is an error); when nothing reveals the type, write it yourself: `|x: i32| x`.

### Capturing Variables: Borrow or Move

A JavaScript closure reads and changes the variables around it, and they stay shared with the code outside.
A Rust closure does the same under the ownership rules of Chapter 7: it **borrows** what it only reads,
borrows mutably what it changes, and must **own** what it moves out — and `move` tells it to own everything it uses.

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
    // println!("{count}");                     // ❌ error[E0502]: `count` is already borrowed mutably by `increment`
    increment();
    println!("{count}");                        // 2 — fine: `increment` is never used again
    let name = String::from("Ada");
    let greet = move || println!("hi {name}");  // move: the closure owns `name`
    // println!("{name}");                      // ❌ error[E0382]: borrow of moved value: `name`
    greet();                                    // hi Ada
}
```

The mutable borrow lasts as long as `increment` can still be called, hence the refused `println!`
between the calls. `move` matters for values that are not `Copy`, such as a `String`: the closure owns
the value and the outer variable can no longer use it; with a `Copy` type such as `i32`, `move` copies
the value. You need `move` whenever the closure must outlive the place it was written in: when it is
returned from a function (`make_adder` below) or handed to a thread ([Ch. 13 — Concurrency](ch13-concurrency.md)).

### Fn, FnMut and FnOnce

What a closure does with the values it captures decides which of three traits it implements.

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
    // call_twice(tick);                        // ❌ error[E0525]: this closure only implements `FnMut`
    println!("{count}");                        // 2
    let give_away = || name;                    // FnOnce — it hands `name` over, so it has to own it
    println!("{}", give_away());                // Ada
    // give_away();                             // ❌ error[E0382]: use of moved value: `give_away`
}
```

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

- `impl Fn(i32) -> i32` is the `impl Trait` of Chapter 10, the counterpart of TypeScript's
  `(x: number) => number`; the long form is `fn apply<F: Fn(i32) -> i32>(f: F, x: i32)`.
- A returned closure must not borrow anything that dies with the function, hence `move`. With
  `-> impl Fn(i32) -> i32` the function returns one concrete kind of closure; for several kinds, a
  list (`Vec<Box<dyn Fn(i32) -> i32>>`) or a struct field, the type is `Box<dyn Fn(i32) -> i32>`, as
  in Chapter 10.

***

## Iterators vs Array Methods

In JavaScript, `map`, `filter` and the rest run the moment you call them: `map` walks the array and
returns a new one, and the next method walks that one. In Rust the same names are **adapters**: `map`
and `filter` only record what should happen, and nothing runs until a **consuming method** such as
`collect`, `sum` or `count` — or a `for` loop — asks for the elements. Then the whole chain runs once,
element by element, without building a list on the way. (Generators are lazy too, but the array methods are not.)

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

`reduce` and `fold` do the same job — a function with two parameters, the accumulator first — but
the arguments come in the opposite order: `reduce(callback, start)` and `fold(start, closure)`.
`fold` always needs the start value; `reduce` falls back to the first element and throws on an
empty array. Leave out the `collect` and nothing runs: the compiler warns that the iterator is unused.

### iter(), into_iter() and iter_mut()

```rust
// Rust — three ways to get an iterator over a Vec; they differ in what the elements are
fn main() {
    let mut nums = vec![1, 2, 3];
    let sum: i32 = nums.iter().sum();                  // iter(): elements are &i32 — the Vec is only lent out
    for n in nums.iter_mut() {                  // iter_mut(): elements are &mut i32 — same as `for n in &mut nums`
        *n *= 10;
    }
    println!("{sum} {nums:?}");                        // 6 [10, 20, 30]
    println!("{}", nums.into_iter().sum::<i32>());     // 60 — into_iter(): elements are i32; the Vec is used up
    // println!("{nums:?}");                           // ❌ error[E0382]: borrow of moved value: `nums`
}
```

All of them return an **iterator**: a value implementing the `Iterator` trait, whose core is one
method, `fn next(&mut self) -> Option<Self::Item>` — the next element, or `None` at the end. A `for`
loop and every method below pull their elements from `next`. Three rules hold throughout: `map`,
`position`, `any` and `all` pass the element to their closure, while `filter` and `find` pass a
*reference* to it (that is the `*x`); `.iter().copied()` turns each `&T` into a copy of the `T` itself
(`Copy` types only) — without it `filter` hands the closure a `&&i32`, `*x > 5` compares a `&i32` with a
number and does not compile, and `collect` builds a `Vec<&i32>`; and `collect` and `sum` need to know the
type they produce: write it on the `let`, as in `let doubled: Vec<i32>`, or on the method, as in
`.collect::<Vec<_>>()`. `for n in &nums` is `iter()`; `for n in nums` is `into_iter()`.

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

`any` and `all` are `some` and `every`; like them, they stop at the first element that decides the
answer. `sum` adds; `fold` is the most general of them: `sum` and `count` are special cases of it.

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

`zip` stops at the end of the shorter sequence; `rev()` walks backwards, so that `collect` builds a new list, and the `Vec` stays as it was.

### collect into a Vec, a HashMap or a String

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

`collect` works for any type with a `FromIterator` implementation: `Vec`, `HashMap` (from
`(key, value)` pairs), `HashSet`, `String` (from `char` and `&str`) and more. To join string pieces
with a separator, collect them into a `Vec` first and call `join` on it, as in JavaScript.

Write a chain as a list of steps, one adapter per line, with the consuming method last (the first
exercise shows it). No step builds a list, so a long chain needs none of the intermediate arrays of
a chain of array methods; whether that is faster in your case is something to measure. When a chain
gets hard to follow, name a middle result with a `let`, or use a `for` loop. Sorting is not an
iterator method: `vec.sort_by(|a, b| b.cmp(a))` sorts a `Vec` biggest first, like `arr.sort((a, b) => b - a)`.

### Quick Reference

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

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: A pipeline over transactions</strong> (click to expand)</summary>

**Challenge**: answer three questions about a list of bank transactions, each with one iterator chain.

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

**Key takeaway**: the adapters (`filter`, `map`) describe the steps, and the last method (`collect`,
`sum`, `position`) runs them and decides the shape of the answer.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Word frequencies with fold</strong> (click to expand)</summary>

**Challenge**: count how often each word occurs in a sentence.

1. Write `fn word_counts(text: &str) -> HashMap<&str, i32>` with `fold` over `text.split_whitespace()`.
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

**Key takeaway**: `fold` takes a start value and a closure that returns the next accumulator; with a
`HashMap` as the accumulator and `entry` in the closure, it becomes a word counter. A `for` loop with
the entry API does the same job and is easier to read here; `fold` earns its place for a short step.

</details>
</details>

***
