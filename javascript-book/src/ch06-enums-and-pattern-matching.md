## Enums and Pattern Matching

> **What you'll learn:** how to define a Rust `enum` whose variants carry data (the counterpart of a
> TypeScript discriminated union), how to take that data out with `match` and patterns (`|`, `if` guards,
> ranges, `_`, destructuring, `if let`, `let else`), and how `Option<T>` replaces `null` and `undefined`.
>
> **Difficulty:** 🟡 Intermediate

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Enum**: a box with a fixed set of choices: a value is exactly one of the listed cases, never anything else. Each listed case is called a **variant**.
> - **Pattern and pattern matching**: a pattern is a "shape" to compare against. Pattern matching takes a value and compares it with several patterns from top to bottom, to see which shape it has, and then decides what to do.
> - **`match` and arm**: `match` is Rust's "decide by case" statement, the counterpart of JavaScript's `switch`. Each "pattern => result" line inside it is called an arm.
> - **Bind**: when a pattern fits, one piece of the value is handed to a variable, and from then on that name can be used for it.
> - **Guard**: an `if` condition written after a pattern. A pattern that fits is not enough; the condition has to hold too before the arm is chosen.
> - **Range**: a "from this to that" notation such as `4..=9`, which can be used as a pattern.
> - **`_`**: the pattern that fits any value, the counterpart of `default` in a `switch`.
> - **Destructuring**: taking a packed value (an object or a struct, for example) apart and handing its pieces to several variables.
> - **`if let` and `let else`**: two shorthands for `match`. `if let` runs a block of code only when "it is this case"; `let else` runs the `else` block when "it is not this case". This chapter covers both.
> - **`Option<T>`**: a box that may hold something, or nothing. When there is something it is written `Some(value)`; when there is nothing, `None`.
> - **`null` / `undefined`**: the two special values JavaScript uses for "there is no value here".
> - **TypeScript**: a way of adding type annotations to JavaScript. You give variables and functions types, and a checker program looks for mistakes before the code runs.
> - **Discriminated union**: a TypeScript construct: several objects with different fields are listed as "one of these", told apart by a field they all have (such as `kind`).
> - **Compiler**: the program that translates your code into instructions a computer can run. Rust's compiler is strict: before translating, it checks that the code breaks no rule.

In JavaScript you would model a status as a string, a shape as an object with a `kind` field, and "no
value" as `null` or `undefined` — and nothing reminds you when you forget a case. Rust has one feature for
all three jobs: the **enum**, a type with a fixed list of values called **variants**. This chapter shows
how to define enums and read them with `match`, and how `Option<T>` replaces `null` and `undefined`.

> **💡 Analogy**
> An amusement park sells only three kinds of ticket: adult, student and child. Every ticket is exactly one of the three, never an adult ticket and a student ticket at the same time; and nobody can slip in a ticket they drew themselves, because the gate accepts only the three printed kinds. When JavaScript uses a string for a status, it is like writing the kind of ticket by hand on a blank sheet: anything can be written there, and nobody notices a misspelling. A Rust enum is like the pre-printed tickets: the kinds of ticket are fixed once and for all in the enum, and when a name is wrong the compiler simply does not recognize it.
>
> In program terms: the kinds of ticket are the variants; the hand-written sheet is the JavaScript string; the three printed tickets are the three variants of the enum `Status`; and the gate that accepts only these three is the compiler.

### Simple Enums: A Fixed Set of Values

> **📖 Glossary** (the JavaScript and TypeScript used in this section)
> - **JavaScript**: the programming language that runs in the browser and in Node (a program that runs JavaScript directly on your computer); this book uses it for comparison with Rust.
> - **Object**: the thing JavaScript uses to pack a few values together, written like `{ name: "Ada", status: "active" }`. Each entry inside is called a field: the name comes first and its value after.
> - **`const`**: declares a variable, like `let` in Rust. `const user = …` means "make a variable called `user`".
> - **String**: a piece of text written between a pair of quotes, such as `"active"`.
> - **Literal**: a value written directly in the code, such as `"active"` or `3`.
> - **`console.log(…)`**: prints what is inside the parentheses, the counterpart of `println!` in Rust.
> - **`===`**: the "strict equality" comparison of JavaScript: `true` when both sides are the same, `false` when they are not.
> - **`return`**: a function uses it to hand its result out; the code after `return` does not run.
> - **`type` and union type**: TypeScript gives a kind of value a name with `type Name = …`. The `|` in `"active" | "inactive" | "banned"` reads as "or", which means "one of these three strings, and no other". A union made of a few literals like this is called a literal union.
> - **A TypeScript function**: `function label(status: Status): string { … }` defines a function: it takes one parameter of type `Status` and returns a string (`string`).
> - **`switch`, `case`, `default`**: `switch` is the "decide by case" statement of JavaScript, the counterpart of the `match` of Rust. It compares a value with the value after each `case`, from top to bottom, and runs that part when they are equal; `default` is the fallback arm for "none of them is equal", the counterpart of `_` in Rust.
> - **`never`**: a TypeScript type that "cannot hold any value".

Start with how JavaScript does it: the status is a string.

```js
// JavaScript — a status is a string, and every string is allowed
const user = { name: "Ada", status: "active" };
user.status = "actve";                     // a typo: nothing complains
console.log(user.status === "active");     // false — no error anywhere
```

TypeScript can list the allowed values:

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

Rust needs no trick: it makes the list of allowed values into the type itself:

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

What the Rust code above does: `enum Status { … }` defines the enum `Status`, which has three variants:
`Active`, `Inactive` and `Banned`. The notation `Status::Active` means "the `Active` variant of the enum
`Status`". The function `label` decides by case with `match`: when the value is `Status::Active` it returns
`"Account is active"`; the `|` in `Status::Inactive | Status::Banned` reads as "or", so both of the others
return `"Account is closed"`. `main` uses a `for` loop to try each of the three variants in turn, and each
round prints three things: the name of the variant, printed with `{:?}`; the description `label` gives; and
whether it is `Status::Active`. The three lines of output are, in order, `Active -> Account is active
(true)`, `Inactive -> Account is closed (false)` and `Banned -> Account is closed (false)`. The two
commented-out lines are wrong on purpose: with the variant's name misspelled as `Status::Actve`, the
compiler reports `E0599`; printing a `Status` with `{}` reports `E0277`, because `Status` does not
implement `Display` (which printing with `{}` needs). One more note tells you in advance: delete the second
arm and the compiler reports `E0004`.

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

> **📖 Glossary** (the new faces in this section)
> - **Struct**: the thing Rust uses to pack a few values together, the counterpart of a JavaScript object. Chapter 5 covered it.
> - **`f64`**: the type of numbers with a decimal point in Rust (such as `2.0`); it is the same kind of number as JavaScript's `number`.
> - **π and exponentiation**: in JavaScript the number π is written `Math.PI`; in Rust it is `std::f64::consts::PI`. `**` is JavaScript's exponentiation operator: `radius ** 2` is the radius squared.
> - **Reference**: a signpost that says "the thing is over there". It is not the thing itself, and it is written with `&`. `&Shape` reads as "a reference to a `Shape`". Chapter 7 has the details.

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

Rust writes the same thing as one enum, each variant carrying its own data:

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

What the Rust code above does: the enum `Shape` also has two cases. `Circle(f64)` is a variant "with an
argument": to make a circle you write the radius straight into the parentheses, as in `Shape::Circle(2.0)`.
`Rect { width: f64, height: f64 }` is written like a small struct: to make a rectangle you name the fields,
as in `Shape::Rect { width: 3.0, height: 4.0 }`. The function `area` decides by case with `match`: for a
circle, `Shape::Circle(radius)` hands the number in the parentheses to the variable `radius`; for a
rectangle, `Shape::Rect { width, height }` hands the two fields to `width` and `height`. `main` makes a
circle (radius 2) and a rectangle (width 3, height 4) and prints the area of each with two decimals: first
`12.57`, then `12.00`.

`Shape` is still one type, but each variant stores exactly the data that shape needs. A value is created
by naming the variant and giving it its data: `Shape::Circle(2.0)` looks like a function call, and
`Shape::Rect { width: 3.0, height: 4.0 }` looks like a struct literal. `match shape` compares the value
with the **pattern** of each arm, from top to bottom, and runs the first arm that fits. `Shape::Circle(radius)`
fits only a `Circle` and binds `radius` to the number stored inside (as a reference, `&f64`, because
`shape` is a `&Shape`), so the code after `=>` can use it. `&Shape` means `area` only borrows the shape to look at it, instead of
taking the whole shape over; Chapter 7 explains references. A variant can have no data (`Status::Active`), unnamed
data (`Circle(f64)`) or named fields (`Rect { … }`), and one enum can mix all three.

### Writing Methods for an Enum

> **📖 Glossary** (the new faces in this section)
> - **`||`**: the "or" of JavaScript. When either side is true, the result is `true`.
> - **`console.log(a, b)`**: when two things go inside the parentheses, separate them with a comma; they are printed with a space between them.
> - **Method**: a function that belongs to a type, written in an `impl` block and called with a dot, such as `status.describe()`. Chapter 4 wrote methods for a struct. An enum can have methods just the same.
> - **`&self`**: the first parameter of a method; it means "I only read this value". It is the value in front of the dot, and you do not pass it yourself when you call the method.
> - **`Self`**: inside an `impl` block, `Self` is shorthand for the type itself. In `impl OrderStatus { … }`, `Self::Paid` means the same as `OrderStatus::Paid`.
> - **`for _ in 0..4`**: repeats 4 times. "Which round is this?" is not needed, so the counter is written `_`.

The two sections above handed the enum to a standalone function. One step towards a real project: an order
has a status, and each status has its own rules, such as whether it can be cancelled and what the next step
is. In JavaScript the status is a string, so these rules can only be scattered across functions, and each
function recognizes those strings all over again:

```js
// JavaScript — the status is a string; the rules of each status are scattered over chains of if in different functions
const order = { id: 7, status: "pending" };

function describe(order) {
  if (order.status === "pending") return "waiting for payment";
  if (order.status === "paid") return "paid, not shipped yet";
  if (order.status === "shipped") return "on its way";
  return "unknown status";
}

function canCancel(order) {
  return order.status === "pending" || order.status === "paid";
}

console.log(describe(order), canCancel(order));   // waiting for payment true
order.status = "payed";                            // a typo: nothing complains
console.log(describe(order), canCancel(order));   // unknown status false
```

Nothing stops `order.status = "payed"`: the typo fits none of the `if` statements, so `describe` answers
`unknown status` and `canCancel` says `false`.

Rust writes "what to do in each status" as methods of the enum itself. Chapter 4 said that a method is like
a button on an appliance: the button is mounted on one appliance, and pressing it changes that appliance.
An enum can have buttons mounted on it just the same:

```rust
// Rust — the status is an enum; the rules that go with it are written in an impl block, next to the enum
#[derive(Debug)]
enum OrderStatus {
    Pending,
    Paid,
    Shipped,
}

impl OrderStatus {
    fn describe(&self) -> &'static str {       // &self: only reads this value
        match self {
            Self::Pending => "waiting for payment",
            Self::Paid => "paid, not shipped yet",
            Self::Shipped => "on its way",
        }
    }

    fn can_cancel(&self) -> bool {
        match self {
            Self::Pending | Self::Paid => true,
            Self::Shipped => false,
        }
    }

    fn advance(&self) -> Self {                // hands out the status of the next step
        match self {
            Self::Pending => Self::Paid,
            Self::Paid => Self::Shipped,
            Self::Shipped => Self::Shipped,    // already sent: it does not change any more
        }
    }
}

fn main() {
    let mut status = OrderStatus::Pending;     // only one of these three: no chance of a typo
    for _ in 0..4 {                            // 4 rounds; the count is not needed, so the counter is _
        println!("{:?}: {} (can cancel: {})", status, status.describe(), status.can_cancel());
        // the first line is Pending: waiting for payment (can cancel: true); the next three show Paid, Shipped, Shipped in turn
        status = status.advance();
    }
}
```

What the Rust code above does: `impl OrderStatus { … }` is an `impl` block holding the three methods written
for the enum. `describe` decides by case with `match self`: `self` is the status in front of the dot, and
`Self::Pending` is `OrderStatus::Pending`. In `can_cancel`, `Self::Pending | Self::Paid => true` means
"both of these statuses return `true`". `advance` (move one step forward) hands out a **new** `OrderStatus`,
which is why the return type is `Self`: the step after "waiting for payment" is "paid", the step after
"paid" is "shipped", and "shipped" does not change any more. `main` starts from `Pending` and repeats four
rounds: each round prints the status, the description and "can it be cancelled", and then moves to the next
status with `status = status.advance()`. The four lines of output are, in order, `Pending: waiting for
payment (can cancel: true)`, `Paid: paid, not shipped yet (can cancel: true)`,
`Shipped: on its way (can cancel: false)`, and once more `Shipped: on its way (can cancel: false)`.

Compare the two. The JavaScript code treats the status as text, and the rules are scattered over the
functions; here the three methods know only the three variants, and a misspelled name such as `Self::Payed`
cannot even be written — the compiler reports `E0599`, as at the start of this chapter. There is a second
advantage, which Chapter 6.1 goes into carefully: when you add a new variant later, say `Cancelled`, each of
the three `match`es reports an `E0004` and reminds you to add the rules of the new status; the chains of
`if` in JavaScript remind nobody.

***

## Pattern Matching

> **💡 Analogy**
> Chapter 4 compared `match` to a sorting machine. Look a little more closely here at the label on each bin: one label shows one exact number (`0`); another says "1, 2 and 3 all go here" (`1 | 2 | 3`); another has a sticky note next to it, "negative numbers only" (the guard `if n < 0`); another says "4 to 9" (`4..=9`). The parcels come off the conveyor belt and are compared with the bins one by one: when the label fits and the condition on the note holds too, the parcel drops into that bin, and the bins after it are not even looked at. The last bin has no other label; it says only "everything else goes here" (`_`).
>
> In program terms: the parcel is the value after `match`; the labels on the bins are the patterns; the notes are the guards; and the order of the bins is the order in which the arms are written — top to bottom, and the first one that fits wins.

### Values, Ranges and Guards

> **📖 Glossary** (the new faces in this section)
> - **`i32`**: the integer type used most often in Rust; it holds negative numbers, 0 and positive numbers. Chapter 3 covered it.
> - **`&'static str`**: the type of a string written directly in the code, such as `"zero"`.

JavaScript's `switch` only tests for equality. To sort by range or by some other condition, you have to
write an `if` as well:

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

In a Rust `match`, a pattern can say much more than "equal to this value":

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

What the Rust code above does: `category` does with one `match` what the JavaScript code needed a `switch`
and an `if` for. The five arms are tried in turn from top to bottom: `n` is `0`, return `"zero"`; it is one
of `1`, `2`, `3` (`1 | 2 | 3`), return `"small"`; `n if n < 0` is a pattern with a condition, and a negative
number returns `"negative"`; `4..=9` is a range, and the numbers from 4 to 9 return `"a few"`; the final `_`
fits all the numbers that are left and returns `"many"`. `main` tries 2, -1, 7 and 40, and prints `2 is
small`, `-1 is negative`, `7 is a few` and `40 is many` in turn.

The arms are tried from top to bottom; the first one whose pattern fits — and whose **guard**, the `if`
after the pattern, is true — is used. In `n if n < 0` the pattern is just the name `n`: it fits any value
and binds it, and the arm runs only if the condition holds. An `i32` has too many values to list, so `_`
is needed there; with an enum, leave `_` out and the compiler still checks the list.

### Structs and Tuples in Patterns

> **📖 Glossary** (the new faces in this section)
> - **Template literal**: a JavaScript string written in a pair of backticks; `${…}` inside it can hold a variable, which is replaced by its value when the program runs. It is the counterpart of `format!` in Rust.
> - **`&&`**: reads as "and". The result is true only when both sides are true.
> - **Tuple**: packs a few values into one group in order, such as `(5, 5)`. Chapter 5 covered it.
> - **`format!`**: builds a new `String` from several values in the shape you give it; each `{x}` is replaced by the value of the variable `x`.

In JavaScript, taking an object apart (destructuring) and testing a condition are two steps:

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

In Rust one pattern does both in a single step:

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

What the Rust code above does: `struct Point { x: i32, y: i32 }` is a struct with two integer fields. With
one `match`, the function `describe` does both steps of the JavaScript code, destructuring and `if`:
`Point { x: 0, y: 0 }` requires both `x` and `y` to be `0`; `Point { x: 0, y }` requires `x` to be `0` and
at the same time hands the `y` field to the variable `y`; `Point { x, y }` fits all the points that are left
and hands out both fields. `main` makes three points and prints `at the origin`, `on the y axis at 5` and
`at (3, 4)` in turn. At the end, `match (5, 5)` matches on a tuple: `(_, 0)` requires the second number to be
`0`, and `_` means "I do not care about the first number"; `(x, y) if x == y` is a pattern with a guard, and
when the two numbers are equal it returns `"on the diagonal"`; the two numbers of `(5, 5)` are equal, so it
prints `on the diagonal`.

`Point { x: 0, y }` reads as: a `Point` whose `x` is `0`, with `y` bound to the point's `y`. The
JavaScript version needs two steps, destructuring and then `if`; a pattern does both at once. A tuple
pattern such as `(_, 0)` applies one pattern to each element.

### More Examples of Binding and Guards

> **📖 Glossary** (the new faces in this section)
> - **`.length`**: how JavaScript asks "how long is it". `"hi".length` is 2, because `"hi"` has two characters.
> - **`for…of`**: `for (const message of messages) { … }` takes the elements of an array one by one, and runs the code inside the curly braces once for each.
> - **`u64`**: an integer type in Rust that holds only 0 and positive numbers, up to a very large limit. A file size is never negative, so that is the type to use.
> - **`String::new()`**: makes an empty `String`. `is_empty()` answers "is it empty", and `len()` gives its length (it counts bytes, as Chapter 3 said; letters such as those of `"hi"` take one byte each, so what is counted below is exactly the number of characters).
> - **Underscores in numbers**: `1_000_000` is 1000000. The underscores are only there to make it easier to read; they do not change the value.
> - **`*size`**: `message` is borrowed, so the `size` that is bound is not the number itself but a reference to that number; a `*` in front of `size` means "the number behind the reference", the same use as `*count` in Chapter 5. Chapter 7 has the details.

In the section "Variants That Carry Data", one variant matched one arm, and the data that came out was
used straight away in a calculation. But even for the same "file message", an empty file, a big file and an
ordinary file do not say the same thing. Back to the sorting machine at the start of this part: one variant
can take several bins, each with a label more detailed than the last, and some with a note stuck next to
them (a guard). First look at how JavaScript describes one message of a chat app:

```js
// JavaScript — look at the kind first, then check the data inside with if; the more specific conditions have to come first
function describe(message) {
  if (message.kind === "text") {
    if (message.body.length === 0) return "an empty text";
    return `a text of ${message.body.length} characters`;
  }
  if (message.size === 0) return `${message.name}: an empty file`;
  if (message.size > 1000000) return `${message.name}: a big file`;
  return `${message.name}: ${message.size} bytes`;
}

const messages = [
  { kind: "text", body: "hi" },
  { kind: "text", body: "" },
  { kind: "file", name: "notes.txt", size: 0 },
  { kind: "file", name: "movie.mp4", size: 7000000 },
  { kind: "file", name: "photo.jpg", size: 240000 },
];
for (const message of messages) console.log(describe(message));
```

The `if` statements are checked from top to bottom, so "an empty file" and "a big file" have to come before
the catch-all line at the end.

Rust does it all with one `match`:

```rust
// Rust — binding and guards together: first take the data out of the variant, then put a condition on it
enum Message {
    Text(String),                         // a text message: only a body
    File { name: String, size: u64 },     // a file message: file name and size in bytes
}

fn describe(message: &Message) -> String {
    match message {
        Message::Text(body) if body.is_empty() => String::from("an empty text"),
        Message::Text(body) => format!("a text of {} characters", body.len()),
        Message::File { name, size: 0 } => format!("{name}: an empty file"),
        Message::File { name, size } if *size > 1_000_000 => format!("{name}: a big file"),
        Message::File { name, size } => format!("{name}: {size} bytes"),
    }
}

fn main() {
    let messages = [
        Message::Text(String::from("hi")),
        Message::Text(String::new()),                             // an empty string
        Message::File { name: String::from("notes.txt"), size: 0 },
        Message::File { name: String::from("movie.mp4"), size: 7_000_000 },
        Message::File { name: String::from("photo.jpg"), size: 240_000 },
    ];
    for message in &messages {
        println!("{}", describe(message));    // a text of 2 characters, an empty text, notes.txt: an empty file, …
    }
}
```

What the Rust code above does: the enum `Message` has two variants: `Text(String)` holds the body;
`File { name, size }` is like a small struct and holds the file name and the size. The `match` in `describe`
has five arms although there are only two variants — one variant can have several arms, told apart by
guards and more detailed patterns:

- `Message::Text(body) if body.is_empty()`: first bind the body to `body`, then look at the guard: this arm
  runs only when the body is empty.
- `Message::Text(body)`: no guard; all the other text messages go here.
- `Message::File { name, size: 0 }`: a pattern can hold more than variable names; it can hold a concrete
  value as well. `size: 0` means "the `size` field must be 0", and `name` is bound to a variable as usual.
- `Message::File { name, size } if *size > 1_000_000`: take out the size, then use the guard to pick out
  the big files.
- `Message::File { name, size }`: no condition at all; it catches the file messages that are left.

Notice too that the JavaScript code has to start by asking whether `kind` is `"text"`; the Rust code does
not, because the pattern `Message::Text(…)` fits only text messages by itself.

`main` makes the same five messages as the JavaScript code and lets `describe` borrow them one by one with
`for message in &messages`. The five lines of output are exactly the same as in JavaScript:
`a text of 2 characters`, `an empty text`, `notes.txt: an empty file`, `movie.mp4: a big file` and
`photo.jpg: 240000 bytes`.

Three things are worth remembering. First, the arms are tried from top to bottom, so an arm with a
condition has to come before the catch-all arm. Move the last `Message::File { name, size }` to the front
of the three file arms and the two after it can never be reached; the compiler then reports an
`unreachable pattern` warning for each of them. Second, a guard has to follow a pattern; it cannot be an arm
on its own: `if size > 1_000_000 => …` does not compile, and a pattern has to bind `size` first. Third, the
guard says `*size` while the pattern says `size: 0` without it, and that is not a mistake: a pattern is
compared with the value itself and does not need to take the number out; a guard is an ordinary expression,
in which the bound `size` is only a reference, so comparing it with an integer takes `*size` first. Leave
out the `*` and the compiler reports `E0308`, meaning that you compared a reference with an integer; it also
suggests adding the `*`.

***

## `Option`: Instead of `null` and `undefined`

> **📖 Glossary** (the new faces in this section)
> - **`HashMap`**: Rust's "dictionary": give it a key and it looks up the matching value. Chapter 5 covered it.
> - **`NaN`**: the special value JavaScript uses for "not a number" (Not a Number), for example the result of `undefined + 1`.
> - **`toFixed(2)`**: a JavaScript method that turns a number into a string with two decimals.
> - **`TypeError`**: the exception JavaScript throws at run time when it finds that "the types do not match", for example when you try to read something out of `undefined`. (An exception is a value the program hands over when it reports an error.) The program stops on the spot.
> - **Optional chaining `?.`**: a question mark written in front of a `.`; it means "when the thing before it is `null` or `undefined`, do not read on: the whole expression is simply `undefined`".
> - **`??`**: JavaScript's operator that means "use the right-hand side when the left-hand side is missing"; it treats only `null` and `undefined` as missing.
> - **`continue`**: a keyword inside a loop that means "this round ends here; go straight to the next round" (Chapter 4 covered it).
> - **Panic**: the program stops by itself on a line, reports that something went wrong, and none of the code after it runs.
> - **Standard library**: the set of tools that comes with Rust; `Option` and `HashMap` are both in it.
> - **Signature**: the first line of a function, which gives the function's name, what parameters it takes and what type it returns.

In JavaScript any variable can hold `null` or `undefined`, and you find out when the line runs. In Rust
"no value" is part of the type: the enum `Option<T>` has two variants, `Some(value)` and `None`. The `T` in
`Option<T>` is a placeholder: `Option<i32>` means "there may be an `i32` in it, or there may not".

> **💡 Analogy**
> Two kinds of box. From the outside you cannot tell whether a JavaScript box has anything in it: to use what is inside, you can only reach straight in; when the box happens to be empty your hand grabs nothing, and the program stops with an error on that line. A Rust box has a label on the outside: one label says "there is something in here for sure"; the other says "there may be something, or there may not" (that is `Option`). When you meet a box with the second label, the rule is to open it and look first: when there is something (`Some`) you take it out and use it; when it is empty (`None`) you do the other thing you decided on in advance. Nobody may reach straight in without opening the box.
>
> In program terms: the box is the value; the label is the type (`Option<i32>` means "there may be an `i32` in it, or there may not"); "open it and look" is `match`, `if let`, `unwrap_or` and the other ways of dealing with `None`; and "no reaching in without opening it" is a rule the compiler enforces.

First look at what "no value" looks like in JavaScript:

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

Rust builds "no value" into the type, so the compiler makes you deal with it:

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

What the Rust code above does: `stock` is a `HashMap` with two products put in first: apples at 3 and bread
at 2. `stock.get("milk")` looks up milk, does not find it, and the result is `None`; `stock.get("bread")`
looks up bread, and the result is `Some(2)`. What follows are several ways of dealing with an `Option`.
`bread.map(|p| p * 2)`: `map` runs the small function you give it only when the box is not empty, and it
doubles the price of bread, giving `Some(4)`; `milk` is empty, `map` does nothing, and it is still `None`.
`milk.unwrap_or(0)` uses the `0` you give when the box is empty; `unwrap_or_default()` uses the type's own
default value, which for the integer `i32` is also `0`, so it prints `0 0`. Next, a `match` deals with the
two possibilities for milk; milk is `None`, so it prints `there is no milk`. `if let Some(price) = bread` is
shorthand for `match`: it runs the code inside the curly braces only when the value is `Some`, so it prints
`bread costs 2`. The loop at the end does the same thing as the JavaScript code, using `let … else`: when
`stock.get(name).copied()` is `Some(price)`, the price is handed to `price` and the program goes on; when
it is `None`, the `else` block runs, and `continue` skips this round. So it prints only `apple costs 3` and
`bread costs 2`.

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
after it, so it has to `return`, `break`, `continue` or panic. `get()` only borrows the value it finds and
returns `Option<&i32>`; `.copied()` copies the number and gives `Option<i32>`. `unwrap()` hands out the
value, or panics; that is fine in exercises and in the small examples of this book, but use it sparingly in
a program you hand to other people (Chapter 6.1 covers this).

### Common Mistakes

The code in this chapter is not hard to read, yet almost everyone runs into the same two mistakes once.
And do not let a long error message scare you: read the first line first, then look at the line that `-->`
points at.

**Mistake 1: writing only the variant's name in the pattern, and forgetting the enum's name.**

When you write a `switch` in JavaScript, you simply write the value after `case`. Many people then follow
that habit when they write a `match`:

```rust,ignore
// Rust — ❌ the pattern names only the variant, and forgets the name of the enum
enum OrderStatus {
    Pending,
    Shipped,
}

fn describe(status: &OrderStatus) -> &'static str {
    match status {
        Pending => "waiting for payment",
        Shipped => "on its way",
    }
}

fn main() {
    println!("{}", describe(&OrderStatus::Shipped));
}
```

```text
error[E0170]: pattern binding `Pending` is named the same as one of the variants of the type `OrderStatus`
 --> src/main.rs:9:9
  |
9 |         Pending => "waiting for payment",
  |         ^^^^^^^ help: to match on the variant, qualify the path: `OrderStatus::Pending`
  |
  = note: `#[deny(bindings_with_variant_name)]` on by default
```

The first line gives the error code `E0170` and one sentence, which says: there is a **binding** called
`Pending` whose name is the same as one of the variants of `OrderStatus`. Further down, `--> src/main.rs:9:9`
tells you where the error is: line 9, where the row of `^^^^^^^` is pointing straight at `Pending`. It turns
out that a name on its own in a pattern does not mean "equal to this name" but "hand the value to this
name" — as this chapter said when it covered guards, the `n` in `n if n < 0` fits any value. So the first
arm really says "take any value, and hand it to a new variable called `Pending`". If such a program ran,
every call would end up in this arm, and the `Shipped` arm would never be reached. Luckily, today's compiler
treats it as an error and does not let the program compile at all: only the first one is quoted above; the
compiler reports the same error for `Shipped` on line 10, and a few warnings follow, which you can ignore
for now. This check was not always this strict: it has been an error only since Rust 1.68 (released in
March 2023); earlier versions only warned, and the program compiled and ran all the same. The compiler has
guessed what you meant and tells you straight what to write: the full `OrderStatus::Pending`.

The fix is to give each variant the name of its enum:

```rust
// Rust — ✅ each variant is written with the name of the enum in front
#[derive(Debug)]
enum OrderStatus {
    Pending,
    Shipped,
}

fn describe(status: &OrderStatus) -> &'static str {
    match status {
        OrderStatus::Pending => "waiting for payment",
        OrderStatus::Shipped => "on its way",
    }
}

fn main() {
    for status in [OrderStatus::Pending, OrderStatus::Shipped] {
        println!("{:?} -> {}", status, describe(&status));   // Pending -> waiting for payment, then Shipped -> on its way
    }
}
```

**Mistake 2: the two arms give values of different types.**

A `match` as a whole has only one value, so every arm has to give a value of the same type. The easiest
place to trip up is text: one arm needs `format!` to build its sentence, and the other only needs a
ready-made one.

```rust,ignore
// Rust — ❌ one arm gives a String, the other gives a &str
enum OrderStatus {
    Pending,
    Shipped,
}

fn describe(status: &OrderStatus, total: u32) -> String {
    match status {
        OrderStatus::Pending => format!("waiting for {total} dollars"),
        OrderStatus::Shipped => "on its way",
    }
}

fn main() {
    println!("{}", describe(&OrderStatus::Shipped, 25));
}
```

```text
error[E0308]: `match` arms have incompatible types
  --> src/main.rs:10:33
   |
 8 |     match status {
   |     ------------ `match` arms have incompatible types
 9 |         OrderStatus::Pending => format!("waiting for {total} dollars"),
   |                                 -------------------------------------- this is found to be of type `String`
10 |         OrderStatus::Shipped => "on its way",
   |                                 ^^^^^^^^^^^^ expected `String`, found `&str`
   |
help: try using a conversion method
   |
10 |         OrderStatus::Shipped => "on its way".to_string(),
   |                                             ++++++++++++
```

The first line says that the arms of the `match` have incompatible types. Then look at the two rows of
marks: the long row of `-` under line 9 tells you that this arm gives a `String`; the row of `^` under
line 10 tells you where the trouble is: this arm gives a `&str` (a piece of borrowed text), while the
function promised to return a `String`. The compiler has even written the fix for you: add `.to_string()`
to the ready-made sentence and turn it into a `String` too.

```rust
// Rust — ✅ both arms give a String
enum OrderStatus {
    Pending,
    Shipped,
}

fn describe(status: &OrderStatus, total: u32) -> String {
    match status {
        OrderStatus::Pending => format!("waiting for {total} dollars"),
        OrderStatus::Shipped => "on its way".to_string(),    // turn the literal into a String
    }
}

fn main() {
    for status in [OrderStatus::Pending, OrderStatus::Shipped] {
        println!("{}", describe(&status, 25));   // waiting for 25 dollars, then on its way
    }
}
```

It works the other way round too: when both arms are to be ready-made sentences, change the return type to
`&'static str` and do not build a single `String`.

### Going Deeper: A Box Inside Another Box — An `Option` Inside an `Option`

> **💡 Analogy**
> A row of numbered lockers. You ask the attendant: "What is in locker 3?" There are three possible answers: there is no locker 3 at all; there is a locker 3, but it is empty; there is a note in locker 3. The first two both amount to "no note", but they are not the same thing: one is "there is no locker here", the other is "the locker is right there, it just has nothing in it".
>
> In program terms: the lockers are a `HashMap` table and the locker numbers are the keys; the outer `Option` answers "is there such a key", and the inner `Option` answers "does the value of that key hold anything". Open both layers, and only then do you have the note at the end.

When do you run into a box inside a box? When the values in the table are `Option`s themselves. Take a
table of settings: some settings hold a number, and others were explicitly set to "no" by the user. First
look at it in JavaScript:

```js
// JavaScript — "there is no such key" and "the value of this key is null" are two different things, but ?? treats them as one
const settings = { retries: null };        // the key retries is there and its value is null: the user explicitly said "do not retry"
console.log(settings.retries);            // null
console.log(settings.timeout);            // undefined — there is no timeout key at all
console.log(settings.retries ?? 5);       // 5 — ?? blends the two kinds of "nothing" into one
console.log(settings.timeout ?? 5);       // 5
console.log("retries" in settings, "timeout" in settings);   // true false — to tell them apart, you have to ask separately whether the key exists
```

`??` gives `5` for both: it cannot tell a key that is there with the value `null` from a key that is
missing.

In Rust, make the type of the value `Option<i32>`, and the "two things" are told apart by the type:

```rust
// Rust — the value itself is an Option: get() gives Option<&Option<i32>>, one more layer around the outside
use std::collections::HashMap;

fn main() {
    let mut settings: HashMap<&str, Option<i32>> = HashMap::new();
    settings.insert("retries", None);         // the key is there; its value is "nothing"
    settings.insert("timeout", Some(30));
    for key in ["retries", "timeout", "port"] {
        match settings.get(key) {             // the outer Some means "there is such a key"
            Some(Some(value)) => println!("{key} = {value}"),      // the key is there, and so is the value
            Some(None) => println!("{key} is set to nothing"),      // the key is there; the value is "nothing"
            None => println!("{key} is not in the table"),          // there is no such key at all
        }
    }
}
```

What the Rust code above does: `settings` is a `HashMap` whose keys are `&str` (which is why text such as
`"retries"` can be written straight in) and whose values are `Option<i32>`. Two entries are put in the
table: the value of `retries` is `None`, and the value of `timeout` is `Some(30)`. `settings.get(key)`
itself returns an `Option`: `None` when the key is missing, `Some(value)` when it is there. But the "value"
is itself an `Option`, so the type it returns is `Option<&Option<i32>>`: the outer layer means "is there
such a key", the inner one means "does the value hold anything". The `match` separates the three cases
with nested patterns: `Some(Some(value))` is "the key is there, and so is the value", `Some(None)` is "the
key is there, and the value is empty", `None` is "there is no such key at all". The loop looks up the
three keys `"retries"`, `"timeout"` and `"port"` in turn, and prints `retries is set to nothing`,
`timeout = 30` and `port is not in the table`.

The easiest mistake here is to open only one layer:

```rust
// Rust — only one layer is opened; what you have is still not the number
use std::collections::HashMap;

fn main() {
    let mut settings: HashMap<&str, Option<i32>> = HashMap::new();
    settings.insert("timeout", Some(30));
    if let Some(value) = settings.get("timeout") {     // the outer Some: there is a timeout key
        // let doubled = value * 2;                    // ❌ error[E0369]: cannot multiply `&Option<i32>` by `{integer}` (value is still an Option, not a number)
        if let Some(value) = value {                   // open one more layer
            println!("timeout = {value}");             // timeout = 30
        }
    }
}
```

`if let Some(value) = …` opens only the outer layer. Getting into the curly braces only shows that the
`timeout` key exists; the type of `value` is still `&Option<i32>`, with one more layer of `Option` wrapped
inside, not an `i32`, so multiplying it by 2 reports `E0369`. Write one more line,
`if let Some(value) = value`, to open the inner layer, and only then do you have the number. The two
layers can be opened at once as well: `if let Some(Some(value)) = settings.get("timeout")` has the same
effect.

When you do not care about the difference between "there is no such key" and "the value is empty", there
is no need to deal with the two layers separately. `flatten()` flattens the two layers into one, and it
does the same job as `??` in JavaScript:

```rust
// Rust — two layers pressed into one: the two kinds of "nothing" become one
use std::collections::HashMap;

fn main() {
    let mut settings: HashMap<&str, Option<i32>> = HashMap::new();
    settings.insert("timeout", Some(30));
    settings.insert("retries", None);
    for key in ["timeout", "retries", "port"] {
        println!("{} -> {:?}", key, settings.get(key).copied().flatten());   // timeout -> Some(30), retries -> None, port -> None
    }
}
```

`copied()` first copies the borrowed value, giving `Option<Option<i32>>`; `flatten()` then flattens the two
layers into one. You have seen the price: `retries` and `port` are both `None` now, and you can no longer
see that one is "the value is empty" and the other is "there is no such key". Do this only when you really
do not care about the difference. When each of the three cases has a meaning of its own, do it properly and
deal with them separately — or go one step further and define your own enum with three variants (say
`Missing`, `Unset` and `Value(i32)`), giving each case a name that says clearly what it means; Chapter 16
calls this way of thinking **making invalid states unrepresentable**. Chapter 6.1, which covers `map` and
`and_then`, comes across another kind of "box inside a box": there the two layers are put on by `map`,
whereas here they come with the data, since the values of the table are `Option`s to begin with.

### Quick Reference: `Option` Methods

| What you want | JavaScript | Rust |
|---|---|---|
| Run code only when there is a value | `if (x !== undefined) { … }` | `if let Some(x) = opt { … }` |
| Handle both cases | `x === undefined ? … : …` | `match opt { Some(x) => …, None => … }` |
| Leave early when there is no value | `if (x === undefined) return;` | `let Some(x) = opt else { return };` |
| A default value | `x ?? 0` | `opt.unwrap_or(0)`, or `opt.unwrap_or_default()` for the type's own default |
| Change the value inside | `x?.toString()` | `opt.map(\|x\| x.to_string())` |
| Get the value, or crash | `x.toString()` on `undefined` | `opt.unwrap()` — panics on `None` |

> 📌 **See also**: [Ch. 6.1 — Exhaustive Matching and Null Safety](ch06-1-exhaustive-matching-and-null-safety.md)
> shows what happens to every `match` when you add a variant later, and how `_` switches that check off; it
> also has the rest of the `Option` toolkit, such as `and_then`, `filter` and `?`;
> [Ch. 9 — Error Handling](ch09-error-handling.md) introduces `Result<T, E>`, the other enum you will use
> every day.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: The Area of a Shape</strong> (click to expand)</summary>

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
<summary><strong>🏋️ Exercise: A Safe Lookup</strong> (click to expand)</summary>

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

<details>
<summary><strong>🏋️ Exercise: A Traffic Light</strong> (click to expand)</summary>

**Challenge**: Write a traffic light. It has only three lights, red, green and yellow, and each change moves
it on to the next: red → green → yellow → red, around and around.

1. Define `enum Light` with three variants, `Red`, `Green` and `Yellow`, with `#[derive(Debug)]` in front.
2. Write a method `fn next(&self) -> Self` for it: the light after a red light is a green light, the light
   after a green light a yellow light, and the light after a yellow light a red light.
3. Write one more method, `fn can_go(&self) -> bool`: only a green light returns `true`. List all three
   variants; do not use `_`.
4. In `main`, start from a red light and repeat six rounds: each round prints the colour of the light and
   the result of `can_go`, and then moves on to the next light with `light = light.next()`.

<details>
<summary>🔑 Solution</summary>

```rust
#[derive(Debug)]
enum Light {
    Red,
    Green,
    Yellow,
}

impl Light {
    fn next(&self) -> Self {
        match self {
            Light::Red => Light::Green,
            Light::Green => Light::Yellow,
            Light::Yellow => Light::Red,
        }
    }

    fn can_go(&self) -> bool {
        match self {
            Light::Red | Light::Yellow => false,
            Light::Green => true,
        }
    }
}

fn main() {
    let mut light = Light::Red;
    for _ in 0..6 {
        println!("{:?} (can go: {})", light, light.can_go());   // Red (can go: false), then Green, Yellow, and the same again from the start
        light = light.next();
    }
}
```

The six lines of output are, in order, `Red (can go: false)`, `Green (can go: true)` and
`Yellow (can go: false)`, and then those three lines repeat once more. If you take a shortcut and write
`_ => false` as the first arm of `can_go`, the program still compiles and runs today, with only one more
warning, `unreachable pattern`, saying that the `Light::Green` arm can never be reached; but when you add a
"flashing yellow" variant later, nothing at all reminds you about this place in `can_go`: the new variant
quietly falls into the `_` arm.

**Key takeaway**: with "which light comes next" written into a method of the enum itself, `main` does not
have to think about the order; it just calls `next()` over and over. The return type `Self` means "the same
type as the value it was called on".

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Rock, Paper, Scissors</strong> (click to expand)</summary>

**Challenge**: Write a referee function that decides who won a round of rock, paper, scissors.

1. Define `enum Hand` with three variants, `Rock`, `Paper` and `Scissors`, with `#[derive(PartialEq)]` in
   front; `==` is needed in a moment to compare two hands.
2. Write `fn play(a: Hand, b: Hand) -> &'static str`: it returns `"player 1 wins"` when `a` wins,
   `"player 2 wins"` when `b` wins, and `"draw"` for a tie.
3. Inside `play`, use one `match` on the pair `(a, b)`, with only three arms in total. The first arm uses
   `|` to put the three combinations in which `a` wins together: rock against scissors, paper against rock,
   and scissors against paper. The second arm is `(x, y) if x == y`: bind the two hands to `x` and `y`,
   then use the guard to ask whether it is a tie. The third arm uses `_` to catch what is left.
4. In `main`, print one round each of rock against scissors, paper against rock, rock against rock, and
   scissors against rock.

<details>
<summary>🔑 Solution</summary>

```rust
#[derive(PartialEq)]
enum Hand {
    Rock,
    Paper,
    Scissors,
}

fn play(a: Hand, b: Hand) -> &'static str {
    match (a, b) {
        (Hand::Rock, Hand::Scissors) | (Hand::Paper, Hand::Rock) | (Hand::Scissors, Hand::Paper) => "player 1 wins",
        (x, y) if x == y => "draw",
        _ => "player 2 wins",
    }
}

fn main() {
    println!("{}", play(Hand::Rock, Hand::Scissors));    // player 1 wins
    println!("{}", play(Hand::Paper, Hand::Rock));       // player 1 wins
    println!("{}", play(Hand::Rock, Hand::Rock));        // draw
    println!("{}", play(Hand::Scissors, Hand::Rock));    // player 2 wins
}
```

**Key takeaway**: `match (a, b)` first pairs the two values into a tuple and then matches on it, so one
pattern can look at both hands at once; `|` can also merge several tuple patterns into one arm. The
`x == y` in the guard uses `PartialEq`, which is why step 1 derives it.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Turning Text Into an Enum</strong> (click to expand)</summary>

**Challenge**: Data from outside the program is all text. Suppose you are writing a small game, and what
arrives when the player presses an arrow key is text such as `"up"`. Write the code that turns it into an
enum, and then find the opposite direction.

1. Define `enum Direction` with the four variants `Up`, `Down`, `Left` and `Right`, with `#[derive(Debug)]`
   in front.
2. Inside `impl Direction { … }`, write an associated function `fn from_text(text: &str) -> Option<Direction>`.
   It has no `self`: `"up"`, `"down"`, `"left"` and `"right"` each return the matching variant, wrapped in
   `Some`; every other piece of text returns `None`. Write it with one `match` on `text`, with `_` as the
   last arm.
3. Write one more method, `fn opposite(&self) -> Direction`: up is opposite to down, down to up, left to
   right, and right to left.
4. In `main`, do the following for each of the three pieces of text `"up"`, `"left"` and `"jump"`: for a
   direction it recognizes, print `up: the opposite is Down`; for one it does not, print
   `jump is not a direction`. Use `match` to deal with the `Option` that `from_text` returns.

<details>
<summary>🔑 Solution</summary>

```rust
#[derive(Debug)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn from_text(text: &str) -> Option<Direction> {    // an associated function: no self, called with Direction::from_text(…)
        match text {
            "up" => Some(Direction::Up),
            "down" => Some(Direction::Down),
            "left" => Some(Direction::Left),
            "right" => Some(Direction::Right),
            _ => None,                                 // text it does not know: return None
        }
    }

    fn opposite(&self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

fn main() {
    for text in ["up", "left", "jump"] {
        match Direction::from_text(text) {
            Some(direction) => println!("{text}: the opposite is {:?}", direction.opposite()),   // up: the opposite is Down, then left: the opposite is Right
            None => println!("{text} is not a direction"),                                       // jump is not a direction
        }
    }
}
```

**Key takeaway**: the text appears only once, at the very edge of the program. `from_text` turns it into an
enum, or says "not recognized" with `None`; from then on the inside of the program only passes `Direction`
around, and there is no need to compare strings again in place after place. The return type
`Option<Direction>` says "it may not be recognized" right in the function signature.

</details>
</details>

***
