## 变量和可变性（变量能不能改） {#variables-and-mutability}

> **你将学到什么：** 默认不可变的变量、要明确写出来的 `mut`、各种基本数字类型（以及它们和 Python 精度不限的 `int` 有什么不同）、`String` 和 `&str`（初学阶段最难懂的一个概念）、字符串格式化，还有 Rust 里必须写的类型标注。
>
> **难度：** 🟢 入门

先打个比方。

> **💡 生活比喻**
> 把变量想成一个**贴着名字的储物盒**。在 Python 里，所有的盒子都是敞着口的：你随时可以把里面的东西拿出来换掉，先放一个数字，再换成一串文字，也没人拦你。
>
> 在 Rust 里，盒子默认是**封着口**的。你写下 `let count = 0;`，就等于拿出一个盒子，贴上名字 `count`，放进 `0`，再封上口。以后想换掉里面的东西？不行。除非你一开始就写上 `mut`，意思是“这个盒子可以打开”，也就是写成 `let mut count = 0;`。不过就算写了 `mut`，盒子外面还贴着一张“只装数字”的标签：装数字的盒子，不能改装一串文字。
>
> 对应到程序里：盒子上的名字是变量名；封口的盒子是**不可变**变量；写着 `mut` 的是**可变**变量；“只装哪一种东西”的标签，是变量的**类型**。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **变量（variable）**：给一个值起的名字，程序里靠这个名字找到这个值。
> - **声明（declare）**：在代码里正式写出一个变量，比如 `let count = 0;`。
> - **可变 / 不可变（mutable / immutable）**：可变，是它对应的值以后还能换成别的；不可变，是一旦定下来，就不能再改。
> - **类型（type）**：给值贴的“种类标签”，说明它是整数、带小数点的数，还是一串文字。
> - **类型标注（type annotation）**：在代码里亲手写明“这个变量是什么类型”，比如 `let x: i32 = 42;` 里的 `: i32`。
> - **字符串（string）**：一串文字。
> - **格式化（formatting）**：按你要的样子把文字和数字排好再输出，比如只保留两位小数。

### Python 里怎样声明变量
```python
# Python — everything is mutable, dynamically typed
count = 0          # Mutable, type inferred as int
count = 5          # ✅ Works
count = "hello"    # ✅ Works — type can change! (dynamic typing)

# "Constants" are just convention:
MAX_SIZE = 1024    # Nothing prevents MAX_SIZE = 999 later
```

这段 Python 代码的注释，用中文说一下：在 Python 里，一切都是可变的，类型是动态的（dynamically typed）。`count = 0` 这一行，Python 自己推断出它是 `int`（整数）。接着，`count = 5` 可以，`count = "hello"` 也可以——连类型都变了，这就是**动态类型**（dynamic typing）。至于用全大写字母写的“常量”，比如 `MAX_SIZE = 1024`，只是一种大家习惯的写法：没有什么能拦住你以后写 `MAX_SIZE = 999`。

### Rust 里怎样声明变量
```rust
// Rust —— 默认不可变，类型是静态的（statically typed）
let count = 0;           // 不可变，类型被推断为 i32
// count = 5;            // ❌ 编译错误：不能给不可变变量赋值两次
// count = "hello";      // ❌ 编译错误：要的是整数，却发现是 &str

let mut count = 0;       // 明确写成可变
count = 5;               // ✅ 可以
// count = "hello";      // ❌ 类型仍然不能变

const MAX_SIZE: usize = 1024; // 真正的常量 —— 由编译器强制保证
```

和上面的 Python 版本一一对照：同样是 `count`，Python 那边怎么改都行；Rust 这边，没写 `mut` 的 `count` 改不了，写了 `mut` 能改值，但类型还是不能变。`const` 声明的是真正的常量，由编译器强制保证。

> **📖 名词解释**
> - **静态类型（statically typed）**：每个变量的类型在程序运行之前就定下来，以后不变。Python 是动态类型，Rust 是静态类型。
> - **编译器（compiler）和编译错误**：编译器是一个程序，它把你写的代码翻译成电脑能执行的程序。它在翻译时发现的问题，叫编译错误——程序还没跑就报出来了。
> - **编译期 / 运行时**：编译期是“做饭前看菜谱”，程序还没跑，编译器在检查代码；运行时是“真正开火炒菜”，程序正在跑。
> - **常量（constant）**：一旦定下来就不许再改的值。`const` 就是 Rust 里声明常量的写法。

### Python 程序员要换的一种思路

Python 和 Rust 对“变量是什么”的看法不一样，这是从 Python 转过来的人最需要换的一种思路。先打个比方。

> **💡 生活比喻**
> 在 Python 里，变量像一张**贴纸**：`count` 这张贴纸，可以先贴在数字 `0` 上，再撕下来贴到数字 `5` 上，再贴到文字 `"hello"` 上。贴纸只是贴在某个东西上，指着它。
>
> 在 Rust 里，变量像一个**有名字的储物盒**，盒子里的东西归这个盒子**所有**。你不能把盒子上的名字撕下来，贴到别的东西上。
>
> Rust 还有一个特别好用的办法，叫**遮蔽**（shadowing）：用同一个名字，再声明一个新变量。就像又拿来一个新盒子，贴上一模一样的名字，摆在旧盒子前面，把旧盒子完全挡住。从这一刻起，你喊这个名字，找到的都是新盒子；旧盒子再也找不到了。

```rust
// Python：变量是指向对象的标签
// Rust：变量是有名字的存储位置，里面的值归它所有（OWN）

// 变量遮蔽 —— Rust 独有的特点，非常有用
let input = "42";              // &str
let input = input.parse::<i32>().unwrap();  // 现在是 i32 了 —— 新变量，名字相同
let input = input * 2;         // 现在是 84 —— 又一个新变量

// 在 Python 里，你只是重新赋值，原来的类型就丢了：
# input = "42"
# input = int(input)   # Same name, different type — Python allows this too
# But in Rust, each `let` creates a genuinely new binding. The old one is gone.
```

代码块最后三行是以 `#` 开头的 Python 对照写法，用中文说一下：在 Python 里，你只是给 `input` 重新赋值，原来的类型就丢了——`input = "42"`，再 `input = int(input)`，同样的名字、不同的类型，Python 也允许这样写。而在 Rust 里，每一个 `let` 都是真的新建了一个**绑定**（binding），旧的那个就没了。

所以上面的 Rust 代码里，三个 `input` 其实是三个不同的变量，只是名字相同：第一个装着文字 `"42"`，第二个装着整数 `42`，第三个装着整数 `84`。

> **📖 名词解释**
> - **遮蔽（shadowing）**：用同一个名字声明一个新变量，新变量把旧变量挡住，让旧变量再也用不到。
> - **绑定（binding）**：把一个名字和一个值连在一起。“新建了一个绑定”，就是“有了一个新的变量”。
> - **`.parse::<i32>()` 和 `.unwrap()`**：`.parse::<i32>()` 把一段文字转成 `i32` 整数；`.unwrap()` 把转换的结果取出来，如果转换失败了，程序会报错停下。

### 实际例子：计数器

计数器就是一个小盒子，里面记着一个数，每叫它“加一”一次，这个数就多 1。先看 Python 怎么写，再看 Rust 怎么写。

```python
# Python version
class Counter:
    def __init__(self):
        self.value = 0
    
    def increment(self):
        self.value += 1
    
    def get_value(self):
        return self.value

c = Counter()
c.increment()
print(c.get_value())  # 1
```

Python 版本的代码和注释说的是：定义一个 `Counter` 类，里面的 `value` 一开始是 `0`；`increment()` 方法把 `value` 加 1；`get_value()` 方法把 `value` 返回出来。程序里调用一次 `increment()` 以后打印，结果是 `1`。

> **💡 生活比喻**
> 方法第一行括号里写的 `&self` 和 `&mut self`，像贴在工具上的标签。贴着 `&self`（“只读”）的，只能看，不许动里面的东西；贴着 `&mut self`（“要改”）的，才可以动里面的东西。而且，想用“要改”的那件工具，计数器本身得是能改的，也就是声明时要写 `mut`。
>
> 对应到程序里：`&self` 是只读借用，`&mut self` 是可写借用。“借用”就是向主人借来用一用。

```rust
// Rust 版本
struct Counter {
    value: i64,
}

impl Counter {
    fn new() -> Self {
        Counter { value: 0 }
    }

    fn increment(&mut self) {     // &mut self = 我会修改它
        self.value += 1;
    }

    fn get_value(&self) -> i64 {  // &self = 我只读它
        self.value
    }
}

fn main() {
    let mut c = Counter::new();   // 必须写 `mut` 才能调用 increment()
    c.increment();
    println!("{}", c.get_value()); // 1
}
```

> **关键区别**：在 Rust 里，方法签名里的 `&mut self` 告诉你（也告诉编译器）`increment` 会修改这个计数器。在 Python 里，任何方法都可以改任何东西——你只能去读代码才知道它到底改没改。

> **📖 名词解释**
> - **`struct`**：自己定义的一种数据类型。这里的 `Counter` 里只有一个**字段**（field，就是它里面装的一项数据）`value`，类型是 `i64`。
> - **`impl`**：给一个类型挂上方法，相当于在 Python 的 `class` 里面写 `def`。
> - **`Self`**：指“当前这个类型自己”，这里就是 `Counter`。
> - **方法签名（method signature）**：方法定义的第一行，写着方法名、括号里的参数，还有 `->` 后面的返回类型。
> - **借用（borrow）**：向主人借来用一用。`&self` 表示“我只借来看看，不改”；`&mut self` 表示“我借来是要改的”。

***

## 基本类型对比 {#primitive-types-comparison}

先打个比方。

> **💡 生活比喻**
> Python 的 `int` 像一只**能一直吹大的气球**：数有多大，它就吹多大。Rust 的整数像一排**大小固定的盒子**：`i8`、`i16`、`i32`、`i64`、`i128`，号数越大的盒子越大。用盒子之前，你得先想好要多大的；装不下就叫**溢出**（overflow）。
>
> 对应到程序里：气球是 Python 的 `int`（精度不限）；盒子是 Rust 的整数类型（大小固定）；盒子上的号数，是它占的位数。

```mermaid
flowchart LR
    subgraph Python ["Python 的类型"]
        PI["int<br/>（精度不限）"]
        PF["float<br/>（只有 64 位）"]
        PB["bool"]
        PS["str<br/>（Unicode）"]
    end
    subgraph Rust ["Rust 的类型"]
        RI["i8 / i16 / i32 / i64 / i128<br/>u8 / u16 / u32 / u64 / u128"]
        RF["f32 / f64"]
        RB["bool"]
        RS["String / &str"]
    end
    PI -->|"大小固定"| RI
    PF -->|"自己选精度"| RF
    PB -->|"一样"| RB
    PS -->|"拥有还是借用"| RS
    style Python fill:#ffeeba
    style Rust fill:#d4edda
```

这是一张流程图（flowchart），从左往右看：两个大方框，左边是 Python 的类型，右边是 Rust 的类型。中间的箭头把两边的类型一一对上，箭头上的字写的是对应时的要点：

- Python 的 `int` 对应 Rust 的一整排整数类型，要点是“大小固定”。
- Python 的 `float` 对应 `f32` / `f64`，要点是“自己选精度”。
- `bool` 对 `bool`，两边一样。
- Python 的 `str` 对应 `String` / `&str`，要点是“拥有还是借用”（后面细讲）。

> **📖 名词解释**
> - **基本类型（primitive type）**：Rust 自带的、最基础的几种类型，比如整数、浮点数、布尔值。
> - **整数类型 `i8`、`i16`、`i32`、`i64`、`i128`、`u8`、`u16`、`u32`、`u64`、`u128`**：开头的 `i` 表示**有符号**（signed，能表示负数），`u` 表示**无符号**（unsigned，不含负数）；后面的数字是它占的**位数**（bit，二进制位）。位数越多，能装下的数越大。
> - **浮点数（float）**：带小数点的数，比如 `3.14`。`f32` 占 32 位，`f64` 占 64 位。
> - **`bool`**：布尔值，只有“真”（`true`）和“假”（`false`）两种。
> - **精度（precision）**：一个数能表示到多大、多细。“精度不限”（arbitrary precision）是说 Python 的 `int` 想多大就多大，没有上限。
> - **溢出（overflow）**：数太大，超出了这种大小固定的类型能装下的范围。
> - **Unicode**：一套给全世界的文字和符号编号的标准，汉字、表情都在里面。

### 数字类型

| Python | Rust | 说明 |
|--------|------|------|
| `int`（精度不限） | `i8`、`i16`、`i32`、`i64`、`i128`、`isize` | Rust 的整数大小是固定的 |
| `int`（无符号数：没有单独的类型） | `u8`、`u16`、`u32`、`u64`、`u128`、`usize` | 有明确的无符号类型 |
| `float`（64 位，IEEE 754 标准） | `f32`、`f64` | Python 只有 64 位的浮点数 |
| `bool` | `bool` | 概念一样 |
| `complex` | 没有内置的（用 `num` 这个 crate） | 在系统编程里很少用到 |

表里的 `isize`、`usize` 两种类型，下面有一节专门讲。`complex` 是 Python 里表示复数的类型；IEEE 754 是表示浮点数的一种通用标准；`crate` 是 Rust 的“包”，`num` 是其中一个第三方的包，要用得自己加到项目里。

```python
# Python — one integer type, arbitrary precision
x = 42                     # int — can grow to any size
big = 2 ** 1000            # Still works — thousands of digits
y = 3.14                   # float — always 64-bit
```

Python 这边的注释说的是：Python 只有一种整数类型，精度不限。`x = 42` 是 `int`，可以大到任意大小；`big = 2 ** 1000` 照样能算，这是一个有几千位的数；`y = 3.14` 是 `float`，永远是 64 位。

```rust
// Rust —— 大小要明确写出来，溢出是编译期或运行时的错误
let x: i32 = 42;           // 32 位有符号整数
let y: f64 = 3.14;         // 64 位浮点数（相当于 Python 的 float）
let big: i128 = 2_i128.pow(100); // 最大就是 128 位 —— 没有精度不限的整数
// 想要精度不限的整数：用 `num-bigint` 这个 crate

// 可以加下划线方便认读（和 Python 的 1_000_000 一样）：
let million = 1_000_000;   // 写法和 Python 一样！

// 类型后缀的写法：
let a = 42u8;              // u8
let b = 3.14f32;           // f32
```

Rust 这边示范了写类型的几种办法：在变量名后面用冒号写明类型（`let x: i32 = 42;`）；或者把类型直接写在数字后面，叫类型后缀（type suffix，比如 `42u8`、`3.14f32`）；什么都不写的时候，编译器会自己推断（见下面的“类型推断”）。想在 Rust 里用精度不限的整数，要另外请一个帮手：`num-bigint` 这个包（crate）。

### 表示大小的类型（很重要！）

```rust
// usize 和 isize —— 和指针一样大的整数，用来做下标
let length: usize = vec![1, 2, 3].len();  // .len() 返回 usize
let index: usize = 0;                     // 数组的下标永远是 usize

// 在 Python 里，len() 返回 int，下标也是 int —— 没有这种区分。
// 在 Rust 里，i32 和 usize 混着用，必须显式转换：
let i: i32 = 5;
// let item = vec[i];    // ❌ 错误：要的是 usize，却发现是 i32
let item = vec[i as usize]; // ✅ 显式转换
```

为什么要单独讲这两种类型？因为在 Rust 里，“长度”和“下标”用的都是 `usize`，而平时随手写的 `5`、`42` 这样的整数默认是 `i32`。拿一个 `i32` 当下标去用，编译器不放行，你得亲手写 `as usize` 转一下。

> **📖 名词解释**
> - **指针（pointer）**：记着“某个数据放在内存里哪个位置”的一个地址。说 `usize` 和指针一样大，意思是它的大小跟运行程序的电脑有关：常见的电脑上，它是 64 位。
> - **下标（index）**：序号，表示“第几个”。`vec[0]` 就是取第 0 个元素。
> - **显式转换（explicit conversion）**：亲手写出 `as usize` 这样的转换，让编译器把数字从一种类型换成另一种。不写，编译器不会替你换。

### 类型推断

```rust
// Rust 会推断类型，但类型是固定（FIXED）的 —— 不是动态的
let x = 42;          // 编译器推断为 i32（默认的整数类型）
let y = 3.14;        // 编译器推断为 f64（默认的浮点数类型）
let s = "hello";     // 编译器推断为 &str（字符串切片）
let v = vec![1, 2];  // 编译器推断为 Vec<i32>

// 你随时都可以明确写出来：
let x: i64 = 42;
let y: f32 = 3.14;

// 和 Python 不同：推断之后，类型永远（NEVER）不能再变：
let x = 42;
// x = "hello";      // ❌ 错误：要的是整数，却发现是 &str
```

> **💡 生活比喻**
> 编译器像一位帮你填表格的人：你写下 `42`，它就知道这一格该填“整数”；写下 `"hello"`，它就知道该填“文字”。可它一旦填上，就像用**钢笔**写的，定了就不再改。Python 则像用**铅笔**写：同一个名字，先写整数，擦掉再写文字，都行。
>
> 对应到程序里：帮你填表的是编译器；填上去的内容是类型；“钢笔写的，定了不改”，就是类型一旦推断出来就固定了。

> **📖 名词解释**
> - **类型推断（type inference）**：你没写类型，编译器根据你给的值自己判断出类型。它只是帮你把类型“猜”出来，不是让类型可以变。
> - **`vec!` 和 `Vec<T>`**：`Vec` 是 Rust 里能变长的列表（像 Python 的 `list`），`vec![1, 2]` 是造一个列表的写法，`Vec<i32>` 表示“装着 `i32` 的列表”。
> - **字符串切片（string slice）**：`&str`，一段文字的“只读窗口”，后面细讲。

***

## 字符串类型：`String` 和 `&str` {#string-types-string-vs-str}

对 Python 程序员来说，这是最让人吃惊的地方之一。Python 只有一种字符串类型，Rust 却有**两种**主要的字符串类型。

先打个比方。

> **💡 生活比喻**
> `String` 像一本**你自己买的笔记本**：它归你所有，你可以往上添字、接着写，页数不够了还能再续。
> `&str` 像**借来看的一页书**：这页书是别人的，你只能看，不能在上面写字。它只是一个“窗口”，让你看到一段已经写好的文字。
>
> 对应到程序里：你的笔记本是 `String`，你**拥有**这段文字，可以修改它；借来的那页书是 `&str`，你是**借用**一段文字，只能读。

### Python 里怎样处理字符串
```python
# Python — one string type, immutable, reference counted
name = "Alice"          # str — immutable, heap allocated
greeting = f"Hello, {name}!"  # f-string formatting
chars = list(name)      # Convert to list of characters
upper = name.upper()    # Returns new string (immutable)
```

Python 这边的注释说的是：Python 只有一种字符串类型 `str`，它不可变，用引用计数来管理。`name = "Alice"`：一个 `str`，不可变，放在堆上。`greeting = f"Hello, {name}!"`：用 f-string 做格式化。`chars = list(name)`：把字符串拆成一个字符的列表。`upper = name.upper()`：返回一个新字符串（因为原来那个改不了）。

> **📖 名词解释**
> - **堆（heap）**：放数据的“仓库”，空间大，但要登记、找起来慢一点。和它相对的是**栈（stack）**：手边的文具盒，拿取快、空间小、用完即收。
> - **引用计数（reference counting）**：几个名字共用一份数据时，上面记着“现在有几人在用”，最后一个不用的人负责把它收走。
> - **f-string**：Python 里以 `f` 开头的字符串，花括号 `{}` 里可以直接写变量，运行时把变量的值填进去。

### Rust 的字符串类型
```rust
// Rust 有两种字符串类型：

// 1. &str（字符串切片）—— 借来的，不可变，像是看一段文字数据的一个“窗口”
let name: &str = "Alice";           // 指向编译好的程序文件里的文字数据
                                     // 最接近 Python 的 str，但它是一个引用（REFERENCE）

// 2. String（自己拥有的字符串）—— 放在堆上，可以变长，归你所有
let mut greeting = String::from("Hello, ");  // 归你所有，可以修改
greeting.push_str(name);
greeting.push('!');
// greeting 现在是 "Hello, Alice!"
```

这段代码的意思是：先有一个 `&str` 变量 `name`，它只是指着程序里现成的文字 `"Alice"`。再用 `String::from` 造出一个 `String` 变量 `greeting`，然后用 `push_str` 把 `name` 接到它的后面，再用 `push` 接上一个字符 `!`。最后 `greeting` 的内容变成了 `"Hello, Alice!"`——`String` 能这样改，`&str` 不能。

> **📖 名词解释**
> - **引用（reference）**：指向某个数据的“指路标记”，前面加 `&` 就表示引用。
> - **拥有 / 借用（own / borrow）**：拥有，是这段数据归你，你可以改它；借用，是向主人借来用一用，只读的借用不能改。
> - **`String::from`、`push_str`、`push`**：`String::from("...")` 用一段文字造出一个 `String`；`push_str` 往 `String` 的末尾接上一段文字；`push` 往末尾接上一个字符（字符要用单引号写，比如 `'!'`）。

### 该用哪一种？

```rust
// 可以这样想：
// &str  = “我在看一段别人拥有的文字”      （只读的窗口）
// String = “这段文字归我所有，我可以改它”      （归你所有的数据）

// 函数的参数：优先用 &str（两种类型都能收）
fn greet(name: &str) -> String {          // &str 和 &String 都能收
    format!("Hello, {}!", name)           // format! 会新建一个 String
}

let s1 = "world";                         // &str 字面量
let s2 = String::from("Rust");            // String

greet(s1);      // ✅ &str 直接就能用
greet(&s2);     // ✅ &String 会自动转换成 &str（Deref coercion，解引用强制转换）
```

这段代码想说的是：函数的参数写成 `&str` 最省心。传进来的不管是 `&str`（`s1`）还是 `String`（`s2`），都能用；传 `String` 的时候要在前面加 `&`，编译器会自动把它当成 `&str`。

> **📖 名词解释**
> - **函数参数（function parameter）**：函数名后面括号里列出来的东西，调用函数时要把值传给它。
> - **字符串字面量（string literal）**：代码里直接写在双引号里的文字，比如 `"world"`。它的类型自动就是 `&str`。
> - **`format!`**：按你给的样式拼出一个新字符串的写法，拼出来的结果是一个 `String`。
> - **解引用强制转换（Deref coercion）**：编译器自动做的一步小转换。在需要 `&str` 的地方，你写 `&String`，它替你转成 `&str`。

### 实际例子

```python
# Python string operations
name = "alice"
upper = name.upper()               # "ALICE"
contains = "lic" in name           # True
parts = "a,b,c".split(",")         # ["a", "b", "c"]
joined = "-".join(["a", "b", "c"]) # "a-b-c"
stripped = "  hello  ".strip()     # "hello"
replaced = name.replace("a", "A") # "Alice"
```

Python 这边做了六个字符串操作：`name.upper()` 把 `"alice"` 变成大写的 `"ALICE"`；`"lic" in name` 检查 `name` 里有没有 `"lic"`，结果是 `True`；`"a,b,c".split(",")` 按逗号切开，得到列表 `["a", "b", "c"]`；`"-".join(["a", "b", "c"])` 用横线连起来，得到 `"a-b-c"`；`"  hello  ".strip()` 去掉两头的空格，得到 `"hello"`；`name.replace("a", "A")` 把 `a` 换成 `A`，得到 `"Alice"`。

```rust
// Rust 里对应的写法
let name = "alice";
let upper = name.to_uppercase();           // String —— 新分配了一块内存
let contains = name.contains("lic");       // bool
let parts: Vec<&str> = "a,b,c".split(',').collect();  // Vec<&str>
let joined = ["a", "b", "c"].join("-");    // String
let stripped = "  hello  ".trim();         // &str —— 不用分配内存！
let replaced = name.replace("a", "A");     // String

// 关键认识：有的操作返回 &str（不用分配内存），有的操作返回 String。
// .trim() 返回的是原字符串的一个切片 —— 高效！
// .to_uppercase() 必须新建一个 String —— 要分配内存。
```

这一段最值得记住的，是每个操作**返回的是什么类型**：`trim()` 返回 `&str`，它不另造一份新的，只是指着原来那段文字的一部分，所以不用分配内存，很高效；`to_uppercase()` 要把字母换成大写，必须新建一个 `String`，所以要分配内存。

> **📖 名词解释**
> - **分配内存（allocation）**：向电脑申请一块新的内存来放数据，相当于去仓库登记一个新的位置。
> - **`Vec<&str>`**：一个列表，里面每个元素都是一段借来的文字（`&str`）。`.collect()` 的意思是“把切出来的一小块一小块收集起来，装进一个列表”。

### 给 Python 程序员：可以这样想

```text
Python str     ≈ Rust &str     (you usually read strings)
Python str     ≈ Rust String   (when you need to own/modify)

Rule of thumb:
- Function parameters → use &str (most flexible)
- Struct fields       → use String (struct owns its data)
- Return values       → use String (caller needs to own it)
- String literals     → automatically &str
```

这个框里是一份用英文写的对照，用中文说一遍：

- Python 的 `str` ≈ Rust 的 `&str`：大多数时候你只是读字符串。
- Python 的 `str` ≈ Rust 的 `String`：当你需要拥有它、修改它的时候。
- 经验法则：
    - 函数参数 → 用 `&str`（最灵活）
    - 结构体的字段 → 用 `String`（结构体拥有自己的数据）
    - 返回值 → 用 `String`（调用的人需要拥有它）
    - 字符串字面量 → 自动就是 `&str`

这里的 `≈` 是“大致相当于”的意思；“结构体”就是用 `struct` 定义的那种自己造的类型。

***

## 打印和字符串格式化

### 基本输出
```python
# Python
print("Hello, World!")
print("Name:", name, "Age:", age)    # Space-separated
print(f"Name: {name}, Age: {age}")   # f-string
```

Python 这边：`print("Hello, World!")` 打印一行；`print("Name:", name, "Age:", age)` 把几项用空格隔开打印；`print(f"Name: {name}, Age: {age}")` 用的是 f-string。

```rust
// Rust
println!("Hello, World!");
println!("Name: {} Age: {}", name, age);    // 按先后位置填写的 {}
println!("Name: {name}, Age: {age}");       // 直接写变量名（Rust 1.58+，和 f-string 很像！）
```

Rust 这边也有两种写法：一种是在文字里写 `{}` 当空位，把变量按先后顺序写在后面；另一种是直接在花括号里写变量名（`{name}`），要 Rust 1.58 或更新的版本才支持，和 Python 的 f-string 很像。

> **📖 名词解释**
> - **`println!`**：打印一行文字的写法。名字后面跟着的 `!` 表示它是一个**宏（macro）**——会写代码的代码，像印章：编译之前替你盖出一模一样的一段代码。

### 格式说明符
```python
# Python formatting
print(f"{3.14159:.2f}")          # "3.14" — 2 decimal places
print(f"{42:05d}")               # "00042" — zero-padded
print(f"{255:#x}")               # "0xff" — hex
print(f"{42:>10}")               # "        42" — right-aligned
print(f"{'left':<10}|")          # "left      |" — left-aligned
```

Python 这边五行分别在示范：`{3.14159:.2f}` 保留两位小数，得到 `"3.14"`；`{42:05d}` 前面补 0，补满 5 位，得到 `"00042"`；`{255:#x}` 输出十六进制，得到 `"0xff"`；`{42:>10}` 靠右对齐，占 10 格；`{'left':<10}|` 靠左对齐，占 10 格，后面接一个 `|`。

```rust
// Rust 的格式化（和 Python 非常像！）
println!("{:.2}", 3.14159);         // "3.14" —— 保留 2 位小数
println!("{:05}", 42);              // "00042" —— 前面补 0
println!("{:#x}", 255);             // "0xff" —— 十六进制
println!("{:>10}", 42);             // "        42" —— 靠右对齐
println!("{:<10}|", "left");        // "left      |" —— 靠左对齐
```

两边的写法几乎一样，只是 Rust 把 `42`、`255` 这些值写在后面，花括号里只留“排版指令”。

> **📖 名词解释**
> - **格式说明符（format specifier）**：写在花括号里冒号后面的那一小段“排版指令”：`.2` 表示保留两位小数，`05` 表示补 0 补满 5 位，`#x` 表示十六进制，`>` 靠右、`<` 靠左，后面的数字 `10` 是占几格。
> - **十六进制（hex）**：一种逢 16 进一的计数写法，数字用到 0 到 9 和 a 到 f，前面的 `0x` 是它的记号。

### 调试打印
```python
# Python — repr() and pprint
print(repr([1, 2, 3]))             # "[1, 2, 3]"
from pprint import pprint
pprint({"key": [1, 2, 3]})         # Pretty-printed
```

Python 这边用的是 `repr()` 和 `pprint`：`print(repr([1, 2, 3]))` 打印出 `"[1, 2, 3]"`；`from pprint import pprint` 引入 `pprint` 这个函数，`pprint({"key": [1, 2, 3]})` 打印出排版好看的结果。

```rust
// Rust —— {:?} 和 {:#?}
println!("{:?}", vec![1, 2, 3]);       // "[1, 2, 3]" —— Debug 格式
println!("{:#?}", vec![1, 2, 3]);      // 排版好看的 Debug 格式

// 想让你自己的类型也能打印，就派生 Debug：
#[derive(Debug)]
struct Point { x: f64, y: f64 }

let p = Point { x: 1.0, y: 2.0 };
println!("{:?}", p);                   // "Point { x: 1.0, y: 2.0 }"
println!("{p:?}");                     // 一样，只是用了直接写变量名的写法
```

Rust 用 `{:?}` 来做调试打印：多出来的那个问号 `?` 表示“用 Debug 格式显示”；`{:#?}` 多一个 `#`，打印出来的结果带换行和缩进，更好读。你自己定义的类型（比如这里的 `Point`）要先在前面写一行 `#[derive(Debug)]`，才能用 `{:?}` 打印。

> **📖 名词解释**
> - **调试（debug）**：排查程序里的问题。
> - **Debug 格式**：给程序员排查问题时看的显示格式，会把数据的结构细节也打印出来，比如 `Point { x: 1.0, y: 2.0 }`。它和平时给人看的 **Display 格式**（也就是 `{}` 对应的显示方式）不一样。
> - **派生（derive）**：让编译器自动帮你写好一段固定套路的代码。`#[derive(Debug)]` 的意思是“请编译器自动给 `Point` 写好 Debug 打印的能力”。

### 速查表

| Python | Rust | 说明 |
|--------|------|-------|
| `print(x)` | `println!("{}", x)` 或 `println!("{x}")` | Display 格式 |
| `print(repr(x))` | `println!("{:?}", x)` | Debug 格式 |
| `f"Hello {name}"` | `format!("Hello {name}")` | 返回 `String` |
| `print(x, end="")` | `print!("{x}")` | 不换行（`print!` 和 `println!` 的区别） |
| `print(x, file=sys.stderr)` | `eprintln!("{x}")` | 打印到 stderr |
| `sys.stdout.write(s)` | `print!("{s}")` | 不换行 |

> **📖 名词解释**
> - **`print!` 和 `println!`**：两个都是打印，区别只在于 `println!` 打完会换行，`print!` 不换行（名字里的 `ln` 就是 line，“一行”的意思）。
> - **`eprintln!`**：往 stderr 打印一行文字的写法。
> - **stdout 和 stderr**：程序输出的两条通道。stdout 是标准输出（standard output），程序平时打印的东西走这里；stderr 是标准错误输出（standard error），专门用来报错和告警。

***

## 类型标注：可写可不写，还是必须写

先打个比方。

> **💡 生活比喻**
> Python 的类型提示，像贴在盒子上的**便签**：“这里应该装糖。”它只是提醒，没人检查。你照样往里倒盐，等到做菜尝出味道不对（程序运行时出了错）才发现。
>
> Rust 的类型声明，像进门时的**安检**：你说这个盒子装整数，编译器在程序还没跑的时候就一件一件核对，类型对不上就不放行（编译不过）。
>
> 对应到程序里：便签是 Python 的类型提示（type hint）；安检是 Rust 的编译器；“尝出味道不对”是到运行时才报错。

### Python 的类型提示（可写可不写，没人强制）
```python
# Python — type hints are documentation, not enforcement
def add(a: int, b: int) -> int:
    return a + b

add(1, 2)         # ✅
add("a", "b")     # ✅ Python doesn't care — returns "ab"
add(1, "2")       # ✅ Until it crashes at runtime: TypeError

# Union types, Optional
def find(key: str) -> int | None:
    ...

# Generic types
def first(items: list[int]) -> int | None:
    return items[0] if items else None

# Type aliases
UserId = int
Mapping = dict[str, list[int]]
```

Python 这边的注释和代码说的是：类型提示只是文档，不是强制。`def add(a: int, b: int) -> int:` 明明写着“接收两个整数、返回一个整数”，可 `add(1, 2)` 能跑，`add("a", "b")` 也能跑——Python 不管，它返回 `"ab"`；连 `add(1, "2")` 都不拦，要等到运行时崩掉才报 `TypeError`。下面还有三种写法：联合类型（Union types）和 Optional（表示“也可能没有值”），比如 `find` 返回 `int | None`，意思是“要么是一个 `int`，要么是 `None`”；泛型（generic types），比如 `items: list[int]` 表示“装着 `int` 的列表”；类型别名（type aliases），比如 `UserId = int`，就是给 `int` 另起一个名字。

### Rust 的类型声明（必须写，编译器强制检查）
```rust
// Rust —— 类型是强制检查的。永远如此。没有例外。
fn add(a: i32, b: i32) -> i32 {
    a + b
}

add(1, 2);         // ✅
// add("a", "b");  // ❌ 编译错误：要的是 i32，却发现是 &str

// 可能“没有值”的结果，用 Option<T> 来表示
fn find(key: &str) -> Option<i32> {
    // 返回 Some(value) 或 None
    Some(42)
}

// 泛型
fn first(items: &[i32]) -> Option<i32> {
    items.first().copied()
}

// 类型别名
type UserId = i64;
type Mapping = HashMap<String, Vec<i32>>;
```

和 Python 那段对照着看：Rust 版本的 `add` 同样写着“接收 `i32`、返回 `i32`”，区别是 `add("a", "b")` 根本过不了编译。“可能没有值”这件事，Python 用 `int | None`，Rust 用 `Option<i32>`：有值的时候是 `Some(值)`，没有值的时候是 `None`。类型别名的写法是 `type UserId = i64;`。

> **关键洞察**：在 Python 里，类型提示能帮到你的 IDE 和 mypy，但不影响运行时。
> 在 Rust 里，类型**就是**程序——编译器靠类型来保证内存安全、防止数据竞争、消除空指针错误。
>
> 📌 **另请参阅：** [第 6 章 — 枚举与模式匹配](ch06-enums-and-pattern-matching.md)讲的是 Rust 的类型系统怎样代替 Python 的 `Union` 类型和 `isinstance()` 检查。

> **📖 名词解释**
> - **类型提示（type hint）**：Python 里写在参数和返回值旁边的类型说明，比如 `a: int`、`-> int`。
> - **IDE**：写代码用的软件，比如 VS Code，能提示、补全代码。**mypy**：Python 的一个类型检查工具，专门检查类型提示写得对不对。这两个工具都只在“写代码”和“检查”的阶段帮忙，程序真正跑起来以后不起作用。
> - **类型系统（type system）**：关于类型的一整套规矩，加上替你检查这些规矩的机制。
> - **`Option`**：盒子里可能有东西，也可能没有。`Some` 是有，`None` 是没有。`Option<i32>` 就是“要么有一个 `i32`，要么什么都没有”。
> - **泛型（generic）**：带“空格”的代码模板，用的时候把具体类型填进去。
> - **类型别名（type alias）**：给一个类型另起一个名字。写了 `type UserId = i64;`，`UserId` 就是 `i64`。
> - **`Union` 和 `isinstance()`**：Python 里表示“可以是这几种类型之一”的写法，以及“判断一个值是不是某种类型”的函数。
> - **内存安全（memory safety）**：程序不会去读、去改不属于自己的内存。
> - **数据竞争（data race）**：几条流水线同时读写同一份数据，先后顺序说不准，结果就不可靠。
> - **空指针错误（null pointer error）**：程序拿着一个“其实什么都没有”的值去用，结果崩溃。

---

## 练习

<details>
<summary><strong>🏋️ 练习：温度转换器</strong>（点击展开）</summary>

**挑战**：写一个函数 `celsius_to_fahrenheit(c: f64) -> f64`，再写一个函数 `classify(temp_f: f64) -> &'static str`，让它按几个温度门槛返回 "cold"（冷）、"mild"（温和）或 "hot"（热）。把 0、20、35 摄氏度对应的结果打印出来。要用上字符串格式化。

<details>
<summary>🔑 参考答案</summary>

```rust
fn celsius_to_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

fn classify(temp_f: f64) -> &'static str {
    if temp_f < 50.0 { "cold" }
    else if temp_f < 77.0 { "mild" }
    else { "hot" }
}

fn main() {
    for c in [0.0, 20.0, 35.0] {
        let f = celsius_to_fahrenheit(c);
        println!("{c:.1}°C = {f:.1}°F — {}", classify(f));
    }
}
```

**关键要点**：Rust 要求你明确写出 `f64`（整数不会自动变成浮点数）、`for` 直接遍历数组（不需要 `range()`），而且 `if/else` 代码块是表达式。

参考答案里有三处值得看一眼：

- `classify` 的最后没有 `return`，也没有分号：`if` / `else if` / `else` 三段各自是一个字符串，整个 `if/else` 算出来的那个字符串，就是这个函数返回的值。这就是“`if/else` 是表达式”的意思。
- 返回类型里的 `&'static str` 是一段文字，`'static` 表示这段文字在程序运行的整个期间都在，不会消失。
- `println!("{c:.1}°C = {f:.1}°F — {}", classify(f));` 用了格式说明符 `.1`：保留一位小数。

> **📖 名词解释**
> - **表达式（expression）**：会“算出一个值”的一段代码。在 Rust 里，`if/else` 整体也是一个表达式，所以它的结果可以直接当函数的返回值。
> - **`&'static str`**：字符串切片 `&str` 的一种。`'static` 是生命周期标记，表示这段文字在程序运行的整个期间都在，不会消失。
> - **摄氏度（°C）和华氏度（°F）**：两种量温度的单位。

</details>
</details>

***
