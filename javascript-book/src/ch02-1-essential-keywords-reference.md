## Essential Keywords Reference

> **What you'll learn:** the Rust keywords you meet in almost every file — `let`, `mut`, `const`, `static`,
> `&`, `&mut`, `move`, `if`, `match`, `loop`, `for`, `fn`, `pub`, `struct`, `enum`, `impl`, `trait`, `if let`,
> `unsafe` — each with a short example, plus a table from JavaScript keywords to their Rust equivalents.
>
> **Difficulty:** 🟢 Beginner

This is a reference, not a tutorial. When a Rust word makes you stop, look it up here, then read the
chapter named next to it. Every Rust block below is a complete program: paste it into `src/main.rs`.

### Variables: `let`, `mut`, `const`, `static`

```js
// JavaScript — `const` only forbids reassignment
let count = 1;
const limit = 3;
count += limit;                  // fine; `limit += 1` would throw a TypeError
```

```rust
// Rust — let, mut, const, static
const MAX_ITEMS: u32 = 3;          // const: a value fixed at compile time; the type is required
static APP_NAME: &str = "cart";    // static: one value at a fixed address, alive for the whole program
fn main() {
    let count = 1;                 // let: a binding that cannot change
    // count += 1;                 // ❌ error[E0384]: cannot assign twice to immutable variable
    let mut total = count;         // mut: the binding may now change
    total += 1;
    println!("{count} {total} {MAX_ITEMS} {APP_NAME}");   // 1 2 3 cart
}
```

JavaScript's `const` only forbids reassignment: `const cart = []` still allows `cart.push(…)`. In Rust, plain
`let` forbids both, and `mut` allows both. `const` and `static` both need a type and a value the compiler can
compute in advance. [Ch. 3 — Built-in Types and Variables](ch03-built-in-types-and-variables.md) explains `const`.

### Ownership: `move`, `&`, `&mut`, `ref`

```js
// JavaScript — a closure just uses the outer variables; nobody owns anything
const name = "Ada";
const greet = () => console.log(`hi ${name}`);
greet();                          // hi Ada — `name` is still ours afterwards
```

```rust
// Rust — move, &, &mut, ref
fn push(cart: &mut Vec<String>, item: &str) {   // &mut: a mutable reference, for writing
    cart.push(item.to_string());
}
fn main() {
    let mut cart = vec![String::from("apple")];
    push(&mut cart, "milk");                    // lend the Vec for writing
    let first = &cart[0];                       // &: a shared reference, for reading
    println!("{first} {}", cart.len());         // apple 2
    let name = String::from("Ada");
    let greet = move || println!("hi {name}");  // move: the closure takes ownership of `name`
    // println!("{name}");                      // ❌ error[E0382]: borrow of moved value: `name`
    greet();                                    // hi Ada
    let user = (String::from("Grace"), 36);
    let (ref who, age) = user;                  // ref: bind a reference instead of taking the value
    println!("{who} {age} {}", user.0);         // Grace 36 Grace — `user` still owns the String
}
```

JavaScript copies references and never asks who owns a value. Rust does: `&` lends a value for reading,
`&mut` lends it for writing, and `move` makes a closure take ownership of the values it uses; `ref` appears
only inside patterns. [Ch. 7 — Ownership and Borrowing](ch07-ownership-and-borrowing.md) explains the rules,
and [Ch. 12 — Closures and Iterators](ch12-closures-and-iterators.md) returns to `move`.

### Control Flow: `if`, `else`, `match`, `loop`, `while`, `for`, `in`, `break`, `continue`

```js
// JavaScript — the same ideas with other words
const label = 2 > 1 ? "bigger" : "smaller";               // the ternary operator ≈ if/else as a value
for (const item of ["apple", "bread"]) console.log(item); // for…of ≈ for … in
```

```rust
// Rust — if, else, match, loop, while, for, in, break, continue
fn main() {
    let label = if 2 > 1 { "bigger" } else { "smaller" };   // if/else is an expression; there is no ternary operator
    match 2 {                                  // match: the first arm that fits wins; nothing falls through
        2 | 3 => println!("two or three"),      // `|` lists alternatives
        _ => println!("something else"),        // `_` catches everything else
    }
    let mut i = 0;
    let first_big = loop {                     // loop: repeat until break
        i += 1;
        if i % 2 == 0 { continue; }            // continue: start the next turn
        if i * i > 20 { break i; }             // break: leave the loop, handing `i` back as its value
    };
    println!("{label} {first_big}");           // bigger 5
    while i > 3 { i -= 1; }                    // while: repeat as long as the condition holds
    for item in ["apple", "bread"] {           // for … in: walk the values, like for…of
        println!("{item} {i}");                // apple 3 — then bread 3
    }
}
```

Conditions have no parentheses around them and must be a `bool` — there are no truthy values. Rust's
`in` belongs to the `for` loop: `for item in collection` is `for (const item of collection)`.
[Ch. 4 — Control Flow](ch04-control-flow.md) covers the rest, including ranges such as `0..3`.

### Types: `struct`, `enum`, `impl`, `trait`, `type`, `dyn`, `Self`, `crate`

```ts
// TypeScript — the words each Rust keyword replaces
interface Greet { greet(): string; }              // ≈ trait
type Status = "active" | "banned";                // ≈ enum
class User implements Greet {                     // ≈ struct + impl
  constructor(public name: string, public status: Status) {}
  greet() { return `hello, ${this.name}`; }       // `this` ≈ self
}
```

```rust
// Rust — struct, enum, impl, trait, type, dyn, Self, crate
enum Status { Active, Banned }                // enum: a value that is exactly one of a fixed set of variants
struct User {                                // struct: a record with named fields — the data of a class
    name: String,
    status: Status,
}
trait Greet {                                // trait: methods a type must provide (≈ an interface)
    fn greet(&self) -> String;
}
impl User {                                  // impl: methods that belong to User
    fn new(name: &str, status: Status) -> Self {   // Self: the type this impl block is for
        User { name: name.to_string(), status }
    }
}
impl Greet for User {                         // impl … for …: User now implements Greet
    fn greet(&self) -> String {
        match self.status {
            Status::Active => format!("hello, {}", self.name),
            Status::Banned => format!("{} is banned", self.name),
        }
    }
}
fn main() {
    type Team = Vec<User>;                    // type: a new name for an existing type, like `type Team = User[]`
    let ada = User::new("Ada", Status::Active);           // `new` is not a keyword, just a function you wrote
    let grace = crate::User::new("Grace", Status::Banned);   // `crate::` is a path from the root of the current crate
    let team: Team = vec![ada, grace];
    let member: &dyn Greet = &team[0];        // dyn: a value of some type that implements Greet, like an interface-typed variable
    println!("{}", member.greet());           // hello, Ada
}
```

A class holds data and methods together; Rust splits it into `struct`, `impl` and `trait`.
[Ch. 5 — Data Structures and Collections](ch05-data-structures-and-collections.md) covers structs,
[Ch. 6 — Enums and Pattern Matching](ch06-enums-and-pattern-matching.md) covers enums, and
[Ch. 10 — Traits and Generics](ch10-traits-and-generics.md) covers traits and `dyn`.

### Functions: `fn`, `->`, `return`, `where`, `pub`

```rust
// Rust — fn, ->, return, where, pub
pub fn add(a: i32, b: i32) -> i32 {          // pub: usable outside this module; -> names the return type
    a + b                                    // the last expression is the return value
    // a + b;                                // ❌ a semicolon drops the value: error[E0308]: mismatched types
}
fn find<T>(items: &[T], target: &T) -> Option<usize>
where
    T: PartialEq,                            // where: what T must be able to do (≈ `T extends …`)
{
    for (i, item) in items.iter().enumerate() {
        if item == target {
            return Some(i);                  // return: leave the function here
        }
    }
    None                                     // the value when nothing matched
}

fn main() {
    println!("{} {}", add(2, 3), find(&[10, 20, 30], &30).unwrap());   // 5 2
}
```

JavaScript needs `return`; only the short arrow form `(a, b) => a + b` omits it. In Rust the last
expression without a semicolon is the result, and `where` lists what a generic type must be able to do,
like `T extends …` in TypeScript. [Ch. 8 — Crates and Modules](ch08-crates-and-modules.md) explains
`pub`, and [Ch. 10 — Traits and Generics](ch10-traits-and-generics.md) explains generic functions.

### Patterns: `_`, `|`, `..`, `@`, `if let`, `let else`

```js
// JavaScript — destructuring and a guard clause play the same roles
const [first, , , last] = [10, 20, 30, 40];     // ≈ `..`: leave out what you do not need
if (last === undefined) throw new Error("empty");   // ≈ let else: stop right here
```

```rust
// Rust — _, |, .., @, if let, let else
fn main() {
    let status = Some(2);
    if let Some(n) = status {                   // if let: run the block only when the pattern fits
        println!("got {n}");                    // got 2
    }
    let Some(n) = status else {                 // let else: when the pattern does not fit, the else block runs and
        return;                                 // must exit the function — here it ends main
    };
    let [first, .., last] = [10, 20, 30, 40];   // `..` skips what you do not need
    println!("{first} {last} {n}");             // 10 40 2 — `n` is an ordinary i32 from here on
    match n {
        digit @ 1..=9 => println!("{digit} is a single digit"),   // @: bind the value and test it at once
        10 | 11 => println!("{n} is ten or eleven"),              // |: either value fits this arm
        _ => println!("something else"),                          // _: everything the arms above missed
    }
}
```

A pattern describes the shape of a value — a tuple, a variant of an enum, a literal, a range — and it is
Rust's answer to destructuring and `switch`. `let else` lets the code after it work with a plain value
instead of an `Option`. [Ch. 6 — Enums and Pattern Matching](ch06-enums-and-pattern-matching.md) shows every kind of pattern.

### Safety: `unsafe`, `as`

```rust
// Rust — unsafe, as
fn main() {
    let big: i32 = 300;                 // a variable: the compiler rejects the literal in `300 as u8`
    let small = big as u8;              // as: convert between number types; 300 does not fit in u8
    println!("{small}");                // 44 — only the lowest 8 bits are kept
    let x = 5;
    let raw = &x as *const i32;         // as also turns a reference into a raw pointer
    let value = unsafe { *raw };        // dereferencing a raw pointer is only allowed inside unsafe
    println!("{value}");                // 5
}
```

JavaScript has no `unsafe`: the language has no way to switch its checks off. In Rust, `unsafe` marks the
few operations the compiler cannot check for you; everything else is still checked, and application code
rarely needs it. `as` converts between number types and never fails at run time: an `i32` holding `300`
becomes `44` as a `u8`, because only the lowest eight bits are kept. TypeScript's `as` only promises a
type to the compiler; Rust's `as` really converts the value. [Ch. 11 — From and Into Traits](ch11-from-and-into-traits.md)
shows safer conversions, and [Ch. 14 — Unsafe Rust and WebAssembly](ch14-unsafe-rust-and-webassembly.md) explains when `unsafe` is justified.

### Quick Reference: JavaScript Keywords and Their Rust Equivalents

| JavaScript | Rust | What changes |
|:---|:---|:---|
| `function add(a, b) {}` | `fn add(a: i32, b: i32) -> i32 {}` | parameter and return types are written out |
| `class User {}` | `struct User {}` + `impl User {}` | data and methods are separate items |
| `extends` | traits and composition | no inheritance: share behaviour with a trait, or embed one struct in another |
| `this` | `self` | the first parameter of a method: `&self` to read, `&mut self` to change |
| `typeof x` | — | a value's type is fixed at compile time, so there is nothing to ask at run time |
| `x instanceof Circle` | `match` on an enum | a value that can be several things is an enum; `match` tells the variants apart |
| `import { add } from "./math.js"` | `use crate::math::add;` | a path starts at the root of the current crate (`crate::`) or at another crate's name |
| `export` | `pub` | items are private to their module unless marked `pub` |
| `switch` / `case` | `match` | no fall-through, and the compiler checks that every case is handled |
| `throw` | `Result` / `panic!` | an expected failure is a return value; `panic!` is for bugs only |
| `try` / `catch` | `Result` + `?` | errors travel through return values; `?` hands them to the caller |
| `async` / `await` | `async` / `.await` | the same idea; `.await` is written with a dot |
| `null` / `undefined` | `Option<T>` | "no value" is the variant `None`, not a value that can turn up anywhere |
| `let` / `const` | `let mut` / `let` | a binding cannot change unless you write `mut`; `const` is a value fixed at compile time |

***
