## Control Flow

> **What you'll learn:** define functions with `fn`, typed parameters and `-> return_type`; write `if`/`else`
> without parentheses and with a condition that must be `bool`; replace `switch` with `match`; let the last
> expression of a block be its value; and run `for`, `while` and `loop` with `break`, `continue` and labels.
>
> **Difficulty:** 🟢 Beginner

A program is mostly decisions and repetition. JavaScript and Rust have the same pieces, but Rust
arranges them differently: there is no truthiness, no ternary operator and no `switch`, and `if`,
`match` and `loop` produce values. This chapter starts with functions, then covers conditions and loops.

## Functions

### From Arrow Functions to `fn`

JavaScript gives you several ways to write a function. Whichever you choose, the result is the same
kind of thing: a value with parameters and a body.

```js
// JavaScript — an arrow function, and a function with an early return
const add = (a, b) => a + b;           // an expression body returns the expression

function shippingCost(total) {
  if (total >= 50) {
    return 0;                          // free shipping: leave now
  }
  return total + 5;
}
console.log(add(2, 3), shippingCost(60), shippingCost(10));   // 5 0 15
```

```rust
// Rust — there is one way: `fn`. Every parameter has a type, and so has the return value
fn add(a: i32, b: i32) -> i32 {
    a + b                              // the last expression is the return value: no `return`, no semicolon
}

// fn broken(a: i32, b: i32) -> i32 { a + b; }   // ❌ error[E0308]: expected `i32`, found `()`

fn shipping_cost(total: i32) -> i32 {
    if total >= 50 {
        return 0;                      // `return` leaves the function early, as in JavaScript
    }
    total + 5                          // the normal way out: the last expression
}

fn main() {
    println!("{} {} {}", add(2, 3), shipping_cost(60), shipping_cost(10));   // 5 0 15
}
```

The shape is `fn name(parameter: type, …) -> return_type { body }`. The annotations look like
TypeScript's, but the parameter types are not optional: the compiler does not infer them. Inside
the body, types are inferred as usual (Chapter 3). Without `-> …` the function returns `()`, the
**unit type**: a type whose only value is written `()`. It stands for "no value", where a JavaScript
function without a `return` gives `undefined`.

`return` is only needed to leave a function early; otherwise the last expression is the value, and
the semicolon decides: `a + b` is an expression whose value leaves the function, while `a + b;` is a
statement that calculates the sum and throws it away. You will make this mistake sooner or later,
and the fix is always the same: delete the semicolon. The same rule applies to any block used as a
value: `let total = { let tax = 20; 100 + tax };` gives `total` the value `120`, whereas a JavaScript
block `{ … }` has no value. As `if`, `match`, `loop` and blocks are expressions, there is no ternary operator.

Three more differences from JavaScript. The order of functions in a file does not matter: you may
call a function that is defined further down (in JavaScript, `const add = …` is not usable before
its own line has run). A function takes exactly the parameters it declares — no default values and
no rest parameters; a default becomes an `Option` (Chapter 6), and "any number of values" becomes
a slice (Chapter 5). And the counterpart of an arrow function used as a value is a closure, written
`|a, b| a + b` (Chapter 12).

### Methods: `self`, `&self` and `&mut self`

A JavaScript class gathers fields and methods around `this`, and every method may change them. In
Rust the data lives in a `struct` and the methods in an `impl` block (Chapter 5 goes into structs).

```rust
// Rust — a struct for the data, an `impl` block for the methods
struct Counter {
    value: u32,                        // private by default: other modules cannot touch it (Chapter 8)
}

impl Counter {
    fn increment(&mut self) {          // changes the counter: borrows it for writing
        self.value += 1;
    }
    fn value(&self) -> u32 {           // only reads: borrows it for reading
        self.value
    }
}

fn main() {
    let mut visits = Counter { value: 0 };   // `mut`, because `increment` changes the counter
    visits.increment();
    visits.increment();
    println!("{}", visits.value());    // 2
}
```

The first parameter of a method is the value the method is called on. You never write it at the
call site: `visits.increment()` means `Counter::increment(&mut visits)`. `self` plays the part of
`this`, but it is an ordinary, explicit parameter, so it cannot end up pointing somewhere else.
There are four forms:

- `&self` — the method only reads the value.
- `&mut self` — the method changes the value, so the variable it is called on must be `mut`.
- `self` — the method takes the whole value; for most types the caller cannot use it afterwards (Chapter 7).
- no `self` — an **associated function** such as a `Counter::new()` constructor, like a static method.

***

## Conditional Statements

### `if` and `else` Without Parentheses

The logic is the same in both languages; only the punctuation changes. Rust wants no parentheses
around the condition, and the braces are compulsory.

```js
// JavaScript — parentheses are required, braces are optional; `?:` chooses between two values
const temperature = 30;
if (temperature > 25) {
  console.log("hot");
} else {
  console.log("not hot");
}
console.log(temperature > 25 ? "hot" : "not hot");   // hot
```

```rust
// Rust — no parentheses, but the braces are mandatory; `if` is an expression, so there is no `?:`
fn main() {
    let temperature = 30;
    if temperature > 25 {
        println!("hot");
    } else {
        println!("not hot");
    }
    let label = if temperature > 25 { "hot" } else { "not hot" };
    println!("{label}");               // hot
}
```

An `if` that is used as a value needs an `else`, and all its branches must produce values of the
same type; otherwise the compiler would not know the value when the condition is false. `else if`
chains are written as in JavaScript, minus the parentheses.

### The Condition Must Be a `bool`

JavaScript converts the condition to a boolean for you: `0`, `""`, `null`, `undefined` and `NaN`
are falsy, and an empty array or object is truthy. Rust makes no such conversion: the condition of
an `if` or a `while`, and both operands of `&&` and `||`, must be `bool`.

```js
// JavaScript — `if (x)` means `if (Boolean(x))`: 0, "" and null are falsy, an empty array is truthy
console.log(Boolean(0), Boolean(""), Boolean(null), Boolean([]));   // false false false true
```

```rust
// Rust — a condition must be a `bool`; write the check you mean
fn main() {
    let count = 0;
    // if count { }                    // ❌ error[E0308]: expected `bool`, found integer
    if count != 0 {
        println!("count is not zero");
    }
    let name = "";
    // if name { }                     // ❌ error[E0308]: expected `bool`, found `&str`
    if !name.is_empty() {
        println!("name is set");
    }
    let email: Option<String> = None;  // `null` becomes an `Option` (Chapter 6)
    // if email { }                    // ❌ error[E0308]: expected `bool`, found `Option<String>`
    if email.is_some() {
        println!("email is set");
    }
    let cart: Vec<String> = Vec::new();
    // if cart { }                     // ❌ error[E0308]: expected `bool`, found `Vec<String>`
    if !cart.is_empty() {
        println!("cart has items");
    }
    println!("{} {} {} {}", count != 0, !name.is_empty(), email.is_some(), !cart.is_empty());   // false false false false
}
```

`&&` and `||` short-circuit as in JavaScript, and a fallback such as `email || "none"` becomes
a method on the `Option`, such as `unwrap_or` (Chapter 6). Rust's `==` has none of the loose
conversions of JavaScript's `==`, so there is no `===`.

### A First Look at `match` Instead of `switch`

A `switch` compares one value against several cases and needs `break` to stop at the end of a
case. Rust's `match` compares one value against several **patterns**. There is no fall-through,
each arm ends with a comma, and the whole `match` is an expression.

```rust
// Rust — match is an expression: each arm gives the value directly
fn main() {
    let status = "Inactive";
    let message = match status {
        "Active" => "ready",
        "Inactive" | "Banned" => "blocked",   // `|` joins several patterns into one arm
        _ => "unknown",                       // `_` matches anything: the default
    };
    println!("{message}");                    // blocked
}
```

To get a value out of a `switch`, JavaScript needs a variable that every case assigns, and a
forgotten `break` runs on into the next case. `match` has neither problem: it gives the value
directly, and each arm is separate. Patterns are tried from top to bottom, and the first one that
fits wins. A `match` must handle every possible value, so matching on a string ends with `_`.
Chapter 6 goes deeper: enums, patterns with a condition, `if let`, and more.

***

## Loops and Iteration

### `for` Loops

JavaScript has a counted `for` loop and `for…of` for values. Rust has one `for` loop, which takes
anything iterable: an array, a `Vec`, a range, a map.

```js
// JavaScript — a counted loop and for…of
const cart = ["apple", "bread", "milk"];
for (let i = 0; i < cart.length; i++) {
  console.log(i, cart[i]);             // 0 apple, 1 bread, 2 milk — one pair per line
}
for (const item of cart) {
  console.log(item);                   // apple, bread, milk — one per line
}
```

```rust
// Rust — one `for` loop for everything iterable
fn main() {
    let cart = ["apple", "bread", "milk"];
    for item in cart {                 // values only, like for…of
        println!("{item}");            // apple, bread, milk — one per line
    }
    for i in 0..cart.len() {           // counted: `0..cart.len()` is a range
        println!("{i} {}", cart[i]);   // 0 apple, 1 bread, 2 milk — one pair per line
    }
}
```

The classic three-part `for (let i = 0; i < n; i++)` does not exist in Rust. Counting is done with
a **range** after `in`: `0..5` means 0 to 4, the end excluded, and `0..=5` means 0 to 5, the end
included; a step is the method `step_by`, as in `(0..=5).step_by(2)` for 0, 2, 4. Note that
`for item in cart` hands the collection to the loop. That is harmless for an array of `&str`, which
is copied, but a `Vec<String>` would be moved and unusable afterwards. To only read, loop over `&cart` (Chapter 7).

Strings are iterable too, and here the two languages count differently. A JavaScript string is a
row of UTF-16 code units: `"aé😀".length` is `4`, because the emoji takes two of them, and `word[2]`
gives half of that emoji; `for…of` walks whole characters. A Rust `String` is UTF-8, a row of
bytes in which one character takes one to four bytes (Chapter 3).

```rust
// Rust — a String is walked with .chars(), never indexed by position
fn main() {
    let word = String::from("aé😀");
    println!("{}", word.len());        // 7: the number of bytes (a is 1, é is 2, 😀 is 4)
    for ch in word.chars() {           // one char per Unicode character, like for…of
        println!("{ch}");              // a, é, 😀 — one per line
    }
    // let first = word[0];            // ❌ error[E0277]: the type `str` cannot be indexed by `{integer}`
    println!("{:?}", word.chars().nth(0));   // Some('a'): nth(0) is the first character, as an Option
}
```

### `while`, `loop`, `break` and `continue`

`while` works as in JavaScript, minus the parentheses. An endless loop is spelled `loop`, and
`loop` can do what no JavaScript loop can: produce a value.

```rust
// Rust — `while`; a `loop` that produces a value; a label for leaving a nested loop
fn main() {
    let mut n = 10;
    while n > 0 {
        n /= 2;
    }
    println!("{n}");                   // 0

    let mut attempts = 0;
    let answer = loop {                // endless, until `break` or `return`
        attempts += 1;
        if attempts < 3 {
            continue;                  // not there yet: start the next round
        }
        break attempts * 10;           // the loop's value
    };
    println!("{answer}");              // 30

    'outer: for i in 0..3 {
        for j in 0..3 {
            if j == 2 {
                continue 'outer;       // skip to the next round of the outer loop
            }
            if i == 1 && j == 1 {
                break 'outer;          // leave both loops
            }
            println!("{i} {j}");       // 0 0, 0 1, 1 0 — one pair per line
        }
    }
}
```

Only `loop` can produce a value: `while` and `for` always produce `()`, so their `break` takes no
value. `loop` is therefore the right choice for "repeat until it works", such as retrying a request,
when the result is what you want. `while true` compiles, but the compiler warns and tells you to
write `loop`. Rust has no `do…while`: write `loop`, the work, then `if !condition { break; }`.

`break` and `continue` work as in JavaScript, and `return` leaves the whole function even from
inside a loop. A `break` only leaves the loop it is written in. To leave several nested loops at
once, name a loop with a **label**, as in JavaScript; a Rust label starts with a single quote.

> 📌 **See also**: [Ch. 6 — Enums and Pattern Matching](ch06-enums-and-pattern-matching.md) is the full tour of `match` and `Option`, and [Ch. 12 — Closures and Iterators](ch12-closures-and-iterators.md) shows how iterator chains replace many loops.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: FizzBuzz with `match`</strong> (click to expand)</summary>

**Challenge**: Print the numbers 1 to 20, one per line, with the FizzBuzz rules: a multiple of 3
prints `Fizz`, of 5 `Buzz`, of both `FizzBuzz`, and any other number prints itself.

1. Loop over `1..=20` and use a single `match` on the pair `(n % 3, n % 5)`, a tuple. Each arm
   compares both parts: `(0, 0)` means both remainders are 0, and `_` fits any value.
2. Let the `match` produce a `String` and print it.

<details>
<summary>🔑 Solution</summary>

```rust
fn main() {
    for n in 1..=20 {
        let line = match (n % 3, n % 5) {
            (0, 0) => String::from("FizzBuzz"),   // divisible by both
            (0, _) => String::from("Fizz"),       // divisible by 3 only: `_` matches any remainder
            (_, 0) => String::from("Buzz"),       // divisible by 5 only
            _ => n.to_string(),                   // everything else: the number as text
        };
        println!("{line}");
    }
}
```

**Key takeaway**: `match` is an expression, so the arms produce the line directly. The arms are
tried in order, so `(0, 0)` has to come before `(0, _)`, which would also fit a multiple of 15.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Sum until a sentinel</strong> (click to expand)</summary>

**Challenge**: Write `fn sum_until(numbers: &[i32], sentinel: i32) -> i32`, which adds the numbers
from the left and stops at the first number equal to `sentinel`, returning the sum of the numbers
before it.

1. Use a `loop` and leave it with a `break` that carries the total.
2. Keep the position in a `mut` variable and read each number with `numbers[index]`. You may assume
   the sentinel is present; without it, the index would run past the end and the program would panic.

<details>
<summary>🔑 Solution</summary>

```rust
fn sum_until(numbers: &[i32], sentinel: i32) -> i32 {
    let mut total = 0;
    let mut index = 0;
    loop {
        let current = numbers[index];
        if current == sentinel {
            break total;                  // the loop's value is the sum
        }
        total += current;
        index += 1;
    }
}

fn main() {
    println!("{}", sum_until(&[4, 8, 15, 0, 16, 23], 0));   // 27
    println!("{}", sum_until(&[5, -1, 5, -1], -1));         // 5
}
```

**Key takeaway**: when the exit is in the middle of the body and you want a value out of the loop,
`loop` with `break value` is the tool: `break total` ends the loop and makes `total` its value.

</details>
</details>

***
