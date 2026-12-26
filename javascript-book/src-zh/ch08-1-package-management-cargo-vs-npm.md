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

> 📌 **另请参阅：** [第 8 章 — crate 和模块](ch08-crates-and-modules.md) 讲的是包（package）、库 crate 和二进制 crate 各是什么，以及工作区里的几个包怎样共用一份锁文件；[第 15.1 章 — JS 开发者必备的 crate](ch15-1-essential-crates-for-javascript-developers.md) 更深入地讲 `serde`；[第 16.2 章 — Rust 工具生态](ch16-2-rust-tooling-ecosystem.md) 讲 clippy、rustfmt、`cargo audit` 和别的工具。官方参考：[Cargo 手册](https://doc.rust-lang.org/cargo/)，尤其是它讲[指定依赖](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html)的那一页；还有 [npm 的语义化版本指南](https://github.com/npm/node-semver)。

***
