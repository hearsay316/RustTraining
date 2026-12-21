## 练习

这一章是动手练习：题目告诉你“要做什么”，你照着要求把程序写出来。每道题下面都折叠着一份 🔑 参考答案。建议你先自己试着写，写不出来，或者写完了想对照一下，再点开看。

这一章的六道题会用到下面这些术语。现在看不懂没关系，遇到时再回来查；每道题自己的生词，在题目旁边解释。

> **📖 名词解释**（这一章用到的术语）
> - **异步（async）**：发起一件事之后不站在原地干等，等它有结果了再回来处理。
> - **Future**：取餐小票，一张代表“将来才会有结果的事”的票。
> - **poll（轮询，通俗地说就是催单）**：执行器问 Future 一句“好了吗”。
> - **Waker（取餐呼叫铃）**：事情有进展时按铃，叫执行器再来问。
> - **执行器（executor）**、**运行时（runtime）**：负责催单的服务台，不停地推动异步任务往前走。`tokio` 是最流行的 Rust 异步运行时。
> - **任务（task）**：交给运行时去推进的一件异步工作。
> - **`.await`**：在这里等结果。没好之前先让出线程，等有动静了再回来接着做。
> - **`tokio::spawn`**：把一件异步工作交给后台去跑，让它成为一个独立的任务。
> - **遥控器（`JoinHandle`）**：`tokio::spawn` 交回给你的东西。拿着它能等任务的结果（`.await`），也能叫任务停下（`.abort()`）。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。
> - **并发（concurrency）**：一个工人在几件事之间来回切换，看起来像同时做。
> - **Stream（流）**：异步版的迭代器。迭代器是一条传送带，每次吐出一个元素；Stream 吐出下一个元素之前，可能要等一等。
> - **通道（channel）**：快递传送带：一头送，一头收。
> - **`tokio::select!`**：一个宏（会写代码的代码）。同时等着几个 Future，哪个先有结果就先用哪个，其余的取消。
> - **`Mutex`**：互斥锁。一间一次只能进一个人的房间：进去拿钥匙（加锁），出来把钥匙还回去（解锁）。
> - **`Arc`**：几个人共用一件东西，上面记着“现在有几人在用”，最后一个走的人负责关灯。
> - **钉住（pin）**：把东西钉在原地，不许它搬家。
> - **`Unpin`**：一张“随便搬，没事”的标签；`!Unpin` 就是“没有这张标签”。
> - **`Context`（联系卡）**：催单时一并递过去的一张卡，Future 从里面拿到 Waker。
> - **trait（能力清单）**：规定“会做哪些事”。一个类型实现了某个 trait，就说明它会做清单上的事。
> - **`Send`**、**`Sync`**：两张标签。`Send` 的意思是“可以放心交给别的线程去用”；`Sync` 的意思是“可以放心让几个线程同时看”。
> - **`unsafe`**：拆掉安全护栏的一小块地方。编译器不再替你把关，出了问题你自己负责。

### 练习 1：异步（async）Echo 服务器

写一个 TCP 回显服务器（Echo 服务器，echo 就是“回声”）。客户端发来什么，它就原样发回什么。它还得能**同时接待多个客户端**。

先打个比方。

> **💡 生活比喻**
> 把服务器想成一个客服中心。前台只管守着电话：每接进来一路电话，就交给一位客服，自己马上回头去等下一通。客服只干一件事：听对方说一句，就照原样重复一句；对方挂断了，这位客服才收工。
>
> 对应到程序里：一直开着、等人来连的程序叫**服务器**，主动打过来的一方叫**客户端**，接通的一路电话是一个 **TCP 连接**，一位客服是一个**任务**。参考答案最要紧的想法只有一句：**每来一个连接，就派一个任务专门照顾它。**

> **📖 名词解释**（这道题的生词）
> - **TCP**：两个程序在网络上说话时常用的一种规矩（叫“协议”）。
> - **`127.0.0.1:8080`**：服务器的地址。`127.0.0.1` 代表“这台电脑自己”；`8080` 是**端口**，相当于同一台电脑上不同程序用的门牌号。
> - **监听（listen）**：守在一个地址和端口上，等别人来连接。
> - **日志（log）**：程序打印出来的记录，比如“某某连上了”“某某断开了”。

**要求**：
- 监听 `127.0.0.1:8080`
- 接受连接，并把客户端发来的每一行原样写回去
- 客户端断开连接时，服务器不出错，也不卡住
- 客户端连接、断开时，各打印一行日志

<details>
<summary>🔑 参考答案</summary>

看代码时带着两个问题：前台怎样才能一边等新电话、一边不耽误已经接进来的电话？客服怎样知道对方已经挂断了？

> **📖 名词解释**（代码里的几个词）
> - **`#[tokio::main]`**：写在 `main` 上面的标注。它先启动 tokio 运行时，再把 `async main` 交给运行时去跑。
> - **`Pending`**：Future 被问“好了吗”时的一种回答，意思是“还没好”。这时只让当前任务先停下，叫**挂起（suspend）**；线程趁这段时间去干别的。
> - **阻塞（block）**：和挂起正好相反：站在原地死等，还占着线程不放。
> - **`BufReader`**：先攒够一行再交给你的读法，这样可以少去麻烦操作系统。

```rust
// 要点：main 里的 loop 只管接连接；每接到一个，就 tokio::spawn 一个新任务去照顾它。
// 这是 tokio 里最基本的并发做法。

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 绑定：守在 127.0.0.1:8080 这个地址上。等绑定真的做完了，再往下走
    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    println!("Echo server listening on :8080");

    loop {
        // accept() 等来一个新连接：交给你接通的连接（socket）和对方的地址（addr）
        let (socket, addr) = listener.accept().await?;
        println!("[{addr}] Connected");

        // move 的意思是：把 socket 和 addr 一起搬进新任务
        tokio::spawn(async move {
            // 把连接拆成“读的一半”和“写的一半”，因为后面两边要同时用
            let (reader, mut writer) = socket.into_split();
            let mut reader = BufReader::new(reader);
            let mut line = String::new();

            loop {
                line.clear(); // 把字符串清空接着用，不用每一轮都重新申请内存
                match reader.read_line(&mut line).await {
                    Ok(0) => {
                        // 读到 0 个字节：对方已经把连接关了
                        println!("[{addr}] Disconnected");
                        break;
                    }
                    Ok(_) => {
                        print!("[{addr}] Echo: {line}");
                        // write_all 保证把数据一个不落全写完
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

`accept().await` 等新连接的时候，只是任务先停下（挂起），线程并没有被卡住，所以已经接进来的连接照常有人管。任务里，`read_line` 读到一行，就 `write_all` 原样写回去。对方挂断时，`read_line` 读到的是 0 个字节；读、写出错时，它会告诉你出错了。这两种情况任务都只打印一行日志，然后自己退出，外层照常接下一个连接，服务器不会出错，也不会卡住。

</details>

---

### 练习 2：带并发限制的 URL 抓取器

题目只有一句话：同时抓取一串网址，同一时间最多只能有 5 个请求在路上。这就是题目里说的“并发限制”。

先打个比方。

> **💡 生活比喻**
> 一位厨师同时照看 5 口锅。订单再多，灶台上同一时刻也只能开 5 口锅。哪口锅先熟，就先把那道菜端出去；锅一空出来，马上把下一道菜下进去。所以端菜的顺序不一定和点单的顺序一样，可灶台上的锅从来不会超过 5 口。
>
> 对应到程序里：一张张订单是 URL；灶上的每口锅，是一个还没做完的请求（一个 Future）；“最多 5 口锅”是“最多 5 个并发请求”；“哪口先熟先端”，是“哪个请求先做完，就先交出谁的结果”。

> **📖 名词解释**（这道题的生词）
> - **URL**：网址。
> - **抓取（fetch）**：程序按照网址，把上面的内容取回来。
> - **请求（request）**：你的程序发给网站的一句话，比如“把这个页面给我”。网站回给你的那份回话，叫**响应（response）**；回话里真正装着的内容，叫**响应体（body）**。
> - **`futures`**：一个包（crate），装着处理 Future 和 Stream 的常用工具。代码里的 `StreamExt` 就来自它。
> - **`reqwest`**：一个包，专门用来发网络请求。
> - **`Result`**：一次操作的成功（`Ok`）或失败（`Err`）。

<details>
<summary>🔑 参考答案</summary>

看代码时带着两个问题：怎样保证“同时在路上的不超过 5 个”？怎样让做完的请求马上补位？

```rust
// 要点：整个函数只靠 buffer_unordered(5) 这一处来限制并发，用不着另外的 Semaphore（信号量）。

use futures::stream::{self, StreamExt};
use tokio::time::{sleep, Duration};

async fn fetch_urls(urls: Vec<String>) -> Vec<Result<String, String>> {
    let results: Vec<_> = stream::iter(urls)
        .map(|url| {
            async move {
                println!("Fetching: {url}");

                // 这里有“两层” Result：外层管“网络请求出错”，内层管“读响应体出错”
                match reqwest::get(&url).await {
                    Ok(resp) => match resp.text().await {
                        Ok(body) => Ok(body),
                        Err(e) => Err(format!("{url}: {e}")),
                    },
                    Err(e) => Err(format!("{url}: {e}")),
                }
            }
        })
        .buffer_unordered(5) // ← 光是它，就把并发限制在了 5
        .collect()           // 等所有 Future 都做完，再把结果收齐
        .await;

    results
}

// 注意：要限制各自独立 spawn 出去的任务（tokio::spawn）的并发数，用 Semaphore；
// 处理一条 Stream，用 buffer_unordered。不要为了同一个限制把两者混着用。
```

`stream::iter(urls)` 把列表变成一条 Stream，要一个才给一个。`.buffer_unordered(5)` 负责排队和补位：同一时刻最多催 5 个，有一个做完，就马上补上下一个。你只说一句“最多 5 个”，剩下的都由它来管。`.collect()` 等全部做完，再把结果收进一个列表。

</details>

---

### 练习 3：带工作池的优雅关闭（graceful shutdown）

这次要做一个“任务处理器”，它得同时做到下面三条：

- 有一条用通道做成的工作队列：任务先排好队，等着被领走
- 有 N 个 **worker**（工人）任务，各自从队列里领任务来做。这一组 worker 合起来叫**工作池**（worker pool）
- 按下 Ctrl+C 就**优雅关闭**：不再接新任务，把手上正在做的那件做完，然后退出

先打个比方。

> **💡 生活比喻**
> 一家奶茶店。前台只管接单，把订单一张张放到传送带上；几位店员从传送带上取单、做茶。到了打烊时间，经理在公告板上贴出“停止接单”。前台不再接新单；每位店员把手头那杯做完，然后下班。没有谁会把做到一半的茶倒掉。
>
> 对应到程序里：传送带是一条**通道**（channel），上面的订单是任务；店员是 **worker**；公告板是另一条通道 `watch`，专门贴“该收工了”；“做完手头的再走”，就是**优雅关闭**。

> **📖 名词解释**（这道题的生词）
> - **工作队列**：排着队、等着处理的任务清单。往队列里放任务的叫**生产者**，从队列里取走任务并处理掉的叫**消费者**。
> - **`mpsc`**：多个生产者往里放、一个消费者往外取的通道。
> - **`watch`**：只保留最新一条通知的通道，像一块公告板：谁想看，抬头看到的就是最新那条。
> - **Ctrl+C**：同时按下键盘上的 Ctrl 键和 C 键，是让程序停下来的常用办法。

<details>
<summary>🔑 参考答案</summary>

答案里有两位主角：一条派活的 `mpsc` 通道，和一块写“该收工了”的 `watch` 通道。看代码时，先找到这两样东西。

```rust
// 要点：每个 worker 用 tokio::select! 同时等两件事：“新任务来了”或者“该收工了”。
// 打烊的四个步骤，见代码后面的说明。

use tokio::sync::{mpsc, watch};
use tokio::time::{sleep, Duration};

struct WorkItem {
    id: u64,
    payload: String,
}

#[tokio::main]
async fn main() {
    // mpsc 通道当工作队列，最多能攒 100 条任务
    let (work_tx, work_rx) = mpsc::channel::<WorkItem>(100);
    // watch 通道：把“该收工了”的信号告诉所有 worker
    let (shutdown_tx, shutdown_rx) = watch::channel(false);

    // 派出 4 个 worker
    let mut worker_handles = Vec::new();
    // 队列的接收端只有一个，4 个 worker 要共用它：用 Arc 让大家共用，用 Mutex 保证一次只有一个在取
    // 这里要用 tokio 的异步 Mutex，因为拿着锁的时候还要 .await
    let work_rx = std::sync::Arc::new(tokio::sync::Mutex::new(work_rx));

    for id in 0..4 {
        let rx = work_rx.clone();
        let mut shutdown = shutdown_rx.clone(); // 每个 worker 各拿一份，各自留意公告板
        // spawn 交回一只遥控器（JoinHandle），先收起来，最后要用它等 worker 收工
        let handle = tokio::spawn(async move {
            loop {
                // select! 同时等两件事：新任务到了（rx.recv()），或者公告板变了（shutdown.changed()）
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
                        sleep(Duration::from_millis(200)).await; // 假装在干一件要等的活，比如读文件、收发网络数据（这类事叫 I/O）
                        println!("Worker {id}: done with item {}", work.id);
                    }
                    None => {
                        // 收到 None 就退出：可能是队列真的关了，也可能是公告板说该收工了
                        println!("Worker {id}: channel closed, exiting");
                        break;
                    }
                }
            }
        });
        worker_handles.push(handle);
    }

    // 生产者：一共提交 20 个任务，每两个之间隔 50 毫秒，模仿任务陆续到来
    let producer = tokio::spawn(async move {
        for i in 0..20 {
            let _ = work_tx.send(WorkItem {
                id: i,
                payload: format!("task-{i}"),
            }).await;
            sleep(Duration::from_millis(50)).await;
        }
    });

    // 等用户按下 Ctrl+C（各种操作系统上都行；Unix 系统上这个信号叫 SIGINT）
    tokio::signal::ctrl_c().await.unwrap();
    println!("\nShutdown signal received!");

    shutdown_tx.send(true).unwrap();

    // 取消生产者任务
    producer.abort();

    // 等所有 worker 收工
    for handle in worker_handles {
        let _ = handle.await;
    }
    println!("All workers shut down. Goodbye!");
}
```

打烊分四步：

1. 你按下 Ctrl+C，`shutdown_tx.send(true)` 在公告板上贴出“该收工了”。
2. 每个 worker 里的 `select!` 发现公告板变了，交出一个 `None`；后面的代码把它当成“队列关了”。
3. `producer.abort()` 叫停生产者，不再往传送带上放单。
4. `main` 拿着 4 只遥控器逐个 `.await`，等每个 worker 退出。

worker 只在准备领下一件任务时才去看公告板，手上正在做的那件不受影响，一定会做完。这就是**优雅关闭**。

</details>

---

### 练习 4：从头构建一个简易异步 Mutex

题目要求：不用 `tokio::sync::Mutex`，自己做一个异步版的 `Mutex`。“异步版”的意思是：等锁的时候只让任务先停下（挂起），不卡住线程。题目指定的做法是用通道（channel）；不过提示和下面的参考答案，用的其实是信号量（`Semaphore`）。

*提示*：用 `tokio::sync::Semaphore` 来做，并且只给它 1 个许可。许可只有 1 张，大家就只能排成一队、一个一个地进去。这就叫“序列化访问”。

先打个比方。

> **💡 生活比喻**
> 一间只有一把钥匙的储物间。想进去放东西、拿东西，得先到门口领钥匙；用完了，把钥匙还回挂钩。钥匙只有一把，所以同一时刻房间里最多只有一个人。
>
> 领钥匙时还有一条规矩：钥匙要是不在，你不用堵在门口干等，留一句“钥匙回来叫我”就先去干别的；钥匙一还回来，就有人来叫你。
>
> 对应到程序里：储物间是要保护的数据；那把唯一的钥匙，是信号量里的**那 1 个许可**；“钥匙回来叫我”，就是异步等待。

> **📖 名词解释**（这道题的生词）
> - **信号量（`Semaphore`）**：一叠号码牌，每一张叫一个**许可（permit）**。拿到牌的任务才能干活，做完把牌还回去。这里只有 1 张，所以它就像一把锁。
> - **guard（看守）**：领钥匙时发给你的一张凭证。它在你手里，房间就归你用；它一被扔掉（drop），钥匙自动还回挂钩。
> - **`UnsafeCell`**：一个“不归编译器管”的收纳盒。编译器不检查放在它里面的数据守不守借用规则（很多人可以同时只读借，但同一时刻只能有一个人可写借），安不安全要由写程序的人自己保证。这种特点叫**内部可变性**。
> - **`Deref` / `DerefMut`**：两个 trait。实现了 `Deref`，你就能透过看守只读里面的数据；实现了 `DerefMut`，就能修改里面的数据。

<details>
<summary>🔑 参考答案</summary>

答案的思路是：不做“站在门口死等”的锁，而是用信号量发许可。看代码时盯住三样东西：装数据的 `UnsafeCell`、只发一张许可的 `Semaphore`、把许可攥在手里的 `SimpleGuard`。

```rust
// 要点：异步 Mutex 通常搭在信号量上面。
// Semaphore::new(1) 只有 1 个许可：同一时刻只有一个任务拿得到，效果就等于一把锁。
// 不用 std::sync::Mutex 的原因：它的 lock() 会卡住整个线程，这条线程上的其他任务也跟着停下。

use std::cell::UnsafeCell;
use std::sync::Arc;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

pub struct SimpleAsyncMutex<T> {
    data: Arc<UnsafeCell<T>>,       // 被保护的数据
    semaphore: Arc<Semaphore>,      // 只有 1 个许可的信号量
}

// SAFETY: 这是在向编译器打包票：对 T 的访问已经被信号量排成了“一个一个来”（同一时刻最多 1 个许可），
// 所以把它交给别的线程（Send）、让几个线程共用（Sync），都是安全的。
unsafe impl<T: Send> Send for SimpleAsyncMutex<T> {}
unsafe impl<T: Send> Sync for SimpleAsyncMutex<T> {}

// 看守（guard）：它在的时候，你独占这间房；它被扔掉（drop）时，锁自动打开
pub struct SimpleGuard<T> {
    data: Arc<UnsafeCell<T>>,
    _permit: OwnedSemaphorePermit, // 看守被扔掉时，这份许可跟着被扔掉，自动还给信号量
}

impl<T> SimpleAsyncMutex<T> {
    pub fn new(value: T) -> Self {
        SimpleAsyncMutex {
            data: Arc::new(UnsafeCell::new(value)),
            semaphore: Arc::new(Semaphore::new(1)), // 1 = 只有一张许可
        }
    }

    /// 异步地拿锁。如果锁正被别人拿着，当前任务先停下（挂起），等到有许可为止。
    pub async fn lock(&self) -> SimpleGuard<T> {
        // 领许可；等的时候只是任务先停下，线程不会被卡住
        let permit = self.semaphore.clone().acquire_owned().await.unwrap();
        SimpleGuard {
            data: self.data.clone(),
            _permit: permit, // 看守还活着 = 锁还在你手里
        }
    }
}

// Deref：透过看守“只读”地访问里面的数据
impl<T> std::ops::Deref for SimpleGuard<T> {
    type Target = T;
    fn deref(&self) -> &T {
        // SAFETY：我们手里拿着唯一的那个许可，此刻不会有别的看守存在，
        // 所以从 UnsafeCell 里拿出一个只读引用，是安全的。
        unsafe { &*self.data.get() }
    }
}

// DerefMut：透过看守“可写”地修改里面的数据
impl<T> std::ops::DerefMut for SimpleGuard<T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY：理由同上——只有一张许可，保证此刻是我们独占访问，所以拿出一个可写引用是安全的。
        unsafe { &mut *self.data.get() }
    }
}

// SimpleGuard 被扔掉（drop）时，_permit 也跟着被扔掉，许可就自动还了回去；
// 这时，正在等 lock() 的那些调用，就可以继续往下走了。

// 用法示例：
// let mutex = SimpleAsyncMutex::new(vec![1, 2, 3]);
// {
//     let mut guard = mutex.lock().await;  // 异步地等锁
//     guard.push(4);                        // 靠 DerefMut 改里面的数据
// } // guard 在这里被扔掉（drop），许可也就还回去了
```

这段代码里，锁的开和关靠的都是那一份许可：`lock()` 领到许可，装进 `SimpleGuard` 交给你；你走出 `guard` 所在的那对花括号，`guard` 被 drop，许可跟着还回去，下一位等锁的任务才能继续。

**关键要点**：异步 Mutex 通常是在信号量上面搭起来的。信号量天生就带一套“异步等待”的办法：拿锁的时候，`acquire()` 只让当前任务先停下（挂起），不会卡住线程，一直等到有人把许可还回来。`tokio::sync::Mutex` 的里面就是这么工作的。

> **为什么用 `UnsafeCell`，而不用 `std::sync::Mutex`？** 这个练习早先的版本用的是 `Arc<Mutex<T>>`，在 `Deref`/`DerefMut` 里调用 `.lock().unwrap()`。这样写编译不过：它交出去的 `&T`，借的是一个**临时**的 `MutexGuard`（锁的看守），而这个看守刚拿到手就被扔掉（drop）了。借来的东西还在用，“主人”却已经走了。换成 `UnsafeCell`，就省掉了中间这个看守；再加上信号量已经让访问排成了“一个一个来”，所以这里的 `unsafe` 是站得住脚的。

</details>

---

### 练习 5：用 Stream 搭一条数据管道

用 Stream 搭一条“数据处理管道”，一共五步：

1. 生成 1 到 100 的数字（两头都算，代码里写成 `1..=100`）
2. 只留下偶数
3. 把每个数字换成它的平方（这一步叫**映射**，`map`）
4. 同时处理 10 个（用 `sleep` 假装在等，模拟一件要花时间的活）
5. 把结果收集起来

先打个比方。

> **💡 生活比喻**
> 把这条管道想成快餐店后厨的一条加工线。传送带把 1 到 100 号的食材一份一份送进来，中途经过三个工位：
>
> - **筛选工位**：只放行偶数号。
> - **换标签工位**：给每一份换一张新标签，写上原编号的平方。
> - **慢工位**：每一份都要“等一会儿”才算好。
>
> 后厨师傅不会守着一份干等，他同时照看 10 份：哪份先好，就先把哪份放进成品筐，再马上从传送带取下一份来补位。所以成品筐里是“谁先好谁先出”，不是“按编号顺序出”。
>
> 对应到程序里：传送带是 `stream::iter` 造出来的 Stream；三个工位依次是 `.filter`、第一个 `.map`、第二个 `.map`（里面用 `sleep` 来等）；“同时照看 10 份”是 `.buffer_unordered(10)`；成品筐是 `.collect().await` 收出来的列表。

> **📖 名词解释**（这道题的生词）
> - **管道（pipeline）**：把几道处理步骤接成一条线，数据从一头进去，一道一道加工，从另一头出来。排在前面、负责送数据的部分，叫**上游**。
> - **收集（collect）**：把结果装进一个列表（`Vec`）里。

先自己试着写一写，再展开看答案。

<details>
<summary>🔑 参考答案</summary>

```rust
// 要点：像搭迭代器那样，把每一步用 .filter、.map 串成一条链。
// 区别是：Stream 的每一步都可以夹着异步操作（要等的活）。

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
        // 第 4 步：异步处理 — 假装在干一件要等的活（I/O）
        .map(|x| async move {
            sleep(Duration::from_millis(50)).await; // 假装 I/O 要等 50ms
            println!("Processed: {x}");
            x // 这个 async 块做完时，把处理过的值交回去
        })
        .buffer_unordered(10) // 关键：最多同时处理 10 个
        // 第 5 步：收集 — 等所有 50 个偶数都处理完
        .collect()
        .await;

    println!("Got {} results", results.len());
    println!("Sum: {}", results.iter().sum::<u64>());
}
```

整条管道是“懒”的：前面几步只是把“要做什么”登记好，并没有真的开始算。要等最后一句 `.collect().await` 来催，数字才真正流过管道。还有一个容易踩的坑：结果不是按输入顺序出来的，所以别指望 `results` 里的数字是排好序的。

</details>

---

### 练习 6：自己实现带超时的 Select

题目要求：不许用 `tokio::select!`，也不许用 `tokio::time::timeout`，自己动手实现一个函数。它拿一个 Future 去和截止时间赛跑：Future 先完成，就返回 `Either::Left(result)`；等过了截止时间还没完成（超时），就返回 `Either::Right(())`。

先打个比方。

> **💡 生活比喻**
> 你点了外卖，不想无限期等下去，就给自己定一个截止时间。外卖先到，就吃饭；时间先到，外卖还没来，就不等了。你手里有两样东西：门口那份还没送到的外卖，和一个计时器。服务台过来问“好了吗”的时候，你按同一个顺序看两眼：先看门口，外卖到了就交出去；门口没人，再看计时器，响了就说“不等了”；两样都没动静，就回答“还没好”。你不用自己盯着：外卖员到了会按门口的铃，计时器响了也会出声，随便哪一个有动静，服务台都会被叫过来，再问你一次。
>
> 对应到程序里：“你”是 `Timeout`；外卖是装在它里面的那个 Future；计时器是 `TimerFuture`；你定的时间是传进去的 `duration`；服务台来问，是执行器调用 `poll()`；门口的铃和计时器的响声，是两个 Future 各自登记的 Waker（取餐呼叫铃）。

> **📖 名词解释**（这道题的生词）
> - **截止时间（deadline）**：一条“最晚等到这个时候”的时间线。
> - **超时（timeout）**：等过了截止时间还没好，就不再等，按“没赶上”处理。
> - **组合器（combinator）**：一种里面装着别的 Future 的 Future。执行器只问它，它再去问装在里面的那几个。
> - **`Select`**：第 6 章做的组合器。让两个 Future 赛跑，谁先做完就交出谁的结果。
> - **`TimerFuture`**：第 6 章做的 Future。你告诉它要等多久，它就等多久，时间到了才算做完；它不交出任何结果。
> - **`Either`**：一个“二选一”的盒子，只有 `Left` 和 `Right` 两种情况。
> - **`()`**：一种“什么结果都不带”的类型。超时的 `Right` 里装的就是它，意思只是“到时间了”。
> - **投影（projection）**：东西被钉住的时候，从它里面拿出一个同样钉住的部分。

*提示*：在第 6 章（手工构建 Future）学过的 `Select` 组合器和同一章的 `TimerFuture` 的基础上来搭。

<details>
<summary>🔑 参考答案</summary>

参考答案没有写成单个函数，而是做成了一个叫 `Timeout` 的类型。

```rust,ignore
// 要点：timeout/select 的原理，就是问一问（poll）两个 Future，谁先做完就要谁的结果。
// tokio::select! 的原理和这完全一样。

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

// Left 装 Future 的结果，Right 表示超时
pub enum Either<A, B> {
    Left(A),
    Right(B),
}

// Timeout 组合器：里面装着一个 Future 和一个计时器 TimerFuture
pub struct Timeout<F> {
    future: F,
    timer: TimerFuture, // 第 6 章做的那个计时器
}

// F: Future + Unpin 的意思是：装进来的 Future 必须带着 Unpin 这张“随便搬，没事”的标签
impl<F: Future + Unpin> Timeout<F> {
    pub fn new(future: F, duration: Duration) -> Self {
        Timeout {
            future,
            timer: TimerFuture::new(duration), // 造一个计时器：等够 duration 这么久才算做完
        }
    }
}

// 给 Timeout 实现 Future trait：这样它自己就是一个 Future，可以被 .await
impl<F: Future + Unpin> Future for Timeout<F> {
    type Output = Either<F::Output, ()>;

    // self：钉住的引用（Pin<&mut Self>）。Future 被钉在原地，不许它搬家
    // cx：联系卡（Context），里面装着 Waker，凭它通知执行器“可以再来问了”
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        // 先问主 Future：做完了吗？
        if let Poll::Ready(val) = Pin::new(&mut self.future).poll(cx) {
            return Poll::Ready(Either::Left(val));
        }

        // 主 Future 还没好，再看计时器：时间到了吗？
        if let Poll::Ready(()) = Pin::new(&mut self.timer).poll(cx) {
            return Poll::Ready(Either::Right(()));
        }

        // 两个都还没好 → 回答 Pending（“还没好”）。
        // 两个 Future 被问的时候，都已经把 Waker 登记好了；
        // 随便哪一个做好了，执行器都会被叫醒，再来问一次这个 Timeout
        Poll::Pending
    }
}

// 用法示例（最多等 5 秒：左边分支是拿到了数据，右边分支是超时了）：
// match Timeout::new(fetch_data(), Duration::from_secs(5)).await {
//     Either::Left(data) => println!("Got data: {data}"),
//     Either::Right(()) => println!("Timed out!"),
// }
```

看代码时，有两处要想明白：

- **为什么要 `Unpin`**：`poll()` 里要用 `Pin::new()` 去拿里面的字段（投影），而 `Pin::new()` 只肯给带着“随便搬，没事”这张标签（`Unpin`）的类型用。所以装进来的 Future 也得带着这张标签。
- **先问谁有讲究**：代码先问主 Future，再问计时器。要是两个恰好同时好了，算主 Future 赢：拿到的是结果，不算超时。

**关键要点**：`select`/`timeout` 的本质就是轮询两个 Future，看哪个先完成。整个异步生态系统（大家围绕 Rust 异步写出来的各种库和工具）都建立在这个简单的原语（最基础的小零件，别的功能都是拿它搭出来的）之上：poll、Pending/Ready、Waker。

</details>

***
