# 4. PhantomData——不携带数据的类型 🔴

> **你将学到：**
> - 为什么会有 `PhantomData<T>` 这个东西，它解决了哪三个问题
> - 生命周期标记（lifetime branding）：靠编译期的检查强制“各管各的范围”，防止不同地方的值被混着用
> - 计量单位模式（unit-of-measure pattern）：保证带单位的数算得安全，不会出现“米加秒”
> - 变型（variance）：协变（covariance）、逆变（contravariance）、不变（invariant）各是什么，`PhantomData` 又是怎样控制它的

> **📖 名词解释**（先混个眼熟，看不懂没关系，后面还会细讲）
> - **编译器 / 编译期 / 运行时**：编译器是“程序还没跑之前，先替你检查代码”的那个程序。编译期像做饭前看菜谱——程序还没跑，编译器在逐行检查；运行时才是真正开火炒菜——程序正在跑。这一章的“魔法”全都发生在编译期。
> - **类型（type）**：给数据贴的“种类标签”。
> - **结构体（struct）**：把几个数据打包在一起组成的一种类型，像一张填了好几栏的登记表。
> - **泛型（generic）**：带“空格”的代码模板，用的时候把具体类型填进去。`T` 就是这样一个空格，叫**类型参数**。
> - **零大小类型（zero-sized type）**：不占任何内存的类型，它的值里什么都没装。
> - **引用（reference）与借用（borrow）**：借用是向值的主人借来用一用；借到手的那张“凭证”就是引用，写成 `&T`。很多人可以同时只读借，但同一时刻只能有一个人可写借（写成 `&mut T`）。
> - **生命周期（lifetime，写成 `'a`）**：给“借用关系能维持多久”做的标记，保证借来的东西还在用时不会被主人扔掉。

## PhantomData 解决了什么问题

先打个比方。

> **💡 生活比喻**
> 寄快递时，你交出去的是一个空箱子，箱子上贴着一张标签：“易碎品，轻拿轻放。”
>
> 箱子里其实什么都没有，可快递员一看到标签，就会按“里面装着易碎品”的规矩来对待它。
>
> 对应到程序里：空箱子是你的结构体，标签就是 `PhantomData`，照着标签办事的快递员是编译器，标签上写的“易碎品”就是你在尖括号里填的那个类型（代码里叫 `T`）。

回到技术本身。`PhantomData<T>` 是一个零大小类型。它告诉编译器：“这个结构体在逻辑上和 `T` 相关联，尽管它并不包含一个 `T`。” 这张标签会影响三件事：变型、drop 检查，以及 auto trait 的推断——而它自己一点内存都不占。

> **📖 名词解释**
> - **变型（variance）**：一个泛型类型能不能换成“相近的另一种类型”来用的规则。本章后半部分专门讲。
> - **drop 检查（drop check）**：drop 就是把一个值扔掉。有的值在被扔掉时会运行一段清理代码，编译器要检查这段清理会不会碰到已经作废的数据，这就是 drop 检查。
> - **auto trait（自动 trait）**：不用你自己写、由编译器根据结构体的字段自动推断出来的 trait（能力清单）。`Send`、`Sync` 是两个常见的例子，它们和线程（程序里独立干活的流水线）有关。本章不用弄懂它们，只要记住：`PhantomData` 会影响编译器对它们的推断。
> - **推断（inference）**：编译器自己“推出来”的结论，不用你亲手写。

下面这个结构体叫 `Slice`。先看不加标签时编译器不知道什么，再看加上标签以后它又知道了什么：

```rust
// ============================================================
// 重点：PhantomData 的核心作用——告诉编译器“这个类型和哪个类型有关系”
// ============================================================
// 核心概念：PhantomData<T> 是零大小类型，自己不存任何数据，
// 但它会让编译器“以为”你的结构体和 T 有关系。这会影响三件事：
//   1. 变型（variance）——能不能换成“子类型”来用
//   2. drop 检查——析构（把值扔掉时的清理）会不会用到 T
//   3. auto trait（比如 Send/Sync）的自动推导

use std::marker::PhantomData;

// 没有 PhantomData 时：
struct Slice<'a, T> {
    ptr: *const T,
    len: usize,
    // 问题：编译器不知道这个结构体是从 'a 借来的，
    // 也不知道它和 T 有关系（drop 检查要用到这条信息）
}

// 有 PhantomData 时：
// ↓ 'a 是生命周期参数（要填的是“借多久”），T 是类型参数（要填的是类型）
struct Slice<'a, T> {
    ptr: *const T,
    len: usize,
    // ↓ PhantomData<&'a T> 让编译器知道：这个结构体借着 'a 这段时间的 T
    //   _marker 这个字段在运行时占 0 字节
    _marker: PhantomData<&'a T>,
    // 现在编译器知道了三件事：
    // 1. 这个结构体以生命周期 'a 借用数据
    // 2. 它对 'a 协变（生命周期可以缩短）
    // 3. drop 检查会考虑 T
}
```

> **📖 名词解释**
> - **裸指针（raw pointer，写成 `*const T`）**：只记着一个地址的指针。它自己不带生命周期，编译器也不像对引用那样替它把关。
> - **`usize`**：一种非负的整数类型，这里用来记“有几个元素”。

`PhantomData` 的用法可以归成三大职责：

| 职责 | 示例 | 作用 |
|-----|---------|-------------|
| **生命周期绑定** | `PhantomData<&'a T>` | 编译器把这个结构体看成“借着 `'a` 这段时间的东西” |
| **所有权模拟** | `PhantomData<T>` | 做 drop 检查时，编译器认定结构体拥有一个 `T` |
| **变型控制** | `PhantomData<fn(T)>` | 让结构体对 `T` 逆变 |

后面的几节会把这张表一行一行展开，中间还会插进一个很实用的用法——计量单位模式。

### 生命周期标记：给值打上“出生地”

第一个职责：用 `PhantomData` 防止不同“会话”或“上下文”中的值被混用。“会话”“上下文”听着抽象，先打个比方。

> **💡 生活比喻**
> 游乐场有 A、B 两个寄存处。你把包存进 A 处，拿到一块号码牌，牌上印着 A 处的标记。
>
> 取包时，你得回 A 处。要是走到 B 处，把牌子递过去，就乱套了：两个寄存处的柜子各编各的号，你这块“7 号牌”在 B 处指的可能是别人的包。所以 B 处的规矩是：只认印着自己标记的牌子。
>
> 对应到程序里：寄存处是 `Arena`（一块集中存放数据的地方），号码牌是 `ArenaHandle`（句柄），牌上的标记就是 `PhantomData<&'arena ()>`。查牌子的不是别人，是编译器——它一发现生命周期对不上，就不让你的代码通过。

```rust
// ============================================================
// 生命周期标记（Lifetime Branding）—— 防止把不同地方的值混着用
// ============================================================
// 核心概念：用 PhantomData<&'arena ()> 给句柄打上“出生地”标记。
// 不同 arena 发出来的句柄，带着不同的生命周期；编译器一看生命周期对不上，
// 就不许把 A arena 的句柄拿给 B arena 用。这种技术也叫“branding”（品牌标记）。

use std::cell::RefCell;  // → RefCell 提供“内部可变性”，借用规则改到运行时才检查
use std::marker::PhantomData;

/// 一个只在特定 arena 的生命周期之内有效的句柄
// ↓ 'arena 这个生命周期参数，把句柄和“造出它的那个 Arena”绑在一起
struct ArenaHandle<'arena> {
    index: usize,
    // ↓ PhantomData<&'arena ()> 是零大小标记，() 没有数据
    //   但 'arena 让编译器知道：这个句柄借着“造它的那个 arena”的寿命
    _brand: PhantomData<&'arena ()>,
}

struct Arena {
    // ↓ RefCell<Vec<String>> 允许在只拿着 &self（不可变借用）的情况下修改里面的 Vec
    data: RefCell<Vec<String>>,
}

impl Arena {
    fn new() -> Self {
        Arena { data: RefCell::new(Vec::new()) }
    }

    /// 分配一个字符串，并返回带标记的句柄
    // ↓ 返回类型 ArenaHandle<'_> —— 它的生命周期绑定到 &self
    //   '_ 的意思是“让编译器自己推断”：返回的句柄，寿命和 arena 一致
    fn alloc(&self, value: String) -> ArenaHandle<'_> {
        // ↓ borrow_mut() 拿到可变借用（运行时检查，有冲突就 panic）
        let mut data = self.data.borrow_mut();
        let index = data.len();
        // ↓ Vec::push 在末尾添加一个元素
        data.push(value);
        ArenaHandle { index, _brand: PhantomData }
    }

    /// 通过句柄查找——只接受来自本 arena 的句柄
    // ↓ get<'a>(&'a self, handle: ArenaHandle<'a>)
    //   handle 和 self 必须有相同的生命周期 'a——
    //   这样就迫使 handle 来自同一个 arena（这就是“生命周期绑定”带来的类型安全）
    fn get<'a>(&'a self, handle: ArenaHandle<'a>) -> String {
        let data = self.data.borrow();
        // ↓ data[handle.index] 按下标访问，.clone() 克隆一份 String（因为要把所有权交出去）
        data[handle.index].clone()
    }
}

fn main() {
    let arena1 = Arena::new();
    let handle1 = arena1.alloc("hello".to_string());

    // 不能把 handle1 用到另一个 arena 上——生命周期对不上
    // let arena2 = Arena::new();
    // arena2.get(handle1); // ❌ 生命周期不匹配

    println!("{}", arena1.get(handle1)); // ✅
}
```

> **📖 名词解释**
> - **句柄（handle）**：一个“凭它找回东西”的小凭证，自己不带东西本身。代码里的 `ArenaHandle` 只存了一个编号 `index`。
> - **会话（session）/ 上下文（context）**：某一段特定的使用范围。代码里的一个 `Arena`，就可以看成这样一个范围。
> - **`()`**：单元类型，没有任何数据。代码里只是借用它的“寿命”，所以这张“号码牌”一个字节都不占。
> - **内部可变性（interior mutability）**：手里只有只读借用，也能修改里面的内容。`RefCell` 是提供这种能力的收纳盒，它把借用规则的检查挪到运行时，一旦冲突就 **panic**（程序报错停下）。
> - **`'_`**：一个占位符，意思是“这里的生命周期让编译器自己推断”。

注意，生命周期对不对，全在编译期（看菜谱的阶段）就查完了。标记是零大小的，牌子本身不多占一个字节。容易踩的坑：拿 A 处的牌子去 B 处取包（就像代码里注释掉的那两行），编译器会报“生命周期不匹配”，程序根本编译不过。

### 计量单位模式：米不能加秒

第二个用法：让带单位的数算得安全。编译器在编译期就防止不兼容的单位混用，运行时一点开销都没有。

> **💡 生活比喻**
> 有人问你：“3 米加 5 秒等于几？”你只能摇头——单位不同的数，加在一起没有意义。
>
> 所以记账时有个规矩：每个数字后面都要写清单位。同单位的数才能相加；米除以秒，得到的新单位是米每秒。
>
> 对应到程序里：数字是 `f64`（能存小数的类型）；写在数字“后面”的单位，是 `Meters`、`Seconds` 这些标记类型。它们贴在数值上，不占地方。算得对不对，编译器在看菜谱的阶段就查清楚了。

```rust
// ============================================================
// 计量单位模式（Unit-of-Measure）—— 编译期单位安全
// ============================================================
// 核心概念：用零大小的标记类型表示物理单位（Meters、Seconds），
// 再用 PhantomData 把单位贴到数值上。单位不同，值的类型就不同，
// 编译器据此拦住“Meters + Seconds”这种没有意义的运算。
// 运行时零开销——PhantomData 不占内存，Quantity<Meters> 和 f64 的布局一模一样。

use std::marker::PhantomData;
use std::ops::{Add, Mul};  // → Add、Mul 是“运算符重载”的 trait（分别对应 + 和 *）

// 单位标记类型（零大小，什么都不装）
struct Meters;
struct Seconds;
struct MetersPerSecond;

// ↓ #[derive] 让编译器自动派生几个能力：
//   Debug（能用 {:?} 打印）、Clone（能 .clone() 克隆）、Copy（按值复制，而不是把原值搬走）
#[derive(Debug, Clone, Copy)]
struct Quantity<Unit> {
    value: f64,
    _unit: PhantomData<Unit>,  // → 零大小标记，带着“单位”这条信息
}

// ↓ impl<U> Quantity<U>：对所有单位 U 都通用的方法
impl<U> Quantity<U> {
    // ↓ new(value: f64) -> Self：造出一个带单位的量
    fn new(value: f64) -> Self {
        Quantity { value, _unit: PhantomData }
    }
}

// 只能加相同单位的量：
// ↓ impl<U> Add for Quantity<U>：给“同一种单位”的 Quantity 实现 + 号
//   Add trait 要求实现 add 方法，并指定关联类型 Output（结果是什么类型）
impl<U> Add for Quantity<U> {
    type Output = Quantity<U>;  // → 相同单位相加，结果还是同一种单位
    fn add(self, rhs: Self) -> Self::Output {
        Quantity::new(self.value + rhs.value)
    }
}

// Meters / Seconds = MetersPerSecond（自己动手写的实现）
// ↓ impl std::ops::Div<Quantity<Seconds>> for Quantity<Meters>
//   这是只针对“这一组具体单位”的特化实现——只允许 Meters 除以 Seconds
impl std::ops::Div<Quantity<Seconds>> for Quantity<Meters> {
    type Output = Quantity<MetersPerSecond>;  // → 结果的单位是 MetersPerSecond
    fn div(self, rhs: Quantity<Seconds>) -> Quantity<MetersPerSecond> {
        Quantity::new(self.value / rhs.value)
    }
}

fn main() {
    // ↓ Quantity::<Meters>::new 用 turbofish 明确写出单位类型
    let dist = Quantity::<Meters>::new(100.0);
    let time = Quantity::<Seconds>::new(9.58);
    let speed = dist / time; // Quantity<MetersPerSecond>
    // ↓ {:.2} 把 f64 格式化成保留 2 位小数
    println!("Speed: {:.2} m/s", speed.value); // 10.44 m/s

    // let nonsense = dist + time; // ❌ 编译错误：Meters 和 Seconds 不能相加
}
```

> **这纯粹是类型系统的魔法**——`PhantomData<Meters>` 是零大小的，所以 `Quantity<Meters>` 在内存里的布局和 `f64` 一模一样。运行时没有任何“多包一层”的开销，可编译期却有了完整的单位安全。

> **📖 名词解释**
> - **类型系统（type system）**：Rust 里关于“有哪些类型、它们各自能怎么用”的一整套规则。
> - **布局（layout）**：数据在内存里的摆法。布局一样，占的地方就一样。
> - **运算符重载（operator overloading）**：让自己写的类型也能用 `+`、`*`、`/` 这些符号。做法是实现 `Add`、`Mul`、`Div` 这些 trait（能力清单）。
> - **`#[derive]`（自动派生）**：让编译器自动替你写出某些常见能力的代码。`Debug` 让你能用 `{:?}` 打印，`Clone` 给你 `.clone()`，`Copy` 让值按值复制而不是被搬走。
> - **关联类型（associated type）**：trait 里留的一个空格，用来写明“结果是什么类型”，比如代码里的 `type Output`。
> - **turbofish**：一种像小鱼的写法，用来明确写出“把哪个类型填进空格”。代码里 `Quantity` 后面那串带尖括号的 `::` 就是它。

### PhantomData 与 Drop 检查

第三个职责：让编译器在 drop 检查时做出正确的决定。编译器检查一个结构体的析构函数会不会访问已经失效的数据时，就会用 `PhantomData` 来做决定。

> **💡 生活比喻**
> 退房时，客人要按酒店的规定做一遍清洁。这就是析构函数：值被扔掉时运行的清理代码。酒店得提前想清楚一件事：这位客人做清洁时，会不会用到房间里的东西？
>
> 如果会用到，酒店就得要求：“房间里的东西，要等客人退完房才能搬走。” 如果客人的清洁单根本不碰房间里的东西，就不必这么要求，规矩可以宽松些。
>
> 对应到程序里：客人退房，是值被 drop；清洁单会不会碰房间里的东西，对应你的结构体“在逻辑上拥有不拥有 `T`”。这正是你贴 `PhantomData` 标签时告诉编译器的事。

```rust
// ============================================================
// PhantomData 与 Drop 检查 —— 控制编译器对“析构函数”的假设
// ============================================================
// 核心概念：编译器在检查析构顺序是否安全（drop check）时，会参考
// PhantomData 的类型参数（尖括号里填的那个类型）。
// PhantomData<T> 让编译器假设结构体可能拥有 T，
// 从而要求 T 比结构体活得久；PhantomData<*const T> 则更宽松。

use std::marker::PhantomData;

// PhantomData<T> —— 编译器假设我们可能会 drop 一个 T
// 这意味着 T 必须比我们的结构体活得久
// ↓ _marker: PhantomData<T> 表示“我在逻辑上拥有一个 T”
//   即使 ptr 是 *const T（裸指针，本身不带生命周期），
//   PhantomData<T> 也让 drop 检查认为：此结构体持有 T 的所有权
struct OwningSemantic<T> {
    ptr: *const T,
    _marker: PhantomData<T>,  // “我在逻辑上拥有一个 T”
}

// PhantomData<*const T> —— 编译器假设我们不拥有 T
// 更宽松——T 不需要比我们活得久
// ↓ PhantomData<*const T> 不包含 T 的所有权信息（裸指针对 drop 检查是中性的：
//   编译器不会因为看到一个裸指针，就认定你拥有它指的东西）
//   所以编译器不要求 T 比结构体活得久
struct NonOwningSemantic<T> {
    ptr: *const T,
    _marker: PhantomData<*const T>,  // “我只是指向 T”
}
```

> **📖 名词解释**
> - **析构函数（destructor）**：一个值被扔掉时自动运行的清理代码。
> - **中性**：既不算“拥有”，也不算“不拥有”。编译器不会因为看到一个裸指针，就认定你拥有它指着的东西。

**实用规则**：包装裸指针时，要谨慎选择 `PhantomData` 里填什么：
- 写的是拥有数据的容器？ → `PhantomData<T>`
- 写的是“视图”或“引用”类型（只看着别人的数据，自己不拥有）？ → `PhantomData<&'a T>` 或 `PhantomData<*const T>`

### 变型——为什么 PhantomData 的类型参数很重要

这是本章最难的一节。别急，我们一步一步来：先弄清“变型”在问什么，再打比方，最后回到代码。

**变型**（variance）决定一件事：一个泛型类型里填的类型参数，能不能换成它的子类型或父类型继续用。在 Rust 里，说一个类型是另一个类型的**子类型**，意思是它“具有更长的生命周期”；**父类型**就是反过来，生命周期更短的那一个。

变型搞错了，后果只有两种：要么好的代码被拒绝，要么不健全的代码被接受。

> **📖 名词解释**
> - **类型参数 / 生命周期参数**：泛型“空格”里要填的东西。填类型的叫类型参数，比如 `T`；填“借多久”的叫生命周期参数，比如 `'a`。
> - **子类型 / 父类型（subtype / supertype）**：在 Rust 里，“子类型”指生命周期更长的那个，“父类型”指生命周期更短的那个。
> - **`'long` / `'short`**：本章用来示意“较长的生命周期”和“较短的生命周期”的记号。
> - **健全（sound）**：代码确实像 Rust 承诺的那样安全。“不健全”就是有安全漏洞。
> - **`&'a T`**：一个只读借用，`'a` 是它能维持多久。
> - **`fn(T)`**：函数的类型。`T` 写在括号里，叫“参数位置”。
> - **`&mut T`**：可写借用。
> - **`Cell`、`UnsafeCell`**：两种带“内部可变性”的类型：手里只有只读借用，也能改里面的内容。

> **💡 生活比喻**
> 把一个引用想成一张**借条**：凭着它，你可以去找主人看一样东西。借条上盖着有效期，这就是生命周期。有效期长的记作 `'long`，短的记作 `'short`。
>
> - **协变**：门卫只要求“今天之内有效的借条”。你掏出一张到年底才过期的，他当然放行。长的能顶替短的，方向是“长换短”。
> - **逆变**：现在要挑的不是借条，而是一位“看借条的人”（函数）。一位连“只有效一小会儿的借条”都能处理的看条员，拿到年底才过期的借条，当然也没问题。所以在需要“看长期借条的人”的地方，可以派这位“连短期借条都能看的人”去。方向反了过来，是“短换长”。
> - **不变**：一个可以往里放借条的抽屉（可写借用），外面贴着“放长期借条”。要是允许把它当成“放短期借条的抽屉”来用，就会有人往里放一张快过期的借条。之后另一个人按“长期借条”来取，拿到的其实早作废了。所以两个方向都不许换。
>
> 对应到程序里：借条是引用 `&T`，有效期是生命周期，“看借条的人”是函数 `fn(T)`，抽屉是可写借用 `&mut T`。

```mermaid
graph LR
    subgraph 协变
        direction TB
        A1["&'long T"] -->|"可以变成"| A2["&'short T"]
    end

    subgraph 逆变
        direction TB
        B1["fn(&'short T)"] -->|"可以变成"| B2["fn(&'long T)"]
    end

    subgraph 不变
        direction TB
        C1["&'a mut T"] ---|"不可替换"| C2["&'b mut T"]
    end

    style A1 fill:#d4efdf,stroke:#27ae60,color:#000
    style A2 fill:#d4efdf,stroke:#27ae60,color:#000
    style B1 fill:#e8daef,stroke:#8e44ad,color:#000
    style B2 fill:#e8daef,stroke:#8e44ad,color:#000
    style C1 fill:#fadbd8,stroke:#e74c3c,color:#000
    style C2 fill:#fadbd8,stroke:#e74c3c,color:#000
```

图里画的就是这三条规则：协变是“长换短”；逆变方向反过来，是“短换长”；不变则两个方向都不行。

#### 三种变型

把上面的规则整理成一张表。第三列最关键：

| 变型 | 含义 | “我可以替换……” | Rust 示例 |
|----------|---------|---------------------|--------------|
| **协变** | 子类型正向传递 | 期望 `'short` 处用 `'long` ✅ | `&'a T`、`Vec<T>`、`Box<T>` |
| **逆变** | 子类型反向传递 | 期望 `'long` 处用 `'short` ✅ | `fn(T)`（参数位置） |
| **不变** | 不允许替换 | 两个方向都不行 ✅ | `&mut T`、`Cell<T>`、`UnsafeCell<T>` |

用借条的话说：协变这一行是“要短期借条的地方，长期借条也行”；逆变这一行是“要能看长期借条的人的地方，派连短期借条都能看的人也行”；不变这一行是“谁也不能顶替谁”。

#### 为什么 `&'a T` 对 `'a` 协变

先看协变。门卫只要求“今天之内有效”的借条，你掏出一张到年底才过期的，当然能过。放到代码里，做这件事的就是 `print_str(&owned)` 这一行。

```rust
// ============================================================
// 协变示例：&'a T 对 'a 协变
// ============================================================
// 核心概念：协变的意思是，拿“活得更久的引用”去顶替“活得更短的引用”是允许的。
// &'long str 可以用在期望 &'short str 的地方——因为一个活得更久的引用，
// 一定满足“只需要活那么短”的要求。这是安全的。

// ↓ print_str(s: &str) 的参数是一个字符串切片的引用，生命周期多长都行
//   （字符串切片 &str：借着看一段文字，自己不拥有它）
fn print_str(s: &str) {
    println!("{s}");
}

fn main() {
    // ↓ String::from 在堆上（仓库）分配一个字符串，变量 owned 拥有它
    let owned = String::from("hello");
    // owned 会活到函数结束（这就是 'long）
    // print_str 只要求参数在调用这一下有效（这就是 'short）
    // ↓ &owned 先得到一个 &String，再被自动转换成 &str（自动解引用强制转换）
    print_str(&owned); // ✅ 协变：'long → 'short 是安全的
    // 更长的引用总是可以用于需要更短引用的地方。
}
```

为什么这样是安全的？因为一个活得更久的引用，一定满足“只需要活这么短”的要求。反过来就不行：拿一张快过期的借条，去顶“到年底才过期”的要求，门卫不会放行。

#### 为什么 `&mut T` 对 `T` 不变

换成能往里放东西的“抽屉”，规矩立刻变严。下面这个 `evil` 函数故意写出了危险的做法。它能不能通过编译，取决于 `&mut T` 对 `T` 是不是协变。

```rust
// ============================================================
// 不变性的例子：&mut T 对 T 不变（防止悬垂引用）
// ============================================================
// 核心概念：如果 &mut T 对 T 是协变的，就能把一个 &'short str 写进
// 本该放 &'static str 的位置；等那个短命的引用过期以后，它就成了悬垂指针。
// 不变性（invariance）拦住了这种替换，保证 &'static str 和 &'a str
// 在可变引用里不能互换。

// 如果 &mut T 对 T 协变，这段代码就能编译通过：
// ↓ s: &mut &'static str 是一个可变引用，指向一个“存放 &'static str 的格子”
//   意味着通过 *s 可以改写这个格子里存的引用
fn evil(s: &mut &'static str) {
    // 这样我们就能把一个生命周期很短的 &str，写进本该放 &'static str 的格子！
    let local = String::from("temporary");
    // ↓ *s = &local 会把 &local（只在本次函数内有效）存进 *s
    //   如果允许，调用方拿到的 &'static str 就指向已经销毁的 local —— 悬垂引用！
    // *s = &local; // ← 会造出一个悬垂的 &'static str
}

// 不变性拦住了这种情况：在可变引用里，&'static str ≠ &'a str。
// 编译器干脆拒绝这种替换。
```

正因为 `&mut T` 对 `T` 是不变的，这种危险代码过不了编译器这一关。这就是不变的价值：可变的东西必须保持精确的类型，`&'static str` 和 `&'a str` 在可变引用里不能互换。

> **📖 名词解释**
> - **悬垂引用（dangling reference）**：还指着某个东西的引用，可那个东西已经被扔掉了。
> - **`'static`**：一种生命周期，意思是“整个程序运行期间都有效”。
> - **`*s`（解引用）**：顺着引用 `s`，摸到它指着的那一格。
> - **字符串切片（`&str`）**：借着看一段文字的引用，自己不拥有这段文字。

#### PhantomData 如何控制变型

规则只有一句话：`PhantomData<X>` 赋予你的结构体**与 `X` 相同的变型**。换句话说，标签上写的是什么类型，你的结构体就照它的脾气来。下面三个结构体都带着同一个 `T`，只是标签不同，脾气就完全不同。

```rust
// ============================================================
// PhantomData 如何控制变型
// ============================================================
// 核心概念：PhantomData<X> 让你的结构体照搬 X 的变型规则。
// 只要换一换 PhantomData 尖括号里填的类型，就能精确控制结构体
// 对 T、对 'a 分别是哪种变型，从而在编译期保证内存安全。

use std::marker::PhantomData;

// 对 'a 协变——Ref<'long> 可以当 Ref<'short> 用
// ↓ PhantomData<&'a T>：&'a T 对 'a 协变、对 T 也协变，
//   所以 Ref 对 'a 和 T 也都协变
struct Ref<'a, T> {
    ptr: *const T,
    _marker: PhantomData<&'a T>,  // 对 'a 协变，对 T 协变
}

// 对 T 不变——防止 T 的生命周期被不健全（不安全）地缩短
// ↓ PhantomData<&'a mut T>：&'a mut T 对 'a 协变、对 T 不变，
//   所以 MutRef 对 T 不变（可变引用必须保持精确的类型）
struct MutRef<'a, T> {
    ptr: *mut T,
    _marker: PhantomData<&'a mut T>,  // 对 'a 协变，对 T 不变
}

// 对 T 逆变——适合放“回调”的容器
// ↓ PhantomData<fn(T)>：fn(T) 里 T 出现在参数位置，所以对 T 逆变
//   CallbackSlot<Short> 可以转成 CallbackSlot<Long>（方向反了过来）
struct CallbackSlot<T> {
    _marker: PhantomData<fn(T)>,  // 对 T 逆变
}
```

**PhantomData 变型速查表**：

| PhantomData 类型 | 对 `T` 的变型 | 对 `'a` 的变型 | 使用场景 |
|------------------|--------------------|--------------------|-----------|
| `PhantomData<T>` | 协变 | — | 你在逻辑上拥有一个 `T` |
| `PhantomData<&'a T>` | 协变 | 协变 | 你以生命周期 `'a` 借用一个 `T` |
| `PhantomData<&'a mut T>` | **不变** | 协变 | 你可变地借用 `T` |
| `PhantomData<*const T>` | 协变 | — | 指向 `T` 的非拥有型指针 |
| `PhantomData<*mut T>` | **不变** | — | 非拥有型可变指针 |
| `PhantomData<fn(T)>` | **逆变** | — | `T` 出现在参数位置 |
| `PhantomData<fn() -> T>` | 协变 | — | `T` 出现在返回位置 |
| `PhantomData<fn(T) -> T>` | **不变** | — | `T` 同时出现在两个位置会相互抵消 |

> **📖 名词解释**
> - **`*const T` / `*mut T`**：两种裸指针（只记地址，不拥有它指的东西）。前者只读，后者可写。
> - **“—”**：这一行没有 `'a`，谈不上对 `'a` 的变型。
> - **相互抵消**：`T` 在参数位置时要求逆变，在返回位置时要求协变。两个要求同时出现、互相打架，结果就是不变。
> - **回调（callback）**：先交给别人、等事情发生时再被调用的一段函数，像“留个电话，有事打给你”。

#### 实战示例：选错变型会怎样

变型选得对不对，不光关系到安全，还直接影响别人用你这个类型时顺不顺手。下面看一个会话令牌的例子。

```rust
// ============================================================
// 实战示例：会话令牌该选哪种变型
// ============================================================
// 核心概念：PhantomData 的变型选得对不对，直接影响别人用你这个类型时顺不顺手
// （术语叫“API 的人体工程学”就是这个意思）。
// 用 PhantomData<&'a ()>（协变），调用方就能自然地把生命周期缩短；
// 要是误用 PhantomData<fn(&'a ())>（逆变），没问题的代码也会被编译器拒绝。

use std::marker::PhantomData;

// 一个令牌，它用“会话”的生命周期来给值做标记。
// 它必须对 'a 协变——否则调用方把令牌交给一个“只要更短借用”的函数时，
// 就没办法把生命周期缩短。
struct SessionToken<'a> {
    id: u64,
    // ↓ PhantomData<&'a ()>：对 'a 协变，允许把 SessionToken<'long> 当作 SessionToken<'short> 用
    _brand: PhantomData<&'a ()>,  // ✅ 协变——调用方可以缩短 'a
    // _brand: PhantomData<fn(&'a ())>,  // ❌ 逆变——用起来会很不顺手
    // _brand: PhantomData<&'a mut ()>;  // 对 'a 仍然协变（对 T 不变，但这里 T 固定是 ()）
}

// ↓ use_token(token: &SessionToken<'_>)：接受任意生命周期的借用
//   SessionToken<'_> 里的 '_ 由调用方那边推断
fn use_token(token: &SessionToken<'_>) {
    println!("Using token {}", token.id);
}

fn main() {
    // ↓ 构造 SessionToken，生命周期 'a 被推断成 token 这个变量的生命周期
    let token = SessionToken { id: 42, _brand: PhantomData };
    use_token(&token); // ✅ 没问题，因为 SessionToken 对 'a 协变
}
```

> **📖 名词解释**
> - **会话令牌（session token）**：一张凭证，上面只有一个编号 `id`，并且被“会话”的生命周期打上了标记。
> - **会话（session）**：一次连续的使用过程。
> - **API**：别人使用你写的代码时看到的那一面，比如函数名、参数、类型。**人体工程学**在这里指“用起来顺不顺手”。
> - **调用方**：使用你的类型、调用你的函数的那个人。

> **决策规则**：从 `PhantomData<&'a T>`（协变）开始。只有当你的类型会让外面的人可写地用到 `T` 时，才换成 `PhantomData<&'a mut T>`（不变）。几乎不要用 `PhantomData<fn(T)>`（逆变）——它只在做“存回调”的场景里才是对的。

> **要点总结——PhantomData**
> - `PhantomData<T>` 带着类型和生命周期信息，而且没有运行时开销
> - 用在生命周期标记、变型控制、计量单位模式这三件事上
> - drop 检查：`PhantomData<T>` 告诉编译器，你的类型在逻辑上拥有一个 `T`

> **另请参阅：**[第 3 章——Newtype 与类型状态](ch03-the-newtype-and-type-state-patterns.md)，了解使用 PhantomData 的类型状态模式。[第 12 章——Unsafe Rust](ch12-unsafe-rust-controlled-danger.md)，了解 PhantomData 如何与裸指针交互。

---

### 练习：基于 PhantomData 的计量单位 ★★（约 30 分钟）

动手试试：把计量单位模式扩展一下，让它支持：
- `Meters`、`Seconds`、`Kilograms`
- 相同单位的加法
- 乘法：`Meters * Meters = SquareMeters`
- 除法：`Meters / Seconds = MetersPerSecond`

<details>
<summary>🔑 答案</summary>

```rust
// ============================================================
// 练习答案：扩展的计量单位模式
// ============================================================
// 核心概念：给每种单位定义一个零大小标记类型，再通过运算符重载 trait
// （Add、Mul、Div）实现类型安全的物理量运算。乘法产生新单位（面积），
// 除法产生复合单位（速度）。全部在编译期检查，运行时零开销。

use std::marker::PhantomData;
use std::ops::{Add, Mul, Div};  // → 加法、乘法、除法三个运算符 trait

// ↓ 每个单位都是零大小标记类型；#[derive(Clone, Copy)] 让它们可以按值复制
#[derive(Clone, Copy)]
struct Meters;
#[derive(Clone, Copy)]
struct Seconds;
#[derive(Clone, Copy)]
struct Kilograms;
#[derive(Clone, Copy)]
struct SquareMeters;
#[derive(Clone, Copy)]
struct MetersPerSecond;

#[derive(Debug, Clone, Copy)]
struct Qty<U> {
    value: f64,
    _unit: PhantomData<U>,
}

impl<U> Qty<U> {
    fn new(v: f64) -> Self { Qty { value: v, _unit: PhantomData } }
}

// ↓ impl<U> Add for Qty<U>：相同单位才能相加，结果还是原来的单位
impl<U> Add for Qty<U> {
    type Output = Qty<U>;
    fn add(self, rhs: Self) -> Self::Output { Qty::new(self.value + rhs.value) }
}

// ↓ impl Mul<Qty<Meters>> for Qty<Meters>：特化实现（只为 Meters 写的），Meters × Meters = SquareMeters
//   type Output = Qty<SquareMeters> 表示结果的单位是平方米
impl Mul<Qty<Meters>> for Qty<Meters> {
    type Output = Qty<SquareMeters>;
    fn mul(self, rhs: Qty<Meters>) -> Qty<SquareMeters> {
        Qty::new(self.value * rhs.value)
    }
}

// ↓ 同样的特化实现：Meters / Seconds = MetersPerSecond
impl Div<Qty<Seconds>> for Qty<Meters> {
    type Output = Qty<MetersPerSecond>;
    fn div(self, rhs: Qty<Seconds>) -> Qty<MetersPerSecond> {
        Qty::new(self.value / rhs.value)
    }
}

fn main() {
    // ↓ Qty::<Meters>::new 用 turbofish 指定单位类型
    let width = Qty::<Meters>::new(5.0);
    let height = Qty::<Meters>::new(3.0);
    // ↓ width * height 调用上面特化的 Mul 实现，结果类型是 Qty<SquareMeters>
    let area = width * height; // Qty<SquareMeters>
    println!("Area: {:.1} m²", area.value);

    let dist = Qty::<Meters>::new(100.0);
    let time = Qty::<Seconds>::new(9.58);
    // ↓ dist / time 调用特化的 Div 实现，结果类型是 Qty<MetersPerSecond>
    let speed = dist / time;
    println!("Speed: {:.2} m/s", speed.value);

    // ↓ width + height 是相同单位相加，类型匹配 ✅
    let sum = width + height; // 相同单位 ✅
    println!("Sum: {:.1} m", sum.value);

    // let bad = width + time; // ❌ 编译错误：Meters 和 Seconds 不能相加
}
```

</details>

***
