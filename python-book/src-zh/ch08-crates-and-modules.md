## Rust 的模块对比 Python 的包 {#rust-modules-vs-python-packages}

> **你将学到什么：** `mod` 和 `use` 对比 `import`；可见性（`pub`）对比 Python 那种靠约定维持的“私有”；
> `Cargo.toml` 对比 `pyproject.toml`；crates.io 对比 PyPI；还有工作区对比 monorepo。
>
> **难度：** 🟢 入门

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **模块（module）**：把代码分成的一块一块。一个程序太大了，就拆成几块，每块管一件事。Python 里一个 `.py` 文件就是一个模块；Rust 里要写一行 `mod` 来声明。
> - **包（package）**：这个词有好几个意思，要看上下文。在 Python 里，带 `__init__.py` 文件的文件夹叫包；在 PyPI 上发布的、可以下载来用的库，也叫包。
> - **crate**：Rust 里的“包”：一整个程序，或者一个库。你从网上下载来用的每个 Rust 库都是一个 crate，你自己写的程序也是一个 crate。
> - **可见性（visibility）**：一样东西“谁能看见、谁能用”。Rust 里，私有的东西只有自己人能用，公开的东西谁都能用；公开要写 `pub` 来标记。
> - **约定（convention）**：大家说好的一条规矩，但没有人强制执行。
> - **`Cargo.toml` 和 `pyproject.toml`**：项目的“登记表”文件，写着项目叫什么、是哪个版本、要用到哪些别人写好的库。前者是 Rust 项目的，后者是 Python 项目的。
> - **PyPI 和 crates.io**：存放别人写好的库的地方，像“应用商店”，大家从这里下载。PyPI 是 Python 的，crates.io 是 Rust 的。
> - **工作区（workspace）和 monorepo**：把好几个项目放在一起管理的两种办法。工作区是 Rust 的 Cargo 自带的；monorepo（“一个大仓库”）是把很多项目放进同一个代码仓库（repository，存放代码的地方）。

### Python 的模块系统

先打个比方。

> **💡 生活比喻**
> 把一个程序想成一栋房子。房子太大了，就隔成一个个房间：厨房管做饭，卧室管睡觉。每个房间是一块各管各事的代码，这就是模块。有的房间里还隔了小间，比如厨房里再隔出一间员工休息室，它就是厨房里面的小模块。
>
> Python 和 Rust 都这样分房间，但有两条规矩不一样。第一，在 Python 里，只要有一个文件，它自动就算一个房间；在 Rust 里，你得先登记一行（写 `mod utils;`），编译器才会把那个文件当成房间。第二，在 Python 里，房间里的东西默认谁都能拿；在 Rust 里，默认只有房间自己人能拿，想让外人也能拿，必须贴上“公开”的牌子，也就是写上 `pub`。
>
> 对应到程序里：房子是一个 crate（一整个程序或一个库），房间和房间里的小间是模块，“公开”的牌子是 `pub`。

```python
# Python — files are modules, directories with __init__.py are packages

# myproject/
# ├── __init__.py          # Makes it a package
# ├── main.py
# ├── utils/
# │   ├── __init__.py      # Makes utils a sub-package
# │   ├── helpers.py
# │   └── validators.py
# └── models/
#     ├── __init__.py
#     ├── user.py
#     └── product.py

# Importing:
from myproject.utils.helpers import format_name
from myproject.models.user import User
import myproject.utils.validators as validators
```

这段 Python 代码画的是 `myproject` 这个项目的文件夹长什么样，最后三行是导入的写法。代码里的英文注释说的是：

- 在 Python 里，文件就是模块；带 `__init__.py` 的文件夹就是包。
- 文件夹树从上往下读：`myproject/` 里有 `__init__.py`、`main.py`，还有 `utils` 和 `models` 两个文件夹。最外层的 `__init__.py` 让 `myproject` 成为一个包；`utils` 里的 `__init__.py` 让 `utils` 成为一个子包（sub-package，就是包里面的小包）。
- 最后三行是导入：从 `myproject.utils.helpers` 里取出 `format_name`；从 `myproject.models.user` 里取出 `User`；把 `myproject.utils.validators` 整个引进来，并且给它起个短名字，叫 `validators`。

### Rust 的模块系统

Rust 这边的文件夹结构几乎一样，只是把 `__init__.py` 换成了 `mod.rs`，文件后缀从 `.py` 变成了 `.rs`。

```rust
// Rust —— 用 mod 声明搭出模块树，文件负责提供内容

// src/
// ├── main.rs             # crate 根 —— 在这里声明有哪些模块
// ├── utils/
// │   ├── mod.rs           # 模块声明（作用类似 __init__.py）
// │   ├── helpers.rs
// │   └── validators.rs
// └── models/
//     ├── mod.rs
//     ├── user.rs
//     └── product.rs

// 在 src/main.rs 里：
mod utils;       // 告诉 Rust 去 src/utils/mod.rs 找这个模块
mod models;      // 告诉 Rust 去 src/models/mod.rs 找这个模块

use utils::helpers::format_name;
use models::user::User;

// 在 src/utils/mod.rs 里：
pub mod helpers;      // 声明 helpers.rs，并且把它再导出
pub mod validators;   // 声明 validators.rs，并且把它再导出
```

和上面 Python 那张图对着看，有三处不一样：

- Python 里文件自己就是模块；Rust 里要先写 `mod utils;` 这样的声明，再去找到对应的文件。所以注释里说，是 `mod` 声明搭出了模块树（module tree），文件只负责提供内容。
- Python 用点号 `.` 一层层隔开路径，Rust 用两个冒号 `::`。所以 `use utils::helpers::format_name;` 对应 Python 的 `from myproject.utils.helpers import format_name`。
- `pub mod helpers;` 里的 `pub` 是把子模块（child module，模块里面的小模块）声明成公开的。注释里把这叫作“再导出”：外面的人可以顺着 `utils::helpers` 这条路，走到它那里去。

```mermaid
graph TD
    A["main.rs<br/>（crate 根）"] --> B["mod utils"]
    A --> C["mod models"]
    B --> D["utils/mod.rs"]
    D --> E["helpers.rs"]
    D --> F["validators.rs"]
    C --> G["models/mod.rs"]
    G --> H["user.rs"]
    G --> I["product.rs"]
    style A fill:#d4edda,stroke:#28a745
    style D fill:#fff3cd,stroke:#ffc107
    style G fill:#fff3cd,stroke:#ffc107
```

这张图从上往下看。最上面绿色的框是 crate 根 `main.rs`，里面写着 `mod utils` 和 `mod models` 两行声明，箭头从它出发。这两行各自连到一个黄色的框：`utils/mod.rs` 和 `models/mod.rs`，它们是两个模块的声明文件。再往下，`utils/mod.rs` 连着 `helpers.rs` 和 `validators.rs`，`models/mod.rs` 连着 `user.rs` 和 `product.rs`。

> **Python 里的对应物**：可以把 `mod.rs` 想成 `__init__.py`——它声明了这个模块导出（export）什么，也就是对外拿出什么。crate 根（`main.rs` 或 `lib.rs`）就像你最外层那个包的 `__init__.py`。

> **📖 名词解释**
> - **crate 根（crate root）**：整个 crate 最外面的那一层，也就是“从哪个文件开始看”。程序从 `main.rs` 开始，库从 `lib.rs` 开始。模块树就是从这个根长出来的。
> - **`mod.rs`**：一个文件夹的“代表文件”。Rust 读到它，就知道这个文件夹是一个模块，以及它里面还有哪些子模块。
> - **再导出（re-export）**：把里面一层的东西通过外面这一层“递出去”，让外面的人能顺着路径找到它。

### 关键区别

| 概念 | Python | Rust |
|---------|--------|------|
| 模块 = 文件 | ✅ 自动 | 必须用 `mod` 声明 |
| 包 = 文件夹 | `__init__.py` | `mod.rs` |
| 默认公开 | ✅ 全都是 | ❌ 默认私有 |
| 设成公开 | `_prefix` 约定 | `pub` 关键字 |
| 导入的写法 | `from x import y` | `use x::y;` |
| 通配符导入 | `from x import *` | `use x::*;`（不建议） |
| 相对导入 | `from . import sibling` | `use super::sibling;` |
| 再导出 | `__all__`，或者显式写出 | `pub use inner::Thing;` |

> **📖 名词解释**（上面这张表里的词）
> - **关键字（keyword）**：语言里留着当专用的英文单词，比如 `mod`、`pub`、`use`，你不能拿它们当别的名字用。
> - **`_prefix` 约定**：Python 里在名字前面加一条下划线（比如 `_age`），意思是“这是私有的，请别从外面用它”。这只是大家说好的，并不强制。
> - **通配符导入（wildcard import）**：用 `*` 一次把一个模块里的所有东西都导进来。Rust 里这种写法不建议用。
> - **相对导入（relative import）**：写路径时不从最外层写起，而是从“旁边”或者“上一层”找。`from . import sibling` 是导入同一个包里的邻居模块；`use super::sibling;` 里的 `super` 的意思是“上一层模块”。
> - **`__all__`**：Python 里的一张名单，写着“用 `*` 导入这个模块时，哪些名字会被带出去”。

### 可见性：默认是私有的

先打个比方。

> **💡 生活比喻**
> 书房里有一个柜子，里面有几个抽屉。在 Python 里，有的抽屉上贴了“别动我”的便条，有的还把拉手换成了只有家里人知道的样子，可柜门根本没上锁：谁想拉开都拉得开，全靠大家自觉守规矩。在 Rust 里，抽屉默认是锁着的：外面的人伸手去拉，柜子根本不让，程序连编译这一关都过不了。想让人从外面用哪个抽屉，你得专门给那个抽屉配上钥匙，也就是在它前面写上 `pub`。
>
> 对应到程序里：抽屉是 `User` 里的字段和方法；便条是 Python 的下划线约定；那把锁是编译器的检查；配钥匙是 `pub`。

```python
# Python — "we're all adults here"
class User:
    def __init__(self):
        self.name = "Alice"       # Public (by convention)
        self._age = 30            # "Private" (convention: single underscore)
        self.__secret = "shhh"    # Name-mangled (not truly private)

# Nothing stops you from accessing _age or even __secret
print(user._age)                  # Works fine
print(user._User__secret)        # Works too (name mangling)
```

这段 Python 代码定义了一个叫 `User` 的类，在里面放了三个属性。第一行注释是一句玩笑话：“我们都是成年人了”，意思是大家自觉守规矩，没人拦你。后面的注释说的是：

- `self.name = "Alice"`：按约定是公开的。
- `self._age = 30`：前面有一条下划线，按约定算“私有”的。
- `self.__secret = "shhh"`：前面有两条下划线，这种写法叫“改名字”（name mangling），但它不是真正的私有。
- 最后几行：没有什么东西拦着你，不让你去访问 `_age`，甚至连 `__secret` 也能访问。`print(user._age)` 照样能用；`print(user._User__secret)` 也能用，原因就是上面说的“改名字”。

> **📖 名词解释**
> - **改名字（name mangling）**：在类的里面写的 `__secret`，Python 会自动把名字改成 `_User__secret`（一条下划线，加上类名）。名字换了，但只要知道新名字，照样能访问到，所以说它不是真正的私有。

```rust
// Rust —— 私有是由编译器强制的
pub struct User {
    pub name: String,      // 公开 —— 谁都能访问
    age: i32,              // 私有 —— 只有这个模块能访问
}

impl User {
    pub fn new(name: &str, age: i32) -> Self {
        User { name: name.to_string(), age }
    }

    pub fn age(&self) -> i32 {   // 公开的取值方法（getter）
        self.age
    }

    fn validate(&self) -> bool { // 私有方法
        self.age > 0
    }
}

// 在模块外面：
let user = User::new("Alice", 30);
println!("{}", user.name);        // ✅ 公开
// println!("{}", user.age);      // ❌ 编译错误：字段是私有的
println!("{}", user.age());       // ✅ 公开的方法（取值方法）
```

和 Python 那段比一比：同样是想把年龄藏起来，Python 只是贴了张便条，Rust 则是真的上了锁。注释里点出的要点是：`user.age` 是私有字段，从外面读它，编译器直接报错；想读年龄，要调用公开的方法 `user.age()`。

> **📖 名词解释**
> - **结构体（struct）、字段（field）、方法（method）**：结构体是自己定义的一种数据类型，字段是它里面的一个个格子，方法是写在它身上的函数。`User` 是结构体，`name` 和 `age` 是字段，`new`、`age`、`validate` 是方法。
> - **getter（取值方法）**：一个公开的小函数，专门用来读出某个私有字段的值。
> - **`impl User { ... }`**：这一段里写的是 `User` 的方法。

***

## crate 对比 PyPI 上的包 {#crates-vs-pypi-packages}

先打个比方。

> **💡 生活比喻**
> `Cargo.toml`（Rust 的）和 `pyproject.toml`（Python 的）像**购物清单**：上面写的是“我要什么、大概要哪个版本的”。`Cargo.lock`（Rust 的）和 `requirements.txt`（Python 的）像**购物小票**：上面记的是“实际拿到手的，到底是哪一个版本”。换一台电脑、换一个人，照着小票再买一遍，买到的东西就一模一样。
>
> 两边不一样的地方是：Python 里的小票要你自己动手打；Rust 里的小票由管家 Cargo 自动打好，不用你操心。
>
> 对应到程序里：商店是 crates.io（Rust 的）和 PyPI（Python 的）；购物清单是 `Cargo.toml` 和 `pyproject.toml`；小票是 `Cargo.lock` 和 `requirements.txt`。

### Python 的包（PyPI）

```bash
# Python
pip install requests           # Install from PyPI
pip install "requests>=2.28"   # Version constraint
pip freeze > requirements.txt  # Lock versions
pip install -r requirements.txt # Reproduce environment
```

这四行命令，注释说的是：

- `pip install requests`：从 PyPI 安装。
- `pip install "requests>=2.28"`：加上版本约束（version constraint，也就是对版本号的要求），要求版本不低于 2.28。
- `pip freeze > requirements.txt`：锁定版本，把现在装好的每个包和它的版本号写进 `requirements.txt`。
- `pip install -r requirements.txt`：照着这个文件重新装一遍，还原出原来的环境（装了哪些包、各是什么版本）。

### Rust 的 crate（crates.io）

```bash
# Rust
cargo add reqwest              # Install from crates.io (adds to Cargo.toml)
cargo add reqwest@0.12         # Version constraint
# Cargo.lock is auto-generated — no manual step
cargo build                    # Downloads and compiles dependencies
```

换成 Rust，注释说的是：

- `cargo add reqwest`：从 crates.io 安装，并且自动写进 `Cargo.toml`。
- `cargo add reqwest@0.12`：加上版本约束，这里是版本 0.12。
- `Cargo.lock` 是自动生成的，不用手动做任何一步。
- `cargo build`：下载依赖（dependency，也就是你的程序要用到的、别人写好的库）并编译它们。

### Cargo.toml 对比 pyproject.toml

```toml
# Rust — Cargo.toml
[package]
name = "my-project"
version = "0.1.0"
edition = "2021"

[dependencies]
serde = { version = "1.0", features = ["derive"] }  # With feature flags
reqwest = { version = "0.12", features = ["json"] }
tokio = { version = "1", features = ["full"] }
log = "0.4"

[dev-dependencies]
mockall = "0.13"
```

这是 Rust 的 `Cargo.toml`。第一行注释说明“这是 Rust 的 Cargo.toml”；`serde` 那一行旁边的注释是“带特性开关”。各段的意思是：

- `[package]`：登记项目自己。名字是 `my-project`，版本 `0.1.0`，用的是 `2021` 版的 Rust（edition）。
- `[dependencies]`：要用到的 crate 和各自的版本，一共四个：`serde`、`reqwest`、`tokio`、`log`。
- `features = [...]`：特性开关（feature flags）。一个 crate 里有些功能是可选的，写在这里才会编进来。
- `[dev-dependencies]`：只在开发和测试时才用到的 crate，这里是 `mockall`。

### Python 程序员必备的 crate {#essential-crates-for-python-developers}

| Python 库 | Rust crate | 用途 |
|---------------|------------|---------|
| `requests` | `reqwest` | HTTP 客户端 |
| `json`（标准库） | `serde_json` | 解析 JSON |
| `pydantic` | `serde` | 序列化 / 校验 |
| `pathlib` | `std::path`（标准库） | 处理文件路径 |
| `os` / `shutil` | `std::fs`（标准库） | 文件操作 |
| `re` | `regex` | 正则表达式 |
| `logging` | `tracing` / `log` | 日志 |
| `click` / `argparse` | `clap` | 解析命令行参数 |
| `asyncio` | `tokio` | 异步运行时 |
| `datetime` | `chrono` | 日期和时间 |
| `pytest` | 内置 + `rstest` | 测试 |
| `dataclasses` | `#[derive(...)]` | 数据结构 |
| `typing.Protocol` | trait | 结构化类型 |
| `subprocess` | `std::process`（标准库） | 运行外部命令 |
| `sqlite3` | `rusqlite` | SQLite |
| `sqlalchemy` | `diesel` / `sqlx` | ORM / SQL 工具包 |
| `fastapi` | `axum` / `actix-web` | Web 框架 |

> **📖 名词解释**（上面这张表里的词）
> - **标准库（stdlib）**：语言自带的库，不用另外安装。表里标着“标准库”的，就是标准库里的东西。
> - **HTTP 客户端**：替你向网站发请求、把回答拿回来的工具。
> - **JSON**：一种用文字表示数据的格式，程序之间传来传去的数据常用它。
> - **序列化 / 校验（validation）**：序列化是把东西打包成文字或字节，方便保存和运输；校验是检查数据合不合要求。
> - **正则表达式（regular expression）**：一种描述“文字长什么样”的式子，用来查找和匹配。
> - **日志（logging）**：程序运行时记下的流水账，出了问题可以翻着查。
> - **命令行（CLI）参数**：在命令行里运行程序时，跟在命令后面的那些词。
> - **异步运行时（async runtime）**：负责催单的服务台，不停地推动异步任务往前走。`asyncio` 是 Python 的，`tokio` 是 Rust 的。
> - **结构化类型（structural typing）**：只看一个类型“有没有需要的那些方法”，有就算数，不要求它声明“我实现了谁”。Python 的 `typing.Protocol` 写的就是这种约定。
> - **SQL / ORM**：数据库是专门存放和查找数据的地方；SQL 是跟数据库打交道用的语言；ORM 是一层翻译，让你用程序里的对象来读写数据库，不用自己写 SQL。
> - **Web 框架（framework）**：写网站后端程序时用的半成品骨架，常用功能都替你准备好了。
> - **`#[derive(...)]`**：让编译器替你自动写出一些重复代码的标记。表里拿它对应 Python 的 `dataclasses`。

***

## 工作区对比 monorepo

先打个比方。

> **💡 生活比喻**
> 一个大院里有三栋小房子。它们各家的户口是分开的，可整个大院共用一张进货清单和一张购物小票：谁买了什么、买的哪个版本，全院统一，不会出现这栋房子用的是这个版本、那栋房子用的是另一个版本的情况。
>
> Python 这边没有统一的大院管理办法，得另外请物业来管：poetry、uv、pants 这些工具各管各的，管法也不一样。
>
> 对应到程序里：大院是工作区（workspace），三栋小房子是三个 crate（`core`、`api`、`cli`），共用的进货清单是 `[workspace.dependencies]`，共用的购物小票是 `Cargo.lock`。

### Python 的 monorepo（常见做法）

```text
# Python monorepo (various approaches, no standard)
myproject/
├── pyproject.toml           # Root project
├── packages/
│   ├── core/
│   │   ├── pyproject.toml   # Each package has its own config
│   │   └── src/core/...
│   ├── api/
│   │   ├── pyproject.toml
│   │   └── src/api/...
│   └── cli/
│       ├── pyproject.toml
│       └── src/cli/...
# Tools: poetry workspaces, pip -e ., uv workspaces — no standard
```

这张图是 Python 的 monorepo 常见的文件夹结构。第一行注释说：Python 的 monorepo 有各种各样的做法，没有统一的标准。图的意思是：

- 最外层的 `myproject/` 里有一个 `pyproject.toml`，它是根项目（注释：Root project）。
- `packages/` 文件夹里放着三个小项目：`core`、`api`、`cli`。每个小项目都有自己的 `pyproject.toml`（注释说：每个包有它自己的配置），代码放在各自的 `src/` 文件夹里。
- 最后一行注释：可用的工具有 poetry workspaces、`pip -e .`、uv workspaces，没有标准。

### Rust 的工作区

```toml
# Rust — Cargo.toml at root
[workspace]
members = [
    "core",
    "api",
    "cli",
]

# Shared dependencies across workspace
[workspace.dependencies]
serde = { version = "1.0", features = ["derive"] }
tokio = { version = "1", features = ["full"] }
```

这是放在最外层的 `Cargo.toml`。两行注释的意思是：第一行说这是 Rust 的 `Cargo.toml`，放在根目录；`[workspace.dependencies]` 上面那行说，这一段是整个工作区共用的依赖。各段的意思是：

- `[workspace]` 里的 `members` 列出工作区里有哪几个 crate：`core`、`api`、`cli`。
- `[workspace.dependencies]` 是整个工作区共用的依赖清单：`serde` 和 `tokio` 在这里写一次就行。

```text
# Rust workspace structure — standardized, built into Cargo
myproject/
├── Cargo.toml               # Workspace root
├── Cargo.lock               # Single lock file for all crates
├── core/
│   ├── Cargo.toml            # [dependencies] serde.workspace = true
│   └── src/lib.rs
├── api/
│   ├── Cargo.toml
│   └── src/lib.rs
└── cli/
    ├── Cargo.toml
    └── src/main.rs
```

这张图是 Rust 工作区的文件夹结构。第一行注释说：Rust 的工作区是标准化的，Cargo 自带。图的意思是：

- 最外层的 `myproject/` 里有 `Cargo.toml`（工作区的根）和 `Cargo.lock`（所有 crate 共用的唯一一份锁定文件）。
- 三个成员 `core`、`api`、`cli` 各有自己的 `Cargo.toml` 和 `src/` 文件夹。`core` 和 `api` 里是 `lib.rs`，说明它们是库；`cli` 里是 `main.rs`，说明它是能运行的程序。
- `core/Cargo.toml` 那一行旁边的注释是它的写法示例：在自己的 `[dependencies]` 里写 `serde.workspace = true`，意思是“`serde` 用工作区共用清单里定好的那个版本”。

```bash
# Workspace commands
cargo build                  # Build everything
cargo test                   # Test everything
cargo build -p core          # Build just the core crate
cargo test -p api            # Test just the api crate
cargo clippy --all           # Lint everything
```

这五行是工作区里用的命令，注释说的是：

- `cargo build`：把所有的东西都编译出来。
- `cargo test`：把所有的测试都跑一遍。
- `cargo build -p core`：只编译 `core` 这一个 crate。
- `cargo test -p api`：只测试 `api` 这一个 crate。
- `cargo clippy --all`：给所有的 crate 都做一遍 lint（用工具自动挑出代码里不好的写法）。

> **关键洞察**：Rust 的工作区是“一等公民”，Cargo 自带这个功能。Python 的 monorepo 要靠第三方工具（poetry、uv、pants），这些工具的支持程度各不相同。在 Rust 的工作区里，所有的 crate 共用同一份 `Cargo.lock`，保证整个项目里依赖的版本是一致的。

> **📖 名词解释**
> - **一等公民（first-class）**：不是事后外挂的，而是工具本身正式支持的功能。
> - **第三方工具**：不是语言自带的，是别人另外做的工具。
> - **lint**：用工具自动检查代码里不好的写法。`cargo clippy` 是 Rust 里做这件事的工具。

---

## 练习

<details>
<summary><strong>🏋️ 练习：模块的可见性</strong>（点击展开）</summary>

**挑战**：下面是写好的模块结构。先猜一猜：哪几行能编译通过，哪几行不能？

```rust
mod kitchen {
    fn secret_recipe() -> &'static str { "42 spices" }
    pub fn menu() -> &'static str { "Today's special" }

    pub mod staff {
        pub fn cook() -> String {
            format!("Cooking with {}", super::secret_recipe())
        }
    }
}

fn main() {
    println!("{}", kitchen::menu());             // A 行
    println!("{}", kitchen::secret_recipe());     // B 行
    println!("{}", kitchen::staff::cook());       // C 行
}
```

<details>
<summary>🔑 参考答案</summary>

- **A 行**：✅ 能编译——`menu()` 是 `pub` 的。
- **B 行**：❌ 编译错误——`secret_recipe()` 在 `kitchen` 里是私有的。
- **C 行**：✅ 能编译——`staff::cook()` 是 `pub` 的，而且 `cook()` 可以通过 `super::` 访问 `secret_recipe()`（子模块可以访问父模块里的私有东西）。

打个比方，你就明白为什么 C 行可以了。

> **💡 生活比喻**
> 厨房（`kitchen`）里放着一张秘方（`secret_recipe`），那是厨房内部用的，不给外人看；菜单（`menu`）是贴在门口给客人看的。厨房里还有一间员工室（`staff`），厨师（`cook`）在里面干活。
>
> 站在厨房外面的顾客（`main`）只能看菜单，看不到秘方。可是员工室就在厨房里面：厨师走出员工室就到了厨房，当然能翻看秘方做菜。所以厨师能做菜，顾客却点不到秘方。
>
> 对应到程序里：`super` 的意思是“上一层模块”，`super::secret_recipe()` 就是“到厨房（上一层）去拿秘方”。

> **📖 名词解释**
> - **`&'static str`**：一段一直存在的文字（字符串），程序运行的整个期间都不会消失。`secret_recipe()` 和 `menu()` 交回来的就是这样的文字。
> - **`format!("Cooking with {}", ...)`**：把固定的一段文字和 `{}` 位置上的东西拼成一句新话。这里拼出来的是“Cooking with 42 spices”。

**关键要点**：在 Rust 里，子模块能看见父模块里私有的东西（有点像 Python 的 `_private` 约定，只是改由编译器强制执行）。外人看不见。Python 正好相反：`_private` 只是一个提示。

</details>
</details>

***
