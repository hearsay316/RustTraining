# 11. Stream 与 AsyncIterator

> **你将学到什么：**
> - `Stream` trait（能力清单）：它会给出好几个值，而且每给下一个之前，都可能要等一会儿
> - 创建 Stream 的几种办法：`stream::iter`、`async_stream`、`unfold`
> - Stream 的组合器（给传送带装上的小配件）：`map`、`filter`、`buffer_unordered`、`fold`
> - 异步 I/O 的 trait（能力清单）：`AsyncRead`、`AsyncWrite`、`AsyncBufRead`

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **trait（能力清单）**：规定“会做哪些事”的清单。一个类型照着清单把事都做了，就叫“实现了这个 trait”。
> - **异步（async）**：发起一件事之后不站在原地干等，等它有结果了再回来处理。
> - **Future**：取餐小票，一张代表“将来才会有结果的事”的票。
> - **迭代器（`Iterator`）**：一条传送带，每次吐出一个元素，直到没有为止。
> - **I/O**：输入和输出，比如读写网络、读写文件。

## Stream trait 是什么

先打个比方。

> **💡 生活比喻**
> 迭代器是一条传送带：东西早就摆在上面了。你按一下按钮，它吐出一件；再按一下，再吐一件，直到吐完。
>
> Stream 不一样。它上面是师傅现做的。你每问一句“下一个好了吗？”，可能得到三种回答：
>
> 1. “还没好，待会儿再问。”
> 2. “好了，拿去。”
> 3. “没了，到此为止。”
>
> 对应到程序里：问这一句，就是在轮询（poll，催单）这个 Stream。第 1 种回答是 `Pending`（还没好）；第 2 种是有一个值，装在 `Some` 里；第 3 种是 `None`（没有更多值了）。所以 Stream 有点像一串 Future：每拿一个值，都要先等一张小票兑现。

回到技术本身。`Stream` 和 `Iterator` 的关系，就像 `Future` 和单个值的关系：Future 是“等一会儿才有的一个值”，Stream 是“等一会儿才有的、一个接一个的很多个值”。

```rust
// ============================================================
// 核心概念：Stream 是 Iterator 的异步版本
// ============================================================
// Iterator::next()     → 同步（不用等）：返回 Option<Item>，马上就有答案
// Stream::poll_next()  → 异步（可能要等）：返回 Poll<Option<Item>>
//    Poll::Pending     → 值还没好，待会儿再问
//    Poll::Ready(Some) → 下一个值好了，拿去
//    Poll::Ready(None) → Stream 结束了（相当于 Iterator 的 None）
// 为什么这样设计：Stream 允许两个值之间“等一会儿”，
//   Iterator 却默认每个值都马上拿得到。
// ============================================================

// std::iter::Iterator（同步，给出多个值）
trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
    // → 马上给一个值，或者表示“没有了”
}

// futures::Stream（异步，给出多个值）
trait Stream {
    type Item;
    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>>;
    //               ^^^^^^^^^^^^^^^^  ^^^^^^^^^^^^^^^^^
    //               Pin 把它钉在原地   Context 装着 Waker（呼叫铃）
}
```

对照比喻：Iterator 的 `next()` 是“按一下按钮”，回答只有两层意思：有一个值，或者没有了。Stream 的 `poll_next()` 是“问下一个好了吗”，回答外面多套了一层盒子：先说好了没，好了再看有没有值。多这一层，是因为 Iterator 默认每个值都马上拿得到，而 Stream 允许两个值之间等一会儿。

> **📖 名词解释**
> - **`Stream`**：这一章的主角。一张能力清单，由 `futures` 这个 crate（包）提供，不在 Rust 自带的标准库里。
> - **`Item`**：传送带上元素的类型。
> - **`poll_next()`**：Stream 上“问下一个好了吗”的方法。
> - **`Poll`**：催单得到的回答，只有两种：`Pending`（还没好，待会儿再问）和 `Ready`（好了）。里面还装着一个 `Option`。
> - **`Option`**：盒子里可能有也可能没有：`Some` 是“有”，`None` 是“没有了”。
> - **`Pin`**：把东西钉在原地，不许它搬家。
> - **`Context`**：催单时带着的“信封”，里面装着 Waker（取餐呼叫铃）。Stream 把它登记下来，值好了就按铃，叫执行器（负责催单的服务台）再来问。

下图把四个角色放在一起看，`T` 是“随便哪一种值”的代称：

```mermaid
graph LR
    subgraph "同步（不用等）"
        VAL["单个值<br/>（T）"]
        ITER["Iterator<br/>（多个 T）"]
    end

    subgraph "异步（可能要等）"
        FUT["Future<br/>（异步的单个 T）"]
        STREAM["Stream<br/>（异步的多个 T）"]
    end

    VAL -->|"加上异步"| FUT
    ITER -->|"加上异步"| STREAM
    VAL -->|"一个变多个"| ITER
    FUT -->|"一个变多个"| STREAM

    style VAL fill:#e3f2fd,color:#000
    style ITER fill:#e3f2fd,color:#000
    style FUT fill:#c8e6c9,color:#000
    style STREAM fill:#c8e6c9,color:#000
```

标着“加上异步”的箭头是说：给值或迭代器加上“可能要等”，就成了 Future 或 Stream。标着“一个变多个”的箭头是说：一个值变成一串值，就是 Iterator；一个 Future 变成一串 Future，就是 Stream。

### 创建 Stream

创建 Stream 的办法有五种。先把每种想成一种“往传送带上放东西”的办法：

> **💡 生活比喻**
> 1. **筐里有现成的**：整筐倒上传送带。
> 2. **现做现卖**：师傅做好一件，交出一件。没人来要下一件，他就停着手等。
> 3. **闹钟**：每隔一秒响一次，响一次给一个信号。
> 4. **快递传送带**：一头发货，一头收货，收到一个就交出一个。
> 5. **翻账本**：照着上一页的记录，算出下一页写什么。
>
> 对应到程序里：第 1 种是 `stream::iter`，第 2 种是 `stream!` 宏，第 3 种是定时器，第 4 种是通道（channel），第 5 种是 `stream::unfold`。

```rust
// ============================================================
// 核心概念：五种创建 Stream 的方式
// ============================================================
// 1. stream::iter  → 从现成的列表或迭代器创建（值马上就能拿到）
// 2. async_stream! → 用宏来写，里面用 yield 关键字交出值（最直观）
// 3. IntervalStream → 从定时器创建：每隔一段时间给一个信号
// 4. ReceiverStream → 从 mpsc 通道（快递传送带）的收货端创建
// 5. stream::unfold → 从状态机（进度记录）创建（函数式风格）
// ============================================================

use futures::stream::{self, StreamExt};
use tokio::time::{interval, Duration};
use tokio_stream::wrappers::IntervalStream;

// 1. 从迭代器创建
let s = stream::iter(vec![1, 2, 3]);
// → 立即产生 1, 2, 3（所有值马上就能拿到）

// 2. 从 async 生成器创建（使用 async-stream crate）
// Cargo.toml: async-stream = "0.3"
use async_stream::stream;

fn countdown(from: u32) -> impl futures::Stream<Item = u32> {
    stream! {
        // ↓ 在 async 块内使用 yield 交出一个值
        for i in (0..=from).rev() {
            tokio::time::sleep(Duration::from_millis(500)).await;
            yield i; // → 交出当前这个值，然后停在这里，等消费者来要下一个
        }
    }
}

// 3. 从 tokio 定时器创建
let tick_stream = IntervalStream::new(interval(Duration::from_secs(1)));
// → 每 1 秒产生一个 () 值

// 4. 从通道接收端创建
let (tx, rx) = tokio::sync::mpsc::channel::<String>(100);
let rx_stream = tokio_stream::wrappers::ReceiverStream::new(rx);
// → 每条 send 来的消息，都变成 Stream 的一个元素

// 5. 从 unfold 创建（状态机风格）
let s = stream::unfold(0u32, |state| async move {
    //                       ^^^^^ 当前状态值
    if state >= 5 {
        None // → Stream 结束
    } else {
        let next = state + 1;
        Some((state, next)) // → (交出的值, 新状态)
    }
});
// 产出的序列：0, 1, 2, 3, 4
```

> **📖 名词解释**
> - **crate**：一个“包”（一整个程序或一个库）。例子用到四个：`futures`（`Stream` 的定义和大部分组合器都在里面）、`tokio`（最流行的 Rust 异步运行时，负责催单的服务台）、`tokio-stream`（把 tokio 的定时器、通道包成 Stream）、`async-stream`（提供 `stream!` 和 `try_stream!` 两个宏）。
> - **宏（macro）**：会写代码的代码，像印章：编译之前，替你盖出一模一样的一段代码。
> - **`yield`**：在 `stream!` 里是“交出这个值”的意思。交出以后，代码停在这一行，等消费者来要下一个值，才继续往下做。
> - **消费者**：把值从 Stream 上一个一个拿下来用的那一方。
> - **通道（channel）**：快递传送带，一头送，一头收。`mpsc` 的意思是：可以有好几个人往上面送，但收货的那头只有一个人。`tx` 是送货的那头，`rx` 是收货的那头。
> - **`()`**：读作 unit（单元），一个不带任何内容的值。闹钟每秒只响一下，不带别的东西，所以定时器给出的就是 `()`。
> - **`stream::unfold`**：unfold 是“展开”。你给它一个起始状态和一个函数。每要一个新值，函数就看着当前状态，交出“这次的值和新状态”；状态到了头，就回答 `None`，Stream 结束。

`countdown` 从 `from` 倒着数到 0，每交出一个数之前先睡 500 毫秒。所以 `countdown(3)` 每隔 500 毫秒给一个数：3、2、1、0。它和 Future 一样是懒的：没人来问“下一个好了吗”，它一个值都不会交出来。

### 消费 Stream

“消费”就是从传送带上把值一个一个取下来用。和 Iterator 一样，Stream 也有一套组合器。可以把它们想成给传送带装上的小配件：

> **💡 生活比喻**
> - **`map` 是加工机**：每件东西经过它，变个样子再出去。
> - **`filter` 是检票员**：合条件的放行，不合条件的拦下。
> - **`fold` 是记账本**：每来一件，就在账本上记一笔。
> - **`buffer_unordered` 是多开几个窗口同时办事**：谁先办完谁先走，不管排队的先后。
>
> 对应到程序里：传送带是 Stream，配件是各个组合器方法，一个接一个用点号接到传送带后面。

和 Iterator 最大的不同是：Stream 的值可能要等，所以这些消费方法都是异步的，都要加 `.await`。

```rust
// ============================================================
// 核心概念：消费 Stream 的几种写法
// ============================================================
// 和 Iterator 一样，Stream 也有一系列组合器（combinator）。
// 关键差异：所有消费方法都是 async——都要加 .await。
//
// 关键 API：
//   .for_each()          → 对每个元素做一件要等一会儿的事
//   .map().collect()     → 把每个元素变一变，再全部收进一个集合
//   .filter()            → 异步过滤（注意：闭包交回的是一个 Future<bool>）
//   .buffer_unordered(N) → 最多同时处理 N 个元素，按完成的先后返回
//   .take(N) / .skip(N)  → 和 Iterator 里的对应方法用法一样
// ============================================================

use futures::stream::{self, StreamExt};

async fn stream_examples() {
    let s = stream::iter(vec![1, 2, 3, 4, 5]);

    // for_each：对每个元素做一件异步的事
    s.for_each(|x| async move {
        println!("{x}");
        // → 一个一个地处理每个元素
    }).await;

    // map + collect：先变换，再收集
    let doubled: Vec<i32> = stream::iter(vec![1, 2, 3])
        .map(|x| x * 2)     // 注意：map 的闭包是同步的（里面不能等）
        .collect()          // → 等所有元素到齐，再收进 Vec
        .await;

    // filter：异步过滤（闭包交回 Future<bool>）
    let evens: Vec<i32> = stream::iter(1..=10)
        .filter(|x| futures::future::ready(x % 2 == 0))
        //          ↑ 这里用 ready 把一个现成的判断包成 Future
        //            真实项目里，这里可以是要等的异步判断
        .collect()
        .await;

    // buffer_unordered —— 同时处理最多 N 个元素
    // ⚠️ 这是 Stream 最强大的并发工具之一
    let results: Vec<_> = stream::iter(vec!["url1", "url2", "url3"])
        .map(|url| async move {
            // → 每个 map 都交回一个 Future（假装是在发 HTTP 请求）
            tokio::time::sleep(Duration::from_millis(100)).await;
            format!("response from {url}")
        })
        .buffer_unordered(10) // 最多 10 个请求同时进行
        .collect()            // → 按完成的先后收集结果
        .await;

    // take、skip、zip、chain —— 和 Iterator 里的用法一样
    let first_three: Vec<i32> = stream::iter(1..=100)
        .take(3)  // → 只取前 3 个元素
        .collect()
        .await;
}
```

> **📖 名词解释**
> - **组合器（combinator）**：接在 Stream 后面用的小方法，比如 `map`、`filter`、`fold`。
> - **闭包**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。例子里竖线夹着的那些小函数都是闭包。
> - **`Vec`**：可以变长的列表。
> - **`collect`**：把传过来的值全部收进一个集合，比如 `Vec`。
> - **`ready`**：把一个现成的值包成一张“马上就好”的 Future。
> - **HTTP 请求**：程序向一个网址发请求，等对方回数据。例子里用“睡 100 毫秒”假装在等对方回应。
> - **并发**：一个工人在几件事之间来回切换，看起来像同时做。

三个容易踩的坑：

1. **`map` 的里面不能等。** 它的闭包是同步的。想让每个元素各做一件要等的事，就让闭包交回一张 Future（小票），像例子里每个网址交回的 `async move { ... }` 那样。
2. **`filter` 的闭包要交回 Future。** 这张小票将来会告诉你“留”还是“不留”。例子里判断是现成的，所以用 `ready` 包了一下；真实项目里可以是真的要等的判断。
3. **`buffer_unordered` 不保证顺序。** 它最多同时催 N 张小票（例子里是 10），谁先好谁先回来，所以结果的顺序可能和原来不一样。

`take`、`skip`、`zip`、`chain` 和 Iterator 里的同名方法用法一样：`take` 只取前几个，`skip` 跳过前几个，`zip` 把两条传送带的元素一对一配成对，`chain` 把两条传送带首尾相接。

### 和 C# 的 IAsyncEnumerable 比较

C# 里和 Stream 地位相当的东西叫 `IAsyncEnumerable`。下表把两者放在一起比，表里有几个词先认一下：

> **📖 名词解释**
> - **`IAsyncEnumerable`**：读作“异步的可枚举”，也就是 C# 里“可能要等、一个一个给出多个值”的东西。
> - **背压（backpressure）**：拿值的一方处理得慢，给值的一方就不能硬塞，要按拿的人的节奏来。
> - **`MoveNextAsync`**：C# 里“异步地要下一个”这个动作。
> - **`CancellationToken`**：C# 里一块“请停下”的牌子。
> - **LINQ**：C# 里给数据做筛选、变换的一套工具，作用和组合器类似。`System.Linq.Async` 是把它用到 `IAsyncEnumerable` 上的库。
> - **`Result`**：一次操作的成功或失败：`Ok` 里是成功的结果，`Err` 里是错误。

| 比什么 | Rust 的 `Stream` | C# 的 `IAsyncEnumerable<T>` |
|---------|--------------|--------------------------|
| **语法** | `stream! { yield x; }` | `await foreach` / `yield return` |
| **取消** | 把 Stream 扔掉就行 | `CancellationToken` |
| **背压（backpressure）** | 消费者掌握 poll（催单）的快慢 | 消费者掌握调用 `MoveNextAsync` 的快慢 |
| **内置** | 不是（要用 `futures` crate） | 是（从 C# 8.0 起自带） |
| **组合器** | `.map()`、`.filter()`、`.buffer_unordered()` | LINQ + `System.Linq.Async` |
| **错误处理** | `Stream<Item = Result<T, E>>`（把错误当成一种值交出来） | 在异步迭代器内部直接抛出（报错） |

有三行要多说两句：

- **取消**：Rust 这边和 Future 一样，把 Stream 扔掉，就等于取消。C# 要举一块 `CancellationToken` 的牌子，请它停下。
- **背压**：两边都是拿值的人说了算。Rust 里，只有消费者来 poll，Stream 才往前走一步；C# 里，只有消费者调用 `MoveNextAsync`，才去取下一个。
- **错误处理**：Rust 把错误当成值：让 `Item` 本身是一个 `Result`，每交出一个值，都可能是 `Ok`，也可能是 `Err`。C# 是在异步迭代器（用 `yield return` 写出来的那种函数）里面直接报错。

下面的例子从数据库里一行一行地读用户，读每一行都可能要等，正好用 Stream：

```rust
// ============================================================
// 对比：Rust 的 Stream 和 C# 的 IAsyncEnumerable
// ============================================================
// 两者都能异步地给出多个值，但做法差别很大：
// Rust  → 靠 poll 模型（催单）往前走，由消费者驱动（pull-based，不拉就不动）
//         值准备好了，poll_next() 就返回 Poll::Ready(Some)
// C#    → 靠 yield return，和语言本身贴得更紧
//
// ⚠️ 注意：代码里用到 ? 运算符时，要用 try_stream!，不能用 stream!
//   stream!     不会帮你传递错误——Result 要自己动手处理
//   try_stream! 遇到 Err(e) 时，自动交出 Err(e)，然后结束
// ============================================================

// Rust：从数据库一行一行读取的 Stream
// ⚠️ 注意：用到 ? 运算符的地方，要用 try_stream!（而不是 stream!）
fn get_users(db: &Database) -> impl Stream<Item = Result<User, DbError>> + '_ {
    try_stream! {
        let mut cursor = db.query("SELECT * FROM users").await?;
        //                                                      ↑ ? 在这里把错误传出去
        while let Some(row) = cursor.next().await {
            yield User::from_row(row?);
            //                        ↑ ? 在这里把错误传出去
        }
    }
}

// 消费：
let mut users = pin!(get_users(&db));
//               ^^^^^ pin! 把 Stream 钉在栈上（poll_next 需要 Pin）
while let Some(result) = users.next().await {
    match result {
        Ok(user) => println!("{}", user.name),
        Err(e) => eprintln!("Error: {e}"),
    }
}
```

```csharp
// C# 等价写法（对照参考）：
// GetUsers 也是“异步地、一个一个给出多个值”的东西，类型叫 IAsyncEnumerable<User>
async IAsyncEnumerable<User> GetUsers() {
    // ↓ await using：用完 reader 以后自动把它收拾好（关掉）
    //   QueryAsync 相当于上面 Rust 的 db.query(...)：把查询发出去，等对方回应
    await using var reader = await db.QueryAsync("SELECT * FROM users");
    // ↓ 一行一行往后读，读到一行，就 yield return（交出）一个 User
    while (await reader.ReadAsync()) {
        yield return User.FromRow(reader);
    }
}

// 消费：
await foreach (var user in GetUsers()) {
    Console.WriteLine(user.Name);
}
```

> **📖 名词解释**
> - **`?` 运算符**：问号的意思是“这里要是出了错，就不往下走了，把错误交出去”。
> - **`stream!` 和 `try_stream!`**：`stream!` 不会帮你传递错误，`Result` 要自己动手处理；`try_stream!` 遇到 `Err(e)`，会自动把 `Err(e)` 当成一个值交出来，然后结束。
> - **游标（cursor）**：读数据库时的“书签”，一行一行往后翻。`SELECT * FROM users` 是一句查询语句，意思是“把 users 表里的东西全取出来”。
> - **`pin!`**：一个宏，把 Stream 钉在栈（手边的文具盒）上。`poll_next` 只接受被钉住的 Stream，所以要先钉。

Rust 这一版靠 poll 模型，由消费者驱动（pull-based，不拉就不动）：值准备好了，`poll_next()` 就返回 `Poll::Ready(Some)`。C# 那一版靠 `yield return`，和语言本身贴得更紧。C# 的 `await foreach` 是“一边等、一边一个一个取”，相当于 Rust 里的 `while let` 循环。

<details>
<summary>🏋️ <strong>练习：构建异步统计聚合器</strong>（点击展开）</summary>

**挑战**：有一个传感器读数的 Stream，类型是 `Stream<Item = f64>`（`f64` 就是能带小数的数）。请写一个异步函数去消费它，返回 `(count, min, max, average)`：一共几个读数、最小的、最大的、平均值。这就是“聚合”：把很多个数，汇总成几个统计结果。要求用 `StreamExt` 的组合器来做，不要偷懒，先把所有读数收进一个 `Vec` 再算。

*提示*：用 `.fold()`，一边读一边把统计结果攒起来（这叫“累积状态”）。

先自己动手写一写，再展开看答案。

<details>
<summary>🔑 参考答案</summary>

```rust
// ============================================================
// 练习：用 fold() 在 Stream 上做状态累积
// ============================================================
// fold() 和 Iterator::fold() 类似，但“累积器”（accumulator，那本账）的闭包是 async 的。
// 一开始放进去一本空账（Stats 的起始状态），每收到一个读数，就把账更新一次。
// 这种写法的好处：只占 O(1) 内存——不需要先把整个 Stream 收集到 Vec 里。
// 为什么重要：数据流没有尽头（无界）或者特别大的时候，只有 fold 这种办法走得通。
// ============================================================

use futures::stream::{self, StreamExt};

// ↓ Stats 就是那本“账”，上面记着四样东西：一共几个读数、最小的、最大的、总和
#[derive(Debug)]
struct Stats {
    count: usize,
    min: f64,
    max: f64,
    sum: f64,
}

impl Stats {
    fn average(&self) -> f64 {
        // ↓ 一个读数都没有，就没有平均值可言，直接给 0.0
        if self.count == 0 {
            0.0
        } else {
            // → 平均值 = 总和 ÷ 个数（count as f64：把整数转成小数类型再做除法）
            self.sum / self.count as f64
        }
    }
}

async fn compute_stats<S: futures::Stream<Item = f64>>(stream: S) -> Stats {
    stream
        .fold(
            // 账本的起始状态：个数 0，总和 0.0；
            //   最小值先记成正无穷大，最大值先记成负无穷大（任何读数都能把它们替换掉）
            Stats { count: 0, min: f64::INFINITY, max: f64::NEG_INFINITY, sum: 0.0 },
            // |acc, value| async move  → 每收到一个读数，就把账本 acc 更新一次
            |mut acc, value| async move {
                acc.count += 1;
                acc.min = acc.min.min(value);  // ← 用的是 f64 的 min() 方法（两个数里取小的）
                acc.max = acc.max.max(value);
                acc.sum += value;
                acc // → 把更新后的账本交回去，留给下一次 fold 用
            },
        )
        .await
    // → 最后交出来的账本，就是完整的结果
}

#[tokio::test]
async fn test_stats() {
    let readings = stream::iter(vec![23.5, 24.1, 22.8, 25.0, 23.9]);
    let stats = compute_stats(readings).await;

    assert_eq!(stats.count, 5);
    assert!((stats.min - 22.8).abs() < f64::EPSILON);
    assert!((stats.max - 25.0).abs() < f64::EPSILON);
    assert!((stats.average() - 23.86).abs() < 0.01);
}
```

> **📖 名词解释**
> - **`StreamExt`**：一个“扩展用”的 trait（能力清单），给所有 Stream 额外配上 `for_each`、`map`、`filter`、`fold` 这些方便的方法。
> - **`fold`**：折叠。带着一本账在传送带上走一遍：每来一个值，就把账更新一次；走完了，交出这本账。
> - **泛型**：带“空格”的代码模板，用的时候把具体类型填进去。`compute_stats` 里的 `S` 就是那个空格：任何元素是 `f64` 的 Stream 都能填。
> - **`f64::INFINITY` / `f64::NEG_INFINITY`**：正无穷大和负无穷大。
> - **`O(1)` 内存**：不管数据流里有多少个读数，账本始终只占固定的一小块内存，不会随着读数变多而变大。
> - **`f64::EPSILON`**：一个极小的数。小数在电脑里存得不精确，所以比较两个小数时，常常看“它们的差是不是比它还小”。
> - **`assert!` / `assert_eq!`**：测试里用的检查，条件不成立，测试就算失败。`#[tokio::test]` 让这个测试在 tokio 运行时里跑。

对照比喻：`Stats` 就是那本账。`fold` 每取下一个读数，就在账上记一笔；走完以后，交出来的账本就是结果。

**关键要点**：像 `.fold()` 这样的 Stream 组合器，是一个一个处理元素的，不会把它们都攒进内存。处理很大、或者没有尽头（无界）的数据流时，这一点至关重要。

</details>
</details>

### 异步 I/O trait：AsyncRead、AsyncWrite、AsyncBufRead

先弄清 I/O 这个词。它是 Input/Output 的缩写，中文叫“输入/输出”：程序从外面拿数据进来，叫输入；把数据送出去，叫输出。读文件、收发网络消息，都是 I/O。

Rust 自带的标准库 `std` 里，有两张最基础的读写清单：`std::io::Read`/`Write`。它们是同步 I/O 的地基。这一节讲的是它们在异步世界里的对应物：几张异步读写的 trait（能力清单）。同样是读和写，只是数据没到时不再原地干等。这几张 trait 是异步 I/O 的基石，由 `tokio::io` 提供。你也可以改用 `futures::io`，写出来的代码不依赖某一个运行时（服务台）。

> **📖 名词解释**
> - **I/O（输入/输出）**：程序和外面交换数据。从外面拿数据进来是输入，把数据送出去是输出。读文件、收发网络消息都算 I/O。
> - **同步 I/O**：普通的读写方式。数据没到，程序就停在原地等。
> - **异步 I/O**：数据没到，先让别人干活，等有结果了再回来接着做。
> - **`std`**：Rust 自带的标准库，装着最常用的基本工具。`std::io` 是里面管读写的部分。
> - **`tokio::io`**：tokio 运行时提供的异步读写工具箱。
> - **`futures::io`**：另一套异步读写工具箱，不依赖某一个运行时。

> **💡 生活比喻**
> 把一个文件或者一条网络连接想成一根水管。里面的数据是一滴一滴地流的，每一“滴”叫一个**字节**（byte），也就是电脑里存数据的小格子。
>
> - `AsyncRead` 是**进水口**：你把桶递过去，水来了就接一桶。
> - `AsyncWrite` 是**出水口**：你把水倒进去，它负责送出去。
> - `AsyncBufRead` 是进水口后面多接了一个**蓄水池**：先蓄起一池水，你要用时再从池子里舀，暂时不用的先留着。
>
> 对应到程序里：水管 = 能读能写的东西（文件、网络连接）；水 = 字节；你递过去的桶 = 缓冲区（一块临时放字节的格子）；蓄水池 = `BufReader` 自带的内部缓冲区。

```rust
// ============================================================
// 重点：异步读写的三张“能力清单”长什么样
// ============================================================
// 所有 poll_* 方法的返回值都是 Poll<io::Result<...>>，只有三种可能：
//   Poll::Pending    → 还没好。呼叫铃（waker）已经登记好了，回头有人会再来问，
//                      工人（线程）不用守在这儿傻等
//   Poll::Ready(Ok)  → 做完了，没出错
//   Poll::Ready(Err) → 出错了（I/O 错误）
//
// tokio 版本和 futures 版本最大的不同：
//   tokio::AsyncRead 用 ReadBuf（带“水装到哪儿了”刻度线的桶，空桶递过去也安全）
//   futures::AsyncRead 用 &mut [u8]（更简单，但要先装满 0 才能递过去）
// ============================================================

// tokio::io：把 std::io 里的能力清单改成了异步版

/// 从一个来源里异步地读出字节
pub trait AsyncRead {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,  // Tokio 提供的带刻度的桶：没填过内容的格子也能安全处理
    ) -> Poll<io::Result<()>>;
}

/// 异步地把字节写给对方
pub trait AsyncWrite {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>>; // → 告诉你这一次真正写出去多少字节

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>>;
    // → 把半路上攒着的数据全推出去，确保送到对方手里

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>>;
    // → 客客气气地关掉“写”这一头：先打个招呼再关（比如 TCP 的 FIN 信号）
}

/// 能按行读的加强版：先攒一批，再一行一行取
pub trait AsyncBufRead: AsyncRead {
    fn poll_fill_buf(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<&[u8]>>;
    // → 往内部缓冲区里补一批，再让你“看一眼”里面有哪些字节（只看，不拿走）
    fn consume(self: Pin<&mut Self>, amt: usize);
    // → 看完以后说“这 amt 个字节不要了”，把它们从缓冲区里扔掉
}
```

三张清单里的方法，名字都以 `poll_` 开头（poll 就是轮询，也就是“催单”）。它们的返回值都是 `Poll` 这个“三选一”的盒子：要么“还没好”（`Pending`），要么“好了，没出错”，要么“好了，但出错了”。套路和前面讲 Future、Stream 时一样：回答“还没好”之前，先把呼叫铃（Waker）登记好，这样工人（线程）就不用守着水管干等。

每个方法开头都有两个老面孔：`self: Pin<&mut Self>` 是把东西钉在原地、不许搬家；`cx` 是用来登记呼叫铃的。

> **📖 名词解释**
> - **`Pending` / `Ready`**：`Poll` 盒子的两种回答。`Pending` 是“还没好”；`Ready` 是“好了”，里面装着结果。
> - **TCP**：网络上一种按顺序、不丢件地送数据的办法。**FIN** 是关闭一条 TCP 连接时发出的“我这边说完了”信号。
> - **缓冲区（buffer）**：一块临时放数据的格子。

平时你几乎不会自己去调这些 `poll_*` 方法，一趟一趟地催太累了。tokio 准备了两个**扩展 trait**：`AsyncReadExt` 和 `AsyncWriteExt`（Ext 是 extension，“扩展”的意思）。它们提供的方法都能直接 `.await`。

> **💡 生活比喻**
> 自己调 `poll_*`，像是亲自跑一趟柜台问“好了吗？”，没好就过会儿再来问。
> 用 `AsyncReadExt`、`AsyncWriteExt` 的方法，像是留了个电话：“好了打给我。”你写下 `.await`，就是在等这个电话。等的这段时间，工人可以去照顾别的任务。

```rust
// ============================================================
// 重点：AsyncReadExt / AsyncWriteExt 提供包好的“省心方法”
// ============================================================
// 这两个扩展 trait 把底层的 poll_* 方法包成了 async fn，
// 你只要写 .await，不用自己一遍遍去催。
// 常用的省心方法：
//   read_to_end()    → 一直读到 EOF（对方发完了）为止
//   read_to_string() → 一直读到 EOF，再把读到的字节当成 UTF-8 文字
//   write_all()      → 把所有字节都写完（一次没写完，它会接着写）
//   lines()          → 一行一行地读（要先用 BufReader 包一层）
// ============================================================

use tokio::io::{AsyncReadExt, AsyncWriteExt, AsyncBufReadExt};
use tokio::net::TcpStream;
use tokio::io::BufReader;

async fn io_examples() -> tokio::io::Result<()> {
    let mut stream = TcpStream::connect("127.0.0.1:8080").await?;

    // AsyncWriteExt：write_all 保证这一整段都写完
    stream.write_all(b"GET / HTTP/1.0\r\n\r\n").await?;
    // → 发出一条 HTTP 请求（浏览器找网站要网页时说的话）；.await 会等到所有字节都发完

    // AsyncReadExt：read_to_end 把对方回的内容全读进来
    let mut response = Vec::new();
    stream.read_to_end(&mut response).await?;
    // → 一直读到 EOF，读到的字节全部追加到 response 里

    // AsyncBufReadExt：一行一行地读文件
    let file = tokio::fs::File::open("config.txt").await?;
    let reader = BufReader::new(file);     // 先包一层“蓄水池”，才好按行读
    let mut lines = reader.lines();        // → 得到一个“一次给一行”的东西
    while let Some(line) = lines.next_line().await? {
        println!("{line}");
    }

    Ok(())
}
```

> **📖 名词解释**
> - **扩展 trait（extension trait）**：不提新要求，只是把已有清单里的方法包成更好用的版本。一个类型只要实现了 `AsyncRead`，就自动能用 `AsyncReadExt` 里的方法。
> - **EOF（End Of File，“到头了”）**：对方把数据发完了，后面不会再有。
> - **UTF-8**：一种把文字变成字节的通用规矩。按它存的字节，能原样变回文字。
> - **`?` 运算符**：跟在一句后面，意思是“这一步出错了，就把错误交给上一层，自己不往下走了”。
> - **`TcpStream`**：一条 TCP 网络连接。
> - **HTTP 请求**：浏览器（或别的程序）找网站要东西时说的话。例子连的是 `127.0.0.1`，也就是“本机自己”；`8080` 是端口，相当于同一台电脑上不同程序用的门牌号。

**自己动手实现异步 I/O**：在一条原始的 TCP 连接上，包一层自己的小协议。

> **💡 生活比喻**
> 字节流像一卷一直往外吐的纸带，上面的字连着写，没有标点。收到的人分不清“这条消息到哪里结束，下一条从哪里开始”。
> 办法是：每条消息前面先写一张小纸条——“后面有 N 个字”。收的人先读纸条，再不多不少地读 N 个字，就刚好拿到一条完整的消息。
> 一条完整的消息叫一**帧**（frame）；小纸条叫**长度前缀**（length prefix）；后面的正文叫**载荷**（payload）。代码里的 `FramedStream` 就是干这件事的：它包在一个现成的读写来源外面，替你写纸条、数着字数读。

```rust
// ============================================================
// 重点：在 AsyncRead/AsyncWrite 上面搭一个“按帧收发”的协议
// ============================================================
// “帧”就是一条完整的消息。FramedStream 在原始字节流上用“长度前缀”的办法分帧：
//   [4 字节长度（u32 LE）][N 字节载荷]     （载荷就是正文）
//   u32 是用 4 个字节存的整数；LE（little-endian，小端序）是说
//   这个数拆成 4 个字节发出去时，低位的那一个字节排在最前面
//   也就是先写一张“后面有 N 个字节”的小纸条，再写正文
// read_u32() 和 read_exact() 来自 AsyncReadExt，
// write_u32() 和 write_all() 来自 AsyncWriteExt。
// 为什么这样做：自己设计程序之间的“说话规矩”（应用层协议）时，
//   这是标准的套路，比如 Redis RESP、gRPC 的长度前缀帧。
// ⚠️ 注意：T 后面同时写了 AsyncRead + AsyncReadExt + Unpin 三个要求，
//   因为要用 .await 调 AsyncReadExt 的方法，T 就得带 Unpin 标记。
// ============================================================

use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use std::pin::Pin;
use std::task::{Context, Poll};

/// 长度前缀协议：[u32 长度][正文字节]
struct FramedStream<T> {
    inner: T,
}

impl<T: AsyncRead + AsyncReadExt + Unpin> FramedStream<T> {
    /// 读出完整的一帧
    async fn read_frame(&mut self) -> tokio::io::Result<Vec<u8>>
    {
        // 先读 4 个字节，这是正文的长度（按 u32 LE 的规矩存）
        let len = self.inner.read_u32().await? as usize;
        // → 现在知道接下来该读多少字节了

        // 一个不多、一个不少地读满 len 字节
        let mut payload = vec![0u8; len];
        self.inner.read_exact(&mut payload).await?;
        // → 必须读满 len 字节；还没读满对方就发完了，会报 UnexpectedEof 错误
        Ok(payload)
    }
}

impl<T: AsyncWrite + AsyncWriteExt + Unpin> FramedStream<T> {
    /// 写出完整的一帧
    async fn write_frame(&mut self, data: &[u8]) -> tokio::io::Result<()>
    {
        self.inner.write_u32(data.len() as u32).await?; // 先写长度
        self.inner.write_all(data).await?;               // 再写正文
        self.inner.flush().await?;                        // 最后推一把，确保真的发到网络上
        Ok(())
    }
}
```

留意两个 `impl` 后面尖括号里的 `T`：它得多带一个 `Unpin` 标记。`Unpin` 的意思是“可以随便搬家”，第 4 章讲过。这里要加它，是因为 `AsyncReadExt` 的方法要能被 `.await`，就要求 `T` 带 `Unpin`。

把这一节的清单放进一张表，一眼对照。四列分别是：同步版的清单、tokio 的异步版、futures 的异步版、配套的扩展 trait。

| 同步版 trait | 异步版 trait（tokio） | 异步版 trait（futures） | 配套的扩展 trait |
|-----------|--------------------|-----------------------|------------|
| `std::io::Read` | `tokio::io::AsyncRead` | `futures::io::AsyncRead` | `AsyncReadExt` |
| `std::io::Write` | `tokio::io::AsyncWrite` | `futures::io::AsyncWrite` | `AsyncWriteExt` |
| `std::io::BufRead` | `tokio::io::AsyncBufRead` | `futures::io::AsyncBufRead` | `AsyncBufReadExt` |
| `std::io::Seek` | `tokio::io::AsyncSeek` | `futures::io::AsyncSeek` | `AsyncSeekExt` |

> **📖 名词解释**
> - **`BufRead`**：带缓冲区、能按行读的读取清单。`AsyncBufRead` 是它的异步版。
> - **`Seek`**：在文件里“跳到第几个字节”再读的能力。`AsyncSeek` 是它的异步版，`AsyncSeekExt` 是配套的扩展 trait。

> **tokio 与 futures 的 I/O trait 有什么不同**：两边很像，但不是一模一样。tokio 的 `AsyncRead` 用的是 `ReadBuf`：它能安全地处理“还没写过内容的格子”（这叫未初始化的内存）。`futures::AsyncRead` 用的是 `&mut [u8]`：更简单，但要先“预初始化”，也就是递过去之前把每个格子都填上 0。打个比方：`ReadBuf` 是画了刻度线的桶，记着水装到哪儿了，空桶递过去也不怕；`&mut [u8]` 是普通桶，得先装满占位的东西才能递过去。想在这两种之间换着用，可以用 `tokio_util::compat` 这个“转接头”来转换。

> **现成的复制工具**：`tokio::io::copy(&mut reader, &mut writer)` 是 `std::io::copy` 的异步等价物：一头读、一头写，不停地搬。做代理服务器或者传文件时很有用。`tokio::io::copy_bidirectional` 更进一步，两个方向同时搬，这就是**全双工代理**。

> **📖 名词解释**
> - **代理（proxy）**：夹在中间、替两边转交数据的程序。
> - **全双工（full duplex）**：两个方向同时进行。

<details>
<summary>🏋️ <strong>练习：做一个异步“数行器”</strong>（点击展开）</summary>

**挑战**：写一个异步函数。交给它任何一个能按行读的来源（任何实现了 `AsyncBufRead` 的东西），它告诉你里面有多少个非空行。要求它对文件、TCP 流或者任何带缓冲的读取器都管用。

先自己动手写一写，再展开看答案。

*提示*：用 `AsyncBufReadExt::lines()` 一行一行地拿。每拿到一行，判断它是不是空行（`!line.is_empty()` 读作“这一行不是空的”），是就数进去。

<details>
<summary>🔑 参考答案</summary>

```rust
// ============================================================
// 练习：写一个“换什么来源都能用”的数行函数
// ============================================================
// count_non_empty_lines 是泛型函数：只要求 R 满足 AsyncBufRead + Unpin。
// 所以文件、TCP 流、管道、内存缓冲区，都能交给它。
// 为什么要加 Unpin：lines() 交回来的 LineReader 里，
//   用到了 tokio 的一些辅助类型，它们要求 R 带 Unpin 这个“可以随便搬家”的标记。
// ============================================================

use tokio::io::AsyncBufReadExt;

async fn count_non_empty_lines<R: tokio::io::AsyncBufRead + Unpin>(
    reader: R,
) -> tokio::io::Result<usize> {
    let mut lines = reader.lines();
    // → lines() 造出一个“一次给一行”的东西，每调一次 next_line() 读一行
    let mut count = 0;
    while let Some(line) = lines.next_line().await? {
        //                        ↑ 异步读出下一行；后面的 ? 表示“读错了就把错误往上传”
        if !line.is_empty() {
            count += 1;
        }
    }
    Ok(count) // → 交回非空行的数量
}

// 下面三种来源都能交给它（只是示意，所以先注释掉了）：
// 1) 文件：
// let file = tokio::io::BufReader::new(tokio::fs::File::open("data.txt").await?);
// let count = count_non_empty_lines(file).await?;
//
// 2) TCP 连接：
// let tcp = tokio::io::BufReader::new(TcpStream::connect("...").await?);
// let count = count_non_empty_lines(tcp).await?;
//
// 3) 内存里的一段字节（Cursor 把一段字节包成“文件”的样子）：
// let mem = tokio::io::BufReader::new(std::io::Cursor::new(b"hello\n\nworld\n"));
// let count = count_non_empty_lines(mem).await?;
```

> **📖 名词解释**
> - **泛型**：带“空格”的代码模板，用的时候把具体类型填进去。这里的 `R` 就是那个空格：你填文件也行，填 TCP 连接也行。
> - **管道（pipe）**：程序之间用来传数据的一根细管子，一头写，一头读。
> - **`Cursor`**：把内存里的一段字节包起来，让它用起来像个文件。

**关键要点**：写函数时，只要求参数“会按行读”（实现了 `AsyncBufRead` 这张 trait），而不是写死“必须是文件”或“必须是 TCP”。这样同一段 I/O 代码，拿去读文件、读套接字（socket，网络连接在你这头的插口）、读管道，甚至读内存里的一段字节（用 `tokio::io::BufReader::new(std::io::Cursor::new(data))` 包一下），都能重复使用。

</details>
</details>

> **关键要点 — Stream 与 AsyncIterator**
> - `Stream` 是 `Iterator` 的异步等价物：每问一次，要么给出下一个值（`Poll::Ready(Some(item))`），要么说“没有了”（`Poll::Ready(None)`）
> - `.buffer_unordered(N)` 让你同时处理 N 个 Stream 元素。它是 Stream 最要紧的并发工具
> - `async_stream::stream!` 是创建自定义 Stream 最简单的办法：在里面用 `yield` 把值吐出来
> - 只要求参数“会读”（`AsyncRead`）或“会按行读”（`AsyncBufRead`），你的 I/O 代码就能在文件、套接字和管道之间通用、重复使用

> **另请参阅：** [第 9 章 — 当 Tokio 不合适时](ch09-when-tokio-isnt-the-right-fit.md) 认识 `FuturesUnordered`（一个相关的做法）；[第 13 章 — 生产模式](ch13-production-patterns.md) 看看有界通道的“背压”是怎么回事

***
