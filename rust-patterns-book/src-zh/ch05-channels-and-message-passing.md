# 5. 通道与消息传递 🟢

> **你将学到：**
> - Rust 自带的通道 `std::sync::mpsc` 怎么用，什么时候该升级到 `crossbeam-channel`
> - 用 `select!` 同时盯着好几条通道，哪条先来消息就先处理哪条
> - 通道分“有界”和“无界”两种，以及背压（backpressure，下游忙不过来时让上游慢下来）该怎么用
> - 用 actor 模式，把会被多个线程一起改动的状态安全地管起来

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **通道（channel）**：一条快递传送带，一头送、一头收。负责送的那头叫**发送端**，负责收的那头叫**接收端**。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。平时程序只有一个工人从头干到尾；多开几个线程，就是多叫几个工人同时干活。跑 `main` 函数的那一条，叫**主线程**。
> - **生产者 / 消费者**：往传送带上放消息的工人，叫生产者；站在另一头取消息的工人，叫消费者。
> - **消息（message）**：顺着通道传过去的一个值，比如一段文字、一个数字。
> - **阻塞（block）**：工人停下手里的活，站在原地等，等到想要的东西来了才继续。

> **💡 生活比喻**
> 想一条快递分拣线：这头有人不停把包裹放上传送带，那头有人不停把包裹取走。放包裹的人不用认识取包裹的人，也不用同时到场——包裹先搁在传送带上，取的人有空了再来拿。
>
> 放包裹，对应程序里的发送；取包裹，对应接收。两个工人（线程）之间隔着一条传送带（通道）交接东西，谁都不用去碰对方手里的东西。

## std::sync::mpsc —— Rust 自带的标准通道

Rust 标准库（装好 Rust 就自带的那批工具）里就有一条现成的“传送带”，叫 `std::sync::mpsc`。mpsc 是 multi-producer, single-consumer 的缩写，意思是**多生产者、单消费者**通道：好几个工人可以同时往传送带上放东西，但站在尽头取东西的只能有一个人。

下面这个程序开了两个工人当生产者，各往通道里发 5 条消息；主线程守在另一头，把消息一条一条收下来。

```rust
// ===========================================================
// 核心概念：mpsc = 多生产者（multi-producer）单消费者（single-consumer）通道
// ===========================================================
// 这段代码演示了标准库通道的基本用法（mpsc：好几个工人往传送带上放，只有一个工人取）：
//   1. channel()  → 创建一对 (Sender, Receiver)，带一个没有上限的缓冲区（无界）
//   2. tx.clone() → 复制一份发送端，这样就做到了“多生产者”
//   3. tx.send()  → 发送消息（无界通道发送时永远不用等）
//   4. for msg in rx → Receiver 实现了 Iterator（迭代器），通道关闭时循环结束

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    // ↓ channel() 创建一个无界异步通道（“无界”：仓库没有上限；“异步”：发送方不用等接收方），
    //   交回一对值（专业叫法：元组）(Sender<T>, Receiver<T>)
    // → 签名：pub fn channel<T>() -> (Sender<T>, Receiver<T>)
    //   （签名就是函数的“样子”：括号里是给它什么，-> 后面是它交回什么）
    //   tx 是发送端，可以 Clone（所以能有多个生产者）；rx 是接收端，不能 Clone（所以只有一个消费者）
    let (tx, rx) = mpsc::channel();

    // ↓ tx.clone() 复制出一个 Sender，让两个线程（工人）一人拿一个发送端
    // → Sender 实现了 Clone trait（trait 是“能力清单”：实现了它，就说明会做清单上的事）
    // → 几个发送端内部靠 Arc 共用同一条底层队列（Arc：几个人共用一件东西，上面记着有几人在用）
    // → 复制很便宜（只是复制一个 Arc 指针）
    let tx1 = tx.clone(); // 为了有多个生产者，复制一个发送端

    // ↓ thread::spawn 在一条新的操作系统线程里运行闭包，并交回一个 JoinHandle
    // → 签名：pub fn spawn<F, T>(f: F) -> JoinHandle<T>
    //   要求 F: FnOnce() -> T + Send + 'static
    //   （Send：这个闭包能放心地搬到别的线程去用；'static：它手里没有借来的、可能半路消失的东西）
    //   move 关键字把 tx1 的所有权交给闭包（这样才能满足 'static）
    thread::spawn(move || {
        for i in 0..5 {
            // ↓ send() 把一个值 T 通过通道送给接收端
            // → 签名：pub fn send(&self, t: T) -> Result<(), SendError<T>>
            //   无界通道发送时永远不用等（代价是堆内存一直涨）；接收端已经被丢弃时，交回 Err
            //   unwrap() 在出错时 panic（程序报错停下）—— 生产代码应该好好处理 SendError
            tx1.send(format!("producer-1: msg {i}")).unwrap();
            // → sleep 让当前线程睡够指定的时间再醒，用来假装“干活要花时间”
            thread::sleep(Duration::from_millis(100));
        }
    });
    // 注意：上面的闭包结束时，tx1 就被 drop（丢弃）了 —— 一个 Sender 消失

    // 第二个生产者：move 把原来的 tx 交进闭包（交出去以后，main 这里就不能再用 tx 了）
    thread::spawn(move || {
        for i in 0..5 {
            tx.send(format!("producer-2: msg {i}")).unwrap();
            thread::sleep(Duration::from_millis(150));
        }
    });
    // 注意：现在原来的 tx 也被 drop 了 —— 所有 Sender 都消失了

    // ↓ Receiver 实现了 IntoIterator（“能被 for 循环一条一条取”的能力），每转一圈取到一条消息
    // → 等“所有 Sender 都被 drop，而且队列也取空了”，循环就自己结束
    // → 这就是通道关闭的标准信号：再也不会有任何生产者送东西来了
    for msg in rx {
        println!("Received: {msg}");
    }
    println!("All producers done.");
}
```

> **📖 名词解释**（上面代码里出现的写法）
> - **闭包（closure）**：像 `move || { ... }` 这样的一小段代码。它可以存起来、以后再调用，像一个小小的函数，还能记住它外面用到的变量。`||` 是它空着的“参数栏”。
> - **`move`**：写在闭包前面，意思是“它用到的变量，所有权归它了”。所有权就像一件东西的唯一主人：主人把它交出去（move）以后，自己就不能再用了。
> - **`Clone`**：把一样东西再复制出一份的能力。`tx.clone()` 就是再做出一个发送端。
> - **`drop`**：把一个值扔掉。它的主人不要它了，Rust 会顺手把它清理干净。
> - **`thread::spawn`**：再叫一个工人来，让他去跑你给的那段闭包。它会交回一张叫 `JoinHandle` 的凭证，以后拿它找这个工人要结果。
> - **`Result` 与 `unwrap()`**：`Result` 是一个盒子，要么装着成功 `Ok`，要么装着失败 `Err`。`unwrap()` 直接把成功的结果拿出来；万一里面是失败，程序就 panic（当场报错停下）。
> - **堆（heap）**：内存（程序运行时放东西的地方）里的大仓库，空间大，但要登记、找起来慢一点。通道里排队的消息就放在这里。

对照比喻：`tx` 和 `tx1` 像两张寄件卡，背后连着同一条传送带。两个工人各拿一张，放完 5 个包裹就下班，手里的卡也跟着作废（被 drop）。主线程拿着唯一的取件卡 `rx`，在传送带尽头一个个地取；等所有寄件卡都作废、传送带也空了，取件的工作才结束。

这里要记住一条约定：**发送端全部消失，就等于传送带关门。** 最后那个 `for` 循环不是靠谁喊“停”才停的，靠的就是这个信号。

> **注意：** 例子在 `.send()` 后面写了 `.unwrap()`，是为了让代码短一点。可如果接收端已经被丢弃，`.unwrap()` 会让程序 panic。生产代码（真正发布出去、给人实际使用的代码）应该好好处理 `SendError`，而不是让程序直接崩掉。

**关键特性**：
- 默认是**无界**的：传送带后面想堆多少就堆多少。要是消费者取得太慢，东西会越堆越多，最后可能把内存占满。
- `mpsc::sync_channel(N)` 可以创建带背压的**有界**通道（下一小节就讲）。
- `rx.recv()` 会阻塞当前线程，直到有一条消息到了才继续往下走。
- `rx.try_recv()` 不等，立刻返回；要是这一刻没有现成的消息，就返回 `Err(TryRecvError::Empty)`。
- 当所有 `Sender` 都被丢弃时，通道就关闭了。

“无界”听起来方便，其实藏着隐患。先打个比方。

> **💡 生活比喻**
> 餐厅后厨出菜特别快，端菜的服务员却走得慢。出餐口就是那块放菜的地方：
> - **无界通道**像一块想放多大就有多大的台子。厨师永远不用等，但菜会越堆越多，最后把整个餐厅堆满。
> - **有界通道**像一个只有 10 个格子的架子。格子满了，厨师就得停下，等服务员端走一盘，才能再放一盘。厨师的速度被服务员的速度从后面“顶”住了——这就是**背压**：下游慢了，上游只能跟着慢。
>
> 对应到程序里：厨师是生产者，服务员是消费者，架子是**缓冲区**（通道里暂存消息的地方），格子的数目就是通道的容量。

```rust
// ===========================================================
// 有界通道：靠一个容量固定的缓冲区，实现背压（backpressure）
// ===========================================================
// 当消费者跟不上生产者时，有界通道会让发送方停下来等，
// 这样消息队列就不会无限变长、把内存占光（这种情况叫 OOM，内存耗尽）。
// （缓冲区：通道里暂存消息的那几个格子；格子数固定，放满了就得等。）

// ↓ sync_channel(N) 创建一个容量为 N 的有界通道（最多攒下 N 条消息）
// → 签名：pub fn sync_channel<T>(bound: usize) -> (SyncSender<T>, Receiver<T>)
//   SyncSender::send 在缓冲区满时会阻塞当前线程（这就是背压！）
//   bound = 0 表示会合通道（rendezvous，容量为零、两边必须同时到场才能交接的通道）：send 阻塞直到 recv 就绪
let (tx, rx) = mpsc::sync_channel(10); // 缓冲区容量为 10

thread::spawn(move || {
    for i in 0..1000 {
        // ↓ 当缓冲区已满（已有 10 条消息还没人取走）时，send 会停下来等
        // → 这就是“背压”：生产者被迫等消费者，天然形成限流机制（活不会来得太快）
        // → 签名：pub fn send(&self, t: T) -> Result<(), SendError<T>>
        tx.send(i).unwrap(); // 缓冲区已满就等 —— 自然而然的背压
    }
});
```

> **注意：** 这里用 `.unwrap()` 同样是为了简洁。生产代码里应该处理 `SendError`（意思是接收端已经被丢弃），而不是让程序 panic。

### crossbeam-channel —— 生产环境的主力

`std::sync::mpsc` 的接收端没法复制，所以同一条通道只能有一个消费者站在尽头取。想让好几个人一起取，就得换一个工具：`crossbeam-channel`。它是 Rust 社区做的一个第三方库，也就是一个 **crate**（“包”）。把它登记到 `Cargo.toml` 的依赖清单里，Cargo（Rust 的管家工具，帮你下载依赖、编译、跑测试）就会替你下载好。

在**生产环境**（程序真正上线、给真实用户用的地方）里，大家几乎都默认用它，所以说它是通道的“事实标准”。它比 `std::sync::mpsc` 更快，还支持多个消费者，这种通道叫 `mpmc`（多生产者、多消费者）。

> **💡 生活比喻**
> mpsc 是一条只配了一名分拣员的快递线：不管多少人往传送带上放包裹，能取包裹的永远只有他一个，别人想帮忙也插不上手。mpmc 则在线的尽头多安排了几名分拣员，他们盯着同一条传送带：一个包裹只能被其中一个人拿走，谁有空谁取。
>
> 对应到程序里：分拣员是线程，“站在尽头取货的资格”是 `Receiver`，`rx.clone()` 就是再发一份资格（`rx2`），让第二个消费者也能取。

```rust,ignore
// ===========================================================
// crossbeam-channel：支持多生产者、多消费者（MPMC）的高性能通道
// ===========================================================
// 它和 std::sync::mpsc 的关键区别：
//   1. Receiver 也可以 Clone —— 做到真正的多消费者（工作窃取模式：谁有空，谁来取活干）
//   2. 性能更高（用的是经过优化的无锁算法：不用锁，也能让多个线程安全地同时操作）
//   3. 提供 select! 宏，可以同时盯着多条通道，哪条先来消息就处理哪条

// 要用这个包，得先把它登记进 Cargo.toml（Cargo 是 Rust 的管家工具，会替你下载）：
// Cargo.toml:
//   [dependencies]
//   crossbeam-channel = "0.5"
use crossbeam_channel::{bounded, unbounded, select, Sender, Receiver};
use std::thread;
use std::time::Duration;

fn main() {
    // ↓ bounded::<T>(n) 创建一个容量为 n 的有界 MPMC 通道
    // → 签名：pub fn bounded<T>(cap: usize) -> (Sender<T>, Receiver<T>)
    //   <T> 是泛型留的“空格”（代码模板里等着我填类型的地方），::<String> 就是把类型 String 填进去
    //   Sender 和 Receiver 都实现了 Clone —— 这是 MPMC 的关键
    let (tx, rx) = bounded::<String>(100);

    // 多个生产者：每个线程各复制一份 tx
    for id in 0..4 {
        let tx = tx.clone(); // → Sender::clone 很便宜，大家共用同一条底层队列
        thread::spawn(move || {
            for i in 0..10 {
                // → send 在缓冲区满时会阻塞；它返回的是 ()（不会因为接收端消失而返回 Err）
                tx.send(format!("worker-{id}: item-{i}")).unwrap();
            }
        });
    }
    // ↓ drop 掉原始 tx：要等所有复制出来的发送端也被 drop，通道才会关闭
    // → 这是让消费者的 for/while 循环能正常退出的关键
    drop(tx); // 丢掉原始发送端，通道才有可能关闭

    // ↓ rx.clone() —— crossbeam 允许多个消费者！std::sync::mpsc 做不到这一点
    // → 几个 Receiver 共用同一条队列；每条消息只会被其中一个消费者取走
    let rx2 = rx.clone();
    let consumer1 = thread::spawn(move || {
        // ↓ recv() 停下来等下一条消息（没等到就一直等）
        // → 签名：pub fn recv(&self) -> Result<T, RecvError>
        //   通道关闭时（所有 Sender 被 drop，而且队列为空）返回 Err
        while let Ok(msg) = rx.recv() {
            println!("[consumer-1] {msg}");
        }
    });
    // 第二个消费者：从同一条队列里取，写法和上面一样
    let consumer2 = thread::spawn(move || {
        while let Ok(msg) = rx2.recv() {
            println!("[consumer-2] {msg}");
        }
    });

    // ↓ join() 让当前线程停下来等，直到那个线程干完活
    // → 签名：pub fn join(self) -> Result<T, Box<dyn Any + Send>>
    //   那个线程 panic 了就返回 Err；这时再 unwrap，当前线程也会再 panic 一次
    consumer1.join().unwrap();
    consumer2.join().unwrap();
}
```

代码里有一行容易被当成废话：`drop(tx)`。其实它很关键。前面每次 `tx.clone()` 都只是多做出一个发送端，最原始的那个 `tx` 还攥在 `main` 手里。不把它扔掉，通道就永远关不了，两个消费者的 `while let` 循环会一直等下去，`join()` 也就永远等不到头。

### 通道选择：用 select! 同时盯着好几条通道

有时你不只想盯一条通道。比如一边等任务，一边每隔一阵报个平安，还要防着“等太久”。`select!` 就是干这个的：同时盯着好几条通道，哪条先来消息就先处理哪条。Go 语言里也有一个很像的写法，叫 `select`。

> **💡 生活比喻**
> 值班员的桌上有三部对讲机：一部是工作指令，一部每秒“滴”一声（意思是“我还在岗位上”），还有一部在 10 秒后响一次、以后再也不响的闹钟。值班员同时听着三部，哪部先响就先接哪部；闹钟一响，他就下班。
>
> 对应到程序里：值班员是跑 `select!` 的那个线程，三部对讲机是三条通道，`recv(...)` 是“接起其中一部”。

> **📖 名词解释**
> - **宏（macro）**：会写代码的代码，像印章：编译之前替你盖出一模一样的一段代码。名字后面带 `!` 的都是宏，比如 `println!`、`format!`、`select!`。
> - **就绪（ready）**：这条通道上已经有消息可以取了。
> - **饥饿（starvation）**：某条通道一直轮不上被处理，消息一直“饿”在那儿。
> - **`tick(d)` / `after(d)`**：两个小闹钟。`tick(d)` 每隔 d 这么长时间响一次；`after(d)` 过了 d 这么长时间响一次，然后就不再响了。
> - **`Instant`**：一个“时刻”的值，就像钟表上读到的一个读数。

```rust,ignore
// ===========================================================
// select! 宏：同时盯着多条通道，谁先就绪就处理谁
// ===========================================================
// 它很像 Go 的 select 语句。crossbeam 的 select! 会：
//   1. 随机打乱挑选就绪分支的顺序（防止饥饿：某条通道总轮不上）
//   2. 阻塞，直到至少有一个分支就绪（就绪：这条通道已经有消息可取）
//   3. 常用于：工作通道 + 心跳定时器 + 超时退出，三样配在一起

use crossbeam_channel::{bounded, tick, after, select};
use std::time::Duration;

fn main() {
    let (work_tx, work_rx) = bounded::<String>(10);
    // ↓ tick(d) 创建一个周期性触发器：每隔 d 这么长的时间，自动发出一个 Instant（时刻）
    // → 常用于心跳（隔一阵报一声“我还在”）或定期轮询（隔一阵问一次）
    let ticker = tick(Duration::from_secs(1));        // 周期性心跳
    // ↓ after(d) 创建一个一次性超时器：过了 d 这么长的时间，发出一个 Instant，然后就结束了
    // → 常用于控制“总共最多等多久”
    let deadline = after(Duration::from_secs(10));     // 一次性超时

    // 生产者（往工作通道里发任务的工人）
    let tx = work_tx.clone();
    std::thread::spawn(move || {
        for i in 0..100 {
            tx.send(format!("job-{i}")).unwrap();
            std::thread::sleep(Duration::from_millis(500));
        }
    });
    // 同样，丢掉 main 手里的原始发送端，通道才关得了
    drop(work_tx);

    loop {
        // ↓ select! 宏：同时等着好几条通道的 recv 操作
        // → 写法：recv(channel) -> msg => { ... }
        //   意思是“这条通道来消息了：把它存进 msg，然后执行花括号里的代码”
        //   msg 的类型是 Result<T, RecvError>：是 Err 就说明通道关闭了
        select! {
            recv(work_rx) -> msg => {
                match msg {
                    Ok(job) => println!("Processing: {job}"),
                    Err(_) => {
                        println!("Work channel closed");
                        break;
                    }
                }
            },
            recv(ticker) -> _ => {
                println!("Tick — heartbeat");
            },
            recv(deadline) -> _ => {
                println!("Deadline reached — shutting down");
                break;
            },
        }
    }
}
```

> **与 Go 对比**：这个写法和 Go 语言里对通道的 `select` 语句完全是同一个路子。
> crossbeam 的 `select!` 宏也会随机打乱挑选的顺序来防止饥饿，这一点和 Go 一样。

为什么要随机？好几条通道差不多同时来了消息，要是不随机、每次都固定先挑同一条，其他几条就可能一直被挤掉。随机挑，就没有谁注定吃亏。

### 有界 vs 无界，以及背压

三种通道放在一起对比。表里的词不认识没关系，表后面有小词典：

| 类型 | “满了”的时候会怎样 | 占用的内存 | 什么时候用 |
|------|-------------------|--------|----------|
| **无界（Unbounded）** | 永远不用等，只会越堆越多（堆不断增长） | 没有上限 ⚠️ | 很少用——只有生产者比消费者慢的时候才考虑 |
| **有界（Bounded）** | `send()` 停下来等，直到有空位 | 固定 | 生产环境的默认选择——防止 OOM（内存耗尽） |
| **会合（Rendezvous）**（`bounded(0)`） | `send()` 停下来等，直到接收方准备好 | 无 | 需要让两个线程同步、当面交接时 |

> **📖 名词解释**
> - **无界（Unbounded）**：没有容量上限。
> - **有界（Bounded）**：容量有上限，比如 10 个格子。
> - **会合（Rendezvous）**：容量是 0，根本不存东西。相当于两人当面交接：东西必须从一只手直接交到另一只手，谁先到就得站着等另一个人。
> - **OOM（out of memory）**：内存耗尽。内存是程序运行时放东西的地方，像一张有限大的工作台，堆满了就再也放不下。
> - **同步**：让两个线程在交接的那一刻“对上时间”——一方送出去的那一瞬间，另一方正好在接。

```rust
// ===========================================================
// 会合通道（rendezvous channel）：容量为零，东西直接交到对方手里
// ===========================================================
// bounded(0) 创建的通道没有缓冲区（连一个格子都没有）：
//   send 会阻塞，直到 recv 也被调用 —— 两端必须“会合”（同时到场）
//   这是最强的同步原语（原语：最基础的一种工具）：发送方和接收方完全同步

// ↓ bounded(0) → 容量为 0 的有界通道
// → 等价于 Go 的无缓冲 channel
let (tx, rx) = crossbeam_channel::bounded(0);
// tx.send(x) 会一直阻塞，直到 rx.recv() 被调用；反过来也一样。
// 这把两个线程精确地同步在了一起：谁先到，谁就站着等另一个。
```

什么时候会用到会合通道？当你希望两个线程“碰个头”再各走各的：一个线程必须等另一个线程把东西接走，才能往下做。

**规则**：在生产环境里，始终用有界通道——除非你能证明生产者的速度永远不会超过消费者。

### 用通道实现 Actor 模式

先打个比方。

> **💡 生活比喻**
> 把班级的图书角想成一份“会被改动的状态”。
>
> 办法一（互斥锁）：在图书角门上挂一把锁。谁想动书，都得先拿钥匙开门进去，干完再出来把钥匙还回去。
>
> 办法二（actor 模式）：只让图书管理员一个人管图书角。谁想借书、还书、查书目，都得写张纸条塞进窗口；管理员按收到的顺序，一张一张处理。想查书目的纸条上还附一个回信信封，他把结果写好装进去，递回来。
>
> 对应到程序里：图书角是变量 `count`，图书管理员是 actor 线程，纸条是 `CounterMsg` 消息，收纸条的窗口是通道，回信信封是“回复通道”。

Actor 模式就是这样用通道来**串行化**对可变状态的访问的：所有修改都排成一队，一张纸条一张纸条地做，不会有两个工人同时抢着改同一份东西，所以不需要互斥锁（mutex）。

> **📖 名词解释**
> - **actor**：专门看管一份状态、只靠收消息干活的那个线程（工人）。
> - **串行化（serialize）**：一件接一件按顺序做，不同时进行。
> - **可变状态**：会被修改的数据，这里是变量 `count`。
> - **互斥锁（mutex）**：一间一次只能进一个人的房间：进去拿钥匙（加锁），出来把钥匙还回去（解锁）。
> - **句柄（handle）**：遥控器。手里拿着它，就能给 actor 发消息；它里面其实只装着一个发送端。
> - **枚举（enum）与命令模式（command pattern）**：枚举是“多选一”的盒子；命令模式是把“想让它做的事”写成一条条消息。`CounterMsg` 就是一个枚举：要么是加一，要么是减一，要么是查询。`match` 则按盒子里是哪种情况分头处理。
> - **回复通道（reply channel）**：随消息一起递过去的回信信封。
> - **fire-and-forget**：发完就不管了，不等回音。
> - **`Send` / `Sync`**：两张能力清单（trait）。`Send` 说“这种值可以放心地搬到别的线程去用”；`Sync` 说“几个线程可以同时共用它”。

```rust
// ===========================================================
// Actor 模式：用通道让“修改变量”一件事接一件事地排队做，用不着互斥锁
// ===========================================================
// 核心思想：状态只存在一个线程（这个线程就是 actor）里面，外面的人只能发消息请它代为操作。
//   - 外面的人手里只有一个很轻的 Counter 句柄（遥控器，里面只装着一个 Sender），可以 Clone
//   - actor 线程独占 count，把所有消息一条一条按顺序处理 —— 天然线程安全
//   - 查询操作靠一条“回复通道”（reply channel）把结果送回来

use std::sync::mpsc;
use std::thread;

// actor 能接收的消息类型（命令模式：把“想让它做的事”写成一条条消息）
enum CounterMsg {
    Increment,
    Decrement,
    // ↓ Get 携带一条回复通道：actor 处理后通过它回传 i64（一种整数类型）
    // → 这种“把回复通道塞进消息里”的做法，是 actor 做“请求/响应”的标准写法
    Get(mpsc::Sender<i64>), // 回复通道
}

// actor 本体：被看管的数字 count，加上收纸条的窗口 rx
struct CounterActor {
    count: i64,
    rx: mpsc::Receiver<CounterMsg>,
}

impl CounterActor {
    // 新建一个 actor：计数从 0 开始
    fn new(rx: mpsc::Receiver<CounterMsg>) -> Self {
        CounterActor { count: 0, rx }
    }

    // ↓ run 消费 self（把 actor 自己用掉），进入消息循环，直到通道关闭（所有 Sender 被 drop）
    fn run(mut self) {
        // ↓ recv() 阻塞等待下一条消息；返回 Err 时循环结束
        // → 通道关闭 = 所有 Counter 句柄被 drop = actor 该退出了
        while let Ok(msg) = self.rx.recv() {
            // 按纸条上的命令分头处理
            match msg {
                CounterMsg::Increment => self.count += 1,
                CounterMsg::Decrement => self.count -= 1,
                CounterMsg::Get(reply) => {
                    // ↓ reply.send 通过嵌在消息里的回复通道，把当前计数送回去
                    // → 故意不管返回值：调用方可能刚发完消息就不等结果了
                    let _ = reply.send(self.count);
                }
            }
        }
    }
}

// actor 句柄（遥控器）—— 复制很便宜，而且 Send + Sync（因为它只装着一个 Sender）
// #[derive(Clone)] 让编译器自动替我们写好“复制一份”的代码
#[derive(Clone)]
struct Counter {
    tx: mpsc::Sender<CounterMsg>,
}

impl Counter {
    // ↓ spawn 创建 actor 线程并返回句柄
    fn spawn() -> Self {
        let (tx, rx) = mpsc::channel();
        // → 在新线程中运行 actor，rx 的所有权被 move 进去
        thread::spawn(move || CounterActor::new(rx).run());
        // 把发送端 tx 装进遥控器，交出去
        Counter { tx }
    }

    // ↓ 加一、减一这两个操作：只是发一条消息，发完立刻返回（fire-and-forget，“发完就不管”）
    fn increment(&self) { let _ = self.tx.send(CounterMsg::Increment); }
    fn decrement(&self) { let _ = self.tx.send(CounterMsg::Decrement); }

    // ↓ get 是同步的“请求/响应”：发出查询，然后阻塞等待回复
    fn get(&self) -> i64 {
        // ↓ 临时建一条“回复通道”，专门用于这次查询
        let (reply_tx, reply_rx) = mpsc::channel();
        // → 把 reply_tx（回复通道的发送端）随消息一起发给 actor
        self.tx.send(CounterMsg::Get(reply_tx)).unwrap();
        // ↓ recv 阻塞等待 actor 通过回复通道回传结果
        // → 因为 actor 是一条一条按顺序处理的，所以回复的值一定是最新的状态
        reply_rx.recv().unwrap()
    }
}

fn main() {
    let counter = Counter::spawn();

    // 一共开 10 个线程，每个线程让 counter 加 1000 次
    // ↓ 多个线程可以同时放心地使用 counter —— 完全不需要 mutex！
    // → 因为真正的状态只存在于 actor 线程里面，别的线程碰不到它
    let handles: Vec<_> = (0..10).map(|_| {
        let counter = counter.clone(); // → 句柄复制，很便宜
        thread::spawn(move || {
            for _ in 0..1000 {
                counter.increment();
            }
        })
    }).collect();

    // 等上面 10 个线程都发完消息，再查询
    for h in handles { h.join().unwrap(); }
    println!("Final count: {}", counter.get()); // 10000
}
```

十个线程各发 1000 条“加一”，一共 10000 条。`join()` 保证这 10000 条全都发完之后，主线程才发出“查询”。查询排在队尾，actor 处理到它时，前面 10000 条“加一”已经做完，所以结果是 10000。

> **何时使用 actor vs 互斥锁**：下面三种情况，用 actor 很合适——
> - 状态有复杂的**不变式**（必须时时刻刻都成立的规矩，比如“转账前后，两个账户的总额不能变”）；
> - 每个操作要花比较长的时间；
> - 你想让访问排成一队，又不想操心**锁顺序**（同时要用好几把锁时，先拿哪把、后拿哪把）。
>
> 如果只是很短的一段**临界区**（一次只许一个线程进去的那段代码），用互斥锁更简单。

> **核心要点 —— 通道**
> - `crossbeam-channel` 是生产环境的主力——比 `std::sync::mpsc` 更快，功能也更丰富
> - `select!` 用“声明式”的通道选择，替你省掉了复杂的多来源轮询：你只写明要盯哪几条通道，怎么盯交给它
> - 有界通道提供天然的背压；无界通道有 OOM 的风险

> **参见：** [第 6 章 —— 并发](ch06-concurrency-vs-parallelism-vs-threads.md) 讲线程、互斥锁（`Mutex`）和共享状态。[第 16 章 —— Async](ch16-asyncawait-essentials.md) 讲异步通道（`tokio::sync::mpsc`）。

---

### 练习：基于通道的工作线程池 ★★★（约 45 分钟）

用通道搭一个**工作线程池**（thread pool）：先叫来一群工人（线程），再让一个人专门派活。要求做到：

- 分发器（dispatcher，派活的那个人）通过通道把 `Job` 结构体（一项任务）发出去
- N 个工作线程从通道里取任务来做，做完把结果发回来（N 由你自己决定）
- 用 `std::sync::mpsc`，再配合 `Arc<Mutex<Receiver>>`，让这群工人共用同一个接收端，也就是一份共享的工作队列

这道题有个坎：`std::sync::mpsc` 的接收端不能像 crossbeam 那样复制出多份。所以得想办法，让好几个工人共用同一份接收端，而且同一时刻只能有一个人在用。

> **📖 名词解释**
> - **`Arc`**：几个人共用一件东西，上面记着“现在有几人在用”，最后一个走的人负责关灯。
> - **`Mutex`**（互斥锁）：一间一次只能进一个人的房间：进去拿钥匙（加锁），出来把钥匙还回去（解锁）。
> - **`Receiver`**：通道的接收端。
> - **`MutexGuard`**：调用 `lock()` 拿到的那把钥匙。它被 drop 的时候，锁自动解开。
> - **结构体（struct）**：把几个相关的值打包成一种新类型。`Job` 和 `JobResult` 都是结构体。
>
> 前三样套在一起，意思是：这个接收端归大家共用，但同一时刻只能有一个人进去用它。

> **💡 生活比喻**
> 餐厅后厨：领班把订单夹到一个大家都能看到的订单架上，几个厨师谁有空，谁就来撕一张订单回去做，做完把菜放到出餐口。订单架上挂着一把锁：撕订单时先开锁，撕完马上锁上，然后才回自己的灶台慢慢做菜——没有人会端着整个订单架去做菜。
>
> 对应到程序里：领班是分发器，厨师是工作线程，上了锁的订单架是那个大家共用的接收端，出餐口是结果通道。“先开锁、撕完马上锁上”，就是代码里那对花括号的作用。

<details>
<summary>🔑 答案</summary>

```rust
// ===========================================================
// 工作线程池：派发任务 → 多个 worker 同时干活 → 汇总结果
// ===========================================================
// 经典写法：一个大家共用的“工作队列”（Arc<Mutex<Receiver>>），
//   多个 worker 抢着从里面取任务，谁抢到谁做，互相不干扰。
// 关键点：
//   1. Arc<Mutex<Receiver>> 让多个线程共用一个 Receiver
//   2. 锁只守住“取出一条任务”这一瞬间，被锁住的代码极短（临界区极短）
//   3. 用两条互不相干的通道：job 通道（派任务）+ result 通道（收结果）

use std::sync::mpsc;
use std::thread;

// 一项任务：一个编号，加上要处理的文字
struct Job {
    id: u64,
    data: String,
}

// 一项任务的处理结果：是哪项任务、做出了什么、是哪个 worker 做的
struct JobResult {
    job_id: u64,
    output: String,
    worker_id: usize,
}

// worker_pool：把一批任务 jobs 交给 num_workers 个工人，交回全部结果
fn worker_pool(jobs: Vec<Job>, num_workers: usize) -> Vec<JobResult> {
    // ↓ 任务通道：主线程往里派任务，worker 从里取任务
    let (job_tx, job_rx) = mpsc::channel::<Job>();
    // ↓ 结果通道：worker 往里发结果，主线程从里收结果
    let (result_tx, result_rx) = mpsc::channel::<JobResult>();

    // ↓ Arc<Mutex<Receiver>> —— 让多个线程共用同一个接收端
    // → Arc 提供“共享所有权”（几个人共用一件东西）；Mutex 保护 recv()，不让它被几个线程同时调用
    // → std::sync::mpsc 的 Receiver 不支持 Clone（复制不出第二份），所以只能这样共享
    let job_rx = std::sync::Arc::new(std::sync::Mutex::new(job_rx));

    // 每个工人各拿一份 Arc 的副本（都指向同一个上了锁的接收端），和结果通道的发送端
    let mut handles = Vec::new();
    for worker_id in 0..num_workers {
        let job_rx = job_rx.clone();   // → Arc 克隆很便宜（只是“几人在用”的数字加一）
        let result_tx = result_tx.clone();
        handles.push(thread::spawn(move || {
            loop {
                // ↓ 关键技巧：用块作用域（一对花括号 { } 围出来的范围）限定“拿着锁”的时间
                //   上锁 → 用 recv 取一项任务 → 马上放锁 → 在锁的外面慢慢处理任务
                let job = {
                    // ↓ lock() 返回 MutexGuard（相当于那把钥匙），guard 被 drop 时自动解锁
                    let rx = job_rx.lock().unwrap();
                    // → recv() 在拿着锁的这段时间里，停下来等任务
                    //   注意：拿着锁干等会把其他 worker 都卡住 —— 但这是 SPSC（单生产者、单消费者）通道的标准写法
                    rx.recv()
                }; // ← guard 在这里 drop，锁被放开

                match job {
                    Ok(job) => {
                        let output = format!("processed '{}' by worker {worker_id}", job.data);
                        // → result_tx.send 把处理结果发回去（几个 worker 共用这条结果通道，都是它的生产者）
                        result_tx.send(JobResult {
                            job_id: job.id, output, worker_id,
                        }).unwrap();
                    }
                    Err(_) => break, // → 通道关闭了（job_tx 被 drop），这个 worker 收工
                }
            }
        }));
    }
    // ↓ drop 掉 result_tx 的原始副本：这样等所有 worker 都结束（它们手里的副本也没了）以后，
    //   result_rx 的迭代才会自然终止
    drop(result_tx);

    let num_jobs = jobs.len();
    // ↓ 把任务一个接一个全派出去
    for job in jobs {
        job_tx.send(job).unwrap();
    }
    // ↓ drop job_tx：任务再也发不进来了。所有 worker 把剩下的任务做完以后，recv() 会陆续返回 Err，循环退出
    drop(job_tx);

    // ↓ into_iter().collect() 把接收端里的东西一个一个全取出来，装进一个列表，一直取到通道关闭
    // → result_tx 被 drop + 所有 worker 结束后，迭代停止
    let results: Vec<_> = result_rx.into_iter().collect();
    // ↓ 检查：结果的条数必须等于任务的条数
    assert_eq!(results.len(), num_jobs);

    for h in handles { h.join().unwrap(); }
    results
}

fn main() {
    // 准备 20 个任务
    let jobs: Vec<Job> = (0..20).map(|i| Job {
        id: i, data: format!("task-{i}"),
    }).collect();

    // 开 4 个 worker 组成线程池，收齐结果
    let results = worker_pool(jobs, 4);
    // 把每条结果打印出来
    for r in &results {
        println!("[worker {}] job {}: {}", r.worker_id, r.job_id, r.output);
    }
}
```

</details>

***
