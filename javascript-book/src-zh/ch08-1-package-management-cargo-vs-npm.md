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

两张清单说的是同一件事。最上面是项目自己的名字（`name`，都是 `my-app`）和版本号（`version`，都是 `0.1.0`）。Cargo 清单里的 `publish = false` 和 npm 清单里的 `"private": true` 意思差不多：这个项目是自己用的，不发布到网上，`cargo publish` 会拒绝它。`dependencies` 是项目运行时要用的包，这里只有 `lodash`（一个常用的工具包）；`devDependencies` 是只有开发的时候才用的包，这里是测试工具 `vitest`。Cargo 清单里的 `[dependencies]` 就是 `dependencies`，`[dev-dependencies]` 就是 `devDependencies`：里面是只给这个项目的开发者用的依赖，比如测试工具和代码检查工具。有两样东西是新的：

- **TOML 代替了 JSON。** 一个 `[表名]` 开头的行开始一张表；表里面每一行都是 `键 = 值`。一个依赖如果要带选项，就写成一张行内表，像 `serde = { version = "1", features = ["derive"] }` 这样。
- **`edition`** 字段说明这个项目是按 Rust 的哪一个版次（edition）写的。版次是 Rust 每隔几年更新一次的一套语言规则，`cargo new` 会替你填上当前的那一个。这里没有 `main` 或 `exports` 字段：Cargo 按文件名去找库（`src/lib.rs`）和程序（`src/main.rs`）。这个目录结构第 8 章讲过。

### 添加和删除依赖

> **📖 名词解释**（这一节的词）
> - **终端和命令提示符**：终端（terminal）是一个敲命令的窗口。每一行开头的 `$` 是命令提示符，表示“后面是你要敲的命令”，敲的时候不用输入它；`#` 后面是说明，也不用敲。
> - **下载和编译**：下载是把包或 crate 的源代码从网上拿到你的电脑上；编译（compile）是把源代码翻译成计算机能直接运行的程序。
> - **feature（特性）**：一个 crate 里可选的附加功能。crate 的作者把它做成一个有名字的开关，用这个 crate 的人决定要不要打开。
> - **peer dependency（同伴依赖）**：npm 里的一种依赖：一个包不把某个搭配用的包带在身边，而是希望用它的项目自己装。写成可选的（optional）以后，装不装就由用包的人决定。
> - **git 仓库（repository）**：放在网上（比如 GitHub 这个网站）的一个项目的全部源代码。`--git` 和 `github:` 开头的依赖直接从仓库下载，不从公共的包仓库下载。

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

- **`cargo add` 只改 `Cargo.toml`，不下载，也不编译。** 要等你下次运行 `cargo build`、`cargo run` 或 `cargo test` 时才编译。Cargo 没有单独的“安装”这一步：单独运行的 `npm install` 最接近 `cargo fetch`，它只下载；而 `cargo build` 既下载又编译。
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

在 Cargo 里，光写一个版本号，其实是一个**脱字符要求**（caret requirement）换了身衣服：`"1.2.3"` 和 `"^1.2.3"` 是一个意思，所以 `cargo add` 不写脱字符。npm 正相反：光写完整版本号就是精确锁定，所以 npm 替你加上 `^`。在 `0.x` 版本里，第二个数字才是“会破坏兼容”的那一个，两个工具都一样：`^0.2.3`（还有 Cargo 里光写的 `"0.2.3"`）允许的范围到 `0.3.0` 为止，到不了 `1.0.0`。预发布版本（比如 `2.0.0-rc.1`）只有一种要求能匹配它：这个要求自己也写明了同一个 `MAJOR.MINOR.PATCH` 的预发布版本号。还有，在 Cargo 里别用 `*`（“任何版本”）：crates.io 拒绝发布带着它的 crate。

### 动手试试：添加 `serde_json` 并用起来

> **📖 名词解释**（这一节的词）
> - **JSON**：一种把数据写成文字的通用格式，长这样：`{"id": 7, "name": "Ada"}`。花括号里是“名字：值”一对一对的，用逗号隔开。
> - **序列化和反序列化**：把东西打包成文字（或字节），方便保存和运输；再把包拆开、还原回来。把 JSON 文字变成程序里的值是拆包（反序列化），反过来是打包（序列化）。
> - **`serde` 和 `serde_json`**：两个 crate，都是别人写好的库。`serde_json` 认识 JSON 这种文字；`serde` 规定怎样在 JSON 和你自己定义的类型之间来回转换。`serde` 的 `derive` 这个 feature 能让编译器替你写转换的代码。
> - **`#[derive(…)]`**：写在类型上方的一个标注，意思是“编译器，请替我把这部分代码写出来”。它是宏的一种，第 12.1 章会讲。
> - **`Result`、`Ok`、`Err` 和 `?`**：一次操作的成功或失败。成功写作 `Ok(值)`，失败写作 `Err(错误)`；写在调用后面的 `?` 读作“出错就往上交”。第 9 章会细讲。

先运行 `cargo add serde_json`，再运行 `cargo add serde --features derive`。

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

上面这段 JavaScript 代码做的事：`const text = '…'` 把一段 JSON 文字交给名字 `text`。`JSON.parse(text)` 把这段文字拆包，变成一个对象（object：把几个“名字：值”放在一起的东西），交给 `user`。`user.name` 取出里面的 `name`，也就是 `"Ada"`；`.toUpperCase()` 把它全变成大写；`console.log(…)` 把结果打印出来，所以第一行打印 `ADA`。`JSON.stringify(user)` 反过来把 `user` 打包成 JSON 文字，第二行打印的就是它。最后一行故意传进去一段不是 JSON 的文字，`JSON.parse` 会抛出一个 `SyntaxError`（语法错误）。JavaScript 里出错的方式叫“抛出异常”（throw），所以那一行只能注释掉。

Rust 这段的不同：先声明一个结构体（struct）`User`，写明有三个字段 `id`、`name`、`is_active`（结构体第 5 章讲过）。`serde_json::from_str(text)` 拆包的时候，文字必须和这个结构体对得上，对不上就交回一个 `Err`。`serde_json::to_string(&user)?` 再把 `user` 打包回 JSON 文字。

`#[derive(Serialize, Deserialize)]` 就是 `derive` 这个 feature 换来的东西：编译器替你写出 JSON 和 `User` 之间互相转换的代码。JavaScript 什么都没声明，所以数据的形状不对，要等到运行时（程序真正跑起来的时候）才发现；这里 `from_str` 会立刻返回一个 `Err`。想处理“任意 JSON”，就把它解析成 `serde_json::Value`。

### 进阶：`cargo add` 打印的那几行是什么意思

“动手试试”那一节让你运行了两条 `cargo add`。屏幕上刷出来的不是一行，是十几行英文。这一节告诉你它们各是什么意思。想亲眼看一遍，就在你运行那两条命令的那个项目里再各运行一次。它可以是第 2 章的 `hello` 项目，也可以是你自己的项目。多运行一次没有坏处。

> **📖 名词解释**（这一节的词）
> - **crates.io**：一个网站。别人写好的 crate 都放在那里，给大家下载。npm 的包放在一个叫 npm 注册表的网站里，crate 就放在 crates.io 上。
> - **index（索引）**：crates.io 上的一张总表。每个 crate 有哪几个版本，都记在上面。cargo 想知道一个 crate 最新的版本号，先去查这张表。这里的 index 不是文件夹。

先约定一件事。下面的屏幕输出里，花了几秒、你的文件夹路径，都用 `…` 代替。crate 的版本号是作者当时屏幕上的，你的可能不同。第一条命令，和它打出来的字：

```bash
$ cargo add serde_json
    Updating crates.io index
      Adding serde_json v1.0.158 to dependencies
             Features:
             + std
             - alloc
             …
    Updating crates.io index
     Locking 11 packages to highest Rust 1.100.1 compatible versions
```

`…` 那里省略了六行。每一行都是一个 feature 的名字，前面都带着 `-`。`Updating crates.io index` 在这条命令的输出里出现了两次。出现两次是正常的，后一次紧挨着 `Locking` 那行。`Locking 11 packages to highest Rust 1.100.1 compatible versions` 的意思是“给 11 个 crate 各挑一个最高的版本”。范围是 Rust 1.100.1 能用的那些。`1.100.1` 是作者电脑上 Rust 的版本。`11` 跟你的电脑有关，都可能和你的不同。

第二条命令，和它的输出：

```bash
$ cargo add serde --features derive
    Updating crates.io index
      Adding serde v1.0.230 to dependencies
             Features:
             + derive
             + serde_derive
             …
```

两条命令的输出，都分成三样来看：

- **`Updating crates.io index`**：去 crates.io 更新一遍总表。查这个 crate 现在最新的版本号。你的电脑要是设置了镜像网站，这一行写的是镜像的名字。镜像网站是把 crates.io 复制一份、放到离你近一些地方的网站。
- **`Adding serde_json v1.0.158 to dependencies`**：把 `serde_json` 写进 `[dependencies]` 那张表。`v` 后面是查到的最新版本号。写成 `to dev-dependencies`，就是写进了 `[dev-dependencies]` 表。
- **`Features:` 下面的清单**：列的是这个 crate 全部的 feature。前面是 `+` 的，这次会打开。前面是 `-` 的，关着。

`serde_json` 那条命令没带 `--features`，打开的只有默认的 `std`。`serde` 那条带了 `--features derive`，所以 `derive` 的前面是 `+`。`serde_derive` 没被点名，前面也是 `+`，它是被 `derive` 连带打开的。

第一条命令的最后还有一行 `Locking 11 packages …`。它的意思是：cargo 顺手把这次给每个 crate 选定的版本，记进了锁文件 `Cargo.lock`。前面说过 `cargo add` 只改 `Cargo.toml`。那句话说的是依赖清单：它不去下载，也不去编译。新一点的 cargo 还会顺手更新锁文件，就是这一行。锁文件就是前面比喻里的那张小票，后面“文件都放在哪里”那一节会讲它。没有新的 crate 要记，就没有这一行。`11` 个里已经包括了 `serde_derive` 和它要用的 `syn`。所以第二条命令只是打开了开关，后面没有这一行。记过版本的命令再运行一遍，也没有它。

到这一步为止，cargo 没有下载 crate，也没有编译。用文件资源管理器打开项目文件夹看看。有 `Cargo.toml`，有 `Cargo.lock`。要是这个项目还一次都没运行过，就还没有 `target` 文件夹。下载和编译，要等到你运行 `cargo run` 的那一次。再用编辑器打开 `Cargo.toml`。`[dependencies]` 那张表现在是这样：

```toml
[dependencies]
serde = { version = "1.0.230", features = ["derive"] }
serde_json = "1.0.158"
```

`serde` 那一行就是前面说的行内表。除了版本要求，它还多了一个 `features` 列表。列表里写着 `derive`，意思是“打开 `derive` 这个 feature”。

### 进阶：第一次运行：`cargo run` 下载和编译了什么

把“动手试试”那一节的 Rust 代码存进 `src/main.rs`，运行 `cargo run`。那段代码里的 `r#"…"#` 先说一下。它是 Rust 的一种字符串写法，叫原始字符串。`r#"` 和 `"#` 之间的内容原样当作文字，JSON 里的双引号不用另外处理。

上一节说过，`cargo add` 没有下载，也没有编译。这两件事都留到了这一次。所以第一次运行，屏幕上会多出好多行。以前下载过这些 crate 的电脑，一行 `Downloaded` 都不会有。那些 crate 已经在电脑里了。下面是一个叫 `hello` 的项目打出来的：

```bash
$ cargo run
 Downloading crates ...
  Downloaded itoa v1.0.19
  Downloaded zmij v1.0.23
  …
   Compiling proc-macro2 v1.0.113
  …
   Compiling hello v0.1.0 (…)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 5.96s
     Running `target\debug\hello.exe`
7 ADA true
{"id":7,"name":"Ada","is_active":true}
```

第一个 `…` 省略了九行 `Downloaded`。第二个 `…` 省略了十行 `Compiling`。这些行的顺序是乱的，每次都可能不一样，不用管。括号里的 `…` 是项目所在的文件夹。你的项目叫别的名字，`hello` 那两处就是那个名字。输出的行分四种：

- **`Downloading crates ...` 和 `Downloaded itoa v…`**：下载。把 crate 的源代码从网上拿到你的电脑上。一行一个 crate。
- **`Compiling … v…`**：编译。也是一行一个 crate。编译一个 crate，就是把它翻成电脑能直接运行的指令。
- **`Finished … in 5.96s`**：全部编译完成，一共用了几秒。
- **`Running …`**：运行你的程序。Windows 上，它后面跟着的路径是 `target\debug\hello.exe`。macOS 和 Linux 上是 `target/debug/hello`。

最后两行才是你的程序打印的。上面那么多行，都是 cargo 在做准备。你只加了两个 crate，下载下来的却有十一个。因为 `serde` 和 `serde_json` 自己也要用别的 crate。它们跟着一起来了。你的项目要靠它们。它们自己又要靠别的 crate。一层套一层。再运行一次 `cargo run`。这一次只有 `Finished` 和 `Running` 两行，后面还是那两行输出。上一次下载的、编译好的，cargo 都留着，没有东西要重新做，所以快。

到底来了哪些 crate？`cargo tree` 能把它们列出来。`tree` 是“树”。它把“谁用了谁”画成一棵树：

```bash
$ cargo tree --depth 2
hello v0.1.0 (…)
├── serde v1.0.230
│   ├── serde_core v1.0.230
│   └── serde_derive v1.0.230 (proc-macro)
└── serde_json v1.0.158
    ├── itoa v1.0.19
    ├── memchr v2.8.4
    ├── serde_core v1.0.230
    └── zmij v1.0.23
```

`--depth 2` 让它从 `hello` 往下只画两层。`depth` 是“深度”。去掉它，就是整棵树。整棵树里有的 crate 后面带着 `(*)`。那表示它上面已经画过了。读这棵树的办法：

- 最上面一行 `hello` 是你的项目。从它往下分出两枝，正是你加的两个 crate：`serde` 和 `serde_json`。
- 每枝再往外长，长出它们各自要用的 crate。`serde_core` 两枝里都有。它只有一个，只是画了两处。

`serde` 下面挂着的 `serde_derive`，是 `derive` 这个 feature 带来的。不开这个 feature，就没有这一枝。它后面标着 `proc-macro`。那是一种“会写代码的代码”，第 12.1 章会讲。`#[derive(Serialize, Deserialize)]` 要编译器替你写的那部分代码，就是它写的。下载来的 crate 放在你电脑的哪里，编译出来的东西放在项目的哪里，下一节就讲。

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

- **`cargo update`** 就是 `npm update`：每个 crate 都挪到它的版本要求允许的最新版本；`cargo update serde_json --precise 1.0.157` 把一个 crate 挪到某一个版本，前提是这个版本仍在它的版本要求允许的范围里。
- **`cargo build --locked`** 是最接近 `npm ci` 的做法（`npm ci` 严格按 `package-lock.json` 安装，装之前先清空 `node_modules`）：`Cargo.lock` 不存在，或者它需要改动，构建就停下来并报错。在 CI 里用它，因为那里你要的正是提交上去的那些版本。

> **💡 生活比喻**
> 一本菜谱（库）里写着“要用面粉”，还对面粉提了要求。写菜谱的人自己试做时，买的是哪个牌子的面粉，记在他自己的购物小票上。你照着菜谱做一整桌菜（应用程序）时，买哪个牌子的面粉，由你自己的购物小票决定，他的小票管不着你。你的小票只有一张，上面列着这桌菜要用到的所有东西，包括菜谱里提到的面粉。
>
> 对应到程序里：菜谱是库，它对面粉的要求是它清单里的版本范围，写菜谱的人的小票是库自己的锁文件；你那张小票是最顶上的锁文件（`Cargo.lock` 或 `package-lock.json`），只有它说了算。

**库和应用程序。** 在两个世界里，都只有依赖树最顶上的那一份锁文件算数。当你的包（npm 包或 crate）被别人当作依赖安装时，它自己的锁文件会被忽略；外面的世界只看得到它清单里的那些范围。由此得到一条规则和一个选择：

- **应用程序**（一个可运行的程序、一个网站后台、一个命令行工具）应该总是提交它的锁文件，这样每台电脑、每一次 CI 运行构建出来的都是同样的版本。`cargo new` 不会忽略 `Cargo.lock`（不会把它写进 `.gitignore`）。
- **库**的锁文件可以提交，也可以不提交。用这个库的项目会忽略它，所以 Cargo 的文档把决定权留给你；提交了，仍然能让这个库自己的构建和测试每次都一样。npm 的文档则建议不管怎样都提交 `package-lock.json`。

### 运行东西：`npm run`、`npx` 和它们在 Cargo 里的对应物

> **📖 名词解释**（这一节的词）
> - **脚本（script）**：预先写好的、起了名字的一段命令，比如“启动项目”“做代码检查”。
> - **对象（object）**：JavaScript 里把几个“名字：值”配对放在一起的东西。`package.json` 里的 `scripts` 就是一个对象，每一项是一个脚本。
> - **别名（alias）**：给一条长长的命令起的简称。
> - **`PATH`**：操作系统查找命令的一串文件夹。哪个文件夹在 `PATH` 里，它里面的程序就能直接敲名字运行。
> - **格式化工具和代码检查工具**：格式化工具（formatter）把代码的缩进、空格整理成统一的样式；代码检查工具（linter）找出写得不对劲的地方，这件事叫 lint（代码检查）。Rust 的分别是 rustfmt 和 clippy。
> - **工具链（toolchain）**：安装 Rust 时一起装上的一整套工具，编译器、Cargo、rustfmt、clippy 都在里面。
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

上面那张 TOML 表定义了两个别名：`cargo start` 运行的其实是 `cargo run`；`cargo lint` 运行的是 clippy，还带上后面那一串选项。npm 的 `start` 和 `test` 太常用了，所以 `run` 可以省掉，直接写 `npm start`。

npm 脚本可以按名字直接调用开发依赖的可执行程序（`eslint`、`vitest`），因为脚本运行期间，npm 会把 `node_modules/.bin` 加进 `PATH`。Rust 的格式化工具和代码检查工具是跟着工具链一起装的，就是 `cargo fmt` 和 `cargo clippy`，所以它们不需要任何开发依赖。别名顶替不了内置命令：一个叫 `test` 或 `build` 的别名会被 Cargo 忽略，并给出警告。别名后面敲的任何东西都会传下去：`cargo start --release` 运行的就是 `cargo run --release`。

`npx create-vite my-app`（`create-vite` 是一个用来生成网页项目初始文件的工具）把一个包里的程序运行一次，`package.json` 保持不变；遇到项目里没有的包，`npx` 会先问你要不要下载。Cargo 没有内置的对应命令。最接近的是 `cargo install --locked bacon`（`bacon` 是一个你改代码时自动反复检查代码的工具），它其实对应的是 `npm install -g typescript`（`-g` 表示“全局安装”）：`--locked` 让这次构建严格按 bacon 自己的 `Cargo.lock` 里记的版本来；它从源代码把工具编译出来，比 npm 的下载慢，然后把它放进 `~/.cargo/bin`，所有项目都能用。只想运行一次某个东西，就把它的仓库克隆（clone，复制一份到你的电脑上）下来，在那里面用 `cargo run`。

### 进阶：只给测试用的依赖：`[dev-dependencies]` 和测试

两张清单里都有一栏“只在开发时用”的依赖：npm 的 `devDependencies`，Cargo 的 `[dev-dependencies]`。它最常见的用处是测试。这一节用一个例子讲清楚。

> **📖 名词解释**（这一节的词）
> - **测试（test）**：一小段专门的代码。它不参与程序的正常工作，只负责检查另一段代码算得对不对。
> - **断言（assertion）**：测试里的一句“我断定这件事成立”。比如“结果必须等于 950”。断言不成立，测试就失败。

先看 JavaScript 这边。npm 这边要装一个测试工具当开发依赖，比如 `npm install --save-dev vitest`。`vitest` 就是一个测试工具。下面的内容存进 `total.test.js`：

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

上面这段 JavaScript 代码做的事：第一行从 `vitest` 这个包里拿来两个函数。一个是 `test`，一个是 `expect`。`total` 是“总价”，它是要检查的函数。它把一列价格加起来。`for` 循环每转一圈，把一件商品的价格加到 `sum` 上。最后三行登记了一个测试。名字是引号里的那句。要做的事写在后面那个箭头函数里：算出总价，再用 `expect(…).toBe(950)` 断言“结果是 950”。

Rust 这边，不用另外装测试工具。`cargo test` 是自带的命令，它把项目里所有的测试运行一遍，再报告哪些通过、哪些失败。测试写在被检查的函数旁边，同一个文件里。先新建一个项目，叫 `shop`。看一眼终端的提示符。它的最后要是别的项目的名字，先输入 `cd ..`，回到上一级文件夹。然后一行一条地输入：

```bash
$ cargo new shop
$ cd shop
```

抄代码之前，把输入法切到英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。中文输入法打出来的括号、引号、分号，电脑不认。用编辑器打开 `shop` 项目的 `src/main.rs`，把内容整个换成下面这段：

```rust
// Rust —— 把一列价格加起来
fn total(prices: &[u32]) -> u32 {
    let mut sum = 0;
    for price in prices {
        sum += price;
    }
    sum
}

fn main() {
    println!("{}", total(&[300, 250, 400]));   // 950
}
```

逐行说明。行号把第一行注释算了进去。第 2 行到第 8 行是函数 `total`。它收一段借来的 `u32` 列表，也就是一个切片，第 7 章讲过。`sum` 是“总和”。循环每转一圈，把一件商品的价格加到 `sum` 上。第 7 行只有一个 `sum`，后面不写分号。这是第 4 章“代码也能算出一个值”那一节说的写法：`total` 把 `sum` 交出去。第 11 行调用 `total`，打印 `950`。有些 crate 能让测试写得更顺手，`pretty_assertions` 就是，它是这一节要加的测试工具。断言不成立时，它把等号两边到底哪里不一样，用颜色标出来。前面说过开发依赖里放“测试工具和代码检查工具”。Rust 的格式化工具和代码检查工具跟着工具链装，不用加。像 npm 的 `--save-dev` 一样，用 `--dev` 把它加进开发依赖：

```bash
$ cargo add --dev pretty_assertions
```

屏幕上有好几行英文。找到 `Adding pretty_assertions v1.4.1 to dev-dependencies` 这一行就对了。注意是 `to dev-dependencies`。它写进的是 `[dev-dependencies]` 那张表，不是 `[dependencies]`。然后把下面这段接在 `src/main.rs` 的最后。中间空一行：

```rust,ignore
// Rust —— 加在 src/main.rs 的最后：一个测试
#[cfg(test)]
mod tests {
    use super::total;
    use pretty_assertions::assert_eq;

    #[test]
    fn total_adds_up_three_prices() {
        assert_eq!(total(&[300, 250, 400]), 950);
    }
}
```

这段里有几样新东西。先当固定写法，照着抄就行，第 14.1 章会细讲：

- `#[cfg(test)]`：贴在模块头上的一张标签，带着一个条件。意思是“只在编译测试的时候才带上这个模块”。平时 `cargo run`，这个模块里的代码一行也不存在。
- `mod tests { … }`：一个专门放测试的小模块。模块第 8 章讲过。里面两行 `use`，一行用 `super`（“上一层”）把 `total` 拿进来。另一行从 `pretty_assertions` 拿来一个更好用的 `assert_eq`。Rust 本来就自带一个 `assert_eq!`。有了这一行，模块里的 `assert_eq!` 用的就是 `pretty_assertions` 的那个。
- `#[test]`：贴在函数头上的标签，意思是“这是一个测试”。
- `assert_eq!(a, b)`：断言 `a` 和 `b` 相等。它相当于 JavaScript 那边的 `expect(a).toBe(b)`。

现在运行两条命令，比较一下它们的输出。每条命令都省略了开头和结尾的几行：`Finished`、`Downloading`、`Running`。`Compiling` 各行的顺序可能和书上不同，不用管。

```bash
$ cargo build
   Compiling shop v0.1.0 (…)
$ cargo test
   Compiling yansi v1.0.1
   Compiling diff v0.1.13
   Compiling pretty_assertions v1.4.1
   Compiling shop v0.1.0 (…)

running 1 test
test tests::total_adds_up_three_prices ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

从这两段输出能看出三件事：

- **`cargo build` 没有碰 `pretty_assertions`。** 第一段输出里只有 `shop` 一行 `Compiling`。`cargo build` 只编译你的程序，不带开发依赖。
- **`cargo test` 才把它们编译进来。** 第二段里多出三行 `Compiling`。`diff` 和 `yansi` 是 `pretty_assertions` 自己要用的两个 crate。它们跟着一起来了。
- **测试通过了。** `running 1 test` 是“运行 1 个测试”。`ok` 是“通过”。最后一行的 `1 passed; 0 failed` 是“1 个通过，0 个失败”。

开发依赖就是这样：只在编译测试时才带上。所以有一条规则。只有测试才用的 crate，放进 `[dev-dependencies]`。程序本身要用的 crate，必须放进 `[dependencies]`。

放反了会怎样？亲手试一下。把 `use pretty_assertions::assert_eq;` 这一行挪到文件最上面，也就是 `fn total` 的前面。运行 `cargo run`：报错，说找不到 `pretty_assertions`，因为编译程序时不带开发依赖。报错里还有一行帮助，让你运行 `cargo add pretty_assertions`。别照做。你已经加过了，只是加在了 `[dev-dependencies]` 表里。照做的话，`[dependencies]` 里会再多一行，`cargo run` 就过了，这一课却看不到了。再运行 `cargo test`：测试照样通过，只多一条以 `warning:` 开头的提醒，说这一行 `use` 没用上。报错长什么样，这一章后面的“进阶：这一章常见的两个错误”里会讲。看完把这一行挪回 `mod tests` 里面。

### 注册表与发布

> **📖 名词解释**（这一节的词）
> - **注册表（registry）**：网上存放所有包的公共仓库。npm 从 npm 注册表下载；Cargo 默认从 crates.io 下载。
> - **命名空间（namespace）**：名字所在的“范围”。同一个范围里，不能有两个同名的包或 crate。
> - **文档（documentation）**：说明一个包或 crate 怎么用的网页。API 文档列出它对外提供了哪些类型和函数；`docs.rs` 这个网站会替 crates.io 上发布的每个版本自动生成它。
> - **登录（login）**：用你的账号证明“你是你”。发布之前要先登录。
> - **私有注册表**：只对公司内部开放的注册表，要用密码才能访问。

npm 从 npm 注册表下载；Cargo 默认从 crates.io 下载。两边存放的都是开源的代码：npm 那边是包，crates.io 那边是 crate。任何人注册一个账号以后都能往上发布。有三处不同值得知道：

- **名字。** npm 有作用域（scope），比如 `@babel/core` 表示“`babel` 这个组织名下的 `core` 包”；crates.io 只有一个平铺的命名空间，所以相关的 crate 共用一个前缀：`serde`、`serde_json`、`serde_derive`。
- **文档。** crates.io 给每一个发布过的版本都链接到 `docs.rs`，那里的 API 文档是自动生成的。
- **私有注册表。** 两个工具都可以改成从公司内部的注册表下载（npm 用 `.npmrc`，Cargo 用 `.cargo/config.toml`）。

登录以后（`npm login`、`cargo login`），两边发布都只要一条命令，前提是给包（或 crate）定的 `version` 还没有被人用过：两个注册表都不允许覆盖一个已经发布的版本。`cargo publish --dry-run` 把每一项检查都跑一遍，但不上传；`"private": true` 和 `publish = false` 会让 `npm publish` 和 `cargo publish` 拒绝发布它。

一个版本发布以后才发现是坏的，两边各有处理的命令。`cargo yank my-crate@1.0.1` 把这个版本藏起来，新项目找不到它了，但它仍然可以下载，所以 `Cargo.lock` 里已经记着它的项目还能继续构建。`npm unpublish my-package@1.0.1` 把这个版本从注册表里删掉。`npm deprecate my-package@1.0.1 "broken on Windows"` 只是在别人安装它的时候打印一条警告。

> **💡 生活比喻**
> 一批酱油出厂以后才发现有问题。厂家可以把它从货架上撤下来，但已经买回家的人照用不误；也可以把这批货彻底销毁，谁也拿不到了；或者只在瓶子上贴一张“这一批有问题”的告示，买的人照样能买，只是会看到提醒。
>
> 对应到程序里：一批酱油是一个版本（比如 `1.0.1`）；货架是注册表，新项目从上面找包、找 crate；三种做法依次是 `cargo yank`、`npm unpublish` 和 `npm deprecate`。“已经买回家的人照用”对应的是：锁文件里已经记着这个版本的项目，还能继续下载它、构建它。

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

## 进阶：这一章常见的两个错误

这一章的报错，多半不是代码本身写错了，而是代码和清单对不上。代码用到了一个 crate，清单里却没有它。或者清单里有它，feature 却没打开。下面两个错，几乎人人都会遇到一次。两个都编译不过，程序根本不会运行。看报错的办法第 2 章说过，只看三处：`error:` 那一行是结论；`-->` 那一行是地点；代码下面的箭头指出是哪个位置。这一章的报错还会多出以 `= help:` 开头的行。`help` 是“帮助”。它是编译器补充的话，下面碰到时一句一句翻译。下面说的“报错第几行”，是从 `error:` 那一行开始数的。

下面两段都是写错的代码，看它错在哪就行。想亲眼看报错，用你做“动手试试”那一节的那个项目。第一段换进它的 `src/main.rs`，运行一次 `cargo run`。命令在这个项目的文件夹里打。第一行中文注释可以不打。不打的话，报错里的行号各减 1。

### 错误一：代码里用了 crate，清单里却没有它

下面这个程序想判断一段文字里有没有数字。`regex` 是 Rust 里处理正则表达式的 crate。正则表达式是一种描述“文字长什么样”的记法。`[0-9]+` 的意思是“一个或多个数字”。程序写好了，却忘了运行 `cargo add regex`：

```rust,ignore
// Rust —— ❌ 用了 regex 这个 crate，却没有运行 cargo add regex
use regex::Regex;

fn main() {
    let pattern = Regex::new(r"[0-9]+").unwrap();
    println!("{}", pattern.is_match("abc123"));   // 想打印 true
}
```

`pattern` 是“模式”，`match` 是“对得上”。`Regex::new(…)` 按照记法造出一个模式。`is_match("abc123")` 问的是：这段文字里，有没有对得上模式的地方。`.unwrap()` 第 3 章见过：把值取出来。

运行 `cargo run`。屏幕上先有一行 `Compiling`，接着是一段红字。只留重要的七行：

```text
error[E0432]: unresolved import `regex`
 --> src/main.rs:2:5
  |
2 | use regex::Regex;
  |     ^^^^^ use of unresolved module or unlinked crate `regex`
  |
  = help: if you wanted to use a crate named `regex`, use `cargo add regex` to add it to your `Cargo.toml`
```

按三处来看：

- **结论**（报错第一行）：`unresolved import` 是“找不到这个导入”。导入就是 `use` 那一行。E0432 是这种错的编号。编号就是 `error` 后面方括号里 E 加一个数，编译器给常见的错都编了号。
- **地点**（报错第二行）：`src/main.rs:2:5`，代码第 2 行、第 5 个字符。数的时候，空格也算。正是 `regex` 这个词的开头。
- **箭头**：`^^^^^` 指着 `regex`。后面那句 `unresolved module or unlinked crate`，第 8 章见过：编译器不认识 `regex` 这个名字。

最后那行以 `= help:` 开头，是编译器给的帮助。`if you wanted to use a crate named regex` 是“如果你想用一个叫 `regex` 的 crate”。后半句直接把命令告诉了你：`cargo add regex`。

- **红字后面还有两样，先不用管。** 最后那行 `error: could not compile` 的意思是“编译没通过”，不是新的错。它下面还有两组以 `warning:` 开头的行，说 `serde`、`serde_json` 没用上。这是实话，这段代码确实没用它们。别照它说的删，后面还要用。换回原来的代码，这两组就没有了。
- **为什么错**：Rust 不会替你猜“他大概想用哪个 crate”，也不会替你下载。代码里出现的每一个 crate，都得先在 `Cargo.toml` 里登记，编译器才把它交给你用。
- **怎么改**：照帮助说的做。在这个项目的文件夹里运行 `cargo add regex`。屏幕上有二十多行英文。找到 `Adding regex v1.13.2 to dependencies` 这一行就对了。`Locking` 后面还跟着几行 `Adding aho-corasick v…`。那是这次新记进锁文件的 crate，不用管。

再运行 `cargo run`，多出几行 `Downloaded` 和 `Compiling`，最后打印 `true`。代码一个字没改，改的是清单。打开 `Cargo.toml` 看一眼，`[dependencies]` 表里多了一行 `regex = "1.13.2"`。

试完换回去，两步。第一步，运行 `cargo remove regex`。它把那一行从 `Cargo.toml` 里删掉，屏幕上写着 `Removing regex from dependencies`。第二步，把 `src/main.rs` 换回“动手试试”那一节的那段代码。下一个错误要用它。

### 错误二：加了 `serde`，却没打开 `derive` 这个 feature

第二种错更难认。清单里明明有 `serde`，编译器却说找不到 `Serialize`。自己手改 `Cargo.toml` 的时候，容易出这个错。先亲手把开关关掉，看一遍报错。用编辑器打开 `Cargo.toml`，找到 `serde` 那一行，把 `, features = ["derive"]` 这一截删掉。按 Ctrl+S 保存。删完那一行长这样：

```toml
serde = { version = "1.0.230" }
```

版本号可能和书上不同。运行 `cargo run`，屏幕上刷出四段红字。前两段说找不到派生宏，后两段编号是 E0277。后两段里有一句 `consider adding`，建议你加 `#[derive(…)]`。别照它再写一遍，你已经写了。它是在说这个 `derive` 没生效，别管。只看第一段，只留重要的八行：

```text
error: cannot find derive macro `Serialize` in this scope
   --> src/main.rs:4:17
    |
  4 | #[derive(Debug, Serialize, Deserialize)]
    |                 ^^^^^^^^^
    |
note: `Serialize` is a trait, not a derive macro
   --> …\serde_core-…\src\ser\mod.rs:234:1
```

先认一个词。你写 `#[derive(Serialize)]` 的时候，替你把转换代码写出来的那样东西，叫派生宏。它只在 `serde` 的 `derive` 这个 feature 打开时才有。宏第 12.1 章会讲。为了让上下对齐，编译器把这一段往右挪了两格。所以这里 `-->` 前面的空格，比错误一那段多两个。你屏幕上的空格要是和书上差一两个，也不用管，看字就行。按三处来看：

- **结论**（报错第一行）：`cannot find` 是“找不到”。`derive macro` 是“派生宏”。`in this scope` 是“在这个作用域里”，第 3 章见过。整句的意思：能找的地方都找了，没有名叫 `Serialize` 的派生宏。`error:` 后面没有编号。编译器没给这一种错编号。
- **地点**（报错第二行）：`src/main.rs:4:17`，代码第 4 行、第 17 个字符。正是 `Serialize` 这个词的开头。
- **箭头**：一排 `^` 指着 `Serialize`。

最后是一个 `note:` 说明，占两行。`note` 是“备注”。这句英文是 `Serialize` is a trait, not a derive macro。意思是：`Serialize` 是一张能力清单（trait，第 2 章说过），不是派生宏。最后一行里的 `…` 省略了一长串文件夹路径。它指的地方在 `serde` 自己的文件里，不是你的代码，先不用管。后面还有几行，也都在说那里。

- **为什么错**：`serde` 这个 crate 确实下载了。可是“让编译器替你写转换代码”这部分，不在它默认打开的功能里。要打开 `derive` 这个 feature 才有。开关关着，编译器找不到那个派生宏。它能找到的只有一个同名的 trait，所以说它不是派生宏。编译器不会提醒你去开 feature。这是这个错难认的地方。
- **怎么改**：代码一个字不用改。把开关打开。给已经加过的 crate 再打开一个 feature，还是用 `cargo add`：

```bash
$ cargo add serde --features derive
    Updating crates.io index
      Adding serde v1.0.230 to dependencies
             Features:
             + derive
             …
```

`…` 那里省略了五行 feature。`Adding serde v…` 照抄的是你清单里写的版本号。要是你手写的是 `serde = "1"`，这一行就是 `Adding serde v1 to dependencies`。`Features:` 那一行会写成 `Features as of v1.0.0:`。`as of v1.0.0` 是说：`"1"` 没写全三段，cargo 按 1.0.0 那个老版本列 feature。清单也多出 `collections`、`playground` 两行。意思一样。只看 `derive` 前面是不是 `+`。

再运行 `cargo run`，打印 `7 ADA true` 和那段 JSON。四段红字一起消失了。打开 `Cargo.toml`，`serde` 那一行变回了 `serde = { version = "1.0.230", features = ["derive"] }`。

最后说两个错的共同点。编译器说“找不到”的时候，按顺序问自己两个问题：`cargo add` 了吗？feature 打开了吗？两个错，正好一个对应一个问题。还有一种情况要分清：代码里没写 `use regex::Regex;`，直接写了全名。这时报错的编号是 E0433，第 8 章见过。它和 E0432 说的是同一件事，`= help:` 那一行一模一样。

## 进阶（选读）：feature 背后是什么

读不懂可以先跳过。前面的“动手试试”用了 `serde` 的 `derive` 这个 feature。feature 到底是什么？打开它的时候，实际发生了什么？这一节往里看一层。

> **💡 生活比喻**
> 换一个比方。买烤箱时，除了裸机，厂家还提供一串可选配件：旋转烤叉、蒸汽盒、内置温度计。每个配件有名字，你按需要勾选。厂家另外定了一套“出厂默认”，比如默认带烤盘。你可以在单子上写“不要默认”，那只是说你自己不要。一栋楼里几户人家合用同一台烤箱。只要有一户勾了烤叉，这台烤箱就装着烤叉。别人勾了默认的烤盘，它也带着。谁都用不上“没有烤叉”的那一台。
>
> 对应到程序里：烤箱是一个 crate。可选配件是它的 feature。勾选是依赖那一行里的 `features = […]`。“出厂默认”是默认 feature（default feature）。合用的那台烤箱，是一次构建里只编译一份的这个 crate。

**feature 登记在 crate 自己的清单里。** 前面说过，feature 是 crate 的作者做的有名字的开关。开关做在作者自己的 `Cargo.toml` 里，用一张 `[features]` 表登记。`serde` 的那张表里有这样两行：`default = ["std"]` 和 `derive = ["serde_derive"]`。

`derive = ["serde_derive"]` 读作“打开 `derive`，就带上 `serde_derive`”。后者是 `serde` 的一个可选依赖，不打开 `derive`，就不会带上它。`default = ["std"]` 读作“默认打开 `std`”。所以前面 `cargo add` 打印的 `Features:` 清单里，这两个 crate 的 `std` 前面都是 `+`。再回想“第一次运行”那一节的 `cargo tree`。挂在 `serde` 下面的 `serde_derive`，就是这一行带进来的。

那打开一个 feature，真正做的是什么？在 `serde` 的源代码里，把 `Serialize` 和 `Deserialize` 两个派生宏交出来的那一行，头上贴着一张标签：`#[cfg(feature = "serde_derive")]`。`#[cfg(…)]` 是一个带条件的开关。它和前面 `#[cfg(test)]` 是同一种标签。括号里的条件成立，这一行才被编译进去。不成立，就当它没有。打开一个 feature，真正做的就是让这样几行代码从“不存在”变成“存在”。所以 feature 没开时，编译器找不到那个派生宏。

**想看一个 crate 有哪些 feature，用 `cargo info`。** `info` 是“信息”。在你加了 `serde` 的那个项目里运行。电脑配了镜像网站的话，这条命令会直接报错。这时改用 `cargo info serde --registry crates-io`，或者跳过这一步。下面只抄了其中几行。中间省略了几行，最后也省略了几行：

```bash
$ cargo info serde
…
features:
 +default      = [std]
  …
  derive       = [serde_derive]
  …
  serde_derive = [dep:serde_derive]
```

看 `features:` 下面。每行是一个 feature，等号右边是它会连带打开的东西。`+default` 前面带 `+`，它是默认 feature，只包含 `std`。`serde_derive = [dep:serde_derive]` 这一行有点特别。它不是作者另外起的开关，是可选依赖 `serde_derive` 自带的名字。`dep` 就是“依赖”。打开它，就是带上这个依赖。

feature 会一层带一层。打开 `derive`，就连带带上 `serde_derive`。想知道这一次构建里，一个 crate 身上到底开着哪些 feature，用这条命令。`-i serde` 让树倒过来画，只看 `serde` 身上的开关，`--depth 1` 让它只列一层：

```bash
$ cargo tree -e features -i serde --depth 1
serde v1.0.230
├── serde feature "default"
├── serde feature "derive"
├── serde feature "serde_derive"
└── serde feature "std"
```

这就是这次构建里 `serde` 开着的四个 feature。`default` 和 `derive` 是你的清单要求的。另外两个是它们各自带出来的：`derive` 带出 `serde_derive`，`default` 带出 `std`。

**开关只能开，不能关。** 这是 feature 最容易误解的地方。一般来说，一次构建里，同一个 crate 只编译一份。这次构建里，用得到它的地方可能有好几处。只要有一处打开了某个 feature，它就是开着的。所有用到它的代码看到的，都是打开以后的版本。所以你可以在依赖那一行里写 `default-features = false`。它的意思是“不要默认 feature”。可它只表示“我自己没有要求默认 feature”。别的 crate 要求了，默认 feature 照样打开。想要的功能，写进 `features` 就一定有。不想要的功能，却没有办法保证它一定没有。这就是前面比喻里“合用的那台烤箱”。所以 feature 用到才开。多开一个，往往就多编译几个 crate，程序也可能跟着变大。

这一章要讲的内容到这里就讲完了。“另请参阅”那一行后面还有两道练习。

> 📌 **另请参阅：** [第 8 章 — crate 和模块](ch08-crates-and-modules.md) 讲的是包（package）、库 crate 和二进制 crate 各是什么，以及工作区里的几个包怎样共用一份锁文件；[第 15.1 章 — JS 开发者必备的 crate](ch15-1-essential-crates-for-javascript-developers.md) 更深入地讲 `serde`；[第 16.2 章 — Rust 工具生态](ch16-2-rust-tooling-ecosystem.md) 讲 clippy、rustfmt、`cargo audit` 和别的工具。官方参考：[Cargo 手册](https://doc.rust-lang.org/cargo/)，尤其是它讲[指定依赖](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html)的那一页；还有 [npm 的语义化版本指南](https://github.com/npm/node-semver)。

***

## 进阶：两道练习

下面两道题练的都是这一章的事：加依赖、看清单、读报错。两道题各建一个新项目。先看一眼终端的提示符。PowerShell 里，提示符是终端最后那一行以 `PS` 开头的内容。cmd 里是 `C:\…>` 这样的。它的意思是“现在可以输入了”。它最后要是某个项目的名字，先输入 `cd ..`，回到上一级文件夹。拿不准自己在哪，有个稳妥的办法。用文件资源管理器打开你想放新项目的那个文件夹。在地址栏输入 `powershell`，按回车。终端就开在那个文件夹里了，第 2 章讲过。抄代码之前，把输入法切到英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。中文输入法打出来的括号、引号、分号，电脑不认。

<details>
<summary><strong>🏋️ 练习一：读一份成绩单，找出最高分</strong>（点击展开）</summary>

**挑战**：下面这段 JSON 文字是一份成绩单。整个是一个数组，每一项是一个对象。新建一个项目，加上这一章用过的两个 crate，把它读进 Rust。打印每个人的名字和分数，另起一行打印最高分。

```json
[{"name": "Ada", "points": 91}, {"name": "Grace", "points": 97}, {"name": "Linus", "points": 85}]
```

`name` 是名字，`points` 是分数。`Ada`、`Grace`、`Linus` 是三个人名。

1. 一行一条地输入下面四条命令。后两条各会打出几行英文。找到 `Adding serde_json …` 和 `Adding serde …` 这两行就对了。

```bash
$ cargo new scores
$ cd scores
$ cargo add serde_json
$ cargo add serde --features derive
```

2. 用编辑器打开 `scores` 项目的 `src/main.rs`。把内容整个换成下面四段。段和段中间空一行。中文注释可以不打。把四处 `/* (1) */` 这样的空位换成真正的代码。`/*` 和 `*/` 夹起来的字，Rust 也会忽略，和 `//` 一样。所以它能当成留给你的空位。把 `/*`、`*/` 连同里面的字整个删掉，把代码写在那里。

```rust,ignore
// Rust —— 第一段：结构体。一处空位要你填
use serde::Deserialize;

#[derive(/* (1) */)]        // 让编译器替 Score 写好“拆包”的代码
struct Score {
    name: String,           // 名字
    points: u32,            // 分数
}
```

```rust,ignore
// Rust —— 第二段：函数 highest。一处空位要你填
fn highest(scores: &[Score]) -> u32 {
    let mut top = 0;
    for score in scores {
        if /* (2) */ {          // 这一件的分数比 top 高
            top = score.points;
        }
    }
    top
}
```

```rust,ignore
// Rust —— 第三段：函数 run。两处空位要你填
fn run() -> Result<(), serde_json::Error> {
    let text = r#"[{"name": "Ada", "points": 91}, {"name": "Grace", "points": 97}, {"name": "Linus", "points": 85}]"#;
    let scores: Vec<Score> = /* (3) */;            // 把 text 读成一列 Score
    for score in /* (4) */ {                       // 只想读，不想交出去
        println!("{} {}", score.name, score.points);
    }
    println!("{}", highest(&scores));              // 97
    Ok(())
}
```

第四段是 `fn main`，和“动手试试”那一节的一字不差。照抄：

```rust,ignore
fn main() {
    if let Err(error) = run() {
        eprintln!("invalid JSON: {error}");
    }
}
```

3. 先认识几样东西，一样一条：
   - `Score` 是“得分”，`highest` 是“最高的”，`top` 是“到目前为止最高的那个分”。成绩单的每一项是一个对象，所以每一项读成一个 `Score`。整个是一个数组，所以整份读成一个 `Vec<Score>`。`Vec` 第 5 章讲过。
   - 第三段第 3 行的 `r#"…"#` 是原始字符串，前面“第一次运行”那一节说过。`?` 读作“出错就往上交”，`run` 和 `main` 是固定写法，照着抄就行，第 9 章会讲。
4. 提示，分四处。编号和空位一样，是从上到下的：
   - **(1)** 给代码。写 `Deserialize`。这一题只读不写，一个就够。
   - **(2)** 想一想再写。`top` 是到目前为止最高的分。`score` 是这一轮轮到的那个人的成绩。想一想这两个东西该怎样比。第 4 章的 `if` 里写过两个数怎样比大小。
   - **(3)** 给代码。写 `serde_json::from_str(text)?`。前面“动手试试”那一节 `let user: User = …` 那一行，是一样的写法。
   - **(4)** 想一想再写。只想读、不想把 `scores` 交出去，该在它前面加什么符号？第 4 章说过遍历 `&cart`。写成 `scores` 的话，循环一次它就被交出去了。后面再借它，报的是第 7 章的 E0382。
5. 运行 `cargo run`，应该打印四行：`Ada 91`、`Grace 97`、`Linus 85`、`97`。

<details>
<summary>🔑 参考答案</summary>

(1) 填 `Deserialize`。(2) 填 `score.points > top`。(3) 填 `serde_json::from_str(text)?`。(4) 填 `&scores`。四处都填对，`cargo run` 就打印上面那四行。`highest` 从头走到尾，记下见过的最大的分。

**关键要点**：用 crate 分两步。先用 `cargo add` 写进清单，代码里才能用它。JSON 是一个数组、每一项是一个对象时，对应的 Rust 类型是 `Vec<结构体>`。`from_str` 会一项一项照着结构体检查。

</details>
</details>

<details>
<summary><strong>🏋️ 练习二：修好一份写错的 `Cargo.toml`</strong>（点击展开）</summary>

**挑战**：下面是一个项目的 `Cargo.toml` 和 `src/main.rs`。程序本身没有错，清单有两处错。先运行、读报错，再只改 `Cargo.toml`，让 `cargo run` 和 `cargo test` 都通过。

1. 提示符的最后要是 `scores`，先输入 `cd ..`，回到上一级文件夹。然后用 `cargo new quiz` 新建项目，再 `cd quiz` 进入它。`quiz` 是“小测验”。下面的命令都在这个窗口里运行。
2. 用编辑器打开 `quiz` 项目的 `Cargo.toml`。从 `[dependencies]` 那一行起，把后面的内容整个换成下面这样。`[package]` 那一段不动。

```toml
[dependencies]
serde = "1"

[dev-dependencies]
serde_json = "1"
```

3. 再把 `src/main.rs` 整个换成下面两段接起来的样子，中间空一行。这段代码没有空位，照抄就行。`Question` 是“题目”，`prompt` 是“题干”，`answer` 是“答案”。

```rust
// Rust —— 第一段
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct Question {
    prompt: String,
    answer: u32,
}
```

```rust,ignore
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

4. 运行 `cargo run`。屏幕上刷出四段红字。只看每段的第一行。四段两两成对，每对的结论相同：
   - 两段说 `cannot find derive macro`，一段是 `Serialize`，一段是 `Deserialize`。意思是“找不到派生宏”。
   - 两段以 `error[E0433]` 开头，说 `cannot find module or crate`，找不到的是 `serde_json`。E0433 前面“常见的两个错误”里说过。
   - 想一想：清单里的哪一行，对应哪一种错？
5. 再运行 `cargo test`。红字变成三段。说找不到 `serde_json` 的那两段不见了。找不到派生宏的两段还在。还多了一段以 `error[E0277]` 开头的。E0277 这个编号这一章没讲过。它的结论是 `the trait bound … is not satisfied`，意思是“`Question` 没有‘会拆包’这个能力”。原因和找不到派生宏一样：`derive` 这个 feature 没开。想一想：`cargo run` 找不到 `serde_json`，`cargo test` 却找得到。这说明 `serde_json` 被写进了哪张表？
6. 只改 `Cargo.toml`，代码一个字不动。要改两处。一处是把 `serde_json` 那一行挪到 `[dependencies]` 表里，再把 `[dev-dependencies]` 那个标题删掉。另一处是给 `serde` 打开 `derive`。可以手改那一行，也可以运行 `cargo add serde --features derive`。改完运行 `cargo run`，应该打印 `6 乘 7 42`。再运行 `cargo test`，没有红字了。找到 `running 0 tests`：0 个测试，因为还没写。
7. 最后加一个测试。把下面这段接在 `src/main.rs` 的最后，中间空一行。把两处空位换成真正的代码。

```rust,ignore
// Rust —— 加在 src/main.rs 的最后：一个测试。两处空位要你填
#[cfg(test)]
mod tests {
    use super::/* (1) */;

    #[test]
    fn reads_the_first_question() {
        let text = r#"[{"prompt": "6 乘 7", "answer": 42}]"#;
        let questions: Vec<Question> = serde_json::from_str(text).unwrap();
        assert_eq!(/* (2) */, 42);
    }
}
```

   提示：
   - **(1)** 想一想再写。测试要用到上面定义的结构体。前面“只给测试用的依赖”那一节，从上一层拿进来的是函数 `total`。这里照着写。
   - **(2)** 想一想再写。`questions[0]` 是第一道题，下标从 0 数起。它的答案放在哪个字段里？
   - `.unwrap()` 那一行不用动。它第 3 章见过：把值取出来，取不到程序就停下。第 6.1 章说过，测试里用它没问题。
8. 运行 `cargo test`。找到 `test result: ok. 1 passed` 这一行，就是通过了。

<details>
<summary>🔑 参考答案</summary>

改好的 `Cargo.toml`，从 `[dependencies]` 起是这样：

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

第一处错：`serde` 没有打开 `derive` 这个 feature，所以两次都报找不到派生宏。第二处错：`serde_json` 被放进了 `[dev-dependencies]`，而程序本身要用它。开发依赖只在编译测试时才带上，所以 `cargo run` 找不到它，`cargo test` 却找得到。挪位置要用手改。用命令 `cargo add serde_json` 的话，它只在 `[dependencies]` 里再加一行。原来那一行不会自己删掉。

(1) 填 `Question`。(2) 填 `questions[0].answer`。也就是 `use super::Question;` 和 `assert_eq!(questions[0].answer, 42);` 这两行。

**关键要点**：读报错先看第一条，再到清单里找对应的那一行。找不到 crate，是没登记，或者登记错了表。找不到派生宏，是 feature 没打开。`cargo run` 报错而 `cargo test` 不报，多半是那个 crate 被放进了 `[dev-dependencies]`。

</details>
</details>

***
