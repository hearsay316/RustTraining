# 闲话少说：直接看代码 {#enough-talk-already-show-me-some-code}

> **你将学到什么：** 你的第一个 Rust 程序——`fn main()`、`println!()`，还有 Rust 的宏和 C/C++ 的预处理宏到底有什么根本不同。学完这一章，你就能自己写出简单的 Rust 程序，并且编译和运行它。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **函数**（function）：一小段有名字的代码。喊它的名字，它就从头到尾跑一遍。
> - **关键字**（keyword）：语言里留作专门用途的词，比如 `fn`。你不能拿它当变量名。
> - **可执行程序**（executable，也叫 binary）：能直接运行的程序文件，比如 Windows 上的 `.exe` 文件。
> - **入口**（entry point）：程序开始跑的地方。程序一启动，就从这里进去。
> - **编译和编译器**（compile / compiler）：编译是把人写的代码翻译成电脑能直接运行的指令；编译器是干这件事的程序。
> - **宏**（macro）：会写代码的代码，像一枚印章：编译的时候替你盖出一段真正的代码。
> - **预处理宏**（preprocessor macro）：C/C++ 里用 `#define` 写的那种宏。它在编译之前做一轮“预处理”，把宏按字面替换成别的内容。
> - **卫生的**（hygienic）：说宏“卫生”，意思是宏里面起的名字和外面代码里的名字互不打架，不会因为重名而用错。
> - **类型安全**（type-safe）：类型是数据的种类，比如整数、文字。说宏“类型安全”，意思是它生成的代码照样要过编译器的类型检查，不对就报错。
> - **语法树**（syntax tree）：编译器读懂代码以后画出的一张结构图，形状像一棵树：树根是整个程序，一层层往下分，直到每一条语句、每一个名字。
> - **文本替换**（text substitution）：不管意思，只按字面把一段文字换成另一段文字，就像编辑器里的“查找并替换”。

先打个比方。

> **💡 生活比喻**
> 一个程序像一栋大楼。楼再大，正门只有一个，进楼的人都从正门走。这个正门就是程序的**入口**，在 Rust 里它叫 `main()`。门里装着一个**广播喇叭**，你对着它说一句，它就把这句话喊出去。这个喇叭就是 `println!`。
>
> 再看“宏”。C/C++ 的预处理宏像编辑器里的“查找并替换”：它不懂句子的意思，只认字面，看到就换。Rust 的宏像一枚**懂语法的印章**：盖之前，编译器已经把代码读成一张结构图（语法树），知道哪一句是函数、哪一个是名字；印章盖出来的东西要融进这张图里，还要通过类型检查，也不会和外面的名字“撞车”。
>
> 对应到程序里：正门是 `main()`；喇叭是 `println!`；“查找并替换”是预处理宏的文本替换；“懂语法的印章”是 Rust 的宏，它处理的是语法树。

```rust
fn main() {
    println!("Hello world from Rust");
}
```

- 上面的写法，凡是熟悉 C 风格语言的人都应该觉得眼熟（“C 风格”指语法和 C 差不多的语言，比如 C++）
    - Rust 里所有的函数都以关键字 ```fn``` 开头
    - 可执行程序默认的入口是 ```main()```
    - ```println!``` 看着像函数，其实是一个**宏**。Rust 的宏和 C/C++ 的预处理宏差别非常大：它是“卫生的”（hygienic）、类型安全的，而且它处理的是语法树，不是文本替换
- 想很快地试一小段 Rust 代码，有两个好办法：
    - **在线**：[Rust Playground](https://play.rust-lang.org/)（Rust 的“在线练习场”）——把代码贴进去，点一下运行按钮（Run），就能看到结果，还能把结果分享出去。什么都不用安装
    - **本地 REPL**：安装 [`evcxr_repl`](https://github.com/evcxr/evcxr)，就能得到一个交互式的 Rust REPL（和 Python 的 REPL 差不多，只是换成了 Rust）：
```bash
cargo install --locked evcxr_repl
evcxr   # Start the REPL, type Rust expressions interactively
```

这个代码块里的注释是英文（代码块不能改），在这里用中文说一遍：第一行 `cargo install --locked evcxr_repl` 是安装 `evcxr_repl`。`--locked` 是这条命令的一个选项，意思是严格按照这个包自己记下的依赖版本来装。第二行输入 `evcxr`，启动 REPL。注释说的是：启动 REPL 以后，就可以用交互的方式一行一行地输入 Rust 表达式。

> **📖 名词解释**
> - **REPL**：“输入一行、立刻执行、把结果打印出来，再等你输下一行”的交互方式。这个名字来自 Read-Eval-Print Loop，意思是“读取—求值—打印”的循环。
> - **表达式**（expression）：能算出一个值的写法，比如 `1 + 2`。
> - **`evcxr_repl`**：给 Rust 用的 REPL 工具，就是上面链接里的那个项目。
> - **注释**（comment）：写在代码里、给人看的说明文字，程序不会执行它。这个代码块里，`#` 后面的内容就是注释。

### 在自己的电脑上安装 Rust {#rust-local-installation}

先打个比方。

> **💡 生活比喻**
> Rust 的几个版本，像手机系统的几种更新渠道：有谁都能放心用的**正式版**，有先拿出来给大家试用的**测试版**，还有天天变、专门尝鲜的**开发版**。平时用手机，跟着正式版走最稳当。
>
> 对应到程序里：正式版是 `stable` 渠道，测试版是 `beta` 渠道，开发版是 `nightly` 渠道（实验版）。这本书只用 `stable`。

- Rust 可以用下面的办法装到自己的电脑上
    - Windows：下载并运行这个安装程序 https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe
    - Linux / WSL：在终端里执行 ```curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh```
- Rust 的**生态系统**（ecosystem）由下面这几样组成
    - ```rustc``` 是单独的编译器，不过很少有人直接用它
    - 大家更爱用的工具是 ```cargo```。它是一把“瑞士军刀”：管理依赖、构建、测试、格式化、代码检查（linting）等等，都归它管
    - Rust 的**工具链**（toolchain）分 ```stable```、```beta``` 和 ```nightly```（实验版）三个**发布渠道**（channel），不过我们只用 ```stable```。```stable``` 每六周发布一次新版本，用 ```rustup update``` 命令就能把你电脑上的 ```stable``` 升级到新版
- 我们还会给 VSCode 装上 ```rust-analyzer``` 插件

> **📖 名词解释**
> - **生态系统**（ecosystem）：围着 Rust 转的一整套工具和资源，编译器、`cargo`、包仓库、各种插件都在里面。
> - **瑞士军刀**：刀柄里藏着很多种小工具的折叠刀。说一样东西是“瑞士军刀”，意思是它一样顶好几样。
> - **依赖**（dependency）：你的项目要用到的、别人写好的包。“管理依赖”就是记住用了谁、是哪个版本，并把它们下载下来。
> - **构建**（build）：把源代码变成能运行的程序的整个过程，包括调用编译器、把各个部分拼起来。
> - **格式化**（formatting）：把代码的缩进、空格、换行整理成统一的样子。
> - **代码检查**（linting）：用工具给代码挑毛病：哪里写法不好、哪里可能出问题，都指出来。
> - **工具链**（toolchain）：一套配套使用的工具，像链条一样一环扣一环。Rust 的工具链里有编译器、`cargo` 等。
> - **发布渠道**（channel）：同一个 Rust，分成几“路”版本提供下载，比如 `stable`、`beta`、`nightly`。
> - **`rustup`**：Rust 的安装工具。装 Rust、换渠道、升级，都靠它。
> - **VSCode**：一款写代码用的软件（编辑器）。
> - **插件**（plug-in）：给软件加上新功能的小程序。`rust-analyzer` 这个插件能让 VSCode 看懂 Rust，帮你补全代码、提示错误。
> - **WSL**（Windows Subsystem for Linux）：Windows 里专门用来运行 Linux 的功能。

# Rust 的包（crate） {#rust-packages-crates}

先打个比方。

> **💡 生活比喻**
> 做菜时，有些酱料不用自己熬，直接买现成的。在 Rust 里，一份现成的“包”就叫 **crate**：它可以是一整个程序，也可以是别人写好、给你拿去用的一包代码。你的程序要用别的包，就说它“依赖”那个包。
>
> 买酱料不用自己跑超市。你把要买的东西写在一张**购物单**上，交给一位**管家**，他照着单子去超市买。酱料厂家自己要用瓶子和盖子，也由他一并买回来，不用你操心。
>
> 对应到程序里：购物单是 `Cargo.toml`；管家是 `cargo`；超市是 `crates.io`；酱料厂家自己要用的瓶子和盖子，是依赖的依赖。

- Rust 的可执行程序（binary）是用“包”做出来的，下面我们就把这种包叫作 crate
    - 一个 crate 可以是独立的（不依赖别人），也可以依赖别的 crate。被依赖的那些 crate 可以是本地的，也可以是远程的。第三方 crate 通常是从一个叫 ```crates.io``` 的集中仓库下载的。
    - ```cargo``` 这个工具会自动处理 crate 和它们的依赖的下载。从道理上讲，这就相当于 C 语言里链接 C 库
    - crate 的依赖关系写在一个叫 ```Cargo.toml``` 的文件里。这个文件还规定了 crate 的**目标类型**（target type）：独立可执行程序、静态库、动态库（不常见）
    - 参考资料：https://doc.rust-lang.org/cargo/reference/cargo-targets.html

> **📖 名词解释**
> - **第三方**（third-party）：你和 Rust 官方之外的别人。
> - **本地 / 远程**（local / remote）：本地，指放在你自己的电脑上；远程，指放在网上。
> - **仓库**（repository）：存放东西的地方。这里的仓库放在网上，大家把 crate 存进去、再从里面取出来。
> - **链接**（linking）：把你的代码和它用到的库拼在一起，变成一个完整的程序。
> - **库**（library）：别人写好的、可以拿去用的一包代码。**静态库**（static library）在构建时就被直接拼进你的程序；**动态库**（dynamic library）是一个单独的文件，程序运行的时候才去加载它。

## Cargo 和传统的 C 构建系统

先打个比方。

> **💡 生活比喻**
> 用传统的办法构建一个 C 项目，像自己跑一趟建材市场：要用哪些材料，自己记；每样材料自己去领；每样材料放在哪个货架，自己告诉装配师傅；装配的时候谁先谁后，自己写清楚。材料的版本对不上、换一个地方就买不到同样的货，也只能自己想办法。
>
> 用 Cargo，像请了一位**管家**。你只要把要什么写在购物单上，剩下的——去仓库取货、核对版本、把这次用的到底是哪一版记在本子上——都归他管。
>
> 对应到程序里：购物单是 `Cargo.toml`；管家是 Cargo 构建系统；记版本的本子是 `Cargo.lock`。

> **📖 名词解释**（下面那张图里的词，都在这里）
> - **构建系统**（build system）：负责把一整个项目的代码变成能运行的程序的那套工具。
> - **Makefile / CMake**：C/C++ 项目常用的构建工具。Makefile 是一份手写的“施工说明单”；CMake 是用来生成这类说明单的工具。
> - **源文件**（source file）：你写的、还没编译的代码文件。C 的是 `.c` 和 `.h`，Rust 的是 `.rs`。
> - **链接器**（linker）：把编译好的一块块代码拼成一个可执行文件的工具。
> - **头文件**（`.h` 文件）：C/C++ 里告诉大家“有哪些函数、哪些类型可以用”的文件。
> - **`apt install`**：Debian、Ubuntu 这类 Linux 上安装软件的命令。
> - **包仓库**（package registry）：大家把包登记、存放在一起的地方，像一所图书馆。`crates.io` 就是 Rust 的包仓库。
> - **解析依赖**（dependency resolution）：算清楚到底需要哪些包、每个包用哪个版本，才能让它们互不冲突。
> - **版本锁定**（version pinning）：把“这次用的到底是哪个版本”钉死，不让它悄悄变。
> - **语义化版本号**（semantic versioning）：一种版本号的约定。版本号像 `1.2.3` 这样分成三段，看数字怎么变，就知道这次改动大不大。
> - **间接依赖**（transitive dependencies）：依赖的依赖。你的项目用了 A，A 又用了 B，B 就是你的间接依赖。
> - **可重现的构建**（reproducible builds）：同样的源码、同样的依赖版本，每次构建出来的结果都一样。
> - **跨平台**（cross-platform）：在 Windows、Linux、macOS 这些不同的系统上都能用同一套办法。

### 依赖管理对比

图里每个方框是一样东西，箭头表示“流向谁”。整张图分两块。

```mermaid
graph TD
    subgraph "传统 C 项目的构建流程"
        CC["C 源文件<br/>(.c, .h)"]
        CM["手写的 Makefile<br/>或者 CMake"]
        CL["链接器"]
        CB["最终的可执行文件"]
        
        CC --> CM
        CM --> CL
        CL --> CB
        
        CDep["手动管理<br/>依赖"]
        CLib1["libcurl-dev<br/>（用 apt install 安装）"]
        CLib2["libjson-dev<br/>（用 apt install 安装）"]
        CInc["手动指定头文件路径<br/>-I/usr/include/curl"]
        CLink["手动写链接参数<br/>-lcurl -ljson"]
        
        CDep --> CLib1
        CDep --> CLib2
        CLib1 --> CInc
        CLib2 --> CInc
        CInc --> CM
        CLink --> CL
        
        C_ISSUES["[问题] 版本冲突<br/>[问题] 各平台有差异<br/>[问题] 缺少依赖<br/>[问题] 链接的顺序有讲究<br/>[问题] 没有自动更新"]
    end
    
    subgraph "Rust 用 Cargo 的构建流程"
        RS["Rust 源文件<br/>(.rs)"]
        CT["Cargo.toml<br/>[dependencies]<br/>reqwest = '0.11'<br/>serde_json = '1.0'"]
        CRG["Cargo 构建系统"]
        RB["最终的可执行文件"]
        
        RS --> CRG
        CT --> CRG
        CRG --> RB
        
        CRATES["crates.io<br/>（包仓库）"]
        DEPS["自动<br/>解析依赖"]
        LOCK["Cargo.lock<br/>（锁定版本）"]
        
        CRATES --> DEPS
        DEPS --> CRG
        CRG --> LOCK
        
        R_BENEFITS["[优点] 语义化版本号<br/>[优点] 自动下载<br/>[优点] 跨平台<br/>[优点] 间接依赖也一并处理<br/>[优点] 可重现的构建"]
    end
    
    style C_ISSUES fill:#ff6b6b,color:#000
    style R_BENEFITS fill:#91e5a3,color:#000
    style CM fill:#ffa07a,color:#000
    style CDep fill:#ffa07a,color:#000
    style CT fill:#91e5a3,color:#000
    style CRG fill:#91e5a3,color:#000
    style DEPS fill:#91e5a3,color:#000
    style CRATES fill:#91e5a3,color:#000
```

把图翻译成大白话：

- **第一块，传统 C 项目的构建流程**：C 源文件（`.c`、`.h`）交给手写的 Makefile 或 CMake，再由链接器拼成最终的可执行文件。旁边几件事都得自己动手：自己管理依赖；`libcurl-dev`、`libjson-dev` 这样的库要自己用 `apt install` 装；要自己告诉编译器头文件在哪（`-I/usr/include/curl`）；要自己写清楚链接哪些库（`-lcurl -ljson`）。最后列了五个问题：版本冲突、各平台有差异、缺少依赖、链接的顺序有讲究、没有自动更新。
- **第二块，Rust 用 Cargo 的构建流程**：Rust 源文件（`.rs`）和 `Cargo.toml` 一起交给 Cargo 构建系统，拼出最终的可执行文件。图里的 `Cargo.toml` 在 `[dependencies]` 下面写着两个依赖：`reqwest` 和 `serde_json`，后面的数字是要求的版本号。包从 `crates.io`（包仓库）来，依赖由 Cargo 自动解析，结果记在 `Cargo.lock` 里（锁定版本）。最后列了五个优点：语义化版本号、自动下载、跨平台、间接依赖也一并处理、可重现的构建。

### Cargo 项目的目录结构

这个框画的是一个 Cargo 项目里有哪些文件和文件夹。像树杈一样的竖线表示“里面有什么”，`#` 后面的英文注释说的是用途。代码块不能改，按行用中文说一遍：

```text
my_project/
|-- Cargo.toml          # Project configuration (like package.json)
|-- Cargo.lock          # Exact dependency versions (auto-generated)
|-- src/
|   |-- main.rs         # Main entry point for binary
|   |-- lib.rs          # Library root (if creating a library)
|   `-- bin/            # Additional binary targets
|-- tests/              # Integration tests
|-- examples/           # Example code
|-- benches/            # Benchmarks
`-- target/             # Build artifacts (like C's build/ or obj/)
    |-- debug/          # Debug builds (fast compile, slow runtime)
    `-- release/        # Release builds (slow compile, fast runtime)
```

- `my_project/`：项目的文件夹。
- `Cargo.toml`：项目的配置文件。注释说它像 `package.json`，那是 JavaScript 项目里常用的配置文件。
- `Cargo.lock`：依赖的确切版本，是自动生成的。
- `src/main.rs`：可执行程序的主入口。
- `src/lib.rs`：库的根文件（如果你做的是库，就会有它）。
- `src/bin/`：放额外的可执行程序。
- `tests/`：集成测试。
- `examples/`：示例代码。
- `benches/`：基准测试。
- `target/`：构建产物。注释说它相当于 C 项目里的 `build/` 或 `obj/` 文件夹。
    - `target/debug/`：debug 构建的结果（编译快，运行慢）。
    - `target/release/`：release 构建的结果（编译慢，运行快）。

> **📖 名词解释**
> - **配置文件**：写明“这个项目叫什么、要哪些依赖”的文件。
> - **根文件**（root）：库的总入口，库对外提供的东西都从这里拿。
> - **集成测试**（integration tests）：把程序当成一个整体，从外面调用它来做的测试。
> - **基准测试**（benchmarks）：专门量“跑得快不快”的测试。
> - **构建产物**（build artifacts）：编译过程中生成出来的文件。
> - **debug 构建 / release 构建**：debug 是平时开发、查错用的版本；release 是准备发给别人用的版本。

### 常用的 Cargo 命令

先打个比方。

> **💡 生活比喻**
> 同一篇作文有两份：一份**草稿**，一份**定稿**。草稿写得飞快，页边全是旁批和涂改记号，读起来慢；定稿认真誊清、仔细排版，誊写费时间，读起来却顺。平时改文章用草稿，要交给别人看的时候才做定稿。
>
> 对应到程序里：草稿是 debug 档位的构建，编译快、运行慢，还带着调试符号；定稿是 release 档位的构建，编译慢、运行快，做过优化。

```mermaid
graph LR
    subgraph "项目的生命周期"
        NEW["cargo new my_project<br/>[文件夹] 新建项目"]
        CHECK["cargo check<br/>[放大镜] 快速检查语法"]
        BUILD["cargo build<br/>[建造] 编译项目"]
        RUN["cargo run<br/>[播放] 构建并运行"]
        TEST["cargo test<br/>[测试] 运行全部测试"]
        
        NEW --> CHECK
        CHECK --> BUILD
        BUILD --> RUN
        BUILD --> TEST
    end
    
    subgraph "进阶命令"
        UPDATE["cargo update<br/>[图表] 更新依赖"]
        FORMAT["cargo fmt<br/>[闪光] 格式化代码"]
        LINT["cargo clippy<br/>[扳手] 代码检查并给出建议"]
        DOC["cargo doc<br/>[书本] 生成文档"]
        PUBLISH["cargo publish<br/>[包裹] 发布到 crates.io"]
    end
    
    subgraph "构建档位（profile）"
        DEBUG["cargo build<br/>（debug 档位）<br/>编译快<br/>运行慢<br/>带调试符号"]
        RELEASE["cargo build --release<br/>（release 档位）<br/>编译慢<br/>运行快<br/>做过优化"]
    end
    
    style NEW fill:#a3d5ff,color:#000
    style CHECK fill:#91e5a3,color:#000
    style BUILD fill:#ffa07a,color:#000
    style RUN fill:#ffcc5c,color:#000
    style TEST fill:#c084fc,color:#000
    style DEBUG fill:#94a3b8,color:#000
    style RELEASE fill:#ef4444,color:#000
```

图分三块，每条命令后面的中文就是它的作用：

- **项目的生命周期**：`cargo new my_project` 新建项目；`cargo check` 快速检查语法；`cargo build` 编译项目；`cargo run` 构建并运行；`cargo test` 运行全部测试。箭头画出了它们的先后：新建以后先检查，再编译，然后运行或者测试。
- **进阶命令**：`cargo update` 更新依赖；`cargo fmt` 格式化代码；`cargo clippy` 做代码检查并给出建议；`cargo doc` 生成文档；`cargo publish` 把包发布到 `crates.io`。
- **构建档位**：`cargo build` 用的是 debug 档位，编译快、运行慢、带调试符号；`cargo build --release` 用的是 release 档位，编译慢、运行快、做过优化。

> **📖 名词解释**
> - **生命周期**（lifecycle）：一样东西从出现到往后各个阶段的过程。项目的“生命周期”，就是新建、检查、编译、运行、测试这一串步骤。
> - **构建档位**（profile）：Cargo 里一组搭配好的编译设置。最常用的是 `debug` 档（平时开发用，方便查错）和 `release` 档（发布用，程序跑得快）。
> - **调试**（debug）：排查程序里的错误。
> - **调试符号**（debug symbols）：把编译后的程序和你的源代码对应起来的信息，像草稿页边的旁批。有了它，调试时才能告诉你“错在第几行”。
> - **优化**（optimize）：编译器为了让程序跑得更快而做的加工。它要花时间，所以 release 档编译得慢。

# 例子：cargo 和 crate {#example-cargo-and-crates}

- 这个例子里，我们做一个独立的可执行 crate，它不依赖任何别的东西
- 用下面的命令新建一个叫 ```helloworld``` 的 crate：
```bash
cargo new helloworld
cd helloworld
cat Cargo.toml
```

这三行命令的意思：`cargo new helloworld` 新建一个叫 `helloworld` 的 crate（会生成一个同名的文件夹）；`cd helloworld` 进入这个文件夹；`cat Cargo.toml` 把 `Cargo.toml` 的内容显示在屏幕上。

- 默认情况下，```cargo run``` 会编译并运行这个 crate 的 ```debug``` 版本（没做优化的版本）。要运行 ```release``` 版本，用 ```cargo run --release```
- 注意，真正的可执行文件放在 ```target``` 文件夹里，再往下是 ```debug``` 或 ```release``` 文件夹
- 你可能还注意到，和源代码同一个文件夹里有一个叫 ```Cargo.lock``` 的文件。它是自动生成的，不要用手去改
    - ```Cargo.lock``` 具体有什么用，我们以后再讲
