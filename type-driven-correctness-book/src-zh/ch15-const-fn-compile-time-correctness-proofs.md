# 常量函数（`const fn`）——编译期的正确性证明 🟠

> **你将学到什么：** `const fn` 和 `assert!` 怎样把编译器变成一台“证明机器”——在编译期就验证 SRAM 内存映射、寄存器布局、协议帧、位域掩码、时钟树和查找表，而且运行时零开销。
>
> **另请参阅：** [第 4 章](ch04-capability-tokens-zero-cost-proof-of-aut.md)（能力令牌）、[第 6 章](ch06-dimensional-analysis-making-the-compiler.md)（量纲分析）、[第 9 章](ch09-phantom-types-for-resource-tracking.md)（幻影类型）

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **常量函数（`const fn`）**：函数名前面多写一个 `const` 的函数。编译器可以在**编译期**就把它算出来，不用等程序运行。本章的主角。
> - **证明机器（proof engine）**：作者的叫法，不是一个专门的工具名。意思是：让编译器替你**证明**“某件事一定成立”。这一章里，这个活儿由编译器来干。
> - **断言（`assert!`）**：一句“这件事必须成立”的声明。成立就没事；不成立就报错。
> - **编译期 / 运行时**：编译期是“做饭前看菜谱”——程序还没跑，编译器在检查。运行时是“真正开火炒菜”——程序正在跑。
> - **SRAM**：芯片内部自带的一种内存，程序运行时把变量和数据放在这里。**内存映射（memory map）**：一张“门牌表”，写着哪个地址上放着什么。本章说的内存映射，是 SRAM 这块地盘怎么分区，哪一段归谁用。
> - **寄存器布局、协议帧、位域掩码、时钟树、查找表**：这一章后面要讲到的东西，现在不用弄懂。它们和内存映射一样，都适合用 `const fn` 在编译期检查。

## 问题：会撒谎的内存映射

先打个比方。

> **💡 生活比喻**
> 把 SRAM 想成一条有 256 个格子的长走廊，一格算 1 KB。你要用胶带在地上贴出几个区间：最前面一段给引导程序用，接着一段给固件用，再一段放数据，最后一段给栈用。贴胶带之前，得先算好每一段从第几格开始、占多少格。
>
> 在 C 语言里，这张“贴胶带方案”只是写在纸上的几个数字，没有人拿着卷尺去走廊里对照一遍。要是各段的长度加起来比走廊还长，最后一段的胶带就贴到了走廊外面的墙上。东西照样往上堆，出了事也没人提醒。
>
> 对应到程序里：走廊是 SRAM；胶带区间是下面用 `#define` 写出来的几段“起点”和“长度”；本章后面要讲的 `const fn` 加 `assert!`，就是在动工之前请一位验收员（编译器）拿着卷尺，把方案量一遍。

在嵌入式编程和系统编程里，内存映射是一切的地基：它规定引导程序、固件、数据段和栈各住在内存的哪一块。只要有一条边界写错，两个子系统就会在不知不觉中互相破坏。在 C 语言里，这些映射通常只是一堆 `#define` 常量，彼此之间没有任何结构上的联系：

```c
/* STM32F4 的 SRAM 布局 —— 256 KB，起点在 0x20000000 */
#define SRAM_BASE       0x20000000
#define SRAM_SIZE       (256 * 1024)

#define BOOT_BASE       0x20000000
#define BOOT_SIZE       (16 * 1024)

#define FW_BASE         0x20004000
#define FW_SIZE         (128 * 1024)

#define DATA_BASE       0x20024000
#define DATA_SIZE       (80 * 1024)     /* 有人把它从 64K 改成了 80K */

#define STACK_BASE      0x20038000
#define STACK_SIZE      (48 * 1024)     /* 0x20038000 + 48K = 0x20044000 —— 已经越过 SRAM 的末尾！ */
```

毛病在这儿：`16 + 128 + 80 + 48 = 272 KB`，可 SRAM 一共才 256 KB。栈伸出了物理内存的末尾 16 KB。编译器不警告，链接器不报错，运行时也没有检查——只有等到栈长进那块“地图上根本没有”的地方，数据才被悄悄弄坏。

> **📖 名词解释**
> - **上面这段 C 代码**：每一行 `#define` 都是在“给一个数起名字”。名字里带 `BASE` 的是起点地址，带 `SIZE` 的是长度。`BOOT` 指引导程序，`FW` 指固件（firmware），`DATA` 指数据段，`STACK` 指栈。括号里的 `256 * 1024` 就是 256 KB。
> - **嵌入式编程（embedded programming）**：给藏在设备里的小芯片写程序，比如洗衣机、无人机、路由器里的那块芯片，而不是给台式电脑写软件。**系统编程（systems programming）**：写离硬件很近的底层软件，比如操作系统、驱动程序。
> - **STM32F4**：一系列 32 位微控制器（microcontroller）的名字。微控制器可以想成“一块芯片上的小电脑”：CPU 和内存都在同一块芯片上，嵌入式程序直接跑在它上面。
> - **引导程序（bootloader）**：芯片一上电最先运行的一小段程序。它的任务是把主程序（固件）启动起来。
> - **固件（firmware）**：藏在硬件设备里的软件，设备一通电它就开始干活。
> - **数据段（data section）**：内存里专门放程序的数据（变量）的那一块。
> - **栈（stack）**：程序运行时的“手边文具盒”，拿取快、用完即收。函数一层层调用时，临时要用的值都往栈里放，所以栈会越用越多。
> - **`#define`**：C 语言里“给一个数起名字”的写法。编译之前，名字会被原样替换成那个数。编译器只管替换，不会去比较这些数之间合不合理。
> - **KB**：内存容量的单位，1 KB 是 1024 个字节。
> - **链接器（linker）**：编译之后出场的一个工具，负责把编译好的各个部件拼成一个完整的程序。
> - **物理内存（physical memory）**：芯片上真实存在的内存。“超出物理内存的末尾”，意思是这个地址比芯片上最后一个能用的位置还靠后，那里根本没有内存。

**每一种出问题的方式，都要等到部署以后才会被发现**——可能是一次莫名其妙的崩溃：只在栈用得很满的时候才出现，而且是在数据段改了大小的好几个星期之后。

> **📖 名词解释**
> - **部署（deployment）**：把程序装到真正干活的机器上，交给用户用。
> - **崩溃（crash）**：程序突然出错，直接停了下来。

## 常量函数：把编译器变成一台“证明机器”

先打个比方。

> **💡 生活比喻**
> 平时老师收作业，只看格式对不对；算得对不对，要等你自己动手的时候才发现。常量函数不一样：你交上去一道算式，老师（编译器）当场就拿计算器算一遍。算出一个不合规矩的结果，这份作业直接退回重写——也就是**编译不通过**。
>
> 对应到程序里：“老师当场算一遍”是编译期求值；“不合规矩的结果”是 `const fn` 里 panic 了；“退回重写”是编译错误。

Rust 的 `const fn` 函数可以在编译期运行。如果一个 `const fn` 在编译期求值的过程中 panic 了，这次 panic 就变成一个**编译错误**。再配合 `assert!`，编译器就成了一台替你检验不变量的“定理证明器”：

```rust
pub const fn checked_add(a: u32, b: u32) -> u32 {
    let sum = a as u64 + b as u64;
    assert!(sum <= u32::MAX as u64, "overflow");
    sum as u32
}

// ✅ 能编译通过 —— 100 + 200 装得进 u32
const X: u32 = checked_add(100, 200);

// ❌ 编译错误：“overflow”（溢出）
// const Y: u32 = checked_add(u32::MAX, 1);

fn main() {
    println!("{X}");
}
```

> **📖 名词解释**
> - **编译期求值（compile-time evaluation）**：编译器在编译的时候，自己把一个函数真的算一遍，得到结果。普通函数要等程序跑起来才算，`const fn` 在编译期就能算。
> - **`const` 上下文（const context）**：编译器必须在编译期就知道确切值的地方。比如 `const X: u32 = ...` 的等号右边：编译器要立刻知道 `X` 是多少，所以会在这里把 `checked_add` 算出来。上面的 `const X` 和被注释掉的 `const Y` 都是 `const` 上下文。
> - **`const` 声明**：像 `const X: u32 = ...;` 这样，给一个固定的值起名字。它的等号右边就是一个 `const` 上下文。
> - **panic**：程序发现事情不对劲，直接报错停下。平时它发生在程序运行的时候。可在 `const` 上下文里，“运行”这个函数的是编译器自己，所以它就变成了编译错误。这就是 `assert!` 在常量里的用法：断言一失败，编译就过不了。
> - **溢出（overflow）**：算出来的数太大，超出了这种类型能装下的范围。`u32` 最大能装到 `u32::MAX`（4294967295）。`checked_add` 先用范围更大的 `u64` 来加，再看结果装不装得进 `u32`。
> - **定理证明器（theorem prover）**：数学里，“定理”是一句“可以证明它一定成立”的话。这里是说：你写下的每一条 `assert!` 都是一句“必须成立”的话，要交给编译器去证明。
> - **不变量（invariant）**：一条“任何时候都必须成立”的规矩。

> **关键洞察：** `const fn` + `assert!` = 一条证明义务。每一条断言都是一个定理，必须由编译器来验证。证明失败，程序就编译不过。不需要测试套件，也不靠代码审查时被人发现——编译器本身就是审计员。

> **📖 名词解释**
> - **证明义务（proof obligation）**：一件你必须证明、证明不了就不许通过的事。
> - **测试套件（test suite）**：一整套用来检查程序对不对的测试。
> - **代码审查（code review）**：让别人读你的代码，帮你找毛病。
> - **审计员（auditor）**：专门查账、核对数字的人。这里是说，这个活儿编译器自己就干了。

## 搭一张经过验证的 SRAM 内存映射

### 区域类型 `Region`

先打个比方。

> **💡 生活比喻**
> 还是那条走廊。这回不直接往地上贴胶带，改成先到管理处填一张《区间登记卡》。卡上只有两栏：从第几格开始，占多少格。管理处收卡时有两条规矩：长度写成 0 的卡不收；卡上的编号只能是 32 位的数，一张卡要是大到连终点编号都写不下，也不收。不合规的卡，当场退回。
>
> 有了卡，就能查两件事：一张卡登记的区间，是不是整个落在另一张卡的区间里面；两张卡的区间，有没有共用同一格地面。
>
> 对应到程序里：登记卡是 `Region`，两栏就是 `base` 和 `size`；收卡时的两条规矩，是 `new` 里的两条 `assert!`；“整个落在里面”是 `contains`，“共用地面”是 `overlaps`。管理处是在编译期办卡的：卡不合规，就直接报编译错误。

一个 `Region` 代表一块连续的内存。它的构造函数是一个 `const fn`，会强制检查几条最基本的合法性：

```rust
#[derive(Debug, Clone, Copy)]
pub struct Region {
    pub base: u32,
    pub size: u32,
}

impl Region {
    /// 造一个区域。要是不变量不成立，就在编译期 panic。
    pub const fn new(base: u32, size: u32) -> Self {
        assert!(size > 0, "region size must be non-zero");
        assert!(
            base as u64 + size as u64 <= u32::MAX as u64,
            "region overflows 32-bit address space"
        );
        Self { base, size }
    }

    pub const fn end(&self) -> u32 {
        self.base + self.size
    }

    /// 如果 `inner` 整个落在 `self` 里面，就是 true。
    pub const fn contains(&self, inner: &Region) -> bool {
        inner.base >= self.base && inner.end() <= self.end()
    }

    /// 如果两个区域有共用的地址（也就是有重叠），就是 true。
    pub const fn overlaps(&self, other: &Region) -> bool {
        self.base < other.end() && other.base < self.end()
    }

    /// 如果 `addr` 落在这个区域里面，就是 true。
    pub const fn contains_addr(&self, addr: u32) -> bool {
        addr >= self.base && addr < self.end()
    }
}

// 每一个 Region 一造出来就是合法的 —— 你根本造不出一个不合法的
const R: Region = Region::new(0x2000_0000, 1024);

fn main() {
    println!("Region: {:#010X}..{:#010X}", R.base, R.end());
}
```

> **📖 名词解释**
> - **连续（contiguous）**：首尾相接、中间没有空隙的一整块。
> - **构造函数（constructor）**：专门用来造出一个新值的函数，这里就是 `Region::new`。
> - **`base` 和 `size`**：`base` 是这块区域的起点地址，`size` 是它有多长（按字节算）。`end()` 是终点的地址，等于 `base` 加 `size`。
> - **`&self`、`&Region` 里的 `&`**：借用。只是借来读一读，不拿走。`self` 指调用这个方法的那个区域自己。
> - **`as u64`**：先把数当成范围更大的 `u64` 来算，这样相加时不会先溢出，比较才可靠。
> - **`contains_addr`**：查一个地址是不是落在这个区域里面。

### 经过验证的内存映射

现在我们把几个区域拼成一张完整的 SRAM 映射。这个构造函数会证明六条“互不重叠”的不变量和四条“包含”不变量——全都在编译期完成：

```rust
# #[derive(Debug, Clone, Copy)]
# pub struct Region { pub base: u32, pub size: u32 }
# impl Region {
#     pub const fn new(base: u32, size: u32) -> Self {
#         assert!(size > 0, "region size must be non-zero");
#         assert!(base as u64 + size as u64 <= u32::MAX as u64, "overflow");
#         Self { base, size }
#     }
#     pub const fn end(&self) -> u32 { self.base + self.size }
#     pub const fn contains(&self, inner: &Region) -> bool {
#         inner.base >= self.base && inner.end() <= self.end()
#     }
#     pub const fn overlaps(&self, other: &Region) -> bool {
#         self.base < other.end() && other.base < self.end()
#     }
# }
pub struct SramMap {
    pub total:      Region,
    pub bootloader: Region,
    pub firmware:   Region,
    pub data:       Region,
    pub stack:      Region,
}

impl SramMap {
    pub const fn verified(
        total: Region,
        bootloader: Region,
        firmware: Region,
        data: Region,
        stack: Region,
    ) -> Self {
        // ── 包含关系：每一小块区域都要落在整个 SRAM 的范围之内 ──
        assert!(total.contains(&bootloader), "bootloader exceeds SRAM");
        assert!(total.contains(&firmware),   "firmware exceeds SRAM");
        assert!(total.contains(&data),       "data section exceeds SRAM");
        assert!(total.contains(&stack),      "stack exceeds SRAM");

        // ── 互不重叠：任何两个小块区域都不共用同一个地址 ──
        assert!(!bootloader.overlaps(&firmware), "bootloader/firmware overlap");
        assert!(!bootloader.overlaps(&data),     "bootloader/data overlap");
        assert!(!bootloader.overlaps(&stack),    "bootloader/stack overlap");
        assert!(!firmware.overlaps(&data),       "firmware/data overlap");
        assert!(!firmware.overlaps(&stack),      "firmware/stack overlap");
        assert!(!data.overlaps(&stack),          "data/stack overlap");

        Self { total, bootloader, firmware, data, stack }
    }
}

// ✅ 全部 10 条不变量都在编译期验证过 —— 运行时零开销
const SRAM: SramMap = SramMap::verified(
    Region::new(0x2000_0000, 256 * 1024),   // 整个 SRAM：256 KB
    Region::new(0x2000_0000,  16 * 1024),   // 引导程序：16 KB
    Region::new(0x2000_4000, 128 * 1024),   // 固件：128 KB
    Region::new(0x2002_4000,  64 * 1024),   // 数据：64 KB
    Region::new(0x2003_4000,  48 * 1024),   // 栈：48 KB
);

fn main() {
    println!("SRAM:  {:#010X} — {} KB", SRAM.total.base, SRAM.total.size / 1024);
    println!("Boot:  {:#010X} — {} KB", SRAM.bootloader.base, SRAM.bootloader.size / 1024);
    println!("FW:    {:#010X} — {} KB", SRAM.firmware.base, SRAM.firmware.size / 1024);
    println!("Data:  {:#010X} — {} KB", SRAM.data.base, SRAM.data.size / 1024);
    println!("Stack: {:#010X} — {} KB", SRAM.stack.base, SRAM.stack.size / 1024);
}
```

十项编译期检查，运行时零条指令。编出来的二进制程序里，只放着那些验证过的常量。

> **📖 名词解释**
> - **以 `#` 开头的那几行**：书里为了省地方而“藏起来”的代码。页面上不显示它们，但例子编译时会带上。它们就是前面 `Region` 定义的缩小版，这样这一段代码才能单独看懂。
> - **`#[derive(Debug, Clone, Copy)]`**：让编译器自动给这个类型配上三样现成的功能：能打印出来看（`Debug`），能复制一份（`Clone`），而且复制起来就像抄一个数那么轻巧（`Copy`）。
> - **二进制程序（binary）**：编译出来的、CPU 能直接执行的程序文件。
> - **指令（instruction）**：CPU 能执行的最基本的一步操作。

### 把映射弄坏会怎样

假设有人把数据段从 64 KB 加大到 80 KB，别的什么都没调整：

```rust,ignore
// ❌ 编译不通过
const BAD_SRAM: SramMap = SramMap::verified(
    Region::new(0x2000_0000, 256 * 1024),
    Region::new(0x2000_0000,  16 * 1024),
    Region::new(0x2000_4000, 128 * 1024),
    Region::new(0x2002_4000,  80 * 1024),   // 80 KB —— 多出了 16 KB
    Region::new(0x2003_8000,  48 * 1024),   // 栈被挤到了 SRAM 末尾之外
);
```

编译器会这样报告：

```text
error[E0080]: evaluation of constant value failed
  --> src/main.rs:38:9
   |
38 |         assert!(total.contains(&stack), "stack exceeds SRAM");
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |         the evaluated program panicked at 'stack exceeds SRAM'
```

> **这个原本会变成一次莫名其妙“现场故障”的 bug，现在成了一个编译错误。** 不需要单元测试，也不靠代码审查时被人发现——编译器证明了它不可能发生。对比一下 C 语言：同样的 bug 会悄无声息地跟着程序发出去，几个月以后才在现场暴露成一次栈数据损坏。

> **📖 名词解释**
> - **上面那段报告**：它保持英文原样，意思如下。`error[E0080]: evaluation of constant value failed`：`E0080` 是错误编号，这句话是说“常量值的求值失败了”。
> - **`src/main.rs:38:9`**：出错的位置，`main.rs` 文件的第 38 行、第 9 列。下面那一排 `^` 指着出事的那行代码。
> - **`the evaluated program panicked at 'stack exceeds SRAM'`**：被求值的那段程序，在“栈超出 SRAM”这里 panic 了。数据段加大了 16 KB，栈的起点跟着往后挪了 16 KB，终点就比 SRAM 的末尾多出 16 KB，所以没通过“栈得落在 SRAM 里面”这条断言。
> - **现场故障（field failure）**：程序已经装到用户的设备上以后才出的故障。“现场”指用户真正使用它的地方。
> - **单元测试（unit test）**：针对程序里一小块功能写的测试。
> - **栈数据损坏（stack corruption）**：栈里的数据被弄乱了，程序会因此变得莫名其妙。

## 用幻影类型再叠一层访问控制

先打个比方。

> **💡 生活比喻**
> 博物馆的展厅和库房用的是同一种房间、同一种门，从“硬件”上说，两边的展品都能搬动。可是发给参观者的证件只有“只读”一种：能看，不能动。只有拿着“可读可写”证件的工作人员，才被允许进库房挪动展品。
>
> 对应到程序里：房间都是 SRAM，物理上都能写，这叫**硬件能力**；证件上写的是“只读”还是“可读可写”，是写在类型上的**软件许可**。`write_word` 只认“可读可写”的证件，也就是只接受 `TypedRegion<ReadWrite>`。

把 `const fn` 验证和带幻影类型的访问权限（[第 9 章](ch09-phantom-types-for-resource-tracking.md)）结合起来，就能在类型层面强制执行读/写的限制：

```rust
use std::marker::PhantomData;

pub struct ReadOnly;
pub struct ReadWrite;

pub struct TypedRegion<Access> {
    base: u32,
    size: u32,
    _access: PhantomData<Access>,
}

impl<A> TypedRegion<A> {
    pub const fn new(base: u32, size: u32) -> Self {
        assert!(size > 0, "region size must be non-zero");
        Self { base, size, _access: PhantomData }
    }
}

// 读：任何访问级别都可以读
fn read_word<A>(region: &TypedRegion<A>, offset: u32) -> u32 {
    assert!(offset + 4 <= region.size, "read out of bounds");
    // 在真正的固件里，这里会是：unsafe { core::ptr::read_volatile((region.base + offset) as *const u32) }
    0 // 桩：先占个位的假实现
}

// 写：必须要有 ReadWrite —— 这是由函数签名强制保证的
fn write_word(region: &TypedRegion<ReadWrite>, offset: u32, value: u32) {
    assert!(offset + 4 <= region.size, "write out of bounds");
    // 在真正的固件里，这里会是：unsafe { core::ptr::write_volatile(...) }
    let _ = value; // 桩：先占个位的假实现
}

const BOOTLOADER: TypedRegion<ReadOnly>  = TypedRegion::new(0x2000_0000, 16 * 1024);
const DATA:       TypedRegion<ReadWrite> = TypedRegion::new(0x2002_4000, 64 * 1024);

fn main() {
    read_word(&BOOTLOADER, 0);      // ✅ 从只读区域读
    read_word(&DATA, 0);            // ✅ 从可读可写区域读
    write_word(&DATA, 0, 42);       // ✅ 往可读可写区域写
    // write_word(&BOOTLOADER, 0, 42); // ❌ 编译错误：要的是 ReadWrite，给的是 ReadOnly
}
```

引导程序所在的区域在物理上是可写的（它就是 SRAM），可是类型系统挡住了不小心的写入。**硬件能力**和**软件许可**之间的这个区别，正是“构造即正确”的含义。

> **📖 名词解释**
> - **幻影类型（phantom type）**：第 9 章讲过的技巧——类型名字上带着一个标记，标记本身一个字节都不占，只给编译器看。这里的标记是 `ReadOnly`（只读）和 `ReadWrite`（可读可写）。
> - **`TypedRegion<Access>`**：带访问标记的区域。把 `Access` 换成 `ReadOnly`，就是只读区域；换成 `ReadWrite`，就是可读可写区域。`_access: PhantomData<Access>` 这个字段就是用来放标记的。
> - **字（word）**：这里指一个 32 位的数，也就是 4 个字节。`read_word` 是读一个字，`write_word` 是写一个字。
> - **越界（out of bounds）**：要读或要写的位置超出了区域的范围。`offset + 4 <= region.size` 是在说：从 `offset` 开始的 4 个字节，都得落在区域里面。
> - **`unsafe`**：拆掉安全护栏的一小块地方——编译器不再替你把关，出了问题你自己负责。注释里提到的 `read_volatile`、`write_volatile` 是真正去读写硬件内存的写法，所以要用 `unsafe`。带 `volatile` 的读写，是在叮嘱编译器“每次都要老老实实重新读、老老实实写进去，不许拿上次的结果凑数”。
> - **桩（stub）**：先占个位的假实现。它不真的干活，只让代码能编译、能演示。所以 `read_word` 只是返回 `0`；`write_word` 只是写下 `let _ = value;` 这一句，意思是“收到了，但先不用”。
> - **函数签名（function signature）**：函数开头那一行，写着函数叫什么、收什么类型的参数、返回什么。编译器就是靠它来检查“传进来的是不是 `TypedRegion<ReadWrite>`”的。

## 指针的出处：证明地址属于某个区域

先打个比方。

> **💡 生活比喻**
> 电影院对号入座。你想知道“7 排 12 座”是不是真在 3 号厅里，办法只有一个：去 3 号厅的检票机刷一下。检票机查过座位表，确认这个座位在 3 号厅的范围之内，才打出这张票。以后检票员看到这张票，就不用再去翻座位表了——出票的时候已经查过。
>
> 对应到程序里：3 号厅是一个 `Region`；座位号是地址 `addr`；检票机是 `VerifiedAddr::new`，它里面那条 `assert!` 就是查座位表；打出来的票是 `VerifiedAddr`。“检票员不用再翻座位表”，就是访问这些地址时不需要运行时的边界检查。

再进一步，我们可以造出“经过验证的地址”——也就是一些值，它们被静态地证明落在一个特定的区域里：

```rust
# #[derive(Debug, Clone, Copy)]
# pub struct Region { pub base: u32, pub size: u32 }
# impl Region {
#     pub const fn new(base: u32, size: u32) -> Self {
#         assert!(size > 0);
#         assert!(base as u64 + size as u64 <= u32::MAX as u64);
#         Self { base, size }
#     }
#     pub const fn end(&self) -> u32 { self.base + self.size }
#     pub const fn contains_addr(&self, addr: u32) -> bool {
#         addr >= self.base && addr < self.end()
#     }
# }
/// 一个在编译期就被证明落在某个 Region 里的地址。
pub struct VerifiedAddr {
    addr: u32, // 私有的 —— 只能通过那个带检查的构造函数造出来
}

impl VerifiedAddr {
    /// 如果 `addr` 落在 `region` 外面，就在编译期 panic。
    pub const fn new(region: &Region, addr: u32) -> Self {
        assert!(region.contains_addr(addr), "address outside region");
        Self { addr }
    }

    pub const fn raw(&self) -> u32 {
        self.addr
    }
}

const DATA: Region = Region::new(0x2002_4000, 64 * 1024);

// ✅ 编译期就已经证明：这些地址在数据区域里面
const STATUS_WORD: VerifiedAddr = VerifiedAddr::new(&DATA, 0x2002_4000);
const CONFIG_WORD: VerifiedAddr = VerifiedAddr::new(&DATA, 0x2002_5000);

// ❌ 编译不通过：这个地址在引导程序区域里，不在数据区域里
// const BAD_ADDR: VerifiedAddr = VerifiedAddr::new(&DATA, 0x2000_0000);

fn main() {
    println!("Status register at {:#010X}", STATUS_WORD.raw());
    println!("Config register at {:#010X}", CONFIG_WORD.raw());
}
```

**出处是在编译期确立的**——访问这些地址时，不需要运行时的边界检查。构造函数是私有的，所以一个 `VerifiedAddr` 只有在编译器证明过它合法之后才可能存在。

> **📖 名词解释**
> - **出处（provenance）**：一个地址“是从哪儿来的、凭什么说它合法”。这里的“凭什么”，就是 `new` 里那条 `assert!` 检查过：它落在 `region` 里面。
> - **静态（static）**：不运行程序、只在编译期靠读代码就能确定的事情，叫静态的。“静态地证明”就是“在编译期证明”。
> - **`raw()`**：把里面存的地址原样交出来，给真正读写硬件的代码用。
> - **关于“构造函数是私有的”**：对照上面的代码，标成私有的是 `addr` 字段，构造函数 `new` 是公开的。字段私有，模块外面的代码就没法自己动手拼一个 `VerifiedAddr`，只能走带检查的 `new`。

## 不只是内存映射

`const fn` 证明这个套路，只要你有**编译期就已知道的值，而且这些值带有结构性不变量**，就都用得上。上面那张 SRAM 映射证明的是*区域之间*的性质（包含、不重叠）。同一套技巧还能推广到越来越细的领域：

```mermaid
flowchart TD
    subgraph coarse["粗粒度"]
        MEM["内存映射<br/>各个区域互不重叠"]
        REG["寄存器映射<br/>各个偏移量对齐，而且互不重叠"]
    end

    subgraph fine["细粒度"]
        BIT["位域布局<br/>同一个寄存器里的各个掩码互不重叠"]
        FRAME["协议帧<br/>各个字段首尾相接，总长 ≤ 上限"]
    end

    subgraph derived["推导值的链条"]
        PLL["时钟树 / PLL<br/>每一级的中间频率都在范围之内"]
        LUT["查找表<br/>在编译期算出来，并在编译期验证"]
    end

    MEM --> REG --> BIT
    MEM --> FRAME
    REG --> PLL
    PLL --> LUT

    style MEM fill:#c8e6c9,color:#000
    style REG fill:#c8e6c9,color:#000
    style BIT fill:#e1f5fe,color:#000
    style FRAME fill:#e1f5fe,color:#000
    style PLL fill:#fff3e0,color:#000
    style LUT fill:#fff3e0,color:#000
```

> **📖 名词解释**
> - **粒度（granularity）**：“粗粒度”是大块大块地看，“细粒度”是看得更细。图里分三组，从上往下是：粗粒度、细粒度、推导出来的值。箭头把它们连起来，表示同一套办法一路推广下去。
> - **寄存器映射（register map）**：硬件里一组寄存器的“门牌表”，写着每个寄存器（硬件上存数的小格子）在哪个位置、有多宽。**对齐（aligned）**：位置刚好落在某个数的整数倍上。**互不相交（disjoint）**：没有任何重叠。
> - **位域布局（bitfield layout）**：一个寄存器里的各个位域是怎么划分的。位域是把一个数里的某几个二进制位圈出来、合起来当一个小字段用。**掩码（mask）**：用来圈出这些位的一个数。
> - **协议帧（protocol frame）**：设备之间通信时，一次发出的一整包数据，包里分成一个个字段。图里说：字段要首尾相接，总长不能超过上限（`max`）。
> - **时钟树 / PLL**：芯片里的时钟信号像树杈一样，一级一级分出去，给各个部件打拍子。PLL（锁相环）是其中一个部件，负责产生新的频率（通常是把它收到的频率乘上某个倍数）。图里说：每一级算出来的中间频率都要落在允许的范围之内。
> - **查找表（lookup table，LUT）**：事先把答案算好、列成的表。用的时候直接查，不用现算。图里说：它在编译期算出来，也在编译期验证。
> - **推导出来的值（derived value）**：由别的值算出来的值。时钟的频率、查找表里的数都是这一类。

下面每一小节都沿用同一个套路：先定义一个类型，用它的 `const fn` 构造函数把不变量写进去；然后用 `const _: () = { ... }` 或者一个 `const` 绑定来触发验证。

> **📖 名词解释**
> - **`const` 绑定（const binding）**：像 `const X: u32 = ...;` 这样，给一个固定的值起名字的写法。写在等号右边的值，编译器必须在编译期算出来，所以会顺便触发里面的检查。前面的 `const SRAM: SramMap = ...` 就是一个 `const` 绑定。
> - **`const _: () = { ... }`**：一个“不起名字的常量”。名字是 `_`（表示“这个名字我用不着”），类型是 `()`（什么都不装）。它存在的意义只有一个：逼编译器把花括号里的东西算一遍，从而触发里面的验证。

### 寄存器映射：每个寄存器都对齐、互不重叠

先打个比方。

> **💡 生活比喻**
> 墙边有一排一样大的储物格。几个寄存器各自占用其中连续的几格，而且“从第几格开始、占几格”都是硬件定死的，不能改。你要做的，只是把这张分配表抄下来，给每个寄存器记两项。抄的时候有两种错：一是抄偏了，明明该从 4 的倍数那一格开始，却写成了别的格子（没对齐）；二是两个寄存器抄到了同一批格子（重叠），放进去的东西会互相盖掉。为了不让错表流出去，门口再挂一张核对单，把每一对寄存器都点一遍名：“这两个不占同一格。”核对单本身不装任何东西，它的用处只有一个：只要有一对核对不过，整张表就不许通过。
>
> 对应到程序里：储物格是字节；“从第几格开始”是偏移（offset），“占几格”是宽度（width）；分配表就是寄存器映射（register map）；门口的核对单就是 `const _: () = { ... };`，核对单上的每一条点名就是一条 `assert!`；负责核对的是编译器。

硬件寄存器块里，每个寄存器的偏移和宽度都是固定的。一个寄存器定义要是没对齐，或者和别的寄存器重叠，那它肯定是个 bug：

```rust
#[derive(Debug, Clone, Copy)]
pub struct Register {
    pub offset: u32,
    pub width: u32,
}

impl Register {
    pub const fn new(offset: u32, width: u32) -> Self {
        assert!(
            width == 1 || width == 2 || width == 4,
            "register width must be 1, 2, or 4 bytes"
        );
        assert!(offset % width == 0, "register must be naturally aligned");
        Self { offset, width }
    }

    pub const fn end(&self) -> u32 {
        self.offset + self.width
    }
}

const fn disjoint(a: &Register, b: &Register) -> bool {
    a.end() <= b.offset || b.end() <= a.offset
}

// UART 外设的几个寄存器
const DATA:   Register = Register::new(0x00, 4);
const STATUS: Register = Register::new(0x04, 4);
const CTRL:   Register = Register::new(0x08, 4);
const BAUD:   Register = Register::new(0x0C, 4);

// 编译期证明：任何两个寄存器都不重叠
const _: () = {
    assert!(disjoint(&DATA,   &STATUS));
    assert!(disjoint(&DATA,   &CTRL));
    assert!(disjoint(&DATA,   &BAUD));
    assert!(disjoint(&STATUS, &CTRL));
    assert!(disjoint(&STATUS, &BAUD));
    assert!(disjoint(&CTRL,   &BAUD));
};

fn main() {
    println!("UART DATA:   offset={:#04X}, width={}", DATA.offset, DATA.width);
    println!("UART STATUS: offset={:#04X}, width={}", STATUS.offset, STATUS.width);
}
```

代码里的 `disjoint`（意思是“不相交”）用来检查两个寄存器有没有重叠：a 的终点不晚于 b 的起点，或者 b 的终点不晚于 a 的起点，就说明一个整个在另一个前面，两个不相交。四个寄存器两两配对，一共 6 对，所以 `const _: () = { ... };` 里一共有 6 条断言。`Register::new` 里有两句英文报错信息，意思分别是“寄存器宽度必须是 1、2 或 4 个字节”和“寄存器必须自然对齐”。

注意 `const _: () = { ... };` 这种写法（原文叫 idiom，意思是“惯用法”，也就是大家约定俗成的固定写法）：它是一个没有名字的常量，存在的唯一目的就是让那几条编译期断言跑一遍。只要有任何一条断言不成立，这个常量就算不出来，编译就此停下。

> **📖 名词解释**
> - **寄存器（register）**：硬件设备里一小块存数的格子，程序靠读写它来查看设备、指挥设备。
> - **寄存器块（register block）**：一个硬件外设的各个寄存器，在内存里排成一排，各有各的固定位置，这一排叫寄存器块。**寄存器映射**（register map）就是把这块里每个寄存器的位置和大小记下来的一张表。
> - **外设（peripheral）**：芯片里专门负责某一样功能的硬件部件，比如负责串口通信的 UART。
> - **偏移（offset）**：一个寄存器从寄存器块的开头数起，隔了多少个字节。**宽度（width）**：这个寄存器占多少个字节。
> - **字节（byte）**：内存的一小格，能装一个 0 到 255 的数。1 个字节等于 8 个二进制位（bit）。
> - **对齐 / 自然对齐（naturally aligned）**：一个寄存器的偏移正好是它宽度的整数倍。比如宽 4 个字节的寄存器，偏移就得是 4 的倍数（0、4、8……）。
> - **`%`（取余）**：`a % b` 算的是 a 除以 b 剩下的余数。余数是 0，就说明 a 能被 b 整除，所以 `offset % width == 0` 查的就是“对齐”。
> - **`0x00`、`0x0C`**：`0x` 开头的数是十六进制写法（逢 16 进一）。`0x0C` 就是 12。
> - **UART**：通用异步收发器（Universal Asynchronous Receiver/Transmitter），一种最常用的串口外设，一次一位地收发字节，常用来在芯片和电脑之间传文字。四个寄存器的名字分别是 DATA（数据）、STATUS（状态）、CTRL（控制）、BAUD（波特率，也就是通信的速度）。
> - **`const _`**：名字写作 `_` 的常量，等于“不起名字”。正因为没有名字，谁也没法去用它；它唯一的作用，是逼着编译器把大括号里的断言算一遍。
> - **`()`**：一种“什么结果都不带”的类型。这里用它，是为了说明这个常量什么都不存。

#### 小练习：SPI 寄存器组

**SPI**（串行外设接口，Serial Peripheral Interface）是芯片和别的芯片说话常用的一种约定，它也有自己的一块寄存器。假设有这样一组 SPI 控制器的寄存器，请加上 `const fn` 断言，证明下面三条性质（具体是哪几个寄存器，见下面的提示）：

1. 每个寄存器都是自然对齐的（`offset % width == 0`）
2. 任何两个寄存器都不重叠
3. 所有寄存器都装得进一个 64 字节的寄存器块

先自己动手写一写，再展开看提示。

<details>
<summary>提示</summary>

把上面 UART 例子里已经写好的 `Register` 和 `disjoint` 两个函数直接拿来用。定义三四个 `const Register` 类型的值（比如 `CTRL`：偏移 0x00、宽度 4；`STATUS`：偏移 0x04、宽度 4；`TX_DATA`：偏移 0x08、宽度 1；`RX_DATA`：偏移 0x0C、宽度 1），然后断言上面三条性质都成立。

</details>

### 协议帧的布局

先打个比方。

> **💡 生活比喻**
> 一列火车，车厢是一节挨着一节挂上去的：列车员说“接在这节后面”，下一节就从上一节的尾部紧接着开始。这样挂钩，车厢之间既不可能留出空档，也不可能重叠。另外还有一条规矩：整列火车的长度，不能超过站台能停下的最大长度。
>
> 对应到程序里：车厢是**字段**（field），“接在这节后面”就是 `then()` 方法；整列火车是一**帧**（frame）；站台的最大长度是 `MAX_FRAME`。字段之间“没有空档、没有重叠”，不是靠人事后检查出来的，而是写法本身就决定了，这就是原文说的“从结构上保证”（structural）。

> **📖 名词解释**
> - **协议（protocol）**：两台设备之间约定好的说话规矩：先发什么、后发什么、每一样东西放在第几个字节。
> - **帧（frame）**：按协议排好的一整包数据。
> - **字段（field）**：帧里的一栏。代码里的 HEADER（头部）、SEQ_NUM（序号）、PAYLOAD（有效载荷，也就是真正要传的数据）、CRC（校验码）就是四个字段。
> - **总线（bus）**：芯片里各部件之间、或者设备和设备之间传数据的公共通道。
> - **连续（contiguous）**：一个紧挨着一个，中间没有空档。
> - **`usize`**：一种整数类型，宽度跟电脑而定，常用来装长度和偏移。
> - **`[0..4)` 这种写法**：表示“从 0 到 4，但不含 4”的区间，也就是第 0、1、2、3 个字节。

网络或者总线上的协议帧，各个字段都放在固定的偏移上。`then()` 方法把“连续”变成了结构上的保证——空档和重叠从写法上就不可能出现：

```rust
#[derive(Debug, Clone, Copy)]
pub struct Field {
    pub offset: usize,
    pub size: usize,
}

impl Field {
    pub const fn new(offset: usize, size: usize) -> Self {
        assert!(size > 0, "field size must be non-zero");
        Self { offset, size }
    }

    pub const fn end(&self) -> usize {
        self.offset + self.size
    }

    /// 紧挨着当前这个字段，创建下一个字段。
    pub const fn then(&self, size: usize) -> Field {
        Field::new(self.end(), size)
    }
}

const MAX_FRAME: usize = 256;

const HEADER:  Field = Field::new(0, 4);
const SEQ_NUM: Field = HEADER.then(2);
const PAYLOAD: Field = SEQ_NUM.then(246);
const CRC:     Field = PAYLOAD.then(4);

// 编译期证明：整帧装得进最大长度
const _: () = assert!(CRC.end() <= MAX_FRAME, "frame exceeds maximum size");

fn main() {
    println!("Header:  [{}..{})", HEADER.offset, HEADER.end());
    println!("SeqNum:  [{}..{})", SEQ_NUM.offset, SEQ_NUM.end());
    println!("Payload: [{}..{})", PAYLOAD.offset, PAYLOAD.end());
    println!("CRC:     [{}..{})", CRC.offset, CRC.end());
    println!("Total:   {}/{} bytes", CRC.end(), MAX_FRAME);
}
```

算一下这几个数：HEADER 占第 0 到 4 个字节，SEQ_NUM 占 4 到 6，PAYLOAD 占 6 到 252，CRC 占 252 到 256。整帧一共 256 个字节，正好没有超过 `MAX_FRAME` 规定的 256。报错信息 `frame exceeds maximum size` 的意思是“整帧超过了最大长度”。

这些字段从写法上就是连着的——每一个都正好从前一个字段结束的地方开始。最后那条断言证明整帧装得进协议规定的最大长度。

### 用内联 const 块检查泛型参数

先打个比方。

> **💡 生活比喻**
> 一张印着空格的申请表，空格里要填一个数字。每交上来一份填好的表，窗口的办事员就当场核对一次：这个数能不能被 4 整除？有没有超过上限？填 1024 的那份通过，填 1023 的那份当场打回。关键在于，检查发生在“填表”的那一刻，而不是等到后面按表干活的时候才发现。
>
> 对应到程序里：带空格的表格是泛型函数 `dma_transfer`，空格是常量泛型参数 `N`；每填一份，就是拿一个具体的数去调用它；办事员当场核对，就是编译器在单态化的时候，去算 `const { ... }` 里的断言。

> **📖 名词解释**
> - **内联 const 块（inline const block）**：写在函数体里面的 `const { ... }`。大括号里的东西在编译期就要算出来，算不出来（比如断言失败）就直接报编译错误。
> - **常量泛型参数（const generic parameter）**：尖括号里的 `const N: usize`。普通泛型的空格里填的是类型，这里的空格里填的是一个常数。`buf: &[u8; N]` 就是“借来用一个数组，里面是 N 个字节”。
> - **调用点（call site）**：调用这个函数的那一行代码。
> - **单态化（monomorphization）**：编译的时候，编译器为每一种填进来的具体值各抄一份专用代码，每一份都各查各的。
> - **DMA（直接内存访问，Direct Memory Access）**：让设备不经过 CPU，直接往内存里写数据，或者直接从内存里读数据。**DMA 缓冲区（buffer）**：内存里划出来、专门留给这种传输用的一块地方。

从 Rust 1.79 起，`const { ... }` 块让你能在“用到它的地方”检查常量泛型参数——拿来检查 DMA 缓冲区大小的限制或者对齐要求，再合适不过了：

```rust,ignore
fn dma_transfer<const N: usize>(buf: &[u8; N]) {
    const { assert!(N % 4 == 0, "DMA buffer must be 4-byte aligned in size") };
    const { assert!(N <= 65536, "DMA transfer exceeds maximum size") };
    // …… 开始传输 ……
}

dma_transfer(&[0u8; 1024]);   // ✅ 1024 能被 4 整除，而且 ≤ 65536
// dma_transfer(&[0u8; 1023]); // ❌ 编译错误：没有按 4 字节对齐
```

这些断言是在函数单态化的时候算的——每一个带着不同 `N` 的调用点，都会各做一次自己的编译期检查。代码里两句英文报错信息的意思是：“DMA 缓冲区的大小必须按 4 字节对齐”“DMA 传输超过了最大长度”。

### 一个寄存器内部的位域布局

先打个比方。

> **💡 生活比喻**
> 一块面板上并排装着 32 个拨动开关，编号 0 到 31。几个设置项共用这块面板：比如“模式”占 1、2 号两个开关，“时钟分频”占 4 到 7 号四个开关。为了不拨错，给每个设置项做一块带孔的挡板：只在属于它的开关位置挖孔，别的地方全挡住。要是有两块挡板在同一个开关位置都挖了孔，拨动这一个开关，两个设置项就都被改到了，互相搅乱。所以要检查的只有一件事：任何两块挡板都没有共同的孔。
>
> 对应到程序里：32 个开关是一个 32 位寄存器里的 32 个位；每个设置项是一个**位域**；挡板就是**掩码**（mask），它是一个 32 位的数，属于这个位域的位上是 1，其余都是 0；把位域的值**左移**几位（shift），就是把它推到自己的那几个开关位置上。“两块挡板没有共同的孔”，就是两个掩码做按位与，结果是 0。

寄存器映射证明的是寄存器*相互之间*不重叠——可是**单个寄存器内部的那些位**呢？控制寄存器把好几个字段挤在一个字（word）里。要是两个字段占了同一个位的位置，读写的时候，一个字段会把另一个字段的值悄悄弄坏，没有任何提示。在 C 语言里，这种错通常是靠人工检查掩码常量来发现的——也可能根本没人发现。

一个 `const fn` 就能证明：同一个寄存器里，每个字段的“掩码 / 移位”这一对数值，和其他每一个字段都不重叠：

```rust
#[derive(Debug, Clone, Copy)]
pub struct BitField {
    pub mask: u32,
    pub shift: u8,
}

impl BitField {
    pub const fn new(shift: u8, width: u8) -> Self {
        assert!(width > 0, "bit field width must be non-zero");
        assert!(shift as u32 + width as u32 <= 32, "bit field exceeds 32-bit register");
        // 构造掩码：从第 `shift` 位开始，连续 `width` 个 1
        let mask = ((1u64 << width as u64) - 1) as u32;
        Self { mask: mask << shift as u32, shift }
    }

    pub const fn positioned_mask(&self) -> u32 {
        self.mask
    }

    pub const fn encode(&self, value: u32) -> u32 {
        assert!(value & !( self.mask >> self.shift as u32 ) == 0, "value exceeds field width");
        value << self.shift as u32
    }
}

const fn fields_disjoint(a: &BitField, b: &BitField) -> bool {
    a.positioned_mask() & b.positioned_mask() == 0
}

// SPI 控制寄存器的各个字段：enable[0]、mode[1:2]、clock_div[4:7]、irq_en[8]
const SPI_EN:     BitField = BitField::new(0, 1);   // 第 0 位
const SPI_MODE:   BitField = BitField::new(1, 2);   // 第 1–2 位
const SPI_CLKDIV: BitField = BitField::new(4, 4);   // 第 4–7 位
const SPI_IRQ:    BitField = BitField::new(8, 1);   // 第 8 位

// 编译期证明：没有两个字段占同一个位
const _: () = {
    assert!(fields_disjoint(&SPI_EN,   &SPI_MODE));
    assert!(fields_disjoint(&SPI_EN,   &SPI_CLKDIV));
    assert!(fields_disjoint(&SPI_EN,   &SPI_IRQ));
    assert!(fields_disjoint(&SPI_MODE, &SPI_CLKDIV));
    assert!(fields_disjoint(&SPI_MODE, &SPI_IRQ));
    assert!(fields_disjoint(&SPI_CLKDIV, &SPI_IRQ));
};

fn main() {
    let ctrl = SPI_EN.encode(1)
             | SPI_MODE.encode(0b10)
             | SPI_CLKDIV.encode(0b0110)
             | SPI_IRQ.encode(1);
    println!("SPI_CTRL = {:#010b} ({:#06X})", ctrl, ctrl);
}
```

代码里的 `encode`（编码）是把一个值推到这个位域该在的位置上，推之前先检查它没有超出位域的宽度；`main` 里再用 `|` 把四个字段拼成一个 32 位数。三句英文报错信息的意思是：“位域的宽度不能是 0”“位域超出了 32 位寄存器的范围”“值超出了位域的宽度”。

它和上面的寄存器映射模式正好互相补充——寄存器映射证明的是*寄存器之间*不重叠，位域布局证明的是*寄存器内部*不重叠。两者合起来，从整个寄存器块一直管到单个的位，全都检查到了。

> **📖 名词解释**
> - **位（bit）**：二进制里的一个数位，只能是 0 或 1。8 位是 1 个字节，32 位是 4 个字节。
> - **字（word）**：这里指一个 32 位寄存器里装的那整个 32 位的数。
> - **位域（bit field）**：一个寄存器里连续的几位，合起来装一个小的设置项。**控制寄存器（control register）**：用来开关、设置某个外设各种功能的寄存器。
> - **掩码（mask）**：一个 32 位的数，在“属于这个位域的那些位”上是 1，其余位都是 0。拿它和别的数做按位与，就能只留下这个位域的那几位。
> - **移位（shift）**：把一个数的所有位整体往左挪几格（`<<`）或者往右挪几格（`>>`）。在 `shift` 这个字段里，它的意思是“这个位域从第几位开始”。
> - **按位与 `&`、按位或 `|`、按位取反 `!`**：`a & b` 把两个数的每一位分别比较，两边都是 1 才得 1；`a | b` 只要有一边是 1 就得 1；`!a` 把每一位的 0 变成 1、1 变成 0。
> - **`0b10`**：`0b` 开头的数是二进制写法，`0b10` 就是十进制的 2。
> - **SPI 控制器**：芯片里负责 SPI 通信的外设。代码里的 enable、mode、clock_div、irq_en 是它控制寄存器里四个字段的名字，意思分别是“启用”“模式”“时钟分频”“中断启用”。

### 时钟树 / PLL 配置

先打个比方。

> **💡 生活比喻**
> 骑变速自行车。你蹬脚踏的快慢，要经过前面的牙盘和后面的飞轮两级齿轮，才变成车轮转的快慢，每一级不是把转速除以一个齿数比，就是乘以一个齿数比。而且每一级齿轮都有自己能承受的转速范围：转得太慢带不动，转得太快会磨坏。所以光看最后车轮转多快还不够，中间每一级的转速都得落在它自己的范围里。要是换了一辆车，脚踏带动的起始快慢变了，后面每一级就得重新核对一遍。
>
> 对应到程序里：蹬脚踏的是晶振，它给出最初的节拍；一级级的齿数比是分频系数 M、倍频系数 N 和分频系数 P；中间每一级的“转速”是一路上算出来的频率，VCO 的频率就是中间那一站；每一级的允许范围，就是芯片手册给各个部件规定的范围；核对的人还是编译器。

> **📖 名词解释**
> - **微控制器（microcontroller，简称 MCU）**：把 CPU、存储器和各种外设都装进一块芯片的小电脑，藏在家电、玩具、汽车里。
> - **时钟（clock）**：芯片干活的节拍。时钟每“滴答”一下，芯片里的部件才往前走一步；每秒滴答多少次，叫频率。
> - **Hz、kHz、MHz**：频率的单位。Hz（赫兹）是每秒 1 次；kHz（千赫兹）是每秒 1000 次；MHz（兆赫兹）是每秒 100 万次。代码里一律用 kHz 做单位，所以 `1_000` 就是 1000 kHz，也就是 1 MHz。
> - **数字里的下划线**（`8_000`、`192_000`）：只是为了方便看，`192_000` 就是 192000。
> - **晶振（crystal）**：一小块石英晶体，通电以后每秒振动固定的次数，而且振得很稳，给整个芯片提供最初的节拍。**HSE** 是 high-speed external 的缩写，指接在芯片外面的高速晶振。
> - **时钟树（clock tree）**：最初的节拍经过一级级的倍频、分频，再分给 CPU 和各个外设，像树干分出树枝。**倍频器 / 分频器（multiplier / divider）**：倍频是把频率乘以一个数，分频是把频率除以一个数。
> - **PLL（锁相环，phase-locked loop）**：一个把输入频率变高的电路：先把输入频率除以 M，再乘以 N。参数合适，它才能“锁定”（lock），也就是稳定在目标频率上。
> - **VCO（压控振荡器，voltage-controlled oscillator）**：PLL 里真正产生高频振荡的那一部分，它的频率就是公式里算出来的那个 VCO 频率。
> - **系统时钟（sysclk）**：给 CPU 等主要部件用的节拍。**STM32F4**：一款常用的微控制器芯片系列。
> - **硬件规定的范围（hardware-mandated range）**：芯片手册写死的、必须满足的数值范围。

微控制器里，各个外设的时钟是从一个源头经过一串倍频、分频算出来的。PLL 输出的频率是 `f_vco = f_in × N / M`，而 VCO 的频率必须待在硬件规定的范围之内。给某块板子把参数填错了一个，芯片就会输出乱七八糟的时钟，或者干脆锁不上（lock）。这类约束最适合交给 `const fn`：

```rust
#[derive(Debug, Clone, Copy)]
pub struct PllConfig {
    pub input_khz: u32,     // 外部晶振的频率
    pub m: u32,             // 输入分频系数
    pub n: u32,             // VCO 的倍频系数
    pub p: u32,             // 系统时钟的分频系数
}

impl PllConfig {
    pub const fn verified(input_khz: u32, m: u32, n: u32, p: u32) -> Self {
        // 输入频率先经过分频，得到送进 PLL 的输入频率
        let pll_input = input_khz / m;
        assert!(pll_input >= 1_000 && pll_input <= 2_000,
            "PLL input must be 1–2 MHz");

        // VCO 的频率必须落在硬件允许的范围之内
        let vco = pll_input as u64 * n as u64;
        assert!(vco >= 192_000 && vco <= 432_000,
            "VCO must be 192–432 MHz");

        // 系统时钟的分频系数必须是偶数（硬件限制）
        assert!(p == 2 || p == 4 || p == 6 || p == 8,
            "P must be 2, 4, 6, or 8");

        // 最终的系统时钟
        let sysclk = vco / p as u64;
        assert!(sysclk <= 168_000,
            "system clock exceeds 168 MHz maximum");

        Self { input_khz, m, n, p }
    }

    pub const fn vco_khz(&self) -> u32 {
        (self.input_khz / self.m) * self.n
    }

    pub const fn sysclk_khz(&self) -> u32 {
        self.vco_khz() / self.p
    }
}

// STM32F4 配上 8 MHz 的外部晶振（HSE）→ 得到 168 MHz 的系统时钟
const PLL: PllConfig = PllConfig::verified(8_000, 8, 336, 2);

// ❌ 编译不过：VCO = 480 MHz，超过了 432 MHz 的上限
// const BAD: PllConfig = PllConfig::verified(8_000, 8, 480, 2);

fn main() {
    println!("VCO:    {} MHz", PLL.vco_khz() / 1_000);
    println!("SYSCLK: {} MHz", PLL.sysclk_khz() / 1_000);
}
```

拿 `PLL` 那一行算一遍：输入的 8000 kHz 先除以 M = 8，得 1000 kHz，也就是 1 MHz，落在 1–2 MHz 之间；再乘以 N = 336，得 336000 kHz，也就是 336 MHz，落在 192–432 MHz 之间；P = 2，是允许的几个数之一；最后除以 P，得 168 MHz，正好是系统时钟的上限。而 `BAD` 那一行把 N 换成了 480：1000 × 480 = 480000 kHz，也就是 480 MHz，超过了 432 MHz 的上限。四句英文报错信息的意思是：“PLL 的输入必须在 1–2 MHz 之间”“VCO 必须在 192–432 MHz 之间”“P 必须是 2、4、6 或 8”“系统时钟超过了 168 MHz 的上限”。

把 `BAD` 这个常量前面的 `//` 去掉（也就是取消注释），编译时就会报错，而且会准确地指出违反了哪一条限制：

```text
error[E0080]: evaluation of constant value failed
  --> src/main.rs:18:9
   |
18 |         assert!(vco >= 192_000 && vco <= 432_000,
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |         the evaluated program panicked at 'VCO must be 192–432 MHz'
```

这段报错保持英文原样，意思是：`E0080` 是错误的编号；`evaluation of constant value failed` 是“常量值的求值失败了”；最后一行说，被求值的那段程序在 ‘VCO must be 192–432 MHz’ 这一句上崩溃了，也就是“VCO 必须在 192–432 MHz 之间”。

编译器是在推导链条的*中间*抓住这次违规的——不是等到最后。要是你违反的换成系统时钟的上限（`sysclk > 168 MHz`），报错信息就会指向那一条断言。

> **衍生值约束链把一个 `const fn` 变成了分好几站的证明。** 每一个中间值都有硬件给它规定的范围。换一个参数（比如换成 25 MHz 的晶振），后面任何一站的违规都会立刻冒出来。

**衍生值约束链**——VCO 的频率取决于 `input / m × n`，系统时钟取决于 `vco / p`。每个中间值都有硬件规定的范围。一个 `const fn` 就把整条链都核对一遍，所以改一个参数（比如换成 25 MHz 的晶振），后面任何一处违规都会立刻冒出来。

### 在编译期算出查找表

先打个比方。

> **💡 生活比喻**
> 数学书后面的平方表。与其每次做题都现算 37 的平方，不如提前把整张表算好，直接印在书里，用到时翻一下就行。这张表在书印出来的时候就已经在页面上了，读者拿到书，不用再花时间算。想确认这张表没印错，可以抽查几个格子：0 的平方是 0，1 的平方是 1，对得上，就说明这张表是照着正确的算法排出来的。
>
> 对应到程序里：印好的书是编译出来的可执行程序；印在书里的表是放在 `.rodata` 里的 `CRC32_TABLE`；抽查几个格子，就是 `const _` 里那两条断言。

> **📖 名词解释**
> - **查找表（lookup table）**：提前算好的一张表，用的时候不用现算，直接查，就像数学书后面的平方表。
> - **CRC-32（循环冗余校验，Cyclic Redundancy Check）**：一种校验码。把一串字节按固定的算法算出一个 32 位的数；数据哪怕只错了一位，重新算出来的数就会变，所以接收的一方能发现出错。
> - **多项式（polynomial）**：注释里对 `0xEDB8_8320` 的叫法，它是标准 CRC-32 算法里固定的一个常数。
> - **`^`（异或）**：两个位不一样才得 1，一样得 0。**`!0`**：对 0 按位取反，得到一个 32 位全是 1 的数。
> - **`.rodata`**：read-only data，“只读数据”。可执行程序里专门放只读数据的那一段。
> - **可执行程序（binary）**：编译出来的、能直接运行的程序文件。
> - **分配器（allocator）**：程序运行的时候，负责帮你申请内存的部件。
> - **启动开销（startup cost）**：程序刚运行、还没开始干正事的那段时间里要花的工夫。
> - **构建脚本（build script）和代码生成器（code generator）**：两种“让别的程序替你写代码”的工具。构建脚本在每次编译之前先运行一段小程序；代码生成器按你给的规则，生成一份源代码。
> - **编码对照表（encoding map）**：把一种写法和另一种写法对应起来的表。**纠错码（error-correction code）**：在数据里额外加进去的一些位，数据传错了几位，也能查出来、改回来。
> - **冒烟测试（smoke-test）**：只做最起码的检查，先确认没有大毛病。
> - **`b"123456789"`**：一个字节串，内容就是引号里这 9 个字符。

`const fn` 能在编译期把整张查找表都算出来，放进 `.rodata`，启动的时候一点开销也没有。这对 CRC 表、三角函数表、编码对照表和纠错码特别有用——这些地方平时都得用构建脚本或者代码生成：

```rust
const fn crc32_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut i: usize = 0;
    while i < 256 {
        let mut crc = i as u32;
        let mut j = 0;
        while j < 8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320; // 标准 CRC-32 的多项式
            } else {
                crc >>= 1;
            }
            j += 1;
        }
        table[i] = crc;
        i += 1;
    }
    table
}

/// 完整的 CRC-32 表 —— 在编译期算好，放进 .rodata
const CRC32_TABLE: [u32; 256] = crc32_table();

/// 运行时用提前算好的表，给一段字节算出 CRC-32。
fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = !0;
    for &byte in data {
        let index = ((crc ^ byte as u32) & 0xFF) as usize;
        crc = (crc >> 8) ^ CRC32_TABLE[index];
    }
    !crc
}

// 冒烟测试：字符串 "123456789" 的 CRC-32 是众所周知的值
const _: () = {
    // 在编译期核对表里的条目
    assert!(CRC32_TABLE[0] == 0x0000_0000);
    assert!(CRC32_TABLE[1] == 0x7707_3096);
};

fn main() {
    let check = crc32(b"123456789");
    // "123456789" 的 CRC-32 是大家都知道的值 0xCBF43926
    assert_eq!(check, 0xCBF4_3926);
    println!("CRC-32 of '123456789' = {:#010X} ✓", check);
    println!("Table size: {} entries × 4 bytes = {} bytes in .rodata",
        CRC32_TABLE.len(), CRC32_TABLE.len() * 4);
}
```

`crc32_table()` 这个函数整个是在编译期间跑的。算出来的那张 1 KB 的表，直接“烤”进了可执行程序的只读数据段——不需要分配器，不需要初始化代码，启动的时候一点开销也没有。对比一下 C 语言的做法：要么用代码生成器提前生成表，要么等程序启动的时候再算一遍。Rust 的这一版可以说是可证明正确的（那几条 `const _` 断言核对的是已知的数值），也是可证明完整的（要是这个函数没能算出一张合法的表，编译器会直接拒绝这个程序）。

## 什么时候该用 const fn 证明

| 场景 | 建议 |
|----------|:---:|
| 内存映射、寄存器偏移、分区表 | ✅ 永远要用 |
| 字段位置固定的协议帧布局 | ✅ 永远要用 |
| 寄存器内部的位域掩码 | ✅ 永远要用 |
| 时钟树 / PLL 的参数链 | ✅ 永远要用 |
| 查找表（CRC、三角函数、编码对照表） | ✅ 永远要用——启动零开销 |
| 带着“值和值之间”不变量的常量（互不重叠、总和 ≤ 上限） | ✅ 永远要用 |
| 带领域约束的配置值 | ✅ 值在编译期就已知时才用 |
| 由用户输入或者文件算出来的值 | ❌ 改用运行时校验 |
| 高度动态的结构（树、图） | ❌ 改用属性测试 |
| 单个值的范围检查 | ⚠️ 改用新类型包装 + `From` 更好（[第 7 章](ch07-validated-boundaries-parse-dont-validate.md)） |

> **📖 名词解释**
> - **不变量（invariant）**：任何时候都必须成立的规矩。
> - **值和值之间的不变量（cross-value invariant）**：单个值看着都没毛病，几个值放在一起才必须成立的关系，比如“互不重叠”“几个数加起来不超过上限”。
> - **领域约束（domain constraint）**：这项应用自己定下的限制，比如“一个月的天数不超过 31”。
> - **运行时校验（runtime validation）**：等程序跑起来、拿到实际数据以后再检查。
> - **属性测试（property-based testing）**：不挑例子，让工具随机生成一大批输入，检查某条性质每次都成立。
> - **新类型包装（newtype）和 `From`**：第 7 章讲的内容。给一个已有的类型套上一个新名字，变成另一种类型；`From` 是 Rust 里规定“怎样从另一种类型变过来”的 trait（能力清单）。
> - **树、图（tree、graph）**：程序运行时才一点点长出来、形状不固定的数据结构。树是一层层分叉的；图是一堆点用线连来连去。

最后几行要说一下。用户输入的内容、文件里读出来的东西，在编译的时候根本还不存在，编译器没法提前核对，所以只能等运行时再校验。树和图是运行时才长出来的，编译时没法逐个检查，所以交给属性测试。单个值的范围检查，表上建议改用新类型包装加 `From`：只允许通过检查的值才能变成这个新类型，以后拿到手里的一定是合法的值。

### 开销小结

| 东西 | 运行时开销 |
|------|:------:|
| `const fn` 断言（`assert!`、`panic!`） | 只在编译期——0 条指令 |
| `const _: () = { ... }` 检查块 | 只在编译期——不进可执行程序 |
| `Region`、`Register`、`Field` 这几个结构体 | 纯数据——排布和普通整数一样 |
| 内联的 `const { }` 泛型检查 | 编译期单态化——开销为 0 |
| 查找表（`crc32_table()`） | 编译期算好——放进 `.rodata` |
| 幻影类型的访问标记（`TypedRegion<RW>`） | 大小为零——被编译器优化掉 |

> **📖 名词解释**
> - **指令（instruction）**：CPU 能执行的最小的一步操作。“0 条指令”是说编译出来的程序里，没有一条指令是用来做这些检查的。
> - **幻影类型（phantom type）的访问标记**：本章前半讲的 `TypedRegion<Access>` 这一类类型，类型名字里带着“只读”还是“读写”的标记，拿它来管谁能读、谁能写。表里写的 `TypedRegion<RW>`，`RW` 就是读写的意思。
> - **优化掉（optimised away）**：编译器发现某个东西在运行时根本用不着，就干脆不生成它。**大小为零（zero-sized）**：这种类型一个字节都不占。
> - **排布（layout）**：数据在内存里怎样摆放。“和普通整数一样”是说这几个结构体里就只有几个整数，没有别的附加东西。

每一行都是**运行时零开销**——这些证明只在编译期间存在。编译出来的可执行程序里，只有经过验证的常量和查找表，没有一丁点检查断言的代码。

## 练习：闪存分区表

先打个比方。

> **💡 生活比喻**
> 把一间储藏室用胶带在地上划成几块，分别放不同的东西。规矩有四条：胶线只能贴在地砖的格线上，因为地砖是整块的，不能敲碎半块；几块地方不能互相压着；都不能划到门外去；而且规定好的四块加起来，要正好把整间屋子占满。
>
> 对应到程序里：储藏室是从 `0x0800_0000` 开始的那 1 MB 闪存；地砖是 4 KB 大小的一块，闪存擦除时只能整块擦；胶带划出的一块块是分区；核对这几条规矩的人，还是编译器。

> **📖 名词解释**
> - **闪存（flash）**：一种断电以后数据也不会丢的存储芯片，设备的程序就存在这里。**NOR 闪存**：闪存的一种。
> - **分区（partition）**：把存储空间切成几块，各放各的东西。**分区表（partition map）**：记着每块从哪儿开始、有多大的那张表。
> - **bootloader（引导程序）**：开机时最先运行的一小段程序，负责把后面的程序带起来。**application（应用程序）**：平时真正干活的主程序。**config（配置）**：保存设置的那一块。
> - **OTA（Over-The-Air，“空中升级”）**：通过网络给设备更新固件，不用接数据线。**OTA staging（OTA 暂存区）**：新固件先下载到这里放着，存好了再搬到位。
> - **擦除粒度（erase granularity）**：闪存有个特点：写之前必须先擦，而且一擦就是固定大小的一整块，不能只擦一个字节。这里的“一块”是 4 KB。
> - **KB、MB**：1 KB = 1024 字节，1 MB = 1024 KB，也就是 1048576 个字节。
> - **`u32::MAX`**：`u32` 能装的最大整数，4294967295。起点加上大小不能超过它，否则就是“超出了地址空间”。

给一块从 `0x0800_0000` 开始、容量为 1 MB 的 NOR 闪存，设计一张经过验证的分区表。要求：

1. 四个分区：**bootloader**（64 KB）、**application**（640 KB）、**config**（64 KB）、**OTA staging**（256 KB）
2. 每个分区都必须**按 4 KB 对齐**（这是闪存擦除的粒度）：起点和大小都必须是 4096 的倍数
3. 任何两个分区都不能重叠
4. 所有分区都必须装得进闪存
5. 加一个 `const fn total_used()`，让它返回所有分区大小之和，并断言它等于 1 MB

先自己动手写一写，再展开看答案。

<details>
<summary>参考答案</summary>

```rust
#[derive(Debug, Clone, Copy)]
pub struct FlashRegion {
    pub base: u32,
    pub size: u32,
}

impl FlashRegion {
    pub const fn new(base: u32, size: u32) -> Self {
        assert!(size > 0, "partition size must be non-zero");
        assert!(base % 4096 == 0, "partition base must be 4 KB aligned");
        assert!(size % 4096 == 0, "partition size must be 4 KB aligned");
        assert!(
            base as u64 + size as u64 <= u32::MAX as u64,
            "partition overflows address space"
        );
        Self { base, size }
    }

    pub const fn end(&self) -> u32 { self.base + self.size }

    pub const fn contains(&self, inner: &FlashRegion) -> bool {
        inner.base >= self.base && inner.end() <= self.end()
    }

    pub const fn overlaps(&self, other: &FlashRegion) -> bool {
        self.base < other.end() && other.base < self.end()
    }
}

pub struct FlashMap {
    pub total:  FlashRegion,
    pub boot:   FlashRegion,
    pub app:    FlashRegion,
    pub config: FlashRegion,
    pub ota:    FlashRegion,
}

impl FlashMap {
    pub const fn verified(
        total: FlashRegion,
        boot: FlashRegion,
        app: FlashRegion,
        config: FlashRegion,
        ota: FlashRegion,
    ) -> Self {
        assert!(total.contains(&boot),   "bootloader exceeds flash");
        assert!(total.contains(&app),    "application exceeds flash");
        assert!(total.contains(&config), "config exceeds flash");
        assert!(total.contains(&ota),    "OTA staging exceeds flash");

        assert!(!boot.overlaps(&app),    "boot/app overlap");
        assert!(!boot.overlaps(&config), "boot/config overlap");
        assert!(!boot.overlaps(&ota),    "boot/ota overlap");
        assert!(!app.overlaps(&config),  "app/config overlap");
        assert!(!app.overlaps(&ota),     "app/ota overlap");
        assert!(!config.overlaps(&ota),  "config/ota overlap");

        Self { total, boot, app, config, ota }
    }

    pub const fn total_used(&self) -> u32 {
        self.boot.size + self.app.size + self.config.size + self.ota.size
    }
}

const FLASH: FlashMap = FlashMap::verified(
    FlashRegion::new(0x0800_0000, 1024 * 1024),  // 一共 1 MB
    FlashRegion::new(0x0800_0000,   64 * 1024),   // bootloader（引导程序）：64 KB
    FlashRegion::new(0x0801_0000,  640 * 1024),   // application（应用程序）：640 KB
    FlashRegion::new(0x080B_0000,   64 * 1024),   // config（配置）：64 KB
    FlashRegion::new(0x080C_0000,  256 * 1024),   // OTA staging（OTA 暂存区）：256 KB
);

// 闪存的每一个字节都有去处（被某个分区用到）
const _: () = assert!(
    FLASH.total_used() == 1024 * 1024,
    "partitions must exactly fill flash"
);

fn main() {
    println!("Flash map: {} KB used / {} KB total",
        FLASH.total_used() / 1024,
        FLASH.total.size / 1024);
}
```

</details>

答案的思路和本章前半的内存映射一模一样，只是换成了闪存。`FlashRegion::new` 管每个分区自己的规矩：大小不为 0，起点和大小都是 4096 的倍数，终点不超出地址范围。`FlashMap::verified` 管分区之间的规矩：四个分区都装在整块闪存里，而且两两不重叠。最后那条编译期断言核对四个分区加起来正好是 1 MB：64 + 640 + 64 + 256 = 1024，也就是 1024 KB。报错信息 `partitions must exactly fill flash` 的意思是“分区必须正好占满整块闪存”。

> **📖 名词解释**
> - **出处（provenance）**：一个地址“是从哪儿来的、属于哪个区域”的证明。本章前半的 `VerifiedAddr`，只有当地址确实落在某个 `Region` 里时才造得出来；所以手里拿着一个 `VerifiedAddr`，就等于带着一张出处证明。
> - **边界检查（bounds check）**：访问某个地址之前，先看一眼它有没有超出允许的范围。**权限检查（permission check）**：先看一眼你有没有读、写的权限。

下面这张图是整章的总结，是一张**流程图**（flowchart）。看图的方法：`flowchart LR` 表示从左往右画；方框是一步检查，方框里的字说的是这一步证明了什么；大框把同类的步骤圈在一起，里面一行一个方框，大框里标的 `TB` 表示框内从上往下排；箭头是“接下来去哪儿”。

```mermaid
flowchart LR
    subgraph compile["编译期 —— 运行时零开销"]
        direction TB
        RGN["Region::new()<br/>✅ 大小 &gt; 0<br/>✅ 不溢出"]
        MAP["SramMap::verified()<br/>✅ 包含关系成立<br/>✅ 互不重叠"]
        ACC["TypedRegion&lt;RW&gt;<br/>✅ 访问控制"]
        PROV["VerifiedAddr::new()<br/>✅ 出处证明"]
    end

    subgraph runtime["运行时"]
        HW["访问硬件<br/>不做边界检查<br/>不做权限检查"]
    end

    RGN --> MAP --> ACC --> PROV --> HW

    style RGN fill:#c8e6c9,color:#000
    style MAP fill:#c8e6c9,color:#000
    style ACC fill:#e1f5fe,color:#000
    style PROV fill:#e1f5fe,color:#000
    style HW fill:#fff3e0,color:#000
```

把图翻译成大白话：左边大框里的四步都发生在编译期，运行时一分钱不花。`Region::new()` 证明区域的大小大于 0、不会溢出；`SramMap::verified()` 证明小区域都装在大区域里、互不重叠，这两步是本章前半讲的内存映射；带访问标记的 `TypedRegion<RW>` 管的是访问控制；`VerifiedAddr::new()` 证明地址的出处。四步都过了，右边运行时去访问硬件，就不用每次都检查有没有越界、有没有权限了。

## 关键要点

1. **`const fn` + `assert!` = 编译期的证明义务**——要是断言在常量求值时不成立，程序就编译不过。不需要写测试，也不指望代码审查时有人看出来——是编译器亲自证明的。

2. **内存映射是最理想的候选**——小区域被包含、互不重叠、总大小有上限、对齐，这些约束全都能写成 const fn 断言。C 语言那套 `#define` 的写法，这些保证一条也给不了。

3. **幻影类型可以叠在上面**——把 const fn（验证数值）和幻影类型的访问标记（验证权限）结合起来，运行时零开销，却多了一层保险（原文叫 defense in depth，纵深防御：多设几道防线，一道被突破还有下一道）。

4. **出处可以在编译期就确立**——`VerifiedAddr` 在编译期就证明了一个地址属于某个特定的区域，于是每次访问都用不着再做运行时的边界检查。

5. **这个模式不限于内存**——寄存器映射、位域掩码、协议帧、时钟树、DMA 参数——只要你有“编译期已知的值”加上“结构上的不变量”，都能用。

6. **位域和时钟树也是最理想的候选**——寄存器内部各个位互不重叠，衍生值约束链（VCO 的范围、分频系数的限制），正是 `const fn` 轻轻松松就能证明的那一类不变量。

7. **查找表方面，`const fn` 可以取代代码生成器和构建脚本**——CRC 表、三角函数表、编码对照表——都在编译期算好，放进 `.rodata`，启动零开销，也不需要任何外部工具。

8. **内联的 `const { }` 块可以检查泛型参数**——从 Rust 1.79 起，你可以在调用点对常量泛型强制加上约束，在代码运行之前就抓住误用。
