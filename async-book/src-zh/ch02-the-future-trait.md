# 2. Future trait 是什么 🟡

> **你将学到什么：**
> - `Future` trait 里有哪些零件：`Output`、`poll()`、`Context`、`Waker`
> - Waker 是怎样告诉执行器（executor）“请再来问我一次”的
> - 最要紧的一条规矩：一旦忘了调用 `wake()`，你的程序就会一声不响地卡住
> - 亲手写出一个真的能用的 Future（`Delay`）

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。一个类型把清单上的事都做到了，就叫“实现了这个 trait”。
> - **Future（取餐小票）**：代表“一件将来才会有结果的事”。本章标题里的 `Future` trait，就是所有 Future 都要照着做的那张能力清单。
> - **异步（async）**：发起一件事之后，不站在原地干等，等它有结果了再回来处理。
> - **poll（轮询，通俗地说就是催单）**：问一句“好了吗？”
> - **`Output`**：Future 做完以后给出的结果是什么类型。它是一个**关联类型（associated type）**：清单上留的一个空，谁来照着做，谁就把它填上。
> - **`Poll`**：催单时得到的回答，只有两种情况：`Ready`（好了，结果在这儿）和 `Pending`（还没好）。
> - **`Waker`（取餐呼叫铃）**：事情有进展时按一下铃（调用 `wake()`），叫执行器再来问一次。
> - **`Context`（联系卡）**：催单时一并递过去的一张卡，Future 从里面拿到 Waker。
> - **执行器（executor）**、**运行时（runtime）**：负责催单的服务台，不停地推动 Future 往前走。

## 解剖 Future：它到底由什么组成

先打个比方。

> **💡 生活比喻**
> 第 1 章说过，Future 像快餐店的**取餐小票**。可是，不是随便一张纸都能当取餐小票。把 `Future` trait 想成快餐店贴在墙上的《取餐小票规格》。一张纸要想算“取餐小票”，必须做到两件事：
>
> 1. 票面上印得出“将来换什么”：一个汉堡，还是一杯可乐。
> 2. 服务台拿着票来问“好了吗”的时候，它答得上来，而且只有两种回答：“好了，拿去吧”，或者“还没好，好了我按铃叫你”。
>
> 对应到程序里：小票是 Future；“将来换什么”是 `Output`；服务台拿着票来问，是执行器调用 `poll()`；“好了”和“还没好”这两种回答，是 `Poll` 的两种情况；票上说的“按铃”，是 `Waker`。

Rust 里也有这样一张“要求清单”，名字叫 `Future` trait。异步（async）Rust 里的每一样东西，最后都照着这张清单做，也就是实现了这个 trait。

```rust
// Future trait：所有异步计算共用的那一张“能力清单”，只有两个成员
// 设计思路叫“尽力推进”：能做多少就做多少；实在做不下去了，就留下 Waker、回答 Pending。

pub trait Future {
    // ↓ 关联类型：写明这个 Future 做完以后，给出的结果是哪种类型
    type Output;

    // ↓ 核心方法：执行器靠调用它，推着 Future 往前走
    //   两个参数：钉住的可写借用 self，和带着 Waker 的联系卡 cx
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}

// ↓ Poll 是标准库里现成的枚举（“多选一”的盒子），只有两种情况（变体）
pub enum Poll<T> {
    Ready(T),   // → 做完了，盒子里装着结果 T
    Pending,    // → 还没好；已经留下了 Waker，等着被叫醒
}
```

这段代码就是整张清单，短得出奇，只有**两个成员**（清单上列出的两样东西）：`Output` 和 `poll()` 方法。

就这样。`Future` 就是**任何能被轮询（poll）的东西**。你问它“你做完了吗？”，它只会给两种回答：

- “做完了，结果在这儿。”——对应 `Poll::Ready`，里面装着结果。
- “还没好。我准备好了会叫醒你。”——对应 `Poll::Pending`。说这句话之前，它已经留下了 `Waker`，等着被叫醒。

> **📖 名词解释**（代码里的词）
> - **状态机（state machine）**：进度记录册，记着做到第几步、每一步的中间结果。有的状态机会记着“我自己身上的某个零件在什么位置”，它一旦搬家，这些记录就全错了。所以需要 `Pin` 钉住它（第 4 章细讲）。
> - **`Pin<&mut Self>`**：`Pin` 把东西钉在原地，不许它搬家；`&mut Self` 是“可写借用”，也就是借来用，还能改里面的内容。合起来就是：这个 Future 被钉在原地不动，你可以改它里面记的东西。
> - **`Context<'_>`**：联系卡，执行器来催单时一并递过来，里面装着 `Waker`。`'_` 是生命周期标记，意思是“能借用多久，由编译器自己推断”。

### 四个零件：Output、poll()、Context、Waker

下面这张**时序图**，画的是四个零件怎样配合，完成一次催单。

```mermaid
sequenceDiagram
    participant E as Executor（执行器）
    participant F as Future（任务）
    participant OS as 操作系统<br/>（例如 epoll/kqueue）
    participant R as Reactor（Runtime）

    E->>F: 调用 poll(cx)
    Note right of F: Future 尝试执行操作
    F->>OS: 系统调用（例如读取 TCP socket）
    OS-->>F: 返回错误：尚未 Ready

    F->>R: 注册 Waker
    F-->>E: 返回 Poll::Pending
    Note left of E: 任务移出<br/>运行队列

    E->>E: (Executor 运行其他任务或休眠)
    R->>OS: epoll_wait() / 轮询 OS 事件

    Note right of OS: (稍后) 新数据到达
    OS-->>R: 唤醒 Reactor：数据已 Ready

    R->>R: Reactor 找到对应 Waker
    R->>E: 调用 Waker::wake()
    Note right of E: 任务被推回<br/>Executor 运行队列

    E->>F: 再次调用 poll(cx)
    Note right of F: Future 重试操作
    F->>OS: 系统调用（例如读取 TCP socket）
    OS-->>F: 成功：返回数据缓冲区
    F-->>E: 返回 Poll::Ready(Data)
```

**怎么看这张图**：最上面一排是四个角色，`Executor`（执行器）、`Future`（任务）、操作系统、`Reactor`；从上往下是时间的顺序；箭头是“谁对谁做了什么”，实线 `->>` 是一方发出的请求，虚线 `-->>` 是对方给回来的回答，带 Note 的行是贴在旁边的便签。

按顺序读。前一半是“还没好”：执行器带着联系卡来催单（调用 `poll(cx)`），Future 请操作系统读数据，没读到，就把 `Waker` 登记给 Reactor，回答 `Poll::Pending`；执行器把这个任务移出运行队列，去忙别的或者休眠。后一半是“好了”：新数据到了，Reactor 用 `epoll_wait()` 盯到了，就找到对应的 `Waker` 按铃（调用 `Waker::wake()`）；执行器把任务推回运行队列，再次调用 `poll(cx)`，这一次 Future 重试成功，回答 `Poll::Ready(Data)`。

最要紧的是：Future 说“还没好”之前，先留下了 `Waker`；将来有人按这只铃，执行器才会再来问。

> **📖 名词解释**（图里的词）
> - **Reactor（监听员）**：运行时里的一个角色，专门盯着“操作系统那头有没有动静”。图里写的是 Reactor（Runtime），就是说它是运行时的一部分。
> - **操作系统**：管着整台电脑的大管家。程序想读网络、读文件，都得请它帮忙。
> - **系统调用（system call）**：程序开口请操作系统帮忙做一件事。图里的“读取 TCP socket”就是一次系统调用。
> - **TCP socket**：一条网络连线上的“插口”。读它，就是在等连线那头传来数据。
> - **epoll / kqueue**：操作系统自带的“盯梢工具”：让它盯着很多条网络连线，哪条有动静，它就报告。epoll 是 Linux 上的，kqueue 是 macOS 这类系统上的。`epoll_wait()` 是 Reactor 用来问“有动静了吗”的那一步。
> - **运行队列（就绪队列）**：执行器手上的待办名单。谁在上面，谁就会被轮询。

下面把 `Future` 拆开，一个零件一个零件地看。先看最简单的一个 Future：它一被问，就回答“好了”。

```rust
// 最简单的 Future 实现 —— 一问就说“好了”，用来看 trait 的基本结构
// 手写一个 Future 分三步：定义一个 struct，填上 Output，写 poll() 方法。

// ↓ 导入手写 Future 要用的三样东西
use std::future::Future;   // → Future trait 本身
use std::pin::Pin;         // → Pin：把东西钉在原地不挪动
use std::task::{Context, Poll};  // → 联系卡（里面带着 Waker）和 Poll 枚举

// ↓ 这个结构体不需要任何字段，因为它的结果直接写死在代码里
struct Ready42;

impl Future for Ready42 {
    // ↓ 做完时给出一个 i32（整数）值
    type Output = i32;

    // ↓ 参数名前的下划线表示：这个 Future 用不着联系卡里的 Waker，因为它一问就好
    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<i32> {
        // → 直接返回 Ready —— 这个 Future 第一次被 poll 就做完了
        Poll::Ready(42)
    }
}
```

这段代码手写了一个最小的 Future：先定义一个结构体（`struct`：自己起名的一种类型，可以把几个值装在一起），再填上 `Output`，最后写 `poll()`。它也是最简单的状态机，只有“已经做完”一种状态；真实的状态机（比如 `async fn` 生成的那些）会在不同的 `.await` 点之间切换状态。

**四个零件，各管什么：**

- **`Output`** — Future 做完时给出的结果是什么类型。拿 `async fn foo() -> String` 来说，这个异步函数将来会给出一段文字 `String`，所以它的 `Output` 就是 `String`。
- **`poll()`** — 执行器调用它来检查进度。返回 `Ready(value)` 表示“做完了，结果是 value”；返回 `Pending` 表示“还得等”。
- **`Pin<&mut Self>`** — 保证 Future 存放的位置不会被挪动。自己引用自己的状态机需要这个保证（详见第 4 章）。
- **`Context`** — 这张联系卡带着 `Waker`，让 Future 在准备好继续往下做的时候，能给执行器发一个信号。

### Waker 契约：说了“还没好”，就必须留下呼叫铃

“契约”就是双方约好、谁都不能违反的规矩。`Waker` 用的是**回调**（callback）的办法：先把“到时候这样通知我”交代下去；事情发生了，对方照着做。

规矩只有一条，也是这一章最要紧的一句话：**Future 回答 `Pending` 之前，必须安排好“待会儿有人调用 `waker.wake()`”。** 不这样做，执行器就永远不会再轮询它，程序就会卡死。

> **💡 生活比喻**
> 你点了餐，拿到一张取餐小票。服务台不会守在后厨门口干等你的汉堡，它还要照顾别的客人。所以约定是：你这张小票如果回答“还没好”，就**必须**留下一只呼叫铃，说好“汉堡好了就按铃”。铃一响，服务台才回来取餐。
>
> 要是你嘴上说“还没好”，却没留下铃铛，服务台一走开就再也不会回来。你的汉堡永远躺在后厨，没有人来取。
>
> 对应到程序里：呼叫铃是 `Waker`；按铃是调用 `waker.wake()`；服务台回来再问，是执行器再次轮询；汉堡永远没人取，就是程序卡死。

下面动手写一个真的 Future：`Delay`。你告诉它“等多久”，它靠一个后台线程来计时，等够这么长时间才完成；时间一到，线程就按铃。它只是演示用的写法，正式项目里应该用 `tokio::time::sleep`。

> **📖 名词解释**（代码里的词）
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。`thread::spawn` 的意思是“再叫一个工人来，让他自己去干”。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。`move || { ... }` 里的 `move` 表示：让它把用到的变量一起带走。
> - **`Arc`**：几个人共用一件东西，上面记着“现在有几人在用”，最后一个走的人负责关灯。`Arc::clone` 只是多记一个使用的人，不复制东西本身。
> - **`Mutex`**：一间一次只能进一个人的房间。进去要拿钥匙（加锁），出来把钥匙还回去（解锁）。代码里的 `.lock().unwrap()` 就是“拿钥匙进屋”；这一行语句结束时，钥匙自动还回去。
> - **`Option`**：盒子里可能有东西，也可能没有。`Some` 是有，`None` 是没有。
> - **竞态（race condition）**：两件事同时发生，先后顺序说不准，结果可能出错。
> - **`()`**：一种“什么结果都不带”的类型。`Delay` 的 `Output` 是 `()`，意思是它做完只是告诉你一声“时间到了”，不交出任何东西。

> **💡 生活比喻**
> 你点了一道“焖 10 分钟才好吃”的菜。服务台来催单时，后厨这样应对：
>
> 1. 先看一眼墙上的牌子。牌子翻成“好了”，就直接上菜。
> 2. 把服务台带来的呼叫铃收好，放进铃铛存放处。
> 3. 如果还没派人盯计时器，就派一个人去盯着。
> 4. 离开前再看一眼牌子——后厨和盯计时器的人是同时干活的（这就是竞态），可能刚看完牌子，盯计时器的人就把它翻成了“好了”。翻了就直接上菜；不看就答“还没好”，这件事可能永远没人再来问。
> 5. 回答服务台：“还没好。”
>
> 盯计时器的人时间一到，就把牌子翻成“好了”，再按铃。服务台听到铃，回来催单。这一次看到牌子，就把菜端出来。
>
> 对应到程序里：牌子是 `completed`；铃铛存放处是 `waker_stored`；派人盯计时器是 `thread::spawn`；盯够时间再按铃是 `w.wake()`。

```rust
// Delay：一个用“后台线程 + Waker”做出来的 Future
// 核心思路：时间还没到，不站在原地干等——保存 Waker（留下呼叫铃，意思是“到时候叫我”），
// 回答 Pending（把 CPU 让出来，让执行器去处理别的任务）；后台线程等时间一到，就调用 waker.wake()，执行器重新安排这个任务。

use std::task::{Context, Poll, Waker};
use std::pin::Pin;
use std::future::Future;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

/// 一个等够指定时长才完成的 Future（演示用的写法；正式项目里应该用 tokio::time::sleep）
struct Delay {
    // ↓ “好了没”牌子：后台线程把里面改成 true，表示时间到了
    completed: Arc<Mutex<bool>>,
    // ↓ 呼叫铃存放处：poll() 时把 Waker 存进来，后台线程拿它来按铃
    waker_stored: Arc<Mutex<Option<Waker>>>,
    // ↓ 要等多长时间
    duration: Duration,
    // ↓ 后台线程是不是已经开过了（保证只开一次）
    started: bool,
}

impl Delay {
    fn new(duration: Duration) -> Self {
        Delay {
            completed: Arc::new(Mutex::new(false)),
            waker_stored: Arc::new(Mutex::new(None)),
            duration,
            started: false,
        }
    }
}

impl Future for Delay {
    // ↓ 结果是 ()：什么结果都不带，等到时间就行
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        // ═══ 阶段 1：先看牌子，时间到了没有 ═══
        // ↓ 这一步要排在“存 Waker”前面：已经完成就直接返回 Ready，用不着留下呼叫铃
        if *self.completed.lock().unwrap() {
            return Poll::Ready(());
        }

        // ═══ 阶段 2：存下 Waker ═══
        // ↓ 从联系卡里复制一份 Waker 存进 waker_stored：执行器每次 poll 带来的可能是新的
        // → cx.waker() 给出当前任务的 Waker（借来的引用），.clone() 复制一份很便宜（Waker 内部是 Arc）
        // → 后台线程等够时间后拿它来按铃
        *self.waker_stored.lock().unwrap() = Some(cx.waker().clone());

        // ═══ 阶段 3：第一次被问时，叫一个后台线程来计时 ═══
        if !self.started {
            self.started = true;

            // ↓ 复制 Arc（只是多记一个“有人在用”，不复制底下的数据），交给闭包一起带走
            let completed = Arc::clone(&self.completed);
            let waker = Arc::clone(&self.waker_stored);
            let duration = self.duration;

            // ↓ 新开一个线程，让它在那儿原地干等指定的时长
            thread::spawn(move || {
                thread::sleep(duration);  // ← 原地干等（演示用；正式项目请用定时器接口）

                // ↓ 把牌子翻成“好了”
                *completed.lock().unwrap() = true;

                // ⚠️ 关键一步：把存着的 Waker 取出来，按铃 wake()，任务就被放回执行器的就绪名单
                // → 漏了这一步，执行器就再也不会 poll 这个 Future，程序会一直等下去
                if let Some(w) = waker.lock().unwrap().take() {
                    w.wake(); // → “喂，执行器，我准备好了——请再来问我一次！”
                }
            });
        }

        // ═══ 阶段 4：存好 Waker 以后再查一次牌子（防竞态） ═══
        // ⚠️ 后台线程随时可能正好把 completed 牌子翻成“好了”，不复查就可能永远停在 Pending
        if *self.completed.lock().unwrap() {
            return Poll::Ready(());
        }

        // → 还没到时间：回答 Pending，把控制权交还给执行器
        Poll::Pending
    }
}
```

这段代码做了什么：`poll()` 走四步——看牌子、存 `Waker`、第一次被问时开一个后台线程去计时、再看一眼牌子；牌子没翻，就回答 `Pending`。后台线程等够时间，翻牌子、按铃（`w.wake()`），执行器就把任务放回运行队列，回来再问一次。

为什么最后要再看一眼牌子？因为 `poll()` 在跑的时候，后台线程也在同时跑，随时可能正好把 `completed` 改成 `true`。先后顺序说不准，这就是竞态；只看一次就答“还没好”，就可能错过“时间已经到了”，从此再也没人来问。

> **关键洞察**：在 C# 里，有一个叫 `TaskScheduler` 的“调度员”会自动处理唤醒，你不用操心。在 Rust 里，按铃这件事归**你**（或者你用的 I/O 库，也就是帮你读写网络、读写文件的工具库）负责，也就是调用 `waker.wake()`。要是忘了调用，你的程序就会**静默挂起**：一声不响地卡住，没有任何错误提示。

### 小练习：实现 CountdownFuture

<details>
<summary>🏋️ 练习（点击展开）</summary>

**挑战**：写一个 `CountdownFuture`，像火箭发射前的倒计时。它从 N 数到 0，每被轮询一次，就打印一次当前的数字。数到 0 的时候，用 `Ready("Liftoff!")` 宣告完成（Liftoff 就是“发射升空”）。

*提示*：这个 Future 要在 `struct` 里存住“现在数到几了”，每次轮询时把它减 1。记住：每次都要重新留下呼叫铃（注册 `Waker`）！

先自己动手写一写，再展开看答案。

<details>
<summary>🔑 参考答案</summary>

```rust
// CountdownFuture：看 poll() 里的状态是怎样一步一步往前走的
// 核心思路：每次 poll() 只往前走一步（count 减 1，相当于翻到下一页），然后回答 Pending 或 Ready。
// 这种“一步一步往前挪”的做法，就是 Rust 异步状态机的做法。
// ⚠️ “马上给自己按铃”只是演示，效果是不停地被问；正式项目里应该等定时器、等 I/O 来推动状态往前走。

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

struct CountdownFuture {
    count: u32,  // → 现在数到几了（还剩几个数），每被 poll 一次减 1
}

impl CountdownFuture {
    fn new(start: u32) -> Self {
        CountdownFuture { count: start }
    }
}

impl Future for CountdownFuture {
    // ↓ 做完以后给出一段文字（字符串切片 &'static str）
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.count == 0 {
            // → 数到 0 了，给出最终结果
            println!("Liftoff!");
            Poll::Ready("Liftoff!")
        } else {
            // → 还没数完：打印现在的数字，把它减 1，留下呼叫铃
            println!("{}...", self.count);
            self.count -= 1;

            // ↓ 马上给自己按铃，执行器下一轮循环就会再来 poll
            // → wake_by_ref() 不会把 Waker 用掉，可以反复调用
            cx.waker().wake_by_ref();

            Poll::Pending
        }
    }
}
```

**关键点**：这段代码每被轮询一次，只往前走一步：还没数到 0，就打印当前的数字、把它减 1、给自己按铃，然后回答 `Pending`。所以这个 Future 每数一个数，就需要被轮询一次；每次它回答 `Pending` 之前，都会立刻唤醒自己，好让执行器马上再来轮询。在正式项目里，你应该用定时器，而不是这样的**忙轮询**——不停地问“好了吗？好了吗？”，哪怕什么都没变，CPU 一直空转，白白浪费。

为什么要给自己按铃？因为它回答了 `Pending`，按契约就得留下叫醒自己的办法。它手头没有定时器，只好自己马上按铃，让执行器下一轮立刻再来问。这样执行器会被叫个不停，所以这只是演示用的写法。

> **📖 名词解释**（练习里的词）
> - **`wake_by_ref()`**：也是按铃。`wake()` 会把 `Waker` 本身用掉；`wake_by_ref()` 不会，按完 `Waker` 还在，可以反复调用。
> - **字符串切片 `&'static str`**：一段文字。`'static` 是生命周期标记，表示这段文字在程序运行的整个期间都在，不会消失。
> - **I/O**：输入和输出，也就是读写网络、读写文件这类“等别人”的事。

</details>
</details>

> **关键要点：Future trait 是什么**
> - `Future::poll()` 只会给两种回答：`Poll::Ready(value)`（好了，结果是 value）或 `Poll::Pending`（还没好）
> - Future 必须在返回 `Pending` 之前留下 `Waker`——执行器靠它才知道什么时候该再来轮询
> - `Pin<&mut Self>` 保证 Future 待在原来的位置、不被挪动（自己引用自己的状态机需要这个保证——详见第 4 章）
> - 异步 Rust 里的每一样东西——`async fn`、`.await`、各种组合器（把 Future 拼起来用的小工具）——都建立在这个 trait 之上

> **另请参阅：** [第 3 章 — poll 是怎么工作的](ch03-how-poll-works.md) 了解执行器的轮询循环，[第 6 章 — 手工构建 Future](ch06-building-futures-by-hand.md) 学习更复杂的实现

***
