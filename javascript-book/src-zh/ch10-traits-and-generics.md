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

### 进阶：默认方法也能换成自己的

上一节的 `preview`（预览）是 trait 里写好的默认方法。`Article` 没写 `preview`，白得了一个。默认方法不是“只能用，不能改”。实现了这个 trait 的类型，可以在 `impl` 块里再写一个同名的方法，把它换成自己的版本。这叫**覆盖**（override）。

JavaScript 里想让一批对象共用一个写好的方法，常用的办法是类和继承。先说父类和子类是谁。把方法写在一个类里，它就是父类。另一个类用 `extends` 说“我是它的一种”，它就是子类。下面的例子里，`Item` 是父类，`Ad` 是子类。

再说继承。继承的意思是：子类照搬父类的所有方法，再换掉其中几个。

TypeScript 的接口里只能写方法签名，不能带函数体。函数体就是方法后面花括号里的那几行。所以要“写一次、大家共用”，那边得换成类。

```js
// JavaScript —— 想要“写一次、大家共用”的方法，得靠类和继承
class Item {
  preview() { return this.summarize().slice(0, 18) + "..."; }   // 写在父类里：一律截到前 18 个字符，再接上 ...
}
class Ad extends Item {                // extends：Ad 是 Item 的一种，Item 的方法它都有
  summarize() { return `SALE: ${this.slogan}`; }
  preview() { return "AD: " + super.preview(); }   // 换成自己的版本；super.preview() 调父类那一版
}
const ad = new Ad();                   // new Ad()：照着 Ad 这个类造一个对象
ad.slogan = "learning Rust is fun";
console.log(ad.preview());             // AD: SALE: learning Rus...
```

上面这段 JavaScript 代码做的事：`class Item { … }` 定义了父类 `Item`（条目）。类是造对象的模板，第 9 章见过。它只有一个方法 `preview()`：拿到摘要，一律截短。`slice(0, 18)` 是从第 0 个字符开始，取到第 18 个。截完再接上 `...`。上一节的 `preview` 会先看长度，不超过 20 个字符就原样交回。这里为了简短，去掉了那个判断，一律截短。

`class Ad extends Item` 定义了子类 `Ad`（advertisement，广告）。`extends` 的意思是“`Ad` 是 `Item` 的一种”，所以 `Item` 的方法它都有。`Ad` 写了自己的 `summarize()`，又写了一个 `preview()`，把继承来的那一版换掉。新版里的 `super.preview()` 调用的是父类的 `preview()`。`super` 就是“父类”的意思。`new Ad()` 照着 `Ad` 这个类造出一个对象。`ad.slogan = …` 是给这个对象添上一个属性 `slogan`（口号）。所以最后打印的是 `AD: ` 加上截短以后的摘要，也就是 `AD: SALE: learning Rus...`。

有一处容易看成写错了：父类 `Item` 自己没写 `summarize`，它的 `preview` 里却写了 `this.summarize()`。这样写没有错。程序运行到这里时，手里的对象是 `ad`。`ad` 是子类 `Ad` 造出来的，`this` 就是它。所以 `this.summarize()` 找到的是 `Ad` 写的那一版。

Rust 里没有父类，也就没有 `super`。trait 里写好的默认方法，类型可以直接用。也可以在 `impl` 块里再写一个同名的，把它换掉。Rust 这边拆成两段。第一段先写一个小函数 `shorten`（截短）。它给两边用：清单上默认的 `preview`，和等一下 `Ad` 自己写的 `preview`。然后再写清单：

```rust
// Rust —— 换掉默认方法；两边共用的“截短”写成一个普通的函数
fn shorten(text: String) -> String {
    let cut: String = text.chars().take(18).collect();
    format!("{cut}...")
}
trait Summary {
    fn summarize(&self) -> String;
    fn preview(&self) -> String { shorten(self.summarize()) }
}
```

第二段是结构体 `Ad` 和它的签字声明，后面跟着 `main`。这段不用改。想运行，先把输入法切到英文。把两段一起换进 `hello` 项目的 `src/main.rs`，第一段在前，中间空一行。在 `hello` 文件夹里运行 `cargo run`，提示符的最后要是 `hello`：

```rust,ignore
struct Ad { slogan: String }
impl Summary for Ad {
    fn summarize(&self) -> String { format!("SALE: {}", self.slogan) }
    fn preview(&self) -> String { format!("AD: {}", shorten(self.summarize())) }
}
fn main() {
    let ad = Ad { slogan: String::from("learning Rust is fun") };
    println!("{}", ad.preview());     // AD: SALE: learning Rus...
}
```

上面两段 Rust 代码做的事，逐行看。行号把第一段的注释算进去：

- 第一段第 2 到第 5 行是一个普通的函数 `shorten`（截短）。它做的事，就是上一节默认的 `preview` 里截短的那一部分。也就是：取前 18 个字符，后面接上 `...`。它不属于任何清单，谁都能调用它。
- 第一段第 6 到第 9 行是清单 `Summary`。它和上一节的一样有两个条目，也就是两个方法：`summarize` 只有签名，`preview` 是默认方法。只是默认的 `preview` 改成了一律截短：把 `summarize()` 给的文字交给 `shorten`。
- 第二段第 1 行的 `Ad` 是一个结构体，有一格 `slogan`（口号）。
- 第二段第 2 到第 5 行是 `Ad` 的签字声明。第 3 行写了 `summarize` 的做法。第 4 行又写了一个 `preview`。清单上已经有 `preview` 了。这里再写一个同名的，`Ad` 的 `preview` 就换成了这一版：在截短的摘要前面加上 `AD: `。
- 第二段第 7 行造出一个 `ad`。第 8 行调用 `ad.preview()`，用的是换过的那一版。它和 JavaScript 那段的做法一样，所以打印的也是 `AD: SALE: learning Rus...`。

和 JavaScript 相比，有两点不一样：

- **没有父类和子类。** `Ad` 和上一节的 `Article` 实现的是同一张清单。它们谁也不是谁的一种。
- **没有 `super`。** Rust 里没有和 `super.preview()` 对应的写法。在 `Ad` 的 `preview` 里写 `self.preview()`，调用的是它自己，不是默认那一版。它会一直调用自己，停不下来，最后程序崩溃。想让两版共用一段逻辑，就像上面那样，把这段逻辑写成一个普通的函数。默认的 `preview` 和 `Ad` 的 `preview` 都去调用 `shorten`。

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

### 进阶：清单和空格，用大白话再说一遍

这一章讲到这儿，trait 和泛型各见了一面。词都见过，放到一起却容易糊成一片。这一节只用大白话，把最要紧的两件事各说一遍。用的还是开头的两个比方，不换新的。trait 还是那张岗位要求。泛型还是带空格的模板。

**第一件事：trait 是一张“会做哪些事”的清单。**

trait 是一张岗位要求，也就是一张能力清单。清单上一个条目就是一个方法。下面说的“一行”，指的就是一个条目。前面说过，trait 是一张方法签名的清单。这句话的意思是：每个条目至少写了“要会做什么”，也就是签名。怎么做，交给类型自己写在 `impl` 块里。有的条目还可以顺手写上一个默认的做法。这就是前面“默认方法”那一节讲的默认方法。不想用默认做法的类型，再在 `impl` 块里自己写一遍，把它换掉。

那一节的 `Summary` 两种都有。`summarize` 那个条目只有签名：`summarize(&self) -> String`。翻成大白话：会做总结汇报，交出一段文字。`preview` 那个条目带着默认的做法。

一个类型想来应聘，就得交一份签字的声明。声明就是 `impl Summary for Article { … }` 这一块。花括号里写的，是那些只有签名的条目该怎么做。`Article` 在里面写了 `summarize` 的函数体。`preview` 有默认做法，它没写，直接用。从这以后，编译器才承认：`Article` 会做 `Summary` 清单上的事。这件事叫**实现**。

所以，一个类型算不算“会做清单上的事”，要看两样：

- 清单上列了这件事。`trait Summary` 里写了 `summarize`。
- 这件事有做法。要么类型自己写在 `impl Summary for Article` 里。要么清单上带着默认做法，类型直接用。

只做到第一条、没做到第二条，编译器不认。比如清单上写了 `summarize`，`Article` 没写它的做法，清单上也没有默认做法，就不算。前面说过，Rust 按声明检查。结构体里就算有一个同名的方法，没写 `impl … for …`，也不算。

**第二件事：泛型函数是“不管是哪个类型，只要会做这件事，就能传进来”。**

前面写过 `fn print_summary(item: &impl Summary)`。它读作：`item` 是什么类型都行，只要它的类型会做 `Summary` 清单上的事。前面的 `&` 表示借进来用，不拿走。

编译器怎么检查“它会不会”？只看一样东西：有没有那份签字的声明。传进来的是 `Article`，编译器找到了 `impl Summary for Article`，通过。换成 `Photo`，找不到 `impl Summary for Photo`，就报错。

换成完整写法，是 `fn print_summary<T: Summary>(item: &T)`。对照前面说的“空格”：

- `T` 是空格的名字。调用的时候才填上具体类型。这一步不用你写。比如调用时写的是 `print_summary(&article)`，Rust 看见传进来的是 `article`，自己就把 `T` 填成 `Article`。
- 参数里的 `&` 表示“借着用”。`T` 是借来的那个东西的类型，不是引用的类型。所以传的是 `&article`，填进空格的是 `article` 的类型 `Article`。
- `T: Summary` 是写在空格上的限制，叫约束。意思是：空格里只能填实现过 `Summary` 的类型。
- `impl Summary` 是它的简写。它等于一个带 `Summary` 约束的类型参数，只是不用给空格起名字。

前面的 `pick<T: PartialOrd>` 是同一个道理。`pick` 说：两个参数得是同一种类型。这种类型不管是哪个，只要会比较大小，就能传进来。所以 `pick(3, 9)` 行，`pick("pear", "fig")` 也行。一个数字配一个字符串就不行。整数和字符串都实现过 `PartialOrd`。这些 `impl` 不用你写：Rust 出厂时就替这些常用类型写好了。

把比方和代码对一遍。对应到程序里：

- 岗位要求，是 trait，比如 `Summary`。
- 应聘的人，是类型，比如 `Article`。
- 签字的声明，是 `impl Summary for Article`。
- 空格里只能填什么样的类型，由约束 `T: Summary` 说了算。

泛型函数只认这张清单。谁拿得出签字的声明，就收谁。

想亲眼看“没签字的类型被拦下”是什么样子？这一章后面的“进阶：这一章常见的三个错误”里，错误二带你试一次。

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

### 进阶：两个空格：键和值各填一种类型

前面的 `Pair<T>` 只是一个例子。它只有一个空格，所以两个格子 `first` 和 `second` 只能填同一种类型。真正常见的，是“一个名字配一个内容”。名字多半是文字，内容可能是数字，也可能是别的。所以这里另造一个结构体 `Entry`，用两个空格，各填一种类型。

先说两个词。键和值是一对：键是名字，值是这个名字对应的内容。比如一本电话本，人名是键，电话号码是值。下面的例子里，`"apple"` 是键，`3` 是值。结构体 `Entry` 用两格分别放它们。格子名 `key` 的意思是“这一格放键”。格子名 `value` 的意思是“这一格放值”。

JavaScript 里，键和值想放什么就放什么，没人检查类型：

```js
// JavaScript —— 键和值想放什么就放什么，没人检查类型
function makeEntry(key, value) {
  return { key, value };            // 造一个对象，它有 key 和 value 两个属性
}

const price = makeEntry("apple", 3);
console.log(price.key + ": " + price.value * 2);     // apple: 6

const oops = makeEntry("pear", "three");             // 手一滑，把值写成了字符串
console.log(oops.key + ": " + oops.value * 2);       // pear: NaN —— 没人拦住，程序照常往下跑
```

上面这段 JavaScript 代码做的事，先说几个写法的大意。`function` 是定义函数。`return` 是交出一个值。`const` 是定义一个之后不能再改值的变量。`console.log` 是打印。`makeEntry(key, value)` 收两个参数，交回一个对象。`{ key, value }` 是 `{ key: key, value: value }` 的简写：造一个对象，它有两个属性 `key` 和 `value`。

第一次调用的结果存进 `price`（价格）。那一次值是数字 `3`，`price.value * 2` 得到 `6`。第二次调用的结果存进 `oops`。`oops` 是“糟糕”的意思，那一次值是字符串 `"three"`。`"three" * 2` 算不出数来，结果是 `NaN`。`NaN` 的意思是“不是一个数”，第 6 章见过。可程序照常往下跑，没人拦住。

Rust 可以给键和值各留一个空格，并且盯住每个空格里填的是什么类型：

```rust
// Rust —— 键和值各用一个类型参数
use std::fmt::Display;
struct Entry<K, V> { key: K, value: V }
impl<K: Display, V: Display> Entry<K, V> {
    fn show(&self) -> String { format!("{}: {}", self.key, self.value) }
}
fn main() {
    let price = Entry { key: "apple", value: 3 };        // 这是一个 Entry<&str, i32>
    println!("{}", price.show());                        // apple: 3
    // let oops: Entry<&str, i32> = Entry { key: "pear", value: "three" };
    // ❌ error[E0308]: mismatched types（value 的位置要的是 i32，拿到的却是 &str）
}
```

上面这段 Rust 代码做的事，逐行看。行号把第一行注释算进去：

- 第 2 行的 `use` 请来 `Display`。前面“泛型结构体”那一节的代码里也有这一行。
- 第 3 行定义结构体 `Entry`（条目）。它有两个类型参数 `K` 和 `V`。`key` 这一格的类型是 `K`，`value` 这一格的类型是 `V`。`K`、`V` 是 key 和 value 的首字母。
- 第 4 到第 6 行是 `impl` 块，里面放方法 `show`。`impl<K: Display, V: Display>` 说的是：这两个空格里，只能填实现过 `Display` 的类型。两个约束之间用逗号隔开。
- 第 5 行的 `show` 用 `{}` 打印 `key` 和 `value`。上面要求了 `Display`，这里才能这样打印。
- 第 8 行造出一个 `price`。它没写类型。Rust 看见键是 `"apple"`、值是 `3`，自己猜出它是 `Entry<&str, i32>`。第一个空格填了 `&str`，第二个填了 `i32`。
- 第 9 行打印 `apple: 3`。
- 第 10、11 行是注释掉的，下面细说。

JavaScript 里手一滑的那个错误，Rust 能不能拦住？看你怎么写。

只写 `let oops = Entry { key: "pear", value: "three" };`，不写类型，Rust 不拦。它猜成 `Entry<&str, &str>`：键和值都是文字，完全合法。

第 10 行多写了一句 `oops: Entry<&str, i32>`。写类型只是在告诉 Rust“这是个什么类型”，不是在检查它该是什么。可有了这句话，Rust 就会对照。它一看：你说第二个空格里是整数，给的值却是字符串 `"three"`，对不上。想亲眼看，把整段换进 `hello` 项目的 `src/main.rs`。再把第 10 行开头的 `// ` 删掉，在 `hello` 文件夹里运行一次 `cargo run`。编译器报的结论行是：

```text
error[E0308]: mismatched types
```

`mismatched types` 就是“类型不匹配”，前面“泛型函数”那一节见过。

所以写类型有一个用处：把你心里的打算写出来，Rust 才帮你对照。平时不用写。Rust 猜不出你想要什么类型时，才需要你写。JavaScript 那边要等程序跑起来才悄悄算出一个 `NaN`。这里把类型写明白，编译期就拦住了。看完把 `// ` 加回去。

类型参数的名字随便起，习惯上用 `K` 和 `V`，或者 `T`、`U`。每个空格还可以有自己的约束。写成 `impl<K: Display, V> Entry<K, V>` 的 `impl` 块，只要求键能打印，对值没有任何要求。这样的块里不能放 `show`。因为 `show` 要用 `{}` 打印 `value`，可 `V` 没被要求会打印。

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

### 进阶（选读）：万能遥控器要多记一件事

读不懂可以先跳过，不影响后面的章节。

前面的表里有两句话。泛型的代价是“用在很多类型上时程序变大”。trait 对象的代价是“每次调用多一点点开销”。这两句话是怎么来的？这一节直接比两样东西，不先打比方。

**普通引用和 trait 对象，差在哪**

普通引用，比如 `&Article`，只记一件事：东西在哪里。trait 对象，比如 `&dyn Summary`，记两件事。第一件还是东西在哪里。第二件是：它到底是哪一种类型。为什么要多记这一件？因为写成 `&dyn Summary` 时，编译器不知道它指的是哪种类型，到运行时才知道。这个信息得跟着值一起带着。带的方法，是记下它的方法表在哪里。方法表每种类型各有一张，前面讲过。多记一件事，就多占地方。所以普通引用是 8 个字节，trait 对象是 16 个字节。

> **💡 生活比喻**
> 最后用遥控器那句话收回来。定做的遥控器只记“它管的是哪台电视”。万能遥控器除了这个，还夹着一张纸条，写着“这台电视的按键对照表放在哪”，所以厚一倍。对应到程序里，还是前面那一套：定做是泛型，万能遥控器是 `Box<dyn Summary>` 这样的 trait 对象。“管哪台电视”是“东西在哪里”，纸条是“方法表在哪里”。翻对照表，就是动态分发。
>
> 上一节说过，trait 对象手里拿的不能是值本身，得是一个指向它的东西。那个东西可以是 `Box`，也可以是引用。下面量的是引用这一种，写作 `&dyn Summary`，因为它最简单，不用先装信封。

“厚一倍”可以自己量。`size_of` 是标准库里的一个函数，名字的意思是“……的大小”。它告诉你某一种类型的值占多少个字节。字节是第 3 章说过的小单位。写成 `size_of::<类型>()`。函数名后面那对尖括号，是在告诉 `size_of` 要量哪个类型。把 `hello` 项目的 `src/main.rs` 换成下面这样，在 `hello` 文件夹里运行 `cargo run`：

```rust
// Rust —— 普通引用和 trait 对象，各占多少字节
use std::mem::size_of;
trait Summary { fn summarize(&self) -> String; }
struct Article { title: String }
impl Summary for Article {
    fn summarize(&self) -> String { format!("Article: {}", self.title) }
}
fn main() {
    let note: &dyn Summary = &Article { title: String::from("Rust today") };   // 借来的 trait 对象
    println!("{}", note.summarize());                     // Article: Rust today
    println!("{} {}", size_of::<&Article>(), size_of::<&dyn Summary>());   // 8 16
}
```

上面这段 Rust 代码做的事，逐行看。行号把第一行注释算进去：

- 第 2 行用 `use` 请来 `size_of`。它在 `std` 里面的 `mem` 里面。`mem` 是 memory（内存）的缩写。
- 第 3 到第 7 行是清单 `Summary` 和照着它做了的 `Article`。清单只有 `summarize` 一个条目，和这一章第一个例子一样。
- 第 9 行造出一篇文章，没给它起名字，直接借出去。借出去的那张引用交给 `note`（便条）。`note` 的类型写成 `&dyn Summary`，意思是“指向某个会做 `Summary` 清单上的事的类型”。这样的值就是 trait 对象。它只是借用，不装 `Box`，也不复制。
- 第 10 行通过 `note` 调用 `summarize()`，照常打印。
- 第 11 行量两种类型各占多少字节。`size_of` 量的是类型本身，不是一个值。所以尖括号里直接写类型名 `&Article`、`&dyn Summary`。普通引用 `&Article` 是 8。trait 对象 `&dyn Summary` 是 16。

8 和 16 是 64 位电脑上的结果。64 位是说，这种电脑用一个 64 位的数记地址。64 位就是 8 个字节。现在常见的电脑都是 64 位，你的多半也是。地址就是记下“东西在哪里”的那个数。普通引用记一个地址，所以是 8。trait 对象多记一个“方法表在哪里”，又是一个地址，所以是 16。

现在可以把表里那两句话说清楚：

- **泛型，走静态分发**：每一种填进来的类型，编译器都抄一份代码。用到的类型越多，程序越大，编译越慢。这就是“用在很多类型上时程序变大”。好处是每份代码都确切知道自己面对的是哪种类型，不用翻对照表。
- **trait 对象，走动态分发**：代价有两样。每个 trait 对象比普通引用多记一个地址。每调用一次方法，都要先查一遍方法表。这就是“每次调用多一点点开销”。

所以还是上一节那句话：默认用泛型。要把不同类型放进同一个列表，才用 `Box<dyn Trait>`。或者到底会有哪几种类型，要到运行时才知道，也用它。这样的列表要交给函数时，函数的参数也收它。本章练习里的 `print_all`，收的就是 `&[Box<dyn Describable>]`。下面练习里的 `total_area`，收的是 `&[Box<dyn Shape>]`。

最后提醒一句：这些代价一般都不大。先把代码写清楚、写对，再考虑快不快。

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

***

## 进阶：这一章常见的三个错误

这一章的报错，多半和清单有关。下面三个，几乎人人都会遇到一次。错误一是清单没被 `use` 请进来。错误二和错误三是同一类报错，编号都是 `E0277`，长得也像。区别在怎么改。错误二里那个类型是自己写的（`Photo`），可以给它补一个 `impl`。错误三里传进来的类型（列表）不是自己写的，没法给它补 `impl`。只能改函数提的要求（约束），或者不传它。看报错还是只看三处。`error:` 那行是结论。`-->` 那行是地点。代码下面的箭头指出位置。

先把输入法切到英文。下面几段是写错的代码，看它错在哪就行。想亲眼看报错，就把它换进 `hello` 项目的 `src/main.rs`，在 `hello` 文件夹里运行 `cargo run`。提示符的最后要是 `hello`。看完把它换下来，再换下一段。第一行中文注释可以不打，不打的话报错里的行号各减 1。

### 错误一：方法找不到，是因为忘了 `use` 那个 trait

第 8 章讲过模块。`mod news { … }` 圈出一块地方，里面的东西都属于 `news`。外面的 `main` 想用里面的东西，要写全路径，比如 `news::Article`。名字前面写了 `pub`，外面才用得着。平时，trait 和类型常常写在别的文件里。那时就得 `use`。这里用 `mod` 把清单关进另一个模块，是在模拟“别的文件”。

下面这段代码里，`Article` 老老实实写了 `impl Summary for Article`。可编译器说找不到 `summarize` 这个方法：

```rust,ignore
// Rust —— ❌ 想调用 summarize，却没有先把 Summary 这张清单请进来
mod news {
    pub trait Summary { fn summarize(&self) -> String; }
    pub struct Article { pub title: String }
    impl Summary for Article {
        fn summarize(&self) -> String { format!("Article: {}", self.title) }
    }
}
fn main() {
    let article = news::Article { title: String::from("Rust today") };
    println!("{}", article.summarize());
}
```

编号 `E0599`，这一章前面没见过。代码框第 2 到第 8 行是模块 `news`。里面的清单、结构体、`impl` 块都是前面的写法，只是写得更紧凑。清单只有 `summarize` 一个条目，和这一章第一个例子一样。报错很长，只留下最重要的几行，中间的略去了：

```text
error[E0599]: no method named `summarize` found for struct `Article` in the current scope
  --> src/main.rs:11:28
   |
11 |     println!("{}", article.summarize());
   |                            ^^^^^^^^^ method not found in `Article`
   |
   = help: items from traits can only be used if the trait is in scope
help: trait `Summary` which provides `summarize` is implemented but not in scope; perhaps you want to import it
```

按三处来看：

- **结论**（第一行）：在 `Article` 上找不到叫 `summarize` 的方法。`in the current scope` 的意思是“在当前作用域里”。作用域说的是一个范围：写到这一行时，哪些名字可以不写全路径直接用。
- **地点**（第二行）：`src/main.rs:11:28`，第 11 行，就是调用 `article.summarize()` 的那一行。
- **箭头**：`^^^^^^^^^` 指着 `summarize`。旁边的 `method not found` 是“方法没找到”。

最后两行都是编译器给的帮助，各是一句话。`help` 是“帮助”的意思。两行是同一类东西，写法略有不同。带 `=` 的那句只是一条说明。不带 `=` 的那种，后面会跟着一段建议改的代码，这里略去了：

- `= help:` 那行：清单带来的方法，只有这张清单在作用域里时才能用。
- `help:` 那行：提供 `summarize` 的 `Summary` 清单，实现是有的，只是不在作用域里。也许你想把它 import 进来。import 就是第 8 章的 `use`。

为什么错：`summarize` 不是 `Article` 自己想出来的方法。它是照着 `Summary` 清单写出来的。类型不用请。写全路径 `news::Article`，就找到了 `Article`。清单必须请。方法是从 `Summary` 这张清单来的。清单不 `use` 进作用域，它的方法就用不了。这一次，应聘的人用全路径找到了。那张清单没有请。

怎样改：在文件最上面加一行 `use crate::news::Summary;`。`use` 是第 8 章讲过的“起个简称”。`crate::` 的意思是“现在这个程序里的”：

```rust
use crate::news::Summary;
mod news {
    pub trait Summary { fn summarize(&self) -> String; }
    pub struct Article { pub title: String }
    impl Summary for Article {
        fn summarize(&self) -> String { format!("Article: {}", self.title) }
    }
}
fn main() {
    let article = news::Article { title: String::from("Rust today") };
    println!("{}", article.summarize());     // Article: Rust today
}
```

上面这段 Rust 代码做的事：和上一段相比，只多了第 1 行。它用 `use` 把 `Summary` 请进来。第 11 行的 `article.summarize()` 就找得到了。运行它，打印 `Article: Rust today`，意思是“文章：今天的 Rust”。这段代码框没有第一行注释，行号照原样数。

记住一句：方法是从哪张清单来的，就 `use` 哪张清单。只写 `news::Article`，请不来清单。顺带一句：trait 和 `main` 写在同一个地方时，不用 `use`。前面的例子都是这样。trait 住在别的模块里，才要请。

### 错误二：`the trait bound … is not satisfied`，是这个类型没照清单做

这一次清单就在眼前，签字的声明却少了一份。`Photo` 这个类型（照片）没有写 `impl Summary for Photo`。把它交给 `print_summary`，编译器报错：

```rust,ignore
// Rust —— ❌ Photo 没有照 Summary 清单实现，却想交给 print_summary
trait Summary { fn summarize(&self) -> String; }
struct Photo { name: String }
fn print_summary(item: &impl Summary) { println!("{}", item.summarize()); }
fn main() {
    let photo = Photo { name: String::from("cat.png") };
    print_summary(&photo);
}
```

编号 `E0277`，这一章前面也没见过。`print_summary` 和这一章第一个例子里的是同一个函数，这里写在了一行里。报错也删过几行，只留下要紧的：

```text
error[E0277]: the trait bound `Photo: Summary` is not satisfied
 --> src/main.rs:7:19
  |
7 |     print_summary(&photo);
  |     ------------- ^^^^^^ unsatisfied trait bound
  |     required by a bound introduced by this call
  |
help: the trait `Summary` is not implemented for `Photo`
```

按三处来看。代码框第一行是注释，第 7 行是 `print_summary(&photo);`：

- **结论**（第一行）：`Photo` 没有满足 `Summary` 这条约束。`trait bound` 就是约束。`not satisfied` 是“没满足”。
- **地点**（第二行）：第 7 行，把 `photo` 交出去的那一行。
- **箭头**：这个报错里有两种记号，各指一样东西。`^^^^^^` 指着参数 `&photo`，说出了问题的是交进来的这个东西。旁边的 `unsatisfied trait bound` 是“约束没满足”。`-------------` 画在函数名 `print_summary` 下面，指的是这个函数。

`-------------` 旁边那句 `required by a bound introduced by this call`，说的就是：`print_summary` 对传进来的类型提了要求（约束）。`help:` 那行直接说了原因：`Summary` 这张清单，`Photo` 没有实现。

为什么错：`print_summary` 收的是 `&impl Summary`。它只收会做 `Summary` 清单上的事的类型。`Photo` 没交签字的声明，编译器查不到，就不让它进。`photo` 本身没有错。它只是进不了这个函数。

怎样改：`Photo` 是自己写的类型，可以给它补一份签字的声明。也就是写一个 `impl Summary for Photo` 块：

```rust
// Rust —— ✅ 给 Photo 也写一份签字的声明
trait Summary { fn summarize(&self) -> String; }
struct Photo { name: String }
impl Summary for Photo {
    fn summarize(&self) -> String { format!("Photo: {}", self.name) }
}
fn print_summary(item: &impl Summary) { println!("{}", item.summarize()); }
fn main() {
    let photo = Photo { name: String::from("cat.png") };
    print_summary(&photo);      // Photo: cat.png
}
```

上面这段 Rust 代码做的事：和上一段相比，只多了第 4 到第 6 行。第 5 行写的是 `Photo` 的做法：在名字前面加上 `Photo: `。运行它，打印 `Photo: cat.png`。

JavaScript 在这里不会提前拦你。`photo` 对象上碰巧有 `summarize` 方法，就能调用。没有的话，要等程序跑到这一行才报错。

### 错误三：给泛型传了不会做那件事的类型

泛型函数的约束，就是它对传进来的类型提的要求。`show`（显示）有两个参数：`label`（标签）和 `value`（值）。`label` 固定是 `&str`。空格 `T` 指的是 `value` 的类型。`fn show<T: Display>` 提的要求是：不管 `value` 是什么类型，它得能用 `{}` 打印。下面传了一个列表进去：

```rust,ignore
// Rust —— ❌ show 要求传进来的类型会打印，却传了一个列表
use std::fmt::Display;
fn show<T: Display>(label: &str, value: T) {
    println!("{}: {}", label, value);
}
fn main() {
    show("count", 42);
    show("names", vec![String::from("Ada")]);
}
```

还是编号 `E0277`，和错误二是同一类。报错也删过几行：

```text
error[E0277]: `Vec<String>` doesn't implement `std::fmt::Display`
 --> src/main.rs:8:19
  |
8 |     show("names", vec![String::from("Ada")]);
  |     ----          ^^^^^^^^^^^^^^^^^^^^^^^^^ the trait `std::fmt::Display` is not implemented for `Vec<String>`
  |     required by a bound introduced by this call
  |
note: required by a bound in `show`
```

按三处来看：

- **结论**（第一行）：`Vec<String>` 没有实现 `Display`。报错里写的是 `std::fmt::Display`。那是同一个东西，前面一串是它的全名。`Vec<String>` 是“装着 `String` 的列表”。`Display` 是前面说的“能把值变成文字给人看”的清单。
- **地点**（第二行）：第 8 行，调用 `show` 的那一行。报错不在 `show` 里面，可它说的正是 `show` 提的要求。
- **箭头**：也有两种记号。`^^^^` 指着参数，就是那个列表，说不会打印的是它。`----` 画在函数名 `show` 下面，指的是这个函数。

`^^^^` 旁边那句说的是：`Display` 这个清单，`Vec<String>` 没实现。`----` 下面那句 `required by a bound introduced by this call`，还是那个意思：`show` 对传进来的类型提了要求（约束）。最后的 `note:` 说：这个要求写在 `show` 里。

为什么错：`show` 的约束 `T: Display`，就是它对传进来的类型提的要求：得能用 `{}` 打印。传进来的列表不会用 `{}` 打印，要求没达到。列表为什么不会？编译器不知道你想把一个列表打印成什么样。所以列表没实现 `Display`。它实现的是 `Debug`，要用 `{:?}` 打印。

怎样改：列表 `Vec<String>` 不是自己写的，没法给它补 `impl`。只能改 `show` 提的要求，或者不传它。有两个办法。一是别传列表，只传里面的一个名字，比如 `show("name", "Ada");`。二是把 `show` 的要求换成列表会的那张清单 `Debug`，打印也改用 `{:?}`：

```rust
// Rust —— ✅ 把要求换成 Debug，列表能用 {:?} 打印
use std::fmt::Debug;
fn show<T: Debug>(label: &str, value: T) {
    println!("{}: {:?}", label, value);
}
fn main() {
    show("count", 42);                            // count: 42
    show("names", vec![String::from("Ada")]);     // names: ["Ada"]
}
```

上面这段 Rust 代码做的事：和写错的那段相比，改了三处。第 2 行请来的是 `Debug`，不是 `Display`。第 3 行的约束换成 `T: Debug`。第 4 行改用 `{:?}` 打印。运行它，先打印 `count: 42`（计数：42），再打印 `names: ["Ada"]`（名字：Ada）。

顺带一句：写泛型函数的人还会碰到同一类报错的另一面。比如第 3 行的 `fn show<T: Display>` 忘了写 `: Display`。函数体里却让 `T` 用 `{}` 打印。这时报错地点在函数里面，是第 4 行。编译器的 `help:` 会直接告诉你给 `T` 加上约束。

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

<details>
<summary><strong>🏋️ 练习：各种形状的面积</strong>（点击展开）</summary>

**挑战**：定义一张清单 `Shape`（形状），让长方形和圆各自算出面积。把它们装进同一个列表，逐个打印，再把面积加起来。先认两个词。清单上只写签名、不带函数体的方法，叫**必需方法**，每个类型都得自己写。带着函数体的方法，叫默认方法，实现过的类型白得。这道题体会三件事：必需方法每个类型自己写。默认方法可以直接用。默认方法也能换成自己的。

1. 看一眼终端的提示符。它的最后要是某个项目的名字，先输入 `cd ..`，回到上一级文件夹。然后用 `cargo new shapes` 创建项目，再 `cd shapes` 进入它。下面的命令都在这个窗口里运行。
2. 用编辑器打开 `shapes` 项目里的 `src/main.rs`，和第 2 章打开 `hello` 的 `main.rs` 是同一个办法。先把输入法切到英文。把 `src/main.rs` 整个换成下面三段，段和段中间空一行。注释（连同里面的 (1)(2)(3)）可以不打。三段里共有三处 `/*  */`。`/*  */` 是一个空位：把 `/*`、`*/` 连同中间的空格整个删掉，把代码写在原来的地方。

```rust,ignore
trait Shape {
    /*  */        // (1) 必需方法 area：交出面积，只写签名
    fn report(&self) -> String { format!("Area: {}", self.area()) }
}
struct Rectangle { width: f64, height: f64 }
struct Circle { radius: f64 }
impl Shape for Rectangle {
    fn area(&self) -> f64 { /*  */ }        // (2) 长方形的面积：宽乘高
}
```

```rust,ignore
impl Shape for Circle {
    fn area(&self) -> f64 { 3.14159 * self.radius * self.radius }
    /*  */        // (3) 覆盖 report：交出 "Round shape, area: " 加上面积，面积保留两位小数
}
fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    let mut total = 0.0;
    for shape in shapes {
        total += shape.area();
    }
    total
}
```

```rust,ignore
fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Rectangle { width: 3.0, height: 4.0 }),
        Box::new(Circle { radius: 2.0 }),
    ];
    for shape in &shapes {
        println!("{}", shape.report());
    }
    println!("Total: {:.2}", total_area(&shapes));
}
```

3. 先看懂给出的部分：
   - 第 1 段的 `Shape` 是清单。`area` 是必需方法：清单上只有签名，是在说“用它的类型自己写做法”。`report`（报告）是默认方法，带着函数体。它里面调用了 `self.area()`。它现在只是先写好，等每个类型把 `area` 写出来，才真的能跑。
   - `Rectangle` 是长方形，`width` 是宽，`height` 是高。`Circle` 是圆，`radius` 是半径。格子里的数都是 `f64`，第 3 章讲过的小数。
   - 第 2 段的 `total_area`（总面积）收的是 `&[Box<dyn Shape>]`。读作“借来的一串信封，每个信封里装着会算面积的东西”。`main` 里调用它时写的是 `total_area(&shapes)`。`&shapes` 是把列表借出去。把 `Vec` 借出去，交过去的就是它里面装的那一串，所以能当 `&[…]` 用。第 5 章讲过 `Vec` 的切片。
   - `total += shape.area()` 是把每一项的面积加到 `total`（总计）上。最后一行只写了 `total`，没有分号。第 4 章讲过：最后一行不写分号，就是把这个值交出去。
   - 第 3 段不用改。它把长方形和圆各装进一个信封，放进同一个列表 `shapes`（各个形状）。`{:.2}` 是“保留两位小数”，第 6 章见过。
4. 提示，三处：
   - (1) 想想这一章开头 `trait Summary` 里 `summarize` 那一行是怎么写的。这里的方法叫 `area`，交出一个 `f64`。别忘了那一行末尾的分号。这一处自己写，写完再对照参考答案。
   - (2) 写 `self.width * self.height`。星号是乘号。
   - (3) 把 `/*  */` 整个删掉，在原来的地方写一行：`fn report(&self) -> String { format!("Round shape, area: {:.2}", self.area()) }`。它和默认那一版相比，只是把文字换掉，并在 `{}` 里加了 `:.2`。
5. 运行 `cargo run`。应该打印三行：`Area: 12`（面积：12）、`Round shape, area: 12.57`（圆形，面积：12.57）、`Total: 24.57`（总计：24.57）。长方形用的是默认的 `report`。圆用的是换过的那一版。
6. 想一想：把第 2 段里 `impl Shape for Circle {` 下面那一行 `area` 删掉，会怎样？先猜，再试。编译器报 `E0046`，这一章前面没见过它。意思是：清单上的 `area`，`Circle` 没有写。看完把那一行加回去。

<details>
<summary>🔑 参考答案</summary>

```rust
trait Shape {
    fn area(&self) -> f64;                 // (1) 必需方法：只写签名
    fn report(&self) -> String { format!("Area: {}", self.area()) }
}
struct Rectangle { width: f64, height: f64 }
struct Circle { radius: f64 }
impl Shape for Rectangle {
    fn area(&self) -> f64 { self.width * self.height }        // (2) 宽乘高
}
```

```rust,ignore
impl Shape for Circle {
    fn area(&self) -> f64 { 3.14159 * self.radius * self.radius }
    fn report(&self) -> String { format!("Round shape, area: {:.2}", self.area()) }   // (3) 覆盖
}
fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    let mut total = 0.0;
    for shape in shapes {
        total += shape.area();
    }
    total
}
```

第 3 段不用改，就是题目里那段。

**关键要点**：必需方法（`area`）每个类型都要自己写。默认方法（`report`）可以直接用，也可以在 `impl` 块里写一个同名的，把它换掉。列表里装的是 `Box<dyn Shape>`，所以两种图形能放在一起。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：从列表里找出最大的那一项</strong>（点击展开）</summary>

**挑战**：写一个泛型函数 `largest`（最大的）。它从一列东西里找出最大的那一项，只借不拿。数字能用，文字也能用。

1. 先看一眼提示符。它的最后要是某个项目的名字，比如 `shapes`，先输入 `cd ..`，回到上一级文件夹。然后用 `cargo new largest` 创建项目，再 `cd largest` 进入它。用编辑器打开 `largest` 项目里的 `src/main.rs`。输入法保持在英文。
2. 把 `src/main.rs` 整个换成下面两段，中间空一行。第一段有三处 `/*  */`，填法和上一题一样。第二段不用改。

```rust,ignore
fn largest</*  */>(items: &[T]) -> Option<&T> {     // (1) 约束：T 要能比较大小
    if items.is_empty() {
        return None;
    }
    let mut best = /*  */;                            // (2) 先假设第一项最大，只借不拿
    for item in items {
        if item > best {
            /*  */                                    // (3) 发现更大的，就改记它
        }
    }
    Some(best)
}
```

```rust,ignore
fn main() {
    let numbers = [3, 9, 4];
    println!("{:?}", largest(&numbers));     // Some(9)
    println!("{}", numbers.len());           // 3 —— numbers 没有被拿走
    let words = ["pear", "fig", "apple"];
    println!("{:?}", largest(&words));       // Some("pear")
    let empty: Vec<i32> = Vec::new();
    println!("{:?}", largest(&empty));       // None
}
```

3. 先认识几个写法：
   - `items`（各项）的类型是 `&[T]`，读作“借来的一列类型为 `T` 的东西”，也就是第 7 章的切片。`-> Option<&T>` 是交出来的东西：可能有，也可能没有。有，就是其中一项的引用 `&T`。
   - `items.is_empty()` 问的是“这一列是不是空的”，答案是 `true` 或 `false`。空的列表没有“最大的一项”，所以交回 `None`。`return None;` 是“现在就交回 `None`，函数到此为止”，第 4 章讲过 `return`。
   - `&items[0]` 是“借出第 0 项”。位置从 0 数起。`item > best` 两边都是引用。引用比大小，比的是引用背后的东西，不是比它们指向哪里。
   - `Some(best)` 把 `best`（记下的最大项）装进 `Some` 里交出去。它后面没有分号。第 4 章讲过：最后一行不写分号，就是把这个值交出去。用 `{:?}` 打印出来，就是 `Some(9)`、`None` 这样的样子。
   - `main` 里的 `numbers` 是“数字”，`words` 是“单词”，`empty` 是“空的”。前两个是数组：用方括号写，长度定死，第 5 章见过。`empty` 用的是 `Vec`：可以从空的开始，以后想添就添。它是空的，看不出里面要装什么，所以要写明 `Vec<i32>`。`Vec::new()` 是造一个空列表的写法，第 5 章见过。
4. 提示，三处：
   - (1) 尖括号已经有了，不用再打一对。只在尖括号里面填 `T: PartialOrd`。`PartialOrd` 就是 `pick` 用过的那张清单，会比较大小的类型都实现了它。
   - (2) 写 `&items[0]`。前面加 `&`，是只借不拿。
   - (3) 发现更大的，就要把 `best` 改成它。想一想等号右边该写什么。提醒：`item` 本来就是引用，右边不要再加 `&`。这一处自己写，写完再对照参考答案。
5. 运行 `cargo run`。应该打印四行：`Some(9)`、`3`、`Some("pear")`、`None`。`pear` 最大，因为按字符顺序比，`p` 排在 `f` 和 `a` 的后面。
6. 想一想：调用完以后，`numbers` 还能用，`numbers.len()` 打印出 `3`。为什么？因为 `largest` 从头到尾只借，没拿走。

<details>
<summary>🔑 参考答案</summary>

```rust
fn largest<T: PartialOrd>(items: &[T]) -> Option<&T> {     // (1) T 要能比较大小
    if items.is_empty() {
        return None;
    }
    let mut best = &items[0];         // (2) 先假设第一项最大
    for item in items {
        if item > best {
            best = item;              // (3) 发现更大的，就改记它
        }
    }
    Some(best)
}
```

`main` 不用改，就是题目里那段。

**关键要点**：约束 `T: PartialOrd` 让函数体里的 `>` 说得通。函数收的是切片 `&[T]`，交回的是其中一项的引用 `&T`，所以列表一直在调用它的人手里。空列表没有“最大的一项”，所以交回的类型是 `Option<&T>`。

</details>
</details>

***
