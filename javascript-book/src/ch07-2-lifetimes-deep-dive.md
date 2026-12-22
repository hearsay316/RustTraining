## Lifetimes Deep Dive

> **What you'll learn:** what problem lifetimes solve, how to read an annotation such as `<'a>`, the
> three rules that let you leave annotations out, how to store a reference in a struct, and what
> `'static` really means.
>
> **Difficulty:** 🔴 Advanced

A reference is only valid while the value it points to exists. JavaScript never makes you think about
that, because the garbage collector keeps every value alive as long as something can reach it. Rust
has no collector, so *you* and the compiler have to prove that no reference outlives its value. The
proof is written with **lifetimes**.

### The Question Lifetimes Answer

Look at a function that returns one of its two arguments.

```js
// JavaScript — returning part of an argument is never a problem
function longerText(a, b) {
  return a.length >= b.length ? a : b;
}
console.log(longerText("a long string", "short"));    // a long string
```

The same function in Rust raises an error:

```rust
// Rust — the compiler cannot tell which argument the result borrows from
// fn longer(a: &str, b: &str) -> &str {
//     if a.len() >= b.len() { a } else { b }
// }
```

```text
error[E0106]: missing lifetime specifier
1 | fn longer(a: &str, b: &str) -> &str {
  |              ----     ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say
          whether it is borrowed from `a` or `b`
```

The return value is a `&str`, so it must borrow from somewhere: from `a` or from `b`. At the place
where the function is called, the compiler has to check that this owner is still alive while the
result is used — and the signature alone does not tell it which one to check. A lifetime annotation
supplies the missing information.

### Reading an Annotation

```rust
// Rust — "the result is valid only while both arguments are"
fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    let long = String::from("a long string");
    let result = longer(long.as_str(), "short");
    println!("{result}");        // a long string
}
```

`'a` is a name for a stretch of the program — a *region*. The signature says: "`a`, `b` and the
result all share one region, `'a`". In practice that means the caller must keep both arguments alive
for as long as it uses the result, because either of them might be the one the result points into.

Two things are worth remembering:

- The annotation changes nothing about how long values live. It only *describes* a relationship, so
  that the compiler can check every call.
- A lifetime is part of every reference already. You only write it down when the compiler cannot
  infer it from the code.

Here is the case the annotation rules out. The result is used after `short`, one of its possible
owners, has been dropped:

```rust,ignore
// Rust — the result outlives one of the values it may borrow from
fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    let long = String::from("a long string");
    let result;
    {
        let short = String::from("short");
        result = longer(long.as_str(), short.as_str());   // ❌ `short` does not live long enough
    }                                                       // `short` is dropped here
    println!("{result}");                                    // used afterwards — not allowed
}
```

```text
error[E0597]: `short` does not live long enough
10 |         result = longer(long.as_str(), short.as_str());
   |                                        ^^^^^ borrowed value does not live long enough
11 |     }
   |     - `short` dropped here while still borrowed
12 |     println!("{result}");
   |                ------ borrow later used here
```

The function happened to return `long`, so nothing would have gone wrong *this time*. But the compiler
checks the signature, not the data, and the signature says the result may borrow from `short`.

### The Three Rules That Let You Omit Annotations

Most functions with references need no annotation at all, because the compiler fills in the obvious
choice. The rules it uses:

1. Every reference parameter gets its own fresh lifetime.
2. If there is exactly one reference parameter, every reference in the return type gets that
   lifetime.
3. If there are several reference parameters and one of them is `self` (in a method), every
   reference in the return type gets the lifetime of `self`.

```rust
// Rust — two signatures the compiler completes by itself
struct User {
    name: String,
}

// rule 2: one reference parameter, so the result borrows from it
fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}

impl User {
    // rule 3: a method's result borrows from self
    fn announce(&self, greeting: &str) -> &str {
        println!("{greeting}, {}!", self.name);
        &self.name
    }
}

fn main() {
    let user = User { name: String::from("Ada Lovelace") };
    let word = first_word(&user.name);
    println!("{word}");                     // Ada
    let name = user.announce("Hello");      // Hello, Ada Lovelace!
    println!("{name}");                     // Ada Lovelace
}
```

`longer` has two reference parameters and no `self`, so none of the rules applies — that is why it is
the textbook example for writing `<'a>` by hand.

### Storing a Reference in a Struct

A struct that holds a reference must name the lifetime too, because the struct must not outlive the
value it borrows.

```rust
// Rust — a struct that borrows says so in its definition
struct Excerpt<'a> {
    part: &'a str,          // the Excerpt may not outlive the text it points into
}

impl<'a> Excerpt<'a> {
    fn announce(&self, message: &str) -> &str {
        println!("{message}: {}", self.part);
        self.part
    }
}

fn main() {
    let article = String::from("Rust has no garbage collector. It uses ownership instead.");
    let start = article.find("ownership").unwrap();
    let excerpt = Excerpt { part: &article[start..start + 9] };
    println!("{}", excerpt.announce("topic"));    // topic: ownership
}
```

Reading `Excerpt<'a>`: "an `Excerpt` that borrows text which lives at least as long as `'a`". If the
`article` were dropped while `excerpt` still existed, the compiler would stop you with the same
`does not live long enough` error as above.

You will meet this mostly when reading other people's code. When you design your own types, a struct
that *owns* its data needs no lifetime at all — `part: String` instead of `part: &'a str` — and is
the simpler choice. Borrowing inside a struct pays off when copying would be expensive, for example
when a parser hands out views into a large text it has just read.

### A Temporary Dropped Too Soon

A common variant of the same error: borrowing from a value that was never stored in a variable.

```rust
// Rust — borrowing from a temporary
fn make() -> String {
    String::from("hello")
}

fn main() {
    // let text = make().as_str();    // ❌ error[E0716]: temporary value dropped while borrowed
    let owned = make();               // the String lives in this variable
    let text = owned.as_str();        // ✅ fine: text borrows from `owned`
    println!("{text}");               // hello
}
```

The `String` returned by `make()` in the first line is dropped at the end of that statement, so
`text` would point at freed memory. Store the owner first, then borrow from it.

### What `'static` Means

`'static` is the lifetime of the whole program.

```rust
// Rust — a string literal is available from start to finish
fn main() {
    let label: &'static str = "draft";     // the text is part of the program itself
    let owned = String::from("final");     // a String created at run time
    println!("{label} {owned}");           // draft final
}
```

A `&'static str` is a reference that may be held for as long as you like. The bound `T: 'static`,
which you will meet when starting threads in Chapter 13, means something weaker: the type contains
no reference to something shorter-lived. An owned `String` satisfies it; a `&'a str` borrowed from a
local variable does not.

### Quick Reference

| Error | What it means | Usual fix |
|---|---|---|
| `E0106: missing lifetime specifier` | the signature does not say which input the output borrows from | add `<'a>` to the inputs and the output |
| `E0597: borrowed value does not live long enough` | a reference is used after its owner is dropped | keep the owner alive, or clone the data |
| `E0716: temporary value dropped while borrowed` | you borrowed from a value that was never stored | bind the owner to a variable first |

When you meet a lifetime error, ask in this order:

1. **Who owns the data here?** Find the variable that the reference points into.
2. **Is that owner still alive where the reference is used?** If not, keep the owner alive longer (declare it further out) or clone.
3. **Does the function have to borrow?** Returning a `String` instead of a `&str` removes the question.
4. **Add an annotation only where the compiler asks for one.** Rules 1–3 cover the rest.

> 📌 **See also**: [Ch. 7 — Ownership and Borrowing](ch07-ownership-and-borrowing.md) introduces
> references and slices; [Ch. 7.1 — Shared Values: Rc, RefCell, and Arc](ch07-1-shared-values-smart-pointers.md)
> shows how to keep a value alive through shared ownership instead;
> [Ch. 13 — Concurrency](ch13-concurrency.md) explains why a new thread often needs `'static` data.

***
