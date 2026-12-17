## 练习

这一章是动手练习：题目告诉你“要做什么”，你照着要求把程序写出来。每道题下面都折叠着一份 🔑 参考答案。建议你先自己试着写，写不出来，或者写完了想对照一下，再点开看。

这几道题里会反复出现下面几个词，先认一认：

> **📖 名词解释**
> - **异步（async）**：发起一件事之后不站在原地干等，等它有结果了再回来处理。
> - **Future**：取餐小票，一张代表“将来才会有结果的事”的票。
> - **`tokio`**：最流行的 Rust 异步运行时（Runtime）。运行时是负责催单的服务台：不停地推动异步任务往前走。
> - **任务（task）**：交给运行时去推进的一件异步工作。每个任务背后都是一张“取餐小票”（Future）。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。
> - **`.await`**：在这里等结果。没好之前，先让出工人去干别的，等有动静了再回来接着做。
> - **并发（concurrency）**：一个工人在几件事之间来回切换，看起来像同时做。题目里说的“同时处理多个客户端”“最多 5 个并发请求”，说的都是它。
> - **`tokio::spawn`**：把一件异步工作交给运行时，让它变成一个独立的任务，在后台跑起来。

### 练习 1：异步（async）Echo 服务器

要做的程序：一个能**同时处理多个客户端**的 TCP 回显服务器。

**Echo** 是“回声”的意思，所以 Echo 服务器也叫**回显服务器**。它的规矩只有一条：客户端发来什么，就原样发回什么。

先打个比方。

> **💡 生活比喻**
> 把服务器想成一个客服中心。前台只干一件事：守着电话，等它响。每接进来一路电话，前台就把这路电话交给一位客服，自己马上回过头去等下一通。客服接过电话以后，也只干一件事：听对方说一句，就照原样重复一句。对方挂断了，这位客服才收工。
>
> 对应到程序里：一直开着、等人来连的程序叫**服务器**；主动打过来的那一方叫**客户端**；接通的一路电话，是一个 **TCP 连接**；前台守着电话，是服务器在**监听**；一位客服，是程序里一个独立的**任务**。所以参考答案里最要紧的想法只有一句：**每来一个连接，就派一个任务专门照顾它。**

**要求**：
- 监听 `127.0.0.1:8080`：守在这个地址上，等客户端来连接
- 接受连接并回显每一行：客户端每发来一行，就原样写回去一行
- 优雅地处理客户端断开连接：对方挂断了，服务器不能出错，也不能卡住
- 在客户端连接/断开时打印日志：有人连上来、有人断开时，都在屏幕上留一行记录（这就是“打印日志”）

> **📖 名词解释**
> - **服务器 / 客户端**：服务器是一直开着、等人来连的程序；客户端是主动去连它的程序。
> - **TCP**：两个程序在网络上说话时常用的一种规矩（叫“协议”）。按它接通的那条线路，就是 **TCP 连接**。
> - **`127.0.0.1` 和端口 `8080`**：`127.0.0.1` 这个地址代表“这台电脑自己”，不是别的机器；`8080` 是**端口**，相当于同一台电脑上不同程序用的门牌号。两样用冒号连起来，写成 `127.0.0.1:8080`。
> - **监听（listen）**：守在一个地址和端口上，等别人来连接。

<details>
<summary>🔑 参考答案</summary>

看代码时带着两个问题：前台怎样才能一边等新电话、一边不耽误已经接进来的电话？客服怎样知道对方已经挂断了？

```rust
// ============================================================================
// 异步 Echo 服务器 — 这段代码想让你记住的几个要点
// ============================================================================
// 这个练习演示 tokio 最基本的并发做法：每来一个 TCP 连接，就为它开一个独立的任务。
//
// 关键 API（API：别人写好、留给你直接调用的一批函数）：
//   TcpListener::bind().await  — 异步地“占好门牌号”（绑定端口）；等的时候不会卡住线程
//   listener.accept().await    — 异步地等新连接进来
//   tokio::spawn(async {})     — 把“照顾这个连接”的那段逻辑交给运行时（runtime），让它和别的连接并发执行
//   socket.into_split()        — 把连接拆成“读的一半”和“写的一半”，免得两边抢着借用同一个东西
//   BufReader::new(reader)     — 攒够一行再读（按行缓冲读取），少去麻烦操作系统（少做系统调用）
//   reader.read_line().await   — 异步地读一行；数据还没到的时候，只让当前任务先停下（挂起）
//   writer.write_all().await   — 异步地把数据写回去
//
// 为什么这样设计：每个连接 spawn（派出去）一个任务，是最直观的并发模型（组织“同时做多件事”的办法）。
// tokio 的任务很“轻”：每个只占几 KB 的栈空间（栈：程序手边的“文具盒”，拿取快、空间小）。
// 所以同时撑起数千个并发连接，也不费劲。

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 绑定（守）在 127.0.0.1:8080 这个地址上。await 的意思是：等绑定真的做完了，再往下走
    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    println!("Echo server listening on :8080");

    loop {
        // accept() 交给你两样东西：TcpStream（这条接通的连接，收发数据都靠它）和 SocketAddr（对方的地址）
        // 还没有新连接时，这个 Future 的回答是 Pending（“还没好”），它会把线程让出来，不占着工人
        let (socket, addr) = listener.accept().await?;
        println!("[{addr}] Connected");

        // spawn 把下面这段 async 代码（一个闭包）的 Future 交给 tokio 运行时，让它当一个独立的任务去跑
        // async move 里的 move：把 socket 和 addr 的所有权一起搬进新任务（交出去以后，外面就不能再用）
        // 这个任务和上面的 accept 循环是并发的，谁也不挡谁
        tokio::spawn(async move {
            // into_split() 把一条 TcpStream 拆成两个独立的部分：读的一半、写的一半
            // 必须拆，因为后面要同时拿着 reader 和 writer
            let (reader, mut writer) = socket.into_split();
            let mut reader = BufReader::new(reader);
            let mut line = String::new();

            loop {
                line.clear(); // 把 String 清空接着用，不用每一轮都重新申请一块内存
                match reader.read_line(&mut line).await {
                    Ok(0) => {
                        // read_line 读到了 0 个字节：对方已经把连接关了（EOF）
                        println!("[{addr}] Disconnected");
                        break;
                    }
                    Ok(_) => {
                        print!("[{addr}] Echo: {line}");
                        // write_all 保证把数据一个不落全写完（它会处理好“只写进去一部分”的情况）
                        if writer.write_all(line.as_bytes()).await.is_err() {
                            println!("[{addr}] Write error, disconnecting");
                            break;
                        }
                    }
                    Err(e) => {
                        eprintln!("[{addr}] Read error: {e}");
                        break;
                    }
                }
            }
        });
    }
}
```

> **📖 名词解释**
> - **`#[tokio::main]`**：写在 `main` 上面的一个标注。它会先启动 tokio 运行时，再把 `async main` 变成一个任务，交给运行时去跑。
> - **`Pending`**：Future 被问“好了吗”时的一种回答，意思是“还没好”。
> - **挂起（suspend）**：让当前这个任务先停下，工人（线程）去干别的；等有结果了再回来接着做。
> - **阻塞（block）**：站在原地死等，还占着工人不放。挂起和阻塞的区别就在这儿：一个放手，一个不放手。
> - **EOF（End Of File，“到头了”）**：在这段代码里，意思是对方已经把连接关了，后面不会再读到东西。
> - **系统调用（system call）**：程序开口请操作系统帮忙做一件事，比如收网络数据。每请一次都要费点时间，所以能少请就少请。
> - **缓冲区（buffer）**：先攒一攒再处理的一小块地方。`BufReader` 就是攒够一行再交给你。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。
> - **栈空间**：栈是程序手边的“文具盒”，拿取快、空间小、用完即收。

回头对照比方：`main` 里那个 `loop` 加上 `accept().await`，是一直守着电话的前台；`tokio::spawn` 每派出去一次，就多一位客服。

</details>

---

### 练习 2：带并发限制的 URL 抓取器

题目的要求就一句话：并发抓取 URL 列表，最多 5 个并发请求。

先解释两个词。**URL** 就是网址。**抓取**的意思是：程序按照网址，把上面的内容取回来。这次可以同时抓很多个，但有一条限制：同一时间最多只能有 5 个请求在路上。

先打个比方。

> **💡 生活比喻**
> 一个厨师同时照看 5 口锅。订单再多，灶台上同一时刻也只能开 5 口锅。哪口锅先熟，就先把那道菜端出去；锅一空出来，马上把下一道菜下进去。所以端菜的顺序不一定和点单的顺序一样，可灶台上的锅从来不会超过 5 口。
>
> 对应到程序里：一张张订单是 URL；灶上的每口锅，是一个正在进行的请求（也就是一个 Future，取餐小票）；“最多 5 口锅”，就是“最多 5 个并发请求”；“哪口先熟先端”，是“哪个请求先做完，就先交出谁的结果”。

> **📖 名词解释**
> - **URL**：网址，比如一个网页的地址。
> - **请求（request）**：你的程序发给网站的一句话，比如“把这个页面给我”。
> - **Stream**：异步版的迭代器，也是一条传送带，每次吐出一个元素；不一样的是，吐出下一个元素之前可能要等一等。
> - **`futures`**：一个 crate（包），装着处理 Future 和 Stream 的常用工具。代码里的 `StreamExt` 就来自它。
> - **`reqwest`**：一个 crate（包），专门用来发网络请求。

<details>
<summary>🔑 参考答案</summary>

看代码时带着两个问题：怎样保证“同时在路上的不超过 5 个”？怎样让做完的请求马上补位？

```rust
// ============================================================================
// 带并发限制的 URL 抓取器 — 这段代码想让你记住的几个要点
// ============================================================================
// 这个练习演示怎样用 Stream（异步版的迭代器，一条“传送带”）来控制并发数量，
// 而不是自己去手动管理 Semaphore（信号量）。
//
// 关键 API：
//   stream::iter(urls)         — 把 Vec（一个列表）变成 Stream；它很“懒”，要一个才给一个
//   .map(|url| async {})       — 把每个 URL 变成一个异步闭包，得到一个 Future（取餐小票）
//   .buffer_unordered(5)       — 同时催（轮询）最多 5 个 Future；哪一个先做完，就先交出谁的结果
//   .collect().await           — 把整条 Stream 走完，所有结果收进一个 Vec
//
// 为什么这样设计：buffer_unordered 是限制并发的“声明式”做法（声明式：你只说“最多 5 个”，
// 怎么排队不用你管）。它里面有一块最多放 N 个 Future 的缓冲区；只要有一个 Future 做完了，
// 就马上从前面（上游）再拿下一个元素来补上空位。
// 这比手动的 Semaphore::acquire（自己去领许可）更简洁，也不会犯“忘记归还许可”的错。
//
// 什么时候选哪个：
//   buffer_unordered → 适合 Stream（按顺序排出 Future 的一串东西）
//   Semaphore        → 适合各自独立 spawn 出去的任务（它们排不成一条 Stream）
//   不要把两者混在一起，去实现同一个限制目标。

use futures::stream::{self, StreamExt};

async fn fetch_urls(urls: Vec<String>) -> Vec<Result<String, String>> {
    let results: Vec<_> = stream::iter(urls)
        .map(|url| {
            async move {
                println!("Fetching: {url}");

                // reqwest::get 返回一个 Result：Ok 里是 Response（网站给的回话），Err 是 Error（出错）
                // 这里有“两层” Result：外层管网络出错，内层管读取响应体（回话里真正的内容）出错
                match reqwest::get(&url).await {
                    Ok(resp) => match resp.text().await {
                        Ok(body) => Ok(body),
                        Err(e) => Err(format!("{url}: {e}")),
                    },
                    Err(e) => Err(format!("{url}: {e}")),
                }
            }
        })
        .buffer_unordered(5) // ← 核心：同一时刻最多有 5 个请求一起进行
        .collect()           // 等所有 Future 都做完，再把结果收齐
        .await;

    results
}
```

> **📖 名词解释**
> - **轮询（poll）**：催单，问一句“好了吗？”
> - **`Result`**：一次操作的成功或失败（`Ok` / `Err`）。这段代码里有两层：外层管“网络出错”，内层管“读取内容出错”。
> - **响应（Response）/ 响应体（body）**：网站回给你的那份回话，叫响应；回话里真正装着的内容，叫响应体。
> - **惰性（lazy）**：不催不动手。要一个元素，它才现做一个。
> - **声明式**：你只说清楚要什么（“最多 5 个”）；怎么排队、怎么补位，由工具替你完成。

对照比方：`.buffer_unordered(5)` 就是“灶台上最多 5 口锅”；`.collect()` 是等所有的菜都端出来，再一起装进一个列表。

</details>

---

### 练习 3：带工作池的优雅关闭（graceful shutdown）

这次要做一个任务处理器，它得同时做到下面三条：

- 基于 channel 的工作队列：任务先放进一条通道（channel）里排好队，等着被领走
- N 个 worker 从队列中消费任务：派出 N 个 worker（干活的工人），各自从队列里取任务来做
- 按 Ctrl+C 触发优雅关闭：停止接受新任务，完成进行中的工作后退出

先打个比方。

> **💡 生活比喻**
> 一家奶茶店。前台只管接单，把订单一张张放到传送带上；店里的几位店员从传送带上取单、做茶。到了打烊时间，经理在公告板上贴出“停止接单”。前台看到后，不再接新单；每位店员把手头正在做的那杯做完，然后下班。没有谁会把做到一半的茶倒掉。
>
> 对应到程序里：传送带是 **channel**（通道：一头送，一头收），上面的订单是任务；店员是 **worker**，一组店员合起来叫**工作池**；公告板是另一种通道 `watch`，专门贴“该收工了”；“做完手头的再走”，就是**优雅关闭（graceful shutdown）**。

> **📖 名词解释**
> - **工作队列**：排着队、等着处理的任务清单。
> - **生产者 / 消费者**：往队列里放任务的一方，叫生产者；从队列里取走任务、处理掉的一方，叫消费者。这个“取走并处理”的动作，就叫**消费**。
> - **worker（工人）**：程序里领任务、干活的那个角色。
> - **工作池（worker pool）**：一组等着领活干的 worker。
> - **Ctrl+C**：同时按下键盘上的 Ctrl 键和 C 键，是让程序停下来的常用办法。
> - **优雅关闭（graceful shutdown）**：不硬把任务掐掉，而是让任务把手头的活干完再退出。

<details>
<summary>🔑 参考答案</summary>

答案里有两位主角：一条派活的 `mpsc` 通道，和一块写“该收工了”的 `watch` 通道。看代码时，先找到这两样东西，再顺着开头注释里的“关闭流程”四步走一遍。

```rust
// ============================================================================
// 带工作池的优雅关闭 — 这段代码想让你记住的几个要点
// ============================================================================
// 这个练习演示两个在正式项目里很常用的关键做法：(1) mpsc 工作队列 (2) watch channel 优雅关闭。
//
// 关键 API：
//   mpsc::channel(100)    — 多个发送方、一个接收方的通道，缓冲区能放 100 条
//   watch::channel(false) — 一个发送方、多个接收方，只保留最新的那个值
//   tokio::select!        — 同时等着几个异步操作，哪个先准备好就执行哪个
//   shutdown.changed()    — 等 watch 里的值变了，来通知我
//   producer.abort()      — 强行取消生产者任务
//
// 架构设计（谁连着谁）：
//   ┌──────────┐    mpsc     ┌──────────┐
//   │ Producer │ ──────────> │ Worker 0 │
//   │  (tx)    │             │ Worker 1 │
//   └──────────┘             │ Worker 2 │
//        │                   │ Worker 3 │
//        │ watch             └──────────┘
//        ▼                        ▲
//   ┌──────────┐                  │
//   │ Shutdown │──────────────────┘
//   │  (tx)    │   watch clone
//   └──────────┘
//
// 关闭流程（打烊的四步）：
//   1. 按下 Ctrl+C，程序执行 shutdown_tx.send(true)
//   2. 每个 Worker 里的 select! 发现 shutdown.changed() 有动静了
//   3. Producer 被 abort() 强行取消
//   4. Worker 做完当前这件任务后退出（recv() 返回 None，就是它该走的信号）

use tokio::sync::{mpsc, watch};
use tokio::time::{sleep, Duration};

struct WorkItem {
    id: u64,
    payload: String,
}

#[tokio::main]
async fn main() {
    // mpsc channel（多个人往里放、一个人取的通道）：Producer 往里放任务，Worker 从里取任务
    let (work_tx, work_rx) = mpsc::channel::<WorkItem>(100);
    // watch channel（只留最新一条通知的通道）：把“该收工了”的信号广播给所有 Worker
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    // 派出 4 个 Worker
    let mut worker_handles = Vec::new();
    // 用 Arc<Mutex> 把接收端包起来，这样几个 Worker 就能共用它
    // 注意：这里用的是 tokio::sync::Mutex（异步版的锁），因为这把锁要一直拿在手里，中间还要跨过 .await
    let work_rx = std::sync::Arc::new(tokio::sync::Mutex::new(work_rx));

    for id in 0..4 {
        let rx = work_rx.clone();
        let mut shutdown = shutdown_rx.clone(); // 每个 Worker 各拿一份，各自订阅关闭信号
        let handle = tokio::spawn(async move {
            loop {
                // select! 同时等两件事，哪件先发生就先办哪件：
                //   1. 新任务到了（rx.recv()）
                //   2. 关闭信号来了（shutdown.changed()）
                let item = {
                    let mut rx = rx.lock().await; // 先拿到锁（进房间、拿钥匙），才能调用 recv()
                    tokio::select! {
                        item = rx.recv() => item,
                        _ = shutdown.changed() => {
                            // changed() 返回以后，再看一眼现在的值
                            if *shutdown.borrow() { None } else { continue }
                        }
                    }
                };

                match item {
                    Some(work) => {
                        println!("Worker {id}: processing item {}", work.id);
                        sleep(Duration::from_millis(200)).await; // 假装在干一件要等的事（模拟 I/O 工作）
                        println!("Worker {id}: done with item {}", work.id);
                    }
                    None => {
                        // recv() 返回 None，说明所有发送端（Sender）都被扔掉了，通道已经关闭
                        println!("Worker {id}: channel closed, exiting");
                        break;
                    }
                }
            }
        });
        worker_handles.push(handle);
    }

    // Producer（派活的一方）：一共提交 20 个工作项，每两个之间隔 50 毫秒，模仿任务陆续到来的快慢
    let producer = tokio::spawn(async move {
        for i in 0..20 {
            let _ = work_tx.send(WorkItem {
                id: i,
                payload: format!("task-{i}"),
            }).await;
            sleep(Duration::from_millis(50)).await;
        }
    });

    // 等用户按下 Ctrl+C（各种操作系统上都能用：Unix 系统上它叫 SIGINT 信号，Windows 上就是 Ctrl+C）
    tokio::signal::ctrl_c().await.unwrap();
    println!("\nShutdown signal received!");

    // 发出关闭信号：watch::send 会通知所有订阅的人
    shutdown_tx.send(true).unwrap();

    // 强行取消 Producer（防止它继续往里塞新任务）
    producer.abort();

    // 等所有 Worker 都做完手头的任务、退出为止
    for handle in worker_handles {
        let _ = handle.await;
    }
    println!("All workers shut down. Goodbye!");
}
```

> **📖 名词解释**
> - **`mpsc`**：多个生产者、一个消费者的通道。例子里它的缓冲区（传送带上的格子）最多放 100 条消息。
> - **`watch`**：只留最新一条通知的通道，像一块公告板：谁想看，抬头看到的就是最新那条。
> - **`tokio::select!`**：一个宏（会写代码的代码）。它让一个任务同时等几件事，哪件先有结果就先办哪件。
> - **订阅者**：登记过“有新通知请告诉我”的那一方。
> - **跨平台**：不管用哪种操作系统都行。在 Unix 系统上，“按下 Ctrl+C”这件事的正式名字叫 `SIGINT`。
> - **I/O**：输入/输出（Input/Output），指和外面打交道的事，比如读文件、收发网络数据。

对照比方：往传送带上放单的前台，是 `producer` 这个任务；写公告板的，是 `shutdown_tx`；四个 Worker 任务，就是四位店员。

</details>

---

### 练习 4：从头构建一个简易异步 Mutex

题目的要求：用 channel（通道）来实现一个异步感知的互斥体，不使用 `tokio::sync::Mutex`。

**互斥体**就是 **Mutex**，中文叫互斥锁：一间一次只能进一个人的房间。进去拿钥匙（加锁），出来把钥匙还回去（解锁）。**异步感知**是说，这把锁懂得给异步任务让路：等锁的时候，只让任务先停下，不卡住线程。

*提示*：使用带 1 个许可的 `tokio::sync::Semaphore` 来序列化访问。这句话的意思是：用 `tokio::sync::Semaphore`（信号量）来做，并且只给它 1 个许可。这样大家就只能排成一队、一个一个地访问。这就叫“序列化访问”。

先打个比方。

> **💡 生活比喻**
> 一间只有一把钥匙的储物间。想进去放东西、拿东西，得先到门口领钥匙；用完了，把钥匙还回挂钩。钥匙只有一把，所以同一时刻房间里最多只有一个人。
>
> 领钥匙时还有一条规矩：钥匙要是不在，你不用堵在门口干等，留一句“钥匙回来叫我”就先去干别的；钥匙一还回来，就有人来叫你。
>
> 对应到程序里：储物间是要保护的数据；那把唯一的钥匙，是信号量里的**那 1 个许可**；“钥匙回来叫我”，就是异步等待：只让任务先停下（挂起），不卡住线程。

> **📖 名词解释**
> - **`tokio::sync::Semaphore`（信号量）**：一叠号码牌，总共 N 张。拿到牌的任务才能干活，做完把牌还回去。这里只有 1 张，所以它就像一把锁。
> - **许可（permit）**：信号量里的那张号码牌。

<details>
<summary>🔑 参考答案</summary>

答案的思路是：不做“站在门口死等”的锁，而是用信号量发许可。看代码时盯住三样东西：装数据的 `UnsafeCell`、只发一张许可的 `Semaphore`、把许可攥在手里的 `SimpleGuard`。

```rust
// ============================================================================
// 简易异步 Mutex 实现 — 这段代码想让你记住的几个要点
// ============================================================================
// 这个练习带你看看异步 Mutex 的里面是怎么回事：
// 它用 Semaphore（信号量）的“许可”来管排队，代替那种“站在门口死等”的阻塞式锁。
//
// 关键 API 与类型：
//   UnsafeCell<T>        — 一个最底层的收纳盒：它允许里面的数据绕过 Rust 的借用检查
//                          （安不安全，得靠外面的代码自己保证）
//   Semaphore::new(1)    — 只有 1 个许可的信号量，效果就相当于“一把锁”
//   acquire_owned()      — 异步地领许可；领到的东西叫 OwnedSemaphorePermit
//   OwnedSemaphorePermit — 守 RAII 规矩的许可：被扔掉（drop）时，自动把许可还回去
//
// 设计原理：
//   1. Semaphore(1) 保证同一时刻只有一个任务拿着许可 → 一次只进一个人（互斥访问）
//   2. acquire_owned() 是异步的 → 等锁的时候不会卡住线程
//   3. OwnedSemaphorePermit 装在 SimpleGuard 里 → 把 guard（看守）一扔掉（drop），锁就开了
//   4. UnsafeCell 提供“内部可变性” → 绕过借用检查；并发安全要由写程序的人自己保证
//
// 为什么不用 std::sync::Mutex？
//   std::sync::Mutex::lock() 是阻塞调用，会把整个线程卡住。
//   在异步代码里，卡住一个线程，等于把这条线程上的所有其它任务也一起卡住。
//   异步 Mutex 靠 Semaphore，把“干等”变成“当前任务先停下（挂起）”，线程不会被卡住。

use std::cell::UnsafeCell;
use std::sync::Arc;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

pub struct SimpleAsyncMutex<T> {
    data: Arc<UnsafeCell<T>>,       // 被保护的数据（用 Arc 包着，好让多个线程共用）
    semaphore: Arc<Semaphore>,      // 用信号量来实现“一次只进一个人”（容量为 1）
}

// SAFETY: 这是在向编译器打包票：对 T 的访问已经被信号量排成了“一个一个来”（同一时刻最多 1 个许可），
// 所以把它交给别的线程（Send）、让几个线程共用（Sync），都是安全的。
unsafe impl<T: Send> Send for SimpleAsyncMutex<T> {}
unsafe impl<T: Send> Sync for SimpleAsyncMutex<T> {}

// SimpleGuard 是守 RAII 规矩的 guard（看守）：它在的时候，你独占这间房；它被扔掉（drop）时，锁自动打开
pub struct SimpleGuard<T> {
    data: Arc<UnsafeCell<T>>,
    _permit: OwnedSemaphorePermit, // guard 被扔掉时，这份许可跟着一起被扔掉，自动还给信号量
}

impl<T> SimpleAsyncMutex<T> {
    pub fn new(value: T) -> Self {
        SimpleAsyncMutex {
            data: Arc::new(UnsafeCell::new(value)),
            semaphore: Arc::new(Semaphore::new(1)), // 1 = 只有一张许可，也就是互斥
        }
    }

    /// 异步地拿锁。如果锁正被别人拿着，当前任务先停下（挂起），等到有许可为止。
    pub async fn lock(&self) -> SimpleGuard<T> {
        // acquire_owned() 返回一个 Future；.await 等它的时候，只是任务先停下，线程不会被卡住
        let permit = self.semaphore.clone().acquire_owned().await.unwrap();
        SimpleGuard {
            data: self.data.clone(),
            _permit: permit, // RAII：guard 还活着 = 锁还在你手里
        }
    }
}

// Deref：让你可以透过 guard“只读”地访问里面的数据
impl<T> std::ops::Deref for SimpleGuard<T> {
    type Target = T;
    fn deref(&self) -> &T {
        // SAFETY：我们手里拿着唯一的那个信号量许可，保证此刻不会有别的 guard 存在，
        // 所以从 UnsafeCell 里拿出一个只读引用，是安全的。
        unsafe { &*self.data.get() }
    }
}

// DerefMut：让你可以透过 guard“可写”地修改里面的数据
impl<T> std::ops::DerefMut for SimpleGuard<T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY：理由同上——只有一张许可，保证此刻是我们独占访问，所以拿出一个可写引用是安全的。
        unsafe { &mut *self.data.get() }
    }
}

// 走出所在的那对花括号时，SimpleGuard 被扔掉（drop），_permit 也跟着被扔掉，
// 信号量许可就自动还了回去；这时，正在等 lock() 的那些调用，就可以继续往下走了。

// 用法示例：
// let mutex = SimpleAsyncMutex::new(vec![1, 2, 3]);
// {
//     let mut guard = mutex.lock().await;  // 异步地等锁
//     guard.push(4);                        // 靠 DerefMut 改里面的数据
// } // guard 在这里被扔掉（drop），许可也就还回去了
```

> **📖 名词解释**
> - **`UnsafeCell`**：一个“不归编译器管”的收纳盒。它的本事是：哪怕外面只给了一个只读借用，里面的数据也能被改。编译器不检查这里的借用规则，安不安全要由写程序的人自己保证。
> - **`unsafe`**：拆掉安全护栏的一小块地方。编译器不再替你把关，出了问题你自己负责。
> - **借用检查**：编译器里专门检查借用规则的“检查员”。规则是：很多人可以同时只读借，但同一时刻只能有一个人可写借。
> - **RAII**：拿到一样东西的同时，领到一个“看守”；看守离开（被 drop）时，东西自动还回去。
> - **guard（看守）**：领钥匙时发给你的一张凭证，上面拴着钥匙。它在你手里，房间就归你用；它一被扔掉（drop），钥匙自动还回挂钩。
> - **`Deref` / `DerefMut`**：两个 trait（能力清单）。实现了 `Deref`，你就能透过看守只读里面的数据；实现了 `DerefMut`，就能修改里面的数据。用法示例里的 `guard.push(4)` 靠的就是它们。
> - **`Send` / `Sync`**：Rust 给类型贴的两个标签。`Send` 的意思是“这东西可以放心交给别的线程（工人）”；`Sync` 的意思是“几个线程可以同时共用它”。
> - **内部可变性**：外面只给只读借用，里面的数据却可以变。`UnsafeCell` 就是干这个的。

**关键要点**：异步 Mutex 通常是在信号量上面搭起来的。信号量天生就带一套“异步等待”的办法：拿锁的时候，`acquire()` 只让当前任务先停下（挂起），不会卡住线程，一直等到有人把许可还回来。`tokio::sync::Mutex` 的里面就是这么工作的。

> **为什么用 `UnsafeCell` 而不是 `std::sync::Mutex`？** 这个练习早先的版本用的是 `Arc<Mutex<T>>`，再配上 `Deref`/`DerefMut`，在里面调用 `.lock().unwrap()`。可是这样写编译不过。原因是这样：它交出去的 `&T` 是一个只读借用，借的是一把**临时**的 `MutexGuard`（锁守卫，也就是攥在手里的那把钥匙）；而这把钥匙刚拿到手，就立刻被 drop（扔掉）了。借来的东西还在用，主人却已经走了，编译器不会放过这种事。换成 `UnsafeCell`，就省掉了中间这把钥匙；再加上信号量已经让访问“一个一个来”，所以这里用 `unsafe` 用得有理有据。

</details>

---

### 练习 5：用 Stream 搭一条数据管道

这一题要用 Stream 搭一条“数据处理管道”，一共五步：

1. 生成数字 `1..=100`（也就是从 1 到 100，两头都算）
2. 过滤出偶数
3. 将每个数字映射为其平方
4. 每次并发处理 10 个（用 `sleep` 模拟）
5. 收集结果

先自己试着写一写，再展开看答案。题目里有不认识的词，先查一下小词典：

> **📖 名词解释**
> - **Stream**：一条“会等人的传送带”。迭代器（Iterator）是一条传送带，每次吐出一个元素，直到没有为止；Stream 也一样，只是下一个元素可能要等一会儿才拿得到。
> - **管道（pipeline）**：把几道处理步骤接成一条线，数据从一头进去，一道一道加工，从另一头出来。排在前面、负责送数据的部分，叫**上游**。
> - **映射（map）**：把每个元素换算成另一个值。这一题是换成它的平方。
> - **并发**：一个工人在几件事之间来回切换，看起来像同时做。
> - **`sleep`**：“先等一会儿再继续”的函数。这一题没有真的访问数据库，用它来假装在等。
> - **收集（collect）**：把结果装进一个列表（`Vec`）里。
> - **同步 / 异步**：同步是一件件事排着队做，前一件做完才做下一件；异步是发起之后不站在原地干等，等它有结果了再回来处理。

<details>
<summary>🔑 参考答案</summary>

```rust
// ============================================================================
// Stream 管道 — 核心概念
// ============================================================================
// 这个练习演示 Stream 的“声明式链式处理”：把每一步要做的事一个接一个串成一条链，
// 写法很像 Iterator 的 .map/.filter。区别是：Stream 的每一步都可以夹着异步操作（要等的活）。
//
// 关键 API：
//   stream::iter(1..=100)      — 把一段数字范围（Range）变成一条 Stream。它是“懒”的，没人要就不动
//   .filter(|x| ready(cond))   — 同步筛选（不用等）。ready() 把一个 bool 包成“马上就有结果”的 Future
//   .map(|x| x * x)            — 同步变换（不用等）：每个元素换算成另一个值
//   .map(|x| async { ... })    — 异步变换（要等）：把每个元素变成一件异步的活
//   .buffer_unordered(10)      — 同时催（poll）最多 10 件异步的活
//   .collect().await            — 等所有结果都出来，收进一个 Vec（列表）
//
// 数据在管道里怎么流：
//   1..=100 → filter(只留偶数) → map(平方) → async_map(sleep + 打印) → buffer(10) → collect
//
// buffer_unordered 的行为：
//   - 上游一共给出 50 个偶数，每个配一个 Future
//   - 同一时刻最多催（poll）10 个
//   - 哪个 Future 做完了，马上从上游再拿下一个来补上
//   - 结果按“谁先做完”的顺序出来（不是按输入的顺序）

use futures::stream::{self, StreamExt};
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() {
    let results: Vec<u64> = stream::iter(1u64..=100)
        // 第 2 步：过滤 — 只保留偶数
        // ready() 把 true/false 包成一个“马上就有结果”的 Future：filter 规定交上来的必须是 Future
        .filter(|x| futures::future::ready(x % 2 == 0))
        // 第 3 步：映射 — 计算平方（同步操作：当场算完，不用 .await）
        .map(|x| x * x)
        // 第 4 步：异步处理 — 假装在干一件“要等别人”的活
        //   I/O（输入/输出）：程序和外面打交道，比如写数据库、调 API（别人提供给你用的功能）
        .map(|x| async move {
            sleep(Duration::from_millis(50)).await; // 假装 I/O 要等 50ms
            println!("Processed: {x}");
            x // 这个 async 块做完时，把处理过的值交回去
        })
        .buffer_unordered(10) // 关键：最多同时处理 10 个，用来控制资源占用
        // 第 5 步：收集 — 等所有 50 个偶数都处理完
        .collect()
        .await;

    println!("Got {} results", results.len());
    println!("Sum: {}", results.iter().sum::<u64>());
}
```

> **💡 生活比喻**
> 把这条管道想成快餐店后厨的一条加工线。传送带把 1 到 100 号的食材一份一份送进来，中途经过三个工位：
>
> - **筛选工位**：只放行偶数号，奇数号的直接拿下传送带。
> - **换标签工位**：给送来的每一份换一张新标签，写上原编号的平方。
> - **慢工位**：每一份都要“等一会儿”才算好。
>
> 关键在慢工位。后厨师傅不会守着一份干等，他同时照看 10 份：哪份先好，就先把哪份放进成品筐，再马上从传送带取下一份来补位。所以成品筐的规矩是“谁先好谁先出”，而不是“按编号顺序出”。
>
> 对应到程序里：传送带是 `stream::iter` 造出来的 Stream；三个工位依次是 `.filter`、第一个 `.map`、第二个 `.map`（里面用 `sleep` 来等）；“同时照看 10 份”是 `.buffer_unordered(10)`；成品筐是 `.collect().await` 收出来的 `Vec`。

整条管道是“懒”的：前面几步只是把“要做什么”登记好，并没有真的开始算。要等最后一句 `.collect().await` 来催，数字才真正流过管道。

还有一个容易踩的坑：结果不是按输入顺序出来的，所以别指望 `results` 里的数字是按输入顺序排好的。

</details>

---

### 练习 6：自己实现带超时的 Select

先打个比方：你点了外卖，不想无限期等下去，于是给自己定一个截止时间。外卖先到，就吃饭；时间先到，外卖还没来，就不等了。这一题要你做的就是这件事。

不许用 `tokio::select!`，也不许用 `tokio::time::timeout`，自己动手实现一个函数：让它拿一个 Future 去和截止时间赛跑。Future 先完成时返回 `Either::Left(result)`；超时时返回 `Either::Right(())`。

*提示*：在第 6 章的 `Select` 组合器和同一章的 `TimerFuture` 的基础上来搭。

> **📖 名词解释**
> - **截止时间（deadline）**：一条“最晚等到这个时候”的时间线。过了这条线就不等了。
> - **超时（timeout）**：等过了截止时间还没好，就不再等，按“没赶上”处理。
> - **组合器（combinator）**：一种里面装着别的 Future 的 Future。执行器只问它，它再去问装在里面的那几个。
> - **`Select`**：第 6 章做的组合器。让两个 Future 赛跑，谁先做完就交出谁的结果。
> - **`TimerFuture`**：第 6 章做的 Future。你告诉它要等多久，它就等多久，时间到了才算做完；它不交出任何结果。
> - **`Either`**：一个“二选一”的盒子，只有 `Left` 和 `Right` 两种情况。
> - **`()`**：一种“什么结果都不带”的类型。超时的 `Right` 里装的就是它，意思只是“到时间了”。

<details>
<summary>🔑 参考答案</summary>

参考答案没有写成单个函数，而是做成了一个叫 `Timeout` 的类型。

```rust,ignore
// ============================================================================
// 带超时的 Select 实现 — 核心概念
// ============================================================================
// 这个练习让你看清 timeout/select 的底层原理：问一问（poll）两个 Future，谁先做完就要谁的结果。
//
// 关键 API：
//   Pin<&mut Self>           — 固定引用：把 Future 钉在原地，不让它搬家。
//                               自引用的 Future（里面有指向自己的引用）一搬家就全乱了
//   Pin::new(&mut field)     — 投影：从钉住的整个 Timeout，拿到里面同样钉住的一个字段。
//                               只有带 Unpin 标记（“随便搬，没事”）的字段才允许这样拿
//   cx: &mut Context<'_>     — 催单时递过来的“联系卡”，带着 Waker（呼叫铃），
//                               凭它通知执行器（executor）可以再来 poll 一次
//   Poll::Ready(val)         — “好了”：Future 做完了，val 是它交出来的结果
//   Poll::Pending            — “还没好”：Future 没做完，Waker 已经登记好了
//
// 每次被问（poll）时，按这个顺序做：
//   1. 先问主 Future → 好了，就交出 Either::Left(result)
//   2. 再问定时器   → 时间到了，就交出 Either::Right(())
//   3. 两个都还没好 → 回答 Pending（两个 Future 都已经登记了 Waker）
//
// 这和 tokio::select! 的原理完全一样：
//   每次 poll 时把所有分支都检查一遍，有一个好了就返回它；都没好，就登记 Waker，等着被叫醒。

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

// Either 枚举：一个“二选一”的盒子。Left 装 Future 的结果，Right 表示超时
pub enum Either<A, B> {
    Left(A),
    Right(B),
}

// Timeout 组合器（里面装着别的 Future 的 Future）：装着一个 Future 和一个计时器 TimerFuture
pub struct Timeout<F> {
    future: F,
    timer: TimerFuture, // 第 6 章做的那个计时器
}

impl<F: Future + Unpin> Timeout<F> {
    pub fn new(future: F, duration: Duration) -> Self {
        Timeout {
            future,
            timer: TimerFuture::new(duration), // 造一个计时器：等够 duration 这么长的时间才算做完
        }
    }
}

// 给 Timeout 实现 Future trait（能力清单）：这样它自己就是一个 Future，可以被 .await
impl<F: Future + Unpin> Future for Timeout<F> {
    type Output = Either<F::Output, ()>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        // 先问主 Future：做完了吗？
        // Pin::new 做的是“投影”：从 Pin<&mut Self>（钉住的整个 Timeout）拿到钉住的 future 字段
        if let Poll::Ready(val) = Pin::new(&mut self.future).poll(cx) {
            return Poll::Ready(Either::Left(val));
        }

        // 主 Future 还没好，再看计时器：时间到了吗？
        if let Poll::Ready(()) = Pin::new(&mut self.timer).poll(cx) {
            return Poll::Ready(Either::Right(()));
        }

        // 两个都还没好 → 回答 Pending（“还没好”）。
        // 两个 Future 的里面都已经登记了 Waker，
        // 所以随便哪一个做好了，执行器都会被叫醒，再来 poll 一次这个 Timeout Future。
        Poll::Pending
    }
}

// 用法示例（最多等 5 秒：左边分支是拿到了数据，右边分支是超时了）：
// match Timeout::new(fetch_data(), Duration::from_secs(5)).await {
//     Either::Left(data) => println!("Got data: {data}"),
//     Either::Right(()) => println!("Timed out!"),
// }
```

> **💡 生活比喻**
> 接着开头那个外卖的比方。你手里有两样东西：门口还没送到的那份外卖，和一个计时器。服务台（执行器）过来问“好了吗”的时候，你按固定的顺序看两眼：
>
> 1. 先看门口。外卖到了，就把外卖交出去（`Either::Left`，里面是结果）。
> 2. 门口没人，再看计时器。响了，就说“不等了”（`Either::Right`）。
> 3. 两样都没动静，就回答“还没好”（Pending）。你不用自己去盯着：外卖员到了会按门口的铃，计时器响了也会出声，随便哪一个有动静，服务台都会被叫过来，再问你一次。
>
> 对应到程序里：“你”是 `Timeout`；外卖是装在它里面的那个 Future；计时器是 `TimerFuture`；你定的时间是传进去的 `duration`；服务台来问，是执行器调用 `poll()`；门口的铃和计时器的响声，是两个 Future 各自登记的 Waker（取餐呼叫铃）。

看代码时，有两处要想明白：

- **为什么要 `Unpin`**：`poll()` 里要用 `Pin::new()` 去拿里面的字段，而 `Pin::new()` 只肯给带 `Unpin` 标记的类型用。所以装进来的 Future 也得带着这个标记。
- **先问谁有讲究**：代码先问主 Future，再问计时器。要是两个恰好同时好了，算主 Future 赢：拿到的是结果，不算超时。

**关键要点**：`select`/`timeout` 的本质就是轮询两个 Future，看哪个先完成。整个异步生态系统（大家围绕 Rust 异步写出来的各种库和工具）都建立在这个简单的原语（最基础的小零件，别的功能都是拿它搭出来的）之上：poll、Pending/Ready、Waker。

</details>

***
