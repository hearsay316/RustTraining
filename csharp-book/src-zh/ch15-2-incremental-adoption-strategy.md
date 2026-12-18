## 逐步采用 Rust 的策略 {#incremental-adoption-strategy}

> **你将学到什么：** 一种分阶段的办法，让一家用 C#/.NET 的公司（组织）一步一步把 Rust 用起来——
> 先做学习练习（第 1–4 周），再替换性能关键的组件（第 5–8 周），
> 最后用 Rust 写新的微服务（第 9–12 周），并附上一份具体的团队上手时间表。
>
> **难度：** 🟡 中级

这一章讲的是：一个团队怎样一步一步用上 Rust，而不是一下子全部推倒重来。先认一个新词：**逐步采用（incremental adoption）**。意思是：不把原来的 C# 代码一次全改写成 Rust，而是分成几个阶段，一小步一小步地换。这一章先把这条路分成三个阶段，每个阶段四个星期；最后再给一份按月份排的团队上手时间表。

先打个比方。

> **💡 生活比喻**
> 把公司里那套用 C#/.NET 写的系统，想成一家天天营业的餐馆，后厨的灶具全是旧的。现在想换上新灶具（Rust）。可是餐馆不能关门几个月，把后厨一次拆光重装，因为客人明天还要来吃饭。稳妥的办法是分三步走：
>
> 1. 先让厨师拿新灶具练手，试做几道小菜。
> 2. 挑那几道最费时间、最影响上菜速度的菜，改用新灶具来做。
> 3. 餐馆以后新开的窗口，一开始就用新灶具。
>
> 对应到程序里：营业中的餐馆，是公司里已经在跑的系统；练手的小菜，是第 1 阶段（学习和试验）；最费时间的菜，是性能关键的组件，把它们改用新灶具做，是第 2 阶段；新开的窗口，是从零写起的新服务，也就是第 3 阶段（新的微服务）。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **逐步采用（incremental adoption）**：把一件大改动切成几个小阶段，一步接一步地做，而不是一次全改完。
> - **分阶段的办法（phased approach）**：先定好几个先后有序的阶段，做完一个再做下一个。这一章是三个阶段，每个阶段四个星期。
> - **组织（organization）**：这里指一家公司，或者公司里的开发团队。书里说的“C#/.NET 组织”，就是平时用 C# 和 .NET 写软件的公司或团队。
> - **性能关键的（performance-critical）**：速度快慢特别要紧的那部分代码。它一慢，整个程序就跟着慢。
> - **组件（component）**：一个大程序里可以单独拿出来看、单独更换的一块，比如“负责处理图片”的那一块。
> - **微服务（microservice）**：一个大软件拆出来的一小块程序。它自己单独运行，专门只干一件事，比如负责登录、负责处理图片。它和其他小块之间，通过网络互相联系。

### 第 1 阶段：学习和试验（第 1-4 周）

第 1 阶段先从命令行工具和小工具入手，目的是学习和试验。下面这个例子是一个日志文件分析器。

> **💡 生活比喻**
> 这个程序像一个帮你数词的小助手。你交给它一篇文章，再告诉它“我只要前几名”。它把文章一个词一个词拆开，每看到一个词，就在账本上给这个词记一笔。最后按次数从多到少排好队，把排在最前面的几名报给你。
>
> 对应到程序里：文章是 `file` 指定的那个文件；“要前几名”是 `top`，不填就是 10；账本是 `HashMap`；排队是排序；报给你的名单，就是最后打印出来的那几行。

```rust
// 从命令行工具和小工具入手
// 例子：日志文件分析器
use std::fs;
use std::collections::HashMap;
use clap::Parser;

#[derive(Parser)]
#[command(author, version, about)]
struct Args {
    #[arg(short, long)]
    file: String,
    
    #[arg(short, long, default_value = "10")]
    top: usize,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    
    let content = fs::read_to_string(&args.file)?;
    let mut word_count = HashMap::new();
    
    for line in content.lines() {
        for word in line.split_whitespace() {
            let word = word.to_lowercase();
            *word_count.entry(word).or_insert(0) += 1;
        }
    }
    
    let mut sorted: Vec<_> = word_count.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1));
    
    for (word, count) in sorted.into_iter().take(args.top) {
        println!("{}: {}", word, count);
    }
    
    Ok(())
}
```

这个程序做的事，用大白话讲是这样的：

1. `Args` 像一张登记表，只有两栏：`file`（要读哪个文件）和 `top`（要看前几名，不填就是 10）。`Args::parse()` 让 `clap` 这个库去读你在命令行里敲的参数，把它们填进表里。上面那行 `#[command(author, version, about)]` 是说：作者、版本号、程序简介这几项，按惯例从项目的 `Cargo.toml` 里读来。
2. `fs::read_to_string` 把整个文件读进来，变成一大段文字。
3. 中间两层 `for` 循环负责数数。先把文字一行一行地看过去，再把每一行按空格拆成一个个单词，统一换成小写。每看到一个单词，就在 `HashMap` 这本账上给它记一笔，记的是“这个单词出现了几次”。
4. 最后把账本变成一张列表，按出现次数从多到少排好，打印出最前面的 `top` 个，每个写成“单词: 次数”的样子。

> **📖 名词解释**
> - **命令行工具（command-line tool，简称 CLI 工具）**：在命令行窗口里运行的小程序。你敲一行命令、给它几个参数，它替你办一件事，比如整理一个文件。
> - **日志文件（log file）**：程序运行时顺手记下来的“流水账”。出了问题，翻一翻它，就知道当时发生了什么。
> - **`clap`**：第 2 章讲过的库，专门帮你读取命令行参数，作用相当于 C# 的 `System.CommandLine`。`#[derive(Parser)]` 和 `#[arg(...)]` 是写给它的说明：照 `Args` 这张登记表来读。
> - **`HashMap`**：一本账，左边写“键”（这里是单词），右边写“值”（这里是出现的次数）。想查哪个词出现了几次，很快就能查到。
> - **`Box<dyn std::error::Error>`**：一个“什么错误都装得下”的盒子，`main` 拿它当失败时交回去的东西。代码里的 `?` 的意思是：“这一步要是失败了，就把错误交回去。”

### 第 2 阶段：替换性能关键的组件（第 5-8 周）

第 2 阶段要做的事是：把最吃 CPU 的数据处理换成 Rust 来写。下面这个例子是一个处理图片的微服务。

> **💡 生活比喻**
> 把这个微服务想成一家冲印店的窗口。顾客把照片和要求单一起递进去。要求单上写着要做什么（`operation`）：模糊一下，变成黑白，还是改大小。有的活还要写清楚细节（`parameters`），比如模糊到什么程度、改成多宽多高。店员照单处理，最后把新照片和一张写着“用时多久”的小票一起交给顾客。
>
> 对应到程序里：窗口是地址 `/process`；顾客递进来的照片和要求单，是一段 JSON 数据，进了程序就变成 `ProcessingRequest`；店员干活，是 `process_image` 这个函数；交回去的新照片和“用时多久”的小票，是 `ProcessingResponse` 里的 `processed_image` 和 `processing_time_ms`。

```rust
// 替换 CPU 密集型的数据处理
// 例子：图片处理微服务
use image::{DynamicImage, ImageBuffer, Rgb};
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use warp::Filter;

#[derive(Serialize, Deserialize)]
struct ProcessingRequest {
    image_data: Vec<u8>,
    operation: String,
    parameters: serde_json::Value,
}

#[derive(Serialize)]
struct ProcessingResponse {
    processed_image: Vec<u8>,
    processing_time_ms: u64,
}

async fn process_image(request: ProcessingRequest) -> Result<ProcessingResponse, Box<dyn std::error::Error + Send + Sync>> {
    let start = std::time::Instant::now();
    
    let img = image::load_from_memory(&request.image_data)?;
    
    let processed = match request.operation.as_str() {
        "blur" => {
            let radius = request.parameters["radius"].as_f64().unwrap_or(2.0) as f32;
            img.blur(radius)
        }
        "grayscale" => img.grayscale(),
        "resize" => {
            let width = request.parameters["width"].as_u64().unwrap_or(100) as u32;
            let height = request.parameters["height"].as_u64().unwrap_or(100) as u32;
            img.resize(width, height, image::imageops::FilterType::Lanczos3)
        }
        _ => return Err("Unknown operation".into()),
    };
    
    let mut buffer = Vec::new();
    processed.write_to(&mut std::io::Cursor::new(&mut buffer), image::ImageOutputFormat::Png)?;
    
    Ok(ProcessingResponse {
        processed_image: buffer,
        processing_time_ms: start.elapsed().as_millis() as u64,
    })
}

#[tokio::main]
async fn main() {
    let process_route = warp::path("process")
        .and(warp::post())
        .and(warp::body::json())
        .and_then(|req: ProcessingRequest| async move {
            match process_image(req).await {
                Ok(response) => Ok(warp::reply::json(&response)),
                Err(e) => Err(warp::reject::custom(ProcessingError(e.to_string()))),
            }
        });

    warp::serve(process_route)
        .run(([127, 0, 0, 1], 3030))
        .await;
}

#[derive(Debug)]
struct ProcessingError(String);
impl warp::reject::Reject for ProcessingError {}
```

照着代码走一遍：

1. `ProcessingRequest` 是顾客递进来的要求单，有三栏：`image_data` 是照片本身（一长串字节），`operation` 是要做的操作，`parameters` 是操作要用到的参数。`#[derive(Serialize, Deserialize)]` 让 `serde` 能在 Rust 数据和 JSON 文字之间来回转换。
2. `process_image` 一上来先记下开始时间，再把那一长串字节还原成图片。
3. 中间的 `match` 看要求的是哪种操作，一共三种。`"blur"` 是模糊，模糊的程度叫 `radius`，没写就按 2.0 算。`"grayscale"` 是变成黑白。`"resize"` 是改大小，新的宽和高分别叫 `width` 和 `height`，没写就各按 100 算。要是要求的是别的操作，函数就返回错误 `Unknown operation`，意思是“不认识这个操作”。
4. 处理好的图片再存成 PNG 格式，装进 `processed_image`。`processing_time_ms` 记的是这一趟一共用了多少毫秒（ms，一毫秒是千分之一秒）。
5. `main` 里的 `warp::serve(...)` 把这个服务开起来，守在本机地址 `127.0.0.1` 的 3030 号端口上。只有发到 `/process` 这个地址、方式是 POST 的请求，才会被处理。处理出了错，错误会被包成 `ProcessingError` 交回去。

> **📖 名词解释**
> - **CPU 密集型（CPU-intensive）**：主要由 CPU（电脑里负责计算的芯片）埋头苦算的任务，处理图片就是这一种。这类任务快不快，主要看 CPU 算得快不快。
> - **字节（byte）和 `Vec<u8>`**：字节是电脑里存放信息的基本小包。一张照片在程序里，就是很长的一串字节；`Vec<u8>` 就是“一列装着字节的格子”。
> - **`serde` 和 JSON**：JSON 是一种用文字写数据的固定格式，人和程序都容易读。`serde` 是打包和拆包的工具：把 Rust 里的数据打包成 JSON 文字，叫**序列化**（`Serialize`）；把 JSON 文字拆包还原成 Rust 数据，叫**反序列化**（`Deserialize`）。`serde_json::Value` 是“什么 JSON 内容都装得下”的类型。
> - **`image`**：读写图片、处理图片的库。模糊、变黑白、改大小，用的都是它。
> - **`tokio` 和 `#[tokio::main]`**：`tokio` 是异步运行时，也就是“催单的服务台”，负责推动异步任务往前走（第 13 章讲过）。`#[tokio::main]` 的意思是：让 `main` 也能写成异步函数（`async fn`），背后由 `tokio` 来推动。
> - **`warp`**：一个用来写网络服务的库。`warp::path("process")` 挑出地址是 `/process` 的请求，`warp::post()` 只接 POST 方式的请求，`warp::body::json()` 把请求里带着的 JSON 读成 `ProcessingRequest`。
> - **请求、地址和 POST**：别的程序想请这个服务办事，就发来一个**请求**（request）。地址说明“找的是哪个窗口”，比如 `/process`。POST 是发请求的一种方式，意思是“我把一包数据发给你，请你处理”。
> - **`127.0.0.1` 和端口（port）**：`127.0.0.1` 是“本机”的地址，只有同一台电脑上的程序找得到它。端口像门牌号：一台电脑上有很多程序在等请求，请求靠 3030 这样的端口号，才知道该找哪一个。

### 第 3 阶段：新的微服务（第 9-12 周）

第 3 阶段：需要新写一个服务的时候，直接用 Rust 从零开始写。下面这个例子是一个身份验证服务。

> **💡 生活比喻**
> 把身份验证服务想成酒店前台。客人报上邮箱和密码，前台翻登记簿核对。核对无误，前台用制卡机给他做一张门卡。卡上写着两样东西：这是哪位客人的卡，什么时候过期。制卡机里插着酒店专用的钥匙，做出来的卡，别人没有这把钥匙就仿造不出来。以后客人不用再报邮箱和密码，出示这张卡就行。
>
> 对应到程序里：客人报上的邮箱和密码，是 `LoginRequest`；登记簿是数据库里的 `users` 表；门卡是 `token`；卡上的两样东西，是 `Claims` 里的 `sub`（哪位用户）和 `exp`（过期时间）；制卡机里的专用钥匙，是 `jwt_secret`。

```rust
// 用 Rust 从零搭建新的服务
// 例子：身份验证服务
use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use jsonwebtoken::{encode, decode, Header, Validation, EncodingKey, DecodingKey};
use serde::{Deserialize, Serialize};
use sqlx::{Pool, Postgres};
use uuid::Uuid;
use bcrypt::{hash, verify, DEFAULT_COST};

#[derive(Clone)]
struct AppState {
    db: Pool<Postgres>,
    jwt_secret: String,
}

#[derive(Serialize, Deserialize)]
struct Claims {
    sub: String,
    exp: usize,
}

#[derive(Deserialize)]
struct LoginRequest {
    email: String,
    password: String,
}

#[derive(Serialize)]
struct LoginResponse {
    token: String,
    user_id: Uuid,
}

async fn login(
    State(state): State<AppState>,
    Json(request): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, StatusCode> {
    // 注意：sqlx::query!() 是编译期检查的，它要求 DATABASE_URL
    // 在编译期间指向一个真实运行的数据库。想在运行时才检查查询，
    // 就改用 sqlx::query() 或 sqlx::query_as()。
    let user = sqlx::query!(
        "SELECT id, password_hash FROM users WHERE email = $1",
        request.email
    )
    .fetch_optional(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let user = user.ok_or(StatusCode::UNAUTHORIZED)?;

    if !verify(&request.password, &user.password_hash)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
    {
        return Err(StatusCode::UNAUTHORIZED);
    }

    let claims = Claims {
        sub: user.id.to_string(),
        exp: (chrono::Utc::now() + chrono::Duration::hours(24)).timestamp() as usize,
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(state.jwt_secret.as_ref()),
    )
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(LoginResponse {
        token,
        user_id: user.id,
    }))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let database_url = std::env::var("DATABASE_URL")?;
    let jwt_secret = std::env::var("JWT_SECRET")?;
    
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(20)
        .connect(&database_url)
        .await?;

    let app_state = AppState {
        db: pool,
        jwt_secret,
    };

    let app = Router::new()
        .route("/login", post(login))
        .with_state(app_state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    axum::serve(listener, app).await?;
    
    Ok(())
}
```

照着代码走一遍：

1. `main` 先从环境变量里读出两样东西：`DATABASE_URL`（数据库在哪里）和 `JWT_SECRET`（给令牌签名用的密钥）。接着连上数据库，建一个连接池，`.max_connections(20)` 规定池子里最多有 20 个连接。
2. `Router::new().route("/login", post(login))` 立下规矩：“发到 `/login` 地址的 POST 请求，交给 `login` 函数处理。”最后服务守在 3000 号端口上，等人来登录。
3. `login` 先拿邮箱去数据库的 `users` 表里查这个人，取出他的 `id` 和 `password_hash`（密码的哈希值）。查不到，回一个 401。
4. 查到了，就用 `bcrypt` 的 `verify` 核对密码。对不上，回 401。
5. 核对无误，写一张“门卡”：`Claims` 里的 `sub` 写用户 id，`exp` 写过期时间，也就是从现在起过 24 小时的那个时刻。然后用密钥给门卡签名，做成 `token`。
6. 最后把 `token` 和 `user_id` 一起交回去。中途哪一步自己出了错，就回一个 500。

代码里那条注释讲的是“什么时候检查 SQL”。带 `!` 的 `sqlx::query!()` 是宏（第 12 章讲过）。两种写法的差别在于检查的时机：带 `!` 的，在做饭前看菜谱的时候（编译期）就把 SQL 对照数据库核对一遍；不带 `!` 的，等到真正开火炒菜（运行时）才核对。越早发现错越好改，所以带 `!` 的写法把关更早；代价就是注释里说的那一条：编译的时候，旁边得连着一个真的在运行的数据库。

> **📖 名词解释**
> - **身份验证（authentication）**：确认“你确实是你说的那个人”。最常见的办法是登录：报上邮箱和密码，对上了才放行。
> - **令牌（token）和 JWT**：令牌是登录成功后发给你的一张“通行证”，以后每次来出示它就行，不用回回重报密码。JWT 的全称是 JSON Web Token，是这里用的令牌格式：里面写着几条信息，还用一把密钥签了签名。拿着同一把密钥的人，可以核对这张令牌是不是自家发的、有没有被改过。
> - **声明（claim）**：令牌里写的那几条信息。`sub` 是 subject（关于谁）的缩写，代码里写的是用户 id；`exp` 是 expiration（过期时间）的缩写。
> - **哈希（hash）**：用一种单向的办法，把密码搅成一串看不出原文的乱码。bcrypt 是这里用的哈希算法，`hash` 用来算出哈希值，`verify` 用来核对：把用户输入的密码再算一遍，看和存着的哈希值对不对得上。数据库里存的是哈希值（`password_hash`），不是密码本身。
> - **数据库和 `Postgres`**：数据库是专门存放和查找资料的地方。`Postgres`（全名 PostgreSQL）是一种常用的数据库。
> - **连接池（connection pool）**：事先准备好、可以反复使用的一批数据库连接，大家轮流用，用完还回去。
> - **环境变量（environment variable）**：操作系统替程序记着的一些“便签”，程序运行时自己去读。`DATABASE_URL` 和 `JWT_SECRET` 就是这样交给程序的。
> - **状态码（status code）**：服务回答请求时附带的一个数字，用来说明结果。`401`（`UNAUTHORIZED`）的意思是“身份没对上”；`500`（`INTERNAL_SERVER_ERROR`）的意思是“服务内部出错了”。
> - **`axum`、`jsonwebtoken`、`bcrypt`、`uuid`、`chrono`**：这段代码用到的几个库。`axum` 用来写网络服务，和上一阶段的 `warp` 是同类；`jsonwebtoken` 用来制作和核对 JWT；`bcrypt` 用来给密码算哈希值；`uuid` 用来生成全局唯一标识符（UUID），它是一个几乎不会重复的编号，这里拿来当用户的 id；`chrono` 用来处理日期和时间。
> - **`sqlx`**：Rust 里用来操作数据库的库。本书前面把它和 C# 的 Entity Framework 对应起来。

***

## 团队上手时间表

> **💡 生活比喻**
> 这份时间表像一份学游泳的计划。第 1 个月在浅水区练基本动作，这叫打基础；第 2 个月到深一点的水里，把动作连起来用，这叫实际应用；第 3 个月起才真正下水去游，这叫接入正式环境。之后教练也不走，一直在池边看着你、帮你纠正动作，这就是“评审和带教”。
>
> 对应到程序里：练基本动作，是学语法、所有权、错误处理这些规矩；把动作连起来用，是学 trait、泛型、异步这些进阶内容；真正下水去游，是到真实项目里干活；教练在池边看，是代码评审、结对编程和知识分享。

时间表上的周数，正好和前面三个阶段对得上：第 1-4 周是第 1 阶段，第 5-8 周是第 2 阶段，第 9-12 周是第 3 阶段。

### 第 1 个月：打基础

**第 1-2 周：语法和所有权**
- Rust 和 C# 在基本语法上的差别
- 弄懂所有权、借用和生命周期
- 小练习：命令行工具、文件处理

**第 3-4 周：错误处理和类型**
- `Result<T, E>` 和异常的对比
- `Option<T>` 和可空类型的对比
- 模式匹配和穷尽检查

**推荐的练习：**

```rust
// 第 1-2 周：文件处理器
fn process_log_file(path: &str) -> Result<Vec<String>, std::io::Error> {
    let content = std::fs::read_to_string(path)?;
    let errors: Vec<String> = content
        .lines()
        .filter(|line| line.contains("ERROR"))
        .map(|line| line.to_string())
        .collect();
    Ok(errors)
}

// 第 3-4 周：带错误处理的 JSON 处理器
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, Debug)]
struct LogEntry {
    timestamp: String,
    level: String,
    message: String,
}

fn parse_log_entries(json_str: &str) -> Result<Vec<LogEntry>, Box<dyn std::error::Error>> {
    let entries: Vec<LogEntry> = serde_json::from_str(json_str)?;
    Ok(entries)
}
```

第一个练习 `process_log_file`：给它一个文件的路径，它把文件读进来，一行一行地看，只留下含着 `ERROR` 这个词的行，再把这些行收在一起交回来。第二个练习 `parse_log_entries`：给它一段 JSON 文字，它按 `LogEntry` 这张表，把每一条拆包还原出来。`LogEntry` 有三栏：`timestamp`（什么时候）、`level`（什么等级）、`message`（写了什么）。这两个函数都可能失败，所以返回值都是 `Result`。

> **📖 名词解释**
> - **语法（syntax）**：一门语言里“句子该怎么写”的规矩：关键字怎么拼，括号放哪里，一行要不要用分号收尾。
> - **所有权、借用和生命周期（ownership / borrowing / lifetime）**：第 7 章的主角。每个值都有唯一的主人，这是所有权；向主人借来用一用，这是借用，很多人可以同时只读借，同一时刻只能有一个人可写借；生命周期是给“借用关系能维持多久”做的标记。
> - **异常（exception）**：C# 里报告出错的办法：抛出一个错误对象，由某个 `catch` 块接住。Rust 不抛异常，而是用 `Result<T, E>` 当返回值：`Ok` 是成功，`Err` 是失败。
> - **可空类型（nullable type）**：C# 里可以等于 `null`（“什么都没有”）的类型。Rust 用 `Option<T>` 表达“可能有，也可能没有”：有就是 `Some`，没有就是 `None`。
> - **模式匹配（pattern matching）和穷尽检查（exhaustive checking）**：用 `match` 把各种情况一种一种列出来，这是模式匹配；编译器替你核对有没有漏掉哪种情况，这是穷尽检查。漏了，编译就不过。

### 第 2 个月：实际应用

**第 5-6 周：trait 和泛型**
- trait 系统和接口的对比
- 泛型约束和约束边界
- 常见的写法套路和地道写法

**第 7-8 周：异步编程和并发**
- `async`/`await` 的相同点和不同点
- 用通道来通信
- 线程安全保证

> **💡 生活比喻**
> 下面第二个项目像一个办公室在派跑腿。老板（这个函数）手里有一叠地址（`urls`），每张地址派一个跑腿（用 `tokio::spawn` 开出的异步任务）各自去取材料，不用等前一个回来再派下一个。派完以后，老板按名单一个一个地等他们回来交差。

**推荐的项目：**

```rust
// 第 5-6 周：泛型数据处理器
trait DataProcessor<T> {
    type Output;
    type Error;
    
    fn process(&self, data: T) -> Result<Self::Output, Self::Error>;
}

struct JsonProcessor;

impl DataProcessor<&str> for JsonProcessor {
    type Output = serde_json::Value;
    type Error = serde_json::Error;
    
    fn process(&self, data: &str) -> Result<Self::Output, Self::Error> {
        serde_json::from_str(data)
    }
}

// 第 7-8 周：异步网络客户端
async fn fetch_and_process_data(urls: Vec<&str>) -> Result<(), Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();
    
    let tasks: Vec<_> = urls
        .into_iter()
        .map(|url| {
            let client = client.clone();
            tokio::spawn(async move {
                let response = client.get(url).send().await?;
                let text = response.text().await?;
                println!("Fetched {} bytes from {}", text.len(), url);
                Ok::<(), reqwest::Error>(())
            })
        })
        .collect();
    
    for task in tasks {
        task.await??;
    }
    
    Ok(())
}
```

第一个项目先定义了一个叫 `DataProcessor` 的 trait。它像一张“会处理数据”的能力清单：谁来照着做，谁就先填上两个空，`Output` 是处理后交出什么，`Error` 是出错时交出什么；再写好自己的 `process` 方法。`JsonProcessor` 就是照着做的一个：给它一段文字（`&str`），它把这段 JSON 拆包还原成 `serde_json::Value`。

第二个项目 `fetch_and_process_data` 是一个异步的网络客户端。客户端（client）就是“发请求的那一方”。给它一串网址，它给每个网址派一个异步任务，让这些任务去把网页取回来，每取回一个就打印一行“从某个网址取到了多少字节”。派完以后，函数再一个一个地等这些任务交差。哪一个失败了，就把它的错误交回去。

> **📖 名词解释**
> - **接口（interface）**：C# 里规定“会做哪些事”的清单。Rust 的 trait 是它的近亲：trait 是能力清单，一个类型实现了某个 trait，就说明它会做清单上的事。
> - **泛型约束和约束边界（constraint / bound）**：给泛型代码加的条件。泛型像带空格的模板，约束就是写在空格旁边的规定：“填进来的类型必须会做这些事。”
> - **写法套路和地道写法（patterns / idioms）**：写法套路是大家反复使用的成熟写法；地道写法是其中 Rust 行家一眼就认为“对味”的那一种。
> - **`async`/`await`（异步）**：第 13 章讲过。发起一件事（比如等网络回话）以后，不站在原地干等，等有结果了再回来处理。Rust 和 C# 都有这两个关键字，写法很像，规矩并不完全一样。
> - **通道（channel）**：快递传送带，一头送，一头收。几条流水线（线程）之间靠它递消息。
> - **线程安全（thread safety）**：几个工人（线程）同时干活，也不会互相踩脚、把数据弄乱。Rust 的很多线程安全保证，是编译器在编译期就查出来的。

### 第 3 个月起：接入正式环境

**第 9-12 周：真正动手做项目**
- 挑一个不关键的组件来重写
- 实现全面的错误处理
- 加上日志、指标和测试
- 性能分析和优化

**持续进行：团队评审和带教**
- 代码评审，重点看写法地不地道
- 结对编程活动
- 知识分享活动

> **📖 名词解释**
> - **正式环境（production）**：真正给用户使用的那套系统。它出了问题，用户马上就能感觉到，所以往里加东西要格外小心。
> - **不关键的组件（non-critical component）**：就算它出点毛病，整个系统也不会跟着停摆的那一块。
> - **日志、指标和测试（logging / metrics / testing）**：日志是程序运行时顺手记下的流水账；指标是用数字记下的运行情况，比如一分钟处理了多少个请求；测试是事先写好的检查题，每次改动以后再跑一遍，看程序还对不对。
> - **性能分析（profiling）和优化（optimization）**：性能分析是用工具量一量，程序把时间花在了哪几段代码上；优化是把量出来的慢处改快。
> - **代码评审（code review）**：代码合进来之前，请同事先读一遍、提意见。
> - **结对编程（pair programming）**：两个人共用一台电脑，一个敲键盘，一个在旁边看、出主意，过一会儿再交换。
> - **带教（mentoring）**：会的人带着不会的人学，随时答疑、纠正。
> - **知识分享（knowledge sharing）**：开个会，让大家把学到的东西讲给同事听。

***
