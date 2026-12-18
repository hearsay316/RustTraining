# 发布配置（profile）与二进制体积 🟡

> **你将学到什么：**
> - 发布配置（profile）里有哪些零件：LTO、`codegen-units`、panic 策略、strip、`opt-level`
> - Thin LTO、Fat LTO 和跨语言 LTO 各有什么得失
> - 用 `cargo-bloat` 分析二进制体积
> - 用 `cargo-udeps`、`cargo-machete` 和 `cargo-shear` 给依赖瘦身
>
> **另请参阅：** [编译期工具](ch08-compile-time-and-developer-tools.md) — 优化的另一半 · [基准测试](ch03-benchmarking-measuring-what-matters.md) — 动手优化之前，先量一量程序的运行时间 · [依赖管理](ch06-dependency-management-and-supply-chain-s.md) — 砍掉多余的依赖，体积和编译时间都会变小

默认的 `cargo build --release` 已经不错了。可是要正式部署——尤其是把“单文件”的二进制工具装到成千上万台服务器上——“不错”和“优化过”之间还差着一大截。这一章讲两样东西：发布配置里那些可以拧的“旋钮”，还有用来测量二进制体积的工具。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **二进制（binary）**：编译出来的、电脑能直接运行的程序文件。它有多大，就叫**二进制体积**。“单文件工具”是说整个工具就这一个程序文件，不用另外带一堆文件。
> - **部署（deployment）**：把做好的程序装到机器上，让大家真正用起来。
> - **服务器**：一直开着、专门替别人干活的电脑，比如网站背后跑程序的那一台。
> - **发布配置（profile）**：Cargo 里的一套编译设置，规定这次编译多卖力地优化、要不要带调试信息。平时 `cargo build` 用的是给开发用的那一套（dev）；加上 `--release`，就换成给正式发布用的那一套（release）。
> - **`rustc`**：Rust 的编译器，真正把你写的代码变成机器指令。Cargo（Rust 的管家工具）负责张罗，具体编译的活儿交给它。

### 发布配置里有哪些零件

先打个比方。

> **💡 生活比喻**
> 玩游戏时，画质有“低、中、高、极高”几档预设。选“高”，阴影、抗锯齿、视距这些选项就一起定好了；不满意，还能进高级设置单独改某一项。发布配置（profile）就是编译的“画质预设”：你选 release 这一档，Cargo 就按一组默认参数来编译；嫌不够好，就在 `Cargo.toml` 里改掉其中几项。

Cargo 的 profile 决定 `rustc` 怎样编译你的代码。默认值都很保守：为的是在哪儿都能用，而不是追求最快的速度：

```toml
# Cargo.toml — Cargo's built-in defaults (what you get if you specify nothing)

[profile.release]
opt-level = 3        # Optimization level (0=none, 1=basic, 2=good, 3=aggressive)
lto = false          # Link-time optimization OFF
codegen-units = 16   # Parallel compilation units (faster compile, less optimization)
panic = "unwind"     # Stack unwinding on panic (larger binary, catch_unwind works)
strip = "none"       # Keep all symbols and debug info
overflow-checks = false  # No integer overflow checks in release
debug = false        # No debug info in release
```

> **📖 名词解释**（上面这段配置里的几项）
> - **`opt-level`（优化级别）**：编译器花多大力气把代码改得更快、更小。`0` 是不优化，`1` 是基本优化，`2` 是优化得不错，`3` 是下狠手优化。
> - **LTO（Link-Time Optimization，链接时优化）**：把各个 crate 拼成一个程序的那一步叫“链接”。开了 LTO，编译器可以在链接这一步越过 crate 的边界，把它们当成一个整体来优化。下面会细讲。
> - **`codegen-units`（代码生成单元数）**：把代码切成几块，分给几个人同时生成机器指令。切得越碎，编译越快，可每块只看得见自己那一摊，优化得就越差。
> - **panic（出错时喊停）**：程序碰到没法继续的错误，就打印一条出错信息，然后停下。`"unwind"`（栈展开）是一层一层往回退，顺手把每一层的现场收拾好再停，别人还能拦住这次出错（`catch_unwind` 干的就是这个）；`"abort"` 是直接停，什么都不收拾。栈展开会让二进制更大。
> - **`strip`（去掉符号）**：**符号**是程序文件里的小标签，写着“这一段机器指令是哪个函数”。`"none"` 是全部留着；把标签撕掉，程序照样能跑，文件却小得多。
> - **`overflow-checks`（溢出检查）**：整数算到头会“翻回去”，这叫溢出。开着检查，一出事就报错；release 构建默认是关着的。
> - **`debug`（调试信息）**：额外附在程序文件里的“对照表”，记着哪段机器指令对应源代码的哪一行，出了问题好查。release 构建默认不带。

**正式上线用的优化配置**（这个项目已经在用的）：

```toml
[profile.release]
lto = true           # Full cross-crate optimization
codegen-units = 1    # Single codegen unit — maximum optimization opportunity
panic = "abort"      # No unwinding overhead — smaller, faster
strip = true         # Remove all symbols — smaller binary
```

**每一项设置的影响：**

| 设置项 | 默认 → 优化后 | 二进制体积 | 运行速度 | 编译时间 |
|---------|---------------------|-------------|---------------|--------------|
| `lto = false → true` | — | 小 10% 到 20% | 快 5% 到 20% | 变成 2-5 倍 |
| `codegen-units = 16 → 1` | — | 小 5% 到 10% | 快 5% 到 10% | 变成 1.5-2 倍 |
| `panic = "unwind" → "abort"` | — | 小 5% 到 10% | 几乎可以忽略 | 几乎可以忽略 |
| `strip = "none" → true` | — | 小 50% 到 70% | 没有影响 | 没有影响 |
| `opt-level = 3 → "s"` | — | 小 10% 到 30% | 慢 5% 到 10% | 差不多 |
| `opt-level = 3 → "z"` | — | 小 15% 到 40% | 慢 10% 到 20% | 差不多 |

最后两行里的 `"s"` 和 `"z"` 是两种“体积优先”的优化级别，`"z"` 压得比 `"s"` 更狠。

**另外几项可以微调的设置：**

```toml
[profile.release]
# All of the above, plus:
overflow-checks = true    # Keep overflow checks even in release (safety > speed)
debug = "line-tables-only" # Minimal debug info for backtraces without full DWARF
rpath = false             # Don't embed runtime library paths
incremental = false       # Disable incremental compilation (cleaner builds)

# For size-optimized builds (embedded, WASM):
# opt-level = "z"         # Optimize for size aggressively
# strip = "symbols"       # Strip symbols but keep debug sections
```

这几项的意思：`overflow-checks = true` 是正式发布也保留溢出检查（安全比速度要紧）。`debug = "line-tables-only"` 是只带很少的调试信息，够打印出错时的**回溯（backtrace）**——也就是“出错前依次走过哪些函数”的清单——又不用带上完整的调试信息（DWARF 是调试信息的一种存储格式）。`rpath = false` 是不把运行库的路径写死进程序里。`incremental = false` 是关掉增量编译（只重编改动部分的做法），换来更干净的构建。最后两行被 `#` 注释掉的，是给“体积优先”的构建准备的，比如嵌入式系统（藏在电器、玩具、手表里的小电脑）和 WASM（让 Rust 程序能在浏览器里运行的技术）：`opt-level = "z"` 拼命压体积，`strip = "symbols"` 去掉符号、但保留调试段。

**按 crate 分别覆盖设置**——只优化热点 crate，别的不动：

```toml
# Dev builds: optimize dependencies but not your code (fast recompile)
[profile.dev.package."*"]
opt-level = 2          # Optimize all dependencies in dev mode

# Release builds: override specific crate optimization
[profile.release.package.serde_json]
opt-level = 3          # Maximum optimization for JSON parsing
codegen-units = 1

# Test profile: match release behavior for accurate integration tests
[profile.test]
opt-level = 1          # Some optimization to avoid timeout in slow tests
```

> **📖 名词解释**
> - **热点（hot）**：程序运行时最常跑到的那部分代码。
> - **JSON**：一种很常见的、用文字存数据的格式。`serde_json` 是 Rust 里读写它的 crate。
> - **集成测试（integration test）**：把各个部分拼在一起、整体测一遍的测试。

读法：第一段管开发构建（dev）。`"*"` 代表“所有的依赖”。依赖全部用 2 级优化，你自己的代码不优化，这样改一行代码后重新编译很快。第二段管 release 构建，单独给 `serde_json` 开最高的优化（JSON 解析越快越好），`codegen-units` 也设成 1。第三段是测试构建（test）：开一点优化，让集成测试跑起来更接近 release 的样子，结果才准；也免得跑得慢的测试超时。

### 深入 LTO：Thin、Fat 和跨语言 LTO

先打个比方。

> **💡 生活比喻**
> 几个小组各做各的菜，各摆各的盘，谁也不知道别的组放了什么。上菜之前，让大厨把所有盘子摆到一起看一眼，就能发现“这碟配菜根本没人吃”（撤掉），或者“B 组的酱汁直接淋进 A 组的菜里，还能少洗一个碟子”（合在一起）。LTO 就是“上菜前摆到一起看一眼”这一步。
>
> 对应到程序里：各小组是各个 crate；上菜前拼成一个程序，是链接（link）这一步；大厨是 LLVM；把酱汁直接淋进别的菜，是内联；撤掉没人吃的配菜，是删掉死代码。

LTO 让 LLVM 越过 crate 的边界做优化。比如把 `serde_json` 里的函数内联进你的解析代码，或者把 `regex` 里的死代码删掉。不开 LTO 的话，每个 crate 都是一座单独的优化孤岛。

> **📖 名词解释**
> - **链接（link）**：把编译好的一块块代码拼成一个完整程序的那一步。干这活的程序叫**链接器（linker）**，可以想成打包员。
> - **LLVM**：编译器的“后半段”。Rust 编译器检查、翻译完代码以后，交给它去做优化、生成电脑真正执行的指令。
> - **内联（inlining）**：把要调用的那段代码直接展开、写进调用它的地方，省掉“跳过去、再跳回来”的一趟。
> - **死代码（dead code）**：程序里根本不会被执行到的代码。

```toml
[profile.release]
# Option 1: Fat LTO (default when lto = true)
lto = true
# All code merged into one LLVM module → maximum optimization
# Slowest compile, smallest/fastest binary

# Option 2: Thin LTO
lto = "thin"
# Each crate stays separate but LLVM does cross-module optimization
# Faster compile than fat LTO, nearly as good optimization
# Best trade-off for most projects

# Option 3: No LTO
lto = false
# Only intra-crate optimization
# Fastest compile, larger binary

# Option 4: Off (explicit)
lto = "off"
# Same as false
```

四个选项的意思：`lto = true` 是 **Fat LTO**（写 `true` 时默认就是它）——所有代码合并成一个 LLVM 模块，优化得最彻底；编译最慢，但做出来的二进制最小、最快。`lto = "thin"` 是 **Thin LTO**——每个 crate 还是分开的，但 LLVM 照样跨模块优化；编译比 Fat LTO 快，优化效果差不了多少，对大多数项目是最划算的折中。`lto = false` 是不开——只在每个 crate 内部优化，编译最快，二进制更大。`lto = "off"` 是显式写明“关掉”，和 `false` 一样。

打个比方：Fat LTO 是把所有人的作业都收到一张大桌子上，一个人从头改到尾；Thin LTO 是各人改各人的那一份，但随时可以翻别人的对照，所以能几个人同时改。

**Fat LTO 和 Thin LTO 的对比：**

| 方面 | Fat LTO（`true`） | Thin LTO（`"thin"`） |
|--------|-------------------|----------------------|
| 优化效果 | 最好 | 约有 Fat LTO 的 95% |
| 编译时间 | 慢（所有代码放进一个模块） | 中等（多个模块并行） |
| 内存占用 | 高（所有 LLVM IR 都放在内存里） | 较低（流式处理） |
| 并行度 | 没有（只有一个模块） | 好（按模块并行） |
| 推荐用在 | 最终的发布构建 | CI 构建、日常开发 |

> **📖 名词解释**
> - **模块（module）**：LLVM 一次处理的一整块代码。Fat LTO 把所有代码塞进一个模块，所以只能从头做到尾、没法并行；Thin LTO 把代码留在很多个模块里，每个模块可以同时处理。
> - **LLVM IR（中间表示）**：代码交给 LLVM 时的“半成品”写法，LLVM 在它上面做优化。
> - **流式处理（streaming）**：边读边处理，不必把所有东西一次全装进内存，所以占的内存少。
> - **CI（持续集成）**：每次提交代码，就让机器自动编译、跑测试。

**跨语言 LTO**——越过 Rust 和 C 之间的边界做优化：

```toml
[profile.release]
lto = true

# Cargo.toml — for crates using the cc crate
[build-dependencies]
cc = "1.0"
```

```rust
// build.rs —— 开启跨语言 LTO（靠链接器插件，linker-plugin LTO）
fn main() {
    // cc 这个 crate 会照着环境变量 CFLAGS 里写的选项来编译 C 代码。
    // 要用跨语言 LTO，编译 C 代码时加上：
    //   -flto=thin -O2
    cc::Build::new()
        .file("csrc/fast_parser.c")
        .flag("-flto=thin")
        .opt_level(2)
        .compile("fast_parser");
}
```

```bash
# Enable linker-plugin LTO (requires compatible LLD or gold linker)
RUSTFLAGS="-Clinker-plugin-lto -Clinker=clang -Clink-arg=-fuse-ld=lld" \
    cargo build --release
```

这三段配置和代码分三步走。第一，在 `Cargo.toml` 里把 `cc` 这个 crate 列为构建依赖（只在构建过程中用到、不会编进最终程序的依赖）。第二，在 `build.rs` 里告诉 `cc`：编译 C 文件时加上 `-flto=thin`（开 Thin LTO）和 `-O2`（2 级优化）。第三，运行 `cargo build --release` 时，用环境变量 `RUSTFLAGS` 给 `rustc` 塞进三个选项：`-Clinker-plugin-lto`（开“链接器插件式 LTO”）、`-Clinker=clang`（让 `clang` 当链接器）、`-Clink-arg=-fuse-ld=lld`（让链接器用 `lld`）。这要求链接器兼容，比如 LLD 或 gold。

跨语言 LTO 让 LLVM 能把 C 函数内联进调用它的 Rust 代码里，反过来（把 Rust 函数内联进 C 代码里）也行。这一招对 FFI 用得很多（大量调用 C 代码）的程序效果最明显：那种程序里，一些很小的 C 函数会被频繁调用，比如包装 IPMI ioctl 调用的函数。

> **📖 名词解释**
> - **`cc` crate**：在 `build.rs` 里用来编译 C 代码的工具包。
> - **FFI（外部函数接口）**：让 Rust 调用 C 等其他语言写好的函数的办法。
> - **包装函数（wrapper）**：把一层现成的调用接口，包成自己这边更好用的函数。
> - **IPMI / ioctl**：IPMI 是远程管理服务器硬件的一套标准接口；ioctl 是 Linux 程序请设备驱动办事的一种调用方式。

### 用 cargo-bloat 分析二进制体积

行李箱超重了，光知道“太重”没用。得把箱子打开，一件一件拿出来称，才知道是哪几件最沉。

[`cargo-bloat`](https://github.com/RazrFalcon/cargo-bloat) 就是打开二进制来“称重”的工具。它回答的问题是：“我的二进制里，哪些函数、哪些 crate 最占地方？”

```bash
# Install
cargo install cargo-bloat

# Show largest functions
cargo bloat --release -n 20
# Output:
#  File  .text     Size          Crate    Name
#  2.8%   5.1%  78.5KiB  serde_json       serde_json::de::Deserializer::parse_...
#  2.1%   3.8%  58.2KiB  regex_syntax     regex_syntax::ast::parse::ParserI::p...
#  1.5%   2.7%  42.1KiB  accel_diag         accel_diag::vendor::parse_smi_output
#  ...

# Show by crate (which dependencies are biggest)
cargo bloat --release --crates
# Output:
#  File  .text     Size Crate
# 12.3%  22.1%  340KiB serde_json
#  8.7%  15.6%  240KiB regex
#  6.2%  11.1%  170KiB std
#  5.1%   9.2%  141KiB accel_diag
#  ...

# Compare two builds (before/after optimization)
cargo bloat --release --crates > before.txt
# ... make changes ...
cargo bloat --release --crates > after.txt
diff before.txt after.txt
```

> **📖 名词解释**（这段命令和输出里的词）
> - **`cargo install`**：安装一个 cargo 小工具。装好以后，就能用 `cargo` 加上它的名字来运行它。
> - **`cargo bloat --release -n 20`**：列出最大的 20 个函数。
> - **`--crates`**：不看单个函数，改成按 crate 汇总，看哪些依赖最大。
> - **`.text` 段**：程序文件里放机器指令的那一部分。输出里每一行是一个函数（或者一个 crate）：前两列是它占整个文件、占 `.text` 段的百分比，后面是大小、属于哪个 crate 和名字。
> - **`diff`**：比较两份文件，列出不一样的地方。`>` 是把命令的输出存进一个文件。

**常见的“占地方大户”和对策：**

| 体积大的来源 | 典型大小 | 办法 |
|-------------|-------------|-----|
| `regex`（完整引擎） | 200-400 KB | 不需要 Unicode 的话，改用 `regex-lite` |
| `serde_json`（完整版） | 200-350 KB | 很在意性能的话，可以考虑 `simd-json` 或 `sonic-rs` |
| 泛型代码的单态化 | 不一定 | 在 API 的边界上改用 `dyn Trait` |
| 把值变成文字的那套机制（`Display`、`Debug`） | 50-150 KB | 很大的枚举上加 `#[derive(Debug)]`，积少成多 |
| panic 的出错信息字符串 | 20-80 KB | `panic = "abort"` 去掉栈展开，`strip` 去掉这些字符串 |
| 用不上的 feature | 不一定 | 关掉默认 feature：`serde = { version = "1", default-features = false }` |

> **📖 名词解释**
> - **正则表达式（regex）**：一种“按模式找文字”的写法，比如找出一段文字里所有的手机号码。`regex` 是 Rust 里常用的正则表达式库，功能全，所以体积大。
> - **Unicode**：给世界上各种文字（中文、日文、阿拉伯文……）统一编号的标准。完整的 `regex` 支持它；`regex-lite` 为了体积小，对它的支持少得多。
> - **泛型**：带“空格”的代码模板，用的时候把具体类型填进去。
> - **单态化（monomorphization）**：编译的时候，编译器为每一种填进来的具体类型各抄一份专用代码。抄的份数多了，二进制就大。`dyn Trait` 是另一种办法：所有类型共用一份代码，体积更小。
> - **API 边界**：API 是一个 crate 对外提供的接口；边界就是“自己的代码和别人的代码碰头的地方”。
> - **`Display`、`Debug`**：两张能力清单（trait），规定一个值怎么变成文字：`Display` 是给普通人看的，`Debug` 是给程序员调试时看的。`#[derive(Debug)]` 是让编译器自动帮你把 `Debug` 这张清单填好。
> - **枚举（enum）**：“多选一”的盒子，只能是其中一种情况。
> - **feature（功能开关）**：一个 crate 可以分成几块功能，按需要打开。`default-features = false` 是“默认那几块先都不要，要哪块再另外写”。

### 用 cargo-udeps 给依赖瘦身

出门旅行，箱子里塞着根本不会穿的衣服。出发前翻一遍，把不穿的拿出来，箱子就轻了。

[`cargo-udeps`](https://github.com/est31/cargo-udeps) 就是在 `Cargo.toml` 里“翻一遍”的工具。它找出声明了、你的代码却其实没在用的依赖：

```bash
# Install (requires nightly)
cargo install cargo-udeps

# Find unused dependencies
cargo +nightly udeps --workspace
# Output:
# unused dependencies:
# `diag_tool v0.1.0`
# └── "tempfile" (dev-dependency)
#
# `accel_diag v0.1.0`
# └── "once_cell"    ← was needed before LazyLock, now dead
```

> **📖 名词解释**
> - **依赖（dependency）**：你的程序要用到的别的包（crate）。
> - **`+nightly`**：用 Rust 的 nightly 工具链。nightly 是每天发布一次的“试验版”，有些功能只有它才有，cargo-udeps 就需要它。
> - **工作区（workspace）**：把好几个 crate 放在同一个大项目文件夹里统一管理。`--workspace` 就是“工作区里的 crate 全都查”。
> - **dev-dependency（开发依赖）**：只在开发和跑测试时才用到的依赖。
> - **`LazyLock`**：标准库里“第一次用到时才初始化”的工具。以前大家用 `once_cell` 这个 crate 做这件事。

输出的意思是：`diag_tool` 里的 `tempfile`（一个开发依赖）没在用；`accel_diag` 里的 `once_cell` 以前需要，自从有了 `LazyLock` 就用不上了，成了没用的依赖。

每一个没用到的依赖，都会：

- 让编译时间变长
- 让二进制体积变大
- 多一分供应链风险
- 可能带来许可证上的麻烦

> **📖 名词解释**
> - **供应链风险**：你用的每个依赖都是别人写的东西，这一整条“从别人到你程序里”的路叫供应链。多一个用不上的依赖，就多一个可能出问题的环节。
> - **许可证（license）**：代码作者给使用者定的“使用条款”。

**另一个选择：`cargo-machete`**——更快，靠经验规则来判断：

```bash
cargo install cargo-machete
cargo machete
# Faster but may have false positives (heuristic, not compilation-based)
```

注释说的是：它更快，但可能**误报（false positive）**，也就是把其实在用的依赖说成没用。它靠的是**启发式（heuristic）**，也就是凭经验规则去猜，不是真的把代码编译一遍来确认。

**另一个选择：`cargo-shear`**——刚好在 `cargo-udeps` 和 `cargo-machete` 之间取了个中间点：

```bash
cargo install cargo-shear
cargo shear --fix
# Slower than cargo-machete but much faster than cargo-udeps
# Much less false positives than cargo-machete
```

`--fix` 会直接动手，把没用的依赖从 `Cargo.toml` 里删掉。注释说的是：它比 `cargo-machete` 慢，但比 `cargo-udeps` 快得多；误报比 `cargo-machete` 少得多。

### 体积优化的决策树

**决策树**（decision tree）就是一张“一步步问问题”的流程图，像医院的分诊台：先问最简单的，答“没做”就先去做，答“做了”再问下一个。下图里，菱形是问题，方框是要做的事，顺着箭头走就行。

```mermaid
flowchart TD
    START["二进制太大了？"] --> STRIP{"设置了 strip = true 吗？"}
    STRIP -->|"没有"| DO_STRIP["加上 strip = true<br/>体积小 50% 到 70%"]
    STRIP -->|"有"| LTO{"开了 LTO 吗？"}
    LTO -->|"没有"| DO_LTO["加上 lto = true<br/>和 codegen-units = 1"]
    LTO -->|"有"| BLOAT["运行 cargo-bloat<br/>--crates"]
    BLOAT --> BIG_DEP{"有很大的依赖吗？"}
    BIG_DEP -->|"有"| REPLACE["换成更轻的<br/>替代品，或者关掉<br/>默认 feature"]
    BIG_DEP -->|"没有"| UDEPS["用 cargo-udeps<br/>删掉没用的依赖"]
    UDEPS --> OPT_LEVEL{"还要更小吗？"}
    OPT_LEVEL -->|"要"| SIZE_OPT["opt-level = 's' 或 'z'"]

    style DO_STRIP fill:#91e5a3,color:#000
    style DO_LTO fill:#e3f2fd,color:#000
    style REPLACE fill:#ffd43b,color:#000
    style SIZE_OPT fill:#ff6b6b,color:#000
```

一句话记住顺序：先开 `strip`，再开 LTO，然后用 `cargo-bloat --crates` 找出占地方的大户，再用 `cargo-udeps` 清掉没用的依赖，最后才去动 `opt-level`。

### 🏋️ 练习

#### 🟢 练习 1：量一量 LTO 的影响

先用默认的 release 设置构建一个项目。再加上 `lto = true` + `codegen-units = 1` + `strip = true` 构建一次。比较两次的二进制体积和编译时间。

<details>
<summary>🔑 参考答案</summary>

```bash
# Default release
cargo build --release
ls -lh target/release/my-binary
time cargo build --release  # Note time

# Optimized release — add to Cargo.toml:
# [profile.release]
# lto = true
# codegen-units = 1
# strip = true
# panic = "abort"

cargo clean
cargo build --release
ls -lh target/release/my-binary  # Typically 30-50% smaller
time cargo build --release       # Typically 2-3× slower to compile
```

`ls -lh` 用来看程序文件有多大，`time` 用来量一条命令花了多久。注释里写的典型结果是：文件小 30% 到 50%，编译时间变成 2 到 3 倍。`cargo clean` 会把之前编译出来的东西全删掉，下一行就从头重新编译。

</details>

#### 🟡 练习 2：找出你最大的那个 crate

对一个项目运行 `cargo bloat --release --crates`。找出最大的那个依赖。你能不能让它变小——比如关掉默认 feature，或者换成一个更轻的替代品？

<details>
<summary>🔑 参考答案</summary>

```bash
cargo install cargo-bloat
cargo bloat --release --crates
# Output:
#  File  .text     Size Crate
# 12.3%  22.1%  340KiB serde_json
#  8.7%  15.6%  240KiB regex

# For regex — try regex-lite if you don't need Unicode:
# regex-lite = "0.1"  # ~10× smaller than full regex

# For serde — disable default features if you don't need std:
# serde = { version = "1", default-features = false, features = ["derive"] }

cargo bloat --release --crates  # Compare after changes
```

答案的思路：如果是 `regex` 最大、又不需要 Unicode，就换成 `regex-lite`（注释里说它比完整的 `regex` 小大约 10 倍）。如果是 `serde` 最大、又不需要 `std` 这一项功能，就关掉默认 feature，只留 `derive`。改完再跑一次 `cargo bloat --release --crates`，对比前后。

</details>

### 关键要点

- `lto = true` + `codegen-units = 1` + `strip = true` + `panic = "abort"`，这一套就是正式上线用的 release 配置
- Thin LTO（`lto = "thin"`）只用一小部分编译时间，就能拿到 Fat LTO 80% 的好处
- `cargo-bloat --crates` 会明确告诉你，是哪些依赖在吃掉二进制的空间
- `cargo-udeps`、`cargo-machete` 和 `cargo-shear` 能找出没用的死依赖，它们白白浪费编译时间和二进制体积
- 按 crate 分别覆盖设置，可以只优化热点 crate，不拖慢整个构建

---
