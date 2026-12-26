## Unsafe Rust and WebAssembly

> **What you'll learn:** what `unsafe` does and does not switch off; the four operations that need it — dereferencing a
> raw pointer, calling an `unsafe` function, reading or writing a mutable static, reading a union field — and how to hide
> unsafe code behind a safe function; how to build Rust for WebAssembly with `wasm-pack` and `#[wasm_bindgen]`, and call it
> from JavaScript in the browser and in Node.
>
> **Difficulty:** 🔴 Advanced

This chapter has two halves. The first is about `unsafe`, the keyword that tells the Rust compiler "I have checked this
myself; you do not need to". You will write little of it, but you will meet it in other people's code, so you need to
know what it promises. The second half is about WebAssembly: compiling your Rust to a format that browsers and Node run,
so that a slow part of a web page can be Rust while the page itself stays JavaScript.

### What `unsafe` Does and Does Not Do

JavaScript is kept safe by the engine while the program runs: reading a property of `undefined` throws, and no line of
your code touches memory directly. Rust moves most checks to compile time; a few operations cannot be checked at all,
because their safety depends on what the compiler cannot see — whether an address still holds a value, what another
thread is doing. Rust forbids them everywhere except inside `unsafe`.

The nearest thing in TypeScript is a type assertion such as `JSON.parse(text) as User`: you tell the compiler to believe
you, and it stops checking. `unsafe` is a stronger promise, because nothing checks it afterwards. It does not switch off
the type checker or the borrow checker: inside `unsafe { }`, a moved value is still an error. It allows four kinds of operation:

1. Dereferencing a raw pointer.
2. Calling a function or method marked `unsafe`.
3. Reading or writing a `static mut`.
4. Reading a field of a `union`.

(Implementing an `unsafe trait`, such as `Send` and `Sync` from Chapter 13, is a fifth case that application code almost
never needs.) If one of these promises is wrong, the result is **undefined behaviour**: there is no exception to catch,
and the program may crash or quietly return nonsense.

### 1. Dereferencing a Raw Pointer

A reference (`&T`, `&mut T`, Chapter 7) is a promise the compiler enforces: never null, always valid. A **raw pointer**,
written `*const T` or `*mut T`, is only an address. It may be null, it may point at memory that was given back, and any number
of raw pointers may write to the same place. Making one is safe; using one needs `unsafe`. JavaScript has no such address: a
reference always points at an object that the garbage collector keeps alive.

```rust
// Rust — making a raw pointer is safe; using it is not
fn main() {
    let mut scores = vec![10, 20, 30];
    let first: *const i32 = &scores[0];    // *const T: a pointer that may only read
    let last: *mut i32 = &mut scores[2];   // *mut T: a pointer that may also write
    // println!("{}", *first);             // ❌ error[E0133]: dereference of raw pointer is unsafe and requires unsafe block
    unsafe { *last = 35; }                 // ✅ inside unsafe: your promise that `last` is valid and nothing else uses it
    println!("{}", unsafe { *first });     // 10 — reading through a raw pointer needs unsafe just the same
    println!("{scores:?}");                // [10, 20, 35]
}
```

A raw pointer can also outlive its value: one made from a variable that has since been dropped still compiles, and dereferencing
it inside `unsafe { }` reads memory that was given back. No message, no exception. (The `E0133` messages in this chapter are
quoted as the 2024 edition prints them, the default of `cargo new`; the 2021 edition ends them with `requires unsafe function or block`.)

### 2. Calling an `unsafe` Function

A function is marked `unsafe fn` when it is correct only under a condition it cannot check itself. Calling it is unsafe,
so the caller must write `unsafe { }` — and the caller usually knows more than the function does. That gives the most common
shape of unsafe code: an unsafe function that is fast but trusting, and a safe one in front of it that does the check.

```rust
// Rust — an unsafe function behind a safe one
unsafe fn get_unchecked(values: &[i32], index: usize) -> i32 {
    unsafe { *values.as_ptr().add(index) }   // no bounds check: the caller promises that `index` is in range
}

fn get(values: &[i32], index: usize) -> Option<i32> {
    if index >= values.len() {
        return None;                         // this check is what makes the call below sound
    }
    Some(unsafe { get_unchecked(values, index) })
}

fn main() {
    let scores = [10, 20, 30];
    println!("{:?} {:?}", get(&scores, 1), get(&scores, 10));   // Some(20) None
}
```

JavaScript's `scores[10]` gives `undefined`; `get` gives `None`, because it checks first. A function written in C must
be declared before Rust can call it, with `unsafe extern "C" { fn abs(input: i32) -> i32; }` (the `unsafe` is required
since the 2024 edition). The compiler cannot see what it does, so calling it needs `unsafe` too. Node addons written in
Rust (`napi-rs`) and the WebAssembly glue below are built on such declarations, so that your own functions can stay safe.

### 3. Reading or Writing a Mutable Static

In JavaScript a variable at the top level of a module that any function may change is ordinary code. In Rust the same
thing is a `static mut`, and touching it is unsafe: a static is visible to every thread of the program (Chapter 13),
and two threads could write to it at the same moment. The compiler cannot prove that they do not.

```rust
// Rust — a mutable static needs unsafe; an atomic does not
use std::sync::atomic::{AtomicU32, Ordering};

static mut REQUESTS: u32 = 0;                    // a global that code may change
static VISITS: AtomicU32 = AtomicU32::new(0);    // the safe alternative: changed only through atomic operations

fn main() {
    // REQUESTS += 1;                            // ❌ error[E0133]: use of mutable static is unsafe and requires unsafe block
    let requests = unsafe {
        REQUESTS += 1;                        // two threads could do this at once
        REQUESTS                              // copy the value out
    };
    VISITS.fetch_add(1, Ordering::Relaxed);   // an atomic add cannot be corrupted by another thread
    println!("{requests} {}", VISITS.load(Ordering::Relaxed));   // 1 1
}
```

The `VISITS` lines are what you want in practice: `AtomicU32` for a number, `Mutex` (Chapter 13) for larger data,
`OnceLock` (Chapter 15) for a value created once. Reach for those first; `static mut` is almost never needed.

### 4. Reading a Union Field

A `union` looks like a `struct` whose fields all share the same bytes: writing one field and reading another
reinterprets the bytes as a different type. JavaScript does the same when a `Uint32Array` and a `Uint8Array` are
created over one `ArrayBuffer`. There the engine knows about both views; here you are on your own.

```rust
// Rust — a union: the same bytes, read as different types
#[derive(Copy, Clone)]
union Packet {
    id: u32,
    bytes: [u8; 4],
}

fn main() {
    let mut packet = Packet { bytes: [5, 6, 7, 8] };   // writing a whole field is safe
    packet.bytes = [4, 6, 7, 8];
    let id = unsafe { packet.id };                     // reading is not: is `id` valid? nobody has checked
    println!("{id}");                                  // 134678020
    println!("{:?}", (unsafe { packet.bytes }));       // [4, 6, 7, 8]
}
```

The output depends on byte order: on a little-endian computer, which almost all of them are, the byte stored first counts the
least, so this prints `134678020 = 4 + 6·256 + 7·256² + 8·256³`; a big-endian computer prints another number. Writing a whole
field is safe. Reading one is not: the compiler does not record which field was written last, so it cannot know whether the
bytes are valid for the field you read. Every field of a union must be `Copy` (or a reference or `ManuallyDrop<T>`).

### Hiding Unsafe Code Behind a Safe Function

Safe Rust refuses two mutable slices of one array, even when they do not overlap, because it does not reason about
ranges. The standard library's `split_at_mut` exists because this is useful; it is unsafe code inside a safe function:

```rust
// Rust — a safe function around a small unsafe block
use std::slice;

fn split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    let ptr = values.as_mut_ptr();        // reading an address is always safe

    assert!(mid <= len);                  // the check that makes the block below sound

    unsafe {
        let left = slice::from_raw_parts_mut(ptr, mid);
        let right = slice::from_raw_parts_mut(ptr.add(mid), len - mid);
        (left, right)
    }
}

fn main() {
    let mut scores = [10, 20, 30, 40, 50];
    // let (left, right) = (&mut scores[..3], &mut scores[3..]);   // ❌ error[E0499]: cannot borrow `scores` as mutable more than once at a time
    let (left, right) = split_at_mut(&mut scores, 3);
    left[0] += 1;
    right[0] += 1;                        // two mutable views of one array
    println!("{scores:?}");               // [11, 20, 30, 41, 50]
}
```

The two slices share an array but never an element, so both may be written at once. Three things make this good unsafe
code, and they are the rules for your own: the unsafe block is short and sits in one small function; the check that
makes it sound (`mid <= len`) is right above it; and the function is safe to call, so nothing outside sees a raw pointer.
Write `unsafe` only when no safe construct can express what you need, and comment the block with the reason it is sound.

***

## WebAssembly: Rust in the Browser and Node

### What WebAssembly Is

WebAssembly, or Wasm, is a binary format for compiled programs. A `.wasm` file holds instructions for a small virtual machine;
the browser or Node compiles them to machine code and runs them at near-native speed. To the Rust compiler it is simply another
target, like x86 or ARM: `wasm32-unknown-unknown` ("32-bit Wasm, no operating system") produces a `.wasm` file instead of an
executable. Rust needs no garbage collector, so nothing the size of a JavaScript engine ships with your code.

- **It is sandboxed.** A module has its own block of memory and cannot read the page, the network or files on disk. It
  can only compute, and call functions that the JavaScript side hands to it. Even the `unsafe` code from the first half
  cannot escape this block.
- **Its values are numbers.** At this level a value is an integer or a float. A JavaScript string, object or array is
  copied and re-encoded by glue code, or passed as an opaque handle.

The first point decides the usual split of a page: JavaScript owns the interface, since the DOM belongs to JavaScript (Rust
uses `web-sys`, below), and Rust does the heavy calculation — parsing, image or audio processing, searching, cryptography.

### Setting Up the Tools

You need the Wasm target for the compiler, the build tool `wasm-pack`, and a library crate:

```bash
$ rustup target add wasm32-unknown-unknown
$ cargo install wasm-pack
$ cargo new --lib hello_wasm
```

`cargo install wasm-pack` builds the tool from source, which takes a while; on supported platforms `npm install -g wasm-pack`
downloads a ready-built binary instead (documentation: https://wasm-bindgen.github.io/wasm-pack/). In the `Cargo.toml` that
`cargo new` wrote, add a `[lib]` section and the two dependencies under `[dependencies]`:

```toml
[lib]
crate-type = ["cdylib"]     # a dynamic library — for this target, the .wasm file

[dependencies]
wasm-bindgen = "0.2"
js-sys = "0.3"
```

### Exporting a Function

A Rust module built for `--target web` (below) is a package like any other: you import `init` and the exported functions.

```js
// JavaScript — main.js in the browser, as an ES module
import init, { add, greet } from "./pkg/hello_wasm.js";

await init();                 // fetches hello_wasm_bg.wasm and starts the module
console.log(add(2, 3));       // 5
console.log(greet("Ada"));    // Hello, Ada!
```

```rust
// Rust — src/lib.rs: every function marked #[wasm_bindgen] becomes a function of the package
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[wasm_bindgen]
pub fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}
```

`#[wasm_bindgen]` is an attribute macro (Chapter 12.1): it compiles the function as before and adds the translation of
its arguments and result. Exported functions must be `pub`. Without extra work these types cross the border: the integer
and float types, `bool`, `char`, `&str`, `String`, `Vec<T>` of those and `Option<T>` of those, except that `&str` only
works as a plain parameter: `Vec<String>` and `Option<String>` are fine, `Vec<&str>` and `Option<&str>` are not. A `None`
arrives in JavaScript as `undefined`, and both `undefined` and `null` arrive as `None`. A string is copied and re-encoded
on every call (JavaScript text is UTF-16, a Rust `String` is UTF-8, Chapter 3), and so is an array, so hand Rust a whole
calculation rather than calling it once per element.

### Objects and Callbacks

For anything that is not a number or a string the border type is `JsValue`: a handle to a JavaScript value that Rust can
hold but not look into. `js-sys` declares the functions of the JavaScript language — `Math`, `Date`, `JSON`, `Array`,
`Function` — so that Rust can call them. Here a JavaScript function arrives as a `js_sys::Function`:

```rust
// Rust — calling a JavaScript function from Rust
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn apply(f: &js_sys::Function, x: f64) -> Result<f64, JsValue> {
    let result: JsValue = f.call1(&JsValue::NULL, &JsValue::from_f64(x))?;   // calls f(x); an Err throws in JavaScript
    result.as_f64().ok_or_else(|| JsValue::from_str("the function did not return a number"))
}
```

By default the JavaScript name is the Rust name; `js_name` sets another one. A `Result` whose error type is `JsValue`
becomes a JavaScript exception, so the caller can use `try`/`catch` as usual; here `apply((x) => x * 2, 21)` is `42`.
For plain data, convert the whole object instead of reading it field by field: `serde` (Chapter 15.1) does the
conversion, and the crate `serde-wasm-bindgen` connects it to `JsValue` with `serde_wasm_bindgen::from_value(value)?`
(a JS object becomes a struct that derives `Deserialize`) and `serde_wasm_bindgen::to_value(&value)?` (the way back).

The browser's own objects — `window`, `document`, elements, events — are in `web-sys`. It is so large that you switch
on only the parts you use, through features (Chapter 8.1), so this example is not compiled by this book's checker:

```rust,ignore
// Rust — a click handler written in Rust; needs web-sys = { version = "0.3", features = ["Window", "Document", "Element"] }
use wasm_bindgen::prelude::*;
use web_sys::window;

#[wasm_bindgen]
pub fn start() -> Result<(), JsValue> {
    let button = window()
        .and_then(|w| w.document())                     // the page's document
        .and_then(|d| d.get_element_by_id("click-me"))  // the element with id="click-me"
        .ok_or_else(|| JsValue::from_str("no #click-me element"))?;
    let clicked = button.clone();
    let on_click = Closure::<dyn FnMut()>::new(move || clicked.set_text_content(Some("clicked!")));
    button.add_event_listener_with_callback("click", on_click.as_ref().unchecked_ref())?;
    on_click.forget();        // hand the closure over: it stays alive for the life of the page
    Ok(())
}
```

`Closure::new` wraps a Rust closure as a JavaScript function. A closure handed to JavaScript must be kept alive by
hand: `forget()` never runs its destructor, so it stays valid for as long as the page lives.

### Building and Calling the Module

```bash
$ wasm-pack build --target web
```

`wasm-pack` compiles the crate and writes a folder `pkg` next to `src`: the compiled code `hello_wasm_bg.wasm`, the
JavaScript glue `hello_wasm.js`, TypeScript types `hello_wasm.d.ts`, a `package.json`, a copy of the `README.md` and a few
internal files. You can publish that folder to npm or copy it into your front end. The default build is a release build;
pass `--dev` while developing, it is much faster. The `--target` option decides how the `.wasm` file is loaded:

| `--target` | For | How JavaScript uses it |
|---|---|---|
| `bundler` (the default) | a bundler such as webpack | `import { add } from "./pkg/hello_wasm.js"`; there is no `init()`, the bundler loads the `.wasm` file |
| `web` | a page without a bundler | `import init, { add } from "./pkg/hello_wasm.js"`, then `await init()`, which fetches the `.wasm` file |
| `nodejs` | Node | `const { add } = require("./pkg/hello_wasm.js")`; the module loads the `.wasm` file from disk by itself |

For `web`, load the page from a local web server (`npx serve`), not by opening the HTML file: browsers do not let a page opened
from disk fetch files. At the time of writing, webpack and Vite build this package as it is, without a setting or a plugin; for
the default `bundler` package it depends on their version: older ones need a setting or a plugin (Chapter 15.2). A top-level
`await init()` needs a modern build target: Vite 7 and later accept it, Vite 6 does not until you raise `build.target`.

### Panics and Size

A panic inside the module — an index out of bounds, an `unwrap` on `None` — stops the call. JavaScript sees a
`RuntimeError: unreachable`, but not the message of the panic. The `console_error_panic_hook` crate prints it to the
browser console; it is not available to this book's checker, so the block is not compiled:

```rust,ignore
// Rust — needs console_error_panic_hook = "0.1" in Cargo.toml; call setup() once, right after init()
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn setup() {
    console_error_panic_hook::set_once();   // from now on, a panic prints its message before the module stops
}
```

Two rules of thumb. Measure first: Rust in Wasm is usually faster than JavaScript for heavy calculation, not for everything.
And keep the module small: the `.wasm` file is downloaded like a script, and every dependency adds to it.

> 📌 **See also**: [Ch. 14.1 — Testing](ch14-1-testing.md) covers `cargo test`, which tests functions such as `luhn_valid`
> without a browser; [Ch. 15.1 — Essential Crates for JavaScript Developers](ch15-1-essential-crates-for-javascript-developers.md)
> covers `serde`; [Ch. 15.2 — Incremental Adoption Strategy](ch15-2-incremental-adoption-strategy.md) places a Wasm module in
> an existing project. The Rust and WebAssembly book (https://rustwasm.github.io/docs/book/) is the official guide, though its
> site said it was no longer maintained when this book was written.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: A card-number validator for JavaScript</strong> (click to expand)</summary>

**Challenge**: Export a function that JavaScript calls as `luhnValid("4242 4242 4242 4242")`, using the Luhn check that
card numbers are built around. Spaces and hyphens are ignored. From the right, every second digit is doubled and 9 is
subtracted if the result is above 9. The number is valid when it has at least one digit and the digit sum ends in `0`.

1. Give the function the JavaScript name `luhnValid`.
2. Skip every character that is not a digit: `char::to_digit` returns an `Option` for that.
3. Do not allocate: walk the `&str` with `chars().rev()`.

<details>
<summary>🔑 Solution</summary>

```rust
use wasm_bindgen::prelude::*;

#[wasm_bindgen(js_name = "luhnValid")]
pub fn luhn_valid(number: &str) -> bool {
    let mut sum = 0;
    let mut digits = 0;
    let mut double = false;
    for digit in number.chars().filter_map(|c| c.to_digit(10)).rev() {   // skips spaces and hyphens
        digits += 1;
        let mut value = if double { digit * 2 } else { digit };
        if value > 9 {
            value -= 9;
        }
        sum += value;
        double = !double;
    }
    digits > 0 && sum % 10 == 0
}
```

**Key takeaway**: a pure function over a `&str` is ordinary Rust; `#[wasm_bindgen]` and one `js_name` are all it takes to
call it from a web page, where `luhnValid("4242 4242 4242 4243")` is `false`.

</details>
</details>

***
