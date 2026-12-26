## Built-in Types and Variables

> **What you'll learn:** declare variables with `let`, `mut` and `const`, and shadow them; choose between
> `i32`, `u32`, `i64`, `f64` and `usize`, deal with overflow and division; use `String`, `&str` and `char`
> where JavaScript has one `string`; and print any value with `println!`, `{:?}` and `dbg!`.
>
> **Difficulty:** 🟢 Beginner

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Built-in types**: the basic types that come with a programming language, such as numbers, true/false
>   values and strings. You do not define them yourself; they are there to be used.
> - **Type**: a label stuck on a value that says what kind of thing it is — an integer, a decimal, a piece
>   of text, or "true" or "false".
> - **Variable**: a name you give a value. From then on, writing that name means using that value.
> - **Declare**: telling the language "I am going to use a variable called so-and-so" and giving it a
>   starting value.
> - **`let`, `mut`, `const`**: the three Rust keywords to do with variables. `let` declares a variable;
>   adding `mut` means the variable may change; `const` declares a constant.
> - **Shadowing**: using `let` again with the same name, so that a new variable hides the old one.
> - **JavaScript**: a programming language, used for the web pages in a browser and by Node.js on a
>   server. This book uses it as the comparison with Rust.
> - **Rust**: the language this book teaches. It requires every value to have an exact type, and it checks
>   the code before the program runs.
> - **Compiler**: the program that translates the code you write into instructions a computer can execute.
> - **Compile time / run time**: compile time is like reading the recipe before you cook — the program is
>   not running yet and the compiler is checking; run time is like actually lighting the stove — the
>   program is running.
> - **Integer / decimal**: a number without a decimal point, such as `3` or `-7`, is an integer; one with
>   a decimal point, such as `1.5` or `0.08`, is a decimal, also called a float.
> - **Boolean**: a type with only two values, `true` and `false`.
> - **String**: a piece of text written in quotes, such as `"héllo"`.
> - **`i32`, `u32`, `i64`, `f64`, `usize`**: a few of Rust's number types; this chapter goes through them
>   one by one.
> - **Overflow**: a number goes beyond what its type can hold, like pouring more water into a cup that is
>   already full.
> - **`String`, `&str`, `char`**: the three Rust types that have to do with text.
> - **`println!`, `{:?}`, `dbg!`**: the three tools Rust uses for printing values.

JavaScript is dynamically typed; Rust has a precise type for every value and works most of them out for you.
This chapter shows the Rust counterpart of the numbers, booleans and strings you use every day.

First, an analogy.

> **💡 Analogy**
> A JavaScript variable is like a drawer that holds anything: a number today, a piece of text tomorrow, as
> you please. A Rust variable is like a storage box with a label on it that says "integers only". Try to
> put in a piece of text, and the compiler stops you before the program ever runs.
>
> In program terms: the label is the type; the drawer and the storage box are variables; the one who
> stops you is the compiler.

## Variables

> **📖 Glossary**
> - **Assign**: putting a value into a variable.
> - **Mutable / immutable**: whether the value in a variable may change. If it may, the variable is
>   mutable; if it may not, it is immutable.
> - **Array**: several values lined up in order, such as the items in a shopping cart.
> - **Method**: a function attached to a value and called with a dot, such as `cart.push("milk")`.
> - **Block and scope**: the code wrapped in a pair of curly braces `{}` is a block. A variable is valid
>   only inside the block where it is written; that is called its scope.
> - **Hoisting**: a JavaScript rule: a variable declared with `var` already exists before the line that
>   declares it is reached.

### Immutable by Default

In JavaScript, `const` and `let` differ in whether a variable can be assigned again. In Rust there is only
`let`; a variable cannot change unless you add `mut`, short for *mutable*.

```js
// JavaScript — const blocks reassignment, let allows it
const taxRate = 0.08;
let total = 100;
total += 50;                    // fine: `total` was declared with let
// taxRate = 0.1;               // ❌ TypeError: Assignment to constant variable
const cart = ["apple"];         // const protects the variable, not the array
cart.push("milk");              // so changing the array is allowed
console.log(total, taxRate, cart);   // 150 0.08 [ 'apple', 'milk' ]
```

```rust
// Rust — a variable cannot change unless it is declared with mut
fn main() {
    let tax_rate = 0.08;
    let mut total = 100;
    total += 50;                // fine: `total` is mutable
    // tax_rate = 0.1;          // ❌ error[E0384]: cannot assign twice to immutable variable `tax_rate`
    let cart = vec!["apple"];   // a Vec is Rust's growable list (Chapter 5)
    // cart.push("milk");       // ❌ error[E0596]: cannot borrow `cart` as mutable, as it is not declared as mutable
    println!("{} {} {}", total, tax_rate, cart.len());   // 150 0.08 1
}
```

What the Rust code above does: almost the same as the JavaScript, with three differences. `let mut total = 100`
has an extra `mut`, and that is what allows `total += 50`. `tax_rate` has no `mut`, so assigning to it again
does not compile: error code `E0384`. The strictest case is `cart`: in JavaScript an array declared with
`const` can still be `push`ed to, but in Rust a variable without `mut` cannot even `push`: error code `E0596`.
`cart.len()` is the length of the list, so the last line prints `1`.

> **💡 Analogy**
> A JavaScript `const` is like an address slip written in ink: the address on the slip cannot be changed, but
> you can still follow it and change what you find there. A Rust variable without `mut` is like a box with a
> seal on it: as long as the seal stays on, nobody may touch what is inside.
>
> In program terms: the address slip is the variable `cart`, which remembers where the array is; `push`
> changes the array itself, which is why JavaScript allows it; a `cart` without `mut` cannot even `push`, and
> "breaking the seal" means adding `mut` after `let`.

A JavaScript `const` array can still be changed, because `const` only stops you from pointing the variable at
another value; a Rust variable without `mut` cannot be changed, not even through a method (the few exceptions
are special types, Chapter 7.1). There is no `var` and no hoisting either: a variable exists only from its
`let` onwards, and using it one line too early is ``error[E0425]: cannot find value `name` in this scope``.
Variables are block-scoped, as in JavaScript.

### Shadowing

JavaScript refuses a second `let` with the same name in the same block, so you convert a value in place.
Rust allows the second `let`: from that line on, the name refers to the new variable. This is **shadowing**,
and the new variable may have a different type.

> **💡 Analogy**
> Picture a stack of folders that all have the same name. The new one goes on top: from then on, when you
> look something up by name, you always get the top one. The old one has not been thrown away; it is only
> hidden.
>
> In program terms: the folders are variables; "putting one on top" is writing another `let` with the same
> name; the hidden old variable still exists, but the name now refers to the new one.

```rust
// Rust — a new let with the same name shadows the old variable
const TAX_RATE: f64 = 0.08;                    // a const is computed at compile time; its type is required

fn main() {
    let price = "9.99";                        // price is a &str (borrowed text)
    let price: f64 = price.parse().unwrap();   // a new `price`, now an f64
    let price = price * (1.0 + TAX_RATE);      // shadow it again: still an f64
    println!("{price:.2}");                    // 10.79
}
```

What the Rust code above does: the first `price` is a piece of text, `"9.99"` (it has quotes, so it is text,
not a number). `price.parse()` parses that text into a number, so the second `price` is a decimal. The third
`price` is the price including tax. One name, three `let`s, and each line is a brand-new variable.

`"9.99".parse()` turns text into a number. The `: f64` is required: without it the compiler stops with
`error[E0284]: type annotations needed`, because `parse` can produce many number types. `.unwrap()` takes
the number out, or stops the program if the text was not a number (Chapter 9 shows the proper way). The
first line of the program declares a `const`, which is not "a variable that cannot change" (that is a plain
`let`): a `const` names a value that is already computed when the program is compiled, so it must have a
type, its name is written in `UPPER_SNAKE_CASE`, and it cannot be the result of a function that runs later.
An array length, for example, must be a `const` or a literal, never a `let`.

Shadowing has two more common uses; here is an example of each. First, the JavaScript way of using the same
name in different blocks.

```js
// JavaScript — an inner block may declare a variable with the same name; it disappears with the block
let score = 95;
{
  let score = "ninety-five";   // only inside this block is score a piece of text
  console.log(score);          // ninety-five
}
console.log(score);            // 95 — outside the block, it is the outer integer again

let total = 95;                // the same variable, only a new value: just assign
total = total + 5;
console.log(total);            // 100
```

Inside the block the inner `score` hides the outer one; when the block ends, the inner variable is gone and
`score` is the integer again. The second example needs no second variable: `total` keeps its type, so a plain
assignment is enough.

```rust
// Rust — shadowing follows blocks; to change a value use mut, to change a type you must shadow
fn main() {
    let score = 95;
    {
        let score = "ninety-five";     // inside this block, the new variable hides the outer score
        println!("{score}");           // ninety-five
    }
    println!("{score}");               // 95 — the block ends, and so does the shadowing

    let mut total = 95;                // the same variable, only a new value: use mut and assign
    total = total + 5;
    // total = "100";                  // ❌ error[E0308]: mismatched types (mutable does not mean the type can change)
    println!("{total}");               // 100

    let mut draft = String::from("hello");   // mutable at first, so text can be appended
    draft.push_str(", world");
    let draft = draft;                 // shadowed by a new, immutable variable: from this line on, nobody can change it
    // draft.push_str("!");            // ❌ error[E0596]: cannot borrow `draft` as mutable, as it is not declared as mutable
    println!("{draft}");               // hello, world
}
```

What the Rust code above does: the first example works exactly as in JavaScript. The new `score` in the inner
block hides the outer `score`, so `ninety-five` is printed inside the block; as soon as the block ends the new
variable is gone, and printing again gives `95`. In the second example `total` is meant to change its value
while staying the same variable, so it needs `mut`; but the commented-out line tries to turn it into text, and
not even `mut` can do that: **mutable means "the value can change", not "the type can change"**. To change the
type, write another `let`. The third example is a very common Rust idiom: `draft` is mutable at first, so
`push_str` can append to it; once it is finished, `let draft = draft;` shadows it with a new, immutable
variable. From that line on nobody can change it — as if the finished draft had been locked.

So remember two things. If a variable only needs a new value, use `mut` plus an assignment; to change the
type, or to "lock" a finished value into being immutable, use shadowing. A shadowing variable is valid only
inside its own block: as soon as the block ends, the name refers to the original variable again.

***

## Primitive Types

JavaScript has seven primitive types: `number`, `bigint`, `boolean`, `string`, `symbol`, `undefined` and
`null`. Rust has no `undefined`, `null` or `symbol`, it splits `number` into many integer and float types,
and it has a separate type for a single character.

> **📖 Glossary**
> - **Primitive types**: the most basic values of a language, not built out of other values.
> - **`number` / `bigint` / `boolean` / `symbol`**: several JavaScript primitive types. `number` holds
>   integers and decimals alike; `bigint` holds very large integers; `boolean` has only the two values
>   `true` and `false`; `symbol` is for labels that are unique.
> - **`undefined` / `null`**: the two JavaScript spellings of "there is no value here".
> - **Bit**: the smallest slot a computer stores numbers in; it can only be 0 or 1. 32 bits means 32 such
>   slots.
> - **Signed / unsigned**: a signed integer can be negative; an unsigned integer never is, so the same
>   number of bits holds a larger positive number.
> - **Precision**: how many significant digits a number keeps.

| JavaScript | Rust | What it is, and when to use it |
|---|---|---|
| `number` (whole) | `i32` | The default integer. From -2147483648 to 2147483647. Use it for ordinary whole numbers. |
| `number` (whole) | `i64` | A wider integer, up to about 9.2 × 10^18. Use it for timestamps and very large ids. |
| `number` (whole) | `u32` | Unsigned (never negative), up to 4294967295. Use it for values that cannot be negative, such as a user id. |
| `number` (whole) | `usize` | Unsigned and as wide as a memory address. `len()` returns it, and indexes use it. |
| `number` (decimal) | `f64` | The same IEEE 754 double as JavaScript's `number`. Use it for decimals. |
| `number` (decimal) | `f32` | A smaller float with fewer digits of precision. Use it only when a file format or a library asks for it. |
| `bigint` | `i128`, `u128` | Integers of 128 bits: `u128` goes up to about 3.4 × 10^38. A `bigint` has no upper limit. |
| `boolean` | `bool` | `true` or `false`. Nothing else counts as a `bool`. |
| a one-letter `string` | `char` | One Unicode scalar value in single quotes: `'A'`, `'é'`, `'😀'`. |
| `string` | `String`, `&str` | Two types, covered in the next part of this chapter. |

The letter in the name says signed (`i`) or unsigned (`u`); the number says how many bits the value takes.
The rest of the family is `i8`, `i16`, `u8`, `u16`, `u64` and `isize`; use them only when a file format or a library
requires exactly that size. `bool` has exactly the two values `true` and `false`, but there is no truthiness:
`if count` does not compile, so you write `if count != 0` or `if !items.is_empty()` (Chapter 4 goes into this).

### Integer Overflow

A JavaScript integer cannot overflow: past `Number.MAX_SAFE_INTEGER` (9007199254740991) a `number` just
loses precision silently (`2 ** 53 + 1 === 2 ** 53` is `true`). A Rust integer has a fixed size, so it has a
largest value, and Rust makes that visible.

> **📖 Glossary**
> - **Wrap around**: after an overflow, the number starts again at the other end of the range, like an
>   odometer rolling back to 0.
> - **Build**: the process of turning code into a program that can run. `cargo run` or `cargo build` makes
>   a **debug build**, the one for everyday development: it does extra checks while the program runs, such
>   as stopping the program when an integer overflows. `cargo run --release` makes a **release build**, the
>   one for publishing: it is faster, but without those extra checks.
> - **Panic**: Rust's name for a crash: the program prints a message and quits.
> - **`Option` / `None`**: a "box that may or may not hold something" type. With something in it, it is
>   `Some(value)`; empty, it is `None`. Rust uses it in place of `null` and `undefined`.

> **💡 Analogy**
> An old-fashioned car's odometer has only so many digits. When it reaches the end, the next turn rolls it
> back to 0 and it starts over. A counter with only a few slots does the same: fill it up and add more, and
> it "rolls over". A Rust integer is a counter with a fixed number of slots, just like that.
>
> In program terms: the number of digits on the odometer is the number of bits of the type (`u32` has 32);
> "rolling over" is called wrapping around, and it is what happens in a release build. In a debug build
> there is also someone watching the counter while the program runs and calling a halt the moment it passes
> the limit: that someone is the overflow check the compiler adds to the program automatically, and the
> moment it finds a problem it makes the program panic.

```rust
// Rust — uncomment the line marked ❌, then run the program
fn main() {
    let max = i32::MAX;                        // 2147483647, the largest i32
    println!("{:?}", max.checked_add(1));      // None — the result does not fit, so the overflow becomes a value
    let mut population = 1_000_000_000_u32;    // one billion
    for _ in 0..10 {                           // ten times; `_` ignores the counter (loops: Chapter 4)
        // population = population + population;   // ❌ a debug build panics at the third doubling
    }
    println!("{population}");                  // 1000000000 for now; the `mut` warning disappears when you uncomment
}
```

What the Rust code above does: `i32::MAX` is the largest value an `i32` can hold, 2147483647.
`max.checked_add(1)` is "addition with a check": it gives the number if the result fits, and `None` if it
does not. Then `population` is set to one billion; the loop below is meant to double it ten times, but the
doubling line is commented out, so for now only `1000000000` is printed.

`None` is the empty value of `Option`, the type Rust uses instead of `null` and `undefined` (Chapter 6).
Every integer type also has `wrapping_add` (wrap around on purpose) and `saturating_add` (stop at the
maximum), so an overflow is always a value you can handle. A plain `+` behaves differently in the two kinds
of build. In a **debug build** (`cargo run`, `cargo build`) the program stops with a **panic**: Rust's word
for a crash that prints a message and quits. Here the message is `attempt to add with overflow`. In a
**release build** (`cargo run --release`) the value wraps around silently to the other end of the range,
and the program prints `1797783552`. The population grows inside a loop, so the compiler cannot tell in
advance; when it *can* see an overflow, it refuses to compile: `let next = i32::MAX + 1;` gives
`error: this arithmetic operation will overflow` when you build or run (`cargo check` alone does not
report it).

That code only tried `checked_add`: with a check, giving `None` when the result does not fit. Together with
`wrapping_add` and `saturating_add` from the paragraph above, that makes three ways of dealing with an
overflow, each a method with its own attitude. A JavaScript `number` has no fixed size and does not overflow,
so it has no such methods; for the same effect, you have to do it yourself.

```js
// JavaScript — number has no fixed size and does not overflow; to "wrap around" or "stop at the top", do it yourself
let listeners = 2_000_000_000;
listeners += 500_000_000;
console.log(listeners);                        // 2500000000 — number can hold it: nothing happened
console.log(listeners | 0);                    // -1794967296 — bitwise operators work on 32-bit signed integers: it wrapped around
console.log(Math.min(2147483647, listeners));  // 2147483647 — to "stop at the top": write it yourself
console.log(Number.isSafeInteger(listeners));  // true — number's "check" only asks whether precision is lost
```

`| 0` makes JavaScript treat the number as a 32-bit signed integer, so the value wraps around to the negative
end — the effect of Rust's `wrapping_add`. `Math.min` caps the value at 2147483647, which is what
`saturating_add` does.

```rust
// Rust — the same addition, three ways of dealing with an overflow
fn main() {
    let listeners = 2_000_000_000_i32;                      // 2 billion: not far below the i32 limit of 2147483647
    println!("{:?}", listeners.checked_add(10));            // Some(2000000010) — with a check: it fits, so it gives the result
    println!("{:?}", listeners.checked_add(500_000_000));   // None — with a check: it does not fit, so it gives None
    println!("{}", listeners.saturating_add(500_000_000));  // 2147483647 — saturating: stops at the maximum
    println!("{}", listeners.wrapping_add(500_000_000));    // -1794967296 — wrapping: starts again at the other end of the range
}
```

What the Rust code above does: `listeners` is an `i32` of 2 billion. Adding 10 still fits, so
`checked_add(10)` gives `Some(2000000010)`. Adding 500 million does not fit, and the three ways give three
results: `checked_add` gives `None` and leaves "what now?" to you; `saturating_add` stops at the maximum,
`2147483647`; `wrapping_add` flips over to the negative end and gives `-1794967296` — exactly the number the
JavaScript line with `| 0` worked out. Subtraction and multiplication have the same family of methods, such
as `checked_sub`, `saturating_mul` and `wrapping_sub`; only the operation in the name changes.

Which one to pick? Use the plain `+` in everyday code: in a debug build an overflow makes the program panic on
the spot, and you notice at once. Switch only when you really want that effect. For values with an upper
limit, such as volume or brightness, use `saturating_…`; for numbers that are meant to cycle through a fixed
number of bits, such as checksums, use `wrapping_…`. To decide yourself what happens when a value does not
fit, use `checked_…`: the `None` it gives is waiting for you to handle it (Chapter 6).

### Integer Division and Floats

JavaScript has one `number` for whole numbers and decimals, and `/` is always float division (`7 / 2` is
`3.5`). Rust has separate types, so `7 / 2` depends on the types of the two values, and the two kinds
never mix by themselves. `f64` is the same IEEE 754 double as JavaScript's `number`.

```rust
// Rust — integers and floats are different types
fn main() {
    println!("{}", 7 / 2);               // 3 — integer division cuts off the decimals
    println!("{}", 7.0 / 2.0);           // 3.5 — both values are floats
    // println!("{}", 1 + 1.5);          // ❌ error[E0277]: cannot add a float to an integer
    println!("{}", 0.1 + 0.2);           // 0.30000000000000004 — f64 is the same IEEE 754 double as number
    println!("{}", 0.1 + 0.2 == 0.3);    // false
    let root = (-1.0_f64).sqrt();        // the square root of a negative number is NaN ...
    println!("{} {}", root.is_nan(), root == root);   // true false — ... and NaN is not equal to itself
}
```

What the Rust code above does: two integers divided, `7 / 2` gives `3` and the decimal part is simply gone;
two floats divided, `7.0 / 2.0` gives `3.5`. Adding the integer `1` and the float `1.5` does not compile.
`0.1 + 0.2` is not exactly `0.3` — a computer stores decimals as approximations, and JavaScript behaves in
exactly the same way. The last two lines: the square root of a negative number is not a number but `NaN` (Not
a Number). In Rust `NaN` occurs only in floats; the integer types cannot hold it. It also has a quirk: it is
not even equal to itself (`root == root` is `false`).

To mix the two kinds, convert first: `3 as f64 / 2.0` is `1.5`. `as` truncates towards zero, so `7.9 as i32`
is `7`. A float divided by zero is infinity, as in JavaScript (`10.0 / 0.0` is `inf`), but an integer divided
by zero is not: at run time it panics with `attempt to divide by zero`. Chapter 11 covers conversions.

Here is an example closer to a real project: working out an average score.

```js
// JavaScript — only one number: a whole number divided by a whole number still gives a decimal
const total = 250;
const count = 3;
console.log(total / count);                 // 83.33333333333333
console.log((total / count).toFixed(2));    // 83.33 — two decimal places; toFixed gives a string
console.log(total % count);                 // 1 — % is the remainder: 250 divided by 3 leaves 1
console.log(-7 / 2, -7 % 2, Math.trunc(-7 / 2));   // -3.5 -1 -3 — the division gives a decimal as usual; to drop the decimal part you call Math.trunc yourself
```

In JavaScript the division gives a decimal by itself and `%` gives the remainder; dropping the decimal part
is a separate call to `Math.trunc`.

```rust
// Rust — a whole number divided by a whole number gives a whole number; for a decimal, convert both sides to f64 first
fn main() {
    let total = 250;
    let count = 3;
    println!("{}", total / count);                    // 83 — both sides are integers: the decimal part is simply gone
    println!("{}", total as f64 / count as f64);      // 83.33333333333333 — convert to floats first, then divide
    println!("{:.2}", total as f64 / count as f64);   // 83.33 — two decimal places when printing
    println!("{}", total % count);                    // 1 — % is the remainder: 250 divided by 3 leaves 1
    println!("{} {}", -7 / 2, -7 % 2);                // -3 -1 — truncated towards zero; the remainder takes the sign of the dividend
}
```

What the Rust code above does: the same two integers divided, but `total / count` gives `83`. Both sides are
`i32`, so the result can only be an `i32`, and the decimal part is cut off — the average score is quietly
wrong. For an `f64` result you have to convert first: `total as f64` means "use the integer value of `total`
as a float"; only when both sides are floats is the whole expression calculated with floats. `%` is the
remainder too, and the results match JavaScript: `1` for the positive numbers, `-1` for the negative one.
`-7 / 2` gives `-3`, exactly JavaScript's `Math.trunc(-7 / 2)`: integer division cuts the decimal part off
towards zero, it does not round.

`as` is Rust's operator for converting between number types; the `3 as f64` you saw earlier is the same thing
(Chapter 11 has the details). Going from `i32` to `f64` loses nothing; going from a float to an integer
truncates: `7.9 as i32` is `7`, as seen above. Be careful when you move code over from JavaScript: wherever
"a whole number divided by a whole number is meant to give a decimal" — an average, a unit price, a
percentage — convert to floats before you divide.

### Type Inference

> **📖 Glossary**
> - **Type inference**: the compiler looks at the value you give and decides the variable's type for you.
> - **TypeScript**: a way of adding type annotations to JavaScript, with an extra check before the program
>   runs.
> - **Parameter**: the input a function receives.
> - **Literal**: a value written directly in the code, such as `5`, `9.99` or `"héllo"`.

TypeScript infers a type from the value you assign, and so does Rust: `let count = 5` is a `number` there
and an `i32` here. In both languages a parameter has no initial value to infer from, so you write its type.

```ts
// TypeScript — inferred from the initial value
let count = 5;         // number
function double(n) {   // ❌ error TS7006 (strict): Parameter 'n' implicitly has an 'any' type
  return n * 2;
}
```

```rust
// Rust — inferred from the initial value
fn double(n: i32) -> i32 {        // the parameter and the return type are always written out
    n * 2
}

fn main() {
    let count = 5;                // i32 — the default for a whole-number literal
    let price = 9.99;             // f64 — the default for a decimal literal (2.5_f32 picks another type)
    println!("{} {}", double(count), price);   // 10 9.99
}
```

What the Rust code above does: as in TypeScript, `let count = 5;` needs no type; the compiler sees that `5`
is an integer and settles on `i32`, and seeing that `9.99` is a decimal it settles on `f64`. But the
parameter of `double` is written `n: i32` (the type follows the colon), and the return type has to be written
after `->` as well: this function receives an integer and returns an integer. The last line prints `10 9.99`.

The same goes for every field of a struct (Chapter 5), where TypeScript has a property in an `interface`.
A variable keeps its type for its whole life: after `let mut count = 5;`, `count = "five";` is
`error[E0308]: mismatched types` (plain JavaScript allows it; TypeScript reports an error too). A Rust
function that returns a value must say so: `fn double(n: i32)` without `-> i32` does not compile.

***

## String Types: `String` vs `&str`

A JavaScript string is a sequence of 16-bit code units. Characters beyond the first 65536 Unicode code
points — most emoji among them — take two code units, a *surrogate pair*. So `length` and `[i]` count
code units, not characters. A Rust `String` is a growable buffer of UTF-8 bytes, in which a character
takes 1 to 4 bytes: `len()` counts bytes and `chars()` walks characters.

> **📖 Glossary**
> - **Unicode**: one big table that covers all the writing systems of the world.
> - **Code point**: the number Unicode gives each character; think of it as the character's "id number".
> - **Code unit**: a small slot of fixed size inside a string. In JavaScript each slot is 16 bits.
> - **Surrogate pair**: when a character is too big for one slot, two slots are joined to hold it.
> - **Byte**: a small unit of 8 bits; the basic unit in which a computer stores text.
> - **UTF-8**: a common way of storing characters as bytes. An English letter takes 1 byte, `é` takes 2,
>   and most emoji take 4.

> **💡 Analogy**
> Think of a string as a strip built from bricks, one brick per character, and the bricks have different
> lengths: `h` is a short brick, `é` is longer, and an emoji is the longest. To find "which brick is number
> n", you cannot calculate the position the way you could with equal-sized tiles; you have to count from the
> start, brick by brick.
>
> In program terms: the bricks are characters, and the length of a brick is the number of bytes it takes;
> "counting from the start" is what `chars().nth(n)` does. It is also the reason a Rust string cannot use
> `[i]` to fetch the ith character the way an array does.

```js
// JavaScript — a string is a list of UTF-16 code units
const greeting = "héllo";
console.log(greeting.length);               // 5
console.log("😀".length);                   // 2 — one emoji, two code units
console.log(JSON.stringify("😀"[0]));       // "\ud83d" — half of the emoji
// greeting[0] = "H";                       // ❌ TypeError in strict mode: Cannot assign to read only property '0'
```

```rust
// Rust — a String is UTF-8: len() counts bytes, chars() walks characters
fn main() {
    let greeting = String::from("héllo");
    println!("{}", greeting.len());               // 6 — é takes two bytes in UTF-8
    println!("{}", greeting.chars().count());     // 5 — the number of characters
    println!("{:?}", greeting.chars().nth(1));    // Some('é') — nth returns an Option
    let emoji: char = '😀';                       // a char is one Unicode scalar value
    println!("{}", emoji.len_utf8());             // 4 — the bytes it takes inside a string
    // let first = greeting[0];                   // ❌ error[E0277]: the type `str` cannot be indexed by `{integer}`
}
```

What the Rust code above does: `String::from("héllo")` makes a `String` from a piece of text. `greeting.len()`
prints 6, because `h`, `l`, `l` and `o` take 1 byte each and `é` takes 2; `chars().count()` counts characters
and prints 5. `chars().nth(1)` means "count from the start up to character number 1" (counting from 0, so
the second one), and the result comes wrapped in `Some('é')` — it may also find that there are not that many
characters, which is why it gives an `Option`. `'😀'` is written in single quotes, so it is a `char`, and it
takes 4 bytes inside a string. The last line is commented out: fetching the first character with `greeting[0]`
does not compile.

There is no `[i]` for a Rust string, because finding the nth character means walking the bytes first:
`chars().nth(n)` does exactly that, and `for c in text.chars()` visits every character (loops: Chapter 4). A
slice (a part cut out of a string) such as `&greeting[0..3]` cuts bytes (here `"hé"`, because `é` takes two
of them), so it must start and end between characters, or it panics. Chinese characters work the same way: a
common Chinese character takes 3 bytes in UTF-8, so `"你好".len()` is `6`, while `"你好".length` is `2` in
JavaScript. `&"你好"[0..3]` cuts out `"你"`; written as `&"你好"[0..1]`, the cut lands in the middle of a
character, the program panics, and the message begins `end byte index 1 is not a char boundary`: byte 1 is
not the boundary between two characters. A `char` is not a one-letter string and not a byte: it is one
**Unicode scalar value** — a single, complete character number in the Unicode table, which does not count a
half cut out of a surrogate pair — written with single quotes, and it takes 4 bytes on its own. JavaScript
has no separate character type: `"A"` is a string of length 1. In Rust `"A"` is a `&str` and `'A'` is a
`char`, and giving one where the other is expected is a compile error (``expected `char`, found `&str` ``).

### `String` Owns Its Text, `&str` Borrows It

> **📖 Glossary**
> - **Ownership**: in Rust, every value has exactly one owner. The owner has the say: only the owner decides
>   when a value is no longer needed.
> - **Borrow**: using a value without touching who owns it — you only borrow it from the owner for a while.
>   It has to be given back afterwards, and the thing still belongs to the owner.
> - **Reference**: a signpost that says "the thing is over there"; it is not the thing itself. `&` is the
>   symbol for taking a reference.
> - **String literal**: a piece of text written directly in the code, in quotes, such as `"Hello"`.

Rust has two main string types. A `String` owns a buffer of UTF-8 bytes and can grow and change. A `&str`
is a **borrowed** view of text that belongs to someone else: a string literal, or a `String`. The `&`
means "let me borrow the value; I will not take it" — Chapter 7 explains references in depth.

> **💡 Analogy**
> A `String` is like a notebook you bought yourself: you can add pages and write in it as much as you like,
> because it is yours. A `&str` is like a page of notes borrowed from a classmate: you can only read it, not
> change it, and you hand it back when you are done; the page still belongs to them.
>
> In program terms: the notebook is a `String`, which manages its own place for storing the text; the
> borrowed page is a `&str`, which only points at text somewhere else and owns nothing; `&` is the act of
> "borrowing".

```rust
// Rust — String owns its text, &str borrows it
fn main() {
    let owned: String = String::from("Hello");   // a String owns its buffer
    let view: &str = &owned;                     // borrow the String as a &str
    let copy: String = "World".to_string();      // make an owned String from a &str
    println!("{view} {copy}");                   // Hello World
}
```

What the Rust code above does: `owned` is a `String` holding `"Hello"`, and it is the owner of that text. The
`&` in front of `&owned` means "borrow", so `view` becomes a `&str` that points at the text inside `owned` —
`owned` is still the owner. `"World"` is only a piece of text written in the code (a `&str`);
`.to_string()` makes a new `String` from it, called `copy`. The output is `Hello World`.

Which one to use: a function that only reads text takes `&str`, which accepts a literal and a `String`
passed as `&name`; a value that you build up or change, and a field of a struct (Chapter 5), uses
`String`. `let text = "…"` gives a `&str`; call `.to_string()` or `String::from(…)` when you need a `String`.

### Building Strings

A template literal such as `` `${item} costs $${price}!` `` becomes the `format!` macro in Rust. It takes
a format string with the same `{name}` placeholders as `println!`, and it returns a `String`.

A macro is "code that writes code", with a `!` after its name; for now it is enough to know `format!` as a
tool for joining text. In `` `$${price}` `` the `${price}` is the placeholder, and the `$` in front of it is
just the price's dollar sign; it is the same in the Rust format string, where `$` is a plain character and
`{price}` is filled in.

```rust
// Rust — format! is the template literal
fn main() {
    let item = "milk";
    let price = 1.5;
    let message = format!("{item} costs ${price}!");      // a String; format! only borrows its arguments
    let mut basket = String::from("apple");               // start with an owned String ...
    basket.push_str(", bread");                           // ... and append a &str
    let shout = basket.to_uppercase() + "!";              // + appends a &str to a String
    println!("{message} | {basket} {shout}");             // milk costs $1.5! | apple, bread APPLE, BREAD!
    // let broken = "1" + 1;                              // ❌ error[E0369]: cannot add `{integer}` to `&str`
}
```

What the Rust code above does: `format!` fills the values of `item` and `price` into the `{item}` and
`{price}` positions and gives a `String`: `milk costs $1.5!`. `basket` starts as `"apple"`, and `push_str`
appends `", bread"` to it, making `apple, bread`. `to_uppercase()` turns it all into capitals and gives a new
`String`, to which `+` appends a `"!"`, so `shout` is `APPLE, BREAD!`. The last line is commented out: in
Rust, adding the text `"1"` and the number `1` is a compile error; these two things cannot be added directly.

`+` moves the `String` on its left: after `let full = basket + "!";` the variable `basket` can no longer be
used (Chapter 7). `format!` only borrows its arguments, so prefer it.

### Finding, Splitting and Replacing

JavaScript strings come with a long list of methods. The Rust `String` and `&str` have them too, and many even
share the names. Take "tidying up an email address typed by a user" as the example.

```js
// JavaScript — working on an email address: trim, lowercase, search, split, replace
const raw = "  Ada@Example.COM  ";
const email = raw.trim().toLowerCase();
console.log(email.length);                        // 15
console.log(email.startsWith("ada"));             // true
console.log(email.includes("@"));                 // true
console.log(email.indexOf("@"));                  // 3 — @ is at position 3 (counting from 0); -1 when it is not found
console.log(email.split("@"));                    // [ 'ada', 'example.com' ]
console.log(email.replace("example", "school"));  // ada@school.com
const id = 42;
console.log(`user-${id}@${email}`, String(id));   // user-42@ada@example.com 42 — a number inside text: it becomes text automatically
```

`indexOf` gives a plain `3`, or `-1` when it finds nothing; `split` hands over an array straight away; and a
number slides into a template literal by itself. Keep those three in mind: Rust does each of them a little
differently.

```rust
// Rust — the same steps: most of the names are the same
fn main() {
    let raw = "  Ada@Example.COM  ";
    let email = raw.trim().to_lowercase();         // both methods return new text: raw itself does not change
    println!("{}", email.len());                   // 15 — the number of bytes; this text is all English letters, so also the number of characters
    println!("{}", email.starts_with("ada"));      // true
    println!("{}", email.contains('@'));           // true — looking for a character: single quotes
    println!("{:?}", email.find('@'));             // Some(3) — found: @ starts at byte 3
    println!("{:?}", email.split('@').collect::<Vec<_>>());   // ["ada", "example.com"] — collect the pieces into a list
    println!("{}", email.replace("example", "school"));       // ada@school.com
    let id = 42;
    println!("user-{id}@{email} {}", id.to_string());         // user-42@ada@example.com 42 — a number inside text
}
```

What the Rust code above does: again `trim()` plus `to_lowercase()`, which gives an all-lowercase `String`.
The lines after that correspond to JavaScript one by one: `len()`, `starts_with`, `contains`, `find`,
`split`, `replace`, almost all with the same names. Two results look different. `find('@')` prints `Some(3)`,
not a bare `3`: since the character may not be found, the answer comes wrapped in an `Option`. `split('@')`
has an extra `.collect::<Vec<_>>()` after it: Rust's `split` does not hand over a list directly but one piece
at a time, and `collect()` gathers them into a `Vec` (a list, Chapter 5). The last line puts the number `id`
straight into the placeholder `{id}` (written just as in `format!`) and also turns it into text with
`to_string()`, printing `user-42@ada@example.com 42`.

Remember three points, and the pitfalls are easy to avoid.

- `find` counts **bytes**, not characters. This text is all English letters, one byte per character, so the
  positions match what JavaScript counts; with an accented letter or an emoji, the two no longer agree.
- None of these methods **change the original text**. `raw` is still `"  Ada@Example.COM  "`; `trim()` and
  `to_lowercase()` return new text. Only a `String` can be changed in place, as `push_str` did earlier, and
  the variable has to be `mut`.
- Rust does not convert between numbers and text on its own. In JavaScript `` `${id}` `` and `String(id)`
  turn a number into text just like that; in Rust you either put the number into a `format!` placeholder or
  call `.to_string()`. The other direction — text into a number — needs `parse` (seen in the shadowing
  example at the start of this chapter), and you have to tell it which kind of number: write the type on the
  variable (`let n: i32 = …`) or write `parse::<i32>()`, read as "parse into an `i32`".

The details of conversions are in Chapter 11. Two sentences are enough for now: number into text, use
`format!` or `to_string()`; text into number, use `parse()`.

***

## Printing Values

> **📖 Glossary**
> - **Format string**: a piece of text with placeholders, such as `"Price: {price}"`; the placeholders are
>   replaced by the values that follow.
> - **Placeholder**: an empty slot left in a format string to be filled in, such as `{}` or `{price}`.
> - **Tuple**: several values tied together into one value, such as `("milk", 1.5)`.
> - **Standard output / standard error**: the two channels a program prints text to. Where `println!`
>   normally prints is called standard output; the other is called standard error (stderr), where a program
>   usually sends messages that report problems and debugging output, so that they do not get mixed up with
>   the normal output.

`console.log` accepts anything and joins its arguments with spaces: `console.log("Price:", 1.5)` prints
`Price: 1.5`. `println!` takes a **format string** whose `{}` placeholders are replaced by the arguments
in order, or by the variable named inside the braces.

> **💡 Analogy**
> A format string is like a fill-in-the-blank exercise sheet: `{}` is a blank with no name on it, and the
> values that follow are filled in one by one, in order; `{price}` is a blank with a name on it, and only
> the variable with that name goes in.
>
> In program terms: the exercise sheet is the first argument of `println!`; the values that go into the
> blanks are the arguments after it.

```rust
// Rust — println! takes a format string
fn main() {
    let price = 1.5;
    let pair = ("milk", price);
    println!("Price: {price}, or {:.2}", price);      // Price: 1.5, or 1.50
    // println!("{}", pair);                          // ❌ error[E0277]: `(&str, {float})` doesn't implement `std::fmt::Display`
    println!("{:?}", pair);                           // ("milk", 1.5)
    println!("{}", dbg!(price * 4.0));                // dbg! prints the value to stderr and returns it: 6
}
```

What the Rust code above does: `price` is `1.5`; `pair` is a tuple that ties `"milk"` and `1.5` together. In
the first line `{price}` is replaced by the value of the variable `price`, and `{:.2}` by the `price` after
it, keeping two decimals, so `Price: 1.5, or 1.50` is printed. Printing `pair` with `{}` does not compile;
`{:?}` does, and prints `("milk", 1.5)`. `dbg!(price * 4.0)` first reports the value it works out to
standard error, then returns that value unchanged for `println!` to print, so `6` is printed here.

> **💡 Analogy**
> `Display` is like the receipt a shop prints for a customer: only the numbers the customer should see.
> `Debug` is like the warehouse's internal list, which also writes down details such as quotation marks and
> decimal points, so that the staff can check them.
>
> In program terms: the customer's receipt is the `{}` format, named Display; the internal list is the
> `{:?}` format, named Debug.

`{}` formats a value for the reader (**Display**): plain text. `{:?}` formats it for the programmer (**Debug**):
strings get quotes, a float keeps its decimal point (`1.0`, not `1`), and your own structs need
`#[derive(Debug)]` above them (Chapter 5); `{:#?}` prints the same over several indented lines. Inside the
braces, `:` starts a specification: `{:.2}` rounds to two decimals, `{:>10}` right-aligns in ten characters,
`{:<10}` left-aligns, `{:^10}` centres, and `{{` prints a literal `{`. `dbg!(expression)` prints the file,
the line, the source text of the expression and its value — like `console.log("price", price)` with the line
number added — writes to standard error, and returns the value, so you can wrap it around a value inside a
larger expression; take it out again once the bug is found. `print!` is `println!` without the line break,
and `eprintln!` writes to standard error.

## Comments and Documentation

> **📖 Glossary**
> - **Comment**: a note for the people who read the code; the computer ignores it.
> - **JSDoc**: a special kind of comment in JavaScript, written above a function and starting with `/**`,
>   used to describe the parameters and the return value.
> - **Doc comment**: a comment written with `///` in Rust, meant for generating documentation
>   automatically.
> - **Markdown**: a simple markup language for formatting text.
> - **HTML**: the format of web pages, which a browser can display directly.
> - **Module**: a group of related code kept together.

The everyday comment is `//` in both languages, and both have `/* … */` block comments (in Rust they may
nest). Where JavaScript documents a function with a JSDoc comment (`/** … @param {number} x … */`),
Rust uses `///` doc comments.

```rust
// Rust — a line comment, a block comment and a doc comment

/* A block comment, which may /* contain another */ one. */

/// Converts degrees Celsius to degrees Fahrenheit.
///
/// The text is Markdown; `cargo doc` turns it into HTML pages.
fn to_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}

fn main() {
    println!("{}", to_fahrenheit(100.0));   // 212
}
```

What the Rust code above does: at the top is a block comment with another block comment nested inside it;
both levels are legal. Then comes a doc comment, which describes the function `to_fahrenheit` right below
it. That function converts degrees Celsius to degrees Fahrenheit; `main` calls it with `100.0`, and `212`
is printed.

A `///` comment documents the item right below it, and `//!` documents the whole module. In a library
crate, the code examples inside doc comments are compiled and run as tests by `cargo test`. `cargo doc`
builds HTML pages like those of the standard library at https://doc.rust-lang.org/std/ (Chapter 8 covers it).

### Common Mistakes

Most errors in this chapter come down to two things.

**Mistake 1: you want to change a variable and forget `mut`.**

```rust,ignore
// Rust — ❌ the score should be updated, but score is not declared mutable
fn main() {
    let score = 95;
    score += 5;
    println!("{score}");
}
```

```text
error[E0384]: cannot assign twice to immutable variable `score`
 --> src/main.rs:4:5
  |
3 |     let score = 95;
  |         ----- first assignment to `score`
4 |     score += 5;
  |     ^^^^^^^^^^ cannot assign twice to immutable variable
  |
help: consider making this binding mutable
  |
3 |     let mut score = 95;
  |         +++
```

You do not need to read the whole message; look at four places. The first line is the conclusion:
``cannot assign twice to immutable variable `score` ``. The `-----` line in the middle is drawn under `score`
on the line `let score = 95;`, and next to it "first assignment" means "the first assignment is here". The
`^^^^^` points at `score += 5;`, the line where it went wrong. The most useful part is the `help` at the
bottom: the compiler gives the fix straight away — change that line to `let mut score = 95;`, and the `+++`
are the three characters it suggests you add, that is, `mut`.

```rust
// Rust — ✅ with mut, the score can change
fn main() {
    let mut score = 95;
    score += 5;
    println!("{score}");   // 100
}
```

With `mut` added, the program prints `100`. Whenever you see `E0384`, first find the line the arrow points at,
then look at the suggestion under `help`; that is nearly always enough to fix it.

**Mistake 2: you calculate with an integer and a float directly.**

```rust,ignore
// Rust — ❌ the count is an integer and the price is a float: the two types cannot be multiplied directly
fn main() {
    let count = 3;
    let price = 1.5;
    let total = count * price;
    println!("{total:.2}");
}
```

```text
error[E0277]: cannot multiply `{integer}` by `{float}`
 --> src/main.rs:5:23
  |
5 |     let total = count * price;
  |                       ^ no implementation for `{integer} * {float}`
  |
  = help: the trait `Mul<{float}>` is not implemented for `{integer}`
  = help: the following other types implement trait `Mul<Rhs>`:
            `&f128` implements `Mul<f128>`
            `&f128` implements `Mul`
            `&f16` implements `Mul<f16>`
            `&f16` implements `Mul`
            `&f32` implements `Mul<f32>`
            `&f32` implements `Mul`
            `&f64` implements `Mul<f64>`
            `&f64` implements `Mul`
          and 57 others
```

This message looks long, but the first line says it all: ``cannot multiply `{integer}` by `{float}` ``. The
arrow points at the `*` between the two numbers, and the line `no implementation` below it says that Rust
has no "integer times float" operation. The long list under `help` names some other types that can be
multiplied, such as a float `f64` by a float `f64`; integer and float are not among them, and you need not
understand it yet. The way to read it is the same as before: the first line first, then the code the arrow
points at.

```rust
// Rust — ✅ convert the integer to a float first, then multiply
fn main() {
    let count = 3;
    let price = 1.5;
    let total = count as f64 * price;
    println!("{total:.2}");   // 4.50
}
```

Once `count` is a float, the expression is calculated with floats and prints `4.50`. Another fix is to write
`count` as a float from the start (`let count = 3.0;`). People coming from JavaScript step into this pitfall
particularly easily, because in JavaScript `3 * 1.5` is the most natural thing in the world. In the same
way, two different integers (say `u8` and `i32`) cannot be added directly either; convert them to the same
type first.

One more error is also a type mismatch, but for a reason that has nothing to do with integers and floats:
`let n: i32 = "42".parse();` reports `E0308` (mismatched types), because `parse` does not return a number but
a `Result` (Chapter 9: it holds either the successful result or the reason for the failure). The `.unwrap()`
in the shadowing example at the start of this chapter is the step that takes it apart and gets the number
out.

### Going Deeper: Why `0.1 + 0.2` Is Not `0.3`

> **📖 Glossary** (terms of this section)
> - **Error**: the small amount by which a calculated result differs from the right answer.
> - **Absolute value**: the size of a number regardless of its sign; the absolute value of −3 is 3.
>   `x.abs()` computes it.
> - **Binary**: the way a computer counts, using only the digits 0 and 1.

> **💡 Analogy**
> Measuring a pencil with a ruler. If the ruler is marked only in whole centimetres, the length can only be
> rounded to the nearest mark: a 7.4 cm pencil goes down as 7 cm. A ruler with finer marks makes the error
> much smaller, but even the finest ruler has a smallest mark, and whatever does not land exactly on a mark
> still has to be rounded to "the nearest one". The "ruler" a computer uses to store decimals is marked in
> binary fractions: a half, a quarter, an eighth, and so on. A half (`0.5`) and a quarter (`0.25`) land
> exactly on marks; a tenth (`0.1`) lands on no mark at all and has to be rounded to the nearest one.
>
> In program terms: the ruler is `f64`, the same as JavaScript's `number`; the marks are the binary decimal
> places; the tiny bit added by rounding to the nearest mark is exactly the amount by which `0.1 + 0.2` is
> larger than `0.3`.

It was said above that `0.1 + 0.2` is not `0.3`. That is not a defect of Rust, nor of JavaScript; it follows
from how decimals are stored in a computer. A computer counts in binary, and it can store only "binary
fractions" exactly: fractions whose denominator is a power of 2. `0.1` is one tenth, and written in binary it
is `0.0001100110011…`, where the `0011` repeats for ever and never ends. An `f64` has only 64 bits, so it can
keep only the first stretch of it; what is stored is really a number very close to `0.1` but not equal to it.
The same goes for `0.2`. Add two numbers that are each off by a tiny bit, and the result is a tiny bit more
than `0.3`. JavaScript's `number` and Rust's `f64` use the same storage scheme, so both languages have this
defect in exactly the same form, and Rust does not fix it for you.

```js
// JavaScript — two common remedies: when comparing, ask "is the difference small enough"; for money, count in integers
const price = 0.1;
const tax = 0.2;
const sum = price + tax;
console.log(sum, sum === 0.3);                      // 0.30000000000000004 false
console.log(Math.abs(sum - 0.3) < Number.EPSILON);  // true — remedy 1: do not ask "equal?", ask "is the difference small enough?"
console.log(1.15 * 100);                            // 114.99999999999999 — multiplying by 100 cannot be trusted blindly either
const cents = Math.round(price * 100) + Math.round(tax * 100);   // remedy 2: money is counted in "cents", with integers
console.log(cents, (cents / 100).toFixed(2));       // 30 0.30
```

So compare with a tolerance instead of `===`, and keep money in integer cents, rounding before you turn a
float into an integer.

```rust
// Rust — f64 is the same kind of decimal as number: same defect, same remedies
fn main() {
    let sum: f64 = 0.1 + 0.2;
    println!("{}", sum == 0.3);                                 // false — Rust is just as imprecise
    println!("{}", (sum - 0.3).abs() < f64::EPSILON);           // true — remedy 1: check whether the absolute difference is small enough
    println!("{}", 1.15 * 100.0);                               // 114.99999999999999 — so round first, then turn it into an integer
    let price: f64 = 0.1;
    let tax: f64 = 0.2;
    let cents = (price * 100.0).round() as i64 + (tax * 100.0).round() as i64;   // remedy 2: money is counted in "cents"
    println!("{cents} {:.2}", cents as f64 / 100.0);            // 30 0.30
    println!("{}", 0.5 + 0.25);                                 // 0.75 — a half plus a quarter: exactly on a mark, so it is exact
}
```

What the Rust code above does: exactly the same as in JavaScript. `sum == 0.3` is `false`; comparing the
absolute difference instead, `(sum - 0.3).abs() < f64::EPSILON` is `true` — `f64::EPSILON` and JavaScript's
`Number.EPSILON` are the same number. `1.15 * 100.0` is `114.99999999999999` again. So before turning it
into an integer, call `.round()` first (which gives 115) and then make it an integer with `as i64`;
truncating directly would give 114. The second half is remedy 2: cents are kept as integers, `10 + 20`
gives `30`, and only when printing are they converted back into whole units. The last line, `0.5 + 0.25`,
is exact, because a half and a quarter both land exactly on the marks of the ruler.

So there are three rules.

- Do not compare two calculated decimals with `==`; check whether their difference is small enough instead.
  `f64::EPSILON` suits numbers close to 1; for numbers that are very large or very small, pick a suitable
  idea of "small enough" yourself.
- Do not store or calculate money directly in `f64`: keep it as an integer number of cents, and convert it
  back to whole units only when you display it.
- `{:.2}` (JavaScript's `toFixed(2)`) only makes the printed result keep two decimal places; the value in the
  variable does not change at all. The screen shows `0.30`, but the variable still holds the original number
  with its error.

> 📌 **See also**: [Ch. 4 — Control Flow](ch04-control-flow.md) replaces truthiness with plain `bool` conditions, [Ch. 7 — Ownership and Borrowing](ch07-ownership-and-borrowing.md) explains owning and borrowing, and [Ch. 11 — From and Into Traits](ch11-from-and-into-traits.md) covers conversions.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Temperature Converter</strong> (click to expand)</summary>

**Challenge**: Write `fn celsius_to_fahrenheit(celsius: f64) -> f64` and the reverse
`fahrenheit_to_celsius`, and print two lines with them.

1. The formulas: °F = °C × 9/5 + 32 and °C = (°F − 32) × 5/9. Write `9.0` and `5.0`, not `9` and `5`.
2. Put `37.0` in a `const` named `BODY_TEMPERATURE` and print `37.0 C = 98.6 F`; then print `98.6 F = 37.0 C`
   from the literal `98.6`. Both lines show exactly one decimal.

<details>
<summary>🔑 Solution</summary>

```rust
fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}

fn fahrenheit_to_celsius(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) * 5.0 / 9.0
}

fn main() {
    const BODY_TEMPERATURE: f64 = 37.0;
    println!("{:.1} C = {:.1} F", BODY_TEMPERATURE, celsius_to_fahrenheit(BODY_TEMPERATURE));
    println!("{:.1} F = {:.1} C", 98.6, fahrenheit_to_celsius(98.6));
}
```

**Key takeaway**: `f64` arithmetic needs float literals; `{:.1}` rounds the printed value without touching the number.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: A Formatted Receipt</strong> (click to expand)</summary>

**Challenge**: Build a receipt as one `String` and print it: a `RECEIPT` line, three item rows, a line of
17 `-`, then the total row with 8 % tax added. Every price has two decimals and is right-aligned.

1. Write `fn line(name: &str, price: f64) -> String` that returns one row: the name fills 10 characters
   on the left, the price 7 on the right with two decimals, then a line break (`\n`). Use `format!`.
2. Join the rows with `push_str`, and put the tax rate in a `const`.

<details>
<summary>🔑 Solution</summary>

```rust
fn line(name: &str, price: f64) -> String {
    format!("{name:<10}{price:>7.2}\n")   // name on the left, price on the right, then a line break
}

fn main() {
    const TAX_RATE: f64 = 0.08;
    let total = (1.5 + 2.25 + 3.1) * (1.0 + TAX_RATE);
    let mut receipt = String::from("RECEIPT\n");
    receipt.push_str(&line("milk", 1.5));        // push_str takes a &str; a &String is accepted too
    receipt.push_str(&line("bread", 2.25));
    receipt.push_str(&line("eggs", 3.1));
    receipt.push_str(&"-".repeat(17));
    receipt.push('\n');
    receipt.push_str(&line("total", total));
    println!("{receipt}");
}
```

**Key takeaway**: `format!` with `{:<10}` and `{:>7.2}` lines up columns like `padEnd` and `padStart` in JavaScript.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Keep Money in Cents</strong> (click to expand)</summary>

**Challenge**: A cash register program keeps all its money in cents (`u32` integers) internally and converts
to yuan only when printing. Money calculated that way never has an error like the one in `0.1 + 0.2`.

1. Write `fn yuan(cents: u32) -> f64`: convert cents into yuan (with `as f64`).
2. Write `fn receipt(name: &str, price: u32, quantity: u32) -> String`: it returns one line of a receipt, of
   the form `milk x2 = 3.00 yuan`. The subtotal is price × quantity: work out the "cents" with integers
   first, and only then call `yuan` to convert into yuan, keeping two decimals.
3. Call it in `main` for three items: milk 150 cents × 2, bread 250 cents × 1, egg 30 cents × 6. Work out and
   print the grand total too, of the form `total = 7.30 yuan`.

<details>
<summary>🔑 Solution</summary>

```rust
fn yuan(cents: u32) -> f64 {
    cents as f64 / 100.0                  // the integer becomes a float, and is then counted in yuan
}

fn receipt(name: &str, price: u32, quantity: u32) -> String {
    let subtotal = price * quantity;      // the subtotal is worked out with integers first, in cents
    format!("{name} x{quantity} = {:.2} yuan", yuan(subtotal))
}

fn main() {
    println!("{}", receipt("milk", 150, 2));    // milk x2 = 3.00 yuan
    println!("{}", receipt("bread", 250, 1));   // bread x1 = 2.50 yuan
    println!("{}", receipt("egg", 30, 6));      // egg x6 = 1.80 yuan
    let total = 150 * 2 + 250 * 1 + 30 * 6;     // the grand total, in cents too
    println!("total = {:.2} yuan", yuan(total));   // total = 7.30 yuan
}
```

**Key takeaway**: keep money as integers (cents) and the error has nowhere to hide: integer multiplication
does not quietly drop decimals. Only at the very end, when displaying, does `as f64` turn it into yuan. One
warning: integers can overflow too. A `u32` holds at most 4294967295 cents, about 42.95 million yuan. To
record larger amounts, switch to `u64`.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Tidy and Mask an Email Address</strong> (click to expand)</summary>

**Challenge**: An email address typed by a user often has extra spaces and mixed case. Write one function that
tidies it up, and another that masks the user name in front of the `@` with asterisks.

1. Write `fn tidy(raw: &str) -> String`: trim the spaces from both ends and make everything lowercase
   (`trim`, `to_lowercase`).
2. Write `fn mask(email: &str) -> String`: keep the `@` and the domain after it, and replace the part before
   the `@` with the same number of `*`. Hint: `email.find('@')` gives the position of the `@`, wrapped in an
   `Option`; take it out with `.unwrap()`. `&email[..at]` is the part before the `@`, `&email[at..]` is the
   part from the `@` to the end, and `"*".repeat(n)` gives `n` asterisks.
3. In `main`, call `tidy` on `"  Ada@Example.COM "` and then `mask` on the result; print two lines:
   `ada@example.com` and `***@example.com`.

<details>
<summary>🔑 Solution</summary>

```rust
fn tidy(raw: &str) -> String {
    raw.trim().to_lowercase()             // returns the tidied new text; raw itself does not change
}

fn mask(email: &str) -> String {
    let at = email.find('@').unwrap();    // the byte where @ starts; here we assume @ is always there (Chapter 6 covers what to do when it is not)
    let name = &email[..at];              // the part before the @
    format!("{}{}", "*".repeat(name.len()), &email[at..])   // replace it with the same number of bytes' worth of asterisks
}

fn main() {
    let email = tidy("  Ada@Example.COM ");
    println!("{email}");                  // ada@example.com
    println!("{}", mask(&email));         // ***@example.com
}
```

**Key takeaway**: methods such as `trim`, `to_lowercase` and `replace` never change the original text; they
return new text. `find` wraps its answer in an `Option` to make you think about "what if it is not found?".
Here `.unwrap()` assumes for now that the `@` is always there; Chapter 6 shows the safer way. Also note that
`name.len()` in the solution counts bytes: the user name in this example is all English letters, so the
number of bytes is exactly the number of letters. With Chinese characters, you would have to use
`name.chars().count()` to get it right.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Adjust the Brightness of a Grayscale Image</strong> (click to expand)</summary>

**Challenge**: In a black-and-white image, each pixel stores its shade of gray as a `u8`: 0 is pure black and
255 pure white. When brightening the image with a plain `+`, a debug build panics as soon as a value goes
past 255, and a release build wraps around — a light gray turned up too far becomes a dark gray. Using this
chapter's methods, write brightness functions that can never go wrong.

1. Write `fn brighten(gray: u8, by: u8) -> u8`: brighten the shade by `by` steps, stopping at 255 at the
   brightest.
2. Write `fn darken(gray: u8, by: u8) -> u8`: darken the shade by `by` steps, stopping at 0 at the darkest.
3. Write `fn can_brighten(gray: u8, by: u8) -> bool`: decide whether "brightening would go past 255". Use
   `checked_add`, then `.is_some()` to turn the `Option` into a `bool`: `true` for `Some`, `false` for
   `None`.
4. Call them in `main` and print, in order, `255 255`, `0 80` and `false true`. Finally print
   `200_u8.wrapping_add(100)` to see what the wrap-around turned the light gray into.

<details>
<summary>🔑 Solution</summary>

```rust
fn brighten(gray: u8, by: u8) -> u8 {
    gray.saturating_add(by)               // stops at 255 at the brightest; it never flips back to black
}

fn darken(gray: u8, by: u8) -> u8 {
    gray.saturating_sub(by)               // stops at 0 at the darkest
}

fn can_brighten(gray: u8, by: u8) -> bool {
    gray.checked_add(by).is_some()        // true for Some, false for None
}

fn main() {
    println!("{} {}", brighten(200, 100), brighten(200, 55));            // 255 255
    println!("{} {}", darken(10, 20), darken(100, 20));                  // 0 80
    println!("{} {}", can_brighten(200, 100), can_brighten(200, 55));    // false true
    println!("{}", 200_u8.wrapping_add(100));                            // 44 — 300 - 256: the light gray flipped over to a dark gray
}
```

**Key takeaway**: use the plain `+` and `-` in everyday code; in a debug build an overflow makes the program
panic on the spot to alert you, while the same code in a release build wraps around silently. So for values
with an upper limit use `saturating_…`, and to handle the "does not fit" case yourself use `checked_…`,
which puts "success or failure" squarely in your hands.

</details>
</details>

***
