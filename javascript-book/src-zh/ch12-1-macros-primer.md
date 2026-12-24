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
> - **派生宏（derive macro）**：写在结构体上方、以 `#[derive(…)]` 开头的属性。它让编译器替这个结构体自动写出几种现成的功能。
> - **属性宏（attribute macro）**：另一种宏，写成 `#[某个名字]`，放在一段代码的上方，会把下面那一段代码整个改写成别的样子。`#[tokio::main]` 就是一个属性宏。
> - **条件编译（conditional compilation）**：一段代码要不要编进程序，在编译的时候就定下来。`#[cfg(test)]` 的意思是“下面这段只在构建测试时才编进程序”。
> - **`dbg!()`**：调试用的宏。调试就是找程序里的毛病。它把一个表达式的位置、写法和值都打印出来，再把值原样返回。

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
> - **序列化（serialize）**：把数据打包成文字或字节，方便保存和传输，比如把一个对象变成 JSON 文字。
> - **声明式宏（declarative macro）**：用 `macro_rules!` 写的宏，靠“什么样的写法算合格”来描述它。
> - **过程宏（procedural macro）**：真正的 Rust 函数，由编译器在构建你的程序时调用。派生宏、属性宏和类函数宏（function-like macro）都属于过程宏。

在 JavaScript 的世界里，有好几种工具会替你写代码。TypeScript 的装饰器，比如 Angular 框架的 `@Injectable()`，是一个函数，程序运行到定义类的那一刻，它就会运行，所以一个库可以给类贴上信息，或者改动这个类。`prisma generate` 这样的代码生成器，会在任何东西被编译之前，照着一份描述数据库的清单文件（schema 文件），写出一个带类型提示的数据库客户端。TypeScript 的转换器则在代码被编译时，改写代码的“语法树”（把代码拆成一个个零件以后，它们组成的那棵结构树）。

Rust 把这些活儿全交给了编译器——也只能这样，因为 Rust 几乎没有**运行时反射**：程序运行时，没有任何函数能看到一个值的内部，除非编译器当初就认识这种类型，并且为它准备好了代码。JavaScript 不用谁告诉它，就能打印、复制、序列化对象；Rust 必须提前给每一个结构体生成好这些代码。替你生成代码的工具就是**宏**：它自己也是一段代码，在程序编译时运行，写出以后才运行的代码。Rust 的宏有两种：

- **声明式宏**用 `macro_rules!` 写，用“什么样的写法算合格”来描述它接受的代码。`println!`、`format!`、`vec!` 和 `dbg!` 都是标准库（Rust 自带的那一批工具）里的声明式宏。
- **过程宏**是 Rust 函数，编译器在构建你的程序时运行它们：派生宏比如 `#[derive(Debug)]`，属性宏比如 `#[tokio::main]`，还有类函数宏，比如网页框架 Yew 的 `html!`。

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

Rust 这边，三个带 `!` 的名字都是宏。`println!` 的 `"Price: {} for {}"` 是格式字符串，两个 `{}` 由后面的 `1.5` 和 `"milk"` 依次填上。`format!` 不打印，它把拼好的字符串作为一个 `String` 交给 `text`。`vec![1, 2, 3]` 会被换成一段代码，造出一个装着三个元素的 `Vec`（可以增减的列表）。`println!("{text}: {:?}", list)` 这一行里，`{text}` 填变量 `text` 的值，`{:?}` 用第 3 章讲的 Debug 格式打印整个 `Vec`，所以打印 `3 items: [1, 2, 3]`。两条 ❌ 行只能放在注释里：少了 `!`，编译器会去找一个叫 `println` 的函数，找不到，报 `E0423`；格式字符串里有两个 `{}`，却只给了一个值，同样编译不过。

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

默认情况下，宏只在定义它的那个模块里管用（模块是第 8 章讲的概念；在这个定义之后才写出来的子模块也算），而且只能在定义之后用。想让同一个 crate 里别的模块也能用它，就在 `macro_rules!` 的上方写 `#[macro_export]`，再在那个模块里写 `use crate::total;`（见 [第 8 章 — crate 和模块](ch08-crates-and-modules.md)）。想看一个宏到底生成了什么代码，可以用 `cargo expand`（见 [第 16.2 章 — Rust 工具生态](ch16-2-rust-tooling-ecosystem.md)）。

### 多条规则：不传参数也可以

> **📖 名词解释**（这一节的词）
> - **默认值（default value）**：调用函数时没传某个参数，这个参数就自动取的值。JavaScript 的函数可以给参数写默认值，Rust 的函数不行。

> **💡 生活比喻**
> 图书馆的问询处贴着几张便条，管理员从上往下看：第一张写着“什么都没带的同学：给他办一张临时卡”；第二张写着“带了学生证的：看一眼就放行”。来了一个同学，哪张便条先对得上他的情况，就照哪张办，后面的便条不再看。
>
> 对应到程序里：便条是宏的规则；“什么都没带”和“带了学生证”是 `( )` 和 `($name:expr)` 这两种写法；管理员从上往下对，就是编译器按顺序试每一条规则。

`total!` 只有一条规则。标准库里的宏常常有好几条，每一种写法的调用对上其中一条。先看 JavaScript 怎样处理“参数可以不传”：

```js
// JavaScript —— 参数后面写着默认值：不传 name，它就是 "客人"
function greet(name = "客人") {
  console.log(`你好，${name}！`);
}

greet();        // 你好，客人！
greet("Ada");   // 你好，Ada！
```

上面这段 JavaScript 代码做的事：函数名后面括号里的 `name = "客人"` 给参数 `name` 定了一个默认值。调用 `greet()` 时括号里什么都没写，`name` 就是 `"客人"`；调用 `greet("Ada")` 时传了值，`name` 就是 `"Ada"`。函数体里的模板字符串把名字填进 `你好，…！`，所以两次分别打印 `你好，客人！` 和 `你好，Ada！`。

Rust 的函数没有默认值。通常的办法是第 6 章讲过的：把参数写成 `Option`，调用的人想表示“没给”，就传 `None`。用宏也能做到，办法是写两条规则：

```rust
// Rust —— 两条规则：括号里什么都没有，对上第一条；有一个表达式，对上第二条
macro_rules! greet {
    () => { println!("你好，客人！") };
    ($name:expr) => { println!("你好，{}！", $name) };
}

fn main() {
    greet!();        // 你好，客人！
    greet!("Ada");   // 你好，Ada！
}
```

Rust 这边，调用 `greet!()` 时，编译器先试第一条规则：括号里什么都没有，对得上，就用它，不再看第二条。调用 `greet!("Ada")` 时，第一条对不上（它要求括号里是空的），于是试第二条，对上了。两条规则各占一行，中间用 `;` 隔开。

因为哪条先对上就用哪条，顺序就有讲究：要求最宽松的规则要放在最后。假如把第二条写成 `$( $name:expr ),*`（零个或多个名字），又把它放在 `( )` 那条的前面，那么连 `greet!()` 也会被它先接走，后面那条专门管“不传参数”的规则就永远轮不到。标准库的 `vec!` 也是多条规则：`vec![1, 2, 3]`（挨个列出来）和 `vec![0; 4]`（把 `0` 重复 4 次）对上的是不同的规则。

### 用宏盖出一个函数

函数只能在你调用它时运行一段代码。宏的本事更大：它能在编译时写出一段代码，连函数的定义都能写。

> **💡 生活比喻**
> 一枚印章上刻着一封介绍信的格式，中间留了两个空：收信人的名字和要说的话。每盖一次，把两个空填成不同的内容，就得到一封新的信。盖章在材料定稿之前就做完了；翻开定稿，看到的是一封封普普通通的信，看不出它们是盖出来的。
>
> 对应到程序里：信的格式是 `fn $name() -> String { … }` 这一段；两个空是 `$name` 和 `$word`；每调用一次 `make_greeter!`，编译器就照着格式写出一个函数。编出来的程序里，这些函数和手写的函数没有区别。

```js
// JavaScript —— makeGreeter 是“造函数的函数”：每调用一次，现造一个新函数
function makeGreeter(word) {
  return function () {
    return `${word}！`;
  };
}

const hello = makeGreeter("你好");
const goodbye = makeGreeter("再见");
console.log(hello());     // 你好！
console.log(goodbye());   // 再见！
```

上面这段 JavaScript 代码做的事：`makeGreeter` 是一个函数，括号里的 `word` 是它的参数。它 `return`（交出）的不是数字或字符串，而是一个现写的函数：`function () { … }` 定义了一个没有名字的函数，它记住了 `word`，被调用时交出 `` `${word}！` ``，也就是在 `word` 后面加一个感叹号。这种“返回函数的函数”第 12 章讲过。所以 `hello` 是一个函数，`hello()` 得到 `"你好！"`，`goodbye()` 得到 `"再见！"`。这两个函数是程序运行到这里才造出来的。

```rust
// Rust —— 宏写出来的是函数的定义本身：调用两次，编译器就写出两个函数
macro_rules! make_greeter {
    ($name:ident, $word:expr) => {
        fn $name() -> String {
            format!("{}！", $word)
        }
    };
}

make_greeter!(hello, "你好");
make_greeter!(goodbye, "再见");
// make_greeter!("hello", "你好");   // ❌ error: no rules expected `"hello"`（名字不能加引号）

fn main() {
    println!("{}", hello());     // 你好！
    println!("{}", goodbye());   // 再见！
}
```

Rust 这边，规则里有两个片段：`$name:ident` 收的是一个名字，`$word:expr` 收的是一个表达式。编译器看到 `make_greeter!(hello, "你好")`，就把替换内容里的 `$name` 换成 `hello`、`$word` 换成 `"你好"`，原地写出 `fn hello() -> String { format!("{}！", "你好") }` 这样一个函数。下一行再写出 `goodbye`。所以 `main` 里可以直接调用 `hello()`，和调用别的函数一样。那条 ❌ 行只能放在注释里：`"hello"` 带着引号，是一个字符串，不是名字，对不上 `$name:ident`。

两者的区别在于时间。`makeGreeter("你好")` 在程序运行时才造出函数；`make_greeter!(hello, "你好")` 在编译时就把函数的定义写进了代码，运行时直接调用。这就是“宏会写代码”最直白的样子：想要十个打招呼的函数，就盖十下。真实项目里，格式相同、只差一个名字的代码，常常这样交给宏去写，省得复制粘贴。这一回替换内容的最外层只有一层花括号，因为它不是一个要算出值的代码块，而是一段定义。

***

## 派生宏：Rust 里的装饰器

> **📖 名词解释**
> - **派生（derive）**：让编译器替一个结构体自动实现某个 trait（能力清单）。写法是在结构体上方加 `#[derive(…)]`。
> - **属性（attribute）**：用 `#[…]` 写成、附在它下面那一段代码上的记号，是给编译器看的说明。`#[derive(…)]` 和 `#[tokio::main]` 是宏，`#[cfg(test)]` 不是。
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

两者都是写在类型上方的一个短记号，都作用于它下面的类型。区别在于*什么时候*运行。`sealed` 是一个普通函数：JavaScript 在运行时调用它，也就是定义类的那一刻。`#[derive(…)]` 是一个**过程宏**：编译器在编译时调用它，把 `User` 的定义——名字和各个字段——交给它，再把它返回的代码接在结构体后面。对 `Debug` 来说，返回的是一个 `impl Debug for User` 代码块（第 10 章讲过 `impl … for …` 的写法），里面的函数负责打印 `User` 和每一个字段，`{:?}` 打印出来的就是它写出的内容；对 `PartialEq` 来说，返回的是一个字段一个字段比较的 `==`。

JavaScript 打印、复制对象都不需要加任何记号，因为它的运行时能看到对象内部。比较则不一样：两个对象用 `===` 比较，只是问“它们是不是同一个对象”。在 Rust 里，每个结构体自带自己的代码，派生宏让你不必亲手去写。派生有一个前提：结构体的每个字段都实现了这个 trait；而且派生宏本身要在作用域里。标准库的派生宏随时都在；serde 的 `Serialize` 要你自己带进作用域：写成 `#[derive(serde::Serialize)]`，在括号里写明它来自 `serde`；或者先写一行 `use serde::Serialize;`。别的 crate 里的派生宏干的是同样的活儿：clap 的 `#[derive(Parser)]`（第 2 章）写出“根据命令行参数填好你的结构体”的代码；serde 的 `Serialize` 和 `Deserialize` 在 [第 15.1 章 — JS 开发者必备的 crate](ch15-1-essential-crates-for-javascript-developers.md) 里有讲。

### 属性宏和类函数宏

派生宏让结构体保持原样，只在它后面添代码。**属性宏**则把下面那一段代码整个改写。装饰器只能用在类和类成员上；属性宏还能贴在函数、模块这些东西上，把它们整个换成别的代码——JavaScript 没有哪种语言功能做得到：

```rust
// Rust —— 一个属性宏：tokio 把 main 改写成“先启动运行时”的代码（见第 13.1 章）
#[tokio::main]
async fn main() {
    println!("Hello from an async main");
}
```

这段代码运行时只打印一行 `Hello from an async main`（想自己运行，要先把 `tokio` 加进依赖，第 13.1 章会讲怎样加）。`async fn main` 里的 `println!` 本身没变，变的是外面这一层。`#[tokio::main]` 把 `async fn main` 变成一个普通的 `main`：它先启动 tokio 的运行时（runtime，可以想成催单的服务台，负责推动异步任务一步步往前走），再让 `async` 的函数体在里面运行。`async` 表示“异步”：发起一件事以后不站在原地干等，等有了结果再回来处理。关于 `async`，见 [第 13.1 章 — 异步编程：Promise 与 Future](ch13-1-promises-vs-futures.md)。**类函数宏**比如网页框架 Yew 的 `html! { … }`，调用起来和 `macro_rules!` 写的宏一样，只是它用一个 Rust 函数写成：你在花括号里直接写出网页的结构，这个函数把它换成一段 Rust 代码，程序运行时靠这段代码把这页搭出来。写过程宏属于进阶内容，这本书不讲；去哪里学，见 [第 16.1 章 — 学习路线和资源](ch16-1-learning-path-and-resources.md)。并不是每个属性都是宏：下一节的 `#[cfg(test)]` 就是编译器自己处理的一条指令。

***

## 条件编译：`#[cfg(test)]`

> **📖 名词解释**
> - **模块（module）**：把一段代码圈起来并起个名字的一块区域，用 `mod 名字 { … }` 写。第 8 章细讲。
> - **测试运行器（test runner）**：负责找出测试、运行它们并报告结果的工具，JavaScript 里常用 Jest 或 Vitest。
> - **测试（test）**：一小段用来检查“某个函数算得对不对”的代码。

> **💡 生活比喻**
> 一本练习册印两个版本：学生版和教师版。教师版多印了一页答案。学生版不是把答案涂黑，而是印刷的时候根本没印这一页——翻开学生版，你怎么找也找不到它。
>
> 对应到程序里：印刷是编译；两个版本是两种构建，`cargo test` 印的是“教师版”，`cargo run` 和 `cargo build` 印的是“学生版”；答案页是 `mod tests { … }` 这个模块；`#[cfg(test)]` 就是“这一页只印进教师版”的属性。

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

Rust 这边，被测的 `double` 和它的测试住在同一个文件里。`#[cfg(test)]` 是**条件编译**：编译器只在构建测试时才把下面这个模块编进去，也就是你运行 `cargo test` 的时候。用 `cargo run` 或 `cargo build` 时，这个模块根本不存在。运行时没有任何 `if` 需要判断——这段代码压根儿不在这个程序里。正因为测试模块不会编进正式的程序，测试才能放心地紧挨着被测的代码。它能调用私有函数（比如没有写 `pub` 的 `double`），是因为 `tests` 是嵌在这个文件里面的模块：第 8 章讲过，嵌在里面的模块看得见外面的私有东西。`#[test]` 标出一个测试；`assert_eq!(left, right)` 是一个宏，两个值不相同时它让这个测试失败。这个程序打印 `8`；`cargo test` 会报告 `test tests::doubles_a_number ... ok`（意思是“这个测试通过了”）。同一个属性还能接别的条件，比如 `#[cfg(target_os = "windows")]`（只在 Windows 上编译）。其余的内容见 [第 14.1 章 — 测试](ch14-1-testing.md)。

***

## 用 `dbg!()` 调试

> **📖 名词解释**
> - **标准输出 / 标准错误**：程序打印文字的两个通道。`println!` 打印到的叫标准输出；另一个叫标准错误（stderr），专门用来报告诊断信息，JavaScript 里 `console.error` 走的也是它。

> **💡 生活比喻**
> 你在草稿纸上算题，想确认中间一步算得对不对，就在纸边上用铅笔写一句“第二步：16”，然后接着往下算。铅笔字写在旁边，不占正卷的位置；算出来的数你照常用。
>
> 对应到程序里：正卷是标准输出，`println!` 的打印去那里；纸边上的铅笔字是 `dbg!` 写到标准错误的内容；照常用的那个数，就是 `dbg!` 打印完又原样返回的值。

`dbg!` 是你学习期间最常用的调试工具：它像 `console.log`，只是自动多打印了调用位置和表达式原文。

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

它是宏而不是函数，因为只有宏能在程序编译时读到文件、行号和参数的文字。毛病找到以后，记得把 `dbg!` 调用再去掉。

***

### 常见错误

这一章里需要你亲手去写的只有 `macro_rules!` 宏，所以常见错误都出在它身上。下面两个，几乎人人都会遇到一次。

**一、替换内容里忘了写重复。** 想写一个宏，把传进来的每个数都乘 2 再打印出来，很容易写成这样：

```rust,ignore
// Rust —— ❌ 编译不过：规则里说 `$x` 可以有很多个，替换内容里却只写了它一次
macro_rules! doubled {
    ( $( $x:expr ),* ) => {
        println!("{}", $x * 2);
    };
}

fn main() {
    doubled!(4, 1, 9, 3);
}
```

完整的报错是：

```text
error: variable `x` is still repeating at this depth
 --> src/main.rs:4:24
  |
4 |         println!("{}", $x * 2);
  |                        ^^
```

只看箭头：它指着替换内容里的 `$x`。这句话的意思是“`$x` 在规则里是重复的，这里可能有 4 个值，你却只给了它一个位置”，编译器不知道该挑哪一个。改法是把用到 `$x` 的那一行包进 `$( … )*`，让它也跟着重复：

```rust
// Rust —— ✅ 规则里重复几次，替换内容里就写出几行 println!
macro_rules! doubled {
    ( $( $x:expr ),* ) => {
        $( println!("{}", $x * 2); )*
    };
}

fn main() {
    doubled!(4, 1, 9, 3);   // 8 2 18 6（每个数占一行）
}
```

这个宏不产出一个值，而是盖出四行 `println!`，所以最外层只要一层花括号。可以这样记：`$x` 在宏的规则里写在 `$( … )*` 的里面，在替换内容里就也要写在 `$( … )*` 的里面。

**二、宏用在了定义的前面。** Rust 的函数可以先调用、后定义，把 `fn main` 写在文件最上面完全没有问题。宏不行。把 `total!` 挪到 `main` 的后面试试：

```rust,ignore
// Rust —— ❌ 编译不过：调用 total! 的那一行，写在宏的定义之前
fn main() {
    println!("{}", total!(4, 1, 9, 3));
}

macro_rules! total {
    ( $( $x:expr ),* ) => {{
        let mut sum = 0;
        $( sum += $x; )*
        sum
    }};
}
```

```text
error: cannot find macro `total` in this scope
 --> src/main.rs:3:20
  |
3 |     println!("{}", total!(4, 1, 9, 3));
  |                    ^^^^^ consider moving the definition of `total` before this call
  |
note: a macro with the same name exists, but it appears later
 --> src/main.rs:6:14
  |
6 | macro_rules! total {
  |              ^^^^^
```

只看箭头：第一个箭头指着调用 `total!` 的地方，右边那句话已经把改法说了——把 `total` 的定义挪到这次调用之前。`note` 下面的箭头告诉你这个宏现在在哪里。改好的代码，就是把 `macro_rules! total { … }` 整段挪到 `fn main` 的前面：

```rust
// Rust —— ✅ 先定义，后使用
macro_rules! total {
    ( $( $x:expr ),* ) => {{
        let mut sum = 0;
        $( sum += $x; )*
        sum
    }};
}

fn main() {
    println!("{}", total!(4, 1, 9, 3));   // 17
}
```

可以这样记：宏从定义的那一行起才开始存在，像 `let` 定义的变量一样。想在别的模块里用它，也得先把它“拿”到那里（`#[macro_export]` 加 `use crate::total;`，前面讲过），道理相同。

### 深入一点

> **💡 生活比喻**
> 你交上去的便条上写着“请配好打印和比较两样功能”。办事的人手里其实有一套固定模板：他把表格的每一栏都抄一遍，写成“第一栏对第一栏、第二栏对第二栏……”的说明。这套模板你也有。不贴便条，自己照着模板手写一份，效果一样；手写的好处是，想改哪一条就改哪一条。
>
> 对应到程序里：办事的人和模板是编译器里的派生宏；手写的说明是你自己写的 `impl … for …` 代码块；想改的地方，比如“打印得短一点”，只能靠手写。

回到前面的 `#[derive(Debug, Clone, PartialEq)]`：它到底盖出了什么？最直接的办法是亲手写一遍。下面的代码不用派生，自己给 `User` 写出其中的 `Debug` 和 `PartialEq`：

> **📖 名词解释**（这一节的词）
> - **`fmt`**：`Debug` 这个 trait 里唯一的方法。用 `{:?}` 打印一个值时，调用的就是它。
> - **`Formatter`**：`fmt` 收到的第二个参数 `f`，可以想成“要往上面写字的那张纸”。`f.debug_struct(…)` 和 `write!(f, …)` 都是往这张纸上写字的办法。
> - **`Self`**：在 `impl` 块里，它指的就是这个块所管的类型，这里是 `User`（第 5 章讲过）。

```rust
// Rust —— 不用派生，亲手写出 Debug 和 PartialEq：派生宏替你写的就是这样的代码（大意）
use std::fmt;

struct User {
    id: u32,
    name: String,
}

impl PartialEq for User {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.name == other.name
    }
}

impl fmt::Debug for User {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("User").field("id", &self.id).field("name", &self.name).finish()
    }
}

fn main() {
    let user = User { id: 1, name: String::from("Ada") };
    let copy = User { id: 1, name: String::from("Ada") };
    println!("{:?}", user);         // User { id: 1, name: "Ada" }
    println!("{}", user == copy);   // true
}
```

和前面的派生版本对照，输出一模一样。以 `user == copy` 来说，`self` 就是 `==` 左边的 `user`，`other` 是右边的 `copy`；`eq` 把两个字段各比一次，再用 `&&` 连起来。`fmt` 则是先用 `f.debug_struct("User")` 起个头，每调用一次 `.field(名字, 值)` 添上一个字段，最后 `.finish()` 收尾，拼出来的正是 `User { id: 1, name: "Ada" }`。第 11 章手写 `Display` 时见过同样的签名；`Formatter<'_>` 里的 `'_` 是一个生命周期标注，照着抄就行。`Clone` 更简单：盖出来的是一个 `clone()` 方法，它把每个字段各复制一份。

派生宏只会写“最常见的那一种”。想要不同的打印样子，或者不同的比较规则，就得自己写。两种办法还可以混着用：

```rust
// Rust —— PartialEq 还是派生；Debug 自己写，让 {:?} 打印得更短
use std::fmt;

#[derive(PartialEq)]
struct User {
    id: u32,
    name: String,
}

impl fmt::Debug for User {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{} {}", self.id, self.name)   // write! 也是宏：把拼好的文字写到 f 上
    }
}

fn main() {
    let user = User { id: 1, name: String::from("Ada") };
    println!("{:?}", user);   // #1 Ada
}
```

这里 `PartialEq` 仍然交给派生，`Debug` 改成手写。`write!` 是另一个宏：它像 `println!` 一样拼文字，只是不打印，而是把拼好的文字写到 `f` 上，所以 `{:?}` 打印出短短的 `#1 Ada`。注意同一个 trait 只能二选一：上面写了 `#[derive(Debug)]`，下面又写一个 `impl fmt::Debug for User`，编译器会报 `E0119`（同一个 trait 被实现了两次）。

### 速查表：几个常用宏的对照

这一章用到的宏，再加上几个同族的，放在一张表里对照。`print!` 和 `eprintln!` 第 3 章提过一句。

| 想做的事 | JavaScript | Rust 的宏 | 效果 |
|---|---|---|---|
| 打印一行 | `console.log(…)` | `println!(…)` | 写到标准输出，末尾换行 |
| 打印，不换行 | `process.stdout.write(…)`（Node） | `print!(…)` | 写到标准输出，末尾不换行 |
| 报告错误信息 | `console.error(…)` | `eprintln!(…)` | 写到标准错误，末尾换行 |
| 只拼一个字符串 | 模板字符串，比如 `` `${a} 个` `` | `format!("{} 个", a)` | 得到一个 `String`，不打印 |
| 调试时看一个值 | `console.log("标签", a)` | `dbg!(a)` | 位置、表达式和值写到标准错误，再把值原样返回 |
| 造一个可以增减的列表 | `[1, 2, 3]` | `vec![1, 2, 3]` | 得到一个 `Vec` |
| 测试里比较两个值 | `expect(a).toBe(b)` | `assert_eq!(a, b)` | 两个值不相等，测试就失败 |
| 给自己的类型添功能 | 装饰器 `@…` | `#[derive(…)]` | 在类型后面写出 `impl … for …` 代码块 |

> 📌 **另请参阅：** [第 10 章 — trait 和泛型](ch10-traits-and-generics.md) 讲的是 `impl … for …` 的写法，派生宏盖出来的就是这样的代码块；[第 14.1 章 — 测试](ch14-1-testing.md) 里有更多 `#[test]` 和 `assert_eq!` 的用法；[第 16.2 章 — Rust 工具生态](ch16-2-rust-tooling-ecosystem.md) 介绍了 `cargo expand`，它能打印出宏展开以后的代码。

---

## 练习

<details>
<summary><strong>🏋️ 练习：求最大值的宏</strong>（点击展开）</summary>

**挑战**：写一个宏 `max!`，接收一个或多个整数，交出其中最大的那个。比如 `max!(3, 9, 2)` 得到 `9`。

1. 规则里的重复用 `$( … ),+`（一次或多次）。这样一个数都不传的 `max!()` 编译不过，报的是 `unexpected end of macro invocation`。
2. 在替换内容里，先用 `vec![…]` 把传进来的数装进一个 `Vec`，再用 `for` 循环找出最大的数。
3. 这个宏要产出一个值，所以替换内容的最外层写成 `{{ … }}`。

<details>
<summary>🔑 参考答案</summary>

```rust
macro_rules! max {
    ( $( $x:expr ),+ ) => {{
        let numbers = vec![ $( $x ),* ];   // 规则里已经要求至少一个，这里用 * 就行
        let mut best = numbers[0];
        for n in numbers {
            if n > best {
                best = n;
            }
        }
        best
    }};
}

fn main() {
    println!("{}", max!(3, 9, 2));      // 9
    println!("{}", max!(7));            // 7 —— 只有一个数，它就是最大的
    println!("{}", max!(2, 8, 5, 8));   // 8
}
```

**关键要点**：规则里写 `+` 还是 `*`，决定了最少要传几个参数；规则和替换内容里的重复符号可以不同，替换内容只要照着实际的个数展开。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：一条重复里放两个片段</strong>（点击展开）</summary>

**挑战**：JavaScript 里写 `{ apple: 3, milk: 5 }` 就直接得到一个按键查值的对象。Rust 的 `HashMap`（第 5 章讲的按键查值的表）要写成 `HashMap::from([("apple", 3), ("milk", 5)])`，没有这么短。请写一个宏 `prices!`，让 `prices!("apple" => 3, "milk" => 5)` 得到一个 `HashMap<&str, i32>`。

1. 一条重复里放两个片段：`$k:expr`（键）和 `$v:expr`（值），中间用 `=>` 隔开；每一对之间用逗号隔开。
2. 用 `HashMap::from([…])` 把这些 `(键, 值)` 对变成一个 `HashMap`。
3. `prices["milk"]` 要得到 `5`，表的长度要得到 `2`。

<details>
<summary>🔑 参考答案</summary>

```rust
use std::collections::HashMap;

macro_rules! prices {
    ( $( $k:expr => $v:expr ),* ) => {
        HashMap::from([ $( ($k, $v) ),* ])
    };
}

fn main() {
    let prices = prices!("apple" => 3, "milk" => 5);
    println!("{}", prices["milk"]);   // 5
    println!("{}", prices.len());     // 2
}
```

**关键要点**：一条重复 `$( … ),*` 里可以放不止一个片段，它们必须成组出现，逗号隔开的是“组”；替换内容里可以把每一组包成一个元组。另外，这里的替换内容只有一个表达式，它自己就是一个值，所以一层花括号就够；`{{ … }}` 是在替换内容要写成好几行语句的代码块时才需要的，上一题的 `max!` 就是这样。

</details>
</details>

***
