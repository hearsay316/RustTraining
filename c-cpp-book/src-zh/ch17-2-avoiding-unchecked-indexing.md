## 避免不检查下标就直接取值 {#avoiding-unchecked-indexing}

> **你将学到什么：** 为什么在 Rust 里写 `vec[i]` 有危险（下标越界时程序会 panic），以及更安全的替代写法，比如 `.get()`、迭代器，还有给 `HashMap` 用的 `entry()` 接口。这些写法用明明白白的处理，代替了 C++ 的未定义行为。

先打个比方。

> **💡 生活比喻**
> 还是第 5 章那排储物柜：格子从 0 号开始编号，想拿东西得报格子的编号（下标）。假设柜子只有 0、1、2 号三格，你却想要 10 号格里的东西。
>
> - C++ 的 `vec[i]` 像一个不看编号就替你伸手去掏的柜子：明明没有 10 号格，它照样掏，掏出来的不知道是谁的东西，也没有人拦你。
> - Rust 的 `vec[i]` 像一个尽职的管理员：先看编号，发现超出了格子数（越界），当场亮起红灯、停下手里的事，这叫 panic。它不会乱掏东西，可你的程序也就此停住了。
> - Rust 的 `.get()` 像先问一句“有 10 号格吗？”：有，就把里面的东西给你看（`Some`）；没有，就老实回答“没有”（`None`），接下来怎么办由你决定。
>
> C++ 的 `map[key]` 还有一个怪毛病：好比你去查一本电话簿，要查的名字不在上面，它居然自己往簿子上添了一行，号码写成 0。
>
> 对应到程序里：储物柜是 `Vec`；格子编号是下标（index）；编号超出范围叫越界（out of bounds）；亮红灯停下是 panic；“有”和“没有”是 `Option` 盒子的两种情况，`Some` 和 `None`；电话簿是 C++ 的 `map`，和 Rust 的 `HashMap` 一样，都是拿键查值的表。

> **📖 名词解释**
> - **未定义行为（undefined behavior，简称 UB）**：第 1 章讲过。程序做了语言的规矩没有规定的事，接下来会发生什么谁也说不准：可能崩溃，可能悄悄算错，也可能看起来一切正常。
> - **panic**：程序运行的时候发现自己做了不允许的事（比如下标越界），于是报错并停下，不再往下跑。
> - **`.get()`**：`Vec`、切片这类类型自带的方法。你给它一个下标，它不直接给值，而是给你一个 `Option` 盒子：下标在范围内，就是 `Some`，里面装着那个元素的借用；越界了，就是 `None`。程序不会 panic。
> - **`entry()`**：`HashMap` 的一个接口。你报一个键，它告诉你这个键“已经有人用了”还是“还空着”，你可以就地下一步处理，比如 `entry(key).or_insert(默认值)`：有就拿出它的值，没有就先放进一个默认值。
> - **`operator[]`**：C++ 里 `[]` 这种写法的正式名字。`v[10]`、`m["missing"]` 都是在调用 `operator[]`。
> - **自动插入（auto-insert）**：上面说的那个怪毛病。用 `m[key]` 去查一个不存在的键，C++ 的 `std::map` 会悄悄往表里添上这个键，值是 0。

- 在 C++ 里，`vec[i]` 会带来未定义行为，`map[key]` 碰到不存在的键会自动插入一条。Rust 的 `[]` 遇到越界会 panic。
- **规矩**：用 `.get()` 代替 `[]`，除非你能*证明*这个下标是有效的。

### C++ → Rust 的对比
```cpp
// C++ —— 一声不响的未定义行为（UB），或者悄悄插入一条
std::vector<int> v = {1, 2, 3};
int x = v[10];        // 未定义行为（UB）！operator[] 不做边界检查

std::map<std::string, int> m;
int y = m["missing"]; // 悄悄插入了一个键，值是 0！
```

```rust
// Rust —— 更安全的替代写法
let v = vec![1, 2, 3];

// 坏写法：下标越界时会 panic
// let x = v[10];

// 好写法：返回 Option<&i32>
let x = v.get(10);              // None —— 不会 panic
let x = v.get(1).copied().unwrap_or(0);  // 得到 2；取不到就是 0
```

两边的代码很像，结果却不一样。C++ 那边，出了事一声不响：`v[10]` 读到了范围以外的地方，这是未定义行为；`m["missing"]` 悄悄往表里添了一条。Rust 这边，`v[10]` 越界会 panic，所以例子里把它注释掉，只当反面教材；换成 `v.get(10)`，得到的是 `None`，程序不会停，接下来怎么办由你决定。

> **📖 名词解释**
> - **`Option<&i32>`**：一个盒子，里面要么装着一个 `i32` 整数的借用（`&` 表示借来用，第 7 章讲过），要么什么都没装（`None`）。
> - **`.copied()`**：盒子里装的是借来的东西时，用它把东西复制一份出来。`Option<&i32>` 经过它，变成 `Option<i32>`。
> - **`.unwrap_or(备用值)`**：盒子里有东西就拿出来，没有就用你给的那个值顶上。这个“顶上去的值”叫备用值（fallback）。
> - **`vec![1, 2, 3]`**：造一个 `Vec`，里面依次装着 1、2、3。它对应 C++ 的 `std::vector<int> v = {1, 2, 3};`。

### 真实例子：正式项目的 Rust 代码里，安全地解析字节
```rust
// 例子：diagnostics.rs
// 解析一条二进制的 SEL 记录 —— 缓冲区可能比预期的短
let sensor_num = bytes.get(7).copied().unwrap_or(0);
let ppin = cpu_ppin.get(i).map(|s| s.as_str()).unwrap_or("");
```

> **📖 名词解释**
> - **字节（byte）和二进制（binary）**：字节是计算机里存数据的小格子，每格装一个数。一串字节叫二进制数据，它不是给人读的文字，得按事先约定的格式一格一格地读出来。
> - **`.as_str()`**：把 `String`（归你自己所有的文字）变成 `&str`（借来的文字）。
> - **`""`**：空字符串，一个字符都没有的文字。这里拿它当备用值。

### 真实例子：用 `.and_then()` 把两次安全查找串起来
```rust
// 例子：profile.rs —— 查两次：先查 HashMap，再查 Vec
pub fn get_processor(&self, location: &str) -> Option<&Processor> {
    self.processor_by_location
        .get(location)                              // HashMap → Option<&usize>
        .and_then(|&idx| self.processors.get(idx))   // Vec → Option<&Processor>
}
// 两次查找都返回 Option —— 不会 panic，也没有未定义行为（UB）
```

这是一个“查两次”的典型写法：先拿 `location` 在 `HashMap` 里查到一个下标，再拿这个下标去 `Vec` 里查。两次都可能落空，所以两次都返回 `Option`。`.and_then()` 的意思是“上一步有结果，才拿它去做下一步”，任何一步落空，整个结果就是 `None`，不会 panic。

### 真实例子：安全地在 JSON 里逐层查找
```rust
// 例子：framework.rs —— 每一个 JSON 键都返回 Option
let manufacturer = product_fru
    .get("Manufacturer")            // Option<&Value>
    .and_then(|v| v.as_str())       // Option<&str>
    .unwrap_or(UNKNOWN_VALUE)       // &str（安全的备用值）
    .to_string();
```
对比一下 C++ 的写法：`json["SystemInfo"]["ProductFru"]["Manufacturer"]` —— 中间任何一个键不存在，都会抛出异常 `nlohmann::json::out_of_range`。Rust 这边每取一个键都得到一个 `Option`，最后由 `.unwrap_or(UNKNOWN_VALUE)` 给一个备用值。`UNKNOWN_VALUE` 是一个常量的名字，它的值是一段事先定好的文字。

### 什么时候用 `[]` 是可以的
- **先做过边界检查**：`if i < v.len() { v[i] }`
- **在测试里**：测试要的就是 panic 这个结果的时候
- **下标是写死的常数**：`let first = v[0];`，前面紧跟一句 `assert!(!v.is_empty());`

第三条里，`assert!(!v.is_empty());` 是先确认 `v` 不是空的（`assert!` 检查一个条件，不成立就 panic）。有了这句话，下一行的 `v[0]` 就一定有效。

----

## 用 `unwrap_or` 安全地取值 {#safe-value-extraction-with-unwrap_or}

- `unwrap()` 碰到 `None` 或 `Err` 会 panic。在正式项目的代码里，请优先用安全的替代写法。

先打个比方。

> **💡 生活比喻**
> 你托人去买一样东西。对方交回一个盒子：买到了，盒子里就是你要的东西；没买到，盒子是空的。
>
> - `unwrap()` 是闭着眼睛往盒子里抓：有东西最好；盒子是空的，你当场大发脾气，后面的事全都停摆（panic）。
> - `unwrap_or(备用的)` 是看一眼：空了，就用你随身带的那件备用的顶上。
> - `unwrap_or_else(临时办法)` 是：空了，才照你交代的办法现去弄一件来。办法做起来费工夫时，这样才不白费劲。
> - `unwrap_or_default()` 是：空了，就用这类东西的“标准默认款”顶上。
> - `expect("一句话")` 还是闭着眼睛抓，只是发脾气的时候会把你写的那句话喊出来，让人知道是哪一步出的事。
>
> 对应到程序里：盒子是 `Option`（`Some` / `None`）或 `Result`（`Ok` / `Err`）；随身带的备用东西是传给 `unwrap_or` 的值；临时办法是传给 `unwrap_or_else` 的闭包；“标准默认款”是 `Default` 给出的默认值。

### unwrap 一族
| **方法** | **遇到 None/Err 时** | **什么时候用** |
|-----------|------------------------|-------------|
| `.unwrap()` | **panic** | 只在测试里，或者能证明它绝不会失败的时候 |
| `.expect("msg")` | panic，并喊出你写的那句话 | 确实有理由让它 panic 的时候，顺便写明原因 |
| `.unwrap_or(default)` | 返回 `default` | 你手头有一个现成的、便宜的备用值 |
| `.unwrap_or_else(\|\| expr)` | 调用闭包 | 备用值算起来很费工夫的时候 |
| `.unwrap_or_default()` | 返回 `Default::default()` | 这种类型实现了 `Default` |

> **📖 名词解释**
> - **绝不会失败（infallible）**：不管发生什么都一定能成功。比如你自己刚造好一个 `Some(5)`，再去拿它的值，就绝不会失败。
> - **`|| expr`**：一个闭包的写法。两条竖线中间是参数，这里用不着参数，所以是空的；`expr` 是“临时算出一个备用值”的那段代码。
> - **`Default` trait**：一张能力清单，上面只有一件事：“给出这种类型最普通的那一个默认值”。比如整数的默认值是 0，字符串的默认值是空串。`Default::default()` 就是“取出这个默认值”。

### 真实例子：解析时配上安全的默认值
```rust
// 例子：peripherals.rs
// 正则表达式的捕获组可能匹配不上 —— 准备好安全的备用值
let bus_hex = caps.get(1).map(|m| m.as_str()).unwrap_or("00");
let fw_status = caps.get(5).map(|m| m.as_str()).unwrap_or("0x0");
let bus = u8::from_str_radix(bus_hex, 16).unwrap_or(0);
```

> **📖 名词解释**
> - **正则表达式（regex）和捕获组（capture group）**：正则表达式是一种“按样子找文字”的规则。规则里用括号括起来的部分叫捕获组，匹配成功以后可以按编号取出来：`caps.get(1)` 是第 1 组，`caps.get(5)` 是第 5 组。这一组没匹配上，取出来就是 `None`，所以这里每一步都配了备用值。
> - **`u8::from_str_radix(bus_hex, 16)`**：把一段文字按十六进制读成一个 `u8`（0 到 255 的整数）。括号里的 `16` 就是“按十六进制”的意思。读不出来，就用后面的 `.unwrap_or(0)` 顶上 0。

### 真实例子：用 `unwrap_or_else` 返回备用的结构体
```rust
// 例子：framework.rs
// 整个函数把逻辑包在一个返回 Option 的闭包里；
// 只要有一步失败，就返回一个默认的结构体：
(|| -> Option<BaseboardFru> {
    let content = std::fs::read_to_string(path).ok()?;
    let json: serde_json::Value = serde_json::from_str(&content).ok()?;
    // ……用 .get()? 一路串下去，把各个字段取出来
    Some(baseboard_fru)
})()
.unwrap_or_else(|| BaseboardFru {
    manufacturer: String::new(),
    model: String::new(),
    product_part_number: String::new(),
    serial_number: String::new(),
    asset_tag: String::new(),
})
```

> **📖 名词解释**
> - **结构体（struct）**：第 5 章讲过。把几样相关的数据打包在一起的一种类型。这里的 `BaseboardFru` 就是一个结构体，里面是厂商、型号、产品编号、序列号、资产标签这五个文字字段。
> - **`(闭包)()`**：先写一个闭包，后面紧跟一对括号 `()`，意思是“现在就调用它”。所以这个例子是：把所有步骤写进一个闭包，立刻调用；闭包交回来的是一个 `Option`，最后交给 `.unwrap_or_else(...)` 处理。
> - **`.ok()`**：把 `Result` 变成 `Option`：成功了是 `Some`，出错了变成 `None`，错误本身不再保留。
> - **`?`**：第 9 章讲过，意思是“这里没成功，就别往下做了，直接把失败交回去”。带 `?` 的那一句得到 `None` 时，整个闭包立刻返回 `None`。
> - **`serde_json::Value`**：`serde_json` 里表示“任意一个 JSON 值”的类型。

### 真实例子：配置反序列化时用 `unwrap_or_default`
```rust
// 例子：framework.rs
// JSON 配置解析失败时，退回 Default 给出的默认值 —— 程序不会崩溃
Ok(json) => serde_json::from_str(&json).unwrap_or_default(),
```
C++ 里对应的写法是：用 `try/catch` 把 `nlohmann::json::parse()` 包起来，并且在 catch 那一块里手写代码，造出一个默认的对象。

> **📖 名词解释**
> - **反序列化（deserialize）**：把文字（这里是 JSON）拆开，还原成程序里的数据。反过来，把数据打包成文字叫序列化（serialize）。
> - **配置（config）**：程序的设置，通常存在一个文件里，程序启动时读进来。
> - **`try/catch`**：C++ 处理异常的写法。`try` 后面跟着“试着执行”的代码，`catch` 负责接住抛出来的异常。

----

## 函数式的变换：`map`、`map_err`、`find_map` {#functional-transforms-map-map_err-find_map}

- 这些是 `Option` 和 `Result` 上的方法。它们让你不用把值从盒子里取出来，就能变换盒子里的值；还能把一层套一层的 `if/else`，换成一条直着排下来的链。

先打个比方。

> **💡 生活比喻**
> 还是那个盒子。这一回你不打开它，只在外面贴便条：
>
> - `map`：“里面要是有东西，就帮我加工一下再放回去。”
> - `map_err`：“里面要是一个错误，就换一种说法再放回去。”
> - `filter`：“里面的东西要是不合格，就把盒子倒空。”
> - `and_then`：“里面要是有东西，才拿它去做下一步。”
> - `find_map`：站在传送带旁边，一边看一边挑，碰到第一个合格的就当场加工，然后收工。
> - `.ok()?`：“是个错误就别往下走了，交回一个空盒子。”
>
> 盒子是空的，或者情况对不上，便条就不起作用，盒子原样往下传。
>
> 对应到程序里：盒子是 `Option` 或 `Result`；便条是你交给这些方法的小函数（闭包）；传送带是迭代器。

### 速查表
| **方法** | **用在谁身上** | **做什么** | **C++ 里对应的写法** |
|-----------|-------|---------|-------------------|
| `.map(\|v\| ...)` | `Option` / `Result` | 变换 `Some`/`Ok` 里的值 | `if (opt) { *opt = transform(*opt); }` |
| `.map_err(\|e\| ...)` | `Result` | 变换 `Err` 里的值 | 给 catch 部分补上说明 |
| `.and_then(\|v\| ...)` | `Option` / `Result` | 把会返回 `Option`/`Result` 的操作串起来 | 一层套一层的 if 检查 |
| `.find_map(\|v\| ...)` | Iterator | 一趟做完 `find` + `map` | 带 `if + break` 的循环 |
| `.filter(\|v\| ...)` | `Option` / Iterator | 只留下符合条件的值 | `if (!predicate) return nullopt;` |
| `.ok()?` | `Result` | 把 `Result → Option`，并把 `None` 传出去 | `if (result.has_error()) return nullopt;` |

> **📖 名词解释**
> - **闭包（closure）**：第 12 章讲过。一个可以存起来、以后再调用的小函数。`|v| ...` 是它的写法：两条竖线中间是参数 `v`，后面是要做的事。
> - **谓词（predicate）**：一个回答“是”或“不是”的小函数。`filter` 用它来判断一个值留不留。
> - **`std::optional` 和 `nullopt`**：C++ 里和 `Option` 很像的东西。`std::optional` 是一个“可能有、也可能没有”的盒子，`nullopt` 表示“盒子是空的”。表里的 `opt` 就是这样一个盒子，`if (opt)` 是在问“里面有东西吗”。
> - **`?` 运算符**：写在一句的末尾，意思是“这里是空的或者出了错，就别往下做了，直接把它交给上一层”。`.ok()?` 是先用 `.ok()` 把 `Result` 变成 `Option`（出错了就变成 `None`），再用 `?` 把这个 `None` 传出去。

### 真实例子：用 `.and_then()` 链逐层取 JSON 字段
```rust
// 例子：framework.rs —— 查序列号，带备用方案
let sys_info = json.get("SystemInfo")?;

// 先试 BaseboardFru.BoardSerialNumber
if let Some(serial) = sys_info
    .get("BaseboardFru")
    .and_then(|b| b.get("BoardSerialNumber"))
    .and_then(|v| v.as_str())
    .filter(valid_serial)     // 只接受非空的、有效的序列号
{
    return Some(serial.to_string());
}

// 找不到就退一步，再试 BoardFru.SerialNumber
sys_info
    .get("BoardFru")
    .and_then(|b| b.get("SerialNumber"))
    .and_then(|v| v.as_str())
    .filter(valid_serial)
    .map(|s| s.to_string())   // 只有是 Some 的时候，才把 &str 转成 String
```
换到 C++，这就成了一座“金字塔”：`if (json.contains("BaseboardFru")) { if (json["BaseboardFru"].contains("BoardSerialNumber")) { ... } }`，一层 `if` 里再套一层 `if`，越往下缩进越深。

> **📖 名词解释**
> - **序列号（serial number）**：产品出厂时给的唯一编号，像人的身份证号。代码里的 `BaseboardFru`、`BoardFru` 是 JSON 里两个对象的名字。
> - **`&str` 和 `String`**：都是文字。`&str` 是借来的一段文字，`String` 是归你自己所有的文字。

### 真实例子：`find_map` —— 一趟同时查找和变换
```rust
// 例子：context.rs —— 找出传感器和所有者都对得上的 SDR 记录
pub fn find_for_event(&self, sensor_number: u8, owner_id: u8) -> Option<&SdrRecord> {
    self.by_sensor.get(&sensor_number).and_then(|indices| {
        indices.iter().find_map(|&i| {
            let record = &self.records[i];
            if record.sensor_owner_id() == Some(owner_id) {
                Some(record)
            } else {
                None
            }
        })
    })
}
```
`find_map` 是把 `find` 和 `map` 合成了一件事：走到第一个符合条件的地方就停下，并且当场把它变换一下。C++ 里对应的是一个带 `if` + `break` 的 `for` 循环。这里的 SDR 记录，是这个项目里记传感器信息用的一种记录，名字不用深究。

### 真实例子：用 `map_err` 给错误补充说明
```rust
// 例子：main.rs —— 把错误往外传之前，先给它补充说明
let json_str = serde_json::to_string_pretty(&config)
    .map_err(|e| format!("Failed to serialize config: {}", e))?;
```
它把一个 `serde_json::Error` 变成一个说明清楚的 `String` 错误，里面写明了是*什么事*失败了。代码里那句 `"Failed to serialize config: {}"` 的意思是“序列化配置失败”，大括号的位置会填上原来的错误。

----

## 处理 JSON：从 `nlohmann::json` 到 `serde` {#json-handling-nlohmannjson--serde}

- C++ 团队通常用 `nlohmann::json` 来解析 JSON。Rust 用的是 **serde** + **serde_json** —— 它们更强大，因为 JSON 的格式（schema）是*写在类型系统里*的。

先打个比方。

> **💡 生活比喻**
> 一张填好的登记表（JSON 文本），要把它变成本子上的记录（程序里的数据），有两种办法。
>
> C++ 的 `nlohmann::json` 像拿着表格一栏一栏手工抄：先找“LogicalID”这一栏，找到了就抄下来；再看“SDRSensorIdHexes”这一栏在不在，不在就空着。每一栏都得亲手写一遍“找栏、抄写”，而且都要等到程序跑起来才做。
>
> Rust 的 serde 像先印好一张模板（结构体）：模板上印着每一栏叫什么名字、该填哪种东西。往模板里一倒，表格自动对号入座。模板上印着的栏名，编译器都看得见：你写代码时把栏名写错了，程序还没跑，编译器就会报错。
>
> 对应到程序里：登记表是 JSON 文本；模板是带 `#[derive(...)]` 的结构体；“栏名和类型印在模板上”，就是格式（schema）写在类型里；“一栏一栏手工抄”是运行时才做的事，“模板事先印好”是编译期就定好的事。

> **📖 名词解释**
> - **JSON**：一种用大括号和引号写数据的文本格式。花括号里是“键: 值”一对一对的内容；值可以是文字（用引号包着）、数字、`true` 或 `false`，也可以是用方括号包起来的一串东西。
> - **解析（parse）**：把一段文字按规则读懂，变成程序里的数据。
> - **`nlohmann::json`**：C++ 里一个专门读写 JSON 的库。
> - **`serde` 和 `serde_json`**：Rust 里两个配合着用的 crate（包）。`serde` 管数据怎样打包、怎样拆包的规矩，`serde_json` 管 JSON 这种具体格式。
> - **类型系统（type system）**：一门语言里所有的类型，以及它们之间怎么配合的规矩。
> - **编译期和运行时**：编译期是程序还没跑、编译器在检查代码的时候，像做饭前看菜谱；运行时是程序真正跑起来的时候，像开火炒菜。

### C++（用 nlohmann）和 Rust（用 serde）的对比

```cpp
// C++ 用 nlohmann::json —— 程序运行时才逐个字段去取
#include <nlohmann/json.hpp>
using json = nlohmann::json;

struct Fan {
    std::string logical_id;
    std::vector<std::string> sensor_ids;
};

Fan parse_fan(const json& j) {
    Fan f;
    f.logical_id = j.at("LogicalID").get<std::string>();    // 字段不存在就抛出异常
    if (j.contains("SDRSensorIdHexes")) {                   // 手动处理默认值
        f.sensor_ids = j["SDRSensorIdHexes"].get<std::vector<std::string>>();
    }
    return f;
}
```

```rust
// Rust 用 serde —— 格式在编译时就定好，字段自动对应
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fan {
    pub logical_id: String,
    #[serde(rename = "SDRSensorIdHexes", default)]  // JSON 的键 → Rust 的字段
    pub sensor_ids: Vec<String>,                     // 缺了 → 得到空的 Vec
    #[serde(default)]
    pub sensor_names: Vec<String>,                   // 缺了 → 得到空的 Vec
}

// 一行就顶替了上面整个解析函数：
let fan: Fan = serde_json::from_str(json_str)?;
```

> **📖 名词解释**
> - **`j.at("LogicalID")` 和 `j.contains(...)`**：`nlohmann::json` 的两个用法。`at` 按键取值，键不存在就抛出异常；`contains` 查一查某个键在不在。
> - **`.get<std::string>()`**：把取到的值转成尖括号里写的那种类型。
> - **抛出异常（throw）**：C++ 报告错误的办法之一。把错误“抛”出来，由外面的 `try/catch` 接住。
> - **`#[derive(...)]`**：派生（derive），前面讲过。让编译器自动写出括号里那些 trait 的实现。这里的 `Serialize`（打包，也就是序列化）和 `Deserialize`（拆包，也就是反序列化）都来自 `serde`。
> - **`#[serde(...)]`**：写在字段上、专门给 serde 看的小标注，叫属性（attribute）。

### 常用的 serde 属性（真实例子来自正式项目的 Rust 代码）

| **属性** | **用途** | **C++ 里对应的写法** |
|--------------|------------|--------------------|
| `#[serde(default)]` | 字段缺失时，用 `Default::default()` | `if (j.contains(key)) { ... } else { default; }` |
| `#[serde(rename = "Key")]` | 把 JSON 的键名对应到 Rust 的字段名 | 手写 `j.at("Key")` 去取 |
| `#[serde(flatten)]` | 把不认识的键都收进 `HashMap` | `for (auto& [k,v] : j.items()) { ... }` |
| `#[serde(skip)]` | 不序列化、也不反序列化这个字段 | 不把它存进 JSON |
| `#[serde(tag = "type")]` | 内部带标签的枚举（用一个“区分字段”说明是哪一种） | `if (j["type"] == "gpu") { ... }` |

表里说的区分字段（discriminator），是 JSON 里专门用来说明“这一条是哪一种”的那个字段，像快递单上“包裹类型”那一栏。

### 真实例子：完整的配置结构体
```rust
// 例子：diag.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagConfig {
    pub sku: SkuConfig,
    #[serde(default)]
    pub level: DiagLevel,            // 缺了 → DiagLevel::default()
    #[serde(default)]
    pub modules: ModuleConfig,       // 缺了 → ModuleConfig::default()
    #[serde(default)]
    pub output_dir: String,          // 缺了 → ""
    #[serde(default, flatten)]
    pub options: HashMap<String, serde_json::Value>,  // 把不认识的键都收进来
}

// 加载只要 3 行（用 nlohmann 的 C++ 写法大约要 20 行以上）：
let content = std::fs::read_to_string(path)?;
let config: DiagConfig = serde_json::from_str(&content)?;
Ok(config)
```

### 用 `#[serde(tag = "type")]` 反序列化枚举
```rust
// 例子：components.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]                   // JSON：{"type": "Gpu", "product": ...}
pub enum PcieDeviceKind {
    Gpu { product: GpuProduct, manufacturer: GpuManufacturer },
    Nic { product: NicProduct, manufacturer: NicManufacturer },
    NvmeDrive { drive_type: StorageDriveType, capacity_gb: u32 },
    // ……还有 9 个变体
}
// serde 自动按 "type" 字段分流 —— 不用手写 if/else 链
```
C++ 里对应的写法是：`if (j["type"] == "Gpu") { parse_gpu(j); } else if (j["type"] == "Nic") { parse_nic(j); } ...`

枚举里的 `Gpu`、`Nic`、`NvmeDrive` 是三种设备：显卡、网卡、NVMe 固态硬盘。

# 练习：用 serde 反序列化 JSON

先自己动手写一写，再展开看答案。

- 定义一个 `ServerConfig` 结构体，要求它能从下面这段 JSON 反序列化出来：
```json
{
    "hostname": "diag-node-01",
    "port": 8080,
    "debug": true,
    "modules": ["accel_diag", "nic_diag", "cpu_diag"]
}
```
- 用 `#[derive(Deserialize)]` 和 `serde_json::from_str()` 把它解析出来
- 给 `debug` 加上 `#[serde(default)]`，这样这个字段缺失时，它默认是 `false`
- **加分题**：加一个 `enum DiagLevel { Quick, Full, Extended }` 这样的枚举字段，带上 `#[serde(default)]`，默认是 `Quick`

**起步代码**（需要先运行 `cargo add serde --features derive` 和 `cargo add serde_json`）：
```rust
use serde::Deserialize;

// TODO：定义 DiagLevel 枚举，并实现 Default

// TODO：定义 ServerConfig 结构体，带上 serde 属性

fn main() {
    let json_input = r#"{
        "hostname": "diag-node-01",
        "port": 8080,
        "debug": true,
        "modules": ["accel_diag", "nic_diag", "cpu_diag"]
    }"#;

    // TODO：反序列化，并把配置打印出来
    // TODO：试一试解析一段缺少 "debug" 字段的 JSON —— 确认它默认变成 false
}
```

> **📖 名词解释**
> - **`cargo add`**：让 Cargo 管家把一个 crate 加进项目依赖的命令。`--features derive` 是顺手打开 serde 的一项附加功能（叫 feature）。有了它，才能用 `#[derive(Deserialize)]`。
> - **`u16` 和 `bool`**：`u16` 是 0 到 65535 的整数；`bool` 只有 `true` 和 `false` 两个值。

<details><summary>参考答案（点击展开）</summary>

```rust
use serde::Deserialize;

#[derive(Debug, Deserialize, Default)]
enum DiagLevel {
    #[default]
    Quick,
    Full,
    Extended,
}

#[derive(Debug, Deserialize)]
struct ServerConfig {
    hostname: String,
    port: u16,
    #[serde(default)]       // 缺失时默认是 false
    debug: bool,
    modules: Vec<String>,
    #[serde(default)]       // 缺失时默认是 DiagLevel::Quick
    level: DiagLevel,
}

fn main() {
    let json_input = r#"{
        "hostname": "diag-node-01",
        "port": 8080,
        "debug": true,
        "modules": ["accel_diag", "nic_diag", "cpu_diag"]
    }"#;

    let config: ServerConfig = serde_json::from_str(json_input)
        .expect("Failed to parse JSON");
    println!("{config:#?}");

    // 测试缺少可选字段的情况
    let minimal = r#"{
        "hostname": "node-02",
        "port": 9090,
        "modules": []
    }"#;
    let config2: ServerConfig = serde_json::from_str(minimal)
        .expect("Failed to parse minimal JSON");
    println!("debug (default): {}", config2.debug);    // false
    println!("level (default): {:?}", config2.level);  // Quick
}
// 输出：
// ServerConfig {
//     hostname: "diag-node-01",
//     port: 8080,
//     debug: true,
//     modules: ["accel_diag", "nic_diag", "cpu_diag"],
//     level: Quick,
// }
// debug (default): false
// level (default): Quick
```

答案里有几处要说明一下：

- `#[derive(Debug, Deserialize, Default)]` 里的 `Default`，再加上 `Quick` 头上的 `#[default]`，是在说：`DiagLevel` 有默认值，默认就是 `Quick`。所以 `level` 字段缺失时，用的是 `Quick`。
- `println!("{config:#?}")` 里的 `{:#?}` 表示“把结构体按带缩进的样子打印出来，方便人看”。
- 代码里两句英文提示 `"Failed to parse JSON"` 和 `"Failed to parse minimal JSON"`，意思是“解析 JSON 失败”和“解析最简的 JSON 失败”。
- 程序最后用注释列出了输出，照原样留着英文。`debug (default): false` 的意思是“`debug` 缺失时的默认值是 false”；`level (default): Quick` 的意思是“`level` 缺失时的默认值是 Quick”。

</details>

----
