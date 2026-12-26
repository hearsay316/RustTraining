## Package Management: Cargo vs npm

> **What you'll learn:** declare dependencies in `Cargo.toml` and add or remove them with `cargo add` and
> `cargo remove`; read a Cargo version requirement (`"1"`, `"^"`, `"~"`, `"="`); handle `Cargo.lock` the way
> you handle `package-lock.json`; and find the Cargo command behind `npm run`, `npx` and `npm publish`.
>
> **Difficulty:** 🟢 Beginner

You know the workflow from npm: write a package name and a version into a manifest, install it, lock the
versions, run scripts, publish. Cargo has a counterpart for every step; this chapter maps them and points
out where the two tools behave differently.

### Declaring Dependencies: `package.json` vs `Cargo.toml`

```json
{
  "name": "my-app",
  "version": "0.1.0",
  "private": true,
  "dependencies": {
    "lodash": "^4.18.1"
  },
  "devDependencies": {
    "vitest": "^5.1.2"
  }
}
```

```toml
# Cargo.toml — the manifest of the package
[package]
name = "my-app"
version = "0.1.0"
edition = "2024"
publish = false               # like "private": true — `cargo publish` refuses this package

[dependencies]
serde_json = "1.0.157"        # not an exact version: a requirement (see below)

[dev-dependencies]
pretty_assertions = "1.4.1"   # compiled only for the tests, examples and benchmarks of this package
```

`[dependencies]` is the `dependencies` object and `[dev-dependencies]` is `devDependencies`: packages
for the developers of this project only, such as test runners and linters. Two things are new:

- **TOML instead of JSON.** A `[table]` header starts a section; inside it, each line is `key = value`. A
  dependency with options becomes an inline table, like `serde = { version = "1", features = ["derive"] }`.
- **`edition`** says which Rust edition the package is written for; `cargo new` fills in the current one.
  There is no `main` or `exports` field: Cargo finds the library at `src/lib.rs` and the program at
  `src/main.rs` by their names (Chapter 8 explains the layout).

### Adding and Removing Dependencies

```bash
$ npm install lodash              # adds lodash to "dependencies" and installs it
$ npm install --save-dev vitest   # adds vitest to "devDependencies" and installs it
$ npm uninstall lodash            # removes it from package.json and from node_modules
```

```bash
$ cargo add serde_json                # adds serde_json to [dependencies]
$ cargo add --dev pretty_assertions   # adds it to [dev-dependencies]
$ cargo add serde --features derive   # switch a feature on while adding
$ cargo remove serde_json             # removes the line from Cargo.toml
```

- **`cargo add` edits `Cargo.toml`; it downloads and compiles nothing.** The build happens the next time
  you run `cargo build`, `cargo run` or `cargo test`. Cargo has no separate install step: `npm install` on
  its own is closest to `cargo fetch`, which only downloads, while `cargo build` both downloads and compiles.
- **Cargo writes the full number of the newest version**, `"1.0.157"` here; npm puts a `^` in front of
  the number it found. Both lines are ranges. `cargo add serde_json@1.0.100` only moves the lower bound
  of the range (the lock file still takes the newest `1.x`); to pin one version exactly, write the `=`
  yourself: `cargo add serde_json@=1.0.100` writes `serde_json = "=1.0.100"` (next section).
- **Local and git dependencies exist in both tools.** `cargo add my-utils --path ../my-utils` and
  `cargo add my-utils --git https://github.com/user/repo` replace the `"file:../my-utils"` and
  `"github:user/repo"` entries of `package.json`. A third table, `[build-dependencies]`, has no npm counterpart:
  libraries for the build script `build.rs` only, such as a crate that compiles C code (`cargo add --build`).
- **Features** are optional extras that the user of a package switches on, much like an optional peer
  dependency in npm. The author of a crate declares named switches, and you choose among them in the
  dependency line. `serde` needs its `derive` feature for the example further down, so its line carries
  `features = ["derive"]` (the inline table shown above); `cargo add serde --features derive` writes it for you.

### Version Requirements: What `"1"` Means

Both ecosystems use semantic versioning (`MAJOR.MINOR.PATCH`), and `^` and `~` mean the same in both.
A bare version does not:

| You write | npm installs | Cargo accepts |
|---|---|---|
| `1.2.3` | exactly `1.2.3` | `>=1.2.3, <2.0.0` |
| `1.2` | `>=1.2.0, <1.3.0` | `>=1.2.0, <2.0.0` |
| `1` | `>=1.0.0, <2.0.0` | `>=1.0.0, <2.0.0` |
| `^1.2.3` | `>=1.2.3, <2.0.0` | `>=1.2.3, <2.0.0` |
| `^0.2.3` | `>=0.2.3, <0.3.0` | `>=0.2.3, <0.3.0` |
| `~1.2.3` | `>=1.2.3, <1.3.0` | `>=1.2.3, <1.3.0` |
| `=1.2.3` | exactly `1.2.3` | exactly `1.2.3` |

In Cargo a bare version is a **caret requirement** in disguise: `"1.2.3"` and `"^1.2.3"` mean the same
thing, which is why `cargo add` writes no caret. npm is the opposite: a bare full version is an exact
pin, so npm adds the `^` for you. In a `0.x` version the second number is the breaking one, in both
tools: `^0.2.3` (and Cargo's bare `"0.2.3"`) allows up to `0.3.0`, not `1.0.0`. Pre-releases such as
`2.0.0-rc.1` match only a requirement that itself names a pre-release of the same `MAJOR.MINOR.PATCH`.
And in Cargo, avoid `*` ("any version"): crates.io refuses to publish a package that uses it.

### Try It: Add `serde_json` and Use It

Run `cargo add serde_json`, then `cargo add serde --features derive`.

```js
// JavaScript — JSON.parse returns untyped data
const text = '{"id": 7, "name": "Ada", "is_active": true}';
const user = JSON.parse(text);            // any well-formed JSON is accepted
console.log(user.name.toUpperCase());     // ADA
console.log(JSON.stringify(user));        // {"id":7,"name":"Ada","is_active":true}
// JSON.parse("{not json");              // ❌ throws a SyntaxError
```

```rust
// Rust — serde_json turns JSON text into a type you declared, and back
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct User {
    id: u32,
    name: String,
    is_active: bool,
}

fn run() -> Result<(), serde_json::Error> {
    let text = r#"{"id": 7, "name": "Ada", "is_active": true}"#;
    let user: User = serde_json::from_str(text)?;    // the text must fit the struct, or you get an Err
    println!("{} {} {}", user.id, user.name.to_uppercase(), user.is_active);   // 7 ADA true
    println!("{}", serde_json::to_string(&user)?);   // {"id":7,"name":"Ada","is_active":true}
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("invalid JSON: {error}");
    }
}
```

`#[derive(Serialize, Deserialize)]` is what the `derive` feature pays for: the compiler writes the code
that converts between JSON and `User`. JavaScript declares nothing, so a wrong shape is noticed only at
run time; here `from_str` returns an `Err` at once. For "any JSON", parse into `serde_json::Value`.

### Where the Files Go: `node_modules`, `target/` and `Cargo.lock`

npm copies every package your project needs, directly or indirectly, into `node_modules` inside the
project. Cargo does not copy sources into the project: it downloads each crate once per machine, into
`~/.cargo/registry` (`C:\Users\your-name\.cargo\registry` on Windows), and compiles everything into
`target/` in the project: `target/debug/` by default, `target/release/` with `--release`. Like
`node_modules`, `target/` is generated, never committed (`cargo new` adds it to `.gitignore`), and
`cargo clean` deletes it.

`Cargo.lock` does the job of `package-lock.json`. Cargo writes it the first time it resolves your
dependencies — with a recent Cargo that is already `cargo add`, with an older one it is the first build.
It holds one `[[package]]` block per crate in the whole tree with its exact version, source and checksum —
the dependencies of your dependencies included. You never edit it. From then on Cargo keeps using the
recorded versions as long as they satisfy `Cargo.toml`; when you add a dependency, only that part is
resolved again. Two commands matter:

- **`cargo update`** is `npm update`: every crate moves to the newest version its requirement allows;
  `cargo update serde_json --precise 1.0.157` moves one crate to one version that its requirement still allows.
- **`cargo build --locked`** is the closest thing to `npm ci`: the build stops with an error if `Cargo.lock`
  is missing or would change. Use it in CI, where you want exactly the committed versions.

**Libraries and applications.** In both worlds only the lockfile at the top of the tree counts. When your
package is installed as a dependency, its own lockfile is ignored; the ranges in its manifest are all that
the outside world sees. That leads to one rule and one choice:

- **An application** (a binary, a web server, a command-line tool) should always commit its lockfile, so
  that every machine and every CI run builds the same versions. `cargo new` does not ignore `Cargo.lock`.
- **A library** may commit its lockfile or not. The projects that use the library ignore it, so the
  Cargo documentation leaves the decision to you; committing it still makes the library's own builds and
  tests reproducible. npm's documentation recommends committing `package-lock.json` in any case.

### Running Things: `npm run`, `npx` and Their Cargo Counterparts

`npm run <name>` runs an entry of the `scripts` object in `package.json`, such as `"start": "node index.js"`
or `"lint": "eslint ."`. Cargo has no scripts object: its built-in subcommands cover the standard jobs,
and you can add shortcuts as **aliases** in a file named `.cargo/config.toml` inside the project.

```toml
# .cargo/config.toml — project-wide settings for Cargo; aliases live here
[alias]
start = "run"                                 # `cargo start` runs `cargo run`
lint = "clippy --all-targets -- -D warnings"  # `cargo lint` runs clippy with these options
```

```bash
$ npm start              # start and test are so common that `run` may be left out
$ cargo start            # the alias from above
$ cargo run              # builds the binary from src/main.rs if needed, then runs it
$ cargo run --release    # the optimised build, from target/release
$ cargo run -- Ada 42    # everything after -- goes to your program
$ cargo test             # the built-in test runner
```

An npm script can call the binaries of dev dependencies (`eslint`, `vitest`) by name, because npm puts
`node_modules/.bin` on the `PATH` while a script runs. Rust's formatter and linter ship with the toolchain
as `cargo fmt` and `cargo clippy`, so no dev dependency is needed for them. An alias cannot replace a
built-in command: Cargo ignores an alias called `test` or `build` with a warning. Anything typed after
an alias is passed on: `cargo start --release` runs `cargo run --release`.

`npx create-vite my-app` runs the binary of a package once and leaves `package.json` unchanged; `npx`
asks before downloading a package that is not in the project. Cargo has no built-in equivalent. The
nearest command, `cargo install --locked bacon`, is really the counterpart of `npm install -g typescript`
(`--locked` makes the build stick to the versions in bacon's own `Cargo.lock`): it builds the tool from
source, which takes longer than npm's download, and puts it into `~/.cargo/bin` for all projects. To run
something once, clone its repository and use `cargo run` there.

### Registries and Publishing

npm downloads from the npm registry; Cargo downloads from crates.io by default. Both host open-source
packages that anyone can publish to after creating an account. Three differences are worth knowing:

- **Names.** npm has scopes (`@babel/core`); crates.io has one flat namespace, so related crates share a
  prefix instead: `serde`, `serde_json`, `serde_derive`.
- **Documentation.** crates.io links every published version to `docs.rs`, where its API documentation is
  built automatically.
- **Private registries.** Both tools can be pointed to a company-internal registry (`.npmrc` for npm,
  `.cargo/config.toml` for Cargo).

Publishing is one command in both worlds, once you have logged in (`npm login`, `cargo login`) and given
the package a `version` that does not exist yet: neither registry lets you overwrite a published version.
`cargo publish --dry-run` runs every check without uploading, and `"private": true` and `publish = false`
make `npm publish` and `cargo publish` refuse the package.

When a release turns out to be broken, `cargo yank my-crate@1.0.1` hides the version from new projects
but keeps it downloadable, so projects whose `Cargo.lock` already names it keep building.
`npm unpublish my-package@1.0.1` removes the version from the registry, and
`npm deprecate my-package@1.0.1 "broken on Windows"` only prints a warning when it is installed.

### Quick Reference: npm Commands and Their Cargo Equivalents

| Task | npm | Cargo |
|---|---|---|
| Create a project | `npm init` | `cargo new`, `cargo init` |
| Add or remove a dependency | `npm install lodash`, `npm uninstall lodash` | `cargo add serde_json`, `cargo remove serde_json` |
| Install the dependencies | `npm install` | `cargo build` (`cargo fetch` only downloads) |
| Install exactly the locked versions | `npm ci` | `cargo build --locked` |
| Update within the allowed ranges | `npm update` | `cargo update` |
| Show the dependency tree | `npm ls` | `cargo tree` |
| Run and test | `npm start`, `npm test` | `cargo run`, `cargo test` |
| Custom named commands | `"scripts"` in `package.json` | `[alias]` in `.cargo/config.toml` |
| Run a tool once | `npx create-vite` | no built-in equivalent |
| Install a tool for all projects | `npm install -g typescript` | `cargo install bacon` |
| Publish | `npm publish` | `cargo publish` |

> 📌 **See also**: [Ch. 8 — Crates and Modules](ch08-crates-and-modules.md) explains what a package, a library
> and a binary are, and how several packages share one lockfile in a workspace;
> [Ch. 15.1 — Essential Crates for JavaScript Developers](ch15-1-essential-crates-for-javascript-developers.md)
> goes deeper into `serde`; [Ch. 16.2 — Rust Tooling for JavaScript Developers](ch16-2-rust-tooling-ecosystem.md)
> covers clippy, rustfmt, `cargo audit` and the other tools. Official references: [the Cargo Book](https://doc.rust-lang.org/cargo/),
> especially its page on [specifying dependencies](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html),
> and the [semantic versioning guide for npm](https://github.com/npm/node-semver).

***
