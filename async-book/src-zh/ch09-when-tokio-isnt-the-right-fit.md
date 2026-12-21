# 9. 当 Tokio 不合适时 🟡

> **你将学到什么：**
> - `'static` 困境：`tokio::spawn` 逼得你到处用 `Arc`，这是为什么
> - `LocalSet`：专门给 `!Send` Future 准备的单线程执行环境
> - `FuturesUnordered`：可以直接借用数据的并发（不用 `spawn`）
> - `JoinSet`：一组有人替你管着的 `spawn` 任务
> - 怎样写一个和运行时（runtime）无关的库

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **Tokio**：Rust 里最流行的异步运行时。
> - **执行器（executor）**、**运行时（runtime）**：负责催单的服务台，不停地推动异步任务往前走。
> - **Future（取餐小票）**：一张代表“将来才会有结果的事”的票。
> - **`spawn`**：把一个 Future 交给运行时，让它变成一个独立的**任务（task）**，在后台自己往前跑。
> - **`'static`**：一个“能活到程序结束”的标记。说 Future 满足 `'static`，意思是它手里没有借来的、可能半路消失的数据。
> - **`Send` / `!Send`**：`Send` 是一种能力清单（trait），意思是“这个值可以放心地搬到别的线程去”。`!Send` 读作“不是 `Send`”，就是没有这份能力。
> - **`Arc`**：几个人共用一件东西，上面记着“现在有几人在用”，最后一个走的人负责关灯。几个线程一起用它也安全。
> - **线程（thread）**：程序里一条独立干活的“流水线”，可以想成一个工人。只有一名工人叫**单线程**，几名工人一起干叫**多线程**。
> - **并发（concurrency）**：一个工人在几件事之间来回切换，看起来像同时做。
> - **`LocalSet`**：tokio 里的小型**单线程执行器**。放进去的任务只在当前这个线程上跑，所以 `!Send` 的值在这里也能用。
> - **`FuturesUnordered`**：一个装 Future 的集合。你 `.await` 它，谁先做完就先交出谁，全程不用 `spawn`。
> - **`JoinSet`**：一只篮子，装着一群 `spawn` 出去的任务的遥控器。
> - **`JoinHandle`**：`tokio::spawn` 交给你的一只**遥控器**。拿着它能等任务的结果（`.await`），也能叫任务停下（`.abort()`）。
> - **`TaskTracker`**：tokio 的配套工具库 `tokio-util` 里的一种任务登记簿，本章不细讲。
> - **库（library）**：别人写好的一包代码，你拿过来，在自己的程序里调用。

```mermaid
graph TD
    START["需要并发（让多个 Future 一起往前跑）？"] --> STATIC{"Future 满足 'static 吗？"}
    STATIC -->|是| SEND{"Future 是 Send 吗？"}
    STATIC -->|否| FU["FuturesUnordered<br/>在当前任务上运行"]
    SEND -->|是| SPAWN["tokio::spawn<br/>多线程"]
    SEND -->|否| LOCAL["LocalSet<br/>单线程"]
    SPAWN --> MANAGE{"需要跟踪或中止任务吗？"}
    MANAGE -->|是| JOINSET["JoinSet / TaskTracker"]
    MANAGE -->|否| HANDLE["JoinHandle"]

    style START fill:#f5f5f5,stroke:#333,color:#000
    style FU fill:#d4efdf,stroke:#27ae60,color:#000
    style SPAWN fill:#e8f4f8,stroke:#2980b9,color:#000
    style LOCAL fill:#fef9e7,stroke:#f39c12,color:#000
    style JOINSET fill:#e8daef,stroke:#8e44ad,color:#000
    style HANDLE fill:#e8f4f8,stroke:#2980b9,color:#000
```

这张图是这一章的“地图”。从最上面的方框出发，顺着箭头走：菱形框是问题，回答“是”或“否”；长方形框是结论，告诉你该用哪个工具。

`'static` 和 `Send` 现在不懂没关系，下面马上讲。

## `'static` 困境：`spawn` 出去的任务不能借用数据

先打个比方。

> **💡 生活比喻**
> 把你写的函数想成一位坐在工位上的职员，桌上的东西就是这个函数的局部变量。
>
> `spawn` 像把一张取餐小票（Future）交给外面的服务台（运行时），托它把这一单做完。服务台手底下有一群工人（线程），这一单可能派给其中任何一个，也不一定马上做——很可能你已经下班了，工人才来取活干。
>
> 关键在这：职员一下班，工位就会被清空。小票上要是写着“材料到我桌上的文件夹里拿”，工人来了就会扑个空。所以服务台定了一条硬规矩：交过来的小票，不许写“到我桌上拿东西”这类话。
>
> 对应到程序里：职员下班、工位清空，是函数返回、局部数据消失；小票上“到我桌上拿”那句话，是借用（`&`）；那条硬规矩，就是 `spawn` 要求的 `'static`。

回到技术本身。Tokio 的 `spawn` 要求 Future 满足 `'static`。`'static` 的本意是“一直活到程序结束”。放在这里是说：这个 Future 手里不能攥着借来的、可能半路消失的东西。它用到的数据，要么归它自己所有（**owned**），要么本来就能活到程序结束。所以，你没办法在 `spawn` 出去的任务里借用局部数据。

> **📖 名词解释**
> - **局部变量（local variable）**：只在某个函数里用的变量。函数一返回，它们就被收走。
> - **所有权（ownership）**：每个值都有唯一的主人；主人把它交出去（move）以后，自己就不能再用了。
> - **借用（borrow，`&`）**：向主人借来用一用。`&[String]`、`&T` 里的 `&` 都表示“这是借来的”。
> - **生命周期（lifetime）**：给“借用关系能维持多久”做的标记，保证借来的东西还在用时不会被主人扔掉。
> - **owned（归自己所有）**：一个值的主人是它自己，不是向别人借的。
> - **`clone`**：复制一份，得到一个归自己所有的新数据。

```rust
// ============================================================
// 重点：'static 这个约束是从哪来的
// ============================================================
// spawn 出去的任务可以等调用它的函数返回以后再做，所以不能借用那个函数里的
// 数据，用到的数据必须归任务自己所有（owned）。
// Rust 没有垃圾回收，不会替你盯着“这块数据还在不在”，只能靠 'static 这条
// 约束在编译期保证：任务还活着的时候，它用到的数据一定也活着。
// ============================================================

async fn process_items(items: &[String]) {
    // ❌ 不能这样写 —— items 是借来的，不满足 'static
    // for item in items {
    //     tokio::spawn(async {
    //         process(item).await;
    //     });
    // }

    // 😐 妥协办法 1：每个任务自带一份复印件
    for item in items {
        let item = item.clone(); // → 复制一份数据，得到一个归自己所有的 String（owned）
        tokio::spawn(async move {
            process(&item).await; // item 已经被移进任务里（move），所以满足 'static
        });
    }

    // 😐 妥协办法 2：把数据放进 Arc，大家一起用
    let items = Arc::new(items.to_vec()); // → 把所有数据装进 Arc 这个“共用收纳盒”
    for i in 0..items.len() {
        let items = Arc::clone(&items);    // → 每个任务拿一个 Arc 的把手（只是多记一个“有人在用”）
        tokio::spawn(async move {
            process(&items[i]).await;      // → 通过 Arc 按下标取数据，不是借用外面的局部数据
        });
    }
}
```

对照比方：妥协办法 1 是“复印一份，夹在小票里一起交上去”，也就是 `clone`；妥协办法 2 是“把材料放进公共储物柜”，也就是 `Arc`。

这确实烦人。在 Go 里，你只需要写一个闭包（closure，可以存起来、以后再调用的小函数）`go func() { use(item) }()`，一行就完事。可在 Rust 里，所有权规矩逼着你想清楚两件事：这份数据归谁所有？它能活多久（也就是它的**生命周期**）？

### `tokio::spawn` 的替代方案

不是每个并发问题都得用 `spawn`。先补一句 `Send` 的事：`tokio::spawn` 用的是多线程的运行时，任务可能在几个工人之间转手，所以任务里的东西都必须能搬到别的流水线上去，也就是 `Send`。

下面三个工具，各自解开一种**不同**的约束。还接着用“交给服务台”的比方：

> **💡 生活比喻**
> - **`FuturesUnordered`——干脆不交出去。** 小票留在自己手里催。人不下班，桌上的东西就一直在，小票上写“到我桌上拿”也没关系。
> - **`LocalSet`——照样交给服务台，但只许眼前这个工人做。** 不能带去别处的东西也能用了；可你本人可能已经下班，小票上还是不许写借来的东西。
> - **`JoinSet`——照样交给服务台，外加一只装遥控器的篮子。** 两条要求一条也不少，只是多了一只篮子，方便你收回结果、叫停任务。
>
> 对应到程序里：小票是 Future，服务台是运行时，工人是线程；“到我桌上拿东西”是借用函数里的局部数据。

其中 `FuturesUnordered` 最不好懂，先单独打个比方。

> **💡 生活比喻**（`FuturesUnordered`：一个人看几口锅）
> 厨房里只有你一个厨师，灶上同时坐着几口锅：汤、粥、面。你不守着哪一口干等，而是挨个看一圈：“粥好了吗？面好了吗？”哪口锅先好，就先端哪道菜，上菜顺序是“谁先熟谁先上”。
>
> 因为你一直守在自己的厨房里，台面上的油盐酱醋随手就能用，不用每做一道菜就另买一份新调料。
>
> 只有一个风险：你要是中途停下来，埋头切上半个小时土豆，这期间谁也不去看锅，哪口锅先熟了也只能摆在灶上没人管。
>
> 对应到程序里：厨师是当前任务，几口锅是放进去的几个 Future；“挨个看一眼”是 poll（轮询，通俗地说就是催单）；“谁先熟谁先上”是结果按完成的先后顺序交出来。“台面上的调料随手用”是 Future 直接借用函数里的数据，不用 `clone`，也不用 `Arc`，因为它们从没离开过这个函数，也就不用满足 `'static`。“埋头切土豆”是其中一个 Future 在被催时做了很久的计算，别的 Future 就轮不到被催，全被卡住。

```rust
// ============================================================
// 重点：spawn 的三个替代品，各管一件事
// ============================================================

// --- 1. FuturesUnordered：彻底躲开 'static 限制 ---
use futures::stream::{FuturesUnordered, StreamExt};

async fn process_items(items: &[String]) {
    let futures: FuturesUnordered<_> = items
        .iter()
        .map(|item| async move {
            // ✅ 直接借用 item，不用 clone（道理见代码后面的讲解）
            process(item).await
        })
        .collect();
    // ↑ .collect() 把造出来的所有 Future 收进一个集合里

    // for_each：等这些 Future 一个一个做完，每做完一个就处理它的结果
    futures.for_each(|result| async move {
        println!("Result: {result:?}");
    }).await;
    // → 走到这里，所有 Future 都做完了
}

// --- 2. tokio::task::LocalSet：在当前线程上运行 !Send 的 Future ---
// ⚠️ 注意：它仍然需要 'static，只是不再要求 Send
// 什么时候用：你的任务要用 Rc、Cell、RefCell 这类 !Send 类型，
//             并且愿意放弃“多个线程一起跑”
use tokio::task::LocalSet;

let local_set = LocalSet::new();
local_set.run_until(async {
    tokio::task::spawn_local(async {
        // → 这里可以用 Rc、Cell 等 !Send 类型
        let rc = std::rc::Rc::new(42);
        println!("{rc}");
    }).await.unwrap();
}).await;

// --- 3. tokio::task::JoinSet（tokio 1.21+）：有人替你管着的一组任务 ---
// ⚠️ 注意：它仍然需要 'static + Send
// 它解决的是“怎么管理任务”，不是 'static 或 Send 的问题
// 什么时候用：任务是一个一个动态创建的，你需要盯着它们、批量取消、
//             或者按完成的先后顺序拿结果
use tokio::task::JoinSet;

async fn with_joinset() {
    let mut set = JoinSet::new();

    for i in 0..10 {
        // i 是 i32（带 Copy 标记的类型），用的时候自动复制一份带进闭包
        // 但如果闭包要用借来的数据，还是得用 Arc 或 clone
        set.spawn(async move {
            tokio::time::sleep(Duration::from_millis(100)).await;
            i * 2  // → 任务的返回值
        });
    }

    // join_next()：谁先做完就先给谁的结果（不是按 spawn 的先后顺序）
    while let Some(result) = set.join_next().await {
        println!("Task completed: {:?}", result.unwrap());
    }
    // → JoinSet 被 drop（扔掉）时，会自动 abort（中止）所有还没做完的任务
}
```

第 1 段把开头的 `process_items` 换了一种写法：给每个字符串各造一个 Future，全部装进一个 `FuturesUnordered`，最后等它们做完，每做完一个就打印一次结果。

为什么这样就能借用，不用 `clone`？关键在于这些 Future **没有被交给运行时**。`futures` 只是 `process_items` 里的一个局部变量，和它借来的 `items` 待在同一个函数里。运行时照样在催外层的任务，催到 `process_items` 这一段时，顺手把这几个 Future 也催了一遍。它们还活着，就说明 `process_items` 还没返回；`process_items` 没返回，借数据给它的调用者就不能把数据扔掉。编译器看得清这条链，所以放行了。

第 2、3 段走的还是“交出去”的路（`spawn_local`、`set.spawn`），所以 `'static` 一分都不能少。`LocalSet` 的道理不太直观，再打个比方。

> **💡 生活比喻**（`LocalSet`：只在 3 号窗口办）
> 银行大厅有个统一的叫号系统：单子进来，哪个柜员有空就派给谁，中途还可能换人接手。所以交给叫号系统的单子，用到的材料必须“拿到哪个窗口都没问题”。
>
> 可 3 号窗口有一件大家共用的东西：一本厚厚的户名总账，封面上的计数器记着“现在有几位柜员在用”，最后一位用完的人负责收好。这个计数器要靠人手拨，几个窗口同时抢着拨就会乱。所以行里定下规矩：这本总账不许离开 3 号窗口。
>
> 有人要用总账办业务，就不能走叫号系统。他把单子夹进 3 号窗口自己的待办夹，注明“由 3 号柜员本人、在这个窗口办”。
>
> 不过，夹子里的单子不一定马上轮到。也许填单的人早就离开了银行，柜员才看到它。所以单子上不能写“材料在我口袋里”，要用的材料必须随单附上。
>
> 对应到程序里：叫号系统是 `tokio::spawn` 加上多线程的运行时，任务可能落到任何一个工人（线程）手里；“拿到哪个窗口都没问题”就是 `Send`。那本不许离开窗口的总账是 `Rc` 这类 `!Send` 的值。待办夹是 `LocalSet`，夹单子是 `spawn_local`，柜员处理单子是 `run_until`：这些任务只在当前线程上跑，从不换人。“填单的人已经离开”是调用 `spawn_local` 的函数已经返回，所以任务照样不能借用局部数据，`'static` 还是躲不掉。

> **哪个工具解决哪个问题？**
>
> | 你遇到的约束 | 工具 | 避开 `'static`？ | 避开 `Send`？ |
> |---|---|---|---|
> | 没法让 Future 满足 `'static` | `FuturesUnordered` | ✅ 是 | ✅ 是 |
> | Future 是 `'static`，但是 `!Send` | `LocalSet` | ❌ 否 | ✅ 是 |
> | 需要跟踪或中止 spawn 出去的任务 | `JoinSet` | ❌ 否 | ❌ 否 |

> **📖 名词解释**（代码里的名字）
> - **`for_each`**：`FuturesUnordered` 自带的方法。你交给它一个小闭包，它就等集合里的 Future 全部做完，每做完一个，就调用一次这个闭包。
> - **`spawn_local`、`run_until`**：`spawn_local` 是 `LocalSet` 专用的 `spawn`，把任务登记进去；`run_until` 让当前线程一边催这些任务，一边等括号里写的那个 Future 做完。
> - **`Rc`、`Cell`、`RefCell`**：三种不带跨线程保护的类型。拿 `Rc` 来说，它和 `Arc` 一样是“几个人共用一件东西，记着有几人在用”，但它记数时不防着几个工人同时改。所以它没有 `Send` 标签，只能待在一条流水线上。
> - **`Copy`**：一种标记。带它的类型（比如整数）交给别人时会自动复制一份，自己这份还能接着用。

### 写库：让代码“与运行时无关”

如果你在写一个**库**，就别逼着用你的人绑定某个特定的运行时。

> **💡 生活比喻**
> 你开的是一家卖零件的铺子，顾客买回去要装进自己的机器。有的机器用 `tokio` 牌的发动机，有的用 `smol` 牌，还有的用 `async-std` 牌。要是你的零件上写着“只能装 `tokio` 牌发动机”，另外两类顾客就用不了。
>
> 更好的做法是：零件只按通用的接口来做。发动机选哪个牌子，让装机器的人自己决定。
>
> 对应到程序里：零件是你的库；发动机是运行时；装机器的人是写应用程序的人；通用的接口，就是标准库里的 `std::future::Future` 和不绑定运行时的 `futures` 工具箱。

```rust
// ============================================================
// 重点：写库时，不绑定任何一个运行时
// ============================================================
// 库里只用标准库的 Future 和 futures 这个 crate（包），不直接依赖 tokio。
// 用哪个运行时，由用你的库的应用程序自己定。
// ============================================================

// ❌ 不好的写法：库硬塞给用户一个 tokio 依赖
pub async fn my_lib_function() {
    tokio::time::sleep(Duration::from_secs(1)).await;
    // → 谁调用这个函数，谁就被迫把 tokio 也拉进来
}

// ✅ 好的写法：库只依赖标准库 + futures
pub async fn my_lib_function() {
    // 只做纯计算，不用任何运行时提供的东西
    do_computation().await;
}

// ✅ 好的写法：用泛型来接收 I/O 操作（读写网络、读写文件这类事）
// 由调用的人传进来一个“造 Future 的工厂”
pub async fn fetch_with_retry<F, Fut, T, E>(
    operation: F,
    max_retries: usize,
) -> Result<T, E>
where
    F: Fn() -> Fut,                    // 工厂：调用一次，就造出一个新的 Future
    Fut: Future<Output = Result<T, E>>, // 造出来的 Future：成功给 T，失败给 E
{
    for attempt in 0..max_retries {
        match operation().await {       // → 每次重试，都让工厂重新造一个 Future
            Ok(val) => return Ok(val),
            Err(e) if attempt == max_retries - 1 => return Err(e),
            // ↑ 只有到了最后一次尝试还失败，才把错误交出去
            Err(_) => continue,          // 中途失败：不算，接着重试
        }
    }
    unreachable!()
}
```

三段代码对号入座：第 1 段在库里用了 tokio 才有的 `tokio::time::sleep`，用你的库的人就被迫选 tokio。第 2 段不碰任何运行时；第 3 段要等 I/O，就把 Future 交给调用的人提供（`operation`），库自己不指名用哪个运行时。

> **经验法则**：写**库**，应该依赖 `futures` crate，而不是 `tokio`。
> 写**应用程序**，才去依赖 `tokio`（或者你选的别的运行时）。
> 这样，大家写的各种库才能一直像积木一样拼在一起用（整个生态系统的可组合性）。

> **📖 名词解释**
> - **crate / 标准库**：crate 是一个“包”（一整个程序或一个库）；标准库是 Rust 自带、不用另外下载的那个库。
> - **泛型（generics）**：带“空格”的代码模板，用的时候把具体类型填进去。函数名后面尖括号里的 `F`、`Fut`、`T`、`E`，就是四个空格。
> - **`Fn() -> Fut`**：一张能力清单（trait），意思是“能像函数一样调用，不收参数，调用后交出一个 `Fut`”。带这种能力的闭包，在这里叫**工厂**：调用一次，就造出一个新的 Future。
> - **`Result`**：一次操作的成功（`Ok`）或失败（`Err`）。这里成功时装的是 `T`，失败时装的是 `E`。
> - **`unreachable!()`**：一句写给程序的保证——“按我的逻辑，走不到这一行”。真走到了，程序就报错退出。
> - **I/O**：输入和输出，也就是读写网络、读写文件这类事。

<details>
<summary><strong>🏋️ 练习：FuturesUnordered 对比 spawn</strong>（点击展开）</summary>

**挑战**：同一个函数，用两种写法各写一遍——一种用 `tokio::spawn`（需要 `'static`），一种用 `FuturesUnordered`（借用数据）。这个函数接收 `&[String]`（一串字符串的只读借用），假装做一次异步（async）查找，然后返回每个字符串的长度。

先自己动手写一写，再回答：哪种写法需要 `.clone()`？哪种可以直接借用传进来的切片？

<details>
<summary>🔑 参考答案</summary>

```rust
// ============================================================
// 对比：spawn（必须 clone） vs FuturesUnordered（直接借用，不用复制）
// ============================================================

use futures::stream::{FuturesUnordered, StreamExt};
use tokio::time::{sleep, Duration};

// 版本 1：tokio::spawn —— 需要 'static，所以必须克隆
async fn lengths_with_spawn(items: &[String]) -> Vec<usize> {
    let mut handles = Vec::new();
    for item in items {
        let owned = item.clone(); // 必须克隆 —— spawn 需要 'static
        handles.push(tokio::spawn(async move {
            sleep(Duration::from_millis(10)).await;
            owned.len() // → 用的是归任务自己所有的数据（owned）
        }));
    }

    let mut results = Vec::new();
    for handle in handles {
        results.push(handle.await.unwrap());
        // → 按 spawn 的顺序一个一个等结果（串行 join）
    }
    results
}

// 版本 2：FuturesUnordered —— 借用数据，一次都不克隆
async fn lengths_without_spawn(items: &[String]) -> Vec<usize> {
    let futures: FuturesUnordered<_> = items
        .iter()
        .map(|item| async move {
            sleep(Duration::from_millis(10)).await;
            item.len() // ✅ 直接借用 item —— 不需要 clone
        })
        .collect();

    futures.collect().await
    // → collect() 按完成的先后顺序收集结果（最快做完的排在前面）
}

#[tokio::test]
async fn test_both_versions() {
    let items = vec!["hello".into(), "world".into(), "rust".into()];

    let v1 = lengths_with_spawn(&items).await;
    // v1 保持原来的插入顺序（因为是一个一个 await 的）

    let mut v2 = lengths_without_spawn(&items).await;
    v2.sort(); // FuturesUnordered 按完成顺序返回，所以要先排个序再比较

    assert_eq!(v1, vec![5, 5, 4]);
    assert_eq!(v2, vec![4, 5, 5]);
}
```

两个版本算出的答案相同，只是 `v2` 的顺序取决于谁先做完，所以要先排序再比较。

> **📖 名词解释**
> - **切片（slice）**：对着“一排连续的东西”开的取景窗。`&[String]` 就是“借来看一串字符串”，前面的 `&` 表示是借来的。
> - **`Vec`、`usize`**：`Vec` 是一个能装很多个值的列表；`usize` 是一种不带小数、不带负号的整数。函数交回来的，就是一串长度。
> - **`#[tokio::test]`**：写在测试函数头上的一行标注（一种宏，也就是会写代码的代码）。它会替你把 tokio 运行时启动好，让这个 `async` 测试函数能跑起来。
> - **`assert_eq!`**：断言“这两个值必须相等”。不相等，测试就失败。

**关键要点**：`FuturesUnordered` 能避开 `'static` 要求，靠的是把所有 Future 都放在当前任务上跑（任务不会被搬到别的线程）。代价是这些 Future 挤在同一个任务里，也就是“一个人看几口锅”：只要有一个 Future 埋头做长时间的 CPU 计算，别的 Future 就轮不到被 poll（催单），全被卡住。所以，CPU 密集型（“埋头算”）的活应该用 `spawn` 放到独立的线程上去做。

</details>
</details>

> **关键要点：当 Tokio 不合适时**
> - `FuturesUnordered`：在当前任务上并发运行多个 Future——没有 `'static` 要求
> - `LocalSet`：在单线程执行器（executor）上，让 `!Send` 的 Future 也能跑
> - `JoinSet`（tokio 1.21+）：给托管的 `spawn` 任务组配上自动清理，还能按完成的先后顺序取结果
> - 写库：只依赖 `std::future::Future` + `futures` crate，不直接依赖 tokio

> **另请参阅：** [第 8 章 — Tokio 深入探究](ch08-tokio-deep-dive.md)，看什么时候 spawn 才是对的工具；[第 11 章 — Stream 与 AsyncIterator](ch11-streams-and-asynciterator.md)，看另一个限制并发数量的工具 `buffer_unordered()`

***
