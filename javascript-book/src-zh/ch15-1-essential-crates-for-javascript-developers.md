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

> 📌 **另请参阅：** [第 15 章 — 迁移模式和案例研究](ch15-migration-patterns-and-case-studies.md) 把 JavaScript 的各种写法改写成 Rust，其中就有一条 Express 路由；[第 16.2 章 — Rust 工具生态](ch16-2-rust-tooling-ecosystem.md) 对比了 JavaScript 和 Rust 两边的工具。这几个 crate 的文档在 https://serde.rs、https://docs.rs/reqwest 和 https://docs.rs/axum。

***
