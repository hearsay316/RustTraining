# 10. 异步 trait 🟡

> **你将学到什么：**
> - 为什么在 trait 里写异步方法，等了这么多年才能正式使用
> - RPITIT：Rust 自带的写法，直接在 trait 里写异步方法（Rust 1.75 起）
> - 用 `dyn`（动态分发）时会卡在哪里，以及怎样用 `trait_variant` 处理 `Send` 约束
> - 异步闭包（Rust 1.85 起）：`async Fn()` 和 `async FnOnce()`

```mermaid
graph TD
    subgraph "异步 trait 的四种做法"
        direction TB
        RPITIT["RPITIT（Rust 1.75 起）<br/>直接在 trait 里写 async fn<br/>只能静态分发"]
        VARIANT["trait_variant<br/>自动生成要求 Send 的版本<br/>只能静态分发"]
        BOXED["Box&lt;dyn Future&gt;<br/>手动装进盒子<br/>适用范围最广"]
        CLOSURE["异步闭包（Rust 1.85 起）<br/>async Fn() / async FnOnce()<br/>用在回调和中间件里"]
    end

    RPITIT -->|"需要 Send 吗？"| VARIANT
    RPITIT -->|"需要 dyn 吗？"| BOXED
    CLOSURE -->|"取代"| BOXED

    style RPITIT fill:#d4efdf,stroke:#27ae60,color:#000
    style VARIANT fill:#e8f4f8,stroke:#2980b9,color:#000
    style BOXED fill:#fef9e7,stroke:#f39c12,color:#000
    style CLOSURE fill:#e8daef,stroke:#8e44ad,color:#000
```

这一章讲的是：怎样在 trait（能力清单）里写“要等一会儿才出结果”的方法，也就是异步方法。上面这张图是全章的地图：四个方框是四种做法，箭头告诉你什么情况下该换到哪一种。图里和“你将学到什么”里的词，现在看不懂没关系，先混个眼熟：

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。一个类型照着清单把事都做了，就叫“实现了这个 trait”。照着做的那个类型，本章叫它**实现者**。
> - **异步方法**：用 `async fn` 写的方法。调用它不会马上给结果，而是先给你一张 Future（取餐小票）。
> - **RPITIT**（Return Position Impl Trait In Trait，“在 trait 方法的返回值位置写 impl Trait”）：Rust 1.75 起，靠它可以直接在 trait 里写 `async fn`。
> - **静态分发**：程序还没跑，编译器就知道对面具体是哪个类型。
> - **动态分发（`dyn`）**：程序跑起来，才决定对面是哪个类型。
> - **dyn 兼容（dyn compatible）**：一个 trait 能用 `dyn` 来调用，就叫它 dyn 兼容。以前管这叫“对象安全（object safe）”。
> - **约束（bound）**：写在代码里的硬性要求，比如“返回的 Future 必须带着 `Send` 标签”。
> - **线程**：程序里一条独立干活的流水线，可以想成一个工人。
> - **`Send`**：一个标签，意思是“这个东西可以放心交给别的线程（工人）去用”。
> - **`trait_variant`**：一个过程宏（会写代码的代码）。替你把 trait 复制一份，并加上 `Send` 约束。
> - **闭包 / 异步闭包（async closure）**：闭包是一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。异步闭包是 `async` 版的：调用它先交回一张 Future，Rust 1.85 起可以用。
> - **回调**：先把一个小函数交给别人，等事情发生了，再由别人来调用它。
> - **中间件**：夹在“收到请求”和“处理请求”中间的一层，每个请求都要先经过它，比如记日志、查权限。
> - **编译器**：把你写的代码翻译成电脑能执行的指令的程序。翻译的时候，它会顺便检查代码有没有犯规。

顺着箭头读一遍。写新代码时，先从 RPITIT 出发，也就是直接在 trait 里写 `async fn`。如果你的任务要交给别的线程去跑（需要 `Send`），就走到 `trait_variant`。如果你想用 `dyn`（动态分发），就走到手动装盒子的做法。第四个方框是异步闭包，箭头上的“取代”是说：在回调这类场景里，它可以取代手动装盒子。

静态分发和动态分发，到底差在哪？先打个比方。

> **💡 生活比喻**（静态分发和动态分发）
> 假设你要点外卖，有两种办法。
>
> - **直接用某家店自己的点单小程序。** 这个小程序是专门为这家店做的，菜单长什么样、订单怎么送进后厨，全是为它量身定的。你一点“下单”，单子直接进这家店的后厨。这就像**静态分发**：程序还没跑，编译器就知道对面是哪个类型，干脆给它专门做一份代码。
> - **用一个“聚合点餐平台”，一个 App 点遍所有的店。** 平台自己不认识每家店的后厨，它只提一个要求：每家店都得按**同一套格式**接入，下单的界面、回执的格子，全都一样大。平台靠一本“商家通讯录”找到店家。这本通讯录就是 **vtable**。这就像**动态分发**：一份代码就能对付很多家店，但每家店交回来的东西必须是同一个规格。
>
> 对应到程序里：一家店 = 一个实现了 trait 的类型（实现者）；店自己的小程序 = 编译器为它专门抄的那份代码；聚合平台 = `dyn`；商家通讯录 = vtable；店交回来的回执 = 方法返回的值。

这一章一开始的麻烦，就出在“回执”上：`async fn` 交回来的 Future，每家“店”的都不一样大，而聚合平台的回执格只有一种尺寸。

## 历史：为什么要等这么多年

多年来，在 trait 里写异步方法，一直是 Rust 里大家最想要的功能。可它等了很多年才做到。难点在哪？先看代码：

```rust
// ============================================================
// 重点：在 trait 里写 async fn，难点到底在哪
// ============================================================
// async fn 其实就是返回一个 impl Future<Output = T>。
// 这个 Future 类型没有名字，每个实现者造出来的都不一样，占多大也各不相同。
// Rust 1.75（2023 年 12 月）靠 RPITIT，在静态分发这一边解决了这个问题。
// ============================================================

// Rust 1.75 之前这样写不可用，从 1.75 起稳定：
trait DataStore {
    async fn get(&self, key: &str) -> Option<String>;
    // 把这句简写还原成本来的完整写法（专业叫法：脱糖）：
    // fn get(&self, key: &str) -> impl Future<Output = Option<String>> + '_;
    //                                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    //                                      每个实现者造出来的类型都不一样
}
```

为什么在 Rust 1.75 之前编译不过？因为在 trait 方法的返回值位置写 `impl Trait`，那时还不支持。用大白话说：你写下 `async fn get`，编译器就在背后悄悄造出一个 Future 的类型。这个类型没有名字，而且**每个实现者造出来的都不一样**：方法体不同，造出来的类型就不同，占多大也就事先定不下来。编译器要给返回值留位置，就必须先知道它有多大。

回到点餐的比喻。“店自己的小程序”（静态分发）是为这家店量身定的，回执多大它早就知道，没问题。可“聚合平台”（`dyn`）有规矩：通讯录（vtable）里，每家店只能登记**一个固定格式的签名**。签名就是方法开头的那一行，写着这个方法叫什么、收什么、交回什么。用 `dyn` 调用的那一刻，程序事先并不知道会是哪家店，而它们的回执有多大，又事先说不准。所以，只要 trait 的方法返回 `impl Future`，这个 trait 就不 dyn 兼容，没法用 `dyn` 来调用。

### RPITIT：在 trait 里直接写 async fn

有了 RPITIT，你可以直接在 trait 里写 `async fn`。从 Rust 1.75 开始，这种写法在静态分发时可以直接用：

```rust
// ============================================================
// 重点：有了 RPITIT，就能直接在 trait 里写 async fn
//       （编译器自动帮你脱糖，也就是还原成完整写法）
// ============================================================
// 为什么行得通：静态分发时，编译器在编译期（程序还没跑的时候）
// 就知道具体是哪个类型，所以 Future 有多大它能算出来，
// 生成的调用代码一点多余的开销都没有。
// ============================================================

trait DataStore {
    async fn get(&self, key: &str) -> Option<String>;
}

struct InMemoryStore {
    data: std::collections::HashMap<String, String>,
}

impl DataStore for InMemoryStore {
    async fn get(&self, key: &str) -> Option<String> {
        self.data.get(key).cloned() // → 直接在 HashMap 里查
    }
}

// ✅ 用泛型来调用（静态分发）：
async fn lookup<S: DataStore>(store: &S, key: &str) {
    // → 编译器在这里为 S 抄一份专用代码（单态化）
    if let Some(val) = store.get(key).await {
        println!("{key} = {val}");
    }
}
```

对照比喻：`lookup` 用的是泛型，也就是带“空格”的代码模板，`S` 就是那个空格。谁来当 `S` 都行，只要它实现了 `DataStore`。这里填进去的是 `InMemoryStore`（它把数据存在一张 `HashMap` 里，也就是一种“按名字找东西”的存储结构），编译器就照着模板给它抄一份专用代码，这叫**单态化**。抄的时候它已经知道“这家店是谁”，Future 有多大算得出来，调用直接到位，不多花一点性能。这就是**零成本抽象**：写起来更方便，编译出来的代码却和亲手写的高效代码一样快。

### 用 dyn 会卡在哪，Send 约束又是什么

**用 dyn 的限制**：你不能直接用 `dyn DataStore`，因为编译器不知道返回的 Future 有多大：

```rust
// ============================================================
// 重点：为什么带 async fn 的 trait 用不了 dyn
// ============================================================
// trait 里只要有 async fn 方法，这个 trait 就不 dyn 兼容了（不能用 dyn 调用）。
// 原因：它返回的 impl Future 类型到底占多大，用 dyn 调用时事先定不下来。
// 代价：调用要绕两道弯（一次查 vtable 找到方法，一次 poll 装在里面的 Future）。
// poll（轮询）就是催问 Future：“好了吗？”
// 为什么只能这样：拿在手里的值占多大，必须事先说得清；
// 说不清的东西，只能装进一个大小固定的盒子里。
// ============================================================

// ❌ 这样不行：
// async fn lookup_dyn(store: &dyn DataStore, key: &str) { ... }
// 错误：trait `DataStore` 不 dyn 兼容（编译器原话：not dyn-compatible），
//       因为方法 `get` 是 async 的

// ✅ 解决办法：返回装进盒子的 Future（boxed future）
trait DynDataStore {
    fn get(&self, key: &str) -> Pin<Box<dyn Future<Output = Option<String>> + Send + '_>>;
    //                         ^^^^^^^^  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^  ^^
    //                         Pin 钉住     堆里存的 trait object Future           生命周期
}
```

办法是把 Future 装进一个盒子。东西放进 `Box`，其实是搬进了堆（仓库），你手里只留一个盒子。盒子永远一样大，里面装的是什么、有多大，都不影响盒子本身的大小。盒子的标签上只写一句“它是一张 Future 小票”，不写具体是哪一种，这就是 `dyn Future`。这样一来，聚合平台那种“统一尺寸的回执格”就塞得下了。

> **📖 名词解释**
> - **`Box`**：一种智能指针，也就是带额外管理功能的收纳盒。东西放进去，其实就搬进了堆（仓库），用完它会自动清理。
> - **堆（heap）**：程序里的“仓库”，空间大，但要登记，找起来比手边的文具盒（栈）慢一点。
> - **trait 对象（trait object）、`dyn Future`**：不写明具体是哪一种类型，只说“它实现了这个 trait”“它是一张取餐小票”。这样大小就固定了。
> - **`Pin`**：把东西钉在原地，不许它搬家。Future 被问到一半时，进度记录册里可能记着“自己的某个零件放在哪”，一旦搬家，这些记录就全错了，所以要先钉住。
> - **`'_`**：生命周期标记。这里表示返回的 Future 借着 `self`（调用方法的那个对象）的东西，能借多久，和借来的 `self` 一样长。
> - **dyn 兼容（dyn compatible）**：能用 `dyn` 来调用的 trait，就是 dyn 兼容的。方法返回 `impl Future` 的 trait，就不 dyn 兼容。

**Send 问题**：在多线程运行时里，用 spawn（把任务交给后台去跑）交出去的任务必须满足 `Send`。可 trait 里的异步方法，不会自动加上 `Send` 约束：

```rust
// ============================================================
// 重点：Send 约束和异步 trait
// ============================================================
// trait 里的 async fn 返回的 Future 是不是 Send，
// 全看方法体里有没有“跨过 .await 还在用”的 !Send 类型（比如 Rc）。
// ============================================================

trait Worker {
    async fn run(self); // 这个 Future 可能是 Send，也可能不是
}

struct MyWorker;

impl Worker for MyWorker {
    async fn run(self) {
        // 用了 Rc —— 它是 !Send 类型
        let rc = std::rc::Rc::new(42);
        some_work().await;          // ⚠️ Rc 跨过了 .await 点
        println!("{rc}");
        // → 所以这个方法生成的 Future 是 !Send 的
    }
}

// ❌ 编译失败——返回的 Future 不是 Send 的（因为 Rc 不是 Send 的）：
// tokio::spawn(worker.run()); // spawn 要求 Send + 'static
//
// 注意：这里的参数写的是 self（把 self 整个拿过来），而不是 &self。
// 原因：tokio::spawn 还要求 'static——一个借着 &self 的 Future，
// 做不到 'static。所以就算去掉 Rc，`async fn run(&self)` 也没法 spawn。
```

> **💡 生活比喻**（任务可以换人接手）
> 把线程想成一个工人，多线程运行时就是有好几个工人的服务台。你把一项任务交给服务台（这个动作叫 spawn）。服务台可能随手把它转给任何一个工人去做，所以这项任务随身带的每一样东西，都必须贴着“可以换人拿”的标签。这个标签就是 `Send`。
> `Rc` 是“几个人共用一件东西，上面记着现在有几人在用”的收纳盒。可是它的人数只能在**同一个工人的桌上**数：东西一旦被转给别的工人，这个数就可能数乱。所以 `Rc` 没有 `Send` 标签，这种类型叫 `!Send`（感叹号读作“不是”）。
>
> 对应到程序里：工人 = 线程；任务随身带的东西 = Future 里记着的变量；标签 = `Send`；只能在一张桌上数的收纳盒 = `Rc`。

坑在哪：写 trait 的人什么都没写；实现的人一不小心用了 `Rc`；而调用的人要到 spawn 的那一刻，才发现编译不过。Rust 不肯自动加上 `Send`，是因为加了以后 trait 就不通用：只想在单线程里跑的实现者，也被迫满足一个用不上的要求。

> **📖 名词解释**
> - **spawn**：把一个任务交给运行时，让它到后台去跑。
> - **跨越 `.await`**：一个变量在 `.await` 之前就有，`.await` 之后还在用。任务停下来等的时候，这个变量会跟着 Future 一起被存起来。
> - **`!Send`**：没有 `Send` 标签的类型，不能交给别的线程。
> - **`'static`**：生命周期标记，意思是“在程序运行的整个期间都在”。spawn 出去的任务不能带着向别人借来的东西，因为借出的人可能早就走了。所以 spawn 除了要 `Send`，还要 `'static`。

### trait_variant：自动生成 Send 版本

`trait_variant` 是一个 crate（包），来自 Rust 异步工作组。它能自动生成一个 `Send` 变体。变体是同一张能力清单的另一个版本，只多一条要求：所有方法返回的 Future 都必须能换线程：

> **💡 生活比喻**（trait_variant 是一枚印章）
> 宏（macro）是“会写代码的代码”，像一枚印章：编译之前，它替你盖出一模一样的一段代码。`#[trait_variant::make(SendDataStore: Send)]` 就是一枚印章，盖在你的 trait 上。盖下去，你就有**两份**能力清单：原来那份 `DataStore`，和印章新盖出来的 `SendDataStore`。两份清单上的方法一模一样，只有一点不同：新那份要求所有方法交回的 Future 都贴着 `Send` 标签。

```rust
// ============================================================
// 重点：trait_variant::make 自动生成“要求 Send”的版本
// 原理：这个宏先读一遍你的 trait，再照着盖出第二个 trait，
//   给方法签名里所有的 impl Future 都补上 Send 约束。
// ============================================================

// Cargo.toml: trait-variant = "0.1"

#[trait_variant::make(SendDataStore: Send)]  // 自动生成 SendDataStore trait
trait DataStore {
    async fn get(&self, key: &str) -> Option<String>;
    async fn set(&self, key: &str, value: String);
}

// 现在你有两个 trait：
// - DataStore：返回的 Future 不要求是 Send（适合单线程场景）
// - SendDataStore：所有 Future 都要求是 Send（适合多线程场景）
// 两者方法相同。实现者只需实现 DataStore；
// 如果你的 Future 是 Send 的，编译器自动为你生成 SendDataStore 的实现。

// 需要 spawn 任务的时候，就用 SendDataStore：
async fn spawn_lookup<S: SendDataStore + 'static>(store: Arc<S>) {
    tokio::spawn(async move {
        store.get("key").await;
        // → 编译器确认这个 Future 满足 Send + 'static
    });
}

// ⚠️ 注意：trait_variant 不启用动态分发（用 dyn 调用）。
// 生成的 trait 仍然使用 `impl Future`，所以 `dyn SendDataStore`
// 不 dyn 兼容。需要动态分发时，
// 仍然要手动返回 Box::pin（参见上面的做法），或者使用 `async-trait` crate。
```

这段代码做了什么：你只写了一份 `DataStore`，印章替你多盖出一份 `SendDataStore`。想 spawn 任务的人，只要把要求写成 `S: SendDataStore + 'static`，编译器就替他把关：这个类型交回的 Future 一定带着 `Send` 标签。参数里的 `Arc<S>` 和 `Rc` 一样是共用收纳盒，不同的是它可以交给别的工人。不过印章管不了动态分发：盖出来的清单，方法返回的仍然是 `impl Future`，所以 `dyn SendDataStore` 还是用不了。

### 快速参考：四种做法对比

把这一章的做法放进一张表里。先认识表头：

> **📖 名词解释**
> - **静态分发 / 动态分发**：这两列打 ✅，表示这种做法能在对应的分发方式下使用。
> - **隐式 / 显式**：“隐式”是没明说，全看方法体里怎么写（用了 `Rc` 之类，Future 就不是 `Send`）；“显式”是白纸黑字写在签名里，由编译器把关。
> - **语法开销**：为了用它，你要多写多少额外的代码和标注。
> - **过程宏**：一种更复杂的宏。它先读一遍你写的代码，再生成新的代码。

| 方法 | 静态分发 | 动态分发 | Send | 语法开销 |
|----------|:---:|:---:|:---:|:---:|
| trait 里直接写 `async fn`（RPITIT） | ✅ | ❌ | 隐式 | 无 |
| `trait_variant` | ✅ | ❌ | 显式 | `#[trait_variant::make]` |
| 手动 `Box::pin` | ✅ | ✅ | 显式 | 高 |
| `async-trait` crate | ✅ | ✅ | `#[async_trait]` 宏负责 | 中（过程宏） |

> **建议**：写新代码（Rust 1.75 起）时，优先用原生的异步 trait，也就是 Rust 自带的写法。
> 需要把任务 spawn 出去、要 `Send` 约束时，加上 `trait_variant`。
> 需要 `dyn` 分发（动态分发）时，用手动的 `Box::pin`，或者 `async-trait` crate。
> 原生的静态分发写法，是一种零成本抽象。

### 异步闭包（Rust 1.85 起）

从 Rust 1.85 开始，异步闭包正式稳定。它是一种特别的闭包：能“捕获环境”（记住外面用到的变量），调用之后先交回一张 Future：

```rust
// ============================================================
// 重点：异步闭包取代了“返回 Future 的普通闭包”这种老写法
// 好处：省掉套两层的模板代码，异步回调的签名更简洁、更自然。
// ============================================================

// 1.85 之前：别扭的写法
let urls = vec!["https://a.com", "https://b.com"];
let fetchers: Vec<_> = urls.iter().map(|url| {
    let url = url.to_string();
    // 返回一个普通闭包，它里面再返回一个 async 块
    // 套了两层：|| → async {}
    move || async move { reqwest::get(&url).await }
}).collect();

// 1.85 之后：异步闭包直接能用
let fetchers: Vec<_> = urls.iter().map(|url| {
    async move || { reqwest::get(url).await }
    // ↑ 这是一个 async 闭包 —— 记住了 url，调用它时返回一个 Future
}).collect();
```

这段代码做了什么：给一串网址，每个网址做一个“去下载”的闭包。1.85 之前要套两层：外面是普通闭包，里面再返回一个 `async` 块。有了异步闭包，写 `async move || { ... }` 就够了：它记住 `url`，调用时交回一张 Future。

> **📖 名词解释**
> - **捕获**：闭包把外面用到的变量记住，留着自己以后用。
> - **`move`**：写在闭包前面，意思是把用到的变量直接拿过来（所有权归它，也就是东西彻底归它了），而不是借。
> - **`reqwest`**：一个常用的 Rust 网络库。`reqwest::get` 的意思是“向这个网址发一个请求，等对方回应”。
> - **借用**：向主人借来用一用，东西还是别人的。只读借用（`&`）只能看，不能改；可写借用（`&mut`）可以改。

异步闭包会实现三个新的 trait：`AsyncFn`、`AsyncFnMut`、`AsyncFnOnce`。普通闭包也有三个对应的 trait，两边一一对应：

- `AsyncFn` 对应 `Fn`：可以反复调用，调用时只是看它记住的变量，不去改。
- `AsyncFnMut` 对应 `FnMut`：可以反复调用，调用时可以改动它记住的变量。
- `AsyncFnOnce` 对应 `FnOnce`：只能调用一次，调用时把它记住的东西整个用掉。

下面这个泛型函数 `retry`，就用 `AsyncFn` 来接收一个异步闭包：

```rust
// ============================================================
// 重点：用 AsyncFn 这个 trait 来接收一个异步闭包
// ============================================================
// 和老写法 Fn() -> impl Future<Output = T> 比：
//   AsyncFn() -> T 写起来更短，意思也更清楚
// ============================================================

// 一个泛型函数：一遍一遍地试，接收一个 async 闭包当参数
async fn retry<F>(max: usize, f: F) -> Result<String, Error>
where
    F: AsyncFn() -> Result<String, Error>, // → 一个返回 Future 的闭包
{
    for _ in 0..max {
        if let Ok(val) = f().await {        // → 调用闭包，再等它返回的 Future
            return Ok(val);                 // → 成功了：把结果交出去
        }
    }
    f().await // → 循环里都没成功：最后再试一次，这一次不管成败，结果都原样交出去
}
```

> **💡 生活比喻**（三个 trait 的三种使用规矩）
> 这三个 trait 的区别，就像三样东西的使用规矩：
> - `AsyncFn` 像**公用字典**：谁都能反复查，但不能往上写字（只读借用）。
> - `AsyncFnMut` 像**记账本**：可以反复用，每用一次可以往上记一笔（可写借用）。
> - `AsyncFnOnce` 像**一次性门票**：只能用一次，用掉就没了（把它记住的东西整个拿走，所有权也跟着交出去）。
>
> 对应到程序里：“用一次” = 调用一次闭包；“写不写字” = 改不改它记住的变量。

这段代码做了什么：`retry` 会一遍一遍地试。循环最多转 `max` 圈，每一圈都调用一次传进来的异步闭包；失败了就悄悄略过，接着试下一圈。哪一圈成功了，马上把结果交出去。要是 `max` 圈都没成功，循环结束后会再调用一次，并把这一次的结果原样交出去（`Ok` 或 `Err`）。所以循环里一次都没成功时，闭包一共被调用 `max + 1` 次。

> **迁移提示**：如果你有旧代码用的是 `Fn() -> impl Future<Output = T>`，可以考虑换成 `AsyncFn() -> T`，签名更清楚。

<details>
<summary>🏋️ <strong>练习：设计一个异步服务的 trait</strong>（点击展开）</summary>

**挑战**：设计一个 `Cache` trait（缓存：把数据先存起来，下次直接取用）。它有两个异步方法：`get`（按 key 取数据）和 `set`（存数据）。给它写两种实现：一种用 `HashMap`（数据直接放在内存里），一种假装是 Redis（一个常见的数据库，通常要通过网络访问），用 `tokio::time::sleep` 模拟网络延迟。最后写一个泛型函数，两种实现都能传进去用。

先自己动手写一写，再展开看答案。

<details>
<summary>🔑 参考答案</summary>

```rust
// ============================================================
// 练习：Cache trait — 看看异步 trait 的静态分发能做什么
// ============================================================
// 同一个 trait，两种实现：
//   MemoryCache → 没有延迟，直接操作 HashMap
//   RedisCache  → 假装有网络延迟（用 sleep 模拟）
// ⚠️ 注意：这里用的是 tokio::sync::Mutex——专门给异步代码用的锁。
//    拿钥匙（加锁）这一步也要 .await，能避免“拿着钥匙跨过 .await”造成的死锁。
//    （死锁：几个任务互相等对方让开，结果谁都动不了。）
// ============================================================

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::time::{sleep, Duration};

trait Cache {
    async fn get(&self, key: &str) -> Option<String>;
    async fn set(&self, key: &str, value: String);
}

// --- 内存实现 ---
struct MemoryCache {
    store: Mutex<HashMap<String, String>>,
}

impl MemoryCache {
    fn new() -> Self {
        MemoryCache {
            store: Mutex::new(HashMap::new()),
        }
    }
}

impl Cache for MemoryCache {
    async fn get(&self, key: &str) -> Option<String> {
        self.store.lock().await.get(key).cloned()
        // → 拿到钥匙（加锁）→ 按 key 查找 → 返回一份拷贝（装在 Option 盒子里）
    }

    async fn set(&self, key: &str, value: String) {
        self.store.lock().await.insert(key.to_string(), value);
        // → 拿到钥匙（加锁）→ 存进一对 key 和 value → 出了这一行，钥匙自动还回去（解锁）
    }
}

// --- 假装的 Redis 实现 ---
struct RedisCache {
    store: Mutex<HashMap<String, String>>,
    latency: Duration, // 假装网络来回一趟要花的时间
}

impl RedisCache {
    fn new(latency_ms: u64) -> Self {
        RedisCache {
            store: Mutex::new(HashMap::new()),
            latency: Duration::from_millis(latency_ms),
        }
    }
}

impl Cache for RedisCache {
    async fn get(&self, key: &str) -> Option<String> {
        sleep(self.latency).await; // ← 假装在等网络来回一趟
        self.store.lock().await.get(key).cloned()
    }

    async fn set(&self, key: &str, value: String) {
        sleep(self.latency).await; // ← 假装在等网络来回一趟
        self.store.lock().await.insert(key.to_string(), value);
    }
}

// --- 泛型函数：任何实现了 Cache 的类型都能用 ---
async fn cache_demo<C: Cache>(cache: &C, label: &str) {
    cache.set("greeting", "Hello, async!".into()).await;
    let val = cache.get("greeting").await;
    println!("[{label}] greeting = {val:?}");
    // → 静态分发：编译器给 MemoryCache 和 RedisCache 各抄一份专用代码
}

#[tokio::main]
async fn main() {
    let mem = MemoryCache::new();
    cache_demo(&mem, "memory").await;

    let redis = RedisCache::new(50);
    cache_demo(&redis, "redis").await;
}
```

> **📖 名词解释**
> - **`HashMap`**：一种“按名字找东西”的存储结构。给它一个 key（名字），它帮你找到对应的 value（值）。
> - **`Mutex`**：一间一次只能进一个人的房间。进去拿钥匙（加锁），出来把钥匙还回去（解锁）。这里的 `tokio::sync::Mutex` 是给异步代码用的版本，拿钥匙这一步也要 `.await`。
> - **`tokio::time::sleep`**：让异步任务先等一段时间再往下做。等的时候，它不会卡住别的任务。例子里的 50 表示等 50 毫秒。
> - **`#[tokio::main]`**：写在 `main` 函数上面的一枚“印章”，帮你启动 tokio 运行时。

**关键要点**：同一个泛型函数，靠静态分发就能同时用在两种实现上。不用把 Future 装进盒子，也就不用去堆上给它申请地方（这叫“分配”），省下了这份开销。如果你要把这些 Future 交给多线程运行时去 spawn，就加上 `trait_variant::make(SendCache: Send)`，拿到 `Send` 约束。要用动态分发的话，用手动的 `Box::pin`，或者 `async-trait` crate。

</details>
</details>

> **关键要点：异步 trait**
> - 从 Rust 1.75 开始，你可以直接在 trait 里写 `async fn`（不再需要 `#[async_trait]` 这个 crate）
> - `trait_variant::make` 自动生成用来 spawn 任务的 `Send` 变体（只能在静态分发下用）
> - 异步闭包（`async Fn()`）在 Rust 1.85 稳定——适合用在回调和中间件里
> - 对性能很关键的代码，优先选静态分发（`<S: Service>`），别用 `dyn`

> **另请参阅：** [第 13 章 — 生产模式](ch13-production-patterns.md) 认识 Tower 库里的 `Service` trait；[第 6 章 — 手工构建 Future](ch06-building-futures-by-hand.md) 学习怎样手动实现 trait

***
