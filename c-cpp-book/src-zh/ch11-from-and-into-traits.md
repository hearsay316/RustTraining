# Rust 的 From 和 Into trait {#rust-from-and-into-traits}

> **你将学到什么：** Rust 里管类型转换的几个 trait——用 `From<T>` 和 `Into<T>` 做**不会失败的转换**（infallible conversion），用 `TryFrom` 和 `TryInto` 做**可能失败的转换**（fallible conversion）。只要你实现了 `From`，`Into` 就白送给你。它们取代了 C++ 里的转换运算符和构造函数。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **类型转换（type conversion）**：把一个值从一种类型换成另一种类型。比如把一段文字变成一个 `String`，把 `true` 变成数字 `1`。
> - **`From` 和 `Into`**：标准库里现成的两张 trait 清单（第 10 章讲过，trait 就是“能力清单”），专门管类型转换。`From` 说的是“我会从某种类型的值变过来”，`Into` 说的是“我能变成某种类型”。
> - **尖括号 `<T>`**：第 10 章讲过的泛型写法，像带“空格”的模板，用的时候把具体类型填进去。`From<T>` 的尖括号里写的是“从哪种类型变过来”，`Into<T>` 里写的是“要变成哪种类型”。
> - **不会失败的转换（infallible conversion）**：每一个值都转得成，不存在“转不了”的情况。
> - **可能失败的转换（fallible conversion）**：有的值转得过去，有的转不过去，比如数太大，小的类型装不下，所以得提前想好“失败了怎么办”。管这类转换的是 `TryFrom` 和 `TryInto` 这两张清单，名字里的 Try 就是“试一试”。
> - **C++ 的转换运算符（conversion operator）和构造函数（constructor）**：C++ 让一种类型变成另一种类型的两种办法。构造函数是类里“类名加上括号”的那种函数：括号里放进另一种类型的值，它就造出本类的一个对象，转换也就顺带完成了。转换运算符是写在类里的另一种特殊成员函数，比如 `operator int()`，它让本类的对象能变成 `int`。

> **💡 生活比喻**
> 把一次类型转换想成一张贴在墙上的换算表，上面写着“怎样从这种东西得到那种东西”。这张表只需要写一次，贴在“要变成的那种类型”的墙上。之后不管你从哪一边开口，大家查的都是同一张表：可以站在墙这边说“请从一组数变过来”，也可以站在另一边说“请把我变成墙上写的这种类型”。
>
> 对应到程序里：墙上的换算表就是你写下的 `From` 实现；前一种说法是 `Point::from((40, 42))`，后一种说法是 `.into()`。下面第一条说 `From` 和 `Into` “互补”，意思就是：同一张表，从两个方向各看一眼。

- ```From``` 和 ```Into``` 是一对互补的 trait，都是为了方便类型转换
- 通常由类型来实现 ```From``` 这个 trait。```String::from("Rust")``` 把一个 ```&str``` 转换成 ```String```。
只要 ```From<T> for U``` 存在，Rust 就会同时提供 ```Into<U> for T```，所以 ```let s: String = "Rust".into();``` 也行
```rust
struct Point {x: u32, y: u32}
// 从一个元组造出一个 Point
impl From<(u32, u32)> for Point {
    fn from(xy : (u32, u32)) -> Self {
        Point {x : xy.0, y: xy.1}       // 用元组里的元素造出 Point
    }
}
fn main() {
    let s = String::from("Rust");
    let x = u32::from(true);
    let p = Point::from((40, 42));
    // let p : Point = (40,42).into(); // 和上面那句意思相同的另一种写法
    println!("s: {s} x:{x} p.x:{} p.y {}", p.x, p.y);   
}
```

这段程序打印出来的是 `s: Rust x:1 p.x:40 p.y 42`。

> **📖 名词解释**
> - **元组（tuple）**：第 5 章讲过。把几个值按顺序打包成的一组，比如 `(40, 42)`。用序号取里面的值：`.0` 是第一个，`.1` 是第二个。
> - **`&str` 和 `String`**：都是文字。`&str` 是借来只读的一段文字，`String` 是归你自己所有、可以改动的文字。
> - **`Self`**：写在 trait 的实现里，指“正在实现这个 trait 的那个类型”。在这里就是 `Point`。
> - **`u32::from(true)`**：标准库已经替 `u32` 实现好了“从 `bool` 变过来”：`true` 变成 `1`，`false` 变成 `0`。

留意被注释掉的那一行：它用的是 `.into()`，而且写明了 `: Point`。用 `.into()` 的时候，通常要写明“要变成哪种类型”，因为一个值也许能变成好几种类型，编译器得知道你想要哪一种。

# 练习：From 和 Into {#exercise-from-and-into}
- 给 ```Point``` 实现一个 ```From``` trait，把它转换成一种叫 ```TransposePoint``` 的类型。```TransposePoint``` 会把 ```Point``` 的 ```x``` 和 ```y``` 两个元素对调

先自己动手写一写，再展开看答案。题目里的 transpose 是“转置”的意思，在这里就是把 `x` 和 `y` 对调：原来的 `(10, 20)`，对调以后就是 `(20, 10)`。

<details><summary>参考答案（点击展开）</summary>

```rust
struct Point { x: u32, y: u32 }
struct TransposePoint { x: u32, y: u32 }

impl From<Point> for TransposePoint {
    fn from(p: Point) -> Self {
        TransposePoint { x: p.y, y: p.x }
    }
}

fn main() {
    let p = Point { x: 10, y: 20 };
    let tp = TransposePoint::from(p);
    println!("Transposed: x={}, y={}", tp.x, tp.y);  // x=20, y=10

    // 用 .into()：只要实现了 From，它就自动可用
    let p2 = Point { x: 3, y: 7 };
    let tp2: TransposePoint = p2.into();
    println!("Transposed: x={}, y={}", tp2.x, tp2.y);  // x=7, y=3
}
// 输出：
// Transposed: x=20, y=10
// Transposed: x=7, y=3
```

</details>

答案里的 `impl From<Point> for TransposePoint` 要读成“给 `TransposePoint` 实现‘从 `Point` 变过来’”。程序打印出来的 `Transposed:` 是“转置之后”的意思。答案里没有写 `Into` 的实现，可 `p2.into()` 照样能用，这就是前面说的“实现了 `From`，`Into` 白送”。

# Rust 的 Default trait {#rust-default-trait}

> **📖 名词解释**
> - **`Default` trait**：标准库里一张管“默认值”的清单，上面只有一件事：给出这个类型的一个默认值。一个类型实现了它，你写 `类型名::default()` 就能拿到默认值。
> - **默认值（default value）**：你没有特别指定时，自动采用的那个值。
> - **派生宏（derive 宏）**：会写代码的代码，像印章。在类型上面盖一下，也就是写一行 `#[derive(...)]`，编译之前它就替你盖出某些 trait 的实现代码。第 10 章用过它。
> - **自定义实现（custom implementation）**：不让编译器代写，自己动手写出 trait 要求的那段代码。

> **💡 生活比喻**
> 新手机一开机，壁纸、铃声、亮度都已经设好了，不用你一样一样去调，这些就是“出厂设置”。有的手机直接用通用的一套，每一项都取这一项自己的常规值；也有的厂家自己定一套，比如把亮度默认设成 42%。
>
> 对应到程序里：出厂设置就是默认值。用通用的一套，就是写 `#[derive(Default)]`，让编译器替你生成；自己定一套，就是手写 `impl Default for CustomPoint { ... }`，里面的 `42` 是你自己选的。

- ```Default``` 可以用来给一种类型定下默认值
    - 类型可以用 ```Derive``` 宏配合 ```Default``` 来实现，也可以自己手写一份自定义实现
```rust
#[derive(Default, Debug)]
struct Point {x: u32, y: u32}
#[derive(Debug)]
struct CustomPoint {x: u32, y: u32}
impl Default for CustomPoint {
    fn default() -> Self {
        CustomPoint {x: 42, y: 42}
    }
}
fn main() {
    let x = Point::default();   // 造出一个 Point{0, 0}
    println!("{x:?}");
    let y = CustomPoint::default();
    println!("{y:?}");
}
```

打印出来的是 `Point { x: 0, y: 0 }` 和 `CustomPoint { x: 42, y: 42 }`。`Point` 用的是派生出来的实现：编译器给每个字段填上它的类型自己的默认值，数字的默认值是 `0`。`CustomPoint` 用的是手写的实现，默认值是你自己定的 `42`。

代码里的 `#[derive(Debug)]` 和 `{x:?}` 是为了打印（第 5 章用过）：`Debug` 是一张管“怎样把值打印出来给人看”的清单，`{:?}` 就是照着这张清单打印的写法。

### Rust 的 Default trait
- ```Default``` trait 有好几种用处，包括下面这些
    - 做一次“部分复制”：只改其中几项，其余的用默认值填上
    - 给 ```Option``` 类型提供一个默认的备选，用在 ```unwrap_or_default()``` 这类方法里
```rust
#[derive(Debug)]
struct CustomPoint {x: u32, y: u32}
impl Default for CustomPoint {
    fn default() -> Self {
        CustomPoint {x: 42, y: 42}
    }
}
fn main() {
    let x = CustomPoint::default();
    // 把 y 改掉，其余元素保持默认值
    let y = CustomPoint {y: 43, ..CustomPoint::default()};
    println!("{x:?} {y:?}");
    let z : Option<CustomPoint> = None;
    // 试着把 unwrap_or_default() 改成 unwrap()
    println!("{:?}", z.unwrap_or_default());
}
```

> **📖 名词解释**
> - **`Option`**：盒子里可能有、也可能没有。有就是 `Some(值)`，没有就是 `None`。代码里的 `let z : Option<CustomPoint> = None;` 造的是一个空盒子。
> - **`unwrap()`**：打开盒子。里面有东西，就把它取出来；盒子是空的，程序就 panic。
> - **`unwrap_or_default()`**：也是打开盒子，但盒子空着的时候不报错，改用默认值顶上。名字里的 `or_default` 就是“要不然就用默认的”。
> - **`..`（结构体更新语法，struct update syntax）**：写在结构体的最后一项，意思是“没写到的字段，都照着后面的那个值抄”。`CustomPoint {y: 43, ..CustomPoint::default()}` 就是“拿一份默认值，只把 `y` 改成 43”。这就是上面说的“部分复制”。
> - **panic（程序崩溃）**：程序发现自己做了做不下去的事，报错并马上停下。

这段程序打印出来的是 `CustomPoint { x: 42, y: 42 }`、`CustomPoint { x: 42, y: 43 }` 和 `CustomPoint { x: 42, y: 42 }`。最后一个是打开空盒子 `z` 的结果：因为用的是 `unwrap_or_default()`，盒子里没有东西，就拿默认值顶上。注释让你试着把它改成 `unwrap()`：那样一来，程序在打开这个空盒子时会 panic，因为盒子里确实什么都没有。

### Rust 里的其他类型转换 {#other-rust-type-conversions}

> **📖 名词解释**
> - **隐式类型转换（implicit type conversion）**：程序不声不响地替你把一种类型变成另一种（“隐式”就是“不明说”）。Rust 不这样做。
> - **显式转换（explicit conversion）**：要换一种类型，必须你自己明明白白地写出来。
> - **`as`**：Rust 的一个关键字，意思是“把这个值直接转成另一种类型”。它写在值和目标类型的中间。
> - **收窄（narrowing）**：把范围大的类型换成范围小的类型，比如从 `u32` 换成 `u8`。小类型装不下的那部分会直接丢掉，这就叫丢失数据（loss of data）。
> - **`try_into()` 和 `TryInto`**：做“可能失败的转换”的办法。它会试一试：转成了，就给出 `Ok(转好的值)`；转不成，就给出 `Err`（出错），不会悄悄丢掉数据。
> - **`Result` 和 `if let`**：`Result` 表示一次操作的成功或失败，成功是 `Ok`，失败是 `Err`。`if let Ok(k) = ...` 的意思是“打开看看：如果是 `Ok`，就把里面的值取出来叫 `k`，再执行大括号里的代码；如果是 `Err`，就跳过大括号”。

> **💡 生活比喻**
> 把大桶里的水倒进小杯子。`as` 是闷头就倒：杯子装不下的水直接溢掉，倒的人不会告诉你。`.into()` 是只允许“肯定装得下”的倒法，比如从小杯子倒进大桶；想反过来从大桶倒进小杯子，编译器根本不让你这么写。`try_into()` 是请一个人帮你试着倒，而且要他明确回话：倒得下就回一句“成了”（`Ok`），倒不下就回一句“没成”（`Err`），水不会悄悄少掉。
>
> 对应到程序里：水是数值，大桶和小杯子是范围不同的类型，倒水是类型转换，溢掉的水是丢失的数据。

- Rust 不支持隐式类型转换，```as``` 可以用来做```explicit```（显式的）转换
- ```as``` 应该尽量少用，因为它会受收窄之类问题的影响，可能丢失数据。一般来说，只要有可能，就更推荐用 ```into()``` 或 ```from()```
```rust
fn main() {
    let f = 42u8;
    // let g : u32 = f;    // 编译不通过
    let g = f as u32;      // 可以，但不推荐。它受收窄方面各种规则的约束
    let g : u32 = f.into(); // 最推荐的写法；不会失败，而且有编译器检查
    // let k : u8 = g.into();  // 编译不通过；收窄可能丢失数据
    
    // 想做收窄的转换，就得用 try_into
    if let Ok(k) = TryInto::<u8>::try_into(g) {
        println!("{k}");
    }
}
```

这段程序只打印一行：`42`。最后那几行的意思是“试一试，把 `g` 转成 `u8`”：`TryInto::<u8>::try_into(g)` 里的 `::<u8>` 是在告诉编译器，目标类型是 `u8`。`g` 是 `42`，`u8` 装得下，所以结果是 `Ok(42)`，于是打印出 `42`。要是 `g` 太大，`u8` 装不下，结果就是 `Err`，大括号里的打印就会被跳过。
