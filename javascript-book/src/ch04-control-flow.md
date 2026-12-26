## Control Flow

> **What you'll learn:** define functions with `fn`, typed parameters and `-> return_type`; write `if`/`else`
> without parentheses and with a condition that must be `bool`; replace `switch` with `match`; let the last
> expression of a block be its value; and run `for`, `while` and `loop` with `break`, `continue` and labels.
>
> **Difficulty:** 🟢 Beginner

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Control flow**: the order in which a program runs. By default it goes down one line after another; with decisions and loops it can jump, and go back and walk a stretch again. That is what the chapter title is about.
> - **Function**: a piece of code that is written down once and given a name. You call it, it runs that code, and it may hand you back a result.
> - **Parameter and return value**: the values you hand a function when you call it are its parameters; the value it hands back when it has finished is its return value. `-> return_type` declares "what type the return value has".
> - **Expression**: a piece of code that works out a value, such as `a + b`. Code that only does something and produces no value is a statement.
> - **Block**: a piece of code wrapped in a pair of braces, `{ … }`.
> - **Type**: the "kind" of a value, such as an integer, text, or true or false. `bool` is the type that has only the two values `true` and `false`.
> - **Compiler**: the program that translates the code you write into instructions the computer can run. Rust's compiler is strict: before translating, it checks that the code breaks none of the rules. The time it spends checking is called **compile time**; the program is not running yet, like reading the recipe before you start cooking.
> - **Conditional statement**: a construct such as `if` / `else`. When the condition holds, one stretch of code runs; otherwise another does.
> - **`switch` and `match`**: `switch` is JavaScript's other kind of conditional statement; it compares one value against several cases, one after another. `match` is Rust's counterpart, and the whole `match` has a value of its own.
> - **Loop**: a way to make a stretch of code run again and again. `for`, `while` and `loop` are Rust's three kinds of loop.
> - **`break` and `continue`**: two switches inside a loop. `break` means "this whole loop ends here"; `continue` means "skip the rest of this round and start the next one".
> - **Label**: a name you give to a loop, to say which loop a `break` or `continue` applies to.

A program is mostly decisions and repetition. JavaScript and Rust have the same pieces, but Rust
arranges them differently: there is no truthiness, no ternary operator and no `switch`, and `if`,
`match` and `loop` produce values. This chapter starts with functions, then covers conditions and loops.

> **💡 Analogy**
> Think of a program as a route map. Most of it is junctions: "if it rains, take an umbrella,
> otherwise don't" (a conditional). There are also stretches you walk again and again: "run round and
> round until you have done ten laps" (a loop). And there is a stretch that has been given a name,
> such as "home to school": the name is not the road itself, but as soon as you hear it you know how to
> get there (a function).
>
> In program terms: the junctions are `if` / `else` and `match`; the stretches you walk again and again
> are `for`, `while` and `loop`; the named stretch is a function. JavaScript and Rust travel the same
> route map; the difference is that at every junction Rust makes you say exactly what you mean: the
> condition has to be "true" or "false", and a number or a piece of text cannot stand in for it.

## Functions

> **📖 Glossary** (terms of this section)
> - **Arrow function**: a short way of writing a function in JavaScript, shaped like `(a, b) => a + b`: the parameters are on the left of the arrow, the result on the right.
> - **Unit type**: a Rust type that has exactly one value, written `()`. It means "no value".
> - **Struct**: the Rust way of packing a few related values together; it corresponds to a JavaScript object.
> - **Method**: a function that belongs to a type, called as `value.method_name()`.
> - **`impl` block**: the place where the methods of a type are written.
> - **Associated function**: a function written in an `impl` block whose first parameter is not `self`; it is called as `TypeName::function_name()`.
> - **Closure**: a small function you can store and call later, written like `|a, b| a + b`.

> **💡 Analogy**
> A function is like a recipe: the parameters are the ingredients you hand in, and the return value is
> the dish that is served at the end. `return` is like calling out "the dish is ready, serve it". In
> Rust the dish you finish last is served automatically, with no need to call out; only when you want
> to stop early do you need to call `return`.
>
> In program terms: the ingredients are the parameters `a` and `b`; the dish that goes out is the value
> of `a + b`; `return 0` is the early finish, the one taken when shipping is free.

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

What the Rust code above does: exactly the same as the JavaScript — it defines two functions, `add` and
`shipping_cost`, and prints the three results in `main`. Only the spelling is different.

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

What the Rust code above does: it defines a struct called `Counter` with a single field, `value`. The
`impl Counter { … }` block gives it two methods: `increment` adds 1 to `value`, and `value` hands back
the current number. `main` makes a counter called `visits`, calls `increment` twice, and finally prints 2.

> **💡 Analogy**
> A method is like a button on an appliance. The "power on" button never exists on its own: it is
> mounted on a particular television set, and pressing it changes that television set. Rust makes every
> button say how it treats the television: it only looks at the panel (`&self`), it changes the settings
> (`&mut self`), or it carries the whole set away (`self`).
>
> In program terms: the television set is a `Counter` value, such as `visits`; the buttons are the
> methods `increment` and `value`; "this television set" is `self`, Rust's counterpart of JavaScript's
> `this`.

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

> **📖 Glossary** (terms of this section)
> - **Truthy / falsy**: JavaScript uses any value as "true" or "false". The values it treats as false are called falsy, the ones it treats as true are called truthy.
> - **Pattern**: what stands on the left of each arrow in a `match`: a shape to compare against. When the value fits the shape, that arm is chosen.
> - **Branch**: one of the "roads" a conditional can take, such as the stretch after an `if`, or one arrow of a `match`.
> - **Short-circuit**: `&&` and `||` do not evaluate the right-hand side when the left one already decides the result.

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

What the Rust code above does: the first half is the same as in JavaScript. It checks the condition and
then prints. The second half hands the whole `if` / `else` to the variable `label` as a value: when the
condition holds, `label` is `"hot"`, otherwise it is `"not hot"`. That is why Rust needs no ternary
operator.

An `if` that is used as a value needs an `else`, and all its branches must produce values of the
same type; otherwise the compiler would not know the value when the condition is false. `else if`
chains are written as in JavaScript, minus the parentheses.

### The Condition Must Be a `bool`

> **💡 Analogy**
> A conditional is like a subway gate. JavaScript's gate is easy-going: hand it a blank card or an empty
> card holder, and it decides for you whether that "counts as passing" or "counts as failing". Rust's
> gate accepts two tickets only, `true` and `false`. Hand it a number and it refuses it — and it tells
> you "wrong ticket" before you even leave home (at compile time).
>
> In program terms: the gate is the `if`; the ticket is the condition; swapping "the number 0" for a
> valid ticket, such as `count != 0`, is the explicit check Rust makes you write.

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

What the Rust code above does: the four commented-out `if`s no longer compile once you uncomment them,
because the condition is given as an integer, a piece of text, an `Option` and a `Vec`, not a `bool`.
Each one is followed by the right way to write it: `count != 0` (count is not 0), `!name.is_empty()`
(name is not empty; `!` reads as "not"), `email.is_some()` (email has a value) and `!cart.is_empty()`
(cart has something in it). All four conditions are `false` here, so none of the four "print a line"
calls happens; only the last line prints anything: four `false`s.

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

What the Rust code above does: `status` is `"Inactive"`. `match` compares it with each pattern from top
to bottom: `"Active"` does not fit; `"Inactive" | "Banned"` does (read `|` as "or"), so `message` gets
`"blocked"`; the final `_ => "unknown"` is never reached. So it prints `blocked`.

> **💡 Analogy**
> `match` is like a sorting machine: you put a parcel on it, and it compares the parcel with the label
> on each bin, one by one from top to bottom; the first bin that fits takes the parcel, and the bins
> after it are not even looked at. `switch` is like a row of sloping chutes without dividers: once the
> parcel slides into a bin, it slides on into the next one unless somebody shouts "stop" (`break`).
>
> In program terms: the parcel is the value of `status`; the labels on the bins are the patterns, such
> as `"Active"`, `"Inactive" | "Banned"` and `_`; the "stop" that is shouted is `break`.

To get a value out of a `switch`, JavaScript needs a variable that every case assigns, and a
forgotten `break` runs on into the next case. `match` has neither problem: it gives the value
directly, and each arm is separate. Patterns are tried from top to bottom, and the first one that
fits wins. A `match` must handle every possible value, so matching on a string ends with `_`.
Chapter 6 goes deeper: enums, patterns with a condition, `if let`, and more.

### `switch` Falls Through, `match` Does Not

> **📖 Glossary** (terms of this section)
> - **`case` and `default`**: the "cases" and the "everything else" of a `switch`. After `case` comes the value to compare with; `default` is "go here when no value fits", the counterpart of `_` in a `match`.
> - **Fall-through**: a case of a `switch` has finished without hitting a `break`, and the program runs on into the next case. Sometimes you mean it; sometimes you forgot the `break`.

So far you have only seen Rust's `match`. The place where `switch` goes wrong most easily has to be
seen in a piece of JavaScript. The function below takes the short name of a weekday and returns which
part of the week that day is in.

```js
// JavaScript — a forgotten break in a switch runs on into the next case
function dayType(day) {
  let type = "";
  switch (day) {
    case "Sat":               // nothing is written under this line: it drops into the next one on purpose and shares the code of "Sun"
    case "Sun":
      type = "weekend";
      break;
    case "Mon":
      type = "start of week"; // the break is forgotten here
    case "Tue":
    case "Wed":
    case "Thu":
      type = "midweek";
      break;
    case "Fri":
      type = "almost weekend";
      break;
    default:
      type = "unknown";
  }
  return type;
}
console.log(dayType("Sat"), dayType("Mon"), dayType("Fri"), dayType("Friday"));
// weekend midweek almost weekend unknown
```

Monday comes out as `midweek`, and nothing warns you: the `break` missing under `"Mon"` lets the program
run on into the `"Tue"` block and overwrite `type`. The drop from `"Sat"` to `"Sun"`, on the other hand,
is the one you wanted.

```rust
// Rust — the arms of a match keep to themselves: no break, and no falling into the next arm
fn day_type(day: &str) -> &str {
    match day {
        "Sat" | "Sun" => "weekend",   // to join several cases, write it out plainly with `|`
        "Mon" => "start of week",
        "Tue" | "Wed" | "Thu" => "midweek",
        "Fri" => "almost weekend",
        _ => "unknown",
    }
}

fn main() {
    for day in ["Sat", "Mon", "Fri", "Friday"] {
        println!("{}: {}", day, day_type(day));
        // Sat: weekend, Mon: start of week, Fri: almost weekend, Friday: unknown — one per line
    }
}
```

What the Rust code above does: `day_type` does the same job with a `match`; the type of its parameter
`day`, `&str`, is a borrowed piece of text. `"Sat" | "Sun"` joins two cases: either one gives
`"weekend"`, and `"Tue" | "Wed" | "Thu"` works the same way. Every other arm keeps to itself, the arms
are separated by commas, and there is no such thing as "falling into the next arm". `_ => "unknown"` is
the counterpart of `default`. `main` tries the four inputs in a `for` loop, and this time Monday is
right: it prints `Mon: start of week`.

That is the row of chutes without dividers from the analogy above: the parcel slides into a bin, nobody
shouts stop, and it slides on into the next one. Compared side by side, there are two differences.
First, in a `switch` "letting it drop on purpose" and "forgetting the `break`" are both just one `break`
less; the language does not tell the two apart, so whoever reads the code can only guess. In a `match`,
joining several cases can only be done by writing `|` out plainly. Second, a `switch` has no value of
its own, so JavaScript has to declare `type` first, assign to it in every case, and finish with
`return type;`; a `match` is itself the value, and each arm writes the result directly.

***

## Loops and Iteration

> **📖 Glossary** (terms of this section)
> - **Iteration**: going through a set of things from one end to the other, one at a time.
> - **Iterable**: something that can hand out its elements one at a time. A `for` loop accepts iterables only.
> - **Range**: Rust's way of writing "from this number to that one", such as `0..5`.
> - **Code unit**: the small slots JavaScript stores text in internally. An ordinary character takes one slot, an emoji usually two.
> - **Byte**: the basic unit the computer measures storage in. A Rust string is stored as a row of bytes in UTF-8, and one character takes one to four bytes.
> - **Nesting**: one thing inside another of the same kind, such as a loop inside a loop.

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

What the Rust code above does: the first loop, `for item in cart`, is the counterpart of JavaScript's
`for…of`: what comes after `in` is the thing to walk through, and each round hands one element to
`item`. The second loop is the counterpart of the counted loop: what comes after `in` is the range
`0..cart.len()` (`cart.len()` is the length of the array, like JavaScript's `cart.length`), and `i`
takes 0, 1 and 2 in turn. Both print exactly what the JavaScript did.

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

What the Rust code above does: `word.len()` counts bytes, so it is 7. `word.chars()` splits the string
into characters, and the `for` loop prints `a`, `é` and `😀`. The commented-out line tries to get the
first character with `word[0]`, and the compiler does not allow it: Rust text cannot be indexed by an
integer position. To get the nth character, use `word.chars().nth(0)`. Its result is `Some('a')`, which
means "there is one, and it is `a`". The result comes wrapped in an `Option` because the string may not
be that long, in which case there is nothing to get.

### Counting Down, Stepping, and Repeating a Few Times

Change the three parts inside the parentheses of a JavaScript three-part loop, and you can count down,
count in steps, or simply repeat a few times. Rust has no three-part loop; all of these variations are
written on the range.

```js
// JavaScript — some common shapes of the three-part loop
for (let i = 5; i > 0; i--) {
  console.log(`launch in ${i}`);     // launch in 5, 4, 3, 2, 1 — one per line
}
for (let i = 0; i < 10; i += 3) {
  console.log(i);                    // 0, 3, 6, 9 — one per line
}
for (let i = 0; i < 3; i++) {        // just repeat 3 times, but i has to be declared all the same
  console.log("beep");               // beep, beep, beep — one per line
}
```

The first loop counts down, the second takes every third number, and the third only wants to print
`beep` three times — yet a three-part loop forces you to declare `i` even when you never use it.

```rust
// Rust — the range itself counts down and steps; write `_` when the counter is not needed
fn main() {
    for i in (1..=5).rev() {         // rev: walks the range backwards. The parentheses cannot be left out
        println!("launch in {i}");   // launch in 5, 4, 3, 2, 1 — one per line
    }
    for i in (0..10).step_by(3) {    // step_by: take one number out of every 3
        println!("{i}");             // 0, 3, 6, 9 — one per line
    }
    for _ in 0..3 {                  // just repeat 3 times: the counter is not needed, so write `_`
        println!("beep");            // beep, beep, beep — one per line
    }
    // for i in 1..=5.rev() { }     // ❌ error[E0689]: can't call method `rev` on type `{integer}`
}
```

What the Rust code above does: the three `for` loops correspond to the three JavaScript ones, one for
one, and the output is the same. Counting down is written `(1..=5).rev()`: `rev` is short for
"reverse", and it makes the range go from 5 down to 1. Stepping is written `(0..10).step_by(3)`. The
third loop is written `for _ in 0..3`: the counter is not needed, so it is written `_`, which means
"there will be a number here, and I do not care which one".

`rev` and `step_by` are both methods attached after a range, and before you call them you have to wrap
the range in parentheses. The comment on the last line shows what forgetting the parentheses looks like:
the compiler thinks you want to call `rev` on the number `5`, integers have no such method, and it
reports `E0689`.

JavaScript has two more constructs related to loops for which Rust has no direct counterpart. `forEach`
hands a function to an array, which calls it once for each element; in Rust that job is done by iterator
methods (the iterator is the machinery that lets a `for` loop get its items one at a time), and
Chapter 12 covers them. `for…in` walks the field names of an object one by one; a Rust struct cannot be
walked like that, and Chapter 5 shows, with the dictionary, how to walk the keys and values pair by pair.

### `while`, `loop`, `break` and `continue`

`while` works as in JavaScript, minus the parentheses. It means: look at the condition first and run
one round when it holds; after each round look at it again, and stop when it no longer holds. An endless
loop is written `loop`, and `loop` can do what no JavaScript loop can: produce a value.

> **💡 Analogy**
> `loop` with a `break` that carries a value is like a claw machine: you put in a coin and work the
> claw, again and again (the loop, round after round); when you miss, you simply go again
> (`continue`); the moment you grab one, it stops, and the toy in your hand is the result of the whole
> session (the value after `break`). `while` and `for` are like a treadmill: `while` runs until the
> condition no longer holds, `for` runs until the things run out, and when they stop you have nothing
> in your hand.
>
> In program terms: a round is one run of the loop body; `continue` is "this round does not count,
> straight on to the next one"; `break attempts * 10` both ends the loop and hands `attempts * 10` to
> the variable `answer` outside.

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

What the Rust code above does: it comes in three parts. The first part is the `while`: `n` starts at 10 and is
divided by 2 in every round until it is no longer greater than 0, so it prints 0. The second part is
the `loop`: every round first adds 1 to `attempts`; while that is less than 3 it runs `continue`,
which ends the round then and there and goes back to the top; at 3 it runs `break attempts * 10`, the
loop ends, and its value, 30, goes to `answer`. The third part is two `for` loops nested one inside
the other, and the outer one has been given the name `'outer`. When `j` equals 2, `continue 'outer`
runs: the inner loop is dropped, and the outer loop goes straight on to its next round. When both `i`
and `j` equal 1, `break 'outer` runs: both loops end together. So only three lines are printed: `0 0`,
`0 1` and `1 0`.

Only `loop` can produce a value: `while` and `for` always produce `()`, so their `break` takes no
value. `loop` is therefore the right choice for "repeat until it works", such as retrying a request,
when the result is what you want. `while true` compiles, but the compiler warns and tells you to
write `loop`. Rust has no `do…while`: write `loop`, the work, then `if !condition { break; }`.

`break` and `continue` work as in JavaScript, and `return` leaves the whole function even from
inside a loop. A `break` only leaves the loop it is written in. To leave several nested loops at
once, give the loop a **label**, as in JavaScript: write `outer:` in front of the loop and then
`break outer;`. A Rust label has one more single quote and is written `'outer`.

### Searching in Nested Loops: Labels and `break` with a Value

Now put what this section taught together in one go: two loops are nested one inside the other, you
find what you are looking for in the innermost one, and you want every loop to stop at once and carry
the result out.

```js
// JavaScript — find the first product equal to 6 in two nested loops, and leave both at once
let found = null;                       // a variable prepared in advance to hold the result; null means "no value yet"
outer: for (let a = 1; a <= 5; a++) {
  for (let b = 1; b <= 5; b++) {
    if (a * b === 6) {
      found = `${a} x ${b}`;
      break outer;                      // both loops end
    }
  }
}
console.log(found);                     // 2 x 3
```

`outer:` labels the outer loop, and `break outer;` ends that loop, so the inner one ends with it.
Note the `let found = null` declared before the loop: a JavaScript loop cannot hand out a value, so
the result has to be stored from inside.

```rust
// Rust — label the loop: hand the result from the innermost loop straight to the outside
fn main() {
    let found = 'search: loop {                      // the value of the whole loop goes to found
        for a in 1..=5 {
            for b in 1..=5 {
                if a * b == 6 {
                    break 'search format!("{a} x {b}");   // found: all three end, carrying the result
                }
            }
        }
        break 'search String::from("not found");     // both for loops finished without finding it: stop here too
    };
    println!("{found}");                             // 2 x 3
}
```

What the Rust code above does: the outermost thing is a `loop` labelled `'search`. The two `for` loops
inside it again calculate every product of `a` and `b`. When `a * b == 6`, it runs
`break 'search format!("{a} x {b}")`, which does two things: it ends the loop with the `'search` label,
and it hands the text put together by `format!` out as that loop's value. The value goes straight to
the variable `found`; there is no need, as in JavaScript, to declare a variable first and assign to it
inside the loop. The last line, `break 'search String::from("not found");`, is there for the "not
found" case: when both `for` loops have finished without stopping, it is what makes the `loop` stop
and hand out `"not found"`.

A `break` with a value can only end a `loop`. So to carry a result straight out of nested loops there
is a fixed three-step method: wrap them in a `loop`, give that `loop` a label, and write
`break 'label value`. In the earlier `'outer: for` example the outer loop was a labelled `for`: its
`break` cannot carry a value, because a `for` produces none.

### Common Mistakes

Most of the errors in this chapter come from two things: using on another loop an ability that only
`loop` has, and making the branches of an `if` used as a value give values of different types.

**Mistake 1: a `break` with a value inside a `for` loop.**

```rust,ignore
// Rust — ❌ trying to carry a value out of a for loop
fn main() {
    let scores = [72, 91, 88, 45];
    let first_low = for score in scores {
        if score < 60 {
            break score;
        }
    };
    println!("{first_low}");
}
```

```text
error[E0571]: `break` with value from a `for` loop
 --> src/main.rs:6:13
  |
4 |     let first_low = for score in scores {
  |                     ------------------- you can't `break` with a value in a `for` loop
5 |         if score < 60 {
6 |             break score;
  |             ^^^^^^^^^^^ can only break with a value inside `loop` or breakable block
  |
help: use `break` on its own without a value inside this `for` loop
  |
6 -             break score;
6 +             break;
  |
```

Look at two places only. The first is under `for score in scores`, and says "you can't `break` with a
value in a `for` loop"; the second is under `break score;`, and says "a `break` with a value can only be
used inside a `loop`" (the breakable block in the original is another, rarely used construct that this
book does not need). The compiler goes on to report a second error (`E0277`) that is not copied here:
`first_low` gets `()`, and `()` cannot be printed with `{}`. Fix the first one, and that one goes away
with it.

Why it goes wrong: as said before, only `loop` can produce a value. The reason is that a `loop` never
stops by itself, so the only way to end it and produce a value is `break value`; a `for` loop stops by
itself once the last element is done, and at that moment it has no value to hand out, so the compiler
simply does not let its `break` carry one. The fix is to replace the `for` with a `loop` and keep track
of where you are in a variable of your own:

```rust
// Rust — ✅ to carry a value out of a loop, use loop (here one is guaranteed to be found)
fn main() {
    let scores = [72, 91, 88, 45];
    let mut index = 0;
    let first_low = loop {
        if scores[index] < 60 {
            break scores[index];    // found: it is the value of the whole loop
        }
        index += 1;
    };
    println!("{first_low}");        // 45
}
```

If you do not need to carry a value out, and only want to stop at the first failing score and do
something there, use an ordinary `for` loop: put the work in the loop body and write `break;` once you
have found it, instead of assigning the whole loop to a variable. What the compiler draws under its
`help` is exactly that: `break score;` replaced by `break;`.

**Mistake 2: the two branches of an `if` give values of different types.**

```rust,ignore
// Rust — ❌ the two branches of the if give values of different types
fn main() {
    let total = 60;
    let fee = if total >= 50 { 0 } else { "5 dollars" };
    println!("{fee}");
}
```

```text
error[E0308]: `if` and `else` have incompatible types
 --> src/main.rs:4:43
  |
4 |     let fee = if total >= 50 { 0 } else { "5 dollars" };
  |                                -          ^^^^^^^^^^^ expected integer, found `&str`
  |                                |
  |                                expected because of this
```

The first line, `if` and `else` have incompatible types, is the conclusion: the `if` and the `else` give
types that do not match. Below it are two markers. A row of `^` points at `"5 dollars"`, and behind it on
the same line is written expected integer, found `&str`: "an integer was wanted, a piece of text was
given". The other is the small dash `-` under the `0`, and the expected because of this under it says
"an integer is wanted because of this `0`": the `if` branch gave the integer `0` first, so the value of
the whole `if` / `else` was fixed as an integer, and the `else` branch has to give an integer too.

Why it goes wrong: `let fee = if … else …;` hands the whole `if` / `else` to `fee` as one value, and a
variable can have only one type, so the branches all have to give values of the same type. For the
same reason, as long as the branches give a value, an `if` used as a value cannot do without `else`:
without it there would be no value to hand out when the condition is false, and the compiler reports
`E0317` (`if` may be missing an `else` clause). The fix is to make the two sides agree:

```rust
// Rust — ✅ the branches of one if give values of the same type
fn main() {
    let total = 60;
    let fee = if total >= 50 { 0 } else { 5 };                 // both sides are integers
    let label = if total >= 50 { "free" } else { "5 dollars" };   // both sides are text
    println!("{fee} {label}");                                // 0 free
}
```

### Going Deeper: The Three Loops Can Replace Each Other

> **💡 Analogy**
> The three loops are three agreements about "when to stop". `for` is like calling names off a list:
> when the last name has been called, it stops by itself, and whether it stops depends on the list
> alone. `while` is like glancing at your watch before every lap: when the time comes you stop, and
> the moment you look is fixed — the start of each lap. `loop` is like a coach saying "keep running
> until I tell you to stop": when to stop and why is entirely the runner's own decision, and when he
> stops he can bring back a message, such as "I ran 12 laps".
>
> In program terms: the list is the range or array after `for`; looking at the watch is the condition
> after `while`; the coach calling stop is `break`, and the message brought back is the value after
> `break`, which is the value of the whole loop.

> **📖 Glossary** (terms of this section)
> - **Infinite loop**: a loop that never stops. Most of the time it is a mistake, such as forgetting to add 1 to the counter; an infinite loop written on purpose is `loop { … }`, so inside it there must always be a `break` that runs under some condition (inside a function, `return` does too: it leaves the whole function, so the loop stops with it).

The three loops were shown one at a time. In fact the same job can be done with any of the three, with
exactly the same result. Below, the numbers 1 to 4 are added up, three times over:

```rust
// Rust — the same job (adding 1 to 4) written three ways
fn sum_for() -> i32 {
    let mut sum = 0;
    for n in 1..=4 {               // for: stops by itself once the numbers run out
        sum += n;
    }
    sum
}

fn sum_while() -> i32 {
    let mut sum = 0;
    let mut n = 1;
    while n <= 4 {                 // while: the condition is checked at the start of every round
        sum += n;
        n += 1;                    // the counter has to be moved forward by hand
    }
    sum
}

fn sum_loop() -> i32 {
    let mut sum = 0;
    let mut n = 1;
    loop {                         // loop: when to stop, and what to hand out then, are both written in the body
        if n > 4 {
            break sum;             // the loop's value is this function's return value
        }
        sum += n;
        n += 1;
    }
}

fn main() {
    println!("{} {} {}", sum_for(), sum_while(), sum_loop());   // 10 10 10
}
```

What the Rust code above does: the three functions all calculate 1 + 2 + 3 + 4, and all hand back 10.
`sum_for` leaves both "count as far as 4" and "add 1 to `n` each round" to the range `1..=4`.
`sum_while` keeps a counter `n` of its own: it checks `n <= 4` at the start of every round, and adds 1
to `n` at the end of every round. `sum_loop` moves the condition after the `while` into the loop body.
`while` says "keep going while this condition holds"; moved inside, it has to be turned around into
"stop when this condition holds", which is `if n > 4 { break sum; }`, and the `break` conveniently
carries the total out as well. This `loop` is the last expression of the function, so its value is the
function's return value, and there is no need to write a final `sum`.

Of the three, `for` is the shortest and the least error-prone. The other two both have to move the
counter by hand: leave out the `n += 1` line and the condition holds forever, the program is in an
infinite loop, and you can only shut it down by hand.

So which one to choose depends on "when to stop":

- Stop once a series of things has been walked through, or a number of rounds has been counted: use `for`.
- Stopping depends on one condition only, and it has to be checked at the start of every round: use `while`.
- The exit is in the middle of the loop body, or a value has to be carried out: use `loop`, and give
  `break` a value when you need one.

It was said before that Rust has no `do…while` and you rewrite it with `loop`; the idea is the same as
in `sum_loop`: do the work first, put the check at the end of the loop body, turn it around into
`if !condition { break; }`, and `break` when the condition no longer holds.

When should you not use `loop`? When you only look at each element once, do not force it apart into a
`loop` plus a variable that remembers the position. The code gets longer that way, and you have to
guard against two things yourself: forgetting to add 1 to the position, and the position running past
the end. Use `for` wherever you can, and switch to `loop` when you really need to carry a value out of
the middle of the loop body.

### Quick Reference: Control Flow in JavaScript and Rust

| What you want to do | JavaScript | Rust |
|---|---|---|
| Define a function | `function f(a, b) { … }` or `(a, b) => …` | `fn f(a: i32, b: i32) -> i32 { … }` |
| Return a value | `return x;` | `x` (the last expression, no semicolon); write `return x;` only to leave early |
| Branch on a condition | `if (cond) { … } else { … }` | `if cond { … } else { … }`, and `cond` must be `bool` |
| Choose between two values | `cond ? a : b` | `if cond { a } else { b }` |
| Branch by case | `switch (x) { case …: …; break; }` | `match x { pattern => value, }` |
| Join several cases into one group | several `case`s stacked with no `break` between them | `"a" \| "b" => …` |
| Repeat a fixed number of times | `for (let i = 0; i < n; i++) { … }` | `for i in 0..n { … }`; `for _ in 0..n` when `i` is not needed |
| Walk an array | `for (const x of xs) { … }` | `for x in xs { … }` |
| Walk an array by index | `for (let i = 0; i < xs.length; i++) { … }` | `for i in 0..xs.len() { … }` |
| Loop while a condition holds | `while (cond) { … }` | `while cond { … }` |
| Loop forever | `for (;;) { … }` or `while (true) { … }` | `loop { … }` |
| Do one round first, then check | `do { … } while (cond);` | `loop { …; if !cond { break; } }` |
| End the loop / start the next round | `break;` / `continue;` | `break;` / `continue;` |
| End an outer loop | `outer: …` plus `break outer;` | `'outer: …` plus `break 'outer;` |
| End a loop with a value | declare a variable before the loop, assign to it inside, then `break` | `break value;`, inside `loop` only |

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
<summary><strong>🏋️ Exercise: Sum Until a Sentinel</strong> (click to expand)</summary>

**Challenge**: Write `fn sum_until(numbers: &[i32], sentinel: i32) -> i32`, which adds the numbers
from the left and stops at the first number equal to `sentinel`, returning the sum of the numbers
before it. Such a value is called a sentinel: "stop here". The `&[i32]` in the parameter is called a
slice; think of it as "a borrowed row of integers" (Chapter 5), and put `&` in front of the list when
you call the function, as in `sum_until(&[4, 8, 15], 0)`.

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

<details>
<summary><strong>🏋️ Exercise: Find the First Failing Score</strong> (click to expand)</summary>

**Challenge**: A report card holds a few scores, and 60 is a pass. Find the first failing score and
report its index and the score; if every score is a pass, report `all passed`.

1. Write `fn first_failed(scores: &[i32]) -> String`. Declare a `mut` variable `result` before the loop
   and start it as `"all passed"`, that is, assume at first that everything passed.
2. Walk the list by index with `for i in 0..scores.len()`. At each element, first print the line
   `checking index {i}`; in a moment it will show where the loop stopped.
3. When you find `scores[i] < 60`, use `format!` to change `result` into a line of the shape
   `index 2: 55`, then `break`.
4. After the loop, `result` is the last expression of the function. Call it in `main` with two report
   cards, `&[91, 78, 55, 84, 40]` and `&[100, 60, 73]`, and print one line for each.

<details>
<summary>🔑 Solution</summary>

```rust
fn first_failed(scores: &[i32]) -> String {
    let mut result = String::from("all passed");   // assume at first that everything passed
    for i in 0..scores.len() {                     // walk the list by index
        println!("checking index {i}");            // to see at which element the loop stopped
        if scores[i] < 60 {
            result = format!("index {i}: {}", scores[i]);
            break;                                 // only the first one: the rest are not looked at
        }
    }
    result
}

fn main() {
    println!("{}", first_failed(&[91, 78, 55, 84, 40]));   // three checking lines, then index 2: 55
    println!("{}", first_failed(&[100, 60, 73]));         // three checking lines, then all passed
}
```

The first report card prints only three `checking` lines: at index 2 it finds 55 and `break`s, and the
84 and 40 after it are never looked at, so the failing score 40 is not reported. The second one has to
go all the way to the last element before it can confirm that everything passed.

**Key takeaway**: after `break`, the remaining elements of the loop are not checked any more — that is
what "find only the first one" means. With a `for` loop, a result calculated inside the loop can only
be used outside it if a variable was declared before the loop; to do without that variable, switch to
`loop` and let a `break` with a value carry the result out (Exercise 2 is written that way).

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Retry on Failure, up to Three Times</strong> (click to expand)</summary>

**Challenge**: A message is sent to a place with a bad network connection; when it fails it has to be
sent again, but at most three times. Write a function that imitates this: whether each attempt
succeeds has been written down in a table beforehand; the function tries once per entry of the table
and reports the result at the end.

1. Write `fn send_with_retry(outcomes: &[bool]) -> String`. The parameter `outcomes` is a slice, like
   `scores` in the previous exercise, only it holds `bool`s: each element is the result of one attempt,
   `true` for success and `false` for failure.
2. Use a `loop`, and a `mut` variable `attempt` to remember how many tries have been made (starting
   from 0).
3. At the start of every round, check whether `attempt` already equals `outcomes.len()`. If it does, the
   chances are used up: `break` with `String::from("gave up")`.
4. Otherwise add 1 to `attempt`; the result of this try is `outcomes[attempt - 1]`. On success, `break`
   with `format!("ok after {attempt} attempt(s)")`; on failure, print the line `attempt {attempt} failed`
   and go on to the next round.
5. In `main`, call it once each with `&[true]`, `&[false, false, true]` and `&[false, false, false]`,
   and print the string it returns.

<details>
<summary>🔑 Solution</summary>

```rust
fn send_with_retry(outcomes: &[bool]) -> String {
    let mut attempt = 0;                            // how many tries have been made
    loop {
        if attempt == outcomes.len() {              // out of chances, still no success
            break String::from("gave up");          // the loop's value is "gave up"
        }
        attempt += 1;                               // try number `attempt` starts now
        if outcomes[attempt - 1] {
            break format!("ok after {attempt} attempt(s)");   // success: the loop's value says after which try it worked
        }
        println!("attempt {attempt} failed");
    }
}

fn main() {
    println!("{}", send_with_retry(&[true]));                 // ok after 1 attempt(s)
    println!("{}", send_with_retry(&[false, false, true]));   // two attempt … failed lines, then ok after 3 attempt(s)
    println!("{}", send_with_retry(&[false, false, false]));  // three attempt … failed lines, then gave up
}
```

**Key takeaway**: the exits of this `loop` are in the middle of the loop body, and both of them carry
a value of the same type (a `String`), so the value of the whole `loop` is a `String`. "Go another
round when it did not work, and carry the result out when it did" is the kind of job `loop` suits
best: the exit can go anywhere in the loop body, and the result is handed out by a `break` with a value.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Print a Multiplication Table</strong> (click to expand)</summary>

**Challenge**: Use two nested loops to print a multiplication table, and make each row stop before
the product passes 30.

1. Write the outer loop as `for i in 1..=9` and the inner one as `for j in 1..=i`. Think about it: why
   is the inner one `1..=i` and not `1..=9`?
2. Inside the inner loop, `break` when `i * j > 30`. The inner `break` only ends the inner loop, so the
   row ends there, and the outer loop starts the next row as usual.
3. Otherwise print one product with `print!("{}x{}={:<4}", j, i, i * j)`. `print!` is a `println!` that
   does not start a new line (Chapter 3); `{:<4}` makes the product at least 4 characters wide, padded
   with spaces on the right, so the products are spaced apart.
4. After the inner loop ends, start a new line with `println!()`.

<details>
<summary>🔑 Solution</summary>

```rust
fn main() {
    for i in 1..=9 {
        for j in 1..=i {
            if i * j > 30 {
                break;                      // only ends the inner loop: the row ends here
            }
            print!("{}x{}={:<4}", j, i, i * j);
        }
        println!();                         // the inner loop has ended: start a new line
    }
}
```

Run it: the first row has only `1x1=1`; going down, each row has one more product than the one before,
up to row 5; from the row that starts with `1x6=6` on, every row stops early (that row would have six
products, but `6x6=36` is over 30, so it stops at five); the last row is `1x9=9 2x9=18 3x9=27`. The
"think about it" of step 1: if the inner loop were `1..=9`, the second row would list products all the
way up to `9x2=18`, and `3x2=6` would repeat the `2x3=6` of the third row; written as `1..=i`, the
inner loop only counts up to `i x i`, so each product appears once.

**Key takeaway**: `break` and `continue` only affect the loop they are written in. The range of an
inner loop can depend on the outer loop's variable (`1..=i`), so in the first 5 rows row `i` has
exactly `i` products, and the rows after that are cut short by `break`. To leave two loops at once,
you need a label: `break 'label;`.

</details>
</details>

***
