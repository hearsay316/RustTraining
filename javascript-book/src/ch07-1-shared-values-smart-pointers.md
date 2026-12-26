## Shared Values: Rc, RefCell, and Arc

> **What you'll learn:** what to do when several variables must own the same value (`Rc<T>`), how to
> change a value that others share (`RefCell<T>`), how a back-link can avoid keeping a value alive
> (`Weak<T>`), and what changes when the value is shared between threads (`Arc<T>` and `Mutex<T>`).
>
> **Difficulty:** 🔴 Advanced

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Smart pointer**: a box with extra management built in, such as automatic clean-up or counting
>   how many people are using it. `Rc`, `RefCell`, `Weak`, `Arc` and `Mutex` in this chapter are all
>   smart pointers.
> - **`<T>`**: the `T` inside the angle brackets is an empty slot (Chapter 5 showed it): when you use
>   the type, you fill in the type of the value the box holds. `Rc<Settings>` is "an `Rc` holding a
>   `Settings`".
> - **Reference counting**: a number kept on a value that says "this many people are using it right
>   now". One more person: the number goes up by one. One person leaves: it goes down by one. When it
>   reaches 0, nobody needs the value any more, so it is thrown away. `Rc` is short for "reference
>   counting".
> - **`Rc<T>`**: a box with a count, which lets several variables own the same value together.
> - **`RefCell<T>`**: a box whose value you may change while others share it. The borrowing rules still
>   apply; they are just checked at run time (while the program is running).
> - **`Weak<T>`**: a "weak" link: it points at a value but does not count itself in the reference
>   count, so it does not keep the value alive.
> - **Thread**: one independent line of work inside a program; think of it as a worker. Chapter 13
>   goes into it.
> - **Thread-safe**: something is thread-safe when several threads can use it at the same time without
>   things going wrong.
> - **`Arc<T>`**: the thread-safe version of `Rc`, used when several threads share one value. Like
>   `Rc`: several people share one thing, it carries a note saying "this many people are using it", and
>   the last one out turns off the light.
> - **`Mutex<T>`**: a room that only one person may enter at a time: take the key to go in (lock it),
>   give the key back when you leave (unlock it).
> - **Reference cycle**: two values that point at each other, and neither lets the other be thrown
>   away.

Chapter 7 said that every value has exactly one owner. That rule is what lets Rust free memory without
a garbage collector, but sharing is everywhere in JavaScript: a settings object used by twenty
functions, a cache that several modules fill, a tree node that its parent and its children all know.
This chapter shows the tools Rust gives you for those cases, and what each one costs. They all belong
to one family of tools, called **smart pointers**: boxes with extra management built in, such as
automatic clean-up or counting how many people are using them.

First, an analogy.

> **💡 Analogy**
> In JavaScript, an object is like something kept in a public locker: whoever wants it photocopies a
> slip with the locker number on it. Everybody holds a slip, and anybody may take the thing out and
> change it.
>
> In Rust there is no public locker by default: every item is registered in one person's name. When a
> few people really do need to "own" one thing together, you can use `Rc`: the thing carries a note
> saying "this many people are using it". Each person who arrives adds one; each person who leaves
> takes one off; the last one out turns off the light and clears the thing away.
>
> In program terms: the slip (that is, the signpost) is a reference; the attendant of the public locker
> is the garbage collector; the shared thing is the value; "this many people are using it" is the count
> of the `Rc`, and this chapter calls each person in that count an "owner" of the value; turning off
> the light is the value being dropped.

### The Problem: More Than One Owner

In JavaScript a value can be reached from any number of places. In Rust, putting a value into a struct
moves it there, and the original variable is left empty, so it cannot go into a second struct.

```js
// JavaScript — one object reached from three places
const settings = { theme: "dark" };
const profile = { name: "Ada", settings };    // profile holds a reference
const draft = { title: "Notes", settings };   // so does draft
settings.theme = "light";
console.log(profile.settings.theme);           // light — the same object
```

```rust
// Rust — a value has one owner, so it cannot sit in two structs
struct Settings {
    theme: String,
}

struct Profile {
    settings: Settings,
}

struct Draft {
    settings: Settings,
}

fn main() {
    let settings = Settings { theme: String::from("dark") };
    let profile = Profile { settings };          // the Settings moves into profile
    // let draft = Draft { settings };           // ❌ error[E0382]: use of moved value: `settings`
    println!("{}", profile.settings.theme);      // dark
}
```

In Rust, `Profile { settings }` moves the ownership of the `Settings` into `profile`. Putting it into a
`Draft` as well would mean using `settings` once more after it has been moved, and the compiler reports
`E0382`, so that line has to stay commented out. When you compile this yourself you will also see a
warning, ``struct `Draft` is never constructed``: it means `Draft` is never used. It shows up because the
line that would use it is commented out; you can ignore it.

Cloning the `Settings` twice would work, but then there are two independent copies and a change to one
is invisible to the other — not what the JavaScript code does. What you really want is **one value with
several owners**.

### `Rc<T>`: A Value with a Count of Owners

`Rc` stands for *reference counting*. An `Rc<T>` holds the value together with a counter of how many
owners it has. Creating another owner adds one to the counter; when an owner is dropped the counter
goes down, and when it reaches zero the value is dropped. In the analogy at the top of the chapter: the
shared thing is the value, and "this many people are using it" is this counter. What the analogy calls
"the last one out turns off the light" is the counter reaching zero and the value being dropped.

```rust
// Rust — Rc lets several variables own one value
use std::rc::Rc;

struct Settings {
    theme: String,
}

fn main() {
    let settings = Rc::new(Settings { theme: String::from("dark") });
    let for_profile = Rc::clone(&settings);      // a second owner — no data is copied
    let for_draft = Rc::clone(&settings);        // a third
    println!("owners: {}", Rc::strong_count(&settings));   // owners: 3
    println!("{}", for_profile.theme);                     // dark
}
```

What the Rust code above does: `Rc::new(…)` puts the settings object into a box with a counter; at
that point the counter is 1. `Rc::clone(&settings)` does not copy the settings object; it only adds one
to the counter and hands the result to a new variable. That is why `Rc::strong_count` (which reads the
current number of owners) prints 3. All three variables see the same settings. (`for_draft` is never
used again, so the compiler warns ``unused variable: `for_draft` ``; that does not affect the run.)

Write `Rc::clone(&settings)` for this. `settings.clone()` here actually does the same thing: the type of
`settings` is `Rc<Settings>`, so `.clone()` copies this `Rc`, the counter still goes up by one, and the
`Settings` itself is not copied. But from `.clone()` alone you cannot tell whether it means "one more
person sharing" or "a real copy of the data". To really copy the `Settings` inside, you would have to
write `(*settings).clone()` (`*` means "the value behind the reference", seen in Chapter 7; it only
works if `Settings` knows how to copy itself, the way `String` does). That is why this book always
writes `Rc::clone(…)`: when you see it, you know the counter went up by one and the data did not move.

An `Rc<T>` only gives shared, read-only access: every owner sees the same value, and none of them may
change it through the `Rc`. That is deliberate. `Rc` on its own cannot replace a JavaScript object, for
two reasons: its counter is not thread-safe (more on that under `Arc` below), and — the point made
here — through an `Rc` you can only read, never change.

### `RefCell<T>`: Change Behind a Shared Reference

Chapter 7 introduced the first borrowing rule: at any moment there are either any number of shared
references (`&T`) or exactly one mutable reference (`&mut T`), never both at the same time — in plain
words, many people can borrow for reading at the same time, but only one person at a time can borrow
for writing. There it is the compiler that checks the rule, at compile time (before the program runs).
`RefCell<T>` moves the same check to run time (while the program is running): you call `borrow()` to
get something that behaves like `&T`, and `borrow_mut()` to get something that behaves like `&mut T`.
If the rule is broken, the program does not fail to compile; it panics (crashes) when it reaches that
line.

```rust
// Rust — RefCell: the borrowing rules, checked while the program runs
use std::cell::RefCell;

fn main() {
    let score = RefCell::new(10);
    *score.borrow_mut() += 5;          // borrow_mut() is the one mutable reference
    println!("{}", score.borrow());    // 15
}
```

> **💡 Analogy**
> `RefCell` is like a shared study room. Nobody stands at the door watching all the time (the compiler
> does not check at compile time), but there is a camera inside (the run-time check). The rule is
> still the same one: many people may go in and read at the same time, but only one person at a time
> may go in and write; while somebody is making changes in there, nobody else may enter. Whoever
> breaks the rule is not stopped at the door beforehand — the camera catches them on the spot.
>
> In program terms: the study room is the value wrapped in the `RefCell`; going in together to read is
> calling `borrow()` and getting a shared reference; one person going in to write is calling
> `borrow_mut()` and getting a mutable reference; nobody watching the door is the compiler not checking
> at compile time; the camera is the run-time check; being caught on the spot is the program panicking
> (crashing) at that line.

What `borrow()` and `borrow_mut()` return is called a **guard** (it is not the same thing as the
"guard" after a pattern in Chapter 6; only the word is shared). A guard is a value; the borrow lasts
until the guard is dropped — normally at the end of the statement. Breaking the rule makes the program
panic at that line:

```rust
// Rust — holding a shared reference while asking for a mutable one
use std::cell::RefCell;

fn main() {
    let score = RefCell::new(10);
    let read = score.borrow();           // this guard lives until the end of main
    // let write = score.borrow_mut();   // ❌ panics: "RefCell already borrowed"
    println!("{}", read);                // 10
}
```

Because `read` is stored in a variable, it is not dropped until `main` ends, so the `borrow_mut()` line
is bound to break the rule: the program panics with the message "already borrowed". Use
`try_borrow()` and `try_borrow_mut()` when a refusal should be handled rather than crash the program:
they return a `Result` (the "success or failure" box you saw in Chapter 6.1: `Ok(value)` for success,
`Err(error)` for failure; Chapter 9 goes into it).

### The Pattern: `Rc<RefCell<T>>`

Putting the two together gives the closest thing Rust has to a JavaScript object: many owners, each of
which can change the value.

```js
// JavaScript — changing a shared settings object
const settings = { theme: "dark" };

function setTheme(config, theme) {
  config.theme = theme;
}

const view = settings;
setTheme(view, "light");
console.log(settings.theme);       // light
```

```rust
// Rust — many owners, and each of them can change the value
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
struct Settings {
    theme: String,
}

fn set_theme(settings: &Rc<RefCell<Settings>>, theme: &str) {
    settings.borrow_mut().theme = String::from(theme);
}

fn main() {
    let settings = Rc::new(RefCell::new(Settings { theme: String::from("dark") }));
    let view = Rc::clone(&settings);
    set_theme(&view, "light");
    println!("{:?}", settings.borrow());    // Settings { theme: "light" }
}
```

The behaviour matches the JavaScript code. The difference is that nothing is hidden: `RefCell` in the
type says "this value may change", and a mistake (one piece of code still holding a borrow it has not
given back while another comes along to borrow and change) stops the program at the exact line, instead
of corrupting data quietly.

### Example: A Counter Shared by Several Handles

This section puts the pieces of the chapter together into a small program that runs: several "handles"
share one counter, and each of them can add to it. A handle is a value that you have to hold in order
to give commands to something: here the handles are the `Counter` variables, and what they share is
the number inside.

```js
// JavaScript — two variables point at the same object, and both can add to it
const counter = { value: 0 };

function increment(c) {
  c.value += 1;
}

const mine = counter;
const theirs = counter;
increment(mine);
increment(theirs);
increment(theirs);
console.log(counter.value);    // 3
```

`mine`, `theirs` and `counter` all hold a reference to the same object, so every `increment` call
changes that one object, whichever variable is passed in.

```rust
// Rust — several handles share one value: Rc<RefCell<i32>>
use std::cell::RefCell;
use std::rc::Rc;

struct Counter {
    value: Rc<RefCell<i32>>,
}

impl Counter {
    fn new() -> Counter {
        Counter { value: Rc::new(RefCell::new(0)) }
    }

    fn share(&self) -> Counter {
        Counter { value: Rc::clone(&self.value) }   // one more owner, still the same value
    }

    fn increment(&self) {
        *self.value.borrow_mut() += 1;              // borrow to change it
    }

    fn get(&self) -> i32 {
        *self.value.borrow()                        // borrow to read it
    }
}

fn main() {
    let mine = Counter::new();
    let theirs = mine.share();
    mine.increment();
    theirs.increment();
    theirs.increment();
    println!("{} {}", mine.get(), theirs.get());    // 3 3
}
```

What the Rust code above does: `Counter` holds just one thing — an `Rc<RefCell<i32>>`. `share` uses
`Rc::clone` to build a second `Counter`; the two `Counter`s point at the same count. `increment` and
`get` need only `&self` (they borrow the handle itself to read it); what really changes is the
number wrapped in the `RefCell` inside. So after `mine` added once and `theirs` twice, the count is 3
from either side, just like in the JavaScript version.

### Cycles: `Weak<T>`

Reference counting has one blind spot. If two values own each other, each keeps the other's counter
above zero, so neither is ever freed. JavaScript's garbage collector looks at what is reachable from
the running program, so a cycle that nothing else points to is collected. With `Rc` such a cycle goes
on taking up memory for ever: that is called a **memory leak**.

The usual case is a tree (a structure that branches out level by level, like a family tree): the parent
node owns its children, and each child has a link back to its parent. If that link is an `Rc` too,
parent and child own each other, which makes a cycle in which neither is ever dropped. The fix is to
make the link that points back a `Weak<T>`: a link that does not count as an owner.

```rust
// Rust — a tree whose children point back to their parent without owning it
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Node {
    name: String,
    parent: RefCell<Weak<Node>>,            // weak: does not keep the parent alive
    children: RefCell<Vec<Rc<Node>>>,       // strong: owns the children
}

fn main() {
    let root = Rc::new(Node {
        name: String::from("root"),
        parent: RefCell::new(Weak::new()),  // the root has no parent
        children: RefCell::new(vec![]),
    });
    let child = Rc::new(Node {
        name: String::from("child"),
        parent: RefCell::new(Rc::downgrade(&root)),   // a weak link to root
        children: RefCell::new(vec![]),
    });
    root.children.borrow_mut().push(Rc::clone(&child));
    println!("owners of root: {}", Rc::strong_count(&root));   // owners of root: 1

    let parent_link = child.parent.borrow().upgrade();   // Some(Rc<Node>) while root is alive
    if let Some(parent) = parent_link {
        println!("parent of {} is {}", child.name, parent.name);   // parent of child is root
    }
}
```

What the Rust code above does: it builds a root node and a child node. The child's `parent` is a weak
link made with `Rc::downgrade(&root)`, so after it is stored, `root` still has exactly one owner — the
variable `root` itself. Last, `upgrade()` turns the weak link back into a normal `Rc`: if the value is
still alive you get `Some(…)`; if it has already been dropped you get `None`. That is what the `if let`
checks here.

### `Arc<T>`: The `Rc` for Several Threads

`Rc` is only for one thread: its counter is a plain number that two threads could update at the same
moment and lose a count. `Arc<T>` (*atomically reference counted*) does the same job with a counter
that is safe to update from several threads. "Atomic" means that updating the counter cannot be split
up: either it has not happened yet, or it has finished — no other thread can ever catch the counter
half changed. It costs a little more per clone, and it is the one to use whenever a value is handed to
another thread.

The analogy is the same as for `Rc`: several people share one thing, it carries a note saying "this
many people are using it", and the last one out turns off the light. There is only one difference:
with `Rc` all those people have to be in the same thread; with `Arc` they may come from different
threads.

```rust
// Rust — Arc is the thread-safe Rc
use std::sync::Arc;

fn main() {
    let settings = Arc::new(String::from("dark"));
    let another_owner = Arc::clone(&settings);
    println!("{} {}", another_owner, Arc::strong_count(&settings));   // dark 2
}
```

It is used in exactly the same way as `Rc`; only the name changes.

`RefCell` cannot be shared between several threads either, but for a different reason than `Rc`. It has
no counter; it relies on a flag that says whether somebody is borrowing right now. If two threads were
to check that flag at the same moment, both might see "nobody is borrowing", so both would borrow it to
change it, and the value inside would get messed up by both at once. So across threads the pair
`Rc<RefCell<T>>` is replaced by `Arc<Mutex<T>>`: `Arc` takes care of "everybody shares it", and `Mutex`
takes care of "taking turns to change". A `Mutex` is a room that only one person may enter at a time:
take the key to go in (lock it), give the key back when you leave (unlock it), so only one thread at a
time can change the value. Chapter 13 shows this in detail.

### Common Mistakes

**Mistake 1: trying to change what is inside an `Rc` directly.**

```rust,ignore
// Rust — ❌ an Rc only lets you borrow it for reading, not for changing
use std::rc::Rc;

struct Settings {
    theme: String,
}

fn main() {
    let settings = Rc::new(Settings { theme: String::from("dark") });
    settings.theme = String::from("light");
}
```

```text
error[E0594]: cannot assign to data in an `Rc`
  --> src/main.rs:10:5
   |
10 |     settings.theme = String::from("light");
   |     ^^^^^^^^^^^^^^ cannot assign
   |
   = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Rc<Settings>`
```

Look only at the arrow: it points at the `settings.theme = …` line, and the headline says you "cannot
assign to data in an `Rc`". The reason is the one given earlier: an `Rc` may have several owners, and
any of them may be reading at this moment, so it does not let you change the value. The `help` line at
the bottom says the same thing: to change the inner value through an `Rc`, you need a list of abilities
(a trait) called `DerefMut`, and `Rc` does not have it. Chapter 10 covers traits; you need not go into
that now. To change the value, wrap a `RefCell` around the value inside:

```rust
// Rust — ✅ leave the part that changes to a RefCell
use std::cell::RefCell;
use std::rc::Rc;

struct Settings {
    theme: String,
}

fn main() {
    let settings = Rc::new(RefCell::new(Settings { theme: String::from("dark") }));
    settings.borrow_mut().theme = String::from("light");   // borrow to change it
    println!("{}", settings.borrow().theme);               // light
}
```

**Mistake 2: still holding a borrow, and asking for another.** Earlier, with `RefCell`, this mistake
only appeared as a comment; this time let it really happen. It is not a compile error — the compiler
lets it through, but the program stops as soon as it gets there:

```rust
// Rust — ❌ the shared reference from before is still held, and now comes a mutable one: it crashes here
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let score = Rc::new(RefCell::new(10));
    let read = score.borrow();           // read lives until the end of main: the shared reference is never given back
    let write = score.borrow_mut();      // panics: RefCell already borrowed
    println!("{}", write);
}
```

```text
thread 'main' panicked at src/main.rs:8:23:
RefCell already borrowed
```

The first line is where it happened: line 8, character 23 — exactly the word `borrow_mut`. What this
line looks like changes from version to version; some versions also print a number in parentheses after
`'main'`, so just look for `panicked at`. There is one more line at the end, starting with `note:`;
ignore it for now. The second line is the important one: `RefCell already borrowed` means "this
`RefCell` has already been borrowed" — `read` is still held and has not been given back, and now the
code asks to borrow it to change it. The compiler also warns ``unused variable: `read` `` (`read`
is never used again); that is only a warning, not the cause of the trouble.

To "do something else when the value cannot be borrowed" instead of crashing, use `try_borrow_mut()`:

```rust
// Rust — ✅ take the other path when the borrow is refused
use std::cell::RefCell;

fn main() {
    let score = RefCell::new(10);
    let read = score.borrow();                        // a shared reference
    match score.try_borrow_mut() {
        Ok(write) => println!("borrowed: {write}"),
        Err(_) => println!("not borrowed: somebody is still borrowing"),   // this line runs
    }
    println!("{read}");                              // 10
}
```

`try_borrow_mut()` does the same thing as `borrow_mut()`; the difference is what happens when the value
cannot be borrowed: it does not panic, it returns `Err`. So a `match` has to catch both cases:
`Ok(write)` when the borrow succeeds, with the guard inside; `Err` when it does not. This time `read`
is still in hand, so the `Err` line is the one that runs, and the program carries on without crashing.

### Going Deeper: When Exactly a Value Is Dropped

The value in an `Rc` is dropped at the moment "the last owner leaves". You can watch that with your own
eyes: implement `Drop` for the type (Chapter 7 covered it: the little piece of code that runs when a
value is dropped).

```rust
// Rust — the value is dropped only when the last owner leaves
use std::rc::Rc;

struct Settings {
    theme: String,
}

impl Drop for Settings {
    fn drop(&mut self) {
        println!("closing settings: {}", self.theme);     // runs when the value is dropped
    }
}

fn main() {
    let a = Rc::new(Settings { theme: String::from("dark") });
    let b = Rc::clone(&a);
    println!("owners: {}", Rc::strong_count(&a));   // owners: 2
    drop(b);                                        // b leaves; the value is still there
    println!("owners: {}", Rc::strong_count(&a));   // owners: 1
    drop(a);                                        // the last owner leaves too: only here is "closing settings" printed
    println!("main ends");
}
```

`drop(…)` is a function that comes with the standard library; it means "drop this value now", without
waiting for it to go out of scope on its own. Dropping `b` takes the count from 2 to 1; at that point
the value is still there. Dropping `a` brings the count to 0, and only at that moment does the `drop`
method of `Settings` run. "closing settings" is printed before "main ends", which shows that the value
is cleaned up on the `drop(a)` line, and not at the end of the program.

> **💡 Analogy**
> In a shared flat, the last one out turns off the light. When somebody leaves early, the light stays
> on and everything in the room is still there; the last one out closes the door, the light goes out,
> and only then is the room taken back.
>
> In program terms: the flatmates are the two owners `a` and `b`; "somebody leaves" is `drop(…)`;
> "the light goes out and the room is taken back" is the value being dropped and the `drop` method
> running.

Earlier in the chapter you read that through an `Rc` you can only read, not change. There is one
exception: `Rc::get_mut`. It is a small opening in `Rc`: if at this moment you are the only owner, and
no weak link points at it, it hands you a mutable reference directly, with no need for a `RefCell`; as
soon as there is another owner, or a weak link pointing at it (a weak link can be upgraded to an owner
at any time), it returns `None` and does not let you change it.

```rust
// Rust — you can change it directly only when you are the only one using it
use std::rc::Rc;

fn main() {
    let mut theme = Rc::new(String::from("dark"));
    match Rc::get_mut(&mut theme) {
        Some(text) => text.push_str(" mode"),     // theme is the only owner: changed
        None => println!("somebody else is using it; it cannot be changed"),
    }
    println!("{theme}");                          // dark mode

    let other = Rc::clone(&theme);
    match Rc::get_mut(&mut theme) {
        Some(_) => println!("changed"),
        None => println!("somebody else is using it; it cannot be changed"),     // this line runs
    }
    println!("{}", other.len());                  // 9 — "dark mode" is 9 characters in total
}
```

On the first call `theme` is the only owner, so the result is `Some(text)`, and what gets changed is the
`String` inside the `Rc`, without going through a `RefCell`. After `Rc::clone` there is one more owner,
`other`, so the second call only gets `None`, and nothing can be changed.

### Quick Reference: Sharing a Value in JavaScript and Rust

| What you want | JavaScript | Rust |
|---|---|---|
| One value used in several places | share a reference | `Rc<T>` — or a borrow, or a clone |
| Change a value that others share | mutate it anywhere | `Rc<RefCell<T>>` |
| A back-link that must not keep a value alive | a reference; the collector handles it | `Weak<T>` |
| The same value on several threads | `postMessage`, `SharedArrayBuffer` | `Arc<T>`, `Arc<Mutex<T>>` |
| Copy the data | structured clone, spread | `.clone()` on the inner value |

Reach for these tools last. In JavaScript sharing is the default and copying is the exception; in
Rust it is the other way round. Before wrapping a value in `Rc<RefCell<…>>`, check whether passing a
reference (`&T`, `&mut T`) or cloning a small value would do — most of the time it is simpler and the
compiler can still check everything at compile time.

> 📌 **See also**: [Ch. 7 — Ownership and Borrowing](ch07-ownership-and-borrowing.md) explains moves
> and the borrowing rules that this chapter relaxes; [Ch. 7.2 — Lifetimes Deep Dive](ch07-2-lifetimes-deep-dive.md)
> covers what happens when a reference outlives its value;
> [Ch. 13 — Concurrency](ch13-concurrency.md) uses `Arc` and `Mutex` with threads.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: A Shared Logbook</strong> (click to expand)</summary>

**Challenge**: Write a `Logger` so that several `Logger`s can share the same log.

1. `Logger::new()` creates an empty log; `logger.share()` returns a new `Logger` that shares the same
   records as the original one.
2. `logger.log(message)` adds an entry to the log (it needs only `&self`).
3. `logger.all()` returns all the records so far.
4. In `main`, create two `Logger`s, record a few entries with each, then print all the records and the
   number of entries.

<details>
<summary>🔑 Solution</summary>

```rust
use std::cell::RefCell;
use std::rc::Rc;

struct Logger {
    entries: Rc<RefCell<Vec<String>>>,     // one shared log
}

impl Logger {
    fn new() -> Logger {
        Logger { entries: Rc::new(RefCell::new(Vec::new())) }
    }

    fn share(&self) -> Logger {
        Logger { entries: Rc::clone(&self.entries) }
    }

    fn log(&self, message: &str) {
        self.entries.borrow_mut().push(String::from(message));
    }

    fn all(&self) -> Vec<String> {
        self.entries.borrow().clone()      // copy it out and return it to the caller
    }
}

fn main() {
    let app = Logger::new();
    let web = app.share();
    app.log("starting up");
    web.log("request received");
    app.log("shutting down");
    for entry in app.all() {               // both handles look at the same log
        println!("{entry}");               // starting up, request received, shutting down
    }
    println!("{}", web.all().len());       // 3
}
```

**Key takeaway**: the `entries` of the two `Logger`s point at the same list (a `Vec<String>`), so an
entry recorded through either one is visible to both. The `.clone()` in `all()` copies the log and hands
the copy out, so that the caller gets data of its own instead of holding on to a borrow.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Count the Owners</strong> (click to expand)</summary>

**Challenge**: Use `Rc::strong_count` to watch the number of owners change.

1. Create an `Rc<String>`, then put three new owners into a list (a `Vec`) — with `Rc::clone`, which
   does not copy the data; it only adds one more person sharing it.
2. Print the number of owners "after putting in three", "after taking one away" and "after clearing
   everything", in that order.
3. Think about it: why is the last number 1, and not 0?

<details>
<summary>🔑 Solution</summary>

```rust
use std::rc::Rc;

fn main() {
    let shared = Rc::new(String::from("shared"));
    let mut owners = Vec::new();
    for _ in 0..3 {
        owners.push(Rc::clone(&shared));         // three new owners
    }
    println!("{}", Rc::strong_count(&shared));   // 4
    owners.pop();                               // take one away
    println!("{}", Rc::strong_count(&shared));   // 3
    owners.clear();                             // take them all away
    println!("{}", Rc::strong_count(&shared));   // 1 — the variable shared is itself still an owner
}
```

**Key takeaway**: `shared` itself is the first owner, so the smallest number you can count down to is 1;
only when it too goes out of scope (or is `drop`ped) is the value dropped.

</details>
</details>

***
