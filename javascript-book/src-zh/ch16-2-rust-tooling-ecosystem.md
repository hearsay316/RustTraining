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

### 进阶：给一条检查定级别、定数字

前面说了两件事。`#[allow(...)]` 能关掉一条检查。`-D warnings` 能把警告变成错误。这一节把它们合在一起讲。再补上两样新东西：级别还能写在哪里，数字从哪里来。

> **📖 名词解释**（这一节的词）
> - **上限**：一条检查背后藏着的一个数。实际的数超过它，这条检查才提醒。
> - **`eslint.config.js`**：ESLint 的配置文件。ESLint 的级别和上限都写在这个文件里。
> - **`clippy.toml`**：Clippy 的配置文件。放在项目文件夹里，和 `Cargo.toml` 并排。Clippy 的上限写在这个文件里。
> - **`[lints.clippy]`**：`Cargo.toml` 末尾可以加的一张表。Clippy 的级别写在这张表里。`lint` 就是“检查”，`lints` 是它的复数。

**有的检查背后藏着一个数。** 前面 `submit` 的警告写着 `this function has too many arguments (8/7)`。斜杠前面的 8，是实际的参数个数。这里说的参数，是函数括号里的那种，不是命令行上的。斜杠后面的 7，是上限。这个 7 不是定死的，可以改。

**ESLint 把级别和数写在同一行。** ESLint 有一条一模一样的规矩，叫 `max-params`（参数最多几个）。可它默认是关着的，要你自己在配置文件里打开：

```js
// JavaScript —— eslint.config.js：ESLint 的配置文件，一行一条规矩
export default [
  {
    rules: {
      "no-unused-vars": "warn",   // 定义了却没用到的变量：提醒
      "max-params": ["warn", 3],  // 参数多于 3 个：提醒
    },
  },
];
```

上面这段 JavaScript 代码做的事：它不是要运行的程序，是一份设置。`rules`（规矩）里一行一条规矩。冒号左边是规矩的名字。右边是级别，或者级别加一个数。最上面的 `export default` 是固定写法。它的意思是：把方括号里的东西交出去，当作这份配置。照着抄就行。

级别一共三个词，和 Clippy 的三个词一一对应：

| `eslint.config.js` 里写 | 意思 | Clippy 里对应的词 |
|:---|:---|:---|
| `"off"` | 关掉，不管 | 允许（allow） |
| `"warn"` | 只提醒 | 警告（warn） |
| `"error"` | 当成错误拦下来 | 拒绝（deny） |

**拿一段代码给它检查。** 下面 JavaScript 的部分看懂就行，不用动手装 ESLint。想亲手试，试后面的 Rust 部分。先是 JavaScript。一个有 8 个参数的函数，存成 `submit.js`：

```js
// JavaScript —— 一个有 8 个参数的函数
function submit(id, name, email, active, street, city, zip, country) {
  return `${id} ${name} ${email} ${active} ${street} ${city} ${zip} ${country}`;
}

console.log(submit(1, "Ada", "ada@example.com", true, "Main St", "Beijing", "100000", "CN")); // 1 Ada ada@example.com true Main St Beijing 100000 CN
```

上面这段 JavaScript 代码做的事：`submit` 收下 8 个值。它把这些值用空格连成一句话交回去。反引号里的 `${id}` 这种写法，是把 `id` 的值填进去，相当于 Rust 的 `{id}`。最后一行调用它，打印一行字。`node submit.js` 能正常运行，一个错也没有。ESLint 管的不是对不对，是写法好不好。

在一个装好了 ESLint 的 JavaScript 项目里，这样运行它：

```bash
$ npx eslint submit.js
```

`$` 后面是要打的命令，`$` 本身不用打。`npx` 的意思是“运行项目里装着的那个工具”，第 8.1 章讲过。ESLint 的报告是这样的：

```text
C:\Users\ada\cart\submit.js
  2:1  warning  Function 'submit' has too many parameters (8). Maximum allowed is 3  max-params

✖ 1 problem (0 errors, 1 warning)
```

第一行是被检查的文件的路径，你的电脑上是别的。第二行从左往右分四段：

- `2:1` 是地点：第 2 行、第 1 个字符，正是 `function` 这个词的开头。
- `warning` 是级别：只提醒。
- 中间那句的意思是“函数 `submit` 的参数太多，有 8 个，最多允许 3 个”。
- 最后的 `max-params` 是规矩的名字。

最后一行是总结：1 个问题，0 个错误，1 个警告。把配置里的 `"warn"` 改成 `"error"`，第二行的 `warning` 就变成 `error`。ESLint 以退出码 1 结束（退出码前面讲过）。

**Rust 把级别和数分开放。** 先说级别。你已经见过两种写法：写在代码里（`#[allow]`、`#[warn]`、`#[deny]`），和写在命令行上（`-A`、`-W`、`-D`）。还可以像 ESLint 那样写进项目的配置文件。就是在 `Cargo.toml` 的末尾加一张表。这张表先看懂就行，先不用加进你的项目：

```toml
[lints.clippy]
unwrap_used = "warn"       # 打开一条默认关着的检查
needless_return = "deny"   # 把默认的警告升级成错误
```

上面这段 TOML 配置做的事：表里一行一条。左边是检查的名字，不带 `clippy::`。右边是级别，用的还是那三个词。`unwrap_used` 这一条默认是关着的。写成 `"warn"`，它就打开了，每一处 `unwrap()` 都会被提醒。`needless_return` 默认是警告。写成 `"deny"`，它就升级成了错误。这张表管整个项目。只有 `cargo clippy` 会用它，`cargo build` 不理它。为什么先不用加？加上了它，再写一个多余的 `return`，`cargo clippy` 就会失败。等一个项目的代码都写顺了，再加也不迟。

**数写在另一个文件里。** 这一部分可以亲手试。先在 `cart` 文件夹里新建一个文件，起名 `clippy.toml`，和 `Cargo.toml` 并排。用 VS Code 这样做：

1. 点“文件 → 新建文本文件（Ctrl+N）”。
2. 打上 `too-many-arguments-threshold = 3` 这一行，按 Ctrl+S 保存。
3. 保存的窗口里找到 `cart` 文件夹。文件名打 `clippy.toml`，后面不要多出别的字，不然 Clippy 找不到它。

文件里只有这一行：

```toml
too-many-arguments-threshold = 3
```

`threshold` 就是“上限”。这一行只改了一条检查的上限：`too_many_arguments` 的上限，从 7 变成 3。别的检查都没动。然后把 `cart` 项目的 `src/main.rs` 换成下面这段。它就是前面的 `submit`，去掉了 `#[allow(...)]`，加了一个 `main`：

```rust
// Rust —— 八个参数的 submit，上面没有 #[allow(...)]，Clippy 会提醒
pub fn submit(
    id: u32, name: &str, email: &str, active: bool, street: &str, city: &str, zip: &str, country: &str,
) -> String {
    format!("{id} {name} {email} {active} {street} {city} {zip} {country}")
}

fn main() {
    let line = submit(1, "Ada", "ada@example.com", true, "Main St", "Beijing", "100000", "CN");
    println!("{line}"); // 1 Ada ada@example.com true Main St Beijing 100000 CN
}
```

上面这段 Rust 代码做的事和 JavaScript 那段一模一样。`submit` 收下 8 个值，用空格连成一句话交回去。`main` 调用它，打印 `1 Ada ada@example.com true Main St Beijing 100000 CN`。它能编译、能运行，只是参数太多。

然后在 `cart` 文件夹里的终端运行 `cargo clippy`。警告的第一行变成 `warning: this function has too many arguments (8/3)`。斜杠后面的上限，从 7 变成了 3。

**有一个小坑，按上面的顺序做不会踩到。** 踩到它要同时满足两件事。一是你已经运行过一次 `cargo clippy`，那时还没有 `clippy.toml`。二是你新建了 `clippy.toml`，别的文件一个字没动，就再运行 `cargo clippy`。这时 Cargo 会直接拿上一次的结果。屏幕上还是 `(8/7)`。它不知道多了一个 `clippy.toml`，觉得你的代码没变，就不重新检查了。上面是先建 `clippy.toml`，再换 `src/main.rs`，所以会重新检查。真踩到了，让它重新检查有两个办法：

- 把 `src/main.rs` 随便改一下再保存，比如在文件末尾多敲一个回车。然后再运行 `cargo clippy`。
- 先运行 `cargo clean`，它清掉上次的结果。再运行 `cargo clippy`。

试完以后，`clippy.toml` 可以删掉，或者把 `3` 改回 `7`。`src/main.rs` 可以换回前面那段注释写着“两条意见都照改了”的代码。留着这段 `submit` 也不碍事，后面要换代码时书里会说。

**这项设置叫什么名字，怎么查。** `too-many-arguments-threshold` 这个名字不用背。运行 `cargo clippy --explain too_many_arguments`（`explain` 是“解释”）。输出前面还有十几行说明和一个例子，这里只抄了最后四行。中间两个空行也是照屏幕抄的：

```text
- `too-many-arguments-threshold`:  The maximum number of argument a function or method can have


   (default: `7`)
```

第一行是 Clippy 的原文，`argument` 后面没有 `s`，不是抄错了。它的意思是：这项设置说的是“一个函数最多能有几个参数”。最后一行是默认值 7。

名字拼错了也不用怕。比如少写一个 `h`，写成 `too-many-arguments-treshold`。运行 `cargo clippy`。屏幕上要是还是上一次的警告，就是上面说的小坑。随便改一下 `src/main.rs` 再运行。Cargo 重新检查以后，报错的前六行是这样的。第 2 行很长，用 `…` 代替，下面单独说：

```text
error: unknown field name
 …
  |
1 | too-many-arguments-treshold = 3
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^ help: did you mean: `too-many-arguments-threshold`
  |
```

下面说“引文第 N 行”，从 `error:` 那一行数起。引文第 1 行 `unknown field name` 是“不认识这个名字”。引文第 2 行是地点，屏幕上是 `--> \\?\C:\Users\ada\cart\clippy.toml:1:1`。出事的是 `clippy.toml` 的第 1 行第 1 个字符，不是 `main.rs`。路径开头的 `\\?\` 是 Windows 给路径加的记号，先不用管。macOS 和 Linux 上没有它。引文第 4 行摘出你打的那一行。引文第 5 行一排脱字符指着拼错的名字。脱字符后面紧跟的 `help: did you mean:`，意思是“你是不是想写……”。再后面的 `too-many-arguments-threshold` 就是正确的名字。引文没抄的下半段里有一行 `= note: possible values:`。它把所有能用的名字列了一遍。照着改就行。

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

***

## 进阶：什么时候用哪个工具

速查表是从 JavaScript 工具出发，找对应的 Rust 工具。这一节换一个角度。不问你用什么工具，问你正在做什么事。按你正在做的事，挑一条命令运行就行，不用每次全跑一遍。

| 你正在做什么 | 运行什么 | 为什么是它 |
|:---|:---|:---|
| 正在写代码，想知道写得对不对 | `cargo check` | 只检查，不做出程序，比 `cargo build` 快 |
| 想让写法更地道 | `cargo clippy` | 编译器报过的问题以外，再多挑一轮写法上的问题 |
| 一段代码写完了 | `cargo fmt` | 把排版排整齐 |
| 改了一个函数，或者它上面的 `///` 说明 | `cargo test` | 确认没改坏；`///` 里的示例也跟着跑一遍（前面 `cargo doc` 那一节说过） |
| 准备提交 | `cargo fmt --check`、`cargo clippy --all-targets -- -D warnings`、`cargo test` | 和 CI 里跑的命令一样，在你自己的电脑上先发现问题 |
| 要把程序交给用户 | `cargo build --release` | 做出优化过的成品，也就是发布构建 |

表里的六个时候，前四行是平时写代码就会用到的。其中写得最多的是 `cargo check` 和 `cargo fmt`。后两行不用天天做。带 `-D warnings` 的那一条留到准备提交时再跑。`--release` 是程序要交给别人的那天才用。

平时 `cargo clippy` 报了警告，最好当场照着改掉再往下写。第 16 章说过：要像对待 `tsc` 报的错一样对待它们。实在要留到以后再改的，提交前也得让 `cargo clippy --all-targets -- -D warnings` 一条警告也不剩。因为 CI 里跑的就是它。在你自己的电脑上剩一条，CI 的那一步就会失败。

***

## 进阶：这一章常见的两个错误

工具用错的时候，报错很少直接说“你用错了”。下面两个坑最容易踩到。

想亲眼看到，照这三步做：

1. 把输入法切到英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。中文输入法打出来的括号、引号、分号，电脑不认。
2. 打开一个终端，停在 `cart` 项目里。提示符的最后是 `cart`，就说明对了。还没有 `cart` 项目？在放项目的那个文件夹里运行 `cargo new cart`，再 `cd cart`。不知道怎么在某个文件夹里开终端？用文件资源管理器打开 `cart` 文件夹，在地址栏输入 `powershell`，按回车。这是第 2 章的办法。
3. 下面的命令都在这个终端里运行。错误二要换代码。到那时把 `src/main.rs` 的内容全删掉，换成书里给的那段，保存。第一行中文注释可以不打，不打的话报错里的行号各减 1。

这一节引的输出，照 Windows 的屏幕抄。macOS 和 Linux 上有两处不一样。一是路径里的斜杠，Windows 是 `\`，那边是 `/`。二是命令的名字，Windows 上写 `cargo.exe`，那边只写 `cargo`。

### 错误一：把 `-D warnings` 写在了 `--` 的前面

前面说，`cargo clippy -- -D warnings` 把每一条警告都变成错误。很容易少打那个 `--`：

```bash
$ cargo clippy -D warnings
```

```text
error: unexpected argument '-D' found

Usage: cargo.exe check [OPTIONS]

For more information, try '--help'.
```

这个报错没有 `-->` 箭头那一行，也没有脱字符，只看 `error:` 那一行。`unexpected argument` 是“不认识的参数”。这里说的是命令行上的参数，不是函数的。Cargo 说：我不认识 `-D`。后面两行的意思是：用法是 `cargo check` 加一些选项；想了解更多，试一试 `--help`。

为什么错：`--` 是一道分界线。它前面的选项，由 Cargo 自己读。它后面的，Cargo 不看，原封不动转交给 Clippy。`-D` 写在了前面，Cargo 读到了它。准确地说，读它的是 `cargo clippy` 底下替你跑的那次 `cargo check`。报错里的 `Usage: cargo.exe check` 说的就是它。这次 `cargo check` 是谁跑的，这一章最后的选读会讲。Cargo 的选项里没有 `-D`，所以报错。Clippy 根本没收到它。这个错在 Cargo 读命令的时候就发生了，还没轮到你的代码。

改法是把 `--` 补上：

```bash
$ cargo clippy -- -D warnings
```

这样 Cargo 把 `-D warnings` 转交给 Clippy。Clippy 收到它，每一条警告都变成 `error:`。想亲眼看，先把“Clippy 和 ESLint”那一节开头那段代码换进 `src/main.rs`。它有两条警告。这两条会以 `error:` 开头回来，最后以 `error: could not compile …` 结束，前面说过。你的 `src/main.rs` 里一条警告也没有的话，屏幕上只有 `Checking` 和 `Finished`。

以后看到 `unexpected argument`，先想一想：有没有哪个选项应该写到 `--` 的后面。同样的道理，`cargo run --release` 里的 `--release` 是 Cargo 的选项。想把它交给你的程序，要写 `cargo run -- --release`。第 2 章讲过。`--` 的两边各归谁管，这一章最后的“进阶（选读）：`cargo clippy` 背后发生了什么”讲得更细。

### 错误二：检查的名字照着警告的标题拼

前面讲过，读一条警告的第三步是看 `= note:`。那一行写着检查的名字。有人跳过这一步，直接照着警告的标题拼名字。标题是 ``unneeded `return` statement``，就拼了一个 `unneeded_return`：

```rust
// Rust —— ❌ 检查的名字拼错了：原来的警告还在，又多了一条新的
#[allow(clippy::unneeded_return)]
fn total(prices: &[i32]) -> i32 {
    let sum: i32 = prices.iter().sum();
    return sum;
}

fn main() {
    println!("{}", total(&[10, 20, 30])); // 60
}
```

上面这段 Rust 代码做的事：`total` 把一列价格加起来，用 `return` 交回去。这和前面那个例子一样。它上方的 `#[allow(clippy::unneeded_return)]` 想关掉“不需要 `return`”这条检查。可名字拼错了。运行 `cargo clippy`，得到两条警告。第一条是新来的：

```text
warning: unknown lint: `clippy::unneeded_return`
 --> src\main.rs:2:9
  |
2 | #[allow(clippy::unneeded_return)]
  |         ^^^^^^^^^^^^^^^^^^^^^^^ help: did you mean: `clippy::needless_return`
  |
  = note: `#[warn(unknown_lints)]` on by default
```

还是照前面的四步读。下面说“引文第 N 行”，指的是书里引的这七行。从 `warning:` 那一行数起，它是第 1 行。

- **第一步，看开头**（引文第 1 行）：`unknown lint` 是“不认识的检查”。`clippy::unneeded_return` 这个名字根本不存在。
- **第二步，看摘录**（引文第 2 到 5 行）：`src\main.rs:2:9` 是地点。代码第 2 行、第 9 个字符。数一数：`#[allow(` 是 8 个字符，第 9 个正是 `clippy` 的 `c`。代码的行号把第一行注释算在内。你没抄注释，它就在你的文件里的第 1 行，引文里的 2 也会变成 1。第 4 行摘出出事的那一行代码。第 5 行的脱字符 `^^^^` 指着整个 `clippy::unneeded_return`。
- **第三步，看 `= note:`**（引文第 7 行）：这条提醒叫 `unknown_lints`，默认开着。名字前面没有 `clippy::`，说明它是编译器自己的提醒，不是 Clippy 的。
- **第四步，看 `help:`**（引文第 5 行末尾）：这次的 `help:` 没有另起一行，紧跟在脱字符后面。`did you mean` 是“你是不是想写……”。后面跟着它猜的名字：`clippy::needless_return`。这次猜对了。可它也会猜错。把 `too_many_arguments` 拼成 `too_many_args`，它猜的是 `too_many_lines`。所以别照着猜的改。

第二条警告就是前面见过的 ``unneeded `return` statement``，这里省略。为什么错：名字没对上，`#[allow(...)]` 就什么也没关掉。原来那条警告照旧，还多了一条“不认识的检查”。

改法：要抄的名字不在这条“不认识的检查”里。它在第二条警告里，就是真正提醒你的那一条。它的 `= note:` 写着 `#[warn(clippy::needless_return)]`。照着它抄：

```rust
// Rust —— ✅ 名字照着第二条警告的 = note: 那一行抄
#[allow(clippy::needless_return)] // 只演示写法：这条警告说得对，最好还是像前面那样去掉 return
fn total(prices: &[i32]) -> i32 {
    let sum: i32 = prices.iter().sum();
    return sum;
}

fn main() {
    println!("{}", total(&[10, 20, 30])); // 60
}
```

上面这段 Rust 代码做的事和刚才一样，还是打印 `60`。变的只是名字：`unneeded_return` 换成了 `needless_return`。现在 `cargo clippy` 只打印 `Checking` 和一行 `Finished`。

**顺便说一个小坑。** `cargo clippy --fix` 要改你的文件，所以它先确认你能把改动撤销。确认的办法是看 git。两条都满足它才肯运行：项目在 git 仓库里，改动都提交了。有一条不满足，它就拒绝运行。两段报错，屏幕上一次只出现一段：

```text
error: no VCS found for this package and `cargo fix` can potentially perform destructive changes; if you'd like to suppress this error pass `--allow-no-vcs`

error: the working directory of this package has uncommitted changes, and `cargo fix` can potentially perform destructive changes; if you'd like to suppress this error pass `--allow-dirty`, or commit the changes to these files:
```

第一段的意思是：这个项目不在版本管理里。VCS 是 version control system 的缩写，意思是“版本管理系统”。git 就是一种 VCS。第二段的意思是：有还没提交的改动。`dirty` 是“脏的”，指的就是这种改动。两段中间说的是同一件事：改动可能是破坏性的（destructive）。这里的 `cargo fix` 不是你打错了。`cargo clippy --fix` 底下用的就是它。`suppress this error` 是“压掉这个报错”。每段的末尾都给了办法，照着加选项就行：

```bash
$ cargo clippy --fix --allow-dirty      # 有还没提交的改动时
$ cargo clippy --fix --allow-no-vcs     # 项目不在 git 仓库里时
```

加上选项，它就不帮你把关了。所以运行之前，先自己运行一遍 `cargo clippy`。看看它要改的地方，你是不是都同意。

***

## 进阶（选读）：`cargo clippy` 背后发生了什么

读不懂可以先跳过。这一节讲两件事。一是 Cargo 怎么处理 `clippy` 这个它不认识的词。二是 `cargo clippy` 底下到底运行了什么。讲完这两件，`--` 的两边各归谁管，也就清楚了。

> **📖 名词解释**（这一节的词）
> - **子命令（subcommand）**：跟在 `cargo` 后面的那个词。`cargo build` 里的 `build` 是一个子命令，`cargo clippy` 里的 `clippy` 也是。
> - **包装程序（wrapper）**：套在另一个程序外面的一层。里面的程序照常干活，外面这一层在前后加上自己要做的事。
> - **`-v`**：加在 cargo 命令后面，让它把实际运行的命令一行行打印出来。`v` 是 verbose（啰嗦的）的首字母。

> **💡 生活比喻**
> 换一个比方，只在这一节用。前面一直把 cargo 叫管家，这里把它想成一家快递公司的分拣员。分拣员手里只有一张固定的项目单：加急、保价、货到付款。每个包裹上贴着一张单子。单子上画着一道线。线前面的字，分拣员自己读，照着办。线后面的字，他看也不看，原封不动抄下来，交给最后干活的那个人。公司还有一条规矩：单子上写了项目单没有的项目，分拣员就去找一个名字正好对得上的同事，把整个包裹交给他。同事拿到包裹，又填了一张新单子，交给同一位分拣员。新单子上写的项目，是项目单上有的那一个：检查。
>
> 有一天，来接班的是一位爱挑毛病的质检员。他先把原来那套检查流程从头走一遍，一步不少。再按自己口袋里的一张额外清单，多查几处。
>
> 对应到程序里：分拣员是 Cargo。项目单是 Cargo 自己会的子命令，`build`、`check`、`run` 这些。包裹上的单子，是你敲的那一行命令。那道线是 `--`。被找来的同事，是名叫 `cargo-clippy` 的程序。同事填的新单子，是 `cargo-clippy` 替你运行的那次 `cargo check`。最后干活的那个人，看是哪条命令。`cargo clippy` 时，是来接班的质检员 `clippy-driver`。`cargo run` 时，是你自己写的程序。来接班的质检员替的是编译器 `rustc` 的班。原来那套流程，是编译器自己的检查。额外的清单，是 Clippy 的检查。

**第一件事：Cargo 并不认识 Clippy。** 错误一那段报错里，中间那行写的是 `Usage: cargo.exe check [OPTIONS]`。`cargo clippy` 在底下跑的，原来是一次 `cargo check`。沿着这条线索往下看。

`build`、`check` 这些子命令是 Cargo 自己会的。`clippy` 不在其中。你敲 `cargo clippy`，Cargo 做的只是去找一个名字叫 `cargo-clippy` 的程序。找到就交给它去办，这就是比喻里“找名字对得上的同事”。运行 `cargo --list`，它列出所有能运行的命令。第一行是 `Installed Commands:`（装好的命令）。往下找，有一行以 `clippy` 开头。Clippy 装好以后才有这一行：

```text
Installed Commands:
    …
    clippy               Checks a package to catch common mistakes and improve your Rust code.
```

`…` 那一行省略了中间的很多行。每个命令后面那段英文，是它的一句话说明。`clippy` 后面那句的意思是“检查一个包，抓住常见的错误，改进你的 Rust 代码”。

用 `cargo install` 装出来的工具也是同样的道理。程序的名字以 `cargo-` 开头的，可以用 `cargo 名字` 运行，cargo-expand 是这样。不是的，比如 bacon，就直接敲它的名字 `bacon`。没装就硬敲 `cargo bacon`，得到的是：

```text
error: no such command: `bacon`

help: view all installed commands with `cargo --list`
help: find a package to install `bacon` with `cargo search cargo-bacon`
```

`no such command` 是“没有这个命令”。两行 `help:` 是提示。一行让你用 `cargo --list` 看所有装好的命令。一行让你用 `cargo search cargo-bacon` 去找一个能装的包。`search` 是“搜索”。

**第二件事：Clippy 站在编译器的位置上干活。** 被找来的 `cargo-clippy` 做了什么？它填了一张新单子：替你运行了一次 `cargo check`。错误一里读到 `-D` 的，就是读这张新单子的 Cargo。只是这一次，“编译器”从 `rustc` 换成了 `clippy-driver`。

要看证据，在 `cargo clippy` 后面加上 `-v`。可 Cargo 会偷懒。代码没变，它就直接拿上一次的结果。这时 `-v` 也看不到下面要找的 `Running` 那一行。所以先让它重新检查。把 `src/main.rs` 随便改一下保存，比如文件末尾多敲一个回车。或者先运行 `cargo clean`。然后在 `cart` 文件夹里的终端运行 `cargo clippy -v`。改过文件的话，屏幕上会多一行以 `Dirty` 开头。它说的是 the file `src\main.rs` has changed。意思是“这个文件改过了”，先不用管。`Checking` 那行的下面，就是 `Running` 那一行。路径的前半段和后面的很多选项都用 `…` 省略了：

```text
     Running `…\bin\clippy-driver.exe '…\bin\rustc.exe' --crate-name cart --edition=2024 'src\main.rs' …`
```

`Running` 是“正在运行”。这一行先是 `clippy-driver.exe`。后面单引号里紧跟的，才是真正的 `rustc.exe`。`--crate-name cart` 说的是项目的名字。`--edition=2024` 是这个项目用的版次，第 8.1 章讲过。`clippy-driver` 是一个包装程序：里面包着 `rustc`，外面多了一圈 Clippy 的检查。它先把编译器该做的检查全部做完，再把自己那一套补上。这就是比喻里“接班的质检员”：原来的流程一步不少，再多查几处。

知道了这一点，前面见过的三件事就都说得通了。

**第一，两种警告长得一模一样。** Clippy 的警告和编译器的警告，格式相同。都有 `-->` 箭头、摘录和脱字符。因为报出它们的，是包在里面的同一个 `rustc`。所以读的办法也一样，还是那四步。

**第二，`cargo clippy` 报的警告有两种来源。** 下面这段代码，编译器和 Clippy 各报一条。把它换进 `src/main.rs`，保存：

```rust
// Rust —— 同一段代码，编译器和 Clippy 各报一条警告
fn total(prices: &[i32], member: bool) -> i32 {
    let sum: i32 = prices.iter().sum();
    return sum;
}

fn main() {
    println!("{}", total(&[10, 20, 30], true)); // 60
}
```

上面这段 Rust 代码做的事：`total` 多了一个参数 `member`（会员）。可函数里一次也没用到它。它还用 `return` 交回 `sum`，和前面见过的一样。`main` 调用它，打印 `60`。代码能编译、能运行，只是有两条警告。

三条命令，结果不一样：

| 命令 | 结果 |
|:---|:---|
| `cargo build` | 1 条警告：编译器报“参数 `member` 没用上” |
| `cargo clippy` | 2 条：上面那一条，加上 Clippy 报的“不需要 `return`” |
| `cargo clippy -- -D warnings` | 2 条错误，编译失败 |

编译器报的那一条是这样的：

```text
warning: unused variable: `member`
 --> src\main.rs:2:26
  |
2 | fn total(prices: &[i32], member: bool) -> i32 {
  |                          ^^^^^^ help: if this is intentional, prefix it with an underscore: `_member`
  |
  = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default
```

`unused variable` 是“没用的变量”。这句是说：`member` 这个参数造出来了，一次也没人用。Rust 把参数也算作变量，所以这里说变量。脱字符后面的 `help:` 是建议：要是故意的，就在名字前加一个下划线，写成 `_member`。Clippy 报的那一条，就是前面的 ``unneeded `return` statement``。怎么分清是谁报的？看每条的 `= note:`。编译器那条写的是 `#[warn(unused_variables)]`，名字前面没有 `clippy::`。Clippy 那条写的是 `#[warn(clippy::needless_return)]`，名字带 `clippy::`。`::` 读作“里面的”，第 2 章讲过。

用 `cargo clippy -- -D warnings` 跑的时候，两条的 `= note:` 换了个样子。下面两行就是，上面一行是编译器那条的，下面一行是 Clippy 那条的：

```text
  = note: `-D unused-variables` implied by `-D warnings`
  = note: `-D clippy::needless-return` implied by `-D warnings`
```

`implied by` 是“由……带出来的”。整句的意思是“这个级别是 `-D warnings` 带出来的”。名字里的 `_` 变成了 `-`，带 `clippy::` 的还是 Clippy 那条。

**第三，`-D warnings` 两种警告一起管。** `warnings` 是编译器内置的一个组，意思就是“所有警告”。所以 `-D warnings` 不分是谁报的，一律变成错误。可 `cargo check` 和 `cargo build` 后面不能接 `-- -D warnings`。它们不像 `cargo clippy` 那样替你转交选项。Cargo 读到 `-D`，就报前面那个 `unexpected argument`。

`--` 的意思到这里就清楚了。它前面的，Cargo 自己读。它后面的，Cargo 不看，转交给这条命令最后调用的那个程序。`cargo run` 交给你的程序。`cargo test` 交给测试程序。`cargo clippy` 交给 `clippy-driver`。`-A`、`-W`、`-D` 正是编译器给检查定级别的写法。所以它们要写在那道线的后面。

> 📌 **另请参阅：** [第 8.1 章 — 包管理：Cargo 和 npm](ch08-1-package-management-cargo-vs-npm.md) 把 Cargo 的包管理命令走了一遍；[第 14.1 章 — 测试](ch14-1-testing.md) 讲 `cargo test`；[Cargo 手册](https://doc.rust-lang.org/cargo/) 里有每一条 cargo 命令。

***
