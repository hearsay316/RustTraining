# 12. 常见陷阱

> **你将学到什么：**
> - 异步（async）Rust 里最常见的 9 个错误，以及每一个该怎么修
> - 为什么“阻塞执行器（executor）”是头号错误，以及怎么用 `spawn_blocking` 修好它
> - 取消风险：Future 正等着结果的时候被扔掉了，会发生什么
> - 调试（查出程序哪里不对劲）：`tokio-console`、`tracing`、`#[instrument]`
> - 测试：用 `#[tokio::test]` 写测试，用 `time::pause()` 让时间暂停，用 trait（能力清单）做“替身”来代替真东西

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **异步（async）**：发起一件事之后，不站在原地干等，等它有结果了再回来处理。
> - **Future**：取餐小票，一张代表“将来才会有结果的事”的票。
> - **执行器（executor）**：负责催单的服务台，不停地推动异步任务往前走。
> - **poll（轮询）**：催单，问 Future 一句“好了吗？”。
> - **`.await`**：写在代码里的“在这儿等结果”。等的时候，这个任务先停下，把线程让给别的任务。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。执行器催单的活，就是交给线程去做的。
> - **任务（task）**：交给执行器去推进的一件异步工作。
> - **阻塞（blocking）**：站在原地干等，事情有了结果才肯往下走。

## 头号错误：阻塞执行器

异步 Rust 里的头号错误是：在执行器的线程上跑阻塞的代码。后果是别的任务全部**饥饿**——一直轮不到自己，只能干等。

先打个比方。

> **💡 生活比喻**
> 快餐店的服务员（线程）手里攥着一叠取餐小票（Future）。他的本职是挨个催单（poll）：“这份好了吗？”没好就换下一张，一张也不耽误。
>
> 可是这一回，他没去催单，而是自己跑进后厨，站在锅边死等一锅要炖很久的汤（阻塞代码）。他一动不动，手里其他的小票就没人催了——那些顾客只能一直饿着（**饥饿**）。
>
> 正确的做法：把“炖汤”这张单子挂到另一个专管慢活的窗口（**阻塞线程池**），服务员转身接着催别的单；汤炖好了，窗口会把他叫回来。
>
> 对应到程序里：服务员是执行器的线程；炖汤是读文件这类阻塞操作；把单子挂到别的窗口，就是 `spawn_blocking`。

```rust
// ============================================================================
// 重点：执行器靠“催单”（轮询，poll）让任务往前走，催单的活是交给线程去做的。
// 要是某一次催单里，Future 干的是一件“站在原地干等”的事（阻塞式系统调用，
// 比如用普通办法读文件），操作系统就会让这个线程停下来不动，
// 执行器没法再在这个线程上催别的任务——排在它身上的任务全都干等着（饥饿）。
//
// 解决办法有两种：
//   1. spawn_blocking：把阻塞的活交给另一队专门干这种活的工人（阻塞线程池），
//      负责催单的线程不受影响
//   2. 换用异步版的函数：比如 tokio::fs 里的读文件函数，它里面就是靠
//      spawn_blocking 实现的
// ============================================================================

// ❌ 错误写法：把执行器的整个线程卡住
// std::fs::read_to_string 是同步阻塞的：没读完绝不放手。读文件的这段时间，
// 这个线程完全干不了别的事
async fn bad_handler() -> String {
    let data = std::fs::read_to_string("big_file.txt").unwrap(); // 会阻塞！
    process(&data)
}

// ✅ 正确写法：把阻塞的活交给一队专用工人
// spawn_blocking 会在另一队工人（阻塞线程池）上运行括号里的闭包，
// 负责催单的线程马上被放开，回去催别的任务
async fn good_handler() -> String {
    let data = tokio::task::spawn_blocking(|| {
        // 这个闭包在阻塞线程池上运行，不占用负责催单的工人
        std::fs::read_to_string("big_file.txt").unwrap()
    })
    .await       // → 等阻塞线程池把结果送回来；等的时候，催单的线程可以去催别的任务
    .unwrap();   // → 把结果拆开：要么是出错通知 JoinError（任务 panic 了），要么拿出 Ok 盒子里的值
    process(&data)
}

// ✅ 这样也对：直接用 tokio 的异步版文件读写函数
// tokio::fs::read_to_string 里面其实就是包了一层 spawn_blocking，
// 意思一样，写起来更省事
async fn also_good_handler() -> String {
    let data = tokio::fs::read_to_string("big_file.txt").await.unwrap();
    process(&data)
}
```

```mermaid
graph TB
    subgraph "❌ 执行器上的阻塞调用"
        T1_BAD["线程 1：std::fs::read()<br/>🔴 阻塞 500ms"]
        T2_BAD["线程 2：处理请求<br/>🟢 一个人在干活"]
        TASKS_BAD["100 个 Pending（还没好）的任务<br/>⏳ 饥饿"]
        T1_BAD -->|"无法 poll"| TASKS_BAD
    end

    subgraph "✅ spawn_blocking"
        T1_GOOD["线程 1：轮询 Future<br/>🟢 可用"]
        T2_GOOD["线程 2：轮询 Future<br/>🟢 可用"]
        BT["阻塞线程池：<br/>std::fs::read()<br/>🔵 单独的一队线程"]
        TASKS_GOOD["100 个任务<br/>✅ 都在推进"]
        T1_GOOD -->|"轮询"| TASKS_GOOD
        T2_GOOD -->|"轮询"| TASKS_GOOD
    end
```

对照上面的图：左边，线程 1 被读文件卡住了，没法催单，排在它身上的 100 个任务全在干等；右边，读文件交给了阻塞线程池，两个线程都能接着催单，100 个任务都在往前走。

> **📖 名词解释**
> - **饥饿（starvation）**：一直轮不到自己，只能干等。
> - **系统调用（system call）**：请操作系统（管着整台电脑的大管家）帮忙做事，比如读文件。“阻塞式”的系统调用，就是事情没办完绝不回来。
> - **I/O**：读写文件、收发网络数据这类和外面打交道的事。**同步 I/O** 是站在原地等它做完；**异步 I/O** 是先去干别的，做完了再回来。
> - **线程池 / 阻塞线程池**：一队随时待命的工人（线程）。阻塞线程池是 Tokio 专门留出来的一队，专门放那些会阻塞的活。
> - **闭包**：一个可以存起来、以后再调用的小函数。代码里 `|| { ... }` 这种写法就是闭包。
> - **`tokio::fs`**：Tokio 提供的异步版文件读写工具。
> - **`JoinError`**：等一个后台任务时拿到的“出错通知”，比如那个任务 panic 了（程序遇到处理不了的错误，停下正在做的事并报错）。

### 两种“睡一会儿”：`std::thread::sleep` 与 `tokio::time::sleep`

“睡 5 秒”看起来没什么害处，可两种睡法的结果完全不同。

> **💡 生活比喻**
> 一个工人想歇 5 秒钟。**办法一**：往地上一躺，睡死过去——这 5 秒里，他手上的活全停了。**办法二**：定一个 5 秒后响的闹钟，然后接着干别的活；闹钟一响，再回来做原来那件事。
>
> 对应到程序里：工人是线程；办法一是 `std::thread::sleep`；办法二是 `tokio::time::sleep`，闹钟就是运行时的**定时器**。

```rust
// ============================================================================
// 重点：都叫 sleep（睡一会儿），里面的做法不同，结果就大不一样。
//   - std::thread::sleep：让整个工人（线程）停下来睡觉。工人睡了，
//     就没法催别的单（poll）了
//   - tokio::time::sleep：交回来的是一张 Future。.await 它的时候，它先向
//     执行器登记一个定时器，然后马上把线程让出去，执行器就能接着催别的任务
// ============================================================================

// ❌ 错误写法：负责催单的线程被卡住 5 秒
// 这 5 秒里，它没法催任何别的 Future，排在它身上的任务全都停着
async fn bad_delay() {
    std::thread::sleep(Duration::from_secs(5)); // 这个线程没法去催任何别的东西！
}

// ✅ 正确写法：把线程让出去，别的任务照常运行
// tokio::time::sleep 登记好定时器以后，马上回答“还没好”（Pending），执行器就能先去安排别的任务
// 5 秒后定时器响了，执行器再来催这张 Future，从 .await 后面接着往下做
async fn good_delay() {
    tokio::time::sleep(Duration::from_secs(5)).await; // 不会阻塞！
}
```

> **📖 名词解释**
> - **定时器（timer）**：运行时手里的闹钟。到点了，它就提醒执行器：该再去催一下这张小票了。
> - **让出**：这个任务先停下，把线程让给别的任务用。
> - **`Pending`**：Future 被催单时的回答之一，意思是“还没好”。另一个回答是 `Ready`，意思是“好了”。
> - **`std`**：Rust 的标准库，也就是 Rust 自带的基础工具箱。

这两个函数的名字，只差前面那一小截路径。写的时候要看清楚，自己用的是哪一个。

### 拿着锁守卫（`MutexGuard`）跨过 `.await`

先打个比方。

> **💡 生活比喻**
> 公司只有一间会议室（要保护的数据），门口挂着一把钥匙（锁）。想进去，先拿下钥匙（加锁）；出来，把钥匙挂回去（解锁）。这套“一次只让一个人进”的规矩，叫**互斥锁**（`Mutex`）；攥在手里的那把钥匙，就是**锁守卫**（`MutexGuard`）——它在谁手里，谁就占着房间。
>
> 有人拿着钥匙进了会议室，本该写两笔就出来。可他进去以后打了个“等外卖”的电话（`.await`），一等就是好几分钟。门外的人进不来。更要命的是，等钥匙的这个人正是工人（线程）本人：他站在门口一动不动，他身上背着的一堆任务也跟着全停了。
>
> 对应到程序里：会议室是 `Mutex` 保护着的数据；打电话是 `some_io().await`；“站在门口不动”，就是执行器的线程被阻塞了。

```rust
// ============================================================================
// 重点：攥着标准库的锁守卫（std::sync::MutexGuard，也就是那把钥匙）跨过 .await，
// 钥匙就一直在你手里。而异步任务停在 .await 处的时间可能很长（在等读写文件、
// 等定时器响等等）。这段时间里，别的任务想拿同一把钥匙，都会被卡住——
// 被卡住的不只是任务，还有执行器的线程本身。
//
// 两种锁的区别：
//   - std::sync::Mutex 的 lock() 是同步阻塞的：钥匙被人拿着，来拿钥匙的线程就原地睡着干等
//   - tokio::sync::Mutex 的 lock() 是异步的：交回来一张 Future，等的时候把线程让出去
//
// 编译器帮不上忙：这段代码能编译通过！std::sync::MutexGuard 是 !Send（不能交给
// 别的线程），可要是你只是直接写 bad_mutex(...).await（没有 spawn），编译器
// 就不会检查 Send 这条要求。只有写成 tokio::spawn(bad_mutex(data))，才会报出
// 跟 Send 有关的错误。
// ============================================================================

use std::sync::Mutex; // 标准库（std）的 Mutex 不懂异步，可能会卡住执行器的线程

// ⚠️ 有风险：拿着锁守卫（钥匙）跨过 .await
async fn bad_mutex(data: &Mutex<Vec<String>>) {
    let mut guard = data.lock().unwrap();  // → 拿到锁；guard 在手里，钥匙就在手里
    guard.push("item".into());
    some_io().await;  // ⚠️ 注意：guard 在这里还活着！钥匙一直被攥着
                      // 要是 some_io() 要花几百毫秒，别的等着这把钥匙的
                      // 任务全被卡住——连“被催单”的份都轮不上
    guard.push("another".into());
} // 走到这里 guard 才被扔掉（Drop），钥匙才还回去
```

**为什么这通常是个问题** —— 但也不是绝对的。

在 `.await` 期间一直拿着 `std::sync::Mutex`，整个等 I/O 的时间里，**OS 线程**（操作系统直接管理的线程）都被占着，执行器没法在这个线程上催别的任务。要是拿着钥匙的那一段很短，这只是浪费；要是等的是很长的 I/O，就成了性能陷阱。

**但是**，有些正当的情况下，你“必须”拿着锁跨过 `.await`——就像数据库事务，从读到写，中间一直拿着锁。如果先把锁放开、过一会儿再重新拿，就会带来 **TOCTOU 竞争条件**（“检查的时间”和“使用的时间”对不上）：另一个任务可以趁两次进出房间的空档，把数据改掉。

> **💡 生活比喻**
> 你进仓库数了一下：“还有 3 箱货。”然后出门，把钥匙还了。过了一会儿你再进去搬这 3 箱——可在你还钥匙的这段时间里，别人进去搬走了几箱。你“检查时”看到的，和你“动手时”遇到的，已经不是同一回事了。这就是 TOCTOU。

正确的修法，要看具体的情况：

```rust
// ============================================================================
// 办法 1：让“拿着钥匙的时间”变短——适合前后两件事互不相干的情况
// 在 .await 之前主动把 guard 扔掉（drop），把钥匙还回去，别的任务就有机会拿到锁
// ⚠️ 有 TOCTOU 风险：另一个任务可能趁两次加锁之间，改了 Vec 里的东西
// ============================================================================

async fn scoped_mutex(data: &Mutex<Vec<String>>) {
    {
        let mut guard = data.lock().unwrap();
        guard.push("item".into());
    } // 走到这里 guard 被扔掉（Drop）——钥匙还回去
    some_io().await; // 钥匙已经还了，别的任务可以照常往前走
    {
        let mut guard = data.lock().unwrap();
        guard.push("another".into());
    }
}
// ⚠️ 注意：如果两次 push 必须一口气做完、中间不许别人插手（原子性），
//    也就是说第二次 push 依赖第一次 push 留下的状态，那这样拆开就不安全——
//    中间留了一个 TOCTOU 窗口（别人可以钻进来的空档）。

// ============================================================================
// 办法 2：改用 tokio::sync::Mutex——适合必须跨过 .await、要把一组操作当成
// 一个整体（事务）来做的情况
// tokio::sync::Mutex 的 lock() 交回来的是一张 Future，等钥匙的时候不会卡住 OS 线程。
// 它的 guard 带着 Send 标签（可以交给别的线程），所以拿着它跨过 .await 是安全的。
// ============================================================================

use tokio::sync::Mutex as AsyncMutex;

async fn async_mutex(data: &AsyncMutex<Vec<String>>) {
    // lock().await：钥匙被人拿着时，就异步地等一等，不卡住执行器的线程
    let mut guard = data.lock().await; // 异步的锁——不卡住线程
    guard.push("item".into());
    some_io().await; // ✅ 可以这样写：tokio 的 Mutex guard 是 Send 的
    guard.push("another".into());
    // 钥匙一直在手里——没有 TOCTOU 的空档，也没有线程被卡住
}
```

> **什么时候用哪一种 Mutex**：
> - `std::sync::Mutex`：拿着钥匙的时间很短、中间没有 `.await` 的临界区
> - `tokio::sync::Mutex`：需要拿着锁跨过 `.await` 的时候（要把一组操作当成一个整体，避开 TOCTOU）
> - `parking_lot::Mutex`：可以直接换掉 `std` 那一款，速度更快、占的地方更小，但同样不能拿着它跨过 `.await`
>
> **经验法则**：别一看到 `.await`，就想当然地把临界区切成两半。先问一问：这两半真的互不相干吗？如果不是——后半截要用到前半截留下的状态——那就改用 `tokio::sync::Mutex`，或者重新设计数据怎么流转。

> **📖 名词解释**
> - **临界区（critical section）**：拿着钥匙、在房间里做事的那一段代码。同一时刻只能有一个人在里面。
> - **`Send` / `!Send`**：`Send` 是 Rust 给类型贴的标签，意思是“这东西可以放心地交给别的线程”；`!Send` 就是“没有这个标签”。
> - **原子性（atomicity）**：几件事必须一口气做完，中间不许别人插手。
> - **事务（transaction）**：把一组操作捆成一个整体，要么全做成，要么全不做。
> - **TOCTOU**：Time Of Check To Time Of Use，“检查的时间”到“使用的时间”。两次之间有空档，别人就可能钻空子改掉数据。

### 取消风险：做到一半被取消

把 Future 扔掉，就等于取消它——可这有可能让系统处在一个“对不上账”的状态里。

> **💡 生活比喻**
> 你请跑腿小哥帮忙转 100 元钱：他先从你的钱包里拿走 100 元（扣款），正要送去朋友家（入账），你一个电话把他叫回来了（取消）。钱已经出了你的钱包，却永远到不了朋友手里。
>
> 更稳妥的是走银行转账：银行把“扣款”和“入账”捆成一笔，要么两边都办成，要么两边都不算数。
>
> 对应到程序里：跑腿小哥是那个 Future；半路被叫回来，是 Future 被扔掉，以后再也没人来催它了；银行转账，就是**事务**。

```rust
// ============================================================================
// 重点：在 Rust 的异步里，“取消”就是指 Future 被扔掉（Drop），以后再也不催它（poll）了。
// 要是取消正好落在两件“做过就收不回来”的事中间——第一件已经做了，第二件
// 还没来得及做——整个系统的状态就对不上账了。解决办法：用事务（要么全做成，
// 要么全不做），或者写一份“知道可能被取消”的流程。
// ============================================================================

// ❌ 危险：一旦取消，东西就漏掉了（这里漏的是钱）
// 如果这张 Future 在 debit（扣款）之后、credit（入账）之前被取消
// （比如 select! 里另一个分支先准备好了），钱已经从 from 账户扣掉了，
// 却永远不会进到 to 账户——钱凭空消失了
async fn transfer(from: &Account, to: &Account, amount: u64) {
    from.debit(amount).await;  // → 扣款已经做了
    // ⚠️ 如果偏偏在这个时候被取消……
    to.credit(amount).await;   // → 入账永远轮不到做了
}

// ✅ 安全：用数据库事务（要么全做成，要么全不做）
// 事务只有在你明确说了 commit（提交）之后才算数；中途被取消时连接一断，事务自动作废（回滚）
async fn safe_transfer(from: &Account, to: &Account, amount: u64) -> Result<(), Error> {
    let tx = db.begin_transaction().await?;  // → 开启一个事务
    tx.debit(from, amount).await?;            // → 在事务里扣款（还没提交，不算数）
    tx.credit(to, amount).await?;             // → 在事务里入账（还没提交，不算数）
    tx.commit().await?; // → 两步都成功了才提交；否则自动回滚
    Ok(())
}

// ✅ 同样安全：用 tokio::select!，并且时时刻刻惦记着“可能被取消”
tokio::select! {
    result = transfer(from, to, amount) => {
        // 转账做完了——这是正常的路
    }
    _ = shutdown_signal() => {
        // ⚠️ 注意：别在转账做到一半时取消它——要么等它做完，要么明确地回滚
        // select! 会把另一个分支的 Future 直接扔掉，而这正是我们要避免的事
    }
}
```

> **📖 名词解释**
> - **副作用（side effect）**：一件事做过就留下痕迹、收不回来，比如扣款。
> - **不一致**：系统里的几份记录对不上账。
> - **提交（commit）/ 回滚（rollback）**：提交，是让事务正式生效；回滚，是把事务里做过的步骤全部撤销，当作没发生过。
> - **`tokio::select!`**：同时等着几件事，哪一件先有结果就先走哪一件，其余的会被扔掉。
> - **取消感知**：写代码时时刻惦记着“这件事可能半路被取消”，并且提前安排好。

### 没有异步的 `Drop`

Rust 的 `Drop` trait（能力清单）是同步的——你**不能**在 `drop()` 里面写 `.await`。很多人都在这里犯迷糊。

> **💡 生活比喻**
> 退房的时候，前台会自动替你做一套固定的收尾动作（`Drop`）：收回房卡、关灯。这套动作只许做“放下就走”的事。可你还有一件事要办：打电话给远处的保洁公司，等他们回话（这件事要 `.await`）。这通电话，不能塞进那套自动动作里。
>
> 所以酒店另设了一个窗口，让你亲自去办理（明明白白地调用关闭方法）。自动的那一套只能“兜个底”：比如留张便条，让后面的人替你去打电话；至于打没打成，它管不着。
>
> 对应到程序里：退房，是一个值被扔掉；自动收尾，是 `Drop`；亲自去窗口，是调用 `close()` 方法；留便条，就是在 `drop()` 里派一个清理任务出去（`tokio::spawn`）。

```rust
// ============================================================================
// 重点：Rust 的 Drop trait（“被扔掉时要做的事”清单）里，方法的写法是
// fn drop(&mut self)，而不是 async fn。为什么？这来自 Rust 的零成本抽象设计：
// 每个值离开作用域（用完了）的时候，都会自动调用 Drop。要是 Drop 可以是异步的，
// 编译器就得在你看不见的地方悄悄塞进 .await，这件事语言到现在还不支持。
//
// 这就意味着：你没法在 Drop 里做需要 .await 的清理工作（比如给远处的服务器
// 发一条 shutdown 命令）。解决办法：另外提供一个明明白白的 async fn close() 方法；
// Drop 里只做“能做多少算多少”的同步清理。
// ============================================================================

struct DbConnection { /* ... */ }

impl Drop for DbConnection {
    fn drop(&mut self) {
        // ❌ 不能这样写 —— drop() 是同步的，.await 只能在 async fn 里用
        // self.connection.shutdown().await;

        // ✅ 办法 1：派一个清理任务出去，然后不管它了（即发即弃）
        // 触发了异步清理，但不等它做完——如果程序马上就要退出，它可能来不及做完
        let conn = self.connection.take();
        tokio::spawn(async move {
            let _ = conn.shutdown().await; // 不管结果：能清理多少算多少
        });

        // ✅ 办法 2：用同步的关闭函数（如果这个库提供的话）
        // self.connection.blocking_close();
    }
}
```

**最佳做法**：给你的类型明明白白地提供一个 `async fn close(self)` 方法，并在文档里写清楚：调用者应该用它来关闭。只把 `Drop` 当成一张安全网，不要把它当成清理的主路。

> **📖 名词解释**
> - **`Drop` trait**：一张“被扔掉时要做的事”的清单。一个类型实现了它，这个类型的值在被扔掉时，就会自动做清单上的事。
> - **作用域（scope）**：一对花括号 `{ }` 围出来的范围。程序走到右花括号，里面定义的变量就算用完了，会被自动扔掉。
> - **零成本抽象**：写起来更方便的语法，编译出来的代码和亲手写的高效代码一样快，不多花性能。
> - **即发即弃（fire-and-forget）**：把任务派出去之后就不管了，不等它做完，也不看它的结果。

### `select!` 的公平性与饥饿

先打个比方。

> **💡 生活比喻**
> 一个服务员同时看着两个出餐窗口：快窗口（`fast`）和慢窗口（`slow`），哪边菜好了就去端。两边同时好了，他就看着像“随便挑”一样挑一边。
>
> 可要是快窗口的菜一份接一份地出，慢窗口那盘菜就可能很久都没人端——它**饿**了。
>
> 想改变这种情况，就得给他定个死规矩：“永远先看慢窗口，有菜就先端。”这就是 `biased;`。
>
> 对应到程序里：两个窗口是两条**通道**（channel），像快递传送带一样，一头送、一头收；端菜，是分支里 `println!` 做的事；“随便挑”，就是伪随机选择。

```rust
// ============================================================================
// 重点：tokio::select! 会同时盯着几个分支，哪个先准备好了就先走哪个。
// 可要是几个分支同时都准备好了，它会“看着像随便挑”一样（伪随机）挑一个。
// 如果有一个分支几乎随时都准备好了（比如消息来得特别快的通道），
// 另一个分支就可能很久都轮不到被催单（poll）——这就是“饥饿”。
//
// 解决办法：
//   1. 在开头写上 biased;，把优先级顺序说明白（按代码从上到下的顺序检查分支）
//   2. 分批处理：先一口气处理一批优先级高的消息，再去看优先级低的那边
// ============================================================================

use tokio::sync::mpsc;

// ❌ 不公平：fast 通道总是赢，slow 通道一直饿着
async fn unfair(mut fast: mpsc::Receiver<i32>, mut slow: mpsc::Receiver<i32>) {
    loop {
        tokio::select! {
            Some(v) = fast.recv() => println!("fast: {v}"),
            Some(v) = slow.recv() => println!("slow: {v}"),
            // 如果两个通道都有数据，tokio 会“看着像随便挑”地选一个。
            // 但只要 fast 几乎随时都有数据，slow 就可能永远轮不上。
        }
    }
}

// ✅ 公平：用 biased（有偏向的）select，把优先级写明白
// biased; 的意思是：按代码顺序（从上到下）依次检查分支，而不是随机挑
async fn fair(mut fast: mpsc::Receiver<i32>, mut slow: mpsc::Receiver<i32>) {
    loop {
        tokio::select! {
            biased; // 永远按顺序检查——明明白白的优先级

            Some(v) = slow.recv() => println!("slow: {v}"),  // 它的优先级更高！
            Some(v) = fast.recv() => println!("fast: {v}"),   // 只有 slow 没准备好时，才轮到它
        }
    }
}
```

> **📖 名词解释**
> - **公平性（fairness）**：几个分支能不能都被照顾到，没有谁一直被晾在一边。
> - **伪随机**：看起来是随便挑的，其实是由一个固定的算法算出来的。
> - **分支（branch）**：`select!` 里用 `=>` 隔开的一段，意思是“这件事有结果了，就做这些”。
> - **优先级**：几件事同时可以做了，谁先被照顾。
> - **`mpsc`**：一种通道：好几个人往传送带上放东西，另一头只有一个人收。`mpsc::Receiver` 就是收东西的那一头。

### 本想同时做，结果一前一后：意外的顺序执行

先打个比方。

> **💡 生活比喻**
> 你手里有两张取餐小票。小票是“懒”的：没人催，后厨就不做。要是你先催第一张，站在出餐口等它做好、拿到了，再去催第二张——两份就是一前一后做的，花的时间是两段加起来。
>
> 想让两份同时做，就得把两张票一起递给出餐口，同时催：谁先好都行，等两份都拿到再走。这就是 `join!`。
>
> 对应到程序里：小票是 `fetch(...)` 造出来的 Future；催一下，是 poll；把两张票一起递过去，是 `tokio::join!`。

```rust
// ============================================================================
// 重点：Rust 的 Future 是“懒”的——造出来的时候什么都不做，要等到 .await，
// 或者被交给执行器（比如 spawn）之后，才开始往前走。所以一个接一个写的两个
// .await，天生就是一前一后、按顺序来的。
// 想让几件事同时进行（并发），就必须让几张 Future 同时被催单（poll）。
// 办法有 join!、select! 或者 spawn。
// ============================================================================

// ❌ 一前一后：总共要大约 2 秒
// fetch("url_a") 造出来的 Future，要到第一个 .await 那里才开始动
// 第二个 fetch 必须等第一个完全做完，才轮得到它
async fn slow() {
    let a = fetch("url_a").await; // → 开始请求，等它给出完整的结果（约 1 秒）
    let b = fetch("url_b").await; // → a 做完之后才开始（又要约 1 秒）
}

// ✅ 同时进行（并发）：总共只要大约 1 秒
// tokio::join! 会同时催这两张 Future，两张一起往前走
async fn fast() {
    let (a, b) = tokio::join!(
        fetch("url_a"), // → 两个请求同时发出去
        fetch("url_b"), // → 一起等
    );
}

// ✅ 同样是并发：先把 Future 存进变量，再交给 join!
// 先把 Future 存到变量里，再一口气交给 join!——Future 在被催单（poll）之前什么都不做
async fn also_fast() {
    let fut_a = fetch("url_a"); // → 只是造出一张 Future（它是懒的——还没开始）
    let fut_b = fetch("url_b"); // → 只是造出一张 Future（它是懒的——还没开始）
    let (a, b) = tokio::join!(fut_a, fut_b); // → 现在两张同时被催单
}
```

> **📖 名词解释**
> - **惰性（lazy）**：Future 的脾气——造出来以后先不动，有人来催（poll）才开始干活。
> - **并发**：一个工人在几件事之间来回切换，看起来像同时做。
> - **`tokio::spawn`**：把一个 Future 交给运行时，让它作为一个独立的任务在后台跑起来。

> **陷阱**：`let a = fetch(url).await; let b = fetch(url).await;` 是一前一后的顺序执行！
> 第二个 `.await` 要等第一个完全做完才开始。想让两件事同时进行（并发），请用 `join!` 或 `spawn`。

## 案例研究：调试一个挂起的线上服务

先打个比方。

> **💡 生活比喻**
> 一家快餐店开张，头 10 分钟出餐一切正常，然后突然再没有人出餐。更奇怪的是：没有一个店员在报错，也没有一个店员在忙，全店的人都站在原地干等。
> 店长查原因，得一步一步来：先看墙上的取餐屏（哪些单子卡住了），再看每个店员站在哪儿、在等什么（原来大家都在等同一把钥匙），最后查出第一个出事的是谁。
>
> 对应到程序里：快餐店是一个“线上服务”；店员是线程；单子是异步任务；那块“取餐屏”就是下面要用的检查工具 `tokio-console`。

回到技术本身。这是一个真实的场景：一个服务正常运行了 10 分钟，然后突然不再响应任何人。翻它的日志，一条错误也没有。再看 CPU 的占用率：0%。它不是忙不过来，而是根本没在干活。问题出在哪儿？得一步一步查。

> **📖 名词解释**
> - **生产服务（production service）**：正式上线、真正给用户用的程序。本段里我们叫它“线上服务”。
> - **挂起（hang）**：程序还在运行，却不再回应任何人，像卡住了一样。
> - **日志（log）**：程序记的流水账，每做过一件重要的事就记一笔。出了问题，先翻它。
> - **CPU**：电脑里负责计算的部件。“CPU 为 0%”的意思是：程序几乎没在计算。

**诊断步骤：**

1. **附加 `tokio-console`**（把检查工具接到正在运行的程序上）——屏幕上显示 200 多个任务都卡在 `Pending` 状态。`Pending` 你前面见过：执行器来问“好了吗”，任务回答“还没好”。200 多个任务全这样卡着。
2. **查看任务的详细信息**——它们全都在同一个 `Mutex::lock().await` 上等着，也就是都在排队拿同一把锁的钥匙。
3. **找出根本原因**——有一个任务把 `std::sync::MutexGuard`（标准库那把“握在手里的钥匙”）带过了 `.await`，接着 panic 了。它一出事，这把互斥锁就**中毒**了。其他所有任务于是都在 `.lock().unwrap()` 这一步失败。

> **📖 名词解释**
> - **panic**：程序遇到处理不了的错误，把正在做的这件事当场停下并报错。
> - **锁中毒（poisoned）**：标准库 `std::sync::Mutex` 的一种自我保护。有人握着钥匙的时候 panic 了，这把锁就会被记上一笔“出过事故”。之后再调用 `.lock()`，拿到的不再是钥匙，而是一个报错；`.unwrap()` 一碰到报错，也跟着 panic。
> - **锁的作用域（scope）**：钥匙从拿出来到还回去，中间跨过的那一段代码。“缩小锁作用域”就是让钥匙早一点还回去。
> - **超时（timeout）**：等一件事最多等多久。到了时间还没结果，就不等了。`dur` 是 duration（时长）的缩写，这里就是“最长等多久”。
> - **预发布环境（staging）**：和正式环境几乎一模一样、但只给团队内部试用的那一套。先在这里试，出了问题也不会影响真实用户。
> - **健康检查端点（health check endpoint）**：程序专门留出的一个“报到窗口”。外面的人来问一句“你还好吗”，程序回一句“我好着呢”。它要是不回话，就说明卡住了。
> - **span**：`tracing` 里的“一段时间范围”，可以想成盖在日志上的一个章。下面讲到 `tracing` 时细说。

**修复：** 左栏是原来的问题，右栏是改好的做法。

| 之前（有问题的） | 之后（已修复） |
|-----------------|---------------|
| 用的是 `std::sync::Mutex`（标准库的锁） | 换成 `tokio::sync::Mutex`（tokio 的异步锁） |
| 攥着 `.lock().unwrap()` 拿到的钥匙跨过 `.await` | 在 `.await` 之前缩小锁的作用域（早点把钥匙还回去） |
| 获取锁没有超时 | 用 `tokio::time::timeout(dur, mutex.lock())` 给等锁加一个时限 |
| 中毒的互斥锁没法恢复 | `tokio::sync::Mutex` 不会中毒 |

**预防清单**（以后写代码时对照着打勾）：

- [ ] 只要 guard（钥匙）会穿过任何一个 `.await`，就改用 `tokio::sync::Mutex`
- [ ] 给异步函数加上 `#[tracing::instrument]`，好用 span 来追踪
- [ ] 在预发布环境里跑一跑 `tokio-console`，早点发现挂起的任务
- [ ] 加一个健康检查端点，用来确认任务还能不能回应

<details>
<summary><strong>练习：找出错误</strong>（点击展开）</summary>

**挑战**：找出下面这段代码里所有的异步陷阱，并修好它们。

先自己读代码，找到一条就记一条，想好了再看参考答案。

```rust
// ============================================================================
// 这段代码里有 4 个经典的异步陷阱：
//   1. 一个接一个地 .await——每一轮循环只处理一个网址，下一个得等上一个做完
//   2. std::thread::sleep——把执行器的工人（线程）整个卡住
//   3. 钥匙（MutexGuard）握在手里跨过 .await——等 expensive_parse 的时候，锁一直被占着
//   4. 没有并发——其实可以用 stream 同时处理多个网址
// ============================================================================

use std::sync::Mutex;

async fn process_requests(urls: Vec<String>) -> Vec<String> {
    let results = Mutex::new(Vec::new());

    for url in &urls {
        let response = reqwest::get(url).await.unwrap().text().await.unwrap();
        std::thread::sleep(std::time::Duration::from_millis(100)); // 故意停 100 毫秒，免得请求发得太快（速率限制）
        let mut guard = results.lock().unwrap();
        guard.push(response);
        expensive_parse(&guard).await; // 解析到目前为止攒下的所有结果
    }

    results.into_inner().unwrap()
}
```

<details>
<summary>参考答案</summary>

**找到的错误：**

1. **一个接一个地获取**——一次只取一个网址，取完一个才取下一个，没有并发
2. **用了 `std::thread::sleep`**——把执行器的工人（线程）卡住
3. **`MutexGuard` 跨过了 `.await`**——等 `expensive_parse` 的时候，`guard` 还活着（钥匙还没还）
4. **没有并发**——应该用 `join!` 或者 `FuturesUnordered`

```rust
// ============================================================================
// 修好以后的版本，改了四处：
//   - buffer_unordered(10)：最多同时发 10 个请求（同时进行的数量有上限，叫有界并发）
//   - 改用 tokio::time::sleep：等的时候不卡住执行器
//   - 先把所有结果收齐，再一起解析：这样完全用不着 Mutex
//   - stream::iter 把 Vec（一串网址）变成 Stream（传送带），map 给每个网址造一个异步任务
// ============================================================================

use futures::stream::{self, StreamExt};

async fn process_requests(urls: Vec<String>) -> Vec<String> {
    // 修复第 1、4 条：用 buffer_unordered 同时处理多个网址
    // 三步走：stream::iter 造出一条懒传送带（Stream，没人催就不动）
    //         → map 给每个网址造一张“取餐小票”（Future）
    //         → buffer_unordered 同时催最多 10 张票
    let results: Vec<String> = stream::iter(urls)
        .map(|url| async move {
            let response = reqwest::get(&url).await.unwrap().text().await.unwrap();
            // 修复第 2 条：用 tokio::time::sleep 代替 std::thread::sleep
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            response
        })
        .buffer_unordered(10) // → 同时最多 10 个请求，谁先做完谁的结果先出来
        .collect()            // → 把所有结果收进一个 Vec
        .await;

    // 修复第 3 条：先收齐，再解析，完全用不着 Mutex
    for result in &results {
        expensive_parse(result).await;
    }

    results
}
```

> **📖 名词解释**
> - **`reqwest`**：一个库，专门用来向网站发请求、取回内容。代码里的 `reqwest::get(url)` 就是“去这个网址取一份东西”。
> - **Stream（流）**：异步世界里的传送带，结果一件一件地送出来。第 11 章讲过。
> - **`join!`**：同时催几张“取餐小票”，等它们全都好了，再把结果一起交给你。
> - **`FuturesUnordered`**：`futures` 这个包里的工具，同样是“同时催好几张取餐小票，谁先好谁先出”。
> - **死锁（deadlock）**：你等我、我等你，谁也动不了。

**关键要点**：很多时候，只要把异步代码重新安排一下（这叫重构），就能完全不用互斥锁。做法是：先用 stream（传送带）或者 `join!` 把结果都收齐，再统一处理。这样写更简单、更快，也不会有死锁的风险。

</details>
</details>

---

### 调试异步代码

调试（debug）就是找出程序到底哪里不对劲。异步代码特别难调试，难在**栈跟踪**（stack trace）出了名地难读。栈跟踪是程序出错时留下的一份“调用记录”：谁调用了谁，一路记到出错的地方。可是异步程序的栈跟踪，记下来的往往是执行器怎么一遍遍地催单（轮询循环），而不是“你的哪个函数调用了哪个函数”这条真正的线索（这叫**逻辑调用链**）。

> **💡 生活比喻**
> 你的快递迟迟不到，去查物流记录。结果上面写满了“分拣员第 37 次巡视货架”“分拣员第 38 次巡视货架”，却没有一句“包裹从哪家店寄出、要寄到哪里”。
> 分拣员（线程）的巡视，就是执行器的轮询循环；包裹的路线，才是你真正想知道的逻辑调用链。
>
> 对应到程序里：包裹是一个异步任务；“巡视”是执行器在轮询（poll）；“包裹路线”是逻辑调用链。

所以得靠专门的工具。下面两个是必备的。

#### tokio-console：实时查看任务的监控屏

[tokio-console](https://github.com/tokio-rs/console) 就是案例研究里那块“取餐屏”。它给你一张像 `htop` 一样的实时表格（`htop` 是 Linux 系统上的一张“进程表”，实时列出电脑上每个正在运行的程序在干什么、占了多少资源）。表里每一行是一个**衍生任务**（用 `spawn` 交给运行时的任务），告诉你四件事：它现在的状态（在跑还是在等）、每次轮询花了多久（轮询持续时间）、呼叫铃按了多少次（Waker 活动）、它占了多少资源（资源使用情况）。

用法分三步。

**第一步**，在 `Cargo.toml`（Cargo 这位管家的清单文件）里加上两个依赖：

```toml
# Cargo.toml
# ============================================================================
# console-subscriber 通过 tracing 基础设施向 tokio-console 发送任务元数据
# 需要 tokio 启用 "tracing" feature 以暴露内部追踪点
# ============================================================================
[dependencies]
console-subscriber = "0.4"
tokio = { version = "1", features = ["full", "tracing"] }
```

**第二步**，在程序入口（程序最开始运行的地方，也就是 `main` 函数）里调用一次 `console_subscriber::init()`：

```rust
// ============================================================================
// 在程序入口调用 console_subscriber::init()，把默认的 tracing subscriber
// （默认那个负责“收记录”的角色）换成 console 专用的那一位。
// 程序跑起来以后，tokio-console 这个命令行工具（CLI）会从 127.0.0.1:6669 连进来，
// 实时显示每个任务的状态。
// ============================================================================

#[tokio::main]
async fn main() {
    console_subscriber::init(); // → 把默认的 tracing subscriber 换成 console 专用的版本
    // ... 你的程序的其余部分照常写在下面
}
```

**第三步**，另开一个终端（在黑窗口里敲命令的地方），运行两条命令：

```bash
# ⚠️ 注意：需要编译时 cfg 标志才能启用 tokio 内部追踪点
$ RUSTFLAGS="--cfg tokio_unstable" cargo run   # 必须的编译时标志
$ tokio-console                                # 连接到 127.0.0.1:6669
```

第一条命令带着 `RUSTFLAGS="--cfg tokio_unstable"` 去编译并运行你的程序（`cargo run` 就是让管家 Cargo 编译并运行）；第二条命令启动 `tokio-console`，它从 `127.0.0.1:6669` 连进来。

> **📖 名词解释**
> - **依赖（dependency）**：你的程序要用到的别的包（crate）。
> - **feature（功能开关）**：一个包里可以单独打开或关上的功能小块。`features = ["full", "tracing"]` 就是打开 `full` 和 `tracing` 这两块。
> - **`console-subscriber`**：放进你程序里的“汇报员”。它借着 `tracing` 这套设施，把每个任务的基本信息（任务元数据）发给 `tokio-console`。
> - **`tracing`**：Rust 里专门用来记录“程序运行时发生了什么”的工具包，下一小节细讲。
> - **subscriber（订阅者）**：`tracing` 里负责“收记录”的角色。程序每记一笔，它就收到一笔，再决定怎么处理。`console_subscriber::init()` 就是把默认收记录的那位，换成 console 专用的那一位。
> - **`127.0.0.1:6669`**：一个地址。`127.0.0.1` 代表“这台电脑自己”，`6669` 是端口号，可以想成门牌号。`tokio-console` 就从这个门连进你的程序。
> - **`RUSTFLAGS`**：交给编译器的额外指令。
> - **`--cfg tokio_unstable`**：一个编译时开关（cfg 是“配置”，英文 configuration 的缩写）。打开它，tokio 内部用来追踪任务的那些点才会亮起来。名字里的 unstable 是“不稳定”：这部分功能还没定型，以后可能会变。

#### `tracing` + `#[instrument]`：给异步代码记结构化日志

[`tracing`](https://docs.rs/tracing) 这个包（crate）专门记日志，而且它懂异步。它记的是**结构化日志（structured logging）**：每条日志都像一张填好的表单，时间、级别、属于哪件事，一项一项分开记，而不是一句连成片的话。

它最厉害的一点，是懂 `Future` 的生命周期（一张“取餐小票”从拿出来到用完的整段时间）。它用 **span** 给这段时间盖章：一个 span 从函数开始时打开，到函数结束时才关上，中间的 `.await` 不会把它关掉。所以哪怕任务在 `.await` 处被放下，又被另一个 OS 线程接过去接着做，你依然知道“这几条日志属于同一次调用”。这样你拿到的就是逻辑调用栈，也就是前面说的那条“逻辑调用链”。

> **💡 生活比喻**
> 每个包裹都有一个单号（span）。不管包裹转到哪个分拣中心（OS 线程），单号都不变。查的时候按单号查，看到的就是这个包裹的完整路线。
> 要是靠每个分拣中心自己的登记本来记（线程本地存储），包裹一转走，上一站的记录就带不走了。
>
> 对应到程序里：单号是 span，盖着同一个单号的日志都归在同一次函数调用名下；“换了分拣中心”就是任务换到了另一个线程上。

```rust
// ============================================================================
// #[instrument] 这个标注会替函数自动建一个 tracing span（盖一个章），
// 并且把函数的参数也记进这个章里。这个 span 在 .await 之后还开着——
// 不像“线程本地存储”（每个线程自己口袋里的小本子），一换线程，本子留在原来那个人手里，线索就断了。
// skip(db_pool)：跳过 db_pool 这个参数，不记录它（它的类型不会按 Debug 的要求把自己变成文字）。
// fields(user_id = %user_id)：在 span 里额外记一项 user_id；% 的意思是按 Display 的写法把它变成文字。
// ============================================================================

use tracing::{info, instrument};

#[instrument(skip(db_pool), fields(user_id = %user_id))]
async fn handle_request(user_id: u64, db_pool: &Pool) -> Result<Response> {
    info!("looking up user");
    let user = db_pool.get_user(user_id).await?;  // 等 .await 的这段时间，span 一直开着
    info!(email = %user.email, "found user");
    let orders = fetch_orders(user_id).await?;     // 还是同一个 span
    Ok(build_response(user, orders))
}
```

输出出来是这样的（这里用的是 `tracing_subscriber::fmt::json()`，也就是让“收记录的人”把每条日志写成 JSON 格式）：

```json
{"timestamp":"...","level":"INFO","span":{"name":"handle_request","user_id":"42"},"message":"looking up user"}
{"timestamp":"...","level":"INFO","span":{"name":"handle_request","user_id":"42"},"fields":{"email":"a@b.com"},"message":"found user"}
```

对照着读一读：每一行是一条日志。`timestamp` 是时间；`level` 是级别，`INFO` 表示普通信息；`span` 是这条日志盖的章，里面有函数名 `handle_request` 和记进去的 `user_id`（42）；`message` 是日志那句话。第二行多了一项 `fields`，里面是额外记下的 `email`。两行日志之间隔着两次 `.await`，可 `span` 那一栏一模一样。这就是“span 在 `.await` 期间一直开着”。

> **📖 名词解释**
> - **span**：一段时间范围。从函数开始时打开，到函数结束才关上；中间记的每条日志，都算在它名下。
> - **`Debug` / `Display`**：两张“把自己变成文字”的能力清单（trait）。`Display` 是给普通人看的写法，就是平时打印出来的样子；`Debug` 是给程序员排查用的写法，会多带些引号、括号。
> - **JSON**：一种用文字写“名字: 值”的格式，机器和人都能读。
> - **级别（level）**：日志的重要程度。`INFO` 是普通信息，此外还有警告（`WARN`）、错误（`ERROR`）等等。
> - **`db_pool` / `Pool`**：数据库连接池（pool）。可以想成一排已经接通数据库的电话，要用时借一个，用完还回去。

#### 调试清单

下面这张表是调试时的对照表：左边是你看到的现象，中间是最可能的原因，右边是该用什么去查。

| 症状（你看到的现象） | 可能的原因 | 用什么查 |
|---------|-------------|------|
| 任务永远挂起 | 少写了 `.await`，或者 Mutex 死锁 | `tokio-console` 的任务视图 |
| 吞吐量低 | 异步线程上有阻塞调用 | `tokio-console` 的轮询时间直方图 |
| 报错 `Future is not Send` | 有不是 `Send` 的类型跨过了 `.await` | 看编译错误，再用 `#[instrument]` 定位 |
| 任务神秘取消 | 上层的 `select!` 丢弃了一个分支 | `tracing` 的 span 生命周期事件 |

> **📖 名词解释**
> - **吞吐量（throughput）**：单位时间里能处理完多少件事。
> - **直方图（histogram）**：一张“数次数”的条形图。横轴是每次轮询花的时间，柱子越高，说明落在这个时长上的次数越多。哪次催单特别久，一眼就能看出来。
> - **生命周期事件（lifecycle event）**：一个 span 什么时候打开、什么时候关上，`tracing` 都会记一笔。

> **提示**：想看到 tokio-console 里“每个任务一项一项的指标”（任务级指标），要打开 `RUSTFLAGS="--cfg tokio_unstable"` 这个开关。注意：它是**编译时**的标志（做菜前看菜谱的阶段，交给编译器的指令），不是**运行时**的标志（真正开火炒菜的阶段）。也就是说，要在编译之前就设好，而不是等程序跑起来再设。

### 测试异步代码

先打个比方。

> **💡 生活比喻**
> 拍电视剧，墙上挂着一口道具钟。剧情里要“过一个小时”，导演喊一声，道具师傅把指针拨过去就行，没有人真的等一个小时。
> 给异步代码做测试，也需要一个现成的片场，和一口说了算的钟。
>
> 对应到程序里：片场是运行时（runtime），测试里的异步代码也得有人催单才会动；道具钟是下面要讲的“虚拟时间”，由测试代码来拨。

异步代码的测试有三个特别的地方：要有运行时（runtime），要能控制时间，还要有办法测“几件事同时进行”时的表现。下面一个一个来。

**最基本的异步测试**，写法是在测试函数上方加一个 `#[tokio::test]` 标注：

```rust
// ============================================================================
// #[tokio::test] 会给每个测试函数单独搭一个全新的 tokio 运行时，测试跑完就拆掉。
// 括号里的 flavor（风格）参数，决定运行时用哪种线程安排方式（线程模型）。
// 要用这些功能，得在 Cargo.toml 的 [dev-dependencies]（只在测试时才需要的依赖）里
// 加上 tokio，并打开 "test-util" 这个功能开关（feature）。
// ============================================================================

// Cargo.toml
// [dev-dependencies]
// tokio = { version = "1", features = ["full", "test-util"] }

#[tokio::test]
async fn test_basic_async() {
    let result = fetch_data().await;
    assert_eq!(result, "expected");
}

// 只用一个线程的测试（对 !Send 类型很有用）：
// current_thread 风格：所有任务都跑在同一个线程上，谁先谁后每次都一样（调度是确定的）
#[tokio::test(flavor = "current_thread")]
async fn test_single_threaded() {
    let rc = std::rc::Rc::new(42);  // Rc 是 !Send（不能交给别的线程），在多线程运行时里没法 spawn
    let val = async { *rc }.await;
    assert_eq!(val, 42);
}

// 多线程测试，并且明确规定用几个工作线程：
// worker_threads 决定真正跑任务的 OS 线程有几个
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_concurrent_behavior() {
    // AtomicU32 既能交给别的线程（Send），又能让几个线程同时用（Sync），可以放心地跨线程共用
    let counter = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
    let c1 = counter.clone();
    let c2 = counter.clone();
    // join! 同时催两张“遥控器”：它们是两个 spawn 返回的 JoinHandle
    let (a, b) = tokio::join!(
        tokio::spawn(async move { c1.fetch_add(1, std::sync::atomic::Ordering::SeqCst) }),
        tokio::spawn(async move { c2.fetch_add(1, std::sync::atomic::Ordering::SeqCst) }),
    );
    a.unwrap(); // → 把结果拆开看：任务要是 panic 了，这里会拿到 JoinError，测试随之失败
    b.unwrap();
    assert_eq!(counter.load(std::sync::atomic::Ordering::SeqCst), 2);
}
```

> **📖 名词解释**
> - **`#[tokio::test]`**：写在测试函数上方的标注。有了它，测试函数里才能写 `.await`。
> - **`[dev-dependencies]`**：`Cargo.toml` 里的一栏，写“只在开发和测试时才用到的包”。正式运行的程序不需要它们。
> - **确定性调度（deterministic scheduling）**：每次运行，任务的先后顺序都完全一样。这样测试结果每次都相同，不会这次过、下次不过。
> - **`assert_eq!` / `assert!`**：两个用来检查的宏。`assert_eq!(a, b)` 检查 a 和 b 是不是相等，`assert!(条件)` 检查条件成不成立。不成立，测试就失败。
> - **`Send` / `Sync`**：Rust 给类型贴的两种标签。`Send` 是“可以放心地交给别的线程”；`Sync` 是“可以放心地让几个线程同时借去用”。`Rc` 没有 `Send` 标签，所以不能在多线程运行时里 `spawn`。
> - **`AtomicU32`**：一个不会记乱的计数器。`fetch_add(1, ...)` 是“加 1，并告诉你加之前是多少”。它加 1 的过程一口气做完，中间没人能插队，所以几个线程同时加也不会出错。
> - **`Ordering::SeqCst`**：`fetch_add` 的第二个参数，是一条排队规则，`SeqCst` 是其中最严格的一种。这里先用着，不用深究。
> - **`JoinHandle` / `JoinError`**：`spawn` 交任务时给你的回执（遥控器），和等任务时拿到的出错通知。第 8 章讲过。

**控制时间**——不用真的等，就能测超时。这就是开头那口“道具钟”：`tokio` 的 `time::pause()` 一调用，时间就由测试说了算。

```rust
// ============================================================================
// time::pause() 把真实的时间“冻结”，改由测试来拨一个虚拟时钟。
// 从这以后，sleep()、timeout()、Interval（每隔一段时间响一次的定时器）等，
// 全都按虚拟时间走——调用 sleep(3600s)（睡一小时）会立刻“睡完”。
// 这样，测超时、重试、周期任务，都不用真的干等。
// ============================================================================

use tokio::time::{self, Duration, Instant};

#[tokio::test]
async fn test_timeout_behavior() {
    // 调用 pause() 之后，所有和时间有关的操作都听测试的，不再看电脑上真实的时钟
    time::pause();

    let start = Instant::now();
    // 在虚拟时间里“睡”1 小时——实际上 0 毫秒就过去了
    time::sleep(Duration::from_secs(3600)).await;
    // → 虚拟时钟已经往前走了 3600 秒
    assert!(start.elapsed() >= Duration::from_secs(3600));
    // 整个测试是按毫秒算的，用不着真的等 1 小时！
}

#[tokio::test]
async fn test_retry_timing() {
    time::pause();

    // 测一测重试逻辑：每次重试之前等的时间，是不是我们预想的
    let start = Instant::now();
    let result = retry_with_backoff(|| async {
        Err::<(), _>("simulated failure")
    }, 3, Duration::from_secs(1))
    .await;

    assert!(result.is_err());
    // 退避：1s + 2s + 4s = 7s（每次翻一倍，这叫“指数”）
    assert!(start.elapsed() >= Duration::from_secs(7));
}

#[tokio::test]
async fn test_deadline_exceeded() {
    time::pause();

    // timeout(dur, fut)：最多等 dur 这么久，到点还没做完就强行取消 fut，返回一个 Elapsed（超时）错误
    let result = tokio::time::timeout(
        Duration::from_secs(5),
        async {
            // 假装是个很慢的操作——要 10 秒才做完，可只给了 5 秒
            time::sleep(Duration::from_secs(10)).await;
            "done"
        }
    ).await;

    assert!(result.is_err()); // → 超时了，结果是 Err(Elapsed)
}
```

> **📖 名词解释**
> - **虚拟时钟 / 虚拟时间**：一个由测试控制的假时钟。真实时间还在走，但程序里所有和时间有关的操作都看这个假时钟。
> - **`Instant` / `Duration`**：`Instant` 是时间轴上的一个点（比如“现在”）；`Duration` 是一段多长的时间（比如 3600 秒）。`start.elapsed()` 的意思是“从 `start` 那个点到刚才，过去了多久”。
> - **重试（retry）与退避（backoff）**：重试是“失败了再试一次”；退避是“每失败一次，下一次等得更久一点”。
> - **截止时间（deadline）**：最晚到什么时候。
> - **`Interval` / 周期任务**：`Interval` 是 `tokio` 的定时器，每隔一段时间响一次。靠它做的“每隔一段时间重复一次”的事，就是周期任务。

**给异步依赖找替身（模拟）**——用 trait 对象或者泛型：

这里的“依赖”（I/O 依赖）是指你的代码要用到、但得去外面拿的东西，比如数据库、网络。

> **💡 生活比喻**
> 拍危险动作戏时，导演不让主角亲自上，而是让替身上。替身和主角练的是同一套动作，镜头拍出来一模一样。
> 你的代码离不开一个数据库（Redis）。可是跑测试时每次都去连真数据库，又慢又麻烦。那就找个替身：一个装在内存里的假货。只要它会做同一套动作（能存、能取），被测的代码就分不出真假。
>
> 对应到程序里：“同一套动作”就是 `Storage` 这张能力清单（trait）；主角是 `RedisStorage`（真的去连 Redis）；替身是 `MockStorage`（用内存里的一本“字典”假装自己是数据库）。

让被测的代码“只认清单、不认具体是谁”，有两种写法。一种是 **trait 对象**：把“某个会做这些事的东西”装进一个统一的盒子里，用的时候只看能力清单。另一种是**泛型**：带空格的代码模板，用的时候把具体类型填进去。下面的代码用的是泛型。

```rust
// ============================================================================
// 核心套路：先把“要去外面存东西、取东西”这件事写成一张能力清单（异步 trait）。
// 正式上线用的代码，用真的实现（真的去连 Redis）；
// 测试用的代码，换成装在内存里的替身（mock）。
// 从 Rust 1.75 起，trait 里可以直接写 async fn 了（背后的技术叫 RPITIT）。
// 测试的时候用不着真的开 HTTP 服务器或数据库——MockStorage 在内存里就把事全办了。
// ============================================================================

// 先写下这张能力清单（依赖的 trait）：
trait Storage {
    async fn get(&self, key: &str) -> Option<String>;
    async fn set(&self, key: &str, value: String);
}

// 正式上线时用的实现：
struct RedisStorage { /* ... */ }
impl Storage for RedisStorage {
    async fn get(&self, key: &str) -> Option<String> {
        // 这里是真的去调用 Redis
        todo!()
    }
    async fn set(&self, key: &str, value: String) {
        todo!()
    }
}

// 测试用的替身——用内存里的 HashMap（一本“字典”）顶替 Redis：
// ⚠️ 注意：这里用 std::sync::Mutex 是合理的，因为 get/set 里面没有跨过 .await
struct MockStorage {
    data: std::sync::Mutex<std::collections::HashMap<String, String>>,
}

impl MockStorage {
    fn new() -> Self {
        MockStorage { data: std::sync::Mutex::new(std::collections::HashMap::new()) }
    }
}

impl Storage for MockStorage {
    async fn get(&self, key: &str) -> Option<String> {
        self.data.lock().unwrap().get(key).cloned() // 钥匙（锁）到这条语句结尾就还回去（Drop）了
    }
    async fn set(&self, key: &str, value: String) {
        self.data.lock().unwrap().insert(key.to_string(), value); // 钥匙（锁）到这条语句结尾就还回去（Drop）了
    }
}

// 被测的函数对 Storage 是泛型的：
// 它不关心传进来的到底是哪一种 Storage——只认 trait 上的约定
async fn cache_lookup<S: Storage>(store: &S, key: &str) -> String {
    match store.get(key).await {
        Some(val) => val,   // → 缓存里正好有（命中）：直接返回
        None => {
            let val = "computed".to_string();
            store.set(key, val.clone()).await; // → 缓存里没有（未命中）：算出来，存进去
            val
        }
    }
}

#[tokio::test]
async fn test_cache_miss_then_hit() {
    let mock = MockStorage::new();

    // 第一次调用：缓存里没有（未命中），所以算一遍并存进去
    let val = cache_lookup(&mock, "key1").await;
    assert_eq!(val, "computed");

    // 第二次调用：缓存里有了（命中）→ 返回上次存进去的值
    let val = cache_lookup(&mock, "key1").await;
    assert_eq!(val, "computed");
    assert!(mock.data.lock().unwrap().contains_key("key1"));
}
```

> **📖 名词解释**
> - **mock（替身）**：专门在测试里冒充真东西的假货。“模拟”说的也是它。
> - **Redis**：一种数据库。数据按“名字 → 值”成对存放，而且放在内存里，所以读写很快。
> - **`HashMap`**：Rust 自带的“字典”：按名字（键，key）查内容（值，value），像按人名查电话号码的通讯录。
> - **缓存（cache）**：把取过或算过的结果先存一份，下次直接拿，省得再取、再算。
> - **类型参数 `S`**：`cache_lookup` 后面尖括号里的 `S` 是一个“空格”。填进来的类型只要会做 `Storage` 清单上的事就行。
> - **`todo!()`**：一个占位记号。程序一跑到这儿就会 panic，提醒你“这里还没写”。
> - **RPITIT**：英文 return position impl trait in trait 的缩写，意思是“在 trait 的方法里，把返回值写成 impl 加一个能力清单”。你只要记住结论：有了它，trait 里就能直接写 `async fn`。

**测试通道和任务之间的通信**：

通道（channel）是快递传送带：一头送，一头收。这个测试测的是最经典的**生产者—消费者**模式：一个任务往传送带上放（生产者），另一头从传送带上取（消费者）。

```rust
// ============================================================================
// 测试“生产者—消费者”模式：spawn 一个生产者任务负责往通道里发数据，
// 测试函数自己当消费者，在另一头收。
// 通道是怎么关上的：发送端被 Drop（扔掉）——tx 一出作用域，rx.recv() 就会收到 None。
// ============================================================================

#[tokio::test]
async fn test_producer_consumer() {
    let (tx, mut rx) = tokio::sync::mpsc::channel(10); // 传送带上有 10 个格子（缓冲区容量 10）

    tokio::spawn(async move {
        for i in 0..5 {
            tx.send(i).await.unwrap(); // → 依次发出 0, 1, 2, 3, 4
        }
        // 走到这儿，tx 被 Drop——通道关上了，另一头的 rx.recv() 会收到 None
    });

    let mut received = Vec::new();
    while let Some(val) = rx.recv().await { // → 每次收一个值
        received.push(val);
    } // 通道关了，循环结束

    assert_eq!(received, vec![0, 1, 2, 3, 4]);
}
```

> **📖 名词解释**
> - **生产者—消费者模式（producer-consumer）**：一头只管往传送带上放（生产者），另一头只管从传送带上取（消费者），两头互不见面。
> - **`tx` / `rx`**：tx 是 transmit（发送），rx 是 receive（接收）的缩写。`tx` 是“放东西的那一头”，`rx` 是“取东西的那一头”。
> - **`None`**：`Option` 盒子里什么都没有。对 `rx.recv()` 来说，收到 `None` 就表示“通道关了，不会再有东西来了”。
> - **`while let`**：一边取、一边判断的循环写法：取出来的是 `Some(...)` 就继续转，变成 `None` 就停。

| 测试模式 | 什么时候用 | 关键工具 |
|-------------|-------------|----------|
| `#[tokio::test]` | 所有异步测试 | `tokio = { features = ["macros", "rt"] }` |
| `time::pause()` | 测超时、重试、周期任务 | `tokio::time::pause()` |
| trait 模拟（找替身） | 不碰 I/O 也能测业务逻辑 | 泛型 `<S: Storage>` |
| `current_thread` flavor | 测 `!Send` 类型，或者要固定的先后顺序 | `#[tokio::test(flavor = "current_thread")]` |
| `multi_thread` flavor | 测竞态条件 | `#[tokio::test(flavor = "multi_thread")]` |

> **📖 名词解释**
> - **业务逻辑**：一个程序真正要办的正事，比如“算出该收多少钱”。它不包括和外面打交道的部分（I/O）。
> - **竞态条件（race condition）**：几件事同时进行时，谁先谁后会改变最后的结果。
> - **`macros` / `rt`**：`tokio` 的两个功能开关。`macros` 让 `#[tokio::test]` 这类标注能用；`rt` 是运行时本体。表里的写法，就是给 `tokio` 打开这两个开关。

> **要点——常见陷阱**
> - 永远不要阻塞执行器——占 CPU 的计算活，还有会卡住线程的同步活，交给 `spawn_blocking`
> - 千万别把 `MutexGuard`（手里的钥匙）带过 `.await`——要么缩小锁的作用域，要么改用 `tokio::sync::Mutex`
> - 取消操作会立刻把 Future 扔掉——对其中一部分操作，要用“取消安全”的写法
> - 调试异步代码，用 `tokio-console` 和 `#[tracing::instrument]`
> - 测试异步代码，用 `#[tokio::test]` 和 `time::pause()`，这样时间的先后是确定的

> **另请参阅：** [第 8 章 — Tokio 深入探讨](ch08-tokio-deep-dive.md) 讲同步原语（几个任务共用数据时防止打架的工具）；[第 13 章 — 生产模式](ch13-production-patterns.md) 讲优雅关机和结构化并发

***
