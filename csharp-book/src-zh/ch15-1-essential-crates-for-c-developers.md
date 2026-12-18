## C# 开发者必备的 crate {#essential-crates-for-c-developers}

> **你将学到什么：** 常用的 .NET 库，在 Rust 里各换成哪个 crate——`serde`（对应 JSON.NET）、`reqwest`（对应 `HttpClient`）、`tokio`（对应 `Task`/`async`）、`sqlx`（对应 Entity Framework）；再深入讲 serde 的属性体系，并和 `System.Text.Json` 对比。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **crate（包）**：别人把常用功能写好、打成一个包。你只要说一声“我要用它”，就能拿来用，不用自己从头写（第 8 章讲过）。
> - **库**（library）：一批写好的现成功能，给你的程序拿来用。C# 程序背后有一整套 .NET，里面带着大量现成的库。
> - **JSON**：一种通用的、用文字写数据的格式，人和程序都容易读，比如 `{"name": "Alice", "age": 30}`。
> - **序列化和反序列化**（serialize / deserialize）：把东西打包成文字或字节，方便保存和运输，叫序列化；拆包还原，叫反序列化。
> - **属性**（attribute）：贴在某段代码上的小标签，用来下指令。C# 的写在方括号里，像 `[JsonPropertyName("...")]`；Rust 的写成 `#[serde(...)]` 这样。
> - **JSON.NET**：`Newtonsoft.Json` 这个 C# 库的通称。

### 核心功能对照：.NET 常用库换成哪个 crate

先打个比方。

> **💡 生活比喻**
> 你搬到了一座新城市，常去的超市换成了另一家（Rust 的包仓库 crates.io）。想买的东西其实都有，只是名字全变了：你惯用的那管牙膏，在这边货架上叫另一个牌子。所以要先列一张对照单：“老家常用的东西，在这里叫什么”。
>
> 对应到程序里：老家常用的东西是 .NET 的库；这边货架上的是 crate；对照单就是 `Cargo.toml` 里的依赖清单，管家 Cargo 会照着它去采购（第 8 章讲过）。

下面这个代码块里写的其实是 `Cargo.toml` 文件的内容，用的是 TOML 格式，也就是 `Cargo.toml` 用的配置格式。代码块里的注释是英文，这里用中文说一遍：

```rust
// Cargo.toml dependencies for C# developers
[dependencies]
# Serialization (like Newtonsoft.Json or System.Text.Json)
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"

# HTTP client (like HttpClient)
reqwest = { version = "0.11", features = ["json"] }

# Async runtime (like Task.Run, async/await)
tokio = { version = "1.0", features = ["full"] }

# Error handling (like custom exceptions)
thiserror = "1.0"
anyhow = "1.0"

# Logging (like ILogger, Serilog)
log = "0.4"
env_logger = "0.10"

# Date/time (like DateTime)
chrono = { version = "0.4", features = ["serde"] }

# UUID (like System.Guid)
uuid = { version = "1.0", features = ["v4", "serde"] }

# Collections (like List<T>, Dictionary<K,V>)
# Built into std, but for advanced collections:
indexmap = "2.0"  # Ordered HashMap

# Configuration (like IConfiguration)
config = "0.13"

# Database (like Entity Framework)
sqlx = { version = "0.7", features = ["runtime-tokio-rustls", "postgres", "uuid", "chrono"] }

# Testing (like xUnit, NUnit)
# Built into std, but for more features:
rstest = "0.18"  # Parameterized tests

# Mocking (like Moq)
mockall = "0.11"

# Parallel processing (like Parallel.ForEach)
rayon = "1.7"
```

- 第 1 行注释的意思是：写给 C# 开发者的 `Cargo.toml` 依赖清单。`[dependencies]` 是“依赖”这一栏，它下面每一行是一个依赖：等号左边是 crate 的名字，右边是要哪个版本。
- 注释“序列化（就像 `Newtonsoft.Json` 或 `System.Text.Json`）”下面有两行。`serde = { version = "1.0", features = ["derive"] }`：`serde` 是做序列化和反序列化的库（第 8 章讲过），版本要 `1.0` 系列；`features = ["derive"]` 是打开它的 `derive` 特性，后面“深入 serde”那一部分全靠它。`serde_json = "1.0"` 是 `serde` 专门处理 JSON 的搭档。
- 注释“HTTP 客户端（就像 `HttpClient`）”：`reqwest = { version = "0.11", features = ["json"] }`。HTTP 客户端就是程序里负责向网站发请求、取回回答的那部分（第 8 章讲过）；打开 `json` 特性，它就能直接把回答变成 JSON 数据。
- 注释“异步运行时（就像 `Task.Run`、async/await）”：`tokio = { version = "1.0", features = ["full"] }`。tokio 是 Rust 里常用的异步运行时，也就是负责催单的服务台，不停地推动异步任务往前走（第 8 章讲过）；`"full"` 的意思是把它的特性全部打开。
- 注释“错误处理（就像自定义异常）”：`thiserror = "1.0"` 和 `anyhow = "1.0"`，两个都是处理错误的库。下面的例子会用到 `thiserror`。
- 注释“日志（就像 ILogger、Serilog）”：`log = "0.4"` 和 `env_logger = "0.10"`，用来记日志。
- 注释“日期和时间（就像 DateTime）”：`chrono = { version = "0.4", features = ["serde"] }`，打开 `serde` 特性以后，日期和时间就能交给 serde 序列化。
- 注释“UUID（就像 System.Guid）”：`uuid = { version = "1.0", features = ["v4", "serde"] }`。打开 `v4` 特性，才能生成第 4 版的 UUID（这一版的编号是随机生成的）。
- 注释“集合（就像 `List<T>`、`Dictionary<K,V>`）”下面还跟着一行：“已经内置在 `std` 里，不过想要更高级的集合：”。后面是 `indexmap = "2.0"`，行尾的注释是“有序的 HashMap”。`std` 是标准库（standard library）的名字，也就是装好 Rust 就自带的那一大包工具。
- 注释“配置（就像 IConfiguration）”：`config = "0.13"`。
- 注释“数据库（就像 Entity Framework）”：`sqlx = { version = "0.7", features = ["runtime-tokio-rustls", "postgres", "uuid", "chrono"] }`。打开的特性里，`postgres` 表示要连接 PostgreSQL 这种数据库，`runtime-tokio-rustls` 表示用 tokio 运行时、加密连接交给 rustls 这个库，另外两个让 `uuid` 和 `chrono` 这两种类型的值能直接和数据库交换。
- 注释“测试（就像 xUnit、NUnit）”下面也有一行：“已经内置在 `std` 里，不过想要更多功能：”。后面是 `rstest = "0.18"`，行尾的注释是“参数化测试”。
- 注释“模拟（就像 Moq）”：`mockall = "0.11"`。
- 注释“并行处理（就像 Parallel.ForEach）”：`rayon = "1.7"`。

> **📖 名词解释**
> - **特性**（feature）：一个 crate 里可以单独打开或关掉的功能。写在 `features = [...]` 里的，就是你要打开的那几项。
> - **异步运行时**（async runtime）：负责催单的服务台，不停地推动异步任务往前走。C# 里，`async`/`await` 背后那一套是 .NET 自带的；Rust 要自己选一个运行时库，最常用的是 `tokio`。
> - **UUID**：一串几乎不会重复的编号，常用来当“身份证号”。C# 里对应的类型叫 `Guid`。
> - **日志**（logging）：程序运行时，把“发生了什么事”一条条记下来，出了问题好查。`ILogger` 是 C# 里记日志用的接口，Serilog 是一个常用的日志库。
> - **配置**（configuration）：程序的一些设置，比如连接哪个数据库、用哪个端口（端口可以想成门牌号），通常写在文件里，程序启动时读进来。C# 里读这些设置的东西叫 `IConfiguration`。
> - **数据库**（database）：专门存放大量数据的地方。Entity Framework 是 C# 里和数据库打交道的工具，Rust 这边常用 `sqlx`。
> - **参数化测试**（parameterized test）：同一个测试，换几组不同的输入，各跑一遍。xUnit 和 NUnit 是 C# 的测试库，Rust 的 `rstest` 能做参数化测试。
> - **造假替身**（mocking）：测试时用一个自己做出来的“假货”顶替真的东西，比如假的数据库。Moq 是 C# 里做这件事的库，Rust 的是 `mockall`。
> - **并行处理**（parallel processing）：几个工人真正同时干活，把一大批活儿分着做完。C# 里是 `Parallel.ForEach`，Rust 里是 `rayon`。
> - **有序的 HashMap**：`HashMap` 是一种“按名字查东西”的容器（第 5 章讲过），平时不保证先后顺序；`indexmap` 提供的同类容器，会记住你放东西的先后顺序。

### 用法示例：这些 crate 怎么一起用

先打个比方。

> **💡 生活比喻**
> 开一家快递驿站，要有几样东西配合：一张**取件登记表**，每个包裹都有单号、收件人、邮箱和入库时间；一本**异常记录册**，出了岔子，每一条都有固定的说法；一个**办事窗口**，客人报单号，窗口去总仓查，再把结果告诉客人；再加一次**演习**，假装来了一位客人，看整套流程跑不跑得通。
>
> 对应到程序里：登记表是 `User` 结构体；记录册是 `ApiError` 枚举；办事窗口是 `UserService`；演习是文件末尾的测试。“总仓”是别人提供的一个网站服务，程序通过网址向它要数据、交数据。

下面的例子把前面这些 crate 串起来用：向一个网站服务创建用户，再按编号把他查出来。代码比较长，分成五段来看。

```rust
use serde::{Deserialize, Serialize};
use reqwest;
use tokio;
use thiserror::Error;
use chrono::{DateTime, Utc};
use uuid::Uuid;

// 数据模型（就像 C# 里带属性的 POCO）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    #[serde(with = "chrono::serde::ts_seconds")]
    pub created_at: DateTime<Utc>,
}

// 自定义的错误类型（就像 C# 里自定义的异常）
#[derive(Error, Debug)]
pub enum ApiError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    
    #[error("Serialization failed: {0}")]
    Serialization(#[from] serde_json::Error),
    
    #[error("User not found: {id}")]
    UserNotFound { id: Uuid },
    
    #[error("Validation failed: {message}")]
    Validation { message: String },
}

// 相当于 C# 里的服务类
pub struct UserService {
    client: reqwest::Client,
    base_url: String,
}

impl UserService {
    pub fn new(base_url: String) -> Self {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .expect("Failed to create HTTP client");
            
        UserService { client, base_url }
    }
    
    // 异步方法（就像 C# 的 async Task<User>）
    pub async fn get_user(&self, id: Uuid) -> Result<User, ApiError> {
        let url = format!("{}/users/{}", self.base_url, id);
        
        let response = self.client
            .get(&url)
            .send()
            .await?;
        
        if response.status() == 404 {
            return Err(ApiError::UserNotFound { id });
        }
        
        let user = response.json::<User>().await?;
        Ok(user)
    }
    
    // 创建用户（就像 C# 的 async Task<User>）
    pub async fn create_user(&self, name: String, email: String) -> Result<User, ApiError> {
        if name.trim().is_empty() {
            return Err(ApiError::Validation {
                message: "Name cannot be empty".to_string(),
            });
        }
        
        let new_user = User {
            id: Uuid::new_v4(),
            name,
            email,
            created_at: Utc::now(),
        };
        
        let response = self.client
            .post(&format!("{}/users", self.base_url))
            .json(&new_user)
            .send()
            .await?;
        
        let created_user = response.json::<User>().await?;
        Ok(created_user)
    }
}

// 用法示例（就像 C# 的 Main 方法）
#[tokio::main]
async fn main() -> Result<(), ApiError> {
    // 初始化日志（就像配置 C# 的 ILogger）
    env_logger::init();
    
    let service = UserService::new("https://api.example.com".to_string());
    
    // 创建用户
    let user = service.create_user(
        "John Doe".to_string(),
        "john@example.com".to_string(),
    ).await?;
    
    println!("Created user: {:?}", user);
    
    // 读取用户
    let retrieved_user = service.get_user(user.id).await?;
    println!("Retrieved user: {:?}", retrieved_user);
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]  // 就像 C# 的 [Test] 或 [Fact]
    async fn test_user_creation() {
        let service = UserService::new("http://localhost:8080".to_string());
        
        let result = service.create_user(
            "Test User".to_string(),
            "test@example.com".to_string(),
        ).await;
        
        assert!(result.is_ok());
        let user = result.unwrap();
        assert_eq!(user.name, "Test User");
        assert_eq!(user.email, "test@example.com");
    }
    
    #[test]
    fn test_validation() {
        // 同步测试
        let error = ApiError::Validation {
            message: "Invalid input".to_string(),
        };
        
        assert_eq!(error.to_string(), "Validation failed: Invalid input");
    }
}
```

**第一段：数据模型 `User`。** `#[derive(Debug, Clone, Serialize, Deserialize)]` 请编译器自动给 `User` 写好四种功能。`Serialize` 和 `Deserialize` 是 `serde` 提供的两张能力清单（trait）：前者是“会序列化”，后者是“会反序列化”；`Debug` 让它能打印出来看，`Clone` 让它能复制一份。`#[serde(with = "chrono::serde::ts_seconds")]` 贴在 `created_at` 上，告诉 serde：这个时间在 JSON 里写成一个数字，也就是从 1970 年 1 月 1 日 0 点算起过了多少秒，转换的办法由 `chrono` 库提供。

**第二段：错误类型 `ApiError`。** `#[derive(Error, Debug)]` 里的 `Error` 来自 `thiserror`（第 9 章讲过）。你只用 `#[error("...")]` 写好每个变体的错误信息长什么样，剩下的代码由编译器替你写。四种情况是：

- `Http(#[from] reqwest::Error)`：发 HTTP 请求出了错，信息是 `"HTTP request failed: {0}"`，`{0}` 会换上变体里带着的那个错误。
- `Serialization(#[from] serde_json::Error)`：序列化出了错，信息是 `"Serialization failed: {0}"`。
- `UserNotFound { id: Uuid }`：找不到这个编号的用户，`{id}` 会换上实际的编号。
- `Validation { message: String }`：数据检查没通过，`{message}` 会换上具体的说明。

`#[from]` 的意思是：“请自动写一个转换器，把这种错误换成我这个变体。”有了它，`?` 运算符碰上那种错误，就能自动换成我们自己的错误类型。

**第三段：`UserService`，相当于 C# 里的服务类。**

- `new` 方法：先造一个 HTTP 客户端。`.timeout(std::time::Duration::from_secs(30))` 规定“最多等 30 秒”，`.build()` 把它造出来。`.expect("Failed to create HTTP client")` 的意思是：要是造不出来，程序就带着括号里这句话停下。
- `get_user` 是一个异步方法（`async fn`，第 13 章讲过）。它把编号填进网址，发出请求，用 `.await` 等回答。`?` 的意思是“出了错就把错误交回去，不再往下走”。回答里的状态码等于 404（表示“没找到”），就交回 `ApiError::UserNotFound`；否则，`response.json::<User>().await?` 把回答当成 JSON，还原成 `User`，`::<User>` 是在明说要还原成哪个类型。
- `create_user`：先检查名字，`name.trim().is_empty()` 的意思是“去掉两头的空格以后，是不是什么都没有”，是的话交回一个 `Validation` 错误。然后造出一个新用户：编号用 `Uuid::new_v4()` 现生成一个，时间用 `Utc::now()` 取现在的时间。`.post(...)` 发出请求，`.json(&new_user)` 把新用户序列化成 JSON，附在请求里。最后把服务器的回答还原成 `User`，交回去。

**第四段：`main`，程序的入口。** `#[tokio::main]` 是 `tokio` 提供的属性宏（宏是“会写代码的代码”）。Rust 的 `main` 函数不能直接写成 `async`，所以用它先把异步运行时启动起来，再运行你的异步代码。`env_logger::init();` 把日志功能打开：`log` 只定下“怎样记”的规矩，`env_logger` 负责把日志真正写出来。`main` 自己也交回一个 `Result`：成功时是 `()`，表示什么都不带；失败时是 `ApiError`。`"https://api.example.com"` 是举例用的地址：`example.com` 是专门留给大家举例用的域名，不是真的网站。

**第五段：测试。** `#[cfg(test)]` 的意思是：这一段只在跑测试（`cargo test`）时才编译，正式程序里没有它。`mod tests` 是一个模块，就是把一段代码圈起来的小房间；`use super::*;` 把上一层的东西全部拿进来用。

- `#[tokio::test]` 标在 `test_user_creation` 前面：这是一个异步测试，`tokio` 会替它把运行时准备好。它对着 `http://localhost:8080` 这个地址创建一个用户，然后检查三件事：`assert!(result.is_ok())` 是“结果应该是成功的”；`result.unwrap()` 把成功里的 `User` 取出来；两个 `assert_eq!` 检查名字和邮箱对不对。这个测试会真的向 `http://localhost:8080` 发请求，那一头得有服务在回答，它才会通过。
- `#[test] fn test_validation()` 是同步测试，函数前面没有 `async`。它造出一个 `Validation` 错误，再用 `error.to_string()` 把错误变成文字，检查是不是正好等于 `"Validation failed: Invalid input"`：也就是模板 `"Validation failed: {message}"` 把 `{message}` 换成 `"Invalid input"` 以后的结果。

> **📖 名词解释**
> - **POCO**：C# 里一种朴素的类，主要用来装数据，不带别的逻辑。
> - **API**（应用程序接口）：一个程序开放给别的程序使用的“窗口”。这里指一个网站服务，你的程序通过网址向它要数据、交数据。
> - **状态码**（status code）：服务器回答请求时附带的一个数字，用来说明结果。200 表示成功，404 表示“没找到”。
> - **`localhost`**：代表“你自己这台电脑”。后面的 `8080` 是端口，可以想成门牌号。
> - **世界标准时间**（UTC）：全世界统一用的计时标准，不分时区。

***


<!-- ch15.1a: Serde Deep Dive for C# Developers -->
## 深入 serde：写给 C# 开发者的 JSON 序列化

先打个比方。

> **💡 生活比喻**
> 要把一批行李托运给远方的朋友，得先按运输公司的规矩**打包**：衣服叠好，鞋子装袋，外面写明里面是什么。朋友收到以后，再照同样的规矩**拆包**，一件不少地还原。两边用的必须是同一套规矩，否则朋友拆出来就少一只鞋。
>
> 对应到程序里：行李是你程序里的数据，比如一个 `User`；打包是**序列化**（serialize），拆包是**反序列化**（deserialize）；运输公司的规矩就是 JSON 这种格式。在 C# 里替你打包的是 `System.Text.Json` 或者 `Newtonsoft.Json`，在 Rust 里是 serde。

C# 开发者很依赖 `System.Text.Json` 或者 `Newtonsoft.Json`。在 Rust 里，**serde**（名字来自 serialize/deserialize，也就是“序列化/反序列化”）是人人都在用的通用框架——弄懂了它的属性体系，大多数处理数据的场景你就都能应付。

> **📖 名词解释**
> - **serde**：Rust 里最常用的序列化库（第 8 章讲过）。`serde_json` 是它处理 JSON 的搭档。
> - **框架**（framework）：一整套替你把常见事情都安排好的工具。你照它的规矩写，剩下的事它来办。
> - **属性体系**（attribute system）：serde 的一整套小标签，比如 `#[serde(rename = "...")]`。贴在哪个字段上，就是在告诉 serde：“打包或拆包的时候，这个字段要特别处理。”

### 基本的派生用法：一切从这里开始

先打个比方。

> **💡 生活比喻**
> 运输公司有一项“代填打包单”的服务。你只要在行李箱上盖一个“请照标准打包”的章，工作人员看到章，就照着箱子里每件东西的名字，自动把打包单填好，用不着你一件一件口述“这是名字，这是年龄”。
>
> 对应到程序里：行李箱是 `User` 结构体；那个章是 `#[derive(Serialize, Deserialize)]`；照着章自动写出来的，是“怎样把 `User` 打包成 JSON”和“怎样把 JSON 拆回 `User`”这两段代码。

```rust
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
struct User {
    name: String,
    age: u32,
    email: String,
}

let user = User { name: "Alice".into(), age: 30, email: "alice@co.com".into() };
let json = serde_json::to_string_pretty(&user)?;
let parsed: User = serde_json::from_str(&json)?;
```

```csharp
// C# 里的等价写法
public class User
{
    public string Name { get; set; }
    public int Age { get; set; }
    public string Email { get; set; }
}
var json = JsonSerializer.Serialize(user, new JsonSerializerOptions { WriteIndented = true });
var parsed = JsonSerializer.Deserialize<User>(json);
```

Rust 这边，`#[derive(Serialize, Deserialize, Debug)]` 里的 derive 叫**派生**：你写上这一行，编译器就照固定的套路，自动替你把括号里那几张能力清单（trait）的实现写出来。`Serialize` 是“会序列化”，`Deserialize` 是“会反序列化”，`Debug` 是“能打印出来看”。

- `serde_json::to_string_pretty(&user)?`：把 `user` 序列化成一段 JSON 文字。`pretty` 的意思是排好版，带换行和缩进，人看着舒服。换成一行写，就是 `{"name":"Alice","age":30,"email":"alice@co.com"}`：JSON 里的名字，就是结构体里字段的名字。
- `serde_json::from_str(&json)?`：反方向，把 JSON 文字拆包还原。`let parsed: User` 里的 `: User` 是在明说“要还原成 `User`”。
- 两处的 `?` 是 `?` 运算符（第 9 章讲过）：出了错，就把错误交回去，不再往下走。这是一段示意用的代码：`let` 和 `?` 这样的句子，真正写的时候要放进一个函数里。

C# 这边，`User` 类不用贴任何标签。`JsonSerializer.Serialize(user, ...)` 默认就会把类里公开的属性（`Name`、`Age`、`Email`）打包成 JSON。`new JsonSerializerOptions { WriteIndented = true }` 对应 Rust 那边的 `to_string_pretty`：输出带换行和缩进。`JsonSerializer.Deserialize<User>(json)` 对应 `from_str`：把文字还原成 `User`，尖括号里的 `<User>` 就相当于 Rust 那边的 `: User`。

### 字段上的属性（就像 `[JsonProperty]`）

先打个比方。

> **💡 生活比喻**
> 打包单上的每一栏，都可以贴一张便签提特别要求：“这一栏对外改个名字”“这一栏不要写进单子”“单子上没有这一栏时，就填‘是’”。便签只管自己那一栏，别的栏照常办。
>
> 对应到程序里：打包单的一栏，是结构体里的一个字段；便签，是写在字段上方的 `#[serde(...)]`。C# 里同样用途的便签，是 `[JsonPropertyName("...")]`、`[JsonIgnore]` 这类属性。

```rust
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
struct ApiResponse {
    // 在 JSON 输出里给字段改名（就像 [JsonPropertyName("user_id")]）
    #[serde(rename = "user_id")]
    id: u64,

    // 序列化和反序列化各用一个名字
    #[serde(rename(serialize = "userName", deserialize = "user_name"))]
    name: String,

    // 这个字段完全不参与（就像 [JsonIgnore]）
    #[serde(skip)]
    internal_cache: Option<String>,

    // 只在序列化时跳过它
    #[serde(skip_serializing)]
    password_hash: String,

    // JSON 里没有这个字段时，就用默认值（就像构造函数里给的默认值）
    #[serde(default)]
    is_active: bool,

    // 自己指定的默认值
    #[serde(default = "default_role")]
    role: String,

    // 把嵌套的结构体摊平，并进上一级（就像 [JsonExtensionData]）
    #[serde(flatten)]
    metadata: Metadata,

    // 值是 None 时就跳过（不输出值为 null 的字段）
    #[serde(skip_serializing_if = "Option::is_none")]
    nickname: Option<String>,
}

fn default_role() -> String { "viewer".into() }

#[derive(Serialize, Deserialize, Debug)]
struct Metadata {
    created_at: String,
    version: u32,
}
```

```csharp
// C# 里等价的属性写法
public class ApiResponse
{
    [JsonPropertyName("user_id")]
    public ulong Id { get; set; }

    [JsonIgnore]
    public string? InternalCache { get; set; }

    [JsonExtensionData]
    public Dictionary<string, JsonElement>? Metadata { get; set; }
}
```

代码里的注释已经说了每个属性是干什么的。这里补几条注释没说的：

- `#[serde(rename(serialize = "userName", deserialize = "user_name"))]`：两个方向用不同的名字。序列化时，这一栏写成 `userName`；反序列化时，要找的却是 `user_name`。
- `#[serde(skip)]` 和 `#[serde(skip_serializing)]` 不一样：`skip` 是两个方向都不管这个字段；`skip_serializing` 只在序列化时跳过，反序列化时照常读。像 `password_hash`（密码的散列值，也就是密码经过单向加工得到的一串码）这种不想写进 JSON 的东西，就只跳过打包那一步。
- `#[serde(default)]` 的默认值从哪里来？从 `Default` 这张能力清单来（第 5 章讲过）：`Default::default()` 会交出这种类型自己的默认值，`bool` 的默认值是 `false`。
- `#[serde(default = "default_role")]`：默认值改由你定。引号里写的是一个函数的名字，serde 会去调用它。下面的 `fn default_role() -> String { "viewer".into() }` 就是这个函数，它每次交回 `"viewer"` 这段文字。
- `nickname` 的类型是 `Option<String>`，意思是“可能有一段文字，也可能没有”（`Some` 是有，`None` 是没有）。`skip_serializing_if = "Option::is_none"` 指定了一个条件：值是 `None` 时，这一栏整个不写进 JSON，免得出现一堆 `null`。
- `#[serde(flatten)]`：`metadata` 是另一个结构体 `Metadata`，本来会在 JSON 里单独占一格，里面再放 `created_at` 和 `version`。flatten 的意思是“摊平”：这两项直接写进上一级，和 `id`、`name` 它们并排。

C# 那段代码里的三个属性，一一对应 Rust 这边的三个：`[JsonPropertyName("user_id")]` 对应 `rename`，`[JsonIgnore]` 对应 `skip`，`[JsonExtensionData]` 对应 `flatten`。C# 这个类只写了这三样，Rust 那边列得更全。

### 枚举的几种表示方式（和 C# 的关键差别）

Rust 的 serde 支持把枚举写成**四种不同的 JSON 表示方式**——这个概念在 C# 里没有直接对应的东西，因为 C# 的枚举永远只是整数或者字符串。

先打个比方。

> **💡 生活比喻**
> 快递站收到一件包裹，怎样知道它属于哪一类、里面带着什么？有四种贴标签的办法：
>
> 1. **标签贴在盒子外面**：盒子上写着类别名，里面装着这一类的物品。“文本”类，盒子里就是一张纸条；“图片”类，盒子里是一个小包裹，装着网址和宽度。
> 2. **标签贴在盒子里面**：所有类别都用同一种盒子，盒子里的第一项写着类别，后面才是内容。
> 3. **标签和内容分开放**：一个袋子写类别，另一个袋子装内容，两个袋子一起寄。
> 4. **不贴标签**：靠内容来猜。收件人手里有一张固定的清单，从头往下对：“看着像整数吗？像小数吗？像一段文字吗？像真假值吗？”第一个对得上的，就算它是那一类。
>
> 对应到程序里：类别是枚举的变体（variant，就是“多选一”的盒子里的一种情况）；标签叫 tag（标记）；内容是变体带着的数据。

> **📖 名词解释**
> - **变体**（variant）：枚举这个“多选一”的盒子里的一种情况（第 6 章讲过）。
> - **判别联合**（discriminated union）：数据里带着一个标记，一看就知道它是哪一种情况（第 1 章、第 6 章讲过）。
> - **`i64` 和 `f64`**：`i64` 是一种整数类型，`f64` 是一种小数类型。

```rust
use serde::{Deserialize, Serialize};

// 1. 外部标签（默认写法）—— 最常见
#[derive(Serialize, Deserialize)]
enum Message {
    Text(String),
    Image { url: String, width: u32 },
    Ping,
}
// Text 变体：{"Text": "hello"}
// Image 变体：{"Image": {"url": "...", "width": 100}}
// Ping 变体："Ping"

// 2. 内部标签 —— 就像别的语言里的判别联合（discriminated union）
#[derive(Serialize, Deserialize)]
#[serde(tag = "type")]
enum Event {
    Created { id: u64, name: String },
    Deleted { id: u64 },
    Updated { id: u64, fields: Vec<String> },
}
// {"type": "Created", "id": 1, "name": "Alice"}
// {"type": "Deleted", "id": 1}

// 3. 相邻标签 —— 标签和内容分放在两个字段里
#[derive(Serialize, Deserialize)]
#[serde(tag = "t", content = "c")]
enum ApiResult {
    Success(UserData),
    Error(String),
}
// {"t": "Success", "c": {"name": "Alice"}}
// {"t": "Error", "c": "not found"}

// 4. 不带标签 —— serde 按顺序挨个试每个变体
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum FlexibleValue {
    Integer(i64),
    Float(f64),
    Text(String),
    Bool(bool),
}
// 42, 3.14, "hello", true —— serde 自动判断是哪个变体
```

- **第 1 种，外部标签**（externally tagged）：serde 的**默认**写法，什么都不写就是它。变体的名字放在外面当“钥匙”，数据装在它里面，比如 `{"Text": "hello"}`；像 `Ping` 这样不带数据的变体，就只是一个字符串 `"Ping"`。
- **第 2 种，内部标签**（internally tagged）：在枚举上写 `#[serde(tag = "type")]`，变体的名字被放进 JSON 对象里面，当其中一项，钥匙是 `"type"`。
- **第 3 种，相邻标签**（adjacently tagged）：`#[serde(tag = "t", content = "c")]`，标签放一项（钥匙是 `"t"`），内容另放一项（钥匙是 `"c"`），两项并排。
- **第 4 种，不带标签**（untagged）：`#[serde(untagged)]`。JSON 里没有写是哪一种，serde 就按变体排列的顺序挨个试：先看像不像 `Integer(i64)`（整数），再看 `Float(f64)`（小数）、`Text(String)`（文字）、`Bool(bool)`（真假值），第一个对得上的就算它。所以 `42`、`3.14`、`"hello"`、`true` 都能自动认出来。

为什么说这是和 C# 的关键差别？第 6 章讲过，Rust 的枚举是“多选一”的盒子，每个变体可以带着自己的数据；C# 的枚举只是一串起了名字的整数。所以 C# 的枚举变成 JSON，只能是整数或者那个名字；Rust 这边要决定的事多得多：标签放哪儿，数据放哪儿。

### 自定义序列化（就像 `JsonConverter`）

先打个比方。

> **💡 生活比喻**
> 大多数行李，运输公司都有标准的打包办法。可你有一件特别的东西，比如一小瓶液体，标准办法不管用。于是你写了两张专门的操作说明：一张写“这瓶东西怎样装袋”，另一张写“收到以后怎样还原”。把说明贴在这一栏上，工作人员碰到它，就照你的说明办。
>
> 对应到程序里：那件特别的东西是 `timeout` 字段，它表示一段时间；两张操作说明，是 `serialize_duration` 和 `deserialize_duration` 两个函数；把说明贴到字段上的，是 `#[serde(serialize_with = "...", deserialize_with = "...")]`。C# 里做同样事情的，是 `JsonConverter`（JSON 转换器）。

```rust
use serde::{Deserialize, Deserializer, Serialize, Serializer};

// 给某一个字段定制序列化方式
#[derive(Serialize, Deserialize)]
struct Config {
    #[serde(serialize_with = "serialize_duration", deserialize_with = "deserialize_duration")]
    timeout: std::time::Duration,
}

fn serialize_duration<S: Serializer>(dur: &std::time::Duration, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_u64(dur.as_millis() as u64)
}

fn deserialize_duration<'de, D: Deserializer<'de>>(d: D) -> Result<std::time::Duration, D::Error> {
    let ms = u64::deserialize(d)?;
    Ok(std::time::Duration::from_millis(ms))
}
// JSON：{"timeout": 5000}  ↔  Config { timeout: Duration::from_millis(5000) }
```

- 这个例子想把 `timeout`（一段时间，比如 5 秒）在 JSON 里写成一个简单的数字：多少毫秒。所以字段上贴了两条指令，中间用逗号隔开，各管一个方向。
- `serialize_with = "serialize_duration"`：序列化时调用 `serialize_duration`。它用 `dur.as_millis()` 算出这段时间是多少毫秒，再用 `s.serialize_u64(...)` 把这个数字写进 JSON。
- `deserialize_with = "deserialize_duration"`：反序列化时调用 `deserialize_duration`。`u64::deserialize(d)?` 先从 JSON 里读出毫秒数，再用 `Duration::from_millis(ms)` 把它变回一段时间。
- 函数签名里的 `Serializer`（序列化器）和 `Deserializer`（反序列化器）是 serde 给的两张能力清单：一个负责“往某种格式里写”，一个负责“从某种格式里读”。`Result<S::Ok, S::Error>` 的意思是：成功了，交回写好的结果；失败了，交回错误。`'de` 是生命周期标记（第 7 章讲过），这里不用深究。

前面的例子里，`User` 的 `created_at` 上写的 `#[serde(with = "chrono::serde::ts_seconds")]` 用的是同一个办法：`with` 后面写一个模块（module，把相关代码装在一起的一格抽屉）的名字，里面要有一个 `serialize` 函数和一个 `deserialize` 函数。只不过那两个函数是 `chrono` 库替你写好的，不用自己写。

### 容器级属性：写在结构体或枚举整体上的属性

先打个比方。

> **💡 生活比喻**
> 前面那些便签，是贴在打包单的某一栏上的。这一节的告示，是贴在整张单子顶上的，对所有栏一起生效。一张写着：“所有栏目的名字，统一换成驼峰写法。”另一张写着：“单子上出现了我没登记过的栏目，整张单子拒收。”
>
> 对应到程序里：整张单子是一个结构体或者枚举；贴在顶上的告示，是紧跟在 `#[derive(...)]` 后面、写在 `struct`（或 `enum`）上一行的 `#[serde(...)]`。

```rust
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]  // 所有字段在 JSON 里都变成驼峰命名
struct UserProfile {
    first_name: String,      // → "firstName"
    last_name: String,       // → "lastName"
    email_address: String,   // → "emailAddress"
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]  // 拒绝带多余字段的 JSON（严格解析）
struct StrictConfig {
    port: u16,
    host: String,
}
// serde_json::from_str::<StrictConfig>(r#"{"port":8080,"host":"localhost","extra":true}"#)
// → 报错：unknown field `extra`
```

serde 把结构体、枚举这些“装着字段或变体的东西”叫**容器**（container）。写在容器上的属性，对它里面所有的字段或变体一起生效；写在字段上的，只管那一个字段。

- `#[serde(rename_all = "camelCase")]`：这个结构体里**所有**字段的名字，在 JSON 里都按驼峰写法（camelCase）：第一个词全小写，后面每个词的第一个字母大写，词和词之间不留空。所以 `first_name` 变成 `firstName`，`last_name` 变成 `lastName`，`email_address` 变成 `emailAddress`。C# 里做类似设置的，是 `JsonSerializerOptions.PropertyNamingPolicy`（属性命名策略）。
- `#[serde(deny_unknown_fields)]`：严格模式。JSON 里出现了结构体没有的字段，就不接受，直接报错。最后两行注释是个例子：`StrictConfig` 只有 `port` 和 `host` 两个字段，要解析的 JSON 里却多了一个 `extra`，于是报错：unknown field `extra`（不认识 `extra` 这个字段）。要是没有这个属性，多出来的字段会被悄悄忽略。

注释里的 `r#"..."#` 是 Rust 的一种文字写法，叫原始字符串：里面的双引号不用另外处理，所以适合直接写 JSON。

### 速查表：serde 的属性

这张表把前面讲过的 serde 属性放在一处。“写在哪一级”一栏说的是属性贴在哪儿：字段、容器，还是枚举。

| 属性 | 写在哪一级 | C# 里对应的东西 | 用途 |
|-----------|-------|---------------|---------|
| `#[serde(rename = "...")]` | 字段 | `[JsonPropertyName]` | 在 JSON 里改名 |
| `#[serde(skip)]` | 字段 | `[JsonIgnore]` | 完全跳过 |
| `#[serde(default)]` | 字段 | 默认值 | 缺少这一项时，用 `Default::default()` |
| `#[serde(flatten)]` | 字段 | `[JsonExtensionData]` | 把嵌套的结构体并进上一级 |
| `#[serde(skip_serializing_if = "...")]` | 字段 | `JsonIgnoreCondition` | 有条件地跳过 |
| `#[serde(rename_all = "camelCase")]` | 容器 | `JsonSerializerOptions.PropertyNamingPolicy` | 统一命名的规矩 |
| `#[serde(deny_unknown_fields)]` | 容器 | — | 严格的反序列化 |
| `#[serde(tag = "type")]` | 枚举 | 用类型标记来区分（discriminator pattern） | 内部标签 |
| `#[serde(untagged)]` | 枚举 | — | 按顺序挨个试各个变体 |
| `#[serde(with = "...")]` | 字段 | `[JsonConverter]` | 自定义序列化和反序列化 |

表里有两处前面没细说。`#[serde(with = "...")]` 就是前面 `created_at` 用过的那个写法，和 `serialize_with` 加 `deserialize_with` 是同一个意思。`JsonIgnoreCondition` 是 C# 里决定“什么情况下跳过这个属性”的设置，对应 `skip_serializing_if`。

### 不只是 JSON：serde 到处都能用

先打个比方。

> **💡 生活比喻**
> 还是托运行李。你的打包单是照“给朋友看”的格式填的。可同一批行李，有时要寄给火车站，那边要另一种格式的单子；有时要寄给仓库，那边只认机器读的紧凑格式。好消息是：行李箱上那个“请照标准打包”的章不用换。换一位会填另一种单子的工作人员就行了。
>
> 对应到程序里：章还是同一个 `#[derive(Serialize, Deserialize)]`；工作人员是处理各种格式的 crate：`serde_json`、`toml`、`serde_yaml`、`serde_cbor`、`rmp_serde`。

```rust
// 同一个 derive 对所有格式都管用 —— 只要换一个 crate
let user = User { name: "Alice".into(), age: 30, email: "a@b.com".into() };

let json  = serde_json::to_string(&user)?;        // JSON
let toml  = toml::to_string(&user)?;               // TOML（配置文件）
let yaml  = serde_yaml::to_string(&user)?;          // YAML
let cbor  = serde_cbor::to_vec(&user)?;             // CBOR（二进制，紧凑）
let msgpk = rmp_serde::to_vec(&user)?;              // MessagePack（二进制）

// 只写一次 #[derive(Serialize, Deserialize)] —— 每种格式都是白送的
```

这段代码用的还是前面那个 `User`，盖在它上面的章也还是同一个，一行都不用改。只把函数名前面的 crate 换掉，就得到另一种格式：`toml` 是 `Cargo.toml` 用的那种配置文件格式；YAML 是另一种常用来写配置文件的文字格式；CBOR 和 MessagePack 是二进制格式，不是给人读的文字，而是字节，所以交回来的不是字符串，而是一串字节。

为什么换格式这么省事？因为分工不同。你盖的章只负责一件事：照着字段，把数据一项一项报出来。至于把报出来的东西写成 JSON、TOML 还是别的样子，是各个格式的 crate 的事。所以说 derive 一次，每种格式都是白送的。

***
