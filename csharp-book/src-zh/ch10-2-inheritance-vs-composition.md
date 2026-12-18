## 继承和组合的对比 {#inheritance-vs-composition}

> **你将学到什么：** 为什么 Rust 没有类的继承；trait 加上结构体（struct）怎样取代一层套一层的类层级；
> 还有怎样用组合实现多态的实用写法。
>
> **难度：** 🟡 中级

先打个比方。

> **💡 生活比喻**
> 要造一只狗和一只鸟的玩具：它们都得有名字、会睡觉、会叫，鸟还得会飞。有两种造法。
>
> 第一种叫**认家谱**，这就是继承。先做一个“动物”老祖宗，名字和睡觉的本事都装在它身上。想造狗，就把狗挂在老祖宗名下当后代：老祖宗有的，狗自动都有，它只要再加上自己的本事（捡东西）。鸟也这么挂上去，再加上“会飞”。省事是省事，可所有东西都拴在一张家谱上：家谱一层叠一层，越叠越深；老祖宗一改，底下的后代都跟着受牵连。
>
> 第二种叫**发能力清单**，这就是组合。不问出身，每个玩具单独做，身体里只装自己的数据：狗只有一个名字，鸟有名字和翅膀的长度。“会叫”“会飞”这些本事，分别写在几张**能力清单**上。哪个玩具把清单上的事都做到了，它就有这张清单。想要一个“既是动物、又会飞”的玩具？把两张清单拼在一起，让它都做到就行，用不着动家谱。
>
> 对应到程序里：家谱是 C# 的类继承，老祖宗是 `Animal`，挂在名下的后代是 `Dog` 和 `Bird`；能力清单是 Rust 的 trait，这里是 `Animal` 和 `Flyable`；单独做的玩具是结构体（struct），也就是 `Dog` 和 `Bird`；“把清单上的事做到”，就是 `impl Animal for Dog` 这样的代码。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **继承（inheritance）**：C# 里组织代码的一种办法。先写一个“父类”，再让“子类”接着它写，子类自动拥有父类里写好的属性和方法，还能加自己的。写法是 `子类 : 父类`。
> - **组合（composition）**：不靠“谁是谁家的孩子”来获得功能，而是看“它会做哪些事”，把能力一份一份拼到类型上。
> - **多态（polymorphism）**：同一段代码，能应付多种不同类型的东西。比如同样是“叫一声”，狗是汪，鸟是啾。
> - **类层级（class hierarchy）**：父类、子类一层套一层，像一棵倒过来的家谱树。“深”就是层数多。
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。一个类型把清单上的事都做到了，就叫“实现了这个 trait”。
> - **结构体（struct）**：把几样有名字的数据打成一个包的类型。

先看 C# 的做法。

```csharp
// C# —— 靠类的继承
public abstract class Animal
{
    public string Name { get; protected set; }
    public abstract void MakeSound();
    
    public virtual void Sleep()
    {
        Console.WriteLine($"{Name} is sleeping");
    }
}

public class Dog : Animal
{
    public Dog(string name) { Name = name; }
    
    public override void MakeSound()
    {
        Console.WriteLine("Woof!");
    }
    
    public void Fetch()
    {
        Console.WriteLine($"{Name} is fetching");
    }
}

// 用接口定下的契约
public interface IFlyable
{
    void Fly();
}

public class Bird : Animal, IFlyable
{
    public Bird(string name) { Name = name; }
    
    public override void MakeSound()
    {
        Console.WriteLine("Tweet!");
    }
    
    public void Fly()
    {
        Console.WriteLine($"{Name} is flying");
    }
}
```

这段代码的上半部分就是那张家谱。`Animal` 是一个**抽象类**（abstract class）：只定规矩，不能直接造出对象。它的规矩是“动物都有名字，都会叫”。`Name` 是一个属性（写在类里的数据）：后面的 `get` 表示谁都能读它，`protected set` 表示只有它自己和子类能改它。`MakeSound()` 前面写着 `abstract`：只有名目，没有内容，谁当它的孩子，谁就得自己写出“怎么叫”。`Sleep()` 前面写着 `virtual`：它已经有一份做法（打印“某某在睡觉”），孩子想换一种做法也可以。

`Dog : Animal` 读作“`Dog` 继承 `Animal`”。`Dog` 没有写 `Name` 和 `Sleep()`，它们是从 `Animal` 自动得来的。它自己写了三样：构造函数 `public Dog(string name) { Name = name; }`（造一只狗时，把传进来的名字存进 `Name`）；用 `override` 重写的 `MakeSound()`，叫出来是“Woof!”（汪）；还有一个父类没有的方法 `Fetch()`（捡东西）。

`IFlyable` 是一个**接口**（interface），注释里的“契约”说的就是它：只列出“要有哪些方法”（这里是 `Fly()`），不写具体怎么做；谁说自己是 `IFlyable`，谁就得会 `Fly()`。所以 `Bird : Animal, IFlyable` 的意思是：`Bird` 继承 `Animal`，同时还要做到 `IFlyable` 列出的事。它把 `MakeSound()` 写成“Tweet!”（啾），又写出了 `Fly()`。

> **📖 名词解释**
> - **抽象类（abstract class）**：只能当父类、不能直接造出对象的类。它只定规矩，具体做法交给子类。
> - **虚方法（virtual method）**：父类里已经有了一份默认做法的方法，子类可以用自己的做法替换它。
> - **重写（override）**：子类把父类留给自己（或者允许自己改）的方法重新写一遍，前面标上 `override`。
> - **接口（interface）**：别的语言里和 trait 很像的东西。只列出“有哪些方法”，不写具体怎么做。

### Rust 的组合模型

再看 Rust。同样的狗和鸟，这里不挂家谱，改成“数据放一边，能力清单放一边”：

```rust
// Rust —— 用 trait 做组合，不靠继承
pub trait Animal {
    fn name(&self) -> &str;
    fn make_sound(&self);
    
    // 默认实现（就像 C# 的虚方法）
    fn sleep(&self) {
        println!("{} is sleeping", self.name());
    }
}

pub trait Flyable {
    fn fly(&self);
}

// 把数据和行为分开
#[derive(Debug)]
pub struct Dog {
    name: String,
}

#[derive(Debug)]
pub struct Bird {
    name: String,
    wingspan: f64,
}

// 给各个类型实现行为
impl Animal for Dog {
    fn name(&self) -> &str {
        &self.name
    }
    
    fn make_sound(&self) {
        println!("Woof!");
    }
}

impl Dog {
    pub fn new(name: String) -> Self {
        Dog { name }
    }
    
    pub fn fetch(&self) {
        println!("{} is fetching", self.name);
    }
}

impl Animal for Bird {
    fn name(&self) -> &str {
        &self.name
    }
    
    fn make_sound(&self) {
        println!("Tweet!");
    }
}

impl Flyable for Bird {
    fn fly(&self) {
        println!("{} is flying with {:.1}m wingspan", self.name, self.wingspan);
    }
}

// 多个 trait 约束（就像实现多个接口）
fn make_flying_animal_sound<T>(animal: &T) 
where 
    T: Animal + Flyable,
{
    animal.make_sound();
    animal.fly();
}
```

和 C# 那段对照着看，有三处不同。

- **数据和行为分开了。** `struct Dog` 里只有一个字段 `name`；`struct Bird` 里有 `name` 和 `wingspan`（翅膀展开的长度）。它们谁也不是谁的孩子。
- **行为写进了 trait。** `trait Animal` 这张清单要求两件事：`name()` 报出自己的名字，`make_sound()` 叫一声。`sleep()` 在清单里就连着做法一起写好了，这叫**默认实现**，和 C# 里 `Sleep()` 那份现成的做法是一个意思：做到了前两件事的类型，不用再写，自动就会睡觉。C# 的 `Sleep()` 可以直接拿字段 `Name` 来用，可 trait 里放不了数据，所以清单先要求一个 `name()` 方法，默认的 `sleep()` 靠它拿名字。
- **类型自己去“领清单”。** `impl Animal for Dog` 读作“给 `Dog` 实现 `Animal` 清单”，把清单上的事做出来：狗报名字、汪一声；`impl Animal for Bird` 是鸟报名字、啾一声；`impl Flyable for Bird` 让鸟学会飞。`Dog` 另有一个 `impl Dog { ... }`，里面是它自己的两个方法：`new` 按名字造一只狗，`fetch` 是捡东西。

最下面的 `make_flying_animal_sound` 是一个泛型函数。`<T>` 是填类型的空格，`where T: Animal + Flyable` 是填写要求，叫**trait 约束**：`T` 必须既实现 `Animal`，又实现 `Flyable`。`+` 把两张清单连起来，两个要求都要满足。参数 `animal: &T` 表示借来一个 `T` 类型的东西（借用是第 7 章讲过的）。有了这个要求，函数里才能对它先调用 `make_sound()`，再调用 `fly()`。这就是注释说的“就像实现多个接口”：C# 那边，`Bird` 既要继承 `Animal`，又要实现 `IFlyable`；Rust 这边，把两张清单用 `+` 连在一起。

下面这张图把两种做法画在一起。看图的方法：上面的大方框是 C# 这一边，下面的大方框是 Rust 这一边；小方框是一样东西，箭头表示“引出”或“带来”；底色偏红、偏橙的方框是短处，底色偏绿的是长处；`[ERROR]` 标出的是毛病，`[OK]` 标出的是优点。

```mermaid
graph TD
    subgraph "C# 的继承层级"
        CS_ANIMAL["Animal（抽象类）"]
        CS_DOG["Dog : Animal"]
        CS_BIRD["Bird : Animal, IFlyable"]
        CS_VTABLE["虚方法分发<br/>运行时有开销"]
        CS_COUPLING["[ERROR] 紧耦合<br/>[ERROR] 菱形继承问题<br/>[ERROR] 层级太深"]
        
        CS_ANIMAL --> CS_DOG
        CS_ANIMAL --> CS_BIRD
        CS_DOG --> CS_VTABLE
        CS_BIRD --> CS_VTABLE
        CS_ANIMAL --> CS_COUPLING
    end
    
    subgraph "Rust 的组合模型"
        RUST_ANIMAL["trait Animal"]
        RUST_FLYABLE["trait Flyable"]
        RUST_DOG["struct Dog"]
        RUST_BIRD["struct Bird"]
        RUST_IMPL1["impl Animal for Dog"]
        RUST_IMPL2["impl Animal for Bird"]
        RUST_IMPL3["impl Flyable for Bird"]
        RUST_STATIC["静态分发<br/>零成本"]
        RUST_FLEXIBLE["[OK] 灵活的组合<br/>[OK] 不受层级限制<br/>[OK] trait 可以随意搭配"]
        
        RUST_DOG --> RUST_IMPL1
        RUST_BIRD --> RUST_IMPL2
        RUST_BIRD --> RUST_IMPL3
        RUST_IMPL1 --> RUST_ANIMAL
        RUST_IMPL2 --> RUST_ANIMAL
        RUST_IMPL3 --> RUST_FLYABLE
        RUST_IMPL1 --> RUST_STATIC
        RUST_IMPL2 --> RUST_STATIC
        RUST_IMPL3 --> RUST_STATIC
        RUST_ANIMAL --> RUST_FLEXIBLE
        RUST_FLYABLE --> RUST_FLEXIBLE
    end
    
    style CS_COUPLING fill:#ffcdd2,color:#000
    style RUST_FLEXIBLE fill:#c8e6c9,color:#000
    style CS_VTABLE fill:#fff3e0,color:#000
    style RUST_STATIC fill:#c8e6c9,color:#000
```

C# 这一边：`Animal`（抽象类）引出 `Dog` 和 `Bird`，两条箭头就是“继承”。从 `Dog` 和 `Bird` 各有一条箭头，通向橙色的方框“虚方法分发，运行时有开销”。`Animal` 还有一条箭头通向红色的方框，里面用 `[ERROR]` 标出三个毛病：紧耦合、菱形继承问题、层级太深。

Rust 这一边：`struct Dog` 和 `struct Bird` 只是数据。从它们出发的箭头指向三行 `impl`（`impl Animal for Dog`、`impl Animal for Bird`、`impl Flyable for Bird`），意思是“这个结构体做到了这张清单”；三行 `impl` 又分别指向 `trait Animal` 和 `trait Flyable`，还一起指向绿色的方框“静态分发，零成本”。两张清单一起指向另一个绿色方框，里面用 `[OK]` 标出三个好处：灵活的组合、不受层级限制、trait 可以随意搭配。

> **📖 名词解释**
> - **分发（dispatch）**：调用一个方法时，决定“到底去执行哪一段代码”的那一步。
> - **虚方法分发（virtual method dispatch）**：程序运行的时候才决定执行哪个版本。变量只说是 `Animal`，里面装的到底是狗还是鸟，要等跑起来才知道，所以得先查一查。这一步就是图里说的“运行时有开销”。
> - **静态分发（static dispatch）**：编译的时候就定好了执行哪段代码。像 `make_flying_animal_sound` 这样的泛型函数，编译器会为每一种实际用到的 `T` 各准备一份专用代码，调用时不用再查。
> - **紧耦合（tight coupling）**：两段代码绑得死死的，改一处，另一处就得跟着改。
> - **菱形继承问题（diamond problem）**：一个类同时继承两个父类，而这两个父类又继承自同一个祖先，画出来像个菱形。于是最上面那个祖先的东西在这个类里会出现两份，容易闹歧义。
> - **零成本**：写起来更方便的写法，编译出来的代码和亲手写的高效代码一样快，不多花性能。

---

## 练习

<details>
<summary><strong>🏋️ 练习：用 trait 替换继承</strong>（点击展开）</summary>

下面这段 C# 代码用的是继承。请改写成 Rust，用 trait 组合来做：

```csharp
public abstract class Shape { public abstract double Area(); }
public abstract class Shape3D : Shape { public abstract double Volume(); }
public class Cylinder : Shape3D
{
    public double Radius { get; }
    public double Height { get; }
    public Cylinder(double r, double h) { Radius = r; Height = h; }
    public override double Area() => 2.0 * Math.PI * Radius * (Radius + Height);
    public override double Volume() => Math.PI * Radius * Radius * Height;
}
```

这段代码是三层继承：最上面是抽象类 `Shape`（形状），只要求会算面积 `Area()`；中间的 `Shape3D`（立体图形）继承 `Shape`，再加一条“会算体积 `Volume()`”的要求；最下面的 `Cylinder`（圆柱）继承 `Shape3D`，带着半径 `Radius` 和高 `Height`。最后两行里的 `=>` 读作“它的结果是”，后面写的就是面积和体积的算法。

要求：

1. 一个 trait `HasArea`（有面积），带着方法 `fn area(&self) -> f64`
2. 一个 trait `HasVolume`（有体积），带着方法 `fn volume(&self) -> f64`
3. 一个结构体 `Cylinder`，两张清单都实现
4. 一个函数 `fn print_shape_info(shape: &(impl HasArea + HasVolume))`——留意这里 trait 约束的组合（用不着继承）

> **💡 生活比喻**
> 还是那张家谱和那些能力清单。这一回要一个“既会算面积、又会算体积”的圆柱。靠家谱：圆柱挂在“立体图形”名下，“立体图形”又挂在“形状”名下，一层叠一层，一共三层，圆柱排在最底下。靠能力清单：圆柱单独做，不认长辈；想让它会什么，就让它把哪张清单上的事做到——算面积一张，算体积一张。要找“两样都会”的东西，只看它有没有同时做到这两张清单。
>
> 对应到程序里：三层家谱是 `Shape` → `Shape3D` → `Cylinder`；两张清单是 `HasArea` 和 `HasVolume`；“有没有同时做到两张清单”，就是 `impl HasArea + HasVolume` 这个 trait 约束。

<details>
<summary>🔑 参考答案</summary>

```rust
use std::f64::consts::PI;

trait HasArea {
    fn area(&self) -> f64;
}

trait HasVolume {
    fn volume(&self) -> f64;
}

struct Cylinder {
    radius: f64,
    height: f64,
}

impl HasArea for Cylinder {
    fn area(&self) -> f64 {
        2.0 * PI * self.radius * (self.radius + self.height)
    }
}

impl HasVolume for Cylinder {
    fn volume(&self) -> f64 {
        PI * self.radius * self.radius * self.height
    }
}

fn print_shape_info(shape: &(impl HasArea + HasVolume)) {
    println!("Area:   {:.2}", shape.area());
    println!("Volume: {:.2}", shape.volume());
}

fn main() {
    let c = Cylinder { radius: 3.0, height: 5.0 };
    print_shape_info(&c);
}
```

答案里没有家谱了。`HasArea` 和 `HasVolume` 是两张能力清单，各只列一件事。`Cylinder` 是一个普通的结构体，只装数据 `radius` 和 `height`；两段 `impl` 分别给它实现这两张清单。`print_shape_info` 的参数 `&(impl HasArea + HasVolume)` 读作“借用一个东西，它要同时实现这两张清单”：`impl Trait` 的写法第 10 章讲过，`+` 在这里把两张清单连了起来。

**关键洞察**：C# 需要一个三层的层级：`Shape` → `Shape3D` → `Cylinder`。Rust 用的是平铺的 trait 组合——`impl HasArea + HasVolume` 把几种能力合在一起，没有继承带来的层数。

</details>
</details>

***
