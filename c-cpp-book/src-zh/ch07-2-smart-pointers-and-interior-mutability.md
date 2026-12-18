# Rust 的 `Box<T>` {#rust-boxt}

> **你将学到什么：** Rust 的几种智能指针（smart pointer）：`Box<T>` 负责堆分配，`Rc<T>` 负责共享所有权，`Cell<T>` 和 `RefCell<T>` 负责内部可变性。它们都建立在前几节讲过的所有权和生命周期这些概念之上。你还会初步认识 `Weak<T>`，用它来打破引用循环。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **指针（pointer）**：一个内存地址，像储物柜的编号。编号本身不是东西，但顺着它能找到柜子里的东西。
> - **智能指针（smart pointer）**：带额外管理功能的收纳盒（比如自动清理、数有几人在用）。它也是一个指针，只不过在“指着东西”之外，还替你多管着一件事。
> - **堆分配（heap allocation）**：在堆上给数据找一块地方。栈是手边的文具盒，拿取快、空间小、用完即收；堆是仓库，空间大，但要登记、找起来慢一点。
> - **共享所有权（shared ownership）**：一样东西同时归好几个人所有，而不是只有一个主人。
> - **内部可变性（interior mutability）**：外面的人只是“借来看看”，你却能改它里面的某一部分。
> - **引用循环（reference cycle）**：两样东西互相记着“对方在用我”，谁的数量都减不到 0，结果谁也不肯释放。
> - **作用域（scope）**：一个变量还“活着”的那段代码范围。在这本书的例子里，通常就是它所在的那对大括号 `{ }` 里面。“离开作用域”就是走到了这个范围的尽头。

先打个比方。

> **💡 生活比喻**
> 把 `Box<T>` 想成一张登记卡：卡放在栈（手边的文具盒）上，上面写着“东西放在仓库（堆）的哪个位置”。不管仓库里放的是一枚硬币还是一架钢琴，卡都是一样大的。
>
> 这张卡只有一张。把卡送给别人，仓库里的东西就归他了，你手里这张就算作废，不能再拿它去仓库取东西。最后，拿着卡的人走出大门时（离开作用域），仓库会自动把卡上登记的东西收走，不用你自己跑去办手续。
>
> 对应到程序里：登记卡是 `Box<T>`；仓库里的东西是堆上的值；送卡是移动，送出去以后原来的变量就不能再用；走出大门是离开作用域，这时东西自动被释放，不用像在 C 语言里那样记着去 `free`。

**为什么需要 `Box<T>`？** 在 C 语言里，堆分配用的是 `malloc`/`free`。在 C++ 里，`std::unique_ptr<T>` 把 `new`/`delete` 包了起来。Rust 里和它们对应的就是 `Box<T>`：一个在堆上分配、只有一个主人的指针，离开作用域时会自动释放。和 `malloc` 不同，这里没有一个配套的 `free` 要你记着写，所以也就忘不了。和 `unique_ptr` 不同，这里不存在移动后使用（use-after-move）——编译器把它彻底防住了。

**什么时候用 `Box`，什么时候直接在栈上分配：**
- 里面装的类型很大，你不想在栈上复制它
- 你需要递归类型（recursive type），比如链表的节点，节点里面又装着它自己这种类型
- 你需要 trait 对象（trait object），也就是 `Box<dyn Trait>` 这样的写法

- ```Box<T>``` 可以用来创建一个指针，指向放在堆上的某种类型。不管 ```<T>``` 是什么类型，这个指针的大小总是固定的

> **📖 名词解释**
> - **递归类型（recursive type）**：类型里面又装着同一种类型的东西，比如链表的一个节点，里面又放着下一个节点。这种类型的大小没法直接算出来，要靠 `Box` 这样的指针来帮忙。
> - **trait 对象（trait object）**：一个只说明“它会做这张清单上的事”、不写明具体类型的值，运行时才知道它到底是什么类型。

指针大小固定，就像上面说的登记卡：仓库里的东西再大，卡也只有一张、一样大。

```rust
fn main() {
    // 创建一个指针，指向在堆上新建的整数（值是 42）
    let f = Box::new(42);
    println!("{} {}", *f, f);
    // 克隆一个 Box，会在堆上新建一块内存
    let mut g = f.clone();
    *g = 43;
    println!("{f} {g}");
    // g 和 f 在这里离开作用域，占的内存自动被释放
}
```

这段程序打印两行：先是 `42 42`，后是 `42 43`。`f.clone()` 复制出来的是一个新的 `Box`，它在堆上有自己单独的一块内存。所以把 `g` 里的值改成 `43` 之后，`f` 那边还是 `42`。

```mermaid
graph LR
    subgraph "栈"
        F["f: Box&lt;i32&gt;"]
        G["g: Box&lt;i32&gt;"]
    end

    subgraph "堆"
        HF["42"]
        HG["43"]
    end

    F -->|"拥有"| HF
    G -->|"拥有（克隆出来的）"| HG

    style F fill:#51cf66,color:#000,stroke:#333
    style G fill:#51cf66,color:#000,stroke:#333
    style HF fill:#91e5a3,color:#000,stroke:#333
    style HG fill:#91e5a3,color:#000,stroke:#333
```

把图翻译成大白话：栈上有 `f` 和 `g` 两个变量，都是 `Box<i32>`；堆上有两样东西，`42` 和 `43`。实线箭头上的“拥有”是说，`f` 拥有 `42`，`g` 拥有 `43`。`g` 拥有的那一件是克隆出来的，所以箭头上多写了“克隆出来的”。

## 所有权和借用的图解

### C/C++ 对比 Rust：指针和所有权是怎么管理的

先看 C 语言里手动管理内存时会出的问题：

```c
// C —— 手动管理内存，容易出现问题
void c_pointer_problems() {
    int* ptr1 = malloc(sizeof(int));
    *ptr1 = 42;
    
    int* ptr2 = ptr1;  // 两个指针指向同一块内存
    int* ptr3 = ptr1;  // 三个指针指向同一块内存
    
    free(ptr1);        // 把这块内存释放掉
    
    *ptr2 = 43;        // 释放后使用 —— 未定义行为！
    *ptr3 = 44;        // 释放后使用 —— 未定义行为！
}
```

> **📖 名词解释**
> - **`malloc` 和 `free`**：C 语言里的一对函数。`malloc` 申请一块内存，`free` 把它还回去。
> - **悬垂指针（dangling pointer）**：写着旧地址的便签——东西已经搬走（内存已经释放），便签还留着。
> - **释放后使用（use-after-free）**：内存已经释放了，还拿着旧指针去用它。
> - **未定义行为（undefined behavior）**：语言的规矩没有说这时程序该怎么办。接下来会发生什么都没有保证：可能看着没事，可能出错，也可能更糟。

这段 C 代码里，`free(ptr1)` 把内存还了回去，可 `ptr2` 和 `ptr3` 还指着那块地方，成了悬垂指针。接着用它们写值，就是释放后使用。

> **写给 C++ 程序员：** 智能指针帮得上忙，但防不住所有问题：
>
> ```cpp
> // C++ —— 智能指针帮得上忙，但防不住所有问题
> void cpp_pointer_issues() {
>     auto ptr1 = std::make_unique<int>(42);
>     
>     // auto ptr2 = ptr1;  // 编译错误：unique_ptr 不能复制
>     auto ptr2 = std::move(ptr1);  // 没问题：所有权转走了
>     
>     // 但 C++ 仍然允许“移动后使用”：
>     // std::cout << *ptr1;  // 能编译通过！但这是未定义行为！
>     
>     // shared_ptr 的“别名”情况：
>     auto shared1 = std::make_shared<int>(42);
>     auto shared2 = shared1;  // 两个都“拥有”这份数据
>     // 谁才是“真正”的主人？都不是。走到哪儿都有引用计数的开销。
> }
> ```

> **📖 名词解释**
> - **`unique_ptr` 和 `shared_ptr`**：C++ 的两种智能指针。`unique_ptr` 是整件东西只归它一个管的收纳盒；`shared_ptr` 是几个人共用一件东西的收纳盒，上面记着“现在有几人在用”。
> - **`std::move`**：C++ 里表示“把东西交出去”的写法。
> - **引用计数（reference counting）**：给一份数据记一个数：“现在有几人在用”。数减到 0，数据就可以释放了。
> - **开销（overhead）**：为了多做一件管理上的事，额外花掉的时间和内存。

下面是 Rust 的写法：

```rust
// Rust —— 所有权系统防住了这些问题
fn rust_ownership_safety() {
    let data = Box::new(42);  // data 拥有堆上的这块内存
    
    let moved_data = data;    // 所有权转给了 moved_data
    // data 从此不能再访问 —— 再用它就会编译出错
    
    let borrowed = &moved_data;  // 只读借用（不可变借用）
    println!("{}", borrowed);    // 可以放心使用
    
    // moved_data 离开作用域时自动被释放
}
```

```mermaid
graph TD
    subgraph "C/C++ 的内存管理问题"
        CP1["int* ptr1"] --> CM["堆内存<br/>值：42"]
        CP2["int* ptr2"] --> CM
        CP3["int* ptr3"] --> CM
        CF["free(ptr1)"] --> CM_F["[错误] 已释放的内存"]
        CP2 -.->|"释放后使用<br/>未定义行为"| CM_F
        CP3 -.->|"释放后使用<br/>未定义行为"| CM_F
    end
    
    subgraph "Rust 的所有权系统"
        RO1["data: Box<i32>"] --> RM["堆内存<br/>值：42"]
        RO1 -.->|"转移所有权"| RO2["moved_data: Box<i32>"]
        RO2 --> RM
        RO1_X["data: [警告] 已移走<br/>不能再访问"]
        RB["&moved_data<br/>只读借用"] -.->|"安全的引用"| RM
        RD["离开作用域时<br/>自动丢弃"] --> RM
    end
    
    style CM_F fill:#ff6b6b,color:#000
    style CP2 fill:#ff6b6b,color:#000
    style CP3 fill:#ff6b6b,color:#000
    style RO1_X fill:#ffa07a,color:#000
    style RO2 fill:#51cf66,color:#000
    style RB fill:#91e5a3,color:#000
    style RD fill:#91e5a3,color:#000
```

把图翻译成大白话。

- 上面一格是 C/C++ 的内存管理问题。`int* ptr1`、`int* ptr2`、`int* ptr3` 三个指针都指向同一块堆内存，里面放着 42。`free(ptr1)` 之后，这块内存被标成“已释放”。可 `ptr2` 和 `ptr3` 还接着往里写，两条虚线箭头上写着“释放后使用，未定义行为”。
- 下面一格是 Rust 的所有权系统。`data` 原先拥有堆上的 42。虚线箭头“转移所有权”表示 `data` 把所有权转给了 `moved_data`；从此 `data` 被标成“警告：已移走，不能再访问”。`&moved_data` 是一个只读借用，它指向堆内存的虚线上写着“安全的引用”。最后一条写着“离开作用域时自动丢弃”，说的是 `moved_data` 走到作用域尽头时，堆上的 42 被释放。

### 借用规则的图解

```rust
fn borrowing_rules_example() {
    let mut data = vec![1, 2, 3, 4, 5];
    
    // 多个只读借用 —— 没问题
    let ref1 = &data;
    let ref2 = &data;
    println!("{:?} {:?}", ref1, ref2);  // 两个都能用
    
    // 可变借用 —— 独占访问
    let ref_mut = &mut data;
    ref_mut.push(6);
    // ref_mut 还在用的时候，ref1 和 ref2 不能再用
    
    // ref_mut 用完以后，又可以这样只读借用了
    let ref3 = &data;
    println!("{:?}", ref3);
}
```

```mermaid
graph TD
    subgraph "Rust 的借用规则"
        D["mut data: Vec<i32>"]
        
        subgraph "第 1 阶段：多个只读借用 [OK]"
            IR1["&data (ref1)"]
            IR2["&data (ref2)"]
            D --> IR1
            D --> IR2
            IR1 -.->|"只读访问"| MEM1["内存：[1,2,3,4,5]"]
            IR2 -.->|"只读访问"| MEM1
        end
        
        subgraph "第 2 阶段：独占的可变借用 [OK]"
            MR["&mut data (ref_mut)"]
            D --> MR
            MR -.->|"独占读写"| MEM2["内存：[1,2,3,4,5,6]"]
            BLOCK["[错误] 其他借用都被挡住"]
        end
        
        subgraph "第 3 阶段：再次只读借用 [OK]"
            IR3["&data (ref3)"]
            D --> IR3
            IR3 -.->|"只读访问"| MEM3["内存：[1,2,3,4,5,6]"]
        end
    end
    
    subgraph "C/C++ 允许的做法（危险）"
        CP["int* ptr"]
        CP2["int* ptr2"]
        CP3["int* ptr3"]
        CP --> CMEM["同一块内存"]
        CP2 --> CMEM
        CP3 --> CMEM
        RACE["[错误] 可能出现数据竞争<br/>[错误] 可能出现释放后使用"]
    end
    
    style MEM1 fill:#91e5a3,color:#000
    style MEM2 fill:#91e5a3,color:#000
    style MEM3 fill:#91e5a3,color:#000
    style BLOCK fill:#ffa07a,color:#000
    style RACE fill:#ff6b6b,color:#000
    style CMEM fill:#ff6b6b,color:#000
```

把图翻译成大白话。图分上下两块。

- 上面一块是 Rust 的借用规则，分三个阶段，每个阶段都标着 OK：
    1. 第 1 阶段：`ref1` 和 `ref2` 两个只读借用同时存在，都只读地访问内存里的 `[1,2,3,4,5]`。
    2. 第 2 阶段：`ref_mut` 是一个可变借用，它独占读写，往里加了 `6`，内存里变成 `[1,2,3,4,5,6]`。这时候别的借用都被挡住，图上标着“错误”。
    3. 第 3 阶段：`ref_mut` 用完了，`ref3` 又可以只读借用。
- 下面一块是 C/C++ 允许的做法，标着“危险”：三个指针指向同一块内存，没有任何限制，所以可能出现数据竞争，也可能出现释放后使用。

> **📖 名词解释**
> - **只读借用和可变借用**：只读借用（immutable borrow，也就是不可变借用，写法是 `&`）是借来看看，不能改；可变借用（mutable borrow，写法是 `&mut`）是借来还能改。
> - **数据竞争（data race）**：几个线程同时去碰同一块数据，至少有一个在改，又没有先后顺序的保证，结果可能出错。

---

## 内部可变性：`Cell<T>` 和 `RefCell<T>` {#interior-mutability-cellt-and-refcellt}

还记得吧，Rust 的变量默认是不可变的。有时候，我们希望一个类型的大部分内容都是只读的，只允许写其中某一个字段。

先打个比方。

> **💡 生活比喻**
> 教室门口贴着一张值日表，贴在公共走廊里，谁都只能看，不能揭下来重写。可是表上有一块能翻面的小牌子：一面写着“在岗”，一面写着“休假中”。谁路过都可以把小牌子翻一下，整张表不用揭下来，别的字一个也不会变。
>
> 对应到程序里：值日表是一个结构体（struct），大家手里拿着的只是“借来看看”的只读引用；能翻的小牌子，是 `Cell<bool>` 这样的字段；表上别的字，比如员工的工号，谁也改不了。

比如下面这个员工结构体：

```rust
struct Employee {
    employee_id : u64,   // 这一项必须是不可变的
    on_vacation: bool,   // 要是这个字段允许写，而 employee_id 保持不可变，该怎么办？
}
```

- 还记得吧，Rust 只允许对一个变量有 *一个可变* 引用，不可变引用则可以有任意多个 —— 这是在 *编译期* 强制执行的
- 要是我们想传一个 *不可变* 的员工列表（vector），*但是* 允许更新其中的 `on_vacation` 字段，同时保证 `employee_id` 不会被改动，该怎么办？

> **📖 名词解释**
> - **结构体（struct）和字段（field）**：结构体是把几样数据打包在一起的一种类型，比如这里的 `Employee`（员工）。里面的每一项叫一个字段，比如 `employee_id` 和 `on_vacation`。
> - **编译期和运行时（compile time / runtime）**：编译期是“做饭前看菜谱”，程序还没跑，编译器在检查代码；运行时是“真正开火炒菜”，程序正在跑。
> - **向量（vector）**：Rust 里的 `Vec`，一个可以变长的列表。

### `Cell<T>`：给 Copy 类型用的内部可变性

还是值日表上那块能翻的小牌子。想用它，只有两个动作：看一眼现在哪一面朝上（`.get()`，它把当前值复制一份交给你），或者把它翻一面（`.set()`，放进一个新值）。你不能把牌子拆下来拿在手里，也就是拿不到指向里面东西的引用。而且，要用“看一眼”这个办法，里面的值得是 `Copy` 类型，也就是复制起来不费事的简单类型。

- `Cell<T>` 提供 **内部可变性**（interior mutability）：也就是说，一个引用本来是只读的，却允许写它里面特定的某几项
- 它的做法是把值复制进去、复制出来（用 `.get()` 取值时，要求 `T: Copy`）

> **📖 名词解释**
> - **`Copy` 类型**：整数、布尔值、小数（浮点数）这样的简单类型。赋值的时候直接复制一份，原来的变量照样能用。
> - **`T: Copy`**：一种约束的写法，读作“`T` 必须是 `Copy` 类型”。
> - **`.get()` 和 `.set()`**：`Cell` 的两个方法。`.get()` 把里面的值复制一份交给你；`.set(新值)` 把里面的值换成你给的新值。

### `RefCell<T>`：带运行时借用检查的内部可变性

先打个比方。

> **💡 生活比喻**
> 平时的借用检查是“做饭前看菜谱”：程序还没跑，编译器对着代码把规则查好，不合格就不让开火。用了 `RefCell`，检查挪到了“真正开火炒菜”的时候：程序跑到那一步，才当场核对规则。要是你想借来改（`.borrow_mut()`），却还有别的引用没还，程序当场停下并报错，这就是 panic。
>
> 对应到程序里：看菜谱是编译期检查；开火炒菜是运行时检查；当场停下报错是 panic。

- `RefCell<T>` 提供的是另一种做法，它能和引用配合使用
    - 它在 **运行时** 执行 Rust 的借用检查，而不是在编译期
    - 它允许一个 *可变* 借用；但只要还有任何别的引用没还，程序就会 **panic**
    - 用 `.borrow()` 做不可变访问，用 `.borrow_mut()` 做可变访问

> **📖 名词解释**
> - **借用检查（borrow check）**：核对借用规则的检查：同一时刻，要么大家都只是读，要么只有一个人在写。
> - **panic**：程序出错后直接停下来，并打印一条错误信息（Rust 里叫运行时崩溃）。
> - **`.borrow()` 和 `.borrow_mut()`**：`RefCell` 的两个方法。`.borrow()` 是借来看看，`.borrow_mut()` 是借来改。

### 什么时候选 `Cell`，什么时候选 `RefCell`

下面这张表把两者的差别放在一起。表里的“开销”指为了多做管理上的事，额外花掉的时间和内存。

| 比较项 | `Cell<T>` | `RefCell<T>` |
|-----------|-----------|-------------|
| 适用的类型 | `Copy` 类型（整数、布尔值、浮点数） | 任何类型（`String`、`Vec`、结构体） |
| 访问方式 | 把值复制进出（`.get()`、`.set()`） | 就地借用（`.borrow()`、`.borrow_mut()`） |
| 出错方式 | 不会出错 —— 没有运行时检查 | 如果在另一个借用还没结束时申请可变借用，就会 **panic** |
| 额外开销 | 零 —— 只是复制字节 | 很小 —— 在运行时记录借用状态 |
| 什么时候用 | 你需要在一个不可变的结构体里放一个可以改的标记、计数器或小值 | 你需要在一个不可变的结构体里修改 `String`、`Vec` 或复杂类型 |

---

## 共享所有权：`Rc<T>` {#shared-ownership-rct}

先打个比方。

> **💡 生活比喻**
> 几个室友共用客厅的一台电视机。电视机上挂着一块牌子，写着“现在有 3 个人在用”。每多一个人用，数就加 1；每走一个人，数就减 1。最后一个走的人负责关灯——数减到 0 的那一刻，电视机才会被搬走（数据被释放）。这台电视机是“只看不拆”的：谁都可以看，谁都不能把它搬回自己房间改造。
>
> 对应到程序里：电视机是那份数据；牌子上的数是引用计数（reference counting）；室友是一个个 `Rc`；最后一个人关灯，就是引用计数降到 0 时数据被丢弃；“只看不拆”，是说大家共享的数据是不可变的。

`Rc<T>` 用引用计数实现共享所有权，共享的数据是 *不可变* 的。要是我们想把同一个 `Employee` 存进多个地方，又不想复制它，该怎么办？

```rust
#[derive(Debug)]
struct Employee {
    employee_id: u64,
}
fn main() {
    let mut us_employees = vec![];
    let mut all_global_employees = Vec::<Employee>::new();
    let employee = Employee { employee_id: 42 };
    us_employees.push(employee);
    // 编译不过 —— employee 已经被移走了
    //all_global_employees.push(employee);
}
```

`us_employees.push(employee);` 把 `employee` 移进了第一个 `Vec`。从这一行起，`employee` 已经不归这里管了，所以再把它放进第二个 `Vec`，编译不过。

`Rc<T>` 允许大家共享 *不可变* 访问，问题就解决了：
- 它里面装的类型会被自动解引用（dereference）
- 引用计数降到 0 时，里面的值就被丢弃（释放）

```rust
use std::rc::Rc;
#[derive(Debug)]
struct Employee {employee_id: u64}
fn main() {
    let mut us_employees = vec![];
    let mut all_global_employees = vec![];
    let employee = Employee { employee_id: 42 };
    let employee_rc = Rc::new(employee);
    us_employees.push(employee_rc.clone());
    all_global_employees.push(employee_rc.clone());
    let employee_one = all_global_employees.get(0); // 共享的不可变引用
    for e in us_employees {
        println!("{}", e.employee_id);  // 共享的不可变引用
    }
    println!("{employee_one:?}");
}
```

这里的 `clone` 要看清楚。开头那段代码里，克隆一个 `Box` 会在堆上新建一块内存；这里克隆一个 `Rc`，却没有复制 `Employee`。`employee_rc.clone()` 只是又造了一个 `Rc`，指着同一份数据，牌子上的数加 1。所以两个 `Vec` 里放的是同一份 `Employee`。程序打印的是 `42` 和 `Some(Employee { employee_id: 42 })`。

> **📖 名词解释**
> - **`Rc<T>`**：几个人共用一件东西，上面记着“现在有几人在用”，最后一个走的人负责关灯。`Rc` 这个名字来自“引用计数”（reference counting）。
> - **解引用（dereference）**：顺着指针找到它指着的东西。比如 `e` 是一个 `Rc<Employee>`，写 `e.employee_id` 就能直接拿到里面的字段，不用你亲手一层一层拆开。

> **写给 C++ 程序员：智能指针对照表**
>
> | C++ 智能指针 | Rust 里对应的东西 | 关键区别 |
> |---|---|---|
> | `std::unique_ptr<T>` | `Box<T>` | 在 Rust 里这种写法是默认的 —— 移动是语言自带的规则，不是要你自己选用的功能 |
> | `std::shared_ptr<T>` | `Rc<T>`（单线程）/ `Arc<T>`（多线程） | `Rc` 没有原子操作的开销；只有在多个线程之间共享数据时才用 `Arc` |
> | `std::weak_ptr<T>` | `Weak<T>`（由 `Rc::downgrade()` 或 `Arc::downgrade()` 得到） | 用途一样：打破引用循环 |
>
> **关键区别**：在 C++ 里，用智能指针是你自己 *选择* 的。在 Rust 里，拥有值（`T`）和借用（`&T`）就覆盖了绝大多数用法 —— 只有需要堆分配或共享所有权时，才去用 `Box`/`Rc`/`Arc`。

> **📖 名词解释**
> - **原子操作的开销**：几个线程同时改同一个数，得保证不数乱，这要多花一点功夫，这就是开销。`Rc` 只在单个线程里用，用不着这样做；`Arc` 要让多个线程一起用，才需要它。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。单线程是只有一个工人在干活；多线程是几个工人一起干。

### 用 `Weak<T>` 打破引用循环

先打个比方。

> **💡 生活比喻**
> 合租房的规矩是“最后一个走的人关灯”。可要是两个室友被一根绳子拴在一起：只要对方还在屋里，自己就得算“还在用这间房”。结果谁都不是最后一个，谁也不走，灯就一直亮着，电白白浪费——这就是引用循环造成的内存泄漏。
>
> `Weak<T>` 像一张便签，上面只写着“他住在那间房”。拿着便签的人只是知道对方在哪儿，不算“在用这间房的人”，关灯的责任也不落在他头上。这样，屋里的人数就能减到 0，灯就能关了。
>
> 对应到程序里：房间是共享的数据；“拴在一起的绳子”是两个 `Rc` 互相指向；便签是 `Weak<T>`；灯一直亮着，是内存一直没被释放，也就是内存泄漏（memory leak）。

`Rc<T>` 靠引用计数工作——要是两个 `Rc` 值互相指向对方，它们就永远不会被丢弃（这叫作引用循环，cycle）。`Weak<T>` 就是为了解决这个问题：

```rust
use std::rc::{Rc, Weak};

struct Node {
    value: i32,
    parent: Option<Weak<Node>>,  // 弱引用 —— 不会拦着数据被丢弃
}

fn main() {
    let parent = Rc::new(Node { value: 1, parent: None });
    let child = Rc::new(Node {
        value: 2,
        parent: Some(Rc::downgrade(&parent)),  // 指向 parent 的弱引用
    });

    // 要用 Weak，先试着把它升级 —— 返回 Option<Rc<T>>
    if let Some(parent_rc) = child.parent.as_ref().unwrap().upgrade() {
        println!("Parent value: {}", parent_rc.value);
    }
    println!("Parent strong count: {}", Rc::strong_count(&parent)); // 1，不是 2
}
```

`Rc::downgrade(&parent)` 造出一个指向 `parent` 的 `Weak`，把它放进 `child` 的 `parent` 字段。`Weak` 不计入“现在有几人在用”的数，所以最后打印出来的强引用计数是 1，不是 2。想真的用这个 `Weak`，要先把它升级（upgrade）回 `Rc`。升级可能失败，所以返回的是 `Option<Rc<T>>`。

> `Weak<T>` 在[避免过多的 clone()](ch17-1-avoiding-excessive-clone.md) 一节里讲得更深入。现在只要记住一点：**在树或图这样的结构里，“往回指”的引用要用 `Weak`，这样才能避免内存泄漏。**

> **📖 名词解释**
> - **`Weak<T>`**：也指着大家共用的那件东西，但不算“在用的人”。所以每次用之前，都要先试着升级成 `Rc`，看一眼东西还在不在。
> - **强引用计数（strong count）**：“现在有几人在用”的那个数。`Rc::strong_count` 读出它。
> - **树 / 图结构（tree / graph structure）**：像家谱或人脉网那样的数据，每个结点连着别的结点。“往回指”的引用（back-reference），是从孩子指回父母、从下级指回上级的那一种。

---

## 把 `Rc` 和内部可变性组合起来

把 `Rc<T>`（共享所有权）和 `Cell<T>` 或 `RefCell<T>`（内部可变性）组合起来，真正的威力才显现出来。这样一来，多个主人就能 **读取和修改** 共享的数据：

| 写法 | 适用场景 |
|---------|----------|
| `Rc<RefCell<T>>` | 共享、可修改的数据（单线程） |
| `Arc<Mutex<T>>` | 共享、可修改的数据（多线程 —— 见[第 13 章](ch13-concurrency.md)） |
| `Rc<Cell<T>>` | 共享、可修改的 `Copy` 类型（简单的标记、计数器） |

> **📖 名词解释**
> - **`Arc<T>`**：能跨线程使用的 `Rc`，同样是“几个人共用一件东西，上面记着‘现在有几人在用’，最后一个走的人负责关灯”。
> - **`Mutex<T>`**：一间一次只能进一个人的房间：进去拿钥匙（加锁），出来把钥匙还回去（解锁）。几个线程想改同一份数据，就得排队，一个一个进去改。

---

# 练习：共享所有权和内部可变性 {#exercise-shared-ownership-and-interior-mutability}

🟡 **中等难度**

这道练习分三部分。先自己动手做一做，再展开看答案。

- **第 1 部分（Rc）**：建一个 `Employee` 结构体，带 `employee_id: u64` 和 `name: String` 两个字段。把它放进一个 `Rc<Employee>`，再克隆到两个不同的 `Vec` 里（`us_employees` 和 `global_employees`）。分别从两个 `Vec` 里打印出来，证明它们共享的是同一份数据。
- **第 2 部分（Cell）**：给 `Employee` 加一个 `on_vacation: Cell<bool>` 字段。把一个不可变的 `&Employee` 引用传给一个函数，在这个函数里面切换 `on_vacation` 的值 —— 不要把这个引用改成可变的。
- **第 3 部分（RefCell）**：把 `name: String` 换成 `name: RefCell<String>`，再写一个函数，它通过 `&Employee`（不可变引用）给员工的名字追加一个后缀。

**起步代码：**
```rust
use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[derive(Debug)]
struct Employee {
    employee_id: u64,
    name: RefCell<String>,
    on_vacation: Cell<bool>,
}

fn toggle_vacation(emp: &Employee) {
    // TODO：用 Cell::set() 把 on_vacation 翻转过来
}

fn append_title(emp: &Employee, title: &str) {
    // TODO：通过 RefCell 可变地借用 name，再用 push_str 把 title 接到后面
}

fn main() {
    // TODO：建一个员工，用 Rc 包起来，克隆进两个 Vec，
    // 调用 toggle_vacation 和 append_title，打印结果
}
```

<details><summary>参考答案（点击展开）</summary>

```rust
use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[derive(Debug)]
struct Employee {
    employee_id: u64,
    name: RefCell<String>,
    on_vacation: Cell<bool>,
}

fn toggle_vacation(emp: &Employee) {
    emp.on_vacation.set(!emp.on_vacation.get());
}

fn append_title(emp: &Employee, title: &str) {
    emp.name.borrow_mut().push_str(title);
}

fn main() {
    let emp = Rc::new(Employee {
        employee_id: 42,
        name: RefCell::new("Alice".to_string()),
        on_vacation: Cell::new(false),
    });

    let mut us_employees = vec![];
    let mut global_employees = vec![];
    us_employees.push(Rc::clone(&emp));
    global_employees.push(Rc::clone(&emp));

    // 通过一个不可变引用来切换休假状态
    toggle_vacation(&emp);
    println!("On vacation: {}", emp.on_vacation.get()); // true

    // 通过一个不可变引用来追加头衔
    append_title(&emp, ", Sr. Engineer");
    println!("Name: {}", emp.name.borrow()); // "Alice, Sr. Engineer"

    // 两个 Vec 看到的是同一份数据（Rc 共享所有权）
    println!("US: {:?}", us_employees[0].name.borrow());
    println!("Global: {:?}", global_employees[0].name.borrow());
    println!("Rc strong count: {}", Rc::strong_count(&emp));
}
// 输出：
// On vacation: true
// Name: Alice, Sr. Engineer
// US: "Alice, Sr. Engineer"
// Global: "Alice, Sr. Engineer"
// Rc strong count: 3
```

代码最后用注释列出了程序的输出，照原样留着英文。翻成中文，五行依次是：

1. `On vacation: true`：在休假，是。通过一个不可变引用，`on_vacation` 从 `false` 被翻转成了 `true`。
2. `Name: Alice, Sr. Engineer`：名字变成了 Alice 加上头衔 Sr. Engineer（高级工程师）。这也是通过一个不可变引用做到的。
3. `US: "Alice, Sr. Engineer"`：美国名单里看到的名字。
4. `Global: "Alice, Sr. Engineer"`：全球名单里看到的名字。两行一模一样，因为两个 `Vec` 里的 `Rc` 指向同一个 `Employee`。
5. `Rc strong count: 3`：`Rc` 的强引用计数是 3。`emp` 自己拿着 1 个，`us_employees` 和 `global_employees` 里各存了 1 个克隆。

</details>
