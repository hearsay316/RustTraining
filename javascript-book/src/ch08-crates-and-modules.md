## Crates and Modules

> **What you'll learn:** how `mod`, `pub` and `use` replace `export` and `import`, how to move a module
> into its own file (`mod math;` → `src/math.rs` or `src/math/mod.rs`), what the paths `crate::`,
> `super::` and `self::` mean, how `pub(crate)` keeps a helper inside the crate, what a crate and a
> package are, and how a Cargo workspace compares to an npm monorepo.
>
> **Difficulty:** 🟢 Beginner

Every program in this book so far fits into one file. A real project does not: you split the code into
files, hide what other files should not touch, and reuse parts of it in other programs. JavaScript
does this with ES modules and npm packages; Rust does it with **modules**, **crates** and **packages**:
a module groups and hides code, a crate is what the compiler builds in one go, and a package is what you publish.

## Modules: `mod`, `pub` and `use`

### Private until You Say `pub`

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

`wrap` and `STORE` are private, yet `prices` may use both: a private item is visible in its module
**and in every module nested in it**; the other direction is closed. And a path that starts with none of
the three is relative to the current module (or names an external crate), so `crate::` is the safer habit.

### `pub` on Structs, Fields and Enums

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

Outside `models`, a `User` can only be created with `User::new`, and its `token` can be neither read nor
changed. An enum is simpler: `pub enum` makes every variant public; one variant alone cannot be hidden.

### Restricted Visibility: `pub(crate)`

`pub(crate)` is a level between private and `pub`: "visible everywhere in this crate, and nowhere else" —
for helpers that several modules need but outsiders should not call. (`pub(super)` is the same for the
parent module and everything inside it.) JavaScript has nothing like it inside one file. The nearest tool
is the `exports` field of `package.json`: it hides from other packages the files it does not list.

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

1. `mod x;` in `src/main.rs` or `src/lib.rs` loads `src/x.rs` or `src/x/mod.rs`. Both files mean the
   same module; pick one style and stay with it.
2. `mod x;` inside another module loads a file *below* that module: `mod prices;` in `src/shop.rs`
   means `src/shop/prices.rs` or `src/shop/prices/mod.rs`.
3. Nothing else changes, and a file that no `mod` declares is not compiled at all.

***

## Crates vs npm Packages

Three Rust words, from the inside out:

- A **module** is a named group of code inside a crate — everything you have just seen.
- A **crate** is what the compiler compiles in one go: one tree of modules. A *library crate* is
  code for other crates to use; a *binary crate* is a program with a `fn main` — everything `cargo run`
  has run so far.
- A **package** is what you publish and what others depend on: a folder with a `Cargo.toml` and one
  or more crates in it.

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

`pub use` is a **re-export**, Rust's counterpart of `export … from`: it binds a name and makes it public
from where it stands. Two more details trip up almost everyone. `main.rs` and `lib.rs` are two crates,
so the binary uses the library as a stranger would: only through `pub` items, and with `use` and the
package name. And hyphens become underscores — the package `my-app` is `my_app` in a path, because
`my-app` would be a subtraction.

***

## Workspaces vs Monorepos

A **monorepo** holds many packages in one repository and lets them use each other locally. In npm this
is a *workspace*: the root `package.json` lists folders under `"workspaces"`, and a dependency on one
of those packages (say `"utils": "*"`) is linked, not downloaded. A Cargo **workspace** is the same
idea: a root `Cargo.toml` with a `[workspace]` table — here one with no `[package]` of its own — and
members that are normal packages with their own `Cargo.toml`.

```toml
[workspace]
members = ["crates/app", "crates/utils"]
resolver = "2"        # Cargo warns without it: no [package] here to read an edition from
```

```text
shop/
├── Cargo.toml           ← the root: only the [workspace] table
├── Cargo.lock           ← one lock file for all members
└── crates/
    ├── app/             ← a package: Cargo.toml with [package], and src/main.rs
    └── utils/           ← a package: Cargo.toml with [package], and src/lib.rs
```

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

From the root, `cargo build` and `cargo test` work on every member at once; `-p` picks one package, as in
`cargo run -p app` — the counterpart of `--workspace=app` in npm. All members share one `Cargo.lock` and
one `target/` folder, so dependencies are built once, not once per member.

> 📌 **See also**: [Ch. 8.1 — Package Management: Cargo vs npm](ch08-1-package-management-cargo-vs-npm.md) covers dependencies, versions and publishing;
> [Ch. 16.2 — Rust Tooling for JavaScript Developers](ch16-2-rust-tooling-ecosystem.md) has more on `cargo doc`.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Split a program into modules</strong> (click to expand)</summary>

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

***
