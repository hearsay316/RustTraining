## 实战：做一个待办事项命令行工具

> **你将学到什么：** 把前面学过的东西拼成一个完整的程序：用结构体 `Task` 和 `TodoList` 表示待办事项；用 serde_json 把它们存进文件 `tasks.json`，再读回来；用 thiserror 写出自己的错误类型 `TodoError` 和一个 `Result` 别名；用 clap 的 `Parser` 和 `Subcommand` 读懂 `todo add 买菜`、`todo list`、`todo done 2`、`todo remove 1` 这样的命令；把干活的 `run(cli, path)` 和读命令行的 `main` 分开；最后给它们写单元测试。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **命令行工具（command-line tool）**：在终端（一个敲命令的窗口）里运行的小程序。你敲一行命令，它做一件事，把结果打印出来。
> - **命令行参数（argument）和子命令（subcommand）**：参数是运行程序时跟在命令后面的那些词；跟在工具名后面的第一个词叫子命令，它决定这一次要做什么。`todo add 买菜` 里，`add` 是子命令，`买菜` 是它后面的参数。
> - **clap 和 commander**：两个专门读取和检查命令行参数的包。clap 是 Rust 的一个 crate（相当于 npm 的包），`Parser` 和 `Subcommand` 是它的两个派生宏（derive）；commander 是 JavaScript 里的那一个，运行在 Node.js 上。两个包第 2 章都见过，子命令的写法第 15 章见过。
> - **JSON、serde、serde_json**：JSON 是一种用纯文字写数据的格式，比如 `{"id": 1, "done": false}`；serde 和 serde_json 是把结构体和 JSON 文字互相转换的两个 crate（第 15.1 章讲过）。
> - **结构体（struct）和错误类型（error type）**：结构体是把几个相关的数据装在一起的一种类型（第 5 章讲过）；错误类型是函数失败时交回来的那一种值，这一章用枚举自己定一个，叫 `TodoError`，thiserror 是帮我们写它的 crate。`Result` 别名是一种类型别名（type alias），也就是给一个又长又常用的类型起的简称：这一章的 `Result<T>` 把错误类型固定成 `TodoError`。
> - **anyhow**：另一个管错误的 crate，什么错误都装得下，给程序自己用（第 9 章讲过）。
> - **退出码（exit code）**：程序结束时交给系统的一个数字。0 表示一切正常，别的数字表示出了问题。
> - **单元测试（unit test）**：只检查一个小函数的测试（第 14.1 章讲过）。

这一章要做的，是一个你真的可以用的小工具。敲 `todo add 买菜`，它替你记下这件事；敲 `todo list`，它把要做的事列出来；敲 `todo done 2`，它把第 2 件标成已完成；敲 `todo remove 1`，它把第 1 件删掉。关掉终端，第二天再打开，事情还在，因为它们都写在一个叫 `tasks.json` 的文件里。先看用 JavaScript 写的版本，再一步一步用 Rust 重做一遍。

> **💡 生活比喻**
> 电话旁边放着一本记事本。家里人想办一件事，只要说一句固定格式的话：“记一件事，买菜”“念一遍”“第 2 件划掉”“第 1 件撕掉”。记事本只有一本，每办完一件事都要放回原处，下一个人来才找得到。
>
> 对应到程序里：那几句固定格式的话是命令行，每句话里的第一个词是子命令；记事本是文件 `tasks.json`，本子上记着的那些事是 `TodoList`；办完一件事把记事本放回原处，是 `save` 把改动写回文件；听懂这句话、照着去办的人是函数 `run`；站在门口听你说话的，是 clap。

### JavaScript 版本：用 commander 写的 todo

把下面这段代码存成 `todo.mjs`，先运行 `npm install commander`（npm 是 JavaScript 的包管理器，这条命令把 commander 装进当前文件夹），就可以用 `node todo.mjs add 买菜` 这样的命令运行它。`node` 是 Node.js，一个在浏览器之外运行 JavaScript 的程序。代码开头的 `import { … } from "…"` 把别的模块（把相关代码归在一起的一块）里的函数拿进来，相当于 Rust 的 `use`；`node:fs` 是 Node.js 自带的模块，读写文件的函数都在里面。

```js
// JavaScript —— 用 commander 写的 todo：每个子命令配一个函数，任务存进 tasks.json
import { Command } from "commander";
import { existsSync, readFileSync, writeFileSync } from "node:fs";

const FILE = "tasks.json";
function load() {                                          // 读出所有的任务
  if (!existsSync(FILE)) return [];                        // 还没有这个文件：从空列表开始
  return JSON.parse(readFileSync(FILE, "utf8"));           // 读出文字，再解析成任务的列表
}
function save(tasks) {                                     // 写回文件，每层缩进两个空格
  writeFileSync(FILE, JSON.stringify(tasks, null, 2));
}
function findTask(tasks, id) {                             // 按编号找一件任务
  const task = tasks.find((task) => task.id === id);
  if (!task) throw new Error(`no task with id ${id}`);     // 找不到：抛出一个错误
  return task;
}

const program = new Command();
program.command("add <title>").action((title) => {         // 登记子命令 add；<title> 是它后面必须跟的值
  const tasks = load();
  const id = Math.max(0, ...tasks.map((task) => task.id)) + 1;   // 比现在最大的编号大 1
  tasks.push({ id, title, done: false });
  save(tasks);
  console.log(`Added ${id}: ${title}`);
});
program.command("list").action(() => {
  for (const task of load()) console.log(`${task.id}. [${task.done ? "x" : " "}] ${task.title}`);
});
program.command("done <id>").action((id) => {
  const tasks = load();
  const task = findTask(tasks, Number(id));                // commander 默认交来的是字符串，要自己变成数字
  task.done = true;
  save(tasks);
  console.log(`Done ${task.id}: ${task.title}`);
});
program.command("remove <id>").action((id) => {
  const tasks = load();
  const task = findTask(tasks, Number(id));
  tasks.splice(tasks.indexOf(task), 1);                    // 从列表里删掉这一件
  save(tasks);
  console.log(`Removed ${task.id}: ${task.title}`);
});
program.parse();                                           // 读真正的命令行，调用对应的子命令
```

上面这段 JavaScript 代码做的事：`const FILE = "tasks.json";` 给数据文件的名字起了一个简称 `FILE`（`const` 起的名字以后不能再改）。`load()` 读出所有的任务：文件还不存在时（`existsSync` 回答“没有”），交回一个空数组 `[]`；存在就先用 `readFileSync` 读出文字，再用 `JSON.parse` 解析成任务的列表。`save(tasks)` 反过来：`JSON.stringify(tasks, null, 2)` 把列表变成每层缩进两个空格的 JSON 文字，`writeFileSync` 把它写进文件。`JSON.parse` 和 `JSON.stringify` 是 JavaScript 自带的两个函数，分别相当于 Rust 这边的 `serde_json::from_str` 和 `to_string_pretty`。`findTask` 按编号找一件任务：`tasks.find(…)` 交回找到的那一件，找不到就是 `undefined`（这里没有值），这时用 `throw` 抛出一个错误。

`new Command()` 造出一个代表命令行程序的对象 `program`。后面每个 `program.command("…").action(…)` 登记一个子命令：`.action(…)` 里是一个箭头函数（arrow function，JavaScript 定义函数的一种简写：`(参数) => { 函数体 }`），它是这件事真正要做的工作；括号里的 `title`、`id` 是它的参数，接住命令行上跟在子命令后面的那个词。除了 `list` 只读不写，三个子命令的步骤差不多：先 `load()`，改一改列表，再 `save(tasks)`，最后用模板字符串（template literal，反引号包起来的一段文字，`${…}` 会被变量的值填上）打印一句结果。`add` 的新编号是“最大的编号加 1”：展开运算符 `...` 把所有编号摊开，交给 `Math.max`；列表是空的，`Math.max(0)` 就是 0。`tasks.push({ id, title, done: false })` 往列表末尾加一个对象（object，把几个值打包在一起的东西，`id`、`title`、`done` 是它的属性）。`list` 里的 `for (const task of load())` 是“对列表里的每一件任务各做一次”，每次打印一行，其中的 `task.done ? "x" : " "` 读作“`task.done` 是真的就取 `"x"`，否则取 `" "`”。`remove` 里的 `splice` 从列表里删掉一项。最后的 `program.parse()` 才让 commander 去读真正的命令行，认出是哪个子命令，再调用它。

它的运行结果和后面 Rust 版本的一模一样。可是试一试 `node todo.mjs done 9`，三个问题就露出来了（每个问题后面括号里的，是 Rust 版本对应的办法）：

- 找不到任务时，`throw` 出去的错误没有人接住：Node 打印出错的那一行、`Error: no task with id 9` 和一长串说明出错位置的文字，然后以退出码 1 结束（这些行的样子随 Node 的版本和文件存放的位置略有不同）。（办法：用 `Result` 交回错误。）
- `node todo.mjs done x` 里的 `x` 不会被发现写错了：`Number("x")` 得到 `NaN`（“不是数字”），程序照样只报 `no task with id NaN`，不说你写的根本不是数字。（办法：让 clap 这样的解析器检查类型。）
- 一件任务有哪些属性（`id`、`title`、`done`），代码里没有任何地方写明，写错了要到运行时才知道。（办法：用结构体写明数据的形状。）

***

## 用 Rust 把它做出来

Rust 版本分三块来写：数据和存取文件、命令行参数、把它们接起来的 `run` 和 `main`。先把前两块单独写出来看效果，最后合成完整的 `src/main.rs`。第 2 步和第 3 步各是一个单独的演示，各自带一个 `fn main`：每次用那一整块替换掉 `src/main.rs` 里的全部内容，两块不能接在同一个文件里。下面的 `#[derive(…)]` 叫派生宏：写在类型上方的属性（attribute），意思是“编译器，请替我把这部分代码写出来”。

### 第 1 步：创建项目

先运行 `cargo new todo`，再 `cd todo` 进入这个文件夹。然后用 `cargo add`（第 8.1 章讲过）把五个 crate 写进 `Cargo.toml`，一个一条命令：`cargo add clap --features derive`、`cargo add serde --features derive`、`cargo add serde_json`、`cargo add thiserror`、`cargo add anyhow`。`derive` 是 clap 和 serde 各自的一个特性（feature）：打开它，它们才能根据结构体的定义替我们生成代码。这一章所有代码都放进 `src/main.rs`。

### 第 2 步：数据、存取文件和错误类型

先看除了命令行以外的全部零件。`Task` 是一件任务：编号、内容、做完了没有。`TodoList` 是一张清单，四个方法正好是四个子命令要做的事：`add` 加一件，`done` 划掉一件，`remove` 删掉一件，`list` 把整个清单借出去看。`Task`、`TodoList` 和这四个方法合起来叫数据模型（data model）：它只管数据怎么变，不打印，也不认识命令行。要存进文件，先得能变成文字。`Serialize` 和 `Deserialize` 这两个派生宏（serde 的）替我们写好两个方向的转换（第 15.1 章讲过）。存进 `tasks.json` 的是这样一个 JSON 对象：`{"tasks": [{"id": 1, "title": "买菜", "done": false}]}`（实际写出来时每个字段各占一行）。

读写文件会失败，所以 `load` 和 `save` 都返回 `Result`。失败有好几种，交回来的错误类型也各不相同：读文件、写文件失败时是 `std::io::Error`；文件里的文字不是合法的 JSON 时是 `serde_json::Error`；还有我们自己的规矩“找不到这个编号的任务”。第 9 章的办法是自己定一个错误类型，把它们全装进去。读写文件的函数在标准库（装好 Rust 就自带的那一批基础代码）的 `std::fs` 里，下面直接写成 `fs`。

```rust
// Rust —— 数据、存取文件和错误类型：除了命令行以外的全部零件
use serde::{Deserialize, Serialize};
use std::{fs, io::ErrorKind, path::Path};
use thiserror::Error;

#[derive(Debug, Serialize, Deserialize)]        // Serialize：任务 → JSON；Deserialize：JSON → 任务
struct Task {
    id: u32,
    title: String,
    done: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]   // Default：TodoList::default() 交回一张空清单
struct TodoList {
    tasks: Vec<Task>,
}

impl TodoList {
    fn add(&mut self, title: &str) -> u32 {
        // 新任务的编号 = 现在最大的编号 + 1；清单是空的，就从 1 开始
        let id = self.tasks.iter().map(|task| task.id).max().unwrap_or(0) + 1;
        self.tasks.push(Task { id, title: title.to_string(), done: false });
        id
    }
    fn done(&mut self, id: u32) -> Option<&Task> {
        let task = self.tasks.iter_mut().find(|task| task.id == id)?;   // 没找到：直接返回 None
        task.done = true;
        Some(task)
    }
    fn remove(&mut self, id: u32) -> Option<Task> {
        let index = self.tasks.iter().position(|task| task.id == id)?;  // 先找到它排在第几个
        Some(self.tasks.remove(index))
    }
    fn list(&self) -> &[Task] {
        &self.tasks
    }
}

#[derive(Debug, Error)]
enum TodoError {
    #[error("no task with id {id}")]
    NotFound { id: u32 },
    #[error("could not read or write the task file")]
    Io(#[from] std::io::Error),
    #[error("the task file is not valid JSON")]
    Json(#[from] serde_json::Error),
}

type Result<T> = std::result::Result<T, TodoError>;   // 错误类型固定了，以后只写 Result<T>

fn load(path: &Path) -> Result<TodoList> {
    // let text = fs::read_to_string(path).unwrap_or_default();   // ❌ 读不到就当成空字符串：读文件的错误全被吞掉了
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        // 还没有这个文件（第一次运行）：从一张空清单开始，不算出错
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(TodoList::default()),
        Err(error) => return Err(error.into()),        // 别的读写错误：io::Error → TodoError::Io
    };
    Ok(serde_json::from_str(&text)?)                   // serde_json::Error → TodoError::Json
}

fn save(list: &TodoList, path: &Path) -> Result<()> {
    let text = serde_json::to_string_pretty(list)?;
    Ok(fs::write(path, text)?)                         // 写进文件；失败时是 Err(TodoError::Io(…))
}

fn main() -> Result<()> {
    let path = std::env::temp_dir().join("todo-demo-tasks.json");   // 临时目录里的一个文件
    let _ = fs::remove_file(&path);                    // 上次运行留下的文件先删掉
    let mut list = load(&path)?;                       // 文件还不存在：得到一张空清单
    list.add("买菜");
    list.add("写作业");
    println!("{}", list.done(2).unwrap().done);        // true
    println!("{}", list.done(9).is_none());            // true —— 没有编号是 9 的任务
    save(&list, &path)?;
    println!("{}", load(&path)?.list().len());         // 2 —— 写进去的又读回来了
    println!("{}", list.remove(1).unwrap().title);     // 买菜
    println!("{}", TodoError::NotFound { id: 9 });     // no task with id 9 —— 每个变体一句消息
    fs::write(&path, "not json")?;                     // 故意把文件弄坏
    println!("{}", load(&path).unwrap_err());          // the task file is not valid JSON
    fs::remove_file(&path)?;                           // 用完把临时文件删掉
    Ok(())
}
```

上面这段 Rust 代码做的事：`main` 先读文件（文件还不存在，得到一张空清单），加两件任务，试一试 `done`，存进文件再读回来，删掉一件，最后故意把文件弄坏，看 `load` 怎样报错。

- `add` 交回新任务的编号。算编号的那一行里，`iter().map(|task| task.id)` 是一条传送带，每次吐出一个编号；`.max()` 交回 `Option`，清单是空的就没有“最大的”，是 `None`；`unwrap_or(0)` 把 `None` 换成 0。所以新编号是“现在最大的编号加 1”，清单是空的就从 1 开始。注意算的是现在还留在清单里的编号：最大的那一件被删掉以后，它的编号会被新任务再用一次（文件末尾的测试查的就是这件事）。
- `done` 和 `remove` 找不到任务时交回 `None`：`?` 让方法就此返回（第 6.1 章讲过）。`find` 和 `position` 是一对（第 12 章），一个交回元素，一个交回下标，因为 `Vec::remove` 删的是“第几个”。
- `done` 要改清单，所以是 `&mut self`；它交回 `Option<&Task>`，调用的人只能看，不能再改。`remove` 交回 `Option<Task>`：那件任务已经从清单里拿了出来，连所有权一起交给了调用的人。
- `#[derive(Debug, Error)]` 让 thiserror 替 `TodoError` 实现 `Error` 这个 trait。`#[error("…")]` 给每个变体配一句消息，`{id}` 会被字段 `id` 的值填上；`main` 打印的 `no task with id 9` 和 `the task file is not valid JSON` 就是其中两句。
- `#[from]` 告诉 `?`：“拿到这种错误时，把它装进这个变体。”所以 `save` 里两个 `?` 各管一种错误，一行都不用多写；`load` 里的 `error.into()` 用的也是这段转换。`type Result<T> = …` 是类型别名（第 9.1 章讲过）：错误类型固定成 `TodoError`，以后只写 `Result<TodoList>`、`Result<()>`。
- `load` 把“读不到”分成两种：原因（`error.kind()`）是 `NotFound`，说明还没有这个文件，多半是第一次运行，交回一张空清单；别的原因照旧当成错误。`std::env::temp_dir()` 交回系统的临时目录（放临时文件的地方），`.join("文件名")` 在后面接上一个文件名，得到一个路径。例子里读写文件都用这样的路径，不会在你的项目文件夹里留下东西；`let _ = fs::remove_file(&path);` 是在删掉上次留下的文件，开头的 `let _ =` 表示“删没删成都不管”。

### 第 3 步：命令行参数

```rust
// Rust —— clap：一个结构体描述整个程序，一个枚举描述所有子命令
use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
struct Cli {
    #[command(subcommand)]          // 这个字段装的是子命令
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    Add { title: String },          // todo add 买菜
    List,                           // todo list
    Done { id: u32 },               // todo done 2
    Remove { id: u32 },             // todo remove 1
}

fn main() {
    // try_parse_from：从一串现成的词里读参数，而不是去读真正的命令行
    let cli = Cli::try_parse_from(["todo", "add", "买菜"]).unwrap();
    println!("{:?}", cli.command);                             // Add { title: "买菜" }
    let error = Cli::try_parse_from(["todo", "done", "x"]).unwrap_err();
    println!("{error}");                                       // 下面三行（含空行）是 clap 的报错
}
```

上面这段 Rust 代码做的事：`main` 拿两串现成的词各试一次 `Cli::try_parse_from`，一串成功，一串失败。commander 用一连串首尾相接的调用来描述子命令；clap 从类型里读出同样的信息（第 2 章和第 15 章都见过）。`Cli` 是描述整个程序的结构体，`#[derive(Parser)]` 让 clap 替它生成解析代码。它只有一个字段 `command`，上面的 `#[command(subcommand)]` 说明“这里装的是一个子命令”。`Command` 是一个枚举（和 commander 里的 `Command` 同名，但不是一回事），`#[derive(Subcommand)]` 让每个变体成为一个子命令：`Add { title: String }` 对应 `todo add 买菜`，变体名变成小写的 `add`，字段 `title` 接住后面的那一个词；`List` 没有字段，后面不用再写什么。完整的程序里，每个变体上面还有一行 `///` 注释，clap 拿它当帮助文字。

- `Cli::try_parse_from(["todo", "add", "买菜"])` 从一串现成的词里读参数，交回一个 `Result`：成功是 `Ok(Cli)`，失败是 `Err`，里面装着 clap 的错误。第一个词 `"todo"` 是程序名。`unwrap()` 不会崩溃，因为成功的那串词一定符合规矩。换成 `["todo", "done", "2"]`，得到的是 `Done { id: 2 }`：`id` 已经是数字了。
- 用它而不直接读命令行，是为了不管谁来运行、运行多少次，这一段代码的结果都一样。真正读命令行的是 `Cli::parse()`：解析失败时它不交回 `Err`，而是自己打印报错、结束程序，所以只放在下一步完整的 `main` 里。
- 交回来的 `Command` 要用 `match` 挑出是哪个变体（第 15 章见过），下一步的 `run` 就是这样分的工。和 commander 对比：那边默认交来的 `id` 是字符串，得自己写 `Number(id)`；这边字段类型写的是 `u32`，`todo done x` 在解析这一步就被拦下了，打印的是上面那句报错。

### 第 4 步：把它们接起来

下面是完整的 `src/main.rs`。前两步的定义放在一起（命令行那一块多了帮助文字：`about` 是帮助的第一行，每个变体上面的 `///` 注释是这个子命令的说明），新东西只有 `run`、`main` 和文件末尾的测试模块。

```rust
// Rust —— src/main.rs：完整的程序，测试放在文件末尾
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::{fs, io::ErrorKind, path::Path};
use thiserror::Error;

type Result<T> = std::result::Result<T, TodoError>;

#[derive(Debug, Error)]
enum TodoError {
    #[error("no task with id {id}")]
    NotFound { id: u32 },
    #[error("could not read or write the task file")]
    Io(#[from] std::io::Error),
    #[error("the task file is not valid JSON")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Serialize, Deserialize)]
struct Task {
    id: u32,
    title: String,
    done: bool,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct TodoList {
    tasks: Vec<Task>,
}

impl TodoList {
    fn add(&mut self, title: &str) -> u32 {
        let id = self.tasks.iter().map(|task| task.id).max().unwrap_or(0) + 1;
        self.tasks.push(Task { id, title: title.to_string(), done: false });
        id
    }
    fn done(&mut self, id: u32) -> Option<&Task> {
        let task = self.tasks.iter_mut().find(|task| task.id == id)?;
        task.done = true;
        Some(task)
    }
    fn remove(&mut self, id: u32) -> Option<Task> {
        let index = self.tasks.iter().position(|task| task.id == id)?;   // 先找到它排在第几个
        Some(self.tasks.remove(index))
    }
    fn list(&self) -> &[Task] {
        &self.tasks
    }
}

#[derive(Parser, Debug)]
#[command(about = "一个小小的待办事项工具")]     // about：帮助的第一行
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// 添加一个任务
    Add { title: String },
    /// 列出所有任务
    List,
    /// 把一个任务标记为已完成
    Done { id: u32 },
    /// 删除一个任务
    Remove { id: u32 },
}

fn load(path: &Path) -> Result<TodoList> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(TodoList::default()),
        Err(error) => return Err(error.into()),
    };
    Ok(serde_json::from_str(&text)?)
}

fn save(list: &TodoList, path: &Path) -> Result<()> {
    let text = serde_json::to_string_pretty(list)?;
    Ok(fs::write(path, text)?)
}

fn run(cli: Cli, path: &Path) -> Result<()> {
    let mut list = load(path)?;
    match cli.command {
        Command::Add { title } => {
            let id = list.add(&title);
            println!("Added {id}: {title}");
        }
        Command::List => {
            for task in list.list() {
                let mark = if task.done { "x" } else { " " };
                println!("{}. [{mark}] {}", task.id, task.title);
            }
            return Ok(());                          // 只是看一看：清单没有变，不用保存
        }
        Command::Done { id } => {
            // let task = list.done(id)?;   // ❌ error[E0277]: the `?` operator can only be used on `Result`s, not `Option`s, in a function that returns `Result`（done 交回的是 Option，不是 Result）
            let task = list.done(id).ok_or(TodoError::NotFound { id })?;
            println!("Done {}: {}", task.id, task.title);
        }
        Command::Remove { id } => {
            let task = list.remove(id).ok_or(TodoError::NotFound { id })?;
            println!("Removed {}: {}", task.id, task.title);
        }
    }
    save(&list, path)                               // 改动过清单的三个子命令都走到这里
}

fn main() -> anyhow::Result<()> {
    // 不带参数运行时，clap 会打印用法并以退出码 2 结束程序，下面两行都不会执行
    let cli = Cli::parse();
    run(cli, Path::new("tasks.json"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_done_and_remove_work_by_id() {
        let mut list = TodoList::default();
        assert_eq!(list.add("买菜"), 1);             // 编号从 1 开始
        assert_eq!(list.add("写作业"), 2);
        assert!(list.done(2).unwrap().done);
        assert!(list.done(9).is_none());
        assert_eq!(list.remove(2).unwrap().title, "写作业");
        assert_eq!(list.add("跑步"), 2);             // 最大的编号 2 删掉了，新任务接着用 2
    }

    #[test]
    fn run_keeps_the_tasks_in_the_file() -> Result<()> {
        let path = std::env::temp_dir().join("todo-test-tasks.json");
        let _ = fs::remove_file(&path);              // 上次运行留下的文件先删掉
        let cli = Cli::try_parse_from(["todo", "add", "买菜"]).unwrap();   // 不去读真正的命令行
        run(cli, &path)?;
        assert_eq!(load(&path)?.list().len(), 1);
        let cli = Cli::try_parse_from(["todo", "done", "9"]).unwrap();
        assert_eq!(run(cli, &path).unwrap_err().to_string(), "no task with id 9");
        fs::remove_file(path)?;
        Ok(())
    }
}
```

- `run` 收下两样东西：解析好的命令，和数据文件的路径。`match cli.command` 的每个分支对应一个子命令，分支里的 `title`、`id` 直接当变量用。`done` 和 `remove` 那两个分支里的 `ok_or`，是把“没找到”（`None`）变成我们自己的错误。
- `List` 分支先打印，再用 `return Ok(())` 离开：只是看一看，清单没有变，不用保存。另外三个分支都往下走到 `save`。
- `main` 只做两件事：读命令行，再把数据文件的位置交给 `run`。`tasks.json` 是一个相对路径：程序在哪个文件夹里运行，用的就是那个文件夹里的 `tasks.json`，所以要先进入项目文件夹再运行。`run` 交回 `Err` 时，`?` 让 `main` 也返回 `Err`，程序打印 `Error: …`，以退出码 1 结束。
- 文件末尾的 `mod tests` 只在运行 `cargo test` 时才编译（第 14.1 章讲过）。第一个测试只碰数据模型：编号从 1 开始；`done` 找不到任务时交回 `None`；最大的编号 2 被删掉以后，新任务又用上了 2。
- 第二个测试调用 `run`。命令是用 `Cli::try_parse_from` 造出来的，数据文件的路径由测试指定，是临时目录里的 `todo-test-tasks.json`，所以测试不读真正的命令行，也不会动到你的任务。运行 `cargo test`，两个测试的名字后面都跟着 `ok`。测试函数也可以返回 `Result<()>`：中间哪一步出了错，`?` 就让这个测试失败，并把这个错误打印出来。

把程序敲进 `src/main.rs`，在项目文件夹里运行（cargo 自己打印的 `Compiling`、`Finished`、`Running` 几行没有抄在这里）：

```bash
$ cargo run -- add 买菜
Added 1: 买菜
$ cargo run -- add 写作业
Added 2: 写作业
$ cargo run -- list
1. [ ] 买菜
2. [ ] 写作业
$ cargo run -- done 2
Done 2: 写作业
$ cargo run -- remove 1
Removed 1: 买菜
$ cargo run -- done 9
Error: no task with id 9
```

最后一条命令跑完，cargo 还会在后面补一行 `error: process didn't exit successfully: … (exit code: 1)`（中间省略的是程序的路径和命令行参数）：那是 cargo 在转述“程序以退出码 1 结束”，不是又出了一个错。每条命令都先读 `tasks.json`；改动了清单的命令（`add`、`done`、`remove`）会把清单写回去，所以下一次运行记得上一次的事。第一次运行时还没有 `tasks.json`，`load` 把这当成一张空清单，所以第一件任务的编号是 1。下面为了简短，把 `cargo run -- list` 这样的命令直接写成 `todo list`。`todo done 2` 之后再运行一次 `todo list`，第 2 件后面的 `[ ]` 就变成 `[x]` 了。

不带任何参数运行（`cargo run`），clap 会打印帮助：第一行是 `about` 里写的那句 `一个小小的待办事项工具`，然后是 `Usage: todo <COMMAND>` 和子命令的列表，程序以退出码 2 结束，`main` 的第二行不会执行。Usage 那一行写的是程序文件的名字：在 Windows 上是 `todo.exe`，在 macOS 和 Linux 上是 `todo`（第 2 章的 `hello.exe` 也是这样来的）。

### 常见错误

**错误 1：在返回 `Result` 的函数里，对 `Option` 用 `?`。** `done` 找不到任务时交回的是 `None`，可 `run` 该交回的是 `Err(TodoError::NotFound { … })`。把上面 `run` 里注释掉的那一行恢复、把它下面一行删掉，编译器报的是：

```text
error[E0277]: the `?` operator can only be used on `Result`s, not `Option`s, in a function that returns `Result`
  --> src/main.rs:99:37
   |
84 | fn run(cli: Cli, path: &Path) -> Result<()> {
   | ------------------------------------------- this function returns a `Result`
...
99 |             let task = list.done(id)?;
   |                                     ^ use `.ok_or(...)?` to provide an error compatible with `std::result::Result<(), TodoError>`
```

只看箭头：`^` 指着出错的 `?`，提示里已经写出了改法。`?` 的规矩是“装什么盒子就拆什么盒子”：在返回 `Result` 的函数里只能用在 `Result` 上，在返回 `Option` 的函数里只能用在 `Option` 上（第 6.1 章用的是后一种）。所以先要把 `None` 换成一个错误：`list.done(id).ok_or(TodoError::NotFound { id })?`。`ok_or` 把 `None` 变成 `Err(你给的那个错误)`，`Some(任务)` 原样变成 `Ok(任务)`，`?` 这才能接着用。

**错误 2：读不到文件，就当成空的。** “读不到就从空的开始”很容易记成“读不到就别管”。第 2 步的 `load` 里注释掉的那一行就是这样：`unwrap_or_default()` 的意思是“失败了就改用这种类型的默认值”。照它的思路写下去（`load` 直接交回 `TodoList`，解析 JSON 那一步也用 `unwrap_or_default()`），代码能编译、能运行，还更短。可是把 `tasks.json` 改坏（删得只剩 `{"tasks": [`）再试：`todo list` 什么都不打印，好像根本没有任务；`todo add 跑步` 打印 `Added 1: 跑步`，然后把文件整个重写成只有这一件任务。原来记着的事全没了，程序一个字也没提。现在的 `load` 只把“没有这个文件”当成空清单，别的原因都交回 `Err`：同一个坏文件，它打印 `Error: the task file is not valid JSON` 和原因，以退出码 1 结束，文件原样不动。

### 深入一点：出错时打印什么

> **💡 生活比喻**
> 快递出了问题，你去窗口问“我的包裹怎么了”。只听到一句“送不到”，你没法办；窗口要说清楚才行：“送不到，因为车在半路抛锚了，因为大雨封了路。”一层一层的原因都告诉你，你才知道该等、该改地址，还是该换一家。
>
> 对应到程序里：窗口说的第一句是我们自己的错误消息，也就是 `TodoError` 的 `#[error]`；后面的每一层是它的来源（source），也就是最初出事的那个错误。

`main` 返回 `anyhow::Result<()>`，出错时 Rust 替我们做三件事：打印 `Error:` 和错误的消息，再打印全部来源，最后以退出码 1 结束。把 `tasks.json` 改坏试一试：用文本编辑器（比如 Windows 的记事本）打开它，删得只剩 `{"tasks": [`，保存，再运行 `cargo run -- list`：

```bash
$ cargo run -- list
Error: the task file is not valid JSON

Caused by:
    EOF while parsing a list at line 1 column 11
```

- `Error:` 后面是 `TodoError::Json` 的消息。`Caused by:`（起因）下面是最初那个 `serde_json::Error` 说的话：读到一个列表的一半，文字就没了。文件原样没动。
- `run` 交回的明明是 `TodoError`，是 `main` 里的 `?` 把它变成了 `anyhow::Error`：几乎任何错误类型都能这样变过去，只要它实现了 `Error` 这个 trait；原因链由 anyhow 替你保管（第 9 章讲过）。
- 想自己决定打印什么、用哪个退出码结束，就别让 `main` 返回 `Result`，改成用 `if let Err(error) = run(…)` 接住它，用 `eprintln!`（写到标准错误，给人的提示不会混进结果里）打印，再调用 `std::process::exit(1)`。要是图省事，把 `main` 的返回类型写成我们自己的 `Result<()>`，出错时打印的会是 Debug 模样：`Error: NotFound { id: 9 }`，而不是 `#[error]` 里那句消息，原因也不打印。

所以这个程序有三种退出码：0，一切正常；1，程序自己的错误（`todo done 9`，或者文件坏了）；2，clap 发现命令写错了（`todo done x`），这时它自己打印报错，`main` 的第二行根本不会执行。

> 📌 **另请参阅：** [第 8.1 章 — 包管理：Cargo 和 npm](ch08-1-package-management-cargo-vs-npm.md) 讲怎样添加依赖、读懂 `Cargo.toml`；[第 9 章 — 错误处理](ch09-error-handling.md) 是这一章错误类型的来历；[第 14.1 章 — 测试](ch14-1-testing.md) 讲 `#[cfg(test)]` 和 `#[test]`。

---

## 练习

<details>
<summary><strong>🏋️ 练习：只列出没做完的任务</strong>（点击展开）</summary>

**挑战**：给 `TodoList` 加一个方法 `pending`，交回所有还没做完的任务，再把它们的编号打印出来。

1. 签名写成 `fn pending(&self) -> Vec<&Task>`：它只读，所以是 `&self`；交回的列表里装的是 `&Task`，也就是借来用的任务，不是副本。
2. 用 `iter()` 和 `filter` 挑出 `done` 是 `false` 的任务，最后 `collect()`（第 12 章讲过）。放进三件任务，其中一件已完成：先打印没做完的那些的编号，再打印还剩几件。

<details>
<summary>🔑 参考答案</summary>

```rust
struct Task {
    id: u32,
    done: bool,
}

struct TodoList {
    tasks: Vec<Task>,
}

impl TodoList {
    fn pending(&self) -> Vec<&Task> {                 // 只借来看：元素是 &Task，不是副本
        self.tasks.iter().filter(|task| !task.done).collect()
    }
}

fn main() {
    let list = TodoList {
        tasks: vec![Task { id: 1, done: false }, Task { id: 2, done: true }, Task { id: 3, done: false }],
    };
    for task in list.pending() {
        println!("{}", task.id);                      // 先打印 1，再打印 3
    }
    println!("{} tasks left", list.pending().len());  // 2 tasks left
}
```

**关键要点**：`collect()` 要知道收成什么类型，所以返回类型 `Vec<&Task>` 不能省；交回的是引用，一件任务也没有复制。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：加一个 `undo` 子命令</strong>（点击展开）</summary>

**挑战**：给这一章的程序加一个子命令 `todo undo 2`，把第 2 件任务改回“没完成”。

1. 给枚举 `Command` 加一个变体 `Undo { id: u32 }`，上面写一行 `///` 注释当帮助文字。
2. 给 `TodoList` 加一个方法 `undo`，和 `done` 只差一处：把 `task.done` 改成 `false`。再在 `run` 的 `match` 里加上 `Command::Undo { id } => …` 分支。
3. 先加上变体、别加分支，编译一次：报错是 ``error[E0004]: non-exhaustive patterns: `Command::Undo { .. }` not covered``（`match` 漏了一种情况）。读完再补上分支。下面的参考答案只检查第 1 条和第 2 条里 `match` 的那一半：它不碰清单，只看子命令认得对不对。

<details>
<summary>🔑 参考答案</summary>

```rust
use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
    Done { id: u32 },
    /// 把一个任务改回没完成
    Undo { id: u32 },
}

fn main() {
    for words in [["todo", "done", "2"], ["todo", "undo", "2"]] {
        let cli = Cli::try_parse_from(words).unwrap();
        match cli.command {
            Command::Done { id } => println!("done {id}"),      // done 2
            Command::Undo { id } => println!("undo {id}"),      // undo 2
        }
    }
}
```

**关键要点**：子命令就是枚举的变体。多加一个变体，每一处 `match` 它的代码都会被编译器点出名来，逼你决定新命令该怎么办。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：空标题要拒绝</strong>（点击展开）</summary>

**挑战**：`todo add "   "`（引号里只有空格）现在会加进去一件没有内容的任务。改一改，让它报错，而且不占编号。

1. 给 `TodoError` 加一个变体 `EmptyTitle`，消息是 `the title must not be empty`。
2. `add` 的返回类型改成 `Result<u32>`：先用 `trim()` 去掉标题开头和结尾的空白，剩下的是空的，就返回 `Err(TodoError::EmptyTitle)`。
3. `run` 里调用 `list.add(&title)` 的那一行现在交回一个 `Result`，在它后面加上 `?`。文件末尾第一个测试里的三处 `list.add(…)` 也要在后面接上 `.unwrap()`，否则 `cargo test` 编译不过。参考答案只写和这道题有关的部分：错误类型里只有新加的变体，`add` 是一个独立的函数，返回类型写了全称。

<details>
<summary>🔑 参考答案</summary>

```rust
use thiserror::Error;

#[derive(Debug, Error)]
enum TodoError {
    #[error("the title must not be empty")]
    EmptyTitle,
}

#[derive(Debug)]
struct Task {
    id: u32,
    title: String,
}

fn add(tasks: &mut Vec<Task>, title: &str) -> Result<u32, TodoError> {
    let title = title.trim();                    // 去掉开头和结尾的空白
    if title.is_empty() {
        return Err(TodoError::EmptyTitle);       // 空标题不收，也不占编号
    }
    let id = tasks.iter().map(|task| task.id).max().unwrap_or(0) + 1;
    tasks.push(Task { id, title: title.to_string() });
    Ok(id)
}

fn main() {
    let mut tasks = Vec::new();
    for title in ["买菜", "   ", "写作业"] {
        match add(&mut tasks, title) {
            Ok(id) => println!("added task {id}"),
            Err(error) => println!("{error}"),   // the title must not be empty
        }
    }
    println!("{:?}", tasks);                     // [Task { id: 1, title: "买菜" }, Task { id: 2, title: "写作业" }]
}
```

**关键要点**：来自外部的输入（这里是命令行上的标题）要检查。检查不过时交回一个 `Err`，调用的人用 `?` 接住，清单里就不会出现没内容的任务。

</details>
</details>

***
