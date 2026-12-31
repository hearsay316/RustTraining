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

### 进阶：unsafe 到底在管什么

前面两节讲了不少名词。这一节只用大白话，说清三件事。`unsafe` 放开了什么；写 `unsafe` 是在对编译器说什么；原生指针和普通引用差在哪。

**第一件：`unsafe` 放开了什么。** 编译器像门卫。程序还没运行，它先把代码检查一遍。有一小撮事，门卫查不了。比如：一块内存里的值现在还在不在。这要等程序跑起来才知道，门卫看不见。Rust 的办法是：这类事平时不许做。写进 `unsafe { }` 里面，才可以做。

这一章开头列过四类操作。换成大白话（开头那一段还提了第五种情况，`unsafe trait`，这一节不展开）：

1. 顺着原生指针去读，或者写。
2. 调用标了 `unsafe` 的函数。
3. 读写 `static mut`，也就是可以改的静态变量。
4. 读取联合体 `union` 的一个字段。

除了这四类，`unsafe { }` 什么都没放开。类型检查照做。第 7 章的借用规则也照查，一条没少。

**第二件：写 `unsafe` 是在对编译器说什么。** 有人以为，写上 `unsafe`，编译器就会放行。不是这样。写 `unsafe` 是在对编译器说：“这几行我自己检查过了，出了事我自己负责。”编译器听了，就不再拦你做上面那四类事。它也不会替你多查一遍。

所以，`unsafe` 不能把写错的代码变成对的。借用规则第 7 章讲过，这里再用一次。同一个值，同一时刻只能借给一个人去改。有人想：套上 `unsafe`，是不是就能同时改一个数组的两个元素？第 3 行的 `[10, 20, 30, 40]` 是一个定长数组，第 5 章讲过。这一段写错了。看它错在哪就行。想亲眼看报错，照下面做：

1. 抄之前先把输入法切到英文：按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。第一行中文注释可以不打。
2. 把它换进 `hello` 项目的 `src/main.rs`。
3. 在 `hello` 文件夹里运行 `cargo run`。它编译不过。

```rust,ignore
// Rust —— ❌ 以为套上 unsafe 就能绕过借用检查
fn main() {
    let mut scores = [10, 20, 30, 40];
    unsafe {
        let first = &mut scores[0];
        let second = &mut scores[1];
        *first += 1;
        *second += 1;
    }
    println!("{scores:?}");
}
```

编译器给了一段警告、一段报错。警告（`warning`）只是提醒。报错（`error`）才让程序编译不过。这一段两样都有，所以编译不过。只留最重要的几行，中间省略的用 `...` 表示：

```text
warning: unnecessary `unsafe` block
 --> src/main.rs:4:5
  |
4 |     unsafe {
  |     ^^^^^^ unnecessary `unsafe` block
...
error[E0499]: cannot borrow `scores[_]` as mutable more than once at a time
 --> src/main.rs:6:22
```

这段引文先是一段警告，再是一段报错。两段各看各的，每段都看三处。看报错的办法第 2 章讲过。先说行号怎么数。引文第 N 行，是从引文的第一行往下数的，第一行算第 1 行。这段引文的第一行是 `warning:`。每一行都算，只有 `|` 的那一行和 `...` 那一行也算。文件第 N 行，是把第一行注释算作第 1 行数的。

- **警告的结论**（引文第 1 行）：`unnecessary unsafe block`，意思是“多余的 `unsafe` 块”。这个块里没有那四类操作，所以它什么也没放开。`*first += 1` 里的 `*` 看着像解引用。可 `first` 是普通引用，不是原生指针。普通引用前面的 `*` 不属于那四类。
- **警告的地点**（引文第 2 行）：`src/main.rs:4:5`，文件第 4 行、第 5 个字符。那个字符就是 `unsafe {` 的 `u`。数字符的办法：从这一行的第一个字数起，空格、标点，每个都算一个。引文第 5 行的 `^^^^^^` 指着它。这个警告没有编号，`warning:` 后面没有方括号。警告有的带编号，有的不带。
- **报错的结论**（引文第 7 行）：`scores` 同时被可变引用了两次。`scores[_]` 里的 `_` 表示任意下标。这是 `E0499`，第 13 章见过：同一个值同时被借出去改了两次。
- **报错的地点**（引文第 8 行）：`src/main.rs:6:22`，说的是文件第 6 行、第 22 个字符。第 6 行开头有 8 个空格，再往后数，第 22 个字符是 `&mut scores[1]` 开头的 `&`。这是第二次借用。报错的箭头那几行，这段引文没引。

有人会问：借的是 `scores[0]` 和 `scores[1]`，两个元素不一样，怎么算 `scores` 被借了两次？因为 `&mut scores[0]` 借的不是第 0 个元素，是整个 `scores`：先把它整个借出来，再按下标去取。编译器不去算两个下标是不是一样。常量下标（写死的数字，不是变量）换成变量，定长数组换成 `Vec`，报的也都是 `E0499`。这一章后面讲 `split_at_mut` 时还会再说一次。

套上 `unsafe`，该报的错一个字都没少。借用检查不在那四类里，`unsafe` 管不着它。想同时改两个元素，正确的办法还是第 13 章用过的 `split_at_mut`。这一章后面会讲它里面藏着什么。

**第三件：原生指针和普通引用差在哪。** 前面说过：引用是编译器替你担保的承诺，原生指针只是一个地址。还用工地打比方。

> **💡 生活比喻**
> 还记得前面的工地吗？四周围着护栏，门口站着门卫。人和材料进门，都要过门卫的检查。门卫查得仔细：每件东西放在哪个储物格，他都盯着。东西要搬走之前，他先确认没有人正要用它。
>
> 可是有一类纸条，门卫不看。纸条上只写着一个格子编号：“3 号储物格”。这张纸条谁都能写。你拿着它去问门卫：“这张纸条上有没有编号？”他不会替你看。他只认自己盯着的东西，不替你核对自己抄的纸条。3 号储物格可能是空的。里面的东西可能早就搬走了。还有的纸条上连编号都没写。
>
> 对应到程序里：门卫盯着、并担保一直还在的，是普通引用 `&T` 指向的值。门卫的担保，是第 7 章的借用规则和第 7.2 章的生命周期规则。生命周期规则说的是：引用指的东西，至少要活到这个引用不再用为止。东西被丢弃，指着它的引用就不能再用。自己抄的纸条，是原生指针 `*const T`。储物格是内存，格子编号是内存地址。照着纸条去储物格拿东西，是解引用，属于第一类操作。它只能在拆掉护栏的那一小块做，也就是 `unsafe { }` 里面。连编号都没写的纸条，是下面要讲的空指针。

原生指针可能是空的，也就是什么都不指。JavaScript 里最接近的东西是 `null`。第 3 章讲过，它表示“这里是空的”，和 `undefined` 差不多。顺着 `null` 去找东西会出错，但那个错接得住：

```js
// JavaScript —— 顺着 null 找东西：会出错，但是能接住
let saved = null;                  // saved：存着的分数。还没有保存过，所以是 null
try {
  console.log(saved.points);       // 顺着 null 去找 points：出错
} catch (error) {
  console.log("caught: " + error); // 接住了错误。程序接着往下走
}
console.log("still running");      // 程序还在跑
```

上面这段 JavaScript 代码做的事：`saved` 是 `null`。`saved.points` 想顺着它去找 `points`。于是出错。`try { … } catch (error) { … }` 是第 9 章的写法：`try` 里出了错，就跳到 `catch` 里处理。所以先打印一行以 `caught:` 开头的话，再打印 `still running`。出了错，程序没有停。

Rust 里“什么都不指”的原生指针叫**空指针**（null pointer）。它和 `null` 有一个很大的不同：顺着它读值，没有异常可以接。门卫不看这张纸条，所以读之前，要你的代码自己先看一眼：

```rust
// Rust —— 原生指针可能是空的：先检查，再进 unsafe
fn read_at(pointer: *const i32) -> Option<i32> {
    if pointer.is_null() {
        return None;
    }
    Some(unsafe { *pointer })
}
fn main() {
    let score = 25;
    let present: *const i32 = &score;
    println!("{:?} {:?}", read_at(present), read_at(std::ptr::null()));
}
```

想亲手试，把 `hello` 项目里的 `src/main.rs` 换成它，在 `hello` 文件夹里运行 `cargo run`。切英文输入法的办法见上面。它自己会结束，打印 `Some(25) None`。上面这段 Rust 代码做的事，逐行说明。行号把第一行注释算进去：

- 第 2 行到第 7 行是 `read_at`（在某个地址上读值）。它收一个原生指针，交回一个 `Option`：可能有值，也可能没有。
- 第 3 行，`pointer.is_null()` 是在问“这张纸条上有没有编号”。这是程序跑起来的时候，你的代码自己查的，不是门卫（编译器）查的。检查放在 `unsafe` 的外面。
- 第 4 行，是空的就交回 `None`。什么都不读。
- 第 6 行，能走到这里，指针一定不是空的。这时候才进 `unsafe { }`，也就是走到拆掉护栏的那一小块，顺着指针读值，装进 `Some` 交回去。
- 第 10 行，`present`（在这里的）记着 `score` 的地址。类型 `*const i32` 就是“只能读的原生指针”。
- 第 11 行，`std::ptr::null()` 造出一个空指针。`::` 读作“里面的”，第 2 章讲过。第一次调用读到 25。第二次拿到空指针，交回 `None`。

`is_null()` 这一步不能省。把检查删掉，让 `read_at` 不管空不空都直接读。编译器不会拦你。运行的时候也没有异常可以接。我们试了两次。第一次用 `cargo run`：程序在顺着指针读值的那一行退出了，也就是结束了。最后打印 `null pointer dereference occurred`，意思是“读了一个空指针”。第二次用 `cargo run --release`，这是发布构建，第 2 章讲过。程序没有退出。那一行打印出 `0`，接着往下跑，什么提示都没有。它会怎样，没有保证。这就是这一章开头说的未定义行为。所以不要运行这样的代码。

记住一条：进 `unsafe` 之前，先把能检查的都检查完。还有一点要说清。`read_at` 只查得了“空不空”。“指的东西还在不在”，它查不了。所以它不是对什么指针都安全。交进来的指针得指向一个还活着的东西。这一条要靠调用它的人保证。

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

### 进阶（选读）：为什么改 `static mut` 要 unsafe

读不懂可以先跳过。这一节要用到第 13 章的线程。

前面说过：改 `static mut` 要放进 `unsafe`，实际写程序时改用原子类型。可是没说为什么。先看 JavaScript。把来访人数记在模块最外层的变量里，是很普通的写法：

```js
// JavaScript —— 模块最外层的变量：这个文件里的函数都能改它
let visits = 0;                  // visits：来访人数
function recordVisit() {
  visits += 1;                   // 先读出来，加一，再写回去
}
recordVisit();
recordVisit();
console.log(visits);             // 2
```

上面这段 JavaScript 代码做的事：`visits` 写在所有函数的外面。所以这个文件里的函数都看得见它。`recordVisit`（记录一次来访）每被调用一次，就把 `visits` 加一。调用两次以后，打印 `2`。

`visits += 1` 看着是一步，其实是三步：读出来，加一，写回去。在 JavaScript 里这样写没问题。第 13 章讲过，JavaScript 只给你一个工人。一个工人做到一半，不会有别人插进来。

Rust 的程序可以有好几个工人。接着上面的例子想：已经来了两个人，记下了 2。第三、第四个人同时到。换成 Rust 的写法，就是甲、乙两个工人同时给计数加一，各加一次。两人都读到旧值 2。各自加一得到 3，再各自写回去。明明来了两个人，计数只从 2 变成 3。该是 4。这就是第 13 章讲的数据竞争：两个线程同一时刻碰同一块内存，至少一个在写，中间没有排队。

`static mut` 谁都能改。编译器不知道别的工人此刻在做什么，查不了这种事。所以它让你写 `unsafe`。意思是“我来保证，不会有两个工人同时改它”。原子类型把排队的事接了过去。它把“读、加、写”合成分不开的一步，别人插不进来：

```rust
// Rust —— 两个线程同时给原子类型加一，谁也不会把谁的结果弄丢
use std::sync::atomic::{AtomicU32, Ordering};
static VISITS: AtomicU32 = AtomicU32::new(0);
fn add_visits(times: u32) {
    for _ in 0..times { VISITS.fetch_add(1, Ordering::Relaxed); }
}
fn main() {
    let other = std::thread::spawn(|| add_visits(1000));
    add_visits(1000);
    other.join().unwrap();
    println!("{}", VISITS.load(Ordering::Relaxed));
}
```

想亲手试，把 `hello` 项目里的 `src/main.rs` 换成它，在 `hello` 文件夹里运行 `cargo run`。它自己会结束，打印 `2000`。每次运行都是 `2000`。上面这段 Rust 代码做的事，逐行说明。行号把第一行注释算进去：

- 第 2 行，把接下来要用的两个名字请进来。`use` 的意思是“请进来”，第 13 章讲过。
- 第 3 行，`VISITS` 是一个静态变量，类型是 `AtomicU32`：只能通过原子操作来改的整数。它开头是 `0`。
- 第 4 行到第 6 行，`add_visits`（加来访次数）把 `VISITS` 加 `times`（次数）次。`for _ in 0..times` 是“重复 `times` 次，不用数到第几次”，第 4 章讲过。
- 第 5 行，`fetch_add(1, …)` 是“原子地加一”：读、加、写合成一步，中间插不进别的工人。`Ordering::Relaxed` 是固定写法，照着抄就行。
- 第 8 行，`std::thread::spawn` 开一个新工人，括号里 `|| add_visits(1000)` 是交给它做的代码，第 13 章讲过。`other`（另一个）是这个工人的句柄。句柄（handle）是“拿着它才能对某个东西下指令”的值，第 13 章讲过。拿着它，你才能等那个线程结束。
- 第 9 行，主线程同时也调用一次。两个工人各加 1000 次。
- 第 10 行，`other.join()` 的意思是“等那个工人干完”。
- 第 11 行，`load` 是原子类型的“读”。一次都没丢，所以打印 `2000`。

要是换成前面的 `static mut REQUESTS`，让两个工人各自在 `unsafe { }` 里写 `REQUESTS += 1`，编译器一句话也不说。结果却没有保证：可能少算，也可能碰巧是对的。这就是前面说的“实际写程序时改用原子类型”的理由。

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

### 进阶（选读）：`unsafe fn` 和 `unsafe { }` 各管什么

读不懂可以先跳过。

这一章里有两种写法，长得像，意思不同。一种是 `unsafe fn`，写在函数的定义上。另一种是 `unsafe { }`，是一个块。例子里 `unsafe { }` 会出现两处，各管各的。一处是写函数的人在函数体里圈的。另一处是调用的人在调用那一行圈的。前面 `get_unchecked` 那段代码就是这样。函数是 `unsafe fn`，函数体里包着一层 `unsafe { }`。调用它的 `get` 函数里，又有一层。

> **💡 生活比喻**
> 还是那个工地。前面说过，`unsafe` 是工地上拆掉护栏的一小块地方：在那里做那四类事，门卫不再替你检查。
>
> 现在有一片活儿，是张三布置的。其中有一件事要拆电线，危险。张三在入口挂了一块牌子：“进来干活的人注意：动手之前，自己先确认电闸已经关了。”牌子不是危险动作。它是张三说给要进来的人听的。张三还把拆电线的那一下圈出来，只拆这一小块的护栏。他紧挨着它挂一张小牌子：“进来的人已经确认过电闸是关的，所以这里可以拆。”
>
> 对应到程序里：布置这片活儿的张三，是写这个函数的人。挂着牌子、进来先确认的这片活儿，是 `unsafe fn`。牌子是说给调用它的人听的：调用之前，你要先保证一些事，比如指针不是空的。进来干活的人，是调用这个函数的代码。张三圈出来、拆掉护栏的那一小块，是函数体里的 `unsafe { }`。危险的那几行是张三圈的。进来的人走到那里，照着规矩做。旁边的小牌子，是紧挨着它写的 `// SAFETY:` 注释，也是张三写的。上面写的是：靠进来的人保证了什么。写函数的人和调用的人，多数时候都是你，只是站在两个位置上。

- **`unsafe fn`** 是说给调用的人听的：“调用我之前，你要先保证一些事。”编译器不会替调用的人检查这些事。所以调用它的那一行，必须包在 `unsafe { }` 里。那是调用的人在说“我保证过了”。不包是报错，Rust 一直这样规定。
- **函数体里的 `unsafe { }`** 是写函数的人把危险的那几行圈出来。它有两个用处。一是看代码的人一眼能找到：危险操作在哪一行，它为什么安全。二是不写它，2024 版次会给出警告，最后一段会说。

下面是一个推荐的写法。它只是两个函数，没有 `main`，不用运行，看懂就行。还是“可能为空的指针”，只是把危险的一步挪进了一个 `unsafe fn`：

```rust
// Rust —— 推荐的写法：unsafe fn 里也写上 unsafe { }，旁边写明它为什么安全
unsafe fn double_at(pointer: *const i32) -> i32 {
    // SAFETY: 调用者保证 pointer 不是空的，而且指向一个还活着的 i32
    unsafe { *pointer * 2 }
}
fn doubled(pointer: *const i32) -> Option<i32> {
    if pointer.is_null() {
        return None;
    }
    Some(unsafe { double_at(pointer) })
}
```

上面这段 Rust 代码做的事，逐行说明。行号把第一行注释算进去：

- 第 2 行到第 5 行是 `double_at`（把指针指的值加倍）。它是一个 `unsafe fn`。
- 第 3 行是 `SAFETY` 注释。条件就写在这里：“指针不是空的，而且指向一个还活着的 `i32`”。`double_at` 自己不检查这个条件，交给调用的人保证。
- 第 4 行，`unsafe { *pointer * 2 }` 里有两个 `*`，意思不同。`*pointer` 开头的是解引用：顺着指针读到值。中间那个是乘号：把读到的值乘 2。这个块是写函数的人圈的。
- 第 6 行到第 11 行是 `doubled`（交回加倍后的结果）。它是安全函数，自己会查“空不空”。
- 第 7 行到第 9 行，先检查 `is_null()`。是空的就交回 `None`，什么都不读。
- 第 10 行，才在 `unsafe { }` 里调用 `double_at`，把结果装进 `Some` 交回去。这个块是调用的人圈的。调用 `unsafe` 函数要写 `unsafe { }`，这是调用的人在说“我保证过了”。

`doubled` 只查了“不是空的”这一半。另一半，“指向的值还活着”，它查不了。所以它不是对什么指针都安全。交进来的指针得指向一个还活着的东西。这一条要靠调用 `doubled` 的人保证。前面的 `read_at` 也是这样。

以 `SAFETY` 开头的注释，是很多写 Rust 的人的习惯写法。这个英文单词的意思是“安全性”。它专门用来说明“这段 `unsafe` 为什么是安全的”。写它的时候，要说出这段代码依赖的前提。说不出来，多半是还没检查够。

最后说 2024 版次的一个要求。第 2 章讲过，`cargo new` 默认用 2024 版次。

在这个版次里，`unsafe fn` 的函数体不会被自动当成 `unsafe` 块。函数体里要解引用原生指针，也得自己写上 `unsafe { }`。

不写会怎样？编译器会照常检查函数体里的每一行。看到 `unsafe { }` 外面有解引用原生指针，就给出一条警告。它不拦着，程序照样能编译。我们把上面那段代码第 4 行的 `unsafe { }` 去掉试了一次。警告的第一行是 `warning[E0133]: dereference of raw pointer is unsafe and requires unsafe block`。

为什么调用那边不写是报错，这里不写只是警告？调用 `unsafe` 函数不包 `unsafe { }`，Rust 一直当报错。`unsafe fn` 的函数体里不包 `unsafe { }` 就解引用，2024 版次只给警告。

这个警告带编号，`warning` 后面有方括号。前面“多余的 `unsafe` 块”那个警告不带。警告有的带编号，有的不带。编号是 `E0133`。同一个编号，要看它前面写的是 `error` 还是 `warning`。后面“常见的三个错误”里的 `E0133` 是报错，编译不过。这里的是警告。

所以写 `unsafe fn` 时，照上面的样子，函数体里也写上 `unsafe { }`。

### 进阶：这一章常见的三个错误

这一章的代码都很短，卡住人的常常只是一个小地方。下面三个，几乎人人都会遇到一次。前两个编译器会拦住你，第三个编译器不管，要靠自己认出来。

看报错的办法第 2 章讲过，只看三处：`error:` 那一行是结论；`-->` 那一行是地点；代码下面的箭头指出是哪个位置。下面三段都是写错的代码，看它错在哪就行。想亲眼看报错，照下面做。错误一、错误二照这三步做。错误三不要换进去运行，到那里会再说。

1. 把它换进 `hello` 项目的 `src/main.rs`。抄之前先把输入法切到英文：按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。第一行中文注释可以不打。
2. 在 `hello` 文件夹里运行 `cargo run`。
3. 看完把它换下来，再换下一段。

不打第一行注释的话，书上的行号就和屏幕对不上了。每段引文里的行号、`-->` 里的行号，在你屏幕上都会小 1。想对得上，就把注释也打上。

书上说的行号有三种，别数混了：

- “文件第 N 行”是你文件里的行号，第一行注释算第 1 行。你不打那行注释，报错里显示的行号就比书上小 1。比如书上说的是文件第 20 行，你屏幕上会是 19。
- “引文第 N 行”是说书里引的那段报错，从引文的第一行往下数，第一行算第 1 行。下面几段引文的第一行都是 `error:`。每一行都算，只有 `|` 的那一行和 `...` 那一行也算。
- `src/main.rs:7:20` 这样的一串，前一个数是文件里的行号，后一个数是这一行的第几个字符。

前两段编译不过，程序根本不会运行。cargo 最后还会多打一行 `error: could not compile …`，意思是“有错，没编译成”，不用细看。

**错误一：在 `unsafe` 块外面调用 `unsafe` 函数。** 前面讲 `get_unchecked` 时说过：调用 `unsafe` 函数，要写 `unsafe { }`。有人忘了写。忘的是文件第 7 行、调用外面那一个 `unsafe { }`。函数体里文件第 3 行那一个是写好的。这一段写错了。看它错在哪：

```rust,ignore
// Rust —— ❌ 在 unsafe 块外面调用 unsafe 函数
unsafe fn get_unchecked(values: &[i32], index: usize) -> i32 {
    unsafe { *values.as_ptr().add(index) }
}
fn main() {
    let scores = [10, 20, 30];
    println!("{}", get_unchecked(&scores, 1));
}
```

编译器报的错，只留最重要的几行：

```text
error[E0133]: call to unsafe function `get_unchecked` is unsafe and requires unsafe block
 --> src/main.rs:7:20
  |
7 |     println!("{}", get_unchecked(&scores, 1));
  |                    ^^^^^^^^^^^^^^^^^^^^^^^^^ call to unsafe function
  |
  = note: consult the function's documentation for information on how to avoid undefined behavior
```

三处：

- **结论**（引文第 1 行）：调用 `unsafe` 函数 `get_unchecked` 是不安全的，必须放进 `unsafe` 块。`requires` 是“要求”。
- **地点**（引文第 2 行）：`src/main.rs:7:20`，文件第 7 行、第 20 个字符。数字符的办法：从这一行的第一个字数起，空格、标点，每个都算一个。第 7 行开头有 4 个空格，再往后数，第 20 个字符正是 `get_unchecked` 的 `g`。
- **箭头**（引文第 4、5 行）：`^^^^` 指着 `get_unchecked(&scores, 1)` 这一次调用。后面的 `call to unsafe function` 还是“调用了 `unsafe` 函数”。

备注：引文第 7 行是 `note`，意思是“备注”。它说：去看看这个函数的文档，弄清怎样避免未定义行为。`consult` 是“查阅”，`documentation` 是“文档”。

怎么回事，怎么改：

- **为什么错**：`get_unchecked` 不检查下标。安不安全，要看调用它的人。所以 Rust 规定：调用 `unsafe` 函数的那一行，必须写在 `unsafe { }` 里。这是让你亲手写下“我知道它不安全，下标没越界我来保证”。少了这一层，就没人替这件事负责。
- **怎么改**：文件第 7 行换成 `println!("{}", unsafe { get_unchecked(&scores, 1) });`。只把那一次调用包进 `unsafe { }`。
- **改完的结果**：运行 `cargo run`，打印 `20`。这种写法把可能出事的那一小步，也就是那一次调用，圈在 `unsafe` 里。其余的都留在外面。前面的 `get` 更稳：它先检查下标有没有越界，越界了根本不进 `unsafe`。

**错误二：在 `unsafe` 块外面解引用原生指针。** 前面 `scores` 那段代码里有一行被注释掉了，就是这一个错。这里另写一段更短的，专门看它：

```rust,ignore
// Rust —— ❌ 在 unsafe 块外面解引用原生指针
fn main() {
    let score = 21;
    let pointer: *const i32 = &score;
    println!("{}", *pointer);
}
```

报错长这样，只留最重要的几行：

```text
error[E0133]: dereference of raw pointer is unsafe and requires unsafe block
 --> src/main.rs:5:20
  |
5 |     println!("{}", *pointer);
  |                    ^^^^^^^^ dereference of raw pointer
  |
  = note: raw pointers may be null, dangling or unaligned; they can violate aliasing rules and cause data races: all of these are undefined behavior
```

三处：

- **结论**（引文第 1 行）：解引用原生指针是不安全的，必须放进 `unsafe` 块。`dereference` 就是“解引用”，`raw pointer` 就是“原生指针”。
- **地点**（引文第 2 行）：文件第 5 行、第 20 个字符，正是 `*pointer` 的那个 `*`。
- **箭头**（引文第 4、5 行）：`^^^^^^^^` 指着 `*pointer`。

备注，引文第 7 行是 `note`，讲了原生指针为什么危险。翻译过来是四条：

- 它可能是空的（`null`）。
- 它指的东西可能已经没了（`dangling`）。
- 它可能违反别名规则（`aliasing rules`）。这条规则管的是：同一个值，同一时刻能有几个指针去动它。
- 它可能造成数据竞争（`cause data races`）。

这四条都是未定义行为（`undefined behavior`）。还有一个词 `unaligned`，说位置没对齐，先不用管。

两个错误的编号都是 `E0133`，结尾也一模一样：`is unsafe and requires unsafe block`，意思是“不安全，需要 `unsafe` 块”。区别在前半句。一个是 `call to unsafe function`，调用 `unsafe` 函数。一个是 `dereference of raw pointer`，解引用原生指针。先看 `error:` 那一行的前半句，就知道犯的是哪一种。

怎么回事，怎么改：

- **为什么错**：造一个原生指针是安全的，文件第 4 行没问题。顺着它读值，才是那四类操作里的第一类。它只能写在 `unsafe { }` 里。
- **怎么改**：文件第 5 行换成 `println!("{}", unsafe { *pointer });`。只把 `*pointer` 包进 `unsafe { }`。
- **改完的结果**：运行 `cargo run`，打印 `21`。这里你的承诺是：`pointer` 指的地方有一个还活着的 `i32`。它指向 `score`，`score` 还在，所以没骗编译器。

**错误三：把原生指针变成普通引用交出去。** 这一个编译器拦不住。下面这段不要换进去运行：它不会报错，只会读到一块已经还回去的内存。看它错在哪：

```rust,ignore
// Rust —— ❌ 把原生指针变成普通引用交出去：编译器不报错，可是错的
fn main() {
    let pointer: *const i32;
    {
        let score = 25;
        pointer = &score;
    }
    let score_ref: &i32 = unsafe { &*pointer };
    println!("{score_ref}");
}
```

逐行说明。行号把第一行注释算进去：

- 文件第 3 行，先造一个变量 `pointer`（指针），类型是原生指针。这时还没给它值。它写在花括号的外面，是为了活过那对花括号：等一下 `score` 没了，`pointer` 还在。
- 文件第 4 行到第 7 行是一对单独的花括号。第 7 章讲过：一个值活到它所在的那对花括号的右花括号为止。`score` 只活在这里面。文件第 6 行把它的地址记进了 `pointer`。
- 文件第 7 行，右花括号一过，`score` 被丢弃。`pointer` 还记着那个地址，可是地址上的东西已经没了。
- 文件第 8 行是错的那一步。`score_ref`（分数的引用）是这样造出来的。先看 `*pointer`：它顺着 `pointer` 走到那块地方。再在前面加 `&`：对那块地方取一个引用。`&*pointer` 不复制任何东西。造出来的引用，指着 `pointer` 指的那块地方。外面套了 `unsafe { }`，所以编译器放行了。
- 文件第 9 行，用这个引用打印。编译器相信它：引用指的东西一定还在。

怎么回事，怎么改：

- **为什么错**：普通引用是编译器替你担保的承诺。第 7.2 章讲过：引用指的东西，至少要活到这个引用不再用为止。所以东西被丢弃以后，指着它的引用就不能再用。文件第 8 行等于替编译器开了一张假担保书。它以为 `score_ref` 指的东西还活着，其实早没了。危险也从这一行漏到了 `unsafe` 外面。后面谁用 `score_ref`，都不用写 `unsafe`，也不会被拦住。第 7.2 章说的“悬垂引用”，就是这种指向已丢弃值的引用。
- **怎么改**：别把原生指针变成引用交出去。真要用指针时，要的是那个值。那就在主人被丢弃以前，顺着指针把值复制出来。主人，就是拥有这个值的那个变量，第 7 章的说法。前面的 `read_at` 只查了“空不空”，没查“还在不在”。所以它也不能随便什么指针都读：“还活着”这一条，要调用它的人保证。下面是改好的写法。把它换进 `hello` 项目的 `src/main.rs`，运行 `cargo run`。切英文输入法的办法见上面，第一行注释可以不打。

```rust
// Rust —— ✅ 真要用指针：在 score 被丢弃以前，就把值复制出来
fn main() {
    let copied;
    {
        let score = 25;
        let pointer: *const i32 = &score;
        copied = unsafe { *pointer };   // score 还活着：复制出来的是 25，不是地址
    }
    println!("{copied}");   // 25
}
```

上面这段 Rust 代码做的事，逐行说明。行号把第一行注释算进去：

- 文件第 3 行，先造一个变量 `copied`（复制出来的），先不给值。它写在花括号外面，为了活过那对花括号。
- 文件第 5 行、第 6 行，在花括号里造了 `score`，又记下它的地址。这两行和写错的那段一样。
- 文件第 7 行是关键的不同。写错的那段在这里造了一个引用，交出去的是地址。这里顺着指针读值，把值本身复制给 `copied`。这一行还在花括号里面，`score` 还活着，所以读它是安全的。`i32` 是第 7 章讲的 `Copy` 类型，复制就是照抄一份。
- 文件第 8 行，右花括号一过，`score` 被丢弃。`copied` 在花括号外面，里面已经是 25 了，不受影响。
- 文件第 9 行，打印 `copied`。运行 `cargo run`，打印 `25`。

记住两条：

- 读原生指针的那一步留在 `unsafe` 里，旁边写明它为什么安全。
- 要把结果交给别人，交值，别交引用。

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

### 进阶：把一个对象交给 Rust

前面导出的都是函数：收数字和字符串，交回数字和字符串。可是 JavaScript 里，数据常常装在对象里。一个“分数”对象，有名字，有得分，有加分。这一节看它怎样交给 Rust。

先说清楚要用到什么。下面的 Rust 代码要用到前面“安装工具”那一节装好的四样东西。没装的话先回去装。四样是：

- Wasm 编译目标。
- `wasm-pack`。
- `hello_wasm` 项目。
- 照那一节写好的 `Cargo.toml`。

这些 Rust 代码写在 `hello_wasm` 的 `src/lib.rs` 里，不是 `hello` 项目的 `main.rs`。这一节先只看代码，不用试。想亲手试，做法写在后面第三道练习里。就是“导出一个可能‘没有结果’的函数”那道，第 6 步到第 15 步。只是把 `main.js` 里导入的名字和调用的函数，换成这一节的。

先看只用 JavaScript 写的版本。用一个类把“名字、得分、加分”装在一起：

```js
// JavaScript —— 用一个类把“名字、得分、加分”装在一起
class Score {
  constructor(name, points, bonus) {
    this.name = name;
    this.points = points;
    this.bonus = bonus;               // 没有加分时，这里是 undefined
  }
  total() {
    return this.points + (this.bonus ?? 0);   // ??：左边是 null 或 undefined 时，改用右边的值
  }
}
```

上面这段 JavaScript 代码做的事：`class Score { … }` 定义了一个类，第 5 章见过。`constructor` 是构造函数：用 `new Score(…)` 造新对象时运行它。它收到三个值，存成这个对象的三个属性。属性就是对象里的一个值。`this` 指调用这个方法的那个对象。在 `constructor` 里，它就是正在造的这个对象。`total()`（总分）是一个方法。`??` 第 2 章见过：左边的值是 `null` 或 `undefined` 时，改用右边的值。所以 `total()` 把没有的加分当成 `0`。

用它只要两行，接在上面那个类的后面，写在同一个 `.js` 文件里。`const score = new Score("Ada", 90, undefined);` 造出一个对象，交给 `score`。第三个参数是 `undefined`，表示“没有加分”。然后 `console.log(score.name, score.total());` 读出属性、调用方法。打印 `Ada 90`。怎么运行这样的文件，写在刚才那道练习的第 12 步到第 15 步。现在不用试。

JavaScript 里装在一个对象里的几样数据，到了 Rust 里就是一个结构体。第 5 章讲过结构体。给它标上 `#[wasm_bindgen]`，它就能在 Rust 和 JavaScript 之间传来传去。到了 JavaScript 那边，它变成一个类。Rust 这边分三段看。三段要一起写进同一个 `src/lib.rs`：第一段在最上面，第二段、第三段接在它后面。

第一段，结构体本身：

```rust
// Rust —— src/lib.rs：标了 #[wasm_bindgen] 的结构体，到了 JavaScript 里就是一个类
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Score {
    name: String,
    points: f64,
    bonus: Option<f64>,       // 没有加分就是 None
}
```

上面这段 Rust 代码做的事：第 2 行的 `use` 是“请进来”，第 13 章讲过。`prelude` 是 wasm_bindgen 里放常用名字的地方，像专门放常用工具的一个抽屉。结尾的 `*` 是“全部”。合起来：把那一抽屉的名字全部请进来。第 5 行到第 9 行，`Score`（分数）有三个字段。它们和 JavaScript 那个类的三个属性一一对应。`name` 是名字，`points` 是得分，`bonus` 是加分。`bonus` 的类型是 `Option<f64>`：`Some(2.5)` 到了 JavaScript 里是 `2.5`，`None` 是 `undefined`。反过来，JavaScript 传来的 `undefined` 和 `null` 都会变成 `None`。这是前面“导出一个函数”那一节讲过的规矩，结构体的字段也照它办。结构体要写 `pub`，和导出的函数一样。

第二段，构造函数，和一个读属性的方法。接在第一段后面：

```rust,ignore
// Rust —— 挂方法的 impl 块，上面也要标一次 #[wasm_bindgen]
#[wasm_bindgen]
impl Score {
    #[wasm_bindgen(constructor)]           // 让 JavaScript 能用 new Score(…) 造它
    pub fn new(name: String, points: f64, bonus: Option<f64>) -> Score {
        Score { name, points, bonus }
    }
    #[wasm_bindgen(getter)]                // 变成 JavaScript 里只能读的属性 score.name
    pub fn name(&self) -> String {
        self.name.clone()                  // 字符串要复制一份才能交出去
    }
}
```

上面这段 Rust 代码做的事，一样一样说：

- `impl` 块是“给一个类型写方法的地方”，第 5 章讲过。它上面也要标一次 `#[wasm_bindgen]`。
- 标注可以带选项。`#[wasm_bindgen(constructor)]` 括号里的 `constructor` 就是选项。它的意思是：让这个方法变成 JavaScript 那边的构造函数。
- JavaScript 里的 `new Score("Ada", 90, undefined)`，开头的 `new` 是 JavaScript 的关键字。它的意思是“照这个类造一个对象”。它造对象时调用的，就是 Rust 这个也叫 `new` 的方法。
- `Score { name, points, bonus }` 造出一个新的 `Score`。字段名和变量名相同时写一次就行。它等于 `Score { name: name, points: points, bonus: bonus }`。
- `#[wasm_bindgen(getter)]` 的选项是 `getter`。它的意思是：把方法变成 JavaScript 里只能读的属性。`score.name` 调用的就是它。
- 方法叫 `name`，字段也叫 `name`。`self.name` 后面没有括号，说的是字段。要调用方法才写 `self.name()`。
- 字段是一个 `String`，要复制一份才能交出去，所以写 `self.name.clone()`。

第三段，一个普通的方法。也接在后面：

```rust,ignore
// Rust —— 每个要交给 JavaScript 的方法，自己也要标一次 #[wasm_bindgen]
#[wasm_bindgen]
impl Score {
    #[wasm_bindgen]
    pub fn total(&self) -> f64 {
        self.points + self.bonus.unwrap_or(0.0)
    }
}
```

上面这段 Rust 代码做的事：`total` 是普通的方法。想让 JavaScript 调用它，就要给它也标一次 `#[wasm_bindgen]`。`unwrap_or(0.0)` 的意思是“有加分就用，没有就当 `0`”，和 JavaScript 的 `?? 0` 一样。这里又写了一个 `impl Score` 块。同一个类型可以有好几个 `impl` 块。两个都标 `#[wasm_bindgen]`，接在一起抄没问题。照抄就行，不用合并。

现在 JavaScript 那边可以这样用：

```js
// JavaScript —— 同样的几行，这一次 Score 是 Rust 写的
import init, { Score } from "./pkg/hello_wasm.js";

await init();
const score = new Score("Ada", 90, undefined);
console.log(score.name, score.total());   // Ada 90
```

上面这段 JavaScript 代码做的事：`import` 从 `pkg` 文件夹里拿来两个东西。一个是 `init`，一个是 `Score`，都在 `hello_wasm.js` 里。`await init()` 把模块启动起来，和前面“导出一个函数”那一节一样。然后 `new Score("Ada", 90, undefined)` 造出一个对象。这次造出来的东西住在 Rust 那边的内存里。JavaScript 这边的 `score` 只是一个指向它的句柄。句柄（handle）是“拿着它才能对某个东西下指令”的值，第 13 章讲过。拿着 `score`，你才能对 Rust 那边的那个对象下指令，但看不到它里面。读 `score.name`，Rust 要把字符串复制一份交过来。打印出来和前面 JavaScript 的类一模一样：`Ada 90`。

最后说一个最容易漏的地方：结构体上面那一个 `#[wasm_bindgen]`。函数上标了，结构体上忘了标，编译会报一条很难懂的错。想亲眼看，把 `hello_wasm` 的 `src/lib.rs` 临时换成下面这段。它只有一个结构体和一个函数，结构体上面故意没标。这一段写错了。看它错在哪：

```rust,ignore
// Rust —— ❌ 函数标了 #[wasm_bindgen]，结构体没标
use wasm_bindgen::prelude::*;
pub struct Score {
    name: String,
    points: f64,
    bonus: Option<f64>,       // 没有加分就是 None
}
#[wasm_bindgen]
pub fn describe(score: &Score) -> String {
    format!("{}: {}", score.name, score.points)
}
```

在 `hello_wasm` 文件夹里运行 `cargo check`。在 `hello_wasm` 里开终端的办法：用文件资源管理器打开它，在地址栏输入 `powershell`，按回车。第 2 章这样做过。`cargo check` 只检查，不生成东西，第 2 章讲过。报错里全是看不懂的名词，没关系。只留最重要的几行，中间省略的用 `...` 表示：

```text
error[E0277]: the trait bound `Score: RefFromWasmAbi` is not satisfied
 --> src/lib.rs:8:1
  |
8 | #[wasm_bindgen]
  | ^^^^^^^^^^^^^^^ unsatisfied trait bound
...
help: the trait `RefFromWasmAbi` is not implemented for `Score`
 --> src/lib.rs:3:1
```

按三处来看。引文第 N 行，是从引文的第一行往下数的，第一行算第 1 行。每一行都算，只有 `|` 的那一行和 `...` 那一行也算：

- **结论**（引文第 1 行）：`Score` 缺了一样叫 `RefFromWasmAbi` 的能力。`E0277` 是第 6 章见过的那类错误：一个类型没有实现某个 trait（能力清单）。
- **地点**（引文第 2 行）：文件第 8 行、第 1 个字符，就是 `#[wasm_bindgen]` 的 `#`。
- **箭头**（引文第 5 行）：`^^^^` 指着引文第 4 行照抄的那行代码。那行就是文件第 8 行的 `#[wasm_bindgen]`。错在这里被发现，可病根不在这里。

引文第 7、8 两行是一组。第 7 行是 `help`，意思是“帮助”。它说 `Score` 没有 `RefFromWasmAbi` 这项能力。第 8 行紧跟着一个地点：文件第 3 行，`pub struct Score {`。编译器真实的输出就是这样：`help` 后面直接跟一个 `-->` 地点，它在提示该去哪里补。把这两处连起来读，就是原因。

- **为什么错**：函数上的 `#[wasm_bindgen]` 会给函数用到的每一种类型准备“怎样翻译”的代码。整数、字符串、`Option` 它天生就认识。你自己定义的结构体，要靠结构体上面的那一个标注，它才知道该怎么翻译。少了那一个，`Score` 就成了一种“不会翻译”的类型。
- **怎么改**：在文件第 3 行的上面加上 `#[wasm_bindgen]`，再运行 `cargo check`。这条错就没了。可能还会有一两条警告，比如哪个依赖没用上，不用管。看完把 `lib.rs` 换成前面正确的三段：第一段、第二段、第三段，从上到下接在一起。

还有一个一眼就懂的报错：`error: can only #[wasm_bindgen] public functions`。意思是导出的函数忘了写 `pub`。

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

<details>
<summary><strong>🏋️ 练习二：给不检查下标的函数写一个安全包装</strong>（点击展开）</summary>

**挑战**：下面的 `swap_unchecked`（不检查的互换）能互换一个数组里两个位置上的值。可它不检查下标有没有越界，所以是 `unsafe fn`。请给它写一个安全的包装函数 `swap`。包装函数的意思是：把不安全的那个包起来，先做检查，再调用它。`swap` 的规矩是：两个下标都在范围内才互换，交回 `true`。有一个越界就什么都不做，交回 `false`。

1. 在 `hello` 项目里做。`cd hello` 的意思是进入 `hello` 文件夹，第 2 章讲过。提示符的最后要是 `hello`，不是的话先 `cd hello`。终端停在别的文件夹，就用第 2 章的办法。用文件资源管理器打开 `hello`，在地址栏输入 `powershell`，按回车。先把输入法切到英文：按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。
2. 把 `src/main.rs` 换成下面的骨架。骨架有两段，接在一起。把三处 `/*  */` 换成真正的代码。骨架里的中文注释建议照打，不然下面说的行号会对不上。

```rust,ignore
// Rust —— 骨架第一段：swap_unchecked 是给定的；swap 里有空位，请你填
unsafe fn swap_unchecked(values: &mut [i32], a: usize, b: usize) {
    unsafe { std::ptr::swap(values.as_mut_ptr().add(a), values.as_mut_ptr().add(b)) }
}
fn swap(values: &mut [i32], a: usize, b: usize) -> bool {
    if a >= values.len() || /* (1) b 也越界 */ {
        return false;
    }
    // SAFETY: 上面检查过，a 和 b 都在范围内
    /* (2) 在 unsafe { } 里调用 swap_unchecked(values, a, b)，后面加分号 */
    true
}
```

```rust,ignore
// Rust —— 骨架第二段：main
fn main() {
    let mut scores = [10, 20, 30, 40];
    /* (3) 打印 swap(&mut scores, 0, 3) 的返回值 */
    println!("{}", swap(&mut scores, 1, 9));
    println!("{scores:?}");
}
```

3. `/*  */` 平时是注释的写法，这里当成留给你的空位：整个删掉，把代码写在那里。空位 (1) 在一行的中间。删掉它以后，前面的 `||` 和后面的 `{` 都要留着。
4. 先看懂给定的部分。行号把每段的第一行注释算进去：
   - 第一段第 2 行，`unsafe fn swap_unchecked` 收三个参数。`values` 是一个可变切片，也就是借来的一段、允许改，第 7 章讲过。`a` 和 `b` 是两个下标。它不交回值，所以没写 `-> 类型`。
   - 第一段第 3 行，`values.as_mut_ptr()` 读出第一个元素的地址，这一步是安全的。`.add(a)` 把地址往后挪 `a` 格，它不检查越界。`std::ptr::swap` 也不检查地址对不对，它是一个 `unsafe` 函数。调用它们要写 `unsafe { }`，这是前面讲的规矩。这一行骨架里已经写好了，不用改。
   - 第一段第 5 行，`swap` 的返回类型是 `bool`，只有 `true` 和 `false` 两个值。
   - 第一段第 6 行，`a >= values.len()` 是“`a` 超出了范围”。写 `>=`，不写 `>`，是因为数组长度是 4，合法的下标是 0 到 3。下标等于 4 就已经越界了。`||` 读作“或者”，第 4 章讲过。两个条件有一个成立，就 `return false`。
   - 第一段第 9 行，`// SAFETY:` 开头的注释，是说给看代码的人听的：下面那行 `unsafe` 为什么安全。前面的选读讲过它。
   - 第一段第 11 行的 `true` 后面没有分号。它是函数交出去的值。第 4 章讲过：要把值交给外面的那一行，不加分号。
   - 第二段第 5 行，`&mut scores` 把数组借出去、允许改，第 7 章讲过。交到函数里，它就是那个可变切片。
5. 提示，分三处：
   - **(1)** 照着 `||` 前面那一半写。把 `a` 换成 `b`，别的字都不动。
   - **(2)** 写 `unsafe { swap_unchecked(values, a, b) };`。它是 `swap` 里唯一的 `unsafe` 块，只包住一次调用。
   - **(3)** 照着第二段第 5 行的 `println!` 写，把两个下标换成 `0` 和 `3`。
6. 运行 `cargo run`。应该打印三行：`true`、`false`、`[40, 20, 30, 10]`。想一想：第一次返回 `true`，下标 0 和 3 上的值互换了。第二次返回 `false`，下标 9 越界，数组没有动。
7. 想一想：要是删掉第一段第 6 行到第 8 行的检查，会怎样？`swap` 就成了“谁来调用都可能出事”的函数。可它没标 `unsafe`，编译器不会提醒调用的人。这就是为什么检查一定要留在包装函数里。
8. 再想一想：要是在 `main` 里绕过 `swap`，直接调用 `swap_unchecked(&mut scores, 1, 9)` 呢？这次调用得写在 `unsafe { }` 里，编译器才放行。运行的时候，程序会去动一块不属于这个数组的地方。这就是未定义行为。不要真的试。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 参考答案第一段：检查在外面，unsafe 只包住那一次调用
unsafe fn swap_unchecked(values: &mut [i32], a: usize, b: usize) {
    unsafe { std::ptr::swap(values.as_mut_ptr().add(a), values.as_mut_ptr().add(b)) }
}
fn swap(values: &mut [i32], a: usize, b: usize) -> bool {
    if a >= values.len() || b >= values.len() {
        return false;
    }
    // SAFETY: 上面检查过，a 和 b 都在范围内
    unsafe { swap_unchecked(values, a, b) };
    true
}
```

```rust,ignore
// Rust —— 参考答案第二段
fn main() {
    let mut scores = [10, 20, 30, 40];
    println!("{}", swap(&mut scores, 0, 3));   // true
    println!("{}", swap(&mut scores, 1, 9));   // false
    println!("{scores:?}");                    // [40, 20, 30, 10]
}
```

这份答案做的事：`swap` 是安全函数，谁来调用都不会出事。越界的情况在进 `unsafe` 之前就返回了 `false`。`swap` 里那行 `SAFETY` 注释说出了这次调用依赖的前提。兑现这个前提的，正是它上面那个 `if`。

**关键要点**：安全包装的套路是固定的。先在 `unsafe` 外面检查所有条件。再用很短的 `unsafe { }` 调用那个 `unsafe` 函数。旁边写一行 `SAFETY` 注释，说明它为什么安全。

</details>
</details>

<details>
<summary><strong>🏋️ 练习三：导出一个可能“没有结果”的函数</strong>（点击展开）</summary>

**挑战**：导出一个函数，找出一句话里第一个以某个字母开头的单词。JavaScript 这样调用它：`firstWordStarting("rust is fun", "i")`。得到 `"is"`。要是找不到，比如 `firstWordStarting("rust is fun", "z")`，得到 `undefined`。

1. 先在 `hello` 项目里把函数写好、测好。这一步只用 `cargo run`，不用 WebAssembly 的工具。提示符的最后要是 `hello`，不是的话先 `cd hello`。先把输入法切到英文，办法见练习二第 1 步。
2. 把 `src/main.rs` 换成下面的骨架。把两处 `/*  */` 换成真正的代码。空位的意思和练习二一样：整个删掉，把代码写在那里。

```rust,ignore
// Rust —— 骨架：在 hello 项目里先写好、测好
fn first_word_starting(sentence: &str, letter: &str) -> Option<String> {
    sentence
        .split_whitespace()
        .find(|word| /* (1) 条件：word 以 letter 开头 */)
        .map(|word| /* (2) 把 word 变成 String */)
}
fn main() {
    println!("{:?}", first_word_starting("rust is fun", "i"));   // Some("is")
    println!("{:?}", first_word_starting("rust is fun", "z"));   // None
}
```

3. 先看懂给定的部分。行号把第一行注释算进去：
   - 第 2 行，`first_word_starting`（第一个以……开头的单词）收两个 `&str`：`sentence`（句子）和 `letter`（字母）。它交回 `Option<String>`：找到了是 `Some(单词)`，没找到是 `None`。
   - 第 3 行到第 6 行是一整句，从上往下读。第 4 行的 `split_whitespace()` 把句子按空白切成一个个单词，第 7.2 章的例子里用过它。
   - 第 5 行，`find` 取出第一个让条件成立的单词，交回 `Option`，第 12 章讲过。`|word| …` 是闭包，`word`（单词）是正在看的那个单词。
   - 第 6 行，`map` 把取出的单词变成别的东西。这里的 `map` 是 `Option` 上的 `map`，第 6 章讲过：有值就变，`None` 就还是 `None`。它不是第 12 章迭代器的 `map`，后面不用再接 `.collect()`。
4. 提示，分两处：
   - **(1)** 要判断的是“`word` 是不是以 `letter` 开头”。字符串有一个方法叫 `starts_with`，意思是“以……开头”。括号里写要比对的那段文字。想一想该写什么。
   - **(2)** 写 `word.to_string()`。`find` 给的是 `Option<&str>`。能交给 JavaScript 的是 `Option<String>`，前面“导出一个函数”那一节讲过。`to_string()` 是第 3 章的方法，把 `&str` 变成 `String`。
5. 运行 `cargo run`。应该打印 `Some("is")` 和 `None`，各占一行。
6. 第二步，把它导出给 JavaScript。这一步要用到前面“安装工具”那一节装好的四样东西。没装好先回去装。四样是：
   - Wasm 编译目标。
   - `wasm-pack`。
   - 建好的 `hello_wasm` 项目。
   - 照那一节写好的 `Cargo.toml`。
7. 先说 `hello_wasm` 建在哪。你的终端现在停在 `hello` 里，别在这里建。先 `cd ..`，回到上一级文件夹，就是当初运行 `cargo new hello` 的地方。提示符的最后不该再有 `hello`。已经建对位置的，跳过这一步。没建的话，在那里运行下面两条命令。第一条给编译器加上 Wasm 编译目标。`rustup` 是当初装 Rust 用的那个工具，第 2 章讲过。装的时候它会打印几行 `info:` 开头的英文，说的是正在下载、正在安装。已经装过的，它只打印一行带 `up to date` 的话，意思是“已经是最新”。第二条建好 `hello_wasm` 项目。它和 `hello` 并排。在 `hello` 里面建的话会出事。cargo 会把它当成 `hello` 项目的一部分，报一个带 workspace 这个词的错。

```bash
$ rustup target add wasm32-unknown-unknown
$ cargo new --lib hello_wasm
```

8. 再装 `wasm-pack`。“安装工具”那一节用的是 `cargo install wasm-pack`。它要自己编译，很慢，容易失败。Windows 上先用 `npm install -g wasm-pack`。它直接下载做好的，快。`-g` 的意思是装给这台电脑的所有项目用，不只这一个项目。`npm install` 失败的话，先读终端里的红字。说找不到 npm，是没装 Node，回第 2 章装。说网络超时，换个网络再试。还不行，才用 `cargo install wasm-pack`，耐心等。装好了，这个旧终端可能还说找不到 `wasm-pack`。没关系，下一步会开一个新终端。
9. 打开 `hello_wasm` 文件夹里的 `Cargo.toml`，用编辑 `main.rs` 的那个编辑器打开。它是往里加，不是重写。`[package]` 那一段留着不动。在它下面加一节 `[lib]`，里面一行 `crate-type = ["cdylib"]`。文件里已经有一行 `[dependencies]`，在它下面填两行：`wasm-bindgen = "0.2"` 和 `js-sys = "0.3"`。不要再写第二个 `[dependencies]`。样子照“安装工具”那一节的代码框。
10. 打开 `hello_wasm` 的 `src/lib.rs`，把里面原来的内容全部删掉。`cargo new --lib` 在里面写了一个示例函数 `add` 和一段测试，这题用不到。先把输入法切到英文。然后把第一步写好的函数抄进去，去掉 `main` 函数。再改三个地方。`fn` 前面加 `pub`，导出的函数必须是公开的。文件最上面加 `use wasm_bindgen::prelude::*;`。`fn` 的上一行加 `#[wasm_bindgen(js_name = "firstWordStarting")]`。改好的整个文件，就是下面参考答案里的“第二步”。第一行的中文注释可以不打。
11. 构建。用文件资源管理器打开 `hello_wasm` 文件夹，在地址栏输入 `powershell`，按回车。终端就开在这个文件夹里了，第 2 章这样做过。这是一个新窗口。前面那个旧终端先不管它。后面说的“终端”，都是这个新窗口。提示符的最后是 `hello_wasm`，就对了。照前面“构建并调用模块”那一节运行：

```bash
$ wasm-pack build --target web
```

   第一次要等一阵子。做完时，最后几行里有一句带 `Your wasm pkg is ready to publish` 的话，意思是“你的 wasm 包做好了”。做完以后，`hello_wasm` 文件夹里多出一个 `pkg` 文件夹，和 `src` 并排。要是终端说找不到 `wasm-pack`，把这个窗口关掉，照上面的办法重新开一个，再运行一次。
12. 在 `hello_wasm` 文件夹里（和 `src` 并排）新建两个文件：`main.js` 和 `index.html`。先把输入法切到英文。新建文件有两种办法：
   - 用 VS Code：先点“文件”→“打开文件夹”，选中 `hello_wasm`。然后在左边资源管理器里右键点 `hello_wasm` 文件夹，选“新建文件”，打 `main.js`，回车。
   - 用记事本：先把内容打好。再点“文件”→“另存为”。“保存类型”选“所有文件”。文件名打 `main.js`，保存到 `hello_wasm` 文件夹。不选“所有文件”，它会存成 `main.js.txt`。

   存完检查一下：在资源管理器里点“查看”→“显示”，勾上“文件扩展名”。看到的文件名应该是 `main.js`，后面没有 `.txt`。`main.js` 的内容照前面“导出一个函数”那一节的 `main.js` 写，只换导入的名字和调用的函数。第一行的中文注释可以不打：

```js
// main.js —— 和 pkg 文件夹并排
import init, { firstWordStarting } from "./pkg/hello_wasm.js";

await init();
console.log(firstWordStarting("rust is fun", "i"));   // is
console.log(firstWordStarting("rust is fun", "z"));   // undefined
```

13. `index.html` 是网页本身，用同样的办法新建，照着抄。别的行先不用管，只要认得第 8 行：它是让网页去加载 `main.js`。

```html
<!DOCTYPE html>
<html>
  <head>
    <meta charset="utf-8">
    <title>hello_wasm</title>
  </head>
  <body>
    <script type="module" src="./main.js"></script>
  </body>
</html>
```

14. 开本地服务器。前面“构建并调用模块”那一节说过，这样的网页不能双击打开，要用一个小服务器打开。在第 11 步那个终端里运行（提示符的最后要是 `hello_wasm`）：

```bash
$ npx serve
```

   `npx` 是 npm 自带的命令，第 8.1 章讲过，用来临时运行一个包里的程序。第一次用，它可能问你要不要下载，按 `y` 再按回车。然后它打印两个网址，一个标着 `Local`，一个标着 `Network`。看 `Local` 那个，比如 `http://localhost:3000`。你的电脑上后面的数字可能不一样，以它打印的为准。
15. 看结果。用浏览器打开 `Local` 那个网址，后面加上 `/index.html`，比如 `http://localhost:3000/index.html`。页面是空白的，这正常。按 F12 打开浏览器的开发者工具，点“控制台”（Console）那一页。那里应该有两行：`is` 和 `undefined`。看完在这个终端里按 Ctrl+C。PowerShell 可能问“终止批处理操作吗 (Y/N)?”。这时按 `Y` 再回车，服务器就停了。

<details>
<summary>🔑 参考答案</summary>

第一步的答案，在 `hello` 项目里：

```rust
// Rust —— 一个返回 Option<String> 的函数
fn first_word_starting(sentence: &str, letter: &str) -> Option<String> {
    sentence
        .split_whitespace()
        .find(|word| word.starts_with(letter))
        .map(|word| word.to_string())
}
fn main() {
    println!("{:?}", first_word_starting("rust is fun", "i"));   // Some("is")
    println!("{:?}", first_word_starting("rust is fun", "z"));   // None
}
```

这份答案做的事：`split_whitespace()` 把句子拆成单词。`find` 取出第一个以 `letter` 开头的单词，找不到就是 `None`。`map` 把单词变成 `String`。

第二步的答案，`hello_wasm` 的整个 `src/lib.rs`：

```rust
// Rust —— src/lib.rs：一个返回 Option<String> 的导出函数
use wasm_bindgen::prelude::*;

#[wasm_bindgen(js_name = "firstWordStarting")]
pub fn first_word_starting(sentence: &str, letter: &str) -> Option<String> {
    sentence
        .split_whitespace()
        .find(|word| word.starts_with(letter))
        .map(|word| word.to_string())
}
```

上面这段 Rust 代码做的事：`js_name` 是给 JavaScript 那边起的名字。前面银行卡号那道练习用过它。`pub` 让函数可以被导出。返回类型是 `Option<String>`，所以 `None` 到了 JavaScript 那边就是 `undefined`。谁都不用抛出异常。

**关键要点**：`Option<T>` 是跨边界表示“可能没有”的办法。Rust 这边交回 `None`，JavaScript 那边收到 `undefined`。

</details>
</details>

***
