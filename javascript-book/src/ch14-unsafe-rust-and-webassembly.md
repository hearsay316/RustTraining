## Unsafe Rust and WebAssembly

> **What you'll learn:** what `unsafe` does and does not switch off; the four operations that need it — dereferencing a
> raw pointer, calling an `unsafe` function, reading or writing a mutable static, reading a union field — and how to hide
> unsafe code behind a safe function; how to build Rust for WebAssembly with `wasm-pack` and `#[wasm_bindgen]`, and call it
> from JavaScript in the browser and in Node.
>
> **Difficulty:** 🔴 Advanced

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **`unsafe`**: a small place where the safety rails come down. Normally the Rust compiler checks for
>   you before the program runs; writing `unsafe` tells it: "I have checked this block myself; you do
>   not need to." If something goes wrong there, it is your responsibility.
> - **Compiler**: the program that translates the code you write into instructions a computer can
>   execute. Rust's compiler is strict: before translating, it checks whether the code breaks any rules.
> - **Raw pointer**: only an address, a note of "where in memory the thing is". The compiler does no
>   safety checks for it. Some texts call it a bare pointer.
> - **Dereference**: following a reference or a pointer to the value behind it; written `*`.
> - **Static**: a variable the whole program can see; it exists from the moment the program starts
>   until it ends.
> - **`union`**: a kind of type you define yourself in Rust, in which several fields share the same space.
> - **WebAssembly**: a format for compiled programs; browsers and Node.js can both run it.
> - **`wasm-pack`**: a build tool that compiles Rust to WebAssembly and adds the code that lets
>   JavaScript call it.
> - **`#[wasm_bindgen]`**: a macro (code that writes code) that goes above a function and hands that
>   function over to JavaScript to call.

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

> **💡 Analogy**
> A building site is fenced in, and a guard stands at the gate. Everybody and everything that comes in
> is checked by the guard, so serious accidents are rare inside the fence. `unsafe` is one small part
> of the site where the fence has been taken down: there, for the four kinds of operation above, the
> guard no longer checks for you, and you have to promise that nothing goes wrong; if something does
> go wrong, nobody holds it back, and you alone answer for it. Still, the guard lets go only of those
> four things: every other check goes on as before, and the rest of the site has lost nothing at all.
>
> In program terms: the guard is the safety checking the Rust compiler does before the program runs;
> the small place without a fence is the code inside `unsafe { }` that concerns those four kinds of
> operation; "the four things the guard does not check" are the four kinds of operation listed above.

### 1. Dereferencing a Raw Pointer

> **📖 Glossary**
> - **Memory address**: memory can be thought of as a row of numbered lockers; the memory address is
>   the number of the locker.
> - **Reference**: a signpost that says "the thing is over there"; it is not the thing itself.
> - **`*const T` and `*mut T`**: the two raw pointer types. The first may only read, the second may
>   write as well.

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

What the Rust code above does: `scores` is a `Vec` (the growable list from Chapter 5) holding `[10, 20, 30]`. `first` holds
the address of the first score; its type is `*const i32`, so it may only read. `last` holds the address of the third score;
its type is `*mut i32`, so it may write. Reading a value through `first` directly makes the compiler report `E0133`, which
is why that line has to stay commented out. Putting `*last = 35` inside `unsafe { }` is your promise: "`last` points at a
valid place, and nobody else is using it." So the third score becomes 35, and the last line prints `[10, 20, 35]`. The `*`
at the start of `*last` is the dereference: follow the address to the value, to read it or to write to it.

A raw pointer can also outlive its value: one made from a variable that has since been dropped still compiles, and dereferencing
it inside `unsafe { }` reads memory that was given back. No message, no exception. (The `E0133` messages in this chapter are
quoted as the 2024 edition prints them, the default of `cargo new`; an edition is a version of the language rules, as Chapter 2
said. The 2021 edition ends them with `requires unsafe function or block`.)

A raw pointer can also be null. The nearest thing in JavaScript is `null`: looking something up through it goes wrong, but as
an exception that can be caught.

```js
// JavaScript — looking something up through null: throws, but the exception can be caught
let saved = null;                // no score saved yet: this is null (there is no value here)

try {
  console.log(saved.points);     // looks for points through null: an error
} catch (error) {
  console.log(error instanceof TypeError);   // true — the error was caught, and the program goes on
}
console.log("Still running");    // Still running
```

Looking a property up through `null` throws a `TypeError`, the `catch` block takes it, and the program carries on. Keep that in
mind for the Rust that follows.

A raw pointer that points at nothing is called a **null pointer** in Rust, and `std::ptr::null()` makes one. The compiler does
not know whether a raw pointer is null, so before you read a value through it, you look first:

```rust
// Rust — a raw pointer can be null: check first, then go into unsafe
fn read_at(pointer: *const i32) -> Option<i32> {
    if pointer.is_null() {
        return None;                          // the check stays outside unsafe
    }
    Some(unsafe { *pointer })                 // this line is only reached when the pointer is not null
}

fn main() {
    let score = 25;
    let present: *const i32 = &score;               // points at score
    let missing: *const i32 = std::ptr::null();     // a null pointer: points at nothing
    println!("{:?} {:?}", read_at(present), read_at(missing));   // Some(25) None
}
```

What the Rust code above does: `present` points at the variable `score`; `missing` is a null pointer. `read_at` checks first
with `is_null()` ("is it null?"): if it is, the function returns `None`, and only otherwise does it read through the pointer
inside `unsafe { }`. So it prints `Some(25) None`. Next to the JavaScript block, the difference is who notices the problem:
there an exception is thrown halfway through the run; here "is there a value?" has become the return value, of type `Option`
(the box from Chapter 6).

The `is_null()` step cannot be left out. Remove the check and write `unsafe { *missing }` directly: the compiler will not stop
you (that is exactly what `unsafe` means), and there is no exception to catch at run time either. It was tried while this
book was written. With `cargo run` (a debug build, Chapter 2) the program aborted on that line, and the last thing it printed
was `null pointer dereference occurred` (a null pointer was read). With `cargo run --release` (a release build) the same line
printed `0`, and the program went on without a word. What it does is not guaranteed: this is the undefined behaviour mentioned
at the start of the chapter. So do not run code like that. There is one rule only: before you enter `unsafe`, check everything
that can be checked.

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

What the Rust code above does: `get_unchecked` does not check the index; it takes the value straight from the address, which
is why it is `unsafe fn`. `get` first looks whether `index` is past the end: if it is, the function returns `None`, and only
otherwise does it call `get_unchecked` inside `unsafe { }`. So `get(&scores, 1)` gives `Some(20)` and `get(&scores, 10)`
gives `None`. In JavaScript, `scores[10]` (the eleventh place of the array) gives `undefined` (which means "there is no value
here") and throws no exception; `get` gives `None` because it checks first.

A function written in C must be declared before Rust can call it, with `unsafe extern "C" { fn abs(input: i32) -> i32; }`
(the `unsafe` is required since the 2024 edition). The declaration tells Rust: "there is a function written in C called `abs`;
it takes an integer and returns an integer." It gives only the shape of the function, and no body. The compiler cannot see
what it does, so calling it needs `unsafe` too. Node addons written in Rust (`napi-rs`) and the WebAssembly glue below (glue
code is the thin layer between two languages that translates and passes the values across) are built on such declarations,
so that your own functions can stay safe.

### 3. Reading or Writing a Mutable Static

> **📖 Glossary**
> - **Module**: a piece of code that can be used on its own. In JavaScript, one code file is usually one
>   module.
> - **Thread**: one independent line of work in a program; think of it as one worker. Several threads
>   can work at the same time, all looking at the same memory (Chapter 13).
> - **Atomic type**: a simple type with "taking turns" built into the way it is changed, so that several
>   threads can read and write it at once without a muddle (Chapter 13).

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

What the Rust code above does: `REQUESTS` is a mutable static, and adding one to it is allowed only inside `unsafe { }`.
`VISITS` is an atomic type (`AtomicU32`); `fetch_add(1, …)` means "add one atomically", and it needs no `unsafe`. After one
add to each, the last line prints `1 1`.

The `VISITS` lines are what you want in practice: `AtomicU32` for a number, `Mutex` (Chapter 13: the room that only one person
may enter at a time) for larger data, `OnceLock` (Chapter 15: a box that can be filled once and then keeps what it holds) for
a value created once. Reach for those first; `static mut` is almost never needed.

Look at it from the JavaScript side once more. Here is a perfectly ordinary JavaScript program: it keeps the number of
visits in a variable at the top level of the module.

```js
// JavaScript — a variable at the top level of the module: every function in this file can change it
let visits = 0;                  // counts the visits

function recordVisit() {
  visits += 1;                   // read it, add one, write it back
}

recordVisit();
recordVisit();
console.log(visits);             // 2
```

Nothing can go wrong here: as Chapter 13 said, JavaScript gives you one thread (one worker), so nobody else slips in while
`visits += 1` is half done.

A Rust program can have several threads. `+= 1` looks like one step but is three: read the value, add one, write it back.
Two threads doing these three steps at the same time may both read the same old value, each add one, and both write back —
and the result is one more instead of two. That is the **data race** of Chapter 13, and it is why `static mut` goes inside
`unsafe`: the compiler does not know what the other threads are doing, so it can only leave the promise to you. An atomic
type hands the taking of turns back to Rust, which is why it needs no `unsafe`:

```rust
// Rust — two threads add to an atomic at the same time; neither loses the other's result
use std::sync::atomic::{AtomicU32, Ordering};

static VISITS: AtomicU32 = AtomicU32::new(0);

fn add_visits(times: u32) {
    for _ in 0..times {
        VISITS.fetch_add(1, Ordering::Relaxed);   // the add is one indivisible step: no other thread slips in
    }
}

fn main() {
    let other = std::thread::spawn(|| add_visits(1000));   // start a thread and let it add 1000 times
    add_visits(1000);                                       // meanwhile the main thread adds 1000 times too
    other.join().unwrap();                                  // wait for that thread to finish
    println!("{}", VISITS.load(Ordering::Relaxed));         // 2000
}
```

What the Rust code above does: `std::thread::spawn` (Chapter 13) starts a new thread, which calls `add_visits(1000)` in the
background; at the same time the main thread (the line of work the program starts in) calls it once itself. `join()` means
"wait until it has finished". `fetch_add(1, …)` fuses "read, add, write" into one indivisible step, so the last line prints
`2000`, and it is `2000` on every run. `Ordering::Relaxed` is one level of how strict the taking of turns is: it only
promises that this add is not cut into, and says nothing about any other order.

Replace `VISITS` by the `static mut REQUESTS` from before, and let two threads each write `REQUESTS += 1` inside
`unsafe { }`: the compiler says nothing at all, but the result is not guaranteed — it may count too few, or happen to be
right. That is the reason to think of the safe way first.

### 4. Reading a Union Field

> **📖 Glossary**
> - **Byte**: a small cell of 8 bits; the basic unit in which a computer stores data. A `u32` integer
>   takes up 4 bytes.
> - **Byte order**: when several bytes together stand for one number, which byte counts as the smallest.
>   Little-endian means the byte at the front counts the least; big-endian is the opposite.
> - **`ArrayBuffer`, `Uint32Array`, `Uint8Array`**: JavaScript's tools for working with bytes directly.
>   An `ArrayBuffer` is a block of raw bytes; the other two are two "views" of that block, one reading
>   it as 4-byte integers, the other as single bytes.

A `union` looks like a `struct` whose fields all share the same bytes: writing one field and reading another
reinterprets the bytes as a different type. (It is not the same thing as a TypeScript union type, Chapter 6.) JavaScript
does the same when a `Uint32Array` and a `Uint8Array` are created over one `ArrayBuffer`: the same bytes then have two ways
of being read. There the engine knows about both views; here you are on your own.

> **💡 Analogy**
> Four digits are written on a small blackboard. One person, A, reads them as one four-digit number; another, B, reads them
> as four separate digits: the same blackboard, two ways of reading it. The trouble is that there is no register recording
> "which way it was written last", so when A comes to read, nobody can promise that the digits on the board really make up
> a meaningful number.
>
> In program terms: the blackboard is the bytes the union occupies; A and B are two different fields, `id` and `bytes`;
> "no register" means that the compiler does not record which field was written last, so you have to make sure yourself
> before reading. That is why reading has to go inside `unsafe`.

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

What the Rust code above does: it first writes the four bytes `[5, 6, 7, 8]` into the union's `bytes` field, then changes the
first byte to 4, giving `[4, 6, 7, 8]`; then it reads those same 4 bytes as `id`, that is, as a `u32` integer. The output
depends on byte order: on a little-endian computer, which almost all of them are, the byte stored first counts the
least, so this prints `134678020 = 4 + 6·256 + 7·256² + 8·256³`; a big-endian computer prints another number. Writing a whole
field is safe. Reading one is not: the compiler does not record which field was written last, so it cannot know whether the
bytes are valid for the field you read. Every field of a union must be `Copy` (Chapter 7: a simple type such as an integer,
of which assignment merely makes a copy) — or a reference, or a wrapper such as `ManuallyDrop<T>` that says "do not clean this
up automatically".

### Hiding Unsafe Code Behind a Safe Function

Safe Rust refuses two mutable slices of one array (a slice is a borrowed "view" of a stretch, Chapter 7), even when they do
not overlap, because it does not work out whether two ranges overlap. The standard library's `split_at_mut` exists because
this is useful; it is unsafe code inside a safe function:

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

What the Rust code above does: the idea is to cut `scores` into a front part and a back part and change both. Written
directly as `(&mut scores[..3], &mut scores[3..])` (the first three elements in one, the rest in the other), the compiler
refuses it with `E0499`. `split_at_mut` first checks that `mid` is not past the length, and then, inside `unsafe`, makes two
slices straight from the address. The two slices change different elements of the same array, so the last line prints
`[11, 20, 30, 41, 50]`.

The two slices share an array but never an element, so both may be written at once. Three things make this good unsafe
code, and they are the rules for your own: the unsafe block is short and sits in one small function; the check that
makes it sound (`mid <= len`) is right above it; and the function is safe to call, so nothing outside sees a raw pointer.
Write `unsafe` only when no safe construct can express what you need, and comment the block with the reason it is sound.

***

## WebAssembly: Rust in the Browser and Node

### What WebAssembly Is

> **📖 Glossary**
> - **Binary format**: a format for machines to read, not for people.
> - **Target**: the kind of thing you tell the compiler to translate for. x86 and ARM are two common
>   processors, each with a format of its own.
> - **Virtual machine**: a "small computer" imitated in software.
> - **Sandbox**: a small enclosed environment that cannot get out; what is inside cannot touch what is
>   outside.
> - **DOM**: the structure of a web page in the browser; every button and every piece of text on the
>   page is in it.

> **💡 Analogy**
> Once a document has been saved as a PDF, a reader of any brand can open it. WebAssembly is the PDF of the program
> world: a program is "saved" as a `.wasm` file, and browsers and Node both come with something that can run it.
>
> In program terms: the original document is your Rust code; "saving as PDF" is compiling with the
> `wasm32-unknown-unknown` target; the "PDF file" you get is the `.wasm` file; the reader is the part
> of the browser or of Node that runs WebAssembly.

WebAssembly, or Wasm, is a binary format for compiled programs. A `.wasm` file holds instructions for a small virtual machine;
the browser or Node compiles them to machine code (the instructions a processor runs directly) and runs them at near-native
speed (the speed of a program compiled specially for this computer). To the Rust compiler it is simply another
target, like x86 or ARM: `wasm32-unknown-unknown` ("32-bit Wasm, no operating system") produces a `.wasm` file instead of an
executable. Rust needs no garbage collector, so nothing the size of a JavaScript engine ships with your code.

- **It is sandboxed.** A module has its own block of memory and cannot read the page, the network or files on disk. It
  can only compute, and call functions that the JavaScript side hands to it. Even the `unsafe` code from the first half
  cannot escape this block.
- **Its values are numbers.** At this level a value is an integer or a float. A JavaScript string, object or array is
  copied and re-encoded by glue code, or passed as an opaque handle (a handle is like a claim ticket: with it you can
  find the value, but you cannot see what is inside it).

The first point decides the usual split of a page: JavaScript owns the interface, since the DOM belongs to JavaScript (Rust
uses `web-sys`, below), and Rust does the heavy calculation — parsing (taking a piece of text apart according to its format
and understanding it), image or audio processing, searching, cryptography (calculations such as encrypting and decrypting).

### Setting Up the Tools

You need the Wasm target for the compiler, the build tool `wasm-pack`, and a library crate (a library crate is a package that
exists for others to use; it cannot run on its own):

```bash
$ rustup target add wasm32-unknown-unknown
$ cargo install wasm-pack
$ cargo new --lib hello_wasm
```

In order, the three commands do this: they add the Wasm target to the compiler; they install `wasm-pack` with Cargo (Rust's
butler tool); they create a library crate called `hello_wasm` (`--lib` means "this is a library, not an executable
program").

`cargo install wasm-pack` builds the tool from source, which takes a while; on supported platforms `npm install -g wasm-pack`
downloads a ready-built binary instead (documentation: https://wasm-bindgen.github.io/wasm-pack/). In the `Cargo.toml` that
`cargo new` wrote, add a `[lib]` section and two dependencies under `[dependencies]` (dependencies are crates written by
other people that your code uses):

```toml
[lib]
crate-type = ["cdylib"]     # a dynamic library — for this target, the .wasm file

[dependencies]
wasm-bindgen = "0.2"
js-sys = "0.3"
```

`crate-type = ["cdylib"]` means: compile this crate into a dynamic library (a compiled library file for other programs to
call) — for this target, that is the `.wasm` file. `wasm-bindgen` and `js-sys` are the two dependencies used from here on.
Until you reach the step that uses `js-sys`, a newer cargo warns `unused dependency` (a dependency that has been added but
not used yet). It does not affect compiling or running, so do not follow it and delete that line.

### Exporting a Function

> **📖 Glossary**
> - **Import and export**: exporting is a code file showing its functions for others to use; importing
>   is another file taking those functions and using them.
> - **ES modules**: the way JavaScript splits code into files that import from and export to each
>   other (Chapter 8).

A Rust module built for `--target web` (below) is a package like any other: you import `init` and the exported functions.

```js
// JavaScript — main.js in the browser, as an ES module
import init, { add, greet } from "./pkg/hello_wasm.js";

await init();                 // fetches hello_wasm_bg.wasm and starts the module
console.log(add(2, 3));       // 5
console.log(greet("Ada"));    // Hello, Ada!
```

Until `await init()` has finished, `add` and `greet` cannot be used. Both functions are written in Rust, like this:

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

### Passing Structs and `Option`

> **📖 Glossary**
> - **Class**: a type that packs a few related values (called fields) together with the functions that
>   work on them (called methods).
> - **Constructor**: the code that runs when a new object is made. In JavaScript, writing `new Score(…)`
>   calls it.
> - **Property**: one value inside an object, written `score.name`.

Exported functions do more than pass numbers and strings back and forth. The pieces of data that JavaScript keeps in one
object are a struct in Rust. Mark it with `#[wasm_bindgen]` and it can cross the border, arriving in JavaScript as a class.
First the version written in JavaScript alone:

```js
// JavaScript — a class that keeps "name, points, bonus" together
class Score {
  constructor(name, points, bonus) {
    this.name = name;
    this.points = points;
    this.bonus = bonus;       // undefined when there is no bonus (there is no value here)
  }

  total() {
    return this.points + (this.bonus ?? 0);   // ??: when the left side is null or undefined, use the right side instead
  }
}

const score = new Score("Ada", 90, undefined);
score.name = "Grace";
console.log(score.name, score.bonus, score.total());   // Grace undefined 90
```

`total()` is a method, and `??` makes it treat a missing bonus as `0`. The next block gives JavaScript a class that behaves
almost the same, with the code written in Rust:

```rust
// Rust — src/lib.rs: a struct marked #[wasm_bindgen] is a class in JavaScript
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Score {
    name: String,
    points: f64,
    bonus: Option<f64>,       // None when there is no bonus
}

#[wasm_bindgen]
impl Score {
    #[wasm_bindgen(constructor)]                 // lets JavaScript create it with new Score(…)
    pub fn new(name: String, points: f64, bonus: Option<f64>) -> Score {
        Score { name, points, bonus }
    }

    #[wasm_bindgen(getter)]
    pub fn name(&self) -> String {
        self.name.clone()                        // a string has to be copied to be handed over
    }

    #[wasm_bindgen(setter)]
    pub fn set_name(&mut self, name: String) {   // the name must start with set_; the property is the name after it
        self.name = name;
    }

    #[wasm_bindgen(getter)]
    pub fn bonus(&self) -> Option<f64> {
        self.bonus
    }

    pub fn total(&self) -> f64 {                 // an ordinary method, with no annotation
        self.points + self.bonus.unwrap_or(0.0)
    }
}
```

What the Rust code above does: the struct `Score` and the `impl` block that hangs its methods under it are both marked
`#[wasm_bindgen]`. The `#[wasm_bindgen(constructor)]` above `new` makes it the constructor on the JavaScript side. A method
marked `getter` becomes a read-only property in JavaScript; a method marked `setter` makes that property changeable, and its
name has to start with `set_`. `total` is simply an ordinary method. The type of `bonus` is `Option<f64>`: `Some(2.5)` arrives
in JavaScript as `2.5` and `None` as `undefined`; the other way round, both `undefined` and `null` coming from JavaScript
become `None`. So this is how the JavaScript side can use it, almost the same as the class before:

```js
// JavaScript — the same lines, with Score written in Rust this time
import init, { Score } from "./pkg/hello_wasm.js";

await init();
const score = new Score("Ada", 90, undefined);   // the third argument is undefined: the Rust side receives None
score.name = "Grace";                            // this line calls Rust's set_name
console.log(score.name, score.bonus, score.total());   // Grace undefined 90
```

Two things differ from a JavaScript class. First, `#[wasm_bindgen]` has to be written in three places: above the struct,
above the `impl`, and above the constructor. The one above the struct is the easiest to forget; without it, exporting a
function that uses `Score` gives an error that is hard to make sense of, whose first line is
``error[E0277]: the trait bound `Score: RefFromWasmAbi` is not satisfied`` (Common Mistakes later in this chapter shows how to
read it). Second, the data of `Score` lives in the Wasm module's own memory, and `score` on the JavaScript side is only a
handle to it: every time `score.name` is read, Rust has to copy the string and hand the copy over.

### Objects and Callbacks

> **📖 Glossary**
> - **Handle**: a value you need in order to give instructions to something (Chapter 13). An "opaque
>   handle" means: you can hold it and pass it around, but you cannot see its contents.
> - **Callback**: a function you hand to someone else, for them to call at the right moment.
> - **Closure**: a small function that can be stored and called later, and that remembers the variables
>   it used from outside itself.
> - **Serialization**: packing something up as text or bytes so that it can be stored and sent;
>   deserialization is unpacking it again.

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

What the Rust code above does: `apply` receives a JavaScript function `f` and a float `x`. `f.call1(…)` means "call `f` and
pass it `x`"; the result goes into `result` first. If the call goes wrong, `?` returns the error, and it reaches the JavaScript
side unchanged. `as_f64()` tries to take the result as a float; when it is not one, `ok_or_else(…)` makes an error. On the
JavaScript side, `apply((x) => x * 2, 21)` gives `42`: `(x) => x * 2` is an arrow function that receives a number and returns
its double.

By default the JavaScript name is the Rust name; `js_name` sets another one. When the error type is `JsValue`, an `Err` result
becomes a JavaScript exception on the other side (the way a program reports an error and cuts the current piece of code short),
so the caller can use `try`/`catch` as usual. For plain data, do not read it field by field: convert the
whole object instead. `serde` (Chapter 15.1) does the conversion, and the crate `serde-wasm-bindgen` connects it to `JsValue`
with `serde_wasm_bindgen::from_value(value)?` (a JS object becomes a struct that derives `Deserialize`; deriving, or `derive`,
means letting the compiler write the conversion code for it) and `serde_wasm_bindgen::to_value(&value)?` (the way back).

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

What the Rust code above does: `window()` gets the browser window, `.document()` gets the page, and
`get_element_by_id("click-me")` finds the element whose `id` is `click-me` on the page; if there is none, it returns an
error. Then it makes a closure whose job is "change the text inside this element to `clicked!`", and
`add_event_listener_with_callback` registers it as the handler for this element's "click" event: from then on, every time
somebody clicks it, the closure is called once.

`Closure::new` wraps a Rust closure as a JavaScript function. A closure handed to JavaScript must be kept alive by
hand: `forget()` never runs its destructor, so it stays valid for as long as the page lives.

### Building and Calling the Module

```bash
$ wasm-pack build --target web
```

`wasm-pack` compiles the crate and writes a folder `pkg` next to `src`: the compiled code `hello_wasm_bg.wasm`, the
JavaScript glue `hello_wasm.js`, TypeScript types `hello_wasm.d.ts` (a description that tells the editor the parameter and
return types of every exported function), a `package.json`, a copy of the `README.md` and a few internal files. You can
publish that folder to npm or copy it into your front end. The default build is a release build;
pass `--dev` while developing, it is much faster. The `--target` option decides how the `.wasm` file is loaded:

| `--target` | For | How JavaScript uses it |
|---|---|---|
| `bundler` (the default) | a bundler such as webpack | `import { add } from "./pkg/hello_wasm.js"`; there is no `init()`, the bundler loads the `.wasm` file |
| `web` | a page without a bundler | `import init, { add } from "./pkg/hello_wasm.js"`, then `await init()`, which fetches the `.wasm` file |
| `nodejs` | Node | `const { add } = require("./pkg/hello_wasm.js")`; the module loads the `.wasm` file from disk by itself |

> **📖 Glossary** (terms of this table)
> - **Bundler**: a tool that combines many code files into one (or a few) files; webpack and Vite are
>   two (Chapter 1).
> - **`require(...)`**: the other way of importing in Node; it does the same job as `import`.
> - **Default value**: the value a tool uses by itself when you leave the option out.

The difference between the three rows is this. With `bundler`, the bundler loads the `.wasm` file along the way, so `add` can
be used as soon as you have it; there is no `init()` function at all. With `web`, `init()` is what fetches the `.wasm` file,
so you have to wait for it to finish first. With `nodejs`, the module reads the `.wasm` file from disk by itself as soon as it
is imported, so again there is nothing to wait for.

For `web`, load the page from a local web server (`npx serve`), not by opening the HTML file: browsers do not let a page opened
from disk fetch files. At the time of writing, webpack and Vite build this package as it is, without a setting or a plugin; for
the default `bundler` package it depends on their version: older ones need a setting or a plugin (Chapter 15.2). A top-level
`await init()` — an `await` written at the very top level of the file — needs a modern build target: the bundler has to be
willing to generate fairly new JavaScript for it. At the time of writing, Vite 7 and later accept it; Vite 6 does not until you
raise `build.target` (meaning "generate code for newer browsers").

### Panics and Size

A panic inside the module (the program meeting an error it cannot go on with, and stopping on the spot) — an index out of
bounds, for example, or an `unwrap` on `None` (which takes the value out of the box, and crashes when there is none) — stops
the call. JavaScript sees only a `RuntimeError: unreachable`, not the message of the panic. The `console_error_panic_hook`
crate prints that message to the browser console (the place in the browser where developers read messages); it is not
available to this book's checker, so the block is not compiled:

```rust,ignore
// Rust — needs console_error_panic_hook = "0.1" in Cargo.toml; call setup() once, right after init()
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn setup() {
    console_error_panic_hook::set_once();   // from now on, a panic prints its message before the module stops
}
```

What the Rust code above does: after `setup()` has been called once, a panic anywhere in the module first prints its message,
and only then stops. Calling it once, right after `init()`, is enough.

Two rules of thumb. Measure first: Rust in Wasm is usually faster than JavaScript for heavy calculation, not for everything.
And keep the module small: the `.wasm` file is downloaded like a script, and every dependency adds to it.

### Common Mistakes

**Mistake 1: believing that `unsafe` lets you get around the borrow checker.** You want to change both halves of an array at
the same time, and the compiler reports `E0499`, because, as Chapter 7 said, there can be only one mutable reference at a
time. Some readers think: "Does `unsafe` not switch the checks off?" and write this:

```rust,ignore
// Rust — ❌ unsafe does not switch off the borrow checker
fn main() {
    let mut scores = [10, 20, 30, 40];
    unsafe {
        let left = &mut scores[..2];
        let right = &mut scores[2..];
        left[0] += 1;
        right[0] += 1;
    }
    println!("{scores:?}");
}
```

The compiler gives two messages:

```text
warning: unnecessary `unsafe` block
 --> src/main.rs:4:5
  |
4 |     unsafe {
  |     ^^^^^^ unnecessary `unsafe` block
  |
  = note: `#[warn(unused_unsafe)]` (part of `#[warn(unused)]`) on by default

error[E0499]: cannot borrow `scores` as mutable more than once at a time
 --> src/main.rs:6:26
  |
5 |         let left = &mut scores[..2];
  |                         ------ first mutable borrow occurs here
6 |         let right = &mut scores[2..];
  |                          ^^^^^^ second mutable borrow occurs here
7 |         left[0] += 1;
  |         ------- first borrow later used here
  |
  = help: use `.split_at_mut(position)` to obtain two mutable non-overlapping sub-slices
```

You need not read all of it; look at two places only. The ``unnecessary `unsafe` block`` in the warning at the start (an
`unsafe` block that is not needed) says: there is no operation in this block that needs `unsafe`. In the error after it, two
arrows point at `scores` on line 5 and line 6: the same `scores` is borrowed as mutable twice at the same time. `unsafe`
allows only the four kinds of operation listed at the start of this chapter; the borrow check goes on as before, so the
`E0499` is reported word for word, exactly as it should be.

How to fix it: the standard library already has `split_at_mut`, which is exactly the "safe function around a small unsafe
block" from earlier. With it, you do not write a single line of `unsafe`:

```rust
// Rust — ✅ the standard library's split_at_mut cuts the array into two halves that can both be changed
fn main() {
    let mut scores = [10, 20, 30, 40];
    let (left, right) = scores.split_at_mut(2);   // split at index 2
    left[0] += 1;
    right[0] += 1;
    println!("{scores:?}");                       // [11, 20, 31, 40]
}
```

**Mistake 2: the `#[wasm_bindgen]` above the struct is missing.** When exporting a function that uses a struct, it is easy
to remember the attribute on the function only:

```rust,ignore
// Rust — ❌ the function is marked #[wasm_bindgen], the struct is not
use wasm_bindgen::prelude::*;

pub struct Player {
    name: String,
    level: u32,
}

#[wasm_bindgen]
pub fn describe(player: &Player) -> String {
    format!("{} (level {})", player.name, player.level)
}
```

The error is full of words that mean nothing to you; that is fine, look only at the arrows (only the first error is quoted
below):

```text
error[E0277]: the trait bound `Player: RefFromWasmAbi` is not satisfied
 --> src/lib.rs:9:1
  |
9 | #[wasm_bindgen]
  | ^^^^^^^^^^^^^^^ unsatisfied trait bound
  |
help: the trait `RefFromWasmAbi` is not implemented for `Player`
 --> src/lib.rs:4:1
  |
4 | pub struct Player {
  | ^^^^^^^^^^^^^^^^^
  = help: the following other types implement trait `RefFromWasmAbi`:
            JsNullable<T>
            JsOption<T>
            JsValue
            Undefined
            [MaybeUninit<f32>]
            [MaybeUninit<f64>]
            [MaybeUninit<i16>]
            [MaybeUninit<i32>]
          and 23 others
  = note: this error originates in the attribute macro `wasm_bindgen` (in Nightly builds, run with -Z macro-backtrace for more info)
```

Two arrows, one pointing at `#[wasm_bindgen]` on line 9 and one at `pub struct Player` on line 4; read the two lines together
and you have the reason. `E0277` is the kind of error you met in Chapter 6: a type does not implement a trait (a list of
abilities). The one missing here is `RefFromWasmAbi`, which you can read as the ability to "hand the value that came across
the border to the function as a borrowed `Player`". The compiler reports the very same error once more, on the parameter
`player` of line 10.

Why it happens: the `#[wasm_bindgen]` on the function looks at every type the function uses and prepares the "how to translate
it" code for each of them. Integers, strings and `Option` it knows by nature; for a struct you defined yourself, it needs the
`#[wasm_bindgen]` above the struct to know how to translate it. Without that one, `Player` becomes a type that "cannot be
translated".

How to fix it: mark the struct and the `impl` as well, and give it a constructor; that is what lets the JavaScript side make one
with `new Player(…)`:

```rust
// Rust — ✅ the struct and the impl are marked with #[wasm_bindgen] too
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Player {
    name: String,
    level: u32,
}

#[wasm_bindgen]
impl Player {
    #[wasm_bindgen(constructor)]
    pub fn new(name: String, level: u32) -> Player {
        Player { name, level }
    }
}

#[wasm_bindgen]
pub fn describe(player: &Player) -> String {
    format!("{} (level {})", player.name, player.level)
}
```

On the JavaScript side, `describe(new Player("Ada", 7))` gives `"Ada (level 7)"`. There is also one more error that explains
itself: `error: can only #[wasm_bindgen] public functions`, meaning that the exported function is missing its `pub`.

### Going Deeper

> **💡 Analogy**
> The head chef of a restaurant writes the recipe of a dish on a card and hands it to a cook. The card says: "This dish needs
> an open flame. Before you light it, make sure the extractor hood is on." The card itself is not the dangerous act; it is a
> reminder slip. What is dangerous is the moment the cook lights the flame. A careful cook circles just the "light the flame"
> step and writes next to it "why lighting it is safe at this point", instead of circling the whole card.
>
> In program terms: the card is the `unsafe fn`, reminding the caller "there are conditions for you to promise"; the circled
> "light the flame" is the `unsafe { }` in the function body; the note next to it is the comment right beside that
> `unsafe { }`.

Earlier in this chapter you saw this shape: the body of `unsafe fn get_unchecked` wrapped in an `unsafe { }` of its own. Two
`unsafe`s nested like that look redundant, but each has its own job.

- **`unsafe fn`** is written on the definition of a function, and it speaks to the caller: "before you call me, you have to
  promise some things." So the line that calls it has to be inside `unsafe { }` as well.
- **`unsafe { }`** is written inside the function body, and it circles the dangerous lines. In the 2021 edition the body of an
  `unsafe fn` was automatically an `unsafe` block already, so this layer could be left out; but it is better to write it,
  because you can see at a glance which line has the dangerous operation, and why it is safe.

Here is the recommended shape. It still uses the "pointer that may be null"; only the dangerous step has moved into an
`unsafe fn`, so that the three kinds of `unsafe` each sit in their place:

```rust
// Rust — the recommended shape: unsafe { } inside an unsafe fn too, with the reason written next to it
unsafe fn double_at(pointer: *const i32) -> i32 {
    // SAFETY: the caller promises that pointer is not null and points at a live i32
    unsafe { *pointer * 2 }
}

fn doubled(pointer: *const i32) -> Option<i32> {
    if pointer.is_null() {
        return None;
    }
    Some(unsafe { double_at(pointer) })     // whoever calls an unsafe fn has to write unsafe { } too
}

fn main() {
    let score = 21;
    let present: *const i32 = &score;
    let missing: *const i32 = std::ptr::null();
    println!("{:?} {:?}", doubled(present), doubled(missing));   // Some(42) None
}
```

What the Rust code above does: `double_at` does not check the pointer itself; it writes "the pointer is not null, and what it
points at is still alive" down as conditions and leaves them to the caller to promise. The one that keeps this promise is
`doubled`: it checks `is_null()` first and then calls inside `unsafe { }`. A comment starting with `SAFETY` is the convention of
the Rust community for saying "why this unsafe code is safe". When you write one, state the premises this code relies on; if
you cannot state them, you most likely have not checked enough.

In the 2024 edition this layer of `unsafe { }` has to be written: the body of an `unsafe fn` is no longer automatically an
`unsafe` block, and leaving it out gets a warning from the compiler. Remove the `unsafe { }` from `double_at` above and compile
under the 2024 edition, and this is the warning you get (only the main parts are quoted; the line numbers are as they are when
the function stands alone at the top of `main.rs` — change the complete block above instead, and you will see line 4 and
line 2):

```text
warning[E0133]: dereference of raw pointer is unsafe and requires unsafe block
 --> src/main.rs:2:5
  |
2 |     *pointer * 2
  |     ^^^^^^^^ dereference of raw pointer
  |
  = note: raw pointers may be null, dangling or unaligned; they can violate aliasing rules and cause data races: all of these are undefined behavior
note: an unsafe function restricts its caller, but its body is safe by default
 --> src/main.rs:1:1
  |
1 | unsafe fn double_at(pointer: *const i32) -> i32 {
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

This line in it, `an unsafe function restricts its caller, but its body is safe by default`, is exactly the division of work
described above. So whichever edition you use, it is recommended that you write this layer of `unsafe { }`, as above.

> 📌 **See also**: [Ch. 14.1 — Testing](ch14-1-testing.md) covers `cargo test`, which tests functions such as `luhn_valid`
> without a browser; [Ch. 15.1 — Essential Crates for JavaScript Developers](ch15-1-essential-crates-for-javascript-developers.md)
> covers `serde`; [Ch. 15.2 — Incremental Adoption Strategy](ch15-2-incremental-adoption-strategy.md) places a Wasm module in
> an existing project. The Rust and WebAssembly book (https://rustwasm.github.io/docs/book/) is the official guide, though its
> site said it was no longer maintained when this book was written.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: A Card-Number Validator for JavaScript</strong> (click to expand)</summary>

**Challenge**: Export a function that JavaScript calls as `luhnValid("4242 4242 4242 4242")`, using the Luhn check that
card numbers are built around. Spaces and hyphens are ignored. From the right, every second digit is doubled and 9 is
subtracted if the result is above 9. The number is valid when it has at least one digit and the digit sum ends in `0`.

1. Give the function the JavaScript name `luhnValid`.
2. Skip every character that is not a digit: `char::to_digit` returns an `Option` for that.
3. Do not allocate: walk the `&str` with `chars().rev()`.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — a pure function exported to JavaScript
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

What the Rust code above does: `chars()` takes the number apart into single characters; `filter_map` with `to_digit(10)` turns digit
characters into numbers and skips everything that is not a digit; the `.rev()` at the end makes it walk from the last one
backwards. `double` is a switch that flips at every step, so every second digit gets doubled. At the end `digits > 0` checks
"there is at least one digit", and `sum % 10 == 0` checks "the sum ends in `0`".

**Key takeaway**: a pure function over a `&str` is ordinary Rust; `#[wasm_bindgen]` and one `js_name` are all it takes to
call it from a web page, where `luhnValid("4242 4242 4242 4243")` is `false`.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: A Safe Wrapper for a Function That Does Not Check Indexes</strong> (click to expand)</summary>

**Challenge**: The `swap_unchecked` below can swap the values at two positions of an array, but it does not check whether
the indexes are out of bounds. Write a safe wrapper function for it: swap only when both indexes are in range, and return
`true`; when one of them is out of bounds, do nothing and return `false`.

```rust,ignore
// Rust — starting code: swap_unchecked assumes that a and b are both in bounds
unsafe fn swap_unchecked(values: &mut [i32], a: usize, b: usize) {
    // SAFETY: the caller promises that a and b are both in bounds, so there is a valid i32 at each of these two addresses
    unsafe { std::ptr::swap(values.as_mut_ptr().add(a), values.as_mut_ptr().add(b)) }   // swaps the values at these two addresses
}

fn main() {
    let mut scores = [10, 20, 30, 40];
    // call your function here
}
```

1. The function is called `swap`, with the signature `fn swap(values: &mut [i32], a: usize, b: usize) -> bool`.
2. Before calling `swap_unchecked`, check that both `a` and `b` are smaller than `values.len()`; when one is out of bounds,
   return `false`.
3. The call goes inside `unsafe { }`, with a line of comment above it that starts with `// SAFETY:` and says why it is safe.
4. Call it twice in `main`: `swap(&mut scores, 0, 3)` and `swap(&mut scores, 1, 9)`. Print the return value of each on its own
   line, then print `scores`.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — the check outside, unsafe around the one call only
unsafe fn swap_unchecked(values: &mut [i32], a: usize, b: usize) {
    // SAFETY: the caller promises that a and b are both in bounds, so there is a valid i32 at each of these two addresses
    unsafe { std::ptr::swap(values.as_mut_ptr().add(a), values.as_mut_ptr().add(b)) }
}

fn swap(values: &mut [i32], a: usize, b: usize) -> bool {
    if a >= values.len() || b >= values.len() {
        return false;                 // one is out of bounds: do nothing
    }
    // SAFETY: a and b were checked to be in range above, so there is a valid i32 at each of these two addresses
    unsafe { swap_unchecked(values, a, b) };
    true
}

fn main() {
    let mut scores = [10, 20, 30, 40];
    println!("{}", swap(&mut scores, 0, 3));     // true
    println!("{}", swap(&mut scores, 1, 9));     // false
    println!("{scores:?}");                      // [40, 20, 30, 10]
}
```

What the Rust code above does: `swap` is a safe function: nothing can go wrong when it is called, because the out-of-bounds case
returns before `unsafe` is ever reached. The `SAFETY` comment in `swap` states the premise this call relies on, and what keeps
that premise is exactly the `if` above it. The layer of `unsafe { }` in `swap_unchecked` follows the shape recommended in Going
Deeper: the comment next to it says what the caller has to promise. Note that `swap(&mut scores, 1, 9)` returns `false`, and
that time the array is left untouched.

**Key takeaway**: a safe wrapper always has the same shape: check every condition outside `unsafe`, then call the unsafe
function in a very short `unsafe { }`, with the reason it is safe written next to it.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Exporting a Function That May Have No Result</strong> (click to expand)</summary>

**Challenge**: Export a function that JavaScript calls like this: `firstWordStarting("rust is fun", "i")` gives `"is"`, and
`firstWordStarting("rust is fun", "z")` gives `undefined` (none was found).

1. The Rust function is called `first_word_starting`; the name on the JavaScript side is `firstWordStarting`.
2. It takes two parameters, `sentence: &str` and `letter: &str`, and returns `Option<String>`.
3. When nothing is found, do not panic and do not return an empty string: return `None`.
4. Hints: `split(' ')` cuts a sentence into words and gives an iterator (the conveyor belt of Chapter 12); `find` (Chapter 12)
   takes out the first element that meets the condition and gives an `Option<&str>`; `starts_with` tells whether a string
   begins with something; `map` turns the word that was found into a `String`.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — an exported function that returns Option<String>
use wasm_bindgen::prelude::*;

#[wasm_bindgen(js_name = "firstWordStarting")]
pub fn first_word_starting(sentence: &str, letter: &str) -> Option<String> {
    sentence
        .split(' ')                              // one word at a time
        .find(|word| word.starts_with(letter))   // the first one that starts with letter
        .map(|word| word.to_string())            // a &str has to become a String to be handed over
}
```

What the Rust code above does: `split(' ')` takes the sentence apart, and `find` takes out the first word that starts with `letter`;
when there is none, it is `None`. `find` gives an `Option<&str>`, and what can be handed to JavaScript is an `Option<String>`
(earlier in this chapter you saw that `Option<&str>` does not work), so `map` turns the word into a `String`. The return type
is `Option<String>`, so `None` arrives on the JavaScript side as `undefined`.

**Key takeaway**: `Option<T>` is the way to say "maybe nothing" across the border: the Rust side returns `None`, the JavaScript
side receives `undefined`, and neither side has to throw an exception.

</details>
</details>

***
