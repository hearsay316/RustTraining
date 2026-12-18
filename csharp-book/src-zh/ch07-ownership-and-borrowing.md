## 弄懂所有权 {#understanding-ownership}

> **你将学到什么：** Rust 的所有权系统——为什么 `let s2 = s1` 会让 `s1` 作废（C# 复制引用时可不是这样）；
> 所有权的三条规则，`Copy` 类型和 `Move` 类型，用 `&` 和 `&mut` 来借用，
> 还有借用检查器是怎样代替垃圾回收的。
>
> **难度：** 🟡 中级

所有权是 Rust 最与众不同的特点，对 C# 开发者来说，也是最大的一次思路转变。我们一步一步来讲。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **值（value）**：程序里存着的一份数据，比如数字 `42`、一段文字，或者一个列表。
> - **所有权（ownership）**：每个值都有唯一的主人。主人把它交出去（move，移动）以后，自己就不能再用了。
> - **移动（move）**：主人把值交给别人。交出去以后，原来的主人就不能再用它，新主人成了唯一的主人。
> - **借用（borrow）**：不把值拿走，只是向主人借来用一用。很多人可以同时只读借，但同一时刻只能有一个人可写借。
> - **借用检查器（borrow checker）**：编译器里专门盯着“借东西的规矩”的那位检查员。你没守规矩，它就报编译错误。
> - **垃圾回收器（garbage collector，简称 GC）**：C# 里自动清理“没人再用的内存”的那部分程序。Rust 没有它，管理内存的活交给了所有权。
> - **作用域（scope）**：一个变量还“活着”的那段代码范围，通常就是它所在的那对大括号 `{ }` 里面。“离开作用域”就是走到了这个范围的尽头。
> - **丢弃（drop）**：主人离开作用域时，它拥有的值被清理掉，占的内存还回去。
> - **编译期 / 运行时（compile time / runtime）**：做饭前看菜谱（编译期：程序还没跑，编译器在检查）和真正开火炒菜（运行时：程序正在跑）。

先打个比方。

> **💡 生活比喻**
> 把一个值想成一本登记在你名下的书，你是它唯一的主人。
>
> 你把书**送**给同学，书就归他了。书还是原来那一本，没有人重新抄一本，只是换了主人；可你手里空了，从此不能再拿这本书来看。这是移动。
>
> 同学并不想把书据为己有，只是想看一看，那就可以向你**借**：书还是你的，只是暂时给他用。这是借用。
>
> 对应到程序里：书是值；登记的主人，是拥有这个值的变量；送书是移动；借书是借用。

### C# 的内存模型（复习）

“内存模型”说的是一门语言怎样管理内存：数据放在哪儿，由谁来清理。先用 C# 回忆一下。下面的代码把一个列表交给另一个方法，交完以后接着用它。

```csharp
// C# —— 自动内存管理
public void ProcessData()
{
    var data = new List<int> { 1, 2, 3, 4, 5 };
    ProcessList(data);
    // 到这里 data 仍然可以用
    Console.WriteLine(data.Count);  // 一切正常
    
    // 等到再也没有引用指向它时，GC 会把它清理掉
}

public void ProcessList(List<int> list)
{
    list.Add(6);  // 改动的是原来那个列表
}
```

这段代码先新建一个列表 `data`，里面是 1 到 5，然后把它交给 `ProcessList`。要看的是交完之后：`data` 照样能用，读 `data.Count` 一切正常。`ProcessList` 里那句 `list.Add(6)` 改动的是原来那个列表，因为 `list` 和 `data` 指向的是同一个对象。至于清理，开头那句注释说了，C# 是“自动内存管理”：等到再也没有引用指向这个列表，GC 会把它清理掉，你不用写清理的代码。

> **📖 名词解释**
> - **内存模型（memory model）**：一门语言管理内存的一套做法：数据放在哪儿，由谁清理，什么时候清理。
> - **`List<int>`**：C# 里能变长的列表，里面装 `int`。
> - **`Count`**：列表里元素的个数。
> - **引用（reference）**：一张写着“东西放在哪儿”的地址条，它不是东西本身。两个引用指向同一个对象时，通过其中一个去改动，另一个也看得见。

### Rust 的所有权规则

Rust 把“一个值归谁管”定成了三条规矩：

1. **每个值都正好有一个主人**（除非你自己选用 `Rc<T>`/`Arc<T>` 来共享所有权——见 [智能指针](ch07-3-smart-pointers-beyond-single-ownership.md)一节）
2. **主人离开作用域时，这个值就被丢弃**（确定性的清理——见 [Drop](ch07-3-smart-pointers-beyond-single-ownership.md#drop-rusts-idisposable)一节）
3. **所有权可以转手（移动）**

用大白话说：一样东西只登记在一个主人名下；主人一离开作用域，东西当场收走，而且什么时候收，事先说得准；你也可以把东西整个送给别人。下面的代码把三条规矩都用上了。

```rust
// Rust —— 明确的所有权管理
fn process_data() {
    let data = vec![1, 2, 3, 4, 5];  // data 拥有这个向量
    process_list(data);              // 所有权移动给了函数
    // println!("{:?}", data);       // ❌ 错误：data 的所有权已经不在这里了
}

fn process_list(mut list: Vec<i32>) {  // 现在这个向量归 list 所有
    list.push(6);
    // 函数结束时，list 在这里被丢弃
}
```

和 C# 那段对照着看。同样是把列表交给另一个函数，Rust 这边 `process_list(data);` 一执行，所有权就**移动**进了函数。`data` 这个名字还在，可它名下已经什么都没有了，所以注释里那行 `println!` 真写上去，编译器会拦下，原因就是注释里写的：`data` 的所有权已经不在这里了。

再看被调用的 `process_list`：参数写的是 `mut list: Vec<i32>`，意思是“把向量本身交给我，而且我可能要改它”。函数结束时，`list` 离开作用域，这个向量就在那里被丢弃。C# 那边要等 GC 来清理，Rust 这边是主人一走，当场清理。

三条规矩在这里都对上了：向量先归 `data` 所有（规矩一）；交给函数的时候所有权转手（规矩三）；`list` 一离开作用域就被丢弃（规矩二）。

> **📖 名词解释**
> - **`vec![...]`**：新建一个向量（`Vec`），也就是 Rust 里能变长的列表。`vec![1, 2, 3, 4, 5]` 造出一个装着这五个数的 `Vec`；`Vec<i32>` 表示“装 `i32` 的向量”。
> - **`println!("{:?}", ...)`**：按调试格式打印，`:?` 表示把内容原样列出来（第 3 章讲过）。
> - **`mut` 参数**：参数名前面写 `mut`，表示“这个参数归函数所有，而且函数可以改它”。
> - **`push`**：往向量末尾加一个元素。
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。一个类型把清单上的事都做到了，就叫“实现了这个 trait”。
> - **`Rc<T>` / `Arc<T>`**：Rust 里让几个主人共用一个值的两种类型，属于智能指针（带额外管理功能的收纳盒）。本书后面讲智能指针时细说。
> - **确定性（deterministic）**：每次都一样，能提前说准。这里指“什么时候清理”能提前算出来：主人一离开作用域，马上清理。
> - **`Drop`**：一个 trait，清单上只有一件事：这个值被扔掉之前要做些什么。主人离开作用域时，Rust 自动做这件事。

### 给 C# 程序员讲讲“移动”

先打个比方。

> **💡 生活比喻**
> 还是那本登记在你名下的书。把书“给别人”有两种给法。
>
> C# 的 `var reference = original;` 是**递一张地址条**：`reference` 拿到的只是一张写着“书在哪儿”的地址条。书还是那一本，还放在老地方，谁都没有把它搬走，也没有抄一本。现在两个人手里各有一张地址条，顺着都能找到这本书，也都能在书上改动。
>
> Rust 的 `let moved = original;` 是**把书送人**：书整个交给 `moved`，你手里那张登记卡当场作废。注意，书还是那一本，变的只是主人。
>
> 对应到程序里：书是数据（这里是一个列表）；地址条是 C# 的引用；送书是 Rust 的移动。

```csharp
// C# —— 复制的是引用，对象留在原地不动
// （只有引用类型——也就是类——才是这样；
//   像 struct 这样的 C# 值类型，做法不一样）
var original = new List<int> { 1, 2, 3 };
var reference = original;  // 两个变量指向同一个对象
original.Add(4);
Console.WriteLine(reference.Count);  // 4 —— 同一个对象
```

这段 C# 做了什么：`reference = original` 之后，两个变量指向同一个对象。往 `original` 里加一个 `4`，再数 `reference` 的元素个数，得到的是 `4`，不是 `3`，因为它们本来就是同一个列表。注释还提醒了一句：只有引用类型（用 `class` 造出来的）才这样，像 `struct` 这样的值类型是另一回事，本章后面会讲到。

```rust
// Rust —— 所有权被转手了
let original = vec![1, 2, 3];
let moved = original;       // 所有权转手了
// println!("{:?}", original);  // ❌ 错误：这份数据已经不归 original 所有了
println!("{:?}", moved);    // ✅ 可以：现在这份数据归 moved 所有
```

Rust 这边，`let moved = original;` 做的是移动，不是复制：数据还是那一份数据，只是主人从 `original` 换成了 `moved`。所以再用 `original` 去打印，编译器会拦下；用 `moved` 去打印，一切正常。

> **📖 名词解释**
> - **引用类型 / 值类型（reference type / value type）**：C# 里，`class` 造出来的是引用类型，变量里装的不是东西本身，而是一张写着“东西在哪儿”的地址条；`struct` 造出来的是值类型，变量里直接装着东西本身。
> - **堆（heap）**：仓库，空间大，但要登记、找起来慢一点。`new` 出来的对象放在这里。

### Copy 类型和 Move 类型

有的值，一赋给别人，原来那份就作废，这样的类型叫 Move 类型；也有的值，赋给别人是照着抄一份，原来那份照样能用，这样的类型叫 Copy 类型。先打个比方。

> **💡 生活比喻**
> 整数这样的值，小得像一张写着电话号码的小纸条。同学想要，你不用把纸条给他，照着抄一张给他就行：他手里一张，你手里一张，两张都能用，互不影响。这是 `Copy`。
>
> 一本厚厚的笔记就换一种给法：整本给他，你不再用它。这是 `Move`。
>
> 对应到程序里：电话号码纸条是 `i32` 这样的简单类型；厚笔记是 `String` 这种内容放在仓库（堆）里的类型。

```rust
// Copy 类型（类似 C# 的值类型）—— 是复制，不是移动
let x = 5;        // i32 实现了 Copy
let y = x;        // 把 x 复制一份给 y
println!("{}", x); // ✅ 可以：x 仍然有效

// Move 类型（类似 C# 的引用类型）—— 是移动，不是复制  
let s1 = String::from("hello");  // String 没有实现 Copy
let s2 = s1;                     // s1 被移动到 s2
// println!("{}", s1);           // ❌ 错误：s1 已经无效了
```

两段对照着看。第一段，`x` 是整数 `5`，类型 `i32` 实现了 `Copy`，所以 `let y = x;` 是把值复制一份给 `y`，之后 `x` 照样可以打印。第二段，`String` 没有实现 `Copy`，所以 `let s2 = s1;` 是移动：`s1` 被移走，再打印 `s1` 就出错。

一句话记住：类型实现了 `Copy`，赋值就是复制，原来那份还能用；类型没有实现 `Copy`，赋值就是移动，原来那份作废。

注释里的两个“类似”也能对上：Copy 类型像 C# 的值类型，赋值时都是真的复制一份；Move 类型像 C# 的引用类型，赋值时都不复制数据本身。不同的是上一小节刚看过的：C# 复制引用以后，两个变量都能用；Rust 移动以后，只有新主人能用。怎样让一个类型变成 Copy 类型，本章后面会讲到。

> **📖 名词解释**
> - **Copy 类型 / Move 类型**：赋值时直接复制一份的类型叫 Copy 类型，比如整数；赋值时转移所有权的类型叫 Move 类型，比如 `String` 和 `Vec`。
> - **`Copy`**：一个 trait，清单上的事是“我可以被原样复制，复制完原来那份照样能用”。
> - **`String`**：Rust 里归你自己所有的字符串，可以变长。`String::from("hello")` 用一段文字造出一个 `String`。
> - **实现（implement）**：注释里的 “i32 implements Copy”，意思就是“`i32` 实现了 `Copy`”。

### 实际例子：交换两个值

```csharp
// C# —— 简单的引用交换
public void SwapLists(ref List<int> a, ref List<int> b)
{
    var temp = a;
    a = b;
    b = temp;
}
```

C# 的写法是这样的：参数前面的 `ref` 让方法能直接改动调用者的变量。借一个临时变量 `temp` 倒一下手，`a` 和 `b` 就换过来了。动的只是两个引用，列表本身没有动。

```rust
// Rust —— 照着所有权的规矩来交换
fn swap_vectors(a: &mut Vec<i32>, b: &mut Vec<i32>) {
    std::mem::swap(a, b);  // 自带的交换函数
}

// 或者手动交换
fn manual_swap() {
    let mut a = vec![1, 2, 3];
    let mut b = vec![4, 5, 6];
    
    let temp = a;  // 把 a 移动到 temp
    a = b;         // 把 b 移动到 a
    b = temp;      // 把 temp 移动到 b
    
    println!("a: {:?}, b: {:?}", a, b);
}
```

Rust 有两种写法。第一种省事：`swap_vectors` 的两个参数都是 `&mut Vec<i32>`，意思是“把两个向量借给我，而且我要改它们”，然后调用标准库自带的 `std::mem::swap`，它替你交换。

第二种是手动交换，正好用上刚学的移动。`temp`、`a`、`b` 就像三张登记卡来回倒手：先把 `a` 名下的向量转给 `temp`，再把 `b` 名下的转给 `a`，最后把 `temp` 名下的转给 `b`。每一步都是移动，所以每走一步，被移走的那个变量手里就空了，要等下一步重新赋值才能再用。`a` 和 `b` 要声明成 `mut`，因为它们各自都被重新赋了值；`temp` 不用，它只被赋值一次。打印出来，`a` 是 `[4, 5, 6]`，`b` 是 `[1, 2, 3]`，确实换过来了。

> **📖 名词解释**
> - **`&mut Vec<i32>`**：一个可变借用：把 `Vec<i32>` 借来用，而且可以改。`&mut` 马上细讲。
> - **标准库（standard library）**：Rust 自带的那一箱工具，名字叫 `std`。
> - **`std::mem::swap`**：标准库里自带的交换函数，把两个变量的值互换。
> - **`let mut` 变量**：用 `let mut` 声明的变量，之后可以重新赋值。

***

## 借用入门 {#borrowing-basics}

借用有点像在 C# 里拿到一个引用，但多了编译期给的安全保证。先打个比方。

> **💡 生活比喻**
> 还是那本登记在你名下的书。同学想看，你不用把书送他：给他一张借条，写明“书在哪儿”。拿着借条的人只是借来看，书还是你的。你自己也在看，不妨别人同时看，所以**同时可以有很多人借去看**。
>
> 想在书上做笔记的人，规矩就严了：**同一时刻只能借给一个人写**，而且他在写的时候，别人连看都不行。想一想就明白：他写到一半，你看在眼里的是半截内容；两个人同时写，字就叠在一起了。
>
> 对应到程序里：书是值；借条是引用；只借去看的叫不可变借用，写成 `&`；借去写的叫可变借用，写成 `&mut`。

### C# 的引用参数

```csharp
// C# —— ref 和 out 参数
public void ModifyValue(ref int value)
{
    value += 10;
}

public void ReadValue(in int value)  // 只读引用
{
    Console.WriteLine(value);
}

public bool TryParse(string input, out int result)
{
    return int.TryParse(input, out result);
}
```

C# 里，在参数前面写 `ref`、`in` 或者 `out`，传的都是变量的引用，不是值本身，只是给的权限不同。`ref`：调用之前变量要先有值，方法里可以改它，改的就是调用者的那个变量。`in`：只读引用，方法只能看，不能改。`out`：由方法负责给它赋值，专门用来把结果带出来。`TryParse` 就是常见的例子：试着把一段文字变成整数，结果通过 `out result` 带出去。

> **📖 名词解释**
> - **参数（parameter）**：函数或方法名后面括号里列出来的东西，调用时要把值交给它们。
> - **`ref` / `in` / `out`**：C# 的三个关键字，写在参数前面，意思都是“按引用传递”，区别只在给的权限。
> - **`int.TryParse`**：C# 自带的方法，试着把一段文字（比如 `"42"`）变成整数：成功就返回 `true`，并把结果放进 `out` 参数；失败就返回 `false`。

### Rust 的借用

```rust
// Rust —— 用 & 和 &mut 借用
fn modify_value(value: &mut i32) {  // 可变借用
    *value += 10;
}

fn read_value(value: &i32) {        // 不可变借用
    println!("{}", value);
}

fn main() {
    let mut x = 5;
    
    read_value(&x);      // 不可变地借用
    modify_value(&mut x); // 可变地借用
    
    println!("{}", x);   // x 仍然归这里所有
}
```

对照 C# 那段：`read_value(value: &i32)` 像 `in`，只是借来看看，不能改；`modify_value(value: &mut i32)` 像 `ref`，借来可以改。调用的时候，`&x` 是“只读地借 `x`”，`&mut x` 是“可改地借 `x`”。

逐行看 `main`：`x` 一开始是 `5`。`read_value(&x);` 把它借出去打印了一遍，不改。`modify_value(&mut x);` 把它借出去改成 `6`，函数里那句 `*value += 10;` 的 `*` 是顺着借用找到后面的值本身，再把它加 10。

最要紧的是最后那行注释：借出去两次以后，`x` 仍然归这里所有。借用只是借，所有权没有转手，所以最后能接着打印 `x`，打印出来是 `6`。

> **📖 名词解释**
> - **不可变借用 / 可变借用（immutable borrow / mutable borrow）**：不可变借用（`&`）是只读地借，借来看看，不能改，可以同时有很多个；可变借用（`&mut`）是可写地借，借来可以改，同一时刻只能有一个。它们也叫不可变引用、可变引用。
> - **`*value`（解引用，dereference）**：顺着借用找到后面的值本身。`*value += 10` 改的是 `x` 本身。
> - **`main` 函数**：程序的入口，程序从这里开始跑。

### 借用规则（编译时强制检查！）

这三条规矩不靠你自觉，编译器在编译期就替你查好了。先打个比方。

> **💡 生活比喻**
> 教室门口坐着一位检查员，叫借用检查器。你还没动手，他先对着你的代码把借还记录核对一遍：谁在借书看，谁要在书上写。只要发现“有人在写，同时还有人借去看”，或者“两个人同时借去写”，他就当场把你拦下，指出是哪一行。程序连跑都跑不起来，所以这类错误没机会在运行时冒出来。

```rust
fn borrowing_rules() {
    let mut data = vec![1, 2, 3];
    
    // 规则 1：同时有多个不可变借用，没问题
    let r1 = &data;
    let r2 = &data;
    println!("{:?} {:?}", r1, r2);  // ✅ 可以
    
    // 规则 2：同一时刻只能有一个可变借用
    let r3 = &mut data;
    // let r4 = &mut data;  // ❌ 错误：不能可变地借用两次
    // let r5 = &data;      // ❌ 错误：已经被可变借用期间，不能再不可变地借用
    
    r3.push(4);  // 用一用这个可变借用
    // r3 到这里离开作用域
    
    // 规则 3：前面的借用结束以后，可以再次借用
    let r6 = &data;  // ✅ 现在可以了
    println!("{:?}", r6);
}
```

把三条规则落到代码上：

- 规则 1：`r1` 和 `r2` 同时只读地借着 `data`。很多个只读借在一起没有问题，所以能一起打印。
- 规则 2：`r3` 是可变借用。它还在的时候，再来第二个可变借用（`r4`），或者来一个不可变借用（`r5`），都是错误，这两行只能留在注释里。
- 规则 3：等前面的借用结束，`r6` 又可以借了。

有一处容易看漏：`r1`、`r2` 一直留到函数末尾，怎么 `let r3 = &mut data;` 不报错？看注释里“r3 到这里离开作用域”的位置：它写在 `r3` 最后一次被使用的地方，而不是函数的末尾。在现在的 Rust 里，一个借用等到最后一次被用完，就算结束了，不必拖到函数末尾。`r1`、`r2` 在那句 `println!` 之后不再使用，它们的借用就结束了，所以 `r3` 可以接着借；`r3.push(4)` 用完之后，`r3` 的借用也结束了，`r6` 才能借。

> **📖 名词解释**
> - **编译错误（compile error）**：程序还没跑，编译器就报出来的错。它和运行时错误不同，运行时错误是程序跑起来以后才冒出来的。

### C# 对比 Rust：引用安全

```csharp
// C# —— 可能的运行时错误
public class ReferenceSafety
{
    private List<int> data = new List<int>();
    
    public List<int> GetData() => data;  // 返回指向内部数据的引用
    
    public void UnsafeExample()
    {
        var reference = GetData();
        
        // 另一个线程可能在这里改动 data！
        Thread.Sleep(1000);
        
        // reference 可能已经无效，或者内容变了
        reference.Add(42);  // 可能有竞态
    }
}
```

这个类把自己内部的列表 `data` 原样交了出去：`GetData()` 返回的是一个指向内部数据的引用，拿到它的人可以随便改。`UnsafeExample` 里，`reference` 拿到引用以后先睡了一秒（`Thread.Sleep(1000)`，单位是毫秒）。就在这一秒里，另一个线程可能已经改动了 `data`。等它醒来再执行 `reference.Add(42)`，手里的 `reference` 可能已经无效，或者指的东西已经变了。这样写，编译器不会拦你，问题要到运行时才可能出现，这就是注释说的“可能的运行时错误”和“可能有竞态”。

```rust
// Rust —— 编译期的安全
pub struct SafeContainer {
    data: Vec<i32>,
}

impl SafeContainer {
    // 返回不可变借用 —— 调用的人不能改它
    // 比起 &Vec<i32>，更推荐 &[i32] —— 这样能接受的范围最广
    pub fn get_data(&self) -> &[i32] {
        &self.data
    }
    
    // 返回可变借用 —— 保证是独占访问
    pub fn get_data_mut(&mut self) -> &mut Vec<i32> {
        &mut self.data
    }
}

fn safe_example() {
    let mut container = SafeContainer { data: vec![1, 2, 3] };
    
    let reference = container.get_data();
    // container.get_data_mut();  // ❌ 错误：正被不可变借用期间，不能可变地借用
    
    println!("{:?}", reference);  // 用一用这个不可变引用
    // reference 到这里离开作用域
    
    let mut_reference = container.get_data_mut();  // ✅ 现在可以了
    mut_reference.push(4);
}
```

Rust 把规矩写进了方法的签名里。`get_data(&self)` 返回 `&[i32]`，是一个不可变借用：调用的人只能看，不能改。`get_data_mut(&mut self)` 返回 `&mut Vec<i32>`，是一个可变借用，而且注释说了，保证是独占访问。

`safe_example` 里，先是 `reference` 不可变地借着里面的数据。这时想调用 `get_data_mut()` 去可变地借，编译器拦下，依据的是上一小节的规则 2。等 `reference` 用完，`mut_reference` 再去可变地借用，就没有问题了，可以放心地 `push(4)`。同一个隐患，C# 要到运行时才暴露，Rust 在编译期就挡住了。

> **📖 名词解释**
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。“另一个线程”就是另一个工人，他和你同时干活，谁先谁后说不准。
> - **竞态（race condition）**：两件事的先后顺序说不准，结果可能出错。这里指：你拿着引用还没用完，另一个线程已经把数据改了。
> - **签名（signature）**：一个函数或方法对外的“说明书”：它接收什么，交回什么类型。
> - **`&self` / `&mut self`**：方法参数里的 `self`，指调用这个方法的那个东西自己。`&self` 是只读地借它，`&mut self` 是可改地借它。所以光看方法的第一行，就知道它会不会改动数据。
> - **`&[i32]`（切片，slice）**：借来的一段连续的元素，只能读。一个 `&Vec<i32>` 可以当成 `&[i32]` 来用，反过来不行，所以注释说“接受范围最广的类型”时要选它。

***

## 移动语义 {#move-semantics}

“移动语义”（move semantics）是一条规矩：赋值和传参的时候，转手的是所有权，不是复制一份。下面把 C# 和 Rust 放在一起比。

### C# 的值类型和引用类型

```csharp
// C# —— 值类型是复制的
struct Point
{
    public int X { get; set; }
    public int Y { get; set; }
}

var p1 = new Point { X = 1, Y = 2 };
var p2 = p1;  // 复制
p2.X = 10;
Console.WriteLine(p1.X);  // 还是 1

// C# —— 引用类型共用同一个对象
var list1 = new List<int> { 1, 2, 3 };
var list2 = list1;  // 复制引用
list2.Add(4);
Console.WriteLine(list1.Count);  // 4 —— 同一个对象
```

在 C# 里，赋值的时候发生什么，要看类型：

- `Point` 是用 `struct` 造的，属于值类型。`var p2 = p1;` 是真的复制了一份，所以把 `p2.X` 改成 10 以后，`p1.X` 还是 1，两个互不影响。
- `List<int>` 属于引用类型。`var list2 = list1;` 复制的只是引用，两个变量指向同一个对象，所以往 `list2` 里加一个数，`list1.Count` 也变成 4。

> **📖 名词解释**
> - **`struct`**：自定义类型的一种写法，C# 和 Rust 里都有，把几项数据打包在一起。`Point` 里有两项：`X` 和 `Y`。

### Rust 的移动语义

```rust
// Rust —— 不是 Copy 类型的，默认都是移动
#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

fn move_example() {
    let p1 = Point { x: 1, y: 2 };
    let p2 = p1;  // 移动（不是复制）
    // println!("{:?}", p1);  // ❌ 错误：p1 已经被移走了
    println!("{:?}", p2);    // ✅ 可以
}

// 想让它能复制，就实现 Copy trait
#[derive(Debug, Copy, Clone)]
struct CopyablePoint {
    x: i32,
    y: i32,
}

fn copy_example() {
    let p1 = CopyablePoint { x: 1, y: 2 };
    let p2 = p1;  // 复制（因为它实现了 Copy）
    println!("{:?}", p1);  // ✅ 可以
    println!("{:?}", p2);  // ✅ 可以
}
```

同样是只有两个整数的小结构体，两个例子的结果却相反，差别只在上面那一行 `#[derive(...)]`：

- 第一个 `Point` 只派生了 `Debug`，没有 `Copy`。所以 `let p2 = p1;` 是移动，之后 `p1` 不能再用，那行打印只能留在注释里；`p2` 可以打印。
- 第二个 `CopyablePoint` 多派生了 `Copy` 和 `Clone`。所以 `let p2 = p1;` 是复制，`p1` 和 `p2` 都能打印。

对照 C# 那段：C# 的 `struct` 赋值时天生就是复制；Rust 的 `struct` 默认是移动，除非你明明白白地给它加上 `Copy`。

> **📖 名词解释**
> - **派生（derive）**：让编译器自动替你写好一段固定套路的代码。`#[derive(Debug, Copy, Clone)]` 的意思是“请编译器自动给这个类型实现括号里列出的那些 trait”。
> - **`Debug`**：一个 trait，清单上的事是“能用调试格式把自己打印出来”，也就是 `{:?}` 那种打印。
> - **`Clone`**：一个 trait，清单上的事是“可以明确地复制出一份新的”，比如调用 `.clone()`。Rust 规定，实现了 `Copy` 的类型必须也实现 `Clone`，所以这两个要一起写。

### 值在什么时候被移动

```rust
fn demonstrate_moves() {
    let s = String::from("hello");
    
    // 1. 赋值会移动
    let s2 = s;  // s 被移动到 s2
    
    // 2. 调用函数会移动
    take_ownership(s2);  // s2 被移动进函数里
    
    // 3. 从函数返回也会移动
    let s3 = give_ownership();  // 返回值被移动到 s3
    
    println!("{}", s3);  // s3 是有效的
}

fn take_ownership(s: String) {
    println!("{}", s);
    // s 在这里被丢弃
}

fn give_ownership() -> String {
    String::from("yours")  // 所有权移动给调用者
}
```

注释列出了三种会让值移动的时刻，这段代码各演示了一次：

1. **赋值**：`let s2 = s;`。`s` 名下的字符串转给了 `s2`，`s` 从此不能再用。
2. **调用函数**：`take_ownership(s2);`。`take_ownership` 的参数写的是 `s: String`，要的是字符串本身，所以 `s2` 的所有权被移进了函数。函数打印完就结束，参数 `s` 在那里被丢弃。
3. **从函数返回**：`give_ownership()` 在里面造了一个新字符串，直接返回出去。所有权转给了调用它的人，落在新变量 `s3` 手里，所以最后能打印 `s3`。

> **📖 名词解释**
> - **调用者（caller）**：调用函数的那段代码。这里是 `demonstrate_moves`。

### 用借用来避免移动

```rust
fn demonstrate_borrowing() {
    let s = String::from("hello");
    
    // 借用，而不是移动
    let len = calculate_length(&s);  // s 是被借用的
    println!("'{}' has length {}", s, len);  // s 仍然有效
}

fn calculate_length(s: &String) -> usize {
    s.len()  // s 不归这个函数所有，所以不会被丢弃
}
```

不想把值送出去，就用借用。`calculate_length(&s)` 里，`&s` 是把 `s` 借给函数，不是送。函数的参数是 `s: &String`，它拿到的只是一个借用，字符串并不归它，所以函数结束时不会把字符串丢掉。回到外面，`s` 仍然有效，可以接着打印，打印出来是 `'hello' has length 5`。

对照上一小节的 `take_ownership(s2)`：那个函数拿走了所有权，值一去不回；这个函数只是借，用完东西还是你的。

> **📖 名词解释**
> - **`usize`**：一种不会是负数的整数类型，Rust 常用它表示个数和长度。`.len()` 算出来的就是这个类型，所以 `calculate_length` 的返回类型写的是 `usize`。

***

## 内存管理：GC 对比 RAII

清理内存这件事，C# 和 Rust 用的是两套完全不同的办法：C# 靠垃圾回收（GC），Rust 靠所有权，再加上一个叫 RAII 的做法。先打个比方。

> **💡 生活比喻**
> 把程序的内存想成一间教室，数据是教室里的东西。
>
> C# 的教室里有一位清洁员，叫垃圾回收器。东西用完了，你随手一放就行，清洁员隔一阵子来一趟，把没人再用的东西收走。省心。可他什么时候来、这一趟要收拾多久，你说了不算；他打扫的时候，教室里的活动常常得先停一停。
>
> Rust 的教室没有清洁员，立的是另一条规矩：每样东西都登记在一个人名下，这个人一离开教室，就把自己名下的东西当场收拾干净。什么时候收拾、由谁收拾，清清楚楚。
>
> 对应到程序里：教室是内存；清洁员是垃圾回收器（GC）；“主人一离开就收拾”，就是主人离开作用域、值被丢弃，也就是 RAII 在做的事。

### C# 的垃圾回收

```csharp
// C# —— 自动内存管理
public class Person
{
    public string Name { get; set; }
    public List<string> Hobbies { get; set; } = new List<string>();
    
    public void AddHobby(string hobby)
    {
        Hobbies.Add(hobby);  // 内存自动分配
    }
    
    // 不需要显式清理 —— GC 会处理
    // 但对资源，要用 IDisposable 模式
}

using var file = new FileStream("data.txt", FileMode.Open);
// 'using' 保证 Dispose() 会被调用
```

`Person` 这个类里有一个爱好列表 `Hobbies`。`AddHobby` 往里加一项时，内存是自动分配的。你从来不用写“清理 `Hobbies`”的代码，注释说了，不需要显式清理，GC 会处理。

不过有一类东西叫资源（比如打开的文件），注释说它们要用 `IDisposable` 模式。最后两行就是用法：`using var file = ...` 打开一个叫 `data.txt` 的文件，`using` 保证这个变量离开作用域时，它的 `Dispose()` 会被调用，文件被关掉。

> **📖 名词解释**
> - **分配（allocation）**：程序向内存要一块地方，用来放新做的数据。
> - **显式（explicit）**：明明白白写出来的。
> - **资源（resource）**：程序用到的、用完要还回去的东西，比如打开的文件、网络连接。
> - **`IDisposable` 模式（pattern）**：C# 里专门用来释放资源的一套写法。它的核心是 `IDisposable`：实现了它的类要提供一个 `Dispose()` 方法，专门负责释放资源。
> - **`using`**：C# 的关键字，保证变量离开作用域时 `Dispose()` 一定被调用。
> - **`FileStream`**：C# 里代表“一个打开的文件”的类，可以对着它读和写。

### Rust 的所有权和 RAII

先说 RAII 是什么。它的全称是 Resource Acquisition Is Initialization，中文叫“资源获取即初始化”：一拿到资源（比如打开文件），就立刻把它交给一个变量看管；这个变量离开作用域时，资源自动还回去（文件自动关掉）。在 Rust 里，这件事靠的是所有权和 `Drop`：变量是资源的主人，主人一走，`Drop` 负责收拾。

```rust
// Rust —— 编译期的内存管理
pub struct Person {
    name: String,
    hobbies: Vec<String>,
}

impl Person {
    pub fn add_hobby(&mut self, hobby: String) {
        self.hobbies.push(hobby);  // 内存管理在编译期就被跟踪好了
    }
    
        // Drop trait 是自动实现的 —— 清理有保证
    // 和 C# 的 IDisposable 对比：
    //   C#:   using var file = new FileStream(...)    // using 块结束时调用 Dispose()
    //   Rust: let file = File::open(...)?             // 作用域结束时调用 drop() —— 用不着 'using'
}

// RAII —— 资源获取即初始化（Resource Acquisition Is Initialization）
{
    let file = std::fs::File::open("data.txt")?;
    // 'file' 离开作用域时，文件自动关闭
    // 不需要 'using' 语句 —— 类型系统会处理
}
```

这个 Rust 版的 `Person` 和 C# 那个做的事一样：`add_hobby` 往 `hobbies` 里加一项。不同的是，内存什么时候清理，不用 GC 事后去打扫，编译器在编译期就跟踪好了：`name` 和 `hobbies` 都归这个 `Person` 所有，`Person` 一离开作用域，它们跟着被丢弃。

注释里把两边的写法并排放在一起：

- C#：`using var file = new FileStream(...)`。要自己记得写 `using`，到 `using` 块结束时才调用 `Dispose()`。
- Rust：`let file = File::open(...)?`。用不着 `using`，变量离开作用域时自动调用 `drop()`。

最后那个单独的大括号 `{ ... }` 是一次演示：在里面打开 `data.txt`，变量 `file` 只在这对大括号里活着。走到右大括号，`file` 离开作用域，文件自动关闭。注释说了，这不需要 `using` 语句，是由类型系统处理的。

> **📖 名词解释**
> - **RAII（Resource Acquisition Is Initialization，资源获取即初始化）**：一种管理资源的做法：一拿到资源，就把它交给一个变量看管；变量离开作用域时，自动把资源还回去。
> - **`drop()`**：`Drop` trait 规定的那个方法，内容是“这个值被扔掉之前要做的事”。主人离开作用域时，Rust 自动调用它。
> - **类型系统（type system）**：一门语言里关于“有哪些类型、它们怎样相处”的全部规矩，由编译器来执行。Rust 的所有权规则就写在类型系统里。
> - **`std::fs::File::open(...)`**：打开一个文件的函数。`std` 是标准库，`fs` 是里面管文件的那一部分。
> - **`?`（写在表达式末尾）**：问一句“这一步出错了吗？”出错了，就把错误交给外层去处理；没出错，就接着往下走。
> - **`Vec<String>`**：装 `String` 的向量，也就是一个字符串列表。

下面这张图把两边放在一起对比：上面一块是 C# 的内存管理，下面一块是 Rust 的所有权系统。看图的方法：每个方框是一样东西；箭头读作“先有这个，再有那个”；方框开头的 `[ERROR]` 表示这一条是坏处，`[OK]` 表示是好处。

```mermaid
graph TD
    subgraph "C# 的内存管理"
        CS_ALLOC["创建对象<br/>new Person()"]
        CS_HEAP["托管堆"]
        CS_REF["引用指向堆"]
        CS_GC_CHECK["GC 定期检查<br/>有没有再也访问不到的对象"]
        CS_SWEEP["标记-清除<br/>式回收"]
        CS_PAUSE["[ERROR] GC 暂停时间"]
        
        CS_ALLOC --> CS_HEAP
        CS_HEAP --> CS_REF
        CS_REF --> CS_GC_CHECK
        CS_GC_CHECK --> CS_SWEEP
        CS_SWEEP --> CS_PAUSE
        
        CS_ISSUES["[ERROR] 清理时机不确定<br/>[ERROR] 内存压力<br/>[ERROR] 终结很复杂<br/>[OK] 容易使用"]
    end
    
    subgraph "Rust 的所有权系统"
        RUST_ALLOC["创建值<br/>Person { ... }"]
        RUST_OWNER["唯一的主人<br/>在栈上或堆上"]
        RUST_BORROW["借用系统<br/>&T, &mut T"]
        RUST_SCOPE["按作用域清理<br/>Drop trait"]
        RUST_COMPILE["编译期验证"]
        
        RUST_ALLOC --> RUST_OWNER
        RUST_OWNER --> RUST_BORROW
        RUST_BORROW --> RUST_SCOPE
        RUST_SCOPE --> RUST_COMPILE
        
        RUST_BENEFITS["[OK] 清理时机确定<br/>[OK] 零运行时开销<br/>[OK] 没有内存泄漏<br/>[ERROR] 学习曲线"]
    end
    
    style CS_ISSUES fill:#ffebee,color:#000
    style RUST_BENEFITS fill:#e8f5e8,color:#000
    style CS_PAUSE fill:#ffcdd2,color:#000
    style RUST_COMPILE fill:#c8e6c9,color:#000
```

把图翻译成大白话。

上面一块是 C# 的内存管理：

1. 创建对象（`new Person()`），对象放在**托管堆**上，也就是由 .NET 运行时统一管理的堆。
2. 变量里的引用指向堆上的对象。
3. GC 定期检查：有没有再也访问不到的对象。
4. 查到以后，用“标记-清除”的办法回收。
5. 这一趟下来，带来 GC 暂停时间的问题。

颜色偏红的两个方框，一个是“GC 暂停时间”，另一个列着 C# 这边的三条坏处和一条好处：清理时机不确定、内存压力、终结很复杂，以及容易使用。

下面一块是 Rust 的所有权系统：

1. 创建值（`Person { ... }`）。
2. 每个值只有一个主人，在栈上或堆上。
3. 要用别人的值，走借用系统（`&T`、`&mut T`）。
4. 主人离开作用域就清理，靠的是 `Drop` trait。
5. 这一切都在编译期验证过。

颜色偏绿的两个方框，一个是“编译期验证”，另一个列着 Rust 这边的三条好处和一条坏处：清理时机确定、零运行时开销、没有内存泄漏，以及学习曲线。

> **📖 名词解释**
> - **托管堆（managed heap）**：由 .NET 运行时统一管理的堆（仓库）。`new` 出来的对象放在这里。
> - **再也访问不到的对象（unreachable objects）**：程序手里已经没有任何引用（地址条）能找到它的对象，也就是没人再用的对象。
> - **标记-清除（mark and sweep）**：GC 的一种回收办法。先从程序还握着的引用出发，一路做记号，标出所有还能找到的对象（标记）；没有记号的，就是没人用的，统一收走（清除）。
> - **GC 暂停（GC pause）**：GC 干活的时候，程序里别的活大多要先停下，这段时间叫 GC 暂停。
> - **内存压力（memory pressure）**：内存快不够用的紧张状态。堆上的东西越积越多，GC 就得更勤快地干活。
> - **终结（finalization）**：.NET 在回收一个对象之前，先给它一次收尾的机会（调用它的析构函数）。有了这一步，回收的工作就变复杂了。
> - **内存泄漏（memory leak）**：一块内存已经没人用了，却一直没被收回去。漏得多了，程序占的内存越来越多。
> - **零运行时开销（zero runtime cost）**：管理内存这件事不花运行的时间：Rust 不用带着 GC 这样一套额外的程序一起跑，谁在什么时候清理，是编译器定好的。
> - **学习曲线（learning curve）**：学会一样东西要花的功夫。图里把它列在 Rust 这边的坏处里，意思是所有权这套规矩得花时间去学。
> - **栈 / 堆（stack / heap）**：栈是手边的文具盒，拿取快、空间小、用完即收；堆是仓库，空间大，但要登记、找起来慢一点。
> - **`&T`、`&mut T`**：`T` 代表任意一种类型。`&T` 是对这种类型的值的不可变借用，`&mut T` 是可变借用。

***

<details>
<summary><strong>🏋️ 练习：修好借用检查器报的错</strong>（点击展开）</summary>

**挑战**：下面每一段代码都有一个借用检查器会报的错误。把它们修好，并且不改变输出。

三段代码的题目写在注释里，每段还带着一句提示。先自己动手改一改，再展开看答案。

> **📖 名词解释**
> - **`format!`**：一个宏（macro），按你给的样式拼出一个新字符串，结果是 `String`。名字后面的 `!` 就是宏的记号。
> - **`.to_uppercase()`**：`String` 的一个方法，把字母全部变成大写，得到一个新的 `String`。
> - **`&numbers[0]` 和 `numbers[0]`**：`numbers[0]` 是向量里的第一个元素。前面加 `&`，是只读地借它；不加 `&`，对于 `i32` 这种 `Copy` 类型，就是把它复制一份出来。
> - **`&str`**：借来的一段文字。
> - **生命周期（lifetime）**：给“借用关系能维持多久”做的标记，保证借来的东西还在用时不会被主人扔掉。

```rust
// 1. 用过之后再移动
fn problem_1() {
    let name = String::from("Alice");
    let greeting = format!("Hello, {name}!");
    let upper = name.to_uppercase();  // 提示：用借用，不要移动
    println!("{greeting} — {upper}");
}

// 2. 可变借用和不可变借用重叠
fn problem_2() {
    let mut numbers = vec![1, 2, 3];
    let first = &numbers[0];
    numbers.push(4);            // 提示：调整操作的先后顺序
    println!("first = {first}");
}

// 3. 返回指向局部变量的引用
fn problem_3() -> String {
    let s = String::from("hello");
    s   // 提示：返回归你所有的值，而不是 &str
}
```

<details>
<summary>🔑 参考答案</summary>

```rust
// 1. format! 本来就是借用的 —— 修法的关键就是让 format! 接收一个引用。
//    原来那段代码其实能编译通过！不过，要是当初写的是 `let greeting = name;`，
//    那就改用 &name 来修：
fn solution_1() {
    let name = String::from("Alice");
    let greeting = format!("Hello, {}!", &name); // 借用
    let upper = name.to_uppercase();             // name 仍然有效
    println!("{greeting} — {upper}");
}

// 2. 先用掉不可变借用，再做会改动数据的操作：
fn solution_2() {
    let mut numbers = vec![1, 2, 3];
    let first = numbers[0]; // 把这个 i32 值复制一份（i32 是 Copy 类型）
    numbers.push(4);
    println!("first = {first}");
}

// 3. 返回归你所有的 String（原来就是对的 —— 初学者常常在这里犯迷糊）：
fn solution_3() -> String {
    let s = String::from("hello");
    s // 所有权转给调用者 —— 这才是正确的写法
}
```

三段答案的思路：

1. `solution_1`：注释先说了一句实话：原来那段代码其实能编译通过，因为 `format!` 本来就是借用的，它拿到的是一个引用。答案把“借用”明明白白写了出来：`format!("Hello, {}!", &name)`。注释还补了一句：要是当初写的是 `let greeting = name;`，那才是移动，修法就是改用 `&name`。
2. `solution_2`：`let first = &numbers[0];` 借了第一个元素，而 `numbers.push(4);` 要改动 `numbers`。不可变借用还在的时候去改动，借用检查器不答应。注释给的思路是“先用掉不可变借用，再做改动”。答案的代码更直接：干脆不借，写成 `let first = numbers[0];`，把第一个数复制一份。手里拿的是自己的复制品，之后 `numbers` 怎么改都跟它无关，所以输出不变，还是 `first = 1`。
3. `solution_3`：注释说了，原来就是对的：把本地的 `String` 直接返回，所有权转给调用者。注释还提醒，初学者常常在这里犯迷糊。

所以读答案时要留意：第 1 段和第 3 段原样就能编译通过，真正会让借用检查器报错的只有第 2 段。

**关键要点**：
- `format!()` 借用它的参数——不会把它们移走
- 像 `i32` 这样的基本类型实现了 `Copy`，所以用下标取值时，得到的是一份复制品
- 返回一个归你所有的值，就是把所有权转给调用者——不会有生命周期的问题

</details>
</details>
