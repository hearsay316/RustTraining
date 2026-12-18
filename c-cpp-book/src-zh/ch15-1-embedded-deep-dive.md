## MMIO 和 volatile：怎样读写硬件寄存器

> **你将学到什么：** 在嵌入式 Rust 里，怎样做到类型安全地访问硬件寄存器——volatile 的 MMIO 写法、把寄存器包装起来的 crate，还有 Rust 的类型系统怎样表达 C 语言的 `volatile` 关键字表达不了的“寄存器权限”。

先打个比方。

> **💡 生活比喻**
> 把内存想成一长排储物柜，每个柜子有一个编号，也就是内存地址。绝大多数柜子是用来放东西的，你想存就存，想拿就拿。可是有几个编号很特别：柜门后面不是放东西的格子，而是直接连着机器上的开关。往这个编号写一个数，等于拨动开关；从这个编号读一次，等于看一眼它现在的状态。
>
> 对应到程序里：柜子编号是内存地址；柜门后面的开关，是硬件寄存器；这种“把硬件寄存器当成内存地址来读写”的办法，就叫 MMIO。

用 C 语言写固件时，你是靠指向特定内存地址的 `volatile` 指针来访问硬件寄存器的。Rust 也有对应的机制——只不过多了类型安全。

> **📖 名词解释**
> - **MMIO（Memory-Mapped I/O，内存映射输入输出）**：把硬件寄存器安排在内存地址里。程序想操作硬件，就到约定的那个地址去读写，就像读写普通内存一样。
> - **`volatile`**：C 的关键字。它提醒编译器：“这个位置的值会被别处改掉；对它的每一次读写都要真的去做，不许为了优化省掉。”访问硬件寄存器时离不开它。
> - **指针（pointer）**：一个内存地址，像储物柜的编号，顺着它能找到柜子里的东西（第 7.2 节讲过）。`*mut u32` 是可以写的裸指针（第 13 章讲过）。
> - **类型安全（type safety）**：编译器会检查“东西的种类对不对”，对不上就不让编译通过。

### C 的 volatile 写法和 Rust 的 volatile 写法

先看 C 里最常见的写法：

```c
// C —— 常见的 MMIO 寄存器访问写法
#define GPIO_BASE     0x40020000
#define GPIO_MODER    (*(volatile uint32_t*)(GPIO_BASE + 0x00))
#define GPIO_ODR      (*(volatile uint32_t*)(GPIO_BASE + 0x14))

void toggle_led(void) {
    GPIO_ODR ^= (1 << 5);  // 翻转 5 号引脚
}
```

三行 `#define` 是在给几样东西起名字。`GPIO_BASE` 是一组 GPIO（管引脚的外设）在内存里的起始地址。`GPIO_ODR` 的意思是：把“起始地址加 `0x14`”这个地址，硬当成一个指向 `volatile uint32_t`（32 位无符号整数）的指针，要用的时候拿 `*` 去读写它。`GPIO_ODR ^= (1 << 5);` 做的事是：先读出寄存器现在的值，把第 5 位翻转，再写回去。接在 5 号引脚上的 LED 就跟着亮或者灭。

> **📖 名词解释**
> - **`#define`**：C 里给一段文字起名字的写法，叫预处理宏（第 2 章讲过）。编译之前，名字会被原样替换成后面那一串。
> - **`^`（异或）**：两个位不一样，结果才是 1。拿 `1 << 5` 去异或，正好把第 5 位翻转，别的位不变。
> - **魔法数字（magic number）**：像 `0x14`、`(1 << 5)` 这样直接写在代码里的数字。光看代码看不出它是什么意思，得去查芯片手册。

Rust 里对应的底层写法是这样的：

```rust
// Rust —— 直接用 volatile 的底层写法（很少直接这么用）
use core::ptr;

const GPIO_BASE: usize = 0x4002_0000;
const GPIO_ODR: *mut u32 = (GPIO_BASE + 0x14) as *mut u32;

/// # Safety
/// 调用者必须保证 GPIO_BASE 是一个有效的、已经映射好的外设地址。
unsafe fn toggle_led() {
    // SAFETY: GPIO_ODR 是一个有效的内存映射寄存器地址。
    let current = unsafe { ptr::read_volatile(GPIO_ODR) };
    unsafe { ptr::write_volatile(GPIO_ODR, current ^ (1 << 5)) };
}
```

留意这段代码里的两个细节。第一，读和写都是明明白白的函数调用：`ptr::read_volatile` 是“真读一次”，`ptr::write_volatile` 是“真写一次”，作用相当于 C 的 `volatile` 读写。而且它们都要放进 `unsafe` 里（`unsafe` 第 14 章讲过），意思是“这个地址对不对，写代码的人自己负责”。第二，每一处 `unsafe` 旁边都有一句 `// SAFETY:` 注释，说明为什么这里不会出事。`///` 开头的两行是写给调用者看的，讲的是怎样调用才安全。

> **📖 名词解释**
> - **`///`（文档注释）**：写在函数上面、给调用这个函数的人看的说明。`# Safety` 是里面的一个小标题，意思是“安全性”。

### svd2rust：类型安全的寄存器访问（Rust 的做法）

先打个比方。

> **💡 生活比喻**
> 机器的控制面板上有几百个旋钮，每个旋钮管一件事。C 的做法是自己拿小纸条记：“从面板左边数过去第 20 格，是管小灯的。”数错一格，没有人拦你，按下去才发现按错了。Rust 的做法是：请一个抄写员（`svd2rust`），照着厂家出的《面板清单》（SVD 文件），把每个旋钮的名字、能拧到哪几个挡位，都誊到一张写着名字的面板图上（PAC）。以后你要拧哪个旋钮，只能喊它的名字。名字喊错了，开工前检查的人（编译器）当场就告诉你。
>
> 对应到程序里：面板上的旋钮是寄存器和寄存器里的字段；挡位是字段的取值；《面板清单》是 SVD 文件；誊出来的面板图是 PAC；开工前检查，是编译期。

在实际工作里，你**永远**不用亲手写原始的 volatile 指针。取而代之的做法是：让 `svd2rust` 根据芯片的 SVD 文件，生成一个**外设访问 crate**（Peripheral Access Crate，简称 PAC）。这个 SVD 文件，就是你的 IDE 的调试窗口用的那个 XML 文件：

```rust
// svd2rust 生成的 PAC 代码（不用你写——svd2rust 来写）
// 有了 PAC，不合法的寄存器访问就成了编译错误

// 用 PAC 的写法：
use stm32f4::stm32f401;  // 你这块芯片对应的 PAC crate

fn configure_gpio(dp: stm32f401::Peripherals) {
    // 打开 GPIOA 的时钟——类型安全，没有魔法数字
    dp.RCC.ahb1enr.modify(|_, w| w.gpioaen().enabled());

    // 把 5 号引脚设成输出——不可能不小心写到一个只读的字段里
    dp.GPIOA.moder.modify(|_, w| w.moder5().output());

    // 翻转 5 号引脚——字段访问都经过类型检查
    dp.GPIOA.odr.modify(|r, w| {
        // SAFETY: 只是把一个有效寄存器字段里的一个位翻转一下。
        unsafe { w.bits(r.bits() ^ (1 << 5)) }
    });
}
```

`modify` 的意思是“先读出来，改一改，再写回去”，括号里交给它的是一个闭包（第 12 章讲过）。`|_, w|` 里的 `_` 是读出来的旧值，这里用不上，所以连名字都不起；`w` 是用来写新值的“笔”。`w.gpioaen().enabled()` 就是用这支笔把 `gpioaen` 这个字段写成 `enabled` 这个取值。最后那句 `w.bits(...)` 绕开了字段的名字，直接把一整串位写进寄存器，所以放进了 `unsafe` 里。

> **📖 名词解释**
> - **`svd2rust`**：一个工具。给它一块芯片的 SVD 文件，它就自动生成这块芯片的 PAC crate。
> - **SVD 文件（System View Description）**：芯片厂商提供的一份 XML 文件，写明这块芯片有哪些外设、每个外设有哪些寄存器、每个寄存器的哪些位管什么。
> - **XML**：一种用尖括号标签把信息分段标出来的文本格式。
> - **IDE（集成开发环境，Integrated Development Environment）**：你用来写代码、编译、调试的软件。调试窗口就是它里面查看芯片内部状态的地方。
> - **外设访问 crate（PAC）**：第 15 章讲过，芯片的每个外设、每个寄存器在里面都原原本本地列了出来。在这里，每一个都有名字，也有类型。
> - **字段（field）**：一个寄存器里的某几位，合起来表示一个意思。比如 `gpioaen` 这几位，表示“GPIOA 的时钟开没开”。
> - **取值（variant，变体）**：一个字段可以选的几种状态之一，比如 `enabled`。
> - **时钟（clock）**：芯片里给各个部件打拍子的电信号，部件跟着节拍一步一步干活。一个外设要用，得先给它开时钟。

| C 的寄存器访问 | Rust 里用 PAC 的对应写法 |
|-------------------|---------------------|
| `#define REG (*(volatile uint32_t*)ADDR)` | 由 `svd2rust` 生成的 PAC crate |
| `REG |= BITMASK;` | `periph.reg.modify(\|_, w\| w.field().variant())` |
| `value = REG;` | `let val = periph.reg.read().field().bits()` |
| 寄存器字段写错 → 悄无声息的未定义行为（UB） | 编译错误——这个字段不存在 |
| 寄存器宽度弄错 → 悄无声息的未定义行为（UB） | 有类型检查——`u8`、`u16`、`u32` 分得清 |

最要紧的是后两行。“悄无声息”的意思是：C 里字段写错了、宽度弄错了，编译器一声不吭，程序照样编译、照样跑，结果是未定义行为（UB，第 13 章讲过）：接下来会发生什么，没有任何保证。Rust 里，字段不存在就编译不过；宽度也不同，`u8`、`u16`、`u32` 各是各的类型，会被类型检查拦住。开头说的“寄存器权限”，讲的就是这件事：哪个字段只许读，哪个字段可以写，都写进了类型里。所以你不可能往一个只读的字段里写东西。

> **📖 名词解释**
> - **寄存器宽度（register width）**：一个寄存器有多少位，是 8 位、16 位还是 32 位，对应 Rust 里的 `u8`、`u16`、`u32`。

## 中断处理和临界区

先打个比方。

> **💡 生活比喻**
> 你在书桌前写作业，这是主程序在跑。门铃响了，这就是中断：你放下笔去开门（去执行中断处理函数），开完门回到书桌，从刚才停下的地方接着写。门铃什么时候响，你说了不算，所以写作业随时可能被打断。
>
> 有一件事你不想做到一半被打扰，比如数一页纸有多少行。办法是先在门口挂上“请勿打扰”的牌子，数完再摘下来。挂着牌子的这一小段时间，就是临界区。
>
> 对应到程序里：写作业是主程序在跑；门铃是 SysTick 中断（第 15 章讲过的系统节拍器）；开门是执行中断处理函数；“请勿打扰”的牌子是 `__disable_irq()`；摘牌子是 `__enable_irq()`；数行，是 `get_ticks()` 里读 `tick_count` 的那一下。

C 语言固件用 `__disable_irq()` / `__enable_irq()` 这对函数，再加上返回值是 `void` 的 ISR 函数。Rust 提供了类型安全的对应写法。

> **📖 名词解释**
> - **中断处理函数（ISR，interrupt service routine）**：就是第 15 章讲过的中断处理函数（interrupt handler）：外设有事发生时，硬件让 CPU 先放下手头的活去执行的那个函数。ISR 是它另一种常见的叫法。
> - **`void` 和函数签名（signature）**：函数签名说的是一个函数长什么样：叫什么名字，接收哪些参数，返回什么类型的值。C 里的 `void` 放在返回值的位置上，意思是“不返回任何值”。
> - **临界区（critical section）**：第 13 章讲过，是同一时刻只允许一个线程进去的那段代码。放到这里，意思是一小段不许被中断打断的代码，办法是把中断关掉。
> - **`__disable_irq()` / `__enable_irq()`**：关中断、开中断的两个函数。irq 是 interrupt request（中断请求）的缩写。

### C 和 Rust 的中断写法对比

```c
// C —— 传统的中断处理函数
volatile uint32_t tick_count = 0;

void SysTick_Handler(void) {   // 起名字的规矩至关重要——起错了 → HardFault
    tick_count++;
}

uint32_t get_ticks(void) {
    __disable_irq();
    uint32_t t = tick_count;   // 在临界区里读取
    __enable_irq();
    return t;
}
```

```rust
// Rust —— 用 cortex-m 和临界区
use core::cell::Cell;
use cortex_m::interrupt::{self, Mutex};

// 共用的状态，由“临界区 Mutex”保护
static TICK_COUNT: Mutex<Cell<u32>> = Mutex::new(Cell::new(0));

#[cortex_m_rt::exception]     // 这个属性保证函数被放到向量表里正确的位置
fn SysTick() {                // 名字和任何一个合法的异常对不上，就是编译错误
    interrupt::free(|cs| {    // cs = 临界区凭证（证明中断已经关掉）
        let count = TICK_COUNT.borrow(cs).get();
        TICK_COUNT.borrow(cs).set(count + 1);
    });
}

fn get_ticks() -> u32 {
    interrupt::free(|cs| TICK_COUNT.borrow(cs).get())
}
```

C 的 `get_ticks` 做的事是：先关中断，读一次 `tick_count` 存进 `t`，再开中断，最后返回 `t`。读的那一下被夹在关中断和开中断之间，中断处理函数进不来。

Rust 这段把“共用的计数”包了两层。外面一层是 `cortex_m::interrupt` 里的 `Mutex`。它和第 13 章的 `Mutex` 不是同一个类型，没有 `.lock()`。想拿出里面的东西，只能写 `TICK_COUNT.borrow(cs)`，而且必须出示一张叫 `cs` 的凭证。里面一层是 `Cell<u32>`，就是第 7.2 节那块“能翻面的小牌子”：`.get()` 是看一眼现在是几，`.set()` 是换上一个新数。

凭证只有 `interrupt::free` 发得出来。它会先把中断关掉，再执行你交给它的闭包，闭包跑完以后，把中断恢复成原来的样子。所以手里只要拿着 `cs`，就说明此刻一定待在临界区里，中断进不来。这就是这里说的“类型安全”：想不带凭证就去动共用的数据，编译器不答应。

函数上面的 `#[cortex_m_rt::exception]` 属性，保证 `SysTick` 这个函数被放到向量表里正确的位置。函数名必须是 `SysTick` 这样表里真有的名字，写错了直接编译不过。C 的版本没有这层保护：`SysTick_Handler` 的名字起错了，要等程序跑起来才出事，注释里说了，后果是 HardFault。

> **📖 名词解释**
> - **向量表（vector table）**：芯片里的一张“出事找谁”的名单。每一个中断对应一格，格里写着该去执行的函数的地址。
> - **异常（exception）**：Cortex-M 这类芯片里，要 CPU 停下来先处理的事的统称。`SysTick` 是其中一种。
> - **HardFault**：Cortex-M 碰上严重错误时跳进去的一种异常。程序进了 HardFault，就是出了不该出的错。

### RTIC：实时、靠中断驱动的并发

先打个比方。

> **💡 生活比喻**
> 一间前台只有一位接待员。电话、门铃、快递随时可能找上门，接待员同一时刻只能办一件事。店长在开业前就写好一本《接待手册》：哪一路来客更急，更急的可以把手头的事先放下；哪几件事都要用同一本登记簿，用之前得按手册上的规矩先锁上、登记完再开锁；每一路来客由谁负责接待，名字都写在手册上。手册写好，店长逐条核对：名字写错的，直接打回重写。照着这本手册办，也不会出现两个人互相等对方手里的东西、谁也动不了的局面。营业时接待员不用再临时商量谁先谁后，照着手册办就行。
>
> 对应到程序里：接待员是 CPU；来客是中断；《接待手册》是 `#[rtic::app(device = ...)]` 下面整个 `mod app` 里的那些标注；“开业前写手册、核对手册”是编译期；更急的先办，是按优先级抢占；登记簿是 `#[shared]` 里的数据；打回重写的名字，是 ISR 的名字；两个人互相干等，是死锁。

对于有多个中断优先级的复杂固件，RTIC（以前叫 RTFM）提供**在编译期就排好的任务调度，零开销**：

```rust
#[rtic::app(device = stm32f4xx_hal::pac, dispatchers = [USART1])]
mod app {
    use stm32f4xx_hal::prelude::*;

    #[shared]
    struct Shared {
        temperature: f32,   // 几个任务共用——上锁的事由 RTIC 管
    }

    #[local]
    struct Local {
        led: stm32f4xx_hal::gpio::Pin<'A', 5, stm32f4xx_hal::gpio::Output>,
    }

    #[init]
    fn init(cx: init::Context) -> (Shared, Local) {
        let dp = cx.device;
        let gpioa = dp.GPIOA.split();
        let led = gpioa.pa5.into_push_pull_output();
        (Shared { temperature: 25.0 }, Local { led })
    }

    // 硬件任务：由 SysTick 中断触发运行
    #[task(binds = SysTick, shared = [temperature], local = [led])]
    fn tick(mut cx: tick::Context) {
        cx.local.led.toggle();
        cx.shared.temperature.lock(|temp| {
            // RTIC 保证这里是独占访问的——不需要手动加锁
            *temp += 0.1;
        });
    }
}
```

代码里的几个标注：`#[shared]` 下面的东西由几个任务共用；`#[local]` 下面的东西归一个任务自己用；`#[init]` 标出的 `init` 函数在启动时先跑；`#[task(binds = SysTick, ...)]` 标出的 `tick` 是一个任务，它绑在 SysTick 中断上。

**对写 C 固件的程序员来说，RTIC 好在哪里：**
- 有 `#[shared]` 这个标注，就不用自己手动管理互斥锁了
- 按优先级抢占，是在编译期配置好的——没有运行时开销
- 从写法上就保证不会死锁（框架在编译期证明了这一点）
- ISR 的名字写错，是编译错误，而不是运行时的 HardFault

> **📖 名词解释**
> - **标注（annotation）**：写在代码里、用 `#[...]` 括起来的附加说明，也就是第 15 章讲过的属性。
> - **互斥锁（mutex）**：第 13 章讲过的 `Mutex` 那种“一次只让一个人进”的锁。
> - **中断优先级（interrupt priority）**：几个中断同时找上门时，先处理哪个的等级。更急的先办。
> - **抢占（preemption）**：一件事做到一半，被更急的事插队打断。
> - **调度（scheduling）**：安排谁先谁后、谁可以打断谁。
> - **零开销（zero overhead）**：程序跑起来以后，不用再花时间和力气去做这些安排，因为安排都在编译期做完了。
> - **死锁（deadlock）**：两个人各拿着对方要的东西，又都在等对方先放手，结果谁也动不了。

## panic 处理函数的几种做法

在 C 语言里，固件出了岔子，通常是让芯片复位，或者让一个 LED 一闪一闪地报错。Rust 的 panic 处理函数给你的，是有章法的控制：

```rust
// 策略 1：原地停下（用来调试——接上调试器，查看芯片里的状态）
use panic_halt as _;  // panic 以后原地无限循环

// 策略 2：让 MCU 复位
use panic_reset as _;  // 触发系统复位

// 策略 3：通过调试探针记日志（开发阶段用）
use panic_probe as _;  // 通过调试探针把 panic 信息送出去（配合 defmt）

// 策略 4：通过 defmt 记日志，然后停下来
use defmt_panic as _;  // 通过 ITM/RTT 送出详细的 panic 信息

// 策略 5：自己写的处理函数（正式产品的固件用）
use core::panic::PanicInfo;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    // 1. 关掉中断，免得造成更多破坏
    cortex_m::interrupt::disable();

    // 2. 把 panic 信息写进一块预留的 RAM 区域（复位以后还在）
    // SAFETY: PANIC_LOG 是链接脚本里定义的一块预留内存区域。
    unsafe {
        let log = 0x2000_0000 as *mut [u8; 256];
        // 写入截断以后的 panic 信息
        use core::fmt::Write;
        let mut writer = FixedWriter::new(&mut *log);
        let _ = write!(writer, "{}", info);
    }

    // 3. 触发看门狗复位（或者让报错的 LED 闪烁）
    loop {
        cortex_m::asm::wfi();  // 等待中断（停住的时候耗电少）
    }
}
```

这 5 种策略是让你挑一种用的，不是全都写进同一个程序。

> **📖 名词解释**
> - **复位（reset）**：让芯片重新启动一遍，就像把设备关掉再打开。
> - **调试器（debugger）**：用来调试程序的工具。接上芯片以后，它能让程序停下来，让你查看芯片内部的状态。
> - **调试探针（probe）**：接在电脑和电路板之间的一个小盒子，程序靠它烧进芯片，调试信息也靠它送出来（第 15 章讲过）。
> - **`defmt`**：在嵌入式程序里高效地输出调试信息的 crate（第 15 章讲过）。
> - **ITM 和 RTT**：调试探针把芯片里的消息送到电脑上的两种通道。ITM 是 Cortex-M 芯片里专门往外送调试信息的一块硬件（第 15 章讲过）；RTT 的做法是把消息先放在芯片的 RAM 里，再让探针去读。
> - **看门狗（watchdog）**：芯片里的一个定时器。程序要按时去“喂狗”（把它清零）；要是程序卡死了、忘了喂，它就自动让芯片复位。

## 链接脚本和内存布局

先打个比方。

> **💡 生活比喻**
> 搬进新家之前，先画一张摆放图：书柜放哪面墙，床放哪个房间。搬家工人照着图，把一件件家具放到位置上。芯片里的新家只有两个房间：一个叫 FLASH，是仓库，东西放进去，断电也不会丢；另一个叫 RAM，是工作台，干活的时候临时放东西，一断电就清空。
>
> 对应到程序里：摆放图是链接脚本；搬家工人是链接器；一件件家具是编译出来的程序零件；两个房间是 FLASH 和 RAM；图上写的“房间从哪儿开始、有多大”，就是下面的 `ORIGIN` 和 `LENGTH`。

写 C 固件的程序员，要写链接脚本来划定 FLASH 区域和 RAM 区域。Rust 嵌入式用的是同一个概念，只不过通过 `memory.x` 这个文件来写：

```ld
/* memory.x — placed at crate root, consumed by cortex-m-rt */
MEMORY
{
  /* Adjust for your MCU — these are STM32F401 values */
  FLASH : ORIGIN = 0x08000000, LENGTH = 512K
  RAM   : ORIGIN = 0x20000000, LENGTH = 96K
}

/* Optional: reserve space for panic log (see panic handler above) */
_panic_log_start = ORIGIN(RAM);
_panic_log_size  = 256;
```

这个代码块里的注释是英文（代码块不能改），在这里用中文说一遍。这是 `memory.x` 文件，放在 crate 的根目录，是给 `cortex-m-rt` 用的。`MEMORY` 里列的两个区域，要按你的 MCU 来改，这里填的是 STM32F401 的数值。最后两行是可选项：给 panic 日志预留一块空间（见上面的 panic 处理函数）。

具体一点：`FLASH` 那一行说，FLASH 从地址 `0x08000000` 开始（`ORIGIN`），大小是 `512K`（`LENGTH`）；`RAM` 从地址 `0x20000000` 开始，大小是 `96K`。

```toml
# .cargo/config.toml — set the target and linker flags
[target.thumbv7em-none-eabihf]
runner = "probe-rs run --chip STM32F401RE"  # flash and run via debug probe
rustflags = [
    "-C", "link-arg=-Tlink.x",              # cortex-m-rt linker script
]

[build]
target = "thumbv7em-none-eabihf"            # Cortex-M4F with hardware FPU
```

这个代码块里的注释也是英文，同样用中文说一遍。这是 `.cargo/config.toml` 文件，用来设置目标（target）和链接器参数。`runner` 那一行是通过调试探针把程序烧进芯片并运行。`rustflags` 里的 `link-arg=-Tlink.x`，指定的是 `cortex-m-rt` 提供的链接脚本。最后的 `target = "thumbv7em-none-eabihf"`，对应的是带硬件浮点单元（FPU）的 Cortex-M4F。

| C 的链接脚本 | Rust 里的对应做法 |
|-----------------|-----------------|
| `MEMORY { FLASH ..., RAM ... }` | 放在 crate 根目录的 `memory.x` |
| `__attribute__((section(".data")))` | `#[link_section = ".data"]` |
| Makefile 里的 `-T linker.ld` | `.cargo/config.toml` 里的 `-C link-arg=-Tlink.x` |
| `__bss_start__`, `__bss_end__` | 由 `cortex-m-rt` 自动处理 |
| 启动用的汇编代码（`startup.s`） | `cortex-m-rt` 的 `#[entry]` 宏 |

> **📖 名词解释**
> - **内存布局（memory layout）**：程序的各个部分在 FLASH 和 RAM 里是怎么摆放的。
> - **链接脚本（linker script）**：第 15 章讲过，给链接器的一份摆放说明，讲程序的各个部分该放进芯片内存的哪些位置。
> - **目标（target）**：第 15 章讲过，就是程序要跑在哪种机器上。`thumbv7em-none-eabihf` 是 Cortex-M4F 这类芯片对应的目标名。
> - **FPU（浮点单元，Floating-Point Unit）**：芯片里专门算小数（浮点数）的零件。“硬件 FPU”就是说芯片里有这样现成的零件。
> - **Makefile**：C 项目里用来说明“怎样编译、怎样链接”的文件，第 8 章提过。
> - **汇编代码（assembly）和启动代码**：汇编代码是最贴近机器指令的一种代码，写起来很费劲。第 15 章讲过，芯片一上电最先跑的是启动代码，C 项目里常把它写在 `startup.s` 里。Rust 这边，这部分由 `cortex-m-rt` 包办，你只要用 `#[entry]` 标出程序的入口。
> - **`__attribute__((section(".data")))` 和 `#[link_section = ".data"]`**：都是“把这样东西放进 `.data` 这一块”的写法，前者是 C 编译器 GCC 的写法，后者是 Rust 的写法。
> - **`__bss_start__`、`__bss_end__`**：链接脚本里的两个记号，标出“没有初始值的全局变量”那一块从哪儿开始、到哪儿结束。启动代码要照着它们把这一块清零；在 Rust 里，这件事由 `cortex-m-rt` 自动处理。

## 编写 `embedded-hal` 驱动

先打个比方。

> **💡 生活比喻**
> 鼠标、键盘、U 盘都按 USB 的规矩来做，电脑厂家各自负责把 USB 口做出来。于是同一个鼠标，插在任何一台电脑的 USB 口上都能用，鼠标厂家不用为每个品牌的电脑单独做一种鼠标。
>
> 对应到程序里：USB 的规矩是 `embedded-hal` 定义的 trait，这里是 I2C 的 trait；鼠标是照着 trait 写的驱动程序；不同品牌的电脑是不同的 MCU；电脑里把 USB 口做出来的那一部分，是各芯片自己的 HAL crate，比如 `stm32f4xx-hal`、`nrf52-hal`。

`embedded-hal` 这个 crate 给 SPI、I2C、GPIO、UART 等接口定义了 trait。照着这些 trait 写出来的驱动程序，在**任何 MCU** 上都能用——这是 Rust 在嵌入式开发里让代码重复使用的最厉害的一招。

> **📖 名词解释**
> - **`embedded-hal`**：第 15 章介绍过的 crate，专门给硬件接口定 trait。名字里的 HAL 是硬件抽象层（Hardware Abstraction Layer）。
> - **复用（reuse）**：同一份代码，拿到另一块芯片或另一个项目上接着用，不用重写。

### C 和 Rust 对比：一个温度传感器的驱动

C 的版本：

```c
// C —— 驱动和 STM32 的 HAL 紧紧绑在一起
#include "stm32f4xx_hal.h"

float read_temperature(I2C_HandleTypeDef* hi2c, uint8_t addr) {
    uint8_t buf[2];
    HAL_I2C_Mem_Read(hi2c, addr << 1, 0x00, I2C_MEMADD_SIZE_8BIT,
                     buf, 2, HAL_MAX_DELAY);
    int16_t raw = ((int16_t)buf[0] << 4) | (buf[1] >> 4);
    return raw * 0.0625;
}
// 问题：这个驱动只能配 STM32 的 HAL 用。移植到 Nordic 上 = 重写一遍。
```

这个驱动直接用到了 STM32 HAL 里的类型 `I2C_HandleTypeDef` 和函数 `HAL_I2C_Mem_Read`。注释里点出了问题：它只能配 STM32 的 HAL 用，想搬到 Nordic 的芯片上，就得重写。

Rust 的版本：

```rust
// Rust —— 只要 MCU 实现了 embedded-hal，驱动就能在上面跑
use embedded_hal::i2c::I2c;

pub struct Tmp102<I2C> {
    i2c: I2C,
    address: u8,
}

impl<I2C: I2c> Tmp102<I2C> {
    pub fn new(i2c: I2C, address: u8) -> Self {
        Self { i2c, address }
    }

    pub fn read_temperature(&mut self) -> Result<f32, I2C::Error> {
        let mut buf = [0u8; 2];
        self.i2c.write_read(self.address, &[0x00], &mut buf)?;
        let raw = ((buf[0] as i16) << 4) | ((buf[1] as i16) >> 4);
        Ok(raw as f32 * 0.0625)
    }
}

// 在 STM32、Nordic nRF、ESP32、RP2040 上都能用——任何带 embedded-hal I2C 实现的芯片都行
```

这个驱动没有写死“用哪块芯片的 I2C”。`Tmp102<I2C>` 里留了一个空格 `I2C`，这就是泛型（第 10 章讲过）：带“空格”的代码模板。`impl<I2C: I2c>` 的意思是：凡是把 `I2c` 这张能力清单上的事都做到了的类型，都能填进这个空格。所以同一份驱动，换一块芯片，只要把那块芯片的 I2C 填进空格就行。

> **📖 名词解释**
> - **紧耦合（tightly coupled）**：两段代码绑得太紧，动一个就得跟着动另一个。
> - **移植（porting）**：把程序搬到另一种芯片或系统上，让它在那儿也能跑。

```mermaid
graph TD
    subgraph "C 驱动的结构"
        CD["温度驱动"]
        CD --> STM["STM32 HAL"]
        CD -.->|"移植 = 重写"| NRF["Nordic HAL"]
        CD -.->|"移植 = 重写"| ESP["ESP-IDF"]
    end
    
    subgraph "Rust embedded-hal 的结构"
        RD["温度驱动<br/>impl&lt;I2C: I2c&gt;"]
        RD --> EHAL["embedded-hal::I2c trait"]
        EHAL --> STM2["stm32f4xx-hal"]
        EHAL --> NRF2["nrf52-hal"]
        EHAL --> ESP2["esp-hal"]
        EHAL --> RP2["rp2040-hal"]
        NOTE["驱动只写一次，<br/>所有芯片上都能跑"]
    end
    
    style CD fill:#ffa07a,color:#000
    style RD fill:#91e5a3,color:#000
    style EHAL fill:#91e5a3,color:#000
    style NOTE fill:#91e5a3,color:#000
```

看图的方法：这是从上到下画的图（`graph TD` 里的 TD 就是 top-down，自上而下）。大框把一组的零件圈在一起，箭头表示“靠的是谁”：实线是直接靠着它，虚线上写着“移植 = 重写”。颜色上，C 的温度驱动涂的是 `#ffa07a`（偏橙红），Rust 这边的驱动、trait 和那句提示涂的是 `#91e5a3`（浅绿）。

把图翻译成大白话：C 的温度驱动只连着 STM32 HAL。想搬到 Nordic HAL 或者 ESP-IDF 上，走的都是写着“移植 = 重写”的虚线。这三样是三家芯片厂商各自的库。Rust 的温度驱动只连着 `embedded-hal::I2c trait` 这一个方框，而这个方框下面接着四种芯片的 HAL，所以驱动只写一次，四种芯片上都能跑。

## 全局分配器的设置

先打个比方。

> **💡 生活比喻**
> 第 15 章说过，堆是仓库，全局分配器是仓库管理员。用标准库的时候，标准库已经替你配好了一个管理员。到了没有操作系统的芯片上，仓库在哪儿、有多大、管理员是谁，都得你自己指定。下面这段代码做的正是这三件事：选一个管理员（`#[global_allocator]`），圈出一块地当仓库（`HEAP_MEM`，4096 个字节），再让管理员到这块地上上岗（`HEAP.init(...)`）。

`alloc` 这个 crate 给你 `Vec`、`String`、`Box`——可是你得告诉 Rust，堆内存是从哪儿来的。这就相当于在你的平台上实现 `malloc()`（C 里申请堆内存的函数，第 15 章讲过）：

```rust
#![no_std]
extern crate alloc;

use alloc::vec::Vec;
use alloc::string::String;
use embedded_alloc::LlffHeap as Heap;

#[global_allocator]
static HEAP: Heap = Heap::empty();

#[cortex_m_rt::entry]
fn main() -> ! {
    // 用一块内存区域初始化分配器
    // （通常是 RAM 里一截没被栈和静态数据用到的部分）
    {
        const HEAP_SIZE: usize = 4096;
        static mut HEAP_MEM: [u8; HEAP_SIZE] = [0; HEAP_SIZE];
        // SAFETY: HEAP_MEM 只在这里、初始化的时候被访问一次，这时还没有任何分配发生。
        unsafe { HEAP.init(HEAP_MEM.as_ptr() as usize, HEAP_SIZE) }
    }

    // 现在可以用堆上的类型了！
    let mut log_buffer: Vec<u8> = Vec::with_capacity(256);
    let name: String = String::from("sensor_01");
    // ...

    loop {}
}
```

> **📖 名词解释**
> - **全局分配器（global allocator）**：第 15 章讲过，就是仓库管理员：你要一块堆内存，他划一块给你；你不用了，他收回去。“全局”的意思是整个程序都用这一个。
> - **`embedded_alloc`**：代码里用的一个现成的分配器 crate。`LlffHeap as Heap` 的意思是把它的 `LlffHeap` 类型另外起个短名字，叫 `Heap`。
> - **静态数据（static data）**：放在 `static` 变量里的数据，程序一开始就存在，一直到程序结束都在（第 15 章讲过）。

| C 的堆设置 | Rust 里的对应做法 |
|-------------|-----------------|
| `_sbrk()` / 自己写的 `malloc()` | `#[global_allocator]` + `Heap::init()` |
| `configTOTAL_HEAP_SIZE`（FreeRTOS 里） | `HEAP_SIZE` 常量 |
| `pvPortMalloc()` | `alloc::vec::Vec::new()` —— 自动完成 |
| 堆用光了 → 未定义行为 | `alloc_error_handler` → 有控制的 panic |

> **📖 名词解释**
> - **FreeRTOS**：一个给 MCU 用的小型实时操作系统。
> - **`_sbrk()`**：C 的 `malloc()` 在底下向系统要内存时调用的函数。“自己写的 `malloc()`”，就是连这些底层活儿也自己包了。
> - **`configTOTAL_HEAP_SIZE`**：FreeRTOS 的一个配置项，规定它管的堆有多大。
> - **`pvPortMalloc()`**：FreeRTOS 里相当于 `malloc()` 的函数。
> - **堆用光了（heap exhaustion）**：堆已经没有空地方了，再要内存也要不到。
> - **`alloc_error_handler`**：分配内存失败时去执行的处理函数。“有控制的 panic”的意思是：这件事是按你安排好的方式收场的，不是毫无准备地出乱子。

## `no_std` 和 `std` 混用的工作区

先打个比方。

> **💡 生活比喻**
> 一台小设备和一台大电脑要按同样的格式写消息、读消息，两边就得先有一份共同的约定。这份约定像一本**暗号本**：上面写着“一条消息的第一格是传感器编号，第二格是读数，第三格是故障码”。只要暗号本里只写“消息怎么写、怎么读”，一个字都不提“要用什么纸、什么笔”，小设备和大电脑就都能照着它办事。
>
> 反过来，要是暗号本里写了“得用大电脑才有的东西”，小设备就照不了。要是两边各抄一本，改了一边忘了另一边，消息就对不上了。
>
> 对应到程序里：暗号本是 `protocol` 这个 crate；小设备是跑在 MCU 上的固件；大电脑是 Linux 上的主机工具；“不提用什么纸笔”就是 `#![no_std]`，也就是不依赖标准库；“两边各抄一本”就是把代码重复写两遍。

> **📖 名词解释**
> - **工作区（workspace）**：把好几个包（crate）放在一起管理的一个大项目。
> - **库 crate（library crate）和二进制 crate（binary crate）**：库 crate 是给别人拿去用的“零件”，自己不能单独运行；二进制 crate 是能直接运行的程序。
> - **`std` 和 `no_std`**：`std` 是 Rust 的标准库，一只大工具箱，读写文件、联网这些工具都在里面，但前提是有操作系统撑着。`#![no_std]` 是写在 crate 开头的一句话：“这只大工具箱我不要了。”
> - **MCU（微控制器，也叫单片机）**：一块芯片就是一台极简单的小计算机，常用在电器和设备里。
> - **固件（firmware）**：存在设备芯片里、一通电就运行的软件。
> - **主机工具（host tool）**：运行在你的电脑（主机）上的程序。这里指的是 Linux 上的那个命令行工具。

真实的项目（比如一个大型的 Rust 工作区）里，常常同时有下面两样东西：

- `no_std` 的库 crate（library crate），装的是不挑硬件、搬到哪块芯片上都能用的逻辑代码
- `std` 的二进制 crate（binary crate），负责的是在 Linux 上运行的那一层应用

下面这张图是一个这样的工作区里的文件夹和文件。像树杈一样的竖线表示“里面有什么”，`#` 后面的英文注释说的是每个东西的用途。其中 `lib.rs` 是库 crate 的入口文件，`main.rs` 是可执行程序的入口文件。代码块不能改，先看图，下面按行用中文说一遍：

```text
workspace_root/
├── Cargo.toml              # [workspace] members = [...]
├── protocol/               # no_std — wire protocol, parsing
│   ├── Cargo.toml          # no default-features, no std
│   └── src/lib.rs          # #![no_std]
├── driver/                 # no_std — hardware abstraction
│   ├── Cargo.toml
│   └── src/lib.rs          # #![no_std], uses embedded-hal traits
├── firmware/               # no_std — MCU binary
│   ├── Cargo.toml          # depends on protocol, driver
│   └── src/main.rs         # #![no_std] #![no_main]
└── host_tool/              # std — Linux CLI tool
    ├── Cargo.toml          # depends on protocol (same crate!)
    └── src/main.rs         # Uses std::fs, std::net, etc.
```

- `workspace_root/`：工作区的根文件夹。它的 `Cargo.toml` 里写着 `[workspace]`，其中的 `members = [...]` 列出了工作区有哪些成员。
- `protocol/`：一个 `no_std` crate，负责通信协议（wire protocol，设备之间隔着线路传数据时约定的格式）和解析（parsing，把收到的一串字节拆成有意义的几段）。
    - `protocol/Cargo.toml`：不带默认功能（default-features），不用 `std`。
    - `protocol/src/lib.rs`：开头写着 `#![no_std]`。
- `driver/`：一个 `no_std` crate，负责硬件抽象（hardware abstraction，把具体硬件的差别藏起来，对外只给一套统一的用法）。
    - `driver/src/lib.rs`：开头写着 `#![no_std]`，用的是 `embedded-hal` 里的 trait。
- `firmware/`：一个 `no_std` crate，是要放到 MCU 上运行的二进制程序。
    - `firmware/Cargo.toml`：依赖 `protocol` 和 `driver`。
    - `firmware/src/main.rs`：开头写着 `#![no_std] #![no_main]`。后一句的意思是：不用 Rust 平常的启动入口。
- `host_tool/`：一个用 `std` 的 crate，是 Linux 上的命令行工具（CLI，Command-Line Interface）。
    - `host_tool/Cargo.toml`：依赖 `protocol`（注意，是同一个 crate！）。
    - `host_tool/src/main.rs`：用了 `std::fs`（标准库里管文件的部分）、`std::net`（标准库里管网络的部分）等。

这里面的关键套路是：`protocol` 这个 crate 写了 `#![no_std]`，所以它**既**能为 MCU 固件编译，**也**能为 Linux 主机工具编译。同一份代码两边共用，一点也不用重复写。

下面是 `protocol` 这个 crate 的 `Cargo.toml`。代码块和里面的英文注释都不能改，先原样放着，下面用中文解释：

```toml
# protocol/Cargo.toml
[package]
name = "protocol"

[features]
default = []
std = []  # Optional: enable std-specific features when building for host

[dependencies]
serde = { version = "1", default-features = false, features = ["derive"] }
# Note: default-features = false drops serde's std dependency
```

- 第 1 行注释说明这是 `protocol/Cargo.toml`。
- `[package]` 下的 `name = "protocol"`：这个包叫 `protocol`。
- `[features]` 这一段列的是特性开关（feature）。`default = []` 表示默认一个开关都不开；`std = []` 是一个可选的开关，注释说：给主机编译的时候，可以打开它，启用只有 `std` 环境才有的功能。
- `[dependencies]` 下只有一行：用 `serde`，版本是 `1`。`default-features = false` 表示不要 `serde` 默认附带的那套功能；`features = ["derive"]` 表示只额外打开 `derive` 这一项功能。
- 最后一行注释提醒：`default-features = false` 去掉了 `serde` 对 `std` 的依赖。

再看 `protocol/src/lib.rs` 里的代码：

```rust
// protocol/src/lib.rs
#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "std")]
extern crate std;

extern crate alloc;
use alloc::vec::Vec;
use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct DiagPacket {
    pub sensor_id: u16,
    pub value: i32,
    pub fault_code: u16,
}

// 这个函数在 no_std 和 std 两种环境下都能用
pub fn parse_packet(data: &[u8]) -> Result<DiagPacket, &'static str> {
    if data.len() < 8 {
        return Err("packet too short");
    }
    Ok(DiagPacket {
        sensor_id: u16::from_le_bytes([data[0], data[1]]),
        value: i32::from_le_bytes([data[2], data[3], data[4], data[5]]),
        fault_code: u16::from_le_bytes([data[6], data[7]]),
    })
}
```

把这段代码拆开看：

1. 第一行 `#![cfg_attr(not(feature = "std"), no_std)]` 是一句有条件的话：如果没有打开 `std` 这个特性开关，就在 crate 开头加上 `no_std`（等于写了 `#![no_std]`）；如果打开了，就不加。所以给 MCU 编译时，它是 `no_std` 的；给 Linux 主机编译时，它又能用上 `std`。
2. `#[cfg(feature = "std")]` 下面的 `extern crate std;` 只在打开 `std` 开关时才会被编译，作用是把标准库明确地拿进来用。`extern crate alloc;` 则是把 `alloc` 这个 crate 拿进来，这样下面才能写 `use alloc::vec::Vec;`。
3. `DiagPacket` 是一个结构体，表示一条诊断数据包，里面有三栏：传感器编号 `sensor_id`、读数 `value`、故障码 `fault_code`。它上面的 `#[derive(Debug, Serialize, Deserialize)]` 让编译器自动替它实现三张能力清单：`Debug`（能打印出来给人看）、`Serialize` 和 `Deserialize`（序列化和反序列化：把东西打包成文字或字节；再拆包还原）。

`parse_packet` 这个函数在 `no_std` 和 `std` 两种环境下都能用。它拿到一串字节 `data: &[u8]`，拆出一个 `DiagPacket` 交给你：

- 字节少于 8 个，就返回错误 `"packet too short"`（数据包太短）。
- 够 8 个字节，就把前 2 个字节拼成 `sensor_id`，中间 4 个字节拼成 `value`，最后 2 个字节拼成 `fault_code`。`u16::from_le_bytes([...])` 的意思是“按小端序把括号里的字节拼成一个数”。
- 返回类型 `Result<DiagPacket, &'static str>` 的意思是：成功时给一个 `DiagPacket`，失败时给一段文字。

> **📖 名词解释**
> - **特性开关（feature）**：写在 `Cargo.toml` 的 `[features]` 段里、起好名字的开关。编译时可以打开或关掉，代码里用 `#[cfg(feature = "名字")]` 判断它有没有打开。
> - **`cfg_attr`**：有条件的属性。括号里先写条件，再写属性：条件成立，才把那个属性加上。属性（attribute）是写在 `#[...]` 或 `#![...]` 里、贴在代码旁边的标签，用来告诉编译器一些额外的话；带 `!` 的属性贴在整个 crate 上。
> - **`alloc` crate**：管堆内存的库，`Vec`、`String`、`Box` 都要靠它。`no_std` 环境下想用堆，就得把它拿进来。
> - **`serde`**：一个帮你做序列化和反序列化的 crate。序列化是把东西打包成文字或字节，方便保存和运输；反序列化是拆包还原。`Serialize` 和 `Deserialize` 是它的两张能力清单，`derive` 这项功能打开以后，才能用 `#[derive(Serialize, Deserialize)]` 让编译器自动实现它们。
> - **`Debug`**：一张能力清单，会做“把自己打印出来给人看”这件事。
> - **`&[u8]`**：一段字节的只读借用；`u8` 是 8 位无符号整数，也就是一个字节。
> - **小端序（little-endian）**：把几个字节拼成一个数的一种规矩：排在前的字节是低位，排在后的字节是高位。`from_le_bytes` 里的 `le` 就是 little-endian 的缩写。
> - **`Result<T, E>`**：`Result` 表示一次操作的成功（`Ok`）或失败（`Err`）：成功时带一个 `T`，失败时带一个 `E`。

## 练习：硬件抽象层（HAL）驱动程序

先打个比方。

> **💡 生活比喻**
> 一位调灯师傅只管下命令：“把编号 2 的灯调到亮度 128。”他自己不碰电线，只把命令写在一张两格的条子上（第一格写灯的编号，第二格写亮度），交给递条子的人。条子是怎么送到的——走路送、骑车送，还是飞鸽传书——调灯师傅一概不管，他只要求递条子的人“会递条子”。
>
> 测试的时候没有真的递条子的人，就请一位**替身演员**：他哪儿也不去，只把收到的每张条子原样抄在本子上。测试做完，翻开本子一对：“收到的条子是不是‘2 号，128’？”对上了，说明调灯师傅的命令下对了。
>
> 对应到程序里：调灯师傅是 `LedController`；两格的条子是 `[led_index, brightness_value]` 这 2 个字节；递条子的人是填进空格 `SPI` 里的类型，它必须会做 `SpiDevice` 这张能力清单上的事；替身演员是 `MockSpi`；抄条子的本子是 `transactions`；翻开本子核对，就是测试里的 `assert_eq!`。

> **📖 名词解释**
> - **驱动（driver）**：专门负责指挥某一样硬件的代码。别的代码想让这个硬件干活，只管找驱动，不用自己操心细节。
> - **LED 控制器**：负责控制一排小灯（LED，发光二极管）的零件。这里说的是一个假想的、通过 SPI 接收命令的 LED 控制器。
> - **硬件抽象层（Hardware Abstraction Layer，HAL）**：夹在驱动和具体硬件中间的一层。它只规定“要会做哪些事”（也就是 trait），不关心具体硬件怎么做。`embedded-hal` 就是 Rust 里这样的一层。
> - **SPI**：芯片和外围零件之间传数据的一种常用约定，数据一个字节一个字节地按顺序送过去。
> - **泛型和 `LedController<SPI>`**：泛型是带“空格”的代码模板，用的时候把具体类型填进去。`LedController<SPI>` 里的 `SPI` 就是那个空格：填进去的可以是任何一种会做 SPI 这件事的类型。
> - **`SpiDevice`**：`embedded-hal` 里的一张能力清单，上面列着一个 SPI 设备要会做的事：`write`（写）、`read`（读）、`transfer`（一边发一边收）等。
> - **mock（替身）**：测试时用来顶替真实对象的假对象。它不去碰真的硬件，只按你事先安排好的方式回答。`MockSpi` 就是一个替身 SPI。
> - **`u8`**：8 位无符号整数，只能表示 0 到 255 之间的数。所以灯的编号和亮度都是这种数。
> - **`Result<(), SPI::Error>`**：`Result` 表示成功（`Ok`）或失败（`Err`）。括号里的 `()` 表示“成功时什么都不带”；`SPI::Error` 表示“失败时带的错误，是这种 SPI 自己定的那一种”。

给一个假想的 LED 控制器写一个 `no_std` 驱动，这个控制器通过 SPI 通信。驱动要借助 `embedded-hal` 写成泛型的：不管底下是哪一种 SPI 实现，都能填进来用。

**要求：**

1. 定义一个 `LedController<SPI>` 结构体
2. 实现 `new()`、`set_brightness(led: u8, brightness: u8)` 和 `all_off()`
3. SPI 协议：把 `[led_index, brightness_value]` 当成一次 2 字节的传输发出去
4. 用一个 mock（替身）SPI 实现来写测试

起步代码如下，要你补的地方用 `TODO` 标出来了：

```rust
// 起步代码
#![no_std]
use embedded_hal::spi::SpiDevice;

pub struct LedController<SPI> {
    spi: SPI,
    num_leds: u8,
}

// TODO：实现 new()、set_brightness()、all_off()
// TODO：写一个 MockSpi，用来做测试
```

<details><summary>参考答案（点击展开）</summary>

```rust
#![no_std]
use embedded_hal::spi::SpiDevice;

pub struct LedController<SPI> {
    spi: SPI,
    num_leds: u8,
}

impl<SPI: SpiDevice> LedController<SPI> {
    pub fn new(spi: SPI, num_leds: u8) -> Self {
        Self { spi, num_leds }
    }

    pub fn set_brightness(&mut self, led: u8, brightness: u8) -> Result<(), SPI::Error> {
        if led >= self.num_leds {
            return Ok(()); // 超出范围的 LED 悄悄忽略
        }
        self.spi.write(&[led, brightness])
    }

    pub fn all_off(&mut self) -> Result<(), SPI::Error> {
        for led in 0..self.num_leds {
            self.spi.write(&[led, 0])?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 替身 SPI：把每一次传输的数据都记下来
    struct MockSpi {
        transactions: Vec<Vec<u8>>,
    }

    // 给替身用的最简单的错误类型
    #[derive(Debug)]
    struct MockError;
    impl embedded_hal::spi::Error for MockError {
        fn kind(&self) -> embedded_hal::spi::ErrorKind {
            embedded_hal::spi::ErrorKind::Other
        }
    }

    impl embedded_hal::spi::ErrorType for MockSpi {
        type Error = MockError;
    }

    impl SpiDevice for MockSpi {
        fn write(&mut self, buf: &[u8]) -> Result<(), Self::Error> {
            self.transactions.push(buf.to_vec());
            Ok(())
        }
        fn read(&mut self, _buf: &mut [u8]) -> Result<(), Self::Error> { Ok(()) }
        fn transfer(&mut self, _r: &mut [u8], _w: &[u8]) -> Result<(), Self::Error> { Ok(()) }
        fn transfer_in_place(&mut self, _buf: &mut [u8]) -> Result<(), Self::Error> { Ok(()) }
        fn transaction(&mut self, _ops: &mut [embedded_hal::spi::Operation<'_, u8>]) -> Result<(), Self::Error> { Ok(()) }
    }

    #[test]
    fn test_set_brightness() {
        let mock = MockSpi { transactions: vec![] };
        let mut ctrl = LedController::new(mock, 4);
        ctrl.set_brightness(2, 128).unwrap();
        assert_eq!(ctrl.spi.transactions, vec![vec![2, 128]]);
    }

    #[test]
    fn test_all_off() {
        let mock = MockSpi { transactions: vec![] };
        let mut ctrl = LedController::new(mock, 3);
        ctrl.all_off().unwrap();
        assert_eq!(ctrl.spi.transactions, vec![
            vec![0, 0], vec![1, 0], vec![2, 0],
        ]);
    }

    #[test]
    fn test_out_of_range_led() {
        let mock = MockSpi { transactions: vec![] };
        let mut ctrl = LedController::new(mock, 2);
        ctrl.set_brightness(5, 255).unwrap(); // 超出范围——被忽略
        assert!(ctrl.spi.transactions.is_empty());
    }
}
```

</details>

把参考答案拆开看：

- `impl<SPI: SpiDevice> LedController<SPI>`：这里的 `SPI: SpiDevice` 是在给空格定规矩：填进来的类型必须会做 `SpiDevice` 这张能力清单上的事。
- `new(spi, num_leds)`：把递条子的人（`spi`）和灯的数量（`num_leds`）存进结构体。
- `set_brightness(led, brightness)`：先检查灯的编号。编号大于等于灯的数量，说明根本没有这盏灯，这时它什么都不发，直接返回 `Ok(())`，代码注释说的“悄悄忽略”就是这一步。检查通过，就把 `[led, brightness]` 这 2 个字节交给 `self.spi.write(...)` 发出去。
- `all_off()`：从 0 号灯到最后一盏灯，每一盏都发一次 `[led, 0]`（亮度 0）。行尾的 `?` 运算符的意思是：哪一次发送失败了，就把错误原样交出去，不再往下做。

`MockSpi` 这个替身要怎样才算一个合格的 SPI 设备？代码里做了三件事：

1. 给它配一种最简单的错误类型 `MockError`，并说明这种错误算“其他”一类（`ErrorKind::Other`）。
2. 用 `impl embedded_hal::spi::ErrorType for MockSpi` 声明：`MockSpi` 出的错就是 `MockError` 这一种。
3. 用 `impl SpiDevice for MockSpi` 把能力清单上的方法一个个写出来。其中只有 `write` 干了点事：把收到的字节复制一份（`buf.to_vec()`），记到 `transactions` 这个本子上。其余几个方法（`read`、`transfer` 等）在这个练习里用不到，都直接返回 `Ok(())`。

三个测试查的是同一本“本子”：

1. `test_set_brightness`：造一个有 4 盏灯的控制器，调用 `set_brightness(2, 128)`，然后断言本子里只有一张条子：`[2, 128]`。
2. `test_all_off`：造一个有 3 盏灯的控制器，调用 `all_off()`，然后断言本子里依次是 `[0, 0]`、`[1, 0]`、`[2, 0]` 三张条子。
3. `test_out_of_range_led`：只有 2 盏灯（编号 0 和 1），却去调编号 5 的灯。断言本子是空的：那条命令被忽略了，什么都没发出去。

> **📖 名词解释**
> - **`#[cfg(test)]` 和 `mod tests`**：把测试装进一个只在跑测试时才会编译的模块。`use super::*;` 的意思是把上一层（也就是被测的正式代码）的东西都拿进来用。因为这个模块是外层的子模块，所以测试里能直接翻开 `ctrl.spi.transactions`，虽然 `spi` 这个字段没有写 `pub`。
> - **`unwrap()`**：把 `Result` 里成功的值拿出来；碰到失败就 panic（程序发现自己出了处理不了的错，停下来报告一条错误信息）。
> - **断言**：一句“我断定……”的话。`assert_eq!(a, b)` 断定 a 和 b 相等，`assert!(x)` 断定 x 是 `true`；断定不成立，测试就失败。
> - **`ErrorKind`**：`embedded-hal` 给错误分的类别，`Other` 是其中的“其他”。

## 调试嵌入式 Rust——probe-rs、defmt 和 VS Code

先打个比方。

> **💡 生活比喻**
> 把你的电脑想成总部，把芯片想成远处的一间小车间。总部隔着墙，没法直接对车间喊话，得拉一部专线电话进去，这部电话就是**调试探针**。电话有好几个牌子。以前总部要两套设备配合，才打得通这个电话：一套负责拨号、接通线路（OpenOCD），一套负责通话、下指令（GDB）。现在换成一个软件 probe-rs，拨号和通话它全包了，而且电话不管是什么牌子，它都认得。
>
> 对应到程序里：总部是你的电脑；专线电话是调试探针；电话的牌子是 CMSIS-DAP、ST-Link、J-Link 这些；“拨号、接通线路”是 OpenOCD 干的事；“通话、下指令”是 GDB 干的事；probe-rs 一个工具把这两件事都做了。

写 C 语言固件的开发者，调试时通常用 OpenOCD + GDB，或者用某家厂商专门出的 IDE（Keil、IAR、Segger Ozone）。Rust 的嵌入式生态圈已经共同选定了 **probe-rs**，把它当作统一的调试探针接口：只用这一个 Rust 原生的工具，就取代了 OpenOCD + GDB 这整套。

> **📖 名词解释**
> - **调试（debug）**：程序跑得不对劲的时候，找出哪里出了毛病、为什么会这样，这个过程就叫调试。
> - **调试器（debugger）**：帮你看程序运行时内部情况的工具，比如让程序跑到某处暂停，看看变量此刻的值。
> - **调试探针（debug probe）**：一小块硬件，一头接电脑，一头接电路板。电脑靠它跟芯片里的程序“对话”：往芯片里烧录程序、让程序暂停、查看程序内部。
> - **CMSIS-DAP、ST-Link、J-Link**：常见的几种调试探针。CMSIS-DAP 是一种通用的标准，ST-Link 和 J-Link 是两款产品。
> - **OpenOCD 和 GDB**：OpenOCD 是电脑上的一个程序，负责通过调试探针跟芯片打交道；GDB 是一个通用的调试器程序，负责下“暂停”“查看”这类调试指令。两个要配合着用。
> - **IDE（集成开发环境，Integrated Development Environment）**：把写代码、编译、调试装在一起的一套软件。Keil、IAR、Segger Ozone 都是嵌入式开发里用的 IDE。
> - **生态圈（ecosystem）**：围着 Rust 嵌入式转的一整套工具和库，还有写它们、用它们的人。
> - **Rust 原生（Rust-native）**：用 Rust 写成、Rust 圈子里自己做的工具。

### probe-rs：一站式调试探针工具

`probe-rs` 取代了 OpenOCD + GDB 这对组合。它开箱就支持 CMSIS-DAP、ST-Link、J-Link 这些调试探针（“开箱就能用”的意思是：装好就直接认得，不用另外配置）：

```bash
# Install probe-rs (includes cargo-flash and cargo-embed)
cargo install probe-rs-tools

# Flash and run your firmware
cargo flash --chip STM32F401RE --release

# Flash, run, and open RTT (Real-Time Transfer) console
cargo embed --chip STM32F401RE
```

这个代码块里的 `#` 后面是英文注释，代码块不能改，这里用中文说一遍：

- `cargo install probe-rs-tools`：安装 probe-rs。注释说，这一步会连带装上 `cargo-flash` 和 `cargo-embed` 两个工具，所以后面才能用 `cargo flash`、`cargo embed` 这样的命令。`cargo install` 是 Cargo 的一条子命令，用来把一个工具的源码下载下来、编译好、装到你的电脑上。
- `cargo flash --chip STM32F401RE --release`：烧录并运行你的固件。`--chip STM32F401RE` 指定芯片的型号；`--release` 表示用 release 版本来构建。
- `cargo embed --chip STM32F401RE`：烧录、运行，并且打开 RTT（Real-Time Transfer，实时传输）控制台。

**probe-rs 和 OpenOCD + GDB 的对比：**

| 方面 | OpenOCD + GDB | probe-rs |
|--------|--------------|----------|
| 安装 | 两个分开的软件包，外加脚本 | `cargo install probe-rs-tools` |
| 配置 | 每块板子、每个探针各写一份 `.cfg` 文件 | `--chip` 选项，或者一个 `Embed.toml` |
| 控制台输出 | 半主机（semihosting，非常慢） | RTT（速度约是它的 10 倍） |
| 日志框架 | `printf` | `defmt`（结构化的，零成本） |
| 烧录算法 | XML 格式的 pack 文件 | 内置支持 1000 多种芯片 |
| GDB 支持 | 原生 | `probe-rs gdb` 适配器 |

> **📖 名词解释**
> - **烧录（flash）**：把编译好的固件写进芯片里的闪存（flash，芯片里断电也不会丢的存储空间）。
> - **控制台（console）**：电脑上的一块终端窗口。你在里面敲命令，芯片输出的文字也显示在这里。
> - **半主机（semihosting）**：芯片上的程序要输出文字时，自己不动手，而是停下来，请调试探针另一头的电脑代劳。每调用一次，CPU 都得停下来等，所以非常慢。
> - **RTT（Real-Time Transfer，实时传输）**：芯片和电脑之间传文字的一条快速通道。数据先放进芯片内存里的一块缓冲区，电脑通过调试探针来取，所以写日志的程序不必停下来等，这就是“不阻塞”。
> - **日志框架（log framework）**：一套帮你“记话”的工具。程序运行时发生了什么，靠它一行一行报出来。
> - **结构化（structured）**：报出来的不是一串已经排好版的文字，而是带类型的数据：哪个是整数、哪个是文字，都分得清。
> - **零成本（zero-cost）**：写起来更方便，编译出来的代码却和亲手写的高效代码一样快，不多花性能。
> - **XML pack 文件**：用 XML 这种格式写的芯片支持包（pack）文件，里面描述一款芯片的存储器怎样布置、怎样烧写。
> - **适配器（adapter）**：让原本只认 GDB 的工具也能接上 `probe-rs`。`probe-rs gdb` 这条命令就是它：运行以后，GDB 可以连到它开的调试服务上，下面 `Embed.toml` 里那个 1337 端口就是留给它的。

### `Embed.toml`——项目配置

不用再同时应付 `.cfg` 和 `.gdbinit` 这两种文件了，`probe-rs` 只用一个配置文件。就像把以前散在好几张纸上的设置，合成了一张设置卡：

```toml
# Embed.toml — placed in your project root
[default.general]
chip = "STM32F401RETx"

[default.rtt]
enabled = true           # Enable Real-Time Transfer console
channels = [
    { up = 0, mode = "BlockIfFull", name = "Terminal" },
]

[default.flashing]
enabled = true           # Flash before running
restore_unwritten_bytes = false

[default.reset]
halt_afterwards = false  # Start running after flash + reset

[default.gdb]
enabled = false          # Set true to expose GDB server on :1337
gdb_connection_string = "127.0.0.1:1337"
```

这个 `Embed.toml` 里的英文注释同样不能改，下面按段用中文说明：

- 第 1 行注释：`Embed.toml` 放在你的项目根目录（最外层那一层文件夹）里。
- 每一段的标题都以 `[default.` 开头，意思是这些都属于名叫 `default`（默认）的那一套设置。
- `[default.general]`：一般设置。`chip = "STM32F401RETx"` 指定目标芯片的型号。
- `[default.rtt]`：RTT 的设置。`enabled = true` 的注释说，这一项是打开 RTT 控制台。`channels` 里列了一个通道：`up = 0` 是 0 号上行通道（方向从芯片到电脑）；`mode = "BlockIfFull"` 表示缓冲区写满时等一等再写；`name = "Terminal"` 是给这个通道起的名字。
- `[default.flashing]`：烧录的设置。`enabled = true` 的注释说，运行之前先烧录。`restore_unwritten_bytes = false` 表示烧录时没被写到的那部分字节，烧完以后不恢复成原来的样子。
- `[default.reset]`：复位的设置。`halt_afterwards = false` 的注释说，烧录并复位之后直接开始运行，不停下来。
- `[default.gdb]`：GDB 的设置。`enabled = false` 的注释说，改成 `true` 就会在 1337 端口上开一个 GDB 服务。`gdb_connection_string = "127.0.0.1:1337"` 是 GDB 要连接的地址，`127.0.0.1` 就是本机（`localhost`）。

```bash
# With Embed.toml, just run:
cargo embed              # Flash + RTT console — zero flags needed
cargo embed --release    # Release build
```

注释说的是：有了 `Embed.toml`，只要运行下面的命令。

- `cargo embed`：烧录并打开 RTT 控制台，一个选项都不用加。
- `cargo embed --release`：做 release 版本的构建。

> **📖 名词解释**
> - **`.cfg` 文件**：OpenOCD 用的配置文件，每块板子、每个探针都可能要一份。
> - **`.gdbinit`**：GDB 启动时自动执行的一批命令。
> - **端口（port）**：一个数字编号，像门牌号。同一台电脑上开着好几个服务，靠端口号来区分。`1337` 就是这里给 GDB 服务用的门牌号。
> - **复位（reset）**：让芯片重新从头开始，就像把设备关掉再打开。

### defmt：把格式化推迟的嵌入式日志工具

先打个比方。

> **💡 生活比喻**
> 一本《通知模板》上有好多句话，每句话都留着空格，比如“传感器（　）的温度是（　）℃”。要发通知的时候，发通知的人不抄整句话，只在小纸条上写“第 12 句，空里填 4A、23.5”。模板册放在收通知的人那里：他翻到第 12 句，把数填进空格，就得到了完整的一句话。
>
> 这样做有两个好处：纸条很短，送起来快；发通知的人手里也不用存整本模板。
>
> 对应到程序里：模板册是格式字符串，留在电脑那头的 ELF 文件里；小纸条是芯片发出去的“一个索引加上参数的字节”；“12”是索引；“填空”叫格式化，`defmt` 把它推迟到电脑那一头去做，所以叫推迟格式化（deferred formatting）。

`defmt`（deferred formatting，推迟格式化）取代了用 `printf` 调试的办法。格式字符串存在 ELF 文件里，不存进闪存，所以芯片上的日志调用，只需要发出一个索引，再加上参数的字节。这样一来，打日志比 `printf` **快 10–100 倍**，占用的闪存空间也只是一小部分：

> **📖 名词解释**
> - **日志（log）**：程序运行时顺手记下的“我做到了哪一步、数值是多少”这类记录，报给外面的人看。
> - **`printf`**：C 语言里用来打印文字的函数。C 程序员调试时最常用的办法，就是在代码里多加几行 `printf`。
> - **格式字符串（format string）**：带着空格的句子模板，比如代码里的 `"Sensor {:#06X}: {:.1}°C"`，花括号就是空格。
> - **格式化（formatting）**：把数填进空格、排成一句完整的话。
> - **ELF 文件**：编译出来的程序文件的一种常见格式，放在你的电脑上。说格式字符串“存在 ELF 文件里”，意思是整句模板留在电脑这一头，不占芯片的空间。
> - **索引（index）**：一个编号，意思是“用第几句模板”。
> - **目标板（target）**：运行固件的那块芯片（电路板），和“主机”（你的电脑）相对。

```rust
#![no_std]
#![no_main]

use defmt::{info, warn, error, debug, trace};
use defmt_rtt as _; // RTT 传输通道——把 defmt 的输出接到 probe-rs

#[cortex_m_rt::entry]
fn main() -> ! {
    info!("Boot complete, firmware v{}", env!("CARGO_PKG_VERSION"));

    let sensor_id: u16 = 0x4A;
    let temperature: f32 = 23.5;

    // 格式字符串留在 ELF 文件里，不进闪存——几乎不占额外开销
    debug!("Sensor {:#06X}: {:.1}°C", sensor_id, temperature);

    if temperature > 80.0 {
        warn!("Overtemp on sensor {:#06X}: {:.1}°C", sensor_id, temperature);
    }

    loop {
        cortex_m::asm::wfi(); // 等待中断
    }
}

// 自定义类型——派生 defmt::Format，而不是 Debug
#[derive(defmt::Format)]
struct SensorReading {
    id: u16,
    value: i32,
    status: SensorStatus,
}

#[derive(defmt::Format)]
enum SensorStatus {
    Ok,
    Warning,
    Fault(u8),
}

// 用法：
// info!("Reading: {:?}", reading);  // <-- 这里用的是 defmt::Format，不是 std 的 Debug
```

代码里有几处要单独说一说：

- `use defmt::{info, warn, error, debug, trace};`：`defmt` 给了五个日志宏，名字就是消息的级别：`info`（信息）、`warn`（警告）、`error`（错误）、`debug`（调试）、`trace`（跟踪）。
- `use defmt_rtt as _;`：接上 RTT 这条传输通道，把 `defmt` 的输出交给 probe-rs。`as _` 表示只把这个 crate 接进来，不引进它的名字。
- `#[cortex_m_rt::entry]` 标在 `main` 上，说明这是固件的入口；`-> !` 表示这个函数永远不会返回。
- `info!("Boot complete, firmware v{}", env!("CARGO_PKG_VERSION"));`：开机完成时记一条日志，报出固件的版本号。`env!(...)` 在编译时把包的版本号填进来，Cargo 编译时会把这个值准备好，放在名叫 `CARGO_PKG_VERSION` 的环境变量里。
- `debug!("Sensor {:#06X}: {:.1}°C", sensor_id, temperature);`：芯片只发出格式字符串的索引，再加上 `sensor_id` 和 `temperature` 这两个值。`{:#06X}` 的意思是“按 16 进制显示，带 `0x` 前缀，总共 6 个字符宽，不够就补 0”；`{:.1}` 的意思是“小数点后保留 1 位”。
- `if temperature > 80.0`：温度超过 80.0，就用 `warn!` 记一条警告，报告这个传感器过热了。
- `loop { cortex_m::asm::wfi(); }`：然后原地循环，调用 `wfi()`（wait for interrupt，等待中断），等中断到来。
- 自己定义的类型（结构体 `SensorReading`、枚举 `SensorStatus`）想用 `defmt` 打印，就照注释说的，派生 `defmt::Format`，而不是平时的 `Debug`。最后两行注释是用法示例：`info!("Reading: {:?}", reading);` 打印一个读数，靠的是 `defmt::Format`，不是 `std` 的 `Debug`。

**defmt 和 `printf`、`log` 的对比：**

| 特性 | C 的 `printf`（半主机） | Rust 的 `log` crate | `defmt` |
|---------|-------------------------|-------------------|---------|
| 速度 | 每次调用约 100ms | 不适用（它需要 `std`） | 每次调用约 1μs |
| 闪存占用 | 完整的格式字符串 | 完整的格式字符串 | 只有索引（几个字节） |
| 传输方式 | 半主机（会让 CPU 停下来） | 串口 / UART | RTT（不阻塞） |
| 结构化输出 | 没有 | 只有文字 | 带类型的，二进制编码的 |
| `no_std` | 靠半主机 | 只有门面（后端需要 `std`） | ✅ 原生支持 |
| 过滤级别 | 手动用 `#ifdef` | `RUST_LOG=debug` | `defmt::println` + features（特性开关） |

> **📖 名词解释**
> - **`log` crate**：Rust 里很常用的一套日志接口，别的日志工具都接在它后面。
> - **门面（facade）和后端（backend）**：门面只提供统一的接口，相当于一个“往这儿写日志”的插口，自己不负责把日志送出去；真正干活、把日志写到终端或文件里的，是接在后面的后端。表格说 `log` 在 `no_std` 下“只有门面”，意思是：它的接口能用，但后端都需要 `std`。
> - **UART**：串口，芯片和电脑之间一bit一bit传数据的一种常用接口。
> - **二进制编码（binary-encoded）**：数据不写成给人看的文字，而是直接按字节存。
> - **过滤级别（filter levels）**：只显示某个级别以上的日志，比如只看警告和错误，不看调试信息。
> - **`#ifdef`**：C 语言预处理的一条指令：“如果定义了某个宏，这段代码才编译”。所以“手动 `#ifdef`”就是靠手动加这种指令来开关日志。
> - **`RUST_LOG=debug`**：把环境变量 `RUST_LOG` 设成 `debug`。`log` 的后端会读这个设置，按它来过滤日志。

### VS Code 的调试配置

先打个比方。

> **💡 生活比喻**
> 看球赛回放的时候，你可以随时按暂停，把画面放大，看清某个球员此刻的动作；也可以倒回去，看这一球是怎样一步步传到这里的。图形化调试器就是程序的“比赛回放”：程序跑到你做过记号的地方（断点）就暂停，你可以查看每个变量此刻的值，也可以顺着调用栈往回看，程序是怎样一层层调用到这里的。
>
> 对应到程序里：按暂停的地方是断点；放大看的球员是变量；“这一球怎样传过来”是调用栈。

装上 `probe-rs` 的 VS Code 扩展，你就能做完整的图形化调试：设断点、查看变量、看调用栈，还有寄存器视图：

```jsonc
// .vscode/launch.json
{
    "version": "0.2.0",
    "configurations": [
        {
            "type": "probe-rs-debug",
            "request": "launch",
            "name": "Flash & Debug (probe-rs)",
            "chip": "STM32F401RETx",
            "coreConfigs": [
                {
                    "programBinary": "target/thumbv7em-none-eabihf/debug/${workspaceFolderBasename}",
                    "rttEnabled": true,
                    "rttChannelFormats": [
                        {
                            "channelNumber": 0,
                            "dataFormat": "Defmt",
                            "showTimestamps": true
                        }
                    ]
                }
            ],
            "connectUnderReset": true,
            "speed": 4000
        }
    ]
}
```

这是 VS Code 里的配置文件 `.vscode/launch.json`，它告诉 VS Code 怎样启动调试。代码块不能改，下面用中文说明各项的意思：

- `"version": "0.2.0"`：这个配置文件格式的版本号。
- `"configurations"`：下面每一个大括号里是一套调试配置，这里只有一套。
    - `"type": "probe-rs-debug"`：用 probe-rs 调试器来调试。
    - `"request": "launch"`：启动，也就是由调试器来启动这次运行，而不是只附着到一个已经在运行的程序上。
    - `"name": "Flash & Debug (probe-rs)"`：这套配置的名字，意思是“烧录并调试（用 probe-rs）”。
    - `"chip": "STM32F401RETx"`：目标芯片的型号。
    - `"coreConfigs"`：针对芯片处理器核心的配置。
        - `"programBinary"`：要烧进去的程序文件。路径里写的是 `target/thumbv7em-none-eabihf/debug/` 目录下、名字和项目文件夹相同的那个文件，其中 `${workspaceFolderBasename}` 会被换成项目文件夹的名字。
        - `"rttEnabled": true`：打开 RTT。
        - `"rttChannelFormats"`：RTT 通道的格式。0 号通道（`"channelNumber": 0`）的数据按 `Defmt` 格式解读，也就是 `defmt` 的日志，并且显示时间戳（`"showTimestamps": true`）。时间戳就是每条日志是什么时候记下的。
    - `"connectUnderReset": true`：连接调试接口时，先把芯片按在复位状态。
    - `"speed": 4000`：连接速度设为 4000。

安装这个扩展：

```rust
ext install probe-rs.probe-rs-debugger
```

这行命令是在 VS Code 里敲的：`ext install` 是 VS Code“安装扩展”的命令，`probe-rs.probe-rs-debugger` 是这个扩展的名字。

> **📖 名词解释**
> - **VS Code**：一款写代码用的软件（编辑器）。
> - **扩展（extension，也叫插件）**：给软件加上新功能的小程序。这里说的扩展就是 `probe-rs` 的调试扩展 `probe-rs-debugger`。
> - **断点（breakpoint）**：事先在代码某一行上做的记号。程序跑到这一行，就暂停下来，等你查看。
> - **调用栈（call stack）**：一份“程序是怎样一层层调用到当前位置”的记录。
> - **寄存器（register）**：处理器里面存数据的小格子。寄存器视图让你直接看到这些格子此刻的值。
> - **图形化（GUI，Graphical User Interface）**：用窗口、按钮、鼠标来操作的界面。

### C 的调试流程和 Rust 的嵌入式调试对比

这张图分成两块，每块是一套流程，箭头表示“下一步”。方框里的英文命令原样保留，说明文字换成了中文：

```mermaid
graph LR
    subgraph "C 的流程（传统做法）"
        C1["写代码"] --> C2["make flash"]
        C2 --> C3["openocd -f board.cfg"]
        C3 --> C4["arm-none-eabi-gdb<br/>target remote :3333"]
        C4 --> C5["靠半主机用 printf 输出<br/>（每次调用约 100ms，CPU 会停下来）"]
    end
    
    subgraph "Rust 的流程（probe-rs）"
        R1["写代码"] --> R2["cargo embed"]
        R2 --> R3["烧录 + RTT 控制台<br/>一条命令搞定"]
        R3 --> R4["defmt 日志实时流出<br/>（约 1μs）"]
        R2 -.->|"或者"| R5["VS Code 里按 F5<br/>完整的图形化调试器"]
    end
    
    style C5 fill:#ffa07a,color:#000
    style R3 fill:#91e5a3,color:#000
    style R4 fill:#91e5a3,color:#000
    style R5 fill:#91e5a3,color:#000
```

把图翻译成大白话：

- **C 的流程（传统做法）**，一共五步：写代码；运行 `make flash` 烧录；运行 `openocd -f board.cfg` 启动 OpenOCD（`-f` 指定板子的配置文件）；启动 `arm-none-eabi-gdb`，用 `target remote :3333` 连上调试服务；最后靠半主机用 `printf` 输出日志，每次调用约 100ms，而且 CPU 会停下来。
- **Rust 的流程（probe-rs）**：写代码；运行 `cargo embed`，一条命令就完成烧录并打开 RTT 控制台；`defmt` 的日志实时流出来，大约 1μs 一次。图中还有一条虚线，标着“或者”：不走这条路，也可以在 VS Code 里按 F5，用完整的图形化调试器来调试。

| C 里的调试动作 | Rust 里的对应做法 |
|---------------|-----------------|
| `openocd -f board/st_nucleo_f4.cfg` | `probe-rs info`（自动识别探针和芯片） |
| `arm-none-eabi-gdb -x .gdbinit`（启动 GDB） | `probe-rs gdb --chip STM32F401RE`（启动 probe-rs 的 GDB 适配器） |
| `target remote :3333` | GDB 连接到 `localhost:1337` |
| `monitor reset halt` | `probe-rs reset --chip ...` |
| `load firmware.elf` | `cargo flash --chip ...` |
| `printf("debug: %d\n", val)`（半主机） | `defmt::info!("debug: {}", val)`（RTT） |
| Keil/IAR 的图形化调试器 | VS Code 加 `probe-rs-debugger` 扩展 |
| Segger SystemView | `defmt` 加 `probe-rs` 的 RTT 查看器 |

> **📖 名词解释**
> - **`probe-rs info`**：`probe-rs` 的一条子命令，列出它找到了哪个调试探针、连的是什么芯片。
> - **`-x .gdbinit`**：让 GDB 启动时先执行 `.gdbinit` 文件里的命令。
> - **`target remote :3333`**：GDB 的命令，意思是“连接到本机 3333 端口上的调试服务”。OpenOCD 默认就在这个端口等 GDB 来连。
> - **`monitor reset halt`**：GDB 的命令，让 OpenOCD 把芯片复位，并让芯片停下来。
> - **`load firmware.elf`**：GDB 的命令，把 `firmware.elf` 这个程序文件烧进芯片。
> - **Segger SystemView**：Segger 公司出的一款工具，用来实时查看芯片里正在发生什么。表里拿它和“`defmt` 加 `probe-rs` 的 RTT 查看器”对照。
> - **RTT 查看器（viewer）**：电脑上打开 RTT 通道、把芯片发来的文字显示出来的程序。

> **另请参阅：** 嵌入式驱动里会用到的进阶 `unsafe` 写法，比如 Pin 投影（pin projection）和自定义的 arena / slab 分配器（allocator），请看配套的 *Rust Patterns* 指南里的 "Pin Projections — Structural Pinning"（Pin 投影——结构性固定）和 "Custom Allocators — Arena and Slab Patterns."（自定义分配器——Arena 和 Slab 模式）两节。

> **📖 名词解释**
> - **`unsafe`**：拆掉安全护栏的一小块地方：编译器不再替你把关，出了问题你自己负责。
> - **Pin 投影（pin projection）**：`Pin` 把东西钉在原地，不许它搬家。一个结构体被钉住以后，要想把它里面的某个字段也“钉着”借出去，必须用特定的写法，这类写法叫 Pin 投影。
> - **分配器（allocator）**：管理堆内存的“仓库管理员”：你说要多大的一块地方，它划给你；你说不要了，它收回。
> - **arena 和 slab**：两种分配器的做法。arena 是先划出一大块内存，里面的东西最后一起收回；slab 是把一大块内存切成同样大小的格子，专门放同样大小的东西。

---
