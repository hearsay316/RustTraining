## 实战：做一个待办事项命令行工具

> **你将学到什么：** 把前面学过的东西拼成一个完整的程序。用结构体 `Task` 和 `TodoList` 表示待办事项。用 serde_json 把它们存进文件 `tasks.json`，再读回来。用 thiserror 写出自己的错误类型 `TodoError`，配一个 `Result` 别名。用 clap 读懂 `todo add 买菜`、`todo list`、`todo done 2`、`todo remove 1` 这样的命令。把干活的 `run` 和读命令行的 `main` 分开。最后给它们写单元测试。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **命令行工具（command-line tool）**：在终端里运行的小程序。你敲一行命令，它做一件事，把结果打印出来。
> - **命令行参数、子命令（subcommand）**：运行程序时跟在命令后面的那些词，叫参数。跟在工具名后面的第一个词叫子命令，它决定这一次要做什么。`todo add 买菜` 里，`add` 是子命令，`买菜` 是它后面的参数。
> - **clap 和 commander**：两个专门读取和检查命令行参数的包。clap 是 Rust 的一个 crate，相当于 npm 的包。commander 是 JavaScript 里的那一个。第 2 章的“初识 clap”那一节见过 clap。
> - **JSON、serde、serde_json**：JSON 是一种用纯文字写数据的格式，比如 `{"id": 1, "done": false}`。serde 和 serde_json 是把结构体和 JSON 文字互相转换的两个 crate（第 15.1 章讲过）。
> - **数据模型（data model）**：程序里用来表示一样东西的类型，以及它能做的事。这一章是 `Task`、`TodoList` 和它的四个方法。它只管数据怎么变，不打印，也不认识命令行。
> - **错误类型、`Result` 别名**：错误类型是函数失败时交回来的那一种值。这一章用枚举自己定一个，叫 `TodoError`。thiserror 是帮我们写它的 crate。`Result` 别名是给 `Result<T, TodoError>` 起的简称 `Result<T>`（第 9.1 章讲过）。
> - **anyhow**：另一个管错误的 crate，什么错误都装得下，给程序自己用（第 9 章讲过）。
> - **退出码（exit code）**：程序结束时交给系统的一个数字。0 表示一切正常，别的数字表示出了问题。
> - **单元测试（unit test）**：只检查一个小函数的测试（第 14.1 章讲过）。

这一章要做的，是一个你真的可以用的小工具。敲 `todo add 买菜`，它替你记下这件事。敲 `todo list`，它把要做的事列出来。敲 `todo done 2`，它把 2 号那件标成已完成。敲 `todo remove 1`，它把 1 号那件删掉。关掉终端，第二天再打开，事情还在。因为它们都写在一个叫 `tasks.json` 的文件里。这里的 2 和 1 是任务的编号。编号跟着任务走，不是任务在列表里的位置。删掉 1 号以后，剩下那件还是 2 号。

> **💡 生活比喻**
> 电话旁边放着一本记事本。家里人想办一件事，只要说一句固定格式的话：“记一件事，买菜”“念一遍”“2 号那件划掉”“1 号那件撕掉”。记事本只有一本。每办完一件事都要放回原处，下一个人来才找得到。
>
> 对应到程序里：那几句固定格式的话是命令行。每句话里的第一个词是子命令，说到的号码是任务的编号。记事本是文件 `tasks.json`，本子上记着的那些事是 `TodoList`。取本子翻开，是 `load`。办完一件事把记事本放回原处，是 `save`。听懂这句话、照着去办的人，是函数 `run`。站在门口听你说话、听不懂就请你说清楚的，是 clap。

先看用 JavaScript 写的版本。再一步一步用 Rust 重做一遍。

### 先看用 JavaScript 写的版本

先新建一个文件夹，起名 `todo-js`。用文件资源管理器打开它，在地址栏输入 `powershell`，按回车。终端就开在这个文件夹里了。提示符是终端里每行开头的那段字。它的末尾写着 `todo-js`，就说明对了。下面的命令都在这个窗口里打。

先装 commander。npm 是 JavaScript 的包管理器。第 2 章是先运行 `npm init` 再装包。这里不用：文件夹里还没有 `package.json`，npm 会自己写一个。这条命令把 commander 装进当前这个文件夹：

```bash
$ npm install commander
```

装完以后，文件夹里会多出 `package.json`、`package-lock.json` 和 `node_modules` 文件夹。第一个是 npm 刚写的。后两个第 2 章说过。

再用编辑器在 `todo-js` 里新建一个文件，存成 `todo.mjs`。VS Code 里先点“文件”→“打开文件夹”，选中 `todo-js`。再在左边右键点文件夹名，选“新建文件”，打 `todo.mjs`，回车。下面五块代码要连在一起，依次贴进去。每块第一行的注释是给你看的，贴不贴都行。先切英文输入法再打代码。

```js
// JavaScript —— 用 commander 写的 todo（第 1 块）：读文件、写文件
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
```

上面这段 JavaScript 代码做的事，分四条：

- 开头两行 `import { … } from "…"` 把别的模块里的函数拿进来，相当于 Rust 的 `use`。`commander` 是刚装的那个包。`node:fs` 是 Node.js 自带的模块，读写文件的函数都在里面。
- `const FILE = "tasks.json";` 给数据文件的名字起了简称 `FILE`。`const` 起的名字以后不能再改。
- `load()` 是取本子。`existsSync(FILE)` 问一句“有这个文件吗”。没有就交回一个空数组 `[]`。有就用 `readFileSync` 读出文字，再用 `JSON.parse` 把文字解析成任务的列表。
- `save(tasks)` 是把本子放回去，方向反过来。`JSON.stringify(tasks, null, 2)` 把列表变成 JSON 文字，每层缩进两个空格。`writeFileSync` 把它写进文件。

`JSON.parse` 和 `JSON.stringify` 是 JavaScript 自带的两个函数。它们相当于 Rust 这边的 `serde_json::from_str` 和 `to_string_pretty`。

```js
// JavaScript —— commander 版 todo（第 2 块）：按编号找任务，造出 program
function findTask(tasks, id) {                             // 按编号找一件任务
  const task = tasks.find((task) => task.id === id);
  if (!task) throw new Error(`no task with id ${id}`);     // 找不到：抛出一个错误
  return task;
}

const program = new Command();
```

上面这段 JavaScript 代码做的事：`findTask` 按编号找一件任务。`tasks.find(…)` 交回找到的那一件。找不到就是 `undefined`，意思是“这里没有值”。这时用 `throw` 抛出一个错误。错误里带着一句 `no task with id 9` 这样的话。`new Command()` 造出一个对象 `program`，它代表你的命令行程序。

```js
// JavaScript —— commander 版 todo（第 3 块）：子命令 add 和 list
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
```

上面这段 JavaScript 代码做的事，分四条：

- `program.command("add <title>")` 登记子命令 `add`。尖括号里的 `<title>` 是它后面必须跟的值。`.action(…)` 里是一个箭头函数：`(title) => { … }`。括号里的 `title` 是接值的名字。花括号里才是这件事真正要做的工作。`title` 接住命令行上跟在 `add` 后面的那个词。
- 这个函数的步骤和记事本一样：先 `load()` 取本子，改一改，再 `save(tasks)` 放回去。最后打印一句结果。改的这一下是 `tasks.push({ id, title, done: false })`：往列表末尾加一件任务。
- 新编号是 `Math.max(0, ...tasks.map((task) => task.id)) + 1`。前面的 `...` 把所有编号摊开，交给 `Math.max` 取最大的。列表是空的，`Math.max(0)` 就是 0。再加 1，所以第一件任务的编号是 1。
- `list` 只读不写。`for (const task of load())` 对每一件任务各做一次。`task.done ? "x" : " "` 读作“做完了就取 `"x"`，否则取 `" "`”。反引号包起来的那段文字里，`${…}` 会被变量的值填上。

```js
// JavaScript —— commander 版 todo（第 4 块）：子命令 done
program.command("done <id>").action((id) => {
  const tasks = load();
  const task = findTask(tasks, Number(id));                // commander 默认交来的是字符串，要自己变成数字
  task.done = true;
  save(tasks);
  console.log(`Done ${task.id}: ${task.title}`);
});
```

上面这段 JavaScript 代码做的事：`done` 子命令把一件任务标成已完成。`id` 接住命令行上的编号。commander 交来的是一段文字，所以要自己用 `Number(id)` 变成数字。找到那件任务，把它的 `done` 改成 `true`，再存回去。

```js
// JavaScript —— commander 版 todo（第 5 块）：子命令 remove，最后读命令行
program.command("remove <id>").action((id) => {
  const tasks = load();
  const task = findTask(tasks, Number(id));
  tasks.splice(tasks.indexOf(task), 1);                    // 从列表里删掉这一件
  save(tasks);
  console.log(`Removed ${task.id}: ${task.title}`);
});
program.parse();                                           // 读真正的命令行，调用对应的子命令
```

上面这段 JavaScript 代码做的事：`remove` 子命令删掉一件任务。`splice` 从列表里删掉一项。最后一行 `program.parse()` 才让 commander 去读真正的命令行。它认出是哪个子命令，再调用对应的那个函数。

存好以后试一试。命令里有中文，打到“买菜”“写作业”时切回中文输入法：

```bash
$ node todo.mjs add 买菜
Added 1: 买菜
$ node todo.mjs add 写作业
Added 2: 写作业
$ node todo.mjs list
1. [ ] 买菜
2. [ ] 写作业
$ node todo.mjs done 2
Done 2: 写作业
$ node todo.mjs remove 1
Removed 1: 买菜
```

`node` 是 Node.js，一个在浏览器之外运行 JavaScript 的程序。这个版本也会在你运行命令的那个文件夹里写出一个 `tasks.json`。后面 Rust 版本的运行结果，和这里一模一样。

### JavaScript 版本露出的三个问题

试一试 `node todo.mjs done 9`。清单里没有 9 号任务。屏幕上会刷出一大段，开头几行是这样。路径随你的电脑不同。行号按连注释一起贴的样子算，不贴注释的话是 14：

```text
$ node todo.mjs done 9
file:///…/todo.mjs:16
  if (!task) throw new Error(`no task with id ${id}`);
                   ^

Error: no task with id 9
    at findTask (file:///…/todo.mjs:16:20)
    …后面还有十来行，都是 at 开头的位置
Node.js v20.19.5
```

最后一行是 Node 的版本号，你的可能不同。

三个问题就露出来了。每个问题后面括号里的，是 Rust 版本对应的办法：

- **找不到任务时，错误没有人接住。** `throw` 出去的错误一路冲到最外面。Node 打印出错的那一行、一句 `Error: …` 和一长串位置，然后以退出码 1 结束。（办法：用 `Result` 交回错误，一句一句处理。）
- **`node todo.mjs done x` 里的 `x` 不会被发现写错了。** `Number("x")` 得到 `NaN`，意思是“不是数字”。程序照样只报 `no task with id NaN`。它不说你写的根本不是数字。（办法：让 clap 这样的解析器检查类型。）
- **一件任务有哪些属性，代码里没有任何地方写明。** `id`、`title`、`done` 写错了要到运行时才知道。（办法：用结构体把数据的形状写出来。）

***

## 用 Rust 把它做出来

> **📖 名词解释**（这一部分的词）
> - **`#[derive(…)]`（派生宏）**：写在类型上方的一个标注，意思是“编译器，请替我把这部分代码写出来”。第 12.1 章讲过。
> - **`cargo add`**：往 `Cargo.toml` 里加一个依赖的命令（第 8.1 章讲过）。
> - **特性（feature）**：一个 crate 里可以单独打开的功能。`--features derive` 是“把名字叫 `derive` 的那一项也打开”。
> - **相对路径**：像 `tasks.json` 这样不带文件夹的路径。程序在哪个文件夹里运行，指的就是那个文件夹里的文件。
> - **临时目录**：系统放临时文件的地方。Windows 上它在 `C:\Users\你的名字\AppData\Local\Temp`。

这一章用到的东西前面都讲过：

| Rust 版本里的部分 | 讲过的章节 |
|---|---|
| `struct`、`impl`、方法、`Vec` | [第 5 章 — 数据结构和集合](ch05-data-structures-and-collections.md) |
| `Option`、`match`、`?`、`ok_or` | [第 6 章 — 枚举与模式匹配](ch06-enums-and-pattern-matching.md)、[第 9 章 — 错误处理](ch09-error-handling.md) |
| `thiserror`、`#[from]`、`Result` 别名 | [第 9.1 章 — crate 级别的错误类型和 Result 别名](ch09-1-crate-level-error-types-and-result-alias.md) |
| `iter()`、`map`、`find`、`position` | [第 12 章 — 闭包和迭代器](ch12-closures-and-iterators.md) |
| serde、serde_json | [第 15.1 章 — JS 开发者必备的 crate](ch15-1-essential-crates-for-javascript-developers.md) |
| `#[test]`、`#[cfg(test)]` | [第 14.1 章 — 测试](ch14-1-testing.md) |
| clap、`Args::parse()`、子命令 | [第 2 章 — 上手入门](ch02-getting-started.md)、[第 15 章 — 迁移模式和案例研究](ch15-migration-patterns-and-case-studies.md) |

Rust 版本分四步来做。第 2 步写数据和存取文件。第 3 步写命令行参数。第 4 步把它们接起来。每一块代码都不超过 12 行。你跟着一块一块敲，敲完一块读一段讲解。每块第一行是注释，用来说明这块放在哪。注释可以不打。打代码前先切英文输入法。

### 第 1 步：创建项目

回到 `todo-js` 那个终端窗口。先输入 `cd ..`，回到上一级文件夹。提示符的末尾不再有 `todo-js`，就对了。然后依次打下面几行：

```bash
$ cargo new todo
$ cd todo
$ cargo add clap --features derive
$ cargo add serde --features derive
$ cargo add serde_json
$ cargo add thiserror
$ cargo add anyhow
```

`cargo add` 把五个 crate 写进 `Cargo.toml`。clap 读命令行。serde 和 serde_json 管 JSON。thiserror 帮我们写错误类型。anyhow 给 `main` 用。`derive` 是 clap 和 serde 各自的一个特性。打开它，它们才能根据结构体的定义替我们生成代码。

`cargo add` 会把每个 crate 当前完整的版本号写进 `Cargo.toml`。下面是写好以后的文件。版本号是它当下找到的那个，你的电脑上可能不同：

```toml
[package]
name = "todo"
version = "0.1.0"
edition = "2024"

[dependencies]
anyhow = "1.0.105"
clap = { version = "4.6.10", features = ["derive"] }
serde = { version = "1.0.230", features = ["derive"] }
serde_json = "1.0.158"
thiserror = "2.0.28"
```

这一章所有代码都放进 `todo` 的 `src/main.rs`。用编辑器打开 `todo` 文件夹，再点开 `src` 里的 `main.rs`。把里面原来的内容全删掉。

再建一个做小实验用的项目，起名 `lab`。它和 `todo` 放在一起。后面有几块独立的小程序，都放在 `lab` 里运行。回到上一级文件夹再建：

```bash
$ cd ..
$ cargo new lab
$ cd lab
$ cargo add clap --features derive
$ cargo add serde_json
```

再给 `lab` 开一个终端：用文件资源管理器打开 `lab`，在地址栏输入 `powershell`，回车。这个新窗口就是以后的“lab 窗口”。原来那个窗口现在停在 `lab` 里。在里面输入 `cd ..\todo`，提示符的末尾变回 `todo`。它就是以后的“todo 窗口”。没说的命令都在“todo 窗口”里打。

### 第 2 步：数据、存取文件和错误类型

先写除了命令行以外的全部零件。`Task` 是一件任务：编号、内容、做完了没有。`TodoList` 是一张清单。它有四个方法，正好是四个子命令要做的事。`add` 加一件，`done` 划掉一件。`remove` 删掉一件，`list` 把整个清单借出去看。`Task`、`TodoList` 和这四个方法合起来叫数据模型。它只管数据怎么变，不打印，也不认识命令行。

要存进文件，先得能变成文字。`Serialize` 和 `Deserialize` 是 serde 的两个派生宏。它们替我们写好两个方向的转换。存进 `tasks.json` 的是下面这样的文字。每个字段各占一行：

```json
{
  "tasks": [
    {
      "id": 1,
      "title": "买菜",
      "done": false
    }
  ]
}
```

上面这段 JSON 是运行过 `todo add 买菜` 之后，文件里的样子。花括号包起来的这一整段叫一个 JSON 对象。

读写文件会失败，所以 `load` 和 `save` 都交回 `Result`。失败有好几种，交回来的错误类型也各不相同。读文件、写文件失败时是 `std::io::Error`。文件里的文字不是合法的 JSON 时是 `serde_json::Error`。还有我们自己的规矩“找不到这个编号的任务”。第 9.1 章的办法是自己定一个错误类型，把它们全装进去。

先写文件开头。第一行 `use` 请进 serde 的两个派生宏。`fs`、`Path`、`ErrorKind` 这些，等用到时再请。然后是 `Task`：

```rust
// src/main.rs 的开头：请进 serde 的两个派生宏，再写一件任务长什么样
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]        // Serialize：任务 → JSON；Deserialize：JSON → 任务
struct Task {
    id: u32,
    title: String,
    done: bool,
}
```

上面这段 Rust 代码做的事，逐行看。行号把第一行注释算进去。

- 第 2 行请进 serde 的两个派生宏。`use` 是一条导入语句，第 2 章讲过。
- 第 4 行，`#[derive(Debug, Serialize, Deserialize)]` 做三件事。`Debug` 让任务能用 `{:?}` 打印（第 3 章讲过）。`Serialize` 让任务能变成 JSON。`Deserialize` 让 JSON 能变回任务。
- 第 5 到 9 行是 `Task`。它有三个字段。`id` 是编号，类型 `u32`，不能是负数。`title` 是内容，一段文字。`done` 是“做完了没有”，只有 `true` 和 `false` 两种。

接着写一张清单。接在 `Task` 的后面，中间空一行：

```rust,ignore
// 一张待办清单
#[derive(Debug, Default, Serialize, Deserialize)]   // Default：TodoList::default() 交回一张空清单
struct TodoList {
    tasks: Vec<Task>,
}
```

上面这段 Rust 代码做的事：`TodoList` 只有一个字段 `tasks`。它是一个 `Vec<Task>`，装着所有任务。`Vec` 是可变长度的列表，第 5 章讲过。多出来的 `Default` 是“默认值”的意思。有了它，`TodoList::default()` 就能用。它交回一个“什么都没有”的清单：`tasks` 是一个空的 `Vec`。第 6 章的 `unwrap_or_default()` 说的“这种类型自己的默认值”，就是它。

接着写清单会做的事。先写 `add`：

```rust,ignore
// 清单会做的四件事
impl TodoList {
    fn add(&mut self, title: &str) -> u32 {
        // 新任务的编号 = 现在最大的编号 + 1；清单是空的，就从 1 开始
        let id = self.tasks.iter().map(|task| task.id).max().unwrap_or(0) + 1;
        self.tasks.push(Task { id, title: title.to_string(), done: false });
        id
    }
```

上面这段 Rust 代码做的事，逐行看。

- 第 2 行的 `impl TodoList {` 开一个块。写在它里面的函数是清单的方法，只有清单能调用。第 3 行的 `&mut self` 说的是“要改这张清单”。`title: &str` 是借来用的一段文字。`-> u32` 是交回新任务的编号。
- 第 5 行算新编号，从里往外读三层。`self.tasks.iter().map(|task| task.id)` 是一条传送带（第 12 章讲过）。它每次交出一个编号。`.max()` 交回最大的那一个。`.unwrap_or(0)` 是说“一个都没有，就用 0”。最后加 1。
- 第 6 行，`Task { id, title: title.to_string(), done: false }` 造一件新任务。`title` 是借来的文字，清单要自己留一份，所以用 `to_string()` 复制一份。`push` 把它放到列表末尾。
- 第 7 行把新编号交回去。算的是现在还留在清单里的编号。最大的那一件删掉以后，它的编号会被新任务再用一次。文件末尾的测试查的就是这件事。

`.max()` 是新面孔。它交回的是 `Option`：有最大的就是 `Some(…)`，一个都没有就是 `None`。想亲眼看一遍，到 `lab` 窗口。把 `lab` 的 `src/main.rs` 里原来的几行删掉，换成下面这一块。运行 `cargo run`：

```rust
// Rust —— max：交回最大的那一个；一个都没有就是 None
fn main() {
    let ids = [3, 9, 2];
    println!("{:?}", ids.iter().max());                     // Some(9)
    let empty: [u32; 0] = [];
    println!("{:?}", empty.iter().max());                   // None
    println!("{}", ids.iter().copied().max().unwrap_or(0) + 1);   // 10 —— 最大的编号加 1
}
```

上面这段 Rust 代码做的事：第 4 行打印 `Some(9)`，最大的编号是 9。第 5 行的 `empty` 是一个空数组。`[u32; 0]` 说的是“装 `u32`、长度是 0”（第 5 章讲过）。空数组没有“最大的”，第 6 行打印 `None`。第 7 行用的是 `ids`，最大是 9，加 1 得 `10`。`unwrap_or(0)` 这回没派上用场。换成 `empty` 才会用到那个 0，打印 `1`。`copied()` 第 12 章讲过：`iter()` 交出的是引用，它把数字本身交出来。看完回到 `todo` 窗口，接着往下写。

```rust,ignore
    fn done(&mut self, id: u32) -> Option<&Task> {
        let task = self.tasks.iter_mut().find(|task| task.id == id)?;
        task.done = true;
        Some(task)
    }
    fn remove(&mut self, id: u32) -> Option<Task> {
        let index = self.tasks.iter().position(|task| task.id == id)?;
        Some(self.tasks.remove(index))
    }
```

上面这段 Rust 代码做的事：这块要接着上一块往下敲，中间不空行。先写 `done`，再写 `remove`。

- `done` 把编号是 `id` 的那件任务标成已完成。`iter_mut()` 是“借出来供修改”的传送带（第 12 章讲过）。`find` 交回 `Option`：找到了是 `Some(那一件)`，找不到是 `None`。后面的 `?` 只对 `Some` 放行。碰到 `None`，它让方法立刻交回 `None`（第 6.1 章讲过）。
- `done` 交回的是 `Option<&Task>`：把这件任务借出去给调用的人看。调用的人只能看，不能再改。
- `remove` 先用 `position` 找出这件任务排在第几个，从 0 数起。`Vec` 的 `remove` 删的是“第几个”，所以要先找下标。找到下标也是 `Option`，找不到同样用 `?` 交回 `None`。
- `remove` 交回的是 `Option<Task>`，不是 `&Task`。那件任务已经从清单里拿了出来。它连所有权一起交给了调用的人。

最后一件是 `list`。接着往下敲。最后一行的 `}` 把 `impl` 的块合上：

```rust,ignore
    fn list(&self) -> &[Task] {
        &self.tasks
    }
}
```

上面这段 Rust 代码做的事：`list` 是 `&self`，只读不改。它交回 `&[Task]`：把列表借出去看，不是副本。切片第 7 章讲过。

零件写完了，该写错误类型。thiserror 要用它的 `Error`，先请进来。紧跟在 `use serde` 那一行的后面，加这一行：

```rust,ignore
use thiserror::Error;
```

上面这行代码做的事：请进 thiserror 的派生宏 `Error`。它和标准库里的 `Error` 是两种东西，第 9.1 章说过。接着把错误类型抄在 `impl` 的后面，中间空一行：

```rust,ignore
// 自己的错误类型：三种可能出的错，每种一句消息
#[derive(Debug, Error)]
enum TodoError {
    #[error("no task with id {id}")]
    NotFound { id: u32 },
    #[error("could not read or write the task file")]
    Io(#[from] std::io::Error),
    #[error("the task file is not valid JSON")]
    Json(#[from] serde_json::Error),
}
type Result<T> = std::result::Result<T, TodoError>;
```

上面这段 Rust 代码做的事，逐行看。这是第 9.1 章的办法。

- `TodoError` 是一个枚举。三种可能出的错，各是一个变体。`NotFound { id: u32 }` 是“找不到这个编号的任务”。`Io` 装一个读写文件的错误。`Json` 装一个 JSON 格式的错误。
- 每个变体上面的 `#[error("…")]` 给它配一句消息。`{id}` 会被字段 `id` 的值填上。打印 `TodoError::NotFound { id: 9 }`，得到的就是 `no task with id 9`。
- 两个 `#[from]` 告诉 `?`：“拿到这种错误时，把它装进这个变体”。所以 `?` 碰到 `io::Error`，会把它装进 `Io`；碰到 `serde_json::Error`，会把它装进 `Json`。
- 最后一行是类型别名。`Result<T>` 从此就是 `Result<T, TodoError>` 的简称。错误类型固定了，以后只写 `Result<TodoList>`、`Result<()>`。

接着写 `load`，它是取本子。读写文件要用到三样东西，也先请进来。紧跟在 `use thiserror::Error;` 那一行的后面，加这一行：

```rust,ignore
use std::{fs, io::ErrorKind, path::Path};
```

上面这行代码做的事：从标准库 `std` 里请进三样。花括号里一次写几样，中间用逗号隔开。`fs` 是读写文件的那一部分。`Path` 是路径的类型。`ErrorKind` 是“出错的种类”。三样 `load` 都要用。然后写 `load`，接在 `type Result` 那一行的后面，中间空一行：

```rust,ignore
// 读文件：文件还不存在，就从一张空清单开始
fn load(path: &Path) -> Result<TodoList> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        // 还没有这个文件（第一次运行）：从一张空清单开始，不算出错
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(TodoList::default()),
        Err(error) => return Err(error.into()),        // 别的读写错误：io::Error → TodoError::Io
    };
    Ok(serde_json::from_str(&text)?)
}
```

上面这段 Rust 代码做的事，逐行看。

- `path: &Path` 是文件的路径。交回 `Result<TodoList>`：读成了给清单，读不成就给一个 `TodoError`。
- 第 3 行，`fs::read_to_string(path)` 读文件（第 9.1 章讲过）。它交回 `Result`：读到了是 `Ok(文字)`，读不到是 `Err(错误)`。第 4 行，读到了就把文字交给 `text`。
- 第 6 行的 `if` 是条件：这一分支只接住“文件不存在”这种 `Err`。这就是第 6 章的守卫。`error.kind()` 说出错的原因。`ErrorKind::NotFound` 的意思是“没有这个文件”。第一次运行时还没有 `tasks.json`，这不算出错。所以交回一张空清单。
- 第 7 行接住其余的 `Err`。`error.into()` 把 `io::Error` 换成 `TodoError`，走的正是 `#[from]` 准备好的那条路（第 11 章讲过）。然后交回去。
- 第 9 行，`serde_json::from_str(&text)?` 把文字变回清单。变不成时，`?` 把 `serde_json::Error` 装进 `Json` 变体交回去。

再写 `save`，它是把本子放回去。接在 `load` 的后面，中间空一行：

```rust,ignore
// 写文件
fn save(list: &TodoList, path: &Path) -> Result<()> {
    let text = serde_json::to_string_pretty(list)?;
    Ok(fs::write(path, text)?)                         // 写进文件；失败时是 Err(TodoError::Io(…))
}
```

上面这段 Rust 代码做的事：`to_string_pretty` 把清单变成 JSON 文字，每层缩进两个空格。第 15.1 章讲过。`fs::write(path, text)` 是新面孔。它把文字写进文件，文件不存在就新建一个。两个 `?` 各管一种错误。一行都不用多写，失败时就交回 `Io` 或 `Json`。

零件齐了。先写一个临时的 `main` 试一试它们。接在 `save` 的后面。两块连着敲：

```rust,ignore
// 临时的 main：先试一试这些零件
fn main() -> Result<()> {
    let path = std::env::temp_dir().join("todo-demo-tasks.json");   // 临时目录里的一个文件
    let _ = fs::remove_file(&path);                    // 上次运行留下的文件先删掉
    println!("{:?}", fs::read_to_string(&path).unwrap_err().kind());   // NotFound —— 文件还不存在
    let mut list = load(&path)?;                       // load 不把这当出错：得到一张空清单
    list.add("买菜");
    list.add("写作业");
    println!("{}", list.done(2).unwrap().done);        // true
    println!("{}", list.done(9).is_none());            // true —— 没有编号是 9 的任务
    save(&list, &path)?;
    println!("{}", load(&path)?.list().len());         // 2 —— 写进去的又读回来了
```

上面这段 Rust 代码做的事，逐行看。

- 第 3 行造出一个路径。`std::env::temp_dir()` 交回系统的临时目录。`::` 读作“里面的”（第 2 章讲过）。`.join("文件名")` 在后面接上一个文件名，得到一个路径。临时 `main` 和后面的测试里，读写文件都用这样的路径。它不会在你的项目文件夹里留下东西。
- 第 4 行先删掉上次留下的文件。`fs::remove_file` 是删文件。开头的 `let _ =` 表示“删没删成都不管”（第 13 章讲过）。
- 第 5 行是亲眼看一看 `ErrorKind`。文件刚删掉，去读它一定失败。`unwrap_err()` 是 `unwrap()` 的反面：取出 `Err` 里的错误。再问它的原因，打印 `NotFound`。
- 第 6 行换成 `load` 去读同一个文件。它不把这当出错，交回一张空清单。
- 第 7、8 行加两件任务。第 9 行把 2 号那件标成已完成，打印它的 `done`，是 `true`。第 10 行找一个不存在的编号 9。`is_none()` 问的是“是不是 `None`”，打印 `true`。
- 第 11 行存进文件。第 12 行再读回来，数一数有几件，是 2。

```rust,ignore
    println!("{}", list.remove(1).unwrap().title);     // 买菜
    println!("{}", TodoError::NotFound { id: 9 });     // no task with id 9 —— 每个变体一句消息
    fs::write(&path, "not json")?;                     // 故意把文件弄坏
    println!("{}", load(&path).unwrap_err());          // the task file is not valid JSON
    fs::remove_file(&path)?;                           // 用完把临时文件删掉
    Ok(())
}
```

上面这段 Rust 代码做的事：第 1 行删掉 1 号那件，打印它的内容。第 2 行直接打印一个错误值，得到 `#[error]` 里那句消息。第 3 行故意把文件弄坏。第 4 行让 `load` 去读它。JSON 变不回清单，`load` 交回 `Err`。`unwrap_err()` 取出错误，打印它的消息。第 5 行用完把临时文件删掉。倒数第二行的 `Ok(())` 是“成功了，没有值要交”（第 9 章讲过）。

运行 `cargo run`。cargo 自己打印的 `Compiling`、`Finished`、`Running` 几行没有抄在这里。程序打印的是：

```text
NotFound
true
true
2
买菜
no task with id 9
the task file is not valid JSON
```

屏幕上还会多出两段黄色警告，各自以 `warning: unused dependency` 开头。说的是 `anyhow` 和 `clap` 还没用上。这是 cargo 在提醒：装了却没用的包。第 3 步用上 clap，第 4 步用上 anyhow 以后，警告就没了。现在不用管。

### 第 3 步：命令行参数

第 2 章把 clap 比作站在门口收表格的接待员。客人照着印好的表格填，填错了当场指出来。这一章的表格多了一栏：第一栏写着“办哪件事”。它就是子命令。

先用最小的一个程序认一认。到 `lab` 窗口，把 `lab` 的 `src/main.rs` 整个换成下面这一块。运行 `cargo run`：

```rust
// Rust —— 最小的一个 clap 程序：一个枚举，每个变体就是一个子命令
use clap::Parser;
#[derive(Parser, Debug)]
enum Command {
    Add { title: String },          // todo add 买菜
    List,                           // todo list
    Done { id: u32 },               // todo done 2
    Remove { id: u32 },             // todo remove 1
}
fn main() {
    println!("{:?}", Command::try_parse_from(["todo", "add", "买菜"]).unwrap());
}
```

上面这段 Rust 代码做的事，逐行看。

- 第 2 行请进 clap 的 `Parser`。它是一个派生宏（第 2 章讲过）。
- 第 3 到 9 行，`Command` 是一个枚举。`#[derive(Parser)]` 让 clap 替它生成读命令行的代码。每个变体成一个子命令。`Add { title: String }` 对应 `todo add 买菜`：变体名变成小写的 `add`，字段 `title` 接住后面的那一个词。`List` 没有字段，后面不用再写什么。
- 第 11 行，`Command::try_parse_from(…)` 从一串现成的词里读命令行参数。方括号里就是那一串词，第一个词 `"todo"` 是程序名。它交回 `Result`：读成了是 `Ok(Command)`，读不成是 `Err`。这里一定读得成，所以 `unwrap()` 不会崩溃。

运行后打印：

```text
Add { title: "买菜" }
```

clap 认出了子命令 `add`，把“买菜”装进了 `title`。再把第 11 行换成下面这一行，运行 `cargo run`：

```rust,ignore
    println!("{}", Command::try_parse_from(["todo", "done", "x"]).unwrap_err());
```

上面这段 Rust 代码做的事：这串词是 `todo done x`。`x` 变不成 `u32`。clap 读不成，交回 `Err`。`unwrap_err()` 取出里面的错误，打印它。屏幕上是：

```text
error: invalid value 'x' for '<ID>': invalid digit found in string

For more information, try '--help'.
```

第一行是结论：`'x'` 不是 `<ID>` 这个位置该有的值，它不是数字。`invalid value` 是“无效的值”，`invalid digit` 是“无效的数字”。最后一句是“更多信息请看 `--help`”。回头对照 JavaScript 版本的第二个问题：那边 `Number("x")` 悄悄给出 `NaN`。这边在读命令行这一步就拦下了，因为字段 `id` 的类型写的是 `u32`。

两个方法的分工是这样的：

- `try_parse_from` 不去读真正的命令行，而是读你交给它的一串词。不管谁来运行、运行多少次，结果都一样。所以后面的测试也用它。
- 真正读命令行的是 `parse()`。它和第 2 章的 `Args::parse()` 一样。lab 里它写在 `Command` 上。完整程序里它写在 `Cli` 上。读不成时它不交回 `Err`，而是自己打印报错、结束程序。

lab 这里先告一段落，讲常见错误时还会再用它。回到 `todo` 窗口。完整程序里的写法要多装一层。一个结构体描述整个程序，一个枚举描述它的子命令。第 15 章的案例 2 就是这个写法。多装一层，是为了能给程序写一句说明，以后还能加对所有子命令都有效的选项。

先加一行 `use`。紧跟在 `use std` 那一行的后面：

```rust
use clap::{Parser, Subcommand};
```

上面这行代码做的事：请进 clap 的两个派生宏。`Parser` 给描述整个程序的结构体用。`Subcommand` 给描述子命令的枚举用。

再把下面这块抄在 `impl TodoList { … }` 整块的后面，中间空一行：

```rust,ignore
// 命令行：一个结构体描述整个程序
#[derive(Parser, Debug)]
#[command(about = "一个小小的待办事项工具")]     // about：帮助的第一行
struct Cli {
    #[command(subcommand)]
    command: Command,
}
```

上面这段 Rust 代码做的事，逐行看。

- 第 2 行，`#[derive(Parser, Debug)]` 让 clap 替 `Cli` 生成读命令行的代码。`Cli` 是描述整个程序的结构体。
- 第 3 行，`#[command(about = "…")]` 给程序配一句说明。`about` 是“关于”。它会成为帮助文字的第一行。
- 第 4 到 7 行，`Cli` 只有一个字段 `command`。第 5 行的 `#[command(subcommand)]` 说明“这里装的是一个子命令”。

紧接着写那个枚举。它和 commander 里的 `Command` 同名，但不是一回事：

```rust,ignore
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
```

上面这段 Rust 代码做的事：这回 `#[derive(Subcommand)]` 写在枚举上，`Parser` 写在结构体上。分工是：结构体管整个程序，枚举管子命令。每个变体上面的 `///` 注释有专门的用处。clap 拿它当这个子命令的帮助文字（第 2 章讲过）。`//` 开头的普通注释没有这个用处。

这一步先不运行。临时 `main` 还在，程序还接不上命令行。下一步把它们接起来。

### 第 4 步：把它们接起来

交回来的 `Command` 是一个枚举。要用 `match` 挑出是哪个变体，才能知道该办哪件事。做这件事的函数叫 `run`。它收下两样东西：读好的命令，和数据文件的路径。下面三块连着敲，放在 `save` 的后面、临时 `main` 的前面：

```rust,ignore
// 干活的人：按子命令分工
fn run(cli: Cli, path: &Path) -> Result<()> {
    let mut list = load(path)?;
    match cli.command {
        Command::Add { title } => {
            let id = list.add(&title);
            println!("Added {id}: {title}");
        }
```

上面这段 Rust 代码做的事，逐行看。

- 第 2 行是签名。`cli: Cli` 是读好的命令。`path: &Path` 是数据文件的路径。交回 `Result<()>`：办成了没有值要交，办不成交回一个 `TodoError`。
- 第 3 行先取本子。每条命令都先读 `tasks.json`。第 4 行，`match cli.command` 看是哪个子命令。每个分支对应一个。
- 第 5 到 8 行是 `add` 分支。花括号里的 `title` 是直接当变量用的：它就是变体里装的那个字段。`&title` 把它借给 `add` 方法。新任务加进清单，打印一句结果。`{id}` 和 `{title}` 会被变量的值填上（第 3 章讲过）。

```rust,ignore
        Command::List => {
            for task in list.list() {
                let mark = if task.done { "x" } else { " " };
                println!("{}. [{mark}] {}", task.id, task.title);
            }
            return Ok(());                          // 只是看一看：清单没有变，不用保存
        }
        Command::Done { id } => {
            let task = list.done(id).ok_or(TodoError::NotFound { id })?;
            println!("Done {}: {}", task.id, task.title);
        }
```

上面这段 Rust 代码做的事，逐行看。

- 第 1 到 7 行是 `list` 分支。对清单里的每一件任务各打印一行。`mark` 是方括号里的记号：做完了是 `x`，没做完是空格。`if` 写在等号右边，第 4 章讲过。
- 第 6 行，`return Ok(())` 让函数就此结束。只是看一看，清单没有变，不用保存。另外三个分支都往下走，最后走到 `save`。
- 第 8 到 11 行是 `done` 分支。`list.done(id)` 找不到任务时交回的是 `None`。可 `run` 该交回的是 `Err`。中间要用 `ok_or` 搭一座桥（第 9 章讲过）。它把 `None` 换成 `Err(你给的那个错误)`，`Some(任务)` 原样变成 `Ok(任务)`。后面的 `?` 这才能接着用。`TodoError::NotFound { id }` 是现造的一个错误值。

```rust,ignore
        Command::Remove { id } => {
            let task = list.remove(id).ok_or(TodoError::NotFound { id })?;
            println!("Removed {}: {}", task.id, task.title);
        }
    }
    save(&list, path)                               // 改动过清单的三个分支都走到这里
}
```

上面这段 Rust 代码做的事：`remove` 分支和 `done` 分支是一个套路。第 5 行的 `}` 合上 `match`。第 6 行把清单写回文件。它是函数的最后一行，不加分号：要把算出的值交给外面（第 4 章讲过）。`list` 分支已经在前面 `return` 了，走不到这里。

最后把临时的 `main` 整个换成下面这样：

```rust,ignore
// 读命令行，再把数据文件的位置交给 run
fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    run(cli, Path::new("tasks.json"))?;
    Ok(())
}
```

上面这段 Rust 代码做的事，逐行看。

- 返回类型是 `anyhow::Result<()>`，不是我们的别名。`main` 是程序自己，用 anyhow 装错误（第 9.1 章讲过）。
- 第 3 行，`Cli::parse()` 读真正的命令行，把 `Cli` 填好。命令写错了，clap 自己打印报错、结束程序。下面两行都不会执行。
- 第 4 行，`Path::new("tasks.json")` 把一段文字当成路径。`tasks.json` 是一个相对路径：程序在哪个文件夹里运行，用的就是那个文件夹里的 `tasks.json`。所以要先进入 `todo` 文件夹再运行。`run` 交回 `Err` 时，`?` 让 `main` 也交回 `Err`。

运行之前看一眼：`todo` 文件夹里现在应该还没有 `tasks.json`。前面用的都是临时目录里的文件。要是已经有了一个，先删掉它。下面代码块里的命令，就是要打的全文。再往后的正文里，为了省地方会写成 `todo list`。你实际要打的是 `cargo run -- list` 这样的全文。依次打：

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

运行结果和 JavaScript 版本一模一样。cargo 自己打印的几行没有抄在这里。逐条看：

- 第一次运行时还没有 `tasks.json`。`load` 把这当成一张空清单，所以第一件任务的编号是 1。`add` 改动了清单，会把清单写回去。所以第二次运行记得第一次的事。
- 改动了清单的命令是 `add`、`done`、`remove`。`list` 只读不写。`todo done 2` 之后再运行一次 `todo list`，2 号那件后面的 `[ ]` 就变成 `[x]` 了。
- 删掉 1 号以后再运行一次 `todo list`，只剩一行，还是 `2. [x] 写作业`。编号跟着任务走，不会重新数。
- 最后一条是找不到任务。对照 JavaScript 版本的第一个问题。这边没有刷出一大段位置，只有一句 `Error:` 和那句消息。

最后一条命令跑完，cargo 还会在后面补一行：

```text
error: process didn't exit successfully: `target\debug\todo.exe done 9` (exit code: 1)
```

那是 cargo 在转述“程序以退出码 1 结束”，不是又出了一个错。程序自己的错误，退出码是 1。

再试两条。第一条什么都不带，就是 `cargo run`。这时 clap 会打印帮助，程序以退出码 2 结束。帮助文字在屏幕上是这样：

```text
一个小小的待办事项工具

Usage: todo.exe <COMMAND>

Commands:
  add     添加一个任务
  list    列出所有任务
  done    把一个任务标记为已完成
  remove  删除一个任务
  help    Print this message or the help of the given subcommand(s)

Options:
  -h, --help  Print help
```

第一行是 `about` 里写的那句说明。`Commands:` 下面每个子命令后面那句，是它的 `///` 注释。这些帮助文字你一句都没有单独写过。Usage 那一行写的是程序文件的名字。在 Windows 上是 `todo.exe`，在 macOS 和 Linux 上是 `todo`。cargo 在后面补的那一行，末尾是 `(exit code: 2)`。

```bash
$ cargo run -- done x
error: invalid value 'x' for '<ID>': invalid digit found in string

For more information, try '--help'.
```

这是 clap 发现命令写错了。它自己打印报错，以退出码 2 结束。`main` 的第 4 行根本没有执行。

最后加上测试。放在文件末尾。三块连着敲：

```rust,ignore
// 文件末尾：测试模块。只有 cargo test 才会编译它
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
```

上面这段 Rust 代码做的事，逐行看。`#[cfg(test)]` 和 `use super::*` 第 14.1 章讲过。这个模块只在运行 `cargo test` 时才编译。里面能用上面写过的所有东西。第一个测试只碰数据模型，不碰文件。编号从 1 开始。`done` 找不到任务时交回 `None`。

```rust,ignore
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
```

上面这段 Rust 代码做的事：第 1 到 3 行是第一个测试的结尾。最大的编号 2 删掉以后，新任务又用上了 2。第 5 行起是第二个测试，它调用 `run`。命令是用 `Cli::try_parse_from` 造出来的，不去读真正的命令行。数据文件的路径由测试指定，是临时目录里的一个文件。所以测试不会动到你的任务。测试函数也可以交回 `Result<()>`（第 14.1 章讲过）。中间哪一步出了错，`?` 就让这个测试失败，并把这个错误打印出来。

```rust,ignore
        let cli = Cli::try_parse_from(["todo", "done", "9"]).unwrap();
        assert_eq!(run(cli, &path).unwrap_err().to_string(), "no task with id 9");
        fs::remove_file(path)?;
        Ok(())
    }
}
```

上面这段 Rust 代码做的事：第二次调用 `run`，要找编号 9，一定找不到。`unwrap_err()` 取出错误，`to_string()` 把它变成那句消息。断言它和 `no task with id 9` 相等。最后删掉临时文件。运行 `cargo test`，报告是：

```text
running 2 tests
test tests::add_done_and_remove_work_by_id ... ok
test tests::run_keeps_the_tasks_in_the_file ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

每个测试后面跟着 `ok`。最后一行的 `2 passed` 表示两个测试全部通过。末尾的秒数你的可能不同。

做完以后，`src/main.rs` 从头到尾是这样排的。对一对，看有没有放错地方的：

```text
use 四行
struct Task { … }
struct TodoList { … }
impl TodoList { add、done、remove、list }
struct Cli { … }
enum Command { … }
enum TodoError { … }
type Result<T> = …
fn load(…) { … }
fn save(…) { … }
fn run(…) { … }
fn main() { … }
#[cfg(test)] mod tests { … }
```

***

## 这一章常见的两个错误

看报错的办法第 2 章说过，只看三处：`error:` 那一行是结论；`-->` 那一行是地点；代码下面的箭头指出是哪个位置。下面两个错误，第一个编译器会告诉你，第二个编译器不管，要靠自己看出来。

### 错误一：在交回 `Result` 的函数里，对 `Option` 用了 `?`

`done` 找不到任务时交回的是 `None`。很容易顺手写成 `let task = list.done(id)?;`，把 `ok_or` 那一层漏掉。下面是缩短了的写法，只留了出问题的那一处。这是写错的代码，看它错在哪就行。想亲眼看报错，就把它换进 `lab` 的 `src/main.rs`，运行一次 `cargo run`。屏幕上另有几段黄色警告，说 `lab` 装的包没用上，不用管。看完这段代码也不用留着，下一个实验会把它换掉。

```rust,ignore
// Rust —— ❌ 交回 Result 的函数里，对 Option 用了 ?，编译不过
enum TodoError {
    NotFound { id: u32 },
}
type Result<T> = std::result::Result<T, TodoError>;
fn done(id: u32) -> Option<u32> { Some(id) }
fn run() -> Result<()> {
    let task = done(2)?;      // ❌ done 交回的是 Option，不是 Result
    println!("{task}");
    Ok(())
}
fn main() {}
```

上面这段 Rust 代码做的事：`done` 交回 `Option`。`run` 交回的是我们的 `Result` 别名。`run` 里却对 `Option` 用了 `?`。第 6 行为了省地方，函数体写在一行里。编译器报的错，只留重要的几行：

```text
error[E0277]: the `?` operator can only be used on `Result`s, not `Option`s, in a function that returns `Result`
 --> src/main.rs:8:23
  |
7 | fn run() -> Result<()> {
  | ---------------------- this function returns a `Result`
8 |     let task = done(2)?;      // ❌ done 交回的是 Option，不是 Result
  |                       ^ use `.ok_or(...)?` to provide an error compatible with `std::result::Result<(), TodoError>`
```

按三处来看。下面的行号，是把代码块第一行注释算进去的。

- **结论**（第一行）：`?` 只能用在 `Result` 上，不能用在 `Option` 上。因为外面的函数交回的是 `Result`。`operator` 是“运算符”。编号 `E0277` 第 9 章见过。
- **地点**（第二行）：`src/main.rs:8:23`，代码第 8 行、第 23 个字符。数的时候，空格也算。正是那个 `?`。
- **箭头**：有两种记号。第 7 行下面的一排 `-` 指着 `run` 的签名。旁边那句是说“这个函数交回一个 `Result`”。第 8 行下面的 `^` 指着 `?`。旁边那句 `use .ok_or(...)?` 已经写出了改法。最后那串 `std::result::Result<(), TodoError>` 是 `run` 该交回的那种 `Result` 的全名。

为什么错：`?` 的规矩是“装什么盒子就拆什么盒子”。在交回 `Result` 的函数里，它只能用在 `Result` 上。在交回 `Option` 的函数里，它只能用在 `Option` 上。`done` 和 `remove` 两个方法里用的 `?` 是后一种（第 6.1 章讲过）。到了 `run`，盒子换了，`?` 不能直接用。

怎么改：先把 `None` 换成一个错误，`ok_or` 就是做这件事的：

```rust,ignore
    let task = done(2).ok_or(TodoError::NotFound { id: 2 })?;
```

上面这行代码做的事：`ok_or(…)` 把 `Option` 变成 `Result`。`Some(2)` 变成 `Ok(2)`，`None` 变成 `Err(TodoError::NotFound { id: 2 })`。盒子对了，后面的 `?` 就能用了。这正是第 4 步 `run` 里两个分支的写法。

### 错误二：读不到文件，就当成空的

“读不到就从空的开始”，很容易记成“读不到就别管”。先到 `lab` 窗口看清一个方法的脾气。把 `lab` 的 `src/main.rs` 整个换成下面这一块。运行 `cargo run`：

```rust
// Rust —— unwrap_or_default：读不到文件，也当成空的
use std::fs;

fn main() {
    let text = fs::read_to_string("no-such-file.json").unwrap_or_default();
    println!("{text:?}");                       // "" —— 文件不存在，却得到一个空字符串
    let list: Vec<String> = serde_json::from_str("not json").unwrap_or_default();
    println!("{list:?}");                       // [] —— 解析不了，却得到一个空列表
}
```

上面这段 Rust 代码做的事：`unwrap_or_default()` 第 6 章讲过。它的意思是“失败了就改用这种类型自己的默认值”。第 5 行去读一个不存在的文件。失败了吧？可它交回了一个空字符串 `""`，一声不吭。第 7 行去解析一段不是 JSON 的文字。它交回了一个空列表 `[]`。两次失败，两次都被吞掉了。

要是 `load` 也这么写，会怎样？回到 `todo` 窗口。先把 `src/main.rs` 另存一份：点“文件”→“另存为”，存成 `main-backup.rs`，放在 `src` 文件夹外面。再把 `load` 整个换成下面三行。`run` 里的 `let mut list = load(path)?;` 也要改：`load` 不再交回 `Result` 了，把末尾的 `?` 删掉。

```rust,ignore
fn load(path: &Path) -> TodoList {
    let text = fs::read_to_string(path).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or_default()
}
```

上面这段 Rust 代码做的事：读不到文件，就当空字符串。解析不了，就当空清单。代码能编译、能运行，还更短。运行 `cargo run`，会多出一条黄色警告，说 `ErrorKind` 没用上。不用管。

现在把 `tasks.json` 改坏。用记事本打开它，删得只剩 `{"tasks": [`，保存。再运行：

```bash
$ cargo run -- list
$ cargo run -- add 跑步
Added 1: 跑步
```

`list` 什么都不打印，好像根本没有任务。`add` 说新编号是 1。再打开 `tasks.json` 看：原来记着的事全没了，文件被重写成只有“跑步”一件。程序一个字也没提。

看完一定改回去：把备份贴回 `src/main.rs`。或者把 `load` 换回第 2 步那一段，再把 `run` 里的 `?` 补上。现在的 `load` 只把“没有这个文件”当成空清单，别的原因都交回 `Err`。刚才那次 `add 跑步` 已经把 `tasks.json` 重写成好的了。再把 `tasks.json` 改坏一次，同样只留 `{"tasks": [`，保存。然后运行：

```bash
$ cargo run -- list
Error: the task file is not valid JSON

Caused by:
    EOF while parsing a list at line 1 column 11
```

坏文件还是那样的坏文件，这回它明明白白地说了，而且文件原样不动。`Error:` 后面是 `TodoError::Json` 配的那句消息。`Caused by:` 是“起因”，下一节再说。看完把坏的 `tasks.json` 删掉。

记一句话：第一次运行，“没有这个文件”是正常的。文件坏了、读不了，是不正常的。两种都要想到，但只把前一种当成空清单。

## 深入一点：出错时打印什么（选读）

读不懂可以先跳过。这一节只讲一件事：程序出错时，屏幕上那几行是谁写的。

换一个比方。

> **💡 生活比喻**
> 快递出了问题，你去窗口问“我的包裹怎么了”。只听到一句“送不到”，你没法办。窗口要说清楚才行：“送不到，因为车在半路抛锚了，因为大雨封了路。”一层一层的原因都告诉你，你才知道该等、该改地址，还是该换一家。
>
> 对应到程序里：窗口说的第一句，是我们自己配的消息。它就是 `TodoError` 的 `#[error]` 里那句。后面每一层是它的来源（source），也就是 `#[from]` 装进变体里的那个错误（第 9.1 章讲过）。

`main` 交回 `anyhow::Result<()>`。出错时 anyhow 替我们做三件事：打印 `Error:` 和错误的消息；再打印全部来源；最后以退出码 1 结束。上一节那段 `Caused by:` 就是第二件事。`EOF while parsing a list at line 1 column 11` 是最初那个 `serde_json::Error` 说的话：读到一个列表的一半，文字就没了。

`run` 交回的明明是 `TodoError`。是 `main` 里的 `?` 把它变成了 `anyhow::Error`。几乎任何错误类型都能这样变过去，只要它实现了 `Error` 这张能力清单（第 9 章讲过）。原因链由 anyhow 替你保管。

想自己决定打印什么，就别让 `main` 交回 `Result`。用 `if let Err(error) = run(…)` 接住它，用 `eprintln!` 打印，再调用 `std::process::exit(1)` 结束程序：

```rust,ignore
fn main() {
    let cli = Cli::parse();
    if let Err(error) = run(cli, Path::new("tasks.json")) {
        eprintln!("todo: {error}");            // eprintln! 写到标准错误，给人的提示不混进结果里
        std::process::exit(1);                 // 以退出码 1 结束程序
    }
}
```

上面这段 Rust 代码做的事：`if let Err(error) = …` 只在出错时走进花括号。`eprintln!` 第 3 章讲过，它把字打到另一条通道，不混进结果里。`std::process::exit(1)` 的意思是“现在就结束，退出码是 1”。换成这样以后，`todo done 9` 打印的是 `todo: no task with id 9`。只打印第一句，不再打印来源。这时 anyhow 没用上，cargo 会多出一段黄色警告，不用管。想试就试，试完换回去。

要是图省事，把 `main` 的返回类型写成我们自己的 `Result<()>`，出错时打印的是 `Debug` 模样。就是 `{:?}` 打印出来的那种样子（第 3 章讲过）：

```text
Error: NotFound { id: 9 }
```

上面这段输出是 `todo done 9` 打印的。这不是 `#[error]` 里那句消息，原因也不打印。所以 `main` 用 `anyhow::Result<()>`，不用别名。

所以这个程序有三种退出码：

- **0**：一切正常。
- **1**：程序自己的错误。`todo done 9`，或者文件坏了。
- **2**：clap 发现命令写错了，比如 `todo done x`。这时它自己打印报错，`main` 的第 4 行根本不会执行。

***

## 练习

照着书把工具做出来，是第一遍。真正学会它要靠第二遍：自己加一块，再看结果是不是跟你预料的一样。下面三道题，由易到难。每道题只给骨架和提示，答案折叠在后面。先自己填，填不出来再看。

动手之前记住四件事：

- **先回到项目。** `cargo` 命令都在 `todo` 文件夹里打。提示符要是停在 `lab` 里，输入 `cd ..`，再 `cd todo`。编辑器里开的也该是 `todo` 的 `src/main.rs`。
- **空位怎么填。** 骨架里的 `/*  */` 是留给你的空位。把 `/*`、`*/` 连同中间的空格整个删掉，把代码写在原来的地方。中文注释可以不打。
- **先改完再运行。** 一道题往往要改好几处。全改完再运行 `cargo run` 或 `cargo test`。改到一半就运行，会看到一堆报错。
- **每道题做完，回到原样。** 三道题互相独立。做完一道，先把代码改回原来的样子，再做下一道。不然下一道题的提示会对不上。

<details>
<summary><strong>🏋️ 练习一：只列出没做完的任务</strong>（点击展开）</summary>

**要做成什么样**：给 `TodoList` 加一个方法 `pending`（“还没办的”）。它交回所有还没做完的任务。再用一个测试检查它。

**第 1 步**：在 `src/main.rs` 里找到 `impl TodoList`。把下面的骨架抄在 `list` 方法的后面、`impl` 的右花括号前面。两处 `/*  */` 是空位：

```rust,ignore
    // (1) 只读，所以是 &self；交回一个列表，元素是借来的任务 &Task
    fn pending(&self) -> /*  */ {
        // (2) 用 iter() 和 filter 挑出 done 是 false 的，再 collect()
        /*  */
    }
```

**第 2 步**：在文件末尾的 `mod tests` 里再加一个测试。抄在第一个测试的后面：

```rust,ignore
    #[test]
    fn pending_leaves_out_done_tasks() {
        let mut list = TodoList::default();
        list.add("买菜");
        list.add("写作业");
        list.done(1);
        let pending = list.pending();
        assert_eq!(pending.len(), 1);              // 没做完的只有一件
        // (3) 它的编号应该是 2
        assert_eq!(/*  */, 2);
    }
```

**第 3 步**：提示，分三处：

- **(1)** 写 `Vec<&Task>`。和第 12 章的 `collect()` 一样，要告诉它收成什么类型。`&Task` 是借来的任务，不是副本。
- **(2)** 自己写。想想第 12 章 `filter` 括号里那条闭包是怎么写的。这里要的是“`done` 不是 `true`”。`!` 是“不是”，第 4 章讲过。这一行是函数的最后一行，要把值交给外面，不加分号（第 4 章讲过）。
- **(3)** 自己写。`pending` 是一个列表。想想怎样写“列表里第 1 个元素的 `id`”。位置从 0 数起。

如果你做完练习三没有改回来，`add` 交回的就是 `Result`。测试里那两行 `list.add(…)` 的末尾要加上 `.unwrap()`。

**第 4 步**：运行 `cargo test`。应该多出一行 `test tests::pending_leaves_out_done_tasks ... ok`。最后一行是 `3 passed`。

<details>
<summary>🔑 参考答案</summary>

```rust,ignore
    fn pending(&self) -> Vec<&Task> {                 // 只借来看：元素是 &Task，不是副本
        self.tasks.iter().filter(|task| !task.done).collect()
    }
```

上面这段 Rust 代码做的事：`filter` 把交回 `true` 的那些留下来。`!task.done` 读作“还没做完”。`collect()` 把它们收进一个 `Vec<&Task>`。(3) 那里填 `pending[0].id`。

**关键要点**：`collect()` 要知道收成什么类型，所以返回类型 `Vec<&Task>` 不能省。交回的是引用，一件任务也没有复制。

</details>
</details>

<details>
<summary><strong>🏋️ 练习二：加一个 `undo` 子命令</strong>（点击展开）</summary>

**要做成什么样**：敲 `todo undo 2`，把 2 号任务改回“没完成”。

**第 1 步**：在枚举 `Command` 里，`Remove` 那一行的后面加一个变体。`///` 那一行是帮助文字：

```rust,ignore
    /// 把一个任务改回没完成
    Undo { id: u32 },
```

**第 2 步**：先别改别的，运行 `cargo run -- undo 1`。编译不过。报错的第一行以 `error[E0004]: non-exhaustive patterns` 开头。后面写着 `Command::Undo { .. }` not covered。意思是：`match` 漏了一种情况，没说 `Undo` 该怎么办。`non-exhaustive` 是“没列全”，`not covered` 是“没写到”。编号 `E0004` 第 6 章见过。编译器替你把漏的那一处点了出来。读完再往下做。

**第 3 步**：给 `TodoList` 加一个方法 `undo`。抄在 `done` 方法的后面：

```rust,ignore
    fn undo(&mut self, id: u32) -> Option<&Task> {
        let task = self.tasks.iter_mut().find(|task| task.id == id)?;
        // (1) 和 done 只差这一行
        /*  */
        Some(task)
    }
```

**第 4 步**：在 `run` 的 `match` 里加一个分支。放在 `Remove` 分支的后面、`match` 的右花括号前面：

```rust,ignore
        Command::Undo { id } => {
            // (2) 照着 Done 分支写：找不到就交回 NotFound，末尾加 ?
            let task = /*  */;
            println!("Undone {}: {}", task.id, task.title);
        }
```

**第 5 步**：提示，分两处：

- **(1)** 自己写。对照上面 `done` 方法，看它把 `task.done` 改成了什么。分号要打。
- **(2)** 写 `list.undo(id).ok_or(TodoError::NotFound { id })?`。分号不用打，空位后面已经有了。

**第 6 步**：运行。先删掉 `tasks.json`，从一张空清单开始。在文件资源管理器里右键删它最省事。然后依次打：

```bash
$ cargo run -- add 买菜
Added 1: 买菜
$ cargo run -- done 1
Done 1: 买菜
$ cargo run -- undo 1
Undone 1: 买菜
$ cargo run -- list
1. [ ] 买菜
```

再试 `cargo run -- undo 9`，应该打印 `Error: no task with id 9`。

<details>
<summary>🔑 参考答案</summary>

```rust,ignore
        task.done = false;
```

```rust,ignore
            let task = list.undo(id).ok_or(TodoError::NotFound { id })?;
```

上面两段 Rust 代码做的事：`undo` 和 `done` 只差一处，把 `done` 改成 `false`。`run` 里的分支也是照着 `Done` 分支写的。

**关键要点**：子命令就是枚举的变体。多加一个变体，每一处 `match` 它的代码都会被编译器点出名来，逼你决定新命令该怎么办。

</details>
</details>

<details>
<summary><strong>🏋️ 练习三：空标题要拒绝</strong>（点击展开）</summary>

**要做成什么样**：`todo add "   "`（引号里只有空格）现在会加进去一件没有内容的任务。改一改，让它报错，而且不占编号。

**第 1 步**：给 `TodoError` 加一个变体。抄在 `NotFound` 那一行的后面：

```rust,ignore
    #[error("the title must not be empty")]
    EmptyTitle,
```

**第 2 步**：把 `add` 方法整个换成下面的骨架。返回类型从 `u32` 变成了 `Result<u32>`：

```rust,ignore
    fn add(&mut self, title: &str) -> Result<u32> {
        // (1) 用 trim() 去掉开头和结尾的空白
        let title = title.trim();
        // (2) 剩下的是空的，就交回 Err(TodoError::EmptyTitle)
        /*  */
        let id = self.tasks.iter().map(|task| task.id).max().unwrap_or(0) + 1;
        self.tasks.push(Task { id, title: title.to_string(), done: false });
        Ok(id)
    }
```

**第 3 步**：`run` 里 `Command::Add` 分支的第一行，末尾加上 `?`。因为 `add` 现在交回的是 `Result`：

```rust,ignore
            let id = list.add(&title)?;
```

**第 4 步**：文件末尾第一个测试里，三处 `list.add(…)` 的末尾都加上 `.unwrap()`。不加的话，`cargo test` 编译不过。

**第 5 步**：提示，分两处：

- **(1)** 已经写好了。`trim()` 第 3 章见过，它去掉开头和结尾的空格。
- **(2)** 自己写。想想第 4 章的 `if`。`title.is_empty()` 问的是“它是空的吗”。交回 `Err` 要用 `return`，因为 `add` 后面还有代码，不能就此走到底。分号要打。

**第 6 步**：四处都改完，再运行。先删掉 `tasks.json`，和练习二一样。然后依次打：

```bash
$ cargo run -- add 买菜
Added 1: 买菜
$ cargo run -- add "   "
Error: the title must not be empty
$ cargo run -- add 跑步
Added 2: 跑步
```

空标题被拒了。再看编号：“跑步”是 2，不是 3。空标题没有占到编号。cargo 在第二条命令后面补的那一行，这里没有抄。

<details>
<summary>🔑 参考答案</summary>

```rust,ignore
        if title.is_empty() {
            return Err(TodoError::EmptyTitle);
        }
```

上面这段 Rust 代码做的事：标题去掉两头空白以后是空的，就交回 `Err`。后面的算编号、放进清单都没有执行，所以不占编号。`run` 里的 `?` 接住这个 `Err`，程序打印那句消息，以退出码 1 结束。

**关键要点**：来自外部的输入（这里是命令行上的标题）要检查。检查不过时交回一个 `Err`，调用的人用 `?` 接住，清单里就不会出现没内容的任务。

</details>
</details>

做完这三道题，还想继续的话，这里有几个点子：

- 给 `todo list` 加一个选项 `--all`，默认只列没做完的。练习一的 `pending` 正好用上。
- 存文件之前，先把旧的 `tasks.json` 改名成 `tasks.json.bak`。写到一半断电，旧记录还在。
- 把 `tasks.json` 的位置变成一个选项 `--file`，默认还是 `tasks.json`。

> 📌 **另请参阅：** [第 8.1 章 — 包管理：Cargo 和 npm](ch08-1-package-management-cargo-vs-npm.md) 讲怎样添加依赖、读懂 `Cargo.toml`；[第 9.1 章 — crate 级别的错误类型和 Result 别名](ch09-1-crate-level-error-types-and-result-alias.md) 是这一章错误类型的来历；[第 12 章 — 闭包和迭代器](ch12-closures-and-iterators.md) 讲 `find`、`position` 这些传送带上的方法；[第 14.1 章 — 测试](ch14-1-testing.md) 讲 `#[cfg(test)]` 和 `#[test]`。

***
