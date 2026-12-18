# Rust 最佳实践汇总 {#rust-best-practices-summary}

> **你将学到什么：** 写地道 Rust 代码的实用准则——代码组织、命名惯例、错误处理的常用模式，还有文档。这是一章速查内容，你以后会常常翻回来看。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **地道（idiomatic）**：符合 Rust 程序员习惯的、大家公认的规范写法。好比说一门外语说得像本地人：语法都没错，本地人却另有大家习惯的说法。
> - **准则（guideline）和惯例（convention）**：大家约好、平时都照着做的做法。照着做，别人（包括过几个月的你自己）读你的代码会省力得多。
> - **速查（quick-reference）**：不用从头读到尾，用到哪一条，就翻到哪一条。
> - **trait（能力清单）**：第 10 章讲过。一张清单，规定“会做哪些事”；一个类型把清单上的事做到了，就叫实现了这个 trait。
> - **派生（derive）**：写一行 `#[derive(...)]`，让编译器替你自动写出括号里那些 trait 的实现。

先打个比方。

> **💡 生活比喻**
> 前面各章教你的是“怎样把 Rust 写对”：语法是什么，编译器为什么拦你。这一章是一份“好习惯清单”，好比驾校毕业以后老司机给你的提醒：出车前先绕车看一眼，仪表一报警就去查，东西用完放回固定的位置。每一条单看都很小，样样照做，车才开得又稳又久。
>
> 对应到程序里：这本书是驾校，这一章就是那份提醒。下面分五块：代码怎么摆放（代码组织）、出了错怎么办（错误处理）、东西怎么借、怎么还（内存管理）、怎样不白白浪费速度（性能），还有给你自己的类型配齐“标准插头”（该实现的 trait）。

## 代码组织

先打个比方。

> **💡 生活比喻**
> 书包收拾得好，找东西就快。一样东西一个小袋子：袋子小，一眼就看清里面有什么，拿去检查也方便。袋子上贴清楚标签，写“数学作业”，不要只写一个“数”字，不然过几天连你自己都分不清是数学作业还是数学课本。同一门课的东西放进同一个夹层，一门课一个夹层。最后，袋子上贴一张说明，别人借去用的时候，一看就知道里面是什么、该怎么用。
>
> 对应到程序里：袋子是函数，小袋子就是小函数；标签是函数名；夹层是模块，一个模块通常是一个单独的文件；那张说明就是文档。

- **优先写小函数**：小函数容易测试，也容易想明白它在做什么
- **名字要把用途说清楚**：比较一下 `calculate_total_price()`（算出总价）和 `calc()`
- **把相关的功能归成一组**：用模块和单独的文件来分组
- **写文档**：公开的 API 用 `///` 写上说明

> **📖 名词解释**
> - **模块（module）**：第 8 章讲过。把一组相关的代码装在一起的小盒子，通常一个文件就是一个模块。
> - **公开的 API（public API）**：你写给别人使用的那部分函数、类型等。
> - **`///`（文档注释）**：第 8 章讲过。写在函数、类型紧上方的说明，以三条斜线开头。`cargo doc` 会把它们收集起来，生成可以用浏览器翻看的文档。
> - **描述性的名字（descriptive name）**：看名字就知道它做什么。`calc` 是 calculate（计算）的缩写，只说了“计算”，没说算什么；`calculate_total_price` 把“算出总价”说全了。

## 错误处理

先打个比方。

> **💡 生活比喻**
> 你托同学去办一件事，这件事有可能办不成。最糟的应对是：他一句话不说，人直接走了，后面等他消息的人全卡在这儿。这就是对着空盒子用 `unwrap()` 的结果：程序 panic。好一些的做法有三种。一是办不成就用备用的办法顶上。二是办不成就把原因写在条子上，交给能拿主意的人。三是你事先百分百确定这件事办得成，并且留一句话说明你凭什么这么确定。
>
> 对应到程序里：去办事的同学是一个函数。“办不成”是盒子里的 `None` 或 `Err`。“用备用的办法顶上”是 `unwrap_or` 这一家。“把条子交上去”是返回 `Result`，再用 `?` 把错误一层层往上传。“留一句话说明”是 `expect("……")`。

> **📖 名词解释**
> - **`unwrap()`**：第 9 章讲过。打开盒子直接往里拿；盒子是空的（`None`）或者装着错误（`Err`），程序就 panic。
> - **panic（程序崩溃）**：程序报错并马上停下。
> - **不会失败的（infallible）**：不可能出错的操作。
> - **备用值（fallback value）**：想要的东西拿不到时，顶上去用的那个值。
> - **`unwrap_or` 一家**：`unwrap()` 的三种安全替身，盒子空着时不崩溃。`unwrap_or(值)` 改用你给的备用值；`unwrap_or_else(小函数)` 改用你给的小函数算出来的值，而且只在盒子真的空着时才去算；`unwrap_or_default()` 改用这种类型的默认值。
> - **`expect("说明")`**：和 `unwrap()` 一样会 panic，区别是崩溃时会把你写的那句说明一起打印出来。
> - **`Result<T, E>`**：第 9 章讲过的盒子，装着“成功”（`Ok`，里面是 `T` 类型的结果）或者“失败”（`Err`，里面是 `E` 类型的错误）。尖括号里写的，就是这两样东西各自的类型。
> - **调用者（caller）和调用栈（call stack）**：调用者是调用这个函数的代码。调用栈是“谁叫了谁”的一摞记录：A 调用了 B，B 调用了 C，记录就摞三层。把错误沿着调用栈往上传，就是从 C 交回给 B，再交回给 A。
> - **`thiserror` 和 `anyhow`**：两个专门帮 Rust 程序处理错误的 crate（包）。`thiserror` 帮你定义自己的错误类型；`anyhow` 给出一种什么错误都装得下的错误类型。
> - **原型（prototype）**：为了快点看效果而写的试验版代码，之后会重写。
> - **前置条件（precondition）**：一件事开始做之前，必须先满足的条件。

下面的代码都是片段，只用来说明写法，不是能直接运行的完整程序。片段里，`some_option` 是一个 `Option` 盒子（里面可能有值，也可能没有），`some_result` 是一个 `Result` 盒子，`default_value` 和 `fallback_value` 是备用值，`expensive_computation()` 是一个“算起来很费工夫”的函数。

- **除非不会失败，否则别用 `unwrap()`**：只有百分之百确定它不会 panic 时，才可以这么写
```rust
// 坏写法：可能 panic
let value = some_option.unwrap();

// 好写法：把 None 的情况也处理好
let value = some_option.unwrap_or(default_value);
let value = some_option.unwrap_or_else(|| expensive_computation());
let value = some_option.unwrap_or_default(); // 用的是 Default trait

// 对于 Result<T, E>
let value = some_result.unwrap_or(fallback_value);
let value = some_result.unwrap_or_else(|err| {
    eprintln!("Error occurred: {err}");
    default_value
});
```
这段代码里，`eprintln!` 和 `println!` 一样是打印，只是它打印到专门用来报告错误的那条通道上。它打印的 `"Error occurred: {err}"` 意思是“出错了：{err}”。`|err| { ... }` 是一个闭包（第 12 章讲过：可以存起来、以后再调用的小函数），它拿到错误 `err`，把错误打印出来，再交出 `default_value` 顶上。
- **用 `expect()` 时把说明写清楚**：确实有理由用 unwrap 时，写明为什么
```rust
let config = std::env::var("CONFIG_PATH")
    .expect("CONFIG_PATH environment variable must be set");
```
`std::env::var("CONFIG_PATH")` 是去查名字叫 `CONFIG_PATH` 的环境变量（第 9.1 节讲过：操作系统替程序记着的一张便签表）。`.expect("……")` 里那句英文的意思是“必须设置 `CONFIG_PATH` 这个环境变量”。这个环境变量没设置时，程序照样会 panic，但崩溃时会把这句话一起打印出来，看的人马上知道该去设置什么。
- **可能失败的操作，就返回 `Result<T, E>`**：让调用的人自己决定怎样处理错误
- **自定义错误类型用 `thiserror`**：比手写实现省事（ergonomic，用起来顺手）
```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum MyError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Parse error: {message}")]
    Parse { message: String },
    
    #[error("Value {value} is out of range")]
    OutOfRange { value: i32 },
}
```
`MyError` 是用 `thiserror` 定义的自定义错误类型，是一个有三种情况的枚举。`Io` 是读写文件这类 I/O 错误，`#[from]` 让 `std::io::Error` 能自动转换成它。`Parse { message: String }` 是解析错误，里面装着一段说明。`OutOfRange { value: i32 }` 是“值超出了范围”，里面装着那个越界的值。三条 `#[error("……")]` 规定了每种错误显示出来是什么文字，意思是：“I/O 错误：{0}”，后面跟上原来的错误；“解析错误：{message}”；“值 {value} 超出了范围”。这些写法第 9.1 节讲过。这里要留意的是：定义这样一个错误类型，只需要写一行 `#[derive(Error, Debug)]`，剩下的实现 `thiserror` 替你写好了。这就是这一条说的“比手写实现省事”。
- **用 `?` 运算符把错误串起来**：把错误沿着调用栈一层层往上传（第 9 章讲过：`?` 写在一个可能出错的操作后面，没出错就接着往下走，出了错就把错误交给上一层，自己立刻返回）
- **宁可 `thiserror`，也不用 `anyhow`**：我们团队的约定是：用 `#[derive(thiserror::Error)]` 定义清清楚楚的错误枚举，这样调用的人就能针对具体的变体做匹配。`anyhow::Error` 用来快速做原型很方便，但它会把错误的类型抹掉，调用的人想针对某一种具体的失败做处理，就更难了。库和正式项目的代码用 `thiserror`；`anyhow` 留给用完就扔的脚本，或者最上层的可执行程序（binary），在那里你只需要把错误打印出来。

> **💡 生活比喻**
> 两种记错的办法。第一种是一本分好栏目的错误登记簿：这一栏记“文件读不了”，那一栏记“解析出错”。查的人翻到哪一栏，就知道该照哪套办法处理。第二种是一个什么都往里装的杂物袋：什么错都能塞，省事。可是事后只看袋子，说不出里面到底是哪一种错，只能把袋子上写的字念一遍。
>
> 对应到程序里：登记簿是用 `thiserror` 定义的错误枚举，栏目是它的变体（枚举里的一种情况），所以调用的人可以针对具体的变体做匹配。杂物袋是 `anyhow::Error`。“把错误的类型抹掉”，说的就是杂物袋不分栏目：装进去的是哪一种错误，从外面看不出来。

- **什么时候 `unwrap()` 是可以用的**：
  - **单元测试**：`assert_eq!(result.unwrap(), expected)`
  - **做原型**：写得又快又糙、之后会换掉的代码
  - **不会失败的操作**：你能证明它不会失败的时候
```rust
let numbers = vec![1, 2, 3];
let first = numbers.get(0).unwrap(); // 安全：这个 vec 是我们刚造的，里面本来就有元素

// 更好：用 expect()，并把理由写出来
let first = numbers.get(0).expect("numbers vec is non-empty by construction");
```
`vec![1, 2, 3]` 造出一个装着 `1`、`2`、`3` 的 `Vec`（第 5 章讲过）。`numbers.get(0)` 是“取出 `numbers` 的第 0 个元素”，它交出的是一个 `Option` 盒子。这里的 `numbers` 是我们刚造出来的，里面明明有元素，所以盒子一定不是空的：这就是注释里说的“安全”。更好的写法是 `expect("……")`，它里面那句英文的意思是“numbers 这个 vec 按它的构造方式来说不会是空的”。这样，你凭什么确定它不会失败，就写在了代码里。
- **快速失败（fail fast）**：尽早检查前置条件，不满足就立刻返回错误

打个比方：出门前先清点该带的东西，缺了现在就回去拿，别等走到半路才发现。

## 内存管理

先打个比方。

> **💡 生活比喻**
> 同学想看你的笔记。他只是看一遍，你把笔记本借给他看就行了，不必跑一趟复印店整本复印。全班都要看，也不必人手复印一份：放进教室的书架共用，最后一个走的人负责锁柜子。借出去的东西要约好什么时候还，别一借借到期末。还有，自家抽屉背后有个能暗地里塞东西的夹层，这是你自家的安排，不用告诉来借笔记的人。
>
> 对应到程序里：笔记本是一个值；借给人看是借用（`&T`）；整本复印是复制（clone）；书架上共用的笔记是 `Rc<T>`；约好的归还期限是作用域 `{}`，走出这对花括号，值就被丢弃；背后的夹层是 `RefCell<T>` 的内部可变性。

- **能借用，就不要复制（clone）**：可能的话，用 `&T` 代替复制
- **少用 `Rc<T>`**：只在确实需要共享所有权时才用
- **限制生命周期**：用 `{}` 作用域控制值在什么时候被丢弃（drop）
- **公开的 API 里不要用 `RefCell<T>`**：把内部可变性留在内部

> **📖 名词解释**
> - **借用和复制（clone）**：前面讲过。借用是向主人借来用一用，东西还是主人的；复制是再抄一份，各用各的，要花时间和内存。所以能借就不抄。
> - **`Rc<T>` 和共享所有权（shared ownership）**：第 7.2 节讲过。几个人共用一件东西，上面记着“现在有几人在用”，最后一个走的人负责关灯。“共享所有权”就是一件东西同时有好几个主人。
> - **生命周期（lifetime）和作用域 `{}`**：第 7 章讲过。作用域是一段代码有效的范围，到包着它的那对花括号结束为止；生命周期是给“借用关系能维持多久”做的标记。
> - **丢弃（drop）**：值走出作用域、不再有人需要它时，Rust 自动把它清理掉，把它占的内存收回来。
> - **`RefCell<T>` 和内部可变性（interior mutability）**：第 7.2 节讲过。手里只拿着只读的借用，也能改里面的值；规矩改到程序运行时才检查，违反了程序就 panic。

## 性能

先打个比方。

> **💡 生活比喻**
> 觉得家里上网慢，不要一上来就换路由器、拉新网线。先量一量：是 Wi-Fi 信号弱，还是只有某一台设备慢。量清楚了再动手，才不会白忙。
>
> 对应到程序里：觉得程序慢，先做性能分析，量出时间花在哪一行，再去改那一处。`cargo bench` 像一只秒表：把一小段代码反复跑很多遍，量出平均每次花多久。

- **先做性能分析，再优化**：用 `cargo bench` 和性能分析工具
- **优先用迭代器，而不是循环**：更好读，而且常常更快
- **优先用 `&str`，而不是 `String`**：在你不需要所有权的时候
- **大的栈上对象，考虑用 `Box<T>`**：有需要的话，把它们挪到堆上

> **📖 名词解释**
> - **性能分析（profiling）**：给程序计时，看每一部分各花了多少时间。做这件事的工具叫性能分析工具（profiler）。
> - **`cargo bench`**：Cargo 的一条命令，用来自动跑项目里写好的基准测试。
> - **基准测试（benchmark）**：给一小段代码计时的小程序。改代码之前跑一次，改完再跑一次，一比就知道是变快了还是变慢了。
> - **迭代器（iterator）**：第 12 章讲过。一条传送带，每次吐出一个元素，直到没有为止。
> - **`&str` 和 `String`**：第 5 章讲过。都是文字。`&str` 是借来只读的一段文字，`String` 是归你自己所有、可以改动的文字。只是读一读，借来看就够了，不必自己再拥有一份。
> - **栈和堆**：前面讲过。栈是手边的文具盒，拿取快、空间小、用完即收；堆是仓库，空间大，但要登记、找起来慢一点。
> - **`Box<T>`**：第 7.2 节讲过。把一个值放到堆上的收纳盒：盒子里只放一个指向堆的指针，值本身住在堆里。

## 该实现的重要 trait

### 每种类型都该考虑的核心 trait

先打个比方。

> **💡 生活比喻**
> 新买的电器都带标准插头。插头符合标准，哪家的插座都能插，不用每换一个地方就重新接一次线。你自己组装了一台电器，想让它也走到哪儿都能插，就得给它装上同样的标准插头。
>
> 对应到程序里：你自己定义的类型，就是你组装的电器；Rust 的标准 trait 就是标准插头。比如实现了 `Debug`，`println!("{:?}", ...)` 这个“插座”就能直接用；实现了 `PartialEq`，`==` 这个“插座”就能直接用。

你自己创建一种类型时，考虑实现下面这些最基础的 trait，让你的类型用起来就像 Rust 自带的一样：

#### **`Debug` 和 `Display`**
```rust
use std::fmt;

#[derive(Debug)]  // 自动生成的实现，供调试用
struct Person {
    name: String,
    age: u32,
}

// 手写的 Display 实现，用来输出给用户看
impl fmt::Display for Person {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (age {})", self.name, self.age)
    }
}

// 用法：
let person = Person { name: "Alice".to_string(), age: 30 };
println!("{:?}", person);  // Debug 的样子：Person { name: "Alice", age: 30 }
println!("{}", person);    // Display 的样子：Alice (age 30)
```

`Debug` 和 `Display` 都是“把这个值变成一段文字”，区别是给谁看。`Debug` 给程序员看：写上 `#[derive(Debug)]`，编译器就替你生成实现，打印出来是 `Person { name: "Alice", age: 30 }` 这种把每个字段都列出来的样子，调试的时候用。`Display` 给普通用户看：它没有可以派生的版本，要自己手写 `impl fmt::Display for Person`，规定打印成什么样，这里是 `Alice (age 30)`。打印时用不同的占位符：`{:?}` 用 `Debug` 的样子，`{}` 用 `Display` 的样子。

> **📖 名词解释**
> - **`Debug` trait**：第 5 章用过。一张能力清单，上面只有一件事：“把这个值变成一段给程序员看的文字”。
> - **`Display` trait**：一张能力清单，上面只有一件事：“把这个值变成一段给普通用户看的文字”。
> - **`std::fmt`**：标准库里专门管“怎样把值变成文字”的那一部分。`fmt` 是 format（格式化）的缩写。
> - **`impl fmt::Display for Person { ... }`**：读作“给 `Person` 实现 `Display` 这张清单”。清单上有一个必须写出来的函数，就是 `fmt`。
> - **`fmt` 函数的零件**：`f` 是一个 `Formatter`（格式化器），你把要显示的文字写进它里面；`&mut` 表示可以往里写；`<'_>` 是生命周期标记，由编译器自己推断。`fmt::Result` 是写入的结果：成功（`Ok`）或失败（`Err`）。
> - **`write!(f, "...", ...)`**：用法和 `println!` 一样，只是不打印到屏幕，而是按给定的样子写进 `f`。

#### **`Clone` 和 `Copy`**
```rust
// Copy：给又小又简单的类型用，复制是悄悄进行的
#[derive(Debug, Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

// Clone：给复杂的类型用，复制要明写出来
#[derive(Debug, Clone)]
struct Person {
    name: String,  // String 没有实现 Copy
    age: u32,
}

let p1 = Point { x: 1, y: 2 };
let p2 = p1;  // Copy（悄悄复制）

let person1 = Person { name: "Bob".to_string(), age: 25 };
let person2 = person1.clone();  // Clone（明写出来的复制）
```

两个都管“复制”，区别是要不要你明说。`Copy` 给又小又简单的类型用，比如只装两个 `i32` 的 `Point`：把它赋给别的变量时，复制悄悄就完成了（`p2 = p1`），原来的 `p1` 还能用。`Clone` 给复杂的类型用，比如装着 `String` 的 `Person`：复制要明写 `.clone()`。一个类型要能有 `Copy`，它的每一部分都得是 `Copy` 的；`String` 不是，所以 `Person` 只有 `Clone`。

#### **`PartialEq` 和 `Eq`**
```rust
#[derive(Debug, PartialEq, Eq)]
struct UserId(u64);

#[derive(Debug, PartialEq)]
struct Temperature {
    celsius: f64,  // f64 不能实现 Eq（因为有 NaN）
}

let id1 = UserId(123);
let id2 = UserId(123);
assert_eq!(id1, id2);  // 能这样比较，是因为有 PartialEq

let temp1 = Temperature { celsius: 20.0 };
let temp2 = Temperature { celsius: 20.0 };
assert_eq!(temp1, temp2);  // 用 PartialEq 就能这样比较
```

`PartialEq` 让你能用 `==` 比较两个值相不相等，第 5 章用过。`Eq` 在 `PartialEq` 之上多加一条保证：相等关系在数学上完全靠得住，也就是满足自反性和传递性。`f64` 这样的浮点数做不到，因为浮点数里有一个特殊的值 NaN，它连自己都不等于自己。所以装着 `f64` 的 `Temperature` 只派生了 `PartialEq`，没有 `Eq`。

> **📖 名词解释**
> - **自反性（reflexive）**：每个值都等于它自己。
> - **传递性（transitive）**：a 等于 b，b 等于 c，那么 a 一定等于 c。
> - **NaN**：not a number 的缩写，“不是数”。它是浮点数（`f32`、`f64`）里一个特殊的值，表示“算出来的结果不是一个正常的数”。NaN 不等于任何值，也不等于它自己。

#### **`PartialOrd` 和 `Ord`**
```rust
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Priority(u8);

let high = Priority(1);
let low = Priority(10);
assert!(high < low);  // 数字越小，优先级越高

// 用在集合里
let mut priorities = vec![Priority(5), Priority(1), Priority(8)];
priorities.sort();  // 能这样排序，是因为 Priority 实现了 Ord
```

`PartialOrd` 让你能用 `<`、`>`、`<=`、`>=` 比较大小。`Ord` 的要求更严：任意两个值一定比得出先后，不会出现“说不清谁大”的情况，这叫全序（total ordering）。`sort()` 要排得下去，靠的就是它。例子里的 `Priority` 装着一个 `u8`，注释说“数字越小，优先级越高”，所以 `Priority(1)` 小于 `Priority(10)`，`high < low` 成立。排完以后，`priorities` 里从前往后是 `Priority(1)`、`Priority(5)`、`Priority(8)`。

#### **`Default`**
```rust
#[derive(Debug, Default)]
struct Config {
    debug: bool,           // 默认值是 false
    max_connections: u32,  // 默认值是 0
    timeout: Option<u64>,  // 默认值是 None
}

// 自己手写的 Default 实现
impl Default for Config {
    fn default() -> Self {
        Config {
            debug: false,
            max_connections: 100,  // 自己定的默认值
            timeout: Some(30),     // 自己定的默认值
        }
    }
}

let config = Config::default();
let config = Config { debug: true, ..Default::default() };  // 只改一部分，其余用默认值
```

`Default` 第 11 章讲过：给一种类型定一个默认值。写上 `#[derive(Default)]`，编译器替你生成：每个字段取它那种类型自己的默认值，`bool` 是 `false`，数字是 `0`，`Option<u64>` 是 `None`。不满意这一套，就自己手写 `impl Default for Config`：例子里把最大连接数定成 `100`，超时时间定成 `Some(30)`。最后两行是两种用法。`Config::default()` 拿到一份默认配置。`Config { debug: true, ..Default::default() }` 只把 `debug` 改成 `true`，其余字段照默认值填；`..Default::default()` 读作“没写到的字段，都照默认值抄”。

#### **`From` 和 `Into`**
```rust
struct UserId(u64);
struct UserName(String);

// 实现了 From，Into 就白送了
impl From<u64> for UserId {
    fn from(id: u64) -> Self {
        UserId(id)
    }
}

impl From<String> for UserName {
    fn from(name: String) -> Self {
        UserName(name)
    }
}

impl From<&str> for UserName {
    fn from(name: &str) -> Self {
        UserName(name.to_string())
    }
}

// 用法：
let user_id: UserId = 123u64.into();         // 用的是 Into
let user_id = UserId::from(123u64);          // 用的是 From
let username = UserName::from("alice");      // 从 &str 变成 UserName
let username: UserName = "bob".into();       // 用的是 Into
```

第 11 章讲过：`From` 说“我会从某种类型的值变过来”，`Into` 说“我能变成某种类型”。你只要实现 `From`，`Into` 就白送：写好 `impl From<u64> for UserId`，`123u64.into()` 就能直接用。`UserName` 实现了两个 `From`，所以既能从 `String` 变过来，也能从 `&str` 变过来（后一种要先把手里的文字复制一份：`.to_string()`）。

#### **`TryFrom` 和 `TryInto`**
```rust
use std::convert::TryFrom;

struct PositiveNumber(u32);

#[derive(Debug)]
struct NegativeNumberError;

impl TryFrom<i32> for PositiveNumber {
    type Error = NegativeNumberError;
    
    fn try_from(value: i32) -> Result<Self, Self::Error> {
        if value >= 0 {
            Ok(PositiveNumber(value as u32))
        } else {
            Err(NegativeNumberError)
        }
    }
}

// 用法：
let positive = PositiveNumber::try_from(42)?;     // 结果是 Ok(PositiveNumber(42))
let error = PositiveNumber::try_from(-5);         // 结果是 Err(NegativeNumberError)
```

`TryFrom` 是 `From` 的“试一试”版本，第 11 章提过：转换可能失败。例子里想把一个 `i32` 变成 `PositiveNumber`（正数）：是 0 或正数，就给出 `Ok(...)`；是负数，就给出 `Err(NegativeNumberError)`。`type Error = NegativeNumberError;` 是在告诉 Rust：失败时的错误用哪种类型。`value as u32` 是把 `i32` 直接转成 `u32`；这里能这么转，是因为前面已经确认过 `value` 不是负数。

#### **Serde（用来做序列化）**
```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct User {
    id: u64,
    name: String,
    email: String,
}

// 自动完成 JSON 的序列化和反序列化
let user = User {
    id: 1,
    name: "Alice".to_string(),
    email: "alice@example.com".to_string(),
};

let json = serde_json::to_string(&user)?;
let deserialized: User = serde_json::from_str(&json)?;
```

> **📖 名词解释**
> - **序列化（serialization）和反序列化（deserialization）**：把东西打包成文字或字节，方便保存和运输；拆包还原。
> - **Serde**：Rust 里一个很常用的序列化工具，是一个 crate（包）。你给自己的类型派生 `Serialize` 和 `Deserialize` 这两个 trait，它就替你写好“打包”和“拆包”的代码。
> - **JSON**：一种用大括号、引号来写数据的文本格式，人和程序都容易读。
> - **`serde_json`**：Serde 家族里专门负责 JSON 的 crate。`serde_json::to_string(...)` 把一个值打包成 JSON 文字；`serde_json::from_str(...)` 把 JSON 文字拆包，还原成原来的类型。

写上 `#[derive(Debug, Serialize, Deserialize)]`，`User` 就三样都会了：能调试打印，能打包（`Serialize`），能拆包（`Deserialize`）。`to_string` 那一行把 `user` 打包成一段 JSON 文字，存进 `json`。`from_str` 那一行把它拆包还原：`deserialized: User` 里的 `: User` 是在告诉编译器，要还原成 `User` 类型。两行末尾的 `?` 表示：打包或拆包出了错，就把错误交出去。

### 实现 trait 的检查清单

每造一种新类型，都对照着这张清单想一想：
```rust
#[derive(
    Debug,          // [OK] 总是实现，方便调试
    Clone,          // [OK] 如果这种类型应该可以复制
    PartialEq,      // [OK] 如果这种类型应该可以比较
    Eq,             // [OK] 如果比较满足自反性和传递性
    PartialOrd,     // [OK] 如果这种类型有大小先后
    Ord,            // [OK] 如果顺序是全序
    Hash,           // [OK] 如果这种类型会用作 HashMap 的键
    Default,        // [OK] 如果有一个合理的默认值
)]
struct MyType {
    // 字段……
}

// 下面这几个，考虑自己手写实现：
impl Display for MyType { /* 给人看的表示方式 */ }
impl From<OtherType> for MyType { /* 方便的转换 */ }
impl TryFrom<FallibleType> for MyType { /* 可能失败的转换 */ }
```

清单分两段。上面八个可以派生：把符合你情况的写进 `#[derive(...)]`，编译器替你生成。下面三个要自己手写：`Display`、`From`、`TryFrom`。这段代码只是示意：`MyType`、`OtherType`、`FallibleType` 都是占位的名字，花括号里也只写了注释，没有真正的代码。

### 什么时候不该实现这些 trait

- **带堆数据的类型，不要实现 `Copy`**：比如 `String`、`Vec`、`HashMap`
- **值可能是 NaN 的类型，不要实现 `Eq`**：含有 `f32`/`f64` 的类型
- **没有合理的默认值时，不要实现 `Default`**：比如文件句柄、网络连接
- **复制起来很费事的类型，不要实现 `Clone`**：大的数据结构（可以考虑改用 `Rc<T>`）

> **📖 名词解释**
> - **句柄（handle）**：程序里代表“某个打开的文件”或“某条网络连接”的凭证。文件还没打开、连接还没建立时，没有一个“默认的那一个”可以给。

### 小结：各个 trait 的好处

| trait | 好处 | 什么时候用 |
|-------|---------|-------------|
| `Debug` | `println!("{:?}", value)` | 总是用（少数例外情况除外） |
| `Display` | `println!("{}", value)` | 给用户看的类型 |
| `Clone` | `value.clone()` | 明写“复制一份”说得通的时候 |
| `Copy` | 复制是悄悄进行的 | 小的、简单的类型 |
| `PartialEq` | `==` 和 `!=` 运算符 | 大多数类型 |
| `Eq` | 自反的相等 | 相等关系在数学上站得住脚的时候 |
| `PartialOrd` | `<`, `>`, `<=`, `>=` | 有自然顺序的类型 |
| `Ord` | `sort()`、`BinaryHeap` | 顺序是全序的时候 |
| `Hash` | `HashMap` 的键 | 会用作映射表（map）的键的类型 |
| `Default` | `Default::default()` | 有明显默认值的类型 |
| `From/Into` | 方便的转换 | 常见的类型转换 |
| `TryFrom/TryInto` | 可能失败的转换 | 可能失败的转换 |

> **📖 名词解释**
> - **`sort()`**：给 `Vec` 排序的方法，排完从小到大。
> - **`BinaryHeap`**：标准库里的一种集合，叫二叉堆。你往里放东西，取的时候它总是先交出最大的那一个。它得知道谁大谁小，所以要求里面的类型实现 `Ord`。
> - **`Hash` trait**：一张能力清单，上面只有一件事：“把这个值算成一个数字”（叫哈希值）。`HashMap` 靠它把键换算成存放的位置，所以键的类型必须实现 `Hash`。
> - **自然的顺序（natural ordering）**：这种类型的值天生就有大小先后，比如数字。

----

----
