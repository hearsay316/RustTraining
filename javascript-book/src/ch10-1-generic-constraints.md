## Generic Constraints

> **What you'll learn:** how to write long constraints with a `where` clause, the details of `impl
> Trait`, associated types such as the `Item` of an `Iterator`, blanket implementations and the
> new-type pattern.
>
> **Difficulty:** 🔴 Advanced

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Trait**: a list of abilities. It says which things a type can do. When a type implements a trait, it can do everything on the list. Chapter 10 covered traits.
> - **Constraint**: a limit on which types may go into the "blank" of a generic, written after `T:`.
> - **Type parameter**: the name of a blank, written in angle brackets, for example `T` or `U`. It is replaced by a concrete type when the code is called.
> - **`where` clause**: a way of moving the constraints behind the parameter list. It means exactly the same thing as writing them in the angle brackets.
> - **`impl Trait`**: a shorthand written in parameter or return position, read as "a type that can do the things on this trait's list". Chapter 10 introduced it; this chapter covers the details.
> - **Associated type**: a type written inside a trait, which each implementation picks for itself.
> - **Iterator and `Item`**: an iterator is a conveyor belt that hands out one item after another until none are left. `Iterator` is the list of abilities that says "how to be an iterator" in Rust, and the associated type it carries is called `Item`: the type of what comes out. Chapter 12 goes into detail.
> - **Trait object** (`dyn Trait`): a value of which you only know "it can do the things on the list", not which concrete type it is. Chapter 10 covered trait objects.
> - **Blanket implementation**: an `impl` written for a whole family of types at once.
> - **New-type pattern**: defining a small struct of your own that wraps somebody else's type inside it, so that you can give it methods of your own.
> - **Compile time / run time**: compile time is like reading the recipe before cooking — the program is not running yet and the compiler is checking your code; run time is like actually lighting the stove — the program is running. Chapter 3 covered this.

Chapter 10 showed generics with one short constraint: `T: PartialOrd`. Real code needs more — several
constraints, constraints that relate two type parameters, traits that carry a type of their own. This
chapter adds those tools.

### `where` Clauses: Constraints That Stay Readable

> **📖 Glossary** (terms of this section)
> - **`Debug`**: the list of abilities for turning a value into text for programmers, printed with `{:?}`. Chapter 3 covered it.
> - **Slice**: written `&[T]` (where `T` is any type), it means "borrow a stretch of values to look at", without copying. Chapter 7 covered slices.
> - **Closure**: a small function that can be stored and called later, written `|parameter| value`, for example `|item| item == target`. It is the counterpart of a JavaScript arrow function. Chapter 12 goes into detail.
> - **`Option` and `usize`**: `Option` is the box for "maybe there is one, maybe there is not": when there is, it is `Some(value)`; when there is not, it is `None` (Chapter 6 covered it). `usize` is an integer type that can hold only non-negative numbers, often used for indexes (Chapter 3 covered it).

Constraints written in the angle brackets of a function with two type parameters are soon hard to read:
`fn print_pairs<T: Debug, U: Debug>(left: &[T], right: &[U])`. A `where` clause says the same thing
after the parameter list.

```rust
// Rust — the same constraints, written after the parameters
use std::fmt::Debug;

fn print_pairs<T, U>(left: &[T], right: &[U])
where
    T: Debug,
    U: Debug,
{
    for (a, b) in left.iter().zip(right) {
        println!("{a:?} {b:?}");
    }
}

fn main() {
    print_pairs(&[1, 2], &["one", "two"]);   // 1 "one", then 2 "two"
}
```

What the Rust code above does: `print_pairs` takes two lists, `zip` pairs them up like the teeth of a
zip, and each pair is printed in the `{:?}` Debug format (the view for programmers): first `1 "one"`,
then `2 "two"`. `T` and `U` must be printable (`Debug` is the list of abilities for turning a value
into text for programmers), and the two lines under `where` say so.

With one or two short constraints, most code keeps them in the angle brackets; with more, it uses
`where`. Both mean the same thing.

A constraint can also relate two parameters to each other:

```rust
// Rust — "T can be compared with a U"
fn position_of<T, U>(items: &[T], target: &U) -> Option<usize>
where
    T: PartialEq<U>,
{
    items.iter().position(|item| item == target)
}

fn main() {
    let names = vec![String::from("Ada"), String::from("Grace")];
    println!("{:?}", position_of(&names, &"Grace"));    // Some(1)
}
```

What the Rust code above does: `position_of` searches the list from the start, finds the first item
that equals `target`, and returns its index wrapped in `Some`. `"Grace"` is the second item of
`names`, with the index 1, so `Some(1)` is printed.

The list holds `String` values and the target is a `&str`. That works because the standard library
says `String: PartialEq<&str>` — a `String` can be compared with a `&str` without allocating.

There can be more than one constraint. Every ability the body uses needs its list among the
constraints; leave one out, and the compiler points at the line that needs it. The next function
uses three abilities. First, the JavaScript:

```js
// JavaScript — the function uses three abilities, and none of them is written down
function award(scores, copies) {
  let best = scores[0];
  for (const score of scores) {
    if (score > best) best = score;       // uses "can be compared"
  }
  console.log("best:", best);             // uses "can be printed"
  return Array(copies).fill(best);        // uses "can be copied N times"
}

console.log(award([3, 9, 5], 3));          // prints best: 9, then [ 9, 9, 9 ]
console.log(award(["pear", "fig"], 2));    // prints best: pear, then [ 'pear', 'pear' ]
// the third call prints best: { name: 'Ada' }, then [ { name: 'Ada' }, { name: 'Ada' } ] — quietly wrong
console.log(award([{ name: "Ada" }, { name: "Grace" }], 2));
```

The first two calls pass numbers and strings, which can be compared, so the answers are right. The
third passes two objects: `>` cannot compare an object with an object, so the comparison never says
"greater" and `best` stays the first item, `{ name: "Ada" }` — no error, just a wrong answer.

```rust
// Rust — for every ability the body uses, its list is in where
use std::fmt::Debug;

fn award<T>(scores: &[T], copies: usize) -> Vec<T>
where
    T: PartialOrd + Clone + Debug,
{
    let mut best = scores[0].clone();     // Clone: make a copy first
    for score in scores {
        if *score > best {                // PartialOrd: compare
            best = score.clone();         // Clone: copy the item that wins
        }
    }
    println!("best: {best:?}");           // Debug: print
    let mut result = Vec::new();
    for _ in 0..copies {
        result.push(best.clone());        // Clone: copy it out several times
    }
    result
}

#[derive(Debug, Clone)]
struct Player {
    name: String,
    points: u32,
}

fn main() {
    println!("{:?}", award(&[3, 9, 5], 3));           // prints best: 9, then [9, 9, 9]
    println!("{:?}", award(&["pear", "fig"], 2));     // prints best: "pear", then ["pear", "pear"]

    let players = [
        Player { name: String::from("Ada"), points: 9 },
        Player { name: String::from("Grace"), points: 4 },
    ];
    println!("{} has {} points", players[0].name, players[0].points);   // Ada has 9 points
    // println!("{:?}", award(&players, 1));          // ❌ error[E0277]: can't compare `Player` with `Player` (Player has not learned to compare yet)
}
```

What the Rust code above does: `award` does the same job as the JavaScript version; the difference
is all in the signature. In the line `T: PartialOrd + Clone + Debug` under `where`, `+` reads "and":
`T` can be compared, can be copied, and can be printed. Next to each use in the body, the comment
names the list it needs; delete any one of them and the compiler reports an error on the line that
uses it, and its help tells you which list to add (the Common Mistakes section of Chapter 10 showed
an error of that kind). `score` in the loop is a borrowed reference, so the comparison needs `*score`
first: `*` means "the value behind the reference" (Chapter 7 covered it).

`main` builds two `Player`s that carry points. A `Player` can be printed and copied, but it has not
learned to compare yet — the compiler does not know whether to compare by name or by points. So
`award(&players, 1)` does not compile and reports `E0277`; the call that quietly worked out wrong in
the JavaScript version cannot run at all here. To let a `Player` compare, add
`#[derive(PartialEq, PartialOrd)]` to it, and the compiler compares the fields in order for you:
`name` first, and `points` only when that does not settle it. That is your decision; the compiler
will not guess for you.

### `impl Trait` in Detail

`impl Trait` has two jobs, and they behave differently.

**In argument position**, `fn print(item: &impl Summary)` is an abbreviation of
`fn print<T: Summary>(item: &T)`. One difference shows when there are two such parameters:
`fn both(a: impl Summary, b: impl Summary)` allows two different types, while
`fn both<T: Summary>(a: T, b: T)` demands the same type. Use the named form whenever the parameters
must agree.

**In return position**, `-> impl Summary` promises one concrete type, chosen inside the function and
kept secret from the caller. Two limits follow from that:

- All branches must return the same type (Chapter 10 showed the error).
- The caller can use only the trait's methods. It cannot write `let x: ConcreteType = f();`
  (`ConcreteType` here stands for some concrete type name), and it cannot pass the value to a function
  that wants the concrete type.

Constraints can be combined: `-> impl Summary + Clone` returns a type that implements both traits.

The second limit is visible in TypeScript too: once a function's return type is written as an
interface, the caller sees only the methods of that interface. The first limit does not exist there:
a TypeScript function can return objects of different types from different branches; as Chapter 10
said, that corresponds to `Box<dyn Trait>` in Rust.

```ts
// TypeScript — the return type is an interface; which type the function picks inside, nobody outside needs to know
interface Summarizable {
  summarize(): string;
}

function make(): Summarizable {
  const article = {
    title: "Draft",
    summarize() {
      return `Article: ${this.title}`;
    },
  };
  return article;                  // article has a summarize method, so it satisfies the interface
}

const a = make();
console.log(a.summarize());        // Article: Draft
// console.log(a.title);           // ❌ compile error: property title does not exist on type Summarizable
```

`a` has the type `Summarizable`, so `a.summarize()` is fine. `a.title` is refused: the interface
never promised that property, even though it really is there while the program runs.

```rust
// Rust — the return type is a promise; the caller can use only the abilities that were promised
trait Summary {
    fn summarize(&self) -> String;
}

#[derive(Clone)]
struct Article {
    title: String,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("Article: {}", self.title)
    }
}

fn make() -> impl Summary {
    Article { title: String::from("Draft") }
}

fn make_copyable() -> impl Summary + Clone {
    Article { title: String::from("Draft") }
}

fn main() {
    let a = make();
    println!("{}", a.summarize());     // Article: Draft — the method Summary promised
    // println!("{}", a.title);        // ❌ error[E0609]: no field `title` on type `impl Summary` (the caller cannot see the fields of Article)
    // let backup = a.clone();         // ❌ error[E0599]: no method named `clone` found for opaque type `impl Summary` (Clone was never promised)

    let b = make_copyable();
    let backup = b.clone();            // ✅ the return type promised Clone
    println!("{} | {}", b.summarize(), backup.summarize());    // Article: Draft | Article: Draft
}
```

What the Rust code above does: the return type of `make()` is `impl Summary`, meaning "one
particular type that can do `Summary`, without telling you which". So `a.summarize()` is fine but
`a.title` is not — the same idea as in the TypeScript: only what was promised can be seen. Copying
is refused too: `Article` has `#[derive(Clone)]`, but the return type never promised `Clone`, so the
caller does not know that. `make_copyable()` writes its return type as `impl Summary + Clone`,
promising one list more, and then `b.clone()` works.

### Not Every Trait Works as `dyn Trait`

> **📖 Glossary** (the new faces in this section)
> - **`Self`**: inside a trait, `Self` means "the type that implements this trait". For example, when `Counter` below implements `Iterator`, `Self` is `Counter`.
> - **`Box`**: an envelope. Anything of any size fits in it, and whoever holds the envelope does not need to know what is inside or how big it is. Chapter 9 covered this.

A trait object finds methods through a table at run time. That only works when every method has the
same shape for every type, so a trait with a method that returns a `Self` value directly (a method
that returns only a reference such as `&Self` does not work either), or a method with its own type
parameters, cannot be used as `dyn Trait`. The compiler then reports `E0038`, with the words
`the trait … is not dyn compatible`: this trait cannot be used as `dyn Trait`. `Box<dyn Clone>` does
not exist for precisely this reason: `clone` returns `Self`. Try it yourself, and the compiler's
reason will be that `Clone` requires `Self: Sized`, that is, "the size of the type must be known at
compile time". As Chapter 10 said, the compiler does not know how big a trait object is, so a trait
object cannot be a `Clone` either.

The usual way round it is to add a method that returns a copy inside an envelope (a `Box`):

```rust
// Rust — copying a trait object without naming its concrete type
trait Summary {
    fn summarize(&self) -> String;
    fn boxed_copy(&self) -> Box<dyn Summary>;
}

#[derive(Clone)]
struct Article {
    title: String,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("Article: {}", self.title)
    }

    fn boxed_copy(&self) -> Box<dyn Summary> {
        Box::new(self.clone())
    }
}

fn main() {
    let original: Box<dyn Summary> = Box::new(Article { title: String::from("Draft") });
    let copy = original.boxed_copy();
    println!("{} | {}", original.summarize(), copy.summarize());    // Article: Draft | Article: Draft
}
```

What the Rust code above does: `original` is a trait object inside a `Box`, and what it holds is an
`Article`. When its `boxed_copy()` is called, `Article` first makes a copy of itself with
`self.clone()`, then returns that copy inside a new `Box`. So `summarize()` is called once on the
original and once on the copy, and both print `Article: Draft`.

### Associated Types

> **📖 Glossary** (the new faces in this section)
> - **Interface**: the name TypeScript gives to a shape. Chapter 10 covered interfaces.
> - **Adapter**: a method that sits on the iterator's conveyor belt and processes the items: `map` (change each item), `filter` (keep only the items that pass a test), `sum` (add them up) and `collect` (gather the items into a container such as a list).

TypeScript writes an iterator as an interface with a type parameter: `interface Iterator<T>`. Rust
puts the type *inside* the trait:

```rust
// Rust — the Iterator trait, as the standard library defines it (shortened)
trait Iterator {
    type Item;                        // the type this iterator yields

    fn next(&mut self) -> Option<Self::Item>;
}
```

`type Item` is a placeholder that every implementation fills in with a concrete type, and `Self::Item`
reads "the `Item` chosen by the type that implements this trait". Here is an iterator that counts
from one up to a limit:

```rust
// Rust — implementing Iterator: the implementation chooses the Item type
struct Counter {
    current: u32,
    limit: u32,
}

impl Iterator for Counter {
    type Item = u32;                  // this iterator yields u32 values

    fn next(&mut self) -> Option<u32> {
        if self.current < self.limit {
            self.current += 1;
            Some(self.current)
        } else {
            None                      // None ends the iteration
        }
    }
}

fn total(values: impl Iterator<Item = u32>) -> u32 {
    values.sum()
}

fn main() {
    println!("{}", total(Counter { current: 0, limit: 5 }));    // 15

    let doubled: Vec<u32> = Counter { current: 0, limit: 3 }.map(|n| n * 2).collect();
    println!("{doubled:?}");                                     // [2, 4, 6]
}
```

What the Rust code above does: `Counter` remembers "how far it has counted" and "where to stop". Each
call of `next` adds one to the count and returns `Some(the current number)`; at the limit it returns
`None`. As soon as `Iterator` is implemented, every adapter in the standard library — `map`,
`filter`, `sum`, `collect` — works on the type. So `total(…)` adds up 1 to 5 and prints `15`; the
second half of `main` doubles 1, 2 and 3 and collects the results into a list, printing `[2, 4, 6]`.
Chapter 12 covers them.

The constraint `Iterator<Item = u32>` reads "an iterator whose items are `u32`". An implementation
chooses its `Item` once: a `Counter` always yields `u32`. That is the difference from a type
parameter — there is no such thing as a `Counter<i64>`.

Associated types are not something only `Iterator` has: a trait of your own can carry one too. First,
a JavaScript function that works on any kind of container. It goes by shape alone.

```js
// JavaScript — as long as the object has a length and an index, the function works
function describe(collection) {
  if (collection.length === 0) return "0 items, empty";
  return `${collection.length} items, first is ${collection[0]}`;
}

console.log(describe([3, 9, 5]));          // 3 items, first is 3
console.log(describe(["pear", "fig"]));    // 2 items, first is pear
```

The function does not care what `collection` is; it uses only `length` (how many items) and `[0]`
(the first item), so a number array and a string array both work. It never writes that requirement
down: nothing stops you from passing the number `42`, and the function returns the meaningless
`undefined items, first is undefined`.

```rust
// Rust — a trait of your own, with an associated type
use std::fmt::Debug;

trait Collection {
    type Item;                              // what this collection holds

    fn count(&self) -> usize;
    fn first(&self) -> Option<&Self::Item>;
}

struct Scores(Vec<u32>);

struct Playlist(Vec<String>);

impl Collection for Scores {
    type Item = u32;                        // Scores holds u32 values

    fn count(&self) -> usize {
        self.0.len()
    }

    fn first(&self) -> Option<&u32> {
        self.0.first()
    }
}

impl Collection for Playlist {
    type Item = String;                     // Playlist holds Strings

    fn count(&self) -> usize {
        self.0.len()
    }

    fn first(&self) -> Option<&String> {
        self.0.first()
    }
}

// a function that works for any Collection
fn describe<C>(collection: &C) -> String
where
    C: Collection,
    C::Item: Debug,                         // what C holds must be printable
{
    match collection.first() {
        Some(first) => format!("{} items, first is {:?}", collection.count(), first),
        None => format!("{} items, empty", collection.count()),
    }
}

fn main() {
    let scores = Scores(vec![3, 9, 5]);
    let playlist = Playlist(vec![String::from("pear"), String::from("fig")]);
    println!("{}", describe(&scores));      // 3 items, first is 3
    println!("{}", describe(&playlist));    // 2 items, first is "pear"
}
```

What the Rust code above does: `trait Collection` says "a collection must be able to do two things":
say how many items it has (`count`), and hand out the first one (`first`; an empty collection returns
`None`). `type Item;` is a blank that each implementation fills in itself: `Scores` puts in `u32`,
`Playlist` puts in `String`. That is why `first` has a different return type in the two `impl`
blocks, `Option<&u32>` in one and `Option<&String>` in the other. `describe` has no idea whether it
was given a `Scores` or a `Playlist`; its `where` clause states two constraints: `C` is a
`Collection`, and `C::Item` can be printed. `C::Item` reads "the `Item` type of the collection `C`",
and the second constraint is put on that associated type.

The difference from the JavaScript version: there, it is the shape that counts — having `length` and
`[0]` is enough; here there has to be an `impl Collection for …` declaration first, and the
function's signature writes the requirements down in full.

### Blanket Implementations and the New-Type Pattern

> **📖 Glossary** (the new faces in this section)
> - **`Display`**: the list of abilities for turning a value into text that a person can read. Chapter 10 covered it.
> - **Tuple struct**: a struct whose fields have no names, written like `struct Users(Vec<String>);`. The value inside is reached by position: the first one is `.0`.

A **blanket implementation** is an `impl` for a whole family of types at once. The standard library
uses them everywhere. You have already used one: `impl<T: Display> ToString for T`, in effect, which
reads "every type `T` that implements `Display` has the `ToString` list" — every printable type gets
a `to_string()` method for free.

Chapter 10 covered a rule: you may implement a trait only for a type or a trait defined in your own
crate. You cannot add methods to `Vec<String>`, but you can wrap it in a **new type** of your own and
add whatever you like:

```rust
// Rust — a new type around Vec<String>, with its own methods
struct Users(Vec<String>);

impl Users {
    fn count_names_starting_with(&self, letter: char) -> usize {
        self.0.iter().filter(|name| name.starts_with(letter)).count()
    }
}

fn main() {
    let users = Users(vec![String::from("Ada"), String::from("Alan"), String::from("Grace")]);
    println!("{}", users.count_names_starting_with('A'));    // 2
}
```

What the Rust code above does: `Users(vec![…])` wraps a `Vec<String>` that holds three names in the
new type `Users`. `count_names_starting_with('A')` looks at the names one by one and counts the ones
that start with `A`, `Ada` and `Alan`, and prints `2`.

`Users` is a tuple struct; `self.0` is the `Vec<String>` inside it. The wrapper costs nothing at run
time, and it gives you a named type for which you can also implement your traits — `Summary` for
`Users`, for example.

### Common Mistakes

The error you get when a generic function lacks a constraint was already shown in the Common
Mistakes section of Chapter 10. Here are two new ones.

**Mistake 1: forgetting `Item` after `dyn Iterator`.**

```rust,ignore
// Rust — ❌ putting an iterator into a Box without saying what type it yields
fn main() {
    let numbers = vec![1, 2, 3];
    let all: Box<dyn Iterator> = Box::new(numbers.into_iter());
    for n in all {
        println!("{n}");
    }
}
```

```text
error[E0191]: the value of the associated type `Item` in `Iterator` must be specified
 --> src/main.rs:4:22
  |
4 |     let all: Box<dyn Iterator> = Box::new(numbers.into_iter());
  |                      ^^^^^^^^
  |
help: specify the associated type
  |
4 |     let all: Box<dyn Iterator<Item = /* Type */>> = Box::new(numbers.into_iter());
  |                              +++++++++++++++++++
```

`numbers.into_iter()` turns the list into an iterator that hands out one number at a time.
`dyn Iterator` says only "it is an iterator", not what it yields. A trait object looks its methods
up in a table while the program runs, so what type every method on that table returns has to be
fixed in advance; that is why `Item` cannot be left open here. The arrow points at the word
`Iterator`, and the `help:` has already written the missing piece for you. Just replace `/* Type */`
with the real type:

```rust
// Rust — ✅ saying what Item is: this trait object yields i32 values
fn main() {
    let numbers = vec![1, 2, 3];
    let all: Box<dyn Iterator<Item = i32>> = Box::new(numbers.into_iter());
    for n in all {
        println!("{n}");                  // 1, 2 and 3, one on each line
    }
}
```

Only `dyn Trait` has this requirement. The parameter of `total` earlier is written
`impl Iterator<Item = u32>`, but with `impl Iterator` in argument position the signature line itself
raises no error even when `Item` is left out; the compiler reports an error only when the body really
needs to know "what type comes out of this", and then on the line that uses it.

**Mistake 2: expecting the new type to come with the old methods.**

```rust,ignore
// Rust — ❌ Users wraps a Vec, but push is not a method of Users
struct Users(Vec<String>);

fn main() {
    let mut users = Users(vec![String::from("Ada")]);
    users.push(String::from("Grace"));
    println!("{}", users.0.len());
}
```

```text
error[E0599]: no method named `push` found for struct `Users` in the current scope
 --> src/main.rs:6:11
  |
2 | struct Users(Vec<String>);
  | ------------ method `push` not found for this struct
...
6 |     users.push(String::from("Grace"));
  |           ^^^^ method not found in `Users`
  |
help: one of the expressions' fields has a method of the same name
  |
6 |     users.0.push(String::from("Grace"));
  |           ++
```

A new type is a type of its own: as far as the compiler is concerned, `Users` and `Vec<String>` are
not related, and not one of `Vec`'s methods comes along automatically. The arrow points at `push`
and says that this method cannot be found on `Users`. The `help:` is a thoughtful one: it notices
that one of the fields of `users` (that is, `.0`) has a method of the same name, and offers the
quickest fix — write `users.0.push(…)`, which first reaches the list inside and then calls its `push`.
If you would rather that the people using your type never need to know what is wrapped inside, write
a method yourself:

```rust
// Rust — ✅ for each method you need, write one on the new type yourself
struct Users(Vec<String>);

impl Users {
    fn add(&mut self, name: &str) {
        self.0.push(String::from(name));    // .0 reaches the Vec inside, then calls its push
    }
}

fn main() {
    let mut users = Users(vec![String::from("Ada")]);
    users.add("Grace");
    println!("{:?}", users.0);              // ["Ada", "Grace"]
}
```

That is the price of the new-type pattern: whichever methods of the original type you need, you
write yourself (or you write `users.0.push(…)` directly). What you get in return is the benefit
mentioned in the previous section — a type name that is entirely your own.

### Going Deeper: Tagging Types with `PhantomData`

> **📖 Glossary** (the new faces in this section)
> - **`PhantomData<T>`**: a special type in the standard library whose name means "phantom data" — it is in the type, yet there is nothing of it in memory. It takes up no memory at all; it is written in a field only to tell the compiler: "this type behaves as if it held a `T`". It lives in the `marker` module of the standard library, so first write `use std::marker::PhantomData;`.
> - **Branded type**: a technique in TypeScript: give an ordinary type (a string, say) a mark that exists only at compile time, so that "user ids" and "order ids" become two different types.

The new-type pattern above wraps a type in a shell. Finally, here is a cleverer use of it: treat a
type parameter as a "label", so that things that look exactly alike become different types. First,
see where the problem is.

```js
// JavaScript — a user id and an order id are both plain numbers; mixing them up goes unnoticed
function ship(orderId, userId) {
  return `shipping order ${orderId} to user ${userId}`;
}
const user = 42;
const order = 7;

console.log(ship(order, user));    // shipping order 7 to user 42
console.log(ship(user, order));    // shipping order 42 to user 7 — swapped by mistake, and it runs anyway
```

`user` and `order` are both plain numbers. The second call swaps the two arguments, and the program
runs on and prints a sentence with the two mixed up: the numbers carry no mark, so the engine cannot
see that anything is wrong.

> **💡 Analogy**
> A school's meal card and library card look exactly alike: there is only a number on the face of
> each. With only the number, nobody would ever notice a meal-card number written on a library slip.
> So the back of every card carries a line in small print: "meal card" or "library card".
> That line takes up no room and takes no part in swiping the card, and yet it makes the two cards two
> different things.
>
> In program terms: the number on the face of the card is the real field of the struct (a `u32`); the
> line in small print on the back is `PhantomData`, a marker that takes no memory, written
> `PhantomData<User>` or `PhantomData<Order>`; and so `Id<User>` and `Id<Order>` become two different
> types, which the compiler can tell apart when one is passed for the other.

TypeScript has a trick called branded types that does the same thing:

```ts
// TypeScript — branded types: a line in small print on the back of a string, saying which kind of id it is
type UserId = string & { readonly brand: "user" };
type OrderId = string & { readonly brand: "order" };

function ship(order: OrderId): string {
  return `shipping order ${order}`;
}

const user = "u-42" as UserId;
const order = "o-07" as OrderId;

console.log(ship(order));       // shipping order o-07
// console.log(ship(user));     // ❌ compile error: a UserId cannot be used as an OrderId
```

`UserId` is a `string` with one more property, `brand`, which is read-only and fixed to `"user"`.
While the program runs, it is still an ordinary string; the mark exists only while the compiler
checks. `ship` accepts an `OrderId` only, so passing `order` is fine and passing `user` is a compile
error.

Rust does the same thing with the new-type pattern plus `PhantomData`:

```rust
// Rust — PhantomData is a "line in small print that takes no room": Id<User> and Id<Order> are two types from now on
use std::marker::PhantomData;

struct User;                    // an empty type: it holds no data; here only its name is used as a label
struct Order;

struct Id<T> {
    number: u32,
    marker: PhantomData<T>,     // the marker: no field holds a T, yet T stays in the type's name
}

impl<T> Id<T> {                 // one set of code, for every kind of id
    fn new(number: u32) -> Id<T> {
        Id { number, marker: PhantomData }
    }
}

fn ship(order: Id<Order>) -> String {
    format!("shipping order {}", order.number)
}

fn main() {
    let user: Id<User> = Id::new(42);
    let order: Id<Order> = Id::new(7);
    println!("{}", ship(order));                         // shipping order 7
    // println!("{}", ship(user));                       // ❌ error[E0308]: mismatched types (an Id<Order> is wanted, an Id<User> is passed)
    println!("{}", user.number);                         // 42 — user is still there, and its number is 42
    println!("{}", std::mem::size_of::<Id<User>>());     // 4 — the same size as a u32: the marker takes no space
}
```

What the Rust code above does: `Id<T>` has only one field that really holds data, `number`; the other
field, `marker`, has the type `PhantomData<T>`. `T` appears in no field that holds data, only in this
marker — remove `marker`, and the compiler reports `E0392`, saying that the type parameter `T` is
never used, and suggests adding exactly a marker such as `PhantomData`. `struct User;` and
`struct Order;` are two empty types that hold no data; here only their names are used as labels.
`impl<T> Id<T>` is written once, and every kind of id has the `new` method.

So `Id<User>` and `Id<Order>` are two different types: `ship(user)` does not compile and reports
`E0308` (mismatched types), because the compiler can see the line in small print on the back of each
id. Measure it with `size_of`, used in Chapter 10, and `Id<User>` takes 4 bytes, exactly as much as an
ordinary `u32` — at run time the marker takes up nothing.

When should you use it? With only one or two kinds of id, writing two tuple structs directly (like
`Users` earlier) is simpler. It is worth the extra type parameter when there are many kinds of id
that share the same fields and methods and differ only in "identity". It has a limit too: an id read
from a file or the network is just a plain number, and whether `Id::new(42)` is to be an `Id<User>` or
an `Id<Order>` is something the compiler cannot know — the code that reads the data is responsible
for choosing right. The marker guards against "passing it to the wrong place half-way"; it cannot
guard against "labelling it wrong from the start".

### Quick Reference: Ways to Write Generic Constraints

| You want | Write |
|---|---|
| long constraints that stay readable | `fn f<T, U>(…) where T: Debug, U: Clone` |
| two parameters that relate | `where T: PartialEq<U>` |
| several parameters of the same type | `fn f<T: Summary>(a: T, b: T)`, not two `impl Trait` |
| one secret concrete type | `-> impl Summary` |
| one of several types, chosen at run time | `Box<dyn Summary>` |
| a trait that carries a type | `type Item;` and `T: Iterator<Item = u32>` |
| your own methods for a foreign type | a new type: `struct Users(Vec<String>);` |

> 📌 **See also**: [Ch. 10 — Traits and Generics](ch10-traits-and-generics.md) introduces traits,
> generics and trait objects; [Ch. 11 — From and Into Traits](ch11-from-and-into-traits.md) uses
> `impl Into<T>` parameters; [Ch. 12 — Closures and Iterators](ch12-closures-and-iterators.md) works
> with the `Iterator` trait in depth.

***

## Exercises

<details>
<summary><strong>🏋️ Exercise: An Iterator over the Words of a String</strong> (click to expand)</summary>

**Challenge**: Implement `Iterator` for a type that yields the words of a `&str`.

1. Define `struct Words<'a> { remaining: &'a str }`.
2. Implement `Iterator` with `type Item = &'a str`. `next` skips leading spaces, returns `None` when
   nothing is left, and otherwise cuts off the first word and returns it.
3. From `main`, collect the words of `"  the quick   brown fox "` into a `Vec<&str>` and print it.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — an iterator that borrows its text, so it needs a lifetime too
struct Words<'a> {
    remaining: &'a str,
}

impl<'a> Iterator for Words<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        self.remaining = self.remaining.trim_start();
        if self.remaining.is_empty() {
            return None;
        }
        let end = self.remaining.find(' ').unwrap_or(self.remaining.len());
        let (word, rest) = self.remaining.split_at(end);
        self.remaining = rest;
        Some(word)
    }
}

fn main() {
    let words = Words { remaining: "  the quick   brown fox " };
    println!("{:?}", words.collect::<Vec<_>>());    // ["the", "quick", "brown", "fox"]
}
```

Two string methods in `next` have not appeared before. `trim_start()` belongs to the same family as
the `trim()` of Chapter 3: `trim()` removes the whitespace at both ends, `trim_start()` only the run
at the start — spaces, here. `split_at(end)` cuts a piece of text in two at byte number `end` and
returns `(the first part, the rest)`: the same two parts that the exercise of Chapter 3 cut out with
`&email[..at]` and `&email[at..]`. One more thing to notice: `find(' ')` returns `None` when there is
no space, and then `unwrap_or(self.remaining.len())` uses the length of the whole text as the index
instead, so the whole text goes into the first half — exactly the last word.

**Key takeaway**: the implementation picks `Item = &'a str`, and because the words are borrowed from
the original text, the struct needs the lifetime from Chapter 7.2. Everything after that — `collect`,
`count`, `map` — comes with the `Iterator` trait.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Count How Many Times a Value Appears</strong> (click to expand)</summary>

**Challenge**: Write a generic function `count_matches` that counts how many times a value occurs in
a list. It must be able to count "how many times the borrowed word `&str` occurs in a list of
`String` values", and also "how many times an integer occurs in a list of integers".

1. The signature is `fn count_matches<T, U>(items: &[T], target: &U) -> usize`: the things in the
   list and the target to find are two different type parameters.
2. Write the constraint with a `where` clause. Ask for one thing only: `T` can be compared with `U`
   for equality.
3. In `main`, call it twice and print: once with a list of `String` values and `"rust"`, once with
   `&[i32]` and `1`.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — two type parameters, and one constraint that relates them
fn count_matches<T, U>(items: &[T], target: &U) -> usize
where
    T: PartialEq<U>,
{
    let mut count = 0;
    for item in items {
        if item == target {         // item is a &T and target a &U: this comparison needs T: PartialEq<U>
            count += 1;
        }
    }
    count
}

fn main() {
    let words = vec![String::from("rust"), String::from("book"), String::from("rust")];
    println!("{}", count_matches(&words, &"rust"));     // 2
    let numbers = [1, 2, 1, 1];
    println!("{}", count_matches(&numbers, &1));        // 3
}
```

**Key takeaway**: `T: PartialEq<U>` relates two type parameters: the list is of one type, and the
target can be of another. One function handles both `String` with `&str` and two `i32` values — at
compile time, the compiler copies out a specialised version for each of the two pairings.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: One Trait, Two Ways of Scoring</strong> (click to expand)</summary>

**Challenge**: Define a trait of your own that carries an associated type, and implement it twice.

A basketball team scores in whole numbers; a diving team scores in decimals. Both kinds of team must
be able to hand in their best score.

1. Define `trait Team` with an associated type `type Score;` and a method `fn best(&self) -> Self::Score;`.
2. Define `struct Basketball(Vec<u32>);` and `struct Diving(Vec<f64>);`, and implement `Team` for
   each: the `Score` of `Basketball` is `u32`, the `Score` of `Diving` is `f64`. `best` hands out the
   largest number in the list (the exercise promises that the list is not empty).
3. Write a generic function `fn report<T>(team: &T) -> String` whose `where` clause asks that `T`
   implements `Team` and that `T::Score` implements `Display` (so it can be printed with `{}`).
4. In `main`, call `report` once for each kind of team and print.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — each implementation picks the associated type itself
use std::fmt::Display;

trait Team {
    type Score;                          // the type this kind of team scores in

    fn best(&self) -> Self::Score;
}

struct Basketball(Vec<u32>);
struct Diving(Vec<f64>);

impl Team for Basketball {
    type Score = u32;

    fn best(&self) -> u32 {
        let mut best = self.0[0];        // with an empty list, this line would panic
        for score in &self.0 {
            if *score > best {
                best = *score;
            }
        }
        best
    }
}

impl Team for Diving {
    type Score = f64;

    fn best(&self) -> f64 {
        let mut best = self.0[0];
        for score in &self.0 {
            if *score > best {
                best = *score;
            }
        }
        best
    }
}

fn report<T>(team: &T) -> String
where
    T: Team,
    T::Score: Display,
{
    format!("best: {}", team.best())
}

fn main() {
    let basketball = Basketball(vec![21, 35, 28]);
    let diving = Diving(vec![7.5, 8.2, 6.9]);
    println!("{}", report(&basketball));    // best: 35
    println!("{}", report(&diving));        // best: 8.2
}
```

**Key takeaway**: the blank `type Score;` is filled in once by each implementation: `Basketball`
puts in `u32`, `Diving` puts in `f64`, so the same `best` method has different return types in the
two implementations. The generic function `report` does not need to know which kind of team it has;
it asks only `T: Team`, plus one constraint put on the associated type, `T::Score: Display`.

</details>
</details>

***
