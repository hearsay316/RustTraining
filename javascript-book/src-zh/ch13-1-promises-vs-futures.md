## 异步编程：Promise 与 Future

> **你将学到什么：** Rust 的 `Future` 和 JavaScript 的 Promise 有什么不同；怎样写 `async` 函数、怎样 `.await` 它；怎样用 `tokio::join!` 让几个 Future 同时跑；怎样用 `tokio::spawn` 把任务放到后台；超时和取消是怎么回事。
>
> **难度：** 🔴 高级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **异步（async）**：发起一件事之后不站在原地干等，等它有结果了再回来处理。
> - **Promise**：JavaScript 里“以后才会有结果”的凭证。创建它的那一刻，事情就已经开始了。
> - **事件循环（event loop）**：JavaScript 的调度员，第 13 章讲过。你的代码排成一队，它一件一件地拿出来执行。
> - **Future**：Rust 里对应的“取餐小票”：它代表一件将来才有结果的事，但光有小票没人去做——要等有人来催（轮询）才开始。
> - **`async` / `await`**：`async` 用来标记一个“中间可以停下来等”的函数；`.await` 是停下来的那个点。
> - **运行时 / 执行器（runtime / executor）**：负责催单的服务台：不停地推动异步任务往前走。Rust 标准库不带，通常用 `tokio`。
> - **任务（task）**：交给了运行时去推动的一件事。用 `tokio::spawn` 启动的 Future 就是一个任务。
> - **poll（轮询）**：催单，问一句“好了吗？”
> - **Waker**：取餐呼叫铃：事情有进展时按铃，叫执行器再来问。
> - **`tokio::join!`**：名字后面带 `!`，说明它是一个宏（会写代码的代码，第 12.1 章讲过）。它让几个 Future 同时跑，等它们全都完成。
> - **`tokio::spawn`**：把一件事交给服务台，让它现在就开始跑，先不用等它。

异步是这样做事的：先发起一件事，等它的时候不卡住页面，好了再接着处理。你如果写过 JavaScript，就已经习惯这种想法了；没写过也不要紧，记住这一句就够。Rust 的想法一样，做法不同。最大的意外是这一条：**Rust 的 Future 是“懒”的**，创建它的时候什么都不会发生。

先打个比方。

> **💡 生活比喻**
> JavaScript 的 Promise 像在快餐店点了餐：下单那一刻后厨就开始做了，你拿着一张取餐凭证去等，叫到号就去取。
>
> Rust 的 Future 也给你一张票，一张取餐小票。可这张小票有个怪处：你没把它交到服务台之前，后厨根本不知道有这一单，什么都不会做。只有把它交给服务台（运行时），服务台拿着小票去问“这份做了吗”（轮询），后厨才开始做；没做好的时候，它会留一句“还没好，好了我按铃”。`await` 就是“把小票交给服务台，站在这里等它好”。
>
> 对应到程序里：取餐小票是 Future；服务台是运行时（tokio）；问“做了吗”是轮询；按铃是 Waker。

### Promise：主动开工，由事件循环推动

```js
// JavaScript —— 创建 Promise 的那一刻，事情就开始了
const timer = new Promise((resolve) => setTimeout(() => resolve("done"), 1000));
console.log("started");            // 立刻打印；等待发生在别处
const value = await timer;         // 这个函数暂停，线程空出来
console.log(value);                // done
```

上面这段 JavaScript 代码做的事：`new Promise(…)` 里传进去的函数会立刻执行——它用 `setTimeout` 定了一个 1 秒后响的闹钟，闹钟响了就调用 `resolve("done")`，表示“有结果了”（第 1 章说过：一张 Promise 事办成了，叫兑现）。紧接着就打印 `started`，不用等那一秒。`await timer` 让这段代码停下来，等结果到了再往下走，最后打印 `done`。

这里发生了三件事（这个例子在最外层直接写了 `await`，这在 ES 模块和网页里是允许的）。创建 Promise 会立刻运行它的函数，所以一秒的等待马上就开始了。浏览器或 Node 的事件循环（就是那个调度员）会在之后调用 `resolve`。`await` 把这个函数暂停（挂起），等到那时候再继续，这期间线程去跑别的代码，照常不耽误。

### Future：需要一个运行时来推动的“懒”值

Rust 里和 Promise 对应的东西叫 `Future`。它自己不会跑：在有人来**轮询**它、问一句“好了吗”之前，什么都不会发生。轮询它的那个东西叫**运行时**，也叫执行器。Rust 的标准库定义了 `Future`，但不附带运行时；几乎人人都在用的是 `tokio`（Rust 的一个 crate，crate 就相当于 npm 的包；Deno 的运行时就是用它搭的）。在 `Cargo.toml` 里加上这一行依赖：`tokio = { version = "1", features = ["full"] }`。

```rust
// Rust —— 由 tokio 运行的异步 main
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    println!("started");
    sleep(Duration::from_secs(1)).await;     // 等一秒，但不占着线程不放
    println!("done");
}
```

`#[tokio::main]` 是一个宏（会写代码的代码，第 12.1 章讲过的属性宏）。它启动运行时，把 `main` 的函数体交给这个服务台——函数体本身就是一个 Future，一张取餐小票。`sleep(…)` 只是创建一个 Future；`.await` 才是它真正开始跑的地方。

Future 被创建了却没有被 `.await`，这时和 JavaScript 的区别就看得见了：

```rust
// Rust —— 没被 await 之前，Future 什么都不做
use std::time::Duration;
use tokio::time::sleep;

async fn wait_and_tell() -> &'static str {
    sleep(Duration::from_millis(10)).await;
    "finished"
}

#[tokio::main]
async fn main() {
    let future = wait_and_tell();     // 现在什么都没发生
    println!("before awaiting");      // 这一行先打印
    let result = future.await;        // 现在函数才一步、一步地跑起来
    println!("{result}");             // finished
}
```

在 JavaScript 里，调用一个 `async` 函数，它的函数体立刻开始执行。在 Rust 里，调用一个 `async` 函数只是造出一个 Future；函数体要等这个 Future 被 `await` 的时候才运行。

### 轮询是怎么回事

一个 Future 还没好的时候，本来可以一遍又一遍地问它“好了吗”，直到它好了为止——但这是白费力气。实际上，每次轮询时 Future 都会收到一个 **`Waker`**，相当于一个取餐呼叫铃。Future 在回答“还没好”之前，先安排好“等我有进展时按这个铃”，然后运行时就可以放心地去跑别的任务。

```mermaid
sequenceDiagram
    participant M as 异步 main
    participant R as tokio 运行时
    participant F as sleep 的 Future
    R->>M: 开始运行 main
    R->>F: 轮询：好了吗？
    F-->>R: 还没好 —— 1 秒后我按铃
    R->>R: 去跑别的任务
    R->>F: 铃响了，再轮询一次
    F-->>R: 好了
    R-->>M: 让 main 从 .await 之后继续
```

你很少需要自己写轮询的代码。你写的是 `async fn` 和 `.await`，然后把别人写好的 Future 组合起来。

### 返回类型和错误

一个写着返回 `T` 的 `async fn`，真正返回的是一个“将来给出 `T`”的 Future。错误照常装在 `Result` 里，`?` 在异步函数里也能用。

```rust
// Rust —— 异步代码里的 Result 和 ?
async fn fetch_user(id: u32) -> Result<String, String> {
    if id == 0 {
        return Err(String::from("id must not be 0"));
    }
    Ok(format!("user {id}"))
}

async fn greet(id: u32) -> Result<String, String> {
    let name = fetch_user(id).await?;      // 如果是 Err，就把它返回给 greet 的调用者
    Ok(format!("hello {name}"))
}

#[tokio::main]
async fn main() {
    println!("{}", greet(7).await.unwrap());     // hello user 7
    println!("{}", greet(0).await.unwrap_err()); // id must not be 0
}
```

上面这段 Rust 代码做的事：`fetch_user` 是一个 `async fn`，写着返回 `Result<String, String>`：编号是 0，就交回 `Err`，里面是一句说明；否则交回 `Ok`，里面是 `user 编号`。`greet` 里的 `fetch_user(id).await?` 分两步：先 `.await` 等到结果，再用 `?`（第 9 章讲过）看一眼——是 `Err`，就把它原样交给调用 `greet` 的人；是 `Ok`，就取出名字，拼成 `hello 名字`。`main` 里，`greet(7)` 成功，`unwrap()` 取出里面的 `hello user 7`；`greet(0)` 失败，`unwrap_err()` 正好是 `unwrap()` 的反面，`Err` 时取出里面的错误，所以打印 `id must not be 0`。

### 让几件事同时跑

在 JavaScript 里，`Promise.all`（等几张 Promise 全部兑现的办法）等的是几个已经在跑的 Promise。在 Rust 里，Future 还没开始跑，所以负责等的那个东西得同时负责启动它们。`tokio::join!` 做的就是这件事：它同时轮询传给它的所有 Future，等它们每一个都完成。

```rust
// Rust —— 两次等待同时进行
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
    println!("{temperature}°C, {humidity}% after {:?}", start.elapsed());   // 大约 100ms

    // 同样这两个调用，如果挨个 await，就要 200 ms：
    // let temperature = fetch_temperature().await;
    // let humidity = fetch_humidity().await;
}
```

程序花了大约 100 毫秒，而不是 200：一个 Future 在等待的时候，运行时去轮询另一个。如果 Future 返回的是 `Result`，`tokio::try_join!` 会在遇到第一个错误时就结束，相当于 `Promise.all` 被拒绝。

### 后台任务：`tokio::spawn`

想现在就启动一个 Future、稍后再来取结果——也就是 JavaScript 里“调用一个异步函数但先不 `await`”的习惯——用 `tokio::spawn`。它让 Future 立刻在运行时上跑起来，并返回一个 `JoinHandle`（第 13 章讲过的句柄：拿着它，才能等它结束、向它要结果），而这个句柄本身也是一个 Future。

```rust
// Rust —— 先启动一个任务，继续干自己的事，然后再来取结果
use std::time::Duration;
use tokio::time::sleep;

async fn send_email(address: String) -> bool {
    sleep(Duration::from_millis(50)).await;
    println!("sent to {address}");
    true
}

#[tokio::main]
async fn main() {
    let handle = tokio::spawn(send_email(String::from("ada@example.com")));    // 从现在起就在跑
    println!("the main task continues");                                       // 先打印这一行
    let delivered = handle.await.unwrap();      // 任务崩溃了的话就是 Err
    println!("delivered: {delivered}");         // 先 sent to …，再 delivered: true
}
```

上面这段 Rust 代码做的事：`send_email` 是一个 `async fn`，它先等 50 毫秒，打印 `sent to …`，再交出 `true`。`tokio::spawn(…)` 一执行，这件事就交给了服务台，马上开始跑，不用等谁去 `.await`；所以 `main` 接下来的一行先打印 `the main task continues`。走到 `handle.await`，`main` 才停下来等发邮件的结果：拿到 `true`，最后打印 `delivered: true`。

因为这个任务可能比启动它的函数活得更久，Future 必须拥有它用到的数据，和线程的要求（第 13 章）一样。

### 超时和取消

JavaScript 用 `AbortController`（专门用来通知一个任务“别做了”的工具）来取消，还要让一个计时器和任务赛跑。Rust 的规则更简单：**把 Future 丢弃，它就被取消了**。还没跑到的那部分，就再也不跑了。这样做是安全的，因为 Future 拥有它用的一切；不会有别的东西还指着它里面。

```rust
// Rust —— 对一个太慢的 Future 死心
use std::time::Duration;
use tokio::time::{sleep, timeout};

#[tokio::main]
async fn main() {
    let slow = sleep(Duration::from_secs(10));
    match timeout(Duration::from_millis(100), slow).await {
        Ok(_) => println!("finished in time"),
        Err(_) => println!("gave up after 100 ms"),    // 走的是这一行；`slow` 被丢弃了
    }
}
```

`tokio::time::timeout` 让一段时间和一个 Future 赛跑，时间到了就返回 `Err`。想要“几个 Future 里谁先完成谁算数”，也就是 `Promise.race` 的对应物，用 `tokio::select!`。

### 别卡住线程

在 `async fn` 里，任何把线程卡住（阻塞）的东西，都会让所有和它共用这个线程的任务停下来——和在 JavaScript 事件循环上跑一个很长的同步循环是一个效果（同步的代码是一口气做完、中途不让出线程的代码）。等待要用 `tokio::time::sleep(…).await`，不要用 `std::thread::sleep(…)`；长时间的阻塞工作交给 `tokio::task::spawn_blocking`，它会放到另一个线程上去做。

### 速查表

| JavaScript | Rust（配合 tokio） |
|---|---|
| 创建 Promise 就开始了工作 | 调用 `async fn` 只是创建一个 Future |
| 事件循环推动 Promise | 运行时轮询 Future |
| `await promise` | `future.await` |
| `Promise.all([a(), b()])` | `tokio::join!(a(), b())` |
| `Promise.race([…])` | `tokio::select!` |
| 没有 await 的 Promise 照样在跑 | `tokio::spawn(task)`，之后 `handle.await` |
| `AbortController` | 把 Future 丢弃，或者 `timeout(duration, future)` |
| `setTimeout` | `tokio::time::sleep(duration).await` |

> 📌 **另请参阅：** [第 13 章 — 并发](ch13-concurrency.md) 讲线程、`Arc` 和 `Mutex`；[第 12 章 — 闭包和迭代器](ch12-closures-and-iterators.md) 讲迭代器，迭代器和异步流（stream）是亲戚，前者是同步的，后者是异步的；本站的 [Async Rust](../async-book/) 深入讲运行时、Pin（把东西钉在原地，不许它搬家）和怎样自己写 Future。

***

## 练习

<details>
<summary><strong>🏋️ 练习：三个“下载”同时跑</strong>（点击展开）</summary>

**挑战**：让三个慢函数同时跑，并把所有结果都收回来。

1. 写 `async fn download(id: u32, millis: u64) -> u32`，它先等 `millis` 毫秒，然后返回 `id`。
2. 在 `main` 里用 `tokio::join!` 同时发起三次下载，分别是 300 毫秒、200 毫秒和 100 毫秒。
3. 打印三个 id，以及整件事一共花了多久。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 总耗时就是最长的那一次等待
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
    println!("{first}{second}{third} after {:?}", start.elapsed());    // 123，大约 300ms 之后
}
```

**关键要点**：`tokio::join!` 把三个 Future 都启动起来，一起等，所以程序花的时间等于最慢的那个。没有 `join!` 的话，每个 `.await` 都要等上一个“下载”做完才开始下一个。

</details>
</details>

***
