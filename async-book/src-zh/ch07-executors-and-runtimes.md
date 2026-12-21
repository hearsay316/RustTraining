# 7. 执行器和运行时 🟡

> **你将学到什么：**
> - 执行器到底干哪两件事：催单（poll，轮询），以及没人可催时怎样“高效休眠”
> - 六个重要名字：mio、io_uring、tokio、async-std、smol、embassy——它们各是什么、各管什么
> - 怎样根据自己的情况挑一个合适的运行时（有一张“决策树”带你一步步选）
> - 为什么写库的时候，最好别绑死在某一个运行时上

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **执行器（executor）**、**运行时（runtime）**：负责催单的服务台，不停地推动异步任务往前走。平时说话，这两个词常常混着用。
> - **poll（轮询）**：通俗地说就是催单，问一句“好了吗？”
> - **Future**：取餐小票，代表“一件将来才会有结果的事”。
> - **Waker**：取餐呼叫铃：事情有进展时按铃，叫执行器再来问。
> - **高效休眠**：一张能催的小票都没有时，执行器停下来等操作系统的通知，而不是不停地空转着问。
> - **I/O（输入 / 输出）**：程序和外面交换数据，比如从网络收数据、把文件从硬盘读进来。
> - **操作系统**：管着整台电脑的大管家。程序想读写网络、读写硬盘，都得请它帮忙。
> - **API**：一个库或者一个系统露在外面、让你调用的那些函数。可以想成“按钮面板”。
> - **mio、io_uring、tokio、async-std、smol、embassy**：这一章要出场的六个名字。tokio、async-std、smol、embassy 是运行时；mio 是运行时底下用到的 I/O 通知库；io_uring 是 Linux 内核提供的一种新功能。后面一个一个讲。
> - **决策树**：一张问答图。从第一个问题开始，每个问题只答“是”或“否”，顺着线往下走，最后落到一个答案上。

## 执行器是做什么的：催单 + 高效休眠

先打个比方。

> **💡 生活比喻**
> 接着第 1 章的快餐店说。服务台手里攥着一叠取餐小票。手里的票都“还没好”时，它不会每隔一秒就冲进后厨喊一嗓子——那样白费嗓子。它先跟后厨打好招呼：“哪道菜有进展，出个声。”然后坐下来歇着。后厨一出声，它马上起来，拿着对应的票去催单。
>
> 对应到程序里：小票是 Future；催单是 poll；后厨是操作系统（网络、硬盘这些慢家伙归它管）；“有进展就出个声”是操作系统的 I/O 通知功能；坐着歇着就是“高效休眠”——不去白白占用 CPU（电脑的处理器）。

回到技术本身。执行器有两项职责：

1. **Future 能往下做的时候，去 poll 它。** 哪张小票有进展了，就去问一句“好了吗？”
2. **所有 Future 都在等的时候，高效休眠。** 一张能催的票都没有，就歇着。歇的时候靠操作系统的 I/O 通知功能（API）：有动静，它自然会告诉你。

下面这张图，画的是一个执行器（例如 tokio）内部的分工。三个大方框是三个阵营：**执行器**、**任务**、**操作系统**；里面的小方框是各自手下的角色；箭头是“谁对谁做什么”。

```mermaid
graph TB
    subgraph Executor["执行器（例如 tokio）"]
        QUEUE["任务队列"]
        POLLER["I/O 轮询器<br/>（epoll/kqueue/io_uring）"]
        THREADS["Worker 线程池"]
    end

    subgraph Tasks
        T1["任务 1<br/>（HTTP 请求）"]
        T2["任务 2<br/>（数据库查询）"]
        T3["任务 3<br/>（文件读取）"]
    end

    subgraph OS["操作系统"]
        NET["网络栈"]
        DISK["磁盘 I/O"]
    end

    T1 --> QUEUE
    T2 --> QUEUE
    T3 --> QUEUE
    QUEUE --> THREADS
    THREADS -->|"poll()"| T1
    THREADS -->|"poll()"| T2
    THREADS -->|"poll()"| T3
    POLLER <-->|"注册/通知"| NET
    POLLER <-->|"注册/通知"| DISK
    POLLER -->|"唤醒任务"| QUEUE

    style Executor fill:#e3f2fd,color:#000
    style OS fill:#f3e5f5,color:#000
```

图里的角色，先认一遍：

- **任务 1、2、3**：交给执行器去做的三件异步工作（task）——HTTP 请求（向网站要东西）、数据库查询、文件读取。
- **任务队列**：执行器的待办名单。
- **Worker 线程池**：一群干活的工人（线程）。他们从队列里领任务，再对着任务催单：`poll()`。
- **I/O 轮询器**：执行器里专门盯着操作系统的帮手，用的是 epoll、kqueue、io_uring 这些工具。
- **网络栈、磁盘 I/O**：操作系统里管网络收发、管硬盘读写的两摊事。

再盯住 I/O 轮询器连出去的那几根线（两头都带箭头的，表示你来我往）：它先向操作系统“注册”（打招呼：“这个帮我盯着”）；有动静了，操作系统就“通知”它；它再把能往下做的任务**唤醒**，放回任务队列。这就是“高效休眠”的办法：没动静时谁都不用白问。

> **📖 名词解释**
> - **就绪（ready）**：这张小票现在可以往下做了，比如它等的网络数据已经到了。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。**线程池**就是一群随时待命的工人；Worker 的意思就是“干活的工人”。

### mio：基础设施层——最底层的 I/O 通知工具

先看最底下的一层。[mio](https://github.com/tokio-rs/mio)（Metal I/O）本身不是执行器。它是最底层的、跨平台的 I/O 通知库：Linux 的 `epoll`、macOS/BSD 的 `kqueue`、Windows 的 `IOCP`，都被它包成了同一副样子。

> **💡 生活比喻**
> 把 Linux、macOS、Windows 想成三家不同公司盖的楼，每家楼的“通知按钮”长得都不一样。mio 就像一个**万能转接头**：不管楼里装的是哪家的按钮，它都包成同一个插座。服务台（执行器）只要照一种方式按就行，换了楼也不用重新学。
>
> 对应到程序里：转接头是 mio；三家楼的按钮是 `epoll`、`kqueue`、`IOCP`；按按钮的服务台是 tokio、smol 这些执行器。

大多数开发者从来不用直接碰 mio：tokio 和 smol 都建在它上面。mio 只负责“告诉你有动静了”，不管 Future、Waker，也不管任务怎么排队——这些是上层的事。

> **📖 名词解释**
> - **库（library）**：别人写好、你可以直接拿来用的一包代码。
> - **跨平台**：在 Linux、macOS、Windows 这些不同的操作系统上都能用。
> - **`epoll` / `kqueue` / `IOCP`**：操作系统自带的“盯梢工具”。你让它盯着一批网络连线或文件，哪一个能读、能写了，它就报告。
> - **内核（kernel）**：操作系统最核心的那部分，网络、硬盘这些硬件归它直接管。程序要读写网络和文件，得请内核代办。
> - **文件描述符（file descriptor）**：内核发给程序的一块编号牌，代表一个打开着的东西——一个文件、一条网络连线。以后拿着编号牌找内核办事。
> - **socket（套接字）**：一条网络连线（或者连线的入口）在程序里的“插口”。

```rust
// mio 的用法示意（简化过）。三个关键动作：
// Poll::new() 造一个“通知器”；register() 向内核登记“这个东西有动静就告诉我”；
// poll.poll() 原地等着，等到有动静再醒来处理（也可以设一个最长等待时间）。
use mio::{Events, Interest, Poll, Token};
use mio::net::TcpListener;

let mut poll = Poll::new()?;  // 通知器，底下用的是 epoll / kqueue / IOCP

let mut events = Events::with_capacity(128);  // 空盒子，提前留好 128 个位置：装内核报上来的“有动静了”清单

let mut server = TcpListener::bind("0.0.0.0:8080")?;  // 守在 8080 号端口，等人来连

// 登记：这个 socket 一旦“有东西可读”就报告我。Token(0) 是自己起的编号，报告里带着它，就知道有动静的是谁
poll.registry().register(&mut server, Token(0), Interest::READABLE)?;

// 事件循环：一个不停转的圈，没动静时就歇着
loop {
    poll.poll(&mut events, None)?;  // 原地等到 I/O 事件（None = 不设时限，一直等）
    for event in events.iter() {
        match event.token() {
            Token(0) => { /* 编号 0：有新的人来连接服务器了 */ }
            _ => { /* 其他编号：别的东西可以读或写了 */ }
        }
    }
}
```

这段代码做了什么？前面几步是准备：造一个通知器 `poll`，准备一个装清单的空盒子 `events`，在 8080 号端口守着等人来连，再向内核登记。最要紧的是最后那个 `loop`，也就是**事件循环**。没动静时，`poll.poll()` 就歇着；一有动静，“有动静了”的清单装进 `events`，程序按编号一个一个处理，然后回去接着等。mio 做到这一步就停了，剩下的交给上层。

> **📖 名词解释**
> - **端口（port）**：同一个网络地址底下的不同“门牌号”。`0.0.0.0:8080` 就是守在这台电脑所有网络地址的 8080 号端口上。

### io_uring：基于完成的做法（未来的方向）

Linux 的 `io_uring`（要求内核 5.1 及以上）是一次根本性的转变。mio、epoll 用的是“基于就绪”（readiness-based）的 I/O 模型；io_uring 不走这条路，改用“基于完成”（completion-based）的模型。

> **💡 生活比喻**
> 同样是取餐，有两种办法。
>
> **基于就绪**（epoll、mio、tokio 的做法）：你问一句“我的好了吗？”店员说“好了，在台子上。”然后**你自己拿餐盒去台子边装**。装这一下通常很快，但毕竟要你自己动手，偶尔也得站住等一小会儿。
>
> **基于完成**（io_uring 的做法）：你先把空餐盒交给店员，说：“做好了直接装进这个盒子，连盒子一起还我。”然后你就去干别的。菜做好了，店员把**装好菜的盒子**递回给你。
>
> 对应到程序里：你是应用程序（下面简称“应用”），店员是内核（操作系统）。餐盒是**缓冲区**（buffer）：一块提前准备好的空位，用来装即将读进来的数据。

下面这段对照把两种办法各写成三步。原文是英文，读不懂没关系，后面有中文说明：

```text
Readiness-based (epoll / mio / tokio):
  1. Ask: "Is this socket readable?"     → epoll_wait()
  2. Kernel: "Yes, it's ready"           → EPOLLIN event
  3. App:   read(fd, buf)                → might still block briefly!

Completion-based (io_uring):
  1. Submit: "Read from this socket into this buffer"  → SQE
  2. Kernel: does the read asynchronously
  3. App:   gets completed result with data            → CQE
```

用中文说一遍，每边都是三步：

- **基于就绪**（epoll / mio / tokio）：
  1. 应用问一句：“这个 socket 可读了吗？”（`epoll_wait()`）
  2. 内核回答：“可读了。”（`EPOLLIN` 事件）
  3. 应用自己调用 `read(fd, buf)` 去读。注意：这一步仍然可能短暂地卡一下！
- **基于完成**（io_uring）：
  1. 应用提交一张任务单（SQE，提交队列里的一张单子）：“从这个 socket 读进这个缓冲区。”
  2. 内核在后台异步地把数据读完。
  3. 应用收到“已完成”的结果和数据（CQE，完成队列里的一张回执）。

> **📖 名词解释**
> - **应用**：“应用程序”的简称，也就是你自己写的那个程序。
> - **`fd`**：文件描述符的缩写。`read(fd, buf)` 就是“从 `fd` 那里读数据，装进 `buf`”。
> - **EPOLLIN**：epoll 报告的一种事件，意思是“这上面有数据可以读了”。

下面这张图把两种办法里的对答画了出来，左边是基于就绪，右边是基于完成：

```mermaid
graph LR
    subgraph "就绪模型（epoll）"
        A1["应用：准备好了吗？"] --> K1["内核：好了"]
        K1 --> A2["应用：现在 read()"]
        A2 --> K2["内核：这是数据"]
    end

    subgraph "完成模型（io_uring）"
        B1["应用：帮我读取这个"] --> K3["内核：处理中..."]
        K3 --> B2["应用：拿到结果和数据"]
    end

    style B1 fill:#c8e6c9,color:#000
    style B2 fill:#c8e6c9,color:#000
```

看图时注意：右边这条路里，“读取”这一步整个交给了内核。这就带来一个麻烦，叫**所有权挑战**。

> **💡 生活比喻**
> 餐盒交出去以后、还没还回来之前，它不在你手上，你也不能往里装别的东西。所以“基于完成”的办法里，盒子不是“借”给店员，而是整个送过去，做完了再还回来。
>
> 对应到程序里：餐盒是缓冲区 `buf`。送盒子的你是应用，收盒子的店员是内核。

技术上的说法是：io_uring 要求**内核一直占着缓冲区，直到操作做完**。可是 Rust 标准的 `AsyncRead` trait 写的是“借用缓冲区”——盒子还在你手里。两边对不上。所以 `tokio-uring` 用的是另一套 I/O trait。它收下**整个交出来**的缓冲区（所有权转移，move）。做完以后，它把**结果和缓冲区一起**还给你。

> **📖 名词解释**
> - **trait**：能力清单，规定“会做哪些事”。`AsyncRead` 就是“会异步地读数据”的那张清单。
> - **借用 / 所有权**：借用是向主人借来用一用，东西还归主人；所有权是说每个值都有唯一的主人，主人把它整个交出去（move）以后，自己就不能再用它了。

```rust
// 标准 tokio（基于就绪）——把缓冲区“借”出去：
let n = stream.read(&mut buf).await?;  // buf 只是借用，盒子还在你手里

// tokio-uring（基于完成）——把缓冲区整个“交”出去：
let (result, buf) = stream.read(buf).await;  // buf 被 move 交出去，做完再还回来
let n = result?;
```

两行代码看着差不多，差别在 `buf` 怎么传。第一行传的是 `&mut buf`（借用），读完以后 `buf` 还在你手里。第二行直接把 `buf` 传进去（交出去了），所以等回来的是一对值：`result` 和还回来的 `buf`。

下面看一个用 `tokio-uring` 读文件的例子，重点看 `buf` 的来龙去脉：

```rust
// Cargo.toml: tokio-uring = "0.5"
// 注意：只能在 Linux 上用，要求内核 5.1 及以上

fn main() {
    tokio_uring::start(async {  // 启动 tokio-uring 的运行时，开始跑里面这段异步代码
        let file = tokio_uring::fs::File::open("data.bin").await.unwrap();  // 打开文件
        let buf = vec![0u8; 4096];  // 准备一个 4096 字节（4KB）的缓冲区，先用 0 填满
        let (result, buf) = file.read_at(buf, 0).await;  // 把 buf 交出去，从第 0 个字节开始读；等回来的是结果和 buf
        let bytes_read = result.unwrap();
        println!("Read {} bytes: {:?}", bytes_read, &buf[..bytes_read]);  // 打印读了多少字节，以及读到的内容
    });
}
```

这段代码做了四件事：打开文件 `data.bin`；准备一个 4KB 的缓冲区；把缓冲区交给内核去读（`read_at(buf, 0)` 里的 `0` 表示从文件的第 0 个字节开始读）；最后拿回“结果 + 缓冲区”，打印读了多少字节、读到了什么。

把两种做法放在一起对比：

| 方面 | epoll（tokio） | io_uring（tokio-uring） |
|--------|--------------|----------------------|
| **模型** | 就绪通知 | 完成通知 |
| **系统调用** | `epoll_wait` + `read`/`write` | 批量提交 SQE / 收取 CQE，靠的是环形缓冲区 |
| **缓冲区所有权** | 应用自己保留（`&mut buf`） | 所有权转移（把 `buf` move 出去） |
| **平台支持** | Linux、macOS（kqueue）、Windows（IOCP） | 仅 Linux 5.1+ |
| **零拷贝** | 否（数据要拷一份到用户空间） | 是（靠提前登记的固定缓冲区） |
| **成熟度** | 生产级 | 实验阶段 |

> **📖 名词解释**
> - **系统调用（system call）**：程序开口请内核帮忙做一件事，比如读文件。每请一次，程序和内核之间就要“交接”一次。
> - **环形缓冲区（ring buffer）**：一个首尾相接的圈。io_uring 传任务单和回执，靠的就是它。
> - **用户空间 / 内核空间**：普通程序住的地方叫用户空间，内核住的地方叫内核空间。两边的数据不能随便共用，要拷一份过去。
> - **零拷贝**：数据不用再“转抄一遍”。
> - **吞吐量（throughput）**：单位时间里能处理完多少活。
> - **瓶颈**：整条流程里最慢、拖住全局的那一环。
> - **存储引擎**：专门管“把数据存进去、再找出来”的部件，数据库里就有它。**代理**：夹在中间，替双方转交请求的程序。
> - **生产级 / 实验阶段**：生产级是指已经能用在正式上线的产品里；实验阶段是指还在试验、可能变动。

> **何时使用 io_uring**：吞吐量很高的文件 I/O 或网络读写，而且瓶颈卡在系统调用太多。例子有数据库、存储引擎，还有要同时服务 10 万个以上（100k+）连接的代理。对大多数应用来说，标准 tokio 加 epoll 才是对的选择。

### tokio：一站式运行时（要什么有什么）

tokio 是 Rust 生态里占主导地位的异步（async）运行时。Axum、Hyper、Tonic 和大多数生产级 Rust 服务器，用的都是它。

> **💡 生活比喻**
> tokio 像一家**一站式大商场**：吃饭、看电影、修手机、取钱，一栋楼里全办齐。所以叫“一站式”——你要的，它这儿基本都有。
>
> 对应到程序里：商场是 tokio；里面一家家店铺，就是它的各种本事：计时器、网络读写、同步原语、文件、进程管理……

> **📖 名词解释**
> - **生态（ecosystem）**：围绕一个东西长出来的一整套相关库、工具，还有用它的人。“占主导地位”就是说用的人最多、围着它的库也最多。
> - **Axum、Hyper、Tonic**：三个很有名的 Rust 网络库，写服务器时经常用到。
> - **宏（macro）**：会写代码的代码，像印章：编译之前替你盖出一段代码。**属性宏**是其中一种，写在 `#[...]` 里。`#[tokio::main]` 就是一个，它会替你把运行时开起来。
> - **工作窃取（work-stealing）**：一群工人，各自面前有一个待办筐。谁的筐空了，就去别人满着的筐里“拿”几件活来干，忙闲就均匀了。负责这样派活的角色叫**调度器**（scheduler）。
> - **Cargo**：Rust 的管家工具，帮你下载依赖、编译、跑测试。`Cargo.toml` 是它的清单文件，写明程序要用哪些库。
> - **crate**：一个“包”（一整个程序或一个库）。

```rust
// Cargo.toml：
// [dependencies]
// tokio = { version = "1", features = ["full"] }

#[tokio::main]  // 属性宏：替你启动多线程运行时（默认的线程数 = CPU 核心数）
async fn main() {
    // 把一个 Future 交给后台去跑（可能换一个工人线程来跑），换回来一只“遥控器”（JoinHandle）
    let handle = tokio::spawn(async {
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;  // tokio 自己的计时器：睡 1 秒
        "done"
    });

    let result = handle.await.unwrap();  // .await 遥控器：等任务做完，取出结果
    println!("{result}");
}
```

这段代码做了什么？`#[tokio::main]` 这个属性宏替你启动一个多线程的运行时，用的是“工作窃取”的调度办法。运行时开起来以后，你的 `main` 函数就作为一个任务在里面跑，宏会一直等到它做完。

`tokio::spawn` 把一件异步的活交给后台去跑，换回来一只**遥控器**：`JoinHandle`。拿着它，你能等任务的结果（对它 `.await`），也能叫任务停下（调用 `.abort()`）。它自己也是一个 Future，所以代码里直接 `.await` 它：等上一秒，拿到结果 `"done"`，再打印出来。

还要留意计时器。这里用的是 tokio 自己的计时器，“睡”的这一秒里工人可以去干别的活。要是换成让操作系统的线程原地 sleep，这个工人就只能站在原地干等了。

**tokio 的能力清单**（它能帮你做的事）：

- **计时器**：闹钟。`sleep`（睡一会儿）、`interval`（每隔一段时间触发一次）、`timeout`（过了时限就不再等）。
- **I/O**：读写网络和文件。
- **TCP/UDP**：网络上传输数据的两套规矩。
- **Unix 套接字**：同一台电脑上，两个程序之间说话用的“插口”。
- **信号处理**：接收操作系统发来的“通知”，比如让你退出。
- **同步原语**：让几件事互相等待、不打架的工具——`Mutex`（一次只能进一人的房间）、`RwLock`（很多人可以同时读，但有人写的时候别人不能进）、`Semaphore`（只有若干张通行证，拿到才能进）、通道（快递传送带）。
- **文件系统**：读写文件、查看目录。
- **进程管理**：启动别的程序、等它们结束。
- **tracing 集成**：接上“行车记录仪”，记下程序一路都干了什么。

### async-std：标准库的“异步镜像版”

async-std 做的事，是用异步的版本照着标准库 `std` 的 API 再做一份——所以叫“镜像”。它不如 tokio 流行，但对初学者更友好。

> **💡 生活比喻**
> Rust 自带一个基础工具箱，叫标准库。async-std 把箱子里的工具照着原样，各做了一份“异步版”：名字一样、样子一样，只是用起来会“等人”。你在标准库里学过的用法，搬到 async-std 里基本不用重新学。
>
> 对应到程序里：标准库里的 `std::fs::read_to_string`（同步读文件），异步版就叫 `async_std::fs::read_to_string`——只是把开头的 `std` 换成了 `async_std`。

```rust
// Cargo.toml：
// [dependencies]
// async-std = { version = "1", features = ["attributes"] }

#[async_std::main]  // 属性宏：启动 async-std 运行时
async fn main() {
    use async_std::fs;
    let content = fs::read_to_string("hello.txt").await.unwrap();  // 异步读文件，用法和标准库几乎一样
    println!("{content}");
}
```

这段代码读出 `hello.txt` 的全部内容，再打印出来。除了多一个 `.await`，写法和标准库几乎一模一样——这就是“镜像”的意思。

### smol：极简运行时（小而轻）

smol 是一个小型、零依赖（zero-dependency，意思是不用为它拖进一大堆别的库）的异步运行时。它特别适合这样一种情况：你在写一个**库**，想加上异步功能，但不想逼着用你这个库的人非用 tokio 不可。

> **💡 生活比喻**
> 一个程序用到的库，就像出门带的行李：你带了一个箱子，箱子里可能还塞着别的小包，小包里又有东西……这叫“依赖树”。带得越多，安检（编译）越慢。smol 是一个轻便的小背包：东西少，收拾起来快。
>
> 对应到程序里：行李是依赖（你要用到的别的库），安检是编译；“轻便的小背包”就是 smol。

> **📖 名词解释**
> - **阻塞（blocking）**：站在原地干等，等的时候什么都干不了。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数。代码里 `|| { ... }` 这样的写法就是闭包。

```rust
// Cargo.toml：
// [dependencies]
// smol = "2"

fn main() {
    smol::block_on(async {  // 不用提前启动运行时，直接在这里把这段异步代码跑完
        let result = smol::unblock(|| {  // 把这件会阻塞（卡住）的活交给线程池去干
            std::fs::read_to_string("hello.txt")
        }).await.unwrap();
        println!("{result}");
    });
}
```

这段代码也读 `hello.txt`，分两步。`smol::block_on` 把括号里的异步代码跑完。`smol::unblock` 把读文件这件会阻塞的活交给线程池。为什么要 `unblock`？因为 `std::fs::read_to_string` 是同步的。读文件时，它会让调用它的工人站在原地等，这个工人手上的其他任务也就跟着动不了。`unblock` 把这种活交给线程池里的另一个工人去干。

### embassy：嵌入式异步（no_std，没有操作系统也能跑）

embassy 是给**嵌入式系统**用的异步运行时。它不用堆分配，也不需要 `std`。

> **💡 生活比喻**
> 前面几个运行时，都开在“有物业的大楼”里：要用水、要联系别的店，找物业（操作系统）就行。嵌入式世界没有物业：它是一块装在电饭煲、电子表、遥控玩具里的小芯片，没有 Windows、Linux 那样的操作系统。
>
> 所以 embassy 的办法是：**自己带一个闹钟，门口装一个门铃**。想等 500 毫秒？拧上芯片自带的计时器，然后歇着。时间一到，芯片按响“门铃”，执行器被叫醒，接着往下做。
>
> 对应到程序里：小芯片是微控制器；没有物业，就是 `no_std`（没有操作系统，也用不上标准库）；闹钟是硬件计时器；门铃是中断（interrupt）；门铃响了再去按呼叫铃（`Waker`），对应的 Future 才会被继续轮询。

> **📖 名词解释**
> - **嵌入式系统（embedded system）**：藏在电器、玩具、手表这类设备里面的小电脑。核心是一块叫**微控制器**（microcontroller）的芯片，存储很少。STM32、nRF52、RP2040 就是三种常见的微控制器。
> - **`no_std`**：不用 Rust 标准库（`std`）的环境。标准库的很多功能（文件、线程、网络）要靠操作系统才能用；没有操作系统，也就用不上 `std`。
> - **堆分配**：到“仓库”（堆）里临时借地方放东西。embassy 不用堆。数据只能放在“手边的文具盒”（栈）里，或者放在提前定好的位置。所以它也不需要 `alloc` crate（Rust 官方自带的、专门管堆分配的那个包）。
> - **裸金属（bare metal）**：程序直接跑在硬件上，底下没有操作系统。
> - **RTOS（实时操作系统）**：专门给小芯片用的迷你操作系统，传统做法靠它来管任务。embassy 用 async/await 代替了它。
> - **中断（interrupt）**：硬件打来的“紧急电话”。事情发生了（比如计时器到点），硬件就打断一下正在跑的程序，让它先处理这件事。
> - **LED**：会发光的小灯（发光二极管）。
> - **GPIO**：芯片上露在外面的“针脚”（引脚），可以输出高电平或低电平，可以想成电压高、电压低两种状态。

```rust
// 跑在微控制器上（例如 STM32、nRF52、RP2040）
#[embassy_executor::main]  // 属性宏：替你搭好 embassy 执行器，再把 main 交给它去跑
async fn main(spawner: embassy_executor::Spawner) {
    // 用 async/await 让 LED 一闪一闪——不需要 RTOS！
    let mut led = Output::new(p.PA5, Level::Low, Speed::Low);  // 把接 LED 的那根引脚（GPIO）包成一个能开关的“输出”
    loop {
        led.set_high();  // 点亮
        Timer::after(Duration::from_millis(500)).await;  // 让硬件计时器 500 毫秒以后叫醒我
        led.set_low();  // 熄灭
        Timer::after(Duration::from_millis(500)).await;  // 再等 500 毫秒
    }
}
```

这段代码让 LED 不停地闪：点亮，等 500 毫秒，熄灭，再等 500 毫秒，循环往复。关键是那两行 `.await`。等的时候芯片不用原地打转，执行器可以趁着这 500 毫秒去 poll 别的任务。叫醒它的是“中断”，不是操作系统的通知——因为这里根本没有操作系统，程序直接跑在硬件上。

### 运行时决策树：问自己五个问题

怎么用这张图？从菱形 `Q1` 开始，每个问题只答“是”或“否”，顺着线往下走。最后落到的长方形，就是推荐你用的运行时。

```mermaid
graph TD
    START["选择运行时"]

    Q1{"构建<br/>网络服务器？"}
    Q2{"需要 tokio 生态<br/>（Axum、Tonic、Hyper）？"}
    Q3{"构建库？"}
    Q4{"嵌入式 /<br/>no_std？"}
    Q5{"希望依赖<br/>最小化？"}

    TOKIO["tokio<br/>生态最完善，最流行"]
    SMOL["smol<br/>精简，无生态锁定"]
    EMBASSY["embassy<br/>嵌入式优先，无 alloc"]
    ASYNC_STD["async-std<br/>类似 std 的 API，适合学习"]
    AGNOSTIC["运行时无关<br/>只使用 futures crate"]

    START --> Q1
    Q1 -->|是| Q2
    Q1 -->|否| Q3
    Q2 -->|是| TOKIO
    Q2 -->|否| Q5
    Q3 -->|是| AGNOSTIC
    Q3 -->|否| Q4
    Q4 -->|是| EMBASSY
    Q4 -->|否| Q5
    Q5 -->|是| SMOL
    Q5 -->|否| ASYNC_STD

    style TOKIO fill:#c8e6c9,color:#000
    style SMOL fill:#bbdefb,color:#000
    style EMBASSY fill:#ffe0b2,color:#000
    style ASYNC_STD fill:#e1bee7,color:#000
    style AGNOSTIC fill:#bbdefb,color:#000
```

把图翻译成五问五答：

1. **你在做网络服务器吗？** 是 → 问第 2 题；不是 → 问第 3 题。
2. **你用得着 tokio 生态吗（Axum、Tonic、Hyper）？** 是 → 选 **tokio**：生态最完善，最流行。不是 → 问第 5 题。
3. **你在写库吗？** 是 → **运行时无关**：只用 `futures` crate 这类不属于任何运行时的零件。不是 → 问第 4 题。
4. **是嵌入式、`no_std` 的环境吗？** 是 → 选 **embassy**：嵌入式优先，不用堆分配（无 alloc）。不是 → 问第 5 题。
5. **你希望依赖越少越好吗？** 是 → 选 **smol**：精简，不绑定在哪个生态上。不是 → 选 **async-std**：API 像 `std`，适合学习。

> **📖 名词解释**
> - **运行时无关（runtime-agnostic）**：你的代码不依赖任何一个具体的运行时，谁来催单都行。
> - **`futures` crate**：一个只提供基础零件的包，不属于任何一个运行时。
> - **生态锁定（ecosystem lock-in）**：你的代码只能配某一家的工具，想换一家就得大改。“无生态锁定”就是不被绑住。

### 运行时对比表

四个运行时放在一起比一比。竖着看一列是一个运行时，横着看一行是同一件事上四个运行时的差别。表里不认识的词，表后面有小词典。

| 特性 | tokio | async-std | smol | embassy |
|---------|-------|-----------|------|---------|
| **生态系统** | 占主导地位 | 较小 | 极简 | 嵌入式领域 |
| **多线程** | 支持（工作窃取） | 支持 | 支持 | 不支持（单核） |
| **no_std** | 不支持 | 不支持 | 不支持 | 支持 |
| **计时器** | 内置 | 内置 | 通过 `async-io` | 基于 HAL |
| **I/O** | 自有抽象层 | 镜像 `std` | 通过 `async-io` | HAL 驱动 |
| **通道** | 丰富的套件 | 支持 | 通过 `async-channel` | 支持 |
| **学习曲线** | 中等 | 低 | 低 | 高（硬件知识） |
| **二进制体积** | 较大 | 中等 | 小 | 极小 |

> **📖 名词解释**
> - **内置**：运行时自己就带着，不用另外找。
> - **单核**：只有一个核、一个工人，没有几个工人同时干活这回事。
> - **自有抽象层**：tokio 自己包了一层 I/O 工具。
> - **HAL（硬件抽象层）**：把每种芯片不同的操作方法，包成统一的样子。“HAL 驱动”就是靠这些包好的工具去驱动硬件。
> - **套件**：一整套工具。
> - **学习曲线**：学会它有多费劲。低就是好学，高就是难学。
> - **二进制体积**：编译出来的程序文件有多大。
> - **`async-io` / `async-channel`**：smol 生态里两个单独的包，一个管 I/O 和计时器，一个管通道。

<details>
<summary>🏋️ <strong>练习：运行时对比</strong>（点击展开）</summary>

**挑战**：用三种不同的运行时（tokio、smol 和 async-std），各写一遍功能相同的程序。程序要做三件事：

1. 获取 URL（用 sleep 模拟）
2. 读取文件（用 sleep 模拟）
3. 打印两个结果

说明一下。“获取 URL”就是按网址去下载内容。“用 sleep 模拟”的意思是：程序并不真的去下载、读文件，只是“睡”上一小会儿，假装在干这件事。先自己动手写一写，再展开看答案。

这个练习想说明的是：三个运行时里，用 async/await 写出来的“正事”（业务逻辑）是一样的。不一样的只有运行时的启动部分。

<details>
<summary>🔑 参考答案（点击展开）</summary>

```rust
// 同一段异步“正事”，在三种运行时下各写一遍。
// 三个版本里，async 块里面的活儿完全一样；不一样的只有两处：入口，和计时器的函数。

// ----- tokio 版本 -----
// Cargo.toml: tokio = { version = "1", features = ["full"] }
#[tokio::main]  // 入口：tokio 运行时
async fn main() {
    let (url_result, file_result) = tokio::join!(  // 让括号里的两件事同时跑，等它们都做完
        async {
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;  // tokio 的计时器：睡 100 毫秒，假装在下载网页
            "Response from URL"
        },
        async {
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;  // 睡 50 毫秒，假装在读文件
            "Contents of file"
        },
    );
    println!("URL: {url_result}, File: {file_result}");
}

// ----- smol 版本 -----
// Cargo.toml: smol = "2", futures-lite = "2"
fn main() {
    smol::block_on(async {  // 入口：在普通的同步函数里把异步代码跑起来
        let (url_result, file_result) = futures_lite::future::zip(  // 作用和 join 差不多
            async {
                smol::Timer::after(std::time::Duration::from_millis(100)).await;  // smol 的计时器（底层是 async-io）
                "Response from URL"
            },
            async {
                smol::Timer::after(std::time::Duration::from_millis(50)).await;
                "Contents of file"
            },
        ).await;
        println!("URL: {url_result}, File: {file_result}");
    });
}

// ----- async-std 版本 -----
// Cargo.toml: async-std = { version = "1", features = ["attributes"] }
#[async_std::main]  // 入口：async-std 运行时
async fn main() {
    let (url_result, file_result) = futures::future::join(  // futures crate 里的 join
        async {
            async_std::task::sleep(std::time::Duration::from_millis(100)).await;  // async-std 的计时器
            "Response from URL"
        },
        async {
            async_std::task::sleep(std::time::Duration::from_millis(50)).await;
            "Contents of file"
        },
    ).await;
    println!("URL: {url_result}, File: {file_result}");
}
```

**核心洞察**：三个版本里，两个 `async` 块里面的活儿（睡一会儿、给出一句话）完全一样。也就是说，异步的业务逻辑，在三个运行时里是相同的。变了的只有两处：**入口**（程序从哪儿开始跑、运行时在哪儿被启动），以及**计时器和 I/O 的函数调用**。

所以，写库的时候最好只依赖 `std::future::Future`，不绑在某个具体的运行时上。这样的库，放到哪个运行时上都能用。这就是“运行时无关”的库设计宝贵的原因。

顺带一提，让两件事“同时做”的工具，三家也各叫各的名字，作用一样：`tokio::join!` 宏、`futures_lite::future::zip`、`futures::future::join`。

</details>
</details>

> **关键要点：执行器和运行时**
> - 执行器的职责：Future 能推进时就轮询它们；没有 Future 就绪时，靠操作系统的 I/O API 高效休眠
> - **tokio** 是服务器端的首选；**smol** 把依赖体积压到最小；**embassy** 专为嵌入式而生
> - 你的业务逻辑应该依赖 `std::future::Future`，不要依赖某个特定的运行时
> - io_uring（Linux 5.1+）是高性能 I/O 的未来方向，但它的生态系统还在成长中

> **另请参阅：** [第 8 章 — Tokio 深入探究](ch08-tokio-deep-dive.md) 看 tokio 内部是怎么运转的；[第 9 章 — 当 Tokio 不合适时](ch09-when-tokio-isnt-the-right-fit.md) 看 tokio 以外的替代方案

***
