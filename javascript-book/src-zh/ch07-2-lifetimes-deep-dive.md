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

> 📌 **另请参阅：** [第 7 章 — 所有权与借用](ch07-ownership-and-borrowing.md) 介绍了引用和切片；[第 7.1 章 — 共享的值：Rc、RefCell 和 Arc](ch07-1-shared-values-smart-pointers.md) 讲的是怎样用“共同拥有”让一个值一直活着；[第 13 章 — 并发](ch13-concurrency.md) 解释了为什么新开一个线程常常需要 `'static` 的数据。

***
