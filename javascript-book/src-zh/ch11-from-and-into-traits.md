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

`Number(value)` 用的是一整套规则：文字两头的空白会被去掉，剩下的部分必须整个是一个数字，`"42px"` 得到 `NaN`；空字符串 `""` 算个特例，得到 `0`。`null` 得到 `0`，`undefined` 得到 `NaN`（这两个都表示“这里没有值”）；`true` 得到 `1`，空数组得到 `0`，`[7]` 得到 `7`。`parseInt` 宽容得多：它跳过开头的空格，读到几个数字就算几个，后面的部分一概不管（一个数字都没有时得到 `NaN`）。一元 `+` 做的事和 `Number()` 一样；宽松相等 `==` 在比较之前可能会先转换一边（`===` 叫严格相等，它从不转换）。

`String(x)` 能把任何东西变成文字（`String([1, 2])` 是 `"1,2"`），而 `NaN` 是一个再普通不过的值，它会一路流进后面的每一次计算里（`NaN + 1` 还是 `NaN`）：没有什么能拦住程序。JavaScript 给出 `NaN` 的地方，Rust 给你的是一个 `Result`：`parse()` 返回 `Ok(9.99)` 或者一个 `Err`，不先处理这个 `Err`，就拿不到那个数字（[第 9 章 — 错误处理](ch09-error-handling.md)）。

### 同一段文字，三种读法

`Number()` 和 `parseInt()` 不是 JavaScript 里仅有的一对“文字变数字”的函数，还有一个 `parseFloat()`。它们读起“不太干净”的文字来，做法各不相同。把同一段文字交给这三个函数，差别一目了然。

```js
// JavaScript —— 同一串文字交给三个函数，读法各不相同
console.log(Number("12.9"), parseInt("12.9", 10), parseFloat("12.9"));   // 12.9 12 12.9
console.log(Number("1e3"), parseInt("1e3", 10), parseFloat("1e3"));      // 1000 1 1000
console.log(Number(""), parseInt("", 10), parseFloat(""));               // 0 NaN NaN
console.log(Number("42px"), parseInt("42px", 10), parseFloat("42px"));   // NaN 42 42
console.log(Number(" 42 "), parseInt(" 42 ", 10), parseFloat(" 42 "));   // 42 42 42
```

上面这段 JavaScript 代码做的事：每一行把同一段文字交给三个函数，`console.log` 把三个结果印在同一行上，中间隔一个空格。第一个是 `Number(…)`。第二个是 `parseInt(…)`，第二个参数 `10` 的意思是“按我们平常用的十进制来读”。第三个是 `parseFloat(…)`，名字的意思是“解析出小数”：它和 `parseInt` 一样只读开头、读到看不懂的地方就停，但小数点后面的数字也要。

结果里有三个陷阱。第一，`parseInt("12.9", 10)` 给出 `12`：小数点后面的 `.9` 被悄悄扔掉了。第二，`parseInt("1e3", 10)` 给出 `1`，不是 `1000`：`1e3` 是 JavaScript 里“1 乘 10 的 3 次方”的写法，`parseInt` 读到字母 `e` 就停了。第三，空字符串 `""` 在 `Number` 那里是 `0`，在另外两个函数那里才是 `NaN`。而带空格的 `" 42 "`，三个函数都照收。

Rust 把文字变成数字，常用的只有 `parse()`，规矩也只有一个：整段文字必须正好是一个数字，否则就是 `Err`。

```rust
// Rust —— parse() 只认整段文字：要么整段都是数字，要么就是 Err
fn whole(text: &str) -> String {
    match text.parse::<i32>() {
        Ok(number) => format!("Ok({number})"),
        Err(error) => format!("Err({error})"),
    }
}

fn decimal(text: &str) -> String {
    match text.parse::<f64>() {
        Ok(number) => format!("Ok({number})"),
        Err(error) => format!("Err({error})"),
    }
}

fn main() {
    for text in ["42", " 42 ", "12.9", "1e3", "", "42px"] {
        println!("{text:?} → {:<46} {}", whole(text), decimal(text));
    }
}
```

```text
"42" → Ok(42)                                         Ok(42)
" 42 " → Err(invalid digit found in string)             Err(invalid float literal)
"12.9" → Err(invalid digit found in string)             Ok(12.9)
"1e3" → Err(invalid digit found in string)             Ok(1000)
"" → Err(cannot parse integer from empty string)    Err(cannot parse float from empty string)
"42px" → Err(invalid digit found in string)             Err(invalid float literal)
```

上面这段 Rust 代码做的事：两个小函数分别把文字解析成整数（`parse::<i32>()`）和小数（`parse::<f64>()`），再把结果写成一行文字：成功写 `Ok(数字)`，失败就写出原因。`main` 里的 `for` 循环对六段文字各打印一行。`{text:?}` 把文字连引号一起印出来；`{:<46}` 的意思是“左边这一栏至少占 46 个字符宽，不够就补空格”，这样右边一栏才能对齐。左边一栏是整数的结果，右边一栏是小数的结果。

对照着看，JavaScript 能“蒙混过去”的地方，Rust 一律拒绝。`" 42 "` 两头有空格，是 `Err`；想接受带空格的输入，得先自己写 `text.trim()`。`"12.9"` 解析成整数也是 `Err`：Rust 不会像 `parseInt` 那样只读开头、把 `.9` 扔掉；想要 `12`，就先解析成 `f64`，再自己决定怎样取整。空字符串是 `Err`，而不是 `0`。而且每一种失败都带着原因：`invalid digit found in string`（文字里有不是数字的字符）、`invalid float literal`（不是合法的小数写法）、`cannot parse integer from empty string`（不能从空字符串解析出整数）。

### 宽松相等 `==` 的怪事

`"42" == 42` 的结果是 `true`，因为宽松相等（`==`）在两边类型不一样时，会先把一边变成另一边的类型。这条规则一环套一环，结果常常出人意料。

```js
// JavaScript —— 宽松相等 == 会先把一边转换类型，结果常常出人意料
console.log(0 == "");            // true —— "" 先变成 0
console.log("" == "0");          // false —— 两边都是文字，不用转换
console.log(0 == "0");           // true —— "0" 先变成 0
console.log(null == undefined);  // true —— 这一对是特例：谁也不转换，直接算相等
console.log(null == 0);          // false
console.log([] == 0);            // true —— [] 先变成 ""，再变成 0
console.log(NaN == NaN);         // false —— NaN 连自己都不等于
```

上面这段 JavaScript 代码做的事：七行都在问“左边和右边相等吗”，把 `true` 或 `false` 打印出来。`[]` 是一个空数组；`null` 和 `undefined` 都表示“这里没有值”；`NaN` 是前面说过的“不是数字”的那个值。

把前三行连起来看：`""` 等于 `0`（第 1 行），`0` 等于 `"0"`（第 3 行），可 `""` 偏偏不等于 `"0"`（第 2 行）。两个都和 `0` 相等的值，彼此却不相等。最后一行在 JavaScript 和 Rust 里都成立：`NaN` 不等于任何值，包括它自己。所以在 JavaScript 里判断“是不是 `NaN`”不能写 `x == NaN`，要用 `Number.isNaN(x)`。

Rust 的 `==` 从不转换类型，这一串怪事大半写不出来：

```rust
// Rust —— == 从不转换类型：两边的类型不一样，根本不能比较
fn main() {
    // let text_matches = 0 == "";          // ❌ error[E0277]: can't compare `{integer}` with `&str`（整数不能和文字比较）
    // let same_number = 7_i64 == 7_i32;    // ❌ error[E0308]: mismatched types（类型不匹配：i64 和 i32 是两种类型）
    // let both_empty = null == undefined;  // ❌ error[E0425]: cannot find value `null` in this scope（Rust 里没有 null）
    let nan = f64::NAN;
    println!("{}", 7_i64 == i64::from(7_i32));   // true —— 两边都是 i64 以后才能比较
    println!("{}", nan == nan);                  // false —— NaN 不等于它自己，这一点和 JavaScript 一样
    println!("{}", nan.is_nan());                // true —— 想知道“是不是 NaN”，要问 is_nan()
}
```

上面这段 Rust 代码做的事：前三行被注释掉了，因为它们编译不过。整数和文字用 `==` 比较，编译器报 `E0277`；连 `i64` 和 `i32` 都不行，因为是两种类型（`E0308`）；`null` 在 Rust 里根本不存在，所以报的是“找不到 `null`”（`E0425`）。想比较，先亲口转换：`i64::from(7_i32)` 把右边的 `i32` 变成 `i64`，两边是同一种类型了，比较才能进行。最后两行是 `NaN`：`f64::NAN` 是标准库里现成的一个 `NaN` 值；它不等于自己，所以要问 `is_nan()`。至于 `null == undefined`，Rust 没有 `null` 和 `undefined`，表示“没有值”用的是第 6 章的 `Option`。

***

## From 和 Into

> **📖 名词解释**
> - **`Self`**：在 `impl` 块里写 `Self`，就是指“正在实现这个 trait 的那个类型”。在 `impl From<u32> for UserId` 里，`Self` 就是 `UserId`。
> - **`&str` 和 `String`**：都是字符串。`&str` 是一段文字的引用（借来用），`String` 是自己占着一块内存的文字（第 3 章）。
> - **泛型实现（blanket implementation）**：一口气为一整类类型写的 `impl`，不是只给某一个类型写的。
> - **`Display`**：“能把值变成文字给人看”的能力清单。

这一章的主角是两个 trait，它们说的是同一件事的两个方向：`A` 类型的值可以变成 `B` 类型的值，而且这件事永远不会失败。`From<A>` 只有一个方法，`fn from(value: A) -> Self`；`Into<B>` 有一个镜像的方法，`fn into(self) -> B`。从 [第 3 章 — 内置类型和变量](ch03-built-in-types-and-variables.md) 开始，你就在调用前一个了：`String::from("hello")` 里的 `from`，就是标准库在 `impl From<&str> for String` 里写的那个方法。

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

### 收任何能打印的东西：`impl Display` 参数

`impl Into<String>` 只收“能变成 `String`”的类型，数字不在其中。JavaScript 那边没有这条界线：任何值只要碰上文字，就会自动变成文字。

```js
// JavaScript —— 加号遇到文字，就把另一头的东西也变成文字
function label(name, value) {
  return name + "=" + value;
}
console.log(label("count", 3));        // count=3
console.log(label("list", [1, 2]));    // list=1,2
console.log(label("missing", null));   // missing=null
console.log(1 + 2 + "3");              // 33 —— 先算 1 + 2，再把 "3" 接上去
console.log("3" + 2 + 1);              // 321 —— 从左往右，一路变成文字
console.log("3" - 1);                  // 2 —— 减号只做减法：先把 "3" 变成数字
```

上面这段 JavaScript 代码做的事：函数 `label` 用加号把三样东西接成一段文字：名字、一个等号、值。它没有说 `value` 该是什么类型，所以数字 `3`、数组 `[1, 2]`、`null` 都能传进去。加号遇到文字，就把另一头的东西也变成文字：数组变成 `"1,2"`，`null` 变成 `"null"`。后三行是加号和减号的把戏。加号从左往右算：`1 + 2 + "3"` 先算出数字 `3`，再接上文字 `"3"`，得到 `"33"`；`"3" + 2 + 1` 第一步就把 `2` 变成了文字，于是一路接下去，得到 `"321"`。减号只会做减法，所以它先把 `"3"` 变成数字，得到 `2`。

在 Rust 里，“要变成文字”有两种不同的需求，各有一个写法：

```rust
// Rust —— 要一个 String，参数写 impl Into<String>；只是要打印，参数写 impl Display
use std::fmt::Display;

fn label(name: impl Into<String>, value: impl Display) -> String {
    format!("{}={}", name.into(), value)
}

fn main() {
    println!("{}", label("count", 3));                   // count=3
    println!("{}", label(String::from("price"), 9.99));  // price=9.99
    println!("{}", label("ok", true));                   // ok=true
    // println!("{}", label("list", vec![1, 2]));        // ❌ error[E0277]: `Vec<{integer}>` doesn't implement `std::fmt::Display`
}
```

上面这段 Rust 代码做的事：两个参数的约束不一样。`name: impl Into<String>` 的意思是“任何能变成 `String` 的类型”，和前面的 `shout` 一样，函数里的 `name.into()` 真的做出一个新的 `String`。`value: impl Display` 的意思是“任何能打印的类型”：它不转换什么，只是让 `format!` 里的 `{}` 可以把这个值印出来。`Display` 是一张能力清单，上面写着“我能把自己变成文字给人看”；数字、小数、布尔值和字符串都实现了它，本章后面的“一个业务类型”一节会亲手给它写一个实现。所以第一行打印的 `count=3`，和 JavaScript 那段的第一行一模一样；后两行换的是别的值，也一样能打印。最后一行传的是 `vec![1, 2]`：`Vec` 没有 `Display`（打印列表要用 `{:?}`），编译器报 `E0277`，那一行只能注释掉。

记住这条分工：**要拿到一个 `String`，就写 `impl Into<String>`；只是要打印，就写 `impl Display`**。把数字变成文字是“打印”，不是“转换”，所以标准库里没有 `From<i32> for String`，前面 `shout(42)` 才会失败；而 `label("count", 3)` 能成功，是因为 `3` 在这里只被打印。另一头的差别也值得看一眼：JavaScript 的加号把数组变成了 `"1,2"`，不管你是不是想要这个结果；Rust 遇到不会打印的类型，在编译时就拦下来，让你决定用 `{:?}` 还是别的写法。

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

上面这段 Rust 代码做的事：`u16::try_from(70000_i32)` 想把 `i32` 的 70000 变成 `u16`，可 `u16` 最多只能到 65535，所以交回来的是一个 `Err`；`.unwrap_err()` 把 `Err` 里装的原因取出来打印。接着是自己写的 `Hour` 类型（表示一天里的第几个小时，只能是 0 到 23）：`type Error = String;` 这一行是在声明“失败时，`Err` 里装的是一段文字”。`9` 合格，得到 `Ok(Hour(9))`；`24` 不合格，得到一段写着原因的 `Err`。最后一行想用 `u16::from(…)` 直接转换，可 `u16` 没有实现 `From<i32>`，编译器报 `E0277`。自己编译这个代码块时，还会看到一条警告 `field 0 is never read`（字段 0 从来没有被读过）：`Hour` 里的数字在这里只被打印、没被读过，编译器觉得它多余。这条警告不影响运行。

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
        ["localhost", "http"],     // error: invalid digit found in string（文字里有不是数字的字符）
        ["localhost", "70000"],    // error: number too large to fit in target type（数字太大，目标类型装不下）
    ] {
        match config_from(&args) {
            Ok((host, port)) => println!("{host} on port {port}"),
            Err(error) => println!("error: {error}"),
        }
    }
}
```

运行这段程序，三次调用依次打印 `localhost on port 8080`（主机 `localhost`，端口 8080）、`error: invalid digit found in string`（文字里有不是数字的字符）和 `error: number too large to fit in target type`（数字太大，目标类型装不下）。

`config_from` 里一共有四次转换：`&str` 到 `i32`，走的是 `parse()`；`i32` 到 `u16`，走的是 `TryFrom`；`&str` 到 `String`，走的是 `From`；还有——只在出错的时候才发生的——错误到 `Box<dyn Error>`，走的同样是 `From`。正因为有最后这一条，两个 `?` 才不需要 `map_err`：`?` 会把它拿到的错误通过 `From` 转换成函数的错误类型，而 `Box<dyn Error>`（第 9 章）可以从任何错误类型构造出来。`thiserror` 的 `#[from]` 属性（第 9 章）用的是同一套办法：它替你写一个 `impl From<ParseIntError> for ConfigError`（`ConfigError` 就是第 9 章里那个自己定义的错误类型），然后由 `?` 去调用它。`"http"` 在 `parse` 那一步失败，`"70000"` 在 `try_from` 那一步失败，每一次失败都让函数当场停下。

### 把规则写进类型里：不合格的值进不来

`Hour` 检查的是一条范围规则。真实项目里更常见的是“这段文字合格吗”：用户名不能是空的，邮箱里要有 `@`，订单号要有固定的格式。先看 JavaScript 里通常的写法。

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

上面这段 JavaScript 代码做的事：`signUp`（注册）先用 `trim()` 去掉名字两头的空格，再看剩下几个字符（`length`）；一个都不剩，就返回 `null`（这里没有值）。`rename`（改名）也要处理名字，可它忘了检查，只把两头的空格去掉，就拼进了那句话里。于是一个空名字顺顺当当地混了过去：打印出来是 `Ada is now ""`，引号里什么都没有。

问题不在于程序员粗心，而在于规则没有固定的地方：它在每个函数里被重新写一遍，哪个函数忘了写，哪个函数就漏。Rust 的做法是把规则写进一次转换里，以后谁想做出这种值，都得经过这一次转换。

```rust
// Rust —— 规则只写在 TryFrom 里一次；凡是 UserName，一定是检查过的
struct UserName(String);

enum NameError {
    Empty,
    TooLong,
}

impl TryFrom<String> for UserName {
    type Error = NameError;                 // 失败时交回的是这个枚举的一个变体

    fn try_from(raw: String) -> Result<Self, NameError> {
        let name = raw.trim();              // 去掉两头的空格，只是借来看一眼
        if name.is_empty() {
            Err(NameError::Empty)
        } else if name.chars().count() > 20 {
            Err(NameError::TooLong)
        } else {
            Ok(UserName(name.to_string()))  // 复制一份，存进结构体
        }
    }
}

fn main() {
    for raw in ["  Ada  ", "   ", "name that is way, way too long"] {
        match UserName::try_from(raw.to_string()) {
            Ok(name) => println!("ok: {:?}", name.0),
            Err(NameError::Empty) => println!("rejected: the name is empty"),
            Err(NameError::TooLong) => println!("rejected: the name has more than 20 characters"),
        }
    }
}
```

上面这段 Rust 代码做的事：`TryFrom<String> for UserName` 说明“从一个 `String` 做出一个 `UserName`，可能失败”。它拿走整个 `String`（参数是 `raw: String`），先 `trim()` 去掉两头的空格，再按顺序检查两条规则：空的得到 `Err(NameError::Empty)`，超过 20 个字符的得到 `Err(NameError::TooLong)`，合格的才包成 `Ok(UserName(…))`。这一次 `type Error` 是一个枚举，所以 `main` 里可以用 `match` 对每一种失败分别处理。三行输出依次是 `ok: "Ada"`、`rejected: the name is empty`（拒绝了：名字是空的）和 `rejected: the name has more than 20 characters`（拒绝了：名字超过 20 个字符）。

两个细节。第一，`raw.trim()` 只是借来一段文字，它还挂在 `raw` 里面；结构体要自己保管一段文字，所以用 `to_string()` 复制一份。第二，循环拿出来的 `raw` 是 `&str`，而 `try_from` 要拿走一个 `String`，所以调用时写 `raw.to_string()`。

更重要的区别在转换之后。想写出 `rename(user, rawName)` 这样的函数，可以让它的第二个参数就是 `UserName`：调用的人必须先做一次转换，而转换就是检查。只要大家都通过转换来造 `UserName`，不绕过它直接写 `UserName(…)`，忘了检查的代码就写不出来：你手里只有一个 `String`，交不出 `UserName`。这种思路叫**先解析，别校验**（parse, don't validate）：规则写在类型的入口处一次，而不是散落在每个用到它的地方。

***

## 用 `as` 做数值转换

> **📖 名词解释**
> - **截断（truncation）**：把小数部分直接切掉，只留下整数部分，不做四舍五入。
> - **回绕（wrap around）**：一个数超出了类型能装的范围，就从范围的另一头重新数起，就像里程表翻回 0。
> - **位（bit）**：计算机用 0 和 1 记数，其中一个 0 或 1 就叫一位。
> - **位运算符**：直接对这些 0 和 1 做运算的符号，比如 `&` 和 `>>>`。

`From` 只在什么都不会丢失的地方存在，这也是没有 `From<i32> for u16` 的原因。想从一个范围更大的类型换到范围更小的类型，或者从小数换到整数，Rust 提供的是转换运算符 `as`。`as` 转换从不失败，所以它的做法是把值硬改成装得下的样子。

> **💡 生活比喻**
> `as` 像两个从不吭声的工具。管小数的是一把裁纸刀：小数部分直接裁掉，不问你用不用四舍五入。管放不下的整数的是一只里程表：数到最大值以后，翻回去从零再数。它们都不会停下来问你“确定吗”，做完也不告诉你做过。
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

### 放不下的时候：回绕、停在边界上，还是报错

> **📖 名词解释**（这一节的词）
> - **饱和（saturation）**：放不下就停在离它最近的边界上，不再往上数。也叫“夹住”。
> - **`clamp`**：Rust 数字的一个方法，意思是“夹住”。`value.clamp(0, 255)` 把 `value` 限制在 0 到 255 之间：比 0 小就当 0，比 255 大就当 255。
> - **`Uint8Array`**：JavaScript 里一排固定大小的整数格子，每个格子 8 位，只能装 0 到 255 的整数。读写文件、处理图片像素时会用到。

前面说 `as` 会悄悄回绕。JavaScript 平时的数字不会回绕，可它也有“固定大小的整数格子”，把数放进去时同样会回绕。

```js
// JavaScript —— 普通的数字从不回绕；只有存进“固定大小的整数格子”时才会
const wrapped = new Uint8Array(1);          // 一个 8 位、不带正负号的格子：能装 0 到 255
const clamped = new Uint8ClampedArray(1);   // 同样大小的格子，但放不下时停在边界上
for (const value of [300, -5, 45.6, 45]) {
  wrapped[0] = value;
  clamped[0] = value;
  console.log(value, "→", wrapped[0], clamped[0]);
}
```

上面这段 JavaScript 代码做的事：`new Uint8Array(1)` 造出一个只有 1 个格子的数组，每个格子只能装 0 到 255 的整数。`new Uint8ClampedArray(1)` 造出另一种格子，大小一样、规矩不同：放不下时它停在边界上，而不是回绕。`for (const value of …)` 把四个数依次拿出来，每个数都做同样三件事：存进第一个格子，存进第二个格子（存的那一刻转换就发生了），再把原来的数和两个格子里的结果印在同一行。

运行的结果是 `300 → 44 255`、`-5 → 251 0`、`45.6 → 45 46`、`45 → 45 45`。`300` 放进普通格子变成 `44`（300 − 256），放进会夹住的格子停在 `255`；`-5` 变成 `251`，另一种格子停在 `0`。`45.6` 在普通格子里小数部分被直接切掉，得到 `45`；会夹住的那种格子则先取整，得到 `46`。浏览器里存图片像素用的就是 `Uint8ClampedArray`，所以亮度调得再高，也不会从 255 绕回 0。

Rust 这边先看四种容易想错的 `as`，再把同一个整数用三种办法放进 `u8`：

```rust
// Rust —— 同一个数放进 u8：as 回绕，先夹住再转换停在边界上，try_from 报错
fn main() {
    println!("{}", 200_u8 as i8);           // -56 —— 位没变，只是换成带正负号的读法
    println!("{}", 1e10_f64 as i32);        // 2147483647 —— 小数放不进 i32：停在最大值上
    println!("{}", -5.0_f64 as u8);         // 0 —— 比 0 还小：停在最小值上
    println!("{}", 45.6_f64.round() as u8); // 46 —— 想四舍五入：先取整，再转换

    for value in [300_i32, -5, 45] {
        println!("{value} → {} {} {}", value as u8, value.clamp(0, 255), u8::try_from(value).is_ok());
    }
}
```

上面这段 Rust 代码做的事：前四行是四种容易想错的情况。`200_u8 as i8`：`200` 本来是不带正负号的，现在换成带正负号的读法，同样的 8 个位读出来是 `-56`（200 − 256）。`1e10_f64 as i32`：一百亿远远超出 `i32` 的范围，结果停在 `i32` 的最大值 `2147483647` 上；`-5.0_f64 as u8` 停在 `0` 上。也就是说，**小数变成整数时，放不下的数停在边界上，不会回绕**；只有整数变成更小的整数类型时才会回绕。`45.6_f64.round() as u8` 先取整再转换，得到 `46`。

循环里的三行是 `300 → 44 255 false`、`-5 → 251 0 false`、`45 → 45 45 true`。每一行把同一个整数用三种办法放进 `u8`，箭头后面的三个结果依次是：`value as u8` 的结果、先 `clamp(0, 255)` 再 `as u8` 的结果、`u8::try_from(value)` 成功了没有（`is_ok()` 问一句“成功了吗”）。对照 JavaScript：`as` 和 `Uint8Array` 一样回绕；先 `clamp` 再转换，和 `Uint8ClampedArray` 一样停在边界上；`try_from` 则是 JavaScript 没有的第三种办法——不猜，直接告诉你失败。要用哪一种，由这个数的来历决定。最难查的 bug 来自第一种：程序照常运行，只是数不对。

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

### 从文字读回来：给 `UserId` 实现 `FromStr`

`Display` 管的是“`UserId` 怎样写成文字”。反方向——照着一段文字做出一个 `UserId`——归 `FromStr` 管。`"42".parse::<i32>()` 调用的是标准库替 `i32` 写好的实现；你自己的类型，就得自己写一个。先看 JavaScript 里同样的事通常怎么做。

```js
// JavaScript —— 对象和文字互相变，全靠自己拼、自己拆
const id = { value: 7 };
const text = `user-${id.value}`;                 // 对象 → 文字：自己拼
console.log(text);                               // user-7
const back = { value: Number(text.slice(5)) };   // 文字 → 对象：自己拆，5 是 "user-" 的长度
console.log(back.value);                         // 7
console.log(Number("7".slice(5)));               // 0 —— 没有前缀：切完什么都不剩，而 Number("") 是 0
console.log(Number("user-x".slice(5)));          // NaN —— 没有任何东西拦住它
```

上面这段 JavaScript 代码做的事：`{ value: 7 }` 是一个对象，里面只有一项 `value`。模板字符串把它拼成文字 `user-7`，这是“对象变文字”。要变回对象，得自己动手：`text.slice(5)` 的意思是“从第 5 个字符开始，切出后面的部分”，得到 `"7"`；再用 `Number(…)` 把它变成数字，装回一个新对象里。可是“拼的时候加前缀”和“拆的时候去掉前缀”是两条规则，分别写在两个地方，谁也不管谁。没有前缀的 `"7"` 切完什么都不剩，而 `Number("")` 是 `0`；`"user-x"` 切出来的 `x` 变不成数字，得到 `NaN`。两种坏值都没有任何东西拦。

在 Rust 里，两个方向各有一个 trait，规则写在挨着的两个 `impl` 里：

```rust
// Rust —— Display 管“怎样写出去”，FromStr 管“怎样读回来”；写好以后 parse() 就认识 UserId 了
use std::fmt::{self, Display};
use std::str::FromStr;

struct UserId(u32);

impl Display for UserId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "user-{}", self.0)
    }
}

impl FromStr for UserId {
    type Err = String;                               // 注意：这里的关联类型叫 Err，不叫 Error

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text.strip_prefix("user-") {           // 开头是不是 "user-"？是，就交出后面那一段
            Some(digits) => digits
                .parse::<u32>()
                .map(UserId)                         // u32 → UserId：把数字包进去
                .map_err(|error| format!("{text:?} is not a user id: {error}")),
            None => Err(format!("{text:?} does not start with \"user-\"")),
        }
    }
}

fn main() {
    for text in ["user-7", "7", "user-x", "order-7"] {
        match text.parse::<UserId>() {
            Ok(id) => println!("{text:?} → {id}"),
            Err(error) => println!("{text:?} → {error}"),
        }
    }
}
```

```text
"user-7" → user-7
"7" → "7" does not start with "user-"
"user-x" → "user-x" is not a user id: invalid digit found in string
"order-7" → "order-7" does not start with "user-"
```

上面这段 Rust 代码做的事：`impl FromStr for UserId` 里也有一个关联类型，不过它叫 `Err`，不叫 `Error`；方法叫 `from_str`，收一段 `&str`，交回 `Result<Self, Self::Err>`。`text.strip_prefix("user-")` 问一句“`text` 是不是以 `user-` 开头？是的话，把后面那一段交出来”。它的结果是一个 `Option`：是，就是 `Some(后面那段)`；不是，就是 `None`。于是 `match` 的两个分支正好对应两种情况：有前缀的，把后面那段用 `parse::<u32>()` 变成数字，再包成 `UserId`，失败时用 `map_err` 把错误换成一句带着原文的说明；没有前缀的，直接交回一个 `Err`。

写好这个实现以后，`parse()` 就认识 `UserId` 了。`"user-7".parse::<UserId>()` 得到 `Ok(UserId(7))`，再用 `{id}` 打印出来还是 `user-7`：去一趟回来，一个字都没变。另外三段文字各得到一个带原因的 `Err`：少了前缀的 `"7"`、前缀不对的 `"order-7"`，还有前缀对了、后面却不是数字的 `"user-x"`，全都被拒收。JavaScript 里悄悄溜过去的 `"7"`，在这里必须先处理。

自己写 `FromStr` 时留意三点：

- 开头要写 `use std::str::FromStr;`，否则 `impl FromStr for …` 这一行里编译器找不到这个 trait。
- 关联类型叫 `Err`，方法叫 `from_str`；`TryFrom` 那边是 `Error` 和 `try_from`，别抄串了。
- `parse()` 的目标类型照样要告诉编译器：靠 `::<UserId>`，或者靠变量上的类型标注，比如 `let id: UserId = text.parse()?;`。

### 常见错误

这一章的报错多半来自下面两种情况。

**错误一：用 `into()`，却没说要变成什么。**

```rust,ignore
// Rust —— ❌ into() 自己不说目标类型，编译器猜不出来
fn main() {
    let id = 7.into();
    println!("{id}");
}
```

```text
error[E0283]: type annotations needed
 --> src/main.rs:3:9
  |
3 |     let id = 7.into();
  |         ^^     ---- type must be known at this point
  |
  = note: multiple `impl`s satisfying `_: From<i32>` found in the `core` crate:
          - impl From<i32> for Atomic<i32>;
          - impl From<i32> for f128
            where feature(f128) is enabled;
          - impl From<i32> for f64;
          - impl From<i32> for i128;
          - impl From<i32> for i64;
  = note: required for `i32` to implement `Into<_>`
help: consider giving `id` an explicit type
  |
3 |     let id: /* Type */ = 7.into();
  |           ++++++++++++
```

只看两处。第一处在代码下面：`^^` 指着 `id`，`----` 画在 `into` 底下，旁边写着 `type must be known at this point`（到这里必须知道类型）。第二处在最后：`help` 建议你给 `id` 写一个明确的类型，还画出了改法。中间那一串 `impl From<i32> for …` 是编译器在举例：一个 `i32` 能变成 `f64`、`i64` 等好几种类型，每一种都配着一个 `into()`，它不知道你想要哪一种。

为什么错：`into()` 的结果类型就是“要变成的那个类型”，可 `7.into()` 这几个字里没有出现任何目标类型，编译器只好猜，而候选不止一个。怎样改：写明目标类型，或者改用 `from`。

```rust
// Rust —— ✅ 写明目标类型；或者改用 from，类型就写在名字里
struct UserId(u32);

impl From<u32> for UserId {
    fn from(id: u32) -> Self {
        UserId(id)
    }
}

fn main() {
    let id: UserId = 7.into();         // 等号左边写明了：我要的是一个 UserId
    let same = UserId::from(7);        // 用 from 不用标注：UserId 已经写在前面了
    println!("{} {}", id.0, same.0);   // 7 7
}
```

两种写法任选一种：`let id: UserId = …` 让编译器知道 `into()` 该变成什么；`UserId::from(7)` 把类型写在函数名里，读起来更直白。也有不用标注的时候：把结果直接交给一个已经写明类型的地方，比如函数的返回值。本章前面的 `Ok((args[0].into(), port))` 就没有标注，因为那个函数的返回类型已经写明那里要的是一个 `String`。

**错误二：把 `try_from` 的结果直接当成数字用。**

```rust,ignore
// Rust —— ❌ try_from 交回来的是一个 Result 盒子，不能直接当成 u16 用
fn main() {
    let port: u16 = u16::try_from(8080);
    println!("{port}");
}
```

```text
error[E0308]: mismatched types
 --> src/main.rs:3:21
  |
3 |     let port: u16 = u16::try_from(8080);
  |               ---   ^^^^^^^^^^^^^^^^^^^ expected `u16`, found `Result<u16, _>`
  |               |
  |               expected due to this
  |
  = note: expected type `u16`
             found enum `Result<u16, _>`
help: consider using `Result::expect` to unwrap the `Result<u16, _>` value, panicking if the value is a `Result::Err`
  |
3 |     let port: u16 = u16::try_from(8080).expect("REASON");
  |                                        +++++++++++++++++
```

只看中间那半行：`---` 画在等号左边的 `u16` 底下，`^^^^` 画在 `u16::try_from(8080)` 底下，后面那句 `expected … found …` 说的是：左边要一个 `u16`，右边交回来的却是一个 `Result`。因为 `try_from` 可能失败，它交回来的只能是一个盒子，里面可能装着 `u16`，也可能装着失败的原因。盒子和数字是两种类型，不能直接画等号。

编译器最后给的提示是在后面加 `.expect("REASON")`，意思是“硬打开盒子，里面要是 `Err` 就让程序崩溃（panic）”。数字是你自己写死的、确定放得下时，这样写没问题；数字来自别处时，失败的那一半也要处理好：

```rust
// Rust —— ✅ 先打开 Result：数字确定放得下就用 expect，可能放不下就用 match
fn main() {
    let port: u16 = u16::try_from(8080).expect("8080 always fits in a u16");   // 这里是自己写死的数字，确定放得下
    println!("{port}");                                    // 8080
    match u16::try_from(70000_i32) {                       // 数字来自别处：可能放不下，两种情况都处理
        Ok(port) => println!("{port}"),
        Err(error) => println!("error: {error}"),
    }
}
```

`match` 把两种情况分开：`Ok(port)` 里才是一个真正的 `u16`，`Err(error)` 里是失败的原因。所以程序打印 `8080` 和 `error: number too large to fit in target type`。在一个返回 `Result` 的函数里，还可以直接写 `let port = u16::try_from(port)?;`，让 `?` 替你处理失败的那一半。

### 深入一点：什么样的转换才配写成 `From`

这一章反复出现同一句话：“没有 `From<i32> for u16`”“没有 `From<i32> for String`”。标准库到底按什么标准，决定哪些 `From` 存在、哪些不存在？

> **💡 生活比喻**
> 银行有一个窗口，牌子上写着“保证能换”，规矩有四条：一定换得成；一分钱不少；换完还是同样的一笔钱；换多少只有一个答案。把一张 100 元换成两张 50 元，四条全符合。可“把 100 元换成日元”就不行：汇率每天在变，换多少没有一个唯一的答案。所以它不在这个窗口办，得去专门的外汇柜台，按柜台当天的牌子来换。
>
> 对应到程序里：这个窗口是 `From`；四条规矩是标准库对 `From` 实现的约定；“换成日元”是会失败、会丢失或者会改变意思的转换，它们各有各的柜台：`TryFrom`、`as`、`Display`。

标准库文档给 `From` 定的约定正是四条：

- **一定成功。** 可能失败的转换用 `TryFrom`。`70000` 放不进 `u16`，所以没有 `From<i32> for u16`。
- **不丢东西。** 小类型变大类型可以：`u16::from(7_u8)`、`i64::from(7_u32)`。反方向会丢，所以不存在。
- **还是同一个值。** 这一条最容易想错。`-1_i8 as u8` 是 `255`，再转回去还是 `-1`，一位都没丢；可 `-1` 和 `255` 是两个不同的数，所以照样没有 `From<i8> for u8`。反过来，`f32::from(1_i16)` 是有的：`1` 和 `1.0` 是同一个数，只是写法不同。
- **是同一种东西，而且换法唯一。** 数字 `7` 和文字 `"7"` 是两种东西，所以没有 `From<u32> for String`——把值变成文字归 `Display` 管。一个 `char` 本来就是文字，所以有 `String::from('a')`。

自己写 `From` 的时候也照这四条来：把一个 `u32` 包成 `UserId`，值没有变，可以；可“把一个可能为空的字符串变成用户名”会失败，所以前面用的是 `TryFrom`。

还有一条限制来自第 10 章的那条规则：别人的 trait 不能配别人的类型。`From` 是标准库的 trait，所以 `impl From<A> for B` 里，`A` 和 `B` 至少得有一个是你自己定义的类型。`impl From<i32> for UserId` 行，`impl From<i32> for String` 不行，编译器报 `E0117`。换句话说，标准库缺的那个 `From<i32> for String`，你也补不上。

再回头看本章反复用到的那件事：为什么写了 `From`，就自动有 `into()`？标准库里有一段泛型实现（第 10.1 章讲过这个词），原文是 `impl<T, U> Into<U> for T where U: From<T>`，读作“每一种类型 `T`，只要目标类型 `U` 能从它做出来，就自动会做 `into()` 这件事”。它的内容其实只有一行。下面用自己的名字把这段机关重做一遍，你就能亲眼看到它是怎样工作的：

```rust
// Rust —— 用自己的名字把“写了 From 就自动有 Into”的机关重做一遍
struct UserId(u32);

trait IntoUserId {                    // 照着 Into<UserId> 的样子自己写一个 trait
    fn into_user_id(self) -> UserId;
}

impl<T> IntoUserId for T              // 泛型实现：对所有的类型 T 都试一遍
where
    UserId: From<T>,                  // 条件：UserId 能从 T 做出来
{
    fn into_user_id(self) -> UserId {
        UserId::from(self)            // 它只做一件事：转过头去调用 from
    }
}

impl From<u32> for UserId {
    fn from(id: u32) -> Self {
        UserId(id)
    }
}

fn main() {
    let id = 7_u32.into_user_id();    // 我们从没为 u32 单独写过 into_user_id
    println!("{}", id.0);             // 7
}
```

上面这段 Rust 代码做的事：`IntoUserId` 是照着 `Into<UserId>` 自己写的一个 trait，只有一个方法。中间那个 `impl` 是一个泛型实现，`where` 后面是它的条件；方法里只有一句 `UserId::from(self)`，也就是转过头去调用 `from`。我们只为 `u32` 写过 `From`，别的什么都没写，可 `7_u32.into_user_id()` 就能用了：编译器查到 `UserId: From<u32>` 成立，泛型实现里 `T` 是 `u32` 的那一份就归它了。标准库的 `into()` 就是这样来的。

由此有两条约定：

- **实现的时候写 `From`，不写 `Into`。** 写了 `From`，`Into` 是白送的。要是两个都写，编译器会报 `E0119`（`conflicting implementations`，实现冲突），并且直接指出和标准库里那段泛型实现撞车了。
- **参数的约束写 `Into`。** 这一章的 `fn shout(text: impl Into<String>)` 就是这么写的：函数关心的只有一件事——传进来的东西能不能变成 `String`。

最后说说什么时候不该用 `impl Into<…>` 参数。它让函数变成泛型函数，每一种传进来的类型，编译器都要各编译一份（第 10 章讲过）；看签名的人也看不出到底能传哪些类型，得自己去查有哪些 `From` 实现。所以：确实需要收好几种类型时才用它；只收一种的时候，直接写出那种类型更清楚。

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

> 📌 **另请参阅：** [第 9 章 — 错误处理](ch09-error-handling.md) 讲 `?`、`map_err` 和 `Box<dyn Error>`；[第 10.1 章 — 泛型约束](ch10-1-generic-constraints.md) 更深入地讲泛型实现；[第 14 章 — 不安全的 Rust 与 WebAssembly](ch14-unsafe-rust-and-webassembly.md) 讲 `unsafe`：`as` 也能做出原生指针（直接记着内存地址的指针），要顺着它读出指向的值，就得用到 `unsafe`。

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
        "http",     // "http" -> "http" is not a port number: invalid digit found in string（不是端口号：文字里有不是数字的字符）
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
<summary><strong>🏋️ 练习：把亮度限制在 0 到 255 之间</strong>（点击展开）</summary>

**挑战**：把一个 JavaScript 函数改写成 Rust，并用三种办法处理“放不进一个字节”的数。图片的每个像素，红、绿、蓝三种亮度各存在一个 0 到 255 的整数里；调节亮度的时候，结果不能超出这个范围。

```js
// JavaScript —— 超出 0 到 255 的亮度，停在边界上
function toByte(value) {
  return Math.max(0, Math.min(255, value));
}
console.log(toByte(-20), toByte(45), toByte(300));   // 0 45 255
```

上面这段 JavaScript 代码做的事：`Math.min(255, value)` 取 `value` 和 `255` 里较小的那个，`Math.max(0, …)` 再取它和 `0` 里较大的那个。两步下来，比 255 大的变成 255，比 0 小的变成 0，中间的照旧。

1. 写 `fn to_byte(value: i32) -> u8`：先用 `clamp(0, 255)` 把 `value` 夹在范围内，再用 `as u8` 转换。
2. 写 `fn checked_byte(value: i32) -> Result<u8, String>`：用 `u8::try_from(value)` 做带检查的转换，再用 `map_err` 把错误换成一句包含 `value` 的说明文字。
3. 在 `main` 里对 `-20`、`45`、`300` 各调用一次这两个函数并打印；最后再打印 `300_i32 as u8`，看看直接用 `as` 会得到什么。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 夹住以后再转换，或者干脆做一次带检查的转换
fn to_byte(value: i32) -> u8 {
    value.clamp(0, 255) as u8                      // 先夹在 0 到 255 之间，再转换就一定安全
}

fn checked_byte(value: i32) -> Result<u8, String> {
    u8::try_from(value).map_err(|error| format!("{value} does not fit in a byte: {error}"))
}

fn main() {
    for value in [-20, 45, 300] {
        println!("{value} → {} / {:?}", to_byte(value), checked_byte(value));
    }
    println!("300_i32 as u8 = {}", 300_i32 as u8);  // 直接用 as：悄悄回绕
}
```

运行它依次打印四行：

```text
-20 → 0 / Err("-20 does not fit in a byte: number too small to fit in target type")
45 → 45 / Ok(45)
300 → 255 / Err("300 does not fit in a byte: number too large to fit in target type")
300_i32 as u8 = 44
```

同样的 `300`：夹住是 `255`，带检查是 `Err`，直接 `as` 却悄悄变成了 `44`。顺带一提，题目里写的是 `300_i32 as u8` 而不是 `300 as u8`。后一种写法里，编译器会把 `300` 当成一个 `u8` 的字面量，一眼看出它放不进 `u8`，直接报错拒绝，根本到不了回绕那一步。

**关键要点**：把一个可能超出范围的整数变成更小的类型，要么先 `clamp` 再 `as`，要么用 `try_from`；只有确定在范围内的时候，才可以直接写 `as`。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：一个只收正数的玩家编号</strong>（点击展开）</summary>

**挑战**：给 `PlayerId` 配齐三样东西：带检查的转换、打印、从文字读回来。合法的玩家编号是 1 到 9999，写成文字时长这样：`#7`。

1. 定义 `struct PlayerId(u32)`，实现 `TryFrom<u32> for PlayerId`（`type Error = String`）：编号在 1 到 9999 之间才是 `Ok`，否则交回一句说明原因的文字。
2. 实现 `Display`：编号打印成 `#` 加数字，比如 `#7`。
3. 实现 `FromStr`（`type Err = String`）：文字必须以 `#` 开头。把后面的部分用 `parse::<u32>()` 变成数字（用 `map_err` 把错误换成一句带原文的说明），再交给 `PlayerId::try_from` 去检查范围。两步之间用 `?` 连接。
4. 在 `main` 里对 `"#7"`、`"#0"`、`"#10000"`、`"#x"`、`"7"` 调用 `.parse::<PlayerId>()`，成功就打印编号，失败就打印原因。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 一个编号的三道门：TryFrom 查范围，Display 管打印，FromStr 管从文字读回来
use std::fmt::{self, Display};
use std::str::FromStr;

struct PlayerId(u32);

impl TryFrom<u32> for PlayerId {
    type Error = String;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        if value >= 1 && value <= 9999 {
            Ok(PlayerId(value))
        } else {
            Err(format!("{value} is not a player id: it must be from 1 to 9999"))
        }
    }
}

impl Display for PlayerId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{}", self.0)
    }
}

impl FromStr for PlayerId {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text.strip_prefix('#') {
            Some(digits) => {
                // 文字 → u32：失败了就把错误换成一句更好懂的说明
                let number = digits
                    .parse::<u32>()
                    .map_err(|error| format!("{text:?} is not a player id: {error}"))?;
                // u32 → PlayerId：范围检查交给 TryFrom，结果直接交出去
                PlayerId::try_from(number)
            }
            None => Err(format!("{text:?} does not start with #")),
        }
    }
}

fn main() {
    for text in ["#7", "#0", "#10000", "#x", "7"] {
        match text.parse::<PlayerId>() {
            Ok(id) => println!("{text:?} → {id}"),
            Err(error) => println!("{text:?} → {error}"),
        }
    }
}
```

运行它依次打印 `"#7" → #7`、`"#0" → 0 is not a player id: it must be from 1 to 9999`、`"#10000" → 10000 is not a player id: it must be from 1 to 9999`、`"#x" → "#x" is not a player id: invalid digit found in string`、`"7" → "7" does not start with #`。五段文字里只有第一段走通了全程：先由 `FromStr` 认前缀、读数字，再由 `TryFrom` 查范围。

**关键要点**：`FromStr` 负责读懂文字，`TryFrom` 负责检查规则，`Display` 负责写出来。三张清单围着一个类型，进出这个类型的每一扇门都有人把关。

</details>
</details>

***
