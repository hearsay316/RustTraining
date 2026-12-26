## Incremental Adoption Strategy

> **What you'll learn:** the four places Rust can take next to a JavaScript code base — a command-line tool, a
> WebAssembly module, a backend service, a native addon — how to pick a first piece with a clear boundary and
> connect it to its JavaScript callers, how to run the old and the new code side by side, and when not to migrate.
>
> **Difficulty:** 🟡 Intermediate

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Rust and JavaScript**: two programming languages. Rust code is first compiled into a program that runs on its own, and the compiler checks the code before it runs; JavaScript code is read and run as it goes by the browser or by Node.js (the program that runs JavaScript directly on your computer, without opening a browser).
> - **Compile / build**: compiling translates the code people write into instructions the computer can run directly; building is the whole process of turning a project into a program or package you can use, and compiling is its main step.
> - **Migrate**: rewriting a piece of code in another language. In this book, rewriting JavaScript code in Rust.
> - **Incremental adoption**: not rewriting the whole project in one go, but replacing one small piece at a time; finish a piece, make sure it is reliable, then move on to the next.
> - **Code base**: all the source code of a project. The "JavaScript code base" is all the JavaScript code of the project.
> - **Command-line tool**: a small program you start by typing its name on the command line (operating the computer by typing text, with no windows to click in), `node` for example.
> - **Module**: a packaged piece of code that other code can import and use.
> - **WebAssembly**: a format for "compiled programs" that both the browser and Node.js can run. Rust code can be compiled to it, so that functions written in Rust can be called in a web page and in Node.js (Chapter 14).
> - **Backend service**: a program that runs on a server, takes requests and sends data back, such as the part behind a website that handles "log in" and "place an order".
> - **Native addon**: a machine-code module compiled from a language such as Rust. Node.js can load it straight into its own process (a process is a program that is running) and call it like an ordinary function.
> - **Call**: using a function. The caller hands data to the function, and the function hands a result back.
> - **Boundary**: the place where two pieces of code hand things over: it is agreed what this side gives and what that side gives back. How each side is written inside the boundary is its own business.
> - **Side by side**: keeping the old code and the new code around at the same time, feeding them the same input and comparing the results.

Nobody rewrites a running application in one go. Rust enters a JavaScript project one piece at a time: you
pick a small part with a clear boundary, write it in Rust, keep the old code until the new code has proved
itself, and let the two talk across that boundary. This chapter is about the decisions around that work.

First, an analogy.

> **💡 Analogy**
> A restaurant that is still open wants a new kitchen, and it cannot close for the few months the new kitchen
> takes to build. The usual way is to pick one dish, a soup say, and try cooking it in the new kitchen; while
> it is being tried, the old kitchen keeps turning out that soup as usual; only when the two soups taste the
> same is the dish handed over to the new kitchen for good. The other dishes can wait.
>
> In program terms: the restaurant that stays open is the JavaScript project that keeps running; the old
> kitchen is the existing JavaScript code; the new kitchen is the Rust code; the soup is the first small piece
> you picked; "the two soups taste the same" means that the old and the new code give the same result.

## Where Rust Fits

> **📖 Glossary** (terms of this section)
> - **Script**: a program written to get one small job done, usually a short one.
> - **JSON**: a common format for writing data as text; it looks like this: `{"name": "Ada", "id": 1}`. Inside the braces, "key: value" pairs follow one another.
> - **Standard input / output**: the two default channels through which a program exchanges text with the outside world. Standard input is where a program reads by default (text typed on the keyboard, or text passed on by another program); standard output is where it writes by default (the screen, or another program).
> - **CI (continuous integration)**: a routine in which a machine compiles the code, runs the tests and does its checks automatically every time somebody commits code.
> - **Executable**: a file that runs a program directly. On Windows, its file name ends in `.exe`.
> - **npm package and `npx`**: an npm package is a set of code or tools installed with npm (Chapter 8.1); `npx` is a command that comes with npm and runs a tool from an npm package without installing it first.
> - **CPU**: the chip in a computer that does the calculating. Saying that code is "CPU-bound" means its time goes into the computing itself, not into waiting for the network or the disk.
> - **Bundler**: a tool that sorts and merges the many files of a project (the code you wrote, the packages it uses, images and so on) into a few files the browser can load directly. webpack and Vite are both bundlers commonly used in JavaScript projects.
> - **axum**: a web framework for Rust, that is, a toolbox for writing backend services.
> - **HTTP**: the rules by which the browser (or Node.js) and a server talk: one side sends a "request", the other answers with a "response".
> - **`fetch`**: the JavaScript function that sends an HTTP request; think of it as "ask an address for something, then wait for its answer".
> - **Route**: one entrance of a backend service, "requests to `/login` are handled by this piece of code", for example. A backend service has many routes.
> - **Reverse proxy**: the "reception desk" in front of the servers: it looks at the address of every request and decides which of the services behind it gets the request.
> - **Process**: a program that is running on the computer. A process has a piece of memory of its own, and other processes cannot just walk in and touch it.
> - **`napi-rs`**: a set of tools for turning Rust functions into a native addon for Node.js.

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

> **📖 Glossary** (terms of this section)
> - **State**: what a program remembers, the values in its variables. "Shared state" is data that two pieces of code can both change, so that a change on one side affects the other.
> - **Bytes**: the unit in which a computer stores data. In the end, every file is a sequence of bytes.
> - **Argument**: extra information that follows the command when you run a program, the name of the file to process, for example.
> - **Standard error**: a second output channel next to standard output, meant for messages to people, so that they do not get mixed into the data meant for another program.
> - **Exit code**: a number a program hands to its caller when it ends. 0 means success, any other number means something went wrong.
> - **crate**: Rust's "package", the counterpart of an npm package. The program you write yourself is a crate, and so is every library you use (Chapter 8).
> - **clap**: a crate for Rust that reads and checks command-line arguments for you.
> - **serde**: a crate for Rust that converts between structs and text formats such as JSON, in both directions (Chapter 15.1).
> - **anyhow**: a crate for Rust that provides an error type which can hold almost any error (Chapter 9).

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

Two things on the Rust side are visibly different. First, the shape of the data has to be written out:
`struct User` lists the fields every user has, and `#[derive(Deserialize)]` makes serde check the JSON against
this struct — so a record without `is_active` is an error here, not silently taken as `false`. Second, the
argument is written as `Option<PathBuf>`, which means "there may be a file path, or there may be none";
`Args::parse()` makes clap fill in the command-line arguments. The `?` means "if this step goes wrong, hand
the error up to the level above": so `main` returns an `Err`, the program prints `Error: …`, and it ends with
the exit code 1.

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

> **📖 Glossary** (terms of this section)
> - **Child process**: a program that another program starts while it runs. The one that starts it is the parent process, the one that is started is the child process. The parent can wait for the child to finish and then read what it printed.
> - **`spawn` and `execFile`**: two functions Node.js provides for starting a child process.
> - **`PATH`**: the list of directories in which the operating system looks for commands. When a program sits in one of the directories on the list, you can run it by typing its name.
> - **Callback**: a function you hand to someone else so that they call it for you at the right moment.
> - **Promise** (a voucher for "the result comes later"): the JavaScript way of saying "the result is not here yet"; you can tell it "do this once there is a result".
> - **Event loop**: the queueing rule by which Node.js works: it handles one thing at a time, and when one is done it takes the next from the queue.
> - **Shell**: the program that interprets the command line: it understands the command you typed and hands it to the operating system to run.
> - **Synchronous**: standing still and waiting; nothing goes on until the thing is done. "Asynchronous" means not standing there waiting.
> - **Attribute**: a note written inside `#[…]` and attached to a piece of code; it is for the compiler to read, `#[napi]` for example.
> - **Plugin**: a small program that adds a feature to a tool. With it installed, a bundler can do one more thing.
> - **Setting**: an option in the configuration file of a tool.
> - **Target**: the environment a build is made for, "running in a web page in the browser", for example.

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

The call above only took the happy path. A call that really goes into a project has to do two more things
properly: when the data is already in memory, send it through standard input instead of writing a file first;
and when something goes wrong, bring the reason back. The JavaScript below does both in one function, and tries
all three outcomes.

```js
// JavaScript — a complete call: the data goes in through standard input; an error comes back with its reason
import { execFile } from "node:child_process";

function runTool(command, input) {
  return new Promise((resolve, reject) => {
    const tool = execFile(command, (error, stdout, stderr) => {   // called only when the tool has ended
      if (!error) resolve(stdout);                                // exit code 0: the result is in stdout
      else if (error.code === "ENOENT") reject(new Error(`cannot find ${command}`));   // the program could not be started
      else reject(new Error(`${command} ended with exit code ${error.code}: ${stderr.trim()}`));
    });
    tool.stdin.on("error", () => {});     // hand it a function that does nothing: when the tool exits before reading everything, writing to its standard input raises an error; the callback above reports the cause
    tool.stdin.end(input);                // write the data into the tool's standard input, then close it
  });
}

const users = await runTool("inactive", '[{"id": 1, "name": "Ada", "is_active": true}]');
console.log(JSON.parse(users));          // []

try {
  await runTool("inactive", "oops");
} catch (error) {
  console.log(error.message);            // inactive ended with exit code 1: Error: expected value at line 1 column 1
}

try {
  await runTool("no-such-tool", "[]");
} catch (error) {
  console.log(error.message);            // cannot find no-such-tool
}
```

The callback covers three cases: no error, and the result is in `stdout`; `error.code` is `"ENOENT"`, which
means "there is no such program" (the tool is not built, or not on the `PATH`); in every other case `error.code`
is the exit code and the reason is in `error.stderr`, with `trim()` removing the whitespace around it.

With Rust as the caller, the steps are the same: start the program, send text into its standard input, wait for
it to end, then read back everything it wrote.

```rust
// Rust — Rust as the caller: start a program, send text into its standard input, and read back everything it writes
use std::io::Write;
use std::process::{Command, Stdio};

/// The result of one run
#[derive(Debug)]                           // lets it be printed; unwrap_err() in main below requires this
struct Run {
    code: i32,       // the exit code; a program that was killed may have none, which is recorded as -1
    stdout: String,  // the text the program wrote to standard output
    stderr: String,  // the text the program wrote to standard error
}

/// Runs `command` (with the arguments `args`) and sends `input` into its standard input.
/// When starting, sending the input and waiting all worked, the result of the run is returned, whatever the exit code is;
/// only when one of these steps goes wrong does it return an `Err`.
fn run_tool(command: &str, args: &[&str], input: &str) -> Result<Run, String> {
    let mut child = Command::new(command)      // say which program to start; this line does not start it yet
        .args(args)
        .stdin(Stdio::piped())                 // we write to its standard input
        .stdout(Stdio::piped())                // we read its standard output
        .stderr(Stdio::piped())                // we read its standard error too
        .spawn()                               // the real start; Err here when there is no such program
        .map_err(|_| format!("cannot start {command}"))?;

    let mut stdin = child.stdin.take().expect("standard input was just asked for, so it is there");
    stdin.write_all(input.as_bytes()).map_err(|_| format!("cannot write into the standard input of {command}"))?;
    drop(stdin);                               // close standard input: that is how the other side learns "the input is complete"

    let output = child.wait_with_output().map_err(|_| format!("cannot wait for {command} to end"))?;
    Ok(Run {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&output.stdout).to_string(),
        stderr: String::from_utf8_lossy(&output.stderr).to_string(),
    })
}

fn main() {
    // Use node itself as the program being called, so this can be tried without building the tool from Step 1 first.
    // "node -" means: run the text on standard input as a JavaScript program.
    let run = run_tool("node", &["-"], "console.log(40 + 2)").unwrap();
    println!("{} {}", run.code, run.stdout.trim());       // 0 42
    let run = run_tool("node", &["-"], "no_such_function()").unwrap();
    println!("{} {}", run.code, run.stderr.is_empty());   // 1 false — the program started but did not succeed; the reason is in stderr
    println!("{}", run_tool("no-such-tool", &[], "").unwrap_err());   // cannot start no-such-tool (unwrap_err: the result is certainly an Err; take the message out of it)
}
```

What the Rust code above does: `Command::new(command)` only says which program to start; calling `spawn()`
starts it for real. The three `Stdio::piped()` mean that a pipe is connected to each of the program's standard
input, standard output and standard error, for you to write to and read from. `child.stdin.take()` takes over
your end of the standard-input pipe; after writing, `drop(stdin)` closes it, which is the same action as
`tool.stdin.end(input)` on the JavaScript side. `wait_with_output()` waits for the program to end and collects
everything it wrote to standard output and standard error. What comes back is bytes; `String::from_utf8_lossy`
turns them into text as UTF-8, putting a replacement character in for any bytes it cannot decode, so it does
not fail.

This is what the three outcomes of one run look like in the two languages:

| This run | JavaScript: the callback of `execFile` | Rust: what `run_tool` returns |
|---|---|---|
| ends with exit code 0 | `error` is `null`, the result is in `stdout` | `Ok(Run { code: 0, … })`, the result is in `stdout` |
| ends with another exit code | `error.code` is that exit code, the reason is in `error.stderr` | `Ok(Run { code, … })`, `code` is that exit code, the reason is in `stderr` |
| the program could not start | `error.code` is `"ENOENT"` | `Err("cannot start …")` |

When does it become Rust's turn to call another program? Say you want to write the comparison script of Step 3
as a Rust program: `run_tool("node", &["inactive.mjs"], users)` starts the old tool,
`run_tool("inactive", &[], users)` starts the new one, both get the same text, and then the two `stdout`
values are compared.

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
in webpack before 5.109.0, the plugin `vite-plugin-wasm` in Vite 8.0 and older.

***

## Step 3: Run the Old and the New Code Side by Side

> **📖 Glossary** (terms of this section)
> - **Fixture**: a set of inputs kept on purpose so that it can be run again and again, often saved together with the "expected answers".
> - **Traffic**: the requests that users send in.
> - **Environment variable**: a setting value that the operating system keeps for programs to read; a program reads it at run time to decide how to behave.
> - **Feature flag**: a switch inside a program that decides whether "this logic goes through the new code or through the old code".
> - **Production**: the system that real users work with.
> - **Release**: handing a new version of the program over to the users.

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

> **📖 Glossary** (terms of this section)
> - **DOM**: the tree of objects that stands for the web page in the browser; every button and every piece of text on the page is an object on the tree. JavaScript changes the page by changing this tree.
> - **Front-end framework**: a ready-made set of JavaScript code that makes writing a page's interface easier.
> - **Profile**: measuring where a program spends its time while it runs.
> - **Compile time**: the stage where the program is not running yet and the compiler is checking the code.
> - **Prototype**: experimental code written to try out an idea quickly.
> - **`Proxy`**: a JavaScript feature that can intercept the reads and changes made to an object and do something else in between.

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

> **📖 Glossary** (terms of this section)
> - **Toolchain**: the whole set of tools needed to compile and build projects in a language.
> - **Cache**: storing the result computed last time so that it can be used directly next time, instead of computing it again.
> - **Target**: one combination of operating system and CPU, "64-bit Windows", for example. When compiling, you say which target you are compiling for.
> - **Branch**: a parallel copy of the code. You change the code on a branch without touching the main line; putting the changes back onto the main line is called merging.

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

### Common Mistakes

The new code of this chapter talks to the old code across a text boundary, so the two mistakes that come most
easily are both cases of the two sides of the boundary not agreeing on the rules.

**Mistake 1: progress for people written to standard output.**

```rust,ignore
// Rust — ❌ progress for people written to standard output
fn main() {
    let names = ["Grace", "Alan"];
    println!("Halfway through");                                   // ❌ a line for people, but it goes to standard output
    println!("{}", serde_json::to_string(&names).unwrap());    // the result goes to standard output too
}
```

When this program runs on its own, nothing looks wrong: both lines are printed faithfully. But the JavaScript
code that calls it takes standard output to be the result and still does `JSON.parse(stdout)`, and Node throws
an error (only the most important line is quoted below; the wording varies a little between Node versions):

```text
SyntaxError: Unexpected token 'H', "Halfway th"... is not valid JSON
```

`SyntaxError` means "this text does not follow the grammar". What is quoted is the first few characters it
read: the result was supposed to start with `[`, but the line "Halfway through" comes first. The fix is to
replace that `println!` with `eprintln!`: it writes to standard error, so the caller does not read it when it
reads standard output, while you still see the line in the terminal.

**Mistake 2: the field name of the struct does not match the key in the JSON.**

```rust,ignore
// Rust — ❌ the JSON says isActive, the struct says is_active
use serde::Deserialize;

#[derive(Deserialize)]
struct User {
    name: String,
    is_active: bool,            // the Rust habit: all lower case, words joined by underscores
}

fn main() -> anyhow::Result<()> {
    let text = r#"[{"name": "Ada", "isActive": true}]"#;    // camel case, common in JavaScript projects
    let users: Vec<User> = serde_json::from_str(text)?;      // ❌ compiles; only goes wrong here, at run time
    println!("{}", users.len());
    Ok(())
}
```

This code compiles. At run time serde looks for the key `is_active`, following the struct, but the JSON only
has `isActive`, spelled differently; it does not guess for you. So the program prints the line below and ends
with the exit code 1:

```text
Error: missing field `is_active` at line 1 column 34
```

`missing field` means "this key cannot be found". Camel case writes the first word in lower case and starts
every later word with a capital letter (`isActive`). The fix is to tell serde that the names on the two sides
correspond in camel case:

```rust
// Rust — ✅ tell serde: the keys in the JSON are camel case
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]       // is_active matches isActive in the JSON
struct User {
    name: String,
    is_active: bool,
}

fn main() -> anyhow::Result<()> {
    let text = r#"[{"name": "Ada", "isActive": true}]"#;
    let users: Vec<User> = serde_json::from_str(text)?;
    println!("{} {}", users.len(), users[0].is_active);       // 1 true
    Ok(())
}
```

`#[serde(rename_all = "camelCase")]` is the notation used in Chapter 15.1, and it works in both directions:
when reading JSON it recognizes `isActive` as `is_active`; when `Serialize` writes JSON, it also writes
`is_active` as `isActive`, so that the JavaScript side reads the keys it is used to.

### Going Deeper: Start Once, Handle a Batch

Step 2 said that starting a program takes time in itself. First an analogy, to see where this time goes and how
to spend less of it.

> **💡 Analogy**
> You have ordered 50 small things online. If the shop ships them as 50 parcels, you have to go downstairs 50
> times, and each time you wait for the lift, sign for the parcel and unpack it. Shipped in one box, you go
> down once: the signing and unpacking are done a single time, and however many things are in the box, it is
> only a matter of carrying a few more items.
>
> In program terms: going down once for the parcel is starting the tool once (opening a child process);
> waiting for the lift and signing are the cost of starting the program itself; the things in the box, one by
> one, are the lines of data on standard input; the shop packing 50 things into one box is having the tool
> handle a whole batch at once; what you carry back is the lines of results on standard output.

When a program starts to run, the operating system first has to load it into memory and give it a space of its
own before it can start to work. This preparation has nothing to do with the little computing the program has
to do, yet every start does it all over again. So when JavaScript makes 1000 calls of 1 user each, it pays this
cost 1000 times; 1 call of 1000 users pays it once. The price is that the tool has to read in a different way:
it no longer takes standard input as one whole JSON document, but as many lines, one user per line. The
JavaScript side is written accordingly:

```js
// JavaScript — start the tool only once: three users go in, one per line, and the results come back together
import { execFile } from "node:child_process";

const users = [
  { id: 1, name: "Ada", is_active: true },
  { id: 2, name: "Grace", is_active: false },
  { id: 3, name: "Alan", is_active: false },
];

const tool = execFile("inactive-lines", (error, stdout, stderr) => {   // this function is called only after the tool has ended
  if (error) throw new Error(`inactive-lines ended with exit code ${error.code}: ${stderr.trim()}`);
  const lines = stdout.split("\n").filter((line) => line !== "");      // split the text received into lines and drop the empty last one
  for (const line of lines) {
    console.log(JSON.parse(line).name);        // Grace, then Alan
  }
});
tool.stdin.on("error", () => {});   // give it a function that does nothing, only to catch the "cannot write" error (Step 2)
tool.stdin.end(users.map((user) => JSON.stringify(user)).join("\n"));   // one user per line; close it once everything is sent
```

On the Rust side this is the line-by-line version of the same tool. Put it into a new Cargo project (the same
dependencies as in Step 1; this version does not use `clap`, and a recent Cargo may warn `unused dependency`,
meaning "there is a dependency that is not used", which you can leave alone), build it and put it on the
`PATH`. The name used is `inactive-lines`, so that it can sit on the `PATH` next to the tool from Step 1:

```rust
// Rust — the line-by-line version of the same tool: each line that arrives on standard input is one user, handled right there
use serde::{Deserialize, Serialize};
use std::io::{self, BufRead};

#[derive(Deserialize)]
struct User {
    id: u32,
    name: String,
    is_active: bool,
}

#[derive(Serialize)]
struct Inactive {
    id: u32,
    name: String,
}

fn main() -> anyhow::Result<()> {
    for line in io::stdin().lock().lines() {                // hands out one line of standard input at a time; with an empty standard input it does not loop at all
        let user: User = serde_json::from_str(&line?)?;     // line? first takes the text of the line out; this line is exactly one user
        if !user.is_active {
            // to_string: written as one whole line, without line breaks or indentation; println! adds the line break
            println!("{}", serde_json::to_string(&Inactive { id: user.id, name: user.name })?);
        }
    }
    Ok(())
}
```

What the Rust code above does: `io::stdin().lock().lines()` no longer reads standard input in one go; it reads
a line and hands out a line, so that only one line is in memory at a time. `lock()` means "standard input is
being read by me now"; `lines()` comes from the list of abilities `BufRead` (Chapter 10 covered traits), which
is why it has to be brought in with `use`. Reading a line can fail, so `lines()` hands out a `Result` each
time, and `line?` takes the text out of it. As soon as one user is handled, `println!` writes out a line of
result; there is no waiting for all the users to be handled. That is why the JavaScript code prints the two
lines `Grace` and `Alan`. A few points to note:

- **A line must not contain a line break.** `JSON.stringify` writes a line break inside a string as the two
  characters `\n`, so one piece of JSON takes exactly one line and does not run into the next one. But the input
  must not contain empty lines: an empty line is not valid JSON, and the tool fails there with the exit code 1.
- **An error is only noticed at the end.** When line 100 is broken, the results of the first 99 lines have been
  written out all the same, and on the JavaScript side only the final exit code tells you that something went
  wrong — so the `if (error) throw …` in the callback must not be left out.
- **The results come back together.** This way of writing waits until the tool has handled all the input before
  you get a result. To get results while it is still working, you have to start the tool with `spawn` and read
  its standard output piece by piece, which takes much more code than this.
- **It is not always worth doing.** When you handle one or two users at a time, or every call has to answer
  right away, use the way of Step 2; when even one start is too many, it is time to switch to the native addon
  route in the table.

> 📌 **See also**: [Ch. 14 — Unsafe Rust and WebAssembly](ch14-unsafe-rust-and-webassembly.md) builds a module with `wasm-bindgen` and `wasm-pack`;
> [Ch. 15 — Migration Patterns and Case Studies](ch15-migration-patterns-and-case-studies.md) and [Ch. 17 — Capstone Project: Build a URL Shortener API](ch17-capstone-project.md) show the Rust side of a service, and [Ch. 14.1 — Testing](ch14-1-testing.md) covers tests on both sides.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Compare Old and New Code Side by Side</strong> (click to expand)</summary>

**Challenge**: A team wants a new version of a function. The function turns the title of an article into the
piece that goes into the URL, `Hello World` into `hello-world`, for example. The old code, copied as it is, is
the function below: it turns the title into lower case, then replaces every space with a `-` (a hyphen). The new
code has to do two more things: remove the whitespace at the start and at the end, and treat several spaces in a
row as one separator. Write the new function, and a comparison function that shows on which inputs the two give
different results.

```rust
// Rust — the old code, copied as it is
fn old_slug(title: &str) -> String {
    title.to_lowercase().replace(' ', "-")
}
```

1. Write `fn slug(title: &str) -> String`. Hint: `trim()` removes the whitespace at the start and the end,
   `to_lowercase()` makes it lower case, `split_whitespace()` hands out one piece of text at a time (whitespace
   in a row counts as one separator), `collect::<Vec<_>>()` collects the pieces, and `join("-")` comes last.
2. Write `fn compare(inputs: &[&str]) -> usize`: call `old_slug` and `slug` on every input. When the results are
   the same, print `same:` followed by a space and the input; when they differ, print `DIFFERENT:` followed by
   the input, the old result and the new result, and add one to a count. Return the number of differences at
   the end.
3. In `main`, call `compare` with `"hello world"`, `"Hello   World"` (three spaces in the middle) and
   `" Rust is fun "` (one space at the start and one at the end), then print `N differences`.

<details>
<summary>🔑 Solution</summary>

```rust
fn old_slug(title: &str) -> String {           // the old code, copied as it is
    title.to_lowercase().replace(' ', "-")
}

fn slug(title: &str) -> String {
    title
        .trim()                                 // remove the whitespace at the start and the end
        .to_lowercase()                         // everything lower case
        .split_whitespace()                     // one piece of text at a time; whitespace in a row counts as one separator
        .collect::<Vec<_>>()
        .join("-")                              // join the pieces with -
}

fn compare(inputs: &[&str]) -> usize {
    let mut different = 0;
    for input in inputs {
        let (before, after) = (old_slug(input), slug(input));
        if before == after {
            println!("same: {input:?}");
        } else {
            println!("DIFFERENT: {input:?}, the old one is {before:?}, the new one is {after:?}");
            different += 1;
        }
    }
    different
}

fn main() {
    let different = compare(&["hello world", "Hello   World", " Rust is fun "]);
    println!("{different} differences");
}
```

The output:

```text
same: "hello world"
DIFFERENT: "Hello   World", the old one is "hello---world", the new one is "hello-world"
DIFFERENT: " Rust is fun ", the old one is "-rust-is-fun-", the new one is "rust-is-fun"
2 differences
```

**Key takeaway**: this is what makes a side-by-side comparison valuable: the two functions give the same result
on normal input, and the difference only shows in odd cases such as "several spaces" or "spaces at the start and
the end". Collect such inputs before you migrate, so that the differences in the new code are found by you, not
by the users.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: A Check Tool with an Exit Code</strong> (click to expand)</summary>

**Challenge**: The second of the three rules of Step 1 is "the exit code says whether this run succeeded".
Write a check tool for CI: read a list of users (the same data as in Step 1), make the names of the users who
are not active into a JSON list and write it to standard output; when there is not one, end with the exit code
0; when there are names, end with the exit code 1. This way CI only has to look at the exit code to know that
the check did not pass.

1. Reading the command-line arguments, reading the file or standard input and checking the JSON are the same as
   in the tool from Step 1, so copy them; the struct keeps only the two fields `name` and `is_active`.
2. Use `filter` and `map` to collect the names of the users who are not active, write them as a JSON list with
   `serde_json::to_string`, and write that to standard output with `println!` (it prints `[]` when there is
   not one).
3. When the list is not empty, call `std::process::exit(1)`. It means "end the program now, and hand 1 over as
   the exit code".

<details>
<summary>🔑 Solution</summary>

```rust
use clap::Parser;
use serde::Deserialize;
use std::{fs, io::Read, path::PathBuf};

#[derive(Parser)]
struct Args {
    /// A JSON file with the users; standard input when left out
    file: Option<PathBuf>,
}

#[derive(Deserialize)]
struct User {
    name: String,
    is_active: bool,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let text = match args.file {
        Some(path) => fs::read_to_string(path)?,       // a file that is not there is an error: exit code 1
        None => {
            let mut buffer = String::new();
            std::io::stdin().read_to_string(&mut buffer)?;
            buffer
        }
    };
    let users: Vec<User> = if text.trim().is_empty() {
        Vec::new()
    } else {
        serde_json::from_str(&text)?                    // JSON that is not valid is an error too: exit code 1
    };
    let inactive: Vec<&str> = users
        .iter()
        .filter(|user| !user.is_active)
        .map(|user| user.name.as_str())
        .collect();
    println!("{}", serde_json::to_string(&inactive)?);   // when the list is empty, this prints []
    if !inactive.is_empty() {
        std::process::exit(1);                          // hand 1 over as the exit code
    }
    Ok(())
}
```

Copy the `users.json` of Step 1 into this project and run:

```bash
$ cargo run --quiet -- users.json
["Grace","Alan"]
$ echo $?
1
```

`echo $?` prints the exit code of the last command (in PowerShell it is written `echo $LASTEXITCODE`).

**Key takeaway**: the exit code is written for the caller: 0 means success, any other number means failure. When
`main` returns an `Err` the exit code is 1; in a case like this one, "the program is fine, but the check did not
pass", you set the exit code yourself with `std::process::exit`. CI uses it to tell whether a check passed, and
the JavaScript code that calls the tool can read it from `error.code`.

</details>
</details>

***
