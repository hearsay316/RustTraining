## Testing

> **What you'll learn:** how to write tests with `#[test]`, `assert!`, `assert_eq!`, run them with `cargo test`,
> place them in `#[cfg(test)] mod tests` or `tests/`, filter them, test for panics, and replace a mock with a trait.
>
> **Difficulty:** 🟡 Intermediate

You know the rhythm from Jest or Vitest: write a test, run it, read the failure, fix the code. Rust keeps the
rhythm and changes the tools: the runner is built into cargo, assertions are macros, a test is a marked function.

### A First Test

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

Each test gets one line with `ok` or `FAILED`. Rust runs the tests in parallel on several threads, so the
order of the lines can change between runs. `checking add` does not show: the runner captures what a test
prints and reveals it only when the test fails — or with `--nocapture` (see below). When an assertion fails,
the report names the test and the file and line, then shows both values as `left:` (the first argument of
`assert_eq!`, what the code produced — Jest's *Received*) and `right:` (what you expected — *Expected*). A
failed assertion is a **panic** (Chapter 9), so the test stops at that line.

***

## Where Tests Live

The `tests` module goes at the bottom of the file it tests. `#[cfg(test)]` means "compile this module only
when building tests" (Chapter 12.1), so none of the test code ends up in the program you ship.
`use super::*;` imports everything from the surrounding file — `super` is the parent module — and a child
module may use the private items of its parent. That is why these tests can call `add` although it is not
`pub`. Put such a module in every file that has something worth testing; `cargo test` finds them all.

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

***

## Choosing and Configuring Tests

Everything after `--` goes to the test program, not to cargo — `npm test -- --watch` passes a flag on the
same way.

```bash
$ cargo test pairs                    # only the tests whose full name contains "pairs"
$ cargo test adds_two -- --nocapture  # also show what a passing test prints
```

The first command takes a piece of text as a **filter**: only the tests whose full name contains it run; the
others are counted as `filtered out`. The second also shows what a passing test prints: `checking add`.

Jest has `expect(() => greet("")).toThrow("name must not be empty")`: the test passes only if the function
throws. `#[should_panic]` says the same in Rust — an attribute can change what counts as passing:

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

`expected = "…"` demands that the panic message contains that text; without it, any panic would pass the
test. `#[allow(dead_code)]` only silences a warning: the tests call `greet` but `main` does not, so a plain
`cargo build` would report the function as never used. To leave a test out as `test.skip(…)` does, put
`#[ignore]` above it: compiled, but not run.

***

## Mocks Become Traits

Jest replaces a dependency with `jest.fn()` or `jest.mock("./sender.js")`; Vitest has `vi.fn()` and
`vi.mock()`. Rust has no built-in way to swap a module. Instead, the code says what it needs as a **trait**,
and the test supplies its own implementation of that trait.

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

`notify` takes the trait as a parameter instead of finding the sender itself — the same pass-it-in design as
the JavaScript function. `&dyn Sender` means "a reference to any type that implements `Sender`" (Chapter 10).
`FakeSender` exists only while testing, because it is declared inside the test module. A fake that must
remember every call needs mutable state behind a `RefCell` (Chapter 7.1); `mockall` can write them for you.

***

## Async Tests

An `async fn` is tested the same way; only the attribute changes: `#[tokio::test]` (Chapter 13.1) gives the
test its own single-threaded runtime. A project that needs tokio only for its tests adds it under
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

For larger projects: crates such as `rstest` give you one test per table row again, and `proptest` does
property-based testing like fast-check — random inputs, shrunk to the smallest one that fails.

> 📌 **See also**: [Ch. 12.1 — Macros Primer](ch12-1-macros-primer.md) explains attributes and
> `#[cfg(test)]`; [Ch. 10 — Traits and Generics](ch10-traits-and-generics.md) goes deeper into `dyn Trait`;
> [Ch. 16.2 — Rust Tooling for JavaScript Developers](ch16-2-rust-tooling-ecosystem.md) compares the tools.

***
