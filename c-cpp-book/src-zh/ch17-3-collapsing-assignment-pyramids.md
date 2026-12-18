## 用闭包把“赋值金字塔”压平 {#collapsing-assignment-pyramids-with-closures}

> **你将学到什么：** 怎样用 Rust 基于表达式的语法（expression-based syntax，意思是 `if`/`else` 这样的一段代码本身也能算出一个值）和闭包，把 C++ 里层层嵌套的 `if/else` 校验链压平，变成干干净净、一条直线往下走的代码。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **赋值金字塔（assignment pyramid）**：给变量赋值时，条件一层套一层，代码一步一步往右缩，形状像一座金字塔。这种代码又深又难读，所以英文里还把它叫作“厄运金字塔”（pyramid of doom）。
> - **表达式（expression）**：会算出一个值的一段代码（第 4 章讲过）。比如 `1 + 2` 算出 `3`。在 Rust 里，`if`/`else` 整体也算一个表达式：它会“算出”选中的那个分支里的值。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量（第 12 章讲过）。
> - **校验（validation）**：检查数据合不合要求。
> - **备用值（fallback value）**：想要的东西拿不到时，顶上去用的那个值。
> - **嵌套（nesting）**：一层套一层，比如 `if` 里面再写一个 `if`。

- 在 C++ 里，给变量赋值常常要写一串横跨好几个花括号块的 `if/else`；牵涉到校验或者备用值逻辑的时候更是这样。Rust 基于表达式的语法和闭包能把它们压平，变成又平又直、一条直线往下走的代码。

> **💡 生活比喻**
> 礼物盒里还套着小盒子：要拿到最里面的礼物，得先打开外面的大盒子，再打开里面的盒子，再打开更里面的那一个……每多套一层，手就得多伸进去一层。条件一层套一层的代码也是这样：`if` 里面再写 `if`，再写 `if`，每一层都比上一层往右缩一格，看上去像一座金字塔。这就是赋值金字塔。
>
> 压平它的办法，是把“一层层打开”改写成一张从上往下排的清单：“打开第一层；打开第二层；取出礼物。”一步一行。哪一步做不成，就在那一步停下，给出事先准备好的备用结果。
>
> 对应到程序里：一层层套着的盒子是嵌套的条件；从上往下排的清单，是线性（linear）的代码，又平又直，不再一层套一层；“做不成就停下”是提前退出；“事先准备好的备用结果”是备用值。

### 写法 1：用 `if` 表达式给元组赋值

> **💡 生活比喻**
> 在自动售货机买套餐：按下哪个按钮，就掉下来一整份套餐——饮料、薯条、汉堡一起到手，不会出现“只掉了薯条、汉堡卡在机器里”的情况。
>
> 对应到程序里：售货机是整个 `if`/`else` 表达式；按钮是条件；掉下来的一份套餐，是它算出的元组（tuple，把几个值按顺序捆成的一份，第 5 章讲过），里面装着三个值；`let (fault_code, der_marker, recommended_action) = ...` 是伸手把这三样分别拿给三个变量。

两段代码做的是同一件事：根据两个条件（`is_c44ad` 成不成立，以及 `error.is_hardware_error()`，也就是是不是硬件错误），定下三个值。三个值是：故障码 `fault_code`（一个数）、标记 `der_marker`（一段文字），还有要采取的动作（一段文字）。

```cpp
// C++ —— 给三个变量赋值，得写一串横跨好几个花括号块的 if/else
uint32_t fault_code;
const char* der_marker;
const char* action;
if (is_c44ad) {
    fault_code = 32709; der_marker = "CSI_WARN"; action = "No action";
} else if (error.is_hardware_error()) {
    fault_code = 67956; der_marker = "CSI_ERR"; action = "Replace GPU";
} else {
    fault_code = 32709; der_marker = "CSI_WARN"; action = "No action";
}
```

```rust
// Rust 的等价写法：accel_fieldiag.rs
// 一个表达式，一次把三个值都赋好：
let (fault_code, der_marker, recommended_action) = if is_c44ad {
    (32709u32, "CSI_WARN", "No action")
} else if error.is_hardware_error() {
    (67956u32, "CSI_ERR", "Replace GPU")
} else {
    (32709u32, "CSI_WARN", "No action")
};
```

两段代码的差别，在于“三个变量的值从哪里来”。

- C++ 的 `if`/`else` 只是语句，不能直接放在等号右边当值用。所以只能先声明三个变量，相当于先摆上三个空盒子；再在每个分支里各赋值一次，三个分支就要写三遍。
- Rust 的 `if`/`else` 是表达式，整体会算出一个值：选中的分支交出一个元组，比如 `(32709u32, "CSI_WARN", "No action")`。`let (fault_code, der_marker, recommended_action) = ...` 把这个元组当场拆开，三个变量一步到位、一起绑定。数字后面的 `u32` 是在说明“这个数是 `u32` 类型”，也就是 32 位的无符号整数，和 C++ 的 `uint32_t` 一样。

末尾的分号别漏掉：在这里，整段 `if`/`else` 是 `let` 语句的一部分，语句要以分号结尾。

### 写法 2：用 IIFE（立即调用函数表达式）压平可能失败的嵌套链

> **📖 名词解释**
> - **IIFE（Immediately Invoked Function Expression，立即调用函数表达式）**：写完一个函数，不留给以后调用，而是在它后面紧跟一对括号 `()`，当场就调用它。
> - **JSON**：一种用大括号、引号来写数据的文本格式。JSON 数据是一层套一层的，要找某个值，常常得一层一层往里走。
> - **可能失败的（fallible）**：这一步有可能做不成，比如文件读不到、数据里没有要找的那一项。
> - **`?` 运算符**：第 9 章讲过。写在一个可能失败（或者可能是 `None`）的步骤后面，意思是“这一步没成功就到此为止，立刻从当前这个函数或闭包里退出去，把失败交给外面”。
> - **`.ok()`**：把 `Result` 盒子换成 `Option` 盒子：`Ok(值)` 变成 `Some(值)`，`Err` 变成 `None`（错误信息不要了）。

```cpp
// C++ —— 在 JSON 里一层层往下找数据，写成了“厄运金字塔”
std::string get_part_number(const nlohmann::json& root) {
    if (root.contains("SystemInfo")) {
        auto& sys = root["SystemInfo"];
        if (sys.contains("BaseboardFru")) {
            auto& bb = sys["BaseboardFru"];
            if (bb.contains("ProductPartNumber")) {
                return bb["ProductPartNumber"].get<std::string>();
            }
        }
    }
    return "UNKNOWN";
}
```

```rust
// Rust 的等价写法：framework.rs
// 闭包 + ? 运算符把金字塔压成一条直线：
let part_number = (|| -> Option<String> {
    let path = self.args.sysinfo.as_ref()?;
    let content = std::fs::read_to_string(path).ok()?;
    let json: serde_json::Value = serde_json::from_str(&content).ok()?;
    let ppn = json
        .get("SystemInfo")?
        .get("BaseboardFru")?
        .get("ProductPartNumber")?
        .as_str()?;
    Some(ppn.to_string())
})()
.unwrap_or_else(|| "UNKNOWN".to_string());
```

C++ 的函数 `get_part_number` 要在一段 JSON 数据里找出产品料号（part number）。它的做法是三层“有才进去”：最外层有 `"SystemInfo"`，就取出来；它里面有 `"BaseboardFru"`，再取出来；最里面有 `"ProductPartNumber"`，就把它当字符串交出去。三层里任何一层没有，都只能交出 `"UNKNOWN"`。这里的 `nlohmann::json` 是 C++ 里处理 JSON 的一个库。

这个闭包圈出了一块返回 `Option<String>` 的作用域（scope）：在里面，任何一步出了问题，`?` 都能让它当场提前退出。`.unwrap_or_else()` 只在最后写一次，就提供了备用值。

> **💡 生活比喻**
> 闭包像一间临时借来的工作间，`?` 是它的后门。你在里面照着清单一步一步找，任何一步找不到，都可以从后门直接出去，不用沿原路一层一层退回来。出了后门，门口有人问“找到了吗”，没找到就统一回答 `"UNKNOWN"`（“不知道”）。
>
> 对应到程序里：工作间是这个闭包；后门是 `?` 带来的提前退出；“没找到就统一回答”，是 `.unwrap_or_else(...)` 给出的备用值。

Rust 版比 C++ 版还多做了两步（先把文件读进来，再解析成 JSON），却写成了一条直线。它是这样做到的：

- `(|| -> Option<String> { ... })` 是一个闭包。`||` 表示它没有参数；`-> Option<String>` 说明它会交出一个 `Option<String>`，也就是“可能有、也可能没有”的字符串盒子。
- `?` 只能用在返回 `Option` 或者 `Result` 的函数、闭包里。这里当场写一个返回 `Option<String>` 的闭包，就是为了有一个能用 `?` 的地方：里面任何一步得到 `None`，整个闭包立刻交出 `None`，后面的步骤全部跳过。
- 闭包里带 `?` 的四行，各管一步：拿到路径 `path`；读文件，得到一段文字；把文字解析成 JSON；再三层往下找到料号，并确认它是一段文字。其中两个 `.ok()` 先把“成功或失败”的 `Result` 换成“有或没有”的 `Option`，好让 `?` 统一按 `None` 处理。
- 末尾紧跟在 `}` 后面的 `()`，意思是“现在就调用这个闭包”。写完立刻调用，这就是 IIFE。
- 闭包算出来的是一个 `Option<String>`，再交给 `.unwrap_or_else(...)`：盒子里有字符串，就用它；是 `None`，才调用后面的闭包，得到备用值 `"UNKNOWN".to_string()`。

### 写法 3：用迭代器链代替“手写循环 + `push_back`”

> **💡 生活比喻**
> C++ 的写法像自己动手装箱：先搬来一个空的大箱子（`gpu_info`），每拿到一块 GPU 的信息，就在桌上临时摆一个小盒（`bdfs`），把东西一样样放好，再整包塞进大箱子（`push_back`）。Rust 的写法像一条传送带：GPU 的信息一份一份送上来（`.values()`），每一份都在加工台上照同一套步骤加工（`.map`），最后在传送带尽头直接装进箱子（`.collect`）。
>
> 对应到程序里：传送带是迭代器（iterator，第 12 章讲过）；加工台是传给 `.map` 的闭包；尽头的大箱子是 `.collect` 收出来的 `Vec`。

> **📖 名词解释**
> - **迭代器链（iterator chain）**：把几个迭代器方法用点号一个接一个串起来，前一步交出的元素直接喂给后一步。
> - **`push_back`**：C++ 的向量（`std::vector`，能装很多个元素的列表，对应 Rust 的 `Vec`）的方法，意思是“往末尾添一个元素”。
> - **`value_or(...)`**：C++ 里 `std::optional` 的方法。`std::optional` 是“可能有、也可能没有”的盒子，对应 Rust 的 `Option`；`value_or` 的意思是“里面有值就用它，没有就用括号里的备用值”，相当于 Rust 的 `unwrap_or`。
> - **中间变量（intermediate variable）**：算到一半先暂存一下的变量，比如 C++ 循环里每一轮都要准备的 `bdfs`、`serial` 和 `model`。
> - **GPU 和 PCIe BDF**：GPU 是显卡。`"0000:01:00.0"` 这样的字符串是 PCIe BDF，也就是一块设备在电脑里的地址（PCIe 是连接显卡这类设备的接口）。

```cpp
// C++ —— 手写循环，中间还要用临时变量
std::vector<std::tuple<std::vector<std::string>, std::string, std::string>> gpu_info;
for (const auto& [key, info] : gpu_pcie_map) {
    std::vector<std::string> bdfs;
    // ... 把 bdf_path 解析成 bdfs
    std::string serial = info.serial_number.value_or("UNKNOWN");
    std::string model = info.model_number.value_or(model_name);
    gpu_info.push_back({bdfs, serial, model});
}
```

```rust
// Rust 的等价写法：peripherals.rs
// 一条链就做完：values() → map → collect
let gpu_info: Vec<(Vec<String>, String, String, String)> = self
    .gpu_pcie_map
    .values()
    .map(|info| {
        let bdfs: Vec<String> = info.bdf_path
            .split(')')
            .filter(|s| !s.is_empty())
            .map(|s| s.trim_start_matches('(').to_string())
            .collect();
        let serial = info.serial_number.clone()
            .unwrap_or_else(|| "UNKNOWN".to_string());
        let model = info.model_number.clone()
            .unwrap_or_else(|| model_name.to_string());
        let gpu_bdf = format!("{}:{}:{}.{}",
            info.bdf.segment, info.bdf.bus, info.bdf.device, info.bdf.function);
        (bdfs, serial, model, gpu_bdf)
    })
    .collect();
```

两段代码都在整理一块块 GPU 的信息。C++ 的做法是：先建一个空向量 `gpu_info`，再写一个循环。每一轮里，先解析出这块 GPU 的地址列表 `bdfs`，再取出序列号 `serial` 和型号 `model`，最后三样打成一组，用 `push_back` 塞进 `gpu_info`。

Rust 的做法是一条迭代器链：

- `self.gpu_pcie_map.values()`：`gpu_pcie_map` 是一张“键 → 值”的表，`.values()` 只把值（每块 GPU 的信息 `info`）送上传送带，键用不着。
- `.map(|info| { ... })`：每来一份 `info`，就在闭包里加工一遍。闭包里没有 `push_back`，只是算出四样东西：
    - `bdfs`：把 `info.bdf_path` 这段文字按 `)` 切开（`split(')')`），丢掉切出来的空串（`filter`），再去掉每段开头的 `(`（`trim_start_matches('(')`），最后收成一个 `Vec<String>`。比如 `"(0000:01:00.0)(0000:02:00.0)"` 会变成两段：`"0000:01:00.0"` 和 `"0000:02:00.0"`。
    - `serial`：有序列号就用序列号，没有就用 `"UNKNOWN"`。它和 C++ 的 `info.serial_number.value_or("UNKNOWN")` 是一个意思；`.clone()` 是先复制一份。
    - `model`：有型号编号就用它，没有就用 `model_name`。`model_name` 是闭包外面的变量，闭包把它记住了，这就是闭包的捕获。
    - `gpu_bdf`：用 `format!` 把段（segment）、总线（bus）、设备（device）、功能（function）四个值拼成这块 GPU 的 PCIe 地址。
    - 最后一行 `(bdfs, serial, model, gpu_bdf)` 就是闭包交出的值：四样东西组成的一个元组。
- `.collect()`：把加工出来的每一组收进一个 `Vec`。每组是什么类型，看 `let` 后面写的 `Vec<(Vec<String>, String, String, String)>`：一个向量，每个元素是“一个字符串向量，后面跟着三个字符串”。`gpu_info` 就是这样直接收出来的，没有先建一个空向量再往里添东西。

对照两段代码时注意一处不同：C++ 版每一组是三样（`bdfs`、`serial`、`model`），Rust 版每一组是四样，多了一项 `gpu_bdf`。

### 写法 4：用 `.filter().collect()` 代替“循环 + `if (condition) continue`”

> **💡 生活比喻**
> 还是那条传送带，这次旁边站了一位检查员：测试结果一个一个送过来，他只把“没通过”的放到下一站，其余的拿走。下一站就是装进名单。
>
> 对应到程序里：传送带上的测试结果是 `test_results` 里的元素；检查员是 `.filter(...)`；名单是 `.collect()` 收出来的向量。

```cpp
// C++
std::vector<TestResult*> failures;
for (auto& t : test_results) {
    if (!t.is_pass()) {
        failures.push_back(&t);
    }
}
```

```rust
// Rust —— 摘自 accel_diag/src/healthcheck.rs
pub fn failed_tests(&self) -> Vec<&TestResult> {
    self.test_results.iter().filter(|t| !t.is_pass()).collect()
}
```

两段代码做的是同一件事：从一堆测试结果里，挑出没通过的那些。C++ 的写法分三步：先建一个空向量 `failures`；再用 `for` 循环一个一个看；没通过的（`!t.is_pass()`），就用 `push_back(&t)` 把它的指针添进向量。`continue` 是循环里“跳过这一轮”的写法，标题里说的“循环 + `if (condition) continue`”，就是这种“条件不合适就跳过，合适才收集”的循环。

Rust 的写法，函数体只有一行：`self.test_results.iter()` 架起传送带；`.filter(|t| !t.is_pass())` 只放行没通过的；`.collect()` 把放行的收进一个 `Vec`。返回类型 `Vec<&TestResult>` 是“装着引用的向量”：里面放的是指向原来那些测试结果的引用（`&TestResult`），不是复制出来的新结果。C++ 版存的是指针（`TestResult*`），意思一样。

### 小结：什么时候用哪种写法
| **C++ 写法** | **Rust 替代写法** | **主要好处** |
|----------------|---------------------|-----------------|
| 在好几个花括号块里给变量赋值 | `let (a, b) = if ... { } else { };` | 所有变量一步到位，一起绑定 |
| `if (contains)` 一层套一层的金字塔 | 带 `?` 运算符的 IIFE 闭包 | 一条直线、不嵌套、能提前退出 |
| `for` 循环 + `push_back` | `.iter().map(\|\|).collect()` | 用不着可变的中间 `Vec` |
| `for` + `if (cond) continue` | `.iter().filter(\|\|).collect()` | 声明式的写法，意图一目了然 |
| `for` + `if + break`（找第一个） | `.iter().find_map(\|\|)` | 查找和变换一遍做完 |

这张表这样读：

- 第一列是 C++ 里常见的写法，第二列是换成 Rust 以后的写法，第三列是这样写的主要好处。
- 第二列里写的 `||` 是留给你填闭包的地方：真正的代码里，两根竖线中间写参数，后面写要做的事，比如写法 3 里的 `.map(|info| { ... })`。
- “所有变量一步到位，一起绑定”就是写法 1 讲的：几个变量在同一个 `let` 里一起绑定。
- “用不着可变的中间 `Vec`”是说：不用像 `gpu_info`、`failures` 那样，先建一个空向量，再一点点往里添。`mut` 的意思是“可以修改”。
- “声明式”（declarative）是说：你只写“我要什么”（筛出这些，再收起来），不用一步步写“怎样做”。读代码的人一眼就能看出你的意图。
- `find_map` 对应 C++ 里“循环里找到第一个就 `break`”的写法。它一边找一边变换：你给的闭包对每个元素交出 `Some(新值)` 或者 `None`。第一个交出 `Some` 的元素就是答案，`find_map` 把这个新值交出来，不再往后看；到了最后也没有，就交出 `None`。

----

# 综合大练习：诊断事件流水线 {#capstone-exercise-diagnostic-event-pipeline}

🔴 **挑战** —— 一道综合练习，把枚举、trait、迭代器、错误处理和泛型合在一起用

这道综合练习把枚举、trait、迭代器、错误处理和泛型放在了一起。你要动手做一个简化版的诊断事件处理流水线，它的写法和正式项目的 Rust 代码很像。

> **📖 名词解释**
> - **综合大练习（capstone exercise）**：放在后面、要把学过的东西合起来用的大练习。
> - **诊断（diagnostics）**：程序给电脑做“体检”，把查出来的问题一条一条记下来。
> - **诊断事件（diagnostic event）**：体检记下来的一条记录：谁发现的、有多严重、故障码是多少、具体说了什么。
> - **流水线（pipeline）**：把几步处理串起来，上一步交出来的东西直接喂给下一步。
> - **严重程度（severity）**：一条事件有多要紧。这里分三档：`Info`（信息）、`Warning`（警告）、`Critical`（严重）。
> - **故障码（fault code）**：一个数字编号，代表出的是哪一种故障。
> - **过滤器（filter）**：一道关卡，只放行符合条件的事件。
> - **泛型（generics）**：带“空格”的代码模板，用的时候把具体类型填进去（第 10 章讲过）。
> - **错误处理（error handling）**：程序做不成一件事的时候该怎么办，比如用 `Result` 和 `?` 把错误交出去（第 9 章讲过）。

**要求：**
1. 定义一个枚举 `enum Severity { Info, Warning, Critical }`，给它实现 `Display`；再定义一个结构体 `struct DiagEvent`，里面有 `source: String`、`severity: Severity`、`message: String` 和 `fault_code: u32`
2. 定义一个 trait `trait EventFilter`，上面有一个方法 `fn should_include(&self, event: &DiagEvent) -> bool`
3. 实现两个过滤器：`SeverityFilter`（只留下严重程度 `>=` 给定级别的事件）和 `SourceFilter`（只留下来自某个特定来源字符串的事件）
4. 写一个函数 `fn process_events(events: &[DiagEvent], filters: &[&dyn EventFilter]) -> Vec<String>`，它给通过了**所有**过滤器的事件，返回格式化好的报告行
5. 写一个 `fn parse_event(line: &str) -> Result<DiagEvent, String>`，它解析 `"source:severity:fault_code:message"` 这种形式的行（输入不对时返回 `Err`）

**起始代码：**
```rust
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Severity {
    Info,
    Warning,
    Critical,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

#[derive(Debug, Clone)]
struct DiagEvent {
    source: String,
    severity: Severity,
    message: String,
    fault_code: u32,
}

trait EventFilter {
    fn should_include(&self, event: &DiagEvent) -> bool;
}

struct SeverityFilter {
    min_severity: Severity,
}
// TODO（待办）：给 SeverityFilter 实现 EventFilter

struct SourceFilter {
    source: String,
}
// TODO（待办）：给 SourceFilter 实现 EventFilter

fn process_events(events: &[DiagEvent], filters: &[&dyn EventFilter]) -> Vec<String> {
    // TODO（待办）：筛出通过了所有过滤器的事件，格式写成
    // "[SEVERITY] source (FC:fault_code): message"
    todo!()
}

fn parse_event(line: &str) -> Result<DiagEvent, String> {
    // 解析 "source:severity:fault_code:message"
    // 输入无效时返回 Err
    todo!()
}

fn main() {
    let raw_lines = vec![
        "accel_diag:Critical:67956:ECC uncorrectable error detected",
        "nic_diag:Warning:32709:Link speed degraded",
        "accel_diag:Info:10001:Self-test passed",
        "cpu_diag:Critical:55012:Thermal throttling active",
        "accel_diag:Warning:32710:PCIe link width reduced",
    ];

    // 解析所有的行：成功的收起来，失败的报告错误
    let events: Vec<DiagEvent> = raw_lines.iter()
        .filter_map(|line| match parse_event(line) {
            Ok(e) => Some(e),
            Err(e) => { eprintln!("Parse error: {e}"); None }
        })
        .collect();

    // 套用过滤器：只要来自 accel_diag 的 Critical 和 Warning 事件
    let sev_filter = SeverityFilter { min_severity: Severity::Warning };
    let src_filter = SourceFilter { source: "accel_diag".to_string() };
    let filters: Vec<&dyn EventFilter> = vec![&sev_filter, &src_filter];

    let report = process_events(&events, &filters);
    for line in &report {
        println!("{line}");
    }
    println!("--- {} event(s) matched ---", report.len());
}
```

起始代码里，`main` 已经写好了，缺的是五处：`Severity` 的 `Display`、两个过滤器的实现、`process_events` 和 `parse_event`。带 `TODO` 的注释就是留给你写的地方：两个过滤器的实现整段都还没有，另外三个函数体里现在只放着一个 `todo!()`。

`main` 里的数据是这样的：五行原始文字，每一行是一个诊断事件，写成“来源:严重程度:故障码:消息”。程序先把它们解析成 `DiagEvent`，再套上两道过滤器（严重程度不低于 `Warning`，并且来自 `accel_diag`），最后把通过的事件打印成报告。

> **📖 名词解释**
> - **`todo!()`**：一个占位用的宏，意思是“这里还没写”。程序一跑到它就会停下来报错，提醒你把这里补上。
> - **`#[derive(...)]`（派生）**：让编译器替你自动写出一些 trait 的实现。这里的 `PartialOrd` 和 `Ord` 让 `Severity` 可以比较大小，比的是变体定义的先后：`Info` 小于 `Warning`，`Warning` 小于 `Critical`。`Debug` 让它能打印给程序员看，用来调试；`Clone` 让它能复制；`PartialEq` 和 `Eq` 让它能判断是否相等。
> - **`Display`**：一张能力清单，上面只有一件事：“把这个值变成一段给人看的文字”。
> - **`dyn EventFilter`（trait 对象）**：不点明具体是哪种类型，只要求“它会做 `EventFilter` 这张清单上的事”。所以同一个列表里既能放 `SeverityFilter`，也能放 `SourceFilter`。
> - **`&[DiagEvent]`**：切片（slice），也就是向主人借来用的一小段连续的数据（第 5 章讲过）。
> - **`filter_map`**：`filter` 和 `map` 的合体：闭包交出 `Some(新值)`，就留下这个新值；交出 `None`，就丢掉这个元素。
> - **`eprintln!`**：和 `println!` 一样是打印，只是打印到专门用来报告错误的那条输出通道上。

<details><summary>参考答案（点击展开）</summary>

```rust
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Severity {
    Info,
    Warning,
    Critical,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Severity::Info => write!(f, "INFO"),
            Severity::Warning => write!(f, "WARNING"),
            Severity::Critical => write!(f, "CRITICAL"),
        }
    }
}

impl Severity {
    fn from_str(s: &str) -> Result<Self, String> {
        match s {
            "Info" => Ok(Severity::Info),
            "Warning" => Ok(Severity::Warning),
            "Critical" => Ok(Severity::Critical),
            other => Err(format!("Unknown severity: {other}")),
        }
    }
}

#[derive(Debug, Clone)]
struct DiagEvent {
    source: String,
    severity: Severity,
    message: String,
    fault_code: u32,
}

trait EventFilter {
    fn should_include(&self, event: &DiagEvent) -> bool;
}

struct SeverityFilter {
    min_severity: Severity,
}

impl EventFilter for SeverityFilter {
    fn should_include(&self, event: &DiagEvent) -> bool {
        event.severity >= self.min_severity
    }
}

struct SourceFilter {
    source: String,
}

impl EventFilter for SourceFilter {
    fn should_include(&self, event: &DiagEvent) -> bool {
        event.source == self.source
    }
}

fn process_events(events: &[DiagEvent], filters: &[&dyn EventFilter]) -> Vec<String> {
    events.iter()
        .filter(|e| filters.iter().all(|f| f.should_include(e)))
        .map(|e| format!("[{}] {} (FC:{}): {}", e.severity, e.source, e.fault_code, e.message))
        .collect()
}

fn parse_event(line: &str) -> Result<DiagEvent, String> {
    let parts: Vec<&str> = line.splitn(4, ':').collect();
    if parts.len() != 4 {
        return Err(format!("Expected 4 colon-separated fields, got {}", parts.len()));
    }
    let fault_code = parts[2].parse::<u32>()
        .map_err(|e| format!("Invalid fault code '{}': {e}", parts[2]))?;
    Ok(DiagEvent {
        source: parts[0].to_string(),
        severity: Severity::from_str(parts[1])?,
        fault_code,
        message: parts[3].to_string(),
    })
}

fn main() {
    let raw_lines = vec![
        "accel_diag:Critical:67956:ECC uncorrectable error detected",
        "nic_diag:Warning:32709:Link speed degraded",
        "accel_diag:Info:10001:Self-test passed",
        "cpu_diag:Critical:55012:Thermal throttling active",
        "accel_diag:Warning:32710:PCIe link width reduced",
    ];

    let events: Vec<DiagEvent> = raw_lines.iter()
        .filter_map(|line| match parse_event(line) {
            Ok(e) => Some(e),
            Err(e) => { eprintln!("Parse error: {e}"); None }
        })
        .collect();

    let sev_filter = SeverityFilter { min_severity: Severity::Warning };
    let src_filter = SourceFilter { source: "accel_diag".to_string() };
    let filters: Vec<&dyn EventFilter> = vec![&sev_filter, &src_filter];

    let report = process_events(&events, &filters);
    for line in &report {
        println!("{line}");
    }
    println!("--- {} event(s) matched ---", report.len());
}
// 输出：
// [CRITICAL] accel_diag (FC:67956): ECC uncorrectable error detected
// [WARNING] accel_diag (FC:32710): PCIe link width reduced
// --- 2 event(s) matched ---
```

</details>

参考答案补上的部分，逐个看一下：

- `Display` 的实现用 `match` 把三种严重程度分别写成 `"INFO"`、`"WARNING"`、`"CRITICAL"`。报告行里方括号中的大写单词，就是从这里来的。
- 答案还多写了一个 `Severity::from_str`，做相反的事：把 `"Info"`、`"Warning"`、`"Critical"` 这三种文字变回枚举；不认识的文字就交出 `Err`。
- 两个过滤器：`SeverityFilter` 只留下严重程度不低于 `min_severity` 的事件（`>=` 能用，靠的就是派生出来的比较大小）；`SourceFilter` 只留下来了 `source` 一样的事件。
- `process_events` 是一条迭代器链，把写法 3 和写法 4 合起来用。`.filter(|e| filters.iter().all(|f| f.should_include(e)))` 的意思是“每一道过滤器都点头，这件事才留下”；`.map(...)` 把留下的事件写成一行报告，格式是 `[SEVERITY] source (FC:fault_code): message`，其中 `FC` 是 fault code（故障码）的缩写；`.collect()` 再收成 `Vec<String>`。
- `parse_event` 先用 `line.splitn(4, ':')` 把一行最多切成 4 段。这样最后一段“消息”里就算有冒号，也不会被切断。接下来有三处检查，任何一处不过就交出 `Err`：不是 4 段；故障码变不成 `u32`；严重程度不认识。第一处是直接 `return Err(...)`；第二处和第三处用的是 `?`：一发现问题就从函数里提前退出，把错误交出去，不会越缩越深。第二处里的 `.map_err(...)` 只是把错误换成一句更好懂的说明。
- `main` 里的 `filter_map`：解析成功（`Ok`）的行变成 `Some(事件)` 留下来；解析失败（`Err`）的行先打印一条 `Parse error: ...`，再变成 `None` 丢掉。五行原始文字都是合法的，所以程序没有打印任何 `Parse error`。

答案最后用注释列出了程序的输出，照原样留着英文。三行的意思是：

- `[CRITICAL] accel_diag (FC:67956): ECC uncorrectable error detected`：严重级别，来自 `accel_diag`，故障码 67956，“检测到 ECC 纠正不了的错误”（ECC 是内存的一种纠错机制）。
- `[WARNING] accel_diag (FC:32710): PCIe link width reduced`：警告级别，来自 `accel_diag`，故障码 32710，“PCIe 链路宽度降低了”。
- `--- 2 event(s) matched ---`：一共有 2 条事件符合条件。

另外三条为什么没入选：`nic_diag` 那条（“链路速度降低了”）来源不对；`accel_diag` 的 `Info` 那条（“自检通过”）严重程度不够；`cpu_diag` 那条（“正在过热降频”）来源也不对。

----
