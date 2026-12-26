## 上手入门

> **你将学到什么：** 怎样用 rustup 安装 Rust、设置编辑器；怎样用 `cargo new` 创建项目，用 `cargo run` 运行它，用 `cargo check` 检查它；Cargo 和 npm 比起来有哪些一样、有哪些不一样；怎样用 `std::env::args()` 读取命令行参数，用 `std::env::var()` 读取环境变量。
>
> **难度：** 🟢 入门

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **Rust**：一门编程语言，也就是一套和计算机“说话”的规则。你按规则写下指令，计算机照着执行。
> - **JavaScript**：另一门编程语言，本来是为网页写的。Node.js 让它也能在电脑上直接运行。
> - **Node.js**：一个用来运行 JavaScript 程序的软件。启动它的命令是 `node`。
> - **终端（terminal）/ 命令行（command line）**：一个窗口。你在里面敲一行命令，按回车，电脑就执行这一行。
> - **安装**：把一个程序放到你的电脑上，让它能运行。
> - **rustup**：Rust 官方的安装工具。它把 Rust 装到电脑上，以后更新版本、切换版本也靠它。
> - **Cargo**：Rust 的管家工具，帮你创建项目、编译、运行、测试、下载依赖。
> - **依赖（dependency）**：你的程序要用到的、别人写好的包。
> - **npm**：JavaScript 这一边和 Cargo 最像的工具，是 Node.js 自带的包管理器（负责下载和管理包）。
> - **包（package）**：一份写好的、可以拿来用的代码，通常是别人发布的。
> - **项目**：一个文件夹，里面放着做一个程序需要的全部文件。
> - **运行**：让程序真正跑起来。**检查**：在运行之前，让工具看看代码里有没有错误。
> - **编辑器**：你用来写代码的软件。
> - **命令行参数**：运行程序时跟在命令后面的那些词。比如运行 `node index.js Ada` 时，`Ada` 就是你交给程序的一个参数。
> - **环境变量（environment variable）**：操作系统替每个程序保管的一张“名字 = 值”的便条表，程序可以按名字查到里面的值。
> - **标准库（`std`）**：Rust 自带的一整套工具代码，装好 Rust 就有。`std::env::args()` 用来读命令行参数，`std::env::var()` 用来读环境变量。

这一章先把 Rust 装到你的电脑上，再带你从一个空文件夹出发，一路做出一个会读取命令行的小程序。每一件事都先看用 Node.js 的人是怎么做的，再看 Cargo 哪里和 npm 一样、哪里不一样。

这一章从头到尾都要用**终端**，所以先交代两件事。

怎么打开终端：在 Windows 上，打开开始菜单，输入 `PowerShell` 或 `cmd`，按回车；在 macOS 上，打开“应用程序”里的“实用工具”文件夹，双击“终端”（Terminal）；在 Linux 上，比如 Ubuntu，按 Ctrl+Alt+T，或者在应用程序里搜索“终端”。

怎么用终端：它是一个窗口，你在里面敲一行命令，按一下回车（Enter 键），电脑就执行这一行。本书的例子里，每行开头的 `$` 代表终端的提示符（意思是“现在可以输入了”）。它不用你敲，真正的终端上它也可能长成别的样子，比如 PowerShell 里是 `PS C:\>` 这样的。`$` 后面的才是你要输入的命令；按回车以后，屏幕上接着出现的其他行，是命令和程序打印出来的结果。

***
## 安装 Rust

安装 Node.js 有两种常见办法：从 nodejs.org 下载安装程序，或者用 nvm 这类**版本管理器**（帮你装好几个版本、来回切换的工具）。Rust 这边，官方推荐的安装工具在所有操作系统上都是同一个：**rustup**。它会把编译器和配套工具一起装好，以后更新它们、切换版本也靠它。打开 https://rustup.rs 这个网页，照着上面的说明做。

> **📖 名词解释**（安装时会遇到的词）
> - **编译器（compiler）**：把你写的代码翻译成计算机能直接执行的指令的程序。Rust 的编译器叫 `rustc`。
> - **版本管理器**：帮你安装某个软件的几个版本，并且来回切换的工具。
> - **脚本（script）**：事先写好的一串命令，电脑可以照着自动依次执行。
> - **可执行文件**：电脑能直接运行的程序文件，比如 `hello.exe`。
> - **链接器（linker）**：把编译出来的各段代码拼成一个可执行文件的程序。

### Linux 和 macOS

打开终端，运行网页上给出的那一条命令：

```bash
$ curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

这条命令的意思是：用 `curl`（命令行里用来下载文件的工具）把 rustup 的安装脚本下载下来，交给 `sh`（一个负责运行脚本的程序）立刻执行。看到提问时，直接按回车，接受默认的选项就行。Rust 还需要一个**链接器**，也就是把编译好的代码拼成一个可执行文件的那个程序。在 macOS 上，它随 Xcode 命令行工具一起来（运行 `xcode-select --install` 安装）；在 Ubuntu 或 Debian 上，用 `sudo apt install build-essential` 安装。

### Windows

从 https://rustup.rs 下载 `rustup-init.exe` 并运行它。按回车接受默认的选项。安装程序可能会提议顺便安装 Visual Studio（微软的一套开发工具，Rust 在 Windows 上生成可执行文件要用的 Microsoft C++ Build Tools 就在里面），所以同意安装。如果你用的是 WSL（Windows Subsystem for Linux，在 Windows 里面运行的 Linux 子系统），就改在它里面按 Linux 的步骤做。

### 检查安装是否成功

打开一个**新的**终端窗口：安装程序把 Rust 加进了 `PATH`，也就是终端寻找程序时会去查的一串文件夹，而已经开着的窗口不会知道这个变化。然后运行 `rustc --version` 和 `cargo --version`，每条命令都会打印出一个版本号。Rust 每六周发布一个新的稳定版本；运行 `rustup update` 就能拿到它。

***
## Rust 的工具和 Node 的对比

rustup 装了好几个程序，下面这五个是你会用到的。你整天敲的是 `cargo`，其余几个很少直接用。

| 工具 | 它做什么 | Node 里最接近的东西 |
|---|---|---|
| `rustup` | 安装、更新 Rust，并在不同版本之间切换 | nvm 或 fnm |
| `rustc` | 编译器 | 没有单独的程序：`node` 在正在运行的进程里面编译 |
| `cargo` | 创建、构建、运行、测试项目，并管理依赖 | `npm`，再加一个构建工具和一个测试运行器 |
| `rustfmt` | 给你的代码排版 | Prettier |
| `clippy` | 代码检查工具 | ESLint |

> **📖 名词解释**（这一节的词）
> - **进程（process）**：一个正在运行中的程序。
> - **构建（build）**：把源代码变成可以运行的程序的那一步。
> - **格式化**：不改代码的意思，只把缩进、空格和换行排整齐。Prettier 是 JavaScript 里常用的格式化工具。
> - **代码检查工具（linter）**：帮你挑出不好的写法和容易出错的地方。ESLint 是 JavaScript 里常用的一个。
> - **测试运行器（test runner）**：替你运行测试、报告结果的程序。
> - **crate**：Rust 里“包”的说法，也就是一份可以拿来用的代码，通常是一个库或者一个程序。
> - **类型（type）**：给一个值贴的标签，说明它是哪一种东西——是数字、是一段文字，还是别的。TypeScript 是给 JavaScript 加上类型标注的一种写法，`tsc` 是它的编译器。

> **💡 生活比喻**
> 工具架上挂着一整套工具：编译器、格式化工具、代码检查工具。rustup 像管理工具架的人，负责把整套工具装上、换新、换版本；你干活时喊的是 cargo 这位管家，它再从架上取下工具替你干。
>
> 对应到程序里：工具架上是 `rustc`、`rustfmt` 和 `clippy`；管理工具架的是 `rustup`；管家是 `cargo`，它替你调用 `rustc`。

有两处不同值得记住。`rustc` 是一个独立的程序，它先写出一个可执行文件，然后才有东西可以运行；`node` 则是一边运行，一边在进程里面编译 JavaScript。你很少自己调用 `rustc`：`cargo` 会替你调用它，就像 `package.json` 里登记的一条 npm 脚本会替你调用 `tsc`（TypeScript 的编译器）一样。另外，`npx` 只是把某个包里的命令临时运行一次，而 `cargo install some-tool` 会下载一个 crate、把它编译好，再把得到的命令永久保存在你的家目录（home folder，操作系统分给你个人用的那个文件夹）里 `.cargo` 文件夹的 `bin` 里面。

### 设置编辑器

如果你用 VS Code，在扩展（Extensions）视图里安装 **rust-analyzer** 这个扩展。RustRover 是 JetBrains 出的一款专门的 Rust IDE（集成开发环境：把编辑器、编译、运行和报错显示装在一起的软件），什么都不用设置。rust-analyzer 是一个语言服务器（language server），和给 VS Code 提供 TypeScript 支持的那个程序是同一类东西：它读完整个项目，然后把自动补全、错误信息和“跳转到定义”送给编辑器。每当你保存文件，它就在后台运行和 `cargo check` 相同的检查，所以错误会在你运行任何东西之前就出现在编辑器里。

***
## 你好，世界

```js
// JavaScript —— 文件 index.js，运行方法：在终端里输入 node index.js
console.log("Hello, world!");
```

```rust
// Rust —— Cargo 项目里的 src/main.rs，运行方法：在终端里输入 cargo run
fn main() {
    // println("Hello, world!");   // ❌ error[E0423]: cannot find function `println` in this scope（找不到叫 println 的函数）
    println!("Hello, world!");      // ✅ 多了 !，它才算一次宏调用
}
```

上面 JavaScript 那段做的事：`console.log(...)` 的意思是“在屏幕上打印一行”，括号里的 `"Hello, world!"` 是要打印的文字（用引号包起来的一串字符叫**字符串**）。运行 `node index.js`，屏幕上就会出现 `Hello, world!`。Rust 那段做的是同一件事，只是写法不同。

> **📖 名词解释**
> - **源代码**：你亲手写下的代码，比如 `main.rs` 里的内容。
> - **函数（function）**：取了名字、可以按名字执行的一段代码。
> - **语句（statement）**：代码里“做一件事”的一步。
> - **宏（macro）**：会写代码的代码。编译之前，它替你“盖”出一段真正的代码。

Rust 版本里有三样东西是新的：

- `fn main() { … }` 定义了一个名叫 `main` 的函数。每个 Rust 程序都从运行 `main` 开始；没有它，编译器会停下来，报 ``error[E0601]: `main` function not found in crate `hello` ``（在叫作 hello 的 crate 里找不到 main 函数）。
- `println!` 打印一行，作用像 `console.log`。后面的 `!` 表示这是一个**宏**，也就是一段在程序编译时会被展开成别的代码的代码。正因为这样，`println!` 想接收几个参数都可以（见 [第 12.1 章 — 宏入门](ch12-1-macros-primer.md)）。
- 每一条语句都以 `;` 结尾。在 JavaScript 里，分号可写可不写；在 Rust 里，漏掉它是错误，或者会改变这一行的意思（见 [第 4 章 — 控制流](ch04-control-flow.md)）。

> **💡 生活比喻**
> 做饭之前先把菜谱从头看一遍，是编译期（程序还没跑，编译器在检查）；真正开火炒菜，是运行时（程序正在跑）。Node.js 像一个边看菜谱边做菜的厨师：每次开始做，都要现场把菜谱读一遍。Rust 像先把菜谱检查一遍，再整理成一张印好的操作卡；之后每次做菜，都直接照着卡来。
>
> 对应到程序里：菜谱是源代码；检查菜谱、印操作卡的是编译器 `rustc`；操作卡是 `target` 文件夹里的可执行文件；照着卡炒菜是运行程序。

Rust 代码必须先编译才能运行：`cargo run` 先把源代码变成 `target` 文件夹里的一个可执行文件，再启动这个文件。`node index.js` 则是你每次启动它时都重新读一遍文件。第一次 `cargo run` 要等一小会儿；之后只要什么都没改，再运行就很快。

***
## 创建项目：`cargo new` 对比 `npm init`

用 Node 的时候，你要自己建一个文件夹（`mkdir` 是“新建文件夹”，`cd` 是“进入某个文件夹”），在里面运行 `npm init`，再自己动手写 `index.js`。`npm init` 会问你几个问题，然后写出 `package.json`（项目的“信息卡”，记着名字、版本和要用的包）；加上 `-y`，它就不问，全部采用默认答案。Cargo 用一条命令把这些全做完：

```bash
$ mkdir hello
$ cd hello
$ npm init -y
```

```bash
$ cargo new hello
$ cd hello
```

`cargo new hello` 会建好 `hello` 文件夹，写好 `Cargo.toml`、带有 `Hello, world!` 程序的 `src/main.rs`，还有一个 `.gitignore`（一份清单，告诉 git 哪些文件不用管；git 是一个帮你记录文件改动历史的工具）。如果这个文件夹本来不在任何一个 git 仓库里（git 仓库就是交给 git 管理、由它记录改动历史的文件夹），它还会顺手建一个 git 仓库。运行这条命令时，Cargo 还会打印一行 ``Creating binary (application) `hello` package``，意思是“建好了一个叫 `hello` 的应用程序”，后面有时还跟着一行以 `note:` 开头的提示，都不用细看。新建的文件夹长这样：

```text
hello/
├── .gitignore
├── Cargo.toml
└── src/
    └── main.rs
```

`Cargo.toml` 对应 `package.json`，`src/main.rs` 对应 `index.js`。Cargo 只认这两个名字，程序必须放在 `src` 文件夹里，并且叫 `main.rs`，所以 `cargo run` 不需要任何配置就能找到它。相比之下，`npm start` 需要 `package.json` 里先写好一个 `start` 脚本。

`cargo run` 会把项目构建到 `target` 文件夹里（里面放的是构建的产出，有点像一个 `dist` 文件夹，也是自动生成的 `.gitignore` 唯一排除的东西），然后启动构建出来的程序：

```bash
$ cargo run
   Compiling hello v0.1.0 (/home/ada/hello)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.26s
     Running `target/debug/hello`
Hello, world!
```

前三行是 Cargo 打印的（在 Windows 上，第三行写的是 `target\debug\hello.exe`），最后一行才是你的程序打印的。从这里开始，例子都不再写出 Cargo 的这三行。

### 工程文件夹里的每一样东西

第一次 `cargo run` 跑完，再去看 `hello` 文件夹，会比刚建好时多出两样：`Cargo.lock` 和 `target`。每一样是干什么的，列成一张表：

| 文件或文件夹 | 什么时候出现的 | 它的作用 |
|---|---|---|
| `Cargo.toml` | `cargo new` | 项目的“信息卡”：名字、版本、版次。以后要用的 crate 也登记在这里。 |
| `src/main.rs` | `cargo new` | 你的程序。每次 `cargo run`，Cargo 都先来找这个文件。 |
| `.gitignore` | `cargo new` | 一份名单，写着 git 不用管的文件。`cargo new` 只写了 `/target` 这一行。 |
| `.git/` | `cargo new` | git 存放改动记录的地方。只有 `cargo new` 顺手建了 git 仓库时才有，平时不用碰。 |
| `target/` | 第一次构建 | 构建出来的东西。编译好的程序就在里面的 `debug` 文件夹里：macOS 和 Linux 上叫 `hello`，Windows 上叫 `hello.exe`。 |
| `Cargo.lock` | 第一次构建 | 一张“小票”，记着每个依赖实际用的是哪个版本，这一章后面会讲。 |

分清哪些是你写的、哪些是工具生成的：`src/main.rs` 由你亲手写；`Cargo.toml` 平时让 Cargo 替你改（比如以后添加依赖的时候）；`target/` 和 `Cargo.lock` 都是自动生成的，不用手动去改。

还记得“印好的操作卡”吗？编译好的程序就是一个独立的文件，不经过 cargo 也能运行。进入 `hello` 文件夹，在 macOS 和 Linux 上运行 `./target/debug/hello`，在 Windows 的 PowerShell 里运行 `.\target\debug\hello.exe`，照样打印 `Hello, world!`。

***
## Cargo 对比 npm

> **📖 名词解释**（这一节讲的包和版本）
> - **注册表（registry）**：存放所有包的公共仓库，像一个应用商店。npm 的注册表在 npmjs.com，Cargo 默认的注册表是 crates.io。
> - **缓存（cache）**：下载过一次的东西存放的地方。下次直接拿来用，不用重新下载。
> - **调试构建 / 发布构建**：同一段代码的两种成品。调试构建给开发者自己用，发布构建给用户用。

### `Cargo.toml` 对比 `package.json`

`Cargo.toml` 描述这个项目，作用和 `package.json` 一样，只是用的格式是 TOML，一种专门为配置文件设计的格式。第一个文件是你在 `npm init` 之后动手整理出来的；第二个是 `cargo new` 写的。

```json
{
  "name": "hello",
  "version": "1.0.0",
  "scripts": { "start": "node index.js" }
}
```

```toml
[package]
name = "hello"
version = "0.1.0"
edition = "2024"

[dependencies]
```

`name` 和 `version` 在两边意思相同；在 Rust 里，这个名字也是可执行文件的名字，而且新项目从 `0.1.0` 开始。Cargo 不需要 `scripts`（npm 里登记“脚本命令”的那一栏）：它的命令都是内置的。`edition` 选的是语言规则的“版次”；每三年出一个新的版次，老项目照样能编译。

### 常用命令

| 任务 | npm | Cargo |
|---|---|---|
| 创建项目 | `npm init` | `cargo new hello` |
| 添加依赖 | `npm install lodash` | `cargo add serde_json` |
| 下载依赖并构建 | `npm install` | `cargo build` |
| 不构建，只检查代码 | `tsc --noEmit` | `cargo check` |
| 运行 | `npm start` | `cargo run` |
| 运行测试 | `npm test` | `cargo test` |
| 格式化代码 | `prettier --write .` | `cargo fmt` |
| 代码检查 | `npm run lint` | `cargo clippy` |
| 构建文档 | `typedoc` | `cargo doc --open` |

有一行要细看一下：`cargo check` 会把你的代码编译到足以报告出每一个类型错误为止，但不写出可执行文件，所以它很快。你一边写代码一边运行它，而 rust-analyzer 会在编辑器里替你运行它。`cargo doc --open` 会把 `///` 注释变成 HTML 网页，就像 typedoc（一个给 TypeScript 生成文档的工具）为 TypeScript 做的那样。

在你的程序的参数前面写 `--`。`--` 之后的东西都属于你的程序；在它之前，选项由 Cargo 自己读取，所以 `cargo run --release` 里的 `--release` 是 Cargo 的选项，而 `cargo run -- --release` 是把 `--release` 交给你的程序。`npm start -- …` 的道理相同。

### 依赖从哪里来

npm 从 npmjs.com 上的 npm 注册表下载包。Cargo 从 https://crates.io 下载 **crate**，这是 Rust 里对“包”的叫法；crates.io 是它的默认注册表。

`npm install lodash` 会往 `package.json` 里加一行，同时马上把 `node_modules` 文件夹填满。`cargo add serde_json` 只是在 `[dependencies]` 下面加一行 `serde_json = "1.0.157"`，带着当前的版本号；到下一次构建之前，crate 本身不会被下载。Rust 项目里没有 `node_modules` 文件夹：Cargo 把下载来的 crate 放在一个缓存里，就是你家目录下 `.cargo` 文件夹里的 `registry` 文件夹，所有项目共用这一份。

> **💡 生活比喻**
> 菜谱上只写“要用酱油，1 开头的版本都行”。你第一次做这道菜，实际买到的是 1.0.157 版。为了下次做出一模一样的味道，你把“酱油 1.0.157 版”记在小票上，以后每次都照着小票买。
>
> 对应到程序里：菜谱是 `Cargo.toml`，只写版本的范围；小票是 `Cargo.lock`，记着每个依赖到底是哪个版本；npm 里的小票叫 `package-lock.json`。

引号里的版本号其实是一个范围：`"1.0.157"` 的意思是“从 1.0.157 起、一直到 2.0 之前（不含 2.0）的任何版本”，和 npm 里的 `^1.0.157` 一样；`"1"` 表示的是同一个范围，只是起点是 1.0.0。Cargo 把它实际选中的那个确切版本记在 `Cargo.lock` 里，只要构建过一次（`cargo build`、`cargo run` 或 `cargo check`），这个文件就会被写出来；只运行 `cargo add` 还不会。它的作用相当于 `package-lock.json`，所以要和项目一起提交（commit，让 git 记下当前的版本）。

### 调试构建和发布构建

> **💡 生活比喻**
> 写作文先打草稿：写得快，但字迹潦草，还留着一堆写给自己的批注。定稿要誊写清楚，慢一些，但交上去的版本读起来最顺。
>
> 对应到程序里：草稿是 `target/debug/` 里的调试构建，定稿是 `target/release/` 里的发布构建；“批注”是调试构建里额外开着的检查，比如数字超过上限时让程序停下来。

在 Node 里，你设置 `NODE_ENV=production` 来让你的各个库进入“生产模式”。这是一个大家约定好的做法，由各个库自己去读；`node` 命令本身什么都不变。在 Rust 里，编译器能做出两种程序。`cargo build` 做出的是 `target/debug/` 里的**调试构建（debug build）**：编译得快，运行得慢，而且开着额外的检查，比如一个数字大到超过了它的上限，程序就会停下来。`cargo build --release` 做出的是 `target/release/` 里的**发布构建（release build）**：编译得慢，但做了优化，运行得快，而且不带那些检查。`cargo run` 用的是调试构建，`cargo run --release` 用的是发布构建。开发的时候用调试构建，要发布（交给用户用）的时候用发布构建。

***
## 命令行参数和环境变量

`std` 是 Rust 的**标准库**：每台装了 Rust 的电脑上都自带的一批模块（模块是放在一起的一组相关代码），就像 Node 里的 `fs` 和 `path`（Node 自带的两个模块，一个管文件，一个管文件路径）。它的模块 `std::env` 知道命令行和环境变量里有什么。

> **📖 名词解释**
> - **数组（array）**：一列按顺序排好的值。每个位置有一个编号，叫**下标**，从 0 开始数。
> - **`Option`**：一个盒子里可能有值，也可能没有：有就是 `Some(值)`，没有就是 `None`。
> - **`Result`**：一次操作的成功或失败：成功是 `Ok(值)`，失败是 `Err(错误)`。
> - **模板字符串**：用反引号包起来的一种字符串，`${…}` 里面可以放变量，会被换成变量的值。

> **💡 生活比喻**
> 命令行参数像你当面递给快递员的一张纸条，上面的要求按顺序一行一行写，只能按顺序读。环境变量像贴在楼道公告栏上的便条：快递员出发前，你先把它们贴好，谁想看都能看一眼。
>
> 对应到程序里：纸条是命令行上敲的那些词，程序通过 `process.argv` 或 `std::env::args()` 按顺序读；公告栏是环境变量，程序通过 `process.env` 或 `std::env::var()` 按名字去查。

### 参数：`process.argv` 对比 `std::env::args()`

```js
// JavaScript —— process.argv 把命令行上的内容存成一个数组
// const name = process.argv[1];   // ❌ 这是 index.js 的路径，不是第一个参数
const name = process.argv[2] ?? "world";   // [0] 是 node，[1] 是脚本文件，[2] 才是第一个参数
console.log(`Hello, ${name}!`);
```

```rust
// Rust —— std::env::args() 每次给出命令行上的一个词
fn main() {
    let name = std::env::args().nth(1).unwrap_or(String::from("world"));
    println!("Hello, {}!", name);   // 每个 {} 是一个占位符，会填上后面顺次下来的一个值
}
```

```bash
$ node index.js Ada
Hello, Ada!
$ cargo run -- Ada
Hello, Ada!
$ cargo run
Hello, world!
```

上面 JavaScript 那段做的事：`process.argv` 是一个数组，里面按顺序放着你在命令行上敲的每一个词。`process.argv[2]` 取出数组里下标为 2 的那个值。后面的 `?? "world"` 的意思是“如果左边是 `null` 或 `undefined`（都表示“这里没有值”），就用右边的 `"world"`”。最后一行用模板字符串把问候语拼出来，再打印到屏幕上。Rust 那段做的是同一件事：取出第一个参数，没有就用 `"world"`，然后打印。两边的 `const name = …` 和 `let name = …` 做的也是同一件事：定一个名叫 `name` 的变量，把算出来的值放进去（Rust 的 `let` 第 3 章细讲）。

两个列表都以程序自己开头，所以第一个真正的参数不在下标 0 上。在 Node 里，`process.argv[1]` 是脚本文件，所以参数从下标 2 开始。在 Rust 里中间没有脚本：`std::env::args()` 先给出程序的路径，参数从下标 1 开始。

`.nth(1)` 取出下标 1 上的元素，返回一个 `Option`：有这个参数时是 `Some(value)`，没有时是 `None`。`unwrap_or` 把值交还给你，没有值时就交还它自己的那个参数，就像 JavaScript 里的 `??`（见 [第 6 章 — 枚举与模式匹配](ch06-enums-and-pattern-matching.md)）。`unwrap_or` 括号里的 `String::from("world")` 的意思是“造出一段文字 `"world"`”，`String` 是 Rust 里表示一段文字的类型（第 3 章细讲）。

### 环境变量：`process.env` 对比 `std::env::var()`

```js
// JavaScript —— process.env 里放着环境变量
const greeting = process.env.GREETING || "Hello";
const name = process.argv[2] ?? "world";
console.log(`${greeting}, ${name}!`);
```

```rust
// Rust —— std::env::var() 查询一个变量
fn main() {
    let greeting = std::env::var("GREETING").unwrap_or(String::from("Hello"));
    let name = std::env::args().nth(1).unwrap_or(String::from("world"));
    println!("{}, {}!", greeting, name);
}
```

上面 JavaScript 那段做的事：`process.env.GREETING` 读出环境变量 `GREETING` 的值；后面的 `|| "Hello"` 和 `??` 差不多，也是“左边没有就用右边”（它把空字符串、`0` 这些也算作“没有”）。两行各取出一个词，最后一行把它们拼成一句话，打印出来。Rust 那段做的是同一件事，只是换成 `std::env::var`。

在 Linux 和 macOS 上，把“变量名=值”写在命令前面，就能让这个变量只对这一条命令生效。在 PowerShell 里，先写 `$env:GREETING = "Hi"`；在 cmd.exe 里，写 `set GREETING=Hi`：

```bash
$ GREETING=Hi node index.js Ada
Hi, Ada!
$ GREETING=Hi cargo run -- Ada
Hi, Ada!
```

`process.env.GREETING` 在变量没有设置时是 `undefined`；`std::env::var("GREETING")` 返回一个 `Result`：变量存在时是 `Ok(value)`，不存在时是 `Err`。`Result` 是 Rust 用来“要么给出一个值，要么给出一个错误”的办法，`unwrap_or` 在它上面的用法和在 `Option` 上一样（见 [第 9 章 — 错误处理](ch09-error-handling.md)）。想遍历每一个变量，用 `std::env::vars()`，就像 `Object.entries(process.env)`。

### 参数是文字：`Number()` 对比 `parse()`

> **📖 名词解释**（这一节的词）
> - **`String`**：Rust 里“一段文字”的类型。命令行参数和环境变量的值都是它。
> - **`parse()`（解析）**：把一段文字按你指定的类型读懂，变成一个数字。文字不是数字时它会失败，所以交回来的是一个 `Result`。
> - **`i32`**：Rust 里最常用的一种整数类型，可以是负数。

前面读到的参数和环境变量都是直接打印出来的。可命令行上的词常常是数字：年龄、次数、价格。来看一个更实际的例子：读一个年龄，算出明年几岁。

```js
// JavaScript —— 命令行上的参数是文字，不是数字
const age = process.argv[2] ?? "17";   // 第一个参数，没给就是 "17"
console.log(age + 1);                  // 171
console.log(Number(age) + 1);          // 18
```

上面这段 JavaScript 代码做的事：程序读出第一个参数，没给就当作 `"17"`。注意引号：它是一段文字，不是数字。所以第一个 `console.log` 没有做加法，而是把 `1` 接在文字后面，打印出 `171`（加号一遇到文字，就改成拼接，第 1 章见过）。想真的加一，得先用 `Number(…)` 把文字变成数字，第二个 `console.log` 打印的才是 `18`。

```rust
// Rust —— 参数是 String：要当数字用，得先 parse()
fn main() {
    let age_text = std::env::args().nth(1).unwrap_or(String::from("17"));
    // println!("{}", age_text + 1);   // ❌ error[E0308]: mismatched types（文字不能直接和整数相加）
    let age = age_text.parse::<i32>().unwrap_or(0);
    println!("{}", age + 1);   // cargo run -- 17 → 18
}
```

上面这段 Rust 代码做的事：先取出第一个参数，没给就是 `"17"`，这时 `age_text` 还是文字。被注释掉的那一行想直接拿它加 `1`，编译不过。接着调用 `parse()` 把它变成数字：`parse` 能变成好几种数字，所以要用 `::<i32>` 说明要哪一种。最后一行才是真正的加法，打印 `18`。

和 JavaScript 比起来，有两处不一样。第一处：忘了转换。JavaScript 悄悄拼出 `171`，要等到看结果时才发现不对；Rust 则编译不过。把被注释的那一行放回去，编译器报的是 `E0308`：在 Rust 里，一段文字后面的 `+`，意思是“再接一段文字”，所以编译器以为 `1` 也应该是一段文字。第二处：文字变不成数字的时候。运行 `node index.js x`，`Number("x")` 得到 `NaN`（“不是数字”，第 1 章见过），算出来的还是 `NaN`。Rust 的 `parse` 交回来的是一个 `Result`，变不成数字就是 `Err`，`unwrap_or(0)` 这时用上默认值 `0`，和它在 `std::env::var()` 上的用法一模一样。默认值由你来定，这里是 `0`，换成别的数也行。

```bash
$ node index.js x
x1
NaN
$ cargo run -- x
1
$ cargo run -- -5
-4
```

最后的 `-5` 说明以短横线开头的参数也能传进去：写了 `--`，它就交给了你的程序，不会被 Cargo 当成自己的选项。

***
## 初识 clap

> **📖 名词解释**
> - **参数解析器**：把命令行上的那串词，按你定好的规则整理成程序里的变量的工具。
> - **选项（option）**：命令行上以短横线开头的参数，比如 `--times 3`。
> - **结构体（struct）**：一种自己定义的数据类型，里面有几个带名字的字段。
> - **trait**：能力清单，规定一个类型“会做哪些事”。
> - **属性（attribute）**：写在 `#[…]` 里、附在它下面那一项代码上的备注。

> **💡 生活比喻**
> 没有表格时，接待员得站在门口一个个问：“你叫什么？要重复几次？”问错一个、漏掉一个都得自己兜着。有了印好的表格，客人照着填；必填的那一栏空着，或者数字栏里写了字母，表格当场就指出来。
>
> 对应到程序里：表格是 `struct Args`；必填的“姓名”栏是字段 `name`，“次数”栏是字段 `times`；`#[derive(Parser)]` 让 clap 照着这张表生成“收表、查表”的代码；`Args::parse()` 就是收表并检查的那一步。

`process.argv` 和 `std::env::args()` 给你的都是一个一个的原始单词。工具一旦有了像 `--times 3` 这样的选项，就别再手工解析了：在 JavaScript 里你会用 commander 或 yargs（两个常用的参数解析库），在 Rust 里用 **clap**，它是用得最广的参数解析器。把它加进 `Cargo.toml`：

```toml
[dependencies]
clap = { version = "4", features = ["derive"] }
```

`cargo add clap --features derive` 写出的就是这一行，只是版本号是完整的当前版本号。`features` 用来打开一个 crate 里可选的部分；`derive` 让 clap 根据一个结构体的定义来生成解析器。

新一点的 cargo（1.100 就是）发现依赖声明了却还没用到，会警告 `unused dependency`，还会建议你把它删掉。所以加好 clap、还没把下面 Rust 那段代码换上去之前，先运行 `cargo run` 的话，会看到一条 ``warning: unused dependency `clap` ``。它不影响运行，也别照它说的删：下面 Rust 那段代码就要用到 clap。

```js
// JavaScript —— commander 用一连串首尾相接的调用来描述参数
import { program } from "commander";
program
  .argument("<name>", "the name to greet")
  .option("-t, --times <number>", "repeat the greeting", "1")
  .action((name, options) => {
    for (let i = 0; i < Number(options.times); i++) console.log(`Hello, ${name}!`);
  });
program.parse();
```

```rust
// Rust —— clap 用结构体的字段来描述参数
use clap::Parser;

/// Greet someone by name.
#[derive(Parser)]
struct Args {
    /// The name to greet.
    name: String,

    /// Repeat the greeting this many times.
    #[arg(short, long, default_value_t = 1)]
    times: u32,
}

fn main() {
    let args = Args::parse();       // 缺少参数或参数有误时，clap 会打印一条消息并停止程序
    for _ in 0..args.times {          // 循环体重复 args.times 次
        println!("Hello, {}!", args.name);
    }
}
```

上面 JavaScript 那段做的事：先从 commander 这个包里拿出 `program`，它代表你的命令行程序。然后用一连串的调用告诉它：要有一个必填的参数 `<name>`；要有一个选项 `-t` / `--times`，默认值是 `"1"`；最后 `.action(...)` 写的是真正要做的事，把问候语打印若干次。`program.parse()` 让 commander 去读命令行并执行。Rust 那段不用一串调用，而是把参数写成一个结构体的字段。那三行以 `///` 开头的注释有专门的用处：clap 会把它们拿去当帮助文字，下面 `--help` 的输出里那几句英文就是它们。

逐行说明：

- `use clap::Parser;` 是一条导入语句，就像 `import { … } from "commander"`。它引入一个 trait，也就是“一个类型会做哪些事”的清单（见 [第 10 章 — trait 和泛型](ch10-traits-and-generics.md)）。
- `struct` 是一种带名字字段的数据类型，像 TypeScript 里的接口（interface）（见 [第 5 章 — 数据结构和集合](ch05-data-structures-and-collections.md)）。
- `#[derive(Parser)]` 是一个属性，也就是用 `#[…]` 写成、附在它下面那一项上的备注，它告诉 clap 替这个结构体生成解析代码（见 [第 12.1 章 — 宏入门](ch12-1-macros-primer.md)）。
- 每个字段对应一个参数。`name` 是**位置参数（positional）**：写的时候前面不带短横线。`times` 从它的 `#[arg(…)]` 里得到长选项 `--times`、短选项 `-t` 和默认值 `1`。那些 `///` 注释会变成帮助文字。
- `u32` 是一种 32 位的整数，不能是负数。clap 会把 `--times` 后面的值变成一个 `u32`，遇到像 `x` 这样的值就用一条错误消息拒绝。
- `Args::parse()` 读取命令行，把结构体填满；缺少参数或参数不对时，打印一条消息并停止程序。

```bash
$ cargo run -- Ada --times 3
Hello, Ada!
Hello, Ada!
Hello, Ada!
$ cargo run -- --help
Greet someone by name

Usage: hello [OPTIONS] <NAME>

Arguments:
  <NAME>  The name to greet

Options:
  -t, --times <TIMES>  Repeat the greeting this many times [default: 1]
  -h, --help           Print help
```

在 Windows 上，Usage 那一行写的是 `hello.exe`。你没有写过任何帮助文字，也没有写过“缺少 name”时的错误消息；两样都是 clap 根据这个结构体做出来的。[第 15 章 — 迁移模式和案例研究](ch15-migration-patterns-and-case-studies.md) 会把一个用 commander 写的工具改写成 clap。

### 常见错误

这一章的代码都很短，卡住人的常常只是一个小地方。下面两个几乎人人都会遇到一次。

**错误一：`println!` 的占位符和参数对不上。**

```rust,ignore
// Rust —— ❌ 格式字符串里有三个占位符，后面却只有一个参数
fn main() {
    let a = 3;
    let b = 4;
    println!("{} + {} = {}", a + b);
}
```

```text
error: 3 positional arguments in format string, but there is 1 argument
 --> src/main.rs:5:15
  |
5 |     println!("{} + {} = {}", a + b);
  |               ^^   ^^   ^^   -----
```

这是一段完整的编译器报错。不用整段读，只看箭头。`src/main.rs:5:15` 说出事的位置：第 5 行、第 15 列。下面那行把出事的代码原样摘出来，三条 `^^` 指着三个占位符，`-----` 指着后面唯一的那个参数 `a + b`。第一行是结论：格式字符串里有 3 个位置参数，后面却只有 1 个参数。位置参数（positional argument）就是 `{}` 这种不写名字的占位符，按前后的位置依次对应后面的值。它和前面 clap 一节说的“位置参数”（命令行上不带短横线的参数）只是碰巧同名，不是一回事。编译器的报错到这里就结束了；最后 cargo 还会补一行 ``error: could not compile `hello` (bin "hello") due to 1 previous error``，只是说“没能编译出程序”，不是又出了一个错。

为什么错：每个 `{}` 都要有一个值来填，三个 `{}` 就得有三个值。`a + b` 是先算出一个值，再交给 `println!`，所以只算一个。怎样改：把 `a`、`b` 和 `a + b` 分开，作为三个值交过去。

```rust
// Rust —— ✅ 三个占位符，后面跟着三个参数
fn main() {
    let a = 3;
    let b = 4;
    println!("{} + {} = {}", a, b, a + b);   // 3 + 4 = 7
}
```

以后遇到任何编译器的报错，都先找 `-->` 那一行里的行号，再找箭头指的地方。

**错误二：把程序的选项写在了 `--` 的前面。**

接着用上面那个带 `--times` 的程序：

```bash
$ cargo run --times 3
error: unexpected argument '--times' found

  tip: a similar argument exists: '--timings'
  tip: to pass '--times' as a value, use '-- --times'

Usage: cargo.exe run --timings [ARGS]...

For more information, try '--help'.
```

（这是 Windows 上的输出。在 macOS 和 Linux 上，`Usage` 那一行写的是 `cargo run --timings [ARGS]...`。Cargo 的版本不同，这几行的措辞也可能略有不同。）

这个报错里没有箭头，看第二条 `tip:`：`to pass '--times' as a value, use '-- --times'`（想把 `--times` 当成一个值传过去，就写 `-- --times`）。为什么错：`--` 之前的选项由 Cargo 自己读，而 Cargo 没有 `--times` 这个选项，所以报错，你的程序根本没有被运行。怎样改：在程序的参数前面补上 `--`：

```bash
$ cargo run -- Grace --times 2
Hello, Grace!
Hello, Grace!
```

最省心的办法是每次都写 `--`，不用去想哪个词会不会被 Cargo 截走。

还有一句报错你多半也会碰到。刚打开一个终端，或者不小心退出了 `hello` 文件夹，这时运行 `cargo run`，Cargo 会说 ``could not find `Cargo.toml` in `/home/ada` or any parent directory``（在 `/home/ada` 和它的上层文件夹里，都找不到 `Cargo.toml`；Windows 上这个路径是 `C:\Users\ada` 这样的写法）。文件并没有丢，只是你站的文件夹不对：先 `cd hello`，再运行。

### 深入一点：`std::env::args()` 是一条只能走一遍的传送带

> **📖 名词解释**（这一节的词）
> - **迭代器（iterator）**：一条传送带，每次吐出一个值，直到没有为止。第 12 章会细讲。`std::env::args()` 交回来的就是一个迭代器。
> - **`mut`**：写在 `let` 后面，表示这个变量可以被改动。Rust 的变量默认不能改，第 3 章会讲。

`std::env::args().nth(1)` 这一章里你写了好几次，一直没出问题。可是想读第二个参数时，很多人会照着它再写一次 `nth(1)`，取到的却不是想要的那一个，而且程序不报错。原因藏在 `args()` 的一个特点里。

> **💡 生活比喻**
> 寿司店的传送带从你面前经过，盘子一格一格排过来。你看中了第 1 格的那一盘，就得看着它前面的格子先过去，然后把它取下来。取走以后，那一格就空了。这时再喊一次“往前数一格，取一盘”，传送带不会倒回去：它从眼前经过的这一盘接着数，先放过这一盘，把再下一盘给你。想重新从头数，得等店员再放上一条新的传送带。
>
> 对应到程序里：传送带是 `std::env::args()` 交出来的迭代器；每一盘是命令行上的一个词；`nth(1)` 是“先放过一格，再取走下一格上的东西”；“新的一条传送带”是再调用一次 `std::env::args()`。

先看 JavaScript。`process.argv` 不是传送带，而是一张写好的清单，同一个位置想看几次就看几次：

```js
// JavaScript —— process.argv 是一个数组：同一个下标想取几次就取几次
const args = process.argv;
console.log(args[2]);   // Ada
console.log(args[2]);   // Ada —— 同一个下标，再取一次还是它
console.log(args[3]);   // Grace
```

上面这段 JavaScript 代码做的事：`args` 就是 `process.argv` 这个数组。下标 2 取了两次，两次都是第一个参数；下标 3 是第二个参数。运行 `node index.js Ada Grace`，打印出 `Ada`、`Ada`、`Grace`。

Rust 这边换成传送带。前面每次都是写 `std::env::args().nth(1)`：拿出一条新传送带，取走一样东西，传送带就不要了。这次先把传送带本身留在一个变量里，再在它上面取两次（下面几段 Rust 代码都用不到 clap：要是还在 `hello` 项目里做，cargo 会警告 `unused dependency`，照前面说的不用管它）：

```rust
// Rust —— args() 是一条传送带：走过去的格子就空了
fn main() {
    let mut args = std::env::args();   // 一条新的传送带。加了 mut，它才能往前走
    let first = args.nth(1).unwrap_or(String::from("(没有)"));
    let again = args.nth(1).unwrap_or(String::from("(没有)"));
    println!("{} {}", first, again);   // cargo run -- Ada Grace Hopper → Ada Hopper
}
```

上面这段 Rust 代码做的事：第一个 `nth(1)` 先放过第 0 格（那是程序自己的路径），取走第 1 格上的 `Ada`。这也解释了前面说的“参数从下标 1 开始”。这时传送带停在 `Grace` 面前。第二个 `nth(1)` 是从停下的地方接着数：它放过了 `Grace`，取走的是再下一格上的 `Hopper`。所以打印出 `Ada Hopper`，`Grace` 不见了。程序没有报错，只是悄悄给了你不对的结果，这种错比报错更难找。

所以要读前两个参数，得换一种写法。最简单的一种：每调用一次 `std::env::args()`，都是一条新的传送带，各取各的：

```rust
// Rust —— 要前两个参数：每调用一次 args()，都是一条新的传送带
fn main() {
    let first = std::env::args().nth(1).unwrap_or(String::from("(没有)"));
    let second = std::env::args().nth(2).unwrap_or(String::from("(没有)"));
    println!("{} {}", first, second);   // cargo run -- Ada Grace → Ada Grace
}
```

另一种是只用一条传送带：取走第一个以后，`next()` 取下一格。

```rust
// Rust —— 或者只用一条传送带：取走第一个以后，next() 取下一格
fn main() {
    let mut args = std::env::args();
    let first = args.nth(1).unwrap_or(String::from("(没有)"));
    let second = args.next().unwrap_or(String::from("(没有)"));
    println!("{} {}", first, second);   // cargo run -- Ada Grace → Ada Grace
}
```

两种都对。第一种多敲一次 `std::env::args()`，读起来最直白，参数只有两三个时用它；第二种按顺序往下取，参数再多也不用每次从头数。可是参数一多，尤其再带上 `--times` 这样的选项，两种写法都很快变得难读、容易出错。那就是该用 clap 的时候了：本章前面那个结构体，就是让 clap 替你读命令行、检查参数的。

> 📌 **另请参阅：** [第 8.1 章 — 包管理：Cargo 和 npm](ch08-1-package-management-cargo-vs-npm.md) 更深入地讲版本和 `Cargo.lock`；[第 16.2 章 — Rust 工具生态](ch16-2-rust-tooling-ecosystem.md) 把每个 Rust 工具和它在 JavaScript 里的对应物逐一比较。

---

## 练习

<details>
<summary><strong>🏋️ 练习：问候程序</strong>（点击展开）</summary>

**挑战**：写一个叫 `greet` 的程序，打印 `Hello, <name>!`，其中 `<name>` 是一个名字。名字按这个顺序来找：先看第一个命令行参数；没有的话，看环境变量 `USER_NAME`；还没有的话，就用 `world`。

1. 用 `cargo new greet` 创建项目。
2. 用到 `std::env::args().nth(1)`、`std::env::var("USER_NAME")` 和 `unwrap_or`。不需要 `if`。
3. 三种情况都测一测：先 `cargo run -- Ada`，再 `USER_NAME=Grace cargo run`，最后 `cargo run`。（在命令前面写“变量=值”，是 Linux 和 macOS 终端的写法；在 Windows 的 PowerShell、cmd.exe 里，要换成前面“环境变量”一节给出的写法。）

<details>
<summary>🔑 参考答案</summary>

```rust
fn main() {
    // 先看环境变量，没设置就用 "world"
    let from_env = std::env::var("USER_NAME").unwrap_or(String::from("world"));
    // 再看第一个参数，没有就用环境变量里来的值
    let name = std::env::args().nth(1).unwrap_or(from_env);
    println!("Hello, {}!", name);
}
```

**关键要点**：`nth(1)` 返回的是 `Option`，`var()` 返回的是 `Result`，但两者都有 `unwrap_or`，所以一个默认值就代替了 JavaScript 里用 `||` 和 `??` 连起来的一串。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：两个数相加</strong>（点击展开）</summary>

**挑战**：写一个叫 `add` 的程序，把命令行上的两个数相加，打印出一个算式，比如 `3 + 4 = 7`。

1. 用 `cargo new add` 创建项目。
2. 读出第 1 个和第 2 个参数。提示：`std::env::args().nth(1)` 和 `std::env::args().nth(2)`，每调用一次 `args()` 都是一条新的传送带。
3. 参数是文字。用 `parse::<i32>()` 把它们变成数字。参数没给，或者不是数字时，就当作 `0`。
4. 用一句 `println!` 打印 `a + b = 和`，一行里要有三个数。
5. 测一测：`cargo run -- 3 4` 打印 `3 + 4 = 7`；`cargo run -- 3` 打印 `3 + 0 = 3`；`cargo run -- 3 x` 打印 `3 + 0 = 3`；`cargo run -- -5 2` 打印 `-5 + 2 = -3`。

<details>
<summary>🔑 参考答案</summary>

```rust
fn main() {
    // 读出两个参数，没给就当 "0"
    let a_text = std::env::args().nth(1).unwrap_or(String::from("0"));
    let b_text = std::env::args().nth(2).unwrap_or(String::from("0"));
    // 文字变成数字；变不成的（比如 "x"）也当 0
    let a = a_text.parse::<i32>().unwrap_or(0);
    let b = b_text.parse::<i32>().unwrap_or(0);
    println!("{} + {} = {}", a, b, a + b);   // cargo run -- 3 4 → 3 + 4 = 7
}
```

**关键要点**：命令行上的参数一律是文字。要当数字用，必须先 `parse()`，并且想好变不成数字时怎么办，这里用的是 `unwrap_or(0)`。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：天气播报</strong>（点击展开）</summary>

**挑战**：写一个叫 `weather` 的程序，打印一句 `friend, Beijing today: sunny.`。名字来自第一个参数，城市来自环境变量 `CITY`，天气来自环境变量 `WEATHER`。环境变量像贴在公告栏上的便条：程序一个字不改，换一张便条，输出就跟着变。

1. 用 `cargo new weather` 创建项目。
2. 用 `std::env::args().nth(1)` 读名字，没给参数时用 `friend`。
3. 用 `std::env::var(…)` 读 `CITY` 和 `WEATHER`，没设置时分别用 `Beijing` 和 `sunny`。不需要 `if`。
4. 用一句 `println!` 把三样拼成上面那一行。
5. 测一测：`cargo run -- Amy` 打印 `Amy, Beijing today: sunny.`；`CITY=Shanghai WEATHER=rain cargo run -- Amy` 打印 `Amy, Shanghai today: rain.`；`cargo run` 打印 `friend, Beijing today: sunny.`。（这是 Linux 和 macOS 终端里的写法；在 Windows 上，换成前面“环境变量”一节里 PowerShell 或 cmd 的写法。）

<details>
<summary>🔑 参考答案</summary>

```rust
fn main() {
    // 名字：第一个参数，没给就是 "friend"
    let name = std::env::args().nth(1).unwrap_or(String::from("friend"));
    // 城市和天气：环境变量，没设置就用默认值
    let city = std::env::var("CITY").unwrap_or(String::from("Beijing"));
    let weather = std::env::var("WEATHER").unwrap_or(String::from("sunny"));
    println!("{}, {} today: {}.", name, city, weather);   // cargo run -- Amy → Amy, Beijing today: sunny.
}
```

**关键要点**：读参数得到的是 `Option`，读环境变量得到的是 `Result`，两种都能用 `unwrap_or` 给出默认值。想让程序不改代码就能换一种行为，环境变量是最简单的办法。

</details>
</details>

***
