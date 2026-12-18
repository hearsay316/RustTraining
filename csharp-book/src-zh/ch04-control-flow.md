## 函数和方法有什么区别 {#functions-vs-methods}

> **你将学到什么：** Rust 和 C# 里函数和方法的写法有什么不同；表达式和语句之间那条至关重要的分界线；
> `if`、`match`、`loop`、`while`、`for` 的写法；还有 Rust 以表达式为中心的设计，是怎样让你用不着三元运算符的。
>
> **难度：** 🟢 入门

这一章讲的是**控制流程**（control flow）：程序运行的时候，哪一步要做、哪一步跳过、哪一步重复做，都由它决定。这一章先讲函数怎么写，再讲条件和循环，每一步都和 C# 的写法对照着看。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **控制流程**（control flow）：程序往下走的“路线”。最常见的三种写法是：“满足条件才做”的 `if`，“重复做”的循环，和“对号入座，选一种情况做”的 `match` 匹配。
> - **函数**（function）：给一段代码起个名字，以后喊这个名字，就能让它从头到尾跑一遍。可以往里面交东西，它也可以交回东西。
> - **方法**（method）：写在类里面的函数。C# 的函数都写在类（class）里，所以都叫方法；Rust 的函数可以单独写出来，不用放进类里。
> - **表达式**（expression）：会算出一个值的一段代码。比如 `1 + 2` 算出 `3`；`x > 10` 算出 `true` 或者 `false`。
> - **语句**（statement）：只是“做一件事”的代码，不交出任何值。
> - **C#**：另一门编程语言。这本书假定你已经会写 C#，所以常常拿 Rust 的写法和它对比。

### C# 里怎样声明函数

```csharp
// C# —— 写在类里面的方法
public class Calculator
{
    // 实例方法
    public int Add(int a, int b)
    {
        return a + b;
    }
    
    // 静态方法
    public static int Multiply(int a, int b)
    {
        return a * b;
    }
    
    // 带 ref 参数的方法
    public void Increment(ref int value)
    {
        value++;
    }
}
```

这段 C# 代码声明了一个叫 `Calculator`（计算器）的类，类里装了三个方法，正好是三种常见的写法：

- `Add` 是**实例方法**（instance method）：要先造出一个 `Calculator` 对象，再由这个对象去调用它。
- `Multiply` 是**静态方法**（static method）：写上了 `static`，不用造对象，直接用类名就能调用。
- `Increment` 带一个 `ref` 参数：调用它时要把变量“本身”交进去，这样方法里把 `value` 加 1，外面那个变量也真的跟着加 1。

每个方法名前面的 `int` 是返回值的类型，表示这个方法会交回一个整数；`void` 表示什么都不返回。`public` 表示“公开”，别的代码也可以调用它。

> **📖 名词解释**
> - **类**（class）和**对象**（object）：类像一张设计图，对象是照着设计图造出来的一个具体的东西。类也把相关的函数装在一起。
> - **实例方法**（instance method）：要先造出一个对象才能调用的方法。
> - **静态方法**（static method）：不用造对象，直接用类名调用的方法。
> - **`ref` 参数**：参数前面写了 `ref`，方法拿到的就是调用者那个变量本身，而不是它的一份复制品。方法里改它，外面的变量也跟着变。
> - **`return`**：让方法到此结束，并把后面的值交回去。

### Rust 里怎样声明函数

```rust
// Rust —— 独立的函数
fn add(a: i32, b: i32) -> i32 {
    a + b  // 最后一个表达式用不着写 return
}

fn multiply(a: i32, b: i32) -> i32 {
    return a * b;  // 明写 return 也完全可以
}

// 带可变引用的函数
fn increment(value: &mut i32) {
    *value += 1;
}

fn main() {
    let result = add(5, 3);
    println!("5 + 3 = {}", result);
    
    let mut x = 10;
    increment(&mut x);
    println!("After increment: {}", x);
}
```

Rust 这边没有类，函数直接单独写出来。逐个看：

- `fn` 是 Rust 用来声明函数的关键字。`fn add(a: i32, b: i32) -> i32` 读作：函数叫 `add`，接收两个参数 `a` 和 `b`，都是 `i32` 整数；`->` 后面写返回值的类型，这里也是 `i32`。
- `add` 的函数体只有一行 `a + b`，后面既没有分号，也没有 `return`。在 Rust 里，函数最后一个表达式算出的值，就是这个函数的返回值。`multiply` 里明明白白写了 `return a * b;`，这样写也完全可以。
- `increment` 对应 C# 里带 `ref` 的 `Increment`。它的参数写成 `value: &mut i32`，意思是“可变引用”：把外面那个变量借进来，而且允许修改它。`*value += 1` 就是顺着这个引用，把外面那个数加 1。

`main` 是程序的入口。运行起来会打印两行：`add(5, 3)` 算出 8，所以第一行是 `5 + 3 = 8`；`x` 原来是 10，调用 `increment(&mut x)` 时用 `&mut x` 把它可变地借了出去，加 1 以后变成 11，所以第二行是 `After increment: 11`。

> **📖 名词解释**
> - **关键字**（keyword）：语言专门留给自己用的单词，各有固定的含义，比如 `fn`、`let`、`if`、`loop`。
> - **参数**（parameter）：调用函数时交给它的值。`a: i32` 读作“参数 `a` 是一个 `i32` 整数”，类型写在名字后面。
> - **返回值**（return value）：函数交回给调用者的值。`-> i32` 表示“返回一个 `i32` 整数”。
> - **可变引用**（mutable reference，写作 `&mut`）：借用的一种。借用是向主人借来用一用；普通的借用只能看，可变引用还能改。它对应 C# 里的 `ref` 参数。第 7 章细讲。
> - **解引用**（dereference，写作 `*`）：顺着引用走到被借的那个值本身。`*value += 1` 就是“把引用指向的那个数加 1”。

### 表达式和语句的区别（很重要！） {#expression-vs-statement-important}

```mermaid
graph LR
    subgraph "C# —— 语句"
        CS1["if (cond)"] --> CS2["return 42;"]
        CS1 --> CS3["return 0;"]
        CS2 --> CS4["值靠 return 送出去"]
        CS3 --> CS4
    end
    subgraph "Rust —— 表达式"
        RS1["if cond"] --> RS2["42（不写分号）"]
        RS1 --> RS3["0（不写分号）"]
        RS2 --> RS4["代码块本身就是值"]
        RS3 --> RS4
    end

    style CS4 fill:#bbdefb,color:#000
    style RS4 fill:#c8e6c9,color:#000
```

这张图把 C# 和 Rust 的做法并排画了出来，箭头要从左往右读（`cond` 是 condition 的缩写，意思是“条件”）。左边是 C#：`if` 判断完条件，走的是 `return 42;` 或者 `return 0;` 这两条语句，值是靠 `return` 这句话送出函数的。右边是 Rust：`if` 判断完条件，直接挑出一个表达式来算，`42` 或者 `0`，两个都不写分号；算出来的值就是整个代码块的值，用不着 `return`。

> **💡 生活比喻**
> 把表达式想成一台榨汁机：放进去水果，它就递出一杯果汁，你可以拿杯子去接，这个杯子就是变量。语句像一台只管做事的机器：事情做了，但不往外递东西，拿杯子去接也接不到。
>
> C# 的 `if` 像那台只管做事的机器：它只负责挑“走哪条路”，值要另外靠 `return` 这句话才递得出来。Rust 的 `if` 本身就是榨汁机：它挑中的那个分支算出的值，就是它递出来的“果汁”，拿一个变量就能接住。

> **📖 名词解释**
> - **代码块**（block）：用一对花括号 `{}` 括起来的几行代码。
> - **分号规矩**：在 Rust 里，代码块最后一个表达式后面不写分号，它的值才是代码块的值；写了分号，它就只是一条语句，值就递不出来了。
> - **三元运算符**（ternary operator）：C# 里 `条件 ? 值1 : 值2` 这种写法，意思是“条件成立取值1，不成立取值2”。因为它要用到三个东西，所以叫“三元”。Rust 没有这个运算符，因为 `if` 自己就能给出值。

```csharp
// C# —— 语句和表达式
public int GetValue()
{
    if (condition)
    {
        return 42;  // 语句
    }
    return 0;       // 语句
}
```

```rust
// Rust —— 任何东西都可以是表达式
fn get_value(condition: bool) -> i32 {
    if condition {
        42  // 表达式（不写分号）
    } else {
        0   // 表达式（不写分号）
    }
    // if-else 代码块本身就是一个会给出值的表达式
}

// 还可以写得更简单
fn get_value_ternary(condition: bool) -> i32 {
    if condition { 42 } else { 0 }
}
```

两段代码做的是同一件事：条件成立时给出 42，不成立时给出 0。

C# 版的 `GetValue` 靠两条 `return` 语句把值送出去。`if` 自己没有值，所以花括号外面接不到东西。

Rust 版的 `get_value` 一句 `return` 都没写。花括号里的 `42` 和 `0` 后面不带分号，所以它们是表达式，各有自己的值；整个 `if`-`else` 代码块的后面也没有分号，所以这个代码块就是函数的返回值。第二个函数 `get_value_ternary` 把同样的逻辑压成了一行，名字里的 ternary（三元）是在提醒你：它干的正是 C# 三元运算符的活儿。

### 函数的参数和返回类型

```rust
// 没有参数，也没有返回值（返回的是单元类型 ()）
fn say_hello() {
    println!("Hello!");
}

// 多个参数
fn greet(name: &str, age: u32) {
    println!("{} is {} years old", name, age);
}

// 用元组返回多个值
fn divide_and_remainder(dividend: i32, divisor: i32) -> (i32, i32) {
    (dividend / divisor, dividend % divisor)
}

fn main() {
    let (quotient, remainder) = divide_and_remainder(10, 3);
    println!("10 ÷ 3 = {} remainder {}", quotient, remainder);
}
```

这个代码块里有三个函数，各示范一种情况：

- `say_hello` 没有参数，括号里是空的；后面也没写 `->`，表示它不返回任何东西。准确地说，它返回的是单元类型 `()`。
- `greet` 有两个参数：`name` 是一个 `&str`，也就是一段文字；`age` 是一个 `u32` 整数。
- `divide_and_remainder` 返回一个元组 `(i32, i32)`，也就是把两个整数打成一包：第一个是商，第二个是余数。`/` 在这里是整数除法，`%` 是取余数。

`main` 里的 `let (quotient, remainder) = divide_and_remainder(10, 3);` 把这一包当场拆开：10 除以 3，商是 3，余数是 1。所以程序打印 `10 ÷ 3 = 3 remainder 1`。

> **📖 名词解释**
> - **单元类型**（unit type）`()`：只有一个值的类型，这个值就是 `()` 本身，意思是“什么结果都不带”。不返回东西的函数，返回的就是它。
> - **`&str`**：第 3 章讲过，一段文字。`"Hello!"` 这样用引号括起来的都是它。
> - **元组**（tuple）：把几个值按固定顺序捆成的一份，比如 `(3, 1)`。有了它，函数就能一次交回好几个值。
> - **解构**（destructuring）：把捆在一起的一组值一次拆开，分别交给几个变量，比如 `let (quotient, remainder) = ...`。

***

## 控制流程基础

> **💡 生活比喻**
> 程序像一张菜谱，平时从上往下一步一步做。控制流程就是菜谱里的吩咐：“汤太咸，就加点水”是条件语句；“不停搅拌，直到变稠”是循环。Rust 和 C# 都有这些吩咐，只是写法不同。

### 条件语句（if / else） {#conditional-statements}

```csharp
// C# 的 if 语句
int x = 5;
if (x > 10)
{
    Console.WriteLine("Big number");
}
else if (x > 5)
{
    Console.WriteLine("Medium number");
}
else
{
    Console.WriteLine("Small number");
}

// C# 的三元运算符
string message = x > 10 ? "Big" : "Small";
```

```rust
// Rust 的 if 表达式
let x = 5;
if x > 10 {
    println!("Big number");
} else if x > 5 {
    println!("Medium number");
} else {
    println!("Small number");
}

// 把 Rust 的 if 当表达式用（就像三元运算符）
let message = if x > 10 { "Big" } else { "Small" };

// 多个条件
let message = if x > 10 {
    "Big"
} else if x > 5 {
    "Medium"
} else {
    "Small"
};
```

两段代码做的事一样。`x` 是 5，它既不大于 10，也不大于 5，所以打印的是 `Small number`。最后一行把 `message` 定成 `"Small"`，道理相同。

对照着看，有四处不同：

- Rust 的条件外面不写小括号，直接写 `if x > 10 {`。
- C# 里，`if` 后面只有一句话时，花括号可以省；Rust 的花括号不能省，哪怕里面只有一句话。
- C# 想按条件二选一地取一个值，要用三元运算符 `x > 10 ? "Big" : "Small"`。Rust 用不着专门的运算符，因为 `if` 本身就是表达式：写成 `if x > 10 { "Big" } else { "Small" }`，它算出的值直接就能存进 `message`。
- 第三段 Rust 代码把三个条件串在了一起。三个分支各自给出一个值；分支里的 `"Big"`、`"Medium"`、`"Small"` 后面都不写分号，这样它们才是分支的值。最后那个分号是给整条 `let` 语句收尾的。

提醒一下：这几段 Rust 代码是从函数里截出来的片段，要放进函数里才能运行。

### 循环 {#loops}

```csharp
// C# 的循环
// for 循环
for (int i = 0; i < 5; i++)
{
    Console.WriteLine(i);
}

// foreach 循环
var numbers = new[] { 1, 2, 3, 4, 5 };
foreach (var num in numbers)
{
    Console.WriteLine(num);
}

// while 循环
int count = 0;
while (count < 3)
{
    Console.WriteLine(count);
    count++;
}
```

```rust
// Rust 的循环
// 按范围来写的 for 循环
for i in 0..5 {  // 从 0 到 4（不包括右端）
    println!("{}", i);
}

// 遍历一个集合
let numbers = vec![1, 2, 3, 4, 5];
for num in numbers {  // 拿走所有权
    println!("{}", num);
}

// 遍历引用（更常见的写法）
let numbers = vec![1, 2, 3, 4, 5];
for num in &numbers {  // 借用元素
    println!("{}", num);
}

// while 循环
let mut count = 0;
while count < 3 {
    println!("{}", count);
    count += 1;
}

// 用 break 跳出的无限循环
let mut counter = 0;
loop {
    if counter >= 3 {
        break;
    }
    println!("{}", counter);
    counter += 1;
}
```

C# 这边演示了三种循环：`for` 循环让 `i` 从 0 数到 4，一个一个打印；`foreach` 循环把数组 `numbers` 里的每个元素依次取出来打印；`while` 循环只要 `count < 3` 就一直重复，所以打印 0、1、2。

Rust 这边对应的写法：

- `for i in 0..5`：`0..5` 是一个**范围**（range），表示 0、1、2、3、4，包括 0 但不包括 5。它相当于 C# 的 `for (int i = 0; i < 5; i++)`。
- `for num in numbers`：把 `numbers` 当成名单，一个一个点名。`numbers` 是用 `vec![1, 2, 3, 4, 5]` 造出来的一个列表，相当于 C# 的 `new[] { 1, 2, 3, 4, 5 }`。这种写法会把 `numbers` 的所有权整个交出去，循环结束以后，原来的 `numbers` 就不能再用了。
- `for num in &numbers`：多了一个 `&`，表示只是借用 `numbers` 里的元素，不把它拿走。
- `while count < 3` 和 C# 的 `while` 循环意思一样。Rust 里没有 `count++` 这种写法，要把变量加 1，就写 `count += 1`。
- `loop { ... }` 是无限循环：它不写条件，会一直重复下去，直到碰上 `break` 才停。这段代码里，`counter` 到了 3 就 `break`，所以同样打印 0、1、2。

> **💡 生活比喻**
> `while` 循环像一句吩咐：“汤不够咸，就再加一撮盐。”每加一撮之前先尝一口，这就是判断条件；尝着不够咸，就加一撮再回去尝，尝着够味了就停下。`for` 循环像照着名单点名：名单念完，循环就结束。`loop` 循环像一直绕着跑道跑：没有写终点，要有人吹哨（`break`）才停。

> **📖 名词解释**
> - **循环**（loop）：一段会重复执行的代码。**无限循环**（infinite loop）：没有写“什么时候停”的循环，只能靠 `break` 跳出来。
> - **范围**（range）：一串连续的数字。`0..5` 表示从 0 到 4，不包括 5。
> - **遍历**（iteration）：把一串元素从头到尾一个一个取出来，每个都处理一遍。
> - **`Vec` 和 `vec!`**：`Vec` 是 Rust 里长度可以变的列表；`vec![1, 2, 3]` 造出一个装着 1、2、3 的列表。第 5 章细讲。
> - **所有权**（ownership）：每个值都有唯一的主人。主人把它整个交出去（这叫 move，转移）以后，自己就不能再用它了。`for num in numbers` 就是这样把 `numbers` 交了出去。
> - **借用**（borrow，写作 `&`）：向主人借来用一用。`&numbers` 的意思是“我只是借来看看，不把它拿走”。所有权和借用是第 7 章的主题。
> - **`mut`**：第 3 章讲过，变量默认不许改；声明时写上 `mut` 才能修改它，所以 `count` 要写成 `let mut count`。

### 循环的跳过和跳出

```csharp
// C# 的循环控制
for (int i = 0; i < 10; i++)
{
    if (i == 3) continue;
    if (i == 7) break;
    Console.WriteLine(i);
}
```

```rust
// Rust 的循环控制
for i in 0..10 {
    if i == 3 { continue; }
    if i == 7 { break; }
    println!("{}", i);
}

// 循环标签（用在嵌套循环里）
'outer: for i in 0..3 {
    'inner: for j in 0..3 {
        if i == 1 && j == 1 {
            break 'outer;  // 跳出外层循环
        }
        println!("i: {}, j: {}", i, j);
    }
}
```

两段代码的意思完全一样：`i` 从 0 数到 9。数到 3 的时候执行 `continue`，这一轮剩下的步骤不做了，直接进入下一轮，所以 3 没有被打印；数到 7 的时候执行 `break`，整个循环立刻结束，所以 7、8、9 都没有被打印。最后打印出来的是 0、1、2、4、5、6。

Rust 版多出来的一段演示的是循环套循环。`'outer:` 和 `'inner:` 写在两个 `for` 的前面，是给这两个循环起的名字，叫循环标签。里层的循环每转一圈打印一组 `i: ..., j: ...`；当 `i` 和 `j` 都是 1 的时候，`break 'outer;` 不是只跳出里层的循环，而是直接跳出名字叫 `outer` 的外层循环。所以这段代码只打印四行：`i: 0, j: 0`、`i: 0, j: 1`、`i: 0, j: 2`、`i: 1, j: 0`。

> **💡 生活比喻**
> 循环套循环，可以想成读一本笔记本：一页一页地翻是外层循环，每一页里一行一行地读是内层循环。普通的 `break` 只管最里面那一层，意思是“这一页剩下的行不读了，翻到下一页”；`continue` 是“这一行跳过，读下一行”。给循环贴上名牌（循环标签）以后，`break` 就能指名道姓地说：“整本都不读了。”

> **📖 名词解释**
> - **`break`**：立刻跳出所在的循环。
> - **`continue`**：这一轮剩下的步骤不做了，直接回到循环开头，开始下一轮。
> - **嵌套循环**（nested loops）：循环里面还套着循环。
> - **循环标签**（loop label）：给循环起的名字，写在循环前面，比如 `'outer: for ...`，这里 `outer` 就是标签。有了标签，`break 'outer;` 就能指明要跳出的是哪一个循环。
> - **`&&`**：读作“并且”，两边都成立才算成立。`i == 1 && j == 1` 的意思是 `i` 等于 1，并且 `j` 也等于 1。


<details>
<summary><strong>🏋️ 练习：温度换算器</strong>（点击展开）</summary>

**挑战**：把下面这段 C# 程序改写成地道的 Rust。要用上表达式、模式匹配，还要妥善地处理错误。

```csharp
// C# —— 把这段程序改写成 Rust
public static double Convert(double value, string from, string to)
{
    double celsius = from switch
    {
        "F" => (value - 32.0) * 5.0 / 9.0,
        "K" => value - 273.15,
        "C" => value,
        _ => throw new ArgumentException($"Unknown unit: {from}")
    };
    return to switch
    {
        "F" => celsius * 9.0 / 5.0 + 32.0,
        "K" => celsius + 273.15,
        "C" => celsius,
        _ => throw new ArgumentException($"Unknown unit: {to}")
    };
}
```

先看懂这段 C#。`Convert` 是一个静态方法，返回值是 `double`，也就是带小数点的数。它接收三个参数：温度的数值 `value`、这个温度原来的单位 `from`、要换算成的单位 `to`。三种单位分别是 `"C"`（摄氏度）、`"F"`（华氏度）、`"K"`（开尔文）。

方法分两步换算：先把 `from` 单位的温度换算成摄氏度，存进 `celsius`；再把它换算成 `to` 单位。每一步用的都是 C# 的 `switch` 表达式，这是一种模式匹配：拿一个值去和下面几种“样子”逐个对比，对上哪一种，就把 `=>` 右边的值作为结果。比如 `from` 是 `"F"` 时，结果是 `(value - 32.0) * 5.0 / 9.0`。最后的 `_` 表示“其余情况全都算我”：单位不是这三种时，`throw new ArgumentException(...)` 会抛出一个异常，中断这个方法，提示里写着那个不认识的单位。

> **📖 名词解释**
> - **模式匹配**（pattern matching）：把一个值和几种“样子”逐个对比，对上哪一种，就做哪一种。
> - **`switch` 表达式**：C# 的一种写法。`from switch { ... }` 的意思是“拿 `from` 来对号入座”，每一条写成 `"F" => 值`，对上了，右边的值就是整个表达式的结果。
> - **`_`（通配符，wildcard）**：能和任何值对上的“样子”，写在最后兜底。
> - **异常**（exception）：C# 处理出错的一种办法。`throw` 的意思是“抛出异常”：方法立刻中断，不再往下执行。
> - **摄氏度、华氏度、开尔文**：三种计量温度的单位。代码里用到的换算关系是：华氏度减 32，再乘 5 除以 9，得到摄氏度；开尔文减 273.15，得到摄氏度。

<details>
<summary>🔑 参考答案</summary>

```rust
#[derive(Debug, Clone, Copy)]
enum TempUnit { Celsius, Fahrenheit, Kelvin }

fn parse_unit(s: &str) -> Result<TempUnit, String> {
    match s {
        "C" => Ok(TempUnit::Celsius),
        "F" => Ok(TempUnit::Fahrenheit),
        "K" => Ok(TempUnit::Kelvin),
        _   => Err(format!("Unknown unit: {s}")),
    }
}

fn convert(value: f64, from: TempUnit, to: TempUnit) -> f64 {
    let celsius = match from {
        TempUnit::Fahrenheit => (value - 32.0) * 5.0 / 9.0,
        TempUnit::Kelvin     => value - 273.15,
        TempUnit::Celsius    => value,
    };
    match to {
        TempUnit::Fahrenheit => celsius * 9.0 / 5.0 + 32.0,
        TempUnit::Kelvin     => celsius + 273.15,
        TempUnit::Celsius    => celsius,
    }
}

fn main() -> Result<(), String> {
    let from = parse_unit("F")?;
    let to   = parse_unit("C")?;
    println!("212°F = {:.1}°C", convert(212.0, from, to));
    Ok(())
}
```

把答案读一遍：

- `enum TempUnit { Celsius, Fahrenheit, Kelvin }` 定义了一个**枚举**（enum）：温度单位只有这三种。C# 版用 `"C"`、`"F"`、`"K"` 这些文字来表示单位，这种靠拼写表达意思的文字叫“魔法字符串”（magic string），写错一个字母，要到程序运行起来才会发现。换成枚举以后，单位成了一种类型，只能取这三种值之一。
- 枚举上面的 `#[derive(Debug, Clone, Copy)]` 像盖了一枚印章：编译器会替你自动写好括号里这三个 trait（能力清单）的实现。有了 `Debug`，这个枚举可以调试打印；有了 `Clone`，它可以复制；有了 `Copy`，这种类型的值被交出去时，是自动照抄一份，而不是把原来那份交掉。
- `parse_unit` 把一段文字变成 `TempUnit`。它的返回类型是 `Result<TempUnit, String>`，这是一个盒子，要么装着 `Ok(单位)`，表示成功；要么装着 `Err(一段文字)`，表示失败，文字里写着错在哪里。函数体是一个 `match`：`"C"`、`"F"`、`"K"` 分别对上三个单位，最后用 `_` 兜底，别的情况一律返回 `Err(...)`。C# 版在这里是抛出异常，Rust 版是把失败当成一个值交回去。
- `convert` 里是两个 `match` 表达式，它们都没有 `_` 兜底，而是把 `TempUnit` 的三种情况一个不落地全列了出来，这叫穷尽匹配（exhaustive matching）。如果以后有人给枚举加了第四种单位，却忘了在 `match` 里补上，编译器在编译的时候就会报错。两个 `match` 都是表达式：第一个的值交给 `celsius`，第二个的值直接当函数的返回值，用不着写 `return`。
- `main` 的返回类型是 `Result<(), String>`，最后一行 `Ok(())` 表示“程序正常结束”。`parse_unit("F")?` 末尾的 `?` 是问号运算符：成功就取出里面的单位接着往下走；失败就把错误原样交回去，让 `main` 出错结束。
- `println!` 里的 `{:.1}` 表示小数点后只保留一位。212 华氏度换算成摄氏度正好是 100 度，所以最后打印 `212°F = 100.0°C`。

> **📖 名词解释**
> - **枚举**（enum）：“多选一”的盒子：一个值只能是其中列出的某一种情况。第 6 章细讲。
> - **`match` 匹配**（pattern matching）：把一个值和几种“样子”逐个对比，对上哪一种，就把哪一种 `=>` 右边的值作为结果。它和 C# 的 `switch` 表达式很像。第 6 章细讲。
> - **穷尽匹配**（exhaustive matching）：`match` 必须把所有可能的情况都列出来，一种都不能漏；漏了，编译器就拒绝编译。
> - **`Result<T, E>`**：一次操作的成功或失败。成功了给 `Ok(结果)`，失败了给 `Err(错误)`。`T` 是成功时装的值的类型，`E` 是失败时装的错误的类型，所以 `Result<TempUnit, String>` 就是“成功时是一个 `TempUnit`，失败时是一段文字”。第 9 章细讲。
> - **`?`（问号运算符）**：写在可能失败的调用后面。成功了，就取出结果接着往下走；失败了，就把错误原样往回传，函数到此结束。
> - **`#[derive(...)]`**：宏（macro）的一种。宏是“会写代码的代码”，像一枚印章：编译之前，编译器照着它替你写出一段代码。这里写出来的，就是 `Debug`、`Clone`、`Copy` 这三个 trait 的实现。
> - **`format!`**：第 3 章见过。它像 `println!` 一样把文字和变量的值拼在一起，但不打印，而是把拼好的文字交回来。
> - **编译期**（compile time）：程序还没跑，编译器正在检查你的代码，就像做菜之前先对照菜谱检查一遍。和它相对的是运行时（runtime）：程序正在跑。

**关键要点**：
- 用枚举代替魔法字符串——穷尽匹配在编译的时候就能发现漏掉的单位
- 用 `Result<T, E>` 代替异常——调用的人一看函数的签名，就知道这个函数可能失败
- `match` 是一个会给出值的表达式——用不着写 `return` 语句

</details>
</details>
