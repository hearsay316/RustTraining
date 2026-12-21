# 3. poll 是怎么工作的 🟡

> **你将学到什么：**
> - 执行器（executor）的轮询循环是怎样转的：轮询 → 回答 `Pending`（还没好）→ 等铃响（唤醒）→ 再次轮询
> - 怎样从零写出一个最小的执行器
> - “虚假唤醒”是什么，为什么必须防着它
> - 两个实用的小工具：`poll_fn()` 和 `yield_now()`

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **poll（轮询）**：催单，问一句“好了吗？”执行器一遍遍地问，就叫轮询循环（poll loop）。
> - **执行器（executor）**、**运行时（runtime）**：负责催单的服务台，不停地推动异步任务往前走。
> - **Future（取餐小票）**：一张代表“将来才会有结果的事”的票。
> - **`Pending` / `Ready`**：Future 被问时的两种回答：“还没好” / “好了，结果在这儿”。
> - **Waker（取餐呼叫铃）**：事情有进展时按一下铃，叫执行器再来问一次。
> - **唤醒（wake）**：按铃这个动作，也就是调用 `wake()`。
> - **状态机（state machine）**：进度记录册，记着做到第几步、每一步的中间结果是什么。
> - **I/O**：输入和输出，也就是读写网络、读写文件这类事。
> - **虚假唤醒（spurious wake）**：铃响了，可它等的那件事其实还没发生。
> - **`poll_fn()` / `yield_now()`**：两个省事的小工具。前者让你写一小段代码就能当 Future 用；后者让任务主动让一让，先让别人干活。

## 轮询状态机（state machine）：执行器一遍遍地问

先打个比方。

> **💡 生活比喻**
> 快餐店的服务台手上有好几张取餐小票。它的做法是这样的：
>
> 1. 拿起一张小票，去问后厨：“好了吗？”
> 2. 后厨回答“还没好”，并且交出一只呼叫铃，意思是“好了我按铃”。
> 3. 服务台把这张票放进“等着”的那一摞，转身去照顾别的客人。
> 4. 铃一响，服务台才回来，再问一遍这张票。
>
> 注意：服务台不会盯着一张票干等，也不会自己想起来再回去问。它只认铃。
>
> 对应到程序里：小票是 Future；问“好了吗”是轮询（poll）；“还没好”是 `Pending`；呼叫铃是 `Waker`；按铃是唤醒（wake）。

这就是执行器（executor）的循环：轮询 Future，如果返回 `Pending`，就把它停放起来，直到它的 Waker 被触发，然后再次轮询。

这种做法，和操作系统安排线程的方式有本质不同。说句大白话：操作系统安排线程干活的办法，和异步安排任务干活的办法，是两种路子。

- **操作系统安排线程**：时间一到，不管手里的活干完没干完，工人都得停下来，换下一个上。工人自己说了不算。这种办法叫**抢占式调度**（preemptive scheduling）：排班的是内核，它按时间片抢占调度 OS 线程——每个线程分到一小段时间（时间片），用完了就得让出 CPU。
- **执行器安排 Future**：没有人来抢。Future 自己决定什么时候停下来：它回答 `Pending`，就等于说“我先让开”。这种办法叫**协作式调度**（cooperative scheduling）：任务自己干到“只能等”的地方，主动把 CPU 让出来。

> **📖 名词解释**
> - **内核（kernel）**：操作系统最核心的那一部分。哪个线程什么时候能用 CPU，就是它排班的。
> - **OS 线程**：操作系统认识、由操作系统安排干活的那种线程。线程是程序里一条独立干活的流水线，可以想成一个工人。
> - **时间片（time slice）**：内核分给每个线程的一小段使用 CPU 的时间。
> - **CPU**：电脑里真正负责算题、干活的部件。

执行器一遍遍地问，Future 这本“进度记录册”就在几个状态之间来回翻。下面这张**状态图**（state diagram）画的就是这个过程。

```mermaid
stateDiagram-v2
    [*] --> Idle : Future 被创建
    Idle --> Polling : 执行器调用 poll()
    Polling --> Complete : Ready(value)
    Polling --> Waiting : Pending
    Waiting --> Polling : waker.wake() 被调用
    Complete --> [*] : 返回最终值
```

怎么看这张图：方框是 Future 所处的状态；箭头是“从哪个状态跳到哪个状态”；箭头上冒号后面写的是“发生了什么事才跳”；`[*]` 是起点和终点。顺着箭头读一遍：

1. Future 被创建，进入 Idle（空闲：还没人来问它）。
2. 执行器调用 `poll()`，进入 Polling（正在被问）。
3. Future 回答 `Ready(value)`（好了，结果是 value），进入 Complete（做完了），返回最终值。
4. Future 回答 `Pending`（还没好），进入 Waiting（等待）。
5. 有人调用 `waker.wake()`（按铃），就从 Waiting 回到 Polling，再被问一次。

图里最要紧的是 Waiting 这一步，也就是下面这条提醒。

> **重要提醒**：当 Future 处于 *Waiting* 状态时，它**必须**已经向某个 I/O 事件源注册了 Waker。注册（register）就是登记：把 Waker 交给对方，说好“好了就按这只铃”。I/O 事件源，就是“会传来‘数据到了’这类消息的地方”，比如一条网络连线、一个文件。没注册 = 永远挂起（一直卡住，再也没人来叫醒它）。

### 最小执行器：拆开看看里面长什么样

执行器听起来很神秘，拆开看其实简单得出奇：**一个无限循环，加上不停地调用 `poll()`**。我们从零写一个最简单的，看看它的真面目。

> **💡 生活比喻**
> 把它想成快餐店服务台里最笨的一个店员。他只会做一件事：拿着小票不停地问“好了吗？好了吗？”——后厨回答一百次“还没好”，他也不休息、不走开，问完立刻再问。
>
> 为什么这么笨？因为他手里那只呼叫铃是坏的，怎么按都不响。他不敢去打盹，怕一睡着就再也没人叫醒。所以他唯一能做的，就是一直问。
>
> 对应到程序里：这个店员是下面的 `block_on` 函数；坏掉的铃是代码里的空操作 Waker（noop，“什么都不做”）；一直问，就是忙循环。

```rust
// ================= 重点：执行器 = 一个无限循环 + 不停地调用 poll() =================
// 下面的 block_on 是最简单的执行器，一共三步：钉住 Future → 造一只按不响的铃 → 循环着问

use std::future::Future;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};
use std::pin::Pin;

/// 最简单的执行器：忙循环轮询，直到 Ready。
/// 它接收任意一个 Future，让当前线程停在这里一直等到结果。效果类似于 tokio 的 block_on。
fn block_on<F: Future>(mut future: F) -> F::Output {
    // ═══ 步骤 1：把 Future 钉在栈上 ═══
    // ↓ SAFETY（为什么这里的 unsafe 不会出事）：Pin 保证 future 在被 poll 期间不在内存里搬家 ——
    //   Pin 一旦创建，`future` 变量就不再被移动，之后都通过 Pin<&mut F> 访问，直到函数返回。
    let mut future = unsafe { Pin::new_unchecked(&mut future) };

    // ═══ 步骤 2：造一个空操作 Waker（一只按不响的铃）═══
    // 按铃也不会有人被叫醒，所以执行器只能靠忙循环反复 poll。

    fn noop_raw_waker() -> RawWaker {
        // ↓ 虚函数表（VTable）的四格全用小函数填上：clone 照样给出一只按不响的铃，其余三格什么都不做
        fn no_op(_: *const ()) {}
        fn clone(_: *const ()) -> RawWaker { noop_raw_waker() }

        let vtable = &RawWakerVTable::new(clone, no_op, no_op, no_op);

        // ↓ 用一个空的数据指针和这张虚函数表，造出一个 RawWaker
        RawWaker::new(std::ptr::null(), vtable)
    }

    // ↓ SAFETY（为什么这里的 unsafe 不会出事）：noop_raw_waker() 返回的 RawWaker 带着正确的虚函数表，可以安全地变成 Waker
    let waker = unsafe { Waker::from_raw(noop_raw_waker()) };

    // ↓ 用造好的 Waker 做一张 Context（联系卡），留给 poll() 用
    let mut cx = Context::from_waker(&waker);

    // ═══ 步骤 3：核心轮询循环 —— 不停地 poll，直到 Future 做完 ═══
    loop {
        // ↓ as_mut() 给出一个新的 Pin 引用，可以拿去 poll
        match future.as_mut().poll(&mut cx) {
            // → Future 做完了：从 Ready 里取出结果值，退出循环
            Poll::Ready(value) => return value,

            // → Future 还没好：这只铃按不响，不会有外面的事件来叫醒，
            //   所以只能先让出 CPU，下一轮马上再问一次。
            Poll::Pending => {
                std::thread::yield_now(); // → 把 CPU 让给其他 OS 线程
            }
        }
    }
}

// ---------- 使用演示：把 block_on 用在一个 async 块上 ----------
fn main() {
    // ↓ async 块造出一个没有名字的 Future，它打印一句话，然后给出 42
    let result = block_on(async {
        println!("Hello from our mini executor!");
        42  // → 这是 async 块的返回值，也就是 Future::Output
    });
    println!("Got: {result}");
}
```

这段代码做了什么：`main` 里先用一个 async 块造出 Future，`block_on` 推着它一直做完，所以程序先打印 `Hello from our mini executor!`，再打印 `Got: 42`。

为什么这样写：`block_on` 就是比喻里那个不知疲倦的店员。代码里有两处 `unsafe`（什么意思，见下面的名词解释）：一处是把 Future 钉住（`Pin::new_unchecked`），一处是把一张函数清单变成 `Waker`（`Waker::from_raw`）。注释里的 SAFETY 就是在说明“为什么这样做不会出事”。

> **不要在生产中使用这个执行器！** “生产”指正式上线的真实项目。它会忙循环，白白浪费 CPU。真正的执行器（tokio、smol）会靠 `epoll`/`kqueue`/`io_uring` 这样的系统调用睡觉，等 I/O 准备好了再醒。不过它已经展示了核心思想：执行器不过是一个不断调用 `poll()` 的循环。

> **📖 名词解释**
> - **忙循环（busy loop）**：不停地问“好了吗？好了吗？”，中间什么都不等，CPU 一直空转。
> - **虚函数表（VTable）**：一张“到时候该调用哪个函数”的清单。`RawWakerVTable` 上有四格：clone（复制 Waker）、wake（按铃）、wake_by_ref（按铃，但不把 Waker 用掉）、drop（扔掉 Waker）。
> - **`RawWaker`**：`Waker` 在底层的样子：一个数据指针，加一张虚函数表。它要经过 `unsafe` 才能变成安全的 `Waker`。
> - **`Context`（联系卡）**：催单时一并递给 Future 的一张卡，Future 从里面拿到 Waker。
> - **`Pin`**：把东西钉在原地、不许它搬家的工具（第 4 章细讲）。
> - **栈（stack）**：函数放本地变量的地方，像手边的文具盒：拿取快，空间小。
> - **`unsafe`**：拆掉安全护栏的一小块地方。编译器不再替你把关，出了问题你自己负责。
> - **系统调用（system call）**：程序开口请操作系统帮忙做一件事。
> - **`epoll` / `kqueue` / `io_uring`**：操作系统自带的“盯梢工具”。让线程可以去睡觉，等网络、文件上有了动静再把它叫醒。epoll 和 io_uring 是 Linux 上的，kqueue 是 macOS 这类系统上的。

### 唤醒通知：真正的执行器会睡觉

真正的执行器是事件驱动的（event-driven）：有事才动，没事就歇。当所有 Future 都处于 `Pending` 状态时，执行器就睡觉。Waker 是它的“中断”（interrupt）机制，也就是把睡着的人叫醒的信号。

> **💡 生活比喻**
> 真实的快餐店不会让店员一直问。所有小票都还是“还没好”的时候，店员就靠在柜台边打盹。每张小票都把呼叫铃留在了后厨。哪个汉堡做好了，后厨就按哪只铃。店员被铃声叫醒，只回来问那一张小票。
>
> 对应到程序里：店员是执行器；“打盹”是线程去睡觉、不消耗 CPU；按铃是 `waker.wake()`；店员醒来去问，是从就绪队列里取出被叫醒的任务，再轮询一次。

下面是真实执行器主循环的概念模型（只画思路、不管细节的示意版本），是伪代码（pseudo-code），不能直接运行。

```rust
// ========== 真实执行器主循环的概念模型，分两层 ==========
//   1. poll 层：轮询所有已经被叫醒的任务
//   2. wait 层：没有任务可跑时，就停下来等 I/O 事件

fn executor_loop(tasks: &mut TaskQueue) {
    loop {
        // ═══ 阶段 1：处理所有被叫醒的任务 ═══
        // ↓ 一个接一个，取出就绪队列里的每个任务
        while let Some(task) = tasks.get_woken_task() {
            // ↓ 调用 poll()，试着让任务往前走一步
            match task.poll() {
                // → 任务做完了：交出结果，标记任务完成
                Poll::Ready(result) => task.complete(result),

                // → 任务还没做完：任务先留着，等 Waker 再把它叫醒
                //   Future 内部已经通过 cx.waker() 登记好“到时候叫我”的通知
                Poll::Pending => { /* 任务先留着，等 Waker 来叫 */ }
            }
        }

        // ═══ 阶段 2：停在这里等 I/O 事件 ═══
        // ↓ 运行队列空了，就让当前线程停在操作系统的 I/O 多路复用机制上
        //   这可能是 epoll_wait（Linux）、kevent（macOS/BSD）或 IOCP（Windows），干重活的是 mio / polling 这类库
        // → 线程去睡觉，不消耗 CPU，直到有网络包到达、文件准备好这类事件发生
        tasks.wait_for_events(); // 一直等到有 I/O 事件，或者 Waker 被触发
    }
}
```

这段代码做了什么：问一圈，睡一觉，来回循环。为什么这样写：和前面那个最小执行器比，最大的进步在最后一行——没活可干时，线程真的去睡觉了，不再空转。等操作系统报告“有动静了”，它才醒过来，回到上面接着问。

> **📖 名词解释**
> - **就绪队列**：执行器手上的待办名单。铃已经响过的任务排在这里，等着被轮询。
> - **阻塞（block）**：停在原地等，一直等到有结果为止。
> - **I/O 多路复用（I/O multiplexing）**：用一套办法同时盯着很多路 I/O，哪一路有动静就报告哪一路，不用每一路派一个人守着。`epoll_wait`、`kevent` 和 IOCP，就是不同操作系统上的这种办法。
> - **`mio` / `polling`**：两个底层 I/O 库的名字。它们提供的是 `poll_*` 这种“问一次、答一次”的方法，给出的是 `Poll` 类型的值，而不是 Future。

### 虚假唤醒：铃响了，不代表餐好了

即使 Future 等的 I/O 还没就绪，它也可能被轮询。这叫**虚假唤醒**：铃响了，可它等的那件事其实还没发生。Future 必须正确处理这种情形。

> **💡 生活比喻**
> 铃响了，不等于你的汉堡做好了。店员听到铃声，回来问：“好了吗？”可后厨不能因为“有人按了铃”就说“好了”，它得真的去看一眼锅。
>
> 铃为什么会白响？可能是这张票接了好几只铃，哪只响都会叫人来问；可能是店员把一整排铃一起按了；也可能是店里的定时闹钟到了点。规矩都一样：铃响只说明“该去看一眼了”，到底好不好，要看过才知道。
>
> 对应到程序里：看一眼锅，是在 `poll()` 里检查实际状态；后厨再交代一次“好了按这只铃”，是重新注册 Waker。白响的铃就是虚假唤醒，常见的原因有三个：一个 Future 登记了多个 Waker；执行器把一组任务一起叫醒；执行器自己做内部维护，比如 tokio 的定时器到了点。

```rust
// ========== 虚假唤醒：poll() 什么时候被调用、被调用几次，都说不准 ==========
// 所以不能假设“被叫醒了，I/O 就已经就绪”，每次都要亲自去查。

impl Future for MyFuture {
    type Output = Data;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Data> {
        // ═══ ✅ 正确做法：每次都重新检查实际状态 ═══
        // ↓ 先试着读数据，不要以为“被叫醒了”就等于“数据到了”
        // → try_read_data() 要求是“非阻塞”的：有数据就拿，没有就马上回来
        if let Some(data) = self.try_read_data() {
            // → 数据已经有了，直接返回 Ready
            Poll::Ready(data)
        } else {
            // → 数据还没有：重新注册 Waker（Waker 可能已经换了一个新的）
            // ⚠️ 就算以前注册过，也要重新注册：每次 poll 带来的都可能是新的 Waker
            self.register_waker(cx.waker());
            Poll::Pending
        }

        // ═══ ❌ 错误做法：以为被叫醒了，数据就一定到了 ═══
        // 下面两行是典型的虚假唤醒 bug —— 被 poll 不一定说明 I/O 已经做完：
        //
        // let data = self.read_data(); // 可能卡住，或者出错
        // Poll::Ready(data)
    }
}
```

这段代码做了什么：`poll()` 一进来就自己去试能不能读到数据。读到了，回答 `Ready`；没读到，就重新注册 Waker，再回答 `Pending`。为什么不能一被叫醒就直接读？因为被叫醒并不代表数据真的到了（原因就是上面那三种），只能信自己亲眼查到的。

**实现 `poll()` 的规则**（自己动手写 `poll()`，要守这四条规矩）：

1. **永不阻塞** — 数据未就绪，立即返回 `Pending`，不要在 `poll()` 里站着原地死等。
2. **始终重新注册 Waker** — Waker 实例可能在两次 poll 之间发生了变化，因为新的 `Context` 可能带着新的 Waker。
3. **正确处理虚假唤醒** — 检查实际状态，不要假设被轮询就意味着已就绪。
4. **不要在 `Ready` 之后继续轮询** — 返回 `Ready` 后再被 poll，会怎样是**没有规定**的（未定义）：可能 panic，可能返回 `Pending`，也可能重复 `Ready`。只有 `FusedFuture` 提供了“完成后轮询也安全”的保证。

> **📖 名词解释**
> - **`panic`**：程序报错崩溃。代码发现自己走进了没法继续的情况，就停下来报错。
> - **`FusedFuture`**：一个 trait（能力清单），许诺“我做完以后，你再轮询也不会出乱子”。

<details>
<summary><strong>🏋️ 练习：写一个不怕虚假唤醒的 Flag Future</strong>（点击展开）</summary>

**挑战**：实现一个 `FlagFuture`，它包着一个大家共用的标志：`Arc<AtomicBool>`。被轮询时，先检查标志是不是 `true`。是，就以 `Ready(())` 完成；不是，就存下 Waker，并返回 `Pending`。难点在于：Future 必须正确处理**虚假唤醒**——每次 poll 都要重新检查标志，不能因为自己被叫醒了，就认定标志已经设好。

*提示*：你会用到 `Arc<Mutex<Option<Waker>>>`（或类似的东西），好让外部线程能设置标志并叫醒 Future。用 `poll_fn` 可以写出更简洁的另一种答案。

> **📖 名词解释**
> - **`AtomicBool`**：一个可以由几个线程同时读写的“开 / 关”开关。“原子”的意思是：要么已经完全改好，要么还没改，不会改到一半就被别人看到。
> - **`Arc` / `Mutex` / `Option`**（第 2 章讲过）：`Arc` 是几个人共用一件东西，上面记着“现在有几人在用”；`Mutex` 是一间一次只能进一个人的房间，进去拿钥匙（`.lock()`），出来把钥匙还回去；`Option` 是盒子里可能有也可能没有（`Some` / `None`）。
> - **竞态窗口（race window）**：两件事本该有先后，却可能撞在一起的那一小段时间。
> - **双重检查（double-check）**：同一样东西看两遍——先看，存好 Waker，再看一次。第 2 章 `Delay` 存好 Waker 之后再查一次，用的就是它。

先自己动手试一试，再展开看答案。

<details>
<summary>🔑 参考答案</summary>

```rust
// ========== FlagFuture：不怕虚假唤醒的 Future ==========
// 关键是“双重检查”：检查 flag → 存好 Waker → 再检查一次 flag（道理见代码后面的说明）

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll, Waker};

struct FlagFuture {
    // ↓ 共用的标志：外部线程把它设成 true，表示“那件事已经发生了”
    flag: Arc<AtomicBool>,
    // ↓ 放 Waker 的小格子：poll 时把 Waker 存进来，外部线程取出它来按铃
    waker_slot: Arc<Mutex<Option<Waker>>>,
}

impl FlagFuture {
    fn new(flag: Arc<AtomicBool>, waker_slot: Arc<Mutex<Option<Waker>>>) -> Self {
        FlagFuture { flag, waker_slot }
    }
}

impl Future for FlagFuture {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        // ═══ 第一次检查 ═══
        // ↓ 每次都重新检查实际状态 —— 就算被叫醒了，flag 也可能还是 false（虚假唤醒）
        // → Ordering::Acquire 是一条内存规矩：只要这里读到 true，
        //   对方在把 flag 设成 true 之前做过的所有改动，接下来也都看得到
        if self.flag.load(Ordering::Acquire) {
            return Poll::Ready(());
        }

        // ═══ 存下 / 更新 Waker ═══
        // ↓ 复制一份当前的 Waker，存进共用的小格子
        // ⚠️ 必须用 clone()，不能只借引用：要把东西放进 Arc<Mutex<>>，就得交出所有权
        let mut slot = self.waker_slot.lock().unwrap();
        *slot = Some(cx.waker().clone());

        // ═══ 第二次检查（防竞态） ═══
        // ↓ 从第一次检查到现在，外部线程可能已经把 flag 设好了（道理见代码后面的说明），所以再看一眼
        // → flag 已经设好，就立刻返回 Ready —— 刚才存的 Waker 白存了也没关系
        if self.flag.load(Ordering::Acquire) {
            Poll::Ready(())
        } else {
            Poll::Pending
        }
    }
}

// ---------- 设置方：由外部线程（或者别的异步任务）调用，用来让 Future 完成 ----------
fn set_flag(flag: &AtomicBool, waker_slot: &Mutex<Option<Waker>>) {
    // ↓ 把标志设成 true —— Ordering::Release 是另一条内存规矩，和上面的 Acquire 配对：
    //   保证在这之前的所有内存改动，对读到这个 true 的一方来说都看得见
    flag.store(true, Ordering::Release);

    // ↓ 取出存着的 Waker，调用 wake() 按铃
    //   .take() 把 Option 里的值拿出来，同时在原处放回 None，这样就不会重复按铃
    // → wake() 把任务放回执行器的就绪队列
    if let Some(waker) = waker_slot.lock().unwrap().take() {
        waker.wake();
    }
}

// ---------- 等效的 poll_fn 实现：不用定义 struct，也不用自己手写 impl Future ----------
// “检查标志 → 注册 Waker → 返回结果”这种简单模式，正适合用 poll_fn 来写。
// async fn wait_for_flag(flag: Arc<AtomicBool>, waker_slot: Arc<Mutex<Option<Waker>>>) {
//     std::future::poll_fn(|cx| {
//         if flag.load(Ordering::Acquire) {
//             return Poll::Ready(());
//         }
//         *waker_slot.lock().unwrap() = Some(cx.waker().clone());
//         if flag.load(Ordering::Acquire) { Poll::Ready(()) } else { Poll::Pending }
//     }).await
// }
```

这段代码做了什么：`poll()` 先看一眼标志，已经设成 `true` 就回答“好了”；没设，就把 Waker 存进小格子，**再看一眼**，这才回答“好了”还是“还没好”。`set_flag` 是另一方做的事：设好标志，再取出 Waker 按铃。

为什么要再看一眼？设想这样的顺序：Future 刚看完标志（还没设），外部线程马上把它设好，想按铃，可 Waker 还没存进去，按不了；Future 这才存好 Waker，回答“还没好”。不再看一眼，它就会一直等下去，再也没人来叫它。第二次检查正好补上这个竞态窗口。

所以这个“双重检查”的套路至关重要：它防的是“条件变了”和“注册 Waker”撞车（竞态）。所有 I/O Future 内部用的都是它。这也说明了为什么必须正确处理虚假唤醒：被叫醒了不能想当然，要回头再查一次实际情况。

</details>
</details>

### 两个实用小工具：`poll_fn` 和 `yield_now`

标准库和 tokio 提供了两个实用工具，让你不用手写完整的 `Future` 实现。

> **💡 生活比喻**
> - **`poll_fn` 像一张便利贴。** 不是每件小事都值得专门印一张正式的小票。你在便利贴上写一句“被问到就这样回答”，它就能当小票用。
> - **`yield_now` 像排队时让一让。** 你的业务特别长，柜台一直被你占着，后面的人全堵住了。你办一小段，就说“下一位先请”，自己重新排到队尾，回头再接着办。
>
> 对应到程序里：便利贴上那句话是闭包，写好的便利贴是 `poll_fn` 造出来的 Future；“重新排到队尾”，是任务回到执行器队列的末尾。

先看 `poll_fn`。它让你拿一个**闭包**当 Future 用。闭包是一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。

```rust
// ========== poll_fn：用闭包造出一个一次性的 Future ==========
// 每次这个 Future 被 poll，闭包就被调用一次：返回 Ready 就完成，返回 Pending 就等下次。

use std::future::poll_fn;
use std::task::Poll;

// ↓ poll_fn 接收一个 FnMut 类型的闭包（可以被反复调用）：每次收到 &mut Context，返回 Poll<T>
let value = poll_fn(|cx| {
    // → 可以在闭包里调用 cx.waker()，注册“到时候叫我”的逻辑
    // → 返回 Ready，Future 就完成了；返回 Pending，就等被叫醒后再执行一遍
    Poll::Ready(42)
}).await;  // → .await 推着 poll_fn 返回的 Future，一直做到完成

// ---------- poll_fn 的实际用途：把基于回调的 API 接到 async 世界里来 ----------
async fn read_when_ready(source: &MySource) -> Data {
    // ↓ 每次被 poll，闭包就把联系卡（Context）原样转交给底层 API 的 poll_read 方法
    // → 注册 Waker 的事由底层 API 负责，poll_fn 只是把两边粘在一起
    poll_fn(|cx| source.poll_read(cx)).await
}
```

这段代码做了什么：第一段里，闭包一被调用就回答 `Poll::Ready(42)`，所以 `.await` 等到的结果就是 42；要是闭包回答 `Pending`，就要等被叫醒以后，再执行一遍闭包。第二段是实际用途：`mio`、`polling` 这类底层 I/O 库只有“问一次、答一次”的方法，`poll_fn` 把这样的方法包一层，它就能直接 `.await` 了。什么时候用得上它？把基于回调的 API 接到 async 里；快速试一个想法（做原型）；或者把一段带着复杂 Waker 注册逻辑的一次性操作包起来。

再看 `yield_now`。

```rust
// ========== yield_now：主动把控制权让给执行器 ==========
// 它返回的 Future 第一次被 poll 时，先给自己按一下铃，再返回 Pending；
// 下一轮被 poll 时返回 Ready(())。效果是把当前任务排到队列末尾，让别的任务先跑一跑。

async fn cpu_heavy_work(items: &[Item]) {
    for (i, item) in items.iter().enumerate() {
        // ↓ 这里是纯 CPU 工作，中间没有 .await 点 —— 所以不会自动让出控制权
        process(item);

        // ↓ 每处理 100 个 item，就主动让出一次，让别的任务（比如网络 I/O）有机会往前走
        // ⚠️ 多久让出一次要拿捏好（这叫粒度）：太频繁，调度本身的开销就变大；太稀疏，其他任务就要多等
        if i % 100 == 0 {
            tokio::task::yield_now().await;
        }
    }
}
```

这段代码做了什么：一边埋头算，每处理 100 个元素就 `yield_now().await` 让一让，别的任务趁这段时间往前走。什么时候用得上它？async 循环里全是“埋头算”的活（原因见下面的提醒）；想自己实现一套公平的调度办法；或者写测试时，想让别的任务先往前走一走。

> **何时使用 `yield_now()`**：如果你的异步函数在循环中做了大量 CPU 工作，且中间没有任何 `.await` 点，它会一直霸占执行器线程。定期插入 `yield_now().await`，让大家轮流干活（这就是协作式多任务），别让其他任务白白多等。

> **📖 名词解释**
> - **`FnMut`**：一类闭包。它可以被反复调用，而且可以改动自己记住的变量。
> - **基于回调的 API**：你不去问它，而是先把一个回调交给它；事情办完，它来调用这个回调。回调就是“到时候这样通知我”的小函数。
> - **CPU 密集型**：“埋头算”型，大部分时间在自己算（第 1 章）。
> - **协作式多任务（cooperative multitasking）**：就是前面的协作式调度——大家轮流用 CPU，靠每个任务自己主动让路。
> - **公平调度**：让每个任务都能分到机会的安排办法。
> - **粒度**：这里指隔多久让出一次。

> **关键要点：poll 是怎么工作的**
> - 执行器对已被唤醒的 Future 反复调用 `poll()`：轮询 → `Pending` → 等待唤醒 → 再次轮询
> - Future 必须处理**虚假唤醒**——始终重新检查实际状态，不要假设被 poll 就等于数据已就绪
> - `poll_fn()` 让你用闭包快速造出一个临时 Future，不用定义结构体，也不用自己写 impl
> - `yield_now()` 是 CPU 密集型异步代码的“逃生口”：主动让路（协作式调度），不独占工作线程

> **另请参阅：** [第 2 章 — Future trait 是什么](ch02-the-future-trait.md) 讲 trait 的定义；[第 5 章 — 状态机揭秘](ch05-the-state-machine-reveal.md) 讲编译器到底生成了什么

***
