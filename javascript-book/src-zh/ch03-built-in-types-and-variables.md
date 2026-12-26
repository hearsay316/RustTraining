## 内置类型和变量

> **你将学到什么：** 用 `let`、`mut` 和 `const` 声明变量，并用遮蔽（shadowing）盖住旧变量；在 `i32`、`u32`、`i64`、`f64` 和 `usize` 之间做选择，处理好溢出和除法；JavaScript 里只有一个 `string`（字符串），Rust 里要学会用 `String`、`&str` 和 `char`；还有，用 `println!`、`{:?}` 和 `dbg!` 打印任何值。
>
> **难度：** 🟢 入门

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **内置类型（built-in types）**：编程语言自带的基本类型，比如数字、真假值、字符串。它们不是你自己定义的，拿来就能用。
> - **类型（type）**：给一个值贴的标签，说明它是哪一种东西——是整数、是小数、是一段文字，还是“真”或“假”。
> - **变量（variable）**：给一个值起的名字。以后写这个名字，就是在用那个值。
> - **声明（declare）**：告诉语言“我要用一个叫某某的变量”，并且给它一个起始的值。
> - **`let`、`mut`、`const`**：Rust 里和变量有关的三个关键字。`let` 用来声明变量；加上 `mut` 表示这个变量可以改；`const` 用来声明常量。
> - **遮蔽（shadowing）**：再用一次同名的 `let`，让一个新变量挡住旧变量。
> - **JavaScript**：一种编程语言，浏览器里的网页和服务器上的 Node.js 都用它。本书拿它来和 Rust 对比。
> - **Rust**：本书要学的语言。它要求每个值都有明确的类型，并且在程序运行之前先检查一遍代码。
> - **编译器（compiler）**：把你写的代码翻译成计算机能执行的指令的程序。
> - **编译期 / 运行时**：编译期像做饭前看菜谱——程序还没跑，编译器在检查；运行时像真正开火炒菜——程序正在跑。
> - **整数 / 小数**：`3`、`-7` 这样不带小数点的数叫整数；`1.5`、`0.08` 这样带小数点的叫小数，也叫浮点数（float）。
> - **布尔值（boolean）**：只有 `true`（真）和 `false`（假）两种值的类型。
> - **字符串（string）**：一串文字，写在引号里，比如 `"héllo"`。
> - **`i32`、`u32`、`i64`、`f64`、`usize`**：Rust 的几种数字类型，本章会逐个讲。
> - **溢出（overflow）**：一个数超出了它的类型能装下的范围，就像杯子已经满了还往里倒水。
> - **`String`、`&str`、`char`**：Rust 里和文字有关的三种类型。
> - **`println!`、`{:?}`、`dbg!`**：Rust 里用来打印值的三样工具。

JavaScript 是**动态类型**的：一个变量可以先放数字、再放一段文字，语言不拦着。Rust 则要求每个值都有一个精确的类型——不过大部分类型它会替你推断出来，不用你一个一个写。这一章讲的是你每天都会用到的数字、布尔值和字符串，在 Rust 里各自长什么样。

先打个比方。

> **💡 生活比喻**
> JavaScript 的变量像一格什么都能放的抽屉：今天放数字，明天放一段文字，随意。Rust 的变量像贴了标签的收纳盒，标签上写着“只放整数”。你要往里放一段文字，编译器在程序运行之前就拦住你。
>
> 对应到程序里：标签就是类型；抽屉和收纳盒是变量；拦住你的那个人是编译器。

## 变量

> **📖 名词解释**
> - **赋值（assign）**：把一个值存进一个变量。
> - **可变 / 不可变（mutable / immutable）**：变量里的值能不能改。能改叫可变，不能改叫不可变。
> - **数组（array）**：把几个值按顺序排成一列，比如购物车里的几件商品。
> - **方法（method）**：挂在某个值上面、用点号调用的函数，比如 `cart.push("milk")`。
> - **块（block）和作用域（scope）**：一对花括号 `{}` 包起来的代码叫一个块。变量只在它所在的块里有效，这叫作用域。
> - **提升（hoisting）**：JavaScript 的一种规则：用 `var` 声明的变量，在代码还没写到声明那一行时就已经存在了。

### 默认不可变

在 JavaScript 里，`const` 和 `let` 的区别在于：这个变量能不能再被赋一次值。Rust 里只有 `let`；变量默认不能变，除非你加上 `mut`——它是 *mutable*（可变）的缩写。

```js
// JavaScript —— const 不许重新赋值，let 可以
const taxRate = 0.08;
let total = 100;
total += 50;                    // 没问题：`total` 是用 let 声明的
// taxRate = 0.1;               // ❌ TypeError: Assignment to constant variable（不能给常量重新赋值）
const cart = ["apple"];         // const 保护的是变量本身，不是数组
cart.push("milk");              // 所以改数组是允许的
console.log(total, taxRate, cart);   // 150 0.08 [ 'apple', 'milk' ]
```

上面这段 JavaScript 代码做的事：先用 `const` 声明了一个叫 `taxRate`（税率）的变量，值是 `0.08`；再用 `let` 声明了 `total`（合计），值是 `100`。`total += 50;` 的意思是“把 `total` 加上 50，再存回 `total`”，所以它变成了 150。接着用 `const` 声明了一个数组 `cart`（购物车），里面一开始只有 `"apple"`；`cart.push("milk")` 往数组末尾加了一项 `"milk"`。最后一行 `console.log(...)` 把三样东西打印到控制台，中间用空格隔开。注意两处对比：想给 `taxRate` 换个值，程序会报错 `TypeError`（类型错误）；往 `cart` 里加东西却可以——因为 `const` 锁住的只是“`cart` 指向哪个数组”，不是数组里面的内容。

```rust
// Rust —— 变量默认不能变，除非声明时加了 mut
fn main() {
    let tax_rate = 0.08;
    let mut total = 100;
    total += 50;                // 没问题：`total` 是可变的
    // tax_rate = 0.1;          // ❌ error[E0384]: cannot assign twice to immutable variable `tax_rate`（不能给不可变变量赋值两次）
    let cart = vec!["apple"];   // Vec 是 Rust 里可以增减的列表（第 5 章讲）
    // cart.push("milk");       // ❌ error[E0596]: cannot borrow `cart` as mutable, as it is not declared as mutable（`cart` 没有声明成可变的，不能借出去改）
    println!("{} {} {}", total, tax_rate, cart.len());   // 150 0.08 1
}
```

上面这段 Rust 代码做的事和前面那段几乎一样，但有三处不同：`let mut total = 100` 多了一个 `mut`，所以 `total += 50` 才被允许；`tax_rate` 没有加 `mut`，给它重新赋值就编译不过，错误码是 `E0384`；最严格的是 `cart`：在 JavaScript 里，`const` 声明的数组照样能 `push`，在 Rust 里，不带 `mut` 的变量连 `push` 都不行，错误码是 `E0596`。`cart.len()` 是数组的长度，所以最后一行打印的是 `1`。

> **💡 生活比喻**
> JavaScript 的 `const` 像一张写死了的地址条：条子上的地址不能改，但你照着地址找过去，还是可以改动那里的东西。Rust 里不带 `mut` 的变量像贴了封条的箱子：封条没揭掉，谁都不能动里面的东西。
>
> 对应到程序里：地址条是变量 `cart`，它记着数组在哪里；`push` 改的是数组本身，所以 JavaScript 允许；Rust 里不带 `mut` 的 `cart` 连 `push` 都不行，而“揭封条”就是在 `let` 后面加上 `mut`。

JavaScript 的 `const` 数组仍然可以改，因为 `const` 只是拦住你“让这个变量改指向另一个值”；Rust 里不带 `mut` 的变量是不能改的，连通过方法改也不行（少数例外是一些特殊的类型，第 7.1 章会讲）。Rust 也没有 `var`，也没有**提升**——在 JavaScript 里，`var` 声明的变量在声明那一行之前就已经存在了；在 Rust 里，变量从它那行 `let` 开始才存在，早一行用它就会报 ``error[E0425]: cannot find value `name` in this scope``（在这个作用域里找不到 `name` 这个值）。和 JavaScript 一样，变量只在包着它的那个块里有效。

### 遮蔽：同名的新变量

JavaScript 不允许在同一个块里用 `let` 把同一个名字声明两次，所以你只能把转换后的值存回原来的变量。Rust 允许再写一个 `let`：从那一行起，这个名字指的就是新的变量。这叫**遮蔽**（shadowing），而且新变量的类型可以和旧的不一样。

> **💡 生活比喻**
> 想象一摞同名的文件夹。新的一份放在最上面：以后你按名字去找，拿到的总是最上面那份。旧的那份并没有被扔掉，只是被挡住了。
>
> 对应到程序里：文件夹是变量；“放在最上面”就是再写一个同名的 `let`；被挡住的旧变量还在，只是这个名字已经指向新变量了。

```rust
// Rust —— 再写一个同名的 let，就把旧变量遮住了
const TAX_RATE: f64 = 0.08;                    // const 是编译时就算好的常量；必须写出类型

fn main() {
    let price = "9.99";                        // price 现在是 &str（借来的文字）
    let price: f64 = price.parse().unwrap();   // 一个新的 `price`，现在是 f64
    let price = price * (1.0 + TAX_RATE);      // 再遮蔽一次：仍然是 f64
    println!("{price:.2}");                    // 10.79
}
```

上面这段 Rust 代码做的事：一开始的 `price` 是一段文字 `"9.99"`（有引号，所以它是文字，不是数字）。`price.parse()` 把这段文字“解析”成数字，于是第二个 `price` 是一个小数。第三个 `price` 是含税价。同一个名字，三次 `let`，每一行都是一个崭新的变量。

`parse` 能解析出很多种数字类型，所以你必须写明 `: f64`；不写的话编译器会停下来，报 `error[E0284]: type annotations needed`（需要类型标注）。`.unwrap()` 把数字从解析结果里取出来；如果那段文字根本不是数字，程序就直接停下（第 9 章会讲更稳妥的写法）。

程序的第一行声明的是一个 `const`（常量）。它不是“不能变的变量”——那只是普通的 `let`。`const` 给一个**编译时就已经算好**的值起名字，所以它必须写出类型，名字按惯例写成大写字母加下划线（`UPPER_SNAKE_CASE`），而且它的值不能是程序运行以后才算得出来的东西，比如某个函数运行的结果。举个例子：数组的长度就必须是一个 `const` 或者直接写数字，不能是一个 `let` 变量。

遮蔽还有两个常见用法，下面各看一个例子。先看 JavaScript 里同一个名字出现在不同块里的写法。

```js
// JavaScript —— 里层的块里可以再声明一个同名的变量；出了块，它就消失
let score = 95;
{
  let score = "ninety-five";   // 只在这个块里，score 是一段文字
  console.log(score);          // ninety-five
}
console.log(score);            // 95 —— 出了块，又是外面那个整数

let total = 95;                // 同一个变量，只想换个值：直接赋值
total = total + 5;
console.log(total);            // 100
```

上面这段 JavaScript 代码做的事：第一个例子里，里层的花括号中又声明了一个 `score`，它的值是一段文字 `"ninety-five"`。在块里打印，拿到的是这个新变量；块结束以后再打印，拿到的又是外面那个整数 `95`。第二个例子里没有新的变量，只是想让 `total` 从 95 变成 100：直接给同一个变量赋值就行。

```rust
// Rust —— 遮蔽跟着块走；同一个变量想换值要用 mut，想换类型只能遮蔽
fn main() {
    let score = 95;
    {
        let score = "ninety-five";     // 这个块里，新变量遮住了外面的 score
        println!("{score}");           // ninety-five
    }
    println!("{score}");               // 95 —— 块结束，遮蔽也结束

    let mut total = 95;                // 同一个变量，只换值：用 mut，直接赋值
    total = total + 5;
    // total = "100";                  // ❌ error[E0308]: mismatched types（可变不等于能换类型）
    println!("{total}");               // 100

    let mut draft = String::from("hello");   // 先是可变的，所以能往上写
    draft.push_str(", world");
    let draft = draft;                 // 遮蔽成一个不可变的新变量：从这一行起，谁都不能再改它
    // draft.push_str("!");            // ❌ error[E0596]: cannot borrow `draft` as mutable, as it is not declared as mutable
    println!("{draft}");               // hello, world
}
```

上面这段 Rust 代码做的事：第一个例子和 JavaScript 一模一样。里层块里的新 `score` 把外面那个 `score` 挡住了，所以块里打印的是 `ninety-five`；块一结束，新变量就消失了，再打印又是 `95`。第二个例子里，`total` 想在同一个变量上换值，所以要加 `mut`；可是被注释掉的那一行想把它换成文字，这是 `mut` 也办不到的：**可变说的是“值能换”，不是“类型能换”**。想换类型，只能再写一个 `let`。第三个例子是 Rust 里很常见的写法：`draft` 一开始是可变的，所以能用 `push_str` 往上写字；写完以后用 `let draft = draft;` 把它遮蔽成一个不可变的新变量。从这一行起，谁都不能再改它，相当于给写好的草稿上了锁。

所以记住两条。只是想让一个变量换个值，用 `mut` 加赋值；想换类型，或者想把改好的东西“锁”成不可变，用遮蔽。遮蔽出来的新变量只在自己所在的块里有效：块一结束，这个名字就又指回原来那个变量。

***

## 基本类型

JavaScript 有七种**基本类型**（primitive types）：`number`（数字）、`bigint`（超大整数）、`boolean`（布尔值）、`string`（字符串）、`symbol`（符号）、`undefined`（“没定义”）和 `null`（“这里是空的”）。Rust 没有 `undefined`、`null` 和 `symbol`，它把 `number` 拆成了很多种整数类型和小数类型，还有一种单独表示“一个字符”的类型。

> **📖 名词解释**
> - **基本类型（primitive types）**：语言里最基础的值，不是由别的值组合而成的。
> - **`number` / `bigint` / `boolean` / `symbol`**：JavaScript 的几种基本类型。`number` 既能装整数也能装小数；`bigint` 用来装特别大的整数；`boolean` 只有 `true` 和 `false` 两个值；`symbol` 用来做独一无二的标签。
> - **`undefined` / `null`**：JavaScript 里表示“这里没有值”的两种写法。
> - **位（bit）**：计算机存放数字的最小格子，只能是 0 或 1。32 位就是 32 个这样的格子。
> - **有符号 / 无符号（signed / unsigned）**：有符号的整数可以是负数；无符号的整数永远不是负数，所以同样的位数能装下更大的正数。
> - **精度（precision）**：一个数能保留多少位有效数字。

| JavaScript | Rust | 它是什么，什么时候用 |
|---|---|---|
| `number`（整数） | `i32` | 默认的整数类型。范围是 -2147483648 到 2147483647。普通的整数都用它。 |
| `number`（整数） | `i64` | 更宽的整数，最大约 9.2 × 10^18。时间戳和特别大的 id 用它。 |
| `number`（整数） | `u32` | 无符号（永远不是负数），最大 4294967295。用于不可能为负的值，比如用户的 id。 |
| `number`（整数） | `usize` | 无符号，宽度和一个内存地址一样。`len()` 返回的就是它，下标也用它。 |
| `number`（小数） | `f64` | 和 JavaScript 的 `number` 是同一种 IEEE 754 双精度数（一种全世界通用的存小数的标准）。小数都用它。 |
| `number`（小数） | `f32` | 更小的小数类型，有效位数更少。只有在某种文件格式或某个库要求时才用。 |
| `bigint` | `i128`、`u128` | 128 位的整数：`u128` 最大约 3.4 × 10^38。`bigint` 则没有上限。 |
| `boolean` | `bool` | `true` 或 `false`。别的任何东西都不算 `bool`。 |
| 只有一个字母的 `string` | `char` | 一个 Unicode 标量值，用单引号写：`'A'`、`'é'`、`'😀'`。 |
| `string` | `String`、`&str` | 两种类型，本章下一部分讲。 |

名字里的字母说明它是有符号（`i`）还是无符号（`u`），数字说明这个值占多少位。这个家族里剩下的成员是 `i8`、`i16`、`u8`、`u16`、`u64` 和 `isize`；只有当某种文件格式或某个库恰好要求这个大小时，才用它们。`bool` 恰好只有 `true` 和 `false` 两个值，而且 Rust 里没有**真值性**（truthiness）——也就是 JavaScript 那套“`0`、空字符串、`null` 这类值算假，其余的值都算真”的规则。所以 `if count` 是编译不过的，你得写 `if count != 0`，意思是“count 不等于 0”；或者写 `if !items.is_empty()`，意思是“items 不是空的”（`!` 读作“非”）。第 4 章会细讲这一点。

### 整数溢出

在 JavaScript 里，整数不会“溢出”：超过 `Number.MAX_SAFE_INTEGER`（9007199254740991，JavaScript 能安全表示的最大整数）以后，`number` 只会悄悄地丢失精度——`2 ** 53 + 1 === 2 ** 53` 的结果是 `true`，因为这两个数已经没法区分了。Rust 的整数有固定的大小，所以它有一个最大值，而且 Rust 会让你看见这件事。

> **📖 名词解释**
> - **回绕（wrap around）**：溢出以后，数字从范围的另一头重新开始，就像里程表翻回 0。
> - **构建（build）**：把代码翻译成能运行的程序的过程。用 `cargo run` 或 `cargo build` 做出来的是**调试构建（debug build）**，平时开发用它，程序运行时会多做检查，比如发现整数溢出就让程序停下来；用 `cargo run --release` 做出来的是**发布构建（release build）**，准备发布时用它，跑得更快，但不带这些额外的检查。
> - **panic**：Rust 对“程序崩溃”的叫法：程序打印一条消息，然后退出。
> - **`Option` / `None`**：一个“盒子里可能有、也可能没有”的类型。有东西时是 `Some(值)`，没有时是 `None`。Rust 用它代替 `null` 和 `undefined`。

> **💡 生活比喻**
> 老式汽车的里程表只有那么几位数字，跑到头以后，下一次就翻回 0，从头再来。一个只有几格的计数器，装满了再往上加，就会“翻回去”。Rust 的整数也是这样有固定格数的计数器。
>
> 对应到程序里：里程表的位数就是类型的位数（`u32` 是 32 位）；“翻回去”叫回绕（wrap around），在发布构建里发生；调试构建里，程序跑的时候还有一个人盯着计数器，一超过上限就喊停，那个人是编译器自动加进程序里的溢出检查，它一发现问题就让程序 panic。

```rust
// Rust —— 把标了 ❌ 的那一行取消注释，然后运行程序
fn main() {
    let max = i32::MAX;                        // 2147483647，i32 能装的最大值
    println!("{:?}", max.checked_add(1));      // None —— 结果装不下，所以溢出变成了一个值
    let mut population = 1_000_000_000_u32;    // 十亿
    for _ in 0..10 {                           // 重复十次；`_` 表示用不到这个计数器（循环：第 4 章讲）
        // population = population + population;   // ❌ 调试构建会在第三次翻倍时 panic
    }
    println!("{population}");                  // 现在还是 1000000000；取消注释以后，`mut` 的警告就消失了
}
```

上面这段 Rust 代码做的事：`i32::MAX` 是 `i32` 能装的最大值，也就是 2147483647。`max.checked_add(1)` 是“带检查的加法”：结果装得下就给出数字，装不下就给出 `None`。`None` 是 `Option` 的“空”值，而 `Option` 是 Rust 用来代替 `null` 和 `undefined` 的类型（第 6 章讲）。接着把 `population`（人口）设成十亿；下面的循环本来要把它翻倍十次，但翻倍的那一行被注释掉了，所以现在只打印 `1000000000`。

每种整数类型都有 `wrapping_add`（故意回绕）和 `saturating_add`（到最大值就停住），所以溢出永远可以变成一个你能处理的值。普通的 `+` 在两种构建里的表现不一样。在 **调试构建**（`cargo run`、`cargo build`）里，程序会停下来，发生一次 **panic**——这是 Rust 对“程序崩溃”的叫法：打印一条消息，然后退出。这里的消息是 `attempt to add with overflow`（加法溢出）。在 **发布构建**（`cargo run --release`）里，值会悄悄地回绕到范围的另一头，程序打印 `1797783552`。人口是在循环里一点一点翻倍的，所以编译器事先看不出来；但如果编译器**能**直接看出溢出，它就拒绝编译：`let next = i32::MAX + 1;` 在你运行 `cargo build` 或 `cargo run` 时会报 `error: this arithmetic operation will overflow`（这个算术运算会溢出）；只运行 `cargo check` 不会有提示。

上面那段代码只试了 `checked_add`：带检查，装不下就给出 `None`。加上前面说的 `wrapping_add` 和 `saturating_add`（`saturating` 是“吸满了”的意思，所以叫饱和），处理溢出的办法一共三种，各是一个方法，态度不一样。JavaScript 的 `number` 没有固定大小，不会溢出，所以没有这三种方法。想要同样的效果，只能自己动手。

```js
// JavaScript —— number 没有固定大小，不会溢出；想“回绕”或“到顶就停住”，得自己动手
let listeners = 2_000_000_000;
listeners += 500_000_000;
console.log(listeners);                        // 2500000000 —— number 装得下：什么都没发生
console.log(listeners | 0);                    // -1794967296 —— 位运算只按 32 位有符号整数来算：回绕了
console.log(Math.min(2147483647, listeners));  // 2147483647 —— 想“到顶就停住”：自己写
console.log(Number.isSafeInteger(listeners));  // true —— number 的“检查”只问会不会丢精度
```

上面这段 JavaScript 代码做的事：`listeners`（听众数）一开始是 20 亿，加上 5 亿，得到 25 亿。对 `number` 来说，这只是换一个更大的数存进去：第一行照常打印 `2500000000`，最后一行的 `Number.isSafeInteger`（问的是“这是个不会丢精度的整数吗”）也给出 `true`。中间两行是在 JavaScript 里手工模仿 Rust 的两种效果。`listeners | 0` 里的 `| 0` 是一种位运算，它逼着 JavaScript 把这个数当成 32 位的有符号整数来算，结果翻到了负数那一头。`Math.min(2147483647, listeners)` 则是自己动手，让结果最多只到 2147483647。

```rust
// Rust —— 同一个加法，三种处理溢出的办法
fn main() {
    let listeners = 2_000_000_000_i32;                      // 20 亿：离 i32 的上限 2147483647 不远了
    println!("{:?}", listeners.checked_add(10));            // Some(2000000010) —— 带检查：装得下，给出结果
    println!("{:?}", listeners.checked_add(500_000_000));   // None —— 带检查：装不下，给出 None
    println!("{}", listeners.saturating_add(500_000_000));  // 2147483647 —— 饱和：停在最大值
    println!("{}", listeners.wrapping_add(500_000_000));    // -1794967296 —— 回绕：从范围的另一头重新开始
}
```

上面这段 Rust 代码做的事：`listeners` 是一个 `i32`，值是 20 亿。加 10 还装得下，所以 `checked_add(10)` 给出 `Some(2000000010)`。加 5 亿就装不下了，三种办法给出三种结果：`checked_add` 给出 `None`，把“接下来怎么办”留给你；`saturating_add` 停在最大值 `2147483647`；`wrapping_add` 翻到负数那一头，得到 `-1794967296`，正好是 JavaScript 那一行 `| 0` 算出来的数。减法和乘法也有同样的一组方法，比如 `checked_sub`、`saturating_mul`、`wrapping_sub`，只是把名字里的运算换掉了。

该选哪一种？平时就用普通的 `+`：调试构建里一溢出，程序当场 panic，你马上就能发现。只有在你确实想要那种效果时才换。音量、亮度这类有上限的值，用 `saturating_…`；校验和这类本来就按固定位数循环的数，用 `wrapping_…`。想自己决定装不下时怎么办，就用 `checked_…`，它给出的 `None` 等着你处理（第 6 章讲）。

### 整数除法和小数

JavaScript 只有一种 `number`，整数和小数都装在里面，所以 `/` 永远是小数除法（`7 / 2` 是 `3.5`）。Rust 的整数和小数是不同的类型，所以 `7 / 2` 的结果取决于这两个值是什么类型，而且这两种类型不会自己混在一起。`f64` 和 JavaScript 的 `number` 是同一种 IEEE 754 双精度数。

```rust
// Rust —— 整数和小数是不同的类型
fn main() {
    println!("{}", 7 / 2);               // 3 —— 整数除法会把小数部分直接砍掉
    println!("{}", 7.0 / 2.0);           // 3.5 —— 两个值都是小数
    // println!("{}", 1 + 1.5);          // ❌ error[E0277]: cannot add a float to an integer（小数不能加到整数上）
    println!("{}", 0.1 + 0.2);           // 0.30000000000000004 —— f64 和 number 是同一种 IEEE 754 双精度数
    println!("{}", 0.1 + 0.2 == 0.3);    // false
    let root = (-1.0_f64).sqrt();        // 负数的平方根是 NaN……
    println!("{} {}", root.is_nan(), root == root);   // true false —— ……而 NaN 连它自己都不等于
}
```

上面这段 Rust 代码做的事：两个整数相除，`7 / 2` 得到 `3`，小数部分直接没了；两个小数相除，`7.0 / 2.0` 才得到 `3.5`。整数 `1` 加小数 `1.5` 是编译不过的。`0.1 + 0.2` 并不正好等于 `0.3`——计算机存小数存的是近似值，这一点 JavaScript 也一模一样。最后两行：给负数开平方，得到的不是数，而是 `NaN`（Not a Number，“不是数”）。Rust 里 `NaN` 只出现在小数里，整数类型装不下它；它还有个怪脾气，连它自己都不等于（`root == root` 是 `false`）。

想把两种类型混在一起算，要先转换：`3 as f64 / 2.0` 的结果是 `1.5`。`as` 转换时会朝零的方向截断，所以 `7.9 as i32` 是 `7`。小数除以零得到的是无穷大，和 JavaScript 一样（`10.0 / 0.0` 是 `inf`）；但整数除以零不行：程序运行到那里会 panic，消息是 `attempt to divide by zero`（除以零）。第 11 章会专门讲类型转换。

来看一个更接近真实项目的例子：算平均分。

```js
// JavaScript —— 只有一种 number：整数除以整数，照样得到小数
const total = 250;
const count = 3;
console.log(total / count);                 // 83.33333333333333
console.log((total / count).toFixed(2));    // 83.33 —— 保留两位小数；toFixed 给出的是一个字符串
console.log(total % count);                 // 1 —— % 是取余数：250 除以 3 余 1
console.log(-7 / 2, -7 % 2, Math.trunc(-7 / 2));   // -3.5 -1 -3 —— 除法照常得到小数；想扔掉小数部分，得自己调用 Math.trunc
```

上面这段 JavaScript 代码做的事：`total`（总分）是 250，`count`（人数）是 3。`total / count` 是除法，JavaScript 不分整数和小数，所以直接算出 `83.33333333333333`。`toFixed(2)` 把它按两位小数写成文字 `83.33`。`%` 是取余数：250 除以 3，商 83 余 1，所以 `total % count` 是 `1`。最后一行是负数的情况：`-7 / 2` 照常得到 `-3.5`；`-7 % 2` 是 `-1`，余数的符号跟着被除数走；`Math.trunc(-7 / 2)` 把小数部分扔掉，得到 `-3`。

```rust
// Rust —— 整数相除得到整数；想要小数，先把两边换成 f64
fn main() {
    let total = 250;
    let count = 3;
    println!("{}", total / count);                    // 83 —— 两边都是整数：小数部分直接没了
    println!("{}", total as f64 / count as f64);      // 83.33333333333333 —— 先换成小数再除
    println!("{:.2}", total as f64 / count as f64);   // 83.33 —— 打印时保留两位小数
    println!("{}", total % count);                    // 1 —— % 是取余数：250 除以 3 余 1
    println!("{} {}", -7 / 2, -7 % 2);                // -3 -1 —— 朝零的方向截断；余数的符号跟着被除数
}
```

上面这段 Rust 代码做的事：同样的两个整数相除，`total / count` 得到的却是 `83`。两边都是 `i32`，结果也只能是 `i32`，小数部分被直接砍掉——平均分就这样悄悄地算错了。想让结果是 `f64`，得先换类型：`total as f64` 的意思是“把 `total` 这个整数值当成小数来用”，两边都换成小数，整条算式才按小数来算。`%` 也是取余数，结果和 JavaScript 一样：正数是 `1`，负数是 `-1`。`-7 / 2` 得到 `-3`，正好等于 JavaScript 的 `Math.trunc(-7 / 2)`：整数除法是朝着零的方向把小数部分砍掉，不是四舍五入。

`as` 是 Rust 里转换数字类型的运算符，前面见过的 `3 as f64` 也是它（第 11 章细讲）。`i32` 换成 `f64` 不会丢东西；小数换成整数则会截断，前面说过 `7.9 as i32` 是 `7`。从 JavaScript 搬代码过来时要特别留意：凡是“整数除以整数，却想要小数”的地方——平均分、单价、百分比——都得先换成小数再除。

### 类型推断

> **📖 名词解释**
> - **类型推断（type inference）**：编译器看你给出的值，替你定下变量的类型。
> - **TypeScript**：给 JavaScript 加上类型标注的一种写法，会在程序运行之前多一步检查。
> - **参数（parameter）**：函数接收的输入。
> - **字面量（literal）**：直接写在代码里的值，比如 `5`、`9.99`、`"héllo"`。

**类型推断**是指：编译器看你赋的是什么值，就替你定下类型。TypeScript 会这样做，Rust 也会：`let count = 5` 在 TypeScript 里被推断成 `number`，在 Rust 里是 `i32`。在这两种语言里，函数的参数没有初始值可供推断，所以它的类型要你自己写。

```ts
// TypeScript —— 从初始值推断类型
let count = 5;         // number
function double(n) {   // ❌ error TS7006 (strict): Parameter 'n' implicitly has an 'any' type（开启 strict 检查时：参数 n 没有写类型，被悄悄当成了“任意类型”）
  return n * 2;
}
```

上面这段 TypeScript 代码做的事：`let count = 5;` 没有写类型，但 TypeScript 看到初始值 `5` 是个数字，就推断出 `count` 的类型是 `number`。接着定义了一个函数 `double`，它有一个参数 `n`，函数体是 `return n * 2;`，意思是“返回 n 的两倍”。参数 `n` 没有初始值，TypeScript 猜不出它的类型，于是报错 `TS7006`：这条错误只在 `strict`（严格）检查打开时出现。

```rust
// Rust —— 从初始值推断类型
fn double(n: i32) -> i32 {        // 参数和返回类型永远要写出来
    n * 2
}

fn main() {
    let count = 5;                // i32 —— 整数字面量默认的类型
    let price = 9.99;             // f64 —— 小数字面量默认的类型（写 2.5_f32 可以指定别的类型）
    println!("{} {}", double(count), price);   // 10 9.99
}
```

上面这段 Rust 代码做的事：和 TypeScript 一样，`let count = 5;` 不用写类型，编译器看到 `5` 是整数，就定为 `i32`；看到 `9.99` 是小数，就定为 `f64`。但函数 `double` 的参数写成了 `n: i32`（冒号后面是类型），返回类型也要写在 `->` 后面：这个函数收到一个整数，返回一个整数。最后一行打印 `10 9.99`。

结构体（struct，Rust 里把几个值打包在一起的东西，第 5 章讲）的每个字段（field，结构体里按名字分开的一格）也要写类型，就像 TypeScript 的接口（`interface`）里每个属性都要写类型一样。一个变量从生到死类型都不变：`let mut count = 5;` 之后再写 `count = "five";`，就是 `error[E0308]: mismatched types`（类型不匹配）——普通 JavaScript 允许这样改，TypeScript 也会报错。另外，一个会返回值的 Rust 函数必须把这件事说出来：`fn double(n: i32)` 不带 `-> i32` 是编译不过的。

***

## 字符串类型：`String` 和 `&str`

JavaScript 的字符串是一串 16 位的**码元**（code unit）。排在 Unicode 前 65536 个码点之后的字符——大多数 emoji 都在其中——要占两个码元，这叫*代理对*（surrogate pair）。所以 `length` 和 `[i]` 数的是码元，不是字符。Rust 的 `String` 是一块可以增长的 UTF-8 **字节**缓冲区，一个字符在里面占 1 到 4 个字节：`len()` 数的是字节，`chars()` 是一个一个字符地走。

> **📖 名词解释**
> - **Unicode**：一份覆盖世界上所有文字的字符总表。
> - **码点（code point）**：Unicode 给每个字符编的号码，可以想成字符的“身份证号”。
> - **码元（code unit）**：字符串里固定大小的小格子。JavaScript 的每个格子是 16 位。
> - **代理对（surrogate pair）**：一个字符太大，一个格子装不下，就用两个格子合起来装。
> - **字节（byte）**：8 个位组成的一小格，是计算机存放文字的基本单位。
> - **UTF-8**：一种把字符存成字节的通用办法。英文字母占 1 个字节，`é` 占 2 个，大多数 emoji 占 4 个。

> **💡 生活比喻**
> 把字符串想成一条用积木拼成的带子，每块积木是一个字符，长短不一：`h` 是一块短积木，`é` 长一些，emoji 最长。想知道“第几块积木是什么”，不能像数等长的瓷砖那样直接算出位置，只能从头一块一块数过去。
>
> 对应到程序里：积木是字符，积木的长度是它占的字节数；“从头数过去”就是 `chars().nth(n)` 做的事。这也是 Rust 的字符串不能像数组那样用 `[i]` 直接取第 `i` 个字符的原因。

```js
// JavaScript —— 字符串是一串 UTF-16 码元
const greeting = "héllo";
console.log(greeting.length);               // 5
console.log("😀".length);                   // 2 —— 一个 emoji，两个码元
console.log(JSON.stringify("😀"[0]));       // "\ud83d" —— emoji 的一半
// greeting[0] = "H";                       // ❌ TypeError in strict mode: Cannot assign to read only property '0'（严格模式下：字符串的第 0 位是只读的，不能改）
```

上面这段 JavaScript 代码做的事：`"héllo"` 是一个字符串，里面的 `é` 是一个带重音的字母。`greeting.length` 是字符串的长度，打印出来是 5，正好是五个字母。但 `"😀".length` 是 2：一个 emoji 占了两个码元。`"😀"[0]` 取出字符串的第 0 个码元，`JSON.stringify` 把它变成一段带引号的文字，写出来是 `"\ud83d"`——`\ud83d` 是这半个字符的编号，它只是 emoji 的一半，单独拿出来什么都不是。最后一行被注释掉了：想用 `greeting[0] = "H"` 把第一个字母改成大写，在严格模式（一套更严格的规则）下会报 `TypeError`，因为 JavaScript 的字符串是不能改的——不能单独改其中一个字母，只能造一个新的字符串。

```rust
// Rust —— String 是 UTF-8：len() 数字节，chars() 一个一个字符地走
fn main() {
    let greeting = String::from("héllo");
    println!("{}", greeting.len());               // 6 —— é 在 UTF-8 里占两个字节
    println!("{}", greeting.chars().count());     // 5 —— 字符的个数
    println!("{:?}", greeting.chars().nth(1));    // Some('é') —— nth 返回的是一个 Option
    let emoji: char = '😀';                       // 一个 char 是一个 Unicode 标量值
    println!("{}", emoji.len_utf8());             // 4 —— 它在字符串里占的字节数
    // let first = greeting[0];                   // ❌ error[E0277]: the type `str` cannot be indexed by `{integer}`（字符串不能用整数下标）
}
```

上面这段 Rust 代码做的事：`String::from("héllo")` 用一段文字造出一个 `String`。`greeting.len()` 打印 6，因为 `h`、`l`、`l`、`o` 各占 1 个字节，`é` 占 2 个；`chars().count()` 数的是字符，打印 5。`chars().nth(1)` 是“从头数到第 1 个字符”（从 0 开始数，所以是第二个），结果包在 `Some('é')` 里——因为也可能数不到那么多，所以它给出的是 `Option`。`'😀'` 用单引号写，是一个 `char`，它在字符串里占 4 个字节。最后一行被注释掉了：想用 `greeting[0]` 取第一个字符，是编译不过的。

Rust 的字符串没有 `[i]` 这种写法，因为要找第 `n` 个字符，得先把字节从头走一遍：`chars().nth(n)` 做的正是这件事，`for c in text.chars()` 会挨个访问每一个字符（循环：第 4 章讲）。切片（slice，取字符串的一部分）比如 `&greeting[0..3]` 是按字节切的（这里切出来是 `"hé"`，因为 `é` 占两个字节），所以切的位置必须落在字符和字符之间，否则程序会 panic。汉字也是这样：常用汉字在 UTF-8 里占 3 个字节，所以 `"你好".len()` 是 `6`，而 JavaScript 里 `"你好".length` 是 `2`。`&"你好"[0..3]` 切出的是 `"你"`；写成 `&"你好"[0..1]` 就切在了一个汉字的中间，程序会 panic，消息是 `end byte index 1 is not a char boundary`，意思是“字节 1 不是字符的边界”。`char` 既不是“只有一个字母的字符串”，也不是一个字节：它是一个 **Unicode 标量值**——Unicode 表里一个单独、完整的字符编号，代理对拆出来的半截不算——用单引号写，单独存放时占 4 个字节。JavaScript 没有单独的字符类型：`"A"` 是一个长度为 1 的字符串。在 Rust 里，`"A"` 是 `&str`，`'A'` 是 `char`，把其中一个放到需要另一个的地方，就是编译错误（``expected `char`, found `&str` ``）。

### `String` 拥有文字，`&str` 只是借用

> **📖 名词解释**
> - **所有权（ownership）**：在 Rust 里，每个值都有唯一的主人。谁是主人，谁说了算：只有主人能决定这个值什么时候不要了。
> - **借用（borrow）**：不动所有权，只是向主人借来用一用。用完要还，东西还是主人的。
> - **引用（reference）**：一张“指路牌”，上面写着“东西在那里”，它本身不是东西。`&` 就是取引用的符号。
> - **字符串字面量（string literal）**：直接写在代码里、带引号的一段文字，比如 `"Hello"`。

Rust 有两种主要的字符串类型。`String` **拥有**一块 UTF-8 字节缓冲区，可以增长、可以修改。`&str` 是一段**借来的**文字视图，文字属于别人：可能是一段字符串字面量，也可能是一个 `String`。`&` 的意思是“把值借我用一下，我不会拿走”——第 7 章会深入讲引用。

> **💡 生活比喻**
> `String` 像你自己买的笔记本：你想加页、在上面写字，都行，因为它是你的。`&str` 像从同学那里借来的一页笔记：你只能看，不能改，看完就还回去，这一页还是同学的。
>
> 对应到程序里：笔记本是 `String`，它自己管着一块存文字的地方；借来的那一页是 `&str`，它只是指着别处的文字，自己什么都不拥有；`&` 就是“借”这个动作。

```rust
// Rust —— String 拥有文字，&str 只是借用
fn main() {
    let owned: String = String::from("Hello");   // 一个 String 拥有它的缓冲区
    let view: &str = &owned;                     // 把这个 String 当成 &str 借出去
    let copy: String = "World".to_string();      // 从一个 &str 做出一个拥有所有权的 String
    println!("{view} {copy}");                   // Hello World
}
```

上面这段 Rust 代码做的事：`owned` 是一个 `String`，装着 `"Hello"`，它是这块文字的主人。`&owned` 前面的 `&` 表示“借”，于是 `view` 成了一个指着 `owned` 里文字的 `&str`——`owned` 仍然是主人。`"World"` 本来只是一段写在代码里的文字（`&str`），`.to_string()` 照着它做出一个新的 `String`，叫 `copy`。打印结果是 `Hello World`。

什么时候用哪个：一个只是读文字的函数，参数用 `&str`——字符串字面量可以直接传，`String` 写成 `&name` 也能传；一个需要你慢慢拼出来、或者要修改的值，还有结构体的字段（第 5 章讲），用 `String`。`let text = "…"` 得到的是一个 `&str`；需要 `String` 的时候，调用 `.to_string()` 或者 `String::from(…)`。

### 拼接字符串

JavaScript 的模板字符串（template literal），比如 `` `${item} costs $${price}!` ``，在 Rust 里对应 `format!` 宏。它接收一个格式字符串，里面的 `{name}` 占位符（先占着位置、等着被换掉的记号）和 `println!` 里的一样，并且它返回一个 `String`。

模板字符串是 JavaScript 里用反引号包起来的字符串，`${…}` 里可以填变量：`${item}` 会被换成 `item` 的内容；`$${price}` 里，第一个 `$` 只是一个普通的美元符号（表示价钱），后面的 `${price}` 才是占位符。宏（macro）是“会写代码的代码”，名字后面带一个 `!`；这里你只要知道 `format!` 是一个用来拼字符串的工具就行。

```rust
// Rust —— format! 就是模板字符串
fn main() {
    let item = "milk";
    let price = 1.5;
    let message = format!("{item} costs ${price}!");      // 一个 String；format! 只是借用它的参数
    let mut basket = String::from("apple");               // 从一个拥有所有权的 String 开始……
    basket.push_str(", bread");                           // ……再往后面接一段 &str
    let shout = basket.to_uppercase() + "!";              // + 把一段 &str 接到一个 String 后面
    println!("{message} | {basket} {shout}");             // milk costs $1.5! | apple, bread APPLE, BREAD!
    // let broken = "1" + 1;                              // ❌ error[E0369]: cannot add `{integer}` to `&str`（整数不能加到 &str 上）
}
```

上面这段 Rust 代码做的事：`format!` 把 `item` 和 `price` 的值填进 `{item}` 和 `{price}` 的位置，得到一个 `String`：`milk costs $1.5!`。`basket` 一开始是 `"apple"`，`push_str` 在它后面接上 `", bread"`，变成 `apple, bread`。`to_uppercase()` 把它全部变成大写，得到一个新的 `String`，再用 `+` 接上一个 `"!"`，所以 `shout` 是 `APPLE, BREAD!`。最后一行被注释掉了：在 Rust 里，把文字 `"1"` 和数字 `1` 相加是编译错误，这两种东西不能直接相加。

`+` 会把它左边那个 `String` 的所有权**移动**（move）走：写了 `let full = basket + "!";` 以后，变量 `basket` 就不能再用了（第 7 章讲）。`format!` 只是借用它的参数，所以优先用 `format!`。

### 查找、切分和替换

JavaScript 的字符串带着一大堆方法。Rust 的 `String` 和 `&str` 也有，其中不少连名字都一样。拿“整理用户填写的邮箱”当例子。

```js
// JavaScript —— 处理一个邮箱地址：去空格、变小写、查找、切分、替换
const raw = "  Ada@Example.COM  ";
const email = raw.trim().toLowerCase();
console.log(email.length);                        // 15
console.log(email.startsWith("ada"));             // true
console.log(email.includes("@"));                 // true
console.log(email.indexOf("@"));                  // 3 —— @ 在第 3 个位置（从 0 开始数）；找不到时是 -1
console.log(email.split("@"));                    // [ 'ada', 'example.com' ]
console.log(email.replace("example", "school"));  // ada@school.com
const id = 42;
console.log(`user-${id}@${email}`, String(id));   // user-42@ada@example.com 42 —— 数字放进文字里：自动变成文字
```

上面这段 JavaScript 代码做的事：`raw` 是用户填的邮箱，两头多了空格，`@` 后面的域名（`example.com` 这一部分）还是大写的。`trim()` 去掉两头的空格，`toLowerCase()` 把字母全部变成小写，结果存进 `email`。接下来几行依次是：`length` 是字符串的长度，这里全是英文字母，所以数出来就是字母的个数，`15`；`startsWith("ada")` 问“是不是以 `ada` 开头”；`includes("@")` 问“里面有没有 `@`”；`indexOf("@")` 找出 `@` 的位置，从 0 开始数是第 3 个，找不到时它给 `-1`；`split("@")` 按 `@` 把字符串切成几段，装进一个数组；`replace` 把 `example` 换成 `school`，得到一个新字符串，`email` 自己不变。最后两行把数字 `id` 拼进文字：模板字符串和 `String(id)` 都会自动把数字变成文字。

```rust
// Rust —— 同样的几步：方法名大多一样
fn main() {
    let raw = "  Ada@Example.COM  ";
    let email = raw.trim().to_lowercase();         // 两个方法都返回新的文字：raw 自己没有变
    println!("{}", email.len());                   // 15 —— 字节数；这段文字全是英文字母，所以也就是字符数
    println!("{}", email.starts_with("ada"));      // true
    println!("{}", email.contains('@'));           // true —— 找一个字符：用单引号
    println!("{:?}", email.find('@'));             // Some(3) —— 找到了：@ 从第 3 个字节开始
    println!("{:?}", email.split('@').collect::<Vec<_>>());   // ["ada", "example.com"] —— 切开以后收进一个列表
    println!("{}", email.replace("example", "school"));       // ada@school.com
    let id = 42;
    println!("user-{id}@{email} {}", id.to_string());         // user-42@ada@example.com 42 —— 数字放进文字里
}
```

上面这段 Rust 代码做的事：同样是 `trim()` 加 `to_lowercase()`，得到一个全部小写的 `String`。后面几行和 JavaScript 一一对应：`len()`、`starts_with`、`contains`、`find`、`split`、`replace`，名字几乎相同。有两处结果长得不一样。`find('@')` 打印出来是 `Some(3)`，不是一个光秃秃的 `3`：因为可能找不到，所以它把答案装在 `Option` 里。`split('@')` 后面多了一串 `.collect::<Vec<_>>()`：Rust 的 `split` 不直接交出一个列表，而是一段一段地交出来，要用 `collect()` 收进一个 `Vec`（列表，第 5 章讲）。最后一行把数字 `id` 直接放进占位符 `{id}`（写法和 `format!` 一样），又用 `to_string()` 把它变成文字，打印 `user-42@ada@example.com 42`。

记住三点，就不容易踩坑。

- `find` 数的是**字节**，不是字符。这段文字全是英文字母，一个字符占一个字节，所以位置和 JavaScript 数的一样；换成带重音的字母或 emoji，两边就对不上了。
- 这些方法都**不改动原来的文字**。`raw` 还是 `"  Ada@Example.COM  "`；`trim()` 和 `to_lowercase()` 返回的是一段新文字。能像前面 `push_str` 那样原地修改的只有 `String`，而且变量得是 `mut` 的。
- 数字和文字之间，Rust 不会自动转换。JavaScript 里 `` `${id}` `` 和 `String(id)` 随手就把数字变成了文字；Rust 里要么把数字放进 `format!` 的占位符，要么调用 `.to_string()`。反方向——文字变成数字——要用 `parse`（本章开头遮蔽的例子里见过），而且得告诉它要变成哪一种数字：在变量上写类型（`let n: i32 = …`），或者写成 `parse::<i32>()`，读作“解析成 `i32`”。

类型转换的细节放在第 11 章。这里先记住两句话就够了：数字进文字，用 `format!` 或 `to_string()`；文字进数字，用 `parse()`。

***

## 打印值

> **📖 名词解释**
> - **格式字符串（format string）**：带占位符的一段文字，比如 `"Price: {price}"`，占位符会被后面的值替换。
> - **占位符（placeholder）**：格式字符串里留着待填的空位，比如 `{}` 或 `{price}`。
> - **元组（tuple）**：把几个值捆在一起组成的一个值，比如 `("milk", 1.5)`。
> - **标准输出 / 标准错误**：程序打印文字的两个通道。平时 `println!` 打印到的叫标准输出；另一个叫标准错误（stderr），程序一般把报告问题、调试用的消息送到这里，不和正常的输出混在一起。

JavaScript 的 `console.log`（在控制台打印）什么都能收，参数之间用空格隔开：`console.log("Price:", 1.5)` 打印 `Price: 1.5`。Rust 的 `println!` 接收一个**格式字符串**，里面的 `{}` 占位符会按顺序被后面的参数替换，或者被花括号里写着名字的那个变量替换。

> **💡 生活比喻**
> 格式字符串像一张填空卷：`{}` 是没写名字的空，后面的值按顺序一个一个填进去；`{price}` 是写了名字的空，只填叫这个名字的变量。
>
> 对应到程序里：填空卷是 `println!` 的第一个参数；要填进去的值是后面的参数。

```rust
// Rust —— println! 接收一个格式字符串
fn main() {
    let price = 1.5;
    let pair = ("milk", price);
    println!("Price: {price}, or {:.2}", price);      // Price: 1.5, or 1.50
    // println!("{}", pair);                          // ❌ error[E0277]: `(&str, {float})` doesn't implement `std::fmt::Display`（这种元组不支持用 Display 格式打印）
    println!("{:?}", pair);                           // ("milk", 1.5)
    println!("{}", dbg!(price * 4.0));                // dbg! 把值打印到 stderr（标准错误）并把它原样返回：6
}
```

上面这段 Rust 代码做的事：`price` 是 `1.5`；`pair` 是一个元组，把 `"milk"` 和 `1.5` 捆在一起。第一行里的 `{price}` 被变量 `price` 的值替换，`{:.2}` 被后面的 `price` 替换并保留两位小数，所以打印 `Price: 1.5, or 1.50`。用 `{}` 打印 `pair` 是编译不过的；换成 `{:?}` 就可以，打印 `("milk", 1.5)`。`dbg!(price * 4.0)` 会先把它算出来的值报到标准错误，再把这个值原样返回，交给 `println!` 打印，所以这里打印出 `6`。

> **💡 生活比喻**
> `Display` 像商店打给顾客的小票，只印顾客该看的数字；`Debug` 像仓库的内部清单，连引号、小数点这些细节都写上，方便自己人核对。
>
> 对应到程序里：顾客看的小票是 `{}` 格式，名字叫 Display；内部清单是 `{:?}` 格式，名字叫 Debug。

`{}` 是给读者看的格式，叫 **Display**：就是普通的文字。`{:?}` 是给程序员看的格式，叫 **Debug**：字符串会带上引号，小数会保留小数点（打印 `1.0`，而不是 `1`），你自己定义的结构体要在上面加 `#[derive(Debug)]` 才能用它打印（第 5 章讲）；`{:#?}` 打印的是同样的内容，只是分成好几行、带缩进。花括号里的 `:` 后面是格式说明：`{:.2}` 保留两位小数，`{:>10}` 在十个字符的宽度里靠右，`{:<10}` 靠左，`{:^10}` 居中，`{{` 打印的是 `{` 这个字符本身。`dbg!(expression)`（括号里填任何一个表达式；表达式就是一段会算出一个值的代码，比如 `price * 4.0`）会打印文件名、行号、表达式的原样文字和它的值——就像 `console.log("price", price)` 再加上行号——它写到标准错误，并且把值原样返回，所以你可以把它套在一个大表达式里的某个值外面；bug（程序里的错误）找到以后再把它拿掉。`print!` 是不换行的 `println!`，`eprintln!` 写到标准错误。

## 注释和文档

> **📖 名词解释**
> - **注释（comment）**：写给读代码的人看的说明，计算机会忽略它。
> - **JSDoc**：JavaScript 里一种写在函数上方的专用注释，用 `/**` 开头，用来描述参数和返回值。
> - **文档注释（doc comment）**：Rust 里用 `///` 写的注释，专门用来自动生成说明书。
> - **Markdown**：一种给文字加格式的简单标记法。
> - **HTML**：网页用的格式，浏览器直接能显示。
> - **模块（module）**：一组放在一起的相关代码。

两种语言里，平时用的注释都是 `//`，而且都有 `/* … */` 块注释（Rust 的块注释里面还可以再套一层）。JavaScript 用 JSDoc 注释（`/** … @param {number} x … */`）来给函数写说明，Rust 则用 `///` 文档注释。

```rust
// Rust —— 行注释、块注释和文档注释

/* 一个块注释，里面还可以 /* 再套一层 */ 注释。 */

/// 把摄氏度换算成华氏度。
///
/// 这里的文字是 Markdown；`cargo doc` 会把它变成 HTML 网页。
fn to_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}

fn main() {
    println!("{}", to_fahrenheit(100.0));   // 212
}
```

上面这段 Rust 代码做的事：最上面是一个块注释，里面还套了另一层块注释，两层都合法。接着是一个文档注释，它描述的是紧挨着它下面的函数 `to_fahrenheit`。这个函数把摄氏度换算成华氏度；`main` 调用它传入 `100.0`，打印出 `212`。

`///` 注释是给它正下方那个东西（比如一个函数）写说明的；`//!` 则是给整个模块写说明的。在一个库 crate（crate 是一个“包”：一整个程序，或者一个给别人用的库）里，文档注释中的代码示例会被 `cargo test` 当作测试来编译和运行。`cargo doc` 会生成 HTML 网页，就像标准库的网页 https://doc.rust-lang.org/std/ 那样（第 8 章会讲）。

### 常见错误

这一章的报错，多半出在下面两件事上。

**错误一：想改一个变量，却忘了写 `mut`。**

```rust,ignore
// Rust —— ❌ 想更新分数，可 score 没有声明成可变的
fn main() {
    let score = 95;
    score += 5;
    println!("{score}");
}
```

```text
error[E0384]: cannot assign twice to immutable variable `score`
 --> src/main.rs:4:5
  |
3 |     let score = 95;
  |         ----- first assignment to `score`
4 |     score += 5;
  |     ^^^^^^^^^^ cannot assign twice to immutable variable
  |
help: consider making this binding mutable
  |
3 |     let mut score = 95;
  |         +++
```

不用读完整段话，只看四处。第一行是结论：``cannot assign twice to immutable variable `score` ``（不能给不可变的变量 `score` 赋值两次）。中间那条 `-----` 横线画在 `let score = 95;` 那一行的 `score` 下面，旁边写着“first assignment”，意思是“第一次赋值在这里”。`^^^^^` 指着 `score += 5;`，就是出事的那一行。最有用的是最下面的 `help`：编译器直接给出了改法——把那一行改成 `let mut score = 95;`，`+++` 就是它建议你加上的三个字符，也就是 `mut`。

```rust
// Rust —— ✅ 加上 mut，分数就能改了
fn main() {
    let mut score = 95;
    score += 5;
    println!("{score}");   // 100
}
```

`mut` 一加，程序就打印 `100`。以后看到 `E0384`，先找箭头指着的那一行，再看 `help` 里建议的写法，基本就能改对。

**错误二：把整数和小数直接放在一起算。**

```rust,ignore
// Rust —— ❌ 件数是整数，单价是小数：两种类型不能直接相乘
fn main() {
    let count = 3;
    let price = 1.5;
    let total = count * price;
    println!("{total:.2}");
}
```

```text
error[E0277]: cannot multiply `{integer}` by `{float}`
 --> src/main.rs:5:23
  |
5 |     let total = count * price;
  |                       ^ no implementation for `{integer} * {float}`
  |
  = help: the trait `Mul<{float}>` is not implemented for `{integer}`
  = help: the following other types implement trait `Mul<Rhs>`:
            `&f128` implements `Mul<f128>`
            `&f128` implements `Mul`
            `&f16` implements `Mul<f16>`
            `&f16` implements `Mul`
            `&f32` implements `Mul<f32>`
            `&f32` implements `Mul`
            `&f64` implements `Mul<f64>`
            `&f64` implements `Mul`
          and 57 others
```

这段报错看起来很长，其实第一行就说完了：``cannot multiply `{integer}` by `{float}` ``（整数不能乘小数）。箭头指着两个数中间的乘号 `*`，底下那句 `no implementation` 是在说：Rust 没有“整数乘小数”这种运算。后面那一长串 `help` 列的是另一些能做乘法的类型，比如小数 `f64` 和小数 `f64` 相乘；整数和小数并不在其中，现在不用看懂。读报错的办法不变：先看第一行，再看箭头指着的代码。

```rust
// Rust —— ✅ 先把整数换成小数，再相乘
fn main() {
    let count = 3;
    let price = 1.5;
    let total = count as f64 * price;
    println!("{total:.2}");   // 4.50
}
```

把 `count` 换成小数以后，算式就按小数来算，打印 `4.50`。另一种改法是一开始就把 `count` 写成小数（`let count = 3.0;`）。从 JavaScript 来的人特别容易踩这个坑，因为在 JavaScript 里 `3 * 1.5` 天经地义。同样的道理，两种不同的整数（比如 `u8` 和 `i32`）也不能直接相加，要先换成同一种。

还有一种报错也是类型对不上，原因却和整数、小数无关：写 `let n: i32 = "42".parse();` 会报 `E0308`（类型不匹配），因为 `parse` 返回的不是数字，而是一个 `Result`（第 9 章讲：里面要么是成功的结果，要么是失败的原因）。本章开头遮蔽的例子里的 `.unwrap()`，就是把它拆开、取出数字的那一步。

### 深入一点：为什么 `0.1 + 0.2` 不等于 `0.3`

> **📖 名词解释**（这一节的词）
> - **误差（error）**：算出来的结果和正确答案之间差的那一点点。
> - **绝对值（absolute value）**：一个数不管正负号的大小，比如 −3 的绝对值是 3。`x.abs()` 就是求绝对值。
> - **二进制（binary）**：计算机记数的办法，只用 0 和 1 两个数字。

> **💡 生活比喻**
> 用尺子量一支铅笔。如果尺子的刻度只有整厘米，量出来的长度就只能取最靠近的那一格：7.4 厘米的铅笔，记成 7 厘米。换一把刻度更密的尺子，误差会小很多；但再密的尺子也有最小的一格，量不准的东西还是要取“最靠近的那一格”。计算机存小数用的“尺子”，刻度是一半、四分之一、八分之一……这样的二进制分数。一半（`0.5`）、四分之一（`0.25`）正好落在刻度上；十分之一（`0.1`）落不到任何一格上，只能取最靠近的那一格。
>
> 对应到程序里：尺子是 `f64`，和 JavaScript 的 `number` 是同一种；刻度是二进制的小数位；取最近的一格多出来的那一丁点，就是 `0.1 + 0.2` 比 `0.3` 多出来的那部分。

前面说过 `0.1 + 0.2` 不等于 `0.3`。这不是 Rust 的毛病，也不是 JavaScript 的毛病，而是小数在计算机里的存法决定的。计算机用二进制记数，只能精确存下“二进制分数”，也就是分母是 2 的某次方的分数。`0.1` 是十分之一，写成二进制是 `0.0001100110011…`，后面的 `0011` 无限循环，永远写不完。`f64` 只有 64 位，只能存下开头的一段，所以存进去的其实是一个非常接近 `0.1`、却不等于 `0.1` 的数。`0.2` 也一样。两个“各差一点点”的数加起来，结果就比 `0.3` 多出了一丁点。JavaScript 的 `number` 和 Rust 的 `f64` 用的是同一套存法，所以这个毛病两种语言原样都有，Rust 也不会替你修好它。

```js
// JavaScript —— 两个常见的应对办法：比较时问“差得够不够小”，算钱改用整数
const price = 0.1;
const tax = 0.2;
const sum = price + tax;
console.log(sum, sum === 0.3);                      // 0.30000000000000004 false
console.log(Math.abs(sum - 0.3) < Number.EPSILON);  // true —— 办法一：不问“相等吗”，问“差得够小吗”
console.log(1.15 * 100);                            // 114.99999999999999 —— 乘以 100 也不能全靠它
const cents = Math.round(price * 100) + Math.round(tax * 100);   // 办法二：钱按“分”记，用整数算
console.log(cents, (cents / 100).toFixed(2));       // 30 0.30
```

上面这段 JavaScript 代码做的事：`price`（单价）是 `0.1`，`tax`（税）是 `0.2`，两个加起来却不是 `0.3`，而是 `0.30000000000000004`，所以用 `===` 比较的结果是 `false`。接着是两个应对的办法。办法一：不问“相等吗”，改问“差得够小吗”——`Math.abs(sum - 0.3)` 是两个数的差的绝对值，它小于 `Number.EPSILON`（一个极小的数），就认为相等。中间那一行还提醒你另一件事：`1.15 * 100` 也不是正好 `115`，而是 `114.99999999999999`。办法二在最后两行：先用 `Math.round(price * 100)` 把元四舍五入成分，再用整数相加，得到 `30` 分；打印的时候才换回元。

```rust
// Rust —— f64 和 number 是同一种小数：毛病一样，办法也一样
fn main() {
    let sum: f64 = 0.1 + 0.2;
    println!("{}", sum == 0.3);                                 // false —— Rust 也一样不准
    println!("{}", (sum - 0.3).abs() < f64::EPSILON);           // true —— 办法一：看差的绝对值够不够小
    println!("{}", 1.15 * 100.0);                               // 114.99999999999999 —— 所以先 round，再换成整数
    let price: f64 = 0.1;
    let tax: f64 = 0.2;
    let cents = (price * 100.0).round() as i64 + (tax * 100.0).round() as i64;   // 办法二：钱按“分”记
    println!("{cents} {:.2}", cents as f64 / 100.0);            // 30 0.30
    println!("{}", 0.5 + 0.25);                                 // 0.75 —— 一半加四分之一：正好落在刻度上，是准的
}
```

上面这段 Rust 代码做的事：和 JavaScript 一模一样。`sum == 0.3` 是 `false`；换成比较差的绝对值，`(sum - 0.3).abs() < f64::EPSILON` 就是 `true`——`f64::EPSILON` 和 JavaScript 的 `Number.EPSILON` 是同一个数。`1.15 * 100.0` 同样是 `114.99999999999999`。所以换成整数之前要先调用 `.round()` 四舍五入（得到 115），再用 `as i64` 变成整数；直接截断的话，得到的会是 114。后半段是办法二：分用整数记，`10 + 20` 得到 `30`，打印时才换成元。最后一行 `0.5 + 0.25` 是准的，因为一半和四分之一都正好落在尺子的刻度上。

所以有三条规矩。

- 不要用 `==` 比较两个算出来的小数，改看它们的差够不够小。`f64::EPSILON` 适合比较和 1 差不多的数；数特别大或者特别小的时候，要自己挑一个合适的“够小”的标准。
- 钱不要直接用 `f64` 存和算，按“分”记成整数，显示的时候才换成元。
- `{:.2}`（JavaScript 的 `toFixed(2)`）只是让打印出来的结果保留两位小数，变量里的值一点没变。屏幕上显示 `0.30`，变量里存的仍然是原来那个带误差的数。

> 📌 **另请参阅：** [第 4 章 — 控制流](ch04-control-flow.md) 讲怎样用普通的 `bool` 条件代替真值性；[第 7 章 — 所有权与借用](ch07-ownership-and-borrowing.md) 讲拥有和借用是怎么回事；[第 11 章 — From 和 Into trait](ch11-from-and-into-traits.md) 讲类型转换。

---

## 练习

<details>
<summary><strong>🏋️ 练习：温度换算器</strong>（点击展开）</summary>

**挑战**：写出 `fn celsius_to_fahrenheit(celsius: f64) -> f64` 和反过来换算的 `fahrenheit_to_celsius`，并用它们打印两行结果。

1. 公式：°F = °C × 9/5 + 32，°C = (°F − 32) × 5/9。要写 `9.0` 和 `5.0`，不要写 `9` 和 `5`。
2. 把 `37.0` 放进一个名叫 `BODY_TEMPERATURE` 的 `const` 里，打印 `37.0 C = 98.6 F`；然后从字面量 `98.6` 出发，打印 `98.6 F = 37.0 C`。两行都只显示一位小数。

<details>
<summary>🔑 参考答案</summary>

```rust
fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}

fn fahrenheit_to_celsius(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) * 5.0 / 9.0
}

fn main() {
    const BODY_TEMPERATURE: f64 = 37.0;
    println!("{:.1} C = {:.1} F", BODY_TEMPERATURE, celsius_to_fahrenheit(BODY_TEMPERATURE));
    println!("{:.1} F = {:.1} C", 98.6, fahrenheit_to_celsius(98.6));
}
```

**关键要点**：`f64` 的算术要用小数字面量；`{:.1}` 只是让打印出来的值保留一位小数，数字本身没有变。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：一张带格式的收据</strong>（点击展开）</summary>

**挑战**：把一张收据拼成一个 `String` 并打印出来：一行 `RECEIPT`，三行商品，一行 17 个 `-`，最后一行是加上 8 % 的税以后的总计。每个价格都保留两位小数，并且靠右对齐。

1. 写 `fn line(name: &str, price: f64) -> String`，它返回一行：名字在左边，占满 10 个字符；价格在右边，占 7 个字符、保留两位小数；最后加一个换行（`\n`）。用 `format!`。
2. 用 `push_str` 把这些行接起来，并把税率放进一个 `const`。

<details>
<summary>🔑 参考答案</summary>

```rust
fn line(name: &str, price: f64) -> String {
    format!("{name:<10}{price:>7.2}\n")   // 名字靠左，价格靠右，最后换行
}

fn main() {
    const TAX_RATE: f64 = 0.08;
    let total = (1.5 + 2.25 + 3.1) * (1.0 + TAX_RATE);
    let mut receipt = String::from("RECEIPT\n");
    receipt.push_str(&line("milk", 1.5));        // push_str 要的是一个 &str；传一个 &String 也可以
    receipt.push_str(&line("bread", 2.25));
    receipt.push_str(&line("eggs", 3.1));
    receipt.push_str(&"-".repeat(17));
    receipt.push('\n');
    receipt.push_str(&line("total", total));
    println!("{receipt}");
}
```

**关键要点**：`format!` 配上 `{:<10}` 和 `{:>7.2}`，就能像 JavaScript 里的 `padEnd` 和 `padStart`（在文字末尾或开头补空格、把宽度凑够的两个函数）那样把各列对齐。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：用“分”记账</strong>（点击展开）</summary>

**挑战**：一个收银程序内部一律用“分”来记账（`u32` 整数），打印时才换成“元”。这样算出来的钱，永远不会有 `0.1 + 0.2` 那样的误差。

1. 写 `fn yuan(cents: u32) -> f64`：把分换成元（用 `as f64`）。
2. 写 `fn receipt(name: &str, price: u32, quantity: u32) -> String`：返回一行小票，形如 `milk x2 = 3.00 yuan`。小计 = 单价 × 数量，先用整数算出“分”，最后才调用 `yuan` 换成元，并保留两位小数。
3. 在 `main` 里对三样商品调用它：milk 150 分 × 2、bread 250 分 × 1、egg 30 分 × 6。再把总计也算出来打印，形如 `total = 7.30 yuan`。

<details>
<summary>🔑 参考答案</summary>

```rust
fn yuan(cents: u32) -> f64 {
    cents as f64 / 100.0                  // 整数换成小数，再按“元”来算
}

fn receipt(name: &str, price: u32, quantity: u32) -> String {
    let subtotal = price * quantity;      // 先用整数算出小计，单位是“分”
    format!("{name} x{quantity} = {:.2} yuan", yuan(subtotal))
}

fn main() {
    println!("{}", receipt("milk", 150, 2));    // milk x2 = 3.00 yuan
    println!("{}", receipt("bread", 250, 1));   // bread x1 = 2.50 yuan
    println!("{}", receipt("egg", 30, 6));      // egg x6 = 1.80 yuan
    let total = 150 * 2 + 250 * 1 + 30 * 6;     // 总计，单位也是“分”
    println!("total = {:.2} yuan", yuan(total));   // total = 7.30 yuan
}
```

**关键要点**：把钱记成整数（分），误差就无处可藏：整数乘法不会悄悄丢掉小数。只有到最后显示时，才用 `as f64` 换成元。提醒一句，整数也会溢出：`u32` 最多装 4294967295 分，大约 4295 万元。要记更大的数目，换用 `u64`。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：整理并打码一个邮箱</strong>（点击展开）</summary>

**挑战**：用户填的邮箱常常带着多余的空格，大小写也不统一。写一个函数把它整理规范，再写一个函数把 `@` 前面的用户名用星号遮住。

1. 写 `fn tidy(raw: &str) -> String`：去掉两头的空格，并全部变成小写（`trim`、`to_lowercase`）。
2. 写 `fn mask(email: &str) -> String`：保留 `@` 和后面的域名，把 `@` 前面的部分换成同样个数的 `*`。提示：`email.find('@')` 给出 `@` 的位置，装在 `Option` 里，用 `.unwrap()` 取出来；`&email[..at]` 取出 `@` 之前的那一段，`&email[at..]` 取出从 `@` 开始到末尾的那一段；`"*".repeat(n)` 给出 `n` 个星号。
3. 在 `main` 里对 `"  Ada@Example.COM "` 先调用 `tidy`，再对结果调用 `mask`，打印两行：`ada@example.com` 和 `***@example.com`。

<details>
<summary>🔑 参考答案</summary>

```rust
fn tidy(raw: &str) -> String {
    raw.trim().to_lowercase()             // 返回整理好的新文字；raw 自己没有变
}

fn mask(email: &str) -> String {
    let at = email.find('@').unwrap();    // @ 从第几个字节开始；这里假设 @ 一定在（第 6 章讲找不到时怎么办）
    let name = &email[..at];              // @ 前面的那一段
    format!("{}{}", "*".repeat(name.len()), &email[at..])   // 用同样字节数的星号换掉它
}

fn main() {
    let email = tidy("  Ada@Example.COM ");
    println!("{email}");                  // ada@example.com
    println!("{}", mask(&email));         // ***@example.com
}
```

**关键要点**：`trim`、`to_lowercase`、`replace` 这些方法都不改原来的文字，而是返回一段新文字。`find` 把答案装在 `Option` 里，是为了逼你想一想“找不到怎么办”。这里先用 `.unwrap()` 假设 `@` 一定在，第 6 章会讲更稳妥的写法。另外，答案里的 `name.len()` 数的是字节：这个例子的用户名全是英文字母，字节数正好等于字母的个数；换成汉字，要改用 `name.chars().count()` 才数得对。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：给灰度图调亮度</strong>（点击展开）</summary>

**挑战**：一张黑白图片里，每个点用一个 `u8` 记录灰度：0 是纯黑，255 是纯白。给图片调亮的时候如果直接用 `+`，调试构建里一旦超过 255，程序就 panic；发布构建里则会回绕——亮灰色加过了头，反而变成暗灰色。请用本章的方法，写出永远不出错的调色函数。

1. 写 `fn brighten(gray: u8, by: u8) -> u8`：把灰度调亮 `by` 级，最亮停在 255。
2. 写 `fn darken(gray: u8, by: u8) -> u8`：把灰度调暗 `by` 级，最暗停在 0。
3. 写 `fn can_brighten(gray: u8, by: u8) -> bool`：判断“调亮以后会不会超过 255”。用 `checked_add`，再用 `.is_some()` 把 `Option` 变成 `bool`：结果是 `Some` 时得到 `true`，是 `None` 时得到 `false`。
4. 在 `main` 里调用它们，依次打印出 `255 255`、`0 80`、`false true`。最后打印 `200_u8.wrapping_add(100)`，看看回绕把亮灰色变成了多少。

<details>
<summary>🔑 参考答案</summary>

```rust
fn brighten(gray: u8, by: u8) -> u8 {
    gray.saturating_add(by)               // 最亮到 255 就停住，不会翻回黑色
}

fn darken(gray: u8, by: u8) -> u8 {
    gray.saturating_sub(by)               // 最暗到 0 就停住
}

fn can_brighten(gray: u8, by: u8) -> bool {
    gray.checked_add(by).is_some()        // Some 时是 true，None 时是 false
}

fn main() {
    println!("{} {}", brighten(200, 100), brighten(200, 55));            // 255 255
    println!("{} {}", darken(10, 20), darken(100, 20));                  // 0 80
    println!("{} {}", can_brighten(200, 100), can_brighten(200, 55));    // false true
    println!("{}", 200_u8.wrapping_add(100));                            // 44 —— 300 - 256：亮灰色翻成了暗灰色
}
```

**关键要点**：平时就用普通的 `+` 和 `-`，调试构建里一溢出，程序会当场 panic 提醒你；同样的代码到了发布构建会悄悄回绕，所以有上限的值，用 `saturating_…`；想自己处理“装不下”的情况，用 `checked_…`，它把“成功还是失败”明明白白地交到你手上。

</details>
</details>

***
