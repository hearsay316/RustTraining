## 深入探究：生命周期

> **你将学到什么：** 生命周期解决的是什么问题；怎样读懂 `<'a>` 这样的标记；让你可以不写标记的三条规则；怎样把一个引用存进结构体；`'static` 到底是什么意思。
>
> **难度：** 🔴 高级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **生命周期（lifetime）**：一个引用“保证有效”的那段程序，也就是从借来到归还之间的那段代码。它指的是程序里的一段范围，不是钟表上的一段时间。
> - **引用（reference）**：一张“指路牌”，上面写着“东西在那里”。它本身不是东西，所以只有东西还在的时候它才有意义。
> - **标记（annotation）**：写在代码里、给编译器看的一条说明。这一章说的是生命周期标记（lifetime annotation）：写在 `&` 后面的 `'a`，用来说明几个引用的生命周期是什么关系。
> - **作用域（scope）**：一对花括号包住的范围。变量从声明的地方开始，到右花括号结束。
> - **丢弃（drop）**：一个值的主人离开作用域时，这个值被清理掉、内存被收回。
> - **`'a`**：给一段生命周期起的名字，读作“lifetime a”或者直接叫它“撇号 a”。
> - **`'static`**：整个程序从头到尾那么长的生命周期。
> - **悬垂引用（dangling reference）**：指向一块已经被释放的内存的引用，就像一张写着“东西在已拆除的 3 号柜”的便条。

引用只在它指向的值还存在的时候才有效。JavaScript 从来不用你操心这件事，因为垃圾回收器会让每个值活到“再也没有东西够得着它”为止。Rust 没有垃圾回收器，所以得由你和编译器一起证明：没有任何引用比它指向的值活得更久。这个证明就是用**生命周期**写出来的。

先打个比方。

> **💡 生活比喻**
> 你向同学借了一本笔记本，抄了其中一页的页码：“第 12 页在某某笔记本上”。第二天同学把笔记本带回家了，你手里的“第 12 页”就指了个空——这就是悬垂引用。JavaScript 的做法是：只要你那张页码条还在，同学的笔记本就一直留在教室里不许带走（垃圾回收器干的）。Rust 的做法是：借的时候就说清楚“这本笔记本至少留到什么时候”，你用页码条的那段时间不能超过它——这就是生命周期标记。
>
> 对应到程序里：笔记本是值；页码条（一张指路牌）是引用；“至少留到什么时候”就是生命周期。

### 进阶：生命周期到底在管什么

这一章开头一下子给了好几个名词：生命周期、引用、标记、悬垂引用。先把它们放一放。这一节用最简单的话，只说一件事：生命周期到底在管什么。

它只管一条规矩。第 7 章“借用的两条规则”的第二条，原话是：

> 引用不能比它指向的值活得更久。

用这一章的词说一遍。引用是指路牌。它指向的值，是主人手里的东西。主人离开作用域，东西就被丢弃。所以这条规矩也可以说成：**东西被丢弃以后，指着它的指路牌也不能再用。**

什么叫“活得更久”？先说“活着”是什么意思。一个引用从借来，到最后一次用完，中间经过的那段代码，就是它的生命周期。它说的是代码里的一段范围，不是钟表上的时间。

一个引用用上二十行，也没有关系，只要它的主人一直在。出错的是另一种情况。主人都被丢弃了，它还在用。这就叫引用比它的主人活得久。

下面用一个函数，看“活得久”是什么样子。

第 7 章讲过函数怎样把东西交出来。JavaScript 的函数交出的是便条。看这一段。`makeCart` 是“造购物车”，`mine` 是“我的”：

```js
// JavaScript —— 函数交出一张便条，数组一直活着
function makeCart() {
  const cart = ["apple", "bread"];
  return cart;
}
const mine = makeCart();
console.log(mine);          // [ 'apple', 'bread' ]
```

上面这段 JavaScript 代码做的事：`makeCart` 在函数里造了一个购物车数组。它用 `return` 把 `cart` 交出来。交出来的是便条，不是数组本身。函数结束了，外面的 `mine` 还拿着这张便条。只要还有便条指着数组，垃圾回收器就不收它。所以在第 7 行打印它，什么问题都没有。这里说的行号，把代码框第一行的注释算进去了。注释可以不打，不打的话行号各减 1。这一节下面的行号都这样数。

Rust 里，函数里造的东西想交出来，得交东西本身。只交指路牌不行。第 7 章“函数交出来的值，也是交给你”那一节的 `make_cart`，就是对的写法。它最后一行写的是 `cart`，交出的是 `Vec` 本身。

下面换一样东西做例子。购物车换成一段文字，后面把它想成一本“书”。道理一样。函数名也换成 `make`，它是“造”。现在故意写错：让函数只交出一张指路牌：

```rust,ignore
// Rust —— ❌ 想把 s 的引用交出去，可 make 一结束 s 就被丢弃
fn make() -> &String {
    let s = String::from("hi");
    &s
}

fn main() {
    println!("{}", make());
}
```

这段代码做的事，逐行看。行号的数法和上面一样。

- 第 2 行是函数的签名。签名是函数自己的第一行，不是代码框的第一行。它写着函数收什么、交回什么。`-> &String` 说的是：交回来的是一个 `String` 的引用。
- 第 3 行在函数里造出一个 `String`，起名叫 `s`。在函数里面声明的变量，叫**局部变量**。
- 第 4 行是 `&s`，也就是 `s` 的引用。它在函数的最后一行，没写分号。这是把它交出去。
- 第 8 行调用 `make`，把交回来的东西交给 `println!` 去打印。

第 7 章把函数比作一个要搬走的同学。这里接着用这个比方，往下多想一步。

> **💡 生活比喻**
> 函数像一个要搬走的同学。他手里的东西，搬走时就全扔了。第 7 章说，他想把一本书留给你，就得在搬走之前把书交到你手上。
>
> 这一次他没把书交给你。他只塞给你一张指路牌，上面写着“书在我家书架第 3 格”，然后人就搬走了。指路牌还在你手里。你照着它去找，那个位置已经空了。
>
> 对应到程序里：
>
> - 要搬走的同学，是函数 `make`。
> - 同学手里的书，是局部变量 `s`。
> - 把书交到你手上，是交出 `String` 本身。
> - 只塞给你一张指路牌，是交出 `&s`，也就是 `s` 的引用。
> - 同学搬走，是函数结束，`s` 被丢弃。
> - 你手里的指路牌，是外面还拿着的那个引用。

电脑里也是这样。函数一结束，`s` 占的那块内存就被收回去了。现实和电脑有一点不一样。现实里，你走到他家，会看见书架空了，就知道书没了。电脑不会先看一眼。要是没人拦着，程序还会按指路牌上写的位置去找。找到的已经不是原来的东西。

这种指着空位置的引用，这一章开头叫它**悬垂引用**。Rust 不让它出现。拦着它的，是编译器。

编译器要看两件事：每个引用最后一次用在哪儿，它的主人什么时候被丢弃。主人先丢弃，引用还在用，它就拦下来。

大多数时候，编译器自己就能确认。第 7 章那些借用的例子，你什么标记都没写，编译器全查完了。

上面那段写错的 `make`，编译器也拦住了。它的报错里会提到“少了一个标记”。可这里加 `'a` 也没有用。`s` 是函数里造的，函数一结束它就没了。外面没有一个活着的主人可借。所以别去想标记，去想怎么交：不交引用，交东西本身。

什么时候才真的要你写 `'a`？在编译器只看函数的签名、看不到函数里面的时候。编译器检查调用这个函数的代码时，只看签名，不进去看函数里面。

比如一个函数收两个引用，交回一个引用。交回的那个借的是哪一个的？签名上没写。编译器不知道该去查哪个主人。这时候要你帮忙：在签名里写标记。这一章用的标记是 `'a`，读作“撇号 a”。

同一个 `'a` 写在几个引用旁边，意思就是：这几个引用算一拨，一起到期。这几个引用一起到期的时刻，按最早被丢弃的那个主人算。下一节“生命周期回答的问题”，讲的就是这样一个函数。

什么时候写 `'a`，什么时候不写，各记一句：

- 要写 `'a`：函数收两个引用，交回其中一个，分不清借的是谁。
- 不写 `'a`：要交回的东西是在函数里造的。函数一结束，它就被丢弃了，没有可借的主人。这时改成交东西本身。

还有一件事要记住。标记不会让任何东西多活一行代码。它只是告诉编译器，哪个引用跟着哪个主人。主人什么时候被丢弃，还是所有权规则说了算。

> **📖 名词解释**（这一节的词）
> - **局部变量**：在一个函数里面声明的变量。它只在函数里面活着，函数一结束就被丢弃。
> - **生命周期（大白话）**：一个引用从借来到最后一次用完，中间经过的那段代码。它是一段代码范围，不是钟表上的时间。
> - **悬垂引用**：指着一块已经被收回的内存的引用。东西没了，指路牌还在。
> - **比主人活得久**：主人都被丢弃了，引用还在用。引用用了多少行不要紧，要紧的是不能越过主人被丢弃的地方。

最后说 `make` 该怎样改。别交指路牌，交书。要改两处。把签名里的 `&String` 换成 `String`，再把第 4 行的 `&s` 换成 `s`。这样交出的就是东西本身。改好的代码，在这一章后面的“进阶：这一章常见的两个报错”的报错一里。编译器对这段写错的代码说什么，也在那里。

### 生命周期回答的问题

> **📖 名词解释**（这一节的词）
> - **签名（signature）**：函数的第一行，写着函数叫什么、收什么、返回什么。第 1 章讲过。

先看一个函数：它有两个参数，返回其中的一个。

```js
// JavaScript —— 返回参数的一部分，永远不会出问题
function longerText(a, b) {
  return a.length >= b.length ? a : b;
}
console.log(longerText("a long string", "short"));    // a long string
```

上面这段 JavaScript 代码做的事：函数 `longerText` 收到两个字符串 `a` 和 `b`。`a.length >= b.length ? a : b` 读作“`a` 不比 `b` 短吗？是，就交回 `a`；不是，就交回 `b`”（`length` 是字符串的长度，也就是有几个字符）。所以它比较两个字符串哪个更长，把更长的那个返回出去。因为 JavaScript 里字符串的值由垃圾回收器保管，所以返回出去的永远是完整、有效的东西，不用考虑它“从哪里来”。

同样的函数，写成 Rust 就报错了：

```rust
// Rust —— 编译器看不出返回值借的是哪个参数
// fn longer(a: &str, b: &str) -> &str {
//     if a.len() >= b.len() { a } else { b }
// }
```

```text
error[E0106]: missing lifetime specifier
1 | fn longer(a: &str, b: &str) -> &str {
  |              ----     ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say
          whether it is borrowed from `a` or `b`
```

返回值是一个 `&str`（对一个字符串的引用），所以它一定是从某处借来的：不是借 `a` 的，就是借 `b` 的。在调用这个函数的地方，编译器要检查“这个被借的主人，在结果还在使用期间一直活着”——可是光看签名，它不知道该去查哪一个。生命周期标记补上的就是这条信息。

### 读懂标记

```rust
// Rust —— 意思是“只有两个参数都还活着时，返回值才有效”
fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    let long = String::from("a long string");
    let result = longer(long.as_str(), "short");
    println!("{result}");        // a long string
}
```

`'a` 是给程序中一段范围起的名字，叫一个**区域**。这个签名说的是：“`a`、`b` 和返回值共用同一个区域 `'a`”。落到实际使用上，就是调用者必须让两个参数在它使用返回值的整个期间都保持有效，因为返回值指的可能是它们当中的任何一个。

有两件事值得记住：

- 标记不改变任何值能活多久。它只是**描述**一种关系，好让编译器能检查每一次调用。
- 生命周期本来就在每个引用身上。只有编译器没法从代码里推断出来的时候，你才需要把它写出来。

下面就是这个标记拦下来的情况：返回值在 `short`（它可能的主人之一）被丢弃之后还在使用。

```rust,ignore
// Rust —— 返回值比它可能借用的一方活得更久
fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    let long = String::from("a long string");
    let result;
    {
        let short = String::from("short");
        result = longer(long.as_str(), short.as_str());   // ❌ `short` does not live long enough
    }                                                       // `short` 在这里被丢弃
    println!("{result}");                                    // 之后还在用 —— 不允许
}
```

```text
error[E0597]: `short` does not live long enough
10 |         result = longer(long.as_str(), short.as_str());
   |                                        ^^^^^ borrowed value does not live long enough
11 |     }
   |     - `short` dropped here while still borrowed
12 |     println!("{result}");
   |                ------ borrow later used here
```

这一次函数恰好返回的是 `long`，所以其实什么都不会出错。但编译器检查的是签名，不是具体的数据，而签名说的是“返回值可能是借 `short` 的”。

> **💡 生活比喻**
> 这就像填表格：表上写着“笔记本的出借人可能是甲，也可能是乙”。那么管理员必须要求甲和乙两个人都把笔记本留到你还回来为止，不能因为你这次其实借的是甲的，就放乙回家。
>
> 对应到程序里：签名里两个参数都标了 `'a`，所以两个参数都要活到返回值用完为止。

### 让你不用写标记的三条规则

大多数带引用的函数根本不需要写标记，因为编译器会自动填上最合理的那个选择。它用的是三条规则：

1. 每一个引用参数，各有一个自己的新生命周期。
2. 如果恰好只有一个引用参数，返回类型里的每个引用都用它的生命周期。
3. 如果有好几个引用参数，而其中一个是 `self`（在方法里），返回类型里的每个引用都用 `self` 的生命周期。

```rust
// Rust —— 两个签名，编译器自己就能补全
struct User {
    name: String,
}

// 规则 2：只有一个引用参数，所以返回值借的是它
fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}

impl User {
    // 规则 3：方法的返回值借的是 self
    fn announce(&self, greeting: &str) -> &str {
        println!("{greeting}, {}!", self.name);
        &self.name
    }
}

fn main() {
    let user = User { name: String::from("Ada Lovelace") };
    let word = first_word(&user.name);
    println!("{word}");                     // Ada
    let name = user.announce("Hello");      // Hello, Ada Lovelace!
    println!("{name}");                     // Ada Lovelace
}
```

上面这段 Rust 代码做的事：`first_word` 取出一段文字的第一个单词——`split_whitespace` 按空白切开，`next()` 拿到第一块；它借的是传进来的 `text`，因为只有一个引用参数，所以不用写标记。`announce` 是 `User` 的方法，它先打印一句问候，再返回对 `self.name` 的引用；按规则 3，返回值借的是 `self`，也不用写。

`longer` 有两个引用参数，又没有 `self`，三条规则一条都用不上——所以它才成了教科书里“亲手写 `<'a>`”的标准例子。

### 把引用存进结构体

一个结构体如果存着引用，也必须写出生命周期，因为这个结构体不能比它借的东西活得更久。

```rust
// Rust —— 一个会借东西的结构体，在定义里就说清楚了
struct Excerpt<'a> {
    part: &'a str,          // Excerpt 不能比它指向的那段文字活得更久
}

impl<'a> Excerpt<'a> {
    fn announce(&self, message: &str) -> &str {
        println!("{message}: {}", self.part);
        self.part
    }
}

fn main() {
    let article = String::from("Rust has no garbage collector. It uses ownership instead.");
    let start = article.find("ownership").unwrap();
    let excerpt = Excerpt { part: &article[start..start + 9] };
    println!("{}", excerpt.announce("topic"));    // topic: ownership
}
```

`Excerpt<'a>` 读作：“一个 `Excerpt`，它借用的文字至少活到 `'a` 结束”。如果 `article` 在 `excerpt` 还存在的时候就被丢弃了，编译器会用和上面一样的 `does not live long enough` 错误拦住你。

读别人的代码时你会经常见到这种写法。自己设计类型的时候，一个**拥有**自己数据的结构体根本不需要生命周期——把 `part: &'a str` 换成 `part: String` 就行，而且这样更简单。在结构体里借用，好处只在大块数据复制起来很贵的时候才体现出来，比如一个解析器（parser，负责把一段文字读成结构化数据的程序）刚读完一大段文字，要把其中的片段交出去。

### 一个被过早丢弃的临时值

同一类错误还有个常见变种：借用了一个从来没被存进变量的值。

```rust
// Rust —— 借用一个临时值
fn make() -> String {
    String::from("hello")
}

fn main() {
    // let text = make().as_str();    // ❌ error[E0716]: temporary value dropped while borrowed
    let owned = make();               // 这个 String 活在变量 owned 里
    let text = owned.as_str();        // ✅ 没问题：text 借的是 owned
    println!("{text}");               // hello
}
```

第一行被注释掉的写法里，`make()` 返回的那个 `String` 在这条语句结束时就被丢弃了，`text` 会指向一块已经释放的内存。所以先把主人存进一个变量，再从变量那里借。

### 进阶：从借来的结构体里借出一段文字

这一章讲到这儿，标记、三条规则、结构体里的引用都说过了。这一节回到最常见的情形，走一个完整的例子。它用到的是三条规则里的第 2 条：只有一个引用参数时，交回的引用算作借它的。

先看 JavaScript。从一个对象里取出一项交出去，随手就写。`post` 是“帖子”，`firstTag` 是“第一个标签”：

```js
// JavaScript —— 从对象里取出一项交出来
const post = { title: "Ownership in Rust", tags: ["rust", "beginner"] };

function firstTag(p) {
  return p.tags[0];
}

console.log(firstTag(post));    // rust
```

上面这段 JavaScript 代码做的事：对象 `post` 有两项。`title`（“标题”）是一段文字。`tags`（“标签”）是一个列表，里面有两段文字。`firstTag` 交出列表的第 0 项。`p` 是一张便条，指着外面那个 `post`。交出来的 `"rust"` 也是一个字符串。谁拿到都能用，不用想它从哪来。

想自己跑一遍 Rust 版，照这样做：

1. 先把输入法切到英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。
2. 把 `hello` 项目里的 `src/main.rs` 换成下面两段，中间空一行。中文注释可以不打。
3. 在 `hello` 文件夹里运行 `cargo run`。应该打印两行：先是 `rust`，再是 `Ownership in Rust`。

Rust 版分两段看。先是登记表和函数：

```rust
// Rust —— 从借来的结构体里借出一段文字
struct Post {
    title: String,
    tags: Vec<String>,
}

fn first_tag(post: &Post) -> &str {     // 只有一个引用参数，不用写标记
    &post.tags[0]                       // 从 tags 的第 0 项借来一段文字
}
```

再是 `main`。它要接在上一段后面，中间空一行：

```rust,ignore
// Rust —— 先造一个 post，再借出它的第一个标签
fn main() {
    let post = Post {
        title: String::from("Ownership in Rust"),
        tags: vec![String::from("rust"), String::from("beginner")],
    };
    let tag = first_tag(&post);         // 把 post 借出去
    println!("{tag}");                  // rust
    println!("{}", post.title);         // post 还在：Ownership in Rust
}
```

上面两段 Rust 代码做的事，逐行看。行号各把本段第一行的注释算进去。注释可以不打，不打的话行号各减 1。

第一段：

- 第 2 行到第 5 行是一张登记表 `Post`。结构体就是登记表，第 5 章讲过。它有两格。`title` 那一格装一个 `String`。`tags` 那一格装一个 `Vec<String>`，也就是一列 `String`。
- 第 7 行是函数 `first_tag` 的签名。`post: &Post` 是“借来的一张 `Post` 登记表”。`-> &str` 是“交回一段借来的文字”。
- 第 8 行的 `post.tags` 是“`post` 里面的 `tags` 那一格”。`[0]` 取它的第 0 项，下标从 0 开始数。前面的 `&` 是取这一项的引用。

第 8 行还有一处要说一下。`&post.tags[0]` 是 `String` 的引用，函数要交回的却是 `&str`。这一步 Rust 自己会转，不用你写。规则是：能把 `&String` 当 `&str` 交出去的地方，Rust 会自动转。这里就是这样的地方。前面“读懂标记”那一节用的 `.as_str()`，是另一种写法，结果一样。

第二段里的 `tag` 是“标签”：

- 第 3 行到第 6 行照着登记表造出一个 `post`。`title` 那一格填一段 `String`。`tags` 那一格用 `vec![…]` 造出一个装着两个 `String` 的列表。
- 第 7 行调用 `first_tag`。`&post` 是把 `post` 借出去。
- 第 8 行打印 `tag`，得到 `rust`。
- 第 9 行再打印 `post.title`，得到 `Ownership in Rust`。`post` 还在 `main` 手里，因为刚才只是借出去过。

编译器不靠标记，是怎样确认的？签名 `fn first_tag(post: &Post) -> &str` 里，只有 `post` 一个引用参数。按第 2 条规则，交回的引用算作借它的。所以编译器知道：`tag` 是借 `post` 的。只要 `tag` 还在用，`post` 就不能被丢弃。第 9 行的时候 `post` 还活着，确认通过。

这个函数自己不用写标记。调用它的人也一样，不用写。要是哪一天 `post` 被丢弃了，`tag` 却还在用，编译器会拦下来。报错长什么样，这一章后面的“进阶：这一章常见的两个报错”里有。那里的报错二用的是更简单的例子：变量 `x` 和它的引用 `r`。道理一样：主人先被丢弃，引用还在用。

试完把 `src/main.rs` 换回去。`main` 里面只留原来那一行 `println!("Hello, world!");`。

### `'static` 是什么意思

`'static` 是整个程序那么长的生命周期。

```rust
// Rust —— 字符串字面量从头到尾都可用
fn main() {
    let label: &'static str = "draft";     // 这段文字是程序本身的一部分
    let owned = String::from("final");     // 一个在运行时才做出来的 String
    println!("{label} {owned}");           // draft final
}
```

一个 `&'static str` 是想拿多久就拿多久的引用：像 `"draft"` 这样直接写在代码里的文字，是程序文件自带的内容，程序运行期间一直存在。你在第 13 章启动线程时会遇到的约束 `T: 'static`（“约束”就是对类型提出的一条限制），意思要弱一些：这个类型里不含对“活得更短的东西”的引用。一个自己拥有数据的 `String` 满足它；一个从局部变量借来的 `&'a str` 不满足。

### 速查表：常见的生命周期报错

| 报错 | 意思 | 常见的解决办法 |
|---|---|---|
| `E0106: missing lifetime specifier` | 签名没说返回值借的是哪个参数 | 给参数和返回值加上 `<'a>` |
| `E0597: borrowed value does not live long enough` | 一个引用在它的主人被丢弃以后还在用 | 让主人活得更久，或者复制一份数据 |
| `E0716: temporary value dropped while borrowed` | 你借了一个从来没被存进变量的值 | 先把主人存进一个变量 |

遇到生命周期报错的时候，按这个顺序问自己：

1. **这里的数据归谁所有？** 找到引用指向的那个变量。
2. **在用这个引用的地方，主人还活着吗？** 不活着，就把主人的作用域延长，或者复制一份。
3. **这个函数一定要借用吗？** 返回 `String` 而不是 `&str`，这个问题就没了。
4. **只在编译器要求的地方加标记。** 其余的三条规则都包了。

***

## 进阶：这一章常见的两个报错

上一节的速查表里列了三个报错。最常碰到的是头两个。`E0106` 说的是：签名里的引用没交代清楚。`E0597` 说的是：东西已经被丢弃，引用还在用。下面各看一个真实的报错，学会自己认。

看报错的方法第 2 章讲过：只看三处。`error:` 开头的那一行是结论。`-->` 开头的那一行是地点，说出错在第几行。代码下面的箭头，指出在这一行的哪个位置。英文不用全认得。

下面两段都是写错的代码，看它错在哪就行。想亲眼看报错，就把它换进 `hello` 项目的 `src/main.rs`，运行一次 `cargo run`。看完把它换下来，再换成下面改对的代码。

### 报错一：交回一个没人可借的引用（E0106）

```rust,ignore
// Rust —— ❌ s 是 make 里造的，make 一结束它就被丢弃，引用却想带着它出去
fn make() -> &String {
    let s = String::from("hi");
    &s
}

fn main() {
    println!("{}", make());
}
```

这段代码，就是前面“生命周期到底在管什么”那一节写错的那段。编译器报的错很长，下面是挑出来的几行。中间省略了一条帮助，后面单独贴：

```text
error[E0106]: missing lifetime specifier
 --> src/main.rs:2:14
  |
2 | fn make() -> &String {
  |              ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but there is no value for it to be borrowed from
help: instead, you are more likely to want to return an owned value
```

按三处来看：

- **结论**（第一行）：`missing lifetime specifier`，意思是“少了一个生命周期标记”。编译器是在提醒：签名里的 `&String` 旁边没写 `'a`。可这个提醒在这里帮不上忙，下面会说。
- **地点**（第二行）：`src/main.rs:2:14`，第 2 行、第 14 个字符。数的时候，空格也算。行号把代码框第一行的注释算进去了。你没抄那行注释的话，行号减 1。
- **箭头**（代码下面那一行）：`^` 指着 `&String` 的 `&`。旁边写着 `expected named lifetime parameter`，意思是“这里应该有一个带名字的生命周期标记”。

贴出来的最后两行都是帮助。`help` 就是“帮助”的意思。前面带 `=` 的那条，只是一句说明，告诉你为什么错。不带 `=` 的那条，后面还跟着编译器建议改成的写法。建议的写法这里省略了，下面“怎样改”里有。

- `= help:` 那一行说：交回的类型里有一个借来的值，可这里没有东西能借给它。`s` 是函数里造的，函数外面没有它的主人。
- `help: instead, …` 那一行说：换一个做法，你更可能想交回一个自己拥有数据的值。这一条说对了。

省略的那条帮助，编译器写在上面两条的中间。单独贴在这里：

```text
help: consider using the `'static` lifetime, but this is uncommon unless you're returning a borrowed value from a `const` or a `static`
```

意思是：可以考虑用 `'static`。不过后面半句说了，除非是特殊的情况，这样写很少见。`const` 和 `static` 先不用管，这一章没讲。

所以这条别照做。照做就是把签名改成 `fn make() -> &'static String {`。前面讲 `'static` 的那一节说过，它的意思是“活满整个程序”。`s` 是局部变量，活不到程序结束。改成这样以后，编译器会换一个报错。编号是 `E0515`，这一章没讲过它。它的第一行是 `cannot return reference to local variable`，意思是“不能交回指向局部变量的引用”。

为什么错：`make` 想交回 `&s`。`s` 是它的局部变量，`make` 一结束就被丢弃。外面拿到这个引用的时候，它指的位置已经空了。这就是“引用比它指的东西活得久”。

报错里提到了标记，可这里加 `'a` 也没有用。`s` 是函数里造的。函数一结束，函数里造的东西就被丢弃了。没有一个活着的主人可借。所以别去想标记，去想怎么交：不交引用，交东西本身。

怎样改：照第二条帮助说的，交回 `String` 本身，不交引用：

```rust
// Rust —— ✅ 交出 String 本身，不交引用
fn make() -> String {
    let s = String::from("hi");
    s
}

fn main() {
    let text = make();     // text 是这份文字的新主人
    println!("{text}");    // hi
}
```

上面这段 Rust 代码做的事，逐行看。行号一样把第一行注释算进去。

- 第 2 行的签名，交回的类型从 `&String` 改成了 `String`。它不再是引用，就不用交代借的是谁的。
- 第 4 行只写 `s`，没写分号。这是把 `s` 本身交出去。第 7 章讲过，交出去的东西跟着新主人活下去，不会被丢弃。
- 第 8 行的 `text` 接住它，成为新主人。
- 第 9 行打印 `hi`。

以后遇到 `E0106`，先看要交回的引用是谁的东西。两种情况，两种办法：

- 它借的是收进来的参数，只是分不清是哪一个：写上 `<'a>`。`longer` 就是这样。
- 它借的是函数里造的东西：没有可借的主人，别写标记。改成交东西本身。

### 报错二：东西已经被丢弃，引用还在用（E0597）

```rust,ignore
// Rust —— ❌ r 还在用，它借的 x 却已经被丢弃
fn main() {
    let r;
    {
        let x = 5;
        r = &x;
    }
    println!("{r}");
}
```

这段代码做的事，逐行看。行号把第一行注释算进去。没打那行注释的话，行号减 1。

- 第 3 行的 `let r;` 先给变量 `r` 起好名字，先不放东西。
- 第 4 行到第 7 行是一对花括号。第 5 行在里面声明 `x`。第 6 行把 `x` 的引用放进 `r`。
- 第 7 行是右花括号。`x` 在这里离开作用域，被丢弃。
- 第 8 行想通过 `r` 打印 `x`。

编译器报的错很长，下面是挑出来的几行。中间省略了三行。一行是编译器画的分隔线，只有一个竖线，不是代码。还有第 5 行的代码和它下面的标注。那个标注只是说，`x` 是在第 5 行声明的：

```text
error[E0597]: `x` does not live long enough
 --> src/main.rs:6:13
6 |         r = &x;
  |             ^^ borrowed value does not live long enough
7 |     }
  |     - `x` dropped here while still borrowed
8 |     println!("{r}");
  |                - borrow later used here
```

按三处来看：

- **结论**（第一行）：`does not live long enough`，意思是“活得不够久”。活得不够久的东西是 `x`。
- **地点**（第二行）：`src/main.rs:6:13`，第 6 行，就是 `r = &x;` 这一行。
- **箭头**（下面几行）：一共三处。
  - 第 6 行下面的 `^^ borrowed value does not live long enough`：`^^` 指着 `&x`，说“借来的东西活得不够久”。
  - 第 7 行下面的 `-` 指着右花括号。后面写着 `dropped here`，意思是“`x` 在这里被丢弃”。再后面 `while still borrowed` 是“可它还被借着”。
  - 第 8 行下面的 `-` 指着 `r`，后面写着 `borrow later used here`。意思是“这次借用，后面到这里还在用”。

为什么错：`x` 在花括号里面声明，到第 7 行的右花括号就被丢弃了。`r` 是在花括号外面声明的，第 8 行还在用。`r` 借的是 `x`。东西没了，指路牌还在用。前面“读懂标记”那一节的 `short`，报的也是这个错。那段报错里的行号，是没打第一行注释时数出来的。

怎样改：让主人活得更久。把 `x` 挪到和 `r` 一样的范围里：

```rust
// Rust —— ✅ 主人 x 和引用 r 活在同一个范围里
fn main() {
    let x = 5;          // 主人先声明
    let r = &x;         // 再借用
    println!("{r}");    // 5
}
```

上面这段 Rust 代码做的事，逐行看。行号一样把第一行注释算进去，没打注释就减 1。

- 第 3 行声明 `x`。现在它要到 `main` 结束才被丢弃。
- 第 4 行借 `x`，把引用放进 `r`。
- 第 5 行打印 `5`。这时 `x` 还活着，确认通过。

以后遇到 `E0597`，先找报错里的两处标注。一处是 `dropped here`（在这里被丢弃）。另一处是 `used here`（在这里还在用）。再把主人挪到更外面，让它活到引用用完为止。

> 📌 **另请参阅：** [第 7 章 — 所有权与借用](ch07-ownership-and-borrowing.md) 介绍了引用和切片；[第 7.1 章 — 共享的值：Rc、RefCell 和 Arc](ch07-1-shared-values-smart-pointers.md) 讲的是怎样用“共同拥有”让一个值一直活着；[第 13 章 — 并发](ch13-concurrency.md) 解释了为什么新开一个线程常常需要 `'static` 的数据。

***

## 进阶：两道练习

下面两道练习，用的都是这一章讲过的东西。两道题各建一个新项目。

<details>
<summary><strong>🏋️ 练习：最长的单词</strong>（点击展开）</summary>

**挑战**：写一个函数 `longest_word`（“最长的单词”）。给它一段文字，它交回里面最长的那个单词。交回的是 `&str`，也就是借来的文字，不是 `String`。

1. 看一眼终端的提示符。它的最后要是某个项目的名字，比如 `hello`，先输入 `cd ..`，回到上一级文件夹。然后用 `cargo new longest` 创建项目，再 `cd longest` 进入它。下面的命令都在这个窗口里运行。
2. 把 `src/main.rs` 整个换成下面两段，中间空一行。动手之前先做三件事：
   - 先把输入法切到英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。中文输入法打出来的括号、引号、分号，电脑不认。
   - 代码里的中文注释可以不打。
   - 三处 `/*  */` 是空位：把 `/*`、`*/` 连同里面的字整个删掉，把代码写在那里。里面写的 (1) (2) (3) 只是给空位编的号。

```rust,ignore
// 交回 sentence 里最长的单词；没有单词就交回空文字 ""
fn longest_word(sentence: &str) -> &str {
    let mut best = "";
    for word in /* (1) 把 sentence 按空白切成一个个单词 */ {
        if /* (2) word 比 best 长才换 */ {
            best = word;
        }
    }
    best
}
```

```rust,ignore
// 造一句话，找出最长的单词，再证明原句还在
fn main() {
    let sentence = String::from("Rust makes you think before you run");
    let longest = /* (3) 调用 longest_word，把 sentence 借给它 */;
    println!("{longest}");
    println!("{sentence}");
}
```

3. 先认识这段代码里的几样东西。`sentence` 是“句子”，`word` 是“单词”，`longest` 是“最长的”。
   - `let mut best = "";` 先把 `best`（“目前最长的”）设成空文字。找到更长的单词，就把它换掉。`""` 是一个 `&str`，所以 `best` 装的也是 `&str`。
   - `for word in … { … }` 是第 4 章的循环。每一轮，`word` 是一个单词。
   - 最后一行只写 `best`，不写分号。这是把它交出去，第 4 章讲过。
4. 提示。
   - (1) 写 `sentence.split_whitespace()`。`split_whitespace` 是“按空白切开”。前面“让你不用写标记的三条规则”那一节的 `first_word` 用过它。它把文字按空格切成一块一块。每一块都是从 `sentence` 借来的 `&str`。
   - (2) 翻回“读懂标记”那一节，看 `longer` 里 `if` 后面是怎样比两个文字长短的。把 `a` 换成 `word`，`b` 换成 `best`。注意 `longer` 用的是 `>=`，这里要换成 `>`。`>=` 是“不比它短就要”，这里要的是“比它长才换”。
   - (3) 翻到前面“进阶：从借来的结构体里借出一段文字”那一节。`main` 里有一行 `let tag = first_tag(&post);`。照着它写。函数名换成 `longest_word`，`post` 换成 `sentence`。
5. 改完运行 `cargo run`。应该打印两行：先是 `before`，再是原来的那句话。
6. 想一想：`longest_word` 的签名里，为什么不用写 `<'a>`？

<details>
<summary>🔑 参考答案</summary>

```rust
fn longest_word(sentence: &str) -> &str {
    let mut best = "";
    for word in sentence.split_whitespace() {
        if word.len() > best.len() {
            best = word;
        }
    }
    best
}
```

`main` 不用改，就是题目里那段。(3) 填 `longest_word(&sentence)`。

把 `>` 写成 `>=` 也能跑出 `before`。只有两个单词一样长时，两者才不同。`>` 留下的是先出现的那个。`>=` 留下的是后出现的那个。

想一想：因为它只有一个引用参数。按三条规则的第 2 条，交回的引用算作借它的。编译器自己能确认，不用你写标记。

**关键要点**：函数收一个引用，交回从它那里借来的引用，就不用写标记。函数没拿走任何东西，调用者的 `sentence` 一直可用。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：给借来的文字做一个书签</strong>（点击展开）</summary>

**挑战**：做一个结构体 `Bookmark`（“书签”）。它不拥有文字，只指着别人的一篇文字。再给它一个方法 `preview`（“预览”），交回那篇文字的开头。前面“把引用存进结构体”那一节的 `Excerpt`，就是这个样子。

1. 如果提示符的最后是 `longest`，先输入 `cd ..`。然后用 `cargo new bookmark` 创建项目，再 `cd bookmark` 进入它。
2. 输入法保持在英文。把 `src/main.rs` 整个换成下面两段，中间空一行。两处 `/*  */` 是空位，填法和上一题一样。

```rust,ignore
// 书签：指着别人的一篇文字，自己不拥有它
struct Bookmark<'a> {
    text: &'a str,
}

impl<'a> Bookmark<'a> {
    fn preview(&self) -> &str {      // 预览：借着读书签，交回文字的开头
        /* (1) 交回 self.text 从头到第 8 个字节的那一段 */
    }
}
```

```rust,ignore
// 先声明主人，再做书签
fn main() {
    /* (2) 造一个 String，起名叫 article，内容是 "Ownership keeps memory safe" */
    let bookmark = Bookmark { text: &article };
    println!("{}", bookmark.preview());
    println!("{article}");
}
```

3. 先认识这段代码里的几样东西。`article` 是“文章”。
   - `struct Bookmark<'a>` 里的 `<'a>`，和 `Excerpt<'a>` 是一个意思：书签借的文字，至少活到 `'a` 结束。`text` 是它唯一的一格，装一段借来的文字。
   - `impl<'a> Bookmark<'a>` 是给书签写方法的地方。`<'a>` 要和结构体写的一样。这是固定写法，照着抄就行。
   - `[..8]` 是“从第 0 个字节起，到第 8 个之前”。第 8 个不算在内。所以它就是前 8 个字节。第 7 章“切片”那一节借过 `&numbers[1..3]`，数法一样。`..` 前面不写数字，就是从头开始。
   - 文字的内容只用英文字母。第 3 章讲过，文字是按字节切的，切在汉字中间程序会崩溃。
4. 提示。
   - (1) 写 `&self.text[..8]`。先写 `&`，再写 `self.text`，最后在后面加 `[..8]`。
   - (2) 翻回“读懂标记”那一节的 `main`。第一行就造了一个 `String`，起名叫 `long`。照那一行写，名字换成 `article`，引号里的字换成题目给的那句。
5. 改完运行 `cargo run`。应该打印两行：先是 `Ownershi`，再是原来的那句话。
6. 想一想：`preview` 的签名里，为什么也不用写 `<'a>`？

<details>
<summary>🔑 参考答案</summary>

```rust
struct Bookmark<'a> {
    text: &'a str,
}

impl<'a> Bookmark<'a> {
    fn preview(&self) -> &str {
        &self.text[..8]              // 从借来的文字里再借一段
    }
}
```

`main` 也不用改。(2) 填 `let article = String::from("Ownership keeps memory safe");`。

想一想：`preview` 是方法，参数里有 `&self`。按三条规则的第 3 条，交回的引用算作借 `self` 的。`self` 就是调用方法的那个书签。编译器自己能确认，不用你写标记。

**关键要点**：书签借的文字，得比书签活得久。所以主人 `article` 要先声明。方法借着 `self` 交回引用，也不用写标记。

</details>
</details>

***
