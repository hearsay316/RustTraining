# Rust 的生命周期与借用 {#rust-lifetime-and-borrowing}

> **你将学到什么：** Rust 的生命周期系统怎样保证引用永远不会悬空——从不用你写的隐式生命周期，讲到要亲手写的显式标注，再讲到让大多数代码不用写标注的三条省略规则。要往下学下一节的智能指针，就得先把这里的生命周期弄懂。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **引用（reference）**：一张写着“东西在那儿”的便签。它不是数据本身，只是指向数据。在 Rust 里，拿着一个引用，就叫借用（borrow）：不拿走值，只是借来看看（`&`），或者借来改一改（`&mut`）。
> - **悬空引用（dangling reference）**：一张过期的便签——它写着的东西已经被扔掉了。照着这样的引用去找，就会出问题。Rust 的生命周期系统就是为了不让它出现。
> - **生命周期（lifetime）**：给“借用关系能维持多久”做的标记，保证借来的东西还在用时不会被主人扔掉。
> - **隐式（implicit）/ 显式（explicit）**：隐式是你不用写出来、编译器自己补上的；显式是你亲手写在代码里的。
> - **生命周期标注（lifetime annotation）**：你亲手写在代码里的生命周期标记，比如 `'a`。它不会让任何值活得更久，只是告诉编译器几个引用之间是什么关系。
> - **生命周期省略（lifetime elision）**：编译器按三条固定的规则，自动替你补上生命周期。有了它，大多数函数都不用写 `'a`。
> - **推断（infer）**：编译器自己想出来，不用你写。
> - **作用域（scope）和丢弃（drop）**：作用域是一个变量有效的代码范围，到包着它的那对花括号 `{ }` 结束为止。变量走到作用域的尽头，它拥有的值就被丢弃（drop），占的内存被收回。

> **💡 生活比喻**
> 你借了同学的笔记本去抄笔记。从你拿走本子，到你用完，这段时间里有一个约定：同学不能把本子扔掉。
>
> 对应到程序里：笔记本是被借用的值，同学是它的主人；抄笔记的你是引用；“从拿走到用完”这段时间，就是生命周期。它要保证的是：借来的东西还在用时，主人不会把它扔掉。

这一节先看几个例子，弄清楚生命周期标注怎么写、怎么读；最后再讲让大多数代码不用写标注的三条省略规则。

- Rust 强制执行这样一条规则：可变引用只能有一个，不可变引用可以有任意多个
    - 引用能活多久，受它的主人约束：拥有这个值的变量，生命周期必须至少和任何一个指向它的引用一样长，也就是说，引用不能比主人活得久。这样的生命周期是隐式的，由编译器自己推断（见 https://doc.rust-lang.org/nomicon/lifetime-elision.html）

先看一段完全不用写标注的代码：

```rust
fn borrow_mut(x: &mut u32) {
    *x = 43;
}
fn main() {
    let mut x = 42;
    let y = &mut x;
    borrow_mut(y);
    let _z = &x; // 允许这样写，因为编译器知道 y 之后不会再被使用
    //println!("{y}"); // 如果取消这一行的注释，就编译不过
    borrow_mut(&mut x); // 允许这样写，因为 _z 没有被使用 
    let z = &x; // 没问题 —— 对 x 的可变借用，在 borrow_mut() 返回之后就结束了
    println!("{z}");
}
```

这段程序最后打印出 `43`：`borrow_mut` 把 `x` 改成了 `43`，而 `z` 借到的是改完以后的 `x`。

要紧的是注释里那几句“为什么允许”。编译器盯着的不是“引用所在的变量还在不在”，而是**这个引用最后一次被用在哪一行**：

- `y` 最后一次被用是在 `borrow_mut(y);`。过了这一行，`y` 对 `x` 的可变借用就结束了，所以接下来 `let _z = &x;` 再借一个只读引用（也就是不可变引用），没问题。
- 要是把 `//println!("{y}");` 这一行放回去，`y` 就会在 `_z` 借到 `x` 之后又被用一次：`y` 的可变借用还没结束，`_z` 的只读借用已经在那儿了。编译器不允许这样，所以编译不过。
- `borrow_mut(&mut x);` 是又一次可变借用 `x`。它也行，因为 `_z` 从那以后再也没有被用过。

> **💡 生活比喻**
> 同学借走你的笔记本抄了一页，抄完把本子合上。哪怕他还没走出教室（变量还在作用域里），本子已经可以借给别人了。
>
> 对应到程序里：笔记本是 `x`；抄笔记的同学是 `y`、`_z` 这些引用；“合上本子”就是引用最后一次被使用。编译器就是这样算的：最后一次用完，这次借用就算结束。

# Rust 的生命周期标注 {#rust-lifetime-annotations}

什么时候需要亲手写标注？先打个比方，再看下面的要点。

> **💡 生活比喻**
> 你向两位同学各借了一本笔记本，又答应了第三个人：“回头我给你看其中一本。”借条怎么写才稳妥？给这几张借条贴上同一个标签，比如 `a`，意思是：这几笔借用算同一批，要在同一段时间里都作数。
>
> 对应到程序里：两本笔记本是两个输入引用；答应给别人的那一本是返回的引用；标签就是 `'a`。它告诉编译器：返回的引用和贴着 `a` 的输入引用绑在一起，只有这些引用都有效的那段时间里，返回值才有效。

- 同时要处理多个生命周期时，就需要显式的生命周期标注
    - 生命周期用 `'` 这个符号表示，后面可以跟任何标识符（identifier），也就是任何名字（`'a`、`'b`、`'static` 等）
    - 编译器搞不清楚引用该活多久的时候，就需要你帮一把
- **常见的情况**：函数要返回一个引用，可它到底是从哪个输入来的呢？

```rust
#[derive(Debug)]
struct Point {x: u32, y: u32}

// 不写生命周期标注的话，这个签名编译不过：
// fn left_or_right(pick_left: bool, left: &Point, right: &Point) -> &Point

// 写上生命周期标注 —— 所有引用共用同一个生命周期 'a
fn left_or_right<'a>(pick_left: bool, left: &'a Point, right: &'a Point) -> &'a Point {
    if pick_left { left } else { right }
}

// 更复杂的情况：几个输入各有不同的生命周期
fn get_x_coordinate<'a, 'b>(p1: &'a Point, _p2: &'b Point) -> &'a u32 {
    &p1.x  // 返回值的生命周期跟着 p1 走，而不是 p2
}

fn main() {
    let p1 = Point {x: 20, y: 30};
    let result;
    {
        let p2 = Point {x: 42, y: 50};
        result = left_or_right(true, &p1, &p2);
        // 这样可以，因为我们在 p2 离开作用域之前就用掉了 result
        println!("Selected: {result:?}");
    }
    // 这样就不行 —— result 引用到的 p2 这时已经没了：
    // println!("After scope: {result:?}");
}
```

怎样读 `left_or_right` 的签名？从左往右看三处：

- 函数名后面的 `<'a>`：先声明一句“这个函数要用到一个生命周期，名字叫 `a`”。
- `left: &'a Point` 和 `right: &'a Point`：两个参数都是指向 `Point` 的引用，都贴着标签 `'a`。
- `-> &'a Point`：返回的也是指向 `Point` 的引用，贴的还是 `'a`。

这样写等于告诉编译器：返回值是从 `left` 或者 `right` 借来的。所以只要返回值还在用，`left` 和 `right` 指着的两个点就不能被扔掉。

`get_x_coordinate` 更复杂一些：两个输入用的是不同的生命周期，`'a` 和 `'b`。它返回的是 `p1` 的 x 坐标（`&p1.x`）。返回值的类型是 `&'a u32`，只贴了 `a` 这个标签，所以返回值只跟 `p1` 绑在一起，和 `p2` 没关系：只要 `p1` 还活着，返回值就能用。

`main` 里的写法要这样理解。`result` 是 `left_or_right` 返回的引用。编译器只认函数签名，而签名说“返回值可能来自 `p2`”。`p2` 在内层花括号结束的时候就被丢弃了，所以 `result` 只能在那之前用：`println!("Selected: {result:?}");` 写在花括号里面，可以；挪到花括号外面就不行。哪怕你一眼看出 `pick_left` 是 `true`、返回的其实是 `p1`，也没用——编译器不看函数里面是怎么写的，只看签名。

程序打印出来的是 `Selected: Point { x: 20, y: 30 }`。

# Rust 的生命周期标注

数据结构里如果存了引用，也需要写生命周期标注。

> **💡 生活比喻**
> 一本通讯录，每一页都记着“某个人住在哪儿”。只要这本通讯录还有人翻，这些房子就不能拆。所以通讯录的封面上要写清楚：里面登记的是哪一批地址。
>
> 对应到程序里：通讯录是结构体 `Lookup`；每一页记的地址，是存在 `HashMap` 里的引用；封面上的那句话，就是 `Lookup` 名字后面的 `<'a>`。

> **📖 名词解释**
> - **`HashMap`**：一本“键 → 值”的查找表。给一个键，查出对应的值。`HashMap::new()` 新建一本空表，`insert(键, 值)` 往里添一条。
> - **字段（field）**：结构体里的一项，比如 `Lookup` 里的 `map`。
> - **`#[derive(Debug)]`**：让这个类型可以用 `{:?}` 的格式打印出来。

```rust
use std::collections::HashMap;
#[derive(Debug)]
struct Point {x: u32, y: u32}
struct Lookup<'a> {
    map: HashMap<u32, &'a Point>,
}
fn main() {
    let p = Point{x: 42, y: 42};
    let p1 = Point{x: 50, y: 60};
    let mut m = Lookup {map : HashMap::new()};
    m.map.insert(0, &p);
    m.map.insert(1, &p1);
    {
        let p3 = Point{x: 60, y:70};
        //m.map.insert(3, &p3); // 编译不过
        // p3 在这里被丢弃，但 m 还会继续活着
    }
    for (k, v) in m.map {
        println!("{v:?}");
    }
    // m 在这里被丢弃
    // p1 和 p 在这里被丢弃，先 p1，后 p
} 
```

`struct Lookup<'a>` 名字后面的 `<'a>`，和函数名后面的 `<'a>` 是一个意思：声明一个生命周期。字段 `map: HashMap<u32, &'a Point>` 说明这本查找表里存的是指向 `Point` 的引用，都贴着标签 `'a`。编译器由此知道：只要 `m` 还在用，被它指着的那些 `Point` 就不能被扔掉。

所以被注释掉的那一行 `m.map.insert(3, &p3);` 编译不过：`p3` 在内层花括号结束的时候就被丢弃了，而 `m` 还要活下去——后面还要靠它循环打印。真让它存进去，`m` 里就会留着一张指向“已经没了的东西”的便签。

最后的 `for` 循环把 `m.map` 里的每个值 `v` 都打印出来，一共打印两个点。

# 练习：第一个单词与生命周期

🟢 **入门** —— 动手练一练生命周期省略规则

写一个函数 `fn first_word(s: &str) -> &str`，让它返回一段文字里按空白切开之后的第一个单词。想一想：这个函数为什么不用写显式的生命周期标注也能编译通过（提示：省略规则第 1 条和第 2 条）。

先自己动手写一写，再展开看答案。

<details><summary>参考答案（点击展开）</summary>

```rust
fn first_word(s: &str) -> &str {
    // 编译器会套用省略规则：
    // 规则 1：输入的 &str 得到生命周期 'a → fn first_word(s: &'a str) -> &str
    // 规则 2：只有一个输入生命周期 → 输出沿用同一个 → fn first_word(s: &'a str) -> &'a str
    match s.find(' ') {
        Some(pos) => &s[..pos],
        None => s,
    }
}

fn main() {
    let text = "hello world foo";
    let word = first_word(text);
    println!("First word: {word}");  // "hello"
    
    let single = "onlyone";
    println!("First word: {}", first_word(single));  // "onlyone"
}
```

</details>

> **📖 名词解释**
> - **`&str`**：借来的一段文字。
> - **切片（slice）**：从一串东西里借来的一段连续的部分，比如一段文字里从头到某个位置的那一段。它自己不存数据，只是指向原来那份数据里的一段。
> - **`match`**：按“是哪一种情况”分别处理的写法。`s.find(' ')` 去找第一个空格：找到了，给出 `Some(pos)`（位置是 `pos`）；没找到，给出 `None`。
> - **`&s[..pos]`**：从文字开头取到 `pos` 这个位置之前，得到的一段。

# 练习：用生命周期把切片存进结构体 {#exercise-slice-storage-with-lifetimes}

🟡 **进阶** —— 第一次亲手写生命周期标注
- 建一个结构体，用来存放指向 ```&str``` 切片的引用
    - 先建一个很长的 ```&str```，再从它上面切出几段，把指向这些切片的引用存进结构体里
    - 写一个函数，接收这个结构体，把里面存的切片返回出来

```rust
// TODO：建一个结构体，用来存放指向一个切片的引用
struct SliceStore {

}
fn main() {
    let s = "This is long string";
    let s1 = &s[0..];
    let s2 = &s[1..2];
    // let slice = struct SliceStore {...};
    // let slice2 = struct SliceStore {...};
}
```

<details><summary>参考答案（点击展开）</summary>

```rust
struct SliceStore<'a> {
    slice: &'a str,
}

impl<'a> SliceStore<'a> {
    fn new(slice: &'a str) -> Self {
        SliceStore { slice }
    }

    fn get_slice(&self) -> &'a str {
        self.slice
    }
}

fn main() {
    let s = "This is a long string";
    let store1 = SliceStore::new(&s[0..4]);   // "This"
    let store2 = SliceStore::new(&s[5..7]);   // "is"
    println!("store1: {}", store1.get_slice());
    println!("store2: {}", store2.get_slice());
}
// 输出：
// store1: This
// store2: is
```

</details>

> **📖 名词解释**
> - **`impl`**：给一个类型写方法（函数）的地方。
> - **`Self`**：在 `impl` 里面代指“这个类型自己”，这里就是 `SliceStore<'a>`。
> - **`&s[0..4]`**：从 `s` 的开头取到第 4 个字符之前，得到的一个切片。`"This is a long string"` 的前 4 个字符是 `This`，第 5、6 个字符是 `is`。

参考答案里三处 `'a` 要这样看：

- `struct SliceStore<'a>`：结构体里存了一个引用 `slice: &'a str`，所以结构体名字后面要声明 `<'a>`。
- `impl<'a> SliceStore<'a>`：给这个带生命周期的结构体写方法，也要把 `<'a>` 带上。
- `fn get_slice(&self) -> &'a str`：返回的引用贴的还是 `'a`，意思是“交还出去的切片，能用的时间和当初存进来的那段文字一样长”。

---

## 深入讲讲生命周期省略规则 {#lifetime-elision-rules-deep-dive}

C 程序员常常会问：“生命周期既然这么重要，为什么大多数 Rust 函数里看不到 `'a` 这样的标注？”答案是**生命周期省略**（lifetime elision）——编译器按三条确定不变的规则（deterministic，每次套用的结果都一样），自动把生命周期推断出来。

> **💡 生活比喻**
> 平时说话，我们常常把主语省掉：“吃饭了吗？”没有人会听不懂，因为听的人会按习惯把“你”补上。省掉的部分并不是不存在，只是大家约好了不用说出来。
>
> 生命周期省略也是这样：你没写的 `'a` 并不是没有，只是编译器按三条固定的规则替你补上了。规则补不全的时候，它才要你亲手写。
>
> 对应到程序里：省掉的主语是没写的 `'a`；听的人按习惯补上主语，是编译器套用省略规则；那个“习惯”，就是下面这三条规则。

> **📖 名词解释**
> - **函数签名（function signature）**：函数开头那一行，写着函数叫什么、接收哪些参数、返回什么类型，比如 `fn first_word(s: &str) -> &str`。
> - **输入 / 输出**：这里说的输入是函数的参数，输出是函数的返回值。“输入引用”是参数里的引用，“输出引用”是返回值里的引用。
> - **`&self` / `&mut self`**：写在方法（放在 `impl` 里的函数）的参数位置上，代表“调用这个方法的那个值自己”。`&self` 是把它借来看看，`&mut self` 是借来改一改。

### 三条省略规则

Rust 编译器把这三条规则**按顺序**套用到函数签名上。三条都套完以后，如果所有输出引用的生命周期都确定下来了，就不需要写任何标注。

```mermaid
flowchart TD
    A["带引用的<br/>函数签名"] --> R1
    R1["规则 1：每个输入<br/>引用各有一个<br/>自己的生命周期<br/><br/>fn f(&amp;str, &amp;str)<br/>→ fn f&lt;'a,'b&gt;(&amp;'a str,<br/>&amp;'b str)"]
    R1 --> R2
    R2["规则 2：如果恰好只有<br/>一个输入生命周期，<br/>就把它分给<br/>所有输出<br/><br/>fn f(&amp;str) → &amp;str<br/>→ fn f&lt;'a&gt;(&amp;'a str)<br/>→ &amp;'a str"]
    R2 --> R3
    R3["规则 3：如果有一个<br/>输入是 &amp;self 或<br/>&amp;mut self，就把<br/>它的生命周期分给<br/>所有输出<br/><br/>fn f(&amp;self, &amp;str) → &amp;str<br/>→ fn f&lt;'a&gt;(&amp;'a self, &amp;str)<br/>→ &amp;'a str"]
    R3 --> CHECK{{"所有输出<br/>的生命周期<br/>都确定了吗？"}}
    CHECK -->|是| OK["✅ 不需要<br/>标注"]
    CHECK -->|否| ERR["❌ 编译错误：<br/>必须手工<br/>标注"]
    
    style OK fill:#91e5a3,color:#000
    style ERR fill:#ff6b6b,color:#000
```

这张图从上往下读：

1. 最上面的框是“带引用的函数签名”。
2. 箭头表示“接下来”：先套规则 1，再套规则 2，最后套规则 3。每个框的上半截是规则本身，下半截是套用前后的例子。
3. 最后问一句：“所有输出的生命周期都确定了吗？”答“是”，就不需要标注（标着 ✅ 的框）；答“否”，就是编译错误，必须手工标注（标着 ❌ 的框）。

三条规则，用大白话说一遍：

- **规则 1**：每个输入引用，各分到一个自己的生命周期。
- **规则 2**：输入里恰好只有一个生命周期时，把它分给所有输出。
- **规则 3**：有一个输入是 `&self` 或 `&mut self` 时，把它的生命周期分给所有输出。

### 逐条规则看例子

**规则 1** —— 每个输入引用各得到一个自己的生命周期参数：

```rust
// 你写的是：
fn first_word(s: &str) -> &str { ... }

// 套用规则 1 之后，编译器看到的是：
fn first_word<'a>(s: &'a str) -> &str { ... }
// 只有一个输入生命周期 → 接着套用规则 2
```

**规则 2** —— 只有一个输入生命周期时，把它传给所有输出：

```rust
// 套用规则 2 之后：
fn first_word<'a>(s: &'a str) -> &'a str { ... }
// ✅ 所有输出的生命周期都确定了 —— 不用写标注！
```

**规则 3** —— `&self` 的生命周期传给输出：

```rust
// 你写的是：
impl SliceStore<'_> {
    fn get_slice(&self) -> &str { self.slice }
}

// 套用规则 1 和规则 3 之后，编译器看到的是：
impl SliceStore<'_> {
    fn get_slice<'a>(&'a self) -> &'a str { self.slice }
}
// ✅ 不用写标注 —— 输出用的是 &self 的生命周期
```

**省略不了的时候** —— 你就必须写标注：

```rust
// 有两个输入引用，又没有 &self → 规则 2 和规则 3 都用不上
// fn longest(a: &str, b: &str) -> &str  ← 这样编译不过

// 修法：告诉编译器，输出的引用是从哪个输入借来的
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}
```

`longest` 返回的是 `a` 或者 `b`，两个都有可能，规则 2 和规则 3 都帮不上忙。写上 `'a` 以后，就是告诉编译器：返回值和这两个输入共用同一个生命周期。

### C 程序员脑中的模型

在 C 语言里，每个指针都是各管各的：它指向哪一块分配来的内存，全靠程序员自己在心里记着，编译器完全相信你。到了 Rust，生命周期让这件事变得**写明白、由编译器核对**：

| C | Rust | 会发生什么 |
|---|------|-------------|
| `char* get_name(struct User* u)` | `fn get_name(&self) -> &str` | 规则 3 把标注省掉了：输出借的是 `self` |
| `char* concat(char* a, char* b)` | `fn concat<'a>(a: &'a str, b: &'a str) -> &'a str` | 必须写标注 —— 有两个输入 |
| `void process(char* in, char* out)` | `fn process(input: &str, output: &mut String)` | 没有输出引用 —— 不需要生命周期 |
| `char* buf; /* who owns this? */` | 生命周期写错了就编译报错 | 编译器能抓住悬空指针 |

> **💡 生活比喻**
> C 语言像一个人自己管仓库：每件东西借给了谁，全靠你脑子里记，没人来查账。Rust 像多了一个查账的：每笔借用都写在单子上，而且在程序还没跑起来之前（编译期），他就一笔一笔核对，对不上的不放行。
>
> 对应到程序里：仓库里的东西是分配来的内存；单子上的借用记录就是生命周期；查账的人是编译器。

> **📖 名词解释**
> - **指针（pointer）**：一张记着“东西放在哪儿”的地址条。C 语言里 `char*` 是指向字符的指针，`struct User*` 是指向一个 `User` 结构体的指针；`void` 表示函数不返回任何值。
> - **分配（allocation）**：在内存里给数据找一块地方放。
> - **悬空指针（dangling pointer）**：指向一块已经被释放（还回去了）的内存的指针。照着它去读写，就会出错。

表里四行的意思：

- 第 1 行：C 语言写 `char* get_name(struct User* u)`，换成 Rust 是方法 `fn get_name(&self) -> &str`。输出借的是 `self`，规则 3 正好管这种情况，标注就省掉了。
- 第 2 行：C 语言写 `char* concat(char* a, char* b)`，换成 Rust 是 `fn concat<'a>(a: &'a str, b: &'a str) -> &'a str`。有两个输入，必须写标注。
- 第 3 行：C 语言写 `void process(char* in, char* out)`，换成 Rust 是 `fn process(input: &str, output: &mut String)`。返回值里没有引用，所以不需要生命周期。
- 第 4 行：C 语言里只有一句 `char* buf;`，谁也说不清这块内存归谁管（代码里的注释问的就是“这个归谁管？”）。在 Rust 里，生命周期写错了直接就是编译错误：悬空指针在编译的时候就被编译器抓住了。

### `'static` 生命周期

`'static` 的意思是：这个引用在**程序运行的整个期间**都有效。它相当于 C 语言里的全局变量或者字符串字面量：

```rust
// 字符串字面量永远是 'static —— 它们存放在可执行文件里只读的那一块
let s: &'static str = "hello";  // 相当于 C 语言里的：static const char* s = "hello";

// 常量也是 'static
static GREETING: &str = "hello";

// 在启动线程时用到的 trait 约束里很常见：
fn spawn<F: FnOnce() + Send + 'static>(f: F) { /* ... */ }
// 这里的 'static 的意思是：“闭包不能借用任何局部变量”
// （要么把它们移进来，要么只用 'static 的数据）
```

> **💡 生活比喻**
> 校门口的校训牌，从开学挂到放假，一直在那儿；同学自己带来的海报，那个同学一毕业就得撕下来。
>
> 对应到程序里：校训牌是 `'static` 的数据，程序运行期间从头到尾都在；同学的海报是局部变量，它所在的作用域一结束就没了。所以要求 `'static` 的地方不能借用局部变量：要么把东西整个搬进去，要么只用校训牌那样“全程都在”的数据。

> **📖 名词解释**
> - **字符串字面量（string literal）**：直接写在代码里、用双引号括起来的一段文字，比如 `"hello"`。
> - **全局变量（global variable）**：写在所有函数外面、程序运行的整个期间都在的变量。
> - **只读区（read-only section）**：可执行文件里专门放“只许看、不许改”的数据的那一块。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。启动（spawn）线程，就是再叫一个工人来干活。
> - **trait 约束（trait bound）**：写在尖括号里的条件，规定“传进来的类型必须具备哪些能力”。trait 是能力清单：规定“会做哪些事”。
> - **`FnOnce()` 和 `Send`**：两张能力清单。`FnOnce()` 说的是“它是一个能调用的小函数”，`Send` 说的是“它可以交给别的线程带走”。
> - **`move`**：让闭包把它用到的变量整个搬进自己身体里，而不是借。

`fn spawn<F: FnOnce() + Send + 'static>(f: F)` 这种写法，在启动线程的函数里很常见。它接收一个闭包 `f`，尖括号里的 `F: FnOnce() + Send + 'static` 是给 `F` 定的三个条件：能调用、能交给别的线程带走、是 `'static` 的。最后这一条的意思，就是注释里说的：这个闭包不能借用任何局部变量。

### 练习：预判能不能省略

🟡 **进阶**

对下面每一个函数签名，先预判：编译器能不能把生命周期省略掉？如果不能，就补上必要的标注。

```rust
// 1. 编译器能省略吗？
fn trim_prefix(s: &str) -> &str { &s[1..] }

// 2. 编译器能省略吗？
fn pick(flag: bool, a: &str, b: &str) -> &str {
    if flag { a } else { b }
}

// 3. 编译器能省略吗？
struct Parser { data: String }
impl Parser {
    fn next_token(&self) -> &str { &self.data[..5] }
}

// 4. 编译器能省略吗？
fn split_at(s: &str, pos: usize) -> (&str, &str) {
    (&s[..pos], &s[pos..])
}
```

先自己判断、动手补一补，再展开看答案。

<details><summary>参考答案（点击展开）</summary>

```rust,ignore
// 1. 能 —— 规则 1 给 s 一个 'a，规则 2 把它传给输出
fn trim_prefix(s: &str) -> &str { &s[1..] }

// 2. 不能 —— 有两个输入引用，又没有 &self。必须写标注：
fn pick<'a>(flag: bool, a: &'a str, b: &'a str) -> &'a str {
    if flag { a } else { b }
}

// 3. 能 —— 规则 1 给 &self 一个 'a，规则 3 把它传给输出
impl Parser {
    fn next_token(&self) -> &str { &self.data[..5] }
}

// 4. 能 —— 规则 1 给 s 一个 'a（只有一个输入引用），
//    规则 2 把它传给两个输出。两个切片都是从 s 借来的。
fn split_at(s: &str, pos: usize) -> (&str, &str) {
    (&s[..pos], &s[pos..])
}
```

</details>
