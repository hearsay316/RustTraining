# Rust 的 crate 和模块 {#rust-crates-and-modules}

> **你将学到什么：** Rust 是怎样把代码组织成模块（module）和 crate 的——默认私有的可见性、`pub` 修饰符、工作区（workspace），还有 `crates.io` 生态系统（ecosystem）。它们取代了 C/C++ 的头文件、`#include`，以及 CMake 的依赖管理。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **crate**：Rust 里的“包”，一整个程序或者一个库。你自己写的程序是一个 crate，你下载来用的每个 Rust 库也是一个 crate。
> - **模块**（module）：crate 里面分出来的一块代码。一个 crate 太大，就拆成几块，每块管一件事，每一块就是一个模块。模块里面还可以再套小模块。
> - **修饰符**（modifier）：写在定义前面、用来改变定义性质的一个词。`pub` 就是一个修饰符，写上它就是“公开”。
> - **关键字**（keyword）：语言里留着当专用的英文单词，比如 `mod`、`pub`、`use`。你不能拿它们当别的名字用。
> - **可见性**（visibility）：一样东西“谁能看见、谁能用”。**私有**（private）表示只有自己模块里能用；**公开**（public）表示别的地方也能用。Rust 默认是私有的，想公开，要在前面写 `pub`。
> - **作用域**（scope）：在代码的某个位置，不用加任何前缀就能直接叫出来的那批名字。一个名字在你的作用域里，你才能直接用它。
> - **`super`**：“上一层”的意思。`use super::` 就是从上一层的模块（父模块）里拿东西。
> - **`main.rs` 和 `lib.rs`**：一个 crate 的“正门”，也叫 crate 根（crate root）。可执行程序从 `main.rs` 开始，库从 `lib.rs` 开始。
> - **工作区**（workspace）：把好几个 crate 放在一起管理的办法。后面细讲。
> - **`crates.io`**：大家存放、共享 crate 的“超市”，也可以想成手机上的应用商店。后面细讲。
> - **头文件、`#include`、CMake**：C/C++ 里和本章对应的几样东西。头文件（`.h` 文件）写着“有哪些函数、哪些类型可以用”；`#include` 把头文件的内容搬进当前的源文件；CMake 是 C/C++ 常用的构建工具，负责指挥编译和链接，也包括管理依赖。

先打个比方。

> **💡 生活比喻**
> 把一个 crate 想成一栋房子，模块是房子里的一个个房间。每个房间里的东西，默认是这个房间的私人物品：只有这间房自己人在用，走廊对面房间的人（同一个 crate 里的别的模块）看不见，也拿不到。主人想让别人也能用某样东西，得在它上面贴一张“公开”的牌子。这张牌子就是 `pub`。
>
> 贴了“公开”的牌子，东西也不会自己跑到别人手里。别的房间的人想用它，得自己走一趟，把它拿到手边。这一趟就是 `use`。房间里再隔出来的小间（子模块），想用大房间（父模块）里的东西，就往上一层去拿，所以写成 `use super::`。
>
> 还有一条：新隔出来一个房间（新建一个 `.rs` 源文件），它不会自动算作这个 crate 的一部分。得在门口的登记簿（`main.rs` 或 `lib.rs`）上写一行，把它登记上，才算数。
>
> 对应到程序里：房子是 crate；房间是模块；私人物品是模块里默认私有的类型；“公开”的牌子是 `pub`；把东西拿到手边是 `use`；“往上一层去拿”是 `super`。

- 模块是 crate 里组织代码的基本单位
    - 每个源文件（`.rs` 文件）本身就是一个模块。在文件里还可以用 ```mod``` 关键字创建嵌套的模块（模块里面再套的小模块）
    - （子）模块里的所有类型默认都是**私有**的：在同一个 crate 里，外面看不见它们，除非明确地用 ```pub```（public，公开）标记出来。```pub``` 的公开范围还可以进一步收窄，比如写成 ```pub(crate)```（意思是只对这个 crate 内部公开）等
    - 就算一个类型是公开的，除非用 ```use``` 关键字把它导入，否则它不会自动出现在另一个模块的作用域里。子模块可以用 ```use super::``` 来引用父模块（上一层模块）里的类型
    - 源文件（`.rs` 文件）不会自动成为 crate 的一部分，**除非**在 ```main.rs```（可执行程序）或 ```lib.rs``` 里明确地列出它们

# 练习：模块和函数 {#exercise-modules-and-functions}

- 我们来试着修改 [hello world](https://play.rust-lang.org/?version=stable&mode=debug&edition=2021&gist=522d86dbb8c4af71ff2ec081fb76aee7)（“你好，世界”程序），让它去调用另一个函数
    - 前面说过，函数是用 ```fn``` 关键字定义的。```->``` 用来说明这个函数会返回一个值（不写的话，默认什么都不返回，也就是 void），返回值的类型是 ```u32```（无符号 32 位整数，也就是不带负号的 32 位整数）
    - 函数是按模块划分作用域的。也就是说，两个模块里各有一个名字一模一样的函数，也不会撞名
        - 按模块划分作用域这条规则，对所有类型都适用（举个例子，```mod a { struct foo; }``` 里的 ```struct foo``` 是一个类型（```a::foo```），它和 ```mod b { struct foo; }``` 里的那个（```b::foo```）不是同一个类型）

> **📖 名词解释**
> - **void**：C/C++ 里的说法，意思是“这个函数不返回任何值”。
> - **结构体**（struct）：自己定义的一种数据类型。`struct foo` 就是定义了一个叫 `foo` 的结构体类型。
> - **撞名**（name collision）：两个东西取了同一个名字，分不清谁是谁。
> - **`::`（路径分隔符）**：`a::foo` 读作“`a` 模块里的 `foo`”。它像文件夹路径里的斜杠，一级一级地告诉你东西在哪里。

**起始代码** —— 把函数补完整：

```rust
mod math {
    // TODO：在这里实现 pub fn add(a: u32, b: u32) -> u32
}

fn greet(name: &str) -> String {
    // TODO：返回 "Hello, <name>! The secret number is <math::add(21,21)>" 这句话
    todo!()
}

fn main() {
    println!("{}", greet("Rustacean"));
}
```

> **📖 名词解释**
> - **`mod math { ... }`**：声明一个名叫 `math` 的模块，大括号里的东西都属于它。
> - **`todo!()`**：一个占位用的宏，意思是“这里还没写”。程序一跑到它就会停下来报错，提醒你把这里补上。

<details><summary>参考答案（点击展开）</summary>

```rust
mod math {
    pub fn add(a: u32, b: u32) -> u32 {
        a + b
    }
}

fn greet(name: &str) -> String {
    format!("Hello, {}! The secret number is {}", name, math::add(21, 21))
}

fn main() {
    println!("{}", greet("Rustacean"));
}
// 输出：Hello, Rustacean! The secret number is 42
```

</details>

答案里有两处值得注意。第一，`add` 的前面加了 `pub`。`greet` 住在 `math` 模块外面，`add` 要是不公开，`greet` 就看不见它。第二，调用时写的是 `math::add(21, 21)`：名字前面的 `math::` 是在告诉编译器“到 `math` 模块里去找 `add`”。

## 工作区和 crate（包） {#workspaces-and-crates-packages}

先打个比方。

> **💡 生活比喻**
> 一个大文件袋里装着几个小文件夹。每个小文件夹各管各的事：里面有自己的说明书（自己的 `Cargo.toml`）和自己的材料（自己的代码）。文件袋的封面上贴着一张清单，写着这个袋子里有哪几个小文件夹。
>
> 一个小文件夹想用另一个小文件夹里的东西，得在自己的说明书上登记一句：“我要用某某文件夹里的东西。”
>
> 对应到程序里：大文件袋是工作区（workspace）；小文件夹是一个个 crate（包）；封面上的清单是工作区根目录的 `Cargo.toml` 里的成员名单；那句登记叫作依赖（dependency）。

- 任何一个有一定规模的 Rust 项目，都应该用工作区来组织它的各个组件 crate
    - 工作区其实就是一组放在本地的 crate，构建目标程序（最终要生成的可执行文件）时会用到它们。工作区根目录（最外层那一层）的 `Cargo.toml` 里，应该写明它由哪些成员包（crate）组成

```toml
[workspace]
resolver = "2"
members = ["package1", "package2"]
```

```text
workspace_root/
|-- Cargo.toml      # Workspace configuration
|-- package1/
|   |-- Cargo.toml  # Package 1 configuration
|   `-- src/
|       `-- lib.rs  # Package 1 source code
|-- package2/
|   |-- Cargo.toml  # Package 2 configuration
|   `-- src/
|       `-- main.rs # Package 2 source code
```

上面这段 `Cargo.toml` 和这张文件夹结构图，说的是同一个工作区。代码块里的英文注释不能改，在这里用中文说一遍：

- `[workspace]` 这一段是工作区的设置。`resolver = "2"` 指定用第 2 版的解析器（resolver），也就是 Cargo 用来决定各个依赖怎么搭配、各用哪个版本的规则。`members` 是成员名单，列出工作区里有哪些成员，这里是 `package1` 和 `package2`。
- 结构图从上往下读：最外层是 `workspace_root/` 文件夹，里面有一个 `Cargo.toml`（注释：工作区的设置），还有 `package1/` 和 `package2/` 两个文件夹。
- 每个成员文件夹里各有自己的 `Cargo.toml`（注释：各自的包设置）和一个 `src/` 文件夹，源代码就放在 `src/` 里。`package1` 里是 `lib.rs`，所以它是一个库；`package2` 里是 `main.rs`，所以它是一个可执行程序。

---

## 练习：使用工作区和包的依赖 {#exercise-using-workspaces-and-package-dependencies}

- 我们来创建一个简单的包，然后在我们的 ```hello world``` 程序里用它
- 创建工作区的文件夹
```bash
mkdir workspace
cd workspace
```
- 创建一个叫 `Cargo.toml` 的文件，把下面的内容写进去。这样就创建了一个空的工作区
```toml
[workspace]
resolver = "2"
members = []
```
- 添加包（```cargo new --lib``` 表示建的是一个库，而不是可执行程序）
```bash
cargo new hello
cargo new --lib hellolib
```

这几步分别做了什么：

- `mkdir workspace` 新建一个叫 `workspace` 的文件夹；`cd workspace` 进入这个文件夹。
- 然后在里面放一个 `Cargo.toml`。它只有 `[workspace]`、`resolver = "2"` 和一份空的成员名单 `members = []`，所以这是一个还没有任何成员的空工作区。
- 最后建两个包：`hello` 是可执行程序；`hellolib` 是库，`--lib` 这个参数就是在说“我要建的是库”。

> **📖 名词解释**
> - **可执行程序**（executable）：能直接运行的程序。`cargo new hello` 建出来的 `hello` 就是这一种，它的代码从 `src/main.rs` 开始。
> - **库**（library）：自己不直接运行，是写好给别人“拿去用”的一包代码。`cargo new --lib hellolib` 建出来的 `hellolib` 是这一种，它的代码从 `src/lib.rs` 开始。
> - **依赖**（dependency）：你的程序要用到的、别人写好的东西。“A 依赖 B”就是说 A 离不开 B，构建 A 的时候得先把 B 准备好。

## 练习：使用工作区和包的依赖

- 看一看 `hello` 和 `hellolib` 里生成的 `Cargo.toml`。注意，这两个都已经被加进上一级的 ```Cargo.toml``` 里了
- ```hellolib``` 里有 ```lib.rs```，这说明它是一个库包（想要自定义的话，见 https://doc.rust-lang.org/cargo/reference/cargo-targets.html）
- 在 `hello` 的 ```Cargo.toml``` 里添加对 ```hellolib``` 的依赖
```toml
[dependencies]
hellolib = {path = "../hellolib"}
```
- 使用 ```hellolib``` 里的 ```add()```
```rust
fn main() {
    println!("Hello, world! {}", hellolib::add(21, 21));
}
```

最后两段的意思是：在 `hello` 的依赖清单 `[dependencies]` 里登记一行，说自己要用 `hellolib`，它就在上一级文件夹的 `hellolib` 文件夹里（`path` 写的是那个包所在的路径，`..` 表示上一级文件夹）。登记好以后，`hello` 里就可以写 `hellolib::add(21, 21)` 了。

<details><summary>参考答案（点击展开）</summary>

完整的工作区搭建步骤如下：

```bash
# Terminal commands
mkdir workspace && cd workspace

# Create workspace Cargo.toml
cat > Cargo.toml << 'EOF'
[workspace]
resolver = "2"
members = ["hello", "hellolib"]
EOF

cargo new hello
cargo new --lib hellolib
```

这段命令里的英文注释说的是：第一组是“终端命令”，第二组是“创建工作区的 Cargo.toml”。

- `mkdir workspace && cd workspace`：新建 `workspace` 文件夹，成功后马上进入它。`&&` 的意思是“前一条成功了，再做后一条”。
- `cat > Cargo.toml << 'EOF'` 到 `EOF` 之间的那几行，会被写进 `Cargo.toml`。写进去的是工作区的设置：`resolver = "2"`，成员（`members`）是 `hello` 和 `hellolib`。
- 最后两行 `cargo new` 建出两个包：`hello` 是可执行程序，`hellolib` 是库。

```toml
# hello/Cargo.toml — add dependency
[dependencies]
hellolib = {path = "../hellolib"}
```

这段要写进 `hello/Cargo.toml`。注释说的是“添加依赖”：在 `[dependencies]` 里加上 `hellolib = {path = "../hellolib"}` 这一行。

```rust
// hellolib/src/lib.rs —— 里面的 add() 是 cargo new --lib 自动生成的
pub fn add(left: u64, right: u64) -> u64 {
    left + right
}
```

```rust,ignore
// hello/src/main.rs
fn main() {
    println!("Hello, world! {}", hellolib::add(21, 21));
}
// 输出：Hello, world! 42
```

</details>

# 使用 crates.io 上的社区 crate {#using-community-crates-from-cratesio}

先打个比方。

> **💡 生活比喻**
> 新手机出厂时只装了最基础的几个应用，这是有意为之：手机厂商把其他功能留给应用商店。你需要什么，就去商店里找大家做好的应用来装。Rust 也是这样：标准库故意保持小巧，其余功能去 `crates.io` 这个“应用商店”里找社区做好的 crate。
>
> 挑应用的时候，你会看两件事：它是不是已经做得比较成熟了，是不是还有人一直在更新维护。拿不准的时候，问问懂行的人。
>
> 对应到程序里：手机自带的几个应用是标准库；应用商店是 `crates.io`；商店里的应用是社区 crate；“做得比较成熟”看的是版本号，“有人在维护”看的是它还在不在更新。

> **📖 名词解释**
> - **生态系统**（ecosystem）：围着 Rust 转的一整套东西：crate、工具、资料都在里面。“社区 crate”就是大家（而不是 Rust 官方）做出来共享的 crate。
> - **标准库**（standard library）：Rust 自带的基础工具箱，装 Rust 的时候就一起装好了，不用另外下载。
> - **成熟度**（maturity）：一个东西做得有多完善、多可靠。
> - **维护**（maintain）：有人持续地修问题、做更新。
> - **经验法则**（rule of thumb）：不算硬性规定、但平时照着做一般不会错的做法。

- Rust 有一个很有活力的社区 crate 生态系统（见 https://crates.io/）
    - Rust 的理念是让标准库保持精简，把各种功能外包给社区 crate
    - 用不用社区 crate，并没有一定之规；不过经验法则是：要确认这个 crate 的成熟度还不错（从版本号就能看出来），而且还有人在积极维护。要是拿不准某个 crate，就去请教公司内部的人
- 发布在 ```crates.io``` 上的每个 crate 都有主版本号和次版本号
    - 大家期望各个 crate 都遵守这里定义的、关于主版本和次版本的 ```SemVer``` 指南：https://doc.rust-lang.org/cargo/reference/semver.html
    - 一句话概括（TL;DR）：只要次版本号相同，就不应该有破坏性改动。比如 v0.11 必须和 v0.15 兼容（不过 v0.20 可能有破坏性改动）

> **📖 名词解释**
> - **主版本号 / 次版本号**（major version / minor version）：版本号像 `0.11.0` 这样分成三段：第一段是主版本号（这里是 `0`），第二段是次版本号（这里是 `11`），第三段是修订号（这里是 `0`）。
> - **`SemVer`**：语义化版本号（semantic versioning）的缩写，是一套给版本编号的约定。上面链接里的“指南”，就是 Cargo 文档里对它的具体说明。
> - **破坏性改动**（breaking change）：一处改动，让原来能正常用的代码不能直接用了。比如函数改了名字，照老写法调用它的代码就会出错。
> - **兼容**（compatible）：新版本还配得上旧版本的那套用法，旧代码不用改就能继续用。
> - **TL;DR**：“太长不看版”的意思，也就是用一句话说重点。

# crate 的依赖和 SemVer {#crates-dependencies-and-semver}

- crate 可以把自己对另一个 crate 的依赖，限定成一个具体的版本、某个次版本或主版本，也可以完全不管版本。下面几个例子，是声明依赖 ```rand``` 这个 crate 时，```Cargo.toml``` 里的几种写法
- 至少是 ```0.10.0```，但只要是 ```< 0.11.0``` 的版本都行
```toml
[dependencies]
rand = { version = "0.10.0"}
```
- 只要 ```0.10.0```，别的都不行
```toml
[dependencies]
rand = { version = "=0.10.0"}
```
- 无所谓；```cargo``` 会挑最新的版本
```toml
[dependencies]
rand = { version = "*"}
```
- 参考：https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html

这三种写法，区别全在 `version` 后面引号里的内容。拿前面“购物单”的比方来说，就是在购物单上写要求：

- `version = "0.10.0"`：要求写的是一个范围。`0.10.0` 可以，比它新、但还没到 `0.11.0` 的也可以。
- `version = "=0.10.0"`：前面多了一个 `=`，要求就变得非常严格，只能是 `0.10.0` 这一个版本。
- `version = "*"`：`*` 是通配符，表示“随便哪个都行”，由 `cargo` 挑最新的。

----
# 练习：使用 rand 这个 crate {#exercise-using-the-rand-crate}

- 修改 ```helloworld``` 这个例子，让它打印一个随机数
- 用 ```cargo add rand``` 来添加一个依赖
- 把 ```https://docs.rs/rand/latest/rand/``` 当作查 API 的参考资料

> **📖 名词解释**
> - **`rand`**：一个专门用来生成随机数的社区 crate。
> - **`cargo add rand`**：让管家 Cargo 把 `rand` 记到你的购物单上，也就是在 `Cargo.toml` 的 `[dependencies]` 里加上这个依赖。
> - **API**：一个库对外开放、让别人调用的那一套函数和类型，可以想成机器面板上“对外的按钮”。docs.rs 是一个网站，上面能查到各个 crate 的 API 说明。

**起始代码** —— 先运行 `cargo add rand`，再把下面的代码加到 `main.rs` 里：

```rust,ignore
use rand::RngExt;

fn main() {
    let mut rng = rand::rng();
    // TODO：生成并打印一个 1..=100 之间的随机 u32
    // TODO：生成并打印一个随机的 bool
    // TODO：生成并打印一个随机的 f64
}
```

`use rand::RngExt;` 就是从 `rand` 这个 crate 里把 `RngExt` 拿到手边，后面对随机数生成器的调用都要靠它。

<details><summary>参考答案（点击展开）</summary>

```rust
use rand::RngExt;

fn main() {
    let mut rng = rand::rng();
    let n: u32 = rng.random_range(1..=100);
    println!("Random number (1-100): {n}");

    // 生成一个随机的布尔值
    let b: bool = rng.random();
    println!("Random bool: {b}");

    // 生成一个 0.0 到 1.0 之间的随机小数
    let f: f64 = rng.random();
    println!("Random float: {f:.4}");
}
```

</details>

答案里的几个写法：`rand::rng()` 给出一个随机数生成器，存在变量 `rng` 里，后面的 `rng.random_range(...)`、`rng.random()` 都是让它生成随机数。`1..=100` 是“从 1 到 100，两头都算”。`{n:.4}` 是打印时保留 4 位小数。

# Cargo.toml 和 Cargo.lock {#cargotoml-and-cargolock}

先打个比方。

> **💡 生活比喻**
> 前面把 `Cargo.toml` 比作**购物单**，上面写的是要求，比如“版本不低于 `0.10.0`”。管家 Cargo 照着单子去挑，挑中哪一个版本，他要记下来，不然下次再买就未必是同一个了。`Cargo.lock` 就是管家记版本的那个本子，像一张**购物小票**：上面记着这次实际用到手的，到底是哪一个版本。下次照着小票再买一遍，买到的和上次一模一样。
>
> 对应到程序里：购物单是 `Cargo.toml`；购物小票（记版本的本子）是 `Cargo.lock`；照着单子挑版本的是管家 Cargo。

- 前面提到过，`Cargo.lock` 是从 `Cargo.toml` 自动生成的
    - `Cargo.lock` 背后的主要用意，是保证可重现的构建（reproducible builds）。举个例子：```Cargo.toml``` 里如果写的是 ```0.10.0``` 这个版本，那么 cargo 可以随意挑选任何一个 ```< 0.11.0``` 的版本
    - `Cargo.lock` 里记着构建时实际用到的 rand crate 的*确切*版本。
    - 建议把 ```Cargo.lock``` 也放进 git 仓库里，以保证可重现的构建

> **📖 名词解释**
> - **git 仓库**（repo）：用 git 管理的一个项目代码的存放地，记录着每一次改动。
> - **可重现的构建**（reproducible builds）：不同的人、不同的时间照着同一份项目来构建，得到的结果完全一样，不会因为依赖的版本不同而不同。

## Cargo 的测试功能 {#cargo-test-feature}

先打个比方。

> **💡 生活比喻**
> 一出戏的剧本里，有几段是专门写给排练用的，正式演出时不上台。排练（运行测试）时才用它们；正式演出（生成给用户用的程序）时，这几段根本不会被搬上台。剧本上给它们做了记号：“只在排练时用”。
>
> 对应到程序里：剧本是源文件；排练用的那几段是 `mod tests` 里的测试代码；“只在排练时用”的记号是 `#[cfg(test)]`。

- Rust 的单元测试和被测试的代码放在同一个源文件里（这是惯例），而且通常归在一个单独的模块里
    - 测试代码从来不会被编进真正的可执行程序里。这靠的是 ```cfg```（configuration，配置）功能。比如说，配置很适合用来写只在特定平台上才编译的代码（```Linux``` 对比 ```Windows```）
    - 测试可以用 ```cargo test``` 来运行。参考：https://doc.rust-lang.org/reference/conditional-compilation.html

```rust
pub fn add(left: u64, right: u64) -> u64 {
    left + right
}
// 只有在测试时才会被编进来
#[cfg(test)]
mod tests {
    use super::*; // 这样一来，父模块里的所有类型在这里都看得见
    #[test]
    fn it_works() {
        let result = add(2, 2); // 也可以写成 super::add(2, 2);
        assert_eq!(result, 4);
    }
}
```

这段代码把 `add` 函数和它的测试放在了同一个文件里。要点有三个：

- `#[cfg(test)]` 贴在 `mod tests` 前面，意思是“只有做测试构建时，才把下面这个模块编进来”。所以平时编译出来的程序里没有测试代码。
- `use super::*;` 把上一层模块（也就是外面这一层）里的所有东西都拿到手边，测试函数里就能直接写 `add(2, 2)`。
- `#[test]` 贴在函数前面，标记“这是一个测试”；`cargo test` 会运行所有带这个标记的函数。

> **📖 名词解释**
> - **单元测试**（unit test）：对一个小函数或一小块代码做的检查，看它是不是按预期工作。
> - **惯例**（convention）：大家习惯这么做，但语言并不强制。
> - **平台**（platform）：程序运行所在的系统环境，比如 Linux 或 Windows。
> - **`cfg`**（configuration，配置）：编译前先看一眼的“条件开关”。条件成立，才把标着它的代码编译进去。
> - **`#[test]`**：贴在函数前面的标记，表示“这是一个测试”。
> - **`assert_eq!`**：一个宏，检查两个值是不是相等。不相等，测试就失败。

# Cargo 的其他功能 {#other-cargo-features}

- ```cargo``` 还有好几个实用的功能，包括：
    - ```cargo clippy``` 是给 Rust 代码做代码检查（lint）的好办法。一般来说，警告都应该修掉（极少数情况下，确实有充分的理由，才把警告压掉）
    - ```cargo format``` 会运行 ```rustfmt``` 工具来给源代码排版（格式化）。用这个工具能保证提交进仓库的代码格式统一，也从此终结关于代码风格的争论
    - ```cargo doc``` 可以用来根据 ```///``` 风格的注释生成文档。```crates.io``` 上所有 crate 的文档都是用这个方法生成的

> **📖 名词解释**
> - **代码检查**（lint）：用工具自动检查代码里可疑或不好的写法，给人提出警告和建议。`cargo clippy` 就是 Rust 里做这件事的工具。
> - **把警告压掉**（suppress）：让工具不再报告某条警告。
> - **格式化**（format）：自动统一代码的缩进、空格、换行，让大家的代码看起来一个样。`rustfmt` 是 Rust 的格式化工具。
> - **文档注释**（`///`）：写在函数、类型前面的一种注释，专门用来说明“这是干什么用的、怎么用”。`cargo doc` 会把它们收集起来，生成可以用浏览器翻看的文档。

### 构建档位（build profile）：控制优化

先打个比方。

> **💡 生活比喻**
> 前面把 debug 档比作草稿、release 档比作定稿。可是“草稿”也有讲究：字要多潦草、旁批要留多宽，都可以调。构建档位就是这样一张“设置清单”：开发档里写的是“别花时间优化，把调试信息都留给我”；发布档里写的是“能优化多少就优化多少，调试信息不要了”。平时构建，选前一张；要发布时，选后一张。
>
> 对应到程序里：设置清单是 `[profile.dev]` 和 `[profile.release]` 这两段；选前一张还是后一张，由你运行 `cargo build` 还是 `cargo build --release` 决定。

在 C 语言里，你把 `-O0`、`-O2`、`-Os`、`-flto` 这些选项传给 `gcc`/`clang`。在 Rust 里，你在 `Cargo.toml` 里配置构建档位：

```toml
# Cargo.toml — build profile configuration

[profile.dev]
opt-level = 0          # No optimization (fast compile, like -O0)
debug = true           # Full debug symbols (like -g)

[profile.release]
opt-level = 3          # Maximum optimization (like -O3)
lto = "fat"            # Link-Time Optimization (like -flto)
strip = true           # Strip symbols (like the strip command)
codegen-units = 1      # Single codegen unit — slower compile, better optimization
panic = "abort"        # No unwind tables (smaller binary)
```

这段 `Cargo.toml` 的注释是英文（代码块不能改），用中文说一遍：

- `[profile.dev]` 是开发档，平时写程序、查错时用。`opt-level = 0` 表示不做优化，所以编译快，相当于 `-O0`；`debug = true` 表示保留完整的调试符号，相当于 `-g`。
- `[profile.release]` 是发布档，也就是“发布配置”，要交给别人用时用。`opt-level = 3` 表示做最大程度的优化，相当于 `-O3`；`lto = "fat"` 表示开启链接时优化，相当于 `-flto`；`strip = true` 表示把符号刮掉，相当于 `strip` 命令；`codegen-units = 1` 表示只用一个代码生成单元，编译更慢，但优化更好；`panic = "abort"` 表示不带栈回退表，程序更小。

| C/GCC 的选项 | `Cargo.toml` 里的键 | 可用的值 |
|------------|---------------|--------|
| `-O0` / `-O2` / `-O3` | `opt-level` | `0`, `1`, `2`, `3`, `"s"`, `"z"` |
| `-flto` | `lto` | `false`, `"thin"`, `"fat"` |
| `-g` / 不加 `-g` | `debug` | `true`, `false`, `"line-tables-only"` |
| `strip` 命令 | `strip` | `"none"`, `"debuginfo"`, `"symbols"`, `true`/`false` |
| — | `codegen-units` | `1` = 优化最好，编译最慢 |

> **📖 名词解释**（上面这张表里的词）
> - **`gcc` / `clang`**：两种常用的 C/C++ 编译器。`-O0`、`-O2`、`-O3` 是优化级别，数字越大优化越狠，编译也越慢；`-Os` 是为了让程序更小而优化；`-flto` 是链接时优化；`-g` 是在程序里保留调试信息。
> - **优化**（optimization）：编译器在不改变程序行为的前提下，想办法让编出来的程序跑得更快，或者体积更小。`opt-level` 是优化级别；`"s"` 和 `"z"` 都是为程序更小而优化，`"z"` 更激进。
> - **调试符号**（debug symbols）：额外存进程序里的信息，记着“哪段机器指令对应源代码的哪一行”，调试的时候用得上。`"line-tables-only"` 表示只保留行号表。
> - **链接时优化**（Link-Time Optimization，LTO）：把程序各个部分拼在一起（链接）的那一步，再统一做一次优化。`"thin"` 是较快、较轻的一档，`"fat"` 是更花时间、优化更彻底的一档。
> - **符号**（symbol）与 `strip`：符号是给函数等东西贴的名字标记，调试时靠它们对上源代码。`strip` 就是把这些标记刮掉，让程序更小。
> - **代码生成单元**（codegen unit）：编译器把代码切成几块，分头生成机器码。块数越少，能放在一起优化的范围越大，但编译越慢。
> - **`panic = "abort"` 与栈回退**（unwind）：程序出了严重错误（panic）时，默认会沿着函数调用的顺序一层一层往回收拾，这叫回退，需要一张“回退表”。设成 `"abort"` 就是直接终止程序，不回退，也就用不着带这张表，程序更小。

```bash
cargo build              # Uses [profile.dev]
cargo build --release    # Uses [profile.release]
```

这两行命令后面的注释说的是“使用哪一套设置”：`cargo build` 用的是 `[profile.dev]` 这一套；`cargo build --release` 用的是 `[profile.release]` 这一套。

### 构建脚本（`build.rs`）：链接 C 库

先打个比方。

> **💡 生活比喻**
> 正式开工之前，先让“备料员”跑一趟：把要用的材料（C 库）找来、接好线（链接），需要的话还先把一批零件加工出来（生成代码）。在 C 语言里，这份备料活儿写在 Makefile 或 CMake 里；在 Rust 里，写在一个叫 `build.rs` 的文件里。它放在 crate 的根目录，每次编译这个 crate 之前先运行一遍。
>
> 对应到程序里：备料员是 `build.rs` 里的代码；备料员留给后面的字条，就是 `println!` 打印出来的那些 `cargo::……` 开头的行，是写给 Cargo 看的吩咐：“链接哪个库”“去哪里找库”“哪个文件变了就重跑一遍”。

在 C 语言里，你用 Makefile 或 CMake 来链接库、运行代码生成。Rust 则在 crate 的根目录放一个 `build.rs` 文件：

```rust
// build.rs —— 在编译这个 crate 之前运行

fn main() {
    // 链接一个系统的 C 库（相当于 gcc 里的 -lbmc_ipmi）
    println!("cargo::rustc-link-lib=bmc_ipmi");

    // 去哪里找这个库（相当于 -L/usr/lib/bmc）
    println!("cargo::rustc-link-search=/usr/lib/bmc");

    // 如果这个 C 头文件变了，就重新运行
    println!("cargo::rerun-if-changed=wrapper.h");
}
```

> **📖 名词解释**
> - **构建脚本**（build script）：在编译某个 crate 之前先运行的一段小程序，用来自动完成准备工作，比如链接外部的库。文件名固定叫 `build.rs`，放在 crate 的根目录。
> - **链接**（link）：把编译好的各段代码和要用到的库拼在一起，做成一个完整的程序。`-lfoo` 是在说“把名叫 `foo` 的库链接进来”，`-L/path` 是在说“到 `/path` 这个文件夹里去找库”。
> - **代码生成**（code generation）：让程序自动写出一些代码文件，再和你的代码一起编译。

你甚至可以直接在 Rust 的 crate 里编译 C 源代码文件：

```toml
# Cargo.toml
[build-dependencies]
cc = "1"  # C compiler integration
```

这段 `Cargo.toml` 的意思是：在 `[build-dependencies]`（只有构建脚本才会用到的依赖）里加上 `cc` 这个 crate，版本是 `1`。注释说它是“C 编译器集成”，也就是帮你调用 C 编译器的工具。

```rust
// build.rs
fn main() {
    cc::Build::new()
        .file("src/c_helpers/ipmi_raw.c")
        .include("/usr/include/bmc")
        .compile("ipmi_raw");   // 生成 libipmi_raw.a，并且自动链接它
    println!("cargo::rerun-if-changed=src/c_helpers/ipmi_raw.c");
}
```

| C / Make / CMake 的做法 | Rust 的 `build.rs` 做法 |
|-----------------|-----------------|
| `-lfoo` | `println!("cargo::rustc-link-lib=foo")` |
| `-L/path` | `println!("cargo::rustc-link-search=/path")` |
| 编译 C 源代码 | `cc::Build::new().file("foo.c").compile("foo")` |
| 生成代码 | 把文件写到 `$OUT_DIR` 里，然后用 `include!()` |

> **📖 名词解释**（上面这张表里的词）
> - **`.a` 文件**：C 语言里的一种库文件（静态库）。上面代码里的注释说，`.compile("ipmi_raw")` 会生成 `libipmi_raw.a`，并且自动把它链接进来。
> - **`$OUT_DIR`**：Cargo 给构建脚本准备的一个输出文件夹，构建脚本生成的文件就放在那里。
> - **`include!()`**：一个宏，能把某个文件的内容原样当作代码，插到它写的这个位置。

### 交叉编译：造出给另一种机器用的程序

先打个比方。

> **💡 生活比喻**
> 交叉编译像在国内的工厂里生产出口到另一个国家的电器。电器是在你的工厂里造的，可是插头和电压得按对方国家的标准来做。这样运过去一插就能用，对方也不用自己再建一座工厂。
>
> 对应到程序里：你的工厂是你手上的电脑，编译就在这里做；对方国家是**目标**（target），也就是程序将来要运行的那另一种机器；插头和电压的标准，是那台机器的 CPU 认识的指令。在自己的电脑上编译，却让程序在另一种机器上运行，这就叫**交叉编译**（cross-compilation）。

在 C 里，交叉编译需要另外安装一套工具链（`arm-linux-gnueabihf-gcc`），还要配置 Make/CMake。在 Rust 里：

```bash
# Install a cross-compilation target
rustup target add aarch64-unknown-linux-gnu

# Cross-compile
cargo build --target aarch64-unknown-linux-gnu --release
```

代码块里的两行英文注释分别是“安装一个交叉编译用的目标”和“交叉编译”。两条命令的意思是：

- `rustup target add aarch64-unknown-linux-gnu`：让 `rustup` 添加一个目标。`rustup` 是替你安装、管理 Rust 各个部件的工具，这一步它会把给这个目标用的那套标准库下载下来。
- `cargo build --target aarch64-unknown-linux-gnu --release`：交叉编译。`--target` 说明“造出来的程序给谁用”，这里是 `aarch64-unknown-linux-gnu`；`--release` 表示按发布配置来编译（本章前面讲过）。

接着要在 `.cargo/config.toml` 里指定**链接器**（linker）：

```toml
[target.aarch64-unknown-linux-gnu]
linker = "aarch64-linux-gnu-gcc"
```

为什么要指定链接器？编译器把你的代码翻译成机器码，可最后还得有人把这些碎片和标准库拼成一个完整的程序，干这件“拼装”活的程序就叫链接器。Rust 能生成给很多种目标用的机器码，但拼装这一步它要请一个懂目标格式的链接器来帮忙。所以这里告诉它：给 `aarch64-unknown-linux-gnu` 这个目标拼装时，用 `aarch64-linux-gnu-gcc`。`.cargo/config.toml` 是 Cargo 的配置文件。

> **📖 名词解释**
> - **交叉编译**（cross-compilation）：在一台电脑上编译，编出来的程序拿到另一种电脑上运行。
> - **目标**（target）：程序将来要运行的那一种机器和系统。`aarch64-unknown-linux-gnu` 是一个目标的名字，开头的 `aarch64` 是一种 64 位 ARM 芯片的叫法。
> - **工具链**（toolchain）：把源代码变成能运行的程序要用的一整套工具，编译器、链接器都在里面。`arm-linux-gnueabihf-gcc` 是给 ARM 芯片用的 gcc。
> - **`rustup`**：Rust 的“安装管理员”，负责安装和更新 Rust 的各个部件，也包括给别的目标下载标准库。
> - **Make / CMake**：C/C++ 项目常用的“施工管理”工具，负责按顺序调用编译器，把整个工程编出来。`Makefile` 是写给 `make` 看的“施工顺序表”，“Makefile 目标”是表里列出的一件件要做的事。
> - **`apt`**：Linux 上用来安装软件的工具，`apt install …` 就是“用 apt 安装……”。

| C 里交叉编译的做法 | Rust 里对应的做法 |
|-----------------|-----------------|
| `apt install gcc-aarch64-linux-gnu`：用 apt 安装 ARM 64 位用的 gcc | `rustup target add aarch64-unknown-linux-gnu`：用 `rustup` 添加目标，再安装链接器 |
| `CC=aarch64-linux-gnu-gcc make`：让 `make` 改用 ARM 64 位用的 gcc | `.cargo/config.toml` 里写 `[target.X] linker = "..."`：指定链接器 |
| `#ifdef __aarch64__`：编译时判断是不是 ARM 64 位 | `#[cfg(target_arch = "aarch64")]`：Rust 里做同样的判断 |
| 另外写 Makefile 目标 | `cargo build --target ...`：加一个 `--target` 参数 |

### feature 开关：条件编译

先打个比方。

> **💡 生活比喻**
> feature 开关像点套餐时的勾选项。有的选项默认就帮你勾上了；你多勾一项，后厨就多做一道菜，还会顺带用上这道菜的原料；有的选项只是一个要求，比如“不要辣”，不多带任何原料。最要紧的是：没勾的菜，后厨根本不做。
>
> 对应到程序里：勾选项是 feature；默认勾上的是 `default` 里列的 feature；顺带用上的原料是可选依赖；“没勾的菜不做”就是条件编译：没打开的 feature 对应的那部分代码，根本不编译。

C 用 `#ifdef` 和 `-DFOO` 来做条件编译。Rust 用的是在 `Cargo.toml` 里定义的 feature：

```toml
# Cargo.toml
[features]
default = ["json"]         # Enabled by default
json = ["dep:serde_json"]  # Optional dependency
verbose = []               # Flag with no dependency
gpu = ["dep:cuda-sys"]     # Optional GPU support
```

这段 `Cargo.toml` 的第一行注释是文件名，后面四行注释逐行对应：

- `default = ["json"]`：默认打开的 feature 是 `json`（注释：默认启用）。
- `json = ["dep:serde_json"]`：打开 `json` 这个 feature，就连带启用可选依赖 `serde_json`（注释：可选依赖）。
- `verbose = []`：只是一个开关，不连带任何依赖（注释：不带依赖的开关）。
- `gpu = ["dep:cuda-sys"]`：可选的 GPU 支持（GPU 是显卡上的处理器），打开它就连带启用可选依赖 `cuda-sys`（注释：可选的 GPU 支持）。

```rust
// 由 feature 开关控制的代码：
#[cfg(feature = "json")]
pub fn parse_config(data: &str) -> Result<Config, Error> {
    serde_json::from_str(data).map_err(Error::from)
}

#[cfg(feature = "verbose")]
macro_rules! verbose {
    ($($arg:tt)*) => { eprintln!("[VERBOSE] {}", format!($($arg)*)); }
}
#[cfg(not(feature = "verbose"))]
macro_rules! verbose {
    ($($arg:tt)*) => {}; // 编译出来什么都没有
}
```

打开的开关不同，编进程序里的代码就不同：

- `parse_config` 前面写着 `#[cfg(feature = "json")]`：只有打开 `json` 这个 feature，这个函数才会被编译进去。
- 叫作 `verbose!` 的宏定义了两遍，各带一个条件。打开了 `verbose`，用的是第一遍，它会打印一行以 `[VERBOSE]` 开头的话；没打开，用的是第二遍，它里面什么都没有，调用它等于什么都没做。

这些都发生在编译期，也就是“做饭前看菜谱”的阶段：编译器只把打开了的那部分写进程序。

| C 预处理器的做法 | Rust 的 feature 开关 |
|-----------------|-----------------|
| `gcc -DDEBUG`：编译时定义 `DEBUG` 这个宏 | `cargo build --features verbose`：编译时打开 `verbose` 这个 feature |
| `#ifdef DEBUG`：代码里判断 `DEBUG` 有没有被定义 | `#[cfg(feature = "verbose")]`：代码里判断 `verbose` 有没有被打开 |
| `#define MAX 100`：把 `MAX` 定义成 100 | `const MAX: u32 = 100;`：定义一个值为 100 的常量 |
| `#ifdef __linux__`：判断是不是在 Linux 上 | `#[cfg(target_os = "linux")]`：判断目标系统是不是 linux |

> **📖 名词解释**
> - **条件编译**（conditional compilation）：同一份源代码，打开的开关不同，编译进去的内容就不同。没被选中的代码根本不编译。
> - **feature（特性开关）**：在 `Cargo.toml` 的 `[features]` 段里起好名字的开关。编译时用 `--features 名字` 打开它，代码里用 `#[cfg(feature = "名字")]` 判断它。
> - **可选依赖**（optional dependency）：平时不编译，打开对应的 feature 才启用的依赖 crate。`dep:名字` 是“打开这个 feature 时，顺带启用这个名字的依赖”的写法。
> - **预处理器**（preprocessor）：C 编译之前先跑的一道工序，专门处理 `#ifdef`、`#define` 这些以 `#` 开头的行。
> - **`-DFOO`**：给 gcc 的一个参数，意思是“编译时定义 `FOO` 这个宏”。
> - **常量**（`const`）：给一个固定不变的值起名字。
> - **宏**（macro）：会写代码的代码，像印章：编译之前替你盖出一模一样的一段代码。`macro_rules!` 是定义宏的写法。

### 集成测试和单元测试

先打个比方。

> **💡 生活比喻**
> 手表厂里有两类检查。一类是车间里的自检：工人看得见表里每一个小齿轮，连最里面的小零件都测。另一类是顾客验收：顾客不拆开表，只按说明书上对外的按钮按一按，看看表走得准不准。
>
> 对应到程序里：手表是你的 crate；车间自检是**单元测试**，和代码住在一起，私有的东西也碰得到；顾客验收是**集成测试**，放在 `tests/` 文件夹里，只能用你的 crate 对外公开的东西。

单元测试和代码住在一起，靠 `#[cfg(test)]` 标记（本章前面讲过）。**集成测试**住在 `tests/` 目录里，只测试你的 crate 的**公开 API**：

```rust
// tests/smoke_test.rs —— 不需要 #[cfg(test)]
use my_crate::parse_config;

#[test]
fn parse_valid_config() {
    let config = parse_config("test_data/valid.json").unwrap();
    assert_eq!(config.max_retries, 5);
}
```

这个文件把自己当成你 crate 的“外人”来用：先用 `use my_crate::parse_config;` 把公开的函数 `parse_config` 拿进来，再让它解析文件 `test_data/valid.json`，检查解析出来的 `max_retries`（最多重试几次）是不是 5。`tests/` 里的文件只在跑测试时才会编译，所以用不着再写 `#[cfg(test)]`。

| 方面 | 单元测试（`#[cfg(test)]`） | 集成测试（`tests/`） |
|--------|----------------------------|------------------------------|
| 放在哪里 | 和代码在同一个文件里 | 单独的 `tests/` 目录 |
| 能访问什么 | 私有的和公开的东西都行 | **只能用公开 API** |
| 运行命令 | `cargo test` | `cargo test --test smoke_test` |

> **📖 名词解释**
> - **单元测试**（unit test）：检查一个小零件（一个函数、一个模块）的测试，写在代码旁边。
> - **集成测试**（integration test）：把各个零件装在一起之后，从外面检查它们配合得对不对的测试。
> - **API / 公开 API**（public API）：API 是别人使用你的程序时能调用的那一套“对外的按钮”；公开 API 是你的 crate 用 `pub` 公开出去的东西，比如公开的函数和类型。外人只能用这些。
> - **冒烟测试**（smoke test）：最基础的“能不能用”检查。这个名字来自电子行业：电路板第一次通电，先看它会不会冒烟。文件名里的 `smoke_test` 就是这个意思。
> - **`cargo test --test smoke_test`**：只运行 `tests/` 目录里名叫 `smoke_test` 的那一个测试文件。
> - **`unwrap()`**：从 `Result`（装着成功 `Ok` 或失败 `Err` 的盒子）里取出值；万一里面是 `Err`，程序就 panic。
> - **`assert_eq!(a, b)`**：断言 a 和 b 相等。相等就通过，不相等测试就失败。

### 测试的常用写法和策略

写固件的 C 团队，通常用 CUnit、CMocka，或者自己搭的测试框架来写测试，要写很多样板代码。Rust 自带的测试框架能干的事多得多。这一节讲的是你写正式产品代码时会用到的测试写法。

> **📖 名词解释**
> - **固件**（firmware）：烧进硬件设备里、让设备能工作的软件，比如路由器、打印机、服务器主板里的程序。
> - **CUnit、CMocka**：两个给 C 语言用的测试框架（别人写好的测试工具）。
> - **样板代码**（boilerplate）：每次都一样、只好重复抄一遍的固定代码。它本身不做正事，缺了却不行。
> - **测试框架**（test harness）：负责找出测试、逐个运行、报告哪些通过哪些失败的那套工具。
> - **正式产品代码**（production code）：真正交给用户使用的代码，区别于测试代码和练习代码。

#### `#[should_panic]`：测试“理应出错”的情况

先打个比方。

> **💡 生活比喻**
> 这像汽车的碰撞测试：故意让车撞上墙，看安全气囊是不是按设计弹出来。撞车听起来是坏事，可在这项测试里，气囊弹出来才是想要的结果；没弹出来，测试反而算失败。
>
> 对应到程序里：撞墙是故意做一件不该做的事；气囊弹出是程序 panic；检查“弹出来的是不是设计好的那一只”，就是看 panic 的消息里有没有 `expected` 写的那段文字。

```rust
// 测试某些情况会不会引发 panic（就像 C 里 assert 失败那样）
#[test]
#[should_panic(expected = "index out of bounds")]
fn test_bounds_check() {
    let v = vec![1, 2, 3];
    let _ = v[10];  // 这里应该 panic
}

#[test]
#[should_panic(expected = "temperature exceeds safe limit")]
fn test_thermal_shutdown() {
    fn check_temperature(celsius: f64) {
        if celsius > 105.0 {
            panic!("temperature exceeds safe limit: {celsius}°C");
        }
    }
    check_temperature(110.0);
}
```

`#[should_panic]` 的意思是：这个测试必须在函数 panic 时才算通过。括号里的 `expected = "…"` 还要求 panic 的消息包含这段文字，这样才能确认它是“因为预想的原因”倒下的，而不是碰巧因为别的错误。

两个测试各撞一次墙。第一个让向量只有 3 个元素，却去拿下标 10。第二个调用一个检查温度的函数：温度超过 105.0 度它就 panic，而传进去的是 110.0。`let _ =` 是在告诉编译器：“取出来的值我故意不用。”

> **📖 名词解释**
> - **`#[test]`**：标在一个函数前面，表示“这是一个测试”。`cargo test` 会找出所有带这个标记的函数，一个一个运行。
> - **panic**：程序遇到没法继续的错误时当场停下来报告出错。
> - **向量**（`Vec`）: 一排按顺序排好的元素。下标从 0 数起，所以只有 3 个元素的向量里没有下标 10。

#### `#[ignore]`：先跳过很慢或者依赖硬件的测试

`#[ignore]` 像在练习册上给某道题画了个“暂时跳过”的记号：平时批改时不做这道题，等有了它需要的条件（比如一块 GPU）再单独做。

```rust
// 标记那些需要特殊条件才能运行的测试（就像 C 里的 #ifdef HARDWARE_TEST）
#[test]
#[ignore = "requires GPU hardware"]
fn test_gpu_ecc_scrub() {
    // 这个测试只能在带 GPU 的机器上运行
    // 只跑被忽略的测试，用：cargo test -- --ignored
    // 连同被忽略的测试一起跑，用：cargo test -- --include-ignored（会跑全部测试）
}
```

平时运行 `cargo test`，带 `#[ignore]` 的测试会被跳过，只报告一声“有一个测试被忽略了”。想专门跑这些被忽略的测试，用 `cargo test -- --ignored`；想把它们和别的测试一起全跑一遍，用 `cargo test -- --include-ignored`。`#[ignore = "requires GPU hardware"]` 引号里的话是写给程序员看的理由，意思是“需要 GPU 硬件”。两个命令里 `--` 后面的内容是交给测试程序本身的参数，不是给 cargo 的。

#### 返回 `Result` 的测试（代替一连串 `unwrap`）

```rust
// 不用一连串 unwrap()（它们会把真正的失败原因藏起来），改用这种写法：
#[test]
fn test_config_parsing() -> Result<(), Box<dyn std::error::Error>> {
    let json = r#"{"hostname": "node-01", "port": 8080}"#;
    let config: ServerConfig = serde_json::from_str(json)?;  // 用 ? 代替 unwrap()
    assert_eq!(config.hostname, "node-01");
    assert_eq!(config.port, 8080);
    Ok(())  // 能走到这里说明一路没有出错，测试通过
}
```

测试函数自己也可以返回 `Result`。中间哪一步出了错，`?` 就把错误原样交给测试框架，由它把这个错误报告出来；一路顺利走到最后，返回 `Ok(())`，测试通过。

> **📖 名词解释**
> - **`Result<(), Box<dyn std::error::Error>>`**：成功时什么都不带（`()` 是一种“什么值都没有”的类型），失败时带一个错误。`Box<dyn std::error::Error>` 是一个“什么类型的错误都装得下”的盒子，`dyn` 表示具体是哪种错误要到运行时才看。
> - **`?`**：写在一句可能失败的操作后面。结果是 `Ok`，就取出里面的值继续往下走；结果是 `Err`，就把这个错误原样交给上层，这里是交给测试框架。
> - **`r#"…"#`**：一种字符串写法，里面可以随便放双引号，不用转义。这里用它原样写出一段 JSON（一种用文字表示数据的格式）。

#### 用搭建函数准备测试夹具

先打个比方。

> **💡 生活比喻**
> 上实验课时，上课前老师把器材摆好，下课后老师负责收回。要是没人喊“下课收器材”，东西就会一直留在桌上。Rust 的 `Drop` 像“东西一用完就自动归还”的规矩：实验器材（测试夹具）一用完，归还手续自动办，谁都不会忘。
>
> 对应到程序里：课前摆器材是搭建函数 `TestFixture::new()`；下课后收器材是 `Drop` 里写的 `drop` 方法；“喊下课”用不着，因为变量离开作用域的那一刻，Rust 会自动替你喊。

C 用 `setUp()`/`tearDown()` 函数来做这件事。Rust 用的是辅助函数和 `Drop`：

```rust
struct TestFixture {
    temp_dir: std::path::PathBuf,
    config: Config,
}

impl TestFixture {
    fn new() -> Self {
        let temp_dir = std::env::temp_dir().join(format!("test_{}", std::process::id()));
        std::fs::create_dir_all(&temp_dir).unwrap();
        let config = Config {
            log_dir: temp_dir.clone(),
            max_retries: 3,
            ..Default::default()
        };
        Self { temp_dir, config }
    }
}

impl Drop for TestFixture {
    fn drop(&mut self) {
        // 自动清理 —— 就像 C 的 tearDown()，但不可能忘掉
        let _ = std::fs::remove_dir_all(&self.temp_dir);
    }
}

#[test]
fn test_with_fixture() {
    let fixture = TestFixture::new();
    // 这里可以用 fixture.config、fixture.temp_dir……
    assert!(fixture.temp_dir.exists());
    // fixture 在这里自动被销毁（drop）→ 清理工作跟着执行
}
```

`TestFixture::new()` 替你搭好一个测试环境：一个临时文件夹（名字里带着这个程序的进程号），加上一份配置（`max_retries` 设成 3，其余字段用默认值）。测试函数结束时，`fixture` 这个变量用完了，Rust 自动调用它的 `drop`，把临时文件夹删掉。这就是注释说的“不可能忘掉”：清理工作挂在变量身上，而不是挂在程序员的记性上。

> **📖 名词解释**
> - **测试夹具**（test fixture）：为了让测试跑起来，事先要准备好的东西，比如这里的临时文件夹和配置。可以把它想成演戏用的道具。
> - **搭建函数**（builder function）：替你把测试夹具搭好的辅助函数，这里是 `TestFixture::new()`。
> - **`setUp()` / `tearDown()`**：C 测试框架里的两个函数。前者在每个测试开始前运行（准备），后者在测试结束后运行（收拾）。
> - **`Drop`**：Rust 的“用完自动收拾”机制。一个类型实现了 `Drop`，它的值离开作用域时，`drop` 方法就会自动运行。
> - **作用域**（scope）：一个变量“活着”的那段代码范围，通常是从它被创建的那一层大括号开始，到对应的右大括号为止。

#### 用 trait 给硬件接口做替身

先打个比方。

> **💡 生活比喻**
> 拍电影时，危险的镜头平时由替身演员来完成。排练的时候，导演不需要真演员到场，只要有一个“照着剧本会演这个角色”的替身就行；正式开拍时，再换回真演员。
>
> 对应到程序里：角色要求是 trait `IpmiTransport`。trait 是一张能力清单，这张清单上列着一件事：会发命令（`send_command`）。真演员是 `RealIpmi`，真的去和硬件打交道；替身是 `MockIpmi`，只按你事先准备好的答案回答；导演是 `read_sensor_temperature` 函数，它只要求来的人会演这个角色，不管来的是谁。

在 C 里，要给硬件做替身（mock），得靠预处理器的花招，或者把函数指针换来换去。在 Rust 里，有了 trait，这件事做起来很自然：

```rust
// 正式产品里用来走 IPMI 通信的 trait
trait IpmiTransport {
    fn send_command(&self, cmd: u8, data: &[u8]) -> Result<Vec<u8>, String>;
}

// 真实现（正式产品里用它）
struct RealIpmi { /* 连接 BMC 的详细信息 */ }
impl IpmiTransport for RealIpmi {
    fn send_command(&self, cmd: u8, data: &[u8]) -> Result<Vec<u8>, String> {
        // 真的去和 BMC 硬件打交道
        todo!("Real IPMI call")
    }
}

// 替身实现（测试时用它）
struct MockIpmi {
    responses: std::collections::HashMap<u8, Vec<u8>>,
}
impl IpmiTransport for MockIpmi {
    fn send_command(&self, cmd: u8, _data: &[u8]) -> Result<Vec<u8>, String> {
        self.responses.get(&cmd)
            .cloned()
            .ok_or_else(|| format!("No mock response for cmd 0x{cmd:02x}"))
    }
}

// 通用函数：真实现和替身实现都能交给它
fn read_sensor_temperature(transport: &dyn IpmiTransport) -> Result<f64, String> {
    let response = transport.send_command(0x2D, &[])?;
    if response.len() < 2 {
        return Err("Response too short".into());
    }
    Ok(response[0] as f64 + (response[1] as f64 / 256.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_temperature_reading() {
        let mut mock = MockIpmi { responses: std::collections::HashMap::new() };
        mock.responses.insert(0x2D, vec![72, 128]); // 即 72.5°C

        let temp = read_sensor_temperature(&mock).unwrap();
        assert!((temp - 72.5).abs() < 0.01);
    }

    #[test]
    fn test_short_response() {
        let mock = MockIpmi { responses: std::collections::HashMap::new() };
        // 没有配置回应 → 出错
        assert!(read_sensor_temperature(&mock).is_err());
    }
}
```

`MockIpmi` 的肚子里只有一张查找表 `responses`：左边是命令编号，右边是准备好的回答。测试一事先放进一条：“命令 `0x2D` 的回答是 `[72, 128]`”。`read_sensor_temperature` 发出命令 `0x2D`，要求回答至少有 2 个字节，然后把第一个字节加上第二个字节除以 256.0，当作温度。所以 `[72, 128]` 对应 72.5°C。表里找不到这条命令时，`ok_or_else` 把“没有”变成一条写明命令编号的错误信息。测试二查的就是这个：一条回答都没放进去，函数必须返回错误。

`RealIpmi` 里的 `todo!(...)` 是一个占位记号，意思是“这里还没写”，程序一跑到这儿就 panic。正式产品里要把它换成真正和 BMC 通信的代码。

> **📖 名词解释**
> - **替身**（mock）：测试时用来冒充真硬件（或者别的很难拿来测试的东西）的假版本。它只按你事先准备好的答案回答。
> - **函数指针**（function pointer）：记着“哪个函数在哪里”的变量。C 里可以在运行时把一个函数换成另一个。
> - **IPMI**（Intelligent Platform Management Interface，智能平台管理接口）：服务器上专门用来管理硬件的一条通道，比如问它“温度是多少”。
> - **BMC**（Baseboard Management Controller，基板管理控制器）：服务器主板上的一块小芯片，专门负责监控和管理硬件，IPMI 命令就是发给它的。
> - **trait 对象**（`&dyn IpmiTransport`）：意思是“随便哪个实现了 `IpmiTransport` 的类型都行”。所以 `read_sensor_temperature` 既能收真的 `RealIpmi`，也能收替身 `MockIpmi`。
> - **`HashMap`**：一张查找表。给它一个键（这里是命令编号），它把对应的值（这里是回答）找出来。
> - **依赖注入**（dependency injection）：函数要用到的零件不在函数里写死，而是从参数传进来，测试时就能换成替身。

#### 用 `proptest` 做基于性质的测试

先打个比方。

> **💡 生活比喻**
> 老师检查你的密码本靠不靠得住，不翻你准备好的那几个例子，而是随机报出很多个词，让你每个词都“加密再解密”，看是不是每次都变回原来的词。只要有一个词回不去，就把这个词拿给你看。
>
> 对应到程序里：老师随机报的词，是 `proptest` 自动生成的输入；“加密再解密要变回原词”是**性质**（property）；“回不去的那个词”是让测试失败的那组输入。

不去测试某几个具体的值，而是去测那些必须永远成立的**性质**：

```rust
// Cargo.toml 里要加上：[dev-dependencies] proptest = "1"
use proptest::prelude::*;

fn parse_sensor_id(s: &str) -> Option<u32> {
    s.strip_prefix("sensor_")?.parse().ok()
}

fn format_sensor_id(id: u32) -> String {
    format!("sensor_{id}")
}

proptest! {
    #[test]
    fn roundtrip_sensor_id(id in 0u32..10000) {
        // 性质：先格式化再解析，应该得到原来的值
        let formatted = format_sensor_id(id);
        let parsed = parse_sensor_id(&formatted);
        prop_assert_eq!(parsed, Some(id));
    }

    #[test]
    fn parse_rejects_garbage(s in "[^s].*") {
        // 性质：不以 's' 开头的字符串永远不该解析成功
        let result = parse_sensor_id(&s);
        prop_assert!(result.is_none());
    }
}
```

这段代码里有两个小函数：`format_sensor_id` 把编号变成 `sensor_编号` 这样的文字；`parse_sensor_id` 反过来，把这样的文字变回编号。`parse_sensor_id` 里，`strip_prefix` 先把开头的 `sensor_` 剪掉，剪不掉就直接返回 `None`；`parse` 再把剩下的文字转成数字，转不成也返回 `None`。

接着是两条性质：

- `roundtrip_sensor_id`：`id in 0u32..10000` 让 `proptest` 在 0 到 9999 之间随机挑编号。不管挑中哪个，先格式化再解析，都必须得到原来的编号。
- `parse_rejects_garbage`：`s in "[^s].*"` 让 `proptest` 随机生成“第一个字符不是 s”的字符串。不管生成哪个，解析都必须失败，也就是返回 `None`。

`prop_assert_eq!` 和 `prop_assert!` 是 `proptest` 提供的断言，用法和 `assert_eq!`、`assert!` 一样，区别是失败时会把生成的那组输入一起报出来，方便你照着修。

> **📖 名词解释**
> - **基于性质的测试**（property-based testing）：不写死几个输入，而是写一条“对所有输入都应该成立”的规则（性质），让工具自动生成大量随机输入去试。
> - **`proptest`**：Rust 里做这件事的 crate。
> - **`[dev-dependencies]`**：只在编译测试和示例时才用到的依赖，正式产品里不带。`proptest = "1"` 就是“用 1 版的 `proptest`”。
> - **往返**（round trip）：数据转一圈回到起点。这里是“先格式化、再解析”，应该得到原值。
> - **正则表达式**（regular expression）：一种描述“字符串长什么样”的记法。`[^s].*` 的意思是“第一个字符不是 s，后面随便什么”。
> - **`Option` / `None`**：盒子里可能有，也可能没有；`None` 就是“没有”。解析失败时返回的就是它。

#### C 和 Rust 的测试方式对比

| C 里的测试做法 | Rust 里对应的做法 |
|-----------------|-----------------|
| `CUnit`、`CMocka`，或者自己搭的框架 | 自带的 `#[test]` 加上 `cargo test` |
| `setUp()` / `tearDown()` | 搭建函数加 `Drop` trait |
| 用 `#ifdef TEST` 包起来的替身函数 | 基于 trait 的依赖注入 |
| `assert(x == y)` | `assert_eq!(x, y)`，失败时自动打印两边的差别 |
| 单独的测试可执行文件 | 同一个程序，靠 `#[cfg(test)]` 条件编译 |
| `valgrind --leak-check=full ./test` | `cargo test`（默认就是内存安全的）加上 `cargo miri test` |
| 代码覆盖率：`gcov` / `lcov` | `cargo tarpaulin` 或者 `cargo llvm-cov` |
| 测试发现：手工登记 | 自动的：凡是标了 `#[test]` 的函数都会被发现 |

> **📖 名词解释**（上面这张表里的词）
> - **断言**（assert）：写一句“这件事必须成立”的检查，不成立测试就失败。`assert_eq!(x, y)` 失败时会把左右两边的值都打印出来，并标出哪里不同。
> - **可执行文件**（executable）：能直接运行的程序文件。C 里通常把测试单独编成一个这样的文件。
> - **`valgrind`**：给 C/C++ 程序查内存问题的工具。`--leak-check=full` 是“把内存泄漏（申请了内存却不归还）查个彻底”。
> - **`Miri`**：Rust 的“放大镜检查员”，一条指令一条指令地运行你的程序，专门找出不安全代码里违反规则的地方。`cargo miri test` 就是用它来跑测试。
> - **代码覆盖率**（code coverage）：测试一共跑到了代码的百分之多少。
> - **`gcov` / `lcov`**：给 C 用的覆盖率工具。**`cargo tarpaulin`** 和 **`cargo llvm-cov`**：给 Rust 用的覆盖率工具。
> - **测试发现**（test discovery）：工具自己找出哪些函数是测试。C 的测试框架要你一个个登记；Rust 只要函数前面标了 `#[test]`，就会被自动发现。
