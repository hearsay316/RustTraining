# 8. Tokio 深入探究 🟡

> **你将学到什么：**
> - 运行时（runtime）的两种风格：多线程和当前线程，各自适合什么场合
> - `tokio::spawn`（交给后台去跑）、它要求的 `'static`，还有 `JoinHandle`（遥控器）
> - 任务是怎么取消的：“扔掉就取消”（cancel-on-drop）这个说法的真相
> - 同步原语：`Mutex`、`RwLock`、`Semaphore`，以及四种通道（channel）

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **执行器（executor）**：负责催单的服务台，不停地推动异步任务往前走。
> - **运行时（runtime）**：一整套帮你跑异步程序的软件，执行器是它的核心。这一章的主角 Tokio，就是 Rust 里最常用的运行时。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。**多线程**是一队工人一起干，**当前线程**是只用一个工人干。
> - **任务（task）**：交给运行时去推进的一件异步工作。每个任务背后都是一张“取餐小票”（Future），运行时把它们排成一队（任务队列），一个一个催。
> - **`spawn`**：交给后台去跑。
> - **`'static`**：一种生命周期标记，字面意思是“能一直活到程序结束”。用在任务上，就是：任务用到的数据都归它自己所有，不借用外面的东西。
> - **`Send`**：Rust 给类型贴的一张标签，意思是“这东西可以放心地交给别的线程”；`!Send` 就是“没有这张标签”。
> - **`JoinHandle`**：遥控器。`spawn` 交给你的东西：拿着它能等任务的结果（`.await`），也能叫任务停下（`.abort()`）。
> - **取消（cancel）**：让任务停下，不再做下去。“扔掉就取消”（cancel-on-drop）说的是：把 Future 扔掉（drop），它代表的那件事就跟着取消。
> - **同步原语（synchronization primitive）**：防止几个任务互相打架的工具，比如锁。
> - **`Mutex`、`RwLock`、`Semaphore`**：这一章要讲的三种同步原语。`Mutex` 是一把锁，一次只让一个任务进去改东西；`RwLock` 是把“看”和“改”分开管的锁；`Semaphore` 是一叠通行证，用来限制同时干活的任务数。
> - **通道（channel）**：快递传送带，一头送、一头收。这一章会讲四种：`mpsc`、`oneshot`、`broadcast`、`watch`。

## 运行时（runtime）的两种风格：多线程 vs 当前线程

先打个比方。

> **💡 生活比喻**
> 运行时是快餐店的服务台，手里攥着一大叠取餐小票，要不停地催单。催单的活怎么分？有两种办法：
>
> - **多线程**：店里有一队服务员（线程）。小票分给各人，各催各的。谁手上的催完了，就从别人的那一叠里拿几张过来接着催。这叫**工作窃取（work stealing）**。
> - **当前线程**：店里只有一个服务员。所有小票排成一条队，由他一个人从头催到尾。一张票暂时催不动（要等后厨），他就先放一放，去催下一张，等有动静了再回来。
>
> 对应到程序里：服务员是线程；小票是 Future，排到运行时手里的就是任务；“催单”对应的是 poll（轮询，通俗地说就是催单）。

Tokio 提供两种运行时配置（风格）：默认的**多线程**和**当前线程**。两种怎么写，看代码：

```rust
// ============================================================
// 重点：Tokio 的运行时有两种风格，各自适合不同的场合
// ============================================================

// --- 多线程运行时（默认的风格）---
// 里面是一池“工人”（线程池）。谁闲着，就去忙不过来的工人那里拿活干，
// 这叫工作窃取。所以同一个任务可能先在这个线程上做，之后换到别的线程接着做。
// 工人有多少个？默认和电脑 CPU 的核心数一样多。
// 交出去（spawn）的任务必须同时满足两个条件：Send 和 'static（下一节细讲）。
// 适合同时要应付很多请求的服务器。
#[tokio::main]
async fn main() {
    // → 任务可能被派给这一池工人里的任何一个去做
}

// --- 当前线程运行时（只用一个线程）---
// 所有任务都在同一个线程上轮流做，任务不会跑到别的线程上去。
// 因为不换线程，任务不用满足 Send；要操心的事少，开销也更低。
// 适合命令行小工具、写测试，或者 WASM 环境。
#[tokio::main(flavor = "current_thread")]
async fn main() {
    // → 任务在 .await 处暂停之后，还是在原来这个线程上接着做
}

// --- 自己动手搭一个运行时 ---
// 不用 #[tokio::main]，也可以一块一块地拼出一个运行时（这叫 Builder 模式）：
// 要几个工作线程、要不要打开 I/O 和定时器，都由你自己定。
let rt = tokio::runtime::Builder::new_multi_thread()
    .worker_threads(4)       // 明确指定：要 4 个工作线程
    .enable_all()            // 把 I/O 驱动和定时器驱动都打开
    .build()
    .unwrap();

rt.block_on(async {
    println!("Running on custom runtime");
});
```

这段代码把两种风格的入口并排写了出来，两者只差一处：`#[tokio::main]` 的括号里写不写 `flavor = "current_thread"`。最后几行是第三种写法：用 `Builder` 自己拼一个运行时，再用 `block_on` 把要跑的 Future 交进去。

> **📖 名词解释**（这段代码里的词）
> - **属性（attribute）**：写在代码上方、以 `#` 开头的标注。`#[tokio::main]` 会替你把 Tokio 运行时搭好；括号里的 `flavor`（风格）用来选运行时风格。
> - **线程池（thread pool）**：一队随时待命的工人（线程），有活就派给其中一个人。池子里的每个线程，叫一个工作线程（worker thread）。
> - **开销（overhead）**：为了管理任务而额外花的时间和力气。
> - **CLI 工具**：命令行小工具，就是在黑窗口里敲命令运行的那种程序。
> - **WASM（WebAssembly）**：一种让 Rust 写的程序能在浏览器里运行的技术。
> - **I/O 和定时器（timer）**：I/O 是读写网络、读写文件；定时器是运行时手里的闹钟，让任务能“睡一会儿，到点再叫我”。代码里说的“驱动”，就是运行时里专管某一类事情的帮手。
> - **`block_on`**：堵在原地一直等，等到里面的异步任务做完为止。普通的同步代码靠它连上异步世界。

两种风格的区别，画成图是这样：

```mermaid
graph TB
    subgraph "多线程（默认）"
        MT_Q1["线程 1<br/>任务 A、任务 D"]
        MT_Q2["线程 2<br/>任务 B"]
        MT_Q3["线程 3<br/>任务 C、任务 E"]
        STEAL["工作窃取：<br/>闲着的线程，从忙不过来的线程那里拿走一些任务"]
        MT_Q1 <--> STEAL
        MT_Q2 <--> STEAL
        MT_Q3 <--> STEAL
    end

    subgraph "当前线程"
        ST_Q["单线程<br/>任务 A → 任务 B → 任务 C → 任务 D"]
    end

    style MT_Q1 fill:#c8e6c9,color:#000
    style MT_Q2 fill:#c8e6c9,color:#000
    style MT_Q3 fill:#c8e6c9,color:#000
    style ST_Q fill:#bbdefb,color:#000
```

图里的双向箭头就是工作窃取。

怎么选？记住这笔交换：**多线程能用上好几个工人，代价是每个任务都得能交给任何一个工人，所以必须同时满足 `Send` 和 `'static`；当前线程只有一个工人，没有这个要求，开销也更低。**

### `tokio::spawn` 与 `'static` 要求

先打个比方。

> **💡 生活比喻**
> 你把一叠材料交给外面的师傅加工（这就是 `spawn`）。哪位师傅做、什么时候做，全由对方安排，你交完就可以走人。
>
> 正因为你会走开，这里有条规矩：**材料必须全部交给师傅，不许留一根线牵在你手里。** 要是材料里的册子还拴着根线，另一头在你家里，你一走，师傅翻到那本册子时就说不准还能不能找到要用的东西。
>
> 对应到程序里：材料是交给 `spawn` 的 Future；“拴着的线”是它借用了外面函数里的变量；这条规矩就是 `'static` 要求。

`tokio::spawn` 做的事是：把一个 Future 交给运行时，运行时把它排进任务队列。这个任务可能在任何时刻被派到任何一个工作线程上执行，所以编译器要求交给它的 Future 必须满足 `Send + 'static`。下面先看一组正反例，再说为什么：

```rust
// ============================================================
// 重点：用 spawn 交出去的 Future，归谁管？
// ============================================================
// spawn 交出去的 Future 归运行时所有：什么时候推进、活到什么时候，都由它全权负责。
// 关键 API：tokio::task::spawn(future) → JoinHandle<T>
//   意思是：交出一个 Future，换回来一个 JoinHandle<T>（遥控器）。
// ============================================================

use tokio::task;

async fn example() {
    let data = String::from("hello");

    // ✅ 正确写法：写上 move，把 data 的所有权一起带进任务
    // → data 现在归这个任务自己所有，不再借用外面的任何东西，满足 'static
    let handle = task::spawn(async move {   // → 运行时还给你一个 JoinHandle<usize>（遥控器）
        println!("{data}");          // data 已经带进来了，可以直接用
        data.len()                   // → 这个值就是任务的返回值（类型是 usize）
    });

    // → JoinHandle 自己也是一个 Future：对它 .await，就是等任务做完，再把返回值取出来
    let len = handle.await.unwrap(); // 结果是 Ok(里面装着 usize)，unwrap 把值取出来
    println!("Length: {len}");
}

async fn problem() {
    let data = String::from("hello");

    // ❌ 错误写法：没有写 move，里面的代码只是借用了 data（&data）
    // task::spawn(async {
    //     println!("{data}");
    //    //        ^^^^ 借用了 data，不满足 'static
    //    //             ——编译器证明不了 data 会比任务活得更久
    // });

    // ❌ 错误写法：Rc<i32> 不是 Send
    // let rc = std::rc::Rc::new(42);
    // task::spawn(async move {
    //     println!("{rc}");
    //     //        ^^ Rc 数“有几人在用”的时候，不是原子操作，
    //     //           不能放心地让几个线程共用
    // });
}

```

> **📖 名词解释**（这两段代码里的词）
> - **所有权（ownership）**：每个值都有唯一的主人。主人把它交出去（move）以后，自己就不能再用了。代码里的 `async move` 就是“把用到的变量一起交给任务”。
> - **借用（`&`）**：向主人借来用一用，东西还在主人手里。`&data` 就是“借来用 `data`”。
> - **`Rc`**：只能在一个线程里用的“共用盒子”。能跨线程用的那种叫 `Arc`，紧接着就会讲到。

`problem` 里的两种写法都过不了编译器这一关，所以干脆注释掉了。为什么会有这两条要求？

**为什么需要 `'static`？** 用 `spawn` 交出去的任务在后台自己跑，不跟着原来的函数走。那个函数可能早就执行完了，它里面定义的变量也跟着消失了，任务却还在跑。编译器在编译期（程序还没跑的时候）没法保证任务借来的东西一直活着，所以定下规矩：任务用到的数据必须归它自己所有，不能是借来的。

**为什么需要 `Send`？** 在多线程运行时里，任务在一个线程上暂停，却可能在另一个线程上被叫醒、接着做。它暂停时身上带着的值，要跟着一起搬过去。所以凡是 `.await` 前后都还活着的值，都必须能安全地从一个线程搬到另一个线程。

这两条要求凑在一起，会带出一个实际问题：要是好几个任务都想用同一份数据（比如同一份配置），可它们又不许借用外面的东西，难道要把数据复制好几遍？不用。常见的写法是把数据装进 `Arc`，再给每个任务发一个 `Arc`：

```rust
// --- 常见写法：想让大家共用一份数据，就用 Arc ---
// ⚠️ 注意：Arc::clone 只是让“有几人在用”的数字加 1，不会把里面的数据复制一遍。
let shared = Arc::new(config);        // 大家要共用的配置数据

for i in 0..10 {
    let shared = Arc::clone(&shared); // 给这个任务再拿一个 Arc
    tokio::spawn(async move {
        // → 每个任务手里各有一个 Arc，指的都是同一份数据
        process_item(i, &shared).await;
    });
}
```

这段代码开了 10 个任务，让它们共用同一份 `config`。每个任务都满足 `'static`，因为它手里拿的是自己的一个 `Arc`，不是借来的。

> **📖 名词解释**
> - **`Arc`**：几个人共用一件东西，上面记着“现在有几人在用”，最后一个走的人负责关灯。
> - **引用计数（reference counting）**：就是上面说的“现在有几人在用”的那个数。**原子操作**是一口气做完、中间没人能插队的一步。`Arc` 改这个数时是原子操作，`Rc` 不是：几个线程一起来就可能记乱，所以 `Rc` 不能跨线程用。

### `JoinHandle` 与任务取消

`spawn` 收下任务以后，会还给你一样东西：`JoinHandle`。它是什么？

> **💡 生活比喻**
> 你让一台扫地机器人去干活（`spawn`），手里拿到一只遥控器（`JoinHandle`）。按“查看”键（`.await`），机器人做完会把结果报给你；按“停止”键（`.abort()`），就是叫机器人别干了。
>
> 这里有个很容易搞错的地方：**把遥控器扔进垃圾桶，机器人不会停。** 它照样在那儿干活，只是你再也没法用遥控器找它了。想让它停，得先按“停止”键。
>
> 对应到程序里：扔遥控器是 `drop(handle)`；机器人接着干活，就是任务变成“分离”状态继续运行。

```rust
// ============================================================
// 重点：JoinHandle 这只“遥控器”能做什么
// ============================================================
// JoinHandle 就是 spawn 交给你的那只“遥控器”，管着后台任务。
// 遥控器上有两个键：
//   .await    → 等任务做完，拿到 Result<T, JoinError>（要么是结果，要么是出错通知）
//   .abort()  → 主动叫停这个任务
// ============================================================

use tokio::task::JoinHandle;
use tokio::time::{sleep, Duration};

async fn cancellation_example() {
    let handle: JoinHandle<String> = tokio::spawn(async {
        sleep(Duration::from_secs(10)).await; // 假装在干一件费时的活：睡 10 秒
        "completed".to_string()               // → 任务做完时交回的值
    });

    // ⚠️ 注意：drop(handle) 不会取消任务！
    // drop(handle);  // 这只是扔掉“遥控器”，任务还在后台继续跑

    // 想让任务停下，要明明白白地调用 .abort()
    handle.abort();   // → 告诉运行时：把这个任务停掉

    // 等一个已经被叫停的任务，拿到的是 JoinError
    match handle.await {
        Ok(val) => println!("Got: {val}"),
        Err(e) if e.is_cancelled() => println!("Task was cancelled"),
        //                                ↑ is_cancelled() 用来分清：是“被取消”，还是“panic 出错”
        Err(e) => println!("Task panicked: {e}"),
    }
}
```

这段代码先交出一个要花 10 秒的任务，马上叫停它，再去等它的结果。

> **重要**：在 Tokio 里，扔掉 `JoinHandle` 不会取消任务。
> 任务只是变成*分离*（detached）状态：没人拿着它的遥控器了，它照样在后台跑。
> 想让它停，你必须明明白白地调用 `.abort()`。
> 这和直接扔掉一个 Future 不一样：扔掉 Future，它背后的计算就真的被取消、销毁了。

第 1 章说过“扔掉 Future 就等于取消”。为什么到了任务这里就不灵了？因为 `spawn` 之后，Future 的主人已经换成了运行时。你手里的 `JoinHandle` 只是遥控器；你扔掉遥控器，运行时手里那张小票还在，它照样催单。

> **📖 名词解释**
> - **`JoinError`**：等任务时拿到的“出错通知”。用 `is_cancelled()` 能分清它是哪种情况：任务是被 `.abort()` **取消**的，还是因为 **panic**（程序遇到处理不了的错误，停下正在做的事并报错）出的错。

### Tokio 的同步原语

“同步原语”听着吓人，其实就是“防止几个任务互相打架的工具”。比如两个任务同时改同一份数据，就得排队，一个改完另一个再改。Tokio 自带一套“异步感知”（async-aware）的同步原语：等的时候不会把线程卡住。

用它们之前，先记住最重要的一条规矩：**手里还拿着 `std::sync::Mutex` 的锁守卫（lock guard，可以想成那把钥匙）时，不要跨过 `.await`。** 这句话什么意思？先看个比方。

> **💡 生活比喻**
> 公司只有一间会议室（要保护的数据），门口挂着一把钥匙（锁）。想用会议室，先拿下钥匙（加锁），用完把钥匙挂回去（解锁）。还有个前提：每个员工干活，都得有一个工人（线程）陪着；工人不动，员工的事就推不动。
>
> 标准库的锁（`std::sync::Mutex`）是“死等”的：钥匙不在，想进门的员工就拽着工人站在门口，一步不离地干等。工人被拽住了，他手上排着的别的任务就一直轮不到，这叫**饥饿（starvation）**。更糟的是：拿着钥匙的那位，可能也得靠这个工人才能开完会、还回钥匙。工人等钥匙，钥匙等人开会，开会又得等工人。你等我，我等你，谁也动不了，这就是**死锁（deadlock）**。
>
> Tokio 的锁（`tokio::sync::Mutex`）是“登记再走开”：钥匙不在，就留个言“钥匙回来叫我”，然后放开工人，让他去干别的；钥匙还回来了，再来拿。工人就不会白白站住。
>
> 对应到程序里：员工是任务，工人是线程；拿钥匙是 `lock()`；拿着钥匙、在会议室里做事的那一段叫**临界区（critical section）**；拽着工人死等，叫“阻塞线程”；留言后走开，叫“只挂起当前任务”。规矩里说的“拿着钥匙跨过 `.await`”，就是握着钥匙的那段代码停下来去等别的事，上面的麻烦就是这么来的。

```rust
// ============================================================
// 重点：Tokio 的锁和标准库的锁差在哪儿；四种通道各管什么事
// ============================================================

use tokio::sync::{Mutex, RwLock, Semaphore, mpsc, oneshot, broadcast, watch};

// --- Mutex：异步的互斥锁（一次只放一个人进的那间房）---
// lock().await 是异步的：等钥匙的时候只是当前任务先停下，线程不会被卡住。
// 对比：标准库的锁拿不到钥匙时，会把当前这个 OS 线程整个卡住（阻塞）。
let data = Arc::new(Mutex::new(vec![1, 2, 3]));
{
    let mut guard = data.lock().await; // → 拿到钥匙，握在手里的就是 guard；等钥匙时也不卡线程
    guard.push(4);                     // 在房间里做事：改受保护的数据（这一段叫临界区）
} // 走出花括号时 guard 被 drop，钥匙自动还回去——排在后面的人就能进了

// --- mpsc：多个生产者，一个消费者 ---
// 这是有界通道：传送带上只能放固定数量的东西。放满了，send().await 就让生产者
// 先停一停，等有空位再放——这就是背压。
let (tx, mut rx) = mpsc::channel::<String>(100); // 缓冲区最多放 100 条消息

tokio::spawn(async move {
    tx.send("hello".into()).await.unwrap();
});

let msg = rx.recv().await.unwrap(); // → 从缓冲区里取出一条消息

// --- oneshot：一个发送者，一个接收者，只传一次 ---
// 发送端（Tx）用不着 .await：send 要么马上成功，要么因为接收端（Rx）已经关掉而失败。
let (tx, rx) = oneshot::channel::<i32>();
tx.send(42).unwrap();    // 不是异步发送：马上就完成（或者马上失败）
let val = rx.await.unwrap(); // → 接收端等那一个值

// --- broadcast：多个生产者、多个消费者（像广播，人人都听得见）---
// 每条消息都复制一份，发给每一个订阅者。发送的时候要是没人订阅，这条消息就丢了。
let (tx, _) = broadcast::channel::<String>(100); // 容量 100
let mut rx1 = tx.subscribe(); // 订阅者 1
let mut rx2 = tx.subscribe(); // 订阅者 2
// → rx1.recv().await 和 rx2.recv().await 各自都会收到同一条消息

// --- watch：一个生产者、多个消费者（只关心最新的值）---
// 它只留着最新写进去的那个值。旧值会被盖掉（消费者会错过中间的那些值）。
// 适合“配置改了，通知大家”这种场合。
let (tx, rx) = watch::channel(0u64);
tx.send(42).unwrap();              // 值更新成 42（旧值 0 被扔掉）
println!("Latest: {}", *rx.borrow()); // → 读出当前最新的值（这一步不需要 await）
```

这段代码先是锁的用法，再是四种通道各演示了几行，下面逐个打比方。开头 `use` 进来的 `RwLock` 和 `Semaphore` 这里没有用到：`RwLock` 见紧跟着的名词解释，`Semaphore` 放在本章最后的练习里讲。

> **📖 名词解释**
> - **锁守卫（lock guard）**：握在手里的那把钥匙，类型名是 `MutexGuard`。它在谁手里，谁就在房间里；它一被扔掉（drop），钥匙自动挂回门口。
> - **`RwLock`**：把“看”和“改”分开的房间：很多人可以同时进去看，但有人要改东西时，只能他一个人在里面。
> - **OS 线程**：操作系统（OS，管着整台电脑的大管家）直接管理的线程。

> **注意：** 上面的通道例子为了简短，都直接用了 `.unwrap()`（盒子里是 `Ok` 就把值拿出来，是 `Err` 就直接报错停下）。
> 真正的项目（生产代码）里，发送和接收出错时要好好处理，不能一出错就崩：
> `.send()` 失败，说明接收的那一头已经被扔掉了；
> `.recv()` 失败，说明通道已经关闭，不会再有消息来了。

四种通道差在哪儿？还是用比方说：

> **💡 生活比喻**
> 通道（channel）是一条快递传送带：一头送，一头收。四种通道的差别，在于“几个人送、几个人收、东西怎么放”：
>
> - `mpsc`：好几个人往同一条传送带上放，另一头一个人收。传送带只有固定数量的格子（例子里是 100 个），放满了，放的人就得等一等。这就是**背压（backpressure）**。
> - `oneshot`：一次性的信箱，只能放一件东西，也只取一次。
> - `broadcast`：小区广播。喊一句，装了喇叭的每一家（订阅者）都听得见；要是喊的时候一家喇叭都没装，这句话就没了。
> - `watch`：门口的公告牌。只贴最新的一条通知，谁路过都能看；中间换过什么，没人记得。
>
> 对应到程序里：放东西的人是**生产者（producer）**，取东西的人是**消费者（consumer）**；传送带上的格子是**缓冲区（buffer）**；格子有上限，叫**有界（bounded）**。

四种通道画成图是这样：

```mermaid
graph LR
    subgraph "通道类型"
        direction TB
        MPSC["mpsc<br/>N 个生产者 → 1 个消费者<br/>有界队列，带背压"]
        ONESHOT["oneshot<br/>1 个生产者 → 1 个消费者<br/>只传一个值"]
        BROADCAST["broadcast<br/>N 个生产者 → N 个消费者<br/>每个接收者都收到"]
        WATCH["watch<br/>1 个生产者 → N 个消费者<br/>只保留最新的值"]
    end

    P1["生产者 1"] --> MPSC
    P2["生产者 2"] --> MPSC
    MPSC --> C1["消费者"]

    P3["生产者"] --> ONESHOT
    ONESHOT --> C2["消费者"]

    P4["生产者"] --> BROADCAST
    BROADCAST --> C3["消费者 1"]
    BROADCAST --> C4["消费者 2"]

    P5["生产者"] --> WATCH
    WATCH --> C5["消费者 1"]
    WATCH --> C6["消费者 2"]
```

看箭头就知道消息往哪儿流：图里 `mpsc` 是两个发送者汇到一个接收者，`broadcast` 和 `watch` 是一个发送者分给两个接收者。接下来用一个具体的例子，练一练怎么挑通道。

## 案例研究：给通知服务选对通道

现在换个身份，假设你在做一个**通知服务**：一个专门负责把通知发出去的后台程序。它有四样零件，各有一个需求：

- 好几个 **API 处理器**（专门接待外面请求的代码）会不断产生事件：“要发一条通知。”
- 只有**一个**后台任务，负责把这些事件攒成一批，再一起发出去（批处理）。
- 有一个**配置监视器**，在程序运行的时候更新“速率限制”（限制发得多快的那个数）。照着这个数把关的那段代码，叫速率限制器。
- 程序要关掉时，**关闭信号必须传到每一个零件**。

**每一处该用哪种通道？** 先想想刚才的四个比方（快递传送带、一次性信箱、小区广播、公告牌），自己挑一挑，再看表：

| 需求 | 通道 | 为什么 |
|-------------|---------|-----|
| API 处理器 → 批处理任务 | `mpsc`（有界） | N 个生产者，1 个消费者。缓冲区有界，就有了背压：批处理任务要是忙不过来，API 处理器会跟着放慢，而不是让内存无限堆积，最后内存用光（OOM） |
| 配置监视器 → 速率限制器 | `watch` | 只有最新的配置值才重要。多个读取者（每个工作线程）只要能看到当前值就够了 |
| 关闭信号 → 所有组件 | `broadcast` | 每个组件都得各自收到关闭通知，互不干扰 |
| 单次健康检查响应 | `oneshot` | 典型的请求/响应模式：一个值，只传一次 |

画成图是这样：

```mermaid
graph LR
    subgraph "通知服务"
        direction TB
        API1["API 处理器 1"] -->|mpsc| BATCH["批处理任务"]
        API2["API 处理器 2"] -->|mpsc| BATCH
        CONFIG["配置监视器"] -->|watch| RATE["速率限制器"]
        CTRL["Ctrl+C"] -->|broadcast| API1
        CTRL -->|broadcast| BATCH
        CTRL -->|broadcast| RATE
    end

    style API1 fill:#d4efdf,stroke:#27ae60,color:#000
    style API2 fill:#d4efdf,stroke:#27ae60,color:#000
    style BATCH fill:#e8f4f8,stroke:#2980b9,color:#000
    style CONFIG fill:#fef9e7,stroke:#f39c12,color:#000
    style RATE fill:#fef9e7,stroke:#f39c12,color:#000
    style CTRL fill:#fadbd8,stroke:#e74c3c,color:#000
```

图里的 `Ctrl+C` 就是“按下这三个键，让程序关掉”的关闭信号。

> **📖 名词解释**
> - **API**：别的程序调用你这个程序时的“点单窗口”。API 处理器就是站在窗口后面接待的人。
> - **内存 / OOM（out of memory）**：内存是程序运行的时候临时放东西的地方，地方有限。东西堆得太多，把内存全占满，就是 OOM。
> - **健康检查（health check）**：外面来问一句“你还好吗”，程序回一句“我好着呢”。

<details>
<summary><strong>🏋️ 练习：构建任务池</strong>（点击展开）</summary>

**挑战**：写一个函数 `run_with_limit`。给它一串“异步闭包”（每个都是能造出一个 Future 的小函数），再给它一个并发上限（并发就是同时有好几件事在进行；上限就是最多几件）。它要让这些任务都跑起来，但同一时刻最多只有 N 个在跑。要用上 `tokio::sync::Semaphore`。

先自己想一想：怎么保证“同时最多 N 个”？想好了再展开看答案。

<details>
<summary>🔑 参考答案</summary>

> **💡 生活比喻**
> 门口只有 N 张通行证。每个任务进门先领一张（`acquire()`）；领完了，后面的人只能等；谁出来把通行证还回挂钩（drop），等的人才能领到。这样同一时刻在里面干活的人，永远不会超过 N 个。
>
> 对应到程序里：通行证是**许可（permit）**；挂着通行证的那块牌子，就是 `Semaphore`（信号量）。

```rust
// ============================================================
// 重点：用 Semaphore 限制“同时最多有几件事在做”
// ============================================================

use std::future::Future;
use std::sync::Arc;
use tokio::sync::Semaphore;

// 三个“空格”（泛型参数）要满足的条件：
//   F: FnOnce() -> Fut  → tasks 里的每一项是一个小函数（闭包），调用它会造出一个 Future
//                        （像一个“工厂”，每调用一次就生产一张“取餐小票”）
//   Fut: Future<Output = T> + Send → 造出来的 Future 做完给出 T，并且可以跨线程
//   T: Send → 结果 T 也可以跨线程
async fn run_with_limit<F, Fut, T>(tasks: Vec<F>, limit: usize) -> Vec<T>
where
    F: FnOnce() -> Fut + Send + 'static,
    Fut: Future<Output = T> + Send + 'static,
    T: Send + 'static,
{
    let semaphore = Arc::new(Semaphore::new(limit)); // 造一叠通行证，一共 limit 张（最多 limit 个并发许可）
    let mut handles = Vec::new();

    for task in tasks {
        let permit = Arc::clone(&semaphore); // 变量名叫 permit，其实是一个 Arc，指向同一叠通行证（Semaphore）
        let handle = tokio::spawn(async move {
            let _permit = permit.acquire().await.unwrap();
            //           ↑ acquire() 领一张通行证（用掉一个许可）；已经领完了，就异步地等
            // _permit 是 PermitGuard：只要它还在，这张通行证就算“在你手里”
            task().await
            // → 任务做完，_permit 被 drop，通行证自动还回去
        });
        handles.push(handle);
    }

    let mut results = Vec::new();
    for handle in handles {
        results.push(handle.await.unwrap()); // 一个一个等所有任务做完，把结果收进 results
    }
    results
}

// 怎么用（示例）：
// let urls = vec!["https://a.com", "https://b.com"];
// let tasks: Vec<_> = urls.into_iter().map(|url| {
//     move || async move { fetch(url).await }
//     //  ↑ 这个闭包把 url 带在自己身上，调用它就得到一个 Future
// }).collect();
// let results = run_with_limit(tasks, 10).await;
// //  → 同一时刻最多有 10 个 fetch 请求在进行
```

**要点**：在 Tokio 里，想限制同时进行的任务数，标准做法就是 `Semaphore`。每个任务动手之前先领一张通行证（获取许可）；通行证领完了，新来的任务就异步地等（不会卡住线程），直到有人腾出一个名额。

这里有个坑：一定要像答案里那样，用 `let _permit = ...` 把领到的通行证**接住**。通行证（`PermitGuard`）一被扔掉就会自动还回去；不接住的话，它刚领到就被还回去，限制等于没设。变量名开头的下划线是在告诉编译器：“这个变量我故意不读，别提醒我。”

> **📖 名词解释**
> - **泛型（generic）**：带“空格”的代码模板，用的时候把具体类型填进去。`run_with_limit` 后面尖括号里的 `F`、`Fut`、`T` 就是三个空格，`where` 后面写的是每个空格要满足的条件。
> - **`FnOnce`**：一种小函数（闭包）的类型，调用时会把自己用掉，所以通常只调用一次。

</details>
</details>

> **关键要点：Tokio 深入探究**
> - 写服务器用 `multi_thread`（默认）；写 CLI 工具、做测试，或者任务里有 `!Send` 类型时，用 `current_thread`
> - `tokio::spawn` 要求 Future 满足 `'static`：想共享数据，就用 `Arc` 或通道
> - 扔掉 `JoinHandle` **不会**取消任务：想取消，就明确调用 `.abort()`
> - 按场合挑同步原语：几个任务共用一份数据用 `Mutex`，限制同时跑的任务数用 `Semaphore`，任务之间传消息用 `mpsc`、`oneshot`、`broadcast`、`watch`

> **另请参阅：** [第 9 章 — 当 Tokio 不合适时](ch09-when-tokio-isnt-the-right-fit.md) 介绍 `spawn` 的替代方案，[第 12 章 — 常见陷阱](ch12-common-pitfalls.md) 介绍“拿着 `MutexGuard` 跨过 `.await`”这个常见错误

***
