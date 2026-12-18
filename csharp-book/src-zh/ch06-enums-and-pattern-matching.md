## 代数数据类型和 C# 联合类型的对比 {#algebraic-data-types-vs-c-unions}

> **你将学到什么：** Rust 的代数数据类型（能带数据的枚举），对比 C# 里功能有限的判别联合；
> 带穷尽检查的 `match` 表达式；守卫子句；还有嵌套模式的解构。
>
> **难度：** 🟡 中级

先打个比方。

> **💡 生活比喻**
> 想一种“多选一”的收纳盒。盒盖上印着一张清单，写明盒子里只可能是这么几种情况。每一种情况有自己的小格，格子的样子照着要装的东西来设计：有的格放一个数，有的格放一段文字。这种盒子还有一条硬规矩：谁拿到盒子，都得把清单上的每一种情况都处理到，少一种就不合格。
> C# 没有这种现成的盒子，只能自己攒一个：先搭一个空架子，再给每一种情况做一个挂在架子上的小盒。攒出来的盒子没人替你把关：漏掉一种情况，要等到真用盒子的时候才发现出了错。
> Rust 的盒子是出厂就配好的，还有质检员替你把关：清单上少处理了一种，出厂前就拦下来。
>
> 对应到程序里：印着清单的收纳盒是枚举（enum），清单上的每一种情况叫变体（variant）；C# 里“自己攒的盒子”是用继承凑出来的判别联合，空架子是抽象类，挂在架子上的小盒是子类；质检员是编译器，它做的检查叫穷尽检查；“出厂前”就是编译期。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **代数数据类型（algebraic data type）**：类型理论里的叫法，指“由其他类型组合而成的类型”。组合的办法有两种：“或者”——几种情况并列，每次只能是其中一种；“并且”——几样东西打成一个包，每样都在。这本书里说的代数数据类型，就是 Rust 这种每个变体都能带数据的枚举。
> - **枚举（enum）和变体（variant）**：枚举是“多选一”的盒子，一个枚举类型的值，只能是列出来的其中一种情况；变体是盒子里的每一种情况。第 4 章用过简单的枚举，这一章让变体带上数据。
> - **判别联合（discriminated union）**：一块空间，可以装几种类型里的某一种，旁边带着一个“判别值”（也叫标签，tag），说明现在装的是哪一种。Rust 的枚举就是这种东西；C# 没有现成的，只能用类和继承去凑，所以这一章说它“功能有限”。后文说的“联合”，指的都是它。
> - **模式匹配（pattern matching）和穷尽（exhaustive）**：模式匹配是拿一个值去和一连串“样子”（模式）比对，对上哪一个，就走哪一段代码。`match` 的基本写法第 4 章讲过。穷尽是指所有可能的情况一个不落，全都处理到。
> - **守卫子句（guard clause）**：写在一条分支后面的额外条件。模式先对上，条件也成立，才走这条分支。
> - **解构（destructuring）和嵌套模式**：解构是把一个打包好的值拆开，把里面的零件分别交给几个变量（第 5 章拆过元组）。嵌套模式是指拆开一层以后，里面还有打包的东西，可以照着样子接着拆。
> - **编译期 / 运行时**：做饭前看菜谱，是编译期——程序还没跑，编译器在检查；真正开火炒菜，是运行时——程序正在跑。

### C# 的判别联合（功能有限）

先看 C#。这一段代码是两种凑法：前半段用抽象类加继承，凑出一个表示“成功或出错”的 `Result`；后半段用 record 加 `switch` 表达式，凑出一个表示各种形状的 `Shape`。

```csharp
// C# —— 靠继承，只能凑出功能有限的“联合”
public abstract class Result
{
    public abstract T Match<T>(Func<Success, T> onSuccess, Func<Error, T> onError);
}

public class Success : Result
{
    public string Value { get; }
    public Success(string value) => Value = value;
    
    public override T Match<T>(Func<Success, T> onSuccess, Func<Error, T> onError)
        => onSuccess(this);
}

public class Error : Result
{
    public string Message { get; }
    public Error(string message) => Message = message;
    
    public override T Match<T>(Func<Success, T> onSuccess, Func<Error, T> onError)
        => onError(this);
}

// C# 9 起的 record（记录类型）配上模式匹配（好一些）
public abstract record Shape;
public record Circle(double Radius) : Shape;
public record Rectangle(double Width, double Height) : Shape;

public static double Area(Shape shape) => shape switch
{
    Circle(var radius) => Math.PI * radius * radius,
    Rectangle(var width, var height) => width * height,
    _ => throw new ArgumentException("Unknown shape")  // [ERROR] 可能出运行时错误
};
```

这段代码分两半看。

前半段是第一种凑法。`Result` 是一个**抽象类**（abstract class）：它只定规矩，不能直接造出对象。这里的规矩是“凡是算作 `Result` 的，都得会一个叫 `Match` 的方法”。方法名后面的 `<T>` 是一个填类型的空格：交回的结果是什么类型，就填什么。`Success : Result` 和 `Error : Result` 是两个**子类**，冒号读作“继承”：`Success` 是一种 `Result`，里面放着一个值 `Value`；`Error` 也是一种 `Result`，里面放着一条出错信息 `Message`。想按“成功还是出错”分情况处理，得自己手写 `Match` 方法：它收两个函数当参数，一个是遇到 `Success` 时用的 `onSuccess`，一个是遇到 `Error` 时用的 `onError`。两个子类各写一遍。

后半段是第二种凑法，注释说它“好一些”。record（记录类型）是 C# 9 起有的写法，写一个带数据的类型只要一行。`Shape` 是抽象的 record，`Circle` 带着半径 `Radius`，`Rectangle` 带着宽 `Width` 和高 `Height`。`Area` 函数用一个 `switch` 表达式按形状算面积：是 `Circle`，就取出半径，算 π 乘半径再乘半径；是 `Rectangle`，就取出宽和高，相乘。

要留意的是最后一行。`_ => throw new ArgumentException("Unknown shape")` 是一条兜底分支：前面的情况都对不上时，走到这里，抛出一个异常。行尾的注释标着 `[ERROR]`：这里可能出运行时错误。有了 `_` 兜底，就算以后多了一种形状却忘了在这里补一行，编译器也不会提醒，要等程序跑起来才出错。这正是“功能有限”的意思。

> **📖 名词解释**
> - **抽象类（abstract class）**：只能当父类、不能直接造出对象的类。它只定规矩，具体做法交给子类。
> - **继承（inheritance）、父类、子类**：一个类接着另一个类的规矩来写，叫继承。被接着的是父类，接着写的是子类。写法是 `子类 : 父类`。
> - **record（记录类型）**：C# 9 引入的一种以保存数据为主的类型，写起来很省事。
> - **`switch` 表达式**：C# 里按情况分别处理、最后算出一个值的写法。`值 switch { 情况 => 结果, ... }` 读作“看这个值是哪种情况，对上哪种就给哪种结果”。第 4 章的练习里用过。
> - **`_` 兜底分支（catch-all）**：“其余所有情况都走这里”的分支，像一只筐，什么都往里装。
> - **异常（exception）**：C# 程序报错的一种方式。出错的地方不照常返回，而是把错误“抛”出去；没人接住，程序就崩掉。
> - **运行时错误（runtime error）**：程序跑起来以后才暴露的错误。编译器事先查不出来。

### Rust 的代数数据类型（枚举）

再看 Rust。这一段代码定义了三个枚举：`Result`、`Shape` 和 `Value`，还给 `Shape` 和 `Value` 各写了一个方法。

```rust
// Rust —— 真正的代数数据类型，配上穷尽的模式匹配
#[derive(Debug, Clone)]
pub enum Result<T, E> {
    Ok(T),
    Err(E),
}

#[derive(Debug, Clone)]
pub enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
    Triangle { base: f64, height: f64 },
}

impl Shape {
    pub fn area(&self) -> f64 {
        match self {
            Shape::Circle { radius } => std::f64::consts::PI * radius * radius,
            Shape::Rectangle { width, height } => width * height,
            Shape::Triangle { base, height } => 0.5 * base * height,
            // [OK] 少了任何一个变体，编译器都会报错！
        }
    }
}

// 进阶：枚举的各个变体可以带不同的类型
#[derive(Debug)]
pub enum Value {
    Integer(i64),
    Float(f64),
    Text(String),
    Boolean(bool),
    List(Vec<Value>),  // 递归类型！
}

impl Value {
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Integer(_) => "integer",
            Value::Float(_) => "float",
            Value::Text(_) => "text",
            Value::Boolean(_) => "boolean",
            Value::List(_) => "list",
        }
    }
}
```

对照着 C# 那一段来看：

- `Shape` 是一个枚举，三个变体 `Circle { radius: f64 }`、`Rectangle { width: f64, height: f64 }`、`Triangle { base: f64, height: f64 }`，各自带着算面积要用的数。C# 那边要用一个抽象 record 加上子类才凑得出来的东西，这里几行就写完了，而且多了一种 `Triangle`（三角形）。
- `impl Shape { ... }` 是给 `Shape` 写方法的地方（第 5 章讲过）。`area` 方法对 `self`——调用这个方法的那个形状——做 `match`，每个变体一条分支。这里的模式是 `Shape::Circle { radius }` 这样带花括号的写法：对上 `Circle` 变体的同时，把它里面的 `radius` 字段交给一个同名的变量。
- 注释 `[OK]` 说的是穷尽检查：少了任何一个变体（比如忘了 `Triangle`），编译器就会报错，不让你编译通过。C# 那边对应的是 `[ERROR]`：漏了要等到运行时才出错。这里用不着兜底分支。
- `Result<T, E>` 是第 4 章的练习里用过的枚举：`Ok(T)` 表示成功，装着一个类型为 `T` 的值；`Err(E)` 表示出错，装着一个类型为 `E` 的错误。它本身也只是两个变体的枚举。
- `Value` 是进阶的例子，注释说“枚举的各个变体可以带不同的类型”：`Integer` 带一个 `i64` 整数，`Float` 带一个 `f64` 小数，`Text` 带一段 `String` 文字，`Boolean` 带一个 `bool` 值（真或假），`List` 带一个 `Vec<Value>`，也就是一串 `Value`。`type_name` 方法回答“我是哪一种值”，模式里的 `_` 表示“里面的数据我不看”。

`List(Vec<Value>)` 这一行行尾的注释是“递归类型”：`Value` 的 `List` 变体里装的又是 `Value`，盒子里面还能装同样的盒子，像俄罗斯套娃。所以一个 `Value` 可以是“一个列表，列表里又装着别的 `Value`”。

> **📖 名词解释**
> - **递归（recursive）**：自己里面还可以装自己。`Value` 的 `List` 变体里装的是 `Vec<Value>`，也就是一串 `Value`。
> - **`#[derive(...)]`**：让编译器自动替你写一些常用功能。`Debug` 让这个类型的值能用调试格式打印（第 3 章讲过），`Clone` 让它能复制一份，`PartialEq` 让它能用 `==` 比较是否相等。
> - **`pub`**：public（公开）的缩写，意思是别的文件、别的模块也可以用这个名字。
> - **`impl`**：implement（实现）的缩写。`impl Shape { ... }` 里的函数，是属于 `Shape` 这个类型的方法。

```mermaid
graph TD
    subgraph "C# 的判别联合（变通的做法）"
        CS_ABSTRACT["抽象类 Result"]
        CS_SUCCESS["子类 Success : Result"]
        CS_ERROR["子类 Error : Result"]
        CS_MATCH["手写 Match 方法<br/>或者 switch 表达式"]
        CS_RUNTIME["[ERROR] 漏了情况<br/>会出运行时异常"]
        CS_HEAP["[ERROR] 类的继承<br/>要在堆上分配"]
        
        CS_ABSTRACT --> CS_SUCCESS
        CS_ABSTRACT --> CS_ERROR
        CS_SUCCESS --> CS_MATCH
        CS_ERROR --> CS_MATCH
        CS_MATCH --> CS_RUNTIME
        CS_ABSTRACT --> CS_HEAP
    end
    
    subgraph "Rust 的代数数据类型"
        RUST_ENUM["enum Shape { ... }"]
        RUST_VARIANTS["Circle { radius }<br/>Rectangle { width, height }<br/>Triangle { base, height }"]
        RUST_MATCH["match shape { ... }"]
        RUST_EXHAUSTIVE["[OK] 穷尽检查<br/>编译期的保证"]
        RUST_STACK["[OK] 在栈上分配<br/>内存用得省"]
        RUST_ZERO["[OK] 零成本抽象"]
        
        RUST_ENUM --> RUST_VARIANTS
        RUST_VARIANTS --> RUST_MATCH
        RUST_MATCH --> RUST_EXHAUSTIVE
        RUST_ENUM --> RUST_STACK
        RUST_STACK --> RUST_ZERO
    end
    
    style CS_RUNTIME fill:#ffcdd2,color:#000
    style CS_HEAP fill:#fff3e0,color:#000
    style RUST_EXHAUSTIVE fill:#c8e6c9,color:#000
    style RUST_STACK fill:#c8e6c9,color:#000
    style RUST_ZERO fill:#c8e6c9,color:#000
```

上面这张图把两边的差别画在了一起。看图的方法：上面的大方框是 C# 这一边，下面的大方框是 Rust 这一边；每个小方框是一样东西；箭头是“引出”或者“带来”。底色偏红、偏橙的方框（都标着 `[ERROR]`）是短处，底色偏绿的方框（都标着 `[OK]`）是长处。

C# 这一边：抽象类 `Result` 引出两个子类 `Success` 和 `Error`；它们靠“手写 `Match` 方法或者 `switch` 表达式”来分情况处理，这条路带来一个短处——漏了情况，会出运行时异常。另一个短处是：用类的继承来做，对象要放在堆上。

Rust 这一边：枚举 `Shape` 列出各个变体，交给 `match` 处理；`match` 带来穷尽检查，这是编译期的保证。枚举放在栈上，内存用得省；再往下，就是零成本抽象。

> **📖 名词解释**
> - **栈（stack）和堆（heap）**：栈是手边的文具盒，拿取快、空间小、用完即收；堆是仓库，空间大，但要登记、找起来慢一点。
> - **零成本抽象（zero-cost abstraction）**：写起来更方便的语法，编译出来的代码和亲手写的高效代码一样快，不多花性能。图里说，Rust 的代数数据类型就是这样的抽象。

***

## 枚举和模式匹配

Rust 的枚举比 C# 的枚举强大得多：它能带数据，而且是类型安全编程的基础。

先打个比方。

> **💡 生活比喻**
> C# 的枚举像一排号码牌：`Pending`、`Approved`、`Rejected`，每块牌子只有一个名字。牌子能告诉你“是哪一种情况”，可牌子上没地方写别的。
> Rust 的枚举像前面说的“多选一”收纳盒：每一种情况是一个变体。有的变体什么都不带，有的变体带着自己的小格，格子里可以放一个数、一段文字，甚至好几样东西。
>
> 对应到程序里：号码牌是 C# 的 `enum`；收纳盒是 Rust 的 `enum`；每种情况自带的小格，是变体带的数据。

> **📖 名词解释**
> - **类型安全（type-safe）**：类型上的规矩由编译器盯着，不合规矩的用法在编译期就被拦下来。比如想用变体里的数据，就得先对上那个变体，编译器不让你闭着眼睛乱拿。靠这种办法写程序，就是类型安全编程。

### C# 枚举的局限

先看 C# 的枚举。

```csharp
// C# 的枚举 —— 只是一组起了名字的常量
public enum Status
{
    Pending,
    Approved,
    Rejected
}

// C# 的枚举，给每个名字指定背后的数值
public enum HttpStatusCode
{
    OK = 200,
    NotFound = 404,
    InternalServerError = 500
}

// 想带复杂一点的数据，就得另外写几个类
public abstract class Result
{
    public abstract bool IsSuccess { get; }
}

public class Success : Result
{
    public string Value { get; }
    public override bool IsSuccess => true;
    
    public Success(string value)
    {
        Value = value;
    }
}

public class Error : Result
{
    public string Message { get; }
    public override bool IsSuccess => false;
    
    public Error(string message)
    {
        Message = message;
    }
}
```

这段代码是三个例子：

- `Status` 是最普通的枚举：三个名字 `Pending`（待处理）、`Approved`（已通过）、`Rejected`（已拒绝）。注释说得很直接：它只是一组起了名字的常量。
- `HttpStatusCode` 给每个名字指定了背后的数值：`OK` 是 200，`NotFound` 是 404，`InternalServerError` 是 500。这是 HTTP 给每种回答定的编号，上网时见到的“404”就是“找不到这个页面”。
- 第三个例子说明枚举的局限：枚举里除了名字和数值，放不下别的东西。想表示“成功，带着一个值”和“出错，带着一条信息”这样带数据的情况，注释说“得另外写几个类”。于是又回到抽象类 `Result` 加两个子类的凑法：`Result` 定了一个属性 `IsSuccess`（“是不是成功”，值只有真和假两种），`Success` 把它定成 `true`，带着 `Value`；`Error` 把它定成 `false`，带着 `Message`。

> **📖 名词解释**
> - **常量（constant）**：固定不变的值。“起了名字的常量”就是给几个固定的值各起一个名字，以后用名字来指代它。
> - **属性（property）**：C# 里挂在对象上、可以读的数据。`public string Value { get; }` 是一个只能读的属性，名叫 `Value`，类型是 `string`（一段文字）。
> - **`bool`**：只有 `true`（真）和 `false`（假）两种值的类型。
> - **HTTP 响应（response）**：浏览器向网站要一个网页，网站服务器给浏览器的回答。每种回答有一个编号，比如 200 表示“成功”，404 表示“找不到”。

### Rust 枚举的强大之处

再看 Rust 的枚举。

```rust
// 简单的枚举（和 C# 的枚举差不多）
#[derive(Debug, PartialEq)]
enum Status {
    Pending,
    Approved,
    Rejected,
}

// 带数据的枚举（这正是 Rust 大显身手的地方！）
#[derive(Debug)]
enum Result<T, E> {
    Ok(T),      // Ok 变体：成功，装着一个类型为 T 的值
    Err(E),     // Err 变体：出错，装着一个类型为 E 的错误
}

// 带不同数据类型的复杂枚举
#[derive(Debug)]
enum Message {
    Quit,                       // 不带数据
    Move { x: i32, y: i32 },   // 像结构体一样的变体
    Write(String),             // 像元组一样的变体
    ChangeColor(i32, i32, i32), // 带多个值
}

// 真实世界的例子：HTTP 响应
#[derive(Debug)]
enum HttpResponse {
    Ok { body: String, headers: Vec<String> },
    NotFound { path: String },
    InternalError { message: String, code: u16 },
    Redirect { location: String },
}
```

对照着 C# 那一段看。

`Status` 和 C# 的 `Status` 长得差不多：三个变体，都不带数据。注释说它“和 C# 的枚举差不多”。

`Result<T, E>` 就不一样了。`Ok(T)` 和 `Err(E)` 各带一份数据，而且数据的类型先用字母 `T`、`E` 空着，等用的时候再填。这是泛型的写法，尖括号里就是填类型的空格。注释说“这正是 Rust 大显身手的地方”。

`Message` 是更复杂的例子：四个变体四种长相，注释逐个点了出来。

- `Quit`：不带数据。
- `Move { x: i32, y: i32 }`：像结构体一样的变体，带两个有名字的字段 `x` 和 `y`。
- `Write(String)`：像元组一样的变体，按位置带一份数据，这里是一段文字。
- `ChangeColor(i32, i32, i32)`：带多个值，按位置带三份数据，这里是三个整数。

这几种长相可以混在同一个枚举里，用不着为每一种另写一个类。

`HttpResponse` 是注释说的“真实世界的例子”：服务器给浏览器的回答。`Ok` 带着正文 `body` 和一串头信息 `headers`，`NotFound` 带着没找到的路径 `path`，`InternalError` 带着出错信息 `message` 和编号 `code`，`Redirect` 带着要跳转去的地址 `location`。四种回答各带各的数据，一个枚举全装下了。

> **📖 名词解释**
> - **泛型（generics）**：带“空格”的代码模板，用的时候把具体类型填进去。`Result<T, E>` 里的 `T` 和 `E` 就是两个空格：`T` 是成功时装的值的类型，`E` 是出错时装的错误的类型。
> - **结构体（struct）**：把几样有名字的数据打成一个包的类型，第 5 章讲过。
> - **元组（tuple）**：把几样数据按位置打包的类型，第 5 章讲过。
> - **变体的三种长相**：变体名后面什么都不写，就不带数据；加括号，就像元组一样按位置带数据；加花括号，就像结构体一样带有名字的字段。
> - **头信息（headers）**：HTTP 回答里附带的附加说明，比如回答的格式、日期，每一条都是一小段文字。所以 `headers` 的类型是 `Vec<String>`，一串文字。

### 用 match 做模式匹配

先看 C# 怎样按情况处理，再看 Rust 的 `match`。

```csharp
// C# 的 switch 语句（功能有限）
public string HandleStatus(Status status)
{
    switch (status)
    {
        case Status.Pending:
            return "Waiting for approval";
        case Status.Approved:
            return "Request approved";
        case Status.Rejected:
            return "Request rejected";
        default:
            return "Unknown status"; // 总得写 default（默认分支）
    }
}

// C# 的模式匹配（C# 8 以后才有）
public string HandleResult(Result result)
{
    return result switch
    {
        Success success => $"Success: {success.Value}",
        Error error => $"Error: {error.Message}",
        _ => "Unknown result" // 还是得有兜底分支
    };
}
```

`HandleStatus` 按三种状态返回一句话：`Pending` 是“等待审批”，`Approved` 是“请求已通过”，`Rejected` 是“请求被拒绝”。注释说这种 `switch` 语句“功能有限”：三种情况都列全了，末尾还得写一个 `default`，行尾的注释写着“总得写 default”。

`HandleResult` 用的是 C# 8 以后才有的模式匹配，写成一个 `switch` 表达式。`Success success => ...` 读作“`result` 要是 `Success`，就把它交给变量 `success`，算出后面的字符串”。`$"..."` 里的大括号会把变量的值填进文字里。可是注释提醒你：最后还是得有兜底的 `_`。

```rust
// Rust 的 match —— 穷尽，而且本事大
fn handle_status(status: Status) -> String {
    match status {
        Status::Pending => "Waiting for approval".to_string(),
        Status::Approved => "Request approved".to_string(),
        Status::Rejected => "Request rejected".to_string(),
        // 用不着兜底分支 —— 编译器保证穷尽
    }
}

// 模式匹配，同时把数据取出来
fn handle_result<T, E>(result: Result<T, E>) -> String 
where 
    T: std::fmt::Debug,
    E: std::fmt::Debug,
{
    match result {
        Result::Ok(value) => format!("Success: {:?}", value),
        Result::Err(error) => format!("Error: {:?}", error),
        // 穷尽 —— 用不着兜底分支
    }
}

// 复杂一点的模式匹配
fn handle_message(msg: Message) -> String {
    match msg {
        Message::Quit => "Goodbye!".to_string(),
        Message::Move { x, y } => format!("Move to ({}, {})", x, y),
        Message::Write(text) => format!("Write: {}", text),
        Message::ChangeColor(r, g, b) => format!("Change color to RGB({}, {}, {})", r, g, b),
    }
}

// 处理 HTTP 响应
fn handle_http_response(response: HttpResponse) -> String {
    match response {
        HttpResponse::Ok { body, headers } => {
            format!("Success! Body: {}, Headers: {:?}", body, headers)
        },
        HttpResponse::NotFound { path } => {
            format!("404: Path '{}' not found", path)
        },
        HttpResponse::InternalError { message, code } => {
            format!("Error {}: {}", code, message)
        },
        HttpResponse::Redirect { location } => {
            format!("Redirect to: {}", location)
        },
    }
}
```

Rust 这边的四个函数，和 C# 对照着看：

- `handle_status`：三条分支正好对应 `Status` 的三个变体，没有兜底分支。注释说了原因：编译器保证穷尽，用不着默认分支。
- `handle_result`：对 `Result<T, E>` 做 `match`，同时把数据取出来。`Result::Ok(value)` 把成功的值交给 `value`，`Result::Err(error)` 把错误交给 `error`，再用 `format!` 填进文字里。这里同样没有兜底分支。`where` 后面那两行 `T: std::fmt::Debug` 和 `E: std::fmt::Debug` 是对两个空格提的要求：填进来的类型必须会用调试格式打印，因为函数里用 `{:?}` 打印它们。
- `handle_message`：`Message` 的四个变体各一条分支。带花括号的 `Message::Move { x, y }` 把两个字段交给 `x` 和 `y`；带括号的 `Message::Write(text)` 把那段文字交给 `text`；`Message::ChangeColor(r, g, b)` 把三个数交给 `r`、`g`、`b`。对上的同时就把数据取了出来，这就是注释说的“模式匹配，同时把数据取出来”。
- `handle_http_response`：`HttpResponse` 的四个变体各一条分支，道理相同。`headers` 是一个 `Vec<String>`，要用调试格式 `{:?}` 打印；其余的值用普通的 `{}` 就行。

> **📖 名词解释**
> - **`format!`**：把值填进一段文字的宏（macro：会写代码的代码，像印章，编译之前替你盖出一模一样的一段代码）。`format!("Move to ({}, {})", x, y)` 的意思是：把 `x`、`y` 按顺序填进两个 `{}` 里，得到一段新的文字。
> - **`{}` 和 `{:?}`**：都是“在这里填值”的记号。`{}` 是普通的打印写法，`{:?}` 是调试格式的打印写法（第 3 章讲过）。
> - **`Debug`**：一个 trait（能力清单），清单上的事是“会用调试格式打印自己”。`where T: std::fmt::Debug` 读作“要求 `T` 会做 `Debug` 清单上的事”。`where` 另起一行，把对泛型空格的要求集中写在一起。
> - **`.to_string()`**：做出一段这个函数自己拥有的 `String`（第 3 章讲过 `String` 和 `&str` 的区别）。

### 守卫和进阶模式 {#guards-and-advanced-patterns}

这一段代码有两个例子：一个带守卫，一个匹配范围。

```rust
// 带守卫的模式匹配
fn describe_number(x: i32) -> String {
    match x {
        n if n < 0 => "negative".to_string(),
        0 => "zero".to_string(),
        n if n < 10 => "single digit".to_string(),
        n if n < 100 => "double digit".to_string(),
        _ => "large number".to_string(),
    }
}

// 匹配一段范围
fn describe_age(age: u32) -> String {
    match age {
        0..=12 => "child".to_string(),
        13..=19 => "teenager".to_string(),
        20..=64 => "adult".to_string(),
        65.. => "senior".to_string(),
    }
}

// 解构结构体和元组
```

`describe_number`（描述一个数）用的是守卫：在模式后面加一个 `if` 条件，比如 `n if n < 0`。读法是：先把值交给变量 `n`，再检查条件；条件成立才走这条分支，不成立就接着试下一条。从上往下依次是：小于 0 是 `negative`（负数）；0 是 `zero`；小于 10 是 `single digit`（一位数）；小于 100 是 `double digit`（两位数）；剩下的都是 `large number`（大数）。

`match` 是从上往下逐条试的，所以顺序要紧：`0 => "zero"` 必须排在 `n if n < 10` 前面，不然 0 会先被 `n if n < 10` 接走。最后还得有兜底的 `_`：守卫里的条件编译器不会替你算，带守卫的分支不能算作“已经覆盖”，所以要让 `match` 穷尽，就得用 `_` 把剩下的情况全接住。

`describe_age`（描述年龄）用的是范围模式：`0..=12` 是从 0 到 12，两头都算；`13..=19`、`20..=64` 同理；`65..` 不写终点，意思是 65 和更大的数。四条分别是 `child`（小孩）、`teenager`（青少年）、`adult`（成年人）、`senior`（老年人）。`age` 的类型是 `u32`，只能表示 0 和正整数，而这四段范围首尾相接，把所有情况都盖住了，所以这里用不着 `_`。

代码块最后一行注释只留了一个题目：“解构结构体和元组”，后面没有配代码。解构是第 5 章拆元组时用过的办法：把一个打包好的值拆开，零件分别交给变量。其实这一章的代码早就在这样做：`Message::Move { x, y }` 是在拆一个像结构体的变体，`HttpResponse::Ok { body, headers }` 也是。所谓嵌套，就是拆开一层以后，里面要是还有打包的东西，可以接着拆。

> **📖 名词解释**
> - **守卫（match guard）**：写在分支后面的一个 `if` 条件，比如 `n if n < 0`。前面先对上，再检查条件；条件成立，才走这条分支。
> - **范围模式（range pattern）**：`0..=12` 这样的写法，表示从 0 到 12 的一段范围，两头的数都包含在内。`65..` 没有终点，表示 65 往上的所有数。
> - **`i32` 和 `u32`**：两种整数类型。`i32` 能表示负数、0 和正数；`u32` 只能表示 0 和正数。

<details>
<summary><strong>🏋️ 练习：命令解析器</strong>（点击展开）</summary>

**挑战**：用 Rust 的枚举给一套命令行（CLI）命令建模。把用户输入的一行文字解析成 `Command` 枚举，再对每个变体执行相应的动作。遇到不认识的命令，要用像样的错误处理来应对。

> **📖 名词解释**
> - **命令行（CLI，command-line interface）**：不用鼠标点按钮，而是敲字来指挥电脑的操作方式。敲进去的一行字叫命令，命令后面跟的词叫参数。
> - **解析（parse）**：把一段文字按规矩拆开，弄明白它的意思。这里是把 `"move 3 4"` 这样一行字，拆成“命令是移动，坐标是 3 和 4”。
> - **建模（model）**：用代码把“有哪些情况、每种情况带什么数据”描述出来。
> - **`todo!()`**：一个占位的宏，意思是“这里还没写”。程序跑到这里会当场报错停下，等你把真正的代码填上。

要写的东西一共三样：

1. 一个枚举 `Command`，四个变体：`Quit`（退出）、`Echo(String)`（把一句话原样说一遍）、`Move { x: i32, y: i32 }`（移动到某个位置）、`Count(u32)`（数到某个数）。
2. 一个解析函数 `parse_command`：收下一行输入，交出一个 `Result<Command, String>`——认出来了就是 `Ok(命令)`，认不出来就是 `Err(说明原因的文字)`。
3. 一个执行函数 `execute`：收下一个 `Command`，对每个变体做 `match`，返回一段描述。

先自己动手写一写，再展开看答案。

```rust
// 起始代码 —— 把空填上
#[derive(Debug)]
enum Command {
    // TODO（待办）：加上这几个变体：Quit、Echo(String)、Move { x: i32, y: i32 }、Count(u32)
}

fn parse_command(input: &str) -> Result<Command, String> {
    let parts: Vec<&str> = input.splitn(2, ' ').collect();
    // TODO（待办）：对 parts[0] 做 match，并解析参数
    todo!()
}

fn execute(cmd: &Command) -> String {
    // TODO（待办）：对每个变体做 match，返回一段描述
    todo!()
}
```

起始代码已经把输入切好了：`input.splitn(2, ' ')` 的意思是“按空格切一刀，最多切成两段”，切出来的结果收进一个 `Vec<&str>`。比如 `"move 3 4"` 会切成 `"move"` 和 `"3 4"`：第一段 `parts[0]` 是命令的名字，剩下的 `parts[1]` 是参数。三处 `TODO` 就是要你填的空。

<details>
<summary>🔑 参考答案</summary>

```rust
#[derive(Debug)]
enum Command {
    Quit,
    Echo(String),
    Move { x: i32, y: i32 },
    Count(u32),
}

fn parse_command(input: &str) -> Result<Command, String> {
    let parts: Vec<&str> = input.splitn(2, ' ').collect();
    match parts[0] {
        "quit" => Ok(Command::Quit),
        "echo" => {
            let msg = parts.get(1).unwrap_or(&"").to_string();
            Ok(Command::Echo(msg))
        }
        "move" => {
            let args = parts.get(1).ok_or("move requires 'x y'")?;
            let coords: Vec<&str> = args.split_whitespace().collect();
            let x = coords.get(0).ok_or("missing x")?.parse::<i32>().map_err(|e| e.to_string())?;
            let y = coords.get(1).ok_or("missing y")?.parse::<i32>().map_err(|e| e.to_string())?;
            Ok(Command::Move { x, y })
        }
        "count" => {
            let n = parts.get(1).ok_or("count requires a number")?
                .parse::<u32>().map_err(|e| e.to_string())?;
            Ok(Command::Count(n))
        }
        other => Err(format!("Unknown command: {other}")),
    }
}

fn execute(cmd: &Command) -> String {
    match cmd {
        Command::Quit           => "Goodbye!".to_string(),
        Command::Echo(msg)      => msg.clone(),
        Command::Move { x, y }  => format!("Moving to ({x}, {y})"),
        Command::Count(n)       => format!("Counted to {n}"),
    }
}
```

答案里的思路是这样的：

- **对命令名做 `match`**：`match parts[0]` 按命令的名字分支。`"quit"`、`"echo"`、`"move"`、`"count"` 四条各造出一个对应的 `Command`，包在 `Ok` 里交出去。
- **`"echo"` 这一条**：`parts.get(1).unwrap_or(&"").to_string()` 的意思是：有参数，就拿来当要说的话；没有参数，就用一段空文字。
- **`?` 运算符**：看 `parts.get(1).ok_or("move requires 'x y'")?` 这一行。`parts.get(1)` 可能拿到参数，也可能拿不到；`ok_or(...)` 在拿不到的时候，把它变成一个写着原因的错误。末尾的 `?` 的意思是：结果是 `Ok`，就把里面的值取出来接着往下走；结果是 `Err`，就立刻结束函数，把这个错误原样交出去。所以后面几步可以一个接一个地写，不用每一步都重写一遍“出错了怎么办”。
- **`parse` 和 `map_err`**：`parse::<i32>()` 把一段文字变成整数，变不成（比如用户敲的不是数字）就会出错。`map_err(|e| e.to_string())` 把这个出错信息变成一段文字，因为函数说好了错误类型是 `String`。
- **兜底的 `other`**：最后一条 `other => Err(...)` 不是可有可无的。`parts[0]` 是一段文字，可能的内容列不完，编译器要求有一条兜底分支。`other` 接住用户敲的那句话，拼成 `Unknown command: ...` 的错误交出去。
- **`execute`**：对 `Command` 的四个变体做 `match`，没有兜底分支——变体只有四个，编译器认得全。

举三个例子：输入 `"quit"`，解析出 `Command::Quit`，执行后得到 `Goodbye!`；输入 `"move 3 4"`，执行后得到 `Moving to (3, 4)`；输入 `"jump"`，解析这一步就返回错误 `Unknown command: jump`。

**关键要点**：
- 每个变体可以带不同的数据——用不着一整套类的继承体系
- `match` 逼着你处理每一个变体，不让任何情况被忘掉
- 一串 `?` 就把错误的层层传递串好了——不用一层套一层的 try-catch

最后一条说的是 C# 和 Rust 处理错误的差别。C# 里，可能出错的代码要用 `try` 包起来，后面跟 `catch` 接住错误；好几个步骤各自都要这样处理，就容易写成一层套一层的 try-catch。Rust 里，只要在每个可能出错的步骤后面写一个 `?`。

</details>
</details>
