## Incremental Adoption Strategy

> **What you'll learn:** the four places Rust can take next to a JavaScript code base — a command-line tool, a
> WebAssembly module, a backend service, a native addon — how to pick a first piece with a clear boundary and
> connect it to its JavaScript callers, how to run the old and the new code side by side, and when not to migrate.
>
> **Difficulty:** 🟡 Intermediate

Nobody rewrites a running application in one go. Rust enters a JavaScript project one piece at a time: you
pick a small part with a clear boundary, write it in Rust, keep the old code until the new code has proved
itself, and let the two talk across that boundary. This chapter is about the decisions around that work.

## Where Rust Fits

Rust can take four kinds of place in a JavaScript project, each with a different boundary.

- **A command-line tool or a build tool.** A program with a job of its own: a script that prepares data, a
  check in CI, a tool for the team. It reads files or standard input and writes to standard output, like any
  Node script, and nothing else depends on its inside — the safest place to start. `cargo build --release`
  gives one executable that starts without Node, and an npm package can ship it, so the team runs it with `npx`.
- **A WebAssembly module.** CPU-bound code inside the browser application or the Node process: image processing,
  compression, parsing. `wasm-pack` builds it into a package the front end imports (Chapter 14, and Step 2 below).
- **A backend service.** A Node service, or one route of it, replaced by a Rust service written with axum
  (Chapters 15 and 17). The boundary is HTTP: JSON in, JSON out. The rest of the back end keeps running and
  calls the new service with `fetch`, or a reverse proxy sends some paths to it.
- **A native Node addon.** A compiled module that Node loads into its own process. With `napi-rs` a Rust
  function becomes a function Node calls directly — no program to start, no network in between — but the
  addon must be built for every operating system and CPU your users have.

***

## Step 1: Start with a Small Piece at a Clear Boundary

A good first piece is:

- **one job**, with data going in and data coming out, and no shared state with the rest of the code;
- **checked by its output**: inputs you can put in a file (text, JSON, bytes), so both can be run and compared;
- **small enough to finish**: a function, a module, one route — not a service with a database;
- **worth the effort, but not critical**: slow, or failing often, but not a disaster when it fails for an hour.

The example is a tool that reports the users who are not active: in Node first, then in Rust, doing the same job.

```js
// JavaScript — the tool in Node: users in, the inactive ones out
import { readFileSync } from "node:fs";

const file = process.argv[2] ?? 0;              // a file name, or 0, the number of standard input
const users = JSON.parse(readFileSync(file, "utf8") || "[]");   // an empty input is an empty list
const inactive = users
  .filter((user) => !user.is_active)
  .map(({ id, name }) => ({ id, name }));       // keep only what the caller needs
console.log(JSON.stringify(inactive, null, 2));
```

```rust
// Rust — the same tool with clap and serde: a file or standard input in, JSON out
use clap::Parser;
use serde::{Deserialize, Serialize};
use std::{fs, io::Read, path::PathBuf};

#[derive(Parser)]
struct Args {
    /// A JSON file with the users; standard input when left out
    file: Option<PathBuf>,           // Option: the argument may be missing
}

#[derive(Deserialize)]
struct User {
    id: u32,
    name: String,
    is_active: bool,                 // a missing key is an error, not false
}

#[derive(Serialize)]
struct Inactive {
    id: u32,
    name: String,
}

fn main() -> anyhow::Result<()> {    // an Err prints "Error: …" and exits with the code 1
    let args = Args::parse();
    let text = match args.file {
        Some(path) => fs::read_to_string(path)?,      // a file that is not there is an error
        None => {
            let mut buffer = String::new();
            std::io::stdin().read_to_string(&mut buffer)?;
            buffer
        }
    };
    let users: Vec<User> = if text.trim().is_empty() {
        Vec::new()                                    // nothing came in: no users
    } else {
        serde_json::from_str(&text)?                  // the shape of every user is checked here
    };
    let inactive: Vec<Inactive> = users
        .into_iter()
        .filter(|user| !user.is_active)
        .map(|user| Inactive { id: user.id, name: user.name })
        .collect();
    println!("{}", serde_json::to_string_pretty(&inactive)?);   // prints [] for an empty input
    Ok(())
}
```

Make a project with these commands (`cargo new` is Chapter 2, `cargo add` is Chapter 8.1):

```bash
$ cargo new inactive
$ cd inactive
$ cargo add clap --features derive
$ cargo add serde --features derive
$ cargo add serde_json
$ cargo add anyhow
```

Save the Rust code as `src/main.rs`, and put `inactive.mjs` and this `users.json` in the project folder:

```json
[ { "id": 1, "name": "Ada", "is_active": true },
  { "id": 2, "name": "Grace", "is_active": false },
  { "id": 3, "name": "Alan", "is_active": false } ]
```

`cargo run --quiet -- users.json` (the `--` ends the arguments of cargo itself) and
`node inactive.mjs users.json` print the same output: a JSON list of the inactive users, each with only `id`
and `name`. `JSON.stringify(value, null, 2)` and `serde_json::to_string_pretty` lay simple data out the same way.

Three rules keep the boundary clean. Only the result goes to standard output — a progress message would break `JSON.parse`;
text for people goes to standard error (`eprintln!`). The exit code says whether it worked: `Ok(())` leaves `main` with the
code 0, an `Err` prints `Error: …` and exits with the code 1 (Chapter 9). And the tool shares nothing with its caller but data.

***

## Step 2: Choose How the Two Sides Meet

Four kinds of boundary connect the two sides. Pick the simplest one that works; the last two need extra tools.

| Route | The Rust code runs … | JavaScript calls it with … | Choose it when … |
|---|---|---|---|
| Child process | in a program of its own | `execFile` or `spawn` | one job per call: a file, a batch, a build step |
| HTTP service | in a server of its own | `fetch` | a Node back end needs it, and a network hop is fine |
| napi-rs addon | inside the Node process | an imported function | the function is called too often to start a program each time |
| wasm-bindgen package | as WebAssembly, in the browser or in Node | an imported function, after loading the module | the code has to run in the browser |

For the tool from Step 1 the child process is enough. `cargo build --release` writes the executable to
`target/release`; put it on the `PATH` or pass its path. The existing JavaScript calls it like this:

```js
// JavaScript — the existing code calls the Rust tool as a child process
import { execFile } from "node:child_process";
import { promisify } from "node:util";

const run = promisify(execFile);                        // the callback style becomes a promise
const { stdout } = await run("inactive", ["users.json"]);   // waits for the tool without blocking the event loop
const inactive = JSON.parse(stdout);                    // the tool's output, like any other JSON
console.log(inactive.map((user) => user.name).join(", "));   // Grace, Alan
```

`execFile` starts the program directly, with no shell. When the tool exits with a code other than 0, the
promise rejects with an error whose `code` is the exit code and whose `stderr` is what the tool printed. Do
not use the synchronous `execFileSync` in a server: it stops the event loop until the tool has exited. And
starting a program takes time, so this route suits one job per call.

An addon looks like ordinary Rust with an attribute on top. This block is not compiled in this book: it needs
the `napi` and `napi-derive` crates, which the examples here do not install.

```rust,ignore
// Rust — a function for napi-rs: the attribute exports it to Node
use napi_derive::napi;

#[napi]
pub fn slugify(text: String) -> String {
    text.to_lowercase().replace(' ', "-")
}
```

After `napi build`, a command of the `@napi-rs/cli` npm package, the crate has become a `.node` file with a TypeScript
declaration next to it, and Node calls `slugify` like any imported function. A WebAssembly module built with `wasm-bindgen`
and `wasm-pack` (Chapter 14) also gives imported functions, and it is the only route whose Rust code runs in the browser.
What a bundler needs depends on the `--target` of `wasm-pack build`. With `--target web`, as in Chapter 14, `init()` fetches
the `.wasm` file, and neither webpack nor Vite needs a setting or a plugin. The default `bundler` target has no `init`:
`import { add } from "./pkg/hello_wasm.js"` is all, and the bundler loads the file. Current releases of both do it out
of the box; older ones fail with an error that names what is missing: the setting `experiments.asyncWebAssembly: true`
in webpack 5 before 5.110, the plugin `vite-plugin-wasm` in Vite 7 and older.

***

## Step 3: Run the Old and the New Code Side by Side

Both versions exist now — the moment to compare them. Collect inputs: real files with the private parts
removed, plus the odd cases — empty, broken, a record with a field missing — and run both versions on each:

```js
// JavaScript — run the old and the new tool on the same files and compare what they print
import { spawnSync } from "node:child_process";
import { readdirSync } from "node:fs";

const run = (command, args) => {
  const result = spawnSync(command, args, { encoding: "utf8" });   // waits until the tool has exited
  return `${result.status}\n${result.stdout}`;                      // exit code and output, as one text
};

const files = readdirSync("fixtures").filter((name) => name.endsWith(".json"));
for (const file of files) {
  const before = run("node", ["inactive.mjs", `fixtures/${file}`]);
  const after = run("inactive", [`fixtures/${file}`]);             // on the PATH, or give its path
  console.log(before === after ? "same" : "DIFFERENT", file);      // "same users.json" when they agree
}
```

With `users.json` and an empty `empty.json` in the folder `fixtures`, the script prints `same` for both. A file that
is not JSON gives `same` too: both tools exit with the code 1 and print nothing. Add a user without
`is_active` and it prints `DIFFERENT`: the Node tool counts that user as inactive, because `!undefined` is
`true`, while the Rust tool refuses the record. That is what the comparison is for: either the Node code
has accepted broken records, or the Rust code is too strict — somebody decides which.

The same method works for the other routes. For a service, record requests and answers as fixtures, or send
every request to the new service as well and log the differences without using its answer; then move a small
share of the traffic, then all of it. For a WebAssembly module or an addon, call both versions from one test
file with the same inputs (testing itself is Chapter 14.1). And keep the old code behind an environment variable
or a feature flag, so that going back is a setting, not a release; remove it only when the new code has run in
production for as long as you decided up front.

***

## When Not to Migrate

A rewrite takes longer than it looks. Leave the code in JavaScript when:

- **The work is waiting, not computing.** A route that spends its time on the database or on other services
  gains nothing from a faster language; fix the query instead.
- **It is the user interface.** The DOM and the front-end frameworks are JavaScript's home (Chapter 1).
- **Nobody measured a problem.** "Rust is faster" is true for many programs and irrelevant for yours until
  a profile shows where the time goes. Measure first, and set the goal before you start.
- **The code changes every day.** Prototypes, scripts and internal tools gain little from checks at compile
  time, and they pay for a compiler that refuses anything it cannot prove.
- **An npm package already does it,** or the code leans on JavaScript's dynamic tricks — `Proxy`, objects
  that change their shape while the program runs — which have no counterpart in Rust.
- **Nobody will maintain the Rust code.** If the one person who learns it may leave, the team inherits code
  nobody can change.

***

## A Rough Plan, and Its Risks

Do not learn Rust on the most critical service. A plan that keeps the risk small has three phases.

| Phase | Rough time | What happens |
|---|---|---|
| Learning | weeks 1–4 | Work through this book with small programs nobody depends on. Write a Rust version of one simple function of your project, on a branch that is never merged. |
| A first tool | weeks 5–8 | A command-line tool or a build step in real use, run side by side with the script it replaces. Two people share the work. |
| A first module or service | from week 9 | A WebAssembly module for one slow function, or one route moved to a Rust service behind a flag, until the new code has proved itself. |

The weeks are a suggestion, not a promise. Four risks come with every phase:

- **One person knows the code.** Let two people write the first pieces together and review every Rust
  change in pairs, while the Rust part is still small.
- **The build gets more complicated.** CI needs the Rust toolchain and a cache for `target/`. WebAssembly
  modules and addons are built for several targets: build them once and publish the results, instead of
  asking every user to install a compiler.
- **The new code behaves differently.** The side-by-side run of Step 3 finds the differences before the
  users do, and the flag puts the old code back with one setting.
- **The scope grows, or the gain does not come.** "While we are at it" turns a small tool into a rewrite of
  the back end; and if the goal set at the start is not met, keep the old code and drop the new one.

> 📌 **See also**: [Ch. 14 — Unsafe Rust and WebAssembly](ch14-unsafe-rust-and-webassembly.md) builds a module with `wasm-bindgen` and `wasm-pack`;
> [Ch. 15 — Migration Patterns and Case Studies](ch15-migration-patterns-and-case-studies.md) and [Ch. 17 — Capstone Project: Build a URL Shortener API](ch17-capstone-project.md) show the Rust side of a service, and [Ch. 14.1 — Testing](ch14-1-testing.md) covers tests on both sides.

***
