## Data Structures and Collections

> **What you'll learn:** group values in tuples, arrays and slices, model a record with a `struct` and
> its methods in an `impl` block, and use `Vec<T>`, `HashMap<K, V>` and `HashSet<T>` for lists, maps and sets.
>
> **Difficulty:** 🟢 Beginner

In JavaScript an object or an array covers almost every need: a record, a list, a dictionary, a set of
unique values. Rust has a separate type for each of those jobs, with a fixed shape that the compiler
checks. This chapter takes them one job at a time: the JavaScript way first, then the Rust way.

### Tuples and Destructuring

In JavaScript you group a few values in an array and take them out again with destructuring. Rust has a
dedicated type for a small group of values: the **tuple**.

```js
// JavaScript — an array used as a pair, unpacked with destructuring
const pair = [1920, 1080];
const [width, height] = pair;
console.log(`${width}x${height}`);     // 1920x1080
```

```rust
// Rust — a tuple has a fixed number of elements, each with its own type
fn main() {
    let pair = (1920, 1080);
    let (width, height) = pair;             // destructuring works the same way
    println!("{width}x{height}");           // 1920x1080
    let user = (1, "Ada", true);            // the type is (i32, &str, bool)
    println!("{} {}", user.0, user.1);      // 1 Ada — elements are read by position
}
```

A tuple has a fixed number of elements, which may have different types, and they have no names: read
one by position (`user.0`) or unpack the tuple with a pattern. A Rust function that returns several
values returns a tuple.

### Arrays and Slices

JavaScript has one array type that does everything: it grows, and it holds values of any type. Rust
splits the job. An **array** `[T; N]` has exactly `N` elements of type `T` and never changes size; the
growable list is `Vec<T>` (further down).

```js
// JavaScript — an array grows and holds any type
const numbers = [3, 1, 2];
numbers.push(4);
console.log(numbers[0], numbers[10]);   // 3 undefined — a missing index is no error
console.log(numbers.slice(1, 3));       // [ 1, 2 ] — a new array
```

```rust
// Rust — [T; N] is an array of exactly N values of type T
fn sum(items: &[i32]) -> i32 {      // a slice: works on an array and on a Vec
    let mut total = 0;
    for n in items {
        total += *n;                // n is a reference to one element; *n is the element
    }
    total
}

fn main() {
    let numbers = [3, 1, 2];        // the type is [i32; 3]
    // println!("{}", numbers[10]);             // ❌ error: this operation will panic at runtime — the compiler sees it and refuses to build
    println!("{:?}", numbers.get(10));          // ✅ None — get is the safe way
    println!("{} {}", sum(&numbers), sum(&numbers[1..3]));   // 6 3 — the array, then a slice of it
}
```

`numbers[0]` works as in JavaScript; `numbers.len()` is a method, not a property. An index that is out
of range never carries on: when the compiler can see it (`numbers[10]` on a three-element array) the
program does not build, and when the index is computed at run time the program **panics** — it stops
with an error message. `get` is the safe way: it returns an **`Option`**, a value that is either
`Some(value)` or `None` — Rust's replacement for `undefined`, covered in Chapter 6.

`&numbers[1..3]` is a **slice**: a reference to the elements from index 1 up to, not including, index
3 — the same bounds as `slice(1, 3)`, but nothing is copied. Its type is `&[i32]`, and an array and a
`Vec` can both be lent as one, so a function that takes `&[i32]` works on both — `sum(&scores)` works
for a `Vec<i32>` too.

***

## Structs vs Objects

A JavaScript object literal is a record with named fields, and you may add, change or remove fields at
any time. The Rust counterpart is a **struct**, whose fields you declare once, with their types.

```js
// JavaScript — an object literal holds data; a class adds methods
const user = { id: 1, name: "Ada", email: "ada@example.com", isActive: true };
user.isActive = false;               // fields can change...
user.role = "admin";                 // ...and new ones can appear at any time
class User {
  constructor(id, name) { this.id = id; this.name = name; }
  greeting() { return `Hi, I am ${this.name}`; }      // `this` is the object the method was called on
  static guest() { return new User(0, "guest"); }     // called on the class, not on an instance
}
const guest = { ...User.guest(), id: 7, name: "Grace" };   // a copy with changes
console.log(User.guest().greeting(), guest.name);          // Hi, I am guest Grace
```

```rust
// Rust — the fields are declared once in a struct; the methods live in an impl block
#[derive(Debug)]
struct User {
    id: u32,
    name: String,
    email: Option<String>,           // Some(address) or None, instead of a nullable string
    is_active: bool,
}

impl User {
    fn greeting(&self) -> String {   // &self is Rust's `this`
        format!("Hi, I am {}", self.name)
    }
    fn guest() -> Self {             // no self: an associated function, like a static method
        User { id: 0, name: String::from("guest"), email: None, is_active: true }
    }
}

fn main() {
    let mut user = User {
        id: 1,
        name: String::from("Ada"),
        email: Some(String::from("ada@example.com")),
        is_active: true,
    };
    println!("{}", user.greeting()); // Hi, I am Ada
    user.is_active = false;          // changing a field needs `let mut`
    println!("{} {:?} {}", user.id, user.email, user.is_active);   // 1 Some("ada@example.com") false
    // user.role = String::from("admin");   // ❌ error[E0609]: no field `role` on type `User`
    let grace = User { id: 7, name: String::from("Grace"), ..User::guest() };   // a copy with changes
    println!("{:?}", grace);         // User { id: 7, name: "Grace", email: None, is_active: true }
}
```

`#[derive(Debug)]` is an **attribute**, a note to the compiler written in `#[…]`. It makes `User`
printable with `{:?}`; without it, `println!("{:?}", grace)` does not compile: Rust does not know how
to print a type you defined. Every `User` has exactly these four fields with these types: adding one to an
existing value (`user.role = …`) is a compile error (`E0609`, no field `role`), and field names are `snake_case` — `camelCase` warns.

Methods go in an `impl` block. The first parameter is `self`, the Rust spelling of `this`; `&self`
means the method only reads the value, `&mut self` lets it change the value (Chapter 4 introduced
both). You never pass `self` yourself: it is always the value before the dot. `Self` inside the block
means `User`. A function in the block without `self` is an **associated function**, called with `::`
on the type, like a static method: `User::guest()`. The one that builds a value is usually called
`new` — `Vec::new()` and `HashMap::new()` work the same way.

`..User::guest()` is the **update syntax**: the fields you name get your values and every other field
is taken from the base value after `..`, like `{ ...base, id: 7, name: "Grace" }`. Note the order: in
JavaScript a later spread overwrites earlier fields, in Rust the fields you write win over the base.
The fields you leave out come out of the base value — `email` is moved, `is_active` is a `bool` and is
copied — so you cannot use a base variable as a whole afterwards; to keep it, add `Clone` to the derive
list (`#[derive(Debug, Clone)]`) and write `..base.clone()`. In the same way, `let other = user;` moves
the whole struct, after which `user` cannot be used — [Ch. 7 — Ownership and Borrowing](ch07-ownership-and-borrowing.md) explains why.

***

## Vec vs Array

Most JavaScript arrays grow and shrink. The Rust type for that is `Vec<T>` (short for *vector*): an
ordered list of values of one type `T`.

```js
// JavaScript — an array grows and shrinks
const cart = ["apple", "bread"];
cart.push("milk");                     // add at the end
console.log(cart.pop());               // milk — remove from the end
cart.splice(1, 0, "pear");             // insert at index 1
console.log(cart.splice(1, 1)[0]);     // pear — remove the element at index 1
console.log(cart.includes("bread"));   // true
```

```rust
// Rust — Vec<T> is the growable list
fn main() {
    let mut cart = vec!["apple", "bread"];        // Vec<&str>: a list of string slices
    cart.push("milk");                            // add at the end
    println!("{:?}", cart.pop());                 // Some("milk") — None when the list is empty
    cart.insert(1, "pear");                       // insert at index 1
    println!("{}", cart.remove(1));               // pear — removed at index 1
    println!("{}", cart.contains(&"bread"));      // true — contains takes a reference to the value
    // println!("{}", cart[10]);                  // ❌ compiles, but panics at run time: index out of bounds
    println!("{:?}", cart.get(10));               // ✅ None — get is the safe way
    println!("{} {:?}", cart.len(), &cart[0..1]); // 2 ["apple"] — a slice of the Vec, no copy
    for item in &cart {                           // visit each element in order
        println!("{item}");                       // apple, then bread
    }
}
```

`vec![…]` builds a `Vec` from a list of values, like an array literal. `T` is the type of the elements:
`cart` is a `Vec<&str>`, and a list of owned strings is a `Vec<String>` (there you write
`cart.push(String::from("milk"))`). An empty list is `let mut cart: Vec<String> = Vec::new();` — the
type is written out because there is no element to infer it from. `pop` returns an `Option`, `remove`
the removed element, and `&cart[0..1]` a slice of the `Vec` — like `cart.slice(0, 1)`, without a copy.

`for item in &cart` loops over the elements without taking them out of the list; `cart.iter()` is the
method behind that loop, and `for item in &mut cart` lets you change each element (Chapter 12 has more).

***

## HashMap vs Object and Map

JavaScript keeps values under keys with a plain object or a `Map`. Rust uses `HashMap<K, V>`: keys of
type `K`, values of type `V`.

```js
// JavaScript — a plain object as a dictionary, and a Set
const stock = { apple: 3, milk: 2 };
stock.pear = 1;                        // insert...
stock.apple = 0;                       // ...or update: the same syntax
console.log(stock.pear, stock.plum);   // 1 undefined — a missing key is no error
const counts = {};                     // "insert or update" for a counter
for (const word of ["apple", "pear", "apple"]) {
  counts[word] = (counts[word] ?? 0) + 1;
}
console.log(counts);                   // { apple: 2, pear: 1 }
const tags = new Set(["rust", "js"]);  // a Set stores each value once
tags.add("rust");                      // already there: nothing happens
console.log(tags.size, tags.has("js"));   // 2 true
```

```rust
// Rust — HashMap<K, V> keeps a value of type V for every key of type K
use std::collections::{HashMap, HashSet};

fn main() {
    let mut stock = HashMap::from([("apple", 3), ("milk", 2)]);
    stock.insert("pear", 1);                  // insert...
    println!("{:?}", stock.insert("apple", 0));   // Some(3) — replace: the old value is returned
    println!("{:?}", stock.get("plum"));      // None — a missing key is no error
    println!("{}", stock.get("apple").unwrap());   // 0 — unwrap: the value, or a panic when the key is missing
    if let Some(milk) = stock.get("milk") {   // the safe way: the block runs only when the key exists
        println!("milk: {milk}");             // milk: 2
    }
    println!("{:?}", stock.remove("pear"));   // Some(1) — the removed value
    for (name, count) in &stock {             // each entry once; the order is not guaranteed
        println!("{name}: {count}");
    }
    let mut counts: HashMap<&str, i32> = HashMap::new();   // "insert or update" for a counter
    for word in ["apple", "pear", "apple"] {
        let count = counts.entry(word).or_insert(0);       // the stored value, or a new 0
        *count += 1;                                       // change it in place
    }
    println!("{}", counts.get("apple").unwrap());          // 2
    let mut tags = HashSet::from(["rust", "js"]);          // a HashSet stores each value once
    println!("{} {}", tags.insert("rust"), tags.len());    // false 2 — the value was already there
}
```

`HashMap` is a **hash table**: it finds the entry for a key directly, and, as with a JavaScript `Map`,
the key does not have to be a string (a plain object only has string and Symbol keys). It is not
imported by default, so the `use` line comes first (`use` is Rust's `import`; Chapter 8 covers modules).

`get` returns an `Option<&V>` — a reference to the value, or `None` — where JavaScript returns
`undefined`. `unwrap()` gives you the value and panics on `None`, so use it only when the key must
exist; `if let Some(v) = map.get(k) { … }` runs the block only when the key exists, with an optional
`else` for the other case; Chapter 6 comes back to `if let` and to the third way, `match` on the
`Option`. `get` takes a reference to the key: a string literal like `"milk"` is one already, a number
needs `&` (`users.get(&id)`). Indexing (`stock["milk"]`) works too, but it panics on a missing key.

`for (name, count) in &stock` hands out every entry as a tuple. A `HashMap` keeps no particular order,
whereas a JavaScript `Map` keeps insertion order (an object too, as long as its keys are not integer-like);
for sorted keys use `BTreeMap` instead.

`entry(key)` is the **entry API**: it looks the key up once and hands back a reference to the value in
the map — the stored one, or the one `or_insert(0)` has just put there; `*count` is the value behind
it. It is the Rust idiom for "insert or update" and replaces `counts[word] = (counts[word] ?? 0) + 1`.

### HashSet vs Set

The last lines of both blocks above show a `Set` and a `HashSet<T>`, a `HashMap` with keys only that
stores each value once: `insert` changes nothing and returns `false` when the value is already there,
and `remove` returns `true` when the value was there. A `Set` keeps insertion order, a `HashSet` has none.

### Nested Collections

The element type can itself be a collection or a struct — types nest.

```js
// JavaScript — an object whose values are arrays
const lists = {};
for (const [list, item] of [["fruit", "apple"], ["fruit", "pear"], ["dairy", "milk"]]) {
  lists[list] ??= [];                 // create the array when the key is missing
  lists[list].push(item);
}
console.log(lists.fruit, lists.dairy);   // [ 'apple', 'pear' ] [ 'milk' ]
```

```rust
// Rust — HashMap<String, Vec<String>>: a map whose values are lists
use std::collections::HashMap;

fn main() {
    let mut lists: HashMap<String, Vec<String>> = HashMap::new();
    for (list, item) in [("fruit", "apple"), ("fruit", "pear"), ("dairy", "milk")] {
        lists.entry(String::from(list)).or_default().push(String::from(item));
    }
    println!("{:?}", lists.get("fruit").unwrap());   // ["apple", "pear"]
}
```

Read `HashMap<String, Vec<String>>` as "keys are `String`s, values are `Vec<String>`s" — the type
TypeScript writes as `Map<string, string[]>`. `or_default()` is `or_insert` with the type's default
value, an empty list for a `Vec`: the line creates the list for a new key, or pushes to an existing one.

### Quick Reference: Collections in JavaScript and Rust

| Task | JavaScript | Rust |
|---|---|---|
| Fixed list / growable list | array | array `[i32; 3]` / `Vec<T>` |
| Add / remove at the end | `push(x)` / `pop()` | `push(x)` / `pop()` (returns `Option<T>`) |
| Read at an index, safely | `a[i]` gives `undefined` | `v.get(i)` gives `Option<&T>` |
| Part of a list | `a.slice(1, 3)` (a copy) | `&v[1..3]` (a slice, no copy) |
| Record with fields and methods | object literal / class | `struct` + `impl` |
| Dictionary: read a key, safely | `obj[k]` gives `undefined` | `map.get(&k)` gives `Option<&V>` |
| Count occurrences | `obj[k] = (obj[k] ?? 0) + 1` | `*map.entry(k).or_insert(0) += 1` |
| Unique values | `Set` | `HashSet<T>` |

> 📌 **See also**: [Ch. 6 — Enums and Pattern Matching](ch06-enums-and-pattern-matching.md) covers `Option` and `match`,
> [Ch. 7 — Ownership and Borrowing](ch07-ownership-and-borrowing.md) explains moves and references, and [Ch. 12 — Closures and Iterators](ch12-closures-and-iterators.md) shows what else `iter()` can do.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Shopping cart</strong> (click to expand)</summary>

**Challenge**: Model a shopping cart, compute its total and find an item by its id.

1. Define a `CartItem` struct with `id: u32`, `name: String`, `price: f64` and `quantity: u32`.
2. Give it a method `line_total(&self) -> f64` that returns the price times the quantity.
3. Write `fn cart_total(items: &[CartItem]) -> f64` that adds up the line totals.
4. Write `fn find_item(items: &[CartItem], id: u32) -> Option<&CartItem>` that returns the item with
   that id, or `None` when there is none.
5. In `main`, print the total with two decimals, then look up the ids `2` and `9` and print either the
   item's name or `no item with that id`.

<details>
<summary>🔑 Solution</summary>

```rust
struct CartItem {
    id: u32,
    name: String,
    price: f64,
    quantity: u32,
}

impl CartItem {
    fn line_total(&self) -> f64 {
        self.price * self.quantity as f64
    }
}

fn cart_total(items: &[CartItem]) -> f64 {
    let mut total = 0.0;
    for item in items {
        total += item.line_total();
    }
    total
}

fn find_item(items: &[CartItem], id: u32) -> Option<&CartItem> {
    for item in items {
        if item.id == id {
            return Some(item);
        }
    }
    None
}

fn main() {
    let cart = vec![
        CartItem { id: 1, name: String::from("apple"), price: 0.5, quantity: 3 },
        CartItem { id: 2, name: String::from("bread"), price: 2.25, quantity: 1 },
    ];
    println!("{:.2}", cart_total(&cart));   // 3.75
    for id in [2, 9] {
        if let Some(item) = find_item(&cart, id) {
            println!("{id}: {}", item.name);            // 2: bread
        } else {
            println!("{id}: no item with that id");     // 9: no item with that id
        }
    }
}
```

**Key takeaway**: a struct holds the data, an `impl` block holds what the data can do, and a function
that takes `&[CartItem]` works on the whole `Vec` without taking it. `find_item` returns what
`HashMap::get` returns: an `Option` with a reference to an item that stays in the cart.

</details>
</details>

***
