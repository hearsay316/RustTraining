## 不安全的 Rust 与 WebAssembly

> **你将学到什么：** `unsafe` 关掉了什么、没关掉什么；需要它的四种操作——解引用一个原生指针、调用 `unsafe` 函数、读写可变的静态变量、读取联合体（`union`）的字段；怎样把 unsafe 代码藏到一个安全函数后面；怎样用 `wasm-pack` 和 `#[wasm_bindgen]` 把 Rust 构建成 WebAssembly，并在浏览器里和 Node 里用 JavaScript 调用它。
>
> **难度：** 🔴 高级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **`unsafe`**：拆掉安全护栏的一小块地方。平时 Rust 的编译器会在程序运行之前替你把关；写上 `unsafe`，等于告诉编译器：“这一块我自己检查过了，你不用管。”在那里出了问题，你自己负责。
> - **编译器（compiler）**：把你写的代码翻译成计算机能执行的指令的程序。Rust 的编译器很严格，翻译之前会先检查代码有没有违反规则。
> - **原生指针（raw pointer）**：只记着“东西放在内存的哪个位置”的一个地址。编译器不替它做安全检查。有的资料把它叫作“裸指针”。
> - **解引用（dereference）**：顺着引用或者指针找到背后的那个值，写成 `*`。
> - **静态变量（static）**：整个程序都能看到的变量，从程序开始运行到结束一直存在。
> - **联合体（`union`）**：Rust 里的一种自定义类型，几个字段共用同一块地方。
> - **WebAssembly**：一种给编译好的程序用的格式，浏览器和 Node.js 都能运行它。
> - **`wasm-pack`**：一个构建工具，把 Rust 代码编译成 WebAssembly，再配上一份让 JavaScript 调用它的代码。
> - **`#[wasm_bindgen]`**：一个宏（会写代码的代码），标在函数上面，把这个函数交给 JavaScript 去调用。

这一章分成两半。前一半讲 `unsafe`。它是一个关键字，用来对 Rust 编译器说：“这一块我自己检查过了，你不用再检查。”你自己很少会写它，但读别人的代码时会遇到，所以得知道它到底承诺了什么。后一半讲 WebAssembly：把你的 Rust 代码编译成另一种格式——代码本身不改，只是把它翻译成浏览器和 Node 都能运行的那种写法。这样，网页里特别慢的那一块可以交给 Rust，网页其余的部分照样用 JavaScript 写。

### `unsafe` 关掉了什么，没关掉什么

JavaScript 程序运行的时候，引擎（负责运行 JavaScript 代码的那个程序）一直在旁边守着：读 `undefined`（一个表示“这里没有值”的值）的属性会抛出异常；你写的任何一行代码，都碰不到内存本身（内存是程序运行时存放数据的地方）。Rust 把大多数检查挪到了编译期，也就是程序还没开始跑的时候，像做饭之前先对照菜谱检查一遍材料。只有少数几件事，编译器根本没法检查，因为它们安不安全，取决于编译器看不见的东西：比如一块内存里的值还在不在，别的线程（第 13 章讲的“工人”）此刻在做什么。这几件事，Rust 只允许写在 `unsafe` 里面。

TypeScript（给 JavaScript 加上类型标注的一种写法）里最接近的东西是类型断言（type assertion），比如 `JSON.parse(text) as User`：把一段文字按 JSON 格式读出来以后，硬说它是一个 `User`。你让编译器相信你，它就不检查了。`unsafe` 是一个更重的承诺，因为事后没有任何人检查它。它不会关掉类型检查，也不会关掉借用检查器（第 7 章讲的、检查借用规则的那部分）。在 `unsafe { }` 里面，用了一个已经被移走的值，照样是错误。它只放开四类操作：

1. 解引用一个原生指针。
2. 调用标了 `unsafe` 的函数或者方法。
3. 读写 `static mut`（可变的静态变量）。
4. 读取 `union` 的一个字段。

（实现一个 `unsafe trait`，比如第 13 章的 `Send` 和 `Sync`，是第五种情况，写应用程序几乎用不到。）这几条承诺里只要有一条错了，结果就是**未定义行为**（undefined behaviour）：不会抛出一个让你接住的异常，程序可能崩溃，也可能悄悄算出一个莫名其妙的结果。

> **💡 生活比喻**
> 一个工地四周围着护栏，门口站着门卫。人和材料进门都要过门卫的检查，所以围墙里面不容易出大事故。`unsafe` 就是工地上拆掉护栏的一小块地方：在这里做上面那四件事，门卫不再替你检查，得你自己保证它们不出事；真出了事故，没人拦你，只能你自己负责。不过门卫只是在这四件事上放了手，别的检查照做；工地其他地方更是一点没少。
>
> 对应到程序里：门卫是 Rust 编译器在程序运行之前做的安全检查；拆掉护栏的那一小块，是 `unsafe { }` 里和那四类操作有关的代码；“不用门卫检查的四件事”，就是上面列出的四类操作。

### 1. 解引用一个原生指针

> **📖 名词解释**
> - **内存地址**：内存可以想成一排带编号的储物格，内存地址就是格子的编号。
> - **引用（reference）**：一张“指路牌”，上面写着“东西在那里”，它自己不是东西。
> - **`*const T` 和 `*mut T`**：两种原生指针的类型。前者只能读，后者还能写。

引用（`&T`、`&mut T`，第 7 章讲过）是编译器替你担保的承诺：永远不是空的，指的地方永远有效。**原生指针**只是一个地址。它可能是空的（不指向任何东西），可能指向一块已经还回去的内存，而且随便多少个原生指针都可以同时往同一个地方写。造一个原生指针是安全的；通过它读或者写，才需要 `unsafe`。JavaScript 里没有这样的地址：JavaScript 的引用总是指向一个对象，只要还有东西引用着它，垃圾回收器（负责回收没人用的内存的“清洁工”）就不会把它收走。

```rust
// Rust —— 造一个原生指针是安全的；用它才不安全
fn main() {
    let mut scores = vec![10, 20, 30];
    let first: *const i32 = &scores[0];    // *const T：只能读的指针
    let last: *mut i32 = &mut scores[2];   // *mut T：也能写的指针
    // println!("{}", *first);             // ❌ error[E0133]: dereference of raw pointer is unsafe and requires unsafe block（解引用原生指针不安全，必须放进 unsafe 块）
    unsafe { *last = 35; }                 // ✅ 放进了 unsafe：这是你的承诺——`last` 指的地方有效，而且没有别人在用它
    println!("{}", unsafe { *first });     // 10 —— 通过原生指针读，同样得放进 unsafe
    println!("{scores:?}");                // [10, 20, 35]
}
```

上面这段 Rust 代码做的事：`scores` 是装着 `[10, 20, 30]` 的一个 `Vec`（第 5 章讲过的、可以变长的列表）。`first` 记着第一个分数的地址，类型是 `*const i32`，只能读；`last` 记着第三个分数的地址，类型是 `*mut i32`，能写。直接顺着 `first` 读值，编译器会报 `E0133`，所以那一行只能注释掉。把 `*last = 35` 放进 `unsafe { }`，就是你的承诺：“`last` 指的地方有效，而且没有别人在用它。”于是第三个分数变成了 35，最后打印 `[10, 20, 35]`。`*last` 里开头的 `*` 就是解引用：顺着地址找到那个值，可以读它，也可以往里写。

原生指针还可以比它的值活得更久：指向一个已经被丢弃的变量的原生指针，照样能编译；在 `unsafe { }` 里解引用它，读到的是一块已经还回去的内存。没有任何提示，也不会抛出异常。（本章注释里引用的 `E0133` 报错原文，是 2024 版次（edition，语言规则的版本，第 2 章讲过）的措辞，也就是 `cargo new` 默认用的版次；2021 版次的结尾是 `requires unsafe function or block`。）

### 2. 调用 `unsafe` 函数

一个函数，只有在某个条件下才正确，而它自己又没法检查这个条件时，才会被标成 `unsafe fn`。调用它就是不安全的，所以调用的人必须写 `unsafe { }`——而调用的人通常比函数自己更清楚条件满不满足。于是就有了 unsafe 代码最常见的样子：一个快、但是完全相信调用者的 unsafe 函数，前面再放一个负责检查的安全函数。

```rust
// Rust —— 一个 unsafe 函数，藏在一个安全函数后面
unsafe fn get_unchecked(values: &[i32], index: usize) -> i32 {
    unsafe { *values.as_ptr().add(index) }   // 不检查下标有没有越界：调用者保证 `index` 在范围内
}

fn get(values: &[i32], index: usize) -> Option<i32> {
    if index >= values.len() {
        return None;                         // 正是这个检查，让下面那次调用是安全的
    }
    Some(unsafe { get_unchecked(values, index) })
}

fn main() {
    let scores = [10, 20, 30];
    println!("{:?} {:?}", get(&scores, 1), get(&scores, 10));   // Some(20) None
}
```

上面这段 Rust 代码做的事：`get_unchecked` 不检查下标，直接按地址取值，所以它是 `unsafe fn`。`get` 先看 `index` 有没有超出范围：超出了就返回 `None`，没超出才在 `unsafe { }` 里调用 `get_unchecked`。所以 `get(&scores, 1)` 得到 `Some(20)`，`get(&scores, 10)` 得到 `None`。在 JavaScript 里，`scores[10]`（取数组里第 11 个位置）会得到 `undefined`（意思是“这里没有值”），也不会抛出异常；`get` 之所以给出 `None`，是因为它先检查了。

用 C 语言（一门更老的编程语言）写的函数，要先声明一次，Rust 才能调用它：`unsafe extern "C" { fn abs(input: i32) -> i32; }`（从 2024 版次起，这个 `unsafe` 是必须写的）。声明的意思是告诉 Rust：“有一个用 C 语言写的函数叫 `abs`，它收一个整数、返回一个整数。”它只说这个函数长什么样，不写函数体。编译器看不见这个函数里面做了什么，所以调用它同样需要 `unsafe`。用 Rust 写 Node 插件（直接装进 Node 里运行的代码）时用的工具 `napi-rs`，还有下面要讲的 WebAssembly 胶水代码（夹在两种语言中间、负责翻译和传递数据的一小段代码），都建立在这类声明上，这样你自己写的函数才能保持安全。

### 3. 读写可变的静态变量

> **📖 名词解释**
> - **模块（module）**：一段可以单独拿来用的代码。在 JavaScript 里，一个代码文件通常就是一个模块。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。几个线程可以同时干活，看的是同一块内存（第 13 章）。
> - **原子类型**：改它的时候自带“排队”的简单类型，几个线程同时读写也不会乱（第 13 章）。

在 JavaScript 里，模块最外层的一个变量，任何函数都可以改，这是再普通不过的代码。在 Rust 里，同样的事情要写成 `static mut`，碰它就是 unsafe 的：静态变量对程序里的每个线程都可见，两个线程可能同一时刻去写它，而编译器没法证明它们不会。

```rust
// Rust —— 改可变的静态变量要 unsafe；原子类型不用
use std::sync::atomic::{AtomicU32, Ordering};

static mut REQUESTS: u32 = 0;                    // 一个全局变量，程序可以改它
static VISITS: AtomicU32 = AtomicU32::new(0);    // 安全的替代写法：只能通过原子操作来改

fn main() {
    // REQUESTS += 1;                            // ❌ error[E0133]: use of mutable static is unsafe and requires unsafe block（使用可变的静态变量不安全，必须放进 unsafe 块）
    let requests = unsafe {
        REQUESTS += 1;                        // 两个线程可能同时做这件事
        REQUESTS                              // 把值复制出来
    };
    VISITS.fetch_add(1, Ordering::Relaxed);   // 原子加法不会被别的线程弄乱
    println!("{requests} {}", VISITS.load(Ordering::Relaxed));   // 1 1
}
```

上面这段 Rust 代码做的事：`REQUESTS` 是一个可变的静态变量，给它加一只能放进 `unsafe { }`。`VISITS` 是一个原子类型（`AtomicU32`），`fetch_add(1, …)` 的意思是“原子地加一”，不需要 `unsafe`。两个各加一次之后，打印 `1 1`。

实际写程序时，应该照 `VISITS` 那几行来：数字用 `AtomicU32`，大一点的数据用 `Mutex`（第 13 章讲过的“一次只能进一个人的房间”），只创建一次的值用 `OnceLock`（一个只能放一次东西的盒子，放进去以后就一直留着，第 15 章会讲）。要用的时候先想到这几样；`static mut` 几乎从来都用不上。

### 4. 读取联合体的字段

> **📖 名词解释**
> - **字节（byte）**：8 个位组成的一小格，是计算机存放数据的基本单位。一个 `u32` 整数占 4 个字节。
> - **字节序（byte order）**：几个字节排在一起表示一个数时，哪个字节算“最小”。小端（little-endian）是排在最前面的字节最小，大端（big-endian）正好相反。
> - **`ArrayBuffer`、`Uint32Array`、`Uint8Array`**：JavaScript 里直接处理字节的工具。`ArrayBuffer` 是一块原始的字节；后两个是看这块字节的两种“视角”，一个按 4 个字节的整数看，一个按单个字节看。

联合体看起来像一个结构体，只是所有字段共用同样的几个字节：写了一个字段再去读另一个，等于把这几个字节按另一种类型重新解释一遍。（它和第 6 章 TypeScript 的“联合类型”不是一回事。）JavaScript 里有类似的事：在同一个 `ArrayBuffer` 上各建一个 `Uint32Array` 和一个 `Uint8Array`，同一块字节就有了两种读法。只不过那里引擎知道两个视角的存在；在 Rust 的联合体这里，全靠你自己。

> **💡 生活比喻**
> 一块小黑板上写着四个数字。甲把它当成一个四位数来读，乙把它当成四个单独的数字来读：同一块黑板，两种读法。麻烦在于没有登记簿记着“最后是按哪种写法写上去的”，所以甲去读的时候，谁也不能保证黑板上的数字真的拼得成一个有意义的数。
>
> 对应到程序里：黑板是联合体占的那几个字节；甲和乙是两个不同的字段，`id` 和 `bytes`；“没有登记簿”，就是编译器不记录最后写的是哪个字段，所以读之前要你自己确认。这就是读取必须放进 `unsafe` 的原因。

```rust
// Rust —— 联合体：同样几个字节，按不同的类型来读
#[derive(Copy, Clone)]
union Packet {
    id: u32,
    bytes: [u8; 4],
}

fn main() {
    let mut packet = Packet { bytes: [5, 6, 7, 8] };   // 整个字段一起写，是安全的
    packet.bytes = [4, 6, 7, 8];
    let id = unsafe { packet.id };                     // 读就不安全了：`id` 这个值有效吗？没人检查过
    println!("{id}");                                  // 134678020（在小端计算机上）
    println!("{:?}", (unsafe { packet.bytes }));       // [4, 6, 7, 8]
}
```

上面这段 Rust 代码做的事：先往联合体的 `bytes` 字段里写进四个字节 `[5, 6, 7, 8]`，再把第一个字节改成 4，变成 `[4, 6, 7, 8]`；然后把这同样的 4 个字节当成 `id`，也就是一个 `u32` 整数来读。输出和字节序有关：在小端计算机上（几乎所有的计算机都是小端的），排在最前面的字节算得最少，所以打印的是 `134678020 = 4 + 6·256 + 7·256² + 8·256³`；换到大端计算机上，同样的字节会打印出另一个数。整个字段一起写是安全的。读一个字段就不安全了：编译器不记录最后写的是哪个字段，所以它没法知道这几个字节是不是你要读的那个字段的一个有效值。联合体的每个字段都必须是 `Copy` 类型（第 7 章讲过：赋值时只是照抄一份的简单类型，比如整数；引用，或者 `ManuallyDrop<T>` 这种“先别自动清理”的包装也可以）。

### 把 unsafe 代码藏在一个安全函数后面

安全的 Rust 不允许同一个数组同时有两个可变切片（切片是借来的一段“视图”，第 7 章讲过），哪怕它们不重叠也不行，因为它不会去推算两段范围是不是重叠。标准库的 `split_at_mut` 就是因为这件事很有用才存在的；它是一段 unsafe 代码，外面套着一个安全函数：

```rust
// Rust —— 一个安全函数，包着一小块 unsafe
use std::slice;

fn split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    let ptr = values.as_mut_ptr();        // 读出一个地址永远是安全的

    assert!(mid <= len);                  // 有这个检查，下面那块代码才是安全的

    unsafe {
        let left = slice::from_raw_parts_mut(ptr, mid);
        let right = slice::from_raw_parts_mut(ptr.add(mid), len - mid);
        (left, right)
    }
}

fn main() {
    let mut scores = [10, 20, 30, 40, 50];
    // let (left, right) = (&mut scores[..3], &mut scores[3..]);   // ❌ error[E0499]: cannot borrow `scores` as mutable more than once at a time（不能同时可变借用 `scores` 两次）
    let (left, right) = split_at_mut(&mut scores, 3);
    left[0] += 1;
    right[0] += 1;                        // 同一个数组的两个可变视图
    println!("{scores:?}");               // [11, 20, 30, 41, 50]
}
```

上面这段 Rust 代码做的事：想把 `scores` 从中间分成前后两半，两半都拿来改。直接写 `(&mut scores[..3], &mut scores[3..])`（前三个元素一份，剩下的元素一份），编译器会拒绝，报 `E0499`。`split_at_mut` 先检查 `mid` 没有超过长度，再在 `unsafe` 里用地址直接造出两个切片。两个切片改的是同一个数组里不同的元素，所以最后打印 `[11, 20, 30, 41, 50]`。

这两个切片共用一个数组，但从来不共用同一个元素，所以两边可以同时写。让这段代码成为“好的 unsafe 代码”的有三点，也是你写自己的 unsafe 代码时要守的规矩：unsafe 块很短，而且待在一个小函数里；让它安全的那次检查（`mid <= len`）就在它的上面；这个函数本身可以安全地调用，外面谁也看不到原生指针。只有在没有任何安全写法能表达你要做的事时才写 `unsafe`，并且在代码旁边用注释写明它为什么是安全的。

***

## WebAssembly：让 Rust 跑在浏览器和 Node 里

### WebAssembly 是什么

> **📖 名词解释**
> - **二进制格式（binary format）**：给机器读、而不是给人读的格式。
> - **编译目标（target）**：你让编译器翻译成“给哪种机器看的格式”。x86 和 ARM 是两种常见的处理器，各有各的格式。
> - **虚拟机**：用软件模拟出来的一台“小电脑”。
> - **沙箱（sandbox）**：一个被围起来、出不去的小环境，里面的东西碰不到外面。
> - **DOM**：浏览器里网页的结构，页面上的每个按钮、每段文字都在里面。

> **💡 生活比喻**
> 一份文档存成 PDF 以后，不管什么牌子的阅读器都能打开它。WebAssembly 就像程序界的 PDF：把程序“存成” `.wasm` 文件，浏览器和 Node 里都自带一个能运行它的东西。
>
> 对应到程序里：原来的文档是你的 Rust 代码；“存成 PDF”是用 `wasm32-unknown-unknown` 这个编译目标去编译；得到的“PDF 文件”是 `.wasm` 文件；阅读器是浏览器或 Node 里负责运行 WebAssembly 的那部分。

WebAssembly（简称 Wasm）是一种二进制格式，专门用来装编译好的程序。一个 `.wasm` 文件里装的是给一台小型虚拟机的指令；浏览器或 Node 把这些指令再翻译成机器码（处理器直接执行的指令），用接近原生的速度运行它们（原生速度，就是专门给这台电脑编译出来的程序所能达到的速度）。对 Rust 编译器来说，它只是另一个编译目标，和 x86 或 ARM 一样：用 `wasm32-unknown-unknown` 这个目标（意思是“32 位的 Wasm，没有操作系统”），编译出来的不是可执行文件，而是一个 `.wasm` 文件。Rust 用不着垃圾回收器，所以不用把一个 JavaScript 引擎那么大的东西随你的代码一起发出去。

- **它是沙箱。** 一个模块有自己的一块内存，读不到网页、网络和硬盘上的文件。它只能做计算，以及调用 JavaScript 那边交给它的函数。连前一半讲的 `unsafe` 代码，也逃不出这块地方。
- **它的值都是数字。** 在这一层，一个值要么是整数，要么是小数。JavaScript 的字符串、对象、数组，要先由胶水代码复制一遍、换一种写法再传过去，或者当成一个看不透的句柄传过去（句柄像一张取物牌：拿着它能找到那个值，但看不到里面是什么）。

第一点决定了一个网页通常的分工：界面归 JavaScript，因为 DOM 属于 JavaScript 那一边（下面会看到，Rust 要靠 `web-sys` 去调用 JavaScript 才能碰到它）；繁重的计算归 Rust——解析（把一段文字按格式拆开、读懂）、图像或音频处理、搜索、密码学（加密、解密这类计算）。

### 安装工具

你需要给编译器装上 Wasm 这个编译目标，需要构建工具 `wasm-pack`，还需要一个库 crate（库 crate 就是那种只给别人用、自己不能单独运行的“包”）：

```bash
$ rustup target add wasm32-unknown-unknown
$ cargo install wasm-pack
$ cargo new --lib hello_wasm
```

这三条命令依次做的事：给编译器加上 Wasm 这个编译目标；用 Cargo（Rust 的管家工具）安装 `wasm-pack`；新建一个叫 `hello_wasm` 的库 crate（`--lib` 的意思是“这是库，不是可执行程序”）。

`cargo install wasm-pack` 会从源代码把工具编译出来，要等一阵子；在支持的平台上，`npm install -g wasm-pack`（npm 是 JavaScript 的包管家，第 2 章讲过）直接下载一个编译好的版本（文档：https://wasm-bindgen.github.io/wasm-pack/）。在 `cargo new` 写出来的 `Cargo.toml` 里，加上一节 `[lib]`，再在 `[dependencies]` 下面加上两个依赖（你的代码要用到的、别人写好的 crate）：

```toml
[lib]
crate-type = ["cdylib"]     # a dynamic library — for this target, the .wasm file

[dependencies]
wasm-bindgen = "0.2"
js-sys = "0.3"
```

`crate-type = ["cdylib"]` 的意思是：把这个 crate 编译成一个动态库（编译好的、给别的程序调用的库文件）——对这个编译目标来说，就是那个 `.wasm` 文件。`wasm-bindgen` 和 `js-sys` 是接下来要用的两个依赖。

### 导出一个函数

> **📖 名词解释**
> - **导入（import）和导出（export）**：导出是一个代码文件把自己的函数“亮出来”给别人用；导入是另一个文件把这些函数拿过来用。
> - **ES 模块**：JavaScript 把代码分文件、互相导入导出的那一套办法（第 8 章讲过）。

用 `--target web` 构建出来的 Rust 模块（后面会讲），在 JavaScript 眼里就是一个普通的包：你导入一个 `init` 函数，再导入那些导出的函数。

```js
// JavaScript —— 浏览器里的 main.js，写成一个 ES 模块
import init, { add, greet } from "./pkg/hello_wasm.js";

await init();                 // 去取 hello_wasm_bg.wasm，并把模块启动起来
console.log(add(2, 3));       // 5
console.log(greet("Ada"));    // Hello, Ada!
```

上面这段 JavaScript 代码做的事：第一行的 `import` 从 `pkg` 文件夹里的 `hello_wasm.js` 拿来两样东西：一个 `init` 函数，还有两个导出的函数 `add` 和 `greet`。`await init()` 先把 `hello_wasm_bg.wasm` 这个文件取回来，把模块启动起来；这一步做完之前，`add` 和 `greet` 都还不能用。然后 `add(2, 3)` 打印 `5`，`greet("Ada")` 打印 `Hello, Ada!`。这两个函数是用 Rust 写的，就是下面这段。

```rust
// Rust —— src/lib.rs：每个标了 #[wasm_bindgen] 的函数，都会变成这个包里的一个函数
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[wasm_bindgen]
pub fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}
```

`#[wasm_bindgen]` 是一个属性宏（第 12.1 章讲过，宏是“会写代码的代码”）：函数本身照常编译，宏再替它加上一层翻译——把 JavaScript 传来的值翻译成 Rust 的值，把返回的值再翻译回去。导出的函数必须是 `pub`（公开的）。不额外做任何事，下面这些类型就能直接在 Rust 和 JavaScript 之间传来传去：各种整数和小数类型、`bool`、`char`、`&str`、`String`，以及它们的 `Vec<T>` 和 `Option<T>`。唯一的例外是 `&str`：它只能当普通参数用——`Vec<String>` 和 `Option<String>` 可以，`Vec<&str>` 和 `Option<&str>` 不行。`None` 到了 JavaScript 里是 `undefined`；反过来，`undefined` 和 `null` 到了 Rust 里都是 `None`。字符串每次调用都要复制一遍、换一种编码（JavaScript 的文字和 Rust 的 `String` 把文字存成字节的办法不一样，分别是 UTF-16 和 UTF-8，第 3 章讲过），数组也是。所以要把一整段计算都交给 Rust，而不是每个元素都单独调用它一次。

### 对象和回调函数

> **📖 名词解释**
> - **句柄（handle）**：拿着它才能对某个东西下指令的一个值（第 13 章讲过）。“看不透的句柄”是说：你能拿着它、把它传来传去，但看不到它里面的内容。
> - **回调函数（callback）**：你交给别人、让别人在合适的时候替你调用的函数。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。
> - **序列化**：把东西打包成文字或字节，方便保存和运输；反序列化是拆包还原。

不是数字也不是字符串的东西，跨边界时用的类型是 `JsValue`：它是 Rust 手里的一个句柄，指向 JavaScript 里的某个值——Rust 能拿着它，看不进去。`js-sys` 这个 crate 把 JavaScript 语言自己的函数——`Math`、`Date`、`JSON`、`Array`、`Function`——都声明了出来，让 Rust 可以调用它们。下面这段代码里，一个 JavaScript 函数传进来时，类型就是 `js_sys::Function`：

```rust
// Rust —— 在 Rust 里调用一个 JavaScript 函数
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn apply(f: &js_sys::Function, x: f64) -> Result<f64, JsValue> {
    let result: JsValue = f.call1(&JsValue::NULL, &JsValue::from_f64(x))?;   // 调用 f(x)；如果得到 Err，JavaScript 那边就会抛出异常
    result.as_f64().ok_or_else(|| JsValue::from_str("the function did not return a number"))
}
```

上面这段 Rust 代码做的事：`apply` 收到一个 JavaScript 函数 `f` 和一个小数 `x`。`f.call1(…)` 的意思是“调用 `f`，把 `x` 传给它”，结果先放进 `result`；如果调用出了错，`?` 就把错误原样交给 JavaScript 那边。`as_f64()` 试着把结果当成小数；不是小数，`ok_or_else(…)` 就造出一个错误来。在 JavaScript 那边，`apply((x) => x * 2, 21)` 得到 `42`：`(x) => x * 2` 是一个箭头函数，收到一个数，返回它的两倍。

默认情况下，JavaScript 里的函数名就是 Rust 里的名字；想换一个，用 `js_name`。错误类型是 `JsValue` 的 `Result`，只要结果是 `Err`，到 JavaScript 那边就变成一个异常（程序报错并打断当前这段代码的方式），调用的人可以用 `try`/`catch`（JavaScript 里捕获异常的写法）照常处理。普通的数据，不要一个字段一个字段地读，而是把整个对象转换过去：转换由 `serde`（第 15.1 章会讲）来做，`serde-wasm-bindgen` 这个 crate 把它和 `JsValue` 接起来。`serde_wasm_bindgen::from_value(value)?` 把一个 JavaScript 对象变成一个结构体，前提是这个结构体派生了 `Deserialize`（派生，derive，意思是让编译器自动替它写出转换用的代码）；`serde_wasm_bindgen::to_value(&value)?` 是反方向的转换。

浏览器自己的对象——`window`、`document`、各种元素、事件——都在 `web-sys` 这个 crate 里。它太大了，所以你只打开自己用到的那几部分，办法是 feature（特性，第 8.1 章讲过）。这本书的自动检查里没有它，所以下面这个代码块没有编译过：

```rust,ignore
// Rust —— 用 Rust 写的一个“点击”处理函数；需要在 Cargo.toml 里写 web-sys = { version = "0.3", features = ["Window", "Document", "Element"] }
use wasm_bindgen::prelude::*;
use web_sys::window;

#[wasm_bindgen]
pub fn start() -> Result<(), JsValue> {
    let button = window()
        .and_then(|w| w.document())                     // 网页的 document
        .and_then(|d| d.get_element_by_id("click-me"))  // id="click-me" 的那个元素
        .ok_or_else(|| JsValue::from_str("no #click-me element"))?;
    let clicked = button.clone();
    let on_click = Closure::<dyn FnMut()>::new(move || clicked.set_text_content(Some("clicked!")));
    button.add_event_listener_with_callback("click", on_click.as_ref().unchecked_ref())?;
    on_click.forget();        // 把这个闭包交出去：它会一直活着，直到页面关闭
    Ok(())
}
```

上面这段 Rust 代码做的事：`window()` 拿到浏览器窗口，`.document()` 拿到网页，`get_element_by_id("click-me")` 找到网页上 `id` 是 `click-me` 的那个元素；找不到就返回一个错误。接着造一个闭包，它做的事是“把这个元素里的文字改成 `clicked!`”，再用 `add_event_listener_with_callback` 把它登记成这个元素的“点击”事件的处理函数：以后每次有人点它，这个闭包就被调用一次。

`Closure::new` 把一个 Rust 闭包包成一个 JavaScript 函数。交给 JavaScript 的闭包，必须由你亲手让它一直活着：`forget()` 的意思是“永远别销毁它”，所以只要页面还在，它就一直有效。

### 构建并调用模块

```bash
$ wasm-pack build --target web
```

这条命令编译这个 crate，并在 `src` 旁边生成一个 `pkg` 文件夹。里面有：编译好的代码 `hello_wasm_bg.wasm`、JavaScript 胶水代码 `hello_wasm.js`、给 TypeScript 用的类型声明 `hello_wasm.d.ts`（一份说明，告诉编辑器每个导出函数的参数和返回值是什么类型）、一个 `package.json`，另外还有一份 `README.md` 的副本和几个内部文件。你可以把这个文件夹发布到 npm，或者直接复制到你的前端项目里。默认的是发布构建（release build，做过优化的那种）；开发的时候加上 `--dev`，构建起来快得多。`--target` 这个选项决定 JavaScript 怎么加载 `.wasm` 文件：

| `--target` | 用在 | JavaScript 怎么用它 |
|---|---|---|
| `bundler`（默认值） | webpack 这类打包工具 | `import { add } from "./pkg/hello_wasm.js"`；没有 `init()`，`.wasm` 文件由打包工具加载 |
| `web` | 不用打包工具的网页 | `import init, { add } from "./pkg/hello_wasm.js"`，然后 `await init()`，由它去取 `.wasm` 文件 |
| `nodejs` | Node | `const { add } = require("./pkg/hello_wasm.js")`；模块自己从硬盘上读 `.wasm` 文件 |

> **📖 名词解释**（表里的词）
> - **打包工具（bundler）**：把很多个代码文件合成一个（或几个）文件的工具，webpack 和 Vite 都是这样（第 1 章讲过）。
> - **`require(...)`**：Node 里导入的另一种写法，作用和 `import` 一样。
> - **默认值**：你不写这个选项时，工具自己采用的值。

三行的区别是这样的。用 `bundler` 时，`.wasm` 文件由打包工具顺手加载，所以拿到 `add` 就能直接用，根本没有 `init()` 这个函数。用 `web` 时，由 `init()` 负责去取 `.wasm` 文件，所以要先等它做完。用 `nodejs` 时，模块一被导入，自己就把硬盘上的 `.wasm` 文件读进来了，同样不用等。

用 `web` 这个目标时，网页要从本地的一个小网页服务器打开（比如用 `npx serve`），不能直接双击 HTML 文件：浏览器不允许从硬盘上直接打开的网页去取文件。写这本书的时候，webpack 和 Vite 不用任何设置或插件，就能原样构建这个用 `web` 目标做出来的包；默认的 `bundler` 包则要看它们的版本，旧版本需要一个设置或一个插件（第 15.2 章）。另外，直接写在文件最外层的 `await init()` 叫“顶层 await”。打包工具要肯为它生成比较新的 JavaScript 才行：写这本书的时候，Vite 7 和之后的版本可以直接用；Vite 6 不行，要你把 `build.target` 这个设置调高（意思是“按更新的浏览器来生成代码”）才行。

### panic 和体积

模块里发生一个 panic（程序遇到没法继续的错、当场停下来）——比如下标越界，或者对一个 `None` 调用 `unwrap`（盒子里有值就拿出来，没有就崩溃）——会让这次调用停下来。JavaScript 只看到一个 `RuntimeError: unreachable`，看不到 panic 的信息。`console_error_panic_hook` 这个 crate 能把这条信息打印到浏览器的控制台（浏览器里给开发者看信息的地方）；这本书的自动检查里没有它，所以下面这个代码块没有编译过：

```rust,ignore
// Rust —— 需要在 Cargo.toml 里写 console_error_panic_hook = "0.1"；init() 之后马上调用一次 setup()
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn setup() {
    console_error_panic_hook::set_once();   // 从现在起，panic 时会先打印它的信息，模块才停下来
}
```

上面这段 Rust 代码做的事：调用一次 `setup()` 之后，模块里再发生 panic，就会先把 panic 的信息打印出来，然后才停下来。在 `init()` 之后马上调用它一次就行。

两条经验。先测量：做繁重计算时，用 Wasm 运行的 Rust 通常比 JavaScript 快，但不是样样都快。还要让模块保持小：`.wasm` 文件和脚本一样是要下载的，每加一个依赖，它就变大一点。

> 📌 **另请参阅：** [第 14.1 章 — 测试](ch14-1-testing.md) 讲 `cargo test`，不用浏览器就能测试 `luhn_valid` 这样的函数；[第 15.1 章 — JS 开发者必备的 crate](ch15-1-essential-crates-for-javascript-developers.md) 讲 `serde`；[第 15.2 章 — 逐步采用的策略](ch15-2-incremental-adoption-strategy.md) 讲怎样把一个 Wasm 模块放进已有的项目。The Rust and WebAssembly book（https://rustwasm.github.io/docs/book/）是官方指南，不过写这本书的时候，它的网站上写着它已经不再维护了。

---

## 练习

<details>
<summary><strong>🏋️ 练习：给 JavaScript 做一个银行卡号校验器</strong>（点击展开）</summary>

**挑战**：导出一个函数，让 JavaScript 这样调用：`luhnValid("4242 4242 4242 4242")`。它用的是银行卡号普遍采用的 Luhn 校验，一种检查号码有没有抄错的办法。空格和连字符都忽略。从右边数起，每隔一位把数字加倍，加倍后大于 9 就减去 9。只要号码里至少有一位数字，并且所有数字加起来的和以 `0` 结尾，它就是有效的。

1. 给这个函数起的 JavaScript 名字是 `luhnValid`。
2. 跳过所有不是数字的字符：`char::to_digit` 会把结果装在 `Option` 里，不是数字就是 `None`。
3. 不要另外申请内存：用 `chars().rev()` 从右往左走一遍这个 `&str`。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 一个导出给 JavaScript 的纯函数
use wasm_bindgen::prelude::*;

#[wasm_bindgen(js_name = "luhnValid")]
pub fn luhn_valid(number: &str) -> bool {
    let mut sum = 0;
    let mut digits = 0;
    let mut double = false;
    for digit in number.chars().filter_map(|c| c.to_digit(10)).rev() {   // 跳过空格和连字符
        digits += 1;
        let mut value = if double { digit * 2 } else { digit };
        if value > 9 {
            value -= 9;
        }
        sum += value;
        double = !double;
    }
    digits > 0 && sum % 10 == 0
}
```

这份答案做的事：`chars().rev()` 从最后一个字符往前走，`to_digit(10)` 把数字字符变成数字，不是数字就跳过。`double` 是一个开关，每走一位翻转一次，所以每隔一位就加倍一次。最后 `digits > 0` 检查“至少有一位数字”，`sum % 10 == 0` 检查“和以 `0` 结尾”。

**关键要点**：一个只处理 `&str` 的纯函数（只看传进来的参数，不碰外面的东西），就是普通的 Rust；有了 `#[wasm_bindgen]` 和一个 `js_name`，网页就能调用它。在那里，`luhnValid("4242 4242 4242 4243")` 得到 `false`。

</details>
</details>

***
