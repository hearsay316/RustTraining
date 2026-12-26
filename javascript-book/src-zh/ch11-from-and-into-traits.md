## From 和 Into trait

> **你将学到什么：** Rust 怎样用明明白白写出来的转换，代替 JavaScript 里自动做的转换：trait `From`、`Into` 和 `TryFrom`；用 `impl Into<T>` 写出一个能接收好几种类型的参数；用 `as` 在数字之间转换；还有 `to_string()` 和 `parse()` 背后的 `Display` 和 `FromStr`。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **类型转换（type conversion）**：把一个值从一种类型变成另一种类型，比如把文字 `"42"` 变成数字 `42`。
> - **隐式转换（implicit conversion）**：你没写出来、程序自己悄悄做的转换。“隐式”就是“没明说”。JavaScript 里到处都是这样的转换。
> - **显式转换（explicit conversion）**：你亲口写出来的转换。Rust 只认这一种。
> - **trait**：能力清单。上面列着“会做哪些事”。一个类型实现了某个 trait，就说明它会做清单上的事。
> - **`From` 和 `Into`**：两张“一定能换成功”的能力清单。`From` 说的是“怎样从别的东西做出我”，`Into` 说的是“怎样把我变成别的东西”。
> - **`TryFrom`**：“先检查、可能失败”的那张清单：合格就交出结果，不合格就交回一个错误。
> - **`as`**：Rust 里用在数字之间的转换运算符。它从不失败，装不下就硬把数值改到能装下为止。
> - **`Display` 和 `FromStr`**：两张管文字的清单。`Display` 管“怎样把一个值变成文字给人看”，`FromStr` 管“怎样从文字做出一个值”。
> - **`Result`**：一个盒子，里面要么是成功的结果（`Ok`），要么是失败的原因（`Err`）。

JavaScript 时时刻刻都在替你转换值：`"5" * "2"` 的结果是 `10`（两段文字先各自变成数字，再相乘），`"" == 0` 的结果是 `true`（空字符串先被变成 `0`），模板字符串会把一个数字变成文字。这套规则又长又绕，而且一次转换失败了，你得到的不是报错，而是一个叫 `NaN` 的值（Not a Number，“不是数字”——可它本身仍然是一个数字类型的值）。Rust 正相反：你不说，它就不转换。这一章讲的就是“怎么说”：一定能成功的转换用 `From` 和 `Into`，可能失败的用 `TryFrom`，数字之间用 `as`，文字两头用 `Display` 和 `FromStr`。

先打个比方。

> **💡 生活比喻**
> 把类型想成形状各不相同的插头。JavaScript 像一个“什么插头都收”的万能插座：你递进去一段文字，它按一套很长的规则，自己把它变成数字再用；变不成也不告诉你，只是让后面的结果变成“算不出来”。Rust 像一盒标得清清楚楚的转换头：每转一次，你都得亲手挑一个标着“从哪种转到哪种”的转换头；没有对得上的转换头，这件事就做不成，而且编译器当场就告诉你。
>
> 对应到程序里：标着型号的转换头就是 trait `From`、`Into`、`TryFrom` 和运算符 `as`；“算不出来”就是 `NaN`；“当场告诉你”就是编译错误：程序还没运行，编译器就先发现了问题。

### JavaScript 的转换规则

先看 JavaScript 自己是怎么转换的。下面代码里的 `console.log(…)` 是“把括号里的东西打印出来”，`Number(…)` 是 JavaScript 自带的一个函数，意思是“把括号里的东西变成数字”。

```js
// JavaScript —— 语言会自己按一套规则转换值，这套规则你得记住
console.log(Number("42"));          // 42 —— 文字变成数字
console.log(Number(""));            // 0 —— 空字符串算作零
console.log(Number("42px"));        // NaN —— 转换失败了，结果却仍然是一个数字
console.log(parseInt("42px"));      // 42 —— parseInt 只读开头的数字，碰到 "px" 就停下
console.log(+"42");                 // 42 —— 一元加号做的事和 Number() 一样
console.log("42" == 42);            // true —— == 先把字符串转换了再比较
console.log(`Total: ${9.99}`);      // Total: 9.99 —— 数字变成文字
```

上面这段 JavaScript 代码做的事：`Number("42")` 把文字 `"42"` 变成数字 `42`。空字符串 `""` 被当成 `0`。`"42px"` 里混着字母，变不成数字，可 JavaScript 不报错，而是给出 `NaN`。`parseInt(…)` 是另一个函数，名字的意思是“解析出整数”：它从左往右读，只读开头的数字部分，碰到 `"px"` 就停下，所以得到 `42`。单独写在最前面的那个 `+` 叫一元加号（“一元”是说它只管一样东西），它做的事和 `Number()` 一样。`==` 叫宽松相等：两边类型不一样时，它可能会先把一边变成和另一边一样的类型，再比较，所以文字 `"42"` 和数字 `42` 比较的结果是 `true`。最后一行是模板字符串（用反引号包起来的字符串，`${…}` 里可以填任何值，填进去的值自动变成文字）。

在 Rust 里，同样的事要一件一件自己写出来：

```rust
// Rust —— 每一次转换都写得明明白白；可能失败的转换，会直接写在自己的类型里
fn main() {
    let price: f64 = "9.99".parse().expect("not a number");   // 文字 → 数字：parse() 返回一个 Result
    let whole = price as i32;                                 // f64 → i32：用 `as` 做一次转换
    let text = format!("Total: {whole}");                     // 数字 → 文字：通过 Display
    println!("{price} {whole} {text}");                       // 9.99 9 Total: 9
    // let sum = "42" + 1;                                    // ❌ error[E0369]: cannot add `{integer}` to `&str`（整数不能加到 &str 上）
    // let same = "42" == 42;                                 // ❌ error[E0277]: can't compare `&str` with `{integer}`（&str 不能和整数比较）
}
```

上面这段 Rust 代码做的事：`"9.99".parse()` 把文字变成小数 `9.99`。`parse()` 可能失败，所以它交回来的不是数字本身，而是一个 `Result` 盒子；`.expect(…)` 的意思是“打开盒子，里面要是 `Err`，就让程序报错停下”。`price as i32` 用 `as` 把小数 `9.99` 变成整数 `9`（小数部分被切掉了）。`format!` 把数字填进一段文字里。最后两行被注释掉了，因为它们根本编译不过：Rust 不允许把文字和数字相加，`==` 也从不替你转换类型。

`Number(value)` 用的是一整套规则：文字两头的空白会被去掉，剩下的部分必须整个是一个数字，所以 `""` 得到 `0`，`"42px"` 得到 `NaN`；`null` 得到 `0`，`undefined` 得到 `NaN`（这两个都表示“这里没有值”）；`true` 得到 `1`，空数组得到 `0`，`[7]` 得到 `7`。`parseInt` 要宽松得多：它跳过开头的空格，读到几个数字就算几个，后面的部分一概不管（一个数字都没有时得到 `NaN`）。一元 `+` 做的事和 `Number()` 一样；松散的 `==` 在比较之前可能会先转换一边（`===` 叫严格相等，它从不转换）。

`String(x)` 能把任何东西变成文字（`String([1, 2])` 是 `"1,2"`），而 `NaN` 是一个再普通不过的值，它会一路流进后面的每一次计算里（`NaN + 1` 还是 `NaN`）：没有什么能拦住程序。JavaScript 给出 `NaN` 的地方，Rust 给你的是一个 `Result`：`parse()` 返回 `Ok(9.99)` 或者一个 `Err`，不先处理这个 `Err`，就拿不到那个数字（[第 9 章 — 错误处理](ch09-error-handling.md)）。

***

## From 和 Into

> **📖 名词解释**
> - **`Self`**：在 `impl` 块里写 `Self`，就是指“正在实现这个 trait 的那个类型”。在 `impl From<u32> for UserId` 里，`Self` 就是 `UserId`。
> - **`&str` 和 `String`**：都是字符串。`&str` 是一段文字的引用（借来用），`String` 是自己占着一块内存的文字（第 3 章）。
> - **泛型实现（blanket implementation）**：一口气为一整类类型写的 `impl`，不是只给某一个类型写的。
> - **`Display`**：“能把值变成文字给人看”的能力清单。

这一章的主角是两个 trait，它们说的是同一件事的两个方向：`A` 类型的值可以变成 `B` 类型的值，而且这件事永远不会失败。`From<A>` 只有一个方法，`fn from(value: A) -> Self`；`Into<B>` 有一个镜像的方法，`fn into(self) -> B`。从[第 3 章 — 内置类型和变量](ch03-built-in-types-and-variables.md)开始，你就在调用前一个了：`String::from("hello")` 里的 `from`，就是标准库在 `impl From<&str> for String` 里写的那个方法。

### 一个参数，接收好几种类型

在 JavaScript 里，函数不会声明自己要收什么，所以“字符串或者数字都收，进了函数再转换”是很平常的写法。

```js
// JavaScript —— 一个函数，两种输入：拿到什么就转换什么
function shout(value) {
  return `${String(value).toUpperCase()}!`;
}
console.log(shout("rust"));         // RUST!
console.log(shout(42));             // 42!
```

上面这段 JavaScript 代码做的事：定义了一个函数 `shout`，它只有一行：`String(value)` 把传进来的 `value` 变成文字，`.toUpperCase()` 把字母全部变成大写，最后在后面补一个 `!`。这个函数没有说 `value` 该是什么类型，所以传文字 `"rust"` 可以，传数字 `42` 也可以，转换的活全交给函数里的 `String(value)`。

Rust 的函数必须说清楚自己收什么。想要同样灵活，可以这样写：

```rust
// Rust —— impl Into<String> 接收所有能变成 String 的类型，别的都不收
fn shout(text: impl Into<String>) -> String {
    let text: String = text.into();         // 转换只在这里发生一次
    format!("{}!", text.to_uppercase())
}

fn main() {
    println!("{}", shout("rust"));                  // RUST!
    println!("{}", shout(String::from("rust")));    // RUST! —— 传进来的是一个被移动的 String，什么都没有复制
    // println!("{}", shout(42));          // ❌ error[E0277]: the trait bound `String: From<{integer}>` is not satisfied（String 没有实现 From<整数>）
}
```

上面这段 Rust 代码做的事：参数写的是 `impl Into<String>`，意思是“任何能变成 `String` 的类型都收”。函数第一行 `let text: String = text.into();` 把传进来的东西真正变成一个 `String`，之后函数里只有这一种类型。所以传 `&str` 和传 `String` 都行，两次都打印 `RUST!`；传数字 `42` 不行，编译器报 `E0277`，那一行只能注释掉。

- `impl Into<String>` 的意思是“任何能转换成 `String` 的类型”。它是一个带约束的类型参数，和第 10 章讲的一样；完整的写法是 `fn shout<T: Into<String>>(text: T)`。把它用在参数上——参数的类型写明了 `into()` 该产出什么——并且像这里一样在第一行就转换掉；从那以后，函数里只和一种类型打交道。
- 它收什么，由现存的那些 `From` 实现决定——其中有 `&str` 和 `String`，但没有 `i32`，因为不存在 `From<i32> for String`：把数字变成文字是“打印”，不是“转换”。想要“任何能变成文字的东西”，就改用 `impl std::fmt::Display`，然后在它上面调用 `to_string()`；这样的参数连 `42` 也收。
- 你几乎用不着自己写 `impl Into<…>`。标准库里有一个泛型实现（[第 10.1 章 — 泛型约束](ch10-1-generic-constraints.md)），给每一个 `From` 配了一个 `Into`：只要 `U: From<T>` 成立，`impl<T, U> Into<U> for T` 就成立。换成你自己的类型，你写的是 `From`，就像下面的 `UserId` 那样；这样 `fn find_user(id: impl Into<UserId>)` 既能收 `u32`，也能收 `UserId`。

> **💡 生活比喻**
> 一个只认一种会员卡的柜台很死板。换个办法：柜台贴一张告示——“凡是能换成我们这种卡的，都收”。于是顾客拿着能兑换的卡来，窗口照收；不能兑换的，在门口就被拦下。
>
> 对应到程序里：柜台是函数的参数，“告示”就是 `impl Into<String>`；“能换成我们这种卡的”由标准库里现有的 `From` 实现决定；在门口拦人，就是编译错误 `E0277`。

***

## TryFrom：可能失败的转换

> **📖 名词解释**
> - **`u16`**：第 3 章讲过的一种整数类型，只能装 0 到 65535 之间的整数。
> - **关联类型（associated type）**：写在 trait 里、由每个实现自己挑的一个类型。`TryFrom` 里的 `type Error` 就是它。
> - **错误类型（error type）**：失败时放在 `Err` 里的那种东西的类型。
> - **`TryInto`**：`TryFrom` 的方法写法，写成 `x.try_into()`。

`From` 承诺转换永远成功，所以有些转换它描述不了：`70000` 放不进一个 `u16`。`TryFrom` 就是带失败情况的那一版。

> **💡 生活比喻**
> 游乐园的入口有一根量身高的小杆子：够高就放进去，不够高就挡在外面，工作人员还会告诉你差多少。只有“根本不可能不合格”的入口，才可以不放杆子。
>
> 对应到程序里：放杆子的入口是 `TryFrom`，量身高是 `try_from` 里写的那次检查；放进门的顾客是 `Ok(…)` 里装好的值；“差多少”是 `Err(…)` 里装的原因；不放杆子的入口是 `From`，只用在永远合格的地方。

```js
// JavaScript —— 数字不会被限制在 u16 那样的范围里，转换失败得到的是 NaN
console.log(Number("70000") + 1);    // 70001 —— 什么都不会失败，也不会回绕
console.log(Number("http") + 1);     // NaN —— 而且没有什么能拦住这次计算
```

上面这段 JavaScript 代码做的事：`Number("70000")` 把文字变成数字 70000，再加 1 得到 70001。JavaScript 里没有“放不放得进某个整数类型”这回事，所以什么都不会失败，数字也不会因为装不下而回绕（也就是从范围的另一头重新数起，后面讲 `as` 时会细讲）。`"http"` 变不成数字，得到 `NaN`，`NaN + 1` 还是 `NaN`，而程序照常往下跑，没有任何东西把它拦下来。

Rust 的做法是把“可能失败”直接写进类型里：

```rust
// Rust —— TryFrom 返回一个 Result，装不下的值没法悄悄溜过去
#[derive(Debug)]
struct Hour(u8);                       // 一天中的一个小时：0 到 23
impl TryFrom<i32> for Hour {
    type Error = String;               // 这个实现用一段文字来报告失败

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        if value >= 0 && value < 24 {
            Ok(Hour(value as u8))      // 这里是安全的：上面的检查已经说明 value 放得进 u8
        } else {
            Err(format!("{value} is not an hour of the day"))
        }
    }
}

fn main() {
    println!("{}", u16::try_from(70000_i32).unwrap_err());   // number too large to fit in target type（数字太大，目标类型装不下）
    println!("{:?}", Hour::try_from(9));                     // Ok(Hour(9))
    println!("{}", Hour::try_from(24).unwrap_err());         // 24 is not an hour of the day（24 不是一天里的一个小时）
    // let port = u16::from(70000_i32);      // ❌ error[E0277]: the trait bound `u16: From<i32>` is not satisfied（u16 没有实现 From<i32>）
}
```

上面这段 Rust 代码做的事：`u16::try_from(70000_i32)` 想把 `i32` 的 70000 变成 `u16`，可 `u16` 最多只能到 65535，所以交回来的是一个 `Err`；`.unwrap_err()` 把 `Err` 里装的原因取出来打印。接着是自己写的 `Hour` 类型（表示一天里的第几个小时，只能是 0 到 23）：`type Error = String;` 这一行是在声明“失败时，`Err` 里装的是一段文字”。`9` 合格，得到 `Ok(Hour(9))`；`24` 不合格，得到一段写着原因的 `Err`。最后一行想用 `u16::from(…)` 直接转换，可 `u16` 没有实现 `From<i32>`，编译器报 `E0277`。

在 JavaScript 里，转换失败的结果是 `NaN`，一个会继续流进后面每一次计算的值。Rust 对每一种可能失败的转换走的都是另一条路：交给你一个 `Result`，不先处理它就拿不到值（[第 9 章 — 错误处理](ch09-error-handling.md)）。`TryFrom<A>` 只有一个方法，`fn try_from(value: A) -> Result<Self, Self::Error>`，它用 `type Error` 声明错误类型，所以每个实现可以自己挑一个：标准库给数字用的是 `TryFromIntError`，`Hour` 用的是一个 `String`。`TryInto` 就是 `TryFrom` 的方法写法：只要目标类型（要转换成的那一种类型）确定了，`70000_i32.try_into()` 给出的就是一个 `Result<u16, _>`；每一个 `TryFrom` 都自带一个 `TryInto`。

### 用 `?` 串起来的转换链

真实的代码常常要连续转换好几次：从命令行（在终端里敲命令来运行程序的地方）读进来的是文字，文字先变成数字，再被检查一遍，换成一个范围更小的类型。每一步都返回一个 `Result`，所以这些步骤用 `?` 连起来——而 `?` 自己用的也是 `From`：别的类型的错误会被转换成函数自己的错误类型。

```rust
// Rust —— 一串可能失败的转换，用 ? 连起来；错误往外传的路上由 From 来转换
use std::error::Error;

fn config_from(args: &[&str]) -> Result<(String, u16), Box<dyn Error>> {
    let port: i32 = args[1].parse()?;      // 文字 → i32：遇到 Err 就在这里离开函数
    let port = u16::try_from(port)?;       // i32 → u16：遇到 Err 就在这里离开
    Ok((args[0].into(), port))             // &str → String，走的是 From
}

fn main() {
    for args in [
        ["localhost", "8080"],     // localhost on port 8080（主机 localhost，端口 8080）
        ["localhost", "http"],     // error: invalid digit found in string（字符串里有无效的字符）
        ["localhost", "70000"],    // error: number too large to fit in target type（数字太大，目标类型装不下）
    ] {
        match config_from(&args) {
            Ok((host, port)) => println!("{host} on port {port}"),
            Err(error) => println!("error: {error}"),
        }
    }
}
```

运行这段程序，三次调用依次打印 `localhost on port 8080`（主机 `localhost`，端口 8080）、`error: invalid digit found in string`（文字里没有数字）和 `error: number too large to fit in target type`（数字太大，目标类型装不下）。

`config_from` 里一共有四次转换：`&str` 到 `i32`，走的是 `parse()`；`i32` 到 `u16`，走的是 `TryFrom`；`&str` 到 `String`，走的是 `From`；还有——只在出错的时候才发生的——错误到 `Box<dyn Error>`，走的同样是 `From`。正因为有最后这一条，两个 `?` 才不需要 `map_err`：`?` 会把它拿到的错误通过 `From` 转换成函数的错误类型，而 `Box<dyn Error>`（第 9 章）可以从任何错误类型构造出来。`thiserror` 的 `#[from]` 属性（第 9 章）用的是同一套办法：它替你写一个 `impl From<ParseIntError> for ConfigError`（`ConfigError` 就是第 9 章里那个自己定义的错误类型），然后由 `?` 去调用它。`"http"` 在 `parse` 那一步失败，`"70000"` 在 `try_from` 那一步失败，每一次失败都让函数当场停下。

***

## 用 `as` 做数值转换

> **📖 名词解释**
> - **截断（truncation）**：把小数部分直接切掉，只留下整数部分，不做四舍五入。
> - **回绕（wrap around）**：一个数超出了类型能装的范围，就从范围的另一头重新数起，就像里程表翻回 0。
> - **位（bit）**：计算机用 0 和 1 记数，其中一个 0 或 1 就叫一位。
> - **位运算符**：直接对这些 0 和 1 做运算的符号，比如 `&` 和 `>>>`。

`From` 只在什么都不会丢失的地方存在，这也是没有 `From<i32> for u16` 的原因。想从一个范围更大的类型换到范围更小的类型，或者从小数换到整数，Rust 提供的是转换运算符 `as`。`as` 转换从不失败，所以它的做法是把值硬改成装得下的样子。

> **💡 生活比喻**
> `as` 像两个从不吭声的工具。管小数的是一把裁纸刀：小数部分直接裁掉，不问你用不用四舍五入。管放不下的大数的是一只里程表：数到最大值以后，翻回去从零再数。它们都不会停下来问你“确定吗”，做完也不告诉你做过。
>
> 对应到程序里：裁掉小数叫截断；里程表翻回去叫回绕，比如 70000 放进 `u16` 会变成 4464。

```js
// JavaScript —— 只有一种数字类型：没什么可转换的，只能故意去截断或者回绕
console.log(Number("300.7"));        // 300.7 —— Number() 保留小数部分
console.log(Math.trunc(300.7));      // 300 —— 小数部分被切掉
console.log(Math.trunc(-300.7));     // -300 —— 朝零的方向；Math.floor 会得到 -301
console.log(-1 >>> 0);               // 4294967295 —— 当成 32 位的无符号数来看，-1 的每一位都是 1
console.log(300 & 255);              // 44 —— 只保留最低的 8 位
```

上面这段 JavaScript 代码做的事：`Number("300.7")` 把文字变成小数，小数部分保留着。`Math.trunc(…)` 把小数部分切掉，`300.7` 变成 `300`，`-300.7` 变成 `-300`——注意它是朝着零的方向切，所以换成 `Math.floor`（往下取整）就会得到 `-301`。后面两行是位运算：`-1 >>> 0` 把 `-1` 当成 32 位的无符号数（不带正负号的数）来看，结果得到 `4294967295`；`300 & 255` 只保留最低的 8 位，得到 `44`。

Rust 的 `as` 做的是同一类的事：

```rust
// Rust —— 数字类型之间的 as：会截断，会回绕，但绝不会失败
fn main() {
    println!("{}", 300.7_f64 as i32);          // 300 —— 小数部分被切掉，朝零的方向
    println!("{}", -300.7_f64 as i32);         // -300 —— 像 Math.trunc，不像 Math.floor
    println!("{}", -1_i32 as u8);              // 255 —— 只保留最低的 8 位
    println!("{}", 300_i32 as u8);             // 44 —— 和 JavaScript 的 `300 & 255` 一样
    println!("{}", 70000_i32 as u16);          // 4464 —— 70000 - 65536：悄悄地回绕了
    println!("{}", f64::NAN as i32);           // 0 —— 不是数字的浮点数变成 0
}
```

三条规则就能解释上面这个代码块。第一，小数变成整数时，小数部分朝零的方向切掉，和 `Math.trunc` 一样。第二，放不下的整数只保留目标类型装得下的那些位，于是发生回绕——JavaScript 的位运算符做的是同一件事；`300 & 255` 在两种语言里都是 `44`。第三，本身是 `NaN` 的小数变成 `0`，超出目标类型范围的小数停在离它最近的边界上。这些全都没有检查：`16777217_u32 as f32` 是 `16777216`，因为一个 `f32` 没法精确装下每一个 `u32`。想要结果一定正确，就这样做：

- 小到大：`i64::from(42_i32)` 和 `f64::from(42_i32)` 什么都不会丢，`.into()` 做的是同一件事。
- 大到小，带检查：`70000_i32.try_into()` 是一个 `Err`；换成 `70000_i32 as u16` 就会得到 `4464`。
- 换一种取整方式：先取整，再转换——`300.7_f64.round() as i32` 是 `301`，`(-300.7_f64).floor() as i32` 是 `-301`。
- TypeScript 的 `as` 不是转换：`value as number` 只是对编译器的一个承诺，运行时值一点没变。Rust 的 `as` 是真的在改变值。

***

## 一个业务类型：From、Display 和 FromStr

> **📖 名词解释**
> - **业务类型（domain type）**：为了表示程序里某样具体的东西而专门定义的类型，比如“用户编号”“端口号”。
> - **新类型（new type）**：自己定义的一个小结构体，把一个普通的值包在里面，让它带上一个意思。
> - **`Debug`**：“能把值变成给程序员看的文字”的能力清单，用 `{:?}` 打印。
> - **`ParseIntError`**：`parse()` 把文字解析成整数失败时，放在 `Err` 里的错误类型。

新类型（[第 10.1 章 — 泛型约束](ch10-1-generic-constraints.md)）把一个普通的值包起来，给它一个意思：`UserId` 是一个数字，但一个接收 `UserId` 的函数，再也不会被手误塞进一个订单号。`From` 是普通值进来的那扇门；`Display` 和 `FromStr` 是两个方向上管文字的标准 trait——`to_string()` 和 `parse()` 都是靠它们工作的。

> **💡 生活比喻**
> 同样是一张写着“7”的纸条，放进写着“学号”的信封，和放进写着“订单号”的信封，意思完全不同；收信的人只认信封，拿错了信封一眼就能看出来。信封上还得写清楚怎么念出来；反过来，也得规定照着什么样的一行字，才能写出一个这样的信封。
>
> 对应到程序里：信封是新类型 `UserId`，纸条是里面的数字 `7`；`From<u32>` 是把纸条装进信封的动作；`Display` 决定它打印出来是 `user-7`；`FromStr` 管的是反方向——从文字读出一个值。

```rust
// Rust —— 一个带 From 和 Display 的业务类型；parse() 和 to_string() 都是靠这两个 trait 工作的
use std::fmt::{self, Display};

struct UserId(u32);

impl From<u32> for UserId {            // 每个 u32 都是合法的 id，所以这个转换不可能失败
    fn from(id: u32) -> Self {
        UserId(id)                     // Self 就是 UserId：数字就是在这里被包起来的
    }
}

impl Display for UserId {              // → 这样 UserId 就能用 to_string() 和 {} 了
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "user-{}", self.0)   // UserId 作为文字长什么样，只由这一个地方决定
    }
}

fn main() {
    let id: UserId = 7.into();                        // 有 From 才有 into()；类型必须写出来
    println!("{id} {}", id.to_string());              // user-7 user-7 —— {} 和 to_string() 都会去调用上面的 fmt
    let n = "42".parse::<i32>().unwrap();             // parse() 调用的是 i32 上的 FromStr；::<i32> 指明了类型
    println!("{id} {} {}", n, 9.99_f64.to_string());     // user-7 42 9.99 —— 数字类型有 FromStr 和 Display
}
```

上面这段 Rust 代码做的事：`impl From<u32> for UserId` 说的是“给我一个 `u32`，我还你一个 `UserId`”，里面只是把数字包进 `UserId(…)` 里。`impl Display for UserId` 说的是“把 `UserId` 打印成文字时，写成 `user-` 加上编号”。因为有了 `From`，`7.into()` 才能用；因为有了 `Display`，`{id}` 和 `id.to_string()` 才都能打印出 `user-7`。后面两行是数字类型的例子：`"42".parse::<i32>()` 从文字做出整数 `42`，`9.99_f64.to_string()` 把小数变成文字 `9.99`。

- `impl From<u32> for UserId` 读作“这是从一个 `u32` 做出 `UserId` 的办法”，里面的 `Self` 就是 `UserId`。每一个 `u32` 都是合法的编号，所以这里用 `From` 是对的。带规则的类型——编号要大于 `0`，端口要从 1 到 65535——就得改用 `TryFrom`，这样坏的值会得到一个 `Err`。`7.into()` 能用是因为 `From` 存在；要写类型标注，是因为 `into()` 自己不说它产出什么。一个接收 `impl Into<UserId>` 的函数，里面拿到的只有 `UserId`；里面的数字要写成 `id.0`。
- `to_string()` 属于 trait `ToString`，标准库为每一个实现了 `Display` 的类型都实现了它——又是一个泛型实现。所以：**实现了 `Display`，`to_string()` 就能用**；`format!` 和 `println!` 里的 `{}` 调用的是同一个 `fmt` 方法。`Display` 说的是一个值打印给人看的时候长什么样，`Debug`（`{:?}`，第 3 章）说的是它打印给程序员看的时候长什么样。数字、`bool`、`char` 和 `String` 有 `Display`；`Vec`、`HashMap` 或者你自己的结构体，在你写出来之前都没有，这时 `{}` 会拒绝打印。`Formatter<'_>` 里的 `<'_>` 是一个生命周期（[第 7.2 章 — 深入探究：生命周期](ch07-2-lifetimes-deep-dive.md)）：照着这个签名原样抄就行。
- `FromStr` 是“能从文字构造出来的类型”的 trait。`"42".parse::<i32>()` 调用的是 `i32` 上的这个方法，给出 `Ok(42)`；`"42px"` 给出 `Err(ParseIntError)`。`parse()` 写在字符串后面，但逻辑属于**目标**类型，所以必须告诉它类型是什么：靠变量上的类型标注，或者靠 `::<i32>`。所有数字类型都实现了 `FromStr`，`bool`（只认 `"true"` 和 `"false"`；`"1"` 是错误）、`char` 和 `String` 也实现了；你自己的类型实现它的写法，和上面 `TryFrom` 的写法是同一个形状。`parse` 很严格：`Number(" 42 ")` 和 `parseInt("42px")` 能成功，而 `" 42".parse::<i32>()` 和 `"42px".parse::<i32>()` 都是错误。

***

## 速查表：JavaScript 和 Rust 里的类型转换

| JavaScript | Rust |
|---|---|
| `Number("42")`、`+"42"` → `42` 或 `NaN` | `"42".parse::<i32>()` → `Ok(42)` 或 `Err(ParseIntError)` |
| `String(x)`、`` `${x}` `` —— 任何值 | `x.to_string()` —— 实现了 `Display` 的类型 |
| 一个函数既收字符串又收数字 | `&str` 和 `String` 用 `fn f(x: impl Into<String>)`；任何能打印的值用 `fn f(x: impl Display)` |
| 校验是你自己写的代码，出错时抛出异常 | `impl TryFrom<T> for MyType` → `Ok` 或 `Err` |
| `300 & 255` → `44`，`-1 >>> 0` → `4294967295` | `300_i32 as u8` → `44`，`-1_i32 as u32` → `4294967295` |
| `70000` 就是一个普通的数字 | `u16::try_from(70000_i32)` 是一个 `Err`；`70000_i32 as u16` 是 `4464` |
| `1n + 1`（`1n` 是 JavaScript 里大整数的写法）会抛出异常：用 `Number(…)` 或 `BigInt(…)` 转换 | `1_i64 + 1_i32` 编译不过：用 `i64::from(n)`、`n.try_into()?` 或 `n as i64` 转换 |

> 📌 **另请参阅：** [第 9 章 — 错误处理](ch09-error-handling.md) 讲 `?`、`map_err` 和 `Box<dyn Error>`；[第 10.1 章 — 泛型约束](ch10-1-generic-constraints.md) 更深入地讲泛型实现；[第 14 章 — 不安全的 Rust 与 WebAssembly](ch14-unsafe-rust-and-webassembly.md) 讲 `unsafe`，要顺着 `as` 做出来的裸指针（直接记着内存地址的指针）读出它指向的值，就得用到 `unsafe`。

---

## 练习

<details>
<summary><strong>🏋️ 练习：两种温度类型</strong>（点击展开）</summary>

**挑战**：用两个能互相转换的新类型来表示温度。

1. 定义 `struct Celsius(f64)` 和 `struct Fahrenheit(f64)`。
2. 实现 `From<Celsius> for Fahrenheit`（F = C × 9 / 5 + 32）和 `From<Fahrenheit> for Celsius`（C = (F − 32) × 5 / 9）。其中 F 是华氏度，C 是摄氏度。
3. 在 `main` 里，用 `.into()` 把 `Celsius(100.0)` 变成一个 `Fahrenheit`，再用 `from` 把 `Fahrenheit(41.0)` 变成一个 `Celsius`，把两个数字都打印出来。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 两个方向各有一个 From：from 和 into 都能用，两个方向都行
struct Celsius(f64);
struct Fahrenheit(f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

impl From<Fahrenheit> for Celsius {
    fn from(f: Fahrenheit) -> Self {
        Celsius((f.0 - 32.0) * 5.0 / 9.0)
    }
}

fn main() {
    let boiling: Fahrenheit = Celsius(100.0).into();   // into() 需要知道目标类型
    println!("{} {}", boiling.0, Celsius::from(Fahrenheit(41.0)).0);   // 212 5 —— 反方向用 from
}
```

**关键要点**：两个方向各有一个 `From`，两个方向就都有 `into()`。不可能失败的转换，用 `From` 来写。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：一个不可能出错的端口号</strong>（点击展开）</summary>

**挑战**：用 `TryFrom` 做一个 `Port` 类型，它只能从合法的输入构造出来。

1. 定义 `struct Port(u16)`。
2. 为 `Port` 实现 `TryFrom<&str>`，并写上 `type Error = String`：先用 `trim()` 去掉文字两头的空格，再把它 `parse()` 成一个 `u16`，用 `map_err` 把 `ParseIntError` 变成一个 `String`，然后拒绝小于 `1` 的数——端口是从 1 到 65535。
3. 在 `main` 里，对 `" 8080 "`、`"0"`、`"http"` 和 `"70000"` 分别打印结果。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— TryFrom<&str> for Port：解析和范围检查都放在同一个地方
struct Port(u16);

impl TryFrom<&str> for Port {
    type Error = String;

    fn try_from(text: &str) -> Result<Self, Self::Error> {
        let number: u16 = text.trim().parse()   // " 8080 " → "8080"，然后文字 → u16
            .map_err(|error| format!("{text:?} is not a port number: {error}"))?;
        if number < 1 { return Err(format!("{number} is too small: a port is 1 to 65535")); }
        Ok(Port(number))
    }
}

fn main() {
    for text in [
        " 8080 ",   // " 8080 " -> listening on port 8080（在 8080 端口监听）
        "0",        // "0" -> 0 is too small: a port is 1 to 65535（0 太小了：端口是 1 到 65535）
        "http",     // "http" -> "http" is not a port number: invalid digit found in string（不是端口号：字符串里有无效的字符）
        "70000",    // "70000" -> "70000" is not a port number: number too large to fit in target type（不是端口号：数字太大，目标类型装不下）
    ] {
        match Port::try_from(text) {
            Ok(port) => println!("{text:?} -> listening on port {}", port.0),
            Err(error) => println!("{text:?} -> {error}"),
        }
    }
}
```

**关键要点**：`TryFrom<&str>` 把解析和范围检查放在了同一个地方。之后每一处 `Port::try_from(text)?` 都同时得到这两样检查，这样构造出来的 `Port` 永远是一个合法的端口。

</details>
</details>

***
