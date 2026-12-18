# 编译提速与开发者工具 🟡

> **你将学到什么：**
> - 用 `sccache` 做编译缓存，本地构建和 CI 构建都能用
> - 用 `mold` 让链接更快（速度是默认链接器的 3-10 倍）
> - `cargo-nextest`：一个更快、信息更丰富的测试运行器
> - 帮开发者看清代码的工具：`cargo-expand`、`cargo-geiger`、`cargo-watch`
> - 工作区 lint、MSRV 政策，以及把文档检查交给 CI
>
> **另请参阅：** [发布配置（Release Profiles）](ch07-release-profiles-and-binary-size.md) — LTO 和二进制大小优化 · [CI/CD 流水线](ch11-putting-it-all-together-a-production-cic.md) — 这些工具可以接进你的流水线 · [依赖管理（Dependencies）](ch06-dependency-management-and-supply-chain-s.md) — 依赖越少，编译越快

### 给编译提速：sccache、mold、cargo-nextest

先打个比方。

> **💡 生活比喻**
> 写数学作业时，你可以把做过的题和答案记在一个本子上。下次再碰到一模一样的题，直接抄答案，不用重算。`sccache` 就是 Rust 编译的“答案本”：一个 crate 的源码没改，编译出来的结果就和上次一样，直接拿上次的来用。本子里没有的题才重算，算完顺手记进去。
>
> 对应到程序里：一道题是一个 crate 的一次编译，答案是编译出来的结果。在本子里找到了，叫**缓存命中**；没找到，叫**缓存未命中**。

在 Rust 里，编译时间太长是开发者最头疼的问题，排在第一位。下面这几个工具合起来用，能把迭代时间缩短 50-80%。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **编译缓存（compilation cache）**：把以前编译出来的结果存起来，下次遇到一模一样的编译任务就直接取出来用。
> - **迭代时间（iteration time）**：改代码、编译、看结果，每转一圈叫一次迭代，转这一圈花的时间就是迭代时间。
> - **链接器（linker）**：打包员。编译器把代码一块块编译好以后，由它拼成一个完整的程序。`mold` 和 `lld` 是两种更快的打包员，GNU `ld` 是 Linux 上常见默认的那一种。
> - **CI**：持续集成（continuous integration）。一个自动值班的机器人：每次你提交代码，它就自动把编译、测试这些步骤跑一遍。
> - **环境变量（environment variable）**：写在操作系统里、程序运行时能读到的一条设置，例如 `RUSTC_WRAPPER=sccache`。

**`sccache` — 大家共用的编译缓存：**

```bash
# Install
cargo install sccache

# Configure as the Rust wrapper
export RUSTC_WRAPPER=sccache

# Or set permanently in .cargo/config.toml:
# [build]
# rustc-wrapper = "sccache"

# First build: normal speed (populates cache)
cargo build --release  # 3 minutes

# Clean + rebuild: cache hits for unchanged crates
cargo clean && cargo build --release  # 45 seconds

# Check cache statistics
sccache --show-stats
# Compile requests        1,234
# Cache hits               987 (80%)
# Cache misses             247
```

这段命令做了四件事。第一，用 `cargo install sccache` 安装。第二，让 Cargo 每次调用编译器时都先经过 `sccache`：临时生效的办法是设置环境变量 `RUSTC_WRAPPER=sccache`；想一直生效，就在 `.cargo/config.toml` 里写上 `[build]` 下面的 `rustc-wrapper = "sccache"`。第三，看效果：第一次 `cargo build --release` 是正常速度（例子里是 3 分钟），因为缓存还是空的，这一次是在往里存东西；接着 `cargo clean`（把编译出来的东西全删掉）再重新构建，没改动过的 crate 都能直接命中缓存，例子里只花了 45 秒。第四，`sccache --show-stats` 查看缓存的统计：一共 1,234 次编译请求，987 次命中（80%），247 次未命中。

`sccache` 还支持共享缓存（放在 S3、GCS、Azure Blob 这类网络存储服务上，分别由亚马逊、谷歌、微软提供），整个团队和 CI 可以共用同一份缓存。

**`mold` — 更快的链接器：**

链接常常是整个编译过程里最慢的一个阶段。`mold` 的速度是 `lld` 的 3-5 倍，是默认的 GNU `ld` 的 10-20 倍：

```bash
# Install
sudo apt install mold  # Ubuntu 22.04+
# Note: mold is for ELF targets (Linux). macOS uses Mach-O, not ELF.
# The macOS linker (ld64) is already quite fast; if you need faster:
# brew install sold     # sold = mold for Mach-O (experimental, less mature)
# In practice, macOS link times are rarely a bottleneck.
```

在 Ubuntu 22.04 或更新的系统上，用 `sudo apt install mold` 安装。注意：`mold` 只给 ELF 格式用，Linux 上的程序就是这种格式；macOS 用的是另一种叫 Mach-O 的格式。macOS 自带的链接器（`ld64`）已经挺快了；还想更快，可以 `brew install sold`（`sold` 就是给 Mach-O 用的 `mold`，还在实验阶段，没那么成熟）。实际上在 macOS 上，链接时间很少成为**瓶颈**，也就是很少是拖慢全局的那一环。

```toml
# Use mold for linking
# .cargo/config.toml
[target.x86_64-unknown-linux-gnu]
rustflags = ["-C", "link-arg=-fuse-ld=mold"]
```

装好以后，在 `.cargo/config.toml` 里写上这几行，链接就会用 `mold`。`[target.x86_64-unknown-linux-gnu]` 的意思是“这几条设置只对这种目标平台生效”，这里指普通的 64 位 Linux 电脑；`rustflags` 是额外传给编译器的选项，`-C link-arg=-fuse-ld=mold` 说的是“链接时用 `mold`”。

```bash
# See https://github.com/rui314/mold/blob/main/docs/mold.md#environment-variables
export MOLD_JOBS=1

# Verify mold is being used
cargo build -v 2>&1 | grep mold
```

`mold` 可以用环境变量来调整，都有哪些，见注释里那个链接；`export MOLD_JOBS=1` 就是这样设了一条。想确认 `mold` 真的用上了，运行 `cargo build -v`（`-v` 是详细模式，会把实际执行的命令都打印出来），再用 `grep mold` 把带 `mold` 字样的行筛出来。

**`cargo-nextest` — 更快的测试运行器：**

```bash
# Install
cargo install cargo-nextest

# Run tests (parallel by default, per-test timeout, retry)
cargo nextest run

# Key advantages over cargo test:
# - Each test runs in its own process → better isolation
# - Parallel execution with smart scheduling
# - Per-test timeouts (no more hanging CI)
# - JUnit XML output for CI
# - Retry failed tests

# Configuration
cargo nextest run --retries 2 --fail-fast

# Archive test binaries (useful for CI: build once, test on multiple machines)
cargo nextest archive --archive-file tests.tar.zst
cargo nextest run --archive-file tests.tar.zst
```

用 `cargo install cargo-nextest` 安装，用 `cargo nextest run` 跑测试。比起 `cargo test`，它的主要好处是：

- 每个测试在**自己的进程**里运行，隔离更好，也就是各个测试互不干扰（好比每份卷子单独交给一位老师批）。
- 并行执行，调度安排得很聪明。
- 每个测试有自己的超时时间（CI 再也不会卡住不动了）。
- 能输出 JUnit XML 格式的结果，给 CI 用。
- 可以重试失败的测试。

`cargo nextest run --retries 2 --fail-fast` 的意思是：失败的测试最多重试 2 次，而且一有失败就尽快停下。`cargo nextest archive --archive-file tests.tar.zst` 把编译好的测试程序打包存档，`cargo nextest run --archive-file tests.tar.zst` 直接用这份存档跑测试。这在 CI 里很有用：编译一次，就能在多台机器上分别跑。

```toml
# .config/nextest.toml
[profile.default]
retries = 0
slow-timeout = { period = "60s", terminate-after = 3 }
fail-fast = true

[profile.ci]
retries = 2
fail-fast = false
junit = { path = "test-results.xml" }
```

这是 `cargo-nextest` 的配置文件 `.config/nextest.toml`。默认配置（`[profile.default]`）：不重试；一个测试跑满 60 秒还没结束，就提醒一次“这个测试很慢”，这样提醒满 3 次就把它强制终止；有失败就尽快停。给 CI 用的配置（`[profile.ci]`）：重试 2 次；不启用“一失败就停”；测试结果写成 JUnit 文件 `test-results.xml`。

> **📖 名词解释**
> - **测试运行器（test runner）**：负责把测试一个个跑起来，再报告哪些过了、哪些没过的工具。
> - **进程（process）**：操作系统里一个正在运行的程序。两个进程各用各的内存，互不干扰。
> - **JUnit XML**：一种记录测试结果的通用文件格式，很多 CI 系统都认得它。

**合在一起的开发配置：**

```toml
# .cargo/config.toml — optimize the development inner loop
[build]
rustc-wrapper = "sccache"       # Cache compilation artifacts

[target.x86_64-unknown-linux-gnu]
rustflags = ["-C", "link-arg=-fuse-ld=mold"]  # Faster linking

# Dev profile: optimize deps but not your code
# (put in Cargo.toml)
# [profile.dev.package."*"]
# opt-level = 2
```

把前面的设置合起来写进 `.cargo/config.toml`，是为了让日常的“改代码、编译、看结果”循环更快：`rustc-wrapper = "sccache"` 让编译结果进缓存，`rustflags` 那一行让链接用 `mold`。最后三行注释掉的设置要写进 `Cargo.toml` 才算数：开发模式下，依赖（你用的那些库）开优化，你自己的代码不开优化。

### cargo-expand 和 cargo-geiger：帮你看清代码的工具

**`cargo-expand`**：看看宏到底生成了什么。

> **💡 生活比喻**
> 宏像一枚印章：程序还没跑，它就替你“盖”出一模一样的一段代码。可你平时只看得见盖章前写下的那一小行，盖出来的到底是一大段什么，看不见。`cargo-expand` 就是把盖完章的那一页摊开给你看。

```bash
cargo install cargo-expand

# Expand all macros in a specific module
cargo expand --lib accel_diag::vendor

# Expand a specific derive
# Given: #[derive(Debug, Serialize, Deserialize)]
# cargo expand shows the generated impl blocks
cargo expand --lib --tests
```

`cargo expand --lib accel_diag::vendor` 把 `accel_diag::vendor` 这个模块里的宏全部展开。比如你在一个类型上写了 `#[derive(Debug, Serialize, Deserialize)]`，`cargo expand` 就会把它背后生成的那几段 `impl` 代码显示出来。`cargo expand --lib --tests` 则把库和测试里的宏都展开。

它对下面这些事特别有用，可以说是离不开：调试 `#[derive]` 宏的输出，查看 `macro_rules!` 展开后的样子，以及搞清楚 `serde` 替你的类型生成了什么。

> **📖 名词解释**
> - **宏（macro）**：会写代码的代码，像印章：编译之前替你盖出一模一样的一段代码。
> - **`#[derive]`**：derive 的意思是“派生”。写一行 `#[derive(Debug)]`，编译器就替你自动写出 `impl Debug` 那一段代码。`macro_rules!` 是 Rust 自带的一种写宏的写法。
> - **`serde`**：Rust 里最常用的序列化工具库。序列化是把东西打包成文字或字节，反序列化是拆包还原。
> - **rust-analyzer**：给代码编辑器用的 Rust 语言助手，提供补全、跳转、查错这类功能。

除了 `cargo-expand`，你还可以用 rust-analyzer 来展开宏：

1. 把光标移到你想查看的宏上。
2. 打开**命令面板**（比如在 VSCode 里按 `F1`）。它是编辑器里的一格输入框，敲几个字就能找到并执行某个功能。
3. 搜索 `rust-analyzer: Expand macro recursively at caret`（在光标处递归地展开宏）。

**`cargo-geiger`**：数一数整棵依赖树里有多少 `unsafe`。

它的名字来自盖革计数器（Geiger counter），一种测辐射的仪器。在这里，它“测”的是依赖里有多少拆掉了安全护栏的代码。

```bash
cargo install cargo-geiger

cargo geiger
# Output:
# Metric output format: x/y
#   x = unsafe code used by the build
#   y = total unsafe code found in the crate
#
# Functions  Expressions  Impls  Traits  Methods
# 0/0        0/0          0/0    0/0     0/0      ✅ my_crate
# 0/5        0/23         0/2    0/0     0/3      ✅ serde
# 3/3        14/14        0/0    0/0     2/2      ❗ libc
# 15/15      142/142      4/4    0/0     12/12    ☢️ ring

# The symbols:
# ✅ = no unsafe used
# ❗ = some unsafe used
# ☢️ = heavily unsafe
```

每个数字都写成 `x/y`：x 是这次构建真正用到的 `unsafe` 代码数量，y 是在这个 crate 里一共找到的 `unsafe` 代码数量。表按函数、表达式、`impl` 块、trait、方法分成五列。`my_crate` 全是 0，标 ✅；`serde` 里有带 `unsafe` 的函数，但这次构建一个都没用到（0/5），也标 ✅；`libc` 用到了 3 个函数里的 3 个、14 个表达式里的 14 个，标 ❗；`ring` 用得最多，标 ☢️。三个符号的意思：✅ 没用 `unsafe`，❗ 用了一些，☢️ 用了大量 `unsafe`。

对这个项目“零 `unsafe`”的政策来说，`cargo geiger` 核实的是：没有任何依赖把 `unsafe` 代码带进你的代码实际会走到的那部分调用图。

> **📖 名词解释**
> - **依赖树（dependency tree）**：你的程序用到哪些依赖、这些依赖又用到哪些依赖……像一棵树，你的程序是树根，一层层往下分叉。
> - **调用图（call graph）**：谁调用了谁的关系图。一个依赖里可能有 `unsafe`，但只要你的代码从来不会调用到它，就不算被带进你的调用图。

### 工作区 lint：`[workspace.lints]`

> **💡 生活比喻**
> 以前，学校里每间教室自己贴一张班规（每个 crate 的文件开头写一行 `#![deny(...)]`），贴漏了、写得不一样都没人管。从 Rust 1.74 起，可以改成“全校统一校规”：在根目录的 `Cargo.toml` 里写一份 lint 设置，各间教室只要说一句“我们遵守校规”就行。

从 Rust 1.74 起，你可以在 `Cargo.toml` 里集中配置 Clippy 和编译器的 lint，不用再在每个 crate 的开头写 `#![deny(...)]` 了：

```toml
# Root Cargo.toml — lint configuration for all crates
[workspace.lints.clippy]
unwrap_used = "warn"         # Prefer ? or expect("reason")
dbg_macro = "deny"           # No dbg!() in committed code
todo = "warn"                # Track incomplete implementations
large_enum_variant = "warn"  # Catch accidental size bloat

[workspace.lints.rust]
unsafe_code = "deny"         # Enforce zero-unsafe policy
missing_docs = "warn"        # Encourage documentation
```

`[workspace.lints.clippy]` 是给 Clippy 的规则：

- `unwrap_used = "warn"`：用了 `unwrap()` 就警告，希望你改用 `?` 或 `expect("原因")`。
- `dbg_macro = "deny"`：提交的代码里不许留 `dbg!()`。
- `todo = "warn"`：提醒你还有没写完的 `todo!()`。
- `large_enum_variant = "warn"`：提防某个枚举变体不小心变得太大。

`[workspace.lints.rust]` 是给编译器本身的规则：`unsafe_code = "deny"` 强制执行“零 `unsafe`”政策；`missing_docs = "warn"` 鼓励你写文档。

```toml
# Each crate's Cargo.toml — opt into workspace lints
[lints]
workspace = true
```

每个 crate 自己的 `Cargo.toml` 里写上这两行，意思是“我加入工作区的 lint 设置”。这样一来，就代替了散落在各处的 `#![deny(clippy::unwrap_used)]` 属性，整个工作区的规则也做到了统一。

> **📖 名词解释**
> - **工作区（workspace）**：把好几个 crate 放在同一个大项目文件夹里统一管理。里面的每个 crate 叫一个成员（member）。
> - **lint**：给代码挑毛病的自动检查。**Clippy** 是 Rust 官方的 lint 工具，会读你的代码，指出可疑的写法并给出建议。`"warn"` 是只警告，`"deny"` 是当成错误、不许通过。
> - **`unwrap()` / `expect()`**：从盒子里直接取值的办法。盒子是空的时候，`unwrap()` 会让程序崩溃，`expect("原因")` 至少留下一句说明。
> - **`dbg!()` / `todo!()`**：两个宏。`dbg!()` 把一个值和它在源码里的位置打印出来，用来调试；`todo!()` 表示“这里还没写”，程序运行到这里会崩溃。
> - **枚举变体（variant）**：枚举是“多选一”的盒子，变体是盒子里的一种情况。

**自动修复 Clippy 的警告：**

```bash
# Let Clippy automatically fix machine-applicable suggestions
cargo clippy --fix --workspace --all-targets --allow-dirty

# Fix and also apply suggestions that may change behavior (review carefully!)
cargo clippy --fix --workspace --all-targets --allow-dirty -- -W clippy::pedantic
```

Clippy 的很多建议都带着“机器能直接改”的修法。第一条命令让 Clippy 自动把这类修法套用到你的代码上：`--workspace` 管整个工作区，`--all-targets` 连测试和示例也算上，`--allow-dirty` 允许它在有未提交改动的文件上动手。第二条多加了 `-W clippy::pedantic`，把一套更严格的规则（pedantic）也用上。其中有些改法可能改变程序的行为，一定要仔细检查！

> **小提示**：提交代码之前先跑一遍 `cargo clippy --fix`。鸡毛蒜皮的问题（没用的导入、多余的 `.clone()`、可以简化的类型写法）它都替你处理了，省得你手动一个个改。

### MSRV 政策和 rust-version

> **💡 生活比喻**
> 游戏包装盒上印着“最低配置要求”：电脑只要不低于它，游戏就一定能装、能玩。MSRV 就是你这个 crate 的“最低配置要求”，只不过比的不是显卡，而是 Rust 的版本。

**MSRV**（Minimum Supported Rust Version，最低支持的 Rust 版本）保证你的 crate 在更老的工具链上也能编译。当你要把程序部署到一些 Rust 版本被“冻结”的系统上（固定用某个旧版本，不升级），这一点很重要。

```toml
# Cargo.toml
[package]
name = "diag_tool"
version = "0.1.0"
rust-version = "1.75"    # Minimum Rust version required
```

在 `[package]` 下面写一行 `rust-version = "1.75"`，意思是“这个包至少需要 Rust 1.75”。别人用更老的版本来编译时，Cargo 会直接告诉他“版本太低”。

```bash
# Verify MSRV compliance
cargo +1.75.0 check --workspace

# Automated MSRV discovery
cargo install cargo-msrv
cargo msrv find
# Output: Minimum Supported Rust Version is 1.75.0

# Verify in CI
cargo msrv verify
```

`cargo +1.75.0 check --workspace` 用 1.75.0 版本的工具链检查整个工作区，核实 MSRV 的承诺确实做得到。`cargo-msrv` 是另一个工具：`cargo msrv find` 自动找出你的代码能用多老的 Rust 编译（例子里输出的是“最低支持的 Rust 版本是 1.75.0”）；`cargo msrv verify` 在 CI 里核实这一点。

**在 CI 里检查 MSRV：**

```yaml
jobs:
  msrv:
    name: Check MSRV
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@master
        with:
          toolchain: "1.75.0"    # Match rust-version in Cargo.toml
      - run: cargo check --workspace
```

这段 CI 配置的意思：在一台最新版 Ubuntu（`ubuntu-latest`）上开一个叫“检查 MSRV”的任务。先检出代码（`actions/checkout@v4`），再用 `dtolnay/rust-toolchain@master` 装上 `1.75.0` 版本的工具链（要和 `Cargo.toml` 里的 `rust-version` 对上），最后运行 `cargo check --workspace`。

> **📖 名词解释**
> - **工具链（toolchain）**：编译 Rust 程序要用的一整套工具（编译器 `rustc`、管家 `Cargo` 等），成套地分版本。“Rust 1.75 的工具链”就是 1.75 版的那一套。
> - **YAML**：一种写配置文件的格式，靠缩进表示层次。GitHub Actions 这类 CI 系统用它来写“在什么系统上、按哪些步骤干活”。

**MSRV 策略：**

- **二进制应用程序**（比如一个大型项目）：直接用最新的稳定版，不需要 MSRV。
- **库 crate**（发布到 crates.io 的）：把 MSRV 设成“你用到的所有功能它都支持”的最老的 Rust 版本。常见做法是 `N-2`（比当前版本落后两个版本）。
- **企业内部部署**：把 MSRV 设成和你所有机器上装的最老的那个 Rust 版本一致。

### 应用到项目里：正式发布用的 profile

> **💡 生活比喻**
> 同一道菜，在家做图快，能吃就行；在餐厅出品讲究好，慢一点也值得。Rust 的 profile 就是“一套固定的做法”：`dev` 是家常快手版，`release` 是餐厅出品版。

这个项目已经有一份很不错的[发布 profile](ch07-release-profiles-and-binary-size.md)：

```toml
# Current workspace Cargo.toml
[profile.release]
lto = true           # ✅ Full cross-crate optimization
codegen-units = 1    # ✅ Maximum optimization
panic = "abort"      # ✅ No unwinding overhead
strip = true         # ✅ Remove symbols for deployment

[profile.dev]
opt-level = 0        # ✅ Fast compilation
debug = true         # ✅ Full debug info
```

这是工作区现在的 `Cargo.toml`。发布版（`[profile.release]`）：`lto = true` 打开完整的跨 crate 优化；`codegen-units = 1` 不把代码拆开，争取最大的优化效果；`panic = "abort"` 出错时直接中止程序，省掉“收拾现场”（栈展开）那一套的开销；`strip = true` 去掉符号信息再部署。开发版（`[profile.dev]`）：`opt-level = 0` 不做优化，编译快；`debug = true` 保留完整的调试信息。

> **📖 名词解释**
> - **profile**：一组编译设置，按用途取好了名字：`release` 是正式发布用的，`dev` 是平时开发用的，`test` 是编译测试用的。
> - **LTO（Link Time Optimization，链接时优化）**：把各个 crate 放在一起整体优化，而不是各管各的。
> - **符号（symbols）**：可执行文件里“哪个函数叫什么名字、在哪个位置”的附加信息，调试时有用，发布时用不着。
> - **调试信息（debug info）**：编译器额外记下的“哪一行代码对应哪段机器码”，出问题时用来查错。

**建议再加上的设置：**

```toml
# Optimize dependencies in dev mode (faster test execution)
[profile.dev.package."*"]
opt-level = 2

# Test profile: some optimization to prevent timeout in slow tests
[profile.test]
opt-level = 1

# Keep overflow checks in release (safety)
[profile.release]
lto = true
codegen-units = 1
panic = "abort"
strip = true
overflow-checks = true    # ← add this: catch integer overflows
debug = "line-tables-only" # ← add this: backtraces without full DWARF
```

三处改动。第一，`[profile.dev.package."*"]` 加上 `opt-level = 2`：开发模式下把依赖都优化编译，测试跑得更快。第二，`[profile.test]` 设 `opt-level = 1`：测试用的 profile 做一点优化，免得跑得慢的测试超时。第三，`[profile.release]` 里加两行：`overflow-checks = true` 让发布版也检查整数溢出（为了安全）；`debug = "line-tables-only"` 只保留“哪一行对应哪段机器码”的简表，出错时照样有调用栈回溯，又不用带上完整的调试信息（DWARF）。

> **📖 名词解释**
> - **整数溢出（overflow）**：计算结果太大，整数装不下，就像里程表转过了一圈。开着检查时，溢出会当场报错，而不是悄悄算出错的数。
> - **调用栈回溯（backtrace）**：程序出错时打印出来的“出事时依次经过了哪些函数”的清单。
> - **DWARF**：一种记录调试信息的通用格式，内容很详细，体积也大。

**推荐的开发工具配置：**

```toml
# .cargo/config.toml (proposed)
[build]
rustc-wrapper = "sccache"  # 80%+ cache hit after first build

[target.x86_64-unknown-linux-gnu]
rustflags = ["-C", "link-arg=-fuse-ld=mold"]  # 3-5× faster linking
```

这是建议加进 `.cargo/config.toml` 的内容：`sccache` 做编译缓存，第一次构建之后缓存命中率达到 80% 以上；链接用 `mold`，速度是原来的 3-5 倍。

**对项目的预期影响：**

| 指标 | 现在 | 加上这些设置之后 |
|------|------|------|
| 发布版二进制文件 | 约 10 MB（去掉了符号，开了 LTO） | 不变 |
| 开发版构建时间 | 约 45 秒 | 约 25 秒（sccache + mold） |
| 改 1 个文件后重新构建 | 约 15 秒 | 约 5 秒（sccache + mold） |
| 跑测试 | `cargo test` | `cargo nextest`，速度是原来的 2 倍 |
| 依赖漏洞扫描 | 没有 | 在 CI 里用 `cargo audit` |
| 许可证合规检查 | 手动 | 用 `cargo deny` 自动做 |
| 检测没用到的依赖 | 手动 | 在 CI 里用 `cargo udeps` |

### `cargo-watch`：文件一改就自动重新编译

[`cargo-watch`](https://github.com/watchexec/cargo-watch) 会在源代码文件每次发生变化时，自动重新运行一条命令。想让“改完马上看到结果”的循环转得快，它必不可少：

```bash
# Install
cargo install cargo-watch

# Re-check on every save (instant feedback)
cargo watch -x check

# Run clippy + tests on change
cargo watch -x 'clippy --workspace --all-targets' -x 'test --workspace --lib'

# Watch only specific crates (faster for large workspaces)
cargo watch -w accel_diag/src -x 'test -p accel_diag'

# Clear screen between runs
cargo watch -c -x check
```

- `cargo watch -x check`：每保存一次文件，就重新运行 `cargo check`，马上告诉你有没有编译错误。
- 第二条命令（带了两个 `-x`）：文件一变，就跑 Clippy 和测试。
- `cargo watch -w accel_diag/src -x 'test -p accel_diag'`：只盯着指定的文件夹（`-w`），在大工作区里这样更快。
- `cargo watch -c -x check`：每次运行前先把屏幕清干净（`-c`），免得新旧结果混在一起。

> **小提示**：和前面的 `mold`、`sccache` 搭配着用，小改动之后的重新检查用不了一秒。

### `cargo doc` 和工作区文档

工作区一大，自动生成的文档就必不可少：有了它，别人才找得到你写了哪些东西。`cargo doc` 用的是 rustdoc，它根据文档注释和类型签名生成 HTML 网页文档：

```bash
# Generate docs for all workspace crates (opens in browser)
cargo doc --workspace --no-deps --open

# Include private items (useful during development)
cargo doc --workspace --no-deps --document-private-items

# Check doc-links without generating HTML (fast CI check)
cargo doc --workspace --no-deps 2>&1 | grep -E 'warning|error'
```

- `cargo doc --workspace --no-deps --open`：给工作区里所有 crate 生成文档，不含依赖（`--no-deps`），生成完自动在浏览器里打开。
- `cargo doc --workspace --no-deps --document-private-items`：把私有（不对外公开）的条目也写进文档，开发期间很有用。
- 最后一条：不生成网页，只把输出里带 `warning` 或 `error` 字样的行筛出来看，是一条快速的 CI 检查。

**文档内链接（intra-doc links）**：不用写网址，就能在不同 crate 的类型之间链接。

> **💡 生活比喻**
> 书里写“参见第 3 章”，而不是手写“见第 87 页”：页码由排版的人自动算好，内容挪了地方也不会错。文档注释里只要写出类型的名字，rustdoc 就自动把它变成指向那个类型文档的链接。

```rust
/// 用 [`GpuConfig`] 里的设置运行 GPU 诊断。
///
/// 具体实现见 [`crate::accel_diag::run_diagnostics`]。
/// 返回 [`DiagResult`]，它可以序列化成
/// [`DerReport`](crate::core_lib::DerReport) 格式。
pub fn run_accel_diag(config: &GpuConfig) -> DiagResult {
    // ...
}
```

写法是用方括号把类型名包起来。别的 crate 里的类型，要写出完整路径；也可以在方括号后面紧跟一对圆括号，写上类型的完整路径（上面 `DerReport` 那一行就是这样）。

> **📖 名词解释**
> - **文档注释（doc comment）**：以 `///` 开头、写在函数上方的说明。rustdoc 会把它收进生成的文档里。
> - **rustdoc**：Rust 自带的做文档的工具，把文档注释收在一起，做成能直接看的网页。
> - **类型签名（type signature）**：一个函数“长什么样”的那几行，例如接收什么、返回什么。

**在文档里标出只在特定平台上能用的 API：**

```rust
// Cargo.toml 里的 [package.metadata.docs.rs]：
// all-features = true
// rustdoc-args = ["--cfg", "docsrs"]

/// 只能在 Windows 上用：通过 Win32 API 读取电池状态。
///
/// 只在 `cfg(windows)` 的构建里存在。
#[cfg(windows)]
#[doc(cfg(windows))]  // 文档里会显示“仅 Windows 可用”的徽章
pub fn get_battery_status() -> Option<u8> {
    // ...
}
```

开头三行注释是一段要写进 `Cargo.toml` 的配置，属于 `[package.metadata.docs.rs]`：它是给 docs.rs（一个自动给 crate 生成文档的网站）看的。`all-features = true` 让文档打开全部功能，`rustdoc-args` 给 rustdoc 多传一个标记。代码里，`#[cfg(windows)]` 表示这个函数只在 Windows 上才编译出来；`#[doc(cfg(windows))]` 让文档页面显示一个“仅 Windows 可用”的小徽章。

**CI 里的文档检查：**

```yaml
# Add to CI workflow
- name: Check documentation
  run: RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
  # Treats broken intra-doc links as errors
```

把这一步加进 CI 的流程：`RUSTDOCFLAGS="-D warnings"` 的意思是“rustdoc 的警告都按错误处理”，这样坏掉的文档内链接就会让 CI 失败。

> **对这个项目来说**：crate 一多，`cargo doc --workspace` 就是新队员摸清“一共有哪些 API 可以用”的最好办法。在 CI 里加上 `RUSTDOCFLAGS="-D warnings"`，合并之前就能拦住坏掉的文档链接。

### 编译提速决策树

这张图叫**决策树**，像医院分诊台的问话：先问一个问题，再按回答把你指向不同的科室。从最上面的框开始，顺着箭头走，走到哪个框，就用哪个工具。

```mermaid
flowchart TD
    START["编译太慢？"] --> WHERE{"时间花在哪儿？"}

    WHERE -->|"在重新编译<br/>没改动的 crate"| SCCACHE["sccache<br/>大家共用的编译缓存"]
    WHERE -->|"链接阶段"| MOLD["mold 链接器<br/>链接速度提到 3-10 倍"]
    WHERE -->|"跑测试"| NEXTEST["cargo-nextest<br/>并行的测试运行器"]
    WHERE -->|"全都慢"| COMBO["以上全用上 +<br/>再用 cargo-udeps 精简依赖"]

    SCCACHE --> CI_CACHE{"CI 还是本地？"}
    CI_CACHE -->|"CI"| S3["S3/GCS 共享缓存"]
    CI_CACHE -->|"本地"| LOCAL["本地磁盘缓存<br/>自动配置好了"]

    style SCCACHE fill:#91e5a3,color:#000
    style MOLD fill:#e3f2fd,color:#000
    style NEXTEST fill:#ffd43b,color:#000
    style COMBO fill:#b39ddb,color:#000
```

用大白话说：

1. 先问：编译太慢，时间花在哪儿？
2. 慢在反复编译那些根本没改动的 crate：用 `sccache`。它再分两种情况：CI 上用 S3、GCS 这类共享缓存；本地开发用本地磁盘上的缓存，装好就自动生效，不用另外配置。
3. 慢在链接阶段：用 `mold` 链接器。
4. 慢在跑测试：用 `cargo-nextest`，它并行地跑测试。
5. 哪儿都慢：上面几样全用上，再加 `cargo-udeps` 精简依赖。

### 🏋️ 练习

#### 🟢 练习 1：装好 sccache 和 mold

安装 `sccache` 和 `mold`，在 `.cargo/config.toml` 里把它们配置好，然后量一量：清空之后重新构建，编译时间缩短了多少。

<details>
<summary>参考答案</summary>

```bash
# Install
cargo install sccache
sudo apt install mold  # Ubuntu 22.04+

# Configure .cargo/config.toml:
cat > .cargo/config.toml << 'EOF'
[build]
rustc-wrapper = "sccache"

[target.x86_64-unknown-linux-gnu]
linker = "clang"
rustflags = ["-C", "link-arg=-fuse-ld=mold"]
EOF

# First build (populates cache)
time cargo build --release  # e.g., 180s

# Clean + rebuild (cache hits)
cargo clean
time cargo build --release  # e.g., 45s

sccache --show-stats
# Cache hits should be 60-80%+
```

先安装两个工具。中间那段从 `cat >` 到 `EOF` 的命令，是把夹在中间的配置一次性写进 `.cargo/config.toml`：让每次编译都先经过 `sccache`，指定由 `clang` 负责链接，并加上“链接时用 `mold`”的参数。然后用 `time` 量时间：第一次 `cargo build --release`（比如 180 秒）是在往缓存里存东西；`cargo clean` 清空之后重新构建，比如只要 45 秒。最后 `sccache --show-stats` 看统计，缓存命中率应该在 60-80% 以上。

</details>

#### 🟡 练习 2：换用 cargo-nextest

安装 `cargo-nextest`，跑一遍你的整套测试。和 `cargo test` 比一比实际花掉的时间（wall-clock time，就是从开始到结束拿表量出来的时长）。快了多少？

<details>
<summary>参考答案</summary>

```bash
cargo install cargo-nextest

# Standard test runner
time cargo test --workspace 2>&1 | tail -5

# nextest (parallel per-test-binary execution)
time cargo nextest run --workspace 2>&1 | tail -5

# Typical speedup: 2-5× for large workspaces
# nextest also provides:
# - Per-test timing
# - Retries for flaky tests
# - JUnit XML output for CI
cargo nextest run --workspace --retries 2
```

先用 `time cargo test --workspace` 量出老办法花的时间，再用 `time cargo nextest run --workspace` 量 nextest 的（`2>&1 | tail -5` 的意思是只留下输出的最后 5 行看）。对大工作区来说，典型的提速是速度变成原来的 2-5 倍。nextest 还提供：每个测试各自的用时、给不稳定的测试（flaky tests，时过时不过的那种）重试、给 CI 用的 JUnit XML 输出。最后一条 `cargo nextest run --workspace --retries 2`：给整个工作区跑测试，失败的测试重试 2 次。

</details>

### 关键要点

- `sccache` 配上 S3 或 GCS 做后端，团队和 CI 就能共用同一份编译缓存
- `mold` 是最快的 ELF 链接器——链接时间从几秒降到几毫秒
- `cargo-nextest` 按测试二进制并行跑测试，输出更好，还支持重试
- `cargo-geiger` 统计 `unsafe` 的使用情况——接受新依赖之前先跑一跑
- `[workspace.lints]` 把 Clippy 和 rustc（Rust 的编译器）的 lint 配置集中到一处，整个多 crate 的工作区统一使用

---
