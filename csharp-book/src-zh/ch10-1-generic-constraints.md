## 泛型约束：C# 的 `where` 约束对比 Rust 的 trait 约束 {#generic-constraints-where-vs-trait-bounds}

> **你将学到什么：** Rust 的 trait 约束（trait bound）和 C# 的 `where` 约束有什么不同；`where` 子句怎么写；带条件的 trait 实现（conditional trait implementation）；关联类型（associated type）；还有高阶 trait 约束（higher-ranked trait bounds，简称 HRTB）。
>
> **难度：** 🔴 高级

先打个比方。

> **💡 生活比喻**
> 学校话剧社要招一名新演员，名额只有一个，名字先空着。招新启事上不能什么都不写，得写清楚报名条件，比如“必须是本校学生”“会背台词”“能随叫随到”。来报名的人本事各不相同，但只有把这几条都做到的，才有资格把名字填进这个空位。
>
> 对应到程序里：空着的名额是泛型代码里的空格（类型参数 `T`）；报名的人是填进空格的类型；报名条件是约束。C# 的三个条件正好对得上：“必须是本校学生”是 `class`（规定必须是哪一类），“会背台词”是 `IEntity`（规定必须会做哪些事），“能随叫随到”是 `new()`（规定必须能随时造出一个来）。Rust 这边提条件的办法叫 trait 约束：把“要会做的几件事”写成一张张能力清单，填进来的类型必须都做到。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **泛型（generics）**：带“空格”的代码模板，用的时候把具体类型填进去。空格的名字叫**类型参数（type parameter）**，比如 `<T>` 里的 `T`。
> - **约束（constraint）、泛型约束（generic constraint）**：给空格提的要求，意思是“填进来的类型必须满足这些条件”。
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。一个类型把清单上的事都做到了，就叫“实现了这个 trait”。
> - **trait 约束（trait bound）**：Rust 写约束的办法：要求填进空格的类型必须实现某几张能力清单，比如 `T: Clone` 读作“`T` 必须实现 `Clone` 这张清单”。因为它拿 trait 来提要求，所以叫 trait 约束。
> - **`where` 子句（where clause）**：用 `where` 开头、专门写约束的那几行。C# 和 Rust 都有 `where`，写法不完全一样。
> - **接口（interface）**：C# 里规定“会做哪些事”的一张清单，和 Rust 的 trait 很像，但规矩不完全一样。名字通常以 `I` 开头，比如 `IEntity`。

### C# 的泛型约束

先看 C#。下面这段代码是一个储藏室类 `Repository`，它用一个 `where` 子句，给类型参数 `T` 一口气提了三个条件。后面还有带两个类型参数的转换器，以及泛型接口上的 `out` 和 `in`。

```csharp
// C# 用 where 子句写的泛型约束
public class Repository<T> where T : class, IEntity, new()
{
    public T Create()
    {
        return new T();  // new() 约束允许调用不带参数的构造函数
    }
    
    public void Save(T entity)
    {
        if (entity.Id == 0)  // IEntity 约束提供了 Id 属性
        {
            entity.Id = GenerateId();
        }
        // 保存到数据库
    }
}

// 带约束的多个类型参数
public class Converter<TInput, TOutput> 
    where TInput : IConvertible
    where TOutput : class, new()
{
    public TOutput Convert(TInput input)
    {
        var output = new TOutput();
        // 用 IConvertible 做转换的逻辑
        return output;
    }
}

// 泛型里的协变和逆变（variance）
public interface IRepository<out T> where T : IEntity
{
    IEnumerable<T> GetAll();  // 协变：可以返回派生类型（更具体的类型）
}

public interface IWriter<in T> where T : IEntity
{
    void Write(T entity);  // 逆变：可以接受基类型（更基础的类型）
}
```

先看第一个类。`Repository<T>` 后面的 `where T : class, IEntity, new()` 是一条 `where` 子句：`where` 后面写类型参数 `T`，加一个冒号，再把几个条件用逗号隔开，一个一个列出来。这里有三个条件：

- `class`：`T` 必须是引用类型。`string`、数组，以及用 `class` 定义出来的类型，都属于这一类；`int` 这样的值类型不算。
- `IEntity`：`T` 必须实现 `IEntity` 这张清单。有了这条，类里的代码才敢直接写 `entity.Id`，因为凡是填进来的类型都一定有 `Id`。
- `new()`：`T` 必须带一个不带参数的构造函数，所以代码可以直接写 `new T()`，什么都不用交就造出一个 `T` 来。（C# 规定，`new()` 必须排在最后一个条件。）

`Create`（“造一个”）交回的就是一个 `new T()`。`Save`（“保存”）先看 `entity.Id` 是不是 0：是 0，就调用 `GenerateId()`（“生成一个编号”，这段代码里没有写出它的定义）补一个编号；然后注释说，保存到数据库。

接着往下是 `Converter<TInput, TOutput>`（“转换器”），它有两个类型参数：`TInput` 是输进来的类型，`TOutput` 是交出去的类型。每一个类型参数各有一条 `where` 子句：`TInput` 必须实现 `IConvertible`；`TOutput` 必须是引用类型，还要带不带参数的构造函数。`Convert`（“转换”）先 `new TOutput()` 造出一个空壳 `output`，注释说，用 `IConvertible` 做转换的那段逻辑写在这儿，最后把 `output` 交回去。

最后两段讲的是泛型里的协变和逆变（variance）：`IRepository<out T>` 里的 `out`，和 `IWriter<in T>` 里的 `in`。先打个比方。

> **💡 生活比喻**
> 食堂有一个只出不进的出菜口，和一个只进不出的收餐口。出菜口贴着“出水果”。要是有人需要一个“出水果”的口，你递给他一个“只出苹果”的口，他也照样能收下：苹果本来就是水果。收餐口贴着“收苹果”。要是有人需要一个“收苹果”的口，你给他一个“什么水果都收”的口，也顶得上：能收所有水果的口，当然收得了苹果。
>
> 对应到程序里：水果是基类型，苹果是派生类型，也就是继承下来的、更具体的一种。`IRepository<out T>` 只做一件事：`GetAll()` 交出一串 `T`。`out` 标记的是协变（covariance）：需要“交出水果”的接口时，一个“交出苹果”的接口也顶得上，所以注释说，它可以返回更具体的派生类型。`IWriter<in T>` 只做一件事：`Write(T entity)` 收进一个 `T`。`in` 标记的是逆变（contravariance）：需要“收苹果”的接口时，一个“收水果”的接口也顶得上，所以注释说，它可以接受更基础的基类型。

> **📖 名词解释**
> - **引用类型（reference type）**：C# 的一类类型。这种变量里装的不是数据本身，而是一张写着“数据在哪儿”的便条。`where T : class` 要求 `T` 必须是这一类。
> - **构造函数（constructor）**：专门用来“造出一个新对象”的函数。不带参数的构造函数（parameterless constructor），是造的时候什么都不用交；C# 的 `new()` 约束要的就是它。
> - **属性（property）**：写在 C# 类里的一项数据，比如 `Id`（编号）。
> - **`IConvertible`**：C# 自带的一张清单，意思是“我能把自己转换成别的常见类型”（convert 是“转换”）。`int`、`string` 这些常见类型都实现了它。
> - **`IEnumerable<T>`**：C# 里“一串可以逐个取出来的 `T`”，相当于“可以迭代的东西”。
> - **基类型（base type）和派生类型（derived type）**：派生类型是从基类型继承出来的，比基类型更具体。拿类来说，`Animal`（动物）是基类，继承它的 `Dog`（狗）是派生类（第 1 章讲过）。
> - **协变（covariance）和逆变（contravariance）**：泛型接口上的两种规矩，合称 variance（型变）。协变用 `out` 标记，管“往外交”，允许交出更具体的派生类型；逆变用 `in` 标记，管“往里收”，允许接收更基础的基类型。

### Rust 用 trait 约束写泛型约束

再看 Rust。还是储藏室，这一回要求改用 trait 约束来提。下面这段代码一共五段：基本的 trait 约束、多个类型参数的约束、关联类型、高阶 trait 约束，还有带条件的 trait 实现。

```rust
use std::fmt::{Debug, Display};
use std::clone::Clone;

// 基本的 trait 约束
pub struct Repository<T> 
where 
    T: Clone + Debug + Default,
{
    items: Vec<T>,
}

impl<T> Repository<T> 
where 
    T: Clone + Debug + Default,
{
    pub fn new() -> Self {
        Repository { items: Vec::new() }
    }
    
    pub fn create(&self) -> T {
        T::default()  // Default trait 提供默认值
    }
    
    pub fn add(&mut self, item: T) {
        println!("Adding item: {:?}", item);  // Debug trait：用来打印
        self.items.push(item);
    }
    
    pub fn get_all(&self) -> Vec<T> {
        self.items.clone()  // Clone trait：用来复制一份
    }
}

// 多个 trait 约束的不同写法
pub fn process_data<T, U>(input: T) -> U 
where 
    T: Display + Clone,
    U: From<T> + Debug,
{
    println!("Processing: {}", input);  // Display trait
    let cloned = input.clone();         // Clone trait
    let output = U::from(cloned);       // From trait：用来转换
    println!("Result: {:?}", output);   // Debug trait
    output
}

// 关联类型（和 C# 的泛型约束有点像）
pub trait Iterator {
    type Item;  // 关联类型：用来代替泛型参数
    
    fn next(&mut self) -> Option<Self::Item>;
}

pub trait Collect<T> {
    fn collect<I: Iterator<Item = T>>(iter: I) -> Self;
}

// 高阶 trait 约束（高级）
fn apply_to_all<F>(items: &[String], f: F) -> Vec<String>
where 
    F: for<'a> Fn(&'a str) -> String,  // 这个函数对任何生命周期都适用
{
    items.iter().map(|s| f(s)).collect()
}

// 带条件的 trait 实现
impl<T> PartialEq for Repository<T> 
where 
    T: PartialEq + Clone + Debug + Default,
{
    fn eq(&self, other: &Self) -> bool {
        self.items == other.items
    }
}
```

一段一段看。

**第一段：储藏室 `Repository<T>`。** 结构体和它的 `impl` 块带着同一个 `where` 子句：`T: Clone + Debug + Default`。加号 `+` 把三张能力清单连在一起，读作“`T` 必须同时会做这三张清单上的事”。`impl` 块里又写了一遍，块里的方法才用得上这三张清单的本事：

- `Default` 管的是“交出一份默认值”，所以 `create` 里可以写 `T::default()`，什么都不用交就得到一个 `T`。C# 那边做这件事，靠的是 `new()` 约束。
- `Debug` 管的是“用调试格式打印自己”，所以 `add` 里可以用 `{:?}` 把东西打印出来。
- `Clone` 管的是“复制一份”，所以 `get_all` 可以把整张清单 `self.items` 复制一份再交出去。

`new` 交回的是一个空储藏室：`items` 是一张空清单。

**第二段：`process_data<T, U>`。** 它有两个类型参数，各提各的条件：`T` 要会 `Display` 和 `Clone`，`U` 要会 `From<T>` 和 `Debug`。`Display` 管的是“变成一段给人看的文字”，打印时用 `{}`。`From<T>` 的意思是“能从 `T` 变过来”，所以 `U::from(cloned)` 能把一个 `T` 变成一个 `U`。函数先把 `input` 打印出来，复制一份 `cloned`，把它变成 `U`，打印结果，最后把结果交回去。

这一段是在演示把好几个条件写在一起的办法：同一个类型参数的几个条件用 `+` 连接；几个类型参数各占一行，行尾用逗号隔开。条件很少的时候，Rust 还有一种更省地方的写法：直接写进尖括号，比如 `fn f<T: Display + Clone>(input: T)`，意思和 `where` 子句一样。条件一多，写成 `where` 另起一行，读起来更清楚。

**第三段：关联类型。** 先打个比方。

> **💡 生活比喻**
> 工厂里每条传送带都做同一件事：“吐出下一个”。可有的传送带吐的是零件，有的吐的是纸箱。于是《传送带合格标准》不把“吐什么”写死，只留一个空格：“吐出来的东西：______”。谁来照着这份标准做，谁就自己填：零件厂填“零件”，纸箱厂填“纸箱”。
>
> 对应到程序里：合格标准是 `Iterator` 这张清单（trait）；留的空格是关联类型 `Item`；“吐出下一个”是 `next` 方法。迭代器（iterator）是一条传送带，每次吐出一个元素，直到没有为止。

`Iterator` 这张清单上有两样东西。`type Item;` 是一个关联类型，注释说，它用来代替泛型参数：清单上先空着，等实现的类型填上“我吐出来的是哪种类型”。`next` 方法交回 `Option<Self::Item>`：`Self::Item` 就是“实现的类型填上的那个 `Item`”；外面套着 `Option` 盒子，意思是“可能吐出一个，也可能已经没有了”。

下一张清单 `Collect<T>` 上有一个方法 `collect`，它的参数 `iter` 的类型 `I` 带着一个条件：`Iterator<Item = T>`。它读作：`I` 必须实现 `Iterator` 清单，而且它填的 `Item` 必须正好是 `T`；等号 `=` 的意思就是“把关联类型定下来”。注释说，关联类型和 C# 的泛型约束有点像。

**第四段：高阶 trait 约束。** 先打个比方。

> **💡 生活比喻**
> 你请了一位帮手，替你处理借来的东西。借来的东西能留多久（借期），每件不一定一样：这件借七天，那件只借一天。要是帮手只会处理“借七天”的东西，碰到只借一天的就没辙了。`for<'a>` 像一句更严的要求：“不管借多久，一天也行，一年也行，你都得能处理。”
>
> 对应到程序里：帮手是传进来的函数 `f`；借来的东西是借来的文字 `&'a str`；借期是生命周期 `'a`，也就是这段借用能维持多久；`for<'a>` 就是对 `f` 提的这条更严的要求，叫高阶 trait 约束。

`apply_to_all`（“对每一个都用上”）收下两样东西：一串文字 `items`，和一个函数 `f`。它把 `f` 用在每一个元素上，再把得到的新文字收进一个新的 `Vec<String>` 交回去：`iter()` 开动传送带，`map` 让每个元素经过 `f` 加工，`collect` 把结果收起来。

约束写在 `f` 的类型 `F` 上：`for<'a> Fn(&'a str) -> String`。拆开看：`Fn(&'a str) -> String` 是一张清单，上面的事是“借来一段文字，交回一段 `String`”；`&'a` 里的 `'a` 是生命周期标记；前面的 `for<'a>` 的意思是“对任何一个 `'a` 都成立”。合起来，就是注释说的：这个函数对任何生命周期都适用。

**第五段：带条件的 trait 实现。** 先打个比方。

> **💡 生活比喻**
> 社团可以定一条通用的规矩：“凡是同时满足这几条要求的成员，都自动有资格演主角。”资格不用一个一个地发：规矩写一次，谁符合条件，谁就自动算在内。
>
> 对应到程序里：这条规矩是 `impl<T> PartialEq for Repository<T>`，后面 `where` 子句里的几项就是那“几条要求”；“自动有资格”的意思是：只要 `T` 满足条件，`Repository<T>` 就自动能比较相等。

`PartialEq` 是一张能力清单，上面的事是“能用 `==` 比较是否相等”，`eq` 方法做的就是这件事：两个储藏室，一张清单和另一张清单逐项相等，才算相等。注释说这是带条件的 trait 实现：`where` 子句在这里的作用，是规定这条规矩只对满足条件的 `T` 生效。只有当 `T` 自己也会比较相等（`PartialEq`），并且会 `Clone`、`Debug`、`Default` 时，`Repository<T>` 才有这份实现，才能用 `==` 去比。

> **📖 名词解释**
> - **五张标准库里的能力清单**：`Default` 管的是“交出一份默认值”；`Debug` 管的是“用调试格式打印自己”，打印时用 `{:?}`；`Display` 管的是“变成一段给人看的文字”，打印时用 `{}`；`Clone` 管的是“复制一份”；`PartialEq` 管的是“能用 `==` 比较是否相等”。
> - **`From<T>`**：一张管“类型转换”的能力清单，上面的事是“能从 `T` 变过来”。`U::from(x)` 读作“从 `x` 造出一个 `U`”。
> - **关联类型（associated type）**：清单上留的一个空，谁来照着做，谁就把它填上。填的是一个类型。
> - **`Self`**：指“眼下这个类型”，也就是正在实现这张清单的那个类型。`Self::Item` 就是它填上的 `Item`。
> - **生命周期（lifetime）和 `'a`**：`'a` 是生命周期标记，给“借用关系能维持多久”做的标记，保证借来的东西还在用时不会被主人扔掉。
> - **高阶 trait 约束（higher-ranked trait bounds，简称 HRTB）**：用 `for<'a>` 开头的约束，要求一个函数对任何生命周期都适用。
> - **带条件的 trait 实现（conditional trait implementation）**：在 `impl` 后面加 `where` 子句，规定这份实现只给满足条件的类型。

下面这张图把 C# 和 Rust 两边的写法放在一起比较。读图的方法：三个大框各是一组；小方框是一件事，箭头是“用了这种写法，会带来什么”。方框里的“错误”和“正确”，是这张图给每一项下的评语：“正确”是好处，“错误”是代价或者短处。

```mermaid
graph TD
    subgraph "C# 的泛型约束"
        CS_WHERE["where T : class, IInterface, new()"]
        CS_RUNTIME["[错误] 会做一些运行时的类型检查<br/>靠虚方法分发"]
        CS_VARIANCE["[正确] 支持协变和逆变<br/>用 in/out 关键字"]
        CS_REFLECTION["[错误] 可以用运行时反射<br/>typeof(T)、is、as 运算符"]
        CS_BOXING["[错误] 值类型要装箱<br/>因为接口约束"]
        
        CS_WHERE --> CS_RUNTIME
        CS_WHERE --> CS_VARIANCE
        CS_WHERE --> CS_REFLECTION
        CS_WHERE --> CS_BOXING
    end
    
    subgraph "Rust 的 trait 约束"
        RUST_WHERE["where T: Trait + Clone + Debug"]
        RUST_COMPILE["[正确] 编译期就定下来<br/>单态化"]
        RUST_ZERO["[正确] 零成本抽象<br/>没有运行时开销"]
        RUST_ASSOCIATED["[正确] 关联类型<br/>比泛型参数更灵活"]
        RUST_HKT["[正确] 高阶 trait 约束<br/>更高级的类型关系"]
        
        RUST_WHERE --> RUST_COMPILE
        RUST_WHERE --> RUST_ZERO
        RUST_WHERE --> RUST_ASSOCIATED
        RUST_WHERE --> RUST_HKT
    end
    
    subgraph "灵活性的比较"
        CS_FLEX["C# 的灵活性<br/>[正确] 支持协变和逆变<br/>[正确] 有运行时的类型信息<br/>[错误] 有性能开销"]
        RUST_FLEX["Rust 的灵活性<br/>[正确] 零成本<br/>[正确] 编译期就保证安全<br/>[错误] 还没有协变和逆变（暂时）"]
    end
    
    style CS_RUNTIME fill:#fff3e0,color:#000
    style CS_BOXING fill:#ffcdd2,color:#000
    style RUST_COMPILE fill:#c8e6c9,color:#000
    style RUST_ZERO fill:#c8e6c9,color:#000
    style CS_FLEX fill:#e3f2fd,color:#000
    style RUST_FLEX fill:#c8e6c9,color:#000
```

把图翻译成大白话：

1. C# 这个大框：`where T : class, IInterface, new()` 这种写法，引出四件事。会做一些运行时的类型检查，靠的是虚方法分发；支持协变和逆变，用的是 `in`、`out` 关键字；可以用运行时反射，比如 `typeof(T)`、`is`、`as` 运算符；值类型为了满足接口约束，要装箱。四件里只有协变和逆变标的是“正确”，另外三件都标着“错误”。
2. Rust 这个大框：`where T: Trait + Clone + Debug` 这种写法，也引出四件事，全都标着“正确”：编译期就定下来，靠的是单态化；零成本抽象，没有运行时开销；关联类型，比泛型参数更灵活；高阶 trait 约束，能表达更高级的类型关系。
3. 最下面的大框比的是灵活性。C# 这边，支持协变和逆变、有运行时的类型信息，是好处（“正确”）；代价是有性能开销（“错误”）。Rust 这边，零成本、编译期就保证安全，是好处（“正确”）；短处是还没有协变和逆变（“错误”）。

> **📖 名词解释**
> - **编译期和运行时**：做饭前看菜谱，是编译期，这时程序还没跑，编译器在检查代码；真正开火炒菜，是运行时，这时程序正在跑。
> - **虚方法分发（virtual method dispatch）**：程序运行的时候，才决定执行方法的是哪一个版本。变量只说是某种类型，里面装的到底是什么，要等跑起来才知道，所以得先查一查。图里把它和“运行时的类型检查”写在同一个方框里。
> - **反射（reflection）**：程序在运行的时候，查看自己有哪些类型、有哪些方法的能力。`typeof(T)`、`is`、`as` 是 C# 的三个运算符，都是运行时查看类型的办法：`typeof(T)` 问的是“`T` 是哪种类型”；`is` 问的是“这个东西是不是这种类型”；`as` 是“试着把它当成这种类型，不行就得到 null”。
> - **装箱（boxing）**：C# 把值类型包成一个对象的做法。值类型要是被当成接口来用，就得先装这个箱；多包一层，就多一步开销。
> - **运行时的类型信息（runtime type info）**：程序跑起来以后，还能查到“这个值到底是哪种类型”的信息。
> - **单态化（monomorphization）**：编译的时候，编译器为每一种填进来的具体类型各抄一份专用代码。
> - **零成本抽象（zero-cost abstraction）**：写起来更方便的语法，编译出来的代码和亲手写的高效代码一样快，不多花性能。

---

## 练习

<details>
<summary><strong>🏋️ 练习：泛型储藏室</strong>（点击展开）</summary>

请把下面这个 C# 的泛型储藏室接口，改写成 Rust 的 trait：

```csharp
public interface IRepository<T> where T : IEntity, new()
{
    T GetById(int id);
    IEnumerable<T> Find(Func<T, bool> predicate);
    void Save(T entity);
}
```

`IRepository<T>`（“储藏室”接口）给 `T` 提了两个条件：`IEntity` 和 `new()`。清单上有三件事：`GetById`（按编号取一件）、`Find`（按条件找出一串）、`Save`（保存一件）。

要求：

1. 定义一个 `Entity` trait，上面有 `fn id(&self) -> u64`
2. 定义一个 `Repository<T>` trait，并要求 `T: Entity + Clone`
3. 实现一个 `InMemoryRepository<T>`，它把东西存放在一个 `Vec<T>` 里
4. `find` 方法的参数要写成 `impl Fn(&T) -> bool`

> **📖 名词解释**
> - **`Func<T, bool>`**：C# 里一种委托（delegate）的类型。委托是“可以当值传来传去的一小段代码”。`Func<T, bool>` 是“收进一个 `T`、回答一个是非值（`bool`）”的小函数。参数名 `predicate` 的意思是“判断条件”。
> - **`u64`**：一种整数类型，只能表示 0 和正数。
> - **`InMemoryRepository`**：“存在内存里的储藏室”：东西只放在程序运行时的内存里，并不写进数据库。
> - **`impl Fn(&T) -> bool`**：参数写成 `impl Trait`，意思是“这个参数可以是任何类型，只要它实现了后面这张清单”。这里是 `Fn` 清单：收进一个借来的 `T`，回答 `bool`。

<details>
<summary>🔑 参考答案</summary>

```rust
trait Entity: Clone {
    fn id(&self) -> u64;
}

trait Repository<T: Entity> {
    fn get_by_id(&self, id: u64) -> Option<&T>;
    fn find(&self, predicate: impl Fn(&T) -> bool) -> Vec<&T>;
    fn save(&mut self, entity: T);
}

struct InMemoryRepository<T> {
    items: Vec<T>,
}

impl<T: Entity> InMemoryRepository<T> {
    fn new() -> Self { Self { items: Vec::new() } }
}

impl<T: Entity> Repository<T> for InMemoryRepository<T> {
    fn get_by_id(&self, id: u64) -> Option<&T> {
        self.items.iter().find(|item| item.id() == id)
    }
    fn find(&self, predicate: impl Fn(&T) -> bool) -> Vec<&T> {
        self.items.iter().filter(|item| predicate(item)).collect()
    }
    fn save(&mut self, entity: T) {
        if let Some(pos) = self.items.iter().position(|e| e.id() == entity.id()) {
            self.items[pos] = entity;
        } else {
            self.items.push(entity);
        }
    }
}

#[derive(Clone, Debug)]
struct User { user_id: u64, name: String }

impl Entity for User {
    fn id(&self) -> u64 { self.user_id }
}

fn main() {
    let mut repo = InMemoryRepository::new();
    repo.save(User { user_id: 1, name: "Alice".into() });
    repo.save(User { user_id: 2, name: "Bob".into() });

    let found = repo.find(|u| u.name.starts_with('A'));
    assert_eq!(found.len(), 1);
}
```

**和 C# 的关键区别**：Rust 没有 `new()` 约束（改用 `Default` trait）。`Fn(&T) -> bool` 代替了 `Func<T, bool>`。交回 `Option`，而不是抛出异常。

这三句拆开说：C# 用 `new()` 要求“不带参数也造得出来”，Rust 没有这个约束，改用 `Default` trait 来交出默认值；C# 用 `Func<T, bool>` 当判断条件，Rust 换成了 `Fn(&T) -> bool`；Rust 不靠抛出异常来表示“没找到”，而是交回 `Option`：找到了是 `Some`，没找到是 `None`。

先打个比方。

> **💡 生活比喻**
> 储藏室有一位管理员，会办三件事：存东西、按编号找东西、按条件挑东西。你去问“1 号货在不在”，没有的时候，他不会冲你大喊大叫（抛出异常），而是平静地告诉你“没有”（`None`）。
>
> 对应到程序里：管理员是 `InMemoryRepository<T>`；三件事是 `save`、`get_by_id`、`find`；“平静地说没有”是交回 `None`，这就是上面说的“交回 `Option`，而不是抛出异常”。

答案里的几样东西这样配合：

- `trait Entity: Clone`：`Entity` 是一张能力清单，只要求一件事：报出自己的编号（`fn id(&self) -> u64`）。后面的 `: Clone` 是在说：想领这张清单的类型，得先会 `Clone`。
- `trait Repository<T: Entity>`：储藏室的清单，列着三个方法。这里的条件直接写在了尖括号里，`T: Entity` 和 `where T: Entity` 是一个意思。
- `struct InMemoryRepository<T>` 和它的 `impl`：储藏室本体，只有一个字段 `items`，用来存放东西；`new` 造出一个空储藏室。
- `impl<T: Entity> Repository<T> for InMemoryRepository<T>`：给储藏室把清单上的三件事真正做出来。`get_by_id` 让 `items` 开动传送带，挑出第一个编号对得上的东西，交回它的借用；没有找到，就是 `None`。`find` 只留下让 `predicate` 回答 `true` 的东西，收进一张新清单。`save` 先查有没有同样编号的旧东西：有，就用新的换掉旧的；没有，就添到末尾。

最后是试一试。`User`（用户）是一个结构体，有编号 `user_id` 和名字 `name`；`impl Entity for User` 让它报出的编号就是 `user_id`。`main` 里先存进两个用户，Alice 的编号是 1，Bob 的编号是 2；再用 `find` 挑出名字以 `'A'` 开头的用户。只有 Alice 符合，所以最后那句 `assert_eq!(found.len(), 1)` 检查的是：挑出来的正好是 1 个。

> **📖 名词解释**
> - **`Fn`**：Rust 的一张能力清单，上面的事是“可以像函数一样被调用”。`Fn(&T) -> bool` 读作“收进一个借来的 `T`，交回一个 `bool`”。能这样做的通常是闭包（closure）：一个可以存起来、以后再调用的小函数。
> - **`filter`、`position`、`push`**：清单上的三个小工具。`filter` 是传送带上的筛选机，只留下符合条件的元素；`position` 报出第一个符合条件的元素排在第几位；`push` 把东西添到末尾。
> - **`#[derive(Clone, Debug)]`**：请编译器自动替 `User` 实现 `Clone` 和 `Debug` 这两张清单。
> - **`Option`**：“可能有，也可能没有”的盒子：有就是 `Some`，没有就是 `None`。
> - **`Default` trait**：标准库里一张现成的能力清单。照着它做的类型，要能交出一份自己的“默认值”。
> - **`assert_eq!`**：一条检查：比较两个值是不是相等，不相等就报错停下。

</details>
</details>

***
