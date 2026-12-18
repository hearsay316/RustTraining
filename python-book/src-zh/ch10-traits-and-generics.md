## trait 和鸭子类型的对比 {#traits-vs-duck-typing}

> **你将学到什么：** trait 是怎样把约定写得明明白白的（和 Python 的鸭子类型对比）、`Protocol`（PEP 544）≈ trait、用 `where` 子句给泛型类型加约束、trait 对象（`dyn Trait`）和静态分发的对比，还有标准库里常用的 trait。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。一个类型把清单上的事都做到了，就叫“实现了这个 trait”。
> - **鸭子类型（duck typing）**：Python 的做法——不管一个东西是什么类型，只要它有你要的那个方法，就能用。“走起来像鸭子，叫起来也像鸭子，那就当它是鸭子。”
> - **`Protocol`**：Python 3.8 起有的一种写法，用来写明“我要求有哪几个方法”，是 Python 里最接近 Rust trait 的东西。
> - **泛型（generics）**：带“空格”的代码模板，用的时候把具体类型填进去。
> - **trait 约束（trait bound）**：写在空格旁边的条件，规定“填进来的类型必须实现哪些 trait”。
> - **trait 对象（trait object，`dyn Trait`）**：一种写法，意思是“我不知道你具体是什么类型，只知道你实现了某个 trait”。`dyn` 是 dynamic（动态）的缩写。
> - **静态分发 / 动态分发（static dispatch / dynamic dispatch）**：调用一个方法时，“到底该跳到哪段代码去”是什么时候定下来的。编译期就定死，叫静态分发；等程序跑起来再查，叫动态分发。
> - **标准库（standard library，简称 std）**：Rust 自带的一箱工具——现成的类型、函数和 trait，不用另外下载就能用。
> - **编译期 / 运行时**：编译期是“做饭前看菜谱”——程序还没跑，编译器正在检查；运行时是“真正开火炒菜”——程序正在跑。

先打个比方。

> **💡 生活比喻**
> 你想找个人来帮忙做饭。Python 的办法是不看任何证明，直接让人上灶：做得出来，就算会做饭；做得不出来，也要等他站到锅跟前手忙脚乱了，你才知道找错了人。Rust 的办法是先递过去一张“能力清单”，上面写清楚“要会淘米、会炒菜”，对方必须逐项签字确认。不会的人，在你让他上灶之前就被拦下来了。
>
> 对应到程序里：能力清单就是 trait；“签字确认”就是一个类型实现了这个 trait；“上灶之前”是编译期，“站到锅跟前”是运行时。

对会 Python 的人来说，这正是 Rust 的类型系统最出彩的地方。Python 的“鸭子类型”说：“走起来像鸭子，叫起来也像鸭子，那它就是鸭子。”Rust 的 trait 则说：“我需要哪几种鸭子行为，我会原原本本告诉你——而且是在编译期。”

### Python 的鸭子类型

```python
# Python — duck typing: anything with the right methods works
def total_area(shapes):
    """Works with anything that has an .area() method."""
    return sum(shape.area() for shape in shapes)

class Circle:
    def __init__(self, radius): self.radius = radius
    def area(self): return 3.14159 * self.radius ** 2

class Rectangle:
    def __init__(self, w, h): self.w, self.h = w, h
    def area(self): return self.w * self.h

# Works at runtime — no inheritance needed!
shapes = [Circle(5), Rectangle(3, 4)]
print(total_area(shapes))  # 90.54

# But what if something doesn't have .area()?
class Dog:
    def bark(self): return "Woof!"

total_area([Dog()])  # 💥 AttributeError: 'Dog' has no attribute 'area'
# Error happens at RUNTIME, not at definition time
```

这段代码做了什么：`total_area` 对 `shapes` 里的每个图形调用一次 `.area()`，再把结果加起来。它不问传进来的是什么类型——注释里说得明白：只要有 `.area()` 这个方法就能用，不需要任何继承。所以 `Circle` 和 `Rectangle` 都能用，打印出 90.54。

可是注释接着问：要是有的东西没有 `.area()` 呢？只会 `bark()`（汪汪叫）的 `Dog` 就没有。把 `Dog()` 传进去，程序在运行时报错：`AttributeError: 'Dog' has no attribute 'area'`。注意，定义 `total_area` 的时候一点问题都看不出来，错误要等**程序跑起来以后**（运行时）才冒出来。

### Rust 的 trait：写明白的鸭子类型

```rust
// Rust —— trait 把“鸭子”这份约定写得明明白白
trait HasArea {
    fn area(&self) -> f64;      // 实现了这个 trait 的任何类型，都有 .area()
}

struct Circle { radius: f64 }
struct Rectangle { width: f64, height: f64 }

impl HasArea for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
}

impl HasArea for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }
}

// trait 约束是明明白白写出来的 —— 编译器在编译期就检查
fn total_area(shapes: &[&dyn HasArea]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

// 用法：
let shapes: Vec<&dyn HasArea> = vec![&Circle { radius: 5.0 }, &Rectangle { width: 3.0, height: 4.0 }];
println!("{}", total_area(&shapes));  // 90.54

// struct Dog;
// total_area(&[&Dog {}]);  // ❌ 编译错误：Dog 没有实现 HasArea
```

对照 Python 版，看 Rust 版多了哪几样东西：

- `trait HasArea { ... }`：把清单写出来。清单上只有一件事——要有 `area()` 方法。
- `impl HasArea for Circle { ... }`：念作“为 `Circle` 实现 `HasArea`”。意思是让 `Circle` 签下这份清单，把 `area()` 真正做出来。`Rectangle` 那一段同理。
- `fn total_area(shapes: &[&dyn HasArea]) -> f64`：参数的类型写明了“一串实现了 `HasArea` 的东西”。`dyn HasArea` 是一个 trait 对象，意思是“你具体是什么类型我不管，但你会做 `HasArea` 清单上的事”。
- 最后两行被注释掉了：`Dog` 没有实现 `HasArea`，所以根本不能把它传给 `total_area`。错误在**编译期**就被拦下，不用等程序跑起来才出事。

> **📖 名词解释**
> - **`impl Trait for 类型`**：“为这个类型实现这个 trait”的写法。花括号里要把清单上的方法一个一个真正写出来。
> - **`dyn Trait`**：trait 对象的写法。`&[&dyn HasArea]` 读作“一个切片，里面每个元素都指向某个实现了 `HasArea` 的东西”。它到底是 `Circle` 还是 `Rectangle`，等程序跑起来再说。
> - **`.iter().map(|s| s.area()).sum()`**：从 `shapes` 里一个一个地取元素，对每个元素调用 `area()`，最后把结果全部加起来——和 Python 那句 `sum(shape.area() for shape in shapes)` 做的是同一件事。

> **关键洞察**：Python 的鸭子类型把错误拖到运行时才暴露；Rust 的 trait 在编译期就能把它们抓住。灵活性一样，发现错误却更早。

***

## Protocol（PEP 544）和 trait 的对比 {#protocols-pep-544-vs-traits}

先打个比方。

> **💡 生活比喻**
> 两家俱乐部招救生员，用的是同一张“能力清单”：会游泳、会急救。两家都不问你师从谁，只看你能不能做到清单上的每一项。差别在谁来检查、什么时候检查：第一家可以请一位检查员事先看看你的材料，但门口自己不拦人，要是有人的材料是假的，得等他跳进池子游不动了才发现；第二家要你亲笔签一份确认书，进门之前就逐项核对，不会的人进不了门。
>
> 对应到程序里：清单上的事是方法；“只看会不会做、不看师从谁”就是**结构化**；第一家是 Python 的 `Protocol`（检查员是 mypy，门口不拦人是说 Python 运行时不强制检查）；第二家是 Rust 的 trait，签确认书就是写出 `impl`，进门之前的核对就是编译期的检查。

Python 3.8 引入了 `Protocol`（PEP 544），用来做**结构化子类型**（structural subtyping）——它是 Python 里和 Rust 的 trait 最接近的概念。

> **📖 名词解释**
> - **PEP**：Python Enhancement Proposal，“Python 改进提案”。每份提案有一个编号，PEP 544 就是第 544 号提案，`Protocol` 是它提出来的。
> - **结构化子类型（structural subtyping）**：只看“长什么样”——有没有那几个方法，方法齐了就算数；不看“出身”——有没有继承关系。

### Python 的 Protocol

```python
# Python — Protocol (structural typing, like Rust traits)
from typing import Protocol, runtime_checkable

@runtime_checkable
class Printable(Protocol):
    def to_string(self) -> str: ...

class User:
    def __init__(self, name: str):
        self.name = name
    def to_string(self) -> str:
        return f"User({self.name})"

class Product:
    def __init__(self, name: str, price: float):
        self.name = name
        self.price = price
    def to_string(self) -> str:
        return f"Product({self.name}, ${self.price:.2f})"

def print_all(items: list[Printable]) -> None:
    for item in items:
        print(item.to_string())

# Works because User and Product both have to_string()
print_all([User("Alice"), Product("Widget", 9.99)])

# BUT: mypy checks this, Python runtime does NOT enforce it
# print_all([42])  # mypy warns, but Python runs it and crashes
```

这段代码做了什么：`Printable` 是一个 `Protocol`，清单上只有一条要求——要有 `to_string()` 方法。`User` 和 `Product` 谁也没有写 `class User(Printable)` 这样的继承，可它们都有 `to_string()`，所以都能传进 `print_all`，程序正常运行。

要紧的是最后两行注释：类型检查器 mypy 能看出 `print_all([42])` 不对——整数 `42` 没有 `to_string()`——会给出警告；可是 Python 自己在运行时并不强制检查这条要求，这行代码照样往下跑，然后在调用 `.to_string()` 时崩溃。

> **📖 名词解释**
> - **mypy**：Python 的“类型检查器”。它不运行程序，只读代码，检查你写的类型提示对不对。
> - **`@runtime_checkable`**：加在这个 `Protocol` 上的一个标记。有了它，你可以在运行时用 `isinstance()` 检查某个对象合不合这张清单。注意，它不会替你检查传给函数的参数。

### Rust 的 trait（效果相同，但会强制检查！）

```rust
// Rust —— trait 在编译期就强制检查
trait Printable {
    fn to_string(&self) -> String;
}

struct User { name: String }
struct Product { name: String, price: f64 }

impl Printable for User {
    fn to_string(&self) -> String {
        format!("User({})", self.name)
    }
}

impl Printable for Product {
    fn to_string(&self) -> String {
        format!("Product({}, ${:.2})", self.name, self.price)
    }
}

fn print_all(items: &[&dyn Printable]) {
    for item in items {
        println!("{}", item.to_string());
    }
}

// print_all(&[&42i32]);  // ❌ 编译错误：i32 没有实现 Printable
```

Rust 版和 Python 版一一对应：`trait Printable` 是清单，`impl Printable for User` 和 `impl Printable for Product` 是签字确认。区别在最后一行被注释掉的代码：`42i32` 表示“类型是 `i32` 的整数 42”。把它传给 `print_all`，编译器直接报错——`i32` 没有实现 `Printable`。不用另外去跑 mypy，编译器自己就会拦。

### 对比表

| 对比项 | Python 的 Protocol | Rust 的 trait |
|---------|-----------------|------------|
| 结构化类型 | ✅（隐式：不用写出来） | ❌（必须显式写出 `impl`） |
| 什么时候检查 | 运行时（或者靠 mypy） | 编译期（总是检查） |
| 默认实现 | ❌ | ✅ |
| 能不能给不是自己写的类型添加 | ❌ | ✅（有限制） |
| 能不能同时满足多个 | ✅ | ✅（实现多个 trait） |
| 关联类型 | ❌ | ✅ |
| 泛型约束 | ✅（用 `TypeVar`） | ✅（trait 约束） |

> **📖 名词解释**（上面这张表里的词）
> - **隐式 / 显式（implicit / explicit）**：隐式是“不用写出来，自动算数”；显式是“必须明明白白写出来”。第一行问的是“是不是结构化类型”——只看方法齐不齐，不看有没有写明。Python 的 `Protocol` 是：`User` 有 `to_string()` 就算数；Rust 不是：必须写出 `impl Printable for User` 这一行。
> - **默认实现（default implementation）**：在 trait 里给某个方法预先写好一份现成的做法。实现这个 trait 的类型要是不想自己写，就直接用这份现成的。
> - **不是自己写的类型**：别人已经定义好的类型，比如标准库里的类型。Rust 允许你给这种类型实现 trait（有一定限制）；Python 的 `Protocol` 做不到。
> - **关联类型（associated type）**：清单上留的一个“类型空格”，谁来照着做，谁就把它填上。本章后面会细讲。

***

## 泛型约束 {#generic-constraints}

先打个比方。

> **💡 生活比喻**
> 泛型像一张印好的空白表格，上面留着空格：“____ 同学，身高 ____。”一张表格全班通用，谁拿去都填自己的名字。可是空格旁边常常印着要求：“身高只能填数字。”要是有人在身高那一栏写上“挺高的”，表格就不合格。印在空格旁边的这句要求，就是**约束**。
>
> 对应到程序里：空白表格是泛型代码，空格是类型参数 `T`，“只能填数字”是 trait 约束——它规定填进来的类型必须实现哪些 trait。

### Python 的泛型

```python
# Python — TypeVar for generic functions
from typing import TypeVar, Sequence

T = TypeVar('T')

def first(items: Sequence[T]) -> T | None:
    return items[0] if items else None

# Bounded TypeVar
from typing import SupportsFloat
T = TypeVar('T', bound=SupportsFloat)

def average(items: Sequence[T]) -> float:
    return sum(float(x) for x in items) / len(items)
```

这段代码做了什么：`T = TypeVar('T')` 定义了一个**类型变量**（TypeVar），也就是留一个名叫 `T` 的空格。`first` 的意思是：你给我一串 `T`，我还你第一个元素（类型还是 `T`）；这串东西是空的，我就还你 `None`。这里对 `T` 没有任何要求，什么类型都能填。

第二个例子是带约束的 TypeVar（bounded TypeVar）：`T = TypeVar('T', bound=SupportsFloat)` 里的 `bound` 给空格加了一条要求——填进来的类型必须能转成小数（`float`）。有了这条保证，`average` 才敢把每个元素都转成小数，再算出平均值。

### Rust 的泛型和 trait 约束

```rust
// Rust —— 带 trait 约束的泛型
fn first<T>(items: &[T]) -> Option<&T> {
    items.first()
}

// 加上 trait 约束 —— 意思是“T 必须实现这些 trait”
fn average<T>(items: &[T]) -> f64
where
    T: Into<f64> + Copy,   // T 必须能转成 f64，并且可以复制
{
    let sum: f64 = items.iter().map(|&x| x.into()).sum();
    sum / items.len() as f64
}

// 多个约束 —— 意思是“T 必须同时实现 Display、Debug 和 Clone”
fn log_and_clone<T: std::fmt::Display + std::fmt::Debug + Clone>(item: &T) -> T {
    println!("Display: {}", item);
    println!("Debug: {:?}", item);
    item.clone()
}

// 用 impl Trait 的简写（适合简单情况）
fn print_it(item: &impl std::fmt::Display) {
    println!("{}", item);
}
```

对照 Python 版，一个函数一个函数地看：

- `fn first<T>(items: &[T]) -> Option<&T>`：`<T>` 就是那个空格，`T` 叫类型参数。它没有任何约束，什么类型都能填。返回值 `Option<&T>` 是一个盒子：序列里有元素，就是 `Some`（装着第一个元素的引用）；一个都没有，就是 `None`。这相当于 Python 版的 `-> T | None`。
- `fn average<T>(items: &[T]) -> f64 where T: Into<f64> + Copy`：`where` 后面写的就是约束，读作“`T` 必须能转成 `f64`，并且可以复制”。`+` 的意思是两样都要满足。加 `Copy` 是因为函数体里的 `|&x|` 要把每个元素从引用里原样复制一份出来。
- `fn log_and_clone<T: std::fmt::Display + std::fmt::Debug + Clone>`：约束也可以直接写在尖括号里。这里要求 `T` 同时实现三个 trait：`Display`（能用 `{}` 打印）、`Debug`（能用 `{:?}` 打印出调试用的样子）、`Clone`（能克隆）。`T: A + B` 和 `where T: A + B` 是同一个意思的两种写法。
- `fn print_it(item: &impl std::fmt::Display)`：`impl Trait` 是简写，意思是“这里可以传任何实现了 `Display` 的类型”，适合简单的情况。

> **📖 名词解释**
> - **类型参数（type parameter）**：泛型代码里的那个“空格”，也就是 `<T>` 里的 `T`。
> - **`where` 子句**：把约束集中写在函数签名后面的一种写法，读作“在……的条件下”。
> - **`Copy`**：一个标记 trait，意思是“这种类型的值复制起来就是简单照抄一份，照抄完原值照样能用”。整数、小数这类简单类型都是 `Copy`。
> - **`Clone`**：会做“克隆”这件事：明确地复制出一份新的。
> - **`Display` / `Debug`**：两种“打印成文字”的本领，本章后面细讲。

### 泛型速查表

| Python | Rust | 说明 |
|--------|------|-------|
| `TypeVar('T')` | `<T>` | 不带约束的泛型 |
| `TypeVar('T', bound=X)` | `<T: X>` | 带约束的泛型 |
| `Union[int, str]` | `enum` 或 trait 对象 | Rust 没有联合类型 |
| `Sequence[T]` | `&[T]`（切片） | 借来用的一串元素 |
| `Callable[[A], R]` | `Fn(A) -> R` | 函数 trait |
| `Optional[T]` | `Option<T>` | 语言自带 |

> **📖 名词解释**（上面这张表里的词）
> - **`Union[int, str]` 和联合类型（union type）**：“要么是 `int`，要么是 `str`”的写法。Rust 没有这种写法；想表达“多选一”，要用 `enum`（“多选一”的盒子），或者用 trait 对象表示“任何一个实现了某个 trait 的类型”。
> - **`&[T]`（切片，slice）**：借来用的一串元素。`Sequence[T]` 是 Python 里“一串 `T`”的写法。
> - **`Fn(A) -> R`**：一个函数 trait，读作“接收一个 `A`、还回一个 `R` 的函数”。`Callable[[A], R]` 是 Python 里同样的意思。

***

## 标准库里常用的 trait

这些 trait 就是 Rust 版的 Python“双下划线方法”（dunder methods）——它们规定了一种类型在常见场合下该怎样表现。

> **📖 名词解释**
> - **双下划线方法（dunder methods）**：名字两边各带两条下划线的方法，比如 `__str__`、`__eq__`、`__add__`。dunder 是 double underscore（双下划线）的简称。Python 靠它们决定“用 `print()` 打印时显示什么”“用 `==` 比较时怎么算”“用 `+` 相加时怎么做”。
> - **derive（自动生成）**：`#[derive(...)]` 是在请编译器自动替你写某些 trait 的实现，不用自己动手。能用这种办法生成的 trait，叫“可以 derive 的”（derivable）。

### Display 和 Debug（打印）

```rust
use std::fmt;

// Debug —— 相当于 __repr__（可以自动 derive）
#[derive(Debug)]
struct Point { x: f64, y: f64 }
// 现在就可以这样写：println!("{:?}", point);

// Display —— 相当于 __str__（必须自己动手实现）
impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}
// 现在就可以这样写：println!("{}", point);
```

对照着看：`Debug` 相当于 Python 的 `__repr__`，加上 `#[derive(Debug)]` 就能自动生成。`Display` 相当于 `__str__`，没法自动生成，必须自己动手写 `impl fmt::Display for Point`。`fmt` 方法里的 `f` 是打印时递给你的一支“笔”：`write!(f, "({}, {})", self.x, self.y)` 往上面写什么，打印出来就是什么。两样都写好以后，`println!("{:?}", point)` 打印出调试用的样子，`println!("{}", point)` 打印出给人看的样子。

### 比较用的 trait

```rust
// PartialEq —— 相当于 __eq__
// Eq —— 完全相等（f64 实现了 PartialEq，却没有实现 Eq，因为 NaN != NaN）
// PartialOrd —— 相当于 __lt__、__le__ 等
// Ord —— 完全排序

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone)]
struct Student {
    name: String,
    grade: i32,
}

// 现在 Student 可以：互相比较、排序、当作 HashMap 的键、克隆
let mut students = vec![
    Student { name: "Charlie".into(), grade: 85 },
    Student { name: "Alice".into(), grade: 92 },
];
students.sort();  // 用的是 Ord —— 先按 name 再按 grade 排序（按结构体字段的先后顺序）
```

这四个 trait 分成两组：比“相不相等”的是 `PartialEq` 和 `Eq`，比“谁大谁小”的是 `PartialOrd` 和 `Ord`。名字带 `Partial` 的是“部分的”（partial）：有个别的值（比如下面说的 NaN）没办法正常参与比较。名字不带的是“完全的”（total）：任何值都遵守比较的全部规矩。

为什么 `f64` 是 `PartialEq`，却不是 `Eq`？因为小数里有一种值叫 NaN（Not a Number，“不是数”），它连自己都不等于（`NaN != NaN`）。`Eq` 要求“任何值都等于它自己”，`f64` 做不到，所以它不能是 `Eq`。

`#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone)]` 这一行，是在请编译器把列出来的 trait 全部自动实现。其中 `Ord` 是按结构体字段的先后顺序比较的：`Student` 先比 `name`，名字一样再比 `grade`。所以调用 `students.sort()`，排出来的顺序是先按名字、再按分数。有了这几个 trait，`Student` 还能互相比较、当作 `HashMap` 的键、克隆。

> **📖 名词解释**
> - **`HashMap` 的键（key）**：`HashMap` 和 Python 的 `dict` 一样，靠键找值。能当键的类型，必须会比“是否相等”（`Eq`），还得会算哈希值（`Hash`）。
> - **哈希（hash）**：把一个值算成一个数字“指纹”，同一个值每次算出来的指纹都一样。`dict` 和 `HashMap` 靠指纹快速找到值放在哪儿。

### Iterator trait

```rust
// 实现 Iterator —— 相当于 Python 的 __iter__/__next__
struct Countdown { value: i32 }

impl Iterator for Countdown {
    type Item = i32;       // 这个迭代器吐出的是什么类型

    fn next(&mut self) -> Option<Self::Item> {
        if self.value > 0 {
            self.value -= 1;
            Some(self.value + 1)
        } else {
            None             // 迭代结束了
        }
    }
}

// 用法：
for n in (Countdown { value: 5 }) {
    println!("{n}");  // 5, 4, 3, 2, 1
}
```

迭代器像一条传送带：每次吐出一个元素，直到没有为止。要让一个类型变成传送带，就为它实现 `Iterator` 这张清单。清单上要写两样东西：

- `type Item = i32;`：这条传送带吐出的是什么类型的东西。这里是 `i32`。
- `fn next(&mut self) -> Option<Self::Item>`：被叫一下（调用一次 `next()`）就往前走一步。还有东西可吐，就给出 `Some(下一个值)`；吐完了，就给出 `None`。

`Countdown` 是一条倒计时传送带：从 5 开始，每叫一次先把自己的 `value` 减 1，再吐出 `value + 1`，于是依次吐出 5、4、3、2、1，最后给出 `None`。`for n in (Countdown { value: 5 })` 这样的 `for` 循环，就是在一遍一遍地调用 `next()`。

### 常用 trait 一览表

| Rust 的 trait | Python 里对应的东西 | 用途 |
|-----------|-------------------|---------|
| `Display` | `__str__` | 给人看的文字 |
| `Debug` | `__repr__` | 调试用的文字（可以 derive） |
| `Clone` | `copy.deepcopy` | 深拷贝 |
| `Copy` | （int、float 自动复制） | 简单类型会自动复制 |
| `PartialEq` / `Eq` | `__eq__` | 判断相不相等 |
| `PartialOrd` / `Ord` | `__lt__` 等 | 比大小、排序 |
| `Hash` | `__hash__` | 可哈希（能当 dict 的键） |
| `Default` | 带默认值的 `__init__` | 默认值 |
| `From` / `Into` | 多个重载的 `__init__` | 类型转换 |
| `Iterator` | `__iter__` / `__next__` | 迭代 |
| `Drop` | `__del__` / `__exit__` | 清理 |
| `Add`, `Sub`, `Mul` | `__add__`, `__sub__`, `__mul__` | 运算符重载 |
| `Index` | `__getitem__` | 用 `[]` 按下标取值 |
| `Deref` | （没有对应的东西） | 智能指针的解引用 |
| `Send` / `Sync` | （没有对应的东西） | 线程安全的标记 |

> **📖 名词解释**（上面这张表里的词）
> - **深拷贝（deep copy）**：连里面装的东西也复制出一份新的，不只是复制一张写着“东西在哪儿”的便条。`Clone` 就是 Rust 里做克隆的 trait。`Copy` 更省事：整数、小数这种简单类型，赋值或传参时自动复制一份，不用写 `.clone()`。
> - **运算符重载（operator overloading）**：让自己写的类型也能用 `+`、`-`、`*` 这些运算符，运算符具体做什么，由你写的方法（Rust 里是 trait 实现）决定。
> - **智能指针（smart pointer）和解引用（dereference）**：智能指针是带额外管理功能的收纳盒；解引用是顺着“指针”（一张写着东西放在哪儿的便条）走到东西本身。`Deref` 规定的就是“怎样从盒子走到里面的东西”，Python 没有对应的东西。
> - **`Send` / `Sync`**：两个“线程安全”的标记 trait。线程（thread）是程序里一条独立干活的流水线。`Send` 的值可以安全地交给另一个线程，`Sync` 的值可以安全地让几个线程同时用。Python 没有对应的东西。
> - **`Drop`**：东西要被扔掉之前自动做一次清理，相当于 Python 的 `__del__`（对象被销毁时）和 `__exit__`（离开 `with` 块时）。
> - **`Default`**：给出这种类型的“默认值”，相当于给 `__init__` 的参数写上默认值。
> - **`From` / `Into`**：类型之间的转换，相当于给 `__init__` 写了好几个重载（同一个构造函数能接受不同类型的参数）。第 11 章细讲。

先打个比方。

> **💡 生活比喻**
> 学校发校服有两种办法。第一种是**按名单定制**：老师事先知道每个学生穿什么尺码，给每个人单独做一套，直接送到本人手上。第二种是**到现场再查**：仓库里只挂着一排“校服”，不写给谁的；发的时候先翻尺码登记表，查到这个学生穿哪个尺码，再取那一件。
>
> 对应到程序里：学生是具体类型（`Article`、`Tweet`）；发校服是调用函数 `notify` 要做的事。按名单定制、直接送到本人手上，就是静态分发：编译期为每种类型各生成一份代码，还会内联。翻登记表再取衣服，就是动态分发：运行时查虚表。

下面这张图是**流程图**（flowchart），对比了调用同一个函数 `notify` 的两种做法。图里用到的 `Summary`、`Article`、`Tweet` 和 `notify` 来自本章结尾的练习：`Summary` 是一张“会写摘要”的清单，`Article`（文章）和 `Tweet`（推文）都实现了它，`notify` 负责打印摘要。看图的方法：

- 两个大方框各代表一种做法，上面是静态分发，下面是动态分发。
- 小方框是一步事情，箭头是“接下来走到哪”。
- 第一行的 `TB` 是 top-bottom（从上到下）的意思。

```mermaid
flowchart TB
    subgraph Static ["静态分发（impl Trait）"]
        G["fn notify(item: &impl Summary)"] --> M1["编译出来：notify_Article()"]
        G --> M2["编译出来：notify_Tweet()"]
        M1 --> O1["内联，零成本"]
        M2 --> O2["内联，零成本"]
    end
    subgraph Dynamic ["动态分发（dyn Trait）"]
        D["fn notify(item: &dyn Summary)"] --> VT["查虚表（vtable）"]
        VT --> I1["Article::summarize()"]
        VT --> I2["Tweet::summarize()"]
    end
    Static ~~~ Dynamic
    style Static fill:#d4edda
    style Dynamic fill:#fff3cd
```

把图翻译成大白话：

- **静态分发**：`fn notify(item: &impl Summary)` 说的是“任何实现了 `Summary` 的类型都行”。编译器在编译期就知道每次调用传的是哪种类型，于是为每种类型各准备一份专用代码——图里的 `notify_Article()` 和 `notify_Tweet()`——再把函数内容直接展开、塞进调用它的地方（内联），运行时不多花一点开销（零成本）。
- **动态分发**：`fn notify(item: &dyn Summary)` 说的是“一个实现了 `Summary` 的东西，具体是什么类型，等程序跑起来再说”。程序跑到调用 `summarize()` 的那一步，才去查一张表（虚表，vtable），找出“这种类型的 `summarize()` 在哪儿”——可能是 `Article::summarize()`，也可能是 `Tweet::summarize()`。
- `Static ~~~ Dynamic` 这一行是一条看不见的连线，只用来把两个方框的位置排开，图上看不到。

> **Python 里对应的做法**：Python *永远* 用的是动态分发（运行时用 `getattr` 找方法）。Rust 默认用静态分发（单态化——编译器为每一种具体类型各生成一份专门的代码）。只有当你需要运行时的多态时，才用 `dyn Trait`。
>
> 📌 **另请参阅：** [第 11 章 — From/Into trait](ch11-from-and-into-traits.md) 深入讲解转换 trait（`From`、`Into`、`TryFrom`）。

> **📖 名词解释**
> - **`getattr`**：Python 的内置函数，按名字取出一个对象的方法或属性：`getattr(shape, "area")` 就是 `shape.area`。Python 每次调用方法，都是在运行时这样按名字找的。
> - **单态化（monomorphization）**：编译的时候，编译器为每一种填进来的具体类型各抄一份专用代码。
> - **具体类型（concrete type）**：已经确定了的名字，比如 `Article`、`i32`，不是空格 `T`。
> - **多态（polymorphism）**：同一段代码能应付多种类型。“运行时的多态”是说：具体是哪种类型，要等程序跑起来才知道。
> - **虚表（vtable）**：动态分发时查的那张表，里面记着“这种类型的各个方法在哪儿”。
> - **内联（inline）**：编译器不写“跳过去调用”的指令，而是把函数里的代码原样抄到调用它的位置，省掉跳来跳去的开销。

### 关联类型

Rust 的 trait 可以定义**关联类型**（associated type）——一种“类型空格”，由每一个实现它的类型自己填上。Python 里没有对应的东西：

```rust
// Iterator 定义了一个关联类型 'Item'
trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}

struct Countdown { remaining: u32 }

impl Iterator for Countdown {
    type Item = u32;  // 这个迭代器吐出的是 u32 类型的值
    fn next(&mut self) -> Option<u32> {
        if self.remaining > 0 {
            self.remaining -= 1;
            Some(self.remaining)
        } else {
            None
        }
    }
}
```

`type Item;` 是 `Iterator` 这张清单上留的一个空，意思是“这个迭代器吐出的东西是什么类型，等实现的人来填”。`impl Iterator for Countdown` 里写上 `type Item = u32;`，就是把这个空填成 `u32`。填好以后，清单上其他地方就可以用 `Self::Item` 指代它（`Self` 就是“正在实现这个 trait 的那个类型”）：`fn next(&mut self) -> Option<Self::Item>` 的意思是“每次调用 `next()`，要么给出一个装在 `Some` 里的 `Item`，要么给出 `None`，表示迭代结束”。

在 Python 里，`__iter__` / `__next__` 返回的是 `Any`（任意类型）——你没办法声明“这个迭代器吐出的是 `int`”并让这句话得到强制检查（用 `Iterator[int]` 写的类型提示只是建议，没有约束力）。

### 运算符重载：`__add__` → `impl Add`

Python 用的是魔法方法（magic method，`__add__`、`__mul__`）。Rust 用的是 trait 实现——思路一样，但类型在编译期就检查过了：

```python
# Python
class Vec2:
    def __init__(self, x, y):
        self.x, self.y = x, y
    def __add__(self, other):
        return Vec2(self.x + other.x, self.y + other.y)  # No type checking on 'other'
```

```rust
use std::ops::Add;

#[derive(Debug, Clone, Copy)]
struct Vec2 { x: f64, y: f64 }

impl Add for Vec2 {
    type Output = Vec2;  // 关联类型：+ 算出来的结果是什么类型？
    fn add(self, rhs: Vec2) -> Vec2 {
        Vec2 { x: self.x + rhs.x, y: self.y + rhs.y }
    }
}

let a = Vec2 { x: 1.0, y: 2.0 };
let b = Vec2 { x: 3.0, y: 4.0 };
let c = a + b;  // 类型安全：只允许 Vec2 + Vec2
```

Python 这段代码做了什么：`Vec2` 是一个平面向量，有 `x`、`y` 两个数。`__add__` 规定了加号怎么算：两个向量的 `x` 相加、`y` 相加。可是行尾注释提醒你：对 `other` 完全没有类型检查——传进来的东西有没有 `.x`，要等程序跑起来才知道。

Rust 版里，`impl Add for Vec2` 是让 `Vec2` 学会用加号。`type Output = Vec2;` 是一个关联类型，它回答“加法算出来的结果是 `Vec2`”。`fn add(self, rhs: Vec2) -> Vec2` 里的 `rhs` 是 right-hand side（右边那一个），也就是加号右边的向量。于是 `a + b` 是类型安全的：只允许 `Vec2 + Vec2`。

关键的区别：Python 的 `__add__` 在运行时接受 *任何* `other`（你要么自己动手检查类型，要么就会得到一个 `TypeError`）。Rust 的 `Add` trait 在编译期就强制规定了操作数的类型——`Vec2 + i32` 是编译错误，除非你明确写出 `impl Add<i32> for Vec2`。

> **📖 名词解释**
> - **魔法方法（magic method）**：就是前面的“双下划线方法”。Python 用它们让自己的类型支持 `+`、`*`、`==` 这些运算符。
> - **运算符重载（operator overloading）**：让自己写的类型也能用 `+`、`-`、`*` 这些运算符，运算符具体做什么，由你写的方法决定。
> - **操作数（operand）**：参与运算的值。`a + b` 里，`a` 和 `b` 都是操作数。

---

## 练习

<details>
<summary><strong>🏋️ 练习：通用的 Summary trait</strong>（点击展开）</summary>

**挑战**：定义一个 trait `Summary`，带一个方法 `fn summarize(&self) -> String`。为两个结构体实现它：`Article { title: String, body: String }` 和 `Tweet { username: String, content: String }`。然后写一个函数 `fn notify(item: &impl Summary)`，把摘要打印出来。

<details>
<summary>🔑 参考答案</summary>

```rust
trait Summary {
    fn summarize(&self) -> String;
}

struct Article { title: String, body: String }
struct Tweet { username: String, content: String }

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("{} — {}...", self.title, &self.body[..20.min(self.body.len())])
    }
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("@{}: {}", self.username, self.content)
    }
}

fn notify(item: &impl Summary) {
    println!("📢 {}", item.summarize());
}

fn main() {
    let article = Article {
        title: "Rust is great".into(),
        body: "Here is why Rust beats Python for systems...".into(),
    };
    let tweet = Tweet {
        username: "rustacean".into(),
        content: "Just shipped my first crate!".into(),
    };
    notify(&article);
    notify(&tweet);
}
```

参考答案做了什么：`Article` 的 `summarize()` 把标题和正文的开头（最多 20 个字符）拼在一起，后面加上省略号；`Tweet` 的 `summarize()` 拼出“@用户名：内容”。`notify` 接收任何一个实现了 `Summary` 的东西，把摘要打印出来，所以 `notify(&article)` 和 `notify(&tweet)` 都能编译通过。

**关键要点**：`&impl Summary` 相当于 Rust 版的“带 `summarize` 方法的 Python `Protocol`”。但 Rust 在编译期就检查它——传一个没有实现 `Summary` 的类型进来，是编译错误，而不是运行时的 `AttributeError`。

</details>
</details>

***
