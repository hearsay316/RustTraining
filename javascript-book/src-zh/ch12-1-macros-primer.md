## 宏入门

> **你将学到什么：** 宏是什么，怎样靠名字后面的 `!` 认出它；怎样用 `macro_rules!` 写一个小宏（片段，比如 `$x:expr`；重复，写成 `$( … ),*`）；`#[derive(Debug, Clone, PartialEq)]`、`#[tokio::main]` 和 `#[cfg(test)]` 各是干什么的；还有怎样使用 `dbg!()`。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **宏（macro）**：会写代码的代码。它像一枚印章，在程序运行之前替你“盖”出一段一模一样的代码。名字后面带 `!` 的，比如 `println!`，都是宏。
> - **编译期（compile time）**：程序还没跑、编译器正在检查和翻译代码的那段时间，像做饭前看菜谱。宏就在这段时间里干活。
> - **运行时（run time）**：程序真正跑起来的时候，像真正开火炒菜。
> - **`macro_rules!`**：Rust 自带的工具，用来写最简单的一种宏。你告诉它“什么样的写法算合格”和“合格以后换成什么代码”。
> - **片段（fragment）**：“什么样的写法算合格”里留出来的空位。`$x:expr` 的意思是“这里填任何一个表达式都行，先替它取名叫 `$x`”。表达式就是能算出一个值的写法，比如 `3`。
> - **重复（repetition）**：这样的空位可以不止一个。写成 `$( … ),*`，意思是“括号里的东西可以出现零次或多次，中间用逗号隔开”。
> - **派生宏（derive macro）**：写在结构体上方、以 `#[derive(…)]` 开头的标记。它让编译器替这个结构体自动写出几种现成的功能。
> - **属性宏（attribute macro）**：另一种宏，写成 `#[某个名字]`，放在一段代码的上方，会把下面那一段代码整个改写成别的样子。`#[tokio::main]` 就是一个属性宏。
> - **条件编译（conditional compilation）**：一段代码要不要编进程序，在编译的时候就定下来。`#[cfg(test)]` 的意思是“下面这段只在构建测试时才编进程序”。
> - **`dbg!()`**：调试用的宏。调试就是找程序里的毛病。它把一个表达式的位置、写法和值都打印出来，再把值原样还给你。

从第 2 章写第一行 `println!` 开始，你其实一直在用宏。这一章讲清三件事：宏是什么，Rust 为什么要有宏，以及怎样自己写一个小宏。

> **💡 生活比喻**
> 一枚印章上刻好了一句话。十张表格的同一个位置都要写这句话时，你不用亲手抄十遍，在十处各盖一下就行。盖出来的每一段一模一样，而且是在表格定稿之前盖好的。
>
> 对应到程序里：印章是宏，比如 `println!`；你写下 `println!(…)` 的地方，就是“盖一下”的位置；盖章发生在编译期，也就是程序还没跑的时候。盖出来的那段真正的代码，等到运行时才执行。

## Rust 为什么要有宏

> **📖 名词解释**（JavaScript 一侧的几种工具）
> - **装饰器（decorator）**：TypeScript 里写在一段代码上方、以 `@` 开头的标记。它其实是一个函数，程序运行到“定义这个类”的那一刻会自动调用它，所以一个库可以借它给类记下一些信息，或者改动这个类。
> - **生成代码（code generation）**：让工具替你写代码。比如 `prisma generate` 这条命令，会读一份描述数据库的清单文件（schema 文件），写出一个带类型提示的数据库客户端。
> - **转换器（transformer）**：TypeScript 编译器的一类插件。编译器翻译你的代码时，可以先请它把代码的结构改写一遍。
> - **反射（reflection）**：程序跑起来以后，还能查看一个值“里面有哪些字段、是什么类型”。JavaScript 有这种本领，Rust 几乎没有。
> - **序列化（serialise）**：把数据打包成文字或字节，方便保存和传输，比如把一个对象变成 JSON 文字。
> - **声明式宏（declarative macro）**：用 `macro_rules!` 写的宏，靠“什么样的写法算合格”来描述它。
> - **过程宏（procedural macro）**：真正的 Rust 函数，由编译器在构建你的程序时调用。派生宏、属性宏和类函数宏（function-like macro）都属于过程宏。

在 JavaScript 的世界里，有好几种工具会替你写代码。TypeScript 的装饰器，比如 Angular 框架的 `@Injectable()`，是一个函数，程序运行到定义类的那一刻，它就会运行，所以一个库可以给类贴上信息，或者改动这个类。`prisma generate` 这样的代码生成器，会在任何东西被编译之前，照着一份描述数据库的清单文件（schema 文件），写出一个带类型提示的数据库客户端。TypeScript 的转换器则在代码被编译时，改写代码的“语法树”（把代码拆成一个个零件以后，它们组成的那棵结构树）。

Rust 把这些活儿全交给了编译器——也只能这样，因为 Rust 几乎没有**运行时反射**：程序运行时，没有任何函数能看到一个值的内部，除非编译器当初就认识这种类型，并且为它准备好了代码。JavaScript 不用谁告诉它，就能打印、复制、序列化对象；Rust 必须提前给每一个结构体生成好这些代码。替你生成代码的工具就是**宏**：它自己也是一段代码，在程序编译时运行，写出以后才运行的代码。Rust 的宏有两种：

- **声明式宏**用 `macro_rules!` 写，用“什么样的写法算合格”来描述它接受的代码。`println!`、`format!`、`vec!` 和 `dbg!` 都是标准库（Rust 自带的那一批工具）里的声明式宏。
- **过程宏**是 Rust 函数，编译器在构建你的程序时运行它们：派生宏比如 `#[derive(Debug)]`，属性宏比如 `#[tokio::main]`，还有类函数宏，比如 `serde_json::json!`。

***

## 认出宏：名字后面的 `!`

> **📖 名词解释**（打印里的两个词）
> - **格式字符串（format string）**：带空位的字符串模板。`"{} items"` 里的 `{}` 是空位，打印时会被后面的值填上。
> - **占位符（placeholder）**：就是上面说的空位 `{}`。第 3 章讲过 `{name}` 和 `{:?}`，它们也是占位符。

声明式宏调用起来像函数，只是名字后面紧跟一个 `!`。

```js
// JavaScript —— console.log 想接收几个参数都可以；后面两行分别造出一个字符串和一个数组
console.log("Price:", 1.5, "for", "milk");   // Price: 1.5 for milk
const text = `${3} items`;
const list = [1, 2, 3];
```

```rust
// Rust —— ! 表示这是一个宏：println!、format! 和 vec! 都不是函数
fn main() {
    println!("Price: {} for {}", 1.5, "milk");   // Price: 1.5 for milk —— 想接收几个参数都可以
    let text = format!("{} items", 3);           // 得到一个 String："3 items"
    let list = vec![1, 2, 3];                   // 这一行会被换成“造出一个装着三个元素的 Vec”的代码
    println!("{text}: {:?}", list);              // 3 items: [1, 2, 3]
    // println("Price: {} for {}", 1.5, "milk");   // ❌ error[E0423]: cannot find function `println` in this scope（找不到名叫 println 的函数）
    // println!("{} {}", 3);   // ❌ error: 2 positional arguments in format string, but there is 1 argument（格式字符串里有 2 个占位符，却只给了 1 个参数）
}
```

上面这段 JavaScript 代码做的事：`console.log` 是 JavaScript 里负责打印的函数。括号里用逗号隔开的几个值，它会挨个打印在同一行，中间空一格，所以输出是 `Price: 1.5 for milk`。接着两行各造出一个值：`` `${3} items` `` 是模板字符串，外面用反引号包起来，`${3}` 的意思是“把 3 放在这里”，所以 `text` 是字符串 `"3 items"`；`[1, 2, 3]` 是一个装着三个数的数组，交给变量 `list`。

Rust 这边，三个带 `!` 的名字都是宏。`println!` 的 `"Price: {} for {}"` 是格式字符串，两个 `{}` 由后面的 `1.5` 和 `"milk"` 依次填上。`format!` 不打印，它把拼好的字符串作为一个 `String` 交给 `text`。`vec![1, 2, 3]` 会被换成一段代码，造出一个装着三个元素的 `Vec`（可以增减的数组）。`println!("{text}: {:?}", list)` 这一行里，`{text}` 填变量 `text` 的值，`{:?}` 用第 3 章讲的 Debug 格式打印整个 `Vec`，所以打印 `3 items: [1, 2, 3]`。两条 ❌ 行只能放在注释里：少了 `!`，编译器会去找一个叫 `println` 的函数，找不到，报 `E0423`；格式字符串里有两个 `{}`，却只给了一个值，同样编译不过。

它们是宏而不是函数，原因有两个。第一，Rust 里没有哪个函数能想接收几个参数就接收几个。第二，`println!` 在编译时就核对格式字符串和参数：有 `{}` 却没有对应的值，是错误；有值却没有对应的 `{}`，也是错误（`error: argument never used`，意思是“有一个参数没用上”）。

***

## 用 `macro_rules!` 写一个宏

> **📖 名词解释**（写宏要认识的几个词）
> - **规则（rule）**：宏定义里的一条，写成 `(pattern) => { replacement }`。`pattern` 是“什么样的写法算合格”，`replacement` 是“合格以后换成什么”。
> - **表达式（expression）**：能算出一个值的写法，比如 `3`、`price` 或者 `1 + 2`。
> - **类型（type）**：一个值的种类，比如 `i32`（整数）或者 `String`（字符串）。
> - **标识符（identifier）**：你给东西起的名字，比如变量名 `sum`。

你很少需要自己写宏。真要写的时候，通常是为了找回一个 JavaScript 有、Rust 没有的便利：

```js
// JavaScript —— 剩余参数：一个函数，想传几个参数都可以
function total(...numbers) {
  return numbers.reduce((sum, n) => sum + n, 0);
}
console.log(total(4, 1, 9, 3));     // 17
```

```rust
// Rust —— 没有函数能做到这件事；宏给每个参数写出一行代码
macro_rules! total {
    ( $( $x:expr ),* ) => {{
        let mut sum = 0;
        $( sum += $x; )*
        sum
    }};
}

fn main() {
    println!("{}", total!(4, 1, 9, 3));     // 17
}
```

上面这段 JavaScript 代码做的事：函数名后面括号里的 `...numbers` 叫剩余参数，意思是“传进来几个参数都行，把它们全部收进一个叫 `numbers` 的数组里”。`numbers.reduce(…)` 把这个数组累计成一个数：从起点 `0` 开始，把数组里的数一个一个加到合计 `sum` 上。`(sum, n) => sum + n` 是一个箭头函数，意思是“拿前面的合计和当前的数，返回两者之和”。所以结果是 `4 + 1 + 9 + 3`，也就是 `17`。

Rust 这边没有函数能做到这件事，所以改用宏。`macro_rules! total { … }` 定义了一个叫 `total` 的宏。调用 `total!(4, 1, 9, 3)` 时，编译器按照它的规则，把这一处调用换成一段真正的代码：先写 `let mut sum = 0;`，再给每个参数各写一行 `sum += …;`，最后交出 `sum`。所以打印 `17`。

一个宏的定义是一张规则清单，每条规则写成 `(pattern) => { replacement }`，末尾带一个 `;`。上面这条规则里有四样东西：

- `$x:expr` 是一个**片段**：“任何一个表达式；先叫它 `$x`”。别的片段种类还有 `$name:ident`（一个名字）、`$t:ty`（一个类型）和 `$l:literal`（直接写出来的值，比如 `3`）。
- `$( … ),*` 是一个**重复**：“里面的东西出现零次或多次，中间用逗号隔开”。写成 `+` 就是“一次或多次”。
- 在替换内容里，`$( sum += $x; )*` 把它括着的部分按参数的个数重复几遍，每一遍把 `$x` 换成那个参数。对 `total!(4, 1, 9, 3)` 来说，编译器写出的就是 `sum += 4;`、`sum += 1;` 等等。
- `{{ … }}` 是一个代码块，所以这个宏会产出一个值：块里的最后一行 `sum`，和第 4 章讲的一样。花括号写成两层，是因为外面那一层属于规则本身。

编译器按顺序试每一条规则，哪一条先和这次调用对得上，就用哪一条，就像 `match` 用第一条对得上的分支那样。一条都对不上的调用是编译错误：`total!(4; 1)` 会得到 ``no rules expected `;` ``（没有哪条规则预料到分号）。末尾多一个逗号同样对不上；想接受它，就在重复的后面加上 `$(,)?`，表示一个可有可无的逗号。

一个宏只能在定义它的那个文件里用，而且只能在定义之后用。想在另一个文件里用它，就在 `macro_rules!` 的上方写 `#[macro_export]`，再在那个文件里写 `use crate::total;`（见 [第 8 章 — crate 和模块](ch08-crates-and-modules.md)）。想看一个宏到底生成了什么代码，可以用 `cargo expand`（见 [第 16.2 章 — Rust 工具生态](ch16-2-rust-tooling-ecosystem.md)）。

***

## 派生宏：Rust 里的装饰器

> **📖 名词解释**
> - **派生（derive）**：让编译器替一个结构体自动实现某个 trait（能力清单）。写法是在结构体上方加 `#[derive(…)]`。
> - **属性（attribute）**：用 `#[…]` 写成、附在它下面那一段代码上的标记。`#[derive(…)]` 和 `#[tokio::main]` 是宏，`#[cfg(test)]` 不是。
> - **作用域（scope）**：一个名字在哪些地方能被找到。“在作用域里”就是“在这里叫得出这个名字”。

你用得最多的宏是**派生宏**。它是 Rust 里最接近装饰器的东西。

> **💡 生活比喻**
> 一张表格交上去之前，你在它上方贴了一张便条：“请给这张表配好打印、复印、比较这三样功能”。收表的人照着便条，把对应的三份说明附在表格后面，表格本身一个字没改。
>
> 对应到程序里：表格是结构体，这里是 `User`；便条是它上方的 `#[derive(Debug, Clone, PartialEq)]`；收表的人是编译器；附上的三份说明是它生成的三段代码，分别管打印、复制和比较。

```ts
// TypeScript —— 装饰器是一个函数，定义类的时候会被调用
function sealed(constructor: Function) {
  Object.seal(constructor);
}

@sealed
class User {}

console.log(Object.isSealed(User));    // true —— sealed() 已经运行过了
```

```rust
// Rust —— 派生是写在结构体上方的一个属性；编译器替这个结构体写代码
#[derive(Debug, Clone, PartialEq)]
struct User {
    id: u32,
    name: String,
}

fn main() {
    let user = User { id: 1, name: String::from("Ada") };
    println!("{:?}", user);         // Debug：User { id: 1, name: "Ada" }
    let copy = user.clone();        // Clone：一份独立的副本
    println!("{}", user == copy);   // true —— PartialEq 一个字段一个字段地比较
    // println!("{}", user);        // ❌ error[E0277]: `User` doesn't implement `std::fmt::Display`（User 还没有实现 Display 这个 trait）
}
```

上面这段 TypeScript 代码做的事：`sealed` 是一个普通函数，它把传进来的东西“封存”起来。一个东西被封存以后，不能再添加新属性，也删不掉已有的属性。上面的 `class User {}` 定义了一个类（class），类可以想成一张用来造东西的模板。把 `sealed` 写在它的上方、前面加上 `@`，就是给 `User` 这个类加了一个装饰器。JavaScript 运行到“定义 `User` 类”的那一刻，会自动调用 `sealed`，把刚定义好的类交给它。所以最后一句问“`User` 被封存了吗”，打印出来是 `true`。

Rust 这边，`#[derive(Debug, Clone, PartialEq)]` 让编译器替 `User` 写出三段代码：`Debug` 管打印，所以 `{:?}` 能打印出 `User { id: 1, name: "Ada" }`；`Clone` 管 `.clone()`，做出一份独立的副本；`PartialEq` 管 `==`，它一个字段一个字段地比较，所以 `user == copy` 是 `true`。最后那条 ❌ 行只能放在注释里：`User` 没有 `Display`（第 3 章讲的 `{}` 格式），用 `{}` 打印它是编译错误 `E0277`。

两者都是写在类型上方的一个短标记，都作用于它下面的类型。区别在于*什么时候*运行。`sealed` 是一个普通函数：JavaScript 在运行时调用它，也就是定义类的那一刻。`#[derive(…)]` 是一个**过程宏**：编译器在编译时调用它，把 `User` 的定义——名字和各个字段——交给它，再把它返回的代码接在结构体后面。对 `Debug` 来说，返回的是一个 `impl Debug for User` 代码块（第 10 章讲过 `impl … for …` 的写法），里面的函数负责打印 `User` 和每一个字段，`{:?}` 打印出来的就是它写出的内容；对 `PartialEq` 来说，返回的是一个字段一个字段比较的 `==`。

JavaScript 打印、复制对象都不需要加标记，因为它的运行时能看到对象内部。比较则不一样：两个对象用 `===` 比较，只是问“它们是不是同一个对象”。在 Rust 里，每个结构体自带自己的代码，派生宏让你不必亲手去写。派生有一个前提：结构体的每个字段都实现了这个 trait；而且派生宏本身要在作用域里。标准库的派生宏随时都在；serde 的 `Serialize` 要你自己带进作用域：写成 `#[derive(serde::Serialize)]`，在括号里写明它来自 `serde`；或者先写一行 `use serde::Serialize;`。别的 crate 里的派生宏干的是同样的活儿：clap 的 `#[derive(Parser)]`（第 2 章）写出“根据命令行参数填好你的结构体”的代码；serde 的 `Serialize` 和 `Deserialize` 在 [第 15.1 章 — JS 开发者必备的 crate](ch15-1-essential-crates-for-javascript-developers.md) 里有讲。

### 属性宏和类函数宏

派生宏让结构体保持原样，只在它后面添代码。**属性宏**则把下面那一段代码整个改写——JavaScript 没有哪种语言功能能这样改写你的代码：

```rust
// Rust —— 一个属性宏：tokio 把 main 改写成“先启动运行时”的代码（见第 13.1 章）
#[tokio::main]
async fn main() {
    println!("Hello from an async main");
}
```

这段代码运行时只打印一行 `Hello from an async main`。`async fn main` 里的 `println!` 本身没变，变的是外面这一层。`#[tokio::main]` 把 `async fn main` 变成一个普通的 `main`：它先启动 tokio 的运行时（runtime，可以想成催单的服务台，负责推动异步任务一步步往前走），再让 `async` 的函数体在里面运行。`async` 表示“异步”：发起一件事以后不站在原地干等，等有了结果再回来处理。关于 `async`，见 [第 13.1 章 — 异步编程：Promise 与 Future](ch13-1-promises-vs-futures.md)。**类函数宏**比如 `serde_json::json!(…)`，调用起来和 `macro_rules!` 写的宏一样，只是它用一个 Rust 函数写成。写过程宏属于进阶内容，这本书不讲；去哪里学，见 [第 16.1 章 — 学习路线和资源](ch16-1-learning-path-and-resources.md)。并不是每个属性都是宏：下一节的 `#[cfg(test)]` 就是编译器自己处理的一条指令。

***

## 条件编译：`#[cfg(test)]`

> **📖 名词解释**
> - **模块（module）**：把一段代码圈起来并起个名字的一块区域，用 `mod 名字 { … }` 写。第 8 章细讲。
> - **测试运行器（test runner）**：负责找出测试、运行它们并报告结果的工具，JavaScript 里常用 Jest 或 Vitest。
> - **测试（test）**：一小段用来检查“某个函数算得对不对”的代码。

> **💡 生活比喻**
> 一本练习册印两个版本：学生版和教师版。教师版多印了一页答案。学生版不是把答案涂黑，而是印刷的时候根本没印这一页——翻开学生版，你怎么找也找不到它。
>
> 对应到程序里：印刷是编译；两个版本是两种构建，`cargo test` 印的是“教师版”，`cargo run` 和 `cargo build` 印的是“学生版”；答案页是 `mod tests { … }` 这个模块；`#[cfg(test)]` 就是“这一页只印进教师版”的标记。

JavaScript 没有条件编译：测试写在单独的文件里，由一个测试运行器加载。

```js
// JavaScript —— 测试写在单独的文件里（double.test.js）；由 Vitest 这样的测试运行器来运行
import { test, expect } from "vitest";
import { double } from "./double.js";

test("doubles a number", () => expect(double(4)).toBe(8));
```

```rust
// Rust —— 测试和被测代码在同一个文件里，放在一个只有 cargo test 才会编译的模块里
fn double(x: i32) -> i32 {
    x * 2
}

fn main() {
    println!("{}", double(4));       // 8
}

#[cfg(test)]
mod tests {
    use super::double;               // super 指外面那一层模块，也就是这个文件本身

    #[test]
    fn doubles_a_number() {
        assert_eq!(double(4), 8);    // 只有在 cargo test 下才会运行
    }
}
```

上面这段 JavaScript 代码做的事：`import` 的意思是“拿来用”。前两行从 `vitest` 这个测试框架里拿来 `test` 和 `expect` 两个函数，再从旁边的文件 `double.js` 里拿来被检查的 `double` 函数。最后一行登记了一个测试，名字叫 `"doubles a number"`：`test(名字, () => 要做的事)` 的第二个参数是一个箭头函数，里面写“期望 `double(4)` 的结果是 `8`”。`toBe(8)` 的意思是“必须等于 8”。测试运行器会把这种文件都找出来，一个一个跑。

Rust 这边，被测的 `double` 和它的测试住在同一个文件里。`#[cfg(test)]` 是**条件编译**：编译器只在构建测试时才把下面这个模块编进去，也就是你运行 `cargo test` 的时候。用 `cargo run` 或 `cargo build` 时，这个模块根本不存在。运行时没有任何 `if` 需要判断——这段代码压根儿不在这个程序里。正因为这样，测试才能紧挨着被测的代码，还能调用它的私有函数，比如没有写 `pub` 的 `double`。`#[test]` 标出一个测试；`assert_eq!(left, right)` 是一个宏，两个值不相同时它让这个测试失败。这个程序打印 `8`；`cargo test` 会报告 `test tests::doubles_a_number ... ok`（意思是“这个测试通过了”）。同一个属性还能接别的条件，比如 `#[cfg(target_os = "windows")]`（只在 Windows 上编译）。其余的内容见 [第 14.1 章 — 测试](ch14-1-testing.md)。

***

## 用 `dbg!()` 调试

> **📖 名词解释**
> - **标准输出 / 标准错误**：程序打印文字的两个通道。`println!` 打印到的叫标准输出；另一个叫标准错误（stderr），专门用来报告诊断信息，JavaScript 里 `console.error` 走的也是它。

> **💡 生活比喻**
> 你在草稿纸上算题，想确认中间一步算得对不对，就在纸边上用铅笔写一句“第二步：16”，然后接着往下算。铅笔字写在旁边，不占正卷的位置；算出来的数你照常用。
>
> 对应到程序里：正卷是标准输出，`println!` 的打印去那里；纸边上的铅笔字是 `dbg!` 写到标准错误的内容；照常用的那个数，就是 `dbg!` 打印完又原样交给你的值。

`dbg!` 是你学习期间用得最多的宏：它像 `console.log`，只是自动多打印了调用位置和表达式原文。

```js
// JavaScript —— 标签要自己手打；console.log 既不打印调用位置，也不打印表达式本身
const sum = 1.5 + 2.0 + 0.5;
console.log("sum * 4", sum * 4);     // sum * 4 16
```

```rust
// Rust —— dbg! 把位置、表达式和它的值打印到标准错误，然后把这个值原样返回
fn main() {
    let sum = 1.5 + 2.0 + 0.5;
    let total = dbg!(sum * 4.0);     // 写到标准错误：[src/main.rs:4:17] sum * 4.0 = 16.0
    println!("total: {}", total);    // total: 16
}
```

上面这段 JavaScript 代码做的事：`sum` 是三个小数相加的结果，也就是 `4`。`console.log("sum * 4", sum * 4)` 先打印手打出来的标签 `"sum * 4"`，再打印 `sum * 4` 算出来的 `16`，中间空一格，所以输出是 `sum * 4 16`。不过这一行输出里看不出它在文件的哪个位置，也看不出那个 `16` 是哪个表达式算出来的——标签只能你自己打。

Rust 这边，`dbg!(sum * 4.0)` 会自己打印这几样东西：

- `[src/main.rs:4:17]` 是文件、行号和列号，也就是调用它的位置（Windows 上路径写成 `src\main.rs`）；`sum * 4.0` 是你写的表达式原文，`16.0` 是它算出来的值，用 Debug 格式显示。
- `dbg!(…)` 输出到**标准错误**，也就是 `console.error` 走的那个通道，然后把它打印过的值原样返回，所以 `total` 拿到的是 `16.0`，程序接着往下走。表达式只计算一次。
- 这个值的类型必须实现 `Debug`：你自己定义的结构体，在上面加上 `#[derive(Debug)]` 就行。它们会打印成好几行，一个字段占一行。
- `dbg!(a, b)` 把每个值各打印一行；`dbg!()` 只打印位置。

它是宏而不是函数，因为只有宏能在程序编译时读到文件、行号和参数的文字。bug 找到以后，记得把 `dbg!` 调用再去掉。

***
