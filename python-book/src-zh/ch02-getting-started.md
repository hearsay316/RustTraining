## 安装和配置 {#installation-and-setup}

> **你将学到什么：** 怎样安装 Rust 和它的工具链（toolchain）；Cargo 这个构建系统（build system）和 pip / Poetry 的对比；IDE 的设置；你的第一个 `Hello, world!` 程序；还有 Rust 必备的关键字（keyword），以及它们各自对应 Python 里的什么。
>
> **难度：** 🟢 入门

先打个比方。

> **💡 生活比喻**
> 开工之前，得先把工具备齐。用 Python，工具是**自己一件一件攒**起来的：装包用 `pip`，给项目单独建环境用 `venv`，跑测试用 `pytest`，整理代码格式用 `black`……它们出自不同的人，各有各的用法。用 Rust，工具是**一整套配好**的：装好 Rust，`cargo` 这位管家就跟着来了，下载依赖、编译、跑测试、生成文档，都是它的事。
>
> 对应到程序里：“一整套配好的工具”就是 Rust 的**工具链**，`cargo` 是其中的管家工具；一件一件攒起来的，是 Python 里各自独立的那些工具。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **工具链（toolchain）**：一套配套使用的工具，一件接一件，像链条一样一环扣一环。Rust 的工具链里有编译器 `rustc`、管家工具 `cargo` 等。
> - **构建系统（build system）**：负责把代码变成能运行的程序的那套工具。Cargo 就是 Rust 的构建系统。
> - **包管理器（package manager）**：帮你下载、安装别人写好的代码包的工具。Python 的是 `pip`，Rust 的是 `cargo`。
> - **IDE（集成开发环境，Integrated Development Environment）**：写代码用的软件，比如 VS Code，能提示、补全代码。
> - **关键字（keyword）**：语言里留作专门用途的词，比如 `let`、`fn`，你不能拿它们当变量名。

### 安装 Rust

```bash
# Install Rust via rustup (Linux/macOS/WSL)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Verify installation
rustc --version     # Rust compiler
cargo --version     # Build tool + package manager (like pip + setuptools combined)

# Update Rust
rustup update
```

这个代码块里的注释是英文（代码块不能改），在这里用中文说一遍：

- 第一条命令：通过 `rustup` 安装 Rust，适用于 Linux、macOS 和 WSL。`curl ... | sh` 的意思是：用 `curl`（命令行里下载文件的命令）把 `https://sh.rustup.rs` 上的安装脚本下载下来，交给 `sh`（运行脚本的命令）立刻运行。前面那串选项是对 `curl` 的要求：只走加密的 HTTPS 连接、不显示进度、出了错才提示。
- 接下来两条是“确认安装成功”：`rustc --version` 查看 Rust 编译器（`rustc`）的版本号；`cargo --version` 查看 `cargo` 的版本号。注释说，`cargo` 既是构建工具，又是包管理器，相当于 Python 的 `pip` 和 `setuptools` 合在一起。
- 最后一条 `rustup update`：更新 Rust。

> **📖 名词解释**
> - **`rustup`**：Rust 官方的安装工具。装 Rust、以后升级 Rust，都靠它。
> - **WSL（Windows Subsystem for Linux）**：Windows 里专门用来运行 Linux 环境的功能。
> - **`setuptools`**：Python 的一个打包工具。

### Rust 工具和 Python 工具对比

下表把两边的工具按用途一一对上。表里的词看不懂没关系，表后面有小词典。

| 用途 | Python | Rust |
|---------|--------|------|
| 运行语言的工具 | `python`（解释器） | `rustc`（编译器，很少直接调用） |
| 包管理器 | `pip` / `poetry` / `uv` | `cargo`（自带） |
| 项目配置 | `pyproject.toml` | `Cargo.toml` |
| 锁文件 | `poetry.lock` / `requirements.txt` | `Cargo.lock` |
| 虚拟环境 | `venv` / `conda` | 不需要（依赖按项目各管各的） |
| 格式化工具 | `black` / `ruff format` | `rustfmt`（自带：`cargo fmt`） |
| 代码检查工具 | `ruff` / `flake8` / `pylint` | `clippy`（自带：`cargo clippy`） |
| 类型检查器 | `mypy` / `pyright` | 内置在编译器里（永远开着） |
| 跑测试的工具 | `pytest` | `cargo test`（自带） |
| 生成文档 | `sphinx` / `mkdocs` | `cargo doc`（自带） |
| REPL | `python` / `ipython` | 没有（用 `cargo test` 或 Rust Playground） |

> **📖 名词解释**
> - **`poetry`、`uv`**：Python 的另外两个包管理工具。
> - **自带（built-in）**：装 Rust 的时候就已经跟着装好了，不用另外去装。
> - **配置文件**：写明“这个项目叫什么、要哪些依赖”的文件。
> - **锁文件（lock file）**：把“这次实际用的是哪几个版本”一五一十记下来的清单。照着它装，别处装出来的版本就和你的一样。
> - **虚拟环境（virtual environment）**：给每个项目单独准备的一个“小房间”，里面放这个项目专用的 Python 和库，免得和别的项目互相干扰。
> - **格式化工具（formatter）**：自动把代码的缩进、空格、换行整理成统一的样子。
> - **代码检查工具（linter）**：专门给你挑毛病的工具：哪里写法不规范、哪里可能出问题，它都指出来。
> - **类型检查器（type checker）**：检查“类型用得对不对”的工具。
> - **`sphinx`、`mkdocs`**：Python 的两个文档生成工具。
> - **REPL**：“输入一行、立刻执行一行”的交互方式：打一句代码，马上看到结果。

看这张表，能看出一个规律：Python 这边，每件事都有一个单独的工具，要自己挑、自己装；Rust 这边，大部分事都由 `cargo` 一个工具包了，而且装 Rust 的时候就一起装好了。有两处要留意：Rust 不需要虚拟环境，因为依赖本来就是每个项目各自一份的；Rust 也没有 REPL，想试一小段代码，就用 `cargo test`，或者用 Rust Playground（Rust 在线练习场）。

### 设置 IDE

先打个比方。

> **💡 生活比喻**
> IDE 像一位坐在你旁边的**助教**：你代码写到一半，他提醒你下一句可以写什么（补全），在每个变量旁边小声告诉你“这是整数”（类型提示）。`cargo clippy` 则像一位**批改作业的老师**：他不光看字迹工不工整（风格），还会指出你真正算错的地方（正确性）。

**VS Code**（推荐）：

```text
Extensions to install:
- rust-analyzer        ← Essential: IDE features, type hints, completions
- Even Better TOML     ← Syntax highlighting for Cargo.toml
- CodeLLDB             ← Debugger support

# Python equivalent mapping:
# rust-analyzer ≈ Pylance (but with 100% type coverage, always)
# cargo clippy  ≈ ruff (but checks correctness, not just style)
```

这个框是 VS Code 里要装的扩展清单，用中文说一遍：

- `rust-analyzer`：必装。它提供 IDE 的各种功能、类型提示和自动补全。
- `Even Better TOML`：给 `Cargo.toml` 提供语法高亮。
- `CodeLLDB`：提供调试器的支持。

框里最后还有两行和 Python 的对照（`≈` 是“大致相当于”的意思）：

- `rust-analyzer` ≈ Pylance，但类型覆盖是 100%，而且永远如此。
- `cargo clippy` ≈ `ruff`，但它检查的是正确性，不只是风格。

> **📖 名词解释**
> - **VS Code**：一款写代码用的软件。
> - **扩展（extension）**：给软件加上新功能的插件。
> - **类型提示（type hint）**：编辑器在变量旁边用小字标出它的类型，比如“这是整数”。
> - **自动补全（completion）**：你打出开头，编辑器帮你把剩下的名字补全。
> - **语法高亮（syntax highlighting）**：把代码或配置文件里不同种类的字涂上不同颜色，方便看。
> - **TOML**：一种写配置文件的格式。`Cargo.toml` 和 Python 的 `pyproject.toml` 用的都是它。
> - **调试（debug）和调试器（debugger）**：调试是排查程序里的问题；调试器是帮你一步一步运行程序、随时查看每个变量里装着什么的工具。LLDB 是一个调试器，CodeLLDB 这个扩展让 VS Code 能用它。
> - **Pylance**：VS Code 里给 Python 用的语言支持扩展，扮演的角色和 `rust-analyzer` 一样。

***

## 你的第一个 Rust 程序 {#your-first-rust-program}

先打个比方。

> **💡 生活比喻**
> Python 像照着菜谱**现做现吃**：程序一跑，解释器读一行、做一行，菜谱里写错的地方，往往要做到那一步才发现——这叫“运行时才报错”。Rust 像开火之前**先把整本菜谱从头到尾检查一遍**：写错了材料、用错了工具，这时就挑出来，检查通过才开火——这叫“编译期就报错”。所以 Rust 的程序要先编译、再运行，Python 的程序可以直接运行。

### Python 版的 Hello World

```python
# hello.py — just run it
print("Hello, World!")

# Run:
# python hello.py
```

Python 这边只有一行代码：`print("Hello, World!")`，把 `Hello, World!` 打印出来。文件名叫 `hello.py`，直接运行就行，命令是 `python hello.py`。

### Rust 版的 Hello World

```rust
// src/main.rs —— 必须先编译
fn main() {
    println!("Hello, World!");   // println! 是一个宏（注意那个 !）
}

// 构建并运行：
// cargo run
```

Rust 这边的文件放在 `src` 文件夹里，叫 `main.rs`。注释说它“必须先编译”：Rust 的程序不能像 Python 那样直接运行，要先编译，再运行。`cargo run` 这条命令把这两步合在一起做了：先构建，再运行。

代码里有两处要留意：

- `fn main() { ... }` 是程序的入口：程序从这里开始跑。
- `println!` 不是一个普通函数，而是一个**宏（macro）**：会写代码的代码，像印章：编译之前替你盖出一模一样的一段代码。名字后面那个 `!` 就是在说“我是宏”，不能省。

> **📖 名词解释**
> - **构建（build）**：把代码变成能运行的程序这一整套步骤，编译是其中一步。
> - **入口（entry point）**：程序开始运行的地方。

### Python 程序员要留意的几个关键区别

```text
Python:                              Rust:
─────────                            ─────
- No main() needed                   - fn main() is the entry point
- Indentation = blocks               - Curly braces {} = blocks
- print() is a function              - println!() is a macro (the ! matters)
- No semicolons                      - Semicolons end statements
- No type declarations               - Types inferred but always known
- Interpreted (run directly)         - Compiled (cargo build, then run)
- Errors at runtime                  - Most errors at compile time
```

这个框里是七组对照，左边是 Python，右边是 Rust，用中文说一遍：

- Python 不需要 `main()`；Rust 的入口是 `fn main()`。
- Python 用缩进表示代码块；Rust 用花括号 `{}` 表示代码块。
- Python 的 `print()` 是函数；Rust 的 `println!()` 是宏（那个 `!` 很要紧）。
- Python 不用分号；Rust 用分号结束一条语句。
- Python 不写类型声明；Rust 的类型是推断出来的，但任何时候都是确定的。
- Python 是解释执行的（直接运行）；Rust 是编译执行的（先 `cargo build`，再运行）。
- Python 的错误在运行时出现；Rust 的大部分错误在编译期出现。

> **📖 名词解释**
> - **代码块（block）**：连在一起、当作一整段来执行的一段代码。Python 靠缩进（行首往里缩几格）来划分代码块，Rust 靠一对花括号。
> - **语句（statement）**：让程序做一件事的一行代码。Rust 里一条语句用分号 `;` 结尾。
> - **类型推断（type inference）**：你没写类型，编译器根据你给的值自己判断出来。判断出来以后，类型就是确定的，不会再变。

### 创建你的第一个项目

先打个比方。

> **💡 生活比喻**
> Python 给每个项目准备一间**单独的小工作间**（虚拟环境）：这个项目要用的工具和材料都放在这间屋里，免得和别的项目混在一起。进这间屋之前，还得先“开门”（激活）。Rust 不用这么麻烦：每个项目要用的材料（依赖）本来就放在这个项目自己的文件夹里，不需要单独的工作间，也就不用开门。

```bash
# Python                              # Rust
mkdir myproject                        cargo new myproject
cd myproject                           cd myproject
python -m venv .venv                   # No virtual env needed
source .venv/bin/activate              # No activation needed
# Create files manually               # src/main.rs already created

# Python project structure:            Rust project structure:
# myproject/                           myproject/
# ├── pyproject.toml                   ├── Cargo.toml        (like pyproject.toml)
# ├── src/                             ├── src/
# │   └── myproject/                   │   └── main.rs       (entry point)
# │       ├── __init__.py              └── (no __init__.py needed)
# │       └── main.py
# └── tests/
#     └── test_main.py
```

这个代码块分成左右两栏，左栏是 Python 的做法，右栏是 Rust 的做法。上面的命令，用中文说一遍：

- Python：`mkdir myproject` 新建一个叫 `myproject` 的文件夹；`cd myproject` 进入这个文件夹；`python -m venv .venv` 建一个虚拟环境；`source .venv/bin/activate` 激活它；剩下的文件要自己手工创建。
- Rust：`cargo new myproject` 一条命令就把项目建好了；`cd myproject` 进入这个文件夹。注释写着：不需要虚拟环境，不需要激活，`src/main.rs` 已经替你创建好了。

下半部分是两种项目的目录结构。带 `├──`、`└──` 的那些行是画“文件夹树”用的线条，用中文说一遍：

- Python 项目 `myproject/` 里：有 `pyproject.toml`；有 `src/` 文件夹，它里面有 `myproject/` 文件夹，再往里是 `__init__.py` 和 `main.py`；还有 `tests/` 文件夹，里面有 `test_main.py`。
- Rust 项目 `myproject/` 里：有 `Cargo.toml`（注释说它类似 `pyproject.toml`）；有 `src/` 文件夹，里面有 `main.rs`（注释说它是入口）；不需要 `__init__.py`。

```mermaid
graph LR
    subgraph Python ["Python 项目"]
        PP["pyproject.toml"] --- PS["src/"]
        PS --- PM["myproject/"]
        PM --- PI["__init__.py"]
        PM --- PMN["main.py"]
        PP --- PT["tests/"]
    end
    subgraph Rust ["Rust 项目"]
        RC["Cargo.toml"] --- RS["src/"]
        RS --- RM["main.rs"]
        RC --- RTG["target/（自动生成的）"]
    end
    Python ~~~ Rust
    style Python fill:#ffeeba
    style Rust fill:#d4edda
```

这张图并排画了两种项目的样子：淡黄色的方框是 Python 项目，淡绿色的方框是 Rust 项目。Python 项目里，`pyproject.toml` 连着 `src/` 和 `tests/`，`src/` 连着 `myproject/`，里面是 `__init__.py` 和 `main.py`。Rust 项目里，`Cargo.toml` 连着 `src/`（里面是 `main.rs`），还连着一个自动生成的 `target/` 文件夹。

> **关键区别**：Rust 的项目更简单——不需要 `__init__.py`，不需要虚拟环境，也不会有“到底用 `setup.py`、`setup.cfg` 还是 `pyproject.toml`”这种让人犯迷糊的事。只要一个 `Cargo.toml`，加上 `src/` 文件夹。

> **📖 名词解释**
> - **`mkdir`、`cd`**：命令行里的两个命令。`mkdir` 新建文件夹，`cd` 进入某个文件夹。
> - **`python -m venv .venv`**：在当前文件夹里建一个虚拟环境，把它放在名叫 `.venv` 的文件夹里。
> - **激活（activate）**：开始使用某个虚拟环境。`source .venv/bin/activate` 这条命令就是做这件事，相当于“走进那间小工作间”。
> - **`cargo new`**：让 `cargo` 按固定的样子新建一个项目：建好文件夹，写好 `Cargo.toml`，放好 `src/main.rs`。
> - **目录结构**：一个项目的文件夹里有哪些文件和子文件夹。
> - **`target/`**：`cargo` 自动生成的文件夹，编译出来的东西都放在里面。
> - **`__init__.py`**：Python 文件夹里一个特殊的文件，用来告诉 Python“这个文件夹是一个包”（package，一组放在一起、可以导入来用的模块）。
> - **`setup.py`、`setup.cfg`**：Python 里老式的两种项目配置文件。它们和 `pyproject.toml` 都能写项目的配置，所以容易搞不清该用哪个。

***

## Cargo 与 pip/Poetry 对比 {#cargo-vs-pippoetry}

### 项目配置

```toml
# Python — pyproject.toml
[project]
name = "myproject"
version = "0.1.0"
requires-python = ">=3.10"
dependencies = [
    "requests>=2.28",
    "pydantic>=2.0",
]

[project.optional-dependencies]
dev = ["pytest", "ruff", "mypy"]
```

这是 Python 的 `pyproject.toml`，用中文说一遍：

- `[project]` 这一段写项目本身：名字（`name`）是 `myproject`；版本（`version`）是 `0.1.0`；要求的 Python 版本（`requires-python`）是 `>=3.10`，也就是 3.10 或更新；依赖（`dependencies`）有两个：`requests>=2.28` 和 `pydantic>=2.0`。
- `[project.optional-dependencies]` 这一段写“可选的依赖”：`dev` 这一组是开发时才用的，有 `pytest`、`ruff`、`mypy`。

```toml
# Rust — Cargo.toml
[package]
name = "myproject"
version = "0.1.0"
edition = "2021"          # Rust edition (like Python version)

[dependencies]
reqwest = "0.12"          # HTTP client (like requests)
serde = { version = "1.0", features = ["derive"] }  # Serialization (like pydantic)

[dev-dependencies]
# Test dependencies — only compiled for `cargo test`
# (No separate test config needed — `cargo test` is built in)
```

这是 Rust 的 `Cargo.toml`，用中文说一遍：

- `[package]` 这一段写这个包本身：名字是 `myproject`，版本是 `0.1.0`，`edition` 是 `"2021"`。注释说，Rust 的 edition 有点像 Python 的版本号。
- `[dependencies]` 这一段是依赖：`reqwest = "0.12"` 是一个 HTTP 客户端（类似 Python 的 `requests`）；`serde = { version = "1.0", features = ["derive"] }` 用来做序列化（类似 `pydantic`）。
- `[dev-dependencies]` 这一段是测试用的依赖，只在 `cargo test` 时才编译。注释还说：不需要单独的测试配置，`cargo test` 是自带的。

> **📖 名词解释**
> - **edition**：Rust 语言的“版本期”。Rust 每隔几年推出新的一期，每一期在写法上有些小改动；在 `Cargo.toml` 里写明用哪一期，编译器就按那一期的规矩来。`"2021"` 是其中一期。
> - **HTTP 客户端**：程序里用来向网站发请求、拿回数据的部分。Python 的 `requests` 库就是干这个的，Rust 这边常用的是 `reqwest`。
> - **`pydantic` 和 `serde`**：`pydantic` 是 Python 里检查数据对不对的库；`serde` 是 Rust 里做序列化的库（序列化：把东西打包成文字或字节，拆包还原叫反序列化）。
> - **`features = ["derive"]`**：给 `serde` 打开一个叫 `derive`（派生）的附加功能：让编译器自动帮你写好打包、拆包要用的那段固定套路的代码。
> - **`[dev-dependencies]`**：只在开发和测试时才用的依赖，相当于 Python 那边的可选依赖 `dev` 那一组。

### 常用的 Cargo 命令

```bash
# Python equivalent                # Rust
pip install requests               cargo add reqwest
pip install -r requirements.txt    cargo build           # auto-installs deps
pip install -e .                   cargo build            # always "editable"
python -m pytest                   cargo test
python -m mypy .                   # Built into compiler — always runs
ruff check .                       cargo clippy
ruff format .                      cargo fmt
python main.py                     cargo run
python -c "..."                    # No equivalent — use cargo run or tests

# Rust-specific:
cargo new myproject                # Create new project
cargo build --release              # Optimized build (10-100x faster than debug)
cargo doc --open                   # Generate and browse API docs
cargo update                       # Update deps (like pip install --upgrade)
```

这个代码块前半部分左边是 Python 的命令，右边是对应的 Rust 命令，用中文说一遍：

- `pip install requests` 对应 `cargo add reqwest`：把一个依赖加进项目。
- `pip install -r requirements.txt` 对应 `cargo build`（注释：自动安装依赖）。
- `pip install -e .` 对应 `cargo build`（注释：永远是“可编辑的”）。
- `python -m pytest` 对应 `cargo test`。
- `python -m mypy .` 没有单独的对应命令，注释写的是“内置在编译器里——每次都会跑”。
- `ruff check .` 对应 `cargo clippy`。
- `ruff format .` 对应 `cargo fmt`。
- `python main.py` 对应 `cargo run`。
- `python -c "..."` 没有对应的东西，注释说：用 `cargo run`，或者用测试。

后半部分标注着“Rust 特有的”，是 Python 那边没有的四个命令：

- `cargo new myproject`：新建一个项目。
- `cargo build --release`：优化过的构建。注释说，它比 debug 版快 10 到 100 倍。
- `cargo doc --open`：生成 API 文档，并且打开来浏览。
- `cargo update`：更新依赖（类似 `pip install --upgrade`）。

> **📖 名词解释**
> - **可编辑安装（editable install）**：`pip install -e .` 里的 `.` 表示“当前这个文件夹里的项目”，`-e` 表示装的是一条“指路牌”，而不是复制一份：你改了源码，立刻生效，不用重新安装。
> - **debug 版和 release 版**：平时 `cargo build` 编出来的是 debug（调试）版，编译快、方便查错，但跑得慢；加上 `--release` 编出来的是 release（发布）版，编译器多花功夫做优化，跑得快得多。
> - **API 文档**：说明一个项目里每个类型、每个函数怎么用的“说明书”。`cargo doc` 能照着代码自动生成它。

***

## Python 程序员必备的 Rust 关键字

这一节把 Rust 最要紧的关键字挑出来，按用途分成五组，每组都配上 Python 里的对应写法。注释里夹着的 Python 代码（比如 `// class Point:`）是给你对照用的。

### 变量和可变性方面的关键字

先打个比方。

> **💡 生活比喻**
> 把变量想成一个**贴着名字的储物盒**。`let` 是“拿出一个盒子，贴上名字，放好东西”，而且盒子默认是**封着口**的，里面的东西换不了。想要能换，就得在拿出盒子的同时说明一句“这个盒子可以打开”，也就是写上 `mut`。`const` 像**印在说明书封面上的数**：编译之前就定死，谁也改不了。`static` 像**挂在公共墙上的告示牌**：整个程序都看得到它。
>
> 对应到程序里：盒子是变量；封着口的是不可变变量；写着 `mut` 的是可变变量；印死的数是常量 `const`；公共墙上的告示牌是全局变量 `static`。

```rust
// let —— 声明一个变量（有点像 Python 的赋值，但默认是不可变的）
let name = "Alice";          // Python：name = "Alice"（但是可变的）
// name = "Bob";             // ❌ 编译错误！默认不可变

// mut —— 主动选择“可变”
let mut count = 0;           // Python：count = 0（在 Python 里永远可变）
count += 1;                  // ✅ 因为写了 `mut`，所以允许

// const —— 编译期就定下来的常量（有点像 Python 里用全大写名字的惯例，但这里是强制的）
const MAX_SIZE: usize = 1024;   // Python：MAX_SIZE = 1024（只是惯例）

// static —— 全局变量（要少用；Python 里有模块级的全局变量）
static VERSION: &str = "1.0";
```

> **📖 名词解释**
> - **常量（constant）**：一旦定下来就不许再改的值。`const` 是 Rust 里声明常量的写法。
> - **惯例（convention）**：大家习惯这么写、但没有人强制的做法。
> - **全局变量（global variable）**：整个程序都能看到的变量。注释提醒：要少用。Python 里最接近的是模块级的全局变量（写在 `.py` 文件最外层、整个文件都能用的变量）。
> - **`usize`**：Rust 的一种整数类型，用来表示大小和长度，不含负数。

### 所有权和借用方面的关键字

先打个比方。

> **💡 生活比喻**
> 把一个值想成**一本书**。在 Python 里，`s2 = s1` 只是给 `s2` 抄一张“书在这儿”的便条，两个人指的都是同一本书。在 Rust 里，`let s2 = s1;` 是把书**整个送**给 `s2`：书一到 `s2` 手上，`s1` 手里就空了，再用 `s1` 就会出错——这就是**移动**（move）。不想送，只想看看，可以**借**：`&` 是借来看看，不能在上面写字；`&mut` 是借来要改的。看的人可以同时有很多个，但借去改的，同一时刻只能有一个人。
>
> 对应到程序里：书是值；便条和“借”是引用；把书送人是移动所有权；借来看看是只读借用 `&`；借去改是可变借用 `&mut`。

```rust
// 这些在 Python 里没有对应的东西 —— 它们是 Rust 特有的概念

// & —— 借用（只读的引用）
fn print_name(name: &str) { }    // Python：def print_name(name: str) —— 但 Python 传的永远是引用

// &mut —— 可变借用
fn append(list: &mut Vec<i32>) { }  // Python：def append(lst: list) —— 在 Python 里永远可变

// move —— 转移所有权（在 Rust 里会悄悄发生，在 Python 里从来不会）
let s1 = String::from("hello");
let s2 = s1;    // s1 被“移动”给了 s2 —— s1 从此不能再用
// println!("{}", s1);  // ❌ 编译错误：值已经被移走
```

前两个函数的函数体是空的，用来看参数的写法：`name: &str` 表示只借来用用这段文字、不改它；`list: &mut Vec<i32>` 表示借来这个列表是要改它的。

> **📖 名词解释**
> - **所有权（ownership）**：每个值都有唯一的主人；主人把它交出去（移动）以后，自己就不能再用了。
> - **借用（borrow）**：向主人借来用一用。很多人可以同时只读借用，但同一时刻只能有一个人可写借用。
> - **`String::from("...")`**：用一段文字造出一个 `String`，也就是自己拥有一段文字的类型。

### 定义类型用的关键字

先打个比方。

> **💡 生活比喻**
> `struct` 像一张**空表格的表头**：规定每一行要填哪几栏。`Point` 这张表只有两栏，`x` 和 `y`。`impl` 是这张表格附带的“使用说明”，写明这种数据会做哪些动作，比如 `distance`（算距离）。`enum` 是“多选一”的盒子：一个 `Shape` 要么是 `Circle`，要么是 `Rectangle`，而且每个格子里可以装着不同的数据。`trait` 是一张**能力清单**：清单上写着 `draw`，就是说“照这张清单做的类型，都得会画”。`type` 是给类型起的**绰号**：`UserId` 其实就是 `i64`，只是换了个更贴切的名字。

```rust
// struct —— 有点像 Python 的 dataclass 或 NamedTuple
struct Point {               // @dataclass
    x: f64,                  // class Point:
    y: f64,                  //     x: float
}                            //     y: float

// enum —— 有点像 Python 的 enum，但要强大得多（能装数据）
enum Shape {                 // Python 里没有直接对应的东西
    Circle(f64),             // 每个变体可以装不同的数据
    Rectangle(f64, f64),
}

// impl —— 给一个类型挂上方法（就像在 class 里定义方法）
impl Point {                 // class Point:
    fn distance(&self) -> f64 {  //     def distance(self) -> float:
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

// trait —— 有点像 Python 的 ABC 或 Protocol（PEP 544）
trait Drawable {             // class Drawable(Protocol):
    fn draw(&self);          //     def draw(self) -> None: ...
}

// type —— 类型别名（有点像 Python 的 TypeAlias）
type UserId = i64;           // UserId = int  （或者 TypeAlias）
```

> **📖 名词解释**
> - **结构体（struct）**：自己定义的一种数据类型，把几个相关的数据打包在一起。
> - **字段（field）**：一个类型里面装的一项数据。`Point` 有两个字段：`x` 和 `y`。
> - **dataclass**：Python 里一种省事的类写法：在类的前面写上 `@dataclass`，Python 就自动帮你生成初始化等代码。
> - **NamedTuple（具名元组）**：Python 里的元组（tuple，把几个值按顺序捆成一份），只不过每个位置都有名字，可以按名字取。
> - **`&self`**：方法括号里的 `&self`，表示“我只借来看看自己，不改”。
> - **ABC**：Python 的“抽象基类”（Abstract Base Class），一种用来规定“子类必须有哪些方法”的类。
> - **Protocol（协议）和 PEP 544**：Python 里一种正式写下来的“能力清单”。PEP 是 Python 的改进提案，544 号提案讲的就是它。
> - **类型别名（type alias）**：给一个类型另起一个名字。写了 `type UserId = i64;`，`UserId` 就是 `i64`。
> - **`f64`**：64 位的浮点数，也就是带小数点的数。

### 控制流方面的关键字

先打个比方。

> **💡 生活比喻**
> `match` 像邮局里一排**分拣窗口**，每个窗口前面写着“我收什么样的件”：一个写着“收 1 号”，一个写着“收 2 号或 3 号”，最后一个写着“其余的都归我”（这就是 `_`）。规矩是：不管来什么样的件，都得有窗口收，一种漏了都不行——这就是注释里说的“穷尽”。`if let` 和 `while let` 像拆包裹：先看里面有没有东西，有才拆开拿出来处理。`if let` 只看一次；`while let` 是只要包裹里还有，就一直拿。

```rust
// match —— 穷尽的模式匹配（有点像 Python 3.10 以后的 match，但这里是强制的）
match value {
    1 => println!("one"),
    2 | 3 => println!("two or three"),
    _ => println!("other"),          // _ = 通配符（像 Python 的 case _:)
}

// if let —— 拆开取值 + 条件判断（Python 里意思相近的写法：if (m := regex.match(s)):)
if let Some(x) = optional_value {
    println!("{}", x);
}

// loop —— 无限循环（像 while True:）
loop {
    break;  // 必须用 break 才能跳出去
}

// for —— 迭代（像 Python 的 for，但更常需要写 .iter()）
for item in collection.iter() {      // for item in collection:
    println!("{}", item);
}

// while let —— 带拆开取值的循环
while let Some(item) = stack.pop() {
    process(item);
}
```

这段代码里有三处值得留意：

- `match` 是强制的：像例子里这样拿一个数来匹配，最后就得有 `_` 这样的分支兜底，否则编译不过。
- `loop` 不会自己停，里面必须写 `break`，否则永远转下去。
- `for` 后面写的 `collection.iter()`，是在启动迭代器这条“传送带”。

> **📖 名词解释**
> - **通配符（wildcard）**：`_`，能和任何值对上的“样子”，写在最后兜底。
> - **解构（destructuring）**：注释里说的“拆开取值”：把打包在一起的值一次拆开，分别交给几个变量。
> - **`:=`（海象操作符）**：Python 里“赋值的同时就用上这个值”的写法。`if (m := regex.match(s)):` 的意思是：先算出 `regex.match(s)`，把结果存进 `m`，再看它算不算真。
> - **`Some(x)` 和 `None`**：盒子里可能有，也可能没有：`Some(x)` 是“有，东西叫 `x`”；`None` 是“没有”。
> - **`stack.pop()`**：`stack` 是一个栈（stack），像一摞盘子，只能从最上面拿；`pop()` 就是从最上面拿走一个。

### 可见性方面的关键字

先打个比方。

> **💡 生活比喻**
> 一个模块像教室里的**一排储物柜**。什么都不写，东西就锁在自己的柜子里，只有本模块里的人能用。写上 `pub`，等于把东西**贴到学校的公告栏**上，谁都能看、都能用。写上 `pub(crate)`，是只贴在**本班（本 crate）的墙报**上：本班的人都看得到，别的班不行。
>
> 对应到程序里：储物柜是模块；锁在柜子里是私有；贴到公告栏是 `pub`（公开）；只贴在本班墙报上是 `pub(crate)`。

```rust
// pub —— 公开的（Python 里没有真正的私有，只靠下划线开头的习惯写法）
pub fn greet() { }           // def greet():  —— 在 Python 里一切都是“公开的”

// pub(crate) —— 只在本 crate 内部可见
pub(crate) fn internal() { } // def _internal():  —— 单下划线的习惯写法

// （不写关键字）—— 只在本模块内私有
fn private_helper() { }      // def __private():  —— 双下划线的名称修饰

// 在 Python 里，“私有”只是君子协定。
// 在 Rust 里，“私有”由编译器强制执行。
```

> **📖 名词解释**
> - **可见性（visibility）**：一样东西“谁能看得到、谁能用”。公开（public）是谁都能用；私有（private）是只有内部能用。
> - **君子协定**：只是大家说好要守的规矩，没有人真的强制。
> - **名称修饰（name mangling）**：Python 对双下划线开头的名字做的一点小改动：把它改成带着类名的另一个名字，这样外面就不容易直接碰到它。

---

## 练习

<details>
<summary><strong>🏋️ 练习：第一个 Rust 程序</strong>（点击展开）</summary>

**挑战**：新建一个 Rust 项目，写一个程序，要求如下：

1. 声明一个变量 `name`，装着你的名字（类型是 `&str`）
2. 声明一个可变变量 `count`，从 0 开始
3. 用一个 `for` 循环，从 `1..=5` 里一个一个取数，每取一次就让 `count` 加 1，并打印 `"Hello, {name}! (count: {count})"`
4. 循环结束以后，用一个 `match` 表达式打印 `count` 是偶数还是奇数

<details>
<summary>🔑 参考答案</summary>

```bash
cargo new hello_rust && cd hello_rust
```

第一条命令做两件事：`cargo new hello_rust` 新建一个叫 `hello_rust` 的项目；`&&` 的意思是“前一条成功了，再接着做后一条”，后一条是 `cd hello_rust`，进入这个项目的文件夹。

```rust
// src/main.rs
fn main() {
    let name = "Pythonista";
    let mut count = 0u32;

    for _ in 1..=5 {
        count += 1;
        println!("Hello, {name}! (count: {count})");
    }

    let parity = match count % 2 {
        0 => "even",
        _ => "odd",
    };
    println!("Final count {count} is {parity}");
}
```

参考答案的文件是 `src/main.rs`，逐段看：

- `let name = "Pythonista";`：变量 `name` 装着一段文字，类型是 `&str`。Pythonista 的意思是“Python 爱好者”。
- `let mut count = 0u32;`：可变变量 `count`，从 0 开始。`0u32` 是“类型是 `u32` 的 0”的写法，也就是把类型写在数字后面。
- `for _ in 1..=5 { ... }`：循环 5 轮。这里的 `_` 表示“循环变量我用不着，不用给它起名”。每一轮把 `count` 加 1，再打印一行。
- `let parity = match count % 2 { ... };`：`count % 2` 是 `count` 除以 2 的余数。余数是 `0`，`match` 就给出 `"even"`（偶数）；其余情况给出 `"odd"`（奇数）。整个 `match` 给出的值存进 `parity`（parity 是“奇偶性”的意思）。这就是“`match` 是一个表达式，会给出一个值”的意思。

所以这个程序运行以后，会打印五行 `Hello, Pythonista! (count: 1)` 到 `(count: 5)`，最后一句是 `Final count 5 is odd`。

**关键要点**：

- `let` 默认是不可变的（要改 `count`，得写上 `mut`）
- `1..=5` 是两端都包括的范围（相当于 Python 的 `range(1, 6)`）
- `match` 是一个表达式，会给出一个值
- 没有 `self`，也没有 `if __name__ == "__main__"`——只要一个 `fn main()`

> **📖 名词解释**
> - **`u32`**：一种 32 位的整数类型，不含负数。
> - **`if __name__ == "__main__"`**：Python 里常见的一种写法，意思是“只有直接运行这个文件时，才执行下面这些代码”。Rust 用不着它：程序总是从 `fn main()` 开始。

</details>
</details>

***
