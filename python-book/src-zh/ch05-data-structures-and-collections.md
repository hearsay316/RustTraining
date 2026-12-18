## 元组和解构 {#tuples-and-destructuring}

> **你将学到什么：** Rust 的元组和 Python 的元组有什么不同；数组和切片；结构体（Rust 里用来代替类的东西）；`Vec<T>` 和 `list` 的对比；`HashMap<K,V>` 和 `dict` 的对比；
> 还有给业务数据建模时用的新类型包装写法（newtype pattern）。
>
> **难度：** 🟢 入门

这一章讲的是**数据结构和集合**（data structures and collections）：Rust 里怎样存放一组数据。书里每讲一样，都先摆出 Python 的写法，再对照 Rust 的写法。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **元组（tuple）**：把几个值按顺序捆成的一份。里面的值不起名字，靠“第几个”来认。
> - **解构（destructuring）**：把捆在一起的一组值一次拆开，分别放进几个变量。Python 里管这个叫拆包（unpacking）。
> - **数组（array）**：一排长度固定的格子，只能装同一种类型的东西。
> - **切片（slice）**：望向数组（或 `Vec`）里某一段的一扇“窗户”。它只是指着原来的数据，不另复制一份。
> - **结构体（struct）**：一张登记表，表上的每一栏都有名字。Rust 用它来代替 Python 的类（class）。
> - **集合（collection）**：用来装一堆数据的类型。列表、字典都是集合。
> - **`Vec<T>`**：可以变长的一排格子，和 Python 的 `list` 最像。
> - **`HashMap<K,V>`**：拿“键”查“值”的表，和 Python 的 `dict` 对应。
> - **新类型包装（newtype pattern）**：给一个现成的类型套上一层新名字，让它变成一个独立的新类型。开头的“给业务数据建模”（domain modeling）是说：用类型把业务里的一个个概念表示出来。（译注：这个名字本章正文没有展开讲。）

先打个比方。

> **💡 生活比喻**
> 元组像一张按固定顺序填写的小票：上面不印栏目名，只按位置写。比如第一栏写商品，第二栏写数量，第三栏写单价。读票的人只要记住每一栏是什么就行。拆包，就是把票上的三栏分别抄到三张便利贴上，一张贴对应一个变量。
>
> 对应到程序里：小票是元组；票上的栏是元组里的位置；三张便利贴是 `x`、`y` 这样的变量。

### Python 的元组

```python
# Python — tuples are immutable sequences
point = (3.0, 4.0)
x, y = point                    # Unpacking
print(f"x={x}, y={y}")

# Tuples can hold mixed types
record = ("Alice", 30, True)
name, age, active = record

# Named tuples for clarity
from typing import NamedTuple

class Point(NamedTuple):
    x: float
    y: float

p = Point(3.0, 4.0)
print(p.x)                      # Named access
```

这段 Python 代码里的注释说的是：

- 元组是不会变的（immutable）序列。`point = (3.0, 4.0)` 是一个装着两个小数的元组。
- `x, y = point` 是拆包：一次把两个值分给两个变量。接着打印出 `x=3.0, y=4.0`。
- 元组里可以混着放不同的类型：`record = ("Alice", 30, True)` 里依次是一段文字、一个整数、一个布尔值。
- 为了看得更清楚，可以用命名元组 `NamedTuple`：给每个位置起名字。之后就能用 `p.x` 这种按名字取值的写法。

### Rust 的元组

```rust
// Rust —— 元组的长度固定、每个位置都有类型，可以装不同的类型
let point: (f64, f64) = (3.0, 4.0);
let (x, y) = point;              // 解构（和 Python 的拆包是一回事）
println!("x={x}, y={y}");

// 混合类型
let record: (&str, i32, bool) = ("Alice", 30, true);
let (name, age, active) = record;

// 按编号取值（和 Python 不同，Rust 用 .0 .1 .2 这种写法）
let first = record.0;            // "Alice"
let second = record.1;           // 30

// Python: record[0]
// Rust:   record.0      ← 用点号加编号，不是方括号加下标
```

> **📖 名词解释**
> - **元组的类型写法**：把每个位置的类型按顺序写在圆括号里。`(f64, f64)` 是“两个小数”；`(&str, i32, bool)` 是“一段借来的文字、一个整数、一个布尔值”。
> - **`f64`、`i32`、`bool`、`&str`**：第 3 章见过的几种类型：小数、整数、布尔值（真或假）、借来的一段文字。

### 什么时候用元组，什么时候用结构体

> **💡 生活比喻**
> 还是那张小票。元组是一张不印栏目名的小票：你得自己记住“第 1 栏是 x，第 2 栏是 y”。栏数少、随手用一下，没问题。
> 结构体是一张印好了栏目名的登记表：每一栏前面写着“宽”“高”，谁来看都不会认错。
>
> 对应到程序里：小票上的栏是元组里的位置；登记表上印着名字的栏，是结构体的字段。

```rust
// 元组：随手归成一组、函数的返回值、临时的值
fn min_max(data: &[i32]) -> (i32, i32) {
    (*data.iter().min().unwrap(), *data.iter().max().unwrap())
}
let (lo, hi) = min_max(&[3, 1, 4, 1, 5]);

// 结构体：字段有名字、意图清楚、可以带方法
struct Point { x: f64, y: f64 }

// 经验法则：
// - 2 到 3 个同类型字段 → 用元组就行
// - 需要给字段起个名字  → 用结构体
// - 需要能带自己的方法  → 用结构体
// （和 Python 里的建议一样：tuple、namedtuple、dataclass 该选谁）
```

***

## 数组和切片

先打个比方。

> **💡 生活比喻**
> Python 的列表像一个能随时往后加格子的格子柜：想放几格放几格，数字、文字混着放也行。
> Rust 的数组像一个格子数定死的格子柜：有几格就是几格，只放同一种东西，不能往后再加格子。
> Rust 的切片像一扇只框住其中几格的小窗：透过它，你只看得到柜子里第 2 到第 4 格的东西。东西还在柜子里，窗上不另放一份。
>
> 对应到程序里：能加格子的柜子是 `list`；格子数定死的柜子是数组；小窗是切片，它是借来（borrow）看一眼原数据的“窗户”。原文把这样的“窗户”叫视图（view）。

### Python 的列表 vs Rust 的数组

```python
# Python — lists are dynamic, heterogeneous
numbers = [1, 2, 3, 4, 5]       # Can grow, shrink, hold mixed types
numbers.append(6)
mixed = [1, "two", 3.0]         # Mixed types allowed
```

Python 这边的注释说的是：列表是动态的，能装不同的类型。`numbers.append(6)` 能让它变长，它也能缩短。`mixed = [1, "two", 3.0]` 把一个整数、一段文字和一个小数放在一起，也没问题。

```rust
// Rust 有两种东西，一种大小固定，一种可以变长：

// 1. 数组（array）—— 大小固定，放在栈上（Python 里没有对应的东西）
let numbers: [i32; 5] = [1, 2, 3, 4, 5]; // 大小是类型的一部分！
// numbers.push(6);  // ❌ 数组不能变长

// 把所有元素初始化成同一个值：
let zeros = [0; 10];            // [0, 0, 0, 0, 0, 0, 0, 0, 0, 0]

// 2. 切片（slice）—— 望向数组或 Vec 的一扇“窗户”（像 Python 的切片，不过是借来的）
let slice: &[i32] = &numbers[1..4]; // [2, 3, 4] —— 是一个引用，不是复制！

// Python: numbers[1:4] 会造出一个新列表（复制一份）
// Rust:   &numbers[1..4] 只是开一扇“窗户”（不复制，不分配内存）
```

> **📖 名词解释**
> - **栈（stack）和堆（heap）**：栈是手边的文具盒，拿取快、空间小、用完即收；堆是仓库，空间大，但要登记、找起来慢一点。注释说数组“放在栈上”，就是说它的数据就待在手边的文具盒里。
> - **分配（allocation）**：去仓库（堆）登记一块地方来放数据。注释说切片“不分配”，是说它不用去仓库登记新地方，只是指着原来的数据。
> - **大小是类型的一部分**：`[i32; 5]` 的意思是“5 个 `i32`”，数字 5 就写在类型里。所以长度是 5 的数组和长度是 10 的数组，是两种不同的类型。
> - **引用（reference）**：一张写着“东西在哪里”的便签，顺着它找过去，就是原来的东西。切片就是一种引用，所以说它“不是复制”。

### 实际对比

> **💡 生活比喻**
> Python 的切片像拿去复印：`data[:3]` 复印出一份新的三页，复印件是另一份纸。
> Rust 的切片像开在原件上的一扇小窗：窗上写着“第 1 页到第 3 页”。透过窗看到的是原件，一页都没有复印。
>
> 对应到程序里：复印件是 Python 切出来的新列表；小窗是 Rust 的切片，也就是一个引用。

```python
# Python slicing — creates copies
data = [10, 20, 30, 40, 50]
first_three = data[:3]          # New list: [10, 20, 30]
last_two = data[-2:]            # New list: [40, 50]
reversed_data = data[::-1]      # New list: [50, 40, 30, 20, 10]
```

这段 Python 代码里，每一种切片都造出了一个新列表：

- `data[:3]`：从头取 3 个，得到 `[10, 20, 30]`。
- `data[-2:]`：用负数下标从后往前数，取最后 2 个，得到 `[40, 50]`。
- `data[::-1]`：步长是 -1，整个倒过来，得到 `[50, 40, 30, 20, 10]`。

```rust
// Rust 切片 —— 得到的是“窗户”（引用）
let data = [10, 20, 30, 40, 50];
let first_three = &data[..3];         // &[i32]，从窗户里看到的：[10, 20, 30]
let last_two = &data[3..];            // &[i32]，从窗户里看到的：[40, 50]

// 不能用负数下标 —— 要用 .len()
let last_two = &data[data.len()-2..]; // &[i32]，从窗户里看到的：[40, 50]

// 反转：用迭代器
let reversed: Vec<i32> = data.iter().rev().copied().collect();
```

> **📖 名词解释**
> - **迭代器（iterator）**：一条传送带，每次吐出一个元素，直到没有为止。最后一行代码是这么读的：`data.iter()` 把数组里的元素放上传送带；`.rev()` 让传送带倒着送；`.copied()` 把送出来的每个值复制一份；`.collect()` 把结果收进一个新的 `Vec`。

***

## 结构体和类的对比 {#structs-vs-classes}

> **💡 生活比喻**
> Python 的类像一张登记表，后面钉着一页“使用说明”：表上有栏目（宽、高），说明上写着这张表能办的事（算面积、算周长、放大）。
> Rust 把这两样分开写：结构体是登记表，只写有哪些栏目；`impl` 块是使用说明，写着这张表能办的事。
>
> 对应到程序里：栏目是字段；使用说明上的每一条是方法，也就是一个函数。

### Python 的类

```python
# Python — class with __init__, methods, properties
from dataclasses import dataclass

@dataclass
class Rectangle:
    width: float
    height: float

    def area(self) -> float:
        return self.width * self.height

    def perimeter(self) -> float:
        return 2.0 * (self.width + self.height)

    def scale(self, factor: float) -> "Rectangle":
        return Rectangle(self.width * factor, self.height * factor)

    def __str__(self) -> str:
        return f"Rectangle({self.width} x {self.height})"

r = Rectangle(10.0, 5.0)
print(r.area())         # 50.0
print(r)                # Rectangle(10.0 x 5.0)
```

这段 Python 代码用 `@dataclass` 定义了一个长方形类 `Rectangle`。开头的注释说，这是一个带 `__init__`、方法和属性的类。它有两个字段：`width`（宽）和 `height`（高）。方法有四个：

- `area` 算面积；
- `perimeter` 算周长；
- `scale` 按给定的倍数放大，返回一个新的长方形；
- `__str__` 规定把这个对象打印出来时显示什么文字。

写上 `@dataclass`，Python 就会自动替你生成 `__init__`。最后两行先打印面积 `50.0`，再打印整个对象，得到 `Rectangle(10.0 x 5.0)`。

### Rust 的结构体

```rust
// Rust —— 结构体 + impl 块（没有继承！）
#[derive(Debug, Clone)]
struct Rectangle {
    width: f64,
    height: f64,
}

impl Rectangle {
    // “构造函数” —— 关联函数（参数里没有 self）
    fn new(width: f64, height: f64) -> Self {
        Rectangle { width, height }   // 字段简写：名字对得上时可以只写一次
    }

    fn area(&self) -> f64 {
        self.width * self.height
    }

    fn perimeter(&self) -> f64 {
        2.0 * (self.width + self.height)
    }

    fn scale(&self, factor: f64) -> Rectangle {
        Rectangle::new(self.width * factor, self.height * factor)
    }
}

// Display trait = Python 的 __str__
impl std::fmt::Display for Rectangle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Rectangle({} x {})", self.width, self.height)
    }
}

fn main() {
    let r = Rectangle::new(10.0, 5.0);
    println!("{}", r.area());    // 50.0
    println!("{}", r);           // Rectangle(10 x 5)
}
```

> **📖 名词解释**
> - **`impl` 块**：专门写“这个类型有哪些方法”的一段代码。`impl Rectangle { ... }` 读作“给 `Rectangle` 实现……”。
> - **关联函数（associated function）**：写在 `impl` 块里、第一个参数不是 `self` 的函数。它不针对某一个具体的长方形，所以调用时要写 `Rectangle::new(...)`，也就是“类型名加两个冒号”。Rust 没有专门的“构造函数”关键字，大家习惯把这样的函数叫 `new`。
> - **`Self`**：在 `impl` 块里代表“当前这个类型”，这里就是 `Rectangle`。
> - **`#[derive(Debug, Clone)]`**：请编译器自动给 `Rectangle` 实现两张能力清单。`Debug` 管的是“用 `{:?}` 打印时能看到里面的字段”；`Clone` 管的是“可以复制出一份新的”。
> - **`Display` trait**：规定“用 `{}` 打印时显示成什么文字”的能力清单，作用相当于 Python 的 `__str__`。

```mermaid
flowchart LR
    subgraph Python ["Python 对象（在堆上）"]
        PH["PyObject 头部<br/>（引用计数 + 类型指针）"] --> PW["width: float 对象"]
        PH --> PHT["height: float 对象"]
        PH --> PD["__dict__"]
    end
    Python ~~~ Rust
    subgraph Rust ["Rust 结构体（在栈上）"]
        RW["width: f64<br/>（8 字节）"] --- RH["height: f64<br/>（8 字节）"]
    end
    style Python fill:#ffeeba
    style Rust fill:#d4edda
```

这张图左右对照，画的是同一个长方形在两种语言里各占多少地方：

- 左边是 Python 的对象，放在堆上。它先有一个头部，记着引用计数和类型指针。宽和高并不直接放在对象里，而是各是另外一个 float 对象，由头部用箭头指过去。旁边还挂着一个 `__dict__`。
- 右边是 Rust 的结构体，放在栈上。宽和高紧挨着放在一起，中间用一条线连着，各占 8 个字节。

> **📖 名词解释**
> - **引用计数（refcount，reference count）**：给每份数据记一个数：“现在有几张便签指着我”。数降到 0，说明没人用了，Python 就把它占的内存收回去。
> - **指针（pointer）**：一张写着“东西放在哪里”的便签，顺着上面的地址去找，就能找到东西本身。类型指针（type ptr）指向的是“这个东西属于哪一种类型”的说明。
> - **`__dict__`**：Python 对象背后的小账本，记着这个对象的各个属性各是多少，比如宽和高。
> - **字节（byte）**：计量内存大小的单位。图里的 `f64` 是小数类型，一个占 8 个字节。
> - **间接（indirection）**：数据不直接放在这儿，这儿只留一张“去别处找”的地址便签，找的时候要先绕一步。Python 的宽和高要顺着箭头去找，这就是间接。Rust 的宽和高直接放在结构体里，所以说“没有间接层”。
> - **垃圾回收器（garbage collector，简称 GC）**：Python 里自动打扫内存的“管理员”。它盯着哪些数据已经没人用了，再悄悄把它们占的内存收回去。堆上要收拾的东西越多，它越忙，这就叫 GC 压力。Rust 没有垃圾回收器。

> **内存小知识**：一个 Python 的 `Rectangle` 对象，有一个 56 字节的头部，外加几个单独分配在堆上的 float 对象。一个 Rust 的 `Rectangle` 正好是 16 个字节，就放在栈上——没有间接层，也不给垃圾回收添负担。
>
> 📌 **另请参阅**：[第 10 章——trait 和泛型](ch10-traits-and-generics.md)，讲的是怎样给你自己的结构体实现 `Display`、`Debug` 这类 trait，以及运算符重载。

### 关键对照：Python 的双下划线方法 → Rust 的 trait

**双下划线方法**（dunder methods）是 Python 里名字两边各带两个下划线的方法，比如 `__str__`。“dunder” 是 double underscore（双下划线）的简称。下表左边是 Python 的方法，中间是 Rust 里对应的东西，右边是用途。

> **📖 名词解释**
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。一个类型把清单上的事都做到了，就叫“实现了这个 trait”。
> - **派生（derive）**：在类型上方写一行 `#[derive(...)]`，请编译器按最常见的写法自动替你把清单上的事做好，不用自己手写。
> - **可哈希（hashable）**：能被算出一个固定“指纹”（哈希值）的东西。想当 `dict` 的键，或者想放进 `HashSet`，都得先满足这一条。
> - **`HashSet`**：Rust 的一种集合：只放东西，不配对应的值，同一个东西不会重复出现，相当于 Python 的 `set`。
> - **RAII**：一条规矩——东西归谁，谁用完（离开作用域）时自动收拾干净。在 Rust 里，这靠 `Drop` trait 来做：它是一张“东西被扔掉之前怎么善后”的清单。
> - **上下文管理器的两步约定**：Python 的 `with` 语句背后分两步：进去时调用 `__enter__`，出来时调用 `__exit__`。表里这一行的意思是：Rust 用 RAII 和 `Drop` 自动清理，但没有和这两步一一对应的东西。
> - **运算符重载（operator overloading）**：让自己写的类型也能用 `+`、`==` 这类运算符，运算符具体怎么算，由你写的代码决定。

| Python | Rust | 用途 |
|--------|------|---------|
| `__str__` | `impl Display` | 给人看的文字 |
| `__repr__` | `#[derive(Debug)]` | 调试用的文字 |
| `__eq__` | `#[derive(PartialEq)]` | 判断相不相等 |
| `__hash__` | `#[derive(Hash)]` | 可哈希（能当 dict 的键，也能放进 HashSet） |
| `__lt__`、`__le__` 等 | `#[derive(PartialOrd, Ord)]` | 比大小、排序 |
| `__add__` | `impl Add` | `+` 运算符 |
| `__iter__` | `impl Iterator` | 迭代 |
| `__len__` | `.len()` 方法 | 长度 |
| `__enter__`/`__exit__` | RAII + `impl Drop` | 自动清理；上下文管理器那种“分两步走”的约定，在 Rust 里没有直接对应的东西 |
| `__init__` | `fn new()`（惯例写法） | 构造函数 |
| `__getitem__` | `impl Index` | 用 `[]` 按下标取值 |
| `__contains__` | `.contains()` 方法 | `in` 运算符 |

### 没有继承——改用组合

> **💡 生活比喻**
> 继承像“接手家里的店”：孩子自动得到父母传下来的整套做法，想换就自己改写其中几条。
> Rust 的做法更像“开店前先签合同”。没有谁自动继承谁。想当“动物”，就得照着合同上的清单一条条做到：报出自己的名字，发出叫声。这份合同，也就是一张能力清单，就是 trait。
> 至于每只狗、每只猫身上装着什么，各自说了算：这里都装着一个名字。把要用的东西装进自己的类型里，而不是从别人那里继承，这就叫组合（composition）。
>
> 对应到程序里：合同是 trait；照着合同把事做到，是 `impl Animal for Dog`；Python 里 `class Dog(Animal)` 那种写法，就是继承。

```python
# Python — inheritance
class Animal:
    def __init__(self, name: str):
        self.name = name
    def speak(self) -> str:
        raise NotImplementedError

class Dog(Animal):
    def speak(self) -> str:
        return f"{self.name} says Woof!"

class Cat(Animal):
    def speak(self) -> str:
        return f"{self.name} says Meow!"
```

Python 这边用的是继承。先定义一个基类 `Animal`，它在 `__init__` 里记下名字，还留了一个 `speak` 方法，里面只写了 `raise NotImplementedError`，意思是“我这里不实现，谁继承我，谁来写”。`Dog` 和 `Cat` 都从 `Animal` 继承（写法是把 `Animal` 放在括号里），各自改写 `speak`。

```rust
// Rust —— trait + 组合（没有继承）
trait Animal {
    fn name(&self) -> &str;
    fn speak(&self) -> String;
}

struct Dog { name: String }
struct Cat { name: String }

impl Animal for Dog {
    fn name(&self) -> &str { &self.name }
    fn speak(&self) -> String {
        format!("{} says Woof!", self.name)
    }
}

impl Animal for Cat {
    fn name(&self) -> &str { &self.name }
    fn speak(&self) -> String {
        format!("{} says Meow!", self.name)
    }
}

// 用 trait 对象来实现多态（就像 Python 的鸭子类型）：
fn animal_roll_call(animals: &[&dyn Animal]) {
    for a in animals {
        println!("{}", a.speak());
    }
}
```

> **📖 名词解释**
> - **多态（polymorphism）**：同一句代码，交给不同的对象去做，各有各的做法。同样一句 `a.speak()`，狗喊“Woof”，猫喊“Meow”。
> - **鸭子类型（duck typing）**：Python 的做法。不看你是哪种类型，只看你有没有这个方法——“走起来像鸭子，叫起来像鸭子，就当它是鸭子”。
> - **trait 对象（trait object）**：Rust 的做法。`&dyn Animal` 的意思是“指向任何一个实现了 `Animal` 清单的东西”。代码块最后那个函数收的就是这样一串引用。调用 `a.speak()` 时，才去看每个到底是谁，再执行它自己的做法。
> - **菱形继承问题（diamond problem）**：一个类同时从两个父类继承，而这两个父类又都继承自同一个祖先，画出来像个菱形。祖先的东西到了它这儿就有了两份，该用哪一份说不清。
> - **脆弱基类问题（fragile base class）**：你继承了一个基类，还改写了它的几个方法。后来基类的作者改了内部的写法，你的子类可能就悄悄坏了。

> **可以这样想**：Python 的说法是“继承行为”。Rust 的说法是“把合同上的事做到”。
> 结果差不多，但 Rust 避开了菱形继承问题和脆弱基类问题。

***

## `Vec` 和 `list` 的对比 {#vec-vs-list}

`Vec<T>` 是 Rust 里可以变长、分配在堆上的数组——它是和 Python 的 `list` 最接近的东西。

> **💡 生活比喻**
> `Vec` 像一个能随时往后加格子的格子柜，而且这个柜子放在堆（仓库）里，想放多少格都行。Python 的 `list` 也是随用随长，所以两者最像。

### 创建 `Vec`

```python
# Python
numbers = [1, 2, 3]
empty = []
repeated = [0] * 10
from_range = list(range(1, 6))
```

Python 里有四种造列表的办法：直接写出来 `[1, 2, 3]`；写一个空的 `[]`；`[0] * 10` 把一个元素重复 10 次；`list(range(1, 6))` 从 1 到 5 造出一个列表。

```rust
// Rust
let numbers = vec![1, 2, 3];            // vec! 宏（就像直接写一个列表）
let empty: Vec<i32> = Vec::new();        // 空的 Vec（需要写类型标注）
let repeated = vec![0; 10];              // [0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
let from_range: Vec<i32> = (1..6).collect(); // [1, 2, 3, 4, 5]
```

> **📖 名词解释**
> - **宏（macro）**：会写代码的代码，像印章：编译之前替你盖出一模一样的一段代码。`vec!` 是创建 `Vec` 的宏，名字后面带着感叹号。
> - **类型标注（type annotation）**：用冒号写明一个变量是什么类型，比如 `Vec<i32>`。空的 `Vec` 必须写上类型，因为还没有元素时，编译器猜不出以后要往里放什么。
> - **`collect()`**：把传送带（迭代器）送出来的东西一个个收进一个容器。`(1..6)` 是一个范围：从 1 到 5，不包括 6。

### 常用操作

```python
# Python list operations
nums = [1, 2, 3]
nums.append(4)                   # [1, 2, 3, 4]
nums.extend([5, 6])             # [1, 2, 3, 4, 5, 6]
nums.insert(0, 0)               # [0, 1, 2, 3, 4, 5, 6]
last = nums.pop()               # 6, nums = [0, 1, 2, 3, 4, 5]
length = len(nums)              # 6
nums.sort()                     # In-place sort
sorted_copy = sorted(nums)     # New sorted list
nums.reverse()                  # In-place reverse
contains = 3 in nums           # True
index = nums.index(3)          # Index of first 3
```

这段 Python 代码依次做了这些事（每一步之后列表长什么样，见代码右边的注释）：

- `append` 在末尾加一个元素；`extend` 把另一串元素全接在后面；`insert(0, 0)` 在下标 0 的位置插进一个 0。
- `pop()` 拿走并返回最后一个元素，这里是 6。
- `len()` 求长度，这里是 6。
- `sort()` 是原地排序，也就是直接改原来那份；`sorted()` 另造一份排好序的新列表。
- `reverse()` 是原地反转。
- `3 in nums` 判断 3 在不在里面，结果是 `True`；`nums.index(3)` 找到第一个 3 的下标。

```rust
// Rust Vec 的常用操作
let mut nums = vec![1, 2, 3];
nums.push(4);                          // [1, 2, 3, 4]
nums.extend([5, 6]);                   // [1, 2, 3, 4, 5, 6]
nums.insert(0, 0);                     // [0, 1, 2, 3, 4, 5, 6]
let last = nums.pop();                 // Some(6)，nums = [0, 1, 2, 3, 4, 5]
let length = nums.len();               // 6
nums.sort();                           // 原地排序
let mut sorted_copy = nums.clone();
sorted_copy.sort();                    // 给克隆出来的那一份排序
nums.reverse();                        // 原地反转
let contains = nums.contains(&3);      // true
let index = nums.iter().position(|&x| x == 3); // Some(下标) 或者 None
```

> **📖 名词解释**
> - **原地（in place）**：直接在原来那份上改，不另造一份。
> - **`Option<T>`**：一个“可能有、也可能没有”的盒子。`Some(6)` 是“有，是 6”；`None` 是“没有”。列表已经空了的时候，`pop()` 没有东西可给，所以 Rust 的 `pop()` 返回的是 `Option`。
> - **克隆（clone）**：复制出一份新的。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。`|&x| x == 3` 是一个很短的闭包，意思是“给我一个 `x`，我回答它是不是等于 3”。
> - **`position(...)`**：沿着传送带找一个满足条件的元素，返回它的下标；找不到就返回 `None`。

### 速查表

左边是 Python 的写法，中间是对应的 Rust 写法，右边是说明。

| Python | Rust | 说明 |
|--------|------|-------|
| `lst.append(x)` | `vec.push(x)` | |
| `lst.extend(other)` | `vec.extend(other)` | |
| `lst.pop()` | `vec.pop()` | 返回 `Option<T>` |
| `lst.insert(i, x)` | `vec.insert(i, x)` | |
| `lst.remove(x)` | `vec.iter().position(\|v\| v == &x).map(\|i\| vec.remove(i))` | 只删掉第一个匹配的（想全删，用 `retain`） |
| `del lst[i]` | `vec.remove(i)` | 返回被删掉的那个元素 |
| `len(lst)` | `vec.len()` | |
| `x in lst` | `vec.contains(&x)` | |
| `lst.sort()` | `vec.sort()` | |
| `sorted(lst)` | Clone + sort, or iterator | 先克隆再排序，或者用迭代器 |
| `lst[i]` | `vec[i]` | 下标越界会 panic |
| `lst.get(i, default)` | `vec.get(i)` | 返回 `Option<&T>` |
| `lst[1:3]` | `&vec[1..3]` | 返回一个切片（不复制） |

> **📖 名词解释**
> - **panic（程序崩溃）**：程序发现自己做了不该做的事，比如下标越界，就当场停下来报错，不再往下跑。
> - **`retain`**：`Vec` 的一个方法：只留下满足条件的元素，其余的都删掉。所以“想把匹配的全删掉”可以用它。
> - **`Option<&T>`**：一个“可能有、也可能没有”的盒子，有的是一个借用 `&T`。`vec.get(i)` 用它告诉你这一格有东西，还是下标超出了。

***

## `HashMap` 和 `dict` 的对比

`HashMap<K, V>` 是 Rust 的哈希表（hash map）——和 Python 的 `dict` 对应。

> **💡 生活比喻**
> `HashMap` 像一本按“折算规则”编排的通讯录：你报一个名字，它算出这个名字该在哪一格，直接翻到那一格，把电话号码告诉你。
> 报的名字是键（key），查到的号码是值（value）。那条折算规则叫哈希函数（hash function）。

### 创建 `HashMap`

```python
# Python
scores = {"Alice": 100, "Bob": 85}
empty = {}
from_pairs = dict([("x", 1), ("y", 2)])
comprehension = {k: v for k, v in zip(keys, values)}
```

Python 里有四种造字典的办法：用花括号直接写出来；写一个空的 `{}`；`dict([...])` 从一堆键值对造出来；最后一行是字典推导式 `{k: v for k, v in zip(keys, values)}`，把一串键和一串值一对一对拼起来。

> **📖 名词解释**
> - **键值对（key-value pair）**：一个键配上它对应的值，比如 `("x", 1)`。
> - **推导式（comprehension）**：Python 里“一行写出一个新容器”的写法。字典推导式外面是花括号，里面写着“键和值分别从哪里来”。

```rust
// Rust
use std::collections::HashMap;

let scores = HashMap::from([("Alice", 100), ("Bob", 85)]);
let empty: HashMap<String, i32> = HashMap::new();
let from_pairs: HashMap<&str, i32> = [("x", 1), ("y", 2)].into_iter().collect();
let comprehension: HashMap<_, _> = keys.iter().zip(values.iter()).collect();
```

最后那行 Rust 代码里的 `zip` 像拉链：把两串东西一对一咬合，第一个键配第一个值，第二个键配第二个值。

### 常用操作

```python
# Python dict operations
d = {"a": 1, "b": 2}
d["c"] = 3                      # Insert
val = d["a"]                     # 1 (KeyError if missing)
val = d.get("z", 0)             # 0 (default if missing)
del d["b"]                       # Remove
exists = "a" in d               # True
keys = list(d.keys())           # ["a", "c"]
values = list(d.values())       # [1, 3]
items = list(d.items())         # [("a", 1), ("c", 3)]
length = len(d)                 # 2

# setdefault / defaultdict
from collections import defaultdict
word_count = defaultdict(int)
for word in words:
    word_count[word] += 1
```

这段 Python 代码里的注释说的是：

- `d["c"] = 3`：插入一个键值对。
- `val = d["a"]`：按键取值，得到 1。键不存在时会报 `KeyError`。
- `d.get("z", 0)`：键不存在就用给定的默认值，这里是 0。
- `del d["b"]`：删除。`"a" in d`：判断键在不在，结果是 `True`。
- `list(d.keys())`、`list(d.values())`、`list(d.items())`：把所有的键、所有的值、所有的键值对，各列成一张列表。
- `len(d)`：一共有几对，这里是 2。
- 最后是 `setdefault` 和 `defaultdict` 的用法。`defaultdict(int)` 造出一个字典，凡是没见过的键，都自动当成 0。于是 `word_count[word] += 1` 不用先检查键在不在，直接加 1 就行。`setdefault` 也是同一个思路：键不在，就先放一个你给的默认值。

```rust
// Rust HashMap 的常用操作
use std::collections::HashMap;

let mut d = HashMap::new();
d.insert("a", 1);
d.insert("b", 2);
d.insert("c", 3);                       // 插入；键已经存在就覆盖

let val = d["a"];                        // 1（键不存在会 panic）
let val = d.get("z").copied().unwrap_or(0); // 0（安全的访问方式）
d.remove("b");                          // 删除
let exists = d.contains_key("a");       // true
let keys: Vec<_> = d.keys().collect();
let values: Vec<_> = d.values().collect();
let length = d.len();

// entry 这一套用法 = Python 的 setdefault / defaultdict 写法
let mut word_count: HashMap<&str, i32> = HashMap::new();
for word in words {
    *word_count.entry(word).or_insert(0) += 1;
}
```

> **📖 名词解释**
> - **Entry API（`entry` 这一套用法）**：先在表里找到这个键对应的那一格；没有，就先放进一个你给的默认值；然后把这格交给你改。代码块最后那行的意思是：“找到 `word` 那一格，没有就放一个 0，再把格里的数加 1。”它和 Python 的 `setdefault` / `defaultdict` 是同一个套路。
> - **`unwrap_or(...)`**：从“可能有、可能没有”的盒子里取值，没有就用你给的备用值。
> - **`.copied()`**：把借来的值复制一份出来。
> - **解引用（dereference，符号是 `*`）**：顺着“地址便签”走到东西本身。`or_insert` 交给你的是一个可写借用 `&mut usize`，意思是指向那一格，并且可以改。要在格里的数上加 1，得先用 `*` 走到格子本身。

### 速查表

左边是 Python 的写法，中间是对应的 Rust 写法，右边是说明。

| Python | Rust | 说明 |
|--------|------|-------|
| `d[key] = val` | `d.insert(key, val)` | 返回 `Option<V>`（原来的旧值） |
| `d[key]` | `d[&key]` | 键不存在会 panic |
| `d.get(key)` | `d.get(&key)` | 返回 `Option<&V>` |
| `d.get(key, default)` | `d.get(&key).unwrap_or(&default)` | |
| `key in d` | `d.contains_key(&key)` | |
| `del d[key]` | `d.remove(&key)` | 返回 `Option<V>` |
| `d.keys()` | `d.keys()` | 迭代器 |
| `d.values()` | `d.values()` | 迭代器 |
| `d.items()` | `d.iter()` | 产出 `(&K, &V)` 的迭代器 |
| `len(d)` | `d.len()` | |
| `d.update(other)` | `d.extend(other)` | |
| `defaultdict(int)` | `.entry().or_insert(0)` | Entry 这一套用法 |
| `d.setdefault(k, v)` | `d.entry(k).or_insert(v)` | Entry 这一套用法 |

### 其他集合

下面这张表是 Python 里另外几种集合，以及它们在 Rust 里的对应物。

| Python | Rust | 说明 |
|--------|------|-------|
| `set()` | `HashSet<T>` | 先写上 `use std::collections::HashSet;` 把它引进来 |
| `collections.deque` | `VecDeque<T>` | 先写上 `use std::collections::VecDeque;` 把它引进来 |
| `heapq` | `BinaryHeap<T>` | 默认是大顶堆 |
| `collections.OrderedDict` | `IndexMap`（一个 crate） | HashMap 不保留顺序 |
| `sortedcontainers.SortedList` | `BTreeSet<T>` / `BTreeMap<K,V>` | 用树做的，自动排好序 |

> **📖 名词解释**
> - **`HashSet<T>`**：一堆不重复的东西，相当于 Python 的 `set()`。
> - **`VecDeque<T>`**：两头都能进、也都能出的队伍，相当于 Python 的 `collections.deque`。
> - **`BinaryHeap<T>`**：总是把最大的那个排在最前头，方便最先取出来，相当于 Python 的 `heapq`。说明里的“大顶堆（max-heap）”说的就是“最大的在顶上”。
> - **`IndexMap`**：一种记住了插入先后顺序的表，相当于 Python 的 `collections.OrderedDict`。表里右边那句话的意思是：Rust 自带的 `HashMap` 不保留顺序，所以要用它。它不在 Rust 标准库里，是一个 crate（包），要另外引入。
> - **`BTreeSet<T>` 和 `BTreeMap<K,V>`**：用“树”这种结构存放数据，里面的东西自动按顺序排好，相当于 Python 的 `sortedcontainers.SortedList`。

---

## 练习

<details>
<summary><strong>🏋️ 练习：词频统计器</strong>（点击展开）</summary>

**挑战**：写一个函数，它接收一个 `&str` 类型的句子，返回一个 `HashMap<String, usize>`，里面是每个词出现的次数（不区分大小写）。在 Python 里，这就是 `Counter(s.lower().split())`。请把它翻译成 Rust。

> **📖 名词解释**
> - **词频（word frequency）**：一个词在一句话里出现的次数。
> - **不区分大小写（case-insensitive）**：把 `The` 和 `the` 算成同一个词。
> - **`usize`**：一种只表示 0 和正整数的类型，常用来数“有多少个”。
> - **`Counter`**：Python 自带的一个“计数本”，专门用来看每个东西出现了几次。`s.lower()` 先把整句话变成小写，`.split()` 再按空白切成一个个词。

<details>
<summary>🔑 参考答案</summary>

```rust
use std::collections::HashMap;

fn word_frequencies(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        let key = word.to_lowercase();
        *counts.entry(key).or_insert(0) += 1;
    }
    counts
}

fn main() {
    let text = "the quick brown fox jumps over the lazy fox";
    let freq = word_frequencies(text);
    for (word, count) in &freq {
        println!("{word}: {count}");
    }
}
```

**关键要点**：`HashMap::entry().or_insert()` 是 Rust 里对应 Python 的 `defaultdict` 或 `Counter` 的东西。这里要用 `*` 解引用，因为 `or_insert` 返回的是 `&mut usize`。

把答案和 Python 那一行对照着看：`text.split_whitespace()` 相当于 `.split()`，`word.to_lowercase()` 相当于 `.lower()`。`*counts.entry(key).or_insert(0) += 1` 就是 `Counter` 帮你做的事：每见到一个词一次，就加 1。

</details>
</details>

***
