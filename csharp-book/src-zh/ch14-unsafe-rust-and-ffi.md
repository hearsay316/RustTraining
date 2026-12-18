## 不安全的 Rust（unsafe）

> **你将学到什么：** `unsafe` 允许你做哪些事（原始指针、FFI、不经检查的转换）；安全包装（safe wrapper）的写法；
> 调用原生代码时，C# 的 P/Invoke 和 Rust 的 FFI 各是怎么回事；还有针对 `unsafe` 块的安全检查清单。
>
> **难度：** 🔴 高级

不安全的 Rust 让你能做一些借用检查器没法核实的操作。要少用，而且要配上清楚的文档说明。

> **进阶内容**：想在 `unsafe` 代码上面搭一层安全抽象的写法（竞技场式分配器、无锁结构、自定义虚表），请看 [Rust Patterns](../rust-patterns-book/)。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **`unsafe`**：拆掉安全护栏的一小块地方。平时由编译器替你把关；写上 `unsafe`，这几步就不再由它检查，出了问题你自己负责。
> - **借用检查器（borrow checker）**：编译器里专门盯着“借东西的规矩”的那位检查员。第 7 章讲过：谁借了什么、借多久，它都盯着。
> - **原始指针（raw pointer）**：`*const T`（只读）和 `*mut T`（可写）两种指针。编译器不替它们把安全关：要按地址取出里面的值，必须写进 `unsafe`。
> - **FFI（Foreign Function Interface，外部函数接口）**：让用不同语言写的代码互相调用的一套办法。这一章里，是 Rust 和 C# 之间的互相调用。
> - **转换（cast）**：把一个值换一种类型来用。不经检查的转换，就是转换的时候谁也不替你核对结果。
> - **原生代码（native code）**：电脑处理器能直接执行的指令，用不着运行时在旁边照看（第 1 章讲过）。
> - **安全包装（safe wrapper）**：套在 `unsafe` 代码外面的一层。别人只跟这一层打交道，不用（也没法）直接碰到里面的 `unsafe`。
> - **文档（documentation）**：写在代码旁边、专门给人看的说明。
> - **竞技场式分配器（arena allocator）**：先一次要来一大块内存，之后要小块就从这一块里切，最后整块一起归还的分配办法。
> - **无锁结构（lock-free structure）**：不加锁，也能让几个线程安全共用的数据结构。
> - **虚表（vtable）**：一张“函数地址表”，程序靠它查出这一次该调用哪个函数。自定义虚表，就是自己动手做这样一张表。

先打个比方。

> **💡 生活比喻**
> 工地上围着一圈安全护栏。这圈护栏就是编译器的安全检查：你写的每一行普通代码，编译器都会替你把一道关。
>
> 可是有一小片地方，检查员没法替你核实。比如隔壁班（用 C# 写的程序）递过来的东西到底在不在，检查员看不见。这时你可以在护栏上开一扇小门，对检查员说：“这几步我自己担保。”进了这扇门，编译器不再替你把关，出了问题你自己负责。所以门要开得越小越好，还要在门口挂一块牌子，写清楚“我凭什么认为这样是安全的”。
>
> 对应到程序里：护栏是借用检查器；小门是 `unsafe`；门口的牌子，就是这一章里反复见到的 `// SAFETY:` 注释。

### 什么时候才需要 `unsafe` {#when-you-need-unsafe}

下面这段代码列出了四种只有写进 `unsafe` 里才能做的事，每一种上面有一个带编号的注释。

```rust
// 1. 解引用原始指针
let mut value = 42;
let ptr = &mut value as *mut i32;
// SAFETY: ptr 指向一个有效的、还活着的局部变量。
unsafe {
    *ptr = 100; // 必须写在 unsafe 块里
}

// 2. 调用 unsafe 函数
unsafe fn dangerous() {
    // 函数内部的实现要求调用的人自己维持不变量
}

// SAFETY: 对这个示例函数来说，没有需要维持的不变量。
unsafe {
    dangerous(); // 调用的人自己担起责任
}

// 3. 访问可变的静态变量
static mut COUNTER: u32 = 0;
// SAFETY: 这里是单线程环境；没有别人同时访问 COUNTER。
unsafe {
    COUNTER += 1; // 不是线程安全的——调用的人必须自己做好同步
}

// 4. 实现 unsafe trait
unsafe trait UnsafeTrait {
    fn do_something(&self);
}
```

这段代码里有几个新词：

> **📖 名词解释**
> - **解引用（dereference）**：顺着指针记着的地址找过去，把那里的值取出来，或者往那里写。代码里写成 `*ptr`。
> - **`unsafe fn`（unsafe 函数）**：开头写着 `unsafe fn` 的函数（第 7 章见过）。它的意思是：“调用我有几个前提条件，函数自己不检查，由调用的人负责。”所以调用它的那一行必须写在 `unsafe` 块里。
> - **不变量（invariant）**：一段代码要正常工作，必须一直成立的条件。比如“这个指针指向的值还活着”。
> - **`static mut`（可变的静态变量）**：整个程序只有一份、程序运行的整个期间都在的变量（第 3 章讲过 `static`），并且允许修改。谁都可以来改它，所以容易出乱子。
> - **同步（synchronization）**：几个工人（线程）干活之前先对好规矩，比如一次只让一个人动某样东西，免得互相踩脚。
> - **线程安全（thread safety）**：好几个工人同时干活，也不会把同一份数据弄乱。
> - **`unsafe trait`**：开头写着 `unsafe trait` 的 trait（能力清单）。它的意思是：“实现我的人，要额外担保几件事。”所以实现它的那个声明，前面也要写上 `unsafe`。

对照这四种情况，说说每一种为什么要写进 `unsafe`：

- 第 1 种：`&mut value as *mut i32` 把 `value` 的可变引用转成一个原始指针 `ptr`。引用有编译器的担保，原始指针没有：它可能是空的，也可能指着早就没了的值。编译器查不出来，所以 `*ptr = 100;` 这一步只能由你担保，写在 `unsafe` 块里。
- 第 2 种：`dangerous` 是一个 unsafe 函数。`dangerous();` 这一行写在 `unsafe` 块里，表示调用的人接下了那份责任。
- 第 3 种：`COUNTER += 1;` 改的是可变的静态变量。两个工人同时来改同一份东西，就会出乱子，编译器又拦不住，所以要写进 `unsafe`，由你保证没有别人同时来碰它。
- 第 4 种：`unsafe trait UnsafeTrait` 在声明一个 unsafe trait。以后谁来声明“我实现了它”，谁就得替它担保，所以实现的声明里也要写上 `unsafe`。

### 和 C# 对比：`unsafe` 关键字

C# 也有一个叫 `unsafe` 的关键字。名字一样，管的范围不一样：

```csharp
// C# 的 unsafe：意思相近，管的范围不同
unsafe void UnsafeExample()
{
    int value = 42;
    int* ptr = &value;
    *ptr = 100;
    
    // C# 的 unsafe 主要是指针运算
    // Rust 的 unsafe 是放宽所有权和借用的规则
}

// C# 的 fixed：把托管对象钉住不动
unsafe void PinnedExample()
{
    byte[] buffer = new byte[100];
    fixed (byte* ptr = buffer)
    {
        // 只有在这个块里面，ptr 才有效
    }
}
```

两段代码对照着看：

- `UnsafeExample`：方法开头的 `unsafe` 划出了一块不安全上下文（第 7 章讲过），只有在这里面才能用指针。`int* ptr = &value;` 取出 `value` 的地址，`*ptr = 100;` 顺着地址把值改成 100。C# 的 `unsafe` 主要就是为指针运算（pointer arithmetic）这类操作开的。指针运算，就是给指针加减一个数，让它挪到旁边的位置。
- Rust 的 `unsafe` 管的是另一类事：把所有权和借用的规则放宽一点，也就是上面那四种情况。
- `PinnedExample`：C# 的对象住在托管内存里（由 .NET 运行时统一管理），运行时可能挪动它们。`fixed (byte* ptr = buffer)` 的意思是：在这对花括号里面，把 `buffer` 按住不许挪，好让 `ptr` 一直指对地方。出了这个块，`ptr` 就不能再用了。

### 安全的包装（safe wrapper）

先打个比方。

> **💡 生活比喻**
> 一家店的后厨里放着危险的机器。店门口站着一位店员。顾客只跟店员打交道：说出要第几格的东西，店员先看一眼这个编号在不在货架上。在，就递过去；不在，就说“没有”。顾客从来不用走进后厨，也就碰不到机器。
>
> 对应到程序里：后厨里的机器是 `unsafe` 代码；店员是安全包装；顾客是调用的人；“看一眼编号在不在”，是边界检查。

下面的 `SafeBuffer` 就是这样一位店员：

```rust
/// 关键写法：把 unsafe 代码包在一个安全的 API 里
pub struct SafeBuffer {
    data: Vec<u8>,
}

impl SafeBuffer {
    pub fn new(size: usize) -> Self {
        SafeBuffer { data: vec![0; size] }
    }
    
    /// 安全的 API——访问前会做边界检查
    pub fn get(&self, index: usize) -> Option<u8> {
        self.data.get(index).copied()
    }
    
    /// 不做检查的快速访问——虽然用了 unsafe，但外面有边界检查保护
    pub fn get_unchecked_safe(&self, index: usize) -> Option<u8> {
        if index < self.data.len() {
            // SAFETY: 我们刚刚检查过，index 在范围内
            Some(unsafe { *self.data.get_unchecked(index) })
        } else {
            None
        }
    }
}
```

> **📖 名词解释**
> - **API（接口）**：一个类型或函数交给别人使用的那一面：要传什么，返回什么。用它的人只看这一面，不用管里面是怎么实现的。
> - **边界检查（bounds checking）**：读写之前先核对“位置在不在范围内”，超出了范围就叫越界（第 7 章讲过）。
> - **不做检查的访问（unchecked access）**：`get_unchecked` 这类方法。它们跳过边界检查，直接按位置去取；位置错了也不当场报错，而是读到旁边的内存，所以只能写在 `unsafe` 里。

`SafeBuffer` 对外交出两个方法：

- `get`：调用标准库自带的 `self.data.get(index)`，这是带边界检查的取法。位置在范围内，给出 `Some`，里面装着那一格的值；越界了，给出 `None`。
- `get_unchecked_safe`：它用的是不做检查的 `get_unchecked`，那只能写在 `unsafe` 里。于是它自己先查一次：`index < self.data.len()` 成立，才走进 `unsafe` 块去取；不成立，返回 `None`。

最要紧的是最后这一点：`unsafe` 块只出现在 `SafeBuffer` 的里面，而且上面紧挨着一行 `// SAFETY:` 注释，写明这一次凭什么可以担保。调用的人用的两个方法都是普通的安全方法：一行 `unsafe` 都不用写，也不会因为越界而读错地方。把危险的操作关在里面，由包装自己保证前提，这就是安全包装。

***

## 通过 FFI 和 C# 互相调用 {#interop-with-c-via-ffi}

Rust 可以把一些函数按 C 语言兼容的格式提供出来，C# 用 P/Invoke 就能调用它们。

> **📖 名词解释**
> - **P/Invoke**：读作 “P invoke”。.NET 提供的一种办法，让 C# 代码能调用按 C 语言风格写好的函数。Rust 的函数可以按这种风格提供出来，所以 C# 能用这个办法调用它（第 1 章提过）。
> - **ABI（Application Binary Interface，应用二进制接口）**：两边约定好的一套“交接规矩”：函数用什么名字、参数怎么传过去、结果怎么送回来。按 C 语言的规矩定的那一套，叫 C ABI。
> - **调用约定（calling convention）**：交接规矩里“参数怎么传、传完以后谁来收拾”的那一部分。
> - **封送（marshaling）**：两种语言表示数据的方式不一样，中间要有人负责翻译和搬运。C# 里做这件事的那一层，叫封送层（Marshal Layer）。
> - **UTF-8 和 UTF-16**：两种把文字存成字节的办法（编码）。Rust 的字符串用 UTF-8；C# 的字符串在内部用 UTF-16。两边直接把文字递给对方，读出来会不对，所以要有人在中途转换。
> - **结构体布局（struct layout）**：一个结构体的各个字段在内存里谁在前、谁在后、中间留多少空。
> - **cdylib**：Cargo 的一种编译方式：把一个 crate 编译成**动态链接库**（dynamic library）。动态链接库是一个单独的文件，Windows 上后缀是 `.dll`，Linux 上是 `.so`，别的程序可以在运行时加载它、调用里面的函数。

下面这张图画的是 C# 调用 Rust 时走的路。看图的方法：每个方框是一样东西；箭头读作“把请求交给”；箭头上的字，是“按什么办法交给”；外面的大方框，是把几样东西归成的一组。

```mermaid
graph LR
    subgraph "C# 进程"
        CS["C# 代码"] -->|"P/Invoke"| MI["封送层<br/>UTF-16 → UTF-8<br/>结构体布局"]
    end
    MI -->|"按 C ABI 调用"| FFI["FFI 边界"]
    subgraph "Rust 的 cdylib (.so / .dll)"
        FFI --> RF["extern #quot;C#quot; fn<br/>#[no_mangle]"]
        RF --> Safe["安全的 Rust<br/>内部实现"]
    end

    style FFI fill:#fff9c4,color:#000
    style MI fill:#bbdefb,color:#000
    style Safe fill:#c8e6c9,color:#000
```

用大白话把图走一遍：

1. 左边的大方框是 C# 进程（一个正在运行的 C# 程序）。里面的 C# 代码发出一个调用，用的是 P/Invoke。
2. 请求先经过封送层。图上写了它做的两件事：把字符串从 UTF-16 改成 UTF-8；把结构体按约定的布局摆好。
3. 然后按 C ABI 的规矩跨过 FFI 边界，也就是两种语言交接的那道线。
4. 边界那边是 Rust 编译出来的动态链接库（cdylib）。站在门口的是标着 `extern "C"` 和 `#[no_mangle]` 的函数（这两样马上细讲），真正的逻辑是里面那些安全的 Rust 代码。

### Rust 库（编译成 cdylib）

Rust 这边这样写：

```rust
// src/lib.rs
#[no_mangle]
pub extern "C" fn add_numbers(a: i32, b: i32) -> i32 {
    a + b
}

#[no_mangle]
pub extern "C" fn process_string(input: *const std::os::raw::c_char) -> i32 {
    // SAFETY: input 不是空指针（里面检查过了），并且假定调用的人给的字符串以空字符结尾。
    let c_str = unsafe {
        if input.is_null() {
            return -1;
        }
        std::ffi::CStr::from_ptr(input)
    };
    
    match c_str.to_str() {
        Ok(s) => s.len() as i32,
        Err(_) => -1,
    }
}
```

```toml
# Cargo.toml
[lib]
crate-type = ["cdylib"]
```

上面这段是 `Cargo.toml` 里要加的内容。它的意思是：在 `[lib]` 这一项下面写上 `crate-type = ["cdylib"]`，告诉 Cargo 把这个 crate 编译成动态链接库。

> **📖 名词解释**
> - **属性（attribute）**：写在代码上面、以 `#[` 开头的一条说明，用来告诉编译器一些额外的事。
> - **`#[no_mangle]`**：写在函数上的属性，意思是“这个函数的名字不要改”。原因见下面的安全检查清单第 2 条。
> - **`extern "C"`**：写在函数上，表示“这个函数按 C 语言的规矩接收调用”，C# 才能按它认得的规矩调过来。
> - **`c_char`**：Rust 里专门对应 C 语言 `char` 的类型，放在 `std::os::raw` 模块里。C 字符串里的每一个字节，就是一个 `c_char`。
> - **C 字符串和空字符（null terminator）**：C 语言表示一段文字的办法：一串字节，最后跟一个值为 0 的字节。那个 0 就是空字符，意思是“到这里就结束了”。
> - **`CStr`**：Rust 标准库里用来“借来读一个 C 字符串”的类型。

两个函数都标着 `#[no_mangle]`，都写成 `pub extern "C" fn`，所以都能交给 C# 调用。

- `add_numbers`：最简单的情况。收两个 `i32`，把它们的和返回去。
- `process_string`：收的是一个 C 字符串，参数类型 `*const std::os::raw::c_char` 的意思是“指向 C 语言 `char` 的只读原始指针”。函数先检查指针是不是空的，是就返回 -1。再用 `CStr::from_ptr(input)` 把它当成 C 字符串读出来，用 `to_str()` 试着转成 Rust 的文字：转得出来，就返回它的字节长度（`s.len()`）；转不出来，返回 -1。

`process_string` 的 `// SAFETY:` 注释写的是它的两个假设：指针不是空的（函数里面检查了）；调用的人保证字符串以空字符结尾。后一个假设函数自己没法检查，只能相信调用的人。

### C# 这一侧（用 P/Invoke 调用）

C# 这边这样调用：

```csharp
using System.Runtime.InteropServices;

public static class RustInterop
{
    [DllImport("my_rust_lib", CallingConvention = CallingConvention.Cdecl)]
    public static extern int add_numbers(int a, int b);
    
    [DllImport("my_rust_lib", CallingConvention = CallingConvention.Cdecl)]
    public static extern int process_string(
        [MarshalAs(UnmanagedType.LPUTF8Str)] string input);
}

// 用法
int sum = RustInterop.add_numbers(5, 3);  // 8
int len = RustInterop.process_string("Hello from C#!");  // 15
```

> **📖 名词解释**
> - **`DllImport`**：C# 里写在方法上面的一行属性：“这个方法自己没有代码，它住在某个库里，调用时请到那个库里找。”括号里第一项是库的名字（这里是 `my_rust_lib`）；第二项 `CallingConvention = CallingConvention.Cdecl` 说的是“按 C 语言的调用约定来调用”。
> - **`extern`**：用在这里，表示这个方法是在别的地方（那个库里）实现的，这里只写声明。
> - **`MarshalAs`**：告诉封送层“这个参数要怎样翻译”。`MarshalAs(UnmanagedType.LPUTF8Str)` 的意思是：把 C# 的字符串转成 UTF-8 编码的 C 字符串，再交给 Rust。

最后两行是用法：

- `int sum = RustInterop.add_numbers(5, 3);`：调用 Rust 的加法函数，把 5 和 3 传过去，得到 8。
- `int len = RustInterop.process_string("Hello from C#!");`：把一串文字交给 Rust，问它“这串文字有多少个字节”。注释里写的结果是 15。

顺带一提：`"Hello from C#!"` 一个一个数是 14 个字符（都是英文字符，所以也是 14 个字节），和注释里的 15 对不上。这里按原文保留了注释，没有改代码。

### FFI 安全检查清单

把 Rust 函数提供给 C# 调用时，照着下面这几条做，就能避开最常见的 bug：

> **📖 名词解释**
> - **panic（恐慌）**：程序运行时发现自己做了不允许的事，报错并停下（第 3 章讲过）。
> - **展开（unwind）**：panic 发生以后，程序一层一层地从正在执行的函数里退出来，顺手把每一层的局部变量清理掉。这个过程叫展开。
> - **未定义行为（undefined behavior）**：程序做了语言规矩不允许的事。这时编译器不做任何保证：可能崩溃，可能悄悄算错，也可能看起来一切正常。
> - **名字修饰（name mangling）**：编译器给函数另起一个“内部名字”的做法。新名字里会带上它属于哪个 crate、哪个模块，免得重名的函数弄混。
> - **符号（symbol）**：编译好的库里，每个函数在“名字表”上占的那一格。C# 按名字去找函数，找的就是这个符号。
> - **不透明（opaque）**：拿到它的人不看、也不需要看里面是什么，只要保管好、原样传回去就行。
> - **透明（transparent）**：和不透明相对：对方要直接查看和修改里面的内容。用在结构体上，就是说 C# 要直接读写它的字段。
> - **`#[repr(C)]`**：写在结构体上的属性：这个结构体的各个字段在内存里的排列方式，要和 C 语言的结构体一样。
> - **`StructLayout`**：C# 里的属性，用来规定一个结构体的字段在内存里怎样排列。
> - **`IntPtr`**：C# 里一种“装指针用”的整数类型，位数和指针一样多。`IntPtr.Zero` 就是值为 0 的指针，也就是空指针（null pointer）：它什么都不指。

1. **一定要写 `extern "C"`** —— 不写的话，Rust 会用它自己的调用约定（这种约定不稳定，不保证将来不变）。C# 的 P/Invoke 期望的是 C ABI。

2. **`#[no_mangle]`** —— 有了它，Rust 编译器就不会去改动（mangle）函数的名字。不写的话，C# 就找不到这个符号。

3. **绝不让 panic 越过 FFI 边界** —— Rust 的 panic 一路展开（unwinding）进了 C#，就是**未定义行为**。要在 FFI 的入口处把 panic 拦住：

    ```rust
    #[no_mangle]
    pub extern "C" fn safe_ffi_function() -> i32 {
        match std::panic::catch_unwind(|| {
            // 这里是真正的逻辑
            42
        }) {
            Ok(result) => result,
            Err(_) => -1,  // 返回一个错误码，而不是让 panic 冲进 C#
        }
    }
    ```

4. **不透明的结构体和透明的结构体** —— 如果 C# 只是拿着一个指针（不透明句柄，opaque handle），就不需要 `#[repr(C)]`。如果 C# 要通过 `StructLayout` 读结构体的字段，你**必须**用 `#[repr(C)]`：

    ```rust
    // 不透明——C# 只拿着一个 IntPtr。不需要 #[repr(C)]。
    pub struct Connection { /* 只有 Rust 自己才用的字段 */ }

    // 透明——C# 直接封送它的字段。必须用 #[repr(C)]。
    #[repr(C)]
    pub struct Point { pub x: f64, pub y: f64 }
    ```

5. **空指针检查** —— 解引用之前，一定要先检查指针。C# 那边可能会传过来 `IntPtr.Zero`。

6. **字符串编码** —— C# 内部用的是 UTF-16。`MarshalAs(UnmanagedType.LPUTF8Str)` 会把它转换成 UTF-8，好让 Rust 的 `CStr` 能读。这个约定（contract）要明确地写进文档。

第 3 条和第 4 条最容易出错，回头多说两句。

先打个比方。

> **💡 生活比喻**
> FFI 边界像两个车间之间的一道门，两边的规矩不一样。在 Rust 车间里出了事故，有一套处理流程：大家一层一层地往外退，边退边收拾自己手头的东西，这就是展开。可这套“往外退”的动作不能穿门带进隔壁车间：那边没有这套流程，要是有人一路退着穿门过去，两边就全乱了。
>
> 所以要在门口装一张网，把往外退的人拦下来，改成隔壁车间认得的办法收场：递过去一个错误码。
>
> 对应到程序里：门是 FFI 边界；往外退是 panic 的展开；两边全乱是未定义行为；门口的网是 `std::panic::catch_unwind`；递过去的错误码，是函数返回的 -1。

`catch_unwind` 收下一个小函数，替你去运行它。中间那几行 `|| { ... }` 是一个闭包：一个可以存起来、以后再调用的小函数，里面写的是真正的逻辑。它没 panic，`catch_unwind` 就给出 `Ok`，里面装着结果；它 panic 了，`catch_unwind` 把 panic 拦住，给出 `Err`。于是 `match` 的两个分支是：正常，就把结果返回去；panic 被拦住了，就返回 -1。这样 C# 那边永远看不到 Rust 的 panic，只会看到一个 -1。

再打个比方。

> **💡 生活比喻**
> 你要快递一件东西给 C# 那边的人，有两种寄法。
>
> 不透明的寄法：装进一个封死的箱子，箱子上只写着名字。对方只负责签收、保管、用完了原样寄回，从不打开看。既然对方不看里面，箱子里的东西你怎么摆都行，用不着约定摆放的顺序。
>
> 透明的寄法：对方要打开箱子，按事先约定的格子直接取放东西。这时双方必须约定好“第一格放什么、第二格放什么”，否则就会拿错。
>
> 对应到程序里：箱子是结构体；摆放的顺序，是它的字段在内存里的排列方式；封死的箱子对应不透明句柄，C# 只用一个 `IntPtr` 拿着它；那个约定，就是 `#[repr(C)]`，加上 C# 那边的 `StructLayout`。

所以第 4 条的代码里，`Connection` 没有加 `#[repr(C)]`：C# 只拿着它的指针，从不看里面的字段。`Point` 则加上了 `#[repr(C)]`：C# 要按格子和它对齐，直接读 `x` 和 `y`。

第 5 条和第 6 条说的是同一件事的两面：从 C# 那边传进来的东西，Rust 这边一样都不能想当然。指针可能是 `IntPtr.Zero`，所以用之前先检查；文字的编码两边不一样，所以中间要转换，而且要把“字符串按 UTF-8 传进来”这个约定写进文档，让调用的人知道。

### 完整例子：不透明句柄，加上生命周期管理

这种写法在正式项目里很常见：对象归 Rust 所有，C# 那边只拿着一个不透明的句柄，由明确的“创建”和“销毁”函数来管理它的生命周期。

先打个比方。

> **💡 生活比喻**
> 你去寄存处存背包。你不进仓库，服务员只给你一张取件牌，牌子上只有一个编号，看不出包里有什么。想让人替你处理包里的东西，把牌子递回柜台就行。最后走的时候，必须把牌子交回去，寄存处才会把背包处理掉。要是忘了交牌，背包就一直占着仓库的格子。
>
> 对应到程序里：背包是 Rust 拥有的对象（`ImageProcessor`）；寄存处是 Rust 编译出来的库；取件牌是不透明句柄，C# 用 `IntPtr` 拿着它；凭牌办事是 `processor_grayscale`；走的时候交回牌子是 `processor_free`；背包一直占着格子，就是内存泄漏（memory leak）。

> **📖 名词解释**
> - **句柄（handle）**：程序拿着的一张“取件凭证”，凭它才能使用一个东西。这里的不透明句柄，就是 C# 手里那个指向 Rust 对象的指针：C# 从不看它指向的内容，只是拿着它，原样传回给 Rust 的函数。
> - **生命周期（lifecycle）**：一个对象从创建到销毁的整段过程。
> - **内存泄漏（memory leak）**：申请了内存，用完却一直没有归还。
> - **`Box`**：Rust 放在堆上的一个盒子（第 7 章讲过的智能指针）。`Box::new(x)` 把 `x` 放进堆上的盒子；盒子被丢弃时，里面的东西跟着被清理。
> - **`Box::into_raw`**：把盒子拆开，只留下一个指向里面东西的原始指针。拆开以后就没有盒子了，也就没有人会在函数结束时自动清理它。
> - **`Box::from_raw`**：`Box::into_raw` 的反操作。从一个原始指针重新装回一个 `Box`，之后这个 `Box` 被丢弃时，里面的东西跟着被清理。

**Rust 这一侧**（`src/lib.rs`）：

```rust
use std::ffi::{c_char, CStr};

pub struct ImageProcessor {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

/// 新建一个图像处理器。尺寸无效时返回空指针（null）。
#[no_mangle]
pub extern "C" fn processor_new(width: u32, height: u32) -> *mut ImageProcessor {
    if width == 0 || height == 0 {
        return std::ptr::null_mut();
    }
    let proc = ImageProcessor {
        width,
        height,
        pixels: vec![0u8; (width * height * 4) as usize],
    };
    Box::into_raw(Box::new(proc)) // 在堆上分配内存，返回原始指针
}

/// 套用灰度滤镜。成功返回 0，指针为空则返回 -1。
#[no_mangle]
pub extern "C" fn processor_grayscale(ptr: *mut ImageProcessor) -> i32 {
    // SAFETY: ptr 是由 Box::into_raw 产生的（不是空指针），而且现在仍然有效。
    let proc = match unsafe { ptr.as_mut() } {
        Some(p) => p,
        None => return -1,
    };
    for chunk in proc.pixels.chunks_exact_mut(4) {
        let gray = (0.299 * chunk[0] as f64
                  + 0.587 * chunk[1] as f64
                  + 0.114 * chunk[2] as f64) as u8;
        chunk[0] = gray;
        chunk[1] = gray;
        chunk[2] = gray;
    }
    0
}

/// 销毁处理器。传空指针来调用也没问题。
#[no_mangle]
pub extern "C" fn processor_free(ptr: *mut ImageProcessor) {
    if !ptr.is_null() {
        // SAFETY: ptr 是 processor_new 通过 Box::into_raw 产生的
        unsafe { drop(Box::from_raw(ptr)); }
    }
}
```

三个函数对应取件牌的三步：存包、凭牌办事、交牌取包。

- `processor_new(width, height)`：存包。宽或高是 0，就返回空指针。否则新建一个 `ImageProcessor`，像素数据全填 0（每个像素 4 个字节）。最后一行 `Box::into_raw(Box::new(proc))` 先把处理器放进堆上的盒子，再把盒子拆成原始指针交出去。这一步是关键：拆开以后就没有盒子了，这个处理器不会在函数结束时被清理，它会一直待在堆上，等着别人来调用 `processor_free`。
- `processor_grayscale(ptr)`：凭牌办事。它先用 `ptr.as_mut()` 把原始指针转成普通的可变引用。这一步要写进 `unsafe`，因为函数得担保这个指针确实指向一个还活着的处理器。指针是空的，`as_mut()` 给出 `None`，函数返回 -1。接下来每 4 个字节一组地走过所有像素：按 0.299、0.587、0.114 三个比例，把每组的前三个字节合成一个灰度值，再写回这三个字节。这是把彩色像素变灰的常用公式，三个比例分别对应红、绿、蓝。做完返回 0。
- `processor_free(ptr)`：交牌取包。指针不是空的，就用 `Box::from_raw` 把它装回盒子，再用 `drop` 丢弃这个盒子。盒子一丢，里面的处理器跟着被清理，像素数组（那个 `Vec`）占的内存也还回去。

> **📖 名词解释**
> - **灰度（grayscale）**：只有明暗、没有颜色的样子，像黑白照片。灰度滤镜就是把彩色图片变成这种样子。
> - **像素（pixel）**：屏幕上的一张图片由很多小方点组成，每个小点叫一个像素。例子里的 `pixels` 就是记录这些点的数组，每个点用 4 个字节。
> - **`Vec`**：Rust 的向量，一串可以变长的数据（第 5 章讲过）。

**C# 这一侧**：

```csharp
using System.Runtime.InteropServices;

public sealed class ImageProcessor : IDisposable
{
    [DllImport("image_rust", CallingConvention = CallingConvention.Cdecl)]
    private static extern IntPtr processor_new(uint width, uint height);

    [DllImport("image_rust", CallingConvention = CallingConvention.Cdecl)]
    private static extern int processor_grayscale(IntPtr ptr);

    [DllImport("image_rust", CallingConvention = CallingConvention.Cdecl)]
    private static extern void processor_free(IntPtr ptr);

    private IntPtr _handle;

    public ImageProcessor(uint width, uint height)
    {
        _handle = processor_new(width, height);
        if (_handle == IntPtr.Zero)
            throw new ArgumentException("Invalid dimensions");
    }

    public void Grayscale()
    {
        if (processor_grayscale(_handle) != 0)
            throw new InvalidOperationException("Processor is null");
    }

    public void Dispose()
    {
        if (_handle != IntPtr.Zero)
        {
            processor_free(_handle);
            _handle = IntPtr.Zero;
        }
    }
}

// 用法——IDisposable 保证 Rust 那边的内存会被释放
using var proc = new ImageProcessor(1920, 1080);
proc.Grayscale();
// proc.Dispose() 会被自动调用 → processor_free() → Rust 丢弃那个 Vec
```

这个类把三个 Rust 函数包了起来，外面的人用不着直接碰它们：

- 开头三行 `[DllImport(...)]` 把 Rust 的三个函数分别对应到三个 C# 方法上，库的名字是 `image_rust`。
- 构造函数 `ImageProcessor(width, height)` 调用 `processor_new`，把拿到的句柄存进 `_handle`。要是拿到的是 `IntPtr.Zero`，说明 Rust 那边没建成，就抛出异常，说尺寸无效。
- `Grayscale()` 调用 `processor_grayscale(_handle)`。返回值不是 0，就抛出异常。
- `Dispose()` 调用 `processor_free(_handle)`，然后把 `_handle` 改成 `IntPtr.Zero`。改成零有一个用处：就算 `Dispose()` 被调用两次，第二次也不会把同一个指针释放两遍。

最后三行是用法。`using var proc = new ImageProcessor(1920, 1080);` 里的 `using` 是 C# 的写法（第 7 章讲过）：它保证 `proc` 离开作用域时，自动调用它的 `Dispose()`。于是链条就接上了：`Dispose()` 调用 `processor_free`，Rust 那边丢弃 `Vec`，内存还回去。C# 这边的人只管新建和使用，清理是自动的。

> **📖 名词解释**
> - **`IDisposable`**：C# 里的一张“我会自己收拾”的清单（接口）。一个类型实现了它，就得提供 `Dispose()` 方法，在里面做清理（第 7 章讲过）。
> - **`SafeHandle`**：C# 里专门用来“拿住一个句柄”的类。它实现了 `IDisposable`，没人再用它的时候，句柄会被自动释放。

> **关键洞察**：这相当于 Rust 版的 C# `SafeHandle` 模式。Rust 的 `Box::into_raw` 和 `Box::from_raw` 负责在 FFI 边界两边移交所有权，C# 这边的 `IDisposable` 包装则保证清理一定会做。

---

## 练习

<details>
<summary><strong>🏋️ 练习：给原始指针做一个安全的包装</strong>（点击展开）</summary>

你从一个 C 库那里收到一个原始指针。请给它写一个安全的 Rust 包装：

```rust
// 模拟的 C 语言接口（API）
extern "C" {
    fn lib_create_buffer(size: usize) -> *mut u8;
    fn lib_free_buffer(ptr: *mut u8);
}
```

> **📖 名词解释**
> - **C 库**：用 C 语言写好、编译成一个包的一批函数，别人可以直接调用。
> - **缓冲区（buffer）**：一块事先准备好、专门用来存放数据的内存。
> - **`extern "C" { ... }`**：写在 Rust 里的一个声明块，意思是：“这些函数是别的地方（这里是 C 库）实现的，我没有它们的代码。”块里声明的函数都是 unsafe 函数，调用时要写进 `unsafe` 块。

要求：

1. 定义一个 `SafeBuffer` 结构体，把原始指针包在里面
2. 实现 `Drop`，在里面调用 `lib_free_buffer`
3. 通过 `as_slice()` 提供一个安全的 `&[u8]` 视图
4. 保证指针为空时，`SafeBuffer::new()` 返回 `None`

> **💡 生活比喻**
> 还是前面那家店。C 库好比后厨：它交给你一张原始指针，只告诉你“货放在这里”，不担保货还在不在。你要做的是站在门口的店员（`SafeBuffer`）：把这张单子收进自己手里，不让顾客直接碰；顾客要看货，你递给他一个安全的切片；打烊时（`SafeBuffer` 被丢弃时），你负责替后厨把货收回去（调用 `lib_free_buffer`）。
>
> 对应到程序里：原始指针是那张单子；安全的切片是 `as_slice()` 给出的 `&[u8]` 视图；打烊时收货，是在 `Drop` 里调用 `lib_free_buffer`。

先自己动手写一写，再展开看答案。

<details>
<summary>🔑 参考答案</summary>

```rust,ignore
struct SafeBuffer {
    ptr: *mut u8,
    len: usize,
}

impl SafeBuffer {
    fn new(size: usize) -> Option<Self> {
        // SAFETY: lib_create_buffer 会返回一个有效的指针，或者空指针（下面会检查）。
        let ptr = unsafe { lib_create_buffer(size) };
        if ptr.is_null() {
            None
        } else {
            Some(SafeBuffer { ptr, len: size })
        }
    }

    fn as_slice(&self) -> &[u8] {
        // SAFETY: ptr 不是空指针（在 new() 里检查过了），len 是
        // 分配时的大小，而且我们独占这块内存。
        unsafe { std::slice::from_raw_parts(self.ptr, self.len) }
    }
}

impl Drop for SafeBuffer {
    fn drop(&mut self) {
        // SAFETY: ptr 是 lib_create_buffer 分配出来的
        unsafe { lib_free_buffer(self.ptr); }
    }
}

// 用法：所有的 unsafe 都关在 SafeBuffer 里面
fn process(buf: &SafeBuffer) {
    let data = buf.as_slice(); // 完全安全的 API
    println!("First byte: {}", data[0]);
}
```

**关键写法**：把 `unsafe` 关进一个小模块里，每处都配上 `// SAFETY:` 注释。对外只提供 100% 安全的公开 API。Rust 的标准库就是这么工作的——`Vec`、`String`、`HashMap` 内部都含有 unsafe 代码，但对外拿出来的都是安全的接口。

这份参考答案是怎么做到“外面 100% 安全”的：

- `new(size)` 只在 `unsafe` 块里调用一次 `lib_create_buffer`，马上检查拿到的指针。是空指针，就返回 `None`，不让一个无效的 `SafeBuffer` 被造出来。所以外面的代码拿到手的 `SafeBuffer`，里面的指针一定不是空的。
- `as_slice(&self)` 用 `std::slice::from_raw_parts(self.ptr, self.len)` 从原始指针造出一个切片。它敢这样做，是因为三条前提都由 `SafeBuffer` 自己保证：指针不是空的（`new` 里查过）；长度就是分配时的大小（存在 `len` 里）；这块内存归它独占（注释里说的 exclusive ownership，独占所有权）。
- `drop` 在 `SafeBuffer` 被丢弃时调用 `lib_free_buffer`，把内存还回去。这一步是自动的：调用的人不用记着去清理，也就不会忘记。
- 使用它的 `process` 函数里没有一行 `unsafe`：它只调用 `buf.as_slice()`，拿到一个普通的切片来用。

</details>
</details>

***
