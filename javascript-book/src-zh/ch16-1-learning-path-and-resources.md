## 学习路线和资源

> **你将学到什么：** 读完这本书以后的几个星期该怎么走——把综合大项目再扩展一下，读一读 *The Rust Programming Language* 里这本书没讲到的部分，用 Rustlings 和 Exercism 练手，然后做一个自己的项目；哪些进阶话题该留到以后、每一样到时候去哪儿查；官方文档各是干什么用的；最后再把 JavaScript 开发者最常犯的错误回顾一遍。
>
> **难度：** 🟢 入门

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **资源**：这里指学习时能用上的东西：书、网站、练习题和工具。
> - **文档**：写给使用者看的说明书，讲一个工具怎么用、一个函数怎么调用。本书每一章都在教你写代码；文档则是你以后随时翻的说明书。
> - **官方**：由 Rust 项目组编写和维护的。Rust 项目组就是一起开发 Rust 这门语言的那群人。
> - **标准库**（常写作 `std`）：Rust 自带的一整套现成零件，比如 `String`、`Vec`、`HashMap`。不用另外下载，每个 Rust 程序都能直接用。
> - **crate**：Rust 里“包”的叫法。可能是一整个程序，也可能是一个给别人用的库。
> - **综合大项目**：第 17 章做的那个短链接服务，把这本书教的东西合在一起用了一遍。
> - **测试**：专门用来检查代码写得对不对的小程序。`cargo test` 就是运行它们的命令。

这一章不教新的 Rust 知识。它是一张路线图，告诉你读完这本书以后怎么走：接下来几个星期做什么，哪些东西先放一放，好的文档在哪里，还有从 JavaScript 带过来的哪些习惯要当心。如果你还没把短链接服务做出来，先去做——[第 17 章 — 综合大项目：做一个短链接服务](ch17-capstone-project.md)——做完再回来读这一章。

先打个比方。

> **💡 生活比喻**
> 把这本书想成一期游泳培训班：教练在池边，一趟一趟带着你游。这一章是结课那天教练塞给你的那张纸。纸上写着：先在熟悉的泳池里把动作练熟，再学几个课上没教的动作，然后挑一条自己的路线去游。纸上还写着：抽筋了该翻哪本手册，以及你以前自己瞎扑腾时养成的哪些坏习惯要改。
>
> 对应到程序里：练动作是改造第 17 章的综合大项目；学新动作是读 *The Rust Programming Language*；挑自己的路线是做一个自己的项目；手册就是后面要讲的官方文档；坏习惯就是从 JavaScript 带来的那些。

## 接下来几周的学习路线

这条路分成四个阶段。每个阶段标题里括号中的周数只是个大概，按“一周抽出几个晚上写 Rust”来估；先后顺序比日历上的日期更要紧。

### 第 1 阶段 —— 巩固：改造综合大项目（第 1 周）

读懂所有权是一回事，自己拿一个设计上的主意又是另一回事。在读任何新东西之前，先回到短链接服务，动手改它：一次只改一处，每改完一处就运行一次 `cargo test`。第 17 章结尾列的点子就是起点：把链接存进一个文件里；让客户端（调用这个服务的程序）自己选短码；加上 `DELETE /links/{id}`（一个用来删除链接的接口）。顺着这本书讲过的内容，还有两个点子：把那一个源文件（你亲手写的代码文件）拆成一个库 crate，数据类型、存储和处理函数各占一个模块（把一段相关的代码圈在一起的一块，第 8 章讲过）；从环境变量里读设置（操作系统交给程序的一些设置值，第 2 章讲过）。等这些改动你觉得轻松了，把项目文件夹删掉，从一个空文件夹开始把服务重新做一遍，不许翻书。这第二遍，才把这些东西真正变成你自己的。

### 第 2 阶段 —— 继续：读这本书没讲到的内容（第 2–3 周）

*The Rust Programming Language*——大家通常叫它“the Book”（那本书）——是 Rust 的官方入门书，在 [doc.rust-lang.org/book](https://doc.rust-lang.org/book/) 上免费阅读，也有纸质版出售。Rust 项目组给新手指的就是这本书，所以大家聊 Rust 时用的都是它里面的说法：别人写文章说“the Book 里讲过”，或者提到它某一章的名字，指的就是这本书。它的大部分内容这本书都讲过了，只是换成了 JavaScript 程序员熟悉的角度：所有权、结构体、枚举、模块、集合、错误、泛型、闭包和迭代器在本书里是第 3 章到第 12 章，测试是第 14.1 章。只有某个话题你觉得还没把握时，才回去翻它对应的部分。下面这些，是这本书没讲的，按标题去找来读：

- **Smart Pointers（智能指针）**：`Box<T>` 把一个值放到堆上（堆是程序运行时才去申请的大仓库）；`Deref` 是一个 trait（能力清单），它让智能指针能用在“里面包着的那个值”该出现的地方；还有 `Drop`（它规定一个值被丢掉时要做什么）。第 7.1 章讲过几个用来共享的指针 `Rc`、`RefCell`、`Arc` 和 `Weak`；the Book 的这一章补上剩下的部分。
- **Fearless Concurrency（无畏并发）**：第 13 章那些内容的底子，只是不再拿 JavaScript 的事件循环（安排各个任务先后执行的那个循环）来对比。
- **Fundamentals of Asynchronous Programming: Async, Await, Futures, and Streams（异步编程基础）**：读它是为了两样东西。一是 *stream*（流），它是异步世界里的迭代器，像一条传送带，每次吐出一个将来才到的结果；二是 `async` 背后的那几个 trait。
- **Patterns and Matching（模式与匹配）**：把模式（`match` 里用来比对形状的那种写法）的语法浏览一遍，补上第 6 章和第 2.1 章没展示的部分。
- **More about Cargo and Crates.io（更多关于 Cargo 和 crates.io）**：读 release profile（发布配置）那一节，它决定 `cargo build --release` 做出来的程序是什么样。
- **两个项目**：*An I/O Project: Building a Command Line Program*（一个 I/O 项目：做一个命令行程序，里面是一个叫 `minigrep` 的小搜索工具）和 *Final Project: Building a Multithreaded Web Server*（结业项目：做一个多线程 Web 服务器——一个带线程池的服务器，要你自己动手写出来。线程池就是一组数目固定的线程，像一组工人，来了请求就接一个）。先把每个项目自己做一遍，再读那一章对照。

the Book 的 *Advanced Features*（高级特性）那一章可以先不读；下面进阶话题的清单会告诉你什么时候该回头看它。

### 第 3 阶段 —— 练习：做习题（第 3–4 周）

**Rustlings**（[github.com/rust-lang/rustlings](https://github.com/rust-lang/rustlings)）是一套按话题分类的小练习，设计出来就是让你边读 the Book 边做的。这个地址在 GitHub 上，那是一个大家把代码公开放在网上的网站。大多数练习文件里都藏着一个错误，让你编译不过；有一些则带着必须通过的测试。要改的地方在文件里标出来了，你的任务就是把它改对。练习程序跑起来以后，按 `h` 会给一条提示，按 `l` 会列出所有练习。它需要最新版的稳定版 Rust（stable，Rust 正式对外发布的版本；运行 `rustup update` 就能更新）。它的网站 [rustlings.rust-lang.org](https://rustlings.rust-lang.org/) 上写的安装步骤，在写这本书的时候是这样的：

```bash
$ cargo install rustlings     # downloads and compiles the exercise program
$ rustlings init              # creates the folder rustlings/ with the exercises
$ cd rustlings
$ rustlings                   # starts the exercises: the current one is re-checked whenever you save
```

这四行命令的意思是：`cargo install rustlings` 把 Rustlings 下载下来并编译（把源代码变成能运行的程序）；`rustlings init` 新建一个叫 `rustlings` 的文件夹，练习题都放在里面；`cd rustlings` 进入这个文件夹；最后敲 `rustlings` 开始做练习——每当你保存文件，它会自动重新检查当前这一题。安装方法以后可能会变，动手前以它网站上当天写的为准。

如果一道题做了好几分钟还没头绪，回到本书讲这个话题的那一章再看一遍。

**Exercism**（[exercism.org/tracks/rust](https://exercism.org/tracks/rust)）是一个免费的练习题网站，上面有很多种编程语言的练习。它的 Rust 赛道（track，意思是“Rust 这一路”的练习）里，题目由小到大，每一道都是一个小项目，带着测试，你的解答必须让测试通过。你交上去的代码会被程序自动分析；还可以提交解答，请志愿者（义务帮忙的人）给你点评。从简单的题开始做，哪怕它们看起来简单得有点傻：目的是写得够多，多到不用想就能把语法写出来。

### 第 4 阶段 —— 做一个自己的项目（第 5 周起）

要学好 Rust，没有比“做一个自己的项目”更好的办法了。挑一个你用 JavaScript 写过的东西，这样你清楚地知道它该做什么，还能把两个版本放在一起比：比如用 `clap` 写一个命令行工具（在终端里敲命令来用的程序），对一个文件做一件事；用 `axum` 写一个比综合大项目还小的 Web 服务（在网络上等着别人来请求、再作出回答的程序）；写一个 WebAssembly 模块（能在浏览器和 Node 里运行的一小段编译好的代码），只做一项在 JavaScript 里跑得很慢的计算（第 14 章）；或者写一个用 `reqwest` 调用 API 的程序（API 就是接口：程序之间互相请求服务时遵守的规定）。第 15.2 章讲的是这样的项目可以放在一个已有的 JavaScript 代码库（一个项目已有的全部代码）的什么位置。下面几条规矩，能让你的第一个项目做得开心：

- 先写类型——把你的数据设计成结构体和枚举——然后让编译器把缺的东西一条一条列出来。
- 每加一个功能，就加一个测试（第 14.1 章）。
- 整个项目只用一个错误枚举，到处用 `?`；测试以外不写 `unwrap()`（第 9.1 章和第 16 章）。
- 每次提交之前都运行一次 `cargo clippy`（第 16.2 章；clippy 是 Rust 自带的代码检查工具）。“提交”（commit）是让 git 记下你当前的改动。
- 把每一条让你吃了一惊的报错信息记下来。这张单子不会长；过一阵回头读一读，你会看到自己已经走了多远。

如果项目里有一块东西单独拿出来也能用，就把它做成一个 crate，发布到 crates.io 上（第 8.1 章）。“发布”就是把你写好的包放到 crates.io 这个公开的网站上，任何人都能下载使用。放上去的代码是公开的，谁都能看，这种做法叫作开源（open source）。动手之前，先读一读 [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)：这是一份关于怎样设计一个 crate 对外 API 的建议，也就是“别人调用你的 crate 时能用的那些函数和类型该怎么设计”。它主要由 Rust 的库团队（library team）编写。

***

## 以后再看的进阶话题

> **📖 名词解释**（这一节会碰到的词）
> - **宏**：会写代码的代码，像印章：编译之前替你盖出一模一样的一段代码。`macro_rules!` 写的宏在第 12.1 章讲过。
> - **堆**：程序运行时才去申请的大仓库，空间大，但要登记。`Box`、`String` 和 `Vec` 的数据放在这里。
> - **分配器**：堆这个仓库的管理员，负责把空间分出去，用完再收回来。
> - **嵌入式**：给小设备里的芯片写程序，比如微波炉、传感器里的那种。这类芯片里通常没有操作系统。
> - **模拟器**：在电脑上假装自己是那块芯片的程序。有了它，不用买硬件也能试。

写有用的 Rust 程序，下面这些东西一样都用不着。每一样都是为某种特定的活儿准备的工具，旁边都配着一份讲它的文档；等那个活儿出现了，再回来看。

- **宏**：第 12.1 章展示了 `macro_rules!`。下一步是过程宏（procedural macro）：在编译期间运行、负责生成代码的小程序——派生宏（derive macro），比如 `#[derive(Serialize)]`；属性宏（attribute macro），比如 `#[tokio::main]`；还有类函数宏。它们必须放在一个单独的 crate 里，这个 crate 的类型是 `proc-macro`。从 the Book 的 *Advanced Features* 里讲宏的那一节开始。
- **深入 `unsafe`**：第 14 章讲了 `unsafe` 允许做什么。更深一层，是它背后的规则：哪些引用可以指向同一块内存；怎样处理还没初始化的内存；怎样自己实现 `Send` 和 `Sync`；怎样调用 C 语言代码而不破坏 Rust 的保证。[The Rustonomicon](https://doc.rust-lang.org/nomicon/) 就是讲这些的书。它自己提醒读者：这本书还没写完。
- **异步的内幕**：第 13.1 章讲过，运行时（负责催单的服务台）会轮询（poll，催单）Future（取餐小票：代表一件将来才有结果的事），每问一次就交给它一个 `Waker`（取餐呼叫铃）。再往下一层，讲的是怎样自己写一个 `Future`：`poll` 拿 `Waker` 做什么；`async fn` 背后的状态机长什么样（状态机就像一本进度记录册，记着做到第几步）；还有为什么要有 `Pin`——一个 Future 里可能存着指向自己字段的引用，所以第一次被轮询以后就不能再搬家，`Pin` 就是把它钉在原地。[async book](https://rust-lang.github.io/async-book/) 里有几章讲 `Future` 这个 trait、讲 `Waker` 怎样叫醒任务、讲 `Pin`。
- **分配器**：每个 `Box`、`String` 和 `Vec` 的内存都来自一个全局分配器，也就是程序里负责“把内存分出去、用完收回来”的那部分。用 `#[global_allocator]` 和 `GlobalAlloc` 这个 trait，你可以把默认的那个换成别的。默认的分配器靠的是操作系统。换掉它的理由有两个：换上一个对你这个程序更合适的（要自己量一量）；或者程序要跑在一个没有操作系统的平台上。什么时候该关心这件事？性能分析工具（profiler，用来找出程序把时间花在哪里的工具）显示申请内存很费时间的时候。标准库文档里的 `std::alloc` 讲了怎么做。
- **嵌入式 Rust 和 `no_std`**：`#![no_std]` 把标准库关掉，只剩下 `core`——既不需要操作系统、也不需要堆的那一部分。类型和所有权的规则都还在；文件、网络和线程没有了。[The Embedded Rust Book](https://doc.rust-lang.org/embedded-book/) 从模拟器开始教，所以不买硬件也能试。
- **进阶的 trait 和类型**：the Book 的 *Advanced Features* 里有第 10.1 章没讲的部分：全限定语法（fully qualified syntax），比如 `<Article as Summary>::summarize()`，用在两个 trait 有同名方法的时候；超 trait（supertrait）；never 类型 `!`（一种永远不会有值的类型）；动态大小类型和 `Sized` 约束；还有函数指针，比如 `fn(i32) -> i32`。the Book 之外还有：常量泛型（`[T; N]`）和泛型关联类型。

***

## 官方文档和资源

> **📖 名词解释**（表里的词）
> - **The Reference（语言参考）**：把 Rust 这门语言的规则一条一条列出来的文档。它不是入门书，是查规则用的。
> - **周报（newsletter）**：定期发到邮箱里的邮件，汇总这一周的新消息。
> - **论坛（forum）**：网上的问答公告板。你把问题贴上去，看到的人来回答；以前的问题和答案都留着，可以先搜一搜。
> - **社区**：一起使用和开发 Rust、在网络上交流的那群人，也包括他们聊天的地方。
> - **Rust Playground**：一个开在网页里的 Rust 编译器。打开网页就能写几行代码、运行，不用在自己电脑上装任何东西。

Rust 项目组把它的文档都放在同一个网站上，域名是 `doc.rust-lang.org`。而且 `rustup` 在你电脑上装了一份离线副本：`rustup doc --book`、`rustup doc --std` 和 `rustup doc --reference` 会在浏览器里分别打开 the Book、标准库文档和 the Reference，不需要联网。

| 资源 | 它是什么 | 什么时候用它 |
|---|---|---|
| [The Rust Programming Language](https://doc.rust-lang.org/book/) | 官方入门书，网上免费，也有纸质版 | 想把某个话题再听一遍，或者想读这本书没讲的某一章（第 2 阶段） |
| [Rust by Example](https://doc.rust-lang.org/rust-by-example/) | 一段一段能运行的小例子，从基本类型到 trait、错误处理和 `unsafe`；每个例子都能直接在网页上改、运行 | 你知道自己要什么，只想亲眼看一遍：一个带守卫的 `match`、一条迭代器链、用 `collect` 搭出来的 `HashMap` |
| [标准库文档](https://doc.rust-lang.org/std/) | `std` 里每一个类型、trait、函数和宏，带的例子点一下就能在 Playground 里打开 | 你在找一个方法，需要某个函数的确切规则，或者想知道哪些类型实现了某个 trait |
| [The Rust Reference](https://doc.rust-lang.org/reference/) | 语言的详细规则（但它不是正式的规范）：语法、表达式、模式、类型系统、内存模型、宏、`unsafe` | 编译器的做法你解释不了，或者你想要规则本身、而不是讲解 |
| [Rustlings](https://github.com/rust-lang/rustlings) | 按话题分类的小练习，题目里带着要你修的错误（第 3 阶段） | 你刚读完一个话题，想练一练 |
| [Exercism 的 Rust 赛道](https://exercism.org/tracks/rust) | 由小到大的练习，带测试；免费，有自动分析，也能得到志愿者的点评（第 3 阶段） | 你想写完整的小程序，并让别人给你提意见 |
| [This Week in Rust](https://this-week-in-rust.org/) | 一份周报：公告、博客文章、Rust 项目各个团队的动态、征集测试（请大家帮忙试用新东西）、活动 | 你想知道社区最近在聊什么 |
| [Rust Users Forum](https://users.rust-lang.org/) | Rust 用户论坛，提问和回答，分成求助、代码点评和教程等版块 | 你卡住了，搜了也没搜到 |
| [Rust Playground](https://play.rust-lang.org/) | 浏览器里的一个编译器 | 你想试一小段代码，或者提问时想把代码分享给别人 |

下面三个习惯，能让你从这些文档里得到最多：

- **查，不要从头读**：标准库文档有一个搜索框。输入 `vec`、`HashMap` 或者一个方法名，就能跳到它那一页。一个 trait 的页面会列出所有实现了它的类型。
- **读源代码**：在一个东西的页面上，点 `src` 链接，能看到标准库的源代码（写程序用的原始代码）。那是很好的 Rust，读它能学到任何一章都教不了的惯用写法（大家公认的好写法）。
- **会提问**：一个好的论坛问题，包含完整的报错信息，和一段能重现问题的最小程序；用 Playground 能生成一个链接，把这个小程序分享出去。

> **💡 生活比喻**
> 标准库文档像一本字典。没有人从第一页读到最后一页；你要用哪个词，就翻到哪个词。每个词条后面还列着“参见”，相当于 trait 页面上“哪些类型实现了它”的清单。去论坛提问，则像去看医生：把完整的症状带齐（整条报错信息），再说清楚什么时候会难受（那段能重现问题的小程序），别人才能帮上忙。
>
> 对应到程序里：字典是标准库文档；翻字典是在搜索框里输入；词条的“参见”是 trait 页面上的实现者清单；“带齐症状”就是贴出完整的报错信息。

Rust 和 JavaScript 打交道的那一面，还有两本书。[Rust and WebAssembly](https://rustwasm.github.io/docs/book/) 讲怎样把两者一起用。它是一个教程，带着你做一个“生命游戏”（Game of Life），再把它发布到 npm 上——这是第 14 章之后的下一步。那个网站的页面顶部有一条横幅，写着这个网站已经不再维护；不过它的页面都还在线。[The `wasm-bindgen` Guide](https://wasm-bindgen.github.io/wasm-bindgen/) 是 `#[wasm_bindgen]` 的参考文档，也讲哪些类型能跨越 Rust 和 JavaScript 之间的边界。

***

## JavaScript 开发者常踩的坑：回顾

> **📖 名词解释**（表里的词）
> - **假值（falsy）**：JavaScript 里在 `if` 中被当作“不成立”的值，比如 `0`、空字符串 `""` 和 `null`。
> - **panic**：程序报错并停下。Rust 遇到不该发生的事（比如下标越界）就会这样。
> - **调试构建（debug build）**：`cargo build` 默认做出来的版本，多带一些检查，专门给开发时用。
> - **借用检查器（borrow checker）**：编译器里负责检查借用规则的那部分。
> - **惰性（lazy）**：先记下要做什么，等到真正需要结果时才动手。

下面这些，是 JavaScript 开发者带进 Rust 的最常见的习惯。每一条本书都有一章讲过；这张表是留给“编译器不肯收你的代码、你又不知道为什么”那一天的。[第 16 章 — 最佳实践](ch16-best-practices.md) 详细讲了其中那些“照样能编译通过、一声不响”的习惯，比如到处调用 `clone()`（复制一份）。

| JavaScript 里带来的习惯 | 在 Rust 里 | 讲解的章节 |
|---|---|---|
| `if (x)` 什么值都能用：`0`、`""` 和 `null` 都算“假” | 条件必须是一个 `bool`；要写 `x > 0` 或 `!x.is_empty()` | [第 4 章 — 控制流](ch04-control-flow.md) |
| `==`、`+` 和 `Number()` 会自己把字符串和数字来回转换 | 没有东西会自己转换：用 `parse()`、`to_string()`、`as`、`From`、`TryFrom` | [第 11 章 — From 和 Into trait](ch11-from-and-into-traits.md) |
| 任何值都可能是 `null` 或 `undefined` | 用 `Option<T>`；编译器拒绝忽略 `None` 的代码 | [第 6 章 — 枚举与模式匹配](ch06-enums-and-pattern-matching.md)、[第 6.1 章 — 穷尽匹配与空值安全](ch06-1-exhaustive-matching-and-null-safety.md) |
| 错误是异常，用 `try`/`catch` 处理 | 错误是值：`Result<T, E>` 和 `?`；`panic!` 只留给程序的缺陷 | [第 9 章 — 错误处理](ch09-error-handling.md) |
| 把对象传给函数以后，原来的变量还能接着用 | 赋值会移动值；改成用 `&` 借出去 | [第 7 章 — 所有权与借用](ch07-ownership-and-borrowing.md) |
| 任何函数都能在任何时候改任何对象 | 要么一个 `&mut`，要么很多个 `&`，两者不能同时有；要共用一个会变的值，用 `RefCell` 和 `Mutex` | [第 7.1 章 — 共享的值：Rc、RefCell 和 Arc](ch07-1-shared-values-smart-pointers.md)、[第 13 章 — 并发](ch13-concurrency.md) |
| 字符串可以像数组一样用下标取 | `String` 是 UTF-8 编码，不能用下标取；用 `chars()`，而且 `len()` 数的是字节 | [第 3 章 — 内置类型和变量](ch03-built-in-types-and-variables.md) |
| `cart[10]` 得到 `undefined` | 用下标访问越界会 panic；`.get(10)` 返回一个 `Option` | [第 5 章 — 数据结构和集合](ch05-data-structures-and-collections.md) |
| 只有一种 `number`，而且 `/` 会算出小数 | `i32`、`u64`、`f64`；整数除法把小数部分直接去掉；溢出在调试构建里会 panic | [第 3 章 — 内置类型和变量](ch03-built-in-types-and-variables.md) |
| `.map()` 和 `.filter()` 立刻执行，并生成新数组 | 迭代器是惰性的；在 `collect` 或 `for` 循环之前什么都不运行 | [第 12 章 — 闭包和迭代器](ch12-closures-and-iterators.md) |
| `this`、类和继承 | `impl` 块里的 `self`；用 trait 和组合代替继承 | [第 10 章 — trait 和泛型](ch10-traits-and-generics.md)、[第 15 章 — 迁移模式和案例研究](ch15-migration-patterns-and-case-studies.md) |
| `Promise` 一创建就开始跑，末尾挂一个 `.catch()` 处理错误 | Future 在 `.await` 之前什么都不做；它的错误装在 `Result` 里回来 | [第 13.1 章 — 异步编程：Promise 与 Future](ch13-1-promises-vs-futures.md) |
| 不用处理错误情况，也不用考虑复制：于是到了 Rust，就用 `unwrap()` 赶紧往下做，用 `clone()` 让借用检查器闭嘴 | 在出问题的地方处理 `None` 和 `Err`；改结构，而不是复制 | [第 16 章 — 最佳实践](ch16-best-practices.md) |

### 自测一下

下面这一对代码块里藏着上面这些习惯里的四个。先把注释遮住，试着自己解释每个 ❌ 行为什么不行，再往下看原因。

```js
// JavaScript —— 四个习惯；最后一个只有在程序运行时才会出错
let visits = "3";
visits++;                                 // "3" 悄悄变成了数字 4
if (visits) visits += 1;                  // 不是 0 的数字都算“真”
const name = "Ada";
console.log(name[0]);                     // "A" —— 一个 16 位的编码单元，它不一定是一个完整的字
const email = undefined;
// console.log(email.toUpperCase());      // ❌ TypeError：不能读取 undefined 的属性（Cannot read properties of undefined）
console.log(email ?? "no email");         // no email —— undefined 可能出现在任何值里
```

上面这段 JavaScript 代码做的事：变量 `visits` 一开始是字符串 `"3"`。`visits++` 本来是“加一”，可 JavaScript 悄悄把 `"3"` 转成数字 3 再加，结果变成了数字 4。`if (visits)` 只看这个值算不算“真”：只要不是 0，就算真，于是再执行 `visits += 1`（再加一）。`name[0]` 像取数组的第 0 项那样，取出字符串的第一个编码单元，得到 `"A"`。最后，`email` 的值是 `undefined`（这里没有值）。对它调用 `toUpperCase()`（转成大写），程序当场就崩了，所以示例里把这一行注释掉了。`email ?? "no email"` 的意思是“如果 `email` 没有值，就改用 `"no email"`”，于是打印出 `no email`。

```rust
// Rust —— 同样这四个习惯。每个 ❌ 行都会被编译器拒绝；它下面那一行就是出路
fn main() {
    let visits = "3";
    // let more = visits + 1;                 // ❌ error[E0369]：`&str` 不能和整数相加
    let more = visits.parse::<i32>().unwrap_or(0) + 1;    // ✅ 转换是单独的一步
    // if more {                               // ❌ error[E0308]：类型不匹配 —— 要的是 `bool`，给的是整数
    //     println!("some visits");
    // }
    if more > 0 {                             // ✅ 条件里写清楚比的是什么
        println!("some visits");
    }
    let name = "Ada";
    // let initial = name[0];                 // ❌ error[E0277]：`str` 类型不能用整数做下标
    let initial = name.chars().next();        // ✅ Some('A') —— 一个完整的字，绝不会是半个
    println!("{:?}", initial);
    let email: Option<&str> = None;
    // println!("{}", email.to_uppercase());  // ❌ error[E0599]：`Option<T>` 没有叫 `to_uppercase` 的方法
    println!("{}", email.unwrap_or("no email"));         // ✅ “没有值”是你亲手写出的一种情况
}
```

上面这段 Rust 代码做的事：`visits` 还是字符串 `"3"`，但 Rust 不会替你转换，所以 `visits + 1` 直接编译不过（`E0369`）。出路是 `visits.parse::<i32>()`：明确地说“把它解析成 `i32`”，解析不出来就 `unwrap_or(0)` 用 0 代替，然后再加 1。`if more {` 也不行，因为条件必须是 `bool`（`E0308`），要写成 `more > 0`。字符串不能用下标取（`E0277`），要用 `chars()` 一个一个取字，`.next()` 取第一个，得到 `Some('A')`。`email` 的类型是 `Option<&str>`，值是 `None`；`Option` 上没有 `to_uppercase` 这个方法（`E0599`），得先处理“可能有、可能没有”这件事——这里用 `unwrap_or("no email")` 给出没有值时的答案。

运行这段 Rust 程序，会打印出 `some visits`、`Some('A')` 和 `no email`。如果你能把四个 ❌ 行都解释清楚，上面那条路线你就可以上路了。

***

## 最后几点建议

- **把报错信息读完**：最后几行常常直接写着怎么改；第 7 章教过怎样读一条报错。
- **让类型替你干活**：用枚举代替一个字符串，用 `Option` 代替一个可能缺的字段。那些你在 JavaScript 里要写测试来防的情况，现在变成了编译错误。
- **让“写代码、查一下”的循环短一点**：每写几行就 `cargo check` 一次；每次提交之前跑 `cargo clippy` 和 `cargo fmt`。
- **只移植划算的部分**：把一个模块从 JavaScript 搬到 Rust 之前，先量一量；在 JavaScript 里读起来更顺的，就留在 JavaScript 里（第 1 章）。
- **读别人写的 Rust**：标准库和一些小的 crate 里，到处都是你以后会一直遇到的惯用写法。

> 📌 **另请参阅：** [第 16 章 — 最佳实践](ch16-best-practices.md) 讲了更多该丢掉的 JavaScript 习惯，以及编译器拒绝你的代码时该怎么办。本站的 [Async Rust](../async-book/)、[Rust Patterns](../rust-patterns-book/) 和 [Rust Engineering Practices](../engineering-book/) 从这本书停下的地方继续往下讲。

***
