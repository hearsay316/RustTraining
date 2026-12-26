## Lifetimes Deep Dive

> **What you'll learn:** what problem lifetimes solve, how to read an annotation such as `<'a>`, the
> three rules that let you leave annotations out, how to store a reference in a struct, and what
> `'static` really means.
>
> **Difficulty:** 🔴 Advanced

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Lifetime**: the stretch of the program during which a reference is "guaranteed to be valid" — the
>   code between borrowing a value and returning it. It is a region of the program, not a length of time
>   on a clock.
> - **Reference**: a signpost that says "the thing is over there". It is not the thing itself, so it
>   only means something while the thing is still there.
> - **Annotation**: a note written in the code for the compiler to read. This chapter is about lifetime
>   annotations: the `'a` written after a `&`, which says how the lifetimes of several references relate
>   to one another.
> - **Scope**: the stretch enclosed by a pair of curly braces. A variable lasts from where it is
>   declared up to the closing brace.
> - **Drop**: when the owner of a value leaves its scope, the value is cleaned up and its memory is
>   given back.
> - **`'a`**: a name given to a lifetime, read as "lifetime a" or simply "apostrophe a".
> - **`'static`**: a lifetime as long as the whole program, from start to finish.
> - **Dangling reference**: a reference to memory that has already been freed, like a slip of paper that
>   says "the thing is in locker 3" after locker 3 has been torn down.

A reference is only valid while the value it points to exists. JavaScript never makes you think about
that, because the garbage collector keeps every value alive as long as something can reach it. Rust
has no collector, so *you* and the compiler have to prove that no reference outlives its value. The
proof is written with **lifetimes**.

First, an analogy.

> **💡 Analogy**
> You borrow a notebook from a classmate and copy down the page number of one page: "page 12 is in
> so-and-so's notebook". The next day the classmate takes the notebook home, and the "page 12" in your
> hand points at nothing — that is a dangling reference. JavaScript's answer: as long as your slip with
> the page number is still around, the notebook has to stay in the classroom and nobody may take it
> away (the garbage collector sees to that). Rust's answer: when you borrow it, you say up front "this
> notebook stays at least until such-and-such a time", and the period during which you use the slip must
> not go beyond that — that is a lifetime annotation.
>
> In program terms: the notebook is the value; the slip with the page number (a signpost) is the
> reference; "stays at least until when" is the lifetime.

### The Question Lifetimes Answer

> **📖 Glossary** (terms of this section)
> - **Signature**: the first line of a function: the function's name, what it takes and what it returns.
>   Chapter 1 covered it.

Look at a function that returns one of its two arguments.

```js
// JavaScript — returning one of the two arguments is never a problem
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

The return value is a `&str` (a borrowed piece of text), so it must borrow from somewhere: from `a` or
from `b`. At the place where the function is called, the compiler has to check that this owner is still
alive while the result is used — and the signature alone does not tell it which one to check. A
lifetime annotation supplies the missing information.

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

Here is the case the annotation rules out: the result is still in use after `short`, one of the values
it may borrow from, has been dropped.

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
        result = longer(long.as_str(), short.as_str());    // ❌ `short` does not live long enough
    }                                                       // `short` is dropped here
    println!("{result}");                                   // used afterwards — not allowed
}
```

```text
error[E0597]: `short` does not live long enough
  --> src/main.rs:11:40
   |
10 |         let short = String::from("short");
   |             ----- binding `short` declared here
11 |         result = longer(long.as_str(), short.as_str());    // ❌ `short` does not live long enough
   |                                        ^^^^^ borrowed value does not live long enough
12 |     }                                                       // `short` is dropped here
   |     - `short` dropped here while still borrowed
13 |     println!("{result}");                                   // used afterwards — not allowed
   |                ------ borrow later used here
```

You do not have to read the whole message. Look only at the arrows: line 11 points at `short` and says
"it is borrowed, but it does not live long enough"; line 12 says `short` is dropped here; line 13
says `result` is used afterwards. The function happened to return `long`, so nothing would actually
have gone wrong this time. But the compiler checks the signature, not the data, and the signature says
the result may borrow from `short`.

> **💡 Analogy**
> It is like filling in a form: the form says "this notebook was borrowed from A, or perhaps from B".
> Then the clerk has to make both A and B promise to leave the notebook where it is until you have
> handed it back; B may not be allowed to go home just because this time it happened to be A's notebook
> that you borrowed.
>
> In program terms: both parameters in the signature are tagged `'a`, so both have to live until the
> result has been used up.

### The Three Rules That Let You Omit Annotations

Most functions with references need no annotation at all, because the compiler fills in the obvious
choice. The rules it uses:

1. Every reference parameter gets its own fresh lifetime.
2. If there is exactly one reference parameter, every reference in the return type gets that
   lifetime.
3. If there are several reference parameters and one of them is `&self` or `&mut self` (the parameter
   that stands for the object itself in a method), every reference in the return type gets the
   lifetime of `self`.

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

What the Rust code above does: `first_word` picks the first word out of a piece of text —
`split_whitespace` cuts the text at the whitespace, `next()` takes the first piece, and
`unwrap_or("")` means "if there is no piece at all, use the empty string". The text it returns is
borrowed from the `text` that was passed in: there is only one reference parameter, so rule 2
automatically counts the return value as borrowed from it, and no annotation is needed. `announce` is
a method of `User`; its parameters are `&self` and a greeting. It prints the greeting first, then
returns a reference to `self.name`. By rule 3 the return value borrows from `self`, that is, from the
`user` the method is called on, so no annotation is needed here either.

`longer` has two reference parameters and no `self`: rule 1 gives the two parameters a lifetime each,
but neither rule 2 nor rule 3 applies, so there is no way to decide which one the return value should
follow — that is why it is the textbook example for writing `<'a>` by hand.

### Example: Borrowing a Field from a Borrowed Struct

The one you use most often is rule 2. The function below borrows one field out of a struct that it
borrows itself.

```js
// JavaScript — handing out one item of an object
const post = { title: "Ownership in Rust", tags: ["rust", "beginner"] };

function firstTag(p) {
  return p.tags[0];
}

console.log(firstTag(post));    // rust
```

`firstTag` just returns the first item of the object's `tags`. Strings are passed around freely in
JavaScript, so nothing can go wrong here.

```rust
// Rust — borrowing a piece of text from a borrowed struct
struct Post {
    title: String,
    tags: Vec<String>,
}

fn first_tag(post: &Post) -> &str {         // rule 2: only one reference parameter
    &post.tags[0]                           // text borrowed from the first item of post.tags
}

fn main() {
    let post = Post {
        title: String::from("Ownership in Rust"),
        tags: vec![String::from("rust"), String::from("beginner")],
    };
    let tag = first_tag(&post);             // the function borrows post
    println!("{tag}");                      // rust
    println!("{}", post.title);             // post is still there: Ownership in Rust
}
```

What the Rust code above does: `first_tag` takes a `&Post` (a borrowed post) and returns a `&str`, a
piece of text borrowed from its `tags`. By rule 2 the return value borrows from that parameter, so no
annotation is needed at all; the caller, `main`, knows that `post` has to stay as long as `tag` is
still in use.

### Storing a Reference in a Struct

A struct that holds a reference must name the lifetime too (without it the compiler reports the same
`E0106`, `missing lifetime specifier`), because the struct must not outlive the value it borrows.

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
    println!("{}", excerpt.announce("topic"));    // prints "topic: ownership", then "ownership" from announce
}
```

`&article[start..start + 9]` borrows 9 bytes of `article`, starting at `start` — exactly the word
`ownership`. `announce` prints a line first and then returns the piece of text it borrows, so `main`
prints two lines in all.

Reading `Excerpt<'a>`: "an `Excerpt` that borrows text which lives at least as long as `'a`". If the
`article` were dropped while `excerpt` still existed, the compiler would stop you with the same
`does not live long enough` error as above.

You will meet this mostly when reading other people's code. When you design your own types, a struct
that *owns* its data needs no lifetime at all — `part: String` instead of `part: &'a str` — and is
the simpler choice. Borrowing inside a struct pays off when copying would be expensive, for example
when a parser (a program that reads a piece of text and turns it into structured data) hands out
views into a large text it has just read.

### A Temporary Dropped Too Soon

A common variant of the same error: borrowing from a value that was never stored in a variable.

```rust
// Rust — borrowing from a temporary
fn make() -> String {
    String::from("hello")
}

fn main() {
    // let text = make().as_str();    // ❌ error[E0716]: temporary value dropped while borrowed
    let owned = make();               // this String lives in the variable `owned`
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

A `&'static str` is a reference you may hold for as long as you like: text such as `"draft"`, written
straight into the code, is part of the program file itself and exists for the whole run. The bound
`T: 'static`, which you will meet when starting threads in Chapter 13, means something weaker than
"lives for the whole program": the type contains no reference to something shorter-lived. (A bound is a
requirement placed on a type; `T` stands for any type — the empty slot from Chapter 5.) An owned
`String` satisfies it; a `&'a str` borrowed from a local variable does not.

### Common Mistakes

**Mistake 1: returning a reference to a value created inside the function.**

```rust,ignore
// Rust — ❌ s is created inside the function and gone once it ends, yet the reference wants to leave with it
fn make() -> &String {
    let s = String::from("hi");
    &s
}

fn main() {
    println!("{}", make());
}
```

```text
error[E0106]: missing lifetime specifier
 --> src/main.rs:2:14
  |
2 | fn make() -> &String {
  |              ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but there is no value for it to be borrowed from
help: consider using the `'static` lifetime, but this is uncommon unless you're returning a borrowed value from a `const` or a `static`
  |
2 | fn make() -> &'static String {
  |               +++++++
help: instead, you are more likely to want to return an owned value
  |
2 - fn make() -> &String {
2 + fn make() -> String {
  |
```

This `E0106` does not mean quite the same thing as the one for `longer`: there the problem was "it
does not say which of the two parameters", and here there is *nothing to borrow from at all* — `s` is
created inside the function and dropped as soon as the function ends, so a reference that leaves with
it would only point at freed memory. The compiler's last suggestion is the right fix: return a value
that owns its data. The suggestion before it tells you to switch to `'static`; do not follow that:
`s` does not live until the end of the program, so that change only trades the error for another one.

```rust
// Rust — ✅ return a String that owns its data
fn make() -> String {
    let s = String::from("hi");
    s                       // ownership is handed out: s's data comes along and is not dropped
}

fn main() {
    let text = make();     // text owns it now
    println!("{text}");    // hi
}
```

**Mistake 2: a struct outlives what it borrows.**

```rust,ignore
// Rust — ❌ article is dropped when the curly braces end, but excerpt still wants to use its text
struct Excerpt<'a> {
    part: &'a str,
}

fn main() {
    let excerpt;
    {
        let article = String::from("Rust has no garbage collector.");
        excerpt = Excerpt { part: &article };
    }
    println!("{}", excerpt.part);
}
```

```text
error[E0597]: `article` does not live long enough
  --> src/main.rs:10:35
   |
 9 |         let article = String::from("Rust has no garbage collector.");
   |             ------- binding `article` declared here
10 |         excerpt = Excerpt { part: &article };
   |                                   ^^^^^^^^ borrowed value does not live long enough
11 |     }
   |     - `article` dropped here while still borrowed
12 |     println!("{}", excerpt.part);
   |                    ------------ borrow later used here
```

`excerpt` is declared outside the curly braces and has to live until `main` ends; `article` lives
only inside them. If the compiler did not step in, the borrowed value would be gone first, and
`excerpt.part` on line 12 would point at nothing. The fix is to let the owner live outside as well:

```rust
// Rust — ✅ the owner and the struct that borrows from it live in the same scope
struct Excerpt<'a> {
    part: &'a str,
}

fn main() {
    let article = String::from("Rust has no garbage collector.");   // declare the owner first
    let excerpt = Excerpt { part: &article };                       // then borrow
    println!("{}", excerpt.part);    // Rust has no garbage collector.
}
```

### Going Deeper: How the Compiler Checks

> **💡 Analogy**
> You can think of the compiler as a clerk who loves bookkeeping. Somebody comes to borrow something,
> and the clerk enters in the ledger "borrowed it from so-and-so". When the borrower says "done with
> it", the clerk checks whether that owner really kept the thing until this moment. If the owner got
> rid of it halfway through, the clerk pulls out the ledger and shows you, entry by entry, where
> things stop matching up.
>
> In program terms: the clerk is the part of the compiler that checks borrows — Chapter 7 calls it the
> borrow checker; the "borrowed it from so-and-so" entries of the ledger are the references and the
> variables they point at; "pulling out the ledger and showing you" is the labelled lines of the error
> message.

Take a minimal example and watch how it keeps the books:

```rust,ignore
// Rust — ❌ r outlives the x it borrows
fn main() {
    let r;
    {
        let x = 5;
        r = &x;
    }
    println!("{r}");
}
```

```text
error[E0597]: `x` does not live long enough
 --> src/main.rs:6:13
  |
5 |         let x = 5;
  |             - binding `x` declared here
6 |         r = &x;
  |             ^^ borrowed value does not live long enough
7 |     }
  |     - `x` dropped here while still borrowed
8 |     println!("{r}");
  |                - borrow later used here
```

The arrows lay the ledger out in front of you: line 6, "`x` is borrowed"; line 7, "`x` is dropped
here"; line 8, "used afterwards". Move `x` into the same scope as `r`, and the books balance:

```rust
// Rust — ✅ the owner x lives exactly as long as r
fn main() {
    let x = 5;          // declare the owner first
    let r = &x;         // then borrow
    println!("{r}");    // 5
}
```

Not one annotation is written in this example, yet the compiler knows that `r` borrows `x`, and it
notices that `r` is used too late. So a lifetime annotation does not make anything "live longer"; it
only writes down "who borrows from whom". What really decides how long a value lives is still the
ownership rules of Chapter 7. Look back at the three rules from here and you will find that they do
only one thing: fill the annotations in for you — one lifetime per reference parameter, and a return
value that follows the only parameter, or `self`.

### Quick Reference: Common Lifetime Errors

| Error | What it means | Usual fix |
|---|---|---|
| `E0106: missing lifetime specifier` | the lifetime of a reference is left unclear: the function does not say which parameter the return value borrows from, or a struct holds a reference without an annotation | add `<'a>` to the parameters and the return value (or to the struct's name and its field); when there is nothing to borrow from, return a value that owns its data instead |
| `E0597: borrowed value does not live long enough` | a reference is still in use after its owner has been dropped | let the owner live longer (declare it further out), or copy the data |
| `E0716: temporary value dropped while borrowed` | you borrowed a value that was never stored in a variable | store the owner in a variable first |

When you meet a lifetime error, ask in this order:

1. **Who owns the data here?** Find the variable that the reference points into.
2. **Is that owner still alive where the reference is used?** If not, keep the owner alive longer
   (declare it further out) or clone.
3. **Does the function have to borrow?** Returning a `String` instead of a `&str` removes the question.
4. **Add an annotation only where the compiler asks for one.** Rules 1–3 cover the rest.

> 📌 **See also**: [Ch. 7 — Ownership and Borrowing](ch07-ownership-and-borrowing.md) introduces
> references and slices; [Ch. 7.1 — Shared Values: Rc, RefCell, and Arc](ch07-1-shared-values-smart-pointers.md)
> shows how to keep a value alive through shared ownership instead;
> [Ch. 13 — Concurrency](ch13-concurrency.md) explains why a new thread often needs `'static` data.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: The Longest Word</strong> (click to expand)</summary>

**Challenge**: Write a function that finds the longest word in a piece of text and **borrows** it
(returns a `&str`, not a `String`).

1. Write `fn longest_word(sentence: &str) -> &str`: split the text at whitespace and return the
   longest word; return the empty string `""` when there is none.
2. The function needs no lifetime annotation at all — think about which of the three rules it uses.
3. Call it in `main`, print the result, and then prove that the original sentence is still usable.

<details>
<summary>🔑 Solution</summary>

```rust
fn longest_word(sentence: &str) -> &str {      // rule 2: only one reference parameter
    let mut best = "";
    for word in sentence.split_whitespace() {
        if word.len() > best.len() {
            best = word;                        // word is borrowed from sentence
        }
    }
    best
}

fn main() {
    let sentence = String::from("Rust makes you think before you run");
    let longest = longest_word(&sentence);
    println!("{longest}");                      // before
    println!("{sentence}");                     // the original sentence is still there
}
```

**Key takeaway**: With only one reference parameter, the returned reference is automatically counted
as borrowed from it, so there is no need to write `<'a>`. The function takes nothing away, so the
caller's `sentence` stays usable throughout.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: A Bookmark for Borrowed Text</strong> (click to expand)</summary>

**Challenge**: Write a struct with a lifetime that points into somebody else's text without owning
it.

1. Define `Bookmark<'a>` with a single field, `text: &'a str`.
2. Give it a method `preview(&self) -> &'a str` that returns the start of the text: at most the first
   8 bytes.
3. In `main`, declare a `String` of text first, then make a bookmark, print what `preview()` returns,
   and then prove that the original text is still usable.

<details>
<summary>🔑 Solution</summary>

```rust
struct Bookmark<'a> {
    text: &'a str,               // the bookmark points into somebody else's text
}

impl<'a> Bookmark<'a> {
    fn preview(&self) -> &'a str {
        let end = self.text.len().min(8);       // the smaller of the two, like Math.min in JavaScript: at most 8 bytes
        &self.text[..end]                       // borrow a stretch of the borrowed text
    }
}

fn main() {
    let article = String::from("Ownership keeps memory safe");   // declare the owner first
    let bookmark = Bookmark { text: &article };
    println!("{}", bookmark.preview());         // Ownershi
    println!("{article}");                      // the original text is still there
}
```

**Key takeaway**: `Bookmark<'a>` says "the text this bookmark borrows lives at least as long as
`'a`". Because `article` is declared before the bookmark and lives longer, the compiler lets it pass.
The `-> &'a str` in the method signature says it in full: the text returned uses the same lifetime
`'a` as the text the bookmark borrows. Writing `-> &str` works as well; rule 3 fills it in for you.
(The example uses ASCII letters only, so cutting by bytes is safe. With characters outside ASCII, such
as Chinese, one character takes several bytes, and cutting in the middle of one makes the program
panic; take the text with `chars()` instead, one character at a time.)

</details>
</details>

***
