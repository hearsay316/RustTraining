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
    let cart = vec!["apple"];   // Vec 是 Rust 里可以增减的数组（第 5 章讲）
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

***

## 进阶：什么时候用 `mut`，什么时候用遮蔽

上一节讲了遮蔽：再写一个同名的 `let`，新变量就挡住旧变量。这一节把遮蔽和 `mut` 放在一起，讲清三件事。第一，遮蔽跟着块走。第二，`mut` 只能换值，不能换类型。第三，遮蔽能给改好的东西重新贴上封条，谁都不能再动它。先认识这一节会用到的三个类型名。

> **📖 名词解释**（这一节遇到的类型名）
> - **`i32`**：装整数的类型。`i` 是 integer（整数）的缩写。`32` 说的是它用 32 个小格子来记数，每个格子只能记 0 或 1。范围是 -2147483648 到 2147483647，大约正负 21 亿。小数装不进去。
> - **`String`**：装文字的类型。它自己管着一块存文字的地方，可以往里加字，也可以改。本章后面“字符串类型”一节会细讲。
> - **`&str`**：也是装文字的，但它不自己存文字，只是指着别处的一段文字。比如直接写在代码里的 `"hello"`。

> **💡 生活比喻**
> 这一节用到前面的两个比方。它们各管各的事。
>
> **封条的箱子**管“能不能改”。变量是一个箱子。不带 `mut` 的箱子贴着封条，谁都不能动里面的东西。想把箱子里的 5 换成 6？这要变量带 `mut` 才行。加上 `mut` 就是揭掉封条。封条揭掉以后，能换的也只是同一种东西。箱子里放的是整数，就不能换成一段文字。
>
> **一摞同名文件夹**管“遮蔽”。同名的文件夹摞成一摞，新的放在最上面。按名字去找，拿到的总是最上面那一份。想换一种东西放，只能新拿一份文件夹，放到最上面。
>
> 对应到程序里：箱子和文件夹都是变量。封条是没有 `mut`，揭封条是加 `mut`。新拿一份文件夹放到最上面，是再写一个同名的 `let`。新的一份默认也贴着封条。

先看 JavaScript。里层的块里可以再声明一个同名的变量：

```js
// JavaScript —— 里层的块里可以再声明一个同名的变量；出了块，它就消失
let score = 95;
{
  let score = "ninety-five";   // 只在这个块里，score 是一段文字
  console.log(score);          // ninety-five
}
console.log(score);            // 95 —— 出了块，又是外面那个整数
```

上面这段 JavaScript 代码做的事：花括号里又声明了一个 `score`，它的值是一段文字。在块里打印，拿到的是这个新变量。块结束以后再打印，拿到的又是外面那个整数 `95`。

Rust 也允许在里层的块里遮蔽：

```rust
// Rust —— 遮蔽跟着块走
fn main() {
    let score = 95;
    {
        let score = "ninety-five";     // 这个块里，新变量遮住了外面的 score
        println!("{score}");           // ninety-five
    }
    println!("{score}");               // 95 —— 块结束，遮蔽也结束
}
```

逐行看。行号把第一行注释算进去。

- 第 3 行声明外面的 `score`，是整数，类型是 `i32`。
- 第 4 到 7 行是一个块。块里再写一个 `let score`，它的值是文字，类型是 `&str`。
- 第 6 行的 `{score}` 是一个写了名字的占位符。打印时，它会被换成变量 `score` 的值。这时拿到的是新变量，所以打印 `ninety-five`。
- 第 8 行块已经结束，新变量消失了。名字 `score` 又指回外面那个整数，所以打印 `95`。这就是第一件事：遮蔽跟着块走。

```rust
// Rust —— 换值用 mut；想换类型只能遮蔽；改完还能重新贴上封条
fn main() {
    let mut total = 95;                // 同一个变量，只换值：用 mut，直接赋值
    total = total + 5;
    // total = "100";                  // ❌ error[E0308]: mismatched types（可变不等于能换类型）
    println!("{total}");               // 100
    let mut draft = String::from("hello");   // 先是可变的，所以能往上写
    draft.push_str(", world");
    let draft = draft;                 // 遮蔽成一个新的、不可变的变量
    // draft.push_str("!");            // ❌ error[E0596]: cannot borrow `draft` as mutable, as it is not declared as mutable（draft 没有声明成可变的，不能改）
    println!("{draft}");               // hello, world
}
```

逐行看。行号把第一行注释算进去。两行标着 ❌ 的代码被注释掉了。先不要取消注释。取消注释就是把行首的 `//` 去掉，这一行就又算代码了。现在只看它错在哪。

- 第 3 行的 `total` 加了 `mut`，所以第 4 行可以给它换值。
- 第 5 行想把它换成文字 `"100"`。这办不到。`mut` 说的只是“箱子里的东西能换”，不是“类型能换”。想换类型，只能再写一个 `let`。这是第二件事。
- 第 6 行打印 `total`，运行后打印 `100`。
- 第 7 行的 `draft` 是一个 `String`。`String::from("hello")` 是“用一段文字造出一个 `String`”。`::` 读作“里面的”，第 2 章的进阶节讲过：`String` 里面的 `from`。
- 第 8 行的 `push_str` 是“往后面接一段文字”。`draft` 加了 `mut`，所以这一行合法。
- 第 9 行再写一个 `let draft = draft;`。等号右边是旧的那份，等号左边是一份同名的新文件夹，放到最上面。新的一份没有 `mut`，贴着封条。
- 第 10 行想再往里接文字。新的一份贴着封条，不能动，所以编译不过。这是第三件事：改好以后，谁都不能再动它。
- 第 11 行打印 `draft`，运行后打印 `hello, world`。

想亲眼看一次报错，照下面做。

1. 先把输入法切到英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。中文输入法打出来的括号、引号、分号，电脑不认。
2. 用文件资源管理器打开 `hello` 文件夹。Windows 上，就是你平时看文件夹的那个窗口。找不到它，就回到你当初运行 `cargo new hello` 的地方。在地址栏输入 `powershell`，按回车。终端就开在 `hello` 里了，提示符的最后是 `hello`。
3. 用编辑器打开 `src` 文件夹里的 `main.rs`。编辑器就是你第 2 章写代码用的那个程序。把里面的内容全删掉，换成上面带 `draft` 的那一段代码。中文注释可以不打。
4. 把第 5 行行首的 `//` 去掉，也就是取消注释。行号把第一行注释算在内。你没打那行注释，就各减 1，也就是第 4 行。回到终端，运行 `cargo run`，你会看到 `E0308`。看完把 `//` 加回去。

试完把它改回去。把 `main.rs` 的内容换成下面三行：

```rust
fn main() {
    println!("Hello, world!");
}
```

运行一次，应该打印 `Hello, world!`。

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
> - **溢出（overflow）**：一个数超出了它的类型能装下的范围，就像杯子已经满了还往里倒水。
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

### 进阶：杯子装不下会怎样：处理溢出的三种办法

上一节的代码只试过 `checked_add`，它带着检查，装不下就给出 `None`。除了平时用的普通 `+`，Rust 还有三种专门处理溢出的办法：`checked_add`、`saturating_add` 和 `wrapping_add`。JavaScript 的 `number` 不会这样溢出，所以它没有这些方法。

> **💡 生活比喻**
> 一个有刻度的大杯子，杯口在 2147483647 那一格。杯子里已经有 20 亿滴水。你还想往里倒 5 亿滴。普通的 `+` 是不看杯口、直接往里倒。调试构建里，旁边站着一个盯杯子的人。水面一超过杯口，他就喊停，程序停下来。发布构建里没人盯。这时的数字会翻到另一头，下面讲 `wrapping_add` 时换一个比方再说。
>
> 有两种倒法不会出事：
>
> - **先问再倒**：倒之前先看一眼“还装得下吗”。装得下就倒。装不下就一滴不倒，只告诉你一句“装不下”。
> - **倒到杯口就停**：水一到杯口就停手。杯子是满的，一滴没洒。
>
> 对应到程序里：杯子是一个 `i32` 变量。杯口是 `i32::MAX`，读作“`i32` 里面的 `MAX`”，也就是 2147483647。“先问再倒”是 `checked_add`。“倒到杯口就停”是 `saturating_add`。“装不下”那句话是 `None`。

```rust
// Rust —— 同一个加法，三种处理溢出的办法
fn main() {
    let listeners = 2_000_000_000_i32;                      // 20 亿：离 i32 的上限 2147483647 不远了
    println!("{:?}", listeners.checked_add(10));            // Some(2000000010) —— 带检查：装得下，给出结果
    println!("{:?}", listeners.checked_add(500_000_000));   // None —— 带检查：装不下，给出 None
    println!("{}", listeners.checked_add(500_000_000).is_some());   // false —— 问一句：盒子里有数吗？
    println!("{}", listeners.saturating_add(500_000_000));  // 2147483647 —— 倒到杯口就停：停在最大值
    println!("{}", listeners.wrapping_add(500_000_000));    // -1794967296 —— 回绕：翻过最大数，落回另一头接着数
}
```

逐行看。行号把第一行注释算进去。

- 第 3 行声明 `listeners`。数字中间的下划线只是为了好读，`2_000_000_000` 就是 2000000000。末尾的 `_i32` 是另一回事，它直接写出这个数的类型：`i32`。这里必须写。`checked_add` 这些方法好几种整数类型都有，不写的话 Rust 定不下是哪一种，会报错。前面的数字都没写类型，是因为那些地方 Rust 自己认得出来。
- 第 4 行加 10。20 亿加 10 还装得下。`checked_add` 给出 `Some(2000000010)`：数字装在一个 `Option` 盒子里。`{:?}` 会把盒子和里面的东西一起打印出来，比如 `Some(2000000010)` 或 `None`。盒子用 `{}` 打印不出来：盒子外面还有一层包装，`{}` 不会拆开它，记住就行。`{}` 打印的是普通的数和 `true`、`false`。
- 第 5 行加 5 亿。20 亿加 5 亿是 25 亿，超过了杯口。`checked_add` 一滴不倒，只给出 `None`。
- 第 6 行和第 5 行是同一个加法，后面多了 `.is_some()`。它是在问“盒子里有数吗”。有数就是 `true`，是 `None` 就是 `false`。所以用 `{}` 打印 `false`。
- 第 7 行换成 `saturating_add`。水倒到杯口就停，结果是 `2147483647`，正好是 `i32::MAX`。
- 第 8 行换成 `wrapping_add`，结果翻到了负数那一头：`-1794967296`。它要多说两句，见下面。

第 8 行的 `wrapping_add` 要换一个比方，不用杯子了。

- 把 `i32` 想成一个里程表。表盘上从 -2147483648 一直排到 2147483647。转完一圈，又回到起点。
- 一圈有多少个数？`i32` 有 32 个格子，每个格子记 0 或 1。一共能表示 2×2×…×2 个数。这是 32 个 2 相乘，等于 4294967296。练习里 8 个格子能表示 256 个数，是同一个道理。
- 为什么是减？想想时钟。表盘只有 1 到 12，13 点其实就是 1 点，因为 13 − 12 = 1。里程表也一样，转一圈回到起点，超出的部分从最小的数重新数。
- 所以 2500000000 − 4294967296 = −1794967296。

减法和乘法也有同样的一组方法。只是把名字里的 `add` 换成 `sub` 或 `mul`。`sub` 是 subtract（减）的缩写，`mul` 是 multiply（乘）的缩写。比如 `checked_sub`、`saturating_mul`。

该选哪一种？平时就用普通的 `+`。调试构建里一溢出，程序当场 panic，你马上就能发现。只有确实想要某种效果时，才换成别的方法。下面的 `…` 表示后面接的词和前面一样，可以是 `add`、`sub`、`mul`，不是要打的字。音量、亮度这类有上限的值，用 `saturating_…`，到顶就停住。想自己决定装不下时怎么办，用 `checked_…`，它给出的 `None` 等着你处理，第 6 章会讲。极少数时候，你就是想要里程表那种翻回去的效果，用 `wrapping_…`。现在用不上，知道有这个东西就行。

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

上面这段 Rust 代码做的事：两个整数相除，`7 / 2` 得到 `3`，小数部分直接没了；两个小数相除，`7.0 / 2.0` 才得到 `3.5`。整数 `1` 加小数 `1.5` 是编译不过的。`0.1 + 0.2` 并不正好等于 `0.3`——计算机存小数存的是近似值，这一点 JavaScript 也一模一样。最后两行：给负数开平方，得到的不是数，而是 `NaN`（Not a Number，“不是数”）；它有个怪脾气，连它自己都不等于（`root == root` 是 `false`）。

想把两种类型混在一起算，要先转换：`3 as f64 / 2.0` 的结果是 `1.5`。`as` 转换时会朝零的方向截断，所以 `7.9 as i32` 是 `7`。小数除以零得到的是无穷大，和 JavaScript 一样（`10.0 / 0.0` 是 `inf`）；但整数除以零不行：程序运行到那里会 panic，消息是 `attempt to divide by zero`（除以零）。第 11 章会专门讲类型转换。

### 进阶：算平均分：整数相除要小心

来看一个更接近真实项目的例子：算平均分。JavaScript 只有一种 `number`，整数相除照样得到小数。Rust 不一样。

> **📖 名词解释**（这一节的词）
> - **`f64`**：装小数的类型，和 JavaScript 的 `number` 是同一种。它能装很大或很小的小数，但只能记住大约 15 到 17 位有效数字。有效数字是从左边第一个不是 0 的数字算起，能记准的位数。
> - **`as`**：Rust 里转换数字类型的符号。`total as f64` 读作“把 `total` 当成小数来用”。第 11 章会细讲。

> **💡 生活比喻**
> 250 颗糖分给 3 个人。如果规矩是“糖不许切”，每人只能分 83 颗，剩下 1 颗。Rust 的整数除法就是这样：只给整数，小数部分直接不要。想要“每人 83.33 颗”，得先说好“糖可以切”，再做除法。
>
> 对应到程序里：整颗糖是整数，类型是 `i32`。可以切的糖是小数，类型是 `f64`。“说好糖可以切”就是 `as f64`：先换成小数，再除。剩下的 1 颗，是取余数 `%` 算出来的。

先看 JavaScript：

```js
// JavaScript —— 只有一种 number：整数除以整数，照样得到小数
const total = 250;
const count = 3;
console.log(total / count);                 // 83.33333333333333
console.log((total / count).toFixed(2));    // 83.33 —— 保留两位小数；toFixed 给出的是一个字符串
console.log(total % count);                 // 1 —— % 是取余数：250 除以 3 余 1
```

上面这段 JavaScript 代码做的事：`total`（总分）是 250，`count`（人数）是 3。`total / count` 直接算出 `83.33333333333333`。`toFixed(2)` 把它按两位小数写成文字 `83.33`。`total % count` 是取余数，250 除以 3 余 1。

Rust 这边要小心：

```rust
// Rust —— 整数相除得到整数；想要小数，先把两边换成 f64
fn main() {
    let total = 250;
    let count = 3;
    println!("{}", total / count);                    // 83 —— 两边都是整数：小数部分直接没了
    println!("{}", total as f64 / count as f64);      // 83.33333333333333 —— 先换成小数再除
    println!("{:.2}", total as f64 / count as f64);   // 83.33 —— 打印时保留两位小数
    println!("{}", total % count);                    // 1 —— % 是取余数：250 除以 3 余 1
}
```

逐行看。行号把第一行注释算进去。

- 第 3、4 行的两个变量都是整数。编译器自己定出它们的类型是 `i32`，下一节“类型推断”专门讲这件事。
- 第 5 行两个 `i32` 相除，结果也只能是 `i32`。小数部分被直接砍掉，打印 `83`。平均分就这样悄悄地算错了。
- 第 6 行先写 `total as f64` 和 `count as f64`，把两个整数都当成小数。整条算式就按小数来算，得到 `83.33333333333333`。
- 只换一边行不行？不行。小数和整数不能直接相除，编译器会报错。就是前面“整数除法和小数”那一节 `1 + 1.5` 那种错。所以两边都要先变成小数。
- 第 7 行的 `{:.2}` 让打印出来的数保留两位小数。它和 JavaScript 的 `toFixed(2)` 是一个意思。变量里的值没有变。
- 第 8 行的 `%` 也是取余数，结果是 `1`，和 JavaScript 一样。

`i32` 换成 `f64` 不会丢东西。反过来，小数换成整数就会把小数部分砍掉，前面说过 `7.9 as i32` 是 `7`。把 JavaScript 的程序改写成 Rust 的时候，要特别留意。凡是“整数除以整数，却想要小数”的地方，都得先换成小数再除。平均分、单价、百分比，都是这样。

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
> - **UTF-8**：一种把字符存成字节的通用办法。英文字母占 1 个字节，`é` 占 2 个，emoji 占 4 个。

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

Rust 的字符串没有 `[i]` 这种写法，因为要找第 `n` 个字符，得先把字节从头走一遍：`chars().nth(n)` 做的正是这件事，`for c in text.chars()` 会挨个访问每一个字符。切片（slice，取字符串的一部分）比如 `&greeting[0..3]` 是按字节切的（这里切出来是 `"hé"`，因为 `é` 占两个字节），所以切的位置必须落在字符和字符之间，否则程序会 panic。`char` 既不是“只有一个字母的字符串”，也不是一个字节：它是一个 **Unicode 标量值**——Unicode 表里一个单独、完整的字符编号，代理对拆出来的半截不算——用单引号写，单独存放时占 4 个字节。JavaScript 没有单独的字符类型：`"A"` 是一个长度为 1 的字符串。在 Rust 里，`"A"` 是 `&str`，`'A'` 是 `char`，把其中一个放到需要另一个的地方，就是编译错误（``expected `char`, found `&str` ``）。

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

### 进阶：查找和替换：整理一个邮箱地址

JavaScript 的字符串带着一大堆方法。Rust 的 `String` 和 `&str` 也有，其中不少连名字都一样。拿“整理用户填写的邮箱”当例子。

```js
// JavaScript —— 处理一个邮箱地址：去空格、变小写、查找、替换
const raw = "  Ada@Example.COM  ";
const email = raw.trim().toLowerCase();
console.log(email.includes("@"));                 // true
console.log(email.indexOf("@"));                  // 3 —— @ 在第 3 个位置（从 0 开始数）；找不到时是 -1
console.log(email.replace("example", "school"));  // ada@school.com
const id = 42;
console.log(`user-${id}@${email}`, String(id));   // user-42@ada@example.com 42 —— 数字放进文字里：自动变成文字
```

上面这段 JavaScript 代码做的事，分几步。第一步：`raw` 是用户填的邮箱，两头多了空格，`@` 后面还是大写的。`trim()` 去掉两头的空格，`toLowerCase()` 把字母全部变成小写，结果存进 `email`。接下来几行依次是：`includes("@")` 问“里面有没有 `@`”。`indexOf("@")` 找出 `@` 的位置，从 0 开始数是第 3 个，找不到时它给 `-1`。`replace` 把 `example` 换成 `school`，得到一个新字符串，`email` 自己不变。最后一行把数字 `id` 拼进文字，模板字符串和 `String(id)` 都会自动把数字变成文字。

Rust 的写法，方法名大多一样：

```rust
// Rust —— 同样的几步：方法名大多一样
fn main() {
    let raw = "  Ada@Example.COM  ";
    let email = raw.trim().to_lowercase();         // 两个方法都返回新的文字：raw 自己没有变
    println!("{}", email.contains('@'));           // true —— 找一个字符：用单引号
    println!("{:?}", email.find('@'));             // Some(3) —— 找到了：@ 从第 3 个字节开始
    println!("{}", email.replace("example", "school"));       // ada@school.com
    let id = 42;
    println!("user-{id}@{email} {}", id.to_string());         // user-42@ada@example.com 42 —— 数字放进文字里
}
```

逐行看。行号把第一行注释算进去。

- 第 3 行的 `raw` 是直接写在代码里的文字，类型是 `&str`。
- 第 4 行先 `trim()` 去掉两头的空格，再 `to_lowercase()` 全部变小写。`to_lowercase()` 造出了一段新的文字，返回的是一个 `String`，存进 `email`。`raw` 自己没有变。
- 第 5 行的 `contains` 和 JavaScript 的 `includes` 是一个意思，只是名字不一样。`'@'` 用的是单引号。它是单个字符，类型叫 `char`。`char` 只装一个字符，比如 `'@'`、`'A'`、`'中'`，占 4 个字节。
- 第 6 行的 `find('@')` 找 `@` 在哪，打印 `Some(3)`，不是一个光秃秃的 `3`。因为可能找不到，所以它把答案装在 `Option` 盒子里。找到了就是 `Some(位置)`，找不到就是 `None`。
- 第 7 行的 `replace` 和 JavaScript 一样，返回一段新文字。
- 第 8、9 行把数字 `id` 放进文字。`{id}` 是写了名字的占位符，数字可以直接填进去。后面那个 `{}` 没写名字，按顺序填后面的值。`id.to_string()` 的意思是“把 `id` 变成一段文字”。两种写法都行：数字可以直接放进占位符，也可以先变成文字再放进去。

记住三点，就不容易踩坑。

- `find` 数的是**字节**，不是字符。这段文字全是英文字母，一个字符占一个字节，所以位置和 JavaScript 数的一样。换成带重音的字母或 emoji，两边就对不上了。
- 这些方法都**不改原来的文字**。`raw` 还是 `"  Ada@Example.COM  "`。能像前面 `push_str` 那样原地修改的只有 `String`，而且变量得是 `mut` 的。
- 数字和文字之间，Rust **不会自动转换**。JavaScript 里模板字符串和 `String(id)` 随手就把数字变成了文字。Rust 里要把数字直接放进 `println!` 的占位符，或者调用 `.to_string()` 把它变成文字。`format!` 和 `println!` 一样。

反过来，文字变成数字，要用 `parse`，本章开头遮蔽的例子里见过。而且得告诉它要变成哪一种数字。假设 `text` 是一段文字。想把它变成 `i32`，有两种写法。它们是一回事，任选一种：

- 类型写在变量后面：`let n: i32 = text.parse().unwrap();`。本章开头遮蔽的例子用的是这一种。
- 用 `::<i32>` 写在 `parse` 后面：`text.parse::<i32>().unwrap()`。第 2 章的练习里用的是这一种。

***

## 进阶：这一章常见的三个错误

这一章的报错，多半出在下面三件事上。这几段是写错的代码，看它错在哪就行。想亲眼看报错，就把它换进 `hello` 项目的 `src/main.rs`，运行一次，看完再换下一段。中文注释可以不打。下面说“第 N 行”，都是按书上的代码数的，第一行注释算一行。你打了注释，行号一样。没打的话，在你的文件里减 1。第 2 章讲过，看报错只看三处：`error:` 那一行、`-->` 那一行、代码下面的箭头。下面每个错误都用这三处来读。

### 错误一：想改一个变量，却忘了写 `mut`

```rust,ignore
// Rust —— ❌ 想更新分数，可 score 没有声明成可变的
fn main() {
    let score = 95;
    score += 5;
    println!("{score}");
}
```

编译器报的错，只留重要的几行：

```text
error[E0384]: cannot assign twice to immutable variable `score`
 --> src/main.rs:4:5
  |
3 |     let score = 95;
  |         ----- first assignment to `score`
4 |     score += 5;
  |     ^^^^^^^^^^ cannot assign twice to immutable variable
help: consider making this binding mutable
```

按三处来看：

- **结论**（第一行）：`E0384`，不能给不可变的变量 `score` 赋值两次。`E0384` 是这类错误的编号，不用背。
- **地点**（第二行）：`src/main.rs:4:5`，第 4 行、第 5 个字符。数的时候，空格也算一个字符。第 4 行就是 `score += 5;` 那一行。
- **箭头**（中间几行）：`-----` 画在第 3 行的 `score` 下面。旁边的 `first assignment` 是说“第一次赋值在这里”。`^^^^^^^^^^` 指着第 4 行出事的地方。

有的报错后面还会多一行 `help:`（帮助）。这一行是编译器给的改法，意思是“把这个变量改成可变的”。照做：把 `let score = 95;` 那一行改成 `let mut score = 95;`。`mut` 一加，程序就打印 `100`。以后看到 `E0384`，先找箭头指着的那一行，再看 `help` 里建议的写法。

### 错误二：整数和小数直接放在一起算

```rust,ignore
// Rust —— ❌ 件数是整数，单价是小数：两种类型不能直接相乘
fn main() {
    let count = 3;
    let price = 1.5;
    let total = count * price;
    println!("{:.2}", total);
}
```

```text
error[E0277]: cannot multiply `{integer}` by `{float}`
 --> src/main.rs:5:23
  |
5 |     let total = count * price;
  |                       ^ no implementation for `{integer} * {float}`
```

按三处来看：

- **结论**（第一行）：`E0277`，整数不能乘小数。编译器把“某一个整数类型”写成 `{integer}`，把“某一个小数类型”写成 `{float}`。
- **地点**（第二行）：第 5 行、第 23 个字符。
- **箭头**（最后两行）：指着两个数中间的乘号 `*`。底下那句 `no implementation` 是在说：Rust 没有“整数乘小数”这种运算。

真实报错的后面还有一大串 `help`，列的是别的能做乘法的类型，现在不用看。改法是先把整数换成小数，用前面“算平均分”那一节的 `as f64`：

```rust
// Rust —— ✅ 先把整数换成小数，再相乘
fn main() {
    let count = 3;
    let price = 1.5;
    let total = count as f64 * price;
    println!("{:.2}", total);   // 4.50
}
```

把 `count` 换成小数以后，算式就按小数来算，打印 `4.50`。另一种改法是一开始就把 `count` 写成小数：`let count = 3.0;`。在 JavaScript 里，`3 * 1.5` 是可以的，所以这个坑很常见。同样的道理，两种不同的整数也不能直接相加，要先换成同一种。看一段能运行的代码：

```rust
// Rust —— ✅ u8 和 i32 相加：先换成同一种
fn main() {
    let a: u8 = 200;                 // a 是 u8，只能装 0 到 255 的整数
    let b = 1;                       // b 是 i32
    println!("{}", a as i32 + b);    // 201
}
```

- 第 3 行声明 `a`。数字 `200` 自己不会说是哪种整数，Rust 默认当成 `i32`。想让它是 `u8`，就要写 `: u8`。`u8` 只能装 0 到 255 的整数。
- 第 4 行声明 `b`，是 `i32`。第 5 行把 `a` 换成 `i32` 再相加，两边一样了，打印 `201`。直接写 `a + b` 是编译不过的。

### 错误三：文字和数字相加

```rust,ignore
// Rust —— ❌ 文字和数字不能直接相加
fn main() {
    let age = 17;
    let message = "I am " + age;
    println!("{message}");
}
```

```text
error[E0369]: cannot add `{integer}` to `&str`
 --> src/main.rs:4:27
  |
4 |     let message = "I am " + age;
  |                   ------- ^ --- {integer}
  |                   |
  |                   &str
```

按三处来看：

- **结论**（第一行）：`E0369`，整数不能加到一段文字上。
- **地点**（第二行）：第 4 行、第 27 个字符。
- **箭头**（最后四行）：`-------` 指着左边的 `"I am "`，它是 `&str`，也就是文字。`^` 指着中间的加号。`---` 指着右边的 `age`，它是整数。编译器把两边各是什么类型都列给你看了。

在 JavaScript 里，`"I am " + age` 会悄悄把数字变成文字，得到 `I am 17`。Rust 不替你做这种转换。前面“进阶：查找和替换”那一节说过：数字进文字，直接把它放进占位符：

```rust
// Rust —— ✅ 数字放进文字，用 format!
fn main() {
    let age = 17;
    let message = format!("I am {age}");
    println!("{message}");   // I am 17
}
```

三段都试完，把 `hello` 项目改回去。`src/main.rs` 的内容换成下面三行：

```rust
fn main() {
    println!("Hello, world!");
}
```

运行一次，应该打印 `Hello, world!`。

***

## 进阶（选读）：为什么 `0.1 + 0.2` 不等于 `0.3`

这一节有点难。第一遍读不懂可以先跳过，不影响后面的章节。

前面说过 `0.1 + 0.2` 不等于 `0.3`。这不是 Rust 的毛病，也不是 JavaScript 的毛病。是“小数在电脑里怎么存”决定的。

> **💡 生活比喻**
> 把三分之一写成小数，是 `0.3333…`。为什么写不完？小数的每一位是一个格子：十分之一、百分之一、千分之一……用这些格子去拼三分之一，怎么拼都还差一点，只能一直拼下去。纸只有那么长，只能写到某一位就截掉，比如记成 `0.3333`。这个数和三分之一差了一点点。拿它乘 3，得到 `0.9999`，不是 1。
>
> 电脑存小数，用的是另一套格子，叫二进制：二分之一、四分之一、八分之一、十六分之一……十分之一（`0.1`）用这套格子去拼，就像三分之一用上面那套格子去拼一样，怎么拼都还差一点，只能一直拼下去。电脑也只能写到某一格就截掉。所以 `0.1` 和 `0.2` 存进电脑的时候，就已经各差了一点点。
>
> 对应到程序里：纸是 `f64`，它只有 64 位，写不下无限多位。`f64` 和 JavaScript 的 `number` 是同一种，用的是同一套格子。截掉以后差的那一点点，就是误差。`0.3` 自己存进去也差一点点。可是加起来的误差，和 `0.3` 自己的误差不一样。误差本身也是很小很小的数。`0.1` 的误差加上 `0.2` 的误差，是另算出来的一个数。`0.3` 的误差是它自己截下来的一点。三个各走各的，正好一样的机会很小。所以用 `==` 比出来是 `false`。

JavaScript 和 Rust 的表现一模一样：

```js
// JavaScript —— 0.1 + 0.2 不等于 0.3；算钱改用整数
const price = 0.1;
const tax = 0.2;
const sum = price + tax;
console.log(sum, sum === 0.3);                      // 0.30000000000000004 false
console.log(1.15 * 100);                            // 114.99999999999999 —— 乘以 100 也不能全靠它
const cents = Math.round(price * 100) + Math.round(tax * 100);   // 办法：钱按“分”记，用整数算
console.log(cents, (cents / 100).toFixed(2));       // 30 0.30
```

上面这段 JavaScript 代码做的事：`price`（单价）是 `0.1`，`tax`（税）是 `0.2`。两个加起来却不是 `0.3`，而是 `0.30000000000000004`。JavaScript 的 `===` 是在问“相等吗”，相当于 Rust 的 `==`。所以答案是 `false`。中间那一行还提醒你：`1.15 * 100` 也不是正好 `115`，而是 `114.99999999999999`。最后两行是办法：钱按“分”记，用整数算。先用 `Math.round(price * 100)` 把 0.1 元四舍五入成 10 分。再相加，得到 `30` 分。打印的时候才换回元。

Rust 也一样：

```rust
// Rust —— f64 和 number 是同一种小数：毛病一样，办法也一样
fn main() {
    let sum = 0.1 + 0.2;
    println!("{}", sum == 0.3);                                 // false —— Rust 也一样不准
    println!("{}", 1.15 * 100.0);                               // 114.99999999999999 —— 所以先 round，再换成整数
    let price: f64 = 0.1;
    let tax: f64 = 0.2;
    let cents = (price * 100.0).round() as i32 + (tax * 100.0).round() as i32;   // 办法：钱按“分”记
    println!("{cents} {:.2}", cents as f64 / 100.0);            // 30 0.30
}
```

逐行看。行号把第一行注释算进去。

- 第 3 行把 `0.1 + 0.2` 存进 `sum`。这里没写类型，Rust 自己认得出来它是小数。
- 第 4 行问“等于 0.3 吗”，答案是 `false`。Rust 也一样不准。
- 第 5 行和 JavaScript 那一行一样，只是 `100` 写成了 `100.0`。小数不能直接乘整数，前面讲过。它打印 `114.99999999999999`。所以换成整数之前，要先 `.round()` 四舍五入。直接 `as i32` 会把小数部分砍掉，`114.99999999999999` 就变成了 `114`，不是 `115`。
- 第 6、7 行冒号后面的 `f64` 是直接写出类型，和前面遮蔽那一节的 `let price: f64` 是同一种写法。这两处必须写。后面要对它们用 `.round()`。光看 `0.1`，Rust 定不下 `price` 的确切类型，就不肯让它用 `.round()`。写上 `: f64` 就定下来了。不写就报错。
- 第 8 行是办法。`(price * 100.0).round()` 把 0.1 元变成 10 分。`as i32` 把它换成整数。两样加起来，`cents` 是 `30`。
- 第 9 行打印。`cents as f64 / 100.0` 把分换回元。`{:.2}` 让它保留两位小数，打印 `0.30`。

所以记住两条。小数别用 `==` 比较：两个算出来的小数各自都可能带误差。钱别用小数存和算：按“分”这样的整数记，显示的时候才换成元。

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

上面这段 Rust 代码做的事：`price` 是 `1.5`；`pair` 是一个元组，把 `"milk"` 和 `1.5` 捆在一起。第一行里的 `{price}` 被变量 `price` 的值替换，`{:.2}` 被后面的 `price` 替换并保留两位小数，所以打印 `Price: 1.5, or 1.50`。用 `{}` 打印 `pair` 是编译不过的；换成 `{:?}` 就可以，打印 `("milk", 1.5)`。`dbg!(price * 4.0)` 会先把它算出来的值报到标准错误，再把这个值原样交回去，交给 `println!` 打印，所以这里打印出 `6`。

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
<summary><strong>🏋️ 练习：给灰度图调亮度</strong>（点击展开）</summary>

**挑战**：图片在电脑里是一个一个的点。每个点有一个数，表示它有多亮：0 最黑，255 最白。一张黑白图片，就是许许多多这样的数。调亮的时候如果直接用 `+`，一旦超过 255 就出事。调试构建里，程序当场 panic。发布构建里，它会悄悄回绕，亮灰色反而变成暗灰色。请用这一章的方法，写出永远不出错的调亮度的函数。

1. 先打开终端。打开开始菜单，输入 `PowerShell`，按回车，第 2 章讲过。
2. 看一眼提示符。提示符是终端最后那一行以 `PS` 开头的内容。如果它的最后是某个项目的名字，比如 `hello` 或 `add`，先输入 `cd ..`，回到上一级文件夹。
3. 输入 `cargo new gray` 创建项目，再输入 `cd gray` 进入它。进入以后，提示符的最后是 `gray` 就对了。不是的话，用文件资源管理器打开 `gray` 文件夹，在地址栏输入 `powershell`，按回车。下面的命令都在这个窗口里运行。
4. 抄代码之前，先把输入法切到英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。中文输入法打出来的括号、引号、分号，电脑不认。
5. 先认识一个类型名。`u8` 的 `u` 是 unsigned（不带正负号）。`u` 开头的类型只装 0 和正数，不从负数数起。`u8` 用 8 个小格子记数，每个格子记 0 或 1。8 个格子一共能记 2×2×2×2×2×2×2×2 = 256 个不同的数。因为从 0 数起，这些数是 0 到 255，正好拿来记亮暗。
6. 骨架里还有两样东西。`bool` 是只装 `true` 或 `false` 的类型。`-> bool` 写在参数括号的后面，它是说“这个函数返回一个 `true` 或 `false`”。函数最后一行不写分号，这一行的值就是函数返回的结果。第 4 章会细讲。
7. 把 `src/main.rs` 换成下面的骨架。骨架里的中文注释可以不打。把两处 `/*  */` 换成真正的代码。`/*  */` 平时是注释的写法。这里把它当成留给你的空位：整个删掉，把代码写在那里。

```rust,ignore
fn brighten(gray: u8, by: u8) -> u8 {
    gray/*  */   // ① 把 gray 加上 by；最亮停在 255
}
fn can_brighten(gray: u8, by: u8) -> bool {
    gray/*  */   // ② 带检查地加上 by，再看有没有结果
}

fn main() {
    println!("{} {}", brighten(200, 100), brighten(200, 55));          // 255 255
    println!("{} {}", can_brighten(200, 100), can_brighten(200, 55));  // false true
    println!("{}", 200_u8.wrapping_add(100));                          // 44
}
```

8. 提示。① 想想“杯子装不下会怎样”那一节里，“倒到杯口就停”用的是哪个方法。把它写成 `gray.` 加上方法名，括号里写 `by`。② 再想想那一节里，“先问再倒”用的是哪个方法。照 ① 的样子写。最后在后面接上 `.is_some()`，它是在问“盒子里有数吗”。另外，骨架里的 `200_u8` 是在数字后面直接写出类型。同一行后面的 `wrapping_add` 要知道是哪种整数类型，所以必须写。
9. 运行 `cargo run`。应该打印三行：`255 255`、`false true`、`44`。最后一行就是回绕。200 加 100 本该是 300。`u8` 最多到 255。255 再加 1 就翻回 0，所以翻回去相当于减 256：300 − 256 = 44。

<details>
<summary>🔑 参考答案</summary>

```rust
fn brighten(gray: u8, by: u8) -> u8 {
    gray.saturating_add(by)   // 把 gray 加上 by；最亮停在 255
}
fn can_brighten(gray: u8, by: u8) -> bool {
    gray.checked_add(by).is_some()   // 带检查地加上 by，再看有没有结果
}

fn main() {
    println!("{} {}", brighten(200, 100), brighten(200, 55));          // 255 255
    println!("{} {}", can_brighten(200, 100), can_brighten(200, 55));  // false true
    println!("{}", 200_u8.wrapping_add(100));                          // 44
}
```

**关键要点**：有上限的值，用 `saturating_…`，到顶就停住。想自己处理“装不下”的情况，用 `checked_…`，它把“成功还是失败”明明白白地交到你手上。减法也有同样的一对：`saturating_sub`、`checked_sub`。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：用“分”记账</strong>（点击展开）</summary>

**挑战**：一个收银程序内部一律用“分”来记账，打印时才换成“元”。这样算出来的钱，永远不会有 `0.1 + 0.2` 那样的误差。小票的一行长这样：`milk x2 = 3.00 yuan`。

1. 终端还开着就用它，没开就照上一题第 1 步打开。抄代码之前，确认输入法是英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。
2. 看一眼提示符。如果它的最后是 `gray`（或别的项目名），先输入 `cd ..`，回到上一级文件夹。然后用 `cargo new receipt` 创建项目，再 `cd receipt` 进入它。进入以后，提示符的最后是 `receipt` 就对了。不是的话，用文件资源管理器打开 `receipt` 文件夹，在地址栏输入 `powershell`，按回车。
3. 先认识一个类型名。`u32` 和 `u8` 一样，`u` 开头，只装 0 和正数。它用 32 个格子，最大 4294967295。以分为单位的钱（比如 300 分）不会是负数，所以这里用它，不用前面讲的 `i32`。`-> String` 写在参数括号的后面，它是说“这个函数返回一段 `String` 文字”。
4. 把 `src/main.rs` 换成下面的骨架。骨架里的中文注释可以不打。把两处 `/*  */` 换成真正的代码。`/*  */` 平时是注释的写法。这里把它当成留给你的空位：整个删掉，把代码写在那里。

```rust,ignore
fn receipt(name: &str, price: u32, quantity: u32) -> String {   // price 是单价，quantity 是数量
    let subtotal = /*  */;   // ① 小计 subtotal：单价乘数量，单位是“分”
    /*  */                   // ② 返回一行小票；这一行末尾不要加分号
}

fn main() {
    println!("{}", receipt("milk", 150, 2));     // milk x2 = 3.00 yuan
    println!("{}", receipt("bread", 250, 1));    // bread x1 = 2.50 yuan
    println!("{}", receipt("egg", 30, 6));       // egg x6 = 1.80 yuan
    let total = 150 * 2 + 250 * 1 + 30 * 6;      // 总计，单位是“分”
    println!("total = {:.2} yuan", total as f64 / 100.0);   // total = 7.30 yuan
}
```

5. 提示。① 小计等于单价乘数量。看看括号里两个参数的名字，自己写出这个乘法。② 用 `format!` 拼一行小票。引号里的占位符照着注释写：`{name} x{quantity} = {:.2} yuan`。`{name}` 和 `{quantity}` 写了名字，会自己去找同名的变量，不用你再交。逗号后面只交一个值：换成元的小计。先把小计看成小数（300 变成 300.0），再除以 `100.0` 得到元。一定要写 `100.0`，写成 `100` 会报错，前面“算平均分”讲过。把整数看成小数的写法，想想那一节是怎么写的。
6. 第 ② 行末尾不要加分号。加了分号再运行，会编译不过。报错的关键一行是 `error[E0308]: mismatched types`（类型对不上）。报错里还有 ``expected `String`, found `()` `` 一句。意思是：要的是一段文字，返回的却是空的。把分号删掉就好了。`E0308` 是“类型对不上”这一大类错误的编号。前面把整数换成文字，报的是它。这里多了分号，报的也是它。
7. 运行 `cargo run`。应该打印四行：`milk x2 = 3.00 yuan`、`bread x1 = 2.50 yuan`、`egg x6 = 1.80 yuan`、`total = 7.30 yuan`。

<details>
<summary>🔑 参考答案</summary>

```rust
fn receipt(name: &str, price: u32, quantity: u32) -> String {   // price 是单价，quantity 是数量
    let subtotal = price * quantity;   // 小计 subtotal，单位是“分”
    format!("{name} x{quantity} = {:.2} yuan", subtotal as f64 / 100.0)
}

fn main() {
    println!("{}", receipt("milk", 150, 2));     // milk x2 = 3.00 yuan
    println!("{}", receipt("bread", 250, 1));    // bread x1 = 2.50 yuan
    println!("{}", receipt("egg", 30, 6));       // egg x6 = 1.80 yuan
    let total = 150 * 2 + 250 * 1 + 30 * 6;      // 总计，单位是“分”
    println!("total = {:.2} yuan", total as f64 / 100.0);   // total = 7.30 yuan
}
```

**关键要点**：把钱记成整数（分），小数误差就无处可藏。算小计、算总计都是整数运算，不会存不准。只有到最后显示时，才用 `as f64 / 100.0` 换成元。这一步是先变成小数再除，不是整数除法，所以小数部分不会被砍掉。提醒一句，整数也会溢出：`u32` 最多装 4294967295 分，大约 4295 万元。要记更大的数目，换用 `u64`。它和 `u32` 一样只装不是负数的整数，只是更宽。

</details>
</details>

***
