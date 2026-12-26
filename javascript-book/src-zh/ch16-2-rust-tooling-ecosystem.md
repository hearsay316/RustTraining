## Rust 工具生态

> **你将学到什么：** 哪些 Rust 工具干的是 `tsc`、Prettier、ESLint、typedoc 和 nodemon 的活；怎样运行 `cargo check`、`cargo fmt` 和 `cargo clippy`；怎样读懂 Clippy 的输出，用 `#[allow(...)]` 关掉一条检查，用 `-D warnings` 让 CI 构建一有警告就失败；还有哪些额外的工具和 VS Code 扩展值得安装。
>
> **难度：** 🟢 入门

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **工具生态（tooling ecosystem）**：写程序时帮你干活的那一整套程序：编译器、格式化工具、代码检查工具、测试工具……“生态”是说它们各干各的活，又互相配合，像一个小社会。
> - **`tsc`**：TypeScript 的编译器（compiler，把代码翻译成计算机能执行的指令的程序），负责报告类型错误。TypeScript 是给 JavaScript 加上类型标注的一种写法。
> - **Prettier**：JavaScript 世界里最常用的格式化工具。格式化的意思是：不改代码的意思，只把缩进、空格和换行排整齐。
> - **ESLint**：JavaScript 里常用的代码检查工具（linter）：帮你挑出不好的写法和容易出错的地方，但程序照样能编译、能运行。
> - **typedoc**：一个给 TypeScript 项目自动生成说明文档（网页）的工具。
> - **nodemon**：一个小程序，盯着你的 JavaScript 文件，一有改动就重新运行程序。
> - **`cargo check`、`cargo fmt`、`cargo clippy`**：Cargo（Rust 的管家工具）的三条命令，分别是只检查代码、不做出程序；格式化；运行 Clippy。
> - **Clippy**：Rust 自带的代码检查工具（linter），专挑写得不地道的代码，提出警告，但程序照样能编译、能运行。第 16 章见过它。
> - **输出（output）**：一条命令运行完打印在屏幕上的内容。
> - **CI（持续集成）**：每次把代码交上去，服务器就自动编译、测试的那套流程。CI 构建就是这套流程里的一次编译。
> - **VS Code**：一个常用的代码编辑器（写代码用的软件）。扩展（extension）是给它加装功能的插件。

在 JavaScript 的世界里，工具链（tool chain，写程序要用的一串工具，像链子一样一环接一环）要你自己一样一样拼起来：编译器、打包工具（bundler，把很多个文件合成一个的工具）、格式化工具、代码检查工具和测试运行器（test runner，替你把测试跑一遍的程序）。每一个都从 npm 上单独安装（npm 是 JavaScript 的包管理器，相当于 Rust 的 Cargo），每一个还带一份自己的配置文件。Rust 只装一次，就带来了其中大部分：rustup（安装和更新 Rust 工具的那个程序）带来编译器 `rustc`、构建工具 `cargo`、格式化工具 `rustfmt` 和代码检查工具 Clippy，而且不用任何配置，它们就能干活。这一章把你熟悉的每个 JavaScript 工具，和干同样活的那个 Rust 工具并排放在一起。

### rustc 和 tsc

> **📖 名词解释**（这一节的词）
> - **npm**：JavaScript 世界里最常用的包管理器（package manager）：替你管包的程序，负责下载包、记住版本、不要了再删掉。
> - **yarn 和 pnpm**：另外两个 JavaScript 的包管理器，干的活和 npm 一样。
> - **构建工具（build tool）**：替你把整个“做出来”的过程跑完的程序：下载依赖、调用编译器、把结果放到该放的地方。
> - **机器码（machine code）**：计算机的处理器能直接执行的指令。可执行文件（executable）就是装着机器码、能让计算机直接运行的文件，Windows 上名字以 `.exe` 结尾。
> - **npm 脚本（npm script）**：写在 `package.json` 里、起了名字的一段命令，用 `npm run 名字` 运行。
> - **Node**：在电脑上直接运行 JavaScript 的程序，不用打开浏览器（全名 Node.js）。

`tsc` 是从 npm 装的一个包，只干一件事：把 TypeScript 变成 JavaScript，并且报告类型错误。`rustc` 则是编译器本身：它随 rustup 一起来，由 cargo 去调用，就像一条 npm 脚本去调用 `tsc` 那样。它比 `tsc` 走得更远：它产出的是机器码，也就是一个可执行文件，而不是另一种还要交给 Node 或浏览器在运行时再编译一次的语言。

### cargo 和 npm

`cargo` 一个工具，就是 Rust 的 npm、yarn 和 pnpm，同时也是构建工具和测试运行器。[第 8.1 章 — 包管理：Cargo 和 npm](ch08-1-package-management-cargo-vs-npm.md) 讲了 `Cargo.toml`、版本、`Cargo.lock`、注册表和发布；这一章只看它周围的工具。

### cargo check 和 tsc --noEmit

> **📖 名词解释**（这一节的词）
> - **类型错误（type error）**：把一种类型的值当成另一种类型用，比如拿一段文字去和一个数字相加。第 3 章讲过类型。
> - **借用错误（borrow error）**：违反了借用规则的错误，比如把一件东西借给别人看的时候，自己又去改它。第 7 章讲过借用。

`tsc --noEmit` 只检查一个项目的类型，不写出任何文件（`--noEmit` 的意思就是“不输出”）。`cargo check` 对 Rust 做同样的事：它把代码编译到足以找出每一个类型错误和每一个借用错误，然后在生成机器码之前停下，所以不写出可执行文件。出错时的样子和完整编译一样；一切正常时，最后一行是 `Finished`（“完成”）。你一边写一边运行它，而 rust-analyzer（下面会讲）会在你每次保存文件时替你运行它。（这一章里的命令输出，来自一个用 `cargo new cart` 新建的项目；`…` 代表每次运行都不一样的部分。）

### cargo fmt 和 Prettier

> **📖 名词解释**（这一节的词）
> - **CI（持续集成）**：每次把代码交上去，服务器就自动编译、测试的那套流程。
> - **退出码（exit code）**：程序结束时交给系统的一个数字。0 表示一切正常，别的数字表示出了问题。
> - **diff（差异）**：把“原来的”和“改过以后的”并排列出来，`-` 开头是删掉的行，`+` 开头是新增的行。
> - **nightly 工具链**：Rust 每天都发布一次的“试验版”，带着一些还不稳定的选项；平时装的 stable（正式版）里没有这些选项。

Prettier 用一个办法结束了关于排版的争论：把每个文件都按同一种样子重写。`prettier --write .` 格式化整个项目，编辑器也可以设成一保存就格式化，`.prettierrc` 这个文件里放着它仅有的几个选项。[rustfmt](https://github.com/rust-lang/rustfmt) 在 Rust 里扮演同样的角色，`cargo fmt` 会对项目里的每个文件运行它。把下面这段放进 `src/main.rs`：

> **💡 生活比喻**
> 你交上去的是随手写的草稿：字挤在一起，行距忽大忽小。抄写员把它重新誊一遍，一句话都没改，只是按固定的版式排整齐。以后全班的作品都由他誊写，谁也不用再争论“大括号该不该另起一行”。
>
> 对应到程序里：草稿是你写的代码；抄写员是 rustfmt（`cargo fmt`）；固定的版式是它的几个选项，写在 `rustfmt.toml` 里。

```rust
// Rust —— 随手敲的代码：能编译、能运行，但排版一团糟
fn add(cart:&mut Vec<String>,item:&str){cart.push(item.to_string());}
fn main(){
    let mut cart=vec![String::from("apple")];
    add(&mut cart,"bread");add(&mut cart,"milk");
    println!("{} {:?}",cart.len(),cart);
}
```

上面这段 Rust 代码做的事：`add` 是一个函数，往购物车 `cart` 里加一件商品。`main` 先造了一个只有 `"apple"`（苹果）的购物车，再用 `add` 加进 `"bread"`（面包）和 `"milk"`（牛奶），最后打印出商品的数目和整张清单。它能编译、能运行，只是挤成了一团。

运行 `cargo fmt` 之后，同一个文件变成下面这样，打印的仍然是 `3 ["apple", "bread", "milk"]`：rustfmt 只改排版——空格、换行、大括号的位置——并且给 `use` 行排序（`use` 行是文件开头从别处引入东西的那些行，相当于 JavaScript 的 `import`）；它从不改变代码做的事。

```rust
// Rust —— 同一个文件在 cargo fmt 之后的样子
fn add(cart: &mut Vec<String>, item: &str) {
    cart.push(item.to_string());
}
fn main() {
    let mut cart = vec![String::from("apple")];
    add(&mut cart, "bread");
    add(&mut cart, "milk");
    println!("{} {:?}", cart.len(), cart);
}
```

`cargo fmt --check` 是给 CI 用的那一条，相当于 `prettier --check .`：它什么都不改写，只打印一份 diff，而且只要有文件没格式化，就以退出码 1 结束。和 Prettier 一样，rustfmt 的选项也很少，全都是关于排版的：`max_width`（默认 100）对应 Prettier 的 `printWidth`（一行最多写多宽），`tab_spaces`（默认 4）对应它的 `tabWidth`（一次缩进几个空格），其余很多选项只在 nightly 工具链上才有。它们写进项目文件夹里一个叫 `rustfmt.toml` 或 `.rustfmt.toml` 的文件（`rustfmt --help=config` 会列出它们）。还有一点：rustfmt 从不碰字符串字面量的内部（字符串字面量就是写在引号里的那段文字），所以一条很长的消息会一直留在很长的一行上——要断行，得你自己来。

### Clippy 和 ESLint

> **📖 名词解释**（这一节的词）
> - **开发依赖（dev dependency）**：只在写程序、测试程序时用到的包，程序交给用户以后用不着。
> - **配置文件（config file）**：写着一堆设置的文件，告诉一个工具该怎么干活。
> - **检查（lint）**：代码检查工具手里的一条条规矩。Clippy 的每一条检查都有一个名字，比如 `clippy::needless_return`（“不需要的 `return`”）。
> - **警告（warning）**：工具提醒你“这里写得不太好”的一行话。它不是报错：程序照样能编译、能运行。
> - **git 仓库和提交**：git 是记录代码改动历史的工具，用它管起来的项目文件夹叫 git 仓库；“提交”（commit）是把当前的改动记进历史。
> - **条目（item）**：代码里一项一项的东西，比如一个函数、一个结构体。
> - **属性（attribute）**：写在 `#[…]` 里、贴在某一个条目上方的标注，用来说明“这个东西有什么特别之处”。
> - **下标（index）**：元素在数组里的编号，从 0 开始。
> - **级别（level）**：一条检查管到多严：允许（allow，不管）、警告（warn，提醒但不管）、拒绝（deny，当成错误拦下来）。

ESLint 要先装一个开发依赖，要一份配置文件（`.eslintrc.*`，或者从第 9 版开始的 `eslint.config.js`），还要挑一组规矩，比如 `eslint:recommended`（ESLint 自带的推荐规矩），然后它才会报告任何东西。Clippy 这些都不用：它是工具链的一部分（要是没有它，就运行 `rustup component add clippy`），不用任何配置就能工作，它默认的那一套——检查组 `clippy::all`——已经按警告级别打开了。ESLint 把排版留给 Prettier，同样，Clippy 把排版留给 rustfmt，只看代码本身。

下面是一个 JavaScript 程序员不假思索就会写出的代码。后面的输出，来自把它存成那个 `cart` 项目的 `src/main.rs`，其中第二条警告省略了。路径按 macOS 和 Linux 上的样子显示；Windows 上打印的是 `src\main.rs`。

```rust
// Rust —— JavaScript 程序员常写的代码：能编译、能运行，Clippy 对它有两条意见
fn total(prices: &[i32]) -> i32 {
    let sum: i32 = prices.iter().sum();
    // Clippy: unneeded `return` statement — help: remove `return`（不需要 `return` 语句 —— 帮助：去掉 `return`）
    return sum;
}

fn main() {
    let mut cart = vec!["apple", "bread"];
    cart.push("milk");
    // Clippy: length comparison to zero — help: using `!is_empty` is clearer and more explicit: `!cart.is_empty()`（拿长度和 0 比较 —— 帮助：用 `!is_empty` 更清楚、更明确）
    if cart.len() > 0 {
        println!("{}", total(&[10, 20, 30])); // 60（打印出来的结果）
    }
}
```

上面这段 Rust 代码做的事：`total` 函数把一列价格加起来，存进 `sum`，再用 `return sum;` 把它交回去。`main` 造了一个购物车，加进第三件商品，然后只要购物车里的东西多于 0 件，就打印三件价格（10、20、30）的总和 `60`。这段代码没有任何毛病：它能编译、能运行，只是 Clippy 对它有两条意见。

```bash
$ cargo clippy
```

```text
    Checking cart v0.1.0 (…)
warning: unneeded `return` statement
 --> src/main.rs:5:5
  |
5 |     return sum;
  |     ^^^^^^^^^^
  |
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-…/index.html#needless_return
  = note: `#[warn(clippy::needless_return)]` on by default
help: remove `return`
  |
5 -     return sum;
5 +     sum
  |

…

warning: `cart` (bin "cart") generated 2 warnings (run `cargo clippy --fix --bin "cart" -p cart -- ` to apply 2 suggestions)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in …
```

> **💡 生活比喻**
> 第 16 章把 Clippy 比作批作文的语文老师。老师的批注有固定的格式：先写“这句啰嗦了”，旁边标上是第几页第几个字；把那句摘出来，在下面画一条线；签上用的是哪条批改标准，想不通可以去翻那本标准；最后给出改法——原来那句划掉，换上新的那句。老师批了，不等于作文不及格：你照样可以交。
>
> 对应到程序里：批注是 Clippy 的一条警告；“第几页第几个字”是 `src/main.rs:5:5`；摘出来画线的那句是带 `^^^^` 的那一行；老师签上的那条标准，是 `= note:` 里的检查名字，那本标准是它上面的网址；改法是 `help:` 后面的 diff；“照样可以交”是程序照样能运行。

这条输出不用整段读完，`…` 那一行省略的是第二条警告。读一条警告，分四步。**第一步，看开头**：一条警告开头先说哪里不对，`src/main.rs:5:5` 是文件、行号和列号——第 5 行第 5 列（把上面整个代码块连同第一行注释贴进 `src/main.rs`，行号正好对得上）。**第二步，看摘录**：接下来那一段重复了出事的那一行，用脱字符（`^^^^`）指着它说到的那个部分。**第三步，看 `= note:`**：这一行说出这条检查的名字，就是你写 `#[allow(...)]` 时要用的名字；它上面的那个网址是这条检查的说明文档。**第四步，看 `help:`**：它用 diff 的形式给出改法，`-` 是原来那一行，`+` 是新的那一行。没有任何东西失败了：Clippy 只是提醒，程序照样能运行，照样打印 `60`。

```rust
// Rust —— 两条意见都照改了：cargo clippy 现在什么也不说了
fn total(prices: &[i32]) -> i32 {
    prices.iter().sum()
}

fn main() {
    let mut cart = vec!["apple", "bread"];
    cart.push("milk");
    if !cart.is_empty() {
        println!("{}", total(&[10, 20, 30])); // 60（打印出来的结果）
    }
}
```

上面这段 Rust 代码做的事：`total` 直接把 `prices.iter().sum()` 算出的结果作为返回值交回去，不再先存进 `sum`、再写 `return`；`main` 里的条件换成了 `!cart.is_empty()`（读作“购物车不是空的”），比“长度大于 0”更直白。现在 `cargo clippy` 只打印 `Checking cart v0.1.0 (…)` 和一行 `Finished`。还有两件事要知道：

- 用下标写 `for` 循环，也就是 JavaScript 的写法（`for i in 0..prices.len()`），会得到 `clippy::needless_range_loop`，以及“直接遍历值”的建议——遍历就是把值从头到尾一个一个走一遍，不用下标（[第 12 章 — 闭包和迭代器](ch12-closures-and-iterators.md)）。
- `cargo clippy --fix` 自己动手应用那些可以放心应用的修改建议，就像 `eslint --fix` 那样——这里两条都会应用。项目不在 git 仓库里，或者有还没提交的改动时，它就拒绝运行，这样你总能撤销结果。

**关掉一条检查。** Clippy 说得对的时候就改代码，它几乎总是对的。当某条警告对你的情况并不合适时，就只在需要它的最小的那一个条目上关掉这一条检查，并且在旁边写上原因：

```rust
// Rust —— #[allow(...)] 为紧挨着它下面的那一个条目关掉一条检查
#[allow(clippy::too_many_arguments)] // 这八个值是报表格式规定的；把它们分组也帮不上忙
pub fn submit(
    id: u32, name: &str, email: &str, active: bool, street: &str, city: &str, zip: &str, country: &str,
) -> String {
    format!("{id} {name} {email} {active} {street} {city} {zip} {country}")
}
```

上面这段 Rust 代码做的事：`submit` 函数接收八个参数——一个编号、名字、邮箱、是否活跃、街道、城市、邮编、国家——用 `format!` 把它们用空格连成一句话交回去。函数上方的 `#[allow(clippy::too_many_arguments)]` 是一个属性，意思是“对下面这个函数，不要提‘参数太多’这件事”；行尾的注释写的是原因。没有这个属性，Clippy 会报告 `this function has too many arguments (8/7)`（这个函数的参数太多：8 个，上限是 7 个）。这个属性有两个作用范围：`#[allow(clippy::…)]` 管紧挨着它下面的那个条目；`#![allow(clippy::…)]` 带一个感叹号，写在 `main.rs` 或 `lib.rs` 的最顶上，管整个 crate（Rust 的 crate 就相当于 npm 的包）。这两个位置上，括号里也可以写一整组检查：`#![allow(clippy::all)]` 在所有地方关掉默认的那一组——那一条就是把 Clippy 整个关掉了。`warn` 和 `deny` 可以放在同样的位置：`#![warn(clippy::unwrap_used)]` 打开一条默认关闭的检查，它会报告每一处 `unwrap()`，这正是[第 6.1 章 — 穷尽匹配与空值安全](ch06-1-exhaustive-matching-and-null-safety.md)的规则。

**只对这一次运行定级别。** `--` 之后，可以在命令行上给检查定级别，用的还是 `allow`、`warn`、`deny` 这三个词，只是各写成一个字母：`-A` 是允许（allow），`-W` 是警告（warn），`-D` 是拒绝（deny）。`cargo clippy -- -W clippy::pedantic` 打开更严格的那一组 `clippy::pedantic`，这一组的检查误报（false positive，代码没错也被报）更多；`cargo clippy -- -D warnings` 把每一条警告都变成错误——这是该放进 CI 的命令，再加上 `--all-targets`，测试也一起检查：

```bash
$ cargo clippy --all-targets -- -D warnings
```

对修改之前的代码，两条警告会以 `error:` 的样子回来，命令以 `error: could not compile …`（“无法编译”）结束，于是 CI 的这一步就失败了。Cargo 1.97 及以后的版本不用加命令行参数也能做到这一点：在 `.cargo/config.toml` 里写 `[build] warnings = "deny"`。`cargo clippy --explain len_zero` 打印一条检查的说明文档；完整的列表在 https://clippy.rust-lang.org/main/index.html，项目在 https://github.com/rust-lang/rust-clippy。

***

## 编译器周围的工具

`cargo test` 对应 Jest 和 Vitest（两套 JavaScript 的测试框架），不用装开发依赖，也不用做任何配置；[第 14.1 章 — 测试](ch14-1-testing.md) 讲了 `#[test]`、`assert_eq!`，以及怎样读懂输出。

### rust-analyzer 和 TypeScript 语言服务器

> **📖 名词解释**（这一节的词）
> - **语言服务器（language server）**：一个一直在后台读你整个项目的程序。它不直接显示在屏幕上，而是把信息送给编辑器，让编辑器替它显示，是编辑器背后的“传话人”。TypeScript 语言服务器就是给编辑器提供 TypeScript 支持的那一个。
> - **补全（completion）**：你敲了前几个字母，编辑器替你把剩下的补上。
> - **跳转到定义、查找引用、重命名**：点一下名字就跳到它被定义的地方；找出所有用到它的地方；把所有地方的名字一起改掉。
> - **trait、`match`、结构体字面量**：trait（能力清单）规定“会做哪些事”；`match` 按情况分支；结构体字面量就是按 `名字 { 字段: 值 }` 的写法造出一个值。它们分别在第 10 章、第 6 章、第 5 章讲过。
> - **调试器（debugger）**：让程序一步一步慢慢跑、随时停下来看看变量里装着什么的工具。

[rust-analyzer](https://rust-analyzer.github.io/) 对 Rust 做的事，就是 TypeScript 语言服务器对 VS Code 做的事；安装方法也一样，装扩展 `rust-lang.rust-analyzer`（[第 2 章 — 上手入门](ch02-getting-started.md)），这个扩展自带那个程序。它读完整个项目，把补全、错误信息、跳转到定义、查找引用、重命名和鼠标悬停时显示的文档送给编辑器。它还更进一步：在代码里直接显示一个 `let` 变量推断出来的类型和参数的名字；主动提出帮你补上缺失的 trait 方法、补上 `match` 缺的分支、填上结构体字面量缺的字段；并且在 `fn main` 和每一个测试上方放 `Run`（运行）和 `Debug`（调试）按钮。VS Code 的 `settings.json`（VS Code 存设置的那个文件）里有三项设置，能让 rust-analyzer 用起来像你熟悉的工具：`"editor.formatOnSave": true` 加上 `"[rust]": { "editor.defaultFormatter": "rust-lang.rust-analyzer" }`，保存时运行 rustfmt，和 Prettier 扩展一样；`"rust-analyzer.check.command": "clippy"` 在编辑器里显示 Clippy 的检查结果，和 ESLint 扩展一样（`clippy` 比 `check` 慢）。调试要装一个调试器扩展，比如 **CodeLLDB**（`vadimcn.vscode-lldb`）：`Debug` 按钮需要它。**Even Better TOML**（`tamasfe.even-better-toml`）能帮你写 `Cargo.toml`。

> **💡 生活比喻**
> 一位助教搬了把椅子坐在你旁边，桌上摊着你这门课的全部笔记。你每次放下笔，他就把刚写的那页看一遍，小声说“这个字拼错了”；你说“这个名字在哪定义过？”，他翻到那一页指给你看；你写到一半停住，他还接着你的话往下提词。
>
> 对应到程序里：笔记是你的整个项目；放下笔是保存文件；助教把那页看一遍，是 rust-analyzer 替你运行 `cargo check`；小声提醒，是直接出现在编辑器里的错误信息；翻到定义的那一页，是跳转到定义；接着提词，是自动补全。

### cargo doc 和 typedoc

> **📖 名词解释**（这一节的词）
> - **文档注释**：写在代码里、专门用来说明“这个东西是干什么”的注释。TypeScript 里写成 `/** … */`，Rust 里写在 `///` 后面。工具能把它们收集起来，做成一个说明网站。
> - **库（library）**：给别人调用的那部分代码。crate 里标了 `pub` 的东西是公开的，别人能用；没标的是私有的。

typedoc 把 TypeScript 项目里 `/** … */` 的注释变成一个文档网站。`cargo doc` 对 Rust crate 的 `///` 注释做同样的事；`cargo doc --open` 还会在浏览器里打开结果，并以一行像 `Opening …/target/doc/cart/index.html` 这样的话结束。对一个库 crate 来说，只有 `pub` 的东西会出现；`--document-private-items` 会把其余的也显示出来（对一个程序的 `main.rs`，cargo 默认就这么做），而 `cargo test` 会把 `///` 注释里的代码块当作测试来运行。

### cargo build --release 和生产构建

> **📖 名词解释**（这一节的词）
> - **调试构建 / 发布构建**：同一段代码的两种成品。调试构建（debug build）给开发者自己用，发布构建（release build）给用户用。第 2 章讲过。
> - **优化（optimisation）**：编译器为了让程序跑得更快而做的处理，代价是编译得更慢。

`cargo build --release` 就是生产构建：优化是打开的，结果是 `target/release/` 里的一个可执行文件（Windows 上是 `cart.exe`），你的代码和每一个依赖都在里面——没有什么要再打包。它比调试构建编译得慢；[第 2 章 — 上手入门](ch02-getting-started.md) 解释了这两种构建。

### 值得知道的工具：bacon、cargo expand、cargo bench、cargo audit

> **📖 名词解释**（这一节的词）
> - **依赖（dependency）**：你的项目要用、却不是你自己写的那些包和 crate。
> - **宏（macro）**：会写代码的代码，像印章：编译之前替你盖出一模一样的一段代码。第 12.1 章讲。
> - **基准测试（benchmark）**：给一段程序计时、比一比哪种写法更快的测试。
> - **安全漏洞（vulnerability）**：一个包或 crate 里会被人利用来搞破坏的毛病。别人发现以后，会把它登记到一张公开的名单上。
> - **RustSec**：Rust 社区负责收集和公布这类安全漏洞的团队。

只有 `cargo bench` 是内建的；其余的用 `cargo install <name>` 安装，它会把这个工具下载下来、编译一次，装到你的电脑上，所有项目都能用。

> **💡 生活比喻**
> 一家餐厅里，有几样东西一直在帮忙。门口坐着一位门卫：屋子里每有一样东西被挪动，他就把整间屋子重新检查一遍，有问题马上报告。菜谱是折叠起来的，有人把它完全摊开，让每一页的全文都看得清。有人拿着秒表，给每道菜从下单到出菜计时。还有人对照一张“召回名单”，检查仓库里的每一样原料。
>
> 对应到程序里：门卫是 bacon，东西被挪动是文件改动，重新检查一遍是重新运行 `cargo check`；摊开菜谱的是 cargo expand，折起来的内容是宏，摊开后的全文是宏展开以后的代码；秒表是 cargo bench 和 criterion；召回名单是 RustSec 的漏洞通告数据库，对照名单检查是 cargo audit。

- **bacon**（`cargo install --locked bacon`）盯着项目，只要有一个文件改了，就重新运行 `cargo check`，显示在编辑器旁边的一个终端窗口里；`bacon clippy` 和 `bacon test` 换成这两项任务。它对应 nodemon，后者在一有改动时重新启动一个 Node 进程（process，正在运行中的程序）。更老的 `cargo watch` 已经不再更新了。https://github.com/Canop/bacon
- **cargo expand**（`cargo install cargo-expand`）打印一个文件在所有宏都展开以后的样子：`#[derive(Debug)]` 和 `println!` 变成了什么（[第 12.1 章 — 宏入门](ch12-1-macros-primer.md)）。https://github.com/dtolnay/cargo-expand
- **cargo bench** 是内建的，运行一个项目的基准测试。编译器自己的 `#[bench]` 属性需要 nightly 工具链，所以在 stable 上，通常的选择是 `benches/` 文件夹里的 `criterion` crate——它对应 benchmark.js 或 Vitest 的 `bench`。https://docs.rs/criterion
- **cargo audit**（`cargo install cargo-audit`）读取 `Cargo.lock`，列出在 RustSec 漏洞通告数据库里有记录的那些依赖——Rust 世界的 `npm audit`。https://rustsec.org/

***

### 速查表：JavaScript 工具和它们的 Rust 对应物

| 你需要什么 | JavaScript / TypeScript | Rust |
|:---|:---|:---|
| 编译 | `tsc` | `rustc`，由 cargo 调用 |
| 包、构建、运行 | `npm`、`yarn`、`pnpm` | Cargo：`cargo build`、`cargo run` |
| 只检查类型 | `tsc --noEmit` | `cargo check` |
| 格式化 | Prettier：`prettier --write .` | rustfmt：`cargo fmt`、`cargo fmt --check` |
| 代码检查 | ESLint：`eslint --fix` | Clippy：`cargo clippy`、`cargo clippy --fix` |
| 测试 | Jest、Vitest：`npm test` | 内建的测试运行器：`cargo test` |
| 文档 | typedoc | rustdoc：`cargo doc --open` |
| 生产构建 | `npm run build` | `cargo build --release` |
| 一有改动就重新运行 | nodemon | bacon：`bacon`、`bacon test` |
| 检查依赖有没有安全漏洞 | `npm audit` | `cargo audit` |
| 基准测试 | benchmark.js、Vitest 的 `bench` | `cargo bench` 配上 `criterion` |
| 编辑器支持 | TypeScript 语言服务器 | rust-analyzer |

> 📌 **另请参阅：** [第 8.1 章 — 包管理：Cargo 和 npm](ch08-1-package-management-cargo-vs-npm.md) 把 Cargo 的包管理命令走了一遍；[第 14.1 章 — 测试](ch14-1-testing.md) 讲 `cargo test`；[Cargo 手册](https://doc.rust-lang.org/cargo/) 里有每一条 cargo 命令。

***
