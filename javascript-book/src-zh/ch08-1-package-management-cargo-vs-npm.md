## 包管理：Cargo 和 npm

> **你将学到什么：** 在 `Cargo.toml` 里声明依赖，用 `cargo add` 和 `cargo remove` 添加、删除依赖；看懂 Cargo 的版本要求（`"1"`、`"^"`、`"~"`、`"="`）；像对待 `package-lock.json` 一样对待 `Cargo.lock`；找到 `npm run`、`npx` 和 `npm publish` 在 Cargo 里对应的命令。
>
> **难度：** 🟢 入门

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **包（package）**：别人写好、打好包的一套代码，你拿来就能用。比如一个处理日期的包、一个画图表的包。
> - **包管理器（package manager）**：替你管包的程序：把要用的包记在一张清单上，下载下来，记住用的是哪个版本，不要了再删掉。这件事就叫包管理。
> - **npm**：JavaScript 世界里最常用的包管理器，装 Node.js（在电脑上直接运行 JavaScript 的程序，不用打开浏览器）时一起装上。
> - **crate**：Rust 的 crate 就相当于 npm 的包：你用到的每个库都是一个 crate，你自己写的程序也是一个 crate。中文里也常把它叫“包”，为了分清，这一章凡是 Rust 的都写 crate，“包”只指 npm 的 package（npm 包）。
> - **Cargo**：Rust 的管家工具：帮你下载依赖、编译、跑测试，管理 crate 也是它的活。
> - **依赖（dependency）**：你的项目要用、却不是你自己写的那些包和 crate。“依赖”的意思是“要靠它才能跑起来”。
> - **`Cargo.toml`**：Rust 项目的清单文件，写着项目叫什么、是哪个版本、要用哪些 crate。第 2 章用 `cargo new` 新建项目时见过它。npm 那边的清单叫 `package.json`。
> - **版本号（version number）**：每个包、每个 crate 都有一串像 `1.2.3` 这样的数字，改一次就换一个新号。
> - **版本要求（version requirement）**：你在清单里写的一行字，规定“这个包（或 crate）的版本号必须落在哪个范围里”。
> - **锁文件（lockfile）**：一张记录“这次实际用了每个包、每个 crate 的哪一个版本”的清单。npm 的叫 `package-lock.json`，Cargo 的叫 `Cargo.lock`。
> - **`npm run`、`npx`、`npm publish`**：npm 的三条命令：运行项目里预先起好名字的一段命令、临时运行一个工具、把你的包发到网上。

用 npm 做项目，流程是这样的：把包的名字和版本号写进清单，用命令把它装下来，把实际用到的版本记进锁文件，运行脚本（预先写好、起了名字的一段命令），最后把包发布出去。Cargo 对每一步都有对应的做法。这一章把这些对应关系一一列出来，并指出两个工具做法不一样的地方。

先打个比方。

> **💡 生活比喻**
> 做一桌菜之前，你先写一张采购单：要鸡蛋、要面粉，每样后面还写上要求，比如“鸡蛋要本周生产的”。采购员拿着单子去超市买。买回来，小票上记着每样东西实际拿的是哪一批。下次还想做出一模一样的一桌菜，照着小票拿就行。
>
> 对应到程序里：采购单是清单文件（npm 的 `package.json`、Cargo 的 `Cargo.toml`）；“要本周生产的”是版本要求；采购员是包管理器（npm 或 Cargo）；小票是锁文件（`package-lock.json`、`Cargo.lock`）。

### 声明依赖：`package.json` 和 `Cargo.toml`

> **📖 名词解释**（这一节的词）
> - **JSON**：一种把数据写成文字的通用格式，长这样：`{"name": "my-app"}`。花括号里是“名字：值”一对一对的，用逗号隔开。
> - **TOML**：另一种把数据写成文字的格式，一行一个 `键 = 值`，比 JSON 更像人写的笔记。
> - **清单（manifest）**：就是上面说的清单文件：一张说明“这个项目是什么、要用什么”的表。
> - **库和程序**：库是给别人用的那部分代码，别人“调用”它；程序是你自己能运行起来的那部分。一个包可以只有库、只有程序，或者两样都有。

先看两张清单长什么样。前一张是 npm 的 `package.json`，后一张是 Cargo 的 `Cargo.toml`。

```json
{
  "name": "my-app",
  "version": "0.1.0",
  "private": true,
  "dependencies": {
    "lodash": "^4.18.1"
  },
  "devDependencies": {
    "vitest": "^5.1.2"
  }
}
```

```toml
# Cargo.toml — the manifest of the package
[package]
name = "my-app"
version = "0.1.0"
edition = "2024"
publish = false               # like "private": true — `cargo publish` refuses this package

[dependencies]
serde_json = "1.0.157"        # not an exact version: a requirement (see below)

[dev-dependencies]
pretty_assertions = "1.4.1"   # compiled only for the tests, examples and benchmarks of this package
```

两张清单说的是同一件事。最上面是项目自己的名字（`name`，都是 `my-app`）和版本号（`version`，都是 `0.1.0`）。Cargo 清单里的 `publish = false` 和 npm 清单里的 `"private": true` 意思差不多：这个项目是自己用的，不发布到网上，`cargo publish` 会拒绝它。`dependencies` 是项目运行时要用的包，这里只有 `lodash`（一个常用的工具包）；`devDependencies` 是只有开发的时候才用的包，这里是测试工具 `vitest`。Cargo 清单里的 `[dependencies]` 就是 `dependencies`，`[dev-dependencies]` 就是 `devDependencies`：后一张表里放的是只给这个项目的开发者用的依赖，比如测试工具和代码检查工具。有两样东西是新的：

- **TOML 代替了 JSON。** 一个 `[表名]` 开头的行开始一张表；表里面每一行都是 `键 = 值`。一个依赖如果要带选项，就写成一张行内表，像 `serde = { version = "1", features = ["derive"] }` 这样。
- **`edition`** 字段说明这个项目是按 Rust 的哪一个版次（edition）写的。版次是 Rust 每隔几年更新一次的一套语言规则：第 2 章说过，每三年出一个新的版次，老项目照样能编译。`cargo new` 会替你填上当前的那一个，这里是 `2024`。这里没有 `main` 或 `exports` 字段：Cargo 按文件名去找库（`src/lib.rs`）和程序（`src/main.rs`）。这个目录结构第 8 章讲过。

### 添加和删除依赖

> **📖 名词解释**（这一节的词）
> - **终端和命令提示符**：终端（terminal）是一个敲命令的窗口。每一行开头的 `$` 是命令提示符，表示“后面是你要敲的命令”，敲的时候不用输入它；`#` 后面是说明，也不用敲。
> - **下载和编译**：下载是把包或 crate 的源代码从网上拿到你的电脑上；编译（compile）是把源代码翻译成计算机能直接运行的程序。
> - **feature（特性）**：一个 crate 里可选的附加功能。crate 的作者把它做成一个有名字的开关，用这个 crate 的人决定要不要打开。
> - **peer dependency（同伴依赖）**：npm 里的一种依赖：一个包不把某个搭配用的包带在身边，而是希望用它的项目自己装。写成可选的（optional）以后，装不装就由用包的人决定。
> - **git 仓库（repository）**：交给 git 管理、由它记录改动历史的一个项目文件夹（第 2 章说过），常常放在网上，比如 GitHub 这个网站。`--git` 和 `github:` 开头的依赖直接从仓库下载，不从公共的包仓库下载。

改清单不用手动编辑，两个工具都有命令替你改。先是 npm 的三条，再是 Cargo 的四条。

```bash
$ npm install lodash              # adds lodash to "dependencies" and installs it
$ npm install --save-dev vitest   # adds vitest to "devDependencies" and installs it
$ npm uninstall lodash            # removes it from package.json and from node_modules
```

```bash
$ cargo add serde_json                # adds serde_json to [dependencies]
$ cargo add --dev pretty_assertions   # adds it to [dev-dependencies]
$ cargo add serde --features derive   # switch a feature on while adding
$ cargo remove serde_json             # removes the line from Cargo.toml
```

npm 的三条：第一条把 `lodash` 写进 `dependencies` 并装好；第二条里的 `--save-dev` 表示“写进 `devDependencies`”，于是 `vitest` 被写进去并装好；第三条把 `lodash` 从 `package.json` 和 `node_modules`（存放装下来的包的文件夹）里删掉。Cargo 的四条：`cargo add serde_json` 把 `serde_json` 写进 `[dependencies]`；`cargo add --dev pretty_assertions` 把它写进 `[dev-dependencies]`；`cargo add serde --features derive` 在添加的同时打开 `derive` 这个 feature；`cargo remove serde_json` 把那一行从 `Cargo.toml` 里删掉。

- **`cargo add` 只改清单（新一点的 Cargo 还会顺手更新锁文件），不下载 crate，也不编译。** 要等你下次运行 `cargo build`、`cargo run` 或 `cargo test` 时才编译。这时要是你的代码还没用上这个 crate，新一点的 Cargo（我用的 1.100 就是）会警告 `unused dependency`（声明了、却没用到的依赖），还建议你删掉它。这条警告不影响运行；暂时还没用上的依赖不要照它删，等代码用上了，警告就没有了。Cargo 没有单独的“安装”这一步：单独运行的 `npm install` 最接近 `cargo fetch`，它只下载；而 `cargo build` 既下载又编译。
- **Cargo 写的是完整的版本号**：`cargo add` 把它当时查到的最新版本一字不差地写进清单，这个例子里写的是 `"1.0.157"`（你运行时查到的版本可能已经不同）；npm 则在它找到的版本号前面加一个 `^`。两种写法表示的都是范围。`cargo add serde_json@1.0.100` 只是把范围的下限挪了挪（锁文件里记下的仍然是 `1.x` 里最新的那个）；要精确锁定某一个版本，得自己写上 `=`：`cargo add serde_json@=1.0.100` 写出来的是 `serde_json = "=1.0.100"`（下一节讲）。
- **本地依赖和 git 依赖，两边都有。** `cargo add my-utils --path ../my-utils` 和 `cargo add my-utils --git https://github.com/user/repo` 对应 `package.json` 里的 `"file:../my-utils"` 和 `"github:user/repo"`。第三张放依赖的表 `[build-dependencies]` 在 npm 里没有对应物：它只给构建脚本 `build.rs` 用，比如一个用来编译 C 代码的 crate（用 `cargo add --build` 添加）。
- **feature（特性）** 是可选的附加功能，由用这个 crate 的人决定开不开，很像 npm 里的可选同伴依赖。crate 的作者声明一些有名字的开关，你在依赖那一行里挑选。“动手试试”那一节的例子要用到 `serde` 的 `derive` 这个 feature，所以它那一行要带上 `features = ["derive"]`（就是上面那种行内表的写法）；`cargo add serde --features derive` 会替你写好。

### 版本要求：`"1"` 是什么意思

> **📖 名词解释**（版本号的词）
> - **语义化版本号（semantic versioning）**：一种通用的版本号写法：`主版本号.次版本号.修订号`（`MAJOR.MINOR.PATCH`）。改动大到和老版本不兼容时，主版本号加一；加了新功能、还兼容时，次版本号加一；只修小毛病时，修订号加一。
> - **`^`（脱字符，caret）和 `~`（波浪号，tilde）**：写在版本号前面的两个符号，都表示“一个范围”，只是范围的大小不一样，见下面的表。
> - **`>=` 和 `<`**：`>=` 读作“不低于”，`<` 读作“低于”，中间的逗号读作“并且”。`>=1.2.3, <2.0.0` 就是“不低于 1.2.3，并且低于 2.0.0”。
> - **预发布版本（pre-release）**：正式版之前先放出来的测试版本，版本号后面带一短横，比如 `2.0.0-rc.1`（`rc` 是 release candidate，候选发布版）。
> - **`*`（星号）**：通配符，意思是“任何版本都行”。

两个生态都用语义化版本号（`MAJOR.MINOR.PATCH`），`^` 和 `~` 在两边的意思相同。光写一个版本号，意思就不同了：

| 你写的 | npm 会安装 | Cargo 接受 |
|---|---|---|
| `1.2.3` | 恰好 `1.2.3` | `>=1.2.3, <2.0.0` |
| `1.2` | `>=1.2.0, <1.3.0` | `>=1.2.0, <2.0.0` |
| `1` | `>=1.0.0, <2.0.0` | `>=1.0.0, <2.0.0` |
| `^1.2.3` | `>=1.2.3, <2.0.0` | `>=1.2.3, <2.0.0` |
| `^0.2.3` | `>=0.2.3, <0.3.0` | `>=0.2.3, <0.3.0` |
| `~1.2.3` | `>=1.2.3, <1.3.0` | `>=1.2.3, <1.3.0` |
| `=1.2.3` | 恰好 `1.2.3` | 恰好 `1.2.3` |

在 Cargo 里，光写一个版本号，其实是一个**脱字符要求**（caret requirement）换了身衣服：`"1.2.3"` 和 `"^1.2.3"` 是一个意思，所以 `cargo add` 不写脱字符。npm 正相反：光写完整版本号就是精确锁定，所以 npm 替你加上 `^`。在 `0.x` 版本里，第二个数字才是“会破坏兼容”的那一个，两个工具都一样：`^0.2.3`（还有 Cargo 里光写的 `"0.2.3"`）允许的范围是 `>=0.2.3, <0.3.0`，连 `0.3.0` 都到不了，更不用说 `1.0.0`。预发布版本（比如 `2.0.0-rc.1`）只有一种要求能匹配它：这个要求自己也写明了同一个 `MAJOR.MINOR.PATCH` 的预发布版本号。还有，在 Cargo 里别用 `*`（“任何版本”）：crates.io 拒绝发布带着它的 crate。

### 动手试试：添加 `serde_json` 并用起来

> **📖 名词解释**（这一节的词）
> - **序列化和反序列化**：把东西打包成文字（或字节），方便保存和运输；再把包拆开、还原回来。把 JSON 文字变成程序里的值是拆包（反序列化），反过来是打包（序列化）。
> - **`serde` 和 `serde_json`**：两个 crate，都是别人写好的库。`serde_json` 认识 JSON 这种文字；`serde` 规定怎样在 JSON 和你自己定义的类型之间来回转换。`serde` 的 `derive` 这个 feature 能让编译器替你写转换的代码。
> - **`#[derive(…)]`**：写在类型上方的一个属性，意思是“编译器，请替我把这部分代码写出来”。它是宏的一种，第 12.1 章会讲。
> - **`Result`、`Ok`、`Err` 和 `?`**：一次操作的成功或失败。成功写作 `Ok(值)`，失败写作 `Err(错误)`；写在调用后面的 `?` 读作“出错就往上交”。第 9 章会细讲。

先运行 `cargo add serde_json`，再运行 `cargo add serde --features derive`。

这两条命令各做了什么？在一个刚用 `cargo new` 建好的项目里运行它们，屏幕上是这样的：

```bash
$ cargo add serde_json
    Updating crates.io index
      Adding serde_json v… to dependencies
             Features:
             …
    Updating crates.io index
     Locking … packages to highest Rust … compatible versions
$ cargo add serde --features derive
    Updating crates.io index
      Adding serde v… to dependencies
             Features:
             + derive
             + serde_derive
             + std
             - alloc
             - rc
             - unstable
```

先约定一件事：这一章的终端输出里，会随时间变化的内容（版本号、你的文件夹路径、花了几秒）用 `…` 代替。上面的输出可以分成三样来看：

- **`Updating crates.io index`**：先去 crates.io 更新一遍“商品目录”，查这个 crate 现在的最新版本。如果你的电脑把下载地址换成了国内的镜像网站，这一行写的是镜像的名字（比如 `rsproxy-sparse`）。
- **`Adding serde_json v… to dependencies`**：把 `serde_json` 写进 `[dependencies]` 表，版本号写的是查到的最新版本。`to dependencies` 换成 `to dev-dependencies`，就是写进了开头那张清单里的 `[dev-dependencies]` 表。
- **`Features:` 下面的清单**：列的是这个 crate 全部的 feature。前面是 `+` 的这次会打开，前面是 `-` 的关着。`serde_json` 没有带 `--features`，打开的只有它默认的 `std`；`serde` 带上了 `--features derive`，所以 `derive` 前面是 `+`。

第一条命令的最后还有一行 `Locking … packages`：Cargo 顺手把这次给每个 crate 选定的版本记进了锁文件 `Cargo.lock`（后面会讲它）。给已经加过的 crate 再打开一个 feature（上面第二条）时没有这一行：这次没有新的 crate 要记进锁文件。到这一步为止，Cargo 既没有下载 crate，也没有编译。

两个 crate 都加进去以后，`Cargo.toml` 里的 `[dependencies]` 表是这样的：

```toml
[dependencies]
serde = { version = "…", features = ["derive"] }
serde_json = "…"
```

`serde` 那一行就是前面说的行内表的写法：除了版本要求，还多了一个 `features` 列表。

```js
// JavaScript —— JSON.parse 返回的是“没有类型”的数据
const text = '{"id": 7, "name": "Ada", "is_active": true}';
const user = JSON.parse(text);            // 只要是格式正确的 JSON，都会被接受
console.log(user.name.toUpperCase());     // ADA
console.log(JSON.stringify(user));        // {"id":7,"name":"Ada","is_active":true}
// JSON.parse("{not json");              // ❌ 抛出一个 SyntaxError（语法错误）
```

```rust
// Rust —— serde_json 把 JSON 文字变成你声明过的类型，也能再变回去
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct User {
    id: u32,
    name: String,
    is_active: bool,
}

fn run() -> Result<(), serde_json::Error> {
    let text = r#"{"id": 7, "name": "Ada", "is_active": true}"#;
    let user: User = serde_json::from_str(text)?;    // 文字必须和这个结构体对得上，否则得到一个 Err
    println!("{} {} {}", user.id, user.name.to_uppercase(), user.is_active);   // 7 ADA true
    println!("{}", serde_json::to_string(&user)?);   // {"id":7,"name":"Ada","is_active":true}
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("invalid JSON: {error}");
    }
}
```

上面这段 JavaScript 代码做的事：`const text = '…'` 把一段 JSON 文字交给名字 `text`。`JSON.parse(text)` 把这段文字拆包，变成一个对象（object：把几个“名字：值”放在一起的东西），交给 `user`。`user.name` 取出里面的 `name`，也就是 `"Ada"`；`.toUpperCase()` 把它全变成大写；`console.log(…)` 把结果打印出来，所以第一行打印 `ADA`。`JSON.stringify(user)` 反过来把 `user` 打包成 JSON 文字，第二行打印的就是它。最后一行故意传进去一段不是 JSON 的文字：`JSON.parse` 会抛出一个 `SyntaxError`（语法错误）。JavaScript 里出了错就这样“抛出异常”（throw），程序停下来，所以那一行只能注释掉。

Rust 这段的不同：先声明一个结构体（struct）`User`，写明有三个字段 `id`、`name`、`is_active`（结构体第 5 章讲过）。`r#"…"#` 是 Rust 的一种字符串写法，叫原始字符串（raw string）：中间的内容原样当作文字，所以 JSON 里的双引号不用另外处理。`serde_json::from_str(text)` 拆包的时候，文字必须和这个结构体对得上，对不上就交回一个 `Err`。`serde_json::to_string(&user)?` 再把 `user` 打包回 JSON 文字。两处 `?` 读作“出错就往上交”：这一步失败了，就把错误交给调用 `run` 的地方。`main` 里的 `if let Err(error) = run()`（`if let` 第 6 章讲过）就是在等它：拿到的是 `Err(error)`，就用 `eprintln!`（第 3 章见过，写到标准错误）把错误打印出来；拿到的是 `Ok(())`，就什么都不做。

`#[derive(Serialize, Deserialize)]` 就是 `derive` 这个 feature 换来的东西：编译器替你写出 JSON 和 `User` 之间互相转换的代码。JavaScript 什么都没声明，所以数据的形状不对，要等到运行时（程序真正跑起来的时候）才发现；这里 `from_str` 同样是在运行的时候检查，区别是文字一对不上，它就立刻交回一个 `Err`。想处理“任意 JSON”，就把它解析成 `serde_json::Value`。

### 第一次运行：`cargo run` 下载和编译了什么

把上面那段 Rust 程序存进 `src/main.rs`，运行 `cargo run`。这是第一次构建，屏幕上会多出很多行（这是 macOS 和 Linux 上的输出；Windows 上 `Running` 那一行写的是 `target\debug\my-app.exe`）：

```bash
$ cargo run
 Downloading crates ...
  Downloaded itoa v…
  Downloaded proc-macro2 v…
  …
   Compiling proc-macro2 v…
  …
   Compiling my-app v0.1.0 (…)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in …s
     Running `target/debug/my-app`
7 ADA true
{"id":7,"name":"Ada","is_active":true}
```

`cargo add` 时没有下载的东西，这时才下载（`Downloading`、`Downloaded`），然后编译（`Compiling`）。你只加了两个 crate，下载下来的却有十来个：`serde` 和 `serde_json` 自己也要用到别的 crate，它们跟着一起来了。全部编译完，`Running` 那一行后面的两行才是你的程序打印的。再运行一次就快了，因为没有东西要重新编译：

```bash
$ cargo run
    Finished `dev` profile [unoptimized + debuginfo] target(s) in …s
     Running `target/debug/my-app`
7 ADA true
{"id":7,"name":"Ada","is_active":true}
```

到底来了哪些 crate？`cargo tree`（`tree` 是“树”）把“谁用了谁”画成一棵树，它就是速查表里对应 `npm ls` 的那条命令：

```bash
$ cargo tree --depth 2
my-app v0.1.0 (…)
├── serde v…
│   ├── serde_core v…
│   └── serde_derive v… (proc-macro)
└── serde_json v…
    ├── itoa v…
    ├── memchr v…
    ├── serde_core v…
    └── zmij v…
```

`--depth 2` 让它只画两层，去掉就是整棵树。最上面的 `my-app` 是你的项目，下面两枝正是你加的两个 crate，每枝再往外长出它们各自要用的 crate。`serde` 下面挂着的 `serde_derive`（后面标着 `proc-macro`，说明它是一种“会写代码的代码”，第 12.1 章会讲）是 `derive` 这个 feature 带来的：不开这个 feature，就没有这一枝。

### 只给测试用的依赖：`[dev-dependencies]` 和测试

> **📖 名词解释**（这一节的词）
> - **测试（test）**：一小段专门的代码。它不参与程序的正常工作，只负责检查另一段代码算得对不对。
> - **测试运行器（test runner）**：替你把所有测试跑一遍，再报告“哪些通过、哪些失败”的程序。
> - **断言（assertion）**：测试里的一句“我断定这件事成立”，比如“结果必须等于 950”。断言不成立，测试就失败。
> - **`#[test]`**：写在一个函数上面的属性，意思是“这是一个测试”。第 14.1 章会细讲测试。

两张清单里都有一栏“只在开发时用”的依赖：npm 的 `devDependencies` 和 Cargo 的 `[dev-dependencies]`，最常见的用处就是测试。npm 这边，常用的做法是装一个测试工具当开发依赖，比如 `npm install --save-dev vitest`。下面是一个最简单的测试，存进 `total.test.js`（vitest 会自己找到名字以 `.test.js` 结尾的文件）：

```js
// JavaScript —— vitest 测试：测试工具 vitest 是一个开发依赖
import { test, expect } from "vitest";

function total(prices) {
  let sum = 0;
  for (const price of prices) {
    sum += price;
  }
  return sum;
}

test("三件商品的总价", () => {
  expect(total([300, 250, 400])).toBe(950);
});
```

上面这段 JavaScript 代码做的事：第一行从 `vitest` 这个包里拿来两个函数，`test` 和 `expect`。`total` 是要检查的函数：它把一列价格加起来，`for` 循环每转一圈，把一件商品的价格加到 `sum` 上，最后把 `sum` 交出来。最后那个 `test("三件商品的总价", () => { … })` 登记了一个测试：名字是引号里的话，要做的事写在后面那个箭头函数里，也就是算出三件商品的总价，再用 `expect(…).toBe(950)` 断言“结果必须是 950”。运行 `npx vitest run`，它会报告 1 个测试通过。

```rust
// Rust —— 测试写在被检查的函数旁边，cargo test 会运行它们
fn total(prices: &[u32]) -> u32 {
    let mut sum = 0;
    for price in prices {
        sum += price;
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::total;

    #[test]
    fn total_adds_up_three_prices() {
        assert_eq!(total(&[300, 250, 400]), 950);
    }
}

fn main() {
    println!("{}", total(&[300, 250, 400]));
}
```

上面这段 Rust 代码做的事：`total` 和 JavaScript 那个是同一个函数，只是写明了类型：`prices: &[u32]` 是借来一段 `u32`（非负整数）的列表，也就是一个切片（第 5 章讲过），算出一个 `u32`。`#[cfg(test)] mod tests { … }` 开了一个专门放测试的小模块，上面那个属性的意思是“只在编译测试时才带上它”，所以平时运行程序时，这个模块里的代码一行也不存在。模块里，`#[test]` 标着的函数就是一个测试；`use super::total;` 从上一层（`super`）把 `total` 拿进来；`assert_eq!(a, b)` 断言 `a` 和 `b` 相等，相当于 `expect(a).toBe(b)`。最后的 `fn main` 让程序本身也能运行，打印 `950`。

和 JavaScript 那段比一比：不用另外装测试工具，`cargo test` 是自带的。那么 Rust 什么时候用得上 `[dev-dependencies]`？测试工具不用加，可有些 crate 能让测试写得更顺手。比如开头那张清单里的 `pretty_assertions`：断言失败时，它把等号两边到底哪里不一样，用颜色标出来。像 vitest 一样，用 `--dev` 把它加进去（先 `cargo new shop` 新建一个项目，把上面那段程序存进去）：

```bash
$ cargo add --dev pretty_assertions
    Updating crates.io index
      Adding pretty_assertions v… to dev-dependencies
             Features:
             + std
             - alloc
             - unstable
    Updating crates.io index
     Locking … packages to highest Rust … compatible versions
```

`to dev-dependencies`：它被写进的是 `[dev-dependencies]` 表。用它的办法是在 `mod tests` 的第一行加上 `use pretty_assertions::assert_eq;`，之后测试里的 `assert_eq!` 就是它的版本，别的地方都不用改。加上以后，对比两条命令的输出（这是 Windows 上的输出，路径里是反斜杠；macOS、Linux 上路径用斜杠，写法略有不同）：

```bash
$ cargo build
   Compiling shop v0.1.0 (…)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in …s
$ cargo test
 Downloading crates ...
  …
   Compiling diff v…
   Compiling yansi v…
   Compiling pretty_assertions v…
   Compiling shop v0.1.0 (…)
    Finished `test` profile [unoptimized + debuginfo] target(s) in …s
     Running unittests src\main.rs (…)

running 1 test
test tests::total_adds_up_three_prices ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in …
```

`cargo build` 只编译你的程序，`pretty_assertions` 和它自己用到的两个 crate（`diff`、`yansi`）根本没出现；`cargo test` 才把它们编译进来。开发依赖就是这样：只在编译测试时才带上。反过来，要是把 `use pretty_assertions::assert_eq;` 写在测试模块外面，`cargo run` 会报错说找不到这个 crate（就是下面“常见错误”里的 `E0432`），`cargo test` 却能通过，只多一条“这个导入没用上”的警告。所以只有测试才用的 crate，放进 `[dev-dependencies]`；程序本身要用的 crate，必须放进 `[dependencies]`。

### 文件都放在哪里：`node_modules`、`target/` 和 `Cargo.lock`

> **📖 名词解释**（这一节的词）
> - **`node_modules`**：npm 的文件夹，放在项目里面，装下来的包都复制到这里。
> - **`target/`**：Cargo 的文件夹，也放在项目里面，编译出来的东西都放这里。
> - **git 仓库、提交和 `.gitignore`**：git 是一个帮你记录文件改动历史的工具；交给它管理、由它记录改动历史的那个文件夹，叫 git 仓库（第 2 章说过）。“提交”（commit）是把当前这一版存进 git 的记录里。`.gitignore` 是一张名单，写着哪些文件不要存进记录，因为它们随时能重新生成。
> - **解析依赖**：把你写的所有版本要求和网上能找到的版本放在一起，算出每个包、每个 crate 到底用哪一个版本，让它们互不冲突。你的项目用到依赖，依赖又用到别的依赖，这样一层一层展开，叫作依赖树。算出来的结果写进锁文件。
> - **校验和（checksum）**：根据文件内容算出来的一串字符。内容哪怕只变一个字，算出来的校验和就完全不同，所以能用来核对“下载到的东西没被改动过”。
> - **CI（持续集成）**：每次你把代码提交上去，就自动在一台干净的机器上构建、测试一遍的服务。

npm 会把你的项目需要的每一个包（不管是直接用的还是间接用的）都复制进项目里的 `node_modules` 文件夹。Cargo 不把源代码复制进项目：每台电脑上每个 crate 只下载一次，放在 `~/.cargo/registry`（Windows 上是 `C:\Users\your-name\.cargo\registry`），再把所有东西编译进项目里的 `target/` 文件夹：默认是 `target/debug/`，加上 `--release` 就是 `target/release/`。和 `node_modules` 一样，`target/` 是生成出来的，从不提交到 git 仓库（`cargo new` 会把它写进 `.gitignore`），用 `cargo clean` 可以删掉它。

`Cargo.lock` 干的就是 `package-lock.json` 的活。Cargo 第一次解析你的依赖时就写出它：新一点的 Cargo 在 `cargo add` 时就写了，旧一点的要到第一次构建。文件里每个 crate 有一个 `[[package]]` 区块，记着它的精确版本、来源和校验和，你的依赖的依赖也算在内。你从来不用手动编辑它。从那以后，只要记下的版本仍然满足 `Cargo.toml`，Cargo 就一直用它们；你添加一个依赖时，只有那一部分会重新解析。有两条命令要紧：

- **`cargo update`** 就是 `npm update`：每个 crate 都挪到它的版本要求允许的最新版本；`cargo update serde_json --precise 1.0.157` 把一个 crate 挪到某一个版本，前提是这个版本仍在它的版本要求允许的范围里。想知道哪些依赖出了新版本，npm 有 `npm outdated`；Cargo 没有内置的对应命令，要靠别人写的第三方工具，比如 `cargo outdated`（不是自带的，得先 `cargo install --locked cargo-outdated`）。
- **`cargo build --locked`** 是最接近 `npm ci` 的做法（`npm ci` 严格按 `package-lock.json` 安装，装之前先清空 `node_modules`）：`Cargo.lock` 不存在，或者它需要改动，构建就停下来并报错。在 CI 里用它，因为那里你要的正是提交上去的那些版本。

> **💡 生活比喻**
> 一本菜谱（库）里写着“要用面粉”，还对面粉提了要求。写菜谱的人自己试做时，买的是哪个牌子的面粉，记在他自己的购物小票上。你照着菜谱做一整桌菜（应用程序）时，买哪个牌子的面粉，由你自己的购物小票决定，他的小票管不着你。你的小票只有一张，上面列着这桌菜要用到的所有东西，包括菜谱里提到的面粉。
>
> 对应到程序里：菜谱是库，它对面粉的要求是它清单里的版本范围，写菜谱的人的小票是库自己的锁文件；你那张小票是最顶上的锁文件（`Cargo.lock` 或 `package-lock.json`），只有它说了算。

**库和应用程序。** 在两个世界里，都只有依赖树最顶上的那一份锁文件算数。当你的 npm 包或 crate 被别人当作依赖安装时，它自己的锁文件会被忽略；外面的世界只看得到它清单里的那些范围。由此得到一条规则和一个选择：

- **应用程序**（一个可运行的程序、一个网站后台、一个命令行工具）应该总是提交它的锁文件，这样每台电脑、每一次 CI 运行构建出来的都是同样的版本。`cargo new` 不会忽略 `Cargo.lock`（不会把它写进 `.gitignore`）。
- **库**的锁文件可以提交，也可以不提交。用这个库的项目会忽略它，所以 Cargo 的文档把决定权留给你；提交了，仍然能让这个库自己的构建和测试每次都一样。npm 的文档则建议不管怎样都提交 `package-lock.json`。

### 运行东西：`npm run`、`npx` 和它们在 Cargo 里的对应物

> **📖 名词解释**（这一节的词）
> - **脚本（script）**：预先写好的、起了名字的一段命令，比如“启动项目”“做代码检查”。
> - **对象（object）**：JavaScript 里把几个“名字：值”配对放在一起的东西。`package.json` 里的 `scripts` 就是一个对象，每一项是一个脚本。
> - **别名（alias）**：给一条长长的命令起的简称。
> - **`PATH`**：操作系统查找命令的一串文件夹。哪个文件夹在 `PATH` 里，它里面的程序就能直接敲名字运行。
> - **格式化工具和代码检查工具**：格式化工具（formatter）把代码的缩进、空格整理成统一的样式；代码检查工具（linter）找出写得不对劲的地方，这件事叫 lint（代码检查）。Rust 的分别是 rustfmt 和 Clippy。
> - **工具链（toolchain）**：安装 Rust 时一起装上的一整套工具，编译器、Cargo、rustfmt、Clippy 都在里面。
> - **`npx`**：npm 自带的一个命令，用来临时运行某个包里的程序。

`npm run <名字>` 运行 `package.json` 里 `scripts` 对象的一项，比如 `"start": "node index.js"`（启动项目）或 `"lint": "eslint ."`（做代码检查）。Cargo 没有 scripts 对象：它的内置子命令包揽了标准的活儿，你也可以把快捷方式添加成**别名**（alias），写进项目里一个叫 `.cargo/config.toml` 的文件。

```toml
# .cargo/config.toml — project-wide settings for Cargo; aliases live here
[alias]
start = "run"                                 # `cargo start` runs `cargo run`
lint = "clippy --all-targets -- -D warnings"  # `cargo lint` runs clippy with these options
```

```bash
$ npm start              # start and test are so common that `run` may be left out
$ cargo start            # the alias from above
$ cargo run              # builds the binary from src/main.rs if needed, then runs it
$ cargo run --release    # the optimised build, from target/release
$ cargo run -- Ada 42    # everything after -- goes to your program
$ cargo test             # the built-in test runner
```

上面那张 TOML 表定义了两个别名：`cargo start` 运行的其实是 `cargo run`；`cargo lint` 运行的是 Clippy，还带上后面那一串选项。npm 的 `start` 和 `test` 太常用了，所以 `run` 可以省掉，直接写 `npm start`。

npm 脚本可以按名字直接调用开发依赖的可执行程序（`eslint`、`vitest`），因为脚本运行期间，npm 会把 `node_modules/.bin` 加进 `PATH`。Rust 的格式化工具和代码检查工具是跟着工具链一起装的，就是 `cargo fmt` 和 `cargo clippy`，所以它们不需要任何开发依赖。别名顶替不了内置命令：一个叫 `test` 或 `build` 的别名会被 Cargo 忽略，并给出警告。别名后面敲的任何东西都会传下去：`cargo start --release` 运行的就是 `cargo run --release`。

`npx create-vite my-app`（`create-vite` 是一个用来生成网页项目初始文件的工具）把一个包里的程序运行一次，`package.json` 保持不变；遇到项目里没有的包，`npx` 会先问你要不要下载。Cargo 没有内置的对应命令。最接近的是 `cargo install --locked bacon`（`bacon` 是一个你改代码时自动反复检查代码的工具），它其实对应的是 `npm install -g typescript`（`-g` 表示“全局安装”）：`--locked` 让这次构建严格按 bacon 自己的 `Cargo.lock` 里记的版本来；它从源代码把工具编译出来，比 npm 的下载慢，然后把它放进 `~/.cargo/bin`，所有项目都能用。只想运行一次某个东西，就把它的仓库克隆（clone，复制一份到你的电脑上）下来，在那里面用 `cargo run`。

### 注册表与发布

> **📖 名词解释**（这一节的词）
> - **注册表（registry）**：网上存放所有包的公共仓库，包管理器从这里下载包。npm 的注册表就叫 npm 注册表，Cargo 默认用的是 crates.io。
> - **命名空间（namespace）**：名字所在的“范围”。同一个范围里，不能有两个同名的包或 crate。
> - **文档（documentation）**：说明一个包或 crate 怎么用的网页。API 文档列出它对外提供了哪些类型和函数；`docs.rs` 这个网站会替 crates.io 上发布的每个版本自动生成它。
> - **登录（login）**：用你的账号证明“你是你”。发布之前要先登录。
> - **私有注册表**：只对公司内部开放的注册表，要用密码才能访问。

npm 从 npm 注册表下载；Cargo 默认从 crates.io 下载。两边存放的都是开源的代码：npm 那边是包，crates.io 那边是 crate。任何人注册一个账号以后都能往上发布。有三处不同值得知道：

- **名字。** npm 有作用域（scope），比如 `@babel/core` 表示“`babel` 这个组织名下的 `core` 包”；crates.io 只有一个平铺的命名空间，所以相关的 crate 共用一个前缀：`serde`、`serde_json`、`serde_derive`。
- **文档。** crates.io 给每一个发布过的版本都链接到 `docs.rs`，那里的 API 文档是自动生成的。
- **私有注册表。** 两个工具都可以改成从公司内部的注册表下载（npm 用 `.npmrc`，Cargo 用 `.cargo/config.toml`）。

登录以后（`npm login`、`cargo login`），两边发布都只要一条命令，前提是给你的 npm 包或 crate 定的 `version` 还没有被人用过：两个注册表都不允许覆盖一个已经发布的版本。`"private": true` 和 `publish = false` 会让 `npm publish` 和 `cargo publish` 拒绝发布它。发布之前两边做的事不一样：`npm publish` 会自动运行 `package.json` 里名字固定的几个脚本（比如 `prepublishOnly`，很多人在它里面再跑一遍测试）；`cargo publish` 没有这样的发布脚本，它在上传前先把打好的包单独构建一遍，确认它能编译。`cargo publish --dry-run` 就是把这些检查原样跑一遍，只是不上传。

一个版本发布以后才发现是坏的，两边各有处理的命令。`cargo yank my-crate@1.0.1` 把这个版本藏起来，新项目找不到它了，但它仍然可以下载，所以 `Cargo.lock` 里已经记着它的项目还能继续构建。`npm unpublish my-package@1.0.1` 把这个版本从注册表里删掉。`npm deprecate my-package@1.0.1 "broken on Windows"` 只是在别人安装它的时候打印一条警告。

> **💡 生活比喻**
> 一批酱油出厂以后才发现有问题。厂家可以把它从货架上撤下来，但已经买回家的人照用不误；也可以把这批货彻底销毁，谁也拿不到了；或者只在瓶子上贴一张“这一批有问题”的告示，买的人照样能买，只是会看到提醒。
>
> 对应到程序里：一批酱油是一个版本（比如 `1.0.1`）；货架是注册表，新项目从上面找包、找 crate；三种做法依次是 `cargo yank`、`npm unpublish` 和 `npm deprecate`。“已经买回家的人照用”对应的是：锁文件里已经记着这个版本的项目，还能继续下载它、构建它。

### 常见错误

这一章的报错，多半出在“代码”和“清单”对不上：代码用到的 crate，清单里没有；或者清单里有，feature 没打开。

**错误一：代码里用了 crate，清单里却没有它。**

下面这个程序想判断一段文字里有没有数字。`regex` 是 Rust 里处理正则表达式的 crate（正则表达式是一种描述“文字长什么样”的记法，`[0-9]+` 的意思是“一个或多个数字”）。程序写好了，却忘了运行 `cargo add regex`：

```rust,ignore
// Rust —— ❌ 用了 regex 这个 crate，却没有运行 cargo add regex
use regex::Regex;

fn main() {
    let pattern = Regex::new(r"[0-9]+").unwrap();
    println!("{}", pattern.is_match("abc123"));   // 想打印 true
}
```

运行 `cargo build`，得到的是：

```text
error[E0432]: unresolved import `regex`
 --> src/main.rs:2:5
  |
2 | use regex::Regex;
  |     ^^^^^ use of unresolved module or unlinked crate `regex`
  |
  = help: if you wanted to use a crate named `regex`, use `cargo add regex` to add it to your `Cargo.toml`
```

为什么错：Rust 不会替你猜“他大概想用哪个 crate”，也不会替你下载。代码里出现的每一个 crate，都得先在 `Cargo.toml` 里登记，编译器才把它交给你用。报错里的 `unresolved import`（找不到这个导入）和 `unlinked crate`（没链接进来的 crate）说的都是这件事。要是这一章的例子你只运行了 `cargo add serde_json`、忘了 `serde`，第一条就是同一个错误码 `E0432`，只是名字换成了 `serde`（后面还会跟着别的报错，先管第一条）。

只看箭头和最后那行 `= help:`：编译器把要敲的命令原样写出来了。照着做：

```bash
$ cargo add regex
    Updating crates.io index
      Adding regex v… to dependencies
             Features:
             …
    Updating crates.io index
     Locking … packages to highest Rust … compatible versions
$ cargo run
 Downloading crates ...
  …
   Compiling regex v…
  …
   Compiling digits v0.1.0 (…)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in …s
     Running `target/debug/digits`
true
```

（`digits` 是这个项目自己的名字。）代码一个字都没改，改的是清单。以后看到 `E0432`，或者 `E0433`（同样是找不到 crate，只是出在没写 `use`、直接写 `regex::Regex::new(…)` 的地方），先找 `= help:` 那一行。

**错误二：加了 `serde`，却没打开 `derive` 这个 feature。**

第二种错更隐蔽：清单里明明有 `serde`，编译器却说找不到 `Serialize`。比如你自己手改了 `Cargo.toml`，写的是：

```toml
[dependencies]
serde = "1"
serde_json = "1"
```

然后运行“动手试试”里的那段程序。`cargo build` 的第一条报错是这样的（`…` 处省略了另外几行编译信息和一个很长的路径）：

```bash
$ cargo build
   Compiling serde v…
  …
error: cannot find derive macro `Serialize` in this scope
   --> src/main.rs:4:17
    |
  4 | #[derive(Debug, Serialize, Deserialize)]
    |                 ^^^^^^^^^
    |
note: `Serialize` is a trait, not a derive macro
   --> …\serde_core-…\src\ser\mod.rs:234:1
    |
234 | pub trait Serialize {
    | ^^^^^^^^^^^^^^^
    = help: consider implementing `Serialize` for your type manually
```

为什么错：`serde` 这个 crate 确实到了，可“让编译器替你写转换代码”这部分不在它的默认功能里，要打开 `derive` 这个 feature 才有。编译器只看到一个同名的 trait（能力清单，第 10 章会讲）叫 `Serialize`，看不到同名的派生宏，所以报 `cannot find derive macro`（找不到派生宏）。它建议你“自己动手给这个类型实现 `Serialize`”：别照做，那要写很长一段代码；真正的原因是 feature 没开。

改法是回到 `cargo add`，给已经加过的 crate 再打开一个 feature。它会把那一行改成行内表的写法：

```bash
$ cargo add serde --features derive
    Updating crates.io index
      Adding serde v1 to dependencies
             Features as of v1.0.0:
             + derive
             + serde_derive
             + std
             - alloc
             - collections
             - playground
             - rc
             - unstable
```

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

这次的输出和前面略有不同：`Adding serde v1` 里的 `1`，照抄的是你写的版本要求；`Features as of v1.0.0` 是说，`"1"` 没有写全三段，这个范围最早能接受的版本是 1.0.0，Cargo 列的是那个老版本的 feature 清单。看一眼 `derive` 前面是 `+` 就够了。

以后看到 `cannot find derive macro`，而那个 crate 明明已经加了，先想一想：它的 feature 打开了没有？`cargo info crate 名字` 能列出它的全部 feature（见下面的“深入一点”）。

还有一个第 2 章说过的小坑：在错的文件夹里运行 `cargo`，会得到一条以 `error: could not find` 开头、以 `or any parent directory` 结尾的报错。先 `cd` 进项目文件夹，再运行命令。

### 深入一点：feature 背后是什么

> **💡 生活比喻**
> 买烤箱时，除了裸机，厂家还提供一串可选配件：旋转烤叉、蒸汽盒、内置温度计。每个配件有名字，你按需要勾选。厂家另外定了一套“出厂默认”，比如默认带烤盘；写着“不要默认”的人，才能只买裸机。一栋楼里几户人家合用同一台烤箱：只要有一户勾了烤叉，这台烤箱就装着烤叉，谁都用不上“没有烤叉”的那一台。
>
> 对应到程序里：烤箱是一个 crate；可选配件是它的 feature；勾选是依赖那一行里的 `features = […]`；“出厂默认”是默认 feature（default feature）；合用的那台烤箱，是一次构建里只编译一份的这个 crate。

**feature 登记在 crate 自己的清单里。** 一个 crate 的作者在自己的 `Cargo.toml` 里用一张 `[features]` 表登记全部开关。下面是 `serde` 的清单里的一段（我查看时的版本，另外几行省略了）：

```toml
[features]
default = ["std"]
derive = ["serde_derive"]
```

`derive = ["serde_derive"]` 读作“打开 `derive`，就带上 `serde_derive`”：后者是 `serde` 的一个可选依赖，不开就不要。`default = ["std"]` 读作“默认打开 `std`”：依赖那一行没有写 `default-features = false`，`std` 就是开着的。前面“第一次运行”一节里，`cargo tree --depth 2` 的输出中挂在 `serde` 下面的 `serde_derive`，就是这一行带进来的。

在 `serde` 的源代码里，把 `Serialize` 和 `Deserialize` 两个宏转手交出来的那一行，头上顶着 `#[cfg(feature = "serde_derive")]`。`#[cfg(…)]` 是一个带条件的开关：括号里的条件成立，这一行才被编译进去；不成立，就当它没有。打开一个 feature，真正做的就是让这样几段代码从“不存在”变成“存在”。所以 feature 没开时，编译器找不到那个宏。

**默认 feature，和“只要裸机”。** 依赖那一行没写 `default-features = false`，默认 feature 就是打开的，哪怕你另外写了 `features = […]`。想看一个 crate 有哪些 feature、哪些是默认的，用 `cargo info`（docs.rs 上每个 crate 的页面里也有 Feature flags 一栏）：

```bash
$ cargo info serde
serde #serde #serialization #no_std
A generic serialization/deserialization framework
version: …
license: MIT OR Apache-2.0
rust-version: …
documentation: https://docs.rs/serde
homepage: https://serde.rs
repository: https://github.com/serde-rs/serde
crates.io: https://crates.io/crates/serde/…
features:
 +default      = [std]
  std          = [serde_core/std]
  alloc        = [serde_core/alloc]
  derive       = [serde_derive]
  rc           = [serde_core/rc]
  serde_derive = [dep:serde_derive]
  unstable     = [serde_core/unstable]
note: to see how you depend on serde, run `cargo tree --invert serde@…`
```

`features:` 下面每一行是一个 feature，等号右边是它会连带打开的东西；前面带 `+` 的 `default` 是默认 feature，它只包含 `std`。`serde_derive = [dep:serde_derive]` 这一行有点特别：它不是作者另外起的开关，而是可选依赖 `serde_derive` 自带的名字（`dep:` 就是“依赖”），打开它就是带上这个依赖。`cargo info` 还顺便告诉你这个 crate 是干什么的、文档在哪里。想连默认的也不要，加 `--no-default-features`，清单里那一行就多出 `default-features = false`；想一次打开好几个，用逗号隔开：`--features a,b`。

**打开了哪些，`cargo tree` 知道。** feature 会一层带一层：打开一个，可能连带打开它列出的别的 feature，再连带拉进新的 crate。给 `cargo tree` 加上 `-e features`，就能看清楚：

```bash
$ cargo tree -e features -i serde --depth 1
serde v…
├── serde feature "default"
├── serde feature "derive"
├── serde feature "serde_derive"
└── serde feature "std"
```

`-i serde`（`i` 是 invert，“反过来”）让树倒过来画：不看 `serde` 用了谁，只看这一次构建里，`serde` 身上开着哪些 feature；`--depth 1` 让它只列一层。四个开关里，`default` 和 `derive` 是你的清单要求的；`serde_derive` 和 `std` 是它们各自带出来的：`derive` 带出 `serde_derive`，`default` 带出 `std`。

**开关只能开，不能关。** 这是 feature 最容易误解的地方。一次构建里，同一个 crate 只编译一份（版本号差得太多、互不兼容的除外，那时它们算两个不同的 crate）。这次构建用得到它的那些地方，只要有一处打开了某个 feature，这个 feature 就是开着的，所有用到它的代码看到的都是打开以后的版本。所以你在自己那一行写 `default-features = false`，只表示“我没有要求默认 feature”；别的 crate 要求了，默认 feature 照样打开。想要的功能，写进 `features` 就一定有；不想要的功能，却没有办法保证它一定没有。

什么时候该开 feature？用到才开。多开一个，往往就多编译几个 crate，程序也可能跟着变大。crate 作者把不是人人都用的功能做成默认关闭的开关，就是这个原因。

### 速查表：npm 命令和它们在 Cargo 里的对应命令

| 任务 | npm | Cargo |
|---|---|---|
| 新建一个项目 | `npm init` | `cargo new`、`cargo init` |
| 添加或删除一个依赖 | `npm install lodash`、`npm uninstall lodash` | `cargo add serde_json`、`cargo remove serde_json` |
| 安装依赖 | `npm install` | `cargo build`（`cargo fetch` 只下载） |
| 严格按锁文件里的版本安装 | `npm ci` | `cargo build --locked` |
| 在允许的范围内更新 | `npm update` | `cargo update` |
| 显示依赖树 | `npm ls` | `cargo tree` |
| 运行和测试 | `npm start`、`npm test` | `cargo run`、`cargo test` |
| 自定义的有名字的命令 | `package.json` 里的 `"scripts"` | `.cargo/config.toml` 里的 `[alias]` |
| 临时运行一个工具 | `npx create-vite` | 没有内置的对应命令 |
| 给所有项目安装一个工具 | `npm install -g typescript` | `cargo install bacon` |
| 发布 | `npm publish` | `cargo publish` |

> 📌 **另请参阅：** [第 8 章 — crate 和模块](ch08-crates-and-modules.md) 讲的是包（package）、库 crate 和二进制 crate 各是什么，以及工作区里的几个包怎样共用一份锁文件；[第 15.1 章 — JS 开发者必备的 crate](ch15-1-essential-crates-for-javascript-developers.md) 更深入地讲 `serde`；[第 16.2 章 — Rust 工具生态](ch16-2-rust-tooling-ecosystem.md) 讲 Clippy、rustfmt、`cargo audit` 和别的工具。官方参考：[Cargo 手册](https://doc.rust-lang.org/cargo/)，尤其是它讲[指定依赖](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html)的那一页；还有 [npm 的语义化版本指南](https://github.com/npm/node-semver)。这一章里带到的测试（`#[test]`、断言、怎样读失败信息）在 [第 14.1 章 — 测试](ch14-1-testing.md) 里细讲。

---

## 练习

<details>
<summary><strong>🏋️ 练习：加一个依赖，读一份成绩单</strong>（点击展开）</summary>

**挑战**：下面这段 JSON 文字是一份成绩单：整个是一个数组，每一项是一个对象。新建一个项目，加上这一章用过的两个 crate，把它读进 Rust，再算出最高分。

```json
[{"name": "Ada", "points": 91}, {"name": "Grace", "points": 97}, {"name": "Linus", "points": 85}]
```

1. 用 `cargo new scores` 新建项目，进入 `scores` 文件夹，再用两条命令添加依赖：`cargo add serde_json` 和 `cargo add serde --features derive`。
2. 定义结构体 `Score`，两个字段：`name`（`String`）和 `points`（`u32`），带上 `#[derive(Debug, Serialize, Deserialize)]`。
3. 把上面那段文字读成一个 `Vec<Score>`；读不进来时，像这一章的例子那样把错误打印出来。
4. 写函数 `fn highest(scores: &[Score]) -> u32`，返回最高分；列表是空的就返回 0。
5. 打印成绩单里有几个人，另起一行打印最高分。
6. 写一个测试，检查 `highest` 在空列表上返回 0（空列表写成 `&[]`，第 7 章的练习用过）。运行 `cargo test`，要全部通过。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— src/main.rs
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Score {
    name: String,
    points: u32,
}

fn highest(scores: &[Score]) -> u32 {
    let mut top = 0;
    for score in scores {
        if score.points > top {
            top = score.points;
        }
    }
    top
}

fn run() -> Result<(), serde_json::Error> {
    let text = r#"[{"name": "Ada", "points": 91}, {"name": "Grace", "points": 97}, {"name": "Linus", "points": 85}]"#;
    let scores: Vec<Score> = serde_json::from_str(text)?;
    println!("{}", scores.len());     // 3
    println!("{}", highest(&scores)); // 97
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("invalid JSON: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::highest;

    #[test]
    fn an_empty_report_has_no_points() {
        assert_eq!(highest(&[]), 0);
    }
}
```

`cargo run` 打印 `3` 和 `97`，`cargo test` 报告 1 个测试通过。

**关键要点**：添加 crate 分两步：先用 `cargo add` 写进清单，代码里才能 `use` 它；要用 `#[derive(Serialize, Deserialize)]`，`serde` 就得带着 `derive` 这个 feature。JSON 是一个数组、每一项是一个对象时，对应的 Rust 类型是 `Vec<结构体>`，`from_str` 会一项一项地照着结构体检查。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：修好一份写错的 `Cargo.toml`</strong>（点击展开）</summary>

**挑战**：下面是一个项目的 `Cargo.toml` 和 `src/main.rs`。程序本身没有错，清单有两处错。先运行、读报错，再只改 `Cargo.toml`，让 `cargo run` 和 `cargo test` 都通过。

```toml
[package]
name = "quiz"
version = "0.1.0"
edition = "2024"

[dependencies]
serde = "1"

[dev-dependencies]
serde_json = "1"
```

```rust
// Rust —— src/main.rs
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Question {
    prompt: String,
    answer: u32,
}

fn run() -> Result<(), serde_json::Error> {
    let text = r#"[{"prompt": "6 乘 7", "answer": 42}]"#;
    let questions: Vec<Question> = serde_json::from_str(text)?;
    println!("{} {}", questions[0].prompt, questions[0].answer);
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("invalid JSON: {error}");
    }
}
```

1. 用 `cargo new quiz` 新建项目，把上面两段内容分别存成 `Cargo.toml` 和 `src/main.rs`。
2. 运行 `cargo run`。只看第一条报错，想一想它对应清单里的哪一行。
3. 再运行 `cargo test`，比较一下：哪些报错不见了，哪些还在？不见了的那几个说明了什么？
4. 只改 `Cargo.toml`（代码一个字不动），让 `cargo run` 打印 `6 乘 7 42`。
5. 在 `src/main.rs` 末尾加一个测试模块，写一个测试：把同样的 JSON 读成 `Vec<Question>`，断言第一项的 `answer` 是 42。运行 `cargo test`，要全部通过。

<details>
<summary>🔑 参考答案</summary>

改好的 `Cargo.toml`：

```toml
[package]
name = "quiz"
version = "0.1.0"
edition = "2024"

[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

两处错是：`serde` 没有打开 `derive` 这个 feature，所以 `cargo run` 和 `cargo test` 都报 `cannot find derive macro`；`serde_json` 被放进了 `[dev-dependencies]`，而程序本身（不是测试）要用它，所以 `cargo run` 报找不到 `serde_json`，`cargo test` 却不报：开发依赖只在编译测试时才带上。`cargo test` 那一次还会多一条 `E0277`，说 `Question` 没有实现 `Deserialize` 这个 trait：它和 `cannot find derive macro` 是同一个原因，feature 打开以后也一起消失。把 `serde_json` 挪到 `[dependencies]`，再把 `serde` 那一行改成行内表的写法，就好了。

第 5 步做完以后，`src/main.rs` 是下面这样（前半段和题目里的一样，只多了末尾的测试模块）：

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Question {
    prompt: String,
    answer: u32,
}

fn run() -> Result<(), serde_json::Error> {
    let text = r#"[{"prompt": "6 乘 7", "answer": 42}]"#;
    let questions: Vec<Question> = serde_json::from_str(text)?;
    println!("{} {}", questions[0].prompt, questions[0].answer);
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("invalid JSON: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::Question;

    #[test]
    fn reads_the_first_question() {
        let text = r#"[{"prompt": "6 乘 7", "answer": 42}]"#;
        let questions: Vec<Question> = serde_json::from_str(text).unwrap();
        assert_eq!(questions[0].answer, 42);
    }
}
```

`cargo test` 报告 1 个测试通过。

**关键要点**：读报错先看第一条，再到清单里找对应的那一行：找不到 crate，是没登记，或者登记错了表；找不到派生宏，是 feature 没打开。`cargo run` 报错而 `cargo test` 不报，多半是那个 crate 被放进了 `[dev-dependencies]`。

</details>
</details>

***
