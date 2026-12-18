## 引用和指针：有什么不一样 {#references-vs-pointers}

> **你将学到什么：** Rust 的引用和 C# 的指针、不安全上下文（unsafe context）有什么不同；生命周期（lifetime）入门；以及为什么编译期给出的安全证明，比 C# 在运行时做的检查（边界检查、防空值的检查）更强。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **引用（reference）**：一张写着“东西放在哪儿”的便签，它不是东西本身。第 7 章讲过的借用，借到手里的就是引用。
> - **指针（pointer）**：同样记着一个地址，可是没有人替你担保它还有效。
> - **不安全上下文（unsafe context）**：C# 里用 `unsafe` 标出来的一块代码，只有在这里面才能用指针。写上它，等于告诉 C#：“这块地方我自己负责。”
> - **生命周期（lifetime）**：给“借用关系能维持多久”做的标记，保证借来的东西还在用时不会被主人扔掉。
> - **编译期 / 运行时**：做饭前看菜谱（编译期：程序还没跑，编译器在检查）和真正开火炒菜（运行时：程序正在跑）。
> - **边界检查（bounds checking）**：读写之前先核对“位置在不在范围内”，超出了范围就叫越界。
> - **防空值检查（null guard）**：动手用一个值之前，先看看它是不是 `null`（什么都没有）。

### C# 的指针（写在不安全上下文里）

先打个比方。

> **💡 生活比喻**
> 你想找一本习题集。
>
> **指针**像一张自己手写的纸条，上面只写着“第三排书架，左边第二格”。没有人替你核对这张纸条：书也许早就被人借走了，格子里也许换成了别的书，纸条却还是那么写。
>
> **引用**像主人当面打给你的借条。借条上除了写着位置，还带着主人的担保：你还在用的时候，这本书不会被扔掉。
>
> 对应到程序里：书是内存里的数据；手写的纸条是指针；带担保的借条是引用；替你核对借条的人，是编译器。

```csharp
// C# 的 unsafe 指针（很少用到）
unsafe void UnsafeExample()
{
    int value = 42;
    int* ptr = &value;  // 指向 value 的指针
    *ptr = 100;         // 解引用，然后修改
    Console.WriteLine(value);  // 100
}
```

这段代码做了三件事：

1. `int value = 42;`：准备一个整数 `value`，值是 42。
2. `int* ptr = &value;`：`&value` 取出 `value` 的地址，`int*` 表示“指向整数的指针”。于是 `ptr` 这张纸条上写好了 `value` 的地址。
3. `*ptr = 100;`：`*ptr` 叫解引用（dereference），也就是顺着地址找到 `value` 本身。这一行把它改成 100，所以最后打印 `value`，得到的是 100。

注意方法开头的 `unsafe`：C# 规定，要用指针，就必须把它放进不安全上下文。

### Rust 的引用（默认就是安全的）

Rust 做同样的事，用不着任何特别的标记：

```rust
// Rust 的引用（永远是安全的）
fn safe_example() {
    let mut value = 42;
    let ptr = &mut value;  // 可变引用
    *ptr = 100;           // 解引用，然后修改
    println!("{}", value); // 100
}

// 用不着 "unsafe" 这个关键字——借用检查器保证了安全
```

对照着看，两边的长相很像，差别在谁来把关：

- `let mut value = 42;`：`mut` 写明“这个值可以改”。不写不行，因为后面要通过引用去改它。
- `let ptr = &mut value;`：`&mut value` 是一个可变引用，也就是第 7 章讲过的可变借用。
- `*ptr = 100;`：和 C# 一样，解引用，然后修改。打印出来同样是 100。
- 整段代码里没有 `unsafe`。C# 是先让你写下“我自己负责”，再让你用指针；Rust 不用你担保，因为借用检查器已经把规矩查过了。

> **📖 名词解释**
> - **借用检查器（borrow checker）**：编译器里专门盯着“借东西的规矩”的那位检查员。你没守规矩，它就报编译错误。
> - **可变引用（mutable reference）**：就是可变借用。同一时刻只能有一个可变借用，而且它还在的时候不能有别的借用，这是第 7 章讲过的借用规则。

### 生命周期入门：写给 C# 程序员

引用最容易出的事故，是它指着的东西已经没了。先打个比方。

> **💡 生活比喻**
> 同学告诉你：“笔记在我家书房第二个抽屉。”过了一个月，你照着去找，可他已经搬家了。你手里那句话（地址）还在，字也没写错，可它指的地方早就不是你要找的东西了。
>
> 这就是悬垂引用：引用还在，它指着的东西已经没了。
>
> 对应到程序里：同学告诉你的地址是引用（或指针）；搬家，是那块内存被收回、东西被丢弃；照着旧地址去找，就是在用一个悬垂引用。

先看 C#：

```csharp
// C# —— 可能返回一些后来会失效的引用
public class LifetimeIssues
{
    public string GetFirstWord(string input)
    {
        return input.Split(' ')[0];  // 返回的是新字符串（安全）
    }
    
    public unsafe char* GetFirstChar(string input)
    {
        // 这样做很危险——把一个指向托管内存的指针返回出去
        fixed (char* ptr = input)
            return ptr;  // ❌ 不好：方法结束后，ptr 就失效了
    }
}
```

这个类里有两个方法，一个安全，一个危险。

- `GetFirstWord` 是安全的。`input.Split(' ')` 把文字按空格切开，`[0]` 取出第一段。切出来的第一段是一个**新**的字符串，不依赖谁，所以把它返回出去没有问题。
- `GetFirstChar` 是危险的。它想返回一个指向 `input` 第一个字符的指针。字符串住在托管内存里，也就是由 .NET 运行时统一管理的地盘。`fixed (char* ptr = input)` 的意思是：在这一小块代码里，把 `input` 按住不许挪动，同时让 `ptr` 指向它。可方法一结束，`fixed` 就管不着了：这块内存可能被挪走，甚至被收回。调用的人手里拿着 `ptr`，却不知道它指的是什么。

再看 Rust。下面三个函数放在一起对比：

```rust
// Rust —— 生命周期检查防住了悬垂引用
fn get_first_word(input: &str) -> &str {
    input.split_whitespace().next().unwrap_or("")
    // ✅ 安全：返回的引用和输入的生命周期相同
}

fn invalid_reference() -> &str {
    let temp = String::from("hello");
    &temp  // ❌ 编译错误：temp 活得不够久
    // temp 在函数结束时就会被丢弃
}

fn valid_reference() -> String {
    let temp = String::from("hello");
    temp  // ✅ 可行：所有权交给了调用者
}
```

- `get_first_word`：参数和返回值都是 `&str`，也就是“借来的一段文字”。`split_whitespace()` 按空白切开文字，`.next()` 取出第一段，`.unwrap_or("")` 表示“一段都没有，就改用空字符串”。返回的那一段是从 `input` 里借出来的一部分，所以它和 `input` 的生命周期相同：只要调用的人还拿着这个返回值，`input` 就必须还在。编译器检查得出这一点，所以它是安全的。
- `invalid_reference`：它在函数里新建了一个 `String`，叫 `temp`，然后想把指向它的引用 `&temp` 返回出去。这就是前面比喻里的“搬家”：`temp` 是局部变量，函数一结束它就被丢弃，可返回的引用还指着它。这就是悬垂引用，Rust 的编译器直接拦下，报出编译错误：`temp` 活得不够久。
- `valid_reference`：改法是不返回引用，把 `temp` 本身返回出去。所有权交给了调用的人，没有任何东西悬在半空。

> **📖 名词解释**
> - **悬垂引用（dangling reference）**：一张过期的便签，它写着的东西已经被扔掉了。指针出了同样的事，叫悬垂指针（dangling pointer）。
> - **托管内存（managed memory）**：C# 里由 .NET 运行时统一管理的内存。
> - **`fixed`（固定）**：C# 的关键字，意思是“把这块托管内存按住，不许挪动它”。
> - **`&str`**：借来的一段文字。
> - **`String`**：Rust 里自己拥有文字的类型。`String::from("hello")` 就是新建一个内容为 `hello` 的 `String`。
> - **丢弃（drop）**：变量走到作用域的尽头，它拥有的值就被清理掉，占的内存还回去。

***

## 内存安全：运行时检查和编译期证明

悬垂引用就是一种破坏内存安全的错误。这一节把 C# 和 Rust 保证内存安全的办法放在一起比：C# 靠运行时检查，Rust 靠编译期证明。先用做饭打个比方。

> **💡 生活比喻**
> 把关有两种做法。
>
> 一种是真正开火炒菜时才把关（运行时）：锅里的油烧过了头，报警器才响。这一锅菜做不成了，好在报警器响得够快，厨房没着火。
>
> 另一种是做饭前看菜谱时就把关（编译期）：哪一步会糊锅、哪一步会烧着，看菜谱的人早就圈了出来。你连火都点不着，得先把菜谱改对。
>
> 对应到程序里：报警器是 C# 的运行时检查，出了错程序会抛出异常，这一步做不成，但内存没被弄坏；看菜谱的人是 Rust 的编译器；它圈出来的问题，就是编译错误。

> **📖 名词解释**
> - **内存安全（memory safety）**：程序不会去读写不属于自己的内存，也不会去用已经失效的内存。
> - **编译期证明（compile-time proof）**：程序还没跑，编译器就对着代码推算一遍，证明某种错误根本发生不了。
> - **安全网（safety net）**：杂技演员脚下那张网，掉下来时接住你。
> - **异常（exception）**：程序运行时出的错。出错时程序“抛出”一个异常，当前这段代码停下来，错误被交给外面去处理。
> - **垃圾回收（Garbage Collection，GC）**：C# 里自动清理“没人再用的内存”的那部分程序。
> - **内存泄漏（memory leak）**：一块内存已经没人用了，却一直没被收回去。漏得多了，程序占的内存越来越多。

### C#：运行时的安全网

先看 C#。下面的 `Buffer` 类里放着一串字节 `data`，`Buffer(int size)` 按给定的大小造出这串字节。它的几个方法，各有一处要靠运行时来兜底：

```csharp
// C# 靠的是运行时检查和垃圾回收（GC）
public class Buffer
{
    private byte[] data;
    
    public Buffer(int size)
    {
        data = new byte[size];
    }
    
    public void ProcessData(int index)
    {
        // 运行时的边界检查
        if (index >= data.Length)
            throw new IndexOutOfRangeException();
            
        data[index] = 42;  // 安全，但检查是在运行时做的
    }
    
    // 有事件和静态引用时，仍然可能发生内存泄漏
    public static event Action<string> GlobalEvent;
    
    public void Subscribe()
    {
        GlobalEvent += HandleEvent;  // 可能造成内存泄漏
        // 忘了取消订阅——对象就不会被回收
    }
    
    private void HandleEvent(string message) { /* ... */ }
    
    // 空引用异常仍然可能发生
    public void ProcessUser(User user)
    {
        Console.WriteLine(user.Name.ToUpper());  // 如果 user.Name 是 null，就会抛出 NullReferenceException
    }
    
    // 数组访问可能在运行时失败
    public int GetValue(int[] array, int index)
    {
        return array[index];  // 可能抛出 IndexOutOfRangeException
    }
}
```

逐个看：

- **`ProcessData`**（处理数据）：往 `data` 的第 `index` 格里写 42。写之前先检查：`index` 达到了数组长度，就越界了，这时抛出 `IndexOutOfRangeException`（越界异常）。注释说它“安全，但检查是在运行时做的”：报警器要等程序跑到这一行才响。
- **`Subscribe`**（订阅）：`GlobalEvent += HandleEvent;` 把 `HandleEvent` 这个方法登记到 `GlobalEvent` 事件上。危险在于忘了取消订阅。`GlobalEvent` 是静态的，程序运行期间一直在；它的登记名单上有一行指着 `Subscribe` 所在的那个对象，垃圾回收器就认为“还有人用你”，永远不来收走它。这就是注释说的内存泄漏。
- **`ProcessUser`**（处理用户）：`user.Name.ToUpper()` 直接把名字转成大写。可 `user.Name` 可能是 `null`，那就当场抛出 `NullReferenceException`（空引用异常）。
- **`GetValue`**（取值）：`array[index]` 直接按位置取数。位置超出了数组长度，就会抛出 `IndexOutOfRangeException`。

> **💡 生活比喻**
> 你向报社订了报纸，报社的送报名单上就多了一行你的地址。后来你搬走了，却忘了退订。只要名单上那一行还在，报社就一直把你当订户，你的地址也就一直被记在名单上，抹不掉。
>
> 对应到程序里：送报名单是事件 `GlobalEvent` 的订阅名单，它长期存在；登记地址是 `GlobalEvent += HandleEvent;`；订户是 `Subscribe` 所在的那个对象；退订是 `GlobalEvent -= HandleEvent;`。忘了退订，名单就一直“记着”这个对象，垃圾回收器也就一直不收走它，这就是内存泄漏。

> **📖 名词解释**
> - **静态的（static）**：属于整个类、不属于某一个对象的东西，程序运行期间一直在。
> - **事件（event）**：C# 里的一种“广播登记处”。别人可以先登记一个方法，事情发生时，登记处挨个调用这些方法。`+=` 是登记（订阅），`-=` 是取消登记（退订）。

### Rust：编译期的保证

同样一个 `Buffer`，换成 Rust 来写：

```rust
struct Buffer {
    data: Vec<u8>,
}

impl Buffer {
    fn new(size: usize) -> Self {
        Buffer {
            data: vec![0; size],
        }
    }
    
    fn process_data(&mut self, index: usize) {
        // 能证明安全的时候，编译器可以把边界检查优化掉
        if let Some(item) = self.data.get_mut(index) {
            *item = 42;  // 安全的访问，编译期就已证明
        }
        // 或者用下标写法，做一次明确的边界检查：
        // self.data[index] = 42;  // 调试版本里会 panic，但内存是安全的
    }
    
    // 不可能发生内存泄漏——所有权系统防住了它
    fn process_with_closure<F>(&mut self, processor: F) 
    where F: FnOnce(&mut Vec<u8>)
    {
        processor(&mut self.data);
        // processor 离开作用域时，会被自动清理
        // 没有办法造出悬垂引用或内存泄漏
    }
    
    // 不可能对空指针解引用——根本没有空指针！
    fn process_user(&self, user: &User) {
        println!("{}", user.name.to_uppercase());  // user.name 不可能是 null
    }
    
    // 数组访问要么有边界检查，要么明明白白写成 unsafe
    fn get_value(array: &[i32], index: usize) -> Option<i32> {
        array.get(index).copied()  // 越界时返回 None
    }
    
    // 或者，如果你清楚自己在做什么，就明明白白写成 unsafe：
    /// # 安全（Safety）
    /// `index` 必须小于 `array.len()`。
    unsafe fn get_value_unchecked(array: &[i32], index: usize) -> i32 {
        *array.get_unchecked(index)  // 快，但边界必须由你手动证明
    }
}

struct User {
    name: String,  // 在 Rust 里，String 不可能是 null
}

// 所有权防住了“释放后使用”（use-after-free）
fn ownership_example() {
    let data = vec![1, 2, 3, 4, 5];
    let reference = &data[0];  // 借用 data
    
    // drop(data);  // 错误：有东西还借着它的时候，不能丢弃它
    println!("{}", reference);  // 这是保证安全的
}

// 借用防住了数据竞争
fn borrowing_example(data: &mut Vec<i32>) {
    let first = &data[0];  // 不可变借用
    // data.push(6);  // 错误：已经被不可变借用的时候，不能再做可变借用
    println!("{}", first);  // 保证不会发生数据竞争
}
```

这段代码要对照着 C# 那段看，C# 留下的四个隐患，这里一个一个回应。

**`process_data`** 回应“越界访问”。它用 `self.data.get_mut(index)`：位置在范围内，就给出 `Some(item)`，让你通过 `item` 改这一格；越界了，就什么都不做。注释里说了两点：能证明安全的时候，编译器可以把边界检查优化掉；想用下标写法 `self.data[index] = 42;` 也可以，只是调试版本里越界的话程序会 panic，内存依然是安全的。

**`process_with_closure`** 回应“内存泄漏”。它接收一个闭包 `processor`，把 `self.data` 可变地借给它用。在这段代码里，内存泄漏不可能发生：所有权系统防住了它，`processor` 一离开作用域就被自动清理。

**`process_user`** 回应“空引用异常”。`user.name` 的类型是 `String`，而在 Rust 里，一个 `String` 值不可能是 `null`，所以不存在“顺着空引用去取东西”这种事故。

**`get_value`** 回应“数组访问可能失败”。它用 `array.get(index)`：在范围内，给出 `Some(值)`；越界了，给出 `None`。“可能失败”明明白白写在了返回类型 `Option<i32>` 里，调用的人必须处理。

**`get_value_unchecked`** 是另一条路。它不做检查，所以快；代价是它必须写成 `unsafe fn`，边界要由你自己证明。函数头上的文档注释写的就是这份要求：`index` 必须小于 `array.len()`。

最后两个函数，演示所有权和借用各防住了一种事故：

- `ownership_example` 防的是释放后使用（use-after-free）：东西已经被释放了，还有人拿着引用去用它。`reference` 借着 `data[0]`，这时想 `drop(data)` 把 `data` 扔掉，编译器不让，因为有东西还借着它。所以打印 `reference` 是保证安全的。
- `borrowing_example` 防的是数据竞争：`first` 不可变地借着 `data[0]`，这时想 `data.push(6)`，这一步需要可变借用，编译器不让。“很多人同时只读”和“一个人独占着写”不能同时出现，这条借用规则保证了不会出现数据竞争。

> **📖 名词解释**
> - **`Vec<u8>`**：一个能变长的列表，里面装的是字节（`u8` 是 0 到 255 的整数）。`vec![0; size]` 造出 `size` 个 0。
> - **panic**：程序报错并停下来。它是 Rust 在运行时的报警器。
> - **`Option`**：盒子里可能有，也可能没有：有就是 `Some(值)`，没有就是 `None`。调用的人必须先看清是哪一种，才能用里面的值。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。`F` 是传进来的闭包的类型；`FnOnce(&mut Vec<u8>)` 是一张能力清单，规定“它是一个能调用的小函数，调用时要交给它一个可变的 `Vec<u8>`”。
> - **`unsafe fn`**：拆掉安全护栏的一个函数。调用它时，编译器不再替你把关，出了问题你自己负责。
> - **文档注释（`///`）**：写在函数头上、介绍这个函数的注释。`# Safety` 是 Rust 的一个约定：专门写一节，说明调用这个 `unsafe` 函数的人必须保证什么。
> - **释放后使用（use-after-free）**：东西已经被释放（还回去了），还有人拿着旧引用去用它。
> - **数据竞争（data race）**：两个线程同时去碰同一块数据，至少有一个在改，又没有先后顺序的保证，结果要看谁先谁后，可能出错。

下面这张图把两边的差别画在一起。上面一块是 C#，下面一块是 Rust；箭头读作“前一样东西对应着后面这件事”。

```mermaid
graph TD
    subgraph "C# 的运行时安全"
        CS_RUNTIME["运行时检查"]
        CS_GC["垃圾回收器"]
        CS_EXCEPTIONS["异常处理"]
        CS_BOUNDS["运行时的边界检查"]
        CS_NULL["空引用异常"]
        CS_LEAKS["可能发生内存泄漏"]
        CS_OVERHEAD["性能开销"]
        
        CS_RUNTIME --> CS_BOUNDS
        CS_RUNTIME --> CS_NULL
        CS_GC --> CS_LEAKS
        CS_EXCEPTIONS --> CS_OVERHEAD
    end
    
    subgraph "Rust 的编译期安全"
        RUST_OWNERSHIP["所有权系统"]
        RUST_BORROWING["借用检查器"]
        RUST_TYPES["类型系统"]
        RUST_ZERO_COST["零成本抽象"]
        RUST_NO_NULL["没有空指针"]
        RUST_NO_LEAKS["没有内存泄漏"]
        RUST_FAST["性能最优"]
        
        RUST_OWNERSHIP --> RUST_NO_LEAKS
        RUST_BORROWING --> RUST_NO_NULL
        RUST_TYPES --> RUST_ZERO_COST
        RUST_ZERO_COST --> RUST_FAST
    end
    
    style CS_NULL fill:#ffcdd2,color:#000
    style CS_LEAKS fill:#ffcdd2,color:#000
    style CS_OVERHEAD fill:#fff3e0,color:#000
    style RUST_NO_NULL fill:#c8e6c9,color:#000
    style RUST_NO_LEAKS fill:#c8e6c9,color:#000
    style RUST_FAST fill:#c8e6c9,color:#000
```

把图翻译成大白话。

上面一块是 C# 的运行时安全：

- “运行时检查”指向“运行时的边界检查”和“空引用异常”：这两样都是等程序跑起来才碰到的。
- “垃圾回收器”指向“可能发生内存泄漏”：有垃圾回收器，内存泄漏仍然可能发生。
- “异常处理”指向“性能开销”。
- 偏红的框是“空引用异常”和“可能发生内存泄漏”，偏橙的框是“性能开销”。

下面一块是 Rust 的编译期安全：

- “所有权系统”指向“没有内存泄漏”。
- “借用检查器”指向“没有空指针”。
- “类型系统”指向“零成本抽象”，“零成本抽象”再指向“性能最优”。
- 偏绿的框是“没有空指针”“没有内存泄漏”和“性能最优”。

> **📖 名词解释**
> - **类型系统（type system）**：一门语言里关于“有哪些类型、它们怎么相处”的全部规矩。Rust 的所有权、借用、生命周期，都是靠它写进编译器的。
> - **零成本抽象（zero-cost abstraction）**：写起来更方便的语法，编译出来的代码和亲手写的高效代码一样快，不多花性能。

---

## 练习

<details>
<summary><strong>🏋️ 练习：找出安全隐患</strong>（点击展开）</summary>

下面这段 C# 代码里藏着一个不容易看出的安全隐患。请把它找出来，再写出对应的 Rust 版本，并解释为什么 Rust 版本**编译不过**：

```csharp
public List<int> GetEvenNumbers(List<int> numbers)
{
    var result = new List<int>();
    foreach (var n in numbers)
    {
        if (n % 2 == 0)
        {
            result.Add(n);
            numbers.Remove(n);  // 隐患：一边遍历，一边修改集合
        }
    }
    return result;
}
```

这段代码想做的事：`GetEvenNumbers` 遍历整数列表 `numbers`，遇到偶数（`n % 2 == 0`，也就是 `n` 除以 2 的余数是 0）就把它加进 `result`，同时从 `numbers` 里把它删掉，最后返回 `result`。先自己找一找、写一写，再展开看答案。

> **💡 生活比喻**
> 老师照着点名册，一个名字一个名字往下念。念到一半，有人在点名册上划掉了一个名字。老师手里的位置就对不上了：有的名字被跳过没点到，有的地方念出来的是已经划掉的。C# 的做法是：点名册一被改动，就立刻喊停，报出错误。
>
> Rust 把这一步提前了：只要你还在照着点名册念，谁也不许改它。“一边念一边改”这种写法，根本过不了编译。
>
> 对应到程序里：点名册是 `numbers`；照着念的老师是 `foreach` 循环；划掉名字是 `numbers.Remove(n)`；喊停，是抛出异常。

<details>
<summary>🔑 参考答案</summary>

**C# 里的隐患**：一边遍历 `numbers`，一边修改它，程序会在*运行时*抛出 `InvalidOperationException`。这种问题在代码评审（code review）时很容易漏掉。

```rust
fn get_even_numbers(numbers: &mut Vec<i32>) -> Vec<i32> {
    let mut result = Vec::new();
    for &n in numbers.iter() {
        if n % 2 == 0 {
            result.push(n);
            // numbers.retain(|&x| x != n);
            // ❌ 错误：不能把 `*numbers` 当成可变的来借用，因为
            //    它同时也被不可变地借用了（借用人是迭代器）
        }
    }
    result
}

// 地道的 Rust 写法：用 partition 或者 retain
fn get_even_numbers_idiomatic(numbers: &mut Vec<i32>) -> Vec<i32> {
    let evens: Vec<i32> = numbers.iter().copied().filter(|n| n % 2 == 0).collect();
    numbers.retain(|n| n % 2 != 0); // 遍历完以后，把偶数移走
    evens
}

fn main() {
    let mut nums = vec![1, 2, 3, 4, 5, 6];
    let evens = get_even_numbers_idiomatic(&mut nums);
    assert_eq!(evens, vec![2, 4, 6]);
    assert_eq!(nums, vec![1, 3, 5]);
}
```

第一个函数 `get_even_numbers` 是照着 C# 直译过来的，它**编译不过**，这正是要你看的地方。`numbers.iter()` 是一个迭代器：一条传送带，每次吐出一个元素。传送带开着的时候，它一直只读地借着 `numbers`，直到循环结束才还。循环体里的 `numbers.retain(...)` 要修改 `numbers`，需要可变借用。可只读借用还没还，就不能再借出去改，所以编译器报错，也就是注释里那两行：不能把 `*numbers` 当成可变的来借用，因为它同时已经被不可变地借走了，借走它的是迭代器。

第二个函数 `get_even_numbers_idiomatic` 是地道的写法，分两步，先遍历，后修改：

1. 先把偶数挑出来，存进 `evens`：`numbers.iter()` 开动传送带，`.copied()` 把每个数复制一份，`.filter(|n| n % 2 == 0)` 只留下偶数，`.collect()` 把它们收进一个新的 `Vec`。这一句结束时，`numbers` 的只读借用也就还回去了。
2. 再修改 `numbers`：`numbers.retain(|n| n % 2 != 0)` 只留下奇数，偶数全部移走。

`main` 检查了结果：`evens` 是 `[2, 4, 6]`，`nums` 剩下 `[1, 3, 5]`。

> **📖 名词解释**
> - **迭代器（iterator）**：一条传送带，每次吐出一个元素，直到没有为止。
> - **`InvalidOperationException`**：C# 的一种异常。用 `foreach` 遍历一个列表时，列表被改动了，就会抛出它。
> - **`retain`**：`Vec` 的一个方法，意思是“只留下满足条件的元素，其余的移走”。括号里的 `|n| n % 2 != 0` 是一个小闭包，写的是条件：`n` 是奇数。
> - **`partition`**：迭代器的一个方法，按条件把元素分成两堆。
> - **`assert_eq!`**：断言两个值相等。不相等，程序就报错停下；相等，就什么都不说。
> - **代码评审（code review）**：别人帮你读一遍代码，找找有没有写错的地方。

**关键洞察**：对于“一边遍历一边修改”这类错误，Rust 的借用检查器在编译期就把它们**整类**挡住了。C# 要到运行时才能发现；很多语言则根本发现不了。

</details>
</details>

***
