## Concurrency

> **What you'll learn:** how Rust's threads differ from the JavaScript event loop and from Web
> Workers, how to start a thread with `thread::spawn` and collect its result, how to share a value
> between threads with `Arc` and `Mutex`, how to pass messages through a channel, and what `Send`
> and `Sync` mean.
>
> **Difficulty:** 🔴 Advanced

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Concurrency / parallelism**: concurrency is one worker switching back and forth between several jobs, so that it looks as if they were being done at the same time; parallelism is several workers really working at the same time.
> - **Thread**: an independent line of work inside a program; think of it as one worker. Several threads can work at the same time, and they all look at the same memory.
> - **Main thread**: the thread that runs the code you wrote. JavaScript has only this one by default; to get another one, you need the Worker described below.
> - **Event loop**: JavaScript's dispatcher. Your code lines up in a queue, and the event loop takes one piece out at a time and runs it; only one piece is ever running at a given moment.
> - **Worker** (called a Web Worker in the browser): a small program that does its work on another thread in the background, in the browser or in Node. It can only talk to the main thread by messages, and the data in a message is a copy by default.
> - **Closure**: a small function that you can store and call later. The `|| { … }` syntax writes a closure.
> - **`move` closure**: a closure that is formally given the variables from outside that it uses, so that it owns them itself.
> - **Data race**: two threads touch the same memory at the same time, at least one of them is writing, and nothing makes them take turns — then nobody can say what the result will be.
> - **Thread-safe**: several threads can use it at the same time and nothing goes wrong.
> - **`Mutex<T>`**: a room that only one person may enter at a time: take the key to go in (lock it), give the key back when you leave (unlock it).
> - **`Arc<T>`**: one thing shared by several people, with a note on it saying how many are using it now; whoever leaves last turns off the light. The thread-safe version of `Rc`.
> - **Channel**: a conveyor belt: put on at one end, take off at the other.
> - **`thread::spawn`**: call in another worker and let them get on with it. It starts a new thread and hands a piece of code to that thread.
> - **`Send` / `Sync`**: two traits that mark a type as "thread-safe" (traits are covered in Chapter 10). `Send` says "a value of this type may be handed to another thread"; `Sync` says "several threads may share it at the same time".

JavaScript gives you one thread for your code and hides the rest behind an event loop. Rust gives you
the threads of the operating system, and then does something few mainstream languages do: it
refuses to compile a program in which two threads can corrupt the same value at the same time.

First, an analogy.

> **💡 Analogy**
> JavaScript is one worker with a to-do list. Every task is written on the list, and the worker does
> them one at a time; when a task means waiting (waiting for the network to answer, waiting for a
> timer to go off), the worker puts a mark next to it and moves on to the next one. So the worker
> only ever has one thing in hand, and nothing gets muddled.
>
> Rust (like most languages) lets you hire several workers who work at the same time. That is
> faster, but it has a downside: if two workers write into the same spreadsheet at the same time,
> the spreadsheet gets muddled. Rust's answer is to put a very strict inspector (the compiler) on the
> site: before anyone starts, it checks everybody's plan, and if there is even the slightest chance
> that two of them will write into the same cell, nobody starts.
>
> In program terms: the workers are threads — JavaScript has one, Rust can hire several; the tasks
> on the to-do list are the tasks (click handlers, timers, promises), and the dispatcher that hands
> them to the worker one at a time is the event loop. One worker switching between several jobs is
> concurrency; several workers really working at once is parallelism. The spreadsheet anyone may
> write into is the memory that several threads share (the same value); two people writing into the
> same cell at once is a data race; the strict inspector is the compiler, and "before anyone starts"
> is compile time (Chapter 1: the program is not running yet).

### JavaScript's Model: One Thread, Many Tasks

Everything your script does — click handlers, timers, promises — runs on one thread, one piece at a
time. Two pieces of your code never run at the same moment, so they can never modify a variable in the
middle of each other's work. Real parallelism comes from Workers, which run in separate threads and
talk to the main thread only by messages. The data in a message is copied, so the two sides never
share memory.

```js
// JavaScript — a Worker runs in another thread and receives a copy of the data
// main.js
const worker = new Worker("worker.js");
worker.postMessage([1, 2, 3, 4]);
worker.onmessage = (event) => console.log(event.data);     // 10

// worker.js
onmessage = (event) => {
  postMessage(event.data.reduce((sum, n) => sum + n, 0));
};
```

`main.js` creates a Worker and sends it the array `[1, 2, 3, 4]`; `worker.js` sums the copy it receives
and posts the total back, so `10` is printed.

### Rust's Model: Real Threads

A Rust program can start a thread of its own. Threads run at the same time, on separate cores when
there are any, and they all see the same memory.

```rust
// Rust — starting a thread and waiting for it
use std::thread;

fn main() {
    let handle = thread::spawn(|| {
        println!("hello from the new thread");
    });
    println!("hello from the main thread");
    handle.join().unwrap();      // wait here until the thread has finished
}
```

What the Rust code above does: `thread::spawn` takes a closure (the small piece of code `|| { … }`),
runs it on a new thread, and at the same time gives back a `JoinHandle`. A value of this kind, which
you have to hold in order to tell something what to do, is called a **handle**: only with this handle
can you wait for the thread to finish and ask it for its result. `handle.join()` means "wait until
that thread has finished"; it is a little like `await` on a promise, and in the end it gives back what
the closure returned. Run the program a few times and the two lines may come out in either order — that
is what running in parallel looks like.

### `move` Closures: Handing Data to a Thread

The new thread may still be running when the function that started it has returned. So it cannot
borrow a local variable — the variable could be gone by the time the thread uses it.

```rust
// Rust — a thread must own what it uses
use std::thread;

fn main() {
    let numbers = vec![1, 2, 3];
    // let handle = thread::spawn(|| println!("{:?}", numbers));
    // ❌ error[E0373]: closure may outlive the current function, but it borrows `numbers`, which is owned by the current function
    let handle = thread::spawn(move || println!("{:?}", numbers));   // the thread now owns the Vec
    handle.join().unwrap();
    // println!("{:?}", numbers);     // ❌ error[E0382]: borrow of moved value: `numbers`
}
```

`move` transfers ownership of `numbers` into the closure. Nothing is copied; the main thread simply
gives the value away and cannot touch it afterwards. This is why passing data to a thread is safe in
Rust without copying it the way `postMessage` does.

When you *do* want a thread to borrow a local value, say that the threads must all finish before the
function continues, with `thread::scope`:

```rust
// Rust — inside a scope, threads may borrow local variables
use std::thread;

fn main() {
    let numbers = vec![1, 2, 3];
    thread::scope(|scope| {
        scope.spawn(|| println!("borrowed: {numbers:?}"));
    });                              // the scope waits for its threads before it returns
    println!("{numbers:?}");         // borrowed: [1, 2, 3], then [1, 2, 3]
}
```

`thread::scope` makes sure that every thread started inside it has finished before `scope` ends,
which is why borrowing a local variable is safe: by the time of the `println!` line, the thread is
already gone.

### Scoped Threads Can Change Local Variables Too

The example above only lets a thread *look at* the borrowed variable. Letting it change the variable
works too: borrow it as a `&mut` (a mutable reference, Chapter 7). The compiler still checks the
borrowing rules: at any moment, only one thread may borrow a given piece of data in order to change
it.

> **💡 Analogy**
> You have a workbook and you ask two classmates to fill in half of the answers each. The workbook
> is still yours; it is only borrowed for a while. The strict inspector sets one condition: the first
> half goes to student A and the second half to student B, and the two halves must not overlap; until
> both of them have finished and given their half back, you may not touch a single word yourself.
>
> In program terms: the workbook is the main thread's array `numbers`; the two classmates are the two
> threads started inside `scope`; cutting the workbook into two halves that do not overlap is
> `split_at_mut(4)`; "borrowed to be written in" is `&mut`; the inspector waits for both halves to
> come back before it hands the workbook back to you, and that is `thread::scope` waiting for all its
> threads before it ends.

```rust
// Rust — inside a scope, two threads change the two halves of one array; nothing is copied
use std::thread;

fn double_all(slot: &mut [i32]) {
    for value in slot.iter_mut() {
        *value *= 2;
    }
}

fn main() {
    let mut numbers = [1, 2, 3, 4, 5, 6, 7, 8];
    let (first_half, second_half) = numbers.split_at_mut(4);   // cut into two halves that do not overlap; each is borrowed to be changed
    thread::scope(|scope| {
        scope.spawn(|| double_all(first_half));
        scope.spawn(|| double_all(second_half));
        // scope.spawn(|| double_all(&mut numbers));   // ❌ error[E0499]: cannot borrow `numbers` as mutable more than once at a time
    });                                                        // both threads have finished, and the borrows end here
    println!("{numbers:?}");                                   // [2, 4, 6, 8, 10, 12, 14, 16]
}
```

What the Rust code above does: `[1, 2, 3, 4, 5, 6, 7, 8]` is an array of 8 numbers. `split_at_mut(4)`
cuts it in two at index 4 and gives back two mutable references. Each thread takes one half and uses
`double_all` to multiply every number of its half by 2: `iter_mut()` is the "borrow them out one at a
time and change them" of Chapter 12, and `*value *= 2` means "multiply the number behind the reference
by 2". When `thread::scope` ends, both threads have finished, so what is printed is the doubled array.

The commented-out line tries to start one more thread that borrows the whole array to change it. That
is not allowed: the two mutable references `first_half` and `second_half` are still alive — the two
threads use them — so the compiler refuses to let the array be borrowed a third time. The error it
reports is `E0499`, the Chapter 7 rule that only one mutable reference may exist at a time. This is
exactly how the compiler rules out data races: at any moment, only one thread gets to change a given
piece of data.

Compared with `move`, this way does not hand the data over to the threads: nothing is copied, not
even once, and when the work is done the data is still in the main thread's hands. The price is that
the main thread has to stop at the end of the `scope` and wait for all the threads to finish.
JavaScript has no equivalent: an ordinary variable of the main thread cannot be borrowed by a Worker, so
the usual way to give one to a Worker is to copy it and send the copy.

### Getting a Result Back

The value a thread computes comes back through its `JoinHandle`.

```rust
// Rust — ten threads, ten results
use std::thread;

fn main() {
    let handles: Vec<_> = (1..=10)
        .map(|n| thread::spawn(move || n * n))
        .collect();
    let mut total = 0;
    for handle in handles {
        total += handle.join().unwrap();
    }
    println!("{total}");        // 385
}
```

Each thread squares one number. `join()` returns a `Result`: it is `Err` if the thread panicked, so
you learn about the failure instead of silently losing a result. The ten squares add up to 385.

### When a Thread Fails: Collecting the Results

The threads above always computed the right answer. Real work goes wrong: a thread may compute a
*failure*, or it may crash halfway through. How does the main thread get to know about both? First,
here is a convention that is common in JavaScript.

```js
// JavaScript — each Worker says in its reply whether it succeeded or failed
// main.js
for (const n of [9, -4, 16]) {
  const worker = new Worker("worker.js");
  worker.onmessage = (event) => {
    const result = event.data;          // { ok: true, value: … } or { ok: false, error: … }
    if (result.ok) {
      console.log(`the square root of ${n} is ${result.value}`);
    } else {
      console.log(`cannot take the square root of ${n}: ${result.error}`);
    }
  };
  worker.postMessage(n);
}

// worker.js
onmessage = (event) => {
  const n = event.data;
  if (n < 0) {
    postMessage({ ok: false, error: "negative numbers have no square root" });
  } else {
    postMessage({ ok: true, value: Math.sqrt(n) });
  }
};
```

`worker.js` answers with an object: `ok: true` together with the value, or `ok: false` together with
the reason. The main thread looks at `ok` and prints one of the two. Three lines come out — `the
square root of 9 is 3`, `cannot take the square root of -4: negative numbers have no square root`
and `the square root of 16 is 4` — and since it is not fixed which of the three Workers finishes
first, the order of the three lines may differ from run to run.

Note that nothing forces you to check `ok`. Code that forgets the `if (result.ok)` runs as usual, and
you only find out when it reads `result.value` and gets `undefined`.

You have already met the Rust counterpart: `Result` (Chapter 9). Let the closure return a `Result`,
and `join()` hands it back unchanged.

```rust
// Rust — a thread hands back a Result; the main thread keeps the successes and the failures apart
use std::thread;

fn square_root(n: f64) -> Result<f64, String> {
    if n < 0.0 {
        Err(format!("the negative number {n} has no square root"))
    } else {
        Ok(n.sqrt())
    }
}

fn main() {
    let numbers = [9.0, -4.0, 16.0];
    let handles: Vec<_> = numbers
        .iter()
        .map(|&n| thread::spawn(move || square_root(n)))
        .collect();

    let mut roots = Vec::new();
    let mut errors = Vec::new();
    for handle in handles {
        match handle.join().expect("the thread panicked") {
            Ok(root) => roots.push(root),
            Err(message) => errors.push(message),
        }
    }
    println!("{roots:?}");       // [3.0, 4.0]
    println!("{errors:?}");      // ["the negative number -4 has no square root"]
}
```

What the Rust code above does: `square_root` returns `Err` with a message for a negative number, and
`Ok` with the root for any other number. Three threads each compute one number; the main thread calls
`join()` on them one by one, in the order it started them, and `match` keeps the successes and the
failures apart in two vectors. So what is printed is `[3.0, 4.0]` and
`["the negative number -4 has no square root"]`.

Two details are worth noticing. First, if you leave out the `Err` arm, the `match` is not exhaustive
and the compiler stops you (Chapter 6.1); in JavaScript nobody does this check for you. Second,
which thread finishes first is not fixed, but `handles` is in the order the threads were started, so
joining them one by one puts the results in that order too — nothing gets jumbled.

> **💡 Analogy**
> You send several classmates to ask a teacher about different parts of the same exercise. Everyone
> who comes back has to hand in a slip of paper: either it has the answer on it, or it says "I could
> not find out, because…". One classmate falls over on the way and never comes back at all. You do
> not have to guess about that: roll call will show it.
>
> In program terms: the classmates are threads; the slip with the answer or with "could not find
> out" on it is the `Result` the closure returns; "roll call" is `join()`, which itself gives back a
> `Result`; "never came back" is a thread that panicked, and then `join()` gives back `Err`.

Back to the code: what `join()` gives back is a `Result` inside a `Result`. The outer one answers "did
this thread panic?", the inner one answers "is the result it computed OK?". The
`.expect("the thread panicked")` in front of the `match` opens the outer one first. What happens when
a thread really does panic?

```rust
// Rust — one thread panicked: join() tells you, while the other thread and the main thread carry on
use std::thread;

fn main() {
    let careful = thread::spawn(|| 6 * 7);
    let clumsy = thread::spawn(|| {
        panic!("this production line had an accident");     // this thread stops here
    });

    println!("the careful thread computed {}", careful.join().expect("it will not panic"));   // the careful thread computed 42
    println!("did the clumsy thread panic? {}", clumsy.join().is_err());           // did the clumsy thread panic? true
}
```

Chapter 9 said that a panic ends the program. More precisely, it ends only the thread in which the
panic happens. A panic in the main thread stops the whole program; a panic in a thread started with
`thread::spawn` leaves the other threads running, and the error message comes back through `join()`.

What the Rust code above does: the `clumsy` thread panics as soon as it starts, so its `join()` gives
back `Err`, and `is_err()` (seen in Chapter 1; it asks "is this an `Err`?") prints `true`; the
`careful` thread is not affected and computes `42` as usual. When you run the program, you also see a
message on the screen that starts with `thread '<unnamed>'` and contains `panicked`: that is Rust
reporting what happened to the thread that panicked, not a new error.

JavaScript in the browser behaves the same way: when code in a Worker throws and nothing catches it,
the main thread does not stop with it; an `error` event is simply fired on that Worker object. Write
`worker.onerror = (event) => …` beforehand and you can catch it. In Node, this `error` event must
have a listener: without a handler on the Worker, the main thread crashes too.

***

## Sharing a Value Between Threads

Now the interesting case: several threads change the same value.

### `Arc` and `Mutex`

If you reach for `Rc<RefCell<i32>>` from Chapter 7.1, the compiler stops you: `` `Rc<RefCell<i32>>` cannot be
sent between threads safely``. `Rc` and `RefCell` are made for one thread. Their thread-safe
counterparts are `Arc` and `Mutex`, used in exactly the same pattern:

```rust
// Rust — ten threads increment one counter
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter);      // one more owner of the same counter
        handles.push(thread::spawn(move || {
            let mut value = counter.lock().unwrap();   // wait for the lock
            *value += 1;
        }));                                            // `value` is dropped here: the lock is released
    }

    for handle in handles {
        handle.join().unwrap();
    }
    let result = *counter.lock().unwrap();
    println!("Result: {result}");       // Result: 10
}
```

What the Rust code above does: `Mutex::new(0)` puts the number 0 into the room; `Arc::new(…)` makes it
something ten threads share. Then ten threads are started. Each one calls `Arc::clone` to become one
more owner of the counter — nothing is copied — then goes into the room and adds one. After all ten
threads have finished, the main thread goes into the room and reads it once more: `10`.

> **💡 Analogy**
> A `Mutex` is a room that only one person may enter at a time, and the value lies inside it. Whoever
> wants to change the value takes the key at the door first (`lock()`), goes in, changes it, and puts
> the key back on the way out. There is only one key, so at most one person is inside at any moment,
> and two people can never change the value at the same time.
>
> In program terms: the room is the `Mutex<i32>`; taking the key and going in is `counter.lock()`;
> the key in your hand is the guard `value` it returns — as long as it exists, you are inside;
> "putting the key back on the way out" is the guard being dropped.

A **mutex** (mutual exclusion) is a lock around a value. `counter.lock()` waits until the lock is free
and returns a guard that behaves like `&mut i32`. Only one thread can hold the guard at a time, so
only one thread can change the number at a time. The guard releases the lock the moment it is
dropped: a guard stored in a variable (like `value` here) lives until the end of the braces around
it, and one that is not stored in a variable is dropped as soon as the statement is over. There is
no `unlock()` you have to remember to call, so you cannot forget to unlock.

`lock()` returns a `Result` because of *poisoning*: if a thread panics while holding the lock, the
value may be half-changed, and every later `lock()` reports an error. `unwrap()` says "crash too",
which is acceptable in an example; in a real program decide whether to recover or restart.

### Sharing a Mutable Number in JavaScript

You have just seen one counter that ten threads increment together. In JavaScript, the way to do the
same thing is `SharedArrayBuffer`: a block of memory that several threads can read and write
directly. The quick-reference row "SharedArrayBuffer — careful by hand" is about exactly this.

> **📖 Glossary** (terms of this section)
> - **Shared memory**: one block of memory that several threads can read and write directly, with no messages and no copying.
> - **`SharedArrayBuffer`**: a block of shared memory in JavaScript. What is sent to the Worker is not a copy; both sides look at the same block.
> - **`Int32Array`**: a way of looking at a block of memory as "a row of slots that hold integers".
> - **Atomic operation**: an operation that happens in one step, with no way for anybody else's operation to slip in between, such as "add one to this slot". The tools for atomic operations in JavaScript are called `Atomics`; in Rust, values that can be handled this way are called atomic types.

> **💡 Analogy**
> A scoreboard hangs on the classroom wall, and anyone may go and change it. If "add one point" takes
> two steps — look to see that it says 15, then change it to 16 — two people can look at the same
> time, both see 15, both write 16, and one point is lost for nothing. Replace it with a counter that
> has a knob: one click adds one, nobody can slip in during the click, and nobody's point is lost.
>
> In program terms: the scoreboard on the wall is the slot in the `SharedArrayBuffer`; "look first,
> then change" is `counter[0] += 1`; the counter with the knob is an atomic operation — `Atomics.add(…)`
> in JavaScript, `fetch_add(…)` in Rust.

```js
// JavaScript — ten Workers increment one counter: you need Atomics so that they do not overwrite each other
// main.js
const shared = new SharedArrayBuffer(4);          // 4 bytes of shared memory
const counter = new Int32Array(shared);           // seen as one slot that holds an integer
let finished = 0;
for (let i = 0; i < 10; i++) {
  const worker = new Worker("worker.js");
  worker.onmessage = () => {
    finished += 1;                                // the main thread handles the replies one at a time, so this cannot go wrong
    if (finished === 10) {
      console.log(Atomics.load(counter, 0));      // 10 — all ten Workers have added their 1
    }
  };
  worker.postMessage(shared);                     // what is sent is the same memory, not a copy
}

// worker.js
onmessage = (event) => {
  const counter = new Int32Array(event.data);
  // counter[0] += 1;                            // ❌ this line instead would not be safe: it is three steps — read, add one, write back
  Atomics.add(counter, 0, 1);                     // "add one" in a single step that nobody can slip into
  postMessage("done");
};
```

In `worker.js`, each Worker adds one to slot 0 with `Atomics.add(counter, 0, 1)` and replies `done`.
Each time the main thread receives a `done` it adds one to `finished`; only when all ten are in does
it read the slot with `Atomics.load(counter, 0)`, so it prints `10`.

The commented-out line is the version without the knob. If it replaced `Atomics.add`, ten Workers
would change the slot at the same time: two of them could read the same old number and write back the
same new one, and the result could be 9, or even less. A collision like that only happens when the
timing is exactly unlucky, though: with only ten increments, your own runs will print 10 most of the
time, and it may take many runs before you catch it happening once.

You do not need to worry about `finished += 1` here: the code that handles the replies runs on the
main thread, one reply at a time. In the browser, a page also has to meet some security conditions
(cross-origin isolation) before it is allowed to use `SharedArrayBuffer`.

Rust can share a number this way too, and without you having to be careful by hand: the compiler only
lets you touch it with things that are safe to read and write across threads.

```rust
// Rust — several threads add to one number: an atomic type, no key to take
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;

fn main() {
    let counter = Arc::new(AtomicUsize::new(0));      // usize: an integer type used for counting
    let handles: Vec<_> = (0..10)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                counter.fetch_add(1, Ordering::Relaxed);   // "add one" in a single step that nobody can slip into
            })
        })
        .collect();

    for handle in handles {
        handle.join().unwrap();
    }
    println!("{}", counter.load(Ordering::Relaxed));   // 10
}
```

What the Rust code above does: `AtomicUsize` is a "counter with a knob" that holds a `usize` (an
integer type used for counting). It is put into an `Arc`, and ten threads each call `fetch_add(1, …)`
once — one click. When they have all finished, the main thread reads the current value with
`load(…)`: `10`. `Ordering::Relaxed` says how much this operation promises: only that this one
increment does not collide with another one, with no extra promise about which of the other reads and
writes comes first. That is exactly what is needed here, so it is enough; the other values are
something to look up in the documentation of `std::sync::atomic` when you need them.

When do you use it, and when do you use `Mutex`? When what you change is a single simple number, or
when one step at a time is enough, an atomic type will do, and you save the business of taking the
key and giving it back. When several steps must happen with nobody slipping in between — "first
check that the balance is enough, then deduct the money" — you have to go into the `Mutex` room.

### Do Not Wait for Someone While You Hold the Key

The compiler can make sure that only one person holds the key at a time. What it cannot check is
something else: the person holding the key stops and waits for someone else, and that someone else
is waiting for the key.

> **📖 Glossary** (terms of this section)
> - **Deadlock**: two (or more) threads each waiting for the other, and none of them ever gets what it waits for. The program just hangs there: no error, and it never ends.

> **💡 Analogy**
> You are standing in the corridor clutching the only key to the room, waiting for the worker to come
> out of it. But the worker has never been inside the room at all: they are standing right next to
> you, waiting for you to give them the key. Neither of you moves, and neither of you can leave.
>
> In program terms: what clutches the key is the guard `key` held by the main thread; waiting for the
> worker to come out is `handle.join()`; the worker waiting for the key is the thread that is stuck
> on `lock()`.

The code below compiles, but as soon as you run it, it hangs forever. So it is only an example to
read: it is tagged `rust,ignore` and is not run. Do not copy it out and run it.

```rust,ignore
// Rust — ❌ this program compiles, but it hangs forever
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let key = counter.lock().unwrap();            // main thread: takes the key first and keeps holding it

    let worker_counter = Arc::clone(&counter);
    let handle = thread::spawn(move || {
        *worker_counter.lock().unwrap() += 1;     // worker: waits at the door for the key, forever
    });
    handle.join().unwrap();                       // main thread: holds the key while waiting for the worker, forever
    println!("{}", key);                          // this line is never reached
}
```

What is wrong: the guard `key` lives until the end of `main`, so the key stays in the main thread's
hand the whole time; yet the main thread stops and waits for the worker, while the worker is stuck
on `lock()`, waiting for the key. Each side is waiting for the other to move first.

There is only one rule: while you hold the key, do not wait for anyone, and do not call code that
might `lock()` itself. There are two ways to stay out of trouble. One is to do what the counter
example did earlier: `join()` first, wait until all the threads have finished, and only then go into
the room. The other is to put the few lines that must be done while holding the key inside a pair of
braces of their own; the guard is dropped at the closing brace, and the key goes back. And the same
person may not go in twice either: if you already hold the key and call `lock()` again, that second
`lock()` never gets an answer — the thread hangs, or panics.

### Channels: Passing Messages Instead

The other way to cooperate is not to share at all: send values from one thread to another through a
channel, as you would with `postMessage`.

```rust
// Rust — a channel from a producer thread to the main thread
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        for i in 1..=3 {
            tx.send(i).unwrap();
            thread::sleep(Duration::from_millis(100));
        }
    });                                          // `tx` is dropped here: no more messages

    for received in rx {
        println!("got {received}");              // got 1, got 2, got 3 — one every 0.1 s
    }
}
```

What the Rust code above does: `mpsc::channel()` makes a channel and gives back its two ends: `tx` is
the sending end, `rx` the receiving end. A new thread sends 1, 2 and 3 into the channel one after the
other, with a pause of 0.1 seconds after each. The main thread takes them out of the receiving end one
at a time with a `for` loop and prints them, so `got 1`, `got 2` and `got 3` appear, one every 0.1
seconds. In terms of the conveyor belt from the glossary: the belt is the channel, putting a parcel on
it is `tx.send(…)`, and standing at the other end taking the parcels off one by one is the
`for received in rx` loop.

`mpsc` stands for *multiple producer, single consumer*: any number of threads can send into the
channel (clone `tx` to get another sender — what is cloned is the sender, not the data you send), one
loop receives. Two properties make channels safe without locks:

- A value sent through the channel is **moved** to the receiver. The sender cannot use it afterwards,
  so there is still only one owner at a time.
- The `for` loop over `rx` ends by itself when every sender has been dropped, the way a stream ends.

Share with `Arc<Mutex<T>>` when every thread needs the same value; use a channel when work flows in
one direction.

### Large Data: Copy It or Hand Over the Original

The start of this chapter said that a Worker receives a copy of the data. That is the default. But
when the data is large — a few minutes of audio, say — copying it every time you send it is
wasteful. JavaScript has **transfer** for this: send the original across and keep nothing yourself.

> **📖 Glossary** (terms of this section)
> - **`ArrayBuffer`**: a block of raw memory in JavaScript: it has a size and no other structure.
> - **Transferable object**: something that can be transferred instead of copied, such as an `ArrayBuffer`.
> - **`byteLength`**: a number on an `ArrayBuffer` that says how many bytes the block of memory has.

```js
// JavaScript — postMessage copies by default; what you put in the transfer list is handed over
// main.js
const buffer = new ArrayBuffer(1024);          // 1024 bytes of empty memory
console.log(buffer.byteLength);                // 1024 — byteLength: how many bytes this memory has

const worker = new Worker("worker.js");
worker.postMessage(buffer);                    // default: a copy is sent, and the main thread keeps its own
console.log(buffer.byteLength);                // 1024

worker.postMessage(buffer, [buffer]);          // the second argument, [buffer], is the transfer list: the original is handed over
console.log(buffer.byteLength);                // 0 — the original no longer belongs to the main thread; only an empty shell is left
```

`postMessage(buffer)` with no second argument sends a copy, so the main thread's `buffer` still has
1024 bytes. The second call adds `[buffer]`, which means "transfer `buffer` itself". After that the
main thread's `buffer` is an empty shell, and `byteLength` is `0`.

A Rust channel sends the original itself, with no list to write:

```rust
// Rust — a channel sends the original itself: nothing is copied, and the sender cannot use the value afterwards
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    let data = vec![7u8; 1024];                    // 1024 bytes, each of them 7
    println!("sender: {} bytes", data.len());       // sender: 1024 bytes

    let handle = thread::spawn(move || {
        let received: Vec<u8> = rx.recv().unwrap();   // recv: take the next parcel; wait if there is none
        println!("receiver: {} bytes", received.len());   // receiver: 1024 bytes
    });
    tx.send(data).unwrap();                        // the ownership left together with the parcel; nothing was copied
    // println!("{}", data.len());                 // ❌ error[E0382]: borrow of moved value: `data`
    handle.join().unwrap();
}
```

What the Rust code above does: the main thread makes a channel, gives the receiving end `rx` to a new
thread and keeps the sending end `tx` itself. The direction is the opposite of the earlier example:
the main thread sends, the new thread receives. `rx.recv()` means "take the next parcel". Unlike
`for received in rx`, it takes only one: if there is a parcel on the belt it takes it, and if there is
not it stands there and waits; it returns `Err` only when every sender has been dropped and still
nothing came. `vec![7u8; 1024]` is a `Vec` of 1024 bytes, each of them 7. After the main thread sends
it into the channel with `tx.send(data)`, `data` no longer belongs to the main thread, and trying to
print `data.len()` gives the `E0382` of the comment.

Both sides do the same thing: no copying, the original goes to the other side, and you can never use
it again. The difference is that in JavaScript you have to remember to write the transfer list, and
if you forget, an extra copy is made silently; in Rust transferring is the default, and if you want
to keep a copy you have to say so explicitly with `data.clone()`, as in Chapter 7. Types that are
copied automatically, such as integers (`Copy` types, Chapter 7), are the exception: they are small
anyway, so a photocopy is made as they are handed over, and the sender still has its own.

***

## `Send` and `Sync`

How does the compiler know that `Arc` is fine in a thread and `Rc` is not? Through two marker traits.
Traits are covered in Chapter 10; a marker trait is a special kind of trait that has no methods on
it — it only puts a mark on a type:

- **`Send`**: a value of this type may be moved to another thread.
- **`Sync`**: a value of this type may be shared by reference between threads (several threads may
  hold a `&T` at once).

You do not implement them. The compiler works them out from the parts of a type: a struct is `Send`
when all its fields are. `Rc` is neither, because its counter is not safe to update from two threads.
`RefCell` is `Send` but not `Sync`, because its borrowing rules are checked per thread. `Arc<T>` is
both, provided `T` is. `thread::spawn` simply requires `Send + 'static` for the closure and its
values: `'static` is the bound from Chapter 7.2 that means "nothing borrowed with a shorter lifetime
inside", which is the earlier "a thread must own what it uses"; what you got with `Rc` was the `Send`
half not being met.

A **data race** means two threads reach the same memory at the same time and at least one of them
writes, with no synchronisation in between. Safe Rust — ordinary code, with no `unsafe` — rules it
out at compile time: the only ways to reach shared memory from several threads go through `Mutex`,
atomics (simple values that bring their own turn-taking, so that several threads can read and write
them at once without getting in a mess) or other tools that serialise the access.

### How Many Threads?

Every thread reserves its own stack (a block of memory for its local variables) and costs the
operating system some work to switch between, so "one thread per request" (a website starting a
thread for every visit it receives) does not scale to very many small tasks. For a handful of
long-running jobs, plain threads are the right tool. For thousands of small, mostly waiting tasks,
use async (Chapter 13.1): start a job and, instead of standing still waiting for it, come back and
deal with it once its result is there. For applying the same computation to a lot of data, let a
thread pool crate such as `rayon` do the bookkeeping — a thread pool is a group of workers that
stand ready and can work at the same time. `thread::available_parallelism()` tells you how many
threads the system can really run at once.

### Common Mistakes

The two errors you most easily run into in this chapter both come from "several threads changing the
same value".

**Mistake 1: only `Arc`, no `Mutex`.**

```rust,ignore
// Rust — ❌ this code does not compile: Arc without Mutex
use std::sync::Arc;
use std::thread;

fn main() {
    let counter = Arc::new(0);
    let counter_for_worker = Arc::clone(&counter);

    let handle = thread::spawn(move || {
        *counter_for_worker += 1;
    });
    handle.join().unwrap();
    println!("{counter}");
}
```

```text
error[E0594]: cannot assign to data in an `Arc`
  --> src/main.rs:10:9
   |
10 |         *counter_for_worker += 1;
   |         ^^^^^^^^^^^^^^^^^^^^^^^^ cannot assign
   |
   = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Arc<i32>`
```

Look only at the arrows: the `^^^^` points at the line `*counter_for_worker += 1`, and the headline
says that you cannot assign to the data in an `Arc`. The `help` line below gives the reason: changing a
value through `*` requires the `DerefMut` trait, and `Arc<i32>` does not implement it.

Why it is wrong: `Arc` does one thing only — it lets several threads hold the same value at the same
time. It is not in charge of who may change the value, and still less of taking turns. If this
compiled, starting two threads that add one at the same time would be a data race. How to fix it:
put a `Mutex` inside it and `lock()` before changing.

```rust
// Rust — ✅ Arc<Mutex<i32>> instead: Arc takes care of "sharing", Mutex of "taking turns to change"
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let counter_for_worker = Arc::clone(&counter);

    let handle = thread::spawn(move || {
        *counter_for_worker.lock().unwrap() += 1;      // take the key first, then add one; when the statement is over, the key goes back
    });
    handle.join().unwrap();
    println!("{}", counter.lock().unwrap());           // 1
}
```

**Mistake 2: giving an `Rc` to a thread.**

Earlier in this chapter you read that the compiler stops you when you try to share
`Rc<RefCell<i32>>` between threads. This is the message it prints:

```rust,ignore
// Rust — ❌ this code does not compile: an Rc is given to a thread
use std::cell::RefCell;
use std::rc::Rc;
use std::thread;

fn main() {
    let counter = Rc::new(RefCell::new(0));
    let counter_for_worker = Rc::clone(&counter);

    let handle = thread::spawn(move || {
        *counter_for_worker.borrow_mut() += 1;
    });
    handle.join().unwrap();
    println!("{}", counter.borrow());
}
```

```text
error[E0277]: `Rc<RefCell<i32>>` cannot be sent between threads safely
   --> src/main.rs:10:32
    |
 10 |       let handle = thread::spawn(move || {
    |                    ------------- ^------
    |                    |             |
    |  __________________|_____________within this `{closure@src/main.rs:10:32: 10:39}`
    | |                  |
    | |                  required by a bound introduced by this call
 11 | |         *counter_for_worker.borrow_mut() += 1;
 12 | |     });
    | |_____^ `Rc<RefCell<i32>>` cannot be sent between threads safely
    |
    = help: within `{closure@src/main.rs:10:32: 10:39}`, the trait `Send` is not implemented for `Rc<RefCell<i32>>`
note: required because `counter_for_worker` is used within this closure
   --> src/main.rs:11:10
    |
 11 |         *counter_for_worker.borrow_mut() += 1;
    |          ^^^^^^^^^^^^^^^^^^
note: required by a bound in `spawn`
   --> …/lib/rustlib/src/rust/library/std/src/thread/functions.rs:128:8
    |
 125 | pub fn spawn<F, T>(f: F) -> JoinHandle<T>
...
 128 |     F: Send + 'static,
    |        ^^^^ required by this bound in `spawn`
```

Look only at the arrows: the `^` marks point at the `thread::spawn` line, and the headline already
gives the reason: `` `Rc<RefCell<i32>>` cannot be sent between threads safely``. The `help` line says
the same thing: `Rc<RefCell<i32>>` does not implement `Send`. The last `note` points into a source
file of the Rust standard library itself; the path is different on every computer, and its beginning
is left out here. It is reminding you that `spawn` requires the closure you give it to satisfy
`Send + 'static`.

Why it is wrong: `Rc` counts "how many people are using it now", and if several threads change that
number at the same time, one of them can be left uncounted, so the compiler does not let it leave
its thread. How to fix it: use the thread-safe pair, as in the corrected code above — `Arc::clone`
instead of `Rc::clone`, and `lock()` instead of `borrow_mut()`.

### Going Deeper: What to Do About a Poisoned Lock

One loose end was left earlier: when a thread panics while it holds the key, the lock is
"poisoned", and every later `lock()` returns `Err`. The `unwrap()` in the example says "poisoned?
then I panic too". But a real program often cannot just crash. What then?

> **💡 Analogy**
> There is a room that only one person may enter at a time, and an account book lies inside it.
> Someone goes in to write an entry, faints halfway through and is taken to hospital; nobody knows
> which line they had got to. From then on there is a sign on the door: "there has been an accident in
> here". Everyone who comes later has to choose: see the sign and walk away, leaving their own work
> undone too; or make sure the book is not damaged, go in and carry on writing, and take the sign down
> on the way out.
>
> In program terms: the account book is the value inside the `Mutex`; the person who fainted is a
> thread that panicked while holding the guard; the sign is the "poisoned" mark; walking away is
> `lock().unwrap()`; carrying on with the book is `into_inner()`, which takes the key out of the
> error; taking the sign down is `clear_poison()`.

First, be clear about what is inside the `Err`. The `Err` that `lock()` gives back when something
went wrong is not an error message; it is a `PoisonError`, and it still clutches the key in its
hand. Call its `into_inner()` and you get the key back, as an ordinary guard.

```rust
// Rust — a thread panics while holding the key; the main thread does not panic with it, it takes the value out
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let ledger = Arc::new(Mutex::new(vec![10, 20]));
    let for_worker = Arc::clone(&ledger);

    let handle = thread::spawn(move || {
        let mut page = for_worker.lock().unwrap();
        page.push(30);                    // this worker has just written one entry…
        panic!("the worker panicked halfway through");   // …the key is still in its hand: this lock is marked "poisoned"
    });
    println!("did that worker panic? {}", handle.join().is_err());       // did that worker panic? true
    println!("is it poisoned? {}", ledger.is_poisoned());               // is it poisoned? true

    let page = ledger.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    println!("{:?}", *page);              // [10, 20, 30]
    ledger.clear_poison();                // the value was checked and is fine: take the "poisoned" sign down
    println!("is it poisoned? {}", ledger.is_poisoned());               // is it poisoned? false
}
```

What the Rust code above does: a worker goes into the room, writes one number into the account book
`ledger`, and then panics while still holding the key. The key is released along with the guard, but
the lock is marked "poisoned". The main thread confirms this with `is_poisoned()`, then enters the
room with `lock().unwrap_or_else(…)`: if the lock is not poisoned, it uses the guard it got in the
normal way; if it is poisoned, it takes the key out of the error with `into_inner()`. The account book
comes out intact: `[10, 20, 30]`. Finally `clear_poison()` takes the sign down, and `is_poisoned()` is
`false` again. When you run it, the panic message of the crashed worker appears on the screen as well.

Before going in, ask one question first: can the value still be trusted? Poisoning only says
"something went wrong while someone was halfway through changing it"; it does not say that the value
is definitely broken. In this example `push(30)` is one complete change, and the panic came after it
was written, so the account book is fine. But if the panic had come in the middle of "deduct the
money from A's account, then add it to B's account", the value would be broken: the money is
deducted, but never added. Then you should not use `into_inner()`; you should throw the value away
and start over.

So with a poisoned lock you have three choices:

- Crash too: `lock().unwrap()`. Acceptable in examples and small programs; and when nothing can go
  on without this value, it is the only option.
- Recover: `lock().unwrap_or_else(|poisoned| poisoned.into_inner())`, once you have made sure that
  the value is not broken; remember to call `clear_poison()` afterwards.
- Start over: do not touch the value inside, throw the whole piece of work away and do it again
  from the beginning.

When you are not sure whether the value is broken, the last one is the safest.

### Quick Reference

| JavaScript | Rust |
|---|---|
| run code in parallel | Web Worker, `worker_threads` | `thread::spawn` |
| wait for the result | `onmessage`, a promise | `handle.join()` |
| give the thread its data | a copy, via structured clone | `move` — ownership moves, nothing is copied |
| share a mutable value | `SharedArrayBuffer` — careful by hand | `Arc<Mutex<T>>`, checked by the compiler |
| send messages | `postMessage` / `onmessage` | `mpsc::channel` |
| a borrowed value used by threads | — | `thread::scope` |

> 📌 **See also**: [Ch. 7.1 — Shared Values: Rc, RefCell, and Arc](ch07-1-shared-values-smart-pointers.md)
> explains `Arc` and why `Rc` exists; [Ch. 7.2 — Lifetimes Deep Dive](ch07-2-lifetimes-deep-dive.md)
> explains the `'static` bound that `spawn` asks for;
> [Ch. 13.1 — Async Programming: Promises vs Futures](ch13-1-promises-vs-futures.md) covers
> thousands of waiting tasks.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Sum in Two Threads</strong> (click to expand)</summary>

**Challenge**: Split a list of numbers in half and sum each half in its own thread.

1. Write `fn sum_in_parallel(numbers: Vec<i32>) -> i32`.
2. Split the vector in two halves, give each half to a thread, and let each thread compute the sum
   of its half.
3. Wait for both threads and return the total. `sum_in_parallel((1..=100).collect())` must print
   `5050`.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — each thread owns its half
use std::thread;

fn sum_in_parallel(numbers: Vec<i32>) -> i32 {
    let mid = numbers.len() / 2;
    let (left, right) = numbers.split_at(mid);
    let left = left.to_vec();                  // owned copies, one for each thread
    let right = right.to_vec();
    let handle_left = thread::spawn(move || left.iter().sum::<i32>());
    let handle_right = thread::spawn(move || right.iter().sum::<i32>());
    handle_left.join().unwrap() + handle_right.join().unwrap()
}

fn main() {
    let numbers = (1..=100).collect();
    println!("{}", sum_in_parallel(numbers));    // 5050
}
```

**Key takeaway**: a thread cannot borrow the halves, so each half becomes an owned vector that one
thread takes with `move`. The sums come back through `join()`.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Two Producers</strong> (click to expand)</summary>

**Challenge**: Run two threads that send into the same channel.

1. Create a channel and keep the original sender in `main`. Clone it twice and give one clone to each
   of two threads.
2. Each thread sends three messages, for example `left 1`, `left 2`, `left 3` and `right 1`, …
3. In the main thread, print every message until both senders are gone.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — several producers, one consumer
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    let left_tx = tx.clone();
    let right_tx = tx.clone();

    thread::spawn(move || {
        for i in 1..=3 {
            left_tx.send(format!("left {i}")).unwrap();
        }
    });
    thread::spawn(move || {
        for i in 1..=3 {
            right_tx.send(format!("right {i}")).unwrap();
        }
    });
    drop(tx);                       // the main thread gives up its own sender

    for message in rx {
        println!("{message}");      // six lines, left and right in no fixed order
    }
}
```

**Key takeaway**: `tx.clone()` makes a second producer. The loop ends only when the last sender is
dropped, so the main thread must drop its own `tx` — otherwise the program would wait forever.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Build a Pipeline with Channels</strong> (click to expand)</summary>

**Challenge**: The main thread hands a list of numbers to a worker thread that doubles them, and
then collects the finished products. The two sides talk only through channels and share no value.

1. Write `fn double_all(numbers: Vec<i32>) -> Vec<i32>`.
2. Make two channels: one to hand out the jobs, one to bring the products back. The worker thread
   receives the jobs with `for number in job_rx`, multiplies each number by 2 as it arrives, and
   sends it back through the other channel.
3. The main thread sends the numbers into the job channel one at a time and then drops its sender;
   then it collects the products with `for result in result_rx` and returns them in the order they
   arrived. `double_all((1..=5).collect())` must print `[2, 4, 6, 8, 10]`.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — one conveyor belt hands out the jobs, another brings the products back
use std::sync::mpsc;
use std::thread;

fn double_all(numbers: Vec<i32>) -> Vec<i32> {
    let (job_tx, job_rx) = mpsc::channel();          // the channel that hands out the jobs
    let (result_tx, result_rx) = mpsc::channel();    // the channel that brings the products back

    thread::spawn(move || {
        for number in job_rx {                       // jobs come one at a time; wait when there is none
            result_tx.send(number * 2).unwrap();
        }
    });                        // the worker ends: its result_tx is dropped, no more products

    for number in numbers {
        job_tx.send(number).unwrap();
    }
    drop(job_tx);              // all jobs handed out: drop the sender, and only then does the worker's for loop end

    let mut doubled = Vec::new();
    for result in result_rx {  // once the worker has ended, this loop stops by itself
        doubled.push(result);
    }
    doubled
}

fn main() {
    let numbers = (1..=5).collect();
    println!("{:?}", double_all(numbers));     // [2, 4, 6, 8, 10]
}
```

**Key takeaway**: each channel has exactly one sender, so the products come back in the order the
jobs were handed out. The main thread drops `job_tx`, and only then does the worker's loop end; when
the worker ends, it drops `result_tx`, and only then does the main thread's loop end. One sender
dropped at each end is what lets the program finish.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Add Error Handling to a Shared Counter</strong> (click to expand)</summary>

**Challenge**: One counter is shared by several threads, and the rule is that it must not go above
100. A thread that breaks the rule panics. The main thread must not panic with it: it has to report
the crash, and it must still be able to read the number that is in the counter at that moment.

1. Write `fn add_with_worker(counter: &Arc<Mutex<i32>>, amount: i32) -> Result<(), String>`. It
   starts a thread: once that thread holds the key, if adding `amount` to the counter would go above
   100, it calls `panic!` (with the key still in its hand); if not, it adds. When the thread panics,
   the function returns `Err("a worker panicked")` — do not use `unwrap()`.
2. Write `fn read_counter(counter: &Mutex<i32>) -> i32`: read the value of the counter. It must read
   it even when the lock is poisoned; the main thread must not panic.
3. In `main`, first add 30, then add 90, then read the counter: it must print `Ok(())`,
   `Err("a worker panicked")` and `30`, in that order. The panic message of the crashed thread also
   appears on the screen; that is expected.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — a crashed worker is reported; a poisoned lock still lets you read the number inside
use std::sync::{Arc, Mutex};
use std::thread;

fn add_with_worker(counter: &Arc<Mutex<i32>>, amount: i32) -> Result<(), String> {
    let counter = Arc::clone(counter);
    let handle = thread::spawn(move || {
        let mut value = counter.lock().unwrap();
        if *value + amount > 100 {
            panic!("the counter must not go above 100");     // it panics with the key still in its hand: this lock gets poisoned
        }
        *value += amount;
    });
    handle.join().map_err(|_| String::from("a worker panicked"))     // no unwrap(): the panic becomes an Err
}

fn read_counter(counter: &Mutex<i32>) -> i32 {
    let value = counter.lock().unwrap_or_else(|poisoned| poisoned.into_inner());   // poisoned or not, take the key out
    *value
}

fn main() {
    let counter = Arc::new(Mutex::new(0));
    println!("{:?}", add_with_worker(&counter, 30));     // Ok(())
    println!("{:?}", add_with_worker(&counter, 90));     // Err("a worker panicked")
    println!("{}", read_counter(&counter));              // 30
}
```

**Key takeaway**: the `Err` that `join()` gives back means "this thread panicked". Turn it into your
own error with `map_err`, and the main thread does not panic with it. When a thread panics while
holding the key, the lock is poisoned; the `Err` that `lock()` gives back actually still holds the
key, and `into_inner()` takes it out, so the value inside can be read.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Two Threads Change an Array, Without Copying</strong> (click to expand)</summary>

**Challenge**: The first exercise of this chapter, "Sum in Two Threads", split the numbers into two
halves and, so that it could hand them to the threads, copied them twice with `to_vec()`. This time
you may not make even one copy: use `thread::scope` to let the threads borrow the main thread's
array directly and change it.

1. Write `fn adjust_in_place(values: &mut [i32])`.
2. Cut the array into two halves that do not overlap with `values.split_at_mut(values.len() / 2)`,
   and inside `thread::scope` start two threads: one adds 1 to every number of the first half, the
   other adds 10 to every number of the second half.
3. After `adjust_in_place` returns, `[1, 2, 3, 4]` must have become `[2, 3, 13, 14]`.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — the threads borrow the main thread's array directly to change it, without copying once
use std::thread;

fn bump(slot: &mut [i32], by: i32) {
    for value in slot.iter_mut() {
        *value += by;
    }
}

fn adjust_in_place(values: &mut [i32]) {
    let (left, right) = values.split_at_mut(values.len() / 2);   // two halves that do not overlap
    thread::scope(|scope| {
        scope.spawn(|| bump(left, 1));
        scope.spawn(|| bump(right, 10));
    });                                                           // when the scope ends, both threads have finished
}

fn main() {
    let mut numbers = [1, 2, 3, 4];
    adjust_in_place(&mut numbers);
    println!("{numbers:?}");        // [2, 3, 13, 14]
}
```

**Key takeaway**: threads started inside `thread::scope` may borrow the main thread's local
variables, including borrowing them in order to change them (`&mut`). The two halves that
`split_at_mut` cuts out do not overlap, which is why the compiler agrees to let two threads borrow them
at the same time. The two `to_vec()` calls of the first exercise are not needed here at all.

</details>
</details>

***
