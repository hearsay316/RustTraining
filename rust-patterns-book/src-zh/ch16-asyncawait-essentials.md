# 16. Async/Await 基础 🔴

> **你将学到：**
> - Rust 的 `Future` trait 和 Go 的 goroutine、Python 的 `asyncio` 比，根本不同在哪里
> - Tokio 快速入门：怎么派生任务、怎么用 `join!`、怎么配置运行时
> - 写 async 代码常见的坑，以及怎么把这些坑填上
> - 什么时候用 `spawn_blocking`，把阻塞式工作（会把执行器卡住的活）转交出去

这一章讲的是异步。先认识几个词，看不懂没关系，后面还会细讲：

> **📖 名词解释**
> - **异步（async）**：发起一件事之后，不站在原地干等；等它有结果了，再回来处理。
> - **Future**：代表“一件将来才会有结果的事”的东西。可以把它想成一张取餐小票。
> - **运行时 / 执行器（Runtime / Executor）**：负责催单的服务台，不停地推动异步任务往前走。
> - **poll（轮询）**：催单，问一句“好了吗？”
> - **Waker**：取餐呼叫铃。事情有进展时按铃，叫执行器再来问。
> - **状态机（state machine）**：进度记录册，记着这件事做到了第几步、每一步的中间结果是什么。
> - **trait**：能力清单，规定“会做哪些事”。一个类型实现了某个 trait，就说明它会做清单上的事。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。

## 入门三件事：Future、运行时与 `async fn`

先打个比方。

你去快餐店点了一份汉堡，付了钱，店员递给你一张**取餐小票**。注意：这时候汉堡还没开始做，你手里只是一张纸。要真正吃到汉堡，得有服务台拿着这张票不停地催后厨：“好了吗？”——后厨说“还没好”，服务台就先去照看别的票；后厨一按呼叫铃，服务台再回来催。直到后厨说“好了”，你才能取餐。

Rust 的异步就是这么运作的。它和 Go 的 goroutine（Go 语言里的“轻量任务”）、Python 的 `asyncio`（Python 自带的异步工具箱）的做法**根本不同**。入门只要弄懂三个概念：

1. **`Future` 是一个惰性的状态机。** “惰性”就是“懒”。你调用一个 `async fn`（异步函数），它**什么都不会执行**，只是交给你一个 `Future`，相当于那张取餐小票。这张票必须有人来轮询（poll），也就是来“催单”，事情才会往前走。
2. **你需要一个运行时来轮询 future。** 可以选 `tokio`、`async-std` 或 `smol`。Rust 的标准库（Rust 自带、不用另外下载的那个库）只规定了 `Future` 长什么样，却不提供负责催单的运行时——这一块得你自己选。
3. **`async fn` 是一种语法糖（syntactic sugar）。** 它是一种写起来更省事的写法，没有增加新本领。编译器会在背后把它改写成一个“进度记录册”，也就是实现了 `Future` 的状态机。

下面的代码就是这三件事的真面目：先看 `Future` 这张能力清单长什么样，再看一个 `async fn`。

```rust
// Future 只是一个 trait（能力清单）：
// → std::future::Future：Rust 异步的核心抽象（最基础的那份“设计图”）。
//   它是一个惰性状态机：每次 poll，要么回答“还没好”（Pending，未就绪），要么回答“好了，结果是 value”（Ready(value)）。
pub trait Future {
    // → 关联类型 Output：这张小票最后换来的东西是什么类型（Future 完成时产出的值的类型）。
    type Output;
    // → poll 是推动 Future 往前走的唯一方法，每调用一次就是催一次单：“好了吗？”
    //   self: Pin<&mut Self>：被钉住的可变引用。Pin 把 Future 钉在原地，保证“自己引用自己”的类型（自引用类型）不会被挪走。
    //   cx: &mut Context：里面带着 Waker（取餐呼叫铃）。Future 还没好的时候，通过它登记“有动静就按铃”的回调（唤醒回调）。
    //   返回 Poll<T>：Pending（挂起，还没好）或 Ready(T)（完成，结果在这里）。
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}

// async fn 脱糖（把语法糖还原成原来的样子）以后是：
// fn fetch_data(url: &str) -> impl Future<Output = Result<Vec<u8>, Error>>
// → async fn 是语法糖：编译器把函数体改写成一个状态机，
//   它返回 impl Future（意思是：交回某个实现了 Future 的类型，具体是哪种由编译器定），
//   输出类型就是函数声明的返回类型。调用 async fn 不会执行函数体，
//   而是交回一个 Future，要有人 poll 它才会干活。
async fn fetch_data(url: &str) -> Result<Vec<u8>, reqwest::Error> {
    // → .await：一遍遍 poll 右边的 Future，直到它回答“好了”（Ready）；
    //   中间每次它说“还没好”，就把执行权让给运行时，让别人先干活（这叫协作式调度：任务自己主动让出，没人硬抢）。
    //   ? 拆开 Result：成功就取出里面的值，失败就带着错误提前返回。
    let response = reqwest::get(url).await?;  // .await 没好之前会让出
    let bytes = response.bytes().await?;
    Ok(bytes.to_vec())
}
```

最容易搞错的一点：调用 `fetch_data(...)` 并不等于开始下载，你手里只是一张小票。想让它干活，必须有人 poll 它：要写上 `.await`，或者用 spawn 把它交给运行时。

> **📖 名词解释**
> - **脱糖（desugar）**：把语法糖还原成编译器真正生成的代码。
> - **关联类型（associated type）**：写在 trait 里、留给实现者去填的“占位类型”。`Future` 用 `Output` 说明“小票最后换来的东西是什么类型”。
> - **`Pin`**：把东西钉在原地，不许它搬家。
> - **协作式调度（cooperative scheduling）**：任务在“自己要等”的时候主动让出，让别人先干活。
> - **`reqwest`**：一个让程序通过网络下载东西的库。

### Tokio 快速入门

`tokio` 是 Rust 里用得最多的异步运行时。要用它，先得在 `Cargo.toml` 里登记：

```toml
# Cargo.toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

> **📖 名词解释**
> - **Cargo**：Rust 的管家工具，帮你下载依赖、编译、跑测试。
> - **crate**：一个“包”，也就是一整个程序或者一个库。
> - **`Cargo.toml`**：Cargo 看的配置清单。`[dependencies]` 下面列的是**依赖（dependency）**：你的程序要用到的、别人写好的 crate。

这份清单只写了一行：`version = "1"` 的意思是“用 1 版的 tokio”；`features = ["full"]` 的意思是“把 tokio 的功能都打开”。

接着看一个最小的 Tokio 程序：派生两个任务，再一起等结果。

> **💡 生活比喻**
> 你在快餐店点了两份吃的，把两张小票一起交到服务台（两次 `task::spawn`），然后站在出餐口同时等这两张（`join!`）。两张票各等各的，谁也不排在谁后面。等两张都好了，服务台把两份结果一起交给你，按点单的顺序放好（一个元组）。

```rust,ignore
// → tokio::time::{sleep, Duration}：从 tokio 的“时间工具箱”里拿出两样东西。
//   sleep(dur) 交回一个 Future，要等 dur 这么久它才“好了”（异步休眠：等的时候不占着线程）。
//   Duration 就是 std::time::Duration，表示“一段时间”（比如 100 毫秒）。
use tokio::time::{sleep, Duration};
// → tokio::task：tokio 里管任务的工具箱，里面有 spawn 这些管任务的 API（现成的函数）。
use tokio::task;

// → #[tokio::main]：属性宏（盖在函数上的一枚“印章”）。它把 async fn main 展开成普通的（同步的）main，
//   里面替你建好 Tokio 运行时，再用 block_on 去跑异步的 main。这是 async 程序的入口约定。
#[tokio::main]
async fn main() {
    // 派生并发任务（spawn；任务有点像轻量级的线程）：
    // → task::spawn(future)：把 future 交给运行时，让它并发执行；
    //   交回一个 JoinHandle<T>（T 是 future 的输出类型），相当于“取结果的凭证”。
    //   任务马上开始被调度，不用你手动 poll。
    let handle_a = task::spawn(async {
        sleep(Duration::from_millis(100)).await;
        "task A done"
    });

    let handle_b = task::spawn(async {
        sleep(Duration::from_millis(50)).await;
        "task B done"
    });

    // 同时 .await 它们 —— 它们是并发运行的，不是一前一后：
    // → tokio::join!(f1, f2)：同时催几张小票（并发 poll 多个 future），等它们全部好了才往下走。
    //   交回一个元组 (F1::Output, F2::Output)，按原来的顺序放好各自的结果。
    //   和“一个 await 完了再 await 下一个”不同：join! 不会被其中一个卡住，另一个跟着干等。
    let (a, b) = tokio::join!(handle_a, handle_b);
    // → 对 JoinHandle 用 .await，得到的是 Result<T, JoinError>；
    //   unwrap() 把它拆开：成功就取出结果；任务要是 panic 了，这里就是 Err。
    println!("{}, {}", a.unwrap(), b.unwrap());
}
```

> **📖 名词解释**
> - **派生（spawn）**：把一个 future 交给运行时，让运行时负责催它。派出去的就是一个任务（task），有点像一个轻量级的线程。
> - **并发（concurrency）**：几件事交替往前推进，看起来像同时在做。
> - **属性宏（attribute macro）**：宏的一种。宏（macro）是会写代码的代码，像印章：编译之前替你盖出一模一样的一段代码。属性宏盖在某段代码上面，写成 `#[...]` 的样子。`#[tokio::main]` 就是一个属性宏。
> - **`block_on`**：堵在这里一直催同一个 future，直到催出结果为止。
> - **`JoinHandle<T>`**：`spawn` 交回的“取结果凭证”，本身也是一个 Future。对它 `.await`，成功就拿到结果；任务要是 panic 了（运行时出了没法处理的错，报错停下），拿到的就是 `Err(JoinError)`。
> - **元组（tuple）**：把几个值按固定顺序打包成的一个值，比如 `(a, b)`。

### Async 常见陷阱（容易踩的坑）

下面这张表是写 async 代码最容易踩的五个坑。有不认识的词没关系，表后面有小词典：

| 陷阱 | 原因 | 修复 |
|---------|---------------|-----|
| 在 async 里阻塞 | `std::thread::sleep` 这种同步等待，或者 CPU 密集的计算活，会把执行器卡住 | 改用 `tokio::task::spawn_blocking` 或 `rayon` |
| `Send` 约束报错 | 跨过 `.await` 还拿在手里的东西属于 `!Send` 类型（比如 `Rc`、`MutexGuard`），整个 Future 也跟着变成 `!Send` | 改一改代码，在 `.await` 之前把不能 `Send` 的值扔掉 |
| Future 没人轮询 | 调用了 `async fn`，却没有 `.await`，也没有 spawn——什么都不会发生 | 调用 `async fn` 拿到的 future，一定要 `.await` 它，或者用 `tokio::spawn` 派出去 |
| 跨 `.await` 拿着 `MutexGuard` | `std::sync::MutexGuard` 是 `!Send`；而 async 任务可能换到另一条线程上继续跑 | 改用 `tokio::sync::Mutex`，或者在 `.await` 之前把守卫扔掉 |
| 意外地变成顺序执行 | `let a = foo().await; let b = bar().await;` 是一个做完才做下一个 | 想并发，就用 `tokio::join!` 或 `tokio::spawn` |

> **📖 名词解释**
> - **阻塞（blocking）**：站在原地干等，把整条流水线（线程）占住，谁也别想用它。
> - **CPU 密集**：大部分时间在自己埋头计算的活，比如压缩文件、加密。
> - **`Send` / `!Send`**：`Send` 是一张能力清单（trait），意思是“这种值可以放心地搬到别的线程去”。`!Send` 就是“没有这个能力”。
> - **`Rc`**：几个人共用一件东西时用的收纳盒，上面记着“现在有几人在用”。它只能在同一个线程里用，所以是 `!Send`（下文细讲）。
> - **`MutexGuard`（守卫）**：拿锁时的“钥匙凭证”。手里拿着它，锁就在你手上；把它扔掉，锁自动解开。
> - **`rayon`**：一个帮你把计算活分给多个线程去做的库（crate）。

先看第一个坑。同样是“等一会儿”，`tokio::time::sleep` 是松开线程去等，`std::thread::sleep` 是把线程卡死去等。下面的代码先写错的做法，再写对的做法。

> **💡 生活比喻**
> 把执行器的线程想成服务台的服务员，人手有限。每个服务员手里攥着一沓小票，轮流照看：这张要等，就先放一放，去看下一张。
>
> `std::thread::sleep` 却让服务员原地罚站 5 秒，手里那一沓小票全都没人管——这就是“阻塞执行器”。
>
> 对的做法（`spawn_blocking`）：把这件只能干等的活交给后屋的专人去守着，服务员只留个心“等后屋回话”，手里其他小票照看不误。
>
> 对应到程序里：服务员是执行器的线程；后屋的专人是阻塞线程池；“等后屋回话”的凭条是 `spawn_blocking` 交回的 `JoinHandle`，对它 `.await` 就能取回结果。

```rust
// ❌ 这样写会阻塞 async 执行器：
async fn bad() {
    // → std::thread::sleep：同步地卡住当前这条 OS 线程！
    //   在 async 函数里调用它，执行器的这条线程就被冻住了，这条线程上的其他任务全都跟着停住不动。
    std::thread::sleep(std::time::Duration::from_secs(5)); // 把整条线程都卡住了！
}

// ✅ 把“会卡住的活”卸载到别处去做：
async fn good() {
    // → tokio::task::spawn_blocking：把一个同步闭包交给**专门的阻塞线程池**去执行，
    //   不占用 async 执行器的线程。它交回 JoinHandle<T>，用 .await 就能取回结果。
    //   适合这几类活：CPU 密集的计算、同步 I/O、调用会阻塞的 C 库等。
    tokio::task::spawn_blocking(|| {
        std::thread::sleep(std::time::Duration::from_secs(5)); // 这次是在阻塞线程池上卡着，不占执行器的线程
    }).await.unwrap();
}
```

> **📖 名词解释**
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。代码里 `|| { ... }` 这种写法就是闭包。
> - **线程池（thread pool）**：一群随时待命、可以同时干活的“工人”，有活就派给他们。
> - **I/O**：程序和外面打交道，比如读写文件、收发网络数据。**同步 I/O** 是其中“站在原地干等”的那种做法。

> **全面的 async 覆盖**：关于 `Stream`、`select!`、取消安全性、结构化并发和 `tower` 中间件，请参阅我们专门的 **Async Rust 训练**指南。这一节只讲读懂和写出基本 async 代码所需要的内容。

> **📖 名词解释**
> - **迭代器（iterator）**：一条传送带，每次吐出一个元素，直到没有为止。
> - **`Stream`**：异步版的迭代器。值不是一口气全给你，而是将来一个一个地到。
> - **`select!`**：一个宏，同时等着几个 future，谁先好了就先处理谁（下一节有表）。
> - **取消安全性（cancel safety）**：一件异步的事做到一半被取消时，会不会留下“做了一半”的烂摊子。
> - **结构化并发（structured concurrency）**：派出去的任务有明确的归属：属于派生它们的那段代码，离开这段代码之前必须全部收尾。
> - **中间件（middleware）**：夹在“收请求”和“干活”之间的一层处理，比如加超时、重试。`tower` 是提供这类零件的一个库（crate）。

### 派生任务（spawn）与结构化并发

Tokio 的 `spawn` 会创建一个新的异步任务。它很像 `thread::spawn`（开一条新线程），但轻量得多：

> **💡 生活比喻**
> `thread::spawn` 像为一张订单专门再雇一个工人：人手是多了一个，但招人、养人都要花钱。Tokio 的 `spawn` 只是多打一张小票，夹到服务台的票夹上：工人还是原来那几位，却会轮流照看每一张票。所以说它“轻量得多”。
>
> 对应到程序里：小票是任务；工人是线程；服务台替你照看小票，就是运行时负责调度任务。

```rust,ignore
use tokio::task;
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() {
    // 派生（spawn）三个并发任务
    // → 三个 task::spawn 都马上交回一个 JoinHandle；这三个任务由运行时并发调度（一起往前推进）。
    let h1 = task::spawn(async {
        sleep(Duration::from_millis(200)).await;
        "fetched user profile"
    });

    let h2 = task::spawn(async {
        sleep(Duration::from_millis(100)).await;
        "fetched order history"
    });

    let h3 = task::spawn(async {
        sleep(Duration::from_millis(150)).await;
        "fetched recommendations"
    });

    // 一起等这三个都做完（不是一前一后！）
    // → tokio::join!(h1, h2, h3)：三个 handle 同时被 poll，
    //   交回一个三元组（三个值打包成的元组）；总共花的时间大约等于最慢的那个任务（200ms），而不是三个加起来（450ms）。
    let (r1, r2, r3) = tokio::join!(h1, h2, h3);
    println!("{}", r1.unwrap());
    println!("{}", r2.unwrap());
    println!("{}", r3.unwrap());
}
```

注意：“轻量”不等于“自动一起等”。三个任务是同时等还是一前一后，取决于你怎么等它们：用 `join!` 才是同时催三张小票。

**`join!`、`try_join!`、`select!` 三个宏放在一起比：**

| 宏 | 行为 | 什么时候用 |
|-------|----------|----------|
| `join!` | 等所有 future 都完成 | 所有任务都必须完成 |
| `try_join!` | 等所有，但一遇到第一个 `Err` 就短路 | 任务返回 `Result` |
| `select!` | 第一个完成的 future 到了就返回 | 做超时、取消 |

> **📖 名词解释**
> - **短路（short-circuit）**：一看到错误就立刻返回这个错误，不再等剩下的。
> - **`Result`**：一次操作的成功（`Ok`）或失败（`Err`）。

表里说 `select!` 常用在超时和取消上。先看超时怎么写：`tokio::time::timeout` 能给任何一个 future 套上期限。

> **💡 生活比喻**
> 取餐时定个闹钟（`timeout`）：5 秒之内后厨做好了，就把汉堡端走，结果是 `Ok`；5 秒到了还没好，就不要这份了，结果是 `Err(Elapsed)`，小票也当场撕掉（里面的 future 被 drop，等于取消）。

```rust,ignore
// → tokio::time::timeout：给一个 future 套上一层“截止时间”。
//   签名：fn timeout<T>(dur, future: T) -> Timeout<T>。
//   它的 Output = Result<T::Output, Elapsed>。
use tokio::time::{timeout, Duration};

async fn fetch_with_timeout() -> Result<String, Box<dyn std::error::Error>> {
    // → timeout(dur, future).await：
    //   如果 future 在 dur 之内做完了，交回 Ok(future 的结果)；
    //   如果超时了，交回 Err(Elapsed)，而且里面的 future 会被 drop（等于取消）。
    let result = timeout(Duration::from_secs(5), async {
        // 假装这是一次很慢的网络调用
        tokio::time::sleep(Duration::from_millis(100)).await;
        // → Ok::<_, E>(val)：把错误类型 E 明明白白写出来（代码里写的是 Box<dyn std::error::Error>），
        //   方便外层用 ? 把错误统一成同一种类型。
        Ok::<_, Box<dyn std::error::Error>>("data".to_string())
    }).await??; // 第一个 ? 拆开 Elapsed 这一层，第二个 ? 拆开里面的 Result

    Ok(result)
}
```

这段代码里有两个 `?` 连在一起，是因为这里套了两层 `Result`：外层问的是“超时了没”，内层问的是“里面那件事成功没”。一个 `?` 拆一层。

> **📖 名词解释**
> - **签名（signature）**：函数的“名片”，写明函数收进什么、交回什么。
> - **`Timeout<T>`**：`timeout` 交回的东西，也是一个 Future。完成时给出 `Result<T::Output, Elapsed>`。
> - **`Elapsed`**：“时间到了”这个错误。
> - **`Box<dyn std::error::Error>`**：装在盒子里的“随便哪一种错误”。各种不同的错误都能装进去，函数的返回类型就能统一写成这一种。

### `Send` 约束：为什么 Future 必须是 `Send`

用 `tokio::spawn` 派出去的任务，可能先在一条 OS 线程（操作系统直接管理的线程）上跑一阵；等它停在 `.await` 那里歇了一会儿、再醒过来继续跑的时候，却可能已经换到了另一条线程上。既然任务会被交到别的工人手里，它身上带着的所有东西都必须能安全地搬过去。“能安全地搬到别的线程去”正是 `Send` 这张能力清单的意思。所以，**spawn 出去的 future 必须是 `Send`**。

> **💡 生活比喻**
> 工人甲做一张订单，做到一半要去仓库等料（`.await`）。这张订单被放回公告板；料到了，可能由工人乙接手接着做。所以订单上夹着的东西，必须是谁都能接手的。
>
> 假如订单上夹着一把“只许甲用的钥匙”（`!Send` 的东西，比如 `Rc`），这单就没办法换人——编译器直接报错，不让你把它派出去。
>
> 对应到程序里：工人是 OS 线程；订单连同上面夹着的东西，是 future（状态机里存着的局部变量）；“只许甲用的钥匙”是 `!Send` 类型。

下面就是最常见的陷阱，以及两种修法：

```rust,ignore
// → std::rc::Rc：几个人共用一件东西的“计数收纳盒”。它的引用计数不是原子的（数人数时不防着别的线程同时来改），
//   所以**不是** Send（不能搬到别的线程去）。
use std::rc::Rc;

async fn not_send() {
    // → Rc::new(42) 是 !Send。跨过 .await 还一直拿着 rc，会让整个 Future 都变成 !Send。
    let rc = Rc::new(42); // Rc 是 !Send
    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    println!("{}", rc); // rc 被跨 .await 拿着 —— 这个 future 是 !Send
}

// 修复 1：在 .await 之前把它扔掉
async fn fixed_drop() {
    let data = {
        let rc = Rc::new(42);
        *rc // 把里面的值拷贝出来（得到一个普通的数字）
    }; // rc 在这里就被扔掉了（局部作用域一结束，drop）
    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    // → data 是 i32，i32 是 Send，所以这个 Future 是 Send，可以被 tokio::spawn 派出去。
    println!("{}", data); // 这只是一个 i32，是 Send
}

// 修复 2：用 Arc 代替 Rc
async fn fixed_arc() {
    // → std::sync::Arc：引用计数是原子的，所以**是** Send + Sync（前提是 T: Send+Sync），
    //   可以跨线程共享所有权（几个人共同当主人），是 Rc 的线程安全版本。
    let arc = std::sync::Arc::new(42); // Arc 是 Send
    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    println!("{}", arc); // ✅ 这个 Future 是 Send
}
```

> **📖 名词解释**
> - **引用计数（reference counting）**：收纳盒上记着“现在有几个人在用”。多一个人用就加一，走一个人就减一，减到 0 时，最后一个走的人负责关灯（把东西清理掉）。
> - **原子（atomic）**：一个动作一步做完，中间别的线程插不进来。
> - **`Arc`**：和 `Rc` 一样，是几个人共用一件东西的收纳盒。区别是它数人数的方式是原子的，可以跨线程共用，是 `Rc` 的线程安全版本。
> - **`Sync`**：另一张能力清单，意思是“这种值可以放心地让几个线程同时借用”。
> - **作用域（scope）**：一对花括号围起来的范围。在这里面创建的变量，走到右花括号时就被扔掉（drop）。

> **全面的 async 覆盖**：`Stream`、`select!`、取消安全性、结构化并发和 `tower` 中间件这些内容，都在我们专门的 **Async Rust 训练**指南里。这一节只讲读懂和写出基本 async 代码所需要的内容。

> **另请参阅：** 想了解同步通道，看 [第 5 章 — 通道](ch05-channels-and-message-passing.md)；想了解 OS 线程和 async 任务的关系，看 [第 6 章 — 并发](ch06-concurrency-vs-parallelism-vs-threads.md)。

> **关键要点 — Async**
> - `async fn` 交回的是一个惰性的 `Future`：在你 `.await` 它或者 spawn 它之前，什么都不会运行
> - 在 async 代码里遇到 CPU 密集或者会阻塞的活，用 `tokio::task::spawn_blocking` 去做
> - 不要跨 `.await` 一直拿着 `std::sync::MutexGuard`——改用 `tokio::sync::Mutex`
> - spawn 出去的 Future 必须是 `Send`：在 `.await` 之前就把 `!Send` 类型的值扔掉

---

### 练习：带超时的并发抓取器 ★★（约 25 分钟）

这一次轮到你动手。要写一个 async 函数 `fetch_all`（意思是“全部抓取”），要求如下：

- 它用 `tokio::spawn` 派生三个任务；
- 每个任务里用 `tokio::time::sleep` 睡一会儿，假装自己在等网络回数据（模拟网络调用）；
- 用 `tokio::try_join!` 把三个任务接起来，再整体包进 `tokio::time::timeout(Duration::from_secs(5), ...)` 里，也就是给整件事限定 5 秒；
- 函数返回 `Result<Vec<String>, ...>`：要么成功拿到一串字符串（`Vec<String>`），要么失败。只要有任何一个任务失败，或者截止时间到了，就返回错误。

先自己试着写，写不出来再展开下面的解答。

<details>
<summary>🔑 解答</summary>

```rust,ignore
// → 从 tokio 的“时间工具箱”里拿出三样东西：sleep（异步休眠）、timeout（截止时间）、Duration（一段时间）。
use tokio::time::{sleep, timeout, Duration};

// → async fn：异步函数。调用它只会交回一个 Future，要 .await 才会真正执行。
//   它返回 Result<String, String>，用成功或失败来模拟一次网络调用的结果。
// → 参数：name 是任务的名字，delay_ms 是要“假装等”多少毫秒。
async fn fake_fetch(name: &'static str, delay_ms: u64) -> Result<String, String> {
    sleep(Duration::from_millis(delay_ms)).await;
    // → format! 宏：把文字拼成一个字符串。
    Ok(format!("{name}: OK"))
}

async fn fetch_all() -> Result<Vec<String>, Box<dyn std::error::Error>> {
    // → deadline：整件事的限期，5 秒。
    let deadline = Duration::from_secs(5);

    // → timeout(deadline, future)：如果里面的 future 超过了期限，就返回 Err(Elapsed)。
    let (a, b, c) = timeout(deadline, async {
        // → tokio::spawn：派生并发任务，交回 JoinHandle<Result<String,String>>。
        let h1 = tokio::spawn(fake_fetch("svc-a", 100));
        let h2 = tokio::spawn(fake_fetch("svc-b", 200));
        let h3 = tokio::spawn(fake_fetch("svc-c", 150));
        // → tokio::try_join!：并发等待几个结果为 Result 的 future，
        //   任何一个返回 Err，就立刻短路，把这个错误返回（区别于 join! 总是等全部完成）。
        tokio::try_join!(h1, h2, h3)
    })
    // → 第一个 ? 拆开 timeout 那一层的 Elapsed；第二个 ? 拆开 try_join! 的错误。
    .await??;

    // → a?, b?, c?：先拆开 JoinHandle 的 Result（任务 panic 时是 Err），
    //   再拆开里面 fake_fetch 的 Result —— 注意，这里是拆了两层。
    Ok(vec![a?, b?, c?])
}

#[tokio::main]
async fn main() {
    // → fetch_all().await 交回 Result；示例里直接用 unwrap()，意思是“断定它一定成功，不成功就报错”。
    let results = fetch_all().await.unwrap();
    for r in &results {
        println!("{r}");
    }
}
```

</details>

***
