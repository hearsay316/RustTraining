## Enums and Pattern Matching

> **What you'll learn:** how to define a Rust `enum` whose variants carry data (the counterpart of a
> TypeScript discriminated union), how to take that data out with `match` and patterns (`|`, `if` guards,
> ranges, `_`, destructuring, `if let`, `let else`), and how `Option<T>` replaces `null` and `undefined`.
>
> **Difficulty:** 🟡 Intermediate

In JavaScript you would model a status as a string, a shape as an object with a `kind` field, and "no
value" as `null` or `undefined` — and nothing reminds you when you forget a case. Rust has one feature for
all three jobs: the **enum**, a type with a fixed list of values called **variants**. This chapter shows
how to define enums and read them with `match`, and how `Option<T>` replaces `null` and `undefined`.

### Simple Enums: A Fixed Set of Values

```js
// JavaScript — a status is a string, and every string is allowed
const user = { name: "Ada", status: "active" };
user.status = "actve";                     // a typo: nothing complains
console.log(user.status === "active");     // false — no error anywhere
```

```ts
// TypeScript — a literal union allows only these three strings
type Status = "active" | "inactive" | "banned";

function label(status: Status): string {
  switch (status) {
    case "active": return "Account is active";
    case "inactive":
    case "banned": return "Account is closed";
    default: {
      const check: never = status;    // the `never` trick: an error when a value is not handled above
      return check;
    }
  }
}

// label("actve");                    // ❌ error TS2345: Argument of type '"actve"' is not assignable to parameter of type 'Status'
```

```rust
// Rust — an enum is a type that lists its allowed values, one variant per line
#[derive(Debug, PartialEq)]
enum Status {
    Active,
    Inactive,
    Banned,
}

fn label(status: &Status) -> &'static str {   // &'static str: the type of a string literal such as "Account is active"
    match status {
        Status::Active => "Account is active",
        // ❌ without the next arm: error[E0004]: non-exhaustive patterns: `&Status::Inactive` and `&Status::Banned` not covered
        Status::Inactive | Status::Banned => "Account is closed",   // ✅ | : this variant or that one
    }
}

fn main() {
    // let status = Status::Actve;                // ❌ error[E0599]: no variant, associated function, or constant named `Actve` found for enum `Status`
    for status in [Status::Active, Status::Inactive, Status::Banned] {   // :: names a variant of the enum
        println!("{:?} -> {} ({})", status, label(&status), status == Status::Active);   // == needs PartialEq
        // Active -> Account is active (true), Inactive -> Account is closed (false), Banned -> Account is closed (false)
        // println!("{}", status);                       // ❌ error[E0277]: `Status` doesn't implement `std::fmt::Display`
    }
}
```

A Rust variant is not a string but a value of the type `Status`, so a `Status` cannot be compared with a
string at all: `status == "inactive"` is a compile error. `#[derive(Debug, PartialEq)]` makes the compiler
write two pieces of code for you: `Debug` lets `{:?}` print the name of the variant (as in Chapter 5),
and `PartialEq` provides `==`. A third way to write the list, back in TypeScript, is `as const`:
`const Statuses = { Active: "active", … } as const` makes `(typeof Statuses)[keyof typeof Statuses]` the
same union, and lets you write `Statuses.Active` instead of the string.

`match` is the Rust `switch`. Each line of the form `pattern => value` is an **arm**, and three things
differ from `switch`:

- Only one arm runs, so there is no `break` and nothing falls through into the next case.
- Every variant needs an arm, and the compiler checks it: leave out the second arm and the program does
  not compile (error `E0004`, *non-exhaustive patterns*). TypeScript reaches the same guarantee with the
  `never` trick in the `default` branch; in Rust it is built in.
- `_` is the `default` of `match`: it fits anything, and it switches the check for forgotten variants off.

### Variants That Carry Data

A list of names is enough for a literal union. The TypeScript pattern with more behind it is the
**discriminated union**: objects of different shapes, told apart by a field such as `kind`.

```ts
// TypeScript — a discriminated union: the `kind` field tells the shapes apart
type Shape =
  | { kind: "circle"; radius: number }
  | { kind: "rect"; width: number; height: number };

function area(shape: Shape): number {
  switch (shape.kind) {
    case "circle": return Math.PI * shape.radius ** 2;
    case "rect": return shape.width * shape.height;
  }
}
```

```rust
// Rust — each variant carries its own data
enum Shape {
    Circle(f64),                          // one unnamed field: the radius
    Rect { width: f64, height: f64 },     // named fields, like a struct
}

fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(radius) => std::f64::consts::PI * radius * radius,
        Shape::Rect { width, height } => width * height,
    }
}

fn main() {
    let shapes = [Shape::Circle(2.0), Shape::Rect { width: 3.0, height: 4.0 }];
    for shape in &shapes {
        println!("{:.2}", area(shape));   // 12.57, then 12.00
    }
}
```

`Shape` is still one type, but each variant stores exactly the data that shape needs. A value is created
by naming the variant and giving it its data: `Shape::Circle(2.0)` looks like a function call, and
`Shape::Rect { width: 3.0, height: 4.0 }` looks like a struct literal. `match shape` compares the value
with the **pattern** of each arm, from top to bottom, and runs the first arm that fits. `Shape::Circle(radius)`
fits only a `Circle` and binds `radius` to the number stored inside (as a reference, `&f64`, because
`shape` is a `&Shape`), so the code after `=>` can use it. `&Shape` lends the shape to `area` instead of
handing it over; Chapter 7 explains references. A variant can have no data (`Status::Active`), unnamed
data (`Circle(f64)`) or named fields (`Rect { … }`), and one enum can mix all three.

***

## Pattern Matching

### Values, Ranges and Guards

```js
// JavaScript — switch tests only for equality; ranges and other conditions need if
function category(n) {
  switch (n) {
    case 0: return "zero";
    case 1:
    case 2:
    case 3: return "small";
    default:
      if (n < 0) return "negative";
      return "many";
  }
}
console.log(category(2), category(-1), category(40));   // small negative many
```

```rust
// Rust — a pattern can be a value, several values, a range, or "anything"
fn category(n: i32) -> &'static str {
    match n {
        0 => "zero",                  // a literal
        1 | 2 | 3 => "small",         // | : any of these values
        n if n < 0 => "negative",     // a guard: a pattern plus a condition
        4..=9 => "a few",             // a range: 4 up to and including 9
        _ => "many",                  // _ : anything else
    }
}

fn main() {
    for n in [2, -1, 7, 40] {
        println!("{} is {}", n, category(n));   // 2 is small, -1 is negative, 7 is a few, 40 is many
    }
}
```

The arms are tried from top to bottom; the first one whose pattern fits — and whose **guard**, the `if`
after the pattern, is true — is used. In `n if n < 0` the pattern is just the name `n`: it fits any value
and binds it, and the arm runs only if the condition holds. An `i32` has too many values to list, so `_`
is needed there; with an enum, leave `_` out and the compiler still checks the list.

### Structs and Tuples in Patterns

```js
// JavaScript — destructuring pulls values out of an object; the conditions are plain if
function describe(point) {
  const { x, y } = point;
  if (x === 0 && y === 0) return "at the origin";
  if (x === 0) return `on the y axis at ${y}`;
  return `at (${x}, ${y})`;
}
console.log(describe({ x: 0, y: 5 }));   // on the y axis at 5
```

```rust
// Rust — a pattern takes a struct or a tuple apart, testing some parts and binding others
struct Point {
    x: i32,
    y: i32,
}

fn describe(point: &Point) -> String {
    match point {
        Point { x: 0, y: 0 } => String::from("at the origin"),   // both fields must be 0
        Point { x: 0, y } => format!("on the y axis at {y}"),    // x must be 0; y is bound
        Point { x, y } => format!("at ({x}, {y})"),              // both fields are bound
    }
}

fn main() {
    for point in [Point { x: 0, y: 0 }, Point { x: 0, y: 5 }, Point { x: 3, y: 4 }] {
        println!("{}", describe(&point));   // at the origin, on the y axis at 5, at (3, 4)
    }
    let kind = match (5, 5) {               // a tuple pattern: one pattern per element
        (_, 0) => "on the x axis",
        (x, y) if x == y => "on the diagonal",
        _ => "somewhere else",
    };
    println!("{kind}");                     // on the diagonal
}
```

`Point { x: 0, y }` reads as: a `Point` whose `x` is `0`, with `y` bound to the point's `y`. The
JavaScript version needs two steps, destructuring and then `if`; a pattern does both at once. A tuple
pattern such as `(_, 0)` applies one pattern to each element.

***

## Option: Instead of null and undefined

In JavaScript any variable can hold `null` or `undefined`, and you find out when the line runs. In Rust
"no value" is part of the type: the enum `Option<T>` has two variants, `Some(value)` and `None`.

```js
// JavaScript — "no value" is null or undefined: nothing forces a check, ?. skips, ?? gives a default
const stock = { apple: 3 };
const milk = stock.milk;              // undefined: there is no such key
console.log(milk + 1);                // NaN
// console.log(milk.toFixed(2));      // ❌ TypeError: Cannot read properties of undefined (reading 'toFixed')
console.log(milk?.toFixed(2));        // undefined — the call is skipped
console.log(milk ?? 0);               // 0 — a default for null and undefined
for (const name of ["apple", "milk", "bread"]) {
  const cost = stock[name];
  if (cost === undefined) continue;   // leave this round of the loop early
  console.log(`${name} costs ${cost}`);   // apple costs 3
}
```

```rust
// Rust — "no value" is part of the type: Option<T> is either Some(value) or None
use std::collections::HashMap;

fn main() {
    let mut stock: HashMap<String, i32> = HashMap::new();
    stock.insert(String::from("apple"), 3);
    stock.insert(String::from("bread"), 2);
    let milk = stock.get("milk").copied();      // None — get() finds nothing (copied() is explained below)
    let bread = stock.get("bread").copied();    // Some(2)
    // let sum = bread + 1;                     // ❌ error[E0369]: cannot add `{integer}` to `Option<i32>`
    println!("{:?} {:?}", bread.map(|p| p * 2), milk.map(|p| p * 2));   // Some(4) None — map changes the value inside Some
    println!("{} {}", milk.unwrap_or(0), milk.unwrap_or_default());    // 0 0 — a default you choose, and the type's own
    match milk {
        Some(price) => println!("milk costs {price}"),
        None => println!("there is no milk"),                           // the line that runs
    }
    if let Some(price) = bread {
        println!("bread costs {price}");        // bread costs 2 — no else branch is needed
    }
    for name in ["apple", "milk", "bread"] {
        let Some(price) = stock.get(name).copied() else {
            continue;                           // runs when the pattern does not fit
        };
        println!("{name} costs {price}");       // apple costs 3, bread costs 2
    }
}
```

`Option<i32>` is an enum like the ones above; the standard library defines it as
`enum Option<T> { None, Some(T) }`. The compiler does not let you use an `Option<i32>` as an `i32`, so
you have to take the number out — and that means saying what happens when there is none. TypeScript can
mark the absence as `number | undefined`; with `strict` mode on, it refuses to use such a value as a
number until you have checked it. In Rust this is not a mode: there is no `null`.

`map` is `?.` and `unwrap_or` is `??`; the table lists the rest. The `|p| p * 2` inside `map` is a closure —
a function without a name, like the arrow function `(p) => p * 2` (Chapter 12). A JavaScript default
parameter becomes an `Option` parameter: `fn greet(name: Option<&str>)` with `name.unwrap_or("world")`
inside; the caller passes `None` for "not given". `if let` and `let else` work with any pattern, for
example `if let Shape::Circle(radius) = shape`; the `else` block of `let else` may not run on to the code
after it, so it has to `return`, `break`, `continue` or panic. `get()` lends the value it finds and
returns `Option<&i32>`; `.copied()` copies the number and gives `Option<i32>`. `unwrap()` hands out the
value or panics, so keep it out of real code (Chapter 6.1).

### Quick Reference: Option Methods

| What you want | JavaScript | Rust |
|---|---|---|
| Run code only when there is a value | `if (x !== undefined) { … }` | `if let Some(x) = opt { … }` |
| Handle both cases | `x === undefined ? … : …` | `match opt { Some(x) => …, None => … }` |
| Leave early when there is no value | `if (x === undefined) return;` | `let Some(x) = opt else { return };` |
| A default value | `x ?? 0` | `opt.unwrap_or(0)`, or `opt.unwrap_or_default()` for the type's own default |
| Change the value inside | `x?.toString()` | `opt.map(\|x\| x.to_string())` |
| Get the value, or crash | `x.toString()` on `undefined` | `opt.unwrap()` — panics on `None` |

> 📌 **See also**: [Ch. 6.1 — Exhaustive Matching and Null Safety](ch06-1-exhaustive-matching-and-null-safety.md)
> shows what happens to every `match` when you add a variant later, how to give an enum methods, and the
> rest of the `Option` toolkit; [Ch. 9 — Error Handling](ch09-error-handling.md) introduces `Result<T, E>`,
> the other enum you will use every day.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: The area of a shape</strong> (click to expand)</summary>

**Challenge**: Model three shapes with one enum and compute the area of each.

1. Define `enum Shape` with three variants: `Circle(f64)` holds the radius, `Rect { width: f64, height: f64 }`
   holds two sides, and `Square(f64)` holds the side.
2. Write `fn area(shape: &Shape) -> f64` with a `match` that has one arm per variant. The area of a circle
   is π times the radius squared; `std::f64::consts::PI` is π.
3. Create one value of each variant and print the three areas with two decimals.

<details>
<summary>🔑 Solution</summary>

```rust
enum Shape {
    Circle(f64),
    Rect { width: f64, height: f64 },
    Square(f64),
}

fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(radius) => std::f64::consts::PI * radius * radius,
        Shape::Rect { width, height } => width * height,
        Shape::Square(side) => side * side,
    }
}

fn main() {
    let shapes = [Shape::Circle(1.0), Shape::Rect { width: 3.0, height: 4.0 }, Shape::Square(5.0)];
    for shape in &shapes {
        println!("{:.2}", area(shape));   // 3.14, 12.00, 25.00
    }
}
```

**Key takeaway**: one enum holds all three shapes, each with exactly the data it needs. `match` takes
that data out — and if you add a fourth variant later without adding an arm, the program stops compiling.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: A safe lookup</strong> (click to expand)</summary>

**Challenge**: A shop keeps its prices in a `HashMap<String, i32>`. Write a lookup that cannot go wrong
when the key is missing.

1. Write `fn price_of(cart: &HashMap<String, i32>, item: &str) -> Option<i32>`, which returns `Some(price)`
   or `None`. Remember that `get()` returns `Option<&i32>`.
2. Write `fn show_price(cart: &HashMap<String, i32>, item: &str) -> String`: `"apple costs 3"` for an item
   in the map, `"milk is not in the cart"` for a missing one. Use a `match`.
3. In `main`, create a map with two items and call `show_price` for an item that exists and one that does not.

<details>
<summary>🔑 Solution</summary>

```rust
use std::collections::HashMap;

fn price_of(cart: &HashMap<String, i32>, item: &str) -> Option<i32> {
    cart.get(item).copied()        // get() gives Option<&i32>; copied() gives Option<i32>
}

fn show_price(cart: &HashMap<String, i32>, item: &str) -> String {
    match price_of(cart, item) {
        Some(price) => format!("{item} costs {price}"),
        None => format!("{item} is not in the cart"),
    }
}

fn main() {
    let mut cart = HashMap::new();
    cart.insert(String::from("apple"), 3);
    cart.insert(String::from("bread"), 2);
    println!("{}", show_price(&cart, "apple"));   // apple costs 3
    println!("{}", show_price(&cart, "milk"));    // milk is not in the cart
}
```

**Key takeaway**: `Option` turns "there is no such key" into an ordinary value that the function
signature announces, and `match` makes the caller deal with both cases.

</details>
</details>

***
