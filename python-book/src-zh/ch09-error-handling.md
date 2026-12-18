## 异常（exception）和 Result 的对比 {#exceptions-vs-result}

> **你将学到什么：** `Result<T, E>` 和 `try`/`except` 的对比；`?` 运算符，用它把错误简简单单地往上传（错误传播）；用 `thiserror` 自定义错误类型；写应用程序时用 `anyhow`；还有，为什么把错误明明白白写出来，能防住那些藏起来的 bug。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **异常（exception）**：Python 处理错误的办法。程序出了错，就“抛出”一个异常（`raise`），别处可以用 `try`/`except` 把它接住。
> - **`Result<T, E>`**：Rust 处理错误的办法。它是一个“多选一”的盒子，装着一次操作的成功或失败：成功了是 `Ok`，里面放着结果；失败了是 `Err`，里面放着错误。
> - **错误传播（propagation）**：这一层不处理错误，把错误交给上一层去处理。
> - **调用栈（call stack）**：程序调用函数时一层套一层的记录。A 调用 B，B 又调用 C，就像盘子一层一层往上叠；出了错要往回找，就一层一层退回来。
> - **`?` 运算符**：写在可能失败的那一步后面，意思是“这一步失败了，就把错误交给上一层，本函数到此为止”。
> - **`thiserror` / `anyhow`**：两个现成的 crate（别人写好、可以直接拿来用的包）。`thiserror` 帮你写自己的错误类型；`anyhow` 是写应用程序时用来省事地处理各种错误的工具。

对 Python 程序员来说，这是思路转变最大的一关之一。先打个比方。

> **💡 生活比喻**
> Python 的办法是“出事了就喊一嗓子”。屋子里随便哪个角落、随便哪个人，都可能突然大喊一声“出错了！”。喊声一路传出去，谁想接就接；要是没人接，整件事就当场停下来。
>
> Rust 的办法是“交单子”。每个人干完活，都交回一张单子，上面明明白白写着：“办成了，东西在这儿”，或者“没办成，原因如下”。上一级拿到单子，必须看一眼，不能装作没看见。
>
> 对应到程序里：喊一嗓子是抛出异常；有人接住，是 `except`；单子是 `Result<T, E>`；“办成了”是 `Ok`，“没办成”是 `Err`。

Python 用**异常**（exception）来处理错误：错误可以从任何地方抛出来，也可以在任何地方被接住——或者根本没人去接。Rust 用的是 `Result<T, E>`：错误是一个值，你必须明明白白地处理它。

### Python 用异常处理错误

```python
# Python — exceptions can be thrown from anywhere
import json

def load_config(path: str) -> dict:
    try:
        with open(path) as f:
            data = json.load(f)     # Can raise JSONDecodeError
            if "version" not in data:
                raise ValueError("Missing version field")
            return data
    except FileNotFoundError:
        print(f"Config file not found: {path}")
        return {}
    except json.JSONDecodeError as e:
        print(f"Invalid JSON: {e}")
        return {}
    # What other exceptions can this throw?
    # IOError? PermissionError? UnicodeDecodeError?
    # You can't tell from the function signature!
```

上面这段代码做的事：`load_config` 打开一个文件，把里面的内容当成 JSON 读进一个字典，检查里面有没有 `"version"` 这一项，然后返回字典。中间用 `try` 把可能出错的几步包起来；再用两个 `except`，分别接住“文件不存在”（`FileNotFoundError`）和“JSON 格式不对”（`json.JSONDecodeError`）这两种情况，打印一句提示，返回一个空字典 `{}`。

代码最后三行注释提出的问题才是关键：这个函数还可能抛出哪些异常？`IOError`？`PermissionError`？`UnicodeDecodeError`？光看函数的**签名**（signature，也就是 `def load_config(path: str) -> dict` 这一行），你根本看不出来。

> **💡 生活比喻**
> 一个人在屋里干活，随时可能喊一声“出错了！”。可他的岗位说明上只写着“活儿：读配置”。到底哪一步会喊、喊的是什么，你得把他干活的每一步从头读一遍才知道。
>
> 对应到程序里：岗位说明是函数签名；把活儿从头读一遍，是去读函数的实现。

### Rust 用 Result 处理错误

```rust
// Rust —— 错误是返回值，在函数签名里一眼就能看到
use std::fs;
use serde_json::Value;

fn load_config(path: &str) -> Result<Value, ConfigError> {
    let contents = fs::read_to_string(path)    // 返回一个 Result
        .map_err(|e| ConfigError::FileError(e.to_string()))?;

    let data: Value = serde_json::from_str(&contents)  // 返回一个 Result
        .map_err(|e| ConfigError::ParseError(e.to_string()))?;

    if data.get("version").is_none() {
        return Err(ConfigError::MissingField("version".to_string()));
    }

    Ok(data)
}

#[derive(Debug)]
enum ConfigError {
    FileError(String),
    ParseError(String),
    MissingField(String),
}
```

两个 `load_config` 干的是同一件事，但 Rust 版的第一行就写着 `-> Result<Value, ConfigError>`，意思是：“我要么成功，交出一个 JSON 值（`Value`）；要么失败，交出一个 `ConfigError`。而 `ConfigError` 只有下面列出的这三种。”读代码的人不用翻函数体，光看签名就知道这个函数可能怎样失败。

> **📖 名词解释**
> - **`Value`**：`serde_json` 这个 crate 里的一种类型，JSON 里的任何一种值都能用它来装。
> - **枚举（enum）**：“多选一”的盒子，只能是其中一种情况。`ConfigError` 就是自己定义的一个枚举，只有三种情况：文件读不了（`FileError`）、文字解析不成 JSON（`ParseError`）、少了必填的项（`MissingField`）。
> - **`.map_err(...)`**：把一种错误改写成另一种错误的小工具。这里是把读文件、解析 JSON 时产生的错误，分别改写成 `ConfigError` 里对应的那一种。
> - **`?`**：前面名词框里说过的那个运算符。放在可能失败的那一步后面：成功了，就把 `Ok` 里的值取出来接着往下走；失败了，就把错误交出去，本函数到此为止（下一节细讲）。

### 关键区别

```text
Python:                                 Rust:
─────────                               ─────
- Errors are exceptions (thrown)        - Errors are values (returned)
- Hidden control flow (stack unwinding) - Explicit control flow (? operator)
- Can't tell what errors from signature- MUST see errors in return type
- Uncaught exceptions crash at runtime - Unhandled Results produce compile warnings (always handle them)
- try/except is optional               - Handling Result is required
- Broad except catches everything      - match arms are exhaustive
```

上面这张对照表，一行一行用大白话说：

- **错误是什么**：在 Python 里，错误是“抛出去”的异常；在 Rust 里，错误是“返回回来”的值。
- **程序下一步往哪走**：Python 的 `try`/`except` 背后藏着一套跳转路线，叫**栈展开**（stack unwinding）；Rust 的路线明摆在代码里，就是 `?` 运算符。
- **能不能提前看出会出什么错**：在 Python 里，光看签名看不出来；在 Rust 里，必须在返回类型里把错误写明白。
- **出了错却没处理会怎样**：在 Python 里，没被接住的异常要等程序跑起来才崩溃；在 Rust 里，没处理的 `Result` 会招来编译器的警告（所以请总是处理它）。
- **处理是不是必须的**：在 Python 里，`try`/`except` 写不写随你；在 Rust 里，处理 `Result` 是必须的。
- **漏掉一种情况会怎样**：在 Python 里，一个宽泛的 `except` 什么异常都接；在 Rust 里，`match` 的每个分支合起来必须把所有情况写全（这叫**穷尽**，第 6 章讲过）。

> **📖 名词解释**
> - **控制流（control flow）**：程序下一步往哪儿走的路线。表里说的“藏着的控制流”，是指异常抛出以后那一连串跳转，并没有写在你的代码里。
> - **栈展开（stack unwinding）**：异常抛出以后，程序一层一层往回退，一直退到能接住它的那一层为止，就像把叠起来的盘子一个一个撤下来。

### Result 的两种情况（变体）

```rust
// Result<T, E> 恰好只有两种情况（变体）：
enum Result<T, E> {
    Ok(T),    // 成功 —— 里面装着结果（相当于 Python 的返回值）
    Err(E),   // 失败 —— 里面装着错误（相当于 Python 抛出的异常）
}

// 使用 Result：
fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err("Division by zero".to_string())  // 相当于：raise ValueError("...")
    } else {
        Ok(a / b)                             // 相当于：return a / b
    }
}

// 处理 Result —— 像 try/except，但写得明明白白
match divide(10.0, 0.0) {
    Ok(result) => println!("Result: {result}"),
    Err(msg) => println!("Error: {msg}"),
}
```

`Result` 其实就是一个枚举，和你在第 6 章见过的 `Option` 是同一类东西：`Option` 的盒子里可能有东西，也可能没有（`Some` / `None`）；`Result` 的盒子里装的，是一次操作的成功或失败。它恰好只有两种情况，每一种情况叫作一个**变体**（variant）：

- `Ok(T)`：成功了，盒子里装着结果 `T`。
- `Err(E)`：失败了，盒子里装着错误 `E`。

`T` 和 `E` 是两个“空格”：用的时候，把“成功时给出什么类型”填进 `T`，把“失败时给出什么类型”填进 `E`。看 `divide`：它的签名写着 `-> Result<f64, String>`，意思是“成功时给出一个小数（`f64`），失败时给出一段文字（`String`）”。除数是 0，它就返回 `Err(...)`，相当于 Python 的 `raise ValueError("...")`；否则返回 `Ok(a / b)`，相当于 Python 的 `return a / b`。

最后那段 `match` 是在处理 `Result`：它像 `try`/`except`，只是每一种情况都明写在代码里。`divide(10.0, 0.0)` 返回的是 `Err`，所以程序会打印出 `Error: Division by zero`。

***

## ? 运算符 {#the--operator}

`?` 运算符干的事，相当于 Rust 版的“让异常沿着调用栈一路往上传”，区别是：它看得见，而且写得明明白白。

> **💡 生活比喻**
> 把 `?` 想成一句交代：“这一步要是没办成，别硬撑，把单子原样交给上头，今天就到此为止。”所以每个 `?` 都是一扇“提前下班”的门：事情办成了，就从门边走过，接着干下一步；没办成，就从这扇门出去，手里拿着写着错误的单子，直接回到上一层。上一层要是也写了个 `?`，就照样再往上一交。
>
> 对应到程序里：一层一层往上交，叫作错误传播（propagation）；“一层”是调用栈上的一层，也就是“谁调用了谁”的记录；单子是 `Err`。

### Python：错误悄悄往上冒（隐式传播）

```python
# Python — exceptions propagate silently up the call stack
def read_username() -> str:
    with open("config.txt") as f:      # FileNotFoundError propagates
        return f.readline().strip()    # IOError propagates

def greet():
    name = read_username()             # If this throws, greet() also throws
    print(f"Hello, {name}!")           # This is skipped on error

# The error propagation is INVISIBLE — you have to read the implementation
# to know what exceptions might escape.
```

这段代码里，`read_username` 打开 `config.txt`，读出第一行；`greet` 调用它，再打印一句问候。注释讲的是：打开文件时可能抛出 `FileNotFoundError`，读行时可能抛出 `IOError`。只要 `read_username` 抛了异常，调用它的 `greet` 也跟着抛，下面那句 `print(f"Hello, {name}!")` 被直接跳过，根本执行不到。

这就是**隐式**（implicit）传播：错误往上一层传的过程，肉眼看不见。想知道这个函数可能“漏”出哪些异常，你只能去读它的实现。

### Rust：用 ? 把错误明明白白往上传（显式传播）

```rust
// Rust —— ? 把错误往上传，但在代码里和函数签名里都看得见
use std::fs;
use std::io;

fn read_username() -> Result<String, io::Error> {
    let contents = fs::read_to_string("config.txt")?;  // ? = 遇到 Err 就把错误往上传
    Ok(contents.lines().next().unwrap_or("").to_string())
}

fn greet() -> Result<(), io::Error> {
    let name = read_username()?;       // ? = 如果是 Err，立刻把这个 Err 返回出去
    println!("Hello, {name}!");        // 只有 Ok 的时候才会走到这一行
    Ok(())
}

// ? 的意思是：“如果这是 Err，就立刻把它从当前这个函数返回出去。”
// 它有点像 Python 的异常传播，但是：
// 1. 它看得见（你能看到那个 ?）
// 2. 它写在返回类型里（Result<..., io::Error>）
// 3. 编译器保证你会在某个地方处理它
```

对照 Python 版，同样是两个函数，Rust 版有两样东西明摆在桌面上。一是两个函数的签名都写着返回 `Result<..., io::Error>`，等于提前打好招呼：“我可能失败。”二是每个可能失败的地方，后面都跟着一个 `?`。`?` 只做一件事：上一步返回的是 `Err`，就把这个 `Err` 从**当前这个函数**立刻返回出去。所以 `greet` 里的 `println!("Hello, {name}!")`，只有 `read_username()` 成功时才会执行。这和 Python 版的结果一样，但“哪一行可能提前走人”一眼就能看出来。这种写得明明白白的传播，叫**显式**（explicit）传播。

> **📖 名词解释**
> - **`io::Error`**：标准库里管“读写文件、读写网络这类输入输出（I/O）”的那一部分给出的错误类型。读文件失败，得到的就是它。
> - **`Result<(), io::Error>`**：`()` 是一种“什么结果都不带”的类型。这个签名的意思是：“成功了，什么也不交出来；失败了，交出一个 `io::Error`。”

### 用 ? 串起一连串操作

```python
# Python — multiple operations that might fail
def process_file(path: str) -> dict:
    with open(path) as f:                    # Might fail
        text = f.read()                       # Might fail
    data = json.loads(text)                   # Might fail
    validate(data)                            # Might fail
    return transform(data)                    # Might fail
    # Any of these can throw — and the exception type varies!
```

Python 这段代码里，`process_file` 连做了五件事，每一件都可能失败：打开文件、读出文字、把文字解析成 JSON、检查数据、转换数据。哪一步出问题都会抛异常，而且每一步抛的异常类型还不一样。

```rust
// Rust —— 同样的一串操作，但每一步都写得明明白白
fn process_file(path: &str) -> Result<Data, AppError> {
    let text = fs::read_to_string(path)?;     // ? 把 io::Error 往上传
    let data: Value = serde_json::from_str(&text)?;  // ? 把 serde 的错误往上传
    let validated = validate(&data)?;          // ? 把校验（validation）的错误往上传
    let result = transform(&validated)?;       // ? 把转换（transform）的错误往上传
    Ok(result)
}
// 每个 ? 都是一个可能的提前返回 —— 而且它们全都看得见！
```

```mermaid
flowchart TD
    A["read_to_string(path)?"] -->|Ok| B["serde_json::from_str?"] 
    A -->|Err| X["返回 Err(io::Error)"]
    B -->|Ok| C["validate(&data)?"]
    B -->|Err| Y["返回 Err(serde::Error)"]
    C -->|Ok| D["transform(&validated)?"]
    C -->|Err| Z["返回 Err(ValidationError)"]
    D -->|Ok| E["Ok(result) ✅"]
    D -->|Err| W["返回 Err(TransformError)"]
    style E fill:#d4edda,stroke:#28a745
    style X fill:#f8d7da,stroke:#dc3545
    style Y fill:#f8d7da,stroke:#dc3545
    style Z fill:#f8d7da,stroke:#dc3545
    style W fill:#f8d7da,stroke:#dc3545
```

这张流程图（flowchart）画的就是上面这个函数。看图的方法：

- 每个方框是一步，从上往下依次是：读文件、解析 JSON、校验、转换。
- 标着 `Ok` 的连线是“这一步成功了，接着做下一步”；标着 `Err` 的连线是“这一步失败了，带着错误离开”。
- 绿色的方框是最后的成功：`Ok(result)`；红色的方框是四个失败的出口，每个里面写着带回去的是哪一种错误。

> 每一个 `?` 都是一个“出口”：出了错，就从这里出去。Python 的 `try`/`except` 不一样：不去翻文档，你根本看不出哪一行可能会抛异常。
>
> 📌 **另请参阅**：[第 15 章 — 迁移模式](ch15-migration-patterns.md)，讲的是在真实的项目里，怎样把 Python 的 `try`/`except` 写法翻译成 Rust。

***

## 用 thiserror 自定义错误类型 {#custom-error-types-with-thiserror}

先打个比方。

> **💡 生活比喻**
> “交单子”的办法还能再往前走一步：把“没办成”的原因也印成一张固定的单子，上面只留几个勾选框，比如：□ 文件找不到；□ 文件看不懂；□ 少了一项。上级拿到单子，一眼就知道是哪一种。而且单子上能勾哪几项，是事先定好的，谁也不能临时手写一条莫名其妙的理由。`thiserror` 就是帮你印这张单子的工具。
>
> 对应到程序里：这张勾选单是一个枚举 `AppError`；单子上的每一项，是它的一个变体。

```mermaid
graph TD
    AE["AppError（枚举）"] --> NF["NotFound<br/>{ entity, id }"]
    AE --> VE["Validation<br/>{ field, message }"]
    AE --> IO["Io(std::io::Error)<br/>#[from]"]
    AE --> JSON["Json(serde_json::Error)<br/>#[from]"]
    IO2["std::io::Error"] -->|"通过 From 自动转换"| IO
    JSON2["serde_json::Error"] -->|"通过 From 自动转换"| JSON
    style AE fill:#d4edda,stroke:#28a745
    style NF fill:#fff3cd
    style VE fill:#fff3cd
    style IO fill:#fff3cd
    style JSON fill:#fff3cd
    style IO2 fill:#f8d7da
    style JSON2 fill:#f8d7da
```

> `#[from]` 这个属性会自动生成 `impl From<io::Error> for AppError` 这段代码。于是 `?` 就能自动把各种库产生的错误，转换成你自己应用程序的错误。

这张图的意思：`AppError` 这个枚举一共有四种情况：`NotFound`（找不到东西，带着名字 `entity` 和编号 `id`）、`Validation`（数据不合规，带着字段名 `field` 和一条说明 `message`）、`Io`（包着一个 `std::io::Error`）、`Json`（包着一个 `serde_json::Error`）。红色的两个方框是“别人家”的错误类型：`std::io::Error` 来自标准库，`serde_json::Error` 来自 `serde_json` 这个 crate。箭头上的“通过 From 自动转换”是说：这两种外来的错误，能自动变成 `AppError` 的 `Io` 和 `Json`。

> **📖 名词解释**
> - **属性（attribute）**：写在代码上方、以 `#` 开头的那一小行，像贴给编译器看的便签，用来说明“下面这段代码要怎样处理”。
> - **`#[from]`**：贴在变体上的便签，意思是“这个变体包着的那种错误，可以自动变成它”。
> - **`From` trait**：一张“怎样从另一种类型变到我这里”的转换清单。谁照着 `From<io::Error>` 这张清单做，`?` 就能替它把 `io::Error` 自动变成自己（第 11 章细讲）。

### Python 的自定义异常

```python
# Python — custom exception classes
class AppError(Exception):
    pass

class NotFoundError(AppError):
    def __init__(self, entity: str, id: int):
        self.entity = entity
        self.id = id
        super().__init__(f"{entity} with id {id} not found")

class ValidationError(AppError):
    def __init__(self, field: str, message: str):
        self.field = field
        super().__init__(f"Validation error on {field}: {message}")

# Usage:
def find_user(user_id: int) -> dict:
    if user_id not in users:
        raise NotFoundError("User", user_id)
    return users[user_id]
```

这段 Python 代码定义了自己的异常类：先有一个父类 `AppError`，再定义两个继承它的子类 `NotFoundError` 和 `ValidationError`，每个子类在自己的 `__init__` 里记住自己关心的信息。调用 `find_user` 时，如果 `user_id` 不在 `users` 里，就抛出 `NotFoundError("User", user_id)`。

### Rust 用 thiserror 自定义错误

```rust
// Rust —— 用 thiserror 写错误枚举（最常见的做法）
// Cargo.toml 里写上：thiserror = "2"

use thiserror::Error;

#[derive(Debug, Error)]
enum AppError {
    #[error("{entity} with id {id} not found")]
    NotFound { entity: String, id: i64 },

    #[error("Validation error on {field}: {message}")]
    Validation { field: String, message: String },

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),        // 自动从 io::Error 转换而来

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),   // 自动从 serde 的错误转换而来
}

// 用法：
fn find_user(user_id: i64) -> Result<User, AppError> {
    users.get(&user_id)
        .cloned()
        .ok_or(AppError::NotFound {
            entity: "User".to_string(),
            id: user_id,
        })
}

// #[from] 属性的意思是：? 会自动把 io::Error 转换成 AppError::Io
fn load_users(path: &str) -> Result<Vec<User>, AppError> {
    let data = fs::read_to_string(path)?;  // io::Error 自动变成 AppError::Io
    let users: Vec<User> = serde_json::from_str(&data)?;  // → AppError::Json
    Ok(users)
}
```

和 Python 版一样，先定义一个总的错误类型 `AppError`，再把具体的错误一项一项列进去。不一样的是写法：

- `#[derive(Debug, Error)]`：让编译器替你自动写代码。`Debug` 让错误能打印出来（第 3 章讲过）；`Error` 来自 `thiserror`，有了它，`AppError` 才算一个正儿八经的错误类型。
- `#[error("...")]`：贴在每个变体上的便签，写明这个错误显示出来是什么样子。`{entity}`、`{id}` 这些空位，到时用变体里带着的数据填上。
- `#[from]`：上一节讲过。有了它，`?` 会自动把 `io::Error` 变成 `AppError::Io`，把 `serde_json::Error` 变成 `AppError::Json`。
- `.ok_or(...)`：盒子里有东西，就包成 `Ok` 交出来；没有，就返回给定的错误。这里把“找不到用户”（`None`）换成了 `AppError::NotFound { ... }`。

所以在 `load_users` 里，两个 `?` 后面什么都不用多写：读文件失败，错误自动变成 `AppError::Io`；解析 JSON 失败，自动变成 `AppError::Json`。

> **📖 名词解释**
> - **`thiserror`**：一个 crate。你只要用属性贴几张便签，它就替你把“自定义错误类型”要用到的重复代码写好。用之前，要在 `Cargo.toml` 里写上 `thiserror = "2"`。
> - **`serde_json`**：一个 crate，负责在 JSON 文字和 Rust 的数据之间来回转换。
> - **`.cloned()`**：把借来用的东西复制一份，变成自己所有的。

### 错误处理速查表

| Python | Rust | 说明 |
|--------|------|------|
| `raise ValueError("msg")` | `return Err(AppError::Validation {...})` | 明明白白地返回 |
| `try: ... except:` | `match result { Ok(v) => ..., Err(e) => ... }` | 每种情况都要写全 |
| `except ValueError as e:` | `Err(AppError::Validation { .. }) =>` | 模式匹配 |
| `raise ... from e` | `#[from]` 属性，或者 `.map_err()` | 错误链 |
| `finally:` | `Drop` trait（自动） | 清理的时机是确定的 |
| `with open(...):` | 出了作用域自动丢弃（自动） | RAII 模式 |
| 异常悄悄地往上传播 | `?` 明明白白地往上传播 | 总是写在返回类型里 |
| `isinstance(e, ValueError)` | `matches!(e, AppError::Validation {..})` | 类型检查 |

> **📖 名词解释**
> - **错误链（error chaining）**：抛出一个新错误时，把原来的错误也带在身上，像用链条把前因后果串起来，查问题的时候能看到“到底是哪一步先出的错”。Python 的 `raise ... from e` 干的就是这件事。
> - **`Drop` trait**：一张“扔掉东西之前要做的事”的清单。一个类型照着它做（实现了它），Rust 就会在它的值被扔掉时自动照做，相当于 Python 的 `finally:`。
> - **作用域（scope）**：一对大括号 `{ }` 圈出来的范围。出了这对大括号，在里面创建的值就会被自动清理掉（这叫 drop，丢弃）。
> - **RAII**：一个缩写，全称的意思是“拿到资源的同时，就完成了初始化”。你只要记住一点：东西一创建就登记好，出了作用域自动清理，不用你惦记。Python 的 `with open(...):` 干的也是这件事。
> - **`matches!`**：一个小工具（宏），问一句“这个值是不是这种样子？”，回答 `true` 或 `false`，相当于 Python 的 `isinstance(...)`。

---

## 练习

<details>
<summary><strong>🏋️ 练习：解析配置值</strong>（点击展开）</summary>

**挑战**：写一个函数 `parse_port(s: &str) -> Result<u16, String>`，它要满足三条：
1. 空字符串要拒绝，错误信息是 `"empty input"`
2. 把字符串解析成 `u16`；解析出错时，把错误信息改成 `"invalid number: {original_error}"`
3. 小于 1024 的端口号要拒绝，错误信息是 `"port {n} is privileged"`

然后用 `""`、`"hello"`、`"80"` 和 `"8080"` 分别调用它，把结果打印出来。

> **📖 名词解释**
> - **端口号（port）**：程序连接网络时用的一个编号，范围是 0 到 65535，所以这里用 `u16`（能装下 0 到 65535 的整数）来装它。
> - **特权端口（privileged port）**：1024 以下的端口号。在 Linux 这类系统里，使用它们要有管理员的权限，所以叫“特权”端口。

<details>
<summary>🔑 参考答案</summary>

```rust
fn parse_port(s: &str) -> Result<u16, String> {
    if s.is_empty() {
        return Err("empty input".to_string());
    }
    let port: u16 = s.parse().map_err(|e| format!("invalid number: {e}"))?;
    if port < 1024 {
        return Err(format!("port {port} is privileged"));
    }
    Ok(port)
}

fn main() {
    for input in ["", "hello", "80", "8080"] {
        match parse_port(input) {
            Ok(port) => println!("✅ {input} → {port}"),
            Err(e) => println!("❌ {input:?} → {e}"),
        }
    }
}
```

答案里的三个检查，正好对应题目里的三条：`s.is_empty()` 挡住空字符串；`s.parse()` 试着把字符串变成 `u16`，失败了，`.map_err(...)` 就把原来的错误信息接在 `"invalid number: "` 后面；最后 `port < 1024` 挡住特权端口。`main` 用一个 `for` 循环把四个输入依次交给 `parse_port`，再用 `match` 分别处理 `Ok` 和 `Err`。所以四个输入里，`""` 得到的是 `"empty input"`，`"hello"` 得到一条以 `"invalid number: "` 开头的错误，`"80"` 得到 `"port 80 is privileged"`，只有 `"8080"` 成功。

**关键要点**：在 Rust 里，`?` 配上 `.map_err()`，就代替了 Python 里 `try/except ValueError as e: raise ConfigError(...) from e` 这种写法：接住一种错误，把它改写成自己定义的另一种错误。每一条出错的路径，都能在返回类型里看到。

</details>
</details>

***
