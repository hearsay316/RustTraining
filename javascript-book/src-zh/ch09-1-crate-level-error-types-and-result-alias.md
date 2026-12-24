## crate 级别的错误类型和 Result 别名

> **你将学到什么：** 用 `#[derive(thiserror::Error)]` 给一整个 crate 定义一个错误枚举；用 `#[error("…")]` 写出每一种错误的消息；让 `#[from]` 和 `?` 自动把底层的错误包起来；再用 `pub type Result<T> = std::result::Result<T, Error>;` 把每一个函数签名都写短。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **crate**：一整个程序，或者一个库，相当于 JavaScript 项目里 npm 的包。你自己写的代码是一个 crate，你用到的每个库也各是一个 crate。
> - **错误类型（error type）**：函数失败时交回来的那一种值。这一章里它是一个枚举，开头几节管它叫 `AppError`。
> - **枚举（enum）和变体（variant）**：“多选一”的盒子：一个值只能是列出来的几种情况之一，每一种情况叫一个变体。第 6 章讲过。
> - **`Result`**：一次操作的成功或失败。成功写作 `Ok(值)`，失败写作 `Err(错误)`。第 9 章讲过。
> - **类型别名（type alias）**：给一个又长又常用的类型起的简称。它不创造新类型，只是换个叫法。
> - **thiserror**：别人写好的一个 crate，专门帮你写错误类型。
> - **`#[derive(…)]`（派生宏，derive）**：写在类型上方的一个属性，意思是“编译器，请替我把这部分代码写出来”。它是宏（macro）的一种，第 12.1 章会讲。
> - **`#[error("…")]` 和 `#[from]`**：thiserror 认识的两个属性。一个给每种错误写一句消息；一个表示“别的类型的错误可以自动变成这个变体”。第 9 章讲过。
> - **`?`**：写在可能失败的调用后面的符号。成功时，它把 `Ok` 里的值交给你；失败时，它让函数立刻返回 `Err`。第 9 章讲过。
> - **函数签名（signature）**：一个函数的名字、参数和返回类型，也就是 `fn find_user(id: u32) -> Result<String, AppError>` 这样的一行。

第 9 章讲过一个函数怎样返回 `Result`，`?` 又怎样把错误往上交。可是一个真正的 crate 里有很多函数，每个都可能有几种失败的方式。这一章讲一套你在很多 Rust 的 crate 里都会见到的做法：整个 crate 只用一个错误枚举，配一个短短的 `Result` 类型别名，再把别的代码交回来的错误自动包起来。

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
> - **箭头函数（arrow function）**：JavaScript 定义函数的一种写法：`(参数) => 结果`。`const findUser = …` 让名字 `findUser` 指向这个函数；`const` 用来声明一个之后不能再改的名字。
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

几个类组成的联合类型，变成了一个由变体组成的枚举。用 `match` 挑出某个变体，就代替了 `instanceof` 那种检查；而且 `match` 漏掉一个变体，编译器会拒绝。下面这些属性各做了什么：

- `use thiserror::Error;` 把 thiserror 的 **derive**（派生宏）拿进当前文件。派生宏是一种属性，它替你写好一份实现（第 12.1 章会讲它是怎么做的）。有了这一行，`#[derive(Debug, Error)]` 和 `#[derive(Debug, thiserror::Error)]` 的意思完全一样。
- `#[derive(Debug, Error)]` 让这个枚举成为真正的错误类型，办法是实现 `std::error::Error` 这个 trait（能力清单）。trait 规定“一个类型必须会做哪些事”，很像 TypeScript 的接口（interface），第 10 章会讲。JavaScript 有一个 `Error` 类可以继承；Rust 只有这个 trait，实现了它，一个类型才算错误。这个 trait 还要求类型同时实现 `Debug`，所以派生宏里少了 `Debug`，编译器就不答应。
- `#[error("…")]` 给每个变体配一句消息，也就是 `println!("{err}")` 打印出来的那句话。能这样打印，是因为 thiserror 照着这句话替你实现了 `Display`（第 3 章说过，`{}` 打印用的格式叫 Display）。`{id}` 指的是这个变体里名叫 `id` 的字段；如果变体的字段没有名字，就用位置，`{0}` 是它的第一个字段。

### 调用的人怎样按变体作出反应

> **📖 名词解释**（这一节的新面孔）
> - **调用的人（caller）**：调用一个函数的那段代码。对库来说，调用的人是库外面的程序。
> - **`function findUser(id) { … }`**：定义一个函数的普通写法，和上面的箭头函数是一回事：`function` 后面是名字，括号里是参数，花括号里是它要做的事。
> - **`if (条件) 一句话;`**：条件成立，就做后面的那一句；不成立，就跳过它。
> - **`throw`、`try` / `catch`**：JavaScript 处理错误的写法。`throw 错误` 是抛出一个错误，程序从这一行跳出去。`try { … }` 里是可能出事的代码；它一抛出错误，程序就跳进 `catch (e) { … }`，错误交给括号里的 `e`。
> - **`this.id = id`**：给一个对象添上一项。`this` 指“现在正在造的这个错误对象”；`this.id = id` 在它身上记下一个叫 `id` 的属性，值就是传进来的那个 `id`。这样，接到错误的人就能用 `e.id` 读到它。
> - **`throw e`**：把 `catch` 接住的那个错误再 `throw` 一次，意思是“这种错误不归我管，原样往上交”。

前面说过，用 `match` 挑出某个变体，可以代替 `instanceof` 那种检查。光说不够，下面看一个真正用上它的地方：调用这个 crate 的代码接到一个错误，只想对其中的 `NotFound` 作出反应，别的照旧往上交。

```js
// JavaScript —— 调用的人靠 instanceof 分清是哪一种错误，再分别处理
class NotFoundError extends Error {
  constructor(id) { super(`no user with id ${id}`); this.id = id; }   // 把 id 记在错误身上，接到的人读得到
}
class InvalidError extends Error {}

function findUser(id) {
  if (id === 0) throw new NotFoundError(id);
  if (id > 1000) throw new InvalidError("id is invalid");
  return "Ada";
}

function greet(id) {
  try {
    return `hello, ${findUser(id)}`;
  } catch (e) {
    if (e instanceof NotFoundError) return `hello, guest (${e.id})`;   // 认得这一种：换一个称呼
    throw e;                                    // 别的错误不归我管：原样往上抛
  }
}

console.log(greet(7));     // hello, Ada
console.log(greet(0));     // hello, guest (0)
// greet(5000);            // 去掉注释再运行：InvalidError 穿过 greet，没有人接，程序在这里停下
```

上面这段 JavaScript 代码做的事：`NotFoundError` 还是开头那个错误类，只是构造函数里多了一句 `this.id = id`：每造一个这种错误，就在它身上记下“找不到的是几号”。`findUser` 这次有两种失败：`id === 0` 时抛出 `NotFoundError`，`id > 1000` 时抛出 `InvalidError`，括号里的 `"id is invalid"` 是它的消息。`greet` 是调用 `findUser` 的函数，它把这次调用包在 `try` 里：成功了，就用模板字符串拼出 `hello, 名字` 交回去；失败了，程序跳进 `catch`，`e` 就是那个错误。`catch` 里先用 `e instanceof NotFoundError` 问一句“是找不到用户吗？”是的话，它不往上抛，而是读出存在错误身上的 `e.id`，交回一个默认称呼 `hello, guest (编号)`；不是的话，说明是别的错误，`throw e` 把它原样往上抛。所以 `greet(7)` 得到 `hello, Ada`，`greet(0)` 得到 `hello, guest (0)`。最后一行被注释掉了：去掉注释再运行，`greet(5000)` 抛出的 `InvalidError` 不归 `greet` 管，它一路穿出去，最外面也没有人接，程序就停下，打印 `InvalidError: id is invalid` 和一长串调用记录。

```rust
// Rust —— 调用的人用 match 挑出变体，还能把变体里的字段取出来用
use thiserror::Error;

#[derive(Debug, Error)]
enum AppError {
    #[error("no user with id {id}")]
    NotFound { id: u32 },
    #[error("{field} is invalid")]
    Invalid { field: String },
}

fn find_user(id: u32) -> Result<String, AppError> {
    if id == 0 {
        return Err(AppError::NotFound { id });
    }
    if id > 1000 {
        return Err(AppError::Invalid { field: String::from("id") });
    }
    Ok(String::from("Ada"))
}

fn greet(user_id: u32) -> Result<String, AppError> {      // greet 也可能失败，所以也返回 Result
    match find_user(user_id) {
        Ok(name) => Ok(format!("hello, {name}")),
        Err(AppError::NotFound { id }) => Ok(format!("hello, guest ({id})")),   // 只接住这一种，顺手把里面的 id 取出来
        Err(other) => Err(other),                         // 其余的错误不归我管：原样往上交
    }
}

fn main() {
    println!("{}", greet(7).unwrap());                    // hello, Ada
    println!("{}", greet(0).unwrap());                    // hello, guest (0)
    println!("{}", greet(5000).unwrap_err());             // id is invalid
}
```

上面这段 Rust 代码做的事：枚举还是那两个变体，`find_user` 多了一种失败：`id > 1000` 时返回 `Err(AppError::Invalid { … })`。`greet` 是调用的人，它自己也可能失败，所以返回类型也写着 `Result<String, AppError>`。它对 `find_user(user_id)` 的结果做 `match`，三个分支对应三种情况。`Ok(name)` 是成功，拼出 `hello, {name}`，装进 `Ok` 交回去。`Err(AppError::NotFound { id })` 只对得上 `NotFound` 这一种变体，花括号里的 `id` 把变体里存的编号取了出来，于是交回默认称呼 `hello, guest ({id})`——注意交回的是 `Ok`，因为对 `greet` 来说，“用默认称呼打招呼”这件事办成了。`Err(other)` 对得上其余的变体，`other` 就是那个错误，`Err(other)` 把它原样交上去（第 9 章的写法是 `return Err(other)`，意思一样：这里 `match` 是函数的最后一行，它的值就是函数交回的值）。`main` 的前两行打印 `hello, Ada` 和 `hello, guest (0)`；`greet(5000).unwrap_err()` 取出的正是那个被原样交上来的 `Invalid` 错误，消息是 `id is invalid`。

为什么不在 `greet` 里写 `let name = find_user(user_id)?;`？因为 `?` 不挑：一碰到 `Err`，不管是哪一个变体，它都立刻返回。想“只接住一种，其余的往上交”，就得自己 `match`，最后一个分支写成 `Err(other) => Err(other)`。还有一处不同：`instanceof` 只能问“是不是这个类”，想用错误里的数据，得先在类里自己存一份（`this.id = id`）；Rust 的变体本来就能装数据，模式 `NotFound { id }` 一步就把“认出是哪一种”和“取出里面的东西”做完了。

### 用 `#[from]` 包住底层的错误

> **📖 名词解释**（这一节的新面孔）
> - **底层错误（lower-level error）**：离系统更近的那层代码交回来的错误，比如“文件不存在”“这段文字不是合法的 JSON”。
> - **Node.js**：在浏览器之外运行 JavaScript 的程序。它自带读写文件的模块。
> - **模块（module）和 `import`**：模块是把相关代码归在一起的一块，拿来就能用。`import` 的意思是“把一个模块拿进来”。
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

`?` 做的不只是把错误往上交。一个函数返回 `Result<Vec<String>, AppError>`，`?` 碰到一个 `Err(e)` 时，会先用一次 `From` 转换把 `e` 变成 `AppError`（第 11 章讲 `From`），再把它返回。`#[from]` 写的就是这个转换：拿 `Io` 变体来说，是一个收下 `std::io::Error`、返回 `AppError::Io(error)` 的函数。它还把这个字段记成错误的来源（source），`err.source()` 返回的就是它。所以一个函数可以去调用各种会失败的代码，它们失败时交回的错误类型各不相同，而这个函数照旧只返回一种 `AppError`，每一处调用只写一个 `?`。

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
> - **`.downcast_ref::<T>()`**：在 `anyhow::Error` 里找一找“里面装的是不是类型 `T` 的错误”，找到了就交出它的引用（包在 `Some` 里），找不到就交出 `None`。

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
    use crate::error::{AppError, Result};        // 每个模块都写这一行：把枚举和类型别名拿进来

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

fn run() -> anyhow::Result<()> {                  // 程序这一半：用 anyhow::Result，不用那个类型别名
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

上面这段 Rust 代码做的事：整个 crate 被压缩进一个文件，分成三块。`mod error { … }` 是第一块：定义枚举 `AppError`，再定义类型别名 `Result<T>`，等号右边写着它的全称 `std::result::Result<T, AppError>`。`mod users { … }` 是第二块：开头一行把枚举和类型别名拿进来，然后两个函数的返回类型都只写短短的 `Result<String>`。最后是程序那一半：`run` 返回的是 `anyhow::Result<()>`，不是那个类型别名。它调用 `users::find_user(0)`，结果一定失败；`.context("could not start")` 给错误添一句说明，`?` 把它交出去。`main` 里先打印读文件失败的错误，再打印 `run` 交回来的错误和那句说明；最后一行的 `.downcast_ref` 是在 `anyhow::Error` 里找一找“里面是不是还装着一个 `AppError`”，答案是 `true`。

要写全称 `std::result::Result`，是因为在类型别名自己的定义里，`Result` 这个名字已经指的是它自己了。在 `users` 模块里，这个类型别名挡住了标准库的 `Result`：那里的 `Result<T>` 永远表示 `Result<T, AppError>`，想写一个错误类型不同的结果，就得写全称 `std::result::Result<T, E>`。模块是第 8 章的内容，这里要紧的是布局：枚举和类型别名只在 `error` 里定义一次，其他每个模块开头都写一行 `use crate::error::{AppError, Result};`。这样一来，每个函数都用同一种类型失败，`?` 在它们之间传递错误时不需要任何转换代码；这个枚举就是一张目录，列出所有可能出错的事；函数签名也都很短。标准库自己也在用这个办法：`std::io::Result<T>` 就是 `Result<T, std::io::Error>` 的类型别名。很多 crate 直接把这个类型叫 `Error`；这里用 `AppError`，是为了和 `std::error::Error` 区分开。

### 例子：一个小库，三种出错的地方

> **📖 名词解释**（这一节的新面孔）
> - **`JSON.parse(…)`**：JavaScript 自带的函数，把一段 JSON 文字变成数组或对象。文字不合法时，它不返回结果，而是抛出一个 `SyntaxError`。
> - **`SyntaxError`**：JavaScript 自带的一种错误，意思是“这段文字不合语法”。
> - **`.length`**：数组或字符串的长度，也就是里面有几项。
> - **`e.code`**：很多内置错误身上带着的一个属性，通常是一小段文字，比如 `"ENOENT"` 表示“没有这个文件”。
> - **`usize`**：一种只能装 0 和正数的整数类型，常用来表示“有多少个”。第 3 章讲过。
> - **业务规则（business rule）**：你替这个项目定的规矩，比如“一个小组最多 4 人”。违反它的数据，文件读得出，JSON 也合法，只是你的程序认为它不合理。

前面的例子里，每个枚举都只装了两种失败。一个真正的小库往往有三类出错的地方：文件读不了，文字不合规矩，数据违反了你定的业务规则。最后它们都变成同一个枚举里的变体，下面看两边各怎么写。

```js
// JavaScript —— 一个小库有三处会出错，往上抛的却是三种互不相干的错误
import fs from "node:fs";

class GroupFullError extends Error {           // 第三处：违反了你定的规矩，这种错误得自己写一个类
  constructor(count) { super(`a group can have at most 4 members, but this list has ${count}`); }
}

function loadGroup(path) {                     // 读一个 JSON 文件，里面是小组名单，比如 ["Ada", "Grace"]
  const text = fs.readFileSync(path, "utf8");  // 第一处：读文件。失败时 fs 抛出它自己的 Error
  const names = JSON.parse(text);              // 第二处：解析 JSON。失败时抛出 SyntaxError
  if (names.length > 4) {
    throw new GroupFullError(names.length);
  }
  return names;
}

try {
  loadGroup("missing.json");
} catch (e) {
  console.log(e instanceof GroupFullError, e instanceof SyntaxError, e.code);   // false false ENOENT
}
```

上面这段 JavaScript 代码做的事：`loadGroup` 读一个文件，里面应该是一份 JSON 的小组名单，比如 `["Ada", "Grace"]`。它有三处会出错，抛出的却是三种互不相干的东西。第一处是 `fs.readFileSync(path, "utf8")`：文件不存在时，`fs` 抛出一个 `Error`，它身上的 `code` 属性是 `"ENOENT"`。第二处是 `JSON.parse(text)`：文件里的文字不是合法的 JSON 时，抛出 JavaScript 自带的 `SyntaxError`。第三处是你定的规矩：`names.length > 4`，名单超过了 4 人。这时 `throw new GroupFullError(names.length)` 抛出你自己写的类：括号里的 `names.length` 先交给构造函数的 `count`，再被填进消息的 `${count}` 里。最后五行是调用的人：`try` 里调用 `loadGroup("missing.json")`，文件不存在，错误被 `catch` 接住，交给 `e`。要认出它是哪一种错误，只能一个一个地问：`e instanceof GroupFullError`？`e instanceof SyntaxError`？`console.log` 把这两个答案和 `e.code` 一起打印出来，中间用空格隔开，是 `false false ENOENT`：前两个问题的答案都是“不是”，`code` 说明了这是读文件出的错。没有任何一个地方写着“`loadGroup` 可能抛出这三种错误”，全靠读它的源码。

```rust
// Rust —— 同样的三处，收进一个枚举；整个小库只用一个 Result 类型别名
use std::error::Error;                           // 那个 trait：有了它才能调用 err.source()

mod error {                                      // 第一部分：错误类型和类型别名，只在这里写一次
    use thiserror::Error;

    #[derive(Debug, Error)]
    pub enum GroupError {
        #[error("could not read the group file")]
        Io(#[from] std::io::Error),              // 第一处：文件
        #[error("the group file is not valid JSON")]
        Json(#[from] serde_json::Error),         // 第二处：JSON
        #[error("a group can have at most 4 members, but this list has {count}")]
        TooMany { count: usize },                // 第三处：你定的规矩。它不是别的错误变来的，所以不用 #[from]
    }

    pub type Result<T> = std::result::Result<T, GroupError>;   // 这个小库的简称：错误类型固定是 GroupError
}

mod group {                                      // 第二部分：小库本身
    use crate::error::{GroupError, Result};

    pub fn parse(text: &str) -> Result<Vec<String>> {
        let names: Vec<String> = serde_json::from_str(text)?;      // 第二处：serde_json::Error → GroupError::Json
        if names.len() > 4 {
            return Err(GroupError::TooMany { count: names.len() });   // 第三处：规矩是你定的，错误也由你亲手造
        }
        Ok(names)
    }

    pub fn load(path: &str) -> Result<Vec<String>> {
        let text = std::fs::read_to_string(path)?;                 // 第一处：io::Error → GroupError::Io
        parse(&text)
    }
}

fn main() {
    println!("{}", group::load("missing.json").unwrap_err());      // could not read the group file
    println!("{}", group::parse("not json").unwrap_err());         // the group file is not valid JSON
    let err = group::parse(r#"["Ada", "Grace", "Alan", "Edsger", "Barbara"]"#).unwrap_err();
    println!("{err}");                                             // a group can have at most 4 members, but this list has 5
    println!("{}", err.source().is_some());                        // false —— 这个变体是自己造的，里面没有更底层的错误
}
```

上面这段 Rust 代码做的事：小库分成两个模块。`error` 是第一部分，枚举 `GroupError` 列出了全部三种失败，一个不多、一个不少：`Io` 装 `std::io::Error`，`Json` 装 `serde_json::Error`，两个都带着 `#[from]`；`TooMany { count: usize }` 是你定的规矩，它不是从别的错误变来的，所以没有 `#[from]`，也用不着。类型别名 `Result<T>` 也只在这里定义一次。`group` 是第二部分：`parse` 先解析 JSON，失败时 `?` 把 `serde_json::Error` 装进 `Json`；名单超过 4 人时，它亲手造一个 `TooMany { count }` 交回去。`load` 先读文件，失败时 `?` 把 `io::Error` 装进 `Io`，读成了再交给 `parse`。`main` 把三种失败各触发一次：前两个 `unwrap_err()` 取出的错误，消息来自各自的 `#[error("…")]`；第三个错误的消息里填上了 `{count}`，是 5。最后一行是这一节新东西：`err.source().is_some()` 是 `false`，因为 `TooMany` 不是包着别的错误来的，里面没有更底层的错误。

对照一下。JavaScript 那边，三种错误来自三个地方，各说各的话，调用的人只能靠 `instanceof` 和 `code` 一个一个去认。Rust 这边，看一眼 `GroupError` 的定义，就知道这个小库可能出哪三种错、每一种的消息是什么。想给小库加一条新规矩，只要加一个变体：库里那些写着 `?` 的地方一行都不用改。调用的人那边，要看他的 `match` 是怎么写的：像前面 `greet` 那样留着 `Err(other)` 兜底分支的，新错误会自动往上交；把每个变体单独列出来的，就会漏掉一种情况，编译器会报 `E0004`（第 6.1 章讲过），提醒他决定新错误该怎么办。还要记住 `source()` 的两种情况：变体带着 `#[from]`，`source()` 取出的是最初的那个底层错误；变体是你自己造的，`source()` 是 `None`。

***

## thiserror 还是 anyhow？

第 9 章介绍过给程序用的 `anyhow`。`thiserror` 给你一个自己的错误类型，就像一个项目自己的 `Error` 子类（用 `extends Error` 接在它后面的类），调用的人可以检查它。`anyhow` 给你的则是一种什么都能装的错误类型：它带着一句消息，还留着原来的错误，就像 `throw new Error("…", { cause: e })` 做的那样。在上面“把整个 crate 压缩进一个文件”那个代码块里，只有最上层的 `run` 用了 `anyhow::Result`；两个模块返回的都是 `AppError`。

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

## 用默认值恢复

大多数错误用 `?` 往上交。可要是无论碰到哪种错误，都该换成同一个默认值，`Result` 有几个现成的快捷写法。

> **📖 名词解释**（这一节的新面孔）
> - **默认值（fallback）**：事情没办成时改用的那个值，比如端口读不出来时，就先用 8080。
> - **解析（parse）**：把一段文字按规矩读成一种数据，比如把 `"8081"` 读成数字 8081。读不成，就叫解析失败。
> - **端口（port）**：程序通过网络和别的程序联系时用到的一个数字编号。
> - **`NaN`**：JavaScript 里“这不是一个数字”的特殊值，Not a Number 的缩写。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。写法是 `|err| …`，相当于 JavaScript 的 `(err) => …`。第 12 章会讲。

```js
// JavaScript —— 解析失败时用一个默认值
function parsePort(text) {
  const port = Number.parseInt(text, 10);
  return Number.isNaN(port) ? 8080 : port;    // 解析失败，就改用默认值
}

console.log(parsePort("8081"));     // 8081
console.log(parsePort("oops"));     // 8080
```

上面这段 JavaScript 代码做的事：函数 `parsePort` 收一段文字 `text`，`Number.parseInt(text, 10)` 按十进制把它读成一个整数，第二个参数 `10` 的意思就是“十进制”。读不成时它不报错，而是给出 `NaN`。`Number.isNaN(port) ? 8080 : port` 的意思是“`port` 是 `NaN` 就取 8080，否则取 `port`”。所以 `"8081"` 读成了 8081；`"oops"` 读不出来，得到默认值 8080。

```rust
// Rust —— unwrap_or、unwrap_or_else 和 map_or：用默认值，又没有 unwrap() 的崩溃
fn main() {
    let safe = "oops".parse::<u16>().unwrap_or(8080);          // Ok 里的值，或者默认值
    let logged = "oops".parse::<u16>().unwrap_or_else(|err| {  // 默认值可以看一眼错误再算
        println!("using the default port: {err}");             // using the default port: invalid digit found in string
        8080
    });
    println!("{safe} {logged}");                               // 8080 8080
    let label = "8081".parse::<u16>().map_or("closed", |p| if p < 1024 { "system" } else { "open" });
    println!("{label}");                                     // open
}
```

上面这段 Rust 代码做的事：三处都调用 `parse::<u16>()`，它把一段文字解析成一个 `u16`（一种整数类型），结果是一个 `Result`。`"oops".parse::<u16>().unwrap_or(8080)` 解析失败，直接取默认值 8080，连错误看都不看。`unwrap_or_else(|err| { … })` 把错误交给一个闭包：闭包先把错误打印出来，再交出 8080。最后的 `map_or` 用在解析成功的 `"8081"` 上：闭包收到 8081，因为它不小于 1024，交出 `"open"`。

`unwrap_or(value)` 返回 `Ok` 里的值；碰到任何 `Err`，就返回你给的那个值。`unwrap_or_else(|err| …)` 让一个闭包来算出默认值，所以它能看一眼错误。`map_or(default, |value| …)` 把 `Ok` 里的值变成别的东西，碰到 `Err` 就返回默认值。只想处理某一个变体、其余的照旧往上交，就对它 `match`，最后一个分支写 `Err(err) => Err(err)`。

### 常见错误

这一章的报错，多半出在 `?` 身上：它想把一个错误交上去，却找不到路。

**错误一：枚举里没有能装下这种错误的变体。**

```rust,ignore
// Rust —— ❌ 枚举能装 io::Error，却没有哪一栏装 ParseIntError
use thiserror::Error;

#[derive(Debug, Error)]
enum ConfigError {
    #[error("could not read the config file")]
    Io(#[from] std::io::Error),
    #[error("the port must be from 1024 to 65535")]
    Reserved,
}

fn read_port(text: &str) -> Result<u16, ConfigError> {
    let port: u16 = text.parse()?;      // text.parse() 失败时交回 ParseIntError，它该变成哪个变体？
    Ok(port)
}

fn main() {}
```

```text
error[E0277]: `?` couldn't convert the error to `ConfigError`
  --> src/main.rs:13:33
   |
12 | fn read_port(text: &str) -> Result<u16, ConfigError> {
   |                             ------------------------ expected `ConfigError` because of this
13 |     let port: u16 = text.parse()?;      // text.parse() 失败时交回 ParseIntError，它该变成哪个变体？
   |                          -------^ the trait `From<ParseIntError>` is not implemented for `ConfigError`
   |                          |
   |                          this can't be annotated with `?` because it has type `Result<_, ParseIntError>`
   |
note: `ConfigError` needs to implement `From<ParseIntError>`
  --> src/main.rs:5:1
   |
 5 | enum ConfigError {
   | ^^^^^^^^^^^^^^^^
   = note: the question mark operation (`?`) implicitly performs a conversion on the error value using the `From` trait
help: the trait `From<ParseIntError>` is not implemented for `ConfigError`
      but trait `From<std::io::Error>` is implemented for it
  --> src/main.rs:7:10
   |
 7 |     Io(#[from] std::io::Error),
   |          ^^^^
   = help: for that trait implementation, expected `std::io::Error`, found `ParseIntError`
```

只看箭头。第一行是结论：``?` couldn't convert the error to `ConfigError``（`?` 没法把这个错误换成 `ConfigError`）。第一个 `-->` 指着第 13 行 `?` 的位置，代码下面带下划线的那一句是原因：``the trait `From<ParseIntError>` is not implemented for `ConfigError``，也就是“没有办法把 `ParseIntError` 变成 `ConfigError`”。最后那个 help 说得更直白：``expected `std::io::Error`, found `ParseIntError``——枚举里只有 `Io(#[from] std::io::Error)` 这一条转换的路，它只认得 `io::Error`，碰到的却是 `ParseIntError`。

为什么会这样：`#[from]` 是“一种底层错误类型，配一个变体”。`text.parse()` 失败时交回的是 `ParseIntError`，枚举里没有它的变体，`?` 就不知道该把它装进哪里。办法是给它加一栏：

```rust
// Rust —— ✅ 给这种底层错误加一个带 #[from] 的变体
use thiserror::Error;

#[derive(Debug, Error)]
enum ConfigError {
    #[error("could not read the config file")]
    Io(#[from] std::io::Error),
    #[error("the port is not a number: {0}")]
    NotANumber(#[from] std::num::ParseIntError),      // 新加的一栏：ParseIntError 从此有了去处
    #[error("the port must be from 1024 to 65535")]
    Reserved,
}

fn read_port(text: &str) -> Result<u16, ConfigError> {
    let port: u16 = text.parse()?;      // 这一行一个字都不用改
    if port < 1024 {
        return Err(ConfigError::Reserved);
    }
    Ok(port)
}

fn main() {
    println!("{}", read_port("8080").unwrap());               // 8080
    println!("{}", read_port("http").unwrap_err());           // the port is not a number: invalid digit found in string
    println!("{}", read_port("80").unwrap_err());             // the port must be from 1024 to 65535
}
```

`read_port` 里那一行一个字都不用改：新变体一加，`?` 就认得 `ParseIntError` 了。以后再见到 `couldn't convert the error`（转换不了这个错误）的报错，先看清两样东西：函数返回类型里的错误类型，以及 `?` 左边那个错误的类型；再到枚举里找一找，有没有一个带 `#[from]` 的变体装着后一种。

**错误二：在库的函数里用了 `.context("…")`。**

第 9 章学过，`.context("…")` 能给错误添一句说明。可它是 anyhow 的方法，放进库那一半就会出事：

```rust,ignore
// Rust —— ❌ .context 把 io::Error 换成了 anyhow::Error，可这个函数答应交回的是 AppError
use anyhow::Context;
use thiserror::Error;

#[derive(Debug, Error)]
enum AppError {
    #[error("could not read the user file")]
    Io(#[from] std::io::Error),
}

fn read_user_file(path: &str) -> Result<String, AppError> {
    Ok(std::fs::read_to_string(path).context("could not read the user file")?)
}

fn main() {}
```

```text
error[E0277]: `?` couldn't convert the error to `AppError`
  --> src/main.rs:12:77
   |
11 | fn read_user_file(path: &str) -> Result<String, AppError> {
   |                                  ------------------------ expected `AppError` because of this
12 |     Ok(std::fs::read_to_string(path).context("could not read the user file")?)
   |        ----------------------------- ---------------------------------------^ the trait `From<anyhow::Error>` is not implemented for `AppError`
   |        |                             |
   |        |                             this can't be annotated with `?` because it has type `Result<_, anyhow::Error>`
   |        this has type `Result<_, std::io::Error>`
   |
note: `AppError` needs to implement `From<anyhow::Error>`
  --> src/main.rs:6:1
   |
 6 | enum AppError {
   | ^^^^^^^^^^^^^
   = note: the question mark operation (`?`) implicitly performs a conversion on the error value using the `From` trait
help: the trait `From<anyhow::Error>` is not implemented for `AppError`
      but trait `From<std::io::Error>` is implemented for it
  --> src/main.rs:8:10
   |
 8 |     Io(#[from] std::io::Error),
   |          ^^^^
   = help: for that trait implementation, expected `std::io::Error`, found `anyhow::Error`
```

还是 `error[E0277]`，还是同一个原因：缺一条从 `anyhow::Error` 到 `AppError` 的路。编译器把经过说得很清楚，看第 12 行代码下面那两条说明（`Result<_, 某种错误>` 里的 `_` 表示“成功时装的是什么类型，这里不关心”）：`read_to_string(path)` 本来交回的是 ``Result<_, std::io::Error>``，中间插进来的 `.context("…")` 把它变成了 ``Result<_, anyhow::Error>``，`?` 就不认得了。给 `anyhow::Error` 加一个带 `#[from]` 的变体，报错确实会消失，可别这么做：库从此离不开 anyhow，调用的人也被迫跟着用它。正确的分工是，库里只写 `?`，那句说明写进变体的 `#[error("…")]`；`.context` 留给返回 `anyhow::Result` 的函数，也就是程序那一半。

```rust
// Rust —— ✅ 库里只写 ?，说明写进变体的消息；.context 留给返回 anyhow::Result 的函数
use anyhow::Context;
use thiserror::Error;

#[derive(Debug, Error)]
enum AppError {
    #[error("could not read the user file")]
    Io(#[from] std::io::Error),
}

fn read_user_file(path: &str) -> Result<String, AppError> {
    Ok(std::fs::read_to_string(path)?)          // 只写 ?：io::Error 自动装进 Io 变体
}

fn run() -> anyhow::Result<()> {                 // 程序那一半：这里才轮得到 .context
    let text = read_user_file("missing.json").context("could not start")?;
    println!("{text}");
    Ok(())
}

fn main() {
    println!("{}", read_user_file("missing.json").unwrap_err());   // could not read the user file
    if let Err(err) = run() {
        println!("{err}");                        // could not start
    }
}
```

还有两个小坑，看报错的第一行就认得出来。给枚举加了新变体，却忘了写 `#[error("…")]`，thiserror 会报 `error: missing #[error("...")] display attribute`，并在那个变体下面画出一排 `^`。在导入了类型别名的模块里，照着本章前半部分的写法写了 `Result<u16, AppError>`，编译器会报 `error[E0107]: type alias takes 1 generic argument but 2 generic arguments were supplied`（这个类型别名只收一个类型参数，你却给了两个）：这时该写 `Result<u16>`；真要换一种错误类型，就写全称 `std::result::Result<u16, 别的错误类型>`。

### 深入一点：`#[from]`、`map_err` 还是 `.context`？

> **💡 生活比喻**
> 登记表上没有某一栏，可经手的员工偏偏收到了一张这类的底单。他有三条路。第一条，给登记表添上固定的一栏，写明“这类底单都放这里”；以后谁再收到这种底单，都自动归进那一栏，底单原文钉在后面。第二条，登记表不动：经手的人自己动手，照着底单另填一张本站的登记单，想写什么都行；原来的底单要不要也钉上，由他自己决定。第三条，干脆不登记，只在自己的记事本上记一句“刚才收某某的件时出了问题”，再把底单夹在本子里；记事本是给自己看的，不对外。
>
> 对应到程序里：经手的员工是写着 `?` 的那个函数，底单是底层交回来的错误；登记表是 crate 的错误枚举；添一栏是加一个带 `#[from]` 的变体；经手的人自己另填登记单是 `map_err`；那本记事本是 `anyhow::Error`，记一句“当时在做什么”就是 `.context("…")`。

这一章里，`?` 每一次把错误往上交，都可能要先做一次“换类型”：把 `?` 左边交回来的错误，换成函数返回类型里写的那一种。前面一直靠 `#[from]`，但它不是唯一的办法。第 9 章见过的 `map_err`，还有 anyhow 的 `.context("…")`，也能做这件事。下面把三种办法放进同一个程序：同样是“端口不是一个数字”这一次失败，走三条路，最后拿到的东西并不一样。

```rust
// Rust —— 同一个解析失败，三种“换类型”的办法
use anyhow::Context;
use std::error::Error;
use thiserror::Error;

#[derive(Debug, Error)]
enum SettingError {
    #[error("the port is not a number")]
    Port(#[from] std::num::ParseIntError),         // 办法一：#[from] 写好了转换，最初的错误留作 source()
    #[error("{name} is not a number: {text}")]
    Setting { name: String, text: String },        // 给办法二准备的变体：装着出错那一刻才知道的信息
}

fn port_with_from(text: &str) -> Result<u16, SettingError> {
    Ok(text.parse::<u16>()?)                       // 一个 ? 就够
}

fn port_with_map_err(name: &str, text: &str) -> Result<u16, SettingError> {
    let port = text
        .parse::<u16>()
        .map_err(|_| SettingError::Setting {       // 每一处调用都要自己写；闭包收到的那个 ParseIntError 被丢掉了
            name: String::from(name),
            text: String::from(text),
        })?;
    Ok(port)
}

fn run() -> anyhow::Result<()> {                   // 办法三：.context 交回的是 anyhow::Error，所以这个函数返回 anyhow::Result
    let port = port_with_from("http").context("could not read the port")?;
    println!("{port}");
    Ok(())
}

fn main() {
    let err = port_with_from("http").unwrap_err();
    println!("{err}");                             // the port is not a number
    println!("{}", err.source().is_some());        // true —— 最初的 ParseIntError 还在
    let err = port_with_map_err("port", "http").unwrap_err();
    println!("{err}");                             // port is not a number: http
    println!("{}", err.source().is_some());        // false —— 最初的 ParseIntError 被丢掉了
    if let Err(err) = run() {
        println!("{err}");                         // could not read the port
        println!("{err:#}");                       // could not read the port: the port is not a number: invalid digit found in string
    }
}
```

上面这段 Rust 代码做的事：枚举 `SettingError` 有两个变体。`Port` 带着 `#[from]`，能装下一个 `ParseIntError`，是给办法一用的；`Setting { name, text }` 装着两项信息（哪一项设置、当时传入的文字），是给办法二用的。`port_with_from` 只写了一个 `?`。`port_with_map_err` 用 `map_err` 亲手转换：闭包 `|_|` 的两根竖线之间本该写着参数的名字，这里写 `_`，意思是“有一个参数，可我用不着它”。那个参数正是原来的 `ParseIntError`，它就这样被丢掉了。`run` 返回 `anyhow::Result<()>`，用 `.context("could not read the port")` 给错误添了一句说明。`main` 把三个结果各打印一遍：前两个错误，一个的 `source().is_some()` 是 `true`，一个是 `false`；最后两行是 `run` 交回来的同一个错误，用两种格式打印。

三种办法各有各的样子，取舍如下。

- **`#[from]`**：写在枚举上，一种底层错误类型写一次，整个 crate 的每一处 `?` 都自动用上。最初的错误留作 `source()`，调用的人还能 `match` 到变体。短处：转换是 thiserror 替你生成的，变体里只装得下底层那个错误本身，装不下“出错那一刻调用处才知道的信息”，比如当时传入的是哪段文字、哪一项设置。
- **`map_err`**：每一处调用自己写，想往变体里装什么信息都行。短处：啰嗦；而且最初的 `ParseIntError` 就像上面说的那样被丢掉了，`source()` 是 `None`。想把最初的原因留住，就得给变体再加一个字段，亲手把它存进去。
- **`.context("…")`**：一句就能添上说明，原因留着。最后一行的 `{err:#}` 是 anyhow 的另一种打印格式：把那句说明和它后面的一串原因用冒号连成一行，三段依次是 `.context` 写的说明、变体的消息、最初那个 `ParseIntError` 的消息。短处：它是 anyhow 的方法，交回来的已经是 `anyhow::Error`；想接着写 `?`，函数的返回类型就得装得下这种错误，最常见的就是 `anyhow::Result`。换句话说，它主要是给程序那一半用的。

所以可以这样选：底层的错误类型就那么几种，老老实实用 `#[from]`；想把调用处才知道的信息装进错误，或者函数的错误类型是 `String` 这样的简单类型（第 9 章的例子），用 `map_err`；代码已经写到程序里靠近 `main` 的地方，只想给错误添一句“当时在做什么”，别的都不想操心，用 `.context`。库和程序各用各的，就像“thiserror 还是 anyhow？”那一节说的。

顺带一个小细节：变体的消息里要是已经写了 `{0}`（把底层错误的消息也印一遍），再用 `{err:#}` 打印整串原因时，那句话会出现两遍，因为它的来源（`source()`）也会被印出来一次。

> 📌 **另请参阅：** [第 9 章 — 错误处理](ch09-error-handling.md) 介绍了 `Result`、`?`，也第一次介绍了 `thiserror` 和 `anyhow`；[第 11 章 — From 和 Into trait](ch11-from-and-into-traits.md) 讲 `From`，也就是 `#[from]` 替你写的那种转换。

---

## 练习

<details>
<summary><strong>🏋️ 练习：给一个游戏币小店设计错误类型</strong>（点击展开）</summary>

**挑战**：写一个小库 `shop`，它只有一个函数 `buy`。`buy` 收两样东西：商品价格的文字（比如 `"50"`）和你手里的游戏币数量；成功时交回买完还剩多少游戏币。它的两种失败都要收进一个错误枚举，整个小库共用一个 `Result` 类型别名。

1. 在 `mod error { … }` 里定义枚举 `ShopError`，带 `#[derive(Debug, Error)]`，有两个变体：`NotANumber(#[from] std::num::ParseIntError)`，消息是 `the price is not a number: {0}`；`TooExpensive { price: u32, coins: u32 }`，消息自己写，要把 `price` 和 `coins` 都印出来。
2. 在同一个模块里定义类型别名 `pub type Result<T> = std::result::Result<T, ShopError>;`。
3. 在 `mod shop { … }` 里写 `pub fn buy(price: &str, coins: u32) -> Result<u32>`：用 `?` 解析 `price`，不要用 `map_err`；价格比游戏币多时，返回 `Err(ShopError::TooExpensive { price, coins })`。
4. 在 `main` 里调用三次：`("50", 100)` 打印剩下的游戏币；`("abc", 100)` 打印错误消息；`("500", 100)` 用 `match` 挑出 `TooExpensive`，把两个字段取出来，打印还差多少个游戏币。`main` 在两个模块的外面，想一想：要在那里写到 `ShopError`，得先做什么？

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 小库分成两半：error 放错误类型和类型别名，shop 放函数
mod error {
    use thiserror::Error;

    #[derive(Debug, Error)]
    pub enum ShopError {
        #[error("the price is not a number: {0}")]
        NotANumber(#[from] std::num::ParseIntError),          // 解析失败的类型：#[from] 让 ? 自动装进来
        #[error("the price {price} is more than your {coins} coins")]
        TooExpensive { price: u32, coins: u32 },              // 你自己定的规矩：里面没有更底层的错误
    }

    pub type Result<T> = std::result::Result<T, ShopError>;   // 整个小库共用的简称
}

mod shop {
    use crate::error::{Result, ShopError};

    pub fn buy(price: &str, coins: u32) -> Result<u32> {
        let price: u32 = price.parse()?;                      // ParseIntError → ShopError::NotANumber
        if price > coins {
            return Err(ShopError::TooExpensive { price, coins });
        }
        Ok(coins - price)
    }
}

use crate::error::ShopError;      // main 在模块外面：要 match 这个枚举，得先把它拿进来

fn main() {
    println!("{}", shop::buy("50", 100).unwrap());            // 50 —— 100 减去 50，还剩这么多游戏币
    println!("{}", shop::buy("abc", 100).unwrap_err());       // the price is not a number: invalid digit found in string
    match shop::buy("500", 100) {
        Ok(left) => println!("{left} coins left"),
        Err(ShopError::TooExpensive { price, coins }) => {
            println!("{price} costs more than {coins}: you need {} more", price - coins);   // 500 costs more than 100: you need 400 more
        }
        Err(other) => println!("{other}"),
    }
}
```

**关键要点**：一个 crate 的错误类型要列全所有可能出的错：来自底层的失败，用带 `#[from]` 的变体装；你自己定的规矩，用带数据的变体装。枚举和类型别名只在 `error` 模块里定义一次，库里的函数用短短的 `Result<T>`，库外面的人用 `match` 挑出自己关心的那一种。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：给错误加编号</strong>（点击展开）</summary>

**挑战**：写日志的时候，人们常给每一种错误一个固定的短编号，比如 `[user-not-found]`：它比整句消息短，以后改了消息，编号也不用变。下面是这个 crate 的 `AppError`。给它写一个返回编号的方法，再写一个函数，把编号和消息拼成一行。

```rust
// Rust —— 这个 crate 的错误类型
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("no user with id {id}")]
    NotFound { id: u32 },
    #[error("could not read the user file")]
    Io(#[from] std::io::Error),
}
```

1. 写 `impl AppError { … }`，里面一个方法 `fn code(&self) -> &str`，用 `match self` 给每个变体返回编号：`NotFound` 是 `"user-not-found"`，`Io` 是 `"file-unreadable"`。两个变体各写一个分支，不要用 `_` 那样的万能分支。
2. 写函数 `fn describe(error: &AppError) -> String`，返回 `[编号] 消息` 这样的一行，比如 `[user-not-found] no user with id 7`。
3. 在 `main` 里对两种错误各调用一次 `describe` 并打印。`Io` 错误可以这样拿到：读一个不存在的文件，用 `unwrap_err()` 取出那个 `io::Error`，再亲手装进 `AppError::Io(…)`。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 编号集中写在 code 方法里：每个变体一行
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("no user with id {id}")]
    NotFound { id: u32 },
    #[error("could not read the user file")]
    Io(#[from] std::io::Error),
}

impl AppError {
    fn code(&self) -> &str {
        match self {
            AppError::NotFound { id: _ } => "user-not-found",   // 用不着这个字段，就写 `字段名: _`
            AppError::Io(_) => "file-unreadable",
        }
    }
}

fn describe(error: &AppError) -> String {
    format!("[{}] {}", error.code(), error)                   // 编号，空一格，再是 #[error] 写的消息
}

fn main() {
    let missing = AppError::NotFound { id: 7 };
    println!("{}", describe(&missing));                       // [user-not-found] no user with id 7
    let io_error = std::fs::read_to_string("missing.json").unwrap_err();
    let unreadable = AppError::Io(io_error);                  // 亲手把 io::Error 装进 Io 变体
    println!("{}", describe(&unreadable));                    // [file-unreadable] could not read the user file
}
```

给枚举加一个新变体以后，`code` 里的 `match` 就漏了一种情况，编译器会报 `E0004`（第 6.1 章讲过），指着这里让你补上编号。

**关键要点**：给枚举写方法，就是把跟每种错误有关的规矩（这里是它的编号）集中到一处。`code` 列全了每个变体，以后加新变体，编译器会提醒你回来补上。

</details>
</details>

***
