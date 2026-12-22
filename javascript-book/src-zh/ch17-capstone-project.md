## 综合大项目：做一个短链接服务

> **你将学到什么：** 怎样用 axum 搭建并测试一个完整的 Web 服务：一个带 serde 的 `Link` 结构体，一个实现了 `IntoResponse` 的 `ApiError` 枚举，类型为 `Arc<Mutex<HashMap<String, Link>>>` 的共享状态，接收 `State`、`Json` 和 `Path` 提取器的处理函数，base62 写法的短码，以及用 `tower::ServiceExt::oneshot` 写的测试。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **短链接服务（URL shortener）**：一个一直运行的程序。你给它一条很长的网址，它还你一个只有几个字符的短码；以后有人访问这个短码，它就把人带到长网址去，顺便记一笔“有人来过”。
> - **Web 服务（web service）**：一种一直运行的程序，别人发来请求，它就回一个答案。发请求的一方（比如浏览器）叫**客户端**，回答请求的一方叫**服务端**；Web 服务就是在服务端运行的那种程序。
> - **请求 / 响应（request / response）**：客户端发给服务端的一条消息，和服务端回给它的那条消息。两边写信的规矩叫 **HTTP**，比如每条响应开头都带着一个状态码。
> - **接口（API）**：一个程序对外开放的几条“可以来问的路”，每一条叫一个**端点**（endpoint）。本章的服务有三个端点：新建一条链接、跳转、查统计。
> - **路由（route）**：一条“什么样的请求交给哪个处理函数”的规矩。所有路由列成一张分工表，管这张表的东西叫**路由器**（router）。
> - **处理函数（handler）**：专门回答某个端点请求的函数。
> - **状态码（status code）**：响应开头的一个三位数，一眼能看出结果：`200` 是“成功”，`201` 是“建好了”，`404` 是“没找到”。
> - **重定向（redirect）**：服务端不直接给内容，只回一句“你要的在另一个地址”，客户端就自动再去访问那个地址。
> - **JSON**：一种用纯文字写数据的通用格式，人和程序都容易读，比如 `{"id":"0","visits":3}`。
> - **axum**：Rust 的一个 crate（包），专门用来写 Web 服务。
> - **结构体（struct）**：把几项相关的数据打包在一起的自定义类型。本章用 `Link` 表示一条链接。
> - **枚举（enum）**：“多选一”的盒子，一个值只能是列出来的几种情况之一。本章用 `ApiError` 列出可能出的错。
> - **trait**：能力清单，规定“会做哪些事”。`IntoResponse` 是 axum 的一个 trait，意思是“能变成一条 HTTP 响应”。
> - **serde**：Rust 的一个 crate，负责在结构体和 JSON 之间来回转换。
> - **共享状态（shared state）**：所有处理函数共用的那份数据，这里是存放链接的**存储**（store）。`Arc` 让几个线程共用一件东西，`Mutex` 是一间一次只能进一个人的房间。
> - **提取器（extractor）**：写在处理函数参数位置上的东西。axum 看到它，就从请求里取出对应的一样东西填进去。
> - **base62**：六十二进制，一种用 62 个字符（`0`–`9`、`a`–`z`、`A`–`Z`）写数字的办法，这里用来生成短码。
> - **测试（test）**：一段自动检查代码有没有做对的小程序。`tower::ServiceExt::oneshot` 是测试里用来“把一条请求直接交给路由器”的工具。

这是全书的最后一章，前面学过的东西这里几乎全用上了。你要做一个短链接服务：它把一条长网址存起来，配一个短码；有人访问这个短码，它就让浏览器跳到那条长网址去，同时数一数这种事发生了多少次。它开放三个端点：`POST /links` 新建一条链接，`GET /{id}` 重定向到这条链接，`GET /stats/{id}` 把这条链接连同访问次数一起返回。我们先看用 Express 写的版本，再一步一步用 Rust 和 axum 重做一遍，最后加上测试。

### Express 版本

> **📖 名词解释**（JavaScript 一边的词汇）
> - **Express**：JavaScript 里一个很常用的包，专门用来写 Web 服务。它运行在 **Node.js** 上，Node.js 是让 JavaScript 不用浏览器也能运行的程序，常用来写服务端。
> - **ES 模块**：JavaScript 文件的一种写法，文件里可以用 `import` 引入别的包。文件名以 `.mjs` 结尾，Node 就按 ES 模块处理它。
> - **方法（method）**：请求里写着“想干什么”的那个词。`GET` 是“给我看一样东西”，`POST` 是“收下我交给你的东西”。
> - **路径（path）**：请求里写着“要哪一样”的那部分，比如网址 `http://127.0.0.1:3000/stats/0` 里的 `/stats/0`。
> - **请求头 / 正文（header / body）**：请求的信封和信纸。请求头写的是说明（比如正文是什么格式），正文是真正附带的数据。响应也有自己的“信封”，叫**响应头**（response header）。
> - **端口（port）**：一台电脑上门牌号一样的编号。一个服务在某个端口上等着，客户端找对了端口才连得上。`127.0.0.1` 是一个特殊的地址，代表“你自己这台电脑”。
> - **监听（listen）**：服务在端口上等着别人来连接，这就叫监听。

先打个比方。

> **💡 生活比喻**
> 把 Web 服务想成一家餐厅的前台。客人（客户端，比如浏览器）递上一张点单（请求）：上面写着想做的事（方法），和要的是哪一样（路径，比如 `/links`）。前台有一张分工表（路由器管的那张表），按“方法加路径”把点单交给对应的工作人员（处理函数）。工作人员做完，递回去一份东西（响应），上面贴着一个三位数的回执号（状态码）：`200` 表示“好了，给你”，`404` 表示“没有这样东西”。有时前台不递东西，只在回执上写一句“您要的在另一条街那家店”（`Location` 响应头），客人就自己再跑一趟，这就叫重定向。
>
> 对应到程序里：点单是请求；分工表是路由器管的那张表，表上每一条是一个路由；工作人员是处理函数；递回去的东西是响应；回执号是状态码；“在另一条街那家店”是重定向响应里的 `Location` 响应头。

下面是 JavaScript 开发者写这个服务的完整代码。把它存成 `server.mjs`（Node 把 `.mjs` 结尾的文件当作 ES 模块），先运行 `npm install express`（npm 是 JavaScript 的包管理器，这条命令把 Express 装进当前项目），再运行 `node server.mjs`。Rust 版本由同样的几部分组成：一个存储（存放链接的表）、一个生成短码的函数、一个检查目标网址的函数，以及每个端点各一个处理函数。

```js
// JavaScript —— 用 Express 写的整个服务
import express from "express";

const app = express();
app.use(express.json());                // 把 JSON 格式的请求正文解析进 req.body
const links = new Map();                // 短码 → { id, target, visits }
let counter = 0;
const isHttpUrl = (text) => /^https?:\/\/[^/]/.test(text);   // 先是 "http://" 或 "https://"，后面还得跟一个主机名
const ALPHABET = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
function encode(number) {              // 0 → "0", 61 → "Z", 62 → "10"（箭头左边是编号，右边是得到的短码）
  let code = "";
  do {
    code = ALPHABET[number % 62] + code;
    number = Math.floor(number / 62);
  } while (number > 0);
  return code;
}

app.post("/links", (req, res) => {
  const { target } = req.body ?? {};   // 没发 JSON 正文时，在 Express 5 里 req.body 是 undefined
  if (typeof target !== "string" || !isHttpUrl(target)) {
    return res.status(400).json({ error: "target must be an http or https URL" });
  }
  const link = { id: encode(counter++), target, visits: 0 };
  links.set(link.id, link);
  res.status(201).json(link);
});

app.get("/:id", (req, res) => {
  const link = links.get(req.params.id);
  if (!link) return res.status(404).json({ error: "no such link" });
  link.visits += 1;
  res.redirect(307, link.target);
});

app.get("/stats/:id", (req, res) => {
  const link = links.get(req.params.id);
  if (!link) return res.status(404).json({ error: "no such link" });
  res.json(link);
});

app.listen(3000, () => console.log("listening on port 3000"));
```

上面这段 JavaScript 代码做的事：`import` 把 Express 这个包拿进来，相当于 Rust 的 `use`。`express()` 创建一个应用，`express.json()` 让它能把 JSON 格式的请求正文解析成 `req.body`（`req` 是收到的请求，`res` 是要发回去的响应）。`new Map()` 建了一张表 `links`，相当于 Rust 的 `HashMap`；`counter` 是一个计数器。`isHttpUrl` 是一个箭头函数（`=>` 前面是参数，后面是函数体），它用一个正则表达式（一种描述“文字该长什么样”的记法）检查一个字符串：是不是以 `http://` 或 `https://` 开头，后面紧跟着的不是斜杠，也就是还写了个主机名（网址里双斜杠后面那一段，比如 `www.rust-lang.org`）。`encode` 把一个编号换成短码：`number % 62` 是除以 62 的余数，用它从 `ALPHABET` 里挑一个字符；`Math.floor` 是向下取整；`do { … } while (…)` 先做一遍再判断要不要继续，所以编号 0 也会得到一个字符。

下面是三个处理函数，由 `app.post` 和 `app.get` 登记到路由表里。第一个负责 `POST /links`：`const { target } = …` 是解构，意思是从 `req.body` 这个对象里把 `target` 这一项拿出来；`?? {}` 的意思是“左边是 undefined（这里没有值），就改用右边的空对象”。`target` 不是字符串，或者不是 http 网址，就回 `400` 和一句错误信息；否则用计数器生成短码（`counter++` 是先用计数器的值，再把它加一），把 `{ id, target, visits: 0 }` 存进表里，回 `201` 和这条链接。第二个负责 `GET` 加上一个短码：路径里的 `:id` 表示“这一段写什么都行”，取出来的值放在 `req.params.id` 里。表里找不到就回 `404`；找得到就把访问次数加一，再回 `307`，让浏览器跳到长网址。第三个负责查统计，只读不改，把这条链接原样回给客户端。最后 `app.listen(3000, …)` 让服务在 3000 端口上开始监听。

Node 在一个线程（第 13 章讲过：程序里一条独立干活的流水线）上运行所有处理函数，而这几个处理函数里都没有 `await`，所以 `links` 和 `counter` 就是两个普通变量：在你写的两行代码之间，没有别的代码能插进来改它们。`express.json()` 把请求的正文解析成 `req.body`；正文不是合法的 JSON 时，它会自己回一个 `400`。`res.redirect(307, link.target)` 让浏览器接着去访问长网址，用的状态码是 307，意思是“临时重定向”（Temporary Redirect）。

### 你已经学过的东西

| Rust 版本里的部分 | 讲过的章节 |
|---|---|
| `Link` 和 `CreateLink`，带 `#[derive(Serialize)]` 和 `#[derive(Deserialize)]` | [第 5 章 — 数据结构和集合](ch05-data-structures-and-collections.md)、[第 15.1 章 — JS 开发者必备的 crate](ch15-1-essential-crates-for-javascript-developers.md) |
| `ApiError`、`Result`、`?`、`thiserror` | [第 6 章 — 枚举与模式匹配](ch06-enums-and-pattern-matching.md)、[第 9 章 — 错误处理](ch09-error-handling.md) |
| `Arc<Mutex<HashMap<String, Link>>>` | [第 5 章 — 数据结构和集合](ch05-data-structures-and-collections.md)、[第 13 章 — 并发](ch13-concurrency.md) |
| `async fn`、`.await`、`#[tokio::main]` | [第 13.1 章 — 异步编程：Promise 与 Future](ch13-1-promises-vs-futures.md) |
| `#[test]`、`#[tokio::test]`、`#[cfg(test)]` | [第 14.1 章 — 测试](ch14-1-testing.md) |

***

## 用 Rust 把它做出来

> **📖 名词解释**
> - **数据模型（data model）**：程序里用来表示一样东西的类型，比如“一条链接有哪几项数据”。
> - **对象字面量（object literal）**：JavaScript 里现写出来的一个对象，像 `{ id: "0", visits: 0 }` 这样，用花括号把内容直接写出来。
> - **序列化 / 反序列化（serialize / deserialize）**：把东西打包成文字（这里是 JSON），方便发送和保存；拆包还原。
> - **`#[derive(…)]`（派生宏）**：写在类型上方的一个标注，意思是“编译器，请替我把这部分代码写出来”。
> - **`cargo add`**：往 `Cargo.toml` 里加一个依赖的命令。
> - **features**：一个 crate 里可以单独打开的功能。`--features full` 是“全部打开”；`--features derive`、`--features util` 是只打开名字叫 `derive`、`util` 的那一项。

### 第 1 步：创建项目

```bash
$ cargo new url-shortener
$ cd url-shortener
$ cargo add axum
$ cargo add tokio --features full
$ cargo add serde --features derive
$ cargo add serde_json
$ cargo add thiserror
$ cargo add --dev tower --features util
```

`tower` 只有测试才用得到，所以加上 `--dev`，它就被写进 `[dev-dependencies]`，相当于 npm 里的 `devDependencies`（登记只在开发和测试时才用的包；第 8.1 章讲过）。`cargo add` 会把每个 crate 当前完整的版本号写进文件；下面的文件列出的是同样的依赖，只是换成了较短的写法。`Cargo.lock` 负责把版本钉死在精确的那一个上。

```toml
[package]
name = "url-shortener"
version = "0.1.0"
edition = "2024"

[dependencies]
axum = "0.8"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "2"
tokio = { version = "1", features = ["full"] }

[dev-dependencies]
tower = { version = "0.5", features = ["util"] }
```

### 第 2 步：数据模型

在 Express 里，一条链接就是一个现写的对象（对象字面量），它长什么样只由代码本身记录，没有别的地方写着。在 Rust 里，你把这个形状写一次，编译器就替你检查每一个用到它的地方。下面这段代码还定义了错误类型，也就是可能出错的两种情况，以及每一种怎样变成一条 HTTP 响应；另外还有 `encode`，它把计数器写成六十二进制的短码，用的字符是 `0`–`9`、`a`–`z` 和 `A`–`Z`，和 Express 版本一样。

> **💡 生活比喻**
> 短码像排队时拿到的号码牌，只是牌上的“数字”不用十种符号，而用六十二种。十进制是一位上先写 0 到 9，写满了就进一位；六十二进制是一位上先写 0 到 9，再写 a 到 z，再写 A 到 Z，六十二个都用满了才进一位。所以编号 61 的牌子写成 `Z`，编号 62 的写成 `10`。
>
> 对应到程序里：号码牌是 `encode` 算出来的短码；每一位用 `number % 62` 从 `ALPHABET` 里挑字符；算完一位把它去掉、轮到高一位，就是 `number /= 62`。

```rust
// Rust —— 数据模型：链接、错误和短码
use axum::{http::StatusCode, response::IntoResponse, Json};
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize)]
struct Link {
    id: String,
    target: String,
    visits: u64,
}

#[derive(Deserialize)]                 // 只要客户端发来的那一部分：id 和访问次数由我们自己来填
struct CreateLink {
    target: String,
}

#[derive(Debug, thiserror::Error)]      // Display 由 #[error] 里的文字提供（第 9 章）
enum ApiError {
    #[error("target must be an http or https URL")]
    InvalidUrl,
    #[error("no such link")]
    NotFound,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let status = match self {
            ApiError::InvalidUrl => StatusCode::BAD_REQUEST,
            ApiError::NotFound => StatusCode::NOT_FOUND,
        };
        let body = Json(serde_json::json!({ "error": self.to_string() }));
        (status, body).into_response()      // 一个状态码加一个正文，合成一条响应
    }
}

const ALPHABET: &str = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

fn encode(mut number: usize) -> String {
    let mut digits = Vec::new();
    loop {
        digits.push(ALPHABET.as_bytes()[number % 62] as char);   // 最后一位数，转成字符
        number /= 62;                                            // 把它去掉
        if number == 0 { break; }
    }
    digits.reverse();                      // 数位是最后一位先出来的，所以要倒过来
    digits.into_iter().collect()           // 把 Vec<char> 收集成一个 String（第 12 章讲过）
}

fn main() {
    let request: CreateLink = serde_json::from_str(r#"{"target":"https://www.rust-lang.org"}"#).unwrap();
    let link = Link { id: encode(12345), target: request.target, visits: 0 };
    println!("{}", serde_json::to_string(&link).unwrap());
    // {"id":"3d7","target":"https://www.rust-lang.org","visits":0}（上一行打印的结果）
    println!("{}", ApiError::InvalidUrl);                            // target must be an http or https URL（上一行打印的结果，意思是：目标必须是一个 http 或 https 网址）
    println!("{}", ApiError::NotFound.into_response().status());     // 404 Not Found（上一行打印的结果，也就是状态码 404）
}
```

- `Link` 是存储里存放、也是服务要发回去的东西；`#[derive(Serialize)]` 让 serde 能把它变成 JSON。`CreateLink` 是客户端可以发来的东西：只有 `target` 一项，因为 `id` 由服务来分配，`visits` 从零开始。`#[derive(Deserialize)]` 让 `serde_json::from_str` 能解析请求的正文：客户端多发的字段会被忽略，少了 `target` 则解析失败。
- `ApiError` 是一个枚举，每一种可能出的错对应一个变体（第 6 章讲过）。`thiserror` 替它实现了 `Display`（一个规定“怎么把这个值写成文字”的 trait），所以 `error.to_string()` 得到的就是它 `#[error]` 属性里写的那句话（第 9 章讲过）。
- `IntoResponse` 是 axum 的一个 trait，意思是“能变成一条 HTTP 响应”。处理函数可以返回任何实现了它的东西：`Json(value)` 会序列化成 JSON，`(StatusCode, body)` 会带上状态码，`Result<T, E>` 则用 `T` 来回答，或者用 `E` 生成的响应来回答（`E` 也要实现这个 trait）。所以返回 `Result<Json<Link>, ApiError>` 的处理函数不需要 `try`/`catch`（JavaScript 里把可能出错的代码包起来、出错时转去处理的写法）：`?` 替你选分支。
- `encode` 用 `number % 62` 取出最后一位，再用 `number /= 62` 把它去掉，所以数位是“最后一位先出来”的；`reverse` 和 `collect` 把它们变成一个 `String`（第 12 章讲过）。三个字符就够表示 62³ = 238,328 个短码。

### 第 3 步：完整的服务

> **📖 名词解释**
> - **`Router`（路由器）**：axum 里管分工表的东西，记着哪条路径配哪个处理函数。
> - **请求头（header）**：请求里附带的说明，一条一行。比如 `Content-Type: application/json` 的意思是“正文是 JSON 格式”。
> - **curl**：一个在终端里给服务端发请求的命令行工具。

> **💡 生活比喻**
> 整个服务只有一本登记簿，记着每个短码对应的长网址和访问次数，每个工作人员都要查它、往里写。为了不让两个人同时在同一行上乱写，登记簿放进一间一次只能进一个人的房间（`Mutex`）：进去先拿钥匙，出来再还。每个工作人员手里都有一个指向这间房的把手（`Arc`），大家指的是同一间房、同一本簿子。
>
> 对应到程序里：登记簿是存储里那张 `HashMap<String, Link>`；房间是 `Mutex`；把手是 `Arc`；`store.lock().unwrap()` 是拿钥匙进房间；处理函数用完以后，钥匙自动还回去。

现在把所有东西合到一个文件 `src/main.rs` 里；下面的讲解按这个文件的顺序来。文件末尾的 `mod tests` 属于第 4 步，因为 `cargo run` 根本不会编译它。

```rust
// Rust —— src/main.rs：完整的服务，测试放在文件末尾
use axum::{extract::{Path, State}, http::StatusCode, response::{IntoResponse, Redirect}, routing::{get, post}, Json, Router};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone, Serialize)]
struct Link {
    id: String,
    target: String,
    visits: u64,
}

#[derive(Deserialize)]
struct CreateLink {
    target: String,
}

#[derive(Debug, thiserror::Error)]
enum ApiError {
    #[error("target must be an http or https URL")]
    InvalidUrl,
    #[error("no such link")]
    NotFound,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let status = match self {
            ApiError::InvalidUrl => StatusCode::BAD_REQUEST,
            ApiError::NotFound => StatusCode::NOT_FOUND,
        };
        let body = Json(serde_json::json!({ "error": self.to_string() }));
        (status, body).into_response()
    }
}

const ALPHABET: &str = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

fn encode(mut number: usize) -> String {
    let mut digits = Vec::new();
    loop {
        digits.push(ALPHABET.as_bytes()[number % 62] as char);   // 最后一位数，转成字符
        number /= 62;                                            // 把它去掉
        if number == 0 { break; }
    }
    digits.reverse();                      // 数位是最后一位先出来的，所以要倒过来
    digits.into_iter().collect()           // 把 Vec<char> 收集成一个 String（第 12 章讲过）
}

fn validate(target: &str) -> Result<(), ApiError> {
    let after_scheme = target.strip_prefix("https://").or_else(|| target.strip_prefix("http://"));
    match after_scheme {
        Some(rest) if !rest.is_empty() && !rest.starts_with('/') => Ok(()),
        _ => Err(ApiError::InvalidUrl),
    }
}

type Store = Arc<Mutex<HashMap<String, Link>>>;

async fn create_link(State(store): State<Store>, Json(body): Json<CreateLink>) -> Result<(StatusCode, Json<Link>), ApiError> {
    validate(&body.target)?;
    let mut links = store.lock().unwrap();
    let id = encode(links.len());
    let link = Link { id: id.clone(), target: body.target, visits: 0 };
    links.insert(id, link.clone());
    // Ok(Json(link))                        // ❌ 和返回类型对不上：单独一个 Json 回答的是状态码 200
    Ok((StatusCode::CREATED, Json(link)))      // ✅ 状态码是回答的一部分
}

async fn redirect(State(store): State<Store>, Path(id): Path<String>) -> Result<Redirect, ApiError> {
    let mut links = store.lock().unwrap();
    let link = links.get_mut(&id).ok_or(ApiError::NotFound)?;
    link.visits += 1;
    Ok(Redirect::temporary(&link.target))
}

async fn stats(State(store): State<Store>, Path(id): Path<String>) -> Result<Json<Link>, ApiError> {
    let links = store.lock().unwrap();
    let link = links.get(&id).ok_or(ApiError::NotFound)?;
    Ok(Json(link.clone()))
}

fn app() -> Router {
    let store = Arc::new(Mutex::new(HashMap::new()));
    Router::new()
        .route("/links", post(create_link))
        .route("/{id}", get(redirect))
        .route("/stats/{id}", get(stats))
        .with_state(store)
}

#[tokio::main]
async fn main() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("listening on http://127.0.0.1:3000");
    axum::serve(listener, app()).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;                 // 把 `oneshot` 引进来

    async fn body_of(response: axum::response::Response) -> String {
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    #[test]
    fn base62_counts_like_a_number_system() {
        assert_eq!(encode(0), "0");
        assert_eq!(encode(61), "Z");
        assert_eq!(encode(62), "10");
        assert_eq!(encode(12345), "3d7");
    }

    #[tokio::test]
    async fn create_redirect_and_stats() {
        let app = app();
        let request = Request::builder()
            .method("POST")
            .uri("/links")
            .header("content-type", "application/json")
            .body(Body::from(r#"{"target":"https://www.rust-lang.org"}"#))
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);
        assert_eq!(body_of(response).await, r#"{"id":"0","target":"https://www.rust-lang.org","visits":0}"#);

        let request = Request::builder().uri("/0").body(Body::empty()).unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::TEMPORARY_REDIRECT);
        assert_eq!(response.headers()["location"], "https://www.rust-lang.org");

        let request = Request::builder().uri("/stats/0").body(Body::empty()).unwrap();
        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(body_of(response).await, r#"{"id":"0","target":"https://www.rust-lang.org","visits":1}"#);
    }

    #[tokio::test]
    async fn errors_carry_a_status_and_a_message() {
        let request = Request::builder().uri("/nope").body(Body::empty()).unwrap();
        let response = app().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert_eq!(body_of(response).await, r#"{"error":"no such link"}"#);

        let request = Request::builder().method("POST").uri("/links").header("content-type", "application/json")
            .body(Body::from(r#"{"target":"not a url"}"#)).unwrap();
        let response = app().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        assert_eq!(body_of(response).await, r#"{"error":"target must be an http or https URL"}"#);
    }
}
```

**存储**：axum 可能在几个线程上同时运行处理函数，所以一张共用的表要用第 13 章讲过的 `Arc<Mutex<T>>` 写法：`Arc` 让每个处理函数都拿到指向同一张表的一个把手，`Mutex` 是一间一次只能进一个人的房间，保证同一时刻只有一个处理函数能动这张表；`type Store = …` 是给整个类型起的类型别名。没有哪个处理函数会在拿着锁的时候 `.await`，所以用标准库里普通的 `Mutex` 就对了；`lock()` 只有在某个处理函数拿着锁的时候崩溃（panic）以后才会返回 `Err`，所以才敢直接写 `unwrap()`。

**处理函数**：处理函数的参数叫**提取器**（extractor）：每一个都从请求里取出一样东西。`State(store)` 是交给路由器的那个 `Arc` 的一份副本。复制一个 `Arc`，得到的是第二个把手，不是把表复制一遍。`Json(body)` 把正文当作 `CreateLink` 来解析；它必须是最后一个参数，因为它要读完整个正文。`Path(id)` 是路径里 `{id}` 那一部分。正文没法用的时候，`Json` 提取器会自己回答：缺少 `Content-Type: application/json` 这个请求头时回 `415`，正文不是合法的 JSON 时回 `400`，JSON 和 `CreateLink` 对不上时回 `422`。可以这么记：`415` 是“点单不是我们收的格式”，`400` 是“格式对，可是写得乱七八糟读不懂”，`422` 是“读得懂，可是和表格对不上（比如少了必填的一栏）”。

- `validate` 和 Express 版本里的 `isHttpUrl` 是同一个小检查；真正上线的服务会去解析这个目标网址，在 Node 里用 `new URL`，在 Rust 里用 `url` 这个 crate。
- `create_link` 调用 `validate(&body.target)?`：检查失败时，`?` 返回 `ApiError::InvalidUrl`，处理函数就此停下。`links.len()` 是到目前为止的链接数，也就正好是下一个短码的编号。表拥有自己那一份链接，而回答还需要另一份，所以要 `link.clone()`。要想回 `201` 而不是 `200`，就返回这一对：`(StatusCode::CREATED, Json(link))`。
- `redirect` 调用 `get_mut`，它把链接借出来供修改，并返回一个 `Option`；`ok_or` 把 `None` 变成 `ApiError::NotFound`，`?` 再把这个错误返回出去。`Redirect::temporary` 回答时带上状态码 307 和 `Location` 响应头，就像 `res.redirect(307, …)`。axum 的另外两个重定向是 `Redirect::to`（303）和 `Redirect::permanent`（308）。`stats` 是它的只读孪生兄弟：`get` 把链接借出来，而 `Json` 发出去的东西必须归它自己所有，所以要把链接从表里复制一份出来。

**路由器和 `main`**：`Router::new().route(path, method(handler))` 就是 axum 版的 `app.get` 和 `app.post`：`post(create_link)` 给 `POST` 请求登记一个处理函数，`get(redirect)` 给 `GET` 请求登记一个。在 axum 0.8 里，路径参数写成 `{id}`：`/{id}` 能匹配 `/0`，而 `/stats/0` 有两段路径，只会匹配 `/stats/{id}`。`with_state(store)` 把存储交给路由器；`app()` 写成一个函数，是为了让每个测试都从一张空表开始。`main` 是 `async` 的，因为 `TcpListener::bind` 和 `axum::serve` 都是：`bind` 打开 3000 端口，`serve` 不停地回答请求，直到你按 Ctrl+C（同时按 Ctrl 键和 C 键）停掉它。

用 `cargo run` 启动它（它会打印 `listening on http://127.0.0.1:3000`），让它一直运行，再开第二个终端来试试这个服务（响应头省略了一部分）：

```bash
$ curl -i -X POST http://127.0.0.1:3000/links -H "content-type: application/json" -d '{"target":"https://www.rust-lang.org"}'
HTTP/1.1 201 Created
{"id":"0","target":"https://www.rust-lang.org","visits":0}
$ curl -i http://127.0.0.1:3000/0
HTTP/1.1 307 Temporary Redirect
location: https://www.rust-lang.org
$ curl http://127.0.0.1:3000/stats/0
{"id":"0","target":"https://www.rust-lang.org","visits":1}
```

`curl` 的几个选项：`-i` 让它把响应头也打印出来，`-X POST` 指定用 `POST` 方法，`-H` 加一条请求头，`-d` 后面跟的就是请求正文。三次请求，依次是：新建链接，得到 `201`；访问 `/0`，得到 `307` 和长网址；查 `/stats/0`，访问次数变成了 1。

### 第 4 步：测试

> **📖 名词解释**
> - **单元测试（unit test）**：只检查一个小函数的测试，比如这里检查 `encode` 算得对不对。
> - **`oneshot`**：tower 提供的一个方法，名字的意思是“只做一次”：把一条请求交给服务，拿回响应，不打开端口，也不走网络。

> **💡 生活比喻**
> 想知道前台的分工表灵不灵，不一定要真的开门营业。把一张写好的点单直接塞到前台手里，看它递回来什么，就知道了。每试一次都要一张新的分工表吗？不用。分工表可以复印，复印件背后连着的还是同一本登记簿。
>
> 对应到程序里：不开门营业，就是不开端口、不连网络；塞过去的点单是 `Request::builder()` 造出来的请求；递回来的东西是响应；复印分工表是 `app.clone()`；“连着的还是同一本登记簿”，是因为复制路由器时只复制了里面的 `Arc`。

`src/main.rs` 末尾那个带 `#[cfg(test)]` 的模块 `tests`，只有 `cargo test` 才会编译它（第 14.1 章讲过）；`use super::*` 把同一个文件里上面写过的所有东西都引进来。里面有一个针对 `encode` 的单元测试，和两个把请求发进路由器的测试：

- `tower::ServiceExt::oneshot` 接收一个路由器和一条请求，交回响应，不用打开端口，也不用网络连接。axum 本身就是建在 `tower` 之上的，所以路由器可以这样用；那行 `use` 把 `oneshot` 引进来。`oneshot` 按值接收路由器（路由器被它拿走），所以每次请求之前要先复制一份路由器。这些副本共用同一个存储，因为被复制的只有里面那个 `Arc`。
- `Request::builder()` 描述一条请求，方式就像 JavaScript 里 `fetch`（一个发请求用的函数）的选项对象：方法、路径、请求头、正文。`Body::from("…")` 是 `POST` 请求的正文；`Body::empty()` 是 `GET` 请求的正文。
- `oneshot` 是 `async` 的，所以这两个测试用 `#[tokio::test]`，而不是 `#[test]`。`body_of` 用 `axum::body::to_bytes` 读出响应的正文（第二个参数是最多读多少字节），再把它变成 `String`，这样 `assert_eq!` 就能拿它和 JSON 比较。

```bash
$ cargo test
running 3 tests
test tests::base62_counts_like_a_number_system ... ok
test tests::create_redirect_and_stats ... ok
test tests::errors_carry_a_status_and_a_message ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

每个测试后面跟着 `ok`，最后一行的 `3 passed` 表示三个测试全部通过。

***

## 接下来往哪儿走

做好的项目就是第 2 章讲过的那种布局，只有一个源文件：`Cargo.toml`、`Cargo.lock` 和 `src/main.rs`。这个服务是故意做得很小的。下面是一些把它继续做下去的点子：

- **服务停下时把链接留住**：也给 `Link` 加上 `#[derive(Deserialize)]`，服务停下时用 `serde_json::to_string_pretty` 把表写成文字，再用 `serde_json::from_str` 读回来。
- **让客户端自己选短码**：在 `CreateLink` 里把 `id` 设成 `Option<String>`（第 6 章讲过），再加一个变体 `ApiError::Taken`，用状态码 409 回答。
- **加上 `DELETE /links/{id}`**：用 `axum::routing::delete` 来做。这样 `links.len()` 就不再是生成新短码的安全来源了，因为删掉一条链接会让这个数变小；改成自己单独维护一个计数器。
- **加上中间件、数据库或者前端**：`tower` 的层（layer，`Router::layer`）就是 Express 叫做中间件（middleware）的东西；数据库可以取代 `HashMap`；用 WebAssembly 写的前端（第 14 章讲过）可以来调用这个接口。

这本书开头你写的是 `console.log("Hello, world!")`，结尾你做出了一个带测试的 Web 服务。给数据建模、定义错误、共享状态、通过路由器测试：开始做下一个服务时，还是这同样的四步。

> 📌 **另请参阅：** [第 15 章 — 迁移模式和案例研究](ch15-migration-patterns-and-case-studies.md) 把一条 Express 路由改写成 axum 的处理函数；[第 15.1 章 — JS 开发者必备的 crate](ch15-1-essential-crates-for-javascript-developers.md) 更深入地讲 serde 和 axum。axum 的文档里还有很多例子，地址是 https://docs.rs/axum。

***
