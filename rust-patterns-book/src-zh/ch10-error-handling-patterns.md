# 10. 错误处理模式 🟢

> **你将学到：**
> - 什么时候用 `thiserror`（写库的人用），什么时候用 `anyhow`（写应用程序的人用）
> - 怎样用 `#[from]` 和 `.context()` 这两个“包装”工具，把错误一层层转换、一层层补上说明（这叫错误转换链）
> - `?` 运算符展开以后到底是什么（专业叫法：脱糖，desugar），以及它在 `main()` 里是怎么工作的
> - 什么时候该 panic，什么时候该返回错误；还有在 FFI 边界上怎样用 `catch_unwind`

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **错误处理**：程序做事失败了（比如文件找不到、网络断了），代码该怎样应对。
> - **`Result<T, E>`**：Rust 里表示“一次操作是成功还是失败”的盒子。成功时盒子里是 `Ok`，装着结果；失败时盒子里是 `Err`，装着错误。`T` 是结果的类型，`E` 是错误的类型。
> - **库 / 应用程序**：库（library）是写给别人用的“零件”；应用程序（application）是最终能运行起来的那个程序。
> - **crate**：一个“包”，可能是一整个程序，也可能是一个库。
> - **panic**：程序碰到不该发生的事，直接停下来，并打印错误信息。
> - **FFI**：让 Rust 和别的语言（比如 C）写的代码互相调用。FFI 边界，就是 Rust 代码和外部代码交界的地方。

## thiserror 和 anyhow：一个给库用，一个给应用程序用

先打个比方。

> **💡 生活比喻**
> 把你的程序想成一家蛋糕店。
>
> - 你开的这家店，是**应用程序**。店里用的面粉、奶油、模具，是**库**：别人做好、卖给很多家店用的“零件”。
> - 每一道工序交出来的都是一个盒子，也就是 `Result`。事情办成了，盒子里是 `Ok`，装着做好的东西；办砸了，盒子里是 `Err`，装着一张**出错单**。
>
> 这一章的两个 crate，对应店里的两条规矩：**卖零件的**要把出错单分门别类标清楚（`thiserror`）；**开店的**只要把出错单一路往上递，最后说成人话（`anyhow`）。

下面这段代码把两个 crate 放在一起对比。先认识几个词：

> **📖 名词解释**
> - **trait（能力清单）**：规定“会做哪些事”。一个类型把清单上的事都做到了，就叫“实现了这个 trait”。
> - **`Display`**：一张能力清单，上面只有一件事：把自己变成一行文字，给人看。
> - **`From`**：一张能力清单，上面只有一件事：把别的类型转换成自己。
> - **`Error`**：标准库给“错误”定的能力清单。
> - **派生宏（derive macro）**：宏是“会写代码的代码”，像印章，编译之前替你盖出一段代码。派生宏是你在类型上写一行 `#[derive(...)]`，它就替你写好某些实现。
> - **枚举（enum）和变体（variant）**：枚举是“多选一”的盒子，变体是盒子里的一种情况。
> - **闭包**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。

```rust,ignore
// ============================================================
// thiserror（库） vs anyhow（应用程序）—— 处理错误的两种路子对比
// ============================================================
// thiserror：用派生宏自动写好 Error、Display、From 的实现，错误类型很具体，可以按种类分辨
// anyhow：不区分错误种类的错误类型，适合“只要把错误往上报”的最外层代码

// --- thiserror：给写库的人用 ---
// 派生宏会自动写好 Display、Error 和 From 的实现
use thiserror::Error;

#[derive(Error, Debug)]
// → thiserror::Error 派生宏：自动实现 std::error::Error 和 Display
pub enum DatabaseError {
    #[error("connection failed: {0}")]
    // → #[error("...")]：规定这种错误显示成文字时用什么格式；{0} 代表变体里的第一个字段
    ConnectionFailed(String),

    #[error("query error: {source}")]
    QueryError {
        #[source]
        source: sqlx::Error,
        // → #[source]：标出这个错误是由哪个更底层的错误引起的，一层层串成错误因果链（靠 source() 方法查）
    },

    #[error("record not found: table={table} id={id}")]
    NotFound { table: String, id: u64 },
    // → 变体里的字段有名字时，可以用 {字段名} 把它写进格式串

    #[error(transparent)] // 把“显示成文字”这件事交给里面包着的那个错误
    Io(#[from] std::io::Error), // 自动生成 From<io::Error>
    // → #[from]：自动写好 From<io::Error> 的实现，这样 ? 运算符就能自动完成转换
    //   #[error(transparent)]：显示成文字时直接用里面那个错误的说法，自己不再另写
}

// --- anyhow：给写应用程序的人用 ---
// 不区分错误种类——适合最外层的代码，它们只需要让错误一路往上报
use anyhow::{Context, Result, bail, ensure};
// → 这里的 Result 就是 anyhow::Result<T>，也就是 Result<T, anyhow::Error>
//   “错误类型擦除为 trait object”：anyhow 不记错误具体是哪一种，把所有错误装进同一种盒子（trait 对象）

fn read_config(path: &str) -> Result<Config> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("failed to read config from {path}"))?;
        // → with_context<F>(self, f) -> Result<T, ContextedError>
        //   只有真的出错（Err）时，才去执行这个闭包拼出说明文字（惰性求值），并附加上下文

    let config: Config = serde_json::from_str(&content)
        .context("failed to parse config JSON")?;
        // → context(self, what) -> Result<T>：附加一段固定不变的上下文说明

    ensure!(config.port > 0, "port must be positive, got {}", config.port);
    // → ensure!：条件不成立时返回 Err（anyhow 提供的宏，长得像 assert!，但它返回错误，不 panic）

    Ok(config)
}

fn main() -> Result<()> {
    // → main() -> Result<()>：Rust 允许 main 返回 Result；如果是 Err，程序会打印错误，并用退出码 1 结束
    let config = read_config("server.toml")?;

    if config.name.is_empty() {
        bail!("server name cannot be empty"); // 立即返回 Err
        // → bail!(msg)：宏，用这段话造一个 anyhow::Error，立刻从函数返回
    }

    Ok(())
}
```

为什么要分成两种？关键在于谁来读出错单。

- **库**的出错单，是读给调用它的人听的。调用的人可能想按情况处理：文件不存在就新建，权限不够就报错。所以库要把错误分门别类列出来，别人才能按种类判断。
- **应用程序**用 `anyhow` 时，通常不按种类处理错误，只要知道“哪一步、因为什么失败了”，打印出来看得懂就行。

**何时使用哪个**：

| | `thiserror` | `anyhow` |
|---|---|---|
| **用在** | 库、共享 crate | 应用程序、二进制文件 |
| **错误类型** | 具体的枚举——调用的人可以模式匹配 | `anyhow::Error` —— 不透明的 |
| **要写多少** | 自己定义一个错误枚举 | 直接用 `Result<T>` |
| **向下转型** | 不需要——模式匹配 | `error.downcast_ref::<MyError>()` |

> **📖 名词解释**
> - **二进制文件**：编译出来、能直接运行的程序文件。“应用程序”和“二进制文件”在这里说的是一回事。
> - **共享 crate**：很多人、很多项目一起用的包，也就是库。
> - **模式匹配**：把一个“多选一”的盒子打开，对照每一种情况看“是哪一种”，再分别处理。
> - **不透明**：看不清里面是什么。`anyhow::Error` 把各种错误装进同一种盒子，看不出错误具体是哪一种。注释里的“类型擦除为 trait 对象”就是这件事：盒子上只写“会做哪些事”，不写“具体是哪种类型”。
> - **向下转型（downcast）**：把“看不出具体类型”的东西，试着当成某个具体类型来看。表里最后一格的 `downcast_ref` 就是：错误是 `MyError` 就借给你看，不是就什么也不给。
> - **退出码**：程序结束时留下的一个数字，表示它是怎么结束的（惯例：0 是正常结束）。

### 错误转换链：`#[from]` 帮你自动换错误类型

错误往上报，报上去的必须是**本店格式**的出错单。可下层的错误五花八门：`reqwest`（访问网址用的库）报的错是一种，`serde_json`（解析 JSON 用的库）报的错又是一种。**错误转换链**就是：错误一路往上报，每报一层，就换成那一层自己的错误类型。`#[from]` 替你准备好“把别处的单子换成本店单子”的换法。

```rust,ignore
// === 错误转换链：#[from] 自动写好 From 实现 ===
use thiserror::Error;

#[derive(Error, Debug)]
enum AppError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    // → #[from] 会生成：impl From<std::io::Error> for AppError
    //   有了它，? 就能把 io::Error 自动换成 AppError::Io

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),
}

// 现在 ? 会自动做转换：
fn fetch_and_parse(url: &str) -> Result<Config, AppError> {
    let body = reqwest::blocking::get(url)?.text()?;  // reqwest::Error → AppError::Http
    // → ? 运算符：拿到 Err(e) 时，调用 From::from(e) 自动把错误换成这里需要的类型
    //   .text()：把对方回应的内容变成 String（这一步也可能返回 reqwest::Error）
    let config: Config = serde_json::from_str(&body)?; // serde_json::Error → AppError::Json
    Ok(config)
}
```

容易踩的坑：`?` 只会走 `From` 这一条路。下层的错误如果忘了写 `#[from]`，`?` 就不知道该怎么换，编译器会报错。

### 上下文与错误包装：给错误补一句说明

出错单上如果只写着“第 5 行少了个逗号”，店长看了也不知道这是哪份文件出的事。上下文包装做的事是：在出错单外面再套一张纸，写上“当时我在解析 config.json”。里面那张原始的单子还在，没有丢。

```rust,ignore
// === 上下文包装：把错误往上报的路上，一层层补上人看得懂的说明 ===
use anyhow::{Context, Result};

fn process_file(path: &str) -> Result<Data> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("failed to read {path}"))?;
        // → with_context：说明文字放在闭包里，只在出错（Err）时才动手拼，适合“拼起来很费劲”的说明

    let data = parse_content(&content)
        .with_context(|| format!("failed to parse {path}"))?;

    validate(&data)
        .context("validation failed")?;
        // → context：接收一段固定不变的文字（或者任何能显示成文字的值），不是惰性的

    Ok(data)
}

// 最后打印出来的错误信息是这样的：
// Error: validation failed
//
// Caused by:
//    0: failed to parse config.json
//    1: expected ',' at line 5 column 12
```

看最后的输出：第一行是最后补上的说明；`Caused by:`（原因是）下面按顺序列出原因，一层比一层深。从上往下读，就知道是哪一步、因为什么失败了。

> **📖 名词解释**
> - **上下文（context）**：出错时“正在做什么”的补充说明。
> - **惰性求值**：先不动手，等真正用到了再算。

### 深入理解 `?` 运算符：脱糖之后长什么样

`?` 是**语法糖**：一种写起来省事的简写。把简写还原成原本的完整代码，叫**脱糖**。`?` 脱糖以后，就是 `match` + `From` 转换 + 提前返回：

```rust
// === ? 运算符脱糖：match + From 转换 + 提前返回 ===
// 你写的代码：
let value = operation()?;

// 脱糖之后相当于：
let value = match operation() {
    Ok(v) => v,
    Err(e) => return Err(From::from(e)),
    //                  ^^^^^^^^^^^^^^
    //                  靠 From trait 自动把错误换成外层函数要的错误类型
};
// → 能用 ? 的条件：外层函数的返回类型是 Result<T, F>，而且存在 From<E> for F（F 能从 E 转换过来）
```

> **📖 名词解释**
> - **语法糖（syntax sugar）**：写起来更简短的写法，本事没变，只是更省事。
> - **脱糖（desugar）**：把语法糖还原成原本那种更长、更直白的写法。
> - **提前返回**：函数还没走到最后一行，就先 `return` 离开。

回到蛋糕店：`?` 就是“一看出错单就停手，把单子往上报”。它先看盒子里是什么（`match`）：是 `Ok`，就取出结果接着做；是 `Err`，就把出错单换成本店格式（`From` 转换），然后立刻离开这一道工序（提前返回）。

**`?` 也适用于 `Option`**（在返回 `Option` 的函数中）：

> **📖 名词解释**
> - **`Option`**：盒子里可能有东西、也可能没有：有就是 `Some`，没有就是 `None`。它和 `Result` 的区别是，`None` 只表示“没有”，不说明原因。
> - **迭代器**：一条传送带，每次吐出一个元素，直到没有为止。

```rust
fn find_user_email(users: &[User], name: &str) -> Option<String> {
    let user = users.iter().find(|u| u.name == name)?; // 没找到就返回 None
    // → Iterator::find 返回 Option<&User>；? 用在 Option 上：遇到 None 就直接 return None
    let email = user.email.as_ref()?; // email 是 None 时返回 None
    // → Option::as_ref(&self) -> Option<&T>：从 &Option<T> 得到 Option<&T>
    Some(email.to_uppercase())
}
```

`?` 用在 `Option` 上更简单：碰到 `None` 就直接 `return None`，不用做类型转换。

### panic、catch_unwind：什么时候该让程序停下

蛋糕店里“办砸”分两种：

- **预料之中的失败**：奶油用完了，烤箱定时到了。这些开店前就知道可能发生，按流程处理就行。程序里的“文件没找到”“网络超时”就是这一种，用 `Result` 盒子装着出错单。
- **不该发生的事**：你把盐当成糖倒进了面糊。这不是“失败”，是**犯了错**（bug）。发现以后该做的是改做法，而不是写一套“倒进盐了怎么办”的流程。程序里对应的就是 panic：直接停下来，把问题亮出来。

```rust
// === panic 和 catch_unwind：bug 与“预料之中的错误”的分界线 ===
// panic：留给 bug 用，不是给预料之中的错误用的
fn get_element(data: &[i32], index: usize) -> &i32 {
    // 如果这里 panic 了，说明写代码的人犯了错（bug）。
    // 不要想办法“处理”它——该做的是把调用这里的代码改对。
    &data[index]
    // → 下标超出范围时会 panic（这是 slice 的 Index 实现定下的）
}

// catch_unwind：用在“边界”上（FFI、线程池）
use std::panic;

let result = panic::catch_unwind(|| {
    // → catch_unwind<F, R>(f: F) -> Result<R, Box<dyn Any>>
    //   接住闭包里发生的 panic，把它变成 Result 返回（调用栈不会一路展开到让整个程序退出）
    //   要求闭包满足 UnwindSafe：简单说，它从外面带进来的东西，要么没有，要么是 &mut（可写借用）
    risky_operation()
});

match result {
    Ok(value) => println!("Success: {value:?}"),
    Err(_) => eprintln!("Operation panicked — continuing safely"),
}

// 什么时候用哪一种：
// - Result<T, E>     → 预料之中的失败（文件没找到、网络超时）
// - panic!()         → 写代码时犯的错（下标越界、不变量被破坏）
// - process::abort() → 没办法恢复的状态（安全规定被违反、数据损坏）
```

> **📖 名词解释**
> - **下标越界**：想取第 n 个元素，可一共没有那么多。
> - **不变量（invariant）**：一条你认定“永远应该成立”的规矩。
> - **展开（unwind）**：panic 发生时，程序从出事的函数一层层往外退，边退边收拾东西。
> - **`catch_unwind`**：标准库里用来“接住 panic”的工具（catch 是“接”，unwind 就是“展开”）。
> - **`dyn Any`**：意思是“随便什么类型都行”。`catch_unwind` 返回的错误那边，是一个装着 `dyn Any` 的 `Box`（盒子）：不管 panic 时带着什么类型的东西，都能装进去。
> - **线程池**：一群随时待命、可以同时干活的“工人”（线程）。
> - **`process::abort()`**：让整个程序立刻停下，不做任何收拾。

`catch_unwind` 用在“边界”上：在 FFI 边界和线程池这种地方，你不想让一个 panic 把整件事带崩。它把 panic 接住，变成普通的 `Result`，后面的代码就能接着走。

> **和 C++ 比一比**
> - C++ 里，预料之中的错误靠**异常（exception）**处理：出错的地方直接“抛出”一个错误，程序跳到专门的地方去“接住”它。Rust 用 `Result<T, E>` 替代了这种用法。
> - `panic!()` 类似于 `assert()` 或 `std::terminate()`：它是留给 bug 的，不是用来安排程序走向的。
> - 有了 `?`，Rust 里把错误一层层往上报，写起来和异常一样省事；但程序往哪儿走都写在明面上，不会莫名其妙跳到别处去（没有不可预测的控制流）。

> **核心要点 —— 错误处理**
> - 库：用 `thiserror` 给出结构清楚的错误枚举；应用程序：用 `anyhow` 顺手地把错误往上报
> - `#[from]` 自动生成 `From` 的实现；`.context()` 给错误加一层人看得懂的说明
> - `?` 脱糖后就是 `From::from()` 加提前返回；在返回 `Result` 的 `main()` 里也能用

> **参见：** [第 15 章 —— API 设计](ch15-crate-architecture-and-api-design.md) 讲了“解析而非验证”模式（大意：与其先检查数据合不合格，不如直接把它变成只装合格数据的类型）；[第 11 章 —— 序列化](ch11-serialization-zero-copy-and-binary-data.md) 讲了 serde（一个序列化库）的错误处理。

最后用一张图复习错误转换链，从左往右看：左边是三种错误，中间是 `AppError` 里对应的三种情况，箭头上的字是转换办法（前两种靠 `#[from]` 自动转换，第三种“自定义验证”是手动返回的）。它们都经过 `?` 运算符，最后汇成一个错误类型是 `AppError` 的 `Result`。

```mermaid
flowchart LR
    A["std::io::Error"] -->|"#[from]"| B["AppError::Io"]
    C["serde_json::Error"] -->|"#[from]"| D["AppError::Json"]
    E["自定义验证"] -->|"手动"| F["AppError::Validation"]

    B --> G["? 运算符"]
    D --> G
    F --> G
    G --> H["Result&lt;T, AppError&gt;"]

    style A fill:#e8f4f8,stroke:#2980b9,color:#000
    style C fill:#e8f4f8,stroke:#2980b9,color:#000
    style E fill:#e8f4f8,stroke:#2980b9,color:#000
    style B fill:#fdebd0,stroke:#e67e22,color:#000
    style D fill:#fdebd0,stroke:#e67e22,color:#000
    style F fill:#fdebd0,stroke:#e67e22,color:#000
    style G fill:#fef9e7,stroke:#f1c40f,color:#000
    style H fill:#d4efdf,stroke:#27ae60,color:#000
```

---

### 练习：用 thiserror 设计错误层级 ★★（约 30 分钟）

假设你在写一个处理文件的应用程序。它可能在三个阶段失败：读文件时（I/O）、解析文件内容时（JSON 和 CSV 两种格式）、检查数据时（验证）。请你用 `thiserror` 为它设计错误类型层级，并演示怎样用 `?` 把错误一层层往上报（这叫传播）。

> **📖 名词解释**
> - **错误类型层级**：把一个程序里各种各样的错误，归进同一个错误枚举里，一种错误算一种情况。
> - **I/O**：输入 / 输出，也就是读文件、写文件、收发网络数据这类和外界打交道的操作。
> - **解析（parse）**：把一段文字按格式读懂，变成程序里能用的数据。
> - **JSON / CSV**：两种常见的文字格式。JSON 常用来存配置；CSV 是用逗号分开的一行行表格数据。
> - **验证（validation）**：检查数据合不合要求。

<details>
<summary>🔑 参考答案</summary>

```rust,ignore
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON parse error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("CSV error at line {line}: {message}")]
    Csv { line: usize, message: String },

    #[error("validation error: {field} — {reason}")]
    Validation { field: String, reason: String },
}

fn read_file(path: &str) -> Result<String, AppError> {
    // → std::fs::read_to_string 的返回类型是 Result<String, io::Error>
    //   ? 借助 #[from] 生成的 From<io::Error>，把 io::Error 换成 AppError::Io
    Ok(std::fs::read_to_string(path)?) // io::Error → AppError::Io 通过 #[from]
}

fn parse_json(content: &str) -> Result<serde_json::Value, AppError> {
    // → serde_json::from_str 的返回类型是 Result<Value, serde_json::Error>
    Ok(serde_json::from_str(content)?) // serde_json::Error → AppError::Json
}

fn validate_name(value: &serde_json::Value) -> Result<String, AppError> {
    let name = value.get("name")
        // → serde_json::Value::get(&self, key) -> Option<&Value>：按键取值
        .and_then(|v| v.as_str())
        // → Option::and_then：盒子是 None 就还是 None；是 Some(x) 就把 x 交给后面的函数处理
        //   Value::as_str(&self) -> Option<&str>：这个值是文字就给出 Some(文字)，不是文字就给出 None
        .ok_or_else(|| AppError::Validation {
            // → Option::ok_or_else<E, F>(self, err: F) -> Result<T, E>
            //   盒子是 None 就变成 Err(err())（惰性构造错误）
            field: "name".into(),
            reason: "must be a non-null string".into(),
        })?;

    if name.is_empty() {
        return Err(AppError::Validation {
            field: "name".into(),
            reason: "must not be empty".into(),
        });
    }

    Ok(name.to_string())
}

fn process_file(path: &str) -> Result<String, AppError> {
    let content = read_file(path)?;
    let json = parse_json(&content)?;
    let name = validate_name(&json)?;
    Ok(name)
}

fn main() {
    match process_file("config.json") {
        Ok(name) => println!("Name: {name}"),
        Err(e) => eprintln!("Error: {e}"),
    }
}
```

读这份答案时，注意两件事：

- `Io` 和 `Json` 靠 `#[from]` 自动转换；`Csv` 和 `Validation` 要自己构造再返回（看 `validate_name`）。
- 这里的 `main` 没有返回 `Result`，所以不能用 `?`，而是用 `match` 分别处理成功和失败。

</details>

***
