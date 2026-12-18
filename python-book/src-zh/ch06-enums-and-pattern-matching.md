## 代数数据类型和联合类型的对比 {#algebraic-data-types-vs-union-types}

> **你将学到什么：** 能带数据的 Rust 枚举，和 Python 的 `Union` 联合类型相比有什么不同；穷尽的 `match`，和 Python 的 `match/case` 相比有什么不同；怎样用 `Option<T>` 在编译期代替 `None`；还有带守卫（guard）的模式。
>
> **难度：** 🟡 中级

先打个比方。

> **💡 生活比喻**
> Python 的 `Union` 像储物柜门上贴的一张便签：“里面放的可能是圆规、尺子或者橡皮。”便签只是提醒，这三样东西还是各做各的。
> Rust 的枚举像工厂出厂就做好的分类收纳盒：盒盖上印着“一共这几格”，每一格的形状都照着要放的东西专门设计——有的格子放一个数，有的格子放好几样东西。这种盒子还有一条硬规矩：开盒的人必须把每一格都检查过，才算检查完。
>
> 对应到程序里：门上的便签是 `Union` 类型；收纳盒是枚举（enum）；格子是变体（variant）；“每一格都检查过”，就是编译器要求的穷尽匹配。

Python 3.10 引入了 `match` 语句和联合类型。Rust 的枚举走得更远——每个变体可以带不同的数据，而且编译器保证你把每一种情况都处理到。

> **📖 名词解释**
> - **联合类型（union type）**：把几种已有的类型列在一起，意思是“这个值可以是其中任意一种”。Python 里写成 `Union[A, B, C]`，或者 `A | B | C`。它只是一张清单，不会造出一种新的类型。
> - **枚举（enum）**：“多选一”的盒子：一个枚举类型的值，只能是列出来的其中一种情况。Rust 的枚举本身是一种新的类型。
> - **变体（variant）**：枚举盒子里的每一种情况。Rust 的变体可以带数据，不同的变体带的数据可以不一样。
> - **穷尽（exhaustive）**：所有可能的情况一个不落，全都处理到。
> - **模式（pattern）和模式匹配（pattern matching）**：模式是用来比对的一个“样式”；模式匹配是拿一个值去和一连串模式比对，对上哪一个，就走哪一段代码。比对的时候，还能顺手把值里面的零件拆出来，交给几个变量。
> - **代数数据类型（algebraic data type）**：类型理论里的叫法，指“由其他类型组合而成的类型”。组合的办法有两种：“或者”关系——几种情况加在一起，每次只能是其中一种；“并且”关系——几样东西打成一个包，每样都在。标题里的“代数数据类型”，说的就是 Rust 这种每个变体能带数据的枚举。这一章拿它和 Python 的联合类型对比。

### Python 的联合类型和 match

先看 Python 的写法：用 `@dataclass` 定义三种形状（圆、长方形、三角形），再用 `match` 给每一种算面积。

```python
# Python 3.10+ — structural pattern matching
from typing import Union
from dataclasses import dataclass

@dataclass
class Circle:
    radius: float

@dataclass
class Rectangle:
    width: float
    height: float

@dataclass
class Triangle:
    base: float
    height: float

Shape = Union[Circle, Rectangle, Triangle]  # Type alias

def area(shape: Shape) -> float:
    match shape:
        case Circle(radius=r):
            return 3.14159 * r * r
        case Rectangle(width=w, height=h):
            return w * h
        case Triangle(base=b, height=h):
            return 0.5 * b * h
        # No compiler warning if you miss a case!
        # Adding a new shape? grep the codebase and hope you find all match blocks.
```

这段代码有三处要看仔细：

- 第一行注释说，这是 Python 3.10 以后的写法，叫结构化模式匹配。`case Circle(radius=r):` 不只是认出“这是个圆”，还顺手把圆的 `radius` 取出来，存进变量 `r`。
- `Shape = Union[Circle, Rectangle, Triangle]`，行尾的注释写着“类型别名”：它只是给“这三种类型里的任意一种”起了个名字，叫 `Shape`。
- 最后两行注释是这一节的重点：少写一种情况，不会有编译器警告。想新加一种形状？只能用 `grep` 把整个代码库搜一遍，然后祈祷你能把所有的 `match` 块都找全。

> **📖 名词解释**
> - **结构化模式匹配（structural pattern matching）**：Python 3.10 引入的 `match/case` 写法。它不光比较两个值是不是相等，还能“看进值的内部”：认出这是一个 `Circle`，并把里面的 `radius` 取出来交给变量。
> - **类型别名（type alias）**：给某种类型另起的一个名字。这里的 `Shape` 就是“`Circle`、`Rectangle`、`Triangle` 三选一”的别名。
> - **`grep`**：一个在文件里查找文字的命令行工具。“grep the codebase”就是把整个项目的代码搜一遍。

### Rust 的枚举：能带数据的变体

再看 Rust 的写法。同样是三种形状，这一回 `Shape` 是一个枚举，每个变体带着自己要用的数据。

```rust
// Rust —— 枚举的变体可以带数据，编译器强制你做穷尽匹配
enum Shape {
    Circle(f64),                // Circle（圆）带着半径
    Rectangle(f64, f64),        // Rectangle（长方形）带着宽和高
    Triangle { base: f64, height: f64 }, // 带名字的字段也可以
}

fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(r) => std::f64::consts::PI * r * r,
        Shape::Rectangle(w, h) => w * h,
        Shape::Triangle { base, height } => 0.5 * base * height,
        // ❌ 要是你以后加了 Shape::Pentagon，却忘了在这里处理它，
        //    编译器会拒绝构建。用不着 grep。
    }
}
```

`match` 左边的写法也是模式。`Shape::Circle(r)` 的意思是：值是 `Circle` 变体时，就对上这一条，并把变体带的数据交给变量 `r`。`Shape::Triangle { base, height }` 对应带名字的字段：对上以后，直接用 `base` 和 `height` 这两个同名变量。参数里的 `&Shape` 表示把这个形状**借**过来用，不把它拿走。

> **📖 名词解释**
> - **`::`（两个冒号）**：表示“谁里面的什么”。`Shape::Circle` 就是“`Shape` 枚举里的 `Circle` 变体”。
> - **变体带数据的写法**：`Circle(f64)` 是在变体后面加括号，像元组一样按位置带数据；`Triangle { base: f64, height: f64 }` 是让变体带一组有名字的字段；变体名后面什么都不写，就不带数据。

> **关键洞察**：Rust 的 `match` 是**穷尽的**——编译器会检查你是不是把每一个变体都处理到了。给枚举加一个新变体，编译器会明确告诉你哪些 `match` 块需要更新。Python 的 `match` 没有这样的保证。

### 一个枚举，顶替 Python 的好几种写法

Python 里有三种常见的写法，到了 Rust 都可以用枚举来代替。先看 Python 的三种写法：

```python
# Python — several patterns that Rust enums replace:

# 1. String constants
STATUS_PENDING = "pending"
STATUS_ACTIVE = "active"
STATUS_CLOSED = "closed"

# 2. Python Enum (no data)
from enum import Enum
class Status(Enum):
    PENDING = "pending"
    ACTIVE = "active"
    CLOSED = "closed"

# 3. Tagged unions (class + type field)
class Message:
    def __init__(self, kind, **data):
        self.kind = kind
        self.data = data
# Message(kind="text", content="hello")
# Message(kind="image", url="...", width=100)
```

这三种写法依次是：

1. **字符串常量**：用三个字符串 `"pending"`、`"active"`、`"closed"` 表示三种状态。
2. **Python 自带的 `Enum`**（枚举类）：注释说它“不带数据”，每个成员只是一个名字配一个固定值。
3. **带标签的联合（tagged union）**：手工做出来的，一个类加一个类型字段。`Message` 有一个 `kind` 字段当标签，其余的数据全塞在 `data` 里。最后两行注释是调用的例子：一条文字消息，带着 `content`；一条图片消息，带着 `url` 和 `width`。

Rust 这边，一个枚举就全包了，还不止这些：

```rust
// Rust —— 一个枚举就能顶下这三种写法，还不止

// 1. 简单枚举（和 Python 的 Enum 差不多）
enum Status {
    Pending,
    Active,
    Closed,
}

// 2. 带数据的枚举（带标签的联合 —— 类型安全！）
enum Message {
    Text(String),
    Image { url: String, width: u32, height: u32 },
    Quit,                    // 不带数据
    Move { x: i32, y: i32 },
}
```

`Message` 的四个变体长得各不相同，下面这张图把它们画了出来。读法：最上面是枚举 `Message`，四条线各通向一个变体；每个变体前面的 🏷️ 是它的标签（tag）和编号，后面写的是它带了什么数据——`Text` 带一个 `String`，`Image` 带 3 个字段，`Quit` 什么也不带，`Move` 带 2 个字段。

```mermaid
flowchart TD
    E["枚举 Message"] --> T["Text(String)<br/>🏷️ 标签=0 + String 数据"]
    E --> I["Image { url, width, height }<br/>🏷️ 标签=1 + 3 个字段"]
    E --> Q["Quit<br/>🏷️ 标签=2 + 不带数据"]
    E --> M["Move { x, y }<br/>🏷️ 标签=3 + 2 个字段"]
    style E fill:#d4edda,stroke:#28a745
    style T fill:#fff3cd
    style I fill:#fff3cd
    style Q fill:#fff3cd
    style M fill:#fff3cd
```

先打个比方。

> **💡 生活比喻**
> 带数据的枚举像贴了面单的快递箱：面单上的“物品类型”是标签，箱子里装的东西是数据。贴的是“书籍”，里面装的就是书；贴的是“衣物”，里面装的就是衣服。看一眼面单，就知道该按哪套办法来处理这一箱。
>
> 对应到程序里：面单上的物品类型，是编译器给每个变体存的标签；箱子里的东西，是变体带的数据。

> **内存方面的要点**：Rust 的枚举是“带标签的联合”——编译器给它存两样东西：一个判别值（discriminant）标签，外加一块足够装下最大变体的空间。Python 里对应的写法（`Union[str, dict, None]`）没有这么紧凑的存法。

也就是说，一个枚举值占的地方，是按变体里最大的那一个来留的，不管它当时装的是哪一个变体。

> 📌 **另请参阅**：[第 9 章 — 错误处理](ch09-error-handling.md)大量用到了枚举——`Result<T, E>` 和 `Option<T>` 其实都是枚举，要配合 `match` 来用。

> **📖 名词解释**
> - **`Result<T, E>`**：标准库里另一个常用的枚举，表示“一次操作要么成功，要么失败”：成功是 `Ok(结果)`，失败是 `Err(错误)`。

下面这个函数用 `match` 处理一条 `Message`：四个分支正好对应四个变体，每个分支先把变体带的数据取出来，再打印一句话。比如收到图片消息，就打印它的地址和宽高。

```rust
fn process(msg: &Message) {
    match msg {
        Message::Text(content) => println!("Text: {content}"),
        Message::Image { url, width, height } => {
            println!("Image: {url} ({width}x{height})")
        }
        Message::Quit => println!("Quitting"),
        Message::Move { x, y } => println!("Moving to ({x}, {y})"),
    }
}
```

***

## 穷尽的模式匹配 {#exhaustive-pattern-matching}

先打个比方。

> **💡 生活比喻**
> 枚举的全部变体像一张花名册，你写的每一个 `match` 像一张点名表。Rust 的编译器是拿着花名册核对的老师：点名表上少一个名字，就不让你下课。以后班里转来新同学（你给枚举加了新变体），你写过的每一张点名表都立刻“少了一个人”，老师会一张一张地告诉你哪里要补。
> Python 的 `match` 没有这位老师：点名表少写一行，没有人发现。
>
> 对应到程序里：花名册是枚举的全部变体；点名表是 `match`；老师拿着花名册核对，就是编译器的穷尽检查。

### Python 的 match：不穷尽

先看 Python。下面的 `describe` 函数把 0 和 1 翻译成英文单词：

```python
# Python — the wildcard case is optional, no compiler help
def describe(value):
    match value:
        case 0:
            return "zero"
        case 1:
            return "one"
        # If you forget the default, Python returns None silently.
        # No warning, no error.

describe(42)  # Returns None — a silent bug
```

头一行注释说：兜底的通配符分支（`case _:`）写不写都行，没有编译器帮忙。中间两行注释说：要是忘了写兜底分支，Python 会一声不响地返回 `None`——不警告，也不报错。最后一行调用 `describe(42)`：42 既不是 0 也不是 1，哪个分支都对不上，函数返回 `None`。行尾的注释说，这是一个悄悄潜伏的 bug。

### Rust 的 match：编译器强制检查

再看 Rust。还是 `describe` 函数，后面还多了一个处理颜色枚举的 `color_hex` 函数：

```rust
// Rust —— 每一种可能的情况都必须处理
fn describe(value: i32) -> &'static str {
    match value {
        0 => "zero",
        1 => "one",
        // ❌ 要是少了下面这一行，编译器会报错：模式不穷尽（non-exhaustive patterns）：
        //    `i32::MIN..=-1_i32` 和 `2_i32..=i32::MAX` 这两段没有覆盖到
        _ => "other",   // _ 是兜底分支（catch-all）：取值列不完的类型必须加它
    }
}

// 对枚举来说，用不着兜底分支 —— 编译器认识所有的变体：
enum Color { Red, Green, Blue }

fn color_hex(c: Color) -> &'static str {
    match c {
        Color::Red => "#ff0000",
        Color::Green => "#00ff00",
        Color::Blue => "#0000ff",
        // 不需要 _ —— 所有的变体都覆盖到了
        // 以后加了 Color::Yellow → 这里就会报编译错误
    }
}
```

这两段代码说的是同一件事：编译器认识一种类型的全部可能取值。

- `i32` 能取的值多到列不完，编译器没法等你把每个数都写出来，所以要求最后加一条兜底的 `_`。注释里的 ❌ 是在提醒你：少了这一条，编译器会报“模式不穷尽”，还会指出哪两段取值没覆盖到——`i32::MIN..=-1_i32` 是所有比 0 小的数，`2_i32..=i32::MAX` 是所有比 1 大的数。
- 枚举就不一样了。`Color` 只有 `Red`、`Green`、`Blue` 三个变体，编译器手里有完整名单，三个分支写全了就用不着 `_`。注释里“以后加了 `Color::Yellow` → 这里就会报编译错误”，就是前面“关键洞察”说的那件事：给枚举加一个新变体，编译器会告诉你哪些 `match` 需要更新。

> **📖 名词解释**
> - **通配符（wildcard）**：`_` 这个特殊的模式，对得上任何值，相当于 Python 的 `case _:`。
> - **兜底分支（catch-all）**：用 `_` 写的最后一条分支，意思是“其余情况都归我”。对取值列不完的类型（注释里说的 open-ended types），必须有它。

### 模式匹配的几种功能

Rust 的 `match` 还有几样好用的功能，下面这段代码一共展示了三样：

```rust
// 一次匹配多个值（就像 Python 的 case 1 | 2 | 3:）
match value {
    1 | 2 | 3 => println!("small"),
    4..=9 => println!("medium"),    // 范围模式
    _ => println!("large"),
}

// 守卫（就像 Python 的 case x if x > 0:）
match temperature {
    t if t > 100 => println!("boiling"),
    t if t < 0 => println!("freezing"),
    t => println!("normal: {t}°"),
}

// 嵌套解构
let point = (3, (4, 5));
match point {
    (0, _) => println!("on y-axis"),
    (_, (0, _)) => println!("y=0"),
    (x, (y, z)) => println!("x={x}, y={y}, z={z}"),
}
```

1. **一个分支对多个值**：`1 | 2 | 3` 表示 1、2、3 都走这一条分支，竖线读作“或者”，就像 Python 的 `case 1 | 2 | 3:`。`4..=9` 是范围模式，表示从 4 到 9，两头都算。所以 `value` 是 1 到 3 时打印 `small`，4 到 9 时打印 `medium`，其余打印 `large`。
2. **守卫（guard）**：在分支后面再跟一个 `if` 条件，比如 `t if t > 100`。先要对上模式，再要求条件成立，才走这一条分支，就像 Python 的 `case x if x > 0:`。所以温度高于 100 打印 `boiling`（沸腾），低于 0 打印 `freezing`（结冰），其余打印 `normal`（正常）和当时的温度。
3. **嵌套解构**：`point` 是一个“元组套元组”的值 `(3, (4, 5))`。模式 `(x, (y, z))` 先把外层拆成 `x` 和里层的元组，再把里层拆成 `y` 和 `z`，于是 `x` 是 3，`y` 是 4，`z` 是 5，打印出 `x=3, y=4, z=5`。前两条分支是另外两种拆法：`(0, _)` 只看外层的第一个是不是 0；`(_, (0, _))` 只看里层的第一个是不是 0。

> **📖 名词解释**
> - **或模式**：用竖线 `|` 把几个模式连起来，对上其中任何一个都算。
> - **范围模式（range pattern）**：`4..=9` 这样的写法，表示从 4 到 9 的一段范围，两头的数都包含在内。
> - **守卫（match guard）**：分支后面附加的 `if` 条件。
> - **解构（destructuring）**：把一个打包好的值拆开，把里面的零件分别交给几个变量。“嵌套解构”就是拆开一层以后，里面还有打包的东西，接着再拆。

***

## 用 Option 安全地处理 None {#option-for-none-safety}

`Option<T>` 是对 Python 程序员来说最重要的一个 Rust 枚举。它用一种类型安全的办法，代替了 `None`。

先打个比方。

> **💡 生活比喻**
> `Option` 是一个盒子，里面可能有东西，也可能是空的：有东西时叫 `Some`，里面装着那样东西；空的时候叫 `None`。这种盒子有条规矩：不先打开看一眼里面有没有东西，就不能伸手去拿。
> Python 的 `None` 没有这条规矩。它像一个没贴任何标签的空格子，和装了东西的格子看起来一模一样，你随手就去拿，等到用的时候才发现里面什么都没有。
>
> 对应到程序里：打开盒子看一眼，就是下面要讲的 `match` 或者 `if let`。不检查就伸手去拿，在 Python 里是程序跑起来才出错，在 Rust 里是编译器在编译期就拦住你。

> **📖 名词解释**
> - **`Option<T>`**：Rust 标准库里现成的枚举，只有两种情况：`Some(值)`，盒子里有东西；`None`，盒子是空的。尖括号里的 `T` 是一个“空格”，用的时候把具体的类型填进去。比如 `Option<User>` 就是“要么有一个用户，要么没有”。
> - **类型安全（type-safe）**：类型上的规矩由编译器盯着，不合规矩的用法在编译期就被拦下来。比如把一个 `Option<User>` 当成普通的 `User` 来用，编译器会报错。
> - **编译期（compile time）**：程序还没跑、编译器正在检查代码的那段时间。错误在这时被发现，比等程序跑起来（运行时）才出错要好。

### Python 的 None

先看 Python。下面的 `find_user` 按编号找用户，返回类型里带着 `None`：

```python
# Python — None is a value that can appear anywhere
def find_user(user_id: int) -> dict | None:
    users = {1: {"name": "Alice"}}
    return users.get(user_id)

user = find_user(999)
# user is None — but nothing forces you to check!
print(user["name"])  # 💥 TypeError at runtime
```

头一行注释说：`None` 是一个可以出现在任何地方的值。返回类型 `dict | None` 的意思是“返回一个字典，或者 `None`”。`users.get(user_id)` 是按键查字典，查不到就给 `None`。字典里只存了 1 号用户，所以 `find_user(999)` 找不到人，`user` 是 `None`——可注释接着说，没有任何东西逼你先检查一下！于是最后一行 `print(user["name"])` 在运行时崩了，报 `TypeError`。

### Rust 的 Option

再看 Rust。同样是按编号找用户，这一回返回类型是 `Option<User>`。下面用四种办法来处理它：

```rust
// Rust —— Option<T> 逼着你把 None 的情况处理掉
fn find_user(user_id: i64) -> Option<User> {
    let users = HashMap::from([(1, User { name: "Alice".into() })]);
    users.get(&user_id).cloned()
}

let user = find_user(999);
// user 是 Option<User> —— 不处理 None 的情况，你就没法用它

// 方法 1：match
match find_user(999) {
    Some(user) => println!("Found: {}", user.name),
    None => println!("Not found"),
}

// 方法 2：if let（就像 Python 的 if (x := expr) is not None）
if let Some(user) = find_user(1) {
    println!("Found: {}", user.name);
}

// 方法 3：unwrap_or
let name = find_user(999)
    .map(|u| u.name)
    .unwrap_or_else(|| "Unknown".to_string());

// 方法 4：? 运算符（用在返回 Option 的函数里）
fn get_user_name(id: i64) -> Option<String> {
    let user = find_user(id)?;     // 找不到就提前返回 None
    Some(user.name)
}
```

四种办法分别做了什么：

- **方法 1，`match`**：`find_user(999)` 找不到人，对上 `None` 这一条分支，打印 `Not found`。
- **方法 2，`if let`**：只关心“有东西”这一种情况。`if let Some(user) = find_user(1)` 的意思是：如果结果是 `Some`，就把里面的用户交给 `user`，执行花括号里的代码；如果是 `None`，就整段跳过。这里找得到 1 号用户，所以打印 `Found: Alice`。
- **方法 3，`unwrap_or`**：找不到就改用默认值。`.map(|u| u.name)` 的意思是“如果有用户，就把盒子里的用户换成它的名字”；`.unwrap_or_else(|| "Unknown".to_string())` 的意思是“如果盒子是空的，就现算一个默认值”，这里算出来是 `Unknown`。
- **方法 4，`?` 运算符**：写在 `find_user(id)?` 里。找到了，就把用户从盒子里取出来，交给 `user`；找不到，函数立刻返回 `None`，后面那行 `Some(user.name)` 根本不执行。

`find_user` 自己只做两步：`HashMap::from([...])` 用现成的键值对造一张哈希表（`HashMap`，相当于 Python 的字典）；`.get(&user_id)` 查表，`.cloned()` 把查到的用户复制一份。找得到，结果是装着用户的 `Some`；找不到，结果就是 `None`。所以它的返回类型是 `Option<User>`。

> **📖 名词解释**
> - **`if let`**：`match` 的简写，只写“有东西”这一个分支。它相当于 Python 的 `if (x := expr) is not None`：先把表达式的结果赋给 `x`，有值才进 `if`。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数。`|u| u.name` 读作“给它一个 `u`，它交回 `u.name`”；两根竖杆挨在一起写成 `||`，表示不需要输入。
> - **`map`**：盒子里有东西，就按你给的办法把它变成另一样东西；盒子是空的，就还是空的。
> - **`unwrap_or` 和 `unwrap_or_else`**：盒子空了就改用默认值。前者直接给一个现成的值；后者给一个闭包，等到真的空了才去算。
> - **`?` 运算符**：写在可能失败的调用后面。结果是 `None`，函数就立刻返回 `None`；结果是 `Some`，就把里面的值取出来接着往下走。

### Option 的方法：对应的 Python 写法

下表是“想做什么”对照着 Python 和 Rust 的写法。表里的 `opt` 是一个 `Option` 值：

| 想做什么 | Python | Rust |
|---------|--------|------|
| 检查有没有值 | `if x is not None:` | `if let Some(x) = opt {` |
| 给一个默认值 | `x or default` | `opt.unwrap_or(default)` |
| 默认值要现算 | `x or compute()` | `opt.unwrap_or_else(\|\| compute())` |
| 有值就变换，没值还是空 | `f(x) if x else None` | `opt.map(f)` |
| 一层一层往下取 | `x and x.attr and x.attr.method()` | `opt.and_then(\|x\| x.method())` |
| 没有值就崩溃 | 没法阻止 | `opt.unwrap()`（panic）或 `opt.expect("msg")` |
| 没有值就报错 | `x if x else raise` | `opt.ok_or(Error)?` |

读表的时候注意两点：

- “没有值就崩溃”这一行，Python 那格写着“没法阻止”：值是 `None` 时程序照样往下跑、照样崩，没有东西提前拦住。Rust 这边的 `opt.unwrap()` 和 `opt.expect("msg")` 是你主动选的“空了就崩”（panic，程序当场崩溃）；两者相比，后者崩溃时还会带上你写的提示信息 `msg`。
- “没有值就报错”这一行：`opt.ok_or(Error)?` 的意思是，盒子空了，就把它变成一个错误，再用 `?` 立刻返回出去。Python 那格的 `x if x else raise` 写的是同一个意思：有值就用 `x`，没值就抛出错误。

---

## 练习

<details>
<summary><strong>🏋️ 练习：形状面积计算器</strong>（点击展开）</summary>

**挑战**：定义一个枚举 `Shape`，带三个变体：`Circle(f64)`（半径）、`Rectangle(f64, f64)`（宽、高）和 `Triangle(f64, f64)`（底、高）。用 `match` 实现一个方法 `fn area(&self) -> f64`。三种形状各创建一个，把面积打印出来。

<details>
<summary>🔑 参考答案</summary>

```rust
use std::f64::consts::PI;

enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
    Triangle(f64, f64),
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(r) => PI * r * r,
            Shape::Rectangle(w, h) => w * h,
            Shape::Triangle(b, h) => 0.5 * b * h,
        }
    }
}

fn main() {
    let shapes = [
        Shape::Circle(5.0),
        Shape::Rectangle(4.0, 6.0),
        Shape::Triangle(3.0, 8.0),
    ];
    for shape in &shapes {
        println!("Area: {:.2}", shape.area());
    }
}
```

答案里的 `match` 和本章开头那个一样，只是这次把 `area` 做成了 `Shape` 自己的方法，写进 `impl Shape { ... }` 里，对 `self`（调用方法的那个形状本身）做匹配。`main` 里把三种形状放进一个数组，逐个打印面积；`{:.2}` 表示保留两位小数。

**关键要点**：Rust 的枚举顶替了 Python 里“`Union[Circle, Rectangle, Triangle]` 加上一串 `isinstance()` 检查”的写法。编译器保证你处理到每一个变体——新加一种形状却不更新 `area()`，就是一个编译错误。

</details>
</details>

***
