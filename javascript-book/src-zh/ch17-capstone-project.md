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

### 进阶：把短码变回编号

第 2 步的 `encode` 是把编号写成短码：编号 62 变成 `10`。反过来，把短码读回编号，叫**解码**（decode）。解码像读一个多位数。读短码 `10`：先读到 1，心里记下 1；再读到 0，把心里的数乘以 62、加上 0，得 62。所以短码 `10` 解码出来是 62。`decode` 是一个帮我们检查短码的小工具，服务本身用不着它。想知道一个短码里有没有不该有的字符，就用它读一遍。先看 JavaScript 的写法，再对照 Rust 的。JavaScript 的版本有个坑：短码里混进了不该有的字符，它也发现不了。

用编辑器在 `url-shortener` 文件夹里新建一个文件，存成 `decode.mjs`。办法和第 14 章练习三一样：VS Code 里先点“文件”→“打开文件夹”，选中 `url-shortener`。再在左边资源管理器里右键点 `url-shortener` 这个文件夹名，选“新建文件”，打 `decode.mjs`，回车。把下面这段贴进去，按 Ctrl+S 保存。然后运行 `node decode.mjs`。命令在终端的提示符最后是 `url-shortener` 的时候打。停在别的文件夹里的话，先 `cd url-shortener`。屏幕上要是出现“`node` 不是内部或外部命令”，是 Node.js 没装好。第 2 章讲过怎么安装它，回到那一节照着做。

```js
// JavaScript —— 把短码变回编号
const ALPHABET = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
function decode(code) {
  let number = 0;
  for (const ch of code) {                  // 一个字符一个字符地走
    number = number * 62 + ALPHABET.indexOf(ch);
  }
  return number;
}
for (const code of ["0", "Z", "10", "3d7", "a-"]) {
  console.log(code, "→", decode(code));
}
```

上面这段 JavaScript 代码做的事：`decode`（解码）里的 `number` 从 0 开始。`for (const ch of code)` 把短码一个字符一个字符地走一遍。每走到一个字符，用 `ALPHABET.indexOf(ch)` 查出它在字母表里排第几，从 0 数起。再让 `number` 变成“原来的 62 倍，加上这个序号”。运行后依次打印：

```text
0 → 0
Z → 61
10 → 62
3d7 → 12345
a- → 619
```

`indexOf` 是“查序号”。它有个坑：查不到时不报错，而是给 `-1`。看最后一行。`a` 在字母表里排第 10，从 0 数起。`-` 根本不在字母表里，查出来是 `-1`。所以 `"a-"` 被算成了 10 × 62 + (−1) = 619。这个数看着挺像样，其实是错的，没有人提醒你。

Rust 的写法思路一样。只是“查不到字符”这件事，处理得不一样：不给 `-1`，而是明明白白地说“没有”。其余几处写法上的差别，下面逐行说。下面这一块用不到 axum。想运行它，有两个办法。一个是粘进 Rust Playground（简介里介绍过）。它的网址是 https://playground.rust-lang.org/ 。另一个是放进项目里：先把 `src/main.rs` 的内容另存一份，再把它全删掉，贴进这一块，运行 `cargo run`。看完把原来的内容贴回去。

```rust
// Rust —— 把短码变回编号
const ALPHABET: &str = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
fn decode(code: &str) -> Option<usize> {
    let mut number = 0;
    for ch in code.chars() {                          // 一个字符一个字符地走
        number = number * 62 + ALPHABET.find(ch)?;    // 查不到字符：find 给 None，? 把它交出去（第 6.1 章）
    }
    Some(number)
}
fn main() {
    for code in ["0", "Z", "10", "3d7", "a-"] { println!("{code} → {:?}", decode(code)); }
}
```

上面这段 Rust 代码做的事，逐行看。行号把第一行注释算进去。

- 第 2 行是字母表，和 `src/main.rs` 里的同一个。这里再写一遍，这一块才能单独运行。
- 第 3 行，`decode` 的返回类型是 `Option<usize>`。查得到，交回 `Some(编号)`；查不到，交回 `None`（第 6 章讲过）。
- 第 4 行，`number` 从 0 开始，和 JavaScript 那段一样。
- 第 5 到第 7 行是循环。`code.chars()` 一次交出一个字符（第 3 章讲过）。
- 第 6 行在循环体里。`ALPHABET.find(ch)` 是在字母表里找这个字符，交回 `Option`。找到了是 `Some(序号)`，找不到是 `None`。后面的 `?` 只对 `Some` 放行。碰到 `None`，它让函数立刻返回 `None`（第 6.1 章讲过）。
- 第 8 行，循环走完，把算出的编号装进 `Some` 交回去。
- 第 11 行在 `main` 里，为了省地方，`for` 和循环体写在了一起。`{:?}` 把 `Some(61)` 整个打印出来（第 3 章讲过）。

运行后依次打印 `0 → Some(0)`、`Z → Some(61)`、`10 → Some(62)`、`3d7 → Some(12345)`、`a- → None`。前四行括号里的数字，和 JavaScript 的一样。最后一行不一样：JavaScript 悄悄给了一个错的 619，Rust 给的是 `None`。

想把它加进项目，只拿第 3 到第 9 行的 `fn decode` 那一段，放在 `encode` 的后面。`const ALPHABET` 和 `fn main()` 不要带过去。字母表项目里已经有一个，`main` 也已经有一个，再写一个会报“重复定义”。它们写在这里，只是为了这一块能单独运行。`decode` 要不要留在项目里，随你。留着也行，只是后面书上说行号的时候，你的会不同。贴进去以后，还没有谁调用 `decode`。编译器会出一条黄色警告，说它 `never used`（“从没用过”）。这条不用管。

对照着看：

- JavaScript 的 `indexOf` 查不到时给 `-1`，后面的计算照旧往下做，错处藏在结果里。Rust 的 `find` 查不到时给 `None`，`?` 让函数立刻返回。调用的人拿到 `None`，就没法把它当成数字接着算。
- 要取出 `Some` 里面的数字，用 `match` 或 `if let`（第 6 章讲过）。
- 编号 62 的短码是 `10`，它是第一个两位短码。第一个四位短码 `1000` 的编号是 62³ = 238,328。短码不写前导零，和数字一样。两位短码的第一个字符不能是 `0`，只有 61 × 62 = 3782 个。三位短码同理，有 61 × 62 × 62 = 234,484 个。三位以内一共 62 + 3782 + 234,484 个，也就是 238,328 个。和第 2 步算的一样。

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

### 进阶：Windows 终端里 `curl` 要换一种写法

上面的命令是照 Git Bash 写的，macOS 和 Linux 照抄就行。用 Windows 自带的 PowerShell 或 cmd 时，照抄跑不通。PowerShell 里 `curl` 要写成 `curl.exe`，引号也要换写法。改法在下一章开头：[第 17.1 章 — 毕业项目进阶：保存到文件、删除短链和更多测试](ch17-1-capstone-next-steps.md)。那一节叫“Windows 终端里怎么敲 curl”。这一章后面的 `curl` 命令，也一样处理。

### 进阶：一个请求进来以后，走了哪几步

第 3 步的代码是这一章最长的一段。它其实只做一件事：等请求进来，按分工表找到人，查登记簿，再回答。这一节用一条真实的请求，把它从头走一遍。走完你会发现，这个项目里每一样东西都有自己的位置。

> **📖 名词解释**（这一节的词）
> - **数据库（database）**：一个专门替你保管数据的程序。你让它记，它就记住；你问它要，它就给你。你的服务停了，它记下的东西还在。

就用第 3 步里发过的那条请求：`curl -i http://127.0.0.1:3000/0`。`curl` 没写 `-X` 的时候，默认就是发 `GET` 请求。所以它的方法是 `GET`，路径是 `/0`。一共走四步。每一步都标着用的是哪段代码。下面每个代码块的行号，都把第一行注释算进去，各数各的。

**第一步：路由认出地址。** 前台收到点单，先看分工表。方法是 `GET`，路径是 `/0`，只有一行对得上：`/{id}`。花括号里的 `{id}` 的意思是“这一段写什么都行”。于是请求被交给 `redirect`。代码在 `app()` 函数里：

```rust,ignore
// src/main.rs 的 app() 函数里
Router::new()
    .route("/links", post(create_link))
    .route("/{id}", get(redirect))          // GET /0 走的是这一条
    .route("/stats/{id}", get(stats))
    .with_state(store)
```

上面这段 Rust 代码做的事：三行 `.route(…)` 就是分工表。`get(redirect)` 的意思是“`GET` 请求交给 `redirect`”。最后一行 `with_state(store)` 先不管，这一节后面讲共享状态的时候再说。

**第二步：处理函数读参数。** 工作人员 `redirect` 接过点单。它要的两样东西，都写在参数的位置上。这两个参数叫提取器，本章前面讲过。下面这个代码块的第 2 行，是 `redirect` 的签名：

```rust,ignore
// src/main.rs 的 redirect 函数，签名
async fn redirect(State(store): State<Store>, Path(id): Path<String>) -> Result<Redirect, ApiError> {
```

上面这段 Rust 代码做的事：一整行说了三样东西。

- `State(store): State<Store>`：向路由器要存储的把手。路由器手里有它，是因为 `app()` 的最后一行把把手交给了路由器。
- `Path(id): Path<String>`：从路径里取出 `{id}` 那一段。这里是 `"0"`，取出来已经是 `String`。
- `-> Result<Redirect, ApiError>` 是返回类型。顺利时给一个重定向，不顺利时给一个错误。

把 `State(store): State<Store>` 拆开看，是三样东西。最前面的 `State` 说的是“从路由器那里取”。尖括号里的 `Store` 是取出来的东西的类型。圆括号里的 `store` 是你给它起的名字。`Path(id): Path<String>` 也是这样三样。

**第三步：改共享的状态。** 工作人员拿着把手，去那间一次只能进一个人的房间。下面这个代码块是 `redirect` 的整个函数体：

```rust,ignore
// src/main.rs 的 redirect 函数，函数体
    let mut links = store.lock().unwrap();
    let link = links.get_mut(&id).ok_or(ApiError::NotFound)?;
    link.visits += 1;
    Ok(Redirect::temporary(&link.target))
```

上面这段 Rust 代码做的事，一行一条：

- 第 2 行，`store.lock().unwrap()` 是拿钥匙进房间。交回来的 `links` 叫守卫（第 13 章讲过）。拿着它，就能翻登记簿。
- 第 3 行，`get_mut` 在登记簿里找短码是 `"0"` 的那一行，把它借出来供修改。找到是 `Some(…)`，找不到是 `None`。`ok_or` 把 `None` 换成 `ApiError::NotFound`，`?` 带着它直接离开函数。
- 第 4 行，找到以后，把这一行的 `visits` 加一。这就是“数一数有人来过几次”。
- 第 5 行交回一个重定向，第四步再说。
- 函数一结束，守卫 `links` 被丢弃，钥匙自动还回去。

**第四步：回答。** 上一个代码块第 5 行交回的 `Redirect::temporary(…)` 被 axum 变成一条响应。状态码是 `307`，响应头 `Location` 里写着长网址。浏览器看到 `Location`，自己再去访问那个地址。

一条请求就走完了。另外两个端点走的也是这四步，只是后两步做的事不同。`create_link` 的第二步取了两样：`State(store)` 要把手，`Json(body)` 取正文。它的第三步先 `validate` 检查网址，再往登记簿里 `insert` 一行。`stats` 的第三步只读不写。

**共享状态为什么要包两层。** 第 7.1 章和第 13 章讲过，几个线程共用一个会变的值，要写成 `Arc<Mutex<T>>`。这个项目里，那个值就是登记簿。它的类型是 `Store`。“两层”说的是外面的两层包装。连登记簿本身一起，从里往外数是三层：

```rust,ignore
// src/main.rs 里的 type Store = …，拆开看
HashMap<String, Link>               // 登记簿：一个短码，对应一条 Link
Mutex<HashMap<String, Link>>        // 房间：把登记簿锁起来
Arc<Mutex<HashMap<String, Link>>>   // 把手：每个处理函数手里一个
```

- **里面的 `HashMap`** 是登记簿本身。一个短码对应一条 `Link`。
- **中间的 `Mutex`** 是房间。axum 可能在几个线程上同时运行处理函数，也就是好几个工作人员同时来翻登记簿。不排队，两个人同时改同一行就乱了。`Mutex` 保证同一时刻只有一个人在里面。拿钥匙是 `lock()`，还钥匙是守卫被丢弃。
- **外面的 `Arc`** 是把手。登记簿只有一本，三个处理函数都得找得到它。`Arc` 让每个人手里都有一个把手，指向同一间房。前面讲存储时说过：复制一个 `Arc`，得到的是第二个把手，不是把表复制一遍。

一句话记住：`Arc` 管“大家共用”，`Mutex` 管“排队改”。这是第 13 章的说法。

两层都不要，行不行？想亲眼看一遍，照下面做。

**先备份。** 用编辑器打开 `src/main.rs`，按 Ctrl+A 全选，Ctrl+C 复制，贴进记事本另存一份。或者点“文件”→“另存为”，存成 `main-backup.rs`，放在 `src` 文件夹外面。

**再改 8 行，分四类。**

- 三个处理函数的参数，都改成 `State<HashMap<String, Link>>`。一共 3 行。
- 三处 `store.lock().unwrap()`，都改成 `store`。一共 3 行。
- `app()` 里造 `store` 的那一行，删掉。1 行。
- `with_state(store)` 改成 `with_state(HashMap::new())`。1 行。

四类都要改。只改参数和 `with_state`、留着 `lock()` 的话，`HashMap` 没有 `lock` 这个方法。编译器会报 `E0599`，程序根本跑不起来。

**看结果。** 运行 `cargo run`。编译是过了，还会出一条黄色警告，说 `type Store` 那一行没用上。不用管它，那一行也别删，换回去的时候还要用。服务起来以后，再开一个终端。先建一条链接，再访问它。下面只抄了状态行和正文，响应头省略了：

```bash
$ curl -i -X POST http://127.0.0.1:3000/links -H "content-type: application/json" -d '{"target":"https://www.rust-lang.org"}'
HTTP/1.1 201 Created
$ curl -i http://127.0.0.1:3000/0
HTTP/1.1 404 Not Found

{"error":"no such link"}
```

新建是成功的，回了 `201`。可紧接着访问它，却说没有这条链接。因为 `create_link` 往自己那本新的登记簿上写了，函数一结束那本就没了。`redirect` 拿到的是又一本空登记簿。编译器不会提醒这种错，所以要从一开始就包对。看完按 Ctrl+C 停掉服务。

**试完一定换回去。** 把那 8 行改回原样，或者贴回备份。再运行 `cargo test`，应该又是 3 个 `ok`。不换回去的话，下一节的测试会失败，后面加 `/top` 时类型也对不上。确认 3 个 `ok` 了，再往下读。

包的动作只有一行，在 `app()` 函数里：

```rust,ignore
// src/main.rs 的 app() 函数里
let store = Arc::new(Mutex::new(HashMap::new()));
```

上面这段 Rust 代码做的事：先造一本空登记簿，再放进房间，再装上把手。读的顺序是从里往外。最里面 `HashMap::new()` 造登记簿，外面 `Mutex::new(…)` 是房间，最外面 `Arc::new(…)` 是把手。接着 `with_state(store)` 把把手交给路由器。以后每来一个请求，路由器就复制一个把手，交给处理函数。

**登记簿那部分在干什么。** 真正的短链接服务，背后都有一个数据库。本章的服务没有用数据库，登记簿只是放在内存里的一张 `HashMap`。它干的活和数据库一样，是三件事：

- **记**：`create_link` 里 `links.insert(id, link.clone())`，新建一条链接时记一笔。
- **查和改**：`redirect` 里 `get_mut` 找到那一行并修改，`stats` 里 `get` 读出那一行。
- **数**：`create_link` 里 `links.len()` 数表里有几条，用来生成下一个短码。

它和数据库只差一点。数据库把数据放在硬盘上，服务停了再开，数据还在。`HashMap` 放在内存里，你一按 Ctrl+C，它就忘得干干净净。所以这个服务每次重启，第一条链接的短码总是 `0`。

本章最后“接下来往哪儿走”里的第一个点子，就是教登记簿把东西写进文件。那是朝数据库迈出的第一步。真换上数据库时，变的只是这三件事背后的代码。处理函数、路由器、这四步，都和这一节讲的一样。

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

## 进阶：再加一个端点：访问次数最多的链接

三个端点都通了，再加第四个练手：`GET /top`，回访问次数最多的三条链接。`top` 是“最前面的”。它和前三个有两处不同：回答的是一个列表，而且要先排序。

> **💡 生活比喻**
> 有人要一张榜单，列出访问最多的三条链接。工作人员进那间一次只能进一个人的房间，把登记簿上的每一行抄到自己的纸上，马上出来、还钥匙。排名是在他自己的桌子上做的，不占着房间。
>
> 对应到程序里：抄在纸上的名单是一个装着链接副本的列表；进房间、还钥匙是 `lock()` 和守卫被丢弃；在自己的桌子上排名是 `sort_by`。

先看 Express 版。本章开头“Express 版本”那一节让你把代码存成 `server.mjs`，再运行 `npm install express` 和 `node server.mjs`。那两条命令当时在哪个文件夹里打的，`server.mjs` 就在哪个文件夹里。Express 只装在那个文件夹里，放错了 `node` 会说找不到它。只做了 Rust 部分、没做过 Express 版的读者，这一段可以跳过。直接看下面的 Rust 版。

用编辑器打开那个文件夹里的 `server.mjs`，把下面几行加进去，放在 `app.get("/:id", …)` 那一段之前。Express 按登记的先后顺序找路由。`/:id` 登记在前面，`/top` 就会被当成一个短码，回 `404`。

```js
// JavaScript —— 再加一个端点：访问次数最多的三条链接
app.get("/top", (req, res) => {
  const top = [...links.values()]            // 把表里所有的链接摊开，装进一个数组
    .sort((a, b) => b.visits - a.visits)     // 访问次数多的排前面
    .slice(0, 3);                            // 只要前三个
  res.json(top);                             // 回一个 JSON 数组，状态码是 200
});
```

上面这段 JavaScript 代码做的事，分三步：

- `links.values()` 是表里所有的链接。前面的 `...` 是展开运算符（第 7 章见过），把它们摊开、装进一个新数组。
- `.sort(…)` 给数组排序。括号里的箭头函数是排序规则：每次拿到两个元素 `a` 和 `b`，回一个数。回正数，`a` 排到 `b` 后面；回负数，`a` 排在前面。所以 `b.visits - a.visits` 就是“访问次数多的排前面”。
- `.slice(0, 3)` 取出前三个。`res.json(top)` 把这个数组变成 JSON 回给客户端。

加好以后，这样看结果。先做三件事：

1. 到运行 `node server.mjs` 的那个窗口按 Ctrl+C 停掉它，再运行一次 `node server.mjs`。node 不会自己重新读文件，不重启，跑的还是旧代码。
2. Rust 的服务这时不能开着，两个都要用 3000 端口。开着的话先按 Ctrl+C 停掉。
3. 再开一个终端，用前面“第 3 步：完整的服务”里那条 `curl -i -X POST …` 命令建一条链接。再打一遍那条命令，把目标网址换成 `https://docs.rs`，建第二条。

然后访问 `/0` 两次：打两遍 `curl -i http://127.0.0.1:3000/0`。多访问一次，第一条的访问次数才会比第二条多，排名才看得出来。最后 `curl http://127.0.0.1:3000/top`。应该回一个数组，访问次数多的排在前面：

```text
[{"id":"0","target":"https://www.rust-lang.org","visits":2},{"id":"1","target":"https://docs.rs","visits":0}]
```

看完按 Ctrl+C 停掉 node。

Rust 版把同样的三步写进一个处理函数。它要用到的 `Link`、`Store` 和 `Json`，你的 `src/main.rs` 里都已经有，不用再写。下面这个代码块有 7 行。第 1 行是注释，不用抄。要抄的是第 2 到第 7 行，一共 6 行。把它放在 `stats` 后面。用到的 crate 第 1 步都装过了，不用再 `cargo add`。

```rust,ignore
// Rust —— 处理函数 top，放在 stats 后面
async fn top(State(store): State<Store>) -> Json<Vec<Link>> {
    let mut all: Vec<Link> = store.lock().unwrap().values().cloned().collect();   // 拿钥匙进房间，把每条链接各复制一份；这一行结束，钥匙就还回去了
    all.sort_by(|a, b| b.visits.cmp(&a.visits));                                 // 访问次数多的排前面
    all.truncate(3);                                                             // 只要前三个
    Json(all)
}
```

上面这段 Rust 代码做的事，逐行看。行号把第一行注释算进去。

- 第 2 行是签名。参数 `State(store): State<Store>` 向路由器要存储的把手。返回类型 `Json<Vec<Link>>` 是“一个装着 `Link` 的列表，包成 JSON”。
- 第 3 行是一整句，从里往外读三层。最里面 `store.lock().unwrap()` 是拿钥匙进房间。中间一层是三个连着的方法。`.values()` 一次交出表里的一条链接。`.cloned()` 把这条链接复制一份。`.collect()` 把这些副本收进一个 `Vec`（第 12 章讲过）。最外面 `let mut all: Vec<Link> =` 给这个列表起名 `all`（“全部”）。表里的链接归表所有，不能搬走，所以要先复制。守卫没有交给任何变量，这一行一结束，钥匙就还回去了。
- 第 4 行，`sort_by` 按括号里那条闭包说的排序，闭包第 12 章讲过。闭包拿到 `a`、`b` 两条链接，交回 `b.visits.cmp(&a.visits)`。那是两条链接访问次数的大小比较。`b` 的多，就交回“大”，`sort_by` 就把 `a` 排到后面。所以访问次数多的排到了前面。第 12 章末尾提过这个写法。
- 第 5 行，`truncate(3)` 的意思是“只留前三个”，从第 4 个起全部丢掉。
- 第 6 行，`Json(all)` 把列表包成 JSON 交回去。

这里有一处不能照 JavaScript 的写法抄。`sort_by` 的括号里，不能写 `b.visits - a.visits`。那是一个数字，而 `sort_by` 要的是“小、相等、大”三种结果之一。类型对不上，编译不过。

对照着看：

- `[...links.values()]` 对应 `values().cloned().collect()`。
- `.sort((a, b) => …)` 对应 `sort_by`。
- `.slice(0, 3)` 对应 `truncate(3)`。
- `res.json(top)` 对应 `Json(all)`，回的都是一个 JSON 数组。

把它接进服务只要再做一处：在 `app()` 里加一行 `.route("/top", get(top))`。位置有讲究，分两条说：

- **必须加在 `.with_state(store)` 的前面**，也就是 `Router::new()` 和 `with_state` 之间。放到它后面，编译不过。实际放过一次，报错的第一行是 `error[E0308]: mismatched types`，就是“类型对不上”。后面说要的是 `MethodRouter<()>`，给的是 `MethodRouter<Arc<…>>`。因为 `with_state` 以后，路由器已经把状态交出去了，不再带着它。看到这个报错，把这一行挪回 `with_state` 前面就好。
- **加在那三行 `.route(…)` 的前面还是后面，都行。** axum 不看登记的先后：一字不差的路由 `/top` 比带参数的 `/{id}` 优先。这一点和 Express 正好相反。

接好以后这样看结果。服务开着的话，先在运行服务的那个窗口按 Ctrl+C 停掉它。没开的话，在 `url-shortener` 文件夹里运行 `cargo run`，等它印出 `listening on …`。服务刚启动，登记簿是空的，这时做正好。

再开一个终端。命令里有 `'` 和 `"`，打之前先切英文输入法。把下面的命令依次打一遍。前两条建链接，中间三条访问，最后一条看 `/top`：

```bash
$ curl -i -X POST http://127.0.0.1:3000/links -H "content-type: application/json" -d '{"target":"https://www.rust-lang.org"}'
$ curl -i -X POST http://127.0.0.1:3000/links -H "content-type: application/json" -d '{"target":"https://docs.rs"}'
$ curl -i http://127.0.0.1:3000/0
$ curl -i http://127.0.0.1:3000/0
$ curl -i http://127.0.0.1:3000/1
$ curl http://127.0.0.1:3000/top
[{"id":"0","target":"https://www.rust-lang.org","visits":2},{"id":"1","target":"https://docs.rs","visits":1}]
```

排在前面的正是访问了两次的那条。表里的链接不到三条时，`truncate` 什么都不丢，有几条回几条。试完回到运行服务的窗口，按 Ctrl+C 停掉它。

***

## 进阶：这一章常见的三个错误

这一章的代码长，报错看起来也比前面几章吓人。跑不起来的时候，先对照下面三个。前两个编译器会告诉你，第三个编译器不管，要靠自己查出来。

先建一个专门用来看报错的小项目，叫 `oops`（“哎呀”）。这样就不会把 `url-shortener` 弄乱。建法和第 1 步一样。提示符要是还停在 `url-shortener` 里，先 `cd ..` 回到上一级文件夹：

```bash
$ cargo new oops
$ cd oops
$ cargo add axum
$ cargo add serde --features derive
```

下面的 `cargo` 命令都在 `oops` 文件夹里打。编辑器里开的是 `url-shortener`，要换过来：点“文件”→“打开文件夹”，选 `oops`。再点开 `src` 里的 `main.rs`，等一下往里面贴代码。

看报错的办法第 2 章说过，只看三处：`error:` 那一行是结论；`-->` 那一行是地点；代码下面的箭头指出是哪个位置。下面三个错误里，前两个各有一段写错的代码。看它错在哪就行。想亲眼看报错，先弄清几件事：

- **怎么试**：把写错的那段换进 `oops` 的 `src/main.rs`，运行一次 `cargo run`，看报错。看完把它换下来，换成同一题里“改完是这样”的那块，运行一次，确认编译通过。再换下一段写错的。
- **注释可以不打**：第一行中文注释可以不打。不打的话，报错里的行号各减 1。
- **末尾那行 `main`**：每段末尾都有一行 `fn main() { let _ = app(); }`，只是为了让程序有个入口。`let _ =` 的意思是“结果我不要”，第 13 章说过。它们报的错都和 `main` 无关。
- **`oops` 用完怎么办**：它是个草稿项目。留着不碍事，也可以把整个 `oops` 文件夹删掉。

### 错误一：处理函数的参数直接写成了结构体

在 Express 里，正文就在 `req.body` 里，拿来就用。照这个习惯，很容易把处理函数的参数直接写成 `body: CreateLink`。下面这段就是这么错的：

```rust,ignore
// Rust —— ❌ 处理函数的参数直接写成了结构体，编译不过
use axum::{routing::post, Router};
struct CreateLink { target: String }

async fn create(body: CreateLink) -> String {
    body.target
}

fn app() -> Router {
    Router::new().route("/links", post(create))
}
fn main() { let _ = app(); }
```

这是缩短了的写法，只留了出问题的那一处。运行 `cargo run`，报错只留重要的八行：

```text
error[E0277]: the trait bound `fn(CreateLink) -> impl Future<Output = String> {create}: Handler<_, _>` is not satisfied
   --> src/main.rs:10:40
    |
 10 |     Router::new().route("/links", post(create))
    |                                   ---- ^^^^^^ the trait `Handler<_, _>` is not implemented for fn item `fn(CreateLink) -> impl Future<Output = String> {create}`
    |                                   |
    |                                   required by a bound introduced by this call
    = note: Consider using `#[axum::debug_handler]` to improve the error message
```

屏幕上在 `= note:` 那行的上面，还有一行只有一个竖线的空行，书里省掉了。下面说的“第一行”“第二行”，是这段报错从上往下数的行。“代码第几行”指的是 `src/main.rs` 里的行。按三处来看：

- **结论**（第一行）：`Handler` 是一张能力清单（trait，第 10 章讲过）。它是 axum 给“能当处理函数的函数”定的。名字后面 `<_, _>` 里的两个 `_` 是编译器的写法，意思是“这里的具体类型先不用写出来”。`is not satisfied` 是“没满足”。整句的意思：`create`（“新建”）这个函数，不够格当处理函数。编号 `E0277` 是“能力清单没满足”这种错的编号，第 7 章见过。
- **地点**（第二行）：`src/main.rs:10:40`，代码第 10 行、第 40 个字符。数的时候，空格也算。第 10 行正是登记路由的那一行，第 40 个字符是 `create` 的开头。
- **箭头**：`----` 指着 `post`，`^^^^^^` 指着括号里的 `create`。出问题的就是它。后面那串英文里，`fn(CreateLink)` 是编译器把 `create` 的参数打印了出来。参数只有一个光秃秃的 `CreateLink`。再后面的 `impl Future<Output = String>` 是它的返回类型，意思是“以后会交出一个 `String`”。

最后两行也顺手翻译一下。`required by a bound introduced by this call` 是“这次调用要求它有这张清单”。`= note:` 那行的 `Consider using` 是“可以考虑用”，`to improve the error message` 是“把报错说得更清楚”。

再问两个问题：

- **为什么错**：处理函数的每个参数都得是提取器。`State(store): State<Store>`、`Json(body): Json<CreateLink>`、`Path(id): Path<String>` 都是。axum 看到提取器，才知道该从请求的哪里取东西。光写一个 `CreateLink`，axum 不知道该把正文、路径还是别的什么填进去。所以它说这个函数不够格。
- **怎么改**：把参数包进 `Json(…)`。`Json` 要从 `axum` 里请进来，`CreateLink` 上面还要加一行 `#[derive(serde::Deserialize)]`。没有这一行，`Json` 不知道怎么解析它，编译不过。改完是这样：

```rust
// Rust —— ✅ 参数包进 Json(…)，CreateLink 也加上了 Deserialize
use axum::{routing::post, Json, Router};
#[derive(serde::Deserialize)]
struct CreateLink { target: String }

async fn create(Json(body): Json<CreateLink>) -> String {
    body.target
}
fn app() -> Router {
    Router::new().route("/links", post(create))
}
fn main() { let _ = app(); }
```

上面这段 Rust 代码做的事：和错的那段比，改了三处。第 2 行多请进来一个 `Json`。第 3 行是新加的。第 6 行的参数包进了 `Json(…)`。第 3 行写的是带 `::` 的全名 `serde::Deserialize`。第 2 步是先 `use serde::Deserialize`，再写 `Deserialize`。两种写法是一回事，全名只是不用多写一行 `use`。再运行 `cargo run`，编译通过。这个 `main` 只是把路由器建起来，什么也不打印，程序马上就结束。

错误一那段引文的最后一行，`= note: Consider using …`，是编译器给的一个提示。它推荐的是 `#[axum::debug_handler]`，axum 的一个工具，能把这类报错说得更明白。想看看它能说得多么明白，到 `url-shortener` 项目里试一次。

先回到那个文件夹：提示符停在 `oops` 里的话，输入 `cd ..`，再 `cd url-shortener`。编辑器里也点“文件”→“打开文件夹”，换回 `url-shortener`，打开它的 `src/main.rs`。再运行下面这条命令，打开 axum 的 `macros`（“宏”）功能：

```bash
$ cargo add axum --features macros
```

然后改两行代码。在 `create_link` 的上面单独加一行 `#[axum::debug_handler]`。把它的第二个参数改成 `body: CreateLink`。再运行 `cargo run`。排在最前面的报错变成这样。

行号按书上的 `src/main.rs` 数，也就是没加 `decode` 和 `top` 的那一版。加了那一行以后，`create_link` 在第 62 行。你的文件里要是加过那两段，行号会不同，不用管。看地方就行：报错指的是 `create_link` 那一行里，`body: CreateLink` 的位置：

```text
error[E0277]: the trait bound `CreateLink: FromRequest<Arc<Mutex<HashMap<String, Link>>>, ViaParts>` is not satisfied
  --> src/main.rs:62:56
...
   = note: Function argument is not a valid axum extractor.
```

中间省略的几行指向 `CreateLink` 的定义。只看头尾两行。`FromRequest` 是“能从请求里取出来”的能力清单，`CreateLink` 没有它。`ViaParts` 是 axum 内部的一个记号，先不用管。最后那句说得更直白：处理函数的参数不是一个合法的提取器。`extractor` 就是提取器。

看完把参数改回去，再删掉 `#[axum::debug_handler]` 那一行。`Cargo.toml` 里多出来的 `macros` 留着不要紧。

### 错误二：共享状态没有包进合适的类型

这一段回到 `oops` 项目里看。提示符在 `url-shortener` 里的话，输入 `cd ..`，再 `cd oops`。编辑器里也换回 `oops` 的 `src/main.rs`。

处理函数里，状态的类型必须和 `with_state(…)` 交过去的一模一样。下面这段把外层的 `Arc<Mutex<…>>` 忘了，参数里只写了 `HashMap`。变量 `table`（“表”）装的是整张登记簿。登记簿里只放访问次数，没放 `Link`，也是为了短：

```rust,ignore
// Rust —— ❌ 状态的类型和 with_state 交过去的对不上，编译不过
use axum::{extract::State, routing::get, Json, Router};
use std::{collections::HashMap, sync::{Arc, Mutex}};
async fn stats(State(table): State<HashMap<String, u64>>) -> Json<usize> {
    Json(table.len())
}
fn app() -> Router {
    let store = Arc::new(Mutex::new(HashMap::new()));
    Router::new().route("/stats", get(stats)).with_state(store)
}
fn main() { let _ = app(); }
```

这段为了省地方，`use` 和 `async fn` 之间没有空行，两个 `use std` 并成了一行。花括号里套花括号是固定写法，第 13 章见过。运行 `cargo run`，报错只留重要的八行：

```text
error[E0308]: mismatched types
   --> src/main.rs:9:58
  9 |     Router::new().route("/stats", get(stats)).with_state(store)
    |                                               ---------- ^^^^^ expected `HashMap<String, u64>`, found `Arc<Mutex<HashMap<_, _>>>`
    |                                               |
    |                                               arguments to this method are incorrect
    = note: expected struct `HashMap<String, u64>`
               found struct `Arc<std::sync::Mutex<HashMap<_, _>>>`
```

书里省掉了两个只有竖线的空行：一个在 `-->` 那行的下面，一个在 `= note:` 的上面。按三处来看：

- **结论**（第一行）：`mismatched types` 是“类型对不上”。编号 `E0308`，第 4 章见过：该是一种类型，却给了另一种。
- **地点**（第二行）：`src/main.rs:9:58`，代码第 9 行、第 58 个字符。第 9 行正是 `.with_state(store)` 那一行，第 58 个字符是 `store` 的开头。
- **箭头**：`----------` 指着 `with_state`，`^^^^^` 指着括号里的 `store`。后面直接写着 `expected …, found …`，就是“要的是 A，给的是 B”。再下面那句 `arguments to this method are incorrect` 是“给这个方法的参数不对”。

最后两行把 A 和 B 都写了出来。要的是 `HashMap<String, u64>`，因为参数里写的是 `State<HashMap<String, u64>>`。给的是 `Arc<Mutex<HashMap<_, _>>>`，因为 `store` 是用 `Arc::new(Mutex::new(…))` 造的。它的全名写起来是 `Arc<std::sync::Mutex<HashMap<_, _>>>`。`std::sync::Mutex` 就是 `Mutex` 的全名，和箭头那行的 `Mutex` 是同一个东西。`HashMap<_, _>` 里的两个 `_` 是编译器在说“键和值是什么这里不重要，外面的包装就已经对不上了”。

再问两个问题：

- **为什么错**：`with_state(store)` 交过去的，是 `app()` 里造好的那个带把手的房间。处理函数却说自己要一本光秃秃的登记簿。两头说的不是同一样东西，编译器只好拦下。
- **怎么改**：让两头一致。参数里改成 `State<Store>`，像第 3 步那样给整个类型起个别名。拿到了把手，要用登记簿就得先拿钥匙，所以数行数的那一行也要改。改完是这样：

```rust
// Rust —— ✅ 参数里的类型，和 with_state 交过去的一模一样
use axum::{extract::State, routing::get, Json, Router};
use std::{collections::HashMap, sync::{Arc, Mutex}};
type Store = Arc<Mutex<HashMap<String, u64>>>;
async fn stats(State(table): State<Store>) -> Json<usize> {
    Json(table.lock().unwrap().len())
}
fn app() -> Router {
    let store = Arc::new(Mutex::new(HashMap::new()));
    Router::new().route("/stats", get(stats)).with_state(store)
}
fn main() { let _ = app(); }
```

上面这段 Rust 代码做的事：和错的那段比，改了两处。第 4 行是新加的别名。第 5、6 两行，参数要的是 `Store`，`table` 就成了把手。先用 `lock().unwrap()` 拿钥匙，再 `.len()` 数行数。再运行 `cargo run`，编译通过，什么也不打印。

顺便说一句，两头都写成光秃秃的 `HashMap`，编译器不会拦，程序能跑。可那是件坏事，前面“一个请求进来以后，走了哪几步”里说过。每个处理函数各拿一本新的登记簿，写进去的东西马上就没了。所以别把两层都去掉。

### 错误三：路径写错了，回的是 404

前两个错误，编译器都拦住了。这一个它拦不住。路径是一段文字，写成什么都能编译。可一运行，访问那个地址得到的不是想要的答案，是 `404`。

这个服务里，`404` 可能从两个地方来。先认清楚是哪一种：

- **处理函数回的**。比如访问 `/nope`，请求进了 `redirect`。登记簿里没有这个短码，处理函数回了 `ApiError::NotFound`。响应带着一句 JSON：`{"error":"no such link"}`。
- **路由器自己回的**。分工表上没有这一行，请求根本没进任何处理函数。路由器直接回一个空的 `404`，没有 JSON。

想亲眼看，就故意写错一次。这回要用 `url-shortener` 项目。分四步：

1. 回到那个文件夹：提示符在 `oops` 里的话，输入 `cd ..`，再 `cd url-shortener`。编辑器里也点“文件”→“打开文件夹”，换回 `url-shortener` 的 `src/main.rs`。
2. 把 `app()` 里的 `/stats/{id}` 改成 `/stat/{id}`，少打一个 `s`。按 Ctrl+S 保存。
3. 先按 Ctrl+C 停掉旧的服务，再运行 `cargo run`。它印出 `listening on …`（“正在监听”）就是启动好了。
4. 再开一个终端，发两条请求。响应头里的 `date` 一行省略了：

```bash
$ curl -i http://127.0.0.1:3000/stats/0
HTTP/1.1 404 Not Found
content-length: 0

$ curl -i http://127.0.0.1:3000/nope
HTTP/1.1 404 Not Found
content-type: application/json
content-length: 24

{"error":"no such link"}
```

响应头和正文之间有一个空行。这是 HTTP 的规矩：头写完了空一行，再写正文。两次都是 `404`，可第二次多了 `content-type: application/json` 和一句 JSON。第一次只有 `content-length: 0`，意思是“正文是空的”。空的 `404`，就是路由器在说：分工表上没有这一行。

下面是一个查这种错的小故事。

小明照着书做完了项目，想看看 `/stats/0` 的统计。他运行服务，建了一条链接，然后输入 `curl http://127.0.0.1:3000/stats/0`。屏幕上什么都没打印。

他加上 `-i` 再试，看到 `404 Not Found` 和 `content-length: 0`。他想：空的 `404`，说明请求没进处理函数，是路由没对上。可是哪个字错了？

他先访问 `/0`，正常，回了 `307`。说明服务活着，路由器也在干活。他又访问 `/nope`，回的是带 JSON 的 `404`。说明 `/{id}` 这一条对得上。问题就出在 `/stats/0` 这一条上。

他回到 `app()`，对着屏幕一个字母一个字母地读，读到 `.route("/stat/{id}", get(stats))`，少了一个 `s`。补上，按 Ctrl+C 停掉，再 `cargo run`，再试，`/stats/0` 回了 JSON。

小明用了三步，以后你也这么查：

1. **先看是哪种 `404`。** 带 JSON 的，是处理函数回的，去查处理函数。空的，是路由器回的，去查路径。
2. **再访问一个肯定对的地址。** 比如 `/0`。它正常，说明服务活着，只是某一条路由写错了。
3. **最后回到 `app()`，把那一条路径和 `curl` 里的地址一个字母一个字母地对。** 路径写了两处：`.route(…)` 里一处，`curl` 里一处。两处都得对上。

还有一个更快的线索：把网址也少打一个 `s`，访问 `/stat/0`，居然回了 JSON。这说明路由登记的是 `/stat/{id}`，错的正是它。

试完把 `s` 补回去，按 Ctrl+S 保存。按 Ctrl+C 停掉服务，再 `cargo run`。服务刚重启，登记簿是空的。这时直接访问 `/stats/0`，回的是 `404` 和 `no such link`，不是正常。先用前面那条 `curl -i -X POST …` 建一条链接，再访问 `/stats/0`。这次回了 JSON，才是正常了。记住一句话：编译通过，只说明代码合法；路由对不对，要发了请求才知道。

***

## 动手改一改（进阶）

照着书把项目做出来，是第一遍。真正学会它要靠第二遍：改掉一块，再看测试和 `curl` 的结果是不是还跟你预料的一样。下面两道题，由易到难。每道题只给骨架和提示，答案折叠在后面。先自己填，填不出来再看。

动手之前记住四件事：

- **先回到项目。** 上一节最后是在 `url-shortener` 里打完了命令。你的提示符要是还停在 `oops` 里，输入 `cd ..`，再 `cd url-shortener`。编辑器里开的也该是 `url-shortener` 的 `src/main.rs`。不是的话，点“文件”→“打开文件夹”换过来。
- **改完先停旧的服务。** 每改一次代码，都要先在运行服务的那个窗口按 Ctrl+C 停掉它，再运行 `cargo run`。不停的话，跑的还是旧代码。
- **两样都要查，两个窗口。** 每做完一道题，运行 `cargo test`，应该还是 3 个 `ok`。再 `cargo run`，用 `curl` 试出新的行为。运行服务的那个窗口没有提示符，打不了别的。`curl` 要再开一个终端打。命令里有 `'` 和 `"`，打之前先切英文输入法。
- **在哪打命令。** `cargo` 命令在 `url-shortener` 文件夹里打。

<details>
<summary><strong>🏋️ 练习一：加一个“总览”端点</strong>（点击展开）</summary>

**要做成什么样**：新端点 `GET /stats` 回两个数字。`links` 是链接的总条数，`visits` 是所有链接的访问次数加在一起。比如建了两条链接、一共访问了 3 次以后，它回的是 `{"links":2,"visits":3}`。

**先试一下**：服务没开的话，先在 `url-shortener` 文件夹里运行 `cargo run`，等它印出 `listening on …`。再开一个终端，运行 `curl -i http://127.0.0.1:3000/stats`。请求会落进 `/{id}` 这条路由，被当成短码 `stats`。回的是 `404` 和 `{"error":"no such link"}`。加好以后再试，答案应该变了。

**第 1 步**：在编辑器里打开 `src/main.rs`，找到 `stats` 这个处理函数。把下面的骨架抄在它的后面。已经加了 `top` 的话，放在 `stats` 和 `top` 之间，或者 `top` 后面，都行。处理函数在文件里的先后不影响什么。两处 `/*  */` 是留给你的空位：把 `/*`、`*/` 连同中间的空格整个删掉，把代码写在原来的地方。中文注释可以不打。

```rust,ignore
async fn summary(State(store): State<Store>) -> Json<serde_json::Value> {
    let links = store.lock().unwrap();
    // (1) 把所有链接的 visits 加起来，交给 visits
    let visits: u64 = /*  */;
    // (2) 现写一个 JSON 对象：links 是总条数 links.len()，visits 是加总
    /*  */
}
```

先认识几样东西，一样一条：

- `summary` 是“总览”。这个函数的返回类型是 `Json<serde_json::Value>`。`serde_json::Value` 的意思是“随便一个 JSON 值”。这样写，想回什么 JSON 都行，不用先定义结构体。
- `serde_json::json!({ … })` 是“现写一个 JSON 对象”的办法。花括号里照 JSON 的样子写，外面照样包一层 `Json(…)`。第 3 步的 `ApiError` 里那个 `Json(serde_json::json!({ "error": … }))` 就是它。

**第 2 步**：在 `app()` 里登记这条路由。这是第 (3) 处，骨架里没有，要你自己加一行。想想 `app()` 里已有的那几行 `.route(…)` 是怎么写的。没加 `/top` 的是三行，加了是四行。照着写一行，把路径 `"/stats"` 交给 `get(summary)`。它和 `/stats/{id}` 可以同时存在，路径一字不差的那条优先。和上一节一样，这一行必须加在 `.with_state(store)` 的前面。这一行自己写，写完对照参考答案。

**第 3 步**：提示，分两处：

- **(1)** 想想第 12 章的迭代器。`links.values()` 一条一条交出链接。怎样用 `map` 从每条里取出 `visits`，再用 `sum` 加起来？分号已经在空位的外面，不用再打。`let` 后面那个 `: u64` 是骨架里给好的，别删。没有它，`sum` 不知道该加成哪一种数字，编译不过。这一处自己写，写完对照参考答案。
- **(2)** 写 `Json(serde_json::json!({ "links": links.len(), "visits": visits }))`。这是函数的最后一行，不加分号。加了分号，函数就没有交回值了（第 4 章讲过）。

**第 4 步**：按 Ctrl+C 停掉旧的服务。运行 `cargo test`，应该还是 3 个 `ok`。再 `cargo run`，等它印出 `listening on …`。服务刚启动，登记簿是空的。这时先别建链接，在另一个终端打 `curl http://127.0.0.1:3000/stats`。回什么？先猜一猜，答案在参考答案里的“再想一想”。然后把下面的命令依次打一遍。前两条建链接，中间三条访问，最后一条查总览：

```bash
$ curl -i -X POST http://127.0.0.1:3000/links -H "content-type: application/json" -d '{"target":"https://www.rust-lang.org"}'
$ curl -i -X POST http://127.0.0.1:3000/links -H "content-type: application/json" -d '{"target":"https://docs.rs"}'
$ curl -i http://127.0.0.1:3000/0
$ curl -i http://127.0.0.1:3000/0
$ curl -i http://127.0.0.1:3000/1
$ curl http://127.0.0.1:3000/stats
{"links":2,"visits":3}
```

**再想一想**：一条链接都没建的时候访问 `/stats`，会回什么？

<details>
<summary>🔑 参考答案</summary>

(1) 那里填 `links.values().map(|link| link.visits).sum()`。

```rust,ignore
// Rust —— 答案：处理函数 summary，放在 stats 后面
async fn summary(State(store): State<Store>) -> Json<serde_json::Value> {
    let links = store.lock().unwrap();
    let visits: u64 = links.values().map(|link| link.visits).sum();
    Json(serde_json::json!({ "links": links.len(), "visits": visits }))
}
```

上面这段 Rust 代码做的事：先拿钥匙进房间。再用 `map` 和 `sum` 把每条链接的访问次数加起来。最后现写一个 JSON 对象交回去。(3) 那一行是 `.route("/stats", get(summary))`。加在 `.route("/stats/{id}", get(stats))` 的前面或后面都行，只要在 `.with_state(store)` 的前面。

**再想一想**的答案：回 `{"links":0,"visits":0}`。登记簿空着的时候，`sum` 加出来是 0，`len()` 也是 0。

**关键要点**：回答的形状不固定时，用 `Json<serde_json::Value>` 配合 `json!` 现写。路径一字不差的路由，比带参数的优先。

</details>
</details>

<details>
<summary><strong>🏋️ 练习二：同一个网址不重复建链接</strong>（点击展开）</summary>

**要做成什么样**：`POST /links` 收到的目标网址，表里已经有了时，不再新建一条。这时把已有的那条链接回给客户端。状态码也要跟着变：新建成功是 `201`，“已经有了”是 `200`。

**第 1 步**：在 `src/main.rs` 里找到 `create_link`。不是整段重抄，只在 `let mut links` 那一行的后面插进 5 行。下面这个代码块一共 11 行。第 1 行和最后 5 行，你的文件里原来就有，照抄一遍也不会错。真正要动的是中间 5 行，其中两处 `/*  */` 是空位。中文注释可以不打。

```rust,ignore
    let mut links = store.lock().unwrap();
    // (1) 在表里找 target 和 body.target 相同的那条链接
    if let Some(link) = /*  */ {
        // (2) 找到了：不动表，复制一份 link，状态码用 StatusCode::OK，交回去
        return /*  */;
    }
    let id = encode(links.len());
    let link = Link { id: id.clone(), target: body.target, visits: 0 };
    links.insert(id, link.clone());
    Ok((StatusCode::CREATED, Json(link)))
}
```

**第 2 步**：提示，分两处：

- **(1)** 写 `links.values().find(|link| link.target == body.target)`。`find` 是第 12 章的“找到第一条符合条件的”。括号里是一条闭包，对每条链接问一句“目标网址一样吗”。找到了交回 `Some(…)`，找不到交回 `None`（第 6 章讲过）。它和前面“把短码变回编号”那一节里的 `ALPHABET.find(ch)` 只是同名，不是一回事。那个是字符串上的 `find`，找的是字符，括号里放一个字符。这个是列表上的 `find`，括号里放一条闭包。`if let Some(link) = …` 只在找到时才走进花括号。
- **(2)** 照着函数最后一行的样子写，改两处。`StatusCode::CREATED` 换成 `StatusCode::OK`。`Json(…)` 里放的不该是表里那一条，该是它的副本。想想复制一个值用什么方法，前面讲过很多次。分号已经在空位的外面，不用再打。这一行自己写，写完对照参考答案。

**第 3 步**：按 Ctrl+C 停掉旧的服务。运行 `cargo test`，原来的 3 个测试应该照样通过。再 `cargo run`，等它印出 `listening on …`。服务刚启动，登记簿是空的，这时做正好。在另一个终端把下面三条命令依次打一遍。前两条是同一个网址发两次，第三条是没见过的网址。只抄了状态行和正文，别的响应头省略了：

```bash
$ curl -i -X POST http://127.0.0.1:3000/links -H "content-type: application/json" -d '{"target":"https://www.rust-lang.org"}'
HTTP/1.1 201 Created
{"id":"0","target":"https://www.rust-lang.org","visits":0}
$ curl -i -X POST http://127.0.0.1:3000/links -H "content-type: application/json" -d '{"target":"https://www.rust-lang.org"}'
HTTP/1.1 200 OK
{"id":"0","target":"https://www.rust-lang.org","visits":0}
$ curl -i -X POST http://127.0.0.1:3000/links -H "content-type: application/json" -d '{"target":"https://docs.rs"}'
HTTP/1.1 201 Created
{"id":"1","target":"https://docs.rs","visits":0}
```

前两次的状态码，先是 `201`，再是 `200`。两次的 `"id"` 相同，都是 `0`。第三次是 `201`，短码是 `1`。

<details>
<summary>🔑 参考答案</summary>

```rust,ignore
// Rust —— 答案：create_link 的开头几行，后面的代码不变
    validate(&body.target)?;
    let mut links = store.lock().unwrap();
    if let Some(link) = links.values().find(|link| link.target == body.target) {
        return Ok((StatusCode::OK, Json(link.clone())));
    }
    let id = encode(links.len());
```

上面这段 Rust 代码做的事：先拿钥匙进房间，再用 `find` 在表里找目标网址相同的那条。找到了，复制一份，带着状态码 200 交回去，后面的代码不再执行。找不到才往下走，照样新建。表里那一份归表所有，所以回出去的是副本。

**关键要点**：先查再建，用 `return` 提前交回去。回给客户端的东西不能是表里那一份，要复制。

</details>
</details>

做完这两道题，再去挑战下一节“接下来往哪儿走”里的点子。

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
