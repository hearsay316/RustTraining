## Rust 里的类型转换 {#type-conversions-in-rust}

> **你将学到什么：** `From`/`Into` 这两个 trait 和 C# 的隐式/显式转换运算符有什么不同；用 `TryFrom`/`TryInto` 做**可能失败的转换**（fallible conversion）；用 `FromStr` 做**解析**（parsing）；还有几套地道的字符串转换写法（“地道”的英文是 idiomatic，意思是 Rust 行家习惯这么写）。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **类型转换（type conversion）**：把一个值从一种类型换成另一种类型。第 3 章讲过。
> - **隐式转换、显式转换（implicit / explicit conversion）**：隐式是“不明说”：你什么都没写，编译器自动替你转；显式是“明说”：要转成哪种类型，你自己写出来。
> - **转换运算符（conversion operator）**：C# 写在类里的一种特殊方法，规定“这个类的对象和别的类型怎样互相变”。代码里的 `implicit operator`、`explicit operator` 就是它。
> - **强制转换（cast）**：在值前面写上括号和目标类型，比如 `(Temperature)37.5`，意思是“把它当成括号里的那种类型”。第 3 章讲过。
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。一个类型把清单上的事都做到了，就叫“实现了这个 trait”。第 3 章见过 `Display`，第 10 章细讲。
> - **`From` 和 `Into`**：标准库里管类型转换的两张清单。`From` 说的是“我会从某种类型的值变过来”；`Into` 说的是“我能变成某种类型”。
> - **`TryFrom` 和 `TryInto`**：也是转换清单，名字里的 Try 是“试一试”：有的值转得成，有的转不成。它俩的关系和 `From`、`Into` 一样，是一对：你写了 `TryFrom`，`TryInto` 就跟着有了。
> - **可能失败的转换（fallible conversion）**：不是每个值都转得成的转换，所以得提前想好“转不成怎么办”。
> - **解析（parse）和 `FromStr`**：把一段文字按规矩读成某种类型的值，叫解析。`FromStr` 是一张“怎样从一段文字读出自己”的清单。第 3 章讲过。
> - **`Display`**：一张“怎样把自己写成给人看的文字”的清单。第 3 章讲过。

C# 用的是隐式转换、显式转换和强制转换运算符。Rust 用的是 `From` 和 `Into` 这两个 trait，做的是安全的、明明白白写出来的转换。

先打个比方。

> **💡 生活比喻**
> 把类型转换想成小卖部墙上贴的一张**兑换规则**，比如“1 个游戏币，换 2 颗糖”。规则只需要写一次，贴在“糖”的那一边，因为它讲的是“糖是怎么换来的”。写好以后，顾客有两种说法：可以老老实实地说“请用游戏币换糖”，也可以只说“帮我换成糖”。两种说法，店员查的都是墙上同一条规则。
>
> 用第二种说法时，一定要说清楚“换成什么”。游戏币能换的东西不止一种，只说“帮我换”，店员不知道该照哪条规则办。
>
> 对应到程序里：墙上的规则，就是你写下的 `From` 实现；第一种说法是 `Temperature::from(100.0)`；第二种说法是 `.into()`；“说清楚换成什么”，就是在变量后面写明类型，比如 `let temp2: Temperature = 37.5.into();`。

### C# 的转换写法

先看 C# 是怎样做的。

```csharp
// C# 的隐式转换和显式转换
public class Temperature
{
    public double Celsius { get; }
    
    public Temperature(double celsius) { Celsius = celsius; }
    
    // 隐式转换
    public static implicit operator double(Temperature t) => t.Celsius;
    
    // 显式转换
    public static explicit operator Temperature(double d) => new Temperature(d);
}

double temp = new Temperature(100.0);  // 隐式
Temperature t = (Temperature)37.5;     // 显式
```

这段 C# 代码的意思是：`Temperature` 是一个表示温度的类，里面存着摄氏度 `Celsius`（一个 `double`）。类里有两行长得很像，它们是 C# 的转换运算符：

- `public static implicit operator double(Temperature t) => t.Celsius;` 读作“把一个 `Temperature` 交给我，我还你一个 `double`”。前面的 `implicit` 说明它是**隐式**的：用的人不用写任何转换的代码，编译器会自动调用它。
- `public static explicit operator Temperature(double d) => new Temperature(d);` 读作“把一个 `double` 交给我，我还你一个 `Temperature`”。前面的 `explicit` 说明它是**显式**的：用的人必须亲口点名要这次转换，编译器才会调用它。

最后两行是在用这两种转换。`double temp = new Temperature(100.0);` 的右边造的是一个 `Temperature`，左边要的却是 `double`，中间什么都没写，是隐式转换在起作用。`Temperature t = (Temperature)37.5;` 里的 `37.5` 只是一个 `double`，前面要写上 `(Temperature)` 点名要一次显式转换。这种括号写法就是第 3 章讲的强制转换。

### Rust 的 From 和 Into {#rust-from-and-into}

再看 Rust。这一段代码先写两条规则，再在 `main` 里用它们。

```rust
#[derive(Debug)]
struct Temperature {
    celsius: f64,
}

impl From<f64> for Temperature {
    fn from(celsius: f64) -> Self {
        Temperature { celsius }
    }
}

impl From<Temperature> for f64 {
    fn from(temp: Temperature) -> f64 {
        temp.celsius
    }
}

fn main() {
    // 用 From
    let temp = Temperature::from(100.0);
    
    // 用 Into（实现了 From 以后，它就自动可用）
    let temp2: Temperature = 37.5.into();
    
    // 用在函数的参数上也行
    fn process_temp(temp: impl Into<Temperature>) {
        let t: Temperature = temp.into();
        println!("Temperature: {:.1}°C", t.celsius);
    }
    
    process_temp(98.6);
    process_temp(Temperature { celsius: 0.0 });
}
```

前半段是两条规则。`impl From<f64> for Temperature { ... }` 读作“给 `Temperature` 实现‘从 `f64` 变过来’”。大括号里的 `fn from(celsius: f64) -> Self` 就是规则本身：收下一个 `f64`，照着它造一个温度交出去。第二条 `impl From<Temperature> for f64` 是反方向的：收下一个温度，把它里面的 `celsius` 交出去，变回一个 `f64`。

后半段是三种用法，和注释一一对应：

- **用 `From`**：`Temperature::from(100.0)`，明明白白地说“从 `100.0` 变过来”。这是比喻里“请用游戏币换糖”的说法。
- **用 `Into`**：`let temp2: Temperature = 37.5.into();`。只说“变成”，不说从哪来，这是比喻里“帮我换成糖”的说法。注意左边写明了 `: Temperature`，这就是“说清楚换成什么”：`37.5` 能变成的东西不止一种（上面两条规则都用得上），不写明的话，编译器不知道你要哪一种。
- **用在函数的参数上**：`fn process_temp(temp: impl Into<Temperature>)` 把参数的类型写成了 `impl Into<Temperature>`，读作“任何能变成 `Temperature` 的类型都行”。函数里用 `temp.into()` 把它变成 `Temperature` 再打印，两次调用打印的是 `Temperature: 98.6°C` 和 `Temperature: 0.0°C`。`98.6`（一个 `f64`）能传进去，一个现成的 `Temperature { celsius: 0.0 }` 也能传进去。`Temperature` 自己也算，因为标准库早就给所有类型写好了一条“从自己变过来”的规则，也就是变成自己，什么都不用做。

你只写了 `From` 这一条规则，`.into()` 却也能用，道理和比喻里一样：同一条规则，从两个方向都能用。标准库的规定是，只要有“从 A 变成 B”的规则，“A 能变成 B”就自动成立，不用你再写一遍。

```mermaid
graph LR
    A["impl From&lt;f64&gt; for Temperature"] -->|"自动生成"| B["impl Into&lt;Temperature&gt; for f64"]
    C["Temperature::from(37.5)"] -->|"显式的写法"| D["Temperature"]
    E["37.5.into()"] -->|"隐式的写法，靠 Into"| D
    F["fn process(t: impl Into&lt;Temperature&gt;)"] -->|"两种都收"| D

    style A fill:#c8e6c9,color:#000
    style B fill:#bbdefb,color:#000
```

上面这张图把 `From` 和 `Into` 的关系画了出来。看图的方法：每个方框是一样东西，箭头是“带来”或者“变成”，箭头上的字说的是这一步在做什么。

图的意思是：绿色底的方框是你亲手写的 `impl From<f64> for Temperature`，它自动带来蓝色底的方框 `impl Into<Temperature> for f64`（箭头上写着“自动生成”）。中间两个方框是两种用法：`Temperature::from(37.5)` 是显式的写法，`37.5.into()` 是隐式的写法（靠 `Into`），两个箭头都指向同一个 `Temperature`。下面的 `fn process(t: impl Into<Temperature>)` 也指向 `Temperature`，箭头上写着“两种都收”：一个数和一个现成的 `Temperature` 都行。

图里把 `.into()` 叫“隐式”，是说它没有明写“从什么、变成什么”，两头是编译器根据上下文推断出来的。它和 C# 的隐式转换分量不同：C# 的隐式转换是你什么都不写，编译器自动转；`.into()` 你还是要写，只是不用把两头都写出来。

> **经验法则**：实现 `From`，`Into` 就白送给你。调用的人两种都能用，哪种读起来顺就用哪种。

“调用的人”就是用你这个类型的人：`Temperature::from(100.0)` 和 `37.5.into()` 两种写法，他挑顺手的用。

> **📖 名词解释**
> - **`impl ... for ...`**：第 3 章讲过的写法，意思是“给某个类型实现某个 trait”。`impl From<f64> for Temperature` 就是“给 `Temperature` 实现‘从 `f64` 变过来’”。
> - **`Self`**：写在 trait 的实现里，指“正在实现这个 trait 的那个类型”。在这里就是 `Temperature`。
> - **`impl Into<Temperature>` 写在参数的位置上**：第 10 章讲过把 `impl Trait` 写在参数上。这里读作“任何实现了 `Into<Temperature>` 的类型都行”，也就是“任何能变成 `Temperature` 的东西”。
> - **`#[derive(Debug)]`**：让编译器替这个类型写好“用调试格式打印”的功能（第 3 章讲过）。

### 用 TryFrom 做可能失败的转换

前面的 `From` 规则，交出去的一定是一个做好的值，没有“失败”这一说。可有的转换不是这样：有的值转得成，有的转不成。这种转换叫**可能失败的转换**（fallible conversion），用的是 `TryFrom`。

还是那个小卖部，这次多了一道验货。

> **💡 生活比喻**
> 有的兑换规则要先验货。拿着一张钞票到柜台换零钱，店员先对着光看一看：是真的，就照规矩换，把钱递给你；看出是假钞，就把钞票退回来，再说一句“这张是假的，换不了”。柜台不会闷声不响地递给你一堆不能用的东西。
>
> 对应到程序里：验货是 `try_from` 里先做的检查；把钱递给你，是交回 `Ok(...)`；退回来并说明原因，是交回 `Err(...)`。

```rust
use std::convert::TryFrom;

impl TryFrom<i32> for Temperature {
    type Error = String;
    
    fn try_from(value: i32) -> Result<Self, Self::Error> {
        if value < -273 {
            Err(format!("Temperature {}°C is below absolute zero", value))
        } else {
            Ok(Temperature { celsius: value as f64 })
        }
    }
}

fn main() {
    match Temperature::try_from(-300) {
        Ok(t) => println!("Valid: {:?}", t),
        Err(e) => println!("Error: {}", e),
    }
}
```

这段代码只写了一条规则，然后拿它试了一次。

- `use std::convert::TryFrom;`：把标准库里的 `TryFrom` 清单拿进来用。
- `impl TryFrom<i32> for Temperature`：读作“给 `Temperature` 实现‘试着从 `i32` 变过来’”。
- `type Error = String;`：清单上留了一个空，让你填“转不成的时候，交回去的错误是什么类型”。这里填的是 `String`，也就是用一段文字说明原因。
- `fn try_from(value: i32) -> Result<Self, Self::Error>`：规则本身。`Self` 还是 `Temperature`；`Self::Error` 读作“上面填的那个 `Error` 类型”，也就是 `String`。所以这句是说：交回一个 `Result`，成功时装一个 `Temperature`，失败时装一段文字。
- 大括号里先验货：`value < -273` 成立，说明这个温度低得不可能。**绝对零度**（absolute zero）大约是摄氏 `-273.15` 度，没有比它更低的温度（传进来的都是整数，比 `-273` 小的整数已经在它以下了）。所以这样的值不能要，交回 `Err(...)`，括号里是一句说明原因的话。验货通过，才交回 `Ok(...)`。里面的 `value as f64` 是第 3 章讲的 `as`：把整数 `value` 当作 `f64` 来用。

`main` 里拿 `-300` 来试。`match Temperature::try_from(-300)` 是在打开看结果是哪一种：是 `Ok(t)`，就打印 `Valid: ...`；是 `Err(e)`，就打印 `Error: ...`。`-300` 比 `-273` 还小，验货没通过，所以程序打印的是 `Error: Temperature -300°C is below absolute zero`。

> **📖 名词解释**
> - **关联类型（associated type）**：清单上留的一个空，谁来照着做，谁就把它填上。第 10 章讲过。`type Error = String;` 填的就是这个空。
> - **标准库（standard library，写成 `std`）**：Rust 自带的一大包现成工具。`std::convert` 是里面管转换的那一小包。
> - **`Result`、`Ok`、`Err`**：`Result` 表示一次操作的成功或失败。成功是 `Ok`，里面装着结果；失败是 `Err`，里面装着出错的原因。第 9 章专门讲过。
> - **`{:?}`**：调试格式的打印写法（第 3 章讲过），靠的是 `#[derive(Debug)]`。

### 字符串转换

最后是值和文字之间的来回：把一个 `Temperature` 写成文字，再把文字读回 `Temperature`。第 3 章打过这个比方。

> **💡 生活比喻**
> 把值写成文字，像把电话号码**写在本子上**；把文字读回成值，像**照着本子念出来**。本子上写的要不像号码，比如是一串乱码，你就念不出来，只能说明“这里不对”。
>
> 对应到程序里：“写在本子上”靠 `Display`，写出来的文字用 `.to_string()` 拿；“照着念”靠 `FromStr`，用的是 `.parse()`；“念不出来”，是交回 `Err`。

```rust
// ToString 靠的是 Display trait
impl std::fmt::Display for Temperature {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:.1}°C", self.celsius)
    }
}

// 现在 .to_string() 自动就能用了
let s = Temperature::from(100.0).to_string(); // "100.0°C"

// 用 FromStr 做解析
use std::str::FromStr;

impl FromStr for Temperature {
    type Err = String;
    
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim_end_matches("°C").trim();
        let celsius: f64 = s.parse().map_err(|e| format!("Invalid temp: {}", e))?;
        Ok(Temperature { celsius })
    }
}

let t: Temperature = "100.0°C".parse().unwrap();
```

这段代码是两条方向相反的规则。

**从温度到文字。** `impl std::fmt::Display for Temperature` 是给 `Temperature` 实现 `Display`（第 3 章讲过）。清单上要做的事是 `fmt`，它决定这个值写成文字以后长什么样。`write!(f, "{:.1}°C", self.celsius)` 的意思是：把 `self.celsius` 写到 `f` 上面，小数点后只留一位，后面添上 `°C`。`f` 是调用时传进来的“本子”，你往上面写什么，文字就是什么。实现好 `Display` 以后，`.to_string()` 就自动能用了：`Temperature::from(100.0).to_string()` 得到的是 `"100.0°C"`。

**从文字到温度。** `use std::str::FromStr;` 把 `FromStr` 清单拿进来。`impl FromStr for Temperature` 是给 `Temperature` 实现 `FromStr`，也就是回答“怎样从一段文字读出一个 `Temperature`”。`type Err = String;` 填的是“读不出来的时候，错误是什么类型”。`from_str` 是规则本身，分三步：

1. `s.trim_end_matches("°C").trim()`：先去掉结尾的 `°C`，再去掉两头多余的空白。
2. `s.parse()`：把剩下的文字读成一个 `f64`。后面的 `.map_err(...)` 是在“改写出错说明”：要是读不出来，就把原来的错误换成一句 `Invalid temp: ...` 的文字，因为这个清单说好了错误是 `String`。行尾的 `?` 是第 9 章讲的 `?` 运算符：结果是 `Ok`，就取出里面的值接着往下走；结果是 `Err`，就立刻把它交回去。
3. `Ok(Temperature { celsius })`：用读出来的数造一个温度，装进 `Ok` 交出去。

最后一行 `"100.0°C".parse().unwrap()` 是在真正用它：`.parse()` 照着 `FromStr` 清单把文字读回 `Temperature`，左边的 `: Temperature` 告诉它要读成什么；`.unwrap()` 是打开 `Result`，成功就取出里面的值，失败程序就恐慌（panic）。

> **📖 名词解释**
> - **`{:.1}`**：第 3 章讲过的格式写法：小数点后面只留 1 位。
> - **`trim` 系列**：`trim()` 去掉文字两头的空白（空格、换行这类看不见的字符）；`trim_end_matches("°C")` 去掉结尾的 `°C`。
> - **`map_err`**：把 `Err` 里的错误换一种样子，再包回 `Err`；`Ok` 原样不动。
> - **闭包（closure）**：`|e| format!("Invalid temp: {}", e)` 这种随手写的小函数。两条竖线之间是它收下的东西（这里是错误 `e`），后面是它交回的东西。第 12 章细讲。

---

## 练习

<details>
<summary><strong>🏋️ 练习：货币转换器</strong>（点击展开）</summary>

造一个 `Money` 结构体，用它把这一章讲的整套转换办法演示一遍：

1. `Money { cents: i64 }`（钱数用“分”来存，这样能避开小数计算带来的问题）
2. 实现 `From<i64>`（把传进来的数当作整美元，`cents = dollars * 100`）
3. 实现 `TryFrom<f64>`：拒绝负数，四舍五入到最接近的一分
4. 实现 `Display`，让它显示成 `"$1.50"` 这样的格式
5. 实现 `FromStr`，把 `"$1.50"` 或 `"1.50"` 这样的文字解析回 `Money`
6. 写一个函数 `fn total(items: &[impl Into<Money> + Copy]) -> Money`，把它收到的那一串东西的值加起来

> **📖 名词解释**
> - **分（cent）**：美元里最小的钱数单位，1 美元是 100 美分。`$1.50` 就是 1.5 美元，也就是 150 美分。代码里 `dollars` 是“美元”，`cents` 是“美分”。
> - **浮点数问题（floating-point issues）**：电脑里的小数（浮点数）常常存得不精确，算几步就会差一点点。拿它们记钱，账可能对不上。所以钱数改用整数记“多少美分”。
> - **四舍五入（round）**：把小数变成离它最近的整数。
> - **`&[...]`（切片，slice）**：第 5 章讲过，借来用的一串东西。`&[impl Into<Money> + Copy]` 读作“一串值，每个值都能变成 `Money`，而且是 `Copy` 类型”。中间的 `+` 是“还要满足”的意思。
> - **`Copy`**：第 7 章讲过的类型：复制它只是原样抄一份，原来的那份还能用。

先自己动手写一写，再展开看答案。

<details>
<summary>🔑 参考答案</summary>

```rust
use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy)]
struct Money { cents: i64 }

impl From<i64> for Money {
    fn from(dollars: i64) -> Self {
        Money { cents: dollars * 100 }
    }
}

impl TryFrom<f64> for Money {
    type Error = String;
    fn try_from(value: f64) -> Result<Self, Self::Error> {
        if value < 0.0 {
            Err(format!("negative amount: {value}"))
        } else {
            Ok(Money { cents: (value * 100.0).round() as i64 })
        }
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "${}.{:02}", self.cents / 100, self.cents.abs() % 100)
    }
}

impl FromStr for Money {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim_start_matches('$');
        let val: f64 = s.parse().map_err(|e| format!("{e}"))?;
        Money::try_from(val)
    }
}

fn main() {
    let a = Money::from(10);                       // $10.00
    let b = Money::try_from(3.50).unwrap();         // $3.50
    let c: Money = "$7.25".parse().unwrap();        // $7.25
    println!("{a} + {b} + {c}");
}
```

答案里的 `Money` 只有一个字段 `cents`，用美分记钱数。`#[derive(Debug, Clone, Copy)]` 让它可以原样复制（`Copy`，第 7 章讲过），这一条在第 6 问里用得上。下面四条 `impl` 正好对应题目的前五问：

- `impl From<i64> for Money`（第 2 问）：收下整数美元，乘 100 变成美分。
- `impl TryFrom<f64> for Money`（第 3 问）：先验货，`value < 0.0`（是负数）就交回 `Err`，里面写着 `negative amount: ...`；不然就把美元数乘 `100.0` 变成美分，`.round()` 四舍五入成整数，`as i64` 强制转换成 `i64`，装进 `Ok`。
- `impl fmt::Display for Money`（第 4 问）：决定钱数写成文字的样子。`"${}.{:02}"` 里，开头的 `$` 照写；第一个 `{}` 填整美元数 `self.cents / 100`；`{:02}` 填美分数 `self.cents.abs() % 100`，意思是“至少写两位，不够就在前面补 0”。
- `impl FromStr for Money`（第 5 问）：先把开头的 `$` 去掉（`trim_start_matches('$')`），所以 `"$1.50"` 和 `"1.50"` 都行；再把剩下的文字读成 `f64`，读不出来就把错误写成一段文字（`format!("{e}")`）交回去；最后交给 `Money::try_from(val)`，让上面那条规则接着办。

`main` 里三行注释写的是各自的结果：`Money::from(10)` 得到 `$10.00`，`Money::try_from(3.50).unwrap()` 得到 `$3.50`，`"$7.25".parse().unwrap()` 得到 `$7.25`。最后一行打印出来是 `$10.00 + $3.50 + $7.25`。

注意：参考答案的代码里没有出现第 6 问要的 `total` 函数，这一问要你自己动手写。

</details>
</details>

***
