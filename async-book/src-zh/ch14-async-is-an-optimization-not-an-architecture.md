# 14. 异步（async）是一种优化，而不是一种架构

> **你将学到什么：**
> - 为什么异步常常会“污染”整个代码库——以及为什么这是设计上的缺陷，而不是什么好特性
> - “同步核心，异步外壳”这种写法，它能让大部分代码照样好测试、好调试
> - 怎么应对那个难办的情况：逻辑*本身*也需要 I/O
> - `spawn_blocking` 什么时候是解决方法，什么时候只是“症状”
> - 什么时候，异步真正属于你的核心逻辑
> - 为什么“同步优先”的库，比“异步优先”的库更可组合

> **📖 名词解释**
> - **代码库（codebase）**：一个项目的全部代码。
> - **I/O**：输入和输出，程序跟外面打交道的动作，比如查数据库、发网络请求、读文件。
> - **可组合（composable）**：容易跟别的零件拼在一起用，像积木那样。

前面 13 章，你一直在学怎么用异步 Rust。现在，到了本书最想告诉你的一句话：**大部分代码不应该是异步的。**

> **💡 生活比喻**
> 家里买了一台厨师机（会自动揉面的厨房机器），揉面又快又省力。可你不会因为它好用，连炒鸡蛋、煮汤都搬它出来：大多数菜，一口普通的锅就够了。厨师机只是让“揉面”更省力的小工具，厨房怎么布置、一顿饭怎么安排，跟它无关。
>
> 对应到程序里：厨师机就是异步，一种**优化（optimization）**：让某个环节更省、更快，但不是哪里都得用。“厨房怎么布置、一顿饭怎么安排”则是**架构（architecture）**：整个程序怎么分块、怎么搭起来。

## 函数着色（function coloring）问题

先打个比方。

> **💡 生活比喻**
> 把函数想成积木。同步函数是白积木，异步函数是红积木。红积木搭在谁上面都行，白积木却只能搭在白积木上。所以，只要有一块积木被涂成了红色，所有搭在它上面的积木都得跟着涂红。一块传一块，一直传到最顶上。
>
> 对应到程序里：积木是函数；“涂红”是把函数改成 `async`（异步）；“搭在上面”是“调用它”。一摞搭起来的积木，就是**调用链（call chain）**：A 调用 B，B 调用 C，一环扣一环。

Bob Nystrom 写过一篇文章，叫[《你的函数是什么颜色？》](https://journal.stuffwithstuff.com/2015/02/01/what-color-is-your-function/)。它指出了核心问题：**异步函数可以调用同步函数，但同步函数不能调用异步函数。** 所以，一旦有一个函数变成了异步，调用链上排在它上面的所有东西，都只好跟着变成异步。

在 Rust 里，这个问题比在 C# 或 JavaScript 里**更糟糕**。因为异步不光改变了函数签名（一个函数收哪些参数、返回什么），还会改变类型：

| 同步写法 | 对应的异步写法 | 为什么不一样 |
|---|---|---|
| `fn process(&self)` | `async fn process(&self)` | 调用者也必须是异步的 |
| `&mut T` | `Arc<Mutex<T>>` | 用 `spawn` 交给后台的任务，需要 `'static + Send` |
| `std::sync::Mutex` | `tokio::sync::Mutex` | 如果跨 `.await`（拿着锁去等），就得换一种类型 |
| `impl Trait` 返回值 | `impl Future<Output = T> + Send` | 自从有了 RPITIT（Rust 1.75，第 10 章讲过），简单多了，但仍然被“着色” |
| `#[test]` | `#[tokio::test]` | 测试需要运行时 |
| 栈跟踪：5 帧 | 栈跟踪：25 帧 | 有一半是运行时内部的帧 |

> **📖 名词解释**
> - **`Arc` 和 `Mutex` 的组合**：一件大家共用的东西，上面记着“现在有几人在用”，还锁在一间一次只能进一个人的房间里。
> - **`'static`**：生命周期标记。这里的意思是：任务用到的东西得归任务自己所有，不能是短期借来的。
> - **`Send`**：一张标签，写着“这种东西可以交给别的线程”。
> - **`impl Trait` 返回值**：只说“返回的东西会做某个能力清单（trait）上的事”，不写具体是哪种类型。右边是它的异步版：返回一个将来会给出结果的 Future（取餐小票），而且能搬到别的线程。
> - **RPITIT**：第 10 章讲过的写法，Rust 1.75 起可以用，让你能在 trait 里直接写异步方法。
> - **`#[tokio::test]`**：测试函数头上的标注，会先启动 tokio 运行时再跑测试。
> - **栈跟踪（stack trace）**：程序出错时打印的“调用记录”，一层一层写着“谁调用了谁”。一层叫一**帧（frame）**。**运行时内部帧**，就是其中属于运行时自己的那几层，不是你写的代码。

表里的每一行，都是开发者必须做出的决定：要做对，还要一直维护下去。可这些决定跟**业务逻辑**一点关系都没有。

> **📖 名词解释**
> - **业务逻辑（business logic）**：程序真正要办的事，比如“检查订单合不合法”“算出订单价钱”。
> - **Project Loom / 虚拟线程**：Java 的做法。“虚拟线程”是由 Java 自己管理的大量轻量流水线，合用少数几个真正的线程。
> - **零成本**：不多花性能，编译出来的代码和亲手写的高效代码一样快。

业界正在远离这种做法。Java 的 Project Loom（虚拟线程）和 Go 的 goroutine（Go 语言里的“轻量任务”），都能让你照常写同步代码，背后由运行时来复用线程。Rust 选了另一条路：把异步**显式**地写出来（明明白白写在代码里），换来零成本的控制。但控制是有代价的，代价就是更复杂。这笔代价，应该想清楚了再付，而不是稀里糊涂地默认接受。

## “但是线程很昂贵”：一个常见的反对理由

常常听到这样的反驳：“我们需要异步，因为线程很昂贵。”按大多数团队实际面对的规模来说，这句话大部分是错的。

> **💡 生活比喻**
> 一家餐厅，每来一位客人，就先在账本上给他记下“一张长桌”。听着很占地方，对吧？可餐厅并不会真把整张桌子摆出来：客人坐到哪儿，就只在哪儿摆椅子。大多数客人只是坐着等，真正占掉的只有一小角。
>
> 对应到程序里：客人是一个线程；账本上记的“长桌”，是操作系统分给它的**虚拟地址空间**，只是预留的额度，不是真占了的地方；真正摆出来的椅子，才是用掉的**物理内存**。

> **📖 名词解释**
> - **OS 线程**：操作系统直接提供的线程，可以想成一个真正站在那里的工人。
> - **上下文切换（context switch）**：工人“换班”：放下手头的活之前，先把“刚才做到哪了”记下来，再把下一件事的记录装回脑袋。
> - **噪声**：小到根本测不出来的开销。
> - **μs（微秒）**：一秒的一百万分之一。
> - **K**：千。1K 是一千，10K 是一万，100K 是十万。
> - **`std::thread::scope`**：标准库里开线程的工具，会等开出的线程全部干完再往下走。

- **栈内存：** 每个 OS 线程都会预留 8 MB 的虚拟地址空间（这是 Linux 的默认值）。但操作系统只给真正用到的页面（内存的一小格）配上物理内存。大部分线程都闲着，实际只用掉 20–80 KB 的物理内存。
- **上下文切换：** 在现代硬件上，一次大约 1–5 μs。面对 50 个并发请求（同时来了 50 个请求），这点时间只是噪声。要到每秒 100K 次切换，它才变得测得出来。
- **创建成本：** 在 Linux 上，创建一个线程大约要 10–30 μs。用线程池（rayon、`std::thread::scope`）的话，线程造好了反复用，这笔花费平摊下来就等于零。

那么，要多大的规模，异步才“值回”它的复杂性？老实的答案大约是：**1K–10K 个并发连接，而且大部分都在空闲**。这是异步值得付出复杂性的**阈值（threshold）**，也就是一条分界线。到了这个规模，每个连接各占一份栈，才真正算一笔成本；这也正是 `epoll` / `io_uring` 最拿手的范围。`epoll` 和 `io_uring` 是 Linux 操作系统自带的“盯梢工具”：有了它，一个工人就能同时盯住很多条连接，哪条有动静就处理哪条。

- **在这条线以下：** 线程池更简单，调试更快，速度也足够。
- **在这条线以上：** 异步胜出。

而大多数服务，都还到不了这条线。

## 一个难办的例子：逻辑本身也需要 I/O

一个简单的纯函数，比如 `fn add(a: i32, b: i32) -> i32`，显然不需要异步。这个例子没什么可讲的。真正有意思的情况是：业务逻辑*看起来*在半道上非得做 I/O 不可。比如：

- 验证订单的时候，要查库存；
- 定价的时候，要查汇率；
- 处理订单的整条流水线里，要查找客户。

> **📖 名词解释**
> - **纯函数（pure function）**：只做计算的函数。给它同样的输入，就得到同样的输出；中间不读文件、不联网、不查数据库。上面那个相加的函数就是纯函数。
> - **流水线（pipeline）**：一件事按固定的步骤一步步往下走，上一步的结果交给下一步。

来看一个订单处理服务。让异步“无处不在”的版本，写出来看上去很自然：

### 版本 A：异步贯穿整个核心

```rust
// ============================================================================
// 版本 A 的毛病：validate_items、validate_quantities、calculate_pricing、
// Receipt::new 都是纯函数，根本用不着 I/O。可步骤 2（查库存）和
// 步骤 4（查折扣）要 .await，于是整个 process_order 只能写成 async fn，
// 调用链上所有调用它的函数，也只好跟着被“染色”，变成异步。
//
// 后果：想给这些纯函数写单元测试，得用 #[tokio::test]；
// 出错时的栈跟踪里，塞满了运行时自己的帧；
// 这些函数也没法拿到命令行程序（CLI）、WASM（让 Rust 程序在浏览器里跑的技术）
// 或批处理程序里去复用——仅仅因为它们待在异步函数里。
// ============================================================================

// order.rs —— 从头到尾都是 async

pub async fn process_order(order: Order) -> Result<Receipt, OrderError> {
    // 步骤 1：验证——纯业务规则，不做 I/O
    validate_items(&order)?;
    validate_quantities(&order)?;

    // 步骤 2：检查库存 —— 要查数据库（I/O）
    let stock = inventory_client.check(&order.items).await?;
    if !stock.all_available() {
        return Err(OrderError::OutOfStock(stock.missing()));
    }

    // 步骤 3：算价钱 —— 纯计算，没什么要等的；只是人已经在 async 函数里了
    let pricing = calculate_pricing(&order, &stock);

    // 步骤 4：用上折扣 —— 要请求外部服务（I/O）
    let discount = discount_service.lookup(order.customer_id).await?;
    let final_price = pricing.apply_discount(discount);

    // 步骤 5：生成收据，纯函数
    Ok(Receipt::new(order, final_price))
}
```

这段异步代码*乍一看很合理*。它没有滥用 `Arc<Mutex>`，只是按先后顺序一个一个地等。大多数开发者都会这么写，写完就往下走。可你看看发生了什么：`validate_items`、`validate_quantities`、`calculate_pricing` 和 `Receipt::new` 都是纯函数。它们本来跟 I/O 没关系，却被拖进了异步的环境里，原因只有一个：步骤 2 和 4 需要 I/O。结果，整个函数都必须是异步的；测试它需要运行时；调用链上的每个调用者，现在也都被“染了色”。

### 版本 B：同步核心，异步外壳

还有另一种写法：把“决定做什么”和“怎么去拿数据”分开。

> **💡 生活比喻**
> 想象一家小工厂。车间里的老师傅手艺很好，负责判断和加工：检查订单合不合法、算出价钱、开出收据。他有个规矩：只加工送到手上的材料，从不自己出门采购。对外打交道的事，全交给采购员：去仓库查库存、打电话问折扣。
>
> 于是工厂就这样一轮一轮地干：采购员取回一样东西，师傅加工一步；采购员再去取，师傅再加工。
>
> 对应到程序里：**老师傅就是“同步核心”**，只负责“决定”，把 I/O 的*结果*当材料收进来；**采购员就是“异步外壳”**，一层薄薄的异步代码，只负责“去拿”。

```rust
// ============================================================================
// core.rs —— 只放业务逻辑的模块，也就是工厂里的“老师傅”
// 一点 async 都不用，一点 tokio 都不用。每个函数都是把 I/O 的*结果*当参数收进来，
// 自己从不出门去取。所以它们都是纯函数，放在哪儿都能用。
// ============================================================================

// core.rs —— 纯业务逻辑，零 async，零 tokio 依赖

// validate_order：检查订单合不合法。通过了，就变成一份“已验证的订单”（ValidatedOrder）
pub fn validate_order(order: &Order) -> Result<ValidatedOrder, OrderError> {
    validate_items(order)?;
    validate_quantities(order)?;
    Ok(ValidatedOrder::from(order))
}

// check_stock：拿着查好的库存结果（stock），判断货够不够。
// 够，就变成一份“货已备齐的订单”（StockedOrder）；不够，就报错
pub fn check_stock(
    order: &ValidatedOrder,
    stock: &StockResult,
) -> Result<StockedOrder, OrderError> {
    if !stock.all_available() {
        return Err(OrderError::OutOfStock(stock.missing()));
    }
    Ok(StockedOrder::from(order, stock))
}

// finalize：算出价钱、用上折扣、开出收据
pub fn finalize(
    order: &StockedOrder,
    discount: Discount,
) -> Receipt {
    let pricing = calculate_pricing(order);
    let final_price = pricing.apply_discount(discount);
    Receipt::new(order, final_price)
}
```

```rust
// ============================================================================
// shell.rs —— 一层薄薄的异步“协调员”，也就是工厂里的“采购员”
// 这个模块只干一件事：去取数据（I/O）→ 交给同步核心去判断（纯逻辑）→ 再取、再判断。
// 整个流程是一条流水线：获取 → 决定 → 获取 → 决定。
// 每个“决定”步骤都是同步函数：它只收 I/O 的结果，自己不去取。
// ============================================================================

// shell.rs —— 薄薄的一层 async 协调员
//
// 注意：想在网络调用后面直接写 `?`，得先写好 `impl From<reqwest::Error> for OrderError`
// （意思是告诉 Rust：怎么把网络错误变成 OrderError。用一个统一的错误枚举也行）。
// 异步里怎么处理错误，见第 12 章。

use crate::core;

pub async fn process_order(order: Order) -> Result<Receipt, OrderError> {
    // 同步：检查业务规则——交给 core（老师傅）
    let validated = core::validate_order(&order)?;

    // 异步：去取库存数据——这是外壳（采购员）的活
    let stock = inventory_client.check(&validated.items).await?;

    // 同步：把取回的库存数据交给核心去判断——stock 只是一份现成的数据
    let stocked = core::check_stock(&validated, &stock)?;

    // 异步：去取折扣信息——外壳又出门干活了
    let discount = discount_service.lookup(order.customer_id).await?;

    // 同步：拼出最终结果——计算全在 core 里完成
    Ok(core::finalize(&stocked, discount))
}
```

异步外壳就是一条**获取 → 决定 → 获取 → 决定**的流水线。每个“决定”步骤都是一个同步函数：它把 I/O 的结果当作输入收进来，而不是自己跑去取。

### 测试上的差别

两种写法，测试起来差别最大。先看同步核心：每一条业务规则都能直接测，不用开运行时，也不用造假的服务。用工厂的话说，想考核师傅的手艺，只要把几份现成的材料摆到他面前，不用麻烦采购员。

```rust
// ============================================================================
// 核心优势：测纯业务逻辑时，完全用不着异步运行时。
// 测试要用的输入数据，由几个简单的测试夹具函数（专门用来造测试数据的小函数）造出来，
// 比如 validated_order、stock_result。不用启动假的 HTTP 服务器（mock 服务器），
// 也不用连数据库。
// ============================================================================

#[test]
fn out_of_stock_rejects_order() {
    let order = validated_order(vec![item("widget", 10)]);  // → 造一张测试订单：要 10 个 widget
    let stock = stock_result(vec![("widget", 3)]);           // → 造一份库存结果：只剩 3 个

    let result = core::check_stock(&order, &stock);          // → 普通的同步调用，没有 .await
    assert_eq!(result.unwrap_err(), OrderError::OutOfStock(vec!["widget"]));
    // ↑ 断定：结果一定是“缺货”错误，缺的正是 widget
}

#[test]
fn discount_applied_correctly() {
    let order = stocked_order(100_00); // 造一张订单，价格 100_00 分（也就是 100.00）
    let receipt = core::finalize(&order, Discount::Percent(15));
    assert_eq!(receipt.final_price, 85_00); // → 打 15% 的折扣以后，价格应该是 85.00（85_00 分）
}
```

异步外壳那边，有几条更薄的**集成测试**就够了。它们查的不是业务逻辑对不对，而是“接线”接对了没有：数据有没有在外壳和各个模块之间正确地传递。

```rust
// ============================================================================
// 集成测试只查一件事：外壳安排的流程对不对——数据有没有在各个模块之间正确地传递。
// 业务逻辑本身对不对，上面的同步测试已经查得很充分了。
// ============================================================================

#[tokio::test]
async fn process_order_integration() {
    let mock_inventory = mock_service(/* 假的库存服务：按事先的设定回答库存 */);
    let mock_discounts = mock_service(/* 假的折扣服务：按设定返回 10% 折扣 */);
    let receipt = process_order(sample_order()).await.unwrap();
    assert!(receipt.final_price > 0);  // 只断定“最后价格大于 0”：流程能走通就行
    // 业务逻辑对不对，已经由上面的核心测试充分证明过了
}
```

> **📖 名词解释**
> - **测试夹具（test fixture）**：为了做测试而提前造好的数据，这里由几个小函数负责造。
> - **mock（模拟）**：找“假替身”冒充真的服务。mock 服务器就是一台假的 HTTP 服务器，测试时由它来回答。
> - **HTTP**：程序之间最常用的一种对话规矩，网页和服务器之间就用它。
> - **集成测试（integration test）**：把几个模块接在一起，检查它们配合得对不对。
> - **接线（wiring）**：模块之间传来传去的那几条“线”：数据按什么顺序交到谁手里。
> - **`assert_eq!` / `assert!`**：断言，意思是“我断定这件事成立”。前者查两个值相等，后者查一个条件为真。

### 为什么这样拆很重要

| 比较什么 | 异步贯穿核心 | 同步核心 + 异步外壳 |
|---|---|---|
| 不开运行时，能不能测业务规则 | 不能 | **能** |
| 有多少单元测试（只测一个小函数的测试）要用 `#[tokio::test]` | 全部 | **只有集成测试** |
| I/O 出的故障和逻辑错误，会不会搅在一起 | 会——两种错装在同一个 `Result` 里 | **不会**——同步函数只返回逻辑错误，I/O 的错误由外壳（shell）处理 |
| `validate_order` 能不能拿到命令行程序、WASM、批处理里复用 | 不能——会顺着依赖链把 tokio 也带进去 | **能**——它就是一个普通的 `fn` |
| 穿过业务逻辑的栈跟踪 | 和运行时的帧混在一起 | **干干净净** |
| 以后想把 HTTP 客户端换成 gRPC | 得改核心函数 | **只改外壳** |

> **📖 名词解释**
> - **WASM（WebAssembly）**：一种让 Rust 写的程序能在浏览器里运行的技术。
> - **批处理**：不用人盯着，一口气处理一大批数据的程序。
> - **传递性地（transitively）引入 tokio**：顺着依赖链一路带下去。核心用到了 tokio，用核心的程序也就跟着要用 tokio。
> - **HTTP 客户端**：负责按 HTTP 这种规矩，向别的程序要东西的那一方。
> - **gRPC**：另一种程序之间互相调用的常用方式。

关键就在这里：**步骤 2 和 4 里的 I/O 调用，*不需要*写在业务逻辑里面。它们的结果，只是业务逻辑的输入。** 同步核心把 `StockResult`（库存查询结果）和 `Discount`（折扣）当作参数收进来。这些值是从哪儿来的——HTTP、gRPC、测试夹具，还是缓存（把以前取过的东西存一份，下次直接用）——那是外壳操心的事。

## `spawn_blocking` 的“气味”

第 12 章讲过 `spawn_blocking`：执行器被意外阻塞时，它是修复的办法。如果你只有一次性的阻塞调用，用它就是正确答案，比如 `std::fs::read`（标准库里读文件的函数）、压缩库里的函数、早年留下来的 FFI 函数。

> **📖 名词解释**
> - **气味（smell）**：代码里“闻起来不对劲”的地方，常常在提醒你：设计可能有问题。
> - **`spawn_blocking`**：把这活交给另一队专门干重活的工人（阻塞线程池），负责催单的线程可以接着催别的任务。
> - **执行器饥饿**：执行器被一件重活卡住，一直轮不到去催别的任务。
> - **FFI 函数**：用别的语言写好、让 Rust 直接调用的函数。
> - **handler（处理程序）**：专门负责“接住一个请求、给出回应”的函数。

但如果你发现，自己把一大段代码整个包进了 `spawn_blocking`：

> **💡 生活比喻**
> 快餐店里，负责催单的服务员（异步的工人）手里攥着一大摞小票。有一张单子要炖一锅很久的汤（阻塞的活）。他要是一动不动地守着灶台，别的单子就全没人管了。所以店里有条规矩：这种慢活，挂到“专管慢活的窗口”去，服务员转身接着催别的单。
>
> 可要是你发现：从接单、做汉堡到打包，整张订单都被挂到了那个窗口，服务员只负责转个手，那就说明这活本来就不是“慢活”，让服务员自己做就行。你把“哪些活交给窗口、哪些活自己做”的分界线，画错了位置。
>
> 对应到程序里：服务员是执行器的线程；专管慢活的窗口是 `spawn_blocking`；那条分界线，就是同步和异步之间的**边界（boundary）**。

```rust
// ============================================================================
// 反面例子（反模式）：整个“处理请求”的活，都被包进了 spawn_blocking。
// 这等于说：validate、enrich、process、format_response 全都是同步的——
// 它们从一开始就用不着异步。边界画错了位置。
// ============================================================================

async fn handler(req: Request) -> Response {
    // 如果你自己的代码长这样，说明边界画错了地方
    tokio::task::spawn_blocking(move || {
        let validated = validate(&req);       // 同步：检查请求
        let enriched = enrich(validated);      // 同步：补充数据
        let result = process(enriched);        // 同步：处理
        let output = format_response(result);  // 同步：整理成回应
        output
    }).await.unwrap()
}
```

……这就是你的代码在告诉你：**这段逻辑从一开始就不是异步的。** 你需要的不是 `spawn_blocking`，而是一个普通的同步模块，让异步的处理程序（handler）直接去调用它：

```rust
// ============================================================================
// 正确做法：异步的 handler 直接调用同步的核心模块。
// 普通的业务逻辑跑起来只要几微秒——直接在异步的线程上同步执行，完全没问题，
// 不会把执行器饿着。只有真正吃 CPU 的重活，才需要 spawn_blocking。
// ============================================================================

async fn handler(req: Request) -> Response {
    // validate → enrich → process → format 全是同步的。
    // 用不着 spawn_blocking——它们跑得飞快，也不怎么吃 CPU。
    let response = my_core::handle(req); // → 同步调用：就在执行器的线程上直接跑
    response
}
```

把 `spawn_blocking` 留给真正繁重的 CPU 工作：解析大负载（一次要处理的一大包数据）、图像处理、压缩。这些活确实会把执行器饿着。至于那些几微秒就跑完的普通业务逻辑，直接同步调用更简单，也更正确。

## 库：同步优先，异步包装层可选

如果你在写**库（library）**（写给别的程序用的包），边界画在哪儿就更要紧了。同步库，同步的调用者和异步的调用者都能用：

> **💡 生活比喻**
> 同步库像一个普通插头：家里的插座也好，接线板也好，哪儿都能插。异步库像一个特殊插头：只有配套的特殊插座才插得进去。用的人手里要是只有普通插座，就得专门找个转接头——麻烦，还容易出岔子。
>
> 对应到程序里：插头是库；插座是用它的那段代码；特殊插座是开着运行时的异步环境；转接头，就是下面代码里的 `block_on`。

```rust
// ============================================================================
// 同步库的好处：放在哪儿都能用——同步的命令行程序里、异步的 handler 里、
// spawn_blocking 里面都行。要不要把活交到后台线程去，由调用者自己决定，库不强迫。
// ============================================================================

// 同步库——随处可用
let report = my_lib::analyze(&data);

// 调用者 A：同步的命令行程序（CLI）
fn main() {
    let report = my_lib::analyze(&data);
    println!("{report}");
}

// 调用者 B：异步的 handler，照样能用
async fn handler() -> Json<Report> {
    let report = my_lib::analyze(&data); // → 在异步的环境里直接同步调用——完全没问题
    Json(report)
}

// 调用者 C：分析很吃 CPU——那就由调用者自己决定，把活交到后台线程去
async fn handler_heavy() -> Json<Report> {
    let data = data.clone();
    let report = tokio::task::spawn_blocking(move || {
        my_lib::analyze(&data) // → 异步边界画在哪儿，调用者自己说了算
    }).await.unwrap();
    Json(report)
}
```

异步库就不同了，它*强迫所有*调用者都进入运行时：

```rust
// ============================================================================
// 异步库的限制：所有调用者都必须待在异步的环境里。
// 同步的调用者被逼得没办法，只好自己新建一个运行时（Runtime），再用 block_on 硬等——
// 这样写很脆弱，容易出错（如果这段代码本身已经在一个运行时里面，就会 panic）。
// ============================================================================

// 异步库——只能在异步的环境里用
let report = my_lib::analyze(&data).await; // 调用者必须是 async

// 同步的调用者怎么办？只好用 block_on 硬等，而且只能祈祷自己不在别的运行时里面
let report = tokio::runtime::Runtime::new().unwrap().block_on(
    my_lib::analyze(&data)
); // 很脆弱：如果外面已经有一个运行时，这里就会 panic
```

> **📖 名词解释**
> - **调用者（caller）**：用这个库的人，或者那段代码。**API**：一个库对外开放的用法：可以调用哪些函数、要传什么。
> - **`block_on`**：堵在这里一直等，等到 Future 出结果为止。
> - **panic**：程序当场报错崩溃。**嵌套 Runtime**：在一个运行时里面又想开一个运行时。
> - **feature flag**：Cargo 包里的功能开关，用库的人可以自己决定打不打开某项功能。

**默认提供同步的 API。** 如果你的库只做纯计算、数据转换或解析，就没有理由让它异步。如果它要做 I/O，可以考虑这样安排：提供一个同步的核心，再在 feature flag 后面附带一层可选的异步便利层。这样，“边界画在哪”的决定权就留给了调用者。

## 什么时候，异步真的属于核心

不是所有东西都能干干净净地拆成“核心 + 外壳”。下面这几种情况，异步就属于你的核心逻辑：

> **💡 生活比喻**
> 老师傅平时只管加工送上门的材料。可假如这位师傅的绝活，本来就是“同时盯 5 口锅，哪口先好就先盛哪口”，那么“同时盯”本身就是他的手艺，不是打杂的活。硬要他一口锅一口锅地守着，反而是把他的看家本领，用更糟的办法重新拼了一遍。
>
> 对应到程序里：“同时盯几口锅”就是并发。它已经写进了业务规则里，这时候异步就属于核心逻辑。

- **扇出 / 扇入本身就是逻辑。** 如果你的业务规则是“同时查询 5 个定价服务，返回最便宜的那个”，那么并发*就是*逻辑本身，而不只是“铺管道”这类杂事的细节。硬要用“同步 + 线程”来实现，等于用更糟糕的办法重新发明了一遍异步。

- **流本身就是逻辑。** 要一边接收连续不断的事件流，一边处理背压。这时，管理流本身就是重要的业务逻辑，而不只是一层包着 I/O 的包装纸。

- **长时间保持的有状态连接。** WebSocket 的处理程序、gRPC 的双向流、协议状态机的状态转换，天生就跟 I/O 事件绑在一起。[第 17 章](ch17-capstone-project.md)的 Capstone 项目（一个异步聊天服务器）正是这种情况：同时接住很多连接、按房间把消息分发出去、关机时体面地收尾，这些从根本上说都是异步的活。

> **📖 名词解释**
> - **扇出 / 扇入（fan-out / fan-in）**：扇出是同时把很多个请求发出去；扇入是把很多个结果收回来，合成一份。
> - **管道细节**：像铺水管、接电线那样的杂活，只负责把东西送到。
> - **流（Stream）**：异步世界里的传送带，东西一个接一个地送来，下一件可能要等一等。
> - **背压（backpressure）**：后面处理的人忙不过来时，让前面送的人慢一点。
> - **WebSocket**：让程序和服务器一直保持通话的一种网络线路。
> - **有状态（stateful）连接**：一直连着不挂断、两头都记得之前说过什么的“电话线”。
> - **双向流**：两边都能同时不断地说话，而不是一轮只能一方说。
> - **协议状态机**：按通话规矩（协议）一步步变换状态的进度记录册。**状态转换**就是从这一步走到下一步。
> - **优雅关机（graceful shutdown）**：关掉服务器时不硬掐断正在办的事，让手头的活干完再退出。
> - **Capstone 项目**：本书的“毕业项目”。
> - **手动轮询**：自己动手，一遍一遍地问“好了吗？”

**一个判断办法：** 把函数上的 `async` 删掉试试。

- 如果删掉以后，你得靠线程、通道或者手动轮询，才能补上它的作用，说明异步在这儿派上了真正的用场。
- 如果删掉 `async` 只是去掉这个关键字，别的地方什么都不用改，说明它从来就不需要异步。

## 决策规则：这个函数该写成 async 吗？

道理讲了这么多，真动手写代码的时候，问题其实只剩一个：**眼前这个函数，要不要写成 `async`？** 下面这张图就是判断规则。从最上面的方框出发，顺着箭头走。菱形框是问题，你回答“是”或者“否”，最多回答三个问题，就能走到答案。

```mermaid
graph TD
    START["这个函数应该写成 async 吗？"] --> IO{"它要不要做 I/O？"}
    IO -->|否| SYNC["sync fn，永远这样"]
    IO -->|是| BOUNDARY{"它是不是在最外层的边界上？<br/>比如 handler、主循环、accept()"}
    BOUNDARY -->|是| ASYNC_SHELL["async fn，它是外壳"]
    BOUNDARY -->|否| CORE_IO{"I/O 是不是它的核心逻辑？<br/>扇出、流式传输、有状态连接"}
    CORE_IO -->|是| ASYNC_CORE["async fn，这样写合理"]
    CORE_IO -->|否| EXTRACT["把逻辑抽出来，写成 sync fn。<br/>把 I/O 的结果当参数传进去。"]

    style SYNC fill:#d4efdf,stroke:#27ae60,color:#000
    style ASYNC_SHELL fill:#e8f4f8,stroke:#2980b9,color:#000
    style ASYNC_CORE fill:#e8f4f8,stroke:#2980b9,color:#000
    style EXTRACT fill:#d4efdf,stroke:#27ae60,color:#000
```

把图翻成大白话，一共只有四种结果：

- **不做 I/O 的函数**：永远写成普通的 `sync fn`，不用犹豫。
- **做 I/O，而且正好站在程序最外层的边界上**（比如 handler、主循环、`accept()`）：它是一层外壳，写成 `async fn`。
- **做 I/O，不在边界上，但 I/O 本身就是它的核心逻辑**（扇出、流式传输、有状态连接）：写成 `async fn` 是合理的。
- **做 I/O，不在边界上，I/O 也不是核心逻辑**：把逻辑抽出来，写成 `sync fn`，把 I/O 的结果当参数传给它。

> **📖 名词解释**
> - **I/O**：程序和外面打交道的动作，比如通过网络取数据、读文件、查数据库。
> - **sync fn / async fn**：普通函数（同步）和异步函数。普通函数一调用，就原地把事做完；异步函数要交给运行时（负责催单的服务台）来推动。
> - **边界（boundary）**：程序里“和外面打交道”的最外层。只有这一层会去碰网络、文件；这一层里面，都是自己计算、自己判断的代码。
> - **handler（处理程序）**：专门负责“接住一个请求、给出回应”的函数。比如网站服务器收到一个请求，就交给对应的 handler 来处理。
> - **主循环（main loop）**：程序最外层那个一直转圈干活的循环，反复做“等事情来 → 处理 → 再等”。
> - **`accept()`**：网络服务器用来“接听新连接”的函数。有人连进来了，它就接住。
> - **扇出 / 扇入（fan-out / fan-in）**：扇出是同时把很多个请求发出去；扇入是把很多个结果收回来，合成一份。
> - **流式传输（streaming）**：数据不等全部到齐，而是一块一块地来，来一块处理一块。
> - **有状态连接（stateful connection）**：一条一直连着的“电话线”，两头都记得之前说过什么。

> **经验法则：** 一开始，全部写成同步的。只在最外层的 I/O 边界上加异步。只有当你能清楚地说出来“是哪几样并发的 I/O 操作，值得我交这笔复杂性税”，才把异步边界往里挪。

> **📖 这句话里的词**
> - **并发（concurrency）**：一个工人在几件事之间来回切换，看起来像同时做。并发的 I/O 操作，就是同时发出去、同时等着结果的好几件 I/O 的事。
> - **复杂性税（complexity tax）**：用异步不是免费的，每用一次都得交一笔“税”。比如，调用它的函数也得跟着变成异步，测试也得开着运行时才能跑。
> - **把边界往里挪**：让更深一层的函数（本来是同步的）也开始变成异步。挪得越深，要“交税”的函数就越多。

> **💡 生活比喻**
> 把程序想成一家小工厂。车间里的老师傅手艺最好，但有个规矩：只加工送到手上的材料，从不自己出门采购。对外打交道的事，全交给采购员（专门负责向外面订货、收货的人）。采购员打电话向供应商订货，这就是 I/O；货到了搬进车间，师傅拿到材料马上加工，这就是业务逻辑（程序里真正“办事”的计算和判断）。
>
> 你可以这样记：**采购员就是“异步外壳”**，负责和外面打交道；**老师傅就是“同步核心”**，只管计算和判断。采购员只在工厂大门口和外面联系，这扇大门就是“I/O 边界”。工厂里常常是这样一轮一轮地干：采购员去订货，师傅加工；采购员再去订货，师傅再加工。
>
> 经验法则用工厂的话说就是：一开始让所有人都待在车间里，只在大门口安排一个采购员。只有当你能说清楚“车间里的哪一步，确实需要同时向好几家供应商订货”，才把这扇大门往车间里面挪一点，让本来在门里的师傅，也开始自己对外订货。

---

<details>
<summary>🏋️ <strong>练习：提取同步核心</strong>（点击展开）</summary>

下面这段代码是用 axum 写的一个 handler。它得了“异步污染”：业务逻辑和 I/O（上网取数据）搅在了同一个 `async` 函数里。用工厂的话说：师傅一边加工，一边还得自己打电话订货。

你的任务：把它拆成两部分——一个同步的核心模块，加一层薄薄的异步外壳。先自己动手改，改完再往下看参考答案。

> **📖 名词解释**
> - **axum**：Rust 里一个常用的工具库，用来写网站服务器（接住请求、返回数据）。
> - **异步污染（async contamination）**：一个函数写成 `async` 以后，调用它的函数也只好跟着变成异步，再往上的人也一样，像墨水蹭脏了一大片。
> - **遥测数据（telemetry）**：设备自己报上来的测量数据。这个例子里，是一台机器上各个传感器的读数。
> - **校准（calibration）**：把传感器的原始读数换算成真正数值的步骤。这个例子里是“乘一个倍数，再加一个偏移量”。
> - **元数据（metadata）**：用来说明“这是谁、叫什么”的信息。这个例子里，是设备的名字。
> - **阈值（threshold）**：一条分界线上的数字，过了线就算另一档。这个例子里是“读数超过 90.0 算危急”。

```rust
// ============================================================================
// 这段代码的毛病：3 处 HTTP 调用（上网取数据）和业务逻辑（传感器校准、
// 健康分类）全挤在一个 async fn 里。带来的后果是：
//   1. 想测试它，要么开一台假的 HTTP 服务器（mock 服务器），要么用 #[tokio::test]
//   2. 校准的计算和阈值的判断，在非异步的地方就没法再用
//   3. 函数太长（30+ 行），到底谁负责什么，看不清
// ============================================================================

use axum::{Json, extract::Path};

async fn get_device_report(Path(device_id): Path<String>) -> Result<Json<Report>, AppError> {
    // 获取（I/O）：通过 HTTP 从设备拿到原始遥测数据
    let raw = reqwest::get(format!("http://bmc-{device_id}/telemetry"))
        .await?
        .json::<RawTelemetry>()
        .await?;

    // 业务逻辑：把传感器的原始读数换算成校准值
    let mut readings = Vec::new();
    for sensor in &raw.sensors {
        let calibrated = (sensor.raw_value as f64) * sensor.scale + sensor.offset;
        // 检查范围：换算结果超出了有效范围，就报错返回
        if calibrated < sensor.min_valid || calibrated > sensor.max_valid {
            return Err(AppError::SensorOutOfRange {
                name: sensor.name.clone(),
                value: calibrated,
            });
        }
        readings.push(CalibratedReading {
            name: sensor.name.clone(),
            value: calibrated,
            unit: sensor.unit.clone(),
        });
    }

    // 业务逻辑：给设备的健康状况分档
    let critical_count = readings.iter()
        .filter(|r| r.value > 90.0)
        .count();
    let health = if critical_count > 2 { Health::Critical }
                 else if critical_count > 0 { Health::Warning }
                 else { Health::Ok };

    // 获取（I/O）：从库存服务拿到这台设备的元数据
    let meta = reqwest::get(format!("http://inventory/devices/{device_id}"))
        .await?
        .json::<DeviceMetadata>()
        .await?;

    Ok(Json(Report {
        device_id,
        device_name: meta.name,
        health,
        readings,
        timestamp: chrono::Utc::now(),
    }))
}
```

这段代码里，真正在计算和判断的只有两段：校准和健康分类。它们本来不需要上网，却因为夹在网络请求中间，被迫一起住进了 `async` 函数。想单独检查师傅的手艺，就得先帮他接通供应商的电话——这就是异步污染的代价。

**你的目标：**

1. 新建 `core.rs`（“核心”文件），里面用同步函数写三样东西：`calibrate_sensors`（校准传感器）、`classify_health`（给健康状况分档）和 `build_report`（拼出最终报告）。
2. 新建 `shell.rs`（“外壳”文件），里面只放一个很薄的异步 handler：它负责上网取数据，取回来就交给同步核心去处理。
3. 给下面三种情况写测试，用 `#[test]`，**不要**用 `#[tokio::test]`：传感器读数超出范围、健康分档的阈值、正常生成一份报告。

**提示：**

- 同步核心应该把 `RawTelemetry` 和 `DeviceMetadata` 当作输入，直接收进来。它永远不该知道这些数据是从 HTTP 来的——师傅只认材料，不管材料是谁买的、从哪买的。
- 你需要写几个小的测试辅助函数，专门用来造测试要用的数据（这种提前准备好的测试数据叫**测试夹具**）。比如 `raw_telemetry()`、`sensor()`、`reading()`、`device_meta()`。每个函数该收什么、该还什么（这叫函数的签名），照着代码里怎么用它来定就行。

<details>
<summary>🔑 参考答案</summary>

参考答案分成三个文件：先是核心 `core.rs`，再是外壳 `shell.rs`，最后是测试。

```rust
// ============================================================================
// core.rs —— 只放业务逻辑的模块，一点异步的东西都不沾
// calibrate_sensors：把传感器的原始读数换算成校准值，并检查有没有超出范围
// classify_health：按照阈值，给设备的健康状况分档
// build_report：把前两个函数的结果拼起来，组装成最终的报告
// 全都是普通的 fn：不管在哪种测试里、有没有运行时、要编译成哪种目标平台的程序，都能用
// ============================================================================

// core.rs —— 一行 async 都不用

pub fn calibrate_sensors(raw: &RawTelemetry) -> Result<Vec<CalibratedReading>, AppError> {
    raw.sensors.iter().map(|sensor| {
        // 校准公式：calibrated = raw * scale + offset（原始读数 × 倍数 + 偏移量）
        let calibrated = (sensor.raw_value as f64) * sensor.scale + sensor.offset;
        // 检查范围——超出了有效范围，就算错误
        if calibrated < sensor.min_valid || calibrated > sensor.max_valid {
            return Err(AppError::SensorOutOfRange {
                name: sensor.name.clone(),
                value: calibrated,
            });
        }
        Ok(CalibratedReading {
            name: sensor.name.clone(),
            value: calibrated,
            unit: sensor.unit.clone(),
        })
    }).collect()
}

pub fn classify_health(readings: &[CalibratedReading]) -> Health {
    let critical_count = readings.iter()
        .filter(|r| r.value > 90.0) // → 数一数：有几个读数超过了 90.0（这叫临界读数）
        .count();
    if critical_count > 2 { Health::Critical }    // → 临界读数超过 2 个 = 危急
    else if critical_count > 0 { Health::Warning } // → 有临界读数，但不超过 2 个 = 警告
    else { Health::Ok }                             // → 一个临界读数也没有 = 正常
}

pub fn build_report(
    device_id: String,
    readings: Vec<CalibratedReading>,
    meta: &DeviceMetadata,
) -> Report {
    Report {
        device_id,
        device_name: meta.name.clone(),
        health: classify_health(&readings), // → 健康状况是由读数算出来的
        readings,
        timestamp: chrono::Utc::now(),
    }
}
```

```rust
// ============================================================================
// shell.rs —— 只留下和外面打交道的异步部分（异步 I/O 边界）
// 外壳只干一件事：发 HTTP 请求把数据取回来，然后马上交给同步核心去处理。
// 原来是 30+ 行逻辑和 I/O 混在一起，现在缩成 8 行，只负责安排先后顺序。
// ============================================================================

// shell.rs —— 只保留 async 的边界部分

pub async fn get_device_report(
    Path(device_id): Path<String>,
) -> Result<Json<Report>, AppError> {
    // 获取：通过 HTTP 拉取原始遥测数据
    let raw = reqwest::get(format!("http://bmc-{device_id}/telemetry"))
        .await?
        .json::<RawTelemetry>()
        .await?;

    // 决定：交给同步核心去处理校准
    let readings = core::calibrate_sensors(&raw)?;

    // 获取：通过 HTTP 拉取设备元数据
    let meta = reqwest::get(format!("http://inventory/devices/{device_id}"))
        .await?
        .json::<DeviceMetadata>()
        .await?;

    // 决定：交给同步核心组装最终报告
    Ok(Json(core::build_report(device_id, readings, &meta)))
}
```

```rust
// ============================================================================
// core_tests.rs —— 只测业务逻辑，完全不需要异步运行时
// “测试夹具”辅助函数负责造出所有要用的输入数据，一点 I/O 都不做。
// 测试跑起来按毫秒计，可以同时跑，不依赖网络，也不依赖运行时。
// ============================================================================

// core_tests.rs —— 不需要运行时

// 测试夹具辅助函数——只负责造出数据结构，不做任何 I/O

fn sensor(name: &str, raw_value: f64, valid_range: std::ops::Range<f64>) -> RawSensor {
    RawSensor {
        name: name.into(),
        raw_value,
        scale: 1.0,
        offset: 0.0,
        min_valid: valid_range.start,
        max_valid: valid_range.end,
        unit: "unit".into(),
    }
}

fn raw_telemetry(sensors: Vec<RawSensor>) -> RawTelemetry {
    RawTelemetry { sensors }
}

fn reading(name: &str, value: f64) -> CalibratedReading {
    CalibratedReading { name: name.into(), value, unit: "unit".into() }
}

fn device_meta(name: &str) -> DeviceMetadata {
    DeviceMetadata { name: name.into() }
}

#[test]
fn sensor_out_of_range_rejected() {
    let raw = raw_telemetry(vec![sensor("gpu_temp", 105.0, 0.0..100.0)]);
    // 105.0 超出了 0.0..100.0 这个有效范围——应该报错
    let result = core::calibrate_sensors(&raw);
    assert!(matches!(result, Err(AppError::SensorOutOfRange { .. })));
}

#[test]
fn health_classification() {
    let readings = vec![
        reading("a", 50.0),  // 正常
        reading("b", 95.0),  // 临界（> 90.0）
        reading("c", 91.0),  // 临界（> 90.0）
        reading("d", 92.0),  // 临界（> 90.0）
    ];
    // 3 个临界读数，比 2 个多 → 结果应该是 Critical（危急）
    assert_eq!(core::classify_health(&readings), Health::Critical);
}

#[test]
fn normal_report() {
    let raw = raw_telemetry(vec![sensor("fan_rpm", 3000.0, 0.0..10000.0)]);
    let readings = core::calibrate_sensors(&raw).unwrap();
    let meta = device_meta("gpu-node-42");
    let report = core::build_report("dev-1".into(), readings, &meta);
    assert_eq!(report.health, Health::Ok);    // → 一个临界读数也没有 = Ok
    assert_eq!(report.readings.len(), 1);     // → 1 个传感器，就该有 1 条读数
}
```

> **📖 名词解释**
> - **`#[test]`**：写在函数头上的一行标注，意思是“这是一个测试”。用 `cargo test` 跑测试时，它会自动执行。这种测试不需要运行时。
> - **`#[tokio::test]`**：同样是测试标注，但它会先把 tokio 运行时启动好，好让 `async` 测试函数能跑起来。
> - **`assert!` / `assert_eq!`**：断言，意思是“我断定这件事成立”。`assert!` 检查一个条件是不是真的，`assert_eq!` 检查两个值是不是相等。不成立，测试就失败。
> - **`matches!`**：检查一个值是不是某种情况。这里是检查“结果是不是 `Err`，而且错误是不是传感器超出范围那一种”。
> - **`unwrap()`**：从 `Result` 盒子里直接取出成功的值。万一里面装的是 `Err`，程序就会当场报错停下（panic）。
> - **`reqwest`**：Rust 里一个常用的库，用来发 HTTP 请求（向网址要数据）。
> - **临界（critical）**：读数高得不正常、必须警惕的那一档。
> - **编排（orchestration）**：外壳自己不算什么东西，只负责安排先后顺序：“先去取这个，取回来交给那个”。
> - **mock 服务器（模拟服务器）**：一台假的 HTTP 服务器。测试时用它冒充真服务器来回答请求。

**发生了哪些变化：** 异步 handler 原来有 30 行，逻辑和 I/O 混在一起；现在只剩 8 行，只做编排这一件事。业务规则——校准的计算、范围检查、健康分档的阈值——现在都用 `#[test]` 来测，跑起来是按毫秒计的。这些测试完全不依赖 tokio、reqwest，也不依赖任何 HTTP 模拟服务器。

换成工厂的说法：考核师傅，再也不用经过采购员了。把几份现成的材料放到师傅面前（测试夹具），看他加工得对不对就行。不用把负责催单的服务台（运行时）开起来，不用真的打电话订货（reqwest 发出的 HTTP 请求），更不用找人假扮供应商来接电话（mock 服务器）。

</details>
</details>

---

> **要点：**
>
> 1. 异步是一种**优化 I/O 的手段**（专业叫法：I/O 复用优化——用很少几个工人，就能同时等很多件 I/O 的事），它不是整个程序的架构（整个程序怎么分块、怎么搭起来）。大多数业务逻辑是同步的。
> 2. **同步核心，异步外壳：** 把业务规则放进普通的同步函数，让它们把 I/O 的**结果**当参数收进来，自己不去碰 I/O。异步外壳只负责安排“去取数据”，取回来再调用核心。
> 3. 如果你把一大段代码包在 `spawn_blocking` 里（它的作用是把一件活交给别的线程去做，别堵住异步的工人），说明**边界画错了位置**——该把这些逻辑重构成同步模块。
> 4. **写库的时候，默认提供同步 API**（API 就是库交给别人调用的那批函数）。异步库会逼着所有调用者进入运行时；同步库则让调用者自己决定异步边界画在哪。
> 5. 异步在**扇出/扇入、流式传输和有状态连接**里才真正站得住脚——也就是并发**本身就是**业务逻辑的时候。
>
> **另请参阅：** [第 12 章 — 常见陷阱](ch12-common-pitfalls.md)（把 `spawn_blocking` 当临时救急的办法）· [第 13 章 — 生产模式](ch13-production-patterns.md)（背压：后面忙不过来时，让前面慢一点；结构化并发：把同时跑的任务圈在一起管）· [第 17 章 — Capstone：异步聊天服务器](ch17-capstone-project.md)（异步才是正确架构的情况）
