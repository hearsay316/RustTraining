# Rust 的泛型 {#rust-generics}

> **你将学到什么：** 泛型类型参数、单态化（monomorphization，也就是零成本的泛型）、trait 约束（trait bounds），以及 Rust 的泛型和 C++ 的模板比起来怎么样——错误信息更好懂，而且用不着 SFINAE。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **泛型（generics）**：带“空格”的代码模板。写代码的时候先不点明是哪种类型，留一个空；用的时候再把具体类型填进去。同一份代码，就能给很多种类型用。
> - **泛型类型参数（generic type parameter）**：那个“空”的名字，写在尖括号里，比如 `<T>` 里的 `T`。
> - **标识符（identifier）**：代码里给变量、函数、类型起的名字。
> - **单态化（monomorphization）**：编译的时候，编译器为每一种填进来的具体类型各抄一份专用代码。
> - **零成本（zero-cost）**：写起来更方便，编译出来的代码却和亲手为每种类型写的一样快，不多花性能。
> - **编译期和运行时**：做饭前看菜谱，是编译期（程序还没跑，编译器在检查）；真正开火炒菜，是运行时（程序正在跑）。
> - **trait 约束（trait bound，也叫 constraint）**：给“空格”加的条件，规定填进来的类型必须会做哪些事。trait 就是能力清单（第 10 章讲过）；约束的意思是“填进来的类型，必须实现了这张清单”。
> - **C++ 的模板（template）**：C++ 里起类似作用的写法：也是先写一份留了空位的代码，用的时候把类型填进去。
> - **SFINAE**：C++ 模板的一条规则，全称是 Substitution Failure Is Not An Error（“替换失败不算错误”）。把一个类型代进某个模板，如果对不上，编译器不报错，只是把这个模板从候选里去掉。C++ 程序员靠这条规则来挑选“该用哪个模板”。开头说“用不着 SFINAE”，意思是：Rust 把要求明明白白写成 trait 约束，不需要靠这种办法。

> **💡 生活比喻**
> 学期末，老师要给全班每个人印一张奖状。奖状是一张模板，中间留了一个空：“______ 同学在本学期表现优秀。”印的时候不写名字，谁得了奖，就把谁的名字填进去。一张模板，全班几十个人都能用，不用给每个人重新排一张。
>
> 对应到程序里：奖状模板是泛型代码；留的那个空是泛型类型参数 `<T>`；填进去的名字是具体类型，比如 `i32` 或者 `bool`；印出来的一张张奖状，是编译器为每种类型各抄出来的专用代码，这一步就是单态化。

- 泛型让同一个算法或者同一种数据结构，可以被很多种数据类型重复使用
    - 泛型参数写成夹在 ```<>``` 里的一个标识符，比如 ```<T>```。这个参数可以取任何合法的名字，不过为了简短，通常取得很短
    - 编译器在编译的时候做单态化，也就是说，每遇到 ```T``` 的一种变化，它就为这种变化生成一个新的类型
```rust
// 返回一个类型为 <T> 的元组，由类型为 <T> 的 left 和 right 组成
fn pick<T>(x: u32, left: T, right: T) -> (T, T) {
   if x == 42 {
    (left, right) 
   } else {
    (right, left)
   }
}
fn main() {
    let a = pick(42, true, false);
    let b = pick(42, "hello", "world");
    println!("{a:?}, {b:?}");
}
```

`pick` 是一个泛型函数：函数名后面的 `<T>` 说明它带着一个空格。`left: T, right: T` 是说，这两个参数是同一种类型，具体是哪种，等调用的时候再填。`-> (T, T)` 是说，交回来的是一个元组（第 5 章讲过：把几个值按顺序打包成的一组），里面装着两个 `T`。函数体只做一件事：`x` 等于 `42`，就按“先左后右”交回 `(left, right)`；否则调换顺序，交回 `(right, left)`。

`main` 里调用了两次，两次填进空格的并不一样：

- `pick(42, true, false)` 填进去的是 `bool`（只有 `true` 和 `false` 两种值的类型）。你并没有写明 `T` 是 `bool`，是编译器看到传进来的是 `true` 和 `false`，自己推出来的（这叫类型推断，第 3 章讲过）。
- `pick(42, "hello", "world")` 填进去的是 `&str`（一段借来只读的文字）。

编译器为这两种填法各抄了一份专用代码，这就是单态化。所以这个程序打印出来的是：`(true, false), ("hello", "world")`。

# Rust 的泛型
- 泛型也可以用在数据类型和关联方法上。还可以只针对某一个具体的 ```<T>``` 写专门的实现（例子：给 ```f32``` 写的和给 ```u32``` 写的可以不一样）
```rust
#[derive(Debug)] // 这个以后再讲
struct Point<T> {
    x : T,
    y : T,
}
impl<T> Point<T> {
    fn new(x: T, y: T) -> Self {
        Point {x, y}
    }
    fn set_x(&mut self, x: T) {
         self.x = x;       
    }
    fn set_y(&mut self, y: T) {
         self.y = y;       
    }
}
impl Point<f32> {
    fn is_secret(&self) -> bool {
        self.x == 42.0
    }    
}
fn main() {
    let mut p = Point::new(2, 4); // i32
    let q = Point::new(2.0, 4.0); // f32
    p.set_x(42);
    p.set_y(43);
    println!("{p:?} {q:?} {}", q.is_secret());
}
```

> **📖 名词解释**
> - **关联方法（associated method）**：写在某个类型的 `impl` 块里、属于这个类型的函数。像 `Point::new(...)` 这样用“类型名加两个冒号”调用的，就是关联方法。
> - **专门的实现（specialization）**：泛型的版本是“不管填什么类型，都这么办”；专门的实现是“只在这一种类型上，换一种办法”。
> - **`Self`**：写在实现里，指“正在实现的是哪个类型”。在 `impl<T> Point<T>` 里，`Self` 就是 `Point<T>`。

这段代码有三块，一块一块看：

- `struct Point<T> { ... }`：一个带空格的结构体（第 5 章讲过，结构体是把几个值打包在一起的自定义类型）。`x : T, y : T` 是说，两个坐标是同一种类型，具体哪种，等用的时候再填。
- `impl<T> Point<T> { ... }`：给所有填法的 `Point` 写的关联方法。`new` 造出一个点；`set_x` 和 `set_y` 用来改坐标，它们带的是 `&mut self`，意思是“把这个点借来改一改”（借用是第 7 章讲过的）。所以要用它们，`p` 得用 `let mut` 声明。
- `impl Point<f32> { ... }`：只给 `Point<f32>` 这一种填法写的实现。`is_secret` 这个方法，只有坐标是 `f32`（一种小数类型）的 `Point` 才有。这就是上一条说的“针对某一个具体的 `<T>` 写专门的实现”。

`main` 里，`Point::new(2, 4)` 传进去的是整数，所以 `p` 是 `Point<i32>`；`Point::new(2.0, 4.0)` 传进去的是小数，所以 `q` 是 `Point<f32>`。最后一句打印出三样东西：`p`、`q`，还有 `q.is_secret()` 的结果。`is_secret` 检查的是 `x` 是不是 `42.0`，而 `q` 的 `x` 是 `2.0`，所以结果是 `false`。整个程序打印出来的是：`Point { x: 42, y: 43 } Point { x: 2.0, y: 4.0 } false`。

`#[derive(Debug)]` 和 `{p:?}` 是为了打印（第 5 章用过）：`Debug` 是一张管“怎样把值打印出来给人看”的清单，`#[derive(Debug)]` 是让编译器自动替 `Point` 写好这张清单的实现，`{:?}` 就是照着这张清单打印的写法。

# 练习：泛型 {#exercise-generics}

🟢 **入门**
- 改一改 ```Point``` 这个类型，让它给 x 和 y 用两种不同的类型（```T``` 和 ```U```）

先自己动手写一写，再展开看答案。

<details><summary>参考答案（点击展开）</summary>

```rust
#[derive(Debug)]
struct Point<T, U> {
    x: T,
    y: U,
}

impl<T, U> Point<T, U> {
    fn new(x: T, y: U) -> Self {
        Point { x, y }
    }
}

fn main() {
    let p1 = Point::new(42, 3.14);        // Point<i32, f64>
    let p2 = Point::new("hello", true);   // Point<&str, bool>
    let p3 = Point::new(1u8, 1000u64);    // Point<u8, u64>
    println!("{p1:?}");
    println!("{p2:?}");
    println!("{p3:?}");
}
// 输出：
// Point { x: 42, y: 3.14 }
// Point { x: "hello", y: true }
// Point { x: 1, y: 1000 }
```

</details>

答案里多了一个空格 `U`。`struct Point<T, U>` 里，`x` 的类型是 `T`，`y` 的类型是 `U`，两个空可以各填各的。`main` 里调用了三次，填进去的分别是 `Point<i32, f64>`（整数和小数）、`Point<&str, bool>`（一段文字和一个 `bool`）和 `Point<u8, u64>`（两种整数）。写成 `1u8`，是在告诉编译器“这个 `1` 是 `u8` 类型的”。

代码最后用注释列出了程序的输出：三个 `println!` 各打印一行，就是 `p1`、`p2`、`p3` 这三个点各自装着什么。

### 把 Rust 的 trait 和泛型结合起来 {#combining-rust-traits-and-generics}

> **💡 生活比喻**
> 游乐场的过山车门口立着一块牌子：“身高 1.2 米以上才能坐。”谁都可以来排队，但检票员只放行够高的人。
>
> 对应到程序里：过山车是函数 `get_area`；排队的人是填进 `T` 的类型；门口的牌子是 `T: ComputeArea` 这条约束；“够不够高”的检查，是编译器在编译的时候查看这种类型有没有实现 `ComputeArea`。不会算面积的类型，编译器直接不放行。

- trait 可以用来给泛型类型加限制（这种限制叫约束，constraint）
- 约束可以这样写：在泛型类型参数后面加一个 ```:```；也可以用 ```where``` 来写。下面定义了一个泛型函数 ```get_area```，它接受任何类型的 ```T```，只要这种类型实现了 ```ComputeArea``` 这个 ```trait```
```rust
    trait ComputeArea {
        fn area(&self) -> u64;
    }
    fn get_area<T: ComputeArea>(t: &T) -> u64 {
        t.area()
    }
```
- [▶ 到 Rust Playground 上试一试](https://play.rust-lang.org/)

`ComputeArea` 是一张能力清单，上面只有一件事：`area(&self)`，算出面积，交回来一个 `u64` 整数。这一行末尾是分号，没有函数体，意思是“会做这件事就行，具体怎么做，由实现它的类型自己写”。

`fn get_area<T: ComputeArea>` 里，`T` 后面的冒号就是在写约束：“`T` 必须实现 `ComputeArea`”。有了这条约束，函数体里才敢写 `t.area()`：编译器知道，不管传进来的是哪种类型，它一定会有 `area` 这个方法。`(t: &T)` 里的 `&` 表示只是借来用一用，不拿走。

第二种写法 `where`，是把约束挪到函数签名后面再写。第 10 章的 `add_and_print` 函数用的就是这种写法。同一个 `get_area` 用 `where` 写出来是这样：`fn get_area<T>(t: &T) -> u64 where T: ComputeArea`。约束又多又长的时候，用 `where` 写更清楚。

### 把 Rust 的 trait 和泛型结合起来
- 约束可以同时有好几个
```rust
trait Fish {}
trait Mammal {}
struct Shark;
struct Whale;
impl Fish for Shark {}
impl Fish for Whale {}
impl Mammal for Whale {}
fn only_fish_and_mammals<T: Fish + Mammal>(_t: &T) {}
fn main() {
    let w = Whale {};
    only_fish_and_mammals(&w);
    let _s = Shark {};
    // 编译不通过
    only_fish_and_mammals(&_s);
}
```

`Fish + Mammal` 中间的 `+` 表示“两个要求都要满足”：填进来的 `T` 必须既实现了 `Fish`，又实现了 `Mammal`。这两张清单都是空的，一件要做的事都没列，只用来给类型“贴个标签”。

例子里，`Shark`（鲨鱼）只实现了 `Fish`；`Whale`（鲸）两张清单都实现了。所以 `only_fish_and_mammals(&w)` 传鲸没问题。传鲨鱼的那一句编译不过：编译器报的是 `error[E0277]`：the trait bound `Shark: Mammal` is not satisfied，意思是“`Shark` 没有满足 `Mammal` 这条约束”，并且提醒你：`Mammal` 还没有替 `Shark` 实现。`struct Shark;` 这种直接用分号结束的写法，表示的是一个没有字段的结构体。参数名 `_t` 开头的下划线表示“这个参数暂时用不上”。

### 在数据类型里使用 trait 约束 {#rust-traits-constraints-in-data-types}
- 在数据类型里，trait 约束可以和泛型结合起来用
- 在下面的例子里，我们定义了 ```PrintDescription``` 这个 ```trait```，还定义了一个泛型的 ```struct``` ```Shape```，它有一个成员受这个 trait 约束
```rust
trait PrintDescription {
    fn print_description(&self);
}
struct Shape<S: PrintDescription> {
    shape: S,
}
// 通用的 Shape 实现：适用于任何实现了 PrintDescription 的类型
impl<S: PrintDescription> Shape<S> {
    fn print(&self) {
        self.shape.print_description();
    }
}
```
- [▶ 到 Rust Playground 上试一试](https://play.rust-lang.org/)

`struct Shape<S: PrintDescription>` 把约束写在了结构体上。`Shape` 里装着一个成员 `shape`，它的类型是 `S`，而 `S` 必须实现 `PrintDescription`（会“打印自己的描述”）。空格的名字这次取的是 `S`，不是 `T`，这没有问题，名字本来就可以随便取。

`impl<S: PrintDescription> Shape<S>` 的意思是：只要 `S` 会打印描述，`Shape<S>` 就有一个 `print` 方法。这个方法做的事，就是转而调用里面那个成员的 `print_description()`。这样一来，`Shape` 不用知道里面装的到底是什么，只知道它一定会介绍自己。

# 练习：trait 约束和泛型 {#exercise-traits-constraints-and-generics}

🟡 **中级**

> **📖 名词解释**
> - **cipher**：英文里是“密码”的意思，这里指把信息搅乱、让别人看不懂的加密办法。题目里的名字都是从这个词来的：`CipherText` 是“密文”，`encrypt` 是“加密”，`CipherOne` 和 `CipherTwo` 就是“加密方法一”和“加密方法二”。
> - **成员（member）**：结构体里装的一项，比如 `Shape` 里的 `shape`。

- 写一个 ```struct```，它有一个泛型的成员 ```cipher```，这个成员的类型要实现 ```CipherText```
```rust
trait CipherText {
    fn encrypt(&self);
}
// TODO（待办）
//struct Cipher<>

```
- 接着，在这个 ```struct``` 的 ```impl``` 里实现一个叫 ```encrypt``` 的方法，让它去调用 ```cipher``` 上的 ```encrypt```
```rust
// TODO（待办）
impl for Cipher<> {}
```
- 接着，给两个叫 ```CipherOne``` 和 ```CipherTwo``` 的结构体实现 ```CipherText```（里面只写一句 ```println()``` 就行）。造出 ```CipherOne``` 和 ```CipherTwo```，再通过 ```Cipher``` 去调用它们

先自己动手写一写，再展开看答案。

<details><summary>参考答案（点击展开）</summary>

```rust
trait CipherText {
    fn encrypt(&self);
}

struct Cipher<T: CipherText> {
    cipher: T,
}

impl<T: CipherText> Cipher<T> {
    fn encrypt(&self) {
        self.cipher.encrypt();
    }
}

struct CipherOne;
struct CipherTwo;

impl CipherText for CipherOne {
    fn encrypt(&self) {
        println!("CipherOne encryption applied");
    }
}

impl CipherText for CipherTwo {
    fn encrypt(&self) {
        println!("CipherTwo encryption applied");
    }
}

fn main() {
    let c1 = Cipher { cipher: CipherOne };
    let c2 = Cipher { cipher: CipherTwo };
    c1.encrypt();
    c2.encrypt();
}
// 输出：
// CipherOne encryption applied
// CipherTwo encryption applied
```

</details>

答案的思路和前面的 `Shape` 一样。题目起手的 `struct Cipher<>`，尖括号里要填的就是 `T: CipherText`，所以 `Cipher` 是一个带空格的结构体，空格 `T` 必须实现 `CipherText`；第二段的 `impl for Cipher<> {}`，补全以后就是答案里的 `impl<T: CipherText> Cipher<T>`。`Cipher` 自己的 `encrypt` 方法什么也不多做，只是转手调用里面那个成员的 `encrypt`。`main` 里造了两个 `Cipher`：`c1` 里装的是 `CipherOne`，`c2` 里装的是 `CipherTwo`。调用 `c1.encrypt()`，转手调用的是 `CipherOne` 的 `encrypt`。

代码最后用注释列出了程序的输出，照原样留着英文。`CipherOne encryption applied` 是“给 CipherOne 做了加密”，`CipherTwo encryption applied` 是“给 CipherTwo 做了加密”。

### Rust 的类型状态模式和泛型 {#rust-type-state-pattern-and-generics}

> **📖 名词解释**
> - **状态机（state machine）**：进度记录册，记着“现在做到第几步”，还规定了“做完哪一步，才能做哪一步”。它同一时刻只能处在几种状态中的一种，想换状态，只能按规定的路线换。
> - **转换（transition）**：从一个状态换到另一个状态，比如从“空闲”变成“飞行中”。
> - **类型状态模式（type state pattern）**：把每一种状态做成一个单独的类型。哪些事允许做，由“现在是什么类型”决定，所以编译器在编译期就能替你把关。

> **💡 生活比喻**
> 全自动洗衣机有“待机”和“洗涤中”两个状态。待机的时候，“启动”键才有用；一旦开始洗，门就锁上了，“启动”键按了没反应，能用的只剩“停止”。你不可能在洗涤中途再按一次“启动”。这不是靠你记住规矩，而是机器根本不给你这个选项。
>
> 对应到程序里：洗衣机是无人机 `Drone`；“待机”和“洗涤中”是 `Idle` 和 `Flying` 两个状态；“启动”是 `takeoff()`（起飞），“停止”是 `land()`（降落）；“按不动的键”，就是状态不对时那个方法根本不存在。

- Rust 的类型可以用来在*编译期*强制守住状态机的转换规则
    - 想象一架无人机 ```Drone```，比方说它有两种状态：```Idle```（空闲）和 ```Flying```（飞行中）。在 ```Idle``` 状态下，唯一允许调用的方法是 ```takeoff()```。在 ```Flying``` 状态下，我们允许 ```land()```
    
- 一种办法是像下面这样，把这台状态机表示出来
```rust
enum DroneState {
    Idle,
    Flying
}
struct Drone {x: u64, y: u64, z: u64, state: DroneState}  // x、y、z 是坐标
```
- 这样做需要很多运行时的检查，才能守住状态机的规矩——[▶ 试一试](https://play.rust-lang.org/)，看看为什么

这段代码用枚举来记状态（第 6 章讲过，枚举是“多选一”的盒子）。`DroneState` 只有 `Idle` 和 `Flying` 两种情况；结构体 `Drone` 里有一个成员 `state`，记着它现在处于哪种状态。

这样做，状态只是“记下来的一个值”。要守住“飞行中不能再起飞”的规矩，就得在每个方法开头写一句判断，看看 `state` 现在是什么，不对就拒绝。这些判断要等程序跑起来（运行时）才一次次去做，而且漏写一处，编译器也不会提醒。这就是上一条说的“很多运行时的检查”。

### 用泛型实现类型状态模式

> **📖 名词解释**
> - **`PhantomData<T>`（幽灵数据）**：标准库里现成的一个特殊类型。它在类型里占一个名分，运行时却不占任何空间。phantom 是“幽灵”的意思。
> - **标记类型（marker type）**：自己不存任何数据，只用来“做个记号”的类型。`PhantomData<T>` 里的 `T`，就像贴在上面的一张标签。
> - **零大小（zero-sized）**：这种类型的值，占的空间是零。

> **💡 生活比喻**
> 两只一模一样的箱子，外面贴的标签不同：一只贴“待起飞”，一只贴“飞行中”。箱子里装的东西一样多，标签薄得可以忽略，不占地方。贴着“待起飞”标签的箱子，才能送去“起飞”这一步；贴着“飞行中”的箱子，只能送去“降落”这一步。
>
> 对应到程序里：箱子是 `Drone<T>`，里面装的 `x`、`y`、`z` 坐标都一样；标签是 `PhantomData<T>`，`T` 写的是 `Idle` 还是 `Flying`，箱子就贴着哪种标签；标签不占地方，就是“零大小”。

> **💡 生活比喻**
> 游乐场的门票是一次性的。你拿着票走到闸机前，检票进闸：闸机把票收走，吐给你一只手环。从这一刻起，你手上只有手环，没有票了，所以不可能再拿它进一次闸。
>
> 对应到程序里：票是 `Drone<Idle>`，手环是 `Drone<Flying>`；检票换手环是 `takeoff(self) -> Drone<Flying>`。它的参数写的是 `self`，不是 `&self`：它把原来那个值整个拿走（所有权交出去了，第 7 章讲过），交回来的是另一个状态的值。原来那个已经不在你手上，所以同一架无人机不可能起飞两次。

- 泛型让我们能在*编译期*就守住状态机的规矩。这要用到一个特殊的泛型，叫 ```PhantomData<T>```
- ```PhantomData<T>``` 是一种 ```zero-sized```（大小为零）的标记类型。在这里，我们用它来表示 ```Idle``` 和 ```Flying``` 两种状态，可它在运行时占的空间是 ```zero```（零）
- 注意，```takeoff``` 和 ```land``` 这两个方法拿 ```self``` 当参数。这叫 ```consuming```（把值“用掉”），和 ```&self``` 形成对比（```&self``` 用的是借用）。简单来说，对 ```Drone<Idle>``` 调用一次 ```takeoff()``` 以后，我们只能拿回一个 ```Drone<Flying>```；反过来也一样
```rust
struct Drone<T> {x: u64, y: u64, z: u64, state: PhantomData<T> }
impl Drone<Idle> {
    fn takeoff(self) -> Drone<Flying> {...}
}
impl Drone<Flying> {
    fn land(self) -> Drone<Idle> { ...}
}
```
    - [▶ 到 Rust Playground 上试一试](https://play.rust-lang.org/)

这段代码只是示意，`{...}` 和 `{ ...}` 表示函数体省略没写。这里把 `Idle` 和 `Flying` 当作两个类型来用（下面的要点说了，它们可以是大小为零的结构体）。

- `struct Drone<T> { ... state: PhantomData<T> }`：无人机带上了一个空格 `T`，最后那个成员 `state` 的类型是 `PhantomData<T>`。它不存任何东西，只是给这架无人机贴上标签：`Drone<Idle>` 是“空闲中”的无人机，`Drone<Flying>` 是“飞行中”的无人机。
- `impl Drone<Idle> { ... }`：`takeoff` 只存在于 `Drone<Idle>` 上。它把 `Idle` 版的无人机整个拿走，交回一个 `Flying` 版的。
- `impl Drone<Flying> { ... }`：`land` 只存在于 `Drone<Flying>` 上。它反过来，把 `Flying` 版拿走，交回 `Idle` 版。

这就是“把 `self` 用掉”的好处。状态不对时，想调的方法根本不存在，编译器在编译期就拦下来。比方说对一架 `Drone<Flying>` 调用 `takeoff()`，编译器会报错，大意是“在 `Drone<Flying>` 上找不到叫 `takeoff` 的方法”。程序还没跑，错误就已经被找出来了，运行时用不着再查一遍状态。

### 用泛型实现类型状态模式
- 关键要点：
    - 状态可以用结构体来表示（大小为零的结构体）
    - 我们可以把状态 ```T``` 和 ```PhantomData<T>```（大小为零）结合起来用
    - 给状态机的某一个阶段实现方法，现在只是写一个 ```impl State<T>``` 的事了
    - 用一个把 ```self``` 用掉的方法，从一个状态转到另一个状态
    - 这给了我们 ```zero cost```（零成本）抽象。编译器可以在编译期守住状态机的规矩；状态不对，就不可能调用那些方法

### Rust 的建造者模式 {#rust-builder-pattern}

> **📖 名词解释**
> - **建造者模式（builder pattern）**：把“造一个东西”拆成一步一步。先从一份还没配置好的“建造者”开始，每调用一个方法，就补上一项，最后得到想要的东西。
> - **链式调用（chaining）**：把调用用 `.` 一个接一个连起来写，像串珠子一样。
> - **GPIO**：全称是 General-Purpose Input/Output（通用输入输出），指芯片上一排可以用程序控制的引脚。
> - **引脚（pin）、高电平和低电平（high / low）**：引脚是芯片伸出来的一根“接线脚”。每根引脚可以处在高电平或者低电平，可以想成开关的“开”和“关”。

> **💡 生活比喻**
> 在食堂配餐：先拿一个空餐盘，然后“加米饭”“加一个蛋”“加一杯豆浆”，一样一样往上加，最后端走的就是配好的那一餐。每说一句，都是在原来那份的基础上再加一样。
>
> 对应到程序里：空餐盘是一份还没配置的 GPIO 配置；“加米饭”这些是建造者上的方法。每个方法都把当前这份用掉（`self`），交回补好这一项的新的一份；一句接一句说下去，就是链式调用。

- 把 ```self``` 用掉的做法，用在建造者模式里很有用
- 想象一个 GPIO 配置，它有几十个引脚。每个引脚可以配置成高电平（high）或者低电平（low），默认是低电平
```rust
#[derive(default)]
enum PinState {
    #[default]
    Low,
    High,
} 
#[derive(default)]
struct GPIOConfig {
    pin0: PinState,
    pin1: PinState
    ... 
}
```
- 建造者模式可以用来搭出一个 GPIO 配置，办法是链式调用——[▶ 试一试](https://play.rust-lang.org/)

这段代码只是示意，不能原样运行：`...` 表示“后面还有很多引脚，省略不写”。`PinState` 是一个“多选一”的盒子，只有 `Low` 和 `High` 两种情况，上面的 `#[default]` 标明了默认是 `Low`。`GPIOConfig` 这个结构体里，每个引脚各占一项，像 `pin0`、`pin1`。还有一点：原文的 `#[derive(default)]` 是小写的 `default`，这里照原样保留，没有改动；Rust 里这个派生宏的名字是大写的 `Default`（第 11 章会讲）。

要配置的引脚有几十个，一项一项分开写会很啰嗦。用建造者模式，每个方法都把 `self` 用掉，再交回改好的新配置，所以能把调用用 `.` 连成一串，一路写下去。
