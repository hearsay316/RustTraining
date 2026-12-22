## Ownership and Borrowing

> **What you'll learn:** why `let other = cart` makes `cart` unusable (JavaScript copies the reference instead),
> the three ownership rules, `Copy` types versus `Move` types, lending a value with `&` and `&mut`,
> the two borrowing rules, slices, and how ownership replaces garbage collection.
>
> **Difficulty:** 🟡 Intermediate

This is the chapter where Rust stops looking like a stricter JavaScript. Everything here is about one
question: who owns a value, and who is allowed to touch it? JavaScript almost never makes you ask that
question because its engine cleans up behind you. Rust has no engine doing that, so the rules are
explicit — and the compiler checks them before your program ever runs.

### JavaScript's Model: Shared References

In JavaScript, an object or an array lives somewhere in memory and every variable holds a reference to it.
Assigning a variable copies the reference, never the thing itself.

```js
// JavaScript — objects and arrays are shared by reference
const cart = ["apple", "bread"];
const other = cart;            // copies the reference, not the array
other.push("milk");
console.log(cart);              // ["apple", "bread", "milk"] — the same array

function take(items) {
  items.push("pear");           // the caller's array changes
}
take(cart);
console.log(cart.length);       // 4
```

Nothing is ever "used up". Any number of variables can point at the same object and all of them may
change it. When the last reference disappears, the garbage collector reclaims the memory.

```js
// JavaScript — copying is explicit
const cart = ["apple", "bread"];
const copy = [...cart];         // a new array with the same items
copy.push("milk");
console.log(cart.length);        // 2 — unchanged
```

### Rust's Model: One Owner

In Rust, every value has exactly one owner at a time: the variable that holds it. Assigning the
variable to another one hands the value over. This is called a **move**.

```rust
// Rust — a value has exactly one owner
fn main() {
    let cart = vec!["apple", "bread"];
    let other = cart;             // the Vec is MOVED: `other` owns it now
    // println!("{:?}", cart);    // ❌ error[E0382]: borrow of moved value: `cart`
    println!("{:?}", other);      // ["apple", "bread"]
}
```

Nothing was copied. The same memory is now owned by `other`, and the compiler refuses any further use
of `cart`, because allowing two owners would bring back the shared-mutation problem you just saw in
JavaScript. If you do want an independent copy, ask for one.

```rust
// Rust — clone() makes an independent copy
fn main() {
    let cart = vec![String::from("apple"), String::from("bread")];
    let copy = cart.clone();       // a new Vec with equal contents
    println!("{} {}", cart.len(), copy.len());   // 2 2 — both are still usable
}
```

### The Three Ownership Rules

1. Each value in Rust has a single owner.
2. When the owner goes out of scope, the value is dropped (its memory is freed).
3. Assignment, passing a function argument and returning a value all move ownership.

Moving into a function works exactly like moving into a variable:

```rust
// Rust — passing a value moves it
fn take(items: Vec<String>) {
    println!("took {} items", items.len());
}   // `items` is dropped here: the Vec is freed

fn main() {
    let names = vec![String::from("Ada"), String::from("Grace")];
    take(names);                  // the Vec moves into `take`
    // take(names);               // ❌ error[E0382]: use of moved value: `names`
}
```

### Copy Types: The Exceptions

Small values that are nothing but bytes — integers, floats, booleans, characters — are copied instead
of moved, because copying them is as cheap as copying a reference.

```rust
// Rust — integers are Copy
fn main() {
    let count = 3;
    let also_count = count;       // i32 is Copy: both variables hold a 3
    println!("{count} {also_count}");   // 3 3

    let point = (1.5, 2.5);       // a tuple of Copy values is Copy too
    let same = point;
    println!("{point:?} {same:?}");     // (1.5, 2.5) (1.5, 2.5)
}
```

`String`, `Vec`, `HashMap` and your own structs are **not** `Copy`: they own memory on the heap, so
they are moved. The rule of thumb: if a type manages memory of its own, assigning it moves it.

***

## Borrowing

Moving a value every time a function needs to look at it would be exhausting: the caller would lose the
value. The way out is **lending** it instead — taking a **reference**.

### References: Lending a Value

A reference is written with `&`. The function that receives it does not own the value; it may only
use it for as long as the owner lets it.

```rust
// Rust — & lends a value; the owner keeps it
fn total_length(names: &[String]) -> usize {
    let mut total = 0;
    for name in names {
        total += name.len();
    }
    total
}

fn main() {
    let names = vec![String::from("Ada"), String::from("Grace")];
    let total = total_length(&names);      // lend the Vec
    println!("{total} {}", names.len());   // 8 2 — `names` is still ours
}
```

`&[String]` is a reference to a slice — a view of the whole list — and `&names` lends the whole `Vec`
as such a view. The function cannot take ownership, so the caller still has the list afterwards.

### The Borrowing Rules

Two rules, both checked at compile time:

- At any time you may have **any number of shared references** (`&T`) **or exactly one mutable
  reference** (`&mut T`), never both.
- A reference may never outlive the value it points to.

The first rule is the fix for shared mutation. While someone is reading through a reference, nobody
else may change the value under them.

```rust
// Rust — shared references exclude a mutable one
fn main() {
    let mut scores = vec![10, 20, 30];

    let first = &scores[0];       // shared borrow
    let second = &scores[1];      // another shared borrow: fine
    // let last = &mut scores[2]; // ❌ error[E0502]: cannot borrow `scores` as mutable, because it is also borrowed as immutable
    println!("{first} {second}"); // 10 20 — both shared borrows end with their last use

    let last = &mut scores[2];    // ✅ nothing else borrows `scores` now
    *last += 5;
    println!("{last}");           // 35
}
```

The `*` in `*last += 5` means "the value behind the reference". You need it to change the value
through a reference; the next line reads it for printing without `*`.

A borrow ends at its **last use**, not at the end of the block. That is why the code above is fine:
`first` and `second` are used for the last time in the `println!`, and the mutable borrow comes after.

The same rule appears in its most famous form when you hold a reference into a `Vec` and then try to
grow the `Vec`, which may have to move its elements to new memory:

```rust
// Rust — a reference into a Vec blocks a push
fn main() {
    let mut numbers = vec![1, 2, 3];
    let first = &numbers[0];
    // numbers.push(4);           // ❌ error[E0502]: cannot borrow `numbers` as mutable because it is also borrowed as immutable
    println!("{first}");          // 1
    numbers.push(4);              // ✅ `first` is no longer used
    println!("{:?}", numbers);    // [1, 2, 3, 4]
}
```

In JavaScript the equivalent is allowed, and nothing goes wrong: the engine keeps every reference
valid when it moves the elements. Without a garbage collector this is how a program ends up with a
pointer to memory that was just freed — the kind of error this rule rules out before the program runs.

### Mutable References

A function that should change its argument takes `&mut`. There is still only one owner; the function
is allowed to write through its loan for a while.

```rust
// Rust — &mut lends a value for writing
fn add_item(cart: &mut Vec<String>, item: &str) {
    cart.push(item.to_string());
}

fn main() {
    let mut cart = vec![String::from("apple")];
    add_item(&mut cart, "bread");
    add_item(&mut cart, "milk");
    println!("{:?}", cart);       // ["apple", "bread", "milk"]
}
```

`let mut` on the owner is required: lending something for writing makes no sense if the owner promised
not to change it.

### Slices: Borrowing Part of a Collection

JavaScript's `slice()` copies part of an array into a new array. A Rust slice borrows a stretch of
elements without copying anything.

```js
// JavaScript — slice() returns a new array
const numbers = [10, 20, 30, 40];
const part = numbers.slice(1, 3);   // [20, 30]
console.log(part.length);            // 2
```

```rust
// Rust — a slice is a borrowed view: no copy
fn sum(slice: &[i32]) -> i32 {
    let mut total = 0;
    for n in slice {
        total += n;
    }
    total
}

fn main() {
    let numbers = [10, 20, 30, 40];
    println!("{}", sum(&numbers));          // 100 — the whole array
    println!("{}", sum(&numbers[1..3]));   // 50 — the elements at indexes 1 and 2
    let v = vec![5, 6];
    println!("{}", sum(&v));                // 11 — a Vec can be lent as a slice too
}
```

A function that takes `&[T]` accepts an array and a `Vec` alike, which makes slices the preferred
parameter type for "a sequence of values" — the same job `Array.from()` or rest parameters do in
JavaScript, without any allocation.

***

## Memory Management: Garbage Collection vs Ownership

JavaScript's engine watches every object and frees it once nothing references it. You never think about
it, and you also never know exactly when it happens — a garbage-collection pause can hit in the middle
of an animation frame.

```js
// JavaScript — the engine frees memory nobody references
function load() {
  const big = new Array(1_000_000).fill(0);
  return big.length;
}
console.log(load());   // the array becomes garbage once `load` returns
```

Rust frees a value at the moment its owner goes out of scope. There is no pause to wait for, and
nothing to keep alive by accident.

```rust
// Rust — the owner's scope decides when memory is freed
struct TempFile {
    name: String,
}

impl Drop for TempFile {
    fn drop(&mut self) {
        println!("closing {}", self.name);   // runs when the owner goes out of scope
    }
}

fn main() {
    let file = TempFile { name: String::from("notes.txt") };
    println!("using {}", file.name);
}   // `file` is dropped here: `drop` runs, then the memory is freed
```

`Drop` is a trait with one method that Rust calls for you. It replaces the `finally` block you write in
JavaScript to close a file or a database connection: the cleanup happens exactly when the owner
disappears, and it cannot be forgotten.

```js
// JavaScript — closing resources is manual
const file = openFile("notes.txt");
try {
  console.log(file.read());
} finally {
  file.close();   // you must remember this
}
```

### Reading Borrow-Checker Errors

Two errors cover most of what you will meet in your first week. `E0382` — using a value after it was
moved — means you have to lend it (`&`) or copy it (`.clone()`). `E0502` — two ways of borrowing at
once — means you are still holding a reference you no longer need.

```text
error[E0382]: borrow of moved value: `cart`
 --> src/main.rs:5:22
  |
3 |     let cart = vec!["apple", "bread"];
  |         ---- move occurs because `cart` has type `Vec<&str>`, which does not implement the `Copy` trait
4 |     let other = cart;
  |                ---- value moved here
5 |     println!("{:?}", cart);
  |                      ^^^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
4 |     let other = cart.clone();
  |                    ++++++++
```

Read the arrows, not the whole message: they point at the move and at the use after it.

### Quick Reference: Ownership in JavaScript and Rust

| Action | JavaScript | Rust |
|---|---|---|
| `let b = a` with an array or object | copies the reference; both usable | moves; `a` becomes unusable |
| `let b = a` with a number or boolean | copies the value | copies the value (`Copy`) |
| Pass an array to a function | reference is copied | moved, or lent with `&` / `&mut` |
| Make an independent copy | `[...a]`, `structuredClone(a)` | `a.clone()` |
| Change an argument inside a function | always possible | only with `&mut` |
| Part of an array | `a.slice(1, 3)` (a copy) | `&a[1..3]` (a borrow) |
| Free memory | garbage collector | the owner going out of scope, `Drop` |
| Two references that both write | allowed, a common source of bugs | a compile error |

> 📌 **See also**: [Ch. 7.1 — Shared Values: Rc, RefCell, and Arc](ch07-1-shared-values-smart-pointers.md) shows how to get JavaScript-like shared values back when you truly need them, and [Ch. 7.2 — Lifetimes Deep Dive](ch07-2-lifetimes-deep-dive.md) explains the second borrowing rule.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Fix the move</strong> (click to expand)</summary>

**Challenge**: This program is refused by the compiler. Make it compile and print `2` without
changing what `print_items` does.

1. Keep `items` usable after the call.
2. Change the function signature so that it only borrows.

```rust,ignore
// ❌ this does not compile
fn print_items(items: Vec<String>) {
    println!("{}", items.len());
}

fn main() {
    let items = vec![String::from("a"), String::from("b")];
    print_items(items);
    println!("{}", items.len());
}
```

<details>
<summary>🔑 Solution</summary>

```rust
fn print_items(items: &[String]) {     // borrow instead of taking ownership
    println!("{}", items.len());
}

fn main() {
    let items = vec![String::from("a"), String::from("b")];
    print_items(&items);               // lend the Vec
    println!("{}", items.len());       // 2 — still ours
}
```

**Key takeaway**: a function that only reads a value should borrow it with `&`; taking the value itself
moves it away from the caller.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Average word length</strong> (click to expand)</summary>

**Challenge**: Write `fn average_length(words: &[String]) -> f64` that returns the average number of
characters per word, and `0.0` for an empty list.

1. Call `len()` on each word (`iter()` and `map()` help) and sum the lengths.
2. Call it with a `Vec<String>` and with an empty list.

<details>
<summary>🔑 Solution</summary>

```rust
fn average_length(words: &[String]) -> f64 {
    if words.is_empty() {
        return 0.0;
    }
    let total: usize = words.iter().map(|w| w.len()).sum();
    total as f64 / words.len() as f64
}

fn main() {
    let words = vec![String::from("rust"), String::from("is"), String::from("fun")];
    println!("{:.2}", average_length(&words));   // 3.00
    println!("{:.2}", average_length(&[]));       // 0.00
}
```

**Key takeaway**: `&[String]` accepts a `Vec<String>` through `&words` and an empty list through `&[]`;
the function never takes ownership, so the caller keeps its data.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: A counter with methods</strong> (click to expand)</summary>

**Challenge**: Write a `Counter` struct with a `value: u32` field, a `new()` function, a method
`increment` and a method `value` that returns the current number.

1. `increment` must change the counter, so it needs `&mut self`.
2. `value` only reads, so it takes `&self`.

<details>
<summary>🔑 Solution</summary>

```rust
struct Counter {
    value: u32,
}

impl Counter {
    fn new() -> Self {
        Counter { value: 0 }
    }

    fn increment(&mut self) {
        self.value += 1;
    }

    fn value(&self) -> u32 {
        self.value
    }
}

fn main() {
    let mut visits = Counter::new();
    visits.increment();
    visits.increment();
    println!("{}", visits.value());   // 2
}
```

**Key takeaway**: `&self`, `&mut self` and a plain `self` in a method are the three ways of dealing
with the value the method is called on: lend it for reading, lend it for writing, or take it.

</details>
</details>

***
