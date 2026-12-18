# `no_std`（不带标准库）和功能开关（feature）的验证 🔴

> **你将学到什么：**
> - 用 `cargo-hack` 系统地验证功能开关的各种组合
> - Rust 的三层：`core`、`alloc`、`std` 有什么不同，什么时候该用哪一层
> - 搭建 `no_std` 的 crate，自己写 panic 处理函数（panic handler）和分配器（allocator）
> - 在主机（host）上测试 `no_std` 代码，以及用 QEMU 来测试
>
> **另请参阅：** [Windows 与条件编译](ch10-windows-and-conditional-compilation.md) — 这个话题里讲“平台”的那一半 · [交叉编译](ch02-cross-compilation-one-source-many-target.md) — 交叉编译到 ARM 和嵌入式目标 · [Miri 与消毒器（Sanitizer）](ch05-miri-valgrind-and-sanitizers-verifying-u.md) — 在 `no_std` 环境里验证 `unsafe` 代码 · [构建脚本](ch01-build-scripts-buildrs-in-depth.md) — `build.rs` 发出的 `cfg` 标志

Rust 哪儿都能跑：小到 8 位的单片机，大到云端的服务器。这一章讲的是地基：用 `#![no_std]` 把标准库拆掉，再验证你的功能开关组合真的能编译通过。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **标准库（standard library，`std`）**：Rust 自带的大工具箱，里面全是现成的工具：读写文件、联网、开线程、看时间等等。
> - **`no_std`（不带标准库）**：写程序时声明“这个大工具箱我不要了”，只带上最小的一部分。小芯片上没有操作系统，带不动整个工具箱，就得这样。
> - **功能开关（feature）**：写在 `Cargo.toml` 里的一种开关。用你这个 crate 的人可以按需打开或关掉某几项功能，编译器只编译被打开的那部分代码。
> - **条件编译（conditional compilation）**：用 `#[cfg(...)]` 给代码贴上“满足某个条件才编译”的标签。条件不满足，这段代码就当不存在。
> - **crate**：Rust 里的一个“包”，可能是一整个程序，也可能是一个库。
> - **单片机（microcontroller）**：一块芯片就是一台极简单的小计算机，常用在电器和设备里。
> - **嵌入式（embedded）**：写在洗衣机、汽车、传感器这类设备的小芯片上的程序。那里通常没有操作系统，资源很少。
> - **主机（host）**：你写程序、编译程序用的这台电脑。
> - **QEMU**：一个模拟器程序，能在你的电脑上假扮成另一种芯片的电脑，让你不用真硬件也能试程序。
> - **CI（持续集成，Continuous Integration）**：每次提交代码后，自动帮你编译、跑测试的“质检流水线”。

### 用 `cargo-hack` 检查功能开关的各种组合

> **💡 生活比喻**
> 想象一台洗衣机，有“加热”“烘干”“快洗”三个按钮。每个按钮**单独**按，你都试过，机器正常。可是“加热”和“快洗”一起按呢？三个一起按呢？没试过的组合，就可能有毛病。更麻烦的是：每多一个按钮，组合的总数就翻一倍——3 个按钮有 8 种组合，8 个按钮就是 256 种。
>
> 对应到程序里：按钮是功能开关；“单独按”是 `--each-feature`；“所有组合全试一遍”是 `--feature-powerset`；“机器出毛病”是编译不通过。

[`cargo-hack`](https://github.com/taiki-e/cargo-hack) 这个工具会把功能开关的各种组合一条一条、有系统地都试一遍。只要 crate 里有 `#[cfg(...)]` 代码，它就必不可少：

```bash
# Install
cargo install cargo-hack

# Check that every feature compiles individually
cargo hack check --each-feature --workspace

# The nuclear option: test ALL feature combinations (exponential!)
# Only practical for crates with <8 features.
cargo hack check --feature-powerset --workspace

# Practical compromise: test each feature alone + all features + no features
cargo hack check --each-feature --workspace --no-dev-deps
cargo check --workspace --all-features
cargo check --workspace --no-default-features
```

这几条命令的意思：先安装。`--each-feature` 是把每个功能开关**单独**打开，检查它能不能编译。`--feature-powerset` 是“核弹级的办法”：所有组合全试一遍，数量是指数级的，只适合功能开关少于 8 个的 crate。最后三条是实用的折中办法：每个开关单独试一遍，再把“全部打开”和“全部关闭”各试一次。

**这对项目为什么重要：**

如果你加了和平台有关的功能开关（`linux`、`windows`、`direct-ipmi`、`direct-accel-api`），`cargo-hack` 能抓出那些会出问题的组合：

```toml
# Example: features that gate platform code
[features]
default = ["linux"]
linux = []                          # Linux-specific hardware access
windows = ["dep:windows-sys"]       # Windows-specific APIs
direct-ipmi = []                    # unsafe IPMI ioctl (ch05)
direct-accel-api = []                    # unsafe accel-mgmt FFI (ch05)
```

这个例子里，每个开关管着一块平台专属的代码：`linux` 是 Linux 下的硬件访问，`windows` 是 Windows 专属的接口，`direct-ipmi` 和 `direct-accel-api` 是第 5 章讲过的 `unsafe` 代码（分别用到 IPMI 的 ioctl 和 accel-mgmt 的 FFI）。默认只打开 `linux`。

```bash
# Verify all features compile in isolation AND together
cargo hack check --each-feature -p diag_tool
# Catches: "feature 'windows' doesn't compile without 'direct-ipmi'"
# Catches: "#[cfg(feature = \"linux\")] has a typo — it's 'lnux'"
```

这条命令会验证：每个功能开关单独打开、以及全部一起打开时，都能编译通过。它能抓出两类问题：某个功能开关（这里是 `windows`）离开另一个开关（这里是 `direct-ipmi`）就编译不过；或者 `#[cfg(feature = "lnux")]` 里拼错了字——把 `linux` 写成了 `lnux`。

**接进 CI：**

```yaml
# Add to CI pipeline (fast — just compilation checks)
- name: Feature matrix check
  run: cargo hack check --each-feature --workspace --no-dev-deps
```

这一步加在 CI 流水线里，只做编译检查，所以很快。

> **经验法则**：只要一个 crate 有两个或更多的功能开关，就在 CI 里跑 `cargo hack check --each-feature`。`--feature-powerset` 只留给功能开关少于 8 个的核心库 crate —— 它是指数级的（$2^n$ 种组合，n 是功能开关的个数）。

### `no_std`：什么时候用，为什么要用

> **💡 生活比喻**
> 标准库 `std` 像一只塞得满满的大工具箱，什么工具都有。可它有个前提：你家里得有水有电。要是你要去一座没水没电的荒岛，整只工具箱根本派不上用场。这时你只能说：“大工具箱我不带了，只带口袋里那把小刀。”
>
> 对应到程序里：大工具箱是 `std`；“水和电”是操作系统提供的服务；荒岛是没有操作系统的设备，比如洗衣机里的小芯片；那把小刀是 `core`，它不靠操作系统，到哪里都能用。

`#![no_std]` 是在告诉编译器：“不要把标准库链接（link）进来。”（链接是最后一步：把你的代码和要用到的库拼成一个完整的程序。）这样一来，你的 crate 只能用 `core`；需要的话，也可以再加上 `alloc`。为什么会想这么做？

| 场景 | 为什么用 `no_std` |
|----------|-------------|
| 嵌入式固件（ARM Cortex-M、RISC-V） | 没有操作系统，没有堆，没有文件系统 |
| UEFI 诊断工具 | 处在开机前的环境里，没有操作系统的接口（API）可用 |
| 内核模块 | 内核空间里用不了给用户空间准备的 `std` |
| WebAssembly（WASM） | 让程序文件尽量小，不依赖操作系统 |
| 引导程序（bootloader） | 在任何操作系统出现之前就要运行 |
| 带 C 接口的共享库 | 不让调用它的程序背上 Rust 运行时 |

> **📖 名词解释**
> - **固件（firmware）**：存在设备芯片里、一通电就运行的软件。
> - **ARM Cortex-M、RISC-V**：两种常用在小芯片上的处理器类型。
> - **UEFI**：电脑开机时最先运行的那套固件，负责检查硬件，再把操作系统启动起来。它运行的时候，操作系统还没上场。
> - **内核模块（kernel module）**：可以装进操作系统内核里运行的一段代码。内核是操作系统的核心。
> - **内核空间 / 用户空间**：普通程序住在“用户空间”，做大事都得请内核帮忙；内核自己住的地方叫“内核空间”。两边用的工具不一样，所以给用户空间准备的 `std`，内核里用不了。
> - **WebAssembly（WASM）**：一种通用的程序打包格式，同一份程序可以放到很多不同的环境里运行。
> - **引导程序（bootloader）**：开机后最先运行的小程序，负责把操作系统装进内存。
> - **运行时（runtime）**：程序背后默默帮忙的一套代码，比如管理内存。带 C 接口的库如果拖上 Rust 运行时，调用它的程序就得多背一份。

**对硬件诊断来说**，做下面这几样东西时就会用到 `no_std`：

- 基于 UEFI 的开机前诊断工具（在操作系统加载之前运行）
- BMC 固件诊断（跑在资源很有限的 ARM SoC 上）
- 内核级的 PCIe 诊断（做成内核模块，或者 eBPF 探针）

> **📖 名词解释**
> - **BMC（基板管理控制器）**：服务器主板上一块专门管“健康状况”的小芯片，有自己的处理器和固件。
> - **SoC（片上系统）**：把处理器、内存等零件都做进一块芯片里。
> - **PCIe**：电脑里连接高速设备的一种接口标准。
> - **eBPF 探针**：塞进 Linux 内核里运行的一小段检查程序。

### `core`、`alloc`、`std`：三层零件

> **💡 生活比喻**
> 程序的内存可以想成两个地方。**栈**是手边的文具盒：拿取快、空间小、用完即收。**堆**是仓库：空间大，但要登记，找起来慢一点。要用仓库，就得有一位仓库管理员：你说“要放多大的一箱”，他划一块地方给你；你说“这箱不要了”，他登记收回。
>
> 对应到程序里：仓库是**堆（heap）**；仓库管理员是**分配器（allocator）**。`Vec`、`String` 这些东西装的东西多少不固定，得放进仓库，所以离不开管理员。

三层零件可以这样记：`core` 是那把小刀，永远带在身上；`alloc` 是要用仓库的那一包工具，得先请到仓库管理员；`std` 是整只大工具箱，得有水和电（操作系统）才打得开。下面这张图是英文的，看不懂没关系，图后面有中文说明：

```text
┌─────────────────────────────────────────────────────────────┐
│ std                                                         │
│  Everything in core + alloc, PLUS:                          │
│  • File I/O (std::fs, std::io)                              │
│  • Networking (std::net)                                    │
│  • Threads (std::thread)                                    │
│  • Time (std::time)                                         │
│  • Environment (std::env)                                   │
│  • Process (std::process)                                   │
│  • OS-specific (std::os::unix, std::os::windows)            │
├─────────────────────────────────────────────────────────────┤
│ alloc          (available with #![no_std] + extern crate    │
│                 alloc, if you have a global allocator)       │
│  • String, Vec, Box, Rc, Arc                                │
│  • BTreeMap, BTreeSet                                       │
│  • format!() macro                                          │
│  • Collections and smart pointers that need heap            │
├─────────────────────────────────────────────────────────────┤
│ core           (always available, even in #![no_std])        │
│  • Primitive types (u8, bool, char, etc.)                    │
│  • Option, Result                                           │
│  • Iterator, slice, array, str (slices, not String)         │
│  • Traits: Clone, Copy, Debug, Display, From, Into          │
│  • Atomics (core::sync::atomic)                             │
│  • Cell, RefCell (core::cell)  — Pin (core::pin)            │
│  • core::fmt (formatting without allocation)                │
│  • core::mem, core::ptr (low-level memory operations)       │
│  • Math: core::num, basic arithmetic                        │
└─────────────────────────────────────────────────────────────┘
```

图里讲的是：三层是**一层套一层**的，上面一层包含下面各层的全部东西。

- **`std`**（最上面一层）：`core` 和 `alloc` 里的全部东西，再加上文件读写（`std::fs`、`std::io`）、网络（`std::net`）、线程（`std::thread`）、时间（`std::time`）、环境（`std::env`）、进程（`std::process`），以及各个操作系统专属的东西（`std::os::unix`、`std::os::windows`）。
- **`alloc`**（中间一层）：在 `#![no_std]` 里写上 `extern crate alloc`，并且有一个全局分配器，就能用。里面有 `String`、`Vec`、`Box`、`Rc`、`Arc`、`BTreeMap`、`BTreeSet`、`format!()` 宏，以及所有需要堆的集合和智能指针。
- **`core`**（最下面一层）：永远都在，连 `#![no_std]` 里也有。里面有基本类型（`u8`、`bool`、`char` 等）、`Option`、`Result`、`Iterator`、slice、array、`str`（是字符串切片，不是 `String`）、各种 trait（`Clone`、`Copy`、`Debug`、`Display`、`From`、`Into`）、原子操作（`core::sync::atomic`）、`Cell` 和 `RefCell`（`core::cell`）、`Pin`（`core::pin`）、`core::fmt`（不用堆也能给文字排版）、`core::mem` 和 `core::ptr`（底层的内存操作）、数学（`core::num` 和基本的四则运算）。

> **📖 名词解释**
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。
> - **进程（process）**：一个正在运行的程序。
> - **环境（`std::env`）**：操作系统在程序启动时交给它的一些信息，比如叫作“环境变量”的那些设置。
> - **智能指针**：带额外管理功能的收纳盒，比如 `Box`、`Rc`、`Arc`。
> - **宏**：会写代码的代码，像印章：编译之前替你盖出一模一样的一段代码。`format!()` 就是把文字排版成一个 `String` 的宏。

**不用 `std`，你会失去什么：**

- 没有 `HashMap`（它需要一个哈希器（hasher）——改用 `alloc` 里的 `BTreeMap`，或者 `hashbrown` 这个 crate）
- 没有 `println!()`（它要往标准输出（stdout）写字——改用 `core::fmt::Write`，把文字写进一块缓冲区）
- 没有 `std::error::Error`（从 Rust 1.81 起，它已经在 `core` 里正式提供了，但很多生态还没迁移过去）
- 没有文件读写，没有网络，没有线程（除非所用平台的 HAL 提供了这些）
- 没有 `Mutex`（改用 `spin::Mutex`，或者平台自带的锁）

> **📖 名词解释**
> - **哈希器（hasher）**：`HashMap` 内部用来算“这个元素该放进哪个格子”的小工具。
> - **标准输出（stdout）**：程序往外写字的“默认出口”，平时就是屏幕上的那个窗口。
> - **缓冲区（buffer）**：事先准备好的一块内存，先把文字写进去，再一起拿去用。
> - **HAL（硬件抽象层）**：专门跟某块硬件打交道的一层代码，把“怎么操作这块芯片”包装成统一的用法。
> - **`Mutex`**：一间一次只能进一个人的房间：进去拿钥匙（加锁），出来把钥匙还回去（解锁）。`spin::Mutex` 是 `spin` 这个 crate 提供的版本。

### 搭建一个 `no_std` crate

下面是一个 `no_std` 库 crate 的骨架。它默认只用 `core`，想用堆也可以自己打开：

```rust
// src/lib.rs —— 一个 no_std 库 crate
#![no_std]

// 可选：想用堆分配，就写上这一行
extern crate alloc;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

/// 从温度传感器读来的一次温度值。
/// 这个结构体在哪里都能用 —— 从裸机（没有操作系统的芯片）到 Linux。
#[derive(Clone, Copy, Debug)]
pub struct Temperature {
    /// 传感器的原始读数（常见的 I2C 传感器里，最低位每加 1，温度就变 0.0625°C）
    raw: u16,
}

impl Temperature {
    pub const fn from_raw(raw: u16) -> Self {
        Self { raw }
    }

    /// 换算成摄氏度（用整数来算小数，叫“定点数”；这样就不需要浮点运算单元 FPU）
    pub const fn millidegrees_c(&self) -> i32 {
        (self.raw as i32) * 625 / 10 // 精度是 0.0625°C
    }

    pub fn degrees_c(&self) -> f32 {
        self.raw as f32 * 0.0625
    }
}

impl fmt::Display for Temperature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let md = self.millidegrees_c();
        // 温度在 -0.999°C 到 -0.001°C 之间时，要把负号处理对：
        // 这时 md / 1000 等于 0，可数值其实是负的。
        if md < 0 && md > -1000 {
            write!(f, "-0.{:03}°C", (-md) % 1000)
        } else {
            write!(f, "{}.{:03}°C", md / 1000, (md % 1000).abs())
        }
    }
}

/// 解析用空格隔开的一串温度值。
/// 用到了 alloc —— 所以需要一个全局分配器。
pub fn parse_temperatures(input: &str) -> Vec<Temperature> {
    input
        .split_whitespace()
        .filter_map(|s| s.parse::<u16>().ok())
        .map(Temperature::from_raw)
        .collect()
}

/// 不申请内存，直接把文字排版写进一块缓冲区。
/// 在只有 core 的环境里也能用（没有 alloc，没有堆）。
pub fn format_temp_into(temp: &Temperature, buf: &mut [u8]) -> usize {
    use core::fmt::Write;
    struct SliceWriter<'a> {
        buf: &'a mut [u8],
        pos: usize,
    }
    impl<'a> Write for SliceWriter<'a> {
        fn write_str(&mut self, s: &str) -> fmt::Result {
            let bytes = s.as_bytes();
            let remaining = self.buf.len() - self.pos;
            if bytes.len() > remaining {
                // 缓冲区满了 —— 要报错，不能悄悄把文字截断。
                // 调用方可以检查返回的 pos，看是不是只写进去了一部分。
                return Err(fmt::Error);
            }
            self.buf[self.pos..self.pos + bytes.len()].copy_from_slice(bytes);
            self.pos += bytes.len();
            Ok(())
        }
    }
    let mut w = SliceWriter { buf, pos: 0 };
    let _ = write!(w, "{}", temp);
    w.pos
}
```

这段代码最值得记住的有两点：

- `#![no_std]` 写在文件最上面，整个 crate 就此告别 `std`。想用堆，得自己加上 `extern crate alloc;`，而且运行这个程序的人还得提供一个全局分配器。
- 同样是“把温度变成文字”，有两种写法：一种用堆（需要 `alloc`），一种不用堆（直接写进一块缓冲区）。只有 `core` 的环境里，只能用后一种。

```toml
# Cargo.toml for a no_std crate
[package]
name = "thermal-sensor"
version = "0.1.0"
edition = "2021"

[features]
default = ["alloc"]
alloc = []    # Enable Vec, String, etc.
std = []      # Enable full std (implies alloc)

[dependencies]
# Use no_std-compatible crates
serde = { version = "1.0", default-features = false, features = ["derive"] }
# ↑ default-features = false drops std dependency!
```

这个 `Cargo.toml` 里有两个关键的地方：功能开关默认打开 `alloc`；声明依赖 `serde` 时写了 `default-features = false`，意思是“不要它默认打开的那组功能”——这一句把 `std` 依赖去掉了。

> **关键要点：crate 的通用做法**：很多常用的 crate（`serde`、`log`、`rand`、`embedded-hal`）都支持 `no_std`，办法就是写上 `default-features = false`。在一个 `no_std` 的环境里用某个依赖之前，一定要先查清楚它要不要 `std`。注意，有些 crate（比如 `regex`）至少需要 `alloc`，在只有 `core` 的环境里用不了。

### 自己写 panic 处理函数和分配器

程序遇到处理不了的错误时会“紧急刹车”，这在 Rust 里叫 panic。平时有 `std` 在，踩下刹车以后的事它全包了。可是在 `#![no_std]` 里，没人替你包。

> **📖 名词解释**
> - **panic（崩溃）**：程序遇到处理不了的错误时的紧急刹车。
> - **panic 处理函数（panic handler）**：踩下紧急刹车之后要执行的那段代码。
> - **栈展开（stack unwinding）**：平时 panic 之后，程序一层一层地从函数里退出来，顺手把东西收拾干净。`no_std` 环境里一般没有这套东西。
> - **全局分配器（global allocator）**：整个程序共用的那一位“仓库管理员”。谁想往堆里放东西，或者把东西从堆里拿走，都找它。
> - **未定义行为（UB，undefined behavior）**：程序违反了规矩以后，编译器对接下来会发生的事不做任何保证。

在 `#![no_std]` 的可执行程序（binary，不是库）里，你必须自己提供一个 panic 处理函数；如果要用堆，还要提供一个全局分配器：

```rust
// src/main.rs —— 一个 no_std 可执行程序（比如 UEFI 诊断工具）
#![no_std]
#![no_main]

extern crate alloc;

use core::panic::PanicInfo;

// 必须写：panic 的时候做什么（这里没有栈展开可用）
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    // 在嵌入式里：让 LED 灯闪，往串口（UART）写几个字，然后停住
    // 在 UEFI 里：往控制台写字，然后停住
    // 最省事的写法：原地无限循环
    loop {
        core::hint::spin_loop();
    }
}

// 要用 alloc 就必须写：提供一个全局分配器
use alloc::alloc::{GlobalAlloc, Layout};

struct BumpAllocator {
    // 给嵌入式 / UEFI 用的简单 bump 分配器
    // 真要用的时候，请用 `linked_list_allocator` 或 `embedded-alloc` 这样的现成 crate
}

// 警告：这只是个占位的空壳，干不了活！调用 alloc() 会返回空指针（null），
// 程序立刻陷入未定义行为（UB）——全局分配器的规矩要求：申请的大小不是 0 时，
// 必须返回不为空的地址。真正的代码里，请用一个成熟的分配器 crate：
//   - embedded-alloc（嵌入式目标）
//   - linked_list_allocator（UEFI / 操作系统内核）
//   - talc（通用的 no_std 场景）
unsafe impl GlobalAlloc for BumpAllocator {
    /// # 安全要求
    /// Layout 的大小必须不是 0。这里返回的是空指针（null），只是占位 —— 一调用就会崩溃。
    unsafe fn alloc(&self, _layout: Layout) -> *mut u8 {
        // 只是占位 —— 会崩溃！要换成真正的分配逻辑。
        core::ptr::null_mut()
    }
    /// # 安全要求
    /// `_ptr` 必须是之前 `alloc` 用一个相容的 layout 返回的地址。
    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {
        // 对 bump 分配器来说，这里什么都不用做
    }
}

#[global_allocator]
static ALLOCATOR: BumpAllocator = BumpAllocator {};

// 程序的入口（从哪里开始跑）由平台决定，不是通常的 fn main
// UEFI：用 #[entry] 或 efi_main
// 嵌入式：用 #[cortex_m_rt::entry]
```

例子里的 `BumpAllocator` 是一个 **bump 分配器**：一种很简单的“仓库管理员”，只管从前往后一路发新地方，不单独回收。要特别小心：它在这里只是个占位的空壳，申请内存时返回的是空地址，一调用就违反了全局分配器的规矩。真正的项目里，请用注释里列出的那几个成熟的分配器 crate。

### 测试 `no_std` 代码

> **💡 生活比喻**
> 一件产品要在没水没电的荒岛上用，但检验它可以先放在设备齐全的实验室里做：被检验的是同一件产品，只是检验员可以用实验室里的全套家当。
>
> 对应到程序里：产品是你的 `no_std` 库；实验室是有 `std` 的主机；检验员用的家当，是跑测试的那套框架（test harness）。

测试是在主机上跑的，主机上有 `std`。窍门就在这里：你的库是 `no_std` 的，可是跑测试用的那套框架用的是 `std`：

```rust
// 你的 crate：src/lib.rs 里写着 #![no_std]
// 但测试会自动在 std 下运行：

#[cfg(test)]
mod tests {
    use super::*;
    // 这里能用 std —— println!、assert!、Vec 都能正常用

    #[test]
    fn test_temperature_conversion() {
        let temp = Temperature::from_raw(800); // 50.0°C
        assert_eq!(temp.millidegrees_c(), 50000);
        assert!((temp.degrees_c() - 50.0).abs() < 0.01);
    }

    #[test]
    fn test_format_into_buffer() {
        let temp = Temperature::from_raw(800);
        let mut buf = [0u8; 32];
        let len = format_temp_into(&temp, &mut buf);
        let s = core::str::from_utf8(&buf[..len]).unwrap();
        assert_eq!(s, "50.000°C");
    }
}
```

**在真正的目标上测试**（也就是完全没有 `std` 可用的时候）：

```bash
# Use defmt-test for on-device testing (embedded ARM)
# Use uefi-test-runner for UEFI targets
# Use QEMU for cross-architecture tests without hardware

# Run no_std library tests on host (always works):
cargo test --lib

# Verify no_std compilation against a no_std target:
cargo check --target thumbv7em-none-eabihf  # ARM Cortex-M
cargo check --target riscv32imac-unknown-none-elf  # RISC-V
```

上面这段的意思是：在嵌入式 ARM 上，用 defmt-test 在真设备上测；UEFI 目标用 uefi-test-runner；想测另一种芯片架构又没有硬件，就用 QEMU。想在主机上跑 `no_std` 库的测试，`cargo test --lib` 永远管用。最后两条命令是针对没有操作系统的目标，检查能不能为它编译：一条是 ARM Cortex-M，一条是 RISC-V。

> **📖 名词解释**
> - **目标（target）**：你打算让程序跑在哪种机器上。`thumbv7em-none-eabihf`、`riscv32imac-unknown-none-elf` 都是目标的名字，名字里的 `none` 表示那里没有操作系统。

### `no_std` 决策图：一步一步问自己

决策树就是一连串问题：每答一个，走一条岔路，最后落到一个结论上。下面这张图叫**流程图**，从最上面的方框出发；菱形是一个问题，答案写在箭头上；顺着箭头走，就到结论。

```mermaid
flowchart TD
    START["你的代码需要<br/>标准库吗？"] --> NEED_FS{"要用文件系统、<br/>网络、线程吗？"}
    NEED_FS -->|"是"| USE_STD["用 std<br/>普通应用程序"]
    NEED_FS -->|"否"| NEED_HEAP{"需要堆分配吗？<br/>Vec, String, Box"}
    NEED_HEAP -->|"是"| USE_ALLOC["#![no_std]<br/>extern crate alloc"]
    NEED_HEAP -->|"否"| USE_CORE["#![no_std]<br/>只用 core"]
    
    USE_ALLOC --> VERIFY["cargo-hack<br/>--each-feature"]
    USE_CORE --> VERIFY
    USE_STD --> VERIFY
    VERIFY --> TARGET{"目标机器上有操作系统吗？"}
    TARGET -->|"是"| HOST_TEST["cargo test --lib<br/>标准的测试方式"]
    TARGET -->|"否"| CROSS_TEST["QEMU / defmt-test<br/>在设备上测试"]
    
    style USE_STD fill:#91e5a3,color:#000
    style USE_ALLOC fill:#ffd43b,color:#000
    style USE_CORE fill:#ff6b6b,color:#000
```

把图翻译成大白话：

1. 先问：你的代码需要标准库吗？要用文件系统、要联网、要用线程吗？要，就用 `std`，做一个普通的应用程序。
2. 不要这些，再问：需要堆分配吗？要用 `Vec`、`String`、`Box` 吗？要，就用 `#![no_std]` 加上 `extern crate alloc`；不要，就只用 `core`。
3. 不管走了哪条路，都要用 `cargo-hack --each-feature` 检查一遍功能开关。
4. 再看目标机器上有没有操作系统。有，就用 `cargo test --lib`，按标准方式测试；没有，就用 QEMU 或者 defmt-test，在设备上测试。

### 🏋️ 练习

#### 🟡 练习 1：功能开关组合的验证

安装 `cargo-hack`，然后在一个有多个功能开关的项目上运行 `cargo hack check --each-feature --workspace`。它有没有查出坏掉的组合？

<details>
<summary>参考答案</summary>

```bash
cargo install cargo-hack

# Check each feature individually
cargo hack check --each-feature --workspace --no-dev-deps

# If a feature combination fails:
# error[E0433]: failed to resolve: use of undeclared crate or module `std`
# → This means a feature gate is missing a #[cfg] guard

# Check all features + no features + each individually:
cargo hack check --each-feature --workspace
cargo check --workspace --all-features
cargo check --workspace --no-default-features
```

答案的意思是：先安装，再让每个功能开关单独检查一遍。如果某个功能开关的组合失败了，会看到一条 `error[E0433]` 报错，意思是“找不到名叫 `std` 的 crate 或模块”——这说明有个功能开关少了一道 `#[cfg]` 的保护。最后把“全部打开”“全部关闭”“每个单独打开”各检查一遍。

</details>

#### 🔴 练习 2：搭建一个 `no_std` 库

创建一个库 crate，要求它在 `#![no_std]` 下也能编译通过。实现一个简单的环形缓冲区（ring buffer），数据放在栈上。验证它能针对 `thumbv7em-none-eabihf`（ARM Cortex-M）编译通过。

<details>
<summary>参考答案</summary>

```rust
// lib.rs
#![no_std]

pub struct RingBuffer<const N: usize> {
    data: [u8; N],
    head: usize,
    len: usize,
}

impl<const N: usize> RingBuffer<N> {
    pub const fn new() -> Self {
        Self { data: [0; N], head: 0, len: 0 }
    }

    pub fn push(&mut self, byte: u8) -> bool {
        if self.len == N { return false; }
        let idx = (self.head + self.len) % N;
        self.data[idx] = byte;
        self.len += 1;
        true
    }

    pub fn pop(&mut self) -> Option<u8> {
        if self.len == 0 { return None; }
        let byte = self.data[self.head];
        self.head = (self.head + 1) % N;
        self.len -= 1;
        Some(byte)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_pop() {
        let mut rb = RingBuffer::<4>::new();
        assert!(rb.push(1));
        assert!(rb.push(2));
        assert_eq!(rb.pop(), Some(1));
        assert_eq!(rb.pop(), Some(2));
        assert_eq!(rb.pop(), None);
    }
}
```

```bash
rustup target add thumbv7em-none-eabihf
cargo check --target thumbv7em-none-eabihf
# ✅ Compiles for bare-metal ARM
```

环形缓冲区像一排首尾相接的格子：`push` 从尾部放进一个字节，`pop` 从头部取出一个字节。满了，`push` 返回 `false`；空了，`pop` 返回 `None`。最后两条命令的意思是：先给这个目标装上 Rust 的编译支持，再检查能不能为它编译——结果是能，程序能在裸机 ARM 上编译通过。

</details>

### 关键要点

- 只要 crate 用到了条件编译，`cargo-hack --each-feature` 就必不可少——把它放进 CI 里跑
- `core` → `alloc` → `std` 是一层套一层的：每往上一层，能做的事更多，但需要的运行时支持也更多
- 在裸机（bare metal，没有操作系统的芯片）上跑的 `no_std` 可执行程序，必须自己写 panic 处理函数和分配器
- 用 `cargo test --lib` 在主机上测试 `no_std` 库——不需要任何硬件
- `--feature-powerset` 只留给功能开关少于 8 个的核心库——它是 $2^n$ 种组合

---
