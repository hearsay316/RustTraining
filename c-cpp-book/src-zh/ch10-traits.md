# Rust 的 trait {#rust-traits}

> **你将学到什么：** trait——Rust 用来对应接口、抽象基类和运算符重载的东西。你会学到怎样定义 trait，怎样给自己的类型实现 trait，以及怎样使用动态分发（`dyn Trait`）和静态分发（泛型）。写给 C++ 程序员：trait 取代了虚函数、CRTP 和 concepts。写给 C 程序员：在 Rust 里做多态，trait 就是那套有条理的办法。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。一个类型把清单上的事都做到了，就叫“实现了这个 trait”。
> - **方法（method）**：挂在类型身上的函数，比如猫的“说话”。清单上列出来的，就是一个个方法的名目：叫什么名字，要什么，给什么。
> - **接口（interface）**：别的语言里和 trait 很像的东西。它只列出“有哪些方法”，不写具体怎么做，留给用它的类型自己去实现。
> - **抽象基类（abstract base class）**：C++ 里专门用来当父类的类。它把某些方法只写个名目，自己不做，留给子类去做。可以把它理解成 C++ 里和接口差不多的东西。
> - **运算符重载（operator overloading）**：给 `+`、`-` 这类运算符赋予新的含义，让自己定义的类型也能用它们。
> - **多态（polymorphism）**：同一段代码，能应付多种不同类型的东西。比如同样是“说话”，猫会喵，狗会汪。
> - **分发（dispatch）**：调用一个方法时，决定“到底去执行哪一段代码”的那一步。
> - **动态分发（dynamic dispatch）和静态分发（static dispatch）**：动态分发是程序运行的时候才决定去执行哪段代码；静态分发是编译的时候就定好了。
> - **`dyn Trait`（trait 对象）**：不写死“到底是哪种类型”，只要求“它会做这张清单上的事”，等程序运行的时候才知道它是哪种类型。
> - **泛型（generic）**：带“空格”的代码模板，用的时候把具体类型填进去。
> - **虚函数（virtual function）**：父类里声明、由子类各自重写的函数，程序运行时才知道实际调用的是哪一个版本。
> - **CRTP**：C++ 的一种技巧，全称是“奇特递归模板模式”。让一个类去继承“以它自己为参数的模板”，这样不用虚函数，也能在编译时让基类用到子类的方法。
> - **concepts**：C++ 给模板参数定下的条件，比如“这个类型必须支持 `+`”，由编译器检查。

> **💡 生活比喻**
> 把 trait 想成学校社团贴出来的一张**岗位要求单**。上面只写着“这个岗位要会做哪些事”，比如“会拍照”“会写稿”。谁想来，谁就得把单子上的事一件一件做出来给大家看。做到了，就算满足了这张单子。单子不管你是哪个班的、什么出身，只看你能不能做事。
>
> 对应到程序里：岗位要求单是 trait；单子上列的事是方法；来应聘的人是一个个类型；“做给大家看”的那段代码，就是 `impl Pet for Cat { ... }` 这样的实现。下面例子里只有一条要求：“会说话”（`speak`）。猫照着做，是“喵”；狗照着做，是“汪”。

- Rust 的 trait 和其他语言里的接口差不多
    - trait 规定了一批方法，凡是实现了这个 trait 的类型，都必须把这些方法定义出来。
```rust
fn main() {
    trait Pet {
        fn speak(&self);
    }
    struct Cat;
    struct Dog;
    impl Pet for Cat {
        fn speak(&self) {
            println!("Meow");
        }
    }
    impl Pet for Dog {
        fn speak(&self) {
            println!("Woof!")
        }
    }
    let c = Cat{};
    let d = Dog{};
    c.speak();  // Cat 和 Dog 之间没有“是一个”的关系
    d.speak(); // Cat 和 Dog 之间没有“是一个”的关系
}
```

这段程序里，`Pet` 是“宠物”，`speak` 是“说话”，`Cat` 是猫，`Dog` 是狗。`trait Pet { fn speak(&self); }` 只写名目：要求会说话，但不说该怎么说话。`struct Cat;` 定义了一个叫 `Cat` 的类型，里面什么都不装。`impl Pet for Cat { ... }` 读作“给 `Cat` 实现 `Pet`”，花括号里才是猫“说话”的具体做法。`&self` 的意思是：这个方法只是借用一下调用它的那个值（借用是第 7 章讲过的）。最后四行先造出一只猫、一只狗，再让它们各说一次，所以程序先打印 `Meow`（喵），再打印 `Woof!`（汪）。

注释里说的“没有‘是一个’的关系”，是这个意思：猫和狗谁也不是谁的“一种”，它们也没有共同的父类。它们能被同样对待，只因为都做到了清单上的同一件事——会说话。

## trait 和 C++ 的 concepts、接口比一比

### 传统的 C++ 继承和 Rust 的 trait

先打个比方。

> **💡 生活比喻**
> 学校要挑人上台念稿。第一种办法是查家谱：只有登记在“动物”这一家名下的孩子才能上台。猫想上台，得先认到这一家名下，变成这家的小孩（“猫是一种动物”）。第二种办法是只看本事：贴一张“念稿要求单”，谁来都行，当场念一段给大家听。做到了就算数，没人问它是谁家的孩子。
>
> 对应到程序里：家谱是 C++ 的继承（`class Cat : public Animal`，读作“`Cat` 继承 `Animal`”）；要求单是 Rust 的 trait（`trait Animal`）；当场念的那一段，是 `impl Animal for Cat` 里写的 `speak` 方法。

```cpp
// C++：靠继承实现的多态
class Animal {
public:
    virtual void speak() = 0;  // 纯虚函数
    virtual ~Animal() = default;
};

class Cat : public Animal {  // “Cat 是一种 Animal”（IS-A 关系）
public:
    void speak() override {
        std::cout << "Meow" << std::endl;
    }
};

void make_sound(Animal* animal) {  // 运行时的多态
    animal->speak();  // 虚函数调用
}
```

```rust
// Rust：用 trait 做组合，不靠继承
trait Animal {
    fn speak(&self);
}

struct Cat;  // Cat 不是 Animal，但它实现了 Animal 的行为

impl Animal for Cat {  // “Cat 会做 Animal 的那些事”
    fn speak(&self) {
        println!("Meow");
    }
}

fn make_sound<T: Animal>(animal: &T) {  // 静态的多态
    animal.speak();  // 直接调用函数（零成本）
}
```

```mermaid
graph TD
    subgraph "C++ 的面向对象继承层级"
        CPP_ANIMAL["Animal<br/>（抽象基类）"]
        CPP_CAT["Cat : public Animal<br/>（IS-A 关系：“是一个”）"]
        CPP_DOG["Dog : public Animal<br/>（IS-A 关系：“是一个”）"]
        
        CPP_ANIMAL --> CPP_CAT
        CPP_ANIMAL --> CPP_DOG
        
        CPP_VTABLE["虚函数表<br/>（运行时分发）"]
        CPP_HEAP["常常需要在<br/>堆上分配内存"]
        CPP_ISSUES["[问题] 继承树太深<br/>[问题] 菱形继承问题<br/>[问题] 运行时开销<br/>[问题] 紧耦合"]
    end
    
    subgraph "Rust：基于 trait 的组合"
        RUST_TRAIT["trait Animal<br/>（行为的定义）"]
        RUST_CAT["struct Cat<br/>（只有数据）"]
        RUST_DOG["struct Dog<br/>（只有数据）"]
        
        RUST_CAT -.->|"impl Animal for Cat<br/>（CAN-DO 行为：“会做这些事”）"| RUST_TRAIT
        RUST_DOG -.->|"impl Animal for Dog<br/>（CAN-DO 行为：“会做这些事”）"| RUST_TRAIT
        
        RUST_STATIC["静态分发<br/>（编译期）"]
        RUST_STACK["可以在<br/>栈上分配"]
        RUST_BENEFITS["[优点] 没有继承层级<br/>[优点] 可以实现多个 trait<br/>[优点] 运行时零开销<br/>[优点] 松耦合"]
    end
    
    style CPP_ISSUES fill:#ff6b6b,color:#000
    style RUST_BENEFITS fill:#91e5a3,color:#000
    style CPP_VTABLE fill:#ffa07a,color:#000
    style RUST_STATIC fill:#91e5a3,color:#000
```

> **📖 名词解释**
> - **继承（inheritance）**：C++ 里组织代码的一种办法：先写一个“父类”，再让“子类”去继承它，子类自动拥有父类的功能。`class Cat : public Animal` 就是“`Cat` 继承 `Animal`”。注释里的 IS-A（“是一个”）说的就是这层关系：猫“是一种”动物。
> - **纯虚函数（pure virtual function）**：写成 `virtual void speak() = 0;` 的函数。父类只给它留个名目（`= 0` 表示“这里不做”），每个子类必须自己写出来。
> - **重写（override）**：子类把父类留给自己的方法真正写出来。
> - **组合优于继承（composition over inheritance）**：不靠“谁是谁家的孩子”来获得功能，而是看“它会做哪些事”，把能力一份一份拼到类型上。Rust 那段代码的第一条注释说的就是这件事：`Cat` 不是 `Animal`，它只是会做 `Animal` 清单上的事（CAN-DO，“会做”）。
> - **虚函数表（vtable / virtual function table）**：一张查找表，记着“这个类型的每个虚函数实际对应哪段代码”。程序运行时靠查它来决定调用哪一段，所以叫运行时分发。
> - **堆分配（heap allocation）**：把数据放到“堆”上。栈是手边的文具盒，拿取快、空间小、用完即收；堆是仓库，空间大，但要登记、找起来慢一点。图里说 C++ 的这种写法“常常需要在堆上分配内存”。
> - **继承树（inheritance tree）**：一层一层的父子类画出来，像一棵倒过来的树。“太深”就是层数太多。
> - **菱形继承问题（diamond problem）**：一个类同时继承两个父类，而这两个父类又继承自同一个祖先，画出来像个菱形。于是最上面那个祖先的东西在这个类里会出现两份，容易闹歧义。
> - **紧耦合 / 松耦合（tight / loose coupling）**：耦合说的是两段代码互相绑得有多紧。紧耦合是绑得死死的，改一处，另一处就得跟着改；松耦合是各管各的，可以分开改。

两段代码做的是同一件事：让“动物”叫一声，调用它的函数都叫 `make_sound`。C++ 那段，`make_sound` 接收一个指向 `Animal` 的指针（`Animal* animal`）。调用 `animal->speak()` 的时候，程序正在运行，要到虚函数表里查一查，才知道该执行哪一段——这就是注释里的“运行时的多态”。Rust 那段，`make_sound<T: Animal>` 里的 `<T: Animal>` 是一个 trait 约束（下一小节细讲），意思是“`T` 必须实现 `Animal`”。编译器因此知道 `T` 一定有 `speak` 方法，编译出来的调用就是一次直接的函数调用，不用等到运行时再查——这就是“静态的多态”，也就是注释里说的“零成本”。

把图翻译成大白话。图分左右两半。左半边是 C++ 的面向对象继承层级：`Cat` 和 `Dog` 通过“`public Animal`”挂在 `Animal`（抽象基类）下面，这是 IS-A（“是一个”）关系；两条实线画的就是这家谱。下面三个框说的是这种做法的特点：调用靠虚函数表，在运行时分发；常常要在堆上分配内存；红色的框列着四个毛病——继承树太深、菱形继承问题、运行时开销、紧耦合。右半边是 Rust 基于 trait 的组合：`trait Animal` 只是行为的定义；`struct Cat`、`struct Dog` 里只有数据。两条虚线表示“`Cat` 和 `Dog` 实现了 `Animal`”，这是 CAN-DO（“会做”）关系。下面三个框是它的特点：静态分发，在编译期完成；可以把数据放在栈上；绿色的框列着四个好处——没有继承层级、可以实现多个 trait、运行时零开销、松耦合。

### trait 约束和泛型约束

先打个比方。

> **💡 生活比喻**
> 泛型函数像一张印好了、却留着空格的表格，`T` 就是那个空格。旧办法是空格旁边什么都不写：谁都能往上填，填完了才发现填的东西不合适。新办法是在空格旁边写上填写要求：“这里只能填会做加法、还能打印出来的类型。”这样收表的人一眼就能看出合不合格。
>
> 对应到程序里：表格是函数，空格是类型参数 `T`，填写要求就是 trait 约束。

```rust
use std::fmt::Display;
use std::ops::Add;

// 等价的 C++ 模板写法（约束更少）
// template<typename T>
// T add_and_print(T a, T b) {
//     // 没人保证 T 支持 +，也没人保证它能打印
//     return a + b;  // 可能到编译的时候才出错
// }

// Rust：明明白白写出 trait 约束
fn add_and_print<T>(a: T, b: T) -> T 
where 
    T: Display + Add<Output = T> + Copy,
{
    println!("Adding {} + {}", a, b);  // 用到 Display trait
    a + b  // 用到 Add trait
}
```

```mermaid
graph TD
    subgraph "泛型约束的演进"
        UNCONSTRAINED["fn process<T>(data: T)<br/>[问题] T 可以是任何类型"]
        SINGLE_BOUND["fn process<T: Display>(data: T)<br/>[正确] T 必须实现 Display"]
        MULTI_BOUND["fn process<T>(data: T)<br/>where T: Display + Clone + Debug<br/>[正确] 同时提出多个要求"]
        
        UNCONSTRAINED --> SINGLE_BOUND
        SINGLE_BOUND --> MULTI_BOUND
    end
    
    subgraph "trait 约束的写法"
        INLINE["fn func<T: Trait>(param: T)"]
        WHERE_CLAUSE["fn func<T>(param: T)<br/>where T: Trait"]
        IMPL_PARAM["fn func(param: impl Trait)"]
        
        COMPARISON["尖括号里直接写：简单情况<br/>where 写法：复杂的约束<br/>impl 写法：语法简洁"]
    end
    
    subgraph "编译期的魔法"
        GENERIC_FUNC["泛型函数<br/>带着 trait 约束"]
        TYPE_CHECK["编译器核对<br/>trait 实现了没有"]
        MONOMORPH["单态化<br/>（造出专用版本）"]
        OPTIMIZED["充分优化的<br/>机器码"]
        
        GENERIC_FUNC --> TYPE_CHECK
        TYPE_CHECK --> MONOMORPH
        MONOMORPH --> OPTIMIZED
        
        EXAMPLE["add_and_print::<i32><br/>add_and_print::<f64><br/>（分别生成了各自的函数）"]
        MONOMORPH --> EXAMPLE
    end
    
    style UNCONSTRAINED fill:#ff6b6b,color:#000
    style SINGLE_BOUND fill:#ffa07a,color:#000
    style MULTI_BOUND fill:#91e5a3,color:#000
    style OPTIMIZED fill:#91e5a3,color:#000
```

> **📖 名词解释**
> - **模板（template）**：C++ 的泛型写法：先写一份带空格的代码，用的时候把具体类型填进去。`template<typename T>` 就是在说“下面这段代码里的 `T`，等用的时候再定”。
> - **trait 约束（trait bound）**：给泛型空格定的条件，说明“填进来的类型必须会做哪些事”。`T: Display` 读作“`T` 必须实现 `Display`”；用 `+` 连起来，就是同时提好几个要求。
> - **`Display`**：标准库里管“怎样把值变成给人看的文字”的清单。`println!` 里的 `{}` 就是照着它来打印的。
> - **`Add`**：管 `+` 运算的清单。`Add<Output = T>` 还多说明了一件事：相加的结果类型是 `T`。
> - **`Copy`**：一张“可以直接复制”的清单。实现了它的类型，赋值或传参时只是复制一份，原来的值照样能用。
> - **`where` 子句**：把约束另起一行来写的写法。约束一多，这样写更清楚。
> - **单态化（monomorphization）**：编译的时候，编译器为每一种填进来的具体类型各抄一份专用代码。
> - **机器码（machine code）**：CPU 能直接执行的指令，也就是程序最后真正跑的那份代码。

`add_and_print` 是“相加并打印”。它接收两个同一类型的值 `a` 和 `b`，先把它们打印出来（这要用到 `Display`），再把它们相加并返回（这要用到 `Add`）。上面注释掉的那几行是 C++ 的写法：同样的函数用模板来写，可是没人保证 `T` 支持 `+`，也没人保证它能打印，问题要等到编译的时候才冒出来。Rust 的写法把要求明明白白写在 `where` 后面：`T` 必须实现 `Display`、`Add<Output = T>` 和 `Copy`。

把图翻译成大白话。上面的框“泛型约束的演进”是三步：先是“`T` 可以是任何类型”（红色，这样写没有任何保证）；然后加上一个约束，“`T` 必须实现 `Display`”；最后用 `where` 一口气提出多个要求（`Display + Clone + Debug`）。中间的框是 trait 约束的三种写法：直接写在尖括号里（`fn func<T: Trait>(param: T)`，适合简单情况）；用 `where` 另起一行（适合复杂的约束）；在参数前面写 `impl Trait`（语法简洁）。下面的框是“编译期的魔法”：带着 trait 约束的泛型函数，先由编译器核对 trait 实现了没有；再做单态化，为每种类型造出一个专用版本（`add_and_print::<i32>` 读作“把 `T` 填成 `i32` 的那个 `add_and_print`”，它和 `add_and_print::<f64>` 是分别生成的两个函数）；最后生成充分优化过的机器码。

### C++ 的运算符重载 → Rust 的 `std::ops` trait {#c-operator-overloading--rust-stdops-traits}

先打个比方。

> **💡 生活比喻**
> 办事大厅里有一排窗口，每个窗口的牌子上写着一件事：“借球”“还书”“盖章”。你想办哪件事，就到哪个窗口去，按窗口贴出的要求办。Rust 把运算符也排成了这样一排窗口，都放在 `std::ops` 这个地方：`+` 对应一张清单（`Add`），`-` 对应一张清单（`Sub`），等等。你的类型想用哪个运算符，就去把哪张清单实现了。C++ 的办法不一样：不设窗口，只定“暗号”——想定义 `+`，就得写一个名字必须叫 `operator+` 的函数。
>
> 对应到程序里：窗口上的牌子是 `std::ops` 里的 trait；按窗口的要求办事，就是实现这个 trait（写 `impl Add for Vec2 { ... }`）；暗号是 `operator+` 这种特殊的函数名。

在 C++ 里，运算符重载的办法，是写一个名字很特殊的自由函数或成员函数（`operator+`、`operator<<`、`operator[]` 等）。在 Rust 里，每一个运算符都对应着 `std::ops` 里的一个 trait（用来输出的那些运算符，对应的 trait 在 `std::fmt` 里）。你要做的是**实现这个 trait**，而不是去写一个名字特殊的函数。

#### 并排对比：`+` 运算符

```cpp
// C++：把运算符重载写成成员函数或自由函数
struct Vec2 {
    double x, y;
    Vec2 operator+(const Vec2& rhs) const {
        return {x + rhs.x, y + rhs.y};
    }
};

Vec2 a{1.0, 2.0}, b{3.0, 4.0};
Vec2 c = a + b;  // 调用 a.operator+(b)
```

```rust
use std::ops::Add;

#[derive(Debug, Clone, Copy)]
struct Vec2 { x: f64, y: f64 }

impl Add for Vec2 {
    type Output = Vec2;                     // 关联类型——相加的结果是什么类型
    fn add(self, rhs: Vec2) -> Vec2 {
        Vec2 { x: self.x + rhs.x, y: self.y + rhs.y }
    }
}

let a = Vec2 { x: 1.0, y: 2.0 };
let b = Vec2 { x: 3.0, y: 4.0 };
let c = a + b;  // 调用 <Vec2 as Add>::add(a, b)
println!("{c:?}"); // 打印结果是 Vec2 { x: 4.0, y: 6.0 }
```

> **📖 名词解释**
> - **成员函数（member function）和自由函数（free function）**：成员函数写在类的里面，是类自己的函数；自由函数写在类的外面，不属于任何一个类。C++ 两种都能拿来重载运算符。
> - **`Vec2`**：例子里自己定义的类型，表示平面上的一个量，由 `x`、`y` 两个数组成（`f64` 是带小数点的数）。
> - **`rhs`**：right-hand side 的缩写，意思是“右边那一个”，也就是 `+` 右边的操作数。
> - **派生（derive）**：在类型上面写一行 `#[derive(...)]`，让编译器替你自动写出括号里那些 trait 的实现。`#[derive(Debug, Clone, Copy)]` 就是让编译器补上 `Debug`、`Clone`、`Copy` 三张清单。
> - **关联类型（associated type）**：清单上留的一个空，谁来照着做，谁就把它填上。`Add` 清单上的这个空叫 `Output`，填的是“相加的结果是什么类型”。`type Output = Vec2;` 就是在说：“两个 `Vec2` 相加，结果还是 `Vec2`。”

Rust 这边，`impl Add for Vec2 { ... }` 是给 `Vec2` 实现 `Add` 清单。清单要求的方法叫 `add`，它接收两个数：一个是“自己”（`self`），一个是右边的操作数 `rhs`。所以 `let c = a + b;` 其实是在调用 `<Vec2 as Add>::add(a, b)`，读作“`Vec2` 的 `Add` 实现里的 `add`”。它把两个 `x` 相加、两个 `y` 相加，造出一个新的 `Vec2`。最后打印出来的 `Vec2 { x: 4.0, y: 6.0 }` 就是相加的结果。

#### 和 C++ 的关键区别

| 方面 | C++ | Rust |
|--------|-----|------|
| **做法** | 靠特殊的函数名（`operator+`） | 实现 trait（`impl Add for T`） |
| **怎么找到它** | 用 grep 搜 `operator+`，或者去读头文件 | 看 trait 的实现——IDE 的支持非常好 |
| **返回类型** | 由着你自己定 | 由关联类型 `Output` 定下来 |
| **接收者** | 通常接收 `const T&`（借用） | 默认按值接收 `self`（会移动！） |
| **对称性** | 可以写 `impl operator+(int, Vec2)` | 必须另加 `impl Add<Vec2> for i32`（外来 trait 的规矩照样管用） |
| **用 `<<` 打印** | `operator<<(ostream&, T)`——可以给*任何*一种流重载 | `impl fmt::Display for T`——只有一种标准的表示形式，也就是 `to_string` 给出的那种 |

> **📖 名词解释**
> - **接收者（receiver）**：方法“作用在谁身上”的那个参数。
> - **头文件**：C/C++ 里告诉大家“有哪些函数、哪些类型可以用”的文件。
> - **grep**：一个在文件里搜文字的工具。
> - **IDE**：集成开发环境，可以理解成功能很齐全的代码编辑器，能帮你查找定义、自动补全。

表里有三处要多说两句。“接收者”那一行：C++ 通常写成 `const T&`，只是借用，不动原来的值；Rust 的 `add` 默认把 `self` **按值**拿过来，对于不是 `Copy` 的类型，就等于把原来的值拿走了（移动，下一小节细讲）。“对称性”那一行：在 C++ 里，可以另外写一个 `operator+`，让 `int` 在左边、`Vec2` 在右边；Rust 里要想做到同样的事，必须另外写一个 `impl Add<Vec2> for i32`，而且它要守“外来 trait”的规矩（见下面第 6 条“一致性规则”）。最后一行：C++ 可以给任何一种流重载 `<<`；Rust 只认 `Display` 这一种标准的表示形式。

#### 按值接收 `self` 的坑

打个比方：把一本书直接交给同学，就是把书送给了他，你手里就没有了。这就是“按值”。只有像纸条那样能复印的东西（`Copy` 类型），交出去的才是复印件，你自己手里还有一份。

在 Rust 里，`Add::add(self, rhs)` 是**按值**拿走 `self` 的。对于 `Copy` 类型（比如上面派生了 `Copy` 的 `Vec2`），这没关系——编译器会复制一份。但对于不是 `Copy` 的类型，`+` 会**吃掉**参与运算的那两个值：

```rust
let s1 = String::from("hello ");
let s2 = String::from("world");
let s3 = s1 + &s2;  // s1 被移动（move）进了 s3！
// println!("{s1}");  // ❌ 编译错误：值被移动之后又使用了
println!("{s2}");     // ✅ s2 只是被借用了一下（&s2）
```

`String::from("hello ")` 造出一串归你自己所有的文字。`let s3 = s1 + &s2;` 里，`s1` 被加法吃掉了：它的所有权交给了 `s3`，后面再想打印 `s1`，编译器就会报错，因为它已经被移走了。`s2` 只是被借用了一下（`&s2`），所以照样能打印。程序只会打印一行：`world`。

这就是为什么 `String + &str` 能用，而 `&str + &str` 不能用——`Add` 只为 `String + &str` 实现过：它吃掉左边那个 `String`，为的是接着用那块已经有的缓冲区。C++ 里没有和这对应的情况：`std::string::operator+` 总是新建一个字符串。

> **📖 名词解释**
> - **按值（by value）**：把值本身交给函数。对于不是 `Copy` 的类型，这就等于把所有权交出去（移动，第 7 章讲过），原来那个变量以后就不能再用了。
> - **`String` 和 `&str`**：都是文字。`String` 是归你自己所有的文字，`&str` 是借来只读的一段文字（第 5 章讲过）。
> - **缓冲区（buffer）**：`String` 内部真正存放字符的那块地方。

#### 完整对照表：C++ 运算符 → Rust trait

| C++ 运算符 | Rust trait | 说明 |
|-------------|-----------|-------|
| `operator+` | `std::ops::Add` | 关联类型 `Output` |
| `operator-` | `std::ops::Sub` | |
| `operator*` | `std::ops::Mul` | 不是指针解引用——那是 `Deref` |
| `operator/` | `std::ops::Div` | |
| `operator%` | `std::ops::Rem` | |
| `operator-`（一元） | `std::ops::Neg` | |
| `operator!` / `operator~` | `std::ops::Not` | Rust 用 `!` 同时表示逻辑非和按位取反（没有 `~` 运算符） |
| `operator&`、`\|`、`^` | `BitAnd`、`BitOr`、`BitXor` | |
| `operator<<`、`>>`（移位） | `Shl`、`Shr` | 不是用来做流的输入输出的！ |
| `operator+=` | `std::ops::AddAssign` | 接收的是 `&mut self`（不是 `self`） |
| `operator[]` | `std::ops::Index` / `IndexMut` | 返回 `&Output` / `&mut Output` |
| `operator()` | `Fn` / `FnMut` / `FnOnce` | 闭包会实现它们；你不能直接 `impl Fn` |
| `operator==` | `PartialEq`（加上 `Eq`） | 在 `std::cmp` 里，不在 `std::ops` 里 |
| `operator<` | `PartialOrd`（加上 `Ord`） | 在 `std::cmp` 里 |
| `operator<<`（流） | `fmt::Display` | `println!("{}", x)` |
| `operator<<`（调试） | `fmt::Debug` | `println!("{:?}", x)` |
| `operator bool` | 没有直接对应的东西 | 用 `impl From<T> for bool`，或者用一个有名字的方法，比如 `.is_empty()` |
| `operator T()`（隐式转换） | 没有隐式转换 | 用 `From`/`Into` trait（显式的） |

> **📖 名词解释**
> - **一元运算符（unary operator）**：只带一个操作数的运算符，比如 `-x` 里的负号。像 `a - b` 那样带两个操作数的，叫二元运算符。
> - **指针解引用（deref）**：顺着指针找到它指向的那个值。在 Rust 里，`*` 对单个东西做这件事时用的是 `Deref` 清单，和乘法的 `Mul` 不是一回事。
> - **逻辑非和按位取反（logical NOT / bitwise NOT）**：逻辑非是把 `true` 变 `false`、把 `false` 变 `true`；按位取反是把整数的二进制位逐个 0 变 1、1 变 0。C++ 里它们是两个不同的运算符（`!` 和 `~`），Rust 只用 `!` 一个。
> - **移位（shift）**：把整数的二进制位整体往左或往右挪。
> - **流（stream）和流式输入输出（stream I/O）**：C++ 里一条传送数据的通道，比如 `std::cout` 是通往屏幕的输出通道。往通道里“送”一个值，用的是 `operator<<`。Rust 的 `Shl`、`Shr` 只管移位，不管这件事。
> - **函数调用运算符 `operator()`**：C++ 里让一个对象能像函数那样被调用的运算符。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。
> - **`Fn` / `FnMut` / `FnOnce`**：三张管“怎样调用”的清单，分别表示“调用时不改自己”“调用时可能改自己”“只能调用一次”。
> - **`&mut self`**：可写借用（第 7 章讲过）：借来用，还能改里面的内容。
> - **隐式转换（implicit conversion）**：程序不声不响地替你把一种类型变成另一种。显式转换是你自己明明白白写出来的转换。

#### 护栏：Rust 不让你做的事

最后一条会讲到“一致性规则”，先打个比方。

> **💡 生活比喻**
> 给东西贴标签。你自己印的标签，贴在哪儿都行，哪怕是工厂出厂的东西。工厂印的标签，只有跟你的东西有关系时才能贴：要么贴在你自己做的东西上，要么标签上写着你做的东西。标签和东西都跟你毫无关系，就不许你来贴——那是人家自己的事，免得两个人给同一件东西贴出互相矛盾的标签。
>
> 对应到程序里：标签是 trait，东西是类型。“你自己印的”就是“定义在你这个 crate 里的”；“工厂出厂的东西”是内置类型，或者别的 crate 里的类型。

1. **不许隐式转换**：C++ 的 `operator int()` 会悄悄做出让人吃惊的类型转换。Rust 没有隐式转换运算符——要用 `From`/`Into`，而且要明明白白地调用 `.into()`。
2. **不许重载 `&&` 和 `||`**：C++ 允许（这会破坏短路求值的规则！）。Rust 不允许。
3. **不许重载 `=`**：赋值永远是一次移动或者复制，从来不能由用户自己定义。复合赋值（`+=`）倒是可以重载，办法是实现 `AddAssign` 等。
4. **不许重载 `,`**：C++ 允许 `operator,()`——这是 C++ 里最臭名昭著的坑之一。Rust 不允许。
5. **不许重载 `&`（取地址）**：C++ 的另一个坑（C++ 专门准备了 `std::addressof` 来绕开它）。在 Rust 里，`&` 永远表示“借用”。
6. **一致性规则（coherence rules）**：你只能给你自己的类型实现 `Add<Foreign>`，或者给外来的类型实现 `Add<YourType>`——绝不能给外来的类型实现 `Add<Foreign>`。这样就防止了不同的 crate 之间出现互相冲突的运算符定义。

> **📖 名词解释**
> - **短路求值（short-circuit semantics）**：算 `a && b` 时，只要 `a` 已经是假，就不再去算 `b`；算 `a || b` 时，只要 `a` 已经是真，也不再算 `b`。
> - **复合赋值（compound assignment）**：像 `a += b` 这样的写法，意思是“把 `a` 和 `b` 相加，再存回 `a`”。
> - **取地址（address-of）**：C++ 的 `&x` 意思是“`x` 在内存里的地址”。Rust 的 `&` 不取地址，它的意思是“借用”。
> - **外来（foreign）**：不是在你自己的 crate 里定义的。上面的 `Foreign` 代表外来的类型，`YourType` 代表你自己定义的类型。
> - **crate**：一个“包”，一整个程序或者一个库（第 8 章讲过）。

> **一句话总结：** 在 C++ 里，运算符重载功能强大，却基本没人管——几乎什么都能重载，连逗号和取地址运算符都行，隐式转换还会悄悄发生。Rust 通过 trait，让你在算术运算符和比较运算符上拥有同样强的表达能力，但它**挡住了历来危险的那几种重载**，并且要求所有转换都必须是显式的。

----

# Rust 的 trait
- Rust 甚至允许给内置类型实现你自己定义的 trait，这个例子里就是给 u32 实现。不过，trait 和类型这两样，至少得有一样属于当前这个 crate
```rust
trait IsSecret {
  fn is_secret(&self);
}
// IsSecret 这个 trait 属于本 crate，所以没问题
impl IsSecret for u32 {
  fn is_secret(&self) {
      if *self == 42 {
          println!("Is secret of life");
      }
  }
}

fn main() {
  42u32.is_secret();
  43u32.is_secret();
}
```

这正是上面贴标签比方里的第一种情况：标签（`IsSecret`）是你自己印的，东西（`u32` 这个内置的整数类型）是工厂出厂的。`is_secret` 是“是秘密吗”。它的意思是：调用它的那个数如果等于 42（`*self` 就是这个数本身），就打印 `Is secret of life`（“是生命的奥秘”）。所以 `42u32.is_secret();` 会打印一行，`43u32.is_secret();` 什么都不打印。

# Rust 的 trait
- trait 支持“接口继承”和默认实现
```rust
trait Animal {
  // 默认实现
  fn is_mammal(&self) -> bool {
    true
  }
}
trait Feline : Animal {
  // 默认实现
  fn is_feline(&self) -> bool {
    true
  }
}

struct Cat;
// 用的是默认实现。注意：父 trait（supertrait）涉及的所有 trait，都必须逐个单独实现
impl Feline for Cat {}
impl Animal for Cat {}
fn main() {
  let c = Cat{};
  println!("{} {}", c.is_mammal(), c.is_feline());
}
```

> **📖 名词解释**
> - **接口继承（interface inheritance）**：一个 trait 可以要求“实现我的类型，也得实现另一个 trait”。`trait Feline : Animal` 读作“`Feline` 是 `Animal` 的子 trait”，这里的 `Animal` 叫父 trait（supertrait）。
> - **默认实现（default implementation）**：trait 里事先替你写好的方法代码。实现这个 trait 的人如果不另外写，就直接用这份。

`Animal` 是“动物”，`Feline` 是“猫科动物”。两个 trait 里各有一个方法，而且都带着默认实现：`is_mammal`（是哺乳动物吗）直接给出 `true`，`is_feline`（是猫科动物吗）也直接给出 `true`。`Cat` 想当猫科动物，就得照规矩来：`Feline` 的父 trait 是 `Animal`，所以 `Animal` 也得单独实现一次。因此代码里写了两个空着花括号的实现：`impl Feline for Cat {}` 和 `impl Animal for Cat {}`——花括号里什么都不写，用的全是默认实现。注释提醒的就是这件事。程序打印 `true true`。

----
# 练习：实现 Logger trait {#exercise-logger-trait-implementation}

🟡 **中等难度**

- 实现一个 ```Log trait```，里面只有一个方法，叫 `log()`，它接收一个 `u64`
    - 再实现两个不同的日志记录器 ```SimpleLogger``` 和 ```ComplexLogger```，它们都要实现 ```Log trait```。一个要输出 "Simple logger"（“简单的记录器”）和那个 ```u64```，另一个要输出 "Complex logger"（“复杂的记录器”）和那个 ```u64```

Logger 是“日志记录器”：专门负责把程序里发生的事记下来、打出来的东西。

先自己动手写一写，再展开看答案。

<details><summary>参考答案（点击展开）</summary>

```rust
trait Log {
    fn log(&self, value: u64);
}

struct SimpleLogger;
struct ComplexLogger;

impl Log for SimpleLogger {
    fn log(&self, value: u64) {
        println!("Simple logger: {value}");
    }
}

impl Log for ComplexLogger {
    fn log(&self, value: u64) {
        println!("Complex logger: {value} (hex: 0x{value:x}, binary: {value:b})");
    }
}

fn main() {
    let simple = SimpleLogger;
    let complex = ComplexLogger;
    simple.log(42);
    complex.log(42);
}
// 输出：
// Simple logger: 42
// Complex logger: 42 (hex: 0x2a, binary: 101010)
```

</details>

答案里，`SimpleLogger`（简单版）照原样打印数字；`ComplexLogger`（复杂版）还把数字用十六进制（hex）和二进制（binary）各打印了一遍。`42` 的十六进制是 `2a`，二进制是 `101010`，和代码末尾注释里写的输出一致。

----

# Rust trait 的关联类型
```rust
#[derive(Debug)]
struct Small(u32);
#[derive(Debug)]
struct Big(u32);
trait Double {
    type T;
    fn double(&self) -> Self::T;
}

impl Double for Small {
    type T = Big;
    fn double(&self) -> Self::T {
        Big(self.0 * 2)
    }
}
fn main() {
    let a = Small(42);
    println!("{:?}", a.double());
}
```

`Double` 是“翻倍”。它比前面见过的 trait 多了一行：`type T;`。这是一个关联类型（前面讲过：清单上留给实现的人填的一个空），意思是“翻倍以后的结果是什么类型，由实现的人来定”。`fn double(&self) -> Self::T;` 里的 `Self::T` 读作“我这个类型填的 `T`”。

`Small` 和 `Big` 是两个元组结构体（第 5 章讲过元组），里面各装着一个 `u32`。`impl Double for Small` 把空填成了 `Big`：小数翻倍，结果是大数。`Big(self.0 * 2)` 里的 `self.0` 就是 `Small` 里装着的那个数，乘 2 以后装进 `Big`。所以 `Small(42).double()` 得到的是 `Big(84)`，程序打印 `Big(84)`。

# Rust trait 的 impl 用法
- ```impl``` 可以和 trait 搭配着用，用来接收“任何实现了这个 trait 的类型”
```rust
trait Pet {
    fn speak(&self);
}
struct Dog {}
struct Cat {}
impl Pet for Dog {
    fn speak(&self) {println!("Woof!")}
}
impl Pet for Cat {
    fn speak(&self) {println!("Meow")}
}
fn pet_speak(p: &impl Pet) {
    p.speak();
}
fn main() {
    let c = Cat {};
    let d = Dog {};
    pet_speak(&c);
    pet_speak(&d);
}
```

`fn pet_speak(p: &impl Pet)` 读作：“`p` 是一个引用，它指向的东西可以是任何类型，只要那个类型实现了 `Pet`。”调用 `pet_speak(&c)` 时传进来的是猫，调用 `pet_speak(&d)` 时传进来的是狗。函数里写的都是同一句 `p.speak();`，可它每次调用的是各自类型里的那个 `speak`，所以程序先打印 `Meow`，再打印 `Woof!`。

# Rust trait 的 impl 用法
- ```impl``` 也可以用在返回值上
```rust
trait Pet {}
struct Dog;
struct Cat;
impl Pet for Cat {}
impl Pet for Dog {}
fn cat_as_pet() -> impl Pet {
    let c = Cat {};
    c
}
fn dog_as_pet() -> impl Pet {
    let d = Dog {};
    d
}
fn main() {
    let p = cat_as_pet();
    let d = dog_as_pet();
}
```

`fn cat_as_pet() -> impl Pet` 读作：“这个函数会返回一个值，它一定实现了 `Pet`，但具体是哪种类型，函数外面不用知道。”函数里面返回的其实是一只猫（`Cat {}`），`dog_as_pet` 返回的是一只狗（`Dog {}`）。这里的 `Pet` 是一张空清单，一条要求都没列。

----
# Rust 的动态 trait
- 用动态 trait，可以在不知道底层类型的情况下调用 trait 的功能。这叫作 ```type erasure```（类型擦除）
```rust
trait Pet {
    fn speak(&self);
}
struct Dog {}
struct Cat {x: u32}
impl Pet for Dog {
    fn speak(&self) {println!("Woof!")}
}
impl Pet for Cat {
    fn speak(&self) {println!("Meow")}
}
fn pet_speak(p: &dyn Pet) {
    p.speak();
}
fn main() {
    let c = Cat {x: 42};
    let d = Dog {};
    pet_speak(&c);
    pet_speak(&d);
}
```

> **📖 名词解释**
> - **`dyn`**：“动态”（dynamic）的缩写。`&dyn Pet` 是一个指向 trait 对象的引用。
> - **trait 对象（trait object）**：一个只说“它会做这张清单上的事”、不点明具体类型的值，运行时才知道它到底是什么类型。
> - **类型擦除（type erasure）**：把“具体是什么类型”这条信息擦掉，只留下“它会做哪些事”。

这次的参数写的是 `&dyn Pet`，上一节写的是 `&impl Pet`，只差一点，意思却大不一样。`&impl Pet` 是静态分发：编译的时候就替猫、狗各准备一份专用代码。`&dyn Pet` 是动态分发：函数只有一份，传进来的到底是猫还是狗，要等到运行的时候再查（查的就是虚函数表）。这就是“不用知道底层类型，也能调用 trait 的功能”。程序的输出和上一节一样：先打印 `Meow`，再打印 `Woof!`。

----

## 在 `impl Trait`、`dyn Trait` 和枚举之间做选择 {#choosing-between-impl-trait-dyn-trait-and-enums}

先打个比方。

> **💡 生活比喻**
> 学校办活动，要请人上台念稿，可是事先不知道来的会是谁。
>
> 1. 第一种办法：给每一位可能来的同学，都事先单独印一份专用讲稿。人到现场直接念，一点不耽误；代价是来多少人，就得印多少份。
> 2. 第二种办法：只准备一份通用流程，上面写着“来的人先报名字，工作人员再去通讯录里查出他的讲稿”。谁来都行，可每次都要多一步“查通讯录”。
> 3. 第三种办法：把可能来的人全部列在一张名单上，一个不多、一个不少。名单上没有的人，根本上不了台。
>
> 对应到程序里：来的人是类型；“念稿”是 trait 里的方法（例子里的 `area()`）；印专用讲稿是静态分发（单态化）；查通讯录是动态分发，查的就是虚函数表（vtable）；名单就是枚举的全部变体。

这三种做法都能实现多态，但各有各的取舍：

| 做法 | 分发方式 | 性能 | 能装混合类型的集合吗？ | 什么时候用 |
|----------|----------|-------------|---------------------------|-------------|
| `impl Trait` / 泛型 | 静态（单态化） | 零成本——编译时就内联了 | 不能——每个位置只能是一种具体类型 | 默认的选择。函数的参数、返回类型 |
| `dyn Trait` | 动态（vtable，虚函数表） | 每次调用有一点小开销（大约多一次指针跳转） | 能——`Vec<Box<dyn Trait>>` | 需要在集合里混着放不同类型的时候，或者想要插件式的扩展的时候 |
| `enum` | `match` | 零成本——编译时就知道有哪些变体 | 能——但只能是已知的变体 | 变体的集合是**封闭的**、并且在编译时就已知的时候 |

```rust
trait Shape {
    fn area(&self) -> f64;
}
struct Circle { radius: f64 }
struct Rect { w: f64, h: f64 }
impl Shape for Circle { fn area(&self) -> f64 { std::f64::consts::PI * self.radius * self.radius } }
impl Shape for Rect   { fn area(&self) -> f64 { self.w * self.h } }

// 静态分发——编译器为每一种类型各生成一份代码
fn print_area(s: &impl Shape) { println!("{}", s.area()); }

// 动态分发——只有一个函数，指针后面是哪种 Shape 都能用
fn print_area_dyn(s: &dyn Shape) { println!("{}", s.area()); }

// 枚举——封闭的集合，用不着 trait
enum ShapeEnum { Circle(f64), Rect(f64, f64) }
impl ShapeEnum {
    fn area(&self) -> f64 {
        match self {
            ShapeEnum::Circle(r) => std::f64::consts::PI * r * r,
            ShapeEnum::Rect(w, h) => w * h,
        }
    }
}
```

`Shape` 是“形状”，`Circle` 是圆，`Rect` 是长方形，`area` 是“面积”；`radius` 是半径，`w` 和 `h` 是宽和高；`std::f64::consts::PI` 是圆周率 π。三种做法算的是同一件事——面积，只是办法不同：

- `print_area(s: &impl Shape)`：静态分发。圆和长方形各有自己的一份代码，编译时就生成好了。
- `print_area_dyn(s: &dyn Shape)`：动态分发。函数只有一份，指针后面不管是哪种形状都能用。
- `ShapeEnum`：用不着 trait，直接把“圆”和“长方形”列成枚举的两种情况，再用 `match` 分别算。

> **写给 C++ 程序员：** `impl Trait` 像 C++ 的模板（单态化、零成本）。`dyn Trait` 像 C++ 的虚函数（靠虚函数表分发）。带 `match` 的 Rust 枚举像带 `std::visit` 的 `std::variant`——只不过，编译器会强制你把每种情况都匹配到。

> **经验法则**：先用 `impl Trait`（静态分发）。只有在需要装着不同类型的集合，或者编译时没法知道具体类型的时候，才去用 `dyn Trait`。所有的变体都归你管的时候，就用 `enum`。

> **📖 名词解释**
> - **内联（inline）**：编译的时候，编译器把被调用函数的代码直接展开写在调用它的地方，省掉一次“跳过去再跳回来”的功夫。
> - **指针跳转（pointer indirection）**：先顺着指针找到它指向的地方，再从那里拿到要用的东西。每多一层，就多一步。
> - **混合类型的集合（heterogeneous collection）**：一个集合（比如 `Vec`）里放着不止一种类型的值。
> - **`Box<dyn Trait>`**：一个收纳盒（第 7 章讲过的智能指针），里面可以放任何实现了这个 trait 的类型的值，并且不写明具体是哪种类型。
> - **变体（variant）**：枚举（“多选一”的盒子）里的一种情况（第 6 章讲过）。
> - **封闭的集合（closed set）**：成员全部列了出来、不会再加新的集合。
> - **插件式的扩展（plugin-style extensibility）**：像给软件装插件一样，以后再往里加新的类型，原来写好的代码不用改。
> - **`std::variant` 和 `std::visit`**：`std::variant` 是 C++ 标准库里的一种“类型安全的联合”，能装几种指定类型中的某一种，并且自己记着现在装的是哪一种；`std::visit` 是处理它的工具：你交给它一个“访问者”，它按照盒子里装的那种类型，去调用对应的处理代码。
> - **穷尽匹配（exhaustive matching）**：`match` 把每种可能的情况都写到了，一种也不漏。少写一种，编译器就报错。
