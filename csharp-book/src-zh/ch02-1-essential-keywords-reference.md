## C# 程序员必备的 Rust 关键字 {#essential-rust-keywords-for-c-developers}

> **你将学到什么：** 一张速查对照表，把 Rust 的关键字和 C# 里对应的写法一一对上——管“谁能看见、谁能用”的可见性修饰符（visibility modifier），和所有权有关的关键字，控制流程的写法，定义类型的写法，还有模式匹配（pattern matching）的语法。
>
> **难度：** 🟢 入门

弄懂 Rust 的关键字各自是干什么用的，C# 程序员才能在这门新语言里走得又快又稳。

> **💡 生活比喻**
> 这份参考像一本**双语对照小词典**。你已经会说 C# 这门“语言”，现在要学 Rust。碰到看不懂的 Rust 代码，就查一查：一边是你熟悉的 C# 写法，另一边是 Rust 里对应的写法。
>
> 不过词典也有帮不上忙的时候。有的 Rust 关键字在 C# 里没有对应的说法，本节最后单独列了这些。还有的只是“有点像”，并不完全一样。对照只是帮你入门，每个关键字到底是什么意思，还要看它旁边的说明。
>
> 对应到程序里：词典的一边是 C# 关键字，另一边是 Rust 关键字。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **关键字（keyword）**：语言留给自己的特殊单词，比如 `let`、`fn`。每个都有专门的含义，你不能拿它当变量名。
> - **类（class）、字段（field）、方法（method）**：类是把一份数据和操作这份数据的函数打包在一起的东西。类里装的数据叫字段；写在类里面的函数叫方法。
> - **参数（parameter）和返回值（return value）**：你交给函数的东西叫参数；函数做完事交回来的东西叫返回值。
> - **编译期 / 运行时（compile time / runtime）**：编译期是“做饭前看菜谱”，程序还没跑，编译器正在检查代码；运行时是“真正开火炒菜”，程序正在跑。
> - **crate**：Rust 里的一个“包”，可以是一整个程序，也可以是一个库。
> - **模块（module）**：代码里的“文件夹”。用 `mod` 开头的一段代码就是一个模块，里面可以放函数和类型，也可以再套更小的模块。
> - **`{}` 占位符**：Rust 用 `println!` 往屏幕上打印一行字。`println!` 是一个宏（macro，会写代码的代码），文字里的 `{}` 是一个空位，会被逗号后面那个值填上。

### 可见性和访问控制的关键字

> **💡 生活比喻**
> 把一个软件项目想成一栋办公楼。一个 crate 是一整栋楼，也就是一家公司；模块是楼里一个套一个的部门。每样东西（一个类型、一个函数、一个字段……）门口都挂着一块牌子，写着“谁可以进来用它”：
>
> - **对外公开**：谁都能用。C# 里是 `public`，Rust 里是 `pub`。
> - **什么都不写**：只在本部门（和它里面更小的部门）能用。这是 Rust 的默认状态，叫私有（private）。
> - **只限本公司**：这栋楼里所有部门都能用，公司外面不行。C# 里最接近的是 `internal`，Rust 里是 `pub(crate)`。
> - **只给上一级部门**：Rust 的 `pub(super)`。
>
> 对应到程序里：公司是 crate；部门是模块；门口的牌子就是写在东西前面的 `pub`、`pub(crate)` 这些关键字。

> **📖 名词解释**
> - **可见性修饰符 / 访问修饰符（visibility modifier / access modifier）**：写在类型、字段、方法前面的关键字，规定“谁能看见它、谁能用它”。
> - **程序集（assembly）**：C# 编译打包出来的一个单元，通常就是一个 `.dll` 或 `.exe` 文件。`internal` 的意思是“只在这个单元里面能用”。
> - **继承（inheritance）和子类（subclass）**：一个类把另一个类的字段和方法接过来，自己再加点东西。接过来的那个叫子类。`protected` 的意思是“本类和子类能用”。
> - **using 别名**：C# 的写法 `using 短名字 = 某个类型;`，给一个类型再起个名字。代码注释说 Rust 的重新导出有点像它。
> - **重新导出（re-export）**：把别处公开的东西，在自己这里再挂个牌，让别人可以从自己这里找到它。`pub use super::PublicStruct;` 就是把上一级模块里的 `PublicStruct` 挂到 `my_module` 这里。
> - **组合（composition）**：不靠继承去“接过来”，而是把要用到的东西当成一个零件，装进自己的类型里。C# 的 `protected` 在 Rust 里没有直接对应的写法，代码注释给的办法就是改用组合。

#### C# 的访问修饰符

```csharp
public class Example
{
    public int PublicField;           // 到处都能访问
    private int privateField;        // 只有本类里面能访问
    protected int protectedField;    // 本类和子类能访问
    internal int internalField;      // 只在本程序集（assembly）里能访问
    protected internal int protectedInternalField; // 上面两种的组合
}
```

#### Rust 的可见性关键字

```rust
// pub - 把东西公开（类似 C# 的 public）
pub struct PublicStruct {
    pub public_field: i32,           // 公开字段
    private_field: i32,              // 默认是私有的（不用写任何关键字）
}

pub mod my_module {
    pub(crate) fn crate_public() {}     // 只在当前 crate 内公开（类似 internal）
    pub(super) fn parent_public() {}    // 对上一级模块公开
    pub(self) fn self_public() {}       // 只在当前模块内公开（和私有一样）
    
    pub use super::PublicStruct;        // 重新导出（类似 using 别名）
}

// C# 的 protected 在这里没有直接对应的写法 - 改用组合（composition）
```

两段对照下来，只有一处对不上号：C# 的 `protected` 在 Rust 里没有直接对应的写法，办法是改用组合（composition）。

### 内存和所有权的关键字

> **💡 生活比喻**
> 把一个值想成一件东西，拥有它的变量是它的主人。别人想用这件东西，有三种办法：
>
> - **借来看**：东西还是主人的，你只能看，不能改。很多人可以同时借来看。
> - **借来改**：东西还是主人的，但你可以动它。同一时刻只能借给一个人。
> - **整个送人**：不是借，是把东西连同“主人”的身份一起交出去。送出去以后，原来的主人手里就没有它了。
>
> 对应到程序里：借来看是 `&`，借来改是 `&mut`，整个送人是 `move`（移动）。C# 里相近的写法是 `in` 参数和 `ref` 参数。

> **📖 名词解释**
> - **所有权（ownership）**：每个值都有唯一的主人。主人把它交出去（move，移动）以后，自己就不能再用它了。
> - **借用（borrow）/ 引用（reference）**：向主人借来用一用，不拿走，借来的东西在代码里叫引用。很多人可以同时只读借（`&`）；但同一时刻只能有一个人可写借（`&mut`）。
> - **按引用传递（pass by reference）**：把东西本身交给函数，而不是复制一份给它。C# 用 `ref`，Rust 用 `&` 或 `&mut`。
> - **输出参数（output parameter）**：C# 的 `out` 参数。函数通过它把一个结果交回来。
> - **只读引用**：C# 的 `in` 参数。按引用传，但函数里不许改它。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。“记住外面的变量”叫**捕获**（capture）。写上 `move`，就是让闭包把这些变量整个拿走，而不是借。
> - **栈和堆（stack / heap）**：栈是手边的文具盒，拿取快、空间小、用完即收；堆是仓库，空间大，但要登记、找起来慢一点。把东西放进仓库，叫**堆分配**（heap allocation）。
> - **`Box`**：一个带管理功能的收纳盒。东西放进仓库（堆）里，盒子记着它在哪儿；盒子不用了，里面的东西也跟着清理掉。
> - **`Vec<T>`**：一个能装很多个 `T` 的列表，长度可以变。`vec![1, 2, 3]` 是造一个装着 1、2、3 的列表；`.push(42)` 是在末尾添一个 42；`.len()` 是问“现在有几个”。

#### C# 的内存关键字

```csharp
// ref - 按引用传递
public void Method(ref int value) { value = 10; }

// out - 输出参数
public bool TryParse(string input, out int result) { /* */ }

// in - 只读引用（C# 7.2 及以上）
public void ReadOnly(in LargeStruct data) { /* 不能修改 data */ }
```

#### Rust 的所有权关键字

```rust
// & - 不可变引用（类似 C# 的 in 参数）
fn read_only(data: &Vec<i32>) {
    println!("Length: {}", data.len()); // 能读，不能改
}

// &mut - 可变引用（类似 C# 的 ref 参数）
fn modify(data: &mut Vec<i32>) {
    data.push(42); // 能改
}

// move - 在闭包里强制按“移动”的方式捕获
let data = vec![1, 2, 3];
let closure = move || {
    println!("{:?}", data); // data 被移动进了闭包
};
// 到这里，data 已经不能再用了

// Box - 堆分配（类似 C# 对引用类型用 new）
let boxed_data = Box::new(42); // 在堆上分配
```

### 控制流程的关键字

> **💡 生活比喻**
> Rust 那段代码里的 `find_value()`，可以想成在河边钓鱼，目标是钓到那条 42 号鱼：
>
> 1. 还没收工，就再钓一轮（`loop`）。每钓上一条鱼，就是调用一次 `get_next()`。
> 2. 鱼太小（值小于 0）：扔回河里，直接开始下一轮（`continue`）。
> 3. 鱼大得离谱（值大于 100）：收工，空手回家（`break None`）。
> 4. 鱼正好是 42 号（值等于 42）：收工，带着它回家（`break Some(value)`）。
> 5. 其他的鱼：不要，接着钓。
>
> 对应到程序里：带回家的鱼是 `Some(value)`，空手回家是 `None`。`break` 后面可以跟着一个值，这个值就是整个 `loop` 的结果。

> **📖 名词解释**
> - **隐式返回（implicit return）**：Rust 函数的最后一行如果是一个值，不用写 `return`，它也会自动成为返回值。
> - **`Option`**：一个盒子，里面可能有东西，也可能没有。`Some(值)` 是有，`None` 是没有。
> - **迭代器（iterator）**：一条传送带，每次吐出一个元素，直到没有为止。`iterator.next()` 是让传送带往前走一格：有东西就给出 `Some(元素)`，没有了就给出 `None`。
> - **`yield return`**：C# 的写法。函数每做到这里，就交出一个值，并且记住做到了哪儿，下次被调用时从这儿接着做。
> - **无限循环（infinite loop）**：没有写停止条件的循环，只能靠 `break` 出来。

#### C# 的控制流程

```csharp
// return - 带着一个值离开函数
public int GetValue() { return 42; }

// yield return - 迭代器写法
public IEnumerable<int> GetNumbers()
{
    yield return 1;
    yield return 2;
}

// break/continue - 控制循环
foreach (var item in items)
{
    if (item == null) continue;
    if (item.Stop) break;
}
```

#### Rust 的控制流程关键字

```rust
// return - 明确写出 return（通常用不着）
fn get_value() -> i32 {
    return 42; // 明确写出的 return
    // 或者只写：42（隐式返回）
}

// break/continue - 控制循环（break 可以带一个值）
fn find_value() -> Option<i32> {
    loop {
        let value = get_next();
        if value < 0 { continue; }
        if value > 100 { break None; }      // 带着一个值退出循环
        if value == 42 { break Some(value); } // 成功时带着值退出循环
    }
}

// loop - 无限循环（类似 while(true)）
loop {
    if condition { break; }
}

// while - 有条件的循环
while condition {
    // 要重复执行的代码
}

// for - 遍历迭代器的循环
for item in collection {
    // 要重复执行的代码
}
```

### 定义类型的关键字

> **💡 生活比喻**
> C# 的类像一张登记卡：数据（字段）和做法（方法）写在同一对花括号里。Rust 把它拆成了两页：`struct` 这一页只写“它装着哪些数据”；`impl` 这一页写“它能做哪些事”。
>
> 对应到程序里：登记卡的前一页是 `struct MyStruct { ... }`，后一页是 `impl MyStruct { ... }`。

> **📖 名词解释**
> - **引用类型和值类型（reference type / value type）**：C# 里，`class` 造出来的是引用类型，变量里装的不是东西本身，而是一张写着“东西在哪儿”的地址条；`struct` 造出来的是值类型，变量里直接装着东西本身。
> - **接口（interface）和契约（contract）**：一份“必须会做哪些事”的清单。只列要求，不负责写具体怎么做。
> - **委托（delegate）**：给“某一类函数”的类型起名字的写法。`MyDelegate` 表示“接收一个 int、没有返回值”的这一类函数，所以注释说它像**函数指针**（function pointer）。
> - **代数数据类型（algebraic data type，ADT）**：Rust 的枚举（enum）。枚举是“多选一”的盒子：只能是其中一种情况（叫变体，variant），而且每种情况还能带着数据。
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。一个类型实现了某个 trait，就说明它会做清单上的事。它像 C# 的 `interface`，但功能更多。
> - **默认实现（default implementation）**：清单上不光能写“要做哪些事”，还能直接把做法写好。照着做的类型可以直接用这份做法，也可以换成自己的。
> - **类型别名（type alias）**：给一个已有的类型再起个名字，像起外号。
> - **实现块（implementation block）**：用 `impl` 开头的一段代码，专门用来给类型写方法，或者写明一个类型怎样实现某个 trait。

#### C# 的类型关键字

```csharp
// class - 引用类型
public class MyClass { }

// struct - 值类型
public struct MyStruct { }

// interface - 定义契约
public interface IMyInterface { }

// enum - 枚举
public enum MyEnum { Value1, Value2 }

// delegate - 函数指针
public delegate void MyDelegate(int value);
```

#### Rust 的类型关键字

```rust
// struct - 数据结构（有点像把 C# 的 class 和 struct 合在一起）
struct MyStruct {
    field: i32,
}

// enum - 代数数据类型（比 C# 的 enum 强大得多）
enum MyEnum {
    Variant1,
    Variant2(i32),              // 能带着数据
    Variant3 { x: i32, y: i32 }, // 像结构体的变体
}

// trait - 定义接口（像 C# 的 interface，但更强大）
trait MyTrait {
    fn method(&self);
    
    // 默认实现（类似 C# 8 及以上的默认接口方法）
    fn default_method(&self) {
        println!("Default implementation");
    }
}

// type - 类型别名（类似 C# 的 using 别名）
type UserId = u32;
type Result<T> = std::result::Result<T, MyError>;

// impl - 实现块（C# 里没有对应的写法 - 方法是另外单独定义的）
impl MyStruct {
    fn new() -> MyStruct {
        MyStruct { field: 0 }
    }
}

impl MyTrait for MyStruct {
    fn method(&self) {
        println!("Implementation");
    }
}
```

### 定义函数的关键字

> **📖 名词解释**
> - **类方法**：属于类本身、不属于某个具体对象的方法，直接用类名调用。C# 用 `static` 标记。
> - **基类（base class）**：被别的类继承的那个类。继承它的叫子类。
> - **虚方法（virtual method）和重写（override）**：基类里标了 `virtual` 的方法，子类可以用 `override` 换成自己的做法。
> - **抽象方法（abstract method）**：只说“必须有这么一个方法”，不写具体怎么做。必须由子类实现。
> - **编译期函数（`const fn`）**：编译器在编译的时候就能把结果算出来的函数。
> - **异步（async）**：发起一件事之后不站在原地干等，等它有结果了再回来处理。`.await` 的意思是“在这儿等它出结果”。
> - **外部函数接口（Foreign Function Interface，FFI）**：让 Rust 写的代码和别的语言（比如 C）写的代码互相调用的一套约定。`extern "C"` 表示“这个函数按 C 语言的规矩来调用”。
> - **内存安全（memory safety）**：程序不会去读、去改不属于它的内存。`unsafe fn` 就是里面可能做出破坏这件事的操作的函数。

#### C# 的函数关键字

```csharp
// static - 类方法（属于类本身，不属于某个对象）
public static void StaticMethod() { }

// virtual - 可以被子类重写
public virtual void VirtualMethod() { }

// override - 重写基类的方法
public override void VirtualMethod() { }

// abstract - 必须由子类实现
public abstract void AbstractMethod();

// async - 异步方法
public async Task<int> AsyncMethod() { return await SomeTask(); }
```

#### Rust 的函数关键字

```rust
// fn - 定义函数（像 C# 的方法，但可以独立存在，不必放在类里）
fn regular_function() {
    println!("Hello");
}

// const fn - 编译期函数（像 C# 的 const，只不过是用在函数上）
const fn compile_time_function() -> i32 {
    42 // 这个值在编译的时候就能算出来
}

// async fn - 异步函数（类似 C# 的 async）
async fn async_function() -> i32 {
    some_async_operation().await
}

// unsafe fn - 可能违反内存安全的函数
unsafe fn unsafe_function() {
    // 里面可以做不安全的操作
}

// extern fn - 外部函数接口
extern "C" fn c_compatible_function() {
    // 可以被 C 语言调用
}
```

### 声明变量的关键字

> **💡 生活比喻**
> 把变量想成一个盒子。盒子有两种：一种封了口，放进去的东西不能换；一种能打开，可以随时换。
>
> 这里的关键区别是：Rust 的 `let` 造出来的盒子默认是封口的，想让它能打开，要加上 `mut`。
>
> 对应到程序里：封口的叫**不可变**（immutable），能打开的叫**可变**（mutable）。

> **📖 名词解释**
> - **变量绑定（variable binding）**：Rust 对“造一个变量并给它值”的叫法，意思和“声明变量”差不多。
> - **类型推断（type inference）**：你没有写类型，编译器自己把它推出来。`var name = "John";` 里的 `name` 就被推断成了字符串（string）。
> - **编译期常量（compile-time constant）**：编译的时候值就定下来、以后永远不变的量。
> - **运行时常量（runtime constant）**：程序运行起来才定下来的只读值。C# 的 `readonly` 只能用在字段上，不能用在局部变量上（局部变量就是函数里面定义的变量）。
> - **类级别的变量 / 全局变量（global variable）**：不属于某一个对象或函数、哪里都能访问的变量。C# 里用 `static` 字段，Rust 里用 `static`。
> - **`usize`**：一种无符号整数，只能是 0 或正数，大小跟着电脑走。
> - **`std::sync::atomic::AtomicUsize`**：一个“原子”的计数器类型（atomic）。几个线程同时改它，也不会改乱。线程是程序里一条独立干活的流水线，可以想成一个工人。

#### C# 的变量关键字

```csharp
// var - 类型推断
var name = "John"; // 推断为 string（字符串）

// const - 编译期常量
const int MaxSize = 100;

// readonly - 运行时常量（只能用在字段上，不能用在局部变量上）
// readonly DateTime createdAt = DateTime.Now;

// static - 类级别的变量
static int instanceCount = 0;
```

#### Rust 的变量关键字

```rust
// let - 变量绑定（类似 C# 的 var）
let name = "John"; // 默认不可变

// let mut - 可变的变量绑定
let mut count = 0; // 可以修改
count += 1;

// const - 编译期常量（类似 C# 的 const）
const MAX_SIZE: usize = 100;

// static - 全局变量（类似 C# 的 static）
static INSTANCE_COUNT: std::sync::atomic::AtomicUsize = 
    std::sync::atomic::AtomicUsize::new(0);
```

### 模式匹配的关键字

> **💡 生活比喻**
> `match` 像快递分拣口。一个包裹（要判断的值）到了，从上往下挨个过“长什么样”的检查：是“1 号件”就送去 A 口，是“2 号件”就送去 B 口。最后那个 `_` 是兜底的“其他所有件”，保证没有包裹被卡在半路。
>
> 对应到程序里：包裹是要判断的值；每一种“样子”叫一个模式（pattern）；箭头 `=>` 右边是对上之后给出的结果；兜底的“其他所有件”就是 `_`。

> **📖 名词解释**
> - **模式匹配（pattern matching）**：拿一个值去和几种“样子”（模式）挨个比，对上哪一种，就走哪一种的做法。
> - **通配符（wildcard）**：写成 `_`，意思是“剩下的全都算我”。
> - **范围模式（range pattern）**：`3..=10` 表示“3 到 10，两头都算”。
> - **解构（destructuring）**：把一个打包好的东西拆开，把里面的几样分别放进几个变量。
> - **元组（tuple）**：把几个值按顺序打包成一份，比如 `(x, y)`。
> - **`switch` 表达式和 `is` 模式**：C# 里做类似事情的两个写法。`value switch { ... }` 按值挑结果；`obj is string str` 是先问“`obj` 是不是字符串”，是的话顺便把它存进 `str`。
> - **`if let` 和 `while let`**：只关心一种样子时的简写。`if let` 是“对上了就做”；`while let` 是“只要还对得上，就一直做下去”。
> - **`let ... else`**：对得上，就把值取出来，接着往下走；对不上，就执行 `else` 里的代码。代码里 `else` 写的是 `return`，也就是对不上时函数直接结束。
> - **穷尽匹配（exhaustive matching）**：`match` 必须把每一种可能的情况都写出来，少一种编译器就报错。不想一种一种写，可以用 `_` 兜底。

#### C# 的模式匹配（C# 8 及以上）

```csharp
// switch 表达式
string result = value switch
{
    1 => "One",
    2 => "Two",
    _ => "Other"
};

// is 模式
if (obj is string str)
{
    Console.WriteLine(str.Length);
}
```

#### Rust 的模式匹配关键字

```rust
// match - 模式匹配（像 C# 的 switch，但强大得多）
let result = match value {
    1 => "One",
    2 => "Two",
    3..=10 => "Between 3 and 10", // 范围模式
    _ => "Other", // 通配符（类似 C# 的 _）
};

// if let - 带条件的模式匹配
if let Some(value) = optional {
    println!("Got value: {}", value);
}

// while let - 带模式匹配的循环
while let Some(item) = iterator.next() {
    println!("Item: {}", item);
}

// let 配上模式 - 解构
let (x, y) = point; // 把元组拆开
let Some(value) = optional else {
    return; // 模式对不上，就提前返回
};
```

### 内存安全的关键字

> **💡 生活比喻**
> 工地上围着一圈安全护栏，这圈护栏就是编译器的安全检查：你写的每一行普通代码，编译器都会替你把一道关。
>
> `unsafe` 是在护栏上开的一扇小门。进了这扇门，编译器不再替你把关，出了问题你自己负责。所以 Rust 那段代码的注释才提醒你：少用！
>
> 对应到程序里：护栏是编译器的检查；小门是 `unsafe` 块。

> **📖 名词解释**
> - **内存（memory）和内存安全（memory safety）**：内存是电脑里程序存放东西的地方。内存安全是说，程序不会去读、去改不属于它的那块地方。
> - **借用检查器（borrow checker）**：编译器里专门检查“借用规矩”的那一部分：谁借了什么、借多久，它都盯着。在 `unsafe` 块里，这部分检查会放开。
> - **指针（pointer）**：一个记着“某个值放在哪儿”的地址。按地址去取那个值，叫**解引用**（dereference），代码里写成 `*ptr`。
> - **原始指针（raw pointer）**：`*const T` 和 `*mut T` 两种，前一种不可变，后一种可变。编译器不替它们把安全关：要按地址取出里面的值（解引用），必须写在 `unsafe` 里。
> - **托管内存（managed memory）**：C# 里由 .NET 运行时统一管理的内存。.NET 运行时是 C# 程序背后的大管家，东西放在哪儿、什么时候清理，都由它管。
> - **`fixed`（固定）**：C# 的关键字，意思是“把这块托管内存按住，不许挪动它”，这样指针才能一直指对地方。

#### C# 的内存关键字

```csharp
// unsafe - 关掉安全检查
unsafe
{
    int* ptr = &variable;
    *ptr = 42;
}

// fixed - 把托管内存固定住，不许挪动
unsafe
{
    fixed (byte* ptr = array)
    {
        // 在这里使用 ptr
    }
}
```

#### Rust 的安全关键字

```rust
// unsafe - 让借用检查器放手（少用！）
unsafe {
    let ptr = &variable as *const i32;
    let value = *ptr; // 解引用原始指针
}

// 原始指针类型（C# 里没有对应的写法 - 通常也用不着）
let ptr: *const i32 = &42;  // 不可变原始指针
let ptr: *mut i32 = &mut 42; // 可变原始指针
```

### C# 里没有的常用 Rust 关键字

> **💡 生活比喻**
> 还记得前面那栋办公楼吗？最后这几样可以这样对上号：
>
> - **`crate::`**：从公司大门开始找。`crate::models::User` 是“本公司 → `models` 部门 → `User`”。
> - **`super::`**：去上一级部门找。`super::utils` 是“上一级部门里的 `utils`”。
> - **`self`**：方法括号里写的 `self`，就是“调用这个方法的那件东西”。方法怎么用它，看写法：`&self` 是借来看，不能改；`&mut self` 是借来改；`self` 是整个拿走，从此归这个方法了。
> - **`Self`**：大写的 `Self` 不是“这一件东西”，而是“这一类东西”，也就是类型本身。
>
> 对应到程序里：`crate` 指当前 crate 的根部，`super` 指上一级模块；`self` 是方法的接收者，`Self` 是正在实现的那个类型。

> **📖 名词解释**
> - **泛型（generics）**：带“空格”的代码模板，用的时候把具体类型填进去。`fn generic_function<T>()` 里的 `T` 就是一个空格。
> - **泛型约束（generic constraint）**：对“能填进空格的类型”提的要求。`where T: Clone + Send + Sync` 的意思是：填进来的 `T` 必须会做 `Clone`、`Send`、`Sync` 这三张能力清单上的事。
> - **`Clone`**：一张能力清单，写着“会复制自己”。
> - **`Send` 和 `Sync`**：两张和多线程有关的清单。`Send` 的意思是“这个东西可以安全地交给别的线程”；`Sync` 的意思是“这个东西可以安全地让几个线程同时共用”。
> - **接收者（receiver）**：你在一个东西身上调用方法，方法里的 `self` 指的就是它。
> - **trait 对象（trait object）和 `dyn`**：`Box<dyn Draw>` 的意思是“一个盒子，里面装着某种会画图的类型”。具体是哪一种先不说，只要求它会做 `Draw` 这张清单上的事。注释把它比作 C# 的 `object`，但它是类型安全的（type-safe）：编译器始终知道，盒子里的东西一定会画图。
> - **路径（path）**：给代码里某样东西写的“地址”，像 `crate::models::User` 这样用 `::` 隔开。

```rust
// where - 泛型约束（比 C# 的 where 更灵活）
fn generic_function<T>() 
where 
    T: Clone + Send + Sync,
{
    // T 必须实现 Clone、Send、Sync 这三个 trait
}

// dyn - 动态 trait 对象（像 C# 的 object，但是类型安全的）
let drawable: Box<dyn Draw> = Box::new(Circle::new());

// Self - 指正在实现它的那个类型（像 C# 的 this，只不过 this 说的是对象，Self 说的是类型）
impl MyStruct {
    fn new() -> Self { // Self 就是 MyStruct
        Self { field: 0 }
    }
}

// self - 方法的接收者
impl MyStruct {
    fn method(&self) { }        // 不可变借用
    fn method_mut(&mut self) { } // 可变借用  
    fn consume(self) { }        // 拿走所有权
}

// crate - 指当前的 crate 根
use crate::models::User; // 从 crate 根开始的绝对路径

// super - 指上一级模块
use super::utils; // 从上一级模块导入
```

`Self` 和 `self` 只差一个大小写，意思完全不同：`Self` 是类型，`self` 是调用方法的那个东西。

### 关键字小结（写给 C# 程序员）

这张表把前面的内容收在一起。每一行是一种用途，四栏从左到右是：用途、C# 的写法、Rust 的写法、两者最要紧的区别。

| 用途 | C# | Rust | 关键区别 |
|---------|----|----|----------------|
| 可见性 | `public`, `private`, `internal` | `pub`, 默认 private | 用 `pub(crate)` 能把可见范围划得更细 |
| 变量 | `var`, `readonly`, `const` | `let`, `let mut`, `const` | 默认不可变 |
| 函数 | `method()` | `fn` | 函数可以独立存在 |
| 类型 | `class`, `struct`, `interface` | `struct`, `enum`, `trait` | 枚举是代数数据类型 |
| 泛型 | `<T> where T : IFoo` | `<T> where T: Foo` | 约束更灵活 |
| 引用 | `ref`, `out`, `in` | `&`, `&mut` | 在编译期做借用检查 |
| 模式 | `switch`, `is` | `match`, `if let` | 必须穷尽所有情况 |

***
