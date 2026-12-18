# 9. 智能指针与内部可变性 🟡

> **你将学到：**
> - `Box`、`Rc`、`Arc`：怎样把东西放进“仓库”（堆分配），怎样让几个变量共用一份数据（共享所有权）
> - `Weak` 引用：用它解开 `Rc`/`Arc` 互相“拉着手不放”造成的死结（引用循环）
> - `Cell`、`RefCell` 和 `Cow`：三种“外面只读借，也能改里面”的写法（内部可变性模式）
> - `Pin`：对付“自己指向自己”的类型；`ManuallyDrop`：手动控制一个值什么时候被清理（生命周期控制）

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **内存**：程序存放数据的地方，可以想成一大排带编号的储物柜。
> - **指针（pointer）**：一张记着“东西放在哪里”的字条。它自己不装东西，只告诉你去哪儿找。
> - **智能指针（smart pointer）**：带额外管理功能的收纳盒。它除了装东西，还多做一件事，比如东西不用了自动清理，或者数着“现在有几人在用”。
> - **栈 / 堆（stack / heap）**：栈是手边的文具盒，拿取快、空间小、用完即收；堆是仓库，空间大，但要登记、找起来慢一点。把东西放进仓库，叫**堆分配**。
> - **所有权**：每个值都有唯一的主人。**共享所有权**是本章讲的一种特殊情况：一件东西由几个人共同拥有，要等最后一个人也不要它了，它才被清理。
> - **内部可变性（interior mutability）**：外面只是“只读借”这个盒子，却能改盒子里面装的东西。
> - **自引用类型（self-referential type）**：里面有一个指针，指着它自己内部的数据。它一搬家，这个指针就指错了。

## Box、Rc、Arc — 堆分配与共享

先打个比方，记住这三种智能指针各管什么事：

> **💡 生活比喻**
> - **`Box`**：一个带“自动清理”功能的收纳盒。东西太大，手边的文具盒（栈）放不下，就装进盒子、送进仓库（堆）。盒子只属于你一个人。
> - **`Rc`** 和 **`Arc`**：几个人共用一件东西，比如教室里的一台投影仪。它上面挂着一块牌子，写着“现在有几人在用”。多一个人来用，数字加一；有人不用了，数字减一。**最后一个走的人负责关灯**，把东西收掉。
>
> 两个“共用型”盒子长得几乎一样，区别只在牌子怎么记：`Rc` 只准在一条线程（一个工人）里用；`Arc` 加减数字的每一步都是**原子操作**（一步做完，中间不会被别人插手），几个工人一起用也不会记乱。
>
> 对应到程序里：投影仪是仓库里的那份数据；牌子上的数字叫**引用计数**；“关灯收东西”就是释放内存。

下面这段代码把三个盒子挨个演示了一遍：

```rust
// ============================================================
// Box / Rc / Arc —— 三种智能指针对比：放进仓库，或者几个人共用
// ============================================================
// 核心概念：
// - Box<T>：只有一个主人；东西放进仓库（堆分配）；指向它的指针只有一个，编译期就能确定
// - Rc<T>：靠“数有几人在用”（引用计数）让多个变量当主人；只能在一条线程里用（不是线程安全的）
// - Arc<T>：也是“数有几人在用”，但加减的每一步都是原子操作（原子引用计数），
//           所以多个线程一起用也安全（线程安全的多所有权）

// --- Box<T>：只有一个主人，东西放进仓库 ---
// 什么时候用：递归类型（自己里面又装着自己的类型）、特别大的值、trait 对象
let boxed: Box<i32> = Box::new(42);  // → Box::new(value) -> Box<T>：在堆上分配一块地方放进 value，value 的所有权也转给了这个盒子
println!("{}", *boxed); // 解引用：顺着指针取出里面的 i32   // → * 就是“解引用”。Box 实现了 Deref trait（能力清单），所以能这样取

// 递归类型必须用 Box，否则它的大小会无限大：
// ↓ List 里装着一个 List，里层又装着一个 List……没有尽头，编译器算它的大小时就会一直算下去。
//   Box 只是一个指针，大小固定，到它这儿就停了。
enum List<T> {
    Cons(T, Box<List<T>>),  // → Box 在这里挡住了无限递归：指针的大小是固定的（8 字节）
    Nil,
}

// trait 对象（要用到“动态派发”：程序跑起来才决定调用哪段代码）：
let writer: Box<dyn std::io::Write> = Box::new(std::io::stdout());
// → Box<dyn Trait>：放在堆上的 trait 对象。调用它的方法时，要到运行时（程序正在跑的时候）
//   查虚表（vtable，一张“该调哪段代码”的查找表），再跳过去执行

// --- Rc<T>：多个主人，只能在一条线程里用 ---
// 什么时候用：在一条线程里让几个变量共用同一份数据（共享所有权）；它不是 Send / Sync，不能跨线程
use std::rc::Rc;

let a = Rc::new(vec![1, 2, 3]);        // → Rc::new(t) -> Rc<T>：造一个 Rc，牌子上的数字（引用计数）是 1
let b = Rc::clone(&a); // 让计数加 1（不是把数据重抄一遍）  // → Rc::clone(&rc)：只把 strong_count（强引用计数）加 1，花的时间固定（O(1)）
let c = Rc::clone(&a);
println!("Ref count: {}", Rc::strong_count(&a)); // 打印 3
// → Rc::strong_count(&rc) -> usize：返回当前的强引用计数

// a、b、c 三个 Rc 指向同一份 Vec。等最后一个 Rc 也被 drop（扔掉）时，
// 这份 Vec 才会被释放——最后一个走的人关灯。

// --- Arc<T>：多个主人，多个线程一起用也安全 ---
// 什么时候用：让多条线程共用同一份数据（跨线程的共享所有权）
use std::sync::Arc;

let shared = Arc::new(String::from("shared data"));  // → Arc::new：把原子计数（用原子操作加减的“几人在用”）初始化为 1
let handles: Vec<_> = (0..5).map(|_| {
    // ↓ 下面两行会重复 5 次：每转一圈，就开一条新线程
    let shared = Arc::clone(&shared);  // → Arc::clone：给计数加 1（用的是原子指令，多个线程同时加也不会乱，线程安全）
    std::thread::spawn(move || println!("{shared}"))  // → move 把这个 Arc 交给新开的线程（子线程）
}).collect();
for h in handles { h.join().unwrap(); }  // → JoinHandle::join() -> Result：拿着凭条等那条线程做完
```

> **📖 名词解释**
> - **解引用（deref）**：顺着指针找到它指着的东西，写成 `*`。`Deref` 是一份 trait（能力清单），规定“会解引用”；`Box` 实现了它。
> - **递归类型**：自己里面又装着自己的类型。例子里的 `List`，每个节点装着“下一个 `List`”。
> - **trait 对象**：写成 `dyn Trait` 的东西，意思是“不管你具体是哪种类型，会做这份能力清单上的事就行”。例子里是 `Box<dyn std::io::Write>`。
> - **动态派发 / 虚表（vtable）**：动态派发是“等程序跑起来，再决定该调用哪段代码”。它靠虚表来查：那是一张查找表，记着“这个类型的每个方法，代码放在哪里”。
> - **引用计数 / 强引用计数（strong count）**：牌子上的数字“现在有几人在用”。强引用计数一减到 0，东西就被释放。
> - **深拷贝（deep copy）**：把数据连里面的内容都重抄一遍。`Rc::clone` 不是深拷贝，它只把计数加 1。
> - **`O(1)`**：花的时间是固定的，不会因为数据变大而变慢。
> - **`drop`**：把一个值扔掉。值被扔掉时会做自己的清理。
> - **原子引用计数**：用原子操作加减的引用计数。`Arc` 的 `A` 就是“原子”（Atomically）的意思。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。
> - **`Send` / `Sync`**：两张“可以跨线程用”的标签。有 `Send`，表示可以把它交到别的线程手里；有 `Sync`，表示多个线程可以同时共用它。`Rc` 两张都没有。
> - **`JoinHandle` / `join()`**：开了新线程后拿到的“凭条”；`join()` 就是拿着凭条等那条线程做完。

代码里有一个“为什么”值得点出来：**`Rc` 为什么不能跨线程？** 它加减计数时只是普普通通地加一减一，没防着别人插手。两条线程同时加减，数字就可能记乱。所以 Rust 不给它 `Send` 和 `Sync` 这两张标签：你想把它交到别的线程，编译器会直接拦住。`Arc` 的每一次加减都是原子操作，所以可以放行。

### Weak 引用 — 打破引用循环

`Rc` 和 `Arc` 靠“数人数”决定什么时候清理东西。这个办法有个天生的漏洞：**引用循环**解不开。A 指着 B，B 又指着 A（A → B → A），两个人互相把对方“数”在里面，谁的数都减不到 0。

> **💡 生活比喻**
> 两间合租的房间：A 房里挂着 B 房的钥匙，B 房里挂着 A 房的钥匙。规矩是“钥匙全交回来，房间才收回”。后来住客全搬走了，可两间房里还各挂着对方的一把钥匙，谁也算不上“钥匙全交回”。于是这两间房一直空着，也一直收不回来。
>
> `Weak` 像一张只写着门牌号的便条，**不算钥匙**。拿着便条的人走到门口先看一眼：东西还在，就去换一把正式的钥匙进去用；东西已经被收走了，就转身走人。
>
> 对应到程序里：房间是数据；钥匙是 `Rc`（强引用，会让计数加一）；便条是 `Weak`（弱引用）；“到门口看一眼”就是 `upgrade()`。

`Weak<T>` 是一个**非拥有型句柄**（句柄：拿在手里、用来找到某个东西的小凭证；非拥有型：它不算主人），它**不会**增加强引用计数。下面是一棵最简单的树：一个父节点，一个子节点。

```rust
// === Weak<T>：不算“在用”的引用，专门解开 Rc/Arc 的循环引用 ===
use std::rc::{Rc, Weak};
use std::cell::RefCell;

struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,   // 不会让爸爸一直留着（不会保持父节点存活）
    // ↓ 孩子列表里放的是 Rc（强引用）：爸爸拥有孩子
    children: RefCell<Vec<Rc<Node>>>,
}

let parent = Rc::new(Node {
    value: 0, parent: RefCell::new(Weak::new()), children: RefCell::new(vec![]),
});   // → Rc::new：造出父节点，strong_count（强引用计数）= 1
let child = Rc::new(Node {
    value: 1, parent: RefCell::new(Rc::downgrade(&parent)), children: RefCell::new(vec![]),
});   // → Rc::downgrade(&rc) -> Weak<T>：造一个弱引用；strong_count 不变
parent.children.borrow_mut().push(Rc::clone(&child));
//     ↑ borrow_mut() -> RefMut<_>：程序运行时才拿到的可变借用

// 从子节点访问父节点——返回的是 Option<Rc<Node>>（可能拿到，也可能拿不到）：
if let Some(p) = child.parent.borrow().upgrade() {
    // → Weak::upgrade(&self) -> Option<Rc<Node>>：试着把弱引用“升级”成强引用
    //   如果原来的数据已经被释放，就拿不到，返回 None
    println!("Child's parent value: {}", p.value); // 打印 0
}
// 当 `parent` 被 drop（扔掉）时，strong_count 减到 0，内存被释放。
// 这时再调用 `child.parent.upgrade()`，拿到的就是 `None`。
```

> **📖 名词解释**
> - **节点（node）**：树或图里的一个“点”，例子里的 `Node` 就是。
> - **弱引用（weak reference）**：不算主人的指针。它指着数据，但不强迫数据“必须留下来”。
> - **升级（`upgrade()`）**：把弱引用换成强引用（`Rc`）的尝试。数据还在，就得到 `Some(...)`；已经没了，就得到 `None`。`Option` 就是“可能有、也可能没有”的盒子。

**经验法则**：把节点之间的连线想成“谁牵着谁”。“谁**拥有**谁”的方向，用 `Rc`/`Arc`——例子里父节点拥有孩子，所以 `children` 里放的是 `Rc<Node>`。“反过来指回去”的方向，用 `Weak`——例子里孩子指着父节点，所以 `parent` 里放的是 `Weak<Node>`。换成书里的说法：用 `Rc`/`Arc` 表示**所有权边**（“边”就是图里连接两个点的那条线），用 `Weak` 表示**反向引用**和**缓存**（缓存：把结果先存起来、下次直接用的东西）。对于线程安全的代码，使用 `Arc<T>` 配合 `sync::Weak<T>`（`std::sync` 里给多线程用的 `Weak`）。

### Cell 和 RefCell — 内部可变性

先回忆一条借用规矩：很多人可以同时只读借（写成 `&`），但同一时刻只能有一个人可写借（写成 `&mut`）。

有时你需要修改共享（`&`）引用背后的数据——手里只有只读借用，却想改它。按规矩，这不该允许。Rust 的办法叫**内部可变性**：把数据装进一种特殊的盒子，外面照旧只读借这个盒子；借用规矩照样要守，只是检查的时间从“做饭前看菜谱”（编译期）挪到了“真正开火炒菜”（运行时）。

> **💡 生活比喻**
> 把数据想成一间阅览室里的一本大册子，来看的人是“读”，来改的人是“写”。
>
> **`RefCell`** 这间屋子，平时守在门口的图书管理员（编译器）不在。门口挂了一本**登记簿**，进去的人自己登记。登记簿有条规矩：屋里有人在读，就谁也不能进去写；屋里有人在写，就谁也不能进。有人违反，屋里的警报立刻响起（程序 panic）。
>
> **`Cell`** 是另一种设计：这间屋子谁也不许进。你只能隔着窗口把里面的东西照抄一份出来，或者塞一份新的进去，把旧的整个换掉。既然没人能进屋碰里面的东西，就永远不会有人违规。
>
> 对应到程序里：屋子是 `Cell` 或 `RefCell` 盒子；登记簿是“运行时的借用检查”；“警报响起”是 panic。

```rust
// ============================================================
// Cell<T> 与 RefCell<T> —— 实现“内部可变性”的两种盒子
// ============================================================
// 核心概念：内部可变性 = 手里只有 &self（对 self 的只读借用），也能改盒子里面的数据。
// - Cell<T>：靠“把里面的值整个复制出来、整个换掉”做到；要求 T: Copy；永远不会 panic
// - RefCell<T>：靠“程序运行时再做一次借用检查”做到；什么类型的 T 都行

use std::cell::{Cell, RefCell};

// --- Cell<T>：靠 Copy 实现的内部可变性 ---
// 只适用于 Copy 类型（其他类型只能用 swap() 这类办法整个换进换出）
struct Counter {
    count: Cell<u32>,
}

impl Counter {
    fn new() -> Self { Counter { count: Cell::new(0) } }
    // → Cell::new(t) -> Cell<T>：把初始值装进盒子

    fn increment(&self) { // 注意是 &self（只读借用），不是 &mut self（可写借用）！
        self.count.set(self.count.get() + 1);
        // ↑ get() -> T：把当前值复制一份拿出来（所以要求 T: Copy）
        //   set(value)：用新值把盒子里的值整个换掉（复制语义）
    }

    fn value(&self) -> u32 { self.count.get() }
}

// --- RefCell<T>：程序运行时才做借用检查 ---
// 如果运行时发现违反了借用规则，程序就会 panic
struct Cache {
    data: RefCell<Vec<String>>,
}

impl Cache {
    fn new() -> Self { Cache { data: RefCell::new(Vec::new()) } }
    // → RefCell::new(t) -> RefCell<T>：把数据装进盒子

    fn add(&self, item: String) { // 这里是 &self——从外面看，这个方法不许改任何东西
        self.data.borrow_mut().push(item); // 运行时检查过的 &mut（可变借用）
        // ↑ borrow_mut() -> RefMut<T>：拿到一个“可变借用的守卫”
        //   如果这时候已经有人借着，程序就会 panic（出错类型叫 BorrowMutError）
    }

    fn get_all(&self) -> Vec<String> {
        self.data.borrow().clone() // 运行时检查过的 &（只读借用）
        // ↑ borrow() -> Ref<T>：拿到一个“只读借用的守卫”
        //   clone()：把 Vec<String> 深拷贝一份（里面的字符串也各复制一份）
    }

    fn bad_example(&self) {
        let _guard1 = self.data.borrow();
        // let _guard2 = self.data.borrow_mut();
        // ❌ 如果放开上面这一行，程序运行时会 PANIC——已经有人只读借着（&）时，不能再有人可写借（&mut）
    }
}
```

> **📖 名词解释**
> - **`&self` / `&mut self`**：方法括号里的第一个参数。`&self` 是“只读借着 `self`”，`&mut self` 是“可写借着 `self`”，方法才能修改它。
> - **`Copy`**：一种“可以按字节原样复印”的类型，比如整数。交出去的只是一份复印件，自己那份还在。
> - **panic**：程序发现自己出了错，当场“罢工”：打印一条错误信息，然后停下。
> - **守卫（guard，这里就是 `Ref` / `RefMut`）**：借用时交到你手里的“看门人”。它还在，这次借用就没结束；它被丢掉时，借用自动结束。

> **Cell 对比 RefCell**
> - `Cell` 永远不会 panic（它只是复制、交换值），但只适用于 `Copy` 类型，或者通过 `swap()`/`replace()` 这类“整个换掉”的办法来用。
> - `RefCell` 适用于任何类型，但出现**双重可变借用**（同一时刻有两次可写借用）时会 panic。
> - 两者都不是 `Sync`（不允许多个线程同时共用）。想在多线程里做同样的事，请参见 `Mutex`/`RwLock`：`Mutex` 是一间一次只能进一个人的房间，进去拿钥匙（加锁），出来把钥匙还回去（解锁）；`RwLock` 则发两种钥匙，读钥匙可以同时发很多把，写钥匙同一时刻只发一把。

### Cow — 写时克隆

`Cow` 的全名是 Clone on Write，意思是**写时克隆**：“平时不复制，等到真要写（修改）的时候才复制。”一个 `Cow` 里装的，要么是**借用的值**（不归它，只是指着别人的），要么是**拥有的值**。它仅在需要修改时才进行*克隆*。

> **💡 生活比喻**
> 你向同学借了一本参考书来查资料。只是翻一翻、抄几条笔记（只读），就一直用同学那本，不花一分钱。可一旦你打算在书上做记号（修改），就不能在别人的书上乱画——这时候才去复印一本（克隆），记号做在自己那本上。
>
> 对应到程序里：参考书是数据；借来的书是 `Cow::Borrowed`；自己复印的那本是 `Cow::Owned`；“复印”就是克隆。

```rust
// === Cow<T>：写时克隆——不到非改不可，不另做内存分配 ===
use std::borrow::Cow;

// 用不着修改的时候，就不做内存分配：
fn normalize(input: &str) -> Cow<'_, str> {
    // → Cow<'a, B>：有两种状态——要么拿着 &B（借来的），要么拿着 B::Owned（自己的）
    if input.contains('\t') {
        // 只有真的要把制表符换掉的时候，才分配内存
        Cow::Owned(input.replace('\t', "    "))
        // → Cow::Owned(o)：“自己拥有”的那一种状态（变体）
        //   str::replace(&self, from, to) -> String：造出一个新字符串（这就是一次内存分配）
    } else {
        // 不分配——直接把借来的引用交回去
        Cow::Borrowed(input)
        // → 和 Cow::Owned 正相反：一个拷贝都不做（零拷贝），交回的是借来的引用
    }
}

fn main() {
    let clean = "no tabs here";
    let dirty = "tabs\there";

    let r1 = normalize(clean); // 得到 Cow::Borrowed——零分配
    let r2 = normalize(dirty); // 得到 Cow::Owned——分配了一个新的 String

    println!("{r1}");
    println!("{r2}");
}

// 对于“调用的人可能给你一份自己的，也可能只是借给你”的函数参数，也很有用：
fn process(data: Cow<'_, [u8]>) {
    // 只读一读数据，不用拷贝
    println!("Length: {}", data.len());
    // 需要修改时，Cow 自动克隆：
    let mut owned = data.into_owned(); // 只有 Borrowed（借来的）时才会克隆
    // → Cow::into_owned(self) -> <B as ToOwned>::Owned
    //   如果是 Borrowed，就调用 ToOwned 克隆出一份自己的；如果本来就是 Owned，直接把东西取出来
    owned.push(0xFF);
}
```

> **📖 名词解释**
> - **变体（variant）**：枚举（“多选一”的盒子）里的其中一种情况。`Cow` 有两种：`Borrowed`（借来的）和 `Owned`（自己的）。
> - **内存分配**：在仓库（堆）里新申请一块地方放数据。这要花功夫，所以能省就省。
> - **`'_`**：一个不写名字的生命周期标记，意思是“和传进来的那个参数一样长”。
> - **`ToOwned`**：一份能力清单（trait），规定“怎样从一件借来的东西，造出一份自己的”。

#### 用于二进制数据的 `Cow<'_, [u8]>`

`Cow` 对于**面向字节的 API** 尤其有用：这些 API 收到的数据，可能需要转换，也可能不需要。例子有三种：插入校验和、填充、转义。用了 `Cow`，就避免了在常见的快速路径上分配 `Vec<u8>`。

> **📖 名词解释**
> - **API**：一个库对外开放的一批函数，别人写程序时就是调用它们。
> - **字节（byte，类型写成 `u8`）**：电脑存放数据的小格子，每格放一个 0 到 255 之间的整数。`[u8]` 是一串这样的格子，也叫二进制数据。
> - **校验和（checksum）**：根据一段数据算出来的一个数。收到数据的人重新算一遍，对得上，就说明数据没有在路上损坏。
> - **填充（padding）**：数据太短时，在后面补几个字节，凑够规定的长度。
> - **转义（escaping）**：数据里有些字节带着特殊含义，直接传会让人误会，于是改写成另一种写法。
> - **快速路径（fast path）**：最常走、也最省事的那条路——数据不用转换，原样交出去。
> - **帧（frame）**：传递数据时切成的“一段一段”，每段叫一帧。

```rust
use std::borrow::Cow;

/// 把一帧（一段数据）补到最短长度；用不着补的时候，就直接借用，不另存一份。
fn pad_frame(frame: &[u8], min_len: usize) -> Cow<'_, [u8]> {
    if frame.len() >= min_len {
        Cow::Borrowed(frame)  // 已经够长——零分配（一次内存分配都不做）
    } else {
        let mut padded = frame.to_vec();  // → [u8]::to_vec()：把这段字节复制到一个新分配的 Vec 里
        padded.resize(min_len, 0x00);     // → Vec::resize(new_len, value)：把长度补到指定值，不够的位置用 value（这里是 0x00）填上
        Cow::Owned(padded)    // 只有需要填充的时候，才分配内存
    }
}

let short = pad_frame(&[0xDE, 0xAD], 8);    // 得到 Owned——被填充到了 8 字节
let long  = pad_frame(&[0; 64], 8);          // 得到 Borrowed——已经有 64 字节，≥ 8
```

> **提示**：如果一份数据可能经过转换，你又想用引用计数的方式让它被几个地方共用，可以把 `Cow<[u8]>` 和 `bytes::Bytes` 搭配起来用（`bytes` 是一个专门的库，第 10 章会讲）。“缓冲区”就是暂时存放一段数据的地方。

### 何时使用哪种指针

学了这么多盒子，到底该用哪个？看这张表。先说明几栏怎么读：“所有者数量”里的 **N** 表示“可以有很多个主人”；“线程安全”一栏的 ✅ 表示可以跨线程用，❌ 表示不行。

| 指针 | 所有者数量 | 线程安全 | 可变性 | 使用场景 |
|---------|:-----------:|:-----------:|:----------:|----------|
| `Box<T>` | 1 | ✅（如果 T: Send） | 通过 `&mut` | 堆分配、trait 对象、递归类型 |
| `Rc<T>` | N | ❌ | 无（要用 `Cell`/`RefCell` 把数据包起来） | 共享所有权、单线程、图/树 |
| `Arc<T>` | N | ✅ | 无（要用 `Mutex`/`RwLock` 把数据包起来） | 跨线程的共享所有权 |
| `Cell<T>` | — | ❌ | `.get()` / `.set()` | `Copy` 类型的内部可变性 |
| `RefCell<T>` | — | ❌ | `.borrow()` / `.borrow_mut()` | 任意类型的内部可变性，单线程 |
| `Cow<'_, T>` | 0 或 1 | ✅（如果 T: Send） | 写时克隆 | 数据经常不变时避免分配 |

读表时注意三处：

- “如果 `T: Send`”的意思是：盒子里装的类型 `T` 必须允许被带到别的线程。`Box` 和 `Cow` 不数人数，能不能跨线程，全看里面装的是什么。
- `Rc` 和 `Arc` 自己不提供修改的办法（“可变性”一栏写的是“无”）。想改，先用 `Cell`/`RefCell` 或 `Mutex`/`RwLock` 把数据包起来。
- `Cell` 和 `RefCell` 的“所有者数量”是“—”：这一栏对它们不适用，它们不负责“几个人共用一件事”，只负责“能改里面”。`Cow` 写“0 或 1”：借来的时候它不算主人，自己拥有一份时才算。

### Pin 与自引用类型

`Pin<P>` 做的事只有一件：**阻止值在内存中被移动**。它对两种东西至关重要：

- **自引用类型（self-referential types）**：含有“指向自身数据的指针”的结构体。
- 可能在 `.await` 点之间一直拿着引用的 `Future`。`Future` 可以想成一张取餐小票，代表“将来才会有结果的事”；`.await` 是停下来等结果的地方。

> **💡 生活比喻**
> 你有一个文件袋，放在某个储物柜里。袋里装着一叠资料，袋口贴着一张便签，上面写着资料所在的柜子编号——正是文件袋自己待的那一格。这张便签指的，是文件袋自己，这就是“自己指向自己”。
>
> 只要袋子不挪，便签就一直是对的。可一旦有人把整个袋子搬到别的柜子，便签上的字也被原样照抄，还写着原来那一格。你顺着便签去找，找到的是旧柜子，那里已经空了——指针指错了地方。
>
> 怎么才能不出错？用图钉把袋子钉死在柜子里，谁都不许搬。这枚图钉就是 `Pin`：把东西钉在原地，不许它搬家。
>
> 对应到程序里：文件袋是一个值（结构体）；资料是它里面的数据；便签是指向这份数据的指针；“搬家”就是移动（move）。

```rust
// ============================================================
// Pin<P> 与自引用结构体 —— 不让值在内存里被搬走
// ============================================================
// 核心概念：Pin 是套在指针外面的一层包装（指针包装器），它的承诺是：
//           “绝不顺着这个指针，把指针指着的值搬走”。
// PhantomPinned 的作用是“选择退出”自动 trait Unpin：有了它，类型就变成 !Unpin（不许搬）。
use std::pin::Pin;
use std::marker::PhantomPinned;

// 一个自己指向自己的结构体（简化版）：
struct SelfRef {
    data: String,
    ptr: *const String, // 指向上面的 `data`（这就是“自己指向自己”）
    _pin: PhantomPinned, // 退出 Unpin——所以它不可以被移动
    // → PhantomPinned 是一个“零大小”的标记类型（自己不占任何空间），有了它，SelfRef 就成了 !Unpin
}

impl SelfRef {
    fn new(s: &str) -> Pin<Box<Self>> {
        let val = SelfRef {
            data: s.to_string(),
            ptr: std::ptr::null(),
            _pin: PhantomPinned,
        };
        let mut boxed = Box::pin(val);
        // → Box::pin(x) -> Pin<Box<T>>：放进仓库（堆分配），并且立刻钉在原地

        // SAFETY（安全说明）：设好指针之后，我们不会再移动这份数据
        let self_ptr: *const String = &boxed.data;
        unsafe {
            let mut_ref = Pin::as_mut(&mut boxed);
            // → Pin::as_mut(&mut Pin<P>) -> Pin<&mut T>：把 Pin<Box> 换成 Pin<&mut>
            Pin::get_unchecked_mut(mut_ref).ptr = self_ptr;
            // → get_unchecked_mut：绕过 Pin 的保护，用 unsafe 取出一个 &mut T
            //   调用的人要自己保证：之后不违反 pin 的不变量（不顺着它把值搬走）
        }
        boxed
    }

    fn data(&self) -> &str {
        &self.data
    }

    fn ptr_data(&self) -> &str {
        // SAFETY（安全说明）：这个指针是在值被钉住（pinned）之后设好的，指着 self.data
        unsafe { &*self.ptr }   // → 解引用一个裸指针（要写在 unsafe 里，并且自己保证这个指针是有效的）
    }
}

fn main() {
    let pinned = SelfRef::new("hello");
    assert_eq!(pinned.data(), pinned.ptr_data()); // 两个都是 "hello"
    // 如果用 std::mem::swap 把它和别的值对调，指针就会失效——不过有 Pin 挡着，这种事做不成
}
```

> **📖 名词解释**
> - **包装器（wrapper）**：套在别的东西外面的一层，不改变里面的东西，只是多管一件事。`Pin<P>` 里的 `P` 是一个指针（比如 `Box` 或可变引用）。
> - **裸指针（raw pointer，写成 `*const T` 或 `*mut T`）**：只记着一个地址的指针。编译器不像对待普通引用那样替它把关，所以读写它指的东西要写 `unsafe`。
> - **`unsafe`**：拆掉安全护栏的一小块地方。编译器不再替你把关，出了问题你自己负责。
> - **`SAFETY` 注释**：写 `unsafe` 时的约定——在旁边用注释说明“为什么这里是安全的”。
> - **不变量（invariant）**：必须一直成立、不能被打破的规矩。`Pin` 的不变量就是“被钉住的值不会搬走”。

**关键概念**：

| 概念 | 含义 |
|---------|--------|
| `Unpin`（自动 trait） | 意思是“这个类型搬走也安全，不会出事”。大多数类型不用你写，默认就是 `Unpin`。 |
| `!Unpin` / `PhantomPinned` | `!` 读作“不”。意思是“我身体里有指着自己的指针——不要移动我”。 |
| `Pin<&mut T>` | 一个可变引用，外加一条保证：`T` 不会被移动。 |
| `Pin<Box<T>>` | 一个自己拥有的值，放在仓库（堆）里，并且被钉在原地。 |

表里的“自动 trait”是指：不用你写、编译器自动给类型实现上的 trait（能力清单）。大多数类型默认带着 `Unpin` 这张标签。在自己的类型里放一个 `PhantomPinned`，就等于说“这张标签我不要了”——这就叫**选择退出**。

**为什么这对 async 很重要**：你写的每个 `async fn`（异步函数），编译器都会把它**脱糖**（desugar：把好懂的写法翻译成更底层的写法）成一个 `Future`。这个 `Future` 可能在 `.await` 点之间一直拿着一个引用——于是它就成了自引用的。所以 async 运行时（负责催单的服务台）用的是 `Pin<&mut Future>`：这样就能保证 `Future` 在被 poll（轮询，催单时问一句“好了吗？”）的时候不会被移动。

```rust
// 当你写下这样的代码：
async fn fetch(url: &str) -> String {
    let response = http_get(url).await; // 这个引用跨过 .await 一直被拿着
    response.text().await
}

// 编译器会生成一个 !Unpin 的状态机结构体（一本“进度记录册”），
// 运行时（负责催单的服务台）会先把它钉住（pin），然后才调用 Future::poll() 来催单。
```

> **📖 名词解释**
> - **状态机（state machine）**：一本“进度记录册”，记着这件事做到了第几步、每一步的中间结果是什么。
> - **运行时（Runtime）/ 执行器（Executor）**：负责催单的服务台，不停地推动异步任务往前走。

> **何时需要关心 Pin**：下面三种情况。(1) 手动实现 `Future`；(2) 编写 async 运行时或组合子（把几个小的 `Future` 组合成一个新 `Future` 的工具）；(3) 任何带有自引用指针的结构体。对于普通的应用程序代码，`async/await` 会在你看不见的地方替你把钉住（pinning）这件事办好。想学得更深，请参阅配套的《Async Rust 训练》。
>
> **crate 替代方案**：对于不需要手动 `Pin` 的自引用结构体，可以考虑 [`ouroboros`](https://crates.io/crates/ouroboros) 或 [`self_cell`](https://crates.io/crates/self_cell) 这两个 crate（包）。它们能生成安全的包装器：该钉住的钉住（pinning），该清理的时候正确清理（drop 语义）。

### Pin 投影 — 结构性 Pinning（哪些字段必须跟着钉住）

先打个比方。

> **💡 生活比喻**
> 把钉住的值想成一个被图钉钉死的文件袋，袋子里分了好几格。
>
> 你想用其中一格的东西。有的格子必须跟着袋子一起留在原地，那就只能“原地翻看”；有的格子只是普通资料，抽出来拿走也没事。
>
> 对应到程序里：文件袋是整个结构体，格子是**字段**。“原地翻看”对应 `Pin<&mut Field>`，“抽出来随便用”对应 `&mut Field`。

回到程序里。前面讲过，`Pin` 能把一个值钉在原地，不许它搬家。可是一个结构体里往往有好几个字段，钉住的却是**整个**结构体。你手里拿着 `Pin<&mut MyStruct>`，也就是“钉住的整个结构体”，那它的每个字段还能不能用？怎么用？

这正是 **Pin 投影（pin projection）** 要解决的事：从 `Pin<&mut Struct>`（钉住的整个结构体）安全地拿到某个字段的访问权。拿到的可能是 `Pin<&mut Field>`（如果这个字段也必须钉住），也可能是普通的 `&mut Field`（如果这个字段不用钉住）。说到底，就是按每一格的性质，用正确的方式把它拿出来。

> **📖 名词解释**
> - **字段（field）**：结构体里放的一项数据，好比文件袋里的一格。
> - **Pin 投影（pin projection）**：从“钉住的整个结构体”出发，拿到“钉住的某个字段”或者“没钉住的某个字段”。
> - **结构性 pinning（structural pinning）**：一个字段“必须跟着整个结构体一起钉住”。什么样的字段算，后面有三条规则。
> - **不变量（invariant）**：一条必须从头到尾都成立的规矩。“pin 不变量”就是“钉住的值不许挪窝”。
> - **SAFETY 注释**：写 `unsafe`（拆掉安全护栏）代码时的一个习惯：在旁边用注释写清楚“为什么这段代码其实是安全的”。编译器不看它，看代码的人靠它。

#### 问题：被钉住的类型，怎么访问它的字段

```rust
use std::pin::Pin;
use std::marker::PhantomPinned;

// 一个简化的 Future。它有两个字段要处理：data 和 state
struct MyFuture {
    data: String,              // 普通字段：挪走它不会出事
    state: InternalState,      // 里面有指向自己的指针：必须一直钉在原地
    _pin: PhantomPinned,
}

// “多选一”的盒子：要么还在等待，要么已经做完
enum InternalState {
    Waiting { ptr: *const String }, // 这个指针指着上面的 `data`——自己指着自己
    Done,
}

// 问题：手里只有一个 `Pin<&mut MyFuture>`（钉住的 MyFuture），怎么访问 `data` 和 `state`？
// 不能直接写 `pinned.data`。
// 编译器不允许你在不用 unsafe（拆掉安全护栏）的情况下，
// 从钉住的值里取出某个字段的 &mut 引用。
```

编译器为什么要拦着？`Pin<&mut MyFuture>` 是一句承诺：“我不会顺着它把 `MyFuture` 搬走。”可要是编译器让你随手写出 `pinned.state`，你拿到的就是一个普通的 `&mut` 引用。有了它，就能把这个字段挪走，承诺也就破了。所以想访问字段，你得自己写“取字段”的函数，并且说清楚它为什么是安全的。

#### 手动 Pin 投影（要写 `unsafe`）

```rust
impl MyFuture {
    // 取 `data` 字段。它不必须钉住（挪走它不会出事），所以返回普通的 &mut String
    fn data(self: Pin<&mut Self>) -> &mut String {
        // SAFETY（为什么这里用 unsafe 是安全的）：
        //   `data` 不是必须钉住的字段。只挪动 `data`，
        //   不会把整个结构体挪走，所以 Pin 的承诺没有被打破。
        unsafe { &mut self.get_unchecked_mut().data }
        //     ↑ Pin::get_unchecked_mut(self) -> &mut Self
        //       不做检查，直接从 Pin 里取出一个普通的 &mut（所以要放在 unsafe 里）
    }

    // 取 `state` 字段。它必须钉住，所以返回的还是“钉住的” Pin<&mut InternalState>
    fn state(self: Pin<&mut Self>) -> Pin<&mut InternalState> {
        // SAFETY（为什么这里用 unsafe 是安全的）：
        //   `state` 是必须钉住的字段。我们把它重新包成
        //   Pin<&mut InternalState> 交出去，“不许挪动”这条不变量就保住了。
        unsafe { Pin::new_unchecked(&mut self.get_unchecked_mut().state) }
        //     ↑ Pin::new_unchecked<P>(pointer: P) -> Pin<P>
        //       不做检查，直接造一个 Pin。用它的人要自己保证：它指着的值不会被挪走
    }
}
```

**结构性 pinning 的三条规则**。什么样的字段算“结构性 pinned”（必须跟着钉住）？记住这三条：

1. 如果单独挪动、交换这个字段，可能让“自己指着自己”的指针失效，它就是必须钉住的。
2. 对必须钉住的字段，结构体的 `Drop` 实现不得挪动它。（`Drop` 是值被扔掉时自动运行的清理代码，下一节细讲。）
3. 整个结构体必须是 `!Unpin` 的。做法：放一个 `PhantomPinned` 字段，或者放一个本身是 `!Unpin` 的字段。

#### `pin-project` — 安全的 Pin 投影（一行 unsafe 都不写）

手写投影有两个麻烦：要写 `unsafe`，还得自己保证它是对的。`pin-project` 把这两个麻烦都替你解决了。它是一个 crate（包），里面有一个宏。你只要在结构体上做个标记，它就在**编译期**（程序还没跑、编译器正在检查的阶段）替你生成投影代码。生成的代码是**可证明正确的**（正确性有保证），所以你一行 `unsafe` 都不用写：

```rust
// === pin-project 这个包：编译期就保证安全的 Pin 投影（一行 unsafe 都不用写） ===
use pin_project::pin_project;
use std::pin::Pin;
use std::future::Future;
use std::task::{Context, Poll};

// TimedFuture 包着另一个 Future，顺便量一量它花了多久
#[pin_project]                   // <-- 过程宏（会写代码的代码）：编译前替你生成 project() 等方法
struct TimedFuture<F: Future> {
    #[pin]                       // <-- 标上它，inner 就是必须钉住的字段（因为它自己是 Future）
    inner: F,
    started_at: std::time::Instant, // 没标 #[pin]：不用钉住，只是普通数据（记下开始的时刻）
}

impl<F: Future> Future for TimedFuture<F> {
    // → 关联类型：说明“做完时交出什么”。这里交出一对值：(里面 Future 的结果, 一共花了多久)
    type Output = (F::Output, std::time::Duration);

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.project();  // 安全！project() 是 pin_project 自动生成的
        // → project() 返回一个“投影结构体”，每个字段各归各位：
        //   this.inner   : Pin<&mut F>              — 钉住的字段（标了 #[pin] 的）
        //   this.started_at : &mut std::time::Instant — 没钉住的字段，就是普通的可写借用

        // 问里面的 Future：“好了吗？”（poll 就是催单）
        match this.inner.poll(cx) {
            // → Future::poll(self: Pin<&mut Self>, cx) -> Poll<Output>：里面 Future 的催单函数
            Poll::Ready(output) => {
                let elapsed = this.started_at.elapsed();
                // → Instant::elapsed(&self) -> Duration：从开始的时刻到现在，过了多久
                Poll::Ready((output, elapsed))
            }
            Poll::Pending => Poll::Pending,
        }
    }
}
```

> **📖 名词解释**
> - **crate（包）**：一整个程序，或者一个别人写好的库。`pin-project` 就是这样一个库，让 Cargo（Rust 的管家工具）帮你下载，就能用。
> - **过程宏（procedural macro）**：宏的一种。宏是“会写代码的代码”，像印章：编译之前替你盖出一段代码。过程宏是写在代码上方的标记，比如 `#[pin_project]`。
> - **关联类型（associated type）**：实现 trait（能力清单）时一起写明的“配套类型”。`type Output = ...` 是在说：这个 Future 做完时交出的结果是什么类型。
> - **`Future` / `poll` / `Poll`**：Future 是“将来才有结果的事”，像一张取餐小票；`poll`（轮询）是催单，问一句“好了吗？”；`Poll` 是催单得到的回答：`Ready`（好了）或 `Pending`（还没好）。
> - **`Instant` / `Duration`**：某个时刻 / 一段时间有多长。`started_at` 记下开始的时刻，`elapsed()` 算出从那时到现在过了多久。

#### `pin-project` 和手动投影比一比

| 方面 | 手动（`unsafe`） | `pin-project` |
|--------|-------------------|---------------|
| 安全性 | 得由你自己来证明不变量没有被破坏 | 编译器替你检查 |
| 样板代码（boilerplate） | 少（但很容易写错） | 零——全交给 derive 宏（贴个标记，代码自动生成） |
| `Drop` 交互 | 规矩是不得挪动钉住的字段 | 强制执行：必须用 `#[pinned_drop]` |
| 编译时开销 | 没有 | 多一步过程宏展开（宏替你生成代码） |
| 使用场景 | 基础类型、`no_std`（不带标准库的环境） | 写应用程序 / 写库的代码 |

#### `#[pinned_drop]` — 给被钉住的类型写 Drop

如果一个结构体里有 `#[pin]` 字段，`pin-project` 就不许你按老办法写 `Drop` 实现，而要你改用 `#[pinned_drop]`。目的只有一个：防止你在清理的时候，一不小心把钉住的字段挪走了：

```rust
use pin_project::{pin_project, pinned_drop};
use std::pin::Pin;

// 括号里写上 PinnedDrop：告诉 pin-project，这个类型的清理要用 PinnedDrop 来写
#[pin_project(PinnedDrop)]
struct Connection<F> {
    #[pin]
    future: F,
    buffer: Vec<u8>,  // 没有钉住：清理的时候可以挪动它
}

#[pinned_drop]
impl<F> PinnedDrop for Connection<F> {
    // 清理函数拿到的还是 Pin<&mut Self>，所以照样能调用 project()
    fn drop(self: Pin<&mut Self>) {
        let this = self.project();
        // `this.future` 是 Pin<&mut F>——还钉着，不能挪走，只能在原地把它清理掉
        // `this.buffer` 是 &mut Vec<u8>——没钉住，清空、释放都可以
        this.buffer.clear();
        println!("Connection dropped, buffer cleared");
    }
}
```

这种写法安全在哪？普通的 `Drop` 拿到的是 `&mut self`，想挪就能挪；这里的 `drop` 拿到的是 `Pin<&mut Self>`，和前面一样只能通过 `project()` 拿字段。钉住的字段，自然就挪不走。

#### 什么时候真的用得上 Pin 投影

> **注意**：下面的图是用 Mermaid 写的。Mermaid 是一种“用文字描述、工具自动画成图”的写法。在 GitHub 和支持 Mermaid 的工具里（带 `mermaid` 插件的 mdBook，也就是把 Markdown 文件做成电子书的工具；带 Mermaid 扩展的 VS Code，一款代码编辑器），它能显示成图。在普通的 Markdown 查看器里，你只会看到原始的代码。

从最上面的方框开始，顺着箭头走：

```mermaid
graph TD
    A["你是不是自己动手实现了 Future？"] -->|是| B["这个 future 会不会在<br/>.await 点之间一直拿着引用？"]
    A -->|否| C["async/await 会替你处理好 Pin<br/>✅ 用不着投影"]
    B -->|是| D["在你的 future 结构体上<br/>加上 #[pin_project]"]
    B -->|否| E["你的 future 是 Unpin 的<br/>✅ 用不着投影"]
    D --> F["给 future/stream 字段标上 #[pin]<br/>数据字段不标，保持未 pin"]
    
    style C fill:#91e5a3,color:#000
    style E fill:#91e5a3,color:#000
    style D fill:#ffa07a,color:#000
    style F fill:#ffa07a,color:#000
```

> **经验法则**：
> - 你在**包装**另一个 `Future` 或 `Stream`（自己写一个结构体，把它装在里面）？用 `pin-project`。
> - 你只是在用 `async/await` 写应用程序？那你永远不需要直接用 pin 投影。
>
> 想了解“用 pin 投影写 async 组合子”的写法，请看配套的《Async Rust 训练》。

> **📖 名词解释**
> - **`Stream`**：异步世界里的迭代器。它也是一条传送带，一个一个吐出元素，只是每吐出一个之前，可能要等一等。
> - **async 组合子（combinator）**：把一个或几个 Future 拼起来、造出一个新 Future 的工具函数。

### Drop 顺序与 `ManuallyDrop`：先清理谁，谁来清理

先打个比方。

> **💡 生活比喻**
> 局部变量像搭积木：后放上去的那块，可能正压在前一块上面（后声明的变量，可能正引用着先声明的变量）。所以拆的时候要反过来：**最后放的最先拆**，不然上面那块就悬空了。
>
> 结构体字段不一样：它们按你写的顺序，**从上到下**一个个清理，像照着名单顺序点名。

回到程序里。值被扔掉的那一刻，Rust 会自动做清理，这件事叫 **drop**。要是好几个值同时该扔，先清理谁？Rust 的答案每次都一样，不会变来变去（这叫**确定性**）。规矩一共有三条，先看代码：

#### Drop 顺序的三条规则

```rust
// === Drop 顺序演示：局部变量按“声明的反顺序”清理 ===
// Label 是一个“标签”：里面只放一段文字。给它写上 Drop，是为了在它被扔掉时打印一句话
struct Label(&'static str);

impl Drop for Label {
    // → Drop::drop(&mut self)：清理函数（析构函数）。值离开作用域（它所在的那对花括号）时，Rust 自动调用
    fn drop(&mut self) { println!("Dropping {}", self.0); }
}

fn main() {
    let a = Label("first");   // 最先声明
    let b = Label("second");  // 第二个声明
    let c = Label("third");   // 最后声明
}
// 输出（注意顺序）：
//   Dropping third    ← 局部变量按“声明的反顺序” drop：最后声明的 c 最先被清理
//   Dropping second
//   Dropping first
```

> **📖 名词解释**
> - **作用域（scope）**：一对花括号 `{}` 之内的范围。程序运行到右花括号，里面的局部变量就会被 drop。
> - **`Drop`（析构函数，destructor）**：值被扔掉时自动运行的那段清理代码。给类型实现 `Drop` trait（能力清单），就能自己指定清理时做什么。
> - **`&'static str`**：一个保证永远有效的字符串引用，比如直接写在代码里的文字。
> - **元组（tuple）**：把几个值按顺序排成一组，写成 `(a, b, c)` 这样的形式。
> - **RFC**：Rust 官方的设计提案文件。表里说的 drop 顺序，就是由 RFC 1857 保证的。

**三条规则**：

| 什么 | Drop 顺序 | 为什么 |
|------|-----------|----------|
| **局部变量** | 和声明的顺序相反：后声明的先 drop | 后声明的变量，可能正引用着先声明的变量 |
| **结构体字段** | 按声明顺序（从上到下） | 和构造（创建出来）的顺序一致。从 Rust 1.0 起就稳定了，由 [RFC 1857](https://rust-lang.github.io/rfcs/1857-stabilize-drop-order.html) 保证 |
| **元组元素** | 按声明顺序（从左到右） | `(a, b, c)` → 先 drop `a`，然后 `b`，然后 `c` |

```rust
struct Server {
    listener: Label,  // 第 1 个被 drop
    handler: Label,   // 第 2 个被 drop
    logger: Label,    // 第 3 个被 drop
}
// 字段按从上到下的顺序（也就是你写的顺序）drop。
// 如果字段之间互相引用，或者各自管着一份资源，这个顺序就很要紧。
```

> **实际影响**：假设你的结构体里有一个 `JoinHandle` 和一个 `Sender`。哪个字段写在上面，哪个就先 drop。这很要紧。如果有一个线程正在从通道里取东西，你要先 drop `Sender`（通道就关闭了），线程才会退出；然后才轮到 join（等它收工）。所以写结构体时，要把 `Sender` 放在 `JoinHandle` 的上面。

> **📖 名词解释**
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。
> - **通道（channel）**：快递传送带，一头送，一头收。`Sender` 就是站在“送”那一头的把手。把它 drop 掉，传送带就关了。
> - **`JoinHandle`**：开一条线程时拿到的“回执”。拿着它去 join，意思就是“在这儿等那个工人收工”。
> - **资源**：程序占着、用完要还的东西，比如占用的仓库空间、打开的文件。

#### `ManuallyDrop<T>` — 拦住自动 Drop

先打个比方。

> **💡 生活比喻**
> 放学后，值日生会自动把教室里的垃圾拿去倒。这就像 Rust 自动清理值。
>
> 现在你在其中一袋垃圾外面套了一个写着“先别动”的袋子。值日生看到，就不碰它。等你觉得时机到了，自己动手拿去倒（调用 `ManuallyDrop::drop`）；或者干脆一直不倒，它就一直待在那儿（泄漏）。
>
> 对应关系：值日生是自动 drop；“先别动”的袋子是 `ManuallyDrop<T>`；自己拿去倒，是调用 `ManuallyDrop::drop`。

回到程序里。平时，值该扔的时候，Rust 会自动替你清理。`ManuallyDrop<T>` 是一个包装盒：把值包进去以后，析构函数就**不会自动运行**了。接下来怎么办，由你负责：要么你亲手 drop 它，要么故意不清理（这叫泄漏）。

> **📖 名词解释**（先混个眼熟，下面的代码会用到）
> - **泄漏（内存泄漏，memory leak）**：占着的仓库空间一直不还。Rust 不会因此报错，只是那块地方一直被占着。
> - **单例（singleton）**：整个程序里只有一份、从头活到尾的东西。
> - **双重释放（double free）**：同一块仓库空间被还了两次。这是严重的错误。
> - **`Deref`**：一项能力，让包装盒把里面那个值的方法直接转给你用，写起来就像没有包装盒一样。
> - **联合体（union）**：几个字段**共用同一块地方**的类型。同一时刻只有其中一个字段是“活跃”的（真正在用）。
> - **UB（未定义行为，undefined behavior）**：Rust 不保证会发生什么的局面。可能崩溃，也可能出各种怪事。

```rust
// === ManuallyDrop<T>：拦住自动清理，由你决定什么时候亲手清理 ===
use std::mem::ManuallyDrop;

// 用例 1：在 unsafe 代码里防止“双重释放”（同一块仓库空间被还两次）
struct TwoPhaseBuffer {
    // 我们要自己决定什么时候 drop 这个 Vec，所以把它包进 ManuallyDrop
    data: ManuallyDrop<Vec<u8>>,
    committed: bool,
}

impl TwoPhaseBuffer {
    fn new(capacity: usize) -> Self {
        TwoPhaseBuffer {
            data: ManuallyDrop::new(Vec::with_capacity(capacity)),
            // → ManuallyDrop::new(val) -> ManuallyDrop<T>：把值包起来，自动清理从此关闭
            committed: false,
        }
    }

    fn write(&mut self, bytes: &[u8]) {
        self.data.extend_from_slice(bytes);
        // → ManuallyDrop 有 Deref 这项能力，所以能直接调用里面 Vec 的方法，写法上像没有包装盒一样
        //   Vec::extend_from_slice(&mut self, &[T])：把一段内容（切片）追加到末尾
    }

    fn commit(&mut self) {
        self.committed = true;
        println!("Committed {} bytes", self.data.len());
    }
}

impl Drop for TwoPhaseBuffer {
    fn drop(&mut self) {
        if !self.committed {
            println!("Rolling back — dropping uncommitted data");
        }
        // SAFETY（为什么这里用 unsafe 是安全的）：data 此时一定还有效；我们只 drop 它这一次。
        unsafe { ManuallyDrop::drop(&mut self.data); }
        // → ManuallyDrop::drop(slot: &mut ManuallyDrop<T>)：亲手运行里面那个值的析构函数
        //   安全要求：drop 过以后，不能再碰这个 ManuallyDrop
    }
}
```

```rust
// 用例 2：故意泄漏（例如做一个“全局单例”：整个程序只有一份、一直活到程序结束的东西）
fn leaked_string() -> &'static str {
    // Box::leak() 是造 &'static 引用的惯用写法（大家公认的常用写法）：
    let s = String::from("lives forever");
    Box::leak(s.into_boxed_str())
    // → String::into_boxed_str(self) -> Box<str>：转成 boxed 切片（装在 Box 里的一段字符串文字）
    //   Box::leak(b: Box<T>) -> &'static mut T：故意不清理（泄漏），换来一个永远有效的引用
    // ⚠️ 这是一次“受控的内存泄漏”：故意让 String 占着的仓库空间
    // 永远不还。只有那种要活很久很久的单例才这样做。
}

// 用 ManuallyDrop 也能做到同样的事（但要写 unsafe）：
// ⚠️ 请优先用上面的 Box::leak()——这里只是为了讲清楚
// ManuallyDrop 的含义：清理被拦住了，堆上的数据就一直活着。
fn leaked_string_manual() -> &'static str {
    use std::mem::ManuallyDrop;
    let md = ManuallyDrop::new(String::from("lives forever"));
    // SAFETY（为什么这里用 unsafe 是安全的）：ManuallyDrop 拦住了清理，堆上的数据永远活着，
    // 所以返回一个 'static 引用是安全的。
    unsafe { &*(md.as_str() as *const str) }
    // → str::as_str(&self) -> &str：靠 Deref 这项能力，直接调用到里面 String 的方法
    //   as *const str：转成裸指针（只记地址、编译器不替你把关的指针）；&* 顺着指针读出 'static &str（unsafe）
}
```

```rust
// 用例 3：联合体的字段（同一时刻只有一个字段是“活跃”的，也就是真正在用）
use std::mem::ManuallyDrop;

// union 就是“联合体”
union IntOrString {
    // → union：几个字段共用同一块地方。编译器不知道哪个字段是活跃的，所以不能替它自动 Drop
    i: u64,
    s: ManuallyDrop<String>,
    // String 有 Drop 实现（被扔掉时要清理），所以放进联合体时必须用 ManuallyDrop 包起来
    // ——因为编译器没法知道，此刻活跃的是 i 还是 s。
}

// 联合体自己不会自动 Drop——所以创建 IntOrString 的那段代码
// 也必须负责清理。如果此刻活跃的是 String 这个字段，就调用：
//   unsafe { ManuallyDrop::drop(&mut value.s); }
// 要是不给它写任何 Drop，这个联合体就会被直接泄漏（不算 UB，只是泄漏）。
```

**`ManuallyDrop` 对比 `mem::forget`**。`mem::forget` 是标准库里的一个函数：把一个值直接“忘掉”，不做任何清理。

| | `ManuallyDrop<T>` | `mem::forget(value)` |
|---|---|---|
| 什么时候用 | 一创建值，就把它包起来 | 值已经存在了，之后再把它交出去（消耗掉） |
| 还能访问里面的值吗 | 能：用 `&*md` / `&mut *md` | 不能：值已经没了 |
| 以后还能 drop 吗 | 能：`ManuallyDrop::drop(&mut md)` | 不可能 |
| 使用场景 | 想精细地控制一个值活多久、何时清理 | 一交出去就忘掉的泄漏 |

> **规则**：只有一种情况该用 `ManuallyDrop`：你在写“不安全的抽象”（unsafe abstraction，里面用了 `unsafe` 的工具），需要*精确*控制析构函数什么时候运行。在安全的应用代码里，你几乎永远用不着它。Rust 自动的 drop 顺序会把一切处理妥当。

> **关键要点 — 智能指针**
> - `Box`：东西放在堆（仓库）里，只归一个主人；`Rc`/`Arc`：一件东西几个主人共用（`Rc` 用在单线程，`Arc` 用在多线程）
> - `Cell`/`RefCell` 提供**内部可变性**（不用拿到可写借用，也能改里面的内容）；`RefCell` 一发现在运行时有人违反借用规则，就 panic（程序报错停下）
> - `Cow` 在最常见的情况下（内容不用改）不分配内存；`Pin` 把自引用类型钉在原地，不让它被移动
> - Drop 顺序：结构体字段按声明顺序 drop（RFC 1857 保证）；局部变量按声明的反顺序 drop

> **另请参阅：** [第 6 章 — 并发](ch06-concurrency-vs-parallelism-vs-threads.md) 讲 Arc + Mutex 这种搭配（`Mutex` 像一间一次只能进一个人的房间：进去拿钥匙，出来把钥匙还回去）；[第 4 章 — PhantomData](ch04-phantomdata-types-that-carry-no-data.md) 讲 `PhantomData`——一种不存数据、只用来向编译器说明情况的标记类型，它常和智能指针搭配使用。

```mermaid
graph TD
    Box["Box&lt;T&gt;<br>只有一个主人，放在堆上"] --> Heap["堆分配"]
    Rc["Rc&lt;T&gt;<br>几个主人共用，单线程"] --> Heap
    Arc["Arc&lt;T&gt;<br>几个主人共用，多线程"] --> Heap

    Rc --> Weak1["Weak&lt;T&gt;<br>只盯着它，不算主人"]
    Arc --> Weak2["Weak&lt;T&gt;<br>只盯着它，不算主人"]

    Cell["Cell&lt;T&gt;<br>靠复制做到内部可变"] --> Stack["栈 / 内部"]
    RefCell["RefCell&lt;T&gt;<br>运行时检查借用"] --> Stack
    Cow["Cow&lt;T&gt;<br>写时克隆"] --> Stack

    style Box fill:#d4efdf,stroke:#27ae60,color:#000
    style Rc fill:#e8f4f8,stroke:#2980b9,color:#000
    style Arc fill:#e8f4f8,stroke:#2980b9,color:#000
    style Weak1 fill:#fef9e7,stroke:#f1c40f,color:#000
    style Weak2 fill:#fef9e7,stroke:#f1c40f,color:#000
    style Cell fill:#fdebd0,stroke:#e67e22,color:#000
    style RefCell fill:#fdebd0,stroke:#e67e22,color:#000
    style Cow fill:#fdebd0,stroke:#e67e22,color:#000
    style Heap fill:#f5f5f5,stroke:#999,color:#000
    style Stack fill:#f5f5f5,stroke:#999,color:#000
```

---

### 练习：用引用计数搭一张图 ★★（约 30 分钟）

用 `Rc<RefCell<Node>>` 搭一张**有向图**。每个节点有一个名称和一个子节点列表。用 `Weak` 来做那条反向的边，拼出一个环（A → B → C → A）。最后用 `Rc::strong_count` 验证：没有内存泄漏。

> **💡 生活比喻**
> **图**（graph）就是一张“谁连着谁”的关系网。网上的每个点叫**节点（node）**，点和点之间的线叫**边（edge）**。**有向图**就是每条线都带着箭头，只能顺着箭头的方向走。
>
> 对应到代码里：节点是 `Node`，箭头是节点里存的 `Rc`，也就是“子节点列表”里那一个个指向别的节点的 `Rc`。

任务拆开看是三步：

1. 搭出图：每个节点有名称，有子节点列表。
2. 连线：A → B → C 用 `Rc` 连；C → A 这条反向的边用 `Weak`。`Weak` 不增加强引用计数，所以这个环不会把清理卡住。
3. 数一数：用 `Rc::strong_count` 验证没有泄漏。

先自己动手试试，再展开解答。

<details>
<summary>🔑 解答</summary>

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

// 图上的一个节点：一个名字，一份“孩子列表”，还有一条（可能没有的）反向引用
struct Node {
    name: String,
    children: Vec<Rc<RefCell<Node>>>,
    back_ref: Option<Weak<RefCell<Node>>>,
}

impl Node {
    fn new(name: &str) -> Rc<RefCell<Self>> {
        Rc::new(RefCell::new(Node {
            name: name.to_string(),
            children: Vec::new(),
            back_ref: None,
        }))
    }
}

// 给 Node 写 Drop：每个节点被清理时打印一行，方便我们看出清理有没有发生
impl Drop for Node {
    fn drop(&mut self) {
        println!("Dropping {}", self.name);
    }
}

fn main() {
    let a = Node::new("A");   // → 返回 Rc<RefCell<Node>>，strong_count = 1
    let b = Node::new("B");
    let c = Node::new("C");

    // 连出 A → B → C，其中 C 用 Weak 反向指回 A
    a.borrow_mut().children.push(Rc::clone(&b));
    // ↑ borrow_mut() -> RefMut：先拿到可写借用（守卫），再往 children 里加东西
    //   Rc::clone(&rc)：让 strong_count 加 1（不是复制整份数据）
    b.borrow_mut().children.push(Rc::clone(&c));
    c.borrow_mut().back_ref = Some(Rc::downgrade(&a)); // Weak 引用！
    // ↑ Rc::downgrade(&rc) -> Weak：造一条弱引用，strong_count 不会变

    println!("A strong count: {}", Rc::strong_count(&a)); // 1（只有变量 a 自己拿着）
    println!("B strong count: {}", Rc::strong_count(&b)); // 2（b，加上 A 的子节点列表里的那一份）
    println!("C strong count: {}", Rc::strong_count(&c)); // 2（c，加上 B 的子节点列表里的那一份）

    // 把弱引用“升级”成强引用，试试它能不能用：
    let c_ref = c.borrow();   // → borrow() -> Ref：拿到只读借用（守卫）
    if let Some(back) = &c_ref.back_ref {
        if let Some(a_ref) = back.upgrade() {
            // → Weak::upgrade(&self) -> Option<Rc<T>>：把弱引用换成强引用；原来的东西没了就得到 None
            println!("C points back to: {}", a_ref.borrow().name);
        }
    }
    // a、b、c 离开作用域时，所有 Node 都被 drop（没有因为循环而泄漏！）
}
```

为什么这样就没有泄漏？`main` 结束时，局部变量按声明的反顺序清理：先 `c`，再 `b`，最后 `a`。轮到 `a` 时，A 没人拿了，A 被清理；A 一清理，它子节点列表里指着 B 的那份 `Rc` 也没了，B 跟着被清理；B 一清理，C 也跟着被清理。C 那条指回 A 的边只是 `Weak`，不增加强引用计数，挡不住清理。

</details>

***
