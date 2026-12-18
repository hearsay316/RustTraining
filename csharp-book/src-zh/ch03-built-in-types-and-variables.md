## 变量和可变性（变量能不能改） {#variables-and-mutability}

> **你将学到什么：** Rust 声明变量和处理可变性的那一套办法，以及它和 C# 的 `var`/`const` 有什么不同；基本类型的对应关系；非常关键的 `String` 和 `&str` 的区别；类型推断；还有 Rust 处理强制转换和类型转换的方式，为什么和 C# 不一样。
>
> **难度：** 🟢 入门

先打个比方。

> **💡 生活比喻**
> 把变量想成一个**贴着名字的盒子**，里面装着它的值。在 C# 里，盒子默认是**开着口**的：你放进去一个数，随时可以拿出来换掉。只有特意做了标记的（`readonly` 或 `const`），才不许换。
>
> 在 Rust 里，盒子默认是**封着口**的。你写下 `let count = 0;`，就等于拿出一个盒子，贴上名字 `count`，放进 `0`，再封上口。以后想换掉里面的东西？编译器会拦住你。除非你一开始就写上 `mut`，意思是“这个盒子可以打开”，也就是写成 `let mut count = 0;`。
>
> 对应到程序里：盒子上的名字是变量名；开着口、能换东西的，叫**可变**（mutable）变量；封着口、不能换的，叫**不可变**（immutable）变量。变量能不能改，就叫它的可变性。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **变量（variable）**：给一个值起的名字，程序里靠这个名字找到这个值。
> - **声明（declaration）**：在代码里正式写出一个变量，比如 `let count = 0;`。
> - **可变 / 不可变（mutable / immutable）**：可变，是它里面装的值以后还能换成别的；不可变，是一旦定下来，就不能再改。
> - **可变性（mutability）**：一个变量能不能改，就叫它的可变性。
> - **类型（type）**：给值贴的“种类标签”，说明它是整数、带小数点的数，还是一串文字。
> - **基本类型（primitive type）**：语言自带的、最基础的几种类型，比如整数、浮点数、布尔值。
> - **常量（constant）**：一旦定下来就不许再改的值。
> - **编译器（compiler）和编译错误（compile error）**：编译器是一个程序，它把你写的代码翻译成电脑能执行的程序。它在翻译时发现的问题，叫编译错误——程序还没跑就报出来了。
> - **字符串（string）**：一串文字。
> - **类型推断（type inference）**：你没有写类型，编译器根据你给的值自己判断出类型。
> - **类型转换（conversion）和强制转换（cast）**：把一个值从一种类型换成另一种类型，叫类型转换；在代码里明写着“把它当成另一种类型来用”的转换，叫强制转换。

### C# 里怎样声明变量

```csharp
// C# —— 变量默认是可变的
int count = 0;           // 可变
count = 5;               // ✅ 可以

// readonly 字段（只能用在类的层面，不能用在局部变量上）
// readonly int maxSize = 100;  // 初始化以后就不可变

const int BUFFER_SIZE = 1024; // 编译期常量（写成局部变量或字段都行）
```

这段代码里有几个 C# 的词，先用大白话说清楚。

> **📖 名词解释**
> - **类（class）**：把一些数据和处理这些数据的方法打包在一起的一种写法。
> - **字段（field）**：写在类里面、方法外面的变量。
> - **局部变量（local variable）**：写在方法里面的变量，只在那段代码里用。
> - **初始化（initialization）**：第一次给变量装上值。
> - **`readonly`**：C# 的关键字（关键字就是语言留给自己用的特殊单词）。带上它的字段，初始化以后就不许再改。它只能用在字段上，不能用在局部变量上，所以想要一个“初始化以后就不许改”的局部变量，`readonly` 帮不上忙。
> - **`const`**：C# 的另一个关键字，用来声明**编译期常量**（compile-time constant）。编译期，是程序还没跑、编译器正在检查代码的那个阶段（好比做饭前看菜谱）；编译期常量就是编译器在那个阶段已经算好、定下来的值，以后不能再改。它写成局部变量或字段都行。

### Rust 里怎样声明变量

```rust
// Rust —— 变量默认是不可变的
let count = 0;           // 默认不可变
// count = 5;            // ❌ 编译错误：不能给不可变变量赋值两次

let mut count = 0;       // 明确写成可变
count = 5;               // ✅ 可以

const BUFFER_SIZE: usize = 1024; // 编译期常量
```

和开头那个“封口的盒子”对上号：第一组 `count` 是封了口的，所以 `count = 5;` 那一行只能留在注释里，真写上去编译器就会报错。第二组写了 `let mut`，盒子可以打开，`count = 5;` 就没有问题。最后一行用 `const` 声明编译期常量，注意 Rust 要求在常量名后面写明类型，这里的 `: usize` 就是（`usize` 是什么，稍后会讲）。

### C# 程序员要换的一种关键思路

```rust
// 把 'let' 想成：C# 里 readonly 字段的那套规矩，用在了所有变量身上
let name = "John";       // 就像 readonly 字段：一旦定下来，就不能再改
let mut age = 30;        // 相当于：int age = 30;

// 变量遮蔽（Rust 独有）
let spaces = "   ";      // 字符串
let spaces = spaces.len(); // 现在它是一个数了（usize）
// 这和“修改变量”不是一回事 —— 我们是在创建一个新变量
```

所以读 Rust 代码时可以这样记：看到 `let`，就想“这是个定了就不改的变量”；看到 `let mut`，才是“可以改的变量”。下面几行是一个新东西，叫**遮蔽**。先打个比方。

> **💡 生活比喻**
> 遮蔽就像又拿来一个新盒子，贴上一模一样的名字，摆在旧盒子前面，把旧盒子完全挡住。从这一刻起，你喊这个名字，找到的都是新盒子；旧盒子并没有被改动，只是被挡住了，再也找不着。
>
> 对应到程序里：上面两个 `spaces` 是两个不同的变量，只是名字相同。第一个装着字符串 `"   "`（三个空格）；第二个装着 `spaces.len()` 算出来的数，也就是这段文字的长度，类型是 `usize`。注意，新盒子装的东西可以和旧盒子不是同一种：这里从字符串换成了数。

> **📖 名词解释**
> - **遮蔽（shadowing）**：用同一个名字再声明一个新变量，新变量把旧变量挡住，让旧变量再也用不到。
> - **`.len()`**：`len` 是 length（长度）的缩写。`spaces.len()` 的结果是这段文字的长度，类型是 `usize`（一种整数）。

### 实际例子：计数器

计数器就是一个小盒子，里面记着一个数，每叫它“加一”一次，这个数就多 1。同一个计数器，先看 C# 怎么写，再看 Rust 怎么写。

```csharp
// C# 版本
public class Counter
{
    private int value = 0;
    
    public void Increment()
    {
        value++;  // 修改（mutation）
    }
    
    public int GetValue() => value;
}
```

> **💡 生活比喻**
> Rust 方法名字后面括号里的 `&self` 和 `&mut self`，像贴在工具上的标签。贴着 `&self`（“只读”）的，只能看里面的东西，不许改；贴着 `&mut self`（“要改”）的，才可以改。这样一来，光看方法的第一行，就知道它会不会改动计数器。
>
> 对应到程序里：这是 Rust 的**借用**（borrow）——向主人借来用一用。`&self` 是只读借用，`&mut self` 是可写借用。

```rust
// Rust 版本
pub struct Counter {
    value: i32,  // 默认是私有的
}

impl Counter {
    pub fn new() -> Counter {
        Counter { value: 0 }
    }
    
    pub fn increment(&mut self) {  // 要修改，就得用 &mut
        self.value += 1;
    }
    
    pub fn get_value(&self) -> i32 {
        self.value
    }
}
```

> **📖 名词解释**
> - **`struct`**：自己定义的一种数据类型。这里的 `Counter` 里只有一项数据（叫**字段**，field）：`value`，类型是 `i32`。
> - **`impl`**：给一个类型挂上方法的那一段代码，相当于 C# 的 `class` 里写方法的部分。
> - **`pub`**：public（公开）的缩写。写上 `pub` 的，外面的代码才能用；不写的默认是**私有**（private）的，只有内部能用。所以 `value` 前面没有 `pub`，外面看不到它。C# 里对应的关键字就是 `public` 和 `private`。
> - **`self`**：指“调用这个方法的那个对象自己”，也就是当前这个计数器。
> - **借用（borrow）**：向主人借来用一用。`&self` 表示“我只借来看看，不改”；`&mut self` 表示“我借来是要改的”。
> - **修改（mutation）**：把变量或对象里原来装的值改掉。`value++` 的意思就是把 `value` 加 1。
> - **`=> value`**：C# 的一种简写，意思是“直接把 `value` 交回去”。

***

## 数据类型对比

### 基本类型 {#primitive-types}

先打个比方。

> **💡 生活比喻**
> Rust 的整数像一排**大小固定的盒子**：`i8`、`i16`、`i32`、`i64`，名字里的数字就是盒子有多大。盒子越大，能装的数越大。盒子还分两种：`i` 开头的能装负数，`u` 开头的只装 0 和正数。C# 的 `byte`、`short`、`int`、`long` 也是大小固定的盒子，只是名字不一样。
>
> 对应到程序里：盒子是类型；盒子的大小，是这种类型占的**位数**；`i` 或 `u`，说明它能不能装负数。

| C# 类型 | Rust 类型 | 大小 | 取值范围 |
|---------|-----------|------|-------|
| `byte` | `u8` | 8 位 | 0 到 255 |
| `sbyte` | `i8` | 8 位 | -128 到 127 |
| `short` | `i16` | 16 位 | -32,768 到 32,767 |
| `ushort` | `u16` | 16 位 | 0 到 65,535 |
| `int` | `i32` | 32 位 | -2³¹ 到 2³¹-1 |
| `uint` | `u32` | 32 位 | 0 到 2³²-1 |
| `long` | `i64` | 64 位 | -2⁶³ 到 2⁶³-1 |
| `ulong` | `u64` | 64 位 | 0 到 2⁶⁴-1 |
| `float` | `f32` | 32 位 | IEEE 754 |
| `double` | `f64` | 64 位 | IEEE 754 |
| `bool` | `bool` | 1 位 | true/false |
| `char` | `char` | 32 位 | Unicode 标量值 |

这张表怎么读：

- **类型名**：Rust 的整数名字由两部分拼成。开头的 `i` 表示**有符号**（signed，能装负数），`u` 表示**无符号**（unsigned，只装 0 和正数）；后面的数字是它占的位数。所以 `i32` 就是“占 32 位、能装负数的整数”，和 C# 的 `int` 对应；`u8` 是“占 8 位、不带负数的整数”，和 C# 的 `byte` 对应。
- **大小**：写的是这种类型占多少**二进制位**（bit）。电脑里的数都是用 0 和 1 存的，一个 0 或 1 占一位。位数越多，能装的数越多。
- **取值范围**：这种类型最小能装多小、最大能装多大的数。像 2³¹ 这样的写法，读作“2 的 31 次方”，也就是 31 个 2 相乘。所以 `i32` 能装 -2³¹ 到 2³¹-1，而同样 32 位的 `u32` 不用留位置给负号，能装 0 到 2³²-1。
- **IEEE 754**：一种全世界通用的标准，规定了怎样用 0 和 1 存带小数点的数（这种数叫**浮点数**，float）。`float` / `f32` 用 32 位，`double` / `f64` 用 64 位。
- `bool` 是**布尔值**（Boolean），只有“真”（`true`）和“假”（`false`）两种。
- `char` 是**字符**类型，装一个单独的字符，比如 `'A'`、`'中'`。注意这一行的“32 位”说的是 Rust 的 `char`，它装的是一个 **Unicode 标量值**（Unicode scalar）：简单说，就是 Unicode 这张“全世界字符编号表”里的一个字符。

> **📖 名词解释**
> - **有符号 / 无符号（signed / unsigned）**：有符号，是可以带负号的整数；无符号，是只能是 0 或正数的整数。
> - **浮点数（floating point）**：带小数点的数，比如 `29.99`。
> - **位（bit）**：二进制位，一个 0 或 1。
> - **Unicode**：一套给全世界的文字和符号编号的标准，汉字、表情都在里面。

### 表示大小的类型（很重要！）

```csharp
// C# —— int 永远是 32 位
int arrayIndex = 0;
long fileSize = file.Length;
```

```rust
// Rust —— 表示大小的类型和指针一样大（32 位或 64 位）
let array_index: usize = 0;    // 就像 C 语言里的 size_t
let file_size: u64 = file.len(); // 明确写成 64 位
```

两边最大的不同在这里：C# 的 `int` 在哪种电脑上都是 32 位；Rust 的 `usize` 却跟着电脑变，电脑是 32 位它就 32 位，是 64 位它就 64 位。所以 `usize` 的名字里没有数字。

> **📖 名词解释**
> - **指针（pointer）**：记着“某个数据放在内存的哪个位置”的地址。指针占多少位，看运行程序的电脑是 32 位还是 64 位。
> - **`usize`**：`u` 开头，所以是无符号整数。它和指针一样大，常用来表示长度、下标这类“有多少个”“第几个”的数。
> - **`u64`**：占 64 位的无符号整数，对应 C# 的 `ulong`。
> - **`size_t`**：C 语言里的一种无符号整数，大小同样跟着电脑变，所以注释说 `usize` 像它。

### 类型推断

先打个比方。

> **💡 生活比喻**
> 还是盒子和标签，这次说标签由谁来贴。类型推断，就像你把东西放进盒子，没贴标签，管理员看一眼里面装的是什么，就替你把标签贴上了：装的是一串文字，就贴“字符串”；装的是整数，就贴“整数”。你也可以自己贴，这就是**类型标注**（type annotation）：在变量名后面用冒号写明类型，比如 `count: u32`。
>
> 对应到程序里：替你贴标签的管理员是编译器。

```csharp
// C# —— var 关键字
var name = "John";        // string
var count = 42;           // int
var price = 29.99;        // double
```

```rust
// Rust —— 自动类型推断
let name = "John";        // &str（字符串切片）
let count = 42;           // i32（默认的整数类型）
let price = 29.99;        // f64（默认的浮点数类型）

// 明确写出类型标注
let count: u32 = 42;
let price: f32 = 29.99;
```

对照着看，有两点值得注意。第一，C# 要写上 `var` 这个关键字，才让编译器替你推断类型；Rust 不用任何额外的关键字，`let` 本来就会自动推断。第二，Rust 这边的注释里写着“默认”：你写一个 `42` 又没说它是什么类型，编译器默认把它当成 `i32`；写一个 `29.99`，默认当成 `f64`。后两行则是你自己贴标签：同样写 `42`，标成 `u32` 它就是 `u32`；同样写 `29.99`，标成 `f32` 它就是 `f32`。

> **📖 名词解释**
> - **关键字（keyword）**：语言留给自己用的特殊单词，比如 `let`、`mut`、`var`，各有专门的含义。
> - **`var`**：C# 的关键字。写上它，你不用写出类型，编译器会根据后面的值自己推断。
> - **类型标注（type annotation）**：在代码里亲手写明“这个变量是什么类型”，比如 `let count: u32 = 42;` 里的 `: u32`。
> - **字符串切片（string slice）**：`&str`，一段文字的“只读窗口”，本章后面细讲。
> - **`f32` / `f64`**：浮点数类型，分别占 32 位和 64 位。

### 数组和集合概览

先打个比方。

> **💡 生活比喻**
> 程序放数据的地方有两处。**栈**（stack）像手边的**文具盒**：拿取快，空间小，用完就收走。**堆**（heap）像**仓库**：空间大，想放多少都行，但要先登记，找起来也慢一点。
>
> 对应到程序里：长度固定的数组住在文具盒（栈）里；能变长的 `Vec` 把内容放在仓库（堆）里，所以能随时加长、缩短。

```csharp
// C# —— 引用类型，分配在堆上
int[] numbers = new int[5];        // 大小固定
List<int> list = new List<int>();  // 大小可以变
```

```rust
// Rust —— 有好几种选择
let numbers: [i32; 5] = [1, 2, 3, 4, 5];  // 栈上的数组，大小固定
let mut list: Vec<i32> = Vec::new();       // 堆上的向量，大小可以变
```

注意这里两边不一样：C# 的数组也放在堆上，因为它是引用类型；Rust 的普通数组放在栈上，想用放在堆上、能变长的，就选 `Vec`。

> **📖 名词解释**
> - **数组（array）**：一排长度固定的格子，格里装同一种类型的值。C# 的 `new int[5]` 是造一个装 5 个 `int` 的数组；Rust 的 `[i32; 5]` 是“装 5 个 `i32` 的数组”这种类型的写法，右边的 `[1, 2, 3, 4, 5]` 是它装的内容。
> - **集合（collection）**：把好几个值放在一起的东西，数组、列表都算。
> - **`Vec<T>`（向量，vector）**：Rust 里能变长的列表。`Vec<i32>` 表示“装 `i32` 的列表”，`Vec::new()` 造出一个空的列表。要往里面加东西，这个变量得是可变的，所以要写 `mut`。
> - **`List<int>`**：C# 里能变长的列表。
> - **引用类型（reference type）**：C# 里的一类类型。这种变量里存的不是数据本身，而是“数据放在哪儿”的地址，数据本身放在堆上。数组和 `List<int>` 都是引用类型。
> - **栈 / 堆（stack / heap）**：栈是手边的文具盒，拿取快、空间小、用完即收；堆是仓库，空间大，但要登记、找起来慢一点。

***

## 字符串类型：`String` 和 `&str` {#string-types-string-vs-str}

对 C# 程序员来说，这是最让人糊涂的概念之一，所以我们把它一点一点拆开，仔细讲。先打个比方。

> **💡 生活比喻**
> `String` 像一本**你自己买的笔记本**：它归你所有，你可以往上添字、接着写，页数不够了还能再续。
> `&str` 像**借来看的一页书**：这一页是别人的，你只能看，不能在上面写字。它只是一个“窗口”，让你看到一段已经写好的文字。
>
> 对应到程序里：你的笔记本是 `String`，你**拥有**（own）这段文字，可以修改它；借来的那页书是 `&str`，你是**借用**（borrow）一段文字，只能读。

### C# 里怎样处理字符串

```csharp
// C# —— 简单的字符串模型
string name = "John";           // 字符串字面量
string greeting = "Hello, " + name;  // 字符串拼接
string upper = name.ToUpper();  // 调用方法
```

> **📖 名词解释**
> - **字符串字面量（string literal）**：代码里直接写在双引号里的文字，比如 `"John"`。
> - **字符串拼接（concatenation）**：把几段文字首尾接起来，变成一段新文字。C# 里用 `+` 号来拼。
> - **方法（method）**：挂在某个类型上、让它做一件事的一段代码。`name.ToUpper()` 是调用 `string` 的一个方法，把 `name` 里的字母全变成大写，结果存进 `upper`。

C# 这边的模型很简单：平时只用一种 `string`，想拼就用 `+`，想变大写就调方法。Rust 就不一样了。

### Rust 的字符串类型

```rust
// Rust —— 两种主要的字符串类型

// 1. &str（字符串切片）—— 类似 C# 里的 ReadOnlySpan<char>
let name: &str = "John";        // 字符串字面量（不可变，是借来的）

// 2. String —— 类似 StringBuilder，或者说可以修改的字符串
let mut greeting = String::new();       // 空字符串
greeting.push_str("Hello, ");          // 接上一段文字
greeting.push_str(name);               // 接上一段文字

// 也可以直接创建
let greeting = String::from("Hello, John");
let greeting = "Hello, John".to_string();  // 把 &str 转换成 String
```

对照“笔记本”和“借来的一页书”：第 1 组的 `name` 是借来看的，只能读；第 2 组的 `greeting` 是你自己的笔记本，所以能用 `push_str` 往后添字，而且它必须用 `let mut` 声明成可变的，不然添不了。

> **📖 名词解释**
> - **`String`**：归你自己所有的字符串，可以变长、可以修改。`String::new()` 造出一个空的 `String`；`String::from("...")` 用一段文字造出一个 `String`。
> - **`push_str`**：往 `String` 的末尾接上一段文字。
> - **`.to_string()`**：把一段文字复制一份，变成归你所有的 `String`。
> - **`ReadOnlySpan<char>`**：C# 里的一种类型，表示“看着一段字符数据的只读窗口”，它自己不拥有这些数据。注释里拿它来类比 `&str`。
> - **`StringBuilder`**：C# 里专门用来一点点拼接、修改字符串的类。注释里拿它来类比 `String`。

### 该用哪一种？

| 场景 | 用哪种 | C# 里对应的东西 |
|----------|-----|---------------|
| 字符串字面量 | `&str` | `string` 字面量 |
| 函数参数（只读） | `&str` | `string` 或 `ReadOnlySpan<char>` |
| 归你所有、可以修改的字符串 | `String` | `StringBuilder` |
| 返回归你所有的字符串 | `String` | `string` |

表里的“拥有”和“借用”是两种不同的关系，先说清楚：

> **📖 名词解释**
> - **拥有（own）**：这段数据归你。归你所有的 `String`，你可以改它。
> - **借用（borrow）**：数据是别人的，你只是借来看看。`&str` 就是借来的只读视图。
> - **函数参数（function parameter）**：函数名后面括号里列出来的东西，调用函数时要把值传给它。

### 实际例子

```rust
// 能接收任何字符串类型的函数
fn greet(name: &str) {  // String 和 &str 都能接收
    println!("Hello, {}!", name);
}

fn main() {
    let literal = "John";                    // &str
    let owned = String::from("Jane");        // String
    
    greet(literal);                          // 可以
    greet(&owned);                           // 可以（把 String 借来当作 &str 用）
    greet("Bob");                            // 可以
}

// 返回归你所有的字符串的函数
fn create_greeting(name: &str) -> String {
    format!("Hello, {}!", name)  // format! 宏返回 String
}
```

这个例子里最值得看的是 `greet(&owned);` 这一行：`owned` 是一个 `String`，在它前面加上 `&`，意思是从它那里借一个只读视图，当成 `&str` 传进去。所以参数写成 `&str` 的函数最灵活：字面量、`String` 的借用、直接写在调用里的字面量，它都能收。最后的 `create_greeting` 是表格最后一行的样子：函数交回去的是一个归调用者所有的 `String`。

> **📖 名词解释**
> - **`&`（写在值的前面）**：表示“借用”。`&owned` 的意思是“借 `owned` 来用，不改它”。
> - **`format!`**：一个**宏**（macro），按你给的样式拼出一个新字符串，结果是 `String`。宏是“会写代码的代码”，像印章：编译之前替你盖出一模一样的一段代码。名字后面的 `!` 就是宏的记号。

### 给 C# 程序员：可以这样想

```rust
// &str 就像 ReadOnlySpan<char> —— 看着字符串数据的一个“窗口”
// String 就像一个 char[]，归你所有，可以修改

let borrowed: &str = "I don't own this data";
let owned: String = String::from("I own this data");

// 在两者之间转换
let owned_copy: String = borrowed.to_string();  // 复制一份，归你所有
let borrowed_view: &str = &owned;               // 从归你所有的那个字符串借一个视图
```

变量名把意思说得很明白：`borrowed`（借来的）和 `owned`（拥有的）。后两行是两种类型之间来回转换的办法：`borrowed.to_string()` 是复制一份，得到归你所有的 `String`；`&owned` 是从归你所有的 `String` 那里借来一个 `&str` 视图，不复制。对照上面的比喻：前一行是照着借来的书页，抄进自己的笔记本；后一行只是翻开自己的笔记本给别人看。

> **📖 名词解释**
> - **`char[]`**：C# 里“字符数组”的写法，也就是一排字符。注释把 `String` 比作一个归你所有、可以修改的 `char[]`。

***

## 打印和字符串格式化 {#printing-and-string-formatting}

C# 程序员大量依赖 `Console.WriteLine` 和字符串插值（`$""`）。Rust 的格式化系统同样强大，但用的是宏和格式说明符。

> **📖 名词解释**
> - **字符串插值（string interpolation）**：把变量直接写进字符串里，打印时用变量的值把它填上。C# 的写法是在字符串前面加 `$`，把变量放进 `{}` 里，比如 `$"{name}"`。
> - **格式说明符（format specifier）**：写在 `{}` 里冒号后面的那一小段“排版指令”，比如 `:F2` 表示保留两位小数。
> - **宏（macro）**：会写代码的代码，像印章：编译之前替你盖出一模一样的一段代码。

### 基本输出

先打个比方。

> **💡 生活比喻**
> 程序打印文字有两条通道，像店里的两个喇叭。**stdout**（标准输出）是平时广播用的喇叭，正常的结果都从这儿出来。**stderr**（标准错误输出）是报错专用的喇叭，专门喊“出事了！”。
>
> 对应到程序里：C# 的 `Console.Write`、`Console.WriteLine` 走 stdout，`Console.Error.WriteLine` 走 stderr；Rust 的 `print!`、`println!` 走 stdout，`eprint!`、`eprintln!` 走 stderr（名字开头的 `e` 就是 error，“错误”）。

```csharp
// C# 的输出
Console.Write("no newline");
Console.WriteLine("with newline");
Console.Error.WriteLine("to stderr");

// 字符串插值（C# 6 及以后）
string name = "Alice";
int age = 30;
Console.WriteLine($"{name} is {age} years old");
```

```rust
// Rust 的输出 —— 全都是宏（注意那个 !）
print!("no newline");              // → 输出到 stdout，不换行
println!("with newline");           // → 输出到 stdout，并且换行
eprint!("to stderr");              // → 输出到 stderr，不换行  
eprintln!("to stderr with newline"); // → 输出到 stderr，并且换行

// 字符串格式化（就像 $"" 插值）
let name = "Alice";
let age = 30;
println!("{name} is {age} years old");     // 直接把变量名写进花括号（Rust 1.58+）
println!("{} is {} years old", name, age); // 按位置填参数

// format! 返回一个 String，而不是打印出来
let msg = format!("{name} is {age} years old");
```

Rust 这边，打印用的全都是宏，所以名字后面都跟着 `!`。把变量填进文字有两种办法：一种是像 C# 的插值那样，直接把变量名写进 `{}`（要 Rust 1.58 或更新的版本）；另一种是在 `{}` 后面按顺序列出变量，第一个 `{}` 填第一个，第二个 `{}` 填第二个。不想打印、只想得到拼好的字符串，就用 `format!`。

> **📖 名词解释**
> - **`print!` / `println!`**：两个都是打印，区别只在于 `println!` 打完会换行，`print!` 不换行（名字里的 `ln` 就是 line，“一行”的意思）。
> - **`eprint!` / `eprintln!`**：往 stderr 打印，同样是一个不换行、一个换行。
> - **换行（newline）**：打完这一段，另起一行。
> - **stdout / stderr**：程序输出的两条通道。stdout 是标准输出（standard output），程序平时打印的东西走这里；stderr 是标准错误输出（standard error），专门用来报错和告警。

### 格式说明符

先打个比方。

> **💡 生活比喻**
> 格式化输出像填一张印好的表格：文字里用 `{}` 挖出几个空，冒号后面写的是“这一格怎么填”——留多宽、靠左还是靠右、保留几位小数。
>
> 对应到程序里：`{price:.2}` 是一个空，`.` 后面的 `2` 是“保留 2 位小数”；`{value:>10}` 里的 `>` 是“靠右”，`10` 是“留 10 格宽”。

```csharp
// C# 的格式说明符
Console.WriteLine($"{price:F2}");         // 固定小数位数：  29.99
Console.WriteLine($"{count:D5}");         // 补齐位数的整数：00042
Console.WriteLine($"{value,10}");         // 靠右对齐，宽度 10
Console.WriteLine($"{value,-10}");        // 靠左对齐，宽度 10
Console.WriteLine($"{hex:X}");            // 十六进制：    FF
Console.WriteLine($"{ratio:P1}");         // 百分比：     85.0%
```

```rust
// Rust 的格式说明符
println!("{price:.2}");          // 保留 2 位小数：  29.99
println!("{count:05}");          // 补零，宽度 5：00042
println!("{value:>10}");         // 靠右对齐，宽度 10
println!("{value:<10}");         // 靠左对齐，宽度 10
println!("{value:^10}");         // 居中对齐，宽度 10
println!("{hex:#X}");            // 带前缀的十六进制：0xFF
println!("{hex:08X}");           // 补零的十六进制：000000FF
println!("{bits:#010b}");        // 带前缀的二进制：0b00001010
println!("{big}", big = 1_000_000); // 具名参数
```

两边的写法很像，但有两处不同，容易写错：对齐时，C# 在逗号后面写宽度（`{value,10}`），Rust 要用 `>`、`<`、`^` 写明靠右、靠左还是居中；十六进制，C# 的 `:X` 直接输出 `FF`，Rust 要加 `#` 才会带上 `0x` 前缀（`{hex:#X}`）。

> **📖 名词解释**
> - **对齐（align）和宽度（width）**：宽度是留出多少格；对齐是文字在这几格里靠哪边放，`>` 靠右，`<` 靠左，`^` 居中。
> - **补零（zero-padding）**：位数不够时，在前面补 0，凑够宽度。比如宽度 5 的 `42`，显示成 `00042`。
> - **十六进制（hexadecimal，hex）**：一种逢 16 进一的计数写法，数字用到 0 到 9 和 A 到 F，前面的 `0x` 是它的记号。
> - **二进制（binary）**：只用 0 和 1 的计数写法，前面的 `0b` 是它的记号。
> - **百分比格式**：C# 的 `:P1` 表示“当成百分比显示，保留 1 位小数”。
> - **具名参数（named parameter）**：按名字传进去的值。`println!("{big}", big = 1_000_000);` 的意思是“文字里的 `{big}` 这一格，用 `big` 的值来填”。`1_000_000` 里的下划线只是为了方便认读，它就是一百万。

### 两种打印：Debug 和 Display

先打个比方。

> **💡 生活比喻**
> 同一件商品可以有两套说明。**Debug** 格式像店员手里的**库存清单**，把内部细节都列出来，是给店员（开发者）看的；**Display** 格式像货架上的**价签**，干净好读，是给顾客（用户）看的。
>
> 对应到程序里：`{:?}` 用 Debug 格式，`{}` 用 Display 格式。

```rust
// {:?}  —— Debug trait（给开发者看的，可以自动派生）
// {:#?} —— 排版好看的 Debug（带缩进、分多行）
// {}    —— Display trait（给用户看的，必须自己动手实现）

#[derive(Debug)] // 自动生成 Debug 输出
struct Point { x: f64, y: f64 }

let p = Point { x: 1.5, y: 2.7 };

println!("{:?}", p);   // Point { x: 1.5, y: 2.7 }   —— 紧凑的调试输出
println!("{:#?}", p);  // Point {                     —— 排版好看的调试输出
                        //     x: 1.5,
                        //     y: 2.7,
                        // }
// println!("{}", p);  // ❌ 错误：Point 没有实现 Display

// 想给用户看，就实现 Display：
use std::fmt;

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}
println!("{}", p);    // (1.5, 2.7)  —— 对用户友好
```

```csharp
// C# 里大致对应的东西：
// {:?}  ≈ object.GetType().ToString()，或者用反射（reflection）把对象的内容倒出来看
// {}    ≈ object.ToString()
// 在 C# 里你重写 ToString()；在 Rust 里你实现 Display
```

为什么要分成两种？因为同一份数据，给开发者看和给用户看，想看到的东西不一样。开发者想看到内部结构，所以 `Debug` 把字段名和值全列出来，而且编译器能替你自动写好（`#[derive(Debug)]`）。用户只想看一个干净的 `(1.5, 2.7)`，这得你自己动手给类型实现 `Display`。

> **📖 名词解释**
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。一个类型把清单上的事都做到了，就叫“实现了这个 trait”。`Debug` trait 管的是“怎样用调试格式打印自己”，`Display` trait 管的是“怎样用给用户看的格式打印自己”。
> - **派生（derive）**：让编译器自动替你写好一段固定套路的代码。`#[derive(Debug)]` 的意思是“请编译器自动给 `Point` 写好 Debug 打印”。
> - **`impl ... for ...`**：“给某个类型实现某个 trait”的写法。`impl fmt::Display for Point` 就是“给 `Point` 实现 `Display`”。
> - **`fmt` 方法和 `f`**：`fmt` 是 `Display` 清单上规定要做的那件事，它决定这个类型用 `{}` 打印出来长什么样。`f` 是调用它时传进来的格式化工具，你用 `write!` 往上面写什么，打印出来就是什么。
> - **反射（reflection）**：一种让程序在运行时查看“一个对象是什么类型、里面有什么”的办法。
> - **重写（override）**：把一个类原来就有的方法，改成自己的写法。C# 里所有类型都有 `ToString()`，你重写它；Rust 里你给自己的类型实现 `Display`。

### 速查表

| C# | Rust | 结果 |
|----|------|--------|
| `Console.WriteLine(x)` | `println!("{x}")` | Display 格式 |
| `$"{x}"`（字符串插值） | `format!("{x}")` | 返回 `String` |
| `x.ToString()` | `x.to_string()` | 需要有 `Display` trait |
| 重写 `ToString()` | `impl Display` | 给用户看的输出 |
| 调试器里的显示 | `{:?}` 或 `dbg!(x)` | 给开发者看的输出 |
| `String.Format("{0:F2}", x)` | `format!("{x:.2}")` | 格式化好的 `String` |
| `Console.Error.WriteLine` | `eprintln!()` | 写到 stderr |

> **📖 名词解释**
> - **`dbg!`**：一个调试用的宏，把一个表达式的值打印到 stderr，给开发者看。
> - **调试器（debugger）**：一种工具，能让程序停下来一步一步跑，边跑边看每个变量的值。表里的“调试器里的显示”，就是变量在调试器窗口里显示出来的样子。

***

## 类型强制转换和类型转换 {#type-casting-and-conversions}

C# 有**隐式转换**（implicit conversion），有显式的强制转换，写法是 `(int)x`，还有 `Convert.To*()` 这一类方法。Rust 更严格——没有隐式的数值转换。

> **📖 名词解释**
> - **隐式转换（implicit conversion）**：程序不声不响地替你把一种类型变成另一种（“隐式”就是“不明说”）。
> - **强制转换（cast）**：你在代码里明写出来的转换，比如 `(int)x` 的意思是“把 `x` 当作 `int` 来用”。
> - **`Convert.To*()`**：C# 自带的一组转换方法，名字都是 `Convert.To` 后面接类型名，`*` 是通配符，代表各种类型，比如 `Convert.ToInt32`。

### 数字转换

这一节讲的是：一个数本来是某种类型，想把它当成另一种类型来用，该怎么办。C# 和 Rust 的做法差别很大。先打个比方。

> **💡 生活比喻**
> 把每一种数字类型想成一个**大小固定的盒子**。`byte`（Rust 里叫 `u8`）是最小的盒子之一，只能装 0 到 255；`int`（`i32`）、`long`（`i64`）的盒子要大得多。
>
> - 把小盒子里的数倒进大盒子，肯定装得下。这叫**拓宽**（widening）。
> - 把大盒子里的数倒进小盒子，就可能装不下，多出来的部分会丢掉。这叫**收窄**（narrowing）。
>
> C# 的规矩是：倒进大盒子不用你操心；倒进小盒子必须你自己动手倒，可是倒了以后丢了多少，它不告诉你。Rust 的规矩更严：**不管是倒进大盒子还是小盒子，都得你自己动手，在代码里明明白白写出来。**
>
> 对应到程序里：盒子是数字类型；“倒”就是类型转换；“自己动手、明明白白写出来”，就是下面说的显式转换。

> **📖 名词解释**
> - **隐式转换（implicit conversion）**：你没有写“转换”，程序自己悄悄替你转了。“隐式”就是“不明说”。C# 代码里的 `long big = small;` 就是一次隐式转换：`small` 是 `int`，直接放进 `long` 变量里，什么都没写。
> - **显式转换（explicit conversion）**：你亲自动手，在代码里明明白白写出来。C# 写成 `(int)3.14`，Rust 写成 `small as i64`。
> - **截断（truncate）**：把小数部分直接砍掉，不是四舍五入。`3.14` 截断以后是 `3`。
> - **溢出（overflow）和回绕（wrap）**：数太大，超出了盒子能装的范围，叫溢出。`u8` 只能装 0 到 255，一共 256 个数；数到 255 再往后数 1，就绕回 0，这叫回绕。所以 `300` 回绕以后落在 `44` 上（300 − 256 = 44）。

```csharp
// C# —— 隐式转换和显式转换
int small = 42;
long big = small;              // 隐式拓宽：可以
double d = small;              // 隐式拓宽：可以
int truncated = (int)3.14;     // 显式收窄：得到 3
byte b = (byte)300;            // 悄悄溢出：得到 44

// 安全的转换
if (int.TryParse("42", out int parsed)) { /* ... */ }
```

```rust
// Rust —— 所有数字转换都必须显式写出来
let small: i32 = 42;
let big: i64 = small as i64;       // 拓宽：用 'as' 显式写出来
let d: f64 = small as f64;         // 整数变浮点数：显式写出来
let truncated: i32 = 3.14_f64 as i32; // 收窄：得到 3（截断）
let b: u8 = 300_u16 as u8;        // 溢出：回绕成 44（和 C# 的 unchecked 一样）

// 用 TryFrom 做安全转换
use std::convert::TryFrom;
let safe: Result<u8, _> = u8::try_from(300_u16); // Err —— 超出范围
let ok: Result<u8, _>   = u8::try_from(42_u16);  // Ok(42)

// 解析字符串 —— 返回 Result，而不是“bool + out 参数”
let parsed: Result<i32, _> = "42".parse::<i32>();   // Ok(42)
let bad: Result<i32, _>    = "abc".parse::<i32>();  // Err(ParseIntError)

// 用 turbofish 写法：
let n = "42".parse::<f64>().unwrap(); // 42.0
```

两段代码对照着看，要记住三件事：

- **Rust 里所有数字转换都要显式写出来。** 连拓宽也不例外：C# 里直接写 `long big = small;`，Rust 里要写 `small as i64`。
- **`as` 不负责安全。** 收窄的时候，它该截断就截断（`3.14` 变成 `3`），该回绕就回绕（`300` 变成 `44`），一声不响，和 C# 里不检查溢出的 `(byte)300` 一个样。所以拿不准装不装得下的时候，别用 `as`。
- **想要安全，就用会检查的办法。** Rust 代码的后半段用的就是这种办法：`try_from` 和 `parse`。先打个比方。

> **💡 生活比喻**
> 用 `as` 做收窄转换，像把一大桶水**硬倒进小杯子**：装不下的部分溢掉了，也没有人提醒你。
> 用 `try_from` 做转换，像**先看一眼杯子上标的容量**：装得下才倒；装不下，就明白告诉你“装不下”，不会让你误以为都倒进去了。
>
> 对应到程序里：那句“装不下”是 `Err`，里面写着失败的原因；“倒好了，给你”是 `Ok`，里面放着转好的数。`Ok` 和 `Err` 都装在一个叫 `Result` 的盒子里，盒子里只会是其中一种。

`u8::try_from(300_u16)` 发现 `300` 超出了 `u8` 的范围，交回的就是 `Err`；`u8::try_from(42_u16)` 装得下，交回 `Ok(42)`。

再往后，是把文字变成数的转换，叫**解析（parse）**，比如把 `"42"` 读成整数 `42`。两边的办法也不一样：

- C# 的写法是 `int.TryParse("42", out int parsed)`：成功还是失败，用一个 `bool` 值（真或假）告诉你；转出来的数，要从 `out` 参数里取。两样东西分在两处。
- Rust 的 `parse()` 只交回**一样东西**：一个 `Result`。成功时是 `Ok(42)`；失败时是 `Err(...)`，括号里写着错在哪里。`"abc"` 不是数字，所以 `"abc".parse::<i32>()` 得到的是 `Err(ParseIntError)`。
- 末尾的 `.unwrap()` 意思是“把 `Ok` 里的数直接取出来”。要是里面装的是 `Err`，程序就会恐慌（panic），也就是报错停下。

> **📖 名词解释**
> - **`as`**：Rust 里转换数字类型的写法，写在值的后面，比如 `small as i64`，意思是“把 `small` 当作 `i64` 来用”。它不检查结果对不对。
> - **`unchecked`（不检查）**：C# 里的一种状态，意思是“溢出了也不报错”。C# 默认就是这样，所以 `(byte)300` 会悄悄变成 `44`。
> - **`TryFrom` 和 `try_from`**：一张写着“可以试着转换”的能力清单（trait）。`u8::try_from(x)` 的意思是“试着把 `x` 转成 `u8`”。
> - **`Result`**：一次操作的成功或失败。成功时是 `Ok(结果)`，失败时是 `Err(错误原因)`。写成 `Result<u8, _>`，意思是“成功时得到一个 `u8`；失败时的错误类型先用 `_` 代替，让编译器自己推断”。
> - **`ParseIntError`**：把文字解析成整数时出的错。`Parse` 是解析，`Int` 是整数，`Error` 是错误。
> - **恐慌（panic）和 `unwrap()`**：恐慌是程序报错并停下。`unwrap()` 把 `Result` 里 `Ok` 的结果取出来；要是里面是 `Err`，程序就会恐慌。
> - **`out` 参数**：C# 的一种写法。调用函数时多交一个空位，函数把额外的结果放进这个空位里带回来。
> - **turbofish 写法**：在 `parse()` 后面写 `::<i32>`，明白告诉 Rust“我要解析成 `i32`”。这个 `::<>` 看起来像一条鱼，大家就给它起了个外号，叫 turbofish。

### 字符串转换

这一节先把数字变成文字，再把文字变回数字，最后是 `String` 和 `&str` 之间的来回转换。前半章讲过：`String` 是你自己**拥有**的文字，`&str` 是**借来**看的文字。

> **💡 生活比喻**
> 把数字变成文字，像把电话号码**写在本子上**；把文字解析回数字，像**照着本子念出来**。本子上写的要是不像号码，比如是一串字母，你就念不出来，只能说明“这里不对”。
>
> 对应到程序里：“写在本子上”是 `to_string()`；“照着念”是 `parse()`；“念不出来”在 C# 里叫抛出异常，在 Rust 里是交回 `Err`，要是用了 `unwrap()`，就是恐慌（panic）。

```csharp
// C#
int n = 42;
string s = n.ToString();          // 得到 "42"
string formatted = $"{n:X}";
int back = int.Parse(s);          // 转回 42；转不了就抛出异常
bool ok = int.TryParse(s, out int result);
```

```rust
// Rust —— to_string() 靠的是 Display，parse() 靠的是 FromStr
let n: i32 = 42;
let s: String = n.to_string();            // "42"（用的是 Display trait）
let formatted = format!("{n:X}");         // "2A"
let back: i32 = s.parse().unwrap();       // 42，否则恐慌（panic）
let result: Result<i32, _> = s.parse();   // Ok(42) —— 安全的版本

// &str ↔ String 的转换（Rust 里最常见的转换）
let owned: String = "hello".to_string();    // &str → String
let owned2: String = String::from("hello"); // &str → String（效果一样）
let borrowed: &str = &owned;               // String → &str（不花代价，只是借用一下）
```

C# 代码里有一行没写注释：`string formatted = $"{n:X}";`。它的意思是“把 `n` 按十六进制写成文字”，`42` 的十六进制是 `2A`。Rust 里对应的写法是 `format!("{n:X}")`，得到的结果也是 `"2A"`。

把文字转回数字时，两边的“出错会怎样”值得比一比：

- C# 的 `int.Parse(s)` 转不了就**抛出异常**；Rust 的 `s.parse().unwrap()` 转不了就**恐慌**。两个都会让程序出错停下。
- C# 的 `int.TryParse(s, out int result)` 用 `bool` 值报告成败；Rust 的 `let result: Result<i32, _> = s.parse();` 把 `Result` 原样留着，不用 `unwrap()`。注释说它是“安全的版本”，就是因为它出错时不会停下，只是交回一个 `Err`。

Rust 代码的最后三行，是 `&str` 和 `String` 之间的来回转换。注释说，这是 Rust 里最常见的转换。

- 从 `&str` 到 `String`：**抄一份自己拥有的**。`"hello".to_string()` 和 `String::from("hello")` 两种写法效果一样。
- 从 `String` 到 `&str`：**借用一下**，写 `&owned` 就行。不复制任何东西，所以注释说它“不花代价”（free）。

> **📖 名词解释**
> - **`Display` trait**：一张“怎样显示成给人看的文字”的能力清单。前半章讲过，用 `{}` 打印靠的就是它。`n.to_string()` 也靠它：照着清单上的规矩，把数字写成文字。
> - **`FromStr` trait**：一张“怎样从一段文字读出自己”的能力清单。`parse()` 照着这张清单，把 `"42"` 读成整数 `42`。
> - **抛出异常（throw exception）**：C# 程序报错的一种方式。出错时程序不再往下走，直接报错，除非有人写好了“接住这个错”的代码。
> - **十六进制（hexadecimal）**：一种逢 16 进一的计数写法，数字用到 0 到 9 和字母 A 到 F。`42` 写成十六进制是 `2A`。

### 引用转换（Rust 没有继承，不能这样强制转换！）

这一节讲的是另一类转换：不换数字的类型，而是把一个东西“当成另一种类型来看待”。这要用到 C# 的**继承**（inheritance）。先打个比方。

> **💡 生活比喻**
> C# 的类型像一棵**家谱树**：`Animal`（动物）在上一辈，`Dog`（狗）在下一辈，狗是一种动物。
>
> - 把一只狗说成“一只动物”，永远不错。这叫**向上转型**（upcast）。
> - 反过来，把“一只动物”硬说成“一只狗”，就可能错：它也许是一只猫。这叫**向下转型**（downcast），所以要先确认。
>
> Rust 没有这棵家谱树。它的办法更像一个**贴了标签的盒子**：盒子上直接写明“里面是狗”还是“里面是猫”。你一看标签就知道，用不着猜。
>
> 对应到程序里：家谱树是继承；贴了标签的盒子是**枚举**（enum），也就是“多选一”的盒子，`Animal::Dog` 和 `Animal::Cat` 是它的两种情况。

```csharp
// C# —— 向上转型和向下转型
Animal a = new Dog();              // 向上转型（隐式）
Dog d = (Dog)a;                    // 向下转型（显式，可能抛出异常）
if (a is Dog dog) { /* ... */ }    // 用模式匹配做安全的向下转型
```

```rust
// Rust —— 没有继承，也就没有向上转型、向下转型
// 想要多态，就用 trait 对象：
let animal: Box<dyn Animal> = Box::new(Dog);

// “向下转型”要用 Any trait（很少用得上）：
use std::any::Any;
if let Some(dog) = animal_any.downcast_ref::<Dog>() {
    // 使用 dog
}
// 实际写代码时，用枚举代替向下转型：
enum Animal {
    Dog(Dog),
    Cat(Cat),
}
match animal {
    Animal::Dog(d) => { /* 使用 d */ }
    Animal::Cat(c) => { /* 使用 c */ }
}
```

C# 代码里，`a` 指的是一只狗，可它的类型写的是 `Animal`。想把它当回 `Dog` 用，有两条路：`(Dog)a` 是硬转，转错了就抛出异常；`a is Dog dog` 先确认“它真是狗吗”，是，才交给变量 `dog`，所以注释说这是安全的向下转型。

Rust 代码分三段，说的是三种做法：

- **第一段，trait 对象。** Rust 没有继承，想要多态，可以用 `Box<dyn Animal>`：一个收纳盒，里面可以放任何“会做 `Animal` 这张能力清单上的事”的东西，比如一只 `Dog`。你不用知道它到底是哪种动物，都能把它当动物用。
- **第二段，`Any` trait。** 要是非要问一句“你其实是狗吗”，得靠 `Any` trait 的 `downcast_ref`。注释说了，这很少用得上。
- **第三段，枚举。** 平时真正该用的办法。先定义一个枚举 `Animal`，它只有两种情况：`Dog(Dog)` 和 `Cat(Cat)`，盒子上写着是狗还是猫，里面也装着那只狗或猫。后面的 `match` 负责看标签：是狗，就把里面的 `Dog` 取出来，叫它 `d`；是猫，就把 `Cat` 取出来，叫它 `c`。

> **📖 名词解释**
> - **引用（reference）**：指向某个东西的“指路条”。变量里存的不是东西本身，而是“东西在哪里”。
> - **继承（inheritance）**：C# 的一种做法。一个类型（子类，比如 `Dog`）可以继承另一个类型（父类，比如 `Animal`），子类算作父类的一种。Rust 没有继承。
> - **向上转型（upcast）和向下转型（downcast）**：把子类当父类用，是向上转型；把父类当子类用，是向下转型。
> - **模式匹配（pattern match）**：先看一眼“它到底是什么”，对上了，再把里面的东西取出来用。C# 的 `a is Dog dog` 的意思是：“`a` 要是狗，就把它当成 `Dog`，交给变量 `dog`”。
> - **多态（polymorphism）**：同一段代码能对付好几种不同的类型。不必知道它具体是哪种，都能照“动物”来用。
> - **trait 对象（trait object）**：写成 `dyn Animal`，意思是“任何一个会做 `Animal` 这张能力清单上的事的类型”。`Box` 是一个收纳盒（智能指针），`Box<dyn Animal>` 就是“盒子里装着某种会当动物的东西”。
> - **`Any` trait**：一张“任何类型都有”的能力清单。靠它才能用 `downcast_ref` 问一句“你其实是 `Dog` 吗？”
> - **`downcast_ref::<Dog>()`**：试着把东西当成 `Dog` 借来看。是狗，就给出 `Some`，里面是借来的那只狗；不是，就给出 `None`。
> - **`Option`、`Some` 和 `None`**：盒子里可能有，也可能没有。`Some` 是有，`None` 是没有。
> - **`if let`**：`if let Some(dog) = ...` 的意思是“结果要是 `Some`，就把里面的东西取出来，叫它 `dog`，再做花括号里的事；要是 `None`，就跳过”。
> - **`match`**：把所有情况列出来，一条一条对号入座的写法。这里列了狗和猫两种情况。

### 速查表

| C# | Rust | 说明 |
|----|------|-------|
| `(int)x` | `x as i32` | 会截断、会回绕的强制转换 |
| 隐式拓宽 | 必须写 `as` | 没有隐式的数字转换 |
| `Convert.ToInt32(x)` | `i32::try_from(x)` | 安全，返回 `Result` |
| `int.Parse(s)` | `s.parse::<i32>().unwrap()` | 失败时会恐慌（panic） |
| `int.TryParse(s, out n)` | `s.parse::<i32>()` | 返回 `Result<i32, _>` |
| `(Dog)animal` | 没有这种写法 | 改用枚举或 `Any` |
| `as Dog` / `is Dog` | `downcast_ref::<Dog>()` | 靠 `Any` trait；更推荐枚举 |

表里的 `Convert.ToInt32(x)` 是 C# 自带的转换工具，意思是“把 `x` 转成 `int`”。表里说它“安全”，所以对应的 Rust 写法也是会检查的 `i32::try_from(x)`。

***

## 注释和文档

这一节暂时离开类型转换，讲两件事：怎样在代码里写注释，怎样用注释生成文档。先打个比方。

> **💡 生活比喻**
> 普通注释像你在课本旁边用铅笔写的**批注**：写给自己或同学看，帮人理解。课本正文（代码本身）一个字没变，计算机也完全不理会这些批注。
> 文档注释像家电随箱附带的**说明书**：和产品装在同一个箱子里，专门告诉用的人“这是干什么用的、怎么用”。
>
> 对应到程序里：批注是普通注释，用 `//` 或 `/* */` 写；说明书是文档注释，写在 `///` 后面。

### 普通注释

```csharp
// C# 的注释
// 单行注释
/* 多行
   注释 */

/// <summary>
/// XML 文档注释
/// </summary>
/// <param name="name">用户的名字</param>
/// <returns>一句问候语</returns>
public string Greet(string name)
{
    return $"Hello, {name}!";
}
```

C# 代码里示范了三种注释。`//` 后面是单行注释，写到行尾为止；`/*` 和 `*/` 夹住的是多行注释，可以写好几行；连续几行 `///` 开头的是 XML 文档注释。文档注释里夹着带尖括号的标签：`<summary>` 是概述，`<param>` 说明参数，`<returns>` 说明返回值。这几行文档注释贴在函数 `Greet` 的头上，说的就是这个函数。

```rust
// Rust 的注释
// 单行注释
/* 多行
   注释 */

/// 文档注释（和 C# 的 /// 类似）
/// 这个函数按名字向用户问好。
/// 
/// # 参数
/// 
/// * `name` —— 用户的名字，是一个字符串切片（string slice）
/// 
/// # 返回
/// 
/// 一个 `String`，装着问候语
/// 
/// # 示例
/// 
/// ```
/// let greeting = greet("Alice");
/// assert_eq!(greeting, "Hello, Alice!");
/// ```
pub fn greet(name: &str) -> String {
    format!("Hello, {}!", name)
}
```

Rust 的前几种注释和 C# 一模一样：`//` 是单行注释，`/* */` 是多行注释，`///` 是文档注释。不一样的是文档注释的内容：里面可以用和正文一样的 Markdown 写法，`# 参数`、`# 返回`、`# 示例`是小标题，`*` 开头的是列表项，三个反引号包起来的是一段示例代码。

这段文档注释说的是：函数 `greet` 按名字向用户问好；参数 `name` 是用户的名字，类型是字符串切片；返回一个 `String`，装着问候语；示例里先调用 `greet("Alice")`，再用 `assert_eq!` 检查结果是不是 `"Hello, Alice!"`。

> **📖 名词解释**
> - **注释（comment）**：写给人看的说明。计算机不执行它，程序运行时它也不存在。
> - **文档注释（documentation comment）**：专门用来说明紧跟着它的那个函数（或类型）的注释，写在 `///` 后面。工具能把它收进生成的文档里。
> - **XML 文档注释**：C# 的文档注释写法，`///` 后面夹着带尖括号的标签，比如 `<summary>`（概述）、`<param>`（参数）、`<returns>`（返回值）。
> - **字符串切片（string slice）**：就是 `&str`，前半章讲过的那种“借来看的文字”。
> - **`assert_eq!`**：一条检查：比较两个值是不是相等，不相等就报错。名字后面的 `!` 表示它是一个**宏（macro）**——会写代码的代码，像印章：编译之前替你盖出一模一样的一段代码。
> - **Markdown**：一种给文字做标记的写法，用符号表示标题、列表、代码块。Rust 的文档注释里可以直接用这种写法。

### 生成文档

```bash
# Generate documentation (like XML docs in C#)
cargo doc --open

# Run documentation tests
cargo test --doc
```

这个代码块里是两条命令，用中文说一下它们的意思：

- `cargo doc --open`：生成文档，作用类似 C# 的 XML 文档注释。`Cargo` 是 Rust 的管家工具，这一条命令会把项目里所有文档注释收集起来，做成一套网页；`--open` 的意思是“做完以后自动在浏览器里打开”。
- `cargo test --doc`：运行文档测试。也就是把文档注释里写的示例代码真的跑一遍，检查它们的结果对不对。上面 `greet` 的示例里那句 `assert_eq!`，检查的就是这个。

> **📖 名词解释**
> - **`cargo doc`**：让 `Cargo` 生成文档的命令。
> - **文档测试（doc test）**：写在文档注释里的示例代码，可以当作测试来运行。文档里的例子要是写错了，测试就会报出来。

---

## 练习

<details>
<summary><strong>🏋️ 练习：类型安全的温度</strong>（点击展开）</summary>

写一个 Rust 程序，做到下面四件事：
1. 用 `const` 声明一个常量，表示摄氏度的绝对零度（`-273.15`）
2. 用 `static` 声明一个计数器，记录一共做了多少次转换（用 `AtomicU32`）
3. 写一个函数 `celsius_to_fahrenheit(c: f64) -> f64`，遇到低于绝对零度的温度就拒绝转换，办法是返回 `f64::NAN`
4. 演示遮蔽：先把字符串 `"98.6"` 解析成 `f64`，再把它转换

> **📖 名词解释**
> - **绝对零度（absolute zero）**：大约是摄氏 `-273.15` 度，没有比它更低的温度。
> - **`const` 和 `static`**：都是给整个程序共用的值起名字。`const` 声明的是**常量**（constant），值在编译时就定下来了。`static` 声明的是**静态变量**（static variable），程序运行的整个期间它都在，整个程序只有这一份。计数器要在程序运行时不停改动，这是 `const` 做不到的，所以这里用 `static`。
> - **`AtomicU32`**：一个“原子”的 32 位无符号整数，这里拿它当计数器。“原子”（atomic）的意思是：哪怕几个线程同时来改它，每次改动也都是完整的一次，不会你改一半、我改一半，最后数乱了。线程就是程序里一条独立干活的流水线，可以想成一个工人。
> - **`fetch_add` 和 `load`**：`AtomicU32` 自带的两个方法。`fetch_add(1, ...)` 是“加 1”；`load(...)` 是“读出现在的值”。
> - **`Ordering::Relaxed`**：调用上面两个方法时要一起写上的参数，管的是“这次改动，别的工人要多快才能看到”。`Relaxed`（宽松）是最省事的一档，只保证计数本身不出错。这里只是数次数，用它就够了。
> - **`f64::NAN`**：一个特殊的浮点数值，意思是“不是数”（Not a Number）。这里拿它当信号，表示“这个温度我不转”。
> - **遮蔽（shadowing）**：前半章讲过：用同一个名字再声明一个新变量，新变量把旧变量挡住。参考答案里三个 `temp` 是三个不同的变量。

<details>
<summary>🔑 参考答案</summary>

```rust
use std::sync::atomic::{AtomicU32, Ordering};

const ABSOLUTE_ZERO_C: f64 = -273.15;
static CONVERSION_COUNT: AtomicU32 = AtomicU32::new(0);

fn celsius_to_fahrenheit(c: f64) -> f64 {
    if c < ABSOLUTE_ZERO_C {
        return f64::NAN;
    }
    CONVERSION_COUNT.fetch_add(1, Ordering::Relaxed);
    c * 9.0 / 5.0 + 32.0
}

fn main() {
    let temp = "98.6";           // &str
    let temp: f64 = temp.parse().unwrap(); // 遮蔽成 f64
    let temp = celsius_to_fahrenheit(temp); // 遮蔽成华氏度
    println!("{temp:.1}°F");
    println!("Conversions: {}", CONVERSION_COUNT.load(Ordering::Relaxed));
}
```

参考答案里有三处值得看一眼：

- `celsius_to_fahrenheit` 先做检查：`c` 要是比绝对零度还低，就立刻返回 `f64::NAN`，后面的计数和换算都不做。检查通过了，才给计数器加 1，再做换算（摄氏度乘 9.0、除以 5.0，再加 32.0，就是华氏度）。
- `main` 里三个 `temp` 名字相同，其实是三个变量。第一个是文字 `"98.6"`；第二个由 `temp.parse()` 解析而来，所以要在左边写明 `: f64`，`parse()` 才知道该解析成什么；第三个装的是换算好的华氏度。
- 最后两行 `println!` 打印结果：`{temp:.1}` 里的 `.1` 表示保留一位小数；`{}` 那里会填进从计数器读出来的数。

</details>
</details>

***
