# Rust 的 Option 和 Result：关键要点

> **你将学到什么：** 地道的（idiomatic，也就是 Rust 程序员习惯的）错误处理写法——`unwrap()` 的安全替代写法、用 `?` 运算符把错误一路传上去、自定义的错误类型，以及在正式项目的代码里什么时候用 `anyhow`、什么时候用 `thiserror`。

先打个比方。

> **💡 生活比喻**
> 班级要办一台晚会，班长把各种事分给同学去做。做事有时会不顺，不顺有两种：
>
> 1. 去器材室借话筒。可能借到了，也可能已经被别人借走了。这里只分“有”和“没有”。
> 2. 去打印店取海报。可能取到了；也可能没取到，老板还会告诉你原因：“文件打不开。”这里除了“成没成”，还带着“为什么”。
>
> 对应到程序里：同学是一个个函数。第一种情况是 `Option` 盒子：`Some` 是有，`None` 是没有。第二种情况是 `Result` 盒子：`Ok` 是办成了，`Err` 是没办成和它的原因。这一节讲三件事：拿到盒子以后，怎样安全地把东西取出来；自己办不成时，怎样把原因交给上一级；怎样给“没办成的原因”定一个统一的格式。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **地道（idiomatic）**：符合 Rust 程序员习惯的、大家公认的规范写法。
> - **`unwrap()`**：不看盒子里有没有东西，直接往里拿。盒子是空的（`None` 或 `Err`），程序就 panic（崩溃）。
> - **备用值（fallback value）**：想要的东西拿不到时，顶上去用的那个值。
> - **惰性计算（lazy computation）**：先不算，等到真的需要时再算。
> - **`Default` trait**：一张能力清单，上面只有一件事：“给出这种类型最普通的那一个默认值”。比如整数的默认值是 0，字符串的默认值是空串。
> - **模式匹配（pattern matching）**：用 `match` 把盒子的每一种情况各写一行，逐一说明怎么办。
> - **错误传递（error propagation）**：函数自己处理不了错误，就把它原样交给调用自己的人，一层层往上传。
> - **API**：你写给别人使用的函数、类型等。别人用得上的那部分，就是你的 API。
> - **异常（exception）和错误码（error code）**：C 和 C++ 里报告错误的两种老办法。异常是把错误“抛”出去，让外面的代码接住；错误码是函数用一个特殊的返回值（比如 `-1`）表示“出错了”。
> - **`thiserror` 和 `anyhow`**：两个专门帮 Rust 程序处理错误的 crate（包）。`thiserror` 给标准库的 `Error` trait 配了一个好用的派生宏，帮你自动写出自定义错误类型的实现；`anyhow` 提供一种“什么错误都装得下”的错误类型，让写应用程序的人省事。开头的框里说这一节会讲“什么时候用哪个”；这一节的代码里实际出场的是 `thiserror`。

下面是 `Option` 和 `Result` 的要点清单。

- ```Option``` 和 ```Result``` 是地道的 Rust 写法里不可少的一部分
- **`unwrap()` 的安全替代写法**：
```rust
// Option<T> 的安全替代写法
let value = opt.unwrap_or(default);              // 给一个备用值
let value = opt.unwrap_or_else(|| compute());    // 需要备用值时才去算（惰性计算）
let value = opt.unwrap_or_default();             // 用 Default trait 给出的默认值
let value = opt.expect("descriptive message");   // 只在可以接受 panic 的时候才这么写

// Result<T, E> 的安全替代写法
let value = result.unwrap_or(fallback);          // 忽略错误，改用备用值
let value = result.unwrap_or_else(|e| handle(e)); // 处理一下错误，再返回备用值
let value = result.unwrap_or_default();          // 用 Default trait
```
- **用模式匹配把每种情况明明白白地写出来**：
```rust
match some_option {
    Some(value) => println!("Got: {}", value),
    None => println!("No value found"),
}

match some_result {
    Ok(value) => process(value),
    Err(error) => log_error(error),
}
```
- **用 `?` 运算符把错误传上去**：一碰到错误就立刻停下、不再往下做，把错误交给上一层
```rust
fn process_file(path: &str) -> Result<String, std::io::Error> {
    let content = std::fs::read_to_string(path)?; // 出错时自动把错误返回给调用者
    Ok(content.to_uppercase())
}
```
- **做变换的方法**：
    - `map()`：把成功的值变换一下，从 `Ok(T)` 变成 `Ok(U)`，或者从 `Some(T)` 变成 `Some(U)`
    - `map_err()`：变换错误的类型，从 `Err(E)` 变成 `Err(F)`
    - `and_then()`：把几件可能失败的事一件接一件地串起来
- **用在你自己的 API 里**：宁可用 `Result<T, E>`，也不用异常或错误码
- **参考资料**：[Option 的文档](https://doc.rust-lang.org/std/option/enum.Option.html) | [Result 的文档](https://doc.rust-lang.org/std/result/enum.Result.html)

读这几段代码之前，先认清里面几个名字各代表什么：`opt` 是一个 `Option` 盒子，`result` 是一个 `Result` 盒子；`default` 和 `fallback` 是备用值；`compute()` 是“临时去算一个值”的函数，`handle(e)` 是“处理一下错误 e”的函数；`some_option`、`some_result` 是随手起的变量名，`process`、`log_error` 是随手起的函数名。

有两处容易看漏：

- `unwrap_or(...)` 和 `unwrap_or_else(...)` 的区别，在“什么时候准备备用值”。`unwrap_or(值)` 的备用值是事先算好再传进去的，最后用不用得上，都算了一遍。`unwrap_or_else(闭包)` 传进去的是一个闭包（可以存起来、以后再调用的小函数），只在盒子真的是空的时候才去调用它。备用值算起来很费工夫的话，就用后者。
- `expect("...")` 并不算安全：盒子是空的，它照样 panic。它和 `unwrap()` 只差一点：崩溃时会把你写的那句话一起打印出来，所以你一看就知道是哪一步出了问题。只有“这里按理不该出错，出了就让它崩”的地方，才用它。

> **💡 生活比喻**
> 盒子传到你的手上，你不用把它拆开再重新装。`map()` 像在盒子外面贴一道加工指令：“里面要是成功的结果，就把它加工一下再装回去。”`map_err()` 是另一道指令：“里面要是错误，就把它换成另一种错误。”情况对不上，指令就不执行，盒子原样往下传。`and_then()` 像“下一步”：上一步成功了才做下一步；上一步失败了，后面的全部跳过。
>
> 对应到程序里：盒子是 `Option` 或 `Result`；加工指令是传给 `map()`、`map_err()` 的那个函数；“下一步”是传给 `and_then()` 的那个会返回 `Result` 的函数。

# Rust 的常见坑和调试小窍门

这一部分先列出几条最常见的坑，再回到错误处理，给出好写法和坏写法的对照。

- **借用问题（borrowing issues）**：这是初学者最常犯的错
    - 报错 `cannot borrow as mutable`（不能借来修改）-> 同一时刻只允许有一个可变引用
    - 报错 `borrowed value does not live long enough`（借来的值活得不够久）-> 引用比它指向的数据活得更久
    - **修复**：用作用域 `{}` 限制引用能活多久，或者在需要的时候复制（clone）一份数据
- **缺少 trait 的实现**：出现 `method not found`（找不到方法）这种报错
    - **修复**：加上 `#[derive(Debug, Clone, PartialEq)]`，把常用 trait 的实现补上
    - 用 `cargo check` 来检查，它给出的错误信息比 `cargo run` 更好
- **调试模式（debug mode）下的整数溢出**：溢出了，Rust 会 panic
    - **修复**：用 `wrapping_add()`、`saturating_add()` 或 `checked_add()`，把溢出时想怎么办明明白白地写出来
- **分不清 `String` 和 `&str`**：它们是两种类型，各有各的用处
    - 字符串切片（string slice，借来的）用 `&str`，归自己所有的字符串用 `String`
    - **修复**：用 `.to_string()` 或 `String::from()` 把 `&str` 转成 `String`
- **和借用检查器对着干**：别想斗过它
    - **修复**：调整代码的结构，顺着所有权的规矩来，而不是跟它反着干
    - 遇到复杂的共用情形，可以考虑用 `Rc<RefCell<T>>`（但尽量少用）

> **📖 名词解释**
> - **可变引用（mutable reference）**：借来并且可以修改的引用，写法是 `&mut`。Rust 规定：同一时刻，一个值只能有一个可变引用。
> - **作用域（scope）**：一段代码有效的范围，到包着它的那对花括号 `{}` 结束为止。把代码放进一对新的 `{}` 里，里面定义的变量走出这对括号就不存在了。
> - **复制（clone）**：给数据再抄一份，各用各的，互不影响。
> - **trait 的实现和派生（derive）**：实现是照着能力清单把事真正做出来的代码。派生是让编译器替你自动写实现：写一句 `#[derive(...)]`，括号里列出要哪些 trait。
> - **`Debug`、`Clone`、`PartialEq`**：三个常用的 trait。`Debug` 让值能打印出来给人看；`Clone` 让值能用 `.clone()` 复制；`PartialEq` 让值能用 `==` 比较是否相等。
> - **`cargo check`**：检查代码能不能通过编译的命令。它不生成也不运行程序，所以比 `cargo run` 快。
> - **调试模式（debug mode）**：平时不加参数直接 `cargo run`，用的就是这种模式。
> - **整数溢出（overflow）**：一个整数已经到了这种类型能装下的极限，再加（或再减）就装不下了。
> - **借用检查器（borrow checker）**：编译器里的检查员，专门盯着借用的规矩。
> - **`Rc<RefCell<T>>`**：两个收纳盒套在一起。外面的 `Rc<T>` 让几个人共用同一份数据，上面记着“现在有几人在用”；里面的 `RefCell<T>` 允许共用的某一个人修改里面的数据，它在程序运行时检查借用规矩，违反了程序就 panic。

> **💡 生活比喻**
> 想一块只能显示三位数的里程表。`wrapping_add()` 像真的里程表：999 再加 1，绕回 000。`saturating_add()` 像一只装满了的水桶：已经到顶了，再倒也还停在最大值。`checked_add()` 像先问一句“还装得下吗？”：装得下，就给你加好的结果；装不下，就回答“没有”（`None`），由你决定怎么办。
>
> 对应到程序里：里程表和水桶是整数类型能装下的范围。比如 `u8` 只能装 0 到 255，255 加 1 就溢出了。

## 错误处理的例子：好写法和坏写法

先打个比方。

> **💡 生活比喻**
> 两个同学去取海报。班长可能在便签上写了“去哪家打印店”，也可能没写。
>
> 第一个同学的做法是：便签上写了，就照着去；到了店门口，店门没开（或者便签根本没写），他就在原地大哭大闹，什么也没带回来，后面的筹备也停了。
>
> 第二个同学的做法是：便签上没写，就去默认的那一家；店老板说文件打不开，他就带回来一张写着原因的条子交给班长，由班长决定怎么办。
>
> 对应到程序里：便签是环境变量 `CONFIG_FILE`；“大哭大闹”是 panic，两处 `unwrap()` 就是它；“写着原因的条子”是 `ConfigError`；“交给班长”是把错误返回给调用的人。

> **📖 名词解释**
> - **环境变量（environment variable）**：操作系统替程序记着的一张便签表，每条便签有一个名字和一段文字。`std::env::var("CONFIG_FILE")` 的意思是：去查名字叫 `CONFIG_FILE` 的那条便签。查不到，它不会 panic，而是返回一个 `Err`。
> - **I/O**：输入和输出，也就是读写文件、读写网络这类事。读文件失败时，得到的错误类型是 `std::io::Error`。
> - **校验（validation）**：检查数据合不合要求，比如“配置文件不能是空的”。
> - **变体（variant）**：枚举（“多选一”的盒子）里的一种情况。
> - **`thiserror`**：一个专门帮 Rust 程序定义错误类型的 crate（包）。`use thiserror::Error;` 是把它提供的派生宏（derive macro，一种会替你写代码的宏）拿进来用。
> - **`#[derive(Error, Debug)]`**：让编译器（在 `thiserror` 的帮助下）自动写出 `Error` 和 `Debug` 这两个 trait 的实现。`Error` 是标准库给错误类型定的能力清单（`std::error::Error`）。
> - **`#[error("...")]`**：写在变体上方，规定这种错误显示出来时是什么文字。引号里的 `{0}` 表示“这个变体的第 0 个字段”，`{message}` 表示“名字叫 `message` 的那个字段”，显示时会换成实际的值。
> - **`#[from]`**：写在字段前面，意思是“请自动帮我生成一段转换代码，把这种类型的错误转换成我这个变体”。

```rust
// [错误] 坏写法：可能毫无预兆地 panic
fn bad_config_reader() -> String {
    let config = std::env::var("CONFIG_FILE").unwrap(); // 没设置这个环境变量，就 panic！
    std::fs::read_to_string(config).unwrap()           // 文件不存在，就 panic！
}

// [正确] 好写法：出了错也从容地处理好
fn good_config_reader() -> Result<String, ConfigError> {
    let config_path = std::env::var("CONFIG_FILE")
        .unwrap_or_else(|_| "default.conf".to_string()); // 没设置就用默认的文件名
    
    let content = std::fs::read_to_string(config_path)
        .map_err(ConfigError::FileRead)?;                // 转换错误类型，并把它往上传
    
    Ok(content)
}

// [正确] 更好的写法：配上专门的错误类型
use thiserror::Error;

#[derive(Error, Debug)]
enum ConfigError {
    #[error("Failed to read config file: {0}")]
    FileRead(#[from] std::io::Error),
    
    #[error("Invalid configuration: {message}")]
    Invalid { message: String },
}
```

代码里的两段英文提示文字，意思是：`"Failed to read config file: {0}"` 是“读取配置文件失败”，后面跟上原来的错误；`"Invalid configuration: {message}"` 是“配置无效”，后面跟上原因。

我们来把这段代码拆开看。`ConfigError` 只有**两个变体**：一个管 I/O 错误，一个管校验错误。对大多数模块来说，这样起步就是对的：

| `ConfigError` 的变体 | 里面装着什么 | 由谁创建 |
|----------------------|-------|-----------|
| `FileRead(io::Error)` | 原来的那个 I/O 错误 | `#[from]` 借助 `?` 自动转换 |
| `Invalid { message }` | 一段给人看的说明 | 你自己写的校验代码 |

有了它，你就可以写返回 `Result<T, ConfigError>` 的函数了：

```rust
fn read_config(path: &str) -> Result<String, ConfigError> {
    let content = std::fs::read_to_string(path)?;  // 出错时，? 会把 io::Error 转成 ConfigError::FileRead
    if content.is_empty() {
        return Err(ConfigError::Invalid {
            message: "config file is empty".to_string(),
        });
    }
    Ok(content)
}
```

`read_config` 里的字符串 `"config file is empty"`，意思是“配置文件是空的”。

> **🟢 自学检查点：** 继续往下读之前，先确认你能回答下面两个问题：
> 1. 在调用 `read_to_string` 的那一行写 `?`，为什么能行？（因为 `#[from]` 自动生成了 `impl From<io::Error> for ConfigError`）
> 2. 如果再加第三个变体 `MissingKey(String)`，会发生什么？要改哪些代码？（只要把这个变体加上就行；原来的代码照样能编译通过）

## 整个 crate 共用的错误类型和 Result 别名

先打个比方。

> **💡 生活比喻**
> 晚会的筹备工作分成了几个小组。哪个组出了岔子，先记在小组自己的记录本上（模块自己的错误类型）。可是班长不想翻好几个本子，所以另立一张总表（整个 crate 共用的错误类型）：表上分几栏，一栏对应一个小组，另外几栏记大家都会碰到的岔子，比如“设备出错”“等太久超时”。小组的记录贴进总表时，自动落到对应的那一栏，不用班长手抄（`#[from]` 做的转换）。全班还统一了一种回执单的格式，填的时候只写“回执”两个字就行，不用每次都写全称（`Result<T>` 别名）。
>
> 对应到程序里：小组是一个个模块；总表是 `Error` 枚举，栏是它的变体；回执单就是 `Result<T>`。

等项目长大，不只是一个文件的时候，你就要把好几个模块自己的错误，合并成一个**整个 crate 共用的错误类型**（crate-level error type）。这是正式 Rust 项目里的标准写法。我们就从上面的 `ConfigError` 出发，一步一步搭起来。

在真实的 Rust 项目里，每个 crate（或者重要一点的模块）都会定义自己的 `Error` 枚举和一个 `Result` 类型别名（type alias）。这是地道的写法——好比在 C++ 里，你会为每个库定义一套自己的异常类层级，再写一句 `using Result = std::expected<T, Error>`。

> **📖 名词解释**
> - **crate 和模块（module）**：crate 是一个“包”，一整个程序或一个库；模块是把一组代码装在一起的小盒子，通常一个文件就是一个模块。
> - **crate 根（crate root）**：一个 crate 最上面那一层。库这种 crate 的根，就是文件 `lib.rs`。
> - **类型别名（type alias）**：给一个已经有的类型再起一个短名字。`pub type Result<T> = core::result::Result<T, Error>;` 的意思是：“以后在这个 crate 里写 `Result<T>`，就等于写了 `Result<T, Error>`。”
> - **`core::result::Result`**：就是平时用的那个 `Result`（装着 `Ok` 或 `Err` 的盒子）。这里写全名，是为了不和正在定义的、同样叫 `Result` 的别名混在一起。
> - **异常类层级（exception hierarchy）**：C++ 里各种异常类排成的一棵“家族树”：子类异常继承父类异常。
> - **`std::expected<T, Error>`**：C++ 的一种类型，和 Rust 的 `Result` 很像：要么装着一个 `T` 类型的值，要么装着一个 `Error` 类型的错误。

### 标准写法

```rust
// src/error.rs（或者写在 lib.rs 的开头）
use thiserror::Error;

/// 这个 crate 可能产生的每一种错误。
#[derive(Error, Debug)]
pub enum Error {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),          // 靠 From 自动转换

    #[error("JSON parse error: {0}")]
    Json(#[from] serde_json::Error),     // 靠 From 自动转换

    #[error("Invalid sensor id: {0}")]
    InvalidSensor(u32),                  // 专属于这个业务的变体

    #[error("Timeout after {ms} ms")]
    Timeout { ms: u64 },
}

/// 整个 crate 共用的 Result 别名——在 crate 里到处都少打字。
pub type Result<T> = core::result::Result<T, Error>;
```

`Error` 枚举的四个变体，显示出来的错误文字是这样的：

- `"I/O error: {0}"`：I/O 出错了，后面跟上原来的错误。
- `"JSON parse error: {0}"`：解析 JSON 时出错了。
- `"Invalid sensor id: {0}"`：传感器的编号无效。
- `"Timeout after {ms} ms"`：等了 `{ms}` 毫秒之后超时了。

> **📖 名词解释**
> - **JSON 和 `serde_json`**：JSON 是一种用大括号、引号来写数据的文本格式，形如 `{"name": "sensor"}`。`serde_json` 是一个专门读写 JSON 的 crate，`serde_json::Error` 是它解析出错时给出的错误类型。
> - **传感器（sensor）**：一种探测外界情况的硬件，比如温度传感器。读取传感器时要报上它的编号，就是例子里的 `id`。
> - **专属于某个业务（domain-specific）**：只和这个程序管的领域有关。这里的例子管的是传感器，所以有 `InvalidSensor` 这个变体。

### 它让每个函数都变简单了

不用别名的话，你得这样写：

```rust
// 啰嗦——错误类型到处都得重复写一遍
fn read_sensor(id: u32) -> Result<f64, crate::Error> { ... }
fn parse_config(path: &str) -> Result<Config, crate::Error> { ... }
```

用了别名：

```rust
// 干净——只写 `Result<T>` 就行
use crate::{Error, Result};

fn read_sensor(id: u32) -> Result<f64> {
    if id > 128 {
        return Err(Error::InvalidSensor(id));
    }
    let raw = std::fs::read_to_string(format!("/dev/sensor/{id}"))?; // 出错时，? 把 io::Error 转成 Error::Io
    let value: f64 = raw.trim().parse()
        .map_err(|_| Error::InvalidSensor(id))?;
    Ok(value)
}
```

`read_sensor` 做的事：编号 `id` 大于 128，就返回 `InvalidSensor` 错误。否则去读文件（`format!("/dev/sensor/{id}")` 会把“ `/dev/sensor/` 加上编号”这个路径拼出来），再用 `.trim()` 去掉首尾的空白字符，用 `.parse()` 把文字变成数。读文件出错，`?` 自动把 `io::Error` 变成 `Error::Io`；文字变不成数，`map_err(...)` 把那个解析错误换成 `Error::InvalidSensor(id)`，再由 `?` 交出去。

`Io` 变体上的 `#[from]` 属性，会免费帮你生成下面这段 `impl`：

```rust
// 由 thiserror 的 #[from] 自动生成
impl From<std::io::Error> for Error {
    fn from(source: std::io::Error) -> Self {
        Error::Io(source)
    }
}
```

> **📖 名词解释**
> - **`From` trait**：一张能力清单，上面只有一件事：“把一种类型的值变成另一种类型的”。`impl From<std::io::Error> for Error { ... }` 就是把这件事真正做出来：把 `std::io::Error` 变成 `Error`。`Self` 指的是正在实现的那个类型，这里是 `Error`。
> - **`crate::Error`**：写成全名的 `Error`，开头的 `crate::` 表示“本 crate 里定义的那个”。`use crate::{Error, Result};` 的意思是把本 crate 的 `Error` 和 `Result` 两个名字拿进来，后面就可以直接写短名字。

`?` 就是靠它才能工作：当一个函数给出的错误类型是 `std::io::Error`，而你的函数返回的是 `Result<T>`（你定义的那个别名）时，编译器会自动调用 `From::from()`，把错误转换过来。

### 把各个模块的错误组合起来

大一点的 crate 会把错误按模块分开定义，然后在 crate 根再把它们组合起来：

```rust
// src/config/error.rs
#[derive(thiserror::Error, Debug)]
pub enum ConfigError {
    #[error("Missing key: {0}")]
    MissingKey(String),
    #[error("Invalid value for '{key}': {reason}")]
    InvalidValue { key: String, reason: String },
}

// src/error.rs（crate 级别）
#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error(transparent)]               // 显示错误文字时，直接交给里层的错误
    Config(#[from] crate::config::ConfigError),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}
pub type Result<T> = core::result::Result<T, Error>;
```

两点说明。第一，`#[error(transparent)]` 里的 transparent 是“透明”：`Config` 这一栏自己不写错误文字，显示的时候直接用里面装着的 `ConfigError` 的文字。第二，配置错误的两段提示文字是：`"Missing key: {0}"`，“缺少某个键”；`"Invalid value for '{key}': {reason}"`，“键 `key` 的值不对，原因是 `{reason}`”。

> **📖 名词解释**
> - **键（key）和值（value）**：配置文件里的内容是一对一对的，每对有一个名字（键）和一段内容（值）。

调用的人照样可以针对某一种具体的配置错误来匹配：

```rust
match result {
    Err(Error::Config(ConfigError::MissingKey(k))) => eprintln!("Add '{k}' to config"),
    Err(e) => eprintln!("Other error: {e}"),
    Ok(v) => use_value(v),
}
```

这段 `match` 的第一行只认一种情况：`Error::Config` 里装的恰好是 `ConfigError::MissingKey(k)`。对上了，就把 `k`（缺的那个键的名字）取出来，提醒人把它加进配置（`"Add '{k}' to config"` 就是“把 `k` 这个键加进配置”）；别的错误走第二行，打印 `"Other error: {e}"`（“其他错误”）；成功了走第三行，把值 `v` 交给 `use_value` 去用。`eprintln!` 和 `println!` 一样是打印，只是它打印到专门用来报告错误的那条输出通道上。错误虽然被包了两层，照样能一层一层拆开来看。

### 和 C++ 的对照

| 概念 | C++ | Rust |
|---------|-----|------|
| 错误的类层级 | `class AppError : public std::runtime_error` | `#[derive(thiserror::Error)] enum Error { ... }` |
| 返回错误 | `std::expected<T, Error>` 或者 `throw` | `fn foo() -> Result<T>` |
| 转换错误 | 手写 `try/catch` 再重新抛出 | `#[from]` + `?`——一行样板代码都不用写 |
| Result 别名 | `template<class T> using Result = std::expected<T, Error>;` | `pub type Result<T> = core::result::Result<T, Error>;` |
| 错误信息 | 重写 `what()` | `#[error("...")]`——编译时自动生成 `Display` 的实现 |

> **📖 名词解释**
> - **`class AppError : public std::runtime_error`**：C++ 里定义一个叫 `AppError` 的异常类，它继承自标准库的 `std::runtime_error`（运行时错误）。继承的意思是：子类沿用父类的结构，算作父类的一种。
> - **`throw` 和 `try/catch`**：C++ 抛出异常和接住异常的写法。`throw` 把错误抛出去；`try/catch` 是“试着执行这段代码，抛了异常就接住”。重新抛出（rethrow）是接住以后再抛出去，交给更外面一层。
> - **样板代码（boilerplate）**：每次都差不多、却不得不亲手写一遍的代码。
> - **`what()`**：C++ 异常类提供的一个函数，调用它得到错误信息这段文字。自己定义异常类时，要重写（override）它，才能写上自己的错误信息。
> - **`template<class T> ...`**：C++ 里“带空格的代码模板”（泛型）的写法。
> - **`Display` trait**：一张能力清单，上面只有一件事：“把这个值变成一段给人看的文字”。`#[error("...")]` 里写的文字，就是自动生成的 `Display` 实现要显示的内容。
> - **`fn foo() -> Result<T>`**：`foo` 是随手起的函数名，这里代表“任何返回 `Result<T>` 的函数”。
