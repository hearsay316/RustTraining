## JS 开发者必备的 crate

> **你将学到什么：** 你天天在用的那些 npm 包，它们干的活在 Rust 里由哪些 crate 来做；怎样用 `serde` 和 `serde_json` 读 JSON、写 JSON（`#[derive(Serialize, Deserialize)]`、`serde_json::from_str`、`to_string_pretty`、`#[serde(rename_all)]`、用 `Option` 表示“可以没有的字段”、`#[serde(tag = "kind")]`）；怎样用 `reqwest` 发一个 HTTP 请求，怎样用 `axum` 启动一个服务器。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **npm**：JavaScript 的包管理器，也就是替你下载包、管理包的管家工具。它管理的**包**（package），就是别人写好、发布出来、可以直接拿来用的一份代码。
> - **crate**：Rust 的 crate 就相当于 npm 的包，同一个意思，在 JavaScript 那边叫包，在 Rust 这边叫 crate。为了分清，这一章凡是 Rust 的都写 crate，“包”只指 npm 的包。
> - **JSON**：一种用文字写数据的格式，长得像 JavaScript 的对象（object），比如 `{"id": 7, "name": "Ada"}`。程序之间传来传去的数据，最常用这种格式。
> - **序列化（serialization）**：把程序里的一个值（比如一个结构体）打包成文字或字节，方便保存、方便在网上传输。**反序列化（deserialization）** 是反过来：把文字拆包，还原成程序里的值。
> - **`serde`**：Rust 里专门管“怎么打包、怎么拆包”的 crate。它自己不认得具体的格式，要配一个搭档：**`serde_json`** 专门负责 JSON。
> - **`#[derive(Serialize, Deserialize)]`**：写在结构体头上的一行记号，让编译器替它写好“打包”（`Serialize`）和“拆包”（`Deserialize`）两段代码（`derive` 是第 12.1 章讲过的派生宏）。
> - **结构体（struct）**：把几个相关的数据装在一起的一种类型，相当于 JavaScript 里的对象；里面的每一项叫**字段**（field）。**枚举（enum）**：“多选一”的盒子，一个值只能是列出来的几种情况之一。
> - **`Option`**：“盒子里可能有、也可能没有”的类型：有东西是 `Some(值)`，没有是 `None`。
> - **HTTP**：浏览器和服务器在网上说话用的规矩。一方发出**请求**（request），另一方回一个**响应**（response）。一直守着、等别人来问、专门负责回答的程序叫**服务器**（server）；发问的一方叫**客户端**（client）。
> - **`reqwest`**：Rust 里发 HTTP 请求的 crate，也就是一个客户端。**`axum`**：Rust 里写服务器、回答 HTTP 请求的 crate。

语言本身你已经学会了，可 Rust 周围那一整套现成的 crate 和工具（大家叫它“生态”）你还没碰过：写 JavaScript 的人发网络请求时爱用 `axios`，到了 Rust 该换成哪个 crate？写服务器时爱用 `express`，又该换成哪个？这一章先给你一张对照表，再细讲 JSON 和 HTTP——大多数程序都离不开这两样。

### 给用惯 npm 的人：一张 crate 地图

npm 给你的东西，有一部分在 Rust 和 Cargo 里是自带的；剩下的，通常也有一个大多数人都用的 crate。表里的“内置”意思是：语言自带，不用另外下载。下面这些，是你最可能用到的：

> **📖 名词解释**（表里的词）
> - **依赖（dependency）**：你的程序要用到的、别人写好的包和 crate。“加一个依赖”就是“多用一个现成的包或 crate”。
> - **`axios`**：JavaScript 里发 HTTP 请求的一个包。**Express**：JavaScript 里写服务器最常用的一个包。
> - **zod**：一个检查数据形状的包。你先写一张“规格表”，不合规格的数据就被拦下来。
> - **lodash**：一大袋处理数组、对象的现成小函数。
> - **date-fns、dayjs**：处理日期和时间的两个包。
> - **commander、yargs**：写命令行工具时，用来解析命令行参数的两个包。
> - **Jest、Vitest**：两套测试框架，也就是帮你写测试、跑测试的工具。
> - **uuid**：生成“通用唯一标识符”的包。标识符是一串几乎不会重复的编号，常用来给每条数据当身份证号。
> - **事件循环（event loop）**：JavaScript 里负责把事情一件件排队处理的调度员。
> - **pino、winston**：两个写日志的包。日志是程序运行时把发生的事记下来的记录。
> - **`RegExp`**：正则表达式——用符号描述“文字长什么样”的一种写法，用来查找和匹配文本。
> - **结构化日志**：每一行日志都带固定的栏目（时间、级别、事件名），而不是一段随意的文字，方便程序去搜索和统计。
> - **迭代器**：一条传送带，每次吐出一个元素。Rust 标准库里有一大批搭在传送带上的方法（第 12 章）。
> - **异步（async）和运行时（runtime）**：异步是“发起一件事之后不站在原地干等，等有结果了再回来处理”。异步的代码不会自己跑，要有一个运行时在背后推它走，就像负责催单的服务台（第 13.1 章）。
> - **路由（route）**：一条登记：“这样的请求，交给这个函数处理”。
> - **`Err`**：`Result` 里表示“失败了”的那一半，另一边是 `Ok`。

| 在 JavaScript 里你用 | 在 Rust 里你用 |
|---|---|
| `fetch`（内置）、axios | `reqwest` —— 一个 HTTP 客户端 |
| Express | `axum` —— 一个带路由的 HTTP 服务器 |
| `JSON.parse`、`JSON.stringify`（内置） | `serde` 配上 `serde_json` —— 按你的类型检查过的 JSON |
| zod | `serde` —— 结构体就是规格表；对不上规格的数据是一个 `Err` |
| lodash | 标准库的迭代器方法（第 12 章）；想再要一点别的，用 `itertools` |
| `Date`（内置）、date-fns、dayjs | `chrono` 或 `time` |
| commander、yargs | `clap`（第 2 章） |
| Jest、Vitest | `cargo test`，cargo 自带（第 14.1 章） |
| uuid | `uuid` |
| 事件循环（内置） | `tokio`，异步运行时（第 13.1 章） |
| `throw` 和各种错误类 | `thiserror` 和 `anyhow`（第 9 章） |
| `console.log`（内置）、pino、winston | `tracing` —— 结构化日志 |
| `RegExp`（内置） | `regex` |
| `Math.random`（内置） | `rand` |

crate 都发布在 https://crates.io 上，说明书放在 https://docs.rs 上。怎样用 `cargo add` 往项目里加一个 crate，第 8.1 章讲过。本章剩下的部分只细讲三个：`serde`、`reqwest` 和 `axum`。

***

## 深入 serde：写给 JavaScript 开发者的 JSON

> **📖 名词解释**
> - **TypeScript**：JavaScript 的“加强版”：可以在代码里写明每个值的类型，让编译器替你检查。下面代码里的 `interface` 和 `as` 都是 TypeScript 的写法。
> - **接口（interface）**：TypeScript 里描述“一个对象应该有哪些字段、各是什么类型”的写法。它只是写给编译器看的说明，程序一跑起来就不存在了。
> - **`as` 断言**：写 `值 as 类型`，意思是“相信我，它就是这个类型”。这是一句承诺，不会真的去检查。
> - **键和值**：JSON 和 JavaScript 对象里的每一项都是“名字：值”的配对。名字叫**键**（key），比如 `"email"`；后面的内容叫**值**（value）。**数组（array）**：一串按顺序排好的值，比如 `[1, 2, 3]`。
> - **API**：一个程序开放给别的程序使用的“服务窗口”。这里指网站上专门给程序访问、会返回数据的网址。
> - **特性（feature）**：一个 crate 里可以单独打开或关上的一小块功能。用不到的功能关着，编译起来更快。

> **💡 生活比喻**
> 把结构体想成一张印好栏目的表格。写 JSON 像把表格里的内容念成一串文字，好装进信封寄走（打包）；读 JSON 像照着这串文字把表格重新填一遍（拆包）。在 JavaScript 里，寄来的信照样念、照样往表格里填，可是没人管填进去的内容对不对得上栏目。在 Rust 里，表格的栏目是固定的，拆包时一格一格核对，对不上就不收。
>
> 对应到程序里：表格是结构体；打包是序列化，拆包是反序列化；“一格一格核对”的规则写在结构体的定义里，由 `serde` 来执行。

在 JavaScript 里，JSON 和你写的类型没有任何关系：`JSON.parse` 给你一个对象就完事了；接口也好，`as` 断言也好，都只是一句承诺。到了 Rust，读进来接受什么、写出去得到什么，由结构体说了算。`serde` 负责把结构体或枚举变成数据、再变回来；`serde_json` 负责 JSON 这种格式的具体写法；打开了 `derive` 这个特性，`#[derive(Serialize, Deserialize)]` 才能用。先建一个项目，把这一章要用的 crate 加上：

```bash
$ cargo new crates-demo
$ cd crates-demo
$ cargo add serde --features derive
$ cargo add serde_json
$ cargo add tokio --features full
$ cargo add reqwest --features json,query
$ cargo add axum
```

上面命令里的 `--features` 后面列的，就是加这个 crate 时顺手打开的特性，比如 `serde` 的 `derive`。

### 用结构体代替接口

```ts
// TypeScript —— 接口描述了数据的形状；JSON.parse 并不检查它
interface User {
  id: number;
  fullName: string;
  email?: string;            // 可选：这个键可以不出现
  tags?: string[];           // 也是可选：可以没有，也可以是一个字符串数组
  isActive: boolean;
}
const text = '{"id": 7, "fullName": "Ada Lovelace", "isActive": true}';
const user = JSON.parse(text) as User;       // `as` 是对编译器的承诺，不是检查
console.log(user.fullName);                  // Ada Lovelace（打印出名字）
console.log(user.email, user.tags);          // undefined undefined（两个都没有值）
console.log(JSON.stringify(user));           // {"id":7,"fullName":"Ada Lovelace","isActive":true}
console.log(JSON.stringify(user, null, 2));  // 同样的数据，每层缩进两个空格
```

```rust
// Rust —— 结构体就是规格表：serde 照着它把 JSON 读进来，也照着它写回去
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]           // Serialize：结构体 → JSON；Deserialize：JSON → 结构体
#[serde(rename_all = "camelCase")]          // full_name 和 is_active 变成 fullName 和 isActive
struct User {
    id: u32,
    full_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]   // 是 None 就不写这个键，像一个值为 undefined 的属性
    email: Option<String>,                              // 键缺失，或者值为 null：得到 None
    #[serde(default)]                         // 键缺失：得到一个空的 Vec，就像默认值是 []
    tags: Vec<String>,
    is_active: bool,
}

fn main() -> Result<(), serde_json::Error> {
    let text = r#"{"id": 7, "fullName": "Ada Lovelace", "isActive": true}"#;
    let user: User = serde_json::from_str(text)?;        // 像 JSON.parse，但会对照结构体检查
    println!("{}", user.full_name);                      // Ada Lovelace（打印出名字）
    println!("{:?} {:?}", user.email, user.tags);        // None []（没有邮箱；标签是空列表）
    println!("{}", serde_json::to_string(&user)?);       // {"id":7,"fullName":"Ada Lovelace","tags":[],"isActive":true}
    println!("{}", serde_json::to_string_pretty(&user)?);   // 相当于 JSON.stringify(user, null, 2)
    Ok(())
}
```

上面这段 TypeScript 代码做的事：`interface User` 是一张说明，写着“一个用户应该长什么样”：`id` 是数字，`fullName` 是字符串，`isActive` 是布尔值（`true` 或 `false`）；名字后面带 `?` 的两项是可选的，可以没有。`JSON.parse(text)` 把那段 JSON 文字变成一个对象，`as User` 是在向编译器保证“它就是 `User`”，其实什么都没检查。接下来四行 `console.log`（打印）：先打印名字 `Ada Lovelace`；再打印 `user.email` 和 `user.tags`，得到两个 `undefined`（“这里没有值”）；最后两行把整个对象变回 JSON 文字：第一行压成一整行，第二行每层缩进两个空格。注意输出里根本没有 `email` 和 `tags`：没有值的属性，`JSON.stringify` 直接不写。

Rust 这段代码做的事和 TypeScript 那边一一对应，只有一处不同：写出去的 JSON 多了一项 `"tags":[]`。因为 Rust 这边的 `tags` 不是“可能没有”，而是“缺了就当空列表”。`#[derive(Serialize, Deserialize)]` 让编译器把两个方向的转换代码都写好（第 12.1 章讲过）。`serde_json::from_str` 相当于 `JSON.parse`，只有一点不同：它不只对“根本不是 JSON 的文字”返回 `Err`，对“是 JSON、但和结构体对不上”的也返回 `Err`——比如缺了 `isActive`，或者 `id` 该是数字、却写成了字符串。结构体里没有的键（比如 `"role"`）则直接忽略。

- **名字。** 网上的 API 多半用 camelCase（驼峰命名：第一个单词小写，后面每个单词的首字母大写，比如 `fullName`），Rust 代码用 snake_case（蛇形命名：单词之间用下划线隔开，比如 `full_name`）。`#[serde(rename_all = "camelCase")]` 在读和写两个方向上给每个字段改名；只想改一个字段，就在它上面写一行 `#[serde(rename = "createdAt")]`。
- **可以没有的字段。** `email: Option<String>` 对应 `email?: string`：键缺失，或者写成 `"email": null`，得到的都是 `None`。不加 `skip_serializing_if`，写出去时 `None` 会变成 `null`。
- **默认值。** `#[serde(default)]` 让 `tags` 在键缺失时得到一个空的 `Vec`；写成 `null` 仍然是错误。

### 用枚举代替可辨识联合

> **📖 名词解释**
> - **可辨识联合（discriminated union）**：TypeScript 的一种写法。把几种字段不同的对象列成“多选一”，靠一个公共字段（这里是 `kind`）看出是哪一种。

> **💡 生活比喻**
> 车票上印着“高铁”还是“普快”，就是它的种类。看到种类，你就知道票面上该有哪些栏目。有人递来一张写着“火箭”的车票，售票系统里根本没有这种票，就该拒收，而不是硬当成其中某一种。
>
> 对应到程序里：车票是一个 JSON 对象；种类是 `"kind"` 这一项的值；每一种车的栏目，是枚举的一个变体；“拒收”就是 `from_str` 返回 `Err`。

```ts
// TypeScript —— 可辨识联合：看 `kind` 的值，就知道还有哪些字段
type Shape =
  | { kind: "circle"; radius: number }
  | { kind: "rectangle"; width: number; height: number };

const text = '{"kind": "circle", "radius": 2}';
const shape = JSON.parse(text) as Shape;     // 只是相信它，从没检查过
if (shape.kind === "circle") {
  console.log(shape.radius);                 // 2（打印出半径）
}
const other = JSON.parse('{"kind": "triangle", "size": 2}') as Shape;
console.log(other.kind);                     // triangle（三角形）—— 没有任何东西拦住它
```

```rust
// Rust —— 带标签的枚举：同样的 JSON；名字对不上任何一个变体，就是错误
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]     // {"kind": "circle", "radius": 2.0}
enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
}

fn main() {
    let text = r#"{"kind": "circle", "radius": 2}"#;
    let shape: Shape = serde_json::from_str(text).unwrap();        // 像 `as Shape` 断言，但会检查
    println!("{}", serde_json::to_string(&shape).unwrap());        // {"kind":"circle","radius":2.0}
    if let Err(error) = serde_json::from_str::<Shape>(r#"{"kind": "triangle", "size": 2}"#) {
        println!("{error}");   // unknown variant `triangle`, expected `circle` or `rectangle` at line 1 column 19
                                 // （报错的意思：不认识 `triangle` 这个变体，只认 `circle` 或 `rectangle`；
                                 //   at line 1 column 19 说的是出错位置在第 1 行第 19 列）
    }
}
```

上面这段 TypeScript 代码做的事：`type Shape` 把“圆”和“长方形”两种对象列成二选一，靠 `kind` 这一项来区分。`JSON.parse(text) as Shape` 把文字变成对象，再凭一句承诺说它是 `Shape`。于是 `shape.kind` 是 `"circle"`，进入 `if`，打印出半径 2。后面那段文字里写着 `"kind": "triangle"`，根本没有这种形状，可是 `other.kind` 照样打印出 `triangle`，没有任何东西拦住它。

Rust 这段代码的不同：`#[serde(tag = "kind")]` 让写出去的 JSON 带上 `"kind"` 这一项，值就是变体的名字，其他字段和它并排放着——正好是 TypeScript 那个联合类型的形状。枚举上的 `rename_all = "camelCase"` 把变体的名字改成驼峰写法，所以 `Circle` 写出去是 `circle`。读入这一步是 JavaScript 做不到的：`{"kind": "triangle", …}` 对不上任何一个变体，`from_str` 就返回一个 `Err`，而 `as Shape` 断言会把它放行（第 6.1 章提到过这一点）。

如果一段 JSON 的形状你事先并不知道，就把它读进 `serde_json::Value`——一个“任何 JSON 都装得下”的类型。用它就像翻一个普通对象：`payload["user"]["name"]` 在键不存在时，得到的是一个表示 null 的 `Value`，不会崩溃。`as_str()`、`as_u64()` 和 `as_array()` 是在问“你其实是字符串吗？是整数吗？是数组吗？”，类型对不上就返回 `None`，所以它们返回的是 `Option`。只要你知道形状，还是优先用结构体。

***

## HTTP：reqwest 和 axum

> **📖 名词解释**
> - **标准库**：装好 Rust 就自带的那一批基础代码，不用另外下载。
> - **HTTPS 和 TLS**：HTTPS 是加了密的 HTTP。TLS 是加密用的一套规矩（协议），OpenSSL 和 rustls 都是实现这套规矩的库。
> - **头文件**：用 C 语言（另一种编程语言）写的库附带的“接口说明书”。有的 Rust crate 编译时要读它。

> **💡 生活比喻**
> 一次 HTTP 请求像去餐厅点菜。你（客户端）把想吃的菜写在单子上递过去，这就是请求；后厨（服务器）照单做菜，做好了端回来，这就是响应。HTTPS 版本像把单子和菜都装进上锁的盒子再传：上锁、开锁要一套专门的工具，这套工具就是 TLS 库。
>
> 对应到程序里：写单子、等上菜的是 `reqwest`；收单、做菜的是 `axum`；上锁开锁的工具就是 TLS 库，`reqwest` 从 0.13 版起用的是其中的 rustls。

Rust 的标准库里没有 HTTP，所以一次请求的两头都得靠 crate：`reqwest` 负责发请求，相当于 `fetch`；`axum` 负责回答请求，相当于 Express。两个 crate 的接口都是异步的，所以都需要 `tokio` 当运行时——就是在背后推着异步代码往前走的服务台（第 13.1 章讲过）。`reqwest` 的 `.json()` 需要打开它的 `json` 特性；从 0.13 版起，`.query()` 还需要打开 `query` 特性。

HTTPS 要靠一个 TLS 库来加密，这一点 `reqwest` 换过。从 0.13 版起，它用的是 rustls——一个用 Rust 写的 TLS 库。到 0.12 版为止，它用的是操作系统自带的 TLS 库，在 Linux 上是 OpenSSL，编译时要先装好它的头文件。还在用 0.12 的项目想换成 rustls，就运行 `cargo add reqwest@0.12 --no-default-features --features json,rustls-tls`。

### 像 fetch 一样的请求

> **📖 名词解释**
> - **`fetch`**：JavaScript 自带的、用来发 HTTP 请求的函数（function）。
> - **`GET`**：HTTP 请求的一种，意思是“把这个网址的内容给我”，也是最常见的请求方法。
> - **状态码**：响应开头的一个三位数，表示结果：`200` 是成功，`404` 是“没找到”。
> - **正文（body）**：响应里真正装着内容的那一部分，比如一段 JSON。

> **💡 生活比喻**
> 你寄去一份申请，对方总会回一个信封：信封上盖着一个编号（状态码），信纸上是内容（正文）。编号是“已受理”还是“查无此人”，信封都照样寄回来，不会因为编号不好就半路丢掉。`fetch` 就是这样：不管编号是什么，它都把信封交到你手上；要不要把“编号不好”当成失败，是你自己的决定。
>
> 对应到程序里：信封上的编号是状态码，用 `status()` 去看；信纸是正文；“把编号不好当成失败”就是 `error_for_status()?`。

```js
// JavaScript —— fetch 对任何状态码都会给回结果；response.json() 返回的就是正文里写的东西
async function main() {
  const response = await fetch("https://jsonplaceholder.typicode.com/users/1");
  if (!response.ok) throw new Error(`HTTP ${response.status}`);   // 404 本身不会让 fetch 报错
  const user = await response.json();                             // 什么 JSON 都行：没人检查它的形状
  console.log(user.id, user.name, user.email);                    // 1 Leanne Graham Sincere@april.biz
}
main();
```

```rust
// Rust —— reqwest：同样的请求；.json() 会对照结构体检查响应正文
use serde::Deserialize;
use std::error::Error;

#[derive(Deserialize)]                   // 只写 Deserialize：这个程序只读用户，从不写用户
struct User {
    id: u32,
    name: String,
    email: String,
}

#[tokio::main]                           // 异步的 main 需要 tokio 运行时（第 13.1 章讲过）
async fn main() -> Result<(), Box<dyn Error>> {
    let url = "https://jsonplaceholder.typicode.com/users/1";
    let response = reqwest::get(url).await?.error_for_status()?;    // 404 变成一个 Err
    println!("{}", response.status());                             // 200 OK（状态码和它的文字说明）
    let user: User = response.json().await?;                       // 像 response.json()，但会检查
    println!("{} {} {}", user.id, user.name, user.email);          // 1 Leanne Graham Sincere@april.biz
    Ok(())
}
```

上面这段 JavaScript 代码做的事：`async function` 定义一个异步函数 `main`。它先用 `fetch(网址)` 发出一个请求，`await` 的意思是“等它有结果再往下走”。服务器就算回的是 404（“没找到”），`fetch` 也照常给回一个响应对象，并不报错，所以下一行要看 `response.ok`（状态码表示成功时才是 `true`），不是成功就自己 `throw`（抛出）一个错误。`response.json()` 把响应正文读成对象——正文里写了什么就是什么，没人检查形状。接着打印编号、名字和邮箱。最后一行 `main();` 才是真正让这个函数跑起来。

两个代码块注释里的输出都只是示例：那个网站今天回什么，就打印什么。和 `fetch` 一样，404 不算失败：`reqwest::get` 把响应交给你，状态码要你自己去看 `status()`；或者写上 `error_for_status()?`，它是 `if (!response.ok) throw …` 的一行版本。差别在正文：`response.json()` 给你的就是文字里写的东西；而 `response.json().await?` 一旦标明要的是 `User`，做的就是前面 `from_str` 做的事——正文不是 JSON，或者和结构体对不上，就是一个 `Err`。

每一种失败，报出来的都是同一种错误 `reqwest::Error`；`main` 的返回类型写成 `Box<dyn Error>`（一个“什么错误都装得下”的盒子），`?` 就能用在所有这些错误上（第 9 章讲过）。要做的不只是发一个简单的 `GET` 请求时，就留着一个 `reqwest::Client` 反复用：`client.get(url).query(&[("page", "2")]).send().await?` 会在网址后面加上查询字符串（变成 `?page=2`），`.header("authorization", token)` 加一个请求头（随请求一起发出去的一条附加信息），`client.post(url).json(&new_user).send().await?` 把一个带有 `Serialize` 的结构体当作 JSON 正文发出去。

### 像 Express 一样的服务器

> **📖 名词解释**
> - **处理函数（handler）**：真正生成响应的那个函数。
> - **`Router`（路由器）**：axum 里记着所有路由登记的那本“本子”。
> - **端口（port）**：一台机器上给每个程序专用的门牌号；3000 号端口就是其中一个。
> - **查询字符串**：网址里问号后面的那一部分，比如 `?page=2`。
> - **请求头（header）**：随请求一起发出去的附加信息，每一项都是“名字：值”。
> - **中间件（middleware）**：夹在“收到请求”和“正式处理”中间的一段代码，比如先检查对方有没有带对通行证。在 axum 里它叫**层**（layer）。

```js
// JavaScript —— Express 的一条路由：读 req.params，用 res.json 回答
import express from "express";

const app = express();
app.get("/users/:id", (req, res) => {
  const id = Number(req.params.id);                 // 路径参数拿到手时是字符串
  res.json({ id, name: id === 7 ? "Ada" : "unknown" });
});
app.listen(3000, () => console.log("Listening on http://localhost:3000"));
```

```rust
// Rust —— 用 axum 写的同一条路由：处理函数是一个 async fn，它返回的就是响应
use axum::{extract::Path, routing::get, Json, Router};
use serde_json::json;

async fn user(Path(id): Path<u32>) -> Json<serde_json::Value> {    // /users/7 → id 是 7
    let name = if id == 7 { "Ada" } else { "unknown" };
    Json(json!({ "id": id, "name": name }))         // 相当于 res.json(…)：json! 宏拼出一个 serde_json::Value
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/users/{id}", get(user));           // 相当于 app.get("/users/:id", user)；在 axum 0.8 里，:id 写成 {id}
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("Listening on http://127.0.0.1:3000"); // Listening on http://127.0.0.1:3000（程序打印的提示行）
    axum::serve(listener, app).await.unwrap();      // 不停地响应请求，直到你按 Ctrl+C 把它停掉
}
```

上面这段 JavaScript 代码做的事：`express()` 造出一个应用 `app`。`app.get("/users/:id", …)` 登记一条路由：有人访问 `/users/` 加上任意一段文字时，就调用后面那个函数。网址里的 `:id` 是占位符，真正的那段文字从 `req.params.id` 拿到，而且拿到的永远是字符串，所以先用 `Number(…)` 转成数字。`res.json({ id, name: … })` 把一个对象当作 JSON 回给对方：`id` 等于 7 时名字是 `"Ada"`，否则是 `"unknown"`。最后一行让服务器守在 3000 号端口上等请求，准备好以后打印一行提示。

Rust 这段代码的不同：处理函数就是一个“返回响应”的函数。`Json(value)` 能把任何实现了 `Serialize` 的值发出去，相当于 `res.json(value)`。`Router::new().route(path, get(handler))` 是在新建的路由器上登记一条路由，相当于 `app.get(path, handler)`；HTTP 里另外三种常见的请求方法（提交、替换、删除），对应 `axum::routing` 里的 `post`、`put` 和 `delete`。`{id}` 就是 Express 里的 `:id`。处理函数用 `Path(id): Path<u32>` 接收它，拿到手已经是数字了；要是访问 `/users/seven` 这样的路径，axum 自己就回一个 400（“请求有误”），处理函数根本不会运行。`bind` 和 `axum::serve` 都是 `async`，所以 `main` 头上要写 `#[tokio::main]`。

用 `cargo run` 启动这个程序，在浏览器里打开 http://127.0.0.1:3000/users/7，你会看到 `{"id":7,"name":"Ada"}`。这是最小的、但有用的服务器。共享状态（几个请求都要用到的一份数据）、读取 JSON 正文、错误响应和测试，[第 17 章 — 综合大项目：做一个短链接服务](ch17-capstone-project.md) 会一步一步搭出来；中间件（由 `tower` 这个 crate 提供的“层”）是第 15 章的主题。

## 进阶：五个常用的 crate：装的时候要不要开特性

本章开头那张表把 npm 的包和 Rust 的 crate 一一对上了。这一节从表里挑出五个常用的。每个配一段不超过 10 行的代码，说清三件事：它对应 JavaScript 的哪一样东西；装它的命令是什么；装的时候要不要打开特性。

> **📖 名词解释**（这一节的词）
> - **特性（feature）**：一个 crate 里可以单独打开或关上的一小块功能。可以把它想成一个有名字的开关，第 8.1 章讲过。`cargo add` 后面的 `--features`，说的是“加这个 crate 时，顺手打开哪几个开关”。
> - **`[dependencies]`**：`Cargo.toml` 里的一个小标题，长这样：一对方括号包着 `dependencies`（“依赖”）这个词。它下面一行一个，列着这个项目要用的 crate，比如 `serde_json = "1.0.158"`。`cargo add` 做的事，就是在这一节里加一行。用编辑器打开 `Cargo.toml` 就能看到它。
> - **骰子**：一个小方块，六个面上写着 1 到 6。掷一次，朝上的那个数就是结果。

下面每段代码都放进一个项目的 `src/main.rs` 里。每换一段，就把 `src/main.rs` 整个换掉。想亲手试，用前面建好的 `crates-demo` 项目就行。五段里 `clap` 和 `rand` 还没装。装它们的命令，讲到它们时再给。

### `serde` 配 `serde_json`：对应 `JSON.parse` 和 `JSON.stringify`

JavaScript 自带 `JSON.parse` 和 `JSON.stringify`，不用装任何包。Rust 的标准库里没有 JSON，所以要用两个 crate。`serde` 定规矩：一个结构体该怎样打包、怎样拆包。`serde_json` 认识 JSON 这种文字，照着规矩读写。装它的命令是两条，前面“深入 serde”那一节开头写过：

```bash
$ cargo add serde --features derive
$ cargo add serde_json
```

`serde` 要打开 `derive` 这个特性。不打开，`#[derive(Serialize, Deserialize)]` 这一行就编译不过。`serde_json` 不用开任何特性。

```rust
// Rust —— JSON.parse、JSON.stringify 的对应物：serde_json 负责读写，serde 定下规矩
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct User { name: String }

fn main() {
    let ada: User = serde_json::from_str(r#"{"name": "Ada"}"#).unwrap();   // 像 JSON.parse
    println!("{}", serde_json::to_string(&ada).unwrap());                  // {"name":"Ada"}
}
```

上面这段 Rust 代码做的事：为了省地方，`struct User { name: String }` 写在了一行里。它只有一个字段 `name`。`let ada: User = …` 那一行像 `JSON.parse`，把一段 JSON 文字读成 `User`。最后那个 `println!` 像 `JSON.stringify`，把 `ada` 写回 JSON 文字，打印 `{"name":"Ada"}`。两行末尾的 `unwrap()` 第 6 章讲过：成功就把值交出来，失败就崩溃。`r#"…"#` 是一种字符串写法，第 1 章提过：里面的双引号不用加反斜杠。

### `clap`：对应 commander 和 yargs

写命令行工具时，JavaScript 用 commander 或 yargs 读命令行参数。Rust 用 `clap`。第 2 章“初识 clap”那一节讲过它。这里只提一句：参数写成结构体的字段。装它的命令：

```bash
$ cargo add clap --features derive
```

要打开 `derive` 这个特性。`#[derive(Parser)]` 这一行靠它才管用。

```rust
// Rust —— commander、yargs 的对应物：clap。结构体的字段就是命令行参数
use clap::Parser;

#[derive(Parser)]
struct Args {
    name: String,                         // 位置参数：cargo run -- Ada 里的 Ada
}

fn main() {
    let args = Args::parse();
    println!("Hello, {}!", args.name);    // cargo run -- Ada → Hello, Ada!
}
```

上面这段 Rust 代码做的事：这是第 2 章那个 `Args`，只留了 `name` 一栏。`name` 这种前面不带短横线的参数，叫位置参数。它靠排在第几个来对上字段。`Ada` 是命令行上第一个词，对上第一个字段 `name`。运行 `cargo run -- Ada`，`--` 后面的 `Ada` 交给你的程序，cargo 不碰，第 2 章讲过。于是 `args.name` 就是 `"Ada"`，打印 `Hello, Ada!`。不带参数直接运行 `cargo run`，clap 会打印一段话，告诉你少了 `<NAME>`，然后停下。这段话是 clap 自己写的，你一个字都没写。

### `tokio`：对应事件循环

JavaScript 自带事件循环，异步代码一写出来就有人推着走。Rust 的标准库不带这个东西，要请一个运行时。用得最多的是 `tokio`。装它的命令：

```bash
$ cargo add tokio --features full
```

要打开特性，而且一口气全打开。`full` 的意思是“把 tokio 的附加功能全打开”，第 13.1 章讲过。

```rust
// Rust —— 事件循环的对应物：tokio。它在背后推着异步代码往前走
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    println!("start");
    sleep(Duration::from_millis(100)).await;   // 等 100 毫秒，像 setTimeout
    println!("done");                          // start → done
}
```

上面这段 Rust 代码做的事：`#[tokio::main]` 先启动 tokio 这个服务台，再把 `main` 交给它。第 13.1 章讲过。程序打印 `start`，等 100 毫秒，再打印 `done`。`start` 是“开始”，`done` 是“做完了”。`sleep` 造出一张“等一会儿”的小票，`.await` 才是真正开始等。

不开 `full` 的话，这段编译不过。实际运行过一次，屏幕上有三段报错，按顺序是：

1. 第 3 行 `use tokio::time::sleep;` 的报错。结论是 `` cannot find `time` in `tokio` ``。意思是“在 tokio 里找不到 `time`”。`sleep` 住在 tokio 的 `time` 里面，所以它找不到。
2. `#[tokio::main]` 的报错，说 tokio 里没有 `main`。
3. 还是 `#[tokio::main]` 的报错，说 `main` 不能是 `async` 的。

先报的是第 3 行，不是 `#[tokio::main]` 那行。因为第 3 行的 `use` 在文件里排得更靠上。三段说的是同一件事：`full` 没打开。

### `reqwest`：对应 `fetch` 和 axios

JavaScript 发 HTTP 请求，用自带的 `fetch`，或者 axios。Rust 的标准库里没有 HTTP，最常用的是 `reqwest`。它提供的函数都是异步的，所以 `tokio` 也得装。装它的命令：

```bash
$ cargo add tokio --features full
$ cargo add reqwest --features json,query
```

`reqwest` 要打开 `json` 和 `query` 两个特性。`json` 给 `.json()` 用，`query` 给 `.query()` 用。这两个方法前面都提过。这两条命令，前面“深入 serde”那一节开头的那组命令里也有。下面这段要联网：

```rust
// Rust —— fetch、axios 的对应物：reqwest。这一段要联网
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let text = reqwest::get("https://jsonplaceholder.typicode.com/users/1").await?.text().await?;
    println!("{}", text);
    Ok(())
}
```

上面这段 Rust 代码做的事：`reqwest::get(网址)` 发一个请求，相当于 `fetch`。它后面的 `.await` 等回音。`.text()` 把回来的正文读成一段文字，它后面的 `.await` 再等它读完。最后整段打印出来，是那个用户的数据，一共 23 行。`Box<dyn std::error::Error>` 是“什么错误都装得下”的盒子，前面“像 fetch 一样的请求”那一节用过。那里写的是短名 `Box<dyn Error>`，靠一行 `use` 请进来。这里写的是全名，省掉了那行 `use`。`json` 这个特性这段没用到，读 JSON 正文时才用。

### `rand`：对应 `Math.random`

JavaScript 的 `Math.random` 给一个 0 到 1 之间的小数，要别的范围得自己算。Rust 的 `rand` 直接按你要的范围给数。装它的命令：

```bash
$ cargo add rand
```

不用开任何特性。两边各掷一个骰子：

```js
// JavaScript —— Math.random 给 0 到 1 之间的小数，要自己变成 1 到 6 的整数
const dice = Math.floor(Math.random() * 6) + 1;   // dice 是“骰子”
console.log(`You rolled ${dice}`);        // You rolled 5（You rolled 是“你掷出了”；每次不一样）
```

```rust,ignore
// Rust —— Math.random 的对应物：rand。直接说清要 1 到 6
fn main() {
    let dice = rand::random_range(1..=6);   // dice 是“骰子”：1 到 6 的整数，每次不一样
    println!("You rolled {dice}");          // You rolled 5
}
```

上面两段代码做的事：`You rolled` 是“你掷出了”。JavaScript 那边，`Math.random() * 6` 得到 0 到 6 之间的小数。`Math.floor` 砍掉小数部分，得到 0 到 5 的整数，再加 1。引号里的 `${dice}` 是把 `dice` 的值填进这句话，相当于 Rust 的 `{dice}`。Rust 那边一句话说完：`rand::random_range(1..=6)` 要的是 1 到 6 的整数。`..=` 第 4 章讲过，两头的数都算在内。两边的打印都不带引号，5 只是其中一次的结果。

### 五个 crate，一张小表

| crate | JavaScript 那边 | 装它的命令 | 要打开的特性 |
|---|---|---|---|
| `serde` 配 `serde_json` | `JSON.parse`、`JSON.stringify` | `cargo add serde --features derive`，再 `cargo add serde_json` | `serde` 要 `derive`，`serde_json` 不要 |
| `clap` | commander、yargs | `cargo add clap --features derive` | `derive` |
| `tokio` | 事件循环 | `cargo add tokio --features full` | `full` |
| `reqwest` | `fetch`、axios | `cargo add reqwest --features json,query` | `json` 和 `query`，还要先装 `tokio` |
| `rand` | `Math.random` | `cargo add rand` | 不要 |

### 怎么挑一个 crate

表里没有的活，就得自己找 crate。打开 https://crates.io 。页面最上面有一个搜索框，在里面打关键词，比如 `date`。搜出来一个列表，一行一个 crate。点一个名字，进入它自己的页面。出来好几个候选时，在它的页面上看三样：

1. **下载量。** 页面右边有一栏。写着 Downloads（下载）的那一节，就是它被下载了多少次。用的人多，说明它被更多人试过，毛病早被人找出来了。两个候选拿不定主意时，选下载多的那个。
2. **文档全不全。** 同一栏里有一行 Documentation（文档），是个链接。点它，会打开 https://docs.rs 上这个 crate 的说明书。好的说明书，开头就有能照着抄的例子。每个函数旁边有一两句说明。翻开只有一堆名字、一句话没有的，先放一放。
3. **最近有没有更新。** 同一栏里有一节 Versions（版本），列着每个版本号和它的日期。最近还有新版本，说明还有人管它。好几年没动的，出了新问题就没人修。

网站改版以后，这几节的位置可能变。找不到，就在页面上找这几个英文词。

还有一条省事的办法：相关的 crate 常常共用一个前缀。第 8.1 章说过，`serde`、`serde_json`、`serde_derive` 是一家。看到 `tokio` 和 `tokio-stream`，也能猜到它们是一家。拿不准的时候，先用这一章表里的 crate。它们都是用的人最多的那几个。

## 进阶：这一章常见的三个错误

这一章的代码要用好几个 crate。出岔子的地方，常常不在代码本身，而在代码外面的两样东西。一样是 `Cargo.toml` 里登记了什么，另一样是 `src/main.rs` 开头 `use` 了什么。下面三个错，几乎人人都会遇到一次。三个都编译不过，程序根本不会运行。

看报错的办法第 2 章说过，只看三处：`error:` 那一行是结论；`-->` 那一行是地点；代码下面的箭头指出是哪个位置。

下面三段都是写错的代码，看它错在哪就行。想亲眼看报错，先弄清几件事：

- **在哪段代码上试**：把写错的那段换进 `crates-demo` 项目的 `src/main.rs`，运行一次，看完换回下一段。
- **命令在哪打**：在 `crates-demo` 文件夹里打。
- **注释可以不打**：每段第一行的中文注释可以不打。不打的话，报错里的行号各减 1。
- **行号怎么数**：下面说的“代码第几行”，都是把第一行注释算进去数的。
- **项目怎么建**：还没建 `crates-demo`？照前面“深入 serde”那一节开头的命令建一个。至少要有 `serde` 和 `serde_json` 两个 crate。

> **📖 名词解释**（这一节的词）
> - **作用域（scope）**：一段代码能看见哪些名字的范围。第 12.1 章说过，`in this scope` 就是“在这个作用域里”。
> - **trait**：能力清单，写明一个类型“会做哪些事”，第 10 章讲过。`std::error::Error` 是其中一张，意思是“这种类型可以拿来当错误用”。
> - **便条**：第 8 章给 `use` 起的叫法。一行 `use`，就是贴一张便条。上面写着一个短名字和它的全名。
> - **编号**：有的报错在 `error` 后面带着方括号，里面是 E 加一个数，比如 E0433。那是编译器给常见的错编的号。

三段都试完，把 `src/main.rs` 换回前面任意一段能运行的代码。

### 错误一：忘了开特性

`cargo add serde` 的时候，漏掉了 `--features derive`。先亲手把开关关掉，看一遍报错。三步：

1. 用编辑器打开 `crates-demo` 的 `Cargo.toml`。它在 `crates-demo` 文件夹里，和 `src` 并排。
2. 找到 `serde` 那一行，把 `, features = ["derive"]` 这一截删掉。
3. 按 Ctrl+S 保存。删完那一行长这样：

```toml
serde = { version = "1.0.230" }
```

版本号可能和书上不同。你也许担心，`crates-demo` 里还装着别的 crate，它们会不会顺手把 `derive` 打开。不会。书上装的 tokio、reqwest、axum 都不打开它。连它们一起试过，报错一模一样。

再把 `src/main.rs` 换成下面这段。它是前面“用结构体代替接口”那一段的缩短版：

```rust,ignore
// Rust —— ❌ 用了 #[derive(Serialize, Deserialize)]，可 serde 没开 derive 这个特性
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct User {
    name: String,
}
fn main() -> Result<(), serde_json::Error> {
    let ada: User = serde_json::from_str(r#"{"name": "Ada"}"#)?;
    println!("{}", ada.name);
    Ok(())
}
```

这段为了省地方，`}` 和 `fn main` 之间没有空行。运行 `cargo run`，屏幕上刷出三段红字。只看第一段，只留重要的七行：

```bash
error: cannot find derive macro `Serialize` in this scope
   --> src/main.rs:4:10
    |
  4 | #[derive(Serialize, Deserialize)]
    |          ^^^^^^^^^
    |
note: `Serialize` is a trait, not a derive macro
```

屏幕上看到的，和这七行一样。`note:` 下面还有几行没抄。它们引的是 serde 这个 crate 自己文件里的代码，行号是三位数。为了让上下对齐，编译器把整段往右挪了两格。所以这段里 `-->` 前面的空格，比错误二那段多两个。你屏幕上的空格要是和书上差一两个，也不用管，看字就行。

按三处来看：

- **结论**（第一行）：`cannot find` 是“找不到”。`derive macro` 是“派生宏”，第 12.1 章讲过。`in this scope` 是“在这个作用域里”。整句的意思：能找的地方都找了，没有名叫 `Serialize` 的派生宏。`error:` 后面没有编号。编译器没给这一种错编号。错误二、三的报错有编号，只是因为那两种它编了号。有没有编号，不影响找错。
- **地点**（第二行）：`src/main.rs:4:10`，代码第 4 行、第 10 个字符。正是 `Serialize` 这个词的开头。
- **箭头**：一排 `^` 指着 `Serialize`。最后那行以 `note:` 开头，是一句附带的说明。它的意思是“`Serialize` 是一张能力清单，不是派生宏”。

再问两个问题：

- **为什么错**：`#[derive(Serialize)]` 要用 serde 自带的派生宏。这个派生宏只在 `derive` 特性打开时才有。开关关着，编译器找不到它。它能找到的只有一个同名的 trait，所以说它不是派生宏。编译器不会提醒你去开特性。这是这个错难认的地方。
- **怎么改**：代码一个字不用改。把开关打开，在 `crates-demo` 文件夹里运行：

```bash
$ cargo add serde --features derive
```

再运行 `cargo run`，打印 `Ada`。打开 `Cargo.toml` 看一眼，`serde` 那一行变回了 `serde = { version = "1.0.230", features = ["derive"] }`。后面几段红字也一起消失了。

### 错误二：用了 crate，却忘了 `cargo add`

这一段要在一个没装 `rand` 的项目里，才看得到报错。前面试掷骰子那段时，已经在 `crates-demo` 里运行过 `cargo add rand`。照着做过的话，现在运行只会打印 `You rolled 4`，看不到报错。所以先把它拿掉。用编辑器打开 `Cargo.toml`，把 `rand = "0.10.5"` 那一行删掉，按 Ctrl+S 保存。版本号可能不同，认 `rand` 开头的那一行就行。不想动 `crates-demo`，也可以新建一个项目来看：`cargo new no-rand`，再 `cd no-rand`。下面这段的命令，就改在 `no-rand` 文件夹里打。看完错误二，回到 `crates-demo` 做错误三。

拿掉以后，`Cargo.toml` 里没有 `rand`，cargo 就不会去下载它。代码和前面掷骰子的那段一样，只是第一行的注释换成了一句说明：

```rust,ignore
// Rust —— ❌ 用了 rand，却忘了先运行 cargo add rand
fn main() {
    let dice = rand::random_range(1..=6);
    println!("You rolled {dice}");
}
```

把 `src/main.rs` 换成这段，运行 `cargo run`：

```text
error[E0433]: cannot find module or crate `rand` in this scope
 --> src/main.rs:3:16
  |
3 |     let dice = rand::random_range(1..=6);
  |                ^^^^ use of unresolved module or unlinked crate `rand`
  |
  = help: if you wanted to use a crate named `rand`, use `cargo add rand` to add it to your `Cargo.toml`
```

按三处来看：

- **结论**（第一行）：`cannot find module or crate` 是“找不到这个模块或者 crate”。第 8 章的常见错误里，错误二就是这句话，编号也是 E0433。这次找不到的名字是 `rand`。
- **地点**（第二行）：`src/main.rs:3:16`，代码第 3 行、第 16 个字符。数的时候，空格也算。正是 `rand` 这个词的开头。
- **箭头**：`^^^^` 指着 `rand`。后面那句 `unresolved module or unlinked crate`，第 8 章也说过：编译器不认识 `rand` 这个名字。

这次还有第四处值得看。最后那行以 `= help:` 开头，是编译器给的帮助。`if you wanted to use a crate named rand` 是“如果你想用一个叫 `rand` 的 crate”。后半句直接把命令告诉了你：`cargo add rand`。

再问两个问题：

- **为什么错**：代码里的 `rand::random_range(…)` 只是说“我要用这个 crate”。cargo 只认 `Cargo.toml` 里的登记，第 8.1 章讲过。没登记，cargo 就不去下载它。编译器手里没有这个 crate，只好说不认识。
- **怎么改**：照帮助说的做。在 `crates-demo` 文件夹里运行：

```bash
$ cargo add rand
      Adding rand v0.10.5 to dependencies
```

屏幕上有好几行英文，找到 `Adding rand v0.10.5 to dependencies` 这一行就对了。版本号可能和书上不同。这一步正好把前面删掉的那一行加了回来。再运行 `cargo run`，打印 `You rolled 4`。数字每次不一样。新建了项目来看的，`crates-demo` 不用动。

### 错误三：用了 crate，却忘了 `use`

crate 装好了，名字也写对了，还是可能差一行 `use`。下面这段用了 `Box<dyn Error>`，文件开头却没有写 `use std::error::Error;`：

```rust,ignore
// Rust —— ❌ 写了 Box<dyn Error>，却没有写 use std::error::Error;
use serde_json::Value;

fn main() -> Result<(), Box<dyn Error>> {
    let ada: Value = serde_json::from_str(r#"{"name": "Ada"}"#)?;
    println!("{}", ada["name"]);   // "Ada"
    Ok(())
}
```

`serde_json::Value` 是前面提过的那种类型，什么 JSON 都装得下。`ada["name"]` 像翻一个普通对象，取出键 `name` 下面的值。运行 `cargo run`，报错只留重要的七行。没抄的两行都是竖线。一行在箭头那行和 `help:` 之间，一行在 `2 + use …` 的后面。两行都是空的，只是为了隔开：

```text
error[E0405]: cannot find trait `Error` in this scope
 --> src/main.rs:4:33
  |
4 | fn main() -> Result<(), Box<dyn Error>> {
  |                                 ^^^^^ not found in this scope
help: consider importing this trait
2 + use std::error::Error;
```

按三处来看：

- **结论**（第一行）：`cannot find trait` 是“找不到这张能力清单”。编号 E0405 前面没见过，它是这种错的编号。整句的意思：能找的地方都找了，没有叫 `Error` 的 trait。
- **地点**（第二行）：`src/main.rs:4:33`，代码第 4 行、第 33 个字符。正是 `Error` 这个词的开头。
- **箭头**：`^^^^^` 指着 `Error`。后面那句 `not found in this scope` 还是“在这个作用域里没找到”。

最后两行是以 `help:` 开头的帮助。`consider importing this trait` 是“可以考虑把这张能力清单请进来”。再下面那行 `2 + use std::error::Error;`，开头的 `2 +` 是说“在第 2 行加上这一句”。第 8 章的错误二见过这种写法。

再问两个问题：

- **为什么错**：`Error` 是标准库里的 trait，全名 `std::error::Error`。第 8 章讲过，想用短名字，得先贴一张 `use` 的便条。这段只贴了 `Value` 的便条，没贴 `Error` 的。编译器手里没有叫 `Error` 的便条，所以说不认识。
- **怎么改**：照帮助说的，在第 2 行加上那一行，也就是 `use serde_json::Value;` 的上面。改完是这样：

```rust
// Rust —— ✅ 多了一行 use std::error::Error;
use std::error::Error;
use serde_json::Value;

fn main() -> Result<(), Box<dyn Error>> {
    let ada: Value = serde_json::from_str(r#"{"name": "Ada"}"#)?;
    println!("{}", ada["name"]);   // "Ada"
    Ok(())
}
```

上面这段 Rust 代码做的事：和错的那段相比，只多了第 2 行。运行 `cargo run`，打印 `"Ada"`，带着引号。`Value` 照 JSON 的写法打印，字符串两边的引号保留着。不贴便条也行，把全名直接写进去：`Box<dyn std::error::Error>`。前面“进阶：五个常用的 crate”里 `reqwest` 那段用的就是这种写法。两种改法效果一样。

最后说三个错的共同点。编译器说“找不到”的时候，按顺序问自己三个问题：`cargo add` 了吗？特性打开了吗？`use` 了吗？三个错，正好一个对应一个问题。

这一章要讲的内容到这里就讲完了。接下来那一行“另请参阅”，是几条通向别的章的链接。它后面还有两道练习，想练手就接着往下读。

> 📌 **另请参阅：** [第 15 章 — 迁移模式和案例研究](ch15-migration-patterns-and-case-studies.md) 把 JavaScript 的各种写法改写成 Rust，其中就有一条 Express 路由；[第 16.2 章 — Rust 工具生态](ch16-2-rust-tooling-ecosystem.md) 对比了 JavaScript 和 Rust 两边的工具。这几个 crate 的文档在 https://serde.rs、https://docs.rs/reqwest 和 https://docs.rs/axum。

***

## 进阶：动手做两道题

下面两道题都用 `serde_json` 读 JSON，用的都是这一章讲过的东西。两道题共用一个新项目。

先建项目。看一眼终端的提示符。提示符是终端最后那一行以 `PS` 开头的内容，意思是“现在可以输入了”。它最后要是 `crates-demo` 这样一个项目的名字，先输入 `cd ..`，回到上一级文件夹。它最后要是 `src` 这样的名字，说明你在项目里面更深的一层。先输入 `cd ..` 回到项目文件夹，再输入一次 `cd ..`。拿不准自己在哪，有个稳妥的办法。用文件资源管理器打开你想放新项目的那个文件夹。在地址栏输入 `powershell`，按回车。终端就开在那个文件夹里了，第 2 章讲过。然后照下面四行，一行一条地输入：

```bash
$ cargo new products
$ cd products
$ cargo add serde --features derive
$ cargo add serde_json
```

`products` 是“商品”。后两条命令各会打出几行英文，找到 `Adding serde …` 和 `Adding serde_json …` 这两行就对了。抄代码之前，把输入法切到英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。中文输入法打出来的括号、引号、分号，电脑不认。

<details>
<summary><strong>🏋️ 练习一：一件商品，可以没有备注</strong>（点击展开）</summary>

**挑战**：网上一份商品数据是这样写的：

```json
{"id": 7, "name": "notebook", "price": 3.5, "note": "solid cover"}
```

`id` 是编号，`name` 是名字，`price` 是价格，`note` 是备注。有的商品没有备注。请写出结构体 `Product`，把这段数据读进来，再打印编号、名字、价格和备注。

1. 用编辑器打开 `products` 项目的 `src/main.rs`，把内容整个换成下面两段接起来的样子。段和段中间空一行。中文注释可以不打。两个框第一行的 `// Rust —— …` 也是注释，留在文件中间不打紧，不打也行。把三处 `/* (1) */` 这样的空位换成真正的代码。`/*  */` 平时是注释的写法，这里当成留给你的空位。把 `/*`、`*/` 连同里面的字整个删掉，把代码写在那里。

```rust,ignore
// Rust —— 第一段：结构体。两处空位要你填
use serde::Deserialize;

#[derive(/* (1) */)]                 // 让编译器替 Product 写好“拆包”的代码
struct Product {
    id: u32,
    name: String,
    price: f64,
    note: /* (2) */,                // 可以没有的字段
}
```

```rust,ignore
// Rust —— 第二段：main。一处空位要你填
fn main() -> Result<(), serde_json::Error> {
    let text = r#"{"id": 7, "name": "notebook", "price": 3.5, "note": "solid cover"}"#;
    let p: Product = /* (3) */;     // 把 text 读成 Product
    println!("{} {} {}", p.id, p.name, p.price);          // 7 notebook 3.5
    println!("{}", p.note.unwrap_or(String::from("-")));  // solid cover
    Ok(())
}
```

2. 先认识几样东西，一样一条：
   - `price` 的类型 `f64` 是小数，第 3 章讲过。`p` 是 `product` 的第一个字母，用它当名字，少打几个字。
   - 最后的 `Ok(())` 是“成功了，没有值要交”。只有交回 `Result` 的 `main` 才有它。前面读 JSON 的那几个 `main` 末尾都有。掷骰子、打印 `Hello` 那几段的 `main` 不交回 `Result`，就没有它。
   - 倒数第 3 行 `p.note.unwrap_or(…)` 里的 `unwrap_or` 第 6 章讲过。盒子里有值，就用那个值。是 `None`，就用括号里给的值。括号里写的是 `String::from("-")`，不是光秃秃的 `"-"`。因为 `note` 装的是 `String`，备用的值也得是 `String`。`String::from(…)` 把文字变成 `String`，第 2 章讲过。
3. 提示，分三处：
   - **(1)** 给代码。写 `Deserialize`。`derive` 的括号里写的是派生宏的名字。serde 的派生宏和同名的清单叫同一个名字，这里就是 `Deserialize`。这段只读不写，一个就够。前面“用结构体代替接口”那段的结构体头上写了两个，照着少写一个。
   - **(2)** 想一想再写。数据里的 `note` 可以没有。前面 `User` 的 `email` 也是可以没有的字段，翻回去看它的类型是怎么写的。这里装的是文字，照着写就行。
   - **(3)** 给代码。写 `serde_json::from_str(text)?`。前面 `let user: User = serde_json::from_str(text)?;` 那一行是一样的写法。
4. 运行 `cargo run`，应该打印两行：`7 notebook 3.5` 和 `solid cover`。
5. 做错了会看到什么。(2) 写成了 `String`，第一段数据照样读得进来。可是换成下一步那段数据，没有 `note`，程序就停下了。屏幕上多出一行以 `Error:` 开头的字，里面有 `missing field` 和 `note` 两个词。意思是“少了 `note` 这个字段”。把 (2) 改对，再运行。
6. 再想一想：把 `text` 那一行的数据换成下面这段，没有 `note` 了。运行 `cargo run`，两行各打印什么？看完换回来。

```json
{"id": 8, "name": "pencil", "price": 0.5}
```

<details>
<summary>🔑 参考答案</summary>

(1) 填 `Deserialize`。(2) 填 `Option<String>`。(3) 填 `serde_json::from_str(text)?`。填完的程序是这样，还是分两段：

```rust
// Rust —— 参考答案：结构体
use serde::Deserialize;

#[derive(Deserialize)]
struct Product {
    id: u32,
    name: String,
    price: f64,
    note: Option<String>,          // 数据里没有 note：读进来是 None
}
```

```rust,ignore
// Rust —— 参考答案：main
fn main() -> Result<(), serde_json::Error> {
    let text = r#"{"id": 7, "name": "notebook", "price": 3.5, "note": "solid cover"}"#;
    let p: Product = serde_json::from_str(text)?;
    println!("{} {} {}", p.id, p.name, p.price);          // 7 notebook 3.5
    println!("{}", p.note.unwrap_or(String::from("-")));  // solid cover
    Ok(())
}
```

第 6 步：打印 `8 pencil 0.5` 和 `-`。没有 `note`，读进来是 `None`。`unwrap_or` 就把它换成 `"-"`。程序不会出错。

**关键要点**：数据里可以没有的字段，类型写成 `Option<…>`。读进来是 `None`。打印之前，用 `unwrap_or` 给一个备用的值。

</details>
</details>

<details>
<summary><strong>🏋️ 练习二：驼峰写法的键，读进来再写回去</strong>（点击展开）</summary>

**挑战**：网上的数据多半把键写成驼峰命名（camelCase）。第一个词小写，后面每个词的首字母大写，比如 `productName`。Rust 的字段名要用蛇形命名（snake_case），单词之间用下划线隔开，比如 `product_name`。这一题把它们对上。先读进来，再写回 JSON：

```json
{"productId": 3, "productName": "eraser", "discount": null}
```

`productId` 是编号，`productName` 是名字，`discount` 是折扣，`null` 表示这次没有折扣。写回去的时候，没有的项不要写。

1. 还是在 `products` 项目里做。编辑器不用动。看终端的提示符，最后是 `products` 就对了。不是的话，先输入 `cd products`。
2. 把 `src/main.rs` 整个换成下面两段接起来的样子，中间空一行。把四处空位换成真正的代码，空位的编号从上到下是 (1) 到 (4)。中文注释可以不打。

```rust,ignore
// Rust —— 第一段：结构体。三处空位要你填
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(/* (1) */)]                 // JSON 里的键是驼峰命名，字段名是蛇形命名
struct Product {
    product_id: u32,
    product_name: String,
    #[serde(skip_serializing_if = /* (2) */)]   // 值是 None 就不写这个键
    discount: /* (3) */,            // 可以没有，也可以是 null
}
```

```rust,ignore
// Rust —— 第二段：main。一处空位要你填
fn main() -> Result<(), serde_json::Error> {
    let text = r#"{"productId": 3, "productName": "eraser", "discount": null}"#;
    let product: Product = serde_json::from_str(text)?;
    println!("{}", product.product_name);        // eraser
    println!(/* (4) */);                         // 写回 JSON，每层缩进两个空格
    Ok(())
}
```

3. 提示，分四处，编号和空位一样是从上到下：
   - **(1)** 给代码。写 `rename_all = "camelCase"`，引号也要。前面 `User` 头上有一行一模一样的，照着抄。
   - **(2)** 给代码。写 `"Option::is_none"`，引号也要。前面 `User` 的 `email` 上面有一行，照着抄。
   - **(3)** 想一想再写。`discount` 可以没有，也可以是 `null`。想想前面 `User` 的 `email` 那一栏，类型是怎么写的。这里装的不是文字，是数字。尖括号里换成 `u32`。
   - **(4)** 给代码。写 `serde_json::to_string_pretty(&product)?`。前面 `to_string_pretty(&user)` 那一行是一样的写法。
4. 运行 `cargo run`，应该打印五行。第一行是 `eraser`。后四行是写回去的 JSON，没有 `discount` 这一项：

```text
eraser
{
  "productId": 3,
  "productName": "eraser"
}
```

5. 做错了会看到什么。(1) 填错了有两种样子。一种是把 `/* (1) */` 删掉，留下一个空的 `#[serde()]`。另一种是把 `#[serde(…)]` 这一行整个删掉。两种都一样，程序停下。屏幕上多出一行以 `Error:` 开头的字，里面有 `missing field` 和 `product_id` 两个词。读的时候，serde 按字段名去找 `product_id` 这个键，数据里的键却叫 `productId`。把 (1) 填对，再运行。
6. 再想一想，分两次。第一次，把数据里的 `"discount": null` 改成 `"discount": 15`。运行 `cargo run`，后四行有什么变化？第二次，把 `15` 改回 `null`，再把第 1 段里 (2) 那一行整个删掉。运行 `cargo run`，这次多出来的是哪一项？两次看完都改回来。

<details>
<summary>🔑 参考答案</summary>

(1) 填 `rename_all = "camelCase"`。(2) 填 `"Option::is_none"`。(3) 填 `Option<u32>`。(4) 填 `serde_json::to_string_pretty(&product)?`。填完的程序是这样，还是分两段：

```rust
// Rust —— 参考答案：结构体
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Product {
    product_id: u32,
    product_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    discount: Option<u32>,
}
```

```rust,ignore
// Rust —— 参考答案：main
fn main() -> Result<(), serde_json::Error> {
    let text = r#"{"productId": 3, "productName": "eraser", "discount": null}"#;
    let product: Product = serde_json::from_str(text)?;
    println!("{}", product.product_name);
    println!("{}", serde_json::to_string_pretty(&product)?);
    Ok(())
}
```

第 6 步：第一次，后四行的花括号里多了一行 `"discount": 15`。有折扣就照实写。第二次，(2) 那一行删掉以后，`None` 不再跳过，写回去时就多了 `"discount": null`。所以 (2) 那一行管的是写回去这一步。

**关键要点**：键是驼峰命名、字段名是蛇形命名时，在结构体头上写一行 `#[serde(rename_all = "camelCase")]`。读和写两个方向都靠它对名字。`skip_serializing_if` 管写回去这一步，值是 `None` 的项不写。

</details>
</details>

两道题都做完，这一章就到这里了。

***
