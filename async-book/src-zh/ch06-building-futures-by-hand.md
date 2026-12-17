# 6. 手工构建 Future

> **你将学到什么：**
> - 亲手做一个 `TimerFuture`：让一个后台线程帮它计时，时间一到就把执行器叫回来
> - 亲手做一个 `Join` 组合器（combinator）：让两个 Future 同时往前走，两个都做完才算完
> - 亲手做一个 `Select` 组合器：让两个 Future 竞速（赛跑），谁先做完就要谁的结果
> - 组合器是怎样一层套一层的——Future 里面再装 Future

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **Future（取餐小票）**：代表“一件将来才会有结果的事”。
> - **poll（轮询）**：催单，问一句“好了吗？”
> - **执行器 / 运行时（Executor / Runtime）**：负责催单的服务台，不停地推动 Future 往前走。
> - **Waker（取餐呼叫铃）**：事情有进展时按一下铃，叫执行器再来问一次。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。
> - **组合器（combinator）**：一种里面装着别的 Future 的 Future。执行器只问它，它再去问装在里面的那几个（装在里面的，叫子 Future）。这一章的 `Join`、`Select`，还有练习里的 `RetryFuture`，都是组合器。

## 一个简单的 TimerFuture：用后台线程计时

前面几章讲的都是道理。这一章我们从零开始，亲手做出几个真正能用的 Future。做完它们，第 2 章到第 5 章讲的理论就落到实处了。

### TimerFuture：完整的例子

`TimerFuture`（timer 就是“计时器”）是一个“等够时间才算做完”的 Future。你告诉它要等多久，它就等多久。它不交出任何结果，只负责“等”。

> **💡 生活比喻**
> 你在快餐店点了一道“等一会儿才好”的菜。后厨和盯计时器的人是两个人，他们共用一个上锁的柜子。柜子里放着两样东西：一块写着“好了没”的牌子，和一个放呼叫铃的抽屉。
>
> 1. 菜一下单，后厨就派一个人去盯计时器。
> 2. 服务台来催单时，后厨打开柜子看牌子。牌子是“好了”，就直接上菜。
> 3. 牌子还没翻，后厨就把服务台这次带来的呼叫铃放进抽屉（里面要是有旧的，就换掉），然后回答“还没好”。
> 4. 盯计时器的人时间一到，也打开柜子：把牌子翻成“好了”，再看一眼抽屉——里面有铃，就拿出来按响。服务台听到铃，回来再催一次单，这一次就上菜了。
>
> 对应到程序里：这道菜是 `TimerFuture`；共用的柜子是 `Arc` 套着 `Mutex`（`Arc` 的意思是“几个人共用一件东西”，`Mutex` 的意思是“一次只能一个人打开”）；牌子是 `completed`；抽屉是 `waker`；盯计时器的人是后台线程；服务台催单，是执行器调用 `poll()`；回答“还没好”是 `Poll::Pending`，上菜是 `Poll::Ready(())`。

> **📖 名词解释**
> - **`Arc`**：几个人共用一件东西，上面记着“现在有几人在用”，最后一个走的人负责关灯。`Arc::clone` 只是多记一个使用的人，不复制东西本身。
> - **`Mutex`**：一间一次只能进一个人的房间。进去要拿钥匙（加锁），出来把钥匙还回去（解锁）。比喻里的柜子就是它。
> - **锁（lock）**：上面说的“钥匙”。谁拿着钥匙，谁就能打开柜子；别人只能在外面等。
> - **`Option`**：盒子里可能有东西，也可能没有。有，叫 `Some`；没有，叫 `None`。
> - **`()`**：一种“什么结果都不带”的类型。`TimerFuture` 做完只是告诉你一声“时间到了”，不交出任何东西。
> - **阻塞（blocking）**：站在原地干等，什么都不做，直到等的事情发生。

```rust
// ===========================================================================
// 核心概念：TimerFuture 把“做一个 Future 必须有的三样东西”都演示了一遍：
// 1. 状态存储 —— 用 SharedState 记住两件事：时间到了没有（completed），还有呼叫铃（Waker）
// 2. poll() 实现 —— 被问的时候看一眼状态：没好，就留下呼叫铃、回答 Pending；好了，就回答 Ready
// 3. Waker 注册 —— 后台线程时间一到就按铃，通知执行器（executor）再来问一次（重新轮询）
//
// 为什么这样设计：
// - Arc<Mutex<...>>：让主线程和计时线程放心地共用同一份状态，不会同时乱改
// - Waker 放在 Option 里：只留最后一次 poll 存下的那一只铃，要按铃也只按它
// - 线程按铃前先 take() 把铃取出来：同一只铃不会被按两次
//
// ⚠️ 正式项目注意：每造一个 TimerFuture，就要多开一个操作系统（OS）线程——拿来学习可以，
// 正式代码应该用 tokio::time::sleep（它用的是大家共用的计时器轮，一个额外的线程都不开）。
// ===========================================================================

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::thread;
use std::time::{Duration, Instant};

pub struct TimerFuture {
    shared_state: Arc<Mutex<SharedState>>,
    // → Arc：这件东西可以有好几个“主人”一起用（这里是主 Future 和后台线程）
    // → Mutex：一次只让一个人进来（主线程 poll 时进来读，后台线程时间到了进来写）
}

struct SharedState {
    completed: bool,        // → 时间到了没有（到了就是 true）
    waker: Option<Waker>,   // → 存着执行器带来的呼叫铃（Waker），时间到了就拿它来按
}

impl TimerFuture {
    pub fn new(duration: Duration) -> Self {
        let shared_state = Arc::new(Mutex::new(SharedState {
            completed: false,   // → 一开始：时间还没到
            waker: None,        // → 一开始：还没有呼叫铃（等 poll 的时候才存进来）
        }));

        // → 开一个后台线程，让它睡够指定的时间，然后把 completed 改成 true
        let thread_shared_state = Arc::clone(&shared_state);
        //                            ^^^^^^^^^ clone：多记一个“一起用的人”，指的还是同一个 Mutex
        thread::spawn(move || {
            thread::sleep(duration);   // → 这个线程原地睡够这么久（这叫“阻塞”：只有它自己在干等，别人照常干活）
            let mut state = thread_shared_state.lock().unwrap();
            //                              ^^^^ 拿钥匙开柜子（获取锁）。柜子是共用的，照样能改里面的东西
            state.completed = true;    // → 把牌子翻成“时间到了”

            // → 如果抽屉里已经有呼叫铃（说明执行器已经来问过了），就按铃叫执行器
            if let Some(waker) = state.waker.take() {
                //                       ^^^^ take()：把铃取出来，同时把抽屉清空（变回 None），
                //                       这样同一只铃不会被按第二次
                waker.wake(); // → 告诉执行器：“这个 Future 可以再来问一次了”
            }
        });

        TimerFuture { shared_state }
    }
}

impl Future for TimerFuture {
    type Output = ();  // → 这个 Future 不交出任何有意义的结果，它只负责“等够时间”

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        // → 拿钥匙打开柜子（获取锁），看看里面的状态
        let mut state = self.shared_state.lock().unwrap();

        if state.completed {
            // → 时间到了：回答“好了”（Ready）
            Poll::Ready(())
        } else {
            // → 时间还没到：存下呼叫铃，回答“还没好”（Pending）
            // ⚠️ 重要：每一次都要重新存一遍，因为执行器可能在两次 poll 之间
            // 换了一只新的铃（比如任务被挪到了另一个线程上）
            state.waker = Some(cx.waker().clone());
            //                      ^^^^^ 从执行器带来的 Context 里取出现在这只铃
            //                            ^^^^^ clone 是复制一份铃（Waker 里面是 Arc）
            Poll::Pending
            // → 回答 Pending 以后，执行器会把这个 Future 放进“等待队列”，
            // 直到后台线程按铃（waker.wake()），它才被重新放回就绪队列
        }
    }
}

// 用法：
// async fn example() {
//     println!("Starting timer...");
//     TimerFuture::new(Duration::from_secs(2)).await;
//     // → .await 会去调用 poll()：第一次得到的是 Pending（还没好）；
//     // 2 秒后计时线程按铃，执行器再来 poll，这次得到 Ready（好了）
//     println!("Timer done!");
// }
```

牌子和铃，为什么要放进同一个上锁的柜子？因为计时线程和执行器是两个工人，同时在干活。有了锁，一个在柜子里的时候，另一个只能在外面等。这样“翻牌子”和“看牌子”就不会撞车：要么计时线程先改完，`poll()` 一看牌子就知道好了；要么 `poll()` 先看完、存好铃，计时线程一定能按到铃。不会出现“牌子翻好了，铃却没按上，执行器也再没回来”的情况。

### Join：让两个 Future 一起往前走

`Join` 是这一章的第一个组合器。它会同时轮询两个 Future，等两个都做完了，把两个结果一起交出来。平时用的 `tokio::join!` 宏，里面就是这个原理。（宏是“会写代码的代码”：编译之前，它像盖章一样，替你盖出一模一样的一段代码。）

> **💡 生活比喻**
> 你同时点了一份汉堡和一杯可乐，两样都要。你不想分别去两个窗口催，于是收银台给了你一张**总小票**。服务台只问这张总小票“好了吗”；总小票自己会去问它管着的两张小票：
>
> - 汉堡好了，就把汉堡放进取餐区，记一笔“汉堡：已完成”。
> - 可乐还没好，就记一笔“可乐：还在做”。
> - 只要还有一样没好，总小票就回答服务台：“还没好。”
> - 两样都进了取餐区，总小票把它们打包成一袋，一起交给你。
>
> 已经好的那一样，下次就不用再去问了，只问还没好的那一样。打包的时候，两样东西从取餐区被拿走，那两笔记录也就改成了“已取走”。
>
> 对应到程序里：总小票是 `Join`；它管着的两张小票是两个子 Future；“还在做 / 已完成 / 已取走”这三种记录，就是 `MaybeDone` 的三种状态；取餐区里的汉堡，是 `Done` 里存着的结果；最后打包成一袋，是把两个结果配成一个元组交出去。

> **📖 名词解释**
> - **元组（tuple）**：把几个值按顺序配成一组，比如 `(a, b)`。
> - **`Pin` 和 `Unpin`**：`Pin` 把东西钉在原地，不许它搬家。`Unpin` 是一个“可以随便挪动”的标记：带这个标记的类型，钉不钉都无所谓；不带的写成 `!Unpin`，表示“必须钉住”。`async` 块做出来的 Future 就不带这个标记。
> - **`Pin::new()`**：给一个东西套上 `Pin` 包装。它只肯给带 `Unpin` 标记的类型用。
> - **`get_mut()`**：从钉着的 `Pin` 里拿出普通的可写借用。它也只肯给带 `Unpin` 标记的类型用，所以用不着 `unsafe`（拆掉安全护栏：编译器不再替你把关，出了问题自己负责）。
> - **`Box::pin()`**：把东西放到堆（仓库）里，再钉住。这样包出来的东西永远带 `Unpin` 标记，因为仓库里的东西本来就不搬家。
> - **可变引用（`&mut`）**：借来用，而且可以改。
> - **模式匹配（`match`、`if let`）**：看盒子里是哪一种情况，是哪一种就走哪条路。
> - **`mem::replace`**：把一个格子里的东西换出来，同时放一个占位的进去，格子不会空着。
> - **`unreachable!()`**：一句保证：“走不到这里。”真走到了，程序就报错停下，说明代码写错了。

```rust
// ===========================================================================
// 核心概念：Join<A, B> 是一个 Future 组合器——它自己是一个 Future，里面包着
// 两个子 Future。每次 poll() 时，把两个子 Future 各往前推一把，直到两个都做完。
//
// 为什么这样设计：
// 1. 用 MaybeDone 这个“多选一”的盒子，记住每个子 Future 现在的状态（Pending / Done / Taken）
// 2. 手动为 Join 实现 Unpin——因为我们只跟带 Unpin 标记的子 Future 配合，
//    而且不会把“钉住”的保证传给里面的字段（专业叫法：Pin 投影），这样做是安全的
// 3. get_mut() 要有 Unpin 才能用——如果 Self: Unpin，就能从 Pin<&mut Self>
//    里直接、安全地用 get_mut() 拿到 &mut Self（普通的可写借用）
// 4. Taken 这个状态，是为了在 match 里安全地把结果取出来（用 mem::replace，而不是直接 move）
// ===========================================================================

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

/// 让两个 Future 并发地被轮询，两个都做完时，把它们的结果配成一对（元组）交出来
pub struct Join<A, B>
where
    A: Future,
    B: Future,
{
    a: MaybeDone<A>,   // → 记着第一个子 Future“做到哪一步了”
    b: MaybeDone<B>,   // → 记着第二个子 Future“做到哪一步了”
}

/// 记住一个子 Future 的状态：一共三种，只能是其中一种
enum MaybeDone<F: Future> {
    Pending(F),          // → 还没做完：盒子里装着子 Future 本身
    Done(F::Output),     // → 做完了：盒子里装着它的结果
    Taken,               // → 结果已经被取走了（mem::replace 换进来占位的那种状态）
}

// → 手动为 Join 实现 Unpin。因为我们只跟带 Unpin 标记的子 Future 配合，
// 而且不会把“钉住”的保证传给里面的字段（Pin 投影），所以这样做是安全的。
// 有了 Unpin，poll() 里就能放心地用 self.get_mut()。
impl<A: Future + Unpin, B: Future + Unpin> Unpin for Join<A, B> {}

impl<A, B> Join<A, B>
where
    A: Future,
    B: Future,
{
    pub fn new(a: A, b: B) -> Self {
        Join {
            a: MaybeDone::Pending(a), // → 一开始：两个都记成“还没做完”（Pending）
            b: MaybeDone::Pending(b),
        }
    }
}

impl<A, B> Future for Join<A, B>
where
    A: Future + Unpin,
    B: Future + Unpin,
{
    type Output = (A::Output, B::Output);

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        //      ^^^^^^^ 因为 Self: Unpin，可以放心地拿到 &mut Self（可写借用）
        //              用不着 unsafe 的 Pin 投影

        // → 如果 A 还没做完，就问一问 A
        if let MaybeDone::Pending(ref mut fut) = this.a {
            //  ^^^^^^^^^^^^^^^ 模式匹配：只有 A 处在 Pending 状态时，才会进到这个分支
            //                  ref mut fut：借来里面那个子 Future，而且可以改它（可变引用）
            if let Poll::Ready(val) = Pin::new(fut).poll(cx) {
                //  ^^^^^^^^^^^^^^^^^ Pin::new()：给子 Future 套上一层 Pin 包装
                //  注意：这里要求子 Future 带 Unpin 标记，所以 Pin::new() 才是安全的
                this.a = MaybeDone::Done(val);
                // → A 做完了：把状态从 Pending 换成 Done，把结果存好
            }
        }

        // → 如果 B 还没做完，就问一问 B（做法和 A 一模一样）
        if let MaybeDone::Pending(ref mut fut) = this.b {
            if let Poll::Ready(val) = Pin::new(fut).poll(cx) {
                this.b = MaybeDone::Done(val);
                // → B 做完了：换成 Done 状态
            }
        }

        // → 看看两个是不是都做完了
        match (&this.a, &this.b) {
            (MaybeDone::Done(_), MaybeDone::Done(_)) => {
                // → 两个都做完了：把结果安全地取出来
                // 这里用 mem::replace，而不是直接把值 move 走：
                // 因为上面的 match 是“借着看”（&）的，借着看的东西不能直接拿走
                let a_val = match std::mem::replace(&mut this.a, MaybeDone::Taken) {
                    //              ^^^^^^^^^^^^^^^^^ 把 this.a 里的东西换成 Taken（占位），
                    //              同时把原来的值交出来（所有权转到我们手上）
                    MaybeDone::Done(v) => v,   // → 取出 A 的结果
                    _ => unreachable!(),       // → 刚才确认过是 Done，走不到这一行
                };
                let b_val = match std::mem::replace(&mut this.b, MaybeDone::Taken) {
                    MaybeDone::Done(v) => v,   // → 取出 B 的结果
                    _ => unreachable!(),
                };
                Poll::Ready((a_val, b_val))
                // → 把两个结果配成一对（元组），一起交出去
            }
            _ => Poll::Pending, // → 至少有一个还没做完，继续等
        }
    }
}

// 用法（async 块做出来的 Future 是 !Unpin——必须钉住的那一种，
// 所以要先用 Box::pin 包一下，才能满足 Join 对“子 Future 必须带 Unpin 标记”的要求）：
// let (page1, page2) = Join::new(
//     Box::pin(http_get("https://example.com/a")), // → 堆分配（放进仓库）+ 钉住
//     Box::pin(http_get("https://example.com/b")), // → 堆分配（放进仓库）+ 钉住
// ).await;
// → 两个请求在同一个线程上同时、交替地往前做！
```

**为什么要给 `Join` 贴上 `Unpin` 标记？** `poll()` 拿到手的是一个钉着的 `Pin<&mut Self>`。可 `Join` 要改里面的 `a` 和 `b`，需要的是普通的可写借用。`get_mut()` 能换到可写借用，但它只认带 `Unpin` 标记的类型。所以 `Join` 得先给自己贴上这个标记，就是代码里那一行给 `Join` 实现 `Unpin` 的空实现。这样贴安全吗？安全。因为 `Join` 里装的子 Future 都带着标记，挪动了也没关系；而且 `Join` 从头到尾没有对里面的字段许下“你不许搬家”的承诺。

贴上标记以后，`Join` 里面只能装带 `Unpin` 标记的子 Future。因为问它们要用 `Pin::new()`，而 `Pin::new()` 也只认带标记的。`async` 块做出来的 Future 不带标记，所以代码最后的使用示例里，要先用 `Box::pin()` 把它们包一下。

> **关键洞察**：这里说的“并发”，指的是*在同一个线程上交替进行的“协作式多任务”*。
> `Join` 一个线程也不多开——它是在同一个 `poll()` 调用里，把两个 Future 各问一遍。
> 这是协作式并发，不是并行。

> **📖 名词解释**
> - **并发 / 并行**：并发是一个工人在几件事之间来回切换，看起来像同时做；并行是几个工人真正同时干。
> - **协作式多任务**：几件事轮流做，每件事做一小段就主动停下来让开，下一件再接着做。没有人硬抢，全靠各自配合让路。在这里，“做一小段”就是被问一次（一次 `poll()`），直到回答“还没好”为止。

下面这张图把这一章做的四样东西放在了一起。一个方框是一样东西：第一行是名字，第二行是它干什么。图里的箭头是在提醒：这几样东西不是各管各的，它们可以一个装进另一个里再用（这就是“层层嵌套”，本章最后会讲到）。

```mermaid
graph LR
    subgraph "Future 组合器"
        direction TB
        TIMER["TimerFuture<br/>一个 Future：等够时间就按铃（Waker），叫执行器来问"]
        JOIN["Join&lt;A, B&gt;<br/>两个都做完了，才把结果一起交出来"]
        SELECT["Select&lt;A, B&gt;<br/>谁先做完，就交出谁的结果"]
        RETRY["RetryFuture<br/>失败了就自动再做一个子 Future 重试"]
    end

    TIMER --> JOIN
    TIMER --> SELECT
    SELECT --> RETRY

    style TIMER fill:#d4efdf,stroke:#27ae60,color:#000
    style JOIN fill:#e8f4f8,stroke:#2980b9,color:#000
    style SELECT fill:#fef9e7,stroke:#f39c12,color:#000
    style RETRY fill:#fadbd8,stroke:#e74c3c,color:#000
```

### Select：让两个 Future 赛跑，谁先完成用谁

`Select` 是第二个组合器。它让两个 Future 竞速：只要有一个先做完，就把那一个的结果交出来，另一个直接丢弃。

> **💡 生活比喻**
> 你饿了，同时向两家店点了同一款饭：谁家先做好，你就吃谁家的；另一家的单子马上取消，不再等它。
> 你的“总小票”只认一条规矩：哪张小票先说“好了”，就交出哪张的结果。
>
> 对应到程序里：总小票是 `Select`；两张小票是子 Future A 和 B；“谁赢了”用 `Either` 来说明——`Left` 是 A 赢，`Right` 是 B 赢；“取消单子”就是被扔掉（drop）：输的那个 Future，以后再也不会被问。

> **📖 名词解释**
> - **`Either`**：一个“二选一”的盒子，只有 `Left` 和 `Right` 两种情况。
> - **`drop`（扔掉）**：值不再被需要时，被清理掉。第 1 章说过：扔掉一个 Future，就等于取消它。

```rust
// ===========================================================================
// 核心概念：Select<A, B> 让两个子 Future 赛跑，先做完的那个赢。
//
// 为什么这样设计：
// 1. 先问 A，再问 B——谁先回答“好了”，谁就赢
// 2. 返回 Either::Left 或 Either::Right，让调用的人分得清是谁赢了
// 3. 输的那一方的 Future 会被自动扔掉（drop）——在 Select 自己被扔掉的时候
// 4. 这里的 A 和 B 直接存成字段，没有用 MaybeDone，
//    因为我们只需要知道“谁先做完”，用不着记两个各自做到了哪一步
//
// ⚠️ 公平性问题：我们的做法永远是先问 A——要是两个同时好了，永远是 A 赢。
// Tokio 的 select! 宏会随机决定先问谁，用这种办法保证公平。
// ===========================================================================

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

/// 一个“二选一”的盒子，用来说明赛跑结果：Left 表示 A 先做完，Right 表示 B 先做完
pub enum Either<A, B> {
    Left(A),    // → A 赢了
    Right(B),   // → B 赢了
}

/// 把先做完的那个 Future 的结果交出来，另一个不要了
pub struct Select<A, B> {
    a: A,   // → 选手 A（直接存着就行，用不着 MaybeDone）
    b: B,   // → 选手 B（直接存着就行，用不着 MaybeDone）
}

impl<A, B> Select<A, B>
where
    A: Future + Unpin,
    B: Future + Unpin,
{
    pub fn new(a: A, b: B) -> Self {
        Select { a, b }
    }
}

impl<A, B> Future for Select<A, B>
where
    A: Future + Unpin,
    B: Future + Unpin,
{
    type Output = Either<A::Output, B::Output>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        // → 先问 A：要是 A 说“好了”，马上把它的结果交出去，B 不要了
        if let Poll::Ready(val) = Pin::new(&mut self.a).poll(cx) {
            //  ^^^^^^^^^^^^^^^^^ Pin::new() 给子 Future 套上一层 Pin<&mut A> 包装
            return Poll::Ready(Either::Left(val));
            //     ^^^^^^^^^^ 马上返回——B 不会再被问，等 Select 被扔掉（drop）时一起清理掉
        }

        // → A 还没好，再问 B：要是 B 说“好了”，就交出 B 的结果
        if let Poll::Ready(val) = Pin::new(&mut self.b).poll(cx) {
            return Poll::Ready(Either::Right(val));
            //     ^^^^^^^^^^ B 赢了，A 在 Select 被扔掉（drop）时跟着被扔掉
        }

        // → 两个都还没好：留下呼叫铃，回答“还没好”（Pending）
        // 铃不用自己存——两个子 Future 被问的时候，已经把 cx 里的 Waker 登记好了
        Poll::Pending
    }
}

// 超时使用示例：
// match Select::new(http_get(url), TimerFuture::new(timeout)).await {
//     Either::Left(response) => println!("获取到响应: {}", response),
//     Either::Right(()) => println!("请求超时！"),  // TimerFuture 先完成
// }
```

代码最后是一个很实用的用法：让“网络请求”和“计时器”赛跑。请求先回来，就拿到响应；计时器先到点，就当请求超时。一个 `TimerFuture` 加一个 `Select`，就做出了“超时提醒”。

还有一处要留心：我们的 `Select` 永远先问 A，两个同时好的话，永远是 A 赢。Tokio 的 `select!` 宏会随机决定先问谁，这样才公平。

最后一道练习，把这一章学的东西合起来用：做一个会自动重试的 Future。

<details>
<summary><strong>练习：构建 RetryFuture（失败了就自动重试）</strong>（点击展开）</summary>

**挑战**：做一个 `RetryFuture<F, Fut>`。它接收一个闭包 `F: Fn() -> Fut`。你可以把这个闭包当成一个“工厂”：每调用一次，就现做一个新的子 Future。规则是：子 Future 交出 `Err`（失败）时，最多重试 N 次。只要有一次成功（`Ok`），就把结果交出去；重试的次数全用光了还是失败，就把最后一个错误（`Err`）交出去。

*提示：你需要两种状态：“正在尝试”和“次数已经用完了”。*

先自己动手写一写，再展开看答案。

<details>
<summary>参考答案</summary>

```rust
// ===========================================================================
// 核心概念：RetryFuture 是“组合器的组合器”——它自己是一本进度记录册（Future 状态机，
// state machine），里面又装着一个现做现用的子 Future（需要时才做出来，也就是动态创建）。
//
// 设计要点：
// 1. factory: F 是一个“工厂”闭包——每次重试都调用它，现做一个新的子 Future
// 2. current: Option<Pin<Box<Fut>>> —— 把子 Future 放到堆上（仓库里），
//    Pin<Box<T>> 永远带 Unpin 标记，这样就不用要求子 Future 自己带 Unpin 标记
// 3. remaining: usize —— 还剩几次重试机会（第一次尝试不算重试）
// 4. last_error: Option<E> —— 把最近一次的错误存起来，免得后面 move 的时候打架
//
// ⚠️ 注意：current 存的是 Pin<Box<Fut>>，而不是直接存 Fut：
// - 好处：Pin<Box<T>> 永远带 Unpin 标记，所以 RetryFuture 自己也带 Unpin 标记
// - 代价：每重试一次，就要往堆上放一次东西（堆分配，Box::pin）
// ===========================================================================

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

pub struct RetryFuture<F, Fut, T, E>
where
    F: Fn() -> Fut,                          // → “工厂”闭包：调用它，就做出一个新的子 Future
    Fut: Future<Output = Result<T, E>>,       // → 子 Future：它的结果是 Result（成功 Ok 或失败 Err）
{
    factory: F,                               // → 工厂，每次重试时都要调用它
    current: Option<Pin<Box<Fut>>>,           // → 这一刻正在做的那个子 Future
    //              ^^^^^^^^^^^^^^^ Pin<Box<Fut>> 永远带 Unpin 标记（放在堆上的东西不会搬家）
    remaining: usize,                         // → 还剩几次重试机会
    last_error: Option<E>,                    // → 存着最近一次的错误（最后一次失败时，要把它交出去）
}

impl<F, Fut, T, E> RetryFuture<F, Fut, T, E>
where
    F: Fn() -> Fut,
    Fut: Future<Output = Result<T, E>>,
{
    pub fn new(max_attempts: usize, factory: F) -> Self {
        let current = Some(Box::pin((factory)()));
        //               ^^^^^^^^ 堆分配（放进仓库）+ 钉住：处理的是第一个子 Future
        //                        (factory)() 调用闭包，做出一个 Future
        RetryFuture {
            factory,
            current,
            remaining: max_attempts.saturating_sub(1), // → 第一次已经做了，所以还剩 N-1 次
            //                        ^^^^^^^^^^^^^ “饱和减法”：最多减到 0 为止，0 减 1 只得 0，不会 panic
            last_error: None,    // → 一开始：还没有错误
        }
    }
}

impl<F, Fut, T, E> Future for RetryFuture<F, Fut, T, E>
where
    F: Fn() -> Fut + Unpin,                // → F 要带 Unpin 标记（因为 RetryFuture 自己要带）
    Fut: Future<Output = Result<T, E>>,     // → 不要求 Fut 带 Unpin 标记！因为用了 Pin<Box<Fut>>
    E: Unpin,                               // → E 要带 Unpin 标记（它存在结构体里）
{
    type Output = Result<T, E>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        // → Pin<Box<Fut>> 永远带 Unpin 标记，再加上 F 和 E 也带，
        // 整个 RetryFuture 就带 Unpin 标记，可以放心地用 get_mut()
        loop {
            if let Some(ref mut fut) = self.current {
                //  ^^^^^^^^^^^^^^^^^ 如果此刻有一个正在做的子 Future
                //  ref mut fut: &mut Pin<Box<Fut>>，借来堆上那个子 Future，而且可以改它
                match fut.as_mut().poll(cx) {
                    //    ^^^^^^^ as_mut() 把 Pin<Box<Fut>> 变成 Pin<&mut Fut>
                    Poll::Ready(Ok(val)) => return Poll::Ready(Ok(val)),
                    //   → 成功！直接把 Ok 结果交出去，不再重试

                    Poll::Ready(Err(e)) => {
                        // → 失败了：先把错误存起来，再看还有没有重试机会
                        self.last_error = Some(e);
                        if self.remaining > 0 {
                            self.remaining -= 1;       // → 机会用掉一次
                            self.current = Some(Box::pin((self.factory)()));
                            //               ^^^^^^^^^ 调用工厂，做出新的子 Future，
                            //                         并且马上堆分配（放进仓库）+ 钉住
                            // → 接着循环，立刻去问这个新做的 Future
                            // （同一次 poll() 里能走多远走多远，省得来回折腾）
                        } else {
                            // → 机会全用完了：把最后一次的错误交出去
                            return Poll::Ready(Err(self.last_error.take().unwrap()));
                            //                        ^^^^^^^^^^ take() 取出错误，并把这一格清空（变回 None）
                            //                        因为我们要把它交给 Poll::Ready（所有权要转出去）
                        }
                    }
                    Poll::Pending => return Poll::Pending,
                    // → 子 Future 还没好：照原样回答“还没好”，等着有人按铃（Waker 唤醒）
                }
            } else {
                // → current 是空的（None），却还在被问：不正常的状态
                return Poll::Ready(Err(self.last_error.take().unwrap()));
            }
        }
    }
}

// 用法：
// let result = RetryFuture::new(3, || async {
//     //                           ^^ “工厂”闭包：每次重试都要调用它
//     http_get("https://flaky-server.com/api").await
// }).await;
// → 最多尝试 3 次（第 1 次 + 再重试 2 次）
```

**关键要点**：重试用的 Future 本身就是一个状态机（进度记录册）：它记着“现在这一次尝试”，失败了就现做一个新的子 Future。把子 Future 包在 `Pin<Box<Fut>>` 里，就不用再要求子 Future 带 `Unpin` 标记了（不用 `Fut: Unpin`）——因为 `Pin<Box<T>>` 永远带 `Unpin` 标记。所以这个结构体既能装任何一种 Future，用起来又不麻烦。这就是组合器的组合方式：Future 一层套一层，一直套到底。

> **📖 名词解释**
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。
> - **`Result`**：一次操作的成功或失败：成功叫 `Ok`，失败叫 `Err`。
> - **`usize`**：一种用来数个数的整数类型，不会是负数。
> - **堆分配（heap allocation）**：往堆里放东西。堆是仓库，空间大，但要登记，找起来慢一点。
> - **`saturating_sub`**：“最多减到 0”的减法：0 减 1 只得 0，不会出错。
> - **`take()`**：把 `Option` 盒子里的东西拿出来，同时把盒子清空（变回 `None`）。
> - **`unwrap()`**：打开盒子，拿出里面的东西；盒子要是空的，程序就报错停下。

> **💡 生活比喻**
> 打电话没人接。你不会对着同一通已经挂断的电话一直喊，而是挂了重拨。一个子 Future 也是这样：做完一次（不管成功还是失败）就结束了，不能倒回去再做一遍。所以每重试一次，都要让“工厂”现做一个新的。
>
> 对应到程序里：重拨是调用“工厂”闭包；“还能拨几次”是 `remaining`；“上一次为什么失败”的小纸条是 `last_error`。
>
> 子 Future 为什么要先用 `Box::pin()` 装进一个带提手的收纳盒，再存进结构体？这个盒子放在仓库（堆）里：你手里拿的是提手，递给谁、挪到哪里都行；盒子里的东西一直待在仓库的原位，不会动。既然里面的东西反正不会动，这个盒子就带着“可以随便挪”的标记（`Unpin`）。代价是：每重试一次，都要往仓库里新放一个盒子，也就是多一次堆分配。

</details>
</details>

> **关键要点 -- 手工构建 Future**
> - 做一个 Future 要有三样东西：存状态的地方、`poll()` 的写法、留下 Waker（登记呼叫铃）
> - `Join` 同时轮询两个子 Future，两个都做完才结束；`Select` 只交出率先完成的那一个的结果
> - 组合器本身就是“装着别的 Future 的 Future”——一层套一层，一直套到最底下
> - 手工构建 Future 能让你懂得更深，但正式项目里应该用 `tokio::join!` / `select!` 这些经过验证的宏

> **另请参阅：** [第 2 章 -- Future trait](ch02-the-future-trait.md) 了解 trait（能力清单）的定义，[第 8 章 -- Tokio 深入探讨](ch08-tokio-deep-dive.md) 了解正式项目里可以用的替代方案

***
