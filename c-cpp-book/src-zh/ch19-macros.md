## Rust 宏：从预处理器到元编程

> **你将学到什么：** Rust 的宏是怎样工作的，什么时候该用宏而不是函数或泛型，以及它怎样取代 C/C++ 的预处理器。学完这一章，你能写出自己的 `macro_rules!` 宏，也能明白 `#[derive(Debug)]` 在背后做了什么。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **宏**（macro）：会写代码的代码，像印章：编译之前替你盖出一模一样的一段代码。
> - **预处理器**（preprocessor）：C 和 C++ 在正式编译之前先做的一道工序，专门处理以 `#` 开头的指令，比如 `#include` 和 `#define`。它做的是文本替换，也就是“查找并替换”。
> - **声明式宏**（declarative macro）：用 `macro_rules!` 写的宏。你写出规则：“看到这样的代码，就换成那样的代码。”编译器照着规则替换。
> - **过程宏**（procedural macro）：用程序写出来的宏，好比编译时先运行一小段专门写代码的程序。派生宏和属性宏都属于过程宏。
> - **派生宏**（derive macro）：你在类型上面写一行 `#[derive(...)]`，它就自动替你把某些 trait 的实现代码写出来。
> - **属性宏**（attribute macro）：挂在一段代码上的一种“标签”。它能读到这段代码，再生成新的代码。
> - **元编程**（metaprogramming）：让程序替你写程序。宏就是一种元编程。

宏是你学 Rust 时最早碰到的东西之一（第一行代码里就有 `println!("hello")`），可大多数教程都把它留到最后才讲。这一章就来补上这一课。

### 为什么要有宏

先打个比方。

> **💡 生活比喻**
> 函数和泛型像一张印好的表格：格子的数目是定死的，你能做的只是往格子里填东西（泛型多留了几个填“类型”的空格）。你手上的清单有时是 3 行，有时是 10 行，可表格只有那么几个格子，多出来的没处填。
>
> 宏像一枚印章。它在“做饭前看菜谱”的时候（编译期，程序还没跑）就动工：你要 3 行，它就盖出 3 行；你要 10 行，它就盖出 10 行；同一段话要抄 20 遍，它也一口气盖完。
>
> 对应到程序里：印好的表格是函数和泛型——参数有几个，写函数的时候就定下来了；印章是宏——它在编译期生成代码，所以每次生成的代码可以不一样长。

在 Rust 里，大部分“重复利用代码”的事，交给函数和泛型就够了。宏补的是类型系统管不到的那些缺口：

| 需求 | 函数或泛型能做吗？ | 宏能做吗？ | 原因 |
|------|-------------------|--------|-----|
| 算出一个值 | ✅ `fn max<T: Ord>(a: T, b: T) -> T` | — | 类型系统就能办到 |
| 接受个数不定的参数 | ❌ Rust 没有可变参数函数 | ✅ `println!("{} {}", a, b)` | 宏能接受任意个数的记号 |
| 生成重复的 `impl` 块 | ❌ 只靠泛型办不到 | ✅ `macro_rules!` | 宏在编译期生成代码 |
| 在编译期运行代码 | ❌ `const fn` 能做的有限 | ✅ 过程宏 | 完整的 Rust 代码在编译期运行 |
| 有条件地包含代码 | ❌ | ✅ `#[cfg(...)]` | 属性宏控制编译 |

> **📖 名词解释**（上面这张表里的词）
> - **类型系统**（type system）：语言里所有的类型，加上检查类型的规矩。“类型系统管不到”，就是说光靠类型检查办不成这件事。
> - **可变参数函数**（variadic function）：参数个数不固定的函数，想传几个就传几个。C 的 `printf` 就是这种函数，Rust 的普通函数做不到。
> - **记号**（token）：编译器读代码时切出来的最小“积木块”：一个名字、一个数字、一个运算符、一个括号，各算一块。
> - **`impl` 块**：给一个类型实现某个 trait 时写的那段代码，以 `impl` 开头。
> - **`const fn`**（常量函数）：能在编译期就算出结果的函数，但能做的事有限制。
> - **属性**（attribute）：写在 `#[...]` 里、贴在代码前面的标记。`#[cfg(...)]` 的意思是“条件成立，才把后面这段代码编译进去”。

如果你是从 C/C++ 过来的，可以这样想：宏是 *预处理器的唯一正确的替代品*，只不过它处理的是语法树，而不是原始文本。正因为这样，宏是卫生的（hygienic，不会因为不小心而名字冲突），而且认得类型（type-aware）。

> **写给 C 程序员：** Rust 的宏完全取代了 `#define`。Rust 里没有按文本替换的预处理器。预处理器写法和 Rust 写法的完整对照，见[第 18 章](ch18-cpp-rust-semantic-deep-dives.md)。

> **📖 名词解释**
> - **语法树**（syntax tree）：编译器读懂代码以后画出的一张结构图，形状像一棵树：树根是整个程序，一层层往下分，直到每一条语句、每一个名字。
> - **卫生的**（hygienic）：说宏“卫生”，意思是宏里面起的名字和外面代码里的名字互不打架，不会因为重名而用错。

---

## 用 `macro_rules!` 写声明式宏 {#declarative-macros-with-macro_rules}

声明式宏（declarative macro，也叫“按示例定义的宏”，macros by example）是 Rust 里最常见的一种宏。它用的是对语法的模式匹配，和你用 `match` 去匹配值是一个道理。

先打个比方。

> **💡 生活比喻**
> 把 `macro_rules!` 想成一盒配套的“样张和印章”。每一条规则有两半：左半是一张样张，写着“调用的时候可以长这样”；右半是一枚印章，写着“对上了，就盖出这样的代码”。你调用宏的时候，编译器拿你写的这一行去和样张一张张比，对上哪一张，就盖哪一枚章。
>
> 对应到程序里：样张是 `=>` 左边括号里的**样式**（pattern）；印章是 `=>` 右边花括号里的代码；“拿去一张张比”就是模式匹配——第 6 章的 `match` 是拿值去比，这里是拿代码的写法去比。

### 基本写法

```rust
macro_rules! say_hello {
    () => {
        println!("Hello!");
    };
}

fn main() {
    say_hello!();  // 展开后就是：println!("Hello!");
}
```

拆开看：`macro_rules!` 后面是宏的名字 `say_hello`。大括号里是规则，一条规则用 `=>` 分成两半：左边括号里的 `()` 是样式，表示“调用时什么都不带”；右边花括号里是对上以后要换成的代码。

名字后面那个 `!`，就是在告诉你（也告诉编译器）：这是一次宏调用。

> **📖 名词解释**
> - **宏调用**（invocation）：用一次宏。写法是“宏的名字，加 `!`，再加括号里的内容”。
> - **展开**（expansion）：把宏调用换成真正的代码的那一步。换出来的代码，就叫“宏展开出来的代码”。

### 带参数的模式匹配

> **📖 名词解释**
> - **记号树**（token tree）：记号按括号套起来的“套娃”。一个单独的记号，算一棵记号树；一对括号连同里面的全部内容，也算一棵记号树，里面还可以再套小的括号。大块里套着小块，像一棵倒过来的树，所以叫“树”。
> - **片段说明符**（fragment specifier）：`$x:expr` 冒号后面的那个词，比如 `expr`。它规定“这个空格里只能填哪一类代码”。填进来的那段代码，叫片段（fragment）。

宏用片段说明符去匹配*记号树*：

```rust
macro_rules! greet {
    // 样式 1：不带参数
    () => {
        println!("Hello, world!");
    };
    // 样式 2：带一个表达式参数
    ($name:expr) => {
        println!("Hello, {}!", $name);
    };
}

fn main() {
    greet!();           // "Hello, world!"
    greet!("Rust");     // "Hello, Rust!"
}
```

两行调用各有对得上的样式：`greet!()` 什么都不带，对上样式 1；`greet!("Rust")` 带了一个表达式，对上样式 2——`$name` 这个空格里填进去的是 `"Rust"`，右边代码里的 `$name` 也就都换成 `"Rust"`。

#### 片段说明符速查表

| 说明符 | 能匹配什么 | 例子 |
|---------|---------|---------|
| `$x:expr` | 任意表达式 | `42`、`a + b`、`foo()` |
| `$x:ty` | 一个类型 | `i32`、`Vec<String>`、`&str` |
| `$x:ident` | 一个标识符 | `foo`、`my_var` |
| `$x:pat` | 一个模式 | `Some(x)`、`_`、`(a, b)` |
| `$x:stmt` | 一条语句 | `let x = 5;` |
| `$x:block` | 一个块 | `{ println!("hi"); 42 }` |
| `$x:literal` | 一个字面量 | `42`、`"hello"`、`true` |
| `$x:tt` | 一个单独的记号树 | 什么都行——它是“万能牌” |
| `$x:item` | 一个项（item，比如函数、结构体、`impl` 块等） | `fn foo() {}` |

> **📖 名词解释**（上面这张表里的词）
> - **表达式**（expression）：能算出一个值的代码，比如 `42`、`a + b`。
> - **类型**（type）：数据的种类，比如 `i32`（一种整数）、`&str`（一段文字）。
> - **标识符**（identifier）：代码里给变量、函数、类型起的名字，比如 `my_var`、`foo`。
> - **模式**（pattern）：第 6 章学过的“样子”，比如 `Some(x)`、`_`。`match` 靠它认出一个值是哪种情况。
> - **语句**（statement）：只是“做一件事”的代码，不交出任何值。
> - **块**（block）：用一对花括号 `{}` 括起来的几行代码。
> - **字面量**（literal）：直接写在代码里的值，比如 `42`、`"hello"`、`true`。
> - **项**（item）：可以放在模块里的“一件东西”，比如一个函数、一个结构体、一个 `impl` 块。
> - **万能牌**：扑克里可以当任何牌用的那一张。`tt` 什么都匹配，所以表里这么叫它。

### 重复——最厉害的本领

先打个比方。

> **💡 生活比喻**
> 想一张点名表：左边一栏是名字，名字有几个事先说不准，可能是 3 个，也可能是 10 个。规矩只有一条：左边有几个名字，右边一栏就照着抄几遍同一句话，一人一句。
>
> 对应到程序里：左边一栏是调用时写进去的 `1, 2, 3, 4, 5`；那句话是 `v.push($element);`。`$( ... ),*` 说的是“名字可以有很多个，中间用逗号隔开”；`$( ... )*` 说的是“有几个，就抄几句”。

C/C++ 的宏不会“循环”。Rust 的宏能把一段样式重复任意多遍：

```rust
macro_rules! make_vec {
    // 匹配零个或更多个用逗号隔开的表达式
    ( $( $element:expr ),* ) => {
        {
            let mut v = Vec::new();
            $( v.push($element); )*  // 每匹配到一个元素，就重复一遍
            v
        }
    };
}

fn main() {
    let v = make_vec![1, 2, 3, 4, 5];
    println!("{v:?}");  // [1, 2, 3, 4, 5]
}
```

样式里的 `$( ... ),*`，意思是“这个样式匹配零次或更多次，每次之间用逗号隔开”。展开出来的代码里的 `$( ... )*`，则是每匹配到一次，就把里面的内容重复一遍。

拿 `make_vec![1, 2, 3, 4, 5]` 来说：左边对上了 5 个表达式，右边就生成 5 句 `v.push(...)`。所以它相当于先新建一个 `Vec`，再把 1 到 5 依次放进去。

> **标准库里的 `vec![]` 正是这样实现的。** 它真正的源代码是：
> ```rust
> macro_rules! vec {
>     () => { Vec::new() };
>     ($elem:expr; $n:expr) => { vec::from_elem($elem, $n) };
>     ($($x:expr),+ $(,)?) => { <[_]>::into_vec(Box::new([$($x),+])) };
> }
> ```
> 末尾的 `$(,)?` 允许带一个可选的尾随逗号。

这段源代码有三条规则，调用时对上哪条，就按哪条展开：

- `vec![]`：什么都不带，得到一个空的 `Vec`。
- `vec![x; n]`：一个值、一个分号、一个数，得到 `n` 个 `x`。
- `vec![a, b, c]`：一个或更多个用逗号隔开的值，末尾的逗号可写可不写，得到装着这些值的 `Vec`。

> **📖 名词解释**
> - **尾随逗号**（trailing comma）：列表最后一项后面再多写的一个逗号。`$(,)?` 的意思是“逗号出现零次或一次”，所以写不写都行。

#### 重复运算符

| 运算符 | 意思 | 例子 |
|----------|---------|---------|
| `$( ... )*` | 零次或更多次 | `vec![]`、`vec![1]`、`vec![1, 2, 3]` |
| `$( ... )+` | 一次或更多次 | 至少要有一个元素 |
| `$( ... )?` | 零次或一次 | 可选的元素 |

### 实战例子：用 `hashmap!` 构造 `HashMap`

标准库里有 `vec![]`，却没有 `hashmap!{}`。我们自己来写一个：

```rust
macro_rules! hashmap {
    ( $( $key:expr => $value:expr ),* $(,)? ) => {
        {
            let mut map = std::collections::HashMap::new();
            $( map.insert($key, $value); )*
            map
        }
    };
}

fn main() {
    let scores = hashmap! {
        "Alice" => 95,
        "Bob" => 87,
        "Carol" => 92,  // 多写一个尾随逗号也没问题，多亏了 $(,)?
    };
    println!("{scores:?}");
}
```

这个宏的样式是：零个或更多个用 `=>` 连起来的“键、值”对，中间用逗号隔开，末尾可以多一个逗号。每匹配到一对，就生成一句 `map.insert($key, $value);`。所以 `scores` 就是一本现成的 `HashMap`（第 5 章学过的“按键查值”登记册），里面是三对成绩：`"Alice"` 对应 95，`"Bob"` 对应 87，`"Carol"` 对应 92。

### 实战例子：诊断检查宏

> **📖 名词解释**
> - **嵌入式**（embedded）：藏在各种设备里面、专门控制这台设备的程序，比如洗衣机、汽车里的控制芯片上跑的程序。
> - **诊断**（diagnostics）：程序给自己做“体检”：检查温度、电压这些状况，不对就报告出来。
> - **`thiserror`**：一个专门帮 Rust 程序定义错误类型的 crate（包，第 9 章讲过）。`use thiserror::Error;` 是把它提供的派生宏拿进来用。

下面这个写法，在嵌入式和诊断代码里很常见——先检查一个条件，不通过就返回一个错误：

```rust
use thiserror::Error;

#[derive(Error, Debug)]
enum DiagError {
    #[error("Check failed: {0}")]
    CheckFailed(String),
}

macro_rules! diag_check {
    ($cond:expr, $msg:expr) => {
        if !($cond) {
            return Err(DiagError::CheckFailed($msg.to_string()));
        }
    };
}

fn run_diagnostics(temp: f64, voltage: f64) -> Result<(), DiagError> {
    diag_check!(temp < 85.0, "GPU too hot");
    diag_check!(voltage > 0.8, "Rail voltage too low");
    diag_check!(voltage < 1.5, "Rail voltage too high");
    println!("All checks passed");
    Ok(())
}
```

这段代码没有注释，在这里说一遍它的意思：

- `DiagError` 是自己定义的错误类型，是一个“多选一”的盒子，现在只有一种情况：`CheckFailed(String)`，意思是“检查没通过”，里面装着一段说明文字。
- `#[derive(Error, Debug)]` 让 `thiserror` 替 `DiagError` 自动写好 `Error` 和 `Debug` 两个 trait 的实现。`#[error("Check failed: {0}")]` 规定这个错误显示出来时长什么样：先写 `Check failed: `（检查失败：），再在 `{0}` 的位置填上盒子里装的那段文字。
- `diag_check!` 带两个参数：一个条件，一段说明。条件不成立（`!($cond)`），它就让所在的函数返回 `Err(...)`，里面是 `CheckFailed`，装着那段说明。
- `run_diagnostics` 检查了三次。温度 `temp` 必须低于 85.0，否则报 `"GPU too hot"`（GPU 太热了）。电压 `voltage` 必须在 0.8 和 1.5 之间：不大于 0.8，就报 `"Rail voltage too low"`（供电电压太低）；不小于 1.5，就报 `"Rail voltage too high"`（供电电压太高）。
- 三次都通过，就打印 `"All checks passed"`（所有检查都通过了），然后返回 `Ok(())`，表示成功，不带任何结果值。

> **和 C/C++ 对比：**
> ```c
> // C 预处理器 —— 纯文本替换，没有类型安全，也不卫生
> #define DIAG_CHECK(cond, msg) \
>     do { if (!(cond)) { log_error(msg); return -1; } } while(0)
> ```
> Rust 版本返回的是正规的 `Result` 类型，没有重复求值的风险，而且编译器会检查 `$cond` 确实是一个 `bool` 表达式。

C 版本的意思是：条件 `cond` 不成立，就记一条错误日志（`log_error(msg)`），然后让所在的函数返回 `-1`。

> **📖 名词解释**
> - **`do { ... } while(0)`**：C 宏里的一种固定写法，把好几条语句包成一条，这样宏后面接分号也不会出问题。
> - **`Result`**：一次操作的成功或失败：成功是 `Ok`，失败是 `Err`。
> - **重复求值**（double evaluation）：一个表达式被算了两遍甚至更多遍。

### 卫生：为什么 Rust 的宏是安全的

先打个比方。

> **💡 生活比喻**
> 学校里有两个同学都叫“李明”，一个在三班，一个在五班。教导处（编译器）手里有分班的名单，所以三班的李明考了多少分，绝不会记到五班的李明头上。名字一样不要紧，名单上他们本来就是两个人。
>
> C 的预处理器没有名单，它只会“查找并替换”：把宏里的名字原样贴进你的代码。两个同名的 `x` 贴到同一张纸上，就成了同一个 `x`。
>
> 对应到程序里：两个李明是宏里的 `x` 和调用方的 `x`；“分班名单”就是卫生（hygiene）这条规矩——宏展开出来的代码里新起的名字，只算宏自己的，不和外面的名字混在一起。

C/C++ 宏的 bug，常常出在名字冲突上：

```c
// C：危险 —— 这里的 `x` 可能遮住调用方的 `x`
#define SQUARE(x) ((x) * (x))
int x = 5;
int result = SQUARE(x++);  // UB（未定义行为）：x 被加了两次！
```

这段 C 代码里，`SQUARE` 是用 `#define` 写的宏。调用 `SQUARE(x++)` 的时候，预处理器照字面把它换成 `((x++) * (x++))`：`x++` 出现了两回，`x` 就被加了两回。注释还提醒了另一种危险：宏里的 `x` 和调用方的 `x` 同名，宏里的 `x` 可能遮住调用方的 `x`。

> **📖 名词解释**
> - **名字冲突**（name collision）：两个不同的东西用了同一个名字，结果用错了人。
> - **遮蔽**（shadow）：两个东西同名，一个把另一个挡住，你再按这个名字去找，找到的是挡在前面的那一个。
> - **未定义行为**（undefined behavior，简称 UB）：语言的规矩没有说明“这时会发生什么”的情况。程序可能崩溃，可能悄悄算错，也可能看起来一切正常——谁都说不准。

Rust 的宏是**卫生的**（hygienic）——宏里面创建的变量，不会“漏”到外面去：

```rust
macro_rules! make_x {
    () => {
        let x = 42;  // 这个 `x` 只在宏展开出来的代码里有效
    };
}

fn main() {
    let x = 10;
    make_x!();
    println!("{x}");  // 打印 10，不是 42 —— 卫生这条规矩防止了名字冲突
}
```

宏里的 `x` 和调用方的 `x`，名字虽然一样，编译器却把它们当成两个不同的变量。**用 C 的预处理器，这一点是办不到的。**

---

## 标准库里常用的宏 {#common-standard-library-macros}

这些宏从第 1 章起你就在用了。下面说说它们实际上各做了什么：

| 宏 | 它做什么 | 展开成什么（简化过的） |
|-------|-------------|------------------------|
| `println!("{}", x)` | 把值格式化后打印到标准输出，末尾加一个换行 | `std::io::_print(format_args!(...))` |
| `eprintln!("{}", x)` | 打印到标准错误，末尾加一个换行 | 和上面一样，只是打印到标准错误 |
| `format!("{}", x)` | 把值格式化，装进一个 `String` | 分配一块内存，返回一个 `String` |
| `vec![1, 2, 3]` | 创建一个装着这些元素的 `Vec` | `Vec::from([1, 2, 3])`（大致如此） |
| `todo!()` | 标记还没写完的代码 | `panic!("not yet implemented")` |
| `unimplemented!()` | 标记故意不实现的代码 | `panic!("not implemented")` |
| `unreachable!()` | 标记编译器没法证明“到不了”的代码 | `panic!("unreachable")` |
| `assert!(cond)` | 条件为假就 panic | `if !cond { panic!(...) }` |
| `assert_eq!(a, b)` | 两个值不相等就 panic | 失败时把两个值都显示出来 |
| `dbg!(expr)` | 把表达式和它的值打印到标准错误，再返回这个值 | `eprintln!("[file:line] expr = {:#?}", &expr); expr` |
| `include_str!("file.txt")` | 在编译期把文件内容嵌进程序，当作一个 `&str` | 编译期间读取文件 |
| `include_bytes!("data.bin")` | 在编译期把文件内容嵌进程序，当作一个 `&[u8]` | 编译期间读取文件 |
| `cfg!(condition)` | 把编译期的条件变成一个 `bool` 值 | 根据目标（target）给出 `true` 或 `false` |
| `env!("VAR")` | 在编译期读取环境变量 | 没设置就编译失败 |
| `concat!("a", "b")` | 在编译期把几个字面量拼接起来 | `"ab"` |

> **📖 名词解释**（上面这张表里的词）
> - **标准输出**（stdout）和**标准错误**（stderr）：程序往外打印的两条通道。标准输出走的是程序正常的结果；标准错误走的是报错、调试信息这类“题外话”。平时两条都连着屏幕，但它们可以分别引到别处，所以走标准错误的调试信息不会和程序的结果混在一起。
> - **格式化**（format）：把值填进文字里的空位，排成一句完整的话。
> - **分配**（allocate）：在“仓库”（堆）里申请一块地方放数据。
> - **panic**：Rust 程序报错并停下的一种方式。
> - **嵌入**（embed）：把文件的内容直接放进编译好的程序里，程序运行时就不用再去读这个文件。
> - **`&str` 和 `&[u8]`**：借来用的一段文字；借来用的一串字节（`u8` 是 0 到 255 的整数）。
> - **目标**（target）：程序将来要运行的那种机器和系统。
> - **环境变量**（environment variable）：操作系统给程序留的一张便签，每条有一个名字和一段文字。`env!("VAR")` 就是按名字 `VAR` 去读这张便签。
> - **拼接**（concatenate）：把几段文字首尾接起来，变成一段。

### `dbg!`：你天天都要用的调试宏

先打个比方。

> **💡 生活比喻**
> 做实验的时候，你在草稿纸边上顺手记一笔：“第 3 步，读数是 42。”便签只是记下来给你自己看，实验本身照常往下做，读数原样传给下一步。
>
> 对应到程序里：草稿纸是标准错误；记下的那一笔是“哪个文件第几行、表达式长什么样、算出来是多少”；“读数原样传给下一步”，就是 `dbg!` 把值原样返回。

```rust
fn factorial(n: u32) -> u32 {
    if dbg!(n <= 1) {     // 打印：[src/main.rs:2] n <= 1 = false
        dbg!(1)           // 打印：[src/main.rs:3] 1 = 1
    } else {
        dbg!(n * factorial(n - 1))  // 打印中间的值
    }
}

fn main() {
    dbg!(factorial(4));   // 打印所有递归调用，并带上文件名和行号
}
```

`factorial` 是算阶乘的函数：阶乘就是从 1 乘到 `n`，比如 4 的阶乘是 4 × 3 × 2 × 1。它用的是递归，也就是函数自己调用自己。注释里的 `[src/main.rs:2]` 是文件名加行号，意思是“在 `src` 文件夹里 `main.rs` 的第 2 行”。

`dbg!` 会把它包住的那个值原样返回，所以你可以把它插在任何地方，程序的行为不会变。它打印到标准错误（stderr），不打印到标准输出（stdout），所以不会搅乱程序正常的输出。**提交代码之前，把所有 `dbg!` 调用都删掉。**

### 格式化字符串的写法

> **📖 名词解释**
> - **格式化字符串**（format string）：一句带着“空位”的文字模板。花括号 `{}` 就是空位，意思是“这里填一个值”。
> - **`write!`**：同一类宏。它把格式化好的文字写进你指定的地方，不打印出来。
> - **浮点数**（floating point）：带小数点的数，比如 `3.14159`。
> - **十六进制**（hex）和**二进制**（binary）：两种记数法。二进制只用 0 和 1；十六进制用 0 到 9 和 a 到 f。开头的 `0x`、`0b` 是前缀，用来说明这是哪一种记数法。

`println!`、`format!`、`eprintln!`、`write!` 用的都是同一套格式化机制，所以把它们合在一起，给你一张速查表：

```rust
let name = "sensor";
let value = 3.14159;
let count = 42;

println!("{name}");                    // 直接写变量名（需要 Rust 1.58 及以上版本）
println!("{}", name);                  // 按位置
println!("{value:.2}");                // 保留 2 位小数："3.14"
println!("{count:>10}");               // 右对齐，总宽度 10："        42"
println!("{count:0>10}");              // 前面补 0："0000000042"
println!("{count:#06x}");              // 十六进制，带前缀："0x002a"
println!("{count:#010b}");             // 二进制，带前缀："0b00101010"
println!("{value:?}");                 // Debug 格式
println!("{value:#?}");                // 带缩进、排好版的 Debug 格式
```

读法：花括号里先写要填的变量，冒号后面是对这个值的各种要求——保留几位小数、总共占多宽、靠左还是靠右。`?` 表示用 Debug 格式打印，`#?` 是带缩进、更好看的 Debug 格式。

> **写给 C 程序员：** 可以把它看成类型安全的 `printf`——编译器会检查 `{:.2}` 用在浮点数上，而不是用在字符串上。不会再有 `%s`/`%d` 这类格式对不上的 bug。
>
> **写给 C++ 程序员：** 原来要写 `std::cout << std::fixed << std::setprecision(2) << value`，现在换成一条读得懂的格式化字符串就行。

> **📖 名词解释**
> - **`printf`**：C 的打印函数。`%s`、`%d` 是它格式里的占位符，分别表示“这里填一个字符串”“这里填一个整数”。占位符和实际传进去的值对不上，就是“格式不匹配”的 bug。
> - **`std::cout`、`std::fixed`、`std::setprecision(2)`**：C++ 打印时用的写法。`std::fixed` 和 `std::setprecision(2)` 合起来的意思是“用固定的小数点写法，保留 2 位小数”。

---

## 派生宏 {#derive-macros}

先打个比方。

> **💡 生活比喻**
> trait 是一张空白表格（能力清单），实现一个 trait，就是把这张表填好。派生宏像窗口里的办事员：你在结构体上方写一行 `#[derive(Debug)]`，等于递上一张申请单，写着“请照这个结构体的字段，替我把 Debug 这张表填好”。办事员有固定的填法，看一眼你有哪些字段，几笔就把表填好了。
>
> 对应到程序里：空白表格是 `Debug` trait；申请单是 `#[derive(Debug)]`；填好的表格是那段 `impl` 块；办事员就是派生宏——它是一段在编译期运行的程序，所以属于过程宏。

这本书里几乎每个结构体上面，你都见过 `#[derive(...)]`：

```rust
#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}
```

`#[derive(Debug)]` 是一个**派生宏**（derive macro）——一种特殊的过程宏（procedural macro），能自动生成 trait 的实现。下面是它生成出来的东西（简化过的）：

```rust
// 下面这些，就是 #[derive(Debug)] 为 Point 生成的代码：
impl std::fmt::Debug for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Point")
            .field("x", &self.x)
            .field("y", &self.y)
            .finish()
    }
}
```

`impl std::fmt::Debug for Point` 的意思是“给 `Point` 实现 `Debug`”。里面真正干活的是 `fmt` 方法：`f.debug_struct("Point")` 开一张写着“Point”的单子，`.field("x", &self.x)` 往上面填一项“x 是多少”，再填 y，`.finish()` 交单。打印一个 `Point` 的时候，走的就是这段代码。

要是没有 `#[derive(Debug)]`，每个结构体你都得手写一遍这个 `impl` 块。

### 常用的可派生 trait

| 派生它 | 它生成什么 | 什么时候用 |
|--------|-------------------|-------------|
| `Debug` | `{:?}` 格式化的实现 | 几乎总是要用——有了它才能打印出来调试 |
| `Clone` | `.clone()` 方法 | 需要复制一份值的时候 |
| `Copy` | 赋值时自动复制一份 | 小的、只放在栈上的类型（整数、`[f64; 3]`） |
| `PartialEq` / `Eq` | `==` 和 `!=` 运算符 | 需要判断相不相等的时候 |
| `PartialOrd` / `Ord` | `<`、`>`、`<=`、`>=` 运算符 | 需要比较大小的时候 |
| `Hash` | 供 `HashMap`/`HashSet` 的键做哈希 | 当作映射的键来用的类型 |
| `Default` | `Type::default()` 构造器 | 有合理的零值或空值的类型 |
| `serde::Serialize` / `Deserialize` | JSON、TOML 等格式的序列化 | 要跨过 API 边界传来传去的数据类型 |

> **📖 名词解释**（上面这张表里的词）
> - **`Clone` 和 `Copy`**：会 `Clone` 的类型能复制出一份新的；会 `Copy` 的类型很小，赋值或传值时自动复制一份，原来的还能用。
> - **`PartialEq` / `Eq`**：判断“相不相等”的清单，`==` 和 `!=` 靠它们工作。
> - **`PartialOrd` / `Ord`**：比较大小顺序的清单，`<`、`>`、`<=`、`>=` 靠它们工作。
> - **`Hash`**：把一个值算成一个数字（哈希值）。`HashMap` 和 `HashSet` 靠它算出该把键放在哪个位置。`HashSet` 是“只记钥匙、不存东西”的登记册，只回答“这个值在不在里面”。
> - **映射**（map）：“按键查值”的登记册，比如 `HashMap`。
> - **构造器**（constructor）：造出一个值时调用的函数。`Type::default()` 就是“造一个这种类型的默认值”。
> - **`serde::Serialize` / `Deserialize`**：序列化工具 `serde` 提供的两张清单：把数据打包成文字叫序列化（serialize），拆包还原叫反序列化（deserialize）。
> - **JSON 和 TOML**：两种常用的文字格式。JSON 常用来在网上传数据，TOML 常用来写配置文件（`Cargo.toml` 就是）。
> - **API 边界**：你的程序和别的程序“交接”的地方，比如你把数据发给网上的另一个服务，或者从那里收数据。跨过这道边界，数据要先变成双方约定好的文字格式。

### 该不该派生：一张决策树

```text
Should I derive it?
  │
  ├── Does my type contain only types that implement the trait?
  │     ├── Yes → #[derive] will work
  │     └── No  → Write a manual impl (or skip it)
  │
  └── Will users of my type reasonably expect this behavior?
        ├── Yes → Derive it (Debug, Clone, PartialEq are almost always reasonable)
        └── No  → Don't derive (e.g., don't derive Copy for a type with a file handle)
```

这个代码块是 `text` 类型的，按规定不能改，所以保留英文，在这里用中文说一遍。它是一棵决策树：从最上面的问题出发，每个问题答“是”走一根杈，答“否”走另一根杈，走到头就是结论。

- 最上面的问题：我应该派生它吗？
  - 第一问：我的类型里，是不是只包含实现了这个 trait 的类型？
    - 是 → `#[derive]` 能用。
    - 否 → 手写一个 `impl`（或者干脆不派生）。
  - 第二问：用我这个类型的人，会不会合理地期望它有这种行为？
    - 是 → 派生它（`Debug`、`Clone`、`PartialEq` 几乎总是合理的）。
    - 否 → 不要派生（比如，带着文件句柄的类型就不要派生 `Copy`）。

> **📖 名词解释**
> - **决策树**（decision tree）：把一连串“是/否”的问题画成一棵倒过来的树：从上往下，每个问题分出两根杈，走到头就是答案。
> - **文件句柄**（file handle）：程序打开一个文件以后拿到的“取货凭证”，凭它才能读写这个文件。

> **和 C++ 对比：** `#[derive(Clone)]` 就像自动生成一个正确的复制构造函数（copy constructor）。`#[derive(PartialEq)]` 就像自动生成一个逐个字段比较的 `operator==`——这样的事，C++20 的 `= default` 飞船运算符（spaceship operator）总算也做到了。

> **📖 名词解释**
> - **复制构造函数**（copy constructor）：C++ 里用一个对象复制出另一个对象时调用的特殊函数。
> - **`operator==`**：C++ 里规定 `==` 该怎样比较两个对象的函数。
> - **飞船运算符**（spaceship operator）：C++20 新加的比较运算符 `operator<=>`。写成 `= default`，就是让编译器按字段逐个自动比较，不用自己手写。

---

## 属性宏（attribute 宏） {#attribute-macros}

先打个比方。

> **💡 生活比喻**
> 属性像贴在代码上的小标签，是写给编译器看的。有的标签只是嘱咐一句，比如“这段代码没用上，别为它唠叨”，编译器照着办就行。属性宏是另一种标签：它会把贴着自己的那样东西拿去改写一遍，改完了再拿出来用。
>
> 对应到程序里：标签是属性；贴着标签的那样东西是项（item），也就是函数、结构体这样一块一块有名字的代码；看标签的是编译器；“拿去改写”就是属性宏改写贴着它的项。

属性宏会改写它所贴着的项。你已经用过好几个了：

```rust
#[test]                    // 把一个函数标记为测试
fn test_addition() {
    assert_eq!(2 + 2, 4);
}

#[cfg(target_os = "linux")] // 有条件地编入这个函数
fn linux_only() { /* ... */ }

#[derive(Debug)]            // 生成 Debug 的实现
struct MyType { /* ... */ }

#[allow(dead_code)]         // 压掉一条编译器警告
fn unused_helper() { /* ... */ }

#[must_use]                 // 返回值被丢掉没人用时发出警告
fn compute_checksum(data: &[u8]) -> u32 { /* ... */ }
```

> **📖 名词解释**
> - **属性（attribute）**：本章前半讲过，写在 `#[...]` 里、贴在代码前面的标记。第 18 章用过的 `#[cfg(...)]` 就是其中一种。
> - **`#[cfg(target_os = "linux")]`**：条件编译。只有目标操作系统是 Linux 时，才把这个函数编译进程序。`target_os` 第 18 章讲过。
> - **`#[derive(Debug)]`**：派生宏（derive macro），本章前半讲过。它替你写好 `Debug` 这张清单的实现，于是这个结构体可以用 `{:?}` 打印出来看。
> - **`#[allow(dead_code)]`**：`allow` 是“放行”。`dead_code` 是一条代码检查（lint），专管“写了却没人用”的代码。加上这个属性，编译器就不再为这件事发出警告。
> - **`#[must_use]`**：意思是“返回值必须用上”。谁调用了这个函数，却把返回值扔掉不管，编译器就发出警告。
> - **校验和（checksum）**：根据一串数据算出来的一个数，用来核对数据有没有出错。`compute_checksum` 就是“计算校验和”：它收进来一串字节 `&[u8]`，交出一个 `u32` 整数。

常见的内置属性：

| 属性 | 用途 |
|-----------|---------|
| `#[test]` | 标记为测试函数 |
| `#[cfg(...)]` | 条件编译 |
| `#[derive(...)]` | 自动生成 trait 的实现 |
| `#[allow(...)]` / `#[deny(...)]` / `#[warn(...)]` | 控制代码检查（lint）的级别 |
| `#[must_use]` | 返回值没被使用时发出警告 |
| `#[inline]` / `#[inline(always)]` | 提示编译器内联这个函数 |
| `#[repr(C)]` | 采用和 C 兼容的内存布局（给 FFI 用） |
| `#[no_mangle]` | 不改编符号名（给 FFI 用） |
| `#[deprecated]` | 标记为已弃用，可以附带一条消息 |

> **📖 名词解释**（上面这张表里的词）
> - **内置（built-in）**：Rust 编译器自带的，不用另外引入 crate，也不用自己写。
> - **lint 的级别**：lint（代码检查）是编译器对代码做的一类类检查，每条检查都有名字，比如上面的 `dead_code`。`#[warn(...)]` 是“查出来就警告”；`#[deny(...)]` 是“查出来就当错误，不肯编译”；`#[allow(...)]` 是“这一项不吭声”。
> - **内联（inline）**：第 10 章讲过。编译的时候，编译器把被调用函数的代码直接展开写在调用它的地方，省掉一次“跳过去再跳回来”的功夫。`#[inline]` 是提示编译器这样做；`always` 的意思是“总是”。
> - **内存布局（memory layout）**：一个结构体的各个字段在内存里怎么摆：谁在前、谁在后、各占多少空间。`#[repr(C)]` 让结构体按 C 语言的规矩来摆。
> - **FFI（外部函数接口）**：让 Rust 代码和 C 等别的语言写的代码互相调用。第 14 章专门讲它。
> - **符号名和改编名字（symbol name、name mangling）**：函数、变量在编译出来的程序里用的名字，叫符号名。编译器通常会按自己的规则给这个名字添上一些记号，让它变样，这叫改编。`no mangle` 的意思是“不改编”，函数保留你写的那个名字。
> - **已弃用（deprecated）**：过时了，不建议再用。标记的时候可以附带一条消息，说明原因。

> **写给 C/C++ 程序员：** 属性代替了 C/C++ 里好几种东西混在一起的用法：预处理指令（`#pragma`、`__attribute__((...))`），还有各家编译器自己的扩展写法。属性是 Rust 语言语法的一部分，不是事后硬加上去的扩展。

> **📖 名词解释**
> - **预处理指令**：C/C++ 里以 `#` 开头的那类指令，比如 `#define`。`#pragma` 是其中一种，用来给编译器下一条特别的指示。
> - **`__attribute__((...))`**：C/C++ 里给函数、变量加上额外属性的一种写法，GCC、Clang 这些编译器支持它。
> - **编译器专属扩展**（compiler-specific extension）：某一家编译器自己加的功能，换一家编译器不一定认得。

---

## 过程宏（procedural 宏）：先讲个大概 {#procedural-macros-conceptual-overview}

先打个比方。

> **💡 生活比喻**
> 本章前半说过，`macro_rules!` 像一盒配套的“样张和印章”：样式是刻好的，对上哪张样张，就盖出哪段代码。过程宏换了做法：更像请来一位会写代码的帮手。编译的时候，编译器把你写的内容交给他，他当场读一遍，再写出一段新的代码交回去。本章前半那个“窗口里的办事员”（派生宏），就是这位帮手的一种。
>
> 请帮手有三种请法。第一种，像用印章那样直接喊他的名字，把括号里的内容交给他；第二种，在结构体上贴张条子，请他照着结构体的定义，替你把某张能力清单的实现写好；第三种，在一段代码上贴张条子，请他把这段代码改写一遍。
>
> 对应到程序里：样张和印章是 `macro_rules!`；帮手是一个单独的 Rust 程序，叫过程宏；三种请法就是函数式、派生、属性这三种过程宏。帮手能看懂内容再动手，所以比印章能干；可请一位帮手，总比刻一枚印章麻烦。

过程宏（procedural macro，常简称 proc macro）是用 Rust 单独写出来的程序。它们在编译的时候运行，替你生成代码。它们比 `macro_rules!` 更强大，可是也更复杂。

过程宏有三种：

| 种类 | 写法 | 例子 | 它做什么 |
|------|--------|---------|-------------|
| **函数式** | `my_macro!(...)` | `sql!(SELECT * FROM users)` | 解析自定义的语法，生成 Rust 代码 |
| **派生** | `#[derive(MyTrait)]` | `#[derive(Serialize)]` | 根据结构体的定义，生成 trait 的实现 |
| **属性** | `#[my_attr]` | `#[tokio::main]`、`#[instrument]` | 改写被标注的那个项 |

> **📖 名词解释**（上面这张表里的词）
> - **`my_macro!`、`MyTrait`、`my_attr`**：举例用的占位名字，不是真有这些东西。
> - **`sql!(SELECT * FROM users)`**：设想中的一个函数式宏。括号里写的不是 Rust，而是 SQL，一种查数据库用的语言；这句话的意思是“把 users 这张表里的内容全查出来”。
> - **`#[tokio::main]` 和 `#[instrument]`**：两个真实的属性宏，下面会讲到 `#[tokio::main]`。

### 你已经用过过程宏了

- 来自 `thiserror` 的 `#[derive(Error)]` —— 为错误枚举生成 `Display` 和 `From` 的实现
- 来自 `serde` 的 `#[derive(Serialize, Deserialize)]` —— 生成序列化代码
- `#[tokio::main]` —— 把 `async fn main()` 改写成“先搭好运行时，再用 `block_on` 跑起来”的代码
- `#[test]` —— 由测试框架（test harness）登记的内置过程宏

> **📖 名词解释**
> - **`thiserror`**：一个专门帮 Rust 程序定义错误类型的 crate（包），第 9 章讲过。
> - **错误枚举**：拿枚举来表示的错误类型，每个变体是一种错误。
> - **`Display`**：标准库里管“怎样把值变成给人看的文字”的清单，`println!` 里的 `{}` 就是照着它来打印的。
> - **`From`**：第 11 章讲的一张清单，规定“怎样从另一种类型的值，变出我这个类型的值”。
> - **`serde` 和 `Serialize` / `Deserialize`**：本章前半的表里见过。`serde` 是序列化工具，`Serialize` 和 `Deserialize` 是它提供的两张清单：把数据打包成文字叫序列化，拆包还原叫反序列化。
> - **`tokio`**：Rust 里很常用的异步运行时（runtime）库。运行时是负责安排、推动异步任务的一整套后台程序。
> - **`async fn main()` 和 `block_on`**：`async fn main()` 是把 `main` 函数写成异步的；`block_on` 是运行时提供的函数，意思是“守在这儿，把一件异步的事一口气做完，拿到结果”。
> - **测试框架（test harness）**：负责找出测试、挨个运行、报告成败的那套程序。

### 什么时候该自己写过程宏

学这门课的时候，你多半用不着自己写过程宏。在下面这几种情况下，它们才有用：
- 需要在编译时查看结构体有哪些字段、枚举有哪些变体（派生宏）
- 你在设计一种领域专用语言（函数式宏）
- 需要改写函数的签名（属性宏）

对大多数代码来说，用 `macro_rules!` 或者普通函数就够了。

> **📖 名词解释**
> - **领域专用语言**（DSL，domain-specific language）：为某一类专门的问题设计的小语言。比如 SQL 是专门用来查数据库的。
> - **函数签名**（function signature）：函数的第一行：名字、参数和返回类型。

> **和 C++ 对比**：在 C++ 里，代码生成器、模板元编程，还有 `protoc` 这样的外部工具，承担的正是过程宏这个角色。区别在于：过程宏是 cargo 构建流程的一部分——不需要额外的外部构建步骤，也不需要 CMake 自定义命令。

> **📖 名词解释**
> - **代码生成器**（code generator）：一种程序，你给它一份描述，它替你写出代码。
> - **模板元编程**（template metaprogramming）：C++ 的一种技巧，让编译器在编译的时候照着模板的规则去算、去生成代码。
> - **`protoc`**：一个外部工具，Protocol Buffers 的编译器。你写一份描述数据格式的文件，它照着生成各种语言的代码。
> - **cargo 构建流程**（cargo build pipeline）：你运行 `cargo build` 时，Cargo 从头到尾走的那套步骤。过程宏就在这套步骤里自动编译、自动运行，用不着你另外加一步。
> - **CMake 自定义命令**（custom command）：CMake 是 C/C++ 常用的构建工具。“自定义命令”是写在构建配置里的一条吩咐：构建到这一步时，去运行某个外部程序，比如代码生成器。

---

## 什么时候该用什么：宏、函数还是泛型 {#when-to-use-what-macros-vs-functions-vs-generics}

下面这张图也是一棵决策树，看法和本章前半那张一样：从最上面的问题出发，答“是”走一根杈，答“否”走另一根杈，走到头就是结论。

```text
Need to generate code?
  │
  ├── No → Use a function or generic function
  │         (simpler, better error messages, IDE support)
  │
  └── Yes ─┬── Variable number of arguments?
            │     └── Yes → macro_rules! (e.g., println!, vec!)
            │
            ├── Repetitive impl blocks for many types?
            │     └── Yes → macro_rules! with repetition
            │
            ├── Need to inspect struct fields?
            │     └── Yes → Derive macro (proc macro)
            │
            ├── Need custom syntax (DSL)?
            │     └── Yes → Function-like proc macro
            │
            └── Need to transform a function/struct?
                  └── Yes → Attribute proc macro
```

这个代码块是 `text` 类型的，按规定不能改，所以保留英文，在这里用中文说一遍：

- 最上面的问题：需要生成代码吗？
- **不需要** → 用函数或者泛型函数（更简单，错误信息更好懂，IDE 也支持）。
- **需要** → 接着往下问：
  - 参数的个数不固定吗？是 → 用 `macro_rules!`（比如 `println!`、`vec!`）。
  - 要给很多种类型写重复的 `impl` 块吗？是 → 用带重复的 `macro_rules!`。
  - 需要查看结构体的字段吗？是 → 用派生宏（过程宏）。
  - 需要自定义的语法（DSL）吗？是 → 用函数式过程宏。
  - 需要改写一个函数或结构体吗？是 → 用属性过程宏。

**一般原则**：函数或泛型能做的事，就别用宏。宏的错误信息更差，在宏体里没有 IDE 自动补全，也更难调试。

> **📖 名词解释**
> - **泛型函数**（generic function）：带“空格”的函数，调用的时候把具体类型填进去。
> - **IDE（集成开发环境）**：功能很齐全的代码编辑器，能帮你查找定义、自动补全。
> - **宏体**（macro body）：宏里面的那部分代码。
> - **调试**（debug）：程序出了问题时，一步一步查出它哪里不对。

---

## 练习 {#exercises}

### 🟢 练习 1：`min!` 宏

写一个 `min!` 宏，要求：
- `min!(a, b)` 返回两个值里较小的那个
- `min!(a, b, c)` 返回三个值里最小的那个
- 任何实现了 `PartialOrd` 的类型都能用

**提示**：你的 `macro_rules!` 里需要两个匹配分支（match arm）。

> **📖 名词解释**
> - **`PartialOrd`**：本章前半讲过的“比较大小顺序”的清单，`<`、`>`、`<=`、`>=` 靠它工作。
> - **分支（arm）**：本章前半说过，`macro_rules!` 的大括号里是一条一条的规则，每条规则就是一条分支，样子是 `(样式) => { 代码 };`。调用宏的时候，编译器拿你写的代码去和各条分支的样式一张张比，对上哪条就用哪条。带好几条分支的宏，叫多分支宏（multi-arm macro）。

<details><summary>参考答案（点击展开）</summary>

```rust
macro_rules! min {
    ($a:expr, $b:expr) => {
        if $a < $b { $a } else { $b }
    };
    ($a:expr, $b:expr, $c:expr) => {
        min!(min!($a, $b), $c)
    };
}

fn main() {
    println!("{}", min!(3, 7));        // 3
    println!("{}", min!(9, 2, 5));     // 2
    println!("{}", min!(1.5, 0.3));    // 0.3
}
```

`main` 里三次调用，打印出来的依次是 `3`、`2`、`0.3`。三个参数的那条规则是自己调用自己：`min!(min!($a, $b), $c)` 先用两个参数的规则求出 `$a`、`$b` 里较小的那个，再拿它和 `$c` 比。

**注意**：正式项目的代码里，优先用 `std::cmp::min` 或者 `a.min(b)`。这道练习演示的是多分支宏是怎么运作的。

</details>

### 🟡 练习 2：从零写一个 `hashmap!`

先别看上面的例子，自己写一个 `hashmap!` 宏，要求：
- 能用一对一对的 `key => value` 创建出一个 `HashMap`
- 支持尾随逗号
- 任何能哈希的键类型都能用

> **📖 名词解释**
> - **`HashMap`**：第 5 章学过、本章前半也用过的“按键查值”登记册。
> - **尾随逗号**（trailing comma）：列表最后一项后面再多写的一个逗号，比如 `"Engineer",`。样式末尾的 `$(,)?` 专门用来接住它。
> - **能哈希的键类型**：实现了 `Hash` 清单的类型。`HashMap` 靠 `Hash` 算出该把键放在哪个位置。

用下面这段代码测试：

```rust
let m = hashmap! {
    "name" => "Alice",
    "role" => "Engineer",
};
assert_eq!(m["name"], "Alice");
assert_eq!(m.len(), 2);
```

<details><summary>参考答案（点击展开）</summary>

```rust
use std::collections::HashMap;

macro_rules! hashmap {
    ( $( $key:expr => $val:expr ),* $(,)? ) => {{
        let mut map = HashMap::new();
        $( map.insert($key, $val); )*
        map
    }};
}

fn main() {
    let m = hashmap! {
        "name" => "Alice",
        "role" => "Engineer",
    };
    assert_eq!(m["name"], "Alice");
    assert_eq!(m.len(), 2);
    println!("Tests passed!");
}
```

答案和本章前半的例子几乎一样。测试代码的最后一对是 `"role" => "Engineer",`，带着尾随逗号，宏照样对得上，靠的是样式末尾的 `$(,)?`；`m.len()` 是表里键值对的个数，这里是 `2`。

</details>

### 🟡 练习 3：比较浮点数用的 `assert_approx_eq!`

先打个比方。

> **💡 生活比喻**
> 两个同学拿同一把尺子量身高。尺子的刻度只精确到毫米，读数难免差那么一点。要比较两人是不是一样高，与其要求两个读数一分不差，不如先约好一个允许的误差：相差不到 1 毫米，就算一样高。
>
> 对应到程序里：两个读数是 `a` 和 `b`，都是带小数点的浮点数。电脑里存的小数，很多只是近似值，算出来的结果常常带着一点点误差。“允许的误差”就是 epsilon；“相差多少”是 `|a - b|`，两条竖线是绝对值，不管谁减谁，结果都不是负数。相差超过了 epsilon，宏就报错停下。

写一个宏 `assert_approx_eq!(a, b, epsilon)`，只要 `|a - b| > epsilon`，它就 panic（报错停下）。测试浮点数计算的时候，它很有用：那种时候，“精确相等”往往不成立。

用下面这段代码测试：

```rust
assert_approx_eq!(0.1 + 0.2, 0.3, 1e-10);        // 应该通过
assert_approx_eq!(3.14159, std::f64::consts::PI, 1e-4); // 应该通过
// assert_approx_eq!(1.0, 2.0, 0.5);              // 应该 panic
```

前两行应该通过：`0.1 + 0.2` 和 `0.3` 的差不到 `1e-10`；`3.14159` 和圆周率 π 的差不到 `1e-4`。第三行行首的 `//` 把它注释掉了：把 `//` 去掉的话，`1.0` 和 `2.0` 相差 `1.0`，超过了允许的误差 `0.5`，程序就会 panic。

> **📖 名词解释**
> - **浮点数（floating point）**：带小数点的数，比如 `0.42`，本章前半讲过。`f64` 是 64 位的浮点数。电脑里很多小数只能存成近似值，比如 `0.1 + 0.2` 算出来是 `0.30000000000000004`，不是正好 `0.3`。
> - **`1e-10` 和 `1e-4`**：科学记数法的写法。`1e-10` 是 1×10⁻¹⁰，也就是 `0.0000000001`；`1e-4` 是 1×10⁻⁴，也就是 `0.0001`。
> - **`std::f64::consts::PI`**：标准库里存好的圆周率 π。
> - **`as f64`**：类型转换，把值转成 `f64` 类型。`as` 第 11 章讲过。
> - **`.abs()`**：取绝对值。

<details><summary>参考答案（点击展开）</summary>

```rust
macro_rules! assert_approx_eq {
    ($a:expr, $b:expr, $eps:expr) => {
        let (a, b, eps) = ($a as f64, $b as f64, $eps as f64);
        let diff = (a - b).abs();
        if diff > eps {
            panic!(
                "assertion failed: |{} - {}| = {} > {} (epsilon)",
                a, b, diff, eps
            );
        }
    };
}

fn main() {
    assert_approx_eq!(0.1 + 0.2, 0.3, 1e-10);
    assert_approx_eq!(3.14159, std::f64::consts::PI, 1e-4);
    println!("All float comparisons passed!");
}
```

`$a as f64` 把传进来的值转成 `f64`；`.abs()` 取绝对值。差值 `diff` 比 `eps` 大，就用 `panic!` 报错停下，错误消息里的四个空依次填上 `a`、`b`、`diff`、`eps`。

</details>

### 🔴 练习 4：为枚举生成 `Display` 实现的 `impl_display_for_enum!`

写一个宏，为简单的 C 风格枚举生成 `Display` 实现。给定下面这段代码：

```rust
impl_display_for_enum! {
    enum Color {
        Red => "red",
        Green => "green",
        Blue => "blue",
    }
}
```

它要生成两样东西：不只是 `enum Color { Red, Green, Blue }` 这个定义，还有 `impl Display for Color` —— 把每个变体对应到它的字符串。

**提示**：`$( ... ),*` 重复和好几个片段说明符，这两样你都得用上。

> **📖 名词解释**
> - **C 风格的枚举**：像 C 语言的 `enum` 那样，每个变体只是一个名字，后面不带数据。
> - **片段说明符**（fragment specifier）：本章前半讲过，就是 `$x:expr`、`$x:ident` 里冒号后面的那个词，它说明“这个空格里能填什么”。

<details><summary>参考答案（点击展开）</summary>

```rust
use std::fmt;

macro_rules! impl_display_for_enum {
    (enum $name:ident { $( $variant:ident => $display:expr ),* $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq)]
        enum $name {
            $( $variant ),*
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                match self {
                    $( $name::$variant => write!(f, "{}", $display), )*
                }
            }
        }
    };
}

impl_display_for_enum! {
    enum Color {
        Red => "red",
        Green => "green",
        Blue => "blue",
    }
}

fn main() {
    let c = Color::Green;
    println!("Color: {c}");          // 打印出 "Color: green"
    println!("Debug: {c:?}");        // 打印出 "Debug: Green"
    assert_eq!(format!("{}", Color::Red), "red");
    println!("All tests passed!");
}
```

读一读这条规则：`$name:ident` 接住枚举的名字，这里是 `Color`；后面那段重复 `$( $variant:ident => $display:expr ),*` 每一轮接住一个变体名和它对应的字符串，比如 `Red` 和 `"red"`。展开的时候，同样的重复出现两次：一次生成枚举的定义，一次生成 `match` 里“每个变体该打印哪段文字”的那几行。`main` 里，`{c}` 按 `Display` 打印出 `green`，`{c:?}` 按 `Debug` 打印出变体名 `Green`。

</details>
