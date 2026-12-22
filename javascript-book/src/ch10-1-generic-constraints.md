## Generic Constraints

> **What you'll learn:** how to write long constraints with a `where` clause, the details of `impl
> Trait`, associated types such as the `Item` of an `Iterator`, blanket implementations and the
> new-type pattern.
>
> **Difficulty:** 🔴 Advanced

Chapter 10 showed generics with one short constraint: `T: PartialOrd`. Real code needs more — several
constraints, constraints that relate two type parameters, traits that carry a type of their own.

### Where Clauses: Constraints That Stay Readable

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

The list holds `String` values and the target is a `&str`. That works because the standard library
says `String: PartialEq<&str>` — a `String` can be compared with a `&str` without allocating.

### impl Trait in Detail

`impl Trait` has two jobs, and they behave differently.

**In argument position**, `fn print(item: &impl Summary)` is an abbreviation of
`fn print<T: Summary>(item: &T)`. One difference shows when there are two such parameters:
`fn both(a: impl Summary, b: impl Summary)` allows two different types, while
`fn both<T: Summary>(a: T, b: T)` demands the same type. Use the named form whenever the parameters
must agree.

**In return position**, `-> impl Summary` promises one concrete type, chosen inside the function and
kept secret from the caller. Two limits follow from that:

- All branches must return the same type (Chapter 10 showed the error).
- The caller can use only the trait's methods. It cannot write `let x: ConcreteType = f();`, and it
  cannot pass the value to a function that wants the concrete type.

Bounds can be combined: `-> impl Summary + Clone` returns a type that implements both traits.

### Not Every Trait Works as dyn Trait

A trait object finds methods through a table at run time. That only works when every method has the
same shape for every type, so a trait with a method that returns `Self` by value, or a method with
its own type parameters, cannot be used as `dyn Trait`. The compiler then reports
`E0038: the trait … cannot be made into an object`. This is why `Box<dyn Clone>` does not exist:
`clone` returns `Self`.

The usual way round it is a method that returns a boxed copy instead:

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

### Associated Types

TypeScript writes an iterator as an interface with a type parameter: `interface Iterator<T>`. Rust
puts the type *inside* the trait:

```rust
// Rust — the Iterator trait, as the standard library defines it (shortened)
trait Iterator {
    type Item;                        // the type this iterator yields

    fn next(&mut self) -> Option<Self::Item>;
}
```

`type Item` is a placeholder that every implementation fills in. Here is an iterator that counts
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

Once `Iterator` is implemented, every adapter in the standard library — `map`, `filter`, `sum`,
`collect` — works on the type. Chapter 12 covers them.

The constraint `Iterator<Item = u32>` reads "an iterator whose items are `u32`". An implementation
chooses its `Item` once: a `Counter` always yields `u32`. That is the difference from a generic
parameter — there is no such thing as a `Counter<i64>`.

### Blanket Implementations and the New-Type Pattern

A **blanket implementation** is an `impl` for a whole family of types at once. The standard library
uses them everywhere: `impl<T: Display> ToString for T`, in effect, gives every printable type a
`to_string()` method.

Chapter 10 ended with the rule that you may implement a trait only for a type or a trait defined in
your own crate. You cannot add methods to `Vec<String>`, but you can wrap it in a **new type** of your
own and add whatever you like:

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

`Users` is a tuple struct; `self.0` is the `Vec<String>` inside it. The wrapper costs nothing at run
time, and it gives you a named type for which you can also implement your traits — `Summary` for
`Users`, for example.

### Quick Reference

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
<summary><strong>🏋️ Exercise: An iterator over the words of a string</strong> (click to expand)</summary>

**Challenge**: implement `Iterator` for a type that yields the words of a `&str`.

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

**Key takeaway**: the implementation picks `Item = &'a str`, and because the words are borrowed from
the original text, the struct needs the lifetime from Chapter 7.2. Everything after that — `collect`,
`count`, `map` — comes with the `Iterator` trait.

</details>
</details>

***
