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

const article = {
  title: "Ownership in five minutes",
  summarize() {
    return `Article: ${this.title}`;
  },
};

const item: Summarizable = article;    // article 没有声明过自己属于这个接口；形状对得上，就能这样标注
console.log(item.summarize());         // Article: Ownership in five minutes
```

上面这段 TypeScript 代码做的事：先声明接口 `Summarizable`，它只要求一件事——有一个 `summarize()` 方法，返回字符串。接着定义了对象 `article`：它有一个 `title` 属性和一个 `summarize()` 方法；方法里的 `this.title` 是“这个对象自己的 `title`”（`this` 相当于 Rust 的 `self`），方法拿它通过模板字符串（反引号包起来的那种字符串，`${…}` 里可以填表达式）拼出一句话。然后的一行把 `article` 交给变量 `item`：名字后面的 `: Summarizable` 是类型标注（说明“这是什么类型”的记号），意思是“`item` 应该符合那个接口”。没有人替 `article` 声明过它属于这个接口，它还多带了一个接口上没写的 `title`，这两点都不要紧：TypeScript 只看形状，`article` 确实有 `summarize()` 方法，所以检查通过。最后一行调用 `item.summarize()`，打印出 `Article: Ownership in five minutes`。

顺带一个小提醒：类型标注要是直接写在一个刚造出来的对象后面，比如 `const item: Summarizable = { title: "…", summarize() { … } }`，TypeScript 会严格一些，对象里多出来的 `title` 会被它报错。所以这里先把对象存进变量，再交给 `item`。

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

trait 可以直接给出一个方法的函数体。实现了这个 trait 的类型白得这个方法，也可以自己换一个。这种带函数体的方法叫**默认方法**；像前面只有签名、没有函数体的 `summarize`，每个类型都必须自己写出来，这种叫必需方法。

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

`text.chars()` 是让文字一个字符一个字符地排出来；`.count()` 数出一共有几个，`.take(18)` 只取前 18 个。这三步都是按字符算的，而不是按字节，所以截断永远不会把一个字符切成两半。要是按字节位置去切一段 UTF-8 编码的文字，就很容易切坏。

> **📖 名词解释**（这一节的新面孔）
> - **`#[derive(…)]`（派生宏，derive）**：写在类型上方的一个属性（`#[…]` 这种写法，英文叫 attribute），意思是“编译器，请替我把这部分代码写出来”。它是宏（会写代码的代码）的一种，第 9 章讲过，第 12.1 章会讲它是怎么做的。
> - **`Debug`、`Clone`、`PartialEq`**：三张常用的能力清单。`Debug` 管把值变成给程序员看的文字，`Clone` 管复制出一份独立的副本，`PartialEq` 管按值比较（`==`）。

有些 trait 几乎每个程序都要用，编译器可以替你实现：在结构体上写 `#[derive(Debug, Clone, PartialEq)]`，它就有了 `Debug` 带来的打印日志用的格式、`Clone` 带来的一份独立副本，以及 `PartialEq` 带来的按值比较的 `==`——在 JavaScript 里，两个对象用 `===`（严格相等）比较，只要不是同一个对象，结果永远是 `false`。

### 覆盖默认方法

> **📖 名词解释**（这一节的新面孔）
> - **覆盖（override）**：实现了 trait 的类型，在 `impl` 块里重新写一个和默认方法同名的方法，把它换掉。
> - **父类和子类**：JavaScript 里用 `extends` 连起来的两个类。被继承的叫父类，继承别人的叫子类。子类拥有父类的所有方法，也可以把其中某个换成自己的版本。

前面的 `preview` 是 trait 里写好的默认方法。默认方法不是“只能用，不能改”：实现了这个 trait 的类型，可以在 `impl` 块里再写一个同名的方法，把它换成自己的版本，这叫**覆盖**（override）。

在 JavaScript 里，想让一批对象共用一个写好的方法，常见的办法是类和继承：把方法写在父类里，子类用 `extends` 继承它。

```js
// JavaScript —— 想要“写一次、大家共用”的方法，得靠类和继承
class Item {
  preview() {                        // 写在父类里：每个子类都用这一版
    const text = this.summarize();   // 先拿到完整的摘要
    if (text.length <= 20) return text;
    return text.slice(0, 18) + "...";   // 太长：截下前 18 个字符，再接上 ...
  }
}

class Ad extends Item {              // extends：Ad 是 Item 的一种，Item 的方法它都有
  summarize() {
    return `SALE: ${this.slogan}`;
  }
  preview() {                        // 换成自己的版本……
    return "AD: " + super.preview(); // ……super.preview() 调用的是父类写好的那一版
  }
}

const ad = new Ad();                 // new Ad()：照着 Ad 这个类造一个对象
ad.slogan = "learning Rust is fun";
console.log(ad.summarize());         // SALE: learning Rust is fun
console.log(ad.preview());           // AD: SALE: learning Rus...
```

上面这段 JavaScript 代码做的事：`class Item { … }` 定义了一个叫 `Item`（条目）的类（类是造对象的模板，第 9 章见过），它只有一个方法 `preview()`：先调用 `this.summarize()` 拿到一段文字，存进变量 `text`；不超过 20 个字符（`length` 是这段文字的长度）就把它原样交回；太长就用 `slice(0, 18)` 截下前 18 个字符，再在后面接上 `...`。可是 `Item` 自己没有写 `summarize`，它指望子类来写。

`class Ad extends Item` 定义了子类 `Ad`（advertisement，广告）：`extends` 的意思是“`Ad` 是 `Item` 的一种”，所以 `Item` 的方法它都有。`Ad` 写了自己的 `summarize()`，又写了一个 `preview()`，把继承来的那一版换掉；新版里的 `super.preview()` 调用的是**父类**的 `preview()`。`new Ad()` 照着 `Ad` 这个类造出一个对象，`ad.slogan = …` 给这个对象加上一个属性 `slogan`。所以 `ad.summarize()` 打印 `SALE: learning Rust is fun`，`ad.preview()` 打印的是 `AD: ` 加上截短以后的摘要，也就是 `AD: SALE: learning Rus...`。

Rust 里没有“父类”，也就没有 `super`。trait 里写好的默认方法，类型可以直接用（前面的 `Article`），也可以在 `impl` 块里再写一个同名的，把它换掉：

```rust
// Rust —— 覆盖默认方法；两边共用的逻辑写成一个普通的函数
fn shorten(text: String) -> String {             // 两边共用的逻辑：太长就截短
    if text.chars().count() <= 20 {
        text
    } else {
        let cut: String = text.chars().take(18).collect();
        format!("{cut}...")
    }
}

trait Summary {
    fn summarize(&self) -> String;

    fn preview(&self) -> String {
        shorten(self.summarize())
    }
}

struct Article {
    title: String,
}

struct Ad {
    slogan: String,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("Article: {}", self.title)
    }
}

impl Summary for Ad {
    fn summarize(&self) -> String {
        format!("SALE: {}", self.slogan)
    }

    fn preview(&self) -> String {               // 覆盖：换成自己的版本
        format!("AD: {}", shorten(self.summarize()))
    }
}

fn main() {
    let article = Article { title: String::from("Ownership in five minutes") };
    let ad = Ad { slogan: String::from("learning Rust is fun") };
    println!("{}", article.preview());    // Article: Ownership...
    println!("{}", ad.preview());         // AD: SALE: learning Rus...
}
```

上面这段 Rust 代码做的事：和前面相比，trait 里的 `preview` 把“太长就截短”这件事交给了一个普通的函数 `shorten`，它干的活和上面 JavaScript 里 `Item` 的 `preview()` 一样。`Article` 没有写 `preview`，用的是默认的那一版。`impl Summary for Ad` 里写了一个 `preview`，于是 `Ad` 的 `preview` 换成了这一版：在前面加上 `AD: `，截短的活同样交给 `shorten`。

为什么要绕一下，多出一个 `shorten`？因为 Rust 里没有和 `super.preview()` 对应的写法。trait 不是父类：在 `Ad` 自己的 `preview` 里，不管写 `self.preview()` 还是 `Summary::preview(self)`，找到的都是 `Ad` 这一版自己。它调用自己，自己再调用自己，永远停不下来，最后程序崩溃（编译器会给出一条警告，写着 `cannot return without recursing`，意思是“这个函数不调用自己就返回不了”）。想让两个版本共用一段逻辑，就把这段逻辑写成一个普通的函数，两边都去调用它。

还有一点和继承不一样：`Article` 和 `Ad` 谁也不是谁的子类，它们只是各自实现了同一张清单。TypeScript 的接口里只能写方法签名，不能带函数体，所以要“写一次、大家共用”就得换成类；Rust 的 trait 自己就能带默认方法，任何一个类型只要实现了这个 trait，就直接能用这个方法。

***

## 泛型

前面参数里的 `impl Summary` 是一种简写。完整的写法要给类型参数起名字，和 TypeScript 里的 `T extends …` 是同一个思路（比如 `function f<T extends Summarizable>(item: T)`，读作“`T` 必须符合 `Summarizable`”），而且能做的事更多。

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

结构体也可以带类型参数。`impl` 块要把这些参数再写一遍；而且有的方法可以对类型参数要求得更多，比结构体本身多要一两种本事。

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

### 两个类型参数

`Pair<T>` 只有一个类型参数。空格可以不止一个：每个空格各起一个名字，各自填入一种类型。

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

上面这段 JavaScript 代码做的事：`makeEntry(key, value)` 收两个参数，交回一个对象。`{ key, value }` 是一种简写，意思是“造一个对象：有一个属性叫 `key`，值是变量 `key` 里装的东西；有一个属性叫 `value`，值是变量 `value` 里装的东西”。第一次调用时值是数字 `3`，`price.value * 2` 得到 `6`。第二次调用时值是字符串 `"three"`，`"three" * 2` 算不出数来，结果是 `NaN`（“不是一个数”，第 6 章见过），可程序照常往下跑。

Rust 可以给键和值各留一个空格，并且盯住每个空格里填的是什么类型：

```rust
// Rust —— 键和值各用一个类型参数
use std::fmt::Display;

struct Entry<K, V> {
    key: K,
    value: V,
}

impl<K, V> Entry<K, V> {
    fn new(key: K, value: V) -> Entry<K, V> {
        Entry { key, value }
    }
}

// 这个块要求得更多：K 和 V 都要能打印出来
impl<K: Display, V: Display> Entry<K, V> {
    fn show(&self) -> String {
        format!("{}: {}", self.key, self.value)
    }
}

fn main() {
    let price = Entry::new("apple", 3);       // 这是一个 Entry<&str, i32>
    println!("{}", price.show());             // apple: 3
    // let oops: Entry<&str, i32> = Entry::new("pear", "three");
    // ❌ error[E0308]: mismatched types（value 的位置要的是 i32，拿到的却是 &str）
}
```

上面这段 Rust 代码做的事：`struct Entry<K, V>` 有两个类型参数，字段 `key` 的类型是 `K`，字段 `value` 的类型是 `V`。所以 `Entry<&str, i32>` 的意思是“键是一段文字，值是一个整数”。`Entry::new("apple", 3)` 造出来的正是这一种，`show()` 打印 `apple: 3`。`show` 写在要求 `K` 和 `V` 都能打印的那个 `impl` 块里，两个约束之间用逗号隔开。最后两行被注释掉了：`oops` 的类型写明是 `Entry<&str, i32>`，值的位置却给了一个字符串，编译器报 `E0308`。JavaScript 里相应的这一行要等程序跑起来才悄悄算出一个 `NaN`，这里在编译期就拦住了。

类型参数的名字随便起，习惯上用 `K` 和 `V`（键和值的英文首字母），或者 `A`、`B`、`T`、`U`。每个类型参数还可以有自己的约束：写成 `impl<K: Display, V> Entry<K, V>` 的 `impl` 块，只要求键能打印，对值没有任何要求。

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

`dyn Summary` 的意思是“某个实现了 `Summary` 的类型；具体是哪个，运行时才知道”。在 Rust 里，它是最接近“把 TypeScript 的接口直接当作一个值的类型”的写法。这样的值叫 **trait 对象**。用 trait 对象时，手里拿的不能是值本身，得是一个指向它的东西（这叫隔了一层“间接”）：这里用的是 `Box`，换成引用也可以。原因是编译器不知道它具体多大。

调用一个方法时，由谁来找到该调的是哪段代码，这件事叫**分发**（dispatch）：编译器事先就定好的，叫**静态分发**；要到程序运行的时候才去查的，叫**动态分发**。

| | 泛型、`impl Trait` | `Box<dyn Trait>` |
|---|---|---|
| 具体类型何时确定 | 编译时 | 运行时 |
| 方法调用 | 直接调用，常常被内联 | 通过一张方法表，运行时查表 |
| 一个列表放多种类型 | 不行——每个 `Vec<T>` 只有一种 `T` | 可以 |
| 代价 | 用在很多类型上时程序变大 | 每次调用多一点点开销 |

实际的做法：默认用泛型，也就是静态分发；需要一个地方混合多种类型、或者到底会有哪几种类型要到运行时才知道的时候，才用 `Box<dyn Trait>`，也就是动态分发。

### 混进一个“不会做这件事”的类型

JavaScript 的数组想装什么就装什么。只要每个元素都有某个方法，循环里就能挨个调用——前面说过，这叫鸭子类型。可是只要有一个元素没有这个方法，程序就会在跑到它的那一刻出错。

```js
// JavaScript —— 一个数组里混着放不同种类的对象
const email = { subject: "Homework", message() { return `Mail: ${this.subject}`; } };
const reminder = { text: "buy milk", message() { return `Reminder: ${this.text}`; } };
const photo = { name: "cat.png" };            // 这个对象没有 message 方法

for (const item of [email, reminder]) {
  console.log(item.message());                // 先打印 Mail: Homework，再打印 Reminder: buy milk
}

for (const item of [email, reminder, photo]) {
  // console.log(item.message());             // ❌ TypeError: item.message is not a function（轮到 photo 的那一圈，程序当场崩溃）
}
```

上面这段 JavaScript 代码做的事：`email`、`reminder`、`photo` 是三个对象，里面装的属性各不相同：前两个有 `message()` 方法，`photo` 没有。`for (const item of […])` 是“从数组里一个一个取出元素”的循环，`[…]` 是直接写出来的数组。第一个循环里两个元素都有 `message()`，所以打印两行。第二个循环的数组里多了 `photo`：轮到它时，`item.message` 是 `undefined`（这里没有值），代码却照样加括号去调用，程序当场抛出 `TypeError`，所以这一行只能注释掉。这个错误只有在程序跑到那一刻才会出现。

Rust 把这一步挪到了编译期：

```rust
// Rust —— 不会做清单上的事的类型，进不了这个列表
trait Notify {
    fn message(&self) -> String;
}

struct Email {
    subject: String,
}

struct Reminder {
    text: String,
}

struct Photo {
    name: String,
}

impl Notify for Email {
    fn message(&self) -> String {
        format!("Mail: {}", self.subject)
    }
}

impl Notify for Reminder {
    fn message(&self) -> String {
        format!("Reminder: {}", self.text)
    }
}

// 注意：没有写 impl Notify for Photo

fn main() {
    let email = Email { subject: String::from("Homework") };
    let reminder = Reminder { text: String::from("buy milk") };
    let photo = Photo { name: String::from("cat.png") };
    // let items: Vec<Box<dyn Notify>> = vec![Box::new(email), Box::new(reminder), Box::new(photo)];
    // ❌ error[E0277]: the trait bound `Photo: Notify` is not satisfied（Photo 没有实现 Notify）
    let items: Vec<Box<dyn Notify>> = vec![Box::new(email), Box::new(reminder)];
    for item in &items {
        println!("{}", item.message());    // 先打印 Mail: Homework，再打印 Reminder: buy milk
    }
    println!("{}", photo.name);            // cat.png —— photo 还在，只是它不在这个列表里
}
```

上面这段 Rust 代码做的事：`Email` 和 `Reminder` 都用 `impl Notify for …` 声明过“会做 `Notify` 清单上的事”，所以能装进 `Vec<Box<dyn Notify>>`。`Photo` 没有这样声明过，把被注释掉的那一行放开，编译器就报 `E0277`：`Photo` 没有实现 `Notify`。最后一行说明 `photo` 本身没有问题，它只是进不了这个列表。

再想一个情形：列表是程序运行的时候一项一项攒出来的，要到最后才轮到那个没有 `message` 的对象。JavaScript 要等程序跑到那里才发现问题；Rust 在程序运行之前，就不让这样的东西进到列表里。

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

`headline` 没问题：它返回的具体类型只有一种，就是 `&str`。注释掉的那个 `report` 不行：它想返回 `impl Shout`，可两个分支产生两种不同的类型（`&str` 和整数），编译器报 `E0308`，说 `if` 和 `else` 的类型对不上。要表示“几种类型里的某一种，运行时才决定”，办法就是把 trait 对象装进 `Box`——就像在 TypeScript 里返回一个标注为接口类型的对象。所以后面这个返回 `Box<dyn Shout>` 的 `report` 没问题，`main` 里两次调用分别打印 `RUST!` 和 `42!`。

### 一条要知道的规则：impl 块需要一个自己 crate 里的类型或 trait

只有当 trait 或者类型是在你这个 crate（Rust 的 crate 就相当于 npm 的包：一整个程序，或者一个库）里定义的，你才能写 `impl SomeTrait for SomeType`。你不能给 `String` 实现标准库的 `Display`（trait 和类型都是别人的），也不能给标准库的 `Vec<T>` 加它自己的方法，也就是写在 `impl Vec<T> { … }` 里的方法。这是为了防止两个 crate 给同一个类型定义同一个方法，撞在一起。调换一下就可以：用自己的 trait 去实现别人的类型，前面的 `impl Shout for &str` 就是这么写的。

| 想写的东西 | 例子 | 行不行 |
|---|---|---|
| 自己的 trait，别人的类型 | `impl Summary for String` | 行 |
| 别人的 trait，自己的类型 | `impl Display for Article` | 行 |
| 别人的 trait，别人的类型 | `impl Display for String` | 不行，报 `E0117` |
| 给别人的类型加它自己的方法 | `impl String { … }` | 不行，报 `E0116` |

绕过去的办法有两个。一个是定义一个自己的 trait，再为这个类型实现它（下面的“常见错误”里有例子）；另一个是自己定义一个很小的“新类型”，把外来的类型包在里面，[第 10.1 章 — 泛型约束](ch10-1-generic-constraints.md) 会演示。

### 常见错误

这一章的报错，一个来自泛型，一个来自那条“自己的类型或 trait”的规则。

**错误一：泛型函数里用了某个方法，却忘了写约束**

写泛型函数时很容易忘掉一件事：对你来说 `T` 显然“会打印”，可编译器只知道 `T` 是“随便什么类型”。清单上没写的本事，它一概不认。

```rust,ignore
// Rust —— ❌ 想让 T 自己打印自己，却没告诉编译器“传进来的 T 会打印”
fn show<T>(label: &str, value: T) {
    println!("{}: {}", label, value);
}

fn main() {
    show("count", 42);
}
```

```text
error[E0277]: `T` doesn't implement `std::fmt::Display`
 --> src/main.rs:3:31
  |
3 |     println!("{}: {}", label, value);
  |                   --          ^^^^^ `T` cannot be formatted with the default formatter
  |                   |
  |                   required by this formatting parameter
  |
  = note: in format strings you may be able to use `{:?}` (or `{:#?}` for pretty-print) instead
help: consider restricting type parameter `T` with trait `Display`
  |
2 | fn show<T: std::fmt::Display>(label: &str, value: T) {
  |          +++++++++++++++++++
```

只看箭头和最后那段 `help`。箭头指着 `value`，意思是：`T` 没有实现 `Display`，所以不能用 `{}` 打印。`help` 已经把改法写出来了：`consider restricting type parameter`（考虑限制类型参数），而且还在第 2 行的 `T` 后面补上了 `: std::fmt::Display`。中间那条 `note` 说的是另一条路（改用 `{:?}` 这种给程序员看的打印格式），这里先走 `help` 指的路。

`main` 里明明只传了 `42`，`i32` 当然会打印，为什么还报错？因为编译器检查 `show` 的时候，只看它自己的签名和函数体，不看谁来调用它。`show<T>` 承诺的是“任何类型都行”，而 `println!("{}")` 只接受会打印的类型，这两句话对不上。办法是把承诺改小：

```rust
// Rust —— ✅ 加上约束：告诉编译器“传进来的 T 一定会打印”
use std::fmt::Display;

fn show<T: Display>(label: &str, value: T) {
    println!("{}: {}", label, value);
}

fn main() {
    show("count", 42);        // count: 42
    show("name", "Ada");      // name: Ada
    // show("names", vec![String::from("Ada")]);
    // ❌ error[E0277]: `Vec<String>` doesn't implement `std::fmt::Display`
}
```

加上 `T: Display` 以后，函数体里的 `{}` 就说得通了。新的限制改由调用的人来守：传进来一个不会打印的类型，报错就落在调用的那一行，而不是在函数里面。

**错误二：想给别人的类型加一个自己的方法**

标准库的 `Vec` 用着顺手，很容易冒出一个念头：要是所有 `Vec<String>` 都有一个 `total_length` 方法就好了。于是写了这样一个 `impl` 块：

```rust,ignore
// Rust —— ❌ 想给标准库的 Vec 加一个自己的方法
impl Vec<String> {
    fn total_length(&self) -> usize {
        let mut total = 0;
        for text in self {
            total += text.len();
        }
        total
    }
}

fn main() {
    let words = vec![String::from("Ownership"), String::from("in")];
    println!("{}", words.total_length());
}
```

```text
error[E0116]: cannot define inherent `impl` for a type outside of the crate where the type is defined
 --> src/main.rs:2:1
  |
2 | impl Vec<String> {
  | ^^^^^^^^^^^^^^^^ impl for type defined outside of crate
  |
  = help: consider defining a trait and implementing it for the type or using a newtype wrapper like `struct MyType(ExternalType);` and implement it
  = note: for more details about the orphan rules, see <https://doc.rust-lang.org/reference/items/implementations.html?highlight=orphan#orphan-rules>
```

第一行就是原因：`Vec` 是在别的 crate 里定义的，你不能用 `impl Vec<String> { … }` 给它加方法。后面其实还有一条 `E0599`，说的是第 14 行找不到 `total_length`——上面那个 `impl` 块没被接受，这个方法自然不存在。`help` 那一行很长，给了两条路：定义一个 trait 再为它实现，或者包一层“新类型”。

改法一，定义一个自己的 trait，再为 `Vec<String>` 实现它。自己的 trait 配别人的类型，是允许的：

```rust
// Rust —— ✅ 定义一个自己的 trait，再为 Vec<String> 实现它
trait TotalLength {
    fn total_length(&self) -> usize;
}

impl TotalLength for Vec<String> {
    fn total_length(&self) -> usize {
        let mut total = 0;
        for text in self {
            total += text.len();
        }
        total
    }
}

fn main() {
    let words = vec![String::from("Ownership"), String::from("in")];
    println!("{}", words.total_length());    // 11
}
```

调用时还是写 `words.total_length()`，用起来就像给 `Vec<String>` 加了方法一样。（在方法里，`self` 是指向这个列表的引用，所以 `for text in self` 就是一个一个地取出里面的字符串。）这种专门为了给别人的类型加方法而定义的 trait，常被叫作扩展 trait（extension trait）。改法二就是前面说的“新类型”，第 10.1 章会演示。如果你只是想算出一个结果，最省事的办法是写一个普通函数，比如 `fn total_length(words: &[String]) -> usize`。

### 深入一点：泛型和 trait 对象，代价到底在哪里

> **📖 名词解释**（这一节的新面孔）
> - **字节（byte）**：计量存储空间的小单位。一个英文字母、一个数字通常占一个字节。
> - **`size_of`**：标准库里的一个函数，告诉你“某一种类型的值占多少个字节”。写成 `size_of::<类型>()`。
> - **`&dyn Trait`**：一个借来的 trait 对象。它是指向别人那个值的引用，类型写成“某个会做这张清单上的事的类型”，而不是原来的具体类型。
> - **堆（heap）**：程序运行时才去申请的大仓库。第 7 章讲过。

前面的表里写着：泛型的代价是“用在很多类型上时程序变大”，trait 对象的代价是“每次调用多一点点开销”。这两句话是怎么来的？

> **💡 生活比喻**
> 接着拿遥控器打比方。定做的遥控器只记一件事：它管的是哪台电视。按键一按下去，命令直接送到那台电视上。万能遥控器要多记一件事：除了“管的是哪台电视”，里面还夹着一张纸条，写着“这台电视的按键对照表放在哪”。所以它比定做的厚一倍；每按一下，都要先翻到那张对照表，查出“这个键对应哪个功能”，再把命令送出去。
>
> 对应到程序里：定做的遥控器是普通引用，比如 `&Email`。它管的是哪一种类型，编译的时候就已经知道，所以它只记一件事：东西在哪里。万能遥控器是 trait 对象，比如 `&dyn Notify`：它具体指的是哪一种类型，编译的时候还不知道，所以除了“东西在哪里”，还记着“方法表在哪里”；翻对照表，就是前面说的动态分发。

“厚一倍”这件事可以自己量。`size_of` 能告诉你一种类型的值占几个字节：

```rust
// Rust —— 借来的 trait 对象，以及它里面装着什么
use std::mem::size_of;

trait Notify {
    fn message(&self) -> String;
}

struct Email {
    subject: String,
}

struct Reminder {
    text: String,
}

impl Notify for Email {
    fn message(&self) -> String {
        format!("Mail: {}", self.subject)
    }
}

impl Notify for Reminder {
    fn message(&self) -> String {
        format!("Reminder: {}", self.text)
    }
}

fn main() {
    let email = Email { subject: String::from("Homework") };
    let reminder = Reminder { text: String::from("buy milk") };

    let list: Vec<&dyn Notify> = vec![&email, &reminder];    // 借来的 trait 对象：不装 Box，也不复制
    for item in &list {
        println!("{}", item.message());      // 先打印 Mail: Homework，再打印 Reminder: buy milk
    }

    println!("{}", size_of::<&Email>());       // 8  —— 普通引用只记一件事：东西在哪里
    println!("{}", size_of::<&dyn Notify>());  // 16 —— trait 对象记两件事：东西在哪里、方法表在哪里
}
```

上面这段 Rust 代码做的事：`list` 的类型是 `Vec<&dyn Notify>`，里面装的是“借来的 trait 对象”。`&email` 本来是一个普通引用，放进这个列表时，编译器替它补上了方法表的地址。后面的循环和前面 `Vec<Box<dyn Notify>>` 的写法一模一样。最后两行量出两种引用各占多少：普通引用 `&Email` 是 8 个字节，trait 对象 `&dyn Notify` 是 16 个字节。这是在 64 位电脑上的结果：在那里，一个地址占 8 个字节。32 位电脑的地址小一些，这两个数通常分别是 4 和 8。

`&dyn Notify` 是不装 `Box` 的 trait 对象：它不复制东西，也不去堆上申请地方，只是借用。它适合“借来调用一下就走”的场合。要把它存进一个比当前函数活得更久的结构体，或者列表里的东西没有别的地方放着，才需要 `Box<dyn Trait>`：由这个 `Box` 自己拥有那份东西。

现在可以把两种做法的代价说清楚：

- **泛型（静态分发）**：每一种填进来的类型，编译器都抄一份代码。用到的类型越多，程序越大，编译越慢。好处是每一份代码都确切知道自己面对的是哪种类型：调用的是哪个方法，在编译时就定死了，编译器可以放心地把被调用的那段代码直接抄到调用的地方，也就是内联。
- **trait 对象（动态分发）**：一份代码伺候所有类型，类型再多也不会多抄。代价有三样：每个 trait 对象比普通引用多记一个地址；每调用一次方法，都要先查一遍方法表；编译器事先不知道这一下会落到哪段代码上，像内联这样的优化常常用不上。
- **`Box<dyn Trait>` 比 `&dyn Trait` 多一样**：`Box::new(…)` 要去堆上申请地方。查方法表的办法两者一样，区别只在谁拥有那个值：`&dyn Trait` 是借用，`Box<dyn Trait>` 自己装着。

所以选的时候可以问自己三个问题：

1. 我只是想收“任何会做这件事的类型”，让它们一个一个地传进来？用泛型：参数写 `impl Trait`，或者 `<T: Trait>`。
2. 一个列表或者一个字段里要混着放几种类型，或者有哪几种类型要到运行时才知道？用 `Box<dyn Trait>`；只是借来用一下的话，用 `&dyn Trait`。
3. 只是觉得 trait 对象看起来像 TypeScript 的接口，顺手就用了？换回泛型。写成泛型，编译器才能为每种类型做出那份专门的代码。

最后提醒一句：这些代价一般都不大，先把代码写清楚、写对，再考虑快不快。真正值得留意的是会被调用很多很多次的地方（比如一个大循环的内部）；那里该用泛型，至于到底快多少，要你自己测了才算。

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

<details>
<summary><strong>🏋️ 练习：各种形状的面积</strong>（点击展开）</summary>

**挑战**：定义一个 `Shape` trait，让不同的图形各自算出面积，再把它们装进同一个列表，求出总面积。

1. `Shape` 有一个必需方法 `fn area(&self) -> f64`，和一个默认方法 `fn report(&self) -> String`。默认方法返回 `"Area: "` 加上面积。
2. 为 `Rectangle { width: f64, height: f64 }`（面积是宽乘高）和 `Circle { radius: f64 }`（面积是 `3.14159 * 半径 * 半径`）实现 `Shape`。
3. 覆盖 `Circle` 的 `report`：返回 `"Round shape, area: "` 加上面积，面积用 `{:.2}` 保留两位小数。
4. 写函数 `fn total_area(shapes: &[Box<dyn Shape>]) -> f64`，把列表里所有图形的面积加起来。
5. 在 `main` 里建一个宽 `3.0`、高 `4.0` 的长方形和一个半径 `2.0` 的圆，装进一个 `Vec<Box<dyn Shape>>`。逐个打印 `report()`，再打印总面积（保留两位小数）。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 定义 Shape trait，用 trait 对象把不同的图形装进同一个列表
trait Shape {
    fn area(&self) -> f64;

    fn report(&self) -> String {
        format!("Area: {}", self.area())
    }
}

struct Rectangle {
    width: f64,
    height: f64,
}

struct Circle {
    radius: f64,
}

impl Shape for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        3.14159 * self.radius * self.radius
    }

    fn report(&self) -> String {
        format!("Round shape, area: {:.2}", self.area())
    }
}

fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    let mut total = 0.0;
    for shape in shapes {
        total += shape.area();
    }
    total
}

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

运行它，先打印 `Area: 12`，再打印 `Round shape, area: 12.57`，最后打印 `Total: 24.57`。

**关键要点**：必需方法（`area`）每个类型都要自己写；默认方法（`report`）可以直接用，也可以覆盖。`total_area` 收的是 `&[Box<dyn Shape>]`：一个切片，里面装着 trait 对象，它不需要知道每个图形具体是哪一种。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：只借不拿的泛型函数</strong>（点击展开）</summary>

**挑战**：写一个泛型函数，从列表里找出最大的那一项。它只借用列表，什么都不拿走。

1. 签名是 `fn largest<T: PartialOrd>(items: &[T]) -> Option<&T>`。
2. 列表是空的就返回 `None`。否则先假设第一项最大，再逐项比较，发现更大的就改记它，最后用 `Some(…)` 交回最大那一项的引用。
3. 在 `main` 里用数组 `[3, 9, 4]` 和 `["pear", "fig", "apple"]` 各调用一次，再用一个空的 `Vec<i32>` 调用一次。用 `{:?}` 打印结果。
4. 调用之后，原来的数组和列表还要能用，比如再打印一次 `numbers.len()`。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 泛型函数也可以只借不拿：返回的是列表里最大那一项的引用
fn largest<T: PartialOrd>(items: &[T]) -> Option<&T> {
    if items.is_empty() {
        return None;
    }
    let mut best = &items[0];         // 先假设第一项最大
    for item in items {
        if item > best {              // 发现更大的，就改记它
            best = item;
        }
    }
    Some(best)
}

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

运行它，依次打印 `Some(9)`、`3`、`Some("pear")`、`None`。

**关键要点**：泛型和借用可以一起用。函数收的是切片 `&[T]`，还的是其中一项的引用 `&T`，所以列表一直在调用者手里。约束 `T: PartialOrd` 让函数体里的 `>` 说得通；空列表没有“最大的一项”，所以返回类型是 `Option<&T>`。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：带两个类型参数的结构体</strong>（点击展开）</summary>

**挑战**：写一个带两个类型参数的结构体，再把它的两项对调。

1. 定义 `struct Labeled<Label, Value>`，有两个字段：`label: Label` 和 `value: Value`。
2. 在 `impl<Label, Value> Labeled<Label, Value>` 里写关联函数 `new(label: Label, value: Value)`，再写方法 `fn swap(self) -> Labeled<Value, Label>`，它把两项对调。注意返回类型里两个类型参数也对调了位置。
3. 另写一个 `impl` 块，要求 `Label` 和 `Value` 都实现了 `Display`。里面放方法 `fn describe(&self) -> String`，返回 `(标签, 值)`。
4. 在 `main` 里造出 `Labeled::new("score", 97)`，打印它的 `describe()`；调用 `swap()` 以后再打印一次。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 两个类型参数：对调以后，类型也跟着对调
use std::fmt::Display;

struct Labeled<Label, Value> {
    label: Label,
    value: Value,
}

impl<Label, Value> Labeled<Label, Value> {
    fn new(label: Label, value: Value) -> Labeled<Label, Value> {
        Labeled { label, value }
    }

    fn swap(self) -> Labeled<Value, Label> {
        Labeled { label: self.value, value: self.label }
    }
}

// 这个块要求得更多：Label 和 Value 都要能打印出来
impl<Label: Display, Value: Display> Labeled<Label, Value> {
    fn describe(&self) -> String {
        format!("({}, {})", self.label, self.value)
    }
}

fn main() {
    let item = Labeled::new("score", 97);     // 这是一个 Labeled<&str, i32>
    println!("{}", item.describe());          // (score, 97)
    let swapped = item.swap();                // 这是一个 Labeled<i32, &str>
    println!("{}", swapped.describe());       // (97, score)
}
```

运行它，先打印 `(score, 97)`，再打印 `(97, score)`。

**关键要点**：每个类型参数各填一种类型，`Labeled<&str, i32>` 和 `Labeled<i32, &str>` 是两种不同的类型。`swap` 把两项对调的同时，返回类型也从 `Labeled<Label, Value>` 变成了 `Labeled<Value, Label>`。

</details>
</details>

***
