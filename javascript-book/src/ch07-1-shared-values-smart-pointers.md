## Shared Values: Rc, RefCell, and Arc

> **What you'll learn:** what to do when several variables must own the same value (`Rc<T>`), how to
> change a value that others share (`RefCell<T>`), how a back-link can avoid keeping a value alive
> (`Weak<T>`), and what changes when the value is shared between threads (`Arc<T>` and `Mutex<T>`).
>
> **Difficulty:** 🔴 Advanced

Chapter 7 said that every value has exactly one owner. That rule is what lets Rust free memory without
a garbage collector, but sharing is everywhere in JavaScript: a settings object used by twenty
functions, a cache that several modules fill, a tree node that its parent and its children all know.
This chapter shows the tools Rust gives you for those cases, and what each one costs.

### The Problem: More Than One Owner

In JavaScript a value can be reached from any number of places. In Rust, putting a value into a second
struct moves it there, and the first struct is left without it.

```js
// JavaScript — one object reached from three places
const settings = { theme: "dark" };
const profile = { name: "Ada", settings };    // profile holds a reference
const draft = { title: "Notes", settings };   // so does draft
settings.theme = "light";
console.log(profile.settings.theme);           // "light" — the same object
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

Cloning the `Settings` twice would work, but then there are two independent copies and a change to one
is invisible to the other — not what the JavaScript code does. What you want is one value with several
owners.

### `Rc<T>`: A Value with a Count of Owners

`Rc` stands for *reference counting*. An `Rc<T>` holds the value together with a counter of how many
owners it has. Creating another owner adds one to the counter; when an owner is dropped the counter
goes down, and when it reaches zero the value is dropped.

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

Write `Rc::clone(&settings)` for this. `settings.clone()` would mean something else: it copies the
`Settings` itself, if that type knows how to copy itself, and leaves the owner count alone.

An `Rc<T>` only lends shared, read-only access: every owner sees the same value, and none of them may
change it through the `Rc`. That is deliberate — a second reason, besides the non-atomic counter, that
`Rc` alone cannot replace a JavaScript object.

### `RefCell<T>`: Change Behind a Shared Reference

Chapter 7 introduced the two borrowing rules: any number of shared borrows (`&T`), or one mutable
borrow (`&mut T`), never both at the same time. The compiler checks them. `RefCell<T>` moves the same
check to run time: you call `borrow()` to get something that behaves like `&T`, and `borrow_mut()` to
get something that behaves like `&mut T`. If the rule is broken, the program panics instead of failing
to compile.

```rust
// Rust — RefCell: the borrowing rules, checked while the program runs
use std::cell::RefCell;

fn main() {
    let score = RefCell::new(10);
    *score.borrow_mut() += 5;          // borrow_mut() is the one mutable borrow
    println!("{}", score.borrow());    // 15
}
```

The guards that `borrow()` and `borrow_mut()` return are values; the borrow lasts until the guard is
dropped — normally at the end of the statement. Breaking the rule is a panic at that line:

```rust
// Rust — holding a shared borrow while asking for a mutable one
use std::cell::RefCell;

fn main() {
    let score = RefCell::new(10);
    let read = score.borrow();           // this guard lives until the end of main
    // let write = score.borrow_mut();   // ❌ panics: "already borrowed: BorrowMutError"
    println!("{}", read);                // 10
}
```

Use `try_borrow()` and `try_borrow_mut()` when a refusal should be handled rather than crash the
program: they return a `Result`.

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
console.log(settings.theme);       // "light"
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
type says "this value may change", and a mistake (two pieces of code assuming they alone may change
it) stops the program at the exact line, instead of corrupting data quietly.

### Cycles: `Weak<T>`

Reference counting has one blind spot. If two values own each other, each keeps the other's counter
above zero, so neither is ever freed. JavaScript's garbage collector looks at what is reachable from
the running program, so a cycle that nothing else points to is collected. With `Rc` such a cycle
leaks.

The usual case is a tree: children hold a link to their parent, and the parent owns its children.
The fix is `Weak<T>`: a link that does not count as an owner.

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

`upgrade()` turns the weak link back into an `Rc` if the value is still alive, and returns `None` if
it has already been dropped — that is what `if let` checks here. Note that `root` still has one
owner: the child's link does not count.

### `Arc<T>`: The Rc for Several Threads

`Rc` is only for one thread: its counter is a plain number that two threads could update at the same
moment and lose a count. `Arc<T>` (*atomically reference counted*) does the same job with a counter
that is safe to update from several threads. It costs a little more per clone, and it is the one to
use whenever a value is handed to another thread.

```rust
// Rust — Arc is the thread-safe Rc
use std::sync::Arc;

fn main() {
    let settings = Arc::new(String::from("dark"));
    let another_owner = Arc::clone(&settings);
    println!("{} {}", another_owner, Arc::strong_count(&settings));   // dark 2
}
```

`RefCell` is single-threaded for the same reason. Across threads the pair becomes `Arc<Mutex<T>>`:
the `Mutex` makes sure only one thread at a time can change the value. Chapter 13 shows this in
detail.

### Quick Reference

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

***
