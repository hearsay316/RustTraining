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
const value = await timer;         // 这段代码暂停，线程空出来
console.log(value);                // done
```

上面这段 JavaScript 代码做的事：`new Promise(…)` 里传进去的函数会立刻执行——它用 `setTimeout` 定了一个 1 秒后响的闹钟，闹钟一响，浏览器或 Node 的事件循环（就是那个调度员）就调用 `resolve("done")`，表示“有结果了”（第 1 章说过：一张 Promise 事办成了，叫兑现）。所以一秒的等待马上就开始了，程序不用等它，紧接着就打印 `started`。`await timer` 让这段代码停下来（挂起），这期间线程去跑别的代码，照常不耽误；等结果到了再往下走，最后打印 `done`。这个例子把 `await` 写在了最外层。这只有在 ES 模块（第 8 章讲过）里才允许。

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

程序花了大约 100 毫秒，而不是 200：一个 Future 在等待的时候，运行时去轮询另一个。`Instant::now()` 记下开始的那一刻，`start.elapsed()` 算出从那一刻到现在过了多久，这一章后面量时间都靠这两句。如果 Future 返回的是 `Result`，`tokio::try_join!` 会在遇到第一个错误时就结束，相当于 `Promise.all` 被拒绝。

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

上面这段 Rust 代码做的事：`send_email` 是一个 `async fn`，它先等 50 毫秒，打印 `sent to …`，再交出 `true`。`tokio::spawn(…)` 一执行，这件事就交给了服务台，马上开始跑，不用等谁去 `.await`；所以 `main` 接下来的一行先打印 `the main task continues`。这个先后是那 50 毫秒的等待排出来的，不是规则保证的：机器特别卡的时候，先后可能反过来。这一章里靠几十毫秒的时间差排出先后的例子都是这样，你看到的顺序和书上不一样，不是写错了。走到 `handle.await`，`main` 才停下来等发邮件的结果：拿到 `true`，最后打印 `delivered: true`。

因为这个任务可能比启动它的函数活得更久，Future 必须拥有它用到的数据，和线程的要求（第 13 章）一样。

### 很多任务：都交出去，再挨个收结果

前面的例子只交了一件事给服务台。事情一多，JavaScript 里的习惯写法是：调用几个 `async` 函数，一个都不 `await`，把交回来的 Promise 先放进一个数组，稍后再一起收结果。

```js
// JavaScript —— 不 await：async 函数一调用，函数体就开始跑；稍后再一起收结果
function wait(millis) {
  return new Promise((resolve) => setTimeout(resolve, millis));    // 一张“millis 毫秒以后兑现”的凭证
}

async function temperature(city, degrees, millis) {
  await wait(millis);                 // 等一会儿，假装在查这座城市的气温
  console.log(`got ${city}`);
  return `${city}: ${degrees}°`;
}

const pending = [temperature("Tokyo", 21, 300), temperature("Paris", 18, 100), temperature("Cairo", 30, 200)];
console.log("all started");                  // 先打印这一行；接着依次是 got Paris、got Cairo、got Tokyo
const results = await Promise.all(pending);  // 等三张凭证都兑现，按原来的顺序收好结果
console.log(results);                       // [ 'Tokyo: 21°', 'Paris: 18°', 'Cairo: 30°' ]
```

上面这段 JavaScript 代码做的事：`wait` 用 `setTimeout`（JavaScript 的闹钟）定了一个 `millis` 毫秒后响的闹钟，闹钟一响就兑现这张 Promise，所以 `await wait(millis)` 的意思是“等这么久再往下走”。`temperature` 是一个 `async` 函数：先等一会儿（假装在查这座城市的气温），打印一行，再用模板字符串（反引号里嵌 `${…}`，第 3 章讲过）把结果拼出来交回去。调用它三次、一次都不 `await`，三个函数却都已经开始了，所以紧接着就打印 `all started`，然后按巴黎、开罗、东京的先后各打印一行 `got …`。最后 `Promise.all(pending)` 等三张凭证全部兑现，按数组里的顺序把结果装进 `results`。

```rust
// Rust —— 三个任务先后交给服务台，谁都不用等；稍后再逐个收结果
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
    let tokyo = tokio::spawn(temperature("Tokyo", 21, 300));    // 从这一行起就在跑
    let paris = tokio::spawn(temperature("Paris", 18, 100));
    let cairo = tokio::spawn(temperature("Cairo", 30, 200));
    println!("all started");                                     // 先打印这一行；接着是 got Paris、got Cairo、got Tokyo

    let mut results = vec![];
    for handle in [tokyo, paris, cairo] {
        results.push(handle.await.unwrap());      // 等的是收结果；三件事早就在跑了
    }
    println!("{results:?} after {:?}", start.elapsed());    // ["Tokyo: 21°", "Paris: 18°", "Cairo: 30°"]，大约 300ms
}
```

Rust 这段打印的东西和 JavaScript 那段对得上：先 `all started`，再依次是巴黎、开罗、东京，最后是按原来顺序排好的三个结果。有两点要留意。第一，`handle.await` 等的是“收结果”，不是“开始干活”。三件事在 `tokio::spawn` 那一行就交给了服务台，所以你虽然按东京、巴黎、开罗的顺序挨个等，总共也只花最长的那 300 毫秒，而不是三次相加的 600 毫秒。第二，`handle.await` 交回来的是 `Result`（第 13 章的 `join()` 也是这样）：任务中途 panic 了，它就是 `Err`，所以这里是 `.unwrap()`。

这里正好能看到这一章开头那条规则的后果。JavaScript 里，没 `await` 的 Promise 放进数组照样在跑；Rust 里，要是不用 `tokio::spawn`，直接写 `let pending = vec![temperature("Tokyo", 21, 300), …]`，这个 `Vec` 里只是三张没人理的取餐小票，一个气温也查不回来。单独调用一个 `async` 函数却不 `.await`，编译器还会提醒你：``unused implementer of `Future` that must be used``（造出来的 Future 必须被用上），后面跟着一句 ``futures do nothing unless you `.await` or poll them``（不 `.await`、不轮询，Future 什么都不做）。把它放进 `Vec` 以后，连这句提醒都没有了：编译器顶多抱怨 `pending` 这个变量没被用到，不会再提 Future 的事。

### 超时和取消

JavaScript 用 `AbortController`（专门用来通知一个任务“别做了”的工具）来取消，还要让一个计时器和任务赛跑。Rust 的规则更简单：**把 Future 丢弃，它就被取消了**。还没跑到的那部分，就再也不跑了。这样做是安全的：Future 被丢弃时，它拥有的东西跟着一起被丢弃；借用规则又保证，不会有别的东西还指着它里面。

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

### 谁先完成谁算数：`tokio::select!`

> **📖 名词解释**（这一节的词）
> - **`Promise.race`**：JavaScript 里“几张 Promise 谁先有结果（兑现或拒绝），就用谁的结果”的办法。
> - **`tokio::select!`**：Rust 里对应的宏：同时轮询几个 Future，谁先完成就用谁的结果。

上一节最后提到的 `tokio::select!` 和 `Promise.race` 只有“选结果”这一半是一样的。输的那一方是什么结局，两边完全不同。

```js
// JavaScript —— Promise.race：几张 Promise 谁先有结果，就用谁的结果
function wait(millis) {
  return new Promise((resolve) => setTimeout(resolve, millis));
}

async function download(name, millis) {
  await wait(millis);
  console.log(`${name} finished`);
  return name;
}

const winner = await Promise.race([download("cache", 50), download("network", 100)]);
console.log("winner: " + winner);   // 先 cache finished，再 winner: cache
await wait(150);                    // 等的这 150 毫秒里，打印 network finished
console.log("main ends");
```

上面这段 JavaScript 代码做的事：`download` 等一会儿以后打印一行“下载完了”，再交回名字。这里同时发起了两次下载：缓存那份 50 毫秒就好，网络那份要 100 毫秒。`Promise.race([…])` 同时盯着这两张 Promise，谁先有结果就用谁的结果，所以 `winner` 是 `cache`。注意 `network finished` 那一行：赛跑早就有结果了，输的那次下载却没有人叫停，照样做完。

```rust
// Rust —— tokio::select!：谁先完成用谁；输的那个当场被丢弃，再也不跑了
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
        name = download("cache", 50) => name,       // 箭头后面写：它赢了以后交出什么
        name = download("network", 100) => name,
    };
    println!("winner: {winner}");
    sleep(Duration::from_millis(150)).await;        // 再等一会儿，也不会有 network finished
    println!("main ends");
}
```

Rust 这段的输出比 JavaScript 少了一行：`network finished` 没有出现。`tokio::select!` 的大括号里，每一行是一个参赛的 Future：`=` 右边是它，`=` 左边是给它的结果起的名字，`=>` 后面是它赢了以后交出什么。缓存那份快，先完成，所以这里 `winner` 就是 `cache`；这时网络那份还没完成，`select!` 当场把它丢弃。这个先后同样是 50 毫秒的时间差排出来的，前面说过，它不算保证。按这一章的规则，丢弃就是取消，所以 `main` 后面又等了 150 毫秒，也不会看到它做完。

想让输的那件事在 JavaScript 里也停下来，得用前面说过的 `AbortController`，而且要任务自己配合：它收到“别做了”的信号，才会停。Rust 这边不用任务配合，丢弃就是当场取消；但已经做完的那部分同样不会撤销，这一点“深入一点”会讲到。

### 别卡住线程

在 `async fn` 里，任何把线程卡住（阻塞）的东西，都会让所有和它共用这个线程的任务停下来——和在 JavaScript 事件循环上跑一个很长的同步循环是一个效果（同步的代码是一口气做完、中途不让出线程的代码）。等待要用 `tokio::time::sleep(…).await`，不要用 `std::thread::sleep(…)`；长时间的阻塞工作交给 `tokio::task::spawn_blocking`，它会放到另一个线程上去做。

### 会卡住的活儿：交给 `spawn_blocking`

> **📖 名词解释**（这一节的词）
> - **阻塞（blocking）**：把线程卡住。线程被卡住的时候只能干等，推进不了同一线程上的任何别的任务。
> - **`spawn_blocking`**：`tokio::task::spawn_blocking`，把一段会卡住线程的活儿交给运行时，让它换一个线程去做。

“卡住线程”到底是什么样子？先用 JavaScript 看一遍。

```js
// JavaScript —— 一段同步的慢代码，会把排在后面的计时器一起卡住
const timer = new Promise((resolve) => setTimeout(() => resolve("timer done"), 100));
const start = Date.now();
while (Date.now() - start < 300) {}        // 同步地忙 300 毫秒：中间不让出线程
console.log("slow work finished after", Date.now() - start);   // slow work finished after 300 左右
console.log(await timer);                  // timer done
```

上面这段 JavaScript 代码做的事：先定下一个 100 毫秒后兑现的 Promise。接下来是一个空的 `while` 循环：条件成立就一直转圈，这里花括号里什么都没有。`Date.now()` 是“现在的时刻”，一个不停变大的毫秒数；只要离开始还没到 300 毫秒，这个循环就一遍又一遍地看表，别的什么都不做。你可以把它想成一道要算 300 毫秒的数学题。这段代码是同步的，事件循环插不上手，所以 100 毫秒的计时器要等慢活儿做完才轮得到。

Rust 里对应的错误，是把会卡住线程的代码直接写进 `async fn`。比如用了 `std::thread::sleep`（第 13 章用过的、让线程干等的那个 `sleep`），而不是 `tokio::time::sleep`：

```rust
// Rust —— ❌ 慢活儿直接写在 async fn 里：连不相干的计时器也被卡住
use std::time::{Duration, Instant};
use tokio::time::sleep;

async fn timer(start: Instant) {
    sleep(Duration::from_millis(100)).await;
    println!("timer done after {:?}", start.elapsed());      // 本该是 100ms 左右
}

async fn slow_work(start: Instant) {
    std::thread::sleep(Duration::from_millis(300));          // 把线程卡住 300 毫秒
    println!("slow work finished after {:?}", start.elapsed());
}

#[tokio::main]
async fn main() {
    let start = Instant::now();
    tokio::join!(timer(start), slow_work(start));
    // 打印：slow work finished after 300ms 左右，然后才是 timer done after 300ms 左右
}
```

`timer` 和 `slow_work` 是同时开始的。`timer` 本该 100 毫秒就好，输出却是两件事都在 300 毫秒左右才完成。原因是 `join!` 让这两个 Future 共用一个线程：`slow_work` 把线程卡住的那 300 毫秒里，`timer` 等的 100 毫秒早就过了，却没有人能来轮询它、让它接着往下走。把会卡住的活儿交给 `spawn_blocking` 就好了：

```rust
// Rust —— ✅ 把会卡住的活儿交给 spawn_blocking：计时器按时响
use std::time::{Duration, Instant};
use tokio::task::spawn_blocking;
use tokio::time::sleep;

async fn timer(start: Instant) {
    sleep(Duration::from_millis(100)).await;
    println!("timer done after {:?}", start.elapsed());      // 100ms 左右
}

async fn slow_work(start: Instant) {
    let handle = spawn_blocking(move || {
        std::thread::sleep(Duration::from_millis(300));      // 卡住的是另一个线程
        println!("slow work finished after {:?}", start.elapsed());
    });
    handle.await.unwrap();       // 后台线程 panic 了的话就是 Err
}

#[tokio::main]
async fn main() {
    let start = Instant::now();
    tokio::join!(timer(start), slow_work(start));
    // 打印：timer done after 100ms 左右，然后才是 slow work finished after 300ms 左右
}
```

两段代码只有 `slow_work` 的写法不同。`spawn_blocking` 的用法和 `tokio::spawn` 很像：收下一个闭包，交回一个句柄；`.await` 这个句柄，再 `.unwrap()`，就拿到闭包的返回值。区别是它不造异步任务，而是让闭包到运行时准备的另一批线程上去跑。现在是那个线程被卡着，当前线程空了出来，`timer` 就按时响了。真正的程序里会卡住线程的，通常是很费时间的计算，或者没按异步方式写的文件读写。

### 常见错误

**错误一：在普通的 `main` 里写 `.await`。**

`.await` 只能写在 `async` 函数或 `async { … }` 块里。刚学的时候很容易忘了把 `main` 也写成异步的：

```rust,ignore
// Rust —— ❌ 这段代码编译不过
async fn fetch_user(id: u32) -> String {
    format!("user {id}")
}

fn main() {
    println!("{}", fetch_user(7).await);
    // ❌ error[E0728]: `await` is only allowed inside `async` functions and blocks（.await 只能写在 async 函数或 async { … } 块里）

    // 把上面的 main 改成 `async fn main()` 以后，编译器换了一句：
    // ❌ error[E0752]: `main` function is not allowed to be `async`（main 函数不允许是 async 的）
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

上面是第一个报错的完整样子。不用读完整段话，只看箭头：`^^^^^` 指着 `await`，上面一行说 `main` “不是 `async`”。第二个报错更直接：`main` 不允许是 `async` 的。因为 Rust 规定 `main` 必须是普通函数，总得有一个普通的地方，好在那里启动运行时。这正是 `#[tokio::main]` 的用处（第 12.1 章讲过，它是一个属性宏）。把它写在 `async fn main` 的上一行，它就替你生成一个普通的 `main`，里面先启动 tokio，再运行你写的那个异步的 `main`：

```rust
// Rust —— ✅ 在 async fn main 的上一行加上 #[tokio::main]
async fn fetch_user(id: u32) -> String {
    format!("user {id}")
}

#[tokio::main]
async fn main() {
    println!("{}", fetch_user(7).await);     // user 7
}
```

**错误二：交给 `tokio::spawn` 的任务借用了局部变量。**

```rust,ignore
// Rust —— ❌ 这段代码编译不过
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

第 13 行下面那一排虚线和箭头不用细读，它们说的是 `address` 被借走了，却活不到要求的那么久。后面还有一小段指向 tokio 自己源代码的说明，和你的代码无关。只看最后那个 `-`：它指着 `main` 的结尾，旁边的话（`address` dropped here while still borrowed）是说“`address` 在这里被丢弃了，可它还被人借着”。原因就是前面说过的那一条：任务可能比启动它的函数活得久。`main` 也许早就返回了，邮件还在发；到那时 `address` 已经没了，任务手里那张指路牌（借用，第 7 章）指着一块已经不用的地方。所以 `tokio::spawn` 要求任务自己拥有它用到的每一样东西。第 13 章开线程时的那条规矩（`'static`，第 7.2 章讲过）在这里一模一样。

改法是让任务把数据带走，比如让函数收下 `String` 本身，而不是借用它：

```rust
// Rust —— ✅ 把数据本身交给任务
use std::time::Duration;
use tokio::time::sleep;

async fn send_email(address: String) {
    sleep(Duration::from_millis(10)).await;
    println!("sent to {address}");
}

#[tokio::main]
async fn main() {
    let address = String::from("ada@example.com");
    let handle = tokio::spawn(send_email(address));    // 所有权移动给任务：main 之后不能再碰它
    handle.await.unwrap();                            // sent to ada@example.com
}
```

### 深入一点：`.await` 到底停在哪里

这一章反复说“`.await` 是停下来的地方”。停下来的到底是什么？弄明白这一点，这一章的几条规则就连起来了。

> **💡 生活比喻**
> 你在厨房里同时做两个菜，每个菜谱都是“干一步，等一会儿，再干一步”。你不会站在锅边干等：一开始等，你就在脑子里记一笔“这个菜做到哪一步了、锅里有什么”，然后转身去忙另一个菜；那边也停下来等了，你就看哪个锅先好，回到那个锅接着做。
>
> 对应到程序里：一个菜的菜谱是一个 `async fn`；每次“等一会儿”是一个 `.await`；脑子里那份“做到哪一步、手头有什么”的记录，是编译器替每个 `async fn` 自动生成的状态机；在两个锅之间转身，是同一个线程在两个 Future 之间轮流推进。

> **📖 名词解释**（这一节的词）
> - **状态机（state machine）**：进度记录册：记着做到第几步、每一步的中间结果是什么。`async fn` 交回来的 Future 就是一个状态机。

编译器看到 `async fn`，会悄悄把它改写成一个状态机（一个新的类型），里面记着三样东西：函数体停在了哪个位置（也就是第几个 `.await`）、每个 `.await` 后面还要接着用的变量、此刻正在等的那个 Future。轮询它的时候，它从上次停下的地方一直跑到下一个 `.await`：要么到了终点，回答“好了”；要么又开始等，回答“还没好”，并约好一有进展就按铃。这一下能解释这一章的几条规则。调用 `async fn` 只是造出这个状态机，所以什么都不发生；丢弃它就是把记录册扔掉，所以后面还没跑的步骤再也不跑；`join!` 能让几件事“同时”跑，是因为几个状态机轮流使用同一个线程。后两条可以用输出亲眼看一看。

先看“同时跑”：每个 `.await` 都把函数体切开，两段代码交替往前走。

```rust
// Rust —— 每到一个 .await，这个函数就停下来，线程去推进对方
use std::time::Duration;
use tokio::time::sleep;

async fn cook(dish: &str, step_millis: u64) {
    println!("{dish}：下锅");
    sleep(Duration::from_millis(step_millis)).await;      // 可以停下来的地方
    println!("{dish}：翻炒");
    sleep(Duration::from_millis(step_millis)).await;      // 又一个可以停下来的地方
    println!("{dish}：出锅");
}

#[tokio::main]
async fn main() {
    println!("join!：");     // 接着是：青椒下锅、土豆下锅、青椒翻炒、土豆翻炒、青椒出锅、土豆出锅
    tokio::join!(cook("青椒", 100), cook("土豆", 150));
    println!("挨个 await：");   // 接着是：青椒的三步，然后才是土豆的三步
    cook("青椒", 100).await;
    cook("土豆", 150).await;
}
```

用 `join!` 的时候，两行“下锅”马上都打印了：两个函数各自跑到第一个 `.await` 就停下，线程转去推进对方，之后又转回来。青椒每一步 100 毫秒，土豆每一步 150 毫秒，所以“翻炒”“出锅”谁先谁后是时间说了算：靠的是每一步 50 毫秒的差距，机器特别卡的时候，先后也会变。挨个 `await` 的时候，青椒整个做完了才轮到土豆。还有一件事要记住：两件事恰好同时可以继续时，谁先谁后并没有保证（谁先被轮询并不固定），写代码时不要去猜这个先后。

再看“丢弃就是取消”：被取消的 Future 停在当时的 `.await` 上，再也没人回来接着做。

```rust
// Rust —— 被取消的 Future 停在当时那个 .await 上；它拥有的东西跟着被丢弃
use std::time::Duration;
use tokio::time::{sleep, timeout};

struct Kettle;

impl Drop for Kettle {
    fn drop(&mut self) {
        println!("水壶关掉了");        // Future 被丢弃时，它拥有的东西也跟着被丢弃
    }
}

async fn make_tea() {
    let _kettle = Kettle;              // 这把水壶归 make_tea 这个 Future 所有
    println!("水放上了");
    sleep(Duration::from_millis(100)).await;
    println!("水开了，开始泡茶");
    sleep(Duration::from_millis(100)).await;
    println!("茶泡好了");               // 这一行永远不会执行
}

#[tokio::main]
async fn main() {
    match timeout(Duration::from_millis(150), make_tea()).await {
        Ok(()) => println!("喝上了"),
        Err(_) => println!("等不及了，走了"),       // 走的是这一行
    }
    sleep(Duration::from_millis(150)).await;       // 再等一会儿：也不会有“茶泡好了”
    println!("main ends");
}
```

泡茶做到第二个 `.await`（等茶泡开）时，150 毫秒的时限到了。`timeout` 把 `make_tea()` 丢弃，“茶泡好了”就再也没有打印。`Kettle` 是一个空壳类型（第 10.1 章见过）：结构体里不带任何字段，这里只是借它的 `Drop`，好让你看见“被丢弃”的那一刻。水壶归这个 Future 所有，Future 被丢弃时它也跟着被丢弃，第 7 章讲的 `Drop` 照常运行，于是看到“水壶关掉了”。它打印在“等不及了，走了”前面：`.await` 一拿到结果，`timeout` 包着的 `make_tea()` 就已经被丢弃了，然后才轮到 `match` 里那一支去打印。

从这个例子带走三条实用的结论：

- 已经做完的部分不会撤销。水已经开了。取消只保证“没跑的那部分不再跑”，不保证“把事情恢复原样”。
- 一定要执行的收尾工作，交给 `Drop`。写在 `.await` 后面的代码不保证会执行；`Drop` 在 Future 被丢弃时照样会运行。
- 丢弃 `JoinHandle` 并不会取消任务。任务已经交给服务台了，丢弃句柄它也照样做完，只是结果没人去取了。不过 `main` 一返回，运行时就关闭，还没做完的异步任务会被直接停掉，不会等它们；已经在跑的 `spawn_blocking` 任务是例外，运行时会等它做完。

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

---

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

<details>
<summary><strong>🏋️ 练习：给慢任务加超时</strong>（点击展开）</summary>

**挑战**：从两个来源查价格，每个来源最多等 100 毫秒。按时回来的，记下它的价格；超时的，打印一行提示，把价格记成 `0`。

1. 写 `async fn fetch_price(cents: u32, millis: u64) -> u32`：等 `millis` 毫秒以后返回 `cents`（假装这就是查到的价格，单位是分）。
2. 写 `async fn price_or_timeout(name: &'static str, cents: u32, millis: u64) -> u32`：用 `tokio::time::timeout` 给 `fetch_price` 加上 100 毫秒的上限。按时回来就返回价格；超时就打印 `name timed out`，返回 `0`。
3. 在 `main` 里依次查茶（50 毫秒回来，价格 12）和米（300 毫秒才回来，价格 48），最后打印两个价格和一共用了多久。整个程序应当在 200 毫秒以内跑完，因为等米的那一次被取消了。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 超时的那一次被取消：等米最多只耽误 100 毫秒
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
    println!("tea: {tea}, rice: {rice} after {:?}", start.elapsed());    // rice timed out；tea: 12, rice: 0，大约 150ms
}
```

**关键要点**：`timeout` 到点以后把里面的 Future 丢弃，被取消的查询不会再占时间。所以两次查询一共是 50 毫秒加 100 毫秒（上限），而不是 50 毫秒加 300 毫秒。

</details>
</details>

***
