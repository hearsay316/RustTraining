# 写给 C# 程序员的 Rust：完整培训指南

这是一份全面的指南，写给有 C# 经验、想学 Rust 的开发者。它从基本语法一直讲到进阶的各种写法，重点讲两件事：学 Rust 的时候，思路要怎样转变；两门语言在实际使用上，有哪些不同。

先打个比方。

> **💡 生活比喻**
> 把程序里的数据想成教室里的文具。
>
> 用 C# 写程序，教室里有一位清洁员，叫垃圾回收器（garbage collector）。文具谁用完了、该收走了，不用你自己操心，清洁员隔一阵子就会来收拾没人用的东西。
>
> 用 Rust 写程序，没有这位清洁员，换来的是另一套规矩：每样文具都登记了唯一的主人；主人把它送人以后，自己就不能再用；别人想用，得向主人借，还要守借东西的规矩。而且门口坐着一位检查员，在你动手之前，先把借还记录核对一遍，发现不对就当场指出。
>
> 对应到程序里：文具是程序里的数据。“每样东西只有一个主人”叫**所有权**（ownership）；“守着规矩借来用”叫**借用**（borrowing）；动手之前核对记录的检查员是编译器，它核对的时候程序还没跑，这一步叫编译期。这本书后面讲“所有权和借用”“内存管理”，说的都是这套规矩。

## 课程概览

下面是这门课的内容一览：

- **为什么要用 Rust**——Rust 对 C# 开发者为什么重要：性能、安全和正确性
- **上手入门**——安装、工具，还有你的第一个程序
- **基本积木**——类型、变量、控制流
- **数据结构**——数组、元组、结构体、集合
- **模式匹配和枚举**——代数数据类型和穷尽匹配
- **所有权和借用**——Rust 的内存管理模型
- **模块和 crate**——代码怎样组织，以及依赖
- **错误处理**——用 `Result` 传递错误
- **trait 和泛型**——Rust 的类型系统
- **闭包和迭代器**——函数式编程的写法
- **并发**——有类型系统作保证的“无畏并发”，以及 async/await 深入剖析
- **不安全的 Rust 和 FFI**——什么时候、用什么办法越出安全 Rust 的范围
- **迁移写法**——真实项目里把 C# 改成 Rust 的常见做法，以及一步一步逐渐采用 Rust
- **最佳实践**——写给 C# 开发者的地道 Rust

> **📖 名词解释**（生词很多，不用怕，每个词后面的章节都会细讲）
> - **C#**：读作 “C sharp”。微软公司设计的一门编程语言，常用来写 Windows 软件、网站后台和 Unity 游戏。
> - **Rust**：一门比较新的编程语言。它最大的特点是：很多在别的语言里要等程序跑起来才暴露的错误，它在程序运行之前就替你查出来。
> - **编译器（compiler）和编译期（compile time）**：编译器是把你写的代码翻译成电脑能执行的程序的程序。它检查代码的时候，程序还没跑，这一步叫编译期，好比“做饭前看菜谱”。程序真正跑起来的时候叫运行时（runtime），好比“真正开火炒菜”。
> - **性能（performance）、安全（safety）和正确性（correctness）**：性能是程序跑得快不快、省不省资源；安全是程序不会闯祸，比如不会去动不该动的内存；正确性是程序算出来的结果和你想要的一致。
> - **语法（syntax）**：一门语言里“代码该怎样写”的规矩。
> - **写法（pattern）**：前人反复试过、证明好用的固定写法，就像菜谱：照着做，菜就不会做砸。英文原文叫 pattern，也译作“模式”。
> - **工具（tooling）**：帮你写程序的一批程序，比如帮你编译、帮你找错的工具。
> - **类型（type）**：给每个值贴的“种类标签”，说明它是什么、能怎么用。
> - **变量（variable）**：一个贴着名字的盒子，里面装着数据，以后可以按名字找到它。
> - **控制流（control flow）**：程序按什么顺序往下走——哪一步要做、哪一步跳过、哪一步重复做。
> - **数据结构（data structure）**：把好几个数据组织在一起存放的办法。
> - **数组（array）**：一排长度固定的格子，装同一种东西。
> - **元组（tuple）**：把几个值按顺序捆成一份，每个位置的类型可以不同。
> - **结构体（struct）**：自己定义的一种类型，把几个相关的数据打包在一起。
> - **集合（collection）**：能一次装很多个东西的容器，比如列表。
> - **模式匹配（pattern matching）**：拿一个值去和几种“样子”逐个对照，对上哪一种，就按哪一种处理。
> - **枚举（enum）**：“多选一”的盒子：一个值只能是其中一种情况，每种情况里还能装着数据。
> - **代数数据类型（algebraic data type）**：名字听起来很数学，其实是两类的统称：“几种情况里选一种”（枚举）和“几样东西合在一起”（结构体、元组）。
> - **穷尽匹配（exhaustive matching）**：把所有可能的情况一个不漏地都处理到。少了哪一种，编译器都会报错。
> - **内存管理（memory management）**：程序的数据放在内存里的什么地方、什么时候清理、由谁负责。内存是电脑里临时存放数据的地方，程序正在用的数据都放在这里。
> - **模块（module）**：把代码分门别类装起来的一格一格“抽屉”。
> - **crate**：一个“包”——一整个程序，或者一个库（别人写好、你可以拿来用的代码）。
> - **依赖（dependency）**：你的程序要用到别的包，那些包就是你的依赖。
> - **错误处理（error handling）**：程序出了错以后怎么办的规矩。
> - **`Result` 和传递错误（propagate）**：`Result` 是一个盒子，装着一次操作的成功（`Ok`）或失败（`Err`）。出了错不在这里处理，而是把错误交回给上一级，由上一级决定怎么办，这就叫传递错误。
> - **trait**：一张“能力清单”，规定“会做哪些事”。一个类型实现了某个 trait，就说明它会做清单上的事。
> - **泛型（generic）**：带“空格”的代码模板，用的时候把具体类型填进去。
> - **类型系统（type system）**：关于类型的一整套规矩，加上替你检查这些规矩的机制。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。
> - **迭代器（iterator）**：一条传送带，每次吐出一个元素，直到没有为止。
> - **函数式编程（functional programming）**：一种写程序的思路：多用函数，尤其是可以存起来、传来传去的小函数（闭包）和迭代器，少靠来回修改变量。
> - **并发（concurrency）**：一个工人在几件事之间来回切换，看起来像同时做。它和并行（parallelism）不一样：并行是几个工人真正同时干。
> - **无畏并发（fearless concurrency）**：Rust 的一个有名说法。意思是写并发的代码不用害怕，因为有类型系统替你把关——这正是上面那一条说的“有类型系统作保证”。
> - **异步（async）和 async/await**：发起一件事之后不站在原地干等，等它有结果了再回来处理。`async` 和 `await` 是写这种代码时用到的两个关键字。
> - **深入剖析（deep dive）**：钻进去，把内部的原理讲透。
> - **不安全的 Rust（unsafe Rust）**：拆掉安全护栏的一小块地方：编译器不再替你把关，出了问题你自己负责。
> - **FFI（外部函数接口，Foreign Function Interface）**：让 Rust 代码调用别的语言（通常是 C 语言）写好的函数的“接口”。
> - **迁移（migration）**：把原来用 C# 写的程序，或者其中一部分，改用 Rust 来写。
> - **逐渐采用（incremental adoption）**：不一口气把整个程序都改写，而是一小块一小块地换成 Rust。
> - **最佳实践（best practices）**：大家总结出来的、公认比较好的做法。
> - **地道的（idiomatic）**：写得像老手写的，充分发挥这门语言自己的长处，而不是把别的语言的写法硬搬过来。

---

# 自学指南

这份材料既可以由讲师带着上课学，也可以自学。如果你是自己一个人学，下面这些办法能帮你把它学到手。

**学习节奏建议：**

先打个比方。

> **💡 生活比喻**
> 把下面这张表想成一张闯关攻略。每一行是一关：这一关练什么、大概练几天，最后一格是“通关条件”。通关了，再打下一关；没通关，就把这几章回头再学一遍。
>
> 对应到这张表：“建议用时”是大概要练多久；“检查点”（checkpoint）就是“通关条件”——学完这几章，你能做到这件事，就算过关。

| 章节 | 主题 | 建议用时 | 检查点 |
|------|------|----------|--------|
| 第 1–4 章 | 环境搭建、类型、控制流 | 1 天 | 你能用 Rust 写出一个命令行的温度换算程序 |
| 第 5–6 章 | 数据结构、枚举、模式匹配 | 1–2 天 | 你能定义一个带数据的枚举，并用 `match` 把它的每一种情况都处理到 |
| 第 7 章 | 所有权和借用 | 1–2 天 | 你能解释 *为什么* `let s2 = s1` 会让 `s1` 作废 |
| 第 8–9 章 | 模块、错误处理 | 1 天 | 你能建一个多文件的项目，并用 `?` 把错误一层层往上报 |
| 第 10–12 章 | trait、泛型、闭包、迭代器 | 1–2 天 | 你能把一条 LINQ 链改写成 Rust 迭代器 |
| 第 13 章 | 并发和异步 | 1 天 | 你能用 `Arc<Mutex<T>>` 写出一个线程安全的计数器 |
| 第 14 章 | 不安全的 Rust、FFI、测试 | 1 天 | 你能通过 P/Invoke，在 C# 里调用一个 Rust 函数 |
| 第 15–16 章 | 迁移、最佳实践、工具 | 按自己的节奏 | 参考资料——写真正的代码时随时查阅 |
| 第 17 章 | 毕业大项目 | 1–2 天 | 你做出了一个能用的命令行工具，它会去获取天气数据 |

> **📖 名词解释**（这张表里生词多，不用怕，每一章都会细讲）
> - **命令行（CLI，command-line interface）**：不靠鼠标点窗口，而是在一个文字窗口里敲命令、看文字结果。温度换算程序，就是输入一个温度，帮你换成另一种单位（比如摄氏度换成华氏度）的程序。
> - **`match` 和带数据的枚举**：`match` 是做模式匹配的写法：把几种情况一个一个列出来，对上哪一种就执行哪一种。“带数据的枚举”，是每种情况里还装着东西的枚举。
> - **所有权（ownership）**：每个值都有唯一的主人；主人把它交出去（move，移动）以后，自己就不能再用了。`let s2 = s1` 的意思是“做一个新变量 `s2`，把 `s1` 手里的东西交给它”。东西交出去了，`s1` 就作废了。（有一个例外：整数这类很简单的值，交出去的其实是一份复制品，原来的还能用。第 7 章会讲。）
> - **`?`**：写在一个可能出错的操作后面，意思是“出错就把错误交回上一级，没出错就往下走”。这样一层层往上报，就是前面说过的传递错误。
> - **LINQ 链（LINQ chain）**：LINQ 是 C# 自带的一套功能，专门用来对一串数据做筛选、排序、变换。把好几步用点号串成一长条，就叫 LINQ 链。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。
> - **线程安全（thread safety）**：好几个工人同时干活，也不会把同一份数据弄乱。
> - **`Arc<Mutex<T>>`**：`Arc` 表示几个人共用一件东西，上面记着“现在有几人在用”，最后一个走的人负责关灯；`Mutex` 是一间一次只能进一个人的房间，进去拿钥匙（加锁），出来把钥匙还回去（解锁）。合起来就是：大家共用一样东西，但同一时刻只有一个人能进去动它。`T` 是一个“空格”，用的时候填进具体类型。
> - **计数器（counter）**：一个专门用来数数的东西，每来一件事就加 1。
> - **P/Invoke**：读作 “P invoke”。.NET 提供的一种办法，让 C# 代码能调用按 C 语言风格写好的函数。Rust 的函数可以按这种风格提供出来，所以 C# 能用这个办法调用它。
> - **毕业大项目（capstone project）**：放在课程最后、要把学过的东西合起来用的大项目。capstone 这个词的本义，是墙砌到顶时压在最上面的那块石头。

**怎样做练习：**

先打个比方。

> **💡 生活比喻**
> 做练习就像学游泳。看别人游一百遍，自己不下水，永远学不会。呛几口水、乱扑腾几下，本来就是学游泳的一部分。
>
> 对应到这里：“先自己动手做练习”就是“先下水”；“跟借用检查器较劲是学习的一部分”就是“呛水也是学习的一部分”。编译器的报错，就是教练在旁边喊：“动作哪里不对！”

- 各章都有动手做的练习，放在可以折叠的 `<details>` 框里，框里还带着参考答案
- **一定先自己动手做练习，再展开看答案。** 跟借用检查器较劲，本来就是学习的一部分——编译器的报错信息就是你的老师
- 要是卡住了超过 15 分钟，就展开参考答案，把它看懂，然后合上，再从头做一遍
- [Rust Playground](https://play.rust-lang.org/)（Rust 在线练习场）让你不用在自己的电脑上安装，就能运行代码

> **📖 名词解释**
> - **`<details>` 折叠框**：书页上一个可以折起来的框。平时只露出题目，点一下才展开，里面是内容。
> - **参考答案（solution）**：练习后面附的示范解法。
> - **借用检查器（borrow checker）**：编译器里专门盯着“借东西的规矩”的那位检查员。你没守规矩，它就报错，并告诉你错在哪一行、为什么错。

**难度标记：**

- 🟢 **入门（Beginner）**——C# 里的概念可以直接翻译过来
- 🟡 **中级（Intermediate）**——需要先弄懂所有权或 trait
- 🔴 **高级（Advanced）**——生命周期、异步的内部原理，或者不安全的代码

> **📖 名词解释**
> - **难度标记**：书里用三种颜色的圆点标出难度：🟢 入门，🟡 中级，🔴 高级。目录的章标题上和每章开头的方框里都有它。
> - **生命周期（lifetime）**：给“借用关系能维持多久”做的标记，保证借来的东西还在用时不会被主人扔掉。

**卡住的时候：**

- 认真读编译器的报错信息——Rust 的报错格外有用
- 把相关的那一节再读一遍；像所有权（第 7 章）这样的概念，往往是读第二遍时才突然想通
- [Rust 标准库文档](https://doc.rust-lang.org/std/) 写得非常好——想查任何一个类型或方法，都可以去那里搜
- 想学到更深的异步写法，可以看配套的[《异步 Rust 培训》](../async-book/)（Async Rust Training）

> **📖 名词解释**
> - **标准库（standard library）和标准库文档**：标准库是 Rust 自带的一大包常用工具（各种类型和函数），装 Rust 的时候就一起装好了。标准库文档就是讲每个类型、每个方法怎么用的说明书，可以当字典查。
> - **方法（method）**：某种数据“会做的动作”，比如对一个数字取绝对值。

---

# 目录

目录里有很多怪名字，不用怕——每一条都是那一章要细讲的内容。生词集中解释在各段清单后面的名词解释框里。

## 第一部分——基础

### 1. 引言和动机 🟢

- [为什么要用 Rust：写给 C# 开发者](ch01-introduction-and-motivation.md#the-case-for-rust-for-c-developers)
- [C# 里那些让人头疼、而 Rust 能解决的问题](ch01-introduction-and-motivation.md#common-c-pain-points-that-rust-addresses)
- [什么时候该选 Rust 而不是 C#](ch01-introduction-and-motivation.md#when-to-choose-rust-over-c)
- [语言设计思路对比](ch01-introduction-and-motivation.md#language-philosophy-comparison)
- [速查表：Rust 与 C# 对比](ch01-introduction-and-motivation.md#quick-reference-rust-vs-c)

### 2. 上手入门 🟢

- [安装和配置](ch02-getting-started.md#installation-and-setup)
- [你的第一个 Rust 程序](ch02-getting-started.md#your-first-rust-program)
- [`Cargo` 与 NuGet/MSBuild 对比](ch02-getting-started.md#cargo-vs-nugetmsbuild)
- [读取输入和命令行参数](ch02-getting-started.md#reading-input-and-cli-arguments)
- [Rust 必备关键字 *（可选的参考资料——需要时再查）*](ch02-1-essential-keywords-reference.md#essential-rust-keywords-for-c-developers)

### 3. 内置类型和变量 🟢

- [变量和可变性](ch03-built-in-types-and-variables.md#variables-and-mutability)
- [基本类型对比](ch03-built-in-types-and-variables.md#primitive-types)
- [字符串类型：`String` 和 `&str`](ch03-built-in-types-and-variables.md#string-types-string-vs-str)
- [打印和字符串格式化](ch03-built-in-types-and-variables.md#printing-and-string-formatting)
- [类型转换](ch03-built-in-types-and-variables.md#type-casting-and-conversions)
- [真正的不可变，和 `record` 的“假象”](ch03-1-true-immutability-vs-record-illusions.md#true-immutability-vs-record-illusions)

### 4. 控制流 🟢

- [函数和方法](ch04-control-flow.md#functions-vs-methods)
- [表达式和语句（很重要！）](ch04-control-flow.md#expression-vs-statement-important)
- [条件语句](ch04-control-flow.md#conditional-statements)
- [循环和迭代](ch04-control-flow.md#loops)

> **📖 名词解释**
> - **痛点（pain point）**：用的时候让人头疼、着急的地方。
> - **哲学（philosophy）**：这里指一门语言的设计思路——设计它的人最看重什么、做了哪些取舍。“语言设计思路对比”就是对比两门语言各自为什么设计成这样。
> - **速查表（quick reference）**：把要点缩成一张表，忘了就翻出来看一眼。
> - **关键字（keyword）**：编程语言留给自己用的特殊单词，比如 `if`、`while`、`for`。它们有固定的含义，你不能拿它们当变量名。
> - **命令行参数（CLI argument）**：命令行的意思见前面的解释；命令行参数，是你运行程序时跟在命令后面一起敲进去的内容，程序会读取它们。
> - **内置类型（built-in type）和基本类型（primitive type）**：都是指语言自带的、最简单的几种类型，比如整数、带小数点的数，以及只有“真”“假”两种值的布尔值。
> - **可变性（mutability）**：一个变量里装的东西，装进去以后还能不能改。
> - **`String` 和 `&str`**：Rust 里两种装文字的类型。`String` 自己拥有一段文字，可以往里加、往外减；`&str` 是借来的一段文字，只能看，不能改。
> - **打印（print）和字符串格式化（string formatting）**：打印是把文字显示到屏幕上；格式化是在文字里留空位，把数字等内容填进去，比如“温度是 25 度”。
> - **类型转换（type casting）**：把一个值从一种类型变成另一种类型，比如把整数变成小数。
> - **不可变（immutability）和 `record`**：不可变，是指一个东西建好以后就不许再改。`record`（记录类型）是 C# 里一种主要用来装数据的类型。它看起来“建好以后就不能改”，但它里面装的列表之类的东西其实还能被改动——所以这一节说那只是“假象”。
> - **函数（function）和方法（method）**：函数是写好名字的一段代码，要用的时候喊它的名字，它就从头到尾跑一遍。方法是挂在某种数据“身上”的函数，调用时用点号连在它后面。
> - **表达式（expression）和语句（statement）**：表达式是会“算出一个结果”的代码，比如 `1 + 2`；语句是只做一件事、不交出结果的代码。两门语言在这上面的差别很重要，所以标题里特意加了个感叹号。
> - **条件语句（conditional statement）**：满足条件才做某件事的代码，比如“如果下雨，就带伞”。
> - **循环（loop）和迭代（iteration）**：循环是一遍一遍地重复做同一段代码；迭代是把一串东西一个一个拿出来，每次处理一个。

### 5. 数据结构和集合 🟢

- [元组和解构](ch05-data-structures-and-collections.md#tuples-and-destructuring)
- [数组和切片](ch05-data-structures-and-collections.md#arrays-and-slices)
- [结构体和类](ch05-data-structures-and-collections.md#structs-vs-classes)
- [构造函数的写法](ch05-1-constructor-patterns.md#constructor-patterns)
- [`Vec<T>` 和 `List<T>` 对比](ch05-2-collections-vec-hashmap-and-iterators.md#vect-vs-listt)
- [`HashMap` 和 `Dictionary` 对比](ch05-2-collections-vec-hashmap-and-iterators.md#hashmap-vs-dictionary)

### 6. 枚举和模式匹配 🟡

- [代数数据类型和 C# 的联合类型](ch06-enums-and-pattern-matching.md#algebraic-data-types-vs-c-unions)
- [穷尽式模式匹配](ch06-1-exhaustive-matching-and-null-safety.md#exhaustive-pattern-matching-compiler-guarantees-vs-runtime-errors)
- [用 `Option<T>` 保证空值安全](ch06-1-exhaustive-matching-and-null-safety.md#null-safety-nullablet-vs-optiont)
- [匹配守卫和进阶的模式](ch06-enums-and-pattern-matching.md#guards-and-advanced-patterns)

### 7. 所有权和借用 🟡

- [理解所有权](ch07-ownership-and-borrowing.md#understanding-ownership)
- [移动语义和引用语义](ch07-ownership-and-borrowing.md#move-semantics)
- [借用和引用](ch07-ownership-and-borrowing.md#borrowing-basics)
- [内存安全深入剖析](ch07-1-memory-safety-deep-dive.md#references-vs-pointers)
- [生命周期深入剖析](ch07-2-lifetimes-deep-dive.md#lifetimes-telling-the-compiler-how-long-references-live) 🔴
- [智能指针、`Drop` 和 `Deref`](ch07-3-smart-pointers-beyond-single-ownership.md#smart-pointers-when-single-ownership-isnt-enough) 🔴

> **📖 名词解释**
> - **解构（destructuring）**：把捆在一起的东西拆开，分别给每个部分起名字。
> - **切片（slice）**：向主人借来用的一小段连续的数据，比如一排数字里的第 3 个到第 5 个。
> - **类（class）**：C# 里自定义类型的主要办法，可以把数据和函数装在一起。Rust 的结构体只负责装数据，函数另外挂在它“身上”。
> - **构造函数（constructor）**：创建一个值的时候，专门负责“把它搭出来”的函数。
> - **`Vec<T>`、`List<T>`、`HashMap` 和 `Dictionary`**：前两个是两门语言里的“列表”，按先后顺序装一串东西，可以变长；后两个是两门语言里的“字典”，像查字典一样，按一个键找出对应的值。`T` 是一个“空格”，表示“装的是哪一种类型”，用的时候填进具体类型。
> - **联合类型（discriminated union）**：“几种情况里选一种”的类型。C# 对它的支持很有限，常用“一个父类加几个子类”的办法来模拟。
> - **空值（null）和空值安全（null safety）**：空值表示“这里什么都没有”。C# 里很多变量都可以是 `null`，用的时候忘了检查，程序跑到一半才出错。Rust 的办法是 `Option<T>`：把“可能有，也可能没有”做成一个枚举，两种情况都必须处理，漏了编译器会报错。
> - **匹配守卫（match guard）**：在 `match` 的某个分支后面再加一个条件，条件成立才走这个分支。
> - **移动语义（move semantics）和引用语义（reference semantics）**：移动是“把值本身交出去”，交出去以后原来那份就不能再用；引用是“交出去的只是一张指路条”，大家照着指路条用的还是同一份东西。C# 里的类对象用的就是引用语义。
> - **内存安全（memory safety）**：程序不会乱动不该动的内存，比如不会去用已经被清理掉的数据，也不会越界读写。
> - **智能指针（smart pointer）**：带额外管理功能的收纳盒（比如自动清理、数有几人在用）。指针是记着“某样东西放在哪里”的一个地址。
> - **`Drop` 和 `Deref`**：两张能力清单。会 `Drop` 的类型在被清理之前，会先做一件收尾的事，比如把打开的文件关掉；会 `Deref` 的智能指针，可以让你直接用到它里面装的东西，不用每次都自己拆盒。

### 8. crate 和模块 🟢

- [Rust 的模块和 C# 的命名空间](ch08-crates-and-modules.md#rust-modules-vs-c-namespaces)
- [crate 和 .NET 程序集](ch08-crates-and-modules.md#crates-vs-net-assemblies)
- [包管理：`Cargo` 和 NuGet](ch08-1-package-management-cargo-vs-nuget.md#package-management-cargo-vs-nuget)

### 9. 错误处理 🟡

- [异常和 `Result<T, E>`](ch09-error-handling.md#exceptions-vs-resultt-e)
- [`?` 运算符](ch09-error-handling.md#the--operator-propagating-errors-concisely)
- [自定义错误类型](ch06-1-exhaustive-matching-and-null-safety.md#custom-error-types)
- [整个 crate 通用的错误类型和 `Result` 别名](ch09-1-crate-level-error-types-and-result-alias.md#crate-level-error-types-and-result-aliases)
- [从错误中恢复的写法](ch09-1-crate-level-error-types-and-result-alias.md#error-recovery-patterns)

> **📖 名词解释**
> - **命名空间（namespace）**：C# 里给代码分门别类的“文件夹”。名字一样的类放在不同的命名空间里，就不会搞混。
> - **程序集（assembly）**：.NET 里编译出来的一个文件，里面装着编译好的代码，是 .NET 程序打包和复用的单位。.NET 是运行 C# 程序的那套基础环境。
> - **包管理（package management）**：帮你下载、更新、管理依赖的工具。`Cargo` 是 Rust 的管家工具，帮你下载依赖、编译、跑测试；NuGet 是 .NET 世界的“包管家”；MSBuild 是微软的构建工具，负责把 C# 项目编译出来。
> - **异常（exception）**：C# 里出错时“抛出”的一个东西，程序可以在 `try/catch` 里接住它。Rust 不用异常来处理错误，出错时通常返回 `Result`。
> - **`Result<T, E>`**：表示“要么成功，带着结果 `T`；要么失败，带着错误 `E`”。`T` 和 `E` 是两个“空格”，用的时候填进具体类型。
> - **`Result` 别名（alias）**：给一个常用的类型另起一个短名字，以后只写短名字。
> - **从错误中恢复（error recovery）**：出了错以后不让程序垮掉，而是有办法接着往下走，比如“文件找不到，就先用默认内容”。

### 10. trait 和泛型 🟡

- [trait 和接口](ch10-traits-and-generics.md#traits---rusts-interfaces)
- [继承和组合](ch10-2-inheritance-vs-composition.md#inheritance-vs-composition)
- [泛型约束：`where` 和 trait 约束](ch10-1-generic-constraints.md#generic-constraints-where-vs-trait-bounds)
- [标准库里常用的 trait](ch10-traits-and-generics.md#common-standard-library-traits)

### 11. `From` 和 `Into` trait 🟡

- [Rust 里的类型转换](ch11-from-and-into-traits.md#type-conversions-in-rust)
- [给自己定义的类型实现 `From`](ch11-from-and-into-traits.md#rust-from-and-into)

### 12. 闭包和迭代器 🟡

- [Rust 的闭包](ch12-closures-and-iterators.md#rust-closures)
- [LINQ 和 Rust 迭代器](ch12-closures-and-iterators.md#linq-vs-rust-iterators)
- [宏入门](ch12-1-macros-primer.md#macros-code-that-writes-code)

> **📖 名词解释**
> - **接口（interface）**：C# 里规定“会做哪些事”的一张清单，和 Rust 的 trait 很像，但规矩不完全一样。
> - **继承（inheritance）和组合（composition）**：继承是先写一个“父类”，再让“子类”去继承它，子类自动拥有父类的功能。组合是不靠继承，把需要的功能当作“零件”装进自己的类型里。
> - **泛型约束（generic constraint）、trait 约束（trait bound）和 `where`**：约束是对“填进空格的类型”提的要求，也就是“填进来的类型，必须会做清单上的这些事”。直接写出来的叫 trait 约束；用 `where` 另起一行来写，是另一种写法。
> - **`From` 和 `Into`**：两张管“类型转换”的能力清单。`From` 说“能从另一种类型变过来”，`Into` 说“能变成另一种类型”。
> - **宏（macro）**：会写代码的代码，像印章：编译之前替你盖出一模一样的一段代码。Primer 是“入门读物”的意思。

---

## 第二部分——并发和系统级编程

### 13. 并发 🔴

- [线程安全：靠约定，还是靠类型系统保证](ch13-concurrency.md#thread-safety-convention-vs-type-system-guarantees)
- [async/await：C# 的 `Task` 和 Rust 的 Future](ch13-1-asyncawait-deep-dive.md#async-programming-c-task-vs-rust-future)
- [取消的几种写法](ch13-1-asyncawait-deep-dive.md#cancellation-cancellationtoken-vs-drop--select)
- [`Pin` 和 `tokio::spawn`](ch13-1-asyncawait-deep-dive.md#pin-why-rust-async-has-a-concept-c-doesnt)

### 14. 不安全的 Rust、FFI 和测试 🟡

- [什么时候、为什么要用不安全的代码](ch14-unsafe-rust-and-ffi.md#when-you-need-unsafe)
- [通过 FFI 和 C# 互相调用](ch14-unsafe-rust-and-ffi.md#interop-with-c-via-ffi)
- [Rust 和 C# 里的测试](ch14-1-testing.md#testing-in-rust-vs-c)
- [属性测试和模拟](ch14-1-testing.md#property-testing-proving-correctness-at-scale)

> **📖 名词解释**
> - **系统级编程（systems programming）**：和电脑底层打交道的编程。这一部分里的不安全代码和 FFI，就属于这一类。
> - **由类型系统保证（type-system guarantee）**：一条规矩如果写进了类型里，编译器就会替你检查，不守规矩就通不过编译。这就叫“由类型系统保证”，而不是靠大家自觉守约定（convention）。
> - **`Task` 和 Future**：都代表“一件将来才有结果的事”，好比一张取餐小票。不同的是，C# 的 `Task` 一创建就开始跑了；Rust 的 Future 要有人来催（轮询），它才往前走。
> - **取消（cancellation）**：一件异步的事做到一半，让它停下来。C# 用 `CancellationToken`（取消令牌）来通知它，Rust 有自己的几种做法。
> - **`Pin`**：把东西钉在原地，不许它搬家。
> - **`tokio::spawn`**：tokio 是 Rust 里一个很常用的异步运行时（runtime）库，运行时是负责安排、推动异步任务的一整套后台程序。`tokio::spawn` 的意思是“另外派一个人去，让这件异步的事自己往前跑”。
> - **互操作（interop）**：两种语言的代码互相调用。这一节讲怎样通过 FFI 让 C# 和 Rust 互相调用。
> - **属性测试（property testing）**：让工具自动生成大量随机输入去测试你的代码，验证“不管输入什么，某条规律都成立”。
> - **模拟（mocking）**：测试的时候，用一个假的、由你控制的对象代替真的（比如用假的数据库），这叫模拟。

---

## 第三部分——迁移和最佳实践

### 15. 迁移写法和案例研究 🟡

- [C# 的常见写法在 Rust 里怎么写](ch15-migration-patterns-and-case-studies.md#common-c-patterns-in-rust)
- [C# 开发者必备的 crate](ch15-1-essential-crates-for-c-developers.md#essential-crates-for-c-developers)
- [一步一步采用 Rust 的策略](ch15-2-incremental-adoption-strategy.md#incremental-adoption-strategy)

### 16. 最佳实践和参考资料 🟡

- [写给 C# 开发者的地道 Rust](ch16-best-practices.md#best-practices-for-c-developers)
- [性能对比：托管和原生](ch16-1-performance-comparison-and-migration.md#performance-comparison-managed-vs-native)
- [常见的坑和解决办法](ch16-2-learning-path-and-resources.md#common-pitfalls-for-c-developers)
- [学习路线和资源](ch16-2-learning-path-and-resources.md#learning-path-and-next-steps)
- [Rust 的工具生态](ch16-3-rust-tooling-ecosystem.md#essential-rust-tooling-for-c-developers)

---

## 毕业大项目

### 17. 毕业大项目 🟡

- [做一个命令行的天气工具](ch17-capstone-project.md#capstone-project-build-a-cli-weather-tool)——把结构体、trait、错误处理、异步、模块、serde 和测试合在一起，做出一个真正能用的应用程序

> **📖 名词解释**
> - **案例研究（case study）**：拿一个真实的例子，从头到尾拆开来讲。
> - **托管（managed）和原生（native）**：C# 编译出来的程序，通常交给 .NET 运行时照管着运行，这叫“托管”；Rust 编译出来的程序直接就是电脑芯片能执行的机器码，这叫“原生”。这一节比较两者在性能上的差别。
> - **常见的坑（pitfall）**：初学者容易踩进去出错的地方。
> - **学习路线（learning path）**：先学什么、后学什么的建议顺序。
> - **工具生态（tooling ecosystem）**：围绕一门语言的一整套工具，以及使用、维护这些工具的人群。
> - **serde**：Rust 里一个很常用的库，用来做序列化和反序列化——把数据打包成文字或字节，方便保存和运输；拆包还原。毕业大项目里的天气工具，就用它把网上取来的天气数据还原成程序里的数据。
