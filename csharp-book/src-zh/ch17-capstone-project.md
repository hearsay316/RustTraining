## 毕业大项目：做一个命令行天气工具 {#capstone-project-build-a-cli-weather-tool}

> **你将学到什么：** 怎样把学过的东西——结构体、trait、错误处理、异步、模块、serde 和命令行参数解析——合在一起，做成一个真正能跑的 Rust 应用程序。这和 C# 程序员用 `HttpClient`、`System.Text.Json` 和 `System.CommandLine` 做出来的那类工具，是同一个路子。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **毕业大项目（capstone project）**：放在课程最后、要把学过的东西合起来用的大项目。capstone 这个词的本义，是墙砌到顶时压在最上面的那块石头。
> - **命令行工具（CLI，command-line interface）**：不用鼠标点按钮，而是在一个窗口里敲命令、看文字结果的程序。CLI 就是“命令行界面”。
> - **API**：在这一章里，指天气网站开放出来的一个“数据窗口”：程序按约定的格式向它要数据，它把数据送回来。
> - **API 密钥（API key）**：一串像密码一样的字符。向天气 API 要数据时要带上它，对方靠它认出你是谁。
> - **JSON**：一种通用的用文字写数据的格式，人和程序都容易读，比如 `{"temp": 12.3}`。
> - **`clap`**：解析命令行参数的 crate（包），相当于 C# 的 `System.CommandLine`。
> - **`reqwest`**：发 HTTP 请求的 crate，相当于 C# 的 `HttpClient`。
> - **`serde` 和 `serde_json`**：管“打包”和“拆包”的 crate：把数据打包成文字，或者把文字拆包还原成数据。
> - **`tokio`**：异步运行时（runtime），也就是“负责催单的服务台”。
> - **`thiserror`**：帮人定义错误类型的 crate，固定格式的代码由它自动生成。

这个毕业大项目把全书各个部分讲过的概念合到一起用。你要做一个叫 `weather-cli` 的命令行工具：它从一个 API 那里取来天气数据，再显示出来。整个项目按一个小 crate 的样子来组织，模块的划分、错误类型、测试，都安排得规规矩矩。

先打个比方。

> **💡 生活比喻**
> 把这个工具想成一家店里的**气象问询窗口**。你说一句“查西雅图”，接待员听懂了，把活儿交给一位跑腿的办事员。办事员打电话到气象台问天气，气象台照自己的固定格式把结果念给他听。店里的抄写员把这份“气象台格式”的答复，抄到一张店里统一格式的小卡片上。最后，广播员照着卡片，用人听得懂的话念出来。
>
> 半路出了岔子，比如气象台说“没有这个城市”，就填一张店里统一的《出错单》，交回给接待员，由他告诉你出了什么错。
>
> 对应到程序里：接待员是 `main.rs`（用 `clap` 听懂你敲的命令）；办事员是 `client.rs`（用 `reqwest` 和 `tokio` 打电话）；气象台是天气 API；它的固定格式是 JSON；抄写员是 `weather.rs`（用 `serde` 把 JSON 拆包，再抄成我们自己的类型）；小卡片是 `WeatherReport`；广播员是 `display.rs`（靠 `Display` 把结果变成给人看的文字）；《出错单》是 `error.rs` 里的 `WeatherError`。

### 项目概况

```mermaid
graph TD
    CLI["main.rs<br/>clap 命令行解析"] --> Client["client.rs<br/>reqwest + tokio"]
    Client -->|"HTTP GET"| API["天气 API"]
    Client -->|"JSON → 结构体"| Model["weather.rs<br/>serde 反序列化（Deserialize）"]
    Model --> Display["display.rs<br/>fmt::Display"]
    CLI --> Err["error.rs<br/>thiserror"]
    Client --> Err

    style CLI fill:#bbdefb,color:#000
    style Err fill:#ffcdd2,color:#000
    style Model fill:#c8e6c9,color:#000
```

图里的箭头表示“把活儿交给谁”。各个方格正好对上刚才的比喻：

- `main.rs`（接待员）把活儿交给 `client.rs`（办事员）。办事员用 `reqwest` + `tokio` 向天气 API 发一个 HTTP GET 请求（GET 的意思就是“请把数据给我”）。
- 拿回的 JSON 沿着“JSON → 结构体”的箭头进 `weather.rs`（抄写员）：`serde` 的 `Deserialize`（反序列化，也就是拆包）把它拆包成结构体（struct，自己定义的一种数据类型）。
- `display.rs`（广播员）靠 `fmt::Display` 把结构体变成给人看的文字；指向 `Err` 的两条箭头，是 `main.rs` 和 `client.rs` 出的错都交给 `error.rs` 里的 `WeatherError`（出错单）。

**你将做出什么：**
```
$ weather-cli --city "Seattle"
🌧  Seattle: 12°C, Overcast clouds
    Humidity: 82%  Wind: 5.4 m/s
```

第一行是你敲的命令（开头的 `$` 是命令行自己显示的提示符，不用你敲），意思是“查西雅图（Seattle）的天气”。后两行是显示的结果：天气图标、城市名、气温 `12°C`（12 摄氏度）、天气状况 `Overcast clouds`（满天乌云）、湿度 `82%`、风速 `5.4 m/s`（米每秒）。

**这次练到的概念：**
| 书里的章节 | 在这里用到的概念 |
|---|---|
| 第 5 章（结构体） | `WeatherReport`、`Config` 这些数据类型 |
| 第 8 章（模块） | `src/lib.rs`、`src/client.rs`、`src/display.rs` |
| 第 9 章（错误处理） | 用 `thiserror` 自定义的 `WeatherError` |
| 第 10 章（trait） | 实现 `Display`，用来做格式化的输出 |
| 第 11 章（`From`/`Into`） | 用 `serde` 做 JSON 反序列化 |
| 第 12 章（迭代器） | 处理 API 回复里的数组 |
| 第 13 章（异步） | 用 `reqwest` + `tokio` 发 HTTP 请求 |
| 第 14-1 章（测试） | 单元测试 + 集成测试 |

---

### 第 1 步：建项目

用管家工具 Cargo 新建一个叫 `weather-cli` 的项目，再进入它的文件夹：
```bash
cargo new weather-cli
cd weather-cli
```

把依赖写进 `Cargo.toml`：
```toml
[package]
name = "weather-cli"
version = "0.1.0"
edition = "2021"

[dependencies]
clap = { version = "4", features = ["derive"] }   # CLI args (like System.CommandLine)
reqwest = { version = "0.12", features = ["json"] } # HTTP client (like HttpClient)
serde = { version = "1", features = ["derive"] }    # Serialization (like System.Text.Json)
serde_json = "1"
thiserror = "2"                                      # Error types
tokio = { version = "1", features = ["full"] }       # Async runtime
```

```csharp
// C# 里相对应的依赖：
// dotnet add package System.CommandLine
// dotnet add package System.Net.Http.Json
// （System.Text.Json 和 HttpClient 是自带的）
```

`[package]` 这一节写的是这个包的基本信息：名字 `weather-cli`、版本 `0.1.0`、edition（Rust 的“版次”，每过几年出一版，比如 2018、2021，它决定一部分语言规则按哪一版来）是 `2021`。`[dependencies]` 这一节列出要用到的依赖，行尾 `#` 后面的注释说的是各自干什么用：`clap` 解析命令行参数（相当于 C# 的 `System.CommandLine`），`reqwest` 是 HTTP 客户端（相当于 `HttpClient`），`serde` 做序列化（相当于 `System.Text.Json`），`thiserror` 定义错误类型，`tokio` 是异步运行时。

括号里的 `version` 是要用的版本，`features` 是要打开的功能开关（比如 `clap` 的 `derive`，下面就会用到）。

### 第 2 步：定义你的数据类型

先打个比方。

> **💡 生活比喻**
> 气象台寄来的是一张**原始表格**，栏目怎么设是气象台说了算，里面还有我们用不上的栏。店里不拿着原表直接办事，而是请一位抄写员照固定的规矩，把用得着的几栏抄到一张**自家的小卡片**上。以后店里所有人只认这张卡片。
>
> 对应到程序里：原始表格是 `ApiResponse`，它的样子必须和 API 送回来的 JSON 长得一样；小卡片是 `WeatherReport`，只留我们要用的五样东西；抄写员是 `impl From<ApiResponse> for WeatherReport`，它照第 11 章讲的 `From` trait，规定了“怎样从原始表格抄出小卡片”。

新建文件 `src/weather.rs`：
```rust
use serde::Deserialize;

/// API 原样送回来的数据（形状和 JSON 一致）
#[derive(Deserialize, Debug)]
pub struct ApiResponse {
    pub main: MainData,
    pub weather: Vec<WeatherCondition>,
    pub wind: WindData,
    pub name: String,
}

#[derive(Deserialize, Debug)]
pub struct MainData {
    pub temp: f64,
    pub humidity: u32,
}

#[derive(Deserialize, Debug)]
pub struct WeatherCondition {
    pub description: String,
    pub icon: String,
}

#[derive(Deserialize, Debug)]
pub struct WindData {
    pub speed: f64,
}

/// 我们自己用的类型（干净，不和 API 绑在一起）
#[derive(Debug, Clone)]
pub struct WeatherReport {
    pub city: String,
    pub temp_celsius: f64,
    pub description: String,
    pub humidity: u32,
    pub wind_speed: f64,
}

impl From<ApiResponse> for WeatherReport {
    fn from(api: ApiResponse) -> Self {
        let description = api.weather
            .first()
            .map(|w| w.description.clone())
            .unwrap_or_else(|| "Unknown".to_string());

        WeatherReport {
            city: api.name,
            temp_celsius: api.main.temp,
            description,
            humidity: api.main.humidity,
            wind_speed: api.wind.speed,
        }
    }
}
```

```csharp
// C# 里对应的写法：
// public record ApiResponse(MainData Main, List<WeatherCondition> Weather, ...);
// public record WeatherReport(string City, double TempCelsius, ...);
// 手动映射，或者用 AutoMapper
```

这段代码有两类结构体，名字前的 `pub` 表示公开，别的模块也能用。

**第一类：照着 JSON 长的四个。** `ApiResponse` 是最外面的一层，有四个字段（结构体里的每一项叫字段）：`main`、`weather`、`wind`、`name`。前三个各装在一个小结构体里：`MainData` 是气温 `temp` 和湿度 `humidity`，`WeatherCondition` 是天气描述 `description` 和图标代号 `icon`，`WindData` 是风速 `speed`。字段名必须和 JSON 里的名字一一对上，`serde` 才知道每个值该放进哪一格。

前面的 `#[derive(Deserialize, Debug)]` 是让编译器自动生成括号里那两张能力清单（trait）的实现：`Deserialize` 是 `serde` 的“拆包”清单，有了它，JSON 文字才能变出这个结构体；`Debug` 让这个值能打印出来给调试的人看。

**第二类：我们自己的 `WeatherReport`。** 它只留五样：`city`、`temp_celsius`、`description`、`humidity`、`wind_speed`。它派生的是 `Debug` 和 `Clone`（可以复制一份），没有 `Deserialize`，因为它不是直接从 JSON 来的。

**抄写员：`impl From<ApiResponse> for WeatherReport`。** `from` 函数接收一个 `ApiResponse`（参数名 `api`），交回一个 `WeatherReport`（`Self` 就是“自己这个类型”）。其中 `description` 是这样填的：`api.weather.first()` 从天气状况的列表里取第一条，结果是第 6 章讲的 `Option`（可能有，也可能没有）；有的话，`.map(|w| w.description.clone())` 把它的 `description` 复制一份出来；没有的话，`.unwrap_or_else(|| "Unknown".to_string())` 就填 `"Unknown"`（未知）。其余四样照原样搬过来。

**关键区别：** `#[derive(Deserialize)]` 加上 `From` 的实现，顶替了 C# 里的 `JsonSerializer.Deserialize<T>()` 加 AutoMapper。这两件事在 Rust 里都是编译期完成的——不用反射。

> **📖 名词解释**
> - **AutoMapper**：C# 里一个常用的库，自动把一个对象里的值抄到另一个对象的同名属性上，省得人手写。
> - **反射（reflection）**：程序跑起来以后，再去“照一照”自己的类型信息，看有哪些字段、叫什么名字。

### 第 3 步：错误类型

新建文件 `src/error.rs`：
```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum WeatherError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    #[error("City not found: {0}")]
    CityNotFound(String),

    #[error("API key not set — export WEATHER_API_KEY")]
    MissingApiKey,
}

pub type Result<T> = std::result::Result<T, WeatherError>;
```

`WeatherError` 是一个枚举（enum，“多选一”的盒子）：这个工具可能出的错，一种算一种情况（变体）。

- `Http(#[from] reqwest::Error)`：HTTP 请求失败了。`#[from]` 的意思是“请自动写一个转换器，把 `reqwest` 报的错换成我这个变体”，这样 `?` 运算符碰上它就能自动接手。
- `CityNotFound(String)`：找不到这个城市，变体里带着城市名。
- `MissingApiKey`：没有设置 API 密钥。

每个变体前面的 `#[error("……")]` 规定了这种错误显示给人看时是什么样子，引号里的 `{0}` 会换成变体里带着的内容。三句话的意思依次是：“HTTP 请求失败：{0}”“找不到城市：{0}”“没有设置 API 密钥——请先用 export 命令导出环境变量 `WEATHER_API_KEY`”。这些英文是程序运行时真正打印出来的文字，所以代码里保持原样。

最后一条 `pub type Result<T> = std::result::Result<T, WeatherError>;` 是第 9-1 章讲过的类型别名：`Result<WeatherReport>` 就是“要么成功、带着一个 `WeatherReport`，要么失败、带着一个 `WeatherError`”。

> **📖 名词解释**
> - **环境变量（environment variable）**：操作系统给程序附带的一张“便条”，程序运行时可以从上面读到提前写好的值，比如放 API 密钥的 `WEATHER_API_KEY`。
> - **`?` 运算符**：第 9 章讲过，写在可能出错的那一步后面。成功了就把结果交出来接着往下走；失败了，函数立刻返回，把错误带到上一层去处理。

### 第 4 步：HTTP 客户端

新建文件 `src/client.rs`：
```rust
use crate::error::{WeatherError, Result};
use crate::weather::{ApiResponse, WeatherReport};

pub struct WeatherClient {
    api_key: String,
    http: reqwest::Client,
}

impl WeatherClient {
    pub fn new(api_key: String) -> Self {
        WeatherClient {
            api_key,
            http: reqwest::Client::new(),
        }
    }

    pub async fn get_weather(&self, city: &str) -> Result<WeatherReport> {
        let url = format!(
            "https://api.openweathermap.org/data/2.5/weather?q={}&appid={}&units=metric",
            city, self.api_key
        );

        let response = self.http.get(&url).send().await?;

        if response.status() == reqwest::StatusCode::NOT_FOUND {
            return Err(WeatherError::CityNotFound(city.to_string()));
        }

        let api_data: ApiResponse = response.json().await?;
        Ok(WeatherReport::from(api_data))
    }
}
```

```csharp
// C# 里对应的写法：
// var response = await _httpClient.GetAsync(url);
// if (response.StatusCode == HttpStatusCode.NotFound)
//     throw new CityNotFoundException(city);
// var data = await response.Content.ReadFromJsonAsync<ApiResponse>();
```

`WeatherClient` 就是那位“打电话的”。它里面存着 `api_key`（你的 API 密钥）和 `http`（一个 `reqwest::Client`，真正发请求的工具）。

- `new(api_key: String)`：造出一个 `WeatherClient`，顺手把 `reqwest::Client` 也造好。
- `get_weather(&self, city: &str)`：查一个城市的天气。它是异步函数（`async fn`，第 13 章讲过），返回值 `Result<WeatherReport>` 用的就是上一节的别名。它分四步走：
  1. 用 `format!` 拼出网址：两个 `{}` 是占位的地方，换上 `city`（城市名）和 `self.api_key`；`units=metric` 是告诉对方“请用公制单位”（气温给摄氏度，风速给米每秒）。
  2. `self.http.get(&url).send().await?`：发出请求，`.await` 等对方回答。末尾 `?` 的意思是“这一步要是出了错，就把错误交回去，后面的都不做了”。
  3. `if response.status() == reqwest::StatusCode::NOT_FOUND`：对方回答“404，没找到”，就不去解析数据，直接交回 `Err(WeatherError::CityNotFound(...))`。
  4. `response.json().await?`：把送回来的 JSON 文字拆包成 `ApiResponse`，再用 `WeatherReport::from(api_data)` 抄成我们自己的类型，包在 `Ok` 里交回去。

**关键区别：**
- `?` 运算符顶替了 `try/catch`——错误靠 `Result` 自动一层层往上传（propagate，传播）
- `WeatherReport::from(api_data)` 用的是 `From` trait，而不是 AutoMapper
- 不用 `IHttpClientFactory`——`reqwest::Client` 自己在内部管着连接池

> **📖 名词解释**
> - **HTTP 状态码（status code）**：对方回答时附带的一个三位数，表示“结果怎么样”。`NOT_FOUND` 就是 404，意思是“没找到”。
> - **`try/catch` 和异常（exception）**：C# 里表示“出错了”的办法。出错的地方把异常“抛”出来；`try` 里的代码出了错，就跳到 `catch` 里处理。Rust 改用 `Result`，把成功和失败都写在返回值里（第 9 章）。
> - **连接池（connection pool）**：把已经建好的连接放在一个“池子”里反复使用，省得每次都重新建。第 13 章讲过。
> - **`IHttpClientFactory`**：C# 里专门负责创建和管理 `HttpClient` 的组件。

### 第 5 步：显示格式

新建文件 `src/display.rs`：
```rust
use std::fmt;
use crate::weather::WeatherReport;

impl fmt::Display for WeatherReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let icon = weather_icon(&self.description);
        writeln!(f, "{}  {}: {:.0}°C, {}",
            icon, self.city, self.temp_celsius, self.description)?;
        write!(f, "    Humidity: {}%  Wind: {:.1} m/s",
            self.humidity, self.wind_speed)
    }
}

fn weather_icon(description: &str) -> &str {
    let desc = description.to_lowercase();
    if desc.contains("clear") { "☀️" }
    else if desc.contains("cloud") { "☁️" }
    else if desc.contains("rain") || desc.contains("drizzle") { "🌧" }
    else if desc.contains("snow") { "❄️" }
    else if desc.contains("thunder") { "⛈" }
    else { "🌡" }
}
```

`impl fmt::Display for WeatherReport` 是在给 `WeatherReport` 实现 `Display` trait（第 10 章讲过），一张“怎样把自己写成给人看的文字”的清单。实现了它，`println!("{report}")` 和 `format!("{report}")` 才知道该怎么把它打印出来。

`fmt` 函数里的 `f`，可以想成“要往上写字的那张纸”。

- 第一行先调 `weather_icon` 照天气描述挑一个图标，再用 `writeln!` 写一行：图标、城市、气温、天气描述。
- 第二行用 `write!` 写湿度和风速。它和 `writeln!` 的区别只是：写完不带换行。
- 格式里的 `{:.0}` 表示“保留 0 位小数”，`{:.1}` 表示“保留 1 位小数”。所以 12.3 度会打印成 `12°C`，5.4 米每秒打印成 `5.4 m/s`。

`weather_icon` 的做法很直接：先把天气描述转成小写，再看里面有没有 clear（晴）、cloud（云）、rain 或 drizzle（雨）、snow（雪）、thunder（雷）这些词，有哪个就返回哪个图标；都没有，就返回温度计 🌡。

### 第 6 步：把各部分连起来

`src/lib.rs`：
```rust
pub mod client;
pub mod display;
pub mod error;
pub mod weather;
```

`src/main.rs`：
```rust
use clap::Parser;
use weather_cli::{client::WeatherClient, error::WeatherError};

#[derive(Parser)]
#[command(name = "weather-cli", about = "Fetch weather from the command line")]
struct Cli {
    /// 要查询的城市名
    #[arg(short, long)]
    city: String,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    let api_key = match std::env::var("WEATHER_API_KEY") {
        Ok(key) => key,
        Err(_) => {
            eprintln!("Error: {}", WeatherError::MissingApiKey);
            std::process::exit(1);
        }
    };

    let client = WeatherClient::new(api_key);

    match client.get_weather(&cli.city).await {
        Ok(report) => println!("{report}"),
        Err(WeatherError::CityNotFound(city)) => {
            eprintln!("City not found: {city}");
            std::process::exit(1);
        }
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
    }
}
```

这个包里其实有两样东西：一个**库**（从 `lib.rs` 开始）和一个**可执行程序**（从 `main.rs` 开始）。`lib.rs` 里的四行 `pub mod ...` 是在声明四个模块，前面的 `pub` 让别的文件也能用它们。`main.rs` 用 `use weather_cli::...` 拿库里的东西：包名 `weather-cli` 的连字符，在代码里要写成下划线。

`main.rs` 从上往下看：

- `#[derive(Parser)]` 和 `struct Cli`：让 `clap` 照着这个结构体，自动生成解析命令行参数的代码。字段 `city` 上的 `#[arg(short, long)]` 表示：这个参数可以用长写法 `--city`，也可以用短写法 `-c`；它上面的 `///` 注释，是 `clap` 拿来当帮助说明的文字。
- `#[tokio::main]`：一个宏（macro，会写代码的代码，像印章）。它把 `main` 改写成带运行时的版本：先搭好 tokio 运行时，再让你的异步代码在里面跑。有了它，下面才能写 `async fn main`、用 `.await`。
- `let cli = Cli::parse();`：读进你敲的参数，城市名放在 `cli.city` 里。
- `std::env::var("WEATHER_API_KEY")` 去读环境变量，可能成功，也可能失败，所以用 `match` 分两种情况。成功了，把密钥记在 `api_key` 里；失败了，用 `eprintln!` 往屏幕上报错，再用 `std::process::exit(1)` 结束程序（括号里的 `1` 是退出码，表示“程序是出错结束的”）。
- `WeatherClient::new(api_key)`：造出第 4 步那位“打电话的”。
- 最后的 `match client.get_weather(&cli.city).await` 把结果分三种情况：`Ok(report)` 是查到了，用 `println!("{report}")` 打印（用的就是第 5 步的 `Display`）；`Err(WeatherError::CityNotFound(city))` 是城市没找到，报错并退出；`Err(e)` 是别的错误，也是报错并退出。

> **📖 名词解释**
> - **`eprintln!` 和 `println!`**：都是往屏幕上打印文字，只是走的两路不同：前者走“标准错误输出”，专给报错用；后者走“标准输出”。

### 第 7 步：测试

```rust
// 放在 src/weather.rs 里，或者 tests/weather_test.rs 里
#[cfg(test)]
mod tests {
    use super::*;

    fn sample_api_response() -> ApiResponse {
        serde_json::from_str(r#"{
            "main": {"temp": 12.3, "humidity": 82},
            "weather": [{"description": "overcast clouds", "icon": "04d"}],
            "wind": {"speed": 5.4},
            "name": "Seattle"
        }"#).unwrap()
    }

    #[test]
    fn api_response_to_weather_report() {
        let report = WeatherReport::from(sample_api_response());
        assert_eq!(report.city, "Seattle");
        assert!((report.temp_celsius - 12.3).abs() < 0.01);
        assert_eq!(report.description, "overcast clouds");
    }

    #[test]
    fn display_format_includes_icon() {
        let report = WeatherReport {
            city: "Test".into(),
            temp_celsius: 20.0,
            description: "clear sky".into(),
            humidity: 50,
            wind_speed: 3.0,
        };
        let output = format!("{report}");
        assert!(output.contains("☀️"));
        assert!(output.contains("20°C"));
    }

    #[test]
    fn empty_weather_array_defaults_to_unknown() {
        let json = r#"{
            "main": {"temp": 0.0, "humidity": 0},
            "weather": [],
            "wind": {"speed": 0.0},
            "name": "Nowhere"
        }"#;
        let api: ApiResponse = serde_json::from_str(json).unwrap();
        let report = WeatherReport::from(api);
        assert_eq!(report.description, "Unknown");
    }
}
```

这段测试可以放在 `src/weather.rs` 的末尾，也可以单独放进 `tests/weather_test.rs`（第一行注释说的）。开头两行是固定写法：`#[cfg(test)]` 表示“这段代码只在跑测试的时候才编译”，`mod tests { ... }` 把测试包在一个小模块里。`use super::*;` 的意思是“把外面一层的东西全拿进来用”。

- `sample_api_response()`：一个帮忙造测试数据的小函数。`r#"{ ... }"#` 是原始字符串（raw string），里面的双引号不用转义；`serde_json::from_str(...)` 把这段 JSON 文字拆包成 `ApiResponse`。末尾的 `.unwrap()` 的意思是“我确定这里一定成功，万一失败，程序就直接报错停下”。
- 三个带 `#[test]` 的函数就是三个测试，跑 `cargo test` 时会自动执行：
  - `api_response_to_weather_report`（从 API 回复变成天气报告）：检查城市名是 `"Seattle"`、天气描述是 `"overcast clouds"`、气温接近 12.3（小数可能带一点点误差，所以不直接比“相等”，而是看差值是不是小于 0.01）。
  - `display_format_includes_icon`（显示格式里带着图标）：把一份天气为 `"clear sky"` 的报告格式化成文字，检查里面出现了 ☀️ 和 `20°C`。
  - `empty_weather_array_defaults_to_unknown`（天气列表为空时，默认填“Unknown”）：`"weather": []` 是一个空列表，检查抄出来的描述是 `"Unknown"`，正好验证了第 2 步 `unwrap_or_else` 那一步。

---

### 最终的文件布局

```
weather-cli/
├── Cargo.toml
├── src/
│   ├── main.rs        # CLI entry point (clap)
│   ├── lib.rs         # Module declarations
│   ├── client.rs      # HTTP client (reqwest + tokio)
│   ├── weather.rs     # Data types + From impl + tests
│   ├── display.rs     # Display formatting
│   └── error.rs       # WeatherError + Result alias
└── tests/
    └── integration.rs # Integration tests
```

行尾 `#` 后面的英文说的是每个文件是干什么的：

- `Cargo.toml`：包的配置和依赖。
- `src/main.rs`：命令行程序的入口，用 `clap` 解析参数。
- `src/lib.rs`：模块声明。
- `src/client.rs`：HTTP 客户端（`reqwest` + `tokio`）。
- `src/weather.rs`：数据类型、`From` 的实现和测试。
- `src/display.rs`：显示格式。
- `src/error.rs`：`WeatherError` 和 `Result` 别名。
- `tests/integration.rs`：集成测试。

对照一下 C# 版的目录结构：
```
WeatherCli/
├── WeatherCli.csproj
├── Program.cs
├── Services/
│   └── WeatherClient.cs
├── Models/
│   ├── ApiResponse.cs
│   └── WeatherReport.cs
└── Tests/
    └── WeatherTests.cs
```

**Rust 版的结构和它非常像。** 主要的区别有这几条：
- 用 `mod` 声明，而不是命名空间（namespace）
- 用 `Result<T, E>`，而不是异常（exception）
- 用 `From` trait，而不是 AutoMapper
- 明明白白写出 `#[tokio::main]`，而不是用语言自带的异步运行时

### 附加内容：集成测试的起步代码

新建文件 `tests/integration.rs`，用它来测试公开 API，而且不用真的去连服务器：
```rust
// tests/integration.rs
use weather_cli::weather::WeatherReport;

#[test]
fn weather_report_display_roundtrip() {
    let report = WeatherReport {
        city: "Seattle".into(),
        temp_celsius: 12.3,
        description: "overcast clouds".into(),
        humidity: 82,
        wind_speed: 5.4,
    };

    let output = format!("{report}");
    assert!(output.contains("Seattle"));
    assert!(output.contains("12°C"));
    assert!(output.contains("82%"));
}
```

用 `cargo test` 来运行。`src/` 里的测试（`#[cfg(test)]` 模块）和 `tests/` 里的测试（集成测试），Rust 都会自动找到，不用你配置。也不需要配置任何测试框架——对比一下在 C# 里搭 xUnit 或 NUnit 要做的事。

> **📖 名词解释**
> - **集成测试（integration test）**：把几个部分连在一起，从外面检查它们配合得对不对。单元测试一次只查一个零件，集成测试查的是“装起来以后能不能用”。
> - **公开 API**：一个库亮在外头、给外人用的那一部分，也就是别人能调用的函数、类型等。`tests/` 文件夹里的测试是当成库的“外人”来写的，只能用到库公开出来的东西，所以这叫测试公开 API。
> - **起步代码（stub）**：一段已经能跑、但只开了个头的代码，剩下的留给你接着写。

---

### 进阶挑战

程序跑通以后，试试下面这些，把技能再往深处练一练：

1. **加上缓存（caching）** —— 把上一次 API 的回复存进一个文件。程序一启动，先看看这份存下来的回复是不是还不到 10 分钟；是的话，就跳过 HTTP 请求，直接用它。这一条练的是 `std::fs`、`serde_json::to_writer` 和 `SystemTime`。

2. **一次查多个城市** —— 让程序接受 `--city "Seattle,Portland,Vancouver"` 这样的写法，用 `tokio::join!` 同时去取这几个城市的天气。这一条练的是并发的异步。

3. **加一个 `--format json` 选项** —— 用 `serde_json::to_string_pretty` 把报告输出成 JSON，而不是给人看的文字。这一条练的是按条件选择输出格式，还有 `Serialize`。

4. **写一个集成测试** —— 新建 `tests/integration.rs`，用一个靠 `wiremock` 搭的模拟 HTTP 服务器，测试整个流程。这一条练的是第 14-1 章讲过的 `tests/` 目录的写法。

> **📖 名词解释**
> - **缓存（caching）**：把得过一次的结果存起来，下次先用存着的，省得再跑一趟。就像早上问过一次天气，把答案记在纸上；十分钟内再有人问，看纸就行。
> - **`std::fs` 和 `SystemTime`**：标准库里读写文件和看系统时钟的部分（fs 是 file system，文件系统）。后者用来算“存下来的回复已经过了多久”。
> - **`Serialize`、`serde_json::to_writer`、`serde_json::to_string_pretty`**：`Serialize` 是 `serde` 的“打包”清单，和拆包的 `Deserialize` 正好相反；`to_writer` 把打包好的 JSON 写进你给的地方（比如一个文件）；`to_string_pretty` 把它变成带缩进和换行的文字。
> - **`tokio::join!`**：等列出来的几个 Future 都做完再往下走，相当于 C# 的 `Task.WhenAll`（第 13-1 章讲过）。
> - **选项（flag）**：命令行里用 `--` 开头的参数，比如 `--city` 和 `--format json`。
> - **模拟服务器（mock server）和 `wiremock`**：测试时顶替真服务器上场的假服务器，`wiremock` 是搭这种假 HTTP 服务器的 crate。第 14-1 章讲过模拟对象（mock）。

***
