## Project: Build a To-Do Command-Line Tool

> **What you'll learn:** how to combine what you learned before into one complete program: a `Task` struct and a
> `TodoList` struct for the tasks, serde_json to save them to a file `tasks.json` and read them back, thiserror to
> write an error type of your own, `TodoError`, together with a `Result` alias, clap's `Parser` and `Subcommand` to
> read commands such as `todo add "buy groceries"`, `todo list`, `todo done 2` and `todo remove 1`, a `run(cli, path)`
> that does the work, kept apart from the `main` that reads the command line, and unit tests for them.
>
> **Difficulty:** 🟡 Intermediate

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Command-line tool**: a small program that runs in a terminal (a window where you type commands). You type one
>   line, it does one thing, and it prints the result.
> - **Argument and subcommand**: the arguments are the words that follow the command when you run the program; the
>   first word after the tool's name is the subcommand, and it decides what happens this time. In
>   `todo add "buy groceries"`, `add` is the subcommand and `"buy groceries"` is the argument after it (the quotes
>   keep the two words together).
> - **clap and commander**: two packages made for reading and checking command-line arguments. clap is a Rust crate
>   (the counterpart of an npm package), and `Parser` and `Subcommand` are two of its derive macros; commander is the
>   JavaScript one, and it runs on Node.js. You met both packages in Chapter 2, and the subcommand syntax in Chapter 15.
> - **JSON, serde, serde_json**: JSON is a format for writing data in plain text, for example `{"id": 1, "done": false}`;
>   serde and serde_json are the two crates that convert between structs and JSON text (Chapter 15.1).
> - **Struct and error type**: a struct is a type that holds several related pieces of data together (Chapter 5); an
>   error type is the kind of value a function returns when it fails. This chapter defines one as an enum called
>   `TodoError`, and thiserror is the crate that helps you write it. A `Result` alias is a type alias, a short name for
>   a type that is long and often used: the `Result<T>` of this chapter fixes the error type to `TodoError`.
> - **anyhow**: another crate for errors; it holds any error at all, and it is for a program's own use (Chapter 9).
> - **Exit code**: a number a program hands to the system when it ends. 0 means all is well; any other number means
>   something went wrong.
> - **Unit test**: a test that checks one small function (Chapter 14.1).

The tool you build in this chapter is one you can really use. Type `todo add "buy groceries"` and it notes the task
down for you; type `todo list` and it lists the tasks; type `todo done 2` and it marks the second one as done;
type `todo remove 1` and it deletes the first one. Close the terminal, open it again the next day, and the tasks are
still there, because they are all written to a file called `tasks.json`. You see the JavaScript version first, then
rebuild it in Rust step by step.

> **💡 Analogy**
> There is a notebook next to the telephone. When somebody in the family wants something done, they only have to say
> one sentence in a fixed form: "note down: buy groceries", "read it out", "cross out number 2", "tear out number 1".
> There is only one notebook, and after every task it has to be put back where it belongs, or the next person will not
> find it.
>
> In program terms: those sentences in a fixed form are the command line, and the first word of each sentence is the
> subcommand; the notebook is the file `tasks.json`, and the entries written in it are the `TodoList`; putting the
> notebook back after each request is `save` writing the change back to the file; the person who understands the
> sentence and does what it says is the function `run`; the one standing at the door listening to you is clap.

### The JavaScript Version: A To-Do Tool with `commander`

Save the code below as `todo.mjs`, run `npm install commander` first, and you can run it with commands such as
`node todo.mjs add "buy groceries"`. The `import` lines bring in functions from other modules, the way `use` does in
Rust; `node:fs` is the module Node.js comes with, and the functions that read and write files are all in there.

```js
// JavaScript — a to-do tool with commander: one function per subcommand, the tasks are saved in tasks.json
import { Command } from "commander";
import { existsSync, readFileSync, writeFileSync } from "node:fs";

const FILE = "tasks.json";
function load() {                                          // reads all the tasks
  if (!existsSync(FILE)) return [];                        // no such file yet: start from an empty list
  return JSON.parse(readFileSync(FILE, "utf8"));           // read the text, then parse it into a list of tasks
}
function save(tasks) {                                     // write back to the file, two spaces of indentation per level
  writeFileSync(FILE, JSON.stringify(tasks, null, 2));
}
function findTask(tasks, id) {                             // find a task by its number
  const task = tasks.find((task) => task.id === id);
  if (!task) throw new Error(`no task with id ${id}`);     // not found: throw an error
  return task;
}

const program = new Command();
program.command("add <title>").action((title) => {         // registers the subcommand add; <title> is the value that must follow it
  const tasks = load();
  const id = Math.max(0, ...tasks.map((task) => task.id)) + 1;   // 1 more than the largest number so far
  tasks.push({ id, title, done: false });
  save(tasks);
  console.log(`Added ${id}: ${title}`);
});
program.command("list").action(() => {
  for (const task of load()) console.log(`${task.id}. [${task.done ? "x" : " "}] ${task.title}`);
});
program.command("done <id>").action((id) => {
  const tasks = load();
  const task = findTask(tasks, Number(id));                // commander hands over a string by default; turn it into a number yourself
  task.done = true;
  save(tasks);
  console.log(`Done ${task.id}: ${task.title}`);
});
program.command("remove <id>").action((id) => {
  const tasks = load();
  const task = findTask(tasks, Number(id));
  tasks.splice(tasks.indexOf(task), 1);                    // delete this one from the list
  save(tasks);
  console.log(`Removed ${task.id}: ${task.title}`);
});
program.parse();                                           // read the real command line and call the matching subcommand
```

Each `program.command("…").action(…)` registers one subcommand, and `program.parse()` at the end reads the real
command line and calls the one that matches. Every subcommand that changes something follows the same three steps,
`load()`, change the array, `save(tasks)`; `JSON.parse` and `JSON.stringify` are the counterparts of
`serde_json::from_str` and `to_string_pretty` in the Rust version.

Its output is exactly the same as that of the Rust version later on. But try `node todo.mjs done 9` and three problems
show up; in brackets after each one is how the Rust version deals with it:

- When the task is not found, nobody catches the error that `throw` raises: Node prints the line that failed,
  `Error: no task with id 9` and a long stack trace that says where it happened, then ends with exit code 1 (what
  these lines look like varies a little with the version of Node and with where the file is). (Fix: return the
  error in a `Result`.)
- In `node todo.mjs done x`, nobody notices that the `x` is a mistake: `Number("x")` gives `NaN` ("not a number"),
  and the program just reports `no task with id NaN` all the same, without saying that what you typed was not a
  number at all. (Fix: let a parser such as clap check the type.)
- Nowhere does the code say which properties a task has (`id`, `title`, `done`); a mistake shows up only at run
  time. (Fix: write the shape of the data down with structs.)

***

## Building It in Rust

The Rust version is written in three parts: the data and the file, the command-line arguments, and the `run` and
`main` that connect them. The first two parts stand on their own first, so that you can see each one at work; the
last step puts them together into the complete `src/main.rs`. Step 2 and Step 3 are two separate demonstrations, each
with its own `fn main`: each time, replace the whole content of `src/main.rs` with that one block; the two blocks do
not fit in the same file. The `#[derive(…)]` below is a derive macro: an attribute written above a type that means
"compiler, please write this part of the code for me".

### Step 1: Create the Project

Run `cargo new todo`, then `cd todo` to go into that folder. Then use `cargo add` (Chapter 8.1) to put five crates
into `Cargo.toml`, one command each: `cargo add clap --features derive`, `cargo add serde --features derive`,
`cargo add serde_json`, `cargo add thiserror`, `cargo add anyhow`. `derive` is a feature of clap and of serde: only
with it switched on can they generate code from the definition of a struct. All the code of this chapter goes into
`src/main.rs`.

### Step 2: The Data, the File, and the Error Type

First comes every part except the command line. `Task` is one task: its number, its text, and whether it is done.
`TodoList` is the list, and its four methods are exactly what the four subcommands have to do: `add` adds a task,
`done` marks one as done, `remove` deletes one, and `list` lets the caller borrow the whole list to look at. `Task`,
`TodoList` and these four methods together are called the data model: it only takes care of how the data changes; it
prints nothing and knows nothing about the command line. To be saved into a file, it first has to be able to become
text. `Serialize` and `Deserialize`, two derive macros of serde, write the conversion in both directions for you
(Chapter 15.1). What goes into `tasks.json` is a JSON object like this one:
`{"tasks": [{"id": 1, "title": "buy groceries", "done": false}]}` (in the real file every field is on its own line).

Reading and writing a file can fail, so `load` and `save` both return a `Result`. There are several ways to fail, and
each has an error type of its own: a failed read or write gives `std::io::Error`; text in the file that is not
valid JSON gives `serde_json::Error`; and there is a rule of our own, "there is no task with this number". The way of
Chapter 9 is to define an error type of your own that holds all of them. The functions that read and write files are
in `std::fs` in the standard library (the basic code that comes with Rust when you install it); below it is written as
`fs`.

```rust
// Rust — the data, the file, and the error type: every part except the command line
use serde::{Deserialize, Serialize};
use std::{fs, io::ErrorKind, path::Path};
use thiserror::Error;

#[derive(Debug, Serialize, Deserialize)]        // Serialize: task → JSON; Deserialize: JSON → task
struct Task {
    id: u32,
    title: String,
    done: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]   // Default: TodoList::default() returns an empty list
struct TodoList {
    tasks: Vec<Task>,
}

impl TodoList {
    fn add(&mut self, title: &str) -> u32 {
        // the number of a new task = the largest number so far + 1; an empty list starts at 1
        let id = self.tasks.iter().map(|task| task.id).max().unwrap_or(0) + 1;
        self.tasks.push(Task { id, title: title.to_string(), done: false });
        id
    }
    fn done(&mut self, id: u32) -> Option<&Task> {
        let task = self.tasks.iter_mut().find(|task| task.id == id)?;   // not found: return None right away
        task.done = true;
        Some(task)
    }
    fn remove(&mut self, id: u32) -> Option<Task> {
        let index = self.tasks.iter().position(|task| task.id == id)?;  // first find its position in the list
        Some(self.tasks.remove(index))
    }
    fn list(&self) -> &[Task] {
        &self.tasks
    }
}

#[derive(Debug, Error)]
enum TodoError {
    #[error("no task with id {id}")]
    NotFound { id: u32 },
    #[error("could not read or write the task file")]
    Io(#[from] std::io::Error),
    #[error("the task file is not valid JSON")]
    Json(#[from] serde_json::Error),
}

type Result<T> = std::result::Result<T, TodoError>;   // the error type is fixed; from now on only Result<T>

fn load(path: &Path) -> Result<TodoList> {
    // let text = fs::read_to_string(path).unwrap_or_default();   // ❌ cannot read → treated as an empty string: the read error is swallowed
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        // the file is not there yet (first run): start from an empty list; this is not an error
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(TodoList::default()),
        Err(error) => return Err(error.into()),        // any other read error: io::Error → TodoError::Io
    };
    Ok(serde_json::from_str(&text)?)                   // serde_json::Error → TodoError::Json
}

fn save(list: &TodoList, path: &Path) -> Result<()> {
    let text = serde_json::to_string_pretty(list)?;
    Ok(fs::write(path, text)?)                         // written to the file; on failure this is Err(TodoError::Io(…))
}

fn main() -> Result<()> {
    let path = std::env::temp_dir().join("todo-demo-tasks.json");   // a file in the temporary folder
    let _ = fs::remove_file(&path);                    // delete the file the last run left behind
    let mut list = load(&path)?;                       // the file is not there yet: an empty list
    list.add("buy groceries");
    list.add("do homework");
    println!("{}", list.done(2).unwrap().done);        // true
    println!("{}", list.done(9).is_none());            // true — there is no task with id 9
    save(&list, &path)?;
    println!("{}", load(&path)?.list().len());         // 2 — what was written can be read back
    println!("{}", list.remove(1).unwrap().title);     // buy groceries
    println!("{}", TodoError::NotFound { id: 9 });     // no task with id 9 — one message per variant
    fs::write(&path, "not json")?;                     // break the file on purpose
    println!("{}", load(&path).unwrap_err());          // the task file is not valid JSON
    fs::remove_file(&path)?;                           // delete the temporary file when done
    Ok(())
}
```

What the Rust code above does: `main` first reads the file (it does not exist yet, so it gets an empty list), adds
two tasks, tries `done`, saves the list to the file and reads it back, removes a task, and finally breaks the file on
purpose to show how `load` reports the error.

- `add` returns the number of the new task. In the line that computes it, `iter().map(|task| task.id)` is a conveyor
  belt that gives out one number at a time; `.max()` returns an `Option`, and for an empty list there is no "largest",
  so it is `None`; `unwrap_or(0)` replaces `None` with 0. So the new number is "the largest number so far, plus 1",
  and an empty list starts at 1. Note that it counts only the numbers still in the list: once the task with the
  largest number is removed, a new task uses that number again (the test at the end of the file checks exactly this).
- `done` and `remove` return `None` when they cannot find the task: `?` makes the method return right there
  (Chapter 6.1). `find` and `position` are a pair (Chapter 12): one returns the element, the other returns its index,
  and `Vec::remove` removes by position, "the n-th one".
- `done` has to change the list, so it takes `&mut self`; it returns `Option<&Task>`, so the caller can only look at
  the task, not change it again. `remove` returns `Option<Task>`: the task has been taken out of the list, and its
  ownership goes to the caller with it.
- `#[derive(Debug, Error)]` makes thiserror implement the `Error` trait for `TodoError`. `#[error("…")]` gives each
  variant a message, and `{id}` is filled in with the value of the field `id`; the `no task with id 9` and
  `the task file is not valid JSON` that `main` prints are two of them.
- `#[from]` tells `?`: "when you get an error of this kind, put it into this variant". So the two `?` in `save` each
  handle one kind of error, without one line more; the `error.into()` in `load` uses the same conversion.
  `type Result<T> = …` is a type alias (Chapter 9.1): the error type is fixed to `TodoError`, and from now on you only
  write `Result<TodoList>`, `Result<()>`.
- `load` splits "cannot read" into two cases: when the reason (`error.kind()`) is `NotFound`, the file does not exist
  yet — most likely the first run — and it returns an empty list; any other reason is still an error.
  `std::env::temp_dir()` returns the temporary folder of the system (the place for temporary files), and
  `.join("file-name")` appends a file name to it, which gives a path. The example reads and writes such a path, so it
  leaves nothing behind in your project folder; `let _ = fs::remove_file(&path);` deletes the file the last run left
  behind, and the `let _ =` at the start means "I do not care whether it worked".

### Step 3: Command-Line Arguments

```rust
// Rust — clap: one struct describes the whole program, one enum describes all the subcommands
use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
struct Cli {
    #[command(subcommand)]          // this field holds the subcommand
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    Add { title: String },          // todo add "buy groceries"
    List,                           // todo list
    Done { id: u32 },               // todo done 2
    Remove { id: u32 },             // todo remove 1
}

fn main() {
    // try_parse_from: read the arguments from a ready-made list of words instead of the real command line
    let cli = Cli::try_parse_from(["todo", "add", "buy groceries"]).unwrap();
    println!("{:?}", cli.command);                             // Add { title: "buy groceries" }
    let error = Cli::try_parse_from(["todo", "done", "x"]).unwrap_err();
    println!("{error}");                                       // the three lines below (blank line included) are clap's error
}
```

What the Rust code above does: `main` calls `Cli::try_parse_from` twice with two ready-made lists of words; one
succeeds and one fails. commander describes its subcommands with a chain of calls; clap reads the same information out
of the types (you saw both in Chapter 2 and Chapter 15). `Cli` is the struct that describes the whole program, and
`#[derive(Parser)]` makes clap generate the parsing code for it. It has only one field, `command`, and the
`#[command(subcommand)]` above says "what is stored here is a subcommand". `Command` is an enum (it has the same name
as commander's `Command`, but it is not the same thing), and `#[derive(Subcommand)]` makes every variant a subcommand:
`Add { title: String }` matches `todo add "buy groceries"` — the variant's name becomes the lowercase `add`, and the
field `title` takes the one value after it; `List` has no field, so nothing has to follow it. In the complete program,
every variant also has a `///` comment above it, which clap uses as help text.

- `Cli::try_parse_from(["todo", "add", "buy groceries"])` reads the arguments from a ready-made list of words and
  returns a `Result`: `Ok(Cli)` on success, `Err` with clap's error inside on failure. The first word, `"todo"`, is
  the name of the program. `unwrap()` cannot panic, because the successful list of words always follows the rules.
  With `["todo", "done", "2"]` instead, you get `Done { id: 2 }`: `id` is already a number.
- It is used instead of reading the command line directly so that this piece of code gives the same result no matter
  who runs it and how often. What really reads the command line is `Cli::parse()`: when parsing fails it does not
  return an `Err`; it prints the error itself and ends the program, so it appears only in the complete `main` of the
  next step.
- The `Command` that comes back needs a `match` to pick out which variant it is (you saw this in Chapter 15); that is
  how `run` in the next step divides up the work. Compared with commander: there the `id` that comes back is a string
  by default, so you have to write `Number(id)` yourself; here the type of the field is `u32`, so `todo done x` is
  stopped at the parsing step, and what gets printed is the error above.

### Step 4: Putting It All Together

Here is the complete `src/main.rs`. The definitions of the two steps before are put together (the command-line part
now has help text: `about` is the first line of the help, and the `///` comment above each variant describes that
subcommand); the only new things are `run`, `main` and the test module at the end of the file.

```rust
// Rust — src/main.rs: the complete program, with its tests at the end of the file
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::{fs, io::ErrorKind, path::Path};
use thiserror::Error;

type Result<T> = std::result::Result<T, TodoError>;

#[derive(Debug, Error)]
enum TodoError {
    #[error("no task with id {id}")]
    NotFound { id: u32 },
    #[error("could not read or write the task file")]
    Io(#[from] std::io::Error),
    #[error("the task file is not valid JSON")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Serialize, Deserialize)]
struct Task {
    id: u32,
    title: String,
    done: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct TodoList {
    tasks: Vec<Task>,
}

impl TodoList {
    fn add(&mut self, title: &str) -> u32 {
        let id = self.tasks.iter().map(|task| task.id).max().unwrap_or(0) + 1;
        self.tasks.push(Task { id, title: title.to_string(), done: false });
        id
    }
    fn done(&mut self, id: u32) -> Option<&Task> {
        let task = self.tasks.iter_mut().find(|task| task.id == id)?;
        task.done = true;
        Some(task)
    }
    fn remove(&mut self, id: u32) -> Option<Task> {
        let index = self.tasks.iter().position(|task| task.id == id)?;   // first find its position in the list
        Some(self.tasks.remove(index))
    }
    fn list(&self) -> &[Task] {
        &self.tasks
    }
}

#[derive(Parser, Debug)]
#[command(about = "A small to-do tool")]     // about: the first line of the help
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Add a task
    Add { title: String },
    /// List all tasks
    List,
    /// Mark a task as done
    Done { id: u32 },
    /// Remove a task
    Remove { id: u32 },
}

fn load(path: &Path) -> Result<TodoList> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(TodoList::default()),
        Err(error) => return Err(error.into()),
    };
    Ok(serde_json::from_str(&text)?)
}

fn save(list: &TodoList, path: &Path) -> Result<()> {
    let text = serde_json::to_string_pretty(list)?;
    Ok(fs::write(path, text)?)
}

fn run(cli: Cli, path: &Path) -> Result<()> {
    let mut list = load(path)?;
    match cli.command {
        Command::Add { title } => {
            let id = list.add(&title);
            println!("Added {id}: {title}");
        }
        Command::List => {
            for task in list.list() {
                let mark = if task.done { "x" } else { " " };
                println!("{}. [{mark}] {}", task.id, task.title);
            }
            return Ok(());                          // only looking: the list has not changed, so there is nothing to save
        }
        Command::Done { id } => {
            // let task = list.done(id)?;   // ❌ error[E0277]: the `?` operator can only be used on `Result`s, not `Option`s, in a function that returns `Result` (done returns an Option, not a Result)
            let task = list.done(id).ok_or(TodoError::NotFound { id })?;
            println!("Done {}: {}", task.id, task.title);
        }
        Command::Remove { id } => {
            let task = list.remove(id).ok_or(TodoError::NotFound { id })?;
            println!("Removed {}: {}", task.id, task.title);
        }
    }
    save(&list, path)                               // the three subcommands that change the list all end up here
}

fn main() -> anyhow::Result<()> {
    // run without arguments: clap prints the usage and ends the program with exit code 2, so the next two lines never run
    let cli = Cli::parse();
    run(cli, Path::new("tasks.json"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_done_and_remove_work_by_id() {
        let mut list = TodoList::default();
        assert_eq!(list.add("buy groceries"), 1);      // the numbers start at 1
        assert_eq!(list.add("do homework"), 2);
        assert!(list.done(2).unwrap().done);
        assert!(list.done(9).is_none());
        assert_eq!(list.remove(2).unwrap().title, "do homework");
        assert_eq!(list.add("go for a run"), 2);       // the largest number, 2, was removed, so the new task uses 2 again
    }

    #[test]
    fn run_keeps_the_tasks_in_the_file() -> Result<()> {
        let path = std::env::temp_dir().join("todo-test-tasks.json");
        let _ = fs::remove_file(&path);              // delete the file the last run left behind
        let cli = Cli::try_parse_from(["todo", "add", "buy groceries"]).unwrap();   // does not read the real command line
        run(cli, &path)?;
        assert_eq!(load(&path)?.list().len(), 1);
        let cli = Cli::try_parse_from(["todo", "done", "9"]).unwrap();
        assert_eq!(run(cli, &path).unwrap_err().to_string(), "no task with id 9");
        fs::remove_file(path)?;
        Ok(())
    }
}
```

- `run` takes two things: the parsed command and the path of the data file. Each arm of `match cli.command` is one
  subcommand, and the `title` and `id` inside an arm are used directly as variables. The `ok_or` in the `done` and
  `remove` arms turns "not found" (`None`) into an error of our own.
- The `List` arm prints first and then leaves with `return Ok(())`: it only looks, the list has not changed, so
  there is nothing to save. The other three arms all go on down to `save`.
- `main` does only two things: it reads the command line and hands `run` the place of the data file. `tasks.json` is
  a relative path: the program uses the `tasks.json` of the folder it is run in, so go into the project folder before
  you run it. When `run` returns `Err`, `?` makes `main` return `Err` too, the program prints `Error: …`, and it ends
  with exit code 1.
- The `mod tests` at the end of the file is compiled only when you run `cargo test` (Chapter 14.1). The first test
  touches only the data model: the numbers start at 1; `done` returns `None` when it cannot find the task; after the
  task with the largest number, 2, is removed, a new task uses 2 again.
- The second test calls `run`. The command is built with `Cli::try_parse_from`, and the test itself picks the path of
  the data file, `todo-test-tasks.json` in the temporary folder, so the test neither reads the real command line
  nor touches your own tasks. Run `cargo test`, and both test names are followed by `ok`. A test function can also
  return `Result<()>`: when a step in the middle fails, `?` makes the test fail and prints the error.

Type the program into `src/main.rs` and run it in the project folder (the `Compiling`, `Finished` and `Running` lines
that cargo prints itself are not copied here):

```bash
$ cargo run -- add "buy groceries"
Added 1: buy groceries
$ cargo run -- add "do homework"
Added 2: do homework
$ cargo run -- list
1. [ ] buy groceries
2. [ ] do homework
$ cargo run -- done 2
Done 2: do homework
$ cargo run -- remove 1
Removed 1: buy groceries
$ cargo run -- done 9
Error: no task with id 9
```

After the last command, cargo adds one more line of its own, `error: process didn't exit successfully: … (exit code: 1)`
(what is left out is the path of the program and its arguments): that is cargo passing on "the program ended with
exit code 1", not a second error. Every command reads `tasks.json` first; the commands that change the list (`add`,
`done`, `remove`) write it back, so the next run remembers what the previous one did. The first time there is no
`tasks.json` yet, `load` treats that as an empty list, so the first task gets the number 1. From here on, for brevity,
commands like `cargo run -- list` are written simply as `todo list`. Run `todo list` again after `todo done 2`, and the
`[ ]` after the second task has become `[x]`.

Run it without any arguments (`cargo run`) and clap prints the help: the first line is the sentence from `about`,
`A small to-do tool`, then come `Usage: todo <COMMAND>` and the list of subcommands, and the program ends with exit
code 2, so the second line of `main` never runs. The Usage line gives the name of the program file: `todo.exe` on
Windows, `todo` on macOS and Linux (that is where the `hello.exe` of Chapter 2 comes from too).

### Common Mistakes

**Mistake 1: using `?` on an `Option` in a function that returns `Result`.** When `done` cannot find the task, it
returns `None`, but what `run` should return is `Err(TodoError::NotFound { … })`. Put the commented-out line in `run`
above back, delete the line under it, and this is what the compiler says:

```text
error[E0277]: the `?` operator can only be used on `Result`s, not `Option`s, in a function that returns `Result`
  --> src/main.rs:99:37
   |
84 | fn run(cli: Cli, path: &Path) -> Result<()> {
   | ------------------------------------------- this function returns a `Result`
...
99 |             let task = list.done(id)?;
   |                                     ^ use `.ok_or(...)?` to provide an error compatible with `std::result::Result<(), TodoError>`
```

Look only at the arrow: the `^` points at the `?` that is wrong, and the hint already gives the fix. The rule of `?`
is that it can only unwrap the kind of box the function returns: in a function that returns `Result` it works only on
a `Result`, and in a function that returns `Option` only on an `Option` (Chapter 6.1 uses the second kind). So `None`
has to be turned into an error first: `list.done(id).ok_or(TodoError::NotFound { id })?`. `ok_or` turns `None` into
`Err(the error you give it)` and `Some(task)` into `Ok(task)` unchanged, and only then can `?` go on.

**Mistake 2: treating a file that cannot be read as empty.** "If it cannot be read, start from an empty list" is
easily remembered as "if it cannot be read, never mind". The commented-out line in `load` of Step 2 is like that:
`unwrap_or_default()` means "on failure, use the default value of this type instead". Follow that idea (let `load`
return a `TodoList` directly, and use `unwrap_or_default()` for the JSON step too) and the code compiles, runs, and is
even shorter. But break `tasks.json` (cut it down to `{"tasks": [`) and try: `todo list` prints nothing, as if there
were no tasks at all; `todo add "go for a run"` prints `Added 1: go for a run`, and then rewrites the whole file with
only this one task in it. Everything that was written down is gone, and the program does not say a word about it.
The `load` as it is now treats only "there is no such file" as an empty list and returns `Err` for every other
reason: with the same broken file it prints `Error: the task file is not valid JSON` and the reason, ends with exit
code 1, and leaves the file as it is.

### Going Deeper: What Gets Printed on an Error

> **💡 Analogy**
> Something has gone wrong with a parcel, and you go to the counter to ask "what happened to my parcel?". With only
> "it cannot be delivered" you can do nothing; the counter has to be clear: "it cannot be delivered, because the van
> broke down halfway there, because heavy rain closed the road." Only when you are told the reasons layer by layer do
> you know whether to wait, to change the address, or to switch to another company.
>
> In program terms: the first sentence the counter says is our own error message, that is, the `#[error]` of
> `TodoError`; every layer after it is its source — the error behind it, down to the one where the trouble started.

`main` returns `anyhow::Result<()>`, and when something goes wrong, three things happen for you: `Error:` and the
message of the error are printed, then all the sources, and finally the program ends with exit code 1. Try it by
breaking `tasks.json`: open it in a text editor (Notepad on Windows, for example), cut it down to `{"tasks": [`,
save, and run `cargo run -- list`:

```bash
$ cargo run -- list
Error: the task file is not valid JSON

Caused by:
    EOF while parsing a list at line 1 column 11
```

- After `Error:` comes the message of `TodoError::Json`. Under `Caused by:` is what the original `serde_json::Error`
  says: it had read half of a list when the text ran out. The file is left untouched.
- What `run` returns is a `TodoError`; it is the `?` in `main` that turns it into an `anyhow::Error`: almost any error
  type can be converted this way, as long as it implements the `Error` trait, and anyhow keeps the chain of sources for
  you (Chapter 9).
- To decide yourself what is printed and which exit code ends the program, do not let `main` return a `Result`; catch
  the error with `if let Err(error) = run(…)`, print it with `eprintln!` (which writes to standard error, so messages
  for the user do not get mixed into the output), and then call `std::process::exit(1)`. If you take a shortcut and
  write the return type of `main` as our own `Result<()>`, what gets printed on an error is the Debug form,
  `Error: NotFound { id: 9 }`, instead of the sentence in `#[error]`, and the sources are not printed either.

So this program has three exit codes: 0, all is well; 1, an error of the program itself (`todo done 9`, or a broken
file); 2, clap found a mistake in the command (`todo done x`) — then it prints the error itself, and the second line
of `main` never runs at all.

> 📌 **See also**: [Ch. 8.1 — Package Management: Cargo vs npm](ch08-1-package-management-cargo-vs-npm.md) explains
> how to add dependencies and read `Cargo.toml`; [Ch. 9 — Error Handling](ch09-error-handling.md) is where the error
> type of this chapter comes from; [Ch. 14.1 — Testing](ch14-1-testing.md) explains `#[cfg(test)]` and `#[test]`.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: List Only the Tasks That Are Not Done</strong> (click to expand)</summary>

**Challenge**: Add a method `pending` to `TodoList` that returns all the tasks that are not done yet, then print
their numbers.

1. Write the signature as `fn pending(&self) -> Vec<&Task>`: it only reads, so it takes `&self`; the list it returns
   holds `&Task`, that is, borrowed tasks, not copies.
2. Use `iter()` and `filter` to pick out the tasks whose `done` is `false`, and `collect()` at the end (Chapter 12).
   Put in three tasks, one of them done: first print the numbers of the ones that are not done, then print how many
   are left.

<details>
<summary>🔑 Solution</summary>

```rust
struct Task {
    id: u32,
    done: bool,
}

struct TodoList {
    tasks: Vec<Task>,
}

impl TodoList {
    fn pending(&self) -> Vec<&Task> {                 // only borrowed: the elements are &Task, not copies
        self.tasks.iter().filter(|task| !task.done).collect()
    }
}

fn main() {
    let list = TodoList {
        tasks: vec![Task { id: 1, done: false }, Task { id: 2, done: true }, Task { id: 3, done: false }],
    };
    for task in list.pending() {
        println!("{}", task.id);                      // prints 1 first, then 3
    }
    println!("{} tasks left", list.pending().len());  // 2 tasks left
}
```

**Key takeaway**: `collect()` has to know which type to collect into, so the return type `Vec<&Task>` cannot be left
out; what comes back is references, and not a single task is copied.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Add an `undo` Subcommand</strong> (click to expand)</summary>

**Challenge**: Add a subcommand `todo undo 2` to the program of this chapter; it changes the second task back to
"not done".

1. Add a variant `Undo { id: u32 }` to the enum `Command`, with a `///` comment above it as the help text.
2. Add a method `undo` to `TodoList`; it differs from `done` in one place only: it sets `task.done` to `false`. Then
   add an arm `Command::Undo { id } => …` to the `match` in `run`.
3. Add the variant first, without the arm, and compile once: the error is
   ``error[E0004]: non-exhaustive patterns: `Command::Undo { .. }` not covered`` (the `match` is missing a case). Read
   it, then add the arm. The solution below checks only step 1 and the `match` half of step 2: it does not touch the
   list, it only looks at whether the subcommand is recognized correctly.

<details>
<summary>🔑 Solution</summary>

```rust
use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    Done { id: u32 },
    /// Change a task back to not done
    Undo { id: u32 },
}

fn main() {
    for words in [["todo", "done", "2"], ["todo", "undo", "2"]] {
        let cli = Cli::try_parse_from(words).unwrap();
        match cli.command {
            Command::Done { id } => println!("done {id}"),      // done 2
            Command::Undo { id } => println!("undo {id}"),      // undo 2
        }
    }
}
```

**Key takeaway**: a subcommand is simply a variant of the enum. Add one more variant, and the compiler points out
every `match` on it, forcing you to decide what the new command should do.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Refuse an Empty Title</strong> (click to expand)</summary>

**Challenge**: `todo add "   "` (nothing but spaces between the quotes) now adds a task that has no content. Change
the program so that it reports an error instead, and does not use up a number.

1. Add a variant `EmptyTitle` to `TodoError`, with the message `the title must not be empty`.
2. Change the return type of `add` to `Result<u32>`: first remove the whitespace at the start and the end of the title
   with `trim()`; if what is left is empty, return `Err(TodoError::EmptyTitle)`.
3. The line in `run` that calls `list.add(&title)` now returns a `Result`, so add `?` after it. The three
   `list.add(…)` calls in the first test at the end of the file also need `.unwrap()` after them, or `cargo test`
   does not compile. The solution below shows only the parts this exercise is about: the error type has only the new
   variant, and `add` is a stand-alone function whose return type is written out in full.

<details>
<summary>🔑 Solution</summary>

```rust
use thiserror::Error;

#[derive(Debug, Error)]
enum TodoError {
    #[error("the title must not be empty")]
    EmptyTitle,
}

#[derive(Debug)]
struct Task {
    id: u32,
    title: String,
}

fn add(tasks: &mut Vec<Task>, title: &str) -> Result<u32, TodoError> {
    let title = title.trim();                    // remove the whitespace at the start and the end
    if title.is_empty() {
        return Err(TodoError::EmptyTitle);       // an empty title is refused and does not use up a number
    }
    let id = tasks.iter().map(|task| task.id).max().unwrap_or(0) + 1;
    tasks.push(Task { id, title: title.to_string() });
    Ok(id)
}

fn main() {
    let mut tasks = Vec::new();
    for title in ["buy groceries", "   ", "do homework"] {
        match add(&mut tasks, title) {
            Ok(id) => println!("added task {id}"),
            Err(error) => println!("{error}"),   // the title must not be empty
        }
    }
    println!("{:?}", tasks);                     // [Task { id: 1, title: "buy groceries" }, Task { id: 2, title: "do homework" }]
}
```

**Key takeaway**: input from outside (here, the title on the command line) has to be checked. When the check fails,
return an `Err`; the caller picks it up with `?`, and no task without content ever gets into the list.

</details>
</details>

***
