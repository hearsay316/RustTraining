## Data Structures and Collections

> **What you'll learn:** group values in tuples, arrays and slices, model a record with a `struct` and
> its methods in an `impl` block, and use `Vec<T>`, `HashMap<K, V>` and `HashSet<T>` for lists, maps and sets.
>
> **Difficulty:** 🟢 Beginner

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Data structure**: a way of organizing several values together. A row of values, a value with a name attached, a lookup by name — each is a different data structure.
> - **Collection**: a container that holds many values. A shopping list and a phone book are both collections in a program. That is the word in the chapter title.
> - **Object**: the most common container in JavaScript; it holds pairs of "name: value". This chapter uses it for comparison.
> - **Array**: a container that lines values up in a row and finds them by number. The number is called the index, and counting starts at 0.
> - **Tuple**: the Rust way of tying a fixed number of values together in order.
> - **Slice**: the Rust way of "borrowing just one stretch". It copies nothing; it points straight at a run of consecutive elements of an array.
> - **Record**: one piece of data with several named fields, such as a user's id, name and email address.
> - **Struct**: the Rust way of defining a record. You write the field names and types once, and they cannot change afterwards.
> - **Method**: a function that belongs to a type and is called with a dot: `value.method()`.
> - **`impl` block**: the place where you write the methods of a type.
> - **`Vec<T>`**: Rust's growable list. The `T` in the angle brackets is an empty slot; you fill in the element type when you use it.
> - **`HashMap<K, V>`**: Rust's table that looks a value up by key, called a map; this chapter calls it a dictionary. Give a key, look up a value.
> - **`HashSet<T>`**: Rust's `Set`, a container that stores each value once. It is one kind of collection.
> - **Compiler**: the program that translates your code into instructions a computer can run. Rust's compiler is strict: before translating, it checks that the code breaks no rule.

In JavaScript an object or an array covers almost every need: a record, a list, a dictionary, a set of
unique values. Rust has a separate type for each of those jobs, with a fixed shape that the compiler
checks. This chapter takes them one job at a time: the JavaScript way first, then the Rust way.

> **💡 Analogy**
> JavaScript's way is one big school backpack: everything goes into it, and you dig around for whatever you need. It is flexible, but when something ends up in the wrong place you only find out at the moment you reach for it.
> Rust's way is a set of divided storage boxes: a compartment for pencils, one for erasers, one for rulers, and each compartment only takes what it is meant for. Put something in the wrong one and somebody reminds you before you leave the house.
>
> In program terms: the backpack is the object and the array; the compartments are Rust's types, each with a fixed shape; the reminder before you leave is the compiler's checks.

### Tuples and Destructuring

> **📖 Glossary** (terms of this section)
> - **Destructuring**: a way of handing the contents of a container to several variables at once, by position. You write a "shape" on the left of the `=` first, and the value on the right is taken apart to fit that shape.
> - **Pattern**: Rust's name for that "shape". The `(width, height)` in `let (width, height) = pair;` is a pattern.

> **💡 Analogy**
> A tuple is like a small box divided into a fixed number of compartments: how many there are is settled once and for all, each holds one thing, and none of them is labelled. To get something out, you only say "compartment 0, please".
>
> In program terms: the box is the tuple, the compartments are its elements, and `user.0` means "compartment 0". The compartments are numbered from 0.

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

What the Rust code above does: `(1920, 1080)` is a tuple; the values between the parentheses, separated by
commas, are its elements. `let (width, height) = pair;` is destructuring again, written almost exactly as in
JavaScript, and the next line prints `1920x1080`. The second tuple, `user`, holds three things of different
types — an integer, a piece of text and a boolean — so its type is `(i32, &str, bool)`. `user.0` and `user.1`
read the elements by position, so the last line prints `1 Ada`.

A tuple has a fixed number of elements, which may have different types, and they have no names: read
one by position (`user.0`) or unpack the tuple with a pattern. A Rust function that returns several
values returns a tuple.

### Arrays and Slices

> **📖 Glossary** (terms of this section)
> - **Fixed-length array**: an array whose length never changes. Its type is written `[T; N]`, read as "an array of `T`, length `N`": `T` is the element type and `N` the number of elements.
> - **Property**: in JavaScript, something you read after a dot without parentheses, such as an array's `length`. A method needs parentheses, such as `push(…)`.
> - **Reference**: a signpost that says where a thing is stored. It is not the thing itself.
> - **`panic`**: the program stops on the spot with an error message, because it did something that is not allowed, such as reading an index that does not exist.
> - **`Option`**: the Rust type for "the box may hold something, or nothing". When there is something it is `Some(value)`; when there is nothing it is `None`.

> **💡 Analogy**
> An array is like a row of numbered lockers in a corridor: the number of lockers is welded fast, so none can be added and none taken away. A slice is like a note that says "look only at lockers 1 to 3, not including 3". Whoever holds the note can look at what is in those lockers; the lockers stay where they are, and nobody carries the contents off to photocopy them.
>
> In program terms: the lockers are the array and what is inside them are the elements; the note is the slice, and the range written on it is `1..3`. `&numbers[1..3]` is how you write that note.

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

What the Rust code above does: the function `sum` takes a slice, `&[i32]`, and adds up the numbers in it.
`main` starts with an array of three elements, of type `[i32; 3]`. `get(10)` tries index 10, which does not
exist, and gives `None`; the program carries on as usual, and that is the first line printed. Last, `sum` is
called twice: once with the whole array, which adds up to 6, and once with only the part from index 1 up
to, not including, index 3 — the two numbers `1` and `2` — which adds up to 3. So the last line prints `6 3`.

`numbers[0]` works as in JavaScript; `numbers.len()` is a method, not a property. An index that is out
of range never carries on: when the compiler can see it (`numbers[10]` on a three-element array) the
program does not build, and when the index is computed at run time the program **panics** — it stops
with an error message. `get` is the safe way: it returns an **`Option`**, a value that is either
`Some(value)` or `None` — Rust's replacement for `undefined`, covered in Chapter 6.

`&numbers[1..3]` is a **slice**: a reference to the elements from index 1 up to, not including, index
3 — the same bounds as `slice(1, 3)`, but nothing is copied. Its type is `&[i32]`, and an array and a
`Vec` can both be borrowed as one, so a function that takes `&[i32]` works on both — `sum(&scores)` works
for a `Vec<i32>` too.

***

## Structs vs Objects

> **📖 Glossary** (terms of this section)
> - **Object literal**: an object written out directly with curly braces `{ … }`, which hold pairs of "field name: value".
> - **Field**: one "name: value" pair in an object or a struct, such as `name: "Ada"`.
> - **Class**: the JavaScript way of giving objects methods; you can think of it as a blueprint for making objects.
> - **Instance**: one concrete object made from a class.
> - **Static method**: a method called on the class itself, without making an object first.
> - **Spread operator**: `...`. It spreads all the fields of one object out into a new object literal.
> - **Attribute**: in Rust, a note to the compiler written in `#[…]`. It is a different thing from a JavaScript property.

> **💡 Analogy**
> A JavaScript object is like a blank sheet of paper: whatever comes to mind, you write it down — "name: Ada", "role: admin" — and an entry that is already there can be changed at any time.
> A Rust struct is like a pre-printed registration form: the boxes are printed on it, and what each box is called and what may go in it are fixed; every person gets one form, and nobody adds a box of their own. An `impl` block is like the instructions glued to the back of the form: everything this form can do is written there.
>
> In program terms: the blank sheet is the object, the registration form is the `struct`, the boxes are the fields, and the instructions are the methods in the `impl` block.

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

What the Rust code above does: `struct User { … }` declares which boxes this registration form has and what
type each one takes. The type of `email` is `Option<String>`: a user may have no email address, so the field
is `Some(address)` when there is one and `None` when there is not. `impl User { … }` holds the two things it
knows how to do. `greeting` reads its own name and builds a greeting. `guest` has no `self`; its whole job
is to build a guest. In `main`, a `user` is first built as declared, and its greeting is printed:
`Hi, I am Ada`. Then `is_active` is set to `false`, and the next line prints
`1 Some("ada@example.com") false`. Last, `..User::guest()` builds `grace`: the id is 7 and the name is
`Grace`, and the two fields that are not written come from the guest (one of them is in fact moved out, as
explained below). Printing `grace` gives `User { id: 7, name: "Grace", email: None, is_active: true }`.

`#[derive(Debug)]` is an **attribute**, a note to the compiler written in `#[…]`. `derive` means "compiler,
write this for me", and this note makes `User` printable with `{:?}`; without it, `println!("{:?}", grace)`
does not compile: Rust does not know how to print a type you defined. Every `User` has exactly these four
fields with these types: adding one to an existing value (`user.role = …`) is a compile error (`E0609`,
no field `role`), and field names are `snake_case` — `camelCase` warns.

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
list (`#[derive(Debug, Clone)]`) and write `..base.clone()`. `Clone` means "compiler, write a way of
copying the whole of `User` for me"; `base.clone()` uses it to make a fresh copy to build from, and the
base value itself stays in your hands. In the same way, `let other = user;` moves the whole struct, after
which `user` cannot be used — [Ch. 7 — Ownership and Borrowing](ch07-ownership-and-borrowing.md) explains why.

***

## `Vec` vs Array

> **📖 Glossary** (terms of this section)
> - **List**: a run of values in order, each with an index of its own. `Vec<T>` is Rust's growable list.
> - **`vec![…]`**: the way of building a `Vec` from a list of values; the counterpart of a JavaScript array literal `[ … ]`.

> **💡 Analogy**
> A toy train comes in two versions. In one, the carriages are welded together: as many as it left the factory with, no more. That is the fixed-length array. In the other, a carriage can be hooked onto the end at any time and the last one can be unhooked again. That is `Vec`.
>
> In program terms: the carriages are the elements, `push` hooks one on, and `pop` unhooks the last one and takes it away.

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

What the Rust code above does: `vec![…]` builds a `Vec`, and the next steps correspond to the JavaScript
block one for one: `push` adds at the end, `pop` takes away from the end, `insert(1, "pear")` inserts at
index 1, `remove(1)` deletes the element at index 1, and `contains` asks whether an item is there, which
prints `true`. Two things are different. First, `pop` prints `Some("milk")` rather than `milk`: the list
might already be empty, so what comes back is an `Option`. Second, `contains` has to be written
`contains(&"bread")`, with an extra `&`. Reading the missing index 10 with `get` gives `None`. The last two
steps first print the length of the list and a small slice cut from its start (only the first item), which
gives `2 ["apple"]`, and then use a `for` loop to print each item in order: `apple`, then `bread`.

`vec![…]` builds a `Vec` from a list of values, like an array literal. `T` is the type of the elements:
`cart` is a `Vec<&str>`, and a list of owned strings is a `Vec<String>` (there you write
`cart.push(String::from("milk"))`). An empty list is `let mut cart: Vec<String> = Vec::new();` — the
type is written out because there is no element to infer it from. `pop` returns an `Option`, `remove`
the removed element, and `&cart[0..1]` a slice of the `Vec` — like `cart.slice(0, 1)`, without a copy.

Note the difference from the fixed-length array above: there, an out-of-range index written out plainly,
like `numbers[10]`, is an error the compiler reports; here, on a `Vec`, the compiler does not stop the same
code, and the program panics at run time instead. That is why `get` is the safe way to read.

`for item in &cart` loops over the elements without taking them out of the list; `cart.iter()` is the
method behind that loop, and `for item in &mut cart` lets you change each element (Chapter 12 has more).

### More `Vec` Methods: Queues, Concatenation and Reversal

> **📖 Glossary** (terms of this section)
> - **Queue**: a line of things waiting to be dealt with, one after another. A newcomer joins at the back, and whoever's turn it is leaves from the front.
> - **In-place change**: changing the original list itself, rather than making another one.
> - **Copy**: another list made by copying the original. Changing it does not affect the original.

> **💡 Analogy**
> The line in front of a bubble tea shop: a new customer stands at the back of the line, and the customer whose number is called leaves from the front. To merge two lines into one, everybody in the second line has to move to the end of the first.
>
> In program terms: the line is an array or a `Vec`, and the customers are the elements; joining the back is `push`; leaving from the front is called `shift` in JavaScript and written `remove(0)` in Rust; "merging the lines" is `extend` in Rust.

So far this chapter has only used `push`, `pop`, `insert` and `remove` to add and take away elements. A
JavaScript array has a whole set of other methods; a few common ones follow, with their Rust counterparts.

```js
// JavaScript — queueing for bubble tea: the front leaves, newcomers join the back, two lines merge
const queue = ["Ada", "Grace"];
queue.push("Linus");                      // join the back of the line
console.log(queue.shift());               // Ada — the front leaves; everyone else moves up one place
queue.unshift("Alan");                    // jump the queue at the front
console.log(queue, queue.length);         // [ 'Alan', 'Grace', 'Linus' ] 3
const late = ["Mary", "Edsger"];
const everyone = queue.concat(late);      // a new array; queue itself is unchanged
everyone.reverse();                       // reversed in place, no new array
console.log(queue, everyone.join(" -> "));   // [ 'Alan', 'Grace', 'Linus' ] Edsger -> Mary -> Linus -> Grace -> Alan
```

```rust
// Rust — Vec has no shift / unshift: use remove(0) and insert(0, …) instead
fn main() {
    let mut queue = vec!["Ada", "Grace"];
    queue.push("Linus");                        // join the back of the line
    println!("{}", queue.remove(0));            // Ada — the front leaves; panics on an empty list
    queue.insert(0, "Alan");                    // jump the queue at the front
    println!("{:?} {}", queue, queue.len());    // ["Alan", "Grace", "Linus"] 3
    let late = ["Mary", "Edsger"];
    let mut everyone = queue.clone();           // copy it first...
    everyone.extend(late);                      // ...then append the other run; queue itself is unchanged
    everyone.reverse();                         // reversed in place, no new list
    println!("{:?} {}", queue, everyone.join(" -> "));   // ["Alan", "Grace", "Linus"] Edsger -> Mary -> Linus -> Grace -> Alan
}
```

What the Rust code above does: the same as the JavaScript block, and it prints the same output; only a few
methods have other names. `Vec` has no methods called `shift` and `unshift`: `shift()` corresponds to
`remove(0)` and `unshift(x)` to `insert(0, x)`, both used earlier in this chapter. JavaScript's `concat`
returns a new array; Rust's `extend` appends the other run to the list itself, so the code first makes a
copy with `queue.clone()` and then calls `extend` on that copy. `reverse` and `join` have the same names on
both sides and work the same way (Rust's `join` is only for joining text into one string).

A few differences to remember:

- `remove(0)` and `insert(0, …)` both move every element behind the front by one place, which costs more
  the longer the line is. That is fine for occasional use; if a program keeps taking things from the
  front, the standard library has a type made for queues, `VecDeque` (a double-ended queue). Like a `Vec`,
  it holds a run of values, but it can add a value at, and take one away from, either end quickly; the
  method that takes the front value away is `pop_front`. This book does not go into it; knowing that it
  exists is enough.
- `sort()` exists on both sides and both sort in place, but they order numbers differently: JavaScript's
  `sort()` treats numbers as text by default, so `[10, 9, 100].sort()` gives `[ 10, 100, 9 ]`; Rust's
  `sort()` orders by size, so `vec![10, 9, 100]` comes out as `[9, 10, 100]`. Rust's `sort()` works
  directly only on values that can be put in order, such as integers and text; floats (`f64`) cannot be
  sorted with it directly.
- `first()` and `last()` are the counterparts of `a[0]` and `a.at(-1)` (the last element); they return an
  `Option`: an empty list gives `None`, not a panic.

| JavaScript | Rust | Notes |
|---|---|---|
| `a.shift()` / `a.unshift(x)` | `v.remove(0)` / `v.insert(0, x)` | work at the front; the elements behind have to move |
| `a.concat(b)` | `let mut c = a.clone(); c.extend(b);` | `concat` builds a new array; `extend` changes the list itself |
| `a.slice()` / `[...a]` | `a.clone()` | both give a copy |
| `a.reverse()` / `a.sort()` | `a.reverse()` / `a.sort()` | both in place |
| `a.join(", ")` | `a.join(", ")` | joined into one string |
| `a[0]` / `a.at(-1)` | `a.first()` / `a.last()` | Rust gives an `Option<&T>` |
| `a.indexOf(x)` | `a.iter().position(\|y\| *y == x)` | Rust gives an `Option<usize>` (Chapter 12) |

***

## `HashMap` vs Object and `Map`

> **📖 Glossary** (terms of this section)
> - **Key and value**: the name you look things up by is the key; what you find is the value. A "key-value pair" is one pair of "name: content".
> - **Dictionary**: a container that looks values up by key, also called a map. JavaScript uses a plain object or a `Map` for it; Rust uses a `HashMap`.
> - **`Map`**: the dictionary that comes built into JavaScript; its keys may be values of any type.
> - **Hash table**: the method behind `HashMap`. It computes a storage place from the key, so the value is found directly, without a search from one end to the other.
> - **Counter**: a dictionary that records "how many times did each thing appear".
> - **Import**: the statement that brings in something written elsewhere so that you can use it. Rust spells it `use`.

> **💡 Analogy**
> A row of lockers that is not sorted by name. The attendant has a formula: you give a name, the formula says which locker to open, and the attendant walks straight to it without looking locker by locker.
>
> In program terms: the name is the key, what is in the locker is the value, and "computing the place from the name" is what the hash table does. The price is that the lockers are not in the order you filled them: if you want to go through them in the order you put things in, the attendant cannot give you that order.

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

What the Rust code above does: `stock` is a `HashMap`. `insert` can insert a new key or replace an old one;
when it replaces, the old value is returned, so it prints `Some(3)`. `get("plum")` does not find the key
and returns `None`. `if let Some(milk) = stock.get("milk") { … }` reads as: when `stock.get("milk")` returns
`Some(value)`, give the value to `milk` and run the code in the curly braces; when it returns `None`, skip
it. So `milk: 2` is printed. `remove` deletes an entry and returns the deleted value, `Some(1)`. The `for`
loop then prints one line for each of the two entries left in the map, `apple: 0` and `milk: 2`; which of
the two comes first may differ from one run to the next, which is why the comment only says "the order is
not guaranteed". If your output comes the other way round, you did nothing wrong. In the middle, `counts`
counts the words as in the JavaScript block, using `entry`, and `apple` comes out at 2. Last, `tags` is a
`HashSet`. Inserting `"rust"` once more returns `false`, because it is already in there, and the set still
holds two values, so the last line prints `false 2`.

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

`entry(key)` is the **entry API**: it looks the key up once, and the `or_insert(0)` that follows hands
back a reference to the value in the map — the stored one, or the 0 just put there; `*count` is the value
behind it. It is the Rust idiom for "insert or update" and replaces `counts[word] = (counts[word] ?? 0) + 1`.

### `HashSet` vs `Set`

> **💡 Analogy**
> A `Set` and a `HashSet` are like the roster of a class: the same name is written only once, and when somebody calls a name out again, the roster does not grow a line.
>
> In program terms: the names are the values, the roster is the `Set` or the `HashSet`, `add` / `insert` write a name on it, and `has` / `contains` check whether a name is on it.

The last lines of both blocks above show a `Set` and a `HashSet<T>`, a `HashMap` with keys only that
stores each value once: `insert` changes nothing and returns `false` when the value is already there,
and `remove` returns `true` when the value was there. A `Set` keeps insertion order, a `HashSet` has none.

### Common Operations on `Map` and `Set`

> **📖 Glossary** (terms of this section)
> - **Deduplication**: taking the repeats out of a run of values, so that each value is left once.
> - **`contains_key`**: the `HashMap` method that asks "is this key there?" and returns `true` or `false`.
> - **`is_some`**: the `Option` method that returns `true` when the box is `Some` and `false` when it is `None`.

The examples so far used product names as keys. A JavaScript `Map` can also use numbers as keys, and so
can a Rust `HashMap`. Below, ids are the keys, and the operations this chapter has used are set side by
side once more; at the end comes the most common use of a `Set`: deduplication.

```js
// JavaScript — a Map can use numbers as keys; a Set deduplicates
const users = new Map();
users.set(1, "Ada");                         // insert...
users.set(2, "Grace");
users.set(1, "Ada Lovelace");                // ...or update: the same method as insert
console.log(users.get(2), users.get(9));    // Grace undefined — a missing key is no error
console.log(users.has(2), users.size);      // true 2
console.log(users.delete(9));               // false — no such key, so nothing was deleted
for (const [id, name] of users) {           // a Map remembers the order of insertion
  console.log(`${id}: ${name}`);            // 1: Ada Lovelace first, then 2: Grace
}
const votes = ["rust", "js", "rust", "rust", "js"];
const options = new Set(votes);             // deduplicate: each value is left once
console.log(options.size, [...options]);    // 2 [ 'rust', 'js' ] — a Set remembers the order of insertion too
```

```rust
// Rust — a HashMap can use numbers as keys; a HashSet deduplicates
use std::collections::{HashMap, HashSet};

fn main() {
    let mut users = HashMap::new();
    users.insert(1, "Ada");                                 // insert...
    users.insert(2, "Grace");
    println!("{:?}", users.insert(1, "Ada Lovelace"));      // Some("Ada") — ...or update: the old value is returned
    println!("{:?} {:?}", users.get(&2), users.get(&9));    // Some("Grace") None — with a number key, write &number
    println!("{} {}", users.contains_key(&2), users.len()); // true 2
    println!("{}", users.remove(&9).is_some());             // false — no such key, so nothing was deleted
    for (id, name) in &users {                              // each entry once; the order is not guaranteed
        println!("{id}: {name}");                           // the order may differ from one run to the next
    }
    let votes = ["rust", "js", "rust", "rust", "js"];
    let mut options = HashSet::new();                       // deduplicate: each value is left once
    for vote in votes {
        options.insert(vote);
    }
    println!("{} {}", options.len(), options.contains("js"));   // 2 true
}
```

What the Rust code above does: `users` is a `HashMap` with integers as keys and `&str` as values. When
`insert` replaces an old value, the old value is returned, so it prints `Some("Ada")`. `get(&2)` finds id 2
and gives `Some("Grace")`; `get(&9)` gives `None`. `contains_key(&2)` asks "is id 2 there?", `len()` is the
number of entries, and together they print `true 2`. `remove(&9)` does not return `true` / `false` but the
value that was removed: nothing was removed, so it is `None`, and the `.is_some()` after it turns that into
`false`. `for (id, name) in &users` hands out each pair of key and value as a tuple and prints one line for
each, `1: Ada Lovelace` and `2: Grace`; which of the two comes first may differ from one run to the next.
The last lines use a `HashSet` to deduplicate: every vote is inserted, a value that is already there does
not go in again, and two different values are left in the end, so the last line prints `2 true`.

Four things to remember side by side:

- **With a number key, write `&`.** `get`, `remove` and `contains_key` all take a reference to the key:
  when the key is text, a literal such as `"milk"` in `stock.get("milk")` is a reference already, so you
  write it as it is; for a number you add the `&` yourself, as in `get(&2)`.
- **`delete` and `remove` return different things.** JavaScript's `delete` only answers "was it
  deleted?"; Rust's `HashMap::remove` returns the removed value (an `Option`), so to know whether
  anything was deleted you add `.is_some()`. `HashSet::remove`, though, returns `true` / `false` directly.
- **The order of a `HashMap` or a `HashSet` may differ from one run to the next.** A JavaScript `Map`
  and `Set` both remember the order of insertion; these two Rust types do not. So do not print a whole
  `HashMap` or `HashSet` and compare it word for word with the book's output: run it a few times and
  the order will most likely change. For fixed output, look things up from a fixed list (that is what
  the exercises below do).
- **Check the result of a deduplication like this.** For "is this value there?" use `contains`; for
  "how many are there?" use `len()`.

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
TypeScript writes as `Map<string, string[]>`. Both the keys and the values are `String`s, while the
`list` and `item` the loop hands out are borrowed text (`&str`), so each is turned into a `String` with
`String::from(…)` first. `or_default()` is `or_insert` with the type's default value, an empty list for
a `Vec`: the line creates the list for a new key, or pushes to an existing one.

### A `Vec` Inside a Struct

The previous section had a dictionary whose values were lists. More common still is **a struct with one
field that holds a `Vec`**: a class goes with a list of its students, an order with a list of its items.
In JavaScript, that is "an object with an array inside it, and every element of the array is an object
again".

> **💡 Analogy**
> A class registration form. The "class name" box holds just one sentence; the "student list" box has a note glued to it that can be extended for as long as needed, and every new student adds one line to the note. To compute the average of the whole class there is no need to call the students out of the room: you just go down the names on the note and ask them one after another.
>
> In program terms: the registration form is the struct `Classroom`, the box with the note on it is the field `students`, the note is the `Vec<Student>`, and each line on the note is one `Student` struct; "going down the note and asking one after another" is iterating over `self.students`.

```js
// JavaScript — an object with an array inside it, and every element of the array is an object again
const classroom = {
  name: "Grade 9",
  students: [
    { name: "Ada", score: 92 },
    { name: "Grace", score: 85 },
    { name: "Linus", score: 58 },
  ],
};
classroom.students.push({ name: "Alan", score: 71 });   // add an element to the array inside
let total = 0;                                           // let: numbers keep getting added to it below
const passed = [];                                       // an empty array, ready for the names that passed
for (const student of classroom.students) {               // look at each student in turn
  total += student.score;
  if (student.score >= 60) {
    passed.push(student.name);                           // passed: note the name down
  }
}
console.log(classroom.students.length, total / classroom.students.length, passed);
// 4 76.5 [ 'Ada', 'Grace', 'Alan' ]
```

```rust
// Rust — a struct with a Vec inside it, and every element of the Vec is a struct again
struct Student {
    name: String,
    score: u32,
}

struct Classroom {
    name: String,
    students: Vec<Student>,       // one field holds a list; every element of the list is a struct
}

impl Classroom {
    fn new(name: &str) -> Self {
        Classroom { name: String::from(name), students: Vec::new() }   // it starts as an empty classroom
    }

    fn enroll(&mut self, name: &str, score: u32) {     // it adds to the list, so it borrows a mutable reference
        self.students.push(Student { name: String::from(name), score });
    }

    fn average(&self) -> f64 {                         // only reads, so &self
        let mut total = 0;
        for student in &self.students {                // look at each student in turn
            total += student.score;
        }
        total as f64 / self.students.len() as f64      // integer division cuts off the decimals: turn both into f64 first
    }

    fn passed(&self) -> Vec<&str> {                    // only reads: returns a list of names
        let mut names: Vec<&str> = Vec::new();         // the type is written out: it holds borrowed names
        for student in &self.students {
            if student.score >= 60 {
                names.push(&student.name);             // a &String is treated as a &str automatically
            }
        }
        names
    }
}

fn main() {
    let mut classroom = Classroom::new("Grade 9");
    classroom.enroll("Ada", 92);
    classroom.enroll("Grace", 85);
    classroom.enroll("Linus", 58);
    classroom.enroll("Alan", 71);
    println!("{}: {} students, average {}", classroom.name, classroom.students.len(), classroom.average());
    // Grade 9: 4 students, average 76.5
    println!("{:?}", classroom.passed());              // ["Ada", "Grace", "Alan"]
}
```

What the Rust code above does: there are two structs here. `Student` is a record with a name and a score,
and the `students` field of `Classroom` has the type `Vec<Student>`, read as "a list whose every element is
a `Student`". The `impl Classroom` block has three methods. `enroll` adds a student to the list, so its first
parameter is `&mut self`; all it does is `push` a newly built `Student` onto the list `self.students`.
`average` only reads, so it takes `&self`: its loop adds up every student's score and then divides by the
number of students. `passed` only reads too: it starts a new empty list `names`, walks over the students,
uses `push` to add the name of every student who passed, and returns the list. In `main`, an empty
classroom is built first and four students are enrolled one by one. The two lines printed are
`Grade 9: 4 students, average 76.5` and `["Ada", "Grace", "Alan"]`.

A few things to note:

- **You can also work on that field directly in `main`**:
  `classroom.students.push(Student { name: String::from("Alan"), score: 71 });` — exactly the same
  syntax, as long as `classroom` was declared with `let mut`. Wrapping it in a method such as `enroll`
  is for readability, and when the rule changes later there is only one place to change.
- **The loop hands out references to the students.** The `student` in `for student in &self.students`
  points at one student in the list, and reading `student.score` reads that student's field.
- **`names` needs its type written out.** `&student.name` is a `&String`, a reference to that name. With
  `names` declared as `Vec<&str>`, the compiler puts it in as a `&str` — as Chapter 3 said, a `String`
  can be borrowed as a `&str`. Without the type, the compiler makes it a `Vec<&String>`, which does not
  match the return type. The names that come back are **borrowed** from the list: the students are still
  in the classroom, and so are their names. How long those names can be used is governed by the borrowing
  rules of Chapter 7.
- **Integer division cuts off the decimals**, so `average` turns both numbers into `f64` before
  dividing, which gives `76.5`.

### Common Mistakes

Most errors in this chapter come from two things: mixing the two types of text, and trusting a value
that may be missing.

**Mistake 1: putting a `String` into a `Vec<&str>`.**

Following this chapter's examples, it is easy to write a program like this one: the list is built from
literals first, and later a ready-made `String` has to go into it.

```rust,ignore
// Rust — ❌ the list holds &str, but a String is pushed into it
fn main() {
    let mut names = vec!["Ada", "Grace"];       // the type is Vec<&str>: it holds borrowed text
    let guest = String::from("guest");          // guest is a String: it owns its text
    names.push(guest);                          // the types do not match
    println!("{:?}", names);
}
```

```text
error[E0308]: mismatched types
   --> src/main.rs:5:16
    |
  5 |     names.push(guest);                          // the types do not match
    |           ---- ^^^^^ expected `&str`, found `String`
    |           |
    |           arguments to this method are incorrect
    |
help: consider borrowing here
    |
  5 |     names.push(&guest);                          // the types do not match
    |                +
```

Look only at the arrows: `----` marks `push`, `^^^^` points at `guest`, and the words after them are the
reason — expected `&str`, found `String`: the list wants a `&str` and was given a `String`. Both items in
`vec!["Ada", "Grace"]` are string literals, so the list has the type `Vec<&str>`, and a `Vec` holds only
one type. `guest` is a `String`, another type, so it does not fit. (On your own screen there is one more
part in the middle, a `note: method defined here`: the compiler has also dug up the definition of `push`,
which lives in the source of the standard library. You can ignore that part for now; it is also because
that part contains line numbers with three digits that the line-number column above is wider than in
other error messages.)

There are two fixes, depending on what you want. If the list was meant to hold strings that own their
text, build it from `String`s from the start:

```rust
// Rust — ✅ the list holds String from the start
fn main() {
    let mut names = vec![String::from("Ada"), String::from("Grace")];   // the type is Vec<String>
    let guest = String::from("guest");
    names.push(guest);                            // a String goes into a Vec<String>: exactly right (guest moves into the list)
    println!("{names:?}");                        // ["Ada", "Grace", "guest"]
}
```

The fix the compiler offers under `help` is `names.push(&guest)`: borrow `guest` and put the reference
in. That compiles too; the price is that this item of the list points at the text inside `guest`, so
`guest` has to stay where it is and can no longer be moved (Chapter 7 covers these rules). It works the
same way in the other direction: a literal `"milk"` cannot go straight into a `Vec<String>`; write
`String::from("milk")` or `"milk".to_string()`.

**Mistake 2: calling `unwrap` on a value that may be missing.**

`unwrap()` is quick to write, but when the box is empty the program stops on the spot. This program is
meant to print the stock of three products, and `plum` is not in the table at all:

```rust,ignore
// Rust — ❌ unwrap on a value that may be missing
use std::collections::HashMap;

fn main() {
    let mut stock = HashMap::from([("apple", 3)]);
    stock.insert("milk", 2);
    for item in ["apple", "milk", "plum"] {
        println!("{item}: {}", stock.get(item).unwrap());   // the round that looks up plum...
    }
    println!("done");                                       // ...never reaches this line
}
```

This time there is no compile error: the compiler cannot stop `unwrap()`, which is your own written
promise that "there is something". The trouble only starts when the program runs:

```text
apple: 3
milk: 2

thread 'main' (6192) panicked at src/main.rs:8:48:
called `Option::unwrap()` on a `None` value
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

Look only at the line under `panicked at`: `Option::unwrap()` on a `None` value — `unwrap` was called
on an empty box. The first two products print fine; when the loop gets to `plum`, `get` returns `None`
and `unwrap()` makes the program **panic**: the last line, `done`, is never printed. Three things in
this output may not match yours, and none of them means you made a mistake. The line and column numbers
follow your code. The number in brackets after `'main'` is the thread id (threads themselves are
explained in Chapter 13) and it is different in every run; some Rust versions print neither the brackets
nor the number. On Windows, the slashes in the file path are backslashes: `src\main.rs`. The last line,
the `note`, is a hint that tells you how to make the program also print the chain of calls that led
here; you can ignore it for now as well.

Whenever a key may be missing, write out both cases:

```rust
// Rust — ✅ both cases written out: print the count when it is there, say so when it is not
use std::collections::HashMap;

fn main() {
    let stock = HashMap::from([("apple", 3), ("milk", 2)]);
    for item in ["apple", "milk", "plum"] {
        if let Some(count) = stock.get(item) {
            println!("{item}: {count}");          // apple: 3, then milk: 2
        } else {
            println!("{item}: out of stock");     // plum: out of stock
        }
    }
    println!("done");                             // done — this line is reached
}
```

The same goes for the index syntax `stock["plum"]`, for `pop().unwrap()` on an empty list and for an
out-of-range `cart[10]`: all of them end in a panic. Keep `unwrap()` for places where an earlier check
has made sure the value cannot be missing.

### Going Deeper: `entry` Looks Up Once

> **📖 Glossary** (terms of this section)
> - **`get_mut`**: a `HashMap` method. It is like `get`, but it returns a reference that can be used to change the value.
> - **Mutable reference (`&mut`)**: a reference that borrows something in order to change it. Only one holder at a time. Chapter 7 has the details.
> - **Closure**: a small function written on the spot, such as `|n| *n *= 10`. Chapter 12 has the details.

Earlier in this chapter `entry` was used once, to count how often each word appeared. This section looks
at it closely.

> **💡 Analogy**
> You are at the front desk of a library and want "add one to the number of books Ada has borrowed". The clumsy way is to make two trips: first you ask "is there a file for Ada?", the clerk goes to the filing cabinet, looks, and comes back with an answer; then, whether it is a matter of changing the old file or making a new one, the clerk has to go back once more. The smart way is to say the whole request at once: "Add one to the number of books Ada has borrowed, and make a file first if there is none." The clerk makes one trip: if there is a file, they bring it; if there is none, they make one on the spot; either way, they hand you the file and let you write on it yourself.
>
> In program terms: the filing cabinet is the `HashMap`, and one trip by the clerk is one lookup; the request said all at once is `entry(word)`; the file handed to you at the end is the mutable reference that the whole expression returns.

First, the clumsy way.

```rust
// Rust — without entry: look up once, then change or insert; the key is written three times
use std::collections::HashMap;

fn main() {
    let mut counts: HashMap<&str, i32> = HashMap::new();
    for word in ["apple", "pear", "apple"] {
        if counts.contains_key(word) {            // first trip: look the word up in the map
            *counts.get_mut(word).unwrap() += 1;  // second trip: look it up again, take out the value and change it
        } else {
            counts.insert(word, 1);               // new key: put in 1
        }
    }
    println!("{} {}", counts["apple"], counts["pear"]);   // 2 1
}
```

What the Rust code above does: for every word the program first asks `contains_key` whether the map has it.
If it does, `get_mut` looks it up a second time and adds 1 to the number; if not, `insert` puts it into the
map with a count of 1. In the end `apple` has a count of 2 and `pear` a count of 1, so the last line prints
`2 1`. The `unwrap()` here cannot go wrong: the line above just checked, so the key is certain to be there.
But `word` is written three times in these lines, and the map is searched twice. That does no harm in a
short program; with more conditions and more key names it is easy to copy one of these lines wrong.

Now the same thing with `entry`:

```rust
// Rust — entry: one lookup; hands back a mutable reference to the value whether the key is there or not
use std::collections::HashMap;

fn main() {
    let mut counts: HashMap<&str, i32> = HashMap::new();
    for word in ["apple", "pear", "apple"] {
        *counts.entry(word).or_insert(0) += 1;    // missing: put in 0 first. Then add 1 in either case
    }
    // and_modify comes before or_insert: change the value when the key exists, put in a new one only when it does not
    counts.entry("apple").and_modify(|n| *n *= 10).or_insert(1);   // was 2: now 20
    counts.entry("plum").and_modify(|n| *n *= 10).or_insert(1);    // was missing: 1 is put in
    println!("{} {} {}", counts["apple"], counts["pear"], counts["plum"]);   // 20 1 1
    // or_insert_with: build the default value only when the key is missing
    let mut lists: HashMap<u32, Vec<&str>> = HashMap::new();
    for (list, item) in [(1, "apple"), (2, "milk"), (1, "pear")] {
        lists.entry(list).or_insert_with(Vec::new).push(item);     // in the round where the key is already there, no empty list is built
    }
    println!("{:?} {:?}", lists[&1], lists[&2]);   // ["apple", "pear"] ["milk"]
}
```

What the Rust code above does: `counts.entry(word).or_insert(0)` does in one statement what the five lines
of the `if` / `else` above did, and the map is looked up only once. What `entry` hands back is a little
special: it has already picked out a place for you — whether or not the key was there — `or_insert(0)` then
makes sure a number is certainly there (the old one, or a 0 just put in), and finally you borrow the number
so that you can change it, which is why `*… += 1` can be written directly. The two lines in the middle are
another common combination: `and_modify(|n| *n *= 10).or_insert(1)` reads as "when the key exists, multiply
its value by 10; when it does not, put in 1". The `n` between the vertical bars is the argument that small
function receives: a reference to the number, so `*n` is needed to reach the number itself. `apple` was 2
and becomes 20; `plum` was missing and gets 1, so the line prints `20 1 1`. The last lines use
`or_insert_with(Vec::new)`: `Vec::new` is the function that "builds an empty list", and handed to
`or_insert_with` it is called only when the key is missing. The two lists that come out are
`["apple", "pear"]` and `["milk"]`, and that is what the last line prints.

How to choose between them:

- `or_insert(value)`: the default is a small value that is ready at hand, such as `0`.
- `or_default()`: the default is the type's own default value (0 for numbers, an empty list for a `Vec`).
- `or_insert_with(function)`: the default takes some work to build, such as a new empty list. What goes
  in the brackets is a function that builds the default; it is called only when the key is **missing**,
  and when the key is already there it does nothing.
- `and_modify(…).or_insert(…)`: use it when an existing value is to be changed and a missing one is to
  be created, and the two call for different things.

What happens behind the scenes: the value `entry(word)` hands back is in fact a value of an enum (enums
are explained in Chapter 6) with only two cases — "this key is already taken" and "this key is still
free" — and it already holds on to the position it found. What `or_insert` and the other methods do is
look at which case it is: taken, and you borrow the value that is there; free, and a value is put in
first, which you then borrow. So from `entry` to the moment you have the reference, the map is looked up
only once.

When not to use it: to read a value without changing it, use `get`; to overwrite whether or not it was
there, use `insert`; to delete an entry, use `remove`. One more case to watch: `entry(key)` wants the
key itself, not a reference to the key. When the key type is `String`, you have to build that `String`
before you can hand it over, even if the lookup then shows that the key was there all along, in which
case the one you built was built for nothing. The `String::from(list)` in the loop of the "Nested
Collections" section is doing exactly this.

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
> [Ch. 7 — Ownership and Borrowing](ch07-ownership-and-borrowing.md) explains moves and references,
> [Ch. 7.2 — Lifetimes Deep Dive](ch07-2-lifetimes-deep-dive.md) covers the lifetimes you write when a function returns
> a borrowed value, and [Ch. 12 — Closures and Iterators](ch12-closures-and-iterators.md) shows what else `iter()` can do.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Shopping Cart</strong> (click to expand)</summary>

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
        self.price * self.quantity as f64      // line total = price × quantity; as f64 turns the integer into a float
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
            return Some(item);         // found: return a reference to this item
        }
    }
    None                               // looked at everything: not there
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

<details>
<summary><strong>🏋️ Exercise: Count the Votes</strong> (click to expand)</summary>

**Challenge**: The class votes for a class president. The vote record has repeated names. Use a `HashMap`
to count how many votes each person got, then find the person with the most votes.

The vote record is an array in which every element is the name written on one ballot:

```rust
let votes = ["Ada", "Grace", "Ada", "Linus", "Grace", "Ada"];
```

1. Build an empty `HashMap<&str, u32>` and use this chapter's `entry` to count how often each name occurs.
2. Print the three vote counts in a fixed order: `Ada: 3` first, then `Grace: 2` and `Linus: 1`. Do not
   loop over the map itself to print them; think about why.
3. Print how many people got votes at all: `3 candidates`.
4. Write `fn winner(counts: &HashMap<&str, u32>) -> Option<(String, u32)>` that returns the name and the
   vote count of the person with the most votes, or `None` when the map is empty. Assume there is only
   one person with the most votes. The name has the type `String`, not `&str`: the function returns a
   copy of the name and borrows nothing from the map; the reason is in the key takeaway after the
   solution. In `main`, print `Ada wins with 3 votes`, then call the function once more on an empty map
   and print `None`.

<details>
<summary>🔑 Solution</summary>

```rust
use std::collections::HashMap;

// Return the person with the most votes: (name, votes). Return None when the map is empty
fn winner(counts: &HashMap<&str, u32>) -> Option<(String, u32)> {
    let mut best_name: Option<String> = None;    // no person seen yet
    let mut best_count = 0;
    for (name, count) in counts {
        let count = *count;                      // count is a reference to the number: *count is the number
        if count > best_count {
            best_name = Some(name.to_string());  // keep a copy of the name
            best_count = count;
        }
    }
    if let Some(name) = best_name {              // somebody got votes...
        Some((name, best_count))                 // ...so return the name and the count together
    } else {
        None                                     // not a single vote
    }
}

fn main() {
    let votes = ["Ada", "Grace", "Ada", "Linus", "Grace", "Ada"];
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for vote in votes {
        *counts.entry(vote).or_insert(0) += 1;   // 1. count with entry
    }
    for name in ["Ada", "Grace", "Linus"] {      // 2. print in a fixed order; do not depend on the map's order
        println!("{name}: {}", counts[name]);    // Ada: 3, then Grace: 2 and Linus: 1
    }
    println!("{} candidates", counts.len());     // 3 candidates
    if let Some((name, count)) = winner(&counts) {   // 4. the person with the most votes
        println!("{name} wins with {count} votes");  // Ada wins with 3 votes
    }
    let empty: HashMap<&str, u32> = HashMap::new();
    println!("{:?}", winner(&empty));            // None
}
```

Run it: it prints the three vote counts, then `3 candidates`, `Ada wins with 3 votes` and `None`.

**Key takeaway**: `entry(…).or_insert(0)` is the standard way to count things in Rust. A `HashMap`
guarantees no order, so for steady output you look names up in the map from a fixed list, instead of
looping over the map itself. The name `winner` returns is a copy (a `String`); the function does not
return the map's key itself, borrowed (as a `&str`). The type of `counts` has two layers of borrowing:
the map is borrowed, and the keys inside it are borrowed too. When you return a borrowed name, the
compiler does not know which layer it belongs to and asks you to write it down in the function
signature; that is called a lifetime, and it has to wait for Chapter 7.2. Making a copy needs none of
that, and the result does not depend on the map in the caller's hands either.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Find by a Condition in a List</strong> (click to expand)</summary>

**Challenge**: The list of players in a tournament is a `Vec<Player>`. Write two functions: one returns
the names of all the qualified players, the other returns the champion.

The player struct (`Debug` lets it be printed with `{:?}`):

```rust
#[derive(Debug)]
struct Player {
    name: String,
    points: u32,
}
```

1. Write `fn qualified(players: &[Player]) -> Vec<&str>` that returns, in the order of the list, the
   names of every player with at least 60 points, or an empty `Vec` when there is none. Hint: start with
   `let mut names: Vec<&str> = Vec::new();`, then use a `for` loop and `push`.
2. Write `fn champion(players: &[Player]) -> Option<&Player>` that returns the player with the most
   points. When points are equal, the one earlier in the list is the champion; for an empty list it
   returns `None`. Hint: remember "the index of the player with the most points so far" and take that
   player out with `get` at the end.
3. In `main`, build a list of four players, print the names of the qualified ones, then print the
   champion's name and points. Then call both functions on an empty list and print `[]` and `None`.

<details>
<summary>🔑 Solution</summary>

```rust
#[derive(Debug)]                                 // Debug: lets a player be printed with {:?}
struct Player {
    name: String,
    points: u32,
}

fn qualified(players: &[Player]) -> Vec<&str> {
    let mut names: Vec<&str> = Vec::new();       // the type is written out: it holds borrowed names
    for player in players {
        if player.points >= 60 {
            names.push(&player.name);            // a &String is treated as a &str automatically
        }
    }
    names
}

fn champion(players: &[Player]) -> Option<&Player> {
    let mut best = 0;                            // the index of the player with the most points so far
    for i in 1..players.len() {                  // start at index 1 and compare each one with best
        if players[i].points > players[best].points {
            best = i;                            // a stronger one is found: switch
        }
    }
    players.get(best)                            // empty list: get(0) returns None
}

fn main() {
    let players = vec![
        Player { name: String::from("Ada"), points: 72 },
        Player { name: String::from("Grace"), points: 45 },
        Player { name: String::from("Linus"), points: 90 },
        Player { name: String::from("Alan"), points: 61 },
    ];
    println!("{:?}", qualified(&players));       // ["Ada", "Linus", "Alan"]
    if let Some(champ) = champion(&players) {
        println!("{} is the champion with {} points", champ.name, champ.points);
        // Linus is the champion with 90 points
    }
    let empty: Vec<Player> = Vec::new();
    println!("{:?} {:?}", qualified(&empty), champion(&empty));   // [] None
}
```

Run it: it prints `["Ada", "Linus", "Alan"]`, `Linus is the champion with 90 points` and `[] None`, in
that order.

**Key takeaway**: the `Vec<&str>` and the `Option<&Player>` that come back both hold references to the
players in the list; the list itself is not taken away and stays with the caller. Each of the two
functions has only one borrowed parameter, so a returned reference can only come from it and nothing
needs to be spelled out (Chapter 7.2 covers that rule). `champion` ends with `get` instead of indexing,
so an empty list naturally gives `None`, with no panic.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Check Out with a Price List</strong> (click to expand)</summary>

**Challenge**: The price list of a supermarket is a `HashMap<&str, i32>` (prices in cents), and a
customer's shopping list is a `Vec<&str>`. Compute the total, and do not silently skip the products that
are not on the price list.

1. Write `fn checkout(prices: &HashMap<&str, i32>, cart: &[&str]) -> (i32, Vec<String>)`: loop over the
   shopping list with a `for` loop and add up the price of each product; for a product that is not on
   the price list, put its name into a `Vec<String>`. Finally return the total and that "list of missing
   items" together, as a tuple.
2. In `main`, build a price list with three products (`apple` 150, `bread` 400, `milk` 300) and a
   shopping list of four items, where `plum` is not on the price list. Catch the two results separately
   with destructuring.
3. Print the total in dollars, with two decimals (hint: `total as f64 / 100.0`), then print the missing
   products.

<details>
<summary>🔑 Solution</summary>

```rust
use std::collections::HashMap;

// Return (total, the products that are not on the price list)
fn checkout(prices: &HashMap<&str, i32>, cart: &[&str]) -> (i32, Vec<String>) {
    let mut total = 0;
    let mut missing: Vec<String> = Vec::new();   // holds copies of the names: borrows nothing
    for item in cart {
        if let Some(price) = prices.get(item) {  // on the price list: add its price
            total += *price;                     // price is a reference to the number: *price is the number
        } else {
            missing.push(item.to_string());      // not there: note down this item's name
        }
    }
    (total, missing)                             // return two values at once with a tuple
}

fn main() {
    let prices = HashMap::from([("apple", 150), ("bread", 400), ("milk", 300)]);
    let cart = vec!["apple", "plum", "milk", "bread"];
    let (total, missing) = checkout(&prices, &cart);        // catch the two results separately with destructuring
    println!("total: {:.2} dollars", total as f64 / 100.0);    // total: 8.50 dollars
    println!("not in the price list: {:?}", missing);       // not in the price list: ["plum"]
}
```

Run it: it prints `total: 8.50 dollars` and `not in the price list: ["plum"]`, in that order.

**Key takeaway**: `get` returns an `Option`, so "not found" becomes an ordinary case you can handle,
rather than a panic. When a function has to return two things, pack them into a tuple and let the caller
catch them separately with destructuring. `missing` holds copies of the names (`String`), not borrowed
`&str`s. `checkout` has two borrowed parameters: if the returned names were borrowed, the compiler could
not tell whether they belong to `prices` or to `cart`, and would ask you to spell out the lifetime
(that has to wait for Chapter 7.2). With copies there is no such tie, and once the caller has the result
the shopping list may be gone or still there: either is fine.

</details>
</details>

***
