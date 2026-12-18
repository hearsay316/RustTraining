# 写给 C/C++ 程序员的 Rust 入门课

这门课的标题已经说明了它是写给谁的：会 C 或 C++、想学 Rust 的读者。先打个比方。

> **💡 生活比喻**
> 把程序里的数据想成教室里的文具。
>
> 用 C 和 C++ 写程序，就像一间靠大家自己记账的教室：谁把橡皮借走了、谁又把它弄丢了，全靠每个人自己记（C++ 也准备了几样记账工具，但用不用、记得对不对，还是看你自己）。记错了，没有人会提前拦住你。
>
> 用 Rust 写程序，每样文具都登记了唯一的主人。主人把它送人以后，自己就不能再用；别人想用，得向主人借，还要守借东西的规矩。而且有一位检查员，在你动手之前先把借还记录核对一遍，发现不对就当场指出。
>
> 对应到程序里：文具是程序里的数据；“每样东西只有一个主人”叫**所有权**（ownership）；“守着规矩借来用”叫**借用**（borrowing）；动手之前核对记录的检查员是编译器，它核对的时候程序还没跑，这一步叫编译期。

## 课程概览

下面是这门课的内容一览：

- 这门课要讲的内容
    - 为什么要用 Rust（从 C 和 C++ 两个角度来讲）
    - 本地安装（把 Rust 装到自己的电脑上）
    - 类型、函数、控制流、模式匹配
    - 模块、`Cargo`
    - trait、泛型
    - 集合、错误处理
    - 闭包、内存管理、生命周期、智能指针
    - 并发
    - 不安全的 Rust（unsafe Rust），包括外部函数接口（FFI）
    - `no_std`，以及写给固件团队的嵌入式 Rust 必备知识
    - 案例研究：把真实的 C++ 代码翻译成 Rust 的常见做法
- 这门课**不**讲 `async`（异步）Rust——Future、执行器（executor）、`Pin`、tokio，以及生产环境里的异步写法，请到配套的[《异步 Rust 培训》](../async-book/)（Async Rust Training）里看完整的讲解

> **📖 名词解释**（生词很多，不用怕，每个词后面的章节都会细讲）
> - **C 和 C++**：两门编程语言，出现得比 Rust 早。C++ 是在 C 的基础上发展出来的。它们常用来写系统软件，也就是操作系统这类离硬件很近的软件。
> - **Rust**：一门比较新的编程语言。它和 C、C++ 一样快，但多了一位“检查员”：程序还没运行，就先替你查出很多错误。
> - **编译器（compiler）和编译期（compile time）**：编译器是把你写的代码翻译成电脑能执行的程序的程序。它检查代码的时候，程序还没跑，这一步叫编译期，好比“做饭前看菜谱”。程序真正跑起来的时候叫运行时（runtime），好比“真正开火炒菜”。
> - **类型（type）**：给每个值贴的“种类标签”，说明它是什么、能怎么用。
> - **函数（function）**：写好名字的一段代码。要用的时候喊它的名字，它就从头到尾跑一遍。
> - **控制流（control flow）**：程序按什么顺序往下走——哪一步要做、哪一步跳过、哪一步重复做。
> - **模式匹配（pattern matching）**：拿一个值去和几种“样子”逐个对照，对上哪一种，就按哪一种处理。
> - **模块（module）**：把代码分门别类装起来的一格一格“抽屉”。
> - **Cargo**：Rust 的管家工具，帮你下载依赖、编译、跑测试。
> - **trait**：一张“能力清单”，规定“会做哪些事”。一个类型实现了某个 trait，就说明它会做清单上的事。
> - **泛型（generic）**：带“空格”的代码模板，用的时候把具体类型填进去。
> - **集合（collection）**：能一次装很多个东西的容器，比如列表。
> - **错误处理（error handling）**：程序出了错以后怎么办的规矩。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。
> - **内存管理（memory management）**：程序的数据放在内存里的什么地方、什么时候清理、由谁负责。内存是电脑里临时存放数据的地方，程序正在用的数据都放在这里。
> - **生命周期（lifetime）**：给“借用关系能维持多久”做的标记，保证借来的东西还在用时不会被主人扔掉。
> - **智能指针（smart pointer）**：带额外管理功能的收纳盒（比如自动清理、数有几人在用）。指针是记着“某样东西放在哪里”的一个地址。
> - **并发（concurrency）**：一个工人在几件事之间来回切换，看起来像同时做。它和并行（parallelism）不一样：并行是几个工人真正同时干。
> - **不安全的 Rust（unsafe Rust）**：拆掉安全护栏的一小块地方：编译器不再替你把关，出了问题你自己负责。
> - **FFI（外部函数接口，Foreign Function Interface）**：让 Rust 代码调用别的语言（通常是 C 语言）写好的函数的“接口”。
> - **标准库（standard library）**：Rust 自带的一大包常用工具（各种类型和函数），装 Rust 的时候就一起装好了。
> - **`no_std`**：一种“不带标准库”的写法。有些小设备上用不了标准库，只能不用它。
> - **嵌入式（embedded）和固件（firmware）**：嵌入式程序是藏在各种设备里面、专门控制这台设备的程序，比如洗衣机、汽车里的控制芯片上跑的程序。固件是藏在硬件设备里的软件，设备一通电它就开始干活，比如路由器里自带的那一小段程序。固件团队就是专门写这种软件的团队。
> - **案例研究（case study）**：拿一个真实的例子，从头到尾拆开来讲。
> - **异步（async）**：发起一件事之后不站在原地干等，等它有结果了再回来处理。
> - **Future**：取餐小票，一张代表“将来才会有结果的事”的票。
> - **执行器（executor）**：负责催单的服务台，不停地推动异步任务往前走。
> - **`Pin`**：把东西钉在原地，不许它搬家。
> - **tokio**：Rust 里一个很常用的异步运行时（runtime）库。运行时是负责安排、推动异步任务的一整套后台程序，执行器是其中专门负责催单的那部分。
> - **生产环境（production）**：正式上线、真实用户正在用的环境。“生产环境里的写法”，就是正式产品里实际在用的写法。

---

# 自学指南

这份材料既可以由讲师带着上课学，也可以自学。如果你是自己一个人学，下面这些办法能帮你把它学到手：

**学习节奏建议：**

先打个比方。

> **💡 生活比喻**
> 把这张表想成学游泳的分步考核单。每一行是一个阶段：练什么、大概练几天，最后一格是这一步的“达标动作”。达标了，再学下一步；没达标，就把这几章回头再学一遍。
>
> 对应到这张表：“建议用时”是大概要练多久；“检查点”就是“达标动作”——学完这几章，你能做到这件事，就算过关。

| 章节 | 主题 | 建议用时 | 检查点 |
|------|------|----------|--------|
| 第 1–4 章 | 安装配置、类型、控制流 | 1 天 | 你能写出一个命令行的温度换算程序 |
| 第 5–7 章 | 数据结构、所有权 | 1–2 天 | 你能解释 *为什么* `let s2 = s1` 会让 `s1` 作废 |
| 第 8–9 章 | 模块、错误处理 | 1 天 | 你能建一个分成多个文件的项目，并用 `?` 把错误一层层往上报 |
| 第 10–12 章 | trait、泛型、闭包 | 1–2 天 | 你能写出一个带 trait 约束的泛型函数 |
| 第 13–14 章 | 并发、不安全的 Rust 和 FFI | 1 天 | 你能用 `Arc<Mutex<T>>` 写出一个线程安全的计数器 |
| 第 15–16 章 | 深入剖析 | 按自己的节奏 | 参考资料——相关的时候再读 |
| 第 17–19 章 | 最佳实践与参考资料 | 按自己的节奏 | 写真正的代码时随时查阅 |

> **📖 名词解释**（这张表里生词多，不用怕，每一章都会细讲）
> - **命令行（CLI，command-line interface）**：不靠鼠标点窗口，而是在一个文字窗口里敲命令、看文字结果。温度换算程序，就是输入一个温度，帮你换成另一种单位（比如摄氏度换成华氏度）的程序。
> - **数据结构（data structure）**：把好几个数据组织在一起存放的办法。
> - **所有权（ownership）**：每个值都有唯一的主人；主人把它交出去（move，移动）以后，自己就不能再用了。`let s2 = s1` 的意思是“做一个新变量 `s2`，把 `s1` 手里的东西交给它”。东西交出去了，`s1` 就作废了。（有一个例外：整数这类很简单的值，交出去的其实是一份复制品，原来的还能用。第 7 章会讲。）
> - **`?` 和传递错误（propagate）**：`?` 写在一个可能出错的操作后面，意思是“出错就把错误交回上一级，没出错就往下走”。像这样一层层往上报，就叫传递错误。
> - **trait 约束（trait bound）**：对“填进空格的类型”提的要求，也就是“填进来的类型，必须会做清单上的这些事”。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。
> - **线程安全（thread safety）**：好几个工人同时干活，也不会把同一份数据弄乱。
> - **`Arc<Mutex<T>>`**：`Arc` 表示几个人共用一件东西，上面记着“现在有几人在用”，最后一个走的人负责关灯；`Mutex` 是一间一次只能进一个人的房间，进去拿钥匙（加锁），出来把钥匙还回去（解锁）。合起来就是：大家共用一样东西，但同一时刻只有一个人能进去动它。`T` 是一个“空格”，用的时候填进具体类型。
> - **计数器（counter）**：一个专门用来数数的东西，每来一件事就加 1。

**怎样做练习：**

- 每一章都有动手做的练习，并且标了难度：🟢 入门（Starter）、🟡 中级（Intermediate）、🔴 挑战（Challenge）
- **一定先自己动手做练习，再展开看答案。** 被借用检查器折腾，本来就是学习的一部分——编译器的报错信息就是你的老师
- 要是卡住了超过 15 分钟，就展开参考答案，把它看懂，然后合上，再从头做一遍
- [Rust Playground](https://play.rust-lang.org/)（Rust 在线练习场）让你不用在自己的电脑上安装，就能运行代码

> **📖 名词解释**
> - **难度标记**：🟢 入门题最容易，🟡 中级题难一些，🔴 挑战题最难。
> - **展开答案**：书里的练习下面有一个可以折叠的框，点一下才展开，里面是参考答案。
> - **借用检查器（borrow checker）**：编译器里专门盯着“借东西的规矩”的那位检查员。你没守规矩，它就报错，并告诉你错在哪一行、为什么错。

**卡住的时候：**

- 认真读编译器的报错信息——Rust 的报错格外有用
- 把相关的那一节再读一遍；像所有权（第 7 章）这样的概念，往往是读第二遍时才突然想通
- [Rust 标准库文档](https://doc.rust-lang.org/std/) 写得非常好——想查任何一个类型或方法，都可以去那里搜
- 想学异步的写法，可以看配套的[《异步 Rust 培训》](../async-book/)（Async Rust Training）

> **📖 名词解释**
> - **标准库文档**：讲标准库（Rust 自带的一大包常用工具）里每个类型、每个方法怎么用的说明书，可以当字典查。
> - **方法（method）**：某种数据“会做的动作”，比如对一个数字取绝对值。

---

# 目录

目录里有很多怪名字，不用怕——每一条都是那一章要细讲的内容。生词集中解释在各章清单后面的名词解释框里。

## 第一部分——基础

### 1. 引言：为什么要学 Rust

- [讲师简介和总体思路](ch01-introduction-and-motivation.md#speaker-intro-and-general-approach)
- [为什么要用 Rust](ch01-introduction-and-motivation.md#the-case-for-rust)
- [Rust 是怎样解决这些问题的？](ch01-introduction-and-motivation.md#how-does-rust-address-these-issues)
- [Rust 其他的独特优势和功能](ch01-introduction-and-motivation.md#other-rust-usps-and-features)
- [速查表：Rust 与 C/C++ 对比](ch01-introduction-and-motivation.md#quick-reference-rust-vs-cc)
- [为什么 C/C++ 开发者需要 Rust](ch01-1-why-c-cpp-developers-need-rust.md)
  - [Rust 消灭了哪些问题——完整清单](ch01-1-why-c-cpp-developers-need-rust.md#what-rust-eliminates--the-complete-list)
  - [C 和 C++ 共有的问题](ch01-1-why-c-cpp-developers-need-rust.md#the-problems-shared-by-c-and-c)
  - [C++ 在这之上又添了新问题](ch01-1-why-c-cpp-developers-need-rust.md#c-adds-more-problems-on-top)
  - [Rust 是怎样解决这一切的](ch01-1-why-c-cpp-developers-need-rust.md#how-rust-addresses-all-of-this)

### 2. 上手入门

- [别讲道理了，先给我看代码](ch02-getting-started.md#enough-talk-already-show-me-some-code)
- [Rust 的本地安装](ch02-getting-started.md#rust-local-installation)
- [Rust 的包（crate）](ch02-getting-started.md#rust-packages-crates)
- [例子：`Cargo` 和 crate](ch02-getting-started.md#example-cargo-and-crates)

### 3. 基本类型和变量

- [Rust 的内置类型](ch03-built-in-types.md#built-in-rust-types)
- [Rust 里怎样写明类型、怎样赋值](ch03-built-in-types.md#rust-type-specification-and-assignment)
- [Rust 里写明类型和类型推断](ch03-built-in-types.md#rust-type-specification-and-inference)
- [Rust 的变量和可变性](ch03-built-in-types.md#rust-variables-and-mutability)

### 4. 控制流

- [Rust 的 `if` 关键字](ch04-control-flow.md#rust-if-keyword)
- [Rust 里用 `while` 和 `for` 写循环](ch04-control-flow.md#rust-loops-using-while-and-for)
- [Rust 里用 `loop` 写循环](ch04-control-flow.md#rust-loops-using-loop)
- [Rust 的表达式代码块](ch04-control-flow.md#rust-expression-blocks)

> **📖 名词解释**
> - **crate**：一个“包”——一整个程序，或者一个库（别人写好、你可以拿来用的代码）。
> - **内置类型（built-in type）**：Rust 自带的最基本的几种数据，比如整数、带小数点的数，以及只有“真”“假”两种值的布尔值。
> - **类型推断（type inference）**：你没有写明类型时，编译器根据“这个变量里装的是什么”自己推断出来。
> - **可变性（mutability）**：一个变量里装的东西，装进去以后还能不能改。
> - **关键字（keyword）**：编程语言留给自己用的特殊单词，比如 `if`、`while`、`for`、`loop`。它们有固定的含义，你不能拿它们当变量名。
> - **循环（loop）**：一遍一遍地重复做同一段代码。`while` 是“只要条件还成立就一直做”；`for` 是“把一串东西一个一个拿出来，每拿一个做一次”；`loop` 是“不停地做，直到你叫它停”。
> - **表达式代码块（expression block）**：用花括号 `{ }` 括起来的一段代码，它的特点是最后会“算出一个结果”。

### 5. 数据结构和集合

- [Rust 的数组类型](ch05-data-structures.md#rust-array-type)
- [Rust 的元组](ch05-data-structures.md#rust-tuples)
- [Rust 的引用](ch05-data-structures.md#rust-references)
- [C++ 的引用和 Rust 的引用——关键区别](ch05-data-structures.md#deep-dive-c-references-vs-rust-references)
- [Rust 的切片](ch05-data-structures.md#rust-slices)
- [Rust 的常量和静态变量](ch05-data-structures.md#rust-constants-and-statics)
- [Rust 的字符串：`String` 和 `&str`](ch05-data-structures.md#rust-strings-string-vs-str)
- [Rust 的结构体（struct）](ch05-data-structures.md#rust-structs)
- [Rust 的 Vec\<T\>](ch05-data-structures.md#rust-vec-type)
- [Rust 的 `HashMap`](ch05-data-structures.md#rust-hashmap-type)
- [练习：`Vec` 和 `HashMap`](ch05-data-structures.md#exercise-vec-and-hashmap)

### 6. 模式匹配和枚举

- [Rust 的枚举类型](ch06-enums-and-pattern-matching.md#rust-enum-types)
- [Rust 的 `match` 语句](ch06-enums-and-pattern-matching.md#rust-match-statement)
- [练习：用 `match` 和枚举实现加法和减法](ch06-enums-and-pattern-matching.md#exercise-implement-add-and-subtract-using-match-and-enum)

> **📖 名词解释**
> - **数组（array）**：一排长度固定的格子，装同一种东西。
> - **元组（tuple）**：把几个值按顺序捆成一份，每个位置的类型可以不同。
> - **引用（reference）**：不把东西搬过来，只记着“它在哪儿”，通过它去看、去用那个东西。C++ 里也有引用，但它和 Rust 的引用规矩不一样，这一章专门做了对比。
> - **切片（slice）**：向主人借来用的一小段连续的数据，比如一排数字里的第 3 个到第 5 个。
> - **常量（constant）和静态变量（static）**：常量是写死的固定值；静态变量是整个程序运行期间一直存在的一个变量。两者的写法和规矩都不一样。
> - **`String` 和 `&str`**：Rust 里两种装文字的类型。`String` 自己拥有一段文字，可以往里加、往外减；`&str` 是借来的一段文字，只能看，不能改。
> - **结构体（struct）**：自己定义的一种类型，把几个相关的数据打包在一起。
> - **`Vec`**：Rust 的“列表”，按先后顺序装一串东西，可以变长。`Vec<T>` 里的 `T` 是一个“空格”，表示“装的是哪一种类型”。
> - **`HashMap`**：Rust 的“字典”，像查字典一样，按一个键找出对应的值。
> - **枚举（enum）**：“多选一”的盒子：一个值只能是其中一种情况，每种情况里还能装着数据。
> - **`match`**：做模式匹配的写法。把几种情况一个一个列出来，对上哪一种就执行哪一种，而且必须把所有情况都处理到。

### 7. 所有权和内存管理

- [Rust 的内存管理](ch07-ownership-and-borrowing.md#rust-memory-management)
- [Rust 的所有权、借用和生命周期](ch07-ownership-and-borrowing.md#rust-ownership-borrowing-and-lifetimes)
- [Rust 的移动语义](ch07-ownership-and-borrowing.md#rust-move-semantics)
- [Rust 的 `Clone`](ch07-ownership-and-borrowing.md#rust-clone)
- [Rust 的 `Copy` trait](ch07-ownership-and-borrowing.md#rust-copy-trait)
- [Rust 的 `Drop` trait](ch07-ownership-and-borrowing.md#rust-drop-trait)
- [练习：移动、`Copy` 和 `Drop`](ch07-ownership-and-borrowing.md#exercise-move-copy-and-drop)
- [Rust 的生命周期和借用](ch07-1-lifetimes-and-borrowing-deep-dive.md#rust-lifetime-and-borrowing)
- [Rust 的生命周期标注](ch07-1-lifetimes-and-borrowing-deep-dive.md#rust-lifetime-annotations)
- [练习：带着生命周期存放切片](ch07-1-lifetimes-and-borrowing-deep-dive.md#exercise-slice-storage-with-lifetimes)
- [生命周期省略规则深入剖析](ch07-1-lifetimes-and-borrowing-deep-dive.md#lifetime-elision-rules-deep-dive)
- [Rust 的 Box\<T\>](ch07-2-smart-pointers-and-interior-mutability.md#rust-boxt)
- [内部可变性：Cell\<T\> 和 RefCell\<T\>](ch07-2-smart-pointers-and-interior-mutability.md#interior-mutability-cellt-and-refcellt)
- [共享所有权：Rc\<T\>](ch07-2-smart-pointers-and-interior-mutability.md#shared-ownership-rct)
- [练习：共享所有权和内部可变性](ch07-2-smart-pointers-and-interior-mutability.md#exercise-shared-ownership-and-interior-mutability)

> **📖 名词解释**
> - **借用（borrowing）**：向主人借来用一用：很多人可以同时只读借，但同一时刻只能有一个人可写借。
> - **移动语义（move semantics）**：所有权里“把值交出去”那一步——交出去以后，原来那份就不能再用。
> - **`Clone`、`Copy`、`Drop`**：三张能力清单。会 `Clone` 的类型能复制出一份新的；会 `Copy` 的类型交出去时自动留一份复制品，原来的还能用；会 `Drop` 的类型在被清理之前，会先做一件收尾的事，比如把打开的文件关掉。
> - **生命周期标注（lifetime annotation）**：写代码时给借用关系做的标记，写成一个以单引号开头的名字，比如 `'a`，告诉编译器“这段借用能维持多久”。
> - **省略规则（elision rules）**：有几种很常见的情况，编译器自己就能推断出生命周期，不用你写标注。这几条情况就叫省略规则。
> - **堆（heap）和栈（stack）**：栈是手边的文具盒，拿取快、空间小、用完即收；堆是仓库，空间大，但要登记、找起来慢一点。
> - **`Box<T>`**：最简单的智能指针：把东西放进“仓库”（堆）里，手里只留一个带管理功能的收纳盒。
> - **内部可变性（interior mutability）**：东西本身被规定“不许改”，却可以通过一个特殊的收纳盒去改它里面的内容。
> - **`Cell<T>` 和 `RefCell<T>`**：两种提供内部可变性的收纳盒。`Cell<T>` 适合装会 `Copy` 的小值，从里面取值，拿到的是一份复制品。`RefCell<T>` 在程序运行时检查借用规矩，不守规矩，程序就报错退出（panic）。
> - **`Rc<T>` 和共享所有权（shared ownership）**：几个人共用一件东西，上面记着“现在有几人在用”，最后一个走的人负责关灯。

### 8. 模块和 crate

- [Rust 的 crate 和模块](ch08-crates-and-modules.md#rust-crates-and-modules)
- [练习：模块和函数](ch08-crates-and-modules.md#exercise-modules-and-functions)
- [工作区（workspace）和 crate（也就是包，package）](ch08-crates-and-modules.md#workspaces-and-crates-packages)
- [练习：使用工作区和包的依赖](ch08-crates-and-modules.md#exercise-using-workspaces-and-package-dependencies)
- [使用 crates.io 上的社区 crate](ch08-crates-and-modules.md#using-community-crates-from-cratesio)
- [crate 的依赖和语义化版本号（SemVer）](ch08-crates-and-modules.md#crates-dependencies-and-semver)
- [练习：使用 `rand` 这个 crate](ch08-crates-and-modules.md#exercise-using-the-rand-crate)
- [`Cargo.toml` 和 `Cargo.lock`](ch08-crates-and-modules.md#cargotoml-and-cargolock)
- [Cargo 的测试功能](ch08-crates-and-modules.md#cargo-test-feature)
- [Cargo 的其他功能](ch08-crates-and-modules.md#other-cargo-features)
- [测试的常见写法](ch08-1-testing-patterns.md)

### 9. 错误处理

- [从枚举讲到 `Option` 和 `Result`](ch09-error-handling.md#connecting-enums-to-option-and-result)
- [Rust 的 `Option` 类型](ch09-error-handling.md#rust-option-type)
- [Rust 的 `Result` 类型](ch09-error-handling.md#rust-result-type)
- [练习：用 `Option` 实现 `log()` 函数](ch09-error-handling.md#exercise-log-function-implementation-with-option)
- [Rust 的错误处理](ch09-error-handling.md#rust-error-handling)
- [练习：错误处理](ch09-error-handling.md#exercise-error-handling)
- [错误处理的最佳实践](ch09-1-error-handling-best-practices.md)

> **📖 名词解释**
> - **包（package）和依赖（dependency）**：包是交给 Cargo 管理的一个单位，里面有配置文件和代码，可以装着一个或几个 crate。你的程序要用到别的包，那些包就是你的依赖。
> - **工作区（workspace）**：把好几个包放在一起管理的一个大项目。
> - **crates.io 和社区 crate**：crates.io 是 Rust 的官方包仓库，全世界的程序员把自己写的包放在那儿，别人可以下载来用。大家在上面公开分享的 crate，叫社区 crate。
> - **语义化版本号（SemVer，Semantic Versioning）**：给软件版本编号的一套通用规矩。版本号由三个数字组成，写作“主版本号.次版本号.修订号”，比如 `0.10.0`。看数字怎么变，就能知道这次更新的改动大不大。
> - **`rand`**：一个专门生成随机数的 crate。
> - **`Cargo.toml` 和 `Cargo.lock`**：Cargo 的两个文件。`Cargo.toml` 是你写的，列出项目要用哪些依赖；`Cargo.lock` 是 Cargo 自己记的，把每个依赖的确切版本号都钉下来，保证每次编译用的都是同一批版本。
> - **`Option`**：盒子里可能有，也可能没有：有就是 `Some`（里面装着东西），没有就是 `None`。
> - **`Result`**：盒子里装着一次操作的成功（`Ok`）或失败（`Err`）。
> - **`log()`**：这里指的是一个打印日志的小函数，不是数学里的对数。练习要你用 `Option` 把它实现出来。

### 10. trait 和泛型

- [Rust 的 trait](ch10-traits.md#rust-traits)
- [C++ 的运算符重载 → Rust 的 `std::ops` trait](ch10-traits.md#c-operator-overloading--rust-stdops-traits)
- [练习：实现 `Logger` trait](ch10-traits.md#exercise-logger-trait-implementation)
- [什么时候用枚举，什么时候用 `dyn Trait`](ch10-traits.md#choosing-between-impl-trait-dyn-trait-and-enums)
- [练习：动手翻译之前先想一想](ch16-cases-3-5-lifetime-borrowing.md#exercise-think-before-you-translate)
- [Rust 的泛型](ch10-1-generics.md#rust-generics)
- [练习：泛型](ch10-1-generics.md#exercise-generics)
- [把 Rust 的 trait 和泛型结合起来用](ch10-1-generics.md#combining-rust-traits-and-generics)
- [Rust 里给数据类型加上的 trait 约束](ch10-1-generics.md#rust-traits-constraints-in-data-types)
- [练习：trait 约束和泛型](ch10-1-generics.md#exercise-trait-constraints-and-generics)
- [Rust 的类型状态模式（type state pattern）和泛型](ch10-1-generics.md#rust-type-state-pattern-and-generics)
- [Rust 的建造者模式（builder pattern）](ch10-1-generics.md#rust-builder-pattern)

> **📖 名词解释**
> - **模式（pattern）**：前人反复试过、证明好用的固定写法，就像菜谱：照着做，菜就不会做砸。
> - **运算符重载（operator overloading）**：给 `+`、`-` 这类运算符赋予新的含义，让自己定义的类型也能用它们。C++ 和 Rust 都能做这件事；Rust 里是靠实现 `std::ops` 里的 trait 来做的。
> - **`std::ops`**：Rust 标准库里专门放“运算符能力清单”的地方。
> - **`Logger`**：日志记录器，专门负责把程序里发生的事记下来。这一章的练习，就是给它写一张能力清单。
> - **`dyn Trait`（trait 对象）**：不写死“到底是哪种类型”，只要求“它会做这张清单上的事”，等程序运行的时候才知道它是哪种类型。它和枚举是处理“多种类型”的两条不同路子。
> - **建造者模式（builder pattern）**：像填订单一样，一个选项一个选项地填，最后点“确认”，才做出东西来。适合选项很多的情况。
> - **类型状态模式（type state pattern）**：把“东西处在什么状态”写进类型里。比如一架无人机有“停在地面上”和“正在飞”两种状态，就设成两个不同的类型：“停在地面上”的类型只有起飞（`takeoff()`）这个方法，“正在飞”的类型只有降落（`land()`）这个方法。状态不对的时候，方法根本不存在，编译器直接报错。

### 11. 类型系统的高级功能

- [Rust 的 `From` 和 `Into` trait](ch11-from-and-into-traits.md#rust-from-and-into-traits)
- [练习：`From` 和 `Into`](ch11-from-and-into-traits.md#exercise-from-and-into)
- [Rust 的 `Default` trait](ch11-from-and-into-traits.md#rust-default-trait)
- [Rust 的其他类型转换](ch11-from-and-into-traits.md#other-rust-type-conversions)

### 12. 函数式编程

- [Rust 的闭包](ch12-closures.md#rust-closures)
- [练习：闭包和捕获变量](ch12-closures.md#exercise-closures-and-capturing)
- [Rust 的迭代器](ch12-closures.md#rust-iterators)
- [练习：Rust 的迭代器](ch12-closures.md#exercise-rust-iterators)
- [迭代器强力工具参考](ch12-1-iterator-power-tools.md#iterator-power-tools-reference)

> **📖 名词解释**
> - **类型系统（type system）**：关于类型的一整套规矩，加上替你检查这些规矩的机制。
> - **`From` 和 `Into`**：两张管“类型转换”的能力清单。`From` 说“能从另一种类型变过来”，`Into` 说“能变成另一种类型”。
> - **类型转换（type conversion）**：把一个值从一种类型变成另一种类型。
> - **`Default`**：一张能力清单，规定“这个类型的默认值是什么”。你不说的时候，就用它。
> - **函数式编程（functional programming）**：一种写程序的思路：多用函数，尤其是可以存起来、传来传去的小函数（闭包）和迭代器，少靠来回修改变量。
> - **捕获（capturing）**：闭包把它外面用到的变量“记住”，以后调用时还能用到，这就叫捕获。
> - **迭代器（iterator）**：一条传送带，每次吐出一个元素，直到没有为止。
> - **迭代器强力工具**：迭代器自带的一批进阶方法，比如“配上编号”“两两配对”“首尾拼接”“切成小组”，能把原来要用循环手写的事一行做完。

### 13. 并发

- [Rust 的并发](ch13-concurrency.md#rust-concurrency)
- [为什么 Rust 能防止数据竞争：`Send` 和 `Sync`](ch13-concurrency.md#why-rust-prevents-data-races-send-and-sync)
- [练习：多线程统计词数](ch13-concurrency.md#exercise-multi-threaded-word-count)

### 14. 不安全的 Rust 和 FFI

- [不安全的 Rust（unsafe Rust）](ch14-unsafe-rust-and-ffi.md#unsafe-rust)
- [简单的 FFI 例子](ch14-unsafe-rust-and-ffi.md#simple-ffi-example-rust-library-function-consumed-by-c)
- [复杂的 FFI 例子](ch14-unsafe-rust-and-ffi.md#complex-ffi-example)
- [怎样确保不安全代码是正确的](ch14-unsafe-rust-and-ffi.md#ensuring-correctness-of-unsafe-code)
- [练习：写一个安全的 FFI 封装](ch14-unsafe-rust-and-ffi.md#exercise-writing-a-safe-ffi-wrapper)

> **📖 名词解释**
> - **数据竞争（data race）**：两个工人同时去碰同一份数据，其中至少有一个在改，又没有排队打招呼——结果谁也说不准，数据可能被弄乱。
> - **`Send` 和 `Sync`**：两张“安全通行证”。会 `Send` 的类型可以安全地交给另一个线程；会 `Sync` 的类型可以让几个线程同时共用。Rust 规定：没有通行证的东西不能在线程之间传递或共用，所以数据竞争在程序运行之前就被拦住了。
> - **统计词数（word count）**：数一数一段文字里每个词各出现了多少次。
> - **封装（wrapper）**：给一块容易出事的代码外面套一层安全的壳。别人只通过这层壳来用它，壳负责把规矩守好。

## 第二部分——深入剖析

### 15. `no_std`——给裸机用的 Rust

- [`no_std` 是什么？](ch15-no_std-rust-without-the-standard-library.md#what-is-no_std)
- [什么时候用 `no_std`，什么时候用 `std`](ch15-no_std-rust-without-the-standard-library.md#when-to-use-no_std-vs-std)
- [练习：`no_std` 环形缓冲区](ch15-no_std-rust-without-the-standard-library.md#exercise-no_std-ring-buffer)
- [嵌入式深入剖析](ch15-1-embedded-deep-dive.md)

> **📖 名词解释**
> - **裸机（bare metal）**：电脑上什么操作系统都不装，程序直接管硬件。传感器、家电这类小设备里的芯片，往往就是这种情况。
> - **`std`**：Rust 的标准库，也就是前面说的那一大包自带工具。`no_std` 就是“不用 `std`”的意思，因为小设备上往往装不下它。
> - **环形缓冲区（ring buffer）**：一圈固定数目的格子，数据依次往里放，放到头就绕回开头，把最旧的那个盖掉，像一条首尾相接的传送带。

### 16. 案例研究：把真实的 C++ 代码翻译成 Rust

- [案例 1：继承体系 → 用枚举来分派](ch16-case-studies.md#case-study-1-inheritance-hierarchy--enum-dispatch)
- [案例 2：用 `shared_ptr` 搭的树 → 仓库加编号的做法（Arena/index 模式）](ch16-case-studies.md#case-study-2-shared_ptr-tree--arenaindex-pattern)
- [案例 3：和框架通信 → 用生命周期来借用](ch16-cases-3-5-lifetime-borrowing.md#case-study-3-framework-communication--lifetime-borrowing)
- [案例 4：什么都管的“万能对象” → 可组合的状态](ch16-cases-3-5-lifetime-borrowing.md#case-study-4-god-object--composable-state)
- [案例 5：trait 对象——什么时候用它才是对的](ch16-cases-3-5-lifetime-borrowing.md#case-study-5-trait-objects--when-they-are-right)

> **📖 名词解释**
> - **继承（inheritance）和继承体系（inheritance hierarchy）**：C++ 里组织代码的一种办法：先写一个“父类”，再让“子类”去继承它，子类自动拥有父类的功能。一层套一层的父子关系，就叫继承体系。
> - **分派（dispatch）**：手里的东西有好几种，程序要决定“交给哪一段代码去处理”，这就叫分派。用枚举来分派，就是把几种情况列成枚举的几种取值，再用 `match` 一种一种处理。
> - **`shared_ptr`**：C++ 里的智能指针。几个 `shared_ptr` 可以共用同一份东西，上面记着“现在有几人在用”。
> - **Arena/index 模式（仓库加编号的做法）**：arena 是一个专门存放东西的大容器，可以想成一个仓库。把所有东西都放进这个仓库，东西之间不记地址，只记“你是仓库里的第几号”；要找谁，就拿编号去仓库里取。
> - **框架（framework）**：别人写好的一副“骨架”，你的代码填进去干活。你的代码和这副骨架互相调用、传消息，就叫和框架通信。
> - **万能对象（God object）**：一个什么都管的类：数据、流程、对外联络全堆在它一个人身上，又大又难改。
> - **可组合的状态（composable state）**：把一大坨状态拆成一小块一小块，用的时候像积木一样拼起来。
> - **trait 对象（trait object）**：就是前面的 `dyn Trait`。这一节讲的是：哪些情况下用它才是对的。

## 第三部分——最佳实践与参考资料

### 17. 最佳实践

- [Rust 最佳实践总结](ch17-best-practices.md#rust-best-practices-summary)
- [避免过多的 `clone()`](ch17-1-avoiding-excessive-clone.md#avoiding-excessive-clone)
- [避免不做检查的下标访问](ch17-2-avoiding-unchecked-indexing.md#avoiding-unchecked-indexing)
- [把“赋值金字塔”压平](ch17-3-collapsing-assignment-pyramids.md#collapsing-assignment-pyramids-with-closures)
- [综合大练习：诊断事件流水线](ch17-3-collapsing-assignment-pyramids.md#capstone-exercise-diagnostic-event-pipeline)
- [日志和追踪的生态](ch17-4-logging-and-tracing-ecosystem.md#logging-and-tracing-syslogprintf--log--tracing)

> **📖 名词解释**
> - **`clone()`**：复制。给自己的值复制出一份新的，原来的还在。复制有时候很花时间，所以不该复制的时候别乱复制。
> - **下标访问（indexing）**：用编号去取容器里的第几号元素，写法是 `[]`。“不做检查的下标访问”（unchecked indexing），是不先确认编号在范围内就直接去取。编号超出了范围，程序就报错退出（panic）。
> - **赋值金字塔（assignment pyramid）**：给一个变量赋值时，条件一层套一层，代码一步一步往右缩，形状像一座金字塔。这一章讲怎样把它压平，变成一条直线。
> - **综合大练习（capstone exercise）**：放在最后、要把学过的东西合起来用的大练习。
> - **诊断事件（diagnostic event）和流水线（pipeline）**：诊断事件是程序自己报告出来的“身体状况记录”，比如哪里出了问题、有多严重。流水线是把数据一站一站传下去、每一站加工一步的处理流程。
> - **日志（logging）和追踪（tracing）**：日志是程序把发生的事按时间记下来的流水账；追踪更进一步，能把一件事从头到尾经过的步骤串起来看。生态（ecosystem）指围绕它们的一整套工具和库。

### 18. C++ → Rust 语义深入剖析

- [类型转换、预处理器、模块、`volatile`、`static`、`constexpr`、SFINAE 等](ch18-cpp-rust-semantic-deep-dives.md)

> **📖 名词解释**
> - **类型转换（casting）**：把一个值从一种类型变成另一种类型。C++ 有四种专门的转换写法，这一章讲它们各自对应 Rust 里的什么。
> - **预处理器（preprocessor）**：C 和 C++ 在正式编译之前先做的一道工序，专门处理以 `#` 开头的指令，比如 `#include` 和 `#ifdef`。
> - **`volatile`**：C++ 的关键字。它告诉编译器：“这个值随时会被别处改掉，不许自作聪明地省掉对它的读写。”常用来读写硬件寄存器。
> - **`static` 和 `constexpr`**：都是 C++ 的关键字。`static` 修饰的变量，整个程序里只此一份；`constexpr` 表示“这个值在编译的时候就能算出来”。
> - **SFINAE**：C++ 里一套很难懂的技巧，全称的意思是“替换失败不算错误”。编译器在挑选合适的模板时，某个候选版本把类型填进去不成立，就悄悄跳过它，不报错。这一章讲怎样用 trait 约束和 `where` 从句来代替它。

### 19. Rust 宏

- [声明式宏（`macro_rules!`）](ch19-macros.md#declarative-macros-with-macro_rules)
- [标准库里常用的宏](ch19-macros.md#common-standard-library-macros)
- [派生宏（derive 宏）](ch19-macros.md#derive-macros)
- [属性宏（attribute 宏）](ch19-macros.md#attribute-macros)
- [过程宏（procedural 宏）](ch19-macros.md#procedural-macros-conceptual-overview)
- [什么时候该用什么：宏、函数还是泛型](ch19-macros.md#when-to-use-what-macros-vs-functions-vs-generics)
- [练习](ch19-macros.md#exercises)

> **📖 名词解释**
> - **宏（macro）**：会写代码的代码，像印章：编译之前替你盖出一模一样的一段代码。
> - **`macro_rules!`**：Rust 里用来定义“声明式宏”的写法。
> - **声明式宏（declarative macro）**：你写出规则：“看到这样的代码，就换成那样的代码。”编译器照着规则替换。
> - **派生宏（derive macro）**：你在类型上面写一行 `#[derive(...)]`，它就自动替你把某些 trait 的实现代码写出来。
> - **属性宏（attribute macro）**：挂在一段代码上的一种“标签”。它能读到这段代码，再生成新的代码。
> - **过程宏（procedural macro）**：用程序写出来的宏，好比编译时先运行一小段专门写代码的程序。派生宏和属性宏都属于过程宏。
