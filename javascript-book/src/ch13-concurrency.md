## Concurrency

> **What you'll learn:** how Rust's threads differ from the JavaScript event loop and from Web
> Workers, how to start a thread with `thread::spawn` and collect its result, how to share a value
> between threads with `Arc` and `Mutex`, how to pass messages through a channel, and what `Send`
> and `Sync` mean.
>
> **Difficulty:** 🔴 Advanced

JavaScript gives you one thread for your code and hides the rest behind an event loop. Rust gives you
the threads of the operating system, and then does something few mainstream languages do: it
refuses to compile a program in which two threads can corrupt the same value at the same time.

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

`thread::spawn` takes a closure and runs it on a new thread. It returns a `JoinHandle`, a little like
a promise: `handle.join()` waits for the thread and gives back what the closure returned. Run the
program twice and the two lines may come out in either order — that is what parallel execution looks
like.

### move Closures: Handing Data to a Thread

The new thread may still be running when the function that started it has returned. So it cannot
borrow a local variable — the variable could be gone by the time the thread uses it.

```rust
// Rust — a thread must own what it uses
use std::thread;

fn main() {
    let numbers = vec![1, 2, 3];
    // let handle = thread::spawn(|| println!("{:?}", numbers));
    // ❌ error[E0373]: closure may outlive the current function, but it borrows `numbers`
    let handle = thread::spawn(move || println!("{:?}", numbers));   // the thread now owns the Vec
    handle.join().unwrap();
    // println!("{:?}", numbers);     // ❌ error[E0382]: use of moved value: `numbers`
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
you learn about the failure instead of silently losing a result.

***

## Sharing a Value Between Threads

Now the interesting case: several threads change the same value.

### Arc and Mutex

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

A **mutex** (mutual exclusion) is a lock around a value. `counter.lock()` waits until the lock is free
and returns a guard that behaves like `&mut i32`. Only one thread can hold the guard at a time, so
only one thread can change the number at a time. The guard releases the lock when it is dropped at the
end of the block — there is no `unlock()` to forget.

`lock()` returns a `Result` because of *poisoning*: if a thread panics while holding the lock, the
value may be half-changed, and every later `lock()` reports an error. `unwrap()` says "crash too",
which is acceptable in an example; in a real program decide whether to recover or restart.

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

`mpsc` stands for *multiple producer, single consumer*: any number of threads can send into the
channel (clone `tx` to get another sender), one loop receives. Two properties make channels safe
without locks:

- A value sent through the channel is **moved** to the receiver. The sender cannot use it afterwards,
  so there is still only one owner at a time.
- The `for` loop over `rx` ends by itself when every sender has been dropped, the way a stream ends.

Share with `Arc<Mutex<T>>` when every thread needs the same value; use a channel when work flows in
one direction.

***

## Send and Sync

How does the compiler know that `Arc` is fine in a thread and `Rc` is not? Through two marker traits:

- **`Send`**: a value of this type may be moved to another thread.
- **`Sync`**: a value of this type may be shared by reference between threads (several threads may
  hold a `&T` at once).

You do not implement them. The compiler works them out from the parts of a type: a struct is `Send`
when all its fields are. `Rc` is neither, because its counter is not safe to update from two threads.
`RefCell` is `Send` but not `Sync`, because its borrowing rules are checked per thread. `Arc<T>` is
both, provided `T` is. `thread::spawn` simply requires `Send + 'static` for the closure and its
values — that is the error you saw with `Rc`.

A **data race** means two threads reach the same memory at the same time and at least one of them
writes, with no synchronisation in between. Safe Rust rules it out at compile time: the only ways to
reach shared memory from several threads go through `Mutex`, atomics or other tools that serialise
the access.

### How Many Threads?

Every thread reserves its own stack and costs the operating system some work to switch between, so
"one thread per request" does not scale to very many small tasks. For a handful of long-running jobs,
plain threads are the right tool. For thousands of small, mostly waiting tasks, use async
(Chapter 13.1). For applying the same computation to a lot of data, a thread pool crate such as
`rayon` does the bookkeeping. `thread::available_parallelism()` tells you how many threads the system
can really run at once.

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
<summary><strong>🏋️ Exercise: Sum in two threads</strong> (click to expand)</summary>

**Challenge**: split a list of numbers in half and sum each half in its own thread.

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
<summary><strong>🏋️ Exercise: Two producers</strong> (click to expand)</summary>

**Challenge**: run two threads that send into the same channel.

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

***
