# Rust 模式与工程实践指南

## 讲师简介

- 微软 SCHIE 团队的首席固件架构师。SCHIE 的全称是“硅与云硬件基础设施工程”（Silicon and Cloud Hardware Infrastructure Engineering）。
- 行业资深专家，擅长安全、系统编程（固件、操作系统、虚拟机监控器）、CPU 与平台架构，以及 C++ 系统开发。
- 2017 年（@AWS EC2）开始用 Rust 编程，从此爱上了这门语言。

> **📖 名词解释**
> - **固件（firmware）**：藏在硬件设备里面的软件。设备一通电，它就开始干活，比如路由器里自带的那一小段程序。
> - **架构师（architect）**：给一整套系统画“总蓝图”的人，决定大方向上怎么搭。
> - **虚拟机监控器（hypervisor）**：一台电脑上同时跑好几台“虚拟电脑”时，负责给它们分配和管理硬件的那层软件。

---

先说清楚这是一本什么样的书。

这是一本讲 **Rust 模式**的实战指南。所谓“模式”，就是前人反复试过、证明好用的固定写法——就像菜谱：照着做，菜就不会做砸。这本书专挑真实项目里最常见的那些模式来讲。

它**不是语言教程**。书里默认你已经会写基本的 Rust 代码，想再往上走一步。每一章只讲一个概念：先说清楚什么时候该用它、为什么要用它，再给你能编译通过的示例，中间还穿插练习。

## 适合的读者

- 读完了《Rust 程序设计语言》（*The Rust Programming Language*），却还在犯愁“我到底该怎么设计这个？”的开发者
- 正在把正式上线的系统从 C++/C# 搬到 Rust 的工程师
- 被泛型、trait 约束（trait bound）或者生命周期（lifetime）的报错卡住过，想要一套系统化工具箱的人

> **📖 名词解释**
> - **泛型（generic）**：带“空格”的代码模板，用的时候把具体类型填进去。
> - **trait**：一张“能力清单”，规定“会做哪些事”。trait 约束（trait bound）就是一条要求：“填进来的类型，必须会做清单上的这些事。”
> - **生命周期（lifetime，写成 `'a`）**：给“借用关系能维持多久”做的标记，保证借来的东西还在用时，不会被主人扔掉。
> - **生产系统**：正式上线、真实用户正在用的程序。后文的“生产代码库”“生产环境”都是这个意思。

## 前置知识

开始之前，下面这些东西你应该已经会用：

- 所有权（ownership）、借用（borrowing）和生命周期（基础级别）
- 枚举（enum）、模式匹配（pattern matching）以及 `Option`/`Result`
- 结构体（struct）、方法以及基础 trait（`Display`、`Debug`、`Clone`）
- Cargo 基础：`cargo build`、`cargo test`、`cargo run`

> **📖 名词解释**（忘了的同学在这里补一课）
> - **所有权**：每个值都有唯一的主人。主人把它交出去以后，自己就不能再用了。
> - **借用**：向主人借来用一用。很多人可以同时只读借，但同一时刻只能有一个人可写借。
> - **枚举**：“多选一”的盒子，只能是其中一种情况。**模式匹配**（`match`）就是照着盒子里是哪种情况，分门别类来处理。
> - **`Option` / `Result`**：可能有、也可能没有的盒子（`Some` / `None`）；一次操作的成功或失败（`Ok` / `Err`）。
> - **结构体**：把几个数据打包在一起组成的一种类型，像一张填了好几栏的登记表。
> - **`Display`、`Debug`、`Clone`**：三张常见的能力清单，分别管“怎样变成好看的文字”“怎样打印出来方便排查问题”“怎样复制一份”。
> - **Cargo**：Rust 的管家工具。`cargo build` 负责编译，`cargo test` 负责跑测试，`cargo run` 负责运行程序。

## 如何使用本书

### 难度标识

每一章都标了难度等级：

| 符号 | 等级 | 含义 |
|--------|-------|---------|
| 🟢 | 基础 | 每个 Rust 开发者都用得上的核心概念 |
| 🟡 | 中级 | 正式项目里常用的模式 |
| 🔴 | 高级 | 语言内部深处的工作方式——用到时再查 |

### 进度指南

下表列出每一章的主题、建议花的时间，以及“学到什么程度算过关”。主题一栏里有不少术语（单态化、GAT、vtable……），现在不用懂，讲到那一章时都会解释。

| 章节 | 主题 | 建议用时 | 过关标准 |
|----------|-------|----------------|------------|
| **第一部分：类型层面的模式** | | | |
| 1. 泛型 🟢 | 单态化、const 泛型、`const fn` | 1–2 小时 | 能说出什么时候 `dyn Trait` 比泛型更合适 |
| 2. Trait 🟡 | 关联类型、GAT、blanket 实现、vtable | 3–4 小时 | 能设计出带关联类型的 trait |
| 3. Newtype 与类型状态 🟡 | 零开销安全、编译期状态机 | 2–3 小时 | 能用“类型状态”的思路搭出一个 builder |
| 4. PhantomData 🔴 | 生命周期标记、变型、drop 检查 | 2–3 小时 | 能解释为什么 `PhantomData<fn(T)>` 和 `PhantomData<T>` 不一样 |
| **第二部分：并发与运行时** | | | |
| 5. 通道 🟢 | `mpsc`、crossbeam、`select!`、actor | 1–2 小时 | 能做出一个靠通道分发任务的工作线程池 |
| 6. 并发 🟡 | 线程、rayon、Mutex、RwLock、原子操作 | 2–3 小时 | 面对具体场景，能选对合适的同步工具 |
| 7. 闭包 🟢 | `Fn`/`FnMut`/`FnOnce`、组合子 | 1–2 小时 | 能写出“把闭包当参数收进来”的函数 |
| 8. 函数式 vs 命令式 🟡 | 组合子、迭代器适配器、函数式模式 | 2–3 小时 | 能说出什么时候函数式写法比命令式写法更好 |
| 9. 智能指针 🟡 | Box、Rc、Arc、RefCell、Cow、Pin | 2–3 小时 | 能说出每种智能指针各自适合什么场景 |
| **第三部分：系统与生产实践** | | | |
| 10. 错误处理 🟢 | thiserror、anyhow、`?` 运算符 | 1–2 小时 | 能设计出一组分层的错误类型 |
| 11. 序列化 🟡 | serde、零拷贝、二进制数据 | 2–3 小时 | 能写出自己的 serde 反序列化器 |
| 12. Unsafe 🔴 | 超能力、FFI、UB 陷阱、分配器 | 2–3 小时 | 能用一层安全、靠得住的接口，把 `unsafe` 代码包起来 |
| 13. 宏 🟡 | `macro_rules!`、过程宏、`syn`/`quote` | 2–3 小时 | 能用 `tt` 递归（munching）的技巧写声明式宏 |
| 14. 测试 🟢 | 单元/集成/文档测试、proptest、criterion | 1–2 小时 | 能搭起“基于属性的测试” |
| 15. API 设计 🟡 | 模块布局、人体工学 API、feature flag | 2–3 小时 | 能用上“解析而非验证”这种写法 |
| 16. Async 🔴 | Future、Tokio、常见陷阱 | 1–2 小时 | 能认出 async 代码里常见的坏写法 |
| **附录** | | | |
| 参考卡片 | 快速查阅 trait 约束、生命周期、模式 | 按需 | — |
| 综合项目 | 类型安全的任务调度器 | 4–6 小时 | 交出一个能运行的实现 |

**总预计时间**：完整学一遍并做完练习，大约需要 30–45 小时。

### 完成练习

每章末尾都有一个动手练习。想学到东西，请照下面四条做：

1. **先自己尝试**——看答案之前，至少先琢磨 15 分钟
2. **亲手敲代码**——不要复制粘贴。亲手敲一遍，手才记得住
3. **修改答案**——加一个功能、改一个条件，或者故意弄坏一处再修好
4. **查看交叉引用**——大多数练习都会把好几章的模式合在一起用

综合项目（附录）会把全书各章的模式合起来，做成一个完整的、能正式上线的系统。

## 目录

### 第一部分：类型层面的模式

**[1. 泛型——全貌](ch01-generics-the-full-picture.md)** 🟢
单态化（编译器为每种类型各抄一份专用代码）、代码变大的取舍、泛型 vs 枚举 vs trait 对象、const 泛型、`const fn`。

**[2. 深入理解 Trait](ch02-traits-in-depth.md)** 🟡
关联类型、GAT、blanket 实现、marker trait、vtable、HRTB、扩展 trait、枚举分发。

**[3. Newtype 与类型状态模式](ch03-the-newtype-and-type-state-patterns.md)** 🟡
零开销类型安全、编译期状态机、builder 模式、配置 trait。

**[4. PhantomData——不携带数据的类型](ch04-phantomdata-types-that-carry-no-data.md)** 🔴
生命周期标记、计量单位模式、drop 检查、变型（variance）。

### 第二部分：并发与运行时

**[5. 通道与消息传递](ch05-channels-and-message-passing.md)** 🟢
`std::sync::mpsc`、crossbeam、`select!`、背压、actor 模式。

**[6. 并发、并行与线程](ch06-concurrency-vs-parallelism-vs-threads.md)** 🟡
OS 线程、作用域线程、rayon、Mutex/RwLock/原子操作、Condvar、OnceLock、无锁模式。

**[7. 闭包与高阶函数](ch07-closures-and-higher-order-functions.md)** 🟢
`Fn`/`FnMut`/`FnOnce`、把闭包当参数或返回值、组合子、高阶 API。

**[8. 函数式 vs 命令式：优雅何时胜出（何时不胜出）](ch08-functional-vs-imperative-when-elegance-wins.md)** 🟡
组合子、迭代器适配器、函数式模式。

**[9. 智能指针与内部可变性](ch09-smart-pointers-and-interior-mutability.md)** 🟡
Box、Rc、Arc、Weak、Cell/RefCell、Cow、Pin、ManuallyDrop。

### 第三部分：系统与生产实践

**[10. 错误处理模式](ch10-error-handling-patterns.md)** 🟢
thiserror vs anyhow、`#[from]`、`.context()`、`?` 运算符、panic。

**[11. 序列化、零拷贝与二进制数据](ch11-serialization-zero-copy-and-binary-data.md)** 🟡
serde 基础、枚举表示、零拷贝反序列化、`repr(C)`、`bytes::Bytes`。

**[12. Unsafe Rust——可控的危险](ch12-unsafe-rust-controlled-danger.md)** 🔴
五大超能力、健全的抽象、FFI、UB 陷阱、arena/slab 分配器。

**[13. 宏——编写代码的代码](ch13-macros-code-that-writes-code.md)** 🟡
`macro_rules!`、什么时候该用（不该用）宏、过程宏、derive 宏、`syn`/`quote`。

**[14. 测试与基准测试模式](ch14-testing-and-benchmarking-patterns.md)** 🟢
单元/集成/文档测试、proptest、criterion、mock 策略。

**[15. Crate 架构与 API 设计](ch15-crate-architecture-and-api-design.md)** 🟡
模块布局、API 设计清单、人体工学参数、feature flag、workspace。

**[16. Async/Await 基础](ch16-asyncawait-essentials.md)** 🔴
Future、Tokio 快速入门、常见陷阱。（想深入了解 async，请看我们的 Async Rust 培训。）

### 附录

**[总结与参考卡片](ch18-summary-and-reference-card.md)**
模式决策指南、trait 约束速查表、生命周期省略规则、延伸阅读。

**[综合项目：类型安全的任务调度器](ch19-capstone-project.md)**
把泛型、trait、类型状态、通道、错误处理和测试合在一起，做成一个完整的系统。

***
