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

### 进阶：三件事：小票、服务台、厨师

这一章开头说过：**Rust 的 Future 是“懒”的，创建它的时候什么都不会发生**。这一节把这一章最难的地方收成三件事。每一件先用快餐店打比方，再对着代码看一遍。想亲手跑一遍，做法在本节最后“亲眼看”那一段。

> **💡 生活比喻**
> 还用这一章开头快餐店的比方。这一节往店里添一个人：后厨的厨师。第 13 章说过，厨师就是线程。
>
> 你调用一个 `async fn`，是写一张取餐小票。小票上写着要哪道菜。这时后厨还不知道有这一单，一步都不会做。把小票交给服务台，后厨才会做。服务台拿着小票走进后厨，递给厨师。厨师照着小票做。做到“要等一会儿”的那一步，比如等锅里的水烧开，他不会站在那儿干等。他照小票上的说明给锅定一个铃。再在小票上记一笔“做到第几步了”，把小票交回服务台。服务台手里还有别的小票，就递给他下一张。铃一响，服务台把那张小票递回来，他从记下的那一步接着做。
>
> 对应到程序里：
> - 取餐小票是 Future。写小票，是调用 `async fn`。
> - 服务台是运行时，tokio 就是一个运行时。它把小票递给厨师，是轮询。
> - 厨师是线程。他照着小票做，是运行 `async fn` 的函数体。
> - 锅上的铃是 Waker。铃一响，服务台才知道这张小票可以往下做了。
> - 小票上记的“做到第几步了”，是 Future 自己记着的进度。
> - 锅要等，厨师不等，先去做服务台递来的下一张小票。这是把线程让给别的任务。

从比方里能带走三件事：

1. **调用 `async fn`，只是写一张小票。** 函数体一步都不会跑。前面 `wait_and_tell` 的例子就是这件事：`let future = wait_and_tell();` 这一行跑完，函数体一步都没动。
2. **小票得有人来催。** 催它的人是运行时。Rust 的标准库不带运行时，所以要自己请一个，tokio 就是一个。`#[tokio::main]` 做的第一件事，就是启动 tokio 这个服务台。
3. **等的时候，厨师不等。** 无论是 `.await` 还是 `tokio::join!`，停下来的只是写着它的那个函数。线程没有停，它转身去推进别的 Future。

把小票交给服务台，这一章里有三种写法：

- `.await`：交出去，这个函数停下来等它好。这一章前面的例子都是这样。
- `tokio::join!`：几张小票一起交出去，这个函数停下来等它们都好。前面“让几件事同时跑”那一节用过。
- `tokio::spawn`：交出去就走，不在这里等。它是下一节的内容。

回头再看这一章开头的话：`await` 是“把小票交给服务台，站在这里等它好”。站着等的是那个函数，不是厨师（线程）。

第 13 章的 `handle.join()` 是另一种等。那是厨师 A 站在原地，等厨师 B 把活干完。厨师 A 这段时间什么都做不了。这叫干等。它和这一章的 `tokio::join!` 名字里都有 join，其实是两回事：

| | 第 13 章的 `handle.join()` | 这一章的 `tokio::join!` |
|---|---|---|
| 等的是什么 | 另一个线程，另一个厨师 | 几张小票，几个 Future |
| 等的时候，线程在做什么 | 站着干等 | 转身去做别的小票 |
| 怎么认 | 前面有一个点：`handle.join()` | 名字后面带 `!`，它是一个宏 |

空口说“厨师不等”不好信。下面用代码亲眼看一次。这一节的演示用 `tokio::join!` 交小票：

```rust
// Rust —— 每到一个 .await，厨师就转身去管下一张小票
use std::time::Duration;
use tokio::time::sleep;
async fn cook(dish: &str, millis: u64) {
    println!("{dish}: start");
    sleep(Duration::from_millis(millis)).await;    // 要等一会儿：厨师转身去管下一张小票
    println!("{dish}: done");
}
#[tokio::main]
async fn main() {
    tokio::join!(cook("A", 100), cook("B", 150));
}
```

`cook` 是“做菜”。`dish` 是菜名。`millis` 是要等多少毫秒。`start` 是“开始”，`done` 是“做好了”。上面这段 Rust 代码做的事，逐行看。行号把第一行注释算在里面，你没抄注释的话，行号各减 1：

- 第 2、3 行用 `use` 请来两样东西。`Duration` 是“一段时间”。`sleep` 是 tokio 里的“睡”。第 13 章说过，`use` 的意思是“请进来”。
- 第 4 行到第 8 行是 `async fn cook`。参数 `dish: &str` 是借来的文字，第 3 章讲过。第 5 行打印“开始”，第 7 行打印“做好了”。
- 第 6 行是等一会儿。`.await` 就是可以停下来的那个点。
- 第 9 行的 `#[tokio::main]` 是第 12.1 章讲过的属性宏。它启动 tokio 这个服务台，再把 `main` 的函数体交给它。
- 第 11 行的 `tokio::join!(…)` 把两张小票一起交给服务台，等两张都好。前面“让几件事同时跑”那一节讲过它。
- 第 12 行，`main` 做完，程序结束。

运行它，屏幕上出现四行：

```text
A: start
B: start
A: done
B: done
```

前两行马上出现，几乎连在一起。大约 0.1 秒后出现第三行，再过 0.05 秒出现第四行。从这几步能看出两件事：

- **厨师没有干等。** `B: start` 排在 `A: done` 前面。厨师在 A 等的那 0.1 秒里，转身去做了 B 的第一步。
- **谁先做好，是时间定的。** A 等 100 毫秒，B 等 150 毫秒，所以 A 先。两样东西恰好同一时刻都好了，谁先谁后没有保证。

再把 `tokio::join!` 那一行，也就是第 11 行，换成两行，挨个 `.await`：

```rust,ignore
    cook("A", 100).await;
    cook("B", 150).await;
```

这次打印 `A: start`、`A: done`、`B: start`、`B: done`。B 要等 A 整个做完才开始。`main` 先只交了 A 这一张小票，就停下来等。厨师手头没有别的小票，只好歇着。想让 B 在 A 等的时候就开始，就得像 `join!` 那样，把两张小票一起交出去。

后厨里其实可能同时有好几个厨师，tokio 按电脑的情况安排。这一节只看一位厨师怎样在两张小票之间转身。厨师再多，每一位都是这样做的。

**亲眼看：厨师不等一张小票，先去做下一张。** 这一段代码要用 tokio，下面把它请进 `hello` 项目。

**第一步：把 tokio 请进 `hello` 项目。**
- 在 `hello` 项目里做。提示符的最后要是 `hello`，不是的话先 `cd hello`。`hello` 文件夹找不到了？照第 13 章“亲眼看两个厨师同时干活”的第一步打开终端。
- `cargo add` 是第 8.1 章讲过的命令。它把一个 crate 写进 `Cargo.toml`。在 `hello` 文件夹里运行：

```bash
$ cargo add tokio --features full
      Adding tokio v1.55.0 to dependencies
```

屏幕上有好几行英文，找到 `Adding tokio v1.55.0 to dependencies` 这一行就对了。版本号可能和书上不同。再用编辑器打开 `Cargo.toml`。它在 `hello` 文件夹里，和 `src` 并排。`[dependencies]` 下面多了一行 `tokio = { version = "1.55.0", features = ["full"] }`。`--features full` 的意思是“把 tokio 的附加功能全打开”。不加它，这一章用的 `sleep` 就找不到。

**第二步：切英文输入法，换 `src/main.rs`。**
- 先切到英文输入法。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。中文输入法打出来的括号、引号、分号，电脑不认。
- 用编辑器打开 `hello` 项目里的 `src/main.rs`。把里面的内容整个换成上面“每到一个 .await”那段代码。第一行注释可以不打。
- 换完按 Ctrl+S 保存。

**第三步：运行。**
- 在 `hello` 文件夹里运行 `cargo run`。第一次运行要先把 tokio 整个编译一遍，比平时慢，耐心等一会儿。
- 然后出现上面那四行。
- 再照前面说的，把 `tokio::join!` 那一行换成两行，运行一次，看顺序变了没有。

这一章后面要试的 Rust 例子，都是换进这个 `src/main.rs` 来试的。都试完以后，把它改回原来那一行 `println!("Hello, world!");`。`Cargo.toml` 里的 tokio 留着不要紧。想删掉它，运行 `cargo remove tokio`。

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

### 进阶：很多任务：都交出去，再挨个收结果

上一节的例子只交了一件事给服务台。事情一多，JavaScript 里的习惯写法是这样的。先调用几个 `async` 函数，一个都不 `await`。交回来的 Promise 先放进一个数组，稍后再一起收结果。

```js
// JavaScript —— 不 await：async 函数一调用就开始跑；稍后再一起收结果
async function temperature(city, millis) {
  await new Promise((resolve) => setTimeout(resolve, millis));   // 等这么久，假装在查气温
  console.log(`got ${city}`);
  return `${city} ready`;
}
const pending = [temperature("Tokyo", 300), temperature("Paris", 100), temperature("Cairo", 200)];
const results = await Promise.all(pending);   // 等三张凭证都兑现，按数组里的顺序收好
console.log(results);                         // 先打印 got Paris、got Cairo、got Tokyo，再打印这一行
```

上面这段 JavaScript 代码做的事：`temperature`（气温）是一个 `async` 函数。它先等一会儿，假装在查气温。然后打印一行，再把结果拼出来交回去。`got` 是“拿到了”，`ready` 是“好了”。`new Promise(…)` 造一张凭证。`setTimeout(resolve, millis)` 是一个闹钟，`millis` 毫秒后响。闹钟一响，这张凭证就兑现。`millis` 是毫秒数。反引号里嵌 `${…}` 是模板字符串，第 3 章讲过。

第 7 行调用它三次，一次都不 `await`。三个函数却都已经开始了，各自等各自的时间。`pending` 是“等着结果的”，它是一个数组，装着三张凭证。第 8 行的 `Promise.all(pending)` 等三张凭证全部兑现。`results` 是“结果”。它按数组里的顺序装好三句话。所以最后打印的是排好顺序的数组。

Rust 里对应的写法，用的是上一节的 `tokio::spawn`：

```rust
async fn temperature(city: &str, millis: u64) -> String {
    tokio::time::sleep(std::time::Duration::from_millis(millis)).await;
    println!("got {city}");
    format!("{city} ready")
}
#[tokio::main]
async fn main() {
    let tokyo = tokio::spawn(temperature("Tokyo", 300));    // 从这一行起就在跑
    let paris = tokio::spawn(temperature("Paris", 100));
    let cairo = tokio::spawn(temperature("Cairo", 200));
    for handle in [tokyo, paris, cairo] { println!("{}", handle.await.unwrap()); }
}
```

上面这段 Rust 代码做的事，逐行看：

- 第 1 行到第 5 行是 `async fn temperature`。`city` 是城市。它交回一句话。
- 第 2 行是等一会儿。`tokio::time::sleep` 就是前面的 `sleep`，这里把名字写全了。`::` 读作“里面的”：tokio 里面的 time 里面的 sleep。`std::time::Duration` 也是 `Duration` 的全名。这样写省了两行 `use`。
- 第 3 行打印 `got 城市名`。
- 第 4 行交回 `城市名 ready`。它是这个函数的最后一行，没写分号。这是第 4 章讲的“代码能算出一个值”：算出的值就是交回去的。
- 第 6、7 行还是 `#[tokio::main]` 和 `async fn main`。
- 第 8 行到第 10 行，三次 `tokio::spawn`。每次把一张小票交给服务台，它马上开始跑。交回来的句柄存进 `tokyo`（东京）、`paris`（巴黎）、`cairo`（开罗）。
- 第 11 行是 `for` 循环。`[tokyo, paris, cairo]` 把三个句柄排成一个数组，`for handle in …` 一个一个拿出来。`handle.await` 等这一件事的结果。`.unwrap()` 拆开 `Result`。`println!` 把它打印出来。

想亲自试，把这段代码换进 `hello` 的 `src/main.rs`，在 `hello` 文件夹里运行 `cargo run`。屏幕上出现六行：

```text
got Paris
got Cairo
got Tokyo
Tokyo ready
Paris ready
Cairo ready
```

前三行隔一会儿出一行：巴黎 0.1 秒，开罗 0.2 秒，东京 0.3 秒。后三行几乎连在一起，都在东京好了以后。和 JavaScript 那段对得上。从这六行能看出两件事：

- **谁等得短，谁先做好。** 前三行 `got …` 是三个任务自己做好时打印的。巴黎等得最短，所以它先。这个先后是时间差排出来的，机器特别卡的时候可能变。
- **结果按交出去的顺序收。** 后三行 `… ready` 是 `main` 一个一个收到的。你先等东京，再等巴黎，最后开罗，和你交出去的顺序一样。

有两点要留意：

1. **`handle.await` 等的是“收结果”，不是“开始干活”。** 三件事在三次 `tokio::spawn` 那儿就交给了服务台。所以你按东京、巴黎、开罗的顺序挨个等，一共也只花最长的 300 毫秒。它不是三次相加的 600 毫秒。
2. **`handle.await` 交回来的是 `Result`。** 第 13 章的 `join()` 也是这样。任务中途崩溃了，它就是 `Err`，所以这里是 `.unwrap()`。

这里正好能看到这一章开头那条规则的后果。JavaScript 里，没 `await` 的 Promise 放进数组照样在跑。Rust 里要是不用 `tokio::spawn`，结果就变了。把这段代码的第 8 到 11 行换成下面这一行，保存，再运行 `cargo run`：

```rust,ignore
    let pending = vec![temperature("Tokyo", 300), temperature("Paris", 100), temperature("Cairo", 200)];
```

`vec![…]` 把三个 `temperature(…)` 交回来的小票放进一个 `Vec`，交给 `pending` 保管。`pending` 是“等着结果的”。这个 `Vec` 里只是三张没人理的取餐小票。屏幕上一个 `got` 也不会出现。编译器也不会提 Future 的事。它只给一句提醒：`unused variable` 是“变量没被用上”，说的就是 `pending`。这一章后面的“进阶：这一章常见的三个错误”里，错误一会再说到它。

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

### 进阶（选读）：小票上记着什么，丢弃时发生什么

读不懂可以先跳过，不影响后面的章节。

这一章反复说“`.await` 是停下来的地方”。前面“进阶：三件事”那一节的比方里，厨师会在小票上记一笔“做到第几步了”。这一节看看，小票上到底记着什么。再看丢弃一个 Future 的时候，发生了什么。

> **📖 名词解释**（这一节的词）
> - **状态机（state machine）**：小票背面的一页记录。它写着做到第几步、每一步算出了什么。`async fn` 交回来的 Future，就是一个状态机。
> - **丢弃（drop）**：一个东西的主人不要它了，它被销毁。第 7 章讲过，这时它的 `Drop` 会运行。

编译器看到 `async fn`，会悄悄把它改写成一个状态机。状态机是一个新的类型。它里面记着三样东西：

- 函数体停在了哪个位置，也就是第几个 `.await`；
- 停下来等的时候，手里还要留着的变量。比如下面泡茶例子里第 7 行造出的水壶 `_kettle`。第 9 行等烧水时它还归这张小票，小票得一直留着它；
- 此刻正在等的那个 Future。

轮询它的时候，它从上次停下的地方一直跑到下一个 `.await`。结果只有两种。要么到了终点，回答“好了”。要么又要等，回答“还没好”，并约好一有进展就按铃。

这一下能解释这一章的三条规则：

- 调用 `async fn`，只是造出这本记录。所以什么都不发生。
- 丢弃 Future，就是把记录扔掉。所以后面还没跑的步骤再也不跑。
- `join!` 能让几件事“同时”跑，是因为几本记录轮流用同一个厨师。

想亲眼看“丢弃就是取消”，把 `hello` 项目里的 `src/main.rs` 换成下面两段接起来的样子。`main` 里给泡茶定了一个时限：最多等 150 毫秒，到了还没好就不要了。先看第一段。它定义一个水壶，再写一个泡茶的函数：

```rust
// Rust —— 水壶 Kettle 归 make_tea 这个 Future 所有
struct Kettle;
impl Drop for Kettle {
    fn drop(&mut self) { println!("kettle off"); }
}
async fn make_tea() {
    let _kettle = Kettle;                   // 从这一行起，水壶归这个 Future 所有
    println!("water on");
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;   // 烧水要 300 毫秒，时限只有 150 毫秒
    println!("tea ready");                  // 永远不会打印
}
```

`Kettle` 是“水壶”，`make_tea` 是“泡茶”。上面这段 Rust 代码做的事，逐行看。行号把第一行注释算在里面：

- 第 2 行定义一个叫 `Kettle` 的类型。结构体（struct）第 1 章见过：把几项数据打包在一起。这里一样数据都不带，只是一个空壳。
- 第 3 行到第 5 行给 `Kettle` 写 `Drop`。第 7 章讲过：一个值要被丢弃时，Rust 自动替它运行 `drop` 这段代码。这里只做一件事，打印 `kettle off`。意思是“水壶关了”。
- 第 6 行到第 11 行是 `async fn make_tea`，泡茶。
- 第 7 行造一个水壶，交给 `_kettle`。名字开头的下划线是告诉编译器：“这个变量故意不用，别提醒”。从这一行起，水壶归这个 Future 所有。它就是前面说的那种变量：第 9 行等的时候，它还在这张小票上。
- 第 8 行打印 `water on`，意思是“水放上了”。第 9 行是烧水，等 300 毫秒，这是可以停下来的地方。第 10 行打印 `tea ready`，意思是“茶泡好了”。

第二段接在第一段后面。这一段的行号，从它自己的第一行注释数起：

```rust,ignore
// Rust —— 时限一到，make_tea() 当场被丢弃
#[tokio::main]
async fn main() {
    match tokio::time::timeout(std::time::Duration::from_millis(150), make_tea()).await {
        Ok(()) => println!("tea time"),
        Err(_) => println!("gave up"),        // 走的是这一行
    }
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;   // 再等一会儿，也不会有 tea ready
    println!("main ends");
}
```

- 第 4 行到第 7 行是一整句 `match`，要连起来看。`timeout(…)` 把 `make_tea()` 括在自己的括号里，让 150 毫秒和它赛跑。前面“超时和取消”那一节讲过它：跑赢了是 `Ok`，跑输了是 `Err`。
- 第 5 行是 `Ok` 那一支，`tea time` 是“喝茶时间”。这次走不到它。第 6 行是 `Err` 那一支。`gave up` 是“等不及，走了”。
- 第 8 行再等 300 毫秒。第 9 行打印 `main ends`，意思是“main 结束了”。

在 `hello` 文件夹里运行 `cargo run`。它自己会结束，屏幕上出现四行：

```text
water on
kettle off
gave up
main ends
```

泡茶停在第一段第 9 行那个 `.await` 上时，150 毫秒的时限到了。`timeout` 把括号里的 `make_tea()` 丢弃。所以 `tea ready` 永远不会打印。哪怕后面又等了 300 毫秒，也没有它。

再看第二行。水壶归 `make_tea()` 这个 Future 所有。Future 被丢弃时，它拥有的东西跟着被丢弃。第 7 章讲的 `Drop` 照常运行，于是看到 `kettle off`。它为什么排在 `gave up` 前面？分两步看。第一步，`.await` 一拿到结果，括号里的 `make_tea()` 就已经被丢弃了，水壶跟着关掉。第二步，才轮到 `match` 里那一支去打印 `gave up`。

从这几步能带走两条实用的结论：

- **已经做完的部分不会撤销。** 水已经放上了。取消只保证“没跑的那部分不再跑”，不保证“把事情恢复原样”。
- **一定要执行的收尾工作，交给 `Drop`。** 写在 `.await` 后面的代码，可能永远不执行。`Drop` 在 Future 被丢弃时照样会运行。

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

## 进阶：这一章常见的三个错误

这一章的三个错，几乎人人都会遇到一次。第一个编译器只提醒，不拦你，程序照样能跑。后两个编译不过。

看报错的办法第 2 章说过，只看三处：`error:` 那一行是结论；`-->` 那一行是地点；代码下面的箭头指出是哪个位置。编译器还有第二种话。`warning:` 开头的是提醒，英文意思是“警告”。它不是报错，程序照样能跑。

下面三段都是写错的代码，看它错在哪就行。想亲眼看报错，照下面四步做：

1. 先确认 `hello` 里已经有 tokio。做法在前面“进阶：三件事：小票、服务台、厨师”那一节的第一步。没有它，一运行就是 `error[E0433]`，意思是“这里找不到 tokio”。
2. 把要试的那一段换进 `hello` 项目的 `src/main.rs`。在 `hello` 文件夹里运行 `cargo run`。
3. 看完把它换下来，再换下一段。
4. 第一行中文注释可以不打。不打的话，报错里的行号各减 1。

### 错误一：调用了 `async fn`，忘了 `.await`

这是这一章最容易犯的错。这一段编译得过，程序也能跑，可事情没做：

```rust
// Rust —— ⚠️ 调用了 async 函数，忘了 .await：程序能跑，事情没做
async fn send_email(address: &str) {
    println!("sent to {address}");
}

#[tokio::main]
async fn main() {
    send_email("ada@example.com");      // 少写了 .await：小票被随手扔了
    println!("done");
}
```

`send_email` 是“发邮件”，`address` 是地址，`sent to` 是“发到了”，`done` 是“做完了”。运行 `cargo run`，屏幕上只打印一行 `done`。`sent to …` 没有出现：邮件没发，程序也不报错。编译的时候，屏幕上多了一段以 `warning:` 开头的提醒。只留最重要的几行：

```text
warning: unused implementer of `std::future::Future` that must be used
 --> src/main.rs:8:5
  |
8 |     send_email("ada@example.com");
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: futures do nothing unless you `.await` or poll them
```

你屏幕上的第一行写的是 `Future`。书里按编译器附带的一个检查工具的写法，印成 `std::future::Future`。两个是同一样东西。

按三处来看：

- **结论**（第一行）：`unused` 是“没用上”，`must be used` 是“必须被用上”。中间的 `implementer of Future` 是“实现了 Future 的东西”。合起来：你造出来的这个 Future 没有用上。
- **地点**（第二行）：`src/main.rs:8:5`，第 8 行、第 5 个字符。正是 `send_email` 的开头。
- **箭头**（第四、五行）：一排 `^` 指着 `send_email("ada@example.com");` 这一整句。

最后一行以 `= note:` 开头。它是编译器补充的一句，意思是“不 `.await`、不轮询，Future 什么都不做”。这正是这一章开头那条规则。

- **为什么错**：调用 `send_email`，只是写了一张小票。后面没有 `.await`，小票没人理，函数体一步都没跑。编译器看出这张小票被扔了，所以提醒你。
- **怎么改**：在第 8 行的 `send_email("ada@example.com")` 后面加上 `.await`，变成 `send_email("ada@example.com").await;`。改完运行，提醒没有了。先打印 `sent to ada@example.com`，再打印 `done`。

这个例子里的 `send_email` 只是打印一行。真正的程序里，它可能真的在发邮件。忘了 `.await`，邮件就悄悄没发。还有更隐蔽的一种，前面“进阶：很多任务：都交出去，再挨个收结果”那一节讲过。把几张小票放进一个 `Vec`，编译器只说那个变量没用上，不再提 Future 的事。

### 错误二：在普通的 `fn` 里写了 `.await`

`.await` 只能写在 `async fn` 里。最常见的地点是 `main`：写了 `.await`，却忘了把 `main` 写成 `async`。这一段写错了。看它错在哪：

```rust,ignore
// Rust —— ❌ 这段代码编译不过：main 不是 async，里面却有 .await
async fn send_email(address: &str) {
    println!("sent to {address}");
}

fn main() {
    send_email("ada@example.com").await;
}
```

编译器报的错不长，全文是这样的：

```text
error[E0728]: `await` is only allowed inside `async` functions and blocks
 --> src/main.rs:7:35
  |
6 | fn main() {
  | --------- this is not `async`
7 |     send_email("ada@example.com").await;
  |                                   ^^^^^ only allowed inside `async` functions and blocks
```

按三处来看：

- **结论**（第一行）：`await` 只允许写在 `async` 函数和 `async { … }` 块的里面。`is only allowed inside` 是“只允许写在……的里面”。`async { … }` 块这一章没讲，先不用管。
- **地点**（第二行）：`src/main.rs:7:35`，第 7 行、第 35 个字符。正是 `await` 这个词。
- **箭头**：这次有两种记号。最后一行的 `^^^^^` 指着 `.await` 里的 `await` 五个字母。第五行的 `---------` 指着上一行的 `fn main` 这几个字。旁边那句 `this is not async` 是说“这个函数不是 async 的”。

- **为什么错**：`fn main()` 是普通函数，没有写 `async`。普通函数没有“停下来等”这种本事，所以里面不能写 `.await`。不只是 `main`，任何没写 `async` 的 `fn` 里都不能写。
- **怎么改**：把第 6 行改成 `async fn main() {`。改完再运行，编译器换了一句报错。那是错误三。

### 错误三：`main` 写成了 `async`，却忘了 `#[tokio::main]`

错误二改到一半，就到了这一段。它也编译不过：

```rust,ignore
// Rust —— ❌ 这段代码编译不过：async fn main 的上面没有 #[tokio::main]
async fn send_email(address: &str) {
    println!("sent to {address}");
}

async fn main() {
    send_email("ada@example.com").await;
}
```

报错不长，全文是这样的：

```text
error[E0752]: `main` function is not allowed to be `async`
 --> src/main.rs:6:1
  |
6 | async fn main() {
  | ^^^^^^^^^^^^^^^ `main` function is not allowed to be `async`
```

按三处来看：

- **结论**（第一行）：`main` 函数不允许是 `async` 的。`is not allowed to be` 是“不允许是”。
- **地点**（第二行）：`src/main.rs:6:1`，第 6 行、第 1 个字符。正是 `async` 这个词的开头。
- **箭头**：`^^^^^^^^^^^^^^^` 指着 `async fn main()` 这几个字。后面那句还是“`main` 函数不允许是 `async` 的”。

- **为什么错**：Rust 规定，`main` 必须是一个普通函数。总得有一个普通的地方，好在那里启动服务台。第 12.1 章讲过 `#[tokio::main]` 做的事：它把你写的 `async fn main` 整个改写。`async` 这个词去掉。花括号里的内容不动。外面套上“先启动 tokio，再运行这些内容”的代码。改写以后，程序里只有这一个 `main`，而且是普通的。没有它，`async fn main` 就没人来启动。
- **怎么改**：在 `async fn main` 的上一行加上 `#[tokio::main]`。改完的程序，和错误一改完的一模一样。运行 `cargo run`，打印 `sent to ada@example.com` 和 `done`。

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

<details>
<summary><strong>🏋️ 练习：三个菜一起做</strong>（点击展开）</summary>

**挑战**：三个菜都是“做一步，等一会儿，再做一步”。让它们一起做，谁等得短，谁先做好。

1. 还是在 `hello` 项目里做。提示符的最后要是 `hello`，不是的话先 `cd hello`。把 `src/main.rs` 换成下面的骨架。第一行注释和空位后面的中文说明可以不打。不打第一行注释的话，下面说的行号各减 1。把两处 `/*  */` 换成真正的代码。`/*  */` 平时是注释的写法，这里当成留给你的空位：整个删掉，把代码写在那里。

```rust,ignore
// Rust —— 骨架：三个菜一起做
use std::time::Duration;
use tokio::time::sleep;
async fn cook(dish: &str, millis: u64) {
    println!("{dish}: start");
    /* (1) */                       // 等 millis 毫秒再往下做
    println!("{dish}: done");
}
#[tokio::main]
async fn main() {
    /* (2) */                       // 让三个菜一起做，等三个都做完
}
```

2. 先看懂骨架。第 4 行到第 8 行是 `cook`。`dish` 是菜名，`millis` 是要等多少毫秒。第 6 行和第 11 行是两个空位。
3. 提示，分两处：
   - **(1)** 第 6 行写 `sleep(Duration::from_millis(millis)).await;`。前面“进阶：三件事”那一节的 `cook` 里有一模一样的一行，可以去照着抄。
   - **(2)** 想想前面“让几件事同时跑”那一节，是怎样让两个 Future 同时跑的。这里括号里要写三个，用逗号隔开：`cook("soup", 300)`、`cook("rice", 100)`、`cook("tea", 200)`。整句末尾要加一个分号。忘了的话，编译器会报错：`main` 本该什么都不交，这一行却让它交出了一个值。这一行自己写，写完再对照下面的参考答案。
4. 运行 `cargo run`。应该打印六行：先是三行 `start`，再依次是 `rice: done`、`tea: done`、`soup: done`。`soup` 是汤，`rice` 是米饭，`tea` 是茶。
5. 想一想：三个 `start` 都排在所有 `done` 的前面。这说明，soup 等的那 300 毫秒里，厨师在做什么？
6. 再想一想：把第 11 行换成三行，挨个 `.await`。`done` 的顺序会变成什么样？先猜，再试。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 三个菜一起做：谁的时间短，谁先 done
use std::time::Duration;
use tokio::time::sleep;
async fn cook(dish: &str, millis: u64) {
    println!("{dish}: start");
    sleep(Duration::from_millis(millis)).await;
    println!("{dish}: done");
}
#[tokio::main]
async fn main() {
    tokio::join!(cook("soup", 300), cook("rice", 100), cook("tea", 200));
}
```

上面这段 Rust 代码做的事：`cook` 做一步，等 `millis` 毫秒，再做一步。`tokio::join!(…)` 把三张小票一起交给服务台。

第 5 步：厨师没有干等。soup 一停下，他就转身去做 rice 的第一步。rice 一停下，又去做 tea 的第一步。所以三行 `start` 都排在前面。第 6 步：挨个 `.await`，就是一个菜整个做完了，下一个才开始。顺序变成 `soup: start`、`soup: done`、`rice: start`、`rice: done`、`tea: start`、`tea: done`。

**关键要点**：`tokio::join!` 让几张小票轮流用同一个厨师。一个 Future 停在 `.await` 上等的时候，线程去推进别的。挨个 `.await` 就没有这样的轮流，总时间是三次相加。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：给慢任务加超时</strong>（点击展开）</summary>

**挑战**：查两样东西的价格，每一查定一个时限：最多等 100 毫秒。按时回来的，用查到的价格。超时的，价格记成 0。

1. 还是在 `hello` 项目里做。把 `src/main.rs` 换成下面两段接起来的样子。第一段是现成的，照着抄。第二段是骨架，把三处 `/*  */` 换成真正的代码。`/*  */` 当成留给你的空位：整个删掉，把代码写在那里。中文说明可以不打。
2. 第一段是 `fetch_price`，意思是“查价格”。`cents` 是价格，单位是分钱。它等 `millis` 毫秒，再把价格交回来。函数最后一行的 `cents` 没写分号。这是第 4 章讲的“代码能算出一个值”：算出的值就是交回去的。

```rust
use std::time::Duration;
use tokio::time::{sleep, timeout};

async fn fetch_price(cents: u32, millis: u64) -> u32 {
    sleep(Duration::from_millis(millis)).await;
    cents
}
```

3. 第二段是骨架：

```rust,ignore
#[tokio::main]
async fn main() {
    let tea = match /* (1) */ {
        Ok(price) => price,           // 按时回来：用查到的价格
        Err(_) => /* (2) */,          // 超时：价格记成 0
    };
    let rice = /* (3) */;             // 照着上面那一整句 match，查米：价格 48，要等 300 毫秒
    println!("tea: {tea}, rice: {rice}");
}
```

4. 提示，分三处：
   - **(1)** 写 `timeout(Duration::from_millis(100), fetch_price(12, 50)).await`。意思是：给“查茶的价格”定一个 100 毫秒的时限，再等它的结果。茶的价格是 12 分钱，50 毫秒就回来。`timeout` 的写法，前面“超时和取消”那一节见过。
   - **(2)** 超时的时候，价格记成多少？题目里说了。
   - **(3)** 把第 3 行到第 6 行这一整句 `match` 再写一遍。名字换成 `rice`，两个数字换成 48 和 300。时限不变，还是 100 毫秒。第 7 行空位后面已经有一个分号，所以只抄到 `}` 为止，不要再写分号。
5. 运行 `cargo run`。应该打印 `tea: 12, rice: 0`。`tea` 是茶，`rice` 是米，`price` 是价格。
6. 想一想：茶等了 50 毫秒。米本来要等 300 毫秒。程序一共等了多久，是 350 毫秒还是 150 毫秒？为什么？

<details>
<summary>🔑 参考答案</summary>

第一段不变。第二段填好是这样：

```rust,ignore
#[tokio::main]
async fn main() {
    let tea = match timeout(Duration::from_millis(100), fetch_price(12, 50)).await {
        Ok(price) => price,
        Err(_) => 0,
    };
    let rice = match timeout(Duration::from_millis(100), fetch_price(48, 300)).await {
        Ok(price) => price,
        Err(_) => 0,
    };
    println!("tea: {tea}, rice: {rice}");    // tea: 12, rice: 0
}
```

上面这段 Rust 代码做的事：茶那一次 50 毫秒就回来了。它走进 `Ok` 那一支，`tea` 是 12。米那一次等到 100 毫秒，时限到了，走进 `Err` 那一支，`rice` 是 0。第 6 步的答案是 150 毫秒：50 加 100。米那一次查到 100 毫秒就被取消了，剩下的 200 毫秒没有等。

**关键要点**：`timeout` 到点以后，把里面的 Future 丢弃。被取消的那一次查询不再占时间。所以两次查询一共是 50 毫秒加 100 毫秒的时限，不是 50 毫秒加 300 毫秒。

</details>
</details>

***
