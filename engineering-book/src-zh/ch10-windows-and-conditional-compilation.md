# Windows 开发与条件编译 🟡

> **你将学到什么：**
> - 支持 Windows 的几种做法：`windows-sys`/`windows` 这两个 crate、`cargo-xwin`
> - 用 `#[cfg]` 做条件编译——它由编译器检查，而不是由预处理器检查
> - 平台抽象的架构：什么时候用 `#[cfg]` 块就够，什么时候该用 trait
> - 在 Linux 上交叉编译出 Windows 程序
>
> **另请参阅：** [`no_std` 与 feature](ch09-no-std-and-feature-verification.md) —— `cargo-hack` 与 feature 验证 · [交叉编译](ch02-cross-compilation-one-source-many-target.md) —— 交叉编译的通用配置 · [构建脚本](ch01-build-scripts-buildrs-in-depth.md) —— `build.rs` 发出的 `cfg` 标志

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **平台（platform）**：程序运行所在的环境，主要是“哪个操作系统配哪种 CPU”。这一章说的是 Linux 和 Windows 这两个平台。
> - **条件编译（conditional compilation）**：同一份源代码，编给不同的平台时，只把其中一部分编进程序。
> - **`#[cfg(...)]`**：贴在代码上的一张“条件标签”。条件成立，这段代码才编译；不成立，编译器就当它不存在。
> - **预处理器（preprocessor）**：C 和 C++ 里，正式编译之前先做一遍文字替换的那一步。它只认文字，不懂代码。`#[cfg]` 不是这样，它是编译器自己检查的。
> - **crate**：一个“包”，可能是一整个程序，也可能是一个库。`windows-sys` 和 `windows` 是别人写好的两个库，拿来就能用。管下载、编译这些事的是 Cargo，它是 Rust 的管家工具。
> - **feature（功能开关）**：crate 的一种可选功能。在 `Cargo.toml` 里写上了，这部分代码才会编译。
> - **交叉编译（cross-compilation）**：在一种系统上（比如 Linux）编出给另一种系统（比如 Windows）用的程序。

### Windows 支持：平台抽象

先打个比方。

> **💡 生活比喻**
> 一本书要卖给南方和北方的读者。书稿只有一份，但“注意事项”那一节有两个版本：南方版写的是防潮，北方版写的是防冻。印南方版时，只把防潮那一节印进去；印北方版时，只印防冻那一节。读者拿到手，看到的是一本完整的书，根本不知道还有另一节。
>
> 对应到程序里：书稿是你的源代码；南方和北方是 Linux 和 Windows 两个平台；决定印哪一节的，就是 `#[cfg()]` 这张条件标签。

Rust 的 `#[cfg()]` 属性（attribute，贴在代码上、写给编译器看的说明）和 Cargo 的 feature 开关，让同一份代码可以干干净净地同时用在 Linux 和 Windows 上。这个项目在 `platform::run_command` 里已经用上了这个做法：

```rust
// 项目里的真实写法 —— 按平台选用不同的 shell 来执行命令
pub fn exec_cmd(cmd: &str, timeout_secs: Option<u64>) -> Result<CommandResult, CommandError> {
    #[cfg(windows)]
    let mut child = Command::new("cmd")
        .args(["/C", cmd])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    #[cfg(not(windows))]
    let mut child = Command::new("sh")
        .args(["-c", cmd])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    // ……剩下的部分和平台无关……
}
```

`cmd` 是 Windows 自带的命令行程序，`sh` 是 Linux 上常用的命令行程序，这类程序叫 shell：你告诉它一条命令，它去执行。`/C` 和 `-c` 的意思一样，都是“执行后面那条命令，然后退出”。给 Windows 编译时，只编译 `#[cfg(windows)]` 下面那一段；给别的系统编译时，只编译 `#[cfg(not(windows))]` 下面那一段。没被选中的那段，编译器根本不会去编译它。

**可以用的 `cfg` 条件（predicate，也就是“判断条件”）：**

```rust
// 操作系统
#[cfg(target_os = "linux")]         // 只要是 Linux
#[cfg(target_os = "windows")]       // Windows
#[cfg(target_os = "macos")]         // macOS
#[cfg(unix)]                        // Linux、macOS、BSD 系列等
#[cfg(windows)]                     // Windows（简写）

// CPU 架构
#[cfg(target_arch = "x86_64")]      // x86 64 位
#[cfg(target_arch = "aarch64")]     // ARM 64 位
#[cfg(target_arch = "x86")]         // x86 32 位

// 指针宽度（比起写具体的架构，这样写更通用）
#[cfg(target_pointer_width = "64")] // 任何 64 位平台
#[cfg(target_pointer_width = "32")] // 任何 32 位平台

// 环境 / C 库
#[cfg(target_env = "gnu")]          // glibc
#[cfg(target_env = "musl")]         // musl libc
#[cfg(target_env = "msvc")]         // Windows 上的 MSVC

// 字节序
#[cfg(target_endian = "little")]
#[cfg(target_endian = "big")]

// 用 any()、all()、not() 组合
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[cfg(any(target_os = "linux", target_os = "macos"))]
#[cfg(not(windows))]
```

> **📖 名词解释**
> - **架构（architecture）**：CPU 能听懂哪一套指令，可以想成 CPU 的“方言”。`x86_64` 是常见的 64 位 CPU，`aarch64` 是 ARM 的 64 位 CPU，`x86` 是老的 32 位 CPU。
> - **指针宽度（pointer width）**：一个内存地址用多少位来写。64 位平台的地址是 64 位，32 位平台是 32 位。不关心具体是哪种 CPU、只关心“是不是 64 位”的时候，用 `target_pointer_width` 更省事。
> - **字节序（endianness）**：一个占好几个字节的数在内存里怎么摆。先放低位那一头的叫小端（little），先放高位那一头的叫大端（big）。平时用的电脑几乎都是小端。
> - **环境（`target_env`）**：这套工具用的是哪一套底层的 C 函数库。`gnu` 在 Linux 上指的是 glibc，`musl` 是另一套更精简的 C 库，`msvc` 是微软自己的工具链。
> - **MSVC**：微软公司自己做的那套编译工具，Visual Studio 里用的就是它。在 Windows 上，Rust 默认用的也是它，后面还会细讲。
> - **BSD**：另一类操作系统，和 Linux 一样都属于“Unix 一家”。
> - **`all()`、`any()`、`not()`**：把几个条件组合起来。`all(...)` 是“全部成立”，`any(...)` 是“至少一个成立”，`not(...)` 是“取反”。

### `windows-sys` 和 `windows` 这两个 crate

Windows API 是 Windows 操作系统对外开放的一大批函数。想查电源、读硬件信息，都得调用它们。想在自己的代码里直接调用 Windows API，可以这样写：

```toml
# Cargo.toml — use windows-sys for raw FFI (lighter, no abstraction)
[target.'cfg(windows)'.dependencies]
windows-sys = { version = "0.59", features = [
    "Win32_Foundation",
    "Win32_System_Services",
    "Win32_System_Registry",
    "Win32_System_Power",
] }
# NOTE: windows-sys uses semver-incompatible releases (0.48 → 0.52 → 0.59).
# Pin to a single minor version — each release may remove or rename API bindings.
# Check https://github.com/microsoft/windows-rs for the latest version
# before starting a new project.

# Or use the windows crate for safe wrappers (heavier, more ergonomic)
# windows = { version = "0.59", features = [...] }
```

`[target.'cfg(windows)'.dependencies]` 下面的依赖，只在给 Windows 编译时才会带上。`features = [...]` 里列的是想要哪几组 API：基础类型、系统服务、注册表、电源。注释里还有个提醒：`windows-sys` 的各个版本互不兼容（0.48 → 0.52 → 0.59），每个新版本都可能删掉一些 API，或者给它们改名。所以要锁定在一个小版本上；开始新项目之前，先到注释里给的那个网址（windows-rs 的 GitHub 仓库）看看最新版本是哪个。

> **💡 生活比喻**
> 去政务大厅办事，有两种办法。第一种，只领一张窗口清单：每个窗口在哪、要交什么材料都写得清清楚楚，但手续你自己跑，材料填错了也没人拦你。第二种，请一位代办员：他帮你填表，办不成会给你一张写明原因的回执，不过要多付一份工钱。
>
> 对应到程序里：政务大厅是 Windows API；窗口清单是 `windows-sys`，它只列出函数的声明，调用时要写 `unsafe`，对不对全靠你自己把关；代办员是 `windows` crate，它把 API 包成安全的 Rust 写法，出错时给你一个 `Result`，代价是程序更大、编译更慢。

```rust
// src/platform/windows.rs
#[cfg(windows)]
mod win {
    use windows_sys::Win32::System::Power::{
        GetSystemPowerStatus, SYSTEM_POWER_STATUS,
    };

    pub fn get_battery_status() -> Option<u8> {
        let mut status = SYSTEM_POWER_STATUS::default();
        // SAFETY（为什么这里用 unsafe 是安全的）：GetSystemPowerStatus 会往传给它的那块缓冲区里写数据。
        // 这块缓冲区的大小是对的，在内存里的摆放位置也符合要求（对齐）。
        let ok = unsafe { GetSystemPowerStatus(&mut status) };
        if ok != 0 {
            Some(status.BatteryLifePercent)
        } else {
            None
        }
    }
}
```

`GetSystemPowerStatus` 是 Windows 提供的一个函数，用来查询电源状态。`unsafe` 的意思是：在这一小块地方拆掉安全护栏，编译器不再替你把关，出了问题你自己负责。所以上面写了两行 `SAFETY` 注释，说明为什么这里用 `unsafe` 是安全的。Windows 用一个整数表示“成功还是失败”：不是 0 就是成功，所以判断写成 `ok != 0`。函数返回 `Option<u8>`：盒子里可能有电量百分比（`Some`），也可能没有（`None`）。

**`windows-sys` 和 `windows` 这两个 crate 的对比：**

| 方面 | `windows-sys` | `windows` |
|--------|---------------|----------|
| API 风格 | 原始 FFI（调用时要写 `unsafe`） | 安全的 Rust 包装 |
| 程序大小 | 最小（只有 extern 声明） | 更大（多了包装代码） |
| 编译时间 | 快 | 慢一些 |
| 用起来顺不顺手 | C 的风格，安全要自己把关 | 地道的 Rust 风格 |
| 错误处理 | 原始的 `BOOL` / `HRESULT` | `Result<T, windows::core::Error>` |
| 什么时候用 | 性能要紧、只要薄薄一层的场合 | 写应用程序、想用得省事的场合 |

> **📖 名词解释**
> - **FFI（外部函数接口）**：Rust 代码调用别的语言写好的函数（比如 Windows API）的办法。“原始 FFI”就是直接声明那个外部函数，然后自己动手调用。
> - **extern 声明**：一行说明，告诉 Rust“有这么一个函数，名字和参数是这样，它的具体代码在别的库里”。有了声明，链接的时候才能找到它。
> - **包装（wrapper）**：在原始函数外面再包一层自己写的函数，把麻烦的细节藏起来，让调用的人用起来更顺手。
> - **`BOOL` / `HRESULT`**：Windows 表示“真假”和“结果状态”的两种数字类型，是什么意思要你自己去判断。
> - **`Result<T, E>`**：一次操作的成功（`Ok`，里面装着结果 `T`）或失败（`Err`，里面装着错误 `E`）。

### 在 Linux 上交叉编译 Windows 程序

> **💡 生活比喻**
> 北京的工厂想给美国做电器。它不用把厂搬到美国去，只要按美国的插座标准和电压来做，做完运过去就能直接用。
>
> 对应到程序里：北京的工厂是你的 Linux 电脑；美国的插座标准是 Windows 平台的规矩，也就是目标名 `x86_64-pc-windows-gnu` 或 `x86_64-pc-windows-msvc`；“做完运过去就能用”，就是编出一个能在 Windows 上直接运行的 `.exe` 文件。

```bash
# Option 1: MinGW (GNU ABI)
rustup target add x86_64-pc-windows-gnu
sudo apt install gcc-mingw-w64-x86-64
cargo build --target x86_64-pc-windows-gnu
# Produces a .exe — runs on Windows, links against msvcrt

# Option 2: MSVC ABI via xwin (for full MSVC compatibility)
cargo install cargo-xwin
cargo xwin build --target x86_64-pc-windows-msvc
# Uses Microsoft's CRT and SDK headers downloaded automatically

# Option 3: Zig-based cross-compilation
cargo zigbuild --target x86_64-pc-windows-gnu
```

这三个办法的大意：

1. **MinGW（GNU ABI）**：先用 `rustup target add x86_64-pc-windows-gnu` 让 rustup 把这个目标需要的东西装好，再装上 MinGW，然后 `cargo build --target x86_64-pc-windows-gnu`。产出是一个 `.exe`，能在 Windows 上运行，链接的是 `msvcrt`。
2. **用 `cargo-xwin` 走 MSVC ABI**（为了和 MSVC 完全兼容）：`cargo install cargo-xwin`，然后 `cargo xwin build --target x86_64-pc-windows-msvc`。它会自动下载微软的 CRT 和 SDK 头文件。
3. **基于 Zig 的交叉编译**：`cargo zigbuild --target x86_64-pc-windows-gnu`。

> **📖 名词解释**
> - **目标名里的四段**：拿 `x86_64-pc-windows-gnu` 来说，`x86_64` 是 CPU 类型，`pc` 是厂商，`windows` 是操作系统，最后一段是用哪一套工具。两种 Windows 目标只有最后一段不同：一个是 `gnu`，一个是 `msvc`。
> - **rustup**：帮你安装、管理 Rust 工具链的工具。`rustup target add ...` 是让它把某个目标要用的那份标准库下载下来。
> - **MinGW**：一套开源的工具（编译器 GCC、链接器 `ld` 等），名字的意思是“精简版的 GNU for Windows”。不用微软的工具，它也能做出 Windows 程序。
> - **MSVC**：微软自己的那套编译工具（Microsoft Visual C++），Visual Studio 里用的就是它。
> - **ABI（二进制接口）**：编译好的机器码之间互相配合要守的规矩：参数怎么传、函数名字怎么写、用哪个运行时库等等。打个比方，它像螺丝和螺母的螺纹规格：两家工厂的零件，螺纹对得上才拧得到一起，对不上就装不上。
> - **链接器（linker）**：装配工。编译器先把你的代码翻成一个个“零件”，链接器负责把这些零件和用到的库拼在一起，装成一个能运行的程序。MinGW 用的链接器叫 `ld`，微软的叫 `link.exe`；`lld-link` 是 LLVM 工具链里一个可以代替 `link.exe` 的链接器。
> - **C 运行时库（C runtime，简称 CRT）**：一套最基础的工具函数，程序启动、申请内存这些最底层的事要用到它。在 Windows 上它是一个 `.dll` 文件。`msvcrt.dll` 是老的通用版本，每台 Windows 上都有；`ucrtbase.dll` 是微软后来做的新的通用版本。
> - **SDK**：微软给开发者的一套“做 Windows 程序要用的材料”。其中的头文件（header）写着有哪些函数、每个函数怎么调用；库文件（lib）是链接时要用的现成零件。
> - **Zig**：另一门编程语言。它的工具包里带着一个能给很多平台做程序的编译器，`cargo zigbuild` 就是借它来干链接这一步。
> - **`cargo-xwin`**：Cargo 的一个扩展命令。不用 Windows 机器，也不用装 Visual Studio，就能编出 MSVC 版的 Windows 程序。

**Windows 上的 GNU ABI 和 MSVC ABI 对比：**

| 方面 | `x86_64-pc-windows-gnu` | `x86_64-pc-windows-msvc` |
|--------|-------------------------|---------------------------|
| 链接器 | MinGW 的 `ld` | MSVC 的 `link.exe` 或 `lld-link` |
| C 运行时库 | `msvcrt.dll`（通用版） | `ucrtbase.dll`（更现代） |
| 和 C++ 互操作 | GCC 的 ABI | MSVC 的 ABI |
| 能不能从 Linux 交叉编译 | 容易（用 MinGW） | 可以（用 `cargo-xwin`） |
| Windows API 支持 | 完整 | 完整 |
| 调试信息格式 | DWARF | PDB |
| 推荐用在 | 简单的工具、CI 构建 | 要完整接入 Windows 的场合 |

> **📖 名词解释**
> - **互操作（interop）**：你的程序要和别的语言写的代码拼在一起用。这里的 C++ 互操作，说的是和 C++ 写的代码能不能对得上。
> - **调试信息（debug info）**：附在程序里的一份对照表，写着哪条机器指令对应源代码的哪一行，调试工具靠它告诉你程序错在哪里。DWARF 是 Linux 上常用的格式，PDB 是微软的格式。
> - **CI（持续集成）**：每次提交代码，服务器自动帮你编译、测试一遍。

### 条件编译的几种常见写法

**写法 1：按平台挑选模块**

打个比方：一本菜单印了夏季版和冬季版两本，到了哪个季节就上架哪一本。两本的菜名一样，客人照着点就行，不用管后厨用的是哪一季的食材。对应到程序里：两本菜单是 `linux.rs` 和 `windows.rs` 两个模块文件；菜名是它们对外提供的同名函数；上架哪一本，由 `#[cfg(target_os = "...")]` 决定。

```rust
// src/platform/mod.rs —— 按操作系统编译不同的模块
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::*;

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
pub use windows::*;

// 两个模块对外提供的是同一套接口：
// pub fn get_cpu_temperature() -> Result<f64, PlatformError>
// pub fn list_pci_devices() -> Result<Vec<PciDevice>, PlatformError>
```

**写法 2：用 feature 开关控制平台支持**

打个比方：奶茶默认不加珍珠，你勾了“加珍珠”这个选项才会加。这里的 `windows` feature 就是那个选项：不勾，Windows 专用的代码和 `windows-sys` 这个依赖都不会编译。

```toml
# Cargo.toml
[features]
default = ["linux"]
linux = []              # Linux-specific hardware access
windows = ["dep:windows-sys"]  # Windows-specific APIs

[target.'cfg(windows)'.dependencies]
windows-sys = { version = "0.59", features = [...], optional = true }
```

这段 `Cargo.toml` 的意思是：默认打开 `linux` 这个 feature；`windows` 这个 feature 一打开，就把 `windows-sys` 这个依赖带进来。`windows-sys` 还被标成 `optional = true`，意思是“可选的”，不开 feature 时就不编译它。

```rust
// 如果有人没开这个 feature，却想给 Windows 编译，就直接报编译错误：
#[cfg(all(target_os = "windows", not(feature = "windows")))]
compile_error!("Enable the 'windows' feature to build for Windows");
```

`compile_error!` 是 Rust 自带的一个宏：编译到这里，就直接报错，把括号里的那句话显示给写代码的人看。上面那句话的意思是“要给 Windows 编译，请先打开 'windows' feature”。这样，有人忘了开 feature，马上就知道该怎么办。

**写法 3：用 trait 做平台抽象**

trait 就是能力清单：规定“会做哪些事”。一个类型实现了某个 trait，就说明它会做清单上的事。打个比方，万能遥控器：不管是哪个牌子的电视，遥控器上的按键都一样，开机、换台、调音量。遥控器不用知道电视是哪个牌子的；每个牌子的电视里，各有一套电路把“换台键”变成自家的指令。

对应到程序里：遥控器上的按键是 `HardwareAccess` 这张能力清单；各个牌子的电视是 `LinuxHardware` 和 `WindowsHardware`；电视里的那套电路，是各自的那份 `impl HardwareAccess`。

```rust
/// 访问硬件的平台无关接口。
pub trait HardwareAccess {
    type Error: std::error::Error;

    fn read_cpu_temperature(&self) -> Result<f64, Self::Error>;
    fn read_gpu_temperature(&self, gpu_index: u32) -> Result<f64, Self::Error>;
    fn list_pci_devices(&self) -> Result<Vec<PciDevice>, Self::Error>;
    fn send_ipmi_command(&self, cmd: &IpmiCmd) -> Result<IpmiResponse, Self::Error>;
}

#[cfg(target_os = "linux")]
pub struct LinuxHardware;

#[cfg(target_os = "linux")]
impl HardwareAccess for LinuxHardware {
    type Error = LinuxHwError;

    fn read_cpu_temperature(&self) -> Result<f64, Self::Error> {
        // 从 /sys/class/thermal/thermal_zone0/temp 读取
        let raw = std::fs::read_to_string("/sys/class/thermal/thermal_zone0/temp")?;
        Ok(raw.trim().parse::<f64>()? / 1000.0)
    }
    // ...
}

#[cfg(target_os = "windows")]
pub struct WindowsHardware;

#[cfg(target_os = "windows")]
impl HardwareAccess for WindowsHardware {
    type Error = WindowsHwError;

    fn read_cpu_temperature(&self) -> Result<f64, Self::Error> {
        // 通过 WMI（Win32_TemperatureProbe）或者 Open Hardware Monitor 读取
        todo!("WMI temperature query")
    }
    // ...
}

/// 创建适合当前平台的实现
pub fn create_hardware() -> impl HardwareAccess {
    #[cfg(target_os = "linux")]
    { LinuxHardware }
    #[cfg(target_os = "windows")]
    { WindowsHardware }
}
```

`/sys/class/thermal/thermal_zone0/temp` 是 Linux 里记录 CPU 温度的一个文件，温度以千分之一摄氏度为单位，所以代码里除以 1000.0。`todo!(...)` 的意思是“这里还没写，先占个位”：程序跑到这里会停下来报错，所以它只是个占位，不是真正的实现。`create_hardware()` 的返回类型写的是 `impl HardwareAccess`，意思是“返回一个实现了这张能力清单的类型”，具体是哪个类型，由 `#[cfg]` 来选。

### 平台抽象的架构

一个要同时面向多个平台的项目，可以把代码分成三层：

```text
┌──────────────────────────────────────────────────┐
│ Application Logic (platform-independent)          │
│  diag_tool, accel_diag, network_diag, event_log, etc.      │
│  Uses only the platform abstraction trait          │
├──────────────────────────────────────────────────┤
│ Platform Abstraction Layer (trait definitions)    │
│  trait HardwareAccess { ... }                     │
│  trait CommandRunner { ... }                      │
│  trait FileSystem { ... }                         │
├──────────────────────────────────────────────────┤
│ Platform Implementations (cfg-gated)              │
│  ┌──────────────┐  ┌──────────────┐              │
│  │ Linux impl   │  │ Windows impl │              │
│  │ /sys, /proc  │  │ WMI, Registry│              │
│  │ ipmitool     │  │ ipmiutil     │              │
│  │ lspci        │  │ devcon       │              │
│  └──────────────┘  └──────────────┘              │
└──────────────────────────────────────────────────┘
```

> **💡 生活比喻**
> 一家连锁餐厅：前台只照着一本统一的菜谱办事，菜谱上写着有哪些菜、每道菜要达到什么标准；后厨各个城市各不相同，但都得按菜谱把菜做出来。前台换了城市也不用重新培训，因为菜谱没变。
>
> 对应到程序里：前台是第一层“应用逻辑”；统一菜谱是第二层“平台抽象层”，也就是各个 trait 的定义；各地的后厨是第三层“平台实现”，Linux 一套，Windows 一套。

这张图从上往下是三层：

- **应用逻辑（和平台无关）**：`diag_tool`、`accel_diag`、`network_diag`、`event_log` 这些模块。它们只用平台抽象 trait，不碰任何平台细节。
- **平台抽象层（trait 的定义）**：`trait HardwareAccess { ... }`、`trait CommandRunner { ... }`、`trait FileSystem { ... }`。
- **平台实现（由 `cfg` 开关控制）**：Linux 实现用的是 `/sys`、`/proc`、`ipmitool`、`lspci`；Windows 实现用的是 WMI、注册表（Registry）、`ipmiutil`、`devcon`。

> **📖 名词解释**
> - **WMI**：Windows 自带的一套“查系统信息”的接口，硬件和系统设置都能用它来问。
> - **注册表（Registry）**：Windows 存放系统设置的地方，像一本分层级的账本。
> - **IPMI 和 `ipmitool`、`ipmiutil`**：IPMI 是服务器主板上一套专门用来管理的接口，操作系统没开机也能用它查硬件状态、发管理命令；`ipmitool` 和 `ipmiutil` 是分别用在 Linux 和 Windows 上、跟它打交道的命令行工具。
> - **`lspci`、`devcon`**：Linux 上列出 PCI 设备的命令，和 Windows 上管理设备的命令行工具。

**测试这层抽象**：单元测试时，做一个 Mock（替身）来实现平台 trait：

```rust
#[cfg(test)]
mod tests {
    use super::*;

    struct MockHardware {
        cpu_temp: f64,
        gpu_temps: Vec<f64>,
    }

    impl HardwareAccess for MockHardware {
        type Error = std::io::Error;

        fn read_cpu_temperature(&self) -> Result<f64, Self::Error> {
            Ok(self.cpu_temp)
        }

        fn read_gpu_temperature(&self, index: u32) -> Result<f64, Self::Error> {
            self.gpu_temps.get(index as usize)
                .copied()
                .ok_or_else(|| std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    format!("GPU {index} not found")
                ))
        }

        fn list_pci_devices(&self) -> Result<Vec<PciDevice>, Self::Error> {
            Ok(vec![]) // 替身返回一张空名单
        }

        fn send_ipmi_command(&self, _cmd: &IpmiCmd) -> Result<IpmiResponse, Self::Error> {
            Ok(IpmiResponse::default())
        }
    }

    #[test]
    fn test_thermal_check_with_mock() {
        let hw = MockHardware {
            cpu_temp: 75.0,
            gpu_temps: vec![82.0, 84.0],
        };
        let result = run_thermal_diagnostic(&hw);
        assert!(result.is_ok());
    }
}
```

替身就像拍电影时的替身演员：戏里还是那个角色，但动手的不是本人。测试里不去碰真的硬件，而是让 `MockHardware` 假装自己是硬件：你问它 CPU 温度，它就回答你事先填好的 75.0。这样，没有真的服务器，也能测试 `run_thermal_diagnostic` 这样的诊断逻辑。

### 实际应用：Linux 优先，随时能上 Windows

这个项目已经有一部分做到了“随时能上 Windows”。用 [`cargo-hack`](ch09-no-std-and-feature-verification.md) 把所有 feature 组合都验证一遍，再用[交叉编译](ch02-cross-compilation-one-source-many-target.md)在 Linux 上测试 Windows 版本：

**已经做到的：**
- `platform::run_command` 用 `#[cfg(windows)]` 来选择用哪个 shell
- 测试用 `#[cfg(windows)]` / `#[cfg(not(windows))]` 给不同平台配上合适的测试命令

**要支持 Windows，建议按这条路一步步来：**

```text
Phase 1: Extract platform abstraction trait (current → 2 weeks)
  ├─ Define HardwareAccess trait in core_lib
  ├─ Wrap current Linux code behind LinuxHardware impl
  └─ All diagnostic modules depend on trait, not Linux specifics

Phase 2: Add Windows stubs (2 weeks)
  ├─ Implement WindowsHardware with TODO stubs
  ├─ CI builds for x86_64-pc-windows-msvc (compile check only)
  └─ Tests pass with MockHardware on all platforms

Phase 3: Windows implementation (ongoing)
  ├─ IPMI via ipmiutil.exe or OpenIPMI Windows driver
  ├─ GPU via accel-mgmt (accel-api.dll) — same API as Linux
  ├─ PCIe via Windows Setup API (SetupDiEnumDeviceInfo)
  └─ NIC via WMI (Win32_NetworkAdapter)
```

上面的计划分三个阶段：

1. **第 1 阶段：抽出平台抽象 trait**（现在 → 2 周）。在 `core_lib` 里定义 `HardwareAccess` trait；把现在的 Linux 代码包进 `LinuxHardware` 这个实现里；所有诊断模块都只依赖 trait，不依赖 Linux 的细节。
2. **第 2 阶段：加上 Windows 的占位实现**（2 周）。实现 `WindowsHardware`，里面先放满 TODO 占位；CI 里加上 `x86_64-pc-windows-msvc` 的构建（只检查能不能编译）；在所有平台上，测试都靠 `MockHardware` 通过。
3. **第 3 阶段：真正实现 Windows**（持续进行）。IPMI 用 `ipmiutil.exe` 或 OpenIPMI 的 Windows 驱动；GPU 用 `accel-mgmt`（`accel-api.dll`），和 Linux 上是同一套 API；PCIe 用 Windows 的 Setup API（`SetupDiEnumDeviceInfo`）；网卡用 WMI（`Win32_NetworkAdapter`）。

**CI 里要加的跨平台配置：**

```yaml
# Add to CI matrix
- target: x86_64-pc-windows-msvc
  os: windows-latest
  name: windows-x86_64
```

这段配置要加到 CI 的构建矩阵（matrix）里。矩阵的意思是让 CI 同时在好几个平台上各跑一遍。这一项说的是：目标是 `x86_64-pc-windows-msvc`，机器用 `windows-latest`（最新版 Windows 的机器），这一项的名字叫 `windows-x86_64`。

这样，就算 Windows 版还没完全做好，也能保证代码在 Windows 上编译得过——`cfg` 写错了，能早点发现。

> **关键洞察**：抽象不用第一天就做到完美。先在叶子函数（leaf function，调用关系最末端、直接干活的那层小函数，`exec_cmd` 就是）里写 `#[cfg]` 块；等到有了两个或更多平台实现，再重构成 trait。过早抽象，比 `#[cfg]` 块还糟。

### 条件编译怎么选：一张决策树

```mermaid
flowchart TD
    START["有平台专用的代码吗？"] --> HOW_MANY{"要支持几个平台？"}
    
    HOW_MANY -->|"2 个（Linux + Windows）"| CFG_BLOCKS["在叶子函数里<br/>用 #[cfg] 块"]
    HOW_MANY -->|"3 个及以上"| TRAIT_APPROACH["平台 trait<br/>+ 每个平台一份实现"]
    
    CFG_BLOCKS --> WINAPI{"要用 Windows API 吗？"}
    WINAPI -->|"只用一点"| WIN_SYS["windows-sys<br/>原始 FFI 绑定"]
    WINAPI -->|"用得多（COM 等）"| WIN_RS["windows crate<br/>安全的、地道的包装"]
    WINAPI -->|"不用<br/>（只写 #[cfg]）"| NATIVE["cfg(windows)<br/>cfg(unix)"]
    
    TRAIT_APPROACH --> CI_CHECK["cargo-hack<br/>--each-feature"]
    CFG_BLOCKS --> CI_CHECK
    CI_CHECK --> XCOMPILE["在 CI 里交叉编译<br/>cargo-xwin 或<br/>原生 runner"]
    
    style CFG_BLOCKS fill:#91e5a3,color:#000
    style TRAIT_APPROACH fill:#ffd43b,color:#000
    style WIN_SYS fill:#e3f2fd,color:#000
    style WIN_RS fill:#e3f2fd,color:#000
```

把这张图翻译成大白话：

1. 从“有平台专用的代码吗？”这一格出发。
2. 再问：要支持几个平台？只有 2 个（Linux 和 Windows），就在叶子函数里用 `#[cfg]` 块；有 3 个及以上，就用平台 trait，每个平台一份实现。
3. 如果走的是 `#[cfg]` 块这条路，还要问：要用 Windows API 吗？只用一点，就用 `windows-sys`（原始的 FFI 绑定）；用得多（比如要用 COM），就用 `windows` crate（安全的、地道的包装）；完全不用，就只写 `cfg(windows)` 和 `cfg(unix)`。
4. 两条路最后都汇到同一处：用 `cargo-hack --each-feature` 把每个 feature 都检查一遍，再在 CI 里交叉编译——用 `cargo-xwin`，或者用原生的 runner。

> **📖 名词解释**
> - **绑定（binding）**：把别的语言里的函数“翻译”成 Rust 认得的声明。有了绑定，Rust 代码才能调用 Windows API。
> - **COM**：Windows 里的一套对象接口技术，很多复杂的 Windows 功能都通过它来用。
> - **原生 runner**：CI 上真的 Windows 机器。不用交叉编译，直接在它上面编译。

### 🏋️ 练习

#### 🟢 练习 1：按平台切换的模块

写一个模块，给 `get_hostname()` 这个函数做两份实现：一份用 `#[cfg(unix)]`，一份用 `#[cfg(windows)]`。用 `cargo check` 和 `cargo check --target x86_64-pc-windows-msvc` 验证两份都能编译通过。

<details>
<summary>参考答案</summary>

```rust
// src/hostname.rs
#[cfg(unix)]
pub fn get_hostname() -> String {
    use std::fs;
    fs::read_to_string("/etc/hostname")
        .unwrap_or_else(|_| "unknown".to_string())
        .trim()
        .to_string()
}

#[cfg(windows)]
pub fn get_hostname() -> String {
    use std::env;
    env::var("COMPUTERNAME").unwrap_or_else(|_| "unknown".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hostname_is_not_empty() {
        let name = get_hostname();
        assert!(!name.is_empty());
    }
}
```

```bash
# Verify Linux compilation
cargo check

# Verify Windows compilation (cross-check)
rustup target add x86_64-pc-windows-msvc
cargo check --target x86_64-pc-windows-msvc
```

`cargo check` 只检查代码能不能编译通过，不生成程序，所以比 `cargo build` 快。Unix 系统上，电脑的名字存在文件 `/etc/hostname` 里；Windows 上则放在环境变量 `COMPUTERNAME` 里。读不到就返回 `unknown`。先确认在 Linux 上能编译，再给 Windows 目标检查一遍（交叉检查）。

</details>

#### 🟡 练习 2：用 cargo-xwin 交叉编译 Windows 程序

安装 `cargo-xwin`，在 Linux 上给 `x86_64-pc-windows-msvc` 编译一个简单的可执行程序。验证产出的文件是一个 `.exe`。

<details>
<summary>参考答案</summary>

```bash
cargo install cargo-xwin
rustup target add x86_64-pc-windows-msvc

cargo xwin build --release --target x86_64-pc-windows-msvc
# Downloads Windows SDK headers/libs automatically

file target/x86_64-pc-windows-msvc/release/my-binary.exe
# Output: PE32+ executable (console) x86-64, for MS Windows

# You can also test with Wine:
wine target/x86_64-pc-windows-msvc/release/my-binary.exe
```

`cargo xwin build --release --target x86_64-pc-windows-msvc` 会自动下载 Windows SDK 的头文件和库。`file` 命令会告诉你一个文件是什么类型，这里输出 `PE32+ executable (console) x86-64, for MS Windows`，意思是“给 64 位 Windows 用的控制台程序”，也就是 `.exe`。还可以用 Wine 试跑：Wine 是 Linux 上一个能直接运行 Windows 程序的工具。

</details>

### 关键要点

- 先在叶子函数里用 `#[cfg]` 块；等到三个或更多平台的代码开始分叉，才重构成 trait
- `windows-sys` 用来做原始的 FFI；`windows` crate 提供安全的、地道的 Rust 包装
- `cargo-xwin` 能在 Linux 上交叉编译出 Windows MSVC ABI 的程序——不需要 Windows 机器
- 就算你只在 Linux 上发布，CI 里也一定要检查 `--target x86_64-pc-windows-msvc`
- 把 `#[cfg]` 和 Cargo 的 feature 结合起来，可以做成可选的平台支持（比如 `feature = "windows"`）

---
