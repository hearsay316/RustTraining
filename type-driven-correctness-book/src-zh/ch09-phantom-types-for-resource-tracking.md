# 幻影类型 —— 用贴标签的办法跟踪资源 🟡

> **你将学到什么：** `PhantomData` 标记怎样在类型层面记下三样东西：寄存器的宽度、DMA 缓冲区的方向、文件描述符的状态。有了它，“资源搞混”的一整类 bug 都被挡在编译这一关，而且运行时零开销。
>
> **另请参阅：** [第 5 章](ch05-protocol-state-machines-type-state-for-r.md)（类型状态）、[第 6 章](ch06-dimensional-analysis-making-the-compiler.md)（带单位的类型）、[第 8 章](ch08-capability-mixins-compile-time-hardware-.md)（混入）、[第 10 章](ch10-putting-it-all-together-a-complete-diagn.md)（综合运用）

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **幻影类型（phantom type）**：类型名字上带着的一个标记。它只在编译期存在，只给编译器看；程序跑起来以后，它一个字节都不占。靠它，编译器能把“存法一模一样”的数据当成不同的类型来检查。
> - **编译期 / 运行时**：编译期是“做饭前看菜谱”——程序还没跑，编译器正在检查你的代码；运行时是“真正开火炒菜”——程序正在跑。**编译器**（compiler）是把你写的代码翻译成电脑能执行的指令的程序，翻译之前先检查一遍。**零运行时开销**的意思是：这些标记只在“看菜谱”的时候用，真正炒菜时不多花一秒钟。
> - **类型参数（type parameter）**：类型名字后面尖括号里的那个名字，比如 `Register<W>` 里的 `W`。它来自泛型（带“空格”的代码模板）：写代码时留一个空，用的时候把具体类型填进去。
> - **标记类型（marker type）**：不带任何数据、大小为 0 字节的类型，只起“贴标签”的作用。这一章里的 `Width16`、`ToDevice`、`Open` 都是标记类型。
> - **`PhantomData`**：Rust 标准库里的一个小工具，专门用来在结构体里给幻影类型“占位”。它自己也是一个字节都不占的类型。
> - **寄存器（register）**：硬件设备里一小块存数的格子，程序靠读写它来查看设备、指挥设备。**宽度（width）**：一次能读写多少个二进制位（bit），常见的有 8 位、16 位、32 位、64 位；8 位是 1 个字节。
> - **DMA（直接内存访问，Direct Memory Access）**：让设备不经过 CPU，直接往内存里写数据，或者直接从内存里读数据。**DMA 缓冲区（buffer）**：内存里划出来、专门留给这种传输用的一块地方。
> - **文件描述符（file descriptor，简称 fd）**：操作系统发给程序的一个整数，代表“你打开着的这个文件（或设备）”。程序拿着这个号去读、去写、去关闭。

## 问题出在哪：把资源搞混

先打个比方。

> **💡 生活比喻**
> 仓库里堆着几只一模一样的纸箱，里面装的东西却完全不同：一箱是 16 厘米长的零件，一箱是 32 厘米长的；有的箱子规定“只进”，有的规定“只出”；还有的已经腾空了。箱子外形相同，光看外表分不出来。搬运工要是凭外表随手拿——把 32 厘米的零件往只装得下 16 厘米的机器里塞——就出事了。
>
> 对应到程序里：纸箱是代码里的各种**资源**，这一章讲的是寄存器、DMA 缓冲区和文件描述符。“外形相同”是说，它们在代码里的类型长得一模一样，比如都只是一个指针或一个整数。编译器看到类型相同，就当它们可以互换。

硬件资源在代码里长得都很像，可它们并不能互换：

- 32 位寄存器和 16 位寄存器都是“寄存器”
- 用来读的 DMA 缓冲区和用来写的 DMA 缓冲区，看上去都是 `*mut u8`
- 打开着的文件描述符和已经关闭的文件描述符，都是 `i32`

用 C 语言来写，就是这样：

```c
// C 语言 —— 所有寄存器看上去都一模一样
uint32_t read_reg32(volatile void *base, uint32_t offset);
uint16_t read_reg16(volatile void *base, uint32_t offset);

// 缺陷：用读 32 位的函数去读一个 16 位的寄存器
uint32_t status = read_reg32(pcie_bar, LINK_STATUS_REG);  // 应该用 reg16！
```

这段代码里，一处把关的地方都没有。`read_reg32` 和 `read_reg16` 收的参数一模一样：一个起始地址 `base`，加一个偏移量 `offset`（离起点多远）。最后一行想读的 `LINK_STATUS_REG` 是个 16 位寄存器，只有 2 个字节，调用的却是按 32 位读的 `read_reg32`。编译器不会拦：两个函数的参数类型完全一样，它看不出哪里不对。

> **📖 名词解释**
> - **C 语言**：另一种编程语言，比 Rust 出现得早，很多和硬件打交道的代码都用它写。
> - **`uint32_t`、`uint16_t`**：C 语言里的整数类型，分别是 32 位和 16 位的无符号整数（只能是非负数），占 4 个字节和 2 个字节。
> - **`volatile void *base`**：一个指针，记着一块内存的起始地址；`void` 表示“不说明它指向的是什么类型”。`volatile` 是在叮嘱编译器：“这块内存随时可能被硬件改动，每次都要老老实实重新读，不许拿上次的结果凑数。”
> - **`pcie_bar`、`LINK_STATUS_REG`、`status`**：这段代码里自己起的三个名字。第一个是一块区域的起始地址，第二个是一个寄存器的偏移量，第三个用来放读出来的结果。

## 幻影类型参数

先打个比方。

> **💡 生活比喻**
> 还是那几只纸箱。这回给每只箱子贴一张标签：“16 厘米”“32 厘米”“只进”“已腾空”。标签薄得没有厚度、没有重量，装车、称重时完全可以当它不存在；可是在出库之前，检查员只认标签：贴着“16 厘米”的箱子，不许放上标着“只收 32 厘米”的货架。
>
> 对应到程序里：箱子是**结构体**（struct，把几个数据打包在一起的一种类型），箱子里的东西是它的**字段**（field）。标签就是**幻影类型参数**：它写在类型名字后面的尖括号里，可哪个字段都不存它。它一个字节都不占，在数据里找不到，像幻影一样，只给编译器“看”。检查员就是编译器：它靠标签认出“这是 16 位的寄存器”“那是 32 位的”，拿错了就不让编译通过。

**幻影类型**（phantom type）是一种类型参数：它出现在结构体的定义里，却不出现在任何字段里。它存在的唯一目的，就是在类型层面携带一条信息：

```rust,ignore
use std::marker::PhantomData;

// 寄存器宽度标记 —— 大小为零
pub struct Width8;
pub struct Width16;
pub struct Width32;
pub struct Width64;

/// 一个寄存器句柄，按它的宽度来参数化（把宽度填在尖括号里）。
/// PhantomData<W> 一个字节都不占 —— 它是只在编译期存在的标记。
pub struct Register<W> {
    base: usize,
    offset: usize,
    _width: PhantomData<W>,
}

impl Register<Width8> {
    pub fn read(&self) -> u8 {
        // …… 从 base + offset 读 1 个字节 ……
        0 // 桩：占位的假实现
    }
    pub fn write(&self, _value: u8) {
        // …… 写 1 个字节 ……
    }
}

impl Register<Width16> {
    pub fn read(&self) -> u16 {
        // …… 从 base + offset 读 2 个字节 ……
        0 // 桩
    }
    pub fn write(&self, _value: u16) {
        // …… 写 2 个字节 ……
    }
}

impl Register<Width32> {
    pub fn read(&self) -> u32 {
        // …… 从 base + offset 读 4 个字节 ……
        0 // 桩
    }
    pub fn write(&self, _value: u32) {
        // …… 写 4 个字节 ……
    }
}

/// PCIe 配置空间里的寄存器定义。
pub struct PcieConfig {
    base: usize,
}

impl PcieConfig {
    pub fn vendor_id(&self) -> Register<Width16> {
        Register { base: self.base, offset: 0x00, _width: PhantomData }
    }

    pub fn device_id(&self) -> Register<Width16> {
        Register { base: self.base, offset: 0x02, _width: PhantomData }
    }

    pub fn command(&self) -> Register<Width16> {
        Register { base: self.base, offset: 0x04, _width: PhantomData }
    }

    pub fn status(&self) -> Register<Width16> {
        Register { base: self.base, offset: 0x06, _width: PhantomData }
    }

    pub fn bar0(&self) -> Register<Width32> {
        Register { base: self.base, offset: 0x10, _width: PhantomData }
    }
}

fn pcie_example() {
    let cfg = PcieConfig { base: 0xFE00_0000 };

    let vid: u16 = cfg.vendor_id().read();    // 返回 u16 ✅
    let bar: u32 = cfg.bar0().read();         // 返回 u32 ✅

    // 不可能把它们搞混：
    // let bad: u32 = cfg.vendor_id().read(); // ❌ 报错：要的是 u16
    // cfg.bar0().write(0u16);                // ❌ 报错：要的是 u32
}
```

`Register<W>` 真正存数据的只有两个字段：`base`（起点地址）和 `offset`（离起点多远）。第三个字段 `_width: PhantomData<W>` 什么都不存，它只有一个用处：让尖括号里的 `W` 算“被用到”。Rust 有条规定：结构体尖括号里写了的类型参数，必须被某个字段用到，否则编译不过。`PhantomData<W>` 就是来满足这条规定的。有了它，编译器才把 `Register<Width16>` 和 `Register<Width32>` 当成两种不同的类型。

方法要按宽度分开写。`impl Register<Width8> { ... }` 里写的方法，只有 `Register<Width8>` 才有；`Register<Width16>` 的 `read()` 交回 `u16`，`write()` 只收 `u16`。于是，“这个寄存器是几位”不再靠人记，而是写进了类型里：`vendor_id()` 的签名写着 `-> Register<Width16>`，那它交回来的 `read()` 就只能是 `u16`。

`PcieConfig` 是一块 PCIe 配置空间，`base` 是它的起点。它的几个方法各交回一个寄存器：`vendor_id()` 和 `device_id()` 是厂商编号和设备编号，`command()` 和 `status()` 是命令寄存器和状态寄存器，这四个都是 16 位的；`bar0()` 是 32 位的。最后的 `pcie_example()` 里，带 ✅ 的两行能编译通过；被注释掉的两行编译不过——它们正是“把贴着‘16 厘米’标签的东西，放上‘只收 32 厘米’的货架”，程序还没运行，编译器就拦下了。

> **📖 名词解释**
> - **`use std::marker::PhantomData;`**：把标准库里的 `PhantomData` 拿过来用。`std` 是 Rust 的标准库（装着常用工具的地方），`marker` 是其中专门放各种“标记”类型的小抽屉。
> - **结构体（struct）和字段（field）**：结构体是把几个数据打包在一起的一种类型；打包进去的每一个数据叫一个字段。`base`、`offset`、`_width` 就是 `Register<W>` 的三个字段。
> - **`pub`**：public（公开）。写上 `pub` 的东西，别的代码也能用。
> - **名字开头的下划线**（`_width`、`_value`）：等于告诉编译器“这个东西我存着或收着，但不打算读它”，免得它提醒你“有东西没用到”。
> - **句柄（handle）**：拿在手里就能操作某个东西的“凭据”。`Register<Width16>` 是一个寄存器句柄：拿着它，才能读、写这个寄存器。
> - **`impl Register<Width8> { ... }`**：`impl` 块是“给某种类型写方法”的地方。写在这个块里的方法，只有 `Register<Width8>` 才有。
> - **`&self`**：把“我自己”借出去给人读一读，不拿走，也不改。`_value: u8` 是要写进去的值。
> - **`u8`、`u16`、`u32`、`usize`**：都是整数类型，开头的数字是它有多少个二进制位（bit）。`u8` 能装 0 到 255，占 1 个字节；`u16` 占 2 个字节；`u32` 占 4 个字节。`usize` 的宽度跟着电脑而定，常用来装地址和长度。
> - **十六进制数 `0x00`、`0xFE00_0000`**：`0x` 开头的数是十六进制写法（逢 16 进一），硬件手册里常用它写地址。数字中间的下划线只是为了方便看，`0xFE00_0000` 就是 `0xFE000000`。
> - **PCIe 配置空间（config space）**：每台 PCIe 设备自带的一小块固定的寄存器区。电脑启动时，系统去读它，弄清楚“这是什么设备、要怎么用”。里面记着厂商编号（`vendor_id`）、设备编号（`device_id`）等等。
> - **BAR（基址寄存器，Base Address Register）**：配置空间里的一类寄存器，用来说明“这台设备的某块功能映射在内存的哪个位置”。`bar0` 是其中第 0 个。
> - **桩（stub）**：临时拿来占位的假实现。这里的 `read()` 并没有真的去读硬件，只是交回一个 `0`。

## DMA 缓冲区的访问控制

先打个比方。

> **💡 生活比喻**
> 小区的地下车库有两条一模一样的坡道，一条是入口，一条是出口，全靠门口挂的牌子区分。牌子不挡车、不占地方，可门卫只认牌子：在挂着“出口”牌子的那条道上，门卫根本不办“进入”的手续，你想逆行也办不成。
>
> 对应到程序里：两条坡道是两块 DMA 缓冲区。“一模一样”是说它们在内存里都只是一块字节，类型看上去都是 `*mut u8`。门口的牌子是方向标记 `ToDevice`、`FromDevice`，贴在类型上。门卫是编译器：“不办进入的手续”对应的是，该读的那块缓冲区上根本没有写的方法，想写也调用不到。

DMA 缓冲区是有**方向**的：有的用于**设备到主机**（读），有的用于**主机到设备**（写）。方向用错了，会把数据弄坏，或者引发总线错误：

```rust,ignore
use std::marker::PhantomData;

// 方向标记
pub struct ToDevice;     // 主机写，设备读
pub struct FromDevice;   // 设备写，主机读

/// 一块带方向约束的 DMA 缓冲区。
pub struct DmaBuffer<Dir> {
    ptr: *mut u8,
    len: usize,
    dma_addr: u64,  // 设备使用的物理地址
    _dir: PhantomData<Dir>,
}

impl DmaBuffer<ToDevice> {
    /// 往缓冲区里填上要发给设备的数据。
    pub fn write_data(&mut self, data: &[u8]) {
        assert!(data.len() <= self.len);
        // SAFETY: ptr 在 self.len 个字节内有效（创建缓冲区时就分配好了），
        // 并且 data.len() <= self.len（上面已经断言）。
        unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), self.ptr, data.len()) }
    }

    /// 取得 DMA 地址，设备从这个地址读数据。
    pub fn device_addr(&self) -> u64 {
        self.dma_addr
    }
}

impl DmaBuffer<FromDevice> {
    /// 读出设备写进缓冲区的数据。
    pub fn read_data(&self) -> &[u8] {
        // SAFETY: ptr 在 self.len 个字节内有效，而且设备
        // 已经写完了（调用者保证 DMA 传输已经完成）。
        unsafe { std::slice::from_raw_parts(self.ptr, self.len) }
    }

    /// 取得 DMA 地址，设备往这个地址写数据。
    pub fn device_addr(&self) -> u64 {
        self.dma_addr
    }
}

// 没法往 FromDevice 缓冲区里写：
// fn oops(buf: &mut DmaBuffer<FromDevice>) {
//     buf.write_data(&[1, 2, 3]);  // ❌ DmaBuffer<FromDevice> 上没有 write_data 这个方法
// }

// 没法从 ToDevice 缓冲区里读：
// fn oops2(buf: &DmaBuffer<ToDevice>) {
//     let data = buf.read_data();  // ❌ DmaBuffer<ToDevice> 上没有 read_data 这个方法
// }
```

`DmaBuffer<Dir>` 真正存数据的字段有三个：`ptr`（指向缓冲区的指针）、`len`（缓冲区有多少个字节）、`dma_addr`（给设备用的地址）。第四个字段 `_dir: PhantomData<Dir>` 照样什么都不存，只负责把“方向”贴在类型上。

要紧的是方法写在了哪里。`write_data` 只写在 `impl DmaBuffer<ToDevice>` 里，所以只有“主机写、设备读”的那种缓冲区才能填数据；`read_data` 只写在 `impl DmaBuffer<FromDevice>` 里，所以只有“设备写、主机读”的那种才能读出数据。代码最后两段注释掉的函数，就是故意写错的例子：往 `FromDevice` 缓冲区里写，从 `ToDevice` 缓冲区里读。编译器的回答是“没有这个方法”——不是提醒你别写错，而是压根儿没得调用。

> **📖 名词解释**
> - **主机（host）**：平常说的“电脑”这一边，也就是 CPU 和内存所在的这边。**设备（device）**：接在电脑上的外部硬件，比如网卡、硬盘。注释里的 `host writes, device reads` 就是“主机往缓冲区里写，设备从缓冲区里读”。
> - **`*mut u8`**：一个指针，记着“某块内存从哪儿开始”，那块内存里每个单元是一个字节（`u8`）。带 `mut` 表示允许通过它改写那块内存。
> - **`u64`**：64 位的整数。`dma_addr` 用它来装给设备用的地址。
> - **物理地址（physical address）**：内存硬件上真实的地址。注释说 `dma_addr` 是“给设备用的”地址，指的就是它。
> - **`&mut self`、`&self`、`&[u8]`**：开头带 `&` 的是借用，借来用一用，不拿走。`&mut self` 是把“我自己”借出去，并且允许对方改里面的内容；`&self` 是只借来读；`&[u8]` 是借来的一串字节。
> - **`assert!`**：检查一个条件，不满足就让程序当场停下来报错（panic）。
> - **`unsafe`**：拆掉安全护栏的一小块地方：编译器不再替你把关，出了问题你自己负责。旁边以 `SAFETY:` 开头的注释，就是在说明“为什么这里可以放心”。
> - **`std::ptr::copy_nonoverlapping`、`std::slice::from_raw_parts`**：前者把一串字节原样复制到另一块内存；后者按“起始地址加长度”造出一个切片（`&[u8]`，一串可以读的字节）。
> - **总线错误（bus error）**：CPU 去访问一块它不该访问的内存地址时，硬件报出来的错误，程序会当场停下。

## 文件描述符的所有权

先打个比方。

> **💡 生活比喻**
> 商场的寄存柜。存包时，店员给你一块号码牌，凭牌才能开柜存取。取包时，要把号码牌交回柜台：柜台收走牌子，换给你一张“已取走”的回执。回执上印着原来的柜号，你可以看，可它开不了柜子；号码牌已经交出去了，你手里没有第二块，也就不可能“取完包，再回头开柜子”。
>
> 对应到程序里：号码牌是 `Fd<Open>`，读、写的方法都挂在它身上；“把牌子交给柜台”是 `close(self)`——注意它收的是 `self`，不是 `&self`：它把打开状态的句柄整个收走，再交回一个 `Fd<Closed>`；回执就是 `Fd<Closed>`，它身上只剩一个查号码的 `raw_fd()`，没有 `read`，也没有 `write`。

有一个很常见的 bug：文件描述符已经关闭了，程序还接着用。幻影类型能跟踪“打开 / 关闭”这两种状态：

```rust,ignore
use std::marker::PhantomData;

pub struct Open;
pub struct Closed;

/// 带状态跟踪的文件描述符。
pub struct Fd<State> {
    raw: i32,
    _state: PhantomData<State>,
}

impl Fd<Open> {
    pub fn open(path: &str) -> Result<Self, String> {
        // …… 打开文件 ……
        Ok(Fd { raw: 3, _state: PhantomData }) // 桩
    }

    pub fn read(&self, buf: &mut [u8]) -> Result<usize, String> {
        // …… 从 fd 读取 ……
        Ok(0) // 桩
    }

    pub fn write(&self, data: &[u8]) -> Result<usize, String> {
        // …… 往 fd 写入 ……
        Ok(data.len()) // 桩
    }

    /// 关闭 fd —— 交回一个 Closed（已关闭）状态的句柄。
    /// Open（打开）状态的句柄被用掉了，这样就防止了“关闭之后还接着用”。
    pub fn close(self) -> Fd<Closed> {
        // …… 关闭 fd ……
        Fd { raw: self.raw, _state: PhantomData }
    }
}

impl Fd<Closed> {
    // 没有 read() 或 write() 方法 —— 它们在 Fd<Closed> 上根本不存在。
    // 这样，“关闭之后还接着用”就成了编译错误。

    pub fn raw_fd(&self) -> i32 {
        self.raw
    }
}

fn fd_example() -> Result<(), String> {
    let fd = Fd::open("/dev/ipmi0")?;
    let mut buf = [0u8; 256];
    fd.read(&mut buf)?;

    let closed = fd.close();

    // closed.read(&mut buf)?;  // ❌ Fd<Closed> 上没有 read 这个方法
    // closed.write(&[1])?;     // ❌ Fd<Closed> 上没有 write 这个方法

    Ok(())
}
```

看 `fd_example()`。`Fd::open("/dev/ipmi0")` 打开一个设备（`/dev/ipmi0` 是 Linux 系统里 IPMI 设备对应的“文件”），交回一个打开状态的句柄；然后读一次，再调用 `close()`。`close(self)` 把打开的句柄整个收走，交回一个关闭状态的。从这一行起，旧变量 `fd` 已经不能再用了——它被交出去了；新拿到的 `closed` 身上没有 `read`，也没有 `write`。所以最后两行注释掉的代码编译不过。整个过程没有加任何运行时的检查。

> **📖 名词解释**
> - **`i32`**：32 位的整数，可以是负数。在 Linux 这类操作系统里，文件描述符就是用这样一个整数表示的——这就是为什么“打开的”和“已关闭的”看上去一模一样。
> - **所有权（ownership）**：每个值都有唯一的主人；主人把它交出去（move）以后，自己就不能再用了。`close(self)` 用到的正是这一条。
> - **`Result<T, E>`、`Ok`、`Err`、`?`**：`Result` 表示一次操作的成功或失败：成功是 `Ok(值)`，失败是 `Err(错误)`，这里的错误用一段文字（`String`）表示。函数调用后面的 `?` 表示：成功了就把值取出来接着往下走；失败了就把错误原样交给上一层。
> - **`&str`、`&[u8]`、`&mut [u8]`**：借来的一段文字；借来的一串字节；借来并且可以改的一串字节。
> - **`[0u8; 256]`**：一个装着 256 个字节的数组，每个都是 `0`，这里拿来当“接读出来数据的空桶”。
> - **`Self`**：写在 `impl` 块里，代表“当前这个类型”。在 `impl Fd<Open>` 里，`Self` 就是 `Fd<Open>`。
> - **`self`（写在参数的第一个位置上）**：把“我自己”整个交出去。所以 `close(self)` 一调用，手里的打开状态句柄就用掉了，你手里只剩下它交回来的 `Fd<Closed>`。
> - **use-after-close（关闭之后还接着用）**：这一节要防的那种 bug。

## 把幻影类型和前面的模式结合起来

先打个比方。

> **💡 生活比喻**
> 标签可以叠着贴。一只箱子上既贴着“16 厘米”，又贴着“易碎”：出库前，检查员两个标签一起看，哪一条规矩都不许违反。
>
> 对应到程序里：函数 `read_temp_sensor` 同时受两种标签把关。参数上的 `Register<Width16>` 用的是幻影类型（寄存器宽度）；交回来的 `Celsius` 是第 6 章学的带单位的类型，也叫新类型包装（newtype）。两道检查都由编译器来做。

幻影类型和前面见过的每一种模式都能搭配着用：

```rust,ignore
# use std::marker::PhantomData;
# pub struct Width32;
# pub struct Width16;
# pub struct Register<W> { _w: PhantomData<W> }
# impl Register<Width16> { pub fn read(&self) -> u16 { 0 } }
# impl Register<Width32> { pub fn read(&self) -> u32 { 0 } }
# #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
# pub struct Celsius(pub f64);

/// 把幻影类型（寄存器宽度）和带单位的类型（Celsius）结合起来。
fn read_temp_sensor(reg: &Register<Width16>) -> Celsius {
    let raw = reg.read();  // 幻影类型保证了它是 u16
    Celsius(raw as f64 * 0.0625)  // 返回类型保证了它是 Celsius
}

// 编译器强制保证了：
// 1. 这个寄存器是 16 位的（幻影类型）
// 2. 结果是 Celsius（新类型包装）
// 两条都是零运行时开销。
```

开头那八行带 `#` 的，是把前面例子里的定义重新抄一遍，好让这段代码能单独编译；书里显示的时候会把它们藏起来，你可以先跳过。真正要看的是后面几行：`read_temp_sensor` 的参数是 `&Register<Width16>`，只收 16 位的寄存器，别的宽度传不进来；`reg.read()` 交回来的一定是 `u16`，这一点由幻影类型保证；函数交回去的是 `Celsius`，这一点由返回类型保证。中间那步换算是先把读数变成小数（`raw as f64`），再乘以 `0.0625`。

### 什么时候该用幻影类型

| 场景 | 要用幻影参数吗？ |
|----------|:------:|
| 给寄存器宽度编码 | ✅ 永远要用 —— 防止宽度对不上 |
| DMA 缓冲区的方向 | ✅ 永远要用 —— 防止数据被弄坏 |
| 文件描述符的状态 | ✅ 永远要用 —— 防止关闭之后还接着用 |
| 内存区域的权限（读 / 写 / 执行，R/W/X） | ✅ 永远要用 —— 强制执行访问控制 |
| 泛型容器（`Vec`、`HashMap`） | ❌ 不用 —— 改用实打实的类型参数 |
| 运行时才会变的属性 | ❌ 不用 —— 幻影类型只在编译期起作用 |

最后两行要解释一下。`Vec`、`HashMap` 这类**容器**，是用来装别的东西的（`Vec` 是一串排好的元素，`HashMap` 是“按名字查内容”的表）。它们尖括号里填的类型是实打实用的：`Vec<u8>` 里装的就是 `u8`。这种参数要真的存数据，所以不是幻影参数。**运行时才会变的属性**，指的是那种要等程序跑起来才知道、还可能变的信息，比如某个寄存器到底是 16 位还是 32 位，要看实际接上的硬件才知道。幻影类型只在编译期起作用，编译的时候还不知道的事情，它管不了；这种信息要用枚举（enum，“多选一”的盒子）来表示，等到运行时再检查。

## 幻影类型的资源对照图

这张图是一张**流程图**（flowchart），画的是三种资源各用了哪一种标记。看图的方法：

- 方框圈出来的是三个小组，把标记分了类。最上面一组是**位宽标记**：`Width8`、`Width16`、`Width32`。中间一组是**方向标记**：`Read`、`Write`。下面一组是**带类型的资源**：`Register<Width16>`、`DmaBuffer<Read>`、`DmaBuffer<Write>`。
- 实线箭头表示“用到了哪个标记”：`W16 --> R1` 表示 16 位的寄存器用的是 `Width16` 标记；`RD --> R2`、`WR --> R3` 表示两块 DMA 缓冲区分别用 `Read`、`Write` 标记。
- 虚线箭头 `-.->` 表示“走不通的路”：从 `DmaBuffer<Read>` 出发，箭头上写着“尝试写入”，指向“❌ 编译错误”。意思是：想往只读的缓冲区里写，编译器直接拦下。
- 图是从上往下画的，开头的 `TD` 就是 top-down（从上到下）的意思。

```mermaid
flowchart TD
    subgraph "位宽标记"
        W8["Width8"] 
        W16["Width16"]
        W32["Width32"]
    end
    subgraph "方向标记"
        RD["Read"]
        WR["Write"]
    end
    subgraph "带类型的资源"
        R1["Register<Width16>"]
        R2["DmaBuffer<Read>"]
        R3["DmaBuffer<Write>"]
    end
    W16 --> R1
    RD --> R2
    WR --> R3
    R2 -.->|"尝试写入"| ERR["❌ 编译错误"]
    style W8 fill:#e1f5fe,color:#000
    style W16 fill:#e1f5fe,color:#000
    style W32 fill:#e1f5fe,color:#000
    style RD fill:#c8e6c9,color:#000
    style WR fill:#fff3e0,color:#000
    style R1 fill:#e8eaf6,color:#000
    style R2 fill:#c8e6c9,color:#000
    style R3 fill:#fff3e0,color:#000
    style ERR fill:#ffcdd2,color:#000
```

把图翻译成大白话：寄存器靠位宽标记来区分，16 位的寄存器对应 `Width16`；DMA 缓冲区靠方向标记来区分，读的对应 `Read`，写的对应 `Write`。想往 `DmaBuffer<Read>` 里写，走不通：编译器报编译错误。图里的方向标记用的是 `Read` 和 `Write` 两个名字，和前面代码里的 `FromDevice`、`ToDevice` 对应：读对应 `FromDevice`（设备写、主机读），写对应 `ToDevice`（主机写、设备读）。

## 练习：内存区域的权限

请给内存区域（memory region，内存里划出来的一块地方）设计幻影类型，管住读、写、执行三种权限：

- `MemRegion<ReadOnly>`（只读）有 `fn read(&self, offset: usize) -> u8`
- `MemRegion<ReadWrite>`（读写）同时有 `read` 和 `write`
- `MemRegion<Executable>`（可执行）有 `read` 和 `fn execute(&self)`
- 往 `ReadOnly` 里写，或者执行 `ReadWrite`，都应该编译不过。

“执行”的意思是：把这块内存里的字节当成指令，交给 CPU 去运行。先自己动手写一写，再展开看答案。

<details>
<summary>参考答案</summary>

```rust,ignore
use std::marker::PhantomData;

pub struct ReadOnly;
pub struct ReadWrite;
pub struct Executable;

pub struct MemRegion<Perm> {
    base: *mut u8,
    len: usize,
    _perm: PhantomData<Perm>,
}

// 所有权限类型都能 read
impl<P> MemRegion<P> {
    pub fn read(&self, offset: usize) -> u8 {
        assert!(offset < self.len);
        // SAFETY: offset < self.len（上面已经断言），base 在 len 个字节内有效。
        unsafe { *self.base.add(offset) }
    }
}

impl MemRegion<ReadWrite> {
    pub fn write(&mut self, offset: usize, val: u8) {
        assert!(offset < self.len);
        // SAFETY: offset < self.len（上面已经断言），base 在 len 个字节内有效，
        // 并且 &mut self 保证了独占访问。
        unsafe { *self.base.add(offset) = val; }
    }
}

impl MemRegion<Executable> {
    pub fn execute(&self) {
        // 跳到起始地址去执行（只是示意）
    }
}

// ❌ region_ro.write(0, 0xFF);  // 编译错误：没有 write 这个方法
// ❌ region_rw.execute();       // 编译错误：没有 execute 这个方法
```

</details>

答案的思路和前面一模一样，只是换成了权限。`read` 写在 `impl<P> MemRegion<P>` 里：这里的 `P` 是“随便哪种权限”，所以三种区域都能读。`write` 只写在 `impl MemRegion<ReadWrite>` 里，`execute` 只写在 `impl MemRegion<Executable>` 里。于是，只读的区域没有 `write`，读写的区域没有 `execute`。代码最后两行注释掉的调用，就是题目要求“编译不过”的那两种情况。另外，`offset` 是“离这块区域起点多远”，读写之前都先用 `assert!` 检查它没有越界。

## 关键要点

1. **`PhantomData` 大小为零，却能带上类型层面的信息** —— 这个标记只为编译器而存在。
2. **寄存器宽度对不上，会变成编译错误** —— `Register<Width16>` 返回的是 `u16`，不是 `u32`。
3. **DMA 的方向是靠结构来强制的** —— `DmaBuffer<Read>` 上没有 `write()` 方法。
4. **和带单位的类型（第 6 章）结合使用** —— `Register<Width16>` 可以经过解析这一步，返回 `Celsius`。
5. **幻影类型只在编译期起作用** —— 对运行时才会变的属性，它管不了；那种情况要用枚举（enum）。

---
