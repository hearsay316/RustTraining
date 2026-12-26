## Async Programming: Promises vs Futures

> **What you'll learn:** how a Rust `Future` differs from a JavaScript promise, how to write `async`
> functions and `.await` them, how to run several futures at the same time with `tokio::join!`, how
> `tokio::spawn` starts a task in the background, and how timeouts and cancellation work.
>
> **Difficulty:** 🔴 Advanced

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Async**: start something and do not stand there waiting for it; come back and deal with it once it has a result.
> - **Promise**: JavaScript's "the result comes later" ticket. The work has already started the moment you create it.
> - **Event loop**: JavaScript's dispatcher, introduced in Chapter 13. Your code lines up in a queue, and the event loop takes one piece out at a time and runs it.
> - **Future**: Rust's counterpart, the "order slip": it stands for something that will have a result later, but the slip alone gets nobody working — nothing starts until someone comes along to chase it up (to poll).
> - **`async` / `await`**: `async` marks a function that can pause along the way and wait; `.await` is the point where it pauses.
> - **Runtime / executor**: the service counter that chases up orders; it keeps pushing async tasks forward. Rust's standard library does not come with one; the usual choice is `tokio`.
> - **Task**: a piece of work handed to the runtime to push along. A future started with `tokio::spawn` is a task.
> - **Poll**: chasing up the order, asking "is it ready yet?"
> - **`Waker`**: the call bell: ring it when there is progress, and the executor comes back to ask again.
> - **`tokio::join!`**: the `!` at the end of the name tells you it is a macro (code that writes code, Chapter 12.1). It lets several futures run at the same time and waits for all of them to finish.
> - **`tokio::spawn`**: hands a piece of work to the counter so that it starts running now, without you having to wait for it yet.

You already think in terms of asynchronous work: start something, wait for it without freezing the
page, continue when it is done. Rust has the same idea with different mechanics. The biggest surprise
is this: **a Rust future is lazy**. Creating one starts nothing.

First, an analogy.

> **💡 Analogy**
> A JavaScript promise is like ordering at a fast-food restaurant: the kitchen starts cooking the
> moment you place the order, and you wait with a ticket to pick up your food; when your number is
> called, you go and get it.
>
> A Rust future gives you a ticket too, an order slip. But this slip has a strange quirk: until you
> hand it to the service counter, the kitchen has no idea that this order exists and does nothing at
> all. Only when you hand the slip to the counter (the runtime), and the counter takes it over to ask
> "is this one done yet?" (polling), does the kitchen start cooking; if it is not done, the kitchen
> leaves a message: "not yet — I will ring the bell when it is". `await` means "hand the slip to the
> counter and stand here until it is ready".
>
> In program terms: the order slip is the future; the counter is the runtime (tokio); asking "is it
> done?" is polling; ringing the bell is the `Waker`.

### Promises: Eager, Driven by the Event Loop

```js
// JavaScript — the work starts when the promise is created
const timer = new Promise((resolve) => setTimeout(() => resolve("done"), 1000));
console.log("started");            // printed at once; the wait happens elsewhere
const value = await timer;         // pause this function, leave the thread free
console.log(value);                // done
```

Three things happen here (the example uses `await` at the top level, which is only allowed in an ES
module, Chapter 8). Creating the promise runs its function immediately, so the one-second wait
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

`#[tokio::main]` is a macro (an attribute macro, Chapter 12.1). It starts the runtime and hands it the
future that is the body of `main`. `sleep(…)` creates a future; `.await` is where it actually runs.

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
every future receives a **`Waker`** on each poll, a kind of call bell. Before returning "not ready",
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

What the Rust code above does: `fetch_user` is an `async fn` that says it returns
`Result<String, String>`: when the id is 0 it returns an `Err` holding a sentence of explanation;
otherwise it returns an `Ok` holding `user <id>`. `fetch_user(id).await?` in `greet` does two things:
`.await` waits for the result, and then `?` (Chapter 9) takes a look — if it is an `Err`, that is
returned unchanged to whoever called `greet`; if it is an `Ok`, the name is taken out and
`hello <name>` is built from it. In `main`, `greet(7)` succeeds and `unwrap()` takes out the
`hello user 7` inside; `greet(0)` fails, and `unwrap_err()` is the exact opposite of `unwrap()`: when
the result is an `Err`, it takes out the error inside, so `id must not be 0` is printed.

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
`Instant::now()` notes the moment the program started, and `start.elapsed()` works out how much time
has passed since then; every timing later in this chapter relies on these two calls. When the futures
return `Result`, `tokio::try_join!` completes with the first error, like `Promise.all` rejecting.

### Background Tasks: `tokio::spawn`

To start a future now and collect its result later — the JavaScript habit of calling an async function
without awaiting it — use `tokio::spawn`. It starts running the future immediately on the runtime and
returns a `JoinHandle` (the kind of handle you met in Chapter 13: hold on to it to wait for the task
and ask it for its result), and that handle is itself a future.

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

What the Rust code above does: `send_email` is an `async fn` that first waits 50 ms, prints
`sent to …`, and then yields `true`. As soon as `tokio::spawn(…)` runs, the job is handed to the
counter and starts running right away, without waiting for anyone to `.await` it; so the next line
of `main` prints `the main task continues` first. This order is produced by the 50 ms wait; it is not
guaranteed by a rule: on a very busy machine the order can be reversed. Every example in this
chapter that orders its output with a gap of a few dozen milliseconds works this way, so if the order
you see differs from the book, nothing is wrong with your code. Only at `handle.await` does `main`
stop and wait for the result of sending the email: it gets `true`, and finally prints
`delivered: true`.

Because the task may outlive the function that started it, the future must own its data, just as a
thread must (Chapter 13).

### Many Tasks: Hand Them All Over, Then Collect the Results One by One

The example above handed one job to the counter. When there are many, the usual JavaScript way is to
call several `async` functions without awaiting any of them, put the promises they return into an
array, and collect the results together later.

```js
// JavaScript — no await: an async function starts running as soon as it is called; the results are collected together later
function wait(millis) {
  return new Promise((resolve) => setTimeout(resolve, millis));    // a promise that will resolve millis ms from now
}

async function temperature(city, degrees, millis) {
  await wait(millis);                 // wait a while, pretending to look up this city's temperature
  console.log(`got ${city}`);
  return `${city}: ${degrees}°`;
}

const pending = [temperature("Tokyo", 21, 300), temperature("Paris", 18, 100), temperature("Cairo", 30, 200)];
console.log("all started");                  // this line is printed first; then got Paris, got Cairo, got Tokyo
const results = await Promise.all(pending);  // wait for all three promises to resolve; the results come back in the original order
console.log(results);                       // [ 'Tokyo: 21°', 'Paris: 18°', 'Cairo: 30°' ]
```

`temperature` is called three times without a single `await`, yet all three function bodies have
already started, so `all started` is printed first and the three `got …` lines follow in the order
of their timers: Paris, Cairo, Tokyo. `Promise.all(pending)` then waits for the three promises and
fills `results` in the order of the array.

```rust
// Rust — three tasks handed to the counter one after the other, none of them waits; the results are collected one by one later
use std::time::{Duration, Instant};
use tokio::time::sleep;

async fn temperature(city: &'static str, degrees: u32, millis: u64) -> String {
    sleep(Duration::from_millis(millis)).await;
    println!("got {city}");
    format!("{city}: {degrees}°")
}

#[tokio::main]
async fn main() {
    let start = Instant::now();
    let tokyo = tokio::spawn(temperature("Tokyo", 21, 300));    // running from this line on
    let paris = tokio::spawn(temperature("Paris", 18, 100));
    let cairo = tokio::spawn(temperature("Cairo", 30, 200));
    println!("all started");                                     // printed first; then got Paris, got Cairo, got Tokyo

    let mut results = vec![];
    for handle in [tokyo, paris, cairo] {
        results.push(handle.await.unwrap());      // this waits for the result; the three jobs have been running all along
    }
    println!("{results:?} after {:?}", start.elapsed());    // ["Tokyo: 21°", "Paris: 18°", "Cairo: 30°"] after about 300ms
}
```

The Rust block prints the same as the JavaScript one: first `all started`, then Paris, Cairo and
Tokyo in turn, and finally the three results in their original order. Two things to notice.
First, `handle.await` waits for the result, not for the work to start. The three jobs were handed to
the counter at their `tokio::spawn` lines, so although you wait for them one by one, in the order
Tokyo, Paris, Cairo, the whole thing still takes only the longest of them, 300 ms, and not the sum of
the three, 600 ms. Second, `handle.await` returns a `Result` (the same as `join()` in Chapter 13):
if the task panicked along the way, it is an `Err`, which is why there is an `.unwrap()` here.

This is where you see the consequence of the rule from the beginning of this chapter. In JavaScript,
promises that are not awaited keep running while they sit in the array; in Rust, if you skip
`tokio::spawn` and simply write `let pending = vec![temperature("Tokyo", 21, 300), …]`, the `Vec`
holds nothing but three order slips that nobody has handed to the counter, and not one temperature
is ever fetched. Call a single `async` function without `.await`, and the compiler even warns you:
``unused implementer of `Future` that must be used`` (the future you created has to be used), followed
by ``futures do nothing unless you `.await` or poll them``. Once you put them into a `Vec`, even that
warning is gone: at most the compiler complains that the variable `pending` is unused; it no longer
mentions the future.

### Timeouts and Cancellation

JavaScript cancels with an `AbortController` (a tool made precisely for telling a task "stop") and
races a timeout against the task. Rust has a simpler rule: **dropping a future cancels it**. The part
that has not run yet simply never runs. This is safe: when the future is dropped, what it owns is
dropped with it, and the borrow rules guarantee that nothing else still points into it.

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

### The First to Finish Wins: `tokio::select!`

> **📖 Glossary** (terms of this section)
> - **`Promise.race`**: the JavaScript way of saying "of several promises, whichever gets a result first (fulfilled or rejected) supplies the result".
> - **`tokio::select!`**: Rust's counterpart, a macro: it polls several futures at the same time and uses the result of whichever finishes first.

`tokio::select!`, mentioned at the end of the previous section, and `Promise.race` have only one half
in common: picking the result. What happens to the loser is completely different on the two sides.

```js
// JavaScript — Promise.race: whichever of several promises has a result first decides the result
function wait(millis) {
  return new Promise((resolve) => setTimeout(resolve, millis));
}

async function download(name, millis) {
  await wait(millis);
  console.log(`${name} finished`);
  return name;
}

const winner = await Promise.race([download("cache", 50), download("network", 100)]);
console.log("winner: " + winner);   // first cache finished, then winner: cache
await wait(150);                    // during these 150 ms, network finished is printed
console.log("main ends");
```

`Promise.race` watches both downloads and takes whichever result arrives first, so `winner` is
`cache`. Note the `network finished` line: the race was decided long before, yet nobody tells the
losing download to stop, and it runs to the end.

```rust
// Rust — tokio::select!: the first to finish wins; the loser is dropped on the spot and never runs again
use std::time::Duration;
use tokio::time::sleep;

async fn download(name: &'static str, millis: u64) -> &'static str {
    sleep(Duration::from_millis(millis)).await;
    println!("{name} finished");
    name
}

#[tokio::main]
async fn main() {
    let winner = tokio::select! {
        name = download("cache", 50) => name,       // after the arrow: what it yields once it has won
        name = download("network", 100) => name,
    };
    println!("winner: {winner}");
    sleep(Duration::from_millis(150)).await;        // wait a while longer: network finished still never appears
    println!("main ends");
}
```

The Rust block prints one line less than the JavaScript one: `network finished` never appears. Inside
the braces of `tokio::select!`, each line is one future in the race: to the right of `=` is the future
itself, to the left of `=` is a name for its result, and after `=>` comes what the whole expression
yields if that one wins. The cache copy is faster and finishes first, so `winner` here is `cache`; at
that moment the network copy is not finished yet, and `select!` drops it on the spot. This order again
comes from a gap of 50 ms, which, as said before, is no guarantee. By the rule of this chapter,
dropping is cancelling, so even though `main` waits another 150 ms, it never sees that download finish.

To make the loser stop in JavaScript too, you need the `AbortController` mentioned earlier, and the
task has to cooperate: it stops only when it receives the "stop" signal. On the Rust side the task
does not have to cooperate: dropping is cancellation on the spot. But the part that has already been
done is not undone either — the Going Deeper section below comes back to that.

### Do Not Block the Thread

Inside an `async fn`, anything that blocks the thread stops every task that shares that thread — the
same effect as a long synchronous loop on the JavaScript event loop (synchronous code runs in one go
and never gives up the thread in between). Use `tokio::time::sleep(…).await` rather than
`std::thread::sleep(…)`, and hand long blocking work to `tokio::task::spawn_blocking`, which runs it
on a separate thread.

### Blocking Work: Hand It to `spawn_blocking`

> **📖 Glossary** (terms of this section)
> - **Blocking**: holding up the thread. While the thread is blocked it can do nothing but wait; it cannot advance any other task on the same thread.
> - **`spawn_blocking`**: `tokio::task::spawn_blocking`, hands a piece of work that blocks the thread over to the runtime, which runs it on another thread.

What does "blocking the thread" actually look like? First see it in JavaScript.

```js
// JavaScript — a slow synchronous piece of code holds up the timers queued behind it
const timer = new Promise((resolve) => setTimeout(() => resolve("timer done"), 100));
const start = Date.now();
while (Date.now() - start < 300) {}        // busy for 300 ms, synchronously: the thread is never given up in between
console.log("slow work finished after", Date.now() - start);   // slow work finished after about 300
console.log(await timer);                  // timer done
```

The empty `while` loop runs synchronously for 300 ms, and the event loop cannot get a word in
between: the 100 ms timer is due long before that, but `timer done` is only printed once the slow
work is over.

The matching mistake in Rust is to write code that blocks the thread straight into an `async fn`, for
example by using `std::thread::sleep` (the `sleep` from Chapter 13 that makes the thread wait and do
nothing) instead of `tokio::time::sleep`:

```rust
// Rust — ❌ slow work written straight into an async fn: even an unrelated timer is held up
use std::time::{Duration, Instant};
use tokio::time::sleep;

async fn timer(start: Instant) {
    sleep(Duration::from_millis(100)).await;
    println!("timer done after {:?}", start.elapsed());      // should be about 100ms
}

async fn slow_work(start: Instant) {
    std::thread::sleep(Duration::from_millis(300));          // blocks the thread for 300 ms
    println!("slow work finished after {:?}", start.elapsed());
}

#[tokio::main]
async fn main() {
    let start = Instant::now();
    tokio::join!(timer(start), slow_work(start));
    // prints: slow work finished after about 300ms, and only then timer done after about 300ms
}
```

`timer` and `slow_work` start at the same time. `timer` should be done after 100 ms, yet the output
shows both of them finishing at around 300 ms. The reason is that `join!` makes the two futures share
one thread: during the 300 ms in which `slow_work` blocks the thread, the 100 ms that `timer` waits
for has long passed, but nobody can come and poll it and let it carry on. Hand the blocking work to
`spawn_blocking` and all is well:

```rust
// Rust — ✅ hand the blocking work to spawn_blocking: the timer goes off on time
use std::time::{Duration, Instant};
use tokio::task::spawn_blocking;
use tokio::time::sleep;

async fn timer(start: Instant) {
    sleep(Duration::from_millis(100)).await;
    println!("timer done after {:?}", start.elapsed());      // about 100ms
}

async fn slow_work(start: Instant) {
    let handle = spawn_blocking(move || {
        std::thread::sleep(Duration::from_millis(300));      // another thread is the one being blocked
        println!("slow work finished after {:?}", start.elapsed());
    });
    handle.await.unwrap();       // Err if the background thread panicked
}

#[tokio::main]
async fn main() {
    let start = Instant::now();
    tokio::join!(timer(start), slow_work(start));
    // prints: timer done after about 100ms, and only then slow work finished after about 300ms
}
```

The two blocks differ only in how `slow_work` is written. `spawn_blocking` is used much like
`tokio::spawn`: it takes a closure and returns a handle; `.await` that handle and `.unwrap()`, and
you have the return value of the closure. The difference is that it does not create an async task; it
sends the closure to run on another set of threads that the runtime keeps ready. Now it is that other
thread which is held up, the current thread is free, and `timer` goes off on time. In a real program,
what blocks the thread is usually a lengthy computation, or file reading and writing that was not
written in the async way.

### Common Mistakes

**Mistake 1: writing `.await` in an ordinary `main`.**

`.await` is only allowed inside `async` functions or `async { … }` blocks. When you are starting out,
it is easy to forget to make `main` async too:

```rust,ignore
// Rust — ❌ this code does not compile
async fn fetch_user(id: u32) -> String {
    format!("user {id}")
}

fn main() {
    println!("{}", fetch_user(7).await);
    // ❌ error[E0728]: `await` is only allowed inside `async` functions and blocks

    // Once main above is changed to `async fn main()`, the compiler says instead:
    // ❌ error[E0752]: `main` function is not allowed to be `async`
}
```

```text
error[E0728]: `await` is only allowed inside `async` functions and blocks
 --> src/main.rs:7:34
  |
6 | fn main() {
  | --------- this is not `async`
7 |     println!("{}", fetch_user(7).await);
  |                                  ^^^^^ only allowed inside `async` functions and blocks
```

That is the first error in full. You do not have to read the whole message. Look only at the arrows:
`^^^^^` points at `await`, and the line above says that `main` is not `async`. The second error is
more direct: `main` is not allowed to be `async`. That is because Rust insists that `main` be an
ordinary function: there has to be one ordinary place where the runtime can be started. That is
exactly what `#[tokio::main]` is for (an attribute macro, as you saw in Chapter 12.1). Put it on the
line above `async fn main`, and it generates an ordinary `main` for you, which first starts tokio and
then runs the async `main` you wrote:

```rust
// Rust — ✅ put #[tokio::main] on the line above async fn main
async fn fetch_user(id: u32) -> String {
    format!("user {id}")
}

#[tokio::main]
async fn main() {
    println!("{}", fetch_user(7).await);     // user 7
}
```

**Mistake 2: a task given to `tokio::spawn` borrows a local variable.**

```rust,ignore
// Rust — ❌ this code does not compile
use std::time::Duration;
use tokio::time::sleep;

async fn send_email(address: &str) {
    sleep(Duration::from_millis(10)).await;
    println!("sent to {address}");
}

#[tokio::main]
async fn main() {
    let address = String::from("ada@example.com");
    let handle = tokio::spawn(send_email(&address));
    handle.await.unwrap();
}
```

```text
error[E0597]: `address` does not live long enough
   --> src/main.rs:13:42
    |
 12 |     let address = String::from("ada@example.com");
    |         ------- binding `address` declared here
 13 |     let handle = tokio::spawn(send_email(&address));
    |                  ------------------------^^^^^^^^--
    |                  |                       |
    |                  |                       borrowed value does not live long enough
    |                  argument requires that `address` is borrowed for `'static`
 14 |     handle.await.unwrap();
 15 | }
    | - `address` dropped here while still borrowed
```

You do not need to read the row of dashes and arrows under line 13 closely; they say that `address`
is borrowed and does not live as long as is required. What follows — a short note that points into
tokio's own source code — has nothing to do with your code. Look only at the arrows. The last one, a
`-`, points at the end of `main`, and the words next to it (`address` dropped here while still
borrowed) say "`address` is dropped here, yet it is still borrowed". The reason is the rule from
earlier: the task may outlive the function that started it. `main` may have returned long ago while
the email is still being sent; by then `address` is gone, and the signpost the task is holding (a
borrow, Chapter 7) points at a place that is no longer in use. That is why `tokio::spawn` requires
the task to own everything it uses. The rule for starting a thread in Chapter 13 (`'static`, explained
in Chapter 7.2) is exactly the same here.

The fix is to let the task take the data with it, for example by having the function take the `String`
itself instead of borrowing it:

```rust
// Rust — ✅ hand the data itself to the task
use std::time::Duration;
use tokio::time::sleep;

async fn send_email(address: String) {
    sleep(Duration::from_millis(10)).await;
    println!("sent to {address}");
}

#[tokio::main]
async fn main() {
    let address = String::from("ada@example.com");
    let handle = tokio::spawn(send_email(address));    // ownership moves to the task: main cannot touch it after this
    handle.await.unwrap();                            // sent to ada@example.com
}
```

### Going Deeper: Where Exactly `.await` Stops

This chapter keeps saying "`.await` is the place where it stops". What exactly stops there? Once you
understand that, the rules of this chapter fit together.

> **💡 Analogy**
> You are cooking two dishes at the same time in the kitchen, and each recipe is "do one step, wait a
> while, do the next step". You do not stand by the pot doing nothing: as soon as one dish has to
> wait, you make a mental note of "which step this dish has reached and what is in the pot", then turn
> to the other dish; when that one stops to wait too, you see which pot is ready first and go back to
> that pot to carry on.
>
> In program terms: a dish's recipe is an `async fn`; each "wait a while" is an `.await`; the mental
> record of "which step has been reached and what is in hand" is the state machine the compiler
> generates for every `async fn`; turning between two pots is one and the same thread taking turns
> advancing two futures.

> **📖 Glossary** (terms of this section)
> - **State machine**: the progress log: it records which step has been reached and what the intermediate result of each step is. The future an `async fn` returns is a state machine.

When the compiler sees `async fn`, it quietly rewrites it into a state machine (a new type) that keeps
track of three things: where in the function body it stopped (that is, which `.await` it is at), the
variables that are still needed after each `.await`, and the future it is waiting for at this moment.
When it is polled, it runs from where it stopped last time right up to the next `.await`: either it
reaches the end and answers "ready", or it starts waiting again and answers "not ready", promising to
ring the bell as soon as there is progress. This explains several rules of this chapter. Calling an
`async fn` only builds this state machine, which is why nothing happens; dropping it throws away the
record, which is why the steps after it never run; `join!` can run several things "at the same time"
because several state machines take turns using one thread. You can see the last two with your own
eyes in the output.

First look at "running at the same time": every `.await` cuts the function body into pieces, and the
two pieces of code advance in turn.

```rust
// Rust — at every .await this function pauses, and the thread advances the other one
use std::time::Duration;
use tokio::time::sleep;

async fn cook(dish: &str, step_millis: u64) {
    println!("{dish}: into the pot");
    sleep(Duration::from_millis(step_millis)).await;      // a place where it can pause
    println!("{dish}: stir-frying");
    sleep(Duration::from_millis(step_millis)).await;      // another place where it can pause
    println!("{dish}: out of the pot");
}

#[tokio::main]
async fn main() {
    println!("join!:");     // next: peppers into the pot, potatoes into the pot, peppers stir-frying, potatoes stir-frying, peppers out of the pot, potatoes out of the pot
    tokio::join!(cook("peppers", 100), cook("potatoes", 150));
    println!("awaited one by one:");   // next: the three steps for peppers, and only then the three steps for potatoes
    cook("peppers", 100).await;
    cook("potatoes", 150).await;
}
```

With `join!`, both "into the pot" lines are printed straight away: each function runs as far as its
first `.await` and stops, the thread turns to advance the other one, and later turns back. Peppers
take 100 ms per step and potatoes 150 ms, so which of the "stir-frying" and "out of the pot" lines
comes first is decided by time: it relies on the 50 ms gap per step, and on a very busy machine the
order changes too. When awaited one by one, peppers are completely finished before it is the
potatoes' turn. One more thing to remember: when two things can continue at exactly the same moment,
which goes first is not guaranteed (which one is polled first is not fixed), so never write code that
counts on this order.

Now look at "dropping is cancelling": a cancelled future stops at the `.await` it had reached, and
nobody ever comes back to carry on.

```rust
// Rust — a cancelled future stops at the .await it had reached; what it owns is dropped with it
use std::time::Duration;
use tokio::time::{sleep, timeout};

struct Kettle;

impl Drop for Kettle {
    fn drop(&mut self) {
        println!("the kettle is turned off");        // when the future is dropped, what it owns is dropped too
    }
}

async fn make_tea() {
    let _kettle = Kettle;              // this kettle belongs to the make_tea future
    println!("the water is on");
    sleep(Duration::from_millis(100)).await;
    println!("the water is boiling, the tea starts brewing");
    sleep(Duration::from_millis(100)).await;
    println!("the tea is ready");               // this line never runs
}

#[tokio::main]
async fn main() {
    match timeout(Duration::from_millis(150), make_tea()).await {
        Ok(()) => println!("tea is served"),
        Err(_) => println!("cannot wait any longer, leaving"),       // this line runs
    }
    sleep(Duration::from_millis(150)).await;       // wait a while longer: the tea is ready never appears
    println!("main ends");
}
```

While `make_tea` is waiting at its second `.await` (waiting for the tea to brew), the 150 ms time
limit is up. `timeout` drops `make_tea()`, and `the tea is ready` is never printed. `Kettle` is an
empty type (you met `struct User;` in Chapter 10.1): a struct with no fields at all; here it is only
there for its `Drop`, so that you can see the moment it is "dropped". The kettle belongs to the
future, and when the future is dropped it is dropped too; the `Drop` from Chapter 7 runs as usual, so
you see `the kettle is turned off`. It is printed before `cannot wait any longer, leaving`: as soon as
`.await` has the result, the `make_tea()` wrapped in `timeout` has already been dropped, and only
then is it the turn of the `match` arm to print.

Three practical conclusions to take away from this example:

- The part that is already done is not undone. The water has boiled. Cancelling only guarantees "the
  part that has not run will not run"; it does not guarantee "put everything back as it was".
- Leave clean-up work that must run to `Drop`. Code written after an `.await` is not guaranteed to
  run; `Drop` still runs when the future is dropped.
- Dropping a `JoinHandle` does not cancel the task. The job has been handed to the counter; drop the
  handle and it still runs to the end, only nobody collects the result. But the moment `main`
  returns, the runtime shuts down and async tasks that are not finished are stopped right there,
  without waiting for them; `spawn_blocking` tasks that are already running are the exception: the
  runtime waits for them to finish.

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

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Three Downloads at Once</strong> (click to expand)</summary>

**Challenge**: Run three slow functions at the same time and collect all results.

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

<details>
<summary><strong>🏋️ Exercise: Add a Timeout to a Slow Task</strong> (click to expand)</summary>

**Challenge**: Look up a price from two sources, waiting at most 100 ms for each source. If a source
answers in time, note down its price; if it times out, print a line saying so and note the price down
as `0`.

1. Write `async fn fetch_price(cents: u32, millis: u64) -> u32`: after waiting `millis` ms it returns
   `cents` (pretend that is the price it looked up, in cents).
2. Write `async fn price_or_timeout(name: &'static str, cents: u32, millis: u64) -> u32`: use
   `tokio::time::timeout` to give `fetch_price` a limit of 100 ms. If it comes back in time, return
   the price; if it times out, print `name timed out` and return `0`.
3. In `main`, look up tea (it comes back after 50 ms, price 12) and then rice (it only comes back
   after 300 ms, price 48), and finally print both prices and how long the whole thing took. The whole
   program should finish within 200 ms, because the wait for rice is cancelled.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — the query that timed out is cancelled: waiting for rice costs at most 100 ms
use std::time::{Duration, Instant};
use tokio::time::{sleep, timeout};

async fn fetch_price(cents: u32, millis: u64) -> u32 {
    sleep(Duration::from_millis(millis)).await;
    cents
}

async fn price_or_timeout(name: &'static str, cents: u32, millis: u64) -> u32 {
    match timeout(Duration::from_millis(100), fetch_price(cents, millis)).await {
        Ok(price) => price,
        Err(_) => {
            println!("{name} timed out");
            0
        }
    }
}

#[tokio::main]
async fn main() {
    let start = Instant::now();
    let tea = price_or_timeout("tea", 12, 50).await;
    let rice = price_or_timeout("rice", 48, 300).await;
    println!("tea: {tea}, rice: {rice} after {:?}", start.elapsed());    // rice timed out; then tea: 12, rice: 0 after about 150ms
}
```

**Key takeaway**: when the time is up, `timeout` drops the future inside it, and the cancelled query
takes up no more time. So the two queries take 50 ms plus 100 ms (the limit) together, not 50 ms plus
300 ms.

</details>
</details>

***
