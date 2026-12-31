## 毕业项目进阶：保存到文件、删除短链和更多测试

> **你将学到什么：** 怎样让第 17 章的短链接服务在程序停下以后还记得自己的链接：给 `Link` 加上 `Deserialize`，让它能存进文件、也能从文件读回来；用一个装着所有链接和文件路径的 `Store`，让 `load` 读文件、`save` 写文件；加一个删除接口 `DELETE /links/{id}`；再用 `tower::ServiceExt::oneshot` 多写几个测试。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **保存到文件**：把程序记在内存里的数据写进硬盘上的一个文件，下次启动时再读回来。内存是程序运行时放东西的地方，第 7 章讲过。第 17 章的链接全记在内存里，程序一停就清空。存成文件以后就不会丢了。
> - **序列化 / 反序列化**：把数据打包成文字（这里是 JSON），把文字拆包还原成数据。serde 是负责这两件事的 crate（包），第 17 章讲过。`Serialize` 管前一件，`Deserialize` 管后一件。
> - **文件路径（path）**：一个文件在电脑上的位置加名字，比如 `C:\Users\Ming\AppData\Local\Temp\links.json`。
> - **临时文件夹**：操作系统放临时文件的文件夹。这一章 Rust 版的例子都把文件写在这里，免得弄乱你的项目文件夹。Express 版不同，它把文件放在项目文件夹里。
> - **`Store`（存储）**：这一章新加的结构体。第 17 章把存放链接的那张表叫存储。现在存储里除了所有链接，还放着账本文件的位置和一个计数器。计数器记着“下一个短码该用几号”。
> - **`DELETE`**：请求方法的一种，意思是“把这样东西删掉”。第 17 章用过 `GET` 和 `POST`。
> - **204**：状态码，意思是“办成了，但没有内容要返回”。
> - **500**：状态码，意思是“服务端自己出了毛病”，不是客户端的错。
> - **`oneshot`**：测试里把一条请求直接交给路由器的办法，不开端口。第 17 章讲过。

第 17 章的服务有个大问题：链接全记在内存里，程序一停就全没了。每次重启，第一条链接的短码总是 `0`。这一章给它配一个账本文件：每改一次账就存一次，启动时再把账读回来。顺手加上删除接口，再多写几个测试。不需要新添任何依赖，接着第 17 章的项目往下做就行。

先打个比方。

> **💡 生活比喻**
> 第 17 章那本登记簿，相当于一块白板。店一关门，白板一擦，账就没了。现在给它配一个笔记本。每次改完白板，都把整块白板抄进笔记本。每天开门以前，先翻笔记本，把上次的账抄回白板。笔记本的第一页还写着“下一个该发几号”。不然第二天从头重新发号，就会和昨天发出去的号撞车。
>
> 对应到程序里：白板是内存里的链接表。笔记本是 `links.json` 文件。抄进笔记本是 `save()`。开门抄回白板是 `load()`。第一页上的数字是计数器。

### 从哪一版接着做

这一章接着第 17 章的项目 `url-shortener` 往下做。不新建项目，也不装新的 crate。

起点是第 17 章正文最后能跑的那一份 `src/main.rs`。也就是做完“第 3 步：完整的服务”和“第 4 步：测试”以后的样子。它有这几样：

- `Cargo.toml` 里装着 axum、tokio、serde、serde_json、thiserror。测试用的 tower 也在。
- `type Store = Arc<Mutex<HashMap<String, Link>>>;` 这一行，给存储起了别名。
- 三个处理函数：`create_link`、`redirect`、`stats`。短码用 `encode(links.len())` 算。
- `app()` 不带参数，自己造一本空登记簿。
- 文件末尾的 `mod tests` 里有三个测试。

动手之前先确认一下。提示符的最后是 `url-shortener` 的时候，运行 `cargo test`。最后一行应该是 `test result: ok. 3 passed`。提示符停在别的文件夹的话，先 `cd url-shortener`。

做过第 17 章“进阶”各节和练习的读者，接着做也不妨碍。有三处要留意：

- 加过 `decode` 函数的，不用动它。
- 加过 `/top` 和总览 `/stats` 的，第 2 步改完类型以后要跟着改两处。第 2 步末尾会单独说。
- 做过练习二“同一个网址不重复建链接”的，`create_link` 会被整个换成新的。“先查再建”的那几行也随之没了。想加回去：第 2 步换好新的 `create_link` 以后，把练习二答案里的 `if let` 那一段放在 `let mut store = store.lock().unwrap();` 的后面。段里的 `links.values()` 改成 `store.data.links.values()`。其余不用动。

动手之前再做三件事：

1. 按一下 Shift，或者点任务栏右下角的“中”，把输入法切到英文。代码里的括号、引号、分号，中文输入法打出来的电脑不认。
2. 备份。用编辑器打开 `src/main.rs`，点“文件”→“另存为”，存成 `main-backup.rs`，放在 `src` 文件夹外面。另存以后，编辑器里开着的就是这个备份了。先把 `src/main.rs` 重新打开，再往下改，不然九处会改在备份上。这一章要改九处，改乱了还能照着备份改回来。
3. 编辑器里开着 `url-shortener` 的 `src/main.rs`。终端开在 `url-shortener` 文件夹里，提示符的最后是 `url-shortener`。

### Windows 终端里怎么敲 curl

这一章要给服务发请求，用的是 `curl` 命令。它就是第 17 章名词表里的那个工具：在终端里给服务端发一条请求。书里的命令是照 Git Bash 的写法写的。macOS 和 Linux 的终端也是这个写法，照抄就行。第 2 章推荐 Windows 读者用 PowerShell 或 cmd。这两种终端里，命令要改一改才跑得通。照抄的话，服务会回 `400`，或者终端直接报错。

先说为什么。有一类请求带着正文，正文是一段 JSON，里面有双引号。书里用单引号把正文包起来，里面的双引号原样交给 `curl`。PowerShell 和 cmd 不认单引号包东西的写法。双引号到了它们手里，被当成“引号到这里结束”。于是 JSON 里的双引号没了，服务看不懂，回 `400`。

改法分两条，一样一条：

- **PowerShell**：`curl` 要写成 `curl.exe`。不写 `.exe`，PowerShell 会把它当成自己的另一个命令，报的错里说的是 `Invoke-WebRequest`。带 JSON 正文的那条，里面的双引号写成 `\"`。
- **cmd**：外层的单引号换成双引号，里面的双引号也写成 `\"`。

拿“新建一条链接”那条命令做例子。下面三行做的是同一件事：

```bash
$ curl -i -X POST http://127.0.0.1:3000/links -H "content-type: application/json" -d '{"target":"https://www.rust-lang.org"}'
$ curl.exe -i -X POST http://127.0.0.1:3000/links -H "content-type: application/json" -d '{\"target\":\"https://www.rust-lang.org\"}'
$ curl -i -X POST http://127.0.0.1:3000/links -H "content-type: application/json" -d "{\"target\":\"https://www.rust-lang.org\"}"
```

第 1 行是书上的写法，Git Bash 照它敲。第 2 行是 PowerShell 的写法，第 3 行是 cmd 的写法。`\"` 的意思是：这个双引号是正文里的字，不是用来包命令的。

不带正文的命令好办。比如查统计的 `curl http://127.0.0.1:3000/stats/1`，还有带 `-X DELETE` 的那条。cmd 里照书抄就行。PowerShell 里只要把 `curl` 改成 `curl.exe`。

怎么认出自己开的是哪种终端：提示符以 `PS` 开头的，是 PowerShell。提示符长得像 `C:\Users\你的用户名\url-shortener>` 的，是 cmd。提示符最后是 `$` 的，是 Git Bash 或者 macOS、Linux 的终端。

后面书里出现的每一条 `curl`，都照这几条规矩改。

### Express 版本：把链接存成 JSON 文件

先看 Express 版怎么做。只做了 Rust 部分、没做过 Express 版的读者，这一节可以跳过。直接看下面的“用 Rust 把它做出来”。

下面只列出和第 17 章不同的地方。行尾标着“新增”的，是新加的。没标的两行（`links` 和 `counter`）是从第 17 章原样带来的，放在这里好让上下文连得上。`encode`、`isHttpUrl` 和查统计的处理函数都没变。

```js
// JavaScript —— Express 版进阶：只列出和第 17 章不同的地方
import fs from "node:fs";               // 新增：Node 自带的模块，管文件

const FILE = "links.json";              // 新增：账本文件，放在项目的文件夹里
const links = new Map();                // 短码 → { id, target, visits }（第 17 章原有）
let counter = 0;                        // 第 17 章原有

function save() {                       // 新增：把计数器和所有链接写成 JSON
  fs.writeFileSync(FILE, JSON.stringify({ counter, links: [...links.values()] }, null, 2));
}
```

上面这段 JavaScript 代码做的事，一样一条：

- `import fs from "node:fs"`：把 Node 自带的文件模块拿进来，起名 `fs`。它相当于 Rust 标准库的 `std::fs`。
- `FILE` 是账本文件的名字。它在项目的文件夹里，不在临时文件夹里。
- `save` 是“存”。`JSON.stringify(…)` 负责打包，相当于 Rust 的 `serde_json::to_string_pretty`。最后的 `2` 表示每层缩进两个空格。
- 花括号里的 `{ counter, links: […] }` 是要存的两样东西。`counter` 是 `{ counter: counter }` 的省略写法：名字和变量名相同，只写一次。
- `links` 这一项的值是 `[...links.values()]`。`Map` 没法直接变成 JSON，数组可以，所以先摊开装进数组。这个写法第 17 章的 `/top` 那一节见过。
- `fs.writeFileSync(FILE, …)` 把文字整个写进文件。文件不在就新建，在就整个覆盖。

接着是启动时读账本，和删除接口：

```js
// JavaScript —— 接着上一段：启动时读账本，再加删除接口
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

- 开头的 `if` 只在启动时运行一次。`fs.existsSync(FILE)` 问一句“账本在吗”。
- 在的话，`fs.readFileSync(FILE, "utf8")` 把它读成一段文字。`JSON.parse` 再把文字拆回对象。
- `counter = saved.counter` 把计数器恢复成存档时的值。`for` 循环把每条链接放回表里。
- `app.delete("/links/:id", …)` 登记 `DELETE` 请求。路径里的 `:id` 就是短码。Express 这边写冒号，Rust 那边写花括号。
- `links.delete(…)` 是 `Map` 的删除方法。删掉了返回 `true`，没有这条返回 `false`。返回 `false` 就回 `404`。
- 成功时回 `204`。`.end()` 表示响应到此为止，没有正文。

往 `server.mjs` 里加的时候，位置这样放：`import fs` 那一行放在 `import express` 的下面。`const FILE` 放在 `let counter = 0;` 的下面。`save` 函数和那个 `if` 块放在 `app.post("/links", …)` 的前面。删除接口那段 `app.delete(…)`，放在 `app.listen(…)` 的前面就行。

还有一条规矩要记住：每次改完账，都要调用一次 `save()`。所以另外两个处理函数里各加一行：

```js
// JavaScript —— 另外两个处理函数里，各加一行 save()
  links.set(link.id, link);
  save();                               // 新增：记完账就存一次

  link.visits += 1;
  save();                               // 新增：访问次数变了，也要存
```

上面这块的第 3 行 `save();`，加在新建链接的处理函数里 `links.set(link.id, link);` 的后面。第 6 行的 `save();`，加在跳转的处理函数里 `link.visits += 1;` 的后面。漏掉一处，那一处改动就进不了文件。

想运行它，分三步：

1. 到运行 `node server.mjs` 的那个窗口按 Ctrl+C 停掉它，再运行一次 `node server.mjs`。node 不会自己重新读文件，不重启，跑的还是旧代码。
2. Rust 的服务这时不能开着，两个都要用 3000 端口。开着的话先按 Ctrl+C 停掉。
3. 再开一个终端，依次打下面的命令。命令里有 `'` 和 `"`，打之前先切英文输入法。用 PowerShell 或 cmd 的，照上一节的改法改一改再敲。带 `-i` 的三次只抄了状态行，响应头省略了：

```bash
$ curl -i -X POST http://127.0.0.1:3000/links -H "content-type: application/json" -d '{"target":"https://www.rust-lang.org"}'
HTTP/1.1 201 Created
{"id":"0","target":"https://www.rust-lang.org","visits":0}
$ curl -i -X POST http://127.0.0.1:3000/links -H "content-type: application/json" -d '{"target":"https://doc.rust-lang.org"}'
HTTP/1.1 201 Created
{"id":"1","target":"https://doc.rust-lang.org","visits":0}
$ curl -i -X DELETE http://127.0.0.1:3000/links/0
HTTP/1.1 204 No Content
```

打完前两条命令，项目文件夹里就有了 `links.json`。第三条删掉 `0` 号以后，用编辑器打开它，是这样的：

```json
{
  "counter": 2,
  "links": [
    {
      "id": "1",
      "target": "https://doc.rust-lang.org",
      "visits": 0
    }
  ]
}
```

看完按 Ctrl+C 停掉 node。

***

## 用 Rust 把它做出来

> **📖 名词解释**
> - **`std::fs`**：Rust 标准库里管文件的模块。`fs` 是 file system（文件系统）的缩写。`std::fs::write` 写文件，`std::fs::read_to_string` 把整个文件读成一个 `String`。
> - **`PathBuf`**：装着一条文件路径的类型。`std::env::temp_dir()` 交回临时文件夹的路径。`.join("文件名")` 给它拼上一个文件名。要打印它，用 `path.display()`，它把路径变成能给人看的文字。
> - **`std::io::Error`、`ErrorKind`、`std::io::Result<T>`**：读写文件失败时交回的错误，它的“种类”，以及装着这种错误的 `Result`。`std::io::Result<T>` 是标准库起好的 Result 别名（第 9.1 章讲过），意思就是 `Result<T, std::io::Error>`。文件不存在时，错误的种类是 `ErrorKind::NotFound`。
> - **`let _ = …`**：故意不看一个 `Result`。比如删一个可能本来就没有的文件，成不成都不要紧。第 13 章讲过。

### 第 1 步：让 `Link` 能存、能读

第 17 章的 `Link` 只派生了 `Serialize`。所以它能变成 JSON 发出去，却不能从 JSON 变回来。加上 `Deserialize`，两个方向就都通了。

**改一处。** 在 `src/main.rs` 里找到 `Link` 上面那一行 `#[derive(Clone, Serialize)]`，改成下面这样：

```rust,ignore
// Rust —— src/main.rs 里的 Link，上面那一行多了 Deserialize
#[derive(Clone, Serialize, Deserialize)]      // 多了 Deserialize，一条 Link 才能从文件里读回来
struct Link {
    id: String,
    target: String,
    visits: u64,
}
```

要改的只有第 2 行。`Clone` 和 `Serialize` 原来就有，`Deserialize` 是新加的。`Deserialize` 的意思是“能拆包”：给它一段 JSON 文字，它能照着造出一条 `Link`。

存进文件的每一条链接，长这样：

```json
{
  "id": "3d7",
  "target": "https://www.rust-lang.org",
  "visits": 4
}
```

想亲眼看一条 `Link` 怎样存、怎样读，运行下面这个单独的小例子。它不用放进项目。最省事的办法是粘进 Rust Playground。简介里介绍过它，它装着 serde_json。另一个办法是在项目里跑。先把 `src/main.rs` 的内容全选、复制，贴进记事本放着。再把它全删掉，贴进这一块，运行 `cargo run`。这时 cargo 会打两条黄色警告，说 axum、thiserror 没用上。不用管。看完把记事本里的内容贴回去。

```rust
// Rust —— 一条 Link 存成 JSON 文字，再读回来。单独的小例子，不用放进项目
use serde::{Deserialize, Serialize};
#[derive(Serialize, Deserialize)]
struct Link { id: String, target: String, visits: u64 }
fn main() {
    let link = Link { id: String::from("3d7"), target: String::from("https://www.rust-lang.org"), visits: 4 };
    let text = serde_json::to_string_pretty(&link).unwrap();     // 打包：Link 变成 JSON 文字
    println!("{text}");
    let back: Link = serde_json::from_str(&text).unwrap();        // 拆包：JSON 文字变回 Link
    println!("{}", back.target);
}
```

上面这段 Rust 代码做的事，逐行看。行号把第一行注释算进去。

- 第 3 到 4 行是缩小版的 `Link`，三项和项目里的一样。两个派生都要有。少写 `Deserialize`，第 9 行就编译不过。
- 第 6 行造一条链接：短码 `3d7`，访问了 4 次。
- 第 7 行 `to_string_pretty` 是打包（第 15.1 章讲过）。`pretty` 是“好看的”：每层缩进两个空格。
- 第 8 行打印打包出来的文字。打印的就是上面那段 JSON。
- 第 9 行 `from_str` 是拆包。`let back: Link` 里的 `: Link` 是在告诉拆包的工具，拆出来的东西是哪一种类型。
- 第 10 行打印拆包以后的 `target`，屏幕上多一行 `https://www.rust-lang.org`。

### 第 2 步：会保存、会删除的完整服务

这一步要改九处。改完之前先别运行。中间有几种状态编译不过，这是正常的。最后一处改完，会提醒你运行。

每一块的第一行注释，写着这一块放在哪里、要改哪几行。中文注释可以不打。下面讲“第几行”时，都把每块第一行的注释算进去，和编译器数的一样。

**第 1 处：顶上的 `use`。** 文件最上面原来有四行 `use`。改完变五行，有两处变化。`use` 是把要用的东西请进来，第 2 章讲过。

```rust,ignore
// Rust —— src/main.rs 顶上的五行 use
use axum::{extract::{Path, State}, http::StatusCode, response::{IntoResponse, Redirect}, routing::{delete, get, post}, Json, Router};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
```

- 第 2 行的 `routing::{delete, get, post}` 里多了 `delete`。它是新处理函数要用的。
- 第 5 行是新加的。`PathBuf` 从这一章开始要用，先请进来。

**第 2 处：两个新结构体。** 找到 `type Store = Arc<Mutex<HashMap<String, Link>>>;` 这一行，把它整个换成下面这一块：

```rust,ignore
// Rust —— 两个新结构体 Data 和 Store，放在原来 type Store = … 那一行的位置
#[derive(Serialize, Deserialize)]            // 写进文件的、从文件读回来的，就是这一份
struct Data {
    counter: usize,                          // 下一条链接的编号
    links: HashMap<String, Link>,            // 短码 → 链接
}

struct Store {                               // 原来的类型别名 Store，换成了这个结构体
    path: PathBuf,                           // 账本文件放在哪儿；这一项不写进文件
    data: Data,                              // 现在记着的账
}
```

上面这段 Rust 代码做的事，一样一条：

- `Data` 是“数据”，也就是账本上记的账：一个计数器，一张表。它上面那一行派生说明，它能打包成文字，也能从文字拆回来。
- 第 4 行 `counter` 是“计数器”。它记着下一条链接该用几号。
- 第 5 行 `links` 就是第 17 章那张表，一个短码对应一条 `Link`。
- 第 8 行往下是 `Store`，意思是“存储”。它比 `Data` 多一样：账本文件放在哪儿。
- 第 9 行 `path` 是“路径”，类型是 `PathBuf`。这一项不写进文件：文件里写的是账，文件放在哪儿是程序自己的事。所以 `Store` 上面没有派生。
- 第 10 行 `data` 是现在记着的账。

第 17 章讲过存储有三层：把手 `Arc`、房间 `Mutex`、登记簿 `HashMap`。现在房间里放的东西换了。原来是一张光秃秃的表，现在是一个 `Store`。

**第 3 处：`Store` 的两个方法。** 紧接着 `Store` 结构体的后面，加上下面两块。方法写在 `impl` 块里，第 5 章讲过。

```rust,ignore
// Rust —— Store 的方法 load：读账本。大括号先不关，下一块接着
impl Store {
    fn load(path: PathBuf) -> std::io::Result<Store> {
        let data = match std::fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text)?,                        // 文件在：把内容读回来
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Data { counter: 0, links: HashMap::new() },
            Err(e) => return Err(e),                                         // 别的毛病：交给调用的人
        };
        Ok(Store { path, data })
    }
```

上面这段 Rust 代码做的事，逐行看。行号把第一行注释算进去。

- 第 2 行 `impl Store {`：下面是给 `Store` 写的方法。
- 第 3 行是 `load` 的签名。`load` 是“读入”。它收下文件路径，交回一个 `Store`。读文件可能失败，所以交回类型是 `Result`。`std::io::Result<Store>` 是 `Result<Store, std::io::Error>` 的简写。`std::io::Error` 是读写文件时的那种错误。
- 第 4 行 `read_to_string` 把整个文件读成一段文字。它交回 `Result`，下面三条路按结果走。
- 第 5 行：读到了文字。`from_str` 把文字拆包成 `Data`。后面那个 `?` 是说，拆包失败就把失败交出去，函数到此结束。`?` 还会顺手把 serde_json 的错误换成 `io::Error`，先不用管。
- 第 6 行：没读到，而且毛病是“文件不存在”。这是一本新账，从空的开始。`Err(e) if 条件` 是第 6 章讲过的守卫：模式对上了，还要条件也成立，才走这一条。`e.kind()` 是“错误的种类”。
- 第 7 行：别的毛病，比如没有权限。原样交给调用的人。这一行要写 `return`，是因为这个 `match` 要算出一个 `Data`，而 `Err(e)` 不是 `Data`。`return` 的意思是不算了，直接离开函数。
- 第 8 行的 `};` 关上 `match`。算出来的账本交给了第 4 行的 `data`。
- 第 9 行：把路径和账本装进 `Store`，交回去。第 10 行关上 `load`。

接着写 `save`。最后那个大括号把 `impl Store` 关上。

```rust,ignore
    // Rust —— 接着上一段，还在 impl Store 里面：save 是“存”。最后的大括号关上 impl
    fn save(&self) -> std::io::Result<()> {
        let text = serde_json::to_string_pretty(&self.data).unwrap();        // 打包自己内存里的数据，不会失败
        std::fs::write(&self.path, text)                                     // 文件不在就新建，在就整个覆盖
    }
}
```

- 第 2 行是 `save` 的签名。`&self` 的意思是“借来用一下自己，只看不改”。`()` 是单元类型，第 4 章讲过。成功时没有东西要交回，只报告成没成。
- 第 3 行把账本打包成带缩进的 JSON 文字。打包自己写的数据不会失败，所以敢用 `unwrap()`。
- 第 4 行把文字整个写进文件。这一行没有分号：它的结果就是函数交回的结果，第 4 章讲过。
- 第 5 行关上 `save`。第 6 行关上 `impl Store`。

**第 4 处：给存储的别名改名。** 紧接着 `impl Store` 的后面加一行：

```rust,ignore
// Rust —— 类型别名，放在 impl Store 的后面
type Shared = Arc<Mutex<Store>>;           // 锁着的不再是一张表，而是整个存储
```

第 17 章里，`Store` 这个名字给的是别名 `Arc<Mutex<HashMap<String, Link>>>`。现在 `Store` 让给了新结构体，别名改名 `Shared`，意思是“大家共用的”。它里面包的也不再是一张表，而是整个 `Store`。

**第 5 处：`ApiError` 多一种错。** 找到 `enum ApiError`，在 `NotFound` 的后面加一个变体：

```rust,ignore
// Rust —— ApiError 多了一个变体 Save，加在 NotFound 的后面
#[derive(Debug, thiserror::Error)]
enum ApiError {
    #[error("target must be an http or https URL")]
    InvalidUrl,
    #[error("no such link")]
    NotFound,
    #[error("could not save the links file")]                                // 新增：写文件失败
    Save(#[from] std::io::Error),                                            // save() 交回的 io::Error，由 ? 自动装进这里
}
```

- 第 2 到 7 行没变。第 8 到 9 行是新加的变体 `Save`，意思是“存不了”。
- `#[error("could not save the links file")]` 是它的话：存不了链接文件。
- 别的变体是光秃秃的名字，`Save` 后面多了一对括号。括号里装着原始的错误，一个 `std::io::Error`。
- `#[from]` 让 `?` 看到这种错误时，自动把它装进 `Save`。第 9.1 章讲过。

再往下几行，`into_response` 里的 `match` 多一条路：

```rust,ignore
// Rust —— into_response 里的 match，多了一行
            ApiError::NotFound => StatusCode::NOT_FOUND,
            ApiError::Save(_) => StatusCode::INTERNAL_SERVER_ERROR,          // 500：服务端自己出了毛病
```

要加的只有第 3 行，加在 `NotFound` 那一行的后面。`Save(_)` 里的 `_` 是说，里面装的东西这次不用看。`INTERNAL_SERVER_ERROR` 就是 500。

为什么要这么麻烦？写文件可能失败，比如磁盘满了，或者没有写权限。这样的失败要用 `Result` 交出去，不能 `unwrap()`，第 9 章讲过。`save()` 失败时交回 `io::Error`。处理函数里的 `?` 一看到它，就把它装进 `ApiError::Save` 再返回。客户端收到的是 500 和 `{"error":"could not save the links file"}`。

**第 6 处：三个旧处理函数，整个换成新的。** 一个一块。先把 `create_link` 换成：

```rust,ignore
// Rust —— create_link：短码改由计数器算，记完账存一次
async fn create_link(State(store): State<Shared>, Json(body): Json<CreateLink>) -> Result<(StatusCode, Json<Link>), ApiError> {
    validate(&body.target)?;
    let mut store = store.lock().unwrap();
    let id = encode(store.data.counter);          // 短码由计数器算出来，不再用 len()
    store.data.counter += 1;                      // 这个编号用掉了
    let link = Link { id: id.clone(), target: body.target, visits: 0 };
    store.data.links.insert(id, link.clone());    // 表里存一份，回答还要一份
    store.save()?;                               // 记完账就存一次
    Ok((StatusCode::CREATED, Json(link)))
}
```

- 第 2 行是签名。只有一处变了：`State<Store>` 改成了 `State<Shared>`。
- 第 3 行检查网址，没变。
- 第 4 行拿钥匙进房间。原来交回来的东西起名 `links`，现在起名 `store`。它就是锁着的那个 `Store` 本体。
- 第 5 行用计数器算短码。`store.data.counter` 是“存储里的账本里的计数器”。为什么不用 `len()` 了，这一章最后“深入一点”会讲。
- 第 6 行把这个编号记成“用过了”：计数器加一。
- 第 7 行造一条链接，没变。
- 第 8 行把它放进表。表现在在 `store.data.links` 里。表里存一份，回答还要一份，所以复制一份。
- 第 9 行是新的：记完账就存一次。存不了时，`?` 带着 `ApiError::Save` 离开函数。
- 最后一行没变。

再把 `redirect` 换成：

```rust,ignore
// Rust —— redirect：访问次数变了，也要存
async fn redirect(State(store): State<Shared>, Path(id): Path<String>) -> Result<Redirect, ApiError> {
    let mut store = store.lock().unwrap();
    let link = store.data.links.get_mut(&id).ok_or(ApiError::NotFound)?;
    link.visits += 1;
    let target = link.target.clone();            // 把长网址复制一份，link 对表的借用到这里结束
    store.save()?;                               // 访问次数变了，也要存
    Ok(Redirect::temporary(&target))
}
```

- 第 2 行签名，`State<Shared>` 改了，其余没变。
- 第 3 行拿钥匙。第 4 行在 `store.data.links` 里找到那条链接，借出来改。
- 第 5 行访问次数加一。
- 第 6 行是新的：把长网址复制一份，交给 `target`。
- 第 7 行是新的：存一次。访问次数变了，文件里也得变。
- 第 8 行交回重定向，用的是复制出来的 `target`。

第 6 行不能省。`link` 是从表里借出来改的，到第 6 行用完才还。`save()` 要看整个存储。前一个没还，后一个就借不到。所以先复制一份出来，让 `link` 用完就还。省掉第 6 行、第 8 行照旧写 `&link.target` 的话，编译器会拦住。报错编号是 `E0502`，这一章没讲过它。结论那一行是 `cannot borrow … as immutable because it is also borrowed as mutable`。意思是：`store` 已经被借出去改了，不能再借来看。

再把 `stats` 换成：

```rust,ignore
// Rust —— stats：只读，不用存
async fn stats(State(store): State<Shared>, Path(id): Path<String>) -> Result<Json<Link>, ApiError> {
    let store = store.lock().unwrap();
    let link = store.data.links.get(&id).ok_or(ApiError::NotFound)?;
    Ok(Json(link.clone()))
}
```

`stats` 改了三处：`State<Shared>`、起名 `store`、表挪到了 `store.data.links`。它只读不改，所以不用存。

**第 7 处：新处理函数 `remove_link`。** 放在 `stats` 的后面：

```rust,ignore
// Rust —— 新的处理函数 remove_link，放在 stats 后面
async fn remove_link(State(store): State<Shared>, Path(id): Path<String>) -> Result<StatusCode, ApiError> {
    let mut store = store.lock().unwrap();
    store.data.links.remove(&id).ok_or(ApiError::NotFound)?;   // 删掉了是 Some；没有这条就是 None，回 404
    store.save()?;                                            // 删掉以后也要存
    Ok(StatusCode::NO_CONTENT)                                // 204：办成了，但没有内容要返回
}
```

- 第 2 行是签名。`remove_link` 是“删掉链接”。返回类型是 `Result<StatusCode, ApiError>`：顺利时只交回一个状态码，不带正文。
- 第 3 行拿钥匙。
- 第 4 行 `remove(&id)` 是表的删除方法，第 5 章讲过。删掉了交回 `Some(被删的那条)`，没有这条交回 `None`。`ok_or` 把 `None` 换成 `ApiError::NotFound`，`?` 带着它离开函数，回答 404。
- 第 5 行删掉以后也要存。
- 第 6 行交回 204。`NO_CONTENT` 是“没有内容”，就是 204。

**第 8 处：`app`。** 整个换成：

```rust,ignore
// Rust —— app：账本由调用的人交进来，还多登记了一条删除路由
fn app(store: Shared) -> Router {
    Router::new()
        .route("/links", post(create_link))
        .route("/links/{id}", delete(remove_link))  // 新增：路径参数写在花括号里
        .route("/{id}", get(redirect))
        .route("/stats/{id}", get(stats))
        .with_state(store)
}
```

- 第 2 行 `fn app(store: Shared)`：原来括号里是空的，里面自己造一本空登记簿。现在账本由调用的人交进来。
- 第 5 行是新登记的一条。`delete` 和 `get`、`post` 是一家人，所以第 1 处的 `use` 里多写了它。路径 `/links/{id}`：`{id}` 是短码，能匹配 `/links/0`。
- `/links` 和 `/links/{id}` 是两条不同的路由。前者只有一段，后者有两段。`/{id}` 也只有一段，匹配不上 `/links/0`。
- 最后一行没变，交进去的现在是 `Shared`。

**第 9 处：`main`。** 整个换成：

```rust,ignore
// Rust —— main：先读账本，再开门
#[tokio::main]
async fn main() {
    let store = Store::load(std::env::temp_dir().join("links.json")).expect("could not read the links file");
    println!("saving links to {}", store.path.display());               // 把账本文件的位置打印出来
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("listening on http://127.0.0.1:3000");
    axum::serve(listener, app(Arc::new(Mutex::new(store)))).await.unwrap();
}
```

- 第 4 行分两层。里面一层 `std::env::temp_dir().join("links.json")` 拼出账本文件的路径：临时文件夹里的 `links.json`。外面一层 `Store::load(…)` 读它。文件还没有，就从一本空账开始。
- `.expect("could not read the links file")`：`expect` 和 `unwrap()` 一样，成功时取出值，失败时程序停下。它多带一句你写的说明，第 9 章讲过。读不了账本就停下，比带着半本账开门要好。
- 第 5 行把账本文件的位置打印出来。
- 第 6 到 7 行没变。第 8 行 `app(…)` 的括号里多了东西：`Arc::new(Mutex::new(store))` 把账本放进房间，再装上把手。第 17 章是 `app()` 自己在里面包。这一章改成由 `main` 包好，再交给 `app`。

**加过 `/top` 和总览 `/stats` 的读者，再改两处。** 第 17 章进阶和练习里加的那两个处理函数，用的还是旧的 `Store`。不改的话，编译会报错。

- `top` 的参数改成 `State<Shared>`。它里面 `store.lock().unwrap()` 的后面，加上 `.data.links`。
- `summary` 的参数也改成 `State<Shared>`。它里面 `let links = store.lock().unwrap();` 这一行，改成 `let links = &store.lock().unwrap().data.links;`。

两个函数的其余地方不用动。`app()` 里那两行 `.route(…)` 也不用动，跟着第 8 处搬进新的 `app(store)` 就行。

### 运行起来看一眼

九处都改完了，现在可以运行。在 `url-shortener` 文件夹里运行 `cargo run`。屏幕上先打出 `Compiling`、`Finished`、`Running` 几行，和第 17 章一样。最后是这两行：

```text
saving links to C:\Users\你的用户名\AppData\Local\Temp\links.json
listening on http://127.0.0.1:3000
```

第一行是这一章新加的。`你的用户名` 换成你自己电脑上的。别的系统上，临时文件夹的位置也不同。第二行和第 17 章一样：服务启动好了，在等着。

这时先别运行 `cargo test`。旧测试还在用不带参数的 `app()`，编译不过。第 3 步专门修它们。

再开一个终端。命令里有 `'` 和 `"`，打之前先切英文输入法。打之前先弄清四件事：

- 用 PowerShell 或 cmd 的，命令要改一改。改法同前面“Windows 终端里怎么敲 curl”那一节。
- 下面的结果，前提是临时文件夹里还没有 `links.json`。你之前用这个程序存过链接的话，新短码会接着上次的编号往下排。
- 想从 `0` 开始：先按 Ctrl+C 停掉服务，删掉第一行打印的那个文件，再 `cargo run`。
- 四条命令的作用：前两条建链接，第三条删掉 `0` 号，第四条再查它。带 `-i` 的三次只抄了状态行，响应头都省略了：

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

四次请求，一次一条：

- 前两条各新建一条链接，短码是 `0` 和 `1`。
- 第三条删掉 `0` 号。`-X DELETE` 指定用 `DELETE` 方法。回的是 `204`，没有正文。
- 第四条再查 `0` 号，已经是 `404` 了。

每一次改动，程序都顺手存了一次文件。接着看存下来有什么用。到运行服务的那个窗口按 Ctrl+C 停掉它，等一两秒，再 `cargo run` 启动一次。然后在另一个终端打下面两条。PowerShell 和 cmd 的写法同上：

```bash
$ curl http://127.0.0.1:3000/stats/1
{"id":"1","target":"https://doc.rust-lang.org","visits":0}
$ curl -X POST http://127.0.0.1:3000/links -H "content-type: application/json" -d '{"target":"https://blog.rust-lang.org"}'
{"id":"2","target":"https://blog.rust-lang.org","visits":0}
```

服务重启过，`1` 号还在。新链接的短码是 `2`，没有从 `0` 重新开始。这就是账本文件的作用。看完按 Ctrl+C 停掉服务。

### 第 3 步：更多测试

第 17 章的测试每次都调用 `app()`，从一张空表开始。现在 `app` 要接收账本，所以测试得先造一本。这一步做两件事：加几个小帮手和三个新测试，再把三个旧测试修好。都做在文件末尾的 `mod tests` 里面。

**先加三个小帮手。** 放在 `body_of` 的后面。`body_of` 不用动。

```rust,ignore
    // Rust —— 新的小帮手 fresh_app，放在 body_of 的后面
    fn fresh_app(name: &str) -> Router {   // 一本新账本，配一个路由器
        let path = std::env::temp_dir().join(name);   // 每个测试用自己的文件，互不打扰
        let _ = std::fs::remove_file(&path);          // 上次留下的先删掉；本来就没有也不要紧
        app(Arc::new(Mutex::new(Store::load(path).unwrap())))
    }
```

`fresh_app` 是“新的 app”，`fresh` 就是“新的”。它收下一个文件名，交回一个带着新账本的路由器。三行做的事：

- 第 3 行拼出临时文件夹里的一条路径。文件名由调用的人给，每个测试用自己的文件。几个测试同时跑，也不会翻到别人的账。
- 第 4 行删掉上一次留下的旧文件。文件本来就不在，`remove_file` 会交回一个 `Err`。写 `let _ =` 是说：成不成都不要紧。
- 第 5 行读出一个新的 `Store`：一条路径，加一本空账。把它包进房间、装上把手，交给 `app`。文件刚删掉，所以读出来的一定是空账。

再加两个造请求的小帮手，接着 `fresh_app` 的后面：

```rust,ignore
    // Rust —— 再加两个小帮手：post_link 造“新建”请求，delete_link 造“删除”请求
    fn post_link(target: &str) -> Request<Body> {
        Request::builder().method("POST").uri("/links").header("content-type", "application/json")
            .body(Body::from(format!(r#"{{"target":"{target}"}}"#))).unwrap()
    }

    fn delete_link(id: &str) -> Request<Body> {
        Request::builder().method("DELETE").uri(format!("/links/{id}")).body(Body::empty()).unwrap()
    }
```

- `post_link` 收下一个长网址，交回一条发往 `/links` 的 `POST` 请求。它和第 17 章测试里手写的那条一样，只是正文里的网址可以换。
- 第 4 行的 `format!` 拼出正文。`{{` 和 `}}` 会变成一对普通的花括号，`{target}` 是把 `target` 填进去。
- `delete_link` 收下一个短码，交回一条发往 `/links/短码` 的 `DELETE` 请求。`Body::empty()` 是一个空的正文。

**再加三个新测试。** 放在小帮手的后面。

```rust,ignore
    // Rust —— 新测试一：先新建，再删掉，再查它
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
```

`create_then_delete` 是“先新建，再删掉”。它照着刚才 `curl` 的顺序走了一遍：

- 第 4 行造一个路由器，用的是自己的账本文件 `links-test-delete.json`。
- 第 5 到 6 行新建一条链接，断言状态码是 201。
- 第 7 到 8 行删掉 `0` 号，断言状态码是 204。
- 第 9 到 11 行查它的统计，断言是 404。

`oneshot` 把一条请求直接交给路由器，不开端口，第 17 章讲过。每次请求之前要 `app.clone()` 复制一份路由器，原因也讲过：`oneshot` 会把路由器拿走。最后一次不用复制，因为后面不再用它了。测试一的第 10 行就是最后一次。

```rust,ignore
    // Rust —— 新测试二：删一个不存在的短码
    #[tokio::test]
    async fn deleting_a_missing_link_is_404() {
        let response = fresh_app("links-test-missing.json").oneshot(delete_link("nope")).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert_eq!(body_of(response).await, r#"{"error":"no such link"}"#);
    }
```

`deleting_a_missing_link_is_404` 是“删一条不存在的链接，回 404”。账本是空的，短码 `nope` 谁也没建过。第 5 行断言状态码，第 6 行断言正文是那句错误信息。

```rust,ignore
    // Rust —— 新测试三：存进去的，重启以后读得回来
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
```

`saved_links_load_again` 是“存进去的链接，再读一遍还在”。它不发请求去查，而是直接读文件：

- 第 4 到 6 行新建两条链接。两次 `post_link` 已经把账本写进文件了。第二条是最后一次用 `app`，所以第 6 行没写 `.clone()`。
- 第 7 行拼出同一个文件的路径。第 8 行 `Store::load` 把它再读一遍。这就是测试里的“重启”。
- 第 9 到 11 行断言读回来的账本和存进去的一样。计数器是 2。两条链接的 `target` 各是各的。`links["0"]` 是“表里键为 `"0"` 的那一条”。

**最后修旧测试。** 三个旧测试还在文件末尾，不用重抄。三个里要动两个：它们用到了 `app()`。把每一处 `app()` 换成 `fresh_app(…)`，括号里给它一个只属于这个测试的文件名。`base62_counts_like_a_number_system` 没用到 `app()`，不用动。

- `create_redirect_and_stats` 里有一处。`let app = app();` 改成 `let app = fresh_app("links-test-create.json");`。
- `errors_carry_a_status_and_a_message` 里有两处。两个 `app().oneshot(…)` 里的 `app()`，都改成 `fresh_app("links-test-errors.json")`。

文件名不要和上面三个新测试用的重复。改完以后，在 `url-shortener` 文件夹里运行 `cargo test`：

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

六行 `ok`，最后一行 `6 passed`。几行的先后顺序每次可能不一样，最后的时间也不同，不要紧。

这些测试会在临时文件夹里留下几个账本文件，名字都以 `links-test-` 开头。它们只是测试用的，可以随手删掉。不删也不影响程序：每个测试一开始就会把自己用的那个文件换掉。

### 进阶：打开账本文件，看看里面写了什么

想看看笔记本上到底抄了什么，就打开账本文件。启动时打印的第一行，写的就是它的位置。这时服务已经停了，哪个终端都行。Windows 上打其中一条就能打开。用 PowerShell 的打第一条，用 cmd 的打第二条：

```bash
$ notepad $env:TEMP\links.json
$ notepad %TEMP%\links.json
```

`$env:TEMP` 是 PowerShell 读环境变量的写法，第 2 章用过 `$env:CITY`。`TEMP` 存着“临时文件夹在哪”。cmd 里读环境变量写成 `%TEMP%`。macOS 和 Linux 上，临时文件夹的位置一般不一样。照启动时打印的那一行路径打开就行。文件里的内容是这样：

```json
{
  "counter": 3,
  "links": {
    "2": {
      "id": "2",
      "target": "https://blog.rust-lang.org",
      "visits": 0
    },
    "1": {
      "id": "1",
      "target": "https://doc.rust-lang.org",
      "visits": 0
    }
  }
}
```

- 最外面是一个 JSON 对象，有两项：`counter` 和 `links`。这就是 `Data` 的两项。
- `counter` 是 3。三条链接建过了，下一个编号是 3。删掉的 `0` 号也算用过了。
- `links` 是一个对象，每一项的键是短码，值是一条 `Link`。`0` 号不在里面，它被删掉了。
- 两条链接谁在前谁在后，你的文件里可能和书上不一样。`HashMap` 不保证先后顺序。
- 和 Express 版的文件比一比。Express 把链接存成一个数组。Rust 存成一个对象，用短码当键。两边都能读回来，只是样子不同。

看完关掉记事本。以后每做一次实验，都可以再打开它看看。

***

## 这章常见的两个错误

自己动手改的时候，有两处很容易碰到。第一个是程序一启动就停下。第二个是照着旧教程抄路径。两个都不是编译器拦下来的：程序照样编译通过，要到运行时才露馅。

看报错的办法第 2 章说过。程序停下时打出来的那几行里，先找 `panicked at`。它说出事在哪一行。再看它下面那一句，那是出事的原因。`panic` 就是崩溃，第 9 章讲过。

下面两段是写错的代码，看它错在哪就行。想亲眼看，就把写错的那段换进 `oops` 项目的 `src/main.rs`，运行一次 `cargo run`，看完换回下一段。`oops` 是第 17 章“这一章常见的三个错误”那一节建的草稿项目。

- **已经有 `oops` 的**：提示符停在 `url-shortener` 里的话，先 `cd ..`，再 `cd oops`。进去以后补一句 `cargo add serde_json`，后面的练习要用它。
- **没建过、或者已经删了的**：先建一个。提示符停在 `url-shortener` 里的话，先 `cd ..` 回到上一级文件夹，再打下面五行：

```bash
$ cargo new oops
$ cd oops
$ cargo add axum
$ cargo add serde --features derive
$ cargo add serde_json
```

下面的 `cargo` 命令都在 `oops` 文件夹里打。编辑器里也点“文件”→“打开文件夹”，换成 `oops`，打开它的 `src/main.rs`。`oops` 里装着这一章用不到的包。cargo 可能会打一段黄色警告，说某个依赖没用上（`unused dependency`）。不用管，也不要去删。

### 错误一：用 `unwrap()` 读账本，第一次启动就停下

第 2 步的 `load` 里，读文件那一步用的是 `match`，没有用 `unwrap()`。有人会图省事写成下面这样：

```rust
// Rust —— ❌ 账本文件还没创建时，程序一启动就停下
fn main() {
    let path = std::env::temp_dir().join("no-such-file.json");
    let text = std::fs::read_to_string(&path).unwrap();   // ❌ 文件不存在，unwrap() 就让程序停下
    println!("{text}");
}
```

上面这段 Rust 代码做的事：第 3 行拼出一条文件路径，指向临时文件夹里的 `no-such-file.json`。第 4 行把它读成一段文字。这个文件谁也没建过，所以读不成。`unwrap()` 碰到读不成，就让程序停下。运行 `cargo run`，屏幕上是：

```text
thread 'main' (29804) panicked at src\main.rs:4:47:
called `Result::unwrap()` on an `Err` value: Os { code: 2, kind: NotFound, message: "系统找不到指定的文件。" }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

cargo 在这以后还会打一行红字 `error: process didn't exit successfully … (exit code: 101)`。意思是“程序没有正常结束”。

只看一处：`kind: NotFound`。它的意思是，错误的种类是“没找到”。第一次启动时账本文件还不存在。这是正常情况，不是程序写错了，所以不能 `unwrap()`。

其余几样随机器、系统和 Rust 的版本变化，和你的屏幕对不上也不要紧：

- `'main'` 后面括号里的数字是线程的编号，每次运行都不一样。
- `src\main.rs:4:47` 是出事的位置。它是 `src` 文件夹里 `main.rs` 的第 4 行。47 是这一行里从左边数的第几个字符。那个位置正是 `unwrap` 的开头。中间的反斜杠是 Windows 的写法，别的系统上是 `src/main.rs`。
- `message` 那一句是操作系统说的。英文版的 Windows 上是 `The system cannot find the file specified.`，macOS 和 Linux 上是 `No such file or directory`。
- 最后一行 `note:` 是 Rust 给的提示，先不用管。

怎样改：先看错误是哪一种。`NotFound` 只说明“还没有账本”，从空的开始就行。别的错误才值得停下：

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

上面这段 Rust 代码做的事：`match` 分三条路。读到了，打印它。没读到、种类是 `NotFound`，打印一句“还没有账本”，程序照常结束。别的错误，`panic!` 让程序停下，并带上你写的说明。`{e}` 是把变量 `e` 填进去，第 3 章的 `{name}` 写法。运行它，打印 `还没有账本，从空的开始`。第 2 步的 `Store::load` 用的就是这个 `match`，只是三条路交回的东西换成了 `Data`。

### 错误二：照着旧教程，把路径写成 `:id`

axum 0.7 及以前，路径参数写成 `/links/:id`。0.8 改成了花括号。网上的老教程还是冒号的写法，照抄就会像下面这样：

```rust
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

上面这段 Rust 代码做的事：`remove_link` 是缩短了的处理函数，只交回一句话。`main` 里的第 9 行登记路由，路径里写的是冒号。`let _: Router` 是说，交回来的东西类型是 `Router`，这次不看它。它编译是通过的：编译器不懂 axum 的路径写法。要到运行、走到登记路由的那一行，程序才停下：

```text
thread 'main' (23792) panicked at src\main.rs:9:35:
Path segments must not start with `:`. For capture groups, use `{capture}`. If you meant to literally match a segment starting with a colon, call `without_v07_checks` on the router.
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

这次有三样要说的：

- `9:35` 指的是这一小块的第 9 行，也就是登记路由的那一行。在你自己的项目里，这个行号会变成你写那一行的地方，不用管它。
- 第一行里会变的几样，和错误一一样。
- 第二行那句报错是 axum 自己说的，哪种系统上都一样。翻译过来是：路径的一段不能以冒号开头。路径里“这一段写什么都行”的部分，叫捕获组（capture group）。它要写在花括号里，比如 `{id}`。

怎样改：把冒号改成花括号，`/links/{id}`。改成以后再运行，打印 `路由登记好了`。Express 版里的 `:id` 是 JavaScript 那边的写法，没有变。

## 深入一点：计数器为什么也要存进文件（选读）

读不懂可以先跳过。做完练习再回来看也来得及。

> **💡 生活比喻**
> 银行的叫号机要是记性不好，会出两种岔子。一种是它不记“叫到几号了”，只数“大厅里还站着几个人”。有人办完走了，它就往回发号，把正在等着的人手里的号再发一遍。另一种是它每天早上都清零。今天的一号，和昨天还没办完的那位客人手里的号一样。
>
> 对应到程序里：叫号机是编号的办法。“大厅里还站着几个人”是 `links.len()`。每天清零的叫号机，是没存进文件的计数器。

第 17 章用 `links.len()` 当编号，也就是“现在有几条链接”。那时没有删除，这个数只会变大，所以没问题。这一章加了删除，它就靠不住了。把两种坏办法放在一个程序里看。演示里直接用十进制数字当短码，省掉 `encode`。想在电脑上跑一跑：把下面这段贴进 `oops` 的 `src/main.rs`，在 `oops` 文件夹里运行 `cargo run`：

```rust
// Rust —— ❌ 前两种编号办法，都会把别人的短码再发一次
fn main() {
    let mut links = std::collections::HashMap::new();   // 短码 → 长网址
    for number in 0..3 { links.insert(number.to_string(), format!("旧的链接 {number}")); }   // 先建三条链接：0、1、2
    links.remove("1");                                // 然后删掉 1
    let next = links.len();                           // ❌ 办法一：拿“现在有几条”当编号，得 2
    links.insert(next.to_string(), String::from("新的链接"));
    println!("{:?}", links.get("2"));                 // Some("新的链接") —— 原来的 2 被悄悄盖掉了
    let next = 0;                                     // ❌ 办法二：计数器没存进文件，重启后又从 0 开始
    links.insert(next.to_string(), String::from("更新的链接"));
    println!("{:?}", links.get("0"));                 // Some("更新的链接") —— 0 也被盖掉了
}
```

上面这段 Rust 代码做的事，逐行看。行号把第一行注释算进去。第 4 行的 `for` 为了省地方，把循环体写在了同一行。第 17 章“把短码变回编号”那一节也这么写过。

- 第 3 行造一张空表。第 4 行先建三条链接，短码是 0、1、2。第 5 行删掉 1。
- 第 6 到 8 行是办法一。删掉一条以后，表里只剩两条，`len()` 是 2。新链接的短码就成了 2，把原来的 2 盖掉了。运行后打印 `Some("新的链接")`。
- 第 9 到 11 行是办法二。服务重启，计数器没存进文件，又从 0 开始。新链接的短码是 0，把原来的 0 盖掉了。打印 `Some("更新的链接")`。

两种办法都会把别人的短码再发一次。所以这一章把 `counter` 和链接存在同一个文件里。`load` 读回链接，也读回计数器。Express 版的 `save` 把 `counter` 写进文件，也是这个原因。测试 `saved_links_load_again` 断言 `counter` 是 2，查的就是这件事。

第三种办法就是这一章用的：计数器存进文件，读回来是 3。在上一段最后那个大括号的前面加上下面两行，再运行一次 `cargo run`，就能检查：

```rust,ignore
    // Rust —— ✅ 办法三，接着上一段，放在最后的大括号前面
    let next = 3;                                     // 计数器存进了文件，读回来是 3
    println!("{}", links.contains_key(&next.to_string()));   // false —— 编号 3 还没人用过
```

`contains_key` 是表的一个方法，这一章第一次用。它的意思是“表里有没有这个键”：有，交回 `true`；没有，交回 `false`。这里打印 `false`，说明编号 3 还没人用过，拿它当新短码是安全的。

想检查自己的程序有没有这两种毛病，做两个实验就够了。照前面“运行起来看一眼”的办法 `cargo run` 把服务开起来。临时文件夹里的 `links.json` 先别删。照着书做到这里的话，账本里的计数器是 3。用 PowerShell 或 cmd 的，命令要改一改。改法见前面“Windows 终端里怎么敲 curl”那一节：

- **删除实验**：先用前面那条 `-X DELETE` 删掉 `/links/1`，再用那条 `-X POST` 新建一条链接。新短码应该接着上次的编号往下排，这里是 `3`。它不会是刚删掉的 `1`。
- **重启实验**：按 Ctrl+C 停掉服务，再 `cargo run` 启动一次，再新建一条。新短码这里是 `4`，不会盖掉旧的。

两个结果都和账本里对上了，说明计数器在好好干活。

还有一个细节。`save` 失败时，比如磁盘满了，或者文件正被别的程序占着，内存里的账已经改了，文件里却还是旧的。于是刚新建的那条链接，在服务重启之前还能查到，重启以后就没了。这一章只是把失败告诉调用的人，回一个 `500`。没有再把内存里的账改回去。要做得更严谨，就得等文件写成功以后再改内存里的账。

这个办法也有极限。链接多到几十万条时，每改一次就把整本账重写一遍，会变慢。几个进程同时用同一个文件，一把 `Mutex` 也管不住。到那时候，就该把账本换成数据库了。

***

## 练习

两道题都在 `oops` 项目里做，不动 `url-shortener`。没有 `oops` 的，先照“这章常见的两个错误”开头的命令建一个。提示符停在 `url-shortener` 里的话，先 `cd ..`，再 `cd oops`。编辑器里点“文件”→“打开文件夹”，换成 `oops`，打开它的 `src/main.rs`。

每道题都是把 `oops` 的 `src/main.rs` 整个换成骨架，填好空位，运行 `cargo run`。`/*  */` 是一个空位：把 `/*`、`*/` 连同中间的空格整个删掉，把代码写在原来的地方。`oops` 里装着 axum，这两道题用不到它。cargo 可能会打一段黄色警告，说它没用上。不用管。

<details>
<summary><strong>🏋️ 练习一：把你自己的数据存成文件</strong>（点击展开）</summary>

**挑战**：照着这一章的办法，把一种你自己选的东西写进文件，再读回来。参考答案选的是一首歌。`title` 是歌名，`seconds` 是时长，单位是秒。

**第 1 步**：把 `oops` 的 `src/main.rs` 整个换成下面的骨架。骨架有两段，第二段接在第一段的后面。把三处 `/*  */` 换成真正的代码。中文注释可以不打。

```rust,ignore
// Rust —— 练习一：骨架（第 1 段，共 2 段）
use serde::{Deserialize, Serialize};

#[derive(/* (1) */)]                     // 两个都要派生：能存，也能读
struct Song {
    title: String,
    seconds: u32,
}
```

```rust,ignore
// Rust —— 练习一：骨架（第 2 段），接在第 1 段的后面
fn main() {
    let song = Song { title: String::from("Rust Belt"), seconds: 181 };
    let path = std::env::temp_dir().join("song.json");
    let text = /* (2) 把 song 打包成 JSON 文字 */;
    std::fs::write(&path, &text).unwrap();                        // 写进文件
    let text = std::fs::read_to_string(&path).unwrap();           // 读回来
    let back: Song = /* (3) 把 text 拆包成一条 Song */;
    println!("{} {}", back.title, back.seconds);
    std::fs::remove_file(&path).unwrap();                         // 收拾干净
}
```

第 1 段定义结构体 `Song`（歌曲）。第 2 段造一首歌，拼出临时文件夹里的 `song.json`，然后存、读、拆包、打印，最后把文件删掉。

**第 2 步**：提示，分三处：

- **(1)** 写 `Serialize, Deserialize`。两个都要有：有 `Serialize` 才能打包，有 `Deserialize` 才能拆包。想想正文第 1 步给 `Link` 加的是哪一个。
- **(2)** 想想正文第 2 步（会保存、会删除的完整服务）里，`save` 打包的那一行是怎么写的。这里要打包的不是 `self.data`，而是 `song`。这一处自己写，写完对照参考答案。
- **(3)** 写 `serde_json::from_str(&text).unwrap()`。它和正文第 2 步里 `load` 拆包的那一段是同一个方法。`let back: Song` 里的 `: Song` 是在告诉它，拆出来的东西是哪一种类型。

**第 3 步**：运行 `cargo run`。应该打印 `Rust Belt 181`。打印完，临时文件夹里不该剩下 `song.json`。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 练习一答案（第 1 段，共 2 段）
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]       // 两个都派生：能存，也能读
struct Song {
    title: String,
    seconds: u32,
}
```

```rust,ignore
// Rust —— 练习一答案（第 2 段），接在第 1 段的后面
fn main() {
    let song = Song { title: String::from("Rust Belt"), seconds: 181 };
    let path = std::env::temp_dir().join("song.json");
    let text = serde_json::to_string_pretty(&song).unwrap();     // 打包成 JSON 文字
    std::fs::write(&path, &text).unwrap();                        // 写进文件
    let text = std::fs::read_to_string(&path).unwrap();           // 读回来
    let back: Song = serde_json::from_str(&text).unwrap();        // 拆包成 Song
    println!("{} {}", back.title, back.seconds);                  // Rust Belt 181
    std::fs::remove_file(&path).unwrap();                         // 收拾干净
}
```

上面这段 Rust 代码做的事，一行一条。第 5 行打包。第 6 行写进文件。第 7 行读回来。第 8 行拆包。四步走完，`back` 和 `song` 一模一样。

**关键要点**：能存靠 `Serialize`，能读靠 `Deserialize`，两个都要派生。文件里存的就是 JSON 文字。任何派生了这两个的结构体，都能用同样的办法存和读。

</details>
</details>

<details>
<summary><strong>🏋️ 练习二：得分榜的存和读</strong>（点击展开）</summary>

**挑战**：照着 `Store` 的 `load` 和 `save`，给一个得分榜写“存”和“读”两个函数。结构体 `Score` 骨架里已经定义好了：`name` 是名字，`points` 是分数。函数签名里的 `&Path` 是借来用的一条文件路径。`PathBuf` 自己拥有一条路径，`Path` 是借来看的那一种。好比 `String` 和 `&str` 的关系，第 7 章讲过。

**第 1 步**：把 `oops` 的 `src/main.rs` 整个换成下面的骨架。骨架有四段，一段接一段。两处 `/*  */` 是空位。中文注释可以不打。为了省地方，段里的空行省掉了。

```rust,ignore
// Rust —— 练习二：骨架（第 1 段，共 4 段）：结构体和“存”
use serde::{Deserialize, Serialize};
use std::path::Path;
#[derive(Serialize, Deserialize)]
struct Score {
    name: String,
    points: u32,
}
fn save_scores(path: &Path, scores: &[Score]) -> std::io::Result<()> {
    let text = /* (1) 把整个列表打包成 JSON 文字 */;
    std::fs::write(path, text)                                  // 写进文件；这一行就是函数交回的结果
}
```

先认识几样东西，一样一条：

- `save_scores` 是“存得分”。`path` 是文件路径，`scores` 是整张得分榜。`&[Score]` 是“借来用的一串 `Score`”，第 7 章讲过切片。
- 返回类型 `std::io::Result<()>`：写文件可能失败。成功时没有东西要交回，只有“成没成”。
- 最后一行没有分号：它的结果就是函数交回的结果，第 4 章讲过。

```rust,ignore
// Rust —— 练习二：骨架（第 2 段）：“读”
fn load_scores(path: &Path) -> std::io::Result<Vec<Score>> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(serde_json::from_str(&text)?),                             // 文件在：拆包成一个列表
        Err(e) if /* (2) 错误的种类是 NotFound */ => Ok(Vec::new()),              // 文件不在：还没有得分
        Err(e) => Err(e),                                                         // 别的毛病：交给调用的人
    }
}
```

`load_scores` 是“读得分”。返回类型里的 `Vec<Score>` 是一个装着 `Score` 的列表，第 5 章讲过。这个 `match` 和正文第 2 步里 `load` 的那个是同一个样子，只是交回的东西换成了列表。

```rust,ignore
// Rust —— 练习二：骨架（第 3 段）：试一试，前一半
fn main() {
    let path = std::env::temp_dir().join("scores.json");
    let _ = std::fs::remove_file(&path);                                  // 上次留下的文件先删掉
    println!("{}", load_scores(&path).unwrap().len());                     // 应该打印 0
    let scores = [
        Score { name: String::from("Ada"), points: 9 },
        Score { name: String::from("Grace"), points: 10 },
    ];
```

```rust,ignore
// Rust —— 练习二：骨架（第 4 段）：试一试，后一半。最后的大括号关上 main
    save_scores(&path, &scores).unwrap();
    let back = load_scores(&path).unwrap();
    println!("{} {}", back[1].name, back[1].points);                       // 应该打印 Grace 10
    std::fs::remove_file(&path).unwrap();                                  // 收拾干净
}
```

`main` 里的三步：文件还不存在时先读一次，应该得到 0 个得分。再存两条，读回来，打印第二条。`back[1]` 是列表里的第二条，位置从 0 数起。

**第 2 步**：提示，分两处：

- **(1)** 想想正文第 2 步（会保存、会删除的完整服务）里，`save` 打包的那一行。那里打包的是 `&self.data`，这里要打包的是 `scores`。它已经是借来的了，前面不用再写 `&`。分号已经在空位的外面。这一处自己写，写完对照参考答案。
- **(2)** 写 `e.kind() == std::io::ErrorKind::NotFound`。它和正文第 2 步里 `load` 那一条 `Err(e) if …` 写的是同一个条件。

**第 3 步**：运行 `cargo run`。应该先打印 `0`，再打印 `Grace 10`。

<details>
<summary>🔑 参考答案</summary>

```rust,ignore
// Rust —— 练习二答案（第 1 段，共 4 段）：结构体和“存”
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
```

```rust,ignore
// Rust —— 练习二答案（第 2 段）：“读”
fn load_scores(path: &Path) -> std::io::Result<Vec<Score>> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(serde_json::from_str(&text)?),                             // 文件在：拆包成一个列表
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),     // 文件不在：还没有得分
        Err(e) => Err(e),                                                         // 别的毛病：交给调用的人
    }
}
```

```rust,ignore
// Rust —— 练习二答案（第 3 段）：试一试，前一半
fn main() {
    let path = std::env::temp_dir().join("scores.json");
    let _ = std::fs::remove_file(&path);                                  // 上次留下的文件先删掉
    println!("{}", load_scores(&path).unwrap().len());                     // 0 —— 文件还不存在：从空的开始
    let scores = [
        Score { name: String::from("Ada"), points: 9 },
        Score { name: String::from("Grace"), points: 10 },
    ];
```

```rust,ignore
// Rust —— 练习二答案（第 4 段）：试一试，后一半
    save_scores(&path, &scores).unwrap();
    let back = load_scores(&path).unwrap();
    println!("{} {}", back[1].name, back[1].points);                       // Grace 10
    std::fs::remove_file(&path).unwrap();                                  // 收拾干净
}
```

上面这段 Rust 代码做的事：四段接起来，就是一个完整的程序。`save_scores` 把整个列表打包、写进文件。`load_scores` 文件不在时交回一个空的 `Vec`，别的错误照常交给调用的人。`main` 走了一遍“读空的、存、读、打印”。

**关键要点**：在存数据的程序里，“文件不存在”常常不是错误，而是“还没有数据”。用 `match` 加上 `e.kind() == std::io::ErrorKind::NotFound`，把它和真正的错误分开。

</details>
</details>

做完这两道题，再回头读一遍“深入一点”，想想得分榜该不该也有一个计数器。

> 📌 **另请参阅：** [第 17 章 — 综合大项目：做一个短链接服务](ch17-capstone-project.md) 讲的是这个服务的来历：数据模型、提取器和 `oneshot` 测试的写法；[第 14.1 章 — 测试](ch14-1-testing.md) 讲测试放在哪里、怎样筛选和运行；[第 9.1 章 — crate 级别的错误类型和 Result 别名](ch09-1-crate-level-error-types-and-result-alias.md) 讲 `#[from]` 和 `Result` 别名。

***
