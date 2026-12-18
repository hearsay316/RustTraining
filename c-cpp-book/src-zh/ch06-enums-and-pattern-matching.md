# Rust 的枚举类型 {#rust-enum-types}

> **你将学到什么：** Rust 的枚举是一种带判别值的联合（discriminated union，也就是做对了的带标签联合）；用 `match` 做穷尽的模式匹配；还有枚举怎样代替 C++ 的类继承体系和 C 的带标签联合，并且让编译器来强制保证安全。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **枚举（enum）**：“多选一”的盒子：一个枚举类型的值，只能是列出来的其中一种情况。
> - **变体（variant）**：枚举盒子里列出来的每一种情况。
> - **标签（tag）**：一个小记号，记着“盒子里现在装的是哪一个变体”。
> - **带判别值的联合（discriminated union）和带标签的联合（tagged union）**：同一类东西的两个名字。它是一块空间，可以装几种不同类型里的某一种，旁边再带一个标签，说明现在装的是哪一种。
> - **和类型（sum type）**：把几种不同的类型“加”在一起得到的类型。一个值只能是其中某一种。
> - **编译器（compiler）**：把 Rust 代码翻译成电脑能运行的程序的软件，翻译之前会先替你检查代码。

先打个比方。

> **💡 生活比喻**
> 想一个只有一格的收纳盒，盒盖上有个小窗口，显示着一张标签，写着“现在里面装的是哪一种东西”。这一格有时装一个数字，有时装一段文字，但同一时刻只装其中一种。想拿东西，得先看标签，才知道该按哪种东西来拿。
> C 里的带标签联合，是自己动手攒出来的这种盒子：标签要自己贴、自己记。标签上写着“书”，里面却塞了衣服，也没人拦你。Rust 的枚举是出厂就做好的盒子：标签归编译器管，它时刻记着现在装的是哪一种。
>
> 对应到程序里：收纳盒是 `enum`；盒子里装的一种情况是变体；标签是 tag；替你管标签的“工厂质检员”是编译器。

- 枚举类型是带判别值的联合，也就是说，它是一种和类型：把好几种可能不同的类型加在一起，再带一个标签，用来说明现在到底是哪一个变体
    - 给 C 程序员：Rust 的枚举能带数据（这就是做对了的带标签联合——编译器替你记着现在生效的是哪一个变体）
    - 给 C++ 程序员：Rust 的枚举像 `std::variant`，但带有穷尽的模式匹配，不会像 `std::get` 那样抛异常，也不用写 `std::visit` 的样板代码
    - `enum` 的大小等于可能出现的最大的那种类型的大小。各个变体彼此之间没有关系，类型可以完全不同
    - `enum` 类型是这门语言里最强大的功能之一——它们能代替 C++ 里一整套的类继承体系（更多内容见“案例分析”）

> **📖 名词解释**
> - **`std::variant`**：C++ 标准库里的一种“类型安全的联合”。它能装几种指定类型中的某一种，并且自己记着现在装的是哪一种。
> - **`std::get`**：从 `std::variant` 里取值的函数。你让它取某一种类型，可里面装的偏偏不是那种，它就抛出一个异常（exception，让程序跳去出错处理的一种信号）。
> - **`std::visit`**：C++ 里处理 `std::variant` 的工具：你交给它一个“访问者”，它按照盒子里装的那种类型，去调用对应的处理代码；每种类型都得写一份。
> - **样板代码（boilerplate）**：每次都得照着抄一遍、却没什么实际内容的重复代码。
> - **类继承体系（class hierarchy）**：C++ 里用“继承”把一个父类和它的子类、子类的子类连起来的一家子类型，常用来表示同一样东西的几种不同形态。
> - **案例分析（Case Studies）**：本书第 16 章，讲的是把真实项目里的 C++ 改写成 Rust 的例子。

```rust
fn main() {
    enum Numbers {
        Zero,
        SmallNumber(u8),
        BiggerNumber(u32),
        EvenBiggerNumber(u64),
    }
    let a = Numbers::Zero;
    let b = Numbers::SmallNumber(42);
    let c : Numbers = a; // 没问题——a 的类型就是 Numbers
    let d : Numbers = b; // 没问题——b 的类型就是 Numbers
}
```

这段代码里的 `Numbers` 是一个枚举，有四个变体：`Zero` 什么都不带；`SmallNumber(u8)`、`BiggerNumber(u32)`、`EvenBiggerNumber(u64)` 各带一个整数，只是能装的整数大小不一样。`a` 装的是 `Zero`，`b` 装的是 `SmallNumber`，里面放着 42。它们的类型都是 `Numbers`，所以都能交给声明成 `Numbers` 类型的变量 `c` 和 `d`。

----

# Rust 的 match 语句 {#rust-match-statement}

先打个比方。

> **💡 生活比喻**
> `match` 像一排分拣口。分拣员拿着一个包裹（要检查的值），从上往下看每个口上写的条件（模式），对上哪个口，就把包裹扔进哪个口，做那个口里写的事。
> 这排口有两条硬规矩。第一，所有包裹都得有口可进，这叫穷尽；列不完的情况，就在最后加一个写着“其余全归我”的口，也就是 `_`。第二，要是你让每个口交出一件东西（`match` 给出一个值），所有口交出来的必须是同一种东西，也就是同一种类型。
>
> 对应到程序里：包裹是 `match` 后面的那个值；口上的条件是模式；“其余全归我”的口是通配符 `_`；每个口是 `match` 的一条分支（arm）。

- Rust 的 ```match``` 相当于 C 里 `switch` 的超级加强版
    - ```match``` 可以用来对简单的数据类型、```struct```、```enum``` 做模式匹配
    - ```match``` 语句必须是穷尽的，也就是说，对于给定的 ```type```，它必须把所有可能的情况都覆盖到。```_``` 可以当通配符，用来表示“其余所有情况”
    - ```match``` 能给出一个值，但所有分支（```=>```）必须给出同一种类型的值

> **📖 名词解释**
> - **模式匹配（pattern matching）**：拿一个值去和一串“样子”（模式）逐个比对，对上哪一个，就走哪一段代码。
> - **穷尽（exhaustive）**：所有可能的情况一个不落，全都处理到。
> - **通配符（wildcard）**：`_`，一个能对上任何值的模式，意思是“剩下的情况都归我”。
> - **分支（arm）**：`match` 里用 `=>` 隔开的一条条“对上这种情况，就做这件事”。`=>` 读作“那么就”。
> - **`switch`**：C 里的多路选择语句：按一个整数值，跳到对应的 `case` 去执行。
> - **超级加强版**：原文是 on steroids，直译是“打了激素的”，意思是“本事大得多的版本”。
> - **布尔值（boolean）**：只有 `true`（真）和 `false`（假）两种值的类型。

```rust
fn main() {
    let x = 42;
    // 这里，_ 覆盖了除明确列出的数以外的所有数
    let is_secret_of_life = match x {
        42 => true, // 返回的类型是布尔值
        _ => false, // 返回类型是布尔值
        // 这样写编译不过，因为返回类型不是布尔值
        // _ => 0  
    };
    println!("{is_secret_of_life}");
}
```

这段程序里 `x` 是 42，对上第一条分支，整个 `match` 的结果就是 `true`，存进 `is_secret_of_life`，运行后打印 `true`。变量名里的 secret of life（生命的奥秘）说的还是 42 这个数，第 4 章讲过这个玩笑。

# Rust 的 match 语句

- ```match``` 支持范围、布尔过滤条件，以及带 ```if``` 的守卫语句

```rust
fn main() {
    let x = 42;
    match x {
        // 注意，是 =41 保证了这个范围包含终点
        0..=41 => println!("Less than the secret of life"),
        42 => println!("Secret of life"),
        _ => println!("More than the secret of life"),
    }
    let y = 100;
    match y {
        100 if x == 43 => println!("y is 100% not secret of life"),
        100 if x == 42 => println!("y is 100% secret of life"),
        _ => (),    // 什么都不做
    }
}
```

> **📖 名词解释**
> - **范围（range）**：一串连续的数字。`0..=41` 表示从 0 到 41，多写一个等号 `=`，表示 41 也算在内。
> - **守卫（match guard）**：写在分支后面的一个 `if` 条件，比如 `100 if x == 43`。前面先对上，再检查条件；条件成立，才走这条分支。
> - **布尔过滤条件（boolean filter）**：结果只有“真”或“假”两种的条件。
> - **`()`**：什么都不带的空值。`_ => ()` 就是“其余情况什么都不做”。

这段代码会打印两句话。第一句是 `Secret of life`（生命的奥秘）：`x` 是 42，不在 `0..=41` 里面，所以走第二条分支。第二句是 `y is 100% secret of life`（y 百分之百是生命的奥秘）：`y` 是 100，两条分支都对得上，但第一条要求 `x == 43`，不成立；第二条要求 `x == 42`，成立。

# Rust 的 match 语句

先打个比方。

> **💡 生活比喻**
> 还是那个带标签的收纳盒。`match b { ... }` 是开盒检查标签。`Numbers::SmallNumber(value)` 是在说：“标签要是 `SmallNumber`，就把里面的东西拿出来，放到一个写着 `value` 的小托盘上。”写 `Numbers::BiggerNumber(_)` 则是：“标签对上就行，里面的东西我不看。”
> `matches!` 更简单：只问一句“标签是不是这几个里的一个？”，回答“是”或“不是”。
>
> 对应到程序里：托盘是变量 `value`；不看东西，就是写 `_`；那一问一答，就是 `matches!` 给出的 `true` 或 `false`。

- ```match``` 和 ```enums``` 经常搭配在一起用
    - `match` 语句可以把装在变体里的值“绑定”到一个变量上。要是这个值是你不在乎的，就写 ```_```
    - ```matches!``` 宏可以用来判断是不是某个特定的变体

> **📖 名词解释**
> - **绑定（bind）**：对上某个变体的同时，把它里面装的数据交给一个变量。`Numbers::SmallNumber(value)` 里的 `value` 就是这样的变量。
> - **不在乎的值（don't care）**：用不着、可以不管的值。写 `_` 的意思是“这儿有东西，但我不关心它是什么”。
> - **`|`（或者）**：把几个模式连起来，对上其中任何一个都算。
> - **`matches!`**：一个宏（macro：会写代码的代码，像印章，编译之前替你盖出一模一样的一段代码）。`matches!(b, 模式)` 问的是“`b` 对得上这个模式吗？”，答案是 `true` 或 `false`。

```rust
fn main() {
    enum Numbers {
        Zero,
        SmallNumber(u8),
        BiggerNumber(u32),
        EvenBiggerNumber(u64),
    }
    let b = Numbers::SmallNumber(42);
    match b {
        Numbers::Zero => println!("Zero"),
        Numbers::SmallNumber(value) => println!("Small number {value}"),
        Numbers::BiggerNumber(_) | Numbers::EvenBiggerNumber(_) => println!("Some BiggerNumber or EvenBiggerNumber"),
    }
    
    // 用布尔值来判断是不是某些特定的变体
    if matches!(b, Numbers::Zero | Numbers::SmallNumber(_)) {
        println!("Matched Zero or small number");
    }
}
```

运行这段程序，会打印 `Small number 42` 和 `Matched Zero or small number`。`b` 是 `SmallNumber` 变体，里面的 42 交给了变量 `value`；后面那句 `matches!` 问的是“`b` 是不是 `Zero` 或者 `SmallNumber`”，答案是 `true`，所以 `if` 里面的代码执行了。

# Rust 的 match 语句

- ```match``` 还可以用解构和切片来做匹配

> **📖 名词解释**
> - **解构（destructuring）**：把一个打包好的值拆开，直接拿里面的零件去比对，或者把零件交给变量。
> - **切片（slice）**：一串元素里连续的一段。数组也能用匹配切片的写法来匹配。
> - **`@`（绑定）**：`名字 @ 模式` 的意思是“按后面的模式去比对，对上的那一部分交给这个名字”。`rest @ ..` 里的 `..` 表示“剩下的任意多个元素”。
> - **`{:?}`**：用“调试格式”打印。像元组、数组这样的复合值，要用这种格式才能打印。

```rust
fn main() {
    struct Foo {
        x: (u32, bool),
        y: u32
    }
    let f = Foo {x: (42, true), y: 100};
    match f {
        // 把 x 的值交给一个叫 tuple 的变量
        Foo{y: 100, x : tuple} => println!("Matched x: {tuple:?}"),
        _ => ()
    }
    let a = [40, 41, 42];
    match a {
        // 切片的最后一个元素必须是 42。@ 用来绑定匹配到的那部分
        [rest @ .., 42] => println!("{rest:?}"),
        // 切片的第一个元素必须是 42。@ 用来绑定匹配到的那部分
        [42, rest @ ..] => println!("{rest:?}"),
        _ => (),
    }
}
```

运行这段程序，会打印一行 `Matched x: (42, true)` 和一行 `[40, 41]`。`Foo{y: 100, x : tuple}` 的意思是“`y` 必须正好是 100，对上以后把 `x` 字段交给变量 `tuple`”，而 `f` 的 `y` 正是 100。`[rest @ .., 42]` 要求最后一个元素是 42，前面的部分交给 `rest`；`a` 正好以 42 结尾，所以打印的是前面的 `[40, 41]`。`[42, rest @ ..]` 是另一种要求：第一个元素必须是 42。

# 练习：用 match 和枚举实现加法和减法 {#exercise-implement-add-and-subtract-using-match-and-enum}

🟢 **入门**

> **📖 名词解释**
> - **`u64`**：64 位无符号整数，也就是只能表示 0 和正数的整数类型（第 3 章讲过）。
> - **`String`**：一段文字（第 5 章讲过）。
> - **下溢（underflow）**：无符号整数表示不了负数。小的数减大的数，结果本该是负数，等于“减穿了底”，这叫下溢。
> - **`calculate(op: Operation) -> CalcResult`**：函数的签名，也就是函数开头那一行：函数叫 `calculate`，收下一个 `Operation`，交出一个 `CalcResult`。`->` 读作“返回”。

- 写一个函数，实现对 64 位无符号整数的算术运算
- **第 1 步**：为各种运算定义一个枚举：

```rust
enum Operation {
    Add(u64, u64),
    Subtract(u64, u64),
}
```

- **第 2 步**：定义一个表示结果的枚举：

```rust
enum CalcResult {
    Ok(u64),                    // 成功的结果
    Invalid(String),            // 用来说明运算为什么无效的错误信息
}
```

- **第 3 步**：实现 `calculate(op: Operation) -> CalcResult`
    - 加法：返回 `Ok(sum)`，也就是两数的和
    - 减法：第一个数大于等于第二个数时，返回 `Ok(difference)`，也就是两数的差；否则返回 `Invalid("Underflow")`
- **提示**：在你的函数里用模式匹配：

```rust
match op {
    Operation::Add(a, b) => { /* 你的代码 */ },
    Operation::Subtract(a, b) => { /* 你的代码 */ },
}
```

<details><summary>参考答案（点击展开）</summary>

```rust
enum Operation {
    Add(u64, u64),
    Subtract(u64, u64),
}

enum CalcResult {
    Ok(u64),
    Invalid(String),
}

fn calculate(op: Operation) -> CalcResult {
    match op {
        Operation::Add(a, b) => CalcResult::Ok(a + b),
        Operation::Subtract(a, b) => {
            if a >= b {
                CalcResult::Ok(a - b)
            } else {
                CalcResult::Invalid("Underflow".to_string())
            }
        }
    }
}

fn main() {
    match calculate(Operation::Add(10, 20)) {
        CalcResult::Ok(result) => println!("10 + 20 = {result}"),
        CalcResult::Invalid(msg) => println!("Error: {msg}"),
    }
    match calculate(Operation::Subtract(5, 10)) {
        CalcResult::Ok(result) => println!("5 - 10 = {result}"),
        CalcResult::Invalid(msg) => println!("Error: {msg}"),
    }
}
// 输出：
// 10 + 20 = 30
// Error: Underflow（出错：下溢）
```

</details>

# Rust 的关联方法

先打个比方。

> **💡 生活比喻**
> 把 `impl Point { ... }` 想成贴在“点”这种东西上的一张使用说明卡。卡上写的每个函数，都是“一个点会做的事”，叫作方法。你写 `p.increment_x()`，就是在说“让点 `p` 把自己的 x 加 1”，那个 `p` 就是 `self`。
> 方法拿 `self` 的方式有三种：`&self` 是借来看看，不许改；`&mut self` 是借来改一改；`self` 是整个拿走，从此原来的人不再拥有它。
>
> 对应到程序里：说明卡是 `impl` 块；卡上的函数是关联方法；“点 `p` 自己”是 `self`；整个拿走，就是所有权转移（move）。

- ```impl``` 可以给 ```struct```、```enum``` 等类型定义关联方法
    - 方法可以选择把 ```self``` 当作参数。```self``` 在概念上类似于 C 里把指向结构体的指针当作第一个参数传进去，或者 C++ 里的 ```this```
    - 对 ```self``` 的引用可以是不可变的（默认写法：```&self```）、可变的（```&mut self```），或者就是 ```self```（转移所有权）
    - ```Self``` 关键字可以当缩写用，代表当前这个类型

> **📖 名词解释**
> - **`impl`**：implement（实现）的缩写。`impl Point { ... }` 里面的函数，都是属于 `Point` 这个类型的。
> - **关联方法（associated method）**：写在 `impl` 块里、属于某个类型的函数，用点号调用，比如 `p.increment_x()`。
> - **`self`**：代表“调用这个方法的那个值自己”。C++ 里的 `this` 是同一个意思，不过它是一个指针；C 里没有这个名字，习惯上把指向结构体的指针当作第一个参数传进去。
> - **指针（pointer）**：一个记着“某个东西放在哪里”的值。
> - **不可变 / 可变（immutable / mutable）**：不可变是只能看、不能改；可变是可以改。
> - **所有权（ownership）**：每个值都有唯一的主人；主人把它交出去（move，转移）以后，自己就不能再用它了。第 7 章细讲。
> - **`Self`**：`impl` 块里的缩写，代表“当前这个类型”。`fn new(x: u32, y: u32) -> Self` 就是在说“`new` 返回一个本类型的值”。
> - **`Point {x, y}`**：字段简写。变量名和字段名相同时，`Point {x: x, y: y}` 可以只写成 `Point {x, y}`。

```rust
struct Point {x: u32, y: u32}
impl Point {
    fn new(x: u32, y: u32) -> Self {
        Point {x, y}
    }
    fn increment_x(&mut self) {
        self.x += 1;
    }
}
fn main() {
    let mut p = Point::new(10, 20);
    p.increment_x();
}
```

`new` 没有把 `self` 当参数，所以不用先有一个点就能调用：`Point::new(10, 20)` 造出一个 x 是 10、y 是 20 的点。它的返回类型写的是 `Self`，也就是 `Point`。`increment_x(&mut self)` 要改点的 x，所以拿的是可变的 `self`，调用它的变量 `p` 也因此要用 `let mut p` 声明成可变的。

# 练习：Point 的相加和变换

🟡 **中级** —— 需要能从方法签名里看懂 move 和 borrow 的区别

> **📖 名词解释**
> - **移动（move）和借用（borrow）**：看方法的第一个参数就知道：写 `self`，是把值整个拿走，叫移动；写 `&mut self` 或者 `&Point`，是借来用一用，叫借用。
> - **方法签名（method signature）**：函数开头那一行，写明函数叫什么、收下哪些参数、返回什么类型。
> - **就地（in place）**：直接改原来那个值，不另做一个新的。
> - **消耗（consume）**：把值拿走用掉，原来的变量此后不能再用。
> - **平方（square）**：一个数乘以它自己。

- 给 ```Point``` 实现下面这两个关联方法
    - ```add()``` 会接收另一个 ```Point```，把自身的 x 和 y 值就地加上去（提示：用 ```&mut self```）
    - ```transform()``` 会消耗掉一个已有的 ```Point```（提示：用 ```self```），并把 x 和 y 分别平方，返回一个新的 ```Point```

<details><summary>参考答案（点击展开）</summary>

```rust
struct Point { x: u32, y: u32 }

impl Point {
    fn new(x: u32, y: u32) -> Self {
        Point { x, y }
    }
    fn add(&mut self, other: &Point) {
        self.x += other.x;
        self.y += other.y;
    }
    fn transform(self) -> Point {
        Point { x: self.x * self.x, y: self.y * self.y }
    }
}

fn main() {
    let mut p1 = Point::new(2, 3);
    let p2 = Point::new(10, 20);
    p1.add(&p2);
    println!("After add: x={}, y={}", p1.x, p1.y);           // x=12, y=23
    let p3 = p1.transform();
    println!("After transform: x={}, y={}", p3.x, p3.y);     // x=144, y=529
    // p1 现在不能再用了 —— transform() 把它消耗掉了
}
```

</details>

为什么 `p1` 后来不能再用了？因为 `transform` 的参数写的是 `self`：调用 `p1.transform()`，就是把 `p1` 这个点整个交给了方法，原来的主人不再拥有它。`add` 的参数写的是 `&mut self`，只是借用，所以 `p1` 还归你用。

----
