## C# 开发者必备的 Rust 工具 {#essential-rust-tooling-for-c-developers}

> **你将学到什么：** Rust 的各种开发工具，分别对应 C# 里的哪个工具——Clippy（相当于 Roslyn 分析器）、rustfmt（相当于 `dotnet format`）、`cargo doc`（相当于 XML 文档注释）、cargo watch（相当于 `dotnet watch`），还有推荐的 VS Code 扩展。
>
> **难度：** 🟢 入门

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **代码检查**（lint）：一个挑毛病的工具。它读你的代码，指出写得不好或者不合习惯的地方，但不改动程序运行的结果。
> - **扩展**（extension）：也叫插件（plug-in），给软件添上新功能的小程序（第 2 章讲过）。

### 工具对照表

先打个比方。

> **💡 生活比喻**
> 换到 Rust 的厨房做菜，先得有一张“新旧工具对照单”：原来用的削皮刀，在这里叫什么、放在哪个抽屉、要不要另外买。有了单子，就不用从头摸索。
>
> 对应到程序里：这张单子就是下面的表，四栏依次是 C# 里你用的工具、Rust 里对应的工具、怎样安装、用途。

| C# 工具 | Rust 里对应的工具 | 怎样安装 | 用途 |
|---------|----------------|---------|---------|
| Roslyn 分析器（Roslyn analyzers） | **Clippy** | `rustup component add clippy` | 代码检查（lint）+ 风格建议 |
| `dotnet format` | **rustfmt** | `rustup component add rustfmt` | 自动格式化 |
| XML 文档注释 | **`cargo doc`** | 自带，不用另装 | 生成 HTML 文档 |
| OmniSharp / Roslyn | **rust-analyzer** | VS Code 扩展 | IDE 支持 |
| `dotnet watch` | **cargo-watch** | `cargo install cargo-watch` | 一保存文件就自动重新编译 |
| — | **cargo-expand** | `cargo install cargo-expand` | 查看宏展开后的代码 |
| `dotnet audit` | **cargo-audit** | `cargo install cargo-audit` | 扫描安全漏洞 |

安装方式有三种：`rustup component add ...` 是用 Rust 的安装工具 `rustup`（第 2 章讲过）添加官方“组件”；`cargo install ...` 是让 Cargo 把不是自带的工具下载并安装到你的电脑上；`cargo doc` 是 Cargo 本来就有的命令，不用另装。另外，cargo-expand 那一行的 C# 一栏是“—”，意思是 C# 里没有对应的工具；Roslyn 分析器是 C# 的代码检查器，OmniSharp / Roslyn 是让编辑器“看懂” C# 代码的工具，作用和 rust-analyzer 相同。

### Clippy：你的自动代码审查员

先打个比方。

> **💡 生活比喻**
> 写作文时，要是有一位老师坐在旁边，你每写一句他就看一句：“这个词重复了”“这句可以缩短”，还告诉你怎么改，你就能边写边改。请别人读代码、挑毛病，叫**代码审查**（code review）。Clippy 就是这样一位不知疲倦的审查员：一条命令，就把整份代码里的几百种坏写法都指出来。C# 里做这件事的是 Roslyn 分析器。

```bash
# Run Clippy on your project
cargo clippy

# Treat warnings as errors (CI/CD)
cargo clippy -- -D warnings

# Auto-fix suggestions
cargo clippy --fix
```

注释是英文（这种代码块不能改），这里用中文说一遍：

- `cargo clippy`：对你的项目运行 Clippy。
- `cargo clippy -- -D warnings`：把警告当作错误处理，也就是有警告就不让通过。注释说这是给 CI/CD 用的。CI/CD（持续集成 / 持续部署）是指：代码一交上去，就让机器自动帮你编译、测试、发布的流水线。
- `cargo clippy --fix`：自动修改，能由工具动手改的建议，它替你改掉。

```rust
// Clippy 能查出几百种“别这样做”的坏写法（anti-pattern）：

// Clippy 提建议之前：
if x == true { }           // 警告：拿布尔值和 true 做相等比较
let _ = vec.len() == 0;    // 警告：应该改用 .is_empty()
for i in 0..vec.len() { }  // 警告：应该改用 .iter().enumerate()

// 按 Clippy 的建议改过之后：
if x { }
let _ = vec.is_empty();
for (i, item) in vec.iter().enumerate() { }
```

改过以后的写法更短、意思更直接：`x` 本来就是 `true` 或者 `false`，不用再和 `true` 比较一次；问“列表（`vec`）是不是空的”，直接问 `.is_empty()` 更清楚；`.iter().enumerate()` 能一次同时拿到“第几个”（`i`）和“那个元素”（`item`）。

### rustfmt：统一的代码格式

先打个比方。

> **💡 生活比喻**
> 全班交作文，老师要求格式统一：开头空几格，一行写多长，人人都一样，谁写的都一眼能看懂。你不想自己一格一格数，就请一位“排版助手”，你一喊，他就把整份作文重排一遍。
>
> 对应到程序里：作文是你的代码；排版助手是 **rustfmt**，它把代码排成统一的样子，这叫格式化。C# 里做这件事的是 `dotnet format`。

```bash
# Format all files
cargo fmt

# Check formatting without changing (CI/CD)
cargo fmt -- --check
```

注释是英文，这里用中文说一遍：

- `cargo fmt`：把所有文件都格式化一遍。
- `cargo fmt -- --check`：只检查格式、不改动文件（给 CI/CD 用）。

```toml
# rustfmt.toml — customize formatting (like .editorconfig)
max_width = 100
tab_spaces = 4
use_field_init_shorthand = true
```

这是 `rustfmt.toml` 文件，注释说它用来自定义格式，就像 `.editorconfig`（很多编辑器都认的一种统一格式设置文件）一样。三项设置的意思是：一行最多 100 个字符宽（`max_width = 100`）；缩进一层用 4 个空格（`tab_spaces = 4`）；建结构体时，字段名和要填的变量同名就只写一次（`use_field_init_shorthand = true`），比如 `Point { x: x, y: y }` 可以简写成 `Point { x, y }`。

### cargo doc：生成文档

先打个比方。

> **💡 生活比喻**
> 第 3 章说过，文档注释像家电随箱附带的**说明书**，告诉用的人“这是干什么用的、怎么用”。`cargo doc` 像一位编辑：它把你的项目连同所有依赖的说明书都收起来，排成一本带目录、能点着翻的网页手册。
>
> 对应到程序里：说明书是写在 `///` 后面的文档注释；网页手册是 HTML 文档（HTML 是网页用的格式）。C# 那边对应的是 XML 文档注释，也就是写在方法上方的 `///` 注释。

```bash
# Generate and open docs (including dependencies)
cargo doc --open

# Run documentation tests
cargo test --doc
```

注释是英文，这里用中文说一遍：

- `cargo doc --open`：生成文档并自动打开给你看，连依赖的文档也一起生成。
- `cargo test --doc`：运行文档测试，也就是把写在文档注释里的示例代码真的当成测试跑一遍。

```rust
/// 计算圆的面积。
///
/// # 参数
/// * `radius` - 圆的半径（不能是负数）
///
/// # 示例
/// ```
/// let area = my_crate::circle_area(5.0);
/// assert!((area - 78.54).abs() < 0.01);
/// ```
///
/// # 什么时候会恐慌（Panics）
/// `radius` 是负数时会恐慌（panic）。
pub fn circle_area(radius: f64) -> f64 {
    assert!(radius >= 0.0, "radius must be non-negative");
    std::f64::consts::PI * radius * radius
}
// /// 后面 ``` 代码块里的代码，在 `cargo test` 时会被编译并运行！
```

示例里用半径 `5.0` 调用 `circle_area`，`assert!` 检查面积和 `78.54` 相差不到 `0.01`（半径是 5 的圆，面积大约就是 78.54）。“`radius` 是负数时会恐慌”这一条，对应函数体里的 `assert!(radius >= 0.0, "radius must be non-negative");`：半径是负数，程序就报错停下，引号里那句英文的意思是“radius 必须不是负数”。

### cargo watch：自动重新编译

先打个比方。

> **💡 生活比喻**
> 你在改一份练习，以前每改一笔，都得自己跑一趟去请老师重新批一遍。cargo watch 像一位站在你旁边的老师：你一保存文件，他立刻自动重新批一遍。
>
> 对应到程序里：练习是你的代码文件；“重新批一遍”是重新执行你指定的 cargo 命令，比如检查、测试、运行程序。C# 里做这件事的是 `dotnet watch`。

```bash
# Rebuild on file changes (like dotnet watch)
cargo watch -x check          # Type-check only (fastest)
cargo watch -x test           # Run tests on save
cargo watch -x 'run -- args'  # Run program on save
cargo watch -x clippy         # Lint on save
```

注释是英文，这里用中文说一遍。第一条是：文件一有改动就重新构建（就像 `dotnet watch`）。`-x` 后面跟的是文件一变就要执行的 cargo 命令：

- `cargo watch -x check`：只做类型检查（type-check），也就是只看类型对不对、不生成最终的程序，所以最快。
- `cargo watch -x test`：每次保存就跑一遍测试。
- `cargo watch -x 'run -- args'`：每次保存就运行程序，`args` 的位置写传给程序的参数。
- `cargo watch -x clippy`：每次保存就做一次代码检查（lint）。

### cargo expand：看看宏生成了什么

先打个比方。

> **💡 生活比喻**
> 第 12 章说过，宏像一枚**印章**：编译之前，它替你“盖”出一段代码再送去编译。你只写了一行盖章指令，盖出来的那一大段代码平时看不到。cargo expand 让你凑到印章旁边看一眼：编译器真正读到的代码长什么样。
>
> 对应到程序里：盖章是调用宏；盖出来的代码叫宏展开的结果。C# 里没有直接对应的东西，所以表里那一行的 C# 一栏是“—”。

```bash
# See the expanded output of derive macros
cargo expand --lib            # Expand lib.rs
cargo expand module_name      # Expand specific module
```

注释是英文，这里用中文说一遍。第一条是：看看派生宏展开以后的结果。派生宏（derive 宏，第 12 章讲过）指的是：你在结构体上方写一行 `#[derive(...)]`，编译器就替你把指定的代码写出来。

- `cargo expand --lib`：展开 `lib.rs`，也就是把库的入口文件里的宏展开给你看。
- `cargo expand module_name`：展开指定的某个模块，`module_name` 换成你要看的模块名。

### 推荐的 VS Code 扩展

| 扩展 | 用途 |
|-----------|---------|
| **rust-analyzer** | 代码补全、在代码旁边直接显示错误、重构 |
| **CodeLLDB** | 调试器（就像 Visual Studio 的调试器） |
| **Even Better TOML** | 给 `Cargo.toml` 做语法高亮 |
| **crates** | 在 `Cargo.toml` 里显示各个 crate 的最新版本 |
| **Error Lens** | 在代码旁边直接显示错误和警告 |

> **📖 名词解释**（上面这张表里的词）
> - **代码补全**（code completion）：你打出开头几个字母，编辑器就列出你可能想写的东西，选一个，它替你补齐。
> - **重构**（refactoring）：修改已有代码的写法或结构，但功能不变，比如给函数改名字，并把用到它的地方一起改好。
> - **调试器**（debugger）：能让程序停下来一步一步跑、边跑边看变量值的工具（第 2 章讲过 `CodeLLDB`）。
> - **语法高亮**（syntax highlighting）：把文件里不同种类的字用不同颜色标出来。

***

想深入了解这份教程里提到的进阶话题，可以看配套的几份培训文档：

- **[《Rust 模式与工程实践指南》](../rust-patterns-book/)**（Rust Patterns）—— Pin 投影、自定义分配器、竞技场模式、无锁数据结构，以及进阶的 `unsafe` 模式
- **[《异步 Rust 培训》](../async-book/)**（Async Rust Training）—— 深入讲 tokio、异步取消安全、流处理，以及正式上线项目的异步架构
- **[《写给 C++ 程序员的 Rust 培训》](../c-cpp-book/)**（Rust Training for C++ Developers）—— 如果你的团队里也有人会 C++，这一份很有用；讲移动语义的对应、RAII 的差别，以及模板和泛型的对比
- **[《写给 C 程序员的 Rust 培训》](../c-cpp-book/)**（Rust Training for C Developers）—— 和互操作的场景有关；讲 FFI 模式、嵌入式 Rust 的调试，以及 `no_std` 编程

> **📖 名词解释**（上面这份书单里的词）
> - **tokio**（第 13 章讲过）：Rust 里常用的异步运行时库。**异步取消安全**（async cancellation safety）：异步的事做到一半被叫停，也不留下做了一半的乱摊子。**流处理**（stream processing）：数据来一个处理一个。
> - **移动语义**（move semantics，第 1 章讲过）：把值交出去时是转交而不是复制。**RAII**（资源获取即初始化，第 7 章讲过）：资源交给变量看管，变量离开作用域时自动归还。**模板**（template）：C++ 里带“空格”的代码模板，和 Rust 的泛型是一类东西。
> - **互操作**（interop，第 0 章讲过）：两种语言的代码互相调用。**FFI**（外部函数接口）：让 Rust 调用别的语言（通常是 C）写好的函数的接口。**嵌入式**（embedded）：藏在洗衣机、汽车这类设备里、专门控制这台设备的程序。**`no_std`**：一种“不带标准库”的写法，有些小设备上用不了标准库。
> - **Pin 投影**（pin projection）：结构体被 `Pin` 钉在原地以后，安全地取出它里面某个字段的写法。**分配器**（allocator）：程序要用内存时负责分内存的“仓库管理员”，自己写一套就叫自定义分配器。**竞技场模式**（arena pattern）：先一次要来一大块内存，之后要小块就从里面切，最后整块一起归还。**无锁数据结构**（lock-free data structure）：不加锁，也能让几个线程安全共用。**`unsafe`**（第 0 章讲过）：拆掉安全护栏的一小块地方。
