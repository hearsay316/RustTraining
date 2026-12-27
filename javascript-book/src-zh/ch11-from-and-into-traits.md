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

## 进阶：`From` 是一张清单，`Into` 是它的另一面

前面那一节一口气讲了 `From`、`Into`，还有参数上的 `impl Into<String>`。这一节用最简单的话重讲一遍。一共三件事：`From` 是什么；`Into` 从哪来；`?` 为什么会自动用它。

> **📖 名词解释**（这一节的词）
> - **`From`**：一张能力清单，上面写着“怎样从别的东西做出我”。“我”就是 `for` 后面那个类型。`impl From<u32> for Minutes` 说的是“怎样从 `u32` 做出 `Minutes`”。
> - **`Into`**：同一件事的反面，说的是“我能变成别的什么”。这里“我”是要变成别人的那个类型。`u32` 能变成 `Minutes`，用起来写成 `90.into()`。`Into` 不用自己写：写了 `From`，`Into` 就自动有了。
> - **尖括号**：小于号 `<` 和大于号 `>`，中间夹着类型的名字。`From<u32>` 的尖括号里，写的是“从哪种东西来”。
> - **目标类型**：要变成的那一种类型。比如把 `u32` 变成 `Minutes`，`Minutes` 就是目标类型。

### 同一个转换头，两面各贴一张标签

本章开头打过插头和转换头的比方。类型是形状不同的插头。转换一次，就得挑一个转换头。开头把 `From`、`Into`、`TryFrom`、`as` 四样都叫转换头。这一节只看其中的一样：`From`。更具体些，是一份写好的 `impl From`。它有正反两面，各贴着一张标签。一面是 `From`，另一面是 `Into`。

> **💡 生活比喻**
> 一个转换头，正反两面各贴一张标签。贴在 `From` 那一面的，写着“从 u32 过来”。贴在 `Into` 那一面的，写着“到 Minutes 去”。做转换头的人只做一次。两张标签是一起贴好的，不用做两个。
>
> 对应到程序里：转换头是一份 `impl From<u32> for Minutes`。贴着 `From` 标签的那一面朝着 `Minutes`，用起来写成 `Minutes::from(90)`。贴着 `Into` 标签的那一面朝着 `u32`，用起来写成 `90.into()`。`Into` 这张标签是标准库自动贴上去的。

先看 `Minutes` 这一面的标签怎么用。`Minutes` 表示时长，单位是分钟：

```rust
// Rust —— 写一份 From，into() 就自动能用
struct Minutes(u32);                        // 时长，单位是分钟
impl From<u32> for Minutes {                // 读作：从一个 u32 做出一个 Minutes
    fn from(n: u32) -> Self {
        Minutes(n)                          // 把数字包起来
    }
}
fn main() {
    let a = Minutes::from(90);              // 用 From：from 写在 Minutes 名下
    let b: Minutes = 90.into();             // 用 Into：我们没写过 into，它自己就有
    println!("{} {}", a.0, b.0);            // 90 90
}
```

上面这段 Rust 代码做的事，逐行看。行号把第一行注释算进去。

- 第 2 行定义 `Minutes`。它是一个结构体，里面只包着一个 `u32`。写法和第 10.1 章的 `Users` 一样。
- 第 3 到 7 行是一份签字的声明（第 10 章的说法），也就是那个转换头。
- 第 3 行读作：“从一个 `u32` 做出一个 `Minutes` 的办法，写在下面”。尖括号里的 `u32` 是“从哪种东西来”。`for` 后面的 `Minutes` 是“变成哪种东西”。
- 第 4 行 `fn from(n: u32) -> Self {`。清单 `From` 上只有一个方法，叫 `from`。它收一个 `u32`，在这里叫 `n`。`n` 是 number（数字）的缩写。`Self` 就是 `for` 后面的那个类型，也就是 `Minutes`。
- 第 5 行 `Minutes(n)` 把数字包起来，交出一个 `Minutes`。
- 第 9 行 `Minutes::from(90)`。`::` 读作“里面的”。`Minutes` 里面有一个 `from`。交进去 `90`，交回来一个 `Minutes`。
- 第 10 行 `90.into()`。这个 `into` 我们没有写过。等号左边的 `: Minutes` 是在说：要变成 `Minutes`。
- 第 11 行打印两个时长里面的数字。`a.0` 是“`a` 里包着的那样东西”，第 10.1 章写过 `self.0`。两次都打印 `90`。

第 9 行和第 10 行做的是同一件事。一个用 `From` 那面的标签，一个用 `Into` 那面的标签。

### `Into` 是白送的

第 10 行的 `into()` 从哪来？标准库里有一段泛型实现。前面讲过这个词：一口气为一整类类型写的 `impl`。它说的是：只要“`T` 能做成 `U`”成立，“`T` 就能变成 `U`”也自动成立。`T` 和 `U` 只是两个类型的代号，换成别的字母也行。所以写了 `impl From<u32> for Minutes`，`90.into()` 就能用了。

`into()` 转过头去调用的，还是我们写的那个 `from`。两面的标签，走的是同一段代码。

第 10 行为什么要写 `: Minutes`？因为 `into()` 自己不说要变成什么。数字 `90` 能变成好几种东西：`i64`、`f64`、`Minutes`，都行。编译器不知道你想要哪一种。所以要在旁边写出目标类型。忘了写，编译器报 `E0283`。它的意思是 `type annotations needed`（需要写明类型）。这个编号这一章前面没见过。

还有一条规矩：不是什么转换都能写成 `From`。`From` 承诺一定成功。文字变成数字可能失败，比如 `"http"` 变不成数字。所以它不能写成 `From`，得用 `parse()`。数字变成文字也不行。前面那一节说过，那是“打印”，不是“转换”。

### `?` 为什么会自动用它

第 9 章讲 `?` 时留了一句话。`?` 往回交的错误，得装得进函数返回的错误类型里。有两种情况装得进。一种是两边本来就是同一种类型。另一种是手里这种错误，能自己变成要交回的那种类型。“能自己变成”，靠的就是 `From`。

第 9 章说过，`?` 出了错就“原样往回交”。那是第一种情况。这一小节讲第二种。函数可能拿到一种错误，却说好了要交回另一种。这时 `?` 会去挑转换头。看一段代码：

```rust
// Rust —— ? 发现错误类型对不上，就用 From 换一下
use std::num::ParseIntError;                              // parse 失败时交回的错误类型
struct MinutesError(String);                              // parse_minutes 自己的错误类型
impl From<ParseIntError> for MinutesError {               // 声明：ParseIntError 能做成 MinutesError
    fn from(error: ParseIntError) -> Self { MinutesError(format!("not a number: {error}")) }
}
fn parse_minutes(text: &str) -> Result<u32, MinutesError> {
    Ok(text.parse::<u32>()?)                              // 出错时，? 先调用上面的 from，再返回
}
fn main() {
    println!("{}", parse_minutes("http").unwrap_err().0);   // not a number: invalid digit found in string
}
```

上面这段 Rust 代码做的事，逐行看。

- 第 2 行 `use std::num::ParseIntError;`。`use` 是把一个名字请进来，第 8 章讲过。`std` 是 Rust 自带的工具箱，装好 Rust 就有。`num` 是 `std` 里面管数字的一个模块。`::` 读作“里面的”。这一行说的是：std 里面的 num 里面，放着 `ParseIntError`，把它请进来。它是 `parse()` 失败时交回的错误类型。
- 第 3 行定义 `MinutesError`。它是一个结构体，里面包着一段文字。它是下面这个函数自己的错误类型。
- 第 4 到 6 行是一份签字的声明：`ParseIntError` 能做成 `MinutesError`。
- 第 5 行是 `from` 的签名和它的做法，写在了一行。签名就是函数的第一行，写着它收什么、交回什么。
- 上一段代码把做法分三行写。这里做法只有一句，所以和签名写在了一行。两种写的是同一个意思。
- 做法是：把出错的原因写成一段文字，装进 `MinutesError`。`error`（错误）就是交进来的那个 `ParseIntError`。`not a number` 是“不是数字”。
- 第 7 行是函数的签名。`text`（文字）是交进来的参数。`-> Result<u32, MinutesError>` 读作“要么交回一个 `u32`，要么交回一个 `MinutesError`”。
- 第 8 行分两层。里面一层，`text.parse::<u32>()` 把文字变成数字。`::<u32>` 是在告诉 `parse()` 要变成哪种数字，第 9 章用过。它后面跟着 `?`。外面一层，`Ok(…)` 把成功拿到的数字装好，交回去。
- 第 11 行传入 `"http"`。它变不成数字。`unwrap_err()` 的意思是“打开盒子，要里面的 `Err`”。`.0` 取出 `MinutesError` 里包着的那段文字，打印出来。`not a number: invalid digit found in string` 是“不是数字：文字里有变不成数字的字符”。

第 8 行的 `?`，在出错时做了三步：

1. 看到 `Err`，错误类型是 `ParseIntError`。
2. 看函数的签名。第 7 行说，要交回的错误类型是 `MinutesError`。两种类型对不上。
3. 找转换头：有没有 `impl From<ParseIntError> for MinutesError`？有，就是第 4 到 6 行。调用它的 `from`，把错误换成 `MinutesError`，再往回交。

传入能变成数字的文字时，不出错，`from` 根本不会被调用。找不到那个转换头呢？编译器报 `E0277`。这一章后面的“进阶：这一章常见的三个错误”里，错误一带你看一次。

记住两句：写 `From`，不写 `Into`。`?` 在出错时，会拿 `From` 把错误换成函数要交回的类型。

***

## 进阶（选读）：一个参数，收两种类型

读不懂可以先跳过。

前面“一个参数，接收好几种类型”那一节的 `shout`，参数写的是 `impl Into<String>`。它只收能变成 `String` 的类型，数字 `42` 不收。JavaScript 没有这条界线。加号一碰到文字，就把另一头的东西也变成文字。

```js
// JavaScript —— 加号碰到文字，就把另一头的东西也变成文字
function label(name, value) {
  return name + "=" + value;
}
console.log(label("count", 3));        // count=3
console.log(label("list", [1, 2]));    // list=1,2
console.log(label("missing", null));   // missing=null
```

上面这段 JavaScript 代码做的事：`label`（贴标签）用加号把三样东西接成一段文字。三样是：名字、一个等号、值。它没有说 `value` 该是什么类型。所以数字 `3`、数组 `[1, 2]`、`null` 都能传进去。`count`（计数）、`list`（列表）、`missing`（缺失）是三次传进去的名字。`null` 的意思是“这里没有值”。加号一碰到文字，就把另一头也变成文字。数组变成 `"1,2"`，`null` 变成 `"null"`。

在 Rust 里，“要文字”有两种不同的需求。各有一个写法：

```rust
// Rust —— 要一个 String，参数写 impl Into<String>；只是要打印，参数写 impl Display
fn label(name: impl Into<String>, value: impl std::fmt::Display) -> String {
    format!("{}={}", name.into(), value)
}
fn main() {
    println!("{}", label("count", 3));                   // count=3
    println!("{}", label(String::from("price"), 9.99));  // price=9.99
    println!("{}", label("ok", true));                   // ok=true
    // println!("{}", label("list", vec![1, 2]));        // ❌ error[E0277]: `Vec<{integer}>` doesn't implement `std::fmt::Display`（列表没有 Display）
}
```

上面这段 Rust 代码做的事，逐行看。行号把第一行注释算进去。`name` 是名字，`value` 是值。`count`（计数）、`price`（价格）、`ok`（好）是三次调用传进去的名字。

- 第 2 行，两个参数，两种要求。`name: impl Into<String>` 的意思是“能变成 `String` 的类型都收”，和前面的 `shout` 一样。
- `value: impl std::fmt::Display` 的意思是“能打印的类型都收”。`impl Display` 是第 10 章的写法：参数的类型是一个空格，约束是 `Display`。
- 为什么 `Into` 直接写名字，`Display` 却写全名 `std::fmt::Display`？有些名字，Rust 自动替每个程序请了进来。`Into`、`From`、`String`、`Vec` 都是这样。`Display` 没有被自动请进来。它放在 `std` 里面的 `fmt` 模块里。要用它，得写全名，或者先 `use`。这里写的是全名。`::` 读作“里面的”。
- 第 3 行，`name.into()` 真的做出一个新的 `String`。`value` 不转换，只交给 `{}` 去打印。
- 第 6 行，传数字 `3`。它只是被打印，所以能收。
- 第 7 行，第一个参数传的是 `String`。它也能收。因为标准库给每一种类型都写了一份“从自己做出自己”的 `From`。`String` 变成 `String`，什么都没变。
- 第 9 行，传一个列表。`vec![1, 2]` 造的就是一个列表。报错里的 `Vec<{integer}>` 说的就是它。`Vec` 是“列表”这种类型的名字。`{integer}` 是编译器的写法，意思是“还没定下是哪种整数”。`doesn't implement` 是“没有实现”。编译器报 `E0277`，这一行只能注释掉。
- 有人说：列表能用 `{:?}` 打印，把第 3 行打印 `value` 的那个 `{}` 改成 `{:?}` 不就行了？能编译，可打印出来是“给程序员看”的样子。比如文字 `ok` 会带上引号，打印成 `"ok"`。这不是我们要的样子。所以列表不传给这个函数。

记住这条分工：要拿到一个 `String`，参数写 `impl Into<String>`。只是要打印，参数写 `impl Display`。前面的 `shout(42)` 会失败，因为 `shout` 要的是 `String`，而 `42` 变不成 `String`。`label("count", 3)` 能成功，因为 `3` 在这里只被打印。

为什么说数字变成文字是“打印”，不是“转换”？数字和文字是两种东西。同一个数字写成文字，写法也不止一种，比如 `3` 和 `3.0`。所以标准库里没有 `From<i32> for String`。`to_string()` 也在做转换，它靠的是 `Display` 这张清单。这里说“只是要打印”，指的是用 `{}` 打印这一步。这一步把值印进一段文字，不会交回一个 `String` 让你拿去用。

顺带一句：参数写了 `impl Into<…>`，函数就成了泛型函数。每一种传进来的类型，编译器都要各编译一份，第 10 章讲过。所以确实要收好几种类型时才这么写。只收一种的时候，直接写出那种类型更清楚。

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

## 进阶（选读）：把规则写进类型里

读不懂可以先跳过。

前面 `Hour` 那段代码，`TryFrom` 里写的是一条范围规则：0 到 23 才算一个小时。真实的程序里，这样的规则到处都是。用户名不能是空的。邮箱里要有 `@`。先看 JavaScript 里通常怎么写。

```js
// JavaScript —— “名字不能是空的”这条规则，每一处用到名字的地方都得自己记得检查
function signUp(rawName) {
  const name = rawName.trim();
  if (name.length === 0) return null;       // 这里记得检查了
  return `welcome, ${name}`;
}
function rename(user, rawName) {
  return `${user} is now "${rawName.trim()}"`;   // 这里忘了检查
}
console.log(signUp("   "));                 // null
console.log(rename("Ada", "   "));          // Ada is now ""
```

上面这段 JavaScript 代码做的事：`signUp`（注册）先去掉名字两头的空格，存进 `name`。去空格用的是 `trim()`。`const` 是在定义一个变量，而且以后不能再给它换值。再看 `name` 剩下几个字符，`length` 是“长度”。一个都不剩，就交回 `null`，意思是“这里没有值”。`===` 是 JavaScript 的严格相等，相当于 Rust 的 `==`。不空，就拼出一句 `welcome, 某某`，`welcome` 是“欢迎”。`rename`（改名）也要用名字，可它忘了检查。它只去掉空格，就拼出一句“某某 is now 某名字”，`is now` 是“现在是”。于是一个只有空格的名字，顺顺当当地混了过去。

问题不在程序员粗心。问题在规则没有固定的地方。每个用到名字的函数都得自己重写一遍检查。哪个函数忘了写，哪里就漏。Rust 的办法是把规则写进一次转换里。谁想做出这种值，都得经过这一次转换。

```rust
// Rust —— 规则只写在 TryFrom 里一次：空的名字做不出 UserName
#[derive(Debug)]                                 // 让 UserName 能用 {:?} 打印，第 3 章见过
struct UserName(String);                         // 用户名：里面包着一段文字
impl TryFrom<String> for UserName {              // 从 String 做出 UserName，可能失败
    type Error = String;                         // 失败时交回一段文字，说明原因
    fn try_from(raw: String) -> Result<Self, Self::Error> {
        if raw.trim().is_empty() {               // 去掉两头的空格，还剩东西吗
            return Err(String::from("the name is empty"));   // 什么都不剩：拒绝
        }
        Ok(UserName(raw.trim().to_string()))     // 不空的：去掉空格，复制一份包起来
    }
}
```

上面这段 Rust 代码做的事，逐行看。行号把第一行注释算进去。它和前面 `Hour` 的写法是同一个形状，只是规则换了一条。

- 第 2 行 `#[derive(Debug)]`，让 `UserName` 能用 `{:?}` 打印。
- 第 3 行定义 `UserName`。它是一个结构体，里面包着一段文字。
- 第 4 到 12 行是一份签字的声明：从一个 `String` 做出 `UserName`，可能失败。用的清单是 `TryFrom`，前面 `Hour` 讲过。
- 第 5 行 `type Error = String;`。这是在声明：失败时，`Err` 里装的是一段文字。前面 `Hour` 也写了这一行。
- 第 6 行是 `try_from` 的签名，也就是它的第一行。它收一个 `String`，在这里叫 `raw`（原始的，指用户原来交上来的那段文字）。它交回一个 `Result`。
- 第 6 行的 `Self::Error` 读作“Self 里面的 Error”，指的就是第 5 行那个 `String`。写成 `Result<Self, String>` 也行。两种写法是一回事，这里照着 `Hour` 写。
- 第 7 行 `raw.trim().is_empty()` 分两步。先去掉 `raw` 两头的空格。`is_empty()` 再问一句：还剩东西吗？
- 第 8 行，什么都不剩，就交回 `Err`，里面是一句说明。`the name is empty` 是“名字是空的”。`return` 是“现在就交回，函数到此为止”，第 4 章讲过。
- 第 10 行，不空，就交回 `Ok`。两种交回的写法这里都有。第 8 行在中间，交回以后函数就得停下，所以写了 `return`。第 10 行是最后一行，不写分号，就是把值交给函数外面，第 4 章讲过。
- 第 10 行还分两步。`raw.trim()` 借来一段去掉空格的文字。它还挂在 `raw` 里面，不是 `UserName` 自己的。`to_string()` 把它复制一份，做成一个新的 `String`。`UserName` 要自己保管一段文字，所以复制这一份，再包进去。

这一段只有声明，单独放着不能运行。把上面这一段和下面这段 `main` 一起换进 `hello` 项目的 `src/main.rs`。上面那段在前，下面这段在后，中间空一行。然后在 `hello` 文件夹里运行 `cargo run`。

```rust,ignore
fn main() {
    println!("{:?}", UserName::try_from(String::from("  Ada  ")));   // Ok(UserName("Ada"))
    println!("{:?}", UserName::try_from(String::from("   ")));       // Err("the name is empty")
}
```

屏幕上先是一条警告，后面才是两行输出。警告写着 field 0 is never read，意思是“字段 0 从来没被读过”。这个例子只把整个 `UserName` 打印出来，没有单独去读它里面的文字。编译器觉得那段文字多余。它不影响运行，不用管。再看两行输出。`"  Ada  "` 两头有空格，中间有字，合格。`{:?}` 把 `Ok` 和里面的 `UserName("Ada")` 一起印了出来。`"   "` 只有空格，去掉以后什么都不剩，被拒绝了。

更重要的区别在转换之后。想写一个像 `rename` 那样的函数，可以让它的参数就是 `UserName`。调用的人必须先做一次转换，才交得出这个参数。转换就是检查。规则只在 `try_from` 里写了一次。到处调用它，就到处都有检查。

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

***

## 进阶：这一章常见的三个错误

这一章的报错，多半和转换有关。下面三个，几乎人人都会遇到一次。错误一是 `?` 要换一种错误，却找不到 `From`。错误二是该写 `From` 的地方写了 `Into`，再补上 `From` 就撞车了。错误三是想给别人的类型补一份 `From`。看报错还是只看三处。`error:` 那行是结论。`-->` 那行是地点。代码下面的箭头指出位置。

先把输入法切到英文。下面几段是写错的代码，看它错在哪就行。想亲眼看报错，就把它换进 `hello` 项目的 `src/main.rs`，在 `hello` 文件夹里运行 `cargo run`。提示符的最后必须是 `hello`。看完把它换下来，再换下一段。第一行中文注释可以不打，不打的话报错里的行号各减 1。

### 错误一：那个类型没有 `From`，转换做不成

前面“`?` 为什么会自动用它”那一小节说过：出错时，`?` 会去找 `From`。找到了，才把错误换成函数要交回的类型。找不到呢？把那一小节最后一段代码里的 `use` 那一行和 `impl From` 那一块删掉，就是下面这段：

```rust,ignore
// Rust —— ❌ MinutesError 没有声明它能从 ParseIntError 变过来
struct MinutesError(String);                         // parse_minutes 自己的错误类型
fn parse_minutes(text: &str) -> Result<u32, MinutesError> {
    Ok(text.parse::<u32>()?)                         // parse 出错时交回的是 ParseIntError，不是 MinutesError
}
fn main() {
    println!("{}", parse_minutes("http").unwrap_err().0);
}
```

编号 `E0277`，第 10 章见过。报错很长，只留下要紧的几行，中间略去了几行：

```text
error[E0277]: `?` couldn't convert the error to `MinutesError`
 --> src/main.rs:4:27
  |
4 |     Ok(text.parse::<u32>()?)
  |             --------------^ the trait `From<ParseIntError>` is not implemented for `MinutesError`
note: `MinutesError` needs to implement `From<ParseIntError>`
  = note: the question mark operation (`?`) implicitly performs a conversion on the error value using the `From` trait
```

按三处来看。代码框第一行是注释，`?` 在第 4 行：

- **结论**（第一行）：`?` 没法把错误换成 `MinutesError`。`couldn't convert` 是“换不成”。
- **地点**（第二行）：`src/main.rs:4:27`，第 4 行，`?` 所在的那一行。
- **箭头**：`--------------` 画在 `parse::<u32>()` 下面。`^` 指着 `?`。旁边那句是说：`From<ParseIntError>` 这张清单，`MinutesError` 没有实现。

最后两行都是 `note`（说明）。第一行直说原因：`MinutesError` 得实现 `From<ParseIntError>`。第二行说的是 `?` 在背后做的事。翻译过来是：问号运算符会用 `From` 这个 trait，悄悄地把错误值换一种类型。

为什么错：`parse` 失败时交回的错误是 `ParseIntError`。函数说好了交回 `MinutesError`。`?` 要找一个从 `ParseIntError` 到 `MinutesError` 的转换头。你的代码里没有这一份，它就做不成。

怎样改，两个办法。

办法一，写 `From`。给 `MinutesError` 补一份签字的声明。改对的代码，就是前面那一小节的最后一段代码。和那段相比，这里少了两样。一样是开头请 `ParseIntError` 进来的那行 `use`。另一样是中间 `impl From<ParseIntError> for MinutesError` 那一块。从那段代码里把这两样照原样抄过来就行。以后凡是交回 `MinutesError` 的函数，里面的 `?` 都能用上它。

办法二，手动换。不写 `From`，在 `?` 的前面用 `map_err`。第 9 章讲过它：

```rust
// Rust —— ✅ 不写 From，用 map_err 手动换
struct MinutesError(String);                         // parse_minutes 自己的错误类型
fn parse_minutes(text: &str) -> Result<u32, MinutesError> {
    let minutes = text.parse::<u32>()                // 失败时，里面的错误是 ParseIntError
        .map_err(|error| MinutesError(format!("not a number: {error}")))?;   // 手动换成 MinutesError
    Ok(minutes)
}
fn main() {
    println!("{}", parse_minutes("http").unwrap_err().0);   // not a number: invalid digit found in string
}
```

上面这段 Rust 代码做的事：和写错的那段相比，改的是第 4 到 6 行。第 4、5 两行是同一句代码。一行写不下，就从点前面断开：第 4 行末尾不写分号，第 5 行用 `.` 开头，接着写。`text.parse::<u32>()` 后面接上 `.map_err(…)`，再接 `?`。`.map_err(…)` 只在失败时起作用。它的括号里是一段小函数，写成 `|error| …`。竖线中间的 `error`，是给交进来的错误起的名字。箭头后面是它交回的东西：一个 `MinutesError`。这样 `ParseIntError` 就换成了 `MinutesError`。换好了，`?` 看到类型对得上，就直接往回交。第 6 行 `Ok(minutes)` 没有分号，是把值交给函数外面，第 4 章讲过。运行它，打印 `not a number: invalid digit found in string`（不是数字：文字里有变不成数字的字符）。

两种办法怎么选：同一句 `parse()?` 在好几个函数里都出现，就写 `From`。写一次，处处能用。只在一处用，两种都行。

顺带一句：用 `into()` 时也会碰到同一类报错，编号也是 `E0277`。比如 `Minutes` 只有 `From<u32>`，却写 `let m: Minutes = "90".into();`。它的第一行，就是第 10 章错误二那句 `the trait bound … is not satisfied`。这个例子不能靠补 `From` 来改。文字可能变不成数字，会失败的转换不写成 `From`。该用 `parse()`，或者这一章前面的 `TryFrom`。

### 错误二：该写 `From`，却写了 `Into`

想把 `u32` 变成 `Minutes`，该写的是 `impl From<u32> for Minutes`。有人照着 `Into` 那句“把我变成别的东西”，写了 `impl Into<Minutes> for u32`。这一份单独放着，编译器不拦。可是后来再照着书补上 `From`，两份就撞车了：

```rust,ignore
// Rust —— ❌ 写了 From，又自己写了一份 Into
struct Minutes(u32);                        // 时长，单位是分钟
impl From<u32> for Minutes {                // 这一份是对的
    fn from(n: u32) -> Self { Minutes(n) }
}
impl Into<Minutes> for u32 {                // 这一份多余：Into 是白送的
    fn into(self) -> Minutes { Minutes(self) }
}
fn main() {
    let m: Minutes = 90.into();             // 用 into() 造一个 Minutes
    println!("{}", m.0);
}
```

编号 `E0119`，这一章前面没见过。报错也删过几行，中间的空行略去了：

```text
error[E0119]: conflicting implementations of trait `Into<Minutes>` for type `u32`
 --> src/main.rs:6:1
  |
6 | impl Into<Minutes> for u32 {                // 这一份多余：Into 是白送的
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^
  = note: conflicting implementation in crate `core`:
          - impl<T, U> Into<U> for T
            where U: From<T>;
```

按三处来看。代码框第一行是注释，出事的是第 6 行：

- **结论**（第一行）：`Into<Minutes>` 这张清单，给 `u32` 写了两份实现，互相冲突。`conflicting` 是“冲突的”，`implementations` 是“实现”。
- **地点**（第二行）：`src/main.rs:6:1`，第 6 行，自己写的那份 `impl Into`。
- **箭头**：`^^^^^^^^^^^^^^^^^^^^^^^^^` 指着 `impl Into<Minutes> for u32` 这几个字。

下面几行 `note`（说明）说的是：已经有一份和你冲突的实现，写在 `core` 里。`core` 是标准库最里面的那一部分，把它当成标准库就行。最后那行 `impl<T, U> Into<U> for T where U: From<T>`，分两截读。前半截 `impl<T, U> Into<U> for T` 说的是“给 `T` 写一份 `Into<U>`”。`where` 是“条件是”的意思，第 10.1 章讲过它。后半截 `U: From<T>` 是条件：`U` 能从 `T` 做出来。`T` 和 `U` 只是两个类型的代号。合起来就是：只要 `U` 能从 `T` 做出来，`T` 就自动能变成 `U`。这正是前面说的那条规定：写了 `From`，`Into` 就自动有了。你写的那份 `Into`，和白送的那份，是同一样东西。

为什么错：第 3 到 5 行写了 `From<u32> for Minutes`。标准库马上自动给 `u32` 贴上了 `Into<Minutes>` 的标签。第 6 到 8 行又给同一个类型贴同一张标签。编译器不知道该听哪一份的，所以干脆不让贴。

怎样改：把第 6 到 8 行整个删掉，只留 `From`。删掉以后，第 10 行的 `90.into()` 照样能用。改对的完整写法，就是前面“`From` 是一张清单”那一节的第一段代码。

记住：实现的时候写 `From`，不写 `Into`。读 `From` 的时候看两头：`for` 后面是要变成的那种类型，尖括号里是从哪种来。`Into` 正好反过来：`for` 后面是从哪种来，尖括号里是要变成哪种。刚才的 `impl Into<Minutes> for u32`，说的就是 `u32` 能变成 `Minutes`。

### 错误三：给别人的类型补 `From`

前面说过，标准库里没有 `From<i32> for String`。有人想自己补上：

```rust,ignore
// Rust —— ❌ 想给标准库的 String 补一个 From<i32>
impl From<i32> for String {                 // i32 和 String 都是标准库的，不是自己写的
    fn from(n: i32) -> Self {
        n.to_string()                       // 数字变成文字，其实是“打印”
    }
}
fn main() {
    let text = String::from(7);             // 想让一个 i32 直接变成文字
    println!("{text}");
}
```

编号 `E0117`，这一章前面也没见过。报错只留前 8 行：

```text
error[E0117]: only traits defined in the current crate can be implemented for types defined outside of the crate
 --> src/main.rs:2:1
  |
2 | impl From<i32> for String {                 // i32 和 String 都是标准库的，不是自己写的
  | ^^^^^---------^^^^^------
  |      |             |
  |      |             `String` is not defined in the current crate
  |      this is not defined in the current crate because this is a foreign trait
```

按三处来看。代码框第一行是注释，出事的是第 2 行：

- **结论**（第一行）：只有自己 crate 里的 trait，才能给不是自己写的类型写实现。`crate` 第 10 章讲过，相当于一个包。报错里的 `defined outside of the crate` 是“定义在 crate 外面”。
- **地点**（第二行）：`src/main.rs:2:1`，第 2 行。
- **箭头**：这一行有四段记号，一段一段对着代码看。开头的 `^^^^^` 画在 `impl` 和它后面的空格下面。接着的 `---------` 画在 `From<i32>` 下面。中间的 `^^^^^` 画在 `for` 和两边的空格下面。最后的 `------` 画在 `String` 下面。

画 `-` 的只有两段：`From<i32>` 和 `String`。报错说的就是这两样。画 `^` 的两段只是把它们隔开，不用管。

记号那一行下面还有三行。第一行里有两个 `|`，是两根小竖线。一根立在 `From` 的 `F` 下面。另一根立在 `String` 的 `S` 下面。后两行是两句说明，各接在一根竖线下面。先看接在 `String` 下的那一句。它写着 `String` is not defined in the current crate。意思是：`String` 不是你在这个包里定义的。接在 `From` 下面的那句里有 `foreign trait`，是“别人的 trait”。`From` 是标准库的，也不是你定义的。

为什么错：第 10 章讲过一条规矩。trait 或者类型，至少有一个是在你这个 crate 里定义的，你才能写 `impl`。放到 `From` 上：`for` 后面的类型和尖括号里的类型，至少有一个是你自己写的。这里 `i32` 和 `String` 都是标准库的。两个都不是你的，就不能写。换成 `&str` 也一样。`impl From<i32> for &str` 报的是同一个错，因为 `&str` 也是标准库的。

怎样改：这份 `From` 补不上。数字变成文字，本来就该用 `to_string()`：

```rust
// Rust —— ✅ 数字变成文字，用 to_string()，不用 From
fn main() {
    let text = 7.to_string();               // 7 是 i32。to_string() 是“打印”，第 10 章见过
    println!("{text}");                     // 7
}
```

上面这段 Rust 代码做的事：第 3 行在 `7` 后面写 `.to_string()`，做出文字 `"7"`。运行它，打印 `7`。真要一个“从数字做出来”的自己写的类型，就用第 10 章的新类型。自己定义一个小结构体，给它写 `From`。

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

<details>
<summary><strong>🏋️ 练习：一个参数，两种类型都能收</strong>（点击展开）</summary>

**挑战**：写一个函数 `describe`（描述）。它的参数既能收一个 `u32`，也能收一个 `Minutes`。两种都打印出“多少分钟”。`Minutes` 就是前面“`From` 是一张清单”那一节里的时长，单位是分钟。

1. 看一眼终端的提示符。
   - 如果它的最后是某个项目的名字，先输入 `cd ..`，回到上一级文件夹。`cd ..` 的意思就是“回到上一级文件夹”。
   - 然后用 `cargo new describe` 创建项目。再输入 `cd describe`，进入这个项目。`cd describe` 的意思是“进入 `describe` 文件夹”。
   - 下面的命令都在这个窗口里运行。
2. 用编辑器打开 `describe` 项目里的 `src/main.rs`，和第 2 章打开 `hello` 的 `main.rs` 是同一个办法。先把输入法切到英文。把 `src/main.rs` 整个换成下面两段，段和段中间空一行。注释可以不打。两段里一共有三处 `/*  */`。`/*  */` 是一个空位：把 `/*`、`*/` 连同中间的空格整个删掉，把代码写在原来的地方。下面说到哪一行，都用那一行开头的字来指，不数行号。

```rust,ignore
// Rust —— 一个参数，两种类型都能收
struct Minutes(u32);                                     // 时长，单位是分钟
/*  */                                                   // (1) 声明：从一个 u32 做出一个 Minutes
    fn from(n: u32) -> Self {
        /*  */                                           // (2) 把 n 包起来，交出一个 Minutes
    }
}
```

```rust,ignore
fn describe(minutes: impl Into<Minutes>) -> String {     // 能变成 Minutes 的类型都收
    let minutes: Minutes = /*  */;                       // (3) 真正变成 Minutes
    format!("{} minutes", minutes.0)
}
fn main() {
    println!("{}", describe(90));                        // 90 minutes
    println!("{}", describe(Minutes(45)));               // 45 minutes
}
```

3. 先看懂给出的部分：
   - `struct Minutes(u32);` 那一行定义 `Minutes`，和前面那一节里的一样。它是一个结构体，里面包着一个 `u32`。
   - 第一段里从 (1) 到它下面单独一个 `}`，是把那一节里的 `impl From<u32> for Minutes { … }` 挖空了两处。(1) 是它的第一行。(2) 是 `from` 的做法。
   - 第二段的 `fn describe(minutes: impl Into<Minutes>) -> String {` 对参数提了要求：能变成 `Minutes` 的类型都收。它下面 (3) 那一行把它真正变成 `Minutes`。再下面那行，`minutes.0` 是包在里面的数字，`format!` 把它填进文字里。
   - (3) 那一行里，`minutes` 这个名字用了两次。等号右边的 `minutes` 是交进来的东西，比如数字 `90`。等号左边的 `minutes` 是包好的 `Minutes`。一个名字用两次，第 3 章叫遮蔽：从这一行起，`minutes` 指的是新造的那个。
4. 提示，三处：
   - (1) 写 `impl From<u32> for Minutes {`。注意 `for` 后面是要变成的那种类型。
   - (2) 想想那一节里 `from` 的大括号里面那一行是怎么写的。大括号就是 `{` 和 `}`，里面写的是 `from` 的做法。那一行把交进来的 `n` 包了起来。这里照着写。这一处自己写，写完再对照参考答案。
   - (3) 写 `minutes.into()`。等号左边已经写了 `: Minutes`，所以 `into()` 知道要变成什么。
5. 运行 `cargo run`。应该打印两行：`90 minutes`、`45 minutes`。两次调用，一次传的是数字，一次传的是 `Minutes`。
6. 想一想：把 `main` 里 `describe(90)` 的 `90` 改成 `"90"`，会怎样？先猜，再试。编译器报 `E0277`，和常见错误里的错误一编号相同，第一行不一样。这一次第一行是 `the trait bound … is not satisfied`，第 10 章的错误二见过这句。它说的是：`Minutes` 没有 `From<&str>`，文字变不成 `Minutes`。看完改回去。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 一个参数，两种类型都能收
struct Minutes(u32);                                     // 时长，单位是分钟
impl From<u32> for Minutes {                             // (1) 声明：从一个 u32 做出一个 Minutes
    fn from(n: u32) -> Self {
        Minutes(n)                                       // (2) 把 n 包起来
    }
}
```

```rust,ignore
fn describe(minutes: impl Into<Minutes>) -> String {     // 能变成 Minutes 的类型都收
    let minutes: Minutes = minutes.into();               // (3) 真正变成 Minutes
    format!("{} minutes", minutes.0)
}
fn main() {
    println!("{}", describe(90));                        // 90 minutes
    println!("{}", describe(Minutes(45)));               // 45 minutes
}
```

**关键要点**：写了 `From<u32> for Minutes`，`u32` 就自动能变成 `Minutes`。参数写 `impl Into<Minutes>`，函数就两种都收。函数第一行先 `.into()`，后面只和 `Minutes` 打交道。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：让 `?` 自己换一种错误</strong>（点击展开）</summary>

**挑战**：函数 `parse_age` 把一段文字变成年龄，年龄是一个 `u32`。它自己的错误类型是 `AgeError`。请给 `AgeError` 写一份 `From`，让函数里的 `?` 自己把 `parse` 的错误换成 `AgeError`。整段代码里不写 `map_err`。

1. 看一眼提示符。如果它的最后是 `describe`，先输入 `cd ..`，回到上一级文件夹。然后用 `cargo new age` 创建项目，再 `cd age` 进入它。用编辑器打开 `age` 项目里的 `src/main.rs`。输入法保持在英文。
2. 把 `src/main.rs` 整个换成下面两段，中间空一行。注释可以不打。有三处 `/*  */`，填法和上一题一样。下面说哪一行，也用那一行开头的字来指。

```rust,ignore
// Rust —— 让 ? 自己把 ParseIntError 换成 AgeError
use std::num::ParseIntError;                             // parse 失败时交回的错误类型
struct AgeError(String);                                 // parse_age 自己的错误类型
/*  */                                                   // (1) 声明：ParseIntError 能做成 AgeError
    fn from(error: ParseIntError) -> Self {
        /*  */                                           // (2) 把原因写成一段文字，装进 AgeError
    }
}
```

```rust,ignore
fn parse_age(text: &str) -> /*  */ {                     // (3) 要么一个 u32，要么一个 AgeError
    let age = text.parse::<u32>()?;                      // 出错时，? 会先调用上面的 from
    Ok(age)
}
fn main() {
    println!("{}", parse_age("http").unwrap_err().0);    // not an age: invalid digit found in string
}
```

3. 先看懂给出的部分：
   - `struct AgeError(String);` 那一行定义错误类型。它是一个结构体，里面包着一段文字。
   - 第二段里 `let age = text.parse::<u32>()?;` 这一句的末尾是 `?`。出错时，它会去找 `From<ParseIntError> for AgeError`。找到了，就先换一下，再往回交。
   - 前面那一小节写成一行 `Ok(text.parse::<u32>()?)`。这里分成两行：先把拿到的数字存进 `age`，最后再用 `Ok(age)` 交回去。两种写法做的事一样。分两行是第 9 章 `double` 的写法。`Ok(age)` 那一行没有分号，是把值交给函数外面，第 4 章讲过。
   - `main` 里传入的是 `"http"`，它变不成数字。`unwrap_err()` 是“打开盒子，要里面的 `Err`”。`.0` 取出 `AgeError` 里包着的那段文字。
4. 提示，三处：
   - (1) 照着前面“`?` 为什么会自动用它”那一小节里 `impl From<ParseIntError> for MinutesError {` 这一行写。`for` 后面换成这道题的错误类型。这一处自己写，写完再对照参考答案。
   - (2) 写 `AgeError(format!("not an age: {error}"))`。`not an age` 是“不是年龄”。
   - (3) 写 `Result<u32, AgeError>`。
5. 运行 `cargo run`。应该打印 `not an age: invalid digit found in string`（不是年龄：文字里有变不成数字的字符）。
6. 想一想：填好以后，把 (1) 那一行开始、到它下面单独一个 `}` 那一行结束的整块删掉。那一块填好后是五行：第一行以 `impl From<` 开头，最后一行是单独一个 `}`。删掉以后再运行一次。会看到 `E0277`，就是常见错误里的错误一。还会多一条警告，说 `use` 那一行没用上。这是对的：删掉了那一块，`ParseIntError` 这个名字就没人用了。看完把它加回去。

<details>
<summary>🔑 参考答案</summary>

```rust,ignore
// Rust —— 让 ? 自己把 ParseIntError 换成 AgeError
use std::num::ParseIntError;                             // parse 失败时交回的错误类型
struct AgeError(String);                                 // parse_age 自己的错误类型
impl From<ParseIntError> for AgeError {                  // (1) 声明：ParseIntError 能做成 AgeError
    fn from(error: ParseIntError) -> Self {
        AgeError(format!("not an age: {error}"))         // (2) 把原因写成一段文字，装进 AgeError
    }
}
```

```rust,ignore
fn parse_age(text: &str) -> Result<u32, AgeError> {      // (3) 要么一个 u32，要么一个 AgeError
    let age = text.parse::<u32>()?;                      // 出错时，? 会先调用上面的 from
    Ok(age)
}
fn main() {
    println!("{}", parse_age("http").unwrap_err().0);    // not an age: invalid digit found in string
}
```

**关键要点**：写了 `impl From<ParseIntError> for AgeError`，`?` 在出错时就会自动调用它。同一种换法要在好几个函数里用，写一次 `From`，比每处写 `map_err` 省事。

</details>
</details>

***
