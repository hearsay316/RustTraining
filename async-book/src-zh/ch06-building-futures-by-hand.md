# 6. 手工构建 Future 🟡

> **你将学到什么：**
> - 亲手做一个 `TimerFuture`：让一个后台线程帮它计时，时间一到就把执行器叫回来
> - 亲手做一个 `Join` 组合器（combinator）：让两个 Future 同时往前走，两个都做完才算完
> - 亲手做一个 `Select` 组合器：让两个 Future 竞速（赛跑），谁先做完就要谁的结果
> - 组合器是怎样一层套一层的——Future 里面再装 Future

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **Future（取餐小票）**：代表“一件将来才会有结果的事”。
> - **poll（轮询）**：催单，问一句“好了吗？”
> - **执行器（executor）**：负责催单的服务台，不停地推动异步任务往前走。
> - **运行时（runtime）**：执行器加上它手下的线程、定时器、I/O 帮手合在一起，就是运行时。平时说的 tokio 是一个运行时。
> - **Waker（取餐呼叫铃）**：事情有进展时按一下铃，叫执行器再来问一次。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。
> - **组合器（combinator）**：一种里面装着别的 Future 的 Future。执行器只问它，它再去问装在里面的那几个（装在里面的，叫子 Future）。
> - **`TimerFuture`**：这一章要亲手做的第一个 Future，等够你指定的时间才算做完。
> - **`Join`、`Select`**：这一章要亲手做的两个组合器。`Join` 等两个子 Future 都做完，把两个结果一起交出来；`Select` 让两个子 Future 赛跑，只要先做完的那一个的结果。练习里的 `RetryFuture` 也是组合器。
> - **`MaybeDone`、`Either`**：两个“多选一”的盒子。`MaybeDone` 记着一个子 Future 做到哪一步了，`Either` 记着赛跑是谁赢了。

## 一个简单的 TimerFuture：用后台线程计时

前面几章讲的都是道理。这一章我们从零开始，亲手做出几个真正能用的 Future。做完它们，第 2 章到第 5 章讲的理论就落到实处了。

### TimerFuture：完整的例子

`TimerFuture`（timer 就是“计时器”）是一个“等够时间才算做完”的 Future。你告诉它要等多久，它就等多久。它不交出任何结果，只负责“等”。

先打个比方。

> **💡 生活比喻**
> 你在快餐店点了一道“等一会儿才好”的菜。后厨和盯计时器的人是两个人，他们共用一个上锁的柜子。柜子里放着两样东西：一块写着“好了没”的牌子，和一个放呼叫铃的抽屉。
>
> 1. 菜一下单，后厨就派一个人去盯计时器。
> 2. 服务台来催单时，后厨打开柜子看牌子。牌子是“好了”，就直接上菜。
> 3. 牌子还没翻，后厨就把服务台这次带来的呼叫铃放进抽屉（里面要是有旧的，就换掉），然后回答“还没好”。
> 4. 盯计时器的人时间一到，也打开柜子：把牌子翻成“好了”，再看一眼抽屉——里面有铃，就拿出来按响。服务台听到铃，回来再催一次单，这一次就上菜了。
>
> 柜子为什么要上锁？因为后厨和盯计时器的人是两个人，同时在干活。有了锁，一个在柜子里的时候，另一个只能在外面等。这样“翻牌子”和“看牌子”就不会撞车：要么盯计时器的人先翻完牌子，后厨一看就知道好了；要么后厨先看完牌子、存好铃，盯计时器的人一定能按到铃。不会出现“牌子翻好了，铃却没按上，服务台也再没回来”的情况。
>
> 对应到程序里：
> - **这道菜**：`TimerFuture`。
> - **共用的柜子**：`Arc` 套着 `Mutex`。
> - **牌子**：`completed`。
> - **抽屉**：`waker`。
> - **盯计时器的人**：后台线程。
> - **服务台催单**：执行器调用 `poll()`。
> - **回答“还没好”**：`Poll::Pending`。
> - **上菜**：`Poll::Ready(())`。

> **📖 名词解释**
> - **`Arc`**：几个人共用一件东西，上面记着“现在有几人在用”，最后一个走的人负责关灯。`Arc::clone` 只是多记一个使用的人，不复制东西本身。
> - **`Mutex`**：一间一次只能进一个人的房间。进去要拿钥匙（钥匙叫锁，lock；拿钥匙叫加锁），出来把钥匙还回去（解锁）。比喻里的柜子就是它。
> - **`Option`**：盒子里可能有东西，也可能没有。有，叫 `Some`；没有，叫 `None`。
> - **`()`**：一种“什么结果都不带”的类型。`TimerFuture` 做完只是告诉你一声“时间到了”。

```rust
// TimerFuture 演示了做一个 Future 必须有的三样东西：
// 1. 状态：SharedState 里记着“时间到了没有”（completed）和呼叫铃（Waker）
// 2. poll()：被问的时候看一眼状态——没好，留下呼叫铃、回答 Pending；好了，回答 Ready
// 3. 登记 Waker：把呼叫铃存下来，后台线程时间一到就按铃，通知执行器再来问一次

use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::thread;
use std::time::{Duration, Instant};

pub struct TimerFuture {
    shared_state: Arc<Mutex<SharedState>>,
    // → 共用的上锁柜子：执行器和后台线程都打得开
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
        thread::spawn(move || {
            thread::sleep(duration);   // → 这个线程原地睡够这么久（这叫“阻塞”：只有它自己在干等，别人照常干活）
            let mut state = thread_shared_state.lock().unwrap();
            //                              ^^^^ 拿钥匙开柜子（获取锁）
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
    type Output = ();  // → 不交出任何结果，只负责“等够时间”

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        // → 拿钥匙打开柜子（获取锁），看看里面的状态
        let mut state = self.shared_state.lock().unwrap();

        if state.completed {
            // → 时间到了：回答“好了”（Ready）
            Poll::Ready(())
        } else {
            // → 时间还没到：存下呼叫铃，回答“还没好”（Pending）
            // ⚠️ 重要：每一次都要重新存一遍，因为执行器可能在两次 poll 之间换了一只新的铃
            state.waker = Some(cx.waker().clone());
            //                      ^^^^^ 从执行器递来的 Context（联系卡）里取出现在这只铃
            //                            ^^^^^ clone 是复制一份铃
            Poll::Pending
            // → 回答 Pending 以后，执行器会先去忙别的，
            // 直到后台线程按铃（waker.wake()），才回来再问一次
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
//
// ⚠️ 每造一个 TimerFuture，就要多开一个操作系统（OS）线程。拿来学习可以；
// 正式项目请用 tokio::time::sleep：它靠一个大家共用的计时器轮干活，一个额外的线程都不开。
```

这段代码做了两件事：`new` 造好共用的柜子，派一个后台线程去计时；`poll` 看牌子——翻成“好了”就回答 `Poll::Ready(())`，没翻就把执行器这次带来的呼叫铃存进抽屉，回答 `Poll::Pending`。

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
> 对应到程序里：
> - **总小票**：`Join`。
> - **它管着的两张小票**：两个子 Future。
> - **“还在做 / 已完成 / 已取走”三种记录**：`MaybeDone` 的三种状态。
> - **取餐区里的汉堡**：`Done` 里存着的结果。
> - **最后打包成一袋**：把两个结果配成一个元组交出去。

> **📖 名词解释**
> - **元组（tuple）**：把几个值按顺序配成一组，比如 `(a, b)`。
> - **`Pin` 和 `Unpin`**：`Pin` 把东西钉在原地，不许它搬家。`Unpin` 是一张“随便搬，没事”的标签：贴了这张标签的类型，钉不钉都无所谓；没有这张标签的写成 `!Unpin`，必须钉住。`async` 块做出来的 Future 就没有这张标签。
> - **`Pin::new()`**：给一个东西套上 `Pin` 包装。它只认贴了 `Unpin` 标签的类型。
> - **`get_mut()`**：从钉着的 `Pin` 里拿出普通的可写借用。它也只认贴了 `Unpin` 标签的类型，所以用不着 `unsafe`（拆掉安全护栏：编译器不再替你把关，出了问题自己负责）。
> - **`Box::pin()`**：把东西放到堆（仓库）里，再钉住。这样包出来的东西永远带着 `Unpin` 标签：你搬动的只是提手，仓库里的东西留在原地。

```rust
// Join<A, B> 是一个组合器：它自己是一个 Future，里面装着两个子 Future。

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
    Taken,               // → 结果已经被取走了
}

// → 手动给 Join 实现 Unpin：给 Join 贴上“随便搬，没事”的标签。有了标签，poll() 里才能用 self.get_mut()。
//   标签得自己贴：MaybeDone<F> 里存着 F::Output，就算 F 带标签，编译器也证明不了它带标签。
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

        // → 如果 A 还没做完，就问一问 A
        if let MaybeDone::Pending(ref mut fut) = this.a {
            //  ^^^^^^^^^^^^^^^ 模式匹配：只有 A 处在 Pending 状态时，才会进到这个分支
            //                  ref mut fut：借来里面那个子 Future，而且可以改它（可变引用）
            if let Poll::Ready(val) = Pin::new(fut).poll(cx) {
                //  ^^^^^^^^^^^^^^^^^ Pin::new()：给子 Future 套上一层 Pin 包装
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
                    _ => unreachable!(),       // → 刚才确认过是 Done，走不到这一行；真走到，程序报错停下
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

// 用法（async 块做出来的 Future 没有标签，是 !Unpin，所以要先用 Box::pin 包一下）：
// let (page1, page2) = Join::new(
//     Box::pin(http_get("https://example.com/a")), // → 堆分配（放进仓库）+ 钉住
//     Box::pin(http_get("https://example.com/b")),
// ).await;
// → 两个请求在同一个线程上同时、交替地往前做！
```

代码从上到下分五步：

1. **结构体**：`Join` 有两个字段 `a` 和 `b`，各装一个 `MaybeDone`。
2. **枚举**：`MaybeDone` 记着一个子 Future 做到哪一步了，有 `Pending`、`Done`、`Taken` 三种状态。
3. **手动实现 `Unpin`**：给 `Join` 贴上标签。
4. **`new`**：把两个子 Future 都记成 `Pending`。
5. **实现 `Future`**：`poll()` 只问还没做完的子 Future；两个都做完了，把结果配成元组交出去。

**为什么要给 `Join` 贴上标签？** 第 5 步的 `poll()` 拿到手的是一个钉着的 `Pin<&mut Self>`，可 `Join` 要改里面的 `a` 和 `b`，需要普通的可写借用。`get_mut()` 能换到可写借用，但它只认贴了标签的类型，所以第 3 步要先给 `Join` 贴上标签——这件事编译器不会替我们做，原因写在那行代码的注释里。手动贴安全吗？安全。`Join` 里装的子 Future 都带着标签，挪动了也没关系；而且它从不把“钉住”的承诺传给里面的字段（这个动作的专业叫法是 Pin 投影）。

还有一条：只有装的是带标签的子 Future，`Join` 才能当 Future 用（`impl Future` 那一段写着这个条件），因为问它们用的 `Pin::new()` 只认带标签的类型。`async` 块做出来的 Future 没有标签，所以代码最后的用法里，要先用 `Box::pin()` 把两个请求包一下。

> **📖 名词解释**
> - **并发 / 并行**：并发是一个工人在几件事之间来回切换，看起来像同时做；并行是几个工人真正同时干。
> - **协作式并发**：几件事轮流做，每件事做一小段就主动停下来让开，下一件再接着做。没有人硬抢，全靠各自配合让路。在这里，“做一小段”就是被问一次（一次 `poll()`），直到回答“还没好”为止。

> **关键洞察**：这里说的“并发”，指的是*在同一个线程上交替着做*。
> `Join` 一个线程也不多开——它是在同一个 `poll()` 调用里，把两个 Future 各问一遍。
> 这是协作式并发，不是并行。

下面这张图把这一章做的四样东西放在了一起。箭头是在提醒：它们可以一个装进另一个里再用（这就是“一层套一层”，本章最后会讲到）。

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

`Select` 是第二个组合器。它让两个 Future 赛跑：只要有一个先做完，就把那一个的结果交出来，另一个直接丢弃。

> **💡 生活比喻**
> 你饿了，同时向两家店点了同一款饭：谁家先做好，你就吃谁家的；另一家的单子马上取消，不再等它。
> 你的“总小票”只认一条规矩：哪张小票先说“好了”，就交出哪张的结果。
>
> 对应到程序里：
> - **总小票**：`Select`。
> - **两张小票**：子 Future A 和 B。
> - **“谁赢了”**：用 `Either` 来说明，`Left` 是 A 赢，`Right` 是 B 赢。
> - **“取消单子”**：被扔掉（drop）。输的那个 Future，以后再也不会被问。

> **📖 名词解释**
> - **`Either`**：一个“二选一”的盒子，只有 `Left` 和 `Right` 两种情况。
> - **`drop`（扔掉）**：值不再被需要时，被清理掉。第 1 章说过：扔掉一个 Future，就等于取消它。

```rust
// Select<A, B> 让两个子 Future 赛跑：谁先做完，就把谁的结果交出来，另一个被扔掉。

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
    a: A,   // → 选手 A
    b: B,   // → 选手 B
}

impl<A, B> Select<A, B> {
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
            //  ^^^^^^^^^^^^^^^^^ Pin::new()：给 A 套上一层 Pin 包装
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

这段代码做了什么：`poll` 先问 A，再问 B，谁先说“好了”就把谁的结果交出去；两个都没好，就回答 `Poll::Pending`。

为什么这样写：A 和 B 直接存成两个字段，不像 `Join` 那样用 `MaybeDone`，因为我们只需要知道“谁先做完”，用不着记两个各自做到了哪一步。还有，`new` 本身什么条件都不要求；“A、B 必须带 `Unpin` 标签”这个条件写在 `impl Future` 那一段，因为 `poll` 要用 `Pin::new()` 去问它们，而 `Pin::new()` 只认带标签的类型。

> **公平性提醒**：我们的 `Select` 永远先问 A——两个同时好了，永远是 A 赢。Tokio 的 `select!` 宏会随机决定先问谁，为的是公平。

代码最后是一个很实用的用法：让“网络请求”和“计时器”赛跑。请求先回来，就拿到响应；计时器先到点，就当请求超时。一个 `TimerFuture` 加一个 `Select`，就做出了“超时提醒”。

最后一道练习，把这一章学的东西合起来用：做一个会自动重试的 Future。

<details>
<summary><strong>🏋️ 练习：构建 RetryFuture（失败了就自动重试）</strong>（点击展开）</summary>

**挑战**：做一个 `RetryFuture<F, Fut>`。它接收一个闭包 `F: Fn() -> Fut`（闭包：一个可以存起来、以后再调用的小函数）。把这个闭包当成一个“工厂”：每调用一次，就现做一个新的子 Future。规则是：子 Future 交出 `Err`（失败）时，最多重试 N 次。只要有一次交出 `Ok`（成功），就把结果交出去；重试的次数全用光了还是失败，就把最后一个错误（`Err`）交出去。

*提示：你需要两种状态：“正在尝试”和“次数已经用完了”。*

先自己动手写一写，再展开看答案。

<details>
<summary>🔑 参考答案</summary>

> **💡 生活比喻**
> 打电话没人接。你不会对着同一通已经挂断的电话一直喊，而是挂了重拨。一个子 Future 也是这样：做完一次（不管成功还是失败）就结束了，不能倒回去再做一遍。所以每重试一次，都要让“工厂”现做一个新的。
>
> 子 Future 为什么要先用 `Box::pin()` 装进一个带提手的收纳盒，再存进结构体？因为这样不管里面装的是哪一种 Future，盒子都带着“随便搬，没事”的标签（`Unpin`）。代价是：每重试一次，都要往仓库（堆）里新放一个盒子，也就是多一次堆分配。
>
> 对应到程序里：
> - **重拨**：调用“工厂”闭包。
> - **“还能拨几次”**：`remaining`。
> - **记着“上一次为什么失败”的小纸条**：`last_error`。
> - **带提手的收纳盒**：用 `Box::pin()` 包好的子 Future。

> **📖 名词解释**
> - **`usize`**：一种用来数个数的整数类型，不会是负数。
> - **堆分配（heap allocation）**：往堆里放东西。堆是仓库，空间大，但要登记，找起来慢一点。
> - **`take()`**：把 `Option` 盒子里的东西拿出来，同时把盒子清空（变回 `None`）。
> - **`unwrap()`**：打开盒子，拿出里面的东西；盒子要是空的，程序就报错停下。

```rust
// RetryFuture 自己是一个 Future（一本进度记录册），里面又装着一个子 Future。

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

pub struct RetryFuture<F, Fut, T, E>
where
    F: Fn() -> Fut,                          // → “工厂”闭包：调用它，就做出一个新的子 Future
    Fut: Future<Output = Result<T, E>>,       // → 子 Future：它的结果是 Result（成功 Ok 或失败 Err）
{
    factory: F,                               // → 工厂
    current: Option<Pin<Box<Fut>>>,           // → 这一刻正在做的那个子 Future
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
        //               ^^^^^^^^ 调用工厂做出第一个子 Future，再放进仓库（堆分配）并钉住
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
    F: Fn() -> Fut + Unpin,                // → F 要带 Unpin 标签（因为 RetryFuture 自己要带）
    Fut: Future<Output = Result<T, E>>,     // → 不要求 Fut 带 Unpin 标签！因为用了 Pin<Box<Fut>>
    E: Unpin,                               // → E 要带 Unpin 标签（它存在结构体里）
{
    type Output = Result<T, E>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        // → Pin<Box<Fut>> 永远带着 Unpin 标签，再加上 F 和 E 也带，
        // 整个 RetryFuture 就带着 Unpin 标签，可以放心地用 get_mut()，用不着 unsafe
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
                            //               ^^^^^^^^^ 调用工厂做出新的子 Future，放进仓库（堆分配）并钉住
                            // → 接着循环，立刻去问这个新做的 Future
                            // （同一次 poll() 里能走多远走多远，省得来回折腾）
                        } else {
                            // → 机会全用完了：把最后一次的错误交出去
                            return Poll::Ready(Err(self.last_error.take().unwrap()));
                            //                        ^^^^^^^^^^ take() 取出错误，好把它交给 Poll::Ready（所有权要转出去）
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
//     //                           ^^ “工厂”闭包
//     http_get("https://flaky-server.com/api").await
// }).await;
// → 最多尝试 3 次（第 1 次 + 再重试 2 次）
```

这段代码做了什么：`new` 先调用一次“工厂”，做出第一个子 Future，并把剩余的重试机会记成“最多尝试次数减 1”。`poll` 每次只问当前这个子 Future，再按它的回答走：成功就把 `Ok` 交出去，失败而且还有机会就现做一个新的接着问，机会用光就交出最后一个错误，还没好就回答 `Poll::Pending`。

**关键要点**：重试用的 Future 本身就是一个状态机（进度记录册）：它记着“现在这一次尝试”，失败了就现做一个新的子 Future。把子 Future 包在 `Pin<Box<Fut>>` 里，就不用再要求子 Future 带 `Unpin` 标签了（不用 `Fut: Unpin`）——因为 `Pin<Box<T>>` 永远带着 `Unpin` 标签。所以这个结构体既能装任何一种 Future，用起来又不麻烦。这就是组合器的组合方式：Future 一层套一层，一直套到底。

</details>
</details>

> **关键要点：手工构建 Future**
> - 做一个 Future 要有三样东西：存状态的地方、`poll()` 的写法、留下 Waker（登记呼叫铃）
> - `Join` 同时轮询两个子 Future，两个都做完才结束；`Select` 只交出率先完成的那一个的结果
> - 组合器本身就是“装着别的 Future 的 Future”——一层套一层，一直套到最底下
> - 手工构建 Future 能让你懂得更深，但正式项目里应该用 `tokio::join!` / `select!`

> **另请参阅：** [第 2 章 — Future trait 是什么](ch02-the-future-trait.md) 了解 trait（能力清单）的定义，[第 8 章 — Tokio 深入探究](ch08-tokio-deep-dive.md) 了解正式项目里可以用的替代方案

***
