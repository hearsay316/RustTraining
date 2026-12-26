## Traits and Generics

> **What you'll learn:** how a Rust trait compares to a TypeScript interface, how to define and
> implement traits, how to accept "any type that can do X" with `impl Trait` or `<T: Trait>`, how to
> write generic structs, and when to reach for `Box<dyn Trait>`.
>
> **Difficulty:** 🟡 Intermediate

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **TypeScript**: a way of writing JavaScript with added type annotations. It adds a compile step that catches many errors before the program ever runs.
> - **Interface**: the name TypeScript gives to a shape, for example "an object with a `summarize` method". Anything with that shape satisfies the interface.
> - **Trait**: a list of abilities. It says which things a type can do. When a type implements a trait, it can do everything on the list.
> - **Implement** (`impl` for short): actually doing, for a type, the things the list asks for.
> - **Signature**: a method's name, parameters and return type, for example `summarize(&self) -> String`. What a trait lists is signatures.
> - **Generics**: code templates with blanks in them; a concrete type is filled in when the code is used.
> - **Type parameter**: the name of a blank, written in angle brackets, for example `T`. It is replaced by a concrete type when the code is used.
> - **Constraint**: a limit on which types may go into the blank, for example "a type that can be compared".
> - **`impl Trait`**: a shorthand written in parameter or return position. In parameter position it means "any type that implements this trait is accepted"; in return position it means "returns one particular type that implements this trait, without naming it".
> - **Monomorphisation**: at compile time, the compiler copies the generic code once for each concrete type that is filled in.
> - **Compile time / run time**: compile time is like reading the recipe before cooking — the program is not running yet and the compiler is checking your code; run time is like actually lighting the stove — the program is running. Chapter 3 covered this.
> - **Reference and borrow**: to borrow is to use a value without taking ownership, only borrowing it from its owner for a while; a reference is the signpost you are handed when you borrow, which says where the thing is. `&article` means "borrow `article`". Chapter 7 covered this.
> - **`Box`**: an envelope. Anything of any size fits in it, and whoever holds the envelope does not need to know what is inside or how big it is. Chapter 9 covered this.
> - **Trait object** (`dyn Trait`): a value of which you only know "it can do the things on the list", not which concrete type it is; that is only settled once the program runs.

If you know TypeScript, you know the idea of "a value that has certain methods". Rust expresses the
same idea with **traits**. The difference is in how strictly it is checked, and in what happens at
run time.

First, an analogy.

> **💡 Analogy**
> A TypeScript interface is like a job ad that says "must be able to give summary reports". As long as
> the applicant really can do it, they match, and nobody has to stamp anything. A Rust trait is a job
> ad too (a list of abilities), but a far more formal one: it needs a signed statement saying "the type
> `Article` can do everything on the `Summary` list".
>
> In program terms: the job ad is the trait or the interface, and "must be able to give summary
> reports" is the `summarize` method; the applicant is a type, here `Article`; the signed statement is
> `impl Summary for Article`.

### TypeScript's Way: Interfaces and Structural Typing

TypeScript gives a shape a name with an interface, and any object with that shape counts — nobody has
to declare that it belongs.

```ts
// TypeScript — an interface names a shape; any object with that shape counts
interface Summarizable {
  summarize(): string;
}

const article = {
  title: "Ownership in five minutes",
  summarize() {
    return `Article: ${this.title}`;
  },
};

const item: Summarizable = article;    // article never declared that it belongs to the interface; the shape matches, so this is fine
console.log(item.summarize());         // Article: Ownership in five minutes
```

Nobody declared `article` to be part of the interface, and it carries an extra `title` that the
interface does not mention; neither matters, because TypeScript only looks at the shape: `article`
does have a `summarize()` method, so the check passes.

One small note: when a type annotation sits directly on a freshly written object, as in
`const item: Summarizable = { title: "…", summarize() { … } }`, TypeScript is stricter and rejects the
extra `title` as an error. That is why the object is stored in a variable first and only then handed
to `item`.

Plain JavaScript goes one step further and does not even name the shape: if the object has the
method, calling it works. This is called *duck typing* — "if it walks like a duck and quacks like a
duck, it is a duck".

### Defining and Implementing a Trait

A Rust trait is a list of method signatures. A type that wants to count as `Summary` must say so with
an `impl` block — matching the shape is not enough.

```rust
// Rust — a trait, one implementation, and a function that accepts any Summary
trait Summary {
    fn summarize(&self) -> String;
}

struct Article {
    title: String,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("Article: {}", self.title)
    }
}

fn print_summary(item: &impl Summary) {
    println!("{}", item.summarize());
}

fn main() {
    let article = Article { title: String::from("Ownership in five minutes") };
    println!("{}", article.summarize());     // Article: Ownership in five minutes
    print_summary(&article);                 // Article: Ownership in five minutes
}
```

What the Rust code above does: it comes in three steps.

- `trait Summary { … }` declares the method every `Summary` must have.
- `impl Summary for Article` provides the method for `Article` — the counterpart of
  `class Article implements Summarizable`, but it works for any type, and it can be written anywhere,
  away from the type's definition.
- `fn print_summary(item: &impl Summary)` accepts a reference to *any* type that implements
  `Summary`; `impl Trait` in argument position is a shorthand for a type parameter with that
  constraint (the Generics section below goes into detail).

In `main`, `article.summarize()` is called directly, and then `print_summary` borrows `article`; both
calls print the same line, `Article: Ownership in five minutes`.

Rust checks traits **by declaration**, TypeScript checks interfaces **by shape**. A struct with a
method called `summarize` but no `impl Summary for …` is not a `Summary`.

### Default Methods

A trait can provide a method body. Types that implement the trait get it for free and may replace it.
A method with a body like this is a **default method**; one with only a signature, like `summarize`
above, is a **required method**, and every type has to write it itself.

```rust
// Rust — preview() is written once and inherited by every implementation
trait Summary {
    fn summarize(&self) -> String;

    fn preview(&self) -> String {
        let text = self.summarize();
        if text.chars().count() <= 20 {
            text
        } else {
            let cut: String = text.chars().take(18).collect();
            format!("{cut}...")
        }
    }
}

struct Article {
    title: String,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("Article: {}", self.title)
    }
}

fn main() {
    let article = Article { title: String::from("Ownership in five minutes") };
    println!("{}", article.preview());    // Article: Ownership...
}
```

`Article` implements only `summarize`; `preview` is already written in the trait, and `Article` uses
it as it is: it takes the full summary and returns it unchanged when that is no longer than 20
characters; when it is longer, it cuts it down to the first 18 characters and appends `...`.

`text.chars()` makes the text come out character by character, `.count()` counts how many there are,
and `.take(18)` keeps only the first 18. All three steps count characters, not bytes, so the cut can
never split a character in half. Cutting a piece of UTF-8 text at a byte position would easily break
one.

> **📖 Glossary** (the new faces in this section)
> - **`#[derive(…)]` (derive)**: an attribute — the `#[…]` notation — written above a type, meaning "compiler, please write this part of the code for me". It is a kind of macro (code that writes code); Chapter 9 introduced macros, and Chapter 12.1 shows how it works.
> - **`Debug`, `Clone`, `PartialEq`**: three lists of abilities that are used all the time. `Debug` turns a value into text for programmers, `Clone` makes an independent copy, and `PartialEq` compares by value (`==`).

Some traits are needed so often that the compiler can implement them for you: `#[derive(Debug, Clone,
PartialEq)]` on a struct gives it the `Debug` format for printing in logs, an independent copy through
`Clone`, and a `==` that compares by value through `PartialEq` — in JavaScript, `===` (strict
equality) on two objects is `false` unless they are the same object.

### Overriding a Default Method

> **📖 Glossary** (the new faces in this section)
> - **Override**: a type that implements the trait writes a method with the same name as a default method in its own `impl` block, and its version replaces the default one.
> - **Superclass and subclass**: in JavaScript, two classes joined by `extends`. The class inherited from is the superclass (parent class); the one that inherits is the subclass. A subclass has all the methods of its superclass and may replace any of them with its own version.

The `preview` above is a default method written in the trait. A default method is not "use it as it
is, or nothing": a type that implements the trait can write a method with the same name in its `impl`
block and replace it with its own version. This is called **overriding**.

In JavaScript, when you want a group of objects to share one written method, the usual way is classes
and inheritance: the method goes in the parent class, and the subclasses inherit it with `extends`.

```js
// JavaScript — a method you want to "write once, share everywhere" needs classes and inheritance
class Item {
  preview() {                        // written in the parent class: every subclass uses this version
    const text = this.summarize();   // first get the full summary
    if (text.length <= 20) return text;
    return text.slice(0, 18) + "...";   // too long: cut down to the first 18 characters, then append ...
  }
}

class Ad extends Item {              // extends: Ad is a kind of Item, and has all of Item's methods
  summarize() {
    return `SALE: ${this.slogan}`;
  }
  preview() {                        // its own version …
    return "AD: " + super.preview(); // … super.preview() calls the version written in the parent class
  }
}

const ad = new Ad();                 // new Ad(): build an object from the class Ad
ad.slogan = "learning Rust is fun";
console.log(ad.summarize());         // SALE: learning Rust is fun
console.log(ad.preview());           // AD: SALE: learning Rus...
```

`Item` has no `summarize` of its own; it relies on a subclass to write one. `Ad` does, and it replaces
the inherited `preview` with its own version, which calls the parent's version with `super.preview()`.

Rust has no "parent class", so it has no `super` either. A default method written in a trait can be
used as it is (as `Article` does above), or replaced by writing a method with the same name in the
`impl` block:

```rust
// Rust — overriding a default method; the logic both sides share becomes an ordinary function
fn shorten(text: String) -> String {             // the logic both sides share: shorten it when it is too long
    if text.chars().count() <= 20 {
        text
    } else {
        let cut: String = text.chars().take(18).collect();
        format!("{cut}...")
    }
}

trait Summary {
    fn summarize(&self) -> String;

    fn preview(&self) -> String {
        shorten(self.summarize())
    }
}

struct Article {
    title: String,
}

struct Ad {
    slogan: String,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("Article: {}", self.title)
    }
}

impl Summary for Ad {
    fn summarize(&self) -> String {
        format!("SALE: {}", self.slogan)
    }

    fn preview(&self) -> String {               // override: replace it with a version of its own
        format!("AD: {}", shorten(self.summarize()))
    }
}

fn main() {
    let article = Article { title: String::from("Ownership in five minutes") };
    let ad = Ad { slogan: String::from("learning Rust is fun") };
    println!("{}", article.preview());    // Article: Ownership...
    println!("{}", ad.preview());         // AD: SALE: learning Rus...
}
```

What the Rust code above does: compared with the `preview` in the Default Methods section, the
`preview` here hands the "shorten it when it is too long" part to an ordinary function, `shorten`,
which does the same job as `Item`'s `preview()` in the JavaScript above. `Article` has no `preview` of
its own, so it uses the default one. `impl Summary for Ad` has a `preview`, so `Ad`'s `preview` is this
version: it puts `AD: ` in front and leaves the shortening to `shorten` as well. That is why `main`
prints `Article: Ownership...` first and `AD: SALE: learning Rus...` second.

Why the detour, with an extra `shorten`? Because Rust has nothing that corresponds to
`super.preview()`. A trait is not a parent class: inside `Ad`'s own `preview`, whether you write
`self.preview()` or `Summary::preview(self)`, what gets found is `Ad`'s own version. It calls itself,
which calls itself again, and it never stops until the program crashes (the compiler gives a warning
that says `cannot return without recursing`). To let two versions share a piece of logic, write that
logic as an ordinary function and have both call it.

One more difference from inheritance: neither `Article` nor `Ad` is a subclass of the other; each just
implements the same list. An interface in TypeScript can only hold method signatures, not bodies, so
"write once, share everywhere" has to move to classes; a Rust trait carries default methods itself,
so any type that implements the trait can use the method straight away.

***

## Generics

The `impl Summary` parameter above was a shorthand. The full form names the type parameter, the same
idea as `T extends …` in TypeScript — for example `function f<T extends Summarizable>(item: T)`, read
as "`T` must satisfy `Summarizable`" — and it can do more.

### Generic Functions

```rust
// Rust — both arguments are the same type T, and T can be ordered
fn pick<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

fn main() {
    println!("{}", pick(3, 9));             // 9
    println!("{}", pick("pear", "fig"));    // pear
    // println!("{}", pick(3, "fig"));      // ❌ error[E0308]: mismatched types
}
```

What the Rust code above does: `pick` takes two values of the same type and returns the larger one.
`pick(3, 9)` prints `9`; `pick("pear", "fig")` prints `pear`, because strings are compared character
by character, and the first letter of `pear`, `p`, comes after the `f` of `fig`.

`T: PartialOrd` reads "any type `T` that implements `PartialOrd`", the trait behind the `>`
operator — the same idea as a constraint on a type parameter in TypeScript. The
return type is `T`, so the function gives back one of the two values it received, and both arguments
must be of that same type — which is why calling it with a number and a string gets the compiler's
`E0308`. Several constraints are joined with `+`: `T: PartialOrd + Clone`.

### Generic Structs

Structs can take type parameters too. The `impl` block repeats them, and a method may ask for more
than the struct does.

```rust
// Rust — a generic struct with two impl blocks
use std::fmt::Display;

struct Pair<T> {
    first: T,
    second: T,
}

impl<T> Pair<T> {
    fn new(first: T, second: T) -> Pair<T> {
        Pair { first, second }
    }

    fn swap(self) -> Pair<T> {
        Pair { first: self.second, second: self.first }
    }
}

// this block needs more: T must be printable
impl<T: Display> Pair<T> {
    fn describe(&self) -> String {
        format!("({}, {})", self.first, self.second)
    }
}

fn main() {
    let pair = Pair::new("left", "right").swap();
    println!("{}", pair.describe());    // (right, left)
}
```

What the Rust code above does: `Pair::new("left", "right")` builds a pair whose `first` is `"left"`
and whose `second` is `"right"`; `.swap()` exchanges the two, and `describe()` prints them as
`(right, left)`.

A `Pair<Article>` would still have `new` and `swap`; `describe` exists only for element types that
implement `Display`, because only the second `impl` block asks for it (`Display` is the list of
abilities for turning a value into text that a person can read).

### Two Type Parameters

`Pair<T>` has one type parameter. There can be more than one blank: each blank gets its own name, and
each is filled with a type of its own.

```js
// JavaScript — key and value can be anything; nobody checks the type
function makeEntry(key, value) {
  return { key, value };            // build an object with a key property and a value property
}

const price = makeEntry("apple", 3);
console.log(price.key + ": " + price.value * 2);     // apple: 6

const oops = makeEntry("pear", "three");             // a slip of the hand: the value is a string
console.log(oops.key + ": " + oops.value * 2);       // pear: NaN — nothing stops it, the program runs on
```

The first call gets the number `3`, so `price.value * 2` is `6`. The second gets the string `"three"`;
`"three" * 2` is not a number, so the result is `NaN`, and the program just runs on.

Rust can leave one blank for the key and another for the value, and keep track of which type fills
each:

```rust
// Rust — one type parameter for the key, another for the value
use std::fmt::Display;

struct Entry<K, V> {
    key: K,
    value: V,
}

impl<K, V> Entry<K, V> {
    fn new(key: K, value: V) -> Entry<K, V> {
        Entry { key, value }
    }
}

// this block needs more: both K and V must be printable
impl<K: Display, V: Display> Entry<K, V> {
    fn show(&self) -> String {
        format!("{}: {}", self.key, self.value)
    }
}

fn main() {
    let price = Entry::new("apple", 3);       // this is an Entry<&str, i32>
    println!("{}", price.show());             // apple: 3
    // let oops: Entry<&str, i32> = Entry::new("pear", "three");
    // ❌ error[E0308]: mismatched types (the value must be an i32, but a &str is passed)
}
```

What the Rust code above does: `struct Entry<K, V>` has two type parameters. The field `key` has type
`K` and the field `value` has type `V`. So `Entry<&str, i32>` means "the key is a piece of text and the
value is an integer". `Entry::new("apple", 3)` builds exactly that, and `show()` prints `apple: 3`.
`show` sits in the `impl` block that asks for both `K` and `V` to be printable; the two constraints
are separated by a comma. The last two lines of `main` are commented out: `oops` is declared as
`Entry<&str, i32>`, but a string is given in the value's place, and the compiler reports `E0308`. In
JavaScript the matching line quietly works out to a `NaN` only once the program runs; here it is
stopped at compile time.

The names of type parameters are up to you; by convention they are `K` and `V` (for key and value), or
`A`, `B`, `T`, `U`. Each type parameter can have a constraint of its own: an `impl` block written
`impl<K: Display, V> Entry<K, V>` only asks that the key be printable and asks nothing of the value.

### What Happens at Run Time

TypeScript generics disappear when the code is compiled — at run time a `Pair<string>` is just an
object. Rust does the opposite: for every concrete type you use, the compiler generates a specialised
copy of the generic code. This is called **monomorphisation**. `pick(3, 9)` and `pick("pear", "fig")`
end up as two ordinary functions, for `i32` and for `&str`, with no look-up at run time. The price is
compiled size and compile time when a generic is used with many types.

***

## Static or Dynamic Dispatch

> **📖 Glossary** (the new faces in this section)
> - **Dispatch**: how a program finds the code that should run when a method is called. Decided at compile time, it is static dispatch, the route generics take; looked up while the program runs, it is dynamic dispatch, the route trait objects take.
> - **Method table**: a lookup table that says, for a value of a given type, which piece of code each of its methods corresponds to. Calling a method through a trait object means looking in this table first.
> - **Inline**: the compiler copies the code being called straight into the place that calls it, saving the step of "jump over there and jump back".

Generic code has one limit: the compiler must know the concrete type at every call. Sometimes you want
the opposite — a list of things of different types that all implement the same trait, the way a
TypeScript array typed `Summarizable[]` can hold objects of different classes.

First, an analogy.

> **💡 Analogy**
> Generics are like made-to-measure clothes: when you know in advance who the customer is, you make
> one set just for them, and it fits best — but a set has to be made for every kind of customer. A
> trait object is like a universal remote control: whatever the TV, as long as they all support the
> same set of buttons, the remote works with any of them; the price is that every button press makes
> the remote look up "which function is this button on this TV".
>
> In program terms: the customers are the concrete types filled into the blanks, such as `i32` or
> `&str`; the set made just for them is the specialised code that monomorphisation copies out, that
> is, static dispatch. The universal remote is a trait object such as `Box<dyn Summary>`, which takes
> the dynamic-dispatch route; the TVs are the types that implement `Summary`, "the same set of
> buttons" is the methods listed on the trait, and looking up "which one is this button" is the
> lookup in the method table.

```rust
// Rust — a Vec holds one type; Box<dyn Summary> holds "some type that implements Summary"
trait Summary {
    fn summarize(&self) -> String;
}

struct Article {
    title: String,
}

struct WeatherReport {
    city: String,
    temp_celsius: f64,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("Article: {}", self.title)
    }
}

impl Summary for WeatherReport {
    fn summarize(&self) -> String {
        format!("{}, {}°C", self.city, self.temp_celsius)
    }
}

fn main() {
    let article = Article { title: String::from("Ownership in five minutes") };
    let weather = WeatherReport { city: String::from("Oslo"), temp_celsius: 4.5 };
    // let items = vec![article, weather];    // ❌ error[E0308]: expected `Article`, found `WeatherReport`
    let items: Vec<Box<dyn Summary>> = vec![Box::new(article), Box::new(weather)];
    for item in &items {
        println!("{}", item.summarize());
    }
}
```

What the Rust code above does: an article and a weather report each implement `Summary`. To put them
into one `Vec`, `vec![article, weather]` does not work, because a `Vec` holds one type: the compiler
reports `E0308`. Switch to `Vec<Box<dyn Summary>>`, with `Box::new(…)` putting each of the two values
into an envelope (a `Box`), and the list holds nothing but "some thing that can do `Summary`"; the
loop calls `summarize()` on each in turn and prints `Article: Ownership in five minutes`, then
`Oslo, 4.5°C`.

`dyn Summary` means "some type that implements `Summary`; which one is decided at run time". It is
the closest Rust gets to a TypeScript interface used as a value type. Such a value is called a **trait
object**. It needs indirection — a `Box`, as here, or a reference — because the compiler does not know
its size.

Who finds the method at a call is called **dispatch**: *static dispatch* when the compiler settles it
ahead of time, *dynamic dispatch* when it is looked up while the program runs.

| | Generics, `impl Trait` | `Box<dyn Trait>` |
|---|---|---|
| Concrete type known | at compile time | at run time |
| The call | a direct call, often inlined | through a table of methods, looked up at run time |
| One list, many types | no — every `Vec<T>` has one `T` | yes |
| Cost | larger program when used with many types | a small cost per call |

In practice: use generics by default — that is static dispatch; use `Box<dyn Trait>` — that is
dynamic dispatch — when you need mixed types in one place or when the set of types is not known until
run time.

### Mixing In a Type That Cannot Do It

A JavaScript array holds whatever you put in it. As long as every element has a certain method, the
loop can call it on each in turn — that is duck typing, as said before. But as soon as one element
does not have the method, the program fails at the very moment it reaches it.

```js
// JavaScript — an array holding objects of different kinds
const email = { subject: "Homework", message() { return `Mail: ${this.subject}`; } };
const reminder = { text: "buy milk", message() { return `Reminder: ${this.text}`; } };
const photo = { name: "cat.png" };            // this object has no message method

for (const item of [email, reminder]) {
  console.log(item.message());                // prints Mail: Homework, then Reminder: buy milk
}

for (const item of [email, reminder, photo]) {
  // console.log(item.message());             // ❌ TypeError: item.message is not a function (the program crashes on photo's turn)
}
```

The first loop is fine, since both elements have `message()`. The array of the second loop also holds
`photo`: on its turn `item.message` is `undefined`, the code calls it all the same, and the program
throws a `TypeError` — which is why that line has to stay commented out. Nothing warns you until the
program gets there.

Rust moves this step to compile time:

```rust
// Rust — a type that cannot do the things on the list does not get into this list
trait Notify {
    fn message(&self) -> String;
}

struct Email {
    subject: String,
}

struct Reminder {
    text: String,
}

struct Photo {
    name: String,
}

impl Notify for Email {
    fn message(&self) -> String {
        format!("Mail: {}", self.subject)
    }
}

impl Notify for Reminder {
    fn message(&self) -> String {
        format!("Reminder: {}", self.text)
    }
}

// note: there is no impl Notify for Photo

fn main() {
    let email = Email { subject: String::from("Homework") };
    let reminder = Reminder { text: String::from("buy milk") };
    let photo = Photo { name: String::from("cat.png") };
    // let items: Vec<Box<dyn Notify>> = vec![Box::new(email), Box::new(reminder), Box::new(photo)];
    // ❌ error[E0277]: the trait bound `Photo: Notify` is not satisfied (Photo does not implement Notify)
    let items: Vec<Box<dyn Notify>> = vec![Box::new(email), Box::new(reminder)];
    for item in &items {
        println!("{}", item.message());    // prints Mail: Homework, then Reminder: buy milk
    }
    println!("{}", photo.name);            // cat.png — photo is still there; it is just not in the list
}
```

What the Rust code above does: `Email` and `Reminder` both declare, with `impl Notify for …`, that
they can do the things on the `Notify` list, so they go into `Vec<Box<dyn Notify>>`. `Photo` makes no
such declaration: uncomment the line that puts `photo` into the list, and the compiler reports
`E0277`, because `Photo` does not implement `Notify`. The loop prints `Mail: Homework`, then
`Reminder: buy milk`. The last line prints `cat.png`, which shows that there is nothing wrong with
`photo` itself; it just cannot get into this list.

Now imagine another situation: the list is built up item by item while the program runs, and the
object without `message` only turns up at the very end. JavaScript notices only when the program gets
there; Rust refuses to let such a thing into the list before the program runs at all.

### Returning a Type You Do Not Name

`impl Trait` also works in return position: "this returns exactly one type that implements the trait,
but I will not spell it out".

```rust
// Rust — impl Trait as a return type, and its limit
trait Shout {
    fn shout(&self) -> String;
}

impl Shout for &str {
    fn shout(&self) -> String {
        format!("{}!", self.to_uppercase())
    }
}

impl Shout for i32 {
    fn shout(&self) -> String {
        format!("{}!", self)
    }
}

fn headline() -> impl Shout {
    "rust"
}

// fn report(loud: bool) -> impl Shout {
//     if loud { "rust" } else { 42 }         // ❌ error[E0308]: `if` and `else` have incompatible types
// }

fn report(loud: bool) -> Box<dyn Shout> {
    if loud { Box::new("rust") } else { Box::new(42) }
}

fn main() {
    println!("{}", headline().shout());      // RUST!
    println!("{}", report(false).shout());   // 42!
}
```

`headline` is fine: it returns one concrete type only, `&str`. The commented-out `report` is not: it
wants to return `impl Shout`, but its two branches produce two different types (`&str` and an
integer), and the compiler reports `E0308`, saying that the types of `if` and `else` do not match. To
say "one of several types, chosen at run time", put the trait object behind a `Box` — like returning
an object typed as an interface in TypeScript. So the later `report`, which returns `Box<dyn Shout>`,
is fine, and the two calls in `main` print `RUST!` and `42!`.

### A Rule to Know: `impl` Blocks Need a Type or Trait of Your Own

You may write `impl SomeTrait for SomeType` only when the trait or the type is defined in your own
crate (a Rust crate is what an npm package is: a whole program, or a library). You cannot implement
the standard library's `Display` for `String` (neither the trait nor the type is yours), nor add
methods of its own to the standard library's `Vec<T>` — the methods written in `impl Vec<T> { … }`.
This keeps two crates from defining the same method for the same type. The other way round is fine:
implement a trait of your own for a foreign type, as `impl Shout for &str` above does.

| What you want to write | Example | Allowed? |
|---|---|---|
| your own trait, for a foreign type | `impl Summary for String` | yes |
| a foreign trait, for your own type | `impl Display for Article` | yes |
| a foreign trait, for a foreign type | `impl Display for String` | no — `E0117` |
| methods of their own for a foreign type | `impl String { … }` | no — `E0116` |

There are two ways round it. One is to define a trait of your own and implement it for the type (the
Common Mistakes section below has an example); the other is to define a very small "new type" of your
own that wraps the foreign type inside it, which
[Ch. 10.1 — Generic Constraints](ch10-1-generic-constraints.md) demonstrates.

### Common Mistakes

Two errors from this chapter are worth knowing: one from generics, one from the "type or trait of
your own" rule.

**Mistake 1: a generic function uses a method, but the constraint is missing.**

When you write a generic function it is easy to forget one thing: to you, `T` obviously "can print",
but all the compiler knows is that `T` is "any type at all". An ability that is not on the list does
not count.

```rust,ignore
// Rust — ❌ wanting T to print itself, without telling the compiler that "the T passed in can print"
fn show<T>(label: &str, value: T) {
    println!("{}: {}", label, value);
}

fn main() {
    show("count", 42);
}
```

```text
error[E0277]: `T` doesn't implement `std::fmt::Display`
 --> src/main.rs:3:31
  |
3 |     println!("{}: {}", label, value);
  |                   --          ^^^^^ `T` cannot be formatted with the default formatter
  |                   |
  |                   required by this formatting parameter
  |
  = note: in format strings you may be able to use `{:?}` (or `{:#?}` for pretty-print) instead
help: consider restricting type parameter `T` with trait `Display`
  |
2 | fn show<T: std::fmt::Display>(label: &str, value: T) {
  |          +++++++++++++++++++
```

Look only at the arrows and at the `help` at the end. The `^^^^^` points at `value` and means: `T`
does not implement `Display`, so it cannot be printed with `{}`. The `help` already spells out the
fix, `consider restricting type parameter`, and even adds `: std::fmt::Display` after the `T` on line
2. The `note` in between mentions another route (switch to `{:?}`, the print format meant for
programmers); for now take the route the `help` shows.

`main` only passes `42`, and `i32` can of course print, so why the error? Because when the compiler
checks `show`, it looks only at the function's own signature and body, not at who calls it. `show<T>`
promises "any type will do", and `println!("{}")` accepts only printable types; those two statements
do not agree. The fix is to make the promise smaller:

```rust
// Rust — ✅ with the constraint: telling the compiler that "the T passed in can certainly print"
use std::fmt::Display;

fn show<T: Display>(label: &str, value: T) {
    println!("{}: {}", label, value);
}

fn main() {
    show("count", 42);        // count: 42
    show("name", "Ada");      // name: Ada
    // show("names", vec![String::from("Ada")]);
    // ❌ error[E0277]: `Vec<String>` doesn't implement `std::fmt::Display`
}
```

With `T: Display`, the `{}` in the body makes sense. The new limit is now the caller's to keep: pass
a type that cannot print, and the error lands on the calling line, not inside the function.

**Mistake 2: wanting to add a method of your own to a foreign type.**

The standard library's `Vec` is handy, and a thought easily comes up: would it not be nice if every
`Vec<String>` had a `total_length` method? So you write an `impl` block like this:

```rust,ignore
// Rust — ❌ wanting to add a method of your own to the standard library's Vec
impl Vec<String> {
    fn total_length(&self) -> usize {
        let mut total = 0;
        for text in self {
            total += text.len();
        }
        total
    }
}

fn main() {
    let words = vec![String::from("Ownership"), String::from("in")];
    println!("{}", words.total_length());
}
```

```text
error[E0116]: cannot define inherent `impl` for a type outside of the crate where the type is defined
 --> src/main.rs:2:1
  |
2 | impl Vec<String> {
  | ^^^^^^^^^^^^^^^^ impl for type defined outside of crate
  |
  = help: consider defining a trait and implementing it for the type or using a newtype wrapper like `struct MyType(ExternalType);` and implement it
  = note: for more details about the orphan rules, see <https://doc.rust-lang.org/reference/items/implementations.html?highlight=orphan#orphan-rules>
```

The first line is the reason: `Vec` is defined in another crate, so you cannot add methods to it with
`impl Vec<String> { … }`. There is really another error after it, `E0599`, saying that `total_length`
cannot be found on line 14 — the `impl` block above was not accepted, so of course the method does
not exist. The long `help` line gives two routes: define a trait and implement it for the type, or
wrap it in a "new type".

The first fix: define a trait of your own and implement it for `Vec<String>`. A trait of your own
with a foreign type is allowed:

```rust
// Rust — ✅ define a trait of your own, then implement it for Vec<String>
trait TotalLength {
    fn total_length(&self) -> usize;
}

impl TotalLength for Vec<String> {
    fn total_length(&self) -> usize {
        let mut total = 0;
        for text in self {
            total += text.len();
        }
        total
    }
}

fn main() {
    let words = vec![String::from("Ownership"), String::from("in")];
    println!("{}", words.total_length());    // 11
}
```

The call is still `words.total_length()`, so it feels as if the method had been added to
`Vec<String>`. (Inside the method, `self` is a reference to the list, so `for text in self` takes the
strings out one by one.) A trait defined on purpose to add methods to a foreign type is often called
an extension trait. The second fix is the "new type" mentioned before, which Chapter 10.1
demonstrates. If all you want is to work out a result, the easiest way is an ordinary function such as
`fn total_length(words: &[String]) -> usize`.

### Going Deeper: Where the Cost of Generics and Trait Objects Really Comes From

> **📖 Glossary** (the new faces in this section)
> - **Byte**: the small unit for measuring storage space. An English letter or a digit usually takes one byte.
> - **`size_of`**: a function in the standard library that tells you how many bytes a value of a type takes. It is written `size_of::<Type>()`.
> - **`&dyn Trait`**: a borrowed trait object. It is a reference to somebody else's value, typed as "some type that can do the things on this list" instead of the original concrete type.
> - **Heap**: the big warehouse a program asks for space from only while it runs. Chapter 7 covered it.

The table earlier said: the cost of generics is "a larger program when used with many types", and the
cost of trait objects is "a small cost per call". Where do those two statements come from?

> **💡 Analogy**
> Stay with the remote control for a moment. A made-to-measure remote remembers one thing only: which
> TV it is for. Press a button, and the command goes straight to that TV. A universal remote has to remember
> one more thing: besides "which TV it is for", it also has a note tucked inside saying "where the
> button lookup table for this TV is kept". That is why it is twice as thick as the made-to-measure
> one; and every button press means first finding that table, looking up "which function does this
> button stand for", and only then sending the command.
>
> In program terms: the made-to-measure remote is an ordinary reference, such as `&Email`. Which type
> it points at is known at compile time, so it remembers one thing only: where the thing is. The
> universal remote is a trait object, such as `&dyn Notify`: which concrete type it points at is not
> known at compile time, so besides "where the thing is" it also remembers "where the method table
> is"; finding the table is the dynamic dispatch described earlier.

"Twice as thick" is something you can measure yourself. `size_of` tells you how many bytes a value of
a type takes:

```rust
// Rust — a borrowed trait object, and what it holds inside
use std::mem::size_of;

trait Notify {
    fn message(&self) -> String;
}

struct Email {
    subject: String,
}

struct Reminder {
    text: String,
}

impl Notify for Email {
    fn message(&self) -> String {
        format!("Mail: {}", self.subject)
    }
}

impl Notify for Reminder {
    fn message(&self) -> String {
        format!("Reminder: {}", self.text)
    }
}

fn main() {
    let email = Email { subject: String::from("Homework") };
    let reminder = Reminder { text: String::from("buy milk") };

    let list: Vec<&dyn Notify> = vec![&email, &reminder];    // borrowed trait objects: no Box, no copy
    for item in &list {
        println!("{}", item.message());      // prints Mail: Homework, then Reminder: buy milk
    }

    println!("{}", size_of::<&Email>());       // 8  — an ordinary reference remembers one thing: where the value is
    println!("{}", size_of::<&dyn Notify>());  // 16 — a trait object remembers two: where the value is, and where the method table is
}
```

What the Rust code above does: `list` has the type `Vec<&dyn Notify>`, and what it holds are "borrowed
trait objects". `&email` is an ordinary reference to begin with; when it goes into this list, the
compiler adds the address of the method table for it. The loop that follows works exactly like the
one with `Vec<Box<dyn Notify>>` earlier, and prints the same two lines, `Mail: Homework` and
`Reminder: buy milk`. The last two lines measure how much each kind of reference takes: an ordinary
reference `&Email` is 8 bytes, and a trait object `&dyn Notify` is 16 bytes. That is on a 64-bit
computer, where one address takes 8 bytes. Addresses are smaller on a 32-bit computer, and there the
two numbers are usually 4 and 8.

`&dyn Notify` is a trait object without a `Box`: it copies nothing and asks for no room on the heap,
it only borrows. It suits the case of "borrow it, call it, and be done". You need `Box<dyn Trait>`
only when it is to be stored in a struct that outlives the current function, or when the things in
the list have no other home: then the `Box` owns them.

Now the cost of the two approaches can be stated clearly:

- **Generics (static dispatch)**: for every type that is filled in, the compiler copies the code once. The more types are used, the bigger the program and the slower the compile. The gain is that every copy knows exactly which type it faces: which method is called is fixed at compile time, so the compiler can safely copy the code being called straight into the place that calls it — that is, inline it.
- **Trait objects (dynamic dispatch)**: one copy of the code serves all types, and more types do not mean more copies. The price has three parts: every trait object remembers one address more than an ordinary reference; every method call first looks in the method table; and the compiler does not know in advance which piece of code a call will land on, so optimisations such as inlining are often out of reach.
- **`Box<dyn Trait>` has one thing more than `&dyn Trait`**: `Box::new(…)` has to ask for room on the heap. Both look up the method table the same way; the only difference is who owns the value: `&dyn Trait` borrows, `Box<dyn Trait>` holds it itself.

So when choosing, you can ask yourself three questions:

1. Do I just want to accept "any type that can do this" and have them come in one by one? Use
   generics: write the parameter as `impl Trait`, or `<T: Trait>`.
2. Does one list or one field have to hold several types mixed together, or are the types only known
   at run time? Use `Box<dyn Trait>`; for a quick borrow, `&dyn Trait`.
3. Are you using a trait object only because it looks like a TypeScript interface? Go back to
   generics. Written as generics, the compiler can make that specialised copy for every type.

A last reminder: these costs are usually small. Write the code clearly and correctly first, and think
about speed afterwards. What is really worth watching is a place that gets called a great many times
(such as the inside of a big loop); there generics are the better choice, and as for how much faster
they really are, only your own measurement counts.

### Quick Reference: Traits and Generics in TypeScript and Rust

| TypeScript | Rust |
|---|---|
| `interface Summarizable { summarize(): string }` | `trait Summary { fn summarize(&self) -> String; }` |
| a class `implements` it, or an object simply matches | `impl Summary for Article` |
| `function f<T extends Summarizable>(item: T)` | `fn f(item: &impl Summary)` or `fn f<T: Summary>(item: &T)` |
| `Summarizable[]` holding different classes | `Vec<Box<dyn Summary>>` |
| `function f(): Summarizable` | `fn f() -> impl Summary` or `Box<dyn Summary>` |
| `class Pair<A, B>`; generics vanish at run time | `struct Pair<A, B>`; specialised code per type |
| `===` compares objects by reference | `#[derive(PartialEq)]` compares by value |

> 📌 **See also**: [Ch. 10.1 — Generic Constraints](ch10-1-generic-constraints.md) goes deeper into
> `where` clauses, associated types and blanket implementations;
> [Ch. 11 — From and Into Traits](ch11-from-and-into-traits.md) covers the standard traits for
> conversions; [Ch. 12 — Closures and Iterators](ch12-closures-and-iterators.md) builds on generics
> with `impl Fn` and the `Iterator` trait.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: A List of Different Things</strong> (click to expand)</summary>

**Challenge**: Write a `Describable` trait and put different types into one list.

1. The trait has `fn describe(&self) -> String` and a default method `announce` that returns
   `"Attention: "` followed by `describe()`.
2. Implement it for a `Planet` struct and a `Song` struct. `Song` overrides `announce` to return
   `"Now playing: "` followed by its title.
3. Write `fn print_all(items: &[Box<dyn Describable>])` that prints `announce()` for every item.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — trait objects let one list hold different types
trait Describable {
    fn describe(&self) -> String;

    fn announce(&self) -> String {
        format!("Attention: {}", self.describe())
    }
}

struct Planet {
    name: String,
}

struct Song {
    title: String,
}

impl Describable for Planet {
    fn describe(&self) -> String {
        format!("planet {}", self.name)
    }
}

impl Describable for Song {
    fn describe(&self) -> String {
        format!("song {}", self.title)
    }

    fn announce(&self) -> String {
        format!("Now playing: {}", self.title)
    }
}

fn print_all(items: &[Box<dyn Describable>]) {
    for item in items {
        println!("{}", item.announce());
    }
}

fn main() {
    let items: Vec<Box<dyn Describable>> = vec![
        Box::new(Planet { name: String::from("Mars") }),
        Box::new(Song { title: String::from("Blue") }),
    ];
    print_all(&items);
}
```

Running it prints `Attention: planet Mars`, then `Now playing: Blue`.

**Key takeaway**: `Planet` keeps the default `announce`, `Song` replaces it, and `print_all` does not
need to know which is which — the trait object finds the right method at run time.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Areas of Different Shapes</strong> (click to expand)</summary>

**Challenge**: Define a `Shape` trait, let different shapes work out their own area, put them into one
list and add up the total area.

1. `Shape` has a required method `fn area(&self) -> f64` and a default method `fn report(&self) -> String`.
   The default method returns `"Area: "` followed by the area.
2. Implement `Shape` for `Rectangle { width: f64, height: f64 }` (the area is width times height) and
   `Circle { radius: f64 }` (the area is `3.14159 * radius * radius`).
3. Override `report` for `Circle`: return `"Round shape, area: "` followed by the area, with `{:.2}`
   keeping two decimal places.
4. Write `fn total_area(shapes: &[Box<dyn Shape>]) -> f64`, adding up the areas of all the shapes in
   the list.
5. In `main`, build a rectangle of width `3.0` and height `4.0` and a circle of radius `2.0`, and put
   them into a `Vec<Box<dyn Shape>>`. Print `report()` for each, then print the total area (to two
   decimal places).

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — define the Shape trait, and use trait objects to put different shapes into one list
trait Shape {
    fn area(&self) -> f64;

    fn report(&self) -> String {
        format!("Area: {}", self.area())
    }
}

struct Rectangle {
    width: f64,
    height: f64,
}

struct Circle {
    radius: f64,
}

impl Shape for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.14159 * self.radius * self.radius
    }

    fn report(&self) -> String {
        format!("Round shape, area: {:.2}", self.area())
    }
}

fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    let mut total = 0.0;
    for shape in shapes {
        total += shape.area();
    }
    total
}

fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Rectangle { width: 3.0, height: 4.0 }),
        Box::new(Circle { radius: 2.0 }),
    ];
    for shape in &shapes {
        println!("{}", shape.report());
    }
    println!("Total: {:.2}", total_area(&shapes));
}
```

Running it prints `Area: 12`, then `Round shape, area: 12.57`, then `Total: 24.57`.

**Key takeaway**: every type writes the required method (`area`) itself; the default method
(`report`) can be used as it is or overridden. `total_area` takes a `&[Box<dyn Shape>]`: a slice of
trait objects, and it does not need to know which kind of shape each one is.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: A Generic Function That Only Borrows</strong> (click to expand)</summary>

**Challenge**: Write a generic function that finds the largest item in a list. It only borrows the
list and takes nothing away.

1. The signature is `fn largest<T: PartialOrd>(items: &[T]) -> Option<&T>`.
2. Return `None` when the list is empty. Otherwise assume the first item is the largest, then compare
   item by item and switch whenever a larger one turns up; finally hand back a reference to the
   largest item, wrapped in `Some(…)`.
3. In `main`, call it once with the array `[3, 9, 4]` and once with `["pear", "fig", "apple"]`, then
   once with an empty `Vec<i32>`. Print the results with `{:?}`.
4. After the calls, the original array and list must still be usable — for example, print
   `numbers.len()` once more.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — a generic function can borrow without taking too: it returns a reference to the largest item of the list
fn largest<T: PartialOrd>(items: &[T]) -> Option<&T> {
    if items.is_empty() {
        return None;
    }
    let mut best = &items[0];         // assume the first item is the largest
    for item in items {
        if item > best {              // a larger one turns up: remember it instead
            best = item;
        }
    }
    Some(best)
}

fn main() {
    let numbers = [3, 9, 4];
    println!("{:?}", largest(&numbers));     // Some(9)
    println!("{}", numbers.len());           // 3 — numbers was not taken away

    let words = ["pear", "fig", "apple"];
    println!("{:?}", largest(&words));       // Some("pear")

    let empty: Vec<i32> = Vec::new();
    println!("{:?}", largest(&empty));       // None
}
```

Running it prints `Some(9)`, `3`, `Some("pear")`, `None`, in that order.

**Key takeaway**: generics and borrowing work together. The function takes a slice `&[T]` and gives
back a reference `&T` to one of its items, so the list stays with the caller all along. The constraint
`T: PartialOrd` makes the `>` in the body make sense; an empty list has no "largest item", which is
why the return type is `Option<&T>`.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: A Struct with Two Type Parameters</strong> (click to expand)</summary>

**Challenge**: Write a struct with two type parameters, then swap its two items.

1. Define `struct Labeled<Label, Value>` with two fields: `label: Label` and `value: Value`.
2. In `impl<Label, Value> Labeled<Label, Value>`, write the associated function
   `new(label: Label, value: Value)`, then the method `fn swap(self) -> Labeled<Value, Label>`, which
   exchanges the two items. Note that the two type parameters trade places in the return type too.
3. Write another `impl` block, one that asks for `Label` and `Value` to implement `Display`. Put in
   it the method `fn describe(&self) -> String`, which returns `(label, value)`.
4. In `main`, build `Labeled::new("score", 97)` and print its `describe()`; then call `swap()` and
   print once more.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — two type parameters: after the swap, the types swap too
use std::fmt::Display;

struct Labeled<Label, Value> {
    label: Label,
    value: Value,
}

impl<Label, Value> Labeled<Label, Value> {
    fn new(label: Label, value: Value) -> Labeled<Label, Value> {
        Labeled { label, value }
    }

    fn swap(self) -> Labeled<Value, Label> {
        Labeled { label: self.value, value: self.label }
    }
}

// this block needs more: Label and Value must both be printable
impl<Label: Display, Value: Display> Labeled<Label, Value> {
    fn describe(&self) -> String {
        format!("({}, {})", self.label, self.value)
    }
}

fn main() {
    let item = Labeled::new("score", 97);     // this is a Labeled<&str, i32>
    println!("{}", item.describe());          // (score, 97)
    let swapped = item.swap();                // this is a Labeled<i32, &str>
    println!("{}", swapped.describe());       // (97, score)
}
```

Running it prints `(score, 97)`, then `(97, score)`.

**Key takeaway**: each type parameter is filled with a type of its own, and `Labeled<&str, i32>` and
`Labeled<i32, &str>` are two different types. While `swap` exchanges the two items, the return type
changes from `Labeled<Label, Value>` to `Labeled<Value, Label>` as well.

</details>
</details>

***
