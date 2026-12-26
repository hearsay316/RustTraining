## crate 级别的错误类型和 Result 别名

> **你将学到什么：** 用 `#[derive(thiserror::Error)]` 给一整个 crate 定义一个错误枚举；用 `#[error("…")]` 写出每一种错误的消息；让 `#[from]` 和 `?` 自动把底层的错误包起来；再用 `pub type Result<T> = std::result::Result<T, Error>;` 把每一个函数签名都写短。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **crate**：一整个程序，或者一个库，相当于 JavaScript 项目里 npm 的包。你自己写的代码是一个 crate，你用到的每个库也各是一个 crate。
> - **错误类型（error type）**：函数失败时交回来的那一种值。这一章里，它是一个枚举，名字叫 `AppError`。
> - **枚举（enum）和变体（variant）**：“多选一”的盒子：一个值只能是列出来的几种情况之一，每一种情况叫一个变体。第 6 章讲过。
> - **`Result`**：一次操作的成功或失败。成功写作 `Ok(值)`，失败写作 `Err(错误)`。第 9 章讲过。
> - **类型别名（type alias）**：给一个又长又常用的类型起的简称。它不创造新类型，只是换个叫法。
> - **thiserror**：别人写好的一个 crate，专门帮你写错误类型。
> - **`#[derive(…)]`（派生宏，derive）**：写在类型上方的一个标注，意思是“编译器，请替我把这部分代码写出来”。它是宏（macro）的一种，第 12.1 章会讲。
> - **`#[error("…")]` 和 `#[from]`**：thiserror 认识的两个标注。一个给每种错误写一句消息；一个表示“别的类型的错误可以自动变成这个变体”。第 9 章讲过。
> - **`?`**：写在可能失败的调用后面的符号。成功时，它把 `Ok` 里的值交给你；失败时，它让函数立刻返回 `Err`。第 9 章讲过。
> - **函数签名（signature）**：一个函数的名字、参数和返回类型，也就是 `fn find_user(id: u32) -> Result<String>` 这样的一行。

第 9 章讲过一个函数怎样返回 `Result`，`?` 又怎样把错误往上交。可是一个真正的 crate 里有很多函数，每个都可能有几种失败的方式。这一章讲一套你在很多 Rust 的 crate 里都会见到的做法：整个 crate 只用一个错误枚举，配一个短短的 `Result` 别名，再把别的代码交回来的错误自动包起来。

> **💡 生活比喻**
> 快递站有一张“问题件登记表”，上面只有固定的几栏：找不到收件人、地址写错、运输途中损坏。一个包裹不管在哪一步出了问题，经手的员工都不另外造一张新表，只在对应的那一栏打一个勾，再把原始的底单钉在后面。
>
> 对应到程序里：登记表是错误枚举 `AppError`，每一栏是一个变体；经手的员工是你写的函数；“在对应的那一栏打勾”是把底层错误装进对应变体的那一步，`?` 替你完成；钉在后面的底单是最初的错误，用 `err.source()` 还能把它取出来。整个 crate 只用这一张表，这就是这一章要做的事。

### 整个 crate 只用一个错误类型

> **📖 名词解释**（这一节用到的 TypeScript 写法）
> - **TypeScript**：给 JavaScript 加上类型标注的一种写法。你可以给变量和函数标上类型，再由一个检查程序在运行之前帮你查有没有用错。
> - **类（class）和继承**：类是一种东西的模板。`class NotFoundError extends Error` 定义一个叫 `NotFoundError` 的类；`extends Error` 的意思是“它是内置类 `Error` 的一种”，`Error` 的本事它都有。`constructor` 是构造函数：每次用这个类造一个东西，它先运行；里面的 `super(…)` 调用父类 `Error`（也就是 `extends` 后面那个类）的构造函数，把消息交给它。
> - **类型标注（type annotation）**：TypeScript 里说明“这是什么类型”的记号，比如 `id: number` 表示 `id` 是一个数字。
> - **模板字符串（template literal）**：用反引号包起来的一段文字，`${…}` 的位置会被变量的值填上。
> - **联合类型（union type）**：TypeScript 里“只能是这几种之一”的写法，竖线 `|` 读作“或者”。它很像 Rust 的枚举。
> - **泛型（generics）和 `<T>`**：类型里的“空格”。写 `Result<T>` 的时候，`T` 的位置以后再填上具体的类型，比如 `Result<string>`。
> - **接口（interface）**：TypeScript 里给一种“形状”起的名字，比如“有 `greet()` 方法的东西”。Rust 里和它最像的是 trait。
> - **箭头函数（arrow function）**：JavaScript 定义函数的一种写法：`(参数) => 结果`。`const findUser = …` 把这个函数交给名字 `findUser`；`const` 用来声明一个之后不能再改的名字。
> - **对象（object）**：把几个值打包在一起的东西，写起来像 `{ ok: true, value: "Ada" }`，里面的一项，比如 `ok`、`value`，叫属性（Rust 的结构体和枚举变体里对应的东西叫字段）。`console.log(…)` 把括号里的东西打印出来，相当于 Rust 的 `println!`。
> - **`instanceof`**：问一句“这个东西是某个类造出来的吗？”，答案是 `true` 或 `false`。

在 TypeScript 里，有一种办法能把错误摆到明处：不再 `throw`（抛出错误），而是每一种失败写一个错误类，把它们全收进一个联合类型，再装在结果对象里返回。

```ts
// TypeScript —— 项目自己的错误类，全部收进一个联合类型
class NotFoundError extends Error {
  constructor(id: number) { super(`no user with id ${id}`); }
}
class InvalidError extends Error {}

type AppError = NotFoundError | InvalidError;    // 这个项目可能出的错，全在这里
type Result<T> = { ok: true; value: T } | { ok: false; error: AppError };

const findUser = (id: number): Result<string> =>
  id === 0 ? { ok: false, error: new NotFoundError(id) } : { ok: true, value: "Ada" };

const user = findUser(0);
if (!user.ok) console.log(user.error instanceof NotFoundError);   // true —— 可以检查它属于哪个类
```

上面这段 TypeScript 代码做的事：`class NotFoundError extends Error { … }` 定义了一个错误类 `NotFoundError`。花括号里的 `constructor(id: number)` 是构造函数：每次用这个类造一个错误，它先运行，里面的 `super(…)` 把消息交给父类 `Error`，消息里的 `${id}` 会被换成真正的编号。`InvalidError` 是另一个错误类，什么都没加。`type AppError = NotFoundError | InvalidError;` 定义了一个联合类型：一个 `AppError` 要么是 `NotFoundError`，要么是 `InvalidError`。再下一行定义 `Result<T>`，它要么是 `{ ok: true, value: … }`（成功了，`value` 里是结果），要么是 `{ ok: false, error: … }`（失败了，`error` 里是错误）。`findUser` 是一个箭头函数，返回 `Result<string>`，意思是成功时里面装一个字符串。`id === 0 ? 甲 : 乙` 的意思是“`id` 严格等于 0 就取甲，否则取乙”（`===` 读作“严格相等”）。所以 `findUser(0)` 拿到的是失败的那个对象，里面的 `user.error` 是用 `NotFoundError` 这个类造出来的。最后一行的 `if (!user.ok)` 读作“要是没成功”（`!` 是“非”），它只在这种情况下执行后面那一句：用 `instanceof` 问“这个错误是 `NotFoundError` 类造出来的吗？”，打印出 `true`。

```rust
// Rust —— 同样的设计：一个枚举，每一种失败对应一个变体
use thiserror::Error;

// #[derive(Error)]                           // ❌ error[E0277]: `AppError` doesn't implement `Debug`（AppError 没有实现 Debug）
#[derive(Debug, Error)]
enum AppError {
    #[error("no user with id {id}")]          // 这个变体的错误消息
    NotFound { id: u32 },
    #[error("{field} is invalid")]
    Invalid { field: String },
}

fn find_user(id: u32) -> Result<String, AppError> {
    if id == 0 {
        return Err(AppError::NotFound { id });
    }
    Ok(String::from("Ada"))
}

fn main() {
    let err = find_user(0).unwrap_err();
    println!("{err}");                        // no user with id 0 —— 来自 #[error(…)] 的消息
    println!("{err:?}");                      // NotFound { id: 0 } —— 给程序员看的模样，来自 Debug
    println!("{}", AppError::Invalid { field: String::from("email") });   // email is invalid
}
```

上面这段 Rust 代码做的事：枚举 `AppError` 有两个变体，`NotFound` 带着一个数字 `id`，`Invalid` 带着一个字符串 `field`。`find_user` 的返回类型是 `Result<String, AppError>`：成功时是一个 `String`，失败时是一个 `AppError`。`find_user(0)` 一定失败，`unwrap_err()` 把 `Err` 里的错误取出来交给 `err`（结果要是 `Ok`，它会崩溃，所以只在你确定会失败时用）。接着三次打印：第一行打出错误消息，第二行用 `Debug` 格式（给程序员看的模样）打出变体名和它的字段，第三行直接造一个 `Invalid` 错误，打出它的消息。

几个类组成的联合类型，变成了一个由变体组成的枚举。用 `match` 挑出某个变体，就代替了 `instanceof` 那种检查；而且 `match` 漏掉一个变体，编译器会拒绝。下面这些标注各做了什么：

- `use thiserror::Error;` 把 thiserror 的 **derive**（派生宏）拿进当前文件。派生宏是一种标注，它替你写好一份实现（第 12.1 章会讲它是怎么做的）。有了这一行，`#[derive(Debug, Error)]` 和 `#[derive(Debug, thiserror::Error)]` 的意思完全一样。
- `#[derive(Debug, Error)]` 让这个枚举成为真正的错误类型，办法是实现 `std::error::Error` 这个 trait（能力清单）。trait 规定“一个类型必须会做哪些事”，很像 TypeScript 的接口（interface），第 10 章会讲。JavaScript 有一个 `Error` 类可以继承；Rust 只有这个 trait，实现了它，一个类型才算错误。这个 trait 还要求类型同时实现 `Debug`，所以派生宏里少了 `Debug`，编译器就不答应。
- `#[error("…")]` 给每个变体配一句消息，也就是 `println!("{err}")` 打印出来的那句话。`{id}` 指的是这个变体里名叫 `id` 的字段；如果变体的字段没有名字，就用位置，`{0}` 是它的第一个字段。

### 用 `#[from]` 包住底层的错误

> **📖 名词解释**（这一节的新面孔）
> - **底层错误（lower-level error）**：离系统更近的那层代码交回来的错误，比如“文件不存在”“这段文字不是合法的 JSON”。
> - **Node.js**：在浏览器之外运行 JavaScript 的程序。它自带读写文件的模块。
> - **模块（module）和 `import`**：模块是把相关代码归在一起的一块，拿来就能用。`import` 的意思是“把一个模块拿进来”。
> - **`try` / `catch` / `throw`**：JavaScript 处理错误的写法。`throw` 是抛出一个错误；`try` 里是可能出事的代码，它一抛出错误，程序就跳进 `catch`，错误交给括号里的变量（这里是 `e`）。
> - **JSON**：一种用文字表示数据的格式，`["Ada", "Grace"]` 就是一个装着两个名字的 JSON 数组。
> - **标准库（standard library）**：Rust 自带的那部分代码，`std::io::Error`、`std::fs` 都在里面，不用另外安装。
> - **serde_json**：Rust 里专门读写 JSON 的一个 crate。

到目前为止，这些变体说的都是你自己代码里的失败。另一些失败来自你调用的别的代码：读文件失败时，得到的是一个 `std::io::Error`；解析 JSON 失败时，得到的是一个 `serde_json::Error`。在 JavaScript 里，这类错误会原封不动地穿过你的代码往上走，除非你每一处都亲手包一层。

```js
// JavaScript —— 把底层错误包一层是体力活，每一处调用都要亲手写
import fs from "node:fs";

function readUserFile(path) {
  try {
    return fs.readFileSync(path, "utf8");   // 文件不存在时，它会 throw 一个 Error，它的 code 是 "ENOENT"
  } catch (e) {
    throw new Error("could not read the user file", { cause: e });   // 亲手包一层：原来的 e 存进了 cause
  }
}
```

上面这段 JavaScript 代码做的事：开头一行引入 Node.js 自带的 `fs` 模块（file system，文件系统），读写文件的函数都在里面。函数 `readUserFile` 收一个文件路径 `path`。`try` 里的 `fs.readFileSync(path, "utf8")` 负责读文件：`"utf8"` 是文字的编码方式，名字里的 `Sync` 表示读完才往下走。读成了，`return` 就把文件里的文字交出去。文件不存在时，它不返回结果，而是 `throw` 一个 `Error`，这个错误的 `code` 属性是 `"ENOENT"`（意思是“没有这个文件”）。于是程序跳进 `catch`，变量 `e` 就是那个错误。`throw new Error("could not read the user file", { cause: e })` 造出一个新的 `Error` 并抛出去：第一项是消息，第二项 `{ cause: e }` 把原来的错误存在 `cause`（起因）里。想给错误添一句说明，就得这样一层一层亲手包。

```rust
// Rust —— #[from] 给每一种底层错误配一个变体；包装的活由 ? 来做
use std::error::Error;                       // 那个 trait：有了它才能调用 err.source()
use thiserror::Error;                        // 那个派生宏：名字相同，却是另一种东西，所以不冲突

#[derive(Debug, Error)]
enum AppError {
    #[error("could not read the user file")]
    Io(#[from] std::io::Error),              // 一个 std::io::Error 存在这个变体里
    #[error("the user file is not valid JSON")]
    Json(#[from] serde_json::Error),         // 一个 serde_json::Error 存在这个变体里
}

fn parse_names(text: &str) -> Result<Vec<String>, AppError> {
    Ok(serde_json::from_str(text)?)          // 遇到 Err 时：返回 AppError::Json(error)
}

fn read_names(path: &str) -> Result<Vec<String>, AppError> {
    let text = std::fs::read_to_string(path)?;      // 遇到 Err 时：返回 AppError::Io(error)
    parse_names(&text)
}

fn main() {
    println!("{}", parse_names(r#"["Ada", "Grace"]"#).unwrap()[0]);    // Ada
    let err = read_names("missing.json").unwrap_err();
    println!("{err}");                              // could not read the user file
    println!("{}", err.source().is_some());         // true —— 最初的那个 io::Error 还留在里面
}
```

上面这段 Rust 代码做的事：开头两行都是 `use` 一个叫 `Error` 的东西，名字相同，种类却不同：`std::error::Error` 是标准库里的 trait，`thiserror::Error` 是派生宏，所以两者不冲突。枚举 `AppError` 有两个变体：`Io` 里装一个 `std::io::Error`，`Json` 里装一个 `serde_json::Error`。两个 `#[from]` 各替一种底层错误准备好“装进对应变体”的转换。函数 `parse_names` 把一段文字解析成名字列表（`Vec<String>`）：解析失败时，那里的 `?` 返回 `AppError::Json(错误)`。函数 `read_names` 先读文件，读不成时 `?` 返回 `AppError::Io(错误)`，读成了再交给 `parse_names`。`main` 里第一次调用解析成功，`unwrap()[0]` 取出列表的第一项 `Ada`。第二次要读的文件不存在，`unwrap_err()` 取出错误；`err.source()` 把包在里面的那个 `io::Error` 取出来，所以 `is_some()`（问一句“有没有”）回答 `true`。

`?` 做的不只是把错误往上交。一个函数返回 `Result<Vec<String>, AppError>`，`?` 碰到一个 `Err(e)` 时，会先用一次 `From` 转换把 `e` 变成 `AppError`（第 11 章讲 `From`），再把它返回。`#[from]` 写的就是这个转换：拿 `Io` 变体来说，是一个收下 `std::io::Error`、返回 `AppError::Io(error)` 的函数。它还把这个字段记成错误的起因，`err.source()` 返回的就是它。所以一个函数可以去调用各种会失败的代码，它们失败时交回的错误类型各不相同，而这个函数照旧只返回一种 `AppError`，每一处调用只写一个 `?`。

***

## 整个 crate 共用一个 `Result` 别名

这个 crate 只有一种错误类型，所以 `Result<T, AppError>` 的第二个类型参数（逗号后面那一位，也就是错误类型）从来不用换。你可以用一个**类型别名**把它固定下来，写一次就够。它做的事，和本章开头那段 TypeScript 里的 `type Result<T> = …` 一样：给一个类型起个短名字，并不创造新类型。

> **💡 生活比喻**
> 一所学校的全名可能很长，比如“XX 市第一中学”。老师同学平时只说“一中”。谁都知道“一中”指的就是它：简称没有造出一所新学校，只是换了个叫法。
>
> 对应到程序里：全名是 `Result<T, AppError>`，简称是 `Result<T>`，起简称的那一行就是类型别名。错误类型 `AppError` 已经写死在简称里，所以每个函数签名里只写 `Result<String>` 这样的短名字就够了。

> **📖 名词解释**（这一节的新面孔）
> - **`mod` 和模块**：Rust 把代码分块的办法。`mod error { … }` 把花括号里的代码归成一个模块，第 8 章讲过。
> - **`use crate::error::{AppError, Result};`**：把 `error` 模块里的 `AppError` 和 `Result` 拿到当前模块来用。`crate::` 的意思是“从当前 crate 的根部找起”。
> - **anyhow**：另一个管错误的 crate。它只有一种错误类型 `anyhow::Error`，什么错误都装得下。第 9 章讲过，它是给程序用的。
> - **库（library）和程序（application）**：库是写给别的代码调用的那部分，比如下面的 `error` 和 `users` 两个模块；程序是调用库的那部分，比如 `run` 和 `main`。
> - **`.context("…")`**：anyhow 提供的方法。它把一个错误包上一层，添一句“当时在做什么”的说明，原来的错误仍然留着。
> - **`.downcast_ref::<T>()`**：在 `anyhow::Error` 里找一找“里面装的是不是类型 `T` 的错误”，找到了就把它交出来。

```rust
// Rust —— 把整个 crate 压缩进一个文件
use anyhow::Context;                             // 这一行属于程序那一半；库那一半在后面

mod error {                                      // 真实项目里，它住在 src/error.rs
    use thiserror::Error;

    #[derive(Debug, Error)]
    pub enum AppError {
        #[error("no user with id {id}")]
        NotFound { id: u32 },
        #[error("could not read the user file")]
        Io(#[from] std::io::Error),
    }

    pub type Result<T> = std::result::Result<T, AppError>;   // 错误类型固定了；T 仍然是自由的
}

mod users {                                      // 真实项目里，它住在 src/users.rs
    use crate::error::{AppError, Result};        // 每个模块都写这一行：把枚举和别名拿进来

    pub fn find_user(id: u32) -> Result<String> {      // Result<String, AppError> 的简写
        if id == 0 {
            return Err(AppError::NotFound { id });
        }
        Ok(String::from("Ada"))
    }

    pub fn read_user_file(path: &str) -> Result<String> {
        Ok(std::fs::read_to_string(path)?)       // io::Error → AppError::Io
    }
}

fn run() -> anyhow::Result<()> {                  // 程序这一半：用 anyhow::Result，不用那个别名
    let name = users::find_user(0).context("could not start")?;   // AppError → anyhow::Error
    println!("{name}");
    Ok(())
}

fn main() {
    println!("{}", users::read_user_file("missing.json").unwrap_err());   // could not read the user file
    if let Err(err) = run() {
        println!("{err}");                       // could not start
        println!("{}", err.downcast_ref::<error::AppError>().is_some());   // true —— 最初那个错误还在里面
    }
}
```

上面这段 Rust 代码做的事：整个 crate 被压缩进一个文件，分成三块。`mod error { … }` 是第一块：定义枚举 `AppError`，再定义别名 `Result<T>`，等号右边写着它的全称 `std::result::Result<T, AppError>`。`mod users { … }` 是第二块：开头一行把枚举和别名拿进来，然后两个函数的返回类型都只写短短的 `Result<String>`。最后是程序那一半：`run` 返回的是 `anyhow::Result<()>`，不是那个别名。它调用 `users::find_user(0)`，结果一定失败；`.context("could not start")` 给错误添一句说明，`?` 把它交出去。`main` 里先打印读文件失败的错误，再打印 `run` 交回来的错误和那句说明；最后一行的 `.downcast_ref` 是在 `anyhow::Error` 里找一找“里面是不是还装着一个 `AppError`”，答案是 `true`。

要写全称 `std::result::Result`，是因为在别名自己的定义里，`Result` 这个名字已经指的是别名自己了。在 `users` 模块里，这个别名挡住了标准库的 `Result`：那里的 `Result<T>` 永远表示 `Result<T, AppError>`，想写一个错误类型不同的结果，就得写全称 `std::result::Result<T, E>`。模块是第 8 章的内容，这里要紧的是布局：枚举和别名只在 `error` 里定义一次，其他每个模块开头都写一行 `use crate::error::{AppError, Result};`。这样一来，每个函数都用同一种类型失败，`?` 在它们之间传递错误时不需要任何转换代码；这个枚举就是一张目录，列出所有可能出错的事；函数签名也都很短。很多 crate 直接把这个类型叫 `Error`；这里用 `AppError`，是为了和 `std::error::Error` 区分开。

***

## thiserror 还是 anyhow？

第 9 章介绍过给程序用的 `anyhow`。`thiserror` 给你一个自己的错误类型，就像一个项目自己的 `Error` 子类（用 `extends Error` 接在它后面的类），调用的人可以检查它。`anyhow` 给你的则是一种什么都能装的错误类型：它带着一句消息，还留着原来的错误，就像 `throw new Error("…", { cause: e })` 做的那样。在上一个代码块里，只有最上层的 `run` 用了 `anyhow::Result`；两个模块返回的都是 `AppError`。

> **💡 生活比喻**
> 对外营业的柜台，开出的单据只有固定的几种：“缺货”“地址有误”“已签收”。顾客看一眼单据，就知道下一步该怎么办。你自己家里的记事本就没有这些规矩，写一句“快递没到，因为门牌号写错了”就够。
>
> 对应到程序里：柜台是库 crate，单据是它的 `thiserror` 错误枚举，顾客是调用它的代码，可以按变体作出不同的反应；家里的记事本是程序自己用的 `anyhow::Error`，只记一段消息和原因，没有人需要按种类区分它。

| | `thiserror` | `anyhow` |
|---|---|---|
| 你要写的 | 一个错误枚举，每个变体一句消息 | 不用写错误类型：`anyhow::Error` 什么错误都能装 |
| 调用的人 | 可以 `match` 各个变体 | 得到一句消息和一串原因 |
| 往上走时添一句说明 | 亲手加一个新变体 | `.context("…")` |
| 为谁准备 | 给别的代码调用的库 crate | 程序、脚本、试验用的小原型 |

**经验法则：** 给别的代码调用的东西，也就是库 crate，返回它自己的 `thiserror` 错误类型，这样调用的人可以针对单独某一个变体作出反应。程序在靠近 `main` 的函数里用 `anyhow::Result`，调用库时只写一个普通的 `?`；想添一句说明，就像 `run` 那样写 `.context("…")?`。只要一个错误类型实现了 `std::error::Error`，`anyhow::Error` 就能由它变过来（前提是它同时满足 `Send + Sync + 'static`，这是一个技术条件，这里的类型都满足）。`run` 里的转换不用你写一行代码，只因为 `AppError` 派生了 `Error`。

***

## 用备用值恢复

大多数错误用 `?` 往上交。可要是无论碰到哪种错误，都该换成同一个备用值，`Result` 有几个现成的快捷写法。

> **📖 名词解释**（这一节的新面孔）
> - **备用值（fallback）**：事情没办成时改用的那个值，比如端口读不出来时，就先用 8080。
> - **解析（parse）**：把一段文字按规矩读成一种数据，比如把 `"8081"` 读成数字 8081。读不成，就叫解析失败。
> - **端口（port）**：程序通过网络和别的程序联系时用到的一个数字编号。
> - **`NaN`**：JavaScript 里“这不是一个数字”的特殊值，Not a Number 的缩写。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。写法是 `|err| …`，相当于 JavaScript 的 `(err) => …`。第 12 章会讲。

```js
// JavaScript —— 解析失败时用一个备用值
function parsePort(text) {
  const port = Number.parseInt(text, 10);
  return Number.isNaN(port) ? 8080 : port;    // 解析失败，就改用备用值
}

console.log(parsePort("8081"));     // 8081
console.log(parsePort("oops"));     // 8080
```

上面这段 JavaScript 代码做的事：函数 `parsePort` 收一段文字 `text`，`Number.parseInt(text, 10)` 按十进制把它读成一个整数，第二个参数 `10` 的意思就是“十进制”。读不成时它不报错，而是给出 `NaN`。`Number.isNaN(port) ? 8080 : port` 的意思是“`port` 是 `NaN` 就取 8080，否则取 `port`”。所以 `"8081"` 读成了 8081；`"oops"` 读不出来，得到备用值 8080。

```rust
// Rust —— unwrap_or、unwrap_or_else 和 map_or：用备用值，又没有 unwrap() 的崩溃
fn main() {
    let safe = "oops".parse::<u16>().unwrap_or(8080);          // Ok 里的值，或者备用值
    let logged = "oops".parse::<u16>().unwrap_or_else(|err| {  // 备用值可以看一眼错误再算
        println!("using the default port: {err}");             // using the default port: invalid digit found in string
        8080
    });
    println!("{safe} {logged}");                               // 8080 8080
    let label = "8081".parse::<u16>().map_or("closed", |p| if p < 1024 { "system" } else { "open" });
    println!("{label}");                                     // open
}
```

上面这段 Rust 代码做的事：三处都调用 `parse::<u16>()`，它把一段文字解析成一个 `u16`（一种整数类型），结果是一个 `Result`。`"oops".parse::<u16>().unwrap_or(8080)` 解析失败，直接取备用值 8080，连错误看都不看。`unwrap_or_else(|err| { … })` 把错误交给一个闭包：闭包先把错误打印出来，再交出 8080。最后的 `map_or` 用在解析成功的 `"8081"` 上：闭包收到 8081，因为它不小于 1024，交出 `"open"`。

`unwrap_or(value)` 返回 `Ok` 里的值；碰到任何 `Err`，就返回你给的那个值。`unwrap_or_else(|err| …)` 让一个闭包来算出备用值，所以它能看一眼错误。`map_or(default, |value| …)` 把 `Ok` 里的值变成别的东西，碰到 `Err` 就返回默认值。只想处理某一个变体、其余的照旧往上交，就对它 `match`，最后一个分支写 `Err(err) => Err(err)`。

> 📌 **另请参阅：** [第 9 章 — 错误处理](ch09-error-handling.md) 介绍了 `Result`、`?`，也第一次介绍了 `thiserror` 和 `anyhow`；[第 11 章 — From 和 Into trait](ch11-from-and-into-traits.md) 讲 `From`，也就是 `#[from]` 替你写的那种转换。

***
