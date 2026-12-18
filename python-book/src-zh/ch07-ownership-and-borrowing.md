## 弄懂所有权 {#understanding-ownership}

> **你将学到什么：** 为什么 Rust 要有所有权（它没有垃圾回收！）、移动语义和 Python 引用计数的区别、借用（`&` 和 `&mut`）、生命周期入门，还有智能指针（`Box`、`Rc`、`Arc`）。
>
> **难度：** 🟡 中等

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **所有权（ownership）**：每个值都有唯一的主人。主人把它交出去（移动）以后，自己就不能再用它了。
> - **值（value）**：程序里存着的一份数据，比如数字 `42`，或者一个列表 `[1, 2, 3]`。
> - **内存（memory）**：电脑里程序放数据的地方。数据不用了，占的地方要还回去，这一步叫**释放**（free）。
> - **垃圾回收器（garbage collector，简称 GC）**：Python 里自动打扫内存的“管理员”。它盯着哪些数据已经没人用了，再悄悄把它们占的内存收回去。Rust 没有垃圾回收器，它靠所有权来管这件事。
> - **编译器（compiler）和编译期（compile time）**：编译器是把 Rust 代码翻译成电脑能直接运行的程序的工具。编译期是“做饭前看菜谱”：程序还没跑，编译器在检查代码。运行时（runtime）是“真正开火炒菜”：程序正在跑。

对会 Python 的人来说，这是最难的一个概念。在 Python 里，你从来不用想“这份数据归谁”，垃圾回收器会替你处理。在 Rust 里，每个值都**恰好有一个**主人，而且这件事是编译器在编译期就跟踪好的。

先打个比方。

> **💡 生活比喻**
> 把一个值想成一样东西，比如一本书。
>
> 在 Python 里，这本书放在公共书架上。谁想看，就抄一张“书在这儿”的便签。便签抄多少张都行，书只有一本。等所有便签都扔掉了，管理员才会来把书收走。你从来不用想“这本书归谁”。
>
> 在 Rust 里，这本书只登记在一个人的名下。谁是主人，记得清清楚楚。而且这本登记簿不用等到有人来看书时才查：早在程序开跑之前，编译器就已经对着代码查好了。
>
> 对应到程序里：书是值；便签是引用（下面马上讲）；登记的主人，就是拥有这个值的那个变量。

### Python：到处都是共享引用

先看 Python。下面的代码做了四件事：建一个列表 `a`；让 `b = a`；往 `b` 里追加一个数；最后打印 `a`。

```python
# Python — everything is a reference, gc cleans up
a = [1, 2, 3]
b = a              # b and a point to the SAME list
b.append(4)
print(a)            # [1, 2, 3, 4] — surprise! a changed too

# Who owns the list? Both a and b reference it.
# The garbage collector frees it when no references remain.
# You never think about this.
```

代码里的注释说的是：在 Python 里，一切皆引用，由垃圾回收器清理。`b = a` 这一行让 `b` 和 `a` 指向**同一个**列表。往 `b` 里追加 `4` 之后，打印 `a` 得到的却是 `[1, 2, 3, 4]`——意外吧，`a` 也跟着变了。

谁拥有这个列表？`a` 和 `b` 都只是引用它。等没有任何引用剩下时，垃圾回收器才把它释放。这件事你从来不用想。

> **📖 名词解释**
> - **引用（reference）**：一张写着“东西在那儿”的便签。它不是数据本身，只是指向数据；照着便签找过去，就能找到那份数据。
> - **共享引用（shared reference）**：好几个名字（比如 `a` 和 `b`）的便签指向同一份数据。在 Python 里，这种情况到处都是。
> - **引用计数（reference counting）**：给每份数据记一个数：“现在有几张便签指着我”。数降到 0，说明没人用了，数据就被释放。
> - **垃圾回收（garbage collection）**：把没人用的数据自动清理掉。Python 的做法是引用计数，再加一个专门处理“互相引用”的垃圾回收器。

### Rust：只有一个主人

同样的开头，换成 Rust：

```rust
// Rust —— 每个值恰好只有一个主人
let a = vec![1, 2, 3];
let b = a;           // 所有权从 a 移动到 b
// println!("{:?}", a); // ❌ 编译错误：值在移动之后又被使用

// a 已经不存在了。b 是唯一的主人。
println!("{:?}", b); // ✅ [1, 2, 3]

// b 离开作用域时，Vec 就被释放。确定的，没有垃圾回收。
```

关键在 `let b = a;` 这一行。它没有复制列表，而是把所有权从 `a` **移动**给了 `b`。从这一刻起，`a` 不再拥有这份列表，连“再看一眼”都不行：那行被注释掉的 `println!` 如果打开，编译器会报错“值在移动之后又被使用”。

所以注释说得很直接：`b` 是唯一的主人。等 `b` 离开作用域，这份 `Vec` 就被释放。什么时候释放是确定的，也不需要垃圾回收。

> **📖 名词解释**
> - **移动（move）**：主人把值交出去。交出去以后，原来的主人就不能再用它，新主人成了唯一的主人。
> - **作用域（scope）**：一个变量“有效”的那段范围，一般从它被定义的那一行开始，到它所在的 `{ }` 结束。“离开作用域”就是走到了这个范围的尽头。
> - **丢弃（drop）**：主人离开作用域时，Rust 自动把它拥有的值清理掉、把内存还回去，也就是前面说的释放。
> - **`Vec`**：Rust 里能变长的列表，和 Python 的 `list` 最像。`vec![1, 2, 3]` 就是新建一个 `Vec`。
> - **确定的（deterministic）**：每次都一样，能提前说准。这里指“什么时候释放”能提前算出来：主人一走，马上释放。

### 所有权的三条规则

下面代码块里的三行不是代码，是原文用文字写的三条规则。代码块不能改，所以照原样留着英文：

```rust
1. Each value has exactly ONE owner variable.
2. When the owner goes out of scope, the value is dropped (freed).
3. Ownership can be transferred (moved) but not duplicated (unless Clone).
```

翻成中文是：

1. 每个值**恰好有一个**主人变量。
2. 主人离开作用域时，这个值就被丢弃（释放）。
3. 所有权可以**转移**（移动），但不能复制（除非用 `Clone`）。

用大白话说：一样东西只登记在一个名字下；这个名字失效了，东西就收走；可以把东西送给别人，但不能凭空变出第二份。第三条留了一个口子：`Clone`。

> **📖 名词解释**
> - **`Clone`**：一个 trait（能力清单），清单上只有一件事——“这种类型可以复制出一份新的”。类型具备这个能力，你就能调用它的 `.clone()` 方法来复制。下一节就会用到。

### 移动语义——最让 Python 开发者吃惊的地方

先看 Python：把列表传给函数，会怎样？

```python
# Python — assignment copies the reference, not the data
def process(data):
    data.append(42)
    # Original list is modified!

my_list = [1, 2, 3]
process(my_list)
print(my_list)       # [1, 2, 3, 42] — modified by process!
```

注释的意思是：在 Python 里，赋值复制的是引用，不是数据。`process` 函数往传进来的列表里追加 `42`，原来的列表就被改了！所以 `process(my_list)` 之后打印 `my_list`，得到 `[1, 2, 3, 42]`——它被 `process` 改掉了。

再看 Rust：

```rust
// Rust —— 把值传给函数时，所有权会移动（对非 Copy 类型而言）
fn process(mut data: Vec<i32>) -> Vec<i32> {
    data.push(42);
    data  // 必须把它返回，才能把所有权交回去！
}

let my_vec = vec![1, 2, 3];
let my_vec = process(my_vec);  // 所有权先移进去，再移回来
println!("{:?}", my_vec);      // [1, 2, 3, 42]

// 或者更好 —— 不移动，改成借用：
fn process_borrowed(data: &mut Vec<i32>) {
    data.push(42);
}

let mut my_vec = vec![1, 2, 3];
process_borrowed(&mut my_vec);  // 暂时借给它用
println!("{:?}", my_vec);       // [1, 2, 3, 42] —— 还是我们的
```

上半段：`process` 接收的是 `Vec<i32>` 本身，所以调用 `process(my_vec)` 时，所有权**移进**了函数。函数改完列表，必须把它返回，所有权才能**移回来**。所以写成 `let my_vec = process(my_vec);`。

下半段是注释里说的“或者更好”的做法：不移动，改成借用。`process_borrowed` 的参数是 `&mut Vec<i32>`，调用时写 `&mut my_vec`。这只是把 `my_vec` 暂时借给函数用，用完自动还回来。所以打印出来是 `[1, 2, 3, 42]`，列表却还是你的。

> **💡 生活比喻**
> 你有一本习题集，想请同学帮你往里面加一道题。
>
> 第一种办法：把书**送**给同学（移动）。书从此归他。他改完得再**送回**给你，书才又是你的。这就是 `process`：所有权移进去，再移回来。
>
> 第二种办法：把书**借**给他（`&mut`）。他改完就还你，书从头到尾都是你的。这就是 `process_borrowed`。
>
> 对应到程序里：书是 `my_vec`；送书是移动；借书是借用，而且“借去改”要写 `&mut`。

> **📖 名词解释**
> - **移动语义（move semantics）**：赋值和传参时的一条规矩——转手的是所有权，不是复制一份。
> - **借用（borrow）**：不拿走所有权，只是暂时借来用。`&` 是借来看看，`&mut` 是借来并且要改。本章后面会细讲。
> - **Copy 类型**：像整数这样简单的类型，赋值时直接复制一份，原变量照样能用。下一节细讲。
> - **`mut`**：写在变量或参数前面，表示“它可以被修改”。

### 把所有权画出来看

下面这张对照图，左边是 Python，右边是 Rust：

```text
Python:                              Rust:

  a ──────┐                           a ──→ [1, 2, 3]
           ├──→ [1, 2, 3]
  b ──────┘                           After: let b = a;

  (a and b share one object)          a  (invalid, moved)
  (refcount = 2)                      b ──→ [1, 2, 3]
                                      (only b owns the data)

  del a → refcount = 1                drop(b) → data freed
  del b → refcount = 0 → freed        (deterministic, no GC)
```

用中文把图说一遍：

- 左边是 Python：`a` 和 `b` 两条线指向同一个列表 `[1, 2, 3]`，也就是 `a` 和 `b` 共享一个对象，引用计数等于 2。`del a` 之后引用计数变成 1；`del b` 之后变成 0，列表被释放。
- 右边是 Rust：一开始 `a` 指向 `[1, 2, 3]`。执行 `let b = a;` 之后，`a` 作废（已经移动），只有 `b` 指向这份数据。`drop(b)` 之后，数据被释放。这是确定的，没有垃圾回收。

图里的 `drop(b)` 是 Rust 自带的一个函数，意思是“现在就不要这个值了”，它会立刻把这个值释放掉。

下面这张图叫**状态图**，把“做到第几步”一格一格画出来：

```mermaid
stateDiagram-v2
    state "Python（引用计数）" as PY {
        [*] --> a_owns: a = [1,2,3]
        a_owns --> shared: b = a
        shared --> b_only: del a (refcount 2→1)
        b_only --> freed: del b (refcount 1→0)
        note right of shared: Both a and b point<br/>to the SAME object
    }
    state "Rust（所有权移动）" as RS {
        [*] --> a_owns2: let a = vec![1,2,3]
        a_owns2 --> b_owns: let b = a (MOVE)
        b_owns --> freed2: b goes out of scope
        note right of b_owns: a is INVALID after move<br/>Compile error if used
    }
```

把图翻译成大白话。

上面一格是 Python（引用计数）：

1. `a = [1,2,3]`：列表归 `a`。
2. `b = a`：两个人共享这个列表。图里的备注说：`a` 和 `b` 指向**同一个**对象。
3. `del a`：引用计数从 2 变成 1。
4. `del b`：引用计数从 1 变成 0，列表被释放。

下面一格是 Rust（所有权移动）：

1. `let a = vec![1,2,3]`：`a` 是主人。
2. `let b = a`：这是一次移动（MOVE）。
3. 移动之后 `a` 作废。图里的备注说：移动之后 `a` 无效，再用它就会编译出错。
4. `b` 离开作用域，数据被释放。

两张图说的是同一件事：Python 靠“数便签”，数到 0 才释放；Rust 靠“认主人”，主人一走就释放。

***

## 移动语义 vs 引用计数 {#move-semantics-vs-reference-counting}

### 复制（Copy）还是移动（Move）

同样是 `let y = x;`，结果要看 `x` 是哪一种类型：

```rust
// 简单类型（整数、浮点数、布尔值、字符）是复制，不是移动
let x = 42;
let y = x;    // x 被复制给 y（两个都有效）
println!("{x} {y}");  // ✅ 42 42

// 数据放在堆上的类型（String、Vec、HashMap）是移动
let s1 = String::from("hello");
let s2 = s1;  // s1 被移动到 s2
// println!("{s1}");  // ❌ 错误：值在移动之后又被使用

// 想明确地复制堆上的数据，就用 .clone()
let s1 = String::from("hello");
let s2 = s1.clone();  // 深拷贝
println!("{s1} {s2}");  // ✅ hello hello（两个都有效）
```

注释说了三件事：

- 整数、浮点数、布尔值、字符这些简单类型，赋值时是**复制**：`y` 拿到一份副本，`x` 和 `y` 都还能用。
- `String`、`Vec`、`HashMap` 这些“数据放在堆上”的类型，赋值时是**移动**：`s1` 移动到 `s2` 之后，再用 `s1` 就报错。
- 想明确地复制堆上的数据，就用 `.clone()`。这是深拷贝：复制之后 `s1` 和 `s2` 都能用，各是一份。

> **💡 生活比喻**
> 一个整数，就像写在纸条上的电话号码。谁要，就抄一份给他。抄完你手里那张还在，两张互不影响。这是复制。
>
> 一个 `String` 或 `Vec`，变量里装的更像一张**提货单**：数据本身存在仓库里，变量只记着“货在哪儿、有多少”。把提货单给别人，货就归他了；你这张作废，不能再拿它去提货。这是移动。
>
> 你也想留一份怎么办？那就真的再备一批一模一样的货，另开一张提货单。这是 `.clone()`（深拷贝）。
>
> 对应到程序里：电话号码是 Copy 类型；提货单是 `String`、`Vec` 这样的变量；仓库是堆；再备一批货是 `.clone()`。

> **📖 名词解释**
> - **堆（heap）和栈（stack）**：栈是手边的文具盒，拿取快、空间小、用完即收；堆是仓库，空间大，但要登记、找起来慢一点。`String`、`Vec` 的数据放在堆上，变量里只记着“放在哪儿、有多长”。
> - **Copy 类型**：赋值时直接复制一份的类型，比如整数、浮点数、布尔值、字符。它们很简单，复制一份不费事。
> - **Move 类型**：赋值时转移所有权的类型，比如 `String`、`Vec`、`HashMap`。
> - **深拷贝（deep copy）**：不只复制“放在哪儿”这条记录，连堆上的数据本身也复制一份。`.clone()` 做的就是这件事。
> - **`String`**：Rust 里可以变长的文字类型，数据存在堆上。
> - **`HashMap`**：Rust 里的“字典”，和 Python 的 `dict` 对应：给一个键，查一个值。

### Python 开发者脑子里的对照表

下面这段文字是一张对照表，左栏是 Python，右栏是 Rust：

```text
Python:                    Rust:
─────────                  ─────
int, float, bool           Copy types (i32, f64, bool, char)
→ shared refs to immutable  → bitwise copied on assignment
  objects (no real copy)     (always independent values)
                           (Note: Python caches small ints; Rust copies are always predictable)

list, dict, str            Move types (Vec, HashMap, String)
→ shared reference         → ownership transfer (different behavior!)
→ gc cleans up             → owner drops data
→ clone with list(x)       → clone with x.clone()
   or copy.deepcopy(x)
```

用中文把表说一遍：

- 左栏的 `int`、`float`、`bool`，对应右栏的 Copy 类型（`i32`、`f64`、`bool`、`char`）。
  - Python：它们是指向不可变对象的共享引用，并没有真正复制。
  - Rust：赋值时按位复制，得到的永远是各自独立的值。
  - 注意：Python 会缓存小的整数；Rust 的复制永远可以预测。
- 左栏的 `list`、`dict`、`str`，对应右栏的 Move 类型（`Vec`、`HashMap`、`String`）。
  - Python：共享引用，由垃圾回收清理；要复制，用 `list(x)` 或 `copy.deepcopy(x)`。
  - Rust：所有权转移（行为不一样！），主人丢弃时数据跟着释放；要复制，用 `x.clone()`。

> **📖 名词解释**
> - **不可变对象（immutable object）**：建好以后内容不会再变的对象。Python 里的数字就是这样。
> - **按位复制（bitwise copy）**：把变量里的内容原样照抄一份，一个比特都不差。
> - **缓存（cache）**：提前把常用的东西准备好，下次直接拿来用，不用重做。
> - **`i32`、`f64`、`bool`、`char`**：Rust 里的整数、小数（浮点数）、布尔值、单个字符，大致对应 Python 的 `int`、`float`、`bool`。

### Python 的共享模型什么时候会惹出 bug

先看一段 Python：

```python
# Python — accidental aliasing
def remove_duplicates(items):
    seen = set()
    result = []
    for item in items:
        if item not in seen:
            seen.add(item)
            result.append(item)
    return result

original = [1, 2, 2, 3, 3, 3]
alias = original          # Alias, NOT a copy
unique = remove_duplicates(alias)
# original is still [1, 2, 2, 3, 3, 3] — but only because we didn't mutate
# If remove_duplicates modified the input, original would be affected too
```

代码和注释的意思是：这里出现了“意外的别名”。`remove_duplicates` 函数把重复的数去掉，返回一个**新**列表，并没有改动传进来的列表。`alias = original` 建立的是一个**别名**，不是副本：两个名字指向同一个列表。所以 `original` 还是 `[1, 2, 2, 3, 3, 3]`，但这只是因为我们没有去修改它。要是 `remove_duplicates` 修改了传进来的列表，`original` 也会跟着变。

Rust 的写法是这样的：

```rust
use std::collections::HashSet;

// Rust —— 所有权防止意外的别名
fn remove_duplicates(items: &[i32]) -> Vec<i32> {
    let mut seen = HashSet::new();
    items.iter()
        .filter(|&&item| seen.insert(item))
        .copied()
        .collect()
}

let original = vec![1, 2, 2, 3, 3, 3];
let unique = remove_duplicates(&original); // 只是借用 —— 不能修改
// original 保证没有变化 —— 编译器不允许通过 & 去修改
```

函数做的事和 Python 版一样：用一个 `HashSet`（不允许有重复元素的集合）记下见过的数，只保留第一次出现的，再收集（`.collect()`）成一个新的 `Vec` 返回。

关键在参数和调用。参数是 `&[i32]`，调用时写 `&original`，这只是一个只读借用。函数拿到了“看一眼”的权限，没有拿到改它的权限。所以 `original` 保证没被改动：想通过 `&` 去修改数据，编译器根本不让你过。

> **📖 名词解释**
> - **别名（alias）**：同份数据的另一个名字。两个名字指向同一份数据时，改了一个，另一个也跟着变，很容易出其不意。
> - **切片（slice）**：借来的一段连续的元素，写成 `&[i32]` 这样的形式，这里只能读。`&original` 的意思是“把 `original` 借出去，当成一段可以读的序列”。
> - **`HashSet`**：不存重复元素的集合，和 Python 的 `set` 对应。`seen.insert(item)` 会试着把 `item` 放进去：以前没见过，放成功，返回 `true`；已经有了，就返回 `false`。

***

## 借用与生命周期 {#borrowing-and-lifetimes}

### 借用 = 借书

下面这个代码块里不是代码，是原文写的一段比喻。代码块不能改，所以照原样留着英文：

```rust
Think of ownership like a physical book:

Python:  Everyone has a photocopy (shared references + GC)
Rust:    One person owns the book. Others can:
         - &book     = look at it (immutable borrow, many allowed)
         - &mut book = write in it (mutable borrow, exclusive)
         - book      = give it away (move)
```

翻成中文是：

把所有权想成一本实实在在的书：

- Python：每个人都有一份复印件（共享引用 + 垃圾回收）。
- Rust：这本书只属于一个人。其他人可以：
  - `&book` = 拿来看看（不可变借用，可以同时有很多个）
  - `&mut book` = 在上面写字（可变借用，独占）
  - `book` = 把书送人（移动）

> **💡 生活比喻**
> 这是一本很贵的绝版书，全班只有一本。
>
> 只想看内容的人，可以同时围着它看。人再多也不要紧，因为大家都只是看，谁也弄不坏它。这是不可变借用。
>
> 要在书上做笔记的人，必须独占它。他在写的时候，别人既不能看也不能写。这是可变借用。
>
> 把书直接送人，书就彻底换了主人。这是移动。
>
> 对应到程序里：书是值；`&book` 是不可变借用，写成 `&T`；`&mut book` 是可变借用，写成 `&mut T`；直接把 `book` 交出去是移动。

### 借用规则

先用一张流程图把规则画出来：

```mermaid
flowchart TD
    R["借用规则"] --> IMM["✅ 很多个 &T<br/>（共享/不可变）"]
    R --> MUT["✅ 一个 &mut T<br/>（独占/可变）"]
    R --> CONFLICT["❌ &T + &mut T<br/>（绝不能同时存在）"]
    IMM --> SAFE["很多个读者，安全"]
    MUT --> SAFE2["只有一个写者，安全"]
    CONFLICT --> ERR["编译错误！"]
    style IMM fill:#d4edda
    style MUT fill:#d4edda
    style CONFLICT fill:#f8d7da
    style ERR fill:#f8d7da,stroke:#dc3545
```

图的意思是：

- 可以有很多个 `&T`（共享、不可变的借用）：很多个读者同时读，安全。
- 可以有一个 `&mut T`（独占、可变的借用）：只有一个写者，安全。
- 不能让 `&T` 和 `&mut T` 同时存在：这是冲突，会编译出错！

规则落到代码上是这样：

```rust
// 规则 1：你可以有很多个不可变借用，或者一个可变借用（不能两者都有）

let mut data = vec![1, 2, 3];

// 多个不可变借用 —— 没问题
let a = &data;
let b = &data;
println!("{:?} {:?}", a, b);  // ✅

// 可变借用 —— 必须独占
let c = &mut data;
c.push(4);
// println!("{:?}", a);  // ❌ 错误：可变借用还存在时，不能使用不可变借用

// 这在编译期就防止了数据竞争！
// Python 没有对应的东西 —— 所以在 Python 里，一边遍历字典一边修改它，会在运行时崩溃。
```

对照着看：

- `let a = &data;` 和 `let b = &data;` 是两个不可变借用。它们同时存在，没问题。
- `let c = &mut data;` 是一个可变借用。它必须独占：它还在用的时候，再去碰 `a` 那个不可变借用就是错误。被注释掉的那行 `println!` 如果打开，报的就是这个错。

注释里最后两句是重点：这条规则在**编译期**就把数据竞争挡住了。Python 没有对应的东西。所以在 Python 里，一边遍历字典一边修改它，要到程序跑起来时才会崩溃。

> **📖 名词解释**
> - **不可变借用（immutable borrow，`&T`）**：借来只能看、不能改。可以同时有很多个。
> - **可变借用（mutable borrow，`&mut T`）**：借来可以改。同一时刻只能有一个，而且它还在用的时候，别的借用都不能用。
> - **借用检查器（borrow checker）**：编译器里专门检查这些规则的“检查员”。规则没过，程序就编译不过。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。
> - **数据竞争（data race）**：两个或更多线程同时碰同一份数据，其中至少一个在写，又没有任何保护。谁先谁后说不准，结果就可能出错。

### 生命周期——简单入门

借用还带出一个问题：借来的东西能用多久？这就是生命周期要回答的：

```rust
// 生命周期回答的问题是：“这个引用能活多久？”
// 通常编译器会自动推断。你很少需要亲手写出来。

// 简单的情况 —— 编译器自己处理：
fn first_word(s: &str) -> &str {
    s.split_whitespace().next().unwrap_or("")
}
// 编译器知道：返回的 &str 和输入的 &str 活得一样长

// 需要明确写出生命周期的时候（很少见）：
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}
// 'a 的意思是：“返回值和两个输入活得一样长”
```

注释的意思是：

- 生命周期回答的问题是：“这个引用能活多久？”
- 通常编译器会自己推断，你很少需要亲手写出来。
- `first_word` 是简单的情况，编译器自己处理：它知道，返回的那个 `&str` 和传进来的 `&str` 活得一样长。
- `longest` 是少见的、需要你亲手写的情况。`'a` 是一个标记，意思是：返回值和两个输入活得一样长。

> **📖 名词解释**
> - **生命周期（lifetime）**：给“借用关系能维持多久”做的标记，保证借来的东西还在用时不会被主人扔掉。
> - **生命周期标注（lifetime annotation）**：你亲手写在代码里的生命周期标记，比如 `'a`。它用来说明几个引用之间的关系。
> - **`&str`**：借来的一段文字。`first_word` 用 `split_whitespace()` 按空白切开文字，取出第一段。
> - **推断（infer）**：编译器自己想出来，不用你写。

> **给 Python 开发者的话**：一开始不用为生命周期担心。需要写的时候，编译器会告诉你；而且 95% 的情况下它会自动推断。可以把**生命周期标注**想成提示：编译器自己理不清几个引用之间的关系时，你就给它一点提示。

***

## 智能指针 {#smart-pointers}

有些时候，“只有一个主人”这条规矩管得太死。为了应付这些情况，Rust 准备了智能指针。它们更接近 Python 的引用模型——不过要用它们，必须由你自己明明白白地选。

> **📖 名词解释**
> - **指针（pointer）**：一张记着“东西放在哪儿”的地址条。照着它找过去，就能找到那份数据。
> - **智能指针（smart pointer）**：带额外管理功能的收纳盒，比如自动清理、数有几人在用。
> - **分配（allocation）**：在内存里给数据找一块地方放。“放在堆上”就是分配的一种。
> - **自选（opt-in）**：默认不开，要你自己动手选用才生效。

```rust
// Box<T> —— 数据放在堆上，只有一个主人（和 Python 平时的分配方式差不多）
let boxed = Box::new(42);  // 放在堆上的 i32

// Rc<T> —— 引用计数（就像 Python 的引用计数！）
use std::rc::Rc;
let shared = Rc::new(vec![1, 2, 3]);
let clone1 = Rc::clone(&shared);  // 引用计数加 1
let clone2 = Rc::clone(&shared);  // 引用计数加 1
// 三个名字指向同一个 Vec。三个都丢弃后，Vec 才被释放。
// 和 Python 的引用计数类似，但 Rc 不会处理循环引用 ——
// 要用 Weak<T> 来打破循环（Python 的 GC 会自动处理循环）

// Arc<T> —— 原子引用计数（给多线程代码用的 Rc）
use std::sync::Arc;
let thread_safe = Arc::new(vec![1, 2, 3]);
// 要跨线程共享时就用 Arc（Rc 只能在单线程里用）

// RefCell<T> —— 运行时才检查借用（像 Python 那种“怎么都行”的模式）
use std::cell::RefCell;
let cell = RefCell::new(42);
*cell.borrow_mut() = 99;  // 运行时的可变借用（如果重复借用，就会 panic）
```

逐个看注释：

- `Box::new(42)`：把 `42` 放到堆上，主人只有一个。这和 Python 平时的分配方式差不多。
- `Rc::new` 建一个带引用计数的盒子。`Rc::clone(&shared)` 让计数加 1。三个名字指向同一个 `Vec`，等三个都丢弃了，`Vec` 才被释放。这很像 Python 的引用计数。但 `Rc` **不会**处理循环引用，要用 `Weak<T>` 来打破循环。Python 的垃圾回收器会自动处理循环。
- `Arc::new` 是原子引用计数，相当于给多线程代码用的 `Rc`。要跨线程共享，就用 `Arc`；`Rc` 只能在单线程里用。
- `RefCell::new(42)` 把借用检查挪到了运行时。`*cell.borrow_mut() = 99;` 是在运行时做一个可变借用。要是重复借用，程序就会 panic。这像 Python 那种“怎么都行”的模式。

> **📖 名词解释**
> - **`Box<T>`**：一个收纳盒，把值 `T` 放到堆上。主人还是只有一个。
> - **`Rc<T>`**：几个人共用一件东西，上面记着“现在有几人在用”，最后一个走的人负责关灯。Rc 是 reference counted，引用计数。
> - **`Arc<T>`**：能跨线程用的 `Rc`。Arc 是 atomic reference counting，原子引用计数。“原子”的意思是：改“几人在用”这个数的动作不会被两个线程同时改乱。
> - **`RefCell<T>`**：一个收纳盒，借用规则的检查从编译期挪到了运行时。违反规则时，不是编译报错，而是程序 panic。
> - **`Weak<T>`**：`Rc` 的“弱”版本。它也指向共享的数据，但不增加“几人在用”的计数，所以能用来打破循环。
> - **引用循环（cycle）**：A 引用 B，B 又引用 A，或者绕一个更大的圈。每一方都被别人“用着”，计数永远到不了 0，数据永远放不掉。
> - **单线程 / 多线程**：单线程是只有一个工人在干活；多线程是几个工人一起干。
> - **panic**：程序出错后直接停下来，并打印一条错误信息。

### 每一种什么时候用

下面这张表，把每种智能指针和 Python 里的对应做法放在一起：

| 智能指针 | 对应 Python 里的什么 | 什么时候用 |
|---------------|----------------|----------|
| `Box<T>` | 普通的对象分配 | 大块数据、递归类型、trait 对象 |
| `Rc<T>` | Python 默认的引用计数 | 共享所有权，单线程 |
| `Arc<T>` | 线程安全的引用计数 | 共享所有权，多线程 |
| `RefCell<T>` | Python 的“想改就改” | 内部可变性（逃生舱） |
| `Rc<RefCell<T>>` | Python 平时的对象模型 | 共享 + 可修改（图结构） |

> **📖 名词解释**
> - **递归类型（recursive type）**：类型里装着同一种类型的东西，比如链表的一个结点里装着下一个结点。
> - **trait 对象（trait object）**：第 10 章讲 trait 时会讲到的一种写法，这里知道名字就行。
> - **内部可变性（interior mutability）**：别人只是“借来看看”，你却能改盒子里面的内容。`RefCell` 提供的就是这种本领。
> - **逃生舱（escape hatch）**：规则太严时留的一个后门，实在需要时可以从这里出去。
> - **图结构（graph structure）**：像人脉网那样的数据，每个结点连着好几个结点，还可能绕成圈。
> - **循环回收器（cycle collector）**：垃圾回收器里专门找“互相引用、绕成圈”的数据的那一部分。Python 有，Rust 的 `Rc` 没有。
> - **`Mutex`**：一间一次只能进一个人的房间：进去拿钥匙（加锁），出来把钥匙还回去（解锁）。第 13 章细讲。

> **关键洞察**：`Rc<RefCell<T>>` 能给你 Python 那样的效果（数据共享，又能修改），但你必须明确地选用它。Rust 的默认做法（拥有、移动）更快，也省掉了引用计数的开销。对于带循环的图状结构，用 `Weak<T>` 打破引用环——和 Python 不同，Rust 的 `Rc` 没有循环回收器。

> 📌 **另请参阅：** [第 13 章 — 并发](ch13-concurrency.md) 讲的是多线程共享状态时用的 `Arc<Mutex<T>>`。

---

## 练习

<details>
<summary><strong>🏋️ 练习：找出借用检查器的错误</strong>（点击展开）</summary>

**挑战**：下面的代码里有 3 个借用检查器错误。把每一个都找出来，并且不用 `.clone()` 就把它们修好：

```rust
fn main() {
    let mut names = vec!["Alice".to_string(), "Bob".to_string()];
    let first = &names[0];
    names.push("Charlie".to_string());
    println!("First: {first}");

    let greeting = make_greeting(names[0]);
    println!("{greeting}");
}

fn make_greeting(name: String) -> String {
    format!("Hello, {name}!")
}
```

这段代码想做的事：建一个名单，记下第一个名字，往名单里再加一个名字，最后跟第一个名字打招呼。先自己找一找、改一改，再展开看答案。

<details>
<summary>🔑 参考答案</summary>

```rust
fn main() {
    let mut names = vec!["Alice".to_string(), "Bob".to_string()];
    let first = &names[0];
    println!("First: {first}"); // 先用掉借用，再去修改
    names.push("Charlie".to_string()); // 现在安全了 —— 没有还活着的不可变借用

    let greeting = make_greeting(&names[0]); // 传引用，不传所有权
    println!("{greeting}");
}

fn make_greeting(name: &str) -> String { // 接收 &str，而不是 String
    format!("Hello, {name}!")
}
```

**修好的错误**：
1. **不可变借用 + 修改**：`first` 借用了 `names`，接着 `push` 又去修改它。修法：先使用 `first`，再 `push`。
2. **从 `Vec` 里移出去**：`names[0]` 想把一个 `String` 从 `Vec` 里移走（不允许）。修法：用 `&names[0]` 来借用。
3. **函数拿走了所有权**：`make_greeting(String)` 会把这个值消耗掉。修法：改成接收 `&str`。

三处修法是同一个思路：不需要所有权的时候，就借用，不拿走。

</details>
</details>

***
