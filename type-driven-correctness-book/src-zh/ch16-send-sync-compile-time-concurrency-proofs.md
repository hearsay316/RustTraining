# `Send` 和 `Sync`——编译期的并发安全证明 🟠

> **你将学到什么：** Rust 的 `Send` 和 `Sync` 这两个自动 trait（auto trait），是怎样把编译器变成一名“并发审计员”的：哪些类型可以跨过线程的边界，哪些类型可以被共用，都在编译期证明出来，而且运行时零开销。
>
> **另请参阅：** [第 4 章](ch04-capability-tokens-zero-cost-proof-of-aut.md)（能力令牌）、[第 9 章](ch09-phantom-types-for-resource-tracking.md)（幻影类型）、[第 15 章](ch15-const-fn-compile-time-correctness-proofs.md)（`const fn` 证明）

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。一个程序可以有好几个线程，也就是好几个工人，各干各的，谁也不知道别人此刻做到了哪一步。
> - **并发（concurrency）**：几段代码交错着往前跑，看起来像同时进行——可以是一个工人在几件事之间来回切换，也可以是几个工人真正同时干（那叫并行，parallelism）。不管是哪一种，两段代码都可能在对方做到一半时插进来，这一章防的正是这种时候出的错。
> - **数据竞争（data race）**：两个线程同时去动同一份数据，其中至少有一个在改，又没排好先后。结果是读到写了一半的值、改动丢失，程序还可能当场出事。
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。一个类型把清单上的事做到了，就叫“实现了这个 trait”。
> - **标记 trait（marker trait）**：清单上一项要求都没列，只是给类型盖个章：“我属于这一类”。`Send` 和 `Sync` 都是标记 trait。
> - **自动 trait（auto trait）**：不用你自己写 `impl`，编译器看着结构体的字段，自动替你判断“有没有这个章”的 trait。
> - **`Send`**：一张“可以转交”的标签——把这个值交给另一个线程（工人），是安全的。`!Send` 就是“不是 `Send`”，没有这张标签。
> - **`Sync`**：一张“可以共用”的标签——让几个线程同时拿着它的共享引用，是安全的。`!Sync` 就是“不是 `Sync`”。
> - **审计员（auditor）**：专门检查有没有违规的人。这一章说“编译器是审计员”，意思是：东西能不能在线程之间传递、能不能共用，全由编译器在编译期查。
> - **编译期 / 运行时**：编译期是“做饭前看菜谱”——程序还没跑，编译器正在检查；运行时是“真正开火炒菜”——程序正在跑。
> - **`PhantomData`**：第 9 章用过的幻影字段，一个字节都不占，只是给编译器“看”的一个标记。这一章用它让一个类型主动退出 `Send` 和 `Sync`。

## 问题：多个地方同时访问，却没有安全网

先打个比方。

> **💡 生活比喻**
> 两个工人合用一本登记簿。甲工人每收到一件货，就在下一格记一笔，再把封面上的“已记几件”加 1；乙工人照着“已记几件”这个数，从头一格一格往下核对，核对完把这个数擦成 0。两人各干各的，从不打招呼。于是：乙刚看清“已记 3 件”，甲已经记到了第 4 件；乙还没核对完，甲正好把其中一格改成了新货，乙手里就攥着一条半新半旧的记录。
>
> 对应到程序里：登记簿是共享的传感器缓冲区 `sensor_buf`，“已记几件”是计数 `buf_index`；甲是中断处理函数，乙是主循环里处理数据的函数。不打招呼地同时读写同一份数据，就是**数据竞争**。下面这段 C 语言代码里，编译器看见了也不会拦。

在系统编程里，外设、共享缓冲区、全局状态会被好几个地方同时访问：主循环、中断处理函数、DMA 回调，还有工作线程。用 C 语言来写，编译器一点都不会拦：

> **📖 名词解释**
> - **系统编程（systems programming）**：写那些贴近硬件的程序，也就是直接跟设备、内存、操作系统打交道的程序。
> - **外设（peripheral）**：接在主芯片外面的设备，比如各种传感器、控制器芯片。
> - **共享缓冲区（shared buffer）**：内存里划出来的一块地方，好几个地方都往里写、从里读。**全局状态（global state）**：整个程序都能看到的变量。
> - **主循环（main loop）**：程序里不停地转圈子的那一段，反复做“读传感器 → 处理 → 再读传感器……”。
> - **中断处理函数（interrupt handler）**：也叫 ISR（Interrupt Service Routine，中断服务程序）。硬件一有动静（比如传感器有了新读数），就打断程序手头的活，先来运行这一段函数；运行完，再回去接着干。代码里的 `SENSOR_IRQHandler` 就是传感器中断的处理函数。
> - **回调（callback）**：先把“到时候这样通知我”交代下去；时候到了，对方照着做。DMA 回调，就是 DMA 传输做完后回头来调用的那段函数。
> - **工作线程（worker thread）**：专门派出去干活的一个线程（工人）。
> - **C 语言**：另一种编程语言，比 Rust 出现得早，很多和硬件打交道的代码都用它写。

```c
/* 传感器共享缓冲区 —— 主循环和 ISR 都会访问它 */
volatile uint32_t sensor_buf[64];
volatile uint32_t buf_index = 0;

void SENSOR_IRQHandler(void) {
    sensor_buf[buf_index++] = read_sensor();  /* 竞态：buf_index 又读又写 */
}

void process_sensors(void) {
    for (uint32_t i = 0; i < buf_index; i++) {  /* buf_index 在循环中途变了 */
        process(sensor_buf[i]);                   /* 数据还没读完就被覆盖 */
    }
    buf_index = 0;                                /* ISR 就在这几行之间插进来 */
}
```

这段代码做了什么：`sensor_buf` 是装 64 个读数的缓冲区，`buf_index` 记着“已经装了几个”。中断处理函数每被调用一次，就往缓冲区里写一个新读数，并把 `buf_index` 加 1。`process_sensors` 从头到尾把读数挨个处理一遍，最后把 `buf_index` 清零。两段代码各干各的，谁也不知道对方此刻做到了哪一步，所以注释里说的那几种问题都可能发生。

> **📖 名词解释**
> - **`uint32_t`、`uint32_t sensor_buf[64]`**：`uint32_t` 是 C 语言里 32 位的无符号整数（只能是非负数），占 4 个字节；`sensor_buf[64]` 是能装 64 个这种整数的数组。
> - **`volatile`**：叮嘱编译器：“这块数据随时可能被别处改动，每次都要老老实实重新读写，不许拿上次的结果凑数。”
> - **`buf_index++`**：先用 `buf_index` 现在的值，再把它加 1。
> - **`read_sensor()`、`process(...)`**：读一次传感器；处理一个读数。
> - **竞态（race）**：两件事同时发生，先后顺序说不准，结果可能出错。数据竞争是竞态里最典型的一种。

`volatile` 这个关键字能阻止编译器把那些读操作优化掉，可是对数据竞争，它**什么也做不了**。两个地方可以同时读写 `buf_index`，结果是读到写了一半的值、改动丢失，或者写出缓冲区的边界。`pthread_mutex_t` 也有一模一样的问题——你忘了加锁，编译器照样痛痛快快地放过：

> **📖 名词解释**
> - **读到一半的值（torn values）**：一个值写到一半，就被别人读走了，读到的是“半新半旧”的数。
> - **改动丢失（lost updates）**：两个人各改了一次，其中一个人的改动被另一个人的覆盖掉，最后只算改了一次。
> - **缓冲区越界（buffer overrun）**：读或写的时候跑出了缓冲区的边界，碰到了旁边的数据。
> - **`pthread_mutex_t`、`pthread_mutex_lock(&lock)`**：C 语言里管多线程的一组函数都叫 `pthread`。`pthread_mutex_t` 是“一把锁”这种类型，`pthread_mutex_t lock;` 是定义了一把叫 `lock` 的锁；`pthread_mutex_lock(&lock)` 是给它上锁。上了锁，同一时刻就只有一个线程能进到受保护的那段代码。

```c
pthread_mutex_t lock;
int shared_counter;

void increment(void) {
    shared_counter++;  /* 糟了 —— 忘了调用 pthread_mutex_lock(&lock) */
}
```

**每一个并发 bug 都要等到运行时才被发现**——而且往往是在系统负担很重的时候、在正式上线的产品里冒出来，还时有时无。

> **📖 名词解释**
> - **负载（load）**：系统正忙着处理的任务有多少。“在负载下”就是系统很忙的时候。
> - **生产环境（production）**：正式上线、真实用户正在用的环境。
> - **时有时无（intermittently）**：不是每次都出现，有时好好的，有时出错，所以很难抓到。

## `Send` 和 `Sync` 到底证明了什么

先打个比方。

> **💡 生活比喻**
> 车间里的东西能不能给工人用，要看两件事。第一，**能不能转交**：一把普通的螺丝刀，甲工人用完了整把递给乙工人，没问题。第二，**能不能摆在公共台面上共用**：一本只许翻看的操作手册摊在公共台子上，几个工人同时翻，没问题；可要是一本谁都会往上涂改的草稿本，几个工人同时翻、同时改，看到的就乱了。
>
> 更要紧的是，贴“可转交”“可共用”这两种标签的，不是工人自己，而是车间的检查员。他也不拆开东西细看，只做一件事：看它由哪些零件组成。所有零件都能转交，整件东西就能转交；只要有一个零件不能，整件都不能。“可共用”也一样。
>
> 对应到程序里：工人是线程；东西是一个值、一种类型；“转交”是把值整个交给另一个线程，这就是 `Send`；“摆在公共台面上共用”是几个线程同时拿着它的共享引用，这就是 `Sync`；零件是结构体的字段；检查员是编译器。那本会乱的草稿本，就是后面要讲的 `Cell<T>`、`RefCell<T>`。

Rust 定义了两个标记 trait，由编译器自动推导：

| trait | 它证明了什么 | 大白话 |
|-------|-------|-------------------|
| `Send` | 类型为 `T` 的一个值可以安全地**移动**到另一个线程 | “这个东西可以跨过线程的边界” |
| `Sync` | 指向它的**共享引用** `&T` 可以被多个线程安全地使用 | “这个东西可以被多个线程同时读” |

> **📖 名词解释**
> - **证明（proof）**：这一章说的“证明”，不是人写出来的论证，而是“编译器检查过了”：只要程序编译通过，这句话就一定成立。
> - **结构体（struct）和字段（field）**：结构体是把几个数据打包在一起的一种类型；打包进去的每一个数据叫一个字段。
> - **移动（move）**：把一个值整个交给别人。交出去以后，原来的主人就不能再用它了（这是所有权的规定）。
> - **共享引用（shared reference，`&T`）**：借来只读的引用。很多人可以同时只读借用同一个值。
> - **线程边界（thread boundary）**：从一个线程到另一个线程之间那条看不见的线。“跨过线程边界”就是把值从一个线程交到另一个线程手里。
> - **推导（derive）**：不用你写，由编译器自己算出来。

这些是**自动 trait（auto trait）**——编译器把每个字段都查一遍，自己推导出来。一个结构体，所有字段都是 `Send`，它就是 `Send`；所有字段都是 `Sync`，它就是 `Sync`。只要有任何一个字段退出了，整个结构体就跟着退出。不需要写任何标注，也没有运行时开销——这个证明是看结构得出来的。

> **📖 名词解释**
> - **标注（annotation）**：你亲手写在代码里的说明，比如 `impl Send for ...`。自动 trait 用不着写这个。
> - **看结构得出的（structural）**：只看一个类型由哪些字段组成就能得出，不用看程序跑起来会怎样。

下面这张图是**流程图**（flowchart），画的是编译器给一个结构体贴标签的过程。看图的方法：

- 方框是一样东西；带尖角的框是在提问。
- 箭头是“接下来走到哪”，箭头上的字是条件。
- 图是从上往下画的，开头的 `TD` 就是 top-down（从上到下）的意思。

```mermaid
flowchart TD
    STRUCT["你的结构体"]
    INSPECT["编译器逐个检查<br/>每一个字段"]
    ALL_SEND{"所有字段都是<br/>Send 吗？"}
    ALL_SYNC{"所有字段都是<br/>Sync 吗？"}
    SEND_YES["Send ✅<br/><i>可以跨过线程的边界</i>"]
    SEND_NO["!Send ❌<br/><i>只能待在一个线程里</i>"]
    SYNC_YES["Sync ✅<br/><i>可以跨线程共用</i>"]
    SYNC_NO["!Sync ❌<br/><i>不能被多个线程同时引用</i>"]

    STRUCT --> INSPECT
    INSPECT --> ALL_SEND
    INSPECT --> ALL_SYNC
    ALL_SEND -->|是| SEND_YES
    ALL_SEND -->|"有字段是 !Send<br/>（例如 Rc、*const T）"| SEND_NO
    ALL_SYNC -->|是| SYNC_YES
    ALL_SYNC -->|"有字段是 !Sync<br/>（例如 Cell、RefCell）"| SYNC_NO

    style SEND_YES fill:#c8e6c9,color:#000
    style SYNC_YES fill:#c8e6c9,color:#000
    style SEND_NO fill:#ffcdd2,color:#000
    style SYNC_NO fill:#ffcdd2,color:#000
```

把图翻译成大白话：编译器从你的结构体出发，把每个字段查一遍，然后分两路提问。一路问“所有字段都是 `Send` 吗？”——是，就判它 `Send`，可以跨过线程的边界；只要有字段是 `!Send`（比如 `Rc`、`*const T`），就判它 `!Send`，它只能待在一个线程里。另一路问“所有字段都是 `Sync` 吗？”——是，就判它 `Sync`，可以跨线程共用；只要有字段是 `!Sync`（比如 `Cell`、`RefCell`），就判它 `!Sync`，不能让多个线程同时引用它。

> **编译器就是审计员。** 在 C 语言里，关于线程安全的说明只写在注释和头文件文档里——只是建议，从来没人强制执行。在 Rust 里，`Send` 和 `Sync` 是从类型本身的结构推导出来的。只要加进一个 `Cell<f32>` 字段，包含它的结构体就自动变成 `!Sync`。程序员什么都不用做，也不可能忘记。

> **📖 名词解释**
> - **头文件（header）**：C 语言里专门放声明和说明的文件，别的代码可以把它引进来用。
> - **线程安全（thread-safe）**：几个线程同时用它，或者把它交给别的线程，都不会出问题。
> - **`Cell<f32>`**：一个装着小数（`f32`）的 `Cell` 盒子，里面的内容可以偷偷改。

这两个 trait 之间还有一条关键的等式，把它们连在一起：

> **`T` 是 `Sync`，当且仅当 `&T` 是 `Send`。**

“当且仅当”的意思是：两边要么同时成立，要么同时不成立，一个成立必然带着另一个。仔细想想，这是说得通的：如果指向某个类型的共享引用可以安全地送到另一个线程，那么这个类型本身就可以让几个线程同时读。

### 故意“退出”的类型

有些类型是故意设计成 `!Send` 或 `!Sync` 的：

| 类型 | Send | Sync | 原因 |
|------|:----:|:----:|-----|
| `u32`、`String`、`Vec<T>` | ✅ | ✅ | 没有内部可变性，也没有裸指针 |
| `Cell<T>`、`RefCell<T>` | ✅ | ❌ | 有内部可变性，却没有同步 |
| `Rc<T>` | ❌ | ❌ | 引用计数不是原子的 |
| `*const T`、`*mut T` | ❌ | ❌ | 裸指针没有任何安全保证 |
| `Arc<T>`（前提是 `T: Send + Sync`） | ✅ | ✅ | 引用计数是原子的 |
| `Mutex<T>`（前提是 `T: Send`） | ✅ | ✅ | 锁让所有访问排成一队 |

> **📖 名词解释**（上面这张表里的词）
> - **内部可变性（interior mutability）**：别人只是“借来看一看”（拿着共享引用 `&T`），你却能改里面的内容。`Cell<T>`、`RefCell<T>` 就是提供这种本领的盒子。
> - **同步（synchronization）**：让几个线程排好先后、打好招呼的办法，比如加锁。`Cell`、`RefCell` 改内容的时候不做任何同步。
> - **裸指针（raw pointer）**：`*const T`、`*mut T`。它只记着一个内存地址，别的一概不保证：那里到底有没有东西、能活多久、有没有别人也在改，编译器都不知道。`const` 表示只能读，`mut` 表示可以改。
> - **引用计数（reference count）**：`Rc` 和 `Arc` 都是“几个人共用一件东西”的收纳盒，上面记着“现在有几人在用”，最后一个走的人负责关灯（把东西收拾掉）。“几人在用”的那个数，就是引用计数。
> - **原子（atomic）**：一个操作一步到位，中间不会被别的线程插队。`Rc` 记数时**不是**原子的：两个线程同时加 1，数就可能记错，所以 `Rc` 既不能交给别的线程，也不能让几个线程同时用。`Arc` 的引用计数**是**原子的，所以可以——前提是它装的东西 `T` 自己也满足 `Send + Sync`。
> - **`Mutex<T>`**：一间一次只能进一个人的房间：进去拿钥匙（加锁），出来把钥匙还回去（解锁）。它装的东西 `T` 只要满足 `Send`，整个 `Mutex<T>` 就既可转交又可共用。
> - **`T: Send`、`T: Send + Sync`**：读作“`T` 满足 `Send` 这张清单”“`T` 同时满足 `Send` 和 `Sync` 两张清单”。
> - **`u32`、`String`、`Vec<T>`**：一个 32 位的无符号整数；一段文字；一串排好的元素（`T` 是元素的样子）。它们都没有内部可变性，也没有裸指针，所以两个标签都有。

这张表里的每一个 ❌ 都是一条**编译期的不变量**。你不可能一不小心把 `Rc` 送到另一个线程去——编译器会拒绝。

> **📖 名词解释**
> - **不变量（invariant）**：一条“任何时候都必须成立”的规矩。“编译期的不变量”是说，这条规矩由编译器在编译期来守，违反了就编译不过。

## `!Send` 的外设句柄

先打个比方。

> **💡 生活比喻**
> 车间里有一台机器，规定“谁开的机，谁就操作到底”，中途不许把钥匙递给别的工人——别的工人不知道它现在停在哪一步，接手就可能出乱子。这条规矩要是只写在墙上的通知里，总有人没看见；换成“检查员一看钥匙的样式就不放行”，谁也忘不掉。
>
> 对应到程序里：机器是外设（这里是一个 UART），钥匙是句柄 `Uart`。“不许递钥匙”就是 `!Send`；“不许几个工人同时围着它操作”就是 `!Sync`。钥匙里带着裸指针，检查员（编译器）自动就不放行，用不着谁去写通知。

在嵌入式系统里，一个外设的寄存器块住在一个固定的内存地址上，而且只应该从一个执行上下文里去访问它。裸指针天生就是 `!Send` 和 `!Sync` 的，所以只要把一个裸指针包进你的类型，这个类型就自动从这两个 trait 里退出了：

> **📖 名词解释**
> - **嵌入式系统（embedded system）**：藏在设备里面、专门管那台设备的小电脑系统，比如洗衣机、电饭煲里的控制芯片。
> - **寄存器块（register block）**：一台外设的一组寄存器。**寄存器（register）**：硬件设备里一小块存数的格子，程序靠读写它来查看设备、指挥设备。
> - **固定的内存地址**：这些寄存器被安排在内存的某个地址上，读写那个地址就是在读写寄存器。这就叫**内存映射（memory-mapped）**。
> - **执行上下文（execution context）**：程序里各自独立往前跑的一段执行过程，比如一个线程，或者一个中断处理函数。“单个执行上下文”就是“只从一个线程（或只从主循环）访问它”。
> - **句柄（handle）**：拿在手里就能操作某个东西的“凭据”。
> - **天生就是（inherently）**：不是谁另外规定的，而是它本身的性质决定的。

```rust
/// 一个内存映射的 UART 外设的句柄。
/// 里面的裸指针让它自动成为 !Send 和 !Sync。
pub struct Uart {
    regs: *const u32,
}

impl Uart {
    pub fn new(base: usize) -> Self {
        Self { regs: base as *const u32 }
    }

    pub fn write_byte(&self, byte: u8) {
        // 在真正的固件里：unsafe { write_volatile(self.regs.add(DATA_OFFSET), byte as u32) }
        println!("UART TX: {:#04X}", byte);
    }
}

fn main() {
    let uart = Uart::new(0x4000_1000);
    uart.write_byte(b'A');  // ✅ 在创建它的那个线程里用

    // ❌ 编译不过：Uart 是 !Send
    // std::thread::spawn(move || {
    //     uart.write_byte(b'B');
    // });
}
```

要是把注释掉的 `thread::spawn` 放开，编译器会报：

```text
error[E0277]: `*const u32` cannot be sent between threads safely
   |
   |     std::thread::spawn(move || {
   |     ^^^^^^^^^^^^^^^^^^ within `Uart`, the trait `Send` is not
   |                        implemented for `*const u32`
```

用中文说一下这条报错：`*const u32` 不能安全地在线程之间传递。`^^^^` 指着 `std::thread::spawn` 那一行，说问题出在 `Uart` 里面——`Uart` 带着一个 `*const u32`，而 `Send` 这个 trait 没有为 `*const u32` 实现。`E0277` 是这类错误的编号。

> **📖 名词解释**
> - **`std::thread::spawn`**：“再叫一个工人来，让他自己去干”。它收一个闭包，交给新线程去运行。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。`move || { ... }` 里的 `move` 表示：让它把用到的变量一起带走。
> - **UART**：一种最简单的硬件接口，一次一位地收发字节，常用来打印调试信息、和别的芯片说话。
> - **`regs: *const u32`**：一个字段，装着一个裸指针，指向一个 `u32`，只许读。
> - **`usize`**：整数类型，宽度跟电脑而定，常用来装地址。`0x4000_1000` 是一个十六进制写法（逢 16 进一）的地址，数字中间的下划线只是为了方便看。
> - **`base as *const u32`**：把整数 `base` 当成一个地址，转成裸指针。
> - **`write_volatile(...)`**：往一个地址写一个值，并叮嘱编译器老老实实写（和 C 语言的 `volatile` 是一个意思）。
> - **`b'A'`、`b'B'`**：把字符 `A`、`B` 当成一个字节的写法。
> - **`println!("UART TX: {:#04X}", byte)`**：把 `byte` 打印成十六进制，格式是前面带 `0x`、补零凑够 4 个字符、字母用大写。`TX` 是“发送”的意思。

**没有裸指针？那就用 `PhantomData`。** 有时候，一个类型里没有裸指针，可它还是应该只待在一个线程里——比如一个文件描述符的编号，或者从 C 语言写的库那里拿来的一个句柄：

```rust
use std::marker::PhantomData;

/// 一个从 C 语言库里拿来的不透明句柄。PhantomData<*const ()> 让它
/// 是 !Send + !Sync 的，尽管里面的 fd 只是一个普通的整数。
pub struct LibHandle {
    fd: i32,
    _not_send: PhantomData<*const ()>,
}

impl LibHandle {
    pub fn open(path: &str) -> Self {
        let _ = path;
        Self { fd: 42, _not_send: PhantomData }
    }

    pub fn fd(&self) -> i32 { self.fd }
}

fn main() {
    let handle = LibHandle::open("/dev/sensor0");
    println!("fd = {}", handle.fd());

    // ❌ 编译不过：LibHandle 是 !Send
    // std::thread::spawn(move || { let _ = handle.fd(); });
}
```

> **📖 名词解释**
> - **不透明（opaque）**：你只管拿着这个凭据去用；它里面是什么、怎么实现的，不告诉你，你也不用管。
> - **文件描述符（file descriptor，简称 fd）**：操作系统发给程序的一个整数，代表“你打开着的这个文件（或设备）”。这里用一个普通的 `i32` 整数存着，编号 `42` 是随手填的。
> - **`/dev/sensor0`**：Linux 系统里，传感器设备对应的一个“文件”的名字。
> - **`let _ = path;`**：意思是“`path` 我收到了，但暂时不用”，免得编译器提醒“有东西没用到”。
> - **`PhantomData<*const ()>`**：第 9 章讲过的幻影字段，这个字段一个字节都不占。尖括号里填的是 `*const ()`——一个指向 `()` 的裸指针。`()` 是“什么都不装”的类型，所以这个指针只是个标记，并不真的指着什么。编译器一看到字段里有裸指针，就把整个结构体判成 `!Send + !Sync`，哪怕里面真正的数据只是一个普通整数。

这相当于把 C 语言里的那句话——“请你自己去读文档，文档里写了这个句柄不是线程安全的”——搬到了编译期。在 Rust 里，这件事由编译器来强制执行。

## `Mutex` 把 `!Sync` 变成 `Sync`

先打个比方。

> **💡 生活比喻**
> 还是那本谁都会涂改的草稿本。它不能摆上公共台面，可大家确实都要用，怎么办？把它锁进一间小屋：一次只能进一个人，进去要拿钥匙，出来要把钥匙还回去。检查员一看“草稿本锁在小屋里”，就给这间小屋贴上“可以共用”的标签——因为每个人要看草稿本，都只能先拿钥匙进去，不可能两个人同时在屋里改。
>
> 对应到程序里：草稿本是 `!Sync` 的 `SensorCache`（它里面用了 `Cell`）；小屋是 `Mutex`；拿钥匙是 `Mutex::lock()`；贴标签的是编译器，它从结构上认得“锁在小屋里”这件事。

`Cell<T>` 和 `RefCell<T>` 提供内部可变性，却没有任何同步——所以它们是 `!Sync`。可有时候，你确实需要让几个线程共用一份可以改的数据。`Mutex<T>` 补上了缺的那份同步，编译器也认得出这一点：

> **如果 `T: Send`，那么 `Mutex<T>: Send + Sync`。**

锁让所有访问排成一队，一次只来一个，于是里面那个 `!Sync` 的类型也能安全地共用了。编译器是从结构上证明这一点的——运行时不需要再检查“程序员有没有记得加锁”：

```rust
use std::sync::{Arc, Mutex};
use std::cell::Cell;

/// 一个用 Cell 做到内部可变性的传感器缓存。
/// Cell<u32> 是 !Sync 的 —— 没法直接跨线程共用。
struct SensorCache {
    last_reading: Cell<u32>,
    reading_count: Cell<u32>,
}

fn main() {
    // Mutex 让 SensorCache 可以安全共用 —— 编译器证明了这一点
    let cache = Arc::new(Mutex::new(SensorCache {
        last_reading: Cell::new(0),
        reading_count: Cell::new(0),
    }));

    let handles: Vec<_> = (0..4).map(|i| {
        let c = Arc::clone(&cache);
        std::thread::spawn(move || {
            let guard = c.lock().unwrap();  // 访问之前必须先加锁
            guard.last_reading.set(i * 10);
            guard.reading_count.set(guard.reading_count.get() + 1);
        })
    }).collect();

    for h in handles { h.join().unwrap(); }

    let guard = cache.lock().unwrap();
    println!("Last reading: {}", guard.last_reading.get());
    println!("Total reads:  {}", guard.reading_count.get());
}
```

> **📖 名词解释**
> - **`use std::sync::{Arc, Mutex};`**：从标准库里把 `Arc` 和 `Mutex` 拿过来用。`sync` 是标准库里专门放多线程工具的小抽屉；`std::cell` 里放着 `Cell`。
> - **`SensorCache`（传感器缓存）**：记着上一次的读数（`last_reading`）和读过的次数（`reading_count`）。
> - **`Arc` 和 `Arc::clone`**：`Arc` 是“几个人共用一件东西”的收纳盒。`Arc::clone(&cache)` 只是多记一个“有人在用”，不复制东西本身。4 个线程每人都记上一笔，所以要用 `Arc` 把 `Mutex` 包起来。
> - **`Mutex::lock()` 和 `.unwrap()`**：`lock()` 是“拿钥匙进屋”。它交回来的结果装在 `Result` 盒子里：成功是 `Ok(守卫)`，失败是 `Err`。`unwrap()` 的意思是“打开盒子取值；要是里面是失败，程序就当场停下报错”。
> - **`MutexGuard`（守卫）**：`lock()` 成功后交回来的值，相当于“你正在屋里”的凭证。拿着它，就能访问里面的数据；它一被丢掉，钥匙自动还回去。代码里的 `guard` 就是它。
> - **`Cell::new(0)`、`.set(...)`、`.get()`**：`Cell` 是一个“可以偷偷改”的盒子：`.get()` 取出里面的数，`.set(...)` 改成新的数。
> - **`(0..4).map(|i| { ... }).collect()`**：把 0、1、2、3 这四个数挨个交给后面那个闭包；闭包每收一个数，就开一个线程，并交回一张“工牌”；最后 `.collect()` 把 4 张工牌收进一个 `Vec`（一串排好的元素）。
> - **`JoinHandle` 和 `join()`**：开线程时交回来的那张“工牌”。`h.join()` 的意思是“站在这儿等这个工人干完”。
> - **`Deref`**：一张“自动转交”的清单。一个类型实现了 `Deref`，你就能透过它直接用到它里面装的东西，好像它就是那个东西一样。所以 `guard.last_reading` 访问的，其实是小屋里 `SensorCache` 的字段。

对比一下 C 语言的版本：`pthread_mutex_lock` 是一次运行时的调用，程序员可能忘记写。在这里，类型系统让你不经过 `Mutex` 就根本碰不到 `SensorCache`。这个证明是看结构得出的——唯一的运行时开销，就是锁本身。

> **`Mutex` 不只是做了同步，它还证明了同步。** `Mutex::lock()` 交回来一个 `MutexGuard`，它通过 `Deref` 可以当成 `&T` 来用。不经过锁，就没有任何办法拿到指向里面数据的引用。这样的接口设计，让“忘记加锁”在结构上根本写不出来。

## 函数的约束就是定理

`std::thread::spawn` 的签名是这样的：

```rust,ignore
pub fn spawn<F, T>(f: F) -> JoinHandle<T>
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
```

> **📖 名词解释**（上面这段签名）
> - **签名（signature）**：一个函数对外的声明。它规定了函数叫什么、收什么、交回什么。
> - **`spawn<F, T>(f: F) -> JoinHandle<T>`**：`F` 和 `T` 是两个“空格”（类型参数）：`F` 是交进来的闭包的类型，`T` 是闭包交回来的结果的类型。`spawn` 交回一张 `JoinHandle<T>`，拿着它能等新线程干完，并取回那个 `T` 类型的结果。
> - **`where`**：下面几行是对空格提出的要求，叫**约束（bound）**。
> - **`F: FnOnce() -> T + Send + 'static`**：对闭包的三条要求。`FnOnce() -> T`：它是一个能调用一次的闭包，调用完交回一个 `T`。`Send`：它能安全地交给另一个线程。`'static`：它不借用任何“活得比它短”的东西。
> - **`'static`**：一个生命周期标记，在这里的意思是：闭包用到的变量，要么是整个程序运行期间都在的，要么被它整个带走（`move`）了。这样它到了新线程手里，也不会指着一件早就被扔掉的东西。
> - **`T: Send + 'static`**：交回来的结果也要能跨线程，也不能借用短命的东西。

`Send + 'static` 这个约束不只是实现上的一个细节——它是一条**定理**：

> “交给 `spawn` 的任何闭包和返回值，都在编译期被证明可以安全地放到另一个线程上运行，不会带着悬垂引用。”

> **📖 名词解释**
> - **实现细节（implementation detail）**：函数内部怎么做的事，外面用不着关心。
> - **定理（theorem）**：数学里“已经被证明一定成立的结论”。这里的意思是：只要程序编译通过了，这句话就一定成立。
> - **悬垂引用（dangling reference）**：还指着某个东西的引用，可那个东西已经被扔掉了。

你可以把同样的写法用到自己的接口上：

```rust
use std::sync::mpsc;

/// 在后台线程上运行一个任务，并交回它的结果。
/// 这些约束证明了：闭包和它的结果都是线程安全的。
fn run_on_background<F, T>(task: F) -> T
where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
{
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(task());
    });
    rx.recv().expect("background task panicked")
}

fn main() {
    // ✅ u32 是 Send 的，闭包也没有捕获任何不是 Send 的东西
    let result = run_on_background(|| 6 * 7);
    println!("Result: {result}");

    // ✅ String 是 Send 的
    let greeting = run_on_background(|| String::from("hello from background"));
    println!("{greeting}");

    // ❌ 编译不过：Rc 是 !Send
    // use std::rc::Rc;
    // let data = Rc::new(42);
    // run_on_background(move || *data);
}
```

> **📖 名词解释**
> - **API（接口）**：别人调用你的代码时能看到、能用上的那部分，比如函数名、参数、返回值。
> - **后台线程（background thread）**：在幕后干活的线程，主线程不用站在原地等它。
> - **`mpsc::channel`、`tx`、`rx`**：一条“快递传送带”式的通道（channel）：一头送，一头收。`tx` 是发送端，`rx` 是接收端；`mpsc` 是“多个发送、一个接收”的缩写。
> - **`tx.send(task())`、`rx.recv()`**：把任务的结果放上传送带；从传送带上取下来。`.expect("background task panicked")` 和 `unwrap()` 差不多，区别是失败时把括号里这句话当报错信息显示出来。
> - **`|| 6 * 7`、`move || *data`**：两个闭包。前一个不记住任何外面的变量，算出 42；后一个用 `move` 带走了外面的 `data`，再取出它指向的值（`*data`）。

把 `Rc` 那个例子的注释去掉，会得到一条说得很准确的报错：

```text
error[E0277]: `Rc<i32>` cannot be sent between threads safely
   --> src/main.rs
    |
    |     run_on_background(move || *data);
    |     ^^^^^^^^^^^^^^^^^^ `Rc<i32>` cannot be sent between threads safely
    |
note: required by a bound in `run_on_background`
    |
    |     F: FnOnce() -> T + Send + 'static,
    |                        ^^^^ required by this bound
```

用中文说一下这条报错：`Rc<i32>` 不能安全地在线程之间传递。下面还多了一段 `note`（提示）：这是 `run_on_background` 里的一条约束要求的——`^^^^` 正指着 `F: FnOnce() -> T + Send + 'static,` 这一行里的 `Send`。

编译器一路追到到底是哪一条约束被违反了——还告诉程序员*为什么*。对比一下 C 语言的 `pthread_create`：

```c
int pthread_create(pthread_t *thread, const pthread_attr_t *attr,
                   void *(*start_routine)(void *), void *arg);
```

> **📖 名词解释**
> - **`pthread_create`**：C 语言里“再叫一个工人来”的函数。`pthread_t *thread`：交回新线程的编号；`const pthread_attr_t *attr`：新线程的属性；`void *(*start_routine)(void *)`：新线程要执行的函数；`void *arg`：交给这个函数的参数。
> - **`void *`**：“随便什么东西的地址”。编译器不知道、也不检查它指的是什么。

`void *arg` 什么都收——线程安全的也收，不安全的也收。C 编译器分不清“一个不做原子操作的引用计数”和“一个普通的整数”。Rust 的 trait 约束则在类型层面就把这个区别做了出来。

## 什么时候该用 `Send` / `Sync` 证明

| 场景 | 做法 |
|----------|----------|
| 外设句柄里包着一个裸指针 | 自动就是 `!Send + !Sync`——什么都不用做 |
| 从 C 语言库拿来的句柄（整数 fd / 句柄） | 加一个 `PhantomData<*const ()>`，得到 `!Send + !Sync` |
| 放在锁后面的共享配置 | `Arc<Mutex<T>>`——编译器证明访问是安全的 |
| 跨线程传消息 | `mpsc::channel`——`Send` 约束自动强制执行 |
| 任务派发器或线程池接口 | 在签名里要求 `F: Send + 'static` |
| 只有一个线程能用的资源（比如 GPU 上下文） | 用 `PhantomData<*const ()>` 防止共用 |
| 类型应该是 `Send` 的，却含有一个裸指针 | 写 `unsafe impl Send`，并把为什么安全写进文档 |

> **📖 名词解释**（上面这张表里的词）
> - **消息传递（message passing）**：线程之间不共用数据，而是像递纸条一样把数据送过去。`mpsc::channel` 就是一条“快递传送带”：一头送，一头收。
> - **任务派发器（task spawner）**：把任务交给线程去跑的那部分代码，`std::thread::spawn` 就是一个最简单的派发器。**线程池（thread pool）**：一群事先叫好、等着接活的线程（工人）。给派发器或线程池写接口时，在签名里要求 `F: Send + 'static`，调用的人就被迫交出一个线程安全的闭包。
> - **GPU 上下文（context）**：GPU 是显卡里的处理器；它的上下文是使用它之前必须先准备好的一套状态，通常只让一个线程去碰。
> - **`unsafe impl Send`**：由你亲口向编译器担保“这个类型可以放心地交给别的线程”。这是拆掉安全护栏的一小块地方：编译器不再替你把关，出了问题你自己负责，所以必须同时写清楚为什么安全（留下有文档的安全理由）。

### 开销小结

| 项目 | 运行时开销 |
|------|:------:|
| `Send` / `Sync` 的自动推导 | 只在编译期——0 字节 |
| `PhantomData<*const ()>` 字段 | 大小为零——被优化掉 |
| 强制执行 `!Send` / `!Sync` | 只在编译期——没有运行时检查 |
| `F: Send + 'static` 函数约束 | 单态化——静态分发，不用装箱 |
| `Mutex<T>` 的锁 | 运行时的锁（要共用又能改，就少不了它） |
| `Arc<T>` 的引用计数 | 原子地加 1 / 减 1（要共用所有权，就少不了它） |

> **📖 名词解释**（上面这张表里的词）
> - **自动推导（auto-derivation）**：前面说过，编译器自己看字段算出来，不用你写。
> - **大小为零（zero-sized）**：占 0 个字节。这样的字段编译时会被整个拿掉（优化掉），程序里找不到它。
> - **强制执行（enforcement）**：规矩真正有人守，违反了就拦下来。`!Send` / `!Sync` 的强制执行全在编译期完成，程序运行时不用再检查一遍。
> - **单态化（monomorphisation）**：编译的时候，编译器为每一种填进来的具体类型各抄一份专用代码。得到的就是**静态分发（static dispatch）**：该调用哪一段代码，在编译时就定下来了，运行时不用再临时去找。
> - **装箱（boxing）**：把值打包放进一个“箱子”（存到堆上，用指针指着），传来传去的只是地址，会多一步开销。这里用不着。
> - **所有权（ownership）**：每个值都有唯一的主人；主人把它交出去（move）以后，自己就不能再用了。

前四行是**零成本**的——它们只存在于类型系统里，编译完就消失了。`Mutex` 和 `Arc` 带着躲不掉的运行时开销，可这些开销是任何一个正确的并发程序都必须付出的*最小*代价——Rust 只是确保你确实付了。

## 练习：DMA 传输守卫

> **📖 名词解释**
> - **DMA**：直接内存访问（Direct Memory Access）。让设备不经过 CPU，直接往内存里写数据，或者直接从内存里读数据。**DMA 控制器**：专门干这件事的硬件。**DMA 通道**：它能同时管的几路传输，各算一个通道。
> - **物理地址（physical address）**：内存硬件上真实的地址。**内存总线（memory bus）**：CPU 核心和内存之间传数据的通道。
> - **正在进行中（in flight）**：传输已经启动、还没做完的这段时间。
> - **守卫（guard）**：在这段时间里替你“看管”缓冲区的那个值。它存在一天，就说明传输还没完。
> - **用掉（consume）**：方法收的是 `self`，而不是 `&self`。调用它，守卫本身就被交出去了，之后再也没法用它。

请设计一个 `DmaTransfer<T>`，在 DMA 传输还在进行的时候，由它保管一块缓冲区。要求：

1. `DmaTransfer` 必须是 `!Send` 的——DMA 控制器用的是物理地址，而这个地址和当前这个 CPU 核心的内存总线绑在一起
2. `DmaTransfer` 必须是 `!Sync` 的——DMA 正在写的时候，如果有别的读同时进行，读到的就是写了一半的坏数据
3. 提供一个 `wait()` 方法，它**用掉**这个守卫，把缓冲区交回来——用所有权来证明传输已经完成
4. 缓冲区的类型 `T` 必须实现一个叫 `DmaSafe` 的标记 trait

先自己动手写一写，再展开看答案。

<details>
<summary>参考答案</summary>

```rust
use std::marker::PhantomData;

/// 一张标记 trait：实现了它的类型才能拿来当 DMA 缓冲区。
/// 在真正的固件里：类型必须是 repr(C)，而且不能有填充。
trait DmaSafe {}

impl DmaSafe for [u8; 64] {}
impl DmaSafe for [u8; 256] {}

/// 一个守卫，代表一次正在进行中的 DMA 传输。
/// !Send + !Sync：不能送到别的线程，也不能共用。
pub struct DmaTransfer<T: DmaSafe> {
    buffer: T,
    channel: u8,
    _no_send_sync: PhantomData<*const ()>,
}

impl<T: DmaSafe> DmaTransfer<T> {
    /// 启动一次 DMA 传输。缓冲区被收走了——别人再也碰不到它。
    pub fn start(buffer: T, channel: u8) -> Self {
        // 在真正的固件里：配置 DMA 通道，设置源地址和目标地址，启动传输
        println!("DMA channel {} started", channel);
        Self {
            buffer,
            channel,
            _no_send_sync: PhantomData,
        }
    }

    /// 等传输完成，把缓冲区交回来。
    /// 用掉 self——调用之后，这个守卫就不存在了。
    pub fn wait(self) -> T {
        // 在真正的固件里：反复查 DMA 状态寄存器，直到传输完成
        println!("DMA channel {} complete", self.channel);
        self.buffer
    }
}

fn main() {
    let buf = [0u8; 64];

    // 启动传输——buf 被移交给守卫了
    let transfer = DmaTransfer::start(buf, 2);

    // ❌ buf 已经不能再用了——所有权防止了“DMA 还在传的时候就用它”
    // println!("{:?}", buf);

    // ❌ 编译不过：DmaTransfer 是 !Send
    // std::thread::spawn(move || { transfer.wait(); });

    // ✅ 在原来的线程里等，把缓冲区拿回来
    let buf = transfer.wait();
    println!("Buffer recovered: {} bytes", buf.len());
}
```

</details>

> **📖 名词解释**（参考答案里的写法）
> - **`repr(C)`、填充（padding）**：`repr(C)` 是一种排列方式的规定：结构体的字段照 C 语言的习惯一个接一个排。填充是为了对齐，在字段之间多出来的空字节。
> - **`impl DmaSafe for [u8; 64] {}`**：给“64 个字节的数组”这种类型盖上 `DmaSafe` 的章；下一行给 256 个字节的数组也盖上。`[0u8; 64]` 是一个装 64 个字节、每个都是 0 的数组。
> - **`wait(self)`**：收的是 `self`，所以调用一次，守卫就用掉了。
> - **`println!("{:?}", buf)`**：把 `buf` 按调试格式打印出来。`buf.len()` 是缓冲区有多少个字节。

答案的思路：`DmaTransfer<T>` 真正存数据的只有 `buffer`（缓冲区）和 `channel`（通道号）。第三个字段 `_no_send_sync: PhantomData<*const ()>` 什么都不存，只是带上一个裸指针标记，让整个类型自动变成 `!Send + !Sync`，题目要求的头两条就满足了。`start()` 把缓冲区收进来；`wait(self)` 把守卫用掉，交回缓冲区——这正是第三条。所以 `main` 里：`buf` 交给 `start` 以后就不能再用了（所有权管着）；想把 `transfer` 送进 `thread::spawn`，编译不过（`!Send`）；只能在原来的线程里调用 `wait()`，把缓冲区拿回来。

下面这张流程图把这一章的内容归了类。看图的方法：三个带标题的大框各是一组——上面一组是“编译期自动推导出的证明”，中间一组是“类型的分类”，下面一组是“运行时”。箭头是“接下来走到哪”：

```mermaid
flowchart TB
    subgraph compiler["编译期——自动推导出来的证明"]
        direction TB
        SEND["Send<br/>✅ 可以安全地跨线程移动"]
        SYNC["Sync<br/>✅ 可以安全地共用引用"]
        NOTSEND["!Send<br/>❌ 只能待在一个线程里"]
        NOTSYNC["!Sync<br/>❌ 不能并发共用"]
    end

    subgraph types["类型的分类"]
        direction TB
        PLAIN["基本类型、String、Vec<br/>Send + Sync"]
        CELL["Cell、RefCell<br/>Send + !Sync"]
        RC["Rc、裸指针<br/>!Send + !Sync"]
        MUTEX["Mutex&lt;T&gt;<br/>把 Sync 补回来"]
        ARC["Arc&lt;T&gt;<br/>共用所有权 + Send"]
    end

    subgraph runtime["运行时"]
        SAFE["线程安全的访问<br/>没有数据竞争<br/>没有忘掉的锁"]
    end

    SEND --> PLAIN
    NOTSYNC --> CELL
    NOTSEND --> RC
    CELL --> MUTEX --> SAFE
    RC --> ARC --> SAFE
    PLAIN --> SAFE

    style SEND fill:#c8e6c9,color:#000
    style SYNC fill:#c8e6c9,color:#000
    style NOTSEND fill:#ffcdd2,color:#000
    style NOTSYNC fill:#ffcdd2,color:#000
    style PLAIN fill:#c8e6c9,color:#000
    style CELL fill:#fff3e0,color:#000
    style RC fill:#ffcdd2,color:#000
    style MUTEX fill:#e1f5fe,color:#000
    style ARC fill:#e1f5fe,color:#000
    style SAFE fill:#c8e6c9,color:#000
```

把图翻译成大白话：`Send` 和 `Sync` 这两张标签，是编译期自动推导出来的。中间一组把类型分了五类：`Send` 连着基本类型、`String`、`Vec`，它们两个标签都有；`!Sync` 连着 `Cell`、`RefCell`，可转交但不可共用；`!Send` 连着 `Rc` 和裸指针，两个都不行。再看箭头通向哪里：`Cell`、`RefCell` 要先套上 `Mutex` 才通向安全；`Rc`、裸指针要先换成 `Arc` 才通向安全；基本类型直接通向安全。安全，就是运行时的访问线程安全、没有数据竞争、没有忘掉的锁。

## 关键要点

1. **`Send` 和 `Sync` 是关于并发安全的编译期证明**——编译器逐个检查每个字段，从结构上把它们推导出来。不用标注，没有运行时开销，也不用你主动开启。

2. **裸指针会自动退出**——任何含有 `*const T` 或 `*mut T` 的类型都会变成 `!Send + !Sync`。这样一来，外设句柄天生就只能待在一个线程里。

3. **`PhantomData<*const ()>` 是明写着退出**——如果一个类型里没有裸指针，却仍然应该只待在一个线程里（C 语言库的句柄、GPU 上下文），加一个幻影字段就够了。

4. **`Mutex<T>` 带着证明把 `Sync` 补了回来**——编译器从结构上证明所有访问都经过锁。和 C 语言的 `pthread_mutex_t` 不一样，你不可能忘记加锁。

5. **函数的约束就是定理**——派发器签名里的 `F: Send + 'static` 是一项编译期的证明义务：每一处调用，都得证明自己的闭包是线程安全的。对比 C 语言的 `void *arg`，它什么都收。

6. **这个模式和其余所有保证正确性的技巧是互补的**——类型状态证明协议的先后顺序，幻影类型证明权限，`const fn` 证明关于值的不变量，`Send`/`Sync` 证明并发安全。合在一起，它们盖住了正确性的全部方面。

> **📖 名词解释**（关键要点里的词）
> - **证明义务（proof obligation）**：调用之前必须先履行的“举证责任”。写函数的人相当于在门口立了一块牌子：“想进来，先出示证明。”拿得出证明，调用才被允许。
> - **类型状态、幻影类型、`const fn`**：前面学过的三种技巧，分别在第 5 章、第 9 章、第 15 章讲。
