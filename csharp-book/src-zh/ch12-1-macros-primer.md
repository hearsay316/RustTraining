## 宏：会写代码的代码 {#macros-code-that-writes-code}

> **你将学到什么：** Rust 为什么需要宏（它没有重载，也没有可变参数）、`macro_rules!` 的基础写法、
> 名字后面带 `!` 的约定、常用的 derive 宏，还有用来快速调试的 `dbg!()`。
>
> **难度：** 🟡 中级

C# 里没有能和 Rust 宏直接对应的东西。弄明白宏为什么存在、它是怎样工作的，C# 开发者的一大困惑来源就没有了。

这一章是宏的入门课。先认一个新词：**宏（macro）**，也就是“会写代码的代码”。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **宏（macro）**：会写代码的代码。你只写下一小段，在真正编译之前，它先被换成一段更长的、实实在在的代码。
> - **编译期（compile time）**：做饭前看菜谱的那一步。程序还没跑，编译器正在检查和处理你的代码。和它相对的是**运行时（run time）**：真正开火炒菜，程序正在跑。
> - **展开（expand）**：宏把你写的那一小段，换成一大段真正的代码。这一步发生在编译期。
> - **重载（overloading）**：让几个函数共用一个名字，靠参数来区分。调用的时候，编译器看你给了什么参数，挑出合适的那一个。
> - **可变参数（variadic arguments）**：参数的个数不固定，想传几个就传几个。

先打个比方。

> **💡 生活比喻**
> 宏像一枚印章。你只写下 `vec![1, 2, 3]` 这一小行，就像在纸上按了一下印章。在编译之前，这枚印章先“盖”出一段更长的、真正的代码。盖出来的代码，再照常编译成机器码。
>
> 对应到程序里：按下印章，是调用宏；盖出来的那段代码，是宏展开的结果；把盖好的代码拿去编译，是编译器把它编译成机器码。“盖章”这一步发生在编译期，程序还没跑。

### Rust 为什么要有宏

下面这张图，画的就是“盖印章”的经过：

```mermaid
graph LR
    SRC["vec![1, 2, 3]"] -->|"编译期"| EXP["{
  let mut v = Vec::new();
  v.push(1);
  v.push(2);
  v.push(3);
  v
}"]
    EXP -->|"编译成"| BIN["机器码"]

    style SRC fill:#fff9c4,color:#000
    style EXP fill:#c8e6c9,color:#000
```

看图的方法：从左往右是时间的顺序。最左边是你写下的一行 `vec![1, 2, 3]`。到了编译期（程序还没跑），它先被展开成中间那一大段代码：先用 `Vec::new()` 造一个空的向量，再调用三次 `push()`，把 1、2、3 依次放进去，最后把这个向量交出来。展开完，这一大段代码才被编译成机器码（电脑的处理器能直接执行的指令）。

那 C# 呢？它有一些现成的功能，所以用不着宏。下面三行代码，各用了一样：

```csharp
// C# 有一些现成的功能，所以用不着宏：
Console.WriteLine("Hello");           // 方法重载（参数可以从 1 个到 16 个）
Console.WriteLine("{0}, {1}", a, b);  // 可变参数：靠 params 数组做到
var list = new List<int> { 1, 2, 3 }; // 集合初始化器的写法
```

> **📖 名词解释**
> - **方法重载（method overloading）**：几个方法共用一个名字，比如都叫 `Console.WriteLine`，参数的个数或类型各不相同。你写了几个什么样的参数，编译器就挑出对得上的那一个。
> - **`params` 数组**：C# 的一种写法，让一个参数收下任意多个值，把它们装进一个数组。C# 就是靠它做可变参数的。
> - **集合初始化器（collection initializer）**：`new List<int> { 1, 2, 3 }` 里的大括号部分。造出一个集合的同时，把元素一项一项填进去。

Rust 这三样都没有。空出来的位置，就由宏来补上：

```rust
// Rust 没有函数重载，没有可变参数，也没有专门的语法。
// 这些空缺，由宏来补上：
println!("Hello");                    // 宏 —— 在编译期处理 0 个或更多个参数
println!("{}, {}", a, b);             // 宏 —— 在编译期做类型检查
let list = vec![1, 2, 3];            // 宏 —— 展开成 Vec::new() + push()
```

同样三件事，C# 靠的是重载、`params` 数组和集合初始化器，Rust 靠的全是宏：`println!` 既收得下一个参数，也收得下三个；`vec!` 则直接替你写出 `Vec::new()` 加三次 `push()`。

### 怎样认出宏：名字后面的 `!`

每调用一次宏，名字后面都跟着一个 `!`。看到 `!`，它就是宏，不是函数：

> **💡 生活比喻**
> `!` 就像别在名字后面的一枚工牌。函数出门不带工牌；宏一露面，名字后面一定别着 `!`。你一眼扫过去，看到 `!`，就知道“这一位是宏”。
>
> 对应到程序里：带 `!` 的名字是宏，比如 `println!`；不带 `!` 的，是普通的函数。

```rust
println!("hello");     // 宏 —— 在编译期生成格式化字符串的代码
format!("{x}");        // 宏 —— 返回 String，并在编译期检查格式
vec![1, 2, 3];         // 宏 —— 创建一个 Vec，并把元素填进去
todo!();               // 宏 —— 程序 panic，提示“还没实现”（not yet implemented）
dbg!(expression);      // 宏 —— 打印“文件:行号 + 表达式 + 值”，然后把值交回来
assert_eq!(a, b);      // 宏 —— a ≠ b 时程序 panic，并显示两边的差别
cfg!(target_os = "linux"); // 宏 —— 在编译期判断平台
```

> **📖 名词解释**
> - **panic（程序崩溃）**：程序突然停下来，并报告出了什么问题。`todo!()` 的意思是“这里我还没写”，程序一跑到它，就 panic。`assert_eq!(a, b)` 在 `a` 和 `b` 不相等时 panic，还会打印出两边的差别（diff）。
> - **`cfg!` 的结果**：`cfg!(target_os = "linux")` 在 Linux 上会换成 `true`，在别的系统上换成 `false`。判断在编译期就做完了，程序跑起来不用再查。

### 用 `macro_rules!` 写一个简单的宏

`macro_rules!` 是 Rust 自带的写宏办法。下面定义一个叫 `hashmap` 的宏：给它几对 `键 => 值`，它就造出一个装好了这些对的 `HashMap`。

> **💡 生活比喻**
> `macro_rules!` 像一张规定了格式的表单。表格上写着：“每一行填一个‘键 => 值’，行数不限，行与行之间用逗号隔开。”你交上来的内容符合这个格式，宏就照着办；不符合，编译器就报错。
>
> 对应到程序里：表格上的填写规定，是代码里的**模式**（pattern），也就是 `( ... )` 括着的那部分；你交上来的内容，是 `hashmap! { "Alice" => 100, ... }`；照着办的结果，是 `=>` 后面生成的一大段代码。

```rust
// 定义一个宏：用一对对的“键 => 值”，造出一个 HashMap
macro_rules! hashmap {
    // 模式：用逗号隔开的一对对“键 => 值”
    ( $( $key:expr => $value:expr ),* $(,)? ) => {{
        let mut map = std::collections::HashMap::new();
        $( map.insert($key, $value); )*
        map
    }};
}

fn main() {
    let scores = hashmap! {
        "Alice" => 100,
        "Bob"   => 85,
        "Carol" => 92,
    };
    println!("{scores:?}");
}
```

这段代码有两处要看懂：

- **模式**（左边括号里的部分）规定“你写的东西要长成什么样”。`$key:expr` 的意思是“这里放一个表达式，先把它叫作 `key`”；`$value:expr` 同理。`$( ... ),*` 的意思是“这一部分可以重复零次或更多次，中间用逗号隔开”。最后的 `$(,)?` 的意思是“末尾再多一个逗号也行”。
- **模板**（右边大括号里的部分）规定“生成什么代码”。`$( ... )*` 让 `map.insert($key, $value);` 对每一对 `键 => 值` 各生成一遍，最后把造好的 `map` 交出来。

所以 `main` 里的 `hashmap! { ... }`，在编译期就被换成了一段普普通通的代码：先造一个空的 `HashMap`，再执行三次 `map.insert(...)`，把 Alice、Bob、Carol 三个人的分数放进去。`println!("{scores:?}")` 再把它打印出来。

### derive 宏：自动实现 trait

derive 宏像一项“代办服务”：你在结构体头上写一行 `#[derive(...)]`，列出想要的能力；编译器看过结构体的字段，就替你把这些能力的实现写好。

```rust
// #[derive] 是一个过程宏，它会生成 trait 的实现
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct User {
    name: String,
    age: u32,
}
// 编译器看过结构体的各个字段以后，
// 会自动生成 Debug::fmt、Clone::clone、PartialEq::eq 等等。
```

> **📖 名词解释**
> - **derive 宏（derive macro）**：写在结构体头上的 `#[derive(...)]`。括号里列出 trait 的名字，编译器就照着字段，自动替你写好这些 trait 的实现。
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。一个类型把清单上的事都做到了，就叫“实现了这个 trait”。
> - **过程宏（procedural macro）**：在编译期运行、专门用来生成代码的代码。derive 宏是其中的一种，这一章后面还会讲。

上面的 `User` 用了五个 derive 宏，编译器就替它写好了五份实现：`Debug` 管怎样打印自己，`Clone` 管怎样复制一份，`PartialEq` 和 `Eq` 管判断两个值相不相等，`Hash` 管怎样算哈希值。C# 里没有直接对应的东西：

```csharp
// C# 里的对应物：没有 —— 你得自己动手实现 IEquatable、ICloneable 等等。
// 要不就用 record：public record User(string Name, int Age);
// record 会自动生成 Equals、GetHashCode、ToString —— 思路很像！
```

C# 的 record 也走“自动生成”的路子：你只声明有哪些字段，`Equals`、`GetHashCode`、`ToString` 由编译器替你写。这和 derive 宏的想法是相通的。

### 常用的 derive 宏

| derive 宏 | 用途 | C# 里的对应物 |
|--------|---------|---------------|
| `Debug` | 用 `{:?}` 格式输出 | 重写 `ToString()` |
| `Clone` | 用 `.clone()` 做深拷贝 | `ICloneable` |
| `Copy` | 自动按位复制（用不着 `.clone()`） | 值类型（`struct`）的语义 |
| `PartialEq`, `Eq` | `==` 比较 | `IEquatable<T>` |
| `PartialOrd`, `Ord` | `<`、`>` 比较，以及排序 | `IComparable<T>` |
| `Hash` | 给 `HashMap` 的键算哈希值 | `GetHashCode()` |
| `Default` | 用 `Default::default()` 得到默认值 | 不带参数的构造函数 |
| `Serialize`, `Deserialize` | JSON、TOML 等（serde） | `[JsonProperty]` 特性（attribute） |

> **📖 名词解释**
> - **`{:?}`**：`println!` 里的格式占位符，意思是“把值按调试格式打印出来”。只有实现了 `Debug` 的类型才能这样打印。
> - **深拷贝（deep copy）**：连内容带一份，完整地复制。复制出来的新东西和原来的各过各的，改一个不影响另一个。
> - **按位复制**：把内存里的内容原样照抄一份，由编译器自动完成，你一行代码都不用写。
> - **哈希值（hash）**：把一段内容算成的一个数。`HashMap` 靠它决定把键值对放在哪一格，所以当键的类型必须实现 `Hash`。
> - **serde**：Rust 里最常用的序列化库。序列化是把东西打包成文字或字节，方便保存和运输；反序列化是拆包还原。`Serialize` 和 `Deserialize` 这两个 derive 宏就来自它。
> - **默认值（default value）**：一个类型“什么都不特意指定时”用的值，比如数字的 `0`。`Default::default()` 交出的就是它。

> **经验法则：** 先给每个类型都加上 `#[derive(Debug)]`。需要的时候，再加 `Clone`、`PartialEq`。凡是会“越过边界”的类型（数据要经过 API、文件、数据库进出的），都加上 `Serialize, Deserialize`。

### 过程宏和属性宏（知道有这回事就行）

这一节只要求你“知道有这么回事”，不要求你会写。

derive 宏是**过程宏**（procedural macro）的一种。过程宏是在编译期运行、用来生成代码的代码。除了 derive 宏，你还会遇到另外两种：

**属性宏**：用 `#[...]` 的形式挂在一段代码前面：

```rust
#[tokio::main]          // 把 main() 变成一个异步运行时的入口
async fn main() { }

#[test]                 // 把一个函数标记成单元测试
fn it_works() { assert_eq!(2 + 2, 4); }

#[cfg(test)]            // 只在跑测试的时候，才编译这个模块
mod tests { /* ... */ }
```

> **📖 名词解释**
> - **属性宏（attribute macro）**：用 `#[...]` 挂在一段代码前面的宏。它能读到后面那段代码，再生成新的代码。
> - **`#[tokio::main]`**：来自 `tokio` 库，这是 Rust 里一个很常用的异步运行时库。它把你写的 `async fn main` 改造成程序真正的入口：先在里面启动异步运行时（负责推动异步代码往前跑的角色），再让你的异步代码跑起来。
> - **`#[test]`**：把它下面的函数标记成**单元测试**（unit test，单独检查一小块代码的小程序）。跑 `cargo test` 的时候，这些函数会被执行。
> - **`#[cfg(test)]`**：只在测试的时候，才编译它下面的模块（`mod`，一组放在一起的代码）。平常编译、运行程序时，这个模块根本不存在。

**类函数宏**：看起来就像函数调用：

```rust
// sqlx::query! 会在编译期对照数据库，检查你写的 SQL 对不对
let users = sqlx::query!("SELECT id, name FROM users WHERE active = $1", true)
    .fetch_all(&pool)
    .await?;
```

> **给 C# 开发者的关键洞察：** 你很少需要自己*写*过程宏——那是写库的人才会用的高级工具。但你*用*它们的时候非常多（`#[derive(...)]`、`#[tokio::main]`、`#[test]`）。可以把它们想成 C# 的源代码生成器（source generators）：你享受它们带来的好处，却不用自己动手实现。

### 用 `#[cfg]` 做条件编译

Rust 的 `#[cfg]` 属性，很像 C# 的 `#if DEBUG` 预处理器指令，不过它还带类型检查：

> **💡 生活比喻**
> 菜单上有一道菜，旁边写着“仅冬季供应”。夏天到了，后厨连这道菜的材料都不备；冬天一到，它才出现在菜单上。
>
> 对应到程序里：“仅冬季供应”，是 `#[cfg(...)]` 括号里写的条件；“冬天到了”，是条件成立（比如正在 Linux 上编译）；“后厨不备料”，是条件不成立时编译器干脆不编译这段代码，它就像从没写过一样。

> **📖 名词解释**
> - **条件编译（conditional compilation）**：按条件决定一段代码要不要编译。条件成立才编译；不成立，就当它不存在。
> - **属性（attribute）**：`#[...]` 这种写在方括号里的标记。它挂在一段代码前面，给编译器下指令。`#[cfg(...)]` 的括号里写的就是条件。
> - **预处理器指令（preprocessor directive）**：C# 里以 `#` 开头的指令，比如 `#if DEBUG`。它在正式编译之前，先按条件把一部分源代码留下或删掉。Rust 没有这样单独的一道工序，这件事由编译器用 `#[cfg]` 来做；留下来的代码，照样要通过编译器的类型检查。

```rust
// 只在 Linux 上才编译这个函数
#[cfg(target_os = "linux")]
fn platform_specific() {
    println!("Running on Linux");
}

// 只在调试构建里才有的断言（类似 C# 的 Debug.Assert）
#[cfg(debug_assertions)]
fn expensive_check(data: &[u8]) {
    assert!(data.len() < 1_000_000, "data unexpectedly large");
}

// 功能开关（类似 C# 的 #if FEATURE_X，不过是在 Cargo.toml 里声明的）
#[cfg(feature = "json")]
pub fn to_json<T: Serialize>(val: &T) -> String {
    serde_json::to_string(val).unwrap()
}
```

三个例子，三种条件：

1. **看操作系统**：`#[cfg(target_os = "linux")]`。`platform_specific` 只在 Linux 上才编译。
2. **看是不是调试构建**：`#[cfg(debug_assertions)]`。`expensive_check` 只在调试构建里才存在，它检查数据是不是“大得出奇”。
3. **看功能开关**：`#[cfg(feature = "json")]`。只有在 `Cargo.toml` 里打开了 `json` 这个功能，`to_json` 才会被编译。

> **📖 名词解释**
> - **调试构建（debug build）**：给程序员找错用的版本，`cargo build` 默认编出来的就是它。相对的是发布构建（release build），那是给用户用的。
> - **断言（assertion）**：一句“这里必须成立”的检查。不成立，程序就 panic，并报告问题。
> - **功能开关（feature flag）**：库的作者给自己的库装的开关。用这个库的人在 `Cargo.toml` 里写明要打开哪些功能，没打开的那部分代码就不编译。

C# 里对应的写法：

```csharp
// C# 里对应的写法
#if DEBUG
    Debug.Assert(data.Length < 1_000_000);
#endif
```

### `dbg!()`——调试时的好帮手

`dbg!()` 是你调试时的好朋友。先打个比方：

> **💡 生活比喻**
> 你在算一道要分好几步的题。每算完一步，就在草稿纸边上贴一张便签，写上“这一步的算式是什么、算出来是几”。贴完，你接着用这个结果往下算，一步也不耽误。
>
> 对应到程序里：便签，是 `dbg!(...)` 打印出来的那一行；“算式和结果”，是它打印出的表达式本身和表达式的值；“接着往下算”，是 `dbg!` 打印完，把表达式的值原样交回来，让计算继续。

```rust
fn calculate(x: i32) -> i32 {
    let intermediate = dbg!(x * 2);     // 打印：[src/main.rs:3] x * 2 = 10
    let result = dbg!(intermediate + 1); // 打印：[src/main.rs:4] intermediate + 1 = 11
    result
}
// dbg! 打印到 stderr（标准错误输出），带着“文件:行号”，并把值交回来
// 调试的时候，它比 Console.WriteLine 好用多了！
```

> **📖 名词解释**
> - **stderr（标准错误输出）**：程序输出文字的另一条通道，专门用来放错误信息和调试信息。它和正常输出（stdout）是分开的，所以调试信息不会混进程序真正要输出的内容里。
> - **文件:行号（file:line）**：`[src/main.rs:3]` 的意思是“这一句写在 `src/main.rs` 这个文件的第 3 行”。顺着它，你就能找到要看的地方。

拿 `calculate(5)` 来说：第一步 `x * 2` 算出 `10`，`dbg!` 先打印 `[src/main.rs:3] x * 2 = 10`，再把 `10` 交给 `intermediate`；第二步照样打印一次，再把 `11` 交给 `result`。要是用 `Console.WriteLine`，“这是哪个变量、它的值是多少”都得你亲手写在字符串里；`dbg!` 把这几件事全替你办了，还多给了文件和行号。

<details>
<summary><strong>🏋️ 练习：写一个 min! 宏</strong>（点击展开）</summary>

**挑战**：写一个 `min!` 宏。它能接收 2 个或更多个参数，交回其中最小的那个。

先自己动手写一写，再展开看答案。

```rust
// 用起来应该像这样：
let smallest = min!(5, 3, 8, 1, 4); // → 1
let pair = min!(10, 20);             // → 10
```

<details>
<summary>🔑 参考答案</summary>

```rust
macro_rules! min {
    // 基本情况：只有一个值
    ($x:expr) => ($x);
    // 递归：把第一个值，和“剩下的值里最小的那个”比一比
    ($x:expr, $($rest:expr),+) => {{
        let first = $x;
        let rest = min!($($rest),+);
        if first < rest { first } else { rest }
    }};
}

fn main() {
    assert_eq!(min!(5, 3, 8, 1, 4), 1);
    assert_eq!(min!(10, 20), 10);
    assert_eq!(min!(42), 42);
    println!("All assertions passed!");
}
```

参考答案写了两条规则，编译器从上往下逐条对照：

1. **只剩 1 个值**（基本情况）：直接把这个值交回去。`min!(42)` 得到的就是 `42`。
2. **有 2 个或更多个值**（递归）：把第一个值存进 `first`；再对剩下的值调用 `min!` 自己，结果存进 `rest`；最后比较两者，谁小就交谁。

拿 `min!(5, 3, 8, 1, 4)` 来说：先拿出 `5`，再去问 `min!(3, 8, 1, 4)`；它又拿出 `3`，再去问 `min!(8, 1, 4)`……一直问到只剩 `min!(4)`，对上了第一条规则，交回 `4`。然后一层一层往回比较，每一层都留下较小的那个，最后得到 `1`。

> **📖 名词解释**
> - **递归（recursion）**：一个东西调用它自己。这里 `min!` 在自己的规则里又用到了 `min!`。每次交进去的值都少一个，最后一定会碰到“只剩一个值”的基本情况，不会永远问下去。
> - **基本情况（base case）**：递归停下来的地方。在这里就是“只剩一个值”。

**关键要点**：`macro_rules!` 做的是对**词法树**（token trees）的模式匹配——它很像 `match`，只不过 `match` 匹配的是值，它匹配的是代码的结构。

> **📖 名词解释**
> - **词法树（token tree）**：编译器先把代码切成一个个小单位，比如一个名字、一个数字、一个符号；再用括号、方括号或大括号括起来的一整组，也算一个单位。这些单位一层套一层，就像一棵树的枝干上挂着更小的枝条。
> - **模式匹配（pattern matching）**：拿一个“样子”去对照，看对不对得上。第 6 章的 `match` 是拿值的形状去对，比如是 `Some` 还是 `None`；`macro_rules!` 是拿代码的形状去对，比如是不是“一对对用逗号隔开的 `键 => 值`”。

</details>
</details>

***
