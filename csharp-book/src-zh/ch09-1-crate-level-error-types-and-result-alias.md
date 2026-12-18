## 整个 crate 通用的错误类型和 `Result` 别名 {#crate-level-error-types-and-result-aliases}

> **你将学到什么：** 正式项目里通行的一套写法——用 `thiserror` 给每个 crate 定义一个自己的错误枚举，再起一个 `Result<T>` 类型别名；还有什么时候选 `thiserror`（给库用），什么时候选 `anyhow`（给应用程序用）。
>
> **难度：** 🟡 中级

先打个比方。

> **💡 生活比喻**
> 把一个 crate 想成一家快递公司，公司里的每个函数是一位快递员。要是谁办砸了都自己随手写张字条，各用各的格式，收件的人每收到一张，都得重新琢磨“这写的是什么”。
> 于是公司印了一张统一的《送件出错单》，上面只有固定的几栏：仓库出错、路上出错、地址写错、查无此人。谁办砸了，都只填这一张单子。收件的人只要认得这一张单子，看一眼就知道可能出哪几种错。
>
> 对应到程序里：公司是 crate；快递员是 crate 里的函数；《送件出错单》是这个 crate 的错误枚举（下面叫 `AppError`）；快递员交回来的盒子，要么装着办好的东西，要么装着一张出错单，这个盒子就是 `Result`（第 9 章讲过：装着一次操作的成功或失败）。“装着结果或者本公司出错单的盒子”这句话太长，大家平时只说“标准盒”，这个简称就是类型别名。

正式项目里的 Rust 有一条很要紧的写法：给每个 crate 定义一个自己的错误枚举，再配一个 `Result` 类型别名，好把样板代码去掉。

> **📖 名词解释**
> - **正式项目（production）**：真正做出来、交给用户用的软件项目，不是练习或试验品。
> - **样板代码（boilerplate）**：为了达到目的，不得不一遍遍照抄的、固定格式的代码，本身没什么花样。
> - **错误枚举（error enum）**：用枚举（“多选一”的盒子）把“可能出哪几种错”一种一种列出来，每种错是一个变体。第 6 章讲过怎样自定义错误类型；这一节往前走一步，让整个 crate 共用一个。
> - **类型别名（type alias）**：给一个已有的类型再起个短名字，像起外号。以后写短名字，就等于写原来那个类型。
> - **`thiserror`**：一个 crate（别人写好、你可以拿来用的库）。你只管写出错误枚举，剩下那些固定格式的代码，它替你自动生成。
> - **`#[derive(Error, Debug)]`**：写在枚举前面的一行“吩咐”。`#[derive(...)]` 的意思是“照着这个枚举，自动生成括号里那几张能力清单（trait）的实现”。这里要生成两张：`Debug`（把值变成调试时给人看的文字）和 `Error`（一个正规的“错误类型”该会做的事）。这个 `Error` 来自 `thiserror`，所以代码第一行先写 `use thiserror::Error;`，把它拿进来。
> - **`#[error("……")]`**：写在每个变体前面，引号里的文字规定了这种错误显示给人看时是什么样子。引号里的 `{0}` 是占位的地方，会换成变体里带着的内容；`{message}`、`{entity}`、`{id}` 同理，会换成同名字段里存的内容。
> - **`#[from]`**：写在变体里带着的那种错误前面，意思是“请自动写一个转换器，把那种错误换成我这个变体”。有了它，`?` 运算符碰上那种错误，就能自动换成我们自己的错误类型。

### 这套写法
```rust
// src/error.rs
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Validation error: {message}")]
    Validation { message: String },

    #[error("Not found: {entity} with id {id}")]
    NotFound { entity: String, id: String },
}

/// 整个 crate 通用的 Result 别名 —— 每个函数都返回它
pub type Result<T> = std::result::Result<T, AppError>;
```

第一行注释里的 `src/error.rs` 是文件路径：这段代码就放在这个文件里。它做了两件事。

**第一件事：定义 `AppError`（“应用错误”）。** 它有五个变体，每个变体前面都有一行 `#[error("……")]`，规定这种错误显示给人看时是什么样子：

- `Database(#[from] sqlx::Error)`：数据库出了错，显示成 `"Database error: {0}"`（数据库出错，后面跟着原来那个错误的说明）。
- `Http(#[from] reqwest::Error)`：HTTP 这一步出了错，显示成 `"HTTP error: {0}"`。
- `Serialization(#[from] serde_json::Error)`：序列化出了错，显示成 `"Serialization error: {0}"`。
- `Validation { message: String }`：交来的数据没通过校验。它带着一项数据 `message`（一段说明文字），显示成 `"Validation error: {message}"`（校验没通过，后面是那句说明）。
- `NotFound { entity: String, id: String }`：找不到要的东西。它带着两项数据：`entity`（哪一类东西）和 `id`（编号），显示成 `"Not found: {entity} with id {id}"`（找不到：编号是多少的什么东西）。

前三个变体里都写着 `#[from]`，意思是：`sqlx::Error`、`reqwest::Error`、`serde_json::Error` 这三种别的库报出来的错误，都能自动换成我们这个变体。

**第二件事：起别名。** `pub type Result<T> = std::result::Result<T, AppError>;` 给 `Result<T, AppError>` 起了个短名字，叫 `Result<T>`。前面的 `pub` 表示公开，别的模块也能用。`std::result::Result` 是标准库里 `Result` 的全名，这里写全名，是为了和自己起的同名别名区分开。从今以后，在这个 crate 里写 `Result<User>`，意思就是 `Result<User, AppError>`：要么成功、带着一个 `User`，要么失败、带着一个 `AppError`。

> **📖 名词解释**
> - **`sqlx`、`reqwest`、`serde_json`**：代码里用到的三个 crate（库）。`sqlx` 用来连数据库；`reqwest` 用来发 HTTP 请求；`serde_json` 用来把数据打包成 JSON 文字，或者把 JSON 文字拆包还原。
> - **数据库（database）、HTTP、序列化（serialization）**：数据库是专门存放和查找大量数据的地方；HTTP 是程序之间在网络上请求和回传数据的一套规矩；序列化是把数据打包成文字或字节，方便保存和运输（反过来拆包还原，叫反序列化）。JSON 是一种很常用的文字格式。
> - **校验（validation）**：检查交来的数据合不合规矩，比如名字是不是空的。
> - **`Display` 和 `Error` 的实现**：`Display` 是一张能力清单（trait），上面只有一件事：“把这个值变成一段给人看的文字”。`Error`（全名 `std::error::Error`）是标准库给所有“错误”定的能力清单，实现了它，这个类型才算一种正规的错误的类型。这两份照规矩都得写，格式又是固定的，所以交给 `thiserror` 自动生成。

### 在整个 crate 里使用
```rust
use crate::error::{AppError, Result};

// 这里假定已经有一个数据库连接池可用，例如：
// async fn get_user(pool: &PgPool, id: Uuid) -> Result<User>
// 下面演示这个写法时，把连接池简写成 `pool`。
pub async fn get_user(id: Uuid) -> Result<User> {
    let user = sqlx::query_as!(User, "SELECT * FROM users WHERE id = $1", id)
        .fetch_optional(&pool)
        .await?;  // sqlx::Error → AppError::Database，靠的是 #[from]

    user.ok_or_else(|| AppError::NotFound {
        entity: "User".into(),
        id: id.to_string(),
    })
}

pub async fn create_user(req: CreateUserRequest) -> Result<User> {
    if req.name.trim().is_empty() {
        return Err(AppError::Validation {
            message: "Name cannot be empty".into(),
        });
    }
    // ...
}
```

开头一行 `use crate::error::{AppError, Result};`，是从本 crate 的 `error` 模块里把这两样东西拿进来用。有了它，下面每个函数的签名里只写 `Result<User>` 就够了，不用再写 `Result<User, AppError>`。

- `get_user(id: Uuid) -> Result<User>`（按编号取用户）：它向数据库要一个用户。`"SELECT * FROM users WHERE id = $1"` 是对数据库说的话，意思是“从 `users` 这张表里，找出 `id` 等于这个编号的那一行”。`.fetch_optional(&pool)` 去取结果，可能取到，也可能没有；`.await?` 等结果，出了错就交给 `?` 处理。
- `user.ok_or_else(|| AppError::NotFound { ... })`：取到的 `user` 是一个“可能有、也可能没有”的盒子（`Option`，第 6 章讲过）。`.ok_or_else(...)` 的意思是“有，就变成 `Ok`；没有，就照你给的办法造一个错误”。所以没取到用户时，交回的是 `AppError::NotFound`，里面写着：`entity` 是 `"User"`，`id` 是这个编号转成的文字。
- `create_user(req: CreateUserRequest) -> Result<User>`（创建用户）：`req.name.trim().is_empty()` 是在问“名字去掉首尾的空白以后，是不是空的”。是空的，就明明白白地写 `return Err(...)`，亲手造一个 `AppError::Validation` 交回去，里面的说明是 `"Name cannot be empty"`（名字不能为空）。末尾的 `// ...` 表示后面还有代码，这里省略了。

> **📖 名词解释**
> - **`async fn` 和 `.await`**：`async fn` 是异步函数：发起一件要等的事（比如问数据库）之后，不站在原地干等；`.await` 的意思是“在这里等它的结果”。第 13 章细讲。
> - **`Uuid`**：一种几乎不会重复的编号，常用来给每条数据当身份号。
> - **连接池（pool）**：一批事先和数据库建好的连接，放在那里备用。用的时候拿一条，用完还回去，省得每次都重新连。代码开头的注释说：这里假定已经有一个连接池可用；完整的写法要把它当参数传进来，这里演示时把它简写成 `pool`。

### 和 C# 对比
```csharp
// C# 里差不多的写法
public class AppException : Exception
{
    public string ErrorCode { get; }
    public AppException(string code, string message) : base(message)
    {
        ErrorCode = code;
    }
}

// 可是在 C# 里，调用者不知道该防备哪些异常！
// 在 Rust 里，错误类型就写在函数签名里。
```

C# 里差不多的写法，是自己定义一个异常类 `AppException`（“应用异常”）。它继承自 `Exception`，比普通的异常多带一样东西：`ErrorCode`（错误码）。造这个异常时要交出两样：错误码和一句话。那句话交给基类去存（`base(message)`），错误码存进 `ErrorCode`。

注释接着提醒了两件事。第一，在 C# 里，调用者不知道该防备哪些异常，因为方法的开头不会写“我可能抛出什么”。第二，在 Rust 里，错误类型就写在函数签名里：上面 `get_user` 的返回类型是 `Result<User>`，一看就知道它失败时交回的是 `AppError`。

### 为什么要这样做
- **`thiserror`** 自动生成 `Display` 和 `Error` 的实现
- **`#[from]`** 让 `?` 运算符能自动转换来自库的错误
- 有了 `Result<T>` 别名，每个函数签名都干干净净：`fn foo() -> Result<Bar>`
- **和 C# 的异常不一样**，调用者在类型里就能看到所有可能出现的错误变体

### `thiserror` 对比 `anyhow`：什么时候用哪个

先打个比方。

> **💡 生活比喻**
> 一家饭店，对着两种人。一是它的供货商。供货商发不出货时，单子上得分门别类写清楚：是缺货，是质量不合格，还是路上耽搁了。因为饭店要按不同的情况拿主意：缺货就换一道菜，耽搁了就再等一等。
> 二是来吃饭的客人。客人不关心这些内部分类，出了问题，服务员只要把来龙去脉讲明白：“您点的鱼今天没有，因为供货商那边断货了。”
>
> 对应到程序里：供货商是**库**（library），向它拿货的饭店是用这个库的代码，所以库的错误要分门别类，这是 `thiserror` 管的事；饭店是**应用程序**（application），它面对的是最终的用户，错误只要带上来讲明白的说明，这是 `anyhow` 管的事。

Rust 的错误处理，有两个 crate 占了主导地位。该选哪一个，是你要做的第一个决定：

| | `thiserror` | `anyhow` |
|---|---|---|
| **用途** | 给**库**定义结构化的错误类型 | 给**应用程序**用的、省事的错误处理 |
| **得到的东西** | 你自己掌控的自定义枚举 | 一个不透明的 `anyhow::Error` 包装 |
| **调用者看到的** | 类型里列着全部错误变体 | 只有 `anyhow::Error`，不透明 |
| **最适合** | 库 crate、API，以及任何有使用者的代码 | 可执行程序、脚本、原型、命令行工具 |
| **向下转型** | 直接对变体做 `match` | `error.downcast_ref::<MyError>()` |

```rust
// thiserror —— 给库用（调用者需要按错误变体做 match）
use thiserror::Error;

#[derive(Error, Debug)]
pub enum StorageError {
    #[error("File not found: {path}")]
    NotFound { path: String },

    #[error("Permission denied: {0}")]
    PermissionDenied(String),

    #[error(transparent)]
    Io(#[from] std::io::Error),
}

pub fn read_config(path: &str) -> Result<String, StorageError> {
    std::fs::read_to_string(path).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => StorageError::NotFound { path: path.into() },
        std::io::ErrorKind::PermissionDenied => StorageError::PermissionDenied(path.into()),
        _ => StorageError::Io(e),
    })
}
```

```rust
// anyhow —— 给应用程序用（只把错误往上传，不定义类型）
use anyhow::{Context, Result};

fn main() -> Result<()> {
    let config = std::fs::read_to_string("config.toml")
        .context("Failed to read config file")?;

    let port: u16 = config.parse()
        .context("Failed to parse port number")?;

    println!("Listening on port {port}");
    Ok(())
}
// anyhow::Result<T> = Result<T, anyhow::Error>
// .context() 给任何错误补上一段人看得懂的说明
```

```csharp
// C# 里的对比：
// thiserror ≈ 定义带特定属性的自定义异常类
// anyhow ≈ 接住 Exception，再用一段说明把它包起来：
//   throw new InvalidOperationException("Failed to read config", ex);
```

`thiserror` 这段代码定义了 `StorageError`（“存储错误”），三个变体分别是：`NotFound { path: String }`（找不到文件，显示成 `"File not found: {path}"`）、`PermissionDenied(String)`（没有权限，显示成 `"Permission denied: {0}"`）和 `Io(#[from] std::io::Error)`。第三个变体前面的 `#[error(transparent)]` 意思是“原样转述”：显示它的时候，直接把它里面那个读写文件的错误原来说的话搬出来，不另加别的字。

`read_config(path: &str) -> Result<String, StorageError>` 读一个文件。`.map_err(|e| match e.kind() { ... })` 的意思是“读错了，就按错误的种类换一种错再交回去”。`e.kind()` 给出错误的种类（`std::io::ErrorKind`）：文件不存在，换成 `StorageError::NotFound`；没有权限，换成 `StorageError::PermissionDenied`；别的情况（`_`）装进 `StorageError::Io` 原样带着。这就是表里说的“直接对变体做 `match`”：调用的人拿到 `StorageError`，想对哪种情况做特殊处理，就写哪条分支。

`anyhow` 这段代码里，连 `main` 自己都返回 `Result<()>`。这个 `Result` 是从 `anyhow` 拿来的（`use anyhow::{Context, Result};`）。`main` 里两步都可能出错，每一步后面都接着 `.context("……")?`：读配置文件失败，错误上就添一句 `"Failed to read config file"`（读配置文件失败）；把文字解析成端口号失败，就添一句 `"Failed to parse port number"`（解析端口号失败）。两步都成功，就打印 `"Listening on port {port}"`（正在某个端口上监听），然后交回 `Ok(())`。写成返回 `Result` 的 `main`，万一交回的是 `Err`，程序会把这条错误打印出来，再以出错的状态结束。

C# 那段全是注释，最后一行是一句 C# 代码，意思是：抛出一个 `InvalidOperationException`（“操作无效”异常），带着说明 `"Failed to read config"`（读配置失败），并把原来那个异常 `ex` 一起带上。

> **📖 名词解释**
> - **库（library）**：写给别的代码用的那一包代码。别的代码来调用它，它自己不直接面向用户。调用它的人要按不同的错误拿不同的主意，所以它的错误得分门别类写清楚。
> - **应用程序（application）**：最终做出来、直接运行的那个程序，也叫可执行程序（binary）。它的错误最后是给人看的一句说明，用不着分得那么细。
> - **API**：一个库亮在外头、给外人用的那一部分，也就是别人能调用的函数、类型等。“公开 API”就是对外开放的那一部分。
> - **`anyhow`**：另一个 crate。它只有一种错误类型 `anyhow::Error`，什么错误都能装进去，你不用自己定义错误枚举。
> - **不透明（opaque）和包装（wrapper）**：包装是在原来的东西外面再套一层；不透明是只看外面，看不见里面装的是哪一种错误。`anyhow::Error` 就是一个不透明的包装。
> - **`.context("……")`**：`anyhow` 提供的小工具，接在一步可能出错的操作后面。出了错，它就把你给的那句话添到错误上，再接着往上传。
> - **向下转型（downcasting）**：把一个笼统的错误再变回它原本那种具体的错误，好看清里面的内容。`error.downcast_ref::<MyError>()` 是在问：“这个错误其实是一个 `MyError` 吗？是，就把它当 `MyError` 借给我看。”
> - **原型（prototype）**：为了快点试想法而写的、还没打算做正式的小程序。

**基本准则**：如果你的代码是一个**库**（别的代码会来调用它），就用 `thiserror`。如果你的代码是一个**应用程序**（最终做出来的那个可执行程序），就用 `anyhow`。很多项目两个都用：库 crate 的公开 API 用 `thiserror`，带 `main()` 的可执行程序里用 `anyhow`。

### 从错误中恢复的写法 {#error-recovery-patterns}

先打个比方。

> **💡 生活比喻**
> 饭店里，服务员发现客人点的菜卖完了。能做主的，他就自己圆场：换上一道差不多的菜，或者过一会儿再去厨房问一次。做不了主的，就报告经理，由经理拿主意。报告的时候还得说清楚：“几号桌，点的什么菜。”这样一路追下去，就知道事情卡在哪一环。
>
> 对应到程序里：换一道菜、过一会儿再问，是备用值和重试，叫**恢复**（recover）；报告经理，是把错误往上传；说清“几号桌、点的什么菜”，是 `.context()` 补上的说明。

C# 开发者习惯了用 `try/catch` 块从特定的异常中恢复过来。Rust 做同一件事，用的是 `Result` 上的组合器（combinator，第 6 章讲过：`Result` 盒子上现成的小工具）：

```rust
use std::fs;

// 写法 1：用一个备用值来恢复
let config = fs::read_to_string("config.toml")
    .unwrap_or_else(|_| String::from("port = 8080"));  // 文件不存在时用的默认值

// 写法 2：从特定的错误中恢复，其余的往上传
fn read_or_create(path: &str) -> Result<String, std::io::Error> {
    match fs::read_to_string(path) {
        Ok(content) => Ok(content),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let default = String::from("# new file");
            fs::write(path, &default)?;
            Ok(default)
        }
        Err(e) => Err(e),  // 权限错误等，照样往上传
    }
}

// 写法 3：往上传之前，先补上说明
use anyhow::Context;

fn load_config() -> anyhow::Result<Config> {
    let text = fs::read_to_string("config.toml")
        .context("Failed to read config.toml")?;
    let config: Config = toml::from_str(&text)
        .context("Failed to parse config.toml")?;
    Ok(config)
}

// 写法 4：把错误换成你自己业务领域的类型
fn parse_port(s: &str) -> Result<u16, AppError> {
    s.parse::<u16>()
        .map_err(|_| AppError::Validation {
            message: format!("Invalid port: {s}"),
        })
}
```

四种写法，一个一个看。

1. **用备用值恢复。** `fs::read_to_string("config.toml")` 去读配置文件，交回一个 `Result`。后面的 `.unwrap_or_else(|_| String::from("port = 8080"))` 的意思是“读到了就用读到的内容；读错了，就用这个备用值顶上”。`|_|` 里的下划线表示“错的是什么，我不关心”。于是文件不存在时，程序照样往下走，手里拿着一份默认的配置 `"port = 8080"`。
2. **只从特定的错误中恢复，其余的往上传。** `match` 里第二条分支带着一个条件（`Err(e) if e.kind() == std::io::ErrorKind::NotFound`，第 6 章讲过，这叫守卫）：只有“文件不存在”才走这条。走这条时，先准备一段默认内容 `"# new file"`，用 `fs::write(path, &default)?` 把它写进文件（写的时候又出了错，`?` 就把错误交回去），然后交回 `Ok(default)`。最后一条分支 `Err(e) => Err(e)` 接住所有别的错误，原样交回去。
3. **往上传之前，先补上说明。** `load_config()` 交回的是 `anyhow::Result<Config>`。读文件、把文字拆包成 `Config`，两步都可能出错，每一步后面都接着 `.context("……")?`。这样交回去的错误上，就带着“是在哪一步、干什么的时候出的错”。
4. **把错误换成你自己领域里的类型。** `parse_port` 把一段文字解析成 `u16` 端口号（`s.parse::<u16>()`）。`.map_err(...)` 只管“错了怎么办”：把原来的错误换成 `AppError::Validation`，说明是 `"Invalid port: {s}"`（端口号不合法，后面是你给的那段文字）。

```csharp
// C# 里对应的写法：
try { config = File.ReadAllText("config.toml"); }
catch (FileNotFoundException) { config = "port = 8080"; }  // 写法 1

try { /* ... */ }
catch (FileNotFoundException) { /* 创建文件 */ }        // 写法 2
catch { throw; }                                            // 其他的异常，照样往外抛
```

C# 那段是对照：`try { ... }` 里放的是可能出错的那一步；`catch (FileNotFoundException)` 只接住“文件找不到”这一种异常；最后的 `catch { throw; }` 接住其余所有异常，原样再抛出去。

**什么时候该恢复，什么时候该往上传：**
- 错误有一个说得通的备用值（默认值），或者有重试的办法时，就**恢复**
- 该由*调用者*决定怎么办时，就用 `?` **往上传**
- 在模块和模块的交界处**补上说明**（`.context()`），串成一条错误线索

> **📖 名词解释**
> - **备用值（fallback）**：正主拿不到时，拿来顶上的另一个值。
> - **重试（retry）**：这一回没成，过一会儿再试一次。
> - **往上传（传递错误，propagate）**：出了错不在这里处理，而是把错误交回给上一级，由上一级决定怎么办。`?` 运算符做的就是这件事（第 9 章讲过）。
> - **模块边界（module boundary）**：一个模块把活交给另一个模块的地方。第 8 章讲过，模块是装代码的一格一格“抽屉”。
> - **错误线索（error trail）**：错误一路传上来时留下的一串说明，记着它经过了哪里、每一步在做什么。像一串脚印，顺着找就知道错在哪一环。
> - **`.map_err(...)`**：只管“错了怎么办”。盒子是 `Err`，就把里面的错误换成你给的那种；盒子是 `Ok`，原样不动。
> - **`toml` 和 TOML**：TOML 是配置文件常用的一种文字格式，`toml` 是读写它的 crate。`toml::from_str(&text)` 把 TOML 格式的文字拆包成一个 `Config`。
> - **领域（domain）**：你的程序真正管的那一摊事。“领域类型”是专门为这摊事定义的类型，比如这里的 `AppError`；“业务逻辑（domain logic）”是这摊事自己的规矩，比如“密码至少 8 个字符”。

---

## 练习

<details>
<summary><strong>🏋️ 练习：设计一个 crate 的错误类型</strong>（点击展开）</summary>

你要做一个用户注册服务。请用 `thiserror` 设计它的错误类型：

1. 定义 `RegistrationError`，带上这几个变体：`DuplicateEmail(String)`、`WeakPassword(String)`、`DatabaseError(#[from] sqlx::Error)`、`RateLimited { retry_after_secs: u64 }`
2. 起一个别名：`type Result<T> = std::result::Result<T, RegistrationError>;`
3. 写一个 `register_user(email: &str, password: &str) -> Result<()>`，既演示用 `?` 传递错误，也演示明明白白地构造错误

> **📖 名词解释**
> - **限流（rate limiting）**：同一个用户的请求来得太频繁时，请他过一会儿再试。`RateLimited { retry_after_secs: u64 }` 说的就是这种情况：`retry_after_secs` 是“过多少秒再来”，`u64` 是一种只能表示 0 和正数的整数类型。

<details>
<summary>🔑 参考答案</summary>

```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum RegistrationError {
    #[error("Email already registered: {0}")]
    DuplicateEmail(String),

    #[error("Password too weak: {0}")]
    WeakPassword(String),

    #[error("Database error")]
    Database(#[from] sqlx::Error),

    #[error("Rate limited — retry after {retry_after_secs}s")]
    RateLimited { retry_after_secs: u64 },
}

pub type Result<T> = std::result::Result<T, RegistrationError>;

pub fn register_user(email: &str, password: &str) -> Result<()> {
    if password.len() < 8 {
        return Err(RegistrationError::WeakPassword(
            "must be at least 8 characters".into(),
        ));
    }

    // 这里的 ? 会把 sqlx::Error 自动转换成 RegistrationError::Database
    // db.check_email_unique(email).await?;

    // 这一处是按业务逻辑亲手构造错误
    if email.contains("+spam") {
        return Err(RegistrationError::DuplicateEmail(email.to_string()));
    }

    Ok(())
}
```

答案里的英文句子是什么意思：`"Email already registered: {0}"` 是“这个邮箱已经注册过”，`{0}` 就是传进来的那个邮箱；`"Password too weak: {0}"` 是“密码太弱”；`"Database error"` 是“数据库出错”；`"Rate limited — retry after {retry_after_secs}s"` 是“被限流了，过多少秒再来”；`"must be at least 8 characters"` 是“至少要有 8 个字符”。

`register_user` 的检查顺序是这样的：密码少于 8 个字符，交回 `RegistrationError::WeakPassword`；邮箱里含有 `"+spam"`，交回 `RegistrationError::DuplicateEmail`；两项都通过，交回 `Ok(())`。中间被注释掉的那一行只是示意，并没有真的执行。（题目里数据库那个变体写的是 `DatabaseError`，答案里叫 `Database`，是同一个变体。）

**关键写法**：来自库的错误，靠 `#[from]` 让 `?` 自动转换；业务逻辑上的错误，就明明白白地写 `Err(...)` 构造出来。有了 `Result` 别名，每个函数签名都保持干净。

</details>
</details>

***
