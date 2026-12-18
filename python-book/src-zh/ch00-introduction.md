# 写给 Python 程序员的 Rust：完整培训指南

先打个比方。

> **💡 生活比喻**
> 想象两个人在整理一大箱杂物。
>
> 头一个人用的是 Python 的办法：想放什么就放什么，放进箱子时不贴标签，等要用的时候打开一看，才知道里面到底是什么；没人要的东西也不用自己扔，有位保洁员在旁边巡视，看见没人在用的就顺手清走。
>
> 第二个人用的是 Rust 的办法：装箱之前，每样东西都要贴上标签，放进贴着同一种标签的格子里；贴错了，旁边盯着全程的检查员当场就指出来。每样东西归谁管、什么时候扔，也都有明明白白的规矩，用不着保洁员。
>
> 对应到程序里：“标签”就是类型；“检查员在你动手之前就检查”就是编译期；“东西归谁管的规矩”就是 Rust 管理内存的办法。Python 是头一种（动态类型，加上垃圾回收），Rust 是第二种（静态类型，编译期就保证内存安全）。

这是一本内容全面的指南，写给有 Python 经验、想学 Rust 的开发者。它从基础语法一直讲到进阶的写法（模式），重点讲的是“思路要怎么换”：从一门动态类型、靠垃圾回收清理内存的语言，转到一门静态类型、编译期就保证内存安全的系统语言，有哪些想法必须跟着变。

> **📖 名词解释**
> - **语法（syntax）**：一门编程语言里“句子该怎么写”的规矩。
> - **类型（type）**：给每个值贴的“种类标签”，说明它是什么、能怎么用。
> - **动态类型（dynamically-typed）**：标签不是写程序的时候贴的，而是等程序跑起来、用到那个值的时候才看它是什么。同一个变量，这会儿装数字、过一会儿装文字，都行。Python 就是动态类型的语言。
> - **垃圾回收（garbage collection）**：程序跑的时候，有个“保洁员”自动把没人再用的数据清走，程序员不用自己收拾。Python 就是这样清理内存的。
> - **静态类型（statically-typed）**：写程序的时候，每个变量就要贴好标签，而且不能换。Rust 是静态类型的语言。
> - **系统语言（systems language）**：适合写操作系统这类“离硬件很近”的软件的编程语言。操作系统是 Windows、Linux 这类管着整台电脑的软件。
> - **内存（memory）**：电脑里临时存放数据的地方，程序正在用的数据都放在这里。
> - **编译期内存安全（compile-time memory safety）**：像“用了已经被清走的数据”这样的内存错误，不用等程序跑起来才发现，编译器在编译期就能查出来。编译期是“做饭前看菜谱”——程序还没跑，编译器正在检查你的代码；编译器是把你写的代码翻译成电脑能执行的程序的程序。
> - **模式（pattern）**：前人反复试过、证明好用的固定写法，就像菜谱：照着做，菜就不会做砸。

## 怎样使用这本书

> **💡 生活比喻**
> 把这本书想成转学以后的课程表。第一部分，是新旧两所学校都开的课，带着旧学校学过的东西来，很快就能上手；第二部分，是新学校才有的课，要学一些全新的想法；第三部分，是进阶课，再加上“怎样把旧学校的笔记搬过来用”。
>
> 对应到这本书：旧学校是 Python，新学校是 Rust；“把笔记搬过来”就是迁移——把原来用 Python 写的程序，改用 Rust 来写。

**自学形式**：先通读第一部分（第 1–6 章）——这几章和你已经知道的 Python 概念对得很近。第二部分（第 7–12 章）介绍 Rust 特有的想法，比如所有权和 trait。第三部分（第 13–16 章）讲进阶主题和迁移。

**学习节奏建议：**

“建议用时”是学完这几章大概要花的时间；“检查点”是说：学完这几章，你能做到这件事，就算过关。

| 章节 | 主题 | 建议用时 | 检查点 |
|------|------|----------|--------|
| 第 1–4 章 | 安装配置、类型、控制流 | 1 天 | 你能用 Rust 写出一个命令行的温度换算程序 |
| 第 5–6 章 | 数据结构、枚举、模式匹配 | 1–2 天 | 你能定义一个带数据的枚举，并用 `match` 把它的每一种情况都处理到，一种不漏 |
| 第 7 章 | 所有权和借用 | 1–2 天 | 你能解释 *为什么* `let s2 = s1` 会让 `s1` 作废 |
| 第 8–9 章 | 模块、错误处理 | 1 天 | 你能建一个分成多个文件的项目，并用 `?` 把错误一层层往上报 |
| 第 10–12 章 | trait、泛型、闭包、迭代器 | 1–2 天 | 你能把列表推导式改写成迭代器链 |
| 第 13 章 | 并发 | 1 天 | 你能用 `Arc<Mutex<T>>` 写出一个线程安全的计数器 |
| 第 14 章 | 不安全的 Rust、PyO3、测试 | 1 天 | 你能通过 PyO3，在 Python 里调用一个 Rust 函数 |
| 第 15–16 章 | 迁移、最佳实践 | 按自己的节奏 | 参考资料——写真正的代码时随时查阅 |
| 第 17 章 | 综合大项目 | 2–3 天 | 做出一个完整的命令行应用，把所有东西都串起来 |

> **📖 名词解释**（这张表里生词多，不用怕，每一章都会细讲）
> - **CLI（命令行界面，command-line interface）**：不靠鼠标点窗口，而是在一个文字窗口里敲命令、看文字结果。温度换算程序，就是输入一个温度，帮你换成另一种单位（比如摄氏度换成华氏度）的程序。
> - **控制流（control flow）**：程序按什么顺序往下走——哪一步要做、哪一步跳过、哪一步重复做。
> - **数据结构（data structure）和集合（collection）**：数据结构是把好几个数据组织在一起存放的办法；集合是能一次装很多个东西的容器，比如列表。
> - **枚举（enum）和模式匹配（pattern matching）**：枚举是“多选一”的盒子，只能是其中一种情况，每种情况里还能装着数据。模式匹配是拿一个值去和几种“样子”逐个对照，对上哪一种，就按哪一种处理；`match` 是 Rust 里做这件事的写法。
> - **所有权（ownership）和借用（borrowing）**：每个值都有唯一的主人；主人把它交出去（move）以后，自己就不能再用了。借用是向主人借来用一用：很多人可以同时只读借，但同一时刻只能有一个人可写借。
> - **模块（module）**：把代码分门别类装起来的一格一格“抽屉”。一个项目可以拆成好几个文件，每个文件里的代码按模块归好类。
> - **错误处理（error handling）和 `?`**：程序出了错以后怎么办的规矩。`?` 操作符的意思是：出错就把错误交回上一级，没出错就往下走。像这样一层层往上报，就叫**传递**（propagate）错误。
> - **trait**：一张“能力清单”，规定“会做哪些事”。一个类型实现了某个 trait，就说明它会做清单上的事。
> - **泛型（generic）**：带“空格”的代码模板，用的时候把具体类型填进去。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。
> - **迭代器（iterator）和迭代器链（iterator chain）**：迭代器是一条传送带，每次吐出一个元素，直到没有为止。把几个迭代器首尾相接，像流水线上一道接一道的工序，数据从头走到尾、每道工序加工一次，这就是迭代器链。
> - **列表推导式（list comprehension）**：Python 里用一行“从一个列表造出另一个列表”的写法，比如从一串数字造出“每个都乘以 2”的新列表。
> - **并发（concurrency）和并行（parallelism）**：并发是一个工人在几件事之间来回切换，看起来像同时做；并行是几个工人真正同时干。**线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。**线程安全（thread safety）**：好几个工人同时干活，也不会把同一份数据弄乱。
> - **`Arc<Mutex<T>>`**：`Arc` 表示几个人共用一件东西，上面记着“现在有几人在用”，最后一个走的人负责关灯；`Mutex` 是一间一次只能进一个人的房间，进去拿钥匙（加锁），出来把钥匙还回去（解锁）。合起来就是：大家共用一样东西，但同一时刻只有一个人能进去动它。`T` 是一个“空格”，用的时候填进具体类型。
> - **不安全的 Rust（unsafe Rust）**：拆掉安全护栏的一小块地方：编译器不再替你把关，出了问题你自己负责。
> - **PyO3**：Rust 的一个库，专门用来让 Rust 和 Python 互相调用。
> - **迁移（migration）**：把原来用 Python 写的程序，改用 Rust 来写。
> - **最佳实践（best practices）**：大家试过以后公认的好做法，照着做能少踩坑。
> - **综合大项目（capstone project）**：课程最后的综合大项目，要把学过的东西合起来用。

**怎样做练习：**

- 各章都有动手做的练习，放在可以折叠展开的 `<details>` 框里，参考答案也在里面
- **一定先自己动手做练习，再展开看答案**。被借用检查器折腾，本来就是学习的一部分——编译器的报错信息就是你的老师
- 要是卡住了超过 15 分钟，就展开参考答案，把它看懂，然后合上，再从头做一遍
- [Rust Playground](https://play.rust-lang.org/)（Rust 在线练习场）让你不用在自己的电脑上安装，就能运行代码

> **📖 名词解释**
> - **`<details>` 折叠框**：网页上一块先收起来的内容，点一下才展开，再点一下又收回去。
> - **借用检查器（borrow checker）**：编译器里专门盯着“借东西的规矩”的那位检查员。你没守规矩，它就报错，并告诉你错在哪一行、为什么错。

**难度标记：**

- 🟢 **入门**——Python 里已有的概念，直接“翻译”过来就能懂
- 🟡 **中级**——需要先弄懂所有权或 trait
- 🔴 **高级**——生命周期、异步的内部机制，或者不安全的代码（unsafe）

> **📖 名词解释**
> - **生命周期（lifetime）**：给“借用关系能维持多久”做的标记，保证借来的东西还在用时不会被主人扔掉。
> - **异步（async）**：发起一件事之后不站在原地干等，等它有结果了再回来处理。“异步的内部机制”说的是：异步在程序底层到底是怎样实现的。

**卡住的时候：**

- 认真读编译器的报错信息——Rust 的报错格外有用
- 把相关的那一节再读一遍；像所有权（第 7 章）这样的概念，往往是读第二遍时才突然想通
- [Rust 标准库文档](https://doc.rust-lang.org/std/) 写得非常好——想查任何一个类型或方法，都可以去那里搜
- 想学更深入的异步写法，可以看配套的[《异步 Rust 培训》](../async-book/)（Async Rust Training）

> **📖 名词解释**
> - **标准库（standard library）**：Rust 自带的一大包常用工具（各种类型和函数），装 Rust 的时候就一起装好了。
> - **方法（method）**：某种数据“会做的动作”，比如对一个数字取绝对值。

---

## 目录

目录里有很多怪名字，不用怕——每一样都是那一章要细讲的内容，每一部分的后面都有名词解释。

### 第一部分——基础

#### 1. 引言：为什么要学 Rust 🟢
- [Python 开发者选 Rust 的理由](ch01-introduction-and-motivation.md#the-case-for-rust-for-python-developers)
- [Python 常见的几个痛点，Rust 是怎样解决的](ch01-introduction-and-motivation.md#common-python-pain-points-that-rust-addresses)
- [什么时候该选 Rust 而不是 Python](ch01-introduction-and-motivation.md#when-to-choose-rust-over-python)

#### 2. 上手入门 🟢
- [安装和配置](ch02-getting-started.md#installation-and-setup)
- [你的第一个 Rust 程序](ch02-getting-started.md#your-first-rust-program)
- [Cargo 与 pip/Poetry 对比](ch02-getting-started.md#cargo-vs-pippoetry)

#### 3. 内置类型和变量 🟢
- [变量和可变性](ch03-built-in-types-and-variables.md#variables-and-mutability)
- [基本类型对比](ch03-built-in-types-and-variables.md#primitive-types-comparison)
- [字符串类型：`String` 和 `&str`](ch03-built-in-types-and-variables.md#string-types-string-vs-str)

#### 4. 控制流 🟢
- [条件语句](ch04-control-flow.md#conditional-statements)
- [循环和迭代](ch04-control-flow.md#loops-and-iteration)
- [表达式代码块](ch04-control-flow.md#expression-blocks)
- [函数和类型签名](ch04-control-flow.md#functions-and-type-signatures)

#### 5. 数据结构和集合 🟢
- [元组、数组和切片](ch05-data-structures-and-collections.md#tuples-and-destructuring)
- [结构体和类的对比](ch05-data-structures-and-collections.md#structs-vs-classes)
- [`Vec` 对比 list，`HashMap` 对比 dict](ch05-data-structures-and-collections.md#vec-vs-list)

#### 6. 枚举和模式匹配 🟡
- [代数数据类型和联合类型的对比](ch06-enums-and-pattern-matching.md#algebraic-data-types-vs-union-types)
- [穷尽的模式匹配：一种情况都不漏](ch06-enums-and-pattern-matching.md#exhaustive-pattern-matching)
- [用 `Option` 保证 `None` 的安全](ch06-enums-and-pattern-matching.md#option-for-none-safety)

> **📖 名词解释**
> - **Cargo 与 pip / Poetry**：Cargo 是 Rust 的管家工具，帮你下载依赖、编译、跑测试；pip 和 Poetry 是 Python 那边干这类事的工具，帮你下载、安装别人写好的包。
> - **可变性（mutability）**：一个变量里装的东西，装进去以后还能不能改。
> - **基本类型（primitive types）**：Rust 自带的最基本的几种数据，比如整数、带小数点的数，以及只有“真”“假”两种值的布尔值。
> - **`String` 和 `&str`**：Rust 里两种装文字的类型。`String` 自己拥有一段文字，可以往里加、往外减；`&str` 是借来的一段文字，只能看，不能改。
> - **条件语句（conditional statement）**：满足条件才做某件事。
> - **循环和迭代**：循环是一遍一遍地重复做；迭代是一个一个地取出来处理。**表达式代码块（expression block）**：一段会“算出一个结果”的代码。
> - **函数和类型签名（type signature）**：函数是一段可以反复调用的代码；类型签名是函数开头写明的“收进来的参数是什么类型、交出去的结果是什么类型”。
> - **元组（tuple）、数组（array）和切片（slice）**：元组把几个值按顺序捆成一份；数组是一排长度固定的格子，装同一种东西；切片是“借来用”的一小段连续的数据。
> - **结构体（struct）和类（class）**：都是自己定义的、把几个相关的数据打包在一起的类型；struct 是 Rust 里的叫法，class 是 Python 里的叫法。
> - **`Vec`、`HashMap`、list、dict**：`Vec` 和 list 是 Rust 与 Python 各自的“列表”，按先后顺序装一串东西；`HashMap` 和 dict 是两边的“字典”，像查字典一样按一个键找出对应的值。
> - **代数数据类型（algebraic data type）**：程序设计里的一个术语，指这样的类型：一个值只能是几种情况中的一种，而且每种情况里可以带着不同的数据。Rust 的枚举就是它。
> - **联合类型（union type）**：Python 里“这个值可以是这几种类型当中的某一种”的标注。
> - **穷尽（exhaustive）**：所有情况都处理到了，一种也不漏。
> - **`Option` 和 `None`**：`None` 是 Python 里表示“没有”的值；`Option` 是 Rust 里的盒子，可能有也可能没有（`Some` / `None`）。有了它，“可能有、也可能没有”就写在了类型上，编译器会提醒你把“没有”的情况也处理好。

### 第二部分——核心概念

#### 7. 所有权和借用 🟡
- [理解所有权](ch07-ownership-and-borrowing.md#understanding-ownership)
- [移动语义和引用计数的对比](ch07-ownership-and-borrowing.md#move-semantics-vs-reference-counting)
- [借用和生命周期](ch07-ownership-and-borrowing.md#borrowing-and-lifetimes)
- [智能指针](ch07-ownership-and-borrowing.md#smart-pointers)

#### 8. crate 和模块 🟢
- [Rust 模块和 Python 包的对比](ch08-crates-and-modules.md#rust-modules-vs-python-packages)
- [crate 和 PyPI 包的对比](ch08-crates-and-modules.md#crates-vs-pypi-packages)

#### 9. 错误处理 🟡
- [异常和 `Result` 的对比](ch09-error-handling.md#exceptions-vs-result)
- [`?` 操作符](ch09-error-handling.md#the--operator)
- [用 thiserror 自定义错误类型](ch09-error-handling.md#custom-error-types-with-thiserror)

#### 10. trait 和泛型 🟡
- [trait 和鸭子类型的对比](ch10-traits-and-generics.md#traits-vs-duck-typing)
- [协议（PEP 544）和 trait 的对比](ch10-traits-and-generics.md#protocols-pep-544-vs-traits)
- [泛型约束](ch10-traits-and-generics.md#generic-constraints)

#### 11. From 和 Into trait 🟡
- [Rust 里的类型转换](ch11-from-and-into-traits.md#type-conversions-in-rust)
- [`From`、`Into`、`TryFrom`](ch11-from-and-into-traits.md#rust-frominto)
- [字符串转换的常见写法](ch11-from-and-into-traits.md#string-conversion-patterns)

#### 12. 闭包和迭代器 🟡
- [闭包和 lambda 的对比](ch12-closures-and-iterators.md#rust-closures-vs-python-lambdas)
- [迭代器和生成器的对比](ch12-closures-and-iterators.md#iterators-vs-generators)
- [宏：会写代码的代码](ch12-closures-and-iterators.md#why-macros-exist-in-rust)

> **📖 名词解释**
> - **移动语义（move semantics）**：所有权里“把值交出去”那一步——交出去以后，原来那份就不能再用。
> - **引用计数（reference counting）**：在数据上记着“现在有几人在用”，记到零（没人用了）才清理。Python 管理内存，用的主要就是这个办法。
> - **智能指针（smart pointer）**：带额外管理功能的收纳盒（比如自动清理、数有几人在用）。“指针”是记着“某样东西放在哪里”的一个地址。
> - **crate 和 PyPI**：crate 是一个“包”——一整个程序，或者一个库。PyPI 是 Python 的包仓库，大家把写好的 Python 包放在那儿，别人可以下载来用。
> - **异常（exception）和 `Result`**：异常是 Python 里“一出错就中断、把错误抛出来”的办法；`Result` 是 Rust 里“多选一”的盒子，装着一次操作的成功（`Ok`）或失败（`Err`）。
> - **`thiserror`**：一个帮助你自己定义错误类型的 crate。
> - **鸭子类型（duck typing）**：“走起来像鸭子、叫起来像鸭子，就当它是鸭子。”Python 不检查一个值是什么类型，只看它有没有你要用的那个方法。
> - **协议（Protocol）和 PEP 544**：Python 里一种正式写下来的“能力清单”，规定“必须有哪几个方法”。PEP 是 Python 的改进提案（Python Enhancement Proposal），544 号提案讲的就是协议。
> - **泛型约束（generic constraint）**：对“填进空格的类型”提的要求，也就是“填进来的类型，必须会做清单上的这些事”。
> - **类型转换（type conversion）**：把一个值从一种类型变成另一种类型。`From`、`Into`、`TryFrom` 是 Rust 里管这件事的三张能力清单：`From` 说“能从另一种类型变过来”，`Into` 说“能变成另一种类型”，`TryFrom` 说“试着变过来，有可能变不成功”。
> - **lambda**：Python 里用 `lambda` 这个词开头写出的一个小函数，通常只有一行。
> - **生成器（generator）**：Python 里“要用的时候才现造一个”的东西——数据不是一次全做出来，而是取一次、造一个。
> - **宏（macro）**：会写代码的代码，像印章：编译之前替你盖出一模一样的一段代码。

### 第三部分——进阶主题与迁移

#### 13. 并发 🔴
- [没有 GIL：真正的并行](ch13-concurrency.md#no-gil-true-parallelism)
- [线程安全：由类型系统来保证](ch13-concurrency.md#thread-safety-type-system-guarantees)
- [async/await 的对比](ch13-concurrency.md#asyncawait-comparison)

#### 14. 不安全的 Rust、FFI 和测试 🔴
- [什么时候用 unsafe、为什么要用](ch14-unsafe-rust-and-ffi.md#when-and-why-to-use-unsafe)
- [PyO3：给 Python 写的 Rust 扩展](ch14-unsafe-rust-and-ffi.md#pyo3-rust-extensions-for-python)
- [单元测试和 pytest 的对比](ch14-unsafe-rust-and-ffi.md#unit-tests-vs-pytest)

#### 15. 迁移模式 🟡
- [Python 的常见写法，在 Rust 里怎么写](ch15-migration-patterns.md#common-python-patterns-in-rust)
- [Python 开发者必用的 crate](ch08-crates-and-modules.md#essential-crates-for-python-developers)
- [逐步采用 Rust 的策略](ch15-migration-patterns.md#incremental-adoption-strategy)

#### 16. 最佳实践 🟡
- [写给 Python 开发者的地道 Rust 写法](ch16-best-practices.md#idiomatic-rust-for-python-developers)
- [常见的坑和解决办法](ch16-best-practices.md#common-pitfalls-and-solutions)
- [Python→Rust 对照表（罗塞塔石碑）](ch16-best-practices.md#python--rust-rosetta-stone)
- [学习路线和资源](ch16-best-practices.md#learning-path-and-resources)

> **📖 名词解释**
> - **GIL（全局解释器锁，Global Interpreter Lock）**：标准版 Python（叫 CPython）里的一把大锁：同一个时刻，只允许一个线程在执行 Python 代码。Rust 没有这把锁，所以能做到真正的**并行**：几个工人真正同时干。
> - **类型系统（type system）**：关于类型的一整套规矩，加上替你检查这些规矩的机制。“由类型系统来保证线程安全”是说：规矩写在类型里，编译器替你把关。
> - **async/await**：写异步程序的两个固定写法，意思是“这是异步的”和“在这儿等结果”；Python 和 Rust 里都有。
> - **FFI（外部函数接口，Foreign Function Interface）**：让 Rust 代码调用别的语言（通常是 C 语言）写好的函数的“接口”。
> - **Rust 扩展（extension）**：用 Rust 写出来、专门给 Python 用的一块功能。
> - **单元测试（unit test）和 pytest**：单元测试是你事先写好的几段检查代码，针对指定的例子跑一遍，看结果对不对；pytest 是 Python 里很常用的、帮你写测试和跑测试的工具。
> - **逐步采用（incremental adoption）**：不用一口气把整个项目改完，而是一小块一小块地把 Rust 加进已有的项目。
> - **地道的 Rust（idiomatic Rust）**：Rust 老手们习惯的、最能发挥 Rust 长处的写法。
> - **坑（pitfall）**：容易做错、出了问题又不好查的地方。
> - **罗塞塔石碑（Rosetta Stone）**：一块刻着同一段文字三种写法的石碑，学者靠它破译了古埃及的象形文字。这里是“对照表”的意思：把 Python 和 Rust 的写法并排列出来，同一件事两边各怎么写，方便对照。

---

### 第四部分——综合大项目

#### 17. 综合大项目：命令行待办事项管理器 🔴
- [项目介绍：`rustdo`](ch17-capstone-project.md#the-project-rustdo)
- [数据模型、存储、命令、业务逻辑](ch17-capstone-project.md#step-1-define-the-data-model-ch-3-6-10-11)
- [测试和进阶目标](ch17-capstone-project.md#step-7-tests-ch-14)

> **📖 名词解释**
> - **待办事项管理器（task manager）**：一个记“要做哪些事”的小工具，也就是待办清单。
> - **`rustdo`**：这个要做的程序的名字。
> - **数据模型（data model）**：数据分成哪几类、每一类有哪些项目，先设计好。
> - **存储**：数据放在哪里、怎样保存下来。
> - **命令**：使用者在命令行里敲进去的指令，比如“添加一项任务”。
> - **业务逻辑（business logic）**：程序里真正干活的规则，比如“做完的事要标成已完成”。
> - **进阶目标（stretch goals）**：基本要求之外，有余力再做的加分任务。

***
