## Traits and Generics

> **What you'll learn:** how a Rust trait compares to a TypeScript interface, how to define and
> implement traits, how to accept "any type that can do X" with `impl Trait` or `<T: Trait>`, how to
> write generic structs, and when to reach for `Box<dyn Trait>`.
>
> **Difficulty:** 🟡 Intermediate

If you know TypeScript, you know the idea of "a value that has certain methods". Rust expresses the
same idea with **traits**. The difference is in how strictly it is checked, and in what happens at
run time.

### TypeScript's Way: Interfaces and Structural Typing

TypeScript gives a shape a name with an interface, and any object with that shape counts — nobody has
to declare that it belongs.

```ts
// TypeScript — an interface names a shape; any object with that shape matches
interface Summarizable {
  summarize(): string;
}

const article: Summarizable = {
  title: "Ownership in five minutes",
  summarize() {
    return `Article: ${this.title}`;
  },
};

console.log(article.summarize());        // Article: Ownership in five minutes
```

Plain JavaScript goes one step further and does not even name the shape: if the object has the
method, calling it works. This is called *duck typing*.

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

- `trait Summary { … }` declares the method every `Summary` must have.
- `impl Summary for Article` provides the method for `Article` — the counterpart of
  `class Article implements Summarizable`, but it works for any type.
- `fn print_summary(item: &impl Summary)` accepts a reference to *any* type that implements
  `Summary`; `impl Trait` in argument position is a shorthand for a type parameter with that
  constraint.

Rust checks traits **by declaration**, TypeScript checks interfaces **by shape**. A struct with a
method called `summarize` but no `impl Summary for …` is not a `Summary`.

### Default Methods

A trait can provide a method body. Types that implement the trait get it for free and may replace it.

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

`chars()` walks characters rather than bytes, so the cut can never split a character in half.

Some traits are needed so often that the compiler can implement them for you: `#[derive(Debug, Clone,
PartialEq)]` on a struct gives it printing for logs, an independent copy, and comparison by value —
in JavaScript, `===` on two objects is `false` unless they are the same object.

***

## Generics

The `impl Summary` parameter above was a shorthand. The full form names the type parameter, exactly
like `T extends …` in TypeScript, and it can do more.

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

`T: PartialOrd` reads "any type `T` that implements `PartialOrd`", the trait behind the `>`
operator — the same idea as a constraint on a type parameter in TypeScript. The
return type is `T`, so the function gives back one of the two values it received, and both arguments
must be of that same type. Several constraints are joined with `+`: `T: PartialOrd + Clone`.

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

A `Pair<Article>` would still have `new` and `swap`; `describe` exists only for element types that
implement `Display`.

### What Happens at Run Time

TypeScript generics disappear when the code is compiled — at run time a `Pair<string>` is just an
object. Rust does the opposite: for every concrete type you use, the compiler generates a specialised
copy of the generic code. This is called **monomorphisation**. `pick(3, 9)` and `pick("pear", "fig")`
end up as two ordinary functions, for `i32` and for `&str`, with no look-up at run time. The price is
compiled size and compile time when a generic is used with many types.

***

## Static or Dynamic Dispatch

Generic code has one limit: the compiler must know the concrete type at every call. Sometimes you want
the opposite — a list of things of different types that all implement the same trait, the way a
TypeScript array typed `Summarizable[]` can hold objects of different classes.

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

In practice: use generics by default; use `Box<dyn Trait>` when you need mixed types in one place or
when the set of types is not known until run time.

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

`headline` is fine: one concrete type, `&str`. `report` is not, because its branches produce two
different types; a trait object behind a `Box` is how you say "one of several types, chosen at run
time" — like returning an object typed as an interface in TypeScript.

### A Rule to Know: impl Blocks Need a Type or Trait of Your Own

You may write `impl SomeTrait for SomeType` only when your crate defines the trait or the type. You
cannot implement your trait for `Vec<T>`, nor the standard library's `Display` for `String`. This
keeps two crates from defining the same method for the same type. The way round it is a small new
type of your own that wraps the foreign one; [Ch. 10.1 — Generic Constraints](ch10-1-generic-constraints.md)
shows it.

### Quick Reference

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
<summary><strong>🏋️ Exercise: A list of different things</strong> (click to expand)</summary>

**Challenge**: write a `Describable` trait and put different types into one list.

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

***
