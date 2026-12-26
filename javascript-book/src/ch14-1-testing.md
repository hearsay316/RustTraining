## Testing

> **What you'll learn:** how to write tests with `#[test]`, `assert!`, `assert_eq!`, run them with `cargo test`,
> place them in `#[cfg(test)] mod tests` or `tests/`, filter them, test for panics, and replace a mock with a trait.
>
> **Difficulty:** 🟡 Intermediate

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Test**: a small, dedicated piece of code. It takes no part in the normal work of the program; it only checks
>   that another piece of code behaves correctly, as in "call `add(2, 3)`; is the result 5?".
> - **Test framework, test runner**: a program that runs all the tests for you and then reports which ones passed
>   and which ones failed. The test frameworks JavaScript developers use most are Jest and Vitest; Rust's test
>   runner is built into Cargo (Rust's butler tool) and starts with `cargo test`.
> - **Assertion**: a line in a test that says "I claim this holds", such as "the result must equal 5". When an
>   assertion does not hold, the test fails. Rust writes assertions with macros such as `assert!` and `assert_eq!`.
> - **Attribute**: a marker written in `#[…]` above a function or a module, saying what is special about it.
>   `#[test]` means "this is a test function".
> - **Macro**: code that writes code. Anything with a `!` after its name is a macro, such as `assert_eq!`,
>   `format!` and `println!`.
> - **Module**: a group of code with a name. A file is a module, and inside a file `mod name { … }` opens a
>   smaller one. `mod tests` is the small module that holds the tests.
> - **`#[cfg(test)]`**: an attribute that means "include this code only when compiling the tests".
> - **`tests/`**: a folder of a project that holds tests which check the whole library from outside; such tests
>   are called integration tests.
> - **Panic**: what a Rust program does when it finds a bug in itself: it prints a message and the place where it
>   went wrong, then stops. Chapter 9 covered it.
> - **Mock**: a fake part that stands in for the real one while you test. For example, to test a "notify"
>   function you use a fake sender in place of a real network send.
> - **Trait**: a list of abilities that says what a type can do. A type that can do them is said to implement the
>   trait. Chapter 10 covered it.

You know the rhythm from Jest or Vitest: write a test, run it, read the failure, fix the code, run it again. Rust
keeps the rhythm and changes the tools: the runner is built into cargo, assertions are macros, a test is a marked
function.

First, an analogy.

> **💡 Analogy**
> In a factory, every part passes through the hands of a quality inspector before it leaves. The inspector holds a
> checklist, and every line on it says "must be …": the length must be 5 cm, the light must be on once the power
> is on. If one line is not met, the part goes back to be made again. Once the checklist is written, every batch
> is checked against it; nobody has to verify anything from memory.
>
> In program terms: the part is a function you wrote, such as `add`; each "must be …" line on the list is an
> assertion; the whole list is one test; the inspector who goes through the list line by line is the test runner,
> that is, `cargo test`.

### A First Test

First the JavaScript way. This is how Jest does it: `test`, `expect` and `describe` are three functions that Jest
hands to every test file, with no import needed.

```js
// JavaScript — Jest: `test` registers a test (`it` is the same function), `expect` checks, `describe` groups
import { add } from "./math.js";

describe("add", () => {
  test("adds two numbers", () => {
    console.log("checking add");            // Jest and Vitest print this
    expect(add(2, 3)).toBe(5);
  });

  test.each([[0, 0, 0], [10, 32, 42]])("adds %i and %i to %i", (a, b, sum) => {
    expect(add(a, b)).toBe(sum);
  });
});
```

Rust needs no separate test framework. The same two tests, written next to the function they test:

```rust
// Rust — #[test] marks a test function; the assertions are macros
fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;                  // everything from the file above: here, `add`

    #[test]
    fn adds_two_numbers() {
        println!("checking add");  // hidden unless you run with -- --nocapture
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn adds_many_pairs() {         // the test.each counterpart: one loop over a table
        let cases = [(0, 0, 0), (10, 32, 42), (-5, 5, 0)];
        for (a, b, sum) in cases {
            assert_eq!(add(a, b), sum, "add({a}, {b}) should be {sum}");
        }
    }
}

fn main() {
    println!("{}", add(2, 3));     // 5
}
```

What the Rust code above does: `fn add(a: i32, b: i32) -> i32 { a + b }` is the function under test. It adds two
integers and returns the result. Below `#[cfg(test)]`, `mod tests { … }` is a module with two test functions in it,
each with `#[test]` on top. `adds_two_numbers` first prints `checking add`, then asserts "left equals right" with
`assert_eq!(add(2, 3), 5)`. `adds_many_pairs` is the counterpart of JavaScript's `test.each`: `cases` is a small
table with three rows, `for (a, b, sum) in cases` takes each row apart into three numbers, and the assertion runs
once per row. The `fn main` at the end is the real entry point of the program; it calls `add` once and prints 5.

Compare the two: the name of a test is a function name now, not a string; the assertions are macros with a `!`;
the tests live in the same file as the function they test, only grouped into the `tests` module.

- `#[test]` is an **attribute**: a marker in `#[…]` attached to the item below it. The test runner calls
  every function marked this way; `main` does not.
- `assert_eq!(a, b)` is `expect(a).toBe(b)`; `assert!(condition)` checks a `bool`, like
  `expect(condition).toBe(true)`. Both take an optional message at the end, in the style of `format!`:
  `assert!(x > 0, "x must be positive, got {}", x)` — it shows only on failure, so in `adds_many_pairs` it
  names the row to look at.
- `mod tests { … }` does the job of `describe`: it groups the tests in their own **module**, so their names
  stay out of the rest of the file. A test is reported as `tests::adds_two_numbers`.

### Running the Tests

`npm test` runs the `test` script of `package.json`, which starts Jest — or Vitest, which has the same
`test`, `expect` and `describe`, imported from `"vitest"`. Cargo needs no script.

```bash
$ npm test
$ cargo test
```

After cargo's build messages and a `Running` line that names the file with the tests comes the result:

```text
running 2 tests
test tests::adds_many_pairs ... ok
test tests::adds_two_numbers ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

What the output above shows: `running 2 tests` means that 2 tests are being run. Each test gets one line, with `ok`
or `FAILED`; here both lines end in `ok` after `...`, so both tests passed. The last line is the summary: 2 passed,
0 failed.

Rust runs the tests in parallel on several threads, so the order of the lines can change between runs.
`checking add` does not show: the runner captures what a test prints and reveals it only when the test fails — or
with `--nocapture` (see below). When an assertion fails, the report names the test and the file and line, then shows
both values as `left:` (the first argument of `assert_eq!`, what the code produced — Jest's *Received*) and `right:`
(what you expected — *Expected*). A failed assertion is a **panic** (Chapter 9), so the test stops at that line.

***

## Where Tests Live

> **📖 Glossary** (terms of this section)
> - **Unit test**: a test of one function or one module, written next to the code it checks.
> - **`pub`**: the "public" marker. A function or type with `pub` can be used from other files and other modules;
>   one without `pub` can be used only by its own module and by the child modules inside it.
> - **Library**: the part of the code that only provides functions and types and cannot run on its own; it lives
>   in `src/lib.rs`. The program lives in `src/main.rs` and can use the library.
> - **Integration test**: a test that checks several functions or parts as a whole, from outside, once they have
>   been put together.
> - **Documentation test**: example code written in a `///` documentation comment. `cargo test` compiles and runs
>   those too.

The `tests` module goes at the bottom of the file it tests. `#[cfg(test)]` means "compile this module only
when building tests" (Chapter 12.1), so none of the test code ends up in the program you ship.
`use super::*;` imports everything from the surrounding file — `super` is the parent module — and a child
module may use the private items of its parent. That is why these tests can call `add` although it is not
`pub`. Put such a module in every file that has something worth testing; `cargo test` finds them all.

> **💡 Analogy**
> A radio is assembled from many parts. To check whether one capacitor works, you can test it on its own, on the
> bench in the parts workshop. To check "does the whole radio pick up any stations", you have to assemble it
> first, then press the switch and turn the dial from outside.
>
> In program terms: a single part is a function such as `add`, tested where the parts are made (the `tests`
> module at the bottom of the file); that is a unit test. The whole radio is your library. Pressing the switch
> and turning the dial from outside is an integration test in the `tests/` folder, and it can only call the
> things marked `pub`, as a user would.

Bigger tests — several functions working together — get their own files in the `tests` folder. Each file is a
separate program that uses your code from outside: it starts with `use shop::add;` (the library's name, not
`super`), holds bare `#[test]` functions, can only call `pub` items, and needs a library (Chapter 8):

```text
shop/
├── Cargo.toml
├── src/
│   ├── lib.rs          ← the code, with a #[cfg(test)] mod tests at the bottom
│   └── main.rs         ← the program, which uses the library
└── tests/
    └── api.rs          ← integration tests, in their own files
```

`cargo test` prints a `running … tests` block for the unit tests of the library and one for those of the
program, one for each file in `tests/`, and a last one for the **documentation tests**: code blocks inside
`///` comments on the library are compiled and run too, so the examples in your documentation cannot
silently break.

### What an Integration Test Looks Like

The rules alone are not enough, so walk through it once. Run `cargo new shop --lib` to start a project (`--lib`
means "build a library, not a program that runs"). Leave the line `name = "shop"` in `Cargo.toml` as it is: it
is the name of the library. Replace the content of `src/lib.rs` with this:

```rust,ignore
// Rust — src/lib.rs: the library itself. Only functions with pub can be used from outside
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

/// Turns a count and a unit price into a total.
pub fn total(count: i32, price: i32) -> i32 {
    count * price
}
```

What the Rust code above does: this is the library itself. It has only two functions, both with `pub`, so code
outside the library can use them. The `///` line above `total` is a documentation comment (Chapter 3): a note for
the people who use the library.

Next create a folder called `tests` and, inside it, a file called `api.rs`:

```rust,ignore
// Rust — tests/api.rs: an integration test, which calls the library from outside like a user does
use shop::add;                     // shop is the library's name; there is no super here

#[test]
fn adds_two_numbers_from_outside() {
    assert_eq!(add(2, 3), 5);
}

#[test]
fn totals_a_line_item() {
    assert_eq!(shop::total(3, 40), 120);    // a function that was not imported is written with its full name
}
```

What the Rust code above does: the first line, `use shop::add;`, brings `add` in from the library named `shop`.
From outside the library, you can only reach in through the library's name; there is no `super` to write here.
Then come two tests. They look exactly like the unit tests from the start of the chapter, only without a module
around them. The second test does not import `total` with a `use`, so it writes the full name `shop::total`.

These two blocks live in two files, and they compile only inside the same project, so they cannot be dropped
into the Rust Playground as they are. Run `cargo test` in the project; the middle of the output looks like this
(the parentheses really hold a long file path, replaced by `…` here; the path is written the way macOS and
Linux show it, on Windows it is `tests\api.rs`):

```text
     Running tests/api.rs (…)

running 2 tests
test adds_two_numbers_from_outside ... ok
test totals_a_line_item ... ok
```

Before it comes the block for the library's own unit tests (`Running unittests src/lib.rs`), and after it the
block for the documentation tests (`Doc-tests shop`): `lib.rs` has neither, so each says `running 0 tests`. The
middle block is the two integration tests you have just written. Their names have no `tests::` in front, because
they are not inside a module; and they need no `#[cfg(test)]`, because the files in `tests/` are never part of
the program — only `cargo test` compiles them. For now there are no documentation tests either; as soon as you
put an example in a `///` documentation comment, it counts as a test and shows up in the last block.

***

## Choosing and Configuring Tests

> **📖 Glossary** (terms of this section)
> - **Argument**: extra text written after a command to say how to run it this time. In `cargo test pairs`,
>   `pairs` is the argument.
> - **Filter**: a piece of text. Only the tests whose full name contains it run.

Everything after `--` goes to the test program, not to cargo — `npm test -- --watch` passes a flag on the
same way.

```bash
$ cargo test pairs                    # only the tests whose full name contains "pairs"
$ cargo test adds_two -- --nocapture  # also show what a passing test prints
```

The first command takes a piece of text as a **filter**: only the tests whose full name contains it run; the
others are counted as `filtered out`. The second also shows what a passing test prints: `checking add`.

The `--` in the middle cannot be left out. Written as `cargo test --nocapture`, cargo takes `--nocapture` for one
of its own arguments and reports `unexpected argument '--nocapture' found`; the error also has a tip that shows
you the `-- --nocapture` form.

Jest has `expect(() => greet("")).toThrow("name must not be empty")`: the test passes only if the function
throws. `#[should_panic]` says the same in Rust — an attribute can change what counts as passing:

> **💡 Analogy**
> Some parts are themselves alarms: the moment they find a defective piece, they must go off. To check such a
> part, the inspector has to feed it a defective piece on purpose and see whether it goes off. Only when it does
> is the alarm approved.
>
> In program terms: the alarm is the function under test, `greet`; the defective piece fed in on purpose is the
> empty string `""`; going off is the panic; the demand that it must go off is `#[should_panic]`.

First the Jest way:

```js
// JavaScript — toThrow: the arrow function in the parentheses must throw, and the error message must contain that text
function greet(name) {
  if (name === "") {
    throw new Error("name must not be empty");
  }
  return `Hello, ${name}!`;
}

test("refuses an empty name", () => {
  expect(() => greet("")).toThrow("name must not be empty");
});
```

Rust does not split the action into two steps; it uses one attribute instead:

```rust
// Rust — #[should_panic] marks a test that passes only if the function panics
#[allow(dead_code)]             // only the tests call greet; no "never used" warning in cargo build
fn greet(name: &str) -> String {
    if name.is_empty() {
        panic!("name must not be empty");
    }
    format!("Hello, {}!", name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "name must not be empty")]
    fn refuses_an_empty_name() {
        greet("");
    }
}

fn main() {}    // in the real program, greet is called from here
```

What the Rust code above does: `greet` takes a name. If the name is empty (`name.is_empty()`), it calls `panic!`
with the message `name must not be empty`; otherwise it builds a greeting with `format!("Hello, {}!", name)` and
returns it. The test `refuses_an_empty_name` carries two attributes: `#[test]` and
`#[should_panic(expected = "name must not be empty")]`. It does just one thing: it calls `greet("")` with the empty
string. The function panics, and the message contains the expected text, so the test passes.

`expected = "…"` demands that the panic message contains that text; without it, any panic would pass the
test. `#[allow(dead_code)]` only silences a warning: the tests call `greet` but `main` does not, so a plain
`cargo build` would report the function as never used. To leave a test out as `test.skip(…)` does, put
`#[ignore]` above it: compiled, but not run.

Know the opposite case too: when the function should panic but does not, the test fails just the same. Delete
the `panic!` line in `greet` above and run `cargo test`; the report says `note: test did not panic as expected`.
Jest behaves the same: when the function does not throw, Jest reports `Received function did not throw`. There
is one more kind of failure: the function panics, but the text in `expected` is not in the message, even if only
one letter differs. Then the report says `panic did not contain expected string`, and the two lines under it,
`panic message:` (the real message) and `expected substring:` (the text you wrote), show you at a glance where
they differ.

***

## Mocks Become Traits

> **📖 Glossary** (terms of this section)
> - **Dependency**: other code that your code needs; it can be a package someone else wrote or another file of
>   your own project.
> - **Trait object (`dyn Trait`)**: a value of which you know only that it can do what the trait lists, not
>   which type it really is. `&dyn Sender` is a reference (a borrow) to such a value. Chapter 10 covered it.

Jest replaces a dependency with `jest.fn()` or `jest.mock("./sender.js")`; Vitest has `vi.fn()` and
`vi.mock()`. Rust has no built-in way to swap a module. Instead, the code says what it needs as a **trait**,
and the test supplies its own implementation of that trait.

> **💡 Analogy**
> When a film is shot, a stunt double performs the dangerous moves. The director does not care who is in the
> costume, only that the person can do what the role calls for: ride a horse, take a fall. On the shooting day
> the lead actor steps in; at the rehearsal the double takes over, and "how do we shoot this scene" can still
> be checked.
>
> In program terms: the director is the function `notify`; "what the role calls for" is the trait `Sender` (the
> list of abilities); the lead actor is the real `Sender` implementation that sends the messages; the stunt
> double is `FakeSender` in the tests. `notify` knows only the list of abilities, not who is playing the part,
> so the double can step in.

```js
// JavaScript — jest.fn() stands in for the real sender; the call is checked afterwards
function notify(sender, name) {
  return sender.send(`Hello, ${name}`);
}

test("notifies the user", () => {
  const send = jest.fn(() => "ok");
  expect(notify({ send }, "Ada")).toBe("ok");
  expect(send).toHaveBeenCalledWith("Hello, Ada");
});
```

```rust
// Rust — the trait is the seam; the test writes a fake implementation of it
#[allow(dead_code)]             // only the tests use Sender and notify (same reason as greet above)
trait Sender {
    fn send(&self, message: &str) -> String;
}

#[allow(dead_code)]
fn notify(sender: &dyn Sender, name: &str) -> String {
    sender.send(&format!("Hello, {}", name))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeSender;                                   // no network, a fixed answer

    impl Sender for FakeSender {
        fn send(&self, message: &str) -> String {
            assert_eq!(message, "Hello, Ada");           // the toHaveBeenCalledWith check
            "ok".to_string()
        }
    }

    #[test]
    fn notifies_the_user() {
        assert_eq!(notify(&FakeSender, "Ada"), "ok");
    }
}

fn main() {}
```

What the Rust code above does: `trait Sender { … }` is a list of abilities with just one item on it, `send`: take a
message, return a string. The first parameter of `notify` is `&dyn Sender`; `notify` builds the message, hands it to
`sender.send(…)`, and returns the string it gets back. Inside the test module, `FakeSender` is defined (a struct
that stores nothing), and `impl Sender for FakeSender` tells Rust "the fake can do what the list asks for": its
`send` first asserts that the message it received is `"Hello, Ada"`, then answers `"ok"`. The test
`notifies_the_user` calls `notify` with this fake and asserts that the result is `"ok"`.

`notify` takes the trait as a parameter instead of finding the sender itself — the same pass-it-in design as
the JavaScript function. `&dyn Sender` means "a reference to any type that implements `Sender`" (Chapter 10).
`FakeSender` exists only while testing, because it is declared inside the test module. A fake that must
remember every call needs mutable state (the messages it received, say), and behind a method that only gets
`&self` that state goes in a `RefCell` (Chapter 7.1); `mockall` can write such fakes for you.

### A Fake That Keeps a Record

The `FakeSender` above does one fixed thing: it checks one fixed message and answers `"ok"`. Jest's `jest.fn()`
also records every call, to be checked once the function has run. To check in one test "how many calls were
made, and what was sent each time", the fake needs such a record. First the JavaScript way:

```js
// JavaScript — jest.fn() records every call; the test checks that record after the function has run
function notifyAll(sender, names) {
  return names.map((name) => sender.send(`Hello, ${name}!`));
}

test("notifies every user", () => {
  const send = jest.fn(() => "ok");

  const replies = notifyAll({ send }, ["Ada", "Grace", "Linus"]);

  expect(replies).toEqual(["ok", "ok", "ok"]);
  expect(send).toHaveBeenCalledTimes(3);
  expect(send.mock.calls).toEqual([["Hello, Ada!"], ["Hello, Grace!"], ["Hello, Linus!"]]);
});
```

Rust has no `jest.fn()`; the fake has to keep that record itself:

```rust
// Rust — one trait, two implementations: the one that does the real work, and a fake that keeps a record
trait Sender {
    fn send(&self, message: &str) -> String;
}

struct ConsoleSender;            // the lead actor: prints the message in place of "really sending it"

impl Sender for ConsoleSender {
    fn send(&self, message: &str) -> String {
        println!("sent: {message}");
        "ok".to_string()
    }
}

fn notify_all(sender: &dyn Sender, names: &[&str]) -> Vec<String> {
    let mut replies = Vec::new();
    for name in names {
        replies.push(sender.send(&format!("Hello, {}!", name)));
    }
    replies
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;              // only the tests need it, so it is imported here

    struct RecordingSender {
        sent: RefCell<Vec<String>>,      // the record: every message this fake received
    }

    impl Sender for RecordingSender {
        fn send(&self, message: &str) -> String {
            self.sent.borrow_mut().push(message.to_string());   // write down one entry
            "ok".to_string()
        }
    }

    #[test]
    fn notifies_every_user() {
        let sender = RecordingSender { sent: RefCell::new(vec![]) };
        let replies = notify_all(&sender, &["Ada", "Grace", "Linus"]);

        assert_eq!(replies, ["ok", "ok", "ok"]);            // three replies: send was called three times
        assert_eq!(*sender.sent.borrow(), ["Hello, Ada!", "Hello, Grace!", "Hello, Linus!"]);
    }
}

fn main() {
    println!("{:?}", notify_all(&ConsoleSender, &["Ada"]));   // prints sent: Hello, Ada! first, then ["ok"]
}
```

What the Rust code above does: `ConsoleSender` is the lead actor, the implementation that does the real work. Its
`send` prints the message to the screen, in place of "really sending it", and then answers `"ok"`. `notify_all`
takes a `&dyn Sender` and a list of names, calls `sender.send(…)` once for each name, and collects the answers in a
`Vec` to return. It neither knows nor cares who is on the other side, lead actor or double. In the test module,
`RecordingSender` is the double. It has one field, `sent`: the record, a list of strings kept in a `RefCell`. Its
`send` first opens the record with `borrow_mut()` and writes the message down, then answers `"ok"`. The test
`notifies_every_user` makes the fake with an empty record, calls `notify_all`, and in the end checks two things: the
answers are three `"ok"`s, which does the job of `toHaveBeenCalledTimes(3)`; and the record holds `"Hello, Ada!"`,
`"Hello, Grace!"` and `"Hello, Linus!"`, one message per name, which does the job of checking `send.mock.calls`. The
`fn main` at the end calls `notify_all` with the lead actor and one name; running the program prints
`sent: Hello, Ada!` and then `["ok"]`.

Why does the record sit in a `RefCell`? Because the `send` method the trait asks for gets `&self`, a shared
reference, so it may not change what is inside the struct. `RefCell` is made for this: its `borrow_mut()` opens
the list inside for changes, and the borrowing rules are checked at runtime (while the program is running)
instead of at compile time. The other way is to change the trait's method to `fn send(&mut self, …)`; then the
fake needs no `RefCell`, at the price that the caller must hold a mutable reference (`&mut`). The fakes
`mockall` generates for you do the same thing: they keep a record inside and update it on every call.

***

## Async Tests

> **📖 Glossary** (terms of this section)
> - **Async**: start something and do not stand still waiting for it; come back and handle it when it has a
>   result. To wait for the result of an `async fn`, you write `.await`. Chapter 13.1 covered it.
> - **Runtime**: the "front desk" that keeps async tasks moving forward. Rust's standard library does not ship
>   one; the `tokio` crate is the usual choice. Chapter 13.1 covered it.
> - **`[dev-dependencies]`**: the section of `Cargo.toml` that lists the crates used only while developing and
>   testing; npm's `devDependencies`. Chapter 8.1 covered it.
> - **Property-based testing**: instead of a few fixed sets of inputs, the program generates many random inputs
>   to try; after it finds a failure, it shrinks the input automatically to the smallest set that still fails.

An `async fn` is tested the same way; only the attribute changes: `#[tokio::test]` gives the test its own
single-threaded runtime. A project that needs tokio only for its tests adds it under
`[dev-dependencies]` (Chapter 8.1) with `features = ["macros", "rt-multi-thread"]`.

```rust
// Rust — #[tokio::test] lets a test use .await, as Jest does for test("…", async () => { … })
#[allow(dead_code)]             // only the tests call it (same reason as greet above)
async fn fetch_title() -> String {
    String::from("Rust for JavaScript Programmers")      // stands in for a network request
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn title_is_loaded() {
        let title = fetch_title().await;
        assert!(title.starts_with("Rust"));
    }
}

fn main() {}    // in the real program, main is async too and calls fetch_title
```

What the Rust code above does: `fetch_title` is an `async fn`. Here it does not touch the network; it returns a
fixed book title straight away, standing in for a real network request. The test `title_is_loaded` is `async` too,
and the attribute on it is `#[tokio::test]`; it waits for the result with `fetch_title().await`, then asserts with
`assert!` that the title starts with `Rust`.

For larger projects: crates such as `rstest` give you one test per table row again, and `proptest` does
property-based testing like fast-check — random inputs, shrunk to the smallest one that fails.

### Common Mistakes

**Mistake 1: the `#[test]` above the test function is missing.**

This is the easiest one to make: the test is written, but `#[test]` is missing. The program below compiles and
runs, yet `cargo test` runs no test at all.

```rust
// Rust — ❌ the #[test] above the test function is missing
fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    // ❌ the function below has no #[test]: it is just an ordinary function. Fix: add a line #[test] above it
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 5);
    }
}

fn main() {
    println!("{}", add(2, 3));       // 5
}
```

Save the program above as the `src/main.rs` of a new project and run `cargo test`: a **warning** (the compiler's
reminder, which does not fail the build) comes first, and further down it says `running 0 tests` (a few lines in
between are left out, shown as `…`):

```text
warning: function `adds_two_numbers` is never used
  --> src/main.rs:11:8
   |
11 |     fn adds_two_numbers() {
   |        ^^^^^^^^^^^^^^^^
…
running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Look at two places only. `never used` says that nobody calls the function: the test runner does not know it is
a test, and `main` does not call it either. `running 0 tests` says that not a single test ran, and the summary
line still says `ok`, so at a glance it looks as if everything passed. Add a line `#[test]` above
`adds_two_numbers` and it is fixed; the report then says `running 1 test` and `test tests::adds_two_numbers ... ok`.

**Mistake 2: calling a private function from an integration test.**

The files in `tests/` are outside the library and can use only the things marked `pub`; the compiler enforces
that rule. Stay with the `shop` project: suppose the end of `lib.rs` has one more function without `pub`,
`normalize` (it trims the spaces off a name and lowercases it), and its first line is
`fn normalize(name: &str) -> String {`. In `tests/` you create a file `private.rs` whose first line is
`use shop::normalize;`, to test it directly. `cargo test` does not get as far as running: compilation fails
(`E0603` is an error code, the number in the square brackets next to a compile error; Chapter 7 showed `E0382`):

```text
error[E0603]: function `normalize` is private
  --> tests/private.rs:1:11
   |
 1 | use shop::normalize;
   |           ^^^^^^^^^ private function
   |
note: the function `normalize` is defined here
  --> src/lib.rs:…
```

Above this error there is also a `never used` warning (explained under Mistake 1): nothing in the library calls
`normalize`; ignore that one. Look only at the arrows. The first arrow points at the offending line in
`tests/private.rs`, and `private function` names the reason: the function is private. The arrow after `note:`
tells you which line of `lib.rs` defines it. How to fix it depends on what you meant to do. If the function was
meant for the outside all along, change its first line to `pub fn normalize(name: &str) -> String {`; with
`pub` it is open to the outside of the library. If it is only an internal helper, leave out the `pub` and move
the test into the `#[cfg(test)] mod tests` at the bottom of `lib.rs`. That module is a child module of the
library, so it can use private things (see the section "Where Tests Live" above).

### Going Deeper: Why a Test Without `expected` Is Dangerous

> **💡 Analogy**
> An inspector checks an alarm with a checklist that says "feed in a defective piece; it must go off". But an
> alarm can go off for more than one reason: it may really have found the defective piece, or it may have a
> short circuit inside. If the inspector stamps "passed" at the first beep, a broken alarm gets through the
> check too. A reliable checklist adds one more line: "the sound must be the 'defective piece found' sound."
>
> In program terms: the alarm is the function under test; the defective piece fed in is the wrong input the test
> supplies; the short circuit is a panic caused by another bug in the program; writing only "it must go off" is
> a `#[should_panic]` without `expected`; the extra line is `expected = "…"`.

Without `expected`, a `#[should_panic]` test passes on any panic. So a test can pass "for the wrong reason".
The function `first_letter` below is meant to reject an empty string, but its author forgot the check. As it
happens, an empty string crashes it all the same: no letter can be taken, so `unwrap()` panics:

```rust
// Rust — this test passes, but for the wrong reason
fn first_letter(word: &str) -> char {
    word.chars().nth(0).unwrap()     // with an empty string there is nothing to take, so unwrap panics
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic]             // no expected: any panic passes
    fn empty_word_is_rejected() {
        first_letter("");
    }
}

fn main() {}    // this block only demonstrates the test; in a real program, first_letter is called from here
```

The `cargo test` report says `test tests::empty_word_is_rejected - should panic ... ok`. Run once more with
`-- --nocapture` to see why it panicked:

```text
thread 'tests::empty_word_is_rejected' (…) panicked at src/main.rs:…
called `Option::unwrap()` on a `None` value
```

What is inside the parentheses on the first line is the id of the thread that ran the test, which can differ
from run to run; after `src/main.rs:` come the line and column numbers — which line, which character. Both are
replaced by `…` here; look for `panicked at`.

The real reason is "nothing to take, so `unwrap()` crashed"; the message does not mention "empty string" at
all. If someone later fixes the function so that it no longer crashes on an empty string, this test fails
instead; until then, it keeps vouching for a function with a bug. So always write `expected`: a panic whose
message does not match does not count.

There is a second case. An empty string is really a "foreseeable failure": a caller can perfectly well pass one
in. Chapter 9 set the rule: a failure you expect is returned as a `Result`; only a bug panics. A function that
returns a `Result` needs no `#[should_panic]`; the test checks what is inside the `Err` directly:

```rust
// Rust — a foreseeable failure is returned as a Result; the test checks what is inside the Err
fn first_letter(word: &str) -> Result<char, String> {
    match word.chars().nth(0) {             // Option<char>: Some(letter) when there is a first letter, None when there is not
        Some(letter) => Ok(letter),
        None => Err(String::from("word must not be empty")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_first_letter() {
        assert_eq!(first_letter("rust"), Ok('r'));
    }

    #[test]
    fn rejects_an_empty_word() {
        assert_eq!(first_letter(""), Err(String::from("word must not be empty")));
    }
}

fn main() {}    // this block only demonstrates the tests; in a real program, the caller of first_letter handles the Err
```

A `Result<char, String>` can be compared with `assert_eq!` directly: `Ok('r')` means "success, the value is
`r`", and `Err(String::from(…))` means "failure, the message is this one". The two tests each check one case,
and on failure the report shows `left:` and `right:` side by side, exactly as for `add` at the start of the
chapter.

So when should you use `#[should_panic]`? Only to test "this is a bug and must crash". For example, a
function's rule is "the discount is between 0 and 100", and its caller passes 120. That is not a failure a user
runs into; it is a mistake in the code. Then write `assert!(rate <= 100, "rate must be between 0 and 100")` at
the top of the function. `assert!` is not only for tests: in an ordinary function it panics just the same when
the condition does not hold, with the message you wrote. To test it, use `#[should_panic]` with `expected`
(Exercise 1 does exactly that). JavaScript has no such dividing line: a wrong user input and a programmer's
mistake are both a `throw`, so Jest's `toThrow` covers both; Rust splits them into two kinds of test.

> 📌 **See also**: [Ch. 12.1 — Macros Primer](ch12-1-macros-primer.md) explains attributes and
> `#[cfg(test)]`; [Ch. 10 — Traits and Generics](ch10-traits-and-generics.md) explains what a trait object
> (`dyn Trait`) is and what it and generics each cost;
> [Ch. 16.2 — Rust Tooling for JavaScript Developers](ch16-2-rust-tooling-ecosystem.md) compares tools such as
> `cargo test` with their JavaScript counterparts, one by one.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Add Tests to a Function</strong> (click to expand)</summary>

**Challenge**: The function below applies a discount in percent. It works, but it has no test yet. Copy it
into a new project and add a `#[cfg(test)] mod tests` above `main`.

```rust
fn discounted(price: u32, rate: u32) -> u32 {
    assert!(rate <= 100, "rate must be between 0 and 100");   // a discount above 100 is a mistake by the caller: crash
    price * (100 - rate) / 100
}

fn main() {
    println!("{}", discounted(200, 25));   // 150
}
```

1. Write a test `applies_the_discount`: the result of `discounted(200, 25)` must be 150.
2. Write a test `many_cases`: like `adds_many_pairs` at the start of the chapter, use a table and a `for` loop
   to check three rows of data at once: `(200, 0, 200)`, `(100, 50, 50)` and `(300, 10, 270)`. In each row the
   three numbers are, in order: the original price, the discount in percent, the discounted price.
3. The assertion of step 2 must be followed by a message that, on failure, prints the original price and the
   discount of that row.
4. Write a test `refuses_a_rate_above_100`: it calls `discounted(200, 120)`, which must panic, and the message
   must contain `rate must be between 0 and 100`.
5. Run `cargo test` and confirm that all three tests pass. Then change `rate <= 100` in the function to
   `rate <= 1000`, run it once more, and read the two lines `panic message:` and `expected substring:` in the
   report; change it back when you have seen them.

<details>
<summary>🔑 Solution</summary>

```rust
fn discounted(price: u32, rate: u32) -> u32 {
    assert!(rate <= 100, "rate must be between 0 and 100");
    price * (100 - rate) / 100
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_the_discount() {
        assert_eq!(discounted(200, 25), 150);
    }

    #[test]
    fn many_cases() {
        let cases = [(200, 0, 200), (100, 50, 50), (300, 10, 270)];
        for (price, rate, result) in cases {
            assert_eq!(discounted(price, rate), result, "price {price}, rate {rate}");
        }
    }

    #[test]
    #[should_panic(expected = "rate must be between 0 and 100")]
    fn refuses_a_rate_above_100() {
        discounted(200, 120);
    }
}

fn main() {
    println!("{}", discounted(200, 25));   // 150
}
```

In step 5 you see `refuses_a_rate_above_100` fail. The check is broken, but the function still crashes:
`100 - 120` is negative, which does not fit in a `u32`, so a debug build (Chapter 3) panics on the overflow.
But the panic message is now `attempt to subtract with overflow`; `expected` sees that the message does not
match, and the test fails. That is exactly the point of "Going Deeper": without `expected`, this test would
still pass.

**Key takeaway**: a table and a `for` loop let one test check many sets of data; always write `expected` on a
`#[should_panic]`, or the test passes when the function crashes for another reason.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Test a Greeting with a Fake</strong> (click to expand)</summary>

**Challenge**: Write a function `greeting` that returns a greeting by the hour of the day: `Good morning`
before 12 noon, `Good day` after it. If the function asked the computer for the time itself, a test could not
decide what time it is. So make the "clock" a trait `Clock` that the caller passes in, and test the function
with a fake.

1. Define the trait `Clock` with one method only: `fn hour(&self) -> u8;` (the current hour, 0 to 23).
2. Write the function `fn greeting(clock: &dyn Clock) -> String`: when `clock.hour()` is less than 12 it
   returns `String::from("Good morning")`, otherwise `String::from("Good day")`.
3. In the test module define the struct `FixedClock` with one field, `hour: u8`. Then write
   `impl Clock for FixedClock`: its `hour` method simply hands out that field and does not look at the real time.
4. Write two tests: at 9 o'clock, `greeting(&FixedClock { hour: 9 })` returns `"Good morning"`; at 15 o'clock,
   it returns `"Good day"`.
5. Run `cargo test` and confirm that both tests pass.

<details>
<summary>🔑 Solution</summary>

```rust
#[allow(dead_code)]             // only the tests use Clock and greeting; same reason as greet in this chapter
trait Clock {
    fn hour(&self) -> u8;          // the current hour (0 to 23)
}

#[allow(dead_code)]
fn greeting(clock: &dyn Clock) -> String {
    if clock.hour() < 12 {
        String::from("Good morning")
    } else {
        String::from("Good day")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FixedClock {
        hour: u8,                   // the test decides the time
    }

    impl Clock for FixedClock {
        fn hour(&self) -> u8 {
            self.hour               // does not ask the real time; hands out the number in the field
        }
    }

    #[test]
    fn greets_in_the_morning() {
        assert_eq!(greeting(&FixedClock { hour: 9 }), "Good morning");
    }

    #[test]
    fn greets_later_in_the_day() {
        assert_eq!(greeting(&FixedClock { hour: 15 }), "Good day");
    }
}

fn main() {}    // a real program passes in a Clock that reads the system time; this block only demonstrates the tests
```

**Key takeaway**: a function does not fetch its dependencies itself; the caller passes them in. Once a
dependency is a trait, a test can pass in an implementation it controls.

</details>
</details>

***
