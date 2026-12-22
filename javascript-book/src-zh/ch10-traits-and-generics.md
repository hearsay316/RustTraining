## trait 和泛型

> **你将学到什么：** Rust 的 trait 和 TypeScript 的接口有什么异同；怎样定义 trait、实现 trait；怎样用 `impl Trait` 或 `<T: Trait>` 表示“任何会做某件事的类型”；怎样写泛型的结构体；什么时候该用 `Box<dyn Trait>`。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **TypeScript**：给 JavaScript 加上“类型标注”的一种写法。它多了一步编译检查，能在程序运行之前发现很多错误。
> - **接口（interface）**：TypeScript 里给一种“形状”起的名字，比如“有 `summarize` 方法的对象”。形状相同的东西就算符合接口。
> - **trait**：能力清单。上面列着“会做哪些事”。一个类型实现了某个 trait，就说明它会做清单上的事。
> - **实现（implement，简写 impl）**：为一个类型把清单上的事情真正做出来。
> - **方法签名（signature）**：一个方法的名字、参数和返回类型，比如 `summarize(&self) -> String`。trait 这个清单上列的就是方法签名。
> - **泛型**：带“空格”的代码模板，用的时候把具体类型填进去。
> - **类型参数（type parameter）**：空格的名字，写在尖括号里，比如 `T`。调用的时候再把它换成具体类型。
> - **约束（constraint）**：对空格里能填什么类型的限制，比如“必须会比较大小的类型”。
> - **`impl Trait`**：写在参数或返回值位置的一种简写。写在参数位置，意思是“任何实现了这个 trait 的类型都收”；写在返回值位置，意思是“返回某一种实现了这个 trait 的类型，但不写它的名字”。
> - **单态化（monomorphisation）**：编译的时候，编译器为每一种填进来的具体类型各抄一份专用代码。
> - **编译期 / 运行时**：编译期像做饭前看菜谱——程序还没跑，编译器在检查你的代码；运行时像真正开火炒菜——程序正在跑。第 3 章讲过。
> - **引用（reference）和借用（borrow）**：借用就是不动所有权，只是向主人借来用一用；引用是借的时候拿到的那张“指路牌”，写着东西在哪里。`&article` 就是“把 `article` 借出去”。第 7 章讲过。
> - **`Box`**：一个信封。什么大小的东西都能装进去，拿着信封的人不用知道里面装的是什么、有多大。第 9 章讲过。
> - **trait 对象（`dyn Trait`）**：一个“只知道它会做清单上的事、不知道它具体是哪个类型”的值，具体是哪个类型要到程序运行时才确定。

如果你会 TypeScript，你就已经知道“一个值有某些方法”这个说法。Rust 用 **trait** 表达同样的意思，区别在于检查得有多严，以及程序运行时发生了什么。

先打个比方。

> **💡 生活比喻**
> TypeScript 的接口像一张“岗位要求”，上面写着“会做总结汇报”。只要应聘者真的会做，就默认他符合要求，不用谁来盖章。Rust 的 trait 也是一张岗位要求（一张能力清单），但要正式得多：必须有一份签字的声明，写着“`Article` 这个类型，会做 `Summary` 清单上的事”。
>
> 对应到程序里：岗位要求是 trait 或接口，上面的“会做总结汇报”是 `summarize` 方法；应聘者是类型，这里是 `Article`；签字的声明就是 `impl Summary for Article`。

### TypeScript 的做法：接口和“按形状匹配”

TypeScript 用接口给一种形状起名字，任何有这种形状的对象都算数——没有人需要声明它属于这个接口。

```ts
// TypeScript —— 接口给一种“形状”起名字；任何有这种形状的对象都算数
interface Summarizable {
  summarize(): string;
}

const article: Summarizable = {
  title: "Ownership in five minutes",
  summarize() {
    return `Article: ${this.title}`;
  },
};

console.log(article.summarize());        // Article: Ownership in five minutes
```

上面这段 TypeScript 代码做的事：先声明接口 `Summarizable`，它只要求一件事——有一个 `summarize()` 方法，返回字符串。接着定义了对象 `article`：名字后面的 `: Summarizable` 是类型标注（说明“这是什么类型”的记号），意思是“这个对象应该符合那个接口”。它有一个 `title` 属性和一个 `summarize()` 方法；方法里的 `this.title` 是“这个对象自己的 `title`”（`this` 相当于 Rust 的 `self`），方法拿它通过模板字符串（反引号包起来的那种字符串，`${…}` 里可以填表达式）拼出一句话。因为 `article` 确实有 `summarize()` 方法，所以检查通过。最后一行调用 `article.summarize()`，打印出 `Article: Ownership in five minutes`。

普通的 JavaScript 更进一步，连形状的名字都不起：只要对象上有这个方法，调用它就行。这叫**鸭子类型**（duck typing）——“走起来像鸭子、叫起来像鸭子，就当它是鸭子”。

### 定义并实现 trait

Rust 的 trait 是一张方法签名的清单。一个类型想算作 `Summary`，必须用 `impl` 块说出来——光有相同的形状不够。

```rust
// Rust —— 一个 trait、一个实现，和一个接受任何 Summary 的函数
trait Summary {
    fn summarize(&self) -> String;
}

struct Article {
    title: String,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("Article: {}", self.title)
    }
}

fn print_summary(item: &impl Summary) {
    println!("{}", item.summarize());
}

fn main() {
    let article = Article { title: String::from("Ownership in five minutes") };
    println!("{}", article.summarize());     // Article: Ownership in five minutes
    print_summary(&article);                 // Article: Ownership in five minutes
}
```

上面这段 Rust 代码做的事，分三步：

- `trait Summary { … }` 声明：每个 `Summary` 都必须有一个 `summarize` 方法。
- `impl Summary for Article` 给 `Article` 提供这个方法。它相当于 TypeScript 里的 `class Article implements Summarizable`，但对任何类型都管用，而且可以写在类型定义之外的别处。
- `fn print_summary(item: &impl Summary)` 接受“任何实现了 `Summary` 的类型”的一个引用。参数位置的 `impl Trait` 是一种简写，等于一个带这个约束的类型参数（下面“泛型”一节会细讲）。

最后在 `main` 里，先直接调用 `article.summarize()`，再把它借给 `print_summary`，两次打印的是同一句话。

Rust **按声明**检查 trait，TypeScript **按形状**检查接口。一个结构体就算有一个叫 `summarize` 的方法，只要没写 `impl Summary for …`，它就不是 `Summary`。

### 默认方法

trait 可以直接给出一个方法的函数体。实现了这个 trait 的类型白得这个方法，也可以自己换一个。

```rust
// Rust —— preview() 只写一次，每个实现都直接拿来用
trait Summary {
    fn summarize(&self) -> String;

    fn preview(&self) -> String {
        let text = self.summarize();
        if text.chars().count() <= 20 {
            text
        } else {
            let cut: String = text.chars().take(18).collect();
            format!("{cut}...")
        }
    }
}

struct Article {
    title: String,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("Article: {}", self.title)
    }
}

fn main() {
    let article = Article { title: String::from("Ownership in five minutes") };
    println!("{}", article.preview());    // Article: Ownership...
}
```

`Article` 只实现了 `summarize`，`preview` 是 trait 里已经写好的，`Article` 直接拿来用：它先拿到完整的摘要，不超过 20 个字符就原样返回；太长就截下前 18 个字符，后面补上 `...`。

`chars()` 是一个字符一个字符地数，而不是一个字节一个字节地数，所以截断永远不会把一个字符切成两半。要是按字节位置去切一段 UTF-8 编码的文字，就很容易切坏。

> **📖 名词解释**（这一节的新面孔）
> - **`#[derive(…)]`（派生宏，derive）**：写在类型上方的一个标注（这种 `#[…]` 写法叫属性，attribute），意思是“编译器，请替我把这部分代码写出来”。它是宏（会写代码的代码）的一种，第 9 章讲过，第 12.1 章会讲它是怎么做的。
> - **`Debug`、`Clone`、`PartialEq`**：三张常用的能力清单。`Debug` 管把值变成给程序员看的文字，`Clone` 管复制出一份独立的副本，`PartialEq` 管按值比较（`==`）。

有些 trait 几乎每个程序都要用，编译器可以替你实现：在结构体上写 `#[derive(Debug, Clone, PartialEq)]`，它就有了 `Debug` 带来的打印日志用的格式、`Clone` 带来的一份独立副本，以及 `PartialEq` 带来的按值比较的 `==`——在 JavaScript 里，两个对象用 `===`（严格相等）比较，只要不是同一个对象，结果永远是 `false`。

***

## 泛型

前面参数里的 `impl Summary` 是一种简写。完整的写法要给类型参数起名字，和 TypeScript 里的 `T extends …` 一模一样，而且能做的事更多。

### 泛型函数

```rust
// Rust —— 两个参数是同一个类型 T，而且 T 能比较大小
fn pick<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

fn main() {
    println!("{}", pick(3, 9));             // 9
    println!("{}", pick("pear", "fig"));    // pear
    // println!("{}", pick(3, "fig"));      // ❌ error[E0308]: mismatched types（类型不匹配）
}
```

上面这段 Rust 代码做的事：`pick` 收两个同一种类型的值，交出较大的那一个。`pick(3, 9)` 打印 `9`；`pick("pear", "fig")` 打印 `pear`，因为字符串是按字符顺序比较大小的，`pear` 的第一个字母 `p` 排在 `fig` 的 `f` 后面。

`T: PartialOrd` 读作“任何实现了 `PartialOrd` 的类型 `T`”，`PartialOrd` 是 `>` 运算符背后用到的能力清单。这和 TypeScript 里给类型参数加约束是同一个思路。返回类型是 `T`，所以函数交还的是它收到的两个值中的一个，两个参数也必须是同一个类型——所以拿一个数字和一个字符串来调用，编译器报 `E0308`（mismatched types，类型不匹配）。几个约束可以用 `+` 连起来：`T: PartialOrd + Clone`。

### 泛型结构体

结构体也可以带类型参数。`impl` 块要把这些参数再写一遍，而且某个方法可以比结构体要求得更多。

```rust
// Rust —— 一个泛型结构体，两个 impl 块
use std::fmt::Display;

struct Pair<T> {
    first: T,
    second: T,
}

impl<T> Pair<T> {
    fn new(first: T, second: T) -> Pair<T> {
        Pair { first, second }
    }

    fn swap(self) -> Pair<T> {
        Pair { first: self.second, second: self.first }
    }
}

// 这个块要求得更多：T 必须能打印出来
impl<T: Display> Pair<T> {
    fn describe(&self) -> String {
        format!("({}, {})", self.first, self.second)
    }
}

fn main() {
    let pair = Pair::new("left", "right").swap();
    println!("{}", pair.describe());    // (right, left)
}
```

上面这段 Rust 代码做的事：`Pair::new("left", "right")` 造出一对值，`first` 是 `"left"`，`second` 是 `"right"`；`.swap()` 把前后两项对调；`describe()` 把两项打印成 `(right, left)`。

一个 `Pair<Article>` 照样有 `new` 和 `swap`；`describe` 只对那些能打印的元素类型存在，因为只有第二个 `impl` 块要求了 `Display`（“能把值变成文字给人看”的能力清单）。

### 运行时发生了什么

TypeScript 的泛型在代码编译完就消失了——运行时一个 `Pair<string>` 只是一个普通对象。Rust 正相反：你每用到一个具体类型，编译器就为这种类型抄一份专用代码。这叫**单态化**（monomorphisation）。`pick(3, 9)` 和 `pick("pear", "fig")` 最后变成两个普通的函数，一个针对 `i32`，一个针对 `&str`，运行时不用查任何东西。代价是程序变大、编译变慢，尤其是泛型被很多种类型使用的时候。

***

## 静态分发还是动态分发

> **📖 名词解释**（这一节的新面孔）
> - **分发（dispatch）**：调用一个方法时，程序怎样找到该运行的那段代码。编译的时候就定下来，叫静态分发，泛型走的是这条路；运行的时候才去查，叫动态分发，trait 对象走的是这条路。
> - **方法表**：一张对照表，写着“某种类型的值，它的每个方法对应哪段代码”。通过 trait 对象调用方法时，要先查这张表。
> - **内联（inline）**：编译器把被调用那段代码直接抄到调用的地方，省掉“跳过去、再跳回来”这一步。

泛型代码有一个限制：每次调用时，编译器都必须知道具体是哪个类型。有时你想要的恰恰相反——一个列表里放着不同类型的东西，但它们都实现了同一个 trait，就像 TypeScript 里一个标注为 `Summarizable[]` 的数组可以装着不同类的对象。

先打个比方。

> **💡 生活比喻**
> 泛型像“定制”：提前知道客人是谁，就专门为他做一份，用起来最顺手，但每种客人都要做一份。trait 对象像“万能遥控器”：不管是哪台电视，只要都支持同一套按键，拿着遥控器都能用；代价是每按一下都要由遥控器去查“这台电视的这个键是哪个”。
>
> 对应到程序里：客人是填进空格的具体类型，比如 `i32` 或 `&str`；为他专门做的那一份，是单态化抄出来的专用代码，也就是静态分发。万能遥控器就是 `Box<dyn Summary>` 这样的 trait 对象，它走的是动态分发；一台台电视是各个实现了 `Summary` 的类型，“同一套按键”是 trait 上列出的方法，查“这个键是哪个”就是查方法表。

```rust
// Rust —— Vec 里只能放一种类型；Box<dyn Summary> 里放的是“某个实现了 Summary 的类型”
trait Summary {
    fn summarize(&self) -> String;
}

struct Article {
    title: String,
}

struct WeatherReport {
    city: String,
    temp_celsius: f64,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("Article: {}", self.title)
    }
}

impl Summary for WeatherReport {
    fn summarize(&self) -> String {
        format!("{}, {}°C", self.city, self.temp_celsius)
    }
}

fn main() {
    let article = Article { title: String::from("Ownership in five minutes") };
    let weather = WeatherReport { city: String::from("Oslo"), temp_celsius: 4.5 };
    // let items = vec![article, weather];    // ❌ error[E0308]: expected `Article`, found `WeatherReport`（要的是 Article 这个类型，拿到的却是 WeatherReport）
    let items: Vec<Box<dyn Summary>> = vec![Box::new(article), Box::new(weather)];
    for item in &items {
        println!("{}", item.summarize());
    }
}
```

上面这段 Rust 代码做的事：一篇文章和一份天气报告各自实现了 `Summary`。想把它们放进同一个 `Vec`，直接 `vec![article, weather]` 不行，因为一个 `Vec` 只能装一种类型，编译器报 `E0308`。换成 `Vec<Box<dyn Summary>>`，用 `Box::new(…)` 把两个值各装进一个信封（`Box`），列表里装的就都是“会做 Summary 的某种东西”，循环里逐个调用 `summarize()`，先打印 `Article: Ownership in five minutes`，再打印 `Oslo, 4.5°C`。

`dyn Summary` 的意思是“某个实现了 `Summary` 的类型；具体是哪个，运行时才知道”。在 Rust 里，它是最接近“把 TypeScript 的接口直接当作一个值的类型”的写法。这样的值叫 **trait 对象**。用 trait 对象时，手里拿的不能是值本身，得是一个指向它的东西（这叫隔了一层“间接”）：这里是一个 `Box`，别处常常也是 `Box` 或者引用。原因是编译器不知道它具体多大。

调用一个方法时，由谁来找到该调的是哪段代码，这件事叫**分发**（dispatch）：编译器事先就定好的，叫**静态分发**；要到程序运行的时候才去查的，叫**动态分发**。

| | 泛型、`impl Trait` | `Box<dyn Trait>` |
|---|---|---|
| 具体类型何时确定 | 编译时 | 运行时 |
| 方法调用 | 直接调用，常常被内联 | 通过一张方法表，运行时查表 |
| 一个列表放多种类型 | 不行——每个 `Vec<T>` 只有一种 `T` | 可以 |
| 代价 | 用在很多类型上时程序变大 | 每次调用多一点点开销 |

实际的做法：默认用泛型，也就是静态分发；需要一个地方混合多种类型、或者到底会有哪几种类型要到运行时才知道的时候，才用 `Box<dyn Trait>`，也就是动态分发。

### 返回一个你不想写出名字的类型

`impl Trait` 也可以用在返回值的位置上，意思是“这里返回的是某一种实现了这个 trait 的类型，但我不想把它的名字写出来”。

```rust
// Rust —— impl Trait 当返回类型，以及它的限制
trait Shout {
    fn shout(&self) -> String;
}

impl Shout for &str {
    fn shout(&self) -> String {
        format!("{}!", self.to_uppercase())
    }
}

impl Shout for i32 {
    fn shout(&self) -> String {
        format!("{}!", self)
    }
}

fn headline() -> impl Shout {
    "rust"
}

// fn report(loud: bool) -> impl Shout {
//     if loud { "rust" } else { 42 }         // ❌ error[E0308]: `if` and `else` have incompatible types（if 和 else 两边的类型对不上）
// }

fn report(loud: bool) -> Box<dyn Shout> {
    if loud { Box::new("rust") } else { Box::new(42) }
}

fn main() {
    println!("{}", headline().shout());      // RUST!
    println!("{}", report(false).shout());   // 42!
}
```

`headline` 没问题：它返回的具体类型只有一种，就是 `&str`。`report` 不行，因为它的两个分支产生两种不同的类型，编译器报 `E0308`，说 `if` 和 `else` 的类型对不上。要表示“几种类型里的某一种，运行时才决定”，办法就是把 trait 对象装进 `Box`——就像在 TypeScript 里返回一个标注为接口类型的对象。所以 `main` 里两次调用分别打印 `RUST!` 和 `42!`。

### 一条要知道的规则：impl 块需要一个自己 crate 里的类型或 trait

只有当 trait 或者类型是在你这个 crate（Rust 的 crate 就相当于 npm 的包：一整个程序，或者一个库）里定义的，你才能写 `impl SomeTrait for SomeType`。你不能给自己的 trait 去实现 `Vec<T>`，也不能给 `String` 实现标准库的 `Display`。这是为了防止两个 crate 给同一个类型定义同一个方法，撞在一起。绕过去的办法是自己定义一个很小的“新类型”，把外来的类型包在里面；[第 10.1 章 — 泛型约束](ch10-1-generic-constraints.md) 会演示。

### 速查表：TypeScript 和 Rust 里的 trait 与泛型

| TypeScript | Rust |
|---|---|
| `interface Summarizable { summarize(): string }` | `trait Summary { fn summarize(&self) -> String; }` |
| 某个类 `implements` 它，或者某个对象形状刚好匹配 | `impl Summary for Article` |
| `function f<T extends Summarizable>(item: T)` | `fn f(item: &impl Summary)` 或者 `fn f<T: Summary>(item: &T)` |
| 装着不同类的 `Summarizable[]` | `Vec<Box<dyn Summary>>` |
| `function f(): Summarizable` | `fn f() -> impl Summary` 或者 `Box<dyn Summary>` |
| `class Pair<A, B>`；泛型在运行时消失 | `struct Pair<A, B>`；每种类型各抄一份专用代码 |
| `===` 比较的是“是不是同一个对象” | `#[derive(PartialEq)]` 按值比较 |

> 📌 **另请参阅：** [第 10.1 章 — 泛型约束](ch10-1-generic-constraints.md) 深入讲 `where` 子句、关联类型和泛型实现；[第 11 章 — From 和 Into trait](ch11-from-and-into-traits.md) 讲做类型转换用的标准 trait；[第 12 章 — 闭包和迭代器](ch12-closures-and-iterators.md) 在泛型的基础上讲 `impl Fn` 和 `Iterator` trait。

---

## 练习

<details>
<summary><strong>🏋️ 练习：一个装着不同东西的列表</strong>（点击展开）</summary>

**挑战**：写一个 `Describable` trait，把不同的类型放进同一个列表。

1. 这个 trait 有 `fn describe(&self) -> String`，还有一个默认方法 `announce`，它返回 `"Attention: "` 加上 `describe()` 的结果。
2. 为 `Planet` 和 `Song` 两个结构体实现它。`Song` 要把 `announce` 改成返回 `"Now playing: "` 加上它的标题。
3. 写 `fn print_all(items: &[Box<dyn Describable>])`，对每一项打印 `announce()`。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— trait 对象让一个列表装下不同的类型
trait Describable {
    fn describe(&self) -> String;

    fn announce(&self) -> String {
        format!("Attention: {}", self.describe())
    }
}

struct Planet {
    name: String,
}

struct Song {
    title: String,
}

impl Describable for Planet {
    fn describe(&self) -> String {
        format!("planet {}", self.name)
    }
}

impl Describable for Song {
    fn describe(&self) -> String {
        format!("song {}", self.title)
    }

    fn announce(&self) -> String {
        format!("Now playing: {}", self.title)
    }
}

fn print_all(items: &[Box<dyn Describable>]) {
    for item in items {
        println!("{}", item.announce());
    }
}

fn main() {
    let items: Vec<Box<dyn Describable>> = vec![
        Box::new(Planet { name: String::from("Mars") }),
        Box::new(Song { title: String::from("Blue") }),
    ];
    print_all(&items);
}
```

运行它，先打印 `Attention: planet Mars`，再打印 `Now playing: Blue`。

**关键要点**：`Planet` 沿用了默认的 `announce`，`Song` 把它换掉了，而 `print_all` 不需要知道哪一个是谁——trait 对象在运行时自己找到该调哪个方法。

</details>
</details>

***
