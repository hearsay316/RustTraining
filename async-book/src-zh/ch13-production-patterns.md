# 13. 生产模式

> **你将学到什么：**
> - 优雅关机（graceful shutdown）：用 `watch` 通道和 `select!`，让服务器“把手头的活干完再关门”
> - 背压（backpressure）：用有界通道防止内存被撑爆（OOM）
> - 结构化并发（structured concurrency）：用 `JoinSet` 和 `TaskTracker` 管好一群任务
> - 超时、重试和指数退避：最多等多久，失败了隔多久再试
> - 错误处理：`thiserror` 与 `anyhow` 的对比，以及双 `?` 模式
> - Tower：axum、tonic、hyper 这几个库都在用的中间件模式

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **生产（production）**：软件正式上线、给真实用户用的那个阶段。“生产服务器”“生产环境”“生产代码”说的都是这个阶段的东西。练习代码出错大不了重来，上线的程序出错，影响的可是真实用户。
> - **服务器（server）**：一种专门等着别人来请求、再给人回应的程序。
> - **任务（task）**：交给运行时去推进的一件异步工作，背后是一张“取餐小票”（Future）。
> - **通道（channel）**：快递传送带，一头送，一头收。
> - **生产者 / 消费者**：往传送带上放东西的一方 / 从传送带上取东西的一方。
> - **内存 / OOM（out of memory）**：内存是程序运行时临时放东西的地方，地方有限。东西堆得太多，把内存全占满，就是 OOM。

## 优雅关机：把手头的活干完，再关门

先打个比方。

> **💡 生活比喻**
> 餐厅到了打烊时间，老板不会把客人往外赶。得体的打烊分三步：门口挂上“停止入场”的牌子，不再放新客人进来；已经坐下的客人，让他们把这顿饭吃完；后厨把正在做的菜做完，服务员收拾干净，最后才关灯锁门。
>
> 对应到程序里：餐厅是一台**服务器**；“打烊”是关机；“不再放新客人进来”是不再接收新**连接**（服务器和对方之间一直保持着的一条通话线路）；“吃完这顿饭的客人”是正在进行中的**请求**（对方发来的一句“帮我做件事”，服务器要给个答复）；“做完菜、收拾干净”是把**缓冲区**里攒着的数据处理完（刷新缓冲区），再关闭连接。

上线运行的服务器也必须这样**彻底关闭**：完成正在进行的请求、刷新缓冲区、关闭连接。这种关法叫**优雅关机（graceful shutdown）**——不是一按开关就断电。它靠两样工具配合：`watch` 通道负责把“要关门了”告诉大家，`select!` 负责让每个任务一边干活、一边留意通知。

下面的代码是示意，有些名字（比如 `Connection`）没有给出定义，重点看结构。

```rust
// ============================================================================
// 重点：watch 通道就像门口的公告牌——贴一次通知，大家都看得见。
// 它只有 1 个发送端（贴通知的人只有 1 个），却有很多接收端（看通知的人有很多）。
//   专业叫法：单生产者多消费者（SPMC）广播原语（“原语”就是搭大程序用的最基础的零件）。
// 每个接收任务手里都拿着一份 shutdown_rx.clone()（接收端的复制品）。
// 主任务一执行 shutdown_tx.send(true)，所有接收任务同时得到通知。
// 它和 broadcast 通道不一样：watch 只保留最新的那一个值，
//   刚来的新订阅者只能看到“现在”的状态，看不到以前换过哪些值。
//
// 整个关机流程：
//   Ctrl+C → send(true) → 所有接收端的 receiver.changed() 都等到了、不再干等 →
//   停止接收新连接 → 正在进行的请求自己做完 → 超时保护 → 进程退出
// ============================================================================

use tokio::signal;
use tokio::sync::watch;

// 主任务：下关门令的人
async fn main_server() {
    // 造一条“关门通知”通道。公告牌上一开始写的值是 false（意思是：正常营业）
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    // 把服务器任务交出去（spawn），让它开始干活，顺手把 shutdown_rx 复制一份交给它
    // server_handle 是 spawn 给的回执（JoinHandle）：拿着它，就能等服务器任务做完
    let server_handle = tokio::spawn(run_server(shutdown_rx.clone()));

    // 在这儿等，一直等到有人按下 Ctrl+C（或者系统发来 SIGTERM 信号）
    signal::ctrl_c().await.expect("Failed to listen for Ctrl+C");
    // 打印：收到关机信号，正在把手头的请求做完
    println!("Shutdown signal received, finishing in-flight requests...");

    // 在公告牌上贴出“打烊”：通知所有任务关门
    // ⚠️ 注意：真正上线的代码要考虑到“所有接收端都已经被扔掉（Drop）”的情况——
    //        那时 send 会返回 Err，不能像这里一样直接 unwrap
    shutdown_tx.send(true).unwrap();

    // 等服务器任务做完，最多等 30 秒（超时保护）
    // 30 秒还没做完，就不等了，强制退出，免得程序永远卡在这里
    match tokio::time::timeout(
        std::time::Duration::from_secs(30),
        server_handle,
    ).await {
        // 三种结果（从上到下）：30 秒内做完而且没出错 / 做完了但服务器任务自己报了错 / 等满 30 秒还没做完（超时）
        Ok(Ok(())) => println!("Server shut down gracefully"),
        Ok(Err(e)) => eprintln!("Server error: {e}"),
        Err(_) => eprintln!("Server shutdown timed out — forcing exit"),
    }
}

// 门口的接待员：一边等新客人，一边盯着公告牌
async fn run_server(mut shutdown: watch::Receiver<bool>) {
    loop {
        // select!：同时盯着下面几件事，哪件先有结果就先处理哪件
        tokio::select! {
            // 分支 1：有新连接来了（新客人上门）
            conn = accept_connection() => {
                let shutdown = shutdown.clone(); // → 给这条连接的任务也发一份公告牌接收端的复制品
                tokio::spawn(handle_connection(conn, shutdown)); // → 另起一个任务，专门伺候这条连接
            }
            // 分支 2：关门信号到了（公告牌上的通知变了）
            _ = shutdown.changed() => {
                // changed()：公告牌上的值一变，它就不再等待、往下走；borrow()：读出公告牌上现在的值
                if *shutdown.borrow() {
                    // 打印：不再接收新连接
                    println!("Stopping accepting new connections");
                    break; // → 跳出 loop，不再接收新连接
                }
            }
        }
    }
    // 正在进行的连接会自己收尾——每个连接任务手里都有一份 shutdown_rx 的复制品
    // 等各自的请求处理完，handle_connection 中的 loop 会 break
}

// 服务员：伺候一条连接。同一条连接上可能接连来好几个请求
async fn handle_connection(conn: Connection, mut shutdown: watch::Receiver<bool>) {
    loop {
        tokio::select! {
            // 分支 1：下一个请求来了
            request = conn.next_request() => {
                // 把这个请求完整处理完——中途不撒手
                process_request(request).await;
            }
            // 分支 2：关门信号到了
            _ = shutdown.changed() => {
                if *shutdown.borrow() {
                    // 做完手头这个请求再走——不扔下正在处理的请求
                    break;
                }
            }
        }
    }
}
```

> **📖 名词解释**
> - **`watch` 通道**：门口的公告牌。贴通知的人只有一个（发送端），看通知的人可以有很多个（接收端能复制出很多份）；公告牌上永远只留着最新的一条。
> - **`select!`**：tokio 提供的一个宏（会写代码的代码）：同时盯着几件事，哪件先有结果就先处理哪件。
> - **发送端 / 接收端（`tx` / `rx`）**：`tx`（transmitter）负责往通道里送，`rx`（receiver）负责从通道里取。
> - **`JoinHandle`**：`tokio::spawn` 给你的回执，像一只遥控器。拿着它 `.await`，就能等这个任务做完、拿到它的结果。
> - **`timeout`**：给等待配一个闹钟。时间到了，就取消要等的那件事，告诉你“超时了”。
> - **信号（signal）**：操作系统（OS，管着整台电脑的大管家）发给程序的“暗号”。按 `Ctrl+C`，系统发来的是 `SIGINT`；`SIGTERM` 的意思是“请你退出”。
> - **进程（process）**：一个正在运行的程序。

```mermaid
sequenceDiagram
    participant OS as OS 信号
    participant Main as 主 Task
    participant WCH as watch 通道
    participant W1 as Worker 1
    participant W2 as Worker 2

    OS->>Main: SIGINT (Ctrl+C)
    Main->>WCH: send(true)
    WCH-->>W1: changed()
    WCH-->>W2: changed()

    Note over W1: 完成当前请求
    Note over W2: 完成当前请求

    W1-->>Main: Task 完成
    W2-->>Main: Task 完成
    Main->>Main: 所有 Worker 完成 → 退出
```

上面这张图叫**时序图（sequence diagram）**，专门画“谁在什么时候对谁做了什么”。读法是：每一竖列是一个角色，从上往下是时间的先后，横向的箭头是一方对另一方做的事。图里的 Worker（“工人”）就是干活的任务。

**为什么这样写？** 两个 `select!` 都把“关门信号”和“手头的活”放在一起等，每个任务就知道该怎么收尾：接待员一听到关门，不再放人进来；服务员把手头这一个请求做完才停。于是关机信号一到，新活不再接，旧活一件不丢。最后那道 30 秒的闹钟也不能省：万一有请求卡住，服务器就永远关不掉。

### 有界通道的背压：传送带满了，送货的人就得等

先打个比方。

> **💡 生活比喻**
> 后厨出菜特别快，服务员上菜却很慢。传菜窗口是一条传送带，格子数量固定。格子全放满了，厨师只能站在窗口等——服务员取走一盘，才能再放一盘。传送带用“满了就放不进去”这一招，逼着出菜快的人慢下来。这股从传送带那头顶回来的劲儿，就叫**背压（backpressure）**。
>
> 要是传送带有无限多个格子呢？厨师永远不用等，一盘接一盘地放，菜越堆越多，最后把整个仓库堆满。在程序里，这个“仓库”就是内存，堆满的结果就是 OOM。
>
> 对应到程序里：厨师是**生产者**，服务员是**消费者**，传送带上的格子是**缓冲区**；格子有固定数目，叫**有界（bounded）**；没有上限，叫**无界（unbounded）**。

所以规矩是：**如果生产者比消费者快，无界通道可能会把内存撑爆（OOM）。真正上线的代码，始终用有界通道。**

```rust
// ============================================================================
// 重点：有界通道满了，送的人就得等——生产者自动放慢速度。
// mpsc::channel(N)：造一条最多能攒 N 件东西的有界通道（例子里 N 是 100）。
//   - send().await：缓冲区满了，发送方就在这儿异步地等（这一等，就产生了背压），
//                  生产者自动减速
//   - recv().await：缓冲区空了，接收方就在这儿异步地等；
//                  接收方不用一遍遍傻问“有了吗”（那种傻等叫忙等）
//
// 对比一下无界通道 unbounded_channel()：它的 send() 是同步的——
// 永远成功，永远不用等——于是东西可以无限堆下去，直到内存用光（OOM）。
// ============================================================================

use tokio::sync::mpsc;

async fn backpressure_example() {
    // 有界通道：最多先攒着 100 个工作项（工作项：一件等着被处理的活）
    // 100 个格子全被占满时，send().await 就会让生产者停下来等
    let (tx, mut rx) = mpsc::channel::<WorkItem>(100);

    // 生产者：缓冲区满了，它自然就慢下来
    let producer = tokio::spawn(async move {
        for i in 0..1_000_000 {
            // send() 是异步的——缓冲区满了，就在这儿等（等出空位再放）
            // 这就自然而然地形成了背压！
            tx.send(WorkItem { id: i }).await.unwrap();
        }
    });

    // 消费者：按自己的节奏，一件一件处理
    let consumer = tokio::spawn(async move {
        while let Some(item) = rx.recv().await { // → 缓冲区空了，就在这儿等（等有东西再取）
            process(item).await; // 处理得慢也没关系——生产者会自动等着
        }
    });

    // join!：等生产者、消费者两件事都做完
    let _ = tokio::join!(producer, consumer);
}

// ⚠️ 对比无界通道——危险：
// let (tx, rx) = mpsc::unbounded_channel(); // 没有背压！
// tx.send(item) 永远立刻成功，内存可以无限增长
```

> **📖 名词解释**
> - **`mpsc`**：多个生产者往同一条传送带上放，只有一个消费者从上面取（multiple producer, single consumer）。
> - **`send` / `recv`**：发送端“送一件” / 接收端“取一件”。
> - **忙等（busy waiting）**：站在那儿一遍遍傻问“有了吗？有了吗？”，白费力气，什么也没干成。
> - **`join!`**：等几件事都做完，再往下走。

**为什么这样写？** 注意两处等待都带着 `.await`：等的时候只是暂停当前任务，干活的工人（线程）不会被绑住，可以去推进别的任务。所以背压是“自动”的：不用写一行协调的代码，生产者就会跟着消费者的速度放慢。

### 结构化并发：用 JoinSet 和 TaskTracker 管好一群任务

先打个比方。

> **💡 生活比喻**
> 老师带一群学生出去活动，最怕“带队走了，还有人没归队”。稳妥的办法是手里拿一本**点名册**：每派出去一个学生，就记一笔；谁回来了，就划掉一笔；老师必须等到册子上全部划掉，才能带队离开。万一老师自己中途被叫走（相当于这本册子被扔掉），就先把所有没回来的学生叫停——不能留人在外面没人管。
>
> 对应到程序里：老师是你写的这个函数，学生是一个个**任务**，点名册就是 `JoinSet`。“对相关任务进行分组，并确保它们全部完成”，说的就是这件事。

这种写法叫**结构化并发（structured concurrency）**：把一群相关的任务圈在一个清楚的范围里一起管——出了这个范围，保证它们全部做完，不会有任务还留在后台没人管。

第 8 章讲过，`tokio::spawn` 会给你一只“遥控器”（`JoinHandle`）。任务一多，遥控器也多，得一只有一只地收好、等着。下面的代码演示两种省心的办法：

```rust
// ============================================================================
// 重点：JoinSet 是一本“任务点名册”，登记一批 spawn 出去的任务，还能随时往上加。
//   - spawn()：往册子上添一个新任务（它会还给你一个能中止这个任务的把手，叫 abort handle）
//   - join_next()：等到册子上任何一个任务做完，就把它的结果取回来
//                  （有点像 select!，但任务的数量不固定，可以随时增减）
//   - JoinSet 被扔掉（Drop）时：册子上所有还没做完的任务，自动全部中止（abort）
//
// 和以前的 spawn 写法比一比：以前 spawn 返回一个 JoinHandle（遥控器），得自己一只一只收好、去等；
// 用了 JoinSet，这一批任务由它统一管——册子被扔掉时，保证没有任务还在后台继续运行。
// ============================================================================

use tokio::task::JoinSet;
use tokio::time::{sleep, Duration};

async fn structured_concurrency() {
    // 新建一本空的点名册
    let mut set = JoinSet::new();

    // 一口气派出一批任务——每个任务负责处理一个 URL（网址）
    for url in get_urls() {
        set.spawn(async move {
            fetch_and_process(url).await
        });
    }

    // 把结果全部收齐（谁先做完先收谁，所以不保证是派出的先后顺序）
    // join_next()：交回“已经做完的任意一个任务”的结果；没做完的继续在后台跑
    let mut results = Vec::new();
    while let Some(result) = set.join_next().await {
        // result 是两层盒子：
        //   外层的 Ok / Err 问的是“这个任务自己平安跑完了吗”；
        //   内层的 Ok / Err 才是任务交回来的 Result。
        match result {
            Ok(Ok(data)) => results.push(data),    // → 任务平安跑完，而且成功了：把数据收下
            Ok(Err(e)) => eprintln!("Task error: {e}"), // → 任务平安跑完，但它交回来的是 Err（任务里的活出了错）
            Err(e) => eprintln!("Task panicked: {e}"),  // → 任务 panic 了，没能平安跑完
        }
    }

    // 走到这里，所有任务都做完了——没有任何任务还悬在后台
    println!("Processed {} items", results.len());
}

// ============================================================================
// TaskTracker（tokio-util 0.7.9+，也就是 0.7.9 及以后的版本）— 另一种结构化并发工具
// 它在 tokio-util 这个配套工具库里。
// 和 JoinSet 不同：它不关心任务交回来什么结果，只数“登记了多少个任务”，
//   并负责等它们全部做完。
// close() 之后，不能再往里添新任务；wait() 等所有已登记的任务做完。
// ============================================================================

use tokio_util::task::TaskTracker;

async fn with_tracker() {
    // 新建一块“人数计数板”
    let tracker = TaskTracker::new();

    for i in 0..10 {
        tracker.spawn(async move {
            sleep(Duration::from_millis(100 * i)).await; // 各个任务睡的时长不一样：第 i 个睡 100×i 毫秒
            println!("Task {i} done");
        });
    }

    tracker.close(); // → 关门：不再接收新任务
    tracker.wait().await; // → 等所有已登记的任务做完
    println!("All tasks finished");
}
```

> **📖 名词解释**
> - **`JoinSet`**：任务点名册。`spawn` 登记，`join_next()` 取回做完的结果；册子被扔掉（Drop）时，没做完的任务全部中止。
> - **`TaskTracker`**：`tokio-util`（tokio 的配套工具库）里的“人数计数板”：不收结果，只数任务，等它们全部做完。
> - **中止（abort）**：从外面把一个任务强行叫停。
> - **panic**：程序遇到处理不了的错误，停下正在做的事并报错。

**怎么选？** 要每个任务的结果，用 `JoinSet`；只关心“是不是都做完了”，用 `TaskTracker`。注意 `wait()` 等的是两件事同时满足：已经 `close()`，并且登记的任务全部做完，所以示例里先关门，再等。

**容易搞混的一点**：第 8 章说过，扔掉一只遥控器（`JoinHandle`），任务不会停。`JoinSet` 正相反：册子一被扔掉，上面没做完的任务全部叫停，不会有任务偷偷留在后台。

### 超时和重试：等太久就撤，失败了隔一会儿再试

先打个比方。

> **💡 生活比喻**
> 你打电话找同学问作业。响了很久没人接，你不会一直举着手机干等——心里数到第 5 声“嘟”就挂断，先去干别的。这就是**超时（timeout）**：事先定一个最长等待时间，到点就不等了。
>
> 没打通，你会过一会儿再打。要是对方正忙着，你一分钟打一次，只会添乱。聪明的做法是：第一次没通，等 1 分钟；还不通，等 2 分钟；再不通，等 4 分钟……每失败一次，等待时间翻一倍。这就是**指数退避（exponential backoff）**：“退避”是往后退一步，别逼太紧；“指数”是说等待时间一格一格翻倍地涨。
>
> 对应到程序里：打电话是程序去请求别人的服务，比如调用**外部 API**（别的程序给你用的“点单窗口”）；“数到第 5 声就挂断”是 5 秒的超时上限；“过一会儿再打”是**重试（retry）**。

代码里先是超时（`with_timeout`），后是重试（`retry_with_backoff`）。

```rust
// ============================================================================
// 重点：调用外部 API 必须加超时保护——永远不要无限期地等下去。
//   - timeout(dur, fut)：最多等 dur 这么久；时间一到，就强制取消 fut，返回 Err(Elapsed)
//     （Elapsed 的意思是“时间到了”）
//   - 指数退避重试：每失败一次，等待时间翻一倍，避免大家一起疯狂重试（重试风暴）
//
// 超时的时候，原 Future 是被直接取消的，它里面算到一半的结果拿不回来了，
// 你只能知道“超时了”这一件事。所以“超时”和“操作自己出的错”要分开处理。
// ============================================================================

use tokio::time::{timeout, sleep, Duration};

// --- 最简单的超时包装：给 fetch_data() 配一个 5 秒的闹钟 ---
async fn with_timeout() -> Result<Response, Error> {
    // 结果是两层盒子：外层的 Ok / Err 问“5 秒内做完了吗”，内层的才是操作自己的结果
    match timeout(Duration::from_secs(5), fetch_data()).await {
        Ok(Ok(response)) => Ok(response),       // → 5 秒内做完，而且成功：把回应交回去
        Ok(Err(e)) => Err(Error::Fetch(e)),      // → 操作自己失败了（原来的错误原样留着，方便查原因）
        Err(_) => Err(Error::Timeout),            // → 超时：内部结果已经被丢弃，只能报“超时”
    }
}

// --- 指数退避重试：用泛型写成，任何异步操作都能套进来 ---
// 参数 operation（类型 F）是一个“Future 工厂”，也就是闭包：
//   每次重试都调用一次 F()，造出一个新的 Future（因为上一次的 Future 可能已经被用掉了）
async fn retry_with_backoff<F, Fut, T, E>(
    max_attempts: u32,
    base_delay_ms: u64,
    operation: F,
) -> Result<T, E>
where
    F: Fn() -> Fut,                                     // F 每调用一次，就返回一个全新的 Future（像重新打一张“取餐小票”）
    Fut: std::future::Future<Output = Result<T, E>>,     // Future 做完给出的结果是 Result：成功是 T，失败是 E
    // 下面这条的意思：E 必须能变成文字（因为后面要用 {e} 把它打印出来）
    E: std::fmt::Display,
{
    let mut delay = Duration::from_millis(base_delay_ms); // 第一次等待的时间（初始延迟）

    // 第 1 次、第 2 次……一直试到第 max_attempts 次
    for attempt in 1..=max_attempts {
        match operation().await {  // → 调一次工厂，造一个新 Future，然后等它
            Ok(result) => return Ok(result), // → 成功了：直接把结果交回去，不再重试
            Err(e) => {
                if attempt == max_attempts {
                    eprintln!("Final attempt {attempt} failed: {e}");
                    return Err(e); // → 连最后一次都失败了：放弃，把错误交回去
                }
                eprintln!("Attempt {attempt} failed: {e}, retrying in {delay:?}");
                sleep(delay).await; // → 先睡一会儿，再重试
                delay *= 2;         // → 等待时间翻倍（指数退避）：100 毫秒 → 200 毫秒 → 400 毫秒 → ……
            }
        }
    }
    unreachable!() // 编译器需要这一行——上面的循环要么 return，要么一直循环下去，根本走不到这里
}

// 用法示例（这几行前面加了 //，表示暂时不运行，只是给你看写法）：
// let result = retry_with_backoff(3, 100, || async {      ← 最多试 3 次，第一次失败后等 100 毫秒
//     reqwest::get("https://api.example.com/data").await  ← 用 reqwest（一个发网络请求的库）取这个网址
// }).await?;                                               ← 结尾的 ?：出错了就把错误原样交给上一层
```

> **📖 名词解释**
> - **重试风暴（retry storm）**：一大群调用方同时失败，又同时拼命重试。对方被反复冲击，越忙越失败，越失败越重试。
> - **泛型（generic）**：带“空格”的代码模板，用的时候把具体类型填进去。`retry_with_backoff` 尖括号里的 `F`、`Fut`、`T`、`E` 就是四个空格，所以任何异步操作都能套进来。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数。这里的 `F` 像一台“小票打印机”，每调用一次，就造出一个新的 Future。
> - **`reqwest`**：一个 Rust 库，专门用来发网络请求（比如取一个网址的内容）。
> - **`unreachable!()`**：写给编译器看的一句话：“这一行走不到。”万一真的走到了，程序就会 panic。

**结果又是两层盒子**，道理和上一节的 `join_next()` 一样：外层管“等的过程”（有没有超时），内层管“事情本身”（成功还是失败）。

**为什么收的是“工厂”，不是 Future 本身？** 因为 Future 像取餐小票，用过了就不能再用，每重试一次都得重新打一张。

> **生产技巧——添加抖动**：上面的函数用的是纯指数退避。但在真正上线的环境里有个麻烦：许多**客户端**（调用别人服务的那一方程序）同时失败，之后又以一模一样的时间间隔一起重试——这叫**惊群效应（thundering herd）**。
>
> 办法是加一点随机的*抖动*（jitter）——例如，`sleep(delay + rand_jitter)`，其中 `rand_jitter` 是 `0..delay/4`，也就是从 0 到 `delay` 的四分之一之间随机取的一个数——用它把各家重试的时间分散开。

> **💡 生活比喻**
> 惊群效应就像下课铃一响，几百个人在同一秒冲向食堂的同一个窗口；窗口喊“一分钟后再来”，大家又都在同一秒回来。抖动就是让每个人随机多等一小会儿，人潮自然错开。

### 异步代码里的错误处理

异步给出错这件事添了几个新麻烦。同步代码里出了错，用 `?` 把错误交给上一层就行，一路看得清清楚楚。到了异步代码里，错误要往外传，会碰上三种新情况：

- **派出去的任务，造出一道“错误边界”**。用 `spawn` 派出去的任务，和你手上的代码是隔开的。它的错误要传到你手里，得先跨过这道边界；一跨，就容易丢东西。
- **超时把里面的错误多包了一层**。加了超时以后，错误被套在另一层里，要一层一层拆开看。
- **Future 跨过任务边界时，`?` 的用法变了**。有时一个 `?` 不够，得连写两个。

> **📖 名词解释**
> - **错误传播**：出了错以后，把错误一层一层交回给上面的人处理。
> - **`?` 操作符**：写在一句可能出错的语句后面。没出错，就把结果取出来，接着往下走；出了错，就把错误直接交回上一层，后面的代码都不再执行。
> - **`spawn`**：把一件异步的活交给运行时，让它去后台跑。你手里会拿到一个“遥控器”（`JoinHandle`）。
> - **错误边界（error boundary）**：错误从任务里面传到任务外面，必须经过的那道“门槛”。

**`thiserror` 和 `anyhow`：怎么挑？**

先打个比方。

> **💡 生活比喻**
> 一家店要记下每天出的岔子，有两种记法。
>
> - **固定格式的登记表**：岔子只分成几类（“发货超时”“货坏了”“送错地址”），一类一格。后面处理的人看一眼格子，就知道该找谁、怎么办。
> - **随手的记事本**：不管出了什么事，顺着写一句就行，比如“晚上接单失败，因为打印机没纸了”。人一看就明白，但没法按格子分类处理。
>
> 两种可以一起用：登记表是给别人查的；自己店里的事，抄到记事本上就行。
>
> 对应到程序里：登记表是 `thiserror` 定义的**类型化错误**，每一种错误都有明确的名目，别人能用 `match` 对号入座。记事本是 `anyhow` 的 `anyhow::Error`：不管什么错误都装进同一种盒子，这叫**类型擦除**。记事本上那句“接单失败，因为没纸了”，就是**错误链**：外层说的是“在干什么的时候出的错”，越往里越接近真正的原因。

> **📖 名词解释**
> - **库（library）**：写给别人用的工具包。crate（包）要么是一整个程序，要么就是一个库。
> - **应用程序**：你自己写的、能直接跑起来的整个程序。
> - **公共 API**：一个库对外公开的接口，也就是“别人可以调用的那一部分”。
> - **原型（prototype）**：为了快速试一个想法而写的临时版本。
> - **`.context()`**：`anyhow` 提供的方法，给一个错误加一句人看得懂的说明。
> - **变体**：枚举（“多选一”的盒子）里列出的每一种情况。

```rust
// ============================================================================
// 两个处理错误的工具，各管一摊：
//
// thiserror：适合在“库”和对外公开的接口（公共 API）里定义类型化错误。
//   #[derive(Error)]  让编译器自动替你写两样东西的实现：
//                     Display（怎么把错误打印成文字）
//                     和 std::error::Error（Rust 里表示“错误”的通用能力清单）。
//   #[from]           自动替你写好 From 转换，这样 ? 操作符就能自动把一种错误换成另一种类型。
//
// anyhow：适合“应用程序”和试验用的小样（原型），用的是类型擦除：
//   不管什么错误都装进同一种盒子里。
//   .context() 给错误链加上一句人看得懂的说明。
//   最后打印出来，是从外到里一环套一环的一段话。
// ============================================================================

// thiserror：给库和公共 API 定义“类型化错误”
// 下面枚举里的每一种情况（变体）都清清楚楚——调用的人可以针对某一种错误单独处理
use thiserror::Error;

#[derive(Error, Debug)]
enum DiagError {
    // #[error("...")] 写的是这种错误打印出来的样子，{0} 的位置填上里面装的那个值
    #[error("IPMI command failed: {0}")]
    Ipmi(#[from] IpmiError),  // #[from] 让 ? 自动把 IpmiError 换成 DiagError

    // {sensor}、{value}、{max} 的位置，分别填上同名的那个数据项
    #[error("Sensor {sensor} out of range: {value}°C (max {max}°C)")]
    OverTemp { sensor: String, value: f64, max: f64 },

    #[error("Operation timed out after {0:?}")]
    Timeout(std::time::Duration),

    #[error("Task panicked: {0}")]
    TaskPanic(#[from] tokio::task::JoinError), // spawn 出去的任务 panic 时，自动换成这一种
}

// anyhow：应用程序和原型里，用它处理错误最省事
// anyhow::Error 是个“什么都能装”的盒子：任何实现了 std::error::Error 的错误都能装进去
// .context()：在错误一路往外传的路上，加一句人看得懂的说明
use anyhow::{Context, Result};

async fn run_diagnostics() -> Result<()> {
    let config = load_config()
        .await
        .context("Failed to load diagnostic config")?;  // → 出错了：加一句“加载诊断配置失败”

    let result = run_gpu_test(&config)
        .await
        .context("GPU diagnostic failed")?;              // → 出错了：再加一句“GPU 诊断失败”

    Ok(())
}
// anyhow 最后打印出来的错误链（从最外层读到最里层）：
// "GPU diagnostic failed: IPMI command failed: timeout"
```

为什么这么挑？因为两边要面对的人不一样。

- **库是写给别人用的。** 别人拿到你的错误，常常要区别对待：“是超时，就再试一次；是过热，就报警”。所以错误必须有名目，能 `match`。例子里的 `DiagError` 就是这张登记表。
- **应用程序是写给自己用的。** 程序最外层通常只要把错误打印出来，给人看清楚。这时不用分类，一串“因为什么”越顺越好。例子里真正干活的 `run_diagnostics` 就用了 `anyhow`。

把两种工具怎么选，整理成一张表：

| crate（包） | 什么时候用 | 错误长什么样 | 怎么认出是哪一种 |
|-------|----------|-----------|----------|
| `thiserror` | 写库、写对外公开的接口（公共 API）时 | `enum MyError { ... }`（一个“多选一”的枚举，每种错误一个名目） | `match err { MyError::Timeout => ... }`（按名目对号入座） |
| `anyhow` | 写应用程序、命令行小工具（CLI）、脚本时 | `anyhow::Error`（类型擦除：什么错误都装进同一种盒子） | `err.downcast_ref::<MyError>()`（必要时再问一句：里面装的是不是原来那种错误） |
| 两个一起用 | 库对外用 `thiserror` 给出分好类的错误；应用程序拿 `anyhow` 把它包起来 | 两样好处都占到 | 库这一边错误有名目；应用这一边不用关心具体是哪一种 |

最后一行是常见的搭配：库那一头用 `thiserror` 把错误分好类；应用程序这一头不想一种一种处理，就用 `anyhow` 全包起来，出错时只看那一串说明。哪天真要分情况处理，再用 `downcast_ref` 问一句“里面装的是不是 `MyError`”，是的话就借来用。

**双 `?` 模式**：`tokio::spawn` 的结果要拆两层

用 `tokio::spawn` 派出一个任务，你会拿到一个 `JoinHandle`（第 8 章说过的“遥控器”）。对它 `.await`，等任务做完，你拿到的不是任务的结果本身，而是盒子套着盒子。

先打个比方。

> **💡 生活比喻**
> 你在网上订了东西（`spawn` 派出的任务），坐在家里等快递（`handle.await`）。拆的时候要分两层看：
>
> - **外层是快递箱。** 运输途中可能出岔子，比如接单的师傅干活时出了大乱子，当场撂挑子不干了（任务 panic 了）。这时你拿到的只是一张“出事通知”，叫 `JoinError`。
> - **内层是商品的包装。** 箱子平平安安送到了，打开一看，里面的东西可能是好的（`Ok`），也可能是坏的（`Err`）。这才是任务自己交回的结果。
>
> 所以 `handle.await??` 要拆两次：第一个 `?` 看箱子，第二个 `?` 看里面的东西。
>
> 对应到程序里：外层的 `Result` 是 `handle.await` 直接给你的；内层的 `Result` 是任务自己返回的。

```rust
// ============================================================================
// 核心概念：tokio::spawn 返回 JoinHandle<T>，T 是任务最后交回的值的类型。
//   - handle.await 的结果是 Result<T, JoinError>  —— 这是第一层 Result
//   - 如果 T 本身就是 Result<U, E>                 —— 这是第二层 Result
//   所以 handle.await?? 要写两个 ?：
//     第一个 ? 拆外层，处理 JoinError；第二个 ? 拆内层，处理任务交回的结果。
// ============================================================================

use thiserror::Error;
use tokio::task::JoinError;

#[derive(Error, Debug)]
enum AppError {
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("Task panicked: {0}")]
    TaskPanic(#[from] JoinError),
}

async fn spawn_with_errors() -> Result<String, AppError> {
    let handle = tokio::spawn(async {
        let resp = reqwest::get("https://example.com").await?; // → ? 把 reqwest 的错误往外传
        Ok::<_, reqwest::Error>(resp.text().await?)            // → 这里要写明类型（类型注解）
    });

    // 双 ? 模式：
    //   第一个 ?：拆外层，处理 JoinError（任务 panic → 变成 AppError::TaskPanic）
    //   第二个 ?：拆内层 Result（reqwest 错误 → 变成 AppError::Http）
    let result = handle.await??;
    Ok(result)
}
```

> **📖 名词解释**
> - **`JoinHandle`**：`spawn` 交回的“遥控器”。对它 `.await`，就是等任务做完，把结果取出来。
> - **`JoinError`**：等任务时拿到的“出事通知”：任务 panic 了，或者被叫停（取消）了。
> - **panic**：程序遇到处理不了的错误，停下正在做的事并报错。
> - **`reqwest`**：一个 Rust 库，专门用来发网络请求，比如访问一个网址。

两个 `?` 为什么能各自变成对应的错误？因为 `AppError` 用 `#[from]` 登记了两条换算规则：`JoinError` 换成“任务出事”，`reqwest::Error` 换成“HTTP 出错”。

容易踩的坑：`?` 少写一个不行。只拆一层，手里还是一个 `Result`，和函数声明的返回类型对不上，编译器不会让你通过。任务里那个 `Ok::<_, reqwest::Error>(...)` 也省不得：写明了错误类型，编译器才知道任务交回的 `Result` 里装的是哪一种错误。

**错误边界问题**：错误一过 `spawn` 的边界，来龙去脉就丢了

先打个比方。

> **💡 生活比喻**
> 你把一批材料交给外面的师傅加工（`spawn`），约好做完把成品寄回来。两位师傅的活都没做成，回执上却都只有三个字：“做不了”。
>
> - 甲师傅什么都没多写。你拿着回执干着急：是缺材料？机器坏了？还是哪一步出了岔子？
> - 乙师傅在回执上多写了一行：“磨边那一步卡住了，因为料太厚”。你一看就知道该补什么。
>
> 还有一种更糟的情况：连回执都没等到，只收到一句“师傅那边出事了”（任务 panic 了）。这时你至少希望，自己当初在快递单上写过备注：“这是乙师傅那批”。
>
> 对应到程序里：回执上多写的那一行，是任务**里面**加的 `.context("worker task failed")`；快递单上的备注，是**外面**等结果时给 `JoinError` 加的 `.context("worker task panicked")`。

```rust
// ============================================================================
// 错误要跨过 spawn 这道边界时，调用的人只知道“某个派出去的任务失败了”——
// 失败的那个任务里的变量名、调用栈、业务上下文，全都看不到。
// 解决办法：在任务里面（spawn 边界以内）加 .context()；
//           在外面等结果时，也给 JoinError 加上 .context()。
// ============================================================================

// ❌ 反例：错误的来龙去脉在 spawn 边界处丢了
async fn bad_error_handling() -> Result<()> {
    let handle = tokio::spawn(async {
        some_fallible_work().await  // → 返回 Result<T, SomeError>（一件可能失败的活）
    });

    // handle.await 的结果是 Result<Result<T, SomeError>, JoinError>
    // 要是失败了，只能看到 JoinError（一段 panic 信息）或 SomeError（没带业务上的说明）
    let result = handle.await??;
    Ok(())
}

// ✅ 正确做法：在 spawn 边界的里里外外都补上说明
async fn good_error_handling() -> Result<()> {
    let handle = tokio::spawn(async {
        some_fallible_work()
            .await
            .context("worker task failed")   // → 错误跨过 spawn 边界之前，先加一句说明
    });

    let result = handle.await
        .context("worker task panicked")??;  // → 给 JoinError 也加一句说明
    Ok(())
}
```

> **📖 名词解释**
> - **上下文（context）**：出错时的“周围情况”：当时在做什么、是哪一项任务、用的什么数据。业务上下文，就是和你程序要办的正事有关的那部分情况。
> - **调用栈**：出错那一刻，程序正在一层一层调用谁的记录。

为什么说明要加在两个地方？任务里面出了什么错，只有任务自己知道，所以这部分的说明必须在任务里写好，再跟着错误一起带出来。而 `JoinError` 只会在外面等结果时才拿到，给它的说明自然只能加在外面。

**超时错误**：包起来以后，还要留得住“这是超时”

`timeout()` 包住一个 Future 以后，结果也成了两层。先看比方。

> **💡 生活比喻**
> 你派助手去仓库查一个数据，同时给他限时 30 秒。结局只有三种：
>
> - 闹钟没响，助手拿着数据回来了。一切顺利。
> - 闹钟没响，助手空着手回来：“仓库锁门了，查不了。”事情失败了，好在原因他带回来了。
> - 闹钟响了，助手还没回来，你把他叫停了。你只知道“超时了”，他查到了哪一步、碰到了什么，你都不知道。
>
> 第三种就是“超时”：里面的事被直接取消，它原来的信息也跟着没了。所以你得自己记一笔“这是超时”，别把这条信息弄丢。
>
> 对应到程序里：助手是交给 `timeout()` 的那个 Future；闹钟是 30 秒的期限；第三种情况拿到的是 `Elapsed`，要把它换成你自己定义的错误类型。

```rust
// ============================================================================
// timeout() 的返回值是 Result<T, Elapsed>，Elapsed 是 tokio 的超时错误类型。
// 一旦超时，里面那件事（内部 Future）会被直接取消，它原来的错误信息也跟着丢了。
// 所以要明明白白地把 Elapsed 换成你自己定义的错误类型，把“这是超时”这条信息留住。
// ============================================================================

use tokio::time::{timeout, Duration};

async fn with_timeout_context() -> Result<String, DiagError> {
    let dur = Duration::from_secs(30);
    match timeout(dur, fetch_sensor_data()).await {
        Ok(Ok(data)) => Ok(data),                   // → 成功：照常交回数据
        Ok(Err(e)) => Err(e),                       // → 里面的事失败了：原样的错误照旧交回去
        Err(_) => Err(DiagError::Timeout(dur)),      // → 超时：换成自己的类型化错误
    }
}
```

> **📖 名词解释**
> - **`timeout()`**：tokio 的工具，给一件异步的活加上期限；到点还没做完，就取消它。
> - **`Elapsed`**：tokio 的超时错误类型，意思是“时间到了”。
> - **保留超时语义**：让调用的人能认出“这是一次超时”，而不是只看到一个笼统的失败。

为什么要自己换一次？`Elapsed` 是 tokio 的错误，不是你的。换成 `DiagError::Timeout(dur)` 以后，调用的人用 `match` 就能认出“这是超时”，按超时去处理。

### Tower：中间件模式

先打个比方。

> **💡 生活比喻**
> 把你的程序想成商场里一个**办业务的柜台**，柜台里的规矩（你的业务代码）你自己定。但有几件事，几乎每个柜台都想要：给每位客人限时，别让一个人占太久；限制每秒放进来多少人；记下谁来办过什么。
>
> 与其把这些规矩都写进柜台，不如在柜台外面套上几层“隔间”。请求从最外层一层一层往里穿，到了柜台办完事，回应再原路一层一层穿回去。每一层只管自己那一件事：最外面那层盯着“有没有超过 10 秒”，中间那层盯着“这一秒进来的人是不是太多了”。柜台里的代码，一个字都不用改。
>
> 对应到程序里：这些“隔间”就是**中间件**；请求从外往里穿、响应从里往外回的套法，叫**洋葱模型**——一层套一层，像个洋葱。

[Tower](https://docs.rs/tower) 这个 crate（包）定义了一个可以层层组合的 `Service` trait（能力清单）。它是 Rust 里写异步中间件的顶梁柱，`axum`、`tonic`、`hyper` 这些框架都在用它：

```rust
// ============================================================================
// Service trait 是 Tower 最核心的一张“能力清单”，规定一个服务会做两件事：
//   - poll_ready：问一句“你现在还能接新请求吗？”（背压、限流就靠它）
//   - call：把请求交给它处理，拿回一个 Future（将来给出结果：成功或失败）
//
// 关键在于：call 返回的 Future 类型是一个关联类型——
// 每个服务都可以有自己的 Future 类型；编译器在编译期就按具体类型各抄一份代码
// （单态化），运行时一点额外的开销都没有。
// ============================================================================

// Tower 的核心 trait（简化版）：
pub trait Service<Request> {
    type Response;
    type Error;
    type Future: Future<Output = Result<Self::Response, Self::Error>>;

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>>;
    fn call(&mut self, req: Request) -> Self::Future;
}
```

> **📖 名词解释**
> - **中间件（middleware）**：夹在“收到请求”和“处理请求”中间的一层，每个请求都要先经过它，比如记日志、限时、限流。
> - **横切关注点**：和具体业务无关、很多功能都用得上的通用事情。记日志、超时、速率限制都是。
> - **速率限制（限流）**：规定一小段时间里最多放行多少个请求。
> - **关联类型**：能力清单上留的一个空，谁来照着这份清单做，谁就把它填上自己的类型。
> - **单态化**：编译的时候，编译器为每一种填进来的具体类型各抄一份专用代码。
> - **`axum`、`tonic`、`hyper`**：都是 Rust 里做网络服务（网站后端这类程序）的工具，`hyper` 负责 HTTP 通信。

这张清单值钱的地方，是“每个服务可以有自己的 `Future` 类型”。要是大家都把 Future 装进同一种通用盒子，每次用都得先绕一步去查“真正的代码在哪”。现在类型在编译期（程序还没跑、编译器在检查菜谱的阶段）就定下来了，编译器直接生成专门的那一份代码，运行时一点额外开销都没有。这就是 Rust 常说的**零成本抽象**：写起来方便，跑起来却不比亲手写的高效代码慢。

中间件做的事，就是把一个 `Service` 包起来，给它添上**横切关注点**——记日志、加超时、限速率。被包在里面的业务逻辑，一个字都不用改：

```rust
// ============================================================================
// ServiceBuilder 把一层层中间件像洋葱那样套起来：
//   越靠外的 layer，越早碰到请求、越晚碰到响应。
//   这个例子里：请求从外往里穿：TimeoutLayer → RateLimitLayer → my_handler
//               响应原路返回：my_handler → RateLimitLayer → TimeoutLayer
// ============================================================================

use tower::{ServiceBuilder, timeout::TimeoutLayer, limit::RateLimitLayer};
use std::time::Duration;

let service = ServiceBuilder::new()
    .layer(TimeoutLayer::new(Duration::from_secs(10)))       // 最外层：超过 10 秒就算超时
    .layer(RateLimitLayer::new(100, Duration::from_secs(1))) // 中间层：每秒最多 100 个请求
    .service(my_handler);                                     // 最里面一层：你的业务代码
```

容易看反的一点：在 `ServiceBuilder` 里，**先 `.layer()` 的一层在最外面**。所以你写中间件的顺序，就是请求穿过它们的顺序。

**为什么这很重要**：如果你用过 ASP.NET 的中间件或者 Express.js 的中间件（一个是微软的网页开发框架，一个是 JavaScript 的网页开发框架），Tower 就是 Rust 里干同样一件事的东西。真正上线给人用的 Rust 服务，就是这样加上横切关注点的，而且不用把同一段代码复制来复制去。

### 练习：用工作池实现优雅关机

<details>
<summary>练习（点击展开）</summary>

**挑战**：写一个“任务处理器”。要求有这三样：

- 一个基于通道的**工作队列**：活一件一件排在那儿，等着 worker 来取；
- **N 个 worker**（干活的任务，可以想成 N 个工人）；
- 能按 Ctrl+C **优雅关机**：不是立刻撒手就走，而是先把手上的活干完再退。

worker 在退出之前，应该先做完正在进行的那件任务。

先自己想一想：关闭信号怎么让每一个 worker 都知道？worker 手里的活，怎么保证做完再走？想好了再看答案。

<details>
<summary>参考答案</summary>

> **💡 生活比喻**
> 一家小工厂要关门了，看看大家怎么收尾：
>
> - **工作队列**是一条只有 100 个格子的传送带（`mpsc` 通道）。派活的人往上面放单子；格子放满了，他就得等一等。这就是背压。
> - **关闭信号**是门口的公告牌（`watch` 通道）。老板在牌子上写“关门”，每个工人抬头都能看见。
> - 传送带的取货口只挂了**一把钥匙**（`Mutex`）。4 个工人（worker）都要从那儿取单子，但同一时刻只能有一个人拿着钥匙、站在取货口。他要么取到一张新单子，要么看到公告牌换了，然后就离开取货口，钥匙自动挂回去，回座位慢慢干活。
> - 站在取货口的工人同时盯着两处：“来新单子了吗？”“公告牌换了吗？”哪一处先有动静，就先管哪一处。这就是 `select!`。
> - 工人看到“关门”的公告，就不再取新单子。手头正在做的那张，会先做完，然后才走人。
> - 老板（`main`）站在门口，等 4 个人都走了，才锁门。
>
> 对应到程序里：派活的是 `main`；传送带是 `mpsc` 通道；公告牌是 `watch` 通道；取货口是接收端，钥匙是 `Mutex`；让 4 个工人共用同一个取货口的，是 `Arc`（几个人共用一件东西）；工人是 `tokio::spawn` 出来的任务；老板“等大家都走了”，就是拿着每个工人的遥控器（`JoinHandle`）一个一个 `.await`。

```rust
// ============================================================================
// 整体设计，一共四样零件：
//   1. 容量为 100 的 mpsc 通道，当“有界工作队列”（放满了，提交的人要等一等，这就是背压）
//   2. watch 通道，用来向所有 worker 广播关闭信号
//   3. 用 Arc<Mutex<Receiver>> 包住接收端：多个 worker 共用同一个接收端，
//      但同一时刻只许一个在用
//   4. 每个 worker 在 select! 里同时等两件事：新工作、关闭信号
//
// 关机的顺序：提交工作 → 按 Ctrl+C → shutdown_tx.send(true) →
// 各个 worker 不再接新工作 → 做完手上的工作项 → break 跳出循环 → 等所有 join handle
// ============================================================================

use tokio::sync::{mpsc, watch};
use tokio::time::{sleep, Duration};

struct WorkItem { id: u64, payload: String }

#[tokio::main]
async fn main() {
    // 工作队列：容量 100，自带背压
    let (work_tx, work_rx) = mpsc::channel::<WorkItem>(100);
    // 关闭信号：一开始是 false（还没关门）
    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    // 多个 worker 要共用同一个接收端——用 Arc<Mutex<...>> 包起来：
    // Arc 让大家共用，Mutex 保证同一时刻只有一个在用
    let work_rx = std::sync::Arc::new(tokio::sync::Mutex::new(work_rx));

    let mut handles = Vec::new();
    for id in 0..4 {  // → 启动 4 个 worker
        let rx = work_rx.clone();           // → 克隆 Arc：大家共用同一份，不是复制数据
        let mut shutdown = shutdown_rx.clone(); // → 每个 worker 各拿一个 watch 接收端
        handles.push(tokio::spawn(async move {
            loop {
                // 下面这对花括号圈出一小块地方：在里面拿钥匙、等新工作或关闭信号，
                // 一出花括号就把钥匙还回去
                let item = {
                    let mut rx = rx.lock().await; // → 等钥匙（等的时候不会卡住线程）
                    tokio::select! {
                        item = rx.recv() => item,   // → 这边先有动静：新工作到了
                        _ = shutdown.changed() => { // → 这边先有动静：关闭信号的值变了（下面再看是不是 true）
                            if *shutdown.borrow() { None } else { continue }
                        }
                    }
                }; // 走到这里钥匙自动还回去（拿着钥匙的 guard 离开了花括号）
                match item {
                    Some(work) => {
                        println!("Worker {id}: processing {}", work.id);
                        sleep(Duration::from_millis(200)).await; // → 假装在干活：睡 200 毫秒
                    }
                    None => break, // → 通道关了、关闭信号也收到了：跳出循环
                }
            }
        }));
    }

    // 提交 20 个工作项
    for i in 0..20 {
        let _ = work_tx.send(WorkItem { id: i, payload: format!("task-{i}") }).await;
        sleep(Duration::from_millis(50)).await; // 每件隔 50 毫秒：模拟断断续续地提交
    }

    // 等用户按 Ctrl+C：发出关闭信号，再等所有 worker 收工
    tokio::signal::ctrl_c().await.unwrap();
    shutdown_tx.send(true).unwrap();
    for h in handles { let _ = h.await; } // → 一个一个等，直到所有 worker 都退出
    println!("Shut down cleanly.");
}
```

> **📖 名词解释**
> - **工作池（worker pool）**：一组干同样活的 worker，一起从同一个队列里领活。
> - **优雅关机（graceful shutdown）**：不硬把任务掐掉，而是举一块“该收工了”的牌子，让任务把手头的活干完再退出。
> - **`Arc`**：几个人共用一件东西，上面记着“现在有几人在用”，最后一个走的人负责关灯。
> - **`Mutex`**：一间一次只能进一个人的房间：进去拿钥匙（加锁），出来把钥匙还回去（解锁）。Tokio 的 `Mutex`，等钥匙的时候不会卡住线程。

答案里最值得学的，是**拿钥匙的时机**。锁只在那对花括号里握着，也就是 worker 等着取活的那一小会儿。取到活、走出花括号，钥匙就还回去了。后面“干活”的 200 毫秒，钥匙不在他手里，另外 3 个 worker 照样能来取活。要是把干活的代码也放进花括号里，就变成一个人干活、三个人干等，工作池白设了。

</details>
</details>

> **关键要点——生产模式**
> - 用 `watch` 通道配合 `select!`，来协调优雅关机
> - 有界通道（`mpsc::channel(N)`）自带**背压**：缓冲区满了，发送的人会被挡住，停下来等
> - `JoinSet` 和 `TaskTracker` 提供**结构化并发**：把一组任务放在一处，方便追踪、终止和等待
> - 网络操作永远要加超时：`tokio::time::timeout(dur, fut)`
> - Tower 的 `Service` trait 是生产级 Rust 服务里标准的中间件模式

> **另请参阅：** [第 8 章 — Tokio 深入探讨](ch08-tokio-deep-dive.md) 讲通道和同步原语；[第 12 章 — 常见陷阱](ch12-common-pitfalls.md) 讲关机期间的取消风险

***
