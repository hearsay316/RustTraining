# 速查卡

> **💡 生活比喻**
> 这张速查卡像贴在工具台墙上的一张挂图：上面写着“要干哪种活，该拿哪件工具、怎么拿”。平时用不着背；真要动手的时候，扫一眼挂图找到那件工具，再翻回讲它的那一章看详细用法。
>
> 对应到这一章：挂图分三块。**常用命令一览**列出每件工具怎么用（命令怎么敲）；**决策表**写的是“遇到什么事、拿哪件工具”；**延伸阅读**告诉你每件工具的详细说明书在哪里。

这一章把全书用到的命令和工具整理在一起，方便你随时查阅。

### 速查表：常用命令一览

> **📖 名词解释**（看不懂没关系，用到哪条再来查）
> - **构建脚本（build script）**：就是 `build.rs`，编译正式代码之前先自动运行的一段小程序，替编译做准备工作。
> - **交叉编译（cross-compilation）**：在一台电脑上编译，做出来的程序却拿到另一种电脑或另一个系统上运行。**目标平台（target）**：程序打算在哪种 CPU、哪种系统上运行，`x86_64-unknown-linux-musl` 这样的长名字就是一个目标平台的名字。
> - **`--release`**：发布构建，也就是打开优化、编出正式发布用的版本。
> - **基准测试（benchmark）**：给程序计时，量出它跑得有多快。**火焰图（flamegraph）**：把程序的时间花在了哪里画成一张图，越宽的地方花的时间越多。**`perf`**：Linux 上的性能分析工具，`perf record` 负责记录，`perf report` 负责查看。
> - **覆盖率（coverage）**：测试一共跑过了你代码的百分之多少。
> - **Miri、Valgrind、sanitizer（消毒器）**：三类安全检查工具，查程序有没有做违规的事、用错内存。Miri 查的是 Rust 代码有没有做出**未定义行为（UB，undefined behavior）**——规矩没有说明“该怎么办”的行为，一旦做出这种事，结果就说不准了；sanitizer 是编译器提供的安全检查功能，程序运行时一旦用错内存（比如越界访问）就会报告；Valgrind 是“外接的检测仪”，程序运行时它在旁边盯着。
> - **依赖（dependency）**：你的项目用到的、别人写好的库。**供应链（supply chain）**：你的程序用到的所有第三方代码，以及它们各自又用到的东西。你的程序要靠很多别人写好的 crate 拼起来，就像餐厅靠各家供应商送食材；检查供应链，就是保证这些“送来的东西”没被人动过手脚。
> - **许可证（license）**：代码作者给使用者定的“使用条款”。
> - **lint（检查项）**：一条条自动检查代码的规则。**Clippy**：Rust 的代码检查员，编译时顺便指出可以改进的地方。
> - **宏（macro）**：会写代码的代码，像印章：编译之前替你盖出一模一样的一段代码。
> - **缓存（cache）**：把编译好的结果存起来，下次直接用，不用重新编译。**缓存命中（cache hit）**：要的结果缓存里已经有，直接拿来用。
> - **环境变量（environment variable）**：操作系统给程序看的一张“设置单”。`RUSTC_WRAPPER=sccache` 的意思是：每次编译都先经过 sccache 这个程序，由它来存取编译结果。
> - **nightly**：Rust 每天发布的试验版本，一些还在试验中的功能只有它才有。命令里的 `cargo +nightly` 就是指定用这个版本。
> - **时灵时不灵的测试（flaky test）**：同样的代码，有时通过、有时失败的测试。
> - **CI（持续集成，Continuous Integration）**：一台替你自动干活的机器。每次你把代码传上去，它就从头编译、测试一遍，再告诉你结果。

下面这块是命令清单。命令后面以 `#` 开头的英文，是它的一句话说明。按原来的分组，这些说明翻成中文是这样的（没写说明的命令就不单独列出来了）：

```bash
# ─── Build Scripts ───
cargo build                          # Compiles build.rs first, then crate
cargo build -vv                      # Verbose — shows build.rs output

# ─── Cross-Compilation ───
rustup target add x86_64-unknown-linux-musl
cargo build --release --target x86_64-unknown-linux-musl
cargo zigbuild --release --target x86_64-unknown-linux-gnu.2.17
cross build --release --target aarch64-unknown-linux-gnu

# ─── Benchmarking ───
cargo bench                          # Run all benchmarks
cargo bench -- parse                 # Run benchmarks matching "parse"
cargo flamegraph -- --args           # Generate flamegraph from binary
perf record -g ./target/release/bin  # Record perf data
perf report                          # View perf data interactively

# ─── Coverage ───
cargo llvm-cov --html                # HTML report
cargo llvm-cov --lcov --output-path lcov.info
cargo llvm-cov --workspace --fail-under-lines 80
cargo tarpaulin --out Html           # Alternative tool

# ─── Safety Verification ───
cargo +nightly miri test             # Run tests under Miri
MIRIFLAGS="-Zmiri-disable-isolation" cargo +nightly miri test
valgrind --leak-check=full ./target/debug/binary
RUSTFLAGS="-Zsanitizer=address" cargo +nightly test -Zbuild-std --target x86_64-unknown-linux-gnu

# ─── Audit & Supply Chain ───
cargo audit                          # Known vulnerability scan
cargo audit --deny warnings          # Fail CI on any advisory
cargo deny check                     # License + advisory + ban + source checks
cargo deny list                      # List all licenses in dep tree
cargo vet                            # Supply chain trust verification
cargo outdated --workspace           # Find outdated dependencies
cargo semver-checks                  # Detect breaking API changes
cargo geiger                         # Count unsafe in dependency tree

# ─── Binary Optimization ───
cargo bloat --release --crates       # Size contribution per crate
cargo bloat --release -n 20          # 20 largest functions
cargo +nightly udeps --workspace     # Find unused dependencies
cargo machete                        # Fast unused dep detection
cargo expand --lib module::name      # See macro expansions
cargo msrv find                      # Discover minimum Rust version
cargo clippy --fix --workspace --allow-dirty  # Auto-fix lint warnings

# ─── Compile-Time Optimization ───
export RUSTC_WRAPPER=sccache         # Shared compilation cache
sccache --show-stats                 # Cache hit statistics
cargo nextest run                    # Faster test runner
cargo nextest run --retries 2        # Retry flaky tests

# ─── Platform Engineering ───
cargo check --target thumbv7em-none-eabihf   # Verify no_std builds
cargo build --target x86_64-pc-windows-gnu   # Cross-compile to Windows
cargo xwin build --target x86_64-pc-windows-msvc  # MSVC ABI cross-compile
cfg!(target_os = "linux")                    # Compile-time cfg (evaluates to bool)

# ─── Release ───
cargo release patch --dry-run        # Preview release
cargo release patch --execute        # Bump, commit, tag, publish
cargo dist plan                      # Preview distribution artifacts
```

- **构建脚本（Build Scripts）**
  - `cargo build`：先编译 `build.rs`，再编译 crate 本身。
  - `cargo build -vv`：详细模式（verbose），会显示 `build.rs` 的输出。
- **交叉编译（Cross-Compilation）**
  - 这一组四条命令都没有附说明。从命令本身能看出来：先添加 `x86_64-unknown-linux-musl` 这个目标平台，再分别给它、给 glibc 2.17、给 ARM64 的 Linux 编译发布版。
- **基准测试（Benchmarking）**
  - `cargo bench`：跑全部基准测试。
  - `cargo bench -- parse`：跑名字里含有“parse”的基准测试。
  - `cargo flamegraph -- --args`：根据可执行文件生成火焰图。
  - `perf record -g ./target/release/bin`：记录性能数据。
  - `perf report`：以交互的方式查看性能数据。
- **覆盖率（Coverage）**
  - `cargo llvm-cov --html`：生成 HTML 报告。
  - `cargo tarpaulin --out Html`：另一个可选的工具。
- **安全性验证（Safety Verification）**
  - `cargo +nightly miri test`：在 Miri 下运行测试。
- **审计与供应链（Audit & Supply Chain）**
  - `cargo audit`：扫描已知的漏洞。
  - `cargo audit --deny warnings`：只要有任何一条安全通告（advisory），就让 CI 失败。
  - `cargo deny check`：检查许可证、安全通告、禁用清单和来源。
  - `cargo deny list`：列出依赖树里所有的许可证。
  - `cargo vet`：验证供应链是否可信。
  - `cargo outdated --workspace`：找出过时的依赖。
  - `cargo semver-checks`：检测破坏兼容性的 API 改动。
  - `cargo geiger`：数一数依赖树里有多少 `unsafe`。
- **可执行文件优化（Binary Optimization）**
  - `cargo bloat --release --crates`：看每个 crate 在体积上占了多少。
  - `cargo bloat --release -n 20`：看最大的 20 个函数。
  - `cargo +nightly udeps --workspace`：找出没用到的依赖。
  - `cargo machete`：快速检测没用到的依赖。
  - `cargo expand --lib module::name`：查看宏展开以后的代码。
  - `cargo msrv find`：找出最低支持的 Rust 版本。
  - `cargo clippy --fix --workspace --allow-dirty`：自动修掉 lint 警告。
- **编译期优化（Compile-Time Optimization）**
  - `export RUSTC_WRAPPER=sccache`：共用的编译缓存。
  - `sccache --show-stats`：缓存命中的统计数字。
  - `cargo nextest run`：更快的测试运行器。
  - `cargo nextest run --retries 2`：自动重试时灵时不灵的测试。
- **平台工程（Platform Engineering）**
  - `cargo check --target thumbv7em-none-eabihf`：验证 `no_std` 程序能编译。
  - `cargo xwin build --target x86_64-pc-windows-msvc`：按 MSVC ABI 交叉编译。
  - `cfg!(target_os = "linux")`：编译期的 cfg 判断（它的结果是一个布尔值，也就是 true 或 false）。
- **发布（Release）**
  - `cargo release patch --dry-run`：预览这次发布会做什么。
  - `cargo release patch --execute`：升版本号、提交、打标签、发布。
  - `cargo dist plan`：预览要分发的构建产物。

### 决策表：什么时候用哪个工具

这张表按“你想做到什么”来查：先在“目标”一栏找到你的情况，中间一栏是该用的工具，最右边一栏是什么时候该用它。

> **📖 名词解释**
> - **可执行文件（binary）**：编译出来的、能直接运行的程序文件。
> - **FFI（外部函数接口，Foreign Function Interface）**：让 Rust 代码调用别的语言（通常是 C）写的函数。**`pkg-config`**：帮你查出系统库装在哪、该加哪些编译参数的工具。**系统库**：已经装在系统里、现成可用的程序库，不用你自己编译，OpenSSL、libpci、systemd 是三个例子。
> - **schema 文件**：描述“数据长什么样”的说明书文件。**Protobuf、gRPC、FlatBuffers**：三种同类用途的技术，都是先写好数据或接口的说明，再据此生成代码。
> - **glibc**：Linux 上最常用的 C 标准库。**RHEL 7、CentOS 7**：两个 Linux 发行版的老版本。**Graviton、Ampere**：两类采用 ARM 芯片的服务器。
> - **部署（deploy）**：把编好的程序送到要运行它的机器上，安装好，让它开始干活。**容器（container）**：一个打包好、隔离开的小环境，里面只装着程序运行要用的东西。
> - **热点（hot spot）**：程序里花时间最多的那几处代码。**性能退步（regression）**：改了代码以后，程序反而比以前慢了、变差了。**性能分析（profiling）**：给程序计时，看时间花在了哪里。
> - **ASan、TSan、LSan**：三个 sanitizer，分别管越界用内存这类错误、数据竞争、内存泄漏。**数据竞争（data race）**：几个线程同时读写同一处数据，又没排好先后，结果就说不准了。**缓冲区溢出（buffer overflow）**：往一块固定大小的内存里写东西写得太多，漫过了边界。**内存泄漏（memory leak）**：占着的内存一直没还回去。**Valgrind memcheck**：Valgrind 里查内存错误的工具。
> - **服务（service）**：一直在后台运行、等着别人来请求的程序。
> - **提交（commit）**：在 git 里把文件正式记进版本记录。**推送（push）**：把这些记录上传到远端的代码仓库。**git 钩子（hook）**：git 在特定时刻自动运行的脚本。
> - **破坏性改动（breaking change）**：库的改动让原来用它的代码编不过了，或者结果变了。**依赖树（dependency tree）**：把依赖之间“谁用了谁”的关系画成的一棵树。
> - **LTO（Link-Time Optimization，链接时优化）**：把各个 crate 拼成一个程序的那一步叫“链接”；开了 LTO，编译器可以在这一步越过 crate 的边界做优化。**`opt-level`（优化等级）**、**`strip`（去掉符号）**：两个编译设置，前者决定优化到什么程度，后者决定要不要去掉文件里“这一段是哪个函数”之类的小标签，让文件变小。
> - **MSRV**：最低支持的 Rust 版本，也就是这个项目保证能在多老的 Rust 上编译通过。
> - **`no_std`**：不带标准库。标准库是 Rust 自带的一大批常用功能；嵌入式这类环境里很多功能用不了，所以干脆不带。**嵌入式（embedded）**：电饭煲、电子表这类小设备，芯片上没有完整的操作系统，很多平常的功能用不了。**UEFI**：电脑开机时最先运行的那套固件，负责检查硬件，再把操作系统启动起来。**WebAssembly（WASM）**：一种通用的程序打包格式，同一份程序可以放到很多不同的环境里运行。
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。**derive**：写一行 `#[derive(Debug)]`，编译器就替你自动写出相应的那段代码；**`macro_rules!`**：Rust 自带的一种写宏的写法。
> - **ABI（二进制接口）**：编译好的机器码之间互相配合要守的规矩。**MSVC**：微软公司的编译工具（Microsoft Visual C++）。**MinGW**：一套开源的工具（编译器 GCC、链接器 `ld` 等），不用微软的工具也能做出 Windows 程序。
> - **模糊测试（fuzz test）**：给程序喂大量乱七八糟的随机输入，看它会不会崩溃。**解析器（parser）**：把一段文字按格式拆开、读懂它的程序。
> - **基于属性的测试（property-based testing）**：不一条一条手写用例，而是写出“不管输入是什么都应该成立的规律”，让工具自动生成大量输入去检验它。**快照测试（snapshot testing）**：把第一次的输出像拍照一样存下来，以后每次都拿新输出和这张“照片”比，一模一样就通过。
> - **模型检查（model checking）**：把并发代码里各种可能的先后顺序挨个演一遍，看有没有哪种会出错。**无锁（lock-free）**：写并发代码时不用锁，改用原子操作来协调；**原子操作**说的是这一步一步到位，中间不会被别的线程插队。
> - **可复现的构建（reproducible build）**：同样的源代码，每次构建出来的程序文件都一模一样。

| 目标 | 工具 | 什么时候用 |
|------|------|-------------|
| 把 git 哈希值 / 构建信息嵌进程序 | `build.rs` | 可执行文件需要能追溯来历 |
| 把 C 代码和 Rust 代码一起编译 | 在 `build.rs` 里用 `cc` crate | 要通过 FFI 调用小的 C 库 |
| 根据 schema 文件生成代码 | `prost-build` / `tonic-build` | 用 Protobuf、gRPC、FlatBuffers 的时候 |
| 链接系统库 | 在 `build.rs` 里用 `pkg-config` | OpenSSL、libpci、systemd |
| 静态的 Linux 可执行文件 | `--target x86_64-unknown-linux-musl` | 部署到容器 / 云端 |
| 要在老版本的 glibc 上运行 | `cargo-zigbuild` | 需要兼容 RHEL 7、CentOS 7 |
| 给 ARM 服务器编可执行文件 | `cross` 或 `cargo-zigbuild` | 部署到 Graviton / Ampere 服务器 |
| 用统计方法做的基准测试 | Criterion.rs | 检测性能退步 |
| 快速查一查性能 | Divan | 开发时做性能分析 |
| 找出热点 | `cargo flamegraph` / `perf` | 在基准测试找出慢的代码之后 |
| 行覆盖率 / 分支覆盖率 | `cargo-llvm-cov` | CI 里的覆盖率关卡、找出覆盖缺口 |
| 快速查一查覆盖率 | `cargo-tarpaulin` | 在本地开发时 |
| 检测 Rust 里的未定义行为（UB） | Miri | 纯 Rust 的 `unsafe` 代码 |
| C FFI 的内存安全 | Valgrind memcheck | Rust 和 C 混用的代码库 |
| 检测数据竞争 | TSan 或 Miri | 带并发的 `unsafe` 代码 |
| 检测缓冲区溢出 | ASan | `unsafe` 里的指针运算 |
| 检测内存泄漏 | Valgrind 或 LSan | 长时间运行的服务 |
| 本地的 CI 替代品 | `cargo-make` | 把开发者的工作流程自动化 |
| 提交之前的检查 | `cargo-husky` 或 git 钩子（git hooks） | 在推送之前就抓住问题 |
| 自动发布 | `cargo-release` + `cargo-dist` | 版本管理 + 分发 |
| 审计依赖 | `cargo-audit` / `cargo-deny` | 供应链安全 |
| 许可证合规 | `cargo-deny`（licenses） | 商业 / 企业项目 |
| 供应链信任 | `cargo-vet` | 安全要求很高的环境 |
| 找出过时的依赖 | `cargo-outdated` | 按计划定期维护 |
| 检测破坏性改动 | `cargo-semver-checks` | 发布库 crate 的时候 |
| 分析依赖树 | `cargo tree --duplicates` | 给依赖图去重、瘦身 |
| 分析可执行文件的体积 | `cargo-bloat` | 部署环境对体积有硬性限制 |
| 找出没用到的依赖 | `cargo-udeps` / `cargo-machete` | 压缩编译时间和体积 |
| 调 LTO | `lto = true` 或 `"thin"` | 优化正式发布的可执行文件 |
| 以体积为先的可执行文件 | `opt-level = "z"` + `strip = true` | 嵌入式 / WASM / 容器 |
| 审计 `unsafe` 的使用情况 | `cargo-geiger` | 落实安全策略 |
| 调试宏 | `cargo-expand` | 调试 derive / macro_rules |
| 让链接更快 | `mold` 链接器 | 开发时“改代码、编译、看结果”的循环 |
| 编译缓存 | `sccache` | 加快 CI 和本地的构建 |
| 让测试更快 | `cargo-nextest` | 加快 CI 和本地的测试 |
| 遵守 MSRV | `cargo-msrv` | 发布库的时候 |
| `no_std` 库 | `#![no_std]` + `default-features = false` | 嵌入式、UEFI、WASM |
| 交叉编译到 Windows | `cargo-xwin` / MinGW | 从 Linux → Windows 的构建 |
| 平台抽象 | `#[cfg]` + trait 模式 | 要在多个操作系统上运行的代码库 |
| 调用 Windows API | `windows-sys` / `windows` crate | 用 Windows 原生的功能 |
| 端到端计时 | `hyperfine` | 给整个可执行文件做基准测试、比较改动前后 |
| 基于属性的测试 | `proptest` | 发现边界情况、检验解析器够不够结实 |
| 快照测试 | `insta` | 验证大段有固定结构的输出 |
| 覆盖率引导的模糊测试 | `cargo-fuzz` | 找出解析器里的崩溃 |
| 并发模型检查 | `loom` | 无锁数据结构、原子操作的先后顺序 |
| 测试功能开关（feature）的各种组合 | `cargo-hack` | 带多个 `#[cfg]` 功能开关的 crate |
| 快速的 UB 检查（速度接近原生） | `cargo-careful` | CI 的安全关卡，比 Miri 轻 |
| 一保存就自动重新编译 | `cargo-watch` | 开发时“改代码、编译、看结果”的循环，反馈及时 |
| 工作区的文档 | `cargo doc` + rustdoc | 查 API、带新人上手、在 CI 里检查文档链接 |
| 可复现的构建 | `--locked` + `SOURCE_DATE_EPOCH` | 验证发布版本的完整性 |
| 调好 CI 的缓存 | `Swatinem/rust-cache@v2` | 缩短构建时间（从没有缓存 → 用上缓存） |
| 工作区的 lint 策略 | `Cargo.toml` 里的 `[workspace.lints]` | 让所有 crate 用同一套 Clippy / 编译器 lint |
| 自动修掉 lint 警告 | `cargo clippy --fix` | 自动清理无关紧要的小问题 |

### 延伸阅读

下面按主题列出可以继续读的资料。

> **📖 名词解释**
> - **条件编译（conditional compilation）**：给代码贴上“条件标签”，条件成立的那几段才编译。
> - **Rustdoc**：Rust 自带的做文档的工具，把文档注释收在一起，做成能直接看的网页。
> - **Rust 语言参考（Rust Reference）**：讲 Rust 语法和规则细节的官方文档。
> - **代码生成选项（Codegen Options）**：rustc 里管“怎么把代码变成机器码”的一组开关，LTO 就是其中之一。
> - **剖析引导的优化（Profile-Guided Optimization，PGO）**：先记录程序平时怎么跑，再让编译器照着这份记录来优化。

| 主题 | 资源 |
|-------|----------|
| Cargo 的构建脚本 | [Cargo 手册 —— 构建脚本](https://doc.rust-lang.org/cargo/reference/build-scripts.html) |
| 交叉编译 | [Rust 交叉编译](https://rust-lang.github.io/rustup/cross-compilation.html) |
| `cross` 工具 | [cross-rs/cross](https://github.com/cross-rs/cross)（代码仓库） |
| `cargo-zigbuild` | [cargo-zigbuild 文档](https://github.com/rust-cross/cargo-zigbuild) |
| Criterion.rs | [Criterion 使用指南](https://bheisler.github.io/criterion.rs/book/) |
| Divan | [Divan 文档](https://github.com/nvzqz/divan) |
| `cargo-llvm-cov` | [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov)（代码仓库） |
| `cargo-tarpaulin` | [tarpaulin 文档](https://github.com/xd009642/tarpaulin) |
| Miri | [Miri 的 GitHub 仓库](https://github.com/rust-lang/miri) |
| 在 Rust 里用 sanitizer | [rustc 的 sanitizer 文档](https://doc.rust-lang.org/nightly/unstable-book/compiler-flags/sanitizer.html) |
| `cargo-make` | [cargo-make 手册](https://sagiegurari.github.io/cargo-make/) |
| `cargo-release` | [cargo-release 文档](https://github.com/crate-ci/cargo-release) |
| `cargo-dist` | [cargo-dist 文档](https://axodotdev.github.io/cargo-dist/book/) |
| 剖析引导的优化（PGO） | [Rust 的 PGO 指南](https://doc.rust-lang.org/rustc/profile-guided-optimization.html) |
| 火焰图 | [cargo-flamegraph](https://github.com/flamegraph-rs/flamegraph)（代码仓库） |
| `cargo-deny` | [cargo-deny 文档](https://embarkstudios.github.io/cargo-deny/) |
| `cargo-vet` | [cargo-vet 文档](https://mozilla.github.io/cargo-vet/) |
| `cargo-audit` | [cargo-audit](https://github.com/rustsec/rustsec/tree/main/cargo-audit)（代码仓库） |
| `cargo-bloat` | [cargo-bloat](https://github.com/RazrFalcon/cargo-bloat)（代码仓库） |
| `cargo-udeps` | [cargo-udeps](https://github.com/est31/cargo-udeps)（代码仓库） |
| `cargo-geiger` | [cargo-geiger](https://github.com/geiger-rs/cargo-geiger)（代码仓库） |
| `cargo-semver-checks` | [cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks)（代码仓库） |
| `cargo-nextest` | [nextest 文档](https://nexte.st/) |
| `sccache` | [sccache](https://github.com/mozilla/sccache)（代码仓库） |
| `mold` 链接器 | [mold](https://github.com/rui314/mold)（代码仓库） |
| `cargo-msrv` | [cargo-msrv](https://github.com/foresterre/cargo-msrv)（代码仓库） |
| LTO | [rustc 的代码生成选项（Codegen Options）](https://doc.rust-lang.org/rustc/codegen-options/index.html) |
| Cargo 的 profile | [Cargo 手册 —— profile](https://doc.rust-lang.org/cargo/reference/profiles.html) |
| `no_std` | [Rust 嵌入式手册](https://docs.rust-embedded.org/book/) |
| `windows-sys` crate | [windows-rs](https://github.com/microsoft/windows-rs)（代码仓库） |
| `cargo-xwin` | [cargo-xwin 文档](https://github.com/rust-cross/cargo-xwin) |
| `cargo-hack` | [cargo-hack](https://github.com/taiki-e/cargo-hack)（代码仓库） |
| `cargo-careful` | [cargo-careful](https://github.com/RalfJung/cargo-careful)（代码仓库） |
| `cargo-watch` | [cargo-watch](https://github.com/watchexec/cargo-watch)（代码仓库） |
| Rust 的 CI 缓存 | [Swatinem/rust-cache](https://github.com/Swatinem/rust-cache)（代码仓库） |
| Rustdoc 手册 | [Rustdoc 手册](https://doc.rust-lang.org/rustdoc/) |
| 条件编译 | [Rust 语言参考 —— cfg](https://doc.rust-lang.org/reference/conditional-compilation.html) |
| 嵌入式 Rust | [Awesome Embedded Rust](https://github.com/rust-embedded/awesome-embedded-rust)（精选的嵌入式 Rust 资源清单） |
| `hyperfine` | [hyperfine](https://github.com/sharkdp/hyperfine)（代码仓库） |
| `proptest` | [proptest](https://github.com/proptest-rs/proptest)（代码仓库） |
| `insta` | [insta 快照测试](https://insta.rs/) |
| `cargo-fuzz` | [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz)（代码仓库） |
| `loom` | [loom 并发测试](https://github.com/tokio-rs/loom) |

---

*这是一份配套的参考资料，和《Rust Patterns》（Rust 模式）、《Type-Driven Correctness》（Rust 类型驱动的正确性）配套使用。*

*1.3 版 —— 为了内容更完整，新增了 cargo-hack、cargo-careful、cargo-watch、cargo doc、可复现的构建、CI 缓存策略、综合大练习（capstone exercise），以及各章的依赖关系图。*
