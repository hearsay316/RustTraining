## 穷尽的模式匹配：编译器的保证，对比运行时的错误 {#exhaustive-pattern-matching-compiler-guarantees-vs-runtime-errors}

> **你将学到什么：** 为什么 C# 的 `switch` 表达式会悄无声息地漏掉一些情况，而 Rust 的 `match` 在编译期就能把它们查出来；为了做到空值安全，`Option<T>` 和 `Nullable<T>` 各是怎么做的；还有怎样用 `Result<T, E>` 做出自定义的错误类型。
>
> **难度：** 🟡 中级

先打个比方。

> **💡 生活比喻**
> 一家小餐馆卖四种套餐，墙上贴着一张菜谱，写着每一种套餐怎么做。
> Rust 的编译器像一位严格的领班。做饭之前先看菜谱（这是编译期：程序还没跑，编译器正在检查代码），他会逐项核对：菜谱上必须把四种套餐的做法都写出来，少一种，就不许开火。哪天菜单上添了第五种套餐，他会立刻把菜谱退回来：“新添的这种还没写做法。”
> C# 的 `switch` 表达式像一位好说话的领班。同样是做饭前看菜谱，发现少了一种，他只在门口贴张便条提醒一下，照样开火（编译通过）。等到真有客人点了那一种（这是运行时：程序正在跑），厨房才发现没人会做，当场乱了套（程序出错）。
>
> 对应到程序里：菜谱是 `match` 或者 `switch` 表达式里的那几条分支；套餐是枚举的变体；“不许开火”是编译错误；“贴张便条”是编译警告；“客人点到了才发现”是程序运行时出错。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **穷尽（exhaustive）、穷尽匹配（exhaustive matching）**：把每一种可能的情况都列出来，一种都不漏。枚举和 `match` 第 6 章讲过，这里不多重复。
> - **变体（variant）**：枚举（“多选一”的盒子）里的一种情况。
> - **`switch` 表达式**：C# 里按情况分别处理的写法，“是这种情况就怎样，是那种情况就怎样……”，整个 `switch` 最后会算出一个值。
> - **编译器（compiler）**：把你写的代码翻译成电脑能执行的指令的程序。
> - **编译期和运行时**：做饭前看菜谱，是编译期，这时程序还没跑，编译器在检查代码；真正开火炒菜，是运行时，这时程序正在跑。
> - **编译警告（warning）和编译错误（error）**：编译器挑毛病，分两个等级。警告只是提醒，程序照样能做出来；错误是当场拦下，程序做不出来。
> - **异常（exception）**：程序运行时出的错。程序会停下手里的活，把这个错报告出来（专业说法叫“抛出”）；没人处理它，程序就崩溃。
> - **`null`**：表示“这里什么都没有”的一种特殊值。
> - **空值安全（null safety）**：保证程序不会顺着“什么都没有”的值接着往下用，从而不出错。
> - **`Nullable<T>`**：C# 里表示“可能有一个值，也可能没有”的写法，专门用在值类型（value type）上。值类型是 `int`、`double` 这类类型：变量的值本身就是那个数，所以本来不可能是 null。
> - **`Option<T>`**：Rust 里“可能有，也可能没有”的盒子：有就是 `Some`（里面装着那样东西），没有就是 `None`。
> - **`Result<T, E>`**：Rust 里表示“一次操作要么成功，要么失败”的盒子：成功是 `Ok`，失败是 `Err`。
> - **自定义错误类型（custom error type）**：自己定义的一种类型，专门用来说明“这一回错在哪里”。

### C# 的 `switch` 表达式：还是不完整

先看 C#。下面这段代码里有两个 `switch` 表达式：一个对枚举做匹配，一个对对象做匹配。两个都漏了一种情况，可编译器都不拦。

```csharp
// C# 的 switch 表达式看上去把情况都列全了，可编译器并不保证这一点
public enum HttpStatus { Ok, NotFound, ServerError, Unauthorized }

public string HandleResponse(HttpStatus status) => status switch
{
    HttpStatus.Ok => "Success",
    HttpStatus.NotFound => "Resource not found",
    HttpStatus.ServerError => "Internal error",
    // 少了 Unauthorized 这一种情况 —— 照样能编译，只给一个警告 CS8524，但不是错误！
    // 运行时：status 是 Unauthorized 时，抛出 SwitchExpressionException
};

// 就算有可空方面的警告，这段照样能编译：
public class User 
{
    public string Name { get; set; }
    public bool IsActive { get; set; }
}

public string ProcessUser(User? user) => user switch
{
    { IsActive: true } => $"Active: {user.Name}",
    { IsActive: false } => $"Inactive: {user.Name}",
    // 少了 null 这一种情况 —— 编译器给的是警告 CS8655，但不是错误！
    // 运行时：user 是 null 时，抛出 SwitchExpressionException
};
```

这段代码分上下两半。

上半截：`HttpStatus` 是一个枚举，列的是服务器回答请求时用的四种状态。`HandleResponse`（“处理回答”）收下一个状态，用 `switch` 表达式算出一句话。它只写了前三种情况，漏了 `Unauthorized`。注释说了两件事：第一，这样照样能编译，编译器只给一个编号是 CS8524 的警告，不是错误；第二，程序运行时如果碰到的状态正是 `Unauthorized`，没有哪个分支对得上，就抛出 `SwitchExpressionException`。

下半截：`User` 是一个类，有 `Name`（名字）和 `IsActive`（是否处于激活状态）两项数据。`ProcessUser`（“处理用户”）的参数类型写的是 `User?`，意思是“可能传进来一个 `User`，也可能是 null”。两条分支分别对上 `IsActive` 是 `true` 和 `false` 的用户，可“`user` 是 null”这一种情况没有写。注释说：编译器给的是警告 CS8655，不是错误；运行时 `user` 真是 null 的话，同样抛出 `SwitchExpressionException`。

> **📖 名词解释**
> - **HTTP 状态（HTTP status）**：服务器回答请求时带的一个记号，用来说明“这一回请求的结果怎么样”：正常、找不到、出错了，等等。服务器（server）是在网络上专门接收并回答请求的电脑或程序。枚举名 `HttpStatus` 就是“HTTP 状态”的意思，四个变体分别是：`Ok`（正常）、`NotFound`（找不到）、`ServerError`（服务器出错了）、`Unauthorized`（没有权限）。
> - **类（class）**：把一些数据和处理这些数据的方法打包在一起的一种写法。
> - **`{ get; set; }`（属性，property）**：写在 C# 类里的一项数据。`get` 表示可以读，`set` 表示可以改。
> - **`User?`、`string?`**：在类型后面加一个 `?`，意思是“这个值可能是这种类型，也可能是 null”。
> - **`{ IsActive: true }`**：一种模式，意思是“这个对象的 `IsActive` 是 `true`”。
> - **C# 里拼文字的写法 `$"Active: {user.Name}"`**：花括号里的 `user.Name` 会被换成真正的名字，得到“Active: 某个名字”，意思是“激活的：某某”；另一条分支里的 `Inactive` 是“未激活的”。
> - **CS8524 和 CS8655**：C# 编译器警告的编号。CS8524 的意思是“这个 `switch` 表达式没有把它可能遇到的值全处理到”；CS8655 的意思是“这个 `switch` 表达式没有处理 null 的输入”。
> - **`SwitchExpressionException`**：程序运行时，`switch` 表达式碰到了一个值，没有任何分支能对上，就抛出这个异常。

再来看第二段。它说的是：漏掉情况这件事，不光写代码的时候没人拦，以后给枚举添新情况的时候也没人拦。

```csharp
// 以后给枚举加一个新变体，已有的 switch 不会因此编译不过
public enum HttpStatus 
{ 
    Ok, 
    NotFound, 
    ServerError, 
    Unauthorized,
    Forbidden  // 加上它，只会再多一个 CS8524 警告，不会让编译失败！
}
```

这段代码给 `HttpStatus` 添了第五个变体 `Forbidden`（禁止访问）。行尾的注释说：加上它，只会再多一个 CS8524 警告，已有的那些 `switch` 表达式照样编译通过。也就是说，前面的 `HandleResponse` 里并没有写 `Forbidden` 这一条，可程序还是能做出来，漏掉的情况要等到运行时才冒出来。

### Rust 的模式匹配：真正的穷尽

再看 Rust。还是对 `HttpStatus` 做匹配，这一回少写一种情况，编译器会直接报错。

```rust
#[derive(Debug)]
enum HttpStatus {
    Ok,
    NotFound, 
    ServerError,
    Unauthorized,
}

fn handle_response(status: HttpStatus) -> &'static str {
    match status {
        HttpStatus::Ok => "Success",
        HttpStatus::NotFound => "Resource not found", 
        HttpStatus::ServerError => "Internal error",
        HttpStatus::Unauthorized => "Authentication required",
        // 少了任何一种情况，编译器都报错！
        // 这是真的编译不过
    }
}

// 新加一个变体，所有用到这个枚举的地方都会编译不过
#[derive(Debug)]
enum HttpStatus {
    Ok,
    NotFound,
    ServerError, 
    Unauthorized,
    Forbidden,  // 加上它，handle_response() 就编译不过了
}
// 编译器逼着你把所有情况都处理好

// 对 Option<T> 做模式匹配，同样必须穷尽
fn process_optional_value(value: Option<i32>) -> String {
    match value {
        Some(n) => format!("Got value: {}", n),
        None => "No value".to_string(),
        // 漏掉任何一种情况 = 编译错误
    }
}
```

这段代码分三段，说的是同一件事：编译器逼着你把所有情况都写全。

- 第一段：`handle_response` 把四个变体都写了。注释说，少了任何一个，编译器都报错，这是真的编译不过。
- 第二段：给枚举添上 `Forbidden`。注释说，所有用到这个枚举的地方都会编译不过，`handle_response()` 就是其中一处。编译器这是在逼着你：必须把所有情况都处理好。
- 第三段：对 `Option<i32>`（“可能有一个整数，也可能没有”）做匹配，同样必须穷尽。`Some(n)` 是“有，里面的数交给 `n`”；`None` 是“没有”。漏掉任何一个，都是编译错误。

两边一对比就清楚了。C# 漏了一种情况，得到的是“警告加照常编译”，问题留到运行时；Rust 漏了一种情况，得到的是编译错误，程序根本做不出来，你只能先把它补上。

> **📖 名词解释**
> - **`&'static str`**：一段固定不变的文字。`'static` 是一个标记，表示这段文字在程序运行的整个期间都在。

下面这张图把两条路线画在了一起。读图的方法：一个大框是一边，框里的小方框是一步一步发生的事，箭头是“接着会导致什么”。方框里的“错误”“正确”“警告”，是这张图给每一步下的判断。

```mermaid
graph TD
    subgraph "C# 模式匹配的局限"
        CS_SWITCH["switch 表达式"]
        CS_WARNING["⚠️ 只有编译器的警告"]
        CS_COMPILE["✅ 照样编译通过"]
        CS_RUNTIME["💥 运行时抛出异常"]
        CS_DEPLOY["❌ bug 带到了正式上线的版本里"]
        CS_SILENT["😰 枚举一改，就悄无声息地出错"]
        
        CS_SWITCH --> CS_WARNING
        CS_WARNING --> CS_COMPILE
        CS_COMPILE --> CS_RUNTIME
        CS_RUNTIME --> CS_DEPLOY
        CS_SWITCH --> CS_SILENT
    end
    
    subgraph "Rust 的穷尽匹配"
        RUST_MATCH["match 表达式"]
        RUST_ERROR["🛑 编译不通过"]
        RUST_FIX["✅ 必须处理所有情况"]
        RUST_SAFE["✅ 运行时零意外"]
        RUST_EVOLUTION["🔄 改了枚举，编译就报错"]
        RUST_REFACTOR["🛠️ 逼着你重构"]
        
        RUST_MATCH --> RUST_ERROR
        RUST_ERROR --> RUST_FIX
        RUST_FIX --> RUST_SAFE
        RUST_MATCH --> RUST_EVOLUTION
        RUST_EVOLUTION --> RUST_REFACTOR
    end
    
    style CS_RUNTIME fill:#ffcdd2,color:#000
    style CS_DEPLOY fill:#ffcdd2,color:#000
    style CS_SILENT fill:#ffcdd2,color:#000
    style RUST_SAFE fill:#c8e6c9,color:#000
    style RUST_REFACTOR fill:#c8e6c9,color:#000
```

把图翻译成大白话：

1. C# 这一侧有两条线。第一条：`switch` 表达式漏了情况，只得到编译器的警告，照样编译通过，运行时抛出异常，bug 就这样被带到了正式上线的版本里。第二条：枚举一改（添了新变体），已有的 `switch` 不会报错，只会悄无声息地漏掉新情况。
2. Rust 这一侧也有两条线。第一条：`match` 漏了情况，编译不通过，你只能补上所有情况，结果是运行时零意外。第二条：枚举一改，所有相关的 `match` 都编译报错，逼着你重构。

> **📖 名词解释**
> - **bug**：程序里的缺陷。程序能跑，但结果不对，或者跑到一半出错。
> - **正式上线的版本（production）**：软件做好以后，正式交给用户用的那一份。bug 走到这一步，就是真的有用户碰到它了。
> - **重构（refactoring）**：修改已有的代码，让它跟上新的情况，功能不变。图里的“逼着你重构”，是指枚举一改，编译器就把每一处要改的 `match` 报出来，你不得不把它们都改好。

***

## 空值安全：`Nullable<T>` 对比 `Option<T>` {#null-safety-nullablet-vs-optiont}

先打个比方。

> **💡 生活比喻**
> 你托人带一本笔记本回来，他递给你一个袋子。C# 的老办法里，袋子外面什么都不写：里面可能有本子，也可能是空的。你不打开看就伸手去拿，拿了个空，后面的事全做不成。
> C# 后来改进了：在袋子上贴一张“可能是空的”的小标签，提醒你先看一看。可它给的只是编译期的警告，你不理它，也没人拦你。
> Rust 的 `Option` 是另一种袋子：袋盖上必须印着“有东西”或者“空的”，二选一。编译器这位门卫规定：不先看清袋盖上印的是什么，就不许伸手拿。所以“伸手拿了个空”这种事，在程序还没跑的时候就被拦住了。
>
> 对应到程序里：袋子是一个可能“没有”的值；什么都没写，是 C# 的 null；“可能是空的”小标签，是 C# 的可空引用类型（比如 `string?`）；印着“有”或“空”的袋子，是 Rust 的 `Option<T>`；“伸手拿了个空”，就是空引用异常。

> **📖 名词解释**
> - **空引用（null reference）和空引用异常（`NullReferenceException`）**：空引用就是 null；程序顺着 null 去取东西时出的错，叫空引用异常。
> - **引用类型（reference type）**：`string` 和用 `class` 定义的类型（比如 `User`）都是引用类型。变量里存的只是一张小纸条，写着“东西放在哪儿”；纸条上也可能什么都没写，这就是 null。
> - **可空引用类型（nullable reference types）**：C# 8 起的写法：在引用类型后面加 `?`（比如 `string?`），意思是“这个值可能是 null”。
> - **`Nullable<T>` 和 `int?`**：`int?` 是 `Nullable<int>` 的简写：一个整数，可能有值，也可能没有。

### C# 处理 null 的演变

先看 C#。下面两段代码，是 C# 处理 null 的两个阶段。

```csharp
// C# —— 传统的 null 处理（容易出错）
public class User
{
    public string Name { get; set; }  // 可能是 null！
    public string Email { get; set; } // 可能是 null！
}

public string GetUserDisplayName(User user)
{
    if (user?.Name != null)  // 空条件运算符
    {
        return user.Name;
    }
    return "Unknown User";
}
```

第一段是传统写法，注释说它“容易出错”。`User` 类的 `Name` 和 `Email` 两项都是 `string`，而 `string` 是引用类型，所以都可能是 null（注释里那两个感叹号就是在提醒这件事）。`GetUserDisplayName`（“取用户的名字”）里那句 `if (user?.Name != null)` 用的是空条件运算符。`user?.Name` 的意思是：“`user` 是 null，就不往下取了，整个式子的结果就是 null；不是 null，才去取 `Name`。”所以这个 `if` 是在问：“`user` 不是 null，它的 `Name` 也不是 null 吗？”是，就返回名字；不是，就返回 `"Unknown User"`（未知用户）。

说它容易出错，是因为“可能是 null”这件事只写在注释里：每一步取值之前该不该检查、检查了没有，全靠你自己记着。

```csharp
// C# 8 起的可空引用类型
public class User
{
    public string Name { get; set; }    // 不可以是 null
    public string? Email { get; set; }  // 明确写了：可以为 null
}

// C# 里用在值类型上的 Nullable<T>
int? maybeNumber = GetNumber();
if (maybeNumber.HasValue)
{
    Console.WriteLine(maybeNumber.Value);
}
```

第二段是改进后的写法，一共有两处。第一处是 C# 8 起的可空引用类型：`Name` 的类型是不带 `?` 的 `string`，注释说它“不可以是 null”；`Email` 的类型是 `string?`，注释说它“明确写了可以为 null”。这样一来，“可能是 null”不再只写在注释里，而是写进了类型里。

第二处是 `Nullable<T>`：`int? maybeNumber = GetNumber();` 是调用 `GetNumber()` 取一个数，这个数可能有，也可能没有。`maybeNumber.HasValue` 是在问“有值吗？”；有值，才用 `maybeNumber.Value` 把值取出来，打印到屏幕上。

> **📖 名词解释**
> - **空条件运算符（null conditional operator）`?.`**：`a?.B` 的意思是：`a` 是 null，就不再往下取，整个式子的结果就是 null；`a` 不是 null，才去取 `B`。
> - **可空（nullable）和不可空（non-nullable）**：可空是“可能是 null”；不可空是“按规矩不该是 null”。
> - **`.HasValue` 和 `.Value`**：`Nullable<T>` 上的两样东西。`.HasValue` 回答“有值吗”，结果是 `true` 或 `false`；`.Value` 把值取出来。
> - **`Console.WriteLine`**：C# 里往屏幕上打印一行字的写法。

### Rust 的 `Option<T>` 体系

再看 Rust。Rust 里没有 null。一个值“可能有，也可能没有”，就用 `Option<T>` 这个盒子来装。

```rust
// Rust —— 用 Option<T> 明明白白地处理“可能没有”
#[derive(Debug)]
pub struct User {
    name: String,           // 永远不会是“没有”
    email: Option<String>,  // 明确写了：可以有，也可以没有
}

impl User {
    pub fn get_display_name(&self) -> &str {
        &self.name  // 用不着检查“没有” —— 保证有
    }
    
    pub fn get_email_or_default(&self) -> String {
        self.email
            .as_ref()
            .map(|e| e.clone())
            .unwrap_or_else(|| "no-email@example.com".to_string())
    }
}

// 模式匹配逼着你处理 None（没有）的情况
fn handle_optional_user(user: Option<User>) {
    match user {
        Some(u) => println!("User: {}", u.get_display_name()),
        None => println!("No user found"),
        // 不处理 None 的情况，编译器就报错！
    }
}
```

这段代码里有三样东西要看仔细：

- `User` 的两项数据。`name: String` 的类型里没有 `Option`，所以它一定有一段文字。`get_display_name`（“取显示名”）因此直接写 `&self.name`，把这个用户自己的名字借出去，注释说：用不着检查，保证有。`email: Option<String>` 则明明白白写了“可以有，也可以没有”。
- `get_email_or_default`（“取邮箱，没有就用默认的”）。它把三个小工具串成一条链：`.as_ref()` 把盒子借出来看一眼，里面的东西不被拿走；`.map(|e| e.clone())` 是“盒子里有邮箱，就复制一份”；`.unwrap_or_else(|| "no-email@example.com".to_string())` 是“盒子是空的，就改用这个默认邮箱”。`"no-email@example.com"` 是一个占位用的示例邮箱地址，字面意思是“没有邮箱”。
- `handle_optional_user(user: Option<User>)`：参数本身就是一个 `Option` 盒子，可能有用户，也可能没有。`match` 把 `Some(u)`（有用户）和 `None`（没有用户）两种情况都写了。注释说：不处理 `None`，编译器就报错。

> **📖 名词解释**
> - **`String` 和 `&str`**：`String` 是归程序自己所有的一段文字；`&str` 是借来看的一段文字（第 3 章讲过）。
> - **`&self`**：调用这个方法的那个用户自己。前面带 `&`，是只借来看看，不许改。
> - **`.as_ref()`**：把盒子原样借出来看一眼，得到的是“借来的盒子”，里面的东西没有被拿走。
> - **`.map(...)`**：盒子里有东西，就按你给的办法把它变成另一样东西再放回盒子；盒子是空的，就还是空的。
> - **`.unwrap_or_else(...)`**：盒子里有东西就取出来；是空的，就调用你给的那个小函数，用它算出来的值顶上。
> - **`.clone()`**：复制一份。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数。`|e| e.clone()` 读作“给它一个 `e`，它交回 `e` 的复制品”；两条竖线挨在一起写成 `||`，表示不需要输入。

下面这张图把两边的办法放在了一起：图里有两个大框，一个是 C#，一个是 Rust。

```mermaid
graph TD
    subgraph "C# 处理 null 的演变"
        CS_NULL["老写法：string name<br/>[错误] 可能是 null"]
        CS_NULLABLE["Nullable<T>：int? value<br/>[正确] 用在值类型上，写得很明确"]
        CS_NRT["可空引用类型<br/>string? name<br/>[警告] 只有编译期的警告"]
        
        CS_RUNTIME["运行时的 NullReferenceException（空引用异常）<br/>[错误] 照样可能崩溃"]
        CS_NULL --> CS_RUNTIME
        CS_NRT -.-> CS_RUNTIME
        
        CS_CHECKS["手动检查 null<br/>if (obj?.Property != null)"]
    end
    
    subgraph "Rust 的 Option<T> 体系"
        RUST_OPTION["Option<T><br/>Some(value) | None"]
        RUST_FORCE["编译器逼着你处理<br/>[正确] 没法无视 None"]
        RUST_MATCH["模式匹配<br/>match option { ... }"]
        RUST_METHODS["一整套现成的方法<br/>.map(), .unwrap_or(), .and_then()"]
        
        RUST_OPTION --> RUST_FORCE
        RUST_FORCE --> RUST_MATCH
        RUST_FORCE --> RUST_METHODS
        
        RUST_SAFE["编译期就保证的空值安全<br/>[正确] 没有空指针异常"]
        RUST_MATCH --> RUST_SAFE
        RUST_METHODS --> RUST_SAFE
    end
    
    style CS_RUNTIME fill:#ffcdd2,color:#000
    style RUST_SAFE fill:#c8e6c9,color:#000
    style CS_NRT fill:#fff3e0,color:#000
    style RUST_FORCE fill:#c8e6c9,color:#000
```

把图翻译成大白话：

1. C# 这个大框里列了三种办法。老写法 `string name`：可能是 null，标的是“错误”。`Nullable<T>`（写成 `int? value`）：用在值类型上，写得很明确，标的是“正确”。可空引用类型（写成 `string? name`）：只有编译期的警告，所以标的是“警告”。
2. 老写法（实线箭头）和可空引用类型（虚线箭头），都连到了同一个方框：运行时的 `NullReferenceException`，并且标着“照样可能崩溃”。也就是说，这两种办法都没法保证程序不因为这个错崩溃，可空引用类型只是多了一层提醒。旁边还有一个方框写着“手动检查 null”，例子是 `if (obj?.Property != null)`，意思是“`obj` 的 `Property` 不是 null”。
3. Rust 这个大框里：`Option<T>` 只有 `Some(value)` 和 `None` 两种情况。编译器逼着你处理，`None` 没法无视，标的是“正确”。处理的办法有两种：模式匹配（`match option { ... }`），还有一整套现成的方法（`.map()`、`.unwrap_or()`、`.and_then()`）。两条路都通向同一个结果：编译期就保证的空值安全，没有空指针异常，标的是“正确”。

***

分隔线下面这段代码讲的是另一件事：对结构体做模式匹配（第 6 章讲过）。`match` 不只能匹配枚举和 `Option`，也能直接看结构体里各个字段的值。

```rust
#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

fn describe_point(point: Point) -> String {
    match point {
        Point { x: 0, y: 0 } => "origin".to_string(),
        Point { x: 0, y } => format!("on y-axis at y={}", y),
        Point { x, y: 0 } => format!("on x-axis at x={}", x),
        Point { x, y } if x == y => format!("on diagonal at ({}, {})", x, y),
        Point { x, y } => format!("point at ({}, {})", x, y),
    }
}
```

`describe_point`（“描述一个点”）收下一个点 `Point`，它有 `x` 和 `y` 两个坐标，交回一句描述这个点的话。五条分支从上往下依次比对，对上哪条就走哪条：

- `Point { x: 0, y: 0 }`：两个坐标都是 0，这是原点，交回 `"origin"`（原点）。
- `Point { x: 0, y }`：`x` 是 0，`y` 是多少都行，它的值交给变量 `y`。这个点在 y 轴上，交回 `"on y-axis at y=…"`，意思是“在 y 轴上，y 是多少”。
- `Point { x, y: 0 }`：反过来，`y` 是 0，这个点在 x 轴上。交回 `"on x-axis at x=…"`，意思是“在 x 轴上，x 是多少”。
- `Point { x, y } if x == y`：两个坐标相等，这个点在对角线上。后面的 `if x == y` 是守卫，条件成立才走这条分支。
- `Point { x, y }`：其余所有的点。交回 `"point at (…, …)"`，意思是“点在（多少，多少）”。

因为是从上往下比对的，所以更具体的情况要写在前面：原点那一行必须排在“在 y 轴上”和“在 x 轴上”前面，否则原点会先被它们接走。最后一条分支对任何点都对得上，所以这个 `match` 是穷尽的。

> **📖 名词解释**
> - **结构体模式 `Point { x: 0, y: 0 }`**：把结构体拆开来匹配。`x: 0` 要求字段 `x` 正好是 0；只写一个名字 `y`，表示“`y` 是多少都行，把它的值交给变量 `y`”。
> - **守卫（match guard）**：分支后面再加的一个 `if` 条件，条件成立才走这条分支。第 6 章讲过。
> - **`format!`**：把文字和数字拼成一段新的文字。`{}` 是占位的地方，会依次换成后面给出的值。

### `Option` 和 `Result` 两种类型

这一节用一个“人员管理”的例子，把 C# 和 Rust 的写法并排放在一起：先看 C#，再看 Rust。

```csharp
// C# 的可空引用类型（C# 8 起）
public class PersonService
{
    private Dictionary<int, string> people = new();
    
    public string? FindPerson(int id)
    {
        return people.TryGetValue(id, out string? name) ? name : null;
    }
    
    public string GetPersonOrDefault(int id)
    {
        return FindPerson(id) ?? "Unknown";
    }
    
    // 靠抛出异常来处理错误
    public void SavePerson(int id, string name)
    {
        if (string.IsNullOrEmpty(name))
            throw new ArgumentException("Name cannot be empty");
        
        people[id] = name;
    }
}
```

C# 这段代码是一个 `PersonService`（“人员服务”）类。它用一张表存着人：编号是键，名字是值。类里有三个方法：

- `FindPerson`（“找人”）：按编号去找。`TryGetValue` 是“试着取出值”：找到了，就把名字放进变量 `name`，整个式子的结果就是 `name`；没找到，结果是 null。所以返回类型写的是 `string?`。
- `GetPersonOrDefault`（“取人名，没有就用默认的”）：`FindPerson(id) ?? "Unknown"` 里的 `??` 读作“左边不是 null 就用左边，是 null 就用右边”。所以找不到人时，交回的是 `"Unknown"`（未知）。
- `SavePerson`（“保存人”）：注释说这是“靠异常处理错误”。名字是 null 或者是空串时，它抛出 `ArgumentException`（参数异常），带着一句话 `"Name cannot be empty"`（名字不能为空）。名字合格，才把人存进表里。

> **📖 名词解释**
> - **`Dictionary<int, string>`**：C# 的字典（`Dictionary`），就像一本按编号查名字的花名册。尖括号里写着：键是整数（`int`），值是字符串（`string`）。`new()` 是造一本空的花名册。
> - **`out`**：`out string? name` 是让方法把找到的值顺手放进变量 `name` 里交回来。
> - **`??`（null 合并运算符）**：左边不是 null，结果就是左边；左边是 null，结果就是右边。
> - **`string.IsNullOrEmpty(name)`**：判断一段文字是不是 null，或者是不是空的。
> - **`ArgumentException`**：C# 的一种异常，意思是“传给方法的参数不合法”。`throw new ...` 就是“抛出一个异常”。

再看 Rust 的写法。同样的事情，Rust 用 `Option` 和 `Result` 来做：全程没有 null，也不靠异常。

```rust
use std::collections::HashMap;

// Rust 用 Option<T> 来代替 null
struct PersonService {
    people: HashMap<i32, String>,
}

impl PersonService {
    fn new() -> Self {
        PersonService {
            people: HashMap::new(),
        }
    }
    
    // 返回的是 Option<T> —— 没有 null！
    fn find_person(&self, id: i32) -> Option<&String> {
        self.people.get(&id)
    }
    
    // 对 Option 做模式匹配
    fn get_person_or_default(&self, id: i32) -> String {
        match self.find_person(id) {
            Some(name) => name.clone(),
            None => "Unknown".to_string(),
        }
    }
    
    // 用 Option 上的方法（更偏函数式的写法）
    fn get_person_or_default_functional(&self, id: i32) -> String {
        self.find_person(id)
            .map(|name| name.clone())
            .unwrap_or_else(|| "Unknown".to_string())
    }
    
    // 用 Result<T, E> 来处理错误
    fn save_person(&mut self, id: i32, name: String) -> Result<(), String> {
        if name.is_empty() {
            return Err("Name cannot be empty".to_string());
        }
        
        self.people.insert(id, name);
        Ok(())
    }
    
    // 把几步操作串成一条链
    fn get_person_length(&self, id: i32) -> Option<usize> {
        self.find_person(id).map(|name| name.len())
    }
}

fn main() {
    let mut service = PersonService::new();
    
    // 处理 Result
    match service.save_person(1, "Alice".to_string()) {
        Ok(()) => println!("Person saved successfully"),
        Err(error) => println!("Error: {}", error),
    }
    
    // 处理 Option
    match service.find_person(1) {
        Some(name) => println!("Found: {}", name),
        None => println!("Person not found"),
    }
    
    // 用函数式的写法处理 Option
    let name_length = service.get_person_length(1)
        .unwrap_or(0);
    println!("Name length: {}", name_length);
    
    // 问号运算符：用来提前返回
    fn try_operation(service: &mut PersonService) -> Result<String, String> {
        service.save_person(2, "Bob".to_string())?; // 出错了就提前返回
        let name = service.find_person(2).ok_or("Person not found")?; // 把 Option 转成 Result
        Ok(format!("Hello, {}", name))
    }
    
    match try_operation(&mut service) {
        Ok(message) => println!("{}", message),
        Err(error) => println!("Operation failed: {}", error),
    }
}
```

这段代码比较长，分几块来看。

**第一块：`PersonService` 的几个方法。**

- `people: HashMap<i32, String>`：`HashMap` 是 Rust 里的字典，相当于 C# 的 `Dictionary`。尖括号里写着：键是 `i32` 整数，值是 `String`。`new()` 造出一个表是空的 `PersonService`。
- `find_person`（“找人”）：`self.people.get(&id)` 是按编号查表。查到了，交回 `Some(...)`；没查到，交回 `None`。注释说：返回的是 `Option`，没有 null。返回类型 `Option<&String>` 里的 `&String` 是“借来的名字”，不是把名字拿出来。
- `get_person_or_default`：用 `match` 处理这个盒子。`Some(name)` 是找到了，把名字复制一份交回去；`None` 是没找到，交回 `"Unknown"`。
- `get_person_or_default_functional`：做的事和上一个一模一样，只是换成了链式写法：`.map(...)` 接 `.unwrap_or_else(...)`。注释说这是“更偏函数式的写法”。
- `save_person`（“保存人”）：它返回的是 `Result<(), String>`，意思是“要么成功，要么失败并带着一段说明文字”。名字是空的，就交回 `Err("Name cannot be empty")`，也就是“名字不能为空”；合格，就把人存进表里，交回 `Ok(())`。对照 C# 的 `SavePerson`：C# 是抛出异常，Rust 是把“办砸了”当成一个普通的值交回去。
- `get_person_length`（“取人名的长度”）：找到人，就把名字的长度（`name.len()`）装进盒子；没找到，盒子还是空的。所以返回类型是 `Option<usize>`。

**第二块：`main` 里依次做的四件事。**

1. 保存 1 号，名字是 `Alice`。用 `match` 处理返回的 `Result`：成功（`Ok(())`）就打印 `"Person saved successfully"`（人员保存成功）；失败（`Err(error)`）就打印 `"Error: ..."` 和错误信息。这一次名字合格，所以打印的是保存成功。
2. 找 1 号。`Some(name)` 就打印 `"Found: ..."`（找到了）；`None` 就打印 `"Person not found"`（没找到这个人）。这一次打印的是 `Found: Alice`。
3. 用函数式的写法取名字的长度：`get_person_length(1)` 给出装着长度的盒子，`.unwrap_or(0)` 是“盒子空了就用 0”。`Alice` 有 5 个英文字母，所以打印 `Name length: 5`。
4. `try_operation`（“试做一次操作”）是写在 `main` 里面的一个函数，用来说明 `?` 运算符。它做两步：先保存 2 号 `Bob`；再找 2 号，找到就把名字拼进一句话里。最后外面的 `match` 看结果：成功就打印那句话（这里是 `Hello, Bob`）；失败就打印 `"Operation failed: ..."`（操作失败）和原因。

**最要紧的是 `try_operation` 里的两个 `?`。**

- `service.save_person(2, "Bob".to_string())?;`：保存这一步，结果是 `Ok` 就接着往下走；结果是 `Err`，`?` 就让 `try_operation` 立刻结束，带着这个错误交回去。注释说这叫“提前返回”。
- `service.find_person(2).ok_or("Person not found")?;`：`find_person` 交回的是 `Option`，而函数要交回的是 `Result`，所以中间用 `.ok_or(...)` 换一下盒子：有名字就是 `Ok(名字)`；盒子是空的，就变成 `Err("Person not found")`，意思是“没找到这个人”。注释说这是“把 `Option` 转成 `Result`”。换好以后，后面的 `?` 照样办事：出错就提前返回。

> **📖 名词解释**
> - **`Result<(), String>`**：装着“成功或失败”的盒子。尖括号里两项：成功时带的值是 `()`，失败时带的错误是 `String`（一段说明文字）。
> - **`()`**：一种“什么结果都不带”的类型。`Ok(())` 的意思是“办成了，但没有东西要交给你”。
> - **`usize`**：一种整数类型，只能表示 0 和正数，常用来表示“长度”。
> - **`&mut self`**：把调用方法的这个服务借来改一改。`save_person` 要往表里添人，所以需要它。
> - **`.is_empty()`**：这段文字是不是空的。
> - **`.insert(id, name)`**：往字典里放一条：键是 `id`，值是 `name`。
> - **函数式（functional）的写法**：不一步一步写 `match`，而是把 `.map()`、`.unwrap_or()` 这样的工具一个接一个接起来，让数据顺着链往下走。
> - **`?` 运算符**：写在一步可能出错的调用后面。结果是 `Ok`，就取出里面的值接着往下走；结果是 `Err`，就让当前这个函数立刻结束，把错误交还给调用它的人。它也能用在 `Option` 上：函数返回的也是 `Option` 时，碰到 `None` 就立刻返回 `None`。
> - **`.ok_or(...)`**：把 `Option` 盒子换成 `Result` 盒子。有东西就是 `Ok(东西)`；空的就变成 `Err(...)`，里面是你给的原因。

### 自定义错误类型 {#custom-error-types}

前面的 `save_person` 拿一段文字当错误（`Result<(), String>`）。这一节再往前走一步：自己定义一个专门的错误类型。

```rust
// 定义自己的错误枚举
#[derive(Debug)]
enum PersonError {
    NotFound(i32),
    InvalidName(String),
    DatabaseError(String),
}

impl std::fmt::Display for PersonError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PersonError::NotFound(id) => write!(f, "Person with ID {} not found", id),
            PersonError::InvalidName(name) => write!(f, "Invalid name: '{}'", name),
            PersonError::DatabaseError(msg) => write!(f, "Database error: {}", msg),
        }
    }
}

impl std::error::Error for PersonError {}

// 加强版的 PersonService，用的是自定义的错误类型
impl PersonService {
    fn save_person_enhanced(&mut self, id: i32, name: String) -> Result<(), PersonError> {
        if name.is_empty() || name.len() > 50 {
            return Err(PersonError::InvalidName(name));
        }
        
        // 模拟一次可能失败的数据库操作
        if id < 0 {
            return Err(PersonError::DatabaseError("Negative IDs not allowed".to_string()));
        }
        
        self.people.insert(id, name);
        Ok(())
    }
    
    fn find_person_enhanced(&self, id: i32) -> Result<&String, PersonError> {
        self.people.get(&id).ok_or(PersonError::NotFound(id))
    }
}

fn demo_error_handling() {
    let mut service = PersonService::new();
    
    // 处理不同种类的错误
    match service.save_person_enhanced(-1, "Invalid".to_string()) {
        Ok(()) => println!("Success"),
        Err(PersonError::NotFound(id)) => println!("Not found: {}", id),
        Err(PersonError::InvalidName(name)) => println!("Invalid name: {}", name),
        Err(PersonError::DatabaseError(msg)) => println!("DB Error: {}", msg),
    }
}
```

这段代码分四部分来看。

**第一部分：定义错误枚举 `PersonError`**（“人员错误”）。它有三种情况，每一种都带着数据：`NotFound(i32)` 是“找不到这个人”，带着人的编号；`InvalidName(String)` 是“名字不合法”，带着那个名字；`DatabaseError(String)` 是“数据库出错”，带着一段说明。

**第二部分：告诉 Rust 这种错误该显示成什么文字。** `impl std::fmt::Display for PersonError { ... }` 是给 `PersonError` 实现 `Display` 这张能力清单（trait）。`Display` 清单上只有一件事：“把这个值变成一段给人看的文字”。`fmt` 方法里按三种变体分别写了要显示的话：`"Person with ID {} not found"`（编号是 {} 的人找不到）、`"Invalid name: '{}'"`（名字不合法）、`"Database error: {}"`（数据库出错）。

接着的 `impl std::error::Error for PersonError {}` 是在宣布：`PersonError` 是一种正规的“错误类型”。花括号里什么都没写，因为这张清单上没有必须动手做的事。

**第三部分：加强版的两个方法。** 注释说，这是“用了自定义错误类型的加强版 `PersonService`”。

- `save_person_enhanced`（“加强版的保存”）：返回类型换成了 `Result<(), PersonError>`。名字是空的，或者长度超过 50，就交回 `Err(PersonError::InvalidName(name))`。接着注释说，下面是模拟一次可能失败的数据库操作：编号是负数，就交回 `Err(PersonError::DatabaseError(...))`，带着的说明是 `"Negative IDs not allowed"`（编号不能是负数）。两项检查都过了，才把人存进表里，交回 `Ok(())`。
- `find_person_enhanced`（“加强版的找人”）：查到人，交回 `Ok(名字)`；没查到，`.ok_or(PersonError::NotFound(id))` 把空盒子变成 `Err(PersonError::NotFound(id))`，错误里带着要找的那个编号。

**第四部分：`demo_error_handling`**（“演示错误处理”）。注释说它是在“处理不同种类的错误”：`match` 里一支对应成功，另外三支分别对应 `PersonError` 的三种变体，而且每一支都把变体里带着的数据取了出来，交给 `id`、`name`、`msg` 这几个变量。

这一次调用的是 `save_person_enhanced(-1, "Invalid".to_string())`：名字 `"Invalid"` 不是空的，长度也没超过 50，过了第一关；可是编号 `-1` 是负数，于是交回 `Err(PersonError::DatabaseError(...))`。所以 `match` 走的是最后那条 `Err` 分支，打印 `"DB Error: ..."` 和原因。

> **📖 名词解释**
> - **trait 和 `impl`**：trait 是能力清单，规定“会做哪些事”；`impl ... for ...` 是给一个类型把清单上的事真正做出来。
> - **`Display`**：标准库的一张能力清单，上面只有一件事：“把这个值变成一段给人看的文字”。`println!("{}", x)` 打印 `x` 时，用的就是它。
> - **`write!(f, "...")` 和 `f`**：`f` 是“往哪里写”的出口，`write!` 把文字写到那里。它和 `format!` 很像，只是 `format!` 把拼好的文字交回来，`write!` 把文字写到指定的地方。
> - **`std::error::Error`**：标准库给所有“错误”定的能力清单。实现了它，这个类型就算一种正规的错误的类型。
> - **`#[derive(Debug)]`**：让编译器自动写出 `Debug` 这张清单的实现，这样这个值能用调试格式打印出来给人看。
> - **数据库（database）**：专门用来存放和查找大量数据的地方。注释里说“模拟”，是因为这里并没有真的连上数据库，只是拿“编号是负数”来代替“数据库操作失败了”。

---

## 练习

<details>
<summary><strong>🏋️ 练习：Option 组合器</strong>（点击展开）</summary>

请用 Rust 的 `Option` 组合器（combinator，就是 `Option` 盒子上现成的小工具）改写下面这段 C# 代码。它为了检查 null，一层套一层地往里缩。要求用到 `and_then`、`map`、`unwrap_or`：

```csharp
string GetCityName(User? user)
{
    if (user != null)
        if (user.Address != null)
            if (user.Address.City != null)
                return user.Address.City.ToUpper();
    return "UNKNOWN";
}
```

这段 C# 代码从“用户”一路取到“城市”：先取用户的地址 `Address`，再取地址上的城市 `City`。每往下取一层之前，都要先检查是不是 null。三层都检查过了，才把城市名转成大写（`ToUpper()`）交回去；任何一层是 null，都交回 `"UNKNOWN"`（未知）。

改写的时候，请用下面这两个 Rust 类型：

```rust
struct User { address: Option<Address> }
struct Address { city: Option<String> }
```

每个用户有一项 `address`，类型是 `Option<Address>`：可能有地址，也可能没有。每个地址有一项 `city`，类型是 `Option<String>`：可能有城市名，也可能没有。这和 C# 那边“`user.Address` 可能是 null、`user.Address.City` 可能是 null”是同一个意思，只不过“可能没有”这件事明明白白写在了类型里。

要求：写成一个**单个的表达式**，不许用 `if let`，也不许用 `match`。

> **📖 名词解释**
> - **组合器（combinator）**：`Option`（以及 `Result`）盒子上的一套小工具，比如 `map`、`and_then`、`unwrap_or`。它们像积木，能一个接一个地接起来用。
> - **`and_then`**：盒子里有东西，就按你给的办法再往下取一步。和 `map` 不一样的地方是：这一步取出来的东西本身也是一个盒子，`and_then` 直接用它，不会套成两层。盒子是空的，结果还是空的。
> - **`unwrap_or` 和 `unwrap_or_else`**：盒子里有东西就取出来；是空的，就用你给的备用值。前者直接给一个现成的值；后者给一个小函数，等到真的空了才去调用它。
> - **`if let`**：`match` 的简写，只写“有东西”这一个分支。

<details>
<summary>🔑 参考答案</summary>

```rust
struct User { address: Option<Address> }
struct Address { city: Option<String> }

fn get_city_name(user: Option<&User>) -> String {
    user.and_then(|u| u.address.as_ref())
        .and_then(|a| a.city.as_ref())
        .map(|c| c.to_uppercase())
        .unwrap_or_else(|| "UNKNOWN".to_string())
}

fn main() {
    let user = User {
        address: Some(Address { city: Some("seattle".to_string()) }),
    };
    assert_eq!(get_city_name(Some(&user)), "SEATTLE");
    assert_eq!(get_city_name(None), "UNKNOWN");

    let no_city = User { address: Some(Address { city: None }) };
    assert_eq!(get_city_name(Some(&no_city)), "UNKNOWN");
}
```

先打个比方。

> **💡 生活比喻**
> 你想知道一位朋友住在哪座城市，可你手里只有一个信封，里面可能装着他的住址卡，也可能是空的。于是你这样办：先看信封里有没有卡；有卡，再看卡上写没写城市；写了，才把城市名抄成大写。任何一步发现“没有”，你就不再往下折腾了，直接回答“不知道”。这就是“短路”：半路上碰到空的，后面的事全部不做。
>
> 对应到程序里：信封是 `Option<&User>`；每一步“打开看一看，有才往下取”是 `and_then`；抄成大写是 `map`；“不知道”是 `unwrap_or_else` 里那句 `"UNKNOWN"`。

答案里的 `get_city_name` 是一条四步的链，每一步交回的都还是一个 `Option` 盒子：

1. `user.and_then(|u| u.address.as_ref())`：盒子里有用户，就取出他的地址。`as_ref()` 是把地址借出来看。得到的可能是 `Some(地址)`，也可能是 `None`（这个用户没有地址）。要是盒子一开始就是空的（根本没有用户），这一步的结果直接就是 `None`，后面的小函数根本不会被调用。
2. `.and_then(|a| a.city.as_ref())`：有地址，就取出上面的城市。同样可能是 `Some(城市)`，也可能是 `None`。
3. `.map(|c| c.to_uppercase())`：有城市名，就把它变成大写，再放回盒子。
4. `.unwrap_or_else(|| "UNKNOWN".to_string())`：到这一步盒子里有东西，就取出来交回去；还是空的，就交回 `"UNKNOWN"`。

竖线里的字母是交给小函数的名字：`u` 是 user（用户），`a` 是 address（地址），`c` 是 city（城市）。

`main` 里用 `assert_eq!` 做了三次检查：

- 用户有地址，城市是 `"seattle"`，`get_city_name` 应该交回 `"SEATTLE"`。
- 根本没有用户（传进去的是 `None`），应该交回 `"UNKNOWN"`。
- 用户有地址，可是地址上没有城市，应该交回 `"UNKNOWN"`。

**关键洞察**：对 `Option` 来说，`and_then` 就是 Rust 版的 `?.` 运算符。每一步都交回 `Option`；这条链只要碰到 `None`，就到此为止，后面不再往下做（这叫短路）。这和 C# 的空条件运算符 `?.` 一模一样，只不过它是明明白白写出来的，而且是类型安全的。

> **📖 名词解释**
> - **短路（short-circuit）**：一连串步骤里，中途有一步发现“没有”，就立刻停下来，后面的步骤都不再做。
> - **`to_uppercase()`**：Rust 里把一段文字全变成大写的方法，相当于 C# 的 `ToUpper()`。
> - **`assert_eq!`**：断言两个值相等。相等，程序接着往下跑；不相等，程序就出错停下。
> - **类型安全（type-safe）**：类型上的规矩由编译器盯着，不合规矩的用法在编译期就被拦下来。比如想不检查就把一个 `Option<&User>` 当成普通的 `&User` 来用，编译器会报错。

</details>
</details>

***
