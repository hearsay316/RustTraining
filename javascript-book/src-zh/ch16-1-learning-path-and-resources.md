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

### 进阶：the Book 和这本书，一章对一章

打开 the Book 的目录，你大概想知道哪几章可以跳过。下面这张表按 the Book 的章名列出本书对应的部分，顺序也和它的目录一样。不按章号列，是因为 the Book 改版以后章号会变。标题也可能小改，认不出某一章，就按表的顺序找。右栏写着“去读”的，就是第 2 阶段要读的。写着“讲了一部分”的，只读表里点名的那部分。*Advanced Features* 那一章先不读。后面进阶话题的清单，会说什么时候回头看它。左栏英文标题后面括号里的中文，是它的大致意思，方便你找。

| the Book 里的章（按标题找） | 本书中对应的部分 |
|---|---|
| Getting Started（上手入门） | [第 2 章 — 上手入门](ch02-getting-started.md) |
| Programming a Guessing Game（做一个猜数字游戏） | 没有单独对应。它把第 3、4 章的东西串成一个小游戏，可以直接读 |
| Common Programming Concepts（常用的编程概念） | [第 3 章 — 内置类型和变量](ch03-built-in-types-and-variables.md)、[第 4 章 — 控制流](ch04-control-flow.md) |
| Understanding Ownership（理解所有权） | [第 7 章 — 所有权与借用](ch07-ownership-and-borrowing.md)、[第 7.2 章 — 深入探究：生命周期](ch07-2-lifetimes-deep-dive.md) |
| Using Structs to Structure Related Data（用结构体把相关的数据组织起来） | [第 5 章 — 数据结构和集合](ch05-data-structures-and-collections.md) |
| Enums and Pattern Matching（枚举与模式匹配） | [第 6 章 — 枚举与模式匹配](ch06-enums-and-pattern-matching.md)、[第 6.1 章 — 穷尽匹配与空值安全](ch06-1-exhaustive-matching-and-null-safety.md) |
| Packages, Crates, and Modules（包、crate 和模块） | [第 8 章 — crate 和模块](ch08-crates-and-modules.md) |
| Common Collections（常用的集合） | [第 5 章 — 数据结构和集合](ch05-data-structures-and-collections.md)，字符串在 [第 3 章 — 内置类型和变量](ch03-built-in-types-and-variables.md) |
| Error Handling（错误处理） | [第 9 章 — 错误处理](ch09-error-handling.md)、[第 9.1 章 — crate 级别的错误类型和 Result 别名](ch09-1-crate-level-error-types-and-result-alias.md) |
| Generic Types, Traits, and Lifetimes（泛型、trait 和生命周期） | [第 10 章 — trait 和泛型](ch10-traits-and-generics.md)、[第 10.1 章 — 泛型约束](ch10-1-generic-constraints.md)、[第 7.2 章 — 深入探究：生命周期](ch07-2-lifetimes-deep-dive.md) |
| Writing Automated Tests（写自动化测试） | [第 14.1 章 — 测试](ch14-1-testing.md) |
| An I/O Project: Building a Command Line Program（一个 I/O 项目：做一个命令行程序） | 没有对应，去读。先照题目自己做一遍，卡住了再看书 |
| Functional Language Features: Iterators and Closures（函数式语言特性：迭代器和闭包） | [第 12 章 — 闭包和迭代器](ch12-closures-and-iterators.md) |
| More about Cargo and Crates.io（更多关于 Cargo 和 crates.io） | [第 8.1 章 — 包管理：Cargo 和 npm](ch08-1-package-management-cargo-vs-npm.md)、[第 16.2 章 — Rust 工具生态](ch16-2-rust-tooling-ecosystem.md)；release profile 那一节本书没讲 |
| Smart Pointers（智能指针） | 讲了一部分：[第 7.1 章 — 共享的值：Rc、RefCell 和 Arc](ch07-1-shared-values-smart-pointers.md)；其余去读 |
| Fearless Concurrency（无畏并发） | [第 13 章 — 并发](ch13-concurrency.md)。本书第 13 章讲过这些内容，只是处处拿 JavaScript 来对比。第 2 阶段再读 the Book 这一章，对照一遍 |
| Fundamentals of Asynchronous Programming: Async, Await, Futures, and Streams（异步编程基础） | 讲了一部分：[第 13.1 章 — 异步编程：Promise 与 Future](ch13-1-promises-vs-futures.md)；stream 和那几个 trait 去读 |
| Object Oriented Programming Features（面向对象编程的特性） | 讲了一部分：trait 对象在 [第 10 章 — trait 和泛型](ch10-traits-and-generics.md)，把类和继承改成 trait 在 [第 15 章 — 迁移模式和案例研究](ch15-migration-patterns-and-case-studies.md)。剩下那一节用一个例子把它们合起来，可以先不读 |
| Patterns and Matching（模式与匹配） | [第 6 章 — 枚举与模式匹配](ch06-enums-and-pattern-matching.md)、[第 2.1 章 — 必备关键字参考（选读）](ch02-1-essential-keywords-reference.md)；模式的完整语法去读 |
| Advanced Features（高级特性） | 讲了一部分：`unsafe` 在 [第 14 章 — 不安全的 Rust 与 WebAssembly](ch14-unsafe-rust-and-webassembly.md)，`macro_rules!` 在 [第 12.1 章 — 宏入门](ch12-1-macros-primer.md)，关联类型和新类型模式在 [第 10.1 章 — 泛型约束](ch10-1-generic-constraints.md)，类型别名在 [第 9.1 章 — crate 级别的错误类型和 Result 别名](ch09-1-crate-level-error-types-and-result-alias.md)。这一章其余部分先不读，等进阶话题的清单叫你看的时候再看 |
| Final Project: Building a Multithreaded Web Server（结业项目：做一个多线程 Web 服务器） | [第 17 章 — 综合大项目：做一个短链接服务](ch17-capstone-project.md) 是本书自己的结业项目。the Book 这个项目没有对应，去读 |

**读 the Book 的过关清单。** 过关清单就是一张单子，写着做到什么才算过关。表里写着“去读”的那些章，照下面四条读：

- **每读一章，动手跑一遍。** 把书里的例子敲进一个用 `cargo new` 新建的空项目里运行。再改一个值，先猜输出会怎么变，然后运行确认。
- **读完合上书，写三句话。** 这一章解决什么问题？用了什么办法？什么时候不该用它？写不出来，说明还没读懂，回去再读那一节。
- **两个项目先做后读。** the Book 里有两个项目章节，就是表里写着“去读”的那两个。每个开头都有一段，说明它要做什么。读完那一段就合上书自己做。卡住超过半小时，再去看对应的那一节。做完以后比一比：它的做法和你的做法哪里不一样，为什么。
- **回本书对照一次。** 读 the Book 时碰到没把握的话题，就回到本书讲它的那一章。重读你当时没完全读懂的那几句。再读 the Book 里讲同一件事的那几段。两边对照着读，比只读一边懂得快。比如 *Smart Pointers* 那一章，就对第 7.1 章。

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

### 进阶：做习题的窍门和过关清单

第 3 阶段说的是做 Rustlings 和 Exercism。动手之前先知道几件事，能少走弯路。

**做 Rustlings 时，先知道这五件事：**

- **先读它配的说明。** 练习按话题分在 `exercises/` 下面的一个个子文件夹里。每个话题还配了一份 `README.md`，写着这个话题该先看什么资料。`README.md` 是一个说明文件，用编辑器打开就能读。动手前先读它。
- **找要改的地方，搜 `todo`。** 要改的地方都做了记号。注释里写着大写的 `TODO`，意思是“要做的事”。代码里还留着 `todo!()`，它是一个宏，程序运行到它就停下并报错。在编辑器里按 Ctrl+F，那是“查找”。输入 `todo`，搜索不区分大小写，两种记号都能搜到。
- **列表里还能按两个键。** 前面说过，按 `h` 看提示，按 `l` 列出所有练习。在练习列表里选中一道题，按 `c` 就跳到它那里。这样可以暂时跳过一道，也可以回到前面再做一遍。按 `r` 把它的文件和进度重置成没做过的样子。重置以后，编辑器里还显示旧内容。要在编辑器里把那个文件关掉，再重新打开。不这样做，一保存就把重置的内容覆盖回去了。
- **保存文件不自动检查，换个启动方式。** 一些远程借来的电脑环境里，保存文件有时不会自动检查。这种环境的行话叫容器或虚拟机。Rust 装在自己电脑上、照第 2 章装的，就不算，跳过这一条。是这种情况，改用 `rustlings --manual-run` 启动。之后在终端里按 `r`，手动重新运行当前的题。这个 `r` 是“重新运行”，和列表里那个 `r` 不是一回事。
- **用 Windows 的话**，Rustlings 的网站有个建议。用 Windows Terminal。它是微软出的终端程序。

**这一阶段的过关清单。** 过关清单的意思前面说过：一张单子，写着做到什么才算过关。

- **按 Rustlings 排好的顺序做。** 它启动以后带你走的那个顺序，是给新手排的。后面的题会用到前面题里的东西。
- **先想，再问。** 每道题先自己试上几分钟。没头绪就按 `h` 看提示。提示也看不懂，就回到本书讲这个话题的那一章，读完再回来。
- **真的卡住了，先跳过去。** 按 `l` 打开练习列表，选中下一道，按 `c` 跳过去。过两天回来重做那一道，别在同一道题上耗一整天。
- **Rustlings 做完，再去 Exercism。** 从最简单的题开始，哪怕它简单得让你想笑。
- **每道 Exercism 的题交两次。** 第一次是让测试通过。交上去以后，程序马上分析你的代码，有值得说的就会给出意见。还可以请志愿者来看，但要排队，等上几个小时甚至几天是常事。收到意见以后照着改一遍，再交一次。
- **挑一道题写两个版本。** 一个用 `for` 循环，一个用迭代器链。迭代器链是第 12 章讲过的写法。两个版本答案一样，你就知道自己更喜欢哪一种写法。

做完的标准只有一条：看到一道题，脑子里先冒出来的是“该定义哪几个类型”。到那时，你想的不再是“从哪一行开始写”。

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

## 进阶：每个进阶话题，什么时候才轮到它

上面那张单子里的每一样，平时都用不着。可是“等那个活儿出现了再回来看”，怎么知道活儿来了没有？下面这张表给每一样写了三件事：先读熟什么；什么情况算活儿来了；来了以后第一步做什么。表里的章号是本书的章号，斜体的英文名是那几本书里章和节的名字。这张表现在不用读懂每一格。等某一行的“活儿”找上你，再回来看那一行。

> **📖 名词解释**（表里的词）
> - **样板代码**：每个类型都要再抄一遍的重复代码。比如好几个结构体都要同一个方法，就得一个一个再写。
> - **热点**：程序里花时间最多的那一小块。它慢，整个程序就慢。
> - **Miri**：Rust 项目组做的一个工具。它靠运行你的程序或测试，专抓 `unsafe` 代码里违反规则的地方。它要用 nightly 工具链才跑得起来。调用 C 语言库的代码，它跑不了。
> - **nightly 工具链**：每天发布一次的试验版 Rust。第 16.2 章讲过。有些工具要它才跑得起来。
> - **QEMU**：一个模拟器的名字。模拟器前面解释过：在电脑上假装自己是那块芯片的程序。
> - **开发板**：一块用来学习的小电路板。上面焊着芯片，能用线连到电脑上。

| 话题，以及先读熟什么 | 什么时候才轮到它 | 然后第一步做什么 |
|---|---|---|
| 宏：[第 12.1 章 — 宏入门](ch12-1-macros-primer.md) | 同一段样板代码已经在第三个类型上重复，或者你想要一个自己的 `#[derive(...)]` | 跟着 the Book 的 *Macros* 一节写出第一个派生宏。它带着你建两个 crate，一个放 trait，一个放宏本身。最后用 `#[derive(HelloMacro)]` 让一个结构体自己报出自己的名字 |
| 深入 `unsafe`：[第 14 章 — 不安全的 Rust 与 WebAssembly](ch14-unsafe-rust-and-webassembly.md)、借用的规则（[第 7 章 — 所有权与借用](ch07-ownership-and-borrowing.md)） | 要调用 C 语言的库，或者你量过了，某个热点上标准库的检查真的拖慢了程序，得自己写 `unsafe` 绕开它 | 调 C 语言的库，从 [The Rustonomicon](https://doc.rust-lang.org/nomicon/) 读起，它专门讲这件事。自己写 `unsafe` 的，读 the Book 的 *Unsafe Rust* 一节。照它说的装上 Miri |
| 异步的内幕：[第 13.1 章 — 异步编程：Promise 与 Future](ch13-1-promises-vs-futures.md) | 你要自己写一个 `Future`，比如一个“到点才响”的定时器，或者你写的 Future 该完成却永远不完成，得去看 `poll` 和 `Waker` | 读 the Book 的 *A Closer Look at the Traits for Async*（仔细看异步背后的那几个 trait）。它有三节，分别讲 `Future` 这个 trait、`Pin` 类型和 `Stream` 这个 trait。async book 正在重写，读的时候拿 the Book 对照 |
| 分配器：[第 7 章 — 所有权与借用](ch07-ownership-and-borrowing.md) | 用 profiler 量出来申请内存很费时间，或者程序要跑在没有操作系统的平台上 | 记住 `String`、`Vec` 的数据放在堆上。然后打开标准库文档里 `std::alloc` 那一页，看 `#[global_allocator]` 那个例子。它只是给系统分配器 `System` 套了一层壳，分内存、收内存的活儿都还是交给 `System` 去做。照着敲一遍，就知道该在哪一层动手 |
| 嵌入式 Rust 和 `no_std`：[第 14 章 — 不安全的 Rust 与 WebAssembly](ch14-unsafe-rust-and-webassembly.md) | 你手里有一块开发板，或者你写的库想让人家也能在小设备上用 | 从 [The Embedded Rust Book](https://doc.rust-lang.org/embedded-book/) 的 *Getting started*（开始上手）读起。它先用模拟器 QEMU 跑通第一个程序，这一节不用真设备。从 *Hardware* 那一节起，都要有一块真板子 |
| 进阶的 trait 和类型：[第 10 章 — trait 和泛型](ch10-traits-and-generics.md)、[第 10.1 章 — 泛型约束](ch10-1-generic-constraints.md) | 两个 trait 的方法重名，编译器报错，说有好几个同名的方法都能用，或者你想用一个“永远不会有值”的类型，表示“这个分支不可能发生” | 读 the Book 的 *Advanced Traits* 里 *Disambiguating Between Identically Named Methods*（分辨同名的方法）那一节，和 *Advanced Types* 里 *The Never Type That Never Returns*（永远不返回的 never 类型）那一节 |

**关键要点**：这六样东西，写有用的 Rust 程序一样都用不着。记住这张表在哪儿，比记住表里的内容要紧。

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

## 进阶：怎样读标准库文档的一页

先补三条离线命令。前面说过，`rustup doc --book` 能不联网打开 the Book。同一次安装还带来了另外几本书的离线副本。`rustup doc --rust-by-example` 打开 Rust by Example。`rustup doc --nomicon` 打开 The Rustonomicon。`rustup doc --embedded-book` 打开 The Embedded Rust Book。忘了名字，就运行 `rustup doc --help`。它列出全部能用这条命令打开的书。

再说怎样读。“查，不要从头读”说起来容易。真打开一页，常常是一行看不懂的签名，加几段英文。前面把标准库文档比作字典。这一节就学怎样读一个词条。拿 `Vec` 的 `remove` 当例子。

> **📖 名词解释**（这一节的词）
> - **签名（signature）**：一个方法的名字、它要哪几样东西、它交回来什么，合写在开头的那一行。
> - **泛型**：带“空格”的代码模板，用的时候把具体类型填进去（第 10 章）。
> - **关联类型**：trait 清单里留的一个“空格”，实现这个 trait 的时候才填上具体的类型（第 10.1 章）。
> - **断言（assert）**：一句“我断定这件事成立”的检查。不成立，程序就 panic。
> - **panic**：程序报错并停下。遇到不该发生的事，比如下标越界，Rust 就会这样。第 5 章见过。

> **💡 生活比喻**
> 字典里每个词条的排法都一样。先标词性，再给释义。容易用错的地方，印一个【注意】单独提醒。最后给一两个例句，让你看到这个词在句子里长什么样。学会读一个词条，下一页就不用再学。
>
> 对应到程序里：标准库文档里每个方法的页面也是这么几块。开头一行是签名，相当于词性。接着一段说明，是释义。有危险的地方单列一节 `Panics`，是【注意】。最后是 `Examples`，是例句。

### 一个词条的四块

打开标准库文档。网址在前面那张资源表里。前面说它有一个搜索框。那个搜索框要先点页面顶上的 `Search`（搜索）按钮才出现。按钮是一个放大镜的图标。点它，在出现的搜索框里输入 `Vec`。下面列出结果，点 `std::vec::Vec` 那一条。`::` 读作“里面的”：std 里面的 vec 里面的 `Vec`。点完就到了 `Vec` 的页面。在很长的方法列表里点 `remove`，页面会跳到属于它的那一段。`remove` 的意思是“移除”。这一段从上到下，最多是四块：

1. **签名**：开头那一行，写着名字、要什么、交回什么。
2. **说明**：一段话，讲它做什么。中间常有一段 `Note:`，讲什么时候不该用它。
3. **`Panics`**：一小节，讲什么情况下它会让程序停下。
4. **`Examples`**：几个例子。

下面一块一块看。

**第一块，签名。** `remove` 的签名是 `pub fn remove(&mut self, index: usize) -> T`。从左往右读，分四截：

- `pub fn` 说明这是一个公开的函数。`pub` 的意思是“公开的”，第 8 章讲过。`remove` 是它的名字。
- `&mut self` 说明它要把这个 `Vec` 借去改。这是第 7 章的可变引用。因为它要挪动里面的元素。
- `index: usize` 是它的参数。这里说的参数是交给方法的东西，不是第 2 章的命令行参数。`usize` 是一种非负整数，第 3 章讲过。
- `-> T` 说明它交回来一个 `T`。`T` 是这个 `Vec` 里装的那种类型。

**第二块，说明。** 第一句的意思是“取出并返回下标处的元素，后面的元素都往左挪”。下面有一段 `Note:`，`Note` 是“注意”。它说：挪元素要花时间，列表越长越慢。不需要保持顺序的话，用 `swap_remove`。`swap_remove` 是另一个方法，名字里的 `swap` 是“交换”。这样的 `Note` 最值得读。它说的是“什么时候不该用这个方法”。

**第三块，`Panics`。** 这一块只有一句，下标越界就 panic。`panic` 是程序报错并停下，上面的名词解释里有。读任何一个方法，先找这一块。它提前告诉你，什么情况下这个方法会让程序停下。不是每个方法都有这一块。没有这一块的方法，就不会 panic。下面会看到的 `get` 方法就没有。

**第四块，`Examples`。** `Examples` 是“例子”。`remove` 的例子只有三行：

```rust
// Rust —— 文档页上 remove 的例子，原样抄过来
let mut v = vec!['a', 'b', 'c'];
assert_eq!(v.remove(1), 'b');
assert_eq!(v, ['a', 'c']);
```

上面这段 Rust 代码做的事：`v` 是一个 `Vec`，装着三个字母。`assert_eq!(左边, 右边)` 是一条断言，第 14.1 章的测试里用过它。它断定左右两边相等，不相等就 panic。第一行断言“取出下标 1 的元素，得到 `'b'`”。第二行断言“取完以后，`v` 剩下 `['a', 'c']`”。文档的例子几乎都这样写。没有 `fn main`，也不打印。因为 Rust 发布新版本之前，这些例子会被当成测试，一个一个自动跑过。

### 亲手试一遍

把这页上的话亲手试一遍，比读十遍记得牢。新建一个项目来试。像第 2 章那样，在放项目的那个文件夹里打开终端，运行：

```bash
$ cargo new queue
$ cd queue
```

`queue` 是“队伍”的意思。提示符的最后是 `queue`，就说明进对了。用编辑器打开 `queue` 文件夹里的 `src/main.rs`。把里面的内容全删掉，换成下面这段。第一行注释可以不打，不打的话下面的行号各减 1。行末的中文注释也可以不打。保存，然后运行 `cargo run`：

```rust
// Rust —— 把文档页上的几句话亲手试一遍
fn main() {
    let mut queue = vec!["Ada", "Grace", "Linus"];
    let first = queue.remove(0);          // 取出下标 0 的元素并返回；后面的元素都往前挪
    println!("{first} {:?}", queue);      // Ada ["Grace", "Linus"]
    println!("{:?}", queue.get(10));      // None —— get 的页面写着：越界时返回 None
    println!("{}", queue.len());          // 2
    // queue.remove(10);                  // ❌ 文档说“下标越界就 panic”，真会发生
}
```

上面这段 Rust 代码做的事，逐行看。行号把第一行注释算进去。

- 第 2 到第 9 行是 `main` 函数。
- 第 3 行造一个 `Vec`，叫 `queue`。它装着三个名字。`mut` 说明它待会儿要被改。
- 第 4 行就是文档说的那句话。`queue.remove(0)` 取出排在最前面的 `"Ada"`，交给变量 `first`。剩下的两个往前挪。
- 第 5 行打印 `first` 和 `queue`。`{first}` 是占位符，等着填 `first` 的值。打印出 `Ada ["Grace", "Linus"]`。
- 第 6 行试另一个方法 `get`。它的页面写着“越界时返回 `None`”。`queue` 里只剩两个，下标 10 越界了。所以打印出 `None`，程序没有停。
- 第 7 行 `len()` 数一数还剩几个，打印 `2`。
- 第 8 行注释掉了。`remove` 的页面说“下标越界就 panic”。把这一行开头的 `//` 删掉再运行，程序真的会停。屏幕上多出的一句话里有 `removal index (is 10) should be < len (is 2)`。意思是“要移除的下标是 10，应该小于长度 2”。这就是文档那句话落到这一次调用上的样子。看完把 `//` 加回去。

程序停下以后，cargo 还会多打一行红字，末尾是 `(exit code: 101)`，第 5 章见过。那是它在说“程序没正常结束”。

### 签名看不懂怎么办

有时签名看不懂。`get` 的签名是 `pub fn get<I>(&self, index: I) -> Option<&<I as SliceIndex<[T]>>::Output>`，后面还跟着半行 `where`。其中的 `<I>` 是泛型，`::Output` 是关联类型。看不懂不要紧，先跳到它的 `Examples`：

```rust
// Rust —— get 的页面上的例子，原样抄过来
let v = [10, 40, 30];
assert_eq!(Some(&40), v.get(1));
assert_eq!(Some(&[10, 40][..]), v.get(0..2));
assert_eq!(None, v.get(3));
assert_eq!(None, v.get(0..4));
```

上面这段 Rust 代码做的事：`v` 是一个装着三个数的数组。例子用的是数组，不是 `Vec`。数组也能用 `get`，用法和 `Vec` 一样。例子说明了 `get` 的两种用法。交给它一个下标，比如 `v.get(1)`，它交回一个元素 `Some(&40)`。`&40` 是指向 40 的引用。交给它一个范围，比如 `v.get(0..2)`，它交回一小段，写作 `Some(&[10, 40][..])`。方括号里的 `[10, 40]` 是取出来的那两个数。后面的 `[..]` 表示这一段整个都要，不再切小。它就是从下标 0 到下标 2 之前的那两个数。越界的时候两种用法都交回 `None`：`v.get(3)` 和 `v.get(0..4)` 都是。签名里那一长串，就是为了让同一个方法两种都能收。规律是：例子里最常见的那种用法，就是你现在要用的。剩下的，等用得上时再回头看签名。

### 一个类型的页面还有哪些块

一个类型的页面再往下翻，还有几大块。

- **Implementations**：它自己的全部方法。`Implementation` 是“实现”。
- **Methods from Deref**：全名是 `Methods from Deref<Target = [T]>`。`Vec` 的页面会多这一块。里面列的方法其实属于切片（第 7 章）。本章前面介绍 `Deref` 时说过，它让一个类型能用在“里面包着的那个值”该出现的地方。`Vec` 里面包着一段连续的格子，也就是一个切片。所以 `Vec` 能当成切片来用，切片的方法也列在这里。
- **Trait Implementations**：列出它实现了哪些 trait。每个名字都是链接，点进去就是那个 trait 的页面。
- **Auto Trait Implementations**：现在可以跳过。
- **Blanket Implementations**：现在可以跳过。

前面把标准库文档比作字典，说词条后面还列着“参见”。在类型的页面上，“参见”就在页面底下。`Trait Implementations` 列着这个类型实现了哪些 trait。点进其中一个 trait 的页面，底下又反过来列着哪些类型实现了它。顺着这两张清单点下去，就能从一个类型走到和它相关的一圈。

页面里还有一处要说。每个签名旁边靠右的地方，有一个 `Source`（源代码）链接。前面说“点 `src` 链接能看源代码”，点的就是它。旧一点的版本里，它叫 `src`。

所以查一个方法，不用读整页。按这个顺序找：先看签名，再看说明里的 `Note`，再看 `Panics`，最后看 `Examples`。

**关键要点**：标准库文档像字典，查哪个词翻哪一页。一个词条最多四块：签名、说明、`Panics`、`Examples`。会让程序停下的方法才有 `Panics` 这一块。查的顺序：签名、说明里的 `Note`、`Panics`、`Examples`。签名看不懂，就先看例子。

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

## 进阶：编译器放过的习惯，让 Clippy 来找

上面自测里的四个习惯，编译器一个都不肯放过。麻烦的是另一类习惯。它们在 Rust 里照样能编译、照样能运行，一声不响。“先看标志，再取值”就是一个。JavaScript 程序员不想让程序崩掉的时候，常常这样写：让函数交回一个带着标志的对象。标志是一个说“成了没成”的值。调用的人先看标志，再取值。

> **📖 名词解释**（这一节的词）
> - **Clippy**：Rust 自带的代码检查工具。它专挑写得不地道的代码，提出警告。程序照样能编译、能运行。第 16.2 章细讲。第 16 章把它比作批作文的语文老师。
> - **警告（warning）**：工具提醒你“这里写得不太好”的一行话。它不是报错。有警告，程序照样能编译、能运行。
> - **检查（lint）**：代码检查工具手里的一条条规矩。Clippy 的每一条检查都有一个名字，比如这一节会碰到的 `unnecessary_unwrap`。

> **💡 生活比喻**
> 有一个抽奖箱，里面要么装着一个奖品，要么是空的。一种办法分两步：先问工作人员“箱子里有奖品吗”，听到“有”，再自己伸手进去摸。问是问，摸是摸，两步谁也不绑着谁。你也可以不问，直接伸手进去摸。箱子正好是空的，你就会扑空，摔一跤。另一种办法只有一步：把箱子倒出来。有奖品，奖品就在你手里。箱子是空的，手里就什么也没有。看到什么，手里就拿什么。
>
> 对应到程序里：箱子是查表的结果，一个 `Option`。装着奖品是 `Some(分数)`，空的是 `None`。问工作人员是 `is_some()`，伸手进去摸是 `unwrap()`。不问就摸、扑空摔跤，是 `unwrap()` 遇到 `None` 时 panic。倒出来看，是 `match`。

### 先看 JavaScript 里的写法

```js
// JavaScript —— 先看标志 ok，再取值 score
const SCORES = { ada: 90, grace: 85 };              // 成绩表：名字 → 分数

function lookup(name) {
  if (name in SCORES) return { ok: true, score: SCORES[name] };   // 查到了：ok 是 true，带着分数
  return { ok: false, error: name + " has no score yet" };        // 没查到：ok 是 false，带着一句说明
}
for (const name of ["ada", "linus"]) {
  const result = lookup(name);
  if (result.ok) console.log(result.score);          // 先看标志，再取值 —— 90
  else console.log(result.error);                    // linus has no score yet
}
```

上面这段 JavaScript 代码做的事，分三步：

- `SCORES` 是一个对象，这里当成绩表用。`ada` 的分数是 90，`grace` 的分数是 85。
- 函数 `lookup`（查找）收到一个名字 `name`。`name in SCORES` 是在问“表里有没有这个名字”。有，就交回一个对象 `{ ok: true, score: … }`。`ok` 是标志，`score` 是查到的分数。没有，就交回 `{ ok: false, error: … }`。`error` 里是一句说明。
- 下面的 `for (const name of […])` 是一个循环。它把 `"ada"` 和 `"linus"` 各交给 `name` 一次，大括号里的代码就各跑一遍。循环里先看 `result.ok`。是 `true` 才去读 `result.score`，打印出 90。是 `false` 就打印那句说明。

这种写法有两个漏洞。第一，没有什么拦着你不看 `ok` 就去读 `score`。比如写 `lookup("linus").score`：没查到的人根本没有分数，读到的是 `undefined`（这里没有值）。第二，“看标志”和“取值”是两步。两步之间可能隔着好几行。以后改代码，很容易把其中一步挪走，另一步留在原地。

### 照着这个思路写 Rust

带着这个习惯来到 Rust，第一稿多半是这样。它能编译，也能运行。

```rust
// Rust —— 第一稿：照着 JavaScript 的思路翻译。能编译，也能运行
fn main() {
    let scores = std::collections::HashMap::from([("ada", 90), ("grace", 85)]);
    for name in ["ada", "linus"] {
        let result = scores.get(name);
        if result.is_some() {                                  // 第一步：问一句“查到了吗？”
            println!("{}", result.unwrap());                   // 第二步：硬把值取出来 —— 90
        } else {
            println!("{name} has no score yet");               // 没查到时：直接打印一句说明
        }
    }
}
```

上面这段 Rust 代码做的事，逐行看。行号把第一行注释算进去。

- 第 2 到第 12 行是 `main` 函数。
- 第 3 行造成绩表 `scores`。`std::collections::HashMap` 就是第 5 章的 `HashMap`。`::` 读作“里面的”，第 2 章说过。平时先写一行 `use std::collections::HashMap;`，再写 `HashMap`。这里直接写全名，省一行。`HashMap::from([...])` 用两对“名字、分数”造出一张表。
- 第 4 行是 `for` 循环。它把 `"ada"` 和 `"linus"` 各交给 `name` 一次。
- 第 5 行查表。`scores.get(name)` 交回一个 `Option`，第 6 章讲过：一个盒子里可能有、也可能没有东西。查到了，交回 `Some(分数)`。这里的分数是一个引用，第 7 章讲过。没查到，交回 `None`。
- 第 6 行是第一步。`result.is_some()` 问一句“是 `Some` 吗？”，回答 `true` 或 `false`。
- 第 7 行是第二步。`result.unwrap()` 把 `Some` 里面的分数硬取出来，打印。
- 第 8 到 10 行：没查到时，打印一句说明。这一稿没把说明装进盒子里，所以直接写在 `else` 里。

用 `cargo run` 运行它，先打印 `90`，再打印 `linus has no score yet`。这段代码没有错。可它还是老样子：`is_some()` 和 `unwrap()` 是两步，谁也不绑着谁。要是有人把第 6 行的 `is_some()` 删了，直接 `unwrap()`，查不到时程序会 panic。这就是比喻里不问就伸手摸的那一跤。报错里有 ``called `Option::unwrap()` on a `None` value``。这比悄悄交出一个 `undefined` 好，可程序还是错的，而且要等到跑起来才发现。编译器看不出这有什么问题，Clippy 看得出。

想亲眼看 Clippy 怎么说，照这三步做。先把输入法切到英文。用 Windows 自带的微软拼音，按一下 Shift。或者点任务栏右下角的“中”，让它变成“英”。用 Mac，按一下 Caps Lock 键切换中英文。那是个大写锁定键。也可以点屏幕右上角的输入法图标，选英文。中文输入法打出来的括号、引号、分号，电脑不认。

**第一步：新建项目。** 像第 2 章那样，在放项目的那个文件夹里打开终端，运行：

```bash
$ cargo new scores
$ cd scores
```

`scores` 是“分数”的意思。提示符的最后是 `scores`，就说明进对了。

**第二步：换代码。** 用编辑器打开 `scores` 文件夹里的 `src/main.rs`。把里面的内容全删掉，换成上面那段 Rust。保存。第一行注释和行末的中文注释都可以不打。第一行注释不打的话，下面的行号各减 1。

### Clippy 怎么说

**第三步：让 Clippy 来看。** 在 `scores` 文件夹里的终端运行：

```bash
$ cargo clippy
```

屏幕上先打一行 `Checking scores …`（正在检查）。接着是 Clippy 的一条意见。其中的几行是这样的：

```text
warning: called `unwrap` on `result` after checking its variant with `is_some`
 --> src\main.rs:7:28
  |
6 |         if result.is_some() {
  |         ------------------- help: try: `if let Some(<item>) = result`
7 |             println!("{}", result.unwrap());
  |                            ^^^^^^^^^^^^^^^
```

这条意见，还是看三处。下面说“引文第 N 行”，指的是书里引的这七行。从 `warning:` 那一行数起，它是第 1 行。

- **结论**（引文第 1 行）：`warning` 是“警告”。整句是说：先检查了 `result` 是不是 `Some`，接着又对它调用 `unwrap`。`called … on result` 是“对 `result` 调用了 `unwrap`”。`after checking its variant with is_some` 是“在用 `is_some` 检查过它是哪一种之后”。
- **地点**（引文第 2 行）：`src\main.rs:7:28`。代码第 7 行、第 28 个字符。空格也算字符：这一行开头有 12 个空格，`result` 的 `r` 正好是第 28 个。Windows 上路径里的斜杠是 `\`。macOS 和 Linux 上写成 `src/main.rs`。
- **箭头**（引文第 4 到 7 行）：第 4 行是 `if` 那一行代码，原样摘出来。第 5 行一排 `-`，一共 19 个，画在 `if result.is_some()` 下面。它右边接着一句 `help: try:`。第 6 行是 `unwrap` 那一行代码。第 7 行一排 `^` 指着 `result.unwrap()`：出事的就是它。引文里没抄这两行代码末尾的中文注释。你照书上打了注释的话，屏幕上代码第 6、7 两行末尾各有一段。

和编译器的报错一样，Clippy 的意见常常带着一条**建议**。引文第 5 行的 `help:` 是“帮忙”。它给的建议是 `` `if let Some(<item>) = result` ``。`if let` 第 6 章讲过。意思是“如果 `result` 是 `Some`，就把里面的值交给一个名字”。`<item>` 是个占位符，名字由你来取。

书里省略了三行。你在屏幕上会多看到它们，在 `^^^^` 那一行下面。一行只有 `|`，两行以 `=` 开头。`=` 开头的一个是网址，一条是给编译器看的说明，先不用管。网址的末尾写着这条检查的名字 `unnecessary_unwrap`。`unnecessary` 是“不必要的”。再往下空一行，是一句总结，末尾是 `generated 1 warning`。意思是“`scores` 这个程序有 1 条警告”。最后是 `Finished`（检查完了）。

Clippy 的意思是：你既然分了两种情况，就让每种情况各自带着自己的值。这两种情况就是“是 `Some`”和“不是 `Some`”。它的建议是 `if let`。这里两种情况都要做事，用 `match` 写出来更整齐，意思一样。

### 照着建议改

```rust
// Rust —— 照 Clippy 的建议改：一次 match，“看情况”和“取值”并成一步
fn main() {
    let scores = std::collections::HashMap::from([("ada", 90), ("grace", 85)]);
    for name in ["ada", "linus"] {
        match scores.get(name) {
            Some(score) => println!("{}", score),          // 90
            None => println!("{name} has no score yet"),   // linus has no score yet
        }
    }
}
```

上面这段 Rust 代码做的事：第 2 到第 4 行和第一稿一样。第 5 行 `match scores.get(name)` 一句话做了两件事。看结果属于哪种情况，并且把里面的值取出来，交给那一支里的名字。走进 `Some(score)` 这一支，手里才有 `score`。第 6 行直接打印它，得到 90。走进 `None` 这一支，手里只有 `name`，第 7 行打印一句说明。想在这一支里用 `score` 也用不上。编译器不认识这个名字，报 `E0425`（第 3 章见过：在这个作用域里找不到这个值）。程序打印的还是 `90` 和 `linus has no score yet`。把这段换进 `src/main.rs`，再运行 `cargo clippy`，一条警告也没有了。

还有两点要知道。

- `is_some()` 本身没有错。只问一句“有没有”、不去取值，Clippy 一句话也不说。想查一个 `Result` 成没成，在测试里写 `assert!(result.is_ok())`，用它正合适。Clippy 反对的只是“先用 `is_some()` 问一遍，再用 `unwrap()` 硬取”这个组合。
- `Result` 也一样。先 `is_ok()` 再 `unwrap()`，Clippy 同样会挑，建议是 `if let Ok(<item>) = result`。`Result` 的两种情况是 `Ok(值)` 和 `Err(说明)`（第 9 章）。改法和上面一模一样：`match` 里一支写 `Ok(score)`，一支写 `Err(message)`。

**关键要点**：“先看标志，再取值”这个习惯，编译器不管，Clippy 管。照它的建议，用 `match` 或 `if let` 一次把情况和值一起拿到。以后每次提交之前都运行一次 `cargo clippy`，就是为了让它替你找这一类毛病。

***

## 最后几点建议

- **把报错信息读完**：最后几行常常直接写着怎么改；第 7 章教过怎样读一条报错。
- **让类型替你干活**：用枚举代替一个字符串，用 `Option` 代替一个可能缺的字段。那些你在 JavaScript 里要写测试来防的情况，现在变成了编译错误。
- **让“写代码、查一下”的循环短一点**：每写几行就 `cargo check` 一次；每次提交之前跑 `cargo clippy` 和 `cargo fmt`。
- **只移植划算的部分**：把一个模块从 JavaScript 搬到 Rust 之前，先量一量；在 JavaScript 里读起来更顺的，就留在 JavaScript 里（第 1 章）。
- **读别人写的 Rust**：标准库和一些小的 crate 里，到处都是你以后会一直遇到的惯用写法。

> 📌 **另请参阅：** [第 16 章 — 最佳实践](ch16-best-practices.md) 讲了更多该丢掉的 JavaScript 习惯，以及编译器拒绝你的代码时该怎么办。本站的 [Async Rust](../async-book/)、[Rust Patterns](../rust-patterns-book/) 和 [Rust Engineering Practices](../engineering-book/) 从这本书停下的地方继续往下讲。

***
