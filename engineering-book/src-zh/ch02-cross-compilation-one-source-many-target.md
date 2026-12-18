# 交叉编译 —— 一份源码，多个目标平台 🟡

> **你将学到什么：**
> - Rust 的目标三元组（target triple）是什么，怎样用 `rustup` 添加它
> - 怎样构建静态的 musl 程序，用来部署到容器和云端
> - 怎样用原生工具链、`cross` 和 `cargo-zigbuild` 交叉编译到 ARM（aarch64）
> - 怎样给“多种 CPU 架构”的 CI 搭一套 GitHub Actions 矩阵构建
>
> **另请参阅：** [第 1 章 — 构建脚本](ch01-build-scripts-buildrs-in-depth.md) —— 交叉编译时 `build.rs` 是在主机（HOST）上运行的 · [第 7 章 — 发布配置](ch07-release-profiles-and-binary-size.md) —— 交叉编译出的发布版程序，LTO 和 strip 该怎么设 · [第 10 章 — Windows](ch10-windows-and-conditional-compilation.md) —— Windows 上的交叉编译和 `no_std` 目标

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **编译器（compiler）**：把人写的源代码翻译成 CPU 能直接执行的指令的程序。Rust 的编译器叫 `rustc`。
> - **主机（host）**：你用来编译的那台机器。
> - **目标（target）**：编出来的程序将来要运行的那种机器，也就是“哪种 CPU 加哪种操作系统”，也叫目标平台。
> - **目标三元组（target triple）**：给目标起的名字，长这样：`x86_64-unknown-linux-gnu`。
> - **工具链（toolchain）**：编译要用的一整套工具：编译器、链接器、标准库等等。
> - **链接器（linker）**：把编译出来的各块零件拼成一个可执行文件的程序。
> - **二进制文件（binary）**：也就是可执行文件，能直接运行的程序文件。

先打个比方。

> **💡 生活比喻**
> 把编译想成工厂生产电器。源代码是设计图：同一张图纸，产品却可能卖到好几个规格不同的国家。主机（host）就是开工的这家工厂，也就是你手头的电脑；目标（target）是产品要去的地方，那里的插座和法规都跟你这儿不一样。在你这边的工厂里，造出一台“运到那边就能直接插上用”的电器，这就是交叉编译。
>
> 对应到程序里：设计图是源代码；工厂是主机；产品要去的国家是目标；生产线是编译器 `rustc`，它本来就懂各个国家的规格；最后把零件拼成整机的总装工序，是链接器（linker）。

交叉编译的意思是：在一台机器（**主机**）上编出一个可执行文件，让它在另一种机器（**目标**）上运行。主机可能是你的 x86_64 笔记本；目标可能是一台 ARM 服务器、一个以 musl 为基础库的容器，甚至是一台 Windows 机器。Rust 让这件事出奇地可行，因为 `rustc` 本来就是一个交叉编译器（cross-compiler）——它只差两样东西：合适的目标库，和一个配套的链接器。

> **📖 名词解释**
> - **CPU 架构（arch，architecture）**：CPU 认得哪一套指令，可以想成 CPU 的“方言”。`x86_64` 是普通电脑上常见的那种 CPU；ARM 是另一大家族，手机和越来越多的服务器用它。
> - **交叉编译器（cross-compiler）**：在你这台机器上运行，却能编出给另一种机器用的程序的编译器。
> - **目标库**：给目标平台预先编好的标准库等零件，拼出完整的程序要用到它们。
> - **容器（container）**：一个打包好、隔离开的小环境，里面只装着程序运行要用的东西。Docker 是最常见的容器工具，后面会讲。
> - **musl**：Linux 上一套轻量级的 C 标准库（C 标准库是什么，下一节就讲）。

### 目标三元组：这个名字里写了什么

Rust 的每一个编译目标，都用一个**目标三元组**（target triple）来命名。名字里虽然叫“三元”（三段），可它实际上常常有四段：

```text
<arch>-<vendor>-<os>-<env>

Examples:
  x86_64  - unknown - linux  - gnu      ← standard Linux (glibc)
  x86_64  - unknown - linux  - musl     ← static Linux (musl libc)
  aarch64 - unknown - linux  - gnu      ← ARM 64-bit Linux
  x86_64  - pc      - windows- msvc     ← Windows with MSVC
  aarch64 - apple   - darwin             ← macOS on Apple Silicon
  x86_64  - unknown - none              ← bare metal (no OS)
```

这四段依次是：`arch`（CPU 架构）、`vendor`（厂商）、`os`（操作系统）、`env`（环境，主要指用哪套 C 标准库）。代码块里的英文注释，翻成中文是：

- `x86_64-unknown-linux-gnu`：标准 Linux，用 glibc
- `x86_64-unknown-linux-musl`：静态 Linux，用 musl libc
- `aarch64-unknown-linux-gnu`：ARM 64 位 Linux
- `x86_64-pc-windows-msvc`：Windows，用 MSVC
- `aarch64-apple-darwin`：Apple Silicon 上的 macOS
- `x86_64-unknown-none`：裸机（没有操作系统）

> **📖 名词解释**
> - **C 标准库（libc）**：操作系统提供给程序的一套基础工具，读写文件、联网、申请内存这些最底下的活都要靠它。它是用 C 语言写的库，所以也叫 libc。
> - **glibc**：Linux 上最常用的 C 标准库。
> - **musl**：另一套 C 标准库，个头小，适合做静态链接的程序（静态是什么，后面细讲）。
> - **MSVC**：微软公司的编译工具（Microsoft Visual C++），Windows 上常用它。
> - **darwin**：macOS 底下那套核心系统的名字，所以苹果电脑的目标里写着 `darwin`。
> - **Apple Silicon**：苹果公司自己设计的 ARM 芯片。
> - **裸机（bare metal）**：设备上没有操作系统，程序直接跑在硬件上。
> - **`unknown`、`pc`、`apple`**：厂商一栏的写法，`unknown` 就是“没写明是谁家的”。

列出所有可用的目标：

```bash
# Show all targets rustc can compile to (~250 targets)
rustc --print target-list | wc -l

# Show installed targets on your system
rustup target list --installed

# Show current default target
rustc -vV | grep host
```

三条命令依次是：把 `rustc` 能编译的所有目标列出来，数一数一共有多少个（大约 250 个）；看看你的系统上已经装了哪些目标；显示当前的默认目标。

> **📖 名词解释**
> - **`rustup`**：Rust 的工具管理员，帮你安装、更新、切换 Rust 的工具链。
> - **`sudo`**：以管理员身份运行一条命令。
> - **`apt`、`dnf`**：Linux 的“软件管家”，`sudo apt install 某某` 的意思就是“用管理员身份安装某某”。
> - **Linux 发行版（distribution，简称 distro）**：在同一个 Linux 内核的基础上做出来的不同“版本”，比如 Ubuntu、Debian、Fedora、CentOS。
> - **GCC**：一个很常用的 C 编译器（GNU Compiler Collection），命令名叫 `gcc`。

### 用 rustup 安装工具链

下面几条命令，是用 `rustup` 把目标装上，然后开始交叉编译：

```bash
# Add target libraries (Rust std for that target)
rustup target add x86_64-unknown-linux-musl
rustup target add aarch64-unknown-linux-gnu

# Now you can cross-compile:
cargo build --target x86_64-unknown-linux-musl
cargo build --target aarch64-unknown-linux-gnu  # needs a linker — see below
```

两行 `rustup target add` 是给目标添加“目标库”，也就是那个目标用的 Rust 标准库。装好以后就能交叉编译了。第二条 `cargo build` 后面的提示是说：它还需要一个链接器，见下文。

**`rustup target add` 给你的是什么**：那个目标预先编译好的 `std`、`core` 和 `alloc` 三个库（它们都是 Rust 标准库的一部分：`std` 是平时用的那套；`core` 是不依赖操作系统的核心部分；`alloc` 管申请内存）。它**不会**给你 C 语言的链接器，也不会给你 C 标准库。那些需要 C 工具链的目标（大多数 `gnu` 目标都是这样），你得自己另外装一套：

```bash
# Ubuntu/Debian — install the cross-linker for aarch64
sudo apt install gcc-aarch64-linux-gnu

# Ubuntu/Debian — install musl toolchain for static builds
sudo apt install musl-tools

# Fedora
sudo dnf install gcc-aarch64-linux-gnu
```

这是在三种 Linux 系统上安装 C 工具链的命令：Ubuntu 和 Debian 用 `apt`，Fedora 用 `dnf`。要装的东西有两样：给 aarch64 用的交叉链接器 `gcc-aarch64-linux-gnu`，和做静态构建要用的 musl 工具链 `musl-tools`。交叉链接器，就是能在你的机器上运行、却专门给另一种机器拼程序的链接器。

### `.cargo/config.toml`：给每个目标单独配置

每次敲命令都要带一遍 `--target`，太麻烦。不如把默认设置写进 `.cargo/config.toml`，放在项目根目录或者你的用户主目录里。这个文件像贴在墙上的《工作须知》：Cargo 每次开工前先读它，照上面的规矩办事。

```toml
# .cargo/config.toml

# Default target for this project (optional — omit to keep native default)
# [build]
# target = "x86_64-unknown-linux-musl"

# Linker for aarch64 cross-compilation
[target.aarch64-unknown-linux-gnu]
linker = "aarch64-linux-gnu-gcc"
rustflags = ["-C", "target-feature=+crc"]

# Linker for musl static builds (usually just the system gcc works)
[target.x86_64-unknown-linux-musl]
linker = "musl-gcc"
rustflags = ["-C", "target-feature=+crc,+aes"]

# ARM 32-bit (Raspberry Pi, embedded)
[target.armv7-unknown-linux-gnueabihf]
linker = "arm-linux-gnueabihf-gcc"

# Environment variables for all targets
[env]
# Example: set a custom sysroot
# SYSROOT = "/opt/cross/sysroot"
```

这份文件逐段看（代码块里的注释是英文，这里翻成中文）：

- 开头注释掉的 `[build]` 那几行，是“本项目的默认目标”的写法，可写可不写；不写就保持本机的默认目标。
- `[target.aarch64-unknown-linux-gnu]`：给 aarch64 目标做交叉编译用的链接器是 `aarch64-linux-gnu-gcc`；`rustflags` 是额外交给编译器的参数，这里打开的是 CPU 的 `crc` 指令功能。
- `[target.x86_64-unknown-linux-musl]`：musl 静态构建用的链接器是 `musl-gcc`（一般系统自带的 `gcc` 就能用）；这里打开的是 `crc` 和 `aes`。
- `[target.armv7-unknown-linux-gnueabihf]`：32 位 ARM（树莓派、嵌入式设备）。
- `[env]`：对所有目标都生效的环境变量。例子里那行（注释掉了）演示的是设置一个自定义的 sysroot。

> **📖 名词解释**
> - **`rustflags`**：额外交给 `rustc` 的参数。`target-feature=+crc` 里的加号表示“打开 `crc` 这个功能”；`crc`、`aes` 都是某些 CPU 才带的专用指令。
> - **sysroot**：目标平台的“基础零件仓”：那个平台的系统库等基础零件都放在这里，交叉编译时让编译器和链接器到这里来找。
> - **环境变量（environment variable）**：操作系统替你记着的一些“名字 = 值”，程序运行时可以来查。
> - **用户主目录**：登录后属于你自己的那个个人文件夹，命令里常写成 `~`。

**Cargo 找配置文件的顺序**（谁先被找到就听谁的）：
1. `<project>/.cargo/config.toml`
2. `<project>/../.cargo/config.toml`（往上一级一级地找）
3. `$CARGO_HOME/config.toml`（通常是 `~/.cargo/config.toml`）

### 用 musl 做出静态程序

先打个比方。

> **💡 生活比喻**
> 出门旅行有两种收拾行李的办法。**动态链接**是轻装出门：衣服、充电器到了当地再借，包很轻；可万一当地没有和你配套的那种，你就抓瞎了。**静态链接**是把要用的东西全塞进行李箱：包大一些、重一些，可是走到哪儿都不用求人。
>
> 对应到程序里：在当地借来的充电器，是目标机器上的 C 标准库（glibc）；程序启动时去“借”它，叫动态链接；用 musl 把标准库整个打进程序里，叫静态链接。“充电器型号对不上”，就是 glibc 的版本对不上。

> **📖 名词解释**
> - **部署（deploy）**：把编好的程序送到要运行它的机器上，安装好，让它开始干活。
> - **Docker 镜像（image）**：做一个容器用的“模板”，里面装好了某个环境需要的所有东西。Alpine 是一个特别小的 Linux 镜像；scratch 是里面什么都没有的空白镜像。
> - **`--release`**：发布构建，也就是打开优化、编出正式发布用的版本。
> - **`file`**：一条命令，告诉你“这是个什么文件”。
> - **`ldd`**：一条命令，列出“这个程序运行时要借用哪些库”。

要把程序部署到极简的容器里（Alpine 镜像，或者叫作 scratch 的“空白” Docker 镜像），或者放到你管不了 glibc 版本的系统上，就用 musl 来构建：

```bash
# Install musl target
rustup target add x86_64-unknown-linux-musl
sudo apt install musl-tools  # provides musl-gcc

# Build a fully static binary
cargo build --release --target x86_64-unknown-linux-musl

# Verify it's static
file target/x86_64-unknown-linux-musl/release/diag_tool
# → ELF 64-bit LSB executable, x86-64, statically linked

ldd target/x86_64-unknown-linux-musl/release/diag_tool
# → not a dynamic executable
```

这四步是：装上 musl 目标；安装 `musl-tools`（它提供 `musl-gcc`）；构建出一个完全静态的程序；最后检验它确实是静态的。`file` 那行的输出里有 `statically linked`（静态链接）；`ldd` 那行的输出是 `not a dynamic executable`（不是动态程序）。ELF 是 Linux 上可执行文件常用的格式。

**静态和动态，各有什么代价：**

| 方面 | glibc（动态） | musl（静态） |
|--------|-----------------|---------------|
| 程序大小 | 更小（库是大家共用的） | 更大（大约增加 5-15 MB） |
| 可移植性 | 要求对方的 glibc 版本对得上 | 在任何 Linux 上都能运行 |
| DNS 解析 | 完整支持 `nsswitch` | 只有基础的解析器（不支持 mDNS） |
| 部署 | 需要 sysroot 或容器 | 单个文件，没有依赖 |
| 性能 | `malloc` 略快一点 | `malloc` 略慢一点 |
| `dlopen()` 支持 | 支持 | 不支持 |

> **📖 名词解释**
> - **DNS 解析**：把网址的名字查成电脑用的数字地址，像查电话本。
> - **`nsswitch`**：Linux 上的一张设置表，规定“名字该去哪里查”：先看本机文件，还是先问网上的服务器。
> - **mDNS**：一种不用专门服务器、在局域网里互相查名字的办法。
> - **`malloc`**：C 标准库里申请内存的函数。程序运行时经常要调用它，所以它快不快有影响。
> - **`dlopen()`**：程序运行到一半时，临时再加载一个库。
> - **依赖（deps）**：程序运行时要借用的、别人写好的库。

> **对这个项目来说**：要把程序部署到五花八门的服务器上，又保证不了那边是什么版本的操作系统，静态的 musl 构建是最合适的。“一个文件就是一个程序”的部署方式，让“在我电脑上明明能用”这类问题消失。

### 交叉编译到 ARM（aarch64）

数据中心里，ARM 服务器（AWS Graviton、Ampere Altra、Grace 这些芯片）越来越常见。下面是在 x86_64 主机上，为 aarch64 目标做交叉编译：

```bash
# Step 1: Install target + cross-linker
rustup target add aarch64-unknown-linux-gnu
sudo apt install gcc-aarch64-linux-gnu

# Step 2: Configure linker in .cargo/config.toml (see above)

# Step 3: Build
cargo build --release --target aarch64-unknown-linux-gnu

# Step 4: Verify the binary
file target/aarch64-unknown-linux-gnu/release/diag_tool
# → ELF 64-bit LSB executable, ARM aarch64
```

四步是：装上目标，再装交叉链接器；在 `.cargo/config.toml` 里配置链接器（见上文）；构建；检查编出来的程序，`file` 会报告它是 ELF 64 位可执行文件，ARM aarch64。

**要在目标架构上运行测试**，需要下面两样中的一样：
- 一台真正的 ARM 机器
- QEMU 的用户态模拟

> **📖 名词解释**
> - **QEMU**：一个模拟器。它能让你的 x86_64 电脑“假装”成另一台机器，把 ARM 程序的指令一条一条翻译成 x86_64 能执行的指令。
> - **用户态模拟（user-mode emulation）**：只模拟一个程序运行需要的那部分环境，不模拟整台电脑，所以比较轻便。

```bash
# Install QEMU user-mode (runs ARM binaries on x86_64)
sudo apt install qemu-user qemu-user-static binfmt-support

# Now cargo test can run cross-compiled tests through QEMU
cargo test --target aarch64-unknown-linux-gnu
# (Slow — each test binary is emulated. Use for CI validation, not daily dev.)
```

装上这三个包以后，`cargo test` 就能通过 QEMU 跑交叉编译出来的测试了。括号里是提醒：这很慢，因为每个测试程序都是被模拟着运行的。适合在 CI 里做验证，不适合日常开发。

在 `.cargo/config.toml` 里，把 QEMU 设成测试的运行器（runner）：

```toml
[target.aarch64-unknown-linux-gnu]
linker = "aarch64-linux-gnu-gcc"
runner = "qemu-aarch64-static -L /usr/aarch64-linux-gnu"
```

### `cross` 工具：用 Docker 做交叉编译

> **💡 生活比喻**
> 自己动手装交叉编译的工具，像为了做一道外国菜，专门跑一趟买齐一整套专用厨具。`cross` 的办法是“共享厨房”：别人早把厨房布置好了，锅碗瓢盆一应俱全，你只要带着自己的食材进去，做完菜端走就行，自己家里什么都不用添置。
>
> 对应到程序里：共享厨房是 Docker 容器；布置好的厨具是预先配置好的 Docker 镜像，里面装着某个目标要用的整套工具；你的食材是源代码；端出来的菜，放在你平时的 `target/` 目录里。

> **📖 名词解释**
> - **Docker / 容器**：Docker 是最常见的容器工具。容器像一个隔离的小房间，里面装好了程序要用的所有东西，在你电脑上单独运行，不会弄乱你电脑本身。Podman 是它的一个同类工具，用法相近。
> - **CI（持续集成，Continuous Integration）**：每次你提交代码，就让另一台电脑自动把它编译一遍、跑一遍测试，看有没有弄坏东西。

[`cross`](https://github.com/cross-rs/cross) 这个工具用预先配置好的 Docker 镜像，给你一种“零配置”的交叉编译体验：

```bash
# Install cross (from crates.io — stable releases)
cargo install cross
# Or from git for latest features (less stable):
# cargo install cross --git https://github.com/cross-rs/cross

# Cross-compile — no toolchain setup needed!
cross build --release --target aarch64-unknown-linux-gnu
cross build --release --target x86_64-unknown-linux-musl
cross build --release --target armv7-unknown-linux-gnueabihf

# Cross-test — QEMU included in the Docker image
cross test --target aarch64-unknown-linux-gnu
```

装好 `cross` 以后，就能交叉编译了，完全不用自己配置工具链。`cross test` 还能跑测试，因为 QEMU 已经装在 Docker 镜像里了。注释里还说了另一种装法：从 git 安装，能拿到最新的功能，但没那么稳定。

**它是怎么工作的**：`cross` 顶替 `cargo` 来干活，把构建放进一个 Docker 容器里进行，那个容器里已经预先装好了正确的交叉编译工具链。你的源代码会被“挂载”进容器，编出来的东西照样放进你平常的 `target/` 目录。

挂载（mount）的意思是：把你电脑上的一个文件夹接到容器里，让容器里面也能看到、用到它。

**用 `Cross.toml` 定制 Docker 镜像**：

```toml
# Cross.toml
[target.aarch64-unknown-linux-gnu]
# Use a custom Docker image with extra system libraries
image = "my-registry/cross-aarch64:latest"

# Pre-install system packages
pre-build = [
    "dpkg --add-architecture arm64",
    "apt-get update && apt-get install -y libpci-dev:arm64"
]

[target.aarch64-unknown-linux-gnu.env]
# Pass environment variables into the container
passthrough = ["CI", "GITHUB_TOKEN"]
```

这份配置的意思是：给 aarch64 目标换用一个自定义的 Docker 镜像（里面多带了些系统库）；`pre-build` 是开始构建前先执行的安装命令；`passthrough` 列出要从你的电脑“透传”进容器的环境变量，这里是 `CI` 和 `GITHUB_TOKEN`。

`cross` 离不开 Docker（或 Podman），好处是你再也不用手动安装交叉编译器、sysroot 和 QEMU。CI 里推荐用这个办法。

### 用 Zig 当交叉编译的链接器

[Zig](https://ziglang.org/) 是一门编程语言。它的安装包一次下载只有大约 40 MB，里面却打包了一个 C 编译器，还有约 40 种目标用的交叉编译 sysroot。这让它成了一个特别方便的 Rust 交叉链接器：

```bash
# Install Zig (single binary, no package manager needed)
# Download from https://ziglang.org/download/
# Or via package manager:
sudo snap install zig --classic --beta  # Ubuntu
brew install zig                          # macOS

# Install cargo-zigbuild
cargo install cargo-zigbuild
```

安装 Zig：它就是单个程序文件，不需要包管理器，从官网下载就行；也可以用包管理器装，Ubuntu 用 `snap`，macOS 用 `brew`。然后安装 `cargo-zigbuild`。

**为什么选 Zig？** 它最关键的好处是**能指定 glibc 版本（glibc version targeting）**。Zig 允许你写明程序要按哪个版本的 glibc 来链接，这样编出来的程序就能在比较旧的 Linux 发行版上运行：

```bash
# Build for glibc 2.17 (CentOS 7 / RHEL 7 compatibility)
cargo zigbuild --release --target x86_64-unknown-linux-gnu.2.17

# Build for aarch64 with glibc 2.28 (Ubuntu 18.04+)
cargo zigbuild --release --target aarch64-unknown-linux-gnu.2.28

# Build for musl (fully static)
cargo zigbuild --release --target x86_64-unknown-linux-musl
```

三条命令分别是：按 glibc 2.17 构建（兼容 CentOS 7 / RHEL 7）；给 aarch64 按 glibc 2.28 构建（Ubuntu 18.04 及以后）；按 musl 构建（完全静态）。

目标名字后面的 `.2.17` 后缀，是 Zig 加的扩展写法——它告诉 Zig 的链接器：“用 glibc 2.17 的符号版本。”这样编出来的程序在 CentOS 7 和更新的系统上都能运行。不用 Docker，不用自己管理 sysroot，也不用安装交叉编译器。

> **📖 名词解释**
> - **符号（symbol）**：库里的函数对外挂的“名牌”，程序靠名牌找到要调用的函数。
> - **符号版本（symbol version）**：glibc 给函数的名牌打上了“从哪个版本开始才有”的标记。按 2.17 的版本链接，程序就只用 glibc 2.17 里已经有的那些函数。

**三种办法的比较：手动配置、`cross`、`cargo-zigbuild`：**

| 功能 | 手动配置 | `cross` | `cargo-zigbuild` |
|---------|--------|-------|----------------|
| 安装配置的工作量 | 大（每个目标都要装一套工具链） | 小（要有 Docker） | 小（就一个程序文件） |
| 需要 Docker 吗 | 不需要 | 需要 | 不需要 |
| 能指定 glibc 版本吗 | 不能（用的是主机的 glibc） | 不能（用的是容器里的 glibc） | 能（指定到具体版本） |
| 运行测试 | 需要 QEMU | 已经包含 | 需要 QEMU |
| macOS → Linux | 困难 | 容易 | 容易 |
| Linux → macOS | 非常困难 | 不支持 | 有限 |
| 程序大小的额外开销 | 没有 | 没有 | 没有 |

### CI 流水线：GitHub Actions 矩阵

> **📖 名词解释**
> - **流水线（pipeline）**：从“拿到代码”到“编出程序、测完”的一串自动步骤，像工厂流水线一样一步一步往下走。
> - **GitHub Actions**：GitHub 网站自带的 CI 服务。你把“要做哪些步骤”写成一个文件放进代码仓库，它就照着做。
> - **工作流程（workflow）**：那个文件里写的一整套自动步骤。
> - **YAML**：一种写配置文件的格式，靠缩进表示“谁归谁管”。
> - **矩阵（matrix）**：同一套步骤，换几个参数各跑一遍。好比同一张考卷，给三个班各印一份。
> - **构建产物（artifact）**：CI 编出来的东西，比如一个可执行文件，先保存起来让人下载。

下面是一份达到正式项目水准的 CI 工作流程，它会为多种目标构建：

```yaml
# .github/workflows/cross-build.yml
name: Cross-Platform Build

on: [push, pull_request]

env:
  CARGO_TERM_COLOR: always

jobs:
  build:
    strategy:
      matrix:
        include:
          - target: x86_64-unknown-linux-gnu
            os: ubuntu-latest
            name: linux-x86_64
          - target: x86_64-unknown-linux-musl
            os: ubuntu-latest
            name: linux-x86_64-static
          - target: aarch64-unknown-linux-gnu
            os: ubuntu-latest
            name: linux-aarch64
            use_cross: true
          - target: x86_64-pc-windows-msvc
            os: windows-latest
            name: windows-x86_64

    runs-on: ${{ matrix.os }}
    name: Build (${{ matrix.name }})

    steps:
      - uses: actions/checkout@v4

      - uses: dtolnay/rust-toolchain@stable
        with:
          targets: ${{ matrix.target }}

      - name: Install musl tools
        if: matrix.target == 'x86_64-unknown-linux-musl'
        run: sudo apt-get install -y musl-tools

      - name: Install cross
        if: matrix.use_cross
        run: cargo install cross

      - name: Build (native)
        if: "!matrix.use_cross"
        run: cargo build --release --target ${{ matrix.target }}

      - name: Build (cross)
        if: matrix.use_cross
        run: cross build --release --target ${{ matrix.target }}

      - name: Run tests
        if: "!matrix.use_cross"
        run: cargo test --target ${{ matrix.target }}

      - name: Upload artifact
        uses: actions/upload-artifact@v4
        with:
          name: diag_tool-${{ matrix.name }}
          path: target/${{ matrix.target }}/release/diag_tool*
```

这份文件讲了什么（代码块里的说明是英文，这里逐项翻成中文）：

- `name` 是这套流程的名字：跨平台构建。`on: [push, pull_request]` 是触发时机：有人推送代码（push），或者有人提交拉取请求（pull request，一种“请把我的改动合并进来”的请求）时。
- `CARGO_TERM_COLOR: always`：让 Cargo 的输出总是带颜色。
- `matrix.include` 下的每一项是一组搭配：`target` 是目标；`os` 是在哪种电脑上跑（`ubuntu-latest` 是 GitHub 提供的 Linux 电脑，`windows-latest` 是 Windows 电脑）；`name` 是给这一组起的名字。aarch64 那一组多了一个 `use_cross: true`，意思是“这一组用 `cross` 来构建”。
- `${{ matrix.os }}`、`${{ matrix.name }}` 是占位符，跑到哪一组，就换成那一组的值：电脑用 `runs-on` 指定的那种，任务名里带上这一组的名字。
- 接下来的步骤（steps）依次是：
  1. 取出代码（`actions/checkout@v4`）。
  2. 安装 Rust 工具链，并加上目标（`dtolnay/rust-toolchain@stable`）。
  3. 只有 musl 那一组才安装 `musl-tools`（`if:` 后面写的是条件）。
  4. 要用 `cross` 的那一组，先安装 `cross`。
  5. 不用 `cross` 的组，用 `cargo build` 构建；用 `cross` 的组，用 `cross build` 构建。
  6. 不用 `cross` 的组运行测试（`cargo test`）。
  7. 最后把编出来的 `diag_tool` 程序上传，存成构建产物。

### 应用：给多种 CPU 架构的服务器构建

这个二进制程序目前还没有任何交叉编译的设置。对一个要部署到各种各样的服务器群上的硬件诊断工具来说，推荐补上这些：

```text
my_workspace/
├── .cargo/
│   └── config.toml          ← linker configs per target
├── Cross.toml                ← cross tool configuration
└── .github/workflows/
    └── cross-build.yml       ← CI matrix for 3 targets
```

图里是项目里要添加的三个文件：`.cargo/config.toml`（每个目标的链接器配置）、`Cross.toml`（`cross` 工具的配置）和 `.github/workflows/cross-build.yml`（给 3 个目标用的 CI 矩阵）。

**推荐的 `.cargo/config.toml`：**

```toml
# .cargo/config.toml for the project

# Release profile optimizations (already in Cargo.toml, shown for reference)
# [profile.release]
# lto = true
# codegen-units = 1
# panic = "abort"
# strip = true

# aarch64 for ARM servers (Graviton, Ampere, Grace)
[target.aarch64-unknown-linux-gnu]
linker = "aarch64-linux-gnu-gcc"

# musl for portable static binaries
[target.x86_64-unknown-linux-musl]
linker = "musl-gcc"
```

开头注释掉的那段 `[profile.release]` 是发布配置，其实已经写在 `Cargo.toml` 里了，这里只是列出来给你参考（`lto`、`codegen-units`、`panic`、`strip` 这几项在第 7 章细讲）。往下是两段目标配置：一段是 ARM 服务器（Graviton、Ampere、Grace）用的 aarch64，一段是做可移植静态程序用的 musl。

**推荐的构建目标：**

| 目标 | 用途 | 部署到哪里 |
|--------|----------|-----------|
| `x86_64-unknown-linux-gnu` | 默认的本机构建 | 普通的 x86 服务器 |
| `x86_64-unknown-linux-musl` | 静态程序，哪个发行版都行 | 容器、极简的主机 |
| `aarch64-unknown-linux-gnu` | ARM 服务器 | Graviton、Ampere、Grace |

> **关键洞察**：工作区根目录的 `Cargo.toml` 里，`[profile.release]` 已经设置了 `lto = true`、`codegen-units = 1`、`panic = "abort"` 和 `strip = true`——对于交叉编译出来、要拿去部署的程序，这是一套理想的发布配置（完整的影响对照表见[第 7 章 — 发布配置](ch07-release-profiles-and-binary-size.md)）。再配上 musl，最后得到的就是一个大约 10 MB 的静态程序，运行时一个依赖都没有。

### 交叉编译出问题了怎么办

下表每一行是一种毛病：先看“症状”，再找“原因”，最后照“解决办法”做。表里的生僻词，表后有解释。

| 症状 | 原因 | 解决办法 |
|---------|-------|-----|
| `linker 'aarch64-linux-gnu-gcc' not found` | 缺少交叉链接器工具链 | `sudo apt install gcc-aarch64-linux-gnu` |
| `cannot find -lssl`（musl 目标） | 系统的 OpenSSL 是按 glibc 链接的 | 用 `vendored` 特性：`openssl = { version = "0.10", features = ["vendored"] }` |
| `build.rs` 运行了错误的程序 | `build.rs` 是在主机（HOST）上运行的，不是在目标上 | 在 `build.rs` 里检查 `CARGO_CFG_TARGET_OS`，不要用 `cfg!(target_os)` |
| 测试在本机能过，在 `cross` 里失败 | Docker 镜像里缺少测试用的数据文件 | 通过 `Cross.toml` 把测试数据挂载进去：`[build.env] volumes = ["./TestArea:/TestArea"]` |
| `undefined reference to __cxa_thread_atexit_impl` | 目标上的 glibc 太旧 | 用 `cargo-zigbuild`，并写明 glibc 版本：`--target x86_64-unknown-linux-gnu.2.17` |
| 程序在 ARM 上段错误 | 编译时选错了 ARM 的变种 | 核对目标三元组和硬件是否匹配：64 位 ARM 用 `aarch64-unknown-linux-gnu` |
| 运行时提示 `GLIBC_2.XX not found` | 构建的机器上 glibc 更新 | 静态构建用 musl，或者用 `cargo-zigbuild` 把 glibc 版本钉死 |

> **📖 名词解释**
> - **症状（symptom）**：你看到的现象，比如一条报错信息。
> - **段错误（segfault）**：程序去碰了不该碰的内存，被操作系统强行终止，也就是崩溃。
> - **`vendored` 特性（feature）**：`openssl` 这个 crate 的一个开关。打开它，就把 OpenSSL（一个加密库）的源代码一起编进你的程序，不再借用系统里的那一份。
> - **测试数据（test fixtures）**：跑测试时要用的现成文件。
> - **`CARGO_CFG_TARGET_OS`**：Cargo 在运行构建脚本时提供的一个环境变量，它的值是“目标”用的操作系统。在构建脚本里，`cfg!(target_os)` 看到的却是“主机”的操作系统，所以用它会出错。
> - **版本钉死（version pinning）**：明确写死用哪个版本的 glibc，不跟着机器上碰巧装的那个走。

### 交叉编译决策树

决策树（decision tree）是一张“一路问答”的路线图：从最上面的方框出发，碰到菱形就回答一个问题，顺着写着“是”或“否”的线往下走，最后走到一个矩形，就是该用的办法。

```mermaid
flowchart TD
    START["需要交叉编译吗？"] --> STATIC{"要静态程序吗？"}
    
    STATIC -->|是| MUSL["musl 目标<br/>--target x86_64-unknown-linux-musl"]
    STATIC -->|否| GLIBC{"要用旧版 glibc 吗？"}
    
    GLIBC -->|是| ZIG["cargo-zigbuild<br/>--target x86_64-unknown-linux-gnu.2.17"]
    GLIBC -->|否| ARCH{"目标是什么架构？"}
    
    ARCH -->|"架构相同"| NATIVE["原生工具链<br/>rustup target add + 链接器"]
    ARCH -->|"ARM 或其他"| DOCKER{"有 Docker 可用吗？"}
    
    DOCKER -->|是| CROSS["cross build<br/>基于 Docker，零配置"]
    DOCKER -->|否| MANUAL["手动配置 sysroot<br/>apt install gcc-aarch64-linux-gnu"]
    
    style MUSL fill:#91e5a3,color:#000
    style ZIG fill:#91e5a3,color:#000
    style CROSS fill:#91e5a3,color:#000
    style NATIVE fill:#e3f2fd,color:#000
    style MANUAL fill:#ffd43b,color:#000
```

### 🏋️ 练习

#### 🟢 练习 1：静态 musl 程序

随便挑一个 Rust 程序，为 `x86_64-unknown-linux-musl` 这个目标构建它。再用 `file` 和 `ldd` 验证它确实是静态链接的。

<details>
<summary>参考答案</summary>

```bash
rustup target add x86_64-unknown-linux-musl
cargo new hello-static && cd hello-static
cargo build --release --target x86_64-unknown-linux-musl

# Verify
file target/x86_64-unknown-linux-musl/release/hello-static
# Output: ... statically linked ...

ldd target/x86_64-unknown-linux-musl/release/hello-static
# Output: not a dynamic executable
```
</details>

答案的四步：添加 musl 目标；用 `cargo new` 新建一个叫 `hello-static` 的项目，并进入它的文件夹；为 musl 目标做一次发布构建；最后用 `file` 和 `ldd` 检查。`file` 的输出里有 `statically linked`（静态链接），`ldd` 的输出是 `not a dynamic executable`（不是动态程序）。

#### 🟡 练习 2：GitHub Actions 交叉构建矩阵

写一个 GitHub Actions 工作流程，为一个 Rust 项目构建三个目标：`x86_64-unknown-linux-gnu`、`x86_64-unknown-linux-musl` 和 `aarch64-unknown-linux-gnu`。要用矩阵策略（matrix strategy）。

<details>
<summary>参考答案</summary>

```yaml
name: Cross-build
on: [push]
jobs:
  build:
    runs-on: ubuntu-latest
    strategy:
      matrix:
        target:
          - x86_64-unknown-linux-gnu
          - x86_64-unknown-linux-musl
          - aarch64-unknown-linux-gnu
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          targets: ${{ matrix.target }}
      - name: Install cross
        run: cargo install cross --locked
      - name: Build
        run: cross build --release --target ${{ matrix.target }}
      - uses: actions/upload-artifact@v4
        with:
          name: binary-${{ matrix.target }}
          path: target/${{ matrix.target }}/release/my-binary
```
</details>

这份答案的矩阵在 `target` 一栏直接列出三个目标，所以同样的步骤会跑三遍，每遍换一个目标。每一遍都安装 `cross`（`--locked` 表示严格按照 `Cargo.lock` 锁定的版本来装），用 `cross build` 构建，最后把编出来的 `my-binary` 上传保存。

### 关键要点

- Rust 的 `rustc` 本来就是交叉编译器——你只需要配好正确的目标和链接器
- **musl** 能编出完全静态的程序，运行时一个依赖都没有——最适合容器
- **`cargo-zigbuild`** 解决了“到底用哪个 glibc 版本”的问题，适合企业级的 Linux 目标
- **`cross`** 是通往 ARM 和其他少见目标最省事的一条路——sysroot 交给 Docker 处理
- 总是用 `file` 和 `ldd` 检查一遍，确认编出来的程序和你要部署的目标对得上

---
