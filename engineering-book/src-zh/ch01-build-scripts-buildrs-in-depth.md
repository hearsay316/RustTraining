# 构建脚本（build script）：深入理解 `build.rs` 🟢

> **你将学到什么：**
> - `build.rs` 在 Cargo 的构建流程里排在哪一步，什么时候运行
> - 五种正式项目里的常用做法：编译期常量、编译 C/C++ 代码、protobuf 代码生成、用 `pkg-config` 链接、功能探测（feature detection）
> - 哪些“别这样做”的写法会拖慢构建，或者让交叉编译失败
> - 怎样在“可追溯”和“可重现构建”之间取得平衡
>
> **另请参阅：** [交叉编译](ch02-cross-compilation-one-source-many-target.md) 一章用构建脚本做出“认得目标平台”的构建 · [`no_std` 与 feature（功能开关）](ch09-no-std-and-feature-verification.md) 一章接着讲这里设置的 `cfg` 标志 · [CI/CD 流水线](ch11-putting-it-all-together-a-production-cic.md) 一章讲怎样在自动化流程里统一调度构建脚本

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **构建脚本（build script）**：在你的 crate 编译**之前**先运行的一段小程序，文件名固定叫 `build.rs`，用普通的 Rust 代码写。
> - **标准输出（stdout）**：程序“对外说话”的通道，`println!` 打印的内容都从这里出去。Cargo 会专门去读它。
> - **编译期常量**：编译的时候就定下来、直接写进程序里的值，程序运行时只能读。
> - **交叉编译（cross-compilation）**：在一台电脑上编译，把编出来的程序拿到另一种电脑上运行。
> - **可追溯（traceability）/ 可重现构建（reproducible build）**：前者是“查得到这个程序是用哪一版代码、什么时候编出来的”；后者是“同样的源码，每次编出来的程序文件一模一样”。
> - **CI/CD**：让机器自动帮你编译、测试、发布的流水线。CI 是持续集成，CD 是持续部署（或交付）。

每个 Cargo 包（package）都可以在 crate 的根目录放一个叫 `build.rs` 的文件。Cargo 会**先**编译并运行这个文件，然后才去编译你的 crate。构建脚本用 `println!` 把一条条指令打印到标准输出（stdout）上，靠这个把话捎给 Cargo。

> **💡 生活比喻**
> 编译期是“开火前看菜谱”（程序还没跑，编译器在检查），运行时是“真正开火炒菜”（程序正在跑）。`build.rs` 是在“看菜谱”这个阶段**先跑一趟的帮厨**：厨师（Cargo）还没开始做你的菜，帮厨先去看看情况，把要交代的事一张一张写在便签上，递给厨师。厨师照着便签，决定你的菜怎么做。
>
> 对应到程序里：帮厨是构建脚本 `build.rs`；便签是它用 `println!` 打印到标准输出（stdout）上的一行行指令；厨师读便签，就是 Cargo 读取这些输出。

### `build.rs` 是什么，什么时候运行

```text
┌─────────────────────────────────────────────────────────┐
│                    Cargo Build Pipeline                  │
│                                                         │
│  1. Resolve dependencies                                │
│  2. Download crates                                     │
│  3. Compile build.rs  ← ordinary Rust, runs on HOST     │
│  4. Execute build.rs  ← stdout → Cargo instructions     │
│  5. Compile the crate (using instructions from step 4)  │
│  6. Link                                                │
└─────────────────────────────────────────────────────────┘
```

这张图画的是 Cargo 构建一个包的流水线（pipeline），一共六步，从上往下依次是：

1. 解析依赖：确定要用哪些 crate、各用哪个版本。
2. 下载 crate。
3. 编译 `build.rs`——它是普通的 Rust 代码，运行在**主机**（host）上。
4. 运行 `build.rs`——它的标准输出（stdout）变成给 Cargo 的指令。
5. 编译这个 crate（用上第 4 步给出的指令）。
6. 链接（link）。

> **📖 名词解释**
> - **主机（host）和目标（target）**：主机是“现在正在编译程序”的那台电脑，也就是你的开发机；目标是“编出来的程序以后要运行”的那台电脑或那种系统。
> - **架构（architecture）**：处理器的“种类”。不同种类的处理器听得懂的机器指令不一样，给一种架构编出来的程序，不能直接拿到另一种架构上运行。
> - **可执行文件（binary）**：编译出来的、能直接运行的程序文件。
> - **链接器（linker）和链接（link）**：链接器是编译快结束时出场的一个工具，它把你编好的代码和用到的库拼成一个能运行的程序，这一步叫链接。
> - **元数据（metadata）**：“关于数据的数据”。这里指构建脚本留下的备注信息，比如“我用的是哪个版本的库”。

> **💡 生活比喻**
> 交叉编译就像在你自己的厨房（主机）里把菜做好，再送去另一家店（目标）卖。不管菜最后在哪里吃，做饭的都是你的厨房。构建脚本也一样：它永远在你的开发机上跑，跟程序最后在哪里运行无关。

几条关键事实：
- `build.rs` 运行在**主机**上，不是目标机器上。交叉编译的时候，就算最终的可执行文件是给另一种架构用的，构建脚本照样在你的开发机器上运行。
- 构建脚本能管的范围只有它自己所在的包。它影响不到别的 crate 怎么编译——除非这个包在 `Cargo.toml` 里声明了 `links` 键。声明了，才能用 `cargo::metadata=KEY=VALUE` 把元数据传给依赖它的 crate。
- 只要 Cargo 发现有东西变了，它就**每次都**重新运行——除非你发出 `cargo::rerun-if-changed` 指令，来限制什么时候才重新运行。

> **注意（Rust 1.71 及以后）**：从 Rust 1.71 开始，Cargo 会给编译好的 `build.rs` 可执行文件算一份“指纹”（fingerprint）。
> 要是编出来的文件和上次的一模一样，就算源码文件的修改时间变了，它也不会重新运行。
> 不过，`cargo::rerun-if-changed=build.rs` 这条指令依然值得写：要是**一条** `rerun-if-changed` 指令都没有，
> 那么**包里的任何一个文件**变了（不只是 `build.rs`），Cargo 都会重新运行 `build.rs`。
> 写上 `cargo::rerun-if-changed=build.rs`，就只有 `build.rs` 自己变了才会重新运行——对大型 crate 来说，这能省下不少编译时间。
- 它可以发出 *`cfg` 标志*、*环境变量*、*给链接器的参数*和*文件路径*，这些都交给主 crate 去用。

最简单的 `Cargo.toml` 写法：

```toml
[package]
name = "my-crate"
version = "0.1.0"
edition = "2021"
build = "build.rs"       # default — Cargo looks for build.rs automatically
# build = "src/build.rs" # or put it elsewhere
```

`build = "build.rs"` 这一行写的是默认值：Cargo 会自动去找 `build.rs`。你也可以写成 `build = "src/build.rs"`，把它放到别的地方。

### Cargo 的指令协议

构建脚本跟 Cargo 沟通的办法，就是把指令打印到标准输出上。从 Rust 1.77 开始，推荐用的前缀是 `cargo::`（两个冒号），它取代了以前那种只有一个冒号的 `cargo:` 写法。

> **💡 生活比喻**
> 还用便签来说。帮厨递给厨师的便签有固定的写法：每张便签都用同一个抬头开头，抬头后面写“要什么”。
>
> 对应到程序里：抬头就是前缀 `cargo::`（旧写法是 `cargo:`）；抬头后面的内容，就是下面这张表里的各种指令。

表里的大写单词 PATH、VAR、NAME、KEY、VALUE、FLAG、MESSAGE 都是“占位符”，意思是“这里换成你自己的内容”。

| 指令 | 用途 |
|-------------|---------|
| `cargo::rerun-if-changed=PATH` | 只有 PATH 变了，才重新运行 `build.rs` |
| `cargo::rerun-if-env-changed=VAR` | 只有环境变量 VAR 变了，才重新运行 |
| `cargo::rustc-link-lib=NAME` | 链接名叫 NAME 的原生库（native library） |
| `cargo::rustc-link-search=PATH` | 把 PATH 加进库的搜索路径 |
| `cargo::rustc-cfg=KEY` | 设置一个 `#[cfg(KEY)]` 标志，用于条件编译 |
| `cargo::rustc-cfg=KEY="VALUE"` | 设置一个 `#[cfg(KEY = "VALUE")]` 标志 |
| `cargo::rustc-env=KEY=VALUE` | 设置一个环境变量，程序里可以用 `env!()` 读到它 |
| `cargo::rustc-cdylib-link-arg=FLAG` | 构建 cdylib 时，把 FLAG 传给链接器 |
| `cargo::warning=MESSAGE` | 编译期间显示一条警告 |
| `cargo::metadata=KEY=VALUE` | 保存元数据，依赖它的 crate 可以读取 |

> **📖 名词解释**
> - **环境变量（environment variable）**：程序随身带着的一张“名字—值”对照表，程序可以按名字查出对应的值。
> - **原生库（native library）**：电脑上现成的、一般用 C 或 C++ 编译好的库，不是这次用 Rust 源码编出来的。
> - **库的搜索路径（library search path）**：链接器找库时会去翻的几个文件夹。把 PATH 加进去，链接器就会多到这个文件夹找。
> - **条件编译（conditional compilation）**：按条件决定“这段代码编不编”。`#[cfg(KEY)]` 是贴在代码上的标签：对应的 `cfg` 标志设上了，这段代码才会被编译。
> - **cdylib**：Rust 能编出来的一种产物：能给 C 语言等其他语言调用的动态库。

```rust
// build.rs —— 最小示例
fn main() {
    // 只有 build.rs 自己变了，才重新运行
    println!("cargo::rerun-if-changed=build.rs");

    // 设置一个编译期就能读到的环境变量
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_else(|_| "0".into());
    println!("cargo::rustc-env=BUILD_TIMESTAMP={timestamp}");
}
```

### 做法 1：编译期常量

> **💡 生活比喻**
> 做月饼的时候，把日期直接压印在饼皮上。饼烤好了，日期就是饼的一部分，不用再去问做饼的人。
>
> 对应到程序里：压印是构建脚本用 `cargo::rustc-env=KEY=VALUE` 设下编译期就能读到的环境变量；饼是编出来的可执行文件；看饼上的日期，是程序运行时用 `env!()` 把这些值读出来。

最常见的用法就是这个：把构建时的信息在编译阶段“烤”进可执行文件里，这样程序运行的时候就能把它们报出来，比如 git 哈希、构建日期、CI 任务编号。

> **📖 名词解释**
> - **git 哈希（git hash）**：git 给每一次提交起的“身份证号”，是一串字母和数字。知道它，就知道这个程序是用哪一版代码编出来的。
> - **CI 任务编号（CI job ID）**：CI 流水线里，一次自动任务的编号。
> - **profile（构建档位）**：Cargo 的一组编译设置。`debug` 档是调试版，编得快、方便找问题；`release` 档是发布版，做了优化、跑得快。
> - **目标三元组（target triple）**：像 `x86_64-unknown-linux-gnu` 这样的一串文字，说明“编出来的程序要在哪种处理器、哪种系统上运行”。

```rust
// build.rs
use std::process::Command;

fn main() {
    println!("cargo::rerun-if-changed=.git/HEAD");
    println!("cargo::rerun-if-changed=.git/refs");

    // Git 提交的哈希值
    let output = Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .expect("git not found");
    let git_hash = String::from_utf8_lossy(&output.stdout).trim().to_string();
    println!("cargo::rustc-env=GIT_HASH={git_hash}");

    // 构建档位（profile）：debug（调试版）还是 release（发布版）
    let profile = std::env::var("PROFILE").unwrap_or_else(|_| "unknown".into());
    println!("cargo::rustc-env=BUILD_PROFILE={profile}");

    // 目标三元组（target triple）
    let target = std::env::var("TARGET").unwrap_or_else(|_| "unknown".into());
    println!("cargo::rustc-env=BUILD_TARGET={target}");
}
```

```rust
// src/main.rs —— 用上构建时定下来的那些值
fn print_version() {
    println!(
        "{} {} (git:{} target:{} profile:{})",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        env!("GIT_HASH"),
        env!("BUILD_TARGET"),
        env!("BUILD_PROFILE"),
    );
}
```

> **Cargo 自带的环境变量**：下面这些不用写 `build.rs` 就能直接用，依次是包名、版本号、作者、描述和 `Cargo.toml` 所在的目录：
> `CARGO_PKG_NAME`、`CARGO_PKG_VERSION`、`CARGO_PKG_AUTHORS`、`CARGO_PKG_DESCRIPTION`、`CARGO_MANIFEST_DIR`。
> 完整列表见[官方文档](https://doc.rust-lang.org/cargo/reference/environment-variables.html#environment-variables-cargo-sets-for-crates)。

### 做法 2：用 `cc` crate 编译 C/C++ 代码

> **💡 生活比喻**
> 你的店（Rust crate）想卖一道别家厨房做好的菜（C 库）。你不用学它的做法，只要在自己的前台和那家厨房之间开一个传菜窗口，按说好的规矩点菜、取菜。
>
> 对应到程序里：传菜窗口是 FFI（外部函数接口），下面的 `extern "C"` 块就是在开这个窗口；`cc` crate 负责先把 C 代码“做成菜”，也就是编译成一个库。

当你的 Rust crate 要包装一个 C 语言写的库，或者需要一小段 C 语言写的辅助函数（写硬件接口时很常见），[`cc`](https://docs.rs/cc) 这个 crate 能让 `build.rs` 里的编译省事很多。

> **📖 名词解释**
> - **`cc` crate**：帮构建脚本去调用 C 编译器的工具。`cc` 是 Unix 系统上 C 编译器的传统名字。
> - **`.a` 文件（静态库，static library）**：把编译好的 C 代码打成一个包，链接时直接拼进你的程序。
> - **FFI（外部函数接口，Foreign Function Interface）**：Rust 和 C 这类语言互相调用函数的“窗口”。**绑定**（binding）就是为调用对方的函数而写的那一小段代码。
> - **`extern "C"`**：告诉 Rust“这些函数是按 C 语言的规矩写的，调用时也按它的规矩来”。
> - **SAFETY 注释**：写 `unsafe` 代码的惯例——在旁边的注释里说明“为什么这里可以放心”。`unsafe` 是拆掉安全护栏的一小块地方：编译器不再替你把关，出了问题你自己负责。
> - **`[build-dependencies]`**：`Cargo.toml` 里的一节，写“只在运行构建脚本时才用到的依赖”，和程序本身用的依赖是分开的。
> - **IPMI**：智能平台管理接口，服务器上用来看硬件状态、做远程管理的一套标准接口。

```toml
# Cargo.toml
[build-dependencies]
cc = "1.0"
```

```rust
// build.rs
fn main() {
    println!("cargo::rerun-if-changed=csrc/");

    cc::Build::new()
        .file("csrc/ipmi_raw.c")
        .file("csrc/smbios_parser.c")
        .include("csrc/include")
        .flag("-Wall")
        .flag("-Wextra")
        .opt_level(2)
        .compile("diag_helpers");
    // 这一步会生成 libdiag_helpers.a，并且自动发出正确的
    // cargo::rustc-link-lib 和 cargo::rustc-link-search 指令。
}
```

```rust
// src/lib.rs —— 用 FFI 绑定去调用编译好的 C 代码
extern "C" {
    fn ipmi_raw_command(
        netfn: u8,
        cmd: u8,
        data: *const u8,
        data_len: usize,
        response: *mut u8,
        response_len: *mut usize,
    ) -> i32;
}

/// 一个安全的包装函数，把“直接发 IPMI 命令”的原始接口包起来。
/// 前提：已经定义了枚举 IpmiError { CommandFailed(i32), ... }
pub fn send_ipmi_command(netfn: u8, cmd: u8, data: &[u8]) -> Result<Vec<u8>, IpmiError> {
    let mut response = vec![0u8; 256];
    let mut response_len: usize = response.len();

    // SAFETY: response 缓冲区足够大，而且 response_len 已经正确初始化。
    let rc = unsafe {
        ipmi_raw_command(
            netfn,
            cmd,
            data.as_ptr(),
            data.len(),
            response.as_mut_ptr(),
            &mut response_len,
        )
    };

    if rc != 0 {
        return Err(IpmiError::CommandFailed(rc));
    }
    response.truncate(response_len);
    Ok(response)
}
```

如果是 C++ 代码，就加上 `.cpp(true)` 和 `.flag("-std=c++17")`：

```rust
// build.rs —— C++ 版本
fn main() {
    println!("cargo::rerun-if-changed=cppsrc/");

    cc::Build::new()
        .cpp(true)
        .file("cppsrc/vendor_parser.cpp")
        .flag("-std=c++17")
        .flag("-fno-exceptions")    // 和 Rust 的“没有异常”模型保持一致
        .compile("vendor_helpers");
}
```

### 做法 3：Protocol Buffers 和代码生成

> **💡 生活比喻**
> 你只写一份表格的“栏目说明”：写明每一栏叫什么、该填数字还是填文字。然后让文书助手照着说明，把整套 Rust 代码自动写出来。
>
> 对应到程序里：栏目说明是 `.proto` 这类 schema 文件；文书助手是构建脚本里的 `prost-build`；写出来的代码放进 `OUT_DIR`，再由你的 crate 拿来用。

构建脚本特别擅长**代码生成（code generation）**：在编译的时候，把 `.proto`、`.fbs` 或 `.json` 这样的 schema 文件变成 Rust 源代码。下面是用 [`prost-build`](https://docs.rs/prost-build) 处理 protobuf 的做法：

> **📖 名词解释**
> - **schema 文件**：描述“数据长什么样”的说明书文件。
> - **Protocol Buffers（protobuf）**：一种描述数据格式的办法：先在 `.proto` 文件里写明数据有哪些字段、各是什么类型，再让工具照着它生成代码。
> - **`prost-build`**：一个 crate，读 `.proto` 文件，自动生成对应的 Rust 代码。

```toml
# Cargo.toml
[build-dependencies]
prost-build = "0.13"
```

```rust
// build.rs
fn main() {
    println!("cargo::rerun-if-changed=proto/");

    prost_build::compile_protos(
        &["proto/diagnostics.proto", "proto/telemetry.proto"],
        &["proto/"],
    )
    .expect("Failed to compile protobuf definitions");
}
```

```rust
// src/lib.rs —— 把生成出来的代码包含进来
pub mod diagnostics {
    include!(concat!(env!("OUT_DIR"), "/diagnostics.rs"));
}

pub mod telemetry {
    include!(concat!(env!("OUT_DIR"), "/telemetry.rs"));
}
```

> **`OUT_DIR`** 是 Cargo 提供的一个目录，构建脚本生成的文件都应该放在这里。每个 crate 在 `target/` 下面都有自己单独的一个 `OUT_DIR`。

### 做法 4：用 `pkg-config` 链接系统库

> **💡 生活比喻**
> 商场里有个服务台，每家店铺都在那里留了一张登记卡，写着自己在几楼、哪个位置。你只要报店名，服务台就告诉你去哪儿找。`.pc` 文件就是这样的登记卡，`pkg-config` 就是那个服务台。
>
> 对应到程序里：报店名，是构建脚本里的 `.probe("libpci")`；服务台的回答，就是它发出的正确链接指令。

有些系统库自带 `.pc` 文件（比如 systemd、OpenSSL、libpci）。对这类库，[`pkg-config`](https://docs.rs/pkg-config) 这个 crate 会去系统里探一探（这叫探测，probe），然后发出正确的链接指令：

> **📖 名词解释**
> - **系统库（system library）**：已经装在操作系统里的库，不是你这次用 Cargo 下载来的。
> - **`pkg-config`**：Linux 这类系统上的一个小工具。你报一个库的名字，它告诉你这个库装在哪儿、是什么版本、链接时要加什么参数。它查的就是每个库留下的 `.pc` 登记卡。
> - **systemd**：Linux 上负责启动、管理后台服务的系统程序。`sd_notify` 是程序告诉 systemd“我准备好了”的办法。
> - **libpci**：用来列出电脑上 PCIe 设备的库。PCIe 是主板上连接显卡、网卡这类设备的一种接口。

```toml
# Cargo.toml
[build-dependencies]
pkg-config = "0.3"
```

```rust
// build.rs
fn main() {
    // 探测系统里有没有 libpci（它用来列出电脑上的 PCIe 设备）
    pkg_config::Config::new()
        .atleast_version("3.6.0")
        .probe("libpci")
        .expect("libpci >= 3.6.0 not found — install pciutils-dev");

    // 探测系统里有没有 libsystemd（可选 —— 用来接入 sd_notify）
    if pkg_config::probe_library("libsystemd").is_ok() {
        println!("cargo::rustc-cfg=has_systemd");
    }
}
```

```rust
// src/lib.rs —— 根据 pkg-config 探测的结果做条件编译
#[cfg(has_systemd)]
mod systemd_notify {
    extern "C" {
        fn sd_notify(unset_environment: i32, state: *const std::ffi::c_char) -> i32;
    }

    pub fn notify_ready() {
        let state = std::ffi::CString::new("READY=1").unwrap();
        // SAFETY: state 是一个有效的、以空字符结尾的 C 字符串。
        unsafe { sd_notify(0, state.as_ptr()) };
    }
}

#[cfg(not(has_systemd))]
mod systemd_notify {
    pub fn notify_ready() {
        // 在没有 systemd 的系统上，这个函数什么都不做
    }
}
```

### 模式 5：探测功能和条件编译

先打个比方。

> **💡 生活比喻**
> 学校食堂开饭前，采购员先去库房看一眼今天有什么食材，再在小黑板上写：“有土豆”“没有番茄”。厨师照着黑板做菜：黑板上写了“有土豆”，才做土豆烧肉；没写番茄，番茄炒蛋干脆不做——不是做好再倒掉，而是根本不下锅。
>
> 对应到程序里：采购员是构建脚本；去库房看食材，是**探测**编译环境；黑板上的字是 **cfg 标志**；厨师照着黑板决定做不做哪道菜，就是**条件编译**。

构建脚本可以去打探编译环境，立起一些 cfg 标志；主 crate 靠这些标志，来决定编译哪一条代码路线。

> **📖 名词解释**
> - **探测（probe）**：动手查一查“有没有这个东西”“是哪种情况”。
> - **cfg 标志（cfg flag）**：编译时用的小牌子。构建脚本用 `cargo::rustc-cfg=名字` 立一块牌子；主代码里写 `#[cfg(名字)]`，意思是“有这块牌子，才把这一段编译进去”。
> - **条件编译（conditional compilation）**：编译的时候按条件挑代码。条件不满足的那一段，根本不会被编译进程序。它和运行时的 `if` 不一样：`if` 是两条路都编译进去，等程序跑起来再选；条件编译只编译选中的那一段。

**探测 CPU 架构和操作系统**（这样写是安全的——这些是编译期就定下来的常量）：

```rust
// build.rs — 探测 CPU 的功能和操作系统的能力
fn main() {
    println!("cargo::rerun-if-changed=build.rs");

    let target = std::env::var("TARGET").unwrap();
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap();

    // 在 x86_64 上，启用为 AVX2 优化过的代码路线
    if target.starts_with("x86_64") {
        println!("cargo::rustc-cfg=has_x86_64");
    }

    // 在 aarch64 上，启用 ARM NEON 的代码路线
    if target.starts_with("aarch64") {
        println!("cargo::rustc-cfg=has_aarch64");
    }

    // 探测 /dev/ipmi0 在不在（构建时的检查）
    if target_os == "linux" && std::path::Path::new("/dev/ipmi0").exists() {
        println!("cargo::rustc-cfg=has_ipmi_device");
    }
}
```

> **📖 名词解释**
> - **CPU 架构（architecture）**：CPU 的“方言”。架构不同，CPU 能听懂的指令就不同。
> - **`TARGET`**：Cargo 在运行构建脚本之前替你准备好的环境变量。它的值叫**目标三元组（target triple）**，像 `x86_64-unknown-linux-gnu` 这样的一串，写明“这次给哪种 CPU、哪个系统构建”。所以代码看它的开头是不是 `x86_64`，就知道目标是哪种 CPU。
> - **`CARGO_CFG_TARGET_OS`**：同样是 Cargo 准备好的环境变量，值是目标操作系统的名字，比如 `linux`。
> - **x86_64 / aarch64**：两种常见的 CPU 架构。x86_64 是一般台式机和笔记本电脑用的 CPU（Intel、AMD）；aarch64 是 ARM 的 64 位架构，很多手机和苹果 M 系列芯片用的是它。
> - **AVX2 / ARM NEON**：这两类 CPU 各自的“加速指令”，一次能同时算好几个数。
> - **IPMI**：服务器上远程管理硬件用的一套接口。`/dev/ipmi0` 是 Linux 系统里代表 IPMI 设备的文件。

> ⚠️ **别这样做（反面示范）** —— 下面这段代码看着很诱人，其实有问题。**不要在正式给别人用的产品里这样写。**

```rust
// build.rs — 错误做法：在构建时探测本该运行时再探测的硬件
fn main() {
    // 反面教材：程序被“烤死”在“构建它的那台机器”的硬件上。
    // 如果你在有 GPU 的机器上构建，再部署到没有 GPU 的机器上，
    // 程序就会一声不响地认定 GPU 一定存在。
    if std::process::Command::new("accel-query")
        .arg("--query-gpu=name")
        .arg("--format=csv,noheader")
        .output()
        .is_ok()
    {
        println!("cargo::rustc-cfg=has_accel_device");
    }
}
```

```rust
// src/gpu.rs — 按照构建时的探测结果来调整做法的代码
pub fn query_gpu_info() -> GpuResult {
    #[cfg(has_accel_device)]
    {
        run_accel_query()
    }

    #[cfg(not(has_accel_device))]
    {
        GpuResult::NotAvailable("accel-query not found at build time".into())
    }
}
```

> **💡 生活比喻**
> 你在自己家里写了一份《家电使用说明》，照着家里的情况印上了一句“本户有洗衣机”，然后把它随家具一起送到了新房子。可新房子里不一定有洗衣机，说明书上却还这么写。
>
> 对应到程序里：你家是**构建机（build machine）**，就是跑 `cargo build` 的那台电脑；新房子是**部署目标（deployment target）**，就是程序最后真正运行的那台机器。构建脚本查的是“你家”有没有 GPU；查到的结果写进了程序，就像印在了说明书上，送到新房子也改不了。

> ⚠️ **为什么这样不对**：对于可有可无的硬件，在程序运行时探测，几乎总比在构建时探测好。上面这样构建出来的程序，**被绑死在构建机的那套硬件配置上**——换到部署目标上，它的表现就不一样了。构建时探测，只该用在那些编译期就真正定下来、不会变的能力上（CPU 架构、操作系统、库在不在）。至于 GPU 这类硬件，要在运行时探测：用 `which accel-query` 查一查，或者用 `accel-mgmt` 去问。

> **📖 名词解释**
> - **GPU**：显卡里的处理芯片，擅长同时做大量简单的计算。
> - **二进制文件（binary）**：构建出来的、可以直接运行的程序文件。
> - **`Command::new(...)`**：在构建脚本里启动另一个外部程序、让它回答问题的办法。
> - **`accel-query`、`accel-mgmt`**：这里用来查询加速设备（比如 GPU）情况的两个工具。
> - **`which`**：一条小命令，查某个程序在这台机器上装没装、装在哪里。

### 别这样做：常见错误和坑

| 别这样做 | 为什么不好 | 怎么改 |
|-------------|-------------|-----|
| 没写 `rerun-if-changed` | `build.rs` **每一次**构建都会运行，拖慢“改一点、试一次”的迭代 | 至少要输出一行 `cargo::rerun-if-changed=build.rs` |
| 在 `build.rs` 里联网 | 断了网构建就失败，而且结果不可复现 | 把需要的文件自带一份放进项目里（vendor），或者单独安排一步去下载 |
| 往 `src/` 里写文件 | Cargo 没料到源代码会在构建过程中被改动 | 写到 `OUT_DIR` 里，再用 `include!()` 引进来 |
| 做很重的计算 | 每一次 `cargo build` 都被拖慢 | 把结果缓存在 `OUT_DIR` 里，再用 `rerun-if-changed` 管住什么时候重算 |
| 不考虑交叉编译 | 直接用 `Command::new("gcc")`，不理会 `$CC` | 用 `cc` crate，它会处理好交叉编译的工具链 |
| 崩溃时不说原因 | `unwrap()` 只会报一句让人摸不着头脑的 "build script failed" | 改用 `.expect("descriptive message")`，或者打印 `cargo::warning=` |

> **📖 名词解释**
> - **迭代（iteration）**：改一点代码、构建一次、看看结果，再改、再构建，这样一圈一圈地试。
> - **自带依赖文件（vendor）**：把要用的文件复制一份，直接放进自己的项目里，构建时就不用联网去下载了。
> - **`include!()`**：把另一个文件的内容原封不动地搬到这个位置，当成代码的一部分。
> - **缓存（cache）**：把算过的结果存起来，下次直接用，不再重算一遍。
> - **交叉编译（cross-compilation）**：在一台机器上构建，做出来的程序拿给另一种机器用。
> - **工具链（toolchain）**：编译时要用的一整套工具，比如编译器、链接器。
> - **`$CC`**：一个环境变量，用来说明“编译 C 代码请用哪个编译器”。
> - **`unwrap()` 和 `.expect("…")`**：都是“出了错就直接停下来”，区别是 `.expect()` 能附上一句你写的说明，告诉你错在哪。

### 实际应用：把构建元数据嵌进程序

先打个比方。

> **💡 生活比喻**
> 食品包装上除了品名，还印着生产日期、批号和产地。出了问题，拿着批号就能查到它是哪一天、哪条生产线做的。把构建元数据嵌进程序，就是给程序印上这样一张标签：第几版、来自哪次提交、什么时候构建的、给哪种机器做的。以后用户寄来一份诊断报告，你就能对上号。
>
> 对应到程序里：构建脚本 `build.rs` 是贴标签的人；`cargo::rustc-env=名字=值` 是它写标签的方式；程序里的 `env!("名字")` 是读标签的方式——编译的时候，把标签上的内容抄进程序。

这个项目现在报告版本，用的是 `env!("CARGO_PKG_VERSION")`，也就是在编译时把 `Cargo.toml` 里的版本号抄进程序。如果加上构建脚本，还能嵌进更丰富的元数据：

```rust
// build.rs — 建议加上的代码
fn main() {
    println!("cargo::rerun-if-changed=.git/HEAD");
    println!("cargo::rerun-if-changed=.git/refs");
    println!("cargo::rerun-if-changed=build.rs");

    // 嵌入 git 提交哈希，方便在诊断报告里追溯
    if let Ok(output) = std::process::Command::new("git")
        .args(["rev-parse", "--short=10", "HEAD"])
        .output()
    {
        let hash = String::from_utf8_lossy(&output.stdout).trim().to_string();
        println!("cargo::rustc-env=APP_GIT_HASH={hash}");
    } else {
        println!("cargo::rustc-env=APP_GIT_HASH=unknown");
    }

    // 嵌入构建时间戳，方便把报告和构建对上号
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_else(|_| "0".into());
    println!("cargo::rustc-env=APP_BUILD_EPOCH={timestamp}");

    // 输出目标三元组 —— 在多种 CPU 架构混合部署时很有用
    let target = std::env::var("TARGET").unwrap_or_else(|_| "unknown".into());
    println!("cargo::rustc-env=APP_TARGET={target}");
}
```

```rust
// src/version.rs — 使用这些元数据
pub struct BuildInfo {
    pub version: &'static str,
    pub git_hash: &'static str,
    pub build_epoch: &'static str,
    pub target: &'static str,
}

pub const BUILD_INFO: BuildInfo = BuildInfo {
    version: env!("CARGO_PKG_VERSION"),
    git_hash: env!("APP_GIT_HASH"),
    build_epoch: env!("APP_BUILD_EPOCH"),
    target: env!("APP_TARGET"),
};

impl BuildInfo {
    /// 需要的时候，在运行时把时间戳文字解析成数字（在稳定版 Rust 上，编译期
    /// 没法把 &str 变成 u64 —— 没有“文字转整数”的 const fn）。
    pub fn build_epoch_secs(&self) -> u64 {
        self.build_epoch.parse().unwrap_or(0)
    }
}

impl std::fmt::Display for BuildInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "DiagTool v{} (git:{} target:{})",
            self.version, self.git_hash, self.target
        )
    }
}
```

> **📖 名词解释**
> - **元数据（metadata）**：描述“一个东西本身”的信息。**构建元数据**是构建的时候顺手记下的、关于这个程序的信息：第几版、来自哪次提交、什么时候构建的。
> - **git 和提交（commit）**：git 是记录代码修改历史的工具；每保存一个版本，叫一次提交。
> - **提交哈希（git hash）**：每一次提交的编号，像快递单号，凭它能查到代码的某一个版本。
> - **可追溯性（traceability）**：出了问题，能顺着这些编号查到“这个程序是哪一次提交、什么时候构建出来的”。
> - **时间戳（timestamp）/ epoch**：这里指从 1970 年 1 月 1 日零点（UTC）数到现在的秒数。`APP_BUILD_EPOCH` 存的就是它。
> - **`const`**：“编译期就定好、以后不变”的量。上面那段文档注释的意思是：在稳定版 Rust 上，没法在编译期把一段文字变成数字，所以只能等程序运行时再转换。
> - **供应链（supply chain）**：你的程序用到的所有第三方代码，以及它们各自又用到的东西。
> - **代码架构（architecture）**：一个项目怎么拆成几块、各块怎么配合的整体设计。“架构干净”就是拆得清楚，没有多余的零件。

> **来自这个项目的关键启示**：这个项目的代码库里 crate 不少，却**一个 `build.rs` 文件都没有**，因为它是纯 Rust 写的：没有 C 依赖，不做代码生成，也不链接系统库。等你真需要这些的时候，`build.rs` 就是干这活的工具——但别“觉得好就先加一个”。在一个大型代码库里，没有构建脚本是一项优点，不是缺了什么。想了解这个项目不靠自定义的构建逻辑，是怎么管理它的供应链的，请看[依赖管理](ch06-dependency-management-and-supply-chain-s.md)。
> 没有构建脚本，正是代码架构干净的一个**积极**信号。

### 动手试试

1. **嵌入 git 信息**：写一个 `build.rs`，让它输出 `APP_GIT_HASH` 和 `APP_BUILD_EPOCH` 这两个环境变量。在 `main.rs` 里用 `env!()` 把它们读出来，打印出构建信息。做一次提交之后，确认哈希变了。

2. **探测一个系统库**：写一个 `build.rs`，用 `pkg-config` 去探测有没有 `libz`（就是 zlib，一个压缩库）。找到了，就输出 `cargo::rustc-cfg=has_zlib`。在 `main.rs` 里，按这个 cfg 标志决定打印哪一句：有，就打印 "zlib available"；没有，就打印 "zlib not found"。

3. **故意触发一次构建失败**：把你 `build.rs` 里 `rerun-if-changed` 那一行删掉，数一数在 `cargo build` 和 `cargo test` 的过程中它重跑了几次。然后把这一行加回去，再比一比。

### 可复现的构建

先打个比方。

> **💡 生活比喻**
> 一家连锁奶茶店对外承诺：同一张配方，谁照着做，做出来的每一杯都一模一样。这叫**可复现**。可店里还有个习惯：每杯都印上实际做出来的时间，精确到秒。这样一来，两杯永远不可能完全一样，“一模一样”的承诺就落空了。想两头都顾上，有个办法：所有门店不再印“实际制作时间”，统一改印“配方最后一次修改的日子”。同一版配方，印出来就一样了。
>
> 对应到程序里：配方是源代码；那杯奶茶是构建出来的程序；印在杯上的制作时间是 `APP_BUILD_EPOCH`；“配方最后一次修改的日子”是 `SOURCE_DATE_EPOCH`，取的是最后一次提交的时间。

第 1 章讲了把时间戳和 git 哈希嵌进二进制文件的做法。这对追溯很有用，可是它**和可复现的构建有冲突**。可复现的构建说的是这样一种性质：同样的源代码，每次构建出来的二进制文件都一模一样。

> **📖 名词解释**
> - **可复现的构建（reproducible builds）**：同样的源代码，每次构建都得到一模一样的程序文件。
> - **验证完整性（verify integrity）**：照着源代码重新构建一遍，和手里的程序一个字节一个字节地比对。一模一样，就能证明这个程序确实是从这份源代码来的。

**矛盾在哪儿：**

| 目标 | 做到了什么 | 代价 |
|------|-------------|------|
| 可追溯性 | 程序里带着 `APP_BUILD_EPOCH` | 每次构建都是独一无二的——没法验证完整性 |
| 可复现 | `cargo build --locked` 每次都产出同样的结果 | 没有构建时的元数据 |

**实际怎么解决：**

```bash
# 1. Always use --locked in CI (ensures Cargo.lock is respected)
cargo build --release --locked
# Fails if Cargo.lock is missing or outdated — catches "works on my machine"

# 2. For reproducibility-critical builds, set SOURCE_DATE_EPOCH
SOURCE_DATE_EPOCH=$(git log -1 --format=%ct) cargo build --release --locked
# Uses the last commit timestamp instead of "now" — same commit = same binary
```

这段命令里的注释说了两件事：

1. 在 CI 里，构建时始终加上 `--locked`，保证严格照着 `Cargo.lock` 来构建。`Cargo.lock` 要是丢了，或者过期了，命令就直接失败——这能抓住“在我机器上是好的”这类问题。
2. 对可复现性要求很高的构建，要设置 `SOURCE_DATE_EPOCH`。它让构建用最后一次提交的时间，而不是“现在”——同一次提交 = 同一个二进制文件。

> **📖 名词解释**
> - **CI（持续集成，continuous integration）**：每次有人提交代码，就由一台专门的机器自动把代码拿下来构建、测试。
> - **`Cargo.lock`**：Cargo 自动记下的“精确采购单”，写着每个依赖具体用的是哪个版本。
> - **`--locked`**：要求严格照着 `Cargo.lock` 构建；采购单需要更新，或者根本不存在时，直接报错。
> - **“在我机器上是好的”（works on my machine）**：自己电脑上能跑，换个地方却跑不起来时，开发者常说的借口。
> - **`SOURCE_DATE_EPOCH`**：一个约定好的环境变量。构建脚本看到它，就拿它的值当“现在的时间”，不再去读真正的时钟。
> - **确定性（deterministic）**：同样的输入，每次都得到同样的结果，不看时机、不掺随机。

```rust
// 在 build.rs 里：遵照 SOURCE_DATE_EPOCH，让构建可复现
let timestamp = std::env::var("SOURCE_DATE_EPOCH")
    .unwrap_or_else(|_| {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs().to_string())
            .unwrap_or_else(|_| "0".into())
    });
println!("cargo::rustc-env=APP_BUILD_EPOCH={timestamp}");
```

> **最佳做法**：在构建脚本里使用 `SOURCE_DATE_EPOCH`。这样发布构建就能复现（`git-hash + locked deps + deterministic timestamp = same binary`，意思是：同样的 git 哈希 + 锁定的依赖 + 确定不变的时间戳 = 同一个二进制文件），而日常开发的构建照样能拿到实时的时间戳，图个方便。

### 构建流程决策图

```mermaid
flowchart TD
    START["需要编译期干活吗？"] -->|不需要| SKIP["不用写 build.rs"]
    START -->|需要| WHAT{"要做哪一种？"}
    
    WHAT -->|"嵌入元数据"| P1["模式 1<br/>编译期常量"]
    WHAT -->|"编译 C/C++"| P2["模式 2<br/>cc crate"]
    WHAT -->|"生成代码"| P3["模式 3<br/>prost-build / tonic-build"]
    WHAT -->|"链接系统库"| P4["模式 4<br/>pkg-config"]
    WHAT -->|"探测功能"| P5["模式 5<br/>cfg 标志"]
    
    P1 --> RERUN["一定要输出<br/>cargo::rerun-if-changed"]
    P2 --> RERUN
    P3 --> RERUN
    P4 --> RERUN
    P5 --> RERUN
    
    style SKIP fill:#91e5a3,color:#000
    style RERUN fill:#ffd43b,color:#000
    style P1 fill:#e3f2fd,color:#000
    style P2 fill:#e3f2fd,color:#000
    style P3 fill:#e3f2fd,color:#000
    style P4 fill:#e3f2fd,color:#000
    style P5 fill:#e3f2fd,color:#000
```

这张图从上往下读：

- 先问自己：“需要编译期干活吗？”回答“不需要”，就到绿色的框：不用写构建脚本。
- 回答“需要”，就到菱形的分岔口“要做哪一种？”。五条路分别对应本章的模式 1 到模式 5：嵌入元数据、编译 C/C++、生成代码、链接系统库、探测功能。
- 不管走哪一条，最后都汇到黄色的框：一定要输出 `cargo::rerun-if-changed`。

### 🏋️ 练习

#### 🟢 练习 1：给程序盖上版本印章

新建一个最小的 crate，带上一个 `build.rs`，让它把当前的 git 哈希和构建 profile 写进环境变量。在 `main()` 里把它们打印出来。验证一下：debug 构建和 release 构建的输出不一样。

> **📖 名词解释**
> - **构建 profile**：构建的“档位”。最常用的是 `debug`（开发时用，方便查错）和 `release`（发布时用，程序跑得快）。

<details>
<summary>参考答案</summary>

```rust
// build.rs
fn main() {
    println!("cargo::rerun-if-changed=.git/HEAD");
    println!("cargo::rerun-if-changed=build.rs");

    let hash = std::process::Command::new("git")
        .args(["rev-parse", "--short", "HEAD"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|_| "unknown".into());
    println!("cargo::rustc-env=GIT_HASH={hash}");
    println!("cargo::rustc-env=BUILD_PROFILE={}", std::env::var("PROFILE").unwrap_or_default());
}
```

```rust,ignore
// src/main.rs
fn main() {
    println!("{} v{} (git:{} profile:{})",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        env!("GIT_HASH"),
        env!("BUILD_PROFILE"),
    );
}
```

```bash
cargo run          # shows profile:debug
cargo run --release # shows profile:release
```

这两条命令的意思：`cargo run` 按 debug 档构建并运行，会打印 `profile:debug`；加上 `--release` 就按 release 档构建并运行，会打印 `profile:release`。

</details>

#### 🟡 练习 2：按条件使用的系统库

写一个 `build.rs`，用 `pkg-config` 同时探测 `libz` 和 `libpci` 这两个库。每找到一个，就输出一个 `cfg` 标志。在 `main.rs` 里，打印出构建时探测到了哪些库。

<details>
<summary>参考答案</summary>

```toml
# Cargo.toml
[build-dependencies]
pkg-config = "0.3"
```

```rust,ignore
// build.rs
fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    if pkg_config::probe_library("zlib").is_ok() {
        println!("cargo::rustc-cfg=has_zlib");
    }
    if pkg_config::probe_library("libpci").is_ok() {
        println!("cargo::rustc-cfg=has_libpci");
    }
}
```

```rust
// src/main.rs
fn main() {
    #[cfg(has_zlib)]
    println!("✅ zlib detected");
    #[cfg(not(has_zlib))]
    println!("❌ zlib not found");

    #[cfg(has_libpci)]
    println!("✅ libpci detected");
    #[cfg(not(has_libpci))]
    println!("❌ libpci not found");
}
```

参考答案里打印的四句话，意思是：“探测到了 zlib”“没找到 zlib”“探测到了 libpci”“没找到 libpci”。另外，`Cargo.toml` 里 `[build-dependencies]` 这一栏，列的是只有构建脚本才需要的依赖。

</details>

### 关键要点

- `build.rs` 在编译期运行，跑在**主机**（host）上——一定要输出 `cargo::rerun-if-changed`，免得不必要的重新构建
- 编译 C/C++ 要用 `cc` crate（不要直接写 `gcc` 命令）——它能正确处理交叉编译的工具链
- 生成的文件要写到 `OUT_DIR`，绝对不要写到 `src/`——Cargo 不希望源代码在构建过程中被改动
- 对于可有可无的硬件，宁可在运行时探测，也不要在构建时探测
- 要嵌入时间戳，就用 `SOURCE_DATE_EPOCH` 让构建可以复现

---
