## 元组和解构 {#tuples-and-destructuring}

> **你将学到什么：** Rust 的元组和 C# 的 `ValueTuple` 对比；数组和切片；结构体和类的对比；
> 用新类型写法（newtype pattern）做领域建模，拿到零成本的类型安全；还有解构的语法。
>
> **难度：** 🟢 入门

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **元组（tuple）**：把几个值按固定顺序捆成的一份。每个位置上的值叫一个元素，各个位置的类型可以不一样。位置不起名字，靠“第几个”来认。
> - **解构（destructuring）**：把捆在一起的一组值一次拆开，分别交给几个变量。
> - **新类型（newtype）**：给一个现成的值套上一层新名字，让它变成一个独立的新类型。
> - **领域建模（domain modeling）**：用类型把业务里的一个个概念表示出来，比如“邮箱”“年龄”。
> - **类型安全（type safety）**：靠类型来防错的保障。比如拿“米”和“摄氏度”比较时，编译器直接报错，不让这种错误留到程序跑起来以后。
> - **零成本（zero-cost）**：写起来更方便、更安全的语法，编译出来的机器指令却和不用它一样快，不多花性能。
> - **数组（array）**：一排格数固定的格子，每一格装同一种类型的值。
> - **切片（slice）**：指着数组（或向量）里某一段的“窗户”，只借来看，不另复制一份。
> - **结构体（struct）**：Rust 里自己设计的一种数据类型，每一栏都有名字，用来代替 C# 的类（class）。

C# 从 C# 7 起就有了 `ValueTuple`（值元组）。Rust 的元组和它很像，不过和语言本身结合得更深。

先打个比方。

> **💡 生活比喻**
> Rust 的元组像一个格子数固定的便当盒：一共几格，装的时候就定死；每格装的东西可以不一样，第一格装一个数，第二格装一段文字都行。盒子上不写栏目名，想拿哪一格，就报“第几格”。
>
> 对应到程序里：便当盒是元组；每一格是元组的一个元素；“第几格”是位置编号，Rust 里写作 `.0`、`.1`、`.2`，从 0 开始数。

### C# 的元组

```csharp
// C# 的值元组（ValueTuple，C# 7 及以后）
var point = (10, 20);                         // (int, int)
var named = (X: 10, Y: 20);                   // 给元素起了名字
Console.WriteLine($"{named.X}, {named.Y}");

// 用元组当返回类型
public (int Quotient, int Remainder) Divide(int a, int b)
{
    return (a / b, a % b);
}

var (q, r) = Divide(10, 3);    // 解构（deconstruction）
Console.WriteLine($"{q} remainder {r}");

// 丢弃（discards）
var (_, remainder) = Divide(10, 3);  // 不要商
```

这段 C# 代码的意思是：`point` 是一个装着 10 和 20 的元组。`named` 也是元组，只是给两个元素起了名字 `X` 和 `Y`，所以能写 `named.X`。`Divide` 把 `a` 除以 `b`，一次交回两个结果：商和余数。`var (q, r) = Divide(10, 3);` 把交回来的元组拆开，让 `q` 接住商、`r` 接住余数（10 除以 3，商是 3，余数是 1）。最后一行里的 `_` 表示“商我不要，只要余数”。

### Rust 的元组

```rust
// Rust 的元组 —— 默认不可变，元素不起名字
let point = (10, 20);                // (i32, i32)
let point3d: (f64, f64, f64) = (1.0, 2.0, 3.0);

// 按位置取值（从 0 开始数）
println!("x={}, y={}", point.0, point.1);

// 用元组当返回类型
fn divide(a: i32, b: i32) -> (i32, i32) {
    (a / b, a % b)
}

let (q, r) = divide(10, 3);       // 解构（destructuring）
println!("{q} remainder {r}");

// 用 _ 丢弃不要的值
let (_, remainder) = divide(10, 3);

// 单元类型 () —— “空元组”（类似 C# 的 void）
fn greet() {          // 不写返回类型时，返回的就是 ()
    println!("hi");
}
```

对照上面的 C# 代码，注意这三点。第一，元组默认不可变，想改要用 `let mut`。第二，元素不能起名字，要取某一个值，只能按位置写 `point.0`、`point.1`。第三，不返回任何值的函数，返回的其实是 `()`，也就是单元类型，相当于 C# 的 `void`。

> **📖 名词解释**
> - **元组的类型写法**：把每个位置的类型按顺序写在圆括号里。`(i32, i32)` 读作“两个位置都是整数”，`(f64, f64, f64)` 读作“三个位置都是小数”。
> - **`i32`、`f64`**：第 3 章见过的类型，一个是整数，一个是小数。
> - **丢弃（discards）**：解构时用 `_` 表示“这一格我不要”。C# 和 Rust 都这么写。C# 管解构叫 deconstruction，和 destructuring 是同一个意思。
> - **单元类型（unit type）**：空元组 `()`，里面什么都不装。

### 关键区别

下面这张表逐项对比 C# 的 `ValueTuple` 和 Rust 的元组。

| 特性 | C# 的 `ValueTuple` | Rust 的元组 |
|---------|-----------------|------------|
| 给元素起名字 | `(int X, int Y)` | 不支持 —— 请用结构体 |
| 最多几个元素 | 约 8 个（想更多，就嵌套） | 不限（实际上限约 12 个） |
| 比较 | 自动 | 元素不超过 12 个的元组可以自动比较 |
| 当字典的键 | 可以 | 可以（前提是各个元素都实现了 `Hash`） |
| 当函数的返回值 | 很常见 | 很常见 |
| 元素能不能改 | 总是可以改 | 只有用 `let mut` 声明才行 |

> **📖 名词解释**
> - **元数（arity）**：一个元组里装几个元素。表里“最多几个元素”那一行，比的就是它。
> - **嵌套（nesting）**：把一个元组当成元素，装进另一个元组里。
> - **字典的键（dict key）**：字典（C# 里叫 `Dictionary`）是拿“键”查“值”的表，键就是查的时候报的那个名字。
> - **`Hash`**：一张能力清单（trait）。一个类型实现了它（也就是会做清单上的事），就能给值算出一个固定的“指纹”（哈希值）。想当字典的键，就得先实现它。trait 第 10 章细讲。
> - **`let mut`**：声明变量时加上 `mut`，这个变量才可以被修改（第 3 章讲过）。

### 元组结构体（新类型）

先打个比方。

> **💡 生活比喻**
> 有两个一模一样的小盒子，里面都装着一个数字。一个盒子外面贴着“米”，另一个贴着“摄氏度”。看到标签，谁都不会把两个盒子弄混，哪怕里面的数字长得一模一样。
>
> 对应到程序里：盒子里的数字是 `f64`；盒子上的标签是类型名，比如 `Meters`（米）和 `Celsius`（摄氏度）。Rust 只认标签：标签不一样，就是两种不同的类型，不能混着用。

```rust
// 普通元组说不清用途时，就用元组结构体：
struct Meters(f64);     // 只有一个字段的“新类型”包装
struct Celsius(f64);
struct Fahrenheit(f64);

// 编译器把它们当成完全不同的类型：
let distance = Meters(100.0);
let temp = Celsius(36.6);
// distance == temp;  // ❌ 报错：Meters 不能和 Celsius 比较

// 新类型写法在编译期就能防住“单位搞混”的 bug！
// 在 C# 里想要同样的安全，得写一个完整的 class 或 struct。
```

```csharp
// C# 里要达到同样的效果，写起来更啰嗦：
public readonly record struct Meters(double Value);
public readonly record struct Celsius(double Value);
// 两者同样不能混用，但 record 会带来额外开销，不像 Rust 的新类型是零成本的
```

> **📖 名词解释**
> - **元组结构体（tuple struct）**：有名字、但里面的字段没有名字的结构体。`struct Meters(f64);` 定义了一个叫 `Meters` 的元组结构体，里面只装一个 `f64`。
> - **字段（field）**：结构体里装的一个值。
> - **包装（wrapper）**：在外面套一层。新类型就是给 `f64` 这样的现成类型套了一层新名字。

为什么要多套一层名字？因为 `f64` 只能说明“这是个小数”，说明不了“这是米还是摄氏度”。套上新名字以后，类型自己就把用途说清楚了，编译器也能替你把关。

### 深入新类型写法：零成本的领域建模

新类型的用处远不止防止单位混淆。它是 Rust 里把**业务规则写进类型系统**的主要工具，能代替 C# 里常见的“守卫检查”（guard clause）和“校验类”（validation class）这两种写法。

先打个比方。

> **💡 生活比喻**
> 游乐园防逃票有两种做法。
>
> 第一种：每个项目门口都站一个检查员，谁想玩，都得把票拿出来重新查一遍。人一多，查的次数就多；哪个门口忘了派人，没票的人就混进去了。
>
> 第二种：进大门时查一次票，合格就给你戴上手环。以后每个项目只看手环，不再查票。手环只有在大门查过票才拿得到，所以没票的人根本进不来。
>
> 对应到程序里：大门查票是 `Email::new` 和 `Age::new`，校验只在这里做一次；手环是 `Email`、`Age` 类型的值；项目门口看手环，是函数的参数写明了要 `Email` 和 `Age`，由编译器替你把关。

> **📖 名词解释**
> - **类型系统（type system）**：一门语言里关于“值是什么类型、不同类型能不能混着用”的规矩，以及编译器照着这些规矩做检查的一套办法。
> - **编译期 / 运行时**：做饭前看菜谱（编译期：程序还没跑，编译器在检查）和真正开火炒菜（运行时：程序正在跑）。
> - **业务规则（business rule）**：业务上的要求，比如“邮箱必须带 `@`”“年龄不能超过 150”。
> - **守卫检查（guard clause）**：函数一开头先写的几句检查，不合格就报错，不往下做。
> - **校验类（validation class）**：专门负责检查数据合不合格的类。
> - **异常（exception）**：C# 里报错的一种方式。代码里的 `throw new ArgumentException("Invalid email")`，意思是“抛出一个异常，带上这条错误信息”。

#### C# 的校验办法：运行时的守卫检查

```csharp
// C# —— 校验发生在运行时，而且每调用一次就要查一次
public class UserService
{
    public User CreateUser(string email, int age)
    {
        if (string.IsNullOrWhiteSpace(email) || !email.Contains('@'))
            throw new ArgumentException("Invalid email");
        if (age < 0 || age > 150)
            throw new ArgumentException("Invalid age");

        return new User { Email = email, Age = age };
    }

    public void SendEmail(string email)
    {
        // 必须再校验一遍 —— 要么就只能相信调用者？
        if (!email.Contains('@')) throw new ArgumentException("Invalid email");
        // ...
    }
}
```

注意 `CreateUser` 和 `SendEmail` 的参数：只是一个 `string` 和一个 `int`。编译器看不出“这个邮箱已经查过了”，所以 `SendEmail` 要么再查一遍，要么只能相信调用者。而且这些检查都是在运行时做的：程序跑到这一行才查，每调用一次就查一次。

#### Rust 的新类型办法：编译期的证明

```rust
/// 一个校验过的电子邮件地址 —— 这个类型本身就是“它有效”的证明。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Email(String);

impl Email {
    /// 造出 Email 的唯一途径 —— 校验只在构造的时候做一次。
    pub fn new(raw: &str) -> Result<Self, &'static str> {
        if raw.contains('@') && raw.len() > 3 {
            Ok(Email(raw.to_lowercase()))
        } else {
            Err("invalid email format")
        }
    }

    /// 安全地取出里面的值
    pub fn as_str(&self) -> &str { &self.0 }
}

/// 一个校验过的年龄 —— 不可能造出无效的年龄。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Age(u8);

impl Age {
    pub fn new(raw: u8) -> Result<Self, &'static str> {
        if raw <= 150 { Ok(Age(raw)) } else { Err("age out of range") }
    }
    pub fn value(&self) -> u8 { self.0 }
}

// 现在函数收到的都是“查过了”的类型 —— 不用再校验！
fn create_user(email: Email, age: Age) -> User {
    // email 保证有效 —— 这是这个类型永远成立的规矩
    User { email, age }
}

fn send_email(to: &Email) {
    // 不需要校验 —— Email 这个类型本身就证明了它有效
    println!("Sending to: {}", to.as_str());
}
```

这里把校验放进了造值的唯一入口：`Email::new` 和 `Age::new`。造出来的值带着 `Email`、`Age` 的类型，就像戴着游乐园的手环。`create_user` 和 `send_email` 的参数写上这两个类型，编译器就只放行查过的值，函数里面不用再写一句检查。

> **📖 名词解释**
> - **`#[derive(...)]`**：写在类型上方的一行说明，请编译器自动替这个类型实现括号里列出的能力清单（trait）。代码里列出的几张清单是：`Debug`（能用调试格式打印出来）、`Clone`（能复制一份）、`PartialEq` 和 `Eq`（能比较是否相等）、`Hash`（能算出哈希值）、`Copy`（复制时直接照抄一份，原来那份还能接着用）、`PartialOrd` 和 `Ord`（能比较大小、排序）。
> - **`impl` 块**：给一个类型写方法的一段代码。`impl Email { ... }` 读作“给 `Email` 实现……”。
> - **`pub`**：公开的意思。写了 `pub` 的类型或函数，别的模块也能用。
> - **`Result`**：一次操作的成功或失败：成功是 `Ok(值)`，失败是 `Err(错误)`。`Result<Self, &'static str>` 读作：成功时交回一个这种类型的值（`Self` 指“当前这个类型”），失败时交回一段文字当错误信息。
> - **`u8`**：第 3 章见过的整数类型，只能装 0 到 255 的数。所以 `Age(u8)` 天生不可能是负数，`Age::new` 只要检查上限 150 就够了。

#### C# 开发者常见的新类型用法

下面这张表，左边是 C# 里常见的写法，中间是对应的 Rust 新类型，右边是它能防住什么。

| C# 里的写法 | Rust 新类型 | 能防住什么 |
|------------|-------------|------------------|
| 用 `string` 表示 UserId（用户编号）、Email（邮箱）等 | `struct UserId(Uuid)` | 把错误的字符串传给错误的参数 |
| 用 `int` 表示 Port（端口）、Count（数量）、Index（下标） | `struct Port(u16)` | 把端口和数量混着用 |
| 到处写守卫检查 | 在构造函数里校验一次 | 重复校验、漏掉校验 |
| 用 `decimal` 表示 USD（美元）、EUR（欧元） | `struct Usd(Decimal)` | 一不小心把美元和欧元加在一起 |
| 用 `TimeSpan` 表示含义不同的时长 | `struct Timeout(Duration)` | 把连接超时当成请求超时传了过去 |

```rust
// 零成本：新类型编译出来的汇编代码，和被它包着的那个类型一模一样。
// 下面这段 Rust 代码：
struct UserId(u64);
fn lookup(id: UserId) -> Option<User> { /* ... */ }

// 生成的机器码和下面这段完全相同：
fn lookup(id: u64) -> Option<User> { /* ... */ }
// 但它在编译期享有完整的类型安全！
```

> **📖 名词解释**
> - **`Uuid`**：一种几乎不会重复的编号，常用来当“身份证号”。C# 里对应的类型叫 `Guid`。
> - **`Decimal`、`decimal`**：C# 里适合表示金额的小数类型。
> - **`TimeSpan`、`Duration`**：C# 的 `TimeSpan` 和 Rust 的 `Duration` 都表示“一段时间有多长”。
> - **构造函数（constructor）**：造出一个值时运行的那段代码。`Email::new` 就是 `Email` 的构造函数。
> - **汇编 / 机器码（assembly / machine code）**：编译器把代码翻译出来的、CPU 直接执行的指令。
> - **`Option`**：盒子里可能有，也可能没有：有就是 `Some(值)`，没有就是 `None`。`Option<User>` 的意思是“要么查到一个用户，要么没有”。

***

## 数组和切片 {#arrays-and-slices}

分清数组、切片和向量这三样东西，非常关键。

> **📖 名词解释**
> - **向量（`Vec`）**：可以变长的一排格子，不够了能往后加。第 3 章提过它。
> - **下标（index）**：格子的编号，从 0 开始数。`numbers[0]` 就是 0 号格子。
> - **栈 / 堆（stack / heap）**：栈是手边的文具盒，拿取快、空间小、用完即收；堆是仓库，空间大，但要登记、找起来慢一点。

先打个比方。

> **💡 生活比喻**
> 数组是一排格数定死的储物柜：造的时候是 5 格，就永远是 5 格，不能往后加格子，也不能抽掉一格。而且每一格装的都是同一种东西。
>
> 切片像你用纸框在柜子上框出的一段，比如“从 1 号格开始，框住 3 格”。柜子和柜子里的东西都还是原来的，你只是换了个看法。纸框上只记两样东西：从哪一格开始，一共框了几格。
>
> 向量（`Vec`）像一排能往后加格子的活动柜，放在仓库（堆）里，空间大。
>
> 对应到程序里：储物柜是数组，放在手边的文具盒（栈）里；纸框是切片；“从哪一格开始”是指针，“一共几格”是长度；活动柜是 `Vec`。

### C# 的数组

```csharp
// C# 的数组
int[] numbers = new int[5];         // 大小固定，分配在堆上
int[] initialized = { 1, 2, 3, 4, 5 }; // 数组字面量

// 访问
numbers[0] = 10;
int first = numbers[0];

// 长度
int length = numbers.Length;

// 数组当参数（引用类型）
void ProcessArray(int[] array)
{
    array[0] = 99;  // 改的是原来那个数组
}
```

> **📖 名词解释**
> - **数组字面量（array literal）**：直接把元素写出来的数组写法，比如代码里的 `{ 1, 2, 3, 4, 5 }`。
> - **引用类型（reference type）**：C# 的数组是引用类型。变量里存的不是数组本身，而是一张写着“东西放在哪”的便条。把数组传给方法，传的是这张便条，所以方法里改的就是原来那个数组。

### Rust 的数组、切片和向量

```rust
// 1. 数组 —— 大小固定，分配在栈上
let numbers: [i32; 5] = [1, 2, 3, 4, 5];  // 类型是 [i32; 5]
let zeros = [0; 10];                       // 10 个 0

// 访问
let first = numbers[0];
// numbers[0] = 10;  // ❌ 报错：数组默认不可变

let mut mut_array = [1, 2, 3, 4, 5];
mut_array[0] = 10;  // ✅ 加了 mut 就可以

// 2. 切片 —— 望向数组或向量中某一段的“窗户”
let slice: &[i32] = &numbers[1..4];  // 取下标 1、2、3 的元素
let all_slice: &[i32] = &numbers;    // 整个数组当成切片

// 3. 向量 —— 大小可变，分配在堆上（前面讲过）
let mut vec = vec![1, 2, 3, 4, 5];
vec.push(6);  // 可以变长
```

> **📖 名词解释**
> - **`[i32; 5]` 和 `[0; 10]`**：前一个是数组的类型，读作“5 个 `i32`”；后一个是数组的值，读作“0 重复 10 次”。
> - **视图（view）**：不另做一份，只是换个角度看原来的数据。切片就是数组或向量的一个视图。
> - **`vec!`**：创建向量的宏。宏是会写代码的代码，名字后面带着感叹号。`vec![1, 2, 3, 4, 5]` 造出一个向量。

容易看错的一行是 `&numbers[1..4]`。`1..4` 是一个范围：从下标 1 开始，到下标 4 之前为止，所以框住的是下标 1、2、3 三个元素。前面的 `&` 表示只是借来看。

### 把切片当函数参数

```csharp
// C# —— 处理数组的方法
public void ProcessNumbers(int[] numbers)
{
    for (int i = 0; i < numbers.Length; i++)
    {
        Console.WriteLine(numbers[i]);
    }
}

// 只能用在数组上
ProcessNumbers(new int[] { 1, 2, 3 });
```

```rust
// Rust —— 什么序列都能处理的函数
fn process_numbers(numbers: &[i32]) {  // 切片参数
    for (i, num) in numbers.iter().enumerate() {
        println!("Index {}: {}", i, num);
    }
}

fn main() {
    let array = [1, 2, 3, 4, 5];
    let vec = vec![1, 2, 3, 4, 5];
    
    // 同一个函数，数组和向量都能用！
    process_numbers(&array);      // 数组当成切片
    process_numbers(&vec);        // 向量当成切片
    process_numbers(&vec[1..4]);  // 部分切片
}
```

两个函数做的事一样：依次打印下标和对应的值。区别在于能把什么交给它们。C# 的 `ProcessNumbers` 只收数组。Rust 的 `process_numbers` 收的是切片 `&[i32]`，所以数组、向量、从向量上切下来的一段，它都能用。调用时写的 `&array`、`&vec`、`&vec[1..4]`，都是把它们当成切片交过去。

> **📖 名词解释**
> - **迭代器（iterator）**：一条传送带，每次吐出一个元素，直到没有为止。`numbers.iter()` 把切片里的元素放上传送带。
> - **`enumerate()`**：给传送带上的每个元素配一个下标，从 0 开始。所以循环里的 `i` 是下标，`num` 是元素。

### 再谈字符串切片（`&str`）

第 3 章见过 `String` 和 `&str`。这里再看一遍它俩的关系。

先打个比方。

> **💡 生活比喻**
> 同一段文字，有两种拿法。`String` 像你自己的一本本子：纸是你的，想往上写就往上写。`&str` 像用手指着书上的某几个字：“喏，就是这几个。”你什么都没拿走，只是指着。手指指着的那本书必须还在，不然指了也白指。
>
> 对应到程序里：自己的本子是 `String`；指着别人书的手指是 `&str`，它是一段文字的切片，自己不拥有这段文字。

```rust
// String 和 &str 的关系
fn string_slice_example() {
    let owned = String::from("Hello, World!");
    let slice: &str = &owned[0..5];      // "Hello"
    let slice2: &str = &owned[7..];      // "World!"
    
    println!("{}", slice);   // "Hello"
    println!("{}", slice2);  // "World!"
    
    // 能接收任何字符串类型的函数
    print_string("String literal");      // &str
    print_string(&owned);               // String 当成 &str
    print_string(slice);                // &str 切片
}

fn print_string(s: &str) {
    println!("{}", s);
}
```

`&owned[0..5]` 取的是第 0 到第 4 个字节，得到 `"Hello"`；`&owned[7..]` 从第 7 个字节一直取到最后，得到 `"World!"`。`print_string` 的参数是 `&str`，所以直接写在代码里的字符串、`String`、字符串切片，它都能收。

### 现代 C#：Span\<T\> 和内联数组

C# 早就不止传统数组这一种办法了。`Span<T>` 提供类型安全的连续内存视图（望向一段连续内存的一扇“窗户”），而且可以放在栈上；内联数组（Inline Arrays，C# 12）则提供大小固定的栈上缓冲区。

```csharp
// C# 的 Span<T> —— 望向一段连续内存的“窗户”
Span<int> span = stackalloc int[] { 1, 2, 3, 4, 5 };
span[0] = 10;

ReadOnlySpan<char> text = "Hello".AsSpan();

// 能接收任何连续内存视图的方法
void ProcessSpan(ReadOnlySpan<int> data)
{
    for (int i = 0; i < data.Length; i++)
        Console.WriteLine(data[i]);
}

// 内联数组（C# 12）—— 大小固定的栈上缓冲区
[InlineArray(5)]
struct IntBuffer
{
    private int _element;
}
```

```rust
// Rust 的 &[T] / &mut [T] —— 借来的“窗户”，望向一段连续内存
let mut array = [1, 2, 3, 4, 5];
let slice: &mut [i32] = &mut array;
slice[0] = 10;

let slice: &[i32] = &array;
let text: &str = "Hello";

// 能接收任何连续数据的函数
fn process_slice(data: &[i32]) {
    for (i, num) in data.iter().enumerate() {
        println!("Index {}: {}", i, num);
    }
}

// 大小固定的数组（分配在栈上）
let buffer: [i32; 5] = [0; 5];
```

下面这张表，左边是 C# 的写法，右边是 Rust 里对应的东西。

| C# | Rust |
|----|------|
| `Span<T>`（`ref struct`，只能在栈上） | `&mut [T]` / `&[T]`（借来的切片） |
| `ReadOnlySpan<T>` | `&[T]`（不可变切片） |
| `ReadOnlySpan<char>` / `string.AsSpan()` | `&str`（字符串切片） |
| `[InlineArray(N)]` struct（C# 12） | `[T; N]`（大小固定的数组） |
| `stackalloc T[]` 配合 `Span<T>` | `let arr: [T; N] = ...`（局部数组） |

> **关键洞察**：Rust 的 `&[T]` 一个就兼了 C# 里 `ArraySegment<T>`、`Span<T>` 和 `ReadOnlySpan<T>` 三个的角色。它是一个胖指针（fat pointer），由“指针 + 长度”组成，数组、向量和子切片它都能用。C# 的内联数组很自然地对应 Rust 的 `[T; N]` 数组，后者默认也分配在栈上。

> **📖 名词解释**
> - **连续内存（contiguous memory）**：一份数据一个紧挨一个地放在一起。缓冲区（buffer）就是一块连续内存，专门用来存一串数据。
> - **`Span<T>`、`ReadOnlySpan<T>`**：C# 里望向一段连续内存的“窗户”，和 Rust 的切片是同一个思路。`Span<T>` 能透过窗户改数据，`ReadOnlySpan<T>` 只能看。`<T>` 里的 `T` 是个空格，用的时候填上元素的类型，`Span<int>` 就是“看 `int` 的窗户”。
> - **`ref struct`**：C# 里的一种结构体，只能待在栈上。
> - **`stackalloc`**：C# 的关键字，意思是“把这块数据分配在栈上”。
> - **内联数组（Inline Arrays）**：C# 12 的新写法。用 `[InlineArray(N)]` 标在结构体上，这个结构体就自带固定个数（N 个）的元素。
> - **借用（borrow）**：数据还是别人的，你只是借来用。`&` 是只读借，`&mut` 是可写借。第 7 章细讲。
> - **指针（pointer）**：一张写着“东西放在哪”的便条，顺着它找过去，就是数据本身。
> - **胖指针（fat pointer）**：比普通指针多带一样东西的指针。普通指针只记“从哪儿开始”，切片的胖指针还记着“一共有几个元素”。
> - **子切片（subslice）**：从数组、向量或另一个切片上再切下来的一段。
> - **`ArraySegment<T>`**：C# 里表示“数组其中一段”的类型。
> - **局部数组（local array）**：写在函数里面、当局部变量用的数组。

***

## 结构体和类的对比 {#structs-vs-classes}

先打个比方。

> **💡 生活比喻**
> 用 C# 的类造出来的东西，一律存进仓库：你手上只拿着一张写着“它在哪个货架”的便条。哪怕它只有巴掌大，也一样入库存放，要用的时候先凭便条去仓库找。
> Rust 的结构体默认直接放在手边的文具盒里，拿起来就用。只有那些大小事先说不准的东西（比如一段文字）才另外放进仓库，文具盒里只留一张写着“去哪儿找”的便条。
>
> 对应到程序里：仓库是**堆**（heap），文具盒是**栈**（stack）；两种便条都是**引用**（reference），上面写着东西存放的位置。

Rust 的结构体和 C# 的类很像，但在**所有权**（ownership）和**方法**（method）这两方面，有几处关键的区别。

```mermaid
graph TD
    subgraph "C# 的类（在堆上）"
        CObj["对象头<br/>+ 虚函数表指针"] --> CFields["Name: 字符串引用<br/>Age: int<br/>Hobbies: List 引用"]
        CFields --> CHeap1["#quot;Alice#quot; 在堆上"]
        CFields --> CHeap2["List&lt;string&gt; 在堆上"]
    end
    subgraph "Rust 结构体（在栈上）"
        RFields["name: String<br/>  指针 | 长度 | 容量<br/>age: i32<br/>hobbies: Vec<br/>  指针 | 长度 | 容量"]
        RFields --> RHeap1["#quot;Alice#quot; 的堆缓冲区"]
        RFields --> RHeap2["Vec 的堆缓冲区"]
    end

    style CObj fill:#bbdefb,color:#000
    style RFields fill:#c8e6c9,color:#000
```

这张图从上往下看（`TD` 是 top-down，“自上而下”的意思），画的是同一份个人资料在两种语言里各是怎么存放的：

- **上面一块是 C# 的类，在堆上。** 最上面的方框是对象头，外加一个指向虚函数表的指针。箭头往下指着三个字段：`Name` 是字符串引用，`Age` 是整数（`int`），`Hobbies` 是列表引用。这两个引用又各有一条箭头，指向堆上另外两处：文字 `Alice` 本身，和 `List<string>` 这个列表本身。
- **下面一块是 Rust 结构体，在栈上。** `name: String`、`age: i32`、`hobbies: Vec` 三个字段紧挨着放在一起。`String` 和 `Vec` 在栈上只占一小格，里面并排记着三样东西：指针、长度、容量。真正的文字 `Alice` 和 `Vec` 里的内容放在堆上的缓冲区里，由指针指过去。
- 最后两行 `style` 只是给两个方框涂颜色，不表示数据之间的关系。

> **关键洞察**：C# 的类永远住在堆上，前面隔着一层引用：你拿到手的只是引用，对象本身在堆上。Rust 的结构体默认住在栈上——只有大小不固定的数据（比如 `String` 的内容）才会放进堆。对于那些又小、又被频繁创建的对象来说，GC 的开销就这样省掉了。

> **📖 名词解释**
> - **类（class）、对象（object）和实例（instance）**：类是一张设计图；照着设计图造出来的一个具体东西，叫对象，也叫实例。
> - **引用（reference）**：一张写着“东西放在哪儿”的便条。拿着它能找到东西，但便条本身不是那个东西。
> - **栈和堆（stack / heap）**：栈是手边的文具盒，拿取快、空间小、用完即收；堆是仓库，空间大，但要登记、找起来慢一点。
> - **对象头（object header）**：C# 的每个对象头上都带着的一小段管理信息，记着这个对象属于哪种类型等事情。图里的 `vtable ptr` 是“指向虚函数表（vtable）的指针”。虚函数表是这个类型自带的一张查找表，程序调用方法时靠查它找到该执行哪段代码。
> - **GC（garbage collector，垃圾回收器）**：C# 里自动打扫内存的“清洁工”。它盯着堆上哪些对象已经没人用了，再悄悄把它们占的内存收回去。堆上要收拾的东西越多，它越忙；这份额外的负担叫 GC 开销（overhead）。
> - **指针、长度、容量（`ptr | len | cap`）**：图里 `String` 和 `Vec` 并排记着的三样东西。指针（pointer）是一张写着“数据放在哪儿”的便条；长度（length）是现在已经装了多少；容量（capacity）是不扩建的话一共能装多少。
> - **堆缓冲区（heap buffer）**：在堆上划出来的一块地方，专门用来装数据。文字 `Alice` 的内容、`Vec` 里的元素，都装在这样的缓冲区里。

### C# 的类怎样定义
```csharp
// C# 的类：带有属性和方法
public class Person
{
    public string Name { get; set; }
    public int Age { get; set; }
    public List<string> Hobbies { get; set; }
    
    public Person(string name, int age)
    {
        Name = name;
        Age = age;
        Hobbies = new List<string>();
    }
    
    public void AddHobby(string hobby)
    {
        Hobbies.Add(hobby);
    }
    
    public string GetInfo()
    {
        return $"{Name} is {Age} years old";
    }
}
```

这段 C# 代码定义了一个叫 `Person`（人）的类，它里面有三样东西：

- **属性**：`Name`（名字）、`Age`（年龄）、`Hobbies`（爱好）这三项，外面既能读，也能改。
- **构造函数**：和类同名的 `Person(string name, int age)`。用 `new` 造一个对象时，由它把名字和年龄填进属性，再给爱好准备一个空列表。
- **两个方法**：`AddHobby` 往爱好列表里添一项；`GetInfo` 拼出一句话交回来，比如 `Alice is 30 years old`。

> **📖 名词解释**
> - **属性（property）**：写在 `{ get; set; }` 前面的那几项。`get` 的意思是“外面可以读它”，`set` 的意思是“外面可以改它”。所以后面直接写 `person.Age = 31;` 也行。
> - **构造函数（constructor）**：和类同名、不写返回类型的那个方法。`new Person("Alice", 30)` 造出一个新对象时，跑的就是它。
> - **`$"..."`（字符串插值，string interpolation）**：引号前面加 `$`，花括号包住的地方会换成属性的值。`$"{Name} is {Age} years old"` 在名字是 `Alice`、年龄是 `30` 时，就是 `Alice is 30 years old`。
> - **`List<string>`**：C# 自带的一种列表，每个元素都是一段文字（`string`）。

### Rust 的结构体怎样定义
```rust
// Rust 的结构体：带有关联函数和方法
#[derive(Debug)]  // 自动实现 Debug trait
pub struct Person {
    pub name: String,    // 公开字段
    pub age: u32,        // 公开字段
    hobbies: Vec<String>, // 私有字段（没有写 pub）
}

impl Person {
    // 关联函数（类似静态方法）
    pub fn new(name: String, age: u32) -> Person {
        Person {
            name,
            age,
            hobbies: Vec::new(),
        }
    }
    
    // 方法（第一个参数是 &self、&mut self 或 self）
    pub fn add_hobby(&mut self, hobby: String) {
        self.hobbies.push(hobby);
    }
    
    // 只读借用的方法
    pub fn get_info(&self) -> String {
        format!("{} is {} years old", self.name, self.age)
    }
    
    // 读取私有字段的方法（getter）
    pub fn hobbies(&self) -> &Vec<String> {
        &self.hobbies
    }
}
```

Rust 这边做的是同一件事，写法上有三处不同：

- **数据和方法分两处写。** `struct Person { ... }` 只列出有哪些字段；`impl Person { ... }` 专门写这个结构体的函数。C# 的类是把字段和方法写在一起的。
- **字段能不能被外面直接碰，看有没有 `pub`。** `name` 和 `age` 前面写了 `pub`，所以是公开的，外面可以直接读写；`hobbies` 没写，是私有的，外面只能通过 `hobbies()` 这个方法来读。
- **`new` 不是什么特殊语法。** 它只是 `impl` 块里的一个普通函数，名字可以随便起，大家习惯叫 `new`。

> **📖 名词解释**
> - **`impl` 块**：专门写“这个类型有哪些函数”的一段代码。`impl Person { ... }` 读作“给 `Person` 实现……”。
> - **`pub`**：public（公开）的缩写。字段或函数前面写了它，外面的代码才能直接用；没写的就是私有的。
> - **`#[derive(Debug)]`**：请编译器自动给这个结构体实现 `Debug` 这张能力清单（trait）。有了它，才能用 `{:?}` 把整个结构体打印出来看。
> - **关联函数（associated function）**：写在 `impl` 块里、第一个参数不是 `self` 的函数。`new` 就是一个关联函数。
> - **`&self` 和 `&mut self`**：写在方法的第一个参数位置上，代表“调用这个方法的那个结构体自己”。`&self` 是只读借用：借来看看，不改；`&mut self` 是借来改一改的。

### 创建实例并使用
```csharp
// C#：创建对象并使用它
var person = new Person("Alice", 30);
person.AddHobby("Reading");
person.AddHobby("Swimming");

Console.WriteLine(person.GetInfo());
Console.WriteLine($"Hobbies: {string.Join(", ", person.Hobbies)}");

// 直接修改属性
person.Age = 31;
```

```rust
// Rust：创建结构体实例并使用它
let mut person = Person::new("Alice".to_string(), 30);
person.add_hobby("Reading".to_string());
person.add_hobby("Swimming".to_string());

println!("{}", person.get_info());
println!("Hobbies: {:?}", person.hobbies());

// 直接修改公开字段
person.age = 31;

// 用 Debug 格式打印整个结构体
println!("{:?}", person);
```

对照着看，有四处值得留意：

- **造实例的写法。** C# 写 `new Person("Alice", 30)`；Rust 没有 `new` 关键字，写的是调用关联函数 `Person::new(...)`，也就是“类型名加两个冒号，再加函数名”。
- **`"Alice".to_string()`。** `new` 的第一个参数要的是一个 `String`，也就是有主人的文字；而 `"Alice"` 这样直接写在代码里的文字，是借来看的 `&str`。`.to_string()` 的意思是“照着它复制出一份 `String`”，这样这份文字就归 `person` 所有了。
- **`let mut`。** 后面要往 `person` 里添爱好、改年龄，这些都是修改，所以声明时必须写上 `mut`。C# 里没有这一步。
- **两种调用符号。** 调用关联函数用 `::`（`Person::new`），调用方法用 `.`（`person.add_hobby`）。

第一行打印，两种语言一样，都是 `Alice is 30 years old`。第二行略有不同：C# 用 `string.Join` 把爱好用逗号连起来，打印出 `Hobbies: Reading, Swimming`；Rust 用 `{:?}` 打印整个列表，打印出 `Hobbies: ["Reading", "Swimming"]`。Rust 还多了一行：用 `{:?}` 把整个结构体打印出来，结果是 `Person { name: "Alice", age: 31, hobbies: ["Reading", "Swimming"] }`。能这样打印，是因为前面写了 `#[derive(Debug)]`。

> **📖 名词解释**
> - **`mut`**：变量默认不许改；声明时写上 `mut` 才能修改它。
> - **`String` 和 `&str`**：`String` 是自己占着一小块地方、想变长就变长的文字，谁拿着它谁就是它的主人；`&str` 是借来看的一段文字。
> - **`.to_string()`**：照着一段文字复制出一份 `String`，这份新的归你所有。
> - **`{:?}`**：`println!` 里的一种占位写法，意思是“按调试格式打印”。列表按这种格式打印，就成了 `["Reading", "Swimming"]` 的样子。
> - **`::`（两个冒号）**：表示“……里面的”。`Person::new` 读作“`Person` 里的 `new`”。

### 结构体的几种初始化写法

**初始化**（initialization）就是造出一个值，把它的各个字段填上。下面先看 C# 的两种写法，再看 Rust 的三种。

```csharp
// C# 的对象初始化写法
var person = new Person("Bob", 25)
{
    Hobbies = new List<string> { "Gaming", "Coding" }
};

// 匿名类型
var anonymous = new { Name = "Charlie", Age = 35 };
```

```rust
// Rust 结构体的初始化写法
let person = Person {
    name: "Bob".to_string(),
    age: 25,
    hobbies: vec!["Gaming".to_string(), "Coding".to_string()],
};

// 结构体更新语法（类似对象展开 object spread）
let older_person = Person {
    age: 26,
    ..person  // 其余字段都从 person 里拿（会把 person 移走！）
};

// 元组结构体（类似匿名类型）
#[derive(Debug)]
struct Point(i32, i32);

let point = Point(10, 20);
println!("Point: ({}, {})", point.0, point.1);
```

C# 的第一种写法：先调用构造函数，再在后面的花括号里顺手给属性赋值，这里把 `Hobbies` 设成一个装着 `Gaming` 和 `Coding` 的列表。第二种是**匿名类型**：`new { Name = "Charlie", Age = 35 }` 没有先声明类，编译器会按你写的这两项当场定出一个类型来。

Rust 的三种写法：

- **直接填每一个字段。** `Person { name: ..., age: ..., hobbies: ... }`，逐个写出字段名和值，中间用冒号隔开。作用和 C# 的对象初始化一样：把各个字段填上值。
- **结构体更新语法。** 只写要改的字段，最后加一句 `..person`，意思是“其余的字段都从 `person` 里拿”。这里的 `older_person` 只有 `age` 改成了 26，名字和爱好都照抄 `person`。
- **元组结构体。** `struct Point(i32, i32);` 本章前面见过：字段没有名字，造值时像调用函数一样写 `Point(10, 20)`，取值用 `point.0`、`point.1`。它和 C# 的匿名类型扮演的角色差不多：都是随手把几样东西打成一包，省得专门起个名字。最后一行打印出 `Point: (10, 20)`。

> **💡 生活比喻**
> 结构体更新语法像做一份新档案：新档案上只写变化的那一栏（年龄），剩下的材料直接从旧档案袋里抽出来，装进新档案袋。
>
> 要注意的是，材料是“抽出来”的，不是复印的：装进新档案袋以后，旧档案袋里就没有这些材料了。对应到程序里：`..person` 会把 `person` **移走**（move）。`person` 已经归 `older_person` 了，从这一行起，你就不能再用 `person`。

> **📖 名词解释**
> - **匿名类型（anonymous type）**：C# 的一种写法。`new { Name = ..., Age = ... }` 不用先声明类，编译器照样给你定出一个类型，只是这个名字你写不出来。适合临时把几样东西打成一包。
> - **对象展开（object spread）**：另一门语言 JavaScript 里的写法，意思是“把一个旧对象的内容摊开，抄进新对象里”。代码注释里拿它来类比 `..person`，因为两者都是“其余的照抄”。
> - **结构体更新语法（struct update syntax）**：`..某个值` 写在花括号的最后，表示没写的字段都从它那里拿。

***

## 方法和关联函数

先打个比方。

> **💡 生活比喻**
> 把一个类型想成一家工厂。**关联函数**是工厂的“生产窗口”：你手里还没有产品，所以直接去找工厂，请它造一件给你，比如 `Person::new(...)`。**方法**是产品自带的“按钮”：你得先有一件产品，才能按它上面的按钮，比如 `person.add_hobby(...)`。
>
> 对应到程序里：找工厂，写“类型名加两个冒号”，也就是 `Person::`；按产品的按钮，写“实例名加一个点”，也就是 `person.`。C# 里和这两种相对应的，是静态方法和实例方法。

弄清楚方法和关联函数的区别，是这一节的关键。

### C# 里的几种方法
```csharp
public class Calculator
{
    private int memory = 0;
    
    // 实例方法
    public int Add(int a, int b)
    {
        return a + b;
    }
    
    // 会用到对象内部状态的实例方法
    public void StoreInMemory(int value)
    {
        memory = value;
    }
    
    // 静态方法
    public static int Multiply(int a, int b)
    {
        return a * b;
    }
    
    // 静态工厂方法
    public static Calculator CreateWithMemory(int initialMemory)
    {
        var calc = new Calculator();
        calc.memory = initialMemory;
        return calc;
    }
}
```

这个 `Calculator`（计算器）类里有一个私有字段 `memory`（记忆，只有类自己的方法能碰），一开始是 0。类里的四个方法，正好是四种常见的角色：

- `Add` 是**实例方法**（instance method）：要先造出一个计算器对象才能调用。它不碰 `memory`，只管做加法。
- `StoreInMemory` 也是实例方法，但它用到了对象的**状态**：把一个数存进 `memory`。以后这个对象再读 `memory`，读到的就是这个数。
- `Multiply` 是**静态方法**（static method）：写了 `static`，不用先造对象，用类名就能调用，比如 `Calculator.Multiply(2, 3)`。
- `CreateWithMemory` 是**静态工厂方法**（static factory method）：也是静态的，但它专门负责“生产”对象。它先 `new` 一个计算器，把 `memory` 设成指定的数，再把这个对象交回来。

> **📖 名词解释**
> - **实例方法（instance method）**：要先造出一个对象才能调用的方法，调用时写“对象名加一个点”。
> - **静态方法（static method）**：不用造对象、直接用类名调用的方法。它不属于任何一个具体的对象，所以碰不到某个对象里的 `memory`。
> - **状态（state）**：对象自己记住的数据，比如这里的 `memory`。一个方法把数存进去，另一个方法以后再读出来，靠的就是状态。
> - **工厂方法（factory method）**：专门用来“造出一个对象再交回来”的方法。它不是什么特殊语法，只是大家给这类方法起的名字，因为它们像工厂生产产品一样。

### Rust 里的几种方法
```rust
#[derive(Debug)]
pub struct Calculator {
    memory: i32,
}

impl Calculator {
    // 关联函数（类似静态方法）—— 没有 self 参数
    pub fn new() -> Calculator {
        Calculator { memory: 0 }
    }
    
    // 带参数的关联函数
    pub fn with_memory(initial_memory: i32) -> Calculator {
        Calculator { memory: initial_memory }
    }
    
    // 只读借用的方法（&self）
    pub fn add(&self, a: i32, b: i32) -> i32 {
        a + b
    }
    
    // 可写借用的方法（&mut self）
    pub fn store_in_memory(&mut self, value: i32) {
        self.memory = value;
    }
    
    // 拿走所有权的方法（self）
    pub fn into_memory(self) -> i32 {
        self.memory  // Calculator 被用掉了
    }
    
    // 读取字段值的方法（getter）
    pub fn memory(&self) -> i32 {
        self.memory
    }
}

fn main() {
    // 关联函数用 :: 调用
    let mut calc = Calculator::new();
    let calc2 = Calculator::with_memory(42);
    
    // 方法用 . 调用
    let result = calc.add(5, 3);
    calc.store_in_memory(result);
    
    println!("Memory: {}", calc.memory());
    
    // 会把对象用掉的方法
    let memory_value = calc.into_memory();  // calc 不能再用了
    println!("Final memory: {}", memory_value);
}
```

Rust 没有给函数标 `static` 的写法。在同一个 `impl` 块里，一个函数是哪一种，看它第一个参数就知道了：

- **不带 `self` 的是关联函数。** `new()` 和 `with_memory(...)` 的参数里都没有 `self`。它们不针对某一个具体的计算器，职责是造出一个新的计算器交回来，对应 C# 的静态方法；`with_memory` 对应那里的 `CreateWithMemory`。
- **第一个参数是 `&self`：只读借用。** `add` 只做加法，`memory` 只是把数读出来，它们都不改计算器。
- **第一个参数是 `&mut self`：可写借用。** `store_in_memory` 要改 `memory`，所以得借来改的。
- **第一个参数是 `self`：拿走所有权。** `into_memory(self)` 把计算器本身用掉，只把里面的数交回来。调用它以后，原来的计算器就不能再用了。

`main` 里演示了两种调用写法：`Calculator::new()` 是“类型名加两个冒号”，调的是关联函数；`calc.add(5, 3)` 是“实例名加一个点”，调的是方法。程序先打印 `Memory: 8`，再打印 `Final memory: 8`。

### 详解方法接收者的三种类型：`&self`、`&mut self`、`self`

先打个比方。

> **💡 生活比喻**
> 把调用方法的那个结构体，想成你的一本笔记本，你是它唯一的主人。
>
> - `&self`：别人向你**借去看一看**。他不写字，所以可以同时借给好几个人看。
> - `&mut self`：别人向你**借去写**。同一时间只能借给这一个人；他没还之前，你自己也不能碰它。
> - `self`：你**把本子直接送人**。送出去以后，你手上就没有这本本子了。
>
> 对应到程序里：笔记本是接收者（receiver），也就是调用方法时点号前面的那个值；借去看是只读借用，借去写是可写借用，送人是拿走所有权（move）。

```rust
impl Person {
    // &self —— 只读借用（最常见）
    // 只需要读一读里面的数据时，用它
    pub fn get_name(&self) -> &str {
        &self.name
    }
    
    // &mut self —— 可写借用
    // 需要修改里面的数据时，用它
    pub fn set_name(&mut self, name: String) {
        self.name = name;
    }
    
    // self —— 拿走所有权（少见一些）
    // 想把整个结构体用掉时，用它
    pub fn consume(self) -> String {
        self.name  // Person 被移走了，以后不能再访问
    }
}

fn method_examples() {
    let mut person = Person::new("Alice".to_string(), 30);
    
    // 只读借用
    let name = person.get_name();  // person 还能接着用
    println!("Name: {}", name);
    
    // 可写借用
    person.set_name("Alice Smith".to_string());  // person 还能接着用
    
    // 拿走所有权
    let final_name = person.consume();  // person 不能再用了
    println!("Final name: {}", final_name);
}
```

选哪一种，看方法要对结构体做什么：只是读一读，用 `&self`，这是最常见的一种；要修改，用 `&mut self`；想把整个结构体用掉，才用 `self`，这种少一些。

`method_examples` 把三种各演示了一遍。注意每次调用之后，`person` 还能不能用：

- `person.get_name()` 是只读借用。借完就还，`person` 还能接着用。
- `person.set_name(...)` 是可写借用。改完也就还了，`person` 还能接着用。前面声明时要写 `let mut person`，就是为了这一步。
- `person.consume()` 是拿走所有权。`person` 被整个交给了 `consume`，从此以后不能再用。要是你在后面再写一句 `person.get_name()`，编译器会直接报错，不会等到程序跑起来才出事。

> **📖 名词解释**
> - **接收者（receiver）**：方法调用 `person.get_name()` 里，点号前面的那个 `person`。方法第一个参数写的 `self`，指的就是它。
> - **`&self`**：接收者的只读借用。写全了是 `self: &Self`，平常都用简写。
> - **`&mut self`**：接收者的可写借用。
> - **`self`**：接收者本身。方法把它整个拿走，所以叫拿走所有权。

---

## 练习

<details>
<summary><strong>🏋️ 练习：切片的滑动窗口平均值</strong>（点击展开）</summary>

**挑战**：写一个函数，它接收一个装着 `f64` 值的切片和一个窗口大小，交回一个装着滚动平均值的 `Vec<f64>`。比如，`[1.0, 2.0, 3.0, 4.0, 5.0]` 配上窗口 3 → `[2.0, 3.0, 4.0]`。

> **💡 生活比喻**
> 滑动窗口像你拿着一个纸框看一排数字，框里每次只装得下 3 个数。从最左边开始，先框住 `1.0, 2.0, 3.0`，算一个平均值；再把框往右挪一格，框住 `2.0, 3.0, 4.0`，再算一个；再挪一格，框住 `3.0, 4.0, 5.0`，再算一个。挪到底就停。三次算出来的平均值依次是 2.0、3.0、4.0，正好是 `[2.0, 3.0, 4.0]`。

> **📖 名词解释**
> - **滚动平均值（rolling average）**：窗口每挪一次就算一次的平均值。“滚动”说的是窗口一路往前滚。
> - **`f64`**：带小数点的数。
> - **`usize`**：只表示 0 和正整数的类型，常用来数“有多少个”。这里用它表示窗口里装几个数。
> - **`&[f64]`**：元素都是 `f64` 的切片，也就是借来的一串数。本章前面讲过，数组和 `Vec` 都能借成切片。
> - **`todo!()`**：一个占位的宏，意思是“这里还没写”。程序一跑到它，就会报错停下。

```rust
fn rolling_average(data: &[f64], window: usize) -> Vec<f64> {
    // 在这里写你的实现
    todo!()
}

fn main() {
    let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
    let avgs = rolling_average(&data, 3);
    println!("{avgs:?}"); // 输出：[2.0, 3.0, 4.0]
}
```

<details>
<summary>🔑 参考答案</summary>

```rust
fn rolling_average(data: &[f64], window: usize) -> Vec<f64> {
    data.windows(window)
        .map(|w| w.iter().sum::<f64>() / w.len() as f64)
        .collect()
}

fn main() {
    let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
    let avgs = rolling_average(&data, 3);
    assert_eq!(avgs, vec![2.0, 3.0, 4.0]);
    println!("{avgs:?}");
}
```

参考答案的函数体只有一行，拆开读：

1. `data.windows(window)` 把切片切成一个个窗口，每个窗口里有 `window` 个数，后一个窗口比前一个往右挪一格。它交回一个**迭代器**（iterator）：一条传送带，每次吐出一个窗口。
2. `.map(|w| ...)` 对传送带上的每个窗口做同一件事：`w.iter().sum::<f64>()` 把窗口里的数按 `f64` 加起来；`w.len() as f64` 是窗口里有几个数，`as f64` 把这个个数换算成带小数的类型；两者相除，就是这个窗口的平均值。
3. `.collect()` 把算出来的平均值依次收进一个新的 `Vec<f64>`。

`assert_eq!` 的意思是“断言两边相等”：不相等，程序就报错停下。这里两边相等，所以接着往下，打印出 `[2.0, 3.0, 4.0]`。

**关键要点**：切片自带不少好用的方法，比如 `.windows()`、`.chunks()` 和 `.split()`，有了它们，就用不着自己拿下标加加减减来算了。在 C# 里，你得用 `Enumerable.Range`，或者用 LINQ 的 `.Skip().Take()`。

> **📖 名词解释**
> - **`.windows(n)`**：每次给出连续的 `n` 个元素，下一个窗口往右挪一格，所以窗口之间是重叠的。
> - **`.chunks(n)`**：把切片切成一段一段，每段最多 `n` 个元素，段和段之间不重叠。
> - **`.split()`**：按你给的条件，把切片在分界处切开，交回切出来的几段。
> - **LINQ**：C# 的一套工具，专门用来对一串数据做“跳过几个、取几个、筛选”这样的加工。
> - **`Enumerable.Range`**：C# 自带的方法，用来生成一串连续的整数。
> - **`.Skip().Take()`**：LINQ 里的两个方法。`Skip` 是跳过前面几个，`Take` 是接着取几个。两个连着用，效果就像“框住中间一段”。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：迷你通讯录</strong>（点击展开）</summary>

用结构体、枚举和方法，做一个小通讯录：

1. 定义一个枚举 `PhoneType { Mobile, Home, Work }`
2. 定义一个结构体 `Contact`，它有 `name: String` 和 `phones: Vec<(PhoneType, String)>` 两个字段
3. 实现 `Contact::new(name: impl Into<String>) -> Self`
4. 实现 `Contact::add_phone(&mut self, kind: PhoneType, number: impl Into<String>)`
5. 实现 `Contact::mobile_numbers(&self) -> Vec<&str>`，它只交回手机号码
6. 在 `main` 里，建一个联系人，加两个电话号码，再打印出手机号码

> **📖 名词解释**
> - **`Vec<(PhoneType, String)>`**：一个列表，每个元素是一个二元组：前一半是电话类型，后一半是号码。
> - **`impl Into<String>`**：写在参数的位置上，意思是“凡是能变成 `String` 的东西，都可以传进来”，比如直接写的 `"Alice"`，或者一个 `String`。函数里再用 `name.into()` 把它变成 `String`。
> - **`Self`**：在 `impl` 块里代表“当前这个类型”，这里就是 `Contact`。

<details>
<summary>🔑 参考答案</summary>

```rust
#[derive(Debug, PartialEq)]
enum PhoneType { Mobile, Home, Work }

#[derive(Debug)]
struct Contact {
    name: String,
    phones: Vec<(PhoneType, String)>,
}

impl Contact {
    fn new(name: impl Into<String>) -> Self {
        Contact { name: name.into(), phones: Vec::new() }
    }

    fn add_phone(&mut self, kind: PhoneType, number: impl Into<String>) {
        self.phones.push((kind, number.into()));
    }

    fn mobile_numbers(&self) -> Vec<&str> {
        self.phones
            .iter()
            .filter(|(kind, _)| *kind == PhoneType::Mobile)
            .map(|(_, num)| num.as_str())
            .collect()
    }
}

fn main() {
    let mut alice = Contact::new("Alice");
    alice.add_phone(PhoneType::Mobile, "+1-555-0100");
    alice.add_phone(PhoneType::Work, "+1-555-0200");
    alice.add_phone(PhoneType::Mobile, "+1-555-0101");

    println!("{}'s mobile numbers: {:?}", alice.name, alice.mobile_numbers());
}
```

把答案读一遍：

- `PhoneType` 是一个枚举：“多选一”的盒子，一个号码只能是手机、家里、工作这三种之一。上面的 `#[derive(Debug, PartialEq)]` 让它能调试打印，也能用 `==` 比较是否相等。
- `Contact` 有两个字段：名字，和一个电话列表。`new` 是关联函数，用 `Contact::new("Alice")` 调用；`add_phone` 要往列表里添东西，所以第一个参数是 `&mut self`；`mobile_numbers` 只读，所以是 `&self`。
- `mobile_numbers` 是一条三步的流水线。`.iter()` 把电话列表放上一条传送带；`.filter(...)` 是筛子，只留下类型是 `Mobile` 的；`.map(...)` 把每条留下的记录拆开，只取出号码，再用 `.as_str()` 变成借来的文字 `&str`；最后 `.collect()` 把号码收进一个新的 `Vec`。
- `|(kind, _)|` 和 `|(_, num)|` 是两个现写的小函数，叫闭包（closure）。竖线之间是参数：把传进来的二元组拆开，用 `kind` 或者 `num` 接住要用的那一半，用 `_` 表示“这一半用不着”。`*kind` 里的 `*` 是顺着引用走到值本身，再拿它和 `PhoneType::Mobile` 比。
- `main` 里给 Alice 加了三个号码：两个手机号，一个工作号。`mobile_numbers()` 只交回手机号，所以最后打印的是 `Alice's mobile numbers: ["+1-555-0100", "+1-555-0101"]`。

> **📖 名词解释**
> - **枚举（enum）**：“多选一”的盒子：一个值只能是其中列出的某一种情况。第 6 章细讲。
> - **`#[derive(Debug, PartialEq)]`**：请编译器自动实现两张能力清单。`Debug` 管的是“能用 `{:?}` 打印”；`PartialEq` 管的是“能用 `==` 比较是否相等”。
> - **迭代器（iterator）**：一条传送带，每次吐出一个元素，直到没有为止。`.iter()`、`.filter()`、`.map()`、`.collect()` 都是围着这条传送带干活的方法：放上去、筛一筛、变一变、收起来。第 12 章细讲。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数。写成 `|参数| 表达式`。第 12 章细讲。
> - **`.as_str()`**：把一个 `String` 借成一段文字 `&str`，不复制，也不拿走。

</details>
</details>

***
