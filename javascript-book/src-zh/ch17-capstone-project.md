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

这一章是全书的大总结，前面学过的东西这里几乎全用上了。你要做一个短链接服务：它把一条长网址存起来，配一个短码；有人访问这个短码，它就让浏览器跳到那条长网址去，同时数一数这种事发生了多少次。它开放三个端点：`POST /links` 新建一条链接，`GET /{id}` 重定向到这条链接，`GET /stats/{id}` 把这条链接连同访问次数一起返回。我们先看用 Express 写的版本，再一步一步用 Rust 和 axum 重做一遍，最后加上测试。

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
> - **`#[derive(…)]`（派生宏）**：写在类型上方的一个属性，意思是“编译器，请替我把这部分代码写出来”。
> - **`cargo add`**：往 `Cargo.toml` 里加一个依赖的命令。
> - **features**：一个 crate 里可以单独打开的功能。`--features derive`、`--features util` 是只打开名字叫 `derive`、`util` 的那一项；`--features full` 打开的是 tokio 里名字叫 `full` 的那一项，它的意思是“tokio 的功能全部打开”。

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

想先看它跑起来的样子：把 `src/main.rs` 里原来的内容全部删掉，粘进下面这一整块，运行 `cargo run`。末尾 `main` 里三行 `println!` 打印的结果，写在注释里。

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

### 解码：把短码变回编号

`encode` 是把编号写成短码。反过来，把短码读回编号，叫**解码**（decode）。它像读一个多位数：看到 `10`，先读到 1，心里记下 1；再读到 0，把心里的数乘以进制（这里是 62）、加上 0，得 62。解码还能帮你认短码：访问 `/a-` 这样的地址时，短码是客户端想写什么就写什么的，照样会进到处理函数；用 `decode` 读一遍，就知道里面有没有不该有的字符（本章最后“接下来往哪儿走”里的第二个点子用得上它）。先看 JavaScript 的写法。

```js
// JavaScript —— 把短码变回编号
const ALPHABET = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";   // 和 server.mjs 里的同一个字母表；这里再写一遍，这一段才能单独运行

function decode(code) {
  let number = 0;
  for (const ch of code) {                  // 一个字符一个字符地走
    number = number * 62 + ALPHABET.indexOf(ch);
  }
  return number;
}

for (const code of ["0", "Z", "10", "3d7", "1000"]) {
  console.log(code, "→", decode(code));
}
console.log(decode("a-"));                   // 619 —— "-" 不在字母表里，却没有报错，答案悄悄错了
```

上面这段 JavaScript 代码做的事：`decode` 从 0 开始，用 `for (const ch of code)` 把短码一个字符一个字符地走一遍。每走到一个字符，就用 `ALPHABET.indexOf(ch)` 查出它在字母表里排第几（从 0 数起），再让 `number` 变成“原来的 62 倍，加上这个序号”。后面的循环打印出五个短码的编号。`indexOf` 有个坑：查不到时不报错，而是给 `-1`，于是 `"a-"` 被算成了 10 × 62 − 1 = 619，一个看着挺像样、其实不对的数。

Rust 的写法只在“查不到字符”这一处不同：不给 `-1`，而是明明白白地说“没有”。下面这一块用不到 axum，粘进 Rust Playground（简介里介绍过）也能运行。

```rust
// Rust —— 把短码变回编号
const ALPHABET: &str = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

fn decode(code: &str) -> Option<usize> {
    let mut number = 0;
    for ch in code.chars() {                      // 一个字符一个字符地走
        let digit = ALPHABET.find(ch)?;           // 字母表里没有这个字符：find 给 None，? 把 None 交出去（第 6.1 章）
        number = number * 62 + digit;
    }
    Some(number)
}

fn main() {
    for code in ["0", "Z", "10", "3d7", "1000"] {
        println!("{code} → {:?}", decode(code));  // 依次打印下面五行
    }
    // 0 → Some(0)
    // Z → Some(61)
    // 10 → Some(62)
    // 3d7 → Some(12345)
    // 1000 → Some(238328)
    println!("{:?}", decode("a-"));               // None
}
```

对照着看：

- JavaScript 的 `indexOf` 查不到时给 `-1`，后面的计算照旧往下做；Rust 的 `find` 查不到时给 `None`（第 6 章的 `Option`），`?` 立刻让函数返回 `None`（第 6.1 章讲过）。所以 `decode` 的返回类型是 `Option<usize>`：调用的人拿到 `None`，就没法把它当成数字接着算。
- `Some(0)`、`None` 是 `{:?}` 打印出来的样子（第 3 章讲过）。要取出里面的数字，用 `match` 或 `if let`（第 6 章）。
- 五行编号顺带回答了“每种长度的短码有几个”：一位短码从 `0` 到 `Z`，共 62 个；`10` 是第一个两位短码（编号 62）；`1000` 是第一个四位短码，编号是 62³ = 238,328。所以不超过三位的短码一共有 238,328 个，和第 2 步算的一样。
- `number * 62` 在短码特别长时会溢出（第 3 章讲过：调试构建里程序会 panic）。想稳当，先把 `let mut number = 0;` 改成 `let mut number = 0usize;`，再把那一行换成 `number = number.checked_mul(62)?.checked_add(digit)?;`：装不下时它们给 `None`，`?` 照样把它交出去。（要先写明 `usize`，是因为 `number` 还没参与过运算，编译器不知道它是哪种整数，也就找不到 `checked_mul` 这个方法。）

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

第一次做这个项目，把四步连起来的顺序是这样的：

1. 第 1 步的八条命令：建项目、进入项目目录、添加依赖。
2. 把 `src/main.rs` 里原来的内容全部删掉，粘进上面这一整块代码。注意第 2 步那一块是单独的演示，它自己也带一个 `fn main`；这一块才是完整的 `src/main.rs`，两块不能接在同一个文件里。
3. `cargo run`。第一次要把依赖都编译一遍，得等一会儿；编译完它打印 `listening on …`，然后光标停住不动，不回到命令提示符。这不是死机，是服务正在等着接请求。
4. 再开一个终端窗口发请求。`curl` 不需要在项目目录里运行，只有 `cargo` 命令需要在。
5. 回到第一个窗口按 Ctrl+C，服务才停下、回到命令提示符。以后每改一次代码，都要先这样停掉旧的服务，再 `cargo run`。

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

### 再加一个端点：访问最多的链接

三个端点都通了，再加第四个练手：`GET /top`，回访问次数最多的三条链接。它和前三个有两处不同：回答的是一个列表，而且要先排序。

> **💡 生活比喻**
> 老板要看一眼登记簿，排出访问最多的三条。工作人员进那间一次只能进一个人的房间，把登记簿上的每一行抄到自己的纸上，马上出来、还钥匙。排名是在他自己的桌子上做的，不占着房间。
>
> 对应到程序里：抄在纸上的名单是一个装着链接副本的列表；进房间、还钥匙是 `lock()` 和放开锁；在自己的桌子上排名是 `sort_by`。

先看 Express 版，把下面几行加进 `server.mjs`。放在哪儿有讲究：要放在 `app.get("/:id", …)` 那一段之前。Express 按登记的先后顺序找路由，`/:id` 登记在前面，`/top` 就会被当成一个短码，回 `404`。

```js
// JavaScript —— 再加一个端点：访问次数最多的三条链接
app.get("/top", (req, res) => {
  const top = [...links.values()]            // 把表里所有的链接摊开，装进一个数组
    .sort((a, b) => b.visits - a.visits)     // 访问次数多的排前面
    .slice(0, 3);                            // 只要前三个
  res.json(top);                             // 回一个 JSON 数组，状态码是 200
});
```

上面这段 JavaScript 代码做的事：`links.values()` 是表里所有的链接，前面的 `...` 是展开运算符（第 7 章见过），把它们摊开、装进一个新数组。`.slice(0, 3)` 取出前三个。

中间那一步 `.sort(…)` 给这个数组排序。括号里的箭头函数是排序规则：它每次拿到两个元素 `a` 和 `b`，回一个数；回正数，`a` 就排到 `b` 后面，回负数，`a` 就排在前面。所以 `b.visits - a.visits` 的意思就是“访问次数多的排前面”。最后 `res.json(top)` 把这个数组变成 JSON 回给客户端：三条链接的访问次数分别是 5、2、9 时，回的是 `[{"id":"2",…},{"id":"0",…},{"id":"1",…}]`。

Rust 版把同样的三步写进一个处理函数。下面这一块可以单独运行：`main` 先往表里放进三条链接，再直接调用处理函数，看它回什么。

```rust
// Rust —— 再加一个处理函数：访问次数最多的三条链接
use axum::{extract::State, Json};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone, Serialize)]
struct Link {
    id: String,
    target: String,
    visits: u64,
}

type Store = Arc<Mutex<HashMap<String, Link>>>;

async fn top(State(store): State<Store>) -> Json<Vec<Link>> {
    let mut all: Vec<Link> = store.lock().unwrap().values().cloned().collect();   // 上锁，把每条链接各复制一份；这一行结束时锁就放开了
    all.sort_by(|a, b| b.visits.cmp(&a.visits));                                 // 访问次数多的排前面
    // all.sort_by(|a, b| b.visits - a.visits);                                  // ❌ error[E0308]（类型对不上）：照抄 JavaScript 的写法编译不过，expected `Ordering`, found `u64`
    all.truncate(3);                                                             // 只要前三个
    Json(all)
}

#[tokio::main]
async fn main() {
    let mut links = HashMap::new();
    for (id, target, visits) in [
        ("0", "https://www.rust-lang.org", 5),
        ("1", "https://docs.rs", 2),
        ("2", "https://crates.io", 9),
    ] {
        links.insert(id.to_string(), Link { id: id.to_string(), target: target.to_string(), visits });
    }
    let Json(list) = top(State(Arc::new(Mutex::new(links)))).await;              // 处理函数就是普通的 async 函数，不开服务也能直接调用；左边的 Json(list) 把结果从包装里拆出来
    println!("{}", serde_json::to_string(&list).unwrap());
    // [{"id":"2","target":"https://crates.io","visits":9},{"id":"0","target":"https://www.rust-lang.org","visits":5},{"id":"1","target":"https://docs.rs","visits":2}]（上一行打印的结果）
}
```

对照着看：

- `[...links.values()]` 对应 `values().cloned().collect()`。Rust 的 `values()` 一次只交出一条链接，要用 `collect` 把它们收进一个 `Vec`（第 12 章）。表里的链接归表所有，不能搬走，所以 `cloned()` 先给每一条做一个副本。拿到的守卫（第 13 章）没有交给任何变量，这一行一结束它就被丢弃，锁就放开了。
- `.sort((a, b) => …)` 对应 `sort_by`。JavaScript 的排序规则回的是“数字的正负”；Rust 的 `sort_by` 要的是 `Ordering`，也就是比大小的三种结果：`Less`（小）、`Equal`（相等）、`Greater`（大）。数字自带的 `cmp` 方法给出的正是这三种之一，所以写成 `b.visits.cmp(&a.visits)`（第 12 章提过一句）。
- `.slice(0, 3)` 对应 `truncate(3)`：从第 4 个起全部丢掉。
- `Json<Vec<Link>>` 会变成一个 JSON 数组，和 `res.json(top)` 发出去的格式一样。

把它接进服务只要两处：只把 `top` 这一个函数抄进 `src/main.rs`（放在 `stats` 后面；`Link` 和 `Store` 你的文件里已经有了），再在 `app()` 里加一行 `.route("/top", get(top))`（axum 不看登记的先后：一字不差的路由 `/top` 比带参数的 `/{id}` 优先，这一行写在前写在后都行）。重新 `cargo run`，照前面的办法建两条链接（目标分别是 `https://www.rust-lang.org` 和 `https://docs.rs`），访问 `/0` 两次、`/1` 一次，然后：

```bash
$ curl http://127.0.0.1:3000/top
[{"id":"0","target":"https://www.rust-lang.org","visits":2},{"id":"1","target":"https://docs.rs","visits":1}]
```

排在前面的正是访问了两次的那条。表里的链接不到三条时，`truncate` 什么都不丢，有几条回几条。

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

每个测试后面跟着 `ok`，最后一行的 `3 passed` 表示三个测试全部通过。三个名字的先后顺序每次可能不一样，不用管。

### 常见错误

这一章的代码长，报错看起来也比前面几章吓人。跑不起来的时候，先对照下面三个。

**把第 2 步和第 3 步的代码拼在了一个文件里。** 两块代码各自带一个 `fn main`，也各自定义了 `Link`、`encode` 这些名字。拼在一起运行 `cargo run`，会一下子报出 11 个错，最后一个长这样：

```text
error[E0428]: the name `main` is defined multiple times
   --> src/main.rs:150:7
    |
 49 | fn main() {
    | --------- previous definition of the value `main` here
...
150 | async fn main() {
    |       ^^^^^^^^^ `main` redefined here
    |
    = note: `main` must be defined only once in the value namespace of this module

error: could not compile `url-shortener` (bin "url-shortener") due to 11 previous errors
```

行号是两块代码首尾相接、中间不空行时的，你的可能差一两行，不用管。只看两处：第一行的 `E0428`，意思是“同一个名字定义了两次”；横线和箭头标出来的两条注解，说的是“上一次定义在这里”“又定义了一次在这里”。别的 10 个错说的都是这件事，只是名字换成了 `ALPHABET`、`encode`、`Link` 等；其中 5 个的编号是 `E0252`，说的是两块代码里的 `use` 把同一个名字引进了两次。所以不用去改哪一行：回到上面“把四步连起来”的第 2 条，让 `src/main.rs` 里只留第 3 步那一整块。

**`Json` 没有放在最后一个参数上。** 把 `create_link` 的两个参数调换顺序，编译器报的是：

```text
error[E0277]: the trait bound `fn(Json<CreateLink>, State<Arc<_>>) -> _ {create_link}: Handler<_, _>` is not satisfied
   --> src/main.rs:87:31
    |
 87 |         .route("/links", post(create_link))
    |                          ---- ^^^^^^^^^^^ the trait `Handler<_, _>` is not implemented for fn item `fn(Json<CreateLink>, State<Arc<Mutex<_>>>) -> _ {create_link}`
    |                          |
    |                          required by a bound introduced by this call
    |
    = note: Consider using `#[axum::debug_handler]` to improve the error message
```

这段话确实难读，只看两处。箭头指着 `create_link`，出问题的就是它：`Handler` 是 axum 给“能当处理函数的函数”定的能力清单，这句话是说 `create_link` 现在不够格。报错里还把这个函数的参数表印了出来，`fn(Json<CreateLink>, State<Arc<_>>)`，`Json` 排在了前面。原因上面讲过：`Json` 要读完整个请求正文，所以必须是最后一个参数。把两个参数换回来就好了。

最后一行建议的 `#[axum::debug_handler]` 也真的有用，不过要先运行 `cargo add axum --features macros` 打开 axum 的 `macros` 功能，再把这一行单独写在 `create_link` 的上一行。这时排在最前面的那条报错会直说：`` `Json<_>` consumes the request body and thus must be the last argument to the handler function ``（`Json` 要用掉请求正文，所以必须是处理函数的最后一个参数）。

**上一个服务还没停，又运行了一次。** 第一个终端窗口里的服务还在跑，在第二个窗口里再 `cargo run`，程序一启动就崩溃（panic）：

```text
thread 'main' (13112) panicked at src/main.rs:95:74:
called `Result::unwrap()` on an `Err` value: Os { code: 10048, kind: AddrInUse, message: "通常每个套接字地址(协议/网络地址/端口)只允许使用一次。" }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

同一个端口不能有两个服务同时监听，`bind` 失败了，后面的 `unwrap()` 就让程序停下。行号随你的文件而变；`main` 后面括号里的数字是线程的编号，每次运行都不一样（有的 Rust 版本不印这个编号）；`code` 后面的数字和引号里那句系统消息随系统而变（上面是 Windows 的写法）。要认的是中间的 `AddrInUse`（地址已经被占用）。回到第一个窗口按 Ctrl+C 停掉旧的服务，再运行。

***

## 动手改一改

照着书把项目做出来，是第一遍。真正学会它要靠第二遍：改掉一块，再看测试和 `curl` 的结果是不是还跟你预料的一样。下面三个任务由易到难，只给提示，不给答案。每改完一处都做两件事：`cargo test` 还是 3 个 `ok`；`cargo run` 以后用 `curl` 试出新的行为。改动更大的两件事（保存到文件、删除短链）放在下一章。

### 任务 1：加一个“总览”端点

**要做成什么样**：新端点 `GET /stats` 回一张总表：`links` 是链接的总条数，`visits` 是所有链接的访问次数加在一起。比如建了两条链接、一共访问了 3 次以后，它回的是 `{"links":2,"visits":3}`。

**提示**：

1. 先试一下：现在访问 `/stats`，请求会落进 `/{id}` 这条路由，被当成短码 `stats`，回的是 `404` 和 `{"error":"no such link"}`。加好以后再试，答案应该变了。
2. 不用为它新定义结构体。错误响应里的 `serde_json::json!({ "error": … })` 就是“现写一个 JSON 对象”的办法，外面照样包一层 `Json(…)`；处理函数的返回类型写成 `Json<serde_json::Value>`，`Value` 的意思是“随便一个 JSON 值”。
3. 总条数是 `links.len()`。加总可以用 `for` 循环；也可以用第 12 章的迭代器：`values()` 一条一条交出链接，`map` 取出每条的 `visits`，`sum` 加起来。照第 12 章的写法，在 `let` 后面写明类型（`let visits: u64 = …;`），否则 `sum` 不知道该加成哪一种数字。
4. 别忘了在 `app()` 里登记：`.route("/stats", get(summary))`（处理函数的名字随你起）。它和 `/stats/{id}` 可以同时存在，路径一字不差的那条优先。

**怎样检查**：`curl http://127.0.0.1:3000/stats`。

### 任务 2：端口从命令行参数读取

**要做成什么样**：`cargo run` 还是监听 3000 端口；`cargo run -- 3001` 监听 3001 端口，并且打印的是 `listening on http://127.0.0.1:3001`。参数不是端口号时（比如 `cargo run -- abc`），打印一句看得懂的提示，然后正常退出，不要 panic。

**提示**：

1. 第 2 章用过 `std::env::args().nth(1)` 读第一个参数，它给的是 `Option<String>`：没给参数时是 `None`。
2. 把文字变成数字，用第 11 章讲过的 `parse`（这里是 `parse::<u16>()`），它给的是 `Result`。端口用 `u16`，因为端口最大是 65535。
3. `Option` 里套着 `Result`，“没给参数”和“给了但不是数字”要分开处理：`match` 嵌一层就够了（第 6 章）。
4. 监听地址不再是一个写死的字符串，改用 `format!` 拼出来；打印的那一行也要跟着变。
5. `cargo run -- 3001` 里的 `--` 是在告诉 Cargo：后面的 `3001` 是给程序的，不是给 Cargo 的（第 2 章讲过）。

**怎样检查**：分别用 `cargo run`、`cargo run -- 3001`、`cargo run -- abc` 各运行一次。换了端口以后，`curl` 的地址也要跟着改。

### 任务 3：同一个网址不重复建链接

**要做成什么样**：`POST /links` 收到的目标网址在表里已经有了时，不再新建一条，而是把已有的那条链接回给客户端。状态码也要跟着变：新建成功是 `201`，“已经有了”是 `200`（`StatusCode::OK`）。

**提示**：

1. 在 `create_link` 里、生成短码之前先查表。第 12 章的 `find` 正好合用：`links.values().find(|link| link.target == body.target)`，查到了给 `Some(…)`，查不到给 `None`。
2. 查到的那条链接是向表借来的（第 7 章），表里那一份不能搬走，所以回给客户端之前要先复制一份。
3. 查到了就提前 `return`，后面生成短码的代码不用动。
4. 原来的 3 个测试应该照样通过。再想一想：怎样在 `create_redirect_and_stats` 里多发一次同样的 `POST`，确认第二次拿到的是 `200`？（更多测试的写法在下一章。）

**怎样检查**：把同一条 `curl -i -X POST …` 命令连发两次：第一次回 `201`，第二次回 `200`，两次的 `"id"` 相同。再发一个没见过的目标网址，又是 `201`，而且短码是 `1`。

做完这三个，再去挑战下一节的点子。

***

## 接下来往哪儿走

做好的项目就是第 2 章讲过的那种布局，只有一个源文件：`Cargo.toml`、`Cargo.lock` 和 `src/main.rs`。这个服务是故意做得很小的。下面是一些把它继续做下去的点子：

- **服务停下时把链接留住**：也给 `Link` 加上 `#[derive(Deserialize)]`，服务停下时用 `serde_json::to_string_pretty` 把表写成文字，再用 `serde_json::from_str` 读回来。
- **让客户端自己选短码**：在 `CreateLink` 里把 `id` 设成 `Option<String>`（第 6 章讲过），再加一个变体 `ApiError::Taken`，用状态码 409 回答。
- **加上 `DELETE /links/{id}`**：用 `axum::routing::delete` 来做。这样 `links.len()` 就不再是生成新短码的安全来源了，因为删掉一条链接会让这个数变小；改成自己单独维护一个计数器。
- **加上中间件、数据库或者前端**：`tower` 的层（layer，`Router::layer`）就是 Express 叫做中间件（middleware）的东西；数据库可以取代 `HashMap`；用 WebAssembly 写的前端（第 14 章讲过）可以来调用这个接口。

这本书开头你写的是 `console.log("Hello, world!")`，结尾你做出了一个带测试的 Web 服务。给数据建模、定义错误、共享状态、通过路由器测试：开始做下一个服务时，还是这同样的四步。

> 📌 **另请参阅：** [第 15 章 — 迁移模式和案例研究](ch15-migration-patterns-and-case-studies.md) 把一条 Express 路由改写成 axum 的处理函数；[第 15.1 章 — JS 开发者必备的 crate](ch15-1-essential-crates-for-javascript-developers.md) 更深入地讲 serde 和 axum。axum 的文档里还有很多例子，地址是 https://docs.rs/axum。[第 17.1 章 — 毕业项目进阶：保存到文件、删除短链和更多测试](ch17-1-capstone-next-steps.md) 给这个服务加上保存到文件、删除短链和更多测试。

***
