## Crates and Modules

> **What you'll learn:** how `mod`, `pub` and `use` replace `export` and `import`, how to move a module
> into its own file (`mod math;` → `src/math.rs` or `src/math/mod.rs`), what the paths `crate::`,
> `super::` and `self::` mean, how `pub(crate)` keeps a helper inside the crate, what a crate and a
> package are, and how a Cargo workspace compares to an npm monorepo.
>
> **Difficulty:** 🟢 Beginner

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Module**: a group that keeps related code together. Whatever is inside is, by default, for the inside only.
>   Rust defines a module with `mod`.
> - **`pub`**: written in front of something inside a module. It means "this one is open: code outside the module may
>   use it too".
> - **`pub(crate)`**: a level between private and public: usable everywhere in this crate, and nowhere outside it.
> - **`use`**: gives a long name a short one, so that the module can write the short name from then on.
> - **`export` and `import`**: the two JavaScript counterparts of `pub` and `use`. `export` means "make it public";
>   `import` means "bring it in to use it".
> - **crate**: a whole program or a library. The program you write yourself is a crate, and every library you use is
>   one too. It is the counterpart of an npm package, so people casually call it a package as well.
> - **Package**: the folder you publish. It holds a manifest (`Cargo.toml` in a Cargo package, `package.json` in an
>   npm package) and one or more crates. The two words are easy to confuse, and they are not the same thing: to keep
>   them apart, this chapter says "crate" for what the compiler builds and "package" only for what you publish.
> - **npm**: the package manager of the JavaScript world; it is to JavaScript what Cargo is to Rust.
> - **Cargo**: Rust's butler. It downloads dependencies, compiles and runs the tests for you.
> - **Path**: the "address" of a thing, written level by level, as in `crate::math::add`. There are three places to
>   start it: `crate::`, `super::` and `self::`.
> - **Helper function**: a small function that does the odd jobs inside a module; outsiders are not meant to call it.
> - **Workspace**: a way of managing several packages together.
> - **monorepo**: the practice of keeping many packages in one repository.

Every program in this book so far fits into one file. A real project does not: you split the code into
files, hide what other files should not touch, and reuse parts of it in other programs. JavaScript
does this with ES modules and npm packages; Rust does it with **modules**, **crates** and **packages**:
a module groups and hides code, a crate is what the compiler builds in one go, and a package is what you publish.

> **💡 Analogy**
> Think of a program as a company. The company is split into departments, and each department has its own office:
> `math` is the "mathematics department", `models` the "data department". Each department keeps its own tools and
> materials, and normally only its own staff use them; when a service should be open to other departments, a sign
> goes up on the door: "open to all". A department that wants to use that service can write the full name
> ("mathematics department, please do `add`"), or put a note on its own desk: "when this department says `add`, it
> means the `add` of the mathematics department".
>
> In program terms: the company is a crate; the departments are modules (defined with `mod`); the sign on the door
> is `pub`; the note on the desk is `use`; writing the full name is writing a path, such as `math::add`.

## Modules: `mod`, `pub` and `use`

> **📖 Glossary** (the JavaScript used in this section)
> - **ES modules**: the way JavaScript splits code into several files. In this system one file is one module.
> - **Function**: a piece of code you can call again and again, which takes an input and returns a result.
>   `function add(a, b) { … }` defines a function called `add`; `a` and `b` are the two inputs handed to it.
> - **`const`**: defines a variable that cannot be changed afterwards. `const FACTOR = 10;` defines a variable
>   called `FACTOR`, with the value 10.
> - **`console.log(…)`**: prints what is inside the parentheses; the counterpart of Rust's `println!`.
> - **Comment**: the text after `//`. It is a note for people to read; the program does not execute it.

### Private Until You Say `pub`

In ES modules, a JavaScript file is a module: everything at its top level is private to the file until
`export` makes it visible, and another file gets at it with `import`.

```js
// JavaScript — math.js: private until exported
const FACTOR = 10;                  // private: only this file can use it

export function add(a, b) {         // `export` makes a function visible to importers
  return a + b;
}

export function timesTen(a) {
  return a * FACTOR;
}
```

```rust
// Rust — an inline module: private by default, `pub` to expose
mod math {
    const FACTOR: i32 = 10;               // private: only code inside `math` can use it

    /// Adds two numbers.
    pub fn add(a: i32, b: i32) -> i32 {   // `pub` makes the function visible outside `math`
        a + b
    }

    pub fn times_ten(a: i32) -> i32 {
        a * FACTOR
    }
}

fn main() {
    println!("{}", math::add(2, 3));      // 5 — the module is part of the path
    println!("{}", math::times_ten(2));   // 20
    // println!("{}", math::FACTOR);      // ❌ error[E0603]: constant `FACTOR` is private
}
```

What the Rust code above does: `mod math { … }` defines a module called `math`, and everything inside the braces
belongs to it: a constant `FACTOR` (with the value 10) and two functions, `add` and `times_ten`. `FACTOR` has no
`pub` in front of it, so it is private; the two functions have, so code outside may call them. `main` is outside
the module, so it writes `math::add(2, 3)`; the two colons `::` do the job of the dot in JavaScript's `math.add`.
The program prints 5 and 20. The last line would like to use `math::FACTOR` directly, but that is private and the
compiler would report E0603, so the line has to stay commented out.

In Rust a module is not tied to a file: you write `mod name { … }`, and the braces mark what belongs
to it. Put this in `src/main.rs` and `cargo run` prints `5` and `20`. Two things differ from JavaScript:

- Nothing is imported. `main` is outside the module, so it writes the path `math::add`; `::` does the
  job of the dot in `math.add`.
- Privacy belongs to modules, not to files: `main` and `math` share one file, and `FACTOR` is still
  invisible to `main`.

The `///` line is a **documentation comment**, Rust's counterpart of JSDoc's `/** … */`. Editors show
it on hover, and `cargo doc --open` turns all of them into a documentation website, as typedoc does
for a TypeScript project. (`//!` documents the whole module.)

### `use`: Importing Names

> **📖 Glossary** (the JavaScript used in this section)
> - **`import { add } from "./math.js";`**: brings `add` in from the file `./math.js`. `./` means "in this folder";
>   the braces can hold several names at once, separated by commas.
> - **`as`**: "give it another name". `timesTen as tenfold` means that once it is brought in, this file calls it
>   `tenfold`.
> - **`import * as math from "./math.js";`**: brings in the whole module as one thing and calls it `math`; from
>   then on you use its functions through `math.add` and the like.
> - **`export default`**: a JavaScript feature that gives a module one "default export", which the importer may
>   name as it likes. Rust has no such thing.
> - **External crate**: a crate other than the one you are writing, such as Rust's own standard library `std`, or a
>   library you downloaded that somebody else wrote.
> - **Node.js**: the program that runs JavaScript outside the browser.
> - **`package.json`**: the manifest of a JavaScript project: the project's name and the packages it uses. In it,
>   `"type": "module"` means "read the `.js` files of this project by the rules of ES modules".

`use` binds a short name to a path, as `import` does — with the same variations: a list, a new name,
or the whole module under one name.

```js
// JavaScript — main.js: an import list, a rename, and the module as one object
import { add, timesTen as tenfold } from "./math.js";
import * as math from "./math.js";

console.log(add(2, 3));            // 5
console.log(tenfold(2));           // 20
console.log(math.add(2, 3));       // 5
```

```rust
// Rust — `use` binds a short name to a path; the code stays where it is
mod math {
    pub fn add(a: i32, b: i32) -> i32 { a + b }       // the module from above, minus FACTOR
    pub fn times_ten(a: i32) -> i32 { a * 10 }
}

use crate::math::{add, times_ten as tenfold};   // a list, with a rename — like the import above

fn main() {
    println!("{} {} {}", add(2, 3), tenfold(2), math::add(2, 3));   // 5 20 5
}
```

What the Rust code above does: `mod math { … }` is the same module, only without the private `FACTOR`. The line
`use crate::math::{add, times_ten as tenfold};` starts at the root of the crate, goes into the `math` module and
takes out two functions: `add` keeps its name, and `times_ten` is called `tenfold` in this file. So `main` can use
all three forms: `add(2, 3)`, `tenfold(2)`, or the full path `math::add(2, 3)`, and it prints `5 20 5`.

`import * as math` has no line of its own here: `math` is already in scope, because the module is
declared in this file. And `./math.js` keeps its extension — Node does not try `.js` for you (it reads
`.js` as an ES module when a `package.json` further up the folder tree says `"type": "module"`).

`use` is only a nickname: nothing is copied, and it cannot open what is closed — `use crate::math::FACTOR;`
fails with the same E0603. Its names exist only in the module the line is written in; any other
module, even a nested one, writes its own `use` or a full path. An external crate is the first segment
of a path (`use std::collections::HashMap;`, Chapter 5), while `crate::` is always *this* crate.
There is no `export default`: a name is the last part of its path, unless `as` renames it.

### Paths: `crate::`, `super::` and `self::`

Modules nest, and then it matters where a path starts. There is a keyword for each starting point:

- `crate::` — the root of the current crate: the top of `main.rs` or `lib.rs`.
- `super::` — the parent module, like `../` in a file path.
- `self::` — the module you are in; you write it to make a `use` line explicit.

> **💡 Analogy**
> To give directions, you can say "come in through the company's front gate, go to the mathematics department and
> ask for `add`", or you can say "go back up one floor and knock at the office across the hall". The first works
> wherever the speaker happens to be; for the second, you have to know which floor the speaker is standing on
> before you know where "one floor up" is.
>
> In program terms: "start from the company's front gate" is `crate::` (the root of the current crate); "one
> floor up" is `super::` (the parent module); "this department" is `self::` (the module you are in right now).

```rust
// Rust — three starting points for a path, seen from inside `shop::prices`
const STORE: &str = "Fresh Market";        // private, but visible to every module below the root

mod shop {
    fn wrap(text: &str) -> String {        // private helper of `shop`
        format!("[{text}]")
    }

    pub mod prices {
        pub fn receipt(item: &str, price: f64) -> String {
            format!("{}: {} {:.2}", crate::STORE, super::wrap(item), price * 1.2)
        }
    }
}

use self::shop::prices;                    // `self` = the module this line is in; `crate::` is the same here

fn main() {
    println!("{}", prices::receipt("bread", 4.5));    // Fresh Market: [bread] 5.40
}
```

What the Rust code above does: at the top there is a private constant `STORE` (the shop's name, `Fresh Market`).
`shop` is a module with a private function `wrap` (which puts a piece of text in square brackets) and a public
sub-module `prices`. The `receipt` function in `prices` writes out a receipt: `crate::STORE` fetches the shop's
name (counting down from the root), `super::wrap(item)` calls `wrap` in the parent module (so the item's name gets
its brackets), and the price is multiplied by 1.2. `use self::shop::prices;` brings `prices` up to the root; `self`
means "the module this line is in", which here is the root. What gets printed is `Fresh Market: [bread] 5.40`.

`wrap` and `STORE` are private, yet `prices` may use both: a private item is visible in its module
**and in every module nested in it**; the other direction is closed. And a path that starts with none of
the three is relative to the current module (or names an external crate), so `crate::` is the safer habit.

### The Three Starting Points Again: Where Each One Counts From

> **📖 Glossary** (the JavaScript used in this section)
> - **`./`**: "this folder". `./frame.js` is "the `frame.js` that is in the same folder as this file".
> - **`../`**: "the folder one level up". `../school.js` is "the `school.js` in the folder above".
> - **`ERR_MODULE_NOT_FOUND`**: an error from Node.js meaning "the file you asked to `import` cannot be found".

In the last example each of the three starting points showed up once, but only in passing. This time the scene
changes, so that you can see what problem each of them solves: `crate::` counts no levels, `super::` goes back up
one, and `self::` means "the module this line is in", so it does not name the same module in every position. First
look at how JavaScript finds files across folders.

```js
// JavaScript — science/exams.js: relative paths to other files
import { SCHOOL } from "../school.js";    // school.js, one folder up
import { frame } from "./frame.js";       // frame.js, in the same folder

export function report(student, score) {
  return SCHOOL + " " + frame(student) + " " + (score + 5);
}

// JavaScript — main.js (in the root folder): seen from here, exams is one level down
import * as exams from "./science/exams.js";
console.log(exams.report("Ada", 86.5));   // Sunrise Middle School 【Ada】 91.5
```

The first seven lines are `exams.js` in the `science` folder; the last two are `main.js` in the root folder. Running
`main.js` prints `Sunrise Middle School 【Ada】 91.5`.

The two files `school.js` and `frame.js` are not listed separately: `school.js` is one line,
`export const SCHOOL = "Sunrise Middle School";`, and `frame.js` holds a single function that wraps the text it
is given in `【】`.

Rust's `use` and paths do not name folders, they name modules: the root, `science`, and `exams` inside `science`.

```rust
// Rust — the same thing done with modules: the root, science, science::exams
const SCHOOL: &str = "Sunrise Middle School";    // a private constant at the root: visible in the whole tree

mod science {
    fn frame(text: &str) -> String {             // a private helper of `science`
        format!("【{text}】")
    }

    pub mod exams {                              // a module needs pub too, or nobody from outside gets in
        fn bonus(score: f64) -> f64 {            // the private helper of `exams` itself
            score + 5.0
        }

        pub fn report(student: &str, score: f64) -> String {
            // crate::SCHOOL  — counts down from the root: the same wherever in the tree it is written
            // super::frame   — back up one level (science) to find frame
            // self::bonus    — the bonus of this very module (exams)
            format!("{} {} {}", crate::SCHOOL, super::frame(student), self::bonus(score))
        }
    }

    pub fn poster(student: &str, score: f64) -> String {
        use self::exams::report;                 // self:: means "the module this line is in", here science
        report(student, score)
    }
}

fn main() {
    println!("{}", science::poster("Ada", 86.5));    // Sunrise Middle School 【Ada】 91.5
}
```

What the Rust code above does: `SCHOOL` at the root is a private constant. `science` is a module with a private
function `frame` (which wraps text in `【】`) and a public sub-module `exams`. `exams` has a private function
`bonus` (which adds 5 points) and a public function `report`. The last line of `report` uses all three starting
points: `crate::SCHOOL` finds the school's name from the root downwards; `super::frame(student)` goes back up to
the parent module `science` and calls its `frame`; `self::bonus(score)` uses the `bonus` of the module `exams`
itself. `science` also has a public function `poster`, which first brings in the sub-module's `report` with
`use self::exams::report;` and then calls it. What is printed in the end is `Sunrise Middle School 【Ada】 91.5`.

Draw the tree, and it is plain where each of the three starting points stands:

```text
crate (root)                    ← crate:: counts down from here: crate::SCHOOL
├── SCHOOL
└── science                     ← one level up from exams: super::frame
    ├── frame()
    └── exams                   ← report is written inside it: self::bonus
        └── bonus()
```

- `crate::` is like "write it from the company's front gate". JavaScript has no direct counterpart by default:
  `./` and `../` are both relative to "the file you are in", so when a file moves, the paths inside it have to be
  counted again. Move `exams.js` to the root folder and leave its `import` lines as they are, and `../school.js`
  points one level above the project; Node reports `ERR_MODULE_NOT_FOUND`. A path written with `crate::` has no
  such problem: wherever the module moves in the tree, the line stays as it is. (Node can do something similar:
  the `imports` field of `package.json` gives a file of the project a fixed name, such as `#src/school.js`.
  This book does not go into it.)
- `super::` is like `../`, only that it counts levels of modules, not levels of folders.
- `self::` means "the module this line is in", so the same word does not name the same module in every position:
  inside `report` it is `exams`, inside `poster` it is `science`. It can be left out: `bonus(score)` and
  `use exams::report;` both compile. Writing it reminds whoever reads the code: this name belongs to this module;
  it is not from some external crate.
- Modules have a visibility of their own. `exams` has `pub` in front of it, so outsiders can get in; without it,
  `report` could carry `pub` all it likes and nobody outside could use it (the Common Mistakes section of this
  chapter shows that error).

### `pub` on Structs, Fields and Enums

> **📖 Glossary** (the new faces in this section)
> - **Struct and field**: a struct is a type that packs several values together; each value inside is called a
>   field, such as `id`, `name` and `token` of `User`. Chapter 5 covered them.
> - **Method**: a function written in an `impl` block that belongs to a struct. Chapter 5 covered methods.
> - **Enum and variant**: a box that holds "one out of several"; each case is called a variant. Chapter 6 covered
>   them.
> - **TypeScript's `private` and the `#` fields of JavaScript**: two ways of saying "this member can only be used
>   inside the class".

`pub` on a struct makes the *name* visible. The fields stay private until each gets its own `pub`, and
so do methods — like TypeScript's `private` class members or the `#` fields of JavaScript classes.

```rust
// Rust — `pub struct` opens the name, not the fields
mod models {
    pub struct User {
        pub id: u32,                        // public: everyone can read and change it
        pub name: String,
        token: String,                      // private: only code inside `models` can touch it
    }

    impl User {
        pub fn new(id: u32, name: &str) -> User {    // the one public way to get a User
            User { id, name: name.to_string(), token: String::from("hidden") }
        }
        pub fn has_token(&self) -> bool { !self.token.is_empty() }   // reading `token`: fine inside `models`
    }
}

fn main() {
    let user = models::User::new(1, "Ada");
    println!("{} {} {}", user.id, user.name, user.has_token());    // 1 Ada true
    // println!("{}", user.token);                   // ❌ error[E0616]: field `token` of struct `User` is private
    // let other = models::User { id: 2, ..user };   // ❌ error[E0451]: field `token` of struct `User` is private
}
```

What the Rust code above does: the `models` module holds a struct `User` with three fields; `id` and `name` are
public, `token` is private. `impl User { … }` holds its two public methods: `User::new(1, "Ada")` builds a `User`,
with `token` set to `"hidden"` inside; `has_token()` asks "does it have a token?". `main` creates a user and
prints `1 Ada true`. The last two lines are commented out: reading `user.token` outside `models` would give
E0616; building a `User` by hand (even if all you want is a copy of `user` with one field changed) would give
E0451, because `token` is private and outsiders cannot supply it.

Outside `models`, a `User` can only be created with `User::new`, and its `token` can be neither read nor
changed. An enum is simpler: `pub enum` makes every variant public; one variant alone cannot be hidden.

### Restricted Visibility: `pub(crate)`

Who may see an item and who may use it is called its **visibility**. `pub(crate)` is a level between private and
`pub`: "visible everywhere in this crate, and nowhere else" — for helpers that several modules need but outsiders
should not call. (`pub(super)` is the same for the parent module and everything inside it.) JavaScript has nothing
like it inside one file. The nearest tool is the `exports` field of `package.json`: it hides from other packages
the files it does not list.

```rust
// Rust — `pub(crate)`: a helper for this whole crate, not for the outside world
mod text {
    pub(crate) fn slugify(title: &str) -> String {    // every module of this crate may call it
        title.to_lowercase().replace(' ', "-")
    }
}

mod posts {
    use crate::text::slugify;                         // with a private `slugify`: ❌ error[E0603]: function `slugify` is private

    pub fn slug(title: &str) -> String {
        slugify(title)
    }
}

fn main() {
    println!("{}", posts::slug("Rust For Everyone"));    // rust-for-everyone
}
```

What the Rust code above does: `slugify` in the `text` module turns a title into the form you see in a web address:
everything lowercase, and every space becomes a `-`. It is marked `pub(crate)`, so the `posts` module of the same
crate can bring it in with `use crate::text::slugify;`, and its own `slug` function calls it directly. What is
printed is `rust-for-everyone`. Were nothing written in front of `slugify`, it would be private, and that `use`
line would give E0603.

### Moving a Module into Its Own File

An inline module is fine for ten lines. For more, give it a file of its own and keep only the
declaration — the rules below cover the layout. The next block shows two files, so it does not compile
on its own.

```rust,ignore
// src/main.rs — `mod math;` has no braces: the compiler looks for src/math.rs or src/math/mod.rs
mod math;

fn main() {
    println!("{}", math::add(2, 3));   // 5
}

// src/math.rs — only the items of the module; there is no `mod math { … }` wrapper
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

```text
src/
├── main.rs          ← holds `mod math;`
└── math.rs          ← the body of the module `math`
```

The picture shows the folder: two files inside `src`. `main.rs` holds `mod math;`; `math.rs` holds the content of
the module `math`. The `├──` and `└──` in the picture are the lines a tree diagram is drawn with; they mean "this
is what the folder contains".

1. `mod x;` in `src/main.rs` or `src/lib.rs` loads `src/x.rs` or `src/x/mod.rs`. Both files mean the
   same module; pick one style and stay with it.
2. `mod x;` inside another module loads a file *below* that module: `mod prices;` in `src/shop.rs`
   means `src/shop/prices.rs` or `src/shop/prices/mod.rs`.
3. Nothing else changes, and a file that no `mod` declares is not compiled at all.

***

## Crates vs npm Packages

> **📖 Glossary** (the new faces in this section)
> - **Library crate**: code written for other crates to use.
> - **Binary crate**: a program with a `fn main`; it is what `cargo run` runs.
> - **`Cargo.toml`**: the manifest of a Cargo package: the package's name and version, and the crates it depends
>   on. Chapter 2 covered it.
> - **Entry file**: the file that gets loaded first when a package is used.
> - **JSON**: a format for writing data as text. `package.json` is a JSON file.
> - **Re-export**: making something that is defined elsewhere public on your own ground, so that users need not
>   know where it originally lives.
> - **Hyphen**: the sign `-` in the middle of a name like `my-app`.

Three Rust words, from the inside out:

- A **module** is a named group of code inside a crate — everything you have just seen.
- A **crate** is what the compiler compiles in one go: one tree of modules. A *library crate* is
  code for other crates to use; a *binary crate* is a program with a `fn main` — everything `cargo run`
  has run so far.
- A **package** is what you publish and what others depend on: a folder with a `Cargo.toml` and one
  or more crates in it.

> **💡 Analogy**
> A small factory builds a complete washing machine. The machine is a crate: one finished whole, which either runs
> on its own (a program) or is a set of parts made for other people to build into their machines (a library). When
> it leaves the factory, it is packed into a labelled carton, and the label carries the name and the model number.
> One carton can hold one machine, or several.
>
> In program terms: the washing machine is a crate; the labelled carton is the package, and the label is its
> `Cargo.toml`; the machine that runs on its own is a binary crate, and the one for others to use is a library
> crate. In everyday speech people call the machine a "package" too; to keep the two apart, this chapter calls only
> the carton a package.

An npm package is a folder of files, each file a module. Its entry file — `index.js` by convention — is
named in `package.json` and often only re-exports, as in `export { add } from "./src/math.js";`:

```json
{
  "name": "@acme/my-app",
  "version": "1.0.0",
  "main": "./index.js",
  "exports": { ".": "./index.js" }
}
```

This `package.json` says: the package is called `@acme/my-app` (npm allows names of the form
`@organisation/package-name`), its version is `1.0.0`; `main` says the entry file is `./index.js`, and so does
`exports`.

`main` names the file that `import … from "@acme/my-app"` loads; `exports` is the newer field for
the same job, and it wins when both exist.

A Cargo package has fixed entry points instead: at most **one library crate** (`src/lib.rs`) and any
number of **binary crates** (`src/main.rs`, plus one per file in `src/bin/`). `cargo new` gives you
`src/main.rs` and `cargo new --lib` gives you `src/lib.rs`; a program of some size has both. The next
block shows both crate roots. They only work together, so they are not compiled here.

```rust,ignore
// src/lib.rs — the root of the library crate
pub mod math;                    // the file src/math.rs becomes the module `my_app::math`
pub use crate::math::add;        // a re-export, like the entry file above: users write `my_app::add`

// src/main.rs — the root of the binary crate, which is a different crate
use my_app::add;                 // the library is reached by its package name, like any other crate

fn main() {
    println!("{}", add(2, 3));   // 5
}
```

What the Rust code above does: `src/lib.rs` is the root of the library crate. `pub mod math;` turns the file `src/math.rs`
into a module called `my_app::math`; `pub use crate::math::add;` re-exports `add` from the `math` module, so that
outsiders can write `my_app::add` directly. `src/main.rs` is the root of the binary crate, which is a different
crate: `use my_app::add;` reaches the library through the package name, and `5` is printed.

`pub use` is a **re-export**, Rust's counterpart of `export … from`: it binds a name and makes it public
from where it stands. Two more details trip up almost everyone. `main.rs` and `lib.rs` are two crates,
so the binary uses the library as a stranger would: only through `pub` items, and with `use` and the
package name. And hyphens become underscores — the package `my-app` is `my_app` in a path, because
`my-app` would be a subtraction.

### Re-exports: One Door for Your Users

> **📖 Glossary** (the JavaScript used in this section)
> - **`export * from "./math.js";`**: a way of re-exporting: everything `math.js` makes public is made public again,
>   unchanged, by the current file. `*` means "all of them".
> - **`export { wrap as bracket } from "./text.js";`**: another way: pick one name, and rename it on the way.
> - **`SyntaxError`**: an error from Node.js. It turns up here because a module does not export a name that an
>   `import` asks for.

The `src/lib.rs` code above had the line `pub use crate::math::add;`, said to be the counterpart of the `export … from`
in an entry file. That deserves a section of its own, because real projects use it every day: the features are
spread over many modules, and only one "front door" faces the outside; the front door does nothing itself but make
public again what should be public. First the JavaScript:

```js
// JavaScript — index.js: not one line of features, only makes what is defined elsewhere public again
export * from "./math.js";                    // everything public in math.js, re-exported unchanged
export { wrap as bracket } from "./text.js";  // re-export one name only, renamed bracket on the way

// JavaScript — main.js: the user knows only index.js
import { add, sub, bracket } from "./index.js";
console.log(add(2, 3), sub(5, 1), bracket("bread"));   // 5 4 [bread]
```

The first two lines are `index.js`; the last two are `main.js`, which imports from `./index.js` only and prints
`5 4 [bread]`.

```rust
// Rust — `pub use`: makes what is defined elsewhere public again, from where it stands
mod math {
    pub fn add(a: i32, b: i32) -> i32 { a + b }
    pub fn sub(a: i32, b: i32) -> i32 { a - b }
}

pub mod api {
    mod text {                                   // hidden inside `api`, without pub: outsiders cannot see it
        pub fn wrap(text: &str) -> String { format!("[{text}]") }
    }

    pub use crate::math::*;                      // the counterpart of export * from "./math.js"
    pub use self::text::wrap as bracket;         // the counterpart of export { wrap as bracket } from "./text.js"
}

fn main() {
    println!("{} {} {}", api::add(2, 3), api::sub(5, 1), api::bracket("bread"));   // 5 4 [bread]
    // println!("{}", api::text::wrap("bread")); // ❌ error[E0603]: module `text` is private
}
```

What the Rust code above does: the `math` module has two public functions. The `api` module does not write a
single function: `text` is a small module hidden inside it, without `pub`, so nobody outside `api` can see it.
The next two lines are `pub use`: `pub use crate::math::*;` re-exports all that is public in `math`;
`pub use self::text::wrap as bracket;` re-exports only `wrap` of `text`, under the new name `bracket`. `main`
writes only `api::…` and prints `5 4 [bread]`. The last line tries to get around `bracket` and use
`api::text::wrap` directly, but `text` is private, so the compiler would report E0603; it has to stay commented
out.

> **💡 Analogy**
> There is a reception desk at the company's front gate. Visitors do not know, and do not need to know, which
> departments the company has: to get a sum, they tell the desk, and the desk passes them on to the mathematics
> department; to get something packed, the desk passes them on to the packing department. The day the company is
> reorganized and the packing department is merged into another one, not a word of what visitors say has to
> change; the only thing that changes is the desk's list of who goes where.
>
> In program terms: the visitor is `main.js` (`main` in Rust); the reception desk is `index.js` (the `api` module
> in Rust); the desk's "passing on" is the re-export, that is `export … from` and `pub use`; the mathematics and
> packing departments are `math` and `text`.

Both sides follow a few of the same rules:

- Only public things can be re-exported. A function in `text.js` that has no `export` cannot be passed on, however
  `index.js` writes it: run `main.js`, and Node reports a `SyntaxError` saying that there is no export called
  `wrap`. In Rust, a `pub use` of a private function makes the compiler report E0603 (`is private`: the function
  is private).
- When two names collide, nobody can use that name. If both files behind an `export *` have an `add`, `index.js`
  has no `add` export any more: `import { add }` fails, and the names that do not clash keep working. Rust is
  exactly the same: when two wildcard lines of `pub use` each bring in an `add`, the compiler first gives a
  warning (ambiguous glob re-exports: the wildcard re-exports are ambiguous); when somebody actually writes
  `api::add`, it follows up with E0659 (`is ambiguous`).
- The `pub` in `pub use` must not be left out. Without it the line is only an ordinary `use`: the short name is
  valid inside its own module only, and `api::add` written by others still gets E0603.

***

## Workspaces vs Monorepos

> **📖 Glossary** (the new faces in this section)
> - **Repository**: the place that holds all the files of a project; when many people work on one project, they
>   share one repository.
> - **Dependency**: code in another package that your project needs.
> - **Link**: point straight at the copy on this machine, without copying or downloading.
> - **Member**: each package of a workspace.
> - **Lockfile**: the file that records the exact version of every dependency. Cargo's is `Cargo.lock`; npm's is
>   `package-lock.json`.
> - **Path dependency**: a dependency whose location on this machine is written straight into the manifest.
> - **`target/` folder**: Cargo's folder inside the project, where everything it builds is put.

A **monorepo** holds many packages in one repository and lets them use each other locally. In npm this
is a *workspace*: the root `package.json` lists folders under `"workspaces"`, and a dependency on one
of those packages (say `"utils": "*"`) is linked, not downloaded. A Cargo **workspace** is the same
idea: a root `Cargo.toml` with a `[workspace]` table — here one with no `[package]` of its own — and
members that are normal packages with their own `Cargo.toml`.

> **💡 Analogy**
> Several people share a flat. Each one has a room of their own and a list of their own belongings (each package's
> own `Cargo.toml`), a list of the tenants hangs by the front door (the root `Cargo.toml`), and everyone shares one
> storage room (the `target/` folder) and one common shopping receipt (`Cargo.lock`, which records which version
> of each thing was actually bought). When a flatmate needs to borrow something, they knock on the next door;
> nobody orders another copy online.
>
> In program terms: the shared flat is the workspace; the list of tenants is the `[workspace]` table of the root
> `Cargo.toml`; each flatmate is a member package; "knocking on the next door" is a path dependency
> (`path = "../utils"`); "buying online" is downloading somebody else's package from the internet.

```toml
[workspace]
members = ["crates/app", "crates/utils"]
resolver = "2"        # Cargo warns without it: no [package] here to read an edition from
```

This root `Cargo.toml` holds only a `[workspace]` table: `members` lists the folders the two members are in.
`resolver` tells Cargo which version of the dependency resolution rules to use (resolving dependencies means
working out which version of each dependency to use, and which features to switch on). Leave the line out, and
Cargo warns, because this file has no `[package]`, and so no `edition` (the set of language rules that Rust renews
every few years) for it to go by.

```text
shop/
├── Cargo.toml           ← the root: only the [workspace] table
├── Cargo.lock           ← one lockfile for all members
└── crates/
    ├── app/             ← a package: Cargo.toml with [package], and src/main.rs
    └── utils/           ← a package: Cargo.toml with [package], and src/lib.rs
```

The picture shows the folder: at the top is the root folder `shop`, with `Cargo.toml` (only a `[workspace]` table)
and `Cargo.lock` (one lockfile shared by all members) in it. The `crates` folder holds two packages: `app` has its
own `Cargo.toml` (with a `[package]` table) and `src/main.rs`; `utils` has its own `Cargo.toml` (also with a
`[package]` table) and `src/lib.rs`.

One member uses another through a **path dependency**, the Rust form of `"utils": "*"`:

```toml
# crates/app/Cargo.toml
[package]
name = "app"
version = "0.1.0"
edition = "2021"

[dependencies]
utils = { path = "../utils" }      # relative to this file; `use utils::…;` works from here on
```

This is the `Cargo.toml` of the package `app`: `[package]` holds the name, the version and the `edition`;
`[dependencies]` (the dependencies) says it wants `utils`, to be found at `../utils` — a path relative to this
file. With this line in place, code in `app` can write `use utils::…;`.

The `edition` here is `2021`, a slightly older edition; the example runs all the same. When you create `app` and
`utils` yourself with `cargo new`, Cargo fills in the current default edition (`2024`) for you; there is no need to
change it back: copy the root manifest as it is.

From the root, `cargo build` and `cargo test` work on every member at once; `-p` picks one package, as in
`cargo run -p app` — the counterpart of `--workspace=app` in npm. All members share one `Cargo.lock` and
one `target/` folder, so dependencies are built once, not once per member.

### Common Mistakes

When a module moves into its own file, almost everyone is stopped once by one of the two errors below.

**Mistake 1: `mod math;` is written, but the file is not where the compiler wants it.**

```rust,ignore
// Rust — ❌ src/main.rs: declares the module math, but src/math.rs does not exist
mod math;

fn main() {
    println!("{}", math::add(2, 3));
}
```

```text
error[E0583]: file not found for module `math`
 --> src/main.rs:2:1
  |
2 | mod math;
  | ^^^^^^^^^
  |
  = help: to create the module `math`, create file "src/math.rs" or "src/math/mod.rs"
  = note: if there is a `mod math` elsewhere in the crate already, import it with `use crate::...` instead
```

You need not read the whole message; look only at the `help:` line: the compiler names the file it wants outright,
`src/math.rs` or `src/math/mod.rs`. Why it fails: `mod math;` is a declaration. It only says "there is a module
called `math`" and carries no content of its own; the content has to be fetched from a file, and when the file is
not where it belongs, the declaration cannot be honoured. The fix: do as the `help` says — create the file there,
or move the file you already have there:

```rust,ignore
// src/math.rs — only the items of the module; no `mod math { … }` wrapper around them
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

This block is the second of two files; the first is the `src/main.rs` above. The two files only compile together,
so this one does not compile on its own. Two more things about file positions are worth remembering:

- The file that `mod x;` is written in decides the path the compiler wants. For example, `mod prices;` in
  `src/shop.rs` asks for `src/shop/prices.rs` (or `src/shop/prices/mod.rs`). Put `prices.rs` under `src/` instead,
  and you get the same E0583, with the right location again in the `help`.
- The other way round: the file is created, but `mod math;` is forgotten. The file is not compiled at all, and
  however you edit it, nothing changes in the program. If `math::add` is used somewhere else, the compiler reports
  E0433 (`cannot find module or crate`), and it tells you outright to add `mod math;`.

**Mistake 2: the function has `pub`, but the module it is in does not.**

```rust,ignore
// Rust — ❌ this code does not compile: `prices` is missing pub
mod shop {
    mod prices {
        pub fn receipt(item: &str) -> String {
            format!("{item}: 5.40")
        }
    }
}

fn main() {
    println!("{}", shop::prices::receipt("bread"));
}
```

```text
error[E0603]: module `prices` is private
  --> src/main.rs:11:26
   |
11 |     println!("{}", shop::prices::receipt("bread"));
   |                          ^^^^^^  ------- function `receipt` is not publicly re-exported
   |                          |
   |                          private module
   |
note: the module `prices` is defined here
  --> src/main.rs:3:5
   |
 3 |     mod prices {
   |     ^^^^^^^^^^
```

Look only at the arrow: it points at `prices` in the path, and the line under it says `private module`; the `note`
further down tells you that the module is defined on line 3. Why it fails: `pub fn` only makes `receipt` visible to
whoever is outside `prices`. But an outsider has to get into `prices` first to see `receipt`, and the door of
`prices` is shut. Every segment of a path must be open to the place the path is written in. The fix: give the
module its `pub` too.

```rust
// Rust — ✅ module and function are both public: every door on the path is open
mod shop {
    pub mod prices {                      // pub added
        pub fn receipt(item: &str) -> String {
            format!("{item}: 5.40")
        }
    }
}

fn main() {
    println!("{}", shop::prices::receipt("bread"));    // bread: 5.40
}
```

### Going Deeper: `import` Runs the Whole File First, `use` Runs Nothing

The examples so far were all "one file uses another file", in one direction only. What happens when two files
`import` each other? JavaScript and Rust give completely different answers, and the reason hides in a difference
that is easy to miss: `use` was said to do what `import` does, but that is only one of the things `import` does,
"bringing names in". A JavaScript `import` really does two things; a Rust `use` does only one of them.

> **💡 Analogy**
> The first way: you ask the HR department for a list. HR says "sure, but by the rules I have to finish all of
> today's preparation before I can give it to you", and one item of that preparation happens to be a form it needs
> from you. Each of you is waiting for the other to finish first, and neither ever does.
>
> The second way: before the company opens, a directory is printed that says plainly which services each
> department offers. When departments need each other, they look it up in the directory; nobody waits for anybody
> to "finish preparing".
>
> In program terms: the first way is JavaScript's `import`, which has to run the other file from top to bottom
> first; the second is Rust's modules: the compiler reads the whole crate first and registers every name, and
> `use` and paths merely look names up in that directory.

Start with the extra thing `import` does. The top-level code of a JavaScript file (everything that is not a function
definition, such as a `console.log`) runs at the moment somebody else `import`s the file, and it runs only once.

```js
// JavaScript — main.js. a.js holds one line only: console.log("a.js ran");
import "./a.js";            // runs a.js only; takes nothing from it
import "./a.js";            // the same file, imported twice

console.log("main.js ran");
```

The first two lines of `main.js` both `import "./a.js"`, without braces in front of the quoted name: that means
"only run this file; take nothing from it". Run `node main.js`, and the screen shows:

```text
a.js ran
main.js ran
```

`a.js ran` appears only once, and before `main.js ran`. In other words, `import` does more than "bring names in":
it first runs that file from top to bottom (that is when the file's top-level code executes), and however many
times the file is imported, it runs only once; whoever comes later gets its results straight away.

Now let two files `import` each other.

```js
// JavaScript — b.js: it and a.js import each other. a.js is three lines:
//   import { greeting } from "./b.js";
//   export const PREFIX = "Hi, ";
//   console.log(greeting);
import { PREFIX } from "./a.js";

export const greeting = PREFIX + "Ada";   // ❌ the moment the file runs, this line needs PREFIX
```

`b.js` brings `PREFIX` in from `a.js`, and then at the top level of the file it defines and exports `greeting`,
whose value is `PREFIX` plus `"Ada"`. But the first line of `a.js` in turn brings `greeting` in from `b.js`. Run
`a.js`: the program has already started when it goes wrong (a runtime error), and this is what Node reports:

```text
ReferenceError: Cannot access 'PREFIX' before initialization
```

What happens is this: `a.js` starts running, and its first line wants to `import` `b.js`, so it stops there and
runs `b.js` first, all of it; the last line of `b.js` needs `PREFIX` at once, but `PREFIX` is not defined until the
second line of `a.js`, and `a.js` is still stuck on its first line. Now write the same relationship in Rust,
deliberately putting `a` first and having it use `b`, which comes after it:

```rust
// Rust — two modules that refer to each other: a uses b's function, b uses a's constant
mod a {
    pub const PREFIX: &str = "Hi, ";

    pub fn run(name: &str) -> String {
        crate::b::greet(name)             // a comes first, and still can use b, which comes after it
    }
}

mod b {
    pub fn greet(name: &str) -> String {
        format!("{}{}", crate::a::PREFIX, name)
    }
}

fn main() {
    println!("{}", a::run("Ada"));        // Hi, Ada
}
```

What the Rust code above does: module `a` holds a public constant `PREFIX` and a public function `run`; `run`
calls the `greet` of module `b`, and `b`'s `greet` in turn uses `a`'s `PREFIX`. Swap the two modules around and the
result is the same: `Hi, Ada` is printed.

The reason is in what a module can hold. A Rust module holds only **declarations**: function definitions,
constant definitions, struct definitions. A declaration does not "run"; it is only registered. The compiler reads
the whole crate from top to bottom first and registers every module and every name (this is the module tree
mentioned earlier), and only then checks the paths inside each function body. So it does not matter who comes
first, and mutual references do not matter either. Once the program runs, the only code executed line by line is
what is in `main`, and the functions `main` calls.

A JavaScript file, by contrast, can hold "commands that run right away", and `import` sets them off. So there is
one habit to remember on each side:

- When you write JavaScript, files that `import` each other should not use each other's things at the top level
  right away; move the use into a function, so that it happens when the function is called. In the example above,
  moving `PREFIX + "Ada"` into a function is enough to make it run.
- When you write Rust, there is no place that "runs automatically at the start of the program". If something should
  happen at the start, write it into `main`, or write it as a function that `main` calls.

> 📌 **See also**: [Ch. 8.1 — Package Management: Cargo vs npm](ch08-1-package-management-cargo-vs-npm.md) covers dependencies, versions and publishing;
> [Ch. 16.2 — Rust Tooling for JavaScript Developers](ch16-2-rust-tooling-ecosystem.md) has more on `cargo doc`.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Split a Program into Modules</strong> (click to expand)</summary>

**Challenge**: This program works, but everything is in one place. Split it into two modules,
`models` and `utils`, without changing what it prints.

```rust
// Rust — the starting point: one block of code
struct WeatherReport {
    city: String,
    temp_celsius: f64,
}

fn report(weather: &WeatherReport) -> String {
    format!("{}: {:.1} °C", weather.city, weather.temp_celsius)
}

fn main() {
    let weather = WeatherReport { city: String::from("Oslo"), temp_celsius: 4.5 };
    println!("{}", report(&weather));    // Oslo: 4.5 °C
}
```

1. `models` gets `WeatherReport`, `utils` gets `report`. Mark with `pub` whatever another module needs.
2. `utils` imports what it needs from `models` with `use`; `main` calls `report` through its own `use`.
3. Write it with inline modules first. Then move each module into its file (`src/models.rs`,
   `src/utils.rs`) and leave only `mod models;` and `mod utils;` in `main.rs` — nothing else changes.

<details>
<summary>🔑 Solution</summary>

```rust
mod models {
    pub struct WeatherReport {
        pub city: String,
        pub temp_celsius: f64,
    }
}

mod utils {
    use crate::models::WeatherReport;    // a module imports what it needs from another module

    pub fn report(weather: &WeatherReport) -> String {
        format!("{}: {:.1} °C", weather.city, weather.temp_celsius)
    }
}

use crate::models::WeatherReport;        // what `main` needs
use crate::utils::report;

fn main() {
    let weather = WeatherReport { city: String::from("Oslo"), temp_celsius: 4.5 };
    println!("{}", report(&weather));    // Oslo: 4.5 °C
}
```

**Key takeaway**: `mod` builds the tree, `pub` opens what other modules need, and every module writes
its own `use` lines. Whether a module is inline or in a file changes no path and no visibility.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Build a Reception Desk Module</strong> (click to expand)</summary>

**Challenge**: In the program below, `main` calls two modules directly. Build them a "reception desk" module `api`:
`main` gets to know only `api`, the other modules stay hidden behind it, and what is printed must not change.

```rust
// Rust — the starting point: main calls weather and formatting directly
mod weather {
    pub fn to_fahrenheit(celsius: f64) -> f64 {
        celsius * 9.0 / 5.0 + 32.0
    }
    pub fn to_celsius(fahrenheit: f64) -> f64 {
        (fahrenheit - 32.0) * 5.0 / 9.0
    }
}

mod formatting {
    pub fn money(amount: f64) -> String {
        format!("${amount:.2}")
    }
}

fn main() {
    println!("{}", weather::to_fahrenheit(100.0));   // 212
    println!("{}", weather::to_celsius(212.0));      // 100
    println!("{}", formatting::money(4.5));          // $4.50
}
```

1. Write a new `pub mod api { … }` that holds `use` lines only, not a single function.
2. With one line of `pub use`, re-export everything that is public in `weather` (hint: the wildcard `*`).
3. With another line of `pub use`, re-export only `money` of `formatting`, under the new name `price`.
4. Move `formatting` whole into `api` (it never needed `pub`). Check that `api::formatting::money(4.5)` written in
   `main` is refused, with E0603.
5. In `main`, write only `api::…`; what is printed is still `212`, `100` and `$4.50`.

<details>
<summary>🔑 Solution</summary>

```rust
mod weather {
    pub fn to_fahrenheit(celsius: f64) -> f64 {
        celsius * 9.0 / 5.0 + 32.0
    }
    pub fn to_celsius(fahrenheit: f64) -> f64 {
        (fahrenheit - 32.0) * 5.0 / 9.0
    }
}

pub mod api {
    mod formatting {                              // hidden inside api: from outside it is reached only through price
        pub fn money(amount: f64) -> String {
            format!("${amount:.2}")
        }
    }

    pub use crate::weather::*;                    // everything public in weather, re-exported
    pub use self::formatting::money as price;     // only one name re-exported, renamed price
}

fn main() {
    println!("{}", api::to_fahrenheit(100.0));    // 212
    println!("{}", api::to_celsius(212.0));       // 100
    println!("{}", api::price(4.5));              // $4.50
}
```

**Key takeaway**: `pub mod` together with `pub use` leaves users one door. The modules behind the door can be moved
and reorganized as you like; the `api::…` that users write does not change by a single character.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Organize Flat Code into Three Levels of Modules</strong> (click to expand)</summary>

**Challenge**: The program below piles the name of a game, a function that decorates text and a function that
introduces a player all at the root, and you cannot tell whose is what. Organize them into three levels: the root,
`game`, and `player` inside `game`. What is printed must not change.

```rust
// Rust — the starting point: everything at the root, and you cannot tell whose is what
const TITLE: &str = "Maze Runner";

fn decorate(text: &str) -> String {
    format!("<<{text}>>")
}

fn intro(name: &str) -> String {
    format!("{}: {name} (100 HP) {}", TITLE, decorate("ready"))
}

fn main() {
    println!("{}", intro("Ada"));    // Maze Runner: Ada (100 HP) <<ready>>
}
```

1. Leave `TITLE` at the root and keep it private. Create a module `game`, move `decorate` into it, and keep that
   private too.
2. Inside `game`, create a sub-module `player`, move `intro` into it and make it a `pub fn`.
3. Replace the hard-coded `100` in `intro` with a constant: define `const MAX_HEALTH: u32 = 100;` in `player` and
   read it through `self::MAX_HEALTH`.
4. Have `intro` fetch `TITLE` through `crate::TITLE` and call `decorate` through `super::decorate`.
5. Make `player` a `pub mod`, or `main` cannot get in: `main` is outside `game`, and private things are visible
   only in their own module and in the modules inside it. `game` needs no `pub`: it is at the root, the same as
   `main`. `main` calls `game::player::intro("Ada")`.
6. Optional: move the inline modules into files. Put `game` into `src/game.rs` and `player` into
   `src/game/player.rs`, and leave only `const TITLE`, `mod game;` and `fn main` in `main.rs`.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — three levels: the root, game, game::player
const TITLE: &str = "Maze Runner";              // stays at the root, private

mod game {                                      // game and main are both at the root: no pub needed, main gets in
    fn decorate(text: &str) -> String {         // game's private helper
        format!("<<{text}>>")
    }

    pub mod player {                            // this pub cannot be left out: main is outside game
        const MAX_HEALTH: u32 = 100;            // player's own private constant

        pub fn intro(name: &str) -> String {
            format!("{}: {name} ({} HP) {}", crate::TITLE, self::MAX_HEALTH, super::decorate("ready"))
        }
    }
}

fn main() {
    println!("{}", game::player::intro("Ada"));    // Maze Runner: Ada (100 HP) <<ready>>
}
```

The answer to step 6 (optional) is three files, so it sits in a `rust,ignore` block and is not compiled here. With
the files in place, `cargo run` prints the same as above:

```rust,ignore
// src/main.rs
const TITLE: &str = "Maze Runner";

mod game;                     // the file src/game.rs

fn main() {
    println!("{}", game::player::intro("Ada"));
}

// src/game.rs — no `mod game { … }` wrapper: write what is inside game, directly
fn decorate(text: &str) -> String {
    format!("<<{text}>>")
}

pub mod player;               // the file src/game/player.rs (not src/player.rs)

// src/game/player.rs — what is inside player; not one path in it changes
const MAX_HEALTH: u32 = 100;

pub fn intro(name: &str) -> String {
    format!("{}: {name} ({} HP) {}", crate::TITLE, self::MAX_HEALTH, super::decorate("ready"))
}
```

**Key takeaway**: moving code from an inline module into a file only changes where it lives: the paths (`crate::`,
`super::`, `self::`) and the visibility stay the same, and the only change is one extra line, `mod game;`, in
`main.rs`.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Document a Module and Share a Helper with `pub(crate)`</strong> (click to expand)</summary>

**Challenge**: The `temperature` module below has not one line of documentation, and its helper `freezing_point`
cannot be used by other modules. Document it, and let the `report` module of the same crate call this helper.

```rust
// Rust — the starting point: no documentation; the helper is private, so other modules cannot use it
mod temperature {
    pub fn to_fahrenheit(celsius: f64) -> f64 {
        celsius * 9.0 / 5.0 + 32.0
    }

    pub fn is_freezing(celsius: f64) -> bool {
        celsius <= freezing_point()
    }

    fn freezing_point() -> f64 {     // the temperature at which water freezes, in Celsius
        0.0
    }
}

fn main() {
    println!("{}", temperature::to_fahrenheit(100.0));    // 212
    println!("{}", temperature::is_freezing(-3.5));       // true
}
```

1. On the line after `mod temperature {`, write one sentence about the whole module with `//!`.
2. Write a `///` documentation comment for `to_fahrenheit`: one sentence on what it does, a blank line, and then an
   example block. The example block is fenced with three backticks; write `text` after the three backticks of the
   first line, and it is only explanatory text (without `text`, in a library crate `cargo test` runs it as a test;
   Chapter 16.2 comes back to this). Give the other two functions a `///` line each too.
3. Make `freezing_point` `pub(crate)`: write `pub(crate)` in front of `fn`.
4. Write a new module `report` that gets the helper with `use crate::temperature::freezing_point;` and offers a
   public function `line() -> String`, returning a line such as `Water freezes at 0 °C`.
5. Have `main` print one more thing: `report::line()`.
6. Run `cargo doc --open`, find `temperature` in the web page, and look at the sentence and the example you wrote.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — a module with documentation comments; the helper is shared with pub(crate)
mod temperature {
    // The next line is a `//!`: it documents the whole module it is in
    //! Temperature conversion: between Celsius and Fahrenheit.

    // The next lines are `///`: they document the function right below, and may carry an example block
    /// Converts Celsius to Fahrenheit.
    ///
    /// ```text
    /// to_fahrenheit(100.0)  →  212
    /// ```
    pub fn to_fahrenheit(celsius: f64) -> f64 {
        celsius * 9.0 / 5.0 + 32.0
    }

    /// Says whether this Celsius temperature is at or below the freezing point.
    pub fn is_freezing(celsius: f64) -> bool {
        celsius <= freezing_point()
    }

    /// The temperature at which water freezes, in Celsius.
    pub(crate) fn freezing_point() -> f64 {
        0.0
    }
}

mod report {
    use crate::temperature::freezing_point;      // pub(crate): a module of the same crate may call it

    pub fn line() -> String {
        format!("Water freezes at {} °C", freezing_point())
    }
}

fn main() {
    println!("{}", temperature::to_fahrenheit(100.0));    // 212
    println!("{}", temperature::is_freezing(-3.5));       // true
    println!("{}", report::line());                       // Water freezes at 0 °C
}
```

**Key takeaway**: `///` documents the thing right below it; `//!` documents the whole module it is in. `pub(crate)`
makes a helper usable everywhere in the same crate; outside the crate, others still cannot touch it.

</details>
</details>

***
