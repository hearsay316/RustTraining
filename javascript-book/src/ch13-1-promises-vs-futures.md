## Async Programming: Promises vs Futures

> **What you'll learn:** how a Rust `Future` differs from a JavaScript promise, how to write `async`
> functions and `.await` them, how to run several futures at the same time with `tokio::join!`, how
> `tokio::spawn` starts a task in the background, and how timeouts and cancellation work.
>
> **Difficulty:** 🔴 Advanced

You already think in terms of asynchronous work: start something, wait for it without freezing the
page, continue when it is done. Rust has the same idea with different mechanics. The biggest surprise
is this: **a Rust future is lazy**. Creating one starts nothing.

### Promises: Eager, Driven by the Event Loop

```js
// JavaScript — the work starts when the promise is created
const timer = new Promise((resolve) => setTimeout(() => resolve("done"), 1000));
console.log("started");            // printed at once; the wait happens elsewhere
const value = await timer;         // pause this function, leave the thread free
console.log(value);                // done
```

Three things happen here (the example uses `await` at the top level, which is allowed in an ES module or
in a browser page). Creating the promise runs its function immediately, so the one-second wait
begins right away. The event loop of the browser or Node calls `resolve` later. `await` suspends the
function until then, and other code runs in the meantime.

### Futures: Lazy Values That Need a Runtime

The Rust counterpart of a promise is a `Future`. It does not run on its own: nothing happens until
something *polls* it, asking "are you ready?". That something is called a **runtime** or *executor*.
Rust's standard library defines `Future` but ships no runtime; the one almost everybody uses is
`tokio` (Deno's runtime is built on it). Add it with the dependency line
`tokio = { version = "1", features = ["full"] }` in `Cargo.toml`.

```rust
// Rust — an async main, run by tokio
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    println!("started");
    sleep(Duration::from_secs(1)).await;     // wait a second without blocking a thread
    println!("done");
}
```

`#[tokio::main]` is a macro. It starts the runtime and hands it the future that is the body of
`main`. `sleep(…)` creates a future; `.await` is where it actually runs.

The difference to JavaScript becomes visible when a future is created but not awaited:

```rust
// Rust — a future does nothing until it is awaited
use std::time::Duration;
use tokio::time::sleep;

async fn wait_and_tell() -> &'static str {
    sleep(Duration::from_millis(10)).await;
    "finished"
}

#[tokio::main]
async fn main() {
    let future = wait_and_tell();     // nothing happens yet
    println!("before awaiting");      // printed first
    let result = future.await;        // now the function runs, step by step
    println!("{result}");             // finished
}
```

In JavaScript, calling an `async` function starts its body at once. In Rust, calling an `async`
function only builds the future; the body runs when the future is awaited.

### How Polling Works

When a future is not ready, it could be polled again and again until it is — a waste of work. Instead,
every future receives a **`Waker`** on each poll, a kind of door bell. Before returning "not ready",
the future arranges for the bell to be rung when it makes progress, and the runtime goes off to run
other tasks meanwhile.

```mermaid
sequenceDiagram
    participant M as async main
    participant R as tokio runtime
    participant F as sleep future
    R->>M: starts running main
    R->>F: poll: are you ready?
    F-->>R: not yet — I will ring the bell in 1 s
    R->>R: runs other tasks
    R->>F: poll, after the bell rang
    F-->>R: ready
    R-->>M: continues after .await
```

You rarely write polling code yourself. You write `async fn` and `.await`, and combine futures that
others have written.

### Return Types and Errors

An `async fn` that says it returns `T` really returns a future that yields `T`. Errors travel inside
the usual `Result`, and `?` works in async functions.

```rust
// Rust — Result and ? in async code
async fn fetch_user(id: u32) -> Result<String, String> {
    if id == 0 {
        return Err(String::from("id must not be 0"));
    }
    Ok(format!("user {id}"))
}

async fn greet(id: u32) -> Result<String, String> {
    let name = fetch_user(id).await?;      // an Err is returned to the caller of greet
    Ok(format!("hello {name}"))
}

#[tokio::main]
async fn main() {
    println!("{}", greet(7).await.unwrap());     // hello user 7
    println!("{}", greet(0).await.unwrap_err()); // id must not be 0
}
```

### Running Things at the Same Time

In JavaScript, `Promise.all` waits for several promises that are already running. In Rust the futures
are not running yet, so the function that waits must also start them. That is what `tokio::join!`
does: it polls all its futures together and completes when every one of them is done.

```rust
// Rust — two waits at the same time
use std::time::{Duration, Instant};
use tokio::time::sleep;

async fn fetch_temperature() -> f64 {
    sleep(Duration::from_millis(100)).await;
    21.5
}

async fn fetch_humidity() -> u32 {
    sleep(Duration::from_millis(100)).await;
    40
}

#[tokio::main]
async fn main() {
    let start = Instant::now();
    let (temperature, humidity) = tokio::join!(fetch_temperature(), fetch_humidity());
    println!("{temperature}°C, {humidity}% after {:?}", start.elapsed());   // about 100ms

    // The same two calls awaited one after the other would take 200 ms:
    // let temperature = fetch_temperature().await;
    // let humidity = fetch_humidity().await;
}
```

The program takes about 100 ms, not 200: while one future is waiting, the runtime polls the other.
When the futures return `Result`, `tokio::try_join!` completes with the first error, like
`Promise.all` rejecting.

### Background Tasks: tokio::spawn

To start a future now and collect its result later — the JavaScript habit of calling an async function
without awaiting it — use `tokio::spawn`. It starts running the future immediately on the runtime and
returns a `JoinHandle`, which is itself a future.

```rust
// Rust — start a task, keep going, then collect the result
use std::time::Duration;
use tokio::time::sleep;

async fn send_email(address: String) -> bool {
    sleep(Duration::from_millis(50)).await;
    println!("sent to {address}");
    true
}

#[tokio::main]
async fn main() {
    let handle = tokio::spawn(send_email(String::from("ada@example.com")));    // runs from now on
    println!("the main task continues");                                       // printed first
    let delivered = handle.await.unwrap();      // Err if the task panicked
    println!("delivered: {delivered}");         // sent to …, then delivered: true
}
```

Because the task may outlive the function that started it, the future must own its data, just as a
thread must (Chapter 13).

### Timeouts and Cancellation

JavaScript cancels with an `AbortController` and races a timeout against the task. Rust has a simpler
rule: **dropping a future cancels it**. The part that has not run yet simply never runs. This is safe
because a future owns everything it uses; nothing else can be left pointing into it.

```rust
// Rust — give up on a slow future
use std::time::Duration;
use tokio::time::{sleep, timeout};

#[tokio::main]
async fn main() {
    let slow = sleep(Duration::from_secs(10));
    match timeout(Duration::from_millis(100), slow).await {
        Ok(_) => println!("finished in time"),
        Err(_) => println!("gave up after 100 ms"),    // this line runs; `slow` is dropped
    }
}
```

`tokio::time::timeout` races a duration against a future and returns `Err` when the time is up. For
"the first of several futures to finish wins", the counterpart of `Promise.race`, there is
`tokio::select!`.

### Do Not Block the Thread

Inside an `async fn`, anything that blocks the thread stops every task that shares that thread — the
same effect as a long synchronous loop on the JavaScript event loop. Use `tokio::time::sleep(…).await`
rather than `std::thread::sleep(…)`, and hand long blocking work to `tokio::task::spawn_blocking`,
which runs it on a separate thread.

### Quick Reference

| JavaScript | Rust with tokio |
|---|---|
| creating a promise starts the work | calling an `async fn` only creates a future |
| the event loop drives promises | the runtime polls futures |
| `await promise` | `future.await` |
| `Promise.all([a(), b()])` | `tokio::join!(a(), b())` |
| `Promise.race([…])` | `tokio::select!` |
| a promise that runs unawaited | `tokio::spawn(task)`, later `handle.await` |
| `AbortController` | drop the future, or `timeout(duration, future)` |
| `setTimeout` | `tokio::time::sleep(duration).await` |

> 📌 **See also**: [Ch. 13 — Concurrency](ch13-concurrency.md) explains threads, `Arc` and `Mutex`;
> [Ch. 12 — Closures and Iterators](ch12-closures-and-iterators.md) covers iterators, the
> synchronous cousin of async streams; the site's [Async Rust](../async-book/) book goes deep into
> runtimes, pinning and writing your own futures.

***

## Exercises

<details>
<summary><strong>🏋️ Exercise: Three downloads at once</strong> (click to expand)</summary>

**Challenge**: run three slow functions at the same time and collect all results.

1. Write `async fn download(id: u32, millis: u64) -> u32` that sleeps for `millis` and returns `id`.
2. From `main`, start three downloads with 300 ms, 200 ms and 100 ms using `tokio::join!`.
3. Print the three ids and the time the whole thing took.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — the total time is the longest single wait
use std::time::{Duration, Instant};
use tokio::time::sleep;

async fn download(id: u32, millis: u64) -> u32 {
    sleep(Duration::from_millis(millis)).await;
    id
}

#[tokio::main]
async fn main() {
    let start = Instant::now();
    let (first, second, third) = tokio::join!(download(1, 300), download(2, 200), download(3, 100));
    println!("{first}{second}{third} after {:?}", start.elapsed());    // 123 after about 300ms
}
```

**Key takeaway**: `tokio::join!` starts all three futures and waits for them together, so the
program takes as long as the slowest one. Without `join!`, each `.await` would wait for the previous
download to finish first.

</details>
</details>

***
