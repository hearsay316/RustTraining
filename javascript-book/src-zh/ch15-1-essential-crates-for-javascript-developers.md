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
> - **TypeScript**：给 JavaScript 加上类型标注的一种写法：可以在代码里写明每个值的类型，让编译器替你检查。下面代码里的 `interface` 和 `as` 都是 TypeScript 的写法。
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

上面命令里的 `--features` 后面列的，就是加这个 crate 时顺手打开的特性，比如 `serde` 的 `derive`。五个 crate 是一次加齐的，而前面的例子用不到全部五个，所以新一点的 cargo（我用的 1.100 就是）在构建时会警告 `unused dependency`（声明了却还没用到的依赖）。这些警告不影响运行，等后面的例子用上了那个 crate 就没有了，不要照它说的去删。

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

### 缺了的字段，补一个默认值

> **📖 名词解释**（这一节的词）
> - **`null` 和 `undefined`**：JavaScript 里表示“这里没有值”的两种写法。`null` 是数据里明写着“没有”；`undefined` 是压根没提，比如对象里没有这个属性。
> - **`NaN`**：Not a Number，“不是一个数字”。在 JavaScript 里拿 `undefined` 去做加法，得到的就是它；程序不报错，会带着它继续往下算。
> - **空值合并运算符（`??`）**：读作“左边是 `null` 或 `undefined`，就用右边的”。

上一个例子里，`email` 可以没有，`tags` 缺了就当空列表。真实的数据更乱：有的字段这一回有、下一回没有，有的干脆写着 `null`。JavaScript 没有一个统一的地方写“缺了怎么办”，只能在每次读的时候自己补。

```js
// JavaScript —— 缺的字段只能一处一处地自己补
const book = JSON.parse('{"title": "Learn Rust", "pages": null}');
const pages = book.pages ?? 100;        // ?? 读作“左边是 null 或 undefined，就用右边的”
console.log(pages + 100);               // 200

const other = JSON.parse('{"title": "Rust in Action"}');
console.log(other.pages ?? 100);        // 100 —— 换一个对象，又得再补一次

const forgot = JSON.parse('{"title": "The Rust Book"}');
console.log(forgot.pages + 100);        // NaN —— 这次忘了补：算出来的就不是数字了
```

上面这段 JavaScript 代码做的事：三个对象都没有能用的 `pages`，只是缺法不同。第一个的 `pages` 明写着 `null`，`book.pages ?? 100` 把它补成 100，所以加 100 以后打印 200。第二个对象根本没有 `pages` 这个属性，于是又写了一遍 `?? 100`。第三个对象同样没有 `pages`，可这次忘了补：`undefined` 加 100 得到 `NaN`，没有任何人提醒，错误就这样溜进了后面的计算。

```rust
// Rust —— 默认值写在结构体上：写一次，以后每次读都生效
use serde::{Deserialize, Serialize};

fn default_pages() -> u32 {               // 没写 pages 这个键时，serde 会调用它
    100
}

#[derive(Serialize, Deserialize)]
struct Book {
    title: String,
    #[serde(rename = "type")]             // JSON 里的键叫 type；type 是 Rust 的关键字，不能当字段名
    kind: String,
    #[serde(default = "default_pages")]   // 键缺失：调用 default_pages()，用它的返回值
    pages: u32,
    #[serde(default)]                     // 键缺失：用 Vec 的默认值，也就是空列表
    tags: Vec<String>,
}

fn main() -> Result<(), serde_json::Error> {
    let text = r#"{"title": "Rust in Action", "type": "book"}"#;   // 没有 pages，也没有 tags
    let book: Book = serde_json::from_str(text)?;
    println!("{} {} {}", book.pages, book.tags.len(), book.kind);   // 100 0 book
    println!("{}", serde_json::to_string(&book)?);   // {"title":"Rust in Action","type":"book","pages":100,"tags":[]}

    // 键在、值是 null：这不算“缺失”，默认值管不着
    let nulled = r#"{"title": "Learn Rust", "type": "book", "pages": null}"#;
    if let Err(error) = serde_json::from_str::<Book>(nulled) {
        println!("{error}");   // invalid type: null, expected u32 at line 1 column 53
    }
    Ok(())
}
```

Rust 这段代码的不同：“缺了怎么办”写在结构体上，只写一次。以后不管是谁读这个结构体，都按同样的规则补。还是用表格来打比方：默认值就是印表格时在栏目旁边预先印好的一行小字，“没填就按 100 算”，不用每个填表的人自己记。

- **用类型自带的默认值。** `#[serde(default)]` 的意思是“键缺失时，用这个字段类型的默认值”：`Vec` 是空列表，`String` 是空字符串，数字是 0。
- **用你指定的默认值。** 想要 100 而不是 0，就自己写一个函数，再用 `#[serde(default = "default_pages")]` 把函数名告诉 serde。函数名要加引号。
- **`null` 不算缺失。** `default` 只在“键缺失”时生效。`"pages": null` 的键是在的，所以最后几行照样读不进来，报的是类型错误。想让“缺了”和“写成 `null`”都算数，就把类型改成 `Option<u32>`：两种情况都读成 `None`，再用 `unwrap_or(100)` 补上。

还有一处要留意：JSON 里的键叫 `type`，而 `type` 是 Rust 的关键字（第 2.1 章），不能当字段名。所以字段叫 `kind`，再用一行 `#[serde(rename = "type")]` 说明“这个字段在 JSON 里叫 `type`”。键名里有连字符（比如 `"isbn-13"`），或者正好是关键字（`type`、`use`、`ref`），都用这个办法。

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

Rust 这段代码的不同：`#[serde(tag = "kind")]` 让写出去的 JSON 带上 `"kind"` 这一项，值就是变体的名字，其他字段和它并排放着——正好是 TypeScript 那个联合类型的形状。枚举上的 `rename_all = "camelCase"` 把变体的名字改成驼峰写法，所以 `Circle` 写出去是 `circle`。读入这一步是 JavaScript 做不到的：`{"kind": "triangle", …}` 对不上任何一个变体，`from_str` 就返回一个 `Err`，而 `as Shape` 断言会把它放行（第 14 章讲过：类型断言只是让编译器相信你，它就不检查了）。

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

先提醒一句：上面这两个代码块（JavaScript 的和 Rust 的）都自带 `main`，一运行就会真的联网，向网址里那个测试网站要数据，所以要先让电脑连着网。没联网时，它们不会打印注释里的内容：Rust 这个程序的 `main` 会拿到一个 `Err`，打印一行 `Error: …` 然后结束（第 9 章讲过，返回 `Err` 的 `main` 就是这样收场的）；JavaScript 那段则会报一个 `fetch failed` 的错。

两个代码块注释里的输出都只是示例：那个网站今天回什么，就打印什么。和 `fetch` 一样，404 不算失败：`reqwest::get` 把响应交给你，状态码要你自己去看 `status()`；或者写上 `error_for_status()?`，它是 `if (!response.ok) throw …` 的一行版本。差别在正文：`response.json()` 给你的就是文字里写的东西；而 `response.json().await?` 一旦标明要的是 `User`，做的就是前面 `from_str` 做的事——正文不是 JSON，或者和结构体对不上，就是一个 `Err`。

每一种失败，报出来的都是同一种错误 `reqwest::Error`；`main` 的返回类型写成 `Box<dyn Error>`（一个“什么错误都装得下”的盒子），`?` 就能用在所有这些错误上（第 9 章讲过）。要做的不只是发一个简单的 `GET` 请求时，就留着一个 `reqwest::Client` 反复用：`client.get(url).query(&[("page", "2")]).send().await?` 会在网址后面加上查询字符串（变成 `?page=2`），`.header("authorization", token)` 加一个请求头（随请求一起发出去的一条附加信息），`client.post(url).json(&new_user).send().await?` 把一个带有 `Serialize` 的结构体当作 JSON 正文发出去。

### 带查询参数和请求头的请求

> **📖 名词解释**（这一节的词）
> - **查询字符串**：网址里问号后面的那一部分，比如 `?userId=1&_limit=3`。里面的每一项（比如 `userId=1`）叫一个**查询参数**，写成“名字=值”，好几个用 `&` 连起来，用来告诉服务器“我要哪一部分数据”。
> - **`URLSearchParams`**：JavaScript 里专门用来拼查询字符串的工具。给它一个对象，它替你拼出 `userId=1&_limit=3` 这样的文字。

上面那一段里的 `.query()` 和 `.header()`，展开写出来是这样的。在 JavaScript 那边，这两件事 `fetch` 都不替你做：查询字符串要自己用 `URLSearchParams` 拼好，接在网址后面；请求头要放进一个对象。reqwest 把它们做成了两个方法。这个例子也要联网。和前面自带 `main` 的例子不同，书上没有把 `main` 和函数放进同一个代码框：下面只写了函数 `print_posts`，调用它的 `main` 放在后面的纯文本框里（样子和代码框一样，只是文字全是同一种颜色），两个框都要抄。这个测试网站一共有 100 篇帖子，我们只要 1 号用户的前 3 篇：

```rust
// Rust —— reqwest：查询参数和请求头都是一行方法调用；.json() 照着结构体检查每一项
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]       // JSON 里的 userId 对应字段 user_id
struct Post {
    user_id: u32,
    id: u32,
    title: String,
}

async fn print_posts() -> Result<(), Box<dyn std::error::Error>> {
    let client = reqwest::Client::new();              // 建一个客户端，留着反复用
    let response = client
        .get("https://jsonplaceholder.typicode.com/posts")
        .query(&[("userId", "1"), ("_limit", "3")])   // 网址后面拼上 ?userId=1&_limit=3
        .header("accept", "application/json")         // 加一个请求头
        .send()                                       // 到这一步才真正发出去
        .await?
        .error_for_status()?;
    let posts: Vec<Post> = response.json().await?;    // 正文是一个数组：每一项都按 Post 检查
    for post in &posts {
        println!("{} {} {}", post.user_id, post.id, post.title);
    }
    Ok(())
}
```

这个函数会打印出下面三行（示例；这个测试网站的数据是固定的，所以每次都一样）：

```text
1 1 sunt aut facere repellat provident occaecati excepturi optio reprehenderit
1 2 qui est esse
1 3 ea molestias quasi exercitationem repellat qui ipsa sit aut
```

这段代码里要留意三处：

- **先填单子，最后才发出去。** `client.get(网址)` 只是开始填一张请求单，这时什么都没有发。后面的 `.query(…)`、`.header(…)` 都是在改这张单子，每改一次都把单子交给下一个方法；到了 `.send()` 才真正发出去，所以 `?` 写在它后面。
- **查询字符串不用自己拼。** `.query(&[("userId", "1"), ("_limit", "3")])` 收的是一串“名字，值”的配对，reqwest 替你拼成查询字符串，相当于 `URLSearchParams`。`&[…]` 是把这一串配对借给 `query` 去读（第 7 章）。
- **正文是数组时，类型写成 `Vec<Post>`。** 标明要的是 `Vec<Post>`，就是把数组里的每一项都对一遍 `Post`，任何一项对不上，得到的都是 `Err`。这个网站的每篇帖子还有 `body` 等好几个字段，`Post` 里没写的键一律跳过。

许多真正的接口还要你带上“通行证”：`.bearer_auth(token)` 会在请求里加上 `authorization` 请求头，值是 `Bearer` 加上你的令牌（token，一串证明“我是谁”的文字）。

想亲手运行 `print_posts`：把上面那个代码框整个抄进 `src/main.rs`，在它后面接上下面这个 `main`，再运行 `cargo run`。只抄了函数、没抄 `main` 的话，`cargo run` 会报错 `E0601`，说的是找不到 `main` 函数（`main` function not found in crate）。

```text
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    print_posts().await?;
    Ok(())
}
```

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

用 `cargo run` 启动这个程序，在浏览器里打开 http://127.0.0.1:3000/users/7，你会看到 `{"id":7,"name":"Ada"}`。这是最小的、但有用的服务器。共享状态（几个请求都要用到的一份数据）、读取 JSON 正文、错误响应和测试，[第 17 章 — 综合大项目：做一个短链接服务](ch17-capstone-project.md) 会一步一步搭出来；中间件（由 `tower` 这个 crate 提供的“层”）是第 15 章的主题。服务器会一直运行，不会自己结束；要在同一个终端窗口里接着运行别的程序，先按 Ctrl+C（同时按 Ctrl 键和 C 键）把它停掉。

### 读查询参数，用结构体回答

上一个路由用的是路径里的 `{id}`。另一种常见的写法是带查询字符串的网址，比如搜索框提交上来的 `/search?q=rust&page=2`。Express 从 `req.query` 里读它：

```js
// JavaScript —— Express 读查询参数：req.query 里拿到的全是字符串，对不对要自己检查
import express from "express";

const app = express();
app.get("/search", (req, res) => {
  const keyword = req.query.q ?? "";            // ?q=rust → req.query.q 是 "rust"
  const page = Number(req.query.page ?? 1);     // 没带 page：用 1；带了：把 "2" 变成 2
  res.json({
    keyword,
    page,
    results: page === 1 ? ["rust-lang.org", "docs.rs"] : [],
  });
});
app.listen(3000, () => console.log("Listening on http://localhost:3000"));
```

上面这段 JavaScript 代码做的事：有人访问 `/search` 时，`req.query` 是一个对象，装着网址里的各个查询参数。访问 `/search?q=rust&page=2`，`req.query.q` 就是 `"rust"`，`req.query.page` 就是 `"2"`，拿到的全是字符串。所以没带 `page` 的先用 `??` 补成 1，带了再用 `Number(…)` 变成数字。`res.json({ keyword, page, results: … })` 把一个对象当作 JSON 回给对方（`keyword,` 是 `keyword: keyword` 的省略写法）；`results` 那一行是“条件 ? 甲 : 乙”，条件成立取甲，否则取乙。

```rust
// Rust —— axum：查询参数也按结构体读进来，回给对方的也是一个结构体
use axum::{extract::Query, routing::get, Json, Router};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]                  // ?q=rust&page=2 → SearchParams { q: "rust", page: Some(2) }
struct SearchParams {
    q: String,                          // 必须带：不带就是 400
    page: Option<u32>,                  // 可以不带：不带就是 None；带了就已经是数字
}

#[derive(Serialize)]                    // 回给对方的那一页：字段名就是 JSON 里的键名
struct SearchPage {
    keyword: String,
    page: u32,
    results: Vec<&'static str>,         // 一列写死在程序里的文字
}

async fn search(Query(params): Query<SearchParams>) -> Json<SearchPage> {
    let page = params.page.unwrap_or(1);                 // 像 Number(req.query.page ?? 1)
    let results = if page == 1 { vec!["rust-lang.org", "docs.rs"] } else { vec![] };
    Json(SearchPage { keyword: params.q, page, results })
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/search", get(search));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3001").await.unwrap();
    println!("Listening on http://127.0.0.1:3001");   // Listening on http://127.0.0.1:3001（程序打印的提示行）
    axum::serve(listener, app).await.unwrap();        // 守在 3001 号端口，直到你按 Ctrl+C 把它停掉
}
```

这个服务器守的是 3001 号端口，不是上一个例子的 3000。同一个端口不能让两个程序同时用：上一个服务器要是还没停掉，3000 号端口就一直被它占着，再来一个也要用 3000 的程序，一启动就会出错停下（提示里带着 `AddrInUse`，意思是“这个地址已经在用了”）。换一个端口，两个服务器就可以各管各的。它同样会一直运行，看完以后也要按 Ctrl+C 停掉。

用 `cargo run` 运行它，再在浏览器里访问下面几个网址：地址是 `http://127.0.0.1:3001` 接上左边那一栏的路径。得到的响应是这样的（状态码浏览器不显示，这里补在中间一栏）：

```text
/search?q=rust            200   {"keyword":"rust","page":1,"results":["rust-lang.org","docs.rs"]}
/search?q=rust&page=2     200   {"keyword":"rust","page":2,"results":[]}
/search                   400   Failed to deserialize query string: missing field `q`
/search?q=rust&page=two   400   Failed to deserialize query string: page: invalid digit found in string
```

Rust 这段代码的不同，在于“检查”换了人来做：

- **查询参数按结构体读。** `Query(params): Query<SearchParams>` 和上一个例子的 `Path(id): Path<u32>` 是同一种写法：处理函数的参数负责从请求里取出一样东西（第 15 章把这样的参数叫提取器）。`Query<SearchParams>` 把问号后面的查询字符串交给 serde，照 `SearchParams` 读，`q=rust&page=2` 就变成了 `SearchParams { q: "rust", page: Some(2) }`。
- **不合格的请求，axum 自己挡回去。** 没带 `q`，是缺了必填的字段；`page=two`，是 `u32` 装不下的文字。这两种情况处理函数根本不会运行，axum 直接回 400，并附上原因。Express 那边这两个网址照样回 200：前一个的 `keyword` 是空字符串，后一个的 `Number("two")` 是 `NaN`，`res.json` 把它写成了 `null`（这段 Express 代码我在 4.22 和 5.3 两个版本上各运行过一次，结果相同）。
- **回给对方的也是结构体。** 上一个例子用 `json!` 宏手拼了一个 `Value`；这里定义了 `SearchPage`，加上 `#[derive(Serialize)]`，用 `Json(…)` 一包就是响应。字段是什么类型，写出去的 JSON 就是什么样子。`results` 的类型 `Vec<&'static str>` 读作“一列文字，这些文字写死在程序里、整个运行期间都在”。

### 常见错误

这一章的报错来自两个地方：serde 在程序运行时给的（数据对不上），和编译器在编译时给的（类型对不上）。

**错误一：JSON 和结构体对不上。**

这是这一章最容易碰到的错。检查发生在程序运行的时候，所以它不是编译错误，而是 `from_str` 返回一个 `Err`。下面把两种常见的对不上各试一次：

```rust
// Rust —— 同一个结构体，两段对不上的 JSON：看报错里的 line 和 column
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct User {
    id: u32,
    full_name: String,
    is_active: bool,
}

fn main() {
    let inputs = [
        r#"{
  "id": 7,
  "fullname": "Ada Lovelace",
  "isActive": true
}"#,                                   // 第 1 段：键名拼错了，是 fullName，不是 fullname
        r#"{
  "id": "seven",
  "fullName": "Ada Lovelace",
  "isActive": true
}"#,                                   // 第 2 段：id 应该是数字，却写成了字符串
    ];
    for text in inputs {
        if let Err(error) = serde_json::from_str::<User>(text) {
            println!("{error}");
        }
    }
}
```

```text
missing field `fullName` at line 5 column 1
invalid type: string "seven", expected u32 at line 2 column 15
```

不用整句读，只看三样：

1. **开头的几个词**说是哪种错。`missing field` 是缺了一个必填的字段；`invalid type` 是值的类型不对；`unknown variant` 是枚举里没有这个值（前面见过）。
2. **中间的名字**说是谁：`fullName`、`"seven"`、`u32`。
3. **结尾的 `at line 几 column 几`** 说 serde 停在哪里。行和列都从 1 开始数。类型不对时，它停在出问题的那个值的最后一个字符上：第 2 段的第 2 行是 `  "id": "seven",`，`"seven"` 的后引号正好是第 15 列。缺字段时，它停在这个对象最后的右花括号上：第 1 段的 `}` 在第 5 行第 1 列——要把整个对象读完，才能确定少了一项。

错在数据就改数据，错在结构体就改结构体。这里错的是数据，把键名和类型改对：

```json
{
  "id": 7,
  "fullName": "Ada Lovelace",
  "isActive": true
}
```

改对以后，把这段文字交给上面程序里的 `from_str::<User>`，读进来的就是一个 `id` 为 7、`full_name` 为 `Ada Lovelace`、`is_active` 为 `true` 的 `User`。

**错误二：忘了写 `#[derive(…)]`。**

```rust,ignore
// Rust —— ❌ 结构体头上少了 #[derive(Deserialize)]
use serde::Deserialize;

struct User {
    id: u32,
    full_name: String,
}

fn main() -> Result<(), serde_json::Error> {
    let user: User = serde_json::from_str(r#"{"id": 7, "full_name": "Ada"}"#)?;
    println!("{}", user.full_name);
    Ok(())
}
```

```text
error[E0277]: the trait bound `User: serde::Deserialize<'de>` is not satisfied
    --> src/main.rs:10:22
     |
  10 |     let user: User = serde_json::from_str(r#"{"id": 7, "full_name": "Ada"}"#)?;
     |                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
     |
help: the trait `Deserialize<'_>` is not implemented for `User`
    --> src/main.rs:4:1
     |
   4 | struct User {
     | ^^^^^^^^^^^
     = note: for local types consider adding `#[derive(serde::Deserialize)]` to your `User` type
     = note: for types from other crates check whether the crate offers a `serde` feature flag
     …（后面还列着一长串别的类型，并且指出这个要求来自 from_str，这里省略）
```

只看箭头。最上面那个箭头指着出问题的第 10 行，错误码 `E0277` 的意思是“这个类型没有这里要求的能力”。`help:` 下面的箭头直接指到了 `struct User`，它下面第一行就在告诉你怎么改：可以考虑给 `User` 类型加上 `#[derive(serde::Deserialize)]`。改好以后：

```rust
// Rust —— ✅ 补上 use 和 derive：编译器替 User 写好“拆包”的代码
use serde::Deserialize;

#[derive(Deserialize)]
struct User {
    id: u32,
    full_name: String,
}

fn main() -> Result<(), serde_json::Error> {
    let user: User = serde_json::from_str(r#"{"id": 7, "full_name": "Ada"}"#)?;
    println!("{}", user.full_name);      // Ada
    Ok(())
}
```

要是你只忘了 `Serialize`，报错的样子相同，只是第一行换成说 `User` 没有 `Serialize` 这张能力清单，箭头指着 `to_string` 那一行。还有一个相近的错：忘了在 `from_str` 后面写 `?`。编译器报 `E0308`，说的是“要的是 `User`，给的是 `Result<_, Error>`”：盒子还没有打开，里面装的才是 `User`。

### 深入一点：一份能力清单，三个 crate 通用

回头看这一章，三个 crate 做的其实是同一件事：`serde_json::from_str`、reqwest 的 `.json()`、axum 的 `Query<SearchParams>` 和 `Json<SearchPage>`，都是“你给我一个类型，我照着它检查数据”。上面那条 400 的原因，说的是缺了 `q` 这个字段，用的词和读 JSON 时的报错一模一样（都是 missing field）。为什么会这样？

> **💡 生活比喻**
> 一家小工厂要往外发货。它不管货是走海运、空运还是快递，只按一张全国统一的清单打包、贴标签。三家运输公司拿到包裹，只认这张标签，谁家的包裹都一样处理。哪件货没按清单打包，不管交给哪一家，都会在收货口被退回来。
>
> 对应到程序里：工厂是你写的结构体；统一的清单是 `Serialize` 和 `Deserialize` 这两张能力清单（trait，第 10 章）；“按清单打包”是 `#[derive(Serialize, Deserialize)]` 让编译器替你写好的那段代码（第 12.1 章讲过派生宏）；三家运输公司是 `serde_json`、`reqwest` 和 `axum`；“在收货口被退回来”，就是读不进来时得到的 `Err`，或者漏写 `#[derive(…)]` 时的编译错误。

reqwest 和 axum 自己并不会读 JSON。它们只负责把数据搬过来，检查的活都交给 serde：reqwest 说“这是响应正文，请照 `Post` 拆包”；axum 说“这是查询字符串，请照 `SearchParams` 拆包”，又说“把 `SearchPage` 打包成 JSON，我要发回去”。你在结构体上写的那一行 `#[derive(…)]`，等于告诉 serde“这个类型会打包、会拆包”，所以三个 crate 全都认得它。查询字符串的写法（`q=rust&page=2`）和 JSON 完全不一样，可 `SearchParams` 上用的还是同一行 `#[derive(Deserialize)]`。

这个办法有一个前提：你得事先知道数据的形状。要是不知道，比如一个接口回的消息有十几种、以后还可能再加新的，每一种的字段都不同，就很难事先把结构体写全。JavaScript 没有这个烦恼，因为 `JSON.parse` 给回的对象不需要先认识：

```js
// JavaScript —— JSON.parse 给回的对象，本来就是“想看哪个键就看哪个键”
const text = '{"name": "Ada", "age": 36, "tags": ["math", "computing"]}';
const data = JSON.parse(text);
console.log(data.name, data.age);            // Ada 36
console.log(data.tags[0]);                   // math
console.log(data.hobby);                     // undefined —— 没有这个键
console.log(typeof data.name === "number");  // false —— 想知道一个值是什么类型，只能自己问
```

上面这段 JavaScript 代码做的事：`JSON.parse` 把文字变成一个普通的对象 `data`，没有谁规定它该有哪些属性。想看什么就直接写 `data.name`、`data.age`；数组照样用下标取，`data.tags[0]` 是第一个标签。对象里没有 `hobby`，于是打印 `undefined`，不会出错。最后一行的 `typeof` 是在问“这个值是什么类型”：`data.name` 是字符串，不是数字，所以打印 `false`。

```rust
// Rust —— 形状不确定时用 Value：什么 JSON 都装得下，只是你得一格一格地问
use serde_json::Value;

fn main() -> Result<(), serde_json::Error> {
    let text = r#"{"name": "Ada", "age": 36, "tags": ["math", "computing"]}"#;
    let data: Value = serde_json::from_str(text)?;

    println!("{}", data["name"]);                       // "Ada" —— 照 JSON 的写法打印，所以带着引号
    println!("{}", data["name"].as_str().unwrap());     // Ada —— 问：你其实是字符串吗？是，就交出来
    println!("{:?}", data["age"].as_u64());             // Some(36) —— 是非负整数：交出来
    println!("{:?}", data["name"].as_u64());            // None —— 它是字符串，不是整数
    println!("{}", data["hobby"]);                      // null —— 没有这个键：得到 null，不会崩溃
    println!("{}", data["tags"][0]);                    // "math" —— 数组照样用下标取
    Ok(())
}
```

`serde_json::Value` 是 serde_json 自带的一个类型，可以想成“用 Rust 写出来的一个 JSON 值”：它可以是对象、数组、字符串、数字、`true` / `false` 或者 `null`。读它的时候没有规格可对照，所以什么 JSON 都读得进来。代价是它什么也不保证：键写错了（比如 `data["hoby"]`）不会报错，只会得到 `null`；每个值都得先用 `as_str()`、`as_u64()` 这样的问题问清楚类型，问回来的都是 `Option`，还得自己处理。这其实就是 JavaScript 对象的处境。另外，`Value` 里对象的键默认是排好序的（差不多是字母顺序，大写字母排在小写字母前面），所以把一段 JSON 读进 `Value` 再写出去，键的顺序可能和原来不一样。

所以规矩是：只要事先知道形状，就用结构体，让 serde 替你检查；形状确实拿不准，才用 `Value`。两者也能搭配：形状固定的部分写成结构体，只有会变的那一小项，用 `Value` 来接。

> 📌 **另请参阅：** [第 15 章 — 迁移模式和案例研究](ch15-migration-patterns-and-case-studies.md) 把 JavaScript 的各种写法改写成 Rust，其中就有一条 Express 路由；[第 16.2 章 — Rust 工具生态](ch16-2-rust-tooling-ecosystem.md) 对比了 JavaScript 和 Rust 两边的工具。这几个 crate 的文档在 https://serde.rs、https://docs.rs/reqwest 和 https://docs.rs/axum。

---

## 练习

<details>
<summary><strong>🏋️ 练习：读一份带可选字段的 JSON</strong>（点击展开）</summary>

**挑战**：图书接口回给你两段数据：

```json
{"title": "Learn Rust", "subtitle": null, "pageCount": 320}
```

```json
{"title": "Rust in Action", "translator": "Ming Li"}
```

请写出和它们对应的结构体 `Book`，把两段都读进来，再把第二本写回 JSON。

1. 结构体带上 `#[derive(Serialize, Deserialize)]`，有四个字段：`title`（`String`）、`subtitle`、`pages`（`u32`）、`translator`。其中 `subtitle` 和 `translator` 是“可以没有，也可以是 `null`”的字段。
2. JSON 里的键是 `pageCount`，字段名是 `pages`：想办法让它们对上。
3. `pages` 缺了就当 100（自己写一个默认值函数）。
4. 把两段 JSON 都读成 `Book`，打印每本书的 `title` 和 `pages`。
5. 把第二本书用 `to_string_pretty` 写出去，值为 `None` 的字段不要写出去。

<details>
<summary>🔑 参考答案</summary>

```rust
use serde::{Deserialize, Serialize};

fn default_pages() -> u32 {
    100
}

#[derive(Serialize, Deserialize)]
struct Book {
    title: String,
    #[serde(skip_serializing_if = "Option::is_none")]   // 值是 None：写出去时跳过这个字段
    subtitle: Option<String>,
    #[serde(rename = "pageCount")]                      // JSON 里的键叫 pageCount
    #[serde(default = "default_pages")]                 // 键缺失时用 100
    pages: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    translator: Option<String>,
}

fn main() -> Result<(), serde_json::Error> {
    let first: Book = serde_json::from_str(r#"{"title": "Learn Rust", "subtitle": null, "pageCount": 320}"#)?;
    let second: Book = serde_json::from_str(r#"{"title": "Rust in Action", "translator": "Ming Li"}"#)?;
    println!("{} {}", first.title, first.pages);       // Learn Rust 320
    println!("{} {}", second.title, second.pages);     // Rust in Action 100
    println!("{}", serde_json::to_string_pretty(&second)?);   // 写出 title、pageCount（值是补上的 100）、translator 三项；subtitle 是 None，不出现
    Ok(())
}
```

**关键要点**：`Option<T>` 同时接住“键缺失”和“值为 `null`”；`default` 只管“键缺失”，想要别的默认值就写一个函数交给它；`rename` 在读和写两个方向上都生效，所以写出去的键还是 `pageCount`。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：给接口的返回值写出对应的结构体</strong>（点击展开）</summary>

**挑战**：测试接口 `/users/1` 回给我们的数据如下（内容取自真实的返回值，排版压紧了，`company` 只留了一项）。请为它写出结构体，读进来，再打印一句话。

```json
{
  "id": 1, "name": "Leanne Graham", "username": "Bret", "email": "Sincere@april.biz",
  "phone": "1-770-736-8031 x56442", "website": "hildegard.org",
  "address": {
    "street": "Kulas Light", "suite": "Apt. 556", "city": "Gwenborough",
    "geo": { "lat": "-37.3159", "lng": "81.1496" }
  },
  "company": { "name": "Romaguera-Crona" }
}
```

1. 写两个结构体。`User` 有 `id`（`u32`）、`name`（`String`）、`address`、`phone`、`website`；`address` 的类型是另一个结构体 `Address`，它只有 `street` 和 `city` 两项。`phone` 和 `website` 可以没有，也可以是 `null`。
2. 数据里还有很多没写进结构体的键，比如 `username`、`email`、`address` 里的 `geo`、整个 `company`。读的时候它们应该被直接跳过，不报错。
3. 用 `serde_json::from_str` 把上面的 JSON 读成 `User`，打印一行 `Leanne Graham lives in Gwenborough`。
4. 再读一段你自己写的 JSON：有 `id`、`name`、`address`，没有 `phone` 和 `website`。确认这两项读进来是 `None`。

<details>
<summary>🔑 参考答案</summary>

```rust
use serde::Deserialize;

#[derive(Deserialize)]
struct Address {
    street: String,
    city: String,
}

#[derive(Deserialize)]
struct User {
    id: u32,
    name: String,
    address: Address,               // 对象里套着对象：用另一个结构体来接
    phone: Option<String>,
    website: Option<String>,
}

fn main() -> Result<(), serde_json::Error> {
    let text = r#"{
  "id": 1, "name": "Leanne Graham", "username": "Bret", "email": "Sincere@april.biz",
  "phone": "1-770-736-8031 x56442", "website": "hildegard.org",
  "address": {
    "street": "Kulas Light", "suite": "Apt. 556", "city": "Gwenborough",
    "geo": { "lat": "-37.3159", "lng": "81.1496" }
  },
  "company": { "name": "Romaguera-Crona" }
}"#;
    let user: User = serde_json::from_str(text)?;
    println!("{} lives in {}", user.name, user.address.city);   // Leanne Graham lives in Gwenborough

    let brief: User = serde_json::from_str(
        r#"{"id": 2, "name": "Ervin Howell", "address": {"street": "Victor Plains", "city": "Wisokyburgh"}}"#,
    )?;
    println!("{:?} {:?}", brief.phone, brief.website);           // None None
    Ok(())
}
```

**关键要点**：结构体里可以再套结构体，对应 JSON 里对象套对象；没写进结构体的键会被跳过，所以接口多回几项数据也不会出错；拿不准有没有的字段，用 `Option<T>`。

</details>
</details>

***
