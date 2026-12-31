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

### 进阶：调用的人怎样只接住一种错误

前面说过，用 `match` 挑出某个变体，可以代替 `instanceof` 那种检查。这一节看一个真正用上它的地方。调用的人接到一个错误，只想对其中的 `NotFound` 作出反应。别的错误不归它管，原样往上交。先看 JavaScript 怎么写。`findUser` 是“找用户”，`greet` 是“打招呼”。

> **📖 名词解释**（这一节的新面孔）
> - **`throw`**：抛出一个错误。程序从这一行跳出去，去找有没有人接。
> - **`try` / `catch`**：`try { … }` 里放可能出事的代码。它一抛出错误，程序就跳进 `catch (e) { … }`，错误交给括号里的 `e`。接住以后怎么办，写在 `catch` 的花括号里。
> - **`format!`**：像 `println!`，只是不打印。它把拼好的句子交回来。第 3 章讲过。
> - **不带字段的变体**：像 `Invalid,` 这样，名字后面只跟一个逗号。它表示“出了这一种错”，身上不带任何东西。本章开头的两个变体都带字段，这种写法在这里是第一次出现。

```js
// JavaScript —— 两种错误各是一个类，findUser 把它们抛出去
class NotFoundError extends Error {
  constructor(id) { super(`no user with id ${id}`); this.id = id; }
}
class InvalidError extends Error {}

function findUser(id) {
  if (id === 0) throw new NotFoundError(id);     // 0 号：找不到用户
  if (id > 1000) throw new InvalidError("id is invalid");   // 编号太大
  return "Ada";
}
```

上面这段 JavaScript 代码做的事，逐行看。行号把第一行注释算进去。

- 第 2 到 4 行是错误类 `NotFoundError`（找不到）。它和本章开头 TypeScript 里的那一个很像，多了一句 `this.id = id`。`this` 指正在造的这个错误对象。这一句把找不到的编号记在错误身上，接到的人读得到。
- 第 5 行是另一个错误类 `InvalidError`（不合法），什么都没加。第 7 到 11 行是 `findUser`。它收一个编号 `id`，`===` 相当于 Rust 的 `==`。
- 编号是 0，就用 `throw` 抛出 `NotFoundError`。编号大于 1000，就抛出 `InvalidError`，括号里是它的消息 `id is invalid`（编号不合法）。其余情况交回 `"Ada"`。

```js
// JavaScript —— greet 只接住 NotFoundError，别的错误照样往上抛
function greet(id) {
  try {
    return `hello, ${findUser(id)}`;
  } catch (e) {
    if (e instanceof NotFoundError) return `hello, guest (${e.id})`;   // 认得这一种：换个称呼
    throw e;                                    // 别的错误不归我管：原样往上抛
  }
}

console.log(greet(7));     // hello, Ada
console.log(greet(0));     // hello, guest (0)
```

上面这段 JavaScript 代码做的事，逐行看。

- 第 2 到 9 行是 `greet`。它是调用 `findUser` 的函数，也就是调用的人。`try` 里调用 `findUser(id)`。成功了，用模板字符串拼出 `hello, 名字` 交回去。失败了，程序跳进 `catch`，`e` 就是那个错误。
- `if (e instanceof NotFoundError)` 问一句：是找不到用户吗？是，就不往上抛，交回一个默认称呼 `hello, guest (编号)`。`guest` 是“客人”。`e.id` 就是记在错误身上的那个编号。不是，说明是别的错误，`throw e` 把它原样往上抛。
- 最后两行：`greet(7)` 成功，打印 `hello, Ada`。`greet(0)` 找不到，打印 `hello, guest (0)`。

Rust 这边分三段。三段是同一个文件 `src/main.rs` 的前后三段，接起来就是一个完整的 `src/main.rs`。第一段是错误类型，和本章开头的差不多，只是 `Invalid` 不带字段了。

```rust,ignore
// Rust —— 第一段：两种失败收在一个枚举里
use thiserror::Error;

#[derive(Debug, Error)]
enum AppError {
    #[error("no user with id {id}")]
    NotFound { id: u32 },
    #[error("id is invalid")]
    Invalid,
}
```

上面这段 Rust 代码做的事：第 6 到 7 行是变体 `NotFound`（找不到）。它带着一个编号 `id`。第 8 到 9 行是变体 `Invalid`（不合法）。它不带字段，写法见上面的名词解释。它的消息写死成 `id is invalid`。带字段的写法本章开头讲过。

第二段是 `find_user`，接在第一段后面，中间空一行：

```rust,ignore
fn find_user(id: u32) -> Result<String, AppError> {
    if id == 0 { return Err(AppError::NotFound { id }); }
    if id > 1000 { return Err(AppError::Invalid); }
    Ok(String::from("Ada"))
}
```

上面这段 Rust 代码做的事：它和 JavaScript 的 `findUser` 一一对应。编号是 0，交回 `Err(AppError::NotFound { id })`。编号大于 1000，交回 `Err(AppError::Invalid)`。其余情况交回 `Ok`，里面是 `"Ada"`。两个 `if` 都写得下，就各写成了一行。花括号里的 `return` 照样管用。

第三段是 `greet` 和 `main`，接在第二段后面，中间空一行：

```rust,ignore
fn greet(user_id: u32) -> Result<String, AppError> {
    match find_user(user_id) {
        Ok(name) => Ok(format!("hello, {name}")),
        Err(AppError::NotFound { id }) => Ok(format!("hello, guest ({id})")),
        Err(other) => Err(other),
    }
}
fn main() {
    println!("{}", greet(7).unwrap());          // hello, Ada
    println!("{}", greet(0).unwrap());          // hello, guest (0)
    println!("{}", greet(5000).unwrap_err());   // id is invalid
}
```

上面这段 Rust 代码做的事，逐行看。这一段第一行就是代码，行号从它数起。

- 第 1 行是 `greet` 的签名。它自己也可能失败，所以返回类型也写着 `Result<String, AppError>`。`user_id`（用户编号）是交进来的参数。第 2 行对 `find_user(user_id)` 的结果做 `match`，三个分支对应三种情况。
- 第 3 行 `Ok(name)` 是成功。用 `format!` 拼出 `hello, {name}`，装进 `Ok` 交回去。`{name}` 的位置会换成名字，和 `println!` 里的 `{}` 一样。
- 第 4 行 `Err(AppError::NotFound { id })` 只对得上 `NotFound` 这一种变体。花括号里的 `id` 把变体里存的编号取了出来。于是交回默认称呼 `hello, guest (编号)`。交回的是 `Ok`，因为对 `greet` 来说，用默认称呼打招呼这件事办成了。
- 第 5 行 `Err(other)` 对得上其余的变体。`Err(other)` 把那个错误原样交上去。第 2 到 6 行这一整句是函数里的最后一句话，它的值就是函数交回的值。第 4 章讲过这种不写分号、不写 `return` 的写法。第 9 章写的是 `Err(error) => return Err(error)`，意思一样。
- 第 9 到 11 行打印三次调用。`greet(5000)` 得到的 `Invalid` 被 `greet` 原样交了上来。`unwrap_err()` 把它取出来，消息是 `id is invalid`。

想亲眼看，照第 2 章的办法做：

1. 把输入法切到英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。中文输入法打出来的括号、引号、分号，电脑不认。
2. 看一眼终端的提示符。提示符是终端最后那一行以 `PS` 开头的内容。它的最后要是 `hello`。不是的话，用文件资源管理器打开 `hello` 文件夹，在地址栏输入 `powershell`，按回车。终端就开在 `hello` 里了。
3. 把三段接起来，换进 `hello` 项目的 `src/main.rs`。它用到 thiserror，先运行一次 `cargo add thiserror`，再运行 `cargo run`。屏幕上是三行，和第三段注释写的一样。

对照一下，有两处不同。JavaScript 的 `instanceof` 只能问“是不是这个类”。想用错误里的编号，得先在类里自己存一份，就是 `this.id = id`。Rust 的变体本来就能装东西。模式 `AppError::NotFound { id }` 一步做完了两件事：认出是哪一种，把里面的 `id` 取出来。另一处是：`greet` 里不能写 `let name = find_user(user_id)?;`。`?` 不挑，一碰到 `Err`，不管是哪一个变体，它都立刻往上交。想只接住一种，就得自己 `match`。

**关键要点**：调用的人用 `match` 挑出自己关心的变体，还能把变体里的字段取出来用。其余的错误，靠最后一个分支 `Err(other) => Err(other)` 原样往上交。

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

## 进阶：为什么要整个 crate 只用一种错误类型

这一章开头就说了要做的事：整个 crate 只用一个错误枚举，配一个短短的 `Result` 别名。前面几节给你看了做法。这一节用最简单的话说清楚为什么要这样做。分三步说：先看各交各的会怎样，再看定成一种的好处，最后说 `Result` 别名是什么。

### 各交各的错误，`?` 就处处卡住

先想象一个 crate 里有两个函数。它们各定各的错误类型，互不相干。`parse_port`（解析端口）用 `parse` 把一段文字变成数字，第 2 章讲过 `parse`。它失败时交回的错误叫 `ParseIntError`。`start`（启动）读一个设置文件，失败时交回 `io::Error`。`start` 还要调用 `parse_port`，把两件事连起来。

```rust,ignore
// Rust —— ❌ 两个函数各交各的错误，start 里的 ? 卡住了
fn parse_port(text: &str) -> Result<u16, std::num::ParseIntError> {
    Ok(text.parse::<u16>()?)
}
fn start() -> Result<u16, std::io::Error> {            // 签名里写的错误是 io::Error
    let text = std::fs::read_to_string("setting.txt")?;   // 失败时交回 io::Error，对得上
    Ok(parse_port(&text)?)                             // ❌ 这里的 ? 要把 ParseIntError 换成 io::Error
}
fn main() {
    println!("{:?}", start());
}
```

上面这段 Rust 代码做的事：`start` 先读文件 `setting.txt`，再把读到的文字交给 `parse_port`。它编译不过。报错的前两行：

```text
error[E0277]: `?` couldn't convert the error to `std::io::Error`
 --> src/main.rs:7:25
```

第一行是结论：`?` 没法把错误换成 `io::Error`。`couldn't convert` 是“换不成”。编号 `E0277`，第 11 章的错误一见过的就是它。第二行是地点：第 7 行，`start` 里的第二个 `?` 所在的那一行。整个代码框里有三个 `?`：第 3 行一个，第 6 行一个，第 7 行一个。代码框第一行是注释。

为什么卡住，分三步想。

- 第 6 行的 `?` 拿到一个 `io::Error`。签名里说的错误也是 `io::Error`。同一种类型，原样往上交，没问题。
- 第 7 行的 `?` 拿到的是一个 `ParseIntError`。可签名里只写得下一种错误：`io::Error`。它只好去找 `From`，想把 `ParseIntError` 换成 `io::Error`。
- 找不到。第 11 章说过：出错时，`?` 会去找 `From`。找到了，才把错误换成函数要交回的类型。这里没有这一份。

那怎么办？补一份 `From<ParseIntError> for io::Error` 行不行？不行。`io::Error` 是标准库的类型，不是你写的。第 11 章的错误三说过：别人的类型，你补不了 `From`。

剩下的办法有两个，都不好过。一个是在 `parse_port(&text)` 前面写 `.map_err(…)`，亲手把错误换一种，第 9 章讲过它。这样第 7 行是通了，可是每一处这样的调用都要写一遍，函数一多就很乱。另一个是把 `start` 的签名改成 `Result<u16, ParseIntError>`。这样第 7 行的 `?` 通了，第 6 行的 `?` 又卡住：它拿到的是 `io::Error`，换不成 `ParseIntError`。签名里只写得下一种错误，两种错误总有一种卡住。两个函数就已经这样。十个函数、五十处 `?` 呢？所以“各交各的”这条路走不远。

### 定一种，大家统一

还记得本章开头的比方吗？错误枚举是一张“问题件登记表”，每一栏是一个变体。经手的员工是你写的函数。现在换个想法：要是每个员工都自己造一张表呢？先说“上一级”是谁。员工把表交上去，是交给调用他的那个函数。那个函数就是上一级，比如这里的 `start`。

- 每个人的表格式都不一样。上一级收到时，手里是各种格式的表。想认出是哪一种问题，得一张一张翻。
- 上一级自己也要交一张表给更上一级。他只能用一种格式交上去。选了哪一种，手里别的格式的表都得先照着它重抄一遍。

所以快递站只用一张登记表。一个包裹不管在哪一步出了问题，经手的员工都只在同一张表的对应栏里打勾。上一级拿到手，永远是同一种表。

对应到程序里：

- 一张登记表，是整个 crate 共用的错误枚举，比如 `AppError`。每个函数签名里的错误类型，都写它：`Result<成功的类型, AppError>`。
- 每一栏，是一个变体。底层交回来的错误各有一栏，栏上带着 `#[from]`：`io::Error` 装进 `Io`，`ParseIntError` 装进 `NotANumber`。
- 在对应的那一栏打勾，是 `?` 把底层错误装进变体。上一级拿到的永远是同一种表，所以它的每一处 `?` 都有路，每处调用只写一个 `?`。

前面 `read_names` 那段代码就是这样。`read_names` 就是这里的 `start`。`parse_names` 就是这里的 `parse_port`。两个函数的返回类型都是 `Result<Vec<String>, AppError>`。两个 `?` 都通了。

统一以后，还有两样好处。调用这个 crate 的人，只需要认识 `AppError` 一种。看一眼枚举，就知道可能出哪几种错。想对其中一种作出反应，就 `match` 那个变体，前面“调用的人怎样只接住一种错误”那一节写过。另一样是：多了一种会失败的调用，给枚举加一个变体就行。那些写着 `?` 的地方，不用改。

### `Result` 别名：给常用的长名字起个简称

定下一种错误类型以后，每个函数签名都长一个样：`Result<String, AppError>`、`Result<u16, AppError>`、`Result<Vec<String>, AppError>`。逗号后面永远是 `AppError`。每个函数都写一遍，又长又重复。

换一个比方，本章前面打过的：一所学校的全名很长，平时只说“一中”。简称没有造出一所新学校，只是换了个叫法。`Result` 别名做的就是这个：

```rust,ignore
// Rust —— 起简称的一行：等号右边是全名，左边是简称
pub type Result<T> = std::result::Result<T, AppError>;
```

上面这段 Rust 代码做的事：`type` 是“起别名”的关键字。`pub` 让别的模块也能用这个简称。这一行从等号右边往左读。右边 `std::result::Result<T, AppError>` 是全名。左边 `Result<T>` 是简称。`T` 还是一个空格：成功时装什么类型，各个函数自己填。错误那一位已经写死成 `AppError` 了。为什么右边要写全称，前面讲过：在这个简称自己的定义里，`Result` 这个名字已经指的是它自己了。

它是简称，不是新类型。眼见为实：

```rust
// Rust —— 简称和全名是同一个类型：同一个值，换着叫都行
type Result<T> = std::result::Result<T, std::num::ParseIntError>;

fn main() {
    let short: Result<u16> = "8080".parse();         // 用简称
    let full: std::result::Result<u16, std::num::ParseIntError> = short;   // 用全名接住它
    println!("{full:?}");                            // Ok(8080)
}
```

上面这段 Rust 代码做的事，逐行看。行号把第一行注释算进去。为了短，错误类型用了 `ParseIntError`，道理和 `AppError` 一样。

- 第 2 行起简称。从这一行往后，这个文件里的 `Result<T>` 指的就是 `Result<T, ParseIntError>`。
- 第 5 行用简称给 `short` 标类型。`short` 是“短的”，这里指用简称写的那个变量。`"8080".parse()` 解析成功，得到 `Ok(8080)`。这里的 `parse()` 后面没有写 `::<u16>()`。前面 `parse::<u16>()` 是在后面告诉它要变成哪种数字。这里等号左边写明了 `Result<u16>`，它就知道该变成 `u16`。第 3 章用的就是在左边写明类型的写法。告诉它一次就够。
- 第 6 行用全名给 `full` 标类型，把 `short` 交给它。`full` 是“全的”。第 7 行打印，结果是 `Ok(8080)`。第 6 行能接得住，说明两个名字指的是同一个类型。要是 `Result<u16>` 是一个新类型，把 `short` 交给 `full` 就会报错：类型对不上。

所以写了别名的模块里，两种写法是同一个东西。`Result<String>` 短，平时就写它。有一点要记住：想换一种错误类型的时候，别名帮不上忙。那时得写全称 `std::result::Result<String, 另一种错误>`。这一章后面的“进阶：这一章常见的三个错误”里，错误二是紧跟它的一件事。那是起了别名以后，还照老样子给 `Result` 写两个类型。

**关键要点**：整个 crate 只用一种错误类型。这样每一处 `?` 都有路可走，调用的人也只需要认识一种错误。`Result` 别名只是给常用的长名字起简称，不是新类型。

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

***

## 进阶：这一章常见的三个错误

这一章的报错，多半出在 `?` 身上：它想把一个错误交上去，却找不到路。下面三个，几乎人人都会遇到一次。错误一是 `?` 要换一种错误，枚举里却没有装它的变体。错误二是用了 `Result` 别名，还给它写了两个类型。错误三是枚举没成为“真正的错误类型”。看报错还是只看三处。`error:` 那行是结论。`-->` 那行是地点。代码下面的箭头指出位置。

下面几段代码用到 thiserror。先做准备，三步。前面在 `hello` 里运行过 `cargo add thiserror` 的话，第 3 步不用再做：

1. 把输入法切到英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。中文输入法打出来的括号、引号、分号，电脑不认。
2. 看一眼终端的提示符。提示符是终端最后那一行以 `PS` 开头的内容，第 2 章讲过。它的最后要是 `hello`。不是的话，用文件资源管理器打开 `hello` 文件夹，在地址栏输入 `powershell`，按回车。
3. 运行下面这一条：

```bash
$ cargo add thiserror
```

屏幕上会多出几行，其中有一行 `Adding thiserror v2.0.28 to dependencies`（把 thiserror 加进依赖）。你的电脑上版本号可能更新一些。它把 thiserror 记进了 `Cargo.toml`。`cargo add` 第 9 章说过，相当于 JavaScript 项目里的 `npm install`。

下面几段是写错的代码，看它错在哪就行。想亲眼看报错，就把它换进 `hello` 项目的 `src/main.rs`，运行一次 `cargo run`，看完换回下一段。第一行中文注释可以不打，不打的话报错里的行号各减 1。为了省地方，下面几段代码中间没空行，`main` 也写成了一行。想亲眼看报错，就照原样抄，不要自己加空行。多一行，报错里的行号就多 1。

### 错误一：枚举里没有能装下这种错误的变体

```rust,ignore
// Rust —— ❌ ConfigError 能装 io::Error，却没有哪一栏装 ParseIntError
use thiserror::Error;
#[derive(Debug, Error)]
enum ConfigError {
    #[error("could not read the config file")]
    Io(#[from] std::io::Error),
}
fn read_port(text: &str) -> Result<u16, ConfigError> {
    Ok(text.parse()?)
}
fn main() { println!("{}", read_port("http").unwrap_err()); }
```

上面这段 Rust 代码做的事：`ConfigError`（配置错误）是这个 crate 的错误类型。它只有一栏 `Io`，带着 `#[from]`，装的是 `io::Error`。`read_port`（读端口）收一段文字，想把 `text.parse()` 变成数字。失败时交回的是 `ParseIntError`。可它编译不过。报错很长，只留下要紧的几行：

```text
error[E0277]: `?` couldn't convert the error to `ConfigError`
 --> src/main.rs:9:20
  |
9 |     Ok(text.parse()?)
  |             -------^ the trait `From<ParseIntError>` is not implemented for `ConfigError`
help: the trait `From<ParseIntError>` is not implemented for `ConfigError`
      but trait `From<std::io::Error>` is implemented for it
  = help: for that trait implementation, expected `std::io::Error`, found `ParseIntError`
```

按三处来看。代码框第一行是注释，`?` 在第 9 行。

- **结论**（第一行）：`?` 没法把错误换成 `ConfigError`。`couldn't convert` 是“换不成”。
- **地点**（第二行）：`src/main.rs:9:20`，第 9 行，`?` 所在的那一行。Windows 上这个路径写成 `src\main.rs`，斜杠的方向相反。
- **箭头**：`-------` 这 7 个减号画在 `parse()` 下面，从 `parse` 的 `p` 到右括号。`^` 指着 `?`。旁边那句是说：`From<ParseIntError>` 这张清单，`ConfigError` 没有实现。

后三行是同一段 `help`（帮助）：第一行以 `help:` 开头，后两行接着它，行首没有这个词。它们说得更直白。`help:` 那行还是那句：`ConfigError` 没有 `From<ParseIntError>`。`but …` 那行说：它倒是有 `From<std::io::Error>`。最后那行说：那一条路只认 `io::Error`，来的却是 `ParseIntError`。`expected` 是“要的是”，`found` 是“找到的是”。

引文有两处省略，所以屏幕上这一段比书上多 13 行。第一处在箭头那行后面：先是 3 行，说 `?` 左边这个结果的错误类型是 `ParseIntError`。再是 6 行 `note`（说明），指着第 4 行的 `enum ConfigError`，说的还是“没有 `From<ParseIntError>`”。第二处在 `but …` 那行后面：4 行，指着第 6 行的 `Io(#[from] std::io::Error),`。

为什么错：`#[from]` 是“一种底层错误，配一个变体”。`parse` 失败时交回 `ParseIntError`。枚举里没有装它的变体，`?` 就不知道该把它装进哪里。怎样改：给 `ParseIntError` 加一个带 `#[from]` 的变体。下面这段只是枚举，不是整个文件。把它换进写错那段代码里枚举的位置：从 `use thiserror::Error;` 的下一行起，到 `}` 为止。换完，`read_port` 和 `main` 一个字不用动：

```rust,ignore
// Rust —— ✅ 给 ParseIntError 加一个带 #[from] 的变体
use thiserror::Error;
#[derive(Debug, Error)]
enum ConfigError {
    #[error("could not read the config file")]
    Io(#[from] std::io::Error),
    #[error("the port is not a number: {0}")]
    NotANumber(#[from] std::num::ParseIntError),
}
```

上面这段 Rust 代码做的事：和写错的那段比，只多了第 7、8 两行。第 7 行是变体的消息。`{0}` 指变体的第一个字段，本章开头讲过。它会把 `ParseIntError` 自己的那句话也印出来。第 8 行是新变体 `NotANumber`（不是数字），带着 `#[from]`，装的是 `ParseIntError`。换完编译就过了。第 9 行的 `text.parse()` 没有写 `::<u16>()`。函数的返回类型里写着 `u16`，`parse` 就知道该变成什么。前面“为什么要整个 crate 只用一种错误类型”那一节说过。再运行 `cargo run`，屏幕上是 `the port is not a number: invalid digit found in string`（端口不是数字：文字里有变不成数字的字符）。

以后再见到 `couldn't convert the error`（换不成这个错误），先看两样东西。一样是函数返回类型里的错误类型。另一样是 `?` 左边那个错误的类型。再到枚举里找一找：有没有一个带 `#[from]` 的变体，装着后一种。加变体的时候，别忘了给它配一句 `#[error("…")]`。忘了的话，thiserror 会报一行 `error: missing #[error("...")] display attribute`（缺了写消息的标注），箭头指着那个变体。

### 错误二：用了 `Result` 别名，还给它写了两个类型

```rust,ignore
// Rust —— ❌ 定义了别名以后，还给 Result 写了两个类型参数
use thiserror::Error;
#[derive(Debug, Error)]
enum AppError {
    #[error("no user with id {id}")]
    NotFound { id: u32 },
}
type Result<T> = std::result::Result<T, AppError>;
fn first_user() -> Result<String, AppError> { Ok(String::from("Ada")) }
fn main() {
    println!("{:?}", first_user());
}
```

上面这段 Rust 代码做的事：第 8 行起了简称 `Result<T>`。前面是把它写在 `mod error` 里，再用 `use` 拿进来。这里为了短，直接写在文件最上面，道理一样。第 9 行是 `first_user`（第一个用户）的签名。它交回一个 `Result<String>`，里面永远是 `"Ada"`。可签名里的 `Result` 写了两个类型。报错只留下要紧的几行：

```text
error[E0107]: type alias takes 1 generic argument but 2 generic arguments were supplied
 --> src/main.rs:9:20
  |
9 | fn first_user() -> Result<String, AppError> { Ok(String::from("Ada")) }
  |                    ^^^^^^       ---------- help: remove the unnecessary generic argument
  |                    expected 1 generic argument
note: type alias defined here, with 1 generic parameter: `T`
```

编号 `E0107`，这一章前面没见过。它的意思是：类型参数的个数不对。第一行翻译过来是“这个别名只收 1 个类型参数，你却给了 2 个”。`type alias` 是“类型别名”。`generic argument` 是“类型参数”，也就是前面说的类型里的空格。

- **结论**（第一行）：见上。
- **地点**（第二行）：第 9 行，`Result` 这个词开头的位置。
- **箭头**：`^^^^^^` 这 6 个 `^` 画在 `Result` 下面。`----------` 这 10 个减号从 `AppError` 前面的逗号开始，到 `AppError` 的最后一个字母为止。连逗号和中间的空格，一共 10 个字符。旁边的 `help` 说：把这个多余的类型参数去掉。`remove` 是“去掉”，`unnecessary` 是“多余的”。下一行 `expected 1 generic argument` 是“它只等 1 个”。

最后一行是 `note`（说明）：这个别名是在这儿定义的，它只有 1 个类型参数 `T`。引文省了两处，屏幕上比书上多 5 行。一处是 `----------` 那行和 `expected …` 那行之间，屏幕上多一行，只有一个 `|`。另一处在 `note` 那行后面：4 行，指着第 8 行的 `type Result<T>`。

为什么错：第 8 行起了别名以后，这个文件里的 `Result` 指的就是别名。它只收 1 个类型参数。第 9 行却照老样子写了两个。前面几段代码里 `Result<String, AppError>` 是对的，因为那些代码没起别名。那里的 `Result` 是标准库的，收两个。怎样改：把 `, AppError` 去掉，写 `Result<String>`。错误类型已经在别名里了，不用再写。真要换一种错误类型，就写全称 `std::result::Result<String, 另一种错误>`。

### 错误三：枚举没成为“真正的错误类型”

本章开头说过：`#[derive(Debug, Error)]` 让枚举成为真正的错误类型。少了它会怎样？这一段不用 thiserror。

```rust,ignore
// Rust —— ❌ ConfigError 只派生了 Debug，它还不是“真正的错误类型”
#[derive(Debug)]
enum ConfigError {
    Unreadable,
}
fn load() -> Result<String, Box<dyn std::error::Error>> {
    let text: Option<String> = None;
    Ok(text.ok_or(ConfigError::Unreadable)?)
}
fn main() { println!("{}", load().unwrap_err()); }
```

上面这段 Rust 代码做的事：`ConfigError` 是一个普通的枚举，只派生了 `Debug`。它只有一栏 `Unreadable`（读不了）。`load`（读取）答应交回一段文字。它的错误类型写的是 `Box<dyn std::error::Error>`，就是第 9 章的大信封 `Box<dyn Error>`，这里写的是全名。`text` 本该是一段文字，这里是空的。`ok_or` 第 9 章讲过：手里是 `None`，就造一个 `Err`。所以第 8 行的 `?` 拿到的是 `Err(ConfigError::Unreadable)`。它要把这个错误装进大信封，再往上交。可它编译不过：

```text
error[E0277]: `?` couldn't convert the error: `ConfigError: std::error::Error` is not satisfied
 --> src/main.rs:8:43
  |
8 |     Ok(text.ok_or(ConfigError::Unreadable)?)
  |             ------------------------------^ the trait `std::error::Error` is not implemented for `ConfigError`
  |
note: `ConfigError` needs to implement `std::error::Error`
  = note: required for `Box<dyn std::error::Error>` to implement `From<ConfigError>`
```

编号还是 `E0277`。第一行和错误一的有点像，结尾多了一句：`ConfigError: std::error::Error` is not satisfied。这句的说法第 10 章的错误二见过，意思是“约束没满足”。放这儿就是说：`ConfigError` 没有照 `std::error::Error` 这张清单做。

- **结论**（第一行）：`?` 没法把这个错误换过去，因为 `ConfigError` 没实现 `Error` 这个 trait。
- **地点**（第二行）：第 8 行，`?` 所在的那一行。
- **箭头**：30 个减号从 `ok_or(` 开始，画到 `Unreadable)` 的右括号为止，盖住 `ok_or(ConfigError::Unreadable)` 这一整段。`^` 指着 `?`。旁边那句是说：`std::error::Error` 这个 trait，`ConfigError` 没有实现。

最后两行是 `note`（说明）。第一行直说原因。第二行说的是大信封为什么要管这件事：大信封要能由 `ConfigError` 变过来，靠的是 `From<ConfigError>` 这条路。`required for` 是“……需要它”。这条路，只给实现了 `Error` 的类型开。

引文省了三处，屏幕上比书上多 10 行。第一处在开头那个 `|` 后面。屏幕上先是第 6 行 `fn load() …`，它下面一行说明说的就是这个要求。再是第 7 行。第二处在箭头那行后面：2 行，说 `?` 左边这个结果的错误类型是 `ConfigError`。第三处在 `note:` 那行和最后一行之间：5 行，指着第 3 行的 `enum ConfigError`。

为什么错：第 9 章说过，大信封什么错误都装得下。那句话有一个前提：这种错误得是“真正的错误类型”。也就是实现了 `std::error::Error` 这个 trait 的类型。一个普通的枚举，函数照样能把它装在 `Err` 里交回来。可它进不了大信封。第 9 章的 `anyhow::Error` 也是这样，只装实现了 `Error` 的错误。怎样改：用 thiserror，让它成为真正的错误类型。

```rust
// Rust —— ✅ 用 thiserror 让它成为真正的错误类型
#[derive(Debug, thiserror::Error)]
enum ConfigError {
    #[error("the setting is unreadable")]
    Unreadable,
}
fn load() -> Result<String, Box<dyn std::error::Error>> {
    let text: Option<String> = None;
    Ok(text.ok_or(ConfigError::Unreadable)?)
}
fn main() { println!("{}", load().unwrap_err()); }
```

上面这段 Rust 代码做的事：和写错的那段比，改了两处。第 2 行的 `#[derive(Debug)]` 换成了 `#[derive(Debug, thiserror::Error)]`。这里写全名 `thiserror::Error`，和先 `use thiserror::Error;` 再写 `Error` 完全一样，本章开头说过。第 4 行给变体配了一句消息。其余几行没动。运行 `cargo run`，屏幕上是 `the setting is unreadable`（这项设置读不了）。它就是第 4 行配的那句话。三个都试完，把 `src/main.rs` 换回原来那段：`main` 里只留一行 `println!("Hello, world!");`。

> 📌 **另请参阅：** [第 9 章 — 错误处理](ch09-error-handling.md) 介绍了 `Result`、`?`，也第一次介绍了 `thiserror` 和 `anyhow`；[第 11 章 — From 和 Into trait](ch11-from-and-into-traits.md) 讲 `From`，也就是 `#[from]` 替你写的那种转换。

***

## 进阶：两道练习

<details>
<summary><strong>🏋️ 练习：游戏币小店</strong>（点击展开）</summary>

**挑战**：写一个小店函数 `buy`（买）。它收两样东西：商品价格的文字，比如 `"50"`；你手里的游戏币数量。成功时交回买完还剩多少游戏币。两种失败都要收进一个错误枚举 `ShopError`。整个小店共用一个 `Result` 简称。

1. 看一眼终端的提示符。提示符是终端最后那一行以 `PS` 开头的内容，第 2 章讲过。它的最后要是某个项目的名字，比如 `hello`，先输入 `cd ..`，回到上一级文件夹。终端要是在别的地方，就用第 2 章的办法。用文件资源管理器打开 `hello` 文件夹，在地址栏输入 `powershell`，按回车。终端开在 `hello` 里以后，再 `cd ..`。然后输入 `cargo new shop` 创建项目，`cd shop` 进入它，再 `cargo add thiserror`。下面的命令都在这个窗口里运行。
2. 抄代码之前，把输入法切到英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。中文输入法打出来的括号、引号、分号，电脑不认。
3. 把 `src/main.rs` 换成下面三段接起来的样子，段和段中间空一行。把两处 `/*  */` 换成真正的代码。`/*  */` 是留给你的空位：把 `/*`、`*/` 连同中间的空格整个删掉，把代码写在原来的地方。`//` 开头的注释可以不打，里面的 (1) (2) 只是给空位编的号。第一段为了省地方，最后一行前面没空一行。你想空也行。

```rust,ignore
// Rust —— 第一段：错误类型和简称
use thiserror::Error;

#[derive(Debug, Error)]
enum ShopError {
    #[error("the price is not a number: {0}")]
    NotANumber(#[from] std::num::ParseIntError),
    // (1) 给下面的 TooExpensive 配一句消息：the price {price} is more than your {coins} coins
    /*  */
    TooExpensive { price: u32, coins: u32 },
}
type Result<T> = std::result::Result<T, ShopError>;
```

上面这段 Rust 代码做的事，一样一条：

- `ShopError` 是“小店的错误”。`price`（价格）是商品要几个游戏币。`coins`（游戏币）是你手里有几个。最后一行是简称，题目已经写好。
- `NotANumber`（不是数字）是来自底层的失败：价格的文字变不成数字。它带着 `#[from]`，`?` 会自动把这种错误装进来。
- `TooExpensive`（太贵）是你自己定的规矩：钱不够。它不是从别的错误变来的，所以不带 `#[from]`，错误要由你亲手造。

```rust,ignore
// Rust —— 第二段
fn buy(price: &str, coins: u32) -> Result<u32> {
    // (2) 把 price 变成 u32，用 ? 接住解析失败
    /*  */
    if price > coins {
        return Err(ShopError::TooExpensive { price, coins });
    }
    Ok(coins - price)
}
```

```rust,ignore
// Rust —— 第三段
fn main() {
    println!("{}", buy("50", 100).unwrap());         // 50
    println!("{}", buy("abc", 100).unwrap_err());    // the price is not a number: invalid digit found in string
    println!("{}", buy("500", 100).unwrap_err());    // the price 500 is more than your 100 coins
}
```

4. 提示，分两处：
   - **(1)** 写 `#[error("the price {price} is more than your {coins} coins")]`。照着上面 `NotANumber` 顶上那一行的样子写。`{price}`、`{coins}` 是变体里的两个字段，本章开头讲过。这句话的意思是“价格 {price} 比你的 {coins} 个游戏币多”。
   - **(2)** 不给代码，只指路。错误一里 `read_port` 那一行，是用 `?` 接住 `parse()` 的失败。这里照着写，不一样的是要把结果存进一个变量。等号左边的 `price` 得标上类型 `u32`。等号右边的 `price` 是交进来的文字。同一个名字先装文字、再装数字，这是允许的：新的 `price` 会挡住旧的，第 3 章叫遮蔽。从这一行起，`price` 指的是数字。这一行自己写，写完再对照参考答案。
5. 测一测：运行 `cargo run`，打印三行，和第三段注释写的一样。第二行 `the price is not a number` 是“价格不是数字”。第三行是 `(1)` 配的那句消息，`{price}` 和 `{coins}` 换成了 500 和 100。

<details>
<summary>🔑 参考答案</summary>

(1) 那一行填 `#[error("the price {price} is more than your {coins} coins")]`。(2) 那一行填 `let price: u32 = price.parse()?;`。

**关键要点**：来自底层的失败，用带 `#[from]` 的变体装，`?` 自动换。你自己定的规矩，用带数据的变体装，错误由你亲手造。枚举和简称只写一次，函数签名里只写短短的 `Result<u32>`。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：给每种错误配一个编号</strong>（点击展开）</summary>

**挑战**：程序运行的时候，人们常把发生的事一条一条记下来，这叫写日志。写日志的时候，人们常给每一种错误一个固定的短编号，比如 `user-not-found`。它比整句消息短。以后改了消息，编号也不用变。下面给这个 crate 的 `AppError` 写一个方法 `code`，交回每种错误的编号。

1. 看一眼提示符。它的最后要是 `shop`，先输入 `cd ..`，回到上一级文件夹。终端要是在别的地方，就用地址栏的办法。用文件资源管理器打开 `shop` 文件夹，在地址栏输入 `powershell`，按回车。再 `cd ..`。然后输入 `cargo new codes` 创建项目，`cd codes` 进入它，再 `cargo add thiserror`。
2. 输入法保持在英文。把 `src/main.rs` 换成下面两段接起来的样子，中间空一行。第一段题目给定，不用改。它的两句消息：`no user with id {id}` 是“没有这个编号的用户”，`could not read the user file` 是“读不了用户文件”。第二段有一处 `/*  */` 空位，换成真正的代码。`code` 是“编号”。`user-not-found` 是“用户没找到”，`file-unreadable` 是“文件读不了”。`missing` 是“丢失的”，这里指造出来的那个 `NotFound` 错误。

```rust,ignore
// Rust —— 第一段：题目给定，不用改
use thiserror::Error;

#[derive(Debug, Error)]
enum AppError {
    #[error("no user with id {id}")]
    NotFound { id: u32 },
    #[error("could not read the user file")]
    Io(#[from] std::io::Error),
}
```

```rust,ignore
// Rust —— 第二段
impl AppError {
    // (1) 写一个方法 code：match self，NotFound 交回 "user-not-found"，Io 交回 "file-unreadable"
    /*  */
}

fn main() {
    let missing = AppError::NotFound { id: 7 };
    println!("[{}] {}", missing.code(), missing);       // [user-not-found] no user with id 7
}
```

3. 提示，分四处：
   - `impl AppError { … }` 是给枚举写方法的地方，第 6 章给 `OrderStatus` 写过。方法的第一行照第 6 章 `describe` 那个方法写：`fn code(&self) -> &'static str {`。`&self` 说“我只读一读点号前面那个错误”。`&'static str` 说交回一段直接写在代码里的文字。
   - 里面写 `match self {`，两个分支各占一行。再写 `}` 关上 `match`，写 `}` 关上方法。题目里 `/*  */` 的下一行已经有一个 `}`，它关的是 `impl`。那一个不用动，也不要再多加。
   - 第一个分支写 `AppError::NotFound { id: _ } => "user-not-found",`。`NotFound` 带着一个字段 `id`，这里用不着它。`id: _` 说“有这个字段，我不管它是几”。`_` 第 6 章讲过。
   - 第二个分支不给代码，只指路：`Io` 的括号里装着一个错误，这里也用不着它。想想第 6 章的元组模式 `(_, 0)` 里 `_` 是什么意思。箭头后面是 `"file-unreadable"`。
4. 测一测：运行 `cargo run`，打印 `[user-not-found] no user with id 7`（用户没找到：没有 7 号用户）。
5. 再想一想：在第一段里给 `AppError` 加一个新变体 `Denied`（拒绝了），别忘了给它配一句 `#[error("…")]`。再运行 `cargo run`。编译器报 `E0004`，第 6.1 章讲过。它指着这里，让你回来补上编号。看完把 `Denied` 删掉。

<details>
<summary>🔑 参考答案</summary>

(1) 的空位填：

```rust,ignore
    fn code(&self) -> &'static str {
        match self {
            AppError::NotFound { id: _ } => "user-not-found",
            AppError::Io(_) => "file-unreadable",
        }
    }
```

`Io(_)` 里的 `_` 和第 6 章 `(_, 0)` 里的一样：括号里有一个东西，我不管它是什么。

**关键要点**：给枚举写方法，就是把跟每种错误有关的规矩集中到一处。`code` 列全了每个变体。以后加新变体，编译器会提醒你回来补上。

</details>
</details>

***
