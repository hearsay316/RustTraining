## 异步编程：C# 的 Task 和 Rust 的 Future 有什么不同 {#async-programming-c-task-vs-rust-future}

> **你将学到什么：** Rust 的 `Future` 是“懒”的，C# 的 `Task` 是“急”的，两者有什么不同；执行器模型（用的是 tokio）；
> 取消任务的办法：Rust 用 `Drop` 加上 `select!`，C# 用 `CancellationToken`；还有同时发多个请求的真实写法。
>
> **难度：** 🔴 高级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **异步（async）**：发起一件事之后不站在原地干等，等它有结果了再回来处理。`async` 和 `await` 是写这种代码时用到的两个关键字。
> - **`Task`（C# 的任务）**：C# 里代表“一件将来会有结果的事”的东西。
> - **`Future`（取餐小票）**：Rust 里代表“一件将来才会有结果的事”的票。`Future` 同时也是一张能力清单（trait）的名字：所有异步的东西，都得会做这张清单上的事。
> - **执行器 / 运行时（Executor / Runtime）**：负责催单的服务台：不停地推动异步任务往前走。
> - **轮询（poll）**：催单，问一句“好了吗？”。执行器就是这样一下一下推着 Future 往前走的。
> - **懒和急（lazy / eager）**：说的是一件事“什么时候开始做”。懒，是不催不动；急，是一造出来就自己开干。
> - **取消（cancellation）**：一件异步的事做到一半，让它停下来。超时（timeout）是最常见的一种情况：等过了说好的时间还没好，就不再等，把这件事取消掉。

写 C# 的人对 `async`/`await` 再熟悉不过了。Rust 也用这两个关键字，可它们背后的执行模型（也就是代码怎样跑起来）和 C# 有根本的不同。

### 执行器模型：谁来推动异步任务

先打个比方。

> **💡 生活比喻**
> 还是快餐店。
>
> C# 像一家开在商场里的连锁快餐店：店一开门，商场就给它配好了服务台和一队店员。你把取餐小票往那儿一放，自然有人来催单。
>
> Rust 的语言本身只给你一样东西：一张《取餐小票规格》，规定小票得长什么样（就是 `Future` trait）。服务台不随店赠送，得你自己挑一家。最常用的那家叫 tokio。没有服务台，小票放在那儿没人催，永远换不来吃的。
>
> 对应到程序里：服务台和店员是执行器，也叫运行时；tokio 是你选的那一家；小票是 Future。

先看 C#：

```csharp
// C# —— 运行时自带一个线程池和一个任务调度器
// async/await 开箱即用，不用你操心
public async Task<string> FetchDataAsync(string url)
{
    using var client = new HttpClient();
    return await client.GetStringAsync(url);  // 由 .NET 的线程池来安排执行
}
// 线程池、任务调度和同步上下文，全都由 .NET 管理
```

再看 Rust：

```rust
// Rust —— 没有内置的异步运行时。执行器由你自己选。
// 最流行的是 tokio。
async fn fetch_data(url: &str) -> Result<String, reqwest::Error> {
    let body = reqwest::get(url).await?.text().await?;
    Ok(body)
}

// 必须先有一个运行时，才能执行异步代码：
#[tokio::main]  // 这个宏负责把 tokio 运行时搭起来
async fn main() {
    let data = fetch_data("https://example.com").await.unwrap();
    println!("{}", &data[..100]);
}
```

一句话记住：C# 的服务台是自带的，Rust 的服务台要自己选。

> **📖 名词解释**
> - **线程（thread）和线程池（thread pool）**：线程是程序里一条独立干活的流水线，可以想成一个工人。线程池是 .NET 事先准备好的一队工人：有活就派给他们，干完再回来待命，不用每次现找人。
> - **任务调度器（task scheduler）**：决定“哪个任务、什么时候、交给哪个工人去做”的调度员。
> - **CLR**：.NET 里真正负责运行 C# 程序的那一部分，也就是常说的 .NET 运行时。
> - **同步上下文（synchronization context）**：.NET 里记着“等完以后该回到哪里接着做”的东西。比如窗口程序，等完以后要回到管界面的那条流水线上去更新窗口。
> - **`HttpClient` 和 `reqwest`**：两边的发请求工具。`HttpClient` 是 C# 自带的类，`reqwest` 是 Rust 的一个 crate（包）。`client.GetStringAsync(url)` 和 `reqwest::get(url)` 做的是同一件事：向 `url` 这个网址要数据，要到的文字放在 `Result` 的 `Ok` 里，失败了错误类型是 `reqwest::Error`。
> - **`#[tokio::main]`**：一个宏（macro）。宏是会写代码的代码，像印章：编译之前替你盖出一模一样的一段代码。这个宏把 `main` 改写成带运行时的版本：先搭好 tokio 运行时，再让你的异步代码在里面跑。

### Future 和 Task 的对比

先看“懒”和“急”这一条差别。打个比方。

> **💡 生活比喻**
> 同样是点餐，两家店的做法不一样。
>
> 在 C# 这家店，你一点完单，后厨马上就开工了。你手里拿的是一张号牌，上面写着“正在做”。你可以先去坐着干别的，想要的时候再拿号牌去取（`await`）。
>
> 在 Rust 这家店，你拿到的是一张取餐小票，可你还没把它递出去。后厨根本不知道有这一单，什么也不会做。直到你把小票递到服务台、等着取餐（`.await`），后厨才开始做。
>
> 对应到程序里：号牌是 `Task`，小票是 `Future`。

下面这张表把两者的差别列在一起：

| | C# 的 `Task<T>` | Rust 的 `Future<Output = T>` |
|---|---|---|
| **执行** | 一造出来就开始 | **懒**（lazy）——不 `.await` 它，它什么都不做 |
| **运行时** | 内置的（CLR 线程池） | 外部的（tokio、async-std 等） |
| **取消** | `CancellationToken` | 丢弃（drop）这个 `Future`（或者用 `tokio::select!`） |
| **状态机** | 编译器生成 | 编译器生成 |
| **占用空间** | 分配在堆上 | 装箱（boxed）之前，分配在栈上 |

两段代码能直接看出“懒”和“急”：

```rust
// 重要：在 Rust 里，Future 是懒的！
async fn compute() -> i32 { println!("Computing!"); 42 }

let future = compute();  // 什么都没打印！这个 Future 还没被轮询过。
let result = future.await; // 这时才会打印 "Computing!"
```

```csharp
// C# 的 Task 一创建就开始跑！
var task = ComputeAsync();  // "Computing!" 立刻就被打印出来
var result = await task;    // 只是等它做完
```

> **📖 名词解释**
> - **状态机（state machine）**：进度记录册，记着做到第几步、每一步的中间结果是什么。表里“状态机”这一行两边一样：C# 和 Rust 的编译器，都会把 `async` 写的函数改写成状态机。
> - **栈和堆**：栈是手边的文具盒，拿取快、空间小、用完即收；堆是仓库，空间大，但要登记、找起来慢一点。
> - **装箱（boxed）**：把东西放进 `Box`，存到堆上。表里最后一行的意思是：C# 的 `Task` 一造出来就放在堆上；Rust 的 `Future` 默认放在栈上，直到你把它装箱。
> - **async-std**：另一个异步运行时，和 tokio 是同一类东西。

### 取消任务：CancellationToken 对比 Drop / select! {#cancellation-cancellationtoken-vs-drop--select}

一件异步的事做到一半，想让它停下来，两边各有办法。先打个比方。

> **💡 生活比喻**
> C# 的办法是发一张停工牌（`CancellationToken`）。干活的人得隔一阵子抬头看一眼牌子：牌子翻成“停”了，就自己收工。这叫合作式取消——要停下来，得靠干活的人自己配合，主动去看牌子。
>
> Rust 的办法简单得多：把取餐小票直接撕掉（丢弃这个 Future）。小票一撕，这一单就算了，手里拿着的东西顺手收拾干净，不用去通知任何人。
>
> 有的时候你只是不想等太久。tokio 的 `select!` 可以让两件事赛跑：谁先做完就听谁的，另一件当场撕掉小票。让“这件事”和“一个计时器”赛跑，得到的就是超时。
>
> 对应到程序里：停工牌是 `CancellationToken`；抬头看牌子，是检查 `IsCancellationRequested`；撕小票，是丢弃（drop）一个 Future。

先看 C#：

```csharp
// C# —— 用 CancellationToken 做合作式取消
public async Task ProcessAsync(CancellationToken ct)
{
    while (!ct.IsCancellationRequested)
    {
        await Task.Delay(1000, ct);  // 被取消时会抛出异常
        DoWork();
    }
}

var cts = new CancellationTokenSource(TimeSpan.FromSeconds(5));
await ProcessAsync(cts.Token);
```

最后两行是用法：`new CancellationTokenSource(TimeSpan.FromSeconds(5))` 造出一个发停工牌的地方，它发的牌子 5 秒后会自动翻成“停”。于是 `ProcessAsync` 里正在等的 `Task.Delay` 抛出异常，这个方法就此结束。

再看 Rust：

```rust
// Rust —— 把 Future 丢弃掉来取消，或者用 tokio::select!
use tokio::time::{sleep, Duration};

async fn process() {
    loop {
        sleep(Duration::from_secs(1)).await;
        do_work();
    }
}

// 用 select! 实现超时的写法
async fn run_with_timeout() {
    tokio::select! {
        _ = process() => { println!("Completed"); }
        _ = sleep(Duration::from_secs(5)) => { println!("Timed out!"); }
    }
    // select! 选中超时那一支的时候，process() 这个 Future 就被丢弃（DROPPED）了
    // ——  自动清理，不需要 CancellationToken
}
```

> **📖 名词解释**
> - **`CancellationToken`（取消令牌）**：令牌就是一块随身带着的小牌子。别人想让这件活停下时，就把牌子翻成“停”。
> - **`CancellationTokenSource`**：发停工牌的地方。造它的时候给它一段时间，它就到点自动“翻牌”。
> - **丢弃（drop）**：一个值没人要了，被清理掉，占的地方还回去。清理的时候，它手里拿着的东西也一并收拾干净。
> - **`tokio::select!`**：tokio 提供的一个宏：同时等着几个 Future，哪个先有结果就先用哪个，其余的丢弃。
> - **`Duration::from_secs` 和 `sleep`**：`Duration::from_secs(5)` 是“5 秒这么长的一段时间”；`sleep(...).await` 是异步地等够这段时间，再往下做。

### 真实项目里的写法：同时发多个请求，再加上超时

先打个比方。

> **💡 生活比喻**
> 你一次点了好几样东西。让后厨这几样一起做，比做完一样再做下一样快得多。你站在取餐口，等这几样全都做好，再一次端走。你还给自己定了个规矩：等太久就不要了。
>
> 对应到程序里：一起做，是同时发出好几个请求；全都做好再一次端走，是 C# 的 `Task.WhenAll` 和 Rust 的 `join_all`；“等太久就不要了”，是超时（timeout）。

先看 C#：

```csharp
// C# —— 带超时的并发 HTTP 请求
public async Task<string[]> FetchAllAsync(string[] urls, CancellationToken ct)
{
    var tasks = urls.Select(url => httpClient.GetStringAsync(url, ct));
    return await Task.WhenAll(tasks);
}
```

再看 Rust：

```rust
// Rust —— 用 tokio::join! 或者 futures::join_all 发并发请求
use futures::future::join_all;

async fn fetch_all(urls: &[&str]) -> Vec<Result<String, reqwest::Error>> {
    let futures = urls.iter().map(|url| reqwest::get(*url));
    let responses = join_all(futures).await;

    let mut results = Vec::new();
    for resp in responses {
        results.push(resp?.text().await);
    }
    results
}

// 加上超时：
async fn fetch_all_with_timeout(urls: &[&str]) -> Result<Vec<String>, &'static str> {
    tokio::time::timeout(
        Duration::from_secs(10),
        async {
            let futures: Vec<_> = urls.iter()
                .map(|url| async { reqwest::get(*url).await?.text().await })
                .collect();
            let results = join_all(futures).await;
            results.into_iter().collect::<Result<Vec<_>, _>>()
        }
    )
    .await
    .map_err(|_| "Request timed out")?
    .map_err(|_| "Request failed")
}
```

Rust 的第二个函数 `fetch_all_with_timeout` 把前面学的两样东西合在了一起。`tokio::time::timeout(...)` 让里面那一大段 `async { ... }` 和一个 10 秒的计时器赛跑，没做完就被丢弃。那一大段里面，先给每个网址做一个 Future，用 `join_all` 一起等；最后的 `collect::<Result<Vec<_>, _>>()` 的意思是：全都成功才是 `Ok`，有一个失败就把那个错误交出去。末尾的两个 `map_err` 只是在换错误的说法：超时了的，换成文字 `Request timed out`；请求自己失败的，换成 `Request failed`。

> **📖 名词解释**
> - **`Task.WhenAll`**：C# 的方法：给它一串 `Task`，等它们全部做完，再把结果按原来的顺序交回来。
> - **`tokio::join!` 和 `join_all`**：Rust 里和 `Task.WhenAll` 对应的东西，意思都是“一起等，全都做完再往下走”。`join!` 等的是你一个个写明的几个 Future；`join_all` 等的是一串 Future，它放在 `futures` 这个 crate（包）里。
> - **`tokio::time::timeout`**：给它一段时间和一件事。这件事在时间之内做完，结果是 `Ok`；没做完，它就被丢弃，结果是 `Err`。
> - **`map_err`**：只动错误的那一半：结果是 `Err`，就把里面的错误换成你给的东西；结果是 `Ok`，就原样不动。
> - **`&'static str`**：一段一直都在的文字。`'static` 是生命周期标记，表示这段文字在程序运行的整个期间都在，不会消失。

<details>
<summary><strong>🏋️ 练习：异步超时写法</strong>（点击展开）</summary>

**挑战**：写一个异步函数，同时向两个网址（URL）发请求，哪个先回应，就返回哪个的结果，并把另一个请求取消掉。（在 C# 里，做这件事的是 `Task.WhenAny`。）

先自己动手写一写，再展开看答案。

<details>
<summary>🔑 参考答案</summary>

```rust
use tokio::time::{sleep, Duration};

// 模拟的异步请求
async fn fetch(url: &str, delay_ms: u64) -> String {
    sleep(Duration::from_millis(delay_ms)).await;
    format!("Response from {url}")
}

async fn fetch_first(url1: &str, url2: &str) -> String {
    tokio::select! {
        result = fetch(url1, 200) => {
            println!("URL 1 won");
            result
        }
        result = fetch(url2, 500) => {
            println!("URL 2 won");
            result
        }
    }
    // 输掉的那一支，它的 Future 会被自动丢弃（取消）
}

#[tokio::main]
async fn main() {
    let result = fetch_first("https://fast.api", "https://slow.api").await;
    println!("{result}");
}
```

答案里没有真的联网。`fetch` 用 `sleep` 假装在等回应：第一个网址要等 200 毫秒，第二个要等 500 毫秒。两个 `fetch` 在 `tokio::select!` 里赛跑，所以总是第一个赢。运行程序，会先打印 `URL 1 won`，再打印 `Response from https://fast.api`。

**关键要点**：`tokio::select!` 就是 Rust 里对应 `Task.WhenAny` 的东西——它让多个 Future 赛跑，第一个做完就结束，其余的全部丢弃（也就是取消）。

> **📖 名词解释**
> - **`Task.WhenAny`**：C# 的方法：给它一串 `Task`，哪个先做完就返回哪个。
> - **毫秒（millisecond）**：一千毫秒等于 1 秒。`Duration::from_millis(200)` 就是 200 毫秒。
> - **`format!`**：一个宏，按你给的样子拼出一段文字。`{url}` 那里会填上变量 `url` 的值。

</details>
</details>

### 用 `tokio::spawn` 另起独立任务

先打个比方。

> **💡 生活比喻**
> 你手里攥着一张取餐小票（一个 `async { ... }` 块）。前面说过：小票不递出去，就没人做。
>
> `tokio::spawn` 做的事，就是把小票直接递到服务台上。从这一刻起，这一单由服务台负责催，你走开了也不影响它。服务台还会给你一张取货凭证，回头想要结果，拿凭证去等就行。
>
> 对应到程序里：递到服务台，是 `tokio::spawn`；服务台，是运行时；取货凭证，是 `spawn` 交回来的 `handle`；你走开，是调用它的人自己的 Future 被丢弃了。

在 C# 里，`Task.Run` 会把一件活派出去，让这件活独立运行，不受调用它的人影响。Rust 里和它对应的是 `tokio::spawn`：

```rust
use tokio::task;

async fn background_work() {
    // 它会独立运行 —— 哪怕调用者自己的 Future 被丢弃了
    let handle = task::spawn(async {
        tokio::time::sleep(Duration::from_secs(2)).await;
        42
    });

    // 另起的这个任务在跑的时候，先去干别的……
    println!("Doing other work");

    // 需要结果的时候，再去 await 它
    let result = handle.await.unwrap(); // 42
}
```

```csharp
// C# 里对应的写法
var task = Task.Run(async () => {
    await Task.Delay(2000);
    return 42;
});
// 先去干点别的……
var result = await task;
```

**关键区别**：普通的 `async {}` 块是懒的——不 `await` 它，它什么都不做。`tokio::spawn` 会立刻把它放到运行时上开始跑，就像 C# 的 `Task.Run`。

> **📖 名词解释**
> - **调用者（caller）**：调用这个函数的那段代码。
> - **独立任务（spawned task）**：交给运行时自己管的异步任务。它不再靠调用者推着走，所以调用者就算不等它，它也会继续跑。
> - **`handle`（`JoinHandle`）**：`task::spawn` 交回来的“取货凭证”。对它 `.await`，就等到那个任务做完，拿到它的结果（包在 `Result` 里）；`.unwrap()` 把结果取出来。

### Pin：为什么 Rust 的异步里有一个 C# 没有的概念 {#pin-why-rust-async-has-a-concept-c-doesnt}

写 C# 的人从来碰不到 `Pin`。原因在于：C# 里，CLR 的垃圾回收器可以随便挪动对象，挪完会自动把所有引用都改成新地址。Rust 没有垃圾回收器（GC）。编译器把一个 `async fn` 改写成状态机的时候，生成的那个结构体里，可能带着指向它自己字段的指针。这个结构体一旦被挪动，这些指针就全指错了。

先打个比方。

> **💡 生活比喻**
> 把内存想成一大排带编号的储物柜。
>
> 你有一个文件袋，里面装着资料，袋子上贴着一张字条，写着“资料在 1000 号柜”——写的正是这个文件袋自己待的地方。
>
> 现在有人把整袋搬到了 2000 号柜。搬家的人很死板：东西原样照搬，字条上的字一个不改。于是资料到了新柜子，字条却还写着“1000 号柜”。顺着字条去找，找到的是旧柜子。字条指错了。
>
> C# 的办法是请一位清洁工（垃圾回收器）。他每搬一次东西，都会顺手把所有写着地址的字条改成新地址。所以在 C# 里，你从来不用操心这件事。
>
> Rust 没有这位清洁工，没人替你改字条。办法反过来：用图钉把文件袋钉死在柜子里，谁都不许搬。这枚图钉就是 `Pin`——把东西钉在原地，不许它搬家。
>
> 对应到程序里：文件袋是编译器生成的状态机（一本“进度记录册”）；字条是指向它自己字段的指针；“搬家”就是挪动这块数据在内存里的位置。

`Pin<T>` 是一层包装，它的意思是一句承诺：**“这个值在内存里不会再被搬走。”**

```rust
// 你会在下面这些地方见到 Pin：
trait Future {
    type Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
    //           ^^^^^^^^^^^^^^ 被钉住了 —— 内部的引用一直有效
}

// 从 trait 方法里返回一个装箱的 Future：
fn make_future() -> Pin<Box<dyn Future<Output = i32> + Send>> {
    Box::pin(async { 42 })
}
```

**实际上，你几乎用不着亲手写 `Pin`。** `async fn` 和 `.await` 这套写法会替你把它处理好。你只会在下面这几个地方见到它：
- 编译器的报错信息里（照着它给的建议改就行）
- `tokio::select!` 里（用 `pin!()` 宏）
- 返回 `dyn Future` 的 trait 方法里（用 `Box::pin(async { ... })`）

> **📖 名词解释**
> - **内存地址（memory address）**：数据在内存里的位置编号。比喻里的柜子编号就是它；引用和指针记的，也是这个编号。
> - **垃圾回收器（garbage collector，GC）**：C# 里自动打扫内存的“清洁工”。
> - **自引用结构（self-referential struct）**：一个东西里面，有一张字条写着编号，指的正是它自己内部的地方。上面比喻里的文件袋就是。
> - **`Pin<T>` 和 `Pin<&mut Self>`**：`Pin<T>` 是一层包装（wrapper type），像一层盒子，套在别的类型外面。`Pin<&mut Self>` 的意思是：这个值被钉在原地，你可以改它里面的内容，但不能把它搬走。
> - **`poll` 和 `Poll`**：`poll` 是催单那一句“好了吗？”，Future 就靠它来回答；`Poll` 是回答的两种可能：`Ready(结果)`（好了）和 `Pending`（还没好）。
> - **`Context<'_>`**：执行器来催单时顺手带来的一个小包，里面装着 `Waker`（呼叫铃）。
> - **`dyn Future`**：不写死是哪一种 Future，只要求“它会做 `Future` 清单上的事”。
> - **`Box::pin(async { ... })`**：把这个异步块放到堆上（仓库里），并且钉住。
> - **`Send`**：一张“可以安全地交给别的线程”的标签。前面《并发》那一章讲过。
> - **`Unpin`**：一张“随便搬，没事”的标签。贴了这张标签的类型，就算被钉住了，也照样能安全搬动。

> **想钻得更深？** 配套的[《异步 Rust 培训》](../async-book/ch04-pin-and-unpin.html)（Async Rust Training）把 `Pin`、`Unpin`、自引用结构（self-referential struct）和结构性固定（structural pinning）讲得非常详细。

***
