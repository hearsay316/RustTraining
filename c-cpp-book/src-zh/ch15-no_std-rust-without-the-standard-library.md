# `no_std`：不用标准库的 Rust

> **你将学到什么：** 怎样用 `#![no_std]` 给裸机目标和嵌入式目标写 Rust——`core` 和 `alloc` 两个 crate 是怎样分工的、panic 处理函数（panic handler）是怎么回事，以及它和不用 `libc` 的嵌入式 C 相比怎么样。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **嵌入式（embedded）**：藏在各种设备里面、专门控制这台设备的程序，比如洗衣机、汽车、智能手表里跑的程序。
> - **裸机（bare metal）**：芯片上没有操作系统，程序直接管硬件。嵌入式设备里的小芯片，往往就是这种情况。
> - **操作系统（OS）**：管着整台电脑的大管家。程序想读文件、连网络，都得请它帮忙。
> - **标准库（standard library，也就是 `std`）**：Rust 自带的一整套工具。其中读文件、连网络、开线程这些功能，都要靠操作系统才能用。
> - **`libc`**：C 语言的标准函数库，`printf`、`malloc` 这些常用函数都在里面。很多函数底下要请操作系统帮忙。
> - **crate（包）**：一整个程序，或者一个库。
> - **panic 处理函数（panic handler）**：程序 panic（遇到处理不了的错误，只好停下）的时候，去执行的那个函数。
> - **目标（target）**：你的程序要跑在哪种机器上。电脑是一种目标，一块小芯片也是一种目标。

先打个比方。

> **💡 生活比喻**
> 标准库 `std` 像一大间工作间：锤子、螺丝刀这些基础手工具齐全，电钻、切割机这些电动工具也有。可电动工具离不开物业供电。到了没有物业的地方，比如洗衣机里那块小芯片上，电动工具全成了摆设，能用的只剩基础手工具。
>
> `#![no_std]` 的意思就是：“电动工具我不带了。”这样你带走的是装着基础手工具的随身小包（`core`）。如果你另外安排好了仓管员，还可以再带上一个收纳包（`alloc`），里面的东西能添能减。
>
> 对应到程序里：工作间是 `std`；物业是操作系统，读文件、连网络、开线程这些“电动工具”都得靠它；随身小包是 `core`；收纳包是 `alloc`；仓管员是全局分配器（global allocator）。

如果你是写嵌入式 C 出身的，你早就习惯了没有 `libc`、或者只带一个最小的运行时（runtime）也能干活。Rust 里也有一个同样正规的对应物，而且是当作“一等公民”来支持的：**`#![no_std]`** 属性（attribute）。

> **📖 名词解释**
> - **运行时（runtime）**：这里说的是程序正式启动之前，替你铺好场地的一小段代码，比如把栈准备好，再去调用 `main`。“最小的运行时”就是只留这一点点准备工作。
> - **属性（attribute）**：写在代码里、给编译器看的附加指令，比如 `#[test]`。`#![no_std]` 里多了一个感叹号，表示它管的是整个 crate，而不是紧跟着它的某一行代码。
> - **一等公民（first-class）**：说一个东西是“一等公民”，意思是这门语言正式支持它，给它留好了位置，不是凑合的偏门用法。

## `no_std` 是什么？ {#what-is-no_std}

把 `#![no_std]` 加到 crate 的根上，编译器就会去掉那句默认悄悄补上的 `extern crate std;`，只和 **`core`** 链接（需要的话，再加上 **`alloc`**）。

> **📖 名词解释**
> - **crate 根（crate root）**：一个 crate 最顶上的那一层，也就是 `src/lib.rs` 或者 `src/main.rs` 的开头。
> - **`extern crate std;`**：告诉编译器“我要用标准库 `std`”的一句话。平时你不用写，编译器会自动补上；写了 `#![no_std]`，就不补了。
> - **链接器（linker）**：把编译好的各个零件拼成一个完整程序的工具，这一步叫链接（link）。“只和 `core` 链接”，就是说最后的程序里只带上 `core`，不带 `std`。

| 这一层 | 它提供什么 | 需要操作系统或堆吗？ |
|-------|-----------------|---------------------|
| `core` | 基本类型（primitive types）、`Option`、`Result`、`Iterator`、数学运算、`slice`、`str`、原子类型（atomics）、`fmt` | **不需要** —— 裸机上就能跑 |
| `alloc` | `Vec`、`String`、`Box`、`Rc`、`Arc`、`BTreeMap` | 需要一个全局分配器（global allocator），但**不需要操作系统** |
| `std` | `HashMap`、`fs`、`net`、`thread`、`io`、`env`、`process` | **需要** —— 要有操作系统 |

> **📖 名词解释**
> - **基本类型（primitive types）**：整数、浮点数、布尔值这些最基础的类型。
> - **原子类型（atomics）**：能“一步到位”地修改的变量，几个执行流程同时改也不会数乱，第 13 章讲过。
> - **`slice` 和 `str`**：一段连续数据的“切片”，比如数组里的一段、一段文字。
> - **`fmt`**：把数据整理成文字的工具，打印和格式化都靠它。
> - **全局分配器（global allocator）**：仓库管理员。堆是仓库，空间大，但要登记、找起来慢一点；`Vec`、`String` 这些能变大变小的东西都放在堆上。你要一块地方，仓管员划给你；你不用了，他收回去。
> - **`Rc` / `Arc`**：几个人共用一件东西，上面记着“现在有几人在用”，最后一个走的人负责关灯。
> - **`BTreeMap`**：一张按顺序排好的查找表。
> - **`fs`、`net`、`io`、`env`、`process`**：分别是文件、网络、输入输出、环境变量、进程，这些都是操作系统提供的功能。

> **经验法则（给嵌入式开发者）：** 如果你的 C 项目链接了 `-lc`，还会调用 `malloc`，那你多半可以用 `core` + `alloc`。如果它跑在裸机上、不用 `malloc`，那就只用 `core`。

> **📖 名词解释**
> - **`-lc`**：链接时的一个选项，意思是“链接 C 标准函数库 `libc`”。
> - **`malloc`**：C 里申请堆内存的函数。

## 怎样声明 `no_std`

```rust
// src/lib.rs（如果是带 #![no_main] 的可执行程序，就写在 src/main.rs 里）
#![no_std]

// `core` 里的东西你照样全都能用：
use core::fmt;
use core::result::Result;
use core::option::Option;

// 如果你有一个分配器，就可以选用堆上的类型：
extern crate alloc;
use alloc::vec::Vec;
use alloc::string::String;
```

如果是给裸机写的可执行程序，你还需要 `#![no_main]` 和一个 panic 处理函数：

```rust
#![no_std]
#![no_main]

use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {} // panic 以后就卡在这里空转 —— 请换成你这块板子的复位或者 LED 闪烁
}

// 程序的入口在哪里，取决于你的 HAL 和链接脚本（linker script）
```

> **📖 名词解释**
> - **可执行程序（binary）**：能直接跑起来的程序，和“库”相对。
> - **`#![no_main]`**：告诉编译器“这个程序不用平常那个 `main` 当入口”。裸机上没有运行时去调用 `main`，程序从哪个函数开始，得自己安排。
> - **入口（entry point）**：程序的第一步从哪儿开始跑。
> - **`#[panic_handler]`**：贴在函数上方的标记，意思是“panic 的时候就执行这个函数”。有了标准库，panic 时打印信息、收拾现场都由标准库负责；没有标准库，这件事就得你自己写。
> - **`-> !`**：`fn panic(_info: &PanicInfo) -> !` 的返回类型写的是 `!`，意思是“这个函数永远不会返回”。
> - **HAL**：硬件抽象层（Hardware Abstraction Layer），芯片厂商替芯片里的各种外设写好的一套函数。后面 C 例子里 `#include` 进来的 `stm32f4xx_hal.h` 就是一个 HAL。
> - **链接脚本（linker script）**：给链接器的一份摆放说明，讲程序的各个部分该放进芯片内存的哪些位置。

## 你会失去什么（以及有什么替代品）

先打个比方。

> **💡 生活比喻**
> 还是那个没有物业的地方。在原来的工作间里，你用电钻打孔、用气泵充气。现在要打的孔还得打，要充的气还得充，只是电动工具用不了，全得换成别的工具：打孔改用手摇钻，充气改用打气筒。活没变，干活的工具换了一套。
>
> 对应到程序里：要做的“活”是打印、计时、开线程、存文件这些事；“换一套工具”，就是下面表里 `std` 的每一项功能，都换成 `no_std` 环境里的另一种做法。

| `std` 里的功能 | `no_std` 里的替代品 |
|---------------|---------------------|
| `println!` | 用 `core::write!` 往 UART 里写，或者用 `defmt` |
| `HashMap` | `heapless::FnvIndexMap`（容量固定），或者 `BTreeMap`（要配合 `alloc`） |
| `Vec` | `heapless::Vec`（分配在栈上，容量固定） |
| `String` | `heapless::String`，或者 `&str` |
| `std::io::Read/Write` | `embedded_io::Read/Write` |
| `thread::spawn` | 中断处理函数（interrupt handler）、RTIC 的任务（task） |
| `std::time` | 硬件定时器外设 |
| `std::fs` | Flash / EEPROM 的驱动程序（driver） |

> **📖 名词解释**
> - **UART**：芯片上的一种串口，可以想成芯片伸出的一根“说话线”，一位一位地往外送数据。电脑接上它，就能看到芯片发来的文字。`core::write!` 把文字整理好，写给这样一个出口。
> - **`defmt`**：下面那张表里会介绍的一个 crate，专门用来在嵌入式程序里高效地输出调试信息。
> - **容量固定（fixed capacity）**：最多能装几个，一开始就定死，不能再变多。
> - **`&str`**：借来的一段文字。
> - **中断处理函数（interrupt handler）**：外设有事发生时，硬件让 CPU 先放下手头的活去执行的那个函数。
> - **RTIC 的任务（task）**：RTIC 是下面那张表里会介绍的一个 crate；在它那里，一段一段要干的活叫任务。
> - **外设（peripheral）**：芯片里除了 CPU 以外的零部件，比如引脚、串口、定时器。硬件定时器就是专门用来计时的外设。
> - **驱动程序（driver）**：教会程序怎样使用某个硬件的那段代码。
> - **Flash 和 EEPROM**：两种断电以后数据也不会丢的存储芯片，小设备常把要长期保存的数据放在这里。

## 嵌入式开发中值得认识的 `no_std` crate

| crate | 用途 | 说明 |
|-------|---------|-------|
| [`heapless`](https://crates.io/crates/heapless) | 容量固定的 `Vec`、`String`、`Queue`、`Map` | 不需要分配器 —— 全都放在栈上 |
| [`defmt`](https://crates.io/crates/defmt) | 通过调试探针（probe）/ ITM 高效地输出日志 | 像 `printf`，只不过把数据整理成文字的这一步，推迟到电脑那头（主机）去做 |
| [`embedded-hal`](https://crates.io/crates/embedded-hal) | 硬件抽象用的 trait（SPI、I²C、GPIO、UART） | 实现一次，哪种 MCU 上都能跑 |
| [`cortex-m`](https://crates.io/crates/cortex-m) | ARM Cortex-M 的内建函数（intrinsics）和寄存器访问 | 很底层，就像 CMSIS |
| [`cortex-m-rt`](https://crates.io/crates/cortex-m-rt) | Cortex-M 的运行时 / 启动代码 | 代替你的 `startup.s` |
| [`rtic`](https://crates.io/crates/rtic) | 实时、靠中断驱动的并发 | 任务的调度在编译期就排好，零额外开销 |
| [`embassy`](https://crates.io/crates/embassy-executor) | 给嵌入式用的异步执行器 | 在裸机上也能用 `async/await` |
| [`postcard`](https://crates.io/crates/postcard) | `no_std` 下的 serde 序列化（二进制格式） | 字符串你用不起的时候，用它代替 `serde_json` |
| [`thiserror`](https://crates.io/crates/thiserror) | 给 `Error` trait 用的派生宏 | 从 v2 起可以在 `no_std` 里用；比起 `anyhow`，优先选它 |
| [`smoltcp`](https://crates.io/crates/smoltcp) | `no_std` 的 TCP/IP 协议栈 | 没有操作系统却需要联网的时候用它 |

> **📖 名词解释**
> - **MCU（微控制器，microcontroller）**：一块小芯片，CPU、内存和各种外设都装在它里面，嵌入式设备里用的多半是它。
> - **Cortex-M**：ARM 公司设计的一类处理器内核，很多 MCU 用的都是它。
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。一个类型把清单上的事都做到了，就叫“实现了这个 trait”。`embedded-hal` 给硬件定了一批这样的清单。
> - **SPI、I²C、GPIO、UART**：芯片和外面的零件打交道的几种接口。SPI 和 I²C 像芯片里的几条“小总线”，传感器、屏幕都挂在上面和芯片说话；GPIO 是可以当开关用的引脚；UART 是串口。
> - **日志（logging）**：程序一边跑，一边把“现在发生了什么”记下来。
> - **调试探针（probe）和 ITM**：两种从芯片往外送调试信息的通道。探针是接在电脑和电路板之间的一个小盒子；ITM 是 Cortex-M 芯片里专门往外送调试信息的一块硬件。
> - **寄存器（register）**：芯片里的一个个小格子，每个格子管一件事。往格子里写数，硬件就会照着做。
> - **内建函数（intrinsics）**：编译器直接认识的小函数，每个对应芯片的一条特殊指令。
> - **CMSIS**：ARM 公司给 Cortex-M 芯片定的一套 C 语言接口，里面有直接操作寄存器、调用特殊指令的函数。
> - **启动代码（startup code）**：芯片一上电最先跑的那一小段程序。它把内存收拾好，再去调用你写的入口函数。`startup.s` 是 C 项目里常见的启动代码文件。
> - **派生宏（derive macro）**：会写代码的代码，像印章：在类型上面写一行 `#[derive(...)]`，编译之前它就替你盖出某些 trait 的实现代码。
> - **执行器（executor）**：负责催单的服务台，不停地推动异步任务往前走。
> - **序列化（serde）**：把东西打包成文字或字节，方便保存和运输。`serde` 是做这件事的 Rust 库：`serde_json` 把数据打包成人读得懂的文字，`postcard` 打包成更省地方的二进制。
> - **TCP/IP 协议栈（stack）**：设备联网时用到的一整套规矩，有了它程序才能收发网络数据。

## C 和 Rust 对比：裸机上的同一个小程序

先看一个典型的嵌入式 C 版“点灯程序”（blinky，让 LED 一闪一灭）：

```c
// C —— 裸机，用的是芯片厂商提供的 HAL
#include "stm32f4xx_hal.h"

void SysTick_Handler(void) {
    HAL_GPIO_TogglePin(GPIOA, GPIO_PIN_5);
}

int main(void) {
    HAL_Init();
    __HAL_RCC_GPIOA_CLK_ENABLE();
    GPIO_InitTypeDef gpio = { .Pin = GPIO_PIN_5, .Mode = GPIO_MODE_OUTPUT_PP };
    HAL_GPIO_Init(GPIOA, &gpio);
    HAL_SYSTICK_Config(HAL_RCC_GetHCLKFreq() / 1000);
    while (1) {}
}
```

这段 C 代码用的是芯片厂商提供的 HAL，就是开头 `#include` 进来的 `stm32f4xx_hal.h`。`SysTick_Handler` 是系统节拍器（SysTick）每响一次就自动执行一次的函数，它把 GPIOA 的 5 号引脚的电平翻转一下，接在这个引脚上的 LED 就跟着亮或者灭。`main` 里先初始化 HAL，给 GPIOA 打开时钟，把 5 号引脚设成输出，再让节拍器每 1 毫秒响一次，最后在 `while (1) {}` 里原地空转，剩下的事全交给节拍器去触发。

Rust 版的同一个程序（用的是 `embedded-hal` 加一个板子 crate）：

```rust
#![no_std]
#![no_main]

use cortex_m_rt::entry;
use panic_halt as _; // panic 处理函数：原地死循环
use stm32f4xx_hal::{pac, prelude::*};

#[entry]
fn main() -> ! {
    let dp = pac::Peripherals::take().unwrap();
    let gpioa = dp.GPIOA.split();
    let mut led = gpioa.pa5.into_push_pull_output();

    let rcc = dp.RCC.constrain();
    let clocks = rcc.cfgr.freeze();
    let mut delay = dp.TIM2.delay_ms(&clocks);

    loop {
        led.toggle();
        delay.delay_ms(500u32);
    }
}
```

Rust 这段代码做的是同一件事：让接在 5 号引脚上的 LED 反复亮灭。`use panic_halt as _;` 引入 `panic_halt` 这个 crate，它替你提供了 panic 处理函数。`#[entry]` 标出的函数是程序的入口。`pac::Peripherals::take().unwrap()` 把芯片的全部外设拿过来。`dp.GPIOA.split()` 把 GPIOA 这一组引脚拆成一个个单独的引脚，`gpioa.pa5.into_push_pull_output()` 把其中的 5 号引脚设成输出。接下来两行配好芯片的时钟，`dp.TIM2.delay_ms(&clocks)` 用芯片里的定时器 TIM2 做一个“等一会儿”的工具。最后的 `loop` 里，每隔 500 毫秒把 LED 翻转一次。

> **📖 名词解释**
> - **板子 crate（board crate）**：专门支持某一型号开发板（电路板）的 crate。
> - **`pac`**：外设访问 crate（Peripheral Access Crate）的缩写，芯片的每个外设、每个寄存器在里面都原原本本地列了出来。

> **💡 生活比喻**
> 厂里有一把总钥匙。C 的做法是把它挂在人人够得着的墙上，谁都能拿去用，会不会有两个人同时拿着它去开同一扇门，全靠大家自觉。Rust 的做法是：总钥匙只有一把，谁先领走就归谁，后来的人再来领，只会听到一句“没了”；一大串钥匙也可以拆开，一个引脚一把，发下去以后各有各的主人，别人不能擅自动用。
>
> 对应到程序里：总钥匙是芯片的外设，领钥匙是 `Peripherals::take()`，那句“没了”是 `None`；拆开的钥匙串是 `GPIOA`，拆出来的每一把是单独的引脚。

**对 C 开发者来说，关键的区别在这几处：**
- `Peripherals::take()` 返回的是一个 `Option` —— 这样在编译期就保证了单例模式（singleton，这样东西整个程序只能有一份），不会出同一个外设被初始化两遍的 bug
- `.split()` 把各个引脚的所有权移交出去 —— 两个模块同时去驱动同一个引脚的风险就没有了
- 所有寄存器访问都要过类型检查 —— 你不可能不小心往一个只读寄存器里写东西
- 借用检查器（borrow checker）防止 `main` 和中断处理函数之间出现数据竞争（配合 RTIC）

> **📖 名词解释**
> - **单例模式（singleton）**：要求“某样东西整个程序只能有一份”的写法。这里 `take()` 能拿到的外设只有一份：第一次拿得到，再拿就是 `None`。
> - **借用检查器（borrow checker）**：编译器里专门检查借用规矩的那部分：很多人可以同时只读借，但同一时刻只能有一个人可写借。
> - **数据竞争（data race）**：两个执行流程同时碰同一份数据，其中至少有一个在改，又没有保护。谁先谁后说不准，数据可能被改坏。

## 什么时候用 `no_std`，什么时候用 `std` {#when-to-use-no_std-vs-std}

```mermaid
flowchart TD
    A[Does your target have an OS?] -->|有| B[Use std]
    A -->|没有| C[Do you have a heap allocator?]
    C -->|有| D["用 #![no_std] + extern crate alloc"]
    C -->|没有| E["用 #![no_std]，只带 core"]
    B --> F[Full Vec, HashMap, threads, fs, net]
    D --> G[Vec, String, Box, BTreeMap — no fs/net/threads]
    E --> H[Fixed-size arrays, heapless collections, no allocation]
```

图里有几个方框保留着英文原文，下面用大白话把整张图走一遍：

1. 最上面先问：你的目标机器上有操作系统吗？有的话，走标着“有”的那条线，用 `std`。这条路线上，`Vec`、`HashMap`、线程、文件、网络全都齐全。
2. 没有的话，再问第二句：你有堆分配器（heap allocator，就是前面说的仓管员，也就是全局分配器）吗？
3. 有：用 `#![no_std]`，再加上 `extern crate alloc`。这样能用 `Vec`、`String`、`Box`、`BTreeMap`，但是没有文件、网络和线程。
4. 没有：那就只用 `#![no_std]` 加 `core`。手里只有固定大小的数组、`heapless` 这样的集合，完全不做内存分配。

# 练习：`no_std` 环形缓冲区 {#exercise-no_std-ring-buffer}

🔴 **挑战** —— 在 `no_std` 的环境里，把泛型、`MaybeUninit` 和 `#[cfg(test)]` 结合起来用

先打个比方。

> **💡 生活比喻**
> 保安室有一本只有 N 页的巡逻记录本。每巡逻一圈，就在“下一页”记一条新记录；写完最后一页，就绕回第一页接着写，把最旧的那条盖掉。要看记录，永远从最旧的那一页开始，看完一条，就把“最旧的那一页”这个记号往后挪一页。本子始终是这一本，写满了也不买新的，只是盖掉最旧的。
>
> 对应到程序里：记录本的 N 页是数组 `buf` 的 N 个格子；“下一页该写在哪儿”的记号是 `head`；“最旧的那条在哪一页”的记号是 `tail`；“现在记着几条”是 `count`。记一条新记录是 `push`，读出最旧的一条是 `pop`。

在嵌入式系统里，你常常需要一个固定大小的环形缓冲区（ring buffer，也叫 circular buffer，循环缓冲区），而且它从头到尾都不申请内存。请你只用 `core` 来实现一个（不用 `alloc`，也不用 `std`）。

> **📖 名词解释**
> - **环形缓冲区（ring buffer / circular buffer）**：一圈固定数目的格子，数据依次往里放，放到头就绕回开头，把最旧的那个盖掉。
> - **泛型（generic）**：带“空格”的代码模板，用的时候把具体类型填进去。`T: Copy` 是说，填进来的类型必须能原样照抄一份，比如整数。
> - **常量泛型（const generic）**：这次要填的不是类型，而是一个编译时就知道的数。`const N: usize` 里的 `N` 就是“一共能装几个元素”。
> - **`MaybeUninit<T>`**：一格“还没填内容的空位”。C 里写 `char buf[N];`，编译器不会替你把每个字节清零；Rust 的普通数组却必须给每个元素一个初始值。用 `MaybeUninit` 包一层，就是告诉编译器：“这些格子先空着，别替我填 0。”
> - **`#[cfg(test)]`**：条件编译的标签，意思是“只在跑测试的时候，才把这段代码编进去”。
> - **`todo!()`**：占位用的宏。编译能通过，可程序一跑到这里就 panic，提醒你“这里还没写”。

**要求：**
- 对元素的类型是泛型的：`T: Copy`
- 容量 `N` 固定（用常量泛型，const generic）
- `push(&mut self, item: T)` —— 缓冲区满了的时候，覆盖掉最旧的元素
- `pop(&mut self) -> Option<T>` —— 返回最旧的元素
- `len(&self) -> usize` —— 现在装了几个元素
- `is_empty(&self) -> bool` —— 是不是空的
- 必须能在 `#![no_std]` 下编译通过

```rust
// 起步代码：还没写完，等你来填
#![no_std]

use core::mem::MaybeUninit;

pub struct RingBuffer<T: Copy, const N: usize> {
    buf: [MaybeUninit<T>; N],
    head: usize,  // 下一次写入的位置
    tail: usize,  // 下一次读取的位置
    count: usize,
}

impl<T: Copy, const N: usize> RingBuffer<T, N> {
    pub const fn new() -> Self {
        todo!()
    }
    pub fn push(&mut self, item: T) {
        todo!()
    }
    pub fn pop(&mut self) -> Option<T> {
        todo!()
    }
    pub fn len(&self) -> usize {
        todo!()
    }
    pub fn is_empty(&self) -> bool {
        todo!()
    }
}
```

先自己动手写一写，再展开看答案。

<details>
<summary>参考答案</summary>

```rust
#![no_std]

use core::mem::MaybeUninit;

pub struct RingBuffer<T: Copy, const N: usize> {
    buf: [MaybeUninit<T>; N],
    head: usize,
    tail: usize,
    count: usize,
}

impl<T: Copy, const N: usize> RingBuffer<T, N> {
    pub const fn new() -> Self {
        Self {
            // SAFETY: MaybeUninit 本来就不需要先初始化
            buf: unsafe { MaybeUninit::uninit().assume_init() },
            head: 0,
            tail: 0,
            count: 0,
        }
    }

    pub fn push(&mut self, item: T) {
        self.buf[self.head] = MaybeUninit::new(item);
        self.head = (self.head + 1) % N;
        if self.count == N {
            // 缓冲区满了 —— 盖掉最旧的元素，tail 往前挪一格
            self.tail = (self.tail + 1) % N;
        } else {
            self.count += 1;
        }
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.count == 0 {
            return None;
        }
        // SAFETY: 我们只读取之前已经通过 push() 写过的位置
        let item = unsafe { self.buf[self.tail].assume_init() };
        self.tail = (self.tail + 1) % N;
        self.count -= 1;
        Some(item)
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.count == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_push_pop() {
        let mut rb = RingBuffer::<u32, 4>::new();
        assert!(rb.is_empty());

        rb.push(10);
        rb.push(20);
        rb.push(30);
        assert_eq!(rb.len(), 3);

        assert_eq!(rb.pop(), Some(10));
        assert_eq!(rb.pop(), Some(20));
        assert_eq!(rb.pop(), Some(30));
        assert_eq!(rb.pop(), None);
    }

    #[test]
    fn overwrite_on_full() {
        let mut rb = RingBuffer::<u8, 3>::new();
        rb.push(1);
        rb.push(2);
        rb.push(3);
        // 缓冲区满了：[1, 2, 3]

        rb.push(4); // 盖掉了 1 → [4, 2, 3]，tail 往前挪
        assert_eq!(rb.len(), 3);
        assert_eq!(rb.pop(), Some(2)); // 留下来的元素里最旧的那个
        assert_eq!(rb.pop(), Some(3));
        assert_eq!(rb.pop(), Some(4));
        assert_eq!(rb.pop(), None);
    }
}
```

答案里的 `push` 和 `pop` 是这样配合的。`push` 把新元素写进 `head` 指的格子，再让 `head` 加 1 以后对 `N` 取余数，所以走到头就会绕回 0。缓冲区已经满了（`count == N`）的话，最旧的那个元素就被盖掉了，`tail` 也得跟着往前挪一格；没满的话，只把 `count` 加 1。`pop` 先看缓冲区是不是空的，空就返回 `None`；不空就读出 `tail` 指的格子，把 `tail` 往前挪，`count` 减 1，最后返回 `Some(item)`。

两处 `unsafe` 为什么不会出事？注释里写了理由。第一处：数组里的每个格子都是 `MaybeUninit<T>`，它不要求先初始化，所以整个数组可以一起“先空着”。第二处：只去读 `tail` 指的格子，而只要 `count` 大于 0，这个格子一定是之前被 `push` 写过的。

> **📖 名词解释**
> - **`unsafe`**：拆掉安全护栏的一小块地方：编译器不再替你把关，出了问题你自己负责（第 14 章讲过）。所以每一处 `unsafe` 都要配一条 `// SAFETY:` 注释，写清楚“为什么这里不会出事”。
> - **取余数（`%`）**：`a % b` 是 a 除以 b 的余数。`(self.head + 1) % N` 的意思是：位置加 1，到了 N 就绕回 0。
> - **`const fn`**：编译期就能算出结果的函数。
> - **`static` 变量**：程序一开始就存在、一直到程序结束都在的变量。它的初始值必须在编译期就定下来，所以用得上 `const fn new()`。
> - **主机（host）**：你的电脑。在电脑上运行 `cargo test`，就是在主机上跑测试。

**对嵌入式 C 开发者来说，这个练习为什么重要：**
- `MaybeUninit` 在 Rust 里就相当于“没初始化的内存” —— 编译器不会偷偷插入清零的操作，和 C 里的 `char buf[N];` 一样
- `unsafe` 的地方少得很（只有 2 行），而且每一处都配了一条 `// SAFETY:` 注释
- `const fn new()` 的意思是：你可以把环形缓冲区放进 `static` 变量里，不需要运行时的构造函数
- 虽然代码是 `no_std` 的，测试照样能在你的电脑（主机）上用 `cargo test` 跑起来

</details>
