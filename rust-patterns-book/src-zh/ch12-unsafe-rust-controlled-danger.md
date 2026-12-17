# 12. Unsafe Rust——可控的危险 🔴

> **你将学到：**
> - `unsafe` 能解锁哪五种“超能力”，各自什么时候才用
> - 怎样写出“健全”的抽象：对外是安全的接口，`unsafe` 只藏在里面
> - 从 Rust 调用 C 语言的 FFI 写法（反过来也行）
> - 常见的未定义行为（UB）陷阱，以及 arena/slab 这两种分配器的写法

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **`unsafe`**：拆掉安全护栏的一小块地方。平时编译器会替你把大部分错误拦在编译之前；写上 `unsafe`，等于告诉编译器“这里我自己负责”。
> - **未定义行为（UB，undefined behavior）**：程序做了语言规矩不允许的事。这时编译器不做任何保证，程序可能崩溃，可能悄悄算错，也可能看起来一切正常。
> - **健全（sound）**：对外的每一层接口都靠得住：只要别人按规矩用你的代码，就绝对不会做出未定义行为。
> - **裸指针（raw pointer，写成 `*const T` 或 `*mut T`）**：只记着一个地址的指针。编译器不像对待普通引用那样替它把关。
> - **FFI**：让两种语言写出来的代码互相调用的一套规矩，这里是 Rust 和 C。

## 五种 unsafe“超能力”

平时，编译器像一位尽职的保安，不让你做任何它检查不了的危险动作。写上 `unsafe`，就是在这一个小区块里对保安说：“这五件事，让我自己做，出了事我负责。”

这五件事是：

```rust
// ============================================================
// 五种 unsafe“超能力”：编译器没办法替你检查的操作
// ============================================================
// unsafe 块只解锁下面这 5 类操作，其余的 Rust 规则照常管用（借用检查、类型系统等）：
//   1. 解引用裸指针（*const T / *mut T）：顺着裸指针去读它指着的东西
//   2. 调用 unsafe 函数（包括调用 C 语言的 FFI）
//   3. 访问或修改可变的全局变量（static mut）
//   4. 实现 unsafe trait
//   5. 访问 union 的字段
// SAFETY: 下面把每一项逐一演示并解释。
unsafe {
    // 1. 解引用裸指针
    // ↓ *const i32 是“只读裸指针”的类型，指向一个 i32
    //   它没有生命周期约束，不做空指针检查，也不追踪所有权
    let ptr: *const i32 = &42;          // → 从引用自动转成裸指针
    let value = *ptr; // 可能是悬垂指针或空指针
    //                ^ 顺着指针去读，编译器不替你检查它靠不靠谱，所以要放进 unsafe

    // 2. 调用 unsafe 函数
    // ↓ Layout（布局）说的是：一块内存要多大、要摆在什么位置上
    //   Layout::new::<T>() 的样子：fn new() -> Layout，给出适合放一个 T 的布局（const fn）
    let layout = std::alloc::Layout::new::<u64>();
    // ↓ alloc::alloc 的样子：unsafe fn alloc(layout: Layout) -> *mut u8
    //   按布局要一块还没初始化的内存，返回裸指针（返回 null 表示没要到）
    let mem = std::alloc::alloc(layout);

    // 3. 访问可变的全局变量
    // ↓ static mut 是一个可以修改的全局变量，谁来改都行，所以多线程访问必须写 unsafe
    static mut COUNTER: u32 = 0;
    COUNTER += 1; // 多个线程同时改，就会撞车（数据竞争）
    //             ^^^^ 编译器保证不了“没有数据竞争”，所以必须放在 unsafe 里

    // 4. 实现 unsafe trait
    // unsafe impl Send for MyType {}   ← 这一行只是示意，真要写，得放在 unsafe 块外面

    // 5. 访问 union 的字段
    // union IntOrFloat { i: i32, f: f32 }   ← union：同一块内存，可以当成 i 读，也可以当成 f 读
    // let u = IntOrFloat { i: 42 };
    // let f = u.f; // 换一种读法去读同一块内存——读出来的多半是没意义的垃圾值
}
```

> **📖 名词解释**
> - **数据竞争（data race）**：两个线程同时改同一个地方，谁先谁后说不准，结果就乱了。
> - **`Layout`（布局）**：一块内存的“尺寸和摆放说明”。
> - **`union`**：几个字段共用同一块内存的结构。同一时刻只有其中一个字段的值是有意义的。
> - **悬垂指针**：还记着一个旧地址的指针，可那个地址上的东西已经不在了。

> **关键原则**：写上 `unsafe`，**并不会关掉借用检查器和类型系统**。
> 它只解锁上面这五种特定的能力，其余所有 Rust 规则照样有效。

### 写出健全的抽象：外面安全，里面才用 unsafe

用 `unsafe` 的正确目的，是在危险操作的外面包一层**安全的壳**。

> **💡 生活比喻**
> 墙上的插座面板：你看到的只有安全的插孔，手指怎么摸都碰不到电；带电的电线全藏在面板里面，只有电工才会打开它。
>
> 对应到程序里：面板上的插孔，是对外公开的安全方法；面板里的电线，是藏在内部的 `unsafe`；使用你这个类型的人，就是插插头的人——他只会用到安全的那一面。

下面手写一个固定容量的缓冲区 `StackBuf`，看看这层“面板”是怎么包出来的：

```rust
// ============================================================
// 健全的抽象：StackBuf——把 unsafe 包在安全的壳里
// ============================================================
// 设计思路：对外的公开方法全部安全，unsafe 只出现在里面最小的一小块。
//   - 用 MaybeUninit<T> 表示“可能还没初始化”的内存
//   - 用 len 字段记住“前 len 个（从 0 到 len）已经填好了”
//   - Drop 时只清理已经填好的那部分，避免出问题
// Vec 这类容器，内部就是这样做的。

/// 一个容量固定的、放在栈上的缓冲区。
/// 对外的公开方法全是安全的——unsafe 都藏在内部。
pub struct StackBuf<T, const N: usize> {
    // ↓ MaybeUninit<T>：允许这块内存“先不填内容”
    //   它和 T 占的地方一样大，但读它之前必须保证已经填过值
    //   去读一块还没初始化的 MaybeUninit，是未定义行为
    data: [std::mem::MaybeUninit<T>; N],
    len: usize,
}

impl<T, const N: usize> StackBuf<T, N> {
    pub fn new() -> Self {
        StackBuf {
            // 每个格子各是一个 MaybeUninit——这一步不需要 unsafe。
            // `const { ... }` 块（Rust 1.79 以后才能用）让我们把一个
            // 不是 Copy 的常量表达式重复 N 次。
            // ↓ MaybeUninit::uninit 的样子：fn uninit() -> MaybeUninit<T>
            //   造一个“还没填内容”的 MaybeUninit（这不算未定义行为，因为还没去读它）
            data: [const { std::mem::MaybeUninit::uninit() }; N],
            len: 0,
        }
    }

    // ↓ push 的样子：fn push(&mut self, value: T) -> Result<(), T>
    //   满了就返回 Err(value)——把值原样“退还”给调用的人，不会弄丢
    pub fn push(&mut self, value: T) -> Result<(), T> {
        if self.len >= N {
            return Err(value); // 缓冲区满了——把值还给调用的人
        }
        // SAFETY: len < N，所以 data[len] 没有越界。
        // 我们往这个 MaybeUninit 格子里放进一个有效的 T。
        // ↓ MaybeUninit::new 的样子：fn new(val: T) -> MaybeUninit<T>
        //   用 value 造一个“已经填好”的 MaybeUninit
        self.data[self.len] = std::mem::MaybeUninit::new(value);
        self.len += 1;
        Ok(())
    }

    // ↓ get 的样子：fn get(&self, index: usize) -> Option<&T>
    //   返回一个借来看的引用；下标越界就返回 None
    pub fn get(&self, index: usize) -> Option<&T> {
        if index < self.len {
            // SAFETY: index < len，而 data[0..len] 这一段全都已经填好了。
            // ↓ assume_init_ref 的样子：unsafe fn assume_init_ref(&self) -> &T
            //   向编译器保证“这里已经填好了”，然后借出 &T（要写 unsafe，因为编译器自己验证不了）
            Some(unsafe { self.data[index].assume_init_ref() })
        } else {
            None
        }
    }
}

// ↓ Drop trait 的样子：fn drop(&mut self)
//   StackBuf 离开作用域时自动调用，负责收拾干净
impl<T, const N: usize> Drop for StackBuf<T, N> {
    fn drop(&mut self) {
        // SAFETY: data[0..len] 都已经填好了——可以放心地一个一个清理掉。
        for i in 0..self.len {
            // ↓ assume_init_drop 的样子：unsafe fn assume_init_drop(&mut self)
            //   就地把已经填好的值清理掉，不用先搬出来
            //   对带析构函数的类型（比如 String）必须这样做，否则会漏内存
            unsafe { self.data[i].assume_init_drop(); }
        }
    }
}
```

**写健全 `unsafe` 代码的三条规矩**：

1. **把理由写下来**——每一处 `// SAFETY:` 注释都要说明“为什么这样做不会出事”
2. **包起来**——`unsafe` 待在安全的接口里面，用的人不管怎么调用都碰不到未定义行为
3. **越小越好**——只把非写不可的那一小块标成 `unsafe`

### FFI：从 Rust 调用 C

> **💡 生活比喻**
> 两个国家做生意，语言不通。FFI 就像约定的“通关口岸”：双方商量好一套固定的交接手续（怎么传参数、名字怎么写），货就能顺利过关。

```rust
// ============================================================
// FFI 模式：Rust 和 C 互相调用
// ============================================================
// FFI（Foreign Function Interface，外部函数接口）要记住这几样：
//   - extern "C"：照 C 语言的规矩声明函数（参数怎么传、名字怎么起，都按 C 的规矩来）
//   - #[no_mangle]：别改函数名。Rust 默认会给函数名加一串“姓氏前缀”，C 那边认不出来；
//                   加上它，C 才能按原名找到这个函数
//   - 裸指针 *const T / *mut T 对应 C 的 const T* / T*
//   - CString / CStr 用来处理“以 null 结尾”的 C 字符串

// 声明 C 函数长什么样：
// ↓ extern "C" 块里声明的是外面（C 语言那边）的函数，"C" 指定了交接规矩（参数怎么传、谁来收拾）
//   块里的函数都是 unsafe 的（编译器没法验证你写的签名和 C 那边一模一样）
extern "C" {
    // ↓ 这个样子对应 C 的 size_t strlen(const char* s)
    //   *const c_char 对应 C 的 const char*
    fn strlen(s: *const std::ffi::c_char) -> usize;
    // ↓ 可变参数函数：... 对应 C 的 printf(const char* fmt, ...)
    fn printf(format: *const std::ffi::c_char, ...) -> std::ffi::c_int;
}

// 安全的包装：
// ↓ safe_strlen 的样子：fn safe_strlen(s: &str) -> usize
//   把 unsafe 的 FFI 调用包进一个安全的接口里
fn safe_strlen(s: &str) -> usize {
    // ↓ CString::new 的样子：fn new(t: impl Into<Vec<u8>>) -> Result<CString, NulError>
    //   造一个以 null 结尾的 C 字符串；输入里如果有 \0 字节，就会失败
    let c_string = std::ffi::CString::new(s).expect("string contains null byte");
    // SAFETY: c_string 是一个有效的、以 null 结尾的字符串，并且在调用期间一直活着。
    // ↓ as_ptr 的样子：fn as_ptr(&self) -> *const c_char
    //   返回一个裸指针，指向里面那个以 null 结尾的字符串
    unsafe { strlen(c_string.as_ptr()) }
}

// 反过来，让 C 调用 Rust（把函数导出给 C）：
// ↓ #[no_mangle]：别改函数名，这样 C 那边的链接器才能按名字找到它
//   pub extern "C"：按 C 的规矩导出，C 那边能看懂这个签名
#[no_mangle]
pub extern "C" fn rust_add(a: i32, b: i32) -> i32 {
    a + b
}
```

**FFI 里常见的对应类型**：

| Rust | C | 说明 |
|------|---|-------|
| `i32` / `u32` | `int32_t` / `uint32_t` | 位数固定，两边一致，放心用 |
| `*const T` / `*mut T` | `const T*` / `T*` | 裸指针 |
| `std::ffi::CStr` | `const char*`（借用） | 以 null 结尾；只是借来看，不负责释放 |
| `std::ffi::CString` | `char*`（拥有） | 以 null 结尾；自己拥有一份，用完自己负责 |
| `std::ffi::c_void` | `void` | “不指明类型”的指针目标 |
| `Option<fn(...)>` | 可空函数指针 | `None` 相当于 NULL |

### 常见的未定义行为（UB）陷阱

下面每一种，都是踩了就不能怪编译器的事：

| 陷阱 | 示例 | 为什么是未定义行为 |
|---------|---------|------------|
| 空指针解引用 | `*std::ptr::null::<i32>()` | 跟着一个空指针去读，永远是未定义行为 |
| 悬垂指针 | `drop()` 之后再去解引用 | 那块内存可能已经被别人拿去用了 |
| 数据竞争 | 两个线程同时写 `static mut` | 没有同步，两个线程一起改同一个地方 |
| 错误的 `assume_init` | `MaybeUninit::<String>::uninit().assume_init()` | 去读一块还没初始化的内存。**注意**：`[const { MaybeUninit::uninit() }; N]`（Rust 1.79 以后才能用）是造 `MaybeUninit` 数组的安全办法——不需要 `unsafe`，也不需要 `assume_init`（见上面的 `StackBuf::new()`）。 |
| 别名违规 | 给同一份数据同时造出两个 `&mut` | 违反了 Rust“同一时刻只能有一个人可写借”的规矩 |
| 无效的枚举值 | `std::mem::transmute::<u8, bool>(2)` | `bool` 只允许是 0 或 1 |

> **正式项目里，什么时候才用 `unsafe`**：
> - 在 FFI 的交界处（要调用 C/C++ 代码）
> - 性能攸关的内部循环（为了省掉边界检查）
> - 造基础工具（`Vec`、`HashMap`——它们内部都用了 unsafe）
> - 写应用逻辑时，能不用就不用

### 自定义分配器——Arena 与 Slab 模式

> **📖 名词解释**
> - **分配器（allocator）**：程序要地方放数据时，负责“划一块地方给它”的那位管理员。
> - **分配 / 释放**：划一块地方出来给数据用；用完了把这块地方还回去。
> - **内存碎片**：用过的空位零零碎碎散在各处，加起来不小，却凑不出一整块大的。
> - **use-after-free**：一块内存已经释放了，却还有人拿着旧地址去用它。这是很危险的错误。

在 C 语言里，遇到特殊的用法，你会自己写一个替代 `malloc()` 的东西：一次把所有东西一起释放的 arena 分配器、专门放“同样大小”对象的 slab 分配器，或者给高吞吐系统用的池分配器。Rust 通过 `GlobalAlloc` trait 和各种分配器 crate，也能做到同样的事。它还多了一样本事：带生命周期作用域的 arena，能**在编译期就挡住 use-after-free**。

#### Arena 分配器——批量分配，批量释放

> **💡 生活比喻**
> 教室后面的白板。开会时谁想写就上去写，不用找空位，也不用擦别人写过的东西，所以写得特别快。散会时，值日生把整块板子“哗”地一下全擦掉。谁也别想单独擦掉自己写的那一行。
>
> 对应到程序里：白板是 arena，往白板上写就是分配，散会擦板就是把整个 arena 释放。

Arena 分配内存的办法特别简单：手里拿着一个指针，每有人要地方，就把它往前挪一段，挪出来的那块给对方用。单个对象不能单独释放，要释放就是整个 arena 一起释放。所以它特别适合“处理一个请求”“处理一帧数据”这种干完就一起收尾的场合：

```rust
// ============================================================
// Arena 分配器：一起分配，一起释放
// ============================================================
// bumpalo::Bump 的做法是“把指针往前挪一格”，所以分配特别快（约 2ns）。
//   - alloc 返回一个带着 arena 生命周期的引用
//   - 没法单独释放某个对象，要释放就是整个 arena 一起释放
//   - 编译期就管好作用域：arena 的引用逃不出它的生命周期（不会 use-after-free）

use bumpalo::Bump;

fn process_sensor_frame(raw_data: &[u8]) {
    // 为这一帧数据要用的内存，开一个 arena
    // ↓ Bump::new 的样子：fn new() -> Bump
    //   造一个空的 arena（第一次 alloc 时才会真正申请一大块内存）
    let arena = Bump::new();

    // 往 arena 里放对象——每个大约 2ns（只是把指针往前挪）
    // ↓ Bump::alloc 的样子：fn alloc<T>(&self, val: T) -> &mut T
    //   把 val 搬进 arena 的内存里，返回一个可以改它的引用
    //   这个引用的生命周期跟着 arena 走——arena 被释放，引用就失效
    let header = arena.alloc(parse_header(raw_data));
    // ↓ alloc_slice_fill_default 的样子：fn alloc_slice_fill_default<T: Default>(&self, len: usize) -> &mut [T]
    //   分配一个长度为 len 的切片，每个元素都用 Default::default() 填上
    let readings: &mut [f32] = arena.alloc_slice_fill_default(header.sensor_count);

    // ↓ chunks(4) 把切片按“每 4 个字节一组”依次取出来；enumerate 顺便告诉你这是第几组
    for (i, chunk) in raw_data[header.payload_offset..].chunks(4).enumerate() {
        if i < readings.len() {
            // ↓ try_into 试着把 &[u8] 变成 [u8; 4]，长度对不上就返回 Err
            //   f32::from_le_bytes 把 4 个字节按“小端序”（低位在前）拼成一个 f32
            readings[i] = f32::from_le_bytes(chunk.try_into().unwrap());
        }
    }

    // 用 readings 做一些计算……
    // ↓ iter() 一个一个地给出 &f32；sum::<f32>() 把它们全部加起来
    let avg = readings.iter().sum::<f32>() / readings.len() as f32;
    println!("Frame avg: {avg:.2}");

    // `arena` 在这里被释放——刚才分配的所有东西，一步就全还回去了
    // 不用逐个对象去清理，也不会留下内存碎片
}
# fn parse_header(_: &[u8]) -> Header { Header { sensor_count: 4, payload_offset: 8 } }
# struct Header { sensor_count: usize, payload_offset: usize }
```

**Arena 与标准分配器对比**：

| 方面 | `Vec::new()` / `Box::new()` | `Bump` arena |
|--------|---------------------------|--------------|
| 分配速度 | ~25ns（malloc） | ~2ns（只是把指针往前挪） |
| 释放速度 | 一个对象一个对象地清理 | O(1)：一次全部释放 |
| 内存碎片 | 有（程序跑久了会出现） | arena 内部没有碎片 |
| 生命周期安全 | 堆上，`Drop` 时释放 | arena 的引用，编译期就管好作用域 |
| 使用场景 | 通用 | 一次请求、一帧数据、一批任务 |

#### `typed-arena`——类型安全的 Arena

如果一个 arena 里放的都是同一种类型，`typed-arena` 这个库的接口更简单，它返回的引用带着 arena 的生命周期：

```rust
// ============================================================
// typed-arena：类型安全的 Arena（只放一种类型）
// ============================================================
// arena 里只放一种类型时，typed-arena 的接口更简单。
//   - 返回带 arena 生命周期的引用，编译期就不让它逃出去
//   - 适合搭 AST、图这种“自己引用自己”的数据结构

use typed_arena::Arena;

// ↓ 生命周期 'a 串起了节点和子节点的引用，保证树里所有引用活得一样久
struct AstNode<'a> {
    value: i32,
    children: Vec<&'a AstNode<'a>>,      // → 子节点引用的是同一个 arena 里的节点
}

fn build_tree() {
    // ↓ Arena::new 的样子：fn new() -> Arena<T>
    //   造一个空 arena，专门放 AstNode 这一种类型
    let arena: Arena<AstNode<'_>> = Arena::new();

    // 放进几个节点——返回的 &AstNode 带着 arena 的生命周期
    // ↓ typed_arena::Arena::alloc 的样子：fn alloc(&self, value: T) -> &mut T
    //   返回值的生命周期绑在 arena 上，arena 被释放后引用就失效
    let root = arena.alloc(AstNode { value: 1, children: vec![] });
    let left = arena.alloc(AstNode { value: 2, children: vec![] });
    let right = arena.alloc(AstNode { value: 3, children: vec![] });

    // 搭成一棵树——只要 `arena` 还活着，这些引用就都有效
    // （如果树建好以后还要改它，就得用“内部可变性”的写法）

    println!("Root: {}, Left: {}, Right: {}", root.value, left.value, right.value);

    // `arena` 在这里被释放——所有节点一步全部释放
}
```

> **📖 名词解释**
> - **AST（抽象语法树）**：把一段代码按结构画成的一棵树。编译器看代码，第一步就是把它变成这棵树。

#### Slab 分配器——固定大小对象池

> **💡 生活比喻**
> 游泳馆的一排储物柜：每个柜子一样大，都有编号。存东西时，服务员给你一个柜号；取东西时报柜号；用完了把柜子还回去，下一个人还可以用这个柜子。
>
> 对应到程序里：柜子是槽位，柜号是 key，存东西是 `insert`，报柜号取东西是 `get` / `get_mut`，还柜子是 `remove`。

Slab 分配器事先准备好一排大小相同的格子（槽位）。对象可以单独放进去、单独取出来，但所有格子一样大——所以不会有内存碎片，存和取都只要固定的 O(1) 时间：

```rust
// ============================================================
// Slab 分配器：固定大小的对象池
// ============================================================
// slab::Slab 事先准备好一排大小相同的槽位，按编号访问。
//   - insert 返回一个 key（usize 编号），存入只要 O(1)
//   - get/get_mut 凭 key 访问，O(1)
//   - remove 把槽位还回去，下次 insert 会重复用它——不会产生内存碎片
// 它和操作系统内核里的 kmem_cache 差不多，只是类型安全。

use slab::Slab;

struct Connection {
    id: u64,
    buffer: [u8; 1024],
    active: bool,
}

fn connection_pool_example() {
    // 为连接事先准备好一个 slab
    // ↓ Slab::with_capacity 的样子：fn with_capacity(capacity: usize) -> Slab<T>
    //   事先准备好 capacity 个槽位，免得运行时再扩容
    let mut connections: Slab<Connection> = Slab::with_capacity(256);

    // insert 返回一个 key（usize 编号）—— O(1)
    // ↓ Slab::insert 的样子：fn insert(&mut self, val: T) -> usize
    //   把值放进去，返回它的 key（槽位编号）
    let key1 = connections.insert(Connection {
        id: 1001,
        buffer: [0; 1024],
        active: true,
    });

    let key2 = connections.insert(Connection {
        id: 1002,
        buffer: [0; 1024],
        active: true,
    });

    // 凭 key 访问—— O(1)
    // ↓ get_mut 的样子：fn get_mut(&self, key: usize) -> Option<&mut T>
    //   返回可以修改的引用；key 不对就返回 None
    if let Some(conn) = connections.get_mut(key1) {
        // ↓ copy_from_slice 的样子：fn copy_from_slice(&mut self, src: &[u8])
        //   要求两边长度相同，一个字节一个字节地复制
        conn.buffer[0..5].copy_from_slice(b"hello");
    }

    // remove 把值取出来—— O(1)，槽位留给下次 insert 用
    // ↓ Slab::remove 的样子：fn remove(&mut self, key: usize) -> T
    //   取出并返回值，把这个槽位标成“空闲”
    let removed = connections.remove(key2);
    assert_eq!(removed.id, 1002);

    // 下次 insert 会重复使用刚还回来的槽位——不会产生内存碎片
    let key3 = connections.insert(Connection {
        id: 1003,
        buffer: [0; 1024],
        active: true,
    });
    assert_eq!(key3, key2); // 果然重复用了同一个槽位！
}
```

> **📖 名词解释**
> - **槽位（slot）**：池子里一个固定大小的格子。
> - **key（键）**：找东西用的编号，相当于柜号。
> - **O(1)**：不管池子里有多少东西，花的时间都一样，不会因为东西多而变慢。

#### 实现最小化 Arena（用于 `no_std`）

在用不了 `bumpalo` 的裸机环境里，可以用 `unsafe` 手写一个最小的 arena：

```rust
// ============================================================
// 最小 Arena：no_std 环境下，手写的 bump 分配器
// ============================================================
// 这个例子把 arena 分配器的底层做法摊开给你看。
//   - 用 UnsafeCell 拿到“只有 &self 也能改里面”的能力（内部可变性）
//   - 用 Cell 存一个可以改的游标（offset）
//   - 用裸指针 + ptr::write 真正完成分配
// ⚠️ 这是教学用的例子，正式项目请用 bumpalo。

// ↓ cfg_attr：条件编译的标注。不是在跑测试时，就打开 no_std（不链接标准库）
#![cfg_attr(not(test), no_std)]

// ↓ Layout 说的是内存布局（多大、怎么对齐），分配时要用
use core::alloc::Layout;
// ↓ Cell：只能在单个线程里用的内部可变性（放的是 Copy 类型，比如 usize）
//   UnsafeCell：内部可变性的最底层零件（通过 &self 拿到 *mut T 的唯一合法途径）
use core::cell::{Cell, UnsafeCell};

/// 一个简单的 bump 分配器，背后是一段固定大小的字节数组。
/// 它不是线程安全的——在多线程环境里，每个线程各用一个，或者自己加锁。
///
/// **重要**：和 `bumpalo` 一样，这个 arena 被释放时，不会去调用
/// 里面各个对象的析构函数。那些实现了 `Drop` 的类型会漏掉自己的资源
/// （文件句柄、套接字等）。只往里放“没有 `Drop` 也无所谓”的类型，
/// 或者在释放 arena 之前，先把它们手动 drop 掉。
pub struct FixedArena<const N: usize> {
    // 这里必须用 UnsafeCell：我们是拿着 &self 去改 buf 的。
    // 不用 UnsafeCell 的话，把 &self.buf 变成 *mut u8 就是未定义行为
    //（违反了 Rust 的别名规矩——共享引用的意思就是“不会改”）。
    // ↓ UnsafeCell<[u8; N]>：告诉编译器“这块内存可能会被别人同时改”
    buf: UnsafeCell<[u8; N]>,
    // ↓ Cell<usize>：用 set/get 改游标，不需要 &mut self
    offset: Cell<usize>, // 有了它，拿着 &self 也能分配（内部可变性）
}

impl<const N: usize> FixedArena<N> {
    // ↓ const fn：在编译期或 const 上下文里也能调用
    pub const fn new() -> Self {
        FixedArena {
            // ↓ UnsafeCell::new 的样子：fn new(value: T) -> UnsafeCell<T>
            buf: UnsafeCell::new([0; N]),
            // ↓ Cell::new 的样子：fn new(value: T) -> Cell<T>
            offset: Cell::new(0),
        }
    }

    /// 在 arena 里放一个 `T`。地方不够就返回 `None`。
    // ↓ 泛型函数 alloc<T>：什么类型都能放
    //   它的样子：fn alloc<T>(&self, value: T) -> Option<&mut T>
    //   返回的引用，生命周期绑在 &self 上
    pub fn alloc<T>(&self, value: T) -> Option<&mut T> {
        // ↓ Layout::new::<T> 的样子：fn new() -> Layout（const fn）
        //   给出放一个 T 需要多大、怎么对齐
        let layout = Layout::new::<T>();
        // ↓ Cell::get 的样子：fn get(&self) -> T（要求 T: Copy）
        //   读出游标现在在哪
        let current = self.offset.get();

        // 向上取整到对齐的位置
        // ↓ 位运算：把 current 向上对齐到 layout.align() 的倍数
        //   原理：(x + a - 1) & !(a - 1)，这里的 a 是 2 的幂
        let aligned = (current + layout.align() - 1) & !(layout.align() - 1);
        let new_offset = aligned + layout.size();

        if new_offset > N {
            return None; // arena 满了
        }

        // ↓ Cell::set 的样子：fn set(&self, val: T)
        //   把游标挪到新的位置
        self.offset.set(new_offset);

        // SAFETY:
        // - `aligned` 在 `buf` 的范围之内（上面已经检查过）
        // - 对齐是对的（按 T 的要求对齐过）
        // - 没有别名：每次 alloc 给出的都是独一无二、互不重叠的一块
        // - UnsafeCell 允许我们通过 &self 去修改
        // - arena 比返回的引用活得久（这一点要调用的人保证）
        let ptr = unsafe {
            // ↓ UnsafeCell::get 的样子：fn get(&self) -> *mut T
            //   返回内部数据的裸指针（这就是内部可变性的入口）
            let base = (self.buf.get() as *mut u8).add(aligned);
            //      ^^^^                             ^^^
            //      转为字节指针                    ptr::add 按字节偏移（指针运算）
            let typed = base as *mut T;     // → 把它当成 T 的指针来用
            // ↓ ptr::write 的样子：unsafe fn write<T>(dst: *mut T, src: T)
            //   把 value 写进一块还没初始化的内存；它不读旧值（所以不会把旧值清理两次）
            typed.write(value);
            &mut *typed                    // → 把裸指针变成可变引用
        };

        Some(ptr)
    }

    /// 把 arena 清空——之前分配出去的东西全部作废。
    ///
    /// # Safety
    /// 调用的人必须保证：手里已经没有任何指向这个 arena 里数据的引用。
    // ↓ unsafe fn：调用的人要自己守好约定（不能留着已经作废的引用）
    pub unsafe fn reset(&self) {
        self.offset.set(0);
    }

    pub fn used(&self) -> usize {
        self.offset.get()
    }

    pub fn remaining(&self) -> usize {
        N - self.offset.get()
    }
}
```

> **📖 名词解释**
> - **`Cell` 和 `UnsafeCell`**：两种“拿着只读引用也能改里面”的工具。`UnsafeCell` 是最底层的零件，`Cell` 是在它上面包的一层更安全的壳。
> - **游标（cursor）**：一个记着“写到哪儿了”的箭头。
> - **对齐（alignment）**：有些类型必须从“某个数的倍数”那样的位置开始放，这个数就是它的对齐要求。
> - **析构函数**：值被扔掉时自动运行的清理代码。

#### 选择分配器策略

> **注意**：下面这张图用的是 Mermaid 画图语法。GitHub 和带 `mermaid` 插件的 mdBook 能把它画出来；在普通的 Markdown 查看器里，你只会看到原始的图代码。

```mermaid
graph TD
    A["你的分配模式是什么？"] --> B{都是相同类型？}
    A --> I{"环境？"}
    B -->|是| C{需要单独释放？}
    B -->|否| D{需要单独释放？}
    C -->|是| E["<b>Slab</b><br/>slab crate<br/>O(1) 存入 + 取出<br/>按编号访问"]
    C -->|否| F["<b>typed-arena</b><br/>一起存入，一起释放<br/>引用受生命周期保护"]
    D -->|是| G["<b>标准分配器</b><br/>Box、Vec 等<br/>通用的 malloc"]
    D -->|否| H["<b>Bump arena</b><br/>bumpalo crate<br/>约 2ns 存入，O(1) 一起释放"]
    
    I -->|no_std| J["FixedArena（自己写）<br/>或 embedded-alloc"]
    I -->|std| K["bumpalo / typed-arena / slab"]
    
    style E fill:#91e5a3,color:#000
    style F fill:#91e5a3,color:#000
    style G fill:#89CFF0,color:#000
    style H fill:#91e5a3,color:#000
    style J fill:#ffa07a,color:#000
    style K fill:#91e5a3,color:#000
```

| C 里的做法 | Rust 里的对应写法 | 好在哪 |
|-----------|----------------|---------------|
| 自己写的 `malloc()` 内存池 | 用 `#[global_allocator]` 实现 | 类型安全、好调试 |
| `obstack`（GNU） | `bumpalo::Bump` | 有生命周期管着，不会 use-after-free |
| 内核的 slab（`kmem_cache`） | `slab::Slab<T>` | 类型安全、按编号访问 |
| 在栈上开临时缓冲区 | `FixedArena<N>`（见上文） | 不用堆，可以在 `const` 里构造 |
| `alloca()` | `[T; N]` 或 `SmallVec` | 大小编译期就定好，没有未定义行为 |

> **交叉引用**：想知道裸机上怎么设置分配器（用 `embedded-alloc` 写 `#[global_allocator]`），请看《面向 C 程序员的 Rust 培训》第 15.1 章“全局分配器设置”，那一章讲了嵌入式设备启动时该怎么搭。

> **关键要点——Unsafe Rust**
> - 把不变量写清楚（`SAFETY:` 注释），把 `unsafe` 包在安全的接口后面，范围越小越好
> - `[const { MaybeUninit::uninit() }; N]`（Rust 1.79 以后）取代了以前用 `assume_init` 的坏写法
> - FFI 要用到 `extern "C"`、`#[repr(C)]`，还要小心处理空指针和生命周期
> - Arena 和 slab 分配器是拿“通用的灵活性”换“分配的速度”

> **另请参阅：**[第 4 章——PhantomData](ch04-phantomdata-types-that-carry-no-data.md)讲变型（variance）和 drop 检查是怎么和 `unsafe` 代码打交道的。[第 9 章——智能指针](ch09-smart-pointers-and-interior-mutability.md)讲 Pin 和自引用类型。

---

### 练习：围绕 Unsafe 的安全封装 ★★★（约 45 分钟）

写一个 `FixedVec<T, const N: usize>`：一个容量固定、放在栈上的数组容器。要求：

- `push(&mut self, value: T) -> Result<(), T>`：满了就返回 `Err(value)`
- `pop(&mut self) -> Option<T>`：取出并去掉最后一个元素
- `as_slice(&self) -> &[T]`：借出已经填好的那一段
- 对外公开的方法必须全是安全的；所有 `unsafe` 都要包在里面，并写上 `SAFETY:` 注释
- `Drop` 必须把已经填好的元素清理干净

<details>
<summary>🔑 参考答案</summary>

```rust
// ============================================================
// 练习答案：FixedVec——容量固定、放在栈上的数组容器
// ============================================================
// 这是 Vec 的简化版，用的是 MaybeUninit + unsafe 的标准写法：
//   - data 数组用 MaybeUninit 表示“一部分已经填好，一部分还没”
//   - len 记着“前 len 个（从 0 到 len）已经填好了”
//   - push 往里放一个新元素，pop 把最后一个取出来交还给你
//   - as_slice 用 from_raw_parts 把 MaybeUninit 切片当成 T 切片来用
//   - Drop 把已经填好的元素一个一个清理掉

use std::mem::MaybeUninit;

pub struct FixedVec<T, const N: usize> {
    data: [MaybeUninit<T>; N],           // → 每个格子可能还没填
    len: usize,
}

impl<T, const N: usize> FixedVec<T, N> {
    pub fn new() -> Self {
        FixedVec {
            // ↓ [const { MaybeUninit::uninit() }; N]（Rust 1.79 以后才能用）
            //   安全地造出 N 个“还没填”的 MaybeUninit，不用 unsafe
            data: [const { MaybeUninit::uninit() }; N],
            len: 0,
        }
    }

    pub fn push(&mut self, value: T) -> Result<(), T> {
        if self.len >= N { return Err(value); }
        // SAFETY: len < N，所以 data[len] 没有越界。
        // ↓ MaybeUninit::new 的样子：fn new(val: T) -> MaybeUninit<T>
        //   用 value 造一个“已经填好”的格子
        self.data[self.len] = MaybeUninit::new(value);
        self.len += 1;
        Ok(())
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 { return None; }
        self.len -= 1;
        // SAFETY: data[len] 已经填好了（减 1 之前 len > 0）。
        // ↓ assume_init_read 的样子：unsafe fn assume_init_read(&self) -> T
        //   把值读出来并拿走（这一格并不清空），所以要保证以后不再读这一格
        //   它和 assume_init_ref 不同：那个只借出引用（&T），这个是把值的所有权拿走
        Some(unsafe { self.data[self.len].assume_init_read() })
    }

    pub fn as_slice(&self) -> &[T] {
        // SAFETY: data[0..len] 都已经填好了，而且 MaybeUninit<T>
        // 和 T 的内存布局一模一样。
        // ↓ slice::from_raw_parts 的样子：unsafe fn from_raw_parts<T>(data: *const T, len: usize) -> &'static [T]
        //   用“裸指针 + 长度”造一个切片（要写 unsafe：必须保证指针有效、长度正确、数据已经填好）
        // ↓ as_ptr 返回 MaybeUninit<T> 的指针，as *const T 把它当成 T 的指针（布局一样，合法）
        unsafe { std::slice::from_raw_parts(self.data.as_ptr() as *const T, self.len) }
    }

    pub fn len(&self) -> usize { self.len }
    pub fn is_empty(&self) -> bool { self.len == 0 }
}

// ↓ Drop：把已经填好的元素清理掉，免得漏掉资源（比如 String 占的堆内存）
impl<T, const N: usize> Drop for FixedVec<T, N> {
    fn drop(&mut self) {
        // SAFETY: data[0..len] 都已经填好了——一个一个 drop。
        for i in 0..self.len {
            // ↓ assume_init_drop 的样子：unsafe fn assume_init_drop(&mut self)
            //   就地把已经填好的值清理掉，省得先搬出来
            unsafe { self.data[i].assume_init_drop(); }
        }
    }
}

fn main() {
    let mut v = FixedVec::<String, 4>::new();
    // ↓ String::from(&str) 的简写（Into 自动转换）
    v.push("hello".into()).unwrap();
    v.push("world".into()).unwrap();
    assert_eq!(v.as_slice(), &["hello", "world"]);
    // ↓ pop 返回 Some(String)，所有权交还给你
    assert_eq!(v.pop(), Some("world".into()));
    assert_eq!(v.len(), 1);
}
```

</details>

***
