## 学习路线和下一步 {#learning-path-and-next-steps}

> **你将学到什么：** 一份安排得清清楚楚的学习路线（第 1–2 周、第 1–3 个月及以后），推荐的书和学习资源，
> C# 开发者常踩的坑（所有权没弄明白、跟借用检查器较劲），
> 还有用 `tracing` 做结构化可观测性，以及 `tracing` 和 `ILogger` 的对比。
>
> **难度：** 🟢 入门

先打个比方。

> **💡 生活比喻**
> 这份学习路线像一张登山行程表。头一两周在山脚：把装备穿戴整齐，在最缓的坡上练基本动作。头两个月走到半山腰，练更花力气的动作。第三个月以后再往高处走，最后自己找一座山来爬。行程表没写“哪一天必须走到哪儿”，它只告诉你：先练什么，后练什么。
>
> 对应到程序里：山脚的装备是开发环境；缓坡上的基本动作是所有权和错误处理；半山腰练的是集合、迭代器、trait 和泛型；高处是并发和内存管理；自己找的那座山，是你动手做的项目。

### 马上要做的事（第 1–2 周）

1. **把开发环境搭好**
   - 通过 [rustup.rs](https://rustup.rs/) 安装 Rust
   - 配置 VS Code，装上 `rust-analyzer` 扩展
   - 用 `cargo new hello_world` 建你的第一个项目

2. **把基础练熟**
   - 做一些简单的练习，练所有权
   - 写几个函数，参数用不同的类型（`&str`、`String`、`&mut`）
   - 实现简单的结构体和方法

3. **练习错误处理**
   - 把 C# 的 try-catch 代码改成基于 `Result` 的写法
   - 练习 `?` 运算符和 `match` 语句
   - 实现自己的错误类型

### 中期目标（第 1–2 个月）

1. **集合和迭代器**
   - 把 `Vec<T>`、`HashMap<K,V>` 和 `HashSet<T>` 用熟
   - 学会这些迭代器方法：`map`、`filter`、`collect`、`fold`
   - 练一练 `for` 循环和迭代器链，比一比两种写法

2. **trait 和泛型**
   - 实现常见的 trait：`Debug`、`Clone`、`PartialEq`
   - 写泛型函数和泛型结构体
   - 弄懂 trait 约束和 `where` 子句

3. **项目的结构**
   - 把代码整理进一个个模块
   - 弄懂 `pub` 可见性
   - 会用从 crates.io 上找来的外部 crate

### 进阶主题（第 3 个月及以后）

1. **并发**
   - 了解 `Send` 和 `Sync` 这两个 trait
   - 用 `std::thread` 做基本的并行
   - 探索怎样用 `tokio` 写异步程序

2. **内存管理**
   - 弄懂 `Rc<T>` 和 `Arc<T>` 是怎样表示共享所有权的
   - 学会什么时候该用 `Box<T>` 把数据分配到堆上
   - 掌握复杂情况下的生命周期

3. **做真实的项目**
   - 用 `clap` 做一个 CLI 工具
   - 用 `axum` 或 `warp` 做一个 Web API
   - 写一个库，发布到 crates.io

> **📖 名词解释**（路线里出现的名字，前面各章大多讲过，这里再认一遍）
> - **rustup、VS Code、rust-analyzer**：rustup 是 Rust 的安装工具；VS Code 是一个编辑器（写代码用的软件）；rust-analyzer 是装在它里面的扩展（插件），让编辑器“看懂”Rust 代码，帮你补全、指出错误。
> - **`Vec<T>`、`HashMap<K,V>`、`HashSet<T>`**：三种集合。`Vec` 是一列按顺序排的元素；`HashMap` 是按名字查值的表（`K` 是名字，`V` 是值）；`HashSet` 是一盒互不重复的元素。
> - **`map`、`filter`、`collect`、`fold`**：四个常用的迭代器方法：逐个变换、筛选、收集成一个集合、把元素一个个合并进一个累计值。把好几步用点号串成一长条，叫迭代器链。
> - **`Debug`、`Clone`、`PartialEq`**：三张常见的 trait（能力清单）：会把自己打印成文字给开发者看；会复制出一份自己；能和同类型的值比较相等。
> - **`Send` 和 `Sync`**：两张和线程有关的清单。`Send`：这种东西可以放心地交到另一个线程手里；`Sync`：这种东西可以放心地让几个线程同时共用。
> - **共享所有权、`Rc<T>` 和 `Arc<T>`**：一件东西不止一个主人，叫共享所有权。`Rc` 和 `Arc` 是两种“几个人共用一件东西”的收纳盒，上面记着“现在有几人在用”，最后一个走的人负责关灯。
> - **`Box<T>` 和堆**：`Box<T>` 是一个收纳盒，它把里面的数据放到堆（heap）上。堆是仓库，空间大，但要登记、找起来慢一点。
> - **CLI 和 `clap`**：CLI 是命令行（command-line interface）：不靠鼠标点窗口，而是在一个文字窗口里敲命令、看文字结果。`clap` 是 Rust 里专门解析命令行参数的包。
> - **Web API、`axum` 和 `warp`**：Web API 是服务器程序提供给别的程序调用的一组接口，比如“查订单”“下订单”。`axum` 和 `warp` 都是 Rust 里用来写这种网络服务的包。
> - **库（library）**：给别人借来用的一包代码，自己不能单独运行。

### 推荐的学习资源

#### 推荐的书

- **"The Rust Programming Language"**（网上免费）——Rust 官方出的书
- **"Rust by Example"**（网上免费）——全是能动手跟着做的例子
- Jim Blandy 写的 **"Programming Rust"**——技术上的讲解很深入

#### 网上资源

- [Rust Playground](https://play.rust-lang.org/)——在浏览器里直接试代码
- [Rustlings](https://github.com/rust-lang/rustlings)——互动式的练习
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)——实用的例子

#### 练手的项目

1. **命令行计算器**——练习枚举和模式匹配
2. **文件整理器**——练习和文件系统打交道，以及错误处理
3. **JSON 处理器**——学习 serde 和数据转换
4. **HTTP 服务器**——理解异步编程和网络
5. **数据库相关的库**——掌握 trait、泛型和错误处理

> **📖 名词解释**
> - **Rustlings**：一套互动式的练习题，照着题目动手改代码来学 Rust。
> - **serde**：Rust 里一个很常用的库，用来做序列化和反序列化——把数据打包成文字或字节，方便保存和运输；拆包还原。
> - **JSON**：一种通用的文字格式，用“名字: 值”的写法表示数据，人和程序都容易读。
> - **数据转换（data transformation）**：把数据从一种样子变成另一种样子，比如把读进来的 JSON 变成程序里的结构体。
> - **文件系统（filesystem）**：电脑上文件和文件夹的组织方式。和文件系统打交道，就是让程序去读、写、移动文件和文件夹。
> - **HTTP**：浏览器和网站（还有程序和网络服务）之间说话用的规矩。HTTP 服务器就是按这套规矩回应请求的程序。

### C# 开发者常踩的坑 {#common-pitfalls-for-c-developers}

下面三个坑，C# 开发者最容易踩到。每个坑都配了两段代码：一段是别这样做，一段是这样做。

#### 所有权没弄明白

先打个比方。

> **💡 生活比喻**
> 你有一本书。把书**送人**（move）之后，它就是同学的了，你不能再拿来看。想自己留着，就把书**借**给他看（引用，reference），或者**复印一份**给他（`clone`）。
>
> 对应到程序里：`takes_ownership(s)` 是送人，`borrows_string(&s)` 是借给他看，`s` 是那本书。

```rust
// 别这样做：还想用已经交出去（move）的值
fn wrong_way() {
    let s = String::from("hello");
    takes_ownership(s);
    // println!("{}", s); // 出错：s 已经被交出去了（move）
}

// 这样做：需要的时候，用引用借用，或者 clone 一份
fn right_way() {
    let s = String::from("hello");
    borrows_string(&s);
    println!("{}", s); // 没问题：这里 s 还归原来的主人
}

fn takes_ownership(s: String) { /* s 在这里被交出去（move） */ }
fn borrows_string(s: &str) { /* s 在这里只是被借用 */ }
```

`wrong_way` 是错的做法：`takes_ownership(s)` 把 `s` 整个交了出去，`s` 从此作废，所以再用 `println!` 打印它，编译器就报错（那一行被注释掉了）。`right_way` 是对的做法：`borrows_string(&s)` 只是借来用一用，`s` 还在原来的主人手里，后面照样能打印。最后两行是那两个函数。参数写 `s: String`，东西就被接走了；写 `s: &str`，只是借来用。

#### 跟借用检查器较劲

> **💡 生活比喻**
> 还是那本书。同一时刻，可以有很多人借去只看不写；可只要有人借去在上面做笔记（可写借用），别人就既不能再借去写，也不能借去看。想轮到下一个人写，得等上一个人先还回来。所以借的时间越短，别人等得越少。
>
> 对应到程序里：借去写是 `&mut v`；还回来，是 `r1` 离开作用域（它所在的那对大括号结束了）。

```rust
// 别这样做：同时有好几个可写借用
fn wrong_borrowing() {
    let mut v = vec![1, 2, 3];
    let r1 = &mut v;
    // let r2 = &mut v; // 出错：同一个东西不能可变地借用不止一次
}

// 这样做：缩短可写借用的作用范围
fn right_borrowing() {
    let mut v = vec![1, 2, 3];
    {
        let r1 = &mut v;
        r1.push(4);
    } // r1 到这里就离开作用域了
    
    let r2 = &mut v; // 没问题：此刻没有别的可写借用
    r2.push(5);
}
```

`wrong_borrowing` 里，`r1` 已经拿着 `v` 的可写借用，还想再来一个 `r2 = &mut v`，编译器不让：同一个东西不能同时借给两个人写。`right_borrowing` 把 `r1` 关在一对大括号里，大括号一结束，`r1` 就离开作用域，相当于借条作废；这时再把 `v` 可写地借给 `r2`，就没问题了。

#### 以为会有 null

> **💡 生活比喻**
> Rust 里没有 null 这种东西，只有两种明明白白的情况：盒子里有东西，或者盒子是空的。拆盒子之前，必须先看一眼是哪一种。
>
> 对应到程序里：盒子是 `Option<T>`；“有东西”是 `Some(s)`，“是空的”是 `None`；看一眼是哪种，就是 `match`。

```rust
// 别这样做：指望有类似 null 的东西
fn no_null_in_rust() {
    // let s: String = null; // Rust 里没有 null！
}

// 这样做：明明白白地用 Option<T>
fn use_option_instead() {
    let maybe_string: Option<String> = None;
    
    match maybe_string {
        Some(s) => println!("Got string: {}", s),
        None => println!("No string available"),
    }
}
```

Rust 里根本没有 null，所以 `let s: String = null;` 这样的代码写不出来（例子把它注释掉了）。要用“可能有、也可能没有”的值，就明明白白地写 `Option<String>`。例子里 `maybe_string` 是 `None`，也就是空的；`match` 把两种情况都列了出来，程序走到 `None` 那一支，打印出 `No string available`。

> **📖 名词解释**
> - **借用检查器（borrow checker）**：编译器里专门盯着“借东西的规矩”的那位检查员。你没守规矩，它就报错，并告诉你错在哪一行、为什么错。
> - **move、引用和 `clone`**：move 是把东西整个交出去；引用（reference）是借来用一用，写法是在变量前面加 `&`；`clone` 是复制出一份新的。
> - **可写借用**：用 `&mut` 借来的东西可以改。规矩是：很多人可以同时只读借，但同一时刻只能有一个人可写借。
> - **作用域（scope）**：一对大括号包住的那段代码。变量离开自己所在的作用域，就不能再用了。
> - **`Option<T>`、`Some` 和 `None`**：`Option` 是“可能有、也可能没有”的盒子：有东西时是 `Some(东西)`，没有时是 `None`。

### 最后的几条建议

1. **拥抱编译器**——Rust 编译器报的错是在帮你，不是在跟你作对
2. **从小处开始**——先写简单的程序，再一点点加上复杂的东西
3. **读别人的代码**——研读 GitHub 上流行的 crate
4. **开口求助**——Rust 社区很友好，也很乐意帮忙
5. **经常练习**——多练，Rust 的概念就会变得自然而然

> **📖 名词解释**
> - **学习曲线（learning curve）**：学会一门新技术要花的功夫。
> - **内存安全（memory safety）**：程序不会去碰不该碰的内存，比如不会读到已经作废的数据。
> - **无畏并发（fearless concurrency）**：Rust 的一个有名说法。写并发的代码不用害怕，因为有类型系统替你把关。

记住：Rust 有一条学习曲线，要学会它得下一番功夫；但这份功夫会换来内存安全、高性能和无畏并发。所有权系统乍一看处处限制你，到后来却会变成一件得力的工具，帮你写出正确、高效的程序。

---

**恭喜你！** 到现在，你已经为“从 C# 转到 Rust”打下了扎实的底子。先从简单的项目做起，学习的过程别着急，再一步步做出更复杂的应用程序。Rust 在安全和性能上的好处，会让你一开始花下去的学习功夫物有所值。

<!-- ch16.2a: Structured Observability with tracing -->
## 结构化可观测性：`tracing` 对比 ILogger 和 Serilog

先打个比方。

> **💡 生活比喻**
> 普通日志像随手写的便条：“处理了 12345 号订单。”人看得懂，可电脑想查出“金额是 99.95 的订单有哪些”，就得先猜这句话里哪一段才是金额。
>
> **结构化日志**像一张登记表，每一格都有名字：“订单编号：12345”“顾客：Alice”“金额：99.95”。电脑照着格子名直接取数，不用猜。
>
> **span** 像挂在胸前的工牌：进入“处理订单”这道工序时领一块，上面写着“订单编号 12345”。戴着它期间记的每一条，都自动带上工牌上的信息，一看就知道属于哪道工序。交回工牌时，还会记下这道工序是几点开始、几点结束的。所以一个 span 记下的，是一段有名字的时间：从哪儿开始，到哪儿结束，中间带着哪些信息。
>
> 对应到程序里：登记表上的格子是**字段**（field），写成 `order_id = 12345` 这种“名字 = 值”；工牌是 span。

> **📖 名词解释**
> - **记日志（logging）**：程序运行时，把“发生了什么事”一条条记下来，出了问题好往回查。
> - **结构化日志（structured logging）**：日志里的数据不拼成一句话，而是“名字 = 值”一格一格地记，电脑能直接按名字取出来。
> - **可观测性（observability）**：从程序外面能看清程序里面在干什么的能力。日志和追踪都是它的手段。
> - **`ILogger`、Serilog、NLog**：C# 里常用的三种记日志的工具。`ILogger` 是 .NET 自带的；Serilog 和 NLog 是另外两个日志库。
> - **`log` crate**：Rust 里最基础的日志包（crate 就是“包”）。它只定下“怎样记”的规矩，按要紧程度分级别（level）记，比如出错了记 `error`，正常运行的情况记 `info`。

C# 开发者已经习惯用 `ILogger`、**Serilog** 或 **NLog** 来做**结构化日志**（structured logging）：每条日志消息都带着一组有类型的“键值对”属性（值是数字就还是数字，是文字就还是文字）。Rust 的 `log` crate 只提供基本的分级日志；而要做带 span、懂异步、支持分布式追踪的结构化可观测性，正式上线的产品里，大家公认的标准是 **`tracing`**。

### 为什么选 `tracing`，而不是 `log`

下面这张表从几个方面比较 `log` 和 `tracing`，最右边一列是 C# 里对应的东西。✅ 表示有这个功能，❌ 表示没有。表里新出现的名字，在表后有解释。

| 功能 | `log` crate | `tracing` crate | C# 里对应的东西 |
|---------|------------|-----------------|----------------|
| 分级的消息 | ✅ `info!()`、`error!()` | ✅ `info!()`、`error!()` | `ILogger.LogInformation()` |
| 结构化字段 | ❌ 只能做字符串插值 | ✅ 有类型的键值对字段 | Serilog 的 `Log.Information("{User}", user)` |
| span（带作用域的上下文） | ❌ | ✅ `#[instrument]`、`span!()` | `ILogger.BeginScope()` |
| 懂异步 | ❌ 一到 `.await` 就丢了上下文 | ✅ span 能跟着越过 `.await` | `Activity` / `DiagnosticSource` |
| 分布式追踪 | ❌ | ✅ 和 OpenTelemetry 集成 | `System.Diagnostics.Activity` |
| 多种输出格式 | 基本的 | JSON、美观排版（pretty）、紧凑（compact）、OTLP | Serilog 的 sink |

一句话看这张表：`log` 只能按级别记消息；`tracing` 多了字段、span、对异步的支持和分布式追踪，还能输出多种格式。

> **📖 名词解释**
> - **级别（level）和宏（macro）**：级别是一条日志有多要紧：`info!()` 记正常运行的情况，`error!()` 记出错了。名字后面带 `!` 的写法叫宏——会写代码的代码，像印章：编译之前替你盖出一模一样的一段代码。
> - **`ILogger.LogInformation()`**：C# 里用 `ILogger` 记一条“正常运行情况”日志的方法，和 Rust 的 `info!()` 对应。
> - **字符串插值（string interpolation）**：把变量的值直接拼进一句话里。
> - **Serilog 的 `Log.Information("{User}", user)`**：Serilog 里记一条 Information 级别日志的写法。`{User}` 是一个起了名字的空位：`user` 的值会填进去，而且这一格有自己的名字 `User`。
> - **上下文（context）**：一条日志背后的背景，比如当时在哪个函数里、处理的是哪个订单。span 就是带着字段的上下文。
> - **`ILogger.BeginScope()`**：C# 里划出一段范围的写法，这段范围里记的日志都自动带上同一批属性。
> - **`.await` 和懂异步（async-aware）**：`.await` 是异步代码里“停下来等结果”的地方。“懂异步”是说：异步任务停下来再回来之后，还知道自己处在哪个 span 里。
> - **`Activity` / `DiagnosticSource`**：.NET 自带的两个类型，用来给一段操作做标记、记下诊断信息。`System.Diagnostics.Activity` 是 `Activity` 带着命名空间的全名，可以想成带着门牌号的地址。
> - **分布式追踪（distributed tracing）**：一件事分散在好几个程序（甚至好几台机器）上一起完成，分布式追踪把它在每一处经过的步骤串起来看。
> - **OpenTelemetry**：一套通用的标准，规定了怎样产生、收集、发送追踪这类数据，好让不同厂商的系统能互相看懂。“集成”（integration）就是把一个工具接进另一个工具里。
> - **JSON、pretty、compact、OTLP**：`tracing` 能输出的几种格式。JSON 是一种通用的文字格式；pretty 是美观排版，带缩进、好读；compact 是紧凑排版，省地方；OTLP 是 OpenTelemetry 传送数据用的协议（一种约定好的格式）。
> - **Serilog sink（输出目的地）**：Serilog 里决定“日志送到哪儿”的部件，比如送到屏幕、送进文件。

### 上手

```toml
# Cargo.toml
[dependencies]
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter", "json"] }
```

这个代码块里的注释是英文（这种代码块不能改），这里用中文说一遍。第一行注释的意思是：下面这些内容要写进 `Cargo.toml`。`[dependencies]` 下面列着两个依赖（dependency，你的项目要用到的、别人写好的包）：`tracing = "0.1"` 表示要用 `tracing`，版本是 0.1 系列；`tracing-subscriber` 是给 `tracing` 配 **订阅器**（subscriber）用的包，版本是 0.3 系列，订阅器负责接收所有日志、决定怎么写出来。花括号里的 `features = ["env-filter", "json"]` 是打开它的两个功能开关（feature）：`env-filter` 让它能按环境变量筛选日志，`json` 让它能按 JSON 格式输出。

### 基本用法：结构化日志

```csharp
// C# 的 Serilog
Log.Information("Processing order {OrderId} for {Customer}, total {Total:C}",
    orderId, customer.Name, order.Total);
// 输出：Processing order 12345 for Alice, total $99.95
// JSON：{"OrderId": 12345, "Customer": "Alice", "Total": 99.95, ...}
```

```rust
use tracing::{info, warn, error, debug, instrument};

// 结构化字段 —— 是有类型的数据，不是用字符串插值拼出来的
info!(order_id = 12345, customer = "Alice", total = 99.95,
      "Processing order");
// 输出：INFO Processing order order_id=12345 customer="Alice" total=99.95
// JSON：{"order_id": 12345, "customer": "Alice", "total": 99.95, ...}

// 动态的值
let order_id = 12345;
info!(order_id, "Order received");  // 字段名 = 变量名，这是一种简写

// 有条件才记的字段
if let Some(promo) = promo_code {
    info!(order_id, promo_code = %promo, "Promo applied");
    //                        ^ 这里的 % 表示用 Display 格式
    //                        ? 表示用 Debug 格式
}
```

先看 C# 这边。Serilog 的 `Log.Information(...)` 在消息里留了三个起了名字的空位 `{OrderId}`、`{Customer}`、`{Total:C}`，后面按顺序把 `orderId`、`customer.Name`、`order.Total` 三个值填进去（`:C` 的意思是“按货币的样式显示”，所以输出的是 `$99.95`）。注释里的 Output 是给人读的那一句话；JSON 那一行是同一份日志的另一种样子：三个值各占一个有名字的格子。

再看 Rust 这边。`info!(...)` 记一条 info 级别的日志。括号里最后那段文字 `"Processing order"` 是消息；它前面的 `order_id = 12345, customer = "Alice", total = 99.95` 是三个字段，每个都是“名字 = 值”。这些值是有类型的数据，不是插值拼出来的文字：输出成 JSON 时，`12345` 和 `99.95` 还是数字。

最后一段是“有条件才记的字段”。`if let Some(promo) = promo_code` 的意思是“如果 `promo_code` 这个盒子里确实有东西，就把它取出来叫 `promo`”，所以只有手上有促销码时，才会进到花括号里记这条日志，并把它作为字段 `promo_code` 记上。注释里说的 `%` 和 `?`，是把值变成文字的两种格式，区别在下面。

> **📖 名词解释**
> - **Display 和 Debug**：两种把值变成文字的格式，各是一张能力清单（trait）。Display 是给人看的写法，`println!` 默认用它；Debug 是给开发者看的写法，排错时用，字符串会带着引号。
> - **`if let`**：只关心某一种情况时的简写：盒子里确实是 `Some`，就把里面的东西取出来，执行花括号里的代码；是 `None` 就跳过。

### span：异步代码里最厉害的功能

span 是一种带作用域的上下文：它能把字段一路带过一次次的函数调用和一个个 `.await` 点——就像 `ILogger.BeginScope()`，但在异步代码里也是安全的（async-safe）。

> **💡 生活比喻**
> 给函数贴上 `#[instrument]`，就像在它门口派了一位自动登记员。谁进这个函数，登记员就照着门牌上的函数名发一块工牌（span），再把来人带的每一样东西（参数）抄到工牌上。有东西不方便抄，可以嘱咐一声“这一样别抄”（`skip`）；想留个空格、等会儿再填，也可以（`fields`）。这样，函数里记的每一条日志都自动带着工牌上的信息，不用你手写。
>
> 对应到程序里：登记员是 `#[instrument]`；工牌是 span；不许抄的东西是 `db`；留出的空格是 `customer_name`。

```csharp
// C# —— Activity 和 BeginScope
using var activity = new Activity("ProcessOrder").Start();
activity.SetTag("order_id", orderId);

using (_logger.BeginScope(new Dictionary<string, object> { ["OrderId"] = orderId }))
{
    _logger.LogInformation("Starting processing");
    await ProcessPaymentAsync();
    _logger.LogInformation("Payment complete");  // OrderId 仍然在作用域里
}
```

```rust
use tracing::{info, instrument, Instrument};

// #[instrument] 自动创建一个 span，并把函数的参数当作字段记上去
#[instrument(skip(db), fields(customer_name))]
async fn process_order(order_id: u64, db: &Database) -> Result<(), AppError> {
    let order = db.get_order(order_id).await?;
    
    // 给当前的 span 动态地添加一个字段
    tracing::Span::current().record("customer_name", &order.customer_name.as_str());
    
    info!("Starting processing");
    process_payment(&order).await?;        // 越过 .await，span 的上下文还留着！
    info!(items = order.items.len(), "Payment complete");
    Ok(())
}
// 这个函数里的每一条日志都会自动带上：
//   order_id=12345 customer_name="Alice"
// 连嵌套的异步调用里也一样！

// 手动创建 span（就像 BeginScope 那样）
async fn batch_process(orders: Vec<u64>, db: &Database) {
    for order_id in orders {
        let span = tracing::info_span!("process_order", order_id);
        
        // .instrument(span) 把这个 span 挂到 future 上
        process_order(order_id, db)
            .instrument(span)
            .await
            .unwrap_or_else(|e| error!("Failed: {e}"));
    }
}
```

C# 这段用了两种办法。上面两行是 `Activity`：`new Activity("ProcessOrder").Start()` 开始一段名叫 `ProcessOrder` 的标记，`activity.SetTag("order_id", orderId)` 给它贴上一个标签；开头的 `using var` 表示：这一层代码走完时，自动把这段标记结束掉。下面用 `_logger.BeginScope(...)` 划出一段范围，括号里造了一张小表，表里有一项 `OrderId = orderId`。于是大括号里的日志都带着 `OrderId`，中间隔着一次 `await` 也照样带着。

Rust 这边，`#[instrument(skip(db), fields(customer_name))]` 贴在 `process_order` 上方，它会自动造出一块 span：名字就是函数名 `process_order`，参数 `order_id` 被当作字段记上去；`skip(db)` 是“`db` 这个参数别抄”；`fields(customer_name)` 是在 span 上先留一个名叫 `customer_name` 的空格。函数中间那一行 `tracing::Span::current().record("customer_name", ...)` 找到当前戴着的那块 span，把查到的顾客名填进空格里。中间那行 `process_payment(&order).await?` 越过了一个 `.await`，span 的上下文照样留着。

下面的 `batch_process` 是手动创建 span 的写法。`tracing::info_span!("process_order", order_id)` 造出一块名叫 `process_order` 的 span，把 `order_id` 记在上面；`.instrument(span)` 把这块 span 挂到一个 future 上，然后再 `.await` 等它做完。要是做出来是出错（`Err`），`unwrap_or_else(|e| error!("Failed: {e}"))` 不会让程序崩溃，而是用 `error!` 记一条日志，把错误 `e` 写进去。

> **📖 名词解释**
> - **作用域（scope）**：一对大括号包住的那段代码。
> - **`#[instrument]` 和 `Instrument`**：名字小写的 `instrument` 是一个**属性**（attribute），写在 `#[...]` 里、贴在代码上方的标签；大写开头的 `Instrument` 是一张能力清单（trait），`.instrument(span)` 这个方法就是它提供的。
> - **`skip` 和 `fields`**：`#[instrument]` 的两个选项。`skip(...)` 列出不抄到 span 上的参数；`fields(...)` 列出要留在 span 上的字段名。
> - **`tracing::Span::current()`**：当前戴着的那块 span。`.record("名字", 值)` 给它填上一个字段。
> - **`info_span!`**：造一块 info 级别 span 的宏。
> - **future**：取餐小票，代表“一件将来才会有结果的事”。异步代码里的每个 `.await`，等的都是一张这样的小票。
> - **`u64` 和 `Vec<u64>`**：`u64` 是 64 位的无符号整数，只能表示 0 和正数；`Vec<u64>` 是一列这样的数。
> - **`Result<(), AppError>`**：成功时什么都不带（`()` 表示“没有结果要带”）；失败时带着一个 `AppError` 类型的错误。

### 配置订阅器（就像 Serilog 的 sink）

先打个比方。

> **💡 生活比喻**
> 把订阅器想成广播站。程序每记一条日志，就像往广播站递一张条子。站里先有一位看门的，够要紧的条子才放行；放行之后，条子会交到站里每一台播音设备手上，各台按自己的方式播出去——一台直接念给人听，一台翻译成机器好读的格式。想多一路输出，就往站里多装一台设备。
>
> 对应到程序里：广播站是 `tracing_subscriber::registry()` 建起来的订阅器；看门的是筛子 `EnvFilter`；播音设备叫“层”（layer），`fmt::layer()` 是打印到屏幕上的那一层；用 `.with(...)` 一层层装上去，最后 `.init()` 一按，整套开始工作。

```rust
use tracing_subscriber::{fmt, EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

fn init_tracing() {
    // 开发时：输出成人容易读的、带颜色的格式
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| "my_app=debug,tower_http=info".into()))
        .with(fmt::layer().pretty())  // 带颜色、带缩进的 span
        .init();
}

fn init_tracing_production() {
    // 正式上线时：输出 JSON，方便集中收集日志（就像 Serilog 的 JSON sink）
    tracing_subscriber::registry()
        .with(EnvFilter::new("my_app=info"))
        .with(fmt::layer().json())  // 结构化的 JSON
        .init();
    // 输出：{"timestamp":"...","level":"INFO","fields":{"order_id":123},...}
}
```

`init_tracing` 是开发时用的配置，往广播站（`tracing_subscriber::registry()` 建起来的订阅器）上接了两样东西。第一样是筛子 `EnvFilter::try_from_default_env()`：试着从默认的环境变量（也就是 `RUST_LOG`）里读筛选规则，读不到就改用 `unwrap_or_else` 后面给的备用规则 `"my_app=debug,tower_http=info"`——`my_app` 这个包，debug 级和更要紧的日志都记；`tower_http` 是另一个常用包的名字，它只记 info 级和更要紧的。第二样是 `fmt::layer().pretty()`，就是比喻里“直接念给人听”的那一台。

`init_tracing_production` 是正式上线时用的配置，只接了两样：筛子 `EnvFilter::new("my_app=info")`（只记 `my_app` 的 info 级和更要紧的日志），还有 `fmt::layer().json()`（按 JSON 格式输出）。因为正式上线时，同一个程序常常在很多台机器上跑，大家会把日志集中收到一个地方一起查，这叫日志聚合（log aggregation），JSON 格式方便电脑处理。最后一行注释是一条样例：一条 JSON 日志里有时间戳（timestamp）、级别（level）和字段（fields）。

```bash
# Control log levels via environment variable (like Serilog MinimumLevel)
RUST_LOG=my_app=debug,hyper=warn cargo run
RUST_LOG=trace cargo run  # everything
```

这个代码块也不能改，注释是英文，用中文说一遍。第一行注释的意思是：通过环境变量控制日志级别（就像 Serilog 的 MinimumLevel，也就是“最低记到哪一级”的设置）。两行命令里，`RUST_LOG=...` 写在 `cargo run` 的前面，表示只给这一次运行设上 `RUST_LOG` 这个环境变量：

- `RUST_LOG=my_app=debug,hyper=warn cargo run`：`my_app` 记 debug 级和更要紧的；`hyper` 是另一个常用包的名字，只记 warn 级和更要紧的。
- `RUST_LOG=trace cargo run`：全都打开，连最细的 trace 级也记（后面的注释 `# everything` 就是“全都要”）。

> **📖 名词解释**
> - **订阅器（subscriber）**：`tracing` 里负责接收所有日志、决定怎么写出来的那一部分。`tracing-subscriber` 是一个现成的订阅器包。
> - **层（layer）**：订阅器上可以一层层叠加的“小插件”，每层各管一路输出。`fmt::layer()` 是负责打印的那一层，`OpenTelemetryLayer` 是送给 OpenTelemetry 的那一层。
> - **`EnvFilter`**：按环境变量或一串规则文字来筛选日志的“筛子”。
> - **环境变量（environment variable）**：操作系统替程序记着的一张便签表，每条便签有一个名字和一段文字。`RUST_LOG` 就是 `EnvFilter` 默认去读的那一张。

### 从 Serilog 迁移到 `tracing` 的速查表

左边是 Serilog 或 `ILogger` 的写法，中间是 `tracing` 里对应的写法，右边是说明。

| Serilog / ILogger | tracing | 说明 |
|-------------------|---------|-------|
| `Log.Information("{Key}", val)` | `info!(key = val, "message")` | 字段是有类型的数据，不是插值拼出来的 |
| `Log.ForContext("Key", val)` | `span.record("key", val)` | 给当前的 span 添加字段 |
| `using BeginScope(...)` | `#[instrument]` 或 `info_span!()` | 用 `#[instrument]` 的话是全自动的 |
| `.WriteTo.Console()` | `fmt::layer()` | 人容易读的格式 |
| `.WriteTo.Seq()` / `.File()` | `fmt::layer().json()` 加上重定向到文件 | 或者改用 `tracing-appender` |
| `.Enrich.WithProperty()` | `span!(Level::INFO, "name", key = val)` | span 的字段 |
| `LogEventLevel.Debug` | `tracing::Level::DEBUG` | 同一个概念 |
| `{@Object}` 解构（destructuring） | `field = ?value`（Debug）或 `%value`（Display） | `?` 表示 Debug，`%` 表示 Display |

一句话看这张表：Serilog 里“带字段的日志、带属性的范围、各种输出目的地”，在 `tracing` 里都能找到对应的写法。

> **📖 名词解释**
> - **`Log.Information("{Key}", val)`**：Serilog 的写法，`{Key}` 是空位，`val` 是填进去的值。`tracing` 这边写成 `info!(key = val, "message")`：字段 `key` 的值是 `val`，消息是 `"message"`。
> - **`Log.ForContext("Key", val)`**：Serilog 里“让后面记的日志都添上一个属性”的写法。`tracing` 这边对应的是给当前的 span 添加字段。
> - **`.WriteTo.Console()`、`.WriteTo.Seq()`、`.WriteTo.File()`**：Serilog 里三个 sink（输出目的地）：写到控制台（屏幕上的文字窗口）、写到 Seq（一个专门收集和查看结构化日志的服务）、写到文件。
> - **重定向（redirect）到文件**：让本该打印到屏幕上的内容流进一个文件。
> - **`tracing-appender`**：`tracing` 生态里一个把日志写进文件的包。
> - **`.Enrich.WithProperty()`**：Serilog 里“给每条日志都添上同一个属性”的写法。`tracing` 这边对应的是把字段记在 span 上：`span!(Level::INFO, "name", key = val)` 造出一块叫 `name` 的 span，带着字段 `key`。
> - **`LogEventLevel.Debug` 和 `tracing::Level::DEBUG`**：各自表示“debug 这个级别”，所以说是同一个概念。
> - **`{@Object}` 解构（destructuring）**：Serilog 的一种写法，把一个对象拆开，把它里面的各个属性一条条记下来。`tracing` 这边用 `?` 或 `%` 把值变成文字记上：`?` 用 Debug 格式，`%` 用 Display 格式。

### 接入 OpenTelemetry

先打个比方。

> **💡 生活比喻**
> 寄快递时，包裹每经过一个站点都会被扫一次码，你在手机上能看到它一路经过了哪些环节、每一站停了多久。一次网络请求常常要经过好几个程序，甚至好几台机器。分布式追踪就是给它“扫码”：每到一个程序，都记下这一段叫什么、几点开始、几点结束，再把这些记录连成一条线，你就看得见整个请求从头到尾的路径。
>
> 对应到程序里：每一次扫码记下的“一段”，就是 span；规定怎样产生、收集、发送这些记录的一套通用标准，就是 OpenTelemetry。

```toml
# For distributed tracing (like System.Diagnostics + OTLP exporter)
[dependencies]
tracing-opentelemetry = "0.22"
opentelemetry = "0.21"
opentelemetry-otlp = "0.14"
```

这个代码块也不能改。注释的意思是：做分布式追踪要加的依赖（就像 C# 的 `System.Diagnostics` 加上一个 OTLP 导出器）。`System.Diagnostics` 是 .NET 自带的一组做诊断的工具，前面见过的 `Activity` 就在其中；导出器（exporter）是负责把数据发出去的那一部分。三个包是：`tracing-opentelemetry`（把 `tracing` 和 OpenTelemetry 接起来的那一层）、`opentelemetry`（OpenTelemetry 在 Rust 里的实现）、`opentelemetry-otlp`（负责按 OTLP 协议把数据发出去）。

```rust
// 在“打印到控制台”之外，再加一层 OpenTelemetry
use tracing_opentelemetry::OpenTelemetryLayer;

fn init_otel() {
    let tracer = opentelemetry_otlp::new_pipeline()
        .tracing()
        .with_exporter(opentelemetry_otlp::new_exporter().tonic())
        .install_batch(opentelemetry_sdk::runtime::Tokio)
        .expect("Failed to create OTLP tracer");

    tracing_subscriber::registry()
        .with(OpenTelemetryLayer::new(tracer))  // 把 span 发给 Jaeger 或 Tempo
        .with(fmt::layer())                      // 同时也打印到控制台
        .init();
}
// 现在，#[instrument] 创建的 span 会自动变成分布式追踪的数据！
```

`init_otel` 做两件事。第一件，造出一个追踪器 `tracer`：`opentelemetry_otlp::new_pipeline()` 开始搭一条“传送带”；`.tracing()` 说明送的是追踪数据；`.with_exporter(...)` 装上负责往外发数据的导出器，里面的 `.tonic()` 表示选一个叫 tonic 的 Rust 库来通过网络发送；`.install_batch(opentelemetry_sdk::runtime::Tokio)` 表示攒一批再一起发，后台发送的活交给 tokio 这个运行时来干；`.expect("Failed to create OTLP tracer")` 表示万一搭失败了，就让程序带着这句话停下来。

第二件，和前面一样配订阅器，往上接了两层：`OpenTelemetryLayer::new(tracer)` 这一层把 span 交给追踪器，发给 Jaeger 或 Tempo（两种用来收集、查看追踪数据的软件）；`fmt::layer()` 这一层照旧把日志打印到控制台。配好以后，`#[instrument]` 造出来的每一个 span 都会自动变成分布式追踪里的一段数据。

> **📖 名词解释**
> - **导出器（exporter）和 OTLP**：导出器是程序里负责把追踪数据发出去的那一部分；OTLP 是 OpenTelemetry 传送数据用的协议，也就是约定好的数据格式和传送方式。
> - **`tracer`（追踪器）**：负责造出并送出追踪数据的那位“登记员”。
> - **`opentelemetry_sdk`**：名字里的 SDK 是“软件开发工具包”的意思，也就是 OpenTelemetry 提供给程序使用的一套工具。
> - **`.expect(...)`**：结果不对时（是 `Err`），让程序带着括号里的消息停下来。
> - **Jaeger 和 Tempo**：两种用来收集、查看分布式追踪数据的软件。

***
