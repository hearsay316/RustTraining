## 毕业项目进阶：保存到文件、删除短链和更多测试

> **你将学到什么：** 怎样让第 17 章的短链接服务在程序停下以后还记得自己的链接：用 serde 的 `Serialize` 和 `Deserialize` 让 `Link` 能存能读；用一个装着所有链接和文件路径的 `Store`，让 `load` 读文件（文件不存在就从空的开始），让 `save` 写文件；加一个删除接口 `DELETE /links/{id}`；再用 `tower::ServiceExt::oneshot` 多写几个测试。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **保存到文件**：把内存（程序运行时存放数据的地方，第 7 章讲过）里的数据写进硬盘上的一个文件，下次启动时再读回来。第 17 章的链接全记在内存里，程序一停就清空；存成文件以后就不会丢了。
> - **序列化 / 反序列化**：把数据打包成文字（这里是 JSON），把文字拆包还原成数据。serde 是负责这两件事的 crate（第 17 章讲过），`Serialize` 管前一件，`Deserialize` 管后一件。
> - **文件路径（path）**：一个文件在电脑上的位置加名字，比如 `C:\Users\Ming\AppData\Local\Temp\links.json`。
> - **临时文件夹**：操作系统放临时文件的文件夹。这一章 Rust 版的例子都把文件写在这里，免得弄乱你的项目文件夹。Express 版不同，它把文件放在项目文件夹里。
> - **`Store`（存储）**：这一章新加的结构体。第 17 章把存放链接的那张表叫存储，现在存储里除了所有链接，还放着账本文件的位置和一个计数器。计数器记着“下一个短码该用几号”。
> - **`DELETE`**：请求方法的一种，意思是“把这样东西删掉”。第 17 章用过 `GET` 和 `POST`。
> - **204**：状态码，意思是“办成了，但没有内容要返回”。
> - **`500`**：状态码，意思是“服务器自己出了毛病”，不是客户端的错。
> - **`oneshot`**：测试里把一条请求直接交给路由器的办法，不开端口（第 17 章讲过）。

第 17 章的服务有个大问题：链接全记在内存里，程序一停就全没了。这一章给它配一个账本文件：每改一次账就存一次，启动时再把账读回来。顺手加上删除接口，再多写几个测试。不需要新添任何依赖，接着第 17 章的项目往下做就行。

先打个比方。

> **💡 生活比喻**
> 第 17 章那本登记簿相当于一块白板：店一关门，白板一擦，账就没了。现在给它配一个笔记本。每次改完白板，都把整块白板抄进笔记本；每天开门以前，先翻笔记本，把上次的账抄回白板。笔记本的第一页还写着“下一个该发几号”，不然第二天从头重新发号，就会和昨天发出去的号撞车。
>
> 对应到程序里：白板是内存里的链接表；笔记本是 `links.json` 文件；抄进笔记本是 `save()`；开门抄回白板是 `load()`；第一页上的数字是计数器。

### Express 版本：把链接存成 JSON 文件

先看 Express 版怎么做。下面只列出和第 17 章不同的地方：新加的几块，开头一行标着“新增”；没标的 `links` 和 `counter` 两行是从第 17 章原样带来的，放在这里好让上下文连得上。`encode`、`isHttpUrl` 和查统计的处理函数都没变。另外两个处理函数（创建链接、跳转）里，改完账以后各加了一行 `save()`。

```js
// JavaScript —— Express 版进阶：只列出和第 17 章不同的地方，标着“新增”
import fs from "node:fs";               // 新增：Node 自带的模块，管文件

const FILE = "links.json";              // 新增：账本文件，放在项目的文件夹里
const links = new Map();                // 短码 → { id, target, visits }
let counter = 0;

function save() {                       // 新增：把计数器和所有链接写成 JSON
  fs.writeFileSync(FILE, JSON.stringify({ counter, links: [...links.values()] }, null, 2));
}

if (fs.existsSync(FILE)) {              // 新增：启动时账本文件已经在了，就把账读回来
  const saved = JSON.parse(fs.readFileSync(FILE, "utf8"));
  counter = saved.counter;
  for (const link of saved.links) links.set(link.id, link);
}

app.delete("/links/:id", (req, res) => {   // 新增：删除接口
  if (!links.delete(req.params.id)) return res.status(404).json({ error: "no such link" });
  save();                               // 新增：改完账就存一次
  res.status(204).end();                // 204：办成了，但没有内容要返回
});
```

上面这段 JavaScript 代码做的事：`import fs from "node:fs"` 把 Node 自带的文件模块拿进来，相当于 Rust 标准库的 `std::fs`。`save` 把 `{ counter, links }` 这个对象写成 JSON。花括号里是这个对象的两项：`counter` 和 `links`。这是 `{ counter: counter, links: links }` 的省略写法，一项的名字和变量名相同时，只写一次。其中 `links` 这一项的值是 `[...links.values()]`，它把表里的每一条链接摊开、装进一个数组（`Map` 没法直接变成 JSON，数组可以）；`JSON.stringify(…, null, 2)` 负责打包，最后的 `2` 表示每层缩进两个空格；`fs.writeFileSync(FILE, …)` 把文字整个写进文件。开头那个 `if` 只在启动时运行一次：`fs.existsSync(FILE)` 问一句“账本在吗”，在的话用 `fs.readFileSync(FILE, "utf8")` 读成一段文字，`JSON.parse` 拆回对象，再把每条链接放回表里，把计数器恢复成存档时的值。

最后是删除接口。`app.delete("/links/:id", …)` 登记 `DELETE` 请求，路径里的 `:id` 就是短码。`links.delete(…)` 是 `Map` 的删除方法：删掉了返回 `true`，没有这条返回 `false`，所以回 `404`。成功时回 `204`，`.end()` 表示响应到此为止、没有正文。还有一条规矩要记住：每次改完账都要调用一次 `save()`，漏掉一处，那一处改动就进不了文件。

***

## 用 Rust 把它做出来

> **📖 名词解释**
> - **`std::fs`**：Rust 标准库里管文件的模块（`fs` 是 file system，文件系统）。`std::fs::write` 写文件，`std::fs::read_to_string` 把整个文件读成一个 `String`。
> - **`PathBuf`**：装着一条文件路径的类型。`std::env::temp_dir()` 交回临时文件夹的路径，`.join("文件名")` 给它拼上一个文件名；要打印它，用 `path.display()`，它把路径变成能给人看的文字。
> - **`std::io::Error`、`ErrorKind` 和 `std::io::Result<T>`**：读写文件失败时交回的错误，它的“种类”，以及装着这种错误的 `Result`。`std::io::Result<T>` 是标准库起好的 Result 别名（第 9.1 章讲过），意思就是 `Result<T, std::io::Error>`。文件不存在时，错误的种类是 `ErrorKind::NotFound`。
> - **`let _ = …`**：故意不看一个 `Result`。比如删一个可能本来就没有的文件，成不成都不要紧。

### 第 1 步：让 `Link` 能存、能读

第 17 章的 `Link` 只派生了 `Serialize`：它能变成 JSON 发出去，却不能从 JSON 变回来。加上 `Deserialize`，两个方向就都通了。`Serialize` 把一条 `Link` 打包成下面这样的文字（`serde_json::to_string_pretty`，第 15.1 章讲过），`Deserialize` 把这样的文字拆回一条 `Link`（`serde_json::from_str`）。账本文件里的每一条链接，存的就是这样的文字：

```json
{
  "id": "3d7",
  "target": "https://www.rust-lang.org",
  "visits": 4
}
```

### 第 2 步：会保存、会删除的完整服务

下面是新的 `src/main.rs`，整个替换第 17 章的版本（那三个旧测试先抄到别处留着，第 3 步要把它们搬回来）。和第 17 章不同的地方，注释里标着“新增”或“改了”；文件末尾的 `mod tests` 是第 3 步的内容。

```rust
// Rust —— src/main.rs：会保存的短链接服务，测试放在文件末尾
use axum::{extract::{Path, State}, http::StatusCode, response::{IntoResponse, Redirect}, routing::{delete, get, post}, Json, Router};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(Clone, Serialize, Deserialize)]      // 改了：多了 Deserialize，一条 Link 才能从文件里读回来
struct Link {
    id: String,
    target: String,
    visits: u64,
}

#[derive(Deserialize)]
struct CreateLink {
    target: String,
}

#[derive(Serialize, Deserialize)]            // 新增：写进文件的、从文件读回来的，就是这一份
struct Data {
    counter: usize,                          // 下一条链接的编号
    links: HashMap<String, Link>,            // 短码 → 链接
}

struct Store {                               // 新增：第 17 章的 `type Store = Arc<Mutex<HashMap<…>>>` 换成了它
    path: PathBuf,                           // 账本文件放在哪儿；这一项不写进文件
    data: Data,                              // 现在记着的账
}

impl Store {
    fn load(path: PathBuf) -> std::io::Result<Store> {
        let data = match std::fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text)?,                        // 文件在：把内容读回来
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Data { counter: 0, links: HashMap::new() },   // 文件不在：从一本空账开始
            Err(e) => return Err(e),                                         // 别的毛病（比如没有权限）：交给调用的人
        };
        Ok(Store { path, data })
    }

    fn save(&self) -> std::io::Result<()> {
        let text = serde_json::to_string_pretty(&self.data).unwrap();        // 打包自己内存里的数据，不会失败
        std::fs::write(&self.path, text)                                     // 文件不在就新建，在就整个覆盖
    }
}

#[derive(Debug, thiserror::Error)]
enum ApiError {
    #[error("target must be an http or https URL")]
    InvalidUrl,
    #[error("no such link")]
    NotFound,
    #[error("could not save the links file")]                                // 新增：写文件失败
    Save(#[from] std::io::Error),                                            // save() 交回的 io::Error，由 ? 自动装进这里
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let status = match self {
            ApiError::InvalidUrl => StatusCode::BAD_REQUEST,
            ApiError::NotFound => StatusCode::NOT_FOUND,
            ApiError::Save(_) => StatusCode::INTERNAL_SERVER_ERROR,          // 500：服务器自己出了毛病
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

type Shared = Arc<Mutex<Store>>;           // 改了：锁着的不再是一张表，而是整个存储

async fn create_link(State(store): State<Shared>, Json(body): Json<CreateLink>) -> Result<(StatusCode, Json<Link>), ApiError> {
    validate(&body.target)?;
    let mut store = store.lock().unwrap();
    let id = encode(store.data.counter);          // 改了：短码由计数器算出来，不再用 len()
    store.data.counter += 1;                      // 这个编号用掉了
    let link = Link { id: id.clone(), target: body.target, visits: 0 };
    store.data.links.insert(id, link.clone());    // 表里存一份，回答还要一份
    store.save()?;                               // 新增：记完账就存一次
    Ok((StatusCode::CREATED, Json(link)))
}

async fn redirect(State(store): State<Shared>, Path(id): Path<String>) -> Result<Redirect, ApiError> {
    let mut store = store.lock().unwrap();
    let link = store.data.links.get_mut(&id).ok_or(ApiError::NotFound)?;
    link.visits += 1;
    let target = link.target.clone();            // link 最后一次被使用：它对表的借用到这里结束
    store.save()?;                               // 新增：访问次数变了，也要存
    Ok(Redirect::temporary(&target))
}

async fn stats(State(store): State<Shared>, Path(id): Path<String>) -> Result<Json<Link>, ApiError> {
    let store = store.lock().unwrap();
    let link = store.data.links.get(&id).ok_or(ApiError::NotFound)?;
    Ok(Json(link.clone()))
}

async fn remove_link(State(store): State<Shared>, Path(id): Path<String>) -> Result<StatusCode, ApiError> {
    let mut store = store.lock().unwrap();
    store.data.links.remove(&id).ok_or(ApiError::NotFound)?;   // 删掉了是 Some；没有这条链接就是 None，回 404
    store.save()?;                                            // 新增：删掉以后也要存
    Ok(StatusCode::NO_CONTENT)                                // 204：办成了，但没有内容要返回
}

fn app(store: Shared) -> Router {                   // 改了：账本由调用的人交进来
    Router::new()
        .route("/links", post(create_link))
        .route("/links/{id}", delete(remove_link))  // 新增：axum 0.8 里，路径参数写在花括号里
        .route("/{id}", get(redirect))
        .route("/stats/{id}", get(stats))
        .with_state(store)
}

#[tokio::main]
async fn main() {
    let store = Store::load(std::env::temp_dir().join("links.json")).expect("could not read the links file");
    println!("saving links to {}", store.path.display());               // 把账本文件的位置打印出来
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("listening on http://127.0.0.1:3000");
    axum::serve(listener, app(Arc::new(Mutex::new(store)))).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;                 // 把 `oneshot` 引进来

    fn fresh_app(name: &str) -> Router {   // 改了：一本新账本，配一个路由器（原来是不带参数的 app()）
        let path = std::env::temp_dir().join(name);   // 每个测试用自己的文件，互不打扰
        let _ = std::fs::remove_file(&path);          // 上次留下的先删掉；本来就没有也不要紧
        app(Arc::new(Mutex::new(Store::load(path).unwrap())))
    }

    async fn body_of(response: axum::response::Response) -> String {
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    fn post_link(target: &str) -> Request<Body> {
        Request::builder().method("POST").uri("/links").header("content-type", "application/json")
            .body(Body::from(format!(r#"{{"target":"{target}"}}"#))).unwrap()
    }

    fn delete_link(id: &str) -> Request<Body> {
        Request::builder().method("DELETE").uri(format!("/links/{id}")).body(Body::empty()).unwrap()
    }

    #[tokio::test]
    async fn create_then_delete() {
        let app = fresh_app("links-test-delete.json");
        let response = app.clone().oneshot(post_link("https://www.rust-lang.org")).await.unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);

        let response = app.clone().oneshot(delete_link("0")).await.unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);            // 删掉了：204

        let request = Request::builder().uri("/stats/0").body(Body::empty()).unwrap();
        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);             // 再查它：404
    }

    #[tokio::test]
    async fn deleting_a_missing_link_is_404() {
        let response = fresh_app("links-test-missing.json").oneshot(delete_link("nope")).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert_eq!(body_of(response).await, r#"{"error":"no such link"}"#);
    }

    #[tokio::test]
    async fn saved_links_load_again() {
        let app = fresh_app("links-test-save.json");
        app.clone().oneshot(post_link("https://www.rust-lang.org")).await.unwrap();
        app.oneshot(post_link("https://doc.rust-lang.org")).await.unwrap();

        let path = std::env::temp_dir().join("links-test-save.json");     // 和 fresh_app 用的是同一个文件
        let reopened = Store::load(path).unwrap();                        // 模拟一次重启：从文件里读回来
        assert_eq!(reopened.data.counter, 2);
        assert_eq!(reopened.data.links["0"].target, "https://www.rust-lang.org");
        assert_eq!(reopened.data.links["1"].target, "https://doc.rust-lang.org");
    }
}
```

**存储 `Store`**：第 17 章锁在 `Mutex` 里的，是一张表 `HashMap<String, Link>`。现在要记的东西多了一样：下一个短码的编号。所以新加一个结构体 `Data`，把计数器和表装在一起，再把 `Data` 和文件路径装进 `Store`。只有 `Data` 派生了 `Serialize` 和 `Deserialize`：文件里写的是账，文件放在哪儿是程序自己的事，不写进去。第 17 章叫 `Store` 的那个类型别名（`Arc<Mutex<HashMap<…>>>`）改名为 `Shared`，因为 `Store` 这个名字现在让给了新的结构体。

`load` 读文件，分三种情况。文件在，就把文字拆包成 `Data`；拆包失败时，那一行末尾的 `?` 把 JSON 的错误也转成 `io::Error` 交上去。文件不在，从一本空账开始。别的毛病，比如没有权限，原样交给调用的人。`save` 先把 `self.data` 打包成文字，再整个写进文件。

**处理函数**：`create_link` 里的短码改由计数器算出来，用掉一个编号，就把计数器加一。会改账的三个处理函数（新建、跳转、删除）都调用一次 `store.save()?`。写文件可能失败，比如磁盘满了，或者没有写权限。这样的失败要用 `Result` 交出去，不能 `unwrap()`（第 9 章讲过）。`save()` 失败时交回的是 `io::Error`，`?` 一看到它，就把它装进 `ApiError::Save` 再返回，这个转换由 `#[from]` 替你写好（第 9.1 章讲过）。`Save` 对应的状态码是 `500`：服务器自己出了毛病，不是客户端的错。客户端收到的是 `500` 和 `{"error":"could not save the links file"}`。

`redirect` 里多了一行 `let target = link.target.clone();`，因为 `link` 还借着表，而 `save()` 要借用整个 `store`。`link` 最后一次被使用就是这一行，借用到这里就结束了（第 7 章讲过），下一行才能调用 `save()`。

**删除接口**：`remove_link` 调用表的 `remove`（第 5 章讲过，它交回一个 `Option`）。删掉了是 `Some(链接)`，`?` 放行；没有这条链接是 `None`，`ok_or` 把它变成 `ApiError::NotFound`，回答 `404` 和 `{"error":"no such link"}`。成功时不返回链接，只返回状态码 `204`。登记路由的那一行是 `.route("/links/{id}", delete(remove_link))`：`delete` 和 `get`、`post` 是一家人，都来自 `axum::routing`。路径参数写在花括号里，这是 axum 0.8 的写法，`/links/{id}` 能匹配 `/links/0`。

**串起来**：`app` 现在要接收账本，所以写成 `app(store)`。`main` 先用 `std::env::temp_dir().join("links.json")` 拼出账本文件的位置：临时文件夹里的 `links.json`。再用 `Store::load` 读它，文件还没有就从一本空账开始。最后把账本包进 `Arc::new(Mutex::new(…))` 交给 `app`。`expect` 带了一句说明：读不了账本（比如文件被人改坏了）就停下，这比带着半本账开始服务要好。

用 `cargo run` 启动服务。它会先打印 `saving links to …`，省略号处是账本文件的路径，Windows 上是 `C:\Users\你的用户名\AppData\Local\Temp\links.json` 这样的样子，别的系统上位置不同。接着打印 `listening on http://127.0.0.1:3000`。让它一直运行，再开第二个终端来试。下面的结果前提是临时文件夹里还没有 `links.json`。如果你之前用这个程序存过链接，比如把这一节重做了一遍，新短码会接着上次的编号往下排，和这里不一样；想从 `0` 开始，就先停掉服务，删掉这个文件，再启动。带 `-i` 的三次只抄了状态行，响应头都省略了：

```bash
$ curl -i -X POST http://127.0.0.1:3000/links -H "content-type: application/json" -d '{"target":"https://www.rust-lang.org"}'
HTTP/1.1 201 Created
{"id":"0","target":"https://www.rust-lang.org","visits":0}
$ curl -i -X POST http://127.0.0.1:3000/links -H "content-type: application/json" -d '{"target":"https://doc.rust-lang.org"}'
HTTP/1.1 201 Created
{"id":"1","target":"https://doc.rust-lang.org","visits":0}
$ curl -i -X DELETE http://127.0.0.1:3000/links/0
HTTP/1.1 204 No Content
$ curl http://127.0.0.1:3000/stats/0
{"error":"no such link"}
```

删除 `0` 号得到 `204`，不带正文；再查它，已经是 `404`。现在按 Ctrl+C 停掉服务，等一两秒，再 `cargo run` 启动一次，然后：

```bash
$ curl http://127.0.0.1:3000/stats/1
{"id":"1","target":"https://doc.rust-lang.org","visits":0}
$ curl -X POST http://127.0.0.1:3000/links -H "content-type: application/json" -d '{"target":"https://blog.rust-lang.org"}'
{"id":"2","target":"https://blog.rust-lang.org","visits":0}
```

服务重启过，`1` 号还在；新链接的短码是 `2`，没有从 `0` 重新开始。这就是账本文件的作用。打开启动时打印的那个文件，能看到里面是一个带 `counter` 和 `links` 两项的 JSON 对象。

### 第 3 步：更多测试

第 17 章的测试每次都调用 `app()`，从一张空表开始。现在 `app` 要接收账本，所以测试得先造一本：`fresh_app` 删掉临时文件夹里同名的旧文件，再用 `Store::load` 读出一本新账本，交给 `app`。每个测试用自己的文件名，几个测试同时跑，也不会翻到别人的账。`post_link` 和 `delete_link` 是两个小帮手，省得每个测试都写一遍 `Request::builder()`；`post_link` 用 `format!` 拼出正文，里面的 `{{` 和 `}}` 会变成一对普通的花括号。

清单里多了三个测试。`create_then_delete` 先新建一条链接，再删掉它，断言状态码是 `204`，最后查它的统计，断言是 `404`。`deleting_a_missing_link_is_404` 删一个不存在的短码 `nope`，断言 `404` 和那句错误信息。`saved_links_load_again` 新建两条链接以后不发请求，直接用 `Store::load` 把同一个文件再读一遍，断言计数器和两条链接都和刚才存进去的一样：这就是“重启”在测试里的样子。

第 17 章的三个旧测试也留着，搬进 `mod tests`：把它们粘到最后一个 `}` 之前，也就是 `mod tests { … }` 的花括号里面。其中两个用到了 `app()`：把每一处 `app()` 换成 `fresh_app("一个只属于这个测试的文件名")`，比如 `fresh_app("links-test-create.json")`，文件名不要和上面三个测试用的重复；其余不动。搬完一共是 6 个测试。运行 `cargo test`（几行的先后顺序每次可能不一样）：

```text
running 6 tests
test tests::base62_counts_like_a_number_system ... ok
test tests::deleting_a_missing_link_is_404 ... ok
test tests::errors_carry_a_status_and_a_message ... ok
test tests::create_then_delete ... ok
test tests::create_redirect_and_stats ... ok
test tests::saved_links_load_again ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
```

这些测试会在临时文件夹里留下几个账本文件，名字都以 `links-test-` 开头（`links-test-create.json`、`links-test-delete.json` 等）。它们只是测试用的，可以随手删掉；不删也不影响程序，因为下一个测试一开始就会把自己用的那个文件换掉。

### 常见错误

**错误一：用 `unwrap()` 读账本，第一次启动就 panic。**

```rust,ignore
// Rust —— ❌ 账本文件还没创建时，程序一启动就停下
fn main() {
    let path = std::env::temp_dir().join("no-such-file.json");
    let text = std::fs::read_to_string(&path).unwrap();   // ❌ 文件不存在，unwrap() 就 panic
    println!("{text}");
}
```

```text
thread 'main' (41904) panicked at src\main.rs:4:47:
called `Result::unwrap()` on an `Err` value: Os { code: 2, kind: NotFound, message: "系统找不到指定的文件。" }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

只看 `kind: NotFound`：错误的种类是“没找到”。第一次启动时账本文件还不存在，这是正常情况，不是程序写错了，所以不能 `unwrap()`。别的几样随机器、系统和 Rust 的版本变化，和你的屏幕对不上也不要紧。`src\main.rs:4:47` 是出事的位置：`src` 文件夹里 `main.rs` 的第 4 行，47 是这一行里从左边数的第几个字符，正好是 `unwrap` 的开头；中间的反斜杠是 Windows 的写法，别的系统上是 `src/main.rs`。`'main'` 后面括号里的数字是线程的编号，每次运行都不一样，有的 Rust 版本不印这个编号。`message` 那一句是操作系统说的：英文版的 Windows 上是 `The system cannot find the file specified.`，macOS 和 Linux 上是 `No such file or directory`。

```rust
// Rust —— ✅ 先看错误是哪一种：NotFound 只说明“还没有账本”
fn main() {
    let path = std::env::temp_dir().join("no-such-file.json");
    match std::fs::read_to_string(&path) {
        Ok(text) => println!("{text}"),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => println!("还没有账本，从空的开始"),
        Err(e) => panic!("读不了账本文件：{e}"),
    }
}
```

`Store::load` 用的就是这个 `match`，只是把三种情况的结果换成了 `Data`：文件不在，交回一本空账；别的错误才往上交。

**错误二：照着旧教程，把路径写成 `:id`。**

```rust,ignore
// Rust —— ❌ axum 0.7 及以前是这么写的，0.8 不再接受
use axum::{extract::Path, routing::delete, Router};

async fn remove_link(Path(id): Path<String>) -> String {
    format!("removed {id}")
}

fn main() {
    let _: Router = Router::new().route("/links/:id", delete(remove_link));   // ❌ 冒号
    // 上面那一行改成 .route("/links/{id}", delete(remove_link)) 就对了     // ✅ 花括号
    println!("路由登记好了");
}
```

```text
thread 'main' (38436) panicked at src\main.rs:9:35:
Path segments must not start with `:`. For capture groups, use `{capture}`. If you meant to literally match a segment starting with a colon, call `without_v07_checks` on the router.
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

这不是编译错误：编译器不懂 axum 的路径写法，程序照样编译通过，直到登记路由的那一行才 panic。`9:35` 指的是这一小块的第 9 行，也就是调用 `.route(…)` 的地方；在你自己的项目里，这个行号会变成你写那一行的地方，不用管它。第一行里会变的几样，和上一个错误一样。第二行那句报错是 axum 自己说的，哪种系统上都一样。报错的第二行就是答案：路径里“这一段写什么都行”的部分叫捕获组（capture group），要写在花括号里，比如 `{id}`。网上的教程如果用的是 axum 0.7 或更早的版本，会写成 `:id`，照抄就会看到这个 panic。前面 Express 版里的 `:id` 是 JavaScript 那边的写法，没有变。

### 深入一点：计数器为什么也要存进文件

> **💡 生活比喻**
> 银行的叫号机如果记性不好，会出两种岔子。一种是它不记“叫到几号了”，只数“大厅里还站着几个人”：有人办完走了，它就往回发号，把正在等着的人手里的号再发一遍。另一种是它每天早上都清零：今天的一号，和昨天还没办完的那位客人手里的号一样。
>
> 对应到程序里：叫号机是编号的办法；“大厅里还站着几个人”是 `links.len()`；每天清零的叫号机，是没存进文件的计数器。

第 17 章用 `links.len()`（现在有几条链接）当编号。那时没有删除，这个数只会变大，所以没问题。这一章加了删除，它就靠不住了。把三种办法放在一个程序里看（演示里直接用十进制数字当短码，省掉 `encode`）：

```rust
// Rust —— 三种编号办法，只有第三种经得起“删除”和“重启”
use std::collections::HashMap;

fn main() {
    let mut links = HashMap::new();                   // 短码 → 长网址
    for number in 0..3 {
        links.insert(number.to_string(), format!("旧的链接 {number}"));   // 先建三条链接：0、1、2
    }
    links.remove("1");                                // 然后删掉 1

    let next = links.len();                           // ❌ 办法一：拿“现在有几条”当编号
    links.insert(next.to_string(), String::from("新的链接"));
    println!("{:?}", links.get("2"));                 // Some("新的链接") —— 原来的 2 被悄悄盖掉了

    let next = 0;                                     // ❌ 办法二：计数器没存进文件，重启以后又从 0 开始
    links.insert(next.to_string(), String::from("更新的链接"));
    println!("{:?}", links.get("0"));                 // Some("更新的链接") —— 0 也被盖掉了

    let next = 3;                                     // ✅ 办法三：计数器存进了文件，读回来是 3
    println!("{}", links.contains_key(&next.to_string()));   // false —— 编号 3 还没人用过
}
```

`len()` 删掉一条就变小，计数器重启就归零：前两种办法都会把别人的短码再发一次。所以这一章把 `counter` 和链接存在同一个文件里，`load` 读回链接，也读回计数器。Express 版的 `save` 把 `counter` 写进文件，也是这个原因。测试 `saved_links_load_again` 断言 `counter` 是 2，查的就是这件事。

想检查自己的程序有没有这两种毛病，做两个实验就够了：删掉一条链接再新建一条，看新短码会不会和还留着的那条重复；重启服务再新建一条，看会不会盖掉旧的。

还有一个细节要知道：`save` 失败时（比如磁盘满了，或者文件正被别的程序占着），内存里的账已经改了，文件里却还是旧的。于是刚新建的那条链接，在服务重启之前还能查到，重启以后就没了。这一章只是把失败告诉调用的人（回 `500`），没有再把内存里的账改回去；要做得更严谨，就得等文件写成功以后再改内存里的账。

这个办法也有极限。链接多到几十万条的时候，每改一次就把整本账重写一遍会变慢；几个进程同时用同一个文件，一把 `Mutex` 也管不住。到那时候，就该把账本换成数据库了。

> 📌 **另请参阅：** [第 17 章 — 综合大项目：做一个短链接服务](ch17-capstone-project.md) 讲的是这个服务的来历：数据模型、提取器和 `oneshot` 测试的写法；[第 14.1 章 — 测试](ch14-1-testing.md) 讲测试放在哪里、怎样筛选和运行。

---

## 练习

<details>
<summary><strong>🏋️ 练习：把你自己的数据存成文件</strong>（点击展开）</summary>

**挑战**：照着这一章的办法，把一种你自己选的东西写进文件，再读回来。参考答案选的是一首歌。

1. 定义一个结构体，至少有两个字段，给它派生 `Serialize` 和 `Deserialize`。
2. 用 `std::env::temp_dir().join("…")` 拼出一个路径。把数据打包成 JSON 写进这个文件，再把文件读成一个 `String`，拆包回结构体。
3. 打印拆包以后的数据，最后删掉这个文件。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 练习答案：把一首歌的信息写进文件，再读回来
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]       // 两个都派生：能存，也能读
struct Song {
    title: String,
    seconds: u32,
}

fn main() {
    let song = Song { title: String::from("Rust Belt"), seconds: 181 };
    let path = std::env::temp_dir().join("song.json");
    let text = serde_json::to_string_pretty(&song).unwrap();     // ① 打包成 JSON 文字
    std::fs::write(&path, &text).unwrap();                        // ② 写进文件
    let text = std::fs::read_to_string(&path).unwrap();           // ③ 读回来
    let back: Song = serde_json::from_str(&text).unwrap();        // ④ 拆包成 Song
    println!("{} {}", back.title, back.seconds);                  // Rust Belt 181
    std::fs::remove_file(&path).unwrap();                         // 收拾干净
}
```

**关键要点**：能存靠 `Serialize`，能读靠 `Deserialize`，两个都要派生；文件里存的就是 JSON 文字，所以任何派生了这两个的结构体，都能用同样的办法存和读。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：得分榜的存和读</strong>（点击展开）</summary>

**挑战**：照着 `Store` 的 `load` 和 `save`，给一个得分榜写“存”和“读”两个函数。结构体 `Score` 参考答案里已经定义好了：`name` 是名字，`points` 是分数。函数签名里的 `&Path` 是借来用的一条文件路径：`PathBuf` 自己拥有一条路径，`Path` 是借来看的那一种，好比 `String` 和 `&str` 的关系。

1. `fn save_scores(path: &Path, scores: &[Score]) -> std::io::Result<()>`：把整个列表打包成 JSON 文字，写进文件。
2. `fn load_scores(path: &Path) -> std::io::Result<Vec<Score>>`：读出文件并拆包；文件不存在时返回一个空的 `Vec`；别的错误照常交给调用的人。
3. 在 `main` 里先用一个还不存在的路径调用 `load_scores`（应该得到 0 个得分），再存两条得分、读回来，打印第二条的名字和分数。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 练习答案：把得分榜写进文件，再读回来
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Serialize, Deserialize)]
struct Score {
    name: String,
    points: u32,
}

fn save_scores(path: &Path, scores: &[Score]) -> std::io::Result<()> {
    let text = serde_json::to_string_pretty(scores).unwrap();            // 整个列表打包成 JSON
    std::fs::write(path, text)
}

fn load_scores(path: &Path) -> std::io::Result<Vec<Score>> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(serde_json::from_str(&text)?),                             // 文件在：拆包成一个列表
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),     // 文件不在：还没有得分
        Err(e) => Err(e),                                                         // 别的毛病：交给调用的人
    }
}

fn main() {
    let path = std::env::temp_dir().join("scores.json");
    let _ = std::fs::remove_file(&path);                                  // 上次留下的文件先删掉
    println!("{}", load_scores(&path).unwrap().len());                     // 0 —— 文件还不存在：从空的开始
    let scores = [
        Score { name: String::from("Ada"), points: 9 },
        Score { name: String::from("Grace"), points: 10 },
    ];
    save_scores(&path, &scores).unwrap();
    let back = load_scores(&path).unwrap();
    println!("{} {}", back[1].name, back[1].points);                       // Grace 10
    std::fs::remove_file(&path).unwrap();                                  // 收拾干净
}
```

**关键要点**：在存数据的程序里，“文件不存在”常常不是错误，而是“还没有数据”。用 `match` 加上 `e.kind() == std::io::ErrorKind::NotFound`，把它和真正的错误分开。

</details>
</details>

***
