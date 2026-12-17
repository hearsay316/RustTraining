# 总结与参考卡片

恭喜你，这是全书的最后一章。这一章不讲新知识，它是一张**小抄**：把前面学过的要点压缩成几张表和三棵“决策树”，写代码时忘了怎么写，就翻回来查。表里有不认识的词没关系，每张表下面都有小词典。

> **📖 先认识几个词**（这一章会反复出现）
> - **Future**：取餐小票，代表“将来才会有结果的事”。
> - **poll（轮询）**：催单，问 Future 一句“好了吗？”
> - **执行器 / 运行时（Executor / Runtime）**：负责催单的服务台，不停推动异步任务往前走。
> - **Waker**：取餐呼叫铃。事情有进展时按铃，叫执行器再来问。
> - **状态机**：进度记录册，记着做到第几步、每一步的中间结果。
> - **Pin**：把东西钉在原地，不许它搬家。
> - **通道（channel）**：快递传送带，一头送、一头收。

## 快速参考卡片

### 异步（async）心智模型

“心智模型”就是你脑子里对一件事的想象图。下面这张图把全书的核心串成一条线，从上往下看：

```text
// ============================================================================
// 异步 Rust 的核心抽象链：从语法糖到底层机制
// ============================================================================
// async fn  → 编译器生成状态机（enum），每个 .await 点 = 一个状态变体
// .await    → 展开为 poll() 调用，检查内层 Future 是否就绪
// 执行器（executor）    → 核心循环：poll 顶层 Future → Pending 则休眠 → Waker 唤醒后重新 poll
// Waker     → 就绪通知机制："嘿执行器，我准备好被 poll 了"
// Pin       → 内存固定保证："我承诺不会被移动到其他地址"
┌─────────────────────────────────────────────────────┐
│  async fn → State Machine (enum) → impl Future     │
│  .await   → poll() the inner future                 │
│  executor → loop { poll(); sleep_until_woken(); }   │
│  waker    → "hey executor, poll me again"           │
│  Pin      → "promise I won't move in memory"        │
└─────────────────────────────────────────────────────┘
```

中间的方框是上面五行注释的英文版。用快餐店的比方串一遍：

> **💡 用快餐店把这张图串起来**
> 你写的 `async fn` 是一张“做订单的流程单”。它是一种**语法糖**（写起来省事的简写），编译器会把它改写成一本进度记录册（状态机），每个停下来等出餐的 `.await` 点，就是记录册里的一种情况。
> 执行器（服务台）照着 `.await` 去问里面那张小票：“好了吗？”这一问就是 `poll()`。答“好了”就翻下一页；答“还没好”（`Pending`）就去休息，等后厨按呼叫铃（Waker）再回来重新问。
> 记录册一直放在固定位置，谁也不许挪。这就是 Pin 的承诺：不会被搬到内存里的另一个地址（位置编号）去。

### 常见模式速查表

想做什么，就用右边的工具。`tokio` 是最流行的 Rust 异步运行时。

| 目标 | 使用 |
|------|-----|
| 同时运行两个 Future | `tokio::join!(a, b)` |
| 竞速两个 Future | `tokio::select! { ... }` |
| 生成后台任务 | `tokio::spawn(async { ... })` |
| 异步执行阻塞代码 | `tokio::task::spawn_blocking(\|\| { ... })` |
| 限制并发数 | ` Semaphore::new(N)` |
| 收集大量任务结果 | `JoinSet` |
| 跨任务共享状态 | `Arc<Mutex<T>>` 或 channel |
| 优雅关闭（graceful shutdown） | `watch::channel` + `select!` |
| 一次处理 N 个 Stream 元素 | `.buffer_unordered(N)` |
| 为 Future 加超时 | `tokio::time::timeout(dur, fut)` |
| 带退避的重试 | 自定义组合器（参见第 13 章） |

> **📖 表里的词**
> - **竞速**：让两个 Future 赛跑。
> - **`tokio::join!`**：两个都做完才往下走。**`tokio::select!`**：谁先做完先处理谁，其余的不再等（被取消）。
> - **`tokio::spawn`**：把任务交给后台去跑。**阻塞（blocking）**：一件事占着工人（线程）不撒手，别的任务只能干等；`spawn_blocking` 把这种活交给专门的工人。
> - **`Semaphore`（信号量）**：一叠 N 张的号码牌，拿到牌的任务才能同时干活，做完再还回去。
> - **`JoinSet`**：一只篮子，装着很多后台任务的凭证，哪个先完成先取出哪个。
> - **优雅关闭**：不硬掐掉任务，而是举一块“该收工了”的牌子，让它把手头的活干完再退出。
> - **Stream**：异步世界里的传送带，元素一个接一个送来。
> - **超时**：等太久就不等了。`dur` 是愿意等的时长，`fut` 是要等的 Future。
> - **退避（backoff）重试**：失败了再试，每失败一次就把等待时间拉长一点。**组合器**是把小 Future 拼成大 Future 的工具，这种重试要自己写一个。

### Pin 快速参考：怎么把 Future 钉在原地

为什么要钉？有的 Future 内部会“自己指向自己”（叫**自引用结构体**），一搬家，指向就错了。

| 场景 | 使用 |
|-----------|-----|
| 堆上 Pin 一个 Future | `Box::pin(fut)` |
| 栈上 Pin 一个 Future | `tokio::pin!(fut)` |
| Pin 一个 `Unpin` 类型 | `Pin::new(&mut val)` — 安全、零开销 |
| 返回固定 trait 对象 | `-> Pin<Box<dyn Future<Output = T> + Send>>` |

> **📖 表里的词**
> - **栈 / 堆**：栈是手边的文具盒，拿取快、空间小、用完即收；堆是仓库，空间大，但要登记、找起来慢一点。
> - **`Box::pin(fut)`**：把 Future 装进收纳盒（`Box` 是一种智能指针），搬进仓库（堆），再钉住。
> - **`tokio::pin!(fut)`**：Future 留在文具盒（栈）里，原地钉住。
> - **`Unpin`**：一种“随便搬家也没关系”的标记。带着它的类型不怕挪动，所以能用最直接的 `Pin::new`，安全，而且一点性能都不多花。
> - **trait 对象 / `Send`**：只说“它是取餐小票”、不说具体是哪一种小票的盒子（`dyn Future`）就是 trait 对象；`Send` 表示它可以放心地交给别的工人（线程）带走。

### 通道（Channel）选型指南

| Channel | 生产者 | 消费者 | 传递值 | 适用场景 |
|---------|-----------|-----------|--------|----------|
| `mpsc` | N | 1 | Stream 顺序 | 工作队列、事件总线 |
| `oneshot` | 1 | 1 | 单个值 | 请求/响应、完成通知 |
| `broadcast` | N | N | 每个接收者收到所有值 | 扇出通知、关闭信号 |
| `watch` | 1 | N | 仅保留最新值 | 配置更新、健康状态 |

> **📖 表里的词**
> - **生产者 / 消费者**：往传送带上放东西的人 / 取东西的人。**N** 是可以有很多个，**1** 是只能有一个。
> - **`mpsc`**：多个生产者、一个消费者，好比出餐台，几个厨师都能放菜，只有一个服务员来端。
> - **`oneshot`**：一次性信封，只装一件东西。
> - **`broadcast`**（广播）：每个接收者都收到全部的值，好比店里喊“今天打烊了”，每位顾客都听得见。
> - **`watch`**（观察）：公告板，只保留最新的一条，晚来的人只看得到最新的值。
> - **适用场景**：工作队列是一堆活排队等人领；事件总线是各种“发生了什么事”的消息都走这一条通道；扇出通知是同一份通知发给很多人。

### 互斥锁（Mutex）选型指南

`Mutex` 像一间一次只能进一个人的房间：进去拿钥匙（加锁），出来还钥匙（解锁）。选哪一种，只看你拿着钥匙时会不会停下来等 `.await`：

| Mutex | 适用场景 |
|-------|----------|
| `std::sync::Mutex` | 锁持有时间极短，绝不会跨越 `.await` |
| `tokio::sync::Mutex` | 锁必须跨越 `.await` 点 |
| `parking_lot::Mutex` | 高竞争、无 `.await`、追求极致性能 |
| `tokio::sync::RwLock` | 读多写少，锁跨越 `.await` |

> **📖 表里的词**
> - **持有锁**：钥匙在你手里。**跨越 `.await`**：钥匙还攥着，你却停下来等别的事了，这时房间一直锁着。
> - **`std::sync::Mutex`**：Rust 自带的锁（`std` 是标准库），适合拿一下就还。
> - **`tokio::sync::Mutex`**：异步版的锁，连“拿钥匙”这个动作都可以等，所以能跨越 `.await`。
> - **`parking_lot`**：一个专门做高性能锁的第三方库。**高竞争**指很多工人抢同一把钥匙。
> - **`RwLock`（读写锁）**：只读钥匙可以很多人同时拿，可写钥匙同一时刻只能有一个人拿。**读多写少**就是看的人多、改的人少。

### 决策快速参考：三棵决策树

“决策树”就像商场里的指示牌：从最上面的问句出发，顺着分支往下走，走到哪条就用哪条。下半部分的英文是三句问话：需要并发吗？选哪个运行时？同时跑的 Future 交给谁管？

```text
// ============================================================================
// 异步 Rust 技术选型决策树
// ============================================================================
// 并发的类型：
//   I/O 密集型 → async/await（千万级并发连接，不阻塞线程）
//   CPU 密集型 → rayon / std::thread（充分利用多核计算）
//   混合型     → spawn_blocking 处理 CPU 部分，其余走 async
//
// 运行时（runtime）选择：
//   tokio    → 服务端应用首选，生态最完善
//   futures  → 库代码，运行时无关（不绑定特定运行时）
//   embassy  → 嵌入式 / no_std 环境
//   smol     → 最小化依赖，适合简单场景
//
// 并发 Future 管理：
//   tokio::spawn     → 'static + Send（可跨线程调度，最灵活）
//   LocalSet         → 'static + !Send（单线程，适合 !Send 类型）
//   FuturesUnordered → 非 'static（借用局部变量，无法 spawn）
//   JoinSet          → 需要追踪/取消任务（比 Vec<JoinHandle> 更高效）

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

> **📖 决策树里的词**
> - **I/O 密集型**：“等别人”型，大部分时间在等网络、等文件、等数据库。**CPU 密集型**：“埋头算”型，大部分时间在自己算：压缩、解析、加密。**混合型**：两种都有。
> - **`rayon`**：帮你自动把计算分给多个线程的工具库。**`std::thread`**：Rust 自带的普通线程。
> - **生态最完善**：周边的工具和库最多，资料也好找。
> - **运行时无关（runtime-agnostic）**：不绑定某一个运行时，用谁都行。`futures` 就是这样一套工具，适合写给别人用的库代码。
> - **嵌入式 / `no_std`**：小型电子设备上的程序，设备太小，装不下 Rust 的标准库。`embassy` 就是为它准备的运行时。
> - **`smol`**：依赖极少的运行时，适合简单场景。
> - **`'static`**：Future 用到的东西都归它自己，不向别人借任何“活得不够久”的东西。
> - **`Send` / `!Send`**：能不能交给别的工人带走，`!Send` 就是“不能”。**`LocalSet`**：一块“只在一个线程上干活”的区域，所以 `!Send` 的类型也能用。
> - **`FuturesUnordered`**：一只篮子，装一堆 Future，哪个先做好先出哪个。它不要求 `'static`，可以借用局部变量，但也因此没法用 `spawn` 送去后台。

### 常见错误消息与修复方法

报错时先查下表，看“它在说什么”，再看怎么修：

| 错误 | 原因 | 修复方法 |
|-------|-------|-----|
| `future is not Send` | 在 `.await` 点持有 `!Send` 值 | 调整作用域，让 `!Send` 值在 `.await` 之前 drop，或使用 `current_thread` 运行时 |
| `borrowed value does not live long enough` | `tokio::spawn` 要求 `'static` 生命周期 | 使用 `Arc`、`clone()` 或将非 'static Future 放入 `FuturesUnordered` |
| `the trait Future is not implemented for ()` | 遗漏了 `.await` | 对异步函数调用添加 `.await` |
| `poll` 中 `cannot borrow as mutable` | 自引用结构体的借用冲突 | 正确使用 `Pin<&mut Self>`（参见第 4 章） |
| 程序静默挂起 | 忘记调用 `waker.wake()` | 确保每个 `Pending` 路径都注册了 Waker 并在就绪时触发 |

> **📖 这些报错在说什么**
> - **`future is not Send`**：“这个 Future 不能交给别的线程。”**作用域**是一个变量存在的范围（一对花括号里面），出了范围，变量就被 **drop**（扔掉）。`current_thread` 运行时让所有任务都在同一个线程上跑。
> - **`borrowed value does not live long enough`**：“你借来的东西活得不够久。”送去后台的任务可能跑很久，所以 `tokio::spawn` 要求它不借用外面活不久的东西。
> - **`the trait Future is not implemented for ()`**：“`()` 不会做 Future 清单上的事。”`()` 叫空元组，表示“什么值都没有”。
> - **`cannot borrow as mutable`**：“不能可写借用。”
> - **程序静默挂起**：卡住不动，也不报错。原因是忘了按呼叫铃。**路径**就是代码里的一条分支。

### 延伸阅读

| 资源 | 推荐理由 |
|----------|-----|
| [Tokio 教程](https://tokio.rs/tokio/tutorial) | 官方实践指南——适合第一个项目入手 |
| [异步书（官方）](https://rust-lang.github.io/async-book/) | 涵盖语言级别的 `Future`、`Pin`、`Stream` |
| [Jon Gjengset — Crust of Rust: async/await](https://www.youtube.com/watch?v=ThjvMReOXYM) | 通过实时编码深入内部原理，2 小时深度讲解 |
| [Alice Ryhl — Tokio Actor 模式](https://ryhl.io/blog/actors-with-tokio/) | 有状态服务的生产级架构模式 |
| [Without Boats — Pin、Unpin，以及为什么 Rust 需要它们](https://without.boats/blog/pin/) | 语言设计者的原始动机与设计考量 |
| [Tokio mini-redis](https://github.com/tokio-rs/mini-redis) | 完整的异步 Rust 项目——研究级生产代码 |
| [Tower 文档](https://docs.rs/tower) | axum、tonic、hyper 等框架使用的中间件/服务架构 |

> **📖 表里的词**
> - **Actor 模式**：让几个“小演员”各管好自己的东西，只靠传消息配合。**有状态服务**：要记住之前发生的事（比如谁登录了）的服务。**生产级**：真正上线给大家用的水准。
> - **中间件**：夹在“收到请求”和“给出回应”中间的处理环节，比如记日志、检查权限。

到这里，这本培训指南就全部讲完了。以后忘了哪个工具怎么用，回到这一章查一查就行。

***

*异步 Rust 培训指南到此结束*
