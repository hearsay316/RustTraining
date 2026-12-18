# 11. 序列化、零拷贝与二进制数据 🟡

> **你将学到：**
> - `serde` 的基础：派生宏（derive macros）、属性，以及枚举有哪几种表示方式
> - 零拷贝反序列化：一种面向“读操作特别多、又要求高性能”的工作的拆包办法
> - `serde` 的格式生态（围绕它、能配合它用的一大批格式：JSON、TOML、bincode、MessagePack）
> - 用 `repr(C)`、zerocopy 和 `bytes::Bytes` 处理二进制数据

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **序列化（serialize）/ 反序列化（deserialize）**：把东西打包成文字或字节，方便保存和运输；拆包还原。
> - **派生宏（derive macro）**：一种宏，也就是会写代码的代码，像印章。你在结构体上方写一行 `#[derive(...)]`，编译之前它就替你盖出一段需要的代码。
> - **二进制数据**：内容是一串字节（一串数字）的数据，不是给人直接读的文字。
> - **框架（framework）**：一套替你把基础工作做好的工具。你照它的规矩写，剩下的事它来办。

## serde 基础

`serde` 这个名字，是把 SERialize（序列化）和 DEserialize（反序列化）两个词拼在一起得来的。它是 Rust 里通用的序列化框架。

先打个比方。

> **💡 生活比喻**
> 搬家前要打包。要搬的东西是固定的：一张桌子、三把椅子。至于装进纸箱、木箱还是托盘，那是“怎么打包”的问题。你只要写一份清单：“我有一张桌子、三把椅子。”打包的人看着清单，就知道用纸箱该怎么装、用木箱该怎么装，到了新家又该怎样拆开还原。
>
> 对应到程序里：那份“东西清单”就是**数据模型**，也就是你写的结构体；纸箱、木箱、托盘就是**格式**，比如 JSON、TOML、二进制。写清单这个动作，就是给结构体“派生”一次 `Serialize` 和 `Deserialize`。

回到技术本身。`serde` 把**数据模型**（你的结构体）和**格式**（JSON、TOML、二进制）分开了。

> **📖 名词解释**
> - **数据模型（data model）**：你的结构体。它说明了“有哪些数据，每一样是什么类型”。
> - **trait**：能力清单，规定“会做哪些事”。一个类型实现了某个 trait，就说明它会做清单上的事。`Serialize` 是“会打包”的清单，`Deserialize` 是“会拆包”的清单。
> - **签名（signature）**：对一个函数“长什么样”的说明，写明它接收什么、返回什么。
> - **`serde_json` / `toml`**：两个库，分别负责 JSON 格式和 TOML 格式。
> - **JSON**：一种文字格式，用大括号和引号来写数据。下面代码里 `"name": "hw-diag"` 就是它的样子。
> - **TOML**：也是一种文字格式，一行写一个“名字 = 值”，常用来写配置文件。下面代码里 `name = "hw-diag"` 就是它。
> - **YAML、bincode、MessagePack、CBOR、postcard**：后面会提到的另外几种格式。YAML 和 JSON、TOML 一样，是给人读的文字；另外四种是二进制格式，内容是一串字节，不是给人直接读的文字。

下面看代码：

```rust,ignore
// ============================================================
// serde 基础：派生宏怎样把“数据模型”和“格式”分开
// ============================================================
// 核心概念：serde 的设计思路是“数据模型 ↔ 格式”分离。
//   - 数据模型：你的结构体，也就是“东西本身长什么样”
//   - 格式：打包以后的样子，比如 JSON、TOML、二进制
//   - Serialize / Deserialize 是派生宏（derive macros）：编译期（编译的时候，程序还没跑）自动替你生成代码
//   - 你的结构体只需要派生一次，就能和数十种格式互相转换
//   - #[serde(...)] 属性（括号里写的附加要求）用来精细地控制生成的代码

// ↓ 导入两个 trait：Serialize（会打包）和 Deserialize（会拆包）。
//   这两个 trait 只是 marker（标记）：它们本身不带干活的具体代码，
//   真正干活的逻辑，由派生宏生成的代码提供
use serde::{Serialize, Deserialize};
//   ^^^^^^^^^ → Serialize 规定的方法：pub fn serialize<S: Serializer>(&self, serializer: S)
//   ^^^^^^^^^^^ → Deserialize<'de> 对应的方法：pub fn deserialize<D: Deserializer>(...) -> Result<Self>

// ↓ 在结构体上方写 #[derive(Debug, Serialize, Deserialize)]，编译时派生宏会替 ServerConfig 生成
//   impl Serialize for ServerConfig（打包的代码）和 impl<'de> Deserialize<'de> for ServerConfig（拆包的代码）
//   （impl ... for ...：给一个类型写出它实现某张能力清单的具体做法；
//     Debug：让结构体可以用 {:?} 的方式打印出来，下面的 println! 会用到）
#[derive(Debug, Serialize, Deserialize)]
struct ServerConfig {
    name: String,
    port: u16,
    // ↓ 字段属性：拆包时如果缺了这个字段，就用 Default::default()（这个类型的默认值）填上
    #[serde(default)]                    // → 等价于 #[serde(default = "Default::default")]，默认值去这个函数里拿
    max_connections: usize,              // → usize 的默认值是 0
    // ↓ 打包时的跳过条件：值是 None（盒子里没有东西），就不写进 JSON 输出
    #[serde(skip_serializing_if = "Option::is_none")]
    tls_cert_path: Option<String>,       // → Option::is_none 是一个函数指针（把函数本身当值传进去），签名为 fn(&Option<T>) -> bool
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // ↓ 返回类型里的 Box<dyn std::error::Error> 是一个“什么错误都能装”的出口：
    //   靠“动态分发”（dyn），main 可以返回各种各样的 Err，不用只认一种错误类型
    // 从 JSON 拆包（反序列化）：
    let json_input = r#"{
        "name": "hw-diag",
        "port": 8080
    }"#;
    // → serde_json::from_str 的签名：fn from_str<'de, T: Deserialize<'de>>(s: &'de str) -> Result<T, Error>
    //   这里它返回 Result<ServerConfig, serde_json::Error>；? 运算符的意思是：碰到 Err 就马上把它返回给上一层，不再往下执行
    let config: ServerConfig = serde_json::from_str(json_input)?;
    println!("{config:?}");
    // ↓ 打印出来的结果：
    // ServerConfig { name: "hw-diag", port: 8080, max_connections: 0, tls_cert_path: None }
    //                                                                                      ^^^
    //                           max_connections 因为有 #[serde(default)]，缺失时填 0；tls_cert_path 缺失时为 None

    // 打包成 JSON（序列化）：
    // → to_string_pretty 的签名：fn to_string_pretty<T: Serialize>(value: &T) -> Result<String, Error>
    //   返回带缩进、带换行的“美化”版 JSON 字符串（对比一下：to_string 输出的是紧凑的单行）
    let output = serde_json::to_string_pretty(&config)?;
    println!("{output}");

    // 同一个结构体，换一种格式——代码一行都不用改：
    let toml_input = r#"
        name = "hw-diag"
        port = 8080
    "#;
    // → toml::from_str 用的是同一份 Deserialize 实现 —— 这正是“数据模型与格式分开”的威力
    let config: ServerConfig = toml::from_str(toml_input)?;
    println!("{config:?}");

    Ok(())
}
```

> **关键洞察**：你的结构体只需要派生一次 `Serialize` 和 `Deserialize`。
> 之后它就能和*所有*兼容 `serde` 的格式配合使用——JSON、TOML、YAML、
> bincode、MessagePack、CBOR、postcard 等数十种格式。

“兼容 `serde`”，意思是这种格式照着 `serde` 的规矩写好了打包和拆包的代码，所以能直接拿来配合用。

### 常用 serde 属性

`serde` 用“属性”来精细地控制序列化和反序列化。属性就是写在 `#[serde(...)]` 括号里的要求。它分两级：**容器级**的写在结构体或枚举上面，管整个类型；**字段级**的写在某个字段上面，只管这一个字段。

```rust,ignore
// ============================================================
// 常用 serde 属性速览：容器级 vs 字段级
// ============================================================
// serde 的属性分两类：
//   - 容器属性（写在 struct/enum 上方的 #[serde(...)]）：影响整个类型
//   - 字段属性（写在各个字段上方的 #[serde(...)]）：只影响单个字段
// 派生宏“展开”（也就是替你生成代码）的时候，会读这些属性，按它们来决定生成的代码的细节。

use serde::{Serialize, Deserialize};

// --- 容器属性（作用在 struct/enum 上） ---
#[derive(Serialize, Deserialize)]
// ↓ rename_all：把所有字段批量改名，去配合目标格式习惯的命名方式
//   camelCase（驼峰式）→ test_name 序列化成 "testName"
//   其他可选：snake_case、SCREAMING_SNAKE_CASE、PascalCase、kebab-case
#[serde(rename_all = "camelCase")]       // → JSON 的习惯写法：field_name → fieldName
// ↓ deny_unknown_fields：反序列化时如果碰到结构体里没定义的键，直接报错
//   默认的做法是不声不响地忽略不认识的字段——打开这一项就能做严格校验
#[serde(deny_unknown_fields)]            // → 多出来的键一律拒绝——严格解析
struct DiagResult {
    test_name: String,                   // → 序列化成 "testName"
    pass_count: u32,                     // → 序列化成 "passCount"
    fail_count: u32,                     // → 序列化成 "failCount"
}

// --- 字段属性 ---
#[derive(Serialize, Deserialize)]
struct Sensor {
    // ↓ rename：只改这一个字段序列化时的名字（不影响其他字段）
    #[serde(rename = "sensor_id")]       // → 改掉序列化时用的字段名
    id: u64,

    // ↓ default（括号里什么都不写）：输入里缺了这个字段，就用 Default::default()（这个类型的默认值）
    #[serde(default)]                    // → 输入缺失时用默认值
    enabled: bool,                       // → bool 的默认值是 false

    // ↓ default = "fn"：指定一个自己写的函数来提供默认值（函数的签名是 fn() -> T）
    #[serde(default = "default_threshold")]
    threshold: f64,                      // → 缺失时调用 default_threshold()，得到 1.0

    // ↓ skip：两个方向都跳过——序列化、反序列化都不带这个字段
    //   反序列化时用 Default 把它填上；常用来放缓存、程序运行时才有的状态
    #[serde(skip)]                       // → 永远不序列化，也不反序列化
    cached_value: Option<f64>,

    // ↓ skip_serializing_if = "fn"：只管序列化这一边，传进去的函数签名是 fn(&T) -> bool
    //   Vec::is_empty 在向量是空的时候返回 true，于是空的 tags 字段就会被跳过
    #[serde(skip_serializing_if = "Vec::is_empty")]
    tags: Vec<String>,

    // ↓ flatten：把嵌套在里面的结构体的字段“摊平”到外层
    //   也就是把 metadata 的字段直接平铺进 Sensor 的 JSON 里，而不是再多包一层
    #[serde(flatten)]                    // → 把嵌套结构体的字段摊到外层
    metadata: Metadata,

    // ↓ with = "module"：指定一个模块，由它提供 serialize / deserialize 函数
    //   这个模块要有：pub fn serialize(&self, S) / pub fn deserialize(D)
    #[serde(with = "hex_bytes")]         // → 自己写的序列化/反序列化模块
    raw_data: Vec<u8>,                   // → 用十六进制字符串来表示一串字节
}

fn default_threshold() -> f64 { 1.0 }    // → 自己写的默认值函数：返回一个 f64

#[derive(Serialize, Deserialize)]
struct Metadata {
    vendor: String,
    model: String,
}
// 加上 #[serde(flatten)] 以后，JSON 长这样：
// { "sensor_id": 1, "vendor": "Intel", "model": "X200", ... }
// 而不是：{ "sensor_id": 1, "metadata": { "vendor": "Intel", ... } }
```

> **📖 名词解释**
> - **camelCase、snake_case、SCREAMING_SNAKE_CASE、PascalCase、kebab-case**：几种“把几个词连成一个名字”的写法。比如 test 和 name 这两个词，按上面的顺序分别写成 testName、test_name、TEST_NAME、TestName、test-name。
> - **键 / 值**：JSON 里每一项都写成“键: 值”。键是名字（比如 `"name"`），值是名字对应的内容（比如 `"hw-diag"`）。
> - **函数指针（function pointer）**：把一个函数本身当成一个值传给别人。上面传进去的就是 `Option::is_none` 这个函数。
> - **缓存（cache）**：把算过的结果先存着，下次直接拿用，不用重新算。
> - **模块（module）**：Rust 里把一组相关代码圈在一起的小单元。
> - **十六进制（hex）**：逢十六进一的记数法，数字用 0–9 和 a–f 表示。

**最常用属性速查表**：

| 属性 | 级别 | 效果 |
|-----------|-------|--------|
| `rename_all = "camelCase"` | 容器 | 把所有字段统一改名成 camelCase/snake_case/SCREAMING_SNAKE_CASE 这类写法 |
| `deny_unknown_fields` | 容器 | 遇到意料之外的键就报错（严格模式） |
| `default` | 字段 | 字段缺失时用 `Default::default()` 当默认值 |
| `rename = "..."` | 字段 | 自定义序列化时的名字 |
| `skip` | 字段 | 序列化、反序列化两边都不带它 |
| `skip_serializing_if = "fn"` | 字段 | 满足条件时才排除（比如 `Option::is_none`） |
| `flatten` | 字段 | 把嵌套结构体的字段摊平到外层 |
| `with = "module"` | 字段 | 用自己写的序列化/反序列化函数 |
| `alias = "..."` | 字段 | 反序列化时也接受备选的名字 |
| `deserialize_with = "fn"` | 字段 | 只用自己写的反序列化函数 |
| `untagged` | 枚举 | 按顺序把每个变体试一遍（输出里没有判别标记） |

### 枚举的四种表示方式

枚举（enum）是“多选一”的盒子：它只能是其中一种情况。把枚举打包成 JSON 这类格式时，有四种不同的写法。先打个比方。

> **💡 生活比喻**
> 你要寄一样东西，还得让收件人一眼看出“它属于哪一类”。有四种贴标签的办法：
> - **外部标记**：箱子外面写着类别名，东西全装在箱子里面。
> - **内部标记**：标签和东西一起放进同一个箱子，摆在同一层。
> - **相邻标记**：箱子里并排放着两样东西：一张标签，和一个另外包好的“数据包”。
> - **无标记**：干脆不贴标签，收件人只能拆开看“形状”，自己判断是哪一类。
>
> 对应到程序里：“东西”是变体里带着的数据；“标签”是写明变体名的那一项，叫**判别字段**。

> **📖 名词解释**
> - **变体（variant）**：枚举“多选一”里的其中一种情况。
> - **判别字段（tag）**：专门写明“这是哪个变体”的那一项。比喻里，它就是那张标签。

```rust,ignore
// ============================================================
// serde 枚举表示：枚举在 JSON 等格式里的四种序列化形态
// ============================================================
// 同一个 enum 可以有四种不同的 JSON 形态，由 #[serde(...)] 控制。
// 怎么选：看可读性（人好不好读）、跨语言兼容性（用别的语言写的程序好不好处理）、
//         以及数据能不能光凭“形状”区分。

use serde::{Serialize, Deserialize};

// 1. 外部标记（默认）：
// ↓ 什么属性都不写时，serde 用变体名当 JSON 的键，数据放在值里
//   单元变体 → 一个字符串；结构体变体 → {变体名: {字段...}}；元组变体 → {变体名: [值]}
#[derive(Serialize, Deserialize)]
enum Command {
    Reboot,                               // → 单元变体：不带任何数据
    RunDiag { test_name: String, timeout_secs: u64 },  // → 结构体变体：带的是有名字的字段
    SetFanSpeed(u8),                      // → 元组变体：按位置排的数据，没有名字
}
// "Reboot"                                          → Command::Reboot
// {"RunDiag": {"test_name": "gpu", "timeout_secs": 60}}  → Command::RunDiag { ... }

// 2. 内部标记 —— #[serde(tag = "type")]：
// ↓ 在变体内部插入一个判别字段（专门用来标明“是哪个变体”的字段，这里叫 "type"），它的值是变体名
//   优点：JSON 是扁平的，好读；也符合 Go/Python/TS（TypeScript）里“联合类型”的习惯
#[derive(Serialize, Deserialize)]
#[serde(tag = "type")]                    // → 内部标记：用 "type" 这个字段标明是哪个变体
enum Event {
    Start { timestamp: u64 },
    Error { code: i32, message: String },
    End   { timestamp: u64, success: bool },
}
// {"type": "Start", "timestamp": 1706000000}
// {"type": "Error", "code": 42, "message": "timeout"}

// 3. 相邻标记 —— #[serde(tag = "t", content = "c")]：
// ↓ 用两个各自独立的字段：一个放变体名，另一个放数据
//   介于外部标记和内部标记之间，结构清晰
#[derive(Serialize, Deserialize)]
#[serde(tag = "t", content = "c")]        // → 相邻标记："t" 标明变体，"c" 装数据
enum Payload {
    Text(String),
    Binary(Vec<u8>),
}
// {"t": "Text", "c": "hello"}
// {"t": "Binary", "c": [0, 1, 2]}

// 4. 无标记 —— #[serde(untagged)]：
// ↓ 完全不写判别字段，serde 按变体声明的顺序一个一个试着反序列化
//   只有当各个类型光凭“形状”就能区分时，这样才安全
#[derive(Serialize, Deserialize)]
#[serde(untagged)]                        // → 无标记：按顺序试着匹配各个变体
enum StringOrNumber {
    Str(String),                          // → 先试“是不是字符串”
    Num(f64),                             // → 不是字符串，再试“是不是数字”
}
// "hello" → StringOrNumber::Str("hello")
// 42.0    → StringOrNumber::Num(42.0)
// ⚠️ 按顺序试——第一个匹配上的变体胜出
```

> **如何选择表示方式**：大多数 JSON API（程序之间用 JSON 交换数据的接口）都用内部标记（`tag = "type"`）——
> 它最好读，也符合 Go、Python 和 TypeScript 的习惯写法。只有当各个类型光凭“形状”就能区分
> （也就是“联合”类型）时，才用 `untagged`。

### 零拷贝反序列化

先打个比方。

> **💡 生活比喻**
> 公告栏上贴了一张通知，你想记住里面的两句话。有两种办法。
> - **抄一份**：把这两句话抄到自己的本子上。以后随时能翻着看，哪怕通知被撕掉了也不受影响。可是抄要花时间，还要占本子的纸。
> - **不抄，只记位置**：在便利贴上写“第三行，从第 5 个字开始，一共 7 个字”。几乎不费力气，也不占纸。但有一个前提：你用的时候，通知必须还贴在公告栏上。
>
> 对应到程序里：通知是**输入**，也就是输入缓冲区里的文字；你的本子，是**新分配的 `String`**；“只记位置”的便利贴，是**借用**——向输入的主人借来用一用。不抄、只记位置，就叫**零拷贝**。

> **📖 名词解释**
> - **输入缓冲区（input buffer）**：程序收到的文字（输入）临时待着的地方。比喻里，它就是公告栏上的那张通知。
> - **分配（allocate）/ 堆（heap）**：堆是程序放数据的大仓库，空间大，但要登记、找起来慢一点。“分配”就是去仓库登记、领一块新地方。比喻里，抄写用的本子就是新领的地方。
> - **借用（`&`）**：向主人借来用一用。比喻里，那张“只记位置”的便利贴就是借用。
> - **零拷贝（zero-copy）**：不重新抄一遍，直接借用输入里的文字。

`serde` 可以在反序列化时不分配新的字符串——直接从输入缓冲区借用。这是高性能解析的关键：

```rust,ignore
// ============================================================
// 零拷贝反序列化：借用型字段如何避免内存分配
// ============================================================
// 核心区别：String（拥有）vs &'a str（借用）。
//   - 拥有型：每个字段都要从输入的字节里拷贝一份出来，另外在堆上分配一块地方放
//   - 借用型：字段直接指向输入缓冲区内部，不拷贝、不分配（零拷贝、零分配）
// 借用型的要求：输入缓冲区的生命周期 ≥ 结构体的生命周期（输入至少要活得和结构体一样久）。

use serde::Deserialize;

// --- 拥有型（会分配） ---
// 每个 String 字段都从输入里把字节拷贝出来，放进新分配的堆空间。
#[derive(Deserialize)]
struct OwnedRecord {
    name: String,           // → 分配一个新 String，把输入的字节拷贝进去
    value: String,          // → 再分配一个 String
}

// --- 零拷贝（借用） ---
// &'de str 字段直接从输入借用——不分配。
// ↓ 生命周期 'a：表示 name/value 借来的数据来自某份外部输入，结构体不能活得比这份输入还久
#[derive(Deserialize)]
struct BorrowedRecord<'a> {
    name: &'a str,          // → 指向输入缓冲区，不分配（生命周期 'a 和输入绑在一起）
    value: &'a str,         // → 指向输入缓冲区，不分配
}

fn main() {
    let input = r#"{"name": "cpu_temp", "value": "72.5"}"#;

    // 拥有型：分配两个 String 对象
    let owned: OwnedRecord = serde_json::from_str(input).unwrap();

    // 零拷贝：`name` 和 `value` 指向 `input`——不分配
    let borrowed: BorrowedRecord = serde_json::from_str(input).unwrap();

    // 输出受生命周期约束：borrowed 不能比 input 活得更久
    println!("{}: {}", borrowed.name, borrowed.value);
}
```

对照刚才的比喻：`OwnedRecord` 是把两句话抄进本子，所以 `owned` 想留多久都行；`BorrowedRecord` 只是写了两张“在第几行”的便利贴，所以 `borrowed` 不能比 `input` 活得更久——通知被撕了，便利贴就什么都指不到了。

**理解生命周期**：

零拷贝里最难的一点，就是怎样用类型告诉 `serde`“我要不要借用”。先认识几个写法：

> **📖 名词解释**
> - **生命周期（`'a`）**：给“借用关系能维持多久”做的标记，保证借来的东西还在用时，不会被主人扔掉。放到刚才的比喻里，它就是那句“你用的时候，通知必须还贴在公告栏上”的保证。
> - **泛型**：带“空格”的代码模板，用的时候把具体类型填进去。下面代码里的 `T` 就是一个空格。“泛型约束”是对空格里能填什么类型的限制。
> - **`for<'de> Deserialize<'de>`**：读作“不管输入能活多久，它都能拆包”。换句话说，它不从输入里借用任何东西，所以哪个输入都适用。
> - **`unwrap()`**：从 `Result` 盒子里直接取出成功的结果；如果里面是失败（`Err`），程序就直接报错停下。

```rust,ignore
// ============================================================
// 生命周期与 Deserialize：DeserializeOwned vs Deserialize<'a>
// ============================================================
// 这是零拷贝的核心难点。serde 用两个 trait 表达“是否允许借用”：
//   - Deserialize<'a>：可以从生命周期为 'a 的数据借用（更高效，但有约束）
//   - DeserializeOwned：等价于 for<'de> Deserialize<'de>，要求完全拥有数据（无约束）

// Deserialize<'de>——结构体可以从生命周期为 'de 的数据借用：
//   struct BorrowedRecord<'a> where 'a == 'de
//   只有当输入缓冲区活得足够久时才成立

// DeserializeOwned——结构体拥有所有数据，没有借用：
//   trait DeserializeOwned: for<'de> Deserialize<'de> {}
//   （冒号的意思是：一个类型想做到 DeserializeOwned，就得先做到冒号后面的要求）
//   适用于任何输入生命周期（结构体是独立的，不依赖任何输入）

// ↓ DeserializeOwned 是一个 marker trait（标记 trait），定义在 serde::de 中
//   它没有方法，只是“对任意生命周期都实现 Deserialize”的简写
use serde::de::DeserializeOwned;

// 这个函数要求拥有型的类型——输入可以是临时的
// ↓ 泛型约束 T: DeserializeOwned 等价于 T: for<'de> Deserialize<'de>
//   意思是 T 不允许从输入借用，所以 input 可以是个活不了多久的临时变量
fn parse_owned<T: DeserializeOwned>(input: &str) -> T {
    serde_json::from_str(input).unwrap()
}

// 这个函数允许借用——更高效，但生命周期受限制
// ↓ 泛型约束 T: Deserialize<'a> 允许 T 里有 &'a str 这样的借用字段
//   'a 和 input 的生命周期绑在一起：返回的 T 不能活得比 input 还久
fn parse_borrowed<'a, T: Deserialize<'a>>(input: &'a str) -> T {
    serde_json::from_str(input).unwrap()
}
```

回到公告栏的比喻：`parse_owned` 的结果像是抄在本子上的，所以 `input` 这张通知待多久都无所谓；`parse_borrowed` 的结果只是记了位置，所以 `input` 得活得和结果一样久，或者更久，不能先被撕掉。

**何时使用零拷贝**：
- 要解析一个大文件，但只需要其中少量字段
- 高吞吐管道（比如网络数据包、一行一行的日志）
- 输入缓冲区本身能活足够长的时间（比如内存映射文件）

**何时不使用零拷贝**：
- 输入是临时的（比如一块用完就会被拿去复用的网络读取缓冲区）
- 你需要在输入的生命周期之外保存结果（输入没了以后，还要用这个结果）
- 字段需要转换（转义处理、标准化）

> **📖 名词解释**
> - **高吞吐管道**：每秒要流过大量数据的处理流程，像一条传送带，东西源源不断地送过来。
> - **网络数据包**：数据在网络上传输时被分成的一份份小包裹。
> - **日志行**：程序运行记录（日志）里的一行。
> - **内存映射文件**：操作系统把文件内容直接“摊开”在程序面前，程序不用另外读一份，就能直接看着文件的内容用。
> - **标准化**：把内容整理成统一的规范写法。

> **实用技巧**：`Cow<'a, str>` 能让你兼得两者——能借用时就借用，必须自己有一份时才分配
> （例如当 JSON 转义序列需要反转义时）。`serde` 原生支持 Cow。

> **📖 名词解释**
> - **`Cow`**：名字的意思是“要写的时候才复制一份”（Clone On Write）。它是一个“二选一”的盒子：要么装着借来的字符串，要么装着自己拥有的字符串。
> - **转义序列 / 反转义**：有些字符不能直接写在 JSON 里，要改用一种特殊记号来写，这就是转义序列（比如换行写成 `\n`）。读的时候把记号还原成本来的字符，叫反转义。

### 格式生态

前半章讲过：结构体只要派生一次 `Serialize` 和 `Deserialize`，就能换来换去用几十种格式。这些格式各有各的脾气，先看一张对比表。有不认识的词没关系，表后面有小词典。

| 格式 | Crate | 人类可读 | 大小 | 速度 | 使用场景 |
|--------|-------|:--------------:|:----:|:-----:|----------|
| JSON | `serde_json` | ✅ | 大 | 良好 | 配置文件、REST API、日志 |
| TOML | `toml` | ✅ | 中 | 良好 | 配置文件（Cargo.toml 风格） |
| YAML | `serde_yaml` | ✅ | 中 | 良好 | 配置文件（复杂嵌套） |
| bincode | `bincode` | ❌ | 小 | 快 | IPC、缓存、Rust 程序之间通信 |
| postcard | `postcard` | ❌ | 极小 | 很快 | 嵌入式系统、`no_std` |
| MessagePack | `rmp-serde` | ❌ | 小 | 快 | 跨语言二进制协议 |
| CBOR | `ciborium` | ❌ | 小 | 快 | 物联网、受限环境 |

> **📖 名词解释**
> - **人类可读**：人打开文件就能直接看懂。JSON、TOML、YAML 都是；表里打 ❌ 的那几种不是，它们存的是给程序看的字节，人读出来是乱码。
> - **IPC（进程间通信）**：一个程序跑起来以后叫一个“进程”；IPC 就是同一台电脑上，两个正在运行的程序之间互相传数据。
> - **REST API**：网站或网络服务对外开的一扇“窗口”，别的程序按约定好的规则，通过网址来找它拿数据、交数据。
> - **缓存**：把取过、算过的数据先存起来，下次直接拿来用，不用重新来一遍。
> - **跨语言**：这里的“语言”指编程语言。跨语言格式，就是用不同编程语言写的程序都能读、能写的格式。
> - **嵌入式系统**：装在机器、电器或小设备里的专用电脑系统，比如洗衣机、电饭煲里的控制芯片。它的存储空间通常很小。
> - **`no_std`**：Rust 的一种精简模式——不带标准库（Rust 自带的那一大包常用工具），给用不上标准库的小设备用。
> - **物联网**：各种设备连上网络、互相传数据。
> - **受限环境**：内存、存储、计算能力都很少的运行环境。
> - **签名**：一个函数的“长相”——叫什么、要传进去什么、返回什么。代码注释里的 `fn to_string<T: Serialize>(value: &T) -> Result<String, Error>` 就是在写签名。
> - **`.unwrap()`**：结果是 `Ok` 就把里面的值取出来；结果是 `Err` 就让程序报错停下。

> **💡 生活比喻**
> 用记事本打开一个 `.txt` 文件，里面的字你能直接看懂。可要是用记事本去打开一张图片文件，看到的只会是一堆乱码——它里面存的不是“写给人看的字”，只是“给程序用的数据”。
>
> 对应到程序里：`.txt` 相当于 JSON、TOML、YAML 这类人类可读的格式，打开就能看懂；图片文件相当于 bincode、postcard 这类二进制格式，人读不出来，但程序处理起来又快、占的地方又小。

下面把同一个结构体 `DiagConfig` 存成两种格式，看看它们有什么不一样。

```rust
// ============================================================
// serde 的格式生态：同一个结构体，换来换去用各种格式
// ============================================================
// serde 最大的好处：只要派生一次 Serialize / Deserialize，
// 就能把同一个结构体存成几十种格式。
// 下面把同一个 DiagConfig 结构体，分别存成 JSON 和 bincode 两种格式。

// ↓ 在 derive 里直接写全路径 serde::Serialize / serde::Deserialize
//   （也可以先写 use serde::{Serialize, Deserialize}，再在这里写短名字）
#[derive(serde::Serialize, serde::Deserialize, Debug)]
struct DiagConfig {
    name: String,
    tests: Vec<String>,
    timeout_secs: u64,
}

let config = DiagConfig {
    name: "accel_diag".into(),           // → String::from(&str) 的简写（靠 Into 自动转换）
    tests: vec!["memory".into(), "compute".into()],
    timeout_secs: 300,
};

// JSON:   {"name":"accel_diag","tests":["memory","compute"],"timeout_secs":300}
// → to_string 签名：fn to_string<T: Serialize>(value: &T) -> Result<String, Error>
//   生成紧凑的单行 JSON（没有缩进）；想要带缩进的版本，用 to_string_pretty
//   .unwrap() 的意思：结果是 Ok 就取出里面的值，是 Err 就让程序报错停下
let json = serde_json::to_string(&config).unwrap();       // 67 字节

// bincode：紧凑的二进制——约 40 字节，不写字段名
// → bincode::serialize 签名：fn serialize<T: Serialize>(t: &T) -> Result<Vec<u8>, Error>
//   bincode 这种二进制格式不写字段名，只存值，所以体积小、速度快，但人读不出来
let bin = bincode::serialize(&config).unwrap();            // 小得多

// postcard：更小，整数用“变长编码”——适合嵌入式
// → postcard::to_allocvec 签名：fn to_allocvec<T: Serialize>(value: &T) -> Result<Vec<u8>, Error>
//   对 no_std 友好；变长编码能进一步把整数压小——小的数少用几个字节，大的数才多用几个
// let post = postcard::to_allocvec(&config).unwrap();
```

> **如何选择格式**：
> - 配置文件是给人手动编辑的 → 用 TOML 或 JSON
> - Rust 程序之间做 IPC，或者做缓存 → 用 bincode（快、紧凑，但不跨语言）
> - 不同编程语言写的程序之间传二进制数据 → 用 MessagePack 或 CBOR
> - 嵌入式设备、`no_std` 环境 → 用 postcard

### 二进制数据与 repr(C)

做硬件诊断时，经常要解析二进制协议里的数据。Rust 提供了又安全、又是零拷贝的工具来处理二进制数据：

> **📖 名词解释**
> - **协议**：双方事先约定好的一套规矩。**二进制协议**规定的是：一段字节里，第几个字节表示什么。IPMI、PCIe 都是硬件领域的协议。
> - **内存布局**：一个结构体的各个字段，在内存里按什么顺序摆、中间空出多少。
> - **二进制映射**：不把字节一个一个拷出来，而是把一段现成的字节直接当成一个结构体来读。要做到这一点，结构体的布局必须事先能算准。
> - **`#[repr(C)]`**：写在结构体上的一个标注，意思是“字段按我写的顺序摆，空格按 C 语言的老规矩留”。
> - **对齐（alignment）**：有些类型对起点有要求，必须从“某个数的倍数”的位置开始放。
> - **填充（padding）**：为了满足对齐要求，在字段之间或末尾空出来的字节。它们不存有用的数据。
> - **寄存器**：硬件里专门用来存一个值的小单元，程序靠读写它来和硬件“打交道”。
> - **未定义行为（UB，undefined behavior）**：Rust 对这种操作不做任何保证。程序可能崩溃，可能算出错的结果，也可能看起来一切正常，全都不能指望。

> **💡 生活比喻**
> 把内存想成一长排编了号的小格子，一个格子正好放一个字节。协议早就规定好了：第 0 个格子放什么，第 1 个格子放什么……你要照着这张“格子表”去读，所以你的结构体也必须摆得和它一模一样。
>
> - **按什么顺序摆**：不加标注时，Rust 编译器可以自己调换字段的先后顺序。`#[repr(C)]` 就是一句叮嘱：“按我写的顺序摆，空格怎么留也照 C 语言的老规矩办。”
> - **什么东西能摆在哪**：有的东西挑位置。比如一个占 2 个字节的东西，通常必须从 2 的倍数号的格子开始摆。下一个空格的编号不合适，就得把它空着，从下一个合适的位置摆起。被空掉的格子就是**填充**。
> - **一个空格也不留**：`#[repr(C, packed)]` 的意思是：“不许空格子，全都一个挨一个摆。”可这样一来，有的东西就可能被挤到“编号不合规”的位置上——代码最后那条 ⚠️ 警告说的就是这件事。

这段代码的后半部分还会碰到一个新概念：字节序。先用一个比喻建立直观。

> **📖 名词解释**
> - **高字节、低字节**：一个数用好几个字节表示时，每个字节管的“位”不一样：有的管高位（像十进制里的千位、万位），有的管低位（像十位、个位）。比如 `0x1234` 这个数，`0x12` 是高字节，`0x34` 是低字节。
> - **字节序（endianness）**：多个字节排先后顺序的规矩。**小端序**（little-endian）是低字节在前；**大端序**（big-endian）是高字节在前。**网络字节序**就是大端序。

> **💡 生活比喻**
> 同一个日期，有人习惯写“年-月-日”，有人习惯写“日-月-年”。写的都是同一天，可读的人要是不先约好顺序，就会把 12 月 3 日读成 3 月 12 日。
>
> 对应到程序里：一个数占好几个字节时，也有“哪个字节排在前”的问题。小端序是低字节在前，大端序是高字节在前。读之前得先知道手里的字节是按哪种顺序排的，不然拼出来的数就是错的。

```rust
// ============================================================
// 二进制数据解析：repr(C) 布局与字节序感知
// ============================================================
// 核心概念：要解析二进制协议（如 IPMI、PCIe），结构体的内存布局必须能事先料到。
//   - #[repr(C)]：强制按 C 语言的规矩来摆（字段按声明顺序 + C 的填充规则）
//   - 不加标注时，Rust 的默认布局可以被编译器重新排列，不能用于二进制映射
//   - #[repr(C, packed)]：去掉所有填充，对齐要求降为 1（硬件协议里很常见）

// --- #[repr(C)]：可以预测的内存布局 ---
// 它保证字段按你写的顺序排，空格按 C 语言的规矩留。
// 要和硬件寄存器的布局、协议头对得上，这一步非常关键。

// ↓ #[repr(C)] 告诉编译器：别调换字段的顺序，空格按 C 语言的规矩留
//   这个结构体里每个 u8 占 1 字节、对齐要求是 1，所以字段一个挨一个，中间没有空隙
#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct IpmiHeader {
    rs_addr: u8,
    net_fn_lun: u8,
    checksum: u8,
    rq_addr: u8,
    rq_seq_lun: u8,
    cmd: u8,
}

// --- 手动反序列化：一种安全的二进制解析办法 ---
impl IpmiHeader {
    // ↓ 从一段字节造出一个 header。返回值是 Option：字节不够长时返回 None
    //   （字节切片 &[u8]：借来用的一串字节；Self 指这个类型自己，也就是 IpmiHeader）
    //   签名：fn from_bytes(data: &[u8]) -> Option<Self>
    fn from_bytes(data: &[u8]) -> Option<Self> {
        // ↓ size_of::<Self>() 就是 std::mem::size_of，返回这个类型占几个字节（这里是 6）
        //   它是 const fn（在编译期就能算出结果的函数）
        if data.len() < size_of::<Self>() {
            return None;
        }
        // 第 0 个字节放进 rs_addr，第 1 个放进 net_fn_lun……一个字段一个字段地抄过来
        Some(IpmiHeader {
            rs_addr:     data[0],
            net_fn_lun:  data[1],
            checksum:    data[2],
            rq_addr:     data[3],
            rq_seq_lun:  data[4],
            cmd:         data[5],
        })
    }

    // ↓ 位运算（直接对二进制的位做操作）：net_fn_lun 左边的 6 个二进制位（高 6 位）
    //   是功能码，右边的 2 个二进制位（低 2 位）是 LUN
    fn net_fn(&self) -> u8 { self.net_fn_lun >> 2 }   // → 右移 2 位：把右边 2 位挤掉，留下功能码
    fn lun(&self)    -> u8 { self.net_fn_lun & 0x03 } // → 和 0b11 这个掩码做与运算，只保留右边 2 位，也就是 LUN
}

// --- 解析时认准字节序 ---
// ↓ from_le_bytes 签名：fn from_le_bytes(bytes: [u8; 2]) -> u16
//   把 2 个字节按小端序拼成一个 u16（低字节排在前面）。le 就是 little-endian（小端）
//   参数 [u8; 2] 是一个正好装 2 个字节的数组
// ↓ offset 是起点：从 data 的第 offset 个字节开始取
fn read_u16_le(data: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([data[offset], data[offset + 1]])
}

// ↓ from_be_bytes 签名：fn from_be_bytes(bytes: [u8; 4]) -> u32
//   把 4 个字节按大端序拼成一个 u32（高字节排在前面，也就是网络字节序）。be 就是 big-endian（大端）
fn read_u32_be(data: &[u8], offset: usize) -> u32 {
    u32::from_be_bytes([
        data[offset], data[offset + 1],
        data[offset + 2], data[offset + 3],
    ])
}

// --- #[repr(C, packed)]：去掉所有填充（对齐 = 1） ---
// ↓ packed 把填充全部去掉：字段一个紧挨着一个，对齐要求是 1
//   要精确匹配硬件的协议头时用得上（比如 PCIe 的能力寄存器）
//   （协议头：一段协议数据开头那一段格式固定的字节）
#[repr(C, packed)]
#[derive(Debug, Clone, Copy)]
struct PcieCapabilityHeader {
    cap_id: u8,        // 能力 ID
    next_cap: u8,      // 指向下一个能力的指针
    cap_reg: u16,      // 能力专属寄存器
}
// ⚠️ packed 结构体：对它的字段取引用（&field），可能得到一个“没对齐的引用”，
//    这是未定义行为（UB）。
// 永远把字段拷贝出来再用：let id = header.cap_id;  // 这样写没问题（cap_id 是 Copy 类型，复制一份就行）
// 千万别这样写：let r = &header.cap_reg;               // 它要是没对齐，就是未定义行为
```

回到格子的比喻，就能看懂最后那条 ⚠️ 警告：`packed` 不许留空格，所以像 `cap_reg` 这样的 `u16` 字段，可能正好落在一个“编号不合规”的位置上。Rust 规定引用（`&`）必须指向一个位置合规的值，所以对这样的字段取引用是未定义行为。把字段拷贝出来再用（`let id = header.cap_id;`）就没事——拷贝出来的是一份新副本，放在合规的位置上。

### zerocopy 与 bytemuck——安全的转换

想把一段字节直接当成结构体用，有一条危险的捷径：`unsafe` 里的 `transmute()`。它拆掉了安全护栏，字节合不合适，全靠你自己把关。更好的办法是用下面两个 crate，它们能在编译期就验证布局是否安全：

> **📖 名词解释**
> - **`transmute()`**：`unsafe` 里的一个工具，硬把一段数据说成是另一种类型，不做任何检查。
> - **零拷贝**：不把数据复制一份，直接在原来的字节上用。
> - **分配（allocation）**：程序去内存里申请一块地方，用来放新数据。
> - **位模式（bit pattern）**：一串字节里实际存着的 0 和 1。“**所有位模式都有效**”的意思是：不管这些 0 和 1 长什么样，都算这个类型的一个合法的值。`u8` 就是这样（0 到 255 都合法）；`bool` 就不是（只有 0 和 1 合法）。
> - **`Pod`**：`bytemuck` 定义的一个 trait（能力清单），专门标记“所有位模式都有效”的类型。全称 Plain Old Data。
> - **`Zeroable`**：`bytemuck` 定义的另一个 trait，意思是“全部是 0 的字节，对这种类型是一个合法的值”。

> **💡 生活比喻**
> 你手里有一摞装订好的资料（一段字节），想把它当成一张“读书卡”来用。有两种办法。
>
> - **抄一份**：照着读书卡的栏目，把内容一项一项抄到一张新卡片上。这是最稳妥的办法，代价是要抄一遍。
> - **不抄，贴标签**：直接在资料上贴一张标签，宣布“从这儿到这儿，就是一张读书卡”。资料一个字都没动，这就是**零拷贝**。但贴标签有条件：资料得够长；标签的栏目得和资料的格子对得上；而且这张卡的每一栏，都得“填什么都算合法”。条件不满足，标签贴上去就是错的。
>
> 对应到程序里：抄一份就是“手动逐字段解析”（要复制字段）；贴标签就是 `zerocopy` 和 `bytemuck` 做的事，它们替你把条件查好；`unsafe { transmute() }` 则是不管条件、硬贴标签，出了错你自己负责。

```rust
// ============================================================
// zerocopy 与 bytemuck：编译期验证的安全二进制转换
// ============================================================
// 这两个 crate 提供了安全的办法，用来代替 unsafe 的 transmute。
//   - zerocopy：用派生宏在编译期检查类型布局安不安全，
//               能在“一串字节的引用”和“结构体的引用”之间零拷贝地来回转换（&字节 ↔ &T）
//   - bytemuck：靠 Pod（Plain Old Data）这张能力清单；只有“所有位模式都有效”的类型才让转换

// --- zerocopy：编译期检查的零拷贝转换 ---
// Cargo.toml: zerocopy = { version = "0.8", features = ["derive"] }

// ↓ 四个派生宏各管一件事：
//   FromBytes：允许从任意字节构造出这个类型（前提：所有位模式都有效）
//   IntoBytes：允许把这个类型转换成一串字节
//   KnownLayout：在编译期验证内存布局是可以预测的
//   Immutable：类型里不含内部可变性（内部可变性：拿着只读引用也能改里面的东西）
use zerocopy::{FromBytes, IntoBytes, KnownLayout, Immutable};

#[derive(FromBytes, IntoBytes, KnownLayout, Immutable, Debug)]
#[repr(C)]
struct SensorReading {
    sensor_id: u16,
    flags: u8,
    // 名字开头的下划线表示这个字段暂时用不到
    _reserved: u8,
    value: u32,     // 定点数（小数点位置固定的数）：实际值 = value / 1000.0
}

// ↓ 返回的引用直接指向输入切片的内部——零拷贝
//   签名：fn parse_sensor(raw: &[u8]) -> Option<&SensorReading>
fn parse_sensor(raw: &[u8]) -> Option<&SensorReading> {
    // 安全的零拷贝：对齐和大小这些布局问题，在编译期就验证过了
    // ↓ ref_from_bytes 签名：fn ref_from_bytes(bytes: &[u8]) -> Result<&Self, ConvertError>
    //   它会检查两件事：字节数够不够、对齐满不满足 T 的要求
    //   .ok() 把 Result 换成 Option：Ok 变 Some，Err 变 None
    SensorReading::ref_from_bytes(raw).ok()
    // 返回的 &SensorReading 指向 raw 的内部——没有拷贝，也没有分配
}

// --- bytemuck：简单、久经考验 ---
// Cargo.toml: bytemuck = { version = "1", features = ["derive"] }

// ↓ Pod（Plain Old Data）：给“所有位模式都有效”的类型贴的标记（意思和 C 语言里的 POD 差不多）
//   Zeroable：允许“全是 0 的字节”这种模式（可以造出一个全零的值）
use bytemuck::{Pod, Zeroable};

#[derive(Pod, Zeroable, Clone, Copy, Debug)]
#[repr(C)]
struct GpuRegister {
    address: u32,
    value: u32,
}

// ↓ 把一段字节“换个看法”，直接当成 GpuRegister 的切片来用——零拷贝
//   签名：fn cast_slice<T: Pod>(input: &[u8]) -> &[T]
fn cast_registers(data: &[u8]) -> &[GpuRegister] {
    // 安全转换：Pod 保证了所有位模式都有效（任何内容都是 GpuRegister 的合法值）
    bytemuck::cast_slice(data)
}
```

**如何选择**：

| 方法 | 安全性 | 开销 | 适用场景 |
|----------|:------:|:--------:|----------|
| 手动逐字段解析 | ✅ 安全 | 要复制字段 | 小型结构体、复杂布局 |
| `zerocopy` | ✅ 安全 | 零拷贝 | 大型缓冲区、大量读取、编译期检查 |
| `bytemuck` | ✅ 安全 | 零拷贝 | 简单的 `Pod` 类型、切片转换 |
| `unsafe { transmute() }` | ❌ 不安全 | 零拷贝 | 最后的手段——写应用代码时应该避免 |

### bytes::Bytes——引用计数缓冲区

`bytes` 这个 crate（tokio、hyper、tonic 都在用它）提供了一个带引用计数的、零拷贝的字节缓冲区。有一句话概括了它和 `Vec<u8>` 的关系：`Bytes` 之于 `Vec<u8>`，就像 `Arc<[u8]>` 之于拥有所有权的切片。也就是说，`Bytes` 和 `Arc<[u8]>` 算是同一类角色——都是在一段字节数据上加了“引用计数”。

> **📖 名词解释**
> - **缓冲区（buffer）**：一块临时存放数据的地方。数据先放在这里，等着被读取、处理或发送。
> - **引用计数（reference counting）**：几个人共用一件东西，上面记着“现在有几人在用”，最后一个走的人负责关灯（也就是把这块数据清理掉）。`Arc` / `Rc` 用的就是这个办法。
> - **切片（slice）**：一段连续排列的同类型数据，比如一串字节。`&[u8]` 是“借来用的一串字节”；“拥有所有权的切片”说的是数据归你自己所有的那一串字节。
> - **深拷贝（deep copy）**：把数据本身整个复制一份。
> - **O(1) / O(n)**：O(1) 是“花的时间固定，和数据多少无关”；O(n) 是“数据有多少，活就有多少，时间也跟着涨”。
> - **`Send` / `Sync`**：两张和线程有关的“能力清单”。`Send` 表示一个值可以交给别的线程；`Sync` 表示一个值可以让多个线程同时共用。
> - **tokio、hyper、tonic、axum**：几个很有名的 Rust 库。tokio 是最常用的异步运行时；另外三个常用来写网络服务。

> **💡 生活比喻**
> 阅览室里只有一本复习资料，想让大家都能看。有两种做法。
>
> - **每人复印一本**：资料有多少页，就得复印多少页。这是 `Vec<u8>` 的 `clone()`：完完全全复制一份（深拷贝）。
> - **大家共用一本，门口放个登记本**：谁来读，就在登记本上把“在读人数”加一；谁读完，就减一。最后一个走的人负责关灯，把资料收起来。这是 `Bytes` 的 `clone()`：只是改一下登记本上的数字，资料一本没多。这个登记本就是**引用计数**。
>
> `Bytes` 还能“夹便条分着看”：`slice()` 和 `split_to()` 就像在资料里夹上便条，写上“从这一页到这一页是一段，往后是另一段”。每一段都可以交给不同的人（不同的组件或线程）去看，可谁都没复印，大家看的还是同一本。
>
> 对应到程序里：这本资料是底层那块字节缓冲区；登记本上的数字是引用计数；夹便条就是子切片和分割，它们都和原件共用同一块缓冲区，所以是零拷贝。

```rust
// ============================================================
// bytes::Bytes：引用计数的零拷贝缓冲区
// ============================================================
// Bytes 之于 Vec<u8>，就像 Arc<[u8]> 之于拥有所有权的切片。
//   - clone 是 O(1)：只是把引用计数加一，不是深拷贝
//   - slice 返回的子视图和原来共用同一块底层缓冲区（零拷贝）
//   - 自带 Send + Sync，可以跨线程共享
// 被 tokio、hyper、tonic、axum 使用。

// ↓ 四个核心类型：
//   Bytes：不可变、带引用计数的字节缓冲区
//   BytesMut：可以修改的缓冲区，用来一步步拼出数据
//   Buf：读取用的 trait（能力清单），提供 get_u8 / get_u16 这些“读”方法
//   BufMut：写入用的 trait，提供 put_u8 / put_u16 这些“写”方法
use bytes::{Bytes, BytesMut, Buf, BufMut};

fn main() {
    // --- BytesMut：用来拼数据的可变缓冲区 ---
    // ↓ with_capacity 签名：fn with_capacity(capacity: usize) -> BytesMut
    //   一开始就准备好 1024 字节的地方，免得后面一边写一边地方不够、反复扩容
    //   （扩容：再找一块更大的地方，把数据搬过去）
    let mut buf = BytesMut::with_capacity(1024);
    // ↓ BufMut::put_u8 签名：fn put_u8(&mut self, n: u8)
    //   写入 1 个字节（只有 1 个字节，不存在“谁先谁后”的字节序问题）
    buf.put_u8(0x01);                    // 写入一个字节
    // ↓ BufMut::put_u16 签名：fn put_u16(&mut self, n: u16)
    //   默认按大端序（网络字节序）写入，占 2 个字节
    buf.put_u16(0x1234);                 // 写入 u16（大端序）
    // ↓ put_slice 签名：fn put_slice(&mut self, src: &[u8])
    //   把 src 这串字节原样写进去
    buf.put_slice(b"hello");             // 写入原始字节
    // ↓ put 能接收任何实现了 Buf 的类型，这里传进去的是字节切片的引用
    buf.put(&b"world"[..]);              // 从切片写入

    // 冻结成不可变的 Bytes（零开销）：
    // ↓ freeze 签名：fn freeze(self) -> Bytes
    //   把 BytesMut 交出去（交出去以后就不能再用它了），换回一个 Bytes；
    //   里面那块地方很可能还是原来那一块，不用重新拷贝（零拷贝）
    let data: Bytes = buf.freeze();

    // --- Bytes：不可变、引用计数、可克隆 ---
    // ↓ clone 只是把引用计数加一，O(1)——这是 Bytes 的核心优势
    let data2 = data.clone();            // 很便宜：引用计数加一，不是深拷贝
    // ↓ slice 签名：fn slice(&self, range: impl RangeBounds<usize>) -> Bytes
    //   range 是一个范围（这里是 3..8）；返回的新 Bytes 和原来共用底层缓冲区，零拷贝
    let slice = data.slice(3..8);        // 零拷贝的子切片（共用同一块缓冲区）

    // 用 Buf trait 从 Bytes 里读：
    // ↓ &data[..] 是借用 data 里全部字节得到的切片，它实现了 Buf，所以能当读取器用
    let mut reader = &data[..];
    // ↓ Buf::get_u8 签名：fn get_u8(&mut self) -> u8
    //   读走 1 个字节并返回它，游标往前挪 1 格（游标：记着“读到哪儿了”）
    let byte = reader.get_u8();          // 0x01
    // ↓ Buf::get_u16 签名：fn get_u16(&mut self) -> u16
    //   读走 2 个字节（按大端序拼起来）并返回，游标往前挪 2 格
    let short = reader.get_u16();        // 0x1234

    // 不拷贝就把数据分成两段：
    // ↓ from_static 签名：fn from_static(bytes: &'static [u8]) -> Bytes
    //   从一段静态数据创建 Bytes，不做任何分配（直接指向那段静态数据）
    //   （静态数据：写在程序里、程序运行期间一直存在的那段字节）
    let mut original = Bytes::from_static(b"HEADER\x00PAYLOAD");
    // ↓ split_to 签名：fn split_to(&mut self, at: usize) -> Bytes
    //   把 [0, at) 这一段拆出来，变成一个新的 Bytes；原对象里留下剩下的部分——零拷贝
    let header = original.split_to(6);   // header = "HEADER", original = "\x00PAYLOAD"

    println!("header: {:?}", &header[..]);
    println!("payload: {:?}", &original[1..]);
}
```

**`bytes` 与 `Vec<u8>` 对比**：

| 特性 | `Vec<u8>` | `Bytes` |
|---------|-----------|---------|
| `clone` 的开销 | O(n)，深拷贝 | O(1)，引用计数加一 |
| 取子切片 | 借用，带生命周期 | 拥有所有权，由引用计数跟踪 |
| 线程安全 | 非 `Sync`（需要 `Arc`） | 自带 `Send + Sync` |
| 能不能改 | 直接用 `&mut` 改 | 先分割为 `BytesMut` |
| 所属生态 | 标准库 | tokio、hyper、tonic、axum |

> **何时使用 `bytes`**：写网络协议、解析数据包的时候；还有任何一种场景——你收到一块缓冲区，要把它切成几段，交给不同的组件或线程去处理。零拷贝分割是它最突出的本领。

> **关键要点——序列化与二进制数据**
> - serde 的派生宏能搞定 90% 的情况；剩下的用属性（`rename`、`skip`、`default`）解决
> - 零拷贝反序列化（结构体里用 `&'a str`）省掉了读密集型工作负载（大部分时间在读数据、解析数据的任务）里的内存分配
> - 处理硬件寄存器的布局，用 `repr(C)` 加上 `zerocopy`/`bytemuck`；处理引用计数的缓冲区，用 `bytes::Bytes`

> **另请参阅：** 想知道怎么把 serde 的错误交给 `thiserror` 处理，请看[第 10 章——错误处理](ch10-error-handling-patterns.md)；想了解 `repr(C)` 和 FFI 里的数据布局，请看[第 12 章——Unsafe](ch12-unsafe-rust-controlled-danger.md)。FFI 是 Rust 和 C 语言等其他语言写的代码打交道时的接口。

下面这张图把整章的内容串了起来。从左往右看：最左边是各种格式（JSON、TOML、bincode、MessagePack）；中间一栏是“serde 数据模型”，里面有两张能力清单——`Deserialize` 负责拆包，`Serialize` 负责打包；最右边是 Rust 结构体和枚举。一种格式的数据进来，先经过 `Deserialize`，变成结构体或枚举；结构体和枚举要存出去，就经过 `Serialize`，变回 JSON 或 bincode。

```mermaid
flowchart LR
    subgraph Input
        JSON["JSON"]
        TOML["TOML"]
        Bin["bincode"]
        MsgP["MessagePack"]
    end

    subgraph serde["serde 数据模型"]
        Ser["Serialize"]
        De["Deserialize"]
    end

    subgraph Output
        Struct["Rust 结构体"]
        Enum["Rust 枚举"]
    end

    JSON --> De
    TOML --> De
    Bin --> De
    MsgP --> De
    De --> Struct
    De --> Enum
    Struct --> Ser
    Enum --> Ser
    Ser --> JSON
    Ser --> Bin

    style JSON fill:#e8f4f8,stroke:#2980b9,color:#000
    style TOML fill:#e8f4f8,stroke:#2980b9,color:#000
    style Bin fill:#e8f4f8,stroke:#2980b9,color:#000
    style MsgP fill:#e8f4f8,stroke:#2980b9,color:#000
    style Ser fill:#fef9e7,stroke:#f1c40f,color:#000
    style De fill:#fef9e7,stroke:#f1c40f,color:#000
    style Struct fill:#d4efdf,stroke:#27ae60,color:#000
    style Enum fill:#d4efdf,stroke:#27ae60,color:#000
```

---

### 练习：自定义 serde 反序列化 ★★★（约 45 分钟）

设计一个叫 `HumanDuration` 的包装类型。要求自己写 serde 的反序列化逻辑，从 `"30s"`、`"5m"`、`"2h"` 这样给人看的字符串里反序列化出时长。它还要能把时长序列化回同样的格式。

> **📖 名词解释**
> - **包装类型（wrapper type）**：新建一个结构体，里面只装着一个别的类型的值。这里是 `HumanDuration`，里面装的是 `std::time::Duration`。这种写法也叫 newtype 模式。
> - **`Duration`**：Rust 标准库里表示“一段时间有多长”的类型。
> - **自定义反序列化器**：不用派生宏自动生成的代码，而是自己动手写 `Deserialize` 的拆包逻辑。

> **💡 生活比喻**
> 配置文件里写的是给人看的 `"30s"`、`"5m"`；程序里真正要用的是时长 `Duration`。两边中间需要一位翻译：读配置的时候，把 `"30s"` 翻译成“30 秒”；写配置的时候，再把“30 秒”翻译回 `"30s"`。
>
> 对应到程序里：这位翻译的“读法”写在手动实现的 `Deserialize` 里，“写法”写在手动实现的 `Serialize` 里。

<details>
<summary>🔑 参考答案（点击展开）</summary>

```rust,ignore
// ============================================================
// 自定义 serde 反序列化器：手动实现 Serialize / Deserialize
// ============================================================
// 派生宏不够用的时候，可以自己动手实现这两个 trait。
// 这是 serde 的高级用法，用在：
//   - 自定义格式的“字符串 ↔ 类型”转换（比如 "30s" ↔ Duration）
//   - 字段需要额外检查（校验）的时候
//   - 想给包装类型（newtype）配上自定义行为的时候

// ↓ 导入几个核心 trait：
//   Serialize：自己动手写序列化逻辑
//   Deserialize：自己动手写反序列化逻辑
//   Serializer / Deserializer：由格式 crate（serde_json 等）提供的“写入器 / 读取器”
use serde::{Deserialize, Deserializer, Serialize, Serializer};
// std::fmt：标准库里管“怎么把东西显示成文字”的那一部分（下面的 Display 就在这里面）
use std::fmt;

// ↓ newtype 模式：HumanDuration 把 std::time::Duration 包在里面。
//   它的数据就是一个 Duration，区别只在于多了一套自定义的序列化行为
#[derive(Debug, Clone, PartialEq)]
struct HumanDuration(std::time::Duration);

impl HumanDuration {
    // ↓ 把一段文字解析成时长。解析成功，返回自己（Self）；失败，返回一段说明原因的文字
    //   签名：fn from_str(s: &str) -> Result<Self, String>
    fn from_str(s: &str) -> Result<Self, String> {
        // 先去掉两头多余的空白
        let s = s.trim();
        // 剩下的是空字符串的话，直接报错
        if s.is_empty() { return Err("empty duration string".into()); }

        // ↓ find 接收一个闭包 |c: char| -> bool，返回第一个满足条件的字符，在字符串里是第几个字节
        //   这里要找的是第一个“不是数字”的字符，也就是单位字母开始的地方
        //   一个都没找到时，unwrap_or(s.len()) 就把位置定在字符串的末尾
        // ↓ split_at 在指定的字节位置，把字符串切成前后两半
        let (num_str, suffix) = s.split_at(
            s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len())
        );
        // 经过这一步：num_str 是数字那一半，suffix 是单位那一半

        // ↓ str::parse 签名：fn parse<F: FromStr>(&self) -> Result<F, F::Err>
        //   （F: FromStr 的意思是：F 这种类型必须会“从字符串解析出自己”）
        //   这里把数字那一半解析成 u64。
        //   解析失败时，用 map_err 把原来的错误换成一段说明文字；末尾的 ? 表示“出错就带着错误离开函数”
        let value: u64 = num_str.parse()
            .map_err(|_| format!("invalid number: {num_str}"))?;

        // ↓ 按后缀（单位）挑一个 Duration 的“构造函数”，把数字变成时长
        let duration = match suffix {
            // ↓ Duration::from_secs 签名：fn from_secs(secs: u64) -> Duration（按“秒”造）
            //   "s" | "sec" 的意思是“s 或者 sec”
            "s" | "sec"  => std::time::Duration::from_secs(value),
            "m" | "min"  => std::time::Duration::from_secs(value * 60),
            "h" | "hr"   => std::time::Duration::from_secs(value * 3600),
            // ↓ Duration::from_millis 签名：fn from_millis(millis: u64) -> Duration（按“毫秒”造）
            "ms"         => std::time::Duration::from_millis(value),
            // 后缀不认识：报错，写明是哪个后缀
            other        => return Err(format!("unknown suffix: {other}")),
        };
        Ok(HumanDuration(duration))
    }
}

// ↓ 实现 Display trait，让 HumanDuration 能用 to_string() 变成一段文字
//   这就是“序列化回字符串”的基础
impl fmt::Display for HumanDuration {
    // ↓ fmt 的参数是 Display 规定好的：f 是“格式化工具”，我们往里写字；写成功返回 Ok，失败返回 Err
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // ↓ as_secs 签名：fn as_secs(&self) -> u64，返回这段时长一共有多少秒
        //   self.0 就是包在里面的那个 Duration
        let secs = self.0.as_secs();
        if secs == 0 {
            // ↓ as_millis 签名：fn as_millis(&self) -> u128，返回这段时长一共有多少毫秒
            //   不到 1 秒的，写成“数字 + ms”
            write!(f, "{}ms", self.0.as_millis())
        } else if secs % 3600 == 0 {
            // 正好是整小时数：写成“数字 + h”
            write!(f, "{}h", secs / 3600)
        } else if secs % 60 == 0 {
            // 正好是整分钟数：写成“数字 + m”
            write!(f, "{}m", secs / 60)
        } else {
            // 其余情况：写成“数字 + s”
            write!(f, "{}s", secs)
        }
    }
}

// ↓ 手动实现 Serialize：把 HumanDuration 序列化成一个 JSON 字符串
//   泛型 S: Serializer 的意思是：S 可以是任何一种格式的序列化器（JSON、TOML、bincode……）
//   有了这个约束，这个函数对任何 Serializer 都能用
impl Serialize for HumanDuration {
    // ↓ serialize 签名：fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error>
    //   S::Ok / S::Error 是“关联类型”：trait 里留好的类型空位，具体是哪一种，由实现 Serializer 的那个类型来定
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // ↓ Serializer::serialize_str 签名：fn serialize_str(self, v: &str) -> Result<Self::Ok, Self::Error>
        //   把值当成一个字符串写进输出
        serializer.serialize_str(&self.to_string())
    }
}

// ↓ 手动实现 Deserialize<'de>：从 JSON 字符串反序列化出 HumanDuration
//   'de 这个生命周期跟输入数据连在一起——这里我们读完字符串马上就解析，
//   所以用一个自己拥有数据的 String（拥有型），不靠借用
impl<'de> Deserialize<'de> for HumanDuration {
    // ↓ deserialize 签名：fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error>
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // ↓ 先借用 serde 已经替 String 写好的 Deserialize 实现，把字符串读出来
        //   String::deserialize 签名：fn deserialize<D>(deserializer: D) -> Result<String, D::Error>
        //   末尾的 ? 表示：出错就把错误交给上层、离开函数；成功才继续往下走
        let s = String::deserialize(deserializer)?;
        // ↓ map_err 把我们的 String 错误，换成 serde 认的错误类型 D::Error
        //   serde::de::Error::custom 签名：fn custom<T: Display>(msg: T) -> Error，接收任何能显示成文字的内容
        HumanDuration::from_str(&s).map_err(serde::de::Error::custom)
    }
}

#[derive(Debug, Deserialize, Serialize)]
struct Config {
    timeout: HumanDuration,           // → 这个字段会自动用上面手动写的序列化逻辑
    retry_interval: HumanDuration,
}

fn main() {
    // r#"…"# 是“原始字符串”：引号里的内容原样使用，里面的双引号不用另外处理
    let json = r#"{ "timeout": "30s", "retry_interval": "5m" }"#;
    // ↓ 这里会触发自定义的 Deserialize，把 "30s" / "5m" 解析成 Duration
    let config: Config = serde_json::from_str(json).unwrap();

    // assert_eq!：两边不相等，程序就报错。这里检查 timeout 是 30 秒，retry_interval 是 300 秒
    assert_eq!(config.timeout.0, std::time::Duration::from_secs(30));
    assert_eq!(config.retry_interval.0, std::time::Duration::from_secs(300));

    // ↓ 这里会触发自定义的 Serialize，把 Duration 转回 "30s" / "5m" 这样的字符串
    let serialized = serde_json::to_string(&config).unwrap();
    // assert!：括号里的条件不成立，程序就报错。这里检查输出里含有 "30s"
    assert!(serialized.contains("30s"));
    println!("Config: {serialized}");
}
```

</details>

***
