# 2. Future trait 🟡

> **你将学到什么：**
> - `Future` trait 里有哪些零件：`Output`、`poll()`、`Context`、`Waker`
> - Waker 是怎样告诉执行器（executor）“请再来问我一次”的
> - 最要紧的一条规矩：一旦忘了调用 `wake()`，你的程序就会一声不响地卡住
> - 亲手写出一个真的能用的 Future（`Delay`）

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。一个类型把清单上的事都做到了，就叫“实现了这个 trait”。
> - **Future（取餐小票）**：代表“一件将来才会有结果的事”。
> - **poll（轮询）**：催单，问一句“好了吗？”
> - **执行器 / 运行时（Executor / Runtime）**：负责催单的服务台，不停地推动 Future 往前走。
> - **Waker（取餐呼叫铃）**：事情有进展时按一下铃，叫执行器再来问一次。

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
// ============================================================
// Future trait：所有异步计算共用的那一张“能力清单”
// ============================================================
// Future 代表“还没做完、将来才有结果”的异步计算。
// Rust 异步世界里的每一样东西 —— async fn、.await、tokio::spawn、
// 各种把 Future 拼起来用的小工具（组合器）—— 到头来都建在这个
// 只有两样东西（两个成员）的 trait 之上。
//
// poll() 的设计思路叫“尽力推进”，意思是能做多少就做多少：
//   每次被调用，都尽量往前多做几步，直到碰上“只能等”的地方，或者做完。
//   实在做不下去了，就留下 Waker（登记“到时候叫我”），回答 Pending，等外面的事件来叫醒它。

pub trait Future {
    // ↓ 关联类型：写明这个 Future 做完以后，给出的结果是哪种类型
    // → 拿 async fn foo() -> String 来说，Output 就是 String
    type Output;

    // ↓ 核心方法：执行器靠调用它，推着 Future 往前走
    //   self: Pin<&mut Self> —— 钉住的可写借用：保证 Future 在被问的半路上不会被挪走
    //                           （自己引用自己的状态机（state machine）需要这个保证，详见第 4 章）
    //   cx: &mut Context<'_>  —— 里面带着 Waker，用来留下“我准备好了，就这样通知你”的约定（回调）
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>;
}

// ↓ Poll 是标准库里现成的枚举（“多选一”的盒子），只有两种情况（变体）
pub enum Poll<T> {
    Ready(T),   // → 做完了，盒子里装着结果 T
    Pending,    // → 还没好；已经留下了 Waker，等着被叫醒
}
```

这张清单短得出奇，只有**两个成员**（清单上列出的两样东西）：一个是 `Output`，一个是 `poll()` 方法。

就这样。`Future` 就是**任何能被轮询（poll）的东西**。你问它“你做完了吗？”，它只会给两种回答：

- “做完了，结果在这儿。”——对应 `Poll::Ready`，里面装着结果。
- “还没好。我准备好了会叫醒你。”——对应 `Poll::Pending`。说这句话之前，它已经留下了 `Waker`，等着被叫醒。

> **📖 名词解释**
> - **关联类型（associated type）**：清单上留的一个空，谁来照着做，谁就把它填上。`Output` 就是这个空，填的是“将来结果的类型”。拿 `async fn foo() -> String` 来说，这个异步函数将来会给出一段文字 `String`，所以它的 `Output` 就是 `String`。
> - **枚举（enum）和变体（variant）**：枚举是“多选一”的盒子，变体是盒子里的一种情况。`Poll` 是标准库里现成的枚举，只有 `Ready` 和 `Pending` 两种情况。
> - **状态机（state machine）**：进度记录册，记着做到第几步、每一步的中间结果。有的状态机会记着“我自己身上的某个零件在什么位置”，它一旦搬家，这些记录就全错了。所以需要 `Pin` 钉住它（第 4 章细讲）。
> - **`Pin<&mut Self>`**：`Pin` 把东西钉在原地，不许它搬家；`&mut Self` 是“可写借用”，也就是借来用，还能改里面的内容。合起来就是：这个 Future 被钉在原地不动，你可以改它里面记的东西。
> - **`Context<'_>`**：执行器来问的时候顺手带来的一个小包，里面装着 `Waker`。`'_` 是生命周期标记，意思是“能借用多久，由编译器自己推断”。
> - **回调（callback）**：先把“到时候这样通知我”交代下去；时候到了，对方照着做。

### 四个零件：Output、poll()、Context、Waker

这张清单上一共四个零件，先认识一下：`Output` 说“将来给什么结果”，`poll()` 是“被问的时候怎么回答”，`Context` 是“装着呼叫铃的小包”，`Waker` 是“呼叫铃”本身。

下面这张图叫**时序图**，画的是四个零件怎样配合，完成一次催单。看图的方法：

- 最上面一排是四个角色：`Executor`（执行器，就是服务台）、`Future`（任务，就是小票）、操作系统、`Reactor`。
- 从上往下就是时间的顺序，一行是一件事。
- 箭头是“谁对谁做了什么”，箭头旁边的字就是做的事。`->>` 是实线箭头，表示一方发出的请求；`-->>` 是虚线箭头，表示对方给回来的回答。
- 带 Note 的行，是贴在旁边的便签，用来说明当时的情况。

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

把图翻译成大白话：

1. 执行器来催单：调用 `poll(cx)`。
2. Future 试着往下做。它去请操作系统读网络上传来的数据，操作系统回答：“还没准备好。”
3. Future 把 `Waker`（呼叫铃）登记给 Reactor，然后回答执行器：`Poll::Pending`（还没好）。
4. 执行器把这个任务从运行名单上拿下来，去忙别的任务，或者休息一会儿。
5. Reactor 这边一直盯着操作系统（用的是 `epoll_wait()` 这类办法）。
6. 过了一会儿，新数据到了。操作系统告诉 Reactor：“数据准备好了。”
7. Reactor 找到对应的 `Waker`，按铃：调用 `Waker::wake()`。执行器把任务放回运行名单。
8. 执行器再次调用 `poll(cx)`。这一次 Future 重试，操作系统把数据交了出来，Future 回答：`Poll::Ready(Data)`（好了，数据在这儿）。

图里最要紧的是第 3 步和第 7 步：Future 说“还没好”之前，先留下了 `Waker`；将来有人按这只铃，执行器才会再来问。

> **📖 名词解释**
> - **Reactor（监听员）**：运行时里的一个角色，专门盯着“操作系统那头有没有动静”。图里写的是 Reactor（Runtime），就是说它是运行时的一部分。
> - **操作系统**：管着整台电脑的大管家。程序想读网络、读文件，都得请它帮忙。
> - **系统调用（system call）**：程序开口请操作系统帮忙做一件事。图里的“读取 TCP socket”就是一次系统调用。
> - **TCP socket**：一条网络连线上的“插口”。读它，就是在等连线那头传来数据。
> - **epoll / kqueue**：操作系统自带的“盯梢工具”：让它盯着很多条网络连线，哪条有动静，它就报告。epoll 是 Linux 上的，kqueue 是 macOS 这类系统上的。`epoll_wait()` 是 Reactor 用来问“有动静了吗”的那一步。
> - **运行队列（就绪队列）**：执行器手上的待办名单。谁在上面，谁就会被轮询。

下面把 `Future` 拆开，一个零件一个零件地看。先看最简单的一个 Future：它一被问，就回答“好了”。

```rust
// ============================================================
// 最简单的 Future 实现 —— 一问就说“好了”，用来看 trait 的基本结构
// ============================================================
// 这个例子展示了 Future trait 的最小实现骨架：
//   1. 定义一个 struct（它是状态机的记录册，状态都记在它身上）
//   2. 填上关联类型 Output（它是最终结果的类型）
//   3. 实现 poll() 方法（它决定这本记录册被问的时候怎么往前走）
//
// Ready42 是最简单的状态机：它只有一种状态 —— “已经做完”。
// 真实的状态机（比如 async fn 生成的那些）会在不同的 .await 点之间切换状态。

// ↓ 导入 Future trait 和相关类型 —— 手写 Future 必须用到的三样东西
use std::future::Future;   // → Future trait 本身
use std::pin::Pin;         // → Pin 类型：把东西钉在原地不挪动（给“自己引用自己”的结构用）
use std::task::{Context, Poll};  // → Context（里面带着 Waker）和 Poll 枚举

// ↓ 这个结构体不需要任何字段，因为它的结果直接写死在代码里
struct Ready42;

impl Future for Ready42 {
    // ↓ 做完时给出一个 i32（整数）值
    type Output = i32;

    // ↓ poll() 的签名，逐个看：
    //   self: Pin<&mut Self>   调用之前已经被 Pin 钉住，保证不会挪位
    //   _cx: &mut Context<'_>  名字前面的下划线表示：这个 Future 用不着里面的 Waker，
    //                          因为它一问就好，永远不会返回 Pending
    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<i32> {
        // → 直接返回 Ready —— 这个 Future 第一次被 poll 就做完了
        Poll::Ready(42)
    }
}
```

**四个零件，各管什么：**

- **`Output`** — Future 做完时给出的结果是什么类型。对于 `async fn foo() -> String`，`Output` 就是 `String`。
- **`poll()`** — 执行器调用它来检查进度。返回 `Ready(value)` 表示“做完了，结果是 value”；返回 `Pending` 表示“还得等”。
- **`Pin<&mut Self>`** — 保证 Future 存放的位置不会被挪动。自己引用自己的状态机需要这个保证（详见第 4 章）。
- **`Context`** — 带着 `Waker`，让 Future 在准备好继续往下做的时候，能给执行器发一个信号。

> **💡 生活比喻**
> 还是快餐店。前两个零件，上面的比喻已经对上号了。`Pin<&mut Self>` 是说催单的时候这张票必须平放在台面上、不许挪动，但服务台可以在票上做记录；`Context` 是服务台催单时一并放上台面的呼叫铃，意思是“有进展就按它叫我”。

### Waker 契约：说了“还没好”，就必须留下呼叫铃

“契约”就是双方约好、谁都不能违反的规矩。

`Waker` 是 Rust 里的“取餐呼叫铃”。它用的是**回调**的办法：先把“到时候这样通知我”交代下去；事情发生了，对方照着做。

规矩只有一条，也是这一章最要紧的一句话：

**Future 回答 `Pending` 之前，必须安排好“待会儿有人调用 `waker.wake()`”。** 不这样做，执行器就永远不会再轮询它，程序就会卡死。

> **💡 生活比喻**
> 你点了餐，拿到一张取餐小票。服务台不会守在后厨门口干等你的汉堡，它还要照顾别的客人。所以约定是：你这张小票如果回答“还没好”，就**必须**留下一只呼叫铃，说好“汉堡好了就按铃”。铃一响，服务台才回来取餐。
>
> 要是你嘴上说“还没好”，却没留下铃铛，服务台一走开就再也不会回来。你的汉堡永远躺在后厨，没有人来取。
>
> 对应到程序里：呼叫铃是 `Waker`；按铃是调用 `waker.wake()`；服务台回来再问，是执行器再次轮询；汉堡永远没人取，就是程序卡死。

道理是这样的：执行器一收到 `Pending`，就会把这个任务放下，去干别的，或者休息。它什么时候回来？只看一件事：铃响了没有。

下面动手写一个真的 Future：`Delay`。你告诉它“等多久”，它等够这么长时间才完成。它靠一个后台线程来计时，时间一到，线程就按铃。它只是演示用的写法，正式项目里应该用 `tokio::time::sleep`。

> **📖 名词解释**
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
> 4. 离开前再看一眼牌子。因为后厨和盯计时器的人是同时干活的，先后顺序说不准（这就是竞态）：可能铃铛还没存好，盯计时器的人就已经把牌子翻成了“好了”。后厨要是不再看一眼，直接回答“还没好”，这件事就可能永远没人再来问。所以再看一眼：牌子是“好了”，就直接上菜。
> 5. 回答服务台：“还没好。”
>
> 盯计时器的人时间一到，就把牌子翻成“好了”，再按铃。服务台听到铃，回来催单。这一次看到牌子，就把菜端出来。
>
> 对应到程序里：牌子是 `completed`；铃铛存放处是 `waker_stored`；派人盯计时器是 `thread::spawn`；盯够时间再按铃是 `w.wake()`。

```rust
// ============================================================
// Delay：一个用“后台线程 + Waker”做出来的 Future
// ============================================================
// 核心思路：poll() 发现“时间还没到”的时候，不站在原地干等（自旋等待），而是：
//   1. 保存 Waker → 留下呼叫铃，意思是“到时候叫我”
//   2. 返回 Pending → 把 CPU 让出来，让执行器可以去处理别的任务
//   3. 外面那个线程等时间到了，就调用 waker.wake() → 执行器收到通知，重新安排这个任务
//
// 设计要点：
//   - Arc<Mutex<bool>>      → 几个线程共用的“好了没”牌子
//   - Arc<Mutex<Option<Waker>>> → 能安全地在各个线程之间传递的呼叫铃存放处
//   - started 字段          → 防止重复开后台线程
//   - 双重检查模式           → 堵住“铃铛还没存好，时间却已经到了”这种竞态漏洞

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
    // ↓ 呼叫铃存放处：poll() 时把 Waker 复制一份存进来，后台线程要用它来按铃叫醒执行器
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
        // ⚠️ 注意：这一步必须排在“存 Waker”前面，
        // 因为已经完成的话，直接返回 Ready 就行，用不着留下呼叫铃。
        if *self.completed.lock().unwrap() {
            return Poll::Ready(());
        }

        // ═══ 阶段 2：存下 Waker ═══
        // ↓ 从 Context 里复制一份 Waker 存起来 —— 执行器每次 poll 时带来的 Waker 可能是新的
        // → cx.waker() 给出当前这个任务的 Waker（借来的引用）
        // → .clone() 复制出一份 Waker。Waker 内部是 Arc，复制起来很便宜
        // → 存进 waker_stored，后台线程等够时间后拿它来按铃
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

                // ⚠️ 关键一步：把存着的 Waker 取出来，按铃 wake()
                // → wake() 把这个任务重新放回执行器的就绪名单
                // → 漏了这一步，执行器就再也不会 poll 这个 Future，程序会一直等下去
                if let Some(w) = waker.lock().unwrap().take() {
                    w.wake(); // → “喂，执行器，我准备好了——请再来问我一次！”
                }
            });
        }

        // ═══ 阶段 4：存好 Waker 以后再查一次牌子（防竞态） ═══
        // ⚠️ 注意：阶段 2 和“后台线程等够时间”之间可能撞车（竞态） ——
        // 后台线程有可能在 Waker 还没存进去之前，就已经把 completed 牌子翻成了“好了”。
        // 如果不做这次复查，这个 Future 就会永远停在 Pending。
        if *self.completed.lock().unwrap() {
            return Poll::Ready(());
        }

        // → 还没到时间：回答 Pending，把控制权交还给执行器
        Poll::Pending
    }
}
```

为什么存好 `Waker` 以后要再看一眼牌子？因为 `poll()` 在执行的时候，后台线程也在同时跑，随时可能正好把 `completed` 改成 `true`。先后顺序说不准，这就是竞态。只看一次就回答“还没好”，就可能错过“时间已经到了”，从此再也没人来问。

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
// ============================================================
// CountdownFuture：看 poll() 里的状态是怎样一步一步往前走的
// ============================================================
// 核心思路：每次 poll() 只往前走一步，然后回答 Pending 或者 Ready。
//   这种“一步一步往前挪”的做法，就是 Rust 异步状态机的本质。
//
// 设计要点：
//   - count 字段记着现在的状态（还剩几个数没数）
//   - 每次 poll 把 count 减 1，相当于简单地翻到下一页（状态转移）
//   - cx.waker().wake_by_ref() 立刻给自己按铃 —— 执行器就会马上再来 poll
//
// ⚠️ 注意：这个例子用“马上按铃”的办法，模拟出“不停地被问”的效果（忙轮询）。
// 正式项目里应该等定时器、等 I/O 来推动状态往前走，别让 CPU 空转浪费。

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

**关键点**：这个 Future 每数一个数，就需要被轮询一次。每次它回答 `Pending` 之前，都会立刻唤醒自己，好让执行器马上再来轮询。在正式项目里，你应该用定时器，而不是这样的忙轮询。

为什么要给自己按铃？因为它回答了 `Pending`，按契约就得留下叫醒自己的办法。它手头没有定时器，只好自己马上按铃，让执行器下一轮立刻再来问。可这样执行器就被叫个不停，CPU 一直在空转，所以这只是演示用的写法。

> **📖 名词解释**
> - **忙轮询**：不停地问“好了吗？好了吗？”，哪怕什么都没变。这样 CPU 一直空转，白白浪费。
> - **`wake_by_ref()`**：也是按铃。`wake()` 会把 `Waker` 本身用掉；`wake_by_ref()` 不会，按完 `Waker` 还在，可以反复调用。
> - **字符串切片 `&'static str`**：一段文字。`'static` 是生命周期标记，表示这段文字在程序运行的整个期间都在，不会消失。
> - **I/O**：输入和输出，也就是读写网络、读写文件这类“等别人”的事。

</details>
</details>

> **关键要点 — Future trait**
> - `Future::poll()` 只会给两种回答：`Poll::Ready(value)`（好了，结果是 value）或 `Poll::Pending`（还没好）
> - Future 必须在返回 `Pending` 之前留下 `Waker`——执行器靠它才知道什么时候该再来轮询
> - `Pin<&mut Self>` 保证 Future 待在原来的位置、不被挪动（自己引用自己的状态机需要这个保证——详见第 4 章）
> - 异步 Rust 里的每一样东西——`async fn`、`.await`、各种组合器——都建立在这个 trait 之上

> **另请参阅：** [第 3 章 — Poll 的工作原理](ch03-how-poll-works.md) 了解执行器的轮询循环，[第 6 章 — 手工构造 Future](ch06-building-futures-by-hand.md) 学习更复杂的实现

***
