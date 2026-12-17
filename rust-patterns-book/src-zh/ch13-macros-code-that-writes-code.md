# 13. 宏——编写代码的代码 🟡

> **你将学到：**
> - 声明式宏（`macro_rules!`）是什么：它怎样按“格式”认出你写的代码，又怎样把一小段代码重复“盖”出很多遍
> - 宏和泛型、trait 相比，什么时候用宏才是对的工具
> - 过程宏（procedural macros）的三种：派生宏、属性宏和函数式宏
> - 怎样用 `syn` 和 `quote` 写出自己的派生宏

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **宏（macro）**：会写代码的代码。像一枚**印章**：程序还没跑，它就替你“盖”出一模一样的一段代码。
> - **编译期 / 运行时**：编译期是“做饭前看菜谱”——程序还没跑，编译器在检查代码；运行时是“真正开火炒菜”——程序正在跑。宏干的活全在编译期。
> - **声明式宏（declarative macro）**：用 `macro_rules!` 写出来的宏：你定好格式，代码长成这个样子，就照着生成那样的代码。
> - **模式匹配**：拿你写的代码和一条“格式要求”比一比，对上了就照着办。
> - **token（词法单元）**：编译器先把代码切成一个个小碎块，每块就是一个 token，比如一个数字、一个名字、一个符号。宏看到的是这些碎块，不是程序跑起来的值。

## 声明式宏（macro_rules!）

先打个比方。

> **💡 生活比喻**
> 老师要收成绩，先在黑板上写一条格式要求：**每一行都写成“名字 => 分数”，行和行之间用逗号隔开，最后一行后面多写一个逗号也不要紧**。同学照着格式交上来，老师一行一行核对，对得上格式的行，就往成绩册里抄一条。
>
> 对应到程序里：黑板上的格式要求就是**模式**，也就是下面 `hashmap!` 括号里的那一行；“名字”和“分数”两个位置的内容，会分别装进两个小盒子存起来，就是 `$key` 和 `$value`；“可以写零行，也可以写很多行”就是 `$( ... ),*`；“有一行就往成绩册里抄一条”就是展开体里的 `$( map.insert($key, $value); )*`——你交几行，它就生成几句。整个宏就是开头那枚印章：编译的时候，编译器拿着它把代码盖出来。

用技术的话说：宏是对你写的代码做**模式匹配**，并且在**编译期**展开成代码：

```rust
// ============================================================
// 声明式宏入门：把 hashmap! 宏拆开看
// ============================================================
// macro_rules! 定义的是“先对格式，再照着生成代码”的宏（专业说法：模式匹配 + 展开）。
//   - 宏在编译期就展开好了：它处理的是 token（语法树片段，可以想成代码的小碎块），不是运行时的值
//   - 格式（模式）按顺序一条一条对，第一条对上的规则生效
//   - $名字 是个小盒子，装着对上的那段代码；$名字:类型 规定这个小盒子只能装哪一种片段（片段类型）

// 一个简单的宏，用来创建 HashMap
// ↓ macro_rules! 是定义声明式宏的关键字，hashmap 是这个宏的名字
macro_rules! hashmap {
    // ↓ 一条规矩（匹配臂）分两半：（要对的格式）=> { 要生成的代码 }
    //   $( ... ),*  →  这一段可以重复零次或多次，中间用逗号隔开
    //   $key:expr   →  把一个表达式（expr 片段类型）装进小盒子 $key
    //   $value:expr →  把一个表达式装进小盒子 $value
    //   $(,)?       →  最后那个逗号可有可无（叫“尾随逗号”）
    ( $( $key:expr => $value:expr ),* $(,)? ) => {
        {
            let mut map = std::collections::HashMap::new();
            // ↓ $( ... )* → 对每一对 $key/$value，都把 map.insert($key, $value); 这一句生成一遍，所以会重复 N 次
            $( map.insert($key, $value); )*
            map        // → 块表达式的值：花括号里最后的一项就是整块的值，这里交回造好的 map
        }
    };
}

let scores = hashmap! {
    "Alice" => 95,
    "Bob" => 87,
    "Carol" => 92,
};
// 编译器把它展开成：
// let mut map = HashMap::new();
// map.insert("Alice", 95);
// map.insert("Bob", 87);
// map.insert("Carol", 92);
// map
```

> **📖 名词解释**
> - **展开**：编译器按宏的规矩，把 `hashmap! { ... }` 换成真正要运行的代码。换出来的代码叫**展开体**。
> - **匹配臂**：宏里的一条规矩，写成“（格式）=> { 展开体 }”。可以有好几条，按顺序一条一条对。
> - **片段类型**：`$key:expr` 里冒号后面的那个词（这里是 `expr`），规定这个小盒子能装哪一种代码片段。
> - **表达式（expression）**：会算出一个值的一段代码，比如 `42`、`a + b`、`foo()`。
> - **尾随逗号**：一串内容的最后、本来可以省略的那个逗号。
> - **块表达式**：一对花括号包起来的一段代码，它的值就是里面最后一项的值。
> - **`HashMap`**：一种“按键查值”的表：拿钥匙（key）查出对应的值（value）。

**宏片段类型**——冒号后面能写的词，都在这张表里：

| 片段 | 匹配 | 示例 |
|----------|---------|---------|
| `$x:expr` | 任意表达式 | `42`, `a + b`, `foo()` |
| `$x:ty` | 一个类型 | `i32`, `Vec<String>` |
| `$x:ident` | 一个标识符 | `my_var`, `Config` |
| `$x:pat` | 一个模式 | `Some(x)`, `_` |
| `$x:stmt` | 一条语句 | `let x = 5;` |
| `$x:tt` | 单个 token 树 | 任何内容（最灵活） |
| `$x:literal` | 一个字面量 | `42`, `"hello"`, `true` |

> **📖 名词解释**
> - **标识符（identifier，简写 ident）**：你给变量、函数、类型起的名字，比如 `my_var`、`Config`。
> - **模式（pattern）**：用来“认形状”的写法，比如 `let` 后面、`match` 各条分支里的 `Some(x)`（“是 `Some` 的话，把里面的东西叫作 `x`”）和 `_`（“是什么都行”）。
> - **语句（statement）**：让程序做一件事的一行代码，比如 `let x = 5;`。
> - **字面量（literal）**：直接写在代码里的值，比如 `42`、`"hello"`、`true`。
> - **token 树（token tree）**：一个 token，或者一对括号（小括号、中括号、花括号都算）连同括号里的全部内容。

**重复**：`$( ... ),*` 的意思是“零个或多个，以逗号分隔”：这一段可以出现零次，也可以出现很多次，中间用逗号隔开。

重复展开很适合干这样的活：你写几行说明，宏替你写出几个几乎一样的函数。下面这个宏，你写几行“测试名: 输入 => 期望”，它就生成几个测试函数：

```rust
// ============================================================
// 重复展开进阶：用宏一次生成好几个测试函数
// ============================================================
// 这个宏把你写的“测试名: 输入 => 期望结果”这样的一行行说明，变成一个个 #[test] 测试函数。
//   - $name:ident 装的是标识符（在这里就是函数名）
//   - 每一行说明（每个匹配项），都展开成一个独立的 test 函数

// 自动生成测试函数
macro_rules! test_cases {
    // ↓ 格式（模式）：$name:ident 装函数名，$input 和 $expected 装两个表达式
    //   ident 这种片段类型只装标识符（像 test_hello 这样的名字），装不了 std::io 这样的路径
    ( $( $name:ident: $input:expr => $expected:expr ),* $(,)? ) => {
        // ↓ $( ... )* 对每一行说明，都把整个 #[test] fn 块生成一遍
        $(
            // ↓ #[test] 是属性宏，给这个函数贴上“测试用例”的标签
            #[test]
            // ↓ $name 在这里被换成函数名（比如 test_hello）
            fn $name() {
                // ↓ assert_eq! 宏的签名（它长什么样）：assert_eq!(left, right)，断言两个值相等
                //   $input 和 $expected 在这里被换成你写的那两个表达式
                assert_eq!(process($input), $expected);
            }
        )*
    };
}

test_cases! {
    test_empty: "" => "",
    test_hello: "hello" => "HELLO",
    test_trim: "  spaces  " => "SPACES",
}
// 一共生成三个独立的 #[test] 函数
```

> **📖 名词解释**
> - **属性（attribute）**：写在 `#[...]` 里、贴在代码上的标签，是给编译器看的附加说明。
> - **属性宏**：一种过程宏，能改写被它标注的代码（后面会细讲）。`#[test]` 就是一个属性宏，它告诉编译器“这个函数是测试用例”。
> - **签名（signature）**：一个函数“长什么样”的说明：收什么样的参数、交回什么样的值。
> - **断言（assert）**：声明“这件事必须成立”，不成立就算失败。`assert_eq!` 断言两个值相等。

### 什么时候该用宏，什么时候不该用

**下面这几种情况，适合用宏**：
- 省掉 trait 和泛型处理不了的样板代码（比如“参数个数不固定”的写法，或者用宏一次生成一堆测试，也就是 DRY 测试生成）
- 创造 DSL（比如 `html!`、`sql!`、`vec!`）
- 按条件生成代码（`cfg!`、`compile_error!`）

**下面这几种情况，不要用宏**：
- 用函数或泛型就能做到的时候（宏更难调试，自动补全也不起作用）
- 你需要在宏内部做类型检查的时候（宏处理的是 token，不是类型）
- 同一种写法只用一两次的时候（不值得为它花“抽象”的成本）

> **📖 名词解释**
> - **样板代码（boilerplate）**：几乎一样、要重复写很多遍的代码。
> - **可变参数**：参数的个数不固定。
> - **DRY**：Don't Repeat Yourself 的缩写：“别重复写同样的代码”。
> - **DSL（领域专用语言）**：为某一件事专门设计的一套写法，不是平常的 Rust 语法。
> - **`cfg!`、`compile_error!`**：Rust 自带的两个宏。
> - **调试（debug）**：找出程序为什么不对、错在哪里。
> - **IDE（集成开发环境）**：你用来写代码的那款软件。**自动补全**是它的一项功能：你打到一半，它替你补全名字。
> - **抽象（abstraction）**：把重复出现的规律总结成一个通用写法。总结通用写法本身要花的工夫，就是“抽象成本”。

两种情况放在一起对比：

```rust
// ❌ 没必要的宏——用函数就够了：
// ↓ 这个宏只是把 $x 翻倍，这种事用普通函数完全能做
//   宏的缺点：难调试、IDE 补全差、报错信息难懂
macro_rules! double {
    ($x:expr) => { $x * 2 };        // → 一个表达式片段，展开后就是一次乘法
}

// ✅ 直接用函数就行：
// ↓ 普通函数：类型安全、可以调试、IDE 也认得它
//   签名：fn double(x: i32) -> i32
fn double(x: i32) -> i32 { x * 2 }

// ✅ 恰当的宏用法——参数个数不固定，函数做不到：
// ↓ println! 必须是宏，原因有三个：
//   1. 参数的个数不固定（函数的参数个数是固定的）
//   2. 格式串在编译期就做类型检查（宏能拿到 token）
//   3. $($arg:tt)* 能匹配任意数量的 token 树
macro_rules! println {
    ($($arg:tt)*) => { /* 格式串 + 参数 */ };
}
```

> **📖 名词解释**
> - **类型安全（type-safe）**：类型对不上的代码，编译器会拦下来。
> - **格式串（format string）**：`println!` 里那段带 `{}` 占位符的文字。

### 过程宏概述

> **💡 生活比喻**
> `macro_rules!` 像一枚普通橡皮章：刻好以后图案就定了，你只能往空白处填东西。**过程宏**更像一台“智能印章机”：你把一段代码递进去，机器里跑着一个普通的 Rust 函数，它想怎么改就怎么改，最后吐出一段新的代码。
>
> 对应到程序里：递进去和吐出来的，都是一串排好队的 token，叫 **TokenStream**（token 流）；机器里的那个函数就是过程宏；“加工”发生在程序运行之前，也就是编译期。

用技术的话说：**过程宏（procedural macro）是转换 token 流的 Rust 函数**。它们必须单独放在一个 crate（包）里，并且设置 `proc-macro = true`。

> **📖 名词解释**
> - **crate（包）/ Cargo**：crate 是一个“包”（一整个程序，或者一个库）；Cargo 是 Rust 的管家工具，帮你下载依赖、编译、跑测试。
> - **`proc-macro = true`**：Cargo 的配置文件里的一行设置，意思是“这个 crate 专门用来放过程宏”。
> - **结构体（struct）**：把几个相关的值打包在一起的自定义类型。
> - **trait 实现（impl）**：把能力清单上的事真正写出来，交给某个类型。
> - **派生宏（derive macro）**：写在 `#[derive(...)]` 里的过程宏。它读一遍你的结构体定义，替你生成 trait 实现。
> - **函数式宏（function-like macro）**：像函数一样带括号调用的过程宏，写成 `名字!(...)`，括号里可以放它自己规定的语法。

过程宏有三种，下面一次看完：

```rust
// ============================================================
// 过程宏概述：派生宏、属性宏、函数式宏
// ============================================================
// 过程宏（procedural macros）就是这样的 Rust 函数：收进一串 token（TokenStream），交出一串新的 token。
// 它们在编译期运行，可以任意改写代码。必须单独放在一个 crate 里定义（并设置 proc-macro = true）。

// 三种过程宏：

// 1. 派生宏 — 写成 #[derive(MyTrait)]
// 根据结构体的定义，自动生成 trait 实现
// ↓ #[derive(...)] 里可以一次写好几个派生宏，它们挨个为 Config 生成对应的 impl
//   Debug/Clone 来自 std（Rust 自带）；Serialize/Deserialize 来自 serde
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Config {
    name: String,
    port: u16,
}

// 2. 属性宏 — 写成 #[my_attribute]
// 改写被它标注的那一项（条目）
// ↓ #[route(...)] 是属性宏：收下参数，改写被它标注的那个 async fn
//   典型用途：web 框架里的“路由注册”（登记哪个网址对应哪个函数），actix/axum 都是这个风格
#[route(GET, "/api/users")]
async fn list_users() -> Json<Vec<User>> { /* ... */ }

// 3. 函数式宏 — 写成 my_macro!(...)
// 用来创造自定义的语法
// ↓ sql!(...) 是函数式宏：它收下的是自定义的 SQL 语法（不是 Rust 语法）
//   可以在编译期读懂 SQL，生成类型安全的查询代码
let query = sql!(SELECT * FROM users WHERE id = ?);
```

### 派生宏实践：`#[derive(Debug)]` 是怎么工作的

派生宏是最常见的一种过程宏。下面以 `#[derive(Debug)]` 为例，看它在概念上是怎么工作的。

> **💡 生活比喻**
> 办事窗口前贴着一张空白登记表，表头印着“Point”，下面印着两栏：“x: ____”和“y: ____”。谁来办事，窗口就照着这张表，把他的两项数据填进横线里。
>
> 对应到程序里：你的结构体定义（“有一个叫 `Point` 的类型，带 `x`、`y` 两个字段”）是印表头的依据；派生宏照着它印出的空白登记表，就是下面生成的代码。以后每次打印一个 `Point`，程序就往横线上填这个点的 `x` 和 `y`。

```rust
// ============================================================
// 派生宏的工作原理：#[derive(Debug)] 生成了什么
// ============================================================
// 派生宏会读一遍结构体的定义，然后自动生成 trait 实现。
// 下面展示的是 #[derive(Debug)] 在概念上展开出来的结果。

// 输入（你写的结构体）：
// ↓ #[derive(Debug)] 让编译器为 Point 去调用 Debug 派生宏
#[derive(Debug)]
struct Point {
    x: f64,
    y: f64,
}

// 派生宏生成的东西：
// ↓ 为 Point 实现 std::fmt::Debug trait
//   Debug trait 签名：fn fmt(&self, f: &mut Formatter<'_>) -> Result
//   f 是负责输出文字的“格式化输出器”；返回 fmt::Result，表示成功还是失败
impl std::fmt::Debug for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // ↓ debug_struct 返回一个 DebugStruct 构建器，用来输出 "Name { field: value, ... }" 这样的格式
        f.debug_struct("Point")
            // ↓ field 签名：fn field(&mut self, name: &str, value: &dyn Debug) -> &mut Self
            //   一个接一个往下点（链式调用），每次添加一个字段
            .field("x", &self.x)
            .field("y", &self.y)
            // ↓ finish 收尾：完成构建，写出结尾的 "}"
            .finish()
    }
}
```

> **📖 名词解释**
> - **字段（field）**：结构体里的每一项，比如 `Point` 的 `x` 和 `y`。
> - **构建器（builder）**：帮你“一点一点拼出最终结果”的东西。`DebugStruct` 就是一个构建器：每调用一次 `field`，就多拼上一个字段；最后调用 `finish` 收尾。
> - **链式调用**：几个调用连成一串来写，前一个交回来的东西紧接着又被调用。
> - **`&self`**：把“自己”借过来看一看，只读不改。

**常用的派生宏**：

| 派生宏 | 来自哪个 crate | 替你生成什么 |
|--------|-------|-------------------|
| `Debug` | std | `fmt::Debug` 实现（用来调试打印） |
| `Clone`、`Copy` | std | 复制一个值 |
| `PartialEq`、`Eq` | std | 比较两个值相不相等 |
| `Hash` | std | 用于 `HashMap` 键的哈希 |
| `Serialize`、`Deserialize` | serde | JSON/YAML 等格式的编码 |
| `Error` | thiserror | `std::error::Error` + `Display` |
| `Parser` | clap | 命令行参数解析（CLI） |
| `Builder` | derive_builder | 构建器模式 |

> **📖 名词解释**
> - **std**：Rust 自带的标准库（standard library）。
> - **哈希（hash）**：把一个值算成一个数字。`HashMap` 靠它来处理键。
> - **序列化 / 反序列化（`Serialize` / `Deserialize`）**：把东西打包成文字或字节，方便保存和运输；拆包还原。JSON、YAML 是两种常见的、用文字写数据的格式。
> - **`serde`、`thiserror`、`clap`、`derive_builder`**：四个第三方 crate（别人写好、可以直接拿来用的包）。
> - **CLI**：命令行界面，也就是在黑窗口里敲命令的那种程序。
> - **构建器模式（builder pattern）**：造一个东西时，一个选项一个选项地填，全部填好了再把它造出来。

> **实用建议**：派生宏可以放心大胆地用——它们替你省掉了那些又重复、又容易写错的样板代码。自己动手写过程宏是个高级话题；想自己造一个之前，先用现成的（`serde`、`thiserror`、`clap`）。

### 宏的卫生性（Hygiene）与 `$crate`

**卫生性（Hygiene）**的意思是：宏内部造出来的名字，不会和**调用者**（调用这个宏的人）**作用域**里已经有的名字冲突。作用域就是一个名字“算数”的范围，比如一对花括号的里面。Rust 的 `macro_rules!` 是**部分**卫生的——注意是“部分”，下面这个例子讲的是其中一种情况。

> **💡 生活比喻**
> 两个班各有一个同学叫“小王”。名字一样，但你站在自己班的教室里喊“小王”，答应的一定是本班那个。
>
> 对应到程序里：你的班是调用宏的地方（下面的 `main` 函数）；本班的小王是你自己定义的变量 `x`；隔壁班的小王是宏里面用 `let` 新建的变量 `x`。宏展开以后，宏里的代码其实被搬进了 `main`，就像隔壁班的小王站到了你们教室里——可名字还是分开算的，他不会被当成本班的小王。

> **📖 名词解释**
> - **绑定（binding）**：给一个值起个名字。`let x = 10;` 就是一次绑定。
> - **卫生上下文（hygiene context）**：可以想成名字背后贴着的“班级标签”。标签不同的两个同名变量，就算出现在同一段代码里，也是两个不同的变量。

```rust
// ============================================================
// 宏的卫生性（Hygiene）：宏里起的名字，不会跑出来干扰调用它的人
// ============================================================
// “卫生”的意思是：宏内部用 let 定义的变量，和调用它的地方同名的变量，是两个不同的变量。
// 这样就不会出现“一不小心用错别人的变量”或者“名字撞车”的意外。这是 Rust 宏的一道安全特性。

// ↓ make_var! 内部定义的 'x'，和调用它的地方的 'x'，属于两个不同的“卫生上下文”
macro_rules! make_var {
    () => {
        let x = 42; // 这个 'x' 只算宏自己这一边的
    };
}

fn main() {
    let x = 10;
    // ↓ 宏展开后多出来的 x 是“卫生的”——它和外面这个 x = 10 是两个不同的绑定
    make_var!();   // 新建了另一个 'x'（卫生的）
    // ↓ 这里用到的是 main 里定义的 x = 10，不是宏里面那个 x = 42
    println!("{x}"); // 打印 10，而不是 42——宏里的 x 不会漏出来
}
```

**`$crate`**：如果你在写一个**库**（library，写给别人用的代码包），宏里要用到自己这个 crate 里的东西时，请用 `$crate` 来指“我这个宏所在的 crate”。不管别人是怎么导入你的 crate 的，它都能正确解析：

> **💡 生活比喻**
> 不管同学给你起什么外号，你自己说“我家”的时候，指的永远是同一个地方。
>
> 对应到程序里：“我家”就是 `$crate`，也就是宏自己所在的那个 crate；“外号”是用这个库的人在他的配置里给这个 crate 起的名字，他可以随便换。宏如果把 crate 的名字直接写死，就像在信封上写死一个外号：别人换了叫法，信就寄不到了。

> **📖 名词解释**
> - **元变量（metavariable）**：宏里以 `$` 开头的特殊名字，比如 `$key`、`$crate`。
> - **解析（resolve）**：把一个名字换成它真正指的东西。
> - **Cargo.toml**：Cargo 的配置文件。你的项目用了哪些包，就登记在这里。
> - **链接失败**：链接是把编译好的各部分拼成一个完整程序的那一步；这一步找不到该找的东西，就叫链接失败。

```rust
// ============================================================
// $crate：卫生地引用宏所在的 crate
// ============================================================
// $crate 是一个特殊的“元变量”（宏里以 $ 开头的特殊名字），展开后变成“宏定义所在的那个 crate”的路径。
// 就算用这个库的人在 Cargo.toml 里用 package = "..." 给 crate 换了个名字，
// $crate 仍然找得到，不会像把 crate 名字写死（硬编码）那样导致链接失败。

// 在 my_diagnostics 这个 crate 里：

// ↓ 一个普通函数，给下面的宏调用
pub fn log_result(msg: &str) {
    println!("[diag] {msg}");
}

// ↓ #[macro_export] 把宏导出到 crate 的“根”（最外层），这样外面才能用 use 把它拿去用
//   宏导出以后，$crate 才有意义（它指向的就是这个 crate）
#[macro_export]
macro_rules! diag_log {
    // ↓ $($arg:tt)* 能匹配任意数量的 token 树（“来什么都收”的写法）
    ($($arg:tt)*) => {
        // ✅ $crate 总是解析为 my_diagnostics，哪怕用这个库的人
        // 在 Cargo.toml 里给它换了名字
        // ↓ $crate::log_result 在用户的 crate 里展开为 my_diagnostics::log_result
        //   format!($($arg)*) 把收到的 token 拼成格式化字符串（用法和 println! 的参数一样）
        $crate::log_result(&format!($($arg)*))
    };
}

// ❌ 不用 $crate 的写法：
// my_diagnostics::log_result(...)  ← 用户像下面这样配置时，就会失效：
//   [dependencies]
//   diag = { package = "my_diagnostics", version = "1" }
```

看代码最后几行注释：用这个库的人在自己的 `Cargo.toml` 里，给这个包起的叫法是 `diag`（它真正的包名是 `my_diagnostics`）。这时他的代码里没有 `my_diagnostics` 这个名字，写死的 `my_diagnostics::log_result(...)` 就失效了；而 `$crate` 指的始终是那个 crate 本身，不管换没换名字都找得到。

> **规则**：在带 `#[macro_export]` 的宏里，始终用 `$crate::`。永远不要直接写你的 crate 名字。

### 递归宏与 `tt` 消化

递归宏每次只处理一个 token——这种技术叫 **`tt` 消化**（token-tree munching）。

> **💡 生活比喻**
> 吃一串糖葫芦：一次只摘一颗吃掉，把剩下的递给“下一个自己”。传到最后一棒，签子上已经什么都没有了，那一个“自己”就报“0 颗”。每一个“自己”报的数，是自己刚吃掉的 1 颗，加上后面的“自己”报上来的数。最前面那个“自己”最后听到的，就是总数。
>
> 对应到程序里：一颗糖葫芦是一个表达式；“下一个自己”是宏在展开出来的代码里又调用了一次它自己，这叫**递归**；“签子空了，报 0 颗”是**基本情况**，对应代码里的 `() => { 0usize }`；“1 颗 + 后面的数”是**递归情况**，对应代码里的 `1usize + count!(...)`。

> **📖 名词解释**
> - **递归（recursion）**：一个东西调用它自己。
> - **基本情况**：不用再往下调用、可以直接给出答案的情况。
> - **递归情况**：还要再调用一次自己的情况。
> - **`usize`**：一种只能表示非负整数的整数类型，常用来表示“有多少个”。
> - **常量求值**：在编译期就把结果算出来。`const` 用来定义常量（一旦定下就不再变的值）。

```rust
// ============================================================
// 递归宏与 tt 消化（token-tree munching）
// ============================================================
// “tt 消化”是一种递归宏技术：每次调用只吃掉一个 token，把剩下的交给“下一个自己”。
//   - 基本情况：已经没有剩下的 token 了，直接给出最后那个值（终止值）
//   - 递归情况：吃掉 head（开头第一个），把 tail（剩下的）再传给同一个宏
// 编译器会一层一层地展开，直到基本情况为止。

// 数一数传给宏的表达式一共有几个
macro_rules! count {
    // ↓ 基本情况：什么都没传进来，展开成字面量 0usize
    () => { 0usize };
    // ↓ 递归情况：$head 装第一个表达式，$tail 装剩下的（可能一个也不剩）
    //   $head:expr 匹配一个表达式；$(, $tail:expr)* 匹配后面用逗号隔开的表达式
    ($head:expr $(, $tail:expr)* $(,)?) => {
        // ↓ 1usize + count!(剩下的) —— 宏调用它自己（递归）
        //   $($tail),* 把剩下的 tail 重新拼成用逗号隔开的列表，再传给 count!
        1usize + count!($($tail),*)
    };
}

fn main() {
    // ↓ count!("a","b","c","d") 展开为 1 + (1 + (1 + (1 + 0))) = 4
    let n = count!("a", "b", "c", "d");
    assert_eq!(n, 4);

    // 也可以在编译期使用：
    // ↓ 常量求值：宏展开发生在编译期，所以结果可以用在 const 上下文里
    const N: usize = count!(1, 2, 3);
    assert_eq!(N, 3);
}
```

对照比喻，展开是一层套一层的：`count!("a", "b", "c", "d")` 先变成 `1usize + count!("b", "c", "d")`，再变成 `1usize + (1usize + count!("c", "d"))`……到最后一层什么都没剩，换成 `0usize`。全部加起来就是 4。

同一套办法还能换个用法：不是数数，而是把几个表达式一层套一层地装起来。

> **💡 生活比喻**
> 一套俄罗斯套娃：打开一个娃娃，里面装着一件小礼物，还有一个更小的娃娃；一直开到最小的那个，里面只有一件礼物。
>
> 对应到程序里：**元组（tuple）**就是一层娃娃——把几个值按顺序装在一起的整体；“礼物”是你写的每一个表达式；“更小的娃娃”是宏再次调用自己装出来的下一个元组。一层里面还有一层，所以叫**嵌套**元组。“异构”是说各个位置上的值类型可以不一样。

```rust
// ============================================================
// tt 消化进阶：搭出层层嵌套的元组
// ============================================================
// 这个宏用 tt 消化，把好几个表达式装成一层套一层的元组。
//   - 注意用的是 ),+ （至少一个），而不是 ),*（零个或多个）：这样才能保证至少两个元素时才走递归
//   - 只剩一个元素时走基本情况，造出一个单元素元组 (x,)

// 把一串表达式装成“异构元组”（各个位置的类型可以不一样的元组）：
macro_rules! tuple_from {
    // ↓ 基本情况：只有一个表达式（后面可以带一个尾随逗号），展开成只含一个元素的元组
    //   ($single,) 的小括号是元组的写法；那个尾随逗号是用来区分“单元素元组”和“括号里的表达式”的
    ($single:expr $(,)?) => { ($single,) };
    // ↓ 递归情况：$head 后面至少跟着一个 $tail（,+ 表示一次或多次）
    //   把 head 放在元组的第一位，剩下的 tail 再递归地装成一个嵌套元组
    ($head:expr, $($tail:expr),+ $(,)?) => {
        // ↓ 递归：把 tail 部分再传给 tuple_from!
        ($head, tuple_from!($($tail),+))
    };
}

let t = tuple_from!(1, "hello", 3.14, true);
// 展开为：(1, ("hello", (3.14, (true,))))
```

**片段说明符的一些细节**（“片段说明符”就是前面说的“片段类型”，也就是 `$x:` 冒号后面的那个词）：

> **📖 名词解释**
> - **贪婪解析**：尽量往多了算——只要能连成一个整体，就整个当成一个，不拆开。
> - **Rust 2021**：Rust 语言的一个版本（正式的叫法是 edition，2021 版）。
> - **解析器（parser）**：编译器里负责按语法规则“读”代码的部分。

| 片段 | 注意事项 |
|----------|--------|
| `$x:expr` | 贪婪解析——`1 + 2` 是一个表达式，不是三个 token |
| `$x:ty` | 贪婪解析——`Vec<String>` 是一个类型；后面不能跟 `+` 或 `<` |
| `$x:tt` | 精确匹配一个 token 树——最灵活，检查最少 |
| `$x:ident` | 仅匹配普通标识符——不能是 `std::io` 这样的路径 |
| `$x:pat` | 在 Rust 2021 中，匹配 `A \| B` 模式（几个模式用竖线隔开、任选其一的写法）；只想要单一模式时，用 `$x:pat_param` |

> **何时使用 `tt`**：当你需要把这些 token 原样转交给另一个宏、不想受解析器约束的时候。
> `$($args:tt)*` 是“接受一切”的模式（`println!`、`format!`、`vec!` 用的就是它）。

### 用 `syn` 和 `quote` 亲手写一个派生宏

> **📖 名词解释**
> - **派生宏（derive macro）**：过程宏的一种。你在结构体上方写 `#[derive(名字)]`，编译器就会去调用它，由它替你写出一段代码。前半章见过的 `#[derive(Debug)]` 就是这样。
> - **过程宏（procedural macro）**：一个普通的 Rust 函数，只不过在编译期就被调用（编译期：程序还没跑，编译器正在检查）。它接收一串 token，交回另一串 token。
> - **token（词法单元）**：编译器读代码时切出来的一个个“小词”。比如 `1 + 2` 会切成三个 token：`1`、`+`、`2`。
> - **`TokenStream`（token 流）**：首尾相接的一长串 token。编译器用它把代码交给宏，宏也用它把新代码交还给编译器。
> - **AST（Abstract Syntax Tree，语法树）**：把一串 token 按结构整理成的“树”，谁属于谁，一眼就能看清。
> - **`syn`**：一个库，负责“读”：把 Rust 源码解析（读懂并整理）成语法树。
> - **`quote`**：一个库，负责“写”：照着模板生成新的 Rust 代码。

前半章说过，宏像一枚**印章**：程序还没跑，它就先替你把代码盖出来。这一节我们来亲手做一枚这样的印章——一个派生宏。它其实是一个函数，你要写清楚两件事：怎样读懂编译器交来的代码，怎样写出要交还的代码。先打个比方。

> **💡 生活比喻**
> 你把一张填得歪歪扭扭的登记表递进窗口。
> - 窗口里的**整理员**把表摊开，读懂，归类：“这是一张结构体的表，名字叫 SensorReading，里面有三个字段……”然后整理出一张清清楚楚的清单。
> - 中间的**办事员**就是你写的函数。他照着清单看一看，做一点检查和转换。
> - 最后的**填表员**手里有一张印好的空白模板，空位上都做了记号。他把清单上的名字、字段填进空位，写出一张新表，从窗口递还给你。
>
> 对应到程序里：递进去的登记表，是编译器交给宏的 token 流（`TokenStream`）；整理员是 `syn`，他整理出的清单就是语法树（AST）；填表员是 `quote`，模板就是 `quote!` 里写的那段代码，“填空”这个动作叫**插值**；递还出来的新表，就是交还给编译器的 `TokenStream`。

回到技术本身。派生宏要放在一个**单独的 crate**（包）里，并在 `Cargo.toml` 里写上 `proc-macro = true`。它用 `syn` 解析（读懂）Rust，用 `quote` 生成（写出）Rust，就这样把一串 token 变换成另一串 token：

```toml
# my_derive/Cargo.toml
[lib]
proc-macro = true

[dependencies]
syn = { version = "2", features = ["full"] }
quote = "1"
proc-macro2 = "1"
```

`[dependencies]` 下面列的是这个包要用到的三个库：`syn`、`quote` 和 `proc-macro2`，`version` 后面跟的是各自的版本号。`features = ["full"]` 是给 `syn` 打开一个功能开关，让它能认得完整的 Rust 代码。

接下来是派生宏本身，它放在 `my_derive` 这个包里：

```rust
// my_derive/src/lib.rs
// ============================================================
// 亲手写一个派生宏：用 syn 读输入，用 quote 写输出
// ============================================================
// 派生宏的固定流程，一共五步：
//   TokenStream（编译器交来的原始 token）→ syn::parse（整理成 AST）→ 检查/转换 → quote!（生成新 token）→ TokenStream（交还给编译器）
//   - syn：把 Rust 源码解析成可以一格一格翻看的语法树 AST（比如 DeriveInput）
//   - quote!：用模板语法生成 Rust 代码 token，#var 做插值（在 #var 的位置填进变量的值）
//   - proc_macro：编译器自带的包，里面提供 TokenStream 这个类型

// ↓ TokenStream 是过程宏的输入和输出类型（编译器给的一串 token）
use proc_macro::TokenStream;
// ↓ quote! 宏：把模板代码变成 TokenStream，#var 的位置会被填上变量的值
use quote::quote;
// ↓ parse_macro_input! 宏：把 TokenStream 解析成你指定的 syn 类型
//   DeriveInput：派生宏的输入整理成的语法树（里面有 struct/enum 的完整信息）
use syn::{parse_macro_input, DeriveInput};

/// 派生宏：替结构体生成一个 describe() 方法，它会说出结构体的名字和各字段的名字
// ↓ #[proc_macro_derive(Describe)] 是一张标签，标记“这个函数是派生宏”
//   别人在结构体上写 #[derive(Describe)] 时，编译器就会来调用 derive_describe
//   函数的签名（参数和返回类型）是固定的：fn derive_describe(input: TokenStream) -> TokenStream
#[proc_macro_derive(Describe)]
pub fn derive_describe(input: TokenStream) -> TokenStream {
    // ↓ parse_macro_input!(input as DeriveInput) 把 token 流解析成 DeriveInput
    //   解析失败时会自动报编译错误（出错的 Err 不用你管，它替你处理了）
    let input = parse_macro_input!(input as DeriveInput);
    // ↓ input.ident 是结构体/枚举的名字（比如 Point），它的类型是 syn::Ident（标识符，也就是名字本身）
    let name = &input.ident;
    // ↓ Ident::to_string 把这个名字变成字符串（比如 "Point"）
    let name_str = name.to_string();

    // 把字段名都拿出来（只对“字段有名字”的结构体有效）
    // ↓ input.data 是枚举 Data（Struct/Enum/Union 三选一），用 match 分情况处理
    let fields = match &input.data {
        syn::Data::Struct(data) => {
            // ↓ data.fields.iter() 把字段一个一个过一遍；filter_map 跳过 None（元组结构体的字段没有 ident）
            //   元组结构体：字段只按位置排、没有名字的结构体
            data.fields.iter()
                // ↓ f.ident 是 Option<Ident>：元组结构体的字段没有名字，所以是 None
                .filter_map(|f| f.ident.as_ref())
                // ↓ id.to_string() 把字段的名字变成字符串
                .map(|id| id.to_string())
                // ↓ collect::<Vec<_>> 把这些字符串收进一个 Vec（列表）
                .collect::<Vec<_>>()
        }
        _ => vec![],   // → 枚举/union 不从这里取字段，返回空列表
    };

    // ↓ Vec::join 用 ", " 把所有字段名连成一串
    let field_list = fields.join(", ");

    // ↓ quote! { ... } 生成 TokenStream；#name、#name_str、#field_list 是插值变量（留的空位，等着填它们的值）
    //   能填进去的变量要实现 ToTokens（syn 的类型都已经实现了）
    let expanded = quote! {
        // ↓ #name 在这里被换成结构体的名字（Ident），于是生成 impl Point { ... }
        impl #name {
            pub fn describe() -> String {
                // ↓ #name_str、#field_list 在这里被换成字符串字面量
                //   quote! 会自动把 &str 变成带引号的字符串 token
                format!("{} {{ {} }}", #name_str, #field_list)
            }
        }
    };

    // ↓ TokenStream::from 把 proc_macro2::TokenStream 变成编译器要的 TokenStream
    //   把它交还给编译器，这就是派生宏的展开结果
    TokenStream::from(expanded)
}
```

宏写好了。下面换到使用它的那个包里，看看它替我们做了什么：

```rust
// 在使用这个宏的包（crate）里：
// ↓ use my_derive::Describe 把我们写的派生宏 Describe 导进来
use my_derive::Describe;

// ↓ #[derive(Describe)] 会让编译器去调用 derive_describe，替 SensorReading 生成 describe() 方法
#[derive(Describe)]
struct SensorReading {
    sensor_id: u16,
    value: f64,
    timestamp: u64,
}

fn main() {
    // ↓ SensorReading::describe() 是派生宏生成的关联函数（没有 self 参数，所以直接写“类型名::describe()”来调用）
    //   返回一个 String，格式是 "结构体名 { 字段1, 字段2, ... }"
    println!("{}", SensorReading::describe());
    // → 打印出来是："SensorReading { sensor_id, value, timestamp }"
}
```

把整个过程连起来看，就是派生宏的**工作流程**：

**`TokenStream`**（原始 token）→ **`syn::parse`**（AST）→ **检查/转换** → **`quote!`**（生成 token）→ **`TokenStream`**（返回编译器）。

对照比喻：递进窗口的登记表 → 整理员给出的清单 → 办事员过目 → 填表员照模板填表 → 取回新表。

这一节一共出现了四个 crate，各自的分工如下：

| Crate | 角色 | 关键类型 |
|-------|------|-----------|
| `proc-macro` | 编译器接口（宏和编译器打交道的窗口） | `TokenStream` |
| `syn` | 把 Rust 源码解析成 AST | `DeriveInput`、`ItemFn`、`Type` |
| `quote` | 照着模板生成 Rust token | `quote!{}`、`#variable` 插值 |
| `proc-macro2` | syn 和 quote 与 proc-macro 之间的桥 | `TokenStream`、`Span` |

> **📖 名词解释**
> - **`proc-macro`**：编译器自带的包，专门给过程宏用，所以前面的依赖清单里不用写它。
> - **插值**：把变量的值填进模板里留好的空位。在 `quote!` 里写 `#variable`，就是留一个空位，等着把变量 `variable` 的值填进去。
> - **`DeriveInput`**：派生宏拿到的输入被 `syn` 整理成的语法树，里面有结构体或枚举的全部信息。
> - **`ItemFn`、`Type`**：`syn` 里分别表示“一个函数”和“一个类型”的类型。
> - **`proc-macro2`**：一座桥。`quote!` 交出来的 `TokenStream` 是它这个版本的，所以代码最后要用 `TokenStream::from` 转成编译器认的那个版本。
> - **`Span`**：记着一段代码在源文件的什么位置，报错时靠它指出问题出在哪。

> **实用技巧**：写自己的宏之前，先去看看现成的、比较简单的派生宏源码，比如 `thiserror`（提供 `Error` 派生宏）和 `derive_more`。还有一条命令 `cargo expand`（要先装上 `cargo-expand` 这个工具），它能显示任何宏展开之后的结果，调试宏的时候特别有帮助。

> **关键要点——宏**
> - 简单的代码生成用 `macro_rules!`；复杂的派生用过程宏（`syn` + `quote`）
> - 能用泛型或 trait 做到，就尽量先用它们，而不是用宏——宏更难调试，也更难维护
> - `$crate` 保证宏的卫生性（宏里创建的名字不会和调用处的名字撞车）；`tt` 消化用来实现递归的模式匹配

> **另请参阅：**[第 2 章——Trait](ch02-traits-in-depth.md)，了解什么时候用 trait 和泛型比用宏更好。[第 14 章——测试](ch14-testing-and-benchmarking-patterns.md)，了解怎样测试宏生成的代码。

下面这张图把整章的内容放在一起看。从左边的“源代码”出发，有两条路：一条经过 `macro_rules!`（声明式宏，靠模式匹配），另一条经过 `#[derive(MyMacro)]`（过程宏）。两条路最后都汇到“Token 展开”，再变成“编译后代码”。

```mermaid
flowchart LR
    A["源代码"] --> B["macro_rules!<br>模式匹配"]
    A --> C["#[derive(MyMacro)]<br>过程宏"]

    B --> D["Token 展开"]
    C --> E["syn：解析 AST"]
    E --> F["转换"]
    F --> G["quote!：生成 token"]
    G --> D

    D --> H["编译后代码"]

    style A fill:#e8f4f8,stroke:#2980b9,color:#000
    style B fill:#d4efdf,stroke:#27ae60,color:#000
    style C fill:#fdebd0,stroke:#e67e22,color:#000
    style D fill:#fef9e7,stroke:#f1c40f,color:#000
    style E fill:#fdebd0,stroke:#e67e22,color:#000
    style F fill:#fdebd0,stroke:#e67e22,color:#000
    style G fill:#fdebd0,stroke:#e67e22,color:#000
    style H fill:#d4efdf,stroke:#27ae60,color:#000
```

---

### 练习：声明式宏——`map!` ★（约 15 分钟）

> **💡 生活比喻**
> `HashMap` 像一本电话簿。你报出一个名字，它翻到那一页，把号码告诉你。这一节要做的 `map!` 宏，就像一个替你做电话簿的小机器：你把“名字 => 号码”一条一条报给它，它交给你一本做好的电话簿。
>
> 对应到程序里：电话簿是 `HashMap`，名字是**键**，号码是**值**，“名字 => 号码”的一行是**键值对**。

> **📖 名词解释**
> - **`HashMap`**：Rust 自带的一种查找表。给它一个键，它帮你找到对应的值。
> - **键值对**：一对“键 + 值”，比如键是 `"host"`，值是 `"localhost"`。
> - **尾随逗号**：列表最后一项后面再多写的一个逗号，比如 `1, 2, 3,` 结尾的那个。
> - **空调用**：括号里什么都不写的调用，比如 `map!{}`。

请你写一个 `map!` 宏：给它几对“键 => 值”，它就造出一个 `HashMap`。用它写出来的代码要长这样：

```rust,ignore
// ↓ 想要的效果：map! 接受几对“键 => 值”，造出一个 HashMap（查找表）
let m = map! {
    "host" => "localhost",
    "port" => "8080",
};
// ↓ 用键 "host" 去查，应该查到 "localhost"（assert_eq! 用来检查两边相等）
assert_eq!(m.get("host"), Some(&"localhost"));
```

要求有两条：

1. **支持尾随逗号**。像上面 `"port" => "8080",` 的结尾那样，多写一个逗号，宏也要认。
2. **支持空调用 `map!{}`**。花括号里什么都不写的时候，宏要给出一个空的 `HashMap`。

先自己动手写一写，再展开下面的解答对照。

<details>
<summary>🔑 解答</summary>

```rust
// ============================================================
// 练习解答：map! 宏——从键值对创建 HashMap
// ============================================================
// 这个宏有两条匹配规则（匹配臂）：
//   - 空调用 ()：给出一个空的 HashMap
//   - 非空输入：用 ),+ 匹配（,+ 表示至少一个键值对）
// 双花括号 {{ }} 是为了保证展开出来的结果是一个块表达式。

macro_rules! map {
    // ↓ 基本情况：空调用 map!{}，直接给出一个空的 HashMap
    //   HashMap::new 的样子：fn new() -> HashMap<K, V>
    () => { std::collections::HashMap::new() };
    // ↓ 非空情况：至少一个键值对（,+ 表示一次或多次）
    //   在宏里要写出真正的花括号，得写成 {{ }}（写两个，展开后剩一个）；这样展开体才是一个块表达式
    ( $( $key:expr => $val:expr ),+ $(,)? ) => {{
        let mut m = std::collections::HashMap::new();
        // ↓ $( ... )+ 把里面的 insert 调用按键值对的个数重复展开
        //   HashMap::insert 的样子：fn insert(&mut self, k: K, v: V) -> Option<V>
        $( m.insert($key, $val); )+
        m       // → 块表达式的值：最后一行不加分号，它的值就是整块的值，这里把造好的 HashMap 交出去
    }};
}

fn main() {
    let config = map! {
        "host" => "localhost",
        "port" => "8080",
        "timeout" => "30",
    };
    // ↓ HashMap::len 的样子：fn len(&self) -> usize，返回键值对的数量
    assert_eq!(config.len(), 3);
    // ↓ config["host"] 是用 Index（下标）取值，返回 &V；键不存在时程序会 panic（报错停下）
    assert_eq!(config["host"], "localhost");

    let empty: std::collections::HashMap<String, String> = map!();
    // ↓ is_empty 的样子：fn is_empty(&self) -> bool
    assert!(empty.is_empty());

    // ↓ 键和值是数字也行；scores[&1] 是用键 &1 去取值，得到 100
    let scores = map! { 1 => 100, 2 => 200 };
    assert_eq!(scores[&1], 100);
}
```

为什么这样写：第二条规则里用的是 `),+`，`+` 表示“至少一个”。所以一个键值对都没有的 `map!{}`，它匹配不上，要另外写第一条 `()` 规则来接住。结尾的 `$(,)?` 表示“可以有、也可以没有”一个逗号，尾随逗号就是靠它支持的。

</details>

***
