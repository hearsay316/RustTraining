### 不安全的 Rust（unsafe） {#unsafe-rust}

> **你将学到什么：** 什么时候该用 `unsafe`、怎样用——解引用裸指针；用 FFI（Foreign Function Interface，外部函数接口）从 Rust 调用 C，也从 C 调用 Rust；用 `CString`/`CStr` 在两种语言之间传递字符串；还有怎样给不安全的代码包上一层安全的壳。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **`unsafe`**：拆掉安全护栏的一小块地方。平时由编译器替你把关；写上 `unsafe`，把关的人就换成你自己，出了问题你自己负责。
> - **裸指针（raw pointer）**：一个直接记着“数据放在内存的哪个位置”的值。写法是 `*const T`（只读）或 `*mut T`（可写）。它和 C 里的指针差不多，没有任何安全保证。
> - **解引用（dereference）**：按指针记着的地址，到那个位置把数据取出来（或者往那里写数据）。代码里写作 `*p`。
> - **静态变量（static）**：在程序运行的整个期间都存在、可以全局访问的变量。
> - **FFI（Foreign Function Interface，外部函数接口）**：让用不同语言写的代码互相调用的一套办法。这一章里，主要是 Rust 和 C 之间的互相调用。
> - **不变量（invariant）**：一段代码要正常工作，必须始终成立的条件。比如“这个指针指向的内存还没有被回收”。

先打个比方。

> **💡 生活比喻**
> 把一个 Rust 程序想成一节实验课。平时每一步操作都隔着防护罩进行，旁边还有老师盯着：这样操作行，那样操作不行。这就是编译器在替你把关。
>
> 可是有些事隔着防护罩做不了，比如要和隔壁班（用 C 语言写的程序）直接交接东西。这时你可以打开一个小口，对老师说：“这几步我自己负责。”老师就不再检查这个口子里的那几步操作，但也不会替你兜底：一旦出了事，责任在你。
>
> 对应到程序里：防护罩和老师，是编译器的安全检查；打开的小口，就是 `unsafe`。口子应该开得越小越好，还要说清楚“我凭什么认为这样是安全的”，这就是这一章里反复见到的 Safety 注释。

- ```unsafe``` 解锁的是一些功能，Rust 编译器平时不允许使用它们
    - 解引用裸指针
    - 访问**可变**的静态变量
    - Rust 官方教程里讲 `unsafe` 的那一章：https://doc.rust-lang.org/book/ch19-01-unsafe-rust.html
- 能力越大，责任越大
    - ```unsafe``` 是在对编译器说：“我，程序员，来负责守住那些不变量——平时它们是由编译器保证的”
    - 你必须保证：可变引用和不可变引用不互为别名，没有悬垂指针，没有无效的引用，等等
    - ```unsafe``` 的使用范围，应该缩小到尽可能小的范围
    - 所有用到 ```unsafe``` 的代码，都应该配一条“安全性说明”注释，写清楚它做了哪些假设

> **📖 名词解释**
> - **别名（alias）**：两个指针或引用指向内存里的同一个位置，它们就互为别名。第 7 章讲过借用规则：同一个位置上，要么只让一个人可写借用（`&mut T`），要么让大家一起只读借用（`&T`），两种不能同时存在。
> - **悬垂指针（dangling pointer）**：指向一块已经被回收、不能再用的内存的指针。
> - **引用（reference）**：Rust 里“有安全保证的地址”，写成 `&T`（只读）或 `&mut T`（可写）。编译器保证它指向的东西还活着，而且在用它的时候不会被别人改掉。

换成大白话：在安全的 Rust 里，上面这些条件都由编译器替你检查，检查不过就不给编译。写上 `unsafe`，等于签了一份声明：“这里面的这几步，不用编译器管，我自己保证它们是对的。”编译器就真的不再检查这几步，写错了它也不会提醒你。

还有一点要知道：`unsafe` 并没有把编译器的其他检查都关掉。它只是放行了平时不让做的几件事（比如解引用裸指针）；这几件事之外，类型检查、借用检查照常进行。

### 不安全的 Rust：几个例子

先打个比方。

> **💡 生活比喻**
> 把内存想成一条很长的小区街道，每个门牌号就是一个地址。
>
> Rust 的引用（比如 `&a`）像一张在物业登记过的门牌条：物业（编译器）确认过这家确实有人，而且你拿着条子的这段时间，这家不会被拆，也不会有别人闯进去改东西。
>
> 裸指针（比如 `*const u32`、`*mut u32`）只是一张随手写的门牌条：可能是空白的（NULL，空指针），可能那户人家早就搬走了（悬垂指针），甚至可能是你凭空编的一个门牌号。照着条子找上门去取东西，就叫解引用。空白条子、编造的门牌号，物业一律不认，所以“照着裸指针上门”这件事只能写在 `unsafe` 里，意思是你自己担保：这家没问题。
>
> 对应到程序里：街道是内存；门牌号是地址；登记过的门牌条是引用；随手写的门牌条是裸指针；上门取东西或改东西，是解引用。

```rust
unsafe fn harmless() {}
fn main() {
    // Safety: 我们调用的是一个无害的 unsafe 函数
    unsafe {
        harmless();
    }
    let a = 42u32;
    let p = &a as *const u32;
    // Safety: p 是一个有效的指针，它指向的变量在这期间一直在作用域里
    unsafe {
        println!("{}", *p);
    }
    // Safety: 其实并不安全；只是为了演示
    let dangerous_buffer = 0xb8000 as *mut u32;
    unsafe {
        println!("About to go kaboom!!!");
        *dangerous_buffer = 0; // 在大多数现代电脑上，这一行会引发段错误（SEGV）
    }
}
```

这个例子里有三段：前两段是安全的写法，第三段是故意的反面教材：

- 第一段：调用 `harmless()`。它是一个 `unsafe` 函数（函数名前面标着 `unsafe fn`），调用它必须放进 `unsafe` 块里。
- 第二段：`&a as *const u32` 把变量 `a` 的引用转成一个裸指针 `p`；`println!("{}", *p)` 里的 `*p` 就是解引用。因为变量 `a` 一直活到 `main` 函数结束，所以这次解引用没问题。
- 第三段：`0xb8000 as *mut u32` 把一个数字硬当成地址，造出一个裸指针，再往那个地址写 `0`。程序从来没有在这个地址上申请过内存。按原文注释的说法，在大多数现代电脑上，这一行会让程序出**段错误**（segmentation fault，SEGV），程序当场崩溃。

要注意的是：第二段和第三段的写法几乎一样，编译器两段都不拦。区别只在于地址是真的还是假的，而这件事编译器查不出来，只能靠你自己保证。所以说，“能编译通过”不等于“安全”。

> **📖 名词解释**
> - **段错误（segmentation fault，SEGV）**：程序去碰了不允许它访问的内存地址，操作系统当场把程序终止。表现就是程序突然崩溃。
> - **作用域（scope）**：一个变量从创建到被销毁的那段代码范围。

### 简单的 FFI 例子（Rust 写的库函数，交给 C 去调用） {#simple-ffi-example-rust-library-function-consumed-by-c}

## FFI 字符串：`CString` 和 `CStr`

先打个比方。

> **💡 生活比喻**
> Rust 的字符串和 C 的字符串，像两份记法不同的名单。Rust 的 `String` 和 `&str` 自带一把尺子：它知道“我有多长”，所以到哪里为止，不用另外做记号。C 的字符串没有这把尺子，它靠的是在末尾画一个句号：一个值为 0 的字节，叫**空字符**（null terminator，写成 `\0`）。读到句号，就知道到头了。
>
> 所以两边不能把名单直接递给对方。`CString` 好比照着 Rust 的名单，重新抄一份“带句号”的版本交给 C，这张新抄的纸归你自己所有（own，拥有）。`CStr` 好比 C 那边递过来的、带句号的名单，你只是借来看一看（borrow，借用），纸还是人家的。
>
> 对应到程序里：名单是字符串；尺子是 Rust 字符串里记着的长度；句号是结尾的空字符；重新抄的那份是 `CString`；借来看的那份是 `CStr`。

FFI 是 **外部函数接口**（Foreign Function Interface）的缩写：它是一套办法，Rust 用它来调用用别的语言（比如 C）写的函数，反过来也一样。

和 C 代码打交道时，Rust 的 `String` 和 `&str` 类型（它们是 UTF-8 编码的文本，结尾没有空字符）和 C 字符串（结尾带空字符的字节数组）并不能直接兼容。为了这件事，Rust 在 `std::ffi` 模块里提供了 `CString`（自己拥有数据）和 `CStr`（借来的）：

| 类型 | 相当于 | 什么时候用 |
|------|-------------|----------|
| `CString` | `String`（自己拥有数据） | 用 Rust 的数据造一个 C 字符串 |
| `&CStr` | `&str`（借来的） | 从别的语言的代码那里接收一个 C 字符串 |

```rust
use std::ffi::{CString, CStr};
use std::os::raw::c_char;

fn demo_ffi_strings() {
    // 造一个 C 能认的字符串（Rust 会在结尾补上空字符）
    let c_string = CString::new("Hello from Rust").expect("CString::new failed");
    let ptr: *const c_char = c_string.as_ptr();

    // 把 C 字符串变回 Rust 字符串（这一步是 unsafe 的，因为我们只能相信这个指针）
    // Safety: ptr 是有效的，而且指向的内容以空字符结尾（就是我们上面刚造出来的那个）
    let back_to_rust: &CStr = unsafe { CStr::from_ptr(ptr) };
    let rust_str: &str = back_to_rust.to_str().expect("Invalid UTF-8");
    println!("{}", rust_str);
}
```

这段代码走了一个来回：`CString::new("Hello from Rust")` 造出一个 C 能认的字符串，结尾自动补上空字符；`c_string.as_ptr()` 取出它的起始地址，存进 `ptr`；`CStr::from_ptr(ptr)` 再从这个地址读出一个 `CStr`；`to_str()` 把它转成 Rust 的 `&str`，最后打印出来，打印的内容还是 `Hello from Rust`。

为什么 `CStr::from_ptr` 要放在 `unsafe` 里？因为它只拿到一个地址，只能选择相信“那里真的有一串以空字符结尾的字节”。这个函数自己不做检查，检查的责任就落到了写代码的人身上，所以前面紧跟着一条 Safety 注释，说明这一次为什么可以相信。

> **警告**：如果输入的文字中间夹着空字符（`\0`），`CString::new()` 会返回一个错误。所以一定要处理它返回的 `Result`。在下面的 FFI 例子里，你会大量见到 `CStr` 的用法。

为什么中间不能夹着空字符？因为 C 一读到空字符，就以为字符串到这里结束了，后面的内容会被丢掉。

> **📖 名词解释**
> - **UTF-8**：一种把文字存成字节的通用编码办法。Rust 的 `String` 和 `&str` 用的都是它。
> - **字节（byte）**：8 个二进制位组成的一个存储单位。
> - **空字符（null terminator，`\0`）**：值为 0 的一个字节。C 的字符串靠它表示“到这里就结束了”。
> - **`std::ffi`**：Rust 标准库里专门放“和别的语言打交道要用的类型”的模块。

先打个比方。

> **💡 生活比喻**
> 编译器像一位图书管理员：库里的每个函数进来，她都会按“哪个 crate、哪个模块、叫什么名字”重新贴一个编号，免得重名的函数弄混。Rust 这边的 `add`，贴完编号以后可能就不叫 `add` 了。可 C 那边的人是直接喊名字找书的：“我要 `add`！”喊了半天没人应。
>
> `#[no_mangle]` 就像你贴在书上的一张标签：“这本不要重新编号，还叫 `add`。”这样 C 才找得到它。
>
> 对应到程序里：图书管理员重新编号，叫**名字修饰**（name mangling）；那张标签，就是 `#[no_mangle]`。

- 要交给 C 调用的 ```FFI``` 函数必须标上 ```#[no_mangle]```，这样才能确保编译器不去改动它的名字
- 我们会把这个 crate 编译成一个静态库
    ```
    #[no_mangle] 
    pub extern "C" fn add(left: u64, right: u64) -> u64 {
        left + right
    }
    ```
    这段代码就是我们的库函数。`#[no_mangle]` 让它的名字保持原样；`pub extern "C"` 表示“这个函数公开给外面用，并且按 C 语言的规矩来调用”。它接收两个 `u64`（无符号的 64 位整数），返回它们的和。
- 我们接着会编译下面这段 C 代码，并把它和我们的静态库链接（link）在一起。
    ```
    #include <stdio.h>
    #include <stdint.h>
    extern uint64_t add(uint64_t, uint64_t);
    int main() {
        printf("Add returned %llu\n", add(21, 21));
    }
    ``` 
    这段 C 代码先用 `extern uint64_t add(uint64_t, uint64_t);` 声明“有一个叫 `add` 的函数，它写在别的地方”，然后在 `main` 里调用它，把 21 和 21 传进去，用 `printf` 把结果打印出来：`Add returned 42`。

> **📖 名词解释**
> - **名字修饰（name mangling）**：编译器给函数换一个“内部名字”的做法，新名字里会带上它属于哪个 crate、哪个模块等信息。`#[no_mangle]` 的意思就是“这个函数不要换名字”。
> - **静态库（static library）**：把编译好的函数打成一个包。构建程序的时候，这个包会被直接拼进你的程序里（第 2 章讲过）。
> - **链接（link）**：把程序里“要用某个函数”的地方，和那个函数真正所在的库接起来。
> - **`extern "C"`**：写在 Rust 函数前面，表示“按 C 语言的规矩来调用这个函数”，这样 C 代码才能调用它。
> - **`extern` 声明**：C 代码里用 `extern` 开头的一行，意思是“这个函数在别的地方，这里是先打个招呼”。

### 复杂一点的 FFI 例子 {#complex-ffi-example}

- 在接下来的例子里，我们会用 Rust 做一个写日志的接口，并把它提供给 [PYTHON] 和 ```C``` 使用
    - 我们会看到：同一个接口，在 Rust 里和 C 里都能直接使用
    - 我们会试试 ```cbindgen``` 这样的工具，用它给 ```C``` 生成头文件
    - 我们会看到 ```unsafe``` 包装函数怎样充当一座桥，把外面的调用接到安全的 Rust 代码上

（原文这一条写的是“[PYTHON] 和 C”；这一章的例子只演示了 C。）

> **📖 名词解释**
> - **日志（log）和日志记录器（logger）**：程序运行时顺手记下来的流水账，比如“几点几分发生了什么”，叫日志；负责写日志的工具，叫日志记录器。
> - **接口（interface）**：一个库交给别人使用的那几个函数。用它的人只管照着说明调用，不用管里面是怎么实现的。
> - **头文件（`.h` 文件）**：C/C++ 里写着“有哪些函数、哪些类型可以用”的文件，别的 C 文件用 `#include` 把它引进来。
> - **包装函数（wrapper）**：包在另一段代码外面的一层函数。这里指专门和 C 打交道的那几个 `unsafe` 函数，它们把 C 的调用转交给安全的 Rust 代码。

## 日志记录器的辅助函数

```rust
fn create_or_open_log_file(log_file: &str, overwrite: bool) -> Result<File, String> {
    if overwrite {
        File::create(log_file).map_err(|e| e.to_string())
    } else {
        OpenOptions::new()
            .write(true)
            .append(true)
            .open(log_file)
            .map_err(|e| e.to_string())
    }
}

fn log_to_file(file_handle: &mut File, message: &str) -> Result<(), String> {
    file_handle
        .write_all(message.as_bytes())
        .map_err(|e| e.to_string())
}
```

这两个函数都是普通的安全 Rust 函数，里面没有 `unsafe`：

- `create_or_open_log_file(log_file, overwrite)`：负责准备日志文件。`overwrite` 是 `true` 时，用 `File::create` 新建这个文件（如果它已经有内容，就先清空）；是 `false` 时，用 `OpenOptions` 以“可写加追加”的方式打开它，新写的内容都接在文件的末尾。出了错，就用 `map_err(|e| e.to_string())` 把错误变成一段文字（`String`）交出去。
- `log_to_file(file_handle, message)`：把 `message` 的字节写进文件，返回 `Result<(), String>`：成功时是 `Ok(())`，失败时是 `Err`，里面装着错误文字。

可以看到，能写成安全代码的部分，这里全是安全的普通 Rust 代码；真正要和 C 打交道的，只有后面的那几个 `unsafe` 函数。

## 日志记录器的结构体

```rust
struct SimpleLogger {
    log_level: LogLevel,
    file_handle: File,
}

impl SimpleLogger {
    fn new(log_file: &str, overwrite: bool, log_level: LogLevel) -> Result<Self, String> {
        let file_handle = create_or_open_log_file(log_file, overwrite)?;
        Ok(Self {
            file_handle,
            log_level,
        })
    }

    fn log_message(&mut self, log_level: LogLevel, message: &str) -> Result<(), String> {
        if log_level as u32 <= self.log_level as u32 {
            let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
            let message = format!("Simple: {timestamp} {log_level} {message}\n");
            log_to_file(&mut self.file_handle, &message)
        } else {
            Ok(())
        }
    }
}
```

`SimpleLogger` 就是日志记录器，它记着两样东西：`log_level`（日志记录器的等级）和 `file_handle`（打开的日志文件）。它有两个方法：

- `new(log_file, overwrite, log_level)`：先用上面的 `create_or_open_log_file` 准备好日志文件，再把日志记录器拼起来。中间那个 `?` 的意思是：前一步要是出了错，就把错误原样往上传，函数到此结束。
- `log_message(&mut self, log_level, message)`：只有当“这条消息的等级编号不大于日志记录器的等级编号”时（代码里是 `log_level as u32 <= self.log_level as u32`），才写下这一条；否则什么都不写，直接返回 `Ok(())`。写的时候，先取当前的本地时间，按“年-月-日 时:分:秒”的格式排好，再把整行文字交给 `log_to_file`。

这个例子只列出了和日志有关的代码：`LogLevel`（日志等级）的定义，以及文件开头那些 `use` 导入语句，都没有写出来。

## 测试

- 用 Rust 测试这些功能非常简单
    - 测试函数只要标上 ```#[test]``` 就行，它们不会被编进编译出来的程序里
    - 为了做测试，很容易写出 mock（替身）方法

```rust
#[test]
fn testfunc() -> Result<(), String> {
    let mut logger = SimpleLogger::new("test.log", false, LogLevel::INFO)?;
    logger.log_message(LogLevel::TRACELEVEL1, "Hello world")?;
    logger.log_message(LogLevel::CRITICAL, "Critical message")?;
    Ok(()) // 编译器会在这里自动销毁（drop）logger
}
```

```bash
cargo test
```

这是一个普通的 Rust 测试函数（Rust 自带的测试在第 8.1 节讲过）。它先用 `SimpleLogger::new("test.log", false, LogLevel::INFO)` 建一个日志记录器：往 `test.log` 里追加写，等级设为 `INFO`。然后写两条日志，一条的等级是 `TRACELEVEL1`，一条是 `CRITICAL`。每一步末尾的 `?` 表示：哪一步出了错，这个测试就以出错告终。

然后运行 `cargo test`，Rust 自带的测试工具会把所有标了 `#[test]` 的函数找出来，挨个运行。

## C 和 Rust 之间的 FFI

- ```cbindgen``` 是一个很好用的工具，能给“导出给 C 用的 Rust 函数”生成头文件
    - 用 cargo 就能安装它

```bash
cargo install cbindgen
cbindgen 
```

这两行命令的意思是：`cargo install cbindgen` 负责安装 cbindgen；然后在这个 crate 的目录里运行 `cbindgen`，它会读 Rust 的源代码，生成对应的头文件。

> **💡 生活比喻**
> 你要快递一件东西给 C 那边的人，有两种寄法。
>
> 不透明的寄法：装进一个封死的箱子，箱子上只写着“SimpleLogger”。对方只负责签收、保管、用完了原样寄回，从不打开看里面是怎么摆的。既然对方不看里面，箱子里的东西你怎么摆都行，所以用不着约定摆放的顺序。
>
> 透明的寄法：对方要打开箱子，按事先约定的格子直接取放东西。这时双方必须约定好“第一格放什么、第二格放什么”，否则就会拿错。
>
> 对应到程序里：箱子是结构体；摆放的顺序，是它的字段在内存里的排列方式（内存布局）；封死的箱子对应不透明指针；那个约定，就是 `#[repr(C)]`。

> **📖 名词解释**
> - **不透明指针（opaque pointer）**：只负责“指向某个东西”的指针。拿到它的人不知道、也不需要知道里面具体是什么，只要保管好、原样传回去就行。
> - **透明**：和“不透明”相对：对方要直接查看和修改里面的内容。用在结构体上，就是说 C 代码要直接读写它的字段。
> - **`#[repr(C)]`**：写在结构体上的一条说明（这样的说明叫**属性**，attribute）：这个结构体的各个字段在内存里的排列方式，要和 C 语言的结构体一样。
> - **内存布局（memory layout）**：一个结构体的各个字段在内存里怎样排列：谁在前、谁在后、中间留多少空。
> - **导出（export）**：把 Rust 里写好的函数或类型亮出来，让别的语言（这里是 C）能够使用。

- 函数和结构体可以用 ```#[no_mangle]``` 和 ```#[repr(C)]``` 导出
    - 我们采用一种常见的接口写法：调用的人传进来一个 `**`（指向指针的指针），函数通过它把真正的实现交回去；成功时返回 0，出错时返回非 0 的值
    - **不透明的结构体和透明的结构体**：我们的 `SimpleLogger` 是以**不透明指针**（opaque pointer，`*mut SimpleLogger`）的形式传给 C 的，C 那一侧从来不访问它的字段，所以**不需要** `#[repr(C)]`。只有当 C 代码需要直接读写结构体的字段时，才用 `#[repr(C)]`：

```rust
// 不透明：C 那边只是拿着一个指针，从不查看里面的字段。不需要 #[repr(C)]。
struct SimpleLogger { /* 只有 Rust 自己才用的字段 */ }

// 透明：C 直接读写它的字段。必须用 #[repr(C)]。
#[repr(C)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}
```

```c
typedef struct SimpleLogger SimpleLogger;
uint32_t create_simple_logger(const char *file_name, struct SimpleLogger **out_logger);
uint32_t log_entry(struct SimpleLogger *logger, const char *message);
uint32_t drop_logger(struct SimpleLogger *logger);
```

上面那段 Rust 代码对比了两种结构体：`SimpleLogger` 是不透明的，所以没有 `#[repr(C)]`；`Point` 是透明的，C 要直接读写它的 `x` 和 `y`，所以必须加上 `#[repr(C)]`（代码里它的两个字段 `x` 和 `y` 也都标了 `pub`）。

接下来那段 C 代码，是 C 那一侧看到的接口声明：

- `typedef struct SimpleLogger SimpleLogger;`：告诉 C“有一种结构体叫 `SimpleLogger`”。里面有什么，不用 C 操心。
- `create_simple_logger`：创建日志记录器。`file_name` 是日志文件名；`out_logger` 的类型是 `struct SimpleLogger **`，就是前面说的 `**`，函数会把造好的日志记录器的指针写进它指向的位置。
- `log_entry`：用这个日志记录器写一条日志 `message`。
- `drop_logger`：销毁日志记录器。

三个函数都返回 `uint32_t`：0 表示成功，非 0 表示出错。

- 注意，我们需要做很多道合理性检查（sanity check）
- 我们必须有意地让内存“泄漏”，免得 Rust 自动把它释放掉

先打个比方。

> **💡 生活比喻**
> Rust 有一条规矩：东西归谁，谁走的时候就得把自己的东西带走（销毁）。函数一结束，它里面的局部变量都要“离开”，它们的东西也跟着被收走。
>
> 可这个日志记录器是要交给 C 那边的人继续用的。函数结束时要是把它也收走了，C 手里就只剩下一张写着“已经拆掉的地址”的条子。所以我们故意把日志记录器留下：`Box::leak` 的意思是“这件东西我不要所有权了，但也别收走”。等 C 那边用完了，调用 `drop_logger`，Rust 再重新认领它（`Box::from_raw`），这一回按规矩收走。
>
> 对应到程序里：东西是放在堆上的 `SimpleLogger`；“收走”是销毁（drop）；“已经拆掉的地址”是悬垂指针；故意留下，是 `Box::leak`；重新认领，是 `Box::from_raw`。

> **📖 名词解释**
> - **合理性检查（sanity check）**：动手之前先确认输入“像回事”，比如指针不是 NULL、文字是合法的 UTF-8。不合理就直接返回错误码。
> - **NULL**：C 里表示“什么都不指”的指针，也就是空指针。
> - **`Box<T>`**：Rust 放在堆上的一个盒子（第 7.2 节讲过）。盒子归谁，谁离开时盒子连同里面的东西一起被销毁。
> - **`Box::leak`**：故意“放掉”一个盒子的所有权，让里面的东西一直留在堆上，谁也不来清理它。
> - **`Box::from_raw`**：`Box::leak` 的反操作。从一个指针重新造出 `Box`，之后这个 `Box` 被销毁时，里面的东西也跟着被清理。
> - **`c_char`**：Rust 里专门用来对应 C 的 `char` 类型的类型，放在 `std::os::raw` 模块里。C 字符串里的每个字节，就是一个 `c_char`。

```rust
#[no_mangle] 
pub extern "C" fn create_simple_logger(file_name: *const std::os::raw::c_char, out_logger: *mut *mut SimpleLogger) -> u32 {
    use std::ffi::CStr;
    // 先确认指针不是 NULL
    if file_name.is_null() || out_logger.is_null() {
        return 1;
    }
    // Safety: 按约定，传进来的指针要么是 NULL，要么指向一串以 0（空字符）结尾的字节
    let file_name = unsafe {
        CStr::from_ptr(file_name)
    };
    let file_name = file_name.to_str();
    // 确认 file_name 里没有垃圾字符（能正确转成 UTF-8 文本）
    if file_name.is_err() {
        return 1;
    }
    let file_name = file_name.unwrap();
    // 这里先假定几个默认值；真正写程序时，它们应该由调用的人传进来
    let new_logger = SimpleLogger::new(file_name, true, LogLevel::CRITICAL);
    // 检查我们是不是成功地建出了日志记录器
    if new_logger.is_err() {
        return 1;
    }
    let new_logger = Box::new(new_logger.unwrap());
    // 这样一来，离开作用域时，这个 Box 就不会被销毁（drop）了
    let logger_ptr: *mut SimpleLogger = Box::leak(new_logger);
    // Safety: logger 不是空指针，而且 logger_ptr 是有效的
    unsafe {
        *out_logger = logger_ptr;
    }
    return 0;
}
```

为什么要做这么多检查？因为从 C 那边传进来的东西，Rust 一样都不能假设：指针可能是 NULL，指针指向的字节也可能不是合法的 UTF-8 文本。在安全的 Rust 里，这些事由编译器替你把关；到了 FFI 的边界上，把关的人变成了这个函数。它把每一个“可能不对”的地方都查一遍，查出来不对就返回 1。

为什么要故意让内存“泄漏”？函数一返回，它里面的局部变量都会被销毁。可日志记录器得留给 C 那边继续用：它要是跟着被销毁，C 手里的指针就指向一块已经被回收的内存，成了悬垂指针。日志记录器被 `Box::leak` 留在堆上以后，就没有人负责清理它了，一直要等到 C 那边调用 `drop_logger`。

- 在 ```log_entry()``` 里，我们做了类似的错误检查

```rust
#[no_mangle]
pub extern "C" fn log_entry(logger: *mut SimpleLogger, message: *const std::os::raw::c_char) -> u32 {
    use std::ffi::CStr;
    if message.is_null() || logger.is_null() {
        return 1;
    }
    // Safety: message 不是空指针
    let message = unsafe {
        CStr::from_ptr(message)
    };
    let message = message.to_str();
    // 确认 file_name 里没有垃圾字符（能正确转成 UTF-8 文本）
    if message.is_err() {
        return 1;
    }
    // Safety: logger 是一个有效的指针，是前面由 create_simple_logger() 创建出来的
    unsafe {
        (*logger).log_message(LogLevel::CRITICAL, message.unwrap()).is_err() as u32
    }
}

#[no_mangle]
pub extern "C" fn drop_logger(logger: *mut SimpleLogger) -> u32 {
    if logger.is_null() {
        return 1;
    }
    // Safety: logger 是一个有效的指针，是前面由 create_simple_logger() 创建出来的
    unsafe {
        // 这一行会造出一个 Box<SimpleLogger>，它离开作用域时就会被销毁（drop）
        let _ = Box::from_raw(logger);
    }
    0
}
```

`log_entry` 的检查和上面差不多：先确认两个指针都不是 NULL，再把 `message` 当成 C 字符串读出来，检查它是不是合法的 UTF-8，最后调用 `(*logger).log_message(...)` 写日志，等级固定是 `LogLevel::CRITICAL`。最后那个 `.is_err() as u32` 的意思是：写日志成功了返回 0，失败了返回 1。

`drop_logger` 做的是 `create_simple_logger` 的反操作：确认指针不是 NULL 以后，用 `Box::from_raw(logger)` 把指针重新变回一个 `Box`，再让这个 `Box` 被销毁。日志记录器随之被销毁，它手里的日志文件也被关闭。顺带一提：`log_entry` 里有一条注释还写着 `file_name`，那是从上面照抄过来的，它实际检查的是 `message`。

- 我们可以用 Rust 来测试这个 FFI，也可以写一个 C 程序来测试

```rust
#[test]
fn test_c_logger() {
    // c".." 会造出一个以 NULL（空字符）结尾的字符串
    let file_name = c"test.log".as_ptr() as *const std::os::raw::c_char;
    let mut c_logger: *mut SimpleLogger = std::ptr::null_mut();
    assert_eq!(create_simple_logger(file_name, &mut c_logger), 0);
    // 这是手工造出 c"..." 这种字符串的写法
    let message = b"message from C\0".as_ptr() as *const std::os::raw::c_char;
    assert_eq!(log_entry(c_logger, message), 0);
    drop_logger(c_logger);
}
```

```c
#include "logger.h"
...
int main() {
    SimpleLogger *logger = NULL;
    if (create_simple_logger("test.log", &logger) == 0) {
        log_entry(logger, "Hello from C");
        drop_logger(logger); /*必须调用它，才能关闭文件句柄等*/
    } 
    ...
}
```

这两段测试做的是同一件事。

Rust 版里，`c"test.log"` 是 Rust 里专门写 C 字符串的写法，结尾的空字符会自动加上；`b"message from C\0"` 是字节串，这里用 `\0` 手工在结尾补了一个空字节。两种写法效果一样。`std::ptr::null_mut()` 造出一个 NULL 指针，相当于 C 代码里的 `SimpleLogger *logger = NULL;`：先准备一个空指针，等着函数把真正的日志记录器填进来。两处 `assert_eq!` 检查两个函数都返回了 0（成功），最后调用 `drop_logger` 销毁日志记录器。

C 版的流程是：调用 `create_simple_logger("test.log", &logger)`，把 `logger` 这个变量自己的地址传进去，让函数把日志记录器的指针填进来；返回值等于 0 才算成功，这时用 `log_entry` 写一条日志 `"Hello from C"`，再调用 `drop_logger` 销毁日志记录器。代码里的 `...` 表示省略了没写出来的部分。

> **📖 名词解释**
> - **句柄（handle）**：操作系统发给程序的一张“凭证”，程序靠它使用文件这样的资源。文件用完了要把凭证交回去，这叫关闭句柄。
> - **断言（assert）**：写明“这里必须是某种情况”，不是就算出错。`assert_eq!(a, b)` 的意思是 a 和 b 必须相等。

## 怎样确保不安全的代码是对的 {#ensuring-correctness-of-unsafe-code}

- 一句话总结（TL;DR）：用 ```unsafe``` 必须经过认真的思考
    - 永远要把代码里做的安全性假设写成文档，并请专家一起审查
    - 用 cbindgen、Miri、Valgrind 这类工具来帮忙验证正确性
    - **绝不让 panic 展开着越过 FFI 边界**——这是未定义行为（UB）。要在 FFI 的入口处用 `std::panic::catch_unwind` 把它拦住，或者在 profile 里设置 `panic = "abort"`
    - 如果有结构体要通过 FFI 和 C 共用，就给它标上 `#[repr(C)]`，保证它的内存布局和 C 兼容
    - 去读一读 Rustonomicon（讲的是 unsafe Rust 里的“黑魔法”）：https://doc.rust-lang.org/nomicon/intro.html
    - 向你所在团队或公司内部的专家求助

先打个比方。

> **💡 生活比喻**
> FFI 边界像两个车间之间的一道门，两边的规矩不一样。在 Rust 车间里，出了事故有一套处理流程：大家一层一层地往外退，边退边收拾自己手头的东西（这就是 panic 展开）。可这套“往外退”的动作不能穿门带进 C 车间：C 那边没有这套流程，要是有人一路退着穿门过去，两边就全乱了。
>
> 有两种办法。一是在门口装一张网，把往外退的人拦下来，改成按正常的办法收场（`catch_unwind`）。二是从一开始就规定：出了事故就当场停工，谁也不往外退（`panic = "abort"`）。
>
> 对应到程序里：门是 FFI 边界；往外退是 panic 的展开；两边全乱是未定义行为；门口的网是 `std::panic::catch_unwind`；当场停工是 `panic = "abort"`。

> **📖 名词解释**
> - **panic**：程序遇到处理不了的错误时，当场停下来报错。
> - **展开（unwind）**：panic 发生以后，程序一层一层地从正在执行的函数里退出来，顺手把每一层的局部变量清理掉，这个过程叫展开。
> - **未定义行为（undefined behavior，UB）**：程序做了语言规矩不允许的事。这时编译器不做任何保证：可能崩溃，可能悄悄算错，也可能看起来一切正常。
> - **`std::panic::catch_unwind`**：标准库里“接住 panic”的函数：panic 被它拦下，不会再往外层展开，调用它的人拿到的是一个 `Err`。
> - **`panic = "abort"`**：Cargo 的一项设置：程序 panic 时不展开，直接让整个程序停下来。
> - **profile**：`Cargo.toml` 里按版本分开的一组编译设置，比如 `[profile.release]` 是正式版的设置，可以在里面写 `panic = "abort"`。

### 验证工具：Miri 和 Valgrind 的对比

先打个比方。

> **💡 生活比喻**
> 一场比赛要查犯规，有三种办法。
>
> Miri 像一位裁判亲自“陪跑”：选手每做一个动作，他都拿着最全的规则本，一步一步地对照。查得最细，但也最慢。而且他只管自己的赛道：选手一旦把球交给场外的人（C 代码）去处理，他就不跟过去了。
>
> Valgrind 像跑道边的慢动作摄像头：选手照常跑，摄像头把每一次落脚（内存读写）都录下来，事后一帧一帧地看：有没有踩到别人的赛道，有没有占了地方不还。场外的人接没接球，它也拍得到。
>
> sanitizer 像赛前给选手装上的传感器：检查是在准备阶段（编译时）就装进选手身上的，一越界马上报警。它让选手慢得最少，但探针只盯得住事先装好的那几类动作。
>
> 对应到程序里：选手是程序；规则本是 Rust 的语言规矩；裁判只管自己的赛道，说的是 Miri 不能跨过 FFI 边界；摄像头是 Valgrind 在运行时的监测；传感器是 sanitizer 在编译时的插桩。

> **📖 名词解释**
> - **Miri**：Rust 官方的一个工具。它不把程序编译成机器码直接运行，而是像解释器一样，一步一步地执行编译器内部的那种中间代码（MIR），每一步都检查有没有违反 Rust 的规矩。
> - **Valgrind**：一个检查内存错误的工具。程序照常编译、照常运行，它在旁边监测每一次内存读写，事后报告哪里泄漏了内存、哪里用了已经释放的内存。
> - **sanitizer**：C/C++ 那边一类检查工具的统称，编译时就把检查代码插进程序里。常见的有三个：ASan（AddressSanitizer，查越界、用了已经释放的内存这类地址错误）、MSan（MemorySanitizer，查没初始化的内存）、UBSan（UndefinedBehaviorSanitizer，查未定义行为）。**TSan**（ThreadSanitizer）是其中专门查数据竞争的那个。
> - **插桩（instrumentation）**：在程序里插入额外的检查代码，好让程序一出错就报告。
> - **MIR（Mid-level Intermediate Representation，中层中间表示）**：编译器在“你写的源代码”和“机器码”之间用的一种中间形式的代码。
> - **栈式借用（Stacked Borrows）**：Miri 用来判断“某个引用或指针此刻还有没有资格访问这块内存”的一套规则模型。
> - **内存泄漏（memory leak）**：申请了内存，用完却一直没有归还。
> - **释放后使用（use-after-free）**：内存已经还回去了，还去用它。
> - **缓冲区越界（buffer overflow）**：读写时超出了缓冲区的范围，碰到了旁边的内存。
> - **数据竞争（data race）**：两个或更多的线程同时碰同一份数据，其中至少有一个在改，又没有加锁保护。
> - **判别值（discriminant）**：枚举里用来标记“现在是哪一种情况”的那个编号。
> - **集成测试（integration test）**：把各个部分拼在一起以后做的整体测试，而不是只测一个小函数。
> - **nightly**：Rust 的开发版工具链（第 2 章讲过）。实验性的工具（比如 Miri）要先用 nightly 版的工具链装上；命令里的 `+nightly` 就是“这一次用 nightly 版”的意思。
> - **二进制程序（binary）**：编译好以后，电脑能直接运行的程序文件。

C++ 程序员对 Valgrind 和 sanitizer 都很熟悉。这些 Rust 都能用，**另外还有** Miri：对于 Rust 特有的未定义行为，它查得准确得多：

| | **Miri** | **Valgrind** | **C++ 的 sanitizer（ASan/MSan/UBSan）** |
|---|---------|-------------|--------------------------------------|
| **能查出什么** | Rust 特有的未定义行为：违反栈式借用规则、`enum` 的判别值无效、读取未初始化的内存、违反别名规则 | 内存泄漏、释放后使用、无效的读写、未初始化的内存 | 缓冲区越界、释放后使用、数据竞争、未定义行为 |
| **工作原理** | 解释执行 MIR（Rust 的中层中间表示），不做原生执行 | 在运行时给编译好的二进制程序插桩监测 | 编译时插桩 |
| **对 FFI 的支持** | ❌ 不能跨过 FFI 边界（会跳过对 C 的调用） | ✅ 对任何编译好的二进制程序都有效，包括 FFI | ✅ C 代码也用 sanitizer 编译时才有效 |
| **速度** | 比原生执行慢约 100 倍 | 慢约 10-50 倍 | 慢约 2-5 倍 |
| **什么时候用** | 纯 Rust 的 `unsafe` 代码、数据结构的不变量 | FFI 代码、整个程序的集成测试 | FFI 中 C/C++ 的那一侧、对性能敏感的测试 |
| **能查出别名相关的 bug 吗** | ✅ 栈式借用（Stacked Borrows）模型 | ❌ | 部分能（TSan 负责查数据竞争） |

**建议**：两个**都用**。纯 Rust 的 unsafe 代码用 Miri，FFI 集成用 Valgrind：

- **Miri** —— 能查出 Valgrind 看不见的、Rust 特有的未定义行为（违反别名规则、无效的枚举值、栈式借用）：
    ```
    rustup +nightly component add miri
    cargo +nightly miri test                    # Run all tests under Miri
    cargo +nightly miri test -- test_name       # Run a specific test
    ```
    > ⚠️ Miri 需要 nightly 版的工具链，而且不能执行 FFI 调用。要把 unsafe 的 Rust 逻辑拆成一个个能单独测试的小单元。

    这三行命令依次是：`rustup +nightly component add miri` 给 nightly 版的工具链装上 Miri 组件；`cargo +nightly miri test` 在 Miri 里跑全部测试；`cargo +nightly miri test -- test_name` 只跑指定的那一个测试（把 `test_name` 换成你要跑的测试的名字）。开头的 `+nightly` 表示“这一次用 nightly 版的工具链”。

- **Valgrind** —— 你已经熟悉的工具，它直接作用在编译好的二进制程序上，其中有 FFI 也照样有效：
    ```
    sudo apt install valgrind
    cargo install cargo-valgrind
    cargo valgrind test                         # Run all tests under Valgrind
    ```
    > 能查出 `Box::leak` / `Box::from_raw` 这类写法造成的内存泄漏，FFI 代码里经常用到这种写法。

    三行命令依次是：`sudo apt install valgrind` 在 Ubuntu 这类 Linux 系统上安装 Valgrind；`cargo install cargo-valgrind` 安装它的 cargo 插件；`cargo valgrind test` 在 Valgrind 的监测下跑全部测试。

- **cargo-careful** —— 打开额外的运行时检查来跑测试（检查的力度介于普通测试和 Miri 之间）：
    ```
    cargo install cargo-careful
    cargo +nightly careful test
    ```
    两行命令依次是：`cargo install cargo-careful` 安装它；`cargo +nightly careful test` 用 nightly 版的工具链，在打开额外检查的情况下跑测试。

## 不安全的 Rust：小结

- ```cbindgen``` 是一个很好用的工具，用在“C 这边调用 Rust”这个方向的 FFI 上
    - 反方向（Rust 这边调用 C）的 FFI 接口要用 ```bindgen```（请查阅它详尽的文档）
- **别以为你写的 unsafe 代码一定是对的，也别以为它从安全的 Rust 里拿来用就一定没问题。这种代码太容易出错了，哪怕看起来运行得好好的代码，也可能因为一些不容易察觉的原因而是错的**
    - 用工具来验证正确性
    - 如果还是不放心，就去请教专家
- 一定要给你的 ```unsafe``` 代码写上注释，明确写清楚它依赖哪些假设、为什么它是对的
    - 调用 ```unsafe``` 代码的地方，也应该写上对应的安全性注释，并且遵守那些限制

# 练习：给 FFI 写一个安全的包装函数 {#exercise-writing-a-safe-ffi-wrapper}

🔴 **挑战** —— 需要先弄懂 unsafe 块、裸指针，以及怎样设计安全的 API（接口）

> **📖 名词解释**
> - **API（接口）**：一个函数（或一个库）交给别人使用的那一面：要传什么参数、返回什么。用它的人只看这一面，不用管里面是怎么实现的。
> - **调用的人（caller）**：调用某个函数的那一方代码。
> - **缓冲区（buffer）**：一块事先准备好、专门用来存放数据的内存。
> - **`u8` 和 `Vec<u8>`**：`u8` 是 8 位的无符号整数，也就是一个字节；`Vec<u8>` 是一串字节，可以变长。
> - **`*mut u8`**：指向一个字节的可写裸指针。
> - **`isize`**：一种有符号整数类型，位数和指针一样多。这个练习用它装“写进了多少个字节”，出错时用负数表示。

先打个比方。

> **💡 生活比喻**
> 你请一位只按 C 的规矩干活的师傅帮忙（他就是 `unsafe_greet`）。规矩是：你递给他一个空盒子，并告诉他这盒子能装多少（`buf` 和 `buf_len`）；再递给他一张按 C 的格式写好、结尾带句号的姓名条（`name`）。师傅往盒子里装好东西，最后告诉你装了多少件。
>
> 这位师傅没办法确认你递来的盒子是不是真的能装、姓名条是不是真的按格式写好了，他只能选择相信你。所以中间要有一位调度员（`safe_greet`）：她准备好足够大的盒子，把名字重新抄成 C 的格式，等师傅装完，再把盒子里的东西检查一遍，转换成 Rust 的格式交给你。你从头到尾只和调度员打交道。
>
> 对应到程序里：师傅是 unsafe 函数；调度员是安全的包装函数；盒子是缓冲区；姓名条是以空字符结尾的 C 字符串；调度员交还给你的，是一个 `String`。

- 给一个 `unsafe` 的、FFI 风格的函数写一个安全的 Rust 包装函数。这个练习模拟的是这样的场景：调用一个 C 函数，让它把一段排好格式的字符串写进调用的人提供的缓冲区里。
- **第 1 步**：实现 unsafe 函数 `unsafe_greet`，它把一句问候语写进一个裸指针 `*mut u8` 指向的缓冲区
- **第 2 步**：写一个安全的包装函数 `safe_greet`：它申请一个 `Vec<u8>`，调用那个 unsafe 函数，然后返回一个 `String`
- **第 3 步**：给每个 unsafe 块都加上规范的 `// Safety:` 注释

**起始代码**（要你补全的地方都写着 `todo!()`，它表示“这里还没写”：程序运行到它就会 panic）：

```rust
use std::fmt::Write as _;

/// 模拟一个 C 函数：把 "Hello, <name>!" 写进 buffer。
/// 返回写进去的字节数（不包括结尾的空字符）。
/// # Safety（安全性）
/// - `buf` 必须指向至少 `buf_len` 个可写的字节
/// - `name` 必须是一个有效的指针，指向一个以空字符结尾的 C 字符串
unsafe fn unsafe_greet(buf: *mut u8, buf_len: usize, name: *const u8) -> isize {
    // TODO：拼出问候语，把字节复制进 buf，返回长度
    // 提示：可以用 std::ffi::CStr::from_ptr，也可以自己一个字节一个字节地遍历
    todo!()
}

/// 安全的包装函数——对外的接口里没有任何 unsafe
fn safe_greet(name: &str) -> Result<String, String> {
    // TODO：申请一个 Vec<u8> 缓冲区，造一个以空字符结尾的 name，
    // 在带有 Safety 注释的 unsafe 块里调用 unsafe_greet，
    // 再把结果变回 String
    todo!()
}

fn main() {
    match safe_greet("Rustacean") {
        Ok(msg) => println!("{msg}"),
        Err(e) => eprintln!("Error: {e}"),
    }
    // 预期输出：Hello, Rustacean!
}
```

<details><summary>参考答案（点击展开）</summary>

```rust
use std::ffi::CStr;

/// 模拟一个 C 函数：把 "Hello, <name>!" 写进 buffer。
/// 返回写进去的字节数；如果缓冲区太小，返回 -1。
/// # Safety（安全性）
/// - `buf` 必须指向至少 `buf_len` 个可写的字节
/// - `name` 必须是一个有效的指针，指向一个以空字符结尾的 C 字符串
unsafe fn unsafe_greet(buf: *mut u8, buf_len: usize, name: *const u8) -> isize {
    // Safety: 调用的人保证 name 是一个有效的、以空字符结尾的字符串
    let name_cstr = unsafe { CStr::from_ptr(name as *const std::os::raw::c_char) };
    let name_str = match name_cstr.to_str() {
        Ok(s) => s,
        Err(_) => return -1,
    };
    let greeting = format!("Hello, {}!", name_str);
    if greeting.len() > buf_len {
        return -1;
    }
    // Safety: buf 指向至少 buf_len 个可写的字节（由调用的人保证）
    unsafe {
        std::ptr::copy_nonoverlapping(greeting.as_ptr(), buf, greeting.len());
    }
    greeting.len() as isize
}

/// 安全的包装函数——对外的接口里没有任何 unsafe
fn safe_greet(name: &str) -> Result<String, String> {
    let mut buffer = vec![0u8; 256];
    // 给 C 那套接口准备一个以空字符结尾的 name
    let name_with_null: Vec<u8> = name.bytes().chain(std::iter::once(0)).collect();

    // Safety: buffer 有 256 个可写的字节，name_with_null 以空字符结尾
    let bytes_written = unsafe {
        unsafe_greet(buffer.as_mut_ptr(), buffer.len(), name_with_null.as_ptr())
    };

    if bytes_written < 0 {
        return Err("Buffer too small or invalid name".to_string());
    }

    String::from_utf8(buffer[..bytes_written as usize].to_vec())
        .map_err(|e| format!("Invalid UTF-8: {e}"))
}

fn main() {
    match safe_greet("Rustacean") {
        Ok(msg) => println!("{msg}"),
        Err(e) => eprintln!("Error: {e}"),
    }
}
// 输出：
// Hello, Rustacean!
```

这份参考答案是这样保证安全的：

- 在 `unsafe_greet` 里：先用 `CStr::from_ptr` 把 `name` 当成 C 字符串读出来，再用 `to_str()` 检查它是不是合法的 UTF-8，不是就返回 -1。然后拼出问候语 `greeting`；如果它比缓冲区还长（`greeting.len() > buf_len`），也返回 -1。最后用 `std::ptr::copy_nonoverlapping` 把问候语的字节复制进 `buf`，返回写进去的字节数。
- 在 `safe_greet` 里：先准备一个 256 字节长的缓冲区 `buffer`；再把 `name` 的每个字节后面接上一个 0（靠 `std::iter::once(0)`），收集成 `name_with_null`，这就是“以空字符结尾”的 C 字符串；然后在 `unsafe` 块里调用 `unsafe_greet`。返回的数是负数，就返回 `Err`；否则只取缓冲区的前 `bytes_written` 个字节，用 `String::from_utf8` 变成 `String`。
- 三个 `unsafe` 块前面都有一条 Safety 注释，写明了当时成立的前提：`name` 是合法的 C 字符串，`buf` 确实指向足够多可写的字节，`name_with_null` 确实以空字符结尾。这些前提是由 `safe_greet` 负责做到的。

所以 `safe_greet` 的使用者完全不用碰 `unsafe`，也没有机会传错指针：所有危险的操作都关在它里面，前提由它来保证。这就是“给 `unsafe` 代码包一层安全的壳”。运行程序，打印出 `Hello, Rustacean!`。

顺带一提：参考答案的 `unsafe_greet` 往 `buf` 里写的只有问候语本身，结尾没有补空字符。`safe_greet` 是按返回的字节数来取内容的，所以不受影响。

</details>

----
