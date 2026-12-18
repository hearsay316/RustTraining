## 综合大项目：做一个命令行待办事项管理器

> **你将学到什么：** 亲手做出一个完整的 Rust 命令行（CLI）程序，把这门课学过的东西都串起来。
> 这种程序，Python 程序员通常会写成 `argparse` + `json` + `pathlib` 的组合。
>
> **难度：** 🔴 高级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **综合大项目（capstone project）**：课程最后的大项目，要把学过的东西合起来用。
> - **CLI（命令行界面，command-line interface）**：不靠鼠标点窗口，而是在一个文字窗口里敲命令、看文字结果。
> - **待办事项管理器（task manager）**：帮你记事的小工具。要做的事一条一条记下来，做完一件打个勾。
> - **`todo.txt`**：一种把待办事项记在普通文本文件里的办法，围绕它有不少小工具。
> - **`argparse`、`json`、`pathlib`**：Python 自带的三个模块，分别负责解析命令行参数、读写 JSON、处理文件路径。
> - **JSON**：一种用文字记录数据的格式，Python 的 `json` 模块读写的就是它。

这个综合大项目会把各个主要章节的概念都练一遍：

- **第 3 章**：类型和变量（结构体、枚举）
- **第 5 章**：集合（`Vec`、`HashMap`）
- **第 6 章**：枚举和模式匹配（任务的状态、命令）
- **第 7 章**：所有权和借用（传递引用）
- **第 9 章**：错误处理（`Result`、`?`、自定义错误）
- **第 10 章**：trait（`Display`、`FromStr`）
- **第 11 章**：类型转换（`From`、`TryFrom`）
- **第 12 章**：迭代器和闭包（筛选、映射）
- **第 8 章**：模块（把项目的结构整理清楚）

***

## 项目介绍：`rustdo` {#the-project-rustdo}

先打个比方。

> **💡 生活比喻**
> 把这个程序想成一个帮你管待办事项的小管家。他手边有三样东西。一沓**待办卡片**：一张卡片写着一件要做的事。一个**档案盒**：卡片平时都收在里面。还有一叠**业务单**：你一开口，他先把你说的记成一张单子，再照着单子去办。
>
> 对应到程序里：待办卡片是 `Task`，卡片上“优先级”那一栏是 `Priority`；档案盒是一个 JSON 文件；业务单是 `Command`。怎样照着单子办事，就是下面一步一步要写的代码。

我们要做的是一个命令行待办事项管理器（和 Python 里那些 `todo.txt` 工具差不多），任务都保存在一个 JSON 文件里。

### Python 里的对应写法（用 Python 你会怎么写）

```python
#!/usr/bin/env python3
"""A simple CLI task manager — the Python version."""
import json
import sys
from pathlib import Path
from datetime import datetime
from enum import Enum

TASK_FILE = Path.home() / ".rustdo.json"

class Priority(Enum):
    LOW = "low"
    MEDIUM = "medium"
    HIGH = "high"

class Task:
    def __init__(self, id: int, title: str, priority: Priority, done: bool = False):
        self.id = id
        self.title = title
        self.priority = priority
        self.done = done
        self.created = datetime.now().isoformat()

def load_tasks() -> list[Task]:
    if not TASK_FILE.exists():
        return []
    data = json.loads(TASK_FILE.read_text())
    return [Task(**t) for t in data]

def save_tasks(tasks: list[Task]):
    TASK_FILE.write_text(json.dumps([t.__dict__ for t in tasks], indent=2))

# Commands: add, list, done, remove, stats
# ... (you know how this goes in Python)
```

这段 Python 代码里的注释是英文，照原样保留。用中文说一遍它的意思：

- 文件开头的文档字符串（docstring）说：这是一个简单的命令行待办管理器，Python 版。
- `TASK_FILE` 指定任务文件放在哪：你的主目录（home directory，操作系统分给你的那个个人文件夹）下的 `.rustdo.json`。
- `Priority` 是一个枚举，优先级分三档：低、中、高。
- `Task` 类的每个对象记住五样东西：编号 `id`、标题 `title`、优先级 `priority`、做完没有 `done`（默认是没做完）、创建时间 `created`。
- `load_tasks()` 负责读：任务文件不存在，就返回一个空列表；存在，就把里面的文字读出来，用 `json.loads` 解析，再把每一条变成一个 `Task` 对象。
- `save_tasks()` 负责写：把每个任务的 `__dict__`（它的全部属性）变成字典，写成带缩进的 JSON，存回文件。
- 最后两行注释说：命令有五种，分别是添加（add）、列出（list）、完成（done）、删除（remove）、统计（stats）。再往下的代码省略了，因为“用 Python 该怎么写，你知道”。

### 你的 Rust 实现

我们一步一步来做。每一步都对应着某几章里讲过的概念。

***

## 第 1 步：定义数据模型（第 3、6、10、11 章） {#step-1-define-the-data-model-ch-3-6-10-11}

还是那沓待办卡片。

> **💡 生活比喻**
> `Priority` 是卡片上“优先级”那一栏，这一栏只准填三种：低、中、高。`Task` 是卡片本身，上面一共五栏：编号、标题、优先级、做完没有、创建时间。说清楚“有哪些卡片、每张卡片有哪几栏”，就叫定好了**数据模型**（data model）。
>
> 光有卡片还不够，还得有两样本事。一是**会念**：把一张卡片念成一行字。二是**会认**：你告诉管家一个词，他要认出这是哪一档优先级。在 Rust 里，这两样本事各是一张能力清单（trait）：会念的是 `Display`，会认的是 `FromStr`。
>
> 对应到程序里：`struct Task` 定义卡片的五栏；`enum Priority` 定义优先级的三种选择；`impl fmt::Display for Priority` 和 `impl fmt::Display for Task` 是“怎么念”；`impl FromStr for Priority` 是“怎么认”。

这一步先把“一条任务长什么样”定下来：

```rust
// src/task.rs
use std::fmt;
use std::str::FromStr;
use serde::{Deserialize, Serialize};
use chrono::Local;

/// 任务的优先级 —— 对应 Python 的 Priority(Enum)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Priority {
    Low,
    Medium,
    High,
}

// Display trait（相当于 Python 的 __str__）
impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Priority::Low => write!(f, "low"),
            Priority::Medium => write!(f, "medium"),
            Priority::High => write!(f, "high"),
        }
    }
}

// FromStr trait（把文字 "high" 解析成 Priority::High）
impl FromStr for Priority {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "low" | "l" => Ok(Priority::Low),
            "medium" | "med" | "m" => Ok(Priority::Medium),
            "high" | "h" => Ok(Priority::High),
            other => Err(format!("unknown priority: '{other}' (use low/medium/high)")),
        }
    }
}

/// 一条任务 —— 对应 Python 的 Task 类
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub priority: Priority,
    pub done: bool,
    pub created: String,
}

impl Task {
    pub fn new(id: u32, title: String, priority: Priority) -> Self {
        Self {
            id,
            title,
            priority,
            done: false,
            created: Local::now().format("%Y-%m-%dT%H:%M:%S").to_string(),
        }
    }
}

impl fmt::Display for Task {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let status = if self.done { "✅" } else { "⬜" };
        let priority_icon = match self.priority {
            Priority::Low => "🟢",
            Priority::Medium => "🟡",
            Priority::High => "🔴",
        };
        write!(f, "{} {} [{}] {} ({})", status, self.id, priority_icon, self.title, self.created)
    }
}
```

> **和 Python 对比**：在 Python 里，你会用 `@dataclass` + `Enum`。在 Rust 里，`struct` + `enum` + `derive` 宏让你不用另外写代码，就得到三样东西：序列化、显示和解析。

> **📖 名词解释**
> - **`serde`、`Serialize`、`Deserialize`**：`serde` 是一个 crate（包），`Serialize` 和 `Deserialize` 是它给的两张能力清单。实现了 `Serialize`，说明这个东西会**序列化**：把自己打包成 JSON 文字，方便保存。实现了 `Deserialize`，说明它会**反序列化**：把 JSON 文字拆包，还原成原来的样子。`#[derive(Serialize, Deserialize)]` 是请编译器把这两张清单的实现替你写好。
> - **`#[serde(rename_all = "lowercase")]`**：贴在 `Priority` 上的一张便签（属性）。它告诉 `serde`：打包成 JSON 的时候，变体的名字全部写成小写字母，`Low` 写成 `"low"`，`Medium` 写成 `"medium"`，`High` 写成 `"high"`。
> - **`chrono`**：一个管日期和时间的 crate。`Local::now()` 取当前时间，按你所在地的时区；`.format("%Y-%m-%dT%H:%M:%S")` 把时间排成 `年-月-日T时:分:秒` 的样子。
> - **`FromStr`**：标准库里的一张能力清单，意思是“会把一段文字变成一个值”。`"high".parse::<Priority>()` 就是请它来认：把文字 `"high"` 认成 `Priority::High`。
> - **`type Err = String;`**：一个关联类型（第 10 章讲过的“类型空格”），填的是“认不出来的时候，交回来的错误是什么类型”。这里填 `String`，也就是用一段文字当错误。

再指出三处注释没写的地方。第一，`from_str` 先把文字全变成小写再认，所以 `"H"` 也算 `"high"`；它还认缩写：`"l"`、`"m"`、`"med"`、`"h"`。一个都认不上，就交出一条错误，提醒你用 low/medium/high。第二，`Task::new` 新建一条任务时，“做完没有”自动填 `false`，创建时间自动填现在。第三，一条任务念出来是这样一行：先是 ✅ 或 ⬜（做完了没有），再是编号，然后是方括号里的优先级图标（🟢 低、🟡 中、🔴 高），接着是标题，最后是括号里的创建时间。

***

## 第 2 步：存储层（第 9、7 章）

接着说档案盒。

> **💡 生活比喻**
> `load_tasks` 是“开盒取卡”：盒子还不存在，就当里面是空的；盒子在，就把里面的东西全倒出来，一张一张认成待办卡片。`save_tasks` 是“把卡片放回盒子里”：先把这一摞卡片打包成带缩进的 JSON 文字，再整盒写回去。
>
> 对应到程序里：档案盒是主目录下的 `.rustdo.json` 文件。取卡是 `fs::read_to_string` 加 `serde_json::from_str`；放卡是 `serde_json::to_string_pretty` 加 `fs::write`。

这一层专门负责“存”和“取”，所以叫**存储层**（storage layer）：

```rust
// src/storage.rs
use std::fs;
use std::path::PathBuf;
use crate::task::Task;

/// 得到任务文件的路径（~/.rustdo.json）
fn task_file_path() -> PathBuf {
    let home = dirs::home_dir().expect("Could not determine home directory");
    home.join(".rustdo.json")
}

/// 从磁盘读出任务 —— 文件不存在时，返回一个空的 Vec
pub fn load_tasks() -> Result<Vec<Task>, Box<dyn std::error::Error>> {
    let path = task_file_path();
    if !path.exists() {
        return Ok(Vec::new());
    }
    let content = fs::read_to_string(&path)?;  // ? 把 io::Error 往上传
    let tasks: Vec<Task> = serde_json::from_str(&content)?;  // ? 把 serde 的错误往上传
    Ok(tasks)
}

/// 把任务存到磁盘
pub fn save_tasks(tasks: &[Task]) -> Result<(), Box<dyn std::error::Error>> {
    let path = task_file_path();
    let json = serde_json::to_string_pretty(tasks)?;
    fs::write(&path, json)?;
    Ok(())
}
```

> **和 Python 对比**：Python 用 `Path.read_text()` + `json.loads()`。Rust 用 `fs::read_to_string()` + `serde_json::from_str()`。注意那个 `?`：每一个错误都是明明白白的，而且都会被往上传。

> **📖 名词解释**
> - **持久化（persistence）**：把数据存到磁盘上，程序关掉以后数据还在。这里的档案盒（JSON 文件）就是干这件事的。
> - **`~` 和 `dirs`**：`~` 是命令行里“主目录”的简写。`dirs` 是一个 crate，`dirs::home_dir()` 帮你找到主目录在哪里。
> - **`PathBuf`**：标准库里表示“一条文件路径”的类型，可以一段一段地拼。`home.join(".rustdo.json")` 的意思是“主目录，再接上 `.rustdo.json`”。
> - **`use crate::task::Task;`**：`crate` 指“当前这个程序（包）本身”。这句话是说：从本程序的 `task` 模块里，把 `Task` 拿过来用。后面 `command.rs`、`actions.rs` 开头的 `use crate::...` 都是这个意思。
> - **`Box<dyn std::error::Error>`**：第 13 章见过的写法，意思是“随便哪一种错误都装得下”。把它写在 `Result` 的第二个位置上，等于说：这个函数可能失败，但具体是哪一种错误，先不细分。
> - **`.expect("...")`**：我确信这里没问题；万一出了问题，就让程序停下来，并打印括号里的那句话。

两个 `?` 后面各有一句注释：一个把 `io::Error`（读写文件时出的错）往上传，一个把 `serde` 的错误往上传。传到最后，它们都装进了同一个 `Box<dyn std::error::Error>` 里。还有一点：`save_tasks` 的参数是 `&[Task]`，也就是借来的一段任务（切片，第 7 章讲过）。它只能读，不会把调用者手里的那盒任务拿走。

***

## 第 3 步：命令枚举（第 6 章）

再打个比方。

> **💡 生活比喻**
> 前台接待。你在窗口说一句话，接待员只听第一个词：是 `add`（添加），就填一张“添加单”，顺手把后面的标题和优先级抄上去；是 `list`（列出），就填一张“列出单”。第一个词哪种业务都不是，就递给你一张使用说明。填好的单子只有一种：不可能一张单子既是“添加单”，又是“删除单”。
>
> 对应到程序里：你说的那句话，是命令行参数 `args`；第一个词，是 `args.first()`；各种业务单，是 `Command` 这个枚举（“多选一”的盒子）的各个变体；使用说明，是 `Command::Help`。

```rust
// src/command.rs
use crate::task::Priority;

/// 所有可能的命令 —— 每一种操作对应一个枚举变体
pub enum Command {
    Add { title: String, priority: Priority },
    List { show_done: bool },
    Done { id: u32 },
    Remove { id: u32 },
    Stats,
    Help,
}

impl Command {
    /// 把命令行参数解析成一个 Command
    /// （正式项目里，你会用 `clap` —— 这里这样写是为了教学）
    pub fn parse(args: &[String]) -> Result<Self, String> {
        match args.first().map(|s| s.as_str()) {
            Some("add") => {
                let title = args.get(1)
                    .ok_or("usage: rustdo add <title> [priority]")?
                    .clone();
                let priority = args.get(2)
                    .map(|p| p.parse::<Priority>())
                    .transpose()
                    .map_err(|e| e.to_string())?
                    .unwrap_or(Priority::Medium);
                Ok(Command::Add { title, priority })
            }
            Some("list") => {
                let show_done = args.get(1).map(|s| s == "--all").unwrap_or(false);
                Ok(Command::List { show_done })
            }
            Some("done") => {
                let id: u32 = args.get(1)
                    .ok_or("usage: rustdo done <id>")?
                    .parse()
                    .map_err(|_| "id must be a number")?;
                Ok(Command::Done { id })
            }
            Some("remove") => {
                let id: u32 = args.get(1)
                    .ok_or("usage: rustdo remove <id>")?
                    .parse()
                    .map_err(|_| "id must be a number")?;
                Ok(Command::Remove { id })
            }
            Some("stats") => Ok(Command::Stats),
            _ => Ok(Command::Help),
        }
    }
}
```

> **和 Python 对比**：Python 用 `argparse` 或 `click`。这个亲手写的解析器让你看到：用 `match` 去匹配类似枚举的模式，怎样代替 Python 里的 if/elif 链。真正的项目里，请用 `clap` 这个 crate。

> **📖 名词解释**
> - **命令行参数（command-line arguments）**：运行程序时，跟在程序名后面一起敲进去的那些词。比如 `rustdo add 买菜 high` 里，`add`、`买菜`、`high` 都是参数。
> - **解析（parse）和解析器（parser）**：把一段文字按规矩拆开，变成程序里能用的东西，叫解析；专门做这件事的代码，叫解析器。“亲手写的”（hand-rolled）解析器，就是不用现成的库，自己一行一行写出来的。
> - **`args.first()`、`args.get(1)`、`args.get(2)`**：从参数里取第 0 个、第 1 个、第 2 个。取不到时，给出 `None`。
> - **`.transpose()`**：“翻个面”。`args.get(2).map(|p| p.parse::<Priority>())` 得到的是“盒子（`Option`）里装着一个结果（`Result`）”：可能根本没有第 2 个参数；有的话，它是一次可能成功、也可能失败的解析。`.transpose()` 把它翻成“结果里装着一个盒子”：要么解析失败，交出错误；要么成功，成功时里面可能有优先级，也可能没有。翻成这样，后面的 `?` 才接得上。
> - **`.unwrap_or(Priority::Medium)`**：盒子里有东西，就用盒子里的；没有，就用 `Priority::Medium`。所以你不写优先级时，默认是“中”。

最后那个分支 `_ => Ok(Command::Help)` 的意思是：第一个词不是上面任何一种时走这里，也就是你没写命令，或者写了一个程序不认识的命令。这时程序不报错，改为显示帮助。真要报错的时候，交回来的都是一段文字（`Result<Self, String>`）：少了必需的参数，是一句用法提示，比如 `usage: rustdo add <title> [priority]`；编号不是数字，是 `id must be a number`。这些错误到第 5 步由 `main` 打印出来。

***

## 第 4 步：业务逻辑（第 5、12、7 章）

**业务逻辑**（business logic）是程序里真正“办事”的那部分：怎样加一条任务，怎样标成做完，怎样删，怎样统计。前三步定好了卡片的样子、档案盒的存取、业务单的格式；这一步写的是“照着单子办事”。

> **💡 生活比喻**
> 办事员站在一条传送带旁，一摞卡片一件一件送过来。`filter` 是“只放符合条件的过去”，`map` 是“每件加工一下再往下传”，`count` 是“数一数送来几件”，`find` 是“找到第一件符合条件的就停手”，`collect` 是“把送过来的全收进一个新盒子”。这些你在迭代器那一章都见过。这里多了两样。`iter_mut()`：传送带送过来的卡片**可以改**，所以能一边找一边把“做完没有”那一栏打上勾。`retain()`：不走传送带，对着整盒卡片说一句“不符合条件的都拿出去”。
>
> 对应到程序里：传送带是迭代器；“符合什么条件”是闭包，比如 `|t| t.done`。

```rust
// src/actions.rs
use crate::task::{Task, Priority};
use crate::storage;

pub fn add_task(title: String, priority: Priority) -> Result<(), Box<dyn std::error::Error>> {
    let mut tasks = storage::load_tasks()?;
    let next_id = tasks.iter().map(|t| t.id).max().unwrap_or(0) + 1;
    let task = Task::new(next_id, title.clone(), priority);
    println!("Added: {task}");
    tasks.push(task);
    storage::save_tasks(&tasks)?;
    Ok(())
}

pub fn list_tasks(show_done: bool) -> Result<(), Box<dyn std::error::Error>> {
    let tasks = storage::load_tasks()?;
    let filtered: Vec<&Task> = tasks.iter()
        .filter(|t| show_done || !t.done)   // 迭代器 + 闭包（第 12 章）
        .collect();

    if filtered.is_empty() {
        println!("No tasks! 🎉");
        return Ok(());
    }

    for task in &filtered {
        println!("  {task}");   // 用到了 Display trait（第 10 章）
    }
    println!("\n{} task(s) shown", filtered.len());
    Ok(())
}

pub fn complete_task(id: u32) -> Result<(), Box<dyn std::error::Error>> {
    let mut tasks = storage::load_tasks()?;
    let task = tasks.iter_mut()
        .find(|t| t.id == id)                // Iterator::find（第 12 章）
        .ok_or(format!("No task with id {id}"))?;
    task.done = true;
    println!("Completed: {task}");
    storage::save_tasks(&tasks)?;
    Ok(())
}

pub fn remove_task(id: u32) -> Result<(), Box<dyn std::error::Error>> {
    let mut tasks = storage::load_tasks()?;
    let len_before = tasks.len();
    tasks.retain(|t| t.id != id);            // Vec::retain（第 5 章）
    if tasks.len() == len_before {
        return Err(format!("No task with id {id}").into());
    }
    println!("Removed task {id}");
    storage::save_tasks(&tasks)?;
    Ok(())
}

pub fn show_stats() -> Result<(), Box<dyn std::error::Error>> {
    let tasks = storage::load_tasks()?;
    let total = tasks.len();
    let done = tasks.iter().filter(|t| t.done).count();
    let pending = total - done;

    // 用迭代器按优先级分组统计（第 12 章）
    let high = tasks.iter().filter(|t| !t.done && t.priority == Priority::High).count();
    let medium = tasks.iter().filter(|t| !t.done && t.priority == Priority::Medium).count();
    let low = tasks.iter().filter(|t| !t.done && t.priority == Priority::Low).count();

    println!("📊 Task Statistics");
    println!("   Total:   {total}");
    println!("   Done:    {done} ✅");
    println!("   Pending: {pending}");
    println!("   🔴 High:   {high}");
    println!("   🟡 Medium: {medium}");
    println!("   🟢 Low:    {low}");
    Ok(())
}
```

> **这里用到的关键 Rust 写法**：`iter().map().max()`、`iter().filter().collect()`、`iter_mut().find()`、`retain()`、`iter().filter().count()`。它们代替了 Python 里的列表推导式、`next(x for x in ...)` 和 `Counter`。

五个函数，各办一件事：

- `add_task`：读出全部任务，找出现在最大的编号，加 1 当新编号；新建一条任务，打印一行 `Added: ...`，放进列表，存盘。
- `list_tasks`：读出全部任务，用 `filter` 筛选：`show_done` 是 `true` 就全显示，否则只显示没做完的。一条都没有，就打印 `No tasks! 🎉`；否则一条一行打印出来，最后再打印一共显示了几条。
- `complete_task`：读出全部任务，用 `find` 找编号对得上的那一条；找不到就报错 `No task with id ...`；找到就标成做完，打印 `Completed: ...`，存盘。
- `remove_task`：先记下现在有几条，再用 `retain` 把编号对得上的那条删掉。条数没变，说明根本没有这条任务，报错；否则打印 `Removed task ...`，存盘。
- `show_stats`：数出总数、做完的、还没做的；再把没做完的任务按优先级数一遍：高、中、低各有多少。最后打印一张统计表。

> **📖 名词解释**
> - **`iter_mut()`**：和 `iter()` 一样是开动传送带，区别是送过来的每个元素都是可写借用（`&mut`，第 7 章讲过），所以能一边遍历一边改。
> - **`Iterator::find`**：传送带上找到第一个符合条件的元素就停，交回它；一件都没有，交回 `None`。

***

## 第 5 步：把各部分接起来（第 8 章）

```rust
// src/main.rs
mod task;
mod storage;
mod command;
mod actions;

use command::Command;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let command = match Command::parse(&args) {
        Ok(cmd) => cmd,
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
    };

    let result = match command {
        Command::Add { title, priority } => actions::add_task(title, priority),
        Command::List { show_done } => actions::list_tasks(show_done),
        Command::Done { id } => actions::complete_task(id),
        Command::Remove { id } => actions::remove_task(id),
        Command::Stats => actions::show_stats(),
        Command::Help => {
            print_help();
            Ok(())
        }
    };

    if let Err(e) = result {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}

fn print_help() {
    println!("rustdo — a task manager for Pythonistas learning Rust\n");
    println!("USAGE:");
    println!("  rustdo add <title> [low|medium|high]   Add a task");
    println!("  rustdo list [--all]                    List pending tasks");
    println!("  rustdo done <id>                       Mark task complete");
    println!("  rustdo remove <id>                     Remove a task");
    println!("  rustdo stats                           Show statistics");
}
```

```mermaid
graph TD
    CLI["main.rs<br/>（命令行入口）"] --> CMD["command.rs<br/>（解析参数）"]
    CMD --> ACT["actions.rs<br/>（业务逻辑）"]
    ACT --> STORE["storage.rs<br/>（JSON 持久化）"]
    ACT --> TASK["task.rs<br/>（数据模型）"]
    STORE --> TASK
    style CLI fill:#d4edda
    style CMD fill:#fff3cd
    style ACT fill:#fff3cd
    style STORE fill:#ffeeba
    style TASK fill:#ffeeba
```

这张图画的是五个文件之间“谁在用谁”。看图的方法：

- 每个方框是一个文件，也就是一个模块。方框里第一行是文件名，第二行是它管的事。
- 箭头是“谁在用谁”：箭头从哪个方框出发，就是哪个在用别人。
- 顺着箭头读：`main.rs` 把参数交给 `command.rs` 去解析；`command.rs` 填好的业务单，由 `actions.rs` 来办；`actions.rs` 找 `storage.rs` 存取任务，同时用到 `task.rs` 里定义的任务和优先级；`storage.rs` 存取时也要用到 `task.rs`。

`main` 里发生的事，按顺序是这样的：

1. `std::env::args()` 取来命令行参数，`.skip(1)` 跳过第 0 个。第 0 个是程序自己的名字（`rustdo`），不是你敲的命令。
2. `Command::parse(&args)` 把参数变成一张业务单。它交回 `Err`，就用 `eprintln!` 把错误打印出来，再用 `std::process::exit(1)` 让程序立刻停下。
3. 用 `match` 看这张单子是哪一种，就去调用 `actions` 里对应的函数。`Help` 不用找办事员，直接调用 `print_help()` 打印用法。
4. 办事员交回的 `result` 要是 `Err`，照样打印错误，再让程序停下。

`print_help()` 打印的帮助是英文的（代码里的字符串不改）。用中文说一遍：`rustdo add <title> [low|medium|high]` 添加一条任务；`rustdo list [--all]` 列出还没做完的任务；`rustdo done <id>` 把指定编号的任务标成做完；`rustdo remove <id>` 删除指定编号的任务；`rustdo stats` 显示统计。尖括号里是必须写的，方括号里是可写可不写的。

> **📖 名词解释**
> - **`mod task;`**：告诉 Rust“这个项目里有一个模块叫 `task`”，它就在 `src/task.rs` 这个文件里（第 8 章讲过）。先写这四行 `mod`，后面才能用 `use command::Command;` 这样的写法，去找各个模块要东西。
> - **`std::env::args()`**：把启动程序时后面跟着的那些参数取进来，每一项都是一段文字（`String`）。
> - **`eprintln!`**：第 3 章讲过，往 stderr（标准错误输出）打印。正常结果和出错提示分两路走，想单看哪一路都方便。
> - **`std::process::exit(1)`**：让程序立刻结束。括号里的数字叫**退出码**（exit code），是交给系统的：按惯例，`0` 表示一切正常，不是 `0` 表示出了问题。

***

## 第 6 步：`Cargo.toml` 里的依赖

```toml
[package]
name = "rustdo"
version = "0.1.0"
edition = "2021"

[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
chrono = "0.4"
dirs = "5"
```

> **Python 里的对应物**：这就像你 `pyproject.toml` 里的 `[project.dependencies]`。`cargo add serde serde_json chrono dirs` 就像 `pip install`。

> **📖 名词解释**
> - **依赖（dependency）**：你的程序要用到、但不是你写的那些 crate。它们要登记在 `Cargo.toml` 的 `[dependencies]` 下面，Cargo 才会替你把它们下载下来。Cargo 是 Rust 的管家工具，帮你下载依赖、编译、跑测试。
> - **`features = ["derive"]`**：`serde` 的一个开关（特性，feature）。打开它，才能写 `#[derive(Serialize, Deserialize)]`，让编译器替你写序列化和反序列化的代码。

这四行依赖各管一摊：`serde` 负责序列化和反序列化；`serde_json` 负责 JSON 文字和 Rust 数据之间的来回转换；`chrono` 负责日期和时间；`dirs` 负责找到你的主目录。

***

## 第 7 步：测试（第 14 章） {#step-7-tests-ch-14}

```rust
// src/task.rs —— 加在这个文件的末尾
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_priority() {
        assert_eq!("high".parse::<Priority>().unwrap(), Priority::High);
        assert_eq!("H".parse::<Priority>().unwrap(), Priority::High);
        assert_eq!("med".parse::<Priority>().unwrap(), Priority::Medium);
        assert!("invalid".parse::<Priority>().is_err());
    }

    #[test]
    fn task_display() {
        let task = Task::new(1, "Write Rust".to_string(), Priority::High);
        let display = format!("{task}");
        assert!(display.contains("Write Rust"));
        assert!(display.contains("🔴"));
        assert!(display.contains("⬜")); // 还没做完
    }

    #[test]
    fn task_serialization_roundtrip() {
        let task = Task::new(1, "Test".to_string(), Priority::Low);
        let json = serde_json::to_string(&task).unwrap();
        let recovered: Task = serde_json::from_str(&json).unwrap();
        assert_eq!(recovered.title, "Test");
        assert_eq!(recovered.priority, Priority::Low);
    }
}
```

> **Python 里的对应物**：相当于 `pytest` 测试。只是要用 `cargo test` 来运行，而不是 `pytest`。这里不需要“自动发现测试”的魔法 —— `#[test]` 明明白白地标出了哪些函数是测试。

三个测试各查一件事：

- `parse_priority`：查“认优先级”。`"high"` 和 `"H"` 都要认成 `Priority::High`，`"med"` 要认成 `Priority::Medium`；认不出的 `"invalid"` 必须给出错误（`is_err()`）。
- `task_display`：查“显示”。新建一条任务，用 `format!("{task}")` 走一遍 `Display`，得到的文字里必须有标题 `"Write Rust"`、高优先级的图标 `"🔴"`，还有表示“还没做完”的 `"⬜"`。
- `task_serialization_roundtrip`：查“打包再拆包”（roundtrip，来回一趟）。把一条任务打包成 JSON，再拆包还原成 `Task`，标题和优先级必须和原来一样。

`use super::*;` 的意思是：把外面（也就是 `task.rs` 里）定义的东西全拿进来，测试代码才用得上 `Task` 和 `Priority`。

***

## 进阶目标

**进阶目标**（stretch goals）是基本要求之外、再往上够一够才能做到的目标。等基本版本能跑起来了，再试试下面这些改进：

1. **加上 `clap` 来解析参数** —— 把亲手写的解析器换成 `clap` 的 derive 宏：
   ```rust
   #[derive(Parser)]
   enum Command {
       Add { title: String, #[arg(default_value = "medium")] priority: Priority },
       List { #[arg(long)] all: bool },
       Done { id: u32 },
       Remove { id: u32 },
       Stats,
   }
   ```

2. **加上彩色输出** —— 用 `colored` 这个 crate 给终端加上颜色（就像 Python 的 `colorama`）。

3. **加上截止日期** —— 加一个 `Option<NaiveDate>` 字段，并把过期的任务筛出来。

4. **加上标签和分类** —— 用 `Vec<String>` 来装标签，用 `.iter().any()` 来筛选。

5. **做成“库 + 可执行程序”** —— 拆成 `lib.rs` + `main.rs`，这样逻辑就能重复使用（第 8 章的模块写法）。

> **📖 名词解释**
> - **`clap` 的 derive 宏**：给 `Command` 这个枚举贴上 `#[derive(Parser)]`，再在字段上贴 `#[arg(...)]`，`clap` 就替你把解析器写好。`#[arg(default_value = "medium")]` 的意思是“这一项不写时，默认是 `medium`”；`#[arg(long)]` 的意思是“这一项用带两个横线的长名字来写”，也就是帮助里的 `--all`。
> - **`Option<NaiveDate>`**：`NaiveDate` 是 `chrono` 里“只有日期、不带时间、也不带时区”的类型。外面套一层 `Option`，是因为一条任务可以写截止日期，也可以不写。
> - **`.iter().any()`**：传送带上只要有任意一个元素满足条件，就回答 `true`；一个都没有，回答 `false`。这里用它来判断：这条任务的标签里，有没有要找的那一个。
> - **库（library）和可执行程序（binary）**：库是给别人拿来用的那部分代码，自己不能直接运行；可执行程序才是你能在命令行里敲的那个。`lib.rs` 放库的代码，`main.rs` 放程序的入口。

***

## 你练到了什么

| 章节 | 概念 | 它出现在哪里 |
|---------|---------|-------------------|
| 第 3 章 | 类型和变量 | `Task` 结构体的字段、`u32`、`String`、`bool` |
| 第 5 章 | 集合 | `Vec<Task>`、`retain()`、`push()` |
| 第 6 章 | 枚举 + match | `Priority`、`Command`、穷尽的匹配 |
| 第 7 章 | 所有权 + 借用 | `&[Task]` 对比 `Vec<Task>`，标成“做完”时用的 `&mut` |
| 第 8 章 | 模块 | `mod task; mod storage; mod command; mod actions;` |
| 第 9 章 | 错误处理 | `Result<T, E>`、`?` 运算符、`.ok_or()` |
| 第 10 章 | trait | `Display`、`FromStr`、`Serialize`、`Deserialize` |
| 第 11 章 | From/Into | 给 `Priority` 实现的 `FromStr`，转换错误用的 `.into()` |
| 第 12 章 | 迭代器 | `filter`、`map`、`find`、`count`、`collect` |
| 第 14 章 | 测试 | `#[test]`、`#[cfg(test)]`、断言宏 |

> 🎓 **恭喜你！** 如果你做出了这个项目，这本书里讲过的每一个重要的 Rust 概念，你就都用过了。你已经不是一个“正在学 Rust 的 Python 程序员”了——你是一个“也会 Python 的 Rust 程序员”。

***
