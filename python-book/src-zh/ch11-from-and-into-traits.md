## Rust 里的类型转换 {#type-conversions-in-rust}

> **你将学到什么：** 用 `From` 和 `Into` 这两个 trait 做零成本的类型转换，用 `TryFrom` 做可能失败的转换，
> `impl From<A> for B` 是怎样自动生成 `Into` 的，还有字符串转换的常见写法。
>
> **难度：** 🟡 中等

Python 做类型转换，靠的是调用构造函数：`int("42")`、`str(42)`、`float("3.14")`。Rust 用的是 `From` 和 `Into` 这两个 trait，做的是类型安全的转换。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **类型转换（type conversion）**：把一个值从一种类型换成另一种类型，比如把文字 `"42"` 换成整数 `42`。
> - **构造函数（constructor）**：Python 里“类名加括号”的那种写法，比如 `int("42")`、`str(42)`。括号里放进一个值，它就造出一个新东西；放进的是别的类型的值，也就顺带完成了转换。
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。一个类型把清单上的事都做到了，就叫“实现了这个 trait”。
> - **`From` 和 `Into`**：标准库里现成的两张清单，专门管类型转换。`From` 说的是“我会从某种类型的值变过来”，`Into` 说的是“我能变成某种类型”。
> - **零成本（zero-cost）**：写起来更省事的写法，编译出来的代码却和亲手写的高效代码一样快，不多花运行时间。`From`、`Into` 这套写法就属于这一种。
> - **类型安全（type-safe）**：每个值是什么类型，都写得明明白白，由编译器负责检查；类型对不上，程序就通不过编译。

先打个比方。

> **💡 生活比喻**
> 华氏度和摄氏度之间换算温度，靠的是一张换算表：华氏温度先减 32，再乘 5，再除以 9。这张表只需要写一次，贴在墙上。之后不管你怎么开口问——“这个华氏温度换成摄氏度是多少？”或者“把这个华氏温度变成摄氏度”——大家查的都是同一张表。
>
> 对应到程序里：手里用华氏度记的温度是一种类型（`Fahrenheit`），换算出来的摄氏温度是另一种类型（`Celsius`）；墙上那张换算表，就是实现了 `From` trait；两种问法，就是 `Celsius::from(...)` 和 `.into()` 这两种写法。

### Python 里的类型转换

```python
# Python — explicit constructors for conversion
x = int("42")           # str → int (can raise ValueError)
s = str(42)             # int → str
f = float("3.14")       # str → float
lst = list((1, 2, 3))   # tuple → list

# Custom conversion via __init__ or class methods
class Celsius:
    def __init__(self, temp: float):
        self.temp = temp

    @classmethod
    def from_fahrenheit(cls, f: float) -> "Celsius":
        return cls((f - 32.0) * 5.0 / 9.0)

c = Celsius.from_fahrenheit(212.0)  # 100.0°C
```

这段 Python 代码分两部分。注释说的是：上面一部分用明写的构造函数做转换；下面一部分是自定义的转换，靠 `__init__` 或者类方法来完成。

- `int("42")` 把字符串变成整数。字符串不是数字时，它会抛出 `ValueError`（值错误）异常。
- `str(42)` 把整数变成字符串，`float("3.14")` 把字符串变成小数，`list((1, 2, 3))` 把元组变成列表。
- `Celsius` 类用 `__init__` 存下一个温度，再用类方法 `from_fahrenheit` 做换算：华氏温度减 32.0，乘 5.0，再除以 9.0。所以 `Celsius.from_fahrenheit(212.0)` 得到的是 100.0°C。

留意 `from_fahrenheit` 这个名字和它的作用。下面 Rust 里的 `from` 做的正是同一件事。

### Rust 里的 From 和 Into {#rust-frominto}

```rust
// Rust —— From trait 专门用来定义转换
// 只要实现了 From<T>，Into<U> 就自动有了！

struct Celsius(f64);
struct Fahrenheit(f64);

impl From<Fahrenheit> for Celsius {
    fn from(f: Fahrenheit) -> Self {
        Celsius((f.0 - 32.0) * 5.0 / 9.0)
    }
}

// 现在两种写法都能用：
let c1 = Celsius::from(Fahrenheit(212.0));    // 明写 From
let c2: Celsius = Fahrenheit(212.0).into();   // Into（自动生成的）

// 字符串转换：
let s: String = String::from("hello");         // &str → String
let s: String = "hello".to_string();           // 同一件事
let s: String = "hello".into();                // 也行（因为已经实现了 From）

let num: i64 = 42i32.into();                   // i32 → i64（不会丢信息，所以有 From）
// let small: i32 = 42i64.into();              // ❌ i64 → i32 可能丢数据 —— 所以没有 From

// 可能失败的转换，用 TryFrom：
let n: Result<i32, _> = "42".parse();          // str → i32（可能失败）
let n: i32 = "42".parse().unwrap();            // 不是数字就会 panic
let n: i32 = "42".parse()?;                    // 用 ? 把错误传给调用者
```

对照着看，这段代码做了三件事。

- `struct Celsius(f64);` 定义了一个类型。这种写法叫**元组结构体**（tuple struct）：不给字段起名字，括号里直接写字段的类型。`f.0` 就是取 `f` 的第 0 个字段，也就是 `Fahrenheit` 里存的那个数。
- `impl From<Fahrenheit> for Celsius` 读作“为 `Celsius` 实现 `From<Fahrenheit>`”，意思是：“给我一个 `Fahrenheit`，我知道怎样造出一个 `Celsius`。”清单上只有一个方法 `from`，里面写的就是换算公式。`Self` 指的是正在实现这个 trait 的类型，在这里就是 `Celsius`。
- 写好这一张清单，两种写法就都能用了：`Celsius::from(Fahrenheit(212.0))` 是由 `Celsius` 出面来“收”，`Fahrenheit(212.0).into()` 是由手里的值出面去“变”。它们算出来是同一个摄氏温度。`.into()` 不是你写的，它是自动来的，下一节专门讲。

后面几行是字符串和数字的转换，有三点要留意。

- 把 `&str` 变成 `String` 有三种写法：`String::from("hello")`、`"hello".to_string()`、`"hello".into()`。第三种能行，是因为 `String` 实现了 `From<&str>`。
- 用 `.into()` 时要写明目标类型，比如 `let s: String = ...`、`let c2: Celsius = ...`。一个值能 `.into()` 成好几种类型，不写明的话，编译器不知道你想要哪一种。
- `42i32.into()` 能变成 `i64`，反过来 `42i64.into()` 却变不成 `i32`。`i64` 能装的数比 `i32` 多。从小盒子倒进大盒子不会洒（不丢信息），标准库就提供了 `From`；从大盒子倒进小盒子可能装不下（丢数据），标准库就不提供 `From`，`.into()` 也就用不了。

最后一组是把文字变成数字。这件事可能失败——万一那段文字根本不是数字呢？所以结果装在 `Result` 盒子里，注释里给了三种处理办法。其中 `?` 要用在会返回 `Result` 的函数里面。

> **📖 名词解释**
> - **元组结构体（tuple struct）**：括号里直接写字段类型、不给字段起名的结构体。取字段用编号：`.0` 是第 0 个，`.1` 是第 1 个。
> - **`impl Trait for 类型`**：“为这个类型实现这个 trait”的写法。花括号里要把清单上的方法真正写出来。
> - **`Self`**：在 `impl` 块里指“正在实现这个 trait 的那个类型”。在这里就是 `Celsius`。
> - **`i32`、`i64`、`f64`、`42i32`**：`i32` 和 `i64` 是两种整数类型，名字里的数字是它占的位数；位数越多，能装的数越多。`f64` 是小数类型。`42i32` 是“整数 42，类型指定为 `i32`”的写法，数字后面直接跟类型名。
> - **`String` 和 `&str`**：Rust 里的两种文字类型。`String` 自己拥有文字，可以变长，文字存在堆上（仓库）；`&str` 是借来的一段文字，只是指着某处已有的文字。
> - **`Result`**：一次操作的成功或失败。成功是 `Ok(值)`，失败是 `Err(错误)`。
> - **panic**：程序出错后直接停下来，并打印一条错误信息。`.unwrap()` 的意思是“成功就取出值，失败就 panic”。
> - **`?`**：写在一句可能失败的代码后面，意思是“成功就取出值，接着往下走；失败就把错误交给调用我的人，立刻返回”。

### From 和 Into 的关系

一张图说清 `From` 和 `Into` 的关系。这是一张**流程图**（flowchart）：方框里写内容，带箭头的连线表示“带来”，不带箭头的连线表示“两边相等”。

```mermaid
flowchart TB
    A["impl From&lt;A&gt; for B"] -->|"自动生成"| B["impl Into&lt;B&gt; for A"]
    C["Celsius::from(Fahrenheit(212.0))"] ---|"效果相同"| D["Fahrenheit(212.0).into()"]
    style A fill:#d4edda
    style B fill:#d4edda
```

把图翻译成大白话：

- 上面一行：你写了 `impl From<A> for B`，就自动得到 `impl Into<B> for A`。规则是标准库里现成的：只要 B 实现了 `From<A>`，A 就自动实现了 `Into<B>`。这就是前面说的那张换算表：写一次，两种问法都能用。
- 下面一行：`Celsius::from(Fahrenheit(212.0))` 和 `Fahrenheit(212.0).into()` 的效果相同。
- 涂成绿色的两个方框，就是那条规则的两头。

> **经验法则**：永远只实现 `From`，不要直接实现 `Into`。你实现了 `From<A> for B`，`Into<B> for A` 就白送给你了。

道理就在这里：`Into` 本来就会自动生成，不用你动手写。

***

### 什么时候用 From 和 Into

给自己的类型实现 `From`，写出来的接口别人用起来会顺手得多。看代码：

```rust
// 给你自己的类型实现 From<T>，写出来的接口别人用起来更顺手：

#[derive(Debug)]
struct UserId(i64);

impl From<i64> for UserId {
    fn from(id: i64) -> Self {
        UserId(id)
    }
}

// 这样一来，函数就能接收任何“能变成 UserId”的值：
fn find_user(id: impl Into<UserId>) -> Option<String> {
    let user_id = id.into();
    // ... 查找的具体步骤
    Some(format!("User #{:?}", user_id))
}

find_user(42i64);              // ✅ i64 自动转换成 UserId
find_user(UserId(42));         // ✅ UserId 原样传入
```

`find_user` 的参数写的是 `impl Into<UserId>`，读作“任何能变成 `UserId` 的类型都行”。函数体的第一行 `let user_id = id.into();` 先把传进来的东西统一换成 `UserId`，后面的查找就只跟 `UserId` 打交道。

于是调用的时候传什么都行。`find_user(42i64)` 传进来一个 `i64`，进函数时自动转换。`find_user(UserId(42))` 传进来一个已经包好的 `UserId`，它原样进入函数——因为任何类型都自动会“变成它自己”。

> **💡 生活比喻**
> 检票口只认一种票，可不挑你交上来的是什么：直接交票也行，交能换票的东西也行。检票员第一步先把交上来的东西换成票，后面的流程只跟票打交道。要是没有“先换票”这一步，就得开两个窗口：一个收票，一个收别的。
>
> 对应到程序里：票是 `UserId`；检票口是 `find_user`；“能换票的东西”是实现了 `Into<UserId>` 的类型，比如 `i64`；“先换成票”就是 `id.into()`。开两个窗口，就好比分别写一个收 `i64` 的函数和一个收 `UserId` 的函数。

> **📖 名词解释**
> - **把值包进新类型**：`UserId(i64)` 把一个 `i64` 包起来，造出一个新类型 `UserId`。`UserId(42)` 是造一个值，`user_id.0` 是取出里面的数。这样一来，“用户编号”和随便一个整数就是两种不同的类型，不会互相用错。
> - **`#[derive(Debug)]`**：derive 是“请编译器自动替你写实现”。`Debug` 是“能用 `{:?}` 打印出调试用文字”的本领。第 10 章讲过。
> - **参数里的 `impl Into<UserId>`**：`impl Trait` 是简写，意思是“任何实现了这个 trait 的类型都可以”，和泛型写法 `fn find_user<T: Into<UserId>>(id: T)` 是同一个意思。
> - **`Option<String>`**：盒子里可能装着一段文字（`Some`），也可能什么都没有（`None`）。

***

## TryFrom：可能失败的转换

先打个比方。

> **💡 生活比喻**
> 有的转换怎么都成：摄氏 100 度换成华氏度，永远算得出来。有的转换却要先过一道检查，好比进站的闸机：票有效，闸机打开，放你过去；票无效，闸机把你挡下来，亮灯告诉你哪里不对。闸机不会当场坏掉，它只是给出两种结果当中的一种：通过，或者没通过。
>
> 对应到程序里：闸机是 `TryFrom`；“通过”是 `Ok(值)`，“没通过”是 `Err(错误)`，两种结果合起来就是 `Result` 盒子。

不是所有转换都能成功。Python 的做法是抛出异常；Rust 的做法是用 `TryFrom`，它返回一个 `Result`：

```python
# Python — fallible conversions raise exceptions
try:
    port = int("not_a_number")   # ValueError
except ValueError as e:
    print(f"Invalid: {e}")

# Custom validation in __init__
class Port:
    def __init__(self, value: int):
        if not (1 <= value <= 65535):
            raise ValueError(f"Invalid port: {value}")
        self.value = value

try:
    p = Port(99999)  # ValueError at runtime
except ValueError:
    pass
```

这段 Python 代码的注释说的是：可能失败的转换会抛出异常，自定义的检查写在 `__init__` 里。

- `int("not_a_number")` 想把一段不是数字的文字变成整数，抛出了 `ValueError`。`try/except` 接住它，打印一条以 `Invalid:` 开头的信息。
- `Port` 类把检查写在 `__init__` 里：传进来的值不在 1 到 65535 之间，就抛出 `ValueError`，信息是 `Invalid port: ...` 这样的格式。
- 所以 `Port(99999)` 的错误，要到程序运行的时候（runtime，运行时）才会冒出来。

```rust
use std::num::ParseIntError;

// 内置类型（标准库自带的类型）的 TryFrom
let n: Result<i32, ParseIntError> = "42".try_into();   // Ok(42)
let n: Result<i32, ParseIntError> = "bad".try_into();  // Err(...)

// 自己写 TryFrom，用来做检查
#[derive(Debug)]
struct Port(u16);

#[derive(Debug)]
enum PortError {
    Zero,
}

impl TryFrom<u16> for Port {
    type Error = PortError;

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        match value {
            0 => Err(PortError::Zero),
            1..=65535 => Ok(Port(value)),
        }
    }
}

impl std::fmt::Display for PortError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PortError::Zero => write!(f, "port cannot be zero"),
        }
    }
}

// 用法：
let p: Result<Port, _> = 8080u16.try_into();   // Ok(Port(8080))
let p: Result<Port, _> = 0u16.try_into();       // Err(PortError::Zero)
```

对照着看，Rust 这边分三步。

1. **内置类型**（标准库自带的类型）已经实现了 `TryFrom`。写法是 `.try_into()`，它是 `TryFrom` 的“另一半”，就像 `Into` 之于 `From`。`"42".try_into()` 得到 `Ok(42)`；`"bad".try_into()` 得到 `Err(...)`，里面装的错误类型是 `ParseIntError`（解析整数时出的错）。
2. **给自己的类型写 `TryFrom`**，检查就放在里面。`impl TryFrom<u16> for Port` 的意思是“给我一个 `u16`，我试着造一个 `Port`，可能造不成”。`type Error = PortError;` 写明失败时报哪种错误。`try_from` 里用 `match` 判断：值是 `0`，返回 `Err(PortError::Zero)`；值在 `1..=65535` 之间（`..=` 表示两头都算），返回 `Ok(Port(value))`。
3. **给错误类型实现 `Display`**，是为了能把错误打印成一句看得懂的话：`port cannot be zero`（端口不能是 0）。

最后两行是用法：`8080u16.try_into()` 得到 `Ok(Port(8080))`；`0u16.try_into()` 得到 `Err(PortError::Zero)`。

> **📖 名词解释**
> - **`TryFrom` 和 `TryInto`**：管“可能失败的转换”的两张清单。`TryFrom` 是“试着从某种类型变过来”，方法是 `try_from`；`TryInto` 是“试着变成某种类型”，方法是 `.try_into()`。和 `From`、`Into` 一样，你只需要实现 `TryFrom`，`TryInto` 是自动送的。
> - **`u16`**：无符号的 16 位整数，只能装 0 到 65535，不能装负数。
> - **端口（port）**：网络程序收发数据用的“门牌号”，范围是 0 到 65535。
> - **关联类型（associated type）**：清单上留的一个空，谁来照着做，谁就把它填上。`type Error = PortError;` 填的是“出错时报哪种错误”。
> - **`match`**：多选一的判断。把每种情况列出来，逐一写出对应的结果。
> - **`Display`**：规定“怎样打印成给人看的文字”的 trait，第 10 章讲过。实现了它，这个值就能用 `{}` 打印。错误类型实现了 `Display`，打印出来的错误信息才是一句人话。

> **Python → Rust 的思路对照**：`TryFrom` 相当于一个会检查、并且可能失败的 `__init__`。但它不抛异常，而是返回 `Result`——所以调用的人**必须**处理出错的情况。

***

## 字符串转换的常见写法 {#string-conversion-patterns}

对 Python 程序员来说，字符串是在转换上最容易让人糊涂的地方：

> **📖 名词解释**
> - **`String`**：自己拥有文字的字符串类型，可以变长，文字存在堆上。
> - **`&str`**：借来的一段文字。它不拥有文字，只记着“文字在哪儿、有多长”。
> - **分配（allocation）**：在内存里给数据找一块地方放。要在堆上放东西，就得先分配。
> - **借用（`&`）**：向主人借来用一用，不拿走。
> - **`Display` 和 `ToString`**：`Display` 规定“怎样打印成给人看的文字”；`ToString` 提供一个 `.to_string()` 方法，把值变成 `String`。

```rust
// String → &str（借用，不花钱）
let s = String::from("hello");
let r: &str = &s;              // 自动发生 Deref 强制转换
let r: &str = s.as_str();     // 明写出来

// &str → String（要分配内存，占地方）
let r: &str = "hello";
let s1 = String::from(r);     // From trait
let s2 = r.to_string();       // ToString trait（靠 Display 才有）
let s3: String = r.into();    // Into trait

// 数字 → 字符串
let s = 42.to_string();       // "42" —— 相当于 Python 的 str(42)
let s = format!("{:.2}", 3.14); // "3.14" —— 相当于 Python 的 f"{3.14:.2f}"

// 字符串 → 数字
let n: i32 = "42".parse().unwrap();       // 相当于 Python 的 int("42")
let f: f64 = "3.14".parse().unwrap();     // 相当于 Python 的 float("3.14")

// 自己的类型 → 字符串（实现 Display）
use std::fmt;

struct Point { x: f64, y: f64 }

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

let p = Point { x: 1.0, y: 2.0 };
println!("{p}");                // (1, 2) —— 相当于 Python 的 __str__
let s = p.to_string();         // 这样也行！有了 Display，ToString 就白送了。
```

四个方向，各记一件事。

- **`String` → `&str`**：只是借出来看，文字没有复制，所以“不花钱”。`&s` 能直接当 `&str` 用，是编译器自动做了转换，叫 **`Deref` 强制转换**（deref coercion）：需要 `&str` 的地方，你给的是 `&String`，它自动帮你转过去。
- **`&str` → `String`**：要新造一份文字，得在堆上分配内存，所以有代价。
- **数字和字符串之间**：数字变字符串不会失败；字符串变数字可能失败，因为那段文字未必是数字。所以 `parse()` 给出的是 `Result`，例子里用 `.unwrap()` 直接取出值。
- **自己的类型变字符串**：实现 `Display` 就行。这又是“写好一个，白送一个”：有了 `Display`，`ToString`（也就是 `.to_string()`）就自动有了。

### 转换速查表

| Python | Rust | 说明 |
|--------|------|-------|
| `str(x)` | `x.to_string()` | 需要实现 `Display` |
| `int("42")` | `"42".parse::<i32>()` | 返回 `Result` |
| `float("3.14")` | `"3.14".parse::<f64>()` | 返回 `Result` |
| `list(iter)` | `iter.collect::<Vec<_>>()` | 需要写明类型 |
| `dict(pairs)` | `pairs.collect::<HashMap<_,_>>()` | 需要写明类型 |
| `bool(x)` | 没有直接对应的写法 | 用明确的判断条件 |
| `MyClass(x)` | `MyClass::from(x)` | 实现 `From<T>` |
| `MyClass(x)`（带检查） | `MyClass::try_from(x)?` | 实现 `TryFrom<T>` |

表里有两处写法要说明一下。

- `::<类型>`：`"42".parse::<i32>()` 读作“把 `"42"` 解析成 `i32`”。`parse` 能解析成好几种数字类型，得告诉它你要哪一种。`::<类型>` 就是在当场告诉它；前面的例子里用的是另一种办法，写明变量的类型。
- `collect`：`collect` 把元素一个一个收进一种容器，第 12 章细讲。`::<Vec<_>>` 写明收进 `Vec`（能变长的列表）。`_` 是占位符，意思是“这里让编译器自己推断”。`pairs.collect::<HashMap<_,_>>()` 同理：收进 `HashMap`（字典），键和值的类型让编译器推断。

`bool(x)` 那一行的“没有直接对应的写法”是说：Rust 不会自动把任意值当成真或假，要自己写明确的判断条件。

最后两行要连着看。`MyClass(x)` 对应 `MyClass::from(x)`：实现了 `From<T>`，就能用 `MyClass::from(x)` 造出对象。`MyClass(x)` 带检查时，对应 `MyClass::try_from(x)?`：构造时要检查、可能失败的，就实现 `TryFrom<T>`。

***

## 连环转换和错误处理

真实项目里的代码，经常要把好几个转换连成一串来做。比较一下两边的做法：

```python
# Python — chain of conversions with try/except
def parse_config(raw: str) -> tuple[str, int]:
    try:
        host, port_str = raw.split(":")
        port = int(port_str)
        if not (1 <= port <= 65535):
            raise ValueError(f"Bad port: {port}")
        return (host, port)
    except (ValueError, AttributeError) as e:
        raise ConfigError(f"Invalid config: {e}") from e
```

Python 版的 `parse_config`（parse 是“解析”，config 是“配置”）把几个转换串起来，外面包着一层 `try/except`。注释说的就是这个。它做的事是：

1. 把原始字符串按冒号 `:` 切成两半：主机名 `host` 和端口字符串 `port_str`。
2. 把端口字符串转成整数。
3. 检查端口是否在 1 到 65535 之间，不在就抛出 `ValueError`，信息是 `Bad port: ...`。
4. 都通过了，返回 `(host, port)`。

中间任何一步出了错，都由 `except` 接住，再包成 `ConfigError` 重新抛出，`from e` 记下了最初的原因。接住的不只是 `ValueError`，还有 `AttributeError`：那是“这个对象没有这个属性”的错，比如 `raw` 不是字符串、没有 `.split` 方法时就会出错。

```rust
fn parse_config(raw: &str) -> Result<(String, u16), String> {
    let (host, port_str) = raw
        .split_once(':')
        .ok_or_else(|| "missing ':' separator".to_string())?;

    let port: u16 = port_str
        .parse()
        .map_err(|e| format!("invalid port: {e}"))?;

    if port == 0 {
        return Err("port cannot be zero".to_string());
    }

    Ok((host.to_string(), port))
}

fn main() {
    match parse_config("localhost:8080") {
        Ok((host, port)) => println!("Connecting to {host}:{port}"),
        Err(e) => eprintln!("Config error: {e}"),
    }
}
```

Rust 版做的是同一件事，却没有 `try`。先过一遍每一步：

- 返回类型是 `Result<(String, u16), String>`：成功时给一个元组（主机名，端口），失败时给一段文字当错误信息。
- `raw.split_once(':')` 在第一个冒号处把字符串切成两半。切不成时，它给的是一个空盒子 `None`。`.ok_or_else(...)` 的意思是“要是 `None`，就配上这段错误信息”：`missing ':' separator`（缺少冒号分隔符）。行尾的 `?` 表示：失败了，就从这里带着错误返回。
- `port_str.parse()` 把文字变成 `u16`。`.map_err(...)` 把错误改写成一段更好懂的文字：`invalid port: ...`（端口无效）。行尾又是一个 `?`。
- 端口是 `0` 也不行，直接 `return Err(...)`，信息是 `port cannot be zero`（端口不能是 0）。注意 `u16` 能装的数正好是 0 到 65535，超过 65535 的端口在上一步 `parse()` 就失败了，所以这里只要再排除 0。
- `main` 里用 `match` 接住两种结果：`Ok` 就打印 `Connecting to localhost:8080`，`Err` 就用 `eprintln!` 打印 `Config error: ...`。

> **💡 生活比喻**
> 把函数想成一条走廊。Python 的 `try` 块像一条不知道哪儿有门的走廊：任何一行都可能突然弹出一道门，把你直接送出去。你得逐行读代码，才知道哪一行会出事。Rust 的函数也像一条走廊，可每一道能提前出去的门上都挂着牌子：`?`。扫一眼，哪里能提前走，一目了然。
>
> 对应到程序里：走廊是 `parse_config` 函数；挂 `?` 牌子的门，是可以带着错误提前返回的地方；走廊尽头正常的出口，是最后那句 `Ok(...)`。

> **📖 名词解释**
> - **`.ok_or_else(...)`**：“要是空盒子 `None`，就换成一段错误信息”，把 `Option` 变成 `Result`。
> - **`.map_err(...)`**：成功时原样放过，失败时把错误改写成另一种样子。
> - **闭包（closure）**：`|| ...` 和 `|e| ...` 这样的写法，是一个临时的小函数，第 12 章细讲。
> - **`eprintln!`**：和 `println!` 很像，只是它把文字打印到“标准错误”，也就是专门用来报错的输出通道。

> **关键洞察**：每一个 `?` 都是一个看得见的出口。在 Python 里，`try` 里面的任何一行都可能是抛异常的那一行；在 Rust 里，只有以 `?` 结尾的行才可能出错。
>
> 📌 **另请参阅**：[第 9 章 — 错误处理](ch09-error-handling.md) 深入讲了 `Result`、`?`，以及用 `thiserror` 自定义错误类型。

---

## 练习

<details>
<summary><strong>🏋️ 练习：温度转换库</strong>（点击展开）</summary>

**挑战**：写一个小型的温度转换库：
1. 定义 `Celsius(f64)`、`Fahrenheit(f64)`、`Kelvin(f64)` 三个结构体
2. 实现 `From<Celsius> for Fahrenheit` 和 `From<Celsius> for Kelvin`
3. 实现 `TryFrom<f64> for Kelvin`，拒绝低于绝对零度的值（-273.15°C = 0K）
4. 给这三种类型都实现 `Display`（比如显示成 `"100.00°C"`）

> **📖 名词解释**
> - **摄氏度（Celsius，°C）和华氏度（Fahrenheit，°F）**：两种记温度的单位。华氏度变摄氏度：先减 32，再乘 5，再除以 9。摄氏度变华氏度：先乘 9，再除以 5，再加 32。
> - **开尔文（Kelvin，K）**：科学上常用的一种温度单位，从绝对零度算起，每一度和摄氏度一样大。摄氏度变开尔文：加 273.15。
> - **绝对零度（absolute zero）**：温度的最低点，没有比它更低的温度。它等于 -273.15°C，也就是 0K。所以开氏度不可能是负数。
> - **库（library）**：写好、可以反复使用的一批代码，别人拿去就能直接调用。

<details>
<summary>🔑 参考答案</summary>

```rust
use std::fmt;

struct Celsius(f64);
struct Fahrenheit(f64);
struct Kelvin(f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

impl From<Celsius> for Kelvin {
    fn from(c: Celsius) -> Self {
        Kelvin(c.0 + 273.15)
    }
}

#[derive(Debug)]
struct BelowAbsoluteZero;

impl fmt::Display for BelowAbsoluteZero {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "temperature below absolute zero")
    }
}

impl TryFrom<f64> for Kelvin {
    type Error = BelowAbsoluteZero;

    fn try_from(value: f64) -> Result<Self, Self::Error> {
        if value < 0.0 {
            Err(BelowAbsoluteZero)
        } else {
            Ok(Kelvin(value))
        }
    }
}

impl fmt::Display for Celsius    { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{:.2}°C", self.0) } }
impl fmt::Display for Fahrenheit { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{:.2}°F", self.0) } }
impl fmt::Display for Kelvin     { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{:.2}K",  self.0) } }

fn main() {
    let boiling = Celsius(100.0);
    let f: Fahrenheit = Celsius(100.0).into();
    let k: Kelvin = Celsius(100.0).into();
    println!("{boiling} = {f} = {k}");

    match Kelvin::try_from(-10.0) {
        Ok(k) => println!("{k}"),
        Err(e) => println!("Error: {e}"),
    }
}
```

参考答案的思路是这样的：

- 两个 `From` 里各写一个换算公式。摄氏度变华氏度、摄氏度变开尔文，怎么算都成，所以用 `From`。
- `TryFrom<f64> for Kelvin` 里先检查：值小于 0，就返回 `Err(BelowAbsoluteZero)`；否则返回 `Ok(Kelvin(value))`。`BelowAbsoluteZero` 是自己定义的错误类型，它的 `Display` 把它打印成 `temperature below absolute zero`（温度低于绝对零度）。
- 三个 `Display` 把温度打印成保留两位小数的样子（`{:.2}` 的意思），后面跟上 `°C`、`°F`、`K`。
- `main` 里先把 `Celsius(100.0)` 用 `.into()` 换成华氏度和开尔文，打印出 `100.00°C = 212.00°F = 373.15K`；再试 `Kelvin::try_from(-10.0)`。传进去的 `-10.0` 低于绝对零度，走的是 `Err` 那一支，打印出 `Error: temperature below absolute zero`。

**关键要点**：不会失败的转换交给 `From`（摄氏度换华氏度，永远算得出来）。可能失败的转换交给 `TryFrom`（开氏度不可能是负数）。Python 把这两种情况混在 `__init__` 里；Rust 用类型系统把这两种情况明明白白地区分开。

> **📖 名词解释**
> - **类型系统（type system）**：Rust 给每个值规定的“种类”和规矩，编译器靠检查它们来发现错误。

</details>
</details>

***
