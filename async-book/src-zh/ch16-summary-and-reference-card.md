# 总结与参考卡片

恭喜你，正文到这里就学完了。这一章不讲新知识，它是一张**小抄**：把前面学过的要点压缩成几张表和三棵“决策树”，写代码时忘了怎么写，就翻回来查。表里有不认识的词没关系，每张表下面都有小词典。

> **📖 名词解释**（这一章会反复出现）
> - **异步（async）**：发起一件事之后，不站在原地干等，等它有结果了再回来处理。
> - **Future**：取餐小票，代表“将来才会有结果的事”。
> - **poll（轮询，通俗地说就是催单）**：拿着 Future 问一句“好了吗？”
> - **执行器（executor）**：负责催单的服务台，不停地推动异步任务往前走。
> - **运行时（runtime）**：像 `tokio` 这样的软件，一整套帮你跑异步程序，执行器是它的核心。
> - **Waker**：取餐呼叫铃。事情有进展时按铃，叫执行器再来问。
> - **状态机**：进度记录册，记着做到第几步、每一步的中间结果。
> - **Pin**：把东西钉在原地，不许它搬家。
> - **通道（channel）**：快递传送带，一头送、一头收。

## 快速参考卡片

### 异步（async）心智模型

“心智模型”就是你脑子里对一件事的想象图。下面这张图把全书的核心串成一条线，从上往下看：

```text
┌─────────────────────────────────────────────────────┐
│  async fn → State Machine (enum) → impl Future     │
│  .await   → poll() the inner future                 │
│  executor → loop { poll(); sleep_until_woken(); }   │
│  waker    → "hey executor, poll me again"           │
│  Pin      → "promise I won't move in memory"        │
└─────────────────────────────────────────────────────┘
```

方框里是英文，五行用中文说一遍：

1. `async fn` 会被编译器改写成一个状态机（一个枚举，也就是“多选一”的盒子），它本身就是一个 Future；每个 `.await` 点是其中的一种情况。
2. `.await` 展开后，是一次对里层 Future 的 `poll()` 调用：问它做好了没有。
3. 执行器一直在循环：催一下 Future（poll），没好就休息，等 Waker 叫醒了再来催。
4. Waker 是通知执行器的办法，意思是：“执行器，可以再催我了。”
5. Pin 是一个内存（程序跑起来以后放数据的地方）里的保证：“我承诺不搬家。”

再用快餐店的比方，把这张图串一遍。

> **💡 生活比喻**（用快餐店把这张图串起来）
> 你调用 `async fn`，拿到手的不是做好的饭，而是一张取餐小票。这张票其实是一本进度记录册。
> 服务台拿着小票去问后厨：“好了吗？”答“好了”，就翻到下一页接着做；答“还没好”，服务台就先去休息，等后厨按了呼叫铃，再回来接着问。这本记录册从头到尾钉在桌上，谁也不许挪。
>
> 对应到程序里：取餐小票是 Future；问“好了吗”是 poll；服务台是执行器；呼叫铃是 Waker；进度记录册是状态机；钉在桌上是 Pin。

### 常见模式速查表

想做什么，就用右边的工具。它们大多来自最流行的 Rust 运行时 `tokio`。

| 目标 | 使用 |
|------|-----|
| 同时运行两个 Future | `tokio::join!(a, b)` |
| 让两个 Future 竞速（赛跑） | `tokio::select! { ... }` |
| 开一个后台任务 | `tokio::spawn(async { ... })` |
| 在异步代码里跑会阻塞的代码 | `tokio::task::spawn_blocking(\|\| { ... })` |
| 限制并发数 | `Semaphore::new(N)` |
| 收齐很多任务的结果 | `JoinSet` |
| 几个任务共享数据 | `Arc<Mutex<T>>` 或 channel |
| 优雅关闭（graceful shutdown） | `watch::channel` + `select!` |
| 一次同时处理 N 个 Stream 元素 | `.buffer_unordered(N)` |
| 给 Future 加超时 | `tokio::time::timeout(dur, fut)` |
| 带退避的重试 | 自定义组合器（参见第 13 章） |

> **📖 名词解释**（表里的词）
> - **并发（concurrency）**：同时推进好几件事。**`Semaphore`（信号量）**：一叠 N 张通行证，拿到通行证的任务才能同时干活，做完再还回去。
> - **`tokio::join!`**：两个都做完才往下走。**`tokio::select!`**：谁先做完就先用谁的结果，其余的不再等（被取消）。
> - **`tokio::spawn`**：把任务交给后台去跑。**阻塞（blocking）**：一件事占着工人（线程）不撒手，别的任务只能干等；`spawn_blocking` 把这种活交给专门的线程去干。
> - **`JoinSet`**：一只篮子，装着很多后台任务的遥控器。遥控器能等任务的结果，也能叫任务停下；哪个任务先完成，就先取出哪个的结果。
> - **共享状态**：几个任务都要读写的同一份数据。**`Arc<Mutex<T>>`**：几个人共用一份数据（`Arc`），外面锁一间“一次只能进一个人”的房间（`Mutex`）；也可以改用通道（channel）把数据传过去。
> - **优雅关闭（graceful shutdown）**：先把手上的事做完，再退出。做法是用 `watch::channel` 通知大家“该收工了”，再用 `select!` 一边干活、一边听通知。
> - **Stream（流）**：异步版的迭代器，元素一个接一个送来。`.buffer_unordered(N)`：一次最多同时处理 N 个元素，谁先做完先交出谁。
> - **超时**：等太久就不等了。`dur` 是愿意等的时长，`fut` 是要等的 Future。
> - **退避（backoff）重试**：失败了再试，每失败一次就把等待时间拉长一点。**组合器**是把小 Future 拼成大 Future 的工具，这种重试要自己写一个。

### Pin 快速参考：怎么把 Future 钉在原地

为什么要钉？有的 Future 内部会“自己指向自己”（叫**自引用结构体**），一搬家，指向就错了。

| 场景 | 使用 |
|-----------|-----|
| 把 Future 钉在堆上 | `Box::pin(fut)` |
| 把 Future 钉在栈上 | `tokio::pin!(fut)` |
| 钉住一个 `Unpin` 类型 | `Pin::new(&mut val)` — 安全、零开销 |
| 返回钉住的 trait 对象 | `-> Pin<Box<dyn Future<Output = T> + Send>>` |

> **📖 名词解释**（表里的词）
> - **栈 / 堆**：栈是手边的文具盒，拿取快、空间小、用完即收；堆是仓库，空间大，但要登记、找起来慢一点。
> - **`Box::pin(fut)`**：把 Future 装进收纳盒（`Box` 是一种智能指针），搬进仓库（堆），再钉住。
> - **`tokio::pin!(fut)`**：Future 留在文具盒（栈）里，原地钉住。
> - **`Unpin`**：一张“随便搬，没事”的标签。带着它的类型不怕搬家，所以可以用最直接的 `Pin::new`：安全，也不多花一点性能。
> - **trait 对象 / `Send`**：只说“它是取餐小票”、不说具体是哪一种小票的盒子（`dyn Future`），就是 trait 对象；`Send` 是一张标签，意思是“可以放心交给别的线程去用”。所以最后一行就是：返回一个钉在堆上、能交给别的线程的 Future。

### 通道（Channel）怎么选

| 通道 | 生产者 | 消费者 | 传递值 | 适用场景 |
|---------|-----------|-----------|--------|----------|
| `mpsc` | N | 1 | 一串按顺序来的值（Stream） | 工作队列、事件总线 |
| `oneshot` | 1 | 1 | 单个值 | 请求/响应、完成通知 |
| `broadcast` | N | N | 每个接收者收到所有值 | 扇出通知、关闭信号 |
| `watch` | 1 | N | 只保留最新的值 | 配置更新、健康状态 |

> **📖 名词解释**（表里的词）
> - **生产者 / 消费者**：往传送带上放东西的人 / 取东西的人。**N** 是可以有很多个，**1** 是只能有一个。
> - **`mpsc`**：多个生产者、一个消费者，好比出餐台，几个厨师都能放菜，只有一个服务员来端。
> - **`oneshot`**：一次性信封，只装一件东西。
> - **`broadcast`**（广播）：每个接收者都收到全部的值，好比店里喊“今天打烊了”，每位顾客都听得见。
> - **`watch`**（观察）：公告板，只保留最新的一条，晚来的人只看得到最新的值。
> - **适用场景**：工作队列是一堆活排队等人领；事件总线是各种“发生了什么事”的消息都走这一条通道；扇出通知是同一份通知发给很多人；请求/响应是一问一答；配置更新是改程序的设置；健康状态是“程序现在还正常吗”。

### 互斥锁（Mutex）怎么选

`Mutex` 像一间一次只能进一个人的房间：进去拿钥匙（加锁），出来还钥匙（解锁）。选哪一种，只看一件事：拿着钥匙的时候，你会不会停下来等 `.await`。

| Mutex | 适用场景 |
|-------|----------|
| `std::sync::Mutex` | 锁只拿一小会儿，从不跨越 `.await` |
| `tokio::sync::Mutex` | 必须拿着锁跨越 `.await` |
| `parking_lot::Mutex` | 高竞争、没有 `.await`、对性能要求高 |
| `tokio::sync::RwLock` | 看的人多、改的人少，锁要跨越 `.await` |

> **📖 名词解释**（表里的词）
> - **加锁 / 解锁**：拿钥匙 / 还钥匙。**跨越 `.await`**：钥匙还攥着，你却停下来等别的事了，这时房间一直锁着。
> - **`std::sync::Mutex`**：Rust 自带的锁（`std` 是标准库）。
> - **`tokio::sync::Mutex`**：异步版的锁，连“拿钥匙”这个动作都可以等，所以能拿着它跨越 `.await`。
> - **`parking_lot`**：一个第三方库，做的是速度更快的锁。**高竞争**：很多工人抢同一把钥匙。
> - **`RwLock`（读写锁）**：把“看”和“改”分开的房间：看的人可以同时进很多个，要改就只能一个人进去。

### 决策快速参考：三棵决策树

“决策树”就像商场里的指示牌：从最上面的问句出发，顺着分支往下走，走到哪条就用哪条。下面是三棵树：

```text
Need concurrency?
├── I/O-bound → async/await
├── CPU-bound → rayon / std::thread
└── Mixed → spawn_blocking for CPU parts

Choosing runtime?
├── Server app → tokio
├── Library → runtime-agnostic (futures crate)
├── Embedded → embassy
└── Minimal → smol

Need concurrent futures?
├── Can be 'static + Send → tokio::spawn
├── Can be 'static + !Send → LocalSet
├── Can't be 'static → FuturesUnordered
└── Need to track/abort → JoinSet
```

三棵树是英文的，用中文说一遍：

- **要并发吗？** “等别人”的活用 async/await；“埋头算”的活用 `rayon` 或 `std::thread`；两种都有的，把“埋头算”的那部分交给 `spawn_blocking`。
- **选哪个运行时？** 服务端程序用 `tokio`；写库代码，用不绑定运行时的 `futures`；嵌入式设备用 `embassy`；只想要最精简的，用 `smol`。
- **同时跑的 Future 交给谁管？** 能满足 `'static + Send` 的，交给 `tokio::spawn`；`'static` 但 `!Send` 的，放进 `LocalSet`；做不到 `'static`（要借用局部变量）的，用 `FuturesUnordered`；要逐个追踪、叫停的，用 `JoinSet`。

> **📖 名词解释**（决策树里的词）
> - **I/O 密集型**：“等别人”型，大部分时间在等网络、等文件、等数据库。**CPU 密集型**：“埋头算”型，大部分时间在自己算：压缩、解析、加密。**混合型**：两种都有。
> - **`rayon`**：帮你自动把计算分给多个线程的工具库。**`std::thread`**：Rust 自带的普通线程。
> - **服务端程序**：一直在运行、等人来请求的程序，比如网站的服务器。
> - **运行时无关（runtime-agnostic）**：不绑定某一个运行时，用谁都行。`futures` 就是这样一套工具，适合写库给别人用。
> - **嵌入式**：藏在电器、玩具、手表里的小电脑（微控制器），内存很小，一般没有完整的操作系统。这种用不上 Rust 标准库的环境叫 `no_std`。`embassy` 就是为它准备的运行时。
> - **`smol`**：极简的运行时，自带的东西很少。
> - **`'static`**：Future 用到的东西都归它自己，不向别人借任何“活得不够久”的东西。
> - **`Send` / `!Send`**：能不能交给别的线程，`!Send` 就是“不能”。**`LocalSet`**：只在一个线程上干活的区域，所以 `!Send` 的类型也能用。
> - **`tokio::spawn`、`spawn_blocking`**：前面讲过：交给后台去跑；把会阻塞的活交给专门的线程。
> - **`JoinSet`**：一只篮子，装着很多后台任务的遥控器。任务已经送到后台了，你用篮子逐个追踪、叫停。
> - **`FuturesUnordered`**：一组 Future 放在一起，不送去后台，留在当前任务里由你自己催，谁先做完就先交出谁。它不要求 `'static`，可以借用局部变量；代价是手里没有遥控器。

### 常见错误消息与修复方法

报错时先查下表，看“它在说什么”，再看怎么修：

| 错误 | 原因 | 修复方法 |
|-------|-------|-----|
| `future is not Send` | 拿着 `!Send` 值跨越 `.await` | 调整作用域，让 `!Send` 值在 `.await` 之前 drop，或者改用 `current_thread` 运行时 |
| `borrowed value does not live long enough` | `tokio::spawn` 要求 `'static` 生命周期 | 用 `Arc`、`clone()`，或者改用 `FuturesUnordered` |
| `the trait Future is not implemented for ()` | 遗漏了 `.await` | 给异步函数的调用补上 `.await` |
| `poll` 中 `cannot borrow as mutable` | 自引用结构体的借用冲突 | 正确使用 `Pin<&mut Self>`（参见第 4 章） |
| 程序一直卡着，也不报错 | 忘记调用 `waker.wake()` | 保证每条返回 `Pending` 的路径都登记了 Waker，并在准备好时触发它 |

> **📖 名词解释**（这些报错在说什么）
> - **`future is not Send`**：“这个 Future 不能交给别的线程。”**作用域**是一个变量存在的范围（一对花括号里面），出了范围，变量就被 **drop**（扔掉）。`current_thread` 运行时让所有任务都在同一个线程上跑。
> - **`borrowed value does not live long enough`**：“你借来的东西活得不够久。”送去后台的任务可能跑很久，所以 `tokio::spawn` 要求它满足 `'static`，不借用外面活不久的东西。修法里，`clone()` 是复制一份，`Arc` 是前面表里讲过的共用数据的办法。
> - **`the trait Future is not implemented for ()`**：“`()` 不会做 Future 清单上的事。”`()` 叫空元组，表示“什么值都没有”。
> - **`cannot borrow as mutable`**：“不能可写借用。”可写借用（`&mut`）就是借来改东西。原因栏的**自引用结构体**，指内部“自己指向自己”的结构。修法里的 `Self` 指这个 Future 自己，完整写法见第 4 章。
> - **程序一直卡着**：原因是忘了调用 `waker.wake()`，也就是忘了按呼叫铃。**路径**是代码里的一条分支；返回 `Pending` 就是 Future 回答“还没好”。

### 延伸阅读

| 资源 | 推荐理由 |
|----------|-----|
| [Tokio 教程](https://tokio.rs/tokio/tutorial) | 官方的动手教程，做第一个项目时看最合适 |
| [异步书（官方）](https://rust-lang.github.io/async-book/) | 从语言层面讲 `Future`、`Pin`、`Stream` |
| [Jon Gjengset — Crust of Rust: async/await](https://www.youtube.com/watch?v=ThjvMReOXYM) | 2 小时的深度视频，边现场写代码边讲内部原理 |
| [Alice Ryhl — Tokio Actor 模式](https://ryhl.io/blog/actors-with-tokio/) | 有状态服务的生产级架构模式 |
| [Without Boats — Pin、Unpin，以及为什么 Rust 需要它们](https://without.boats/blog/pin/) | 语言设计者讲当初为什么要这样设计 |
| [Tokio mini-redis](https://github.com/tokio-rs/mini-redis) | 一个完整的异步 Rust 项目，代码质量高，值得当范本读 |
| [Tower 文档](https://docs.rs/tower) | axum、tonic、hyper 都在用的中间件/服务架构 |

> **📖 名词解释**（表里的词）
> - **语言层面**：讲的是 Rust 语言本身的规定，不涉及 `tokio` 这类运行时。
> - **架构模式**：搭一个程序的整体套路。**生产级**：真正上线给大家用的水准。**有状态服务**：要记住之前发生的事（比如谁登录了）的服务。
> - **Actor 模式**：程序拆成几个“小演员”，各管好自己的东西，只靠传消息配合。
> - **`mini-redis`**：`tokio` 团队的示例项目，照着 Redis（一种数据库软件）做的简化版。
> - **`Tower`**：一个 Rust 库，提供搭网络服务用的现成零件。**中间件 / 服务架构**：网络服务就是“收请求、给回应”的程序；中间件是夹在收和给中间的处理环节，比如记日志、检查权限。

***

*异步 Rust 培训指南到此结束*
