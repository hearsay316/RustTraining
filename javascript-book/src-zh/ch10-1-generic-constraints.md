## 泛型约束

> **你将学到什么：** 怎样用 `where` 子句把很长的约束写得好读；`impl Trait` 的细节；关联类型，比如 `Iterator` 的 `Item`；泛型实现（blanket implementation）和新类型模式。
>
> **难度：** 🔴 高级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **trait**：能力清单，规定“会做哪些事”。一个类型实现了某个 trait，就说明它会做清单上的事。第 10 章讲过。
> - **约束（constraint）**：对泛型里“空格”能填什么类型的限制，写在 `T:` 的后面。
> - **类型参数（type parameter）**：空格的名字，写在尖括号里，比如 `T`、`U`。调用的时候再把它换成具体类型。
> - **`where` 子句**：把约束挪到参数列表后面去写的一种写法，和写在尖括号里意思完全一样。
> - **`impl Trait`**：写在参数或返回值位置的一种简写，读作“会做这个 trait 清单上的事的类型”。第 10 章讲过，这一章讲它的细节。
> - **关联类型（associated type）**：写在 trait 里面、由每个实现自己挑的一个类型。
> - **迭代器（iterator）和 `Item`**：迭代器是一条传送带，每次吐出一个元素，直到没有为止。`Iterator` 是 Rust 里规定“怎样当迭代器”的能力清单，它带的关联类型叫 `Item`，就是吐出来的东西的类型。第 12 章会细讲。
> - **trait 对象（`dyn Trait`）**：一个“只知道它会做清单上的事、不知道它具体是哪个类型”的值。第 10 章讲过。
> - **泛型实现（blanket implementation）**：一口气为一整类类型写的 `impl`。
> - **新类型模式（new-type pattern）**：自己定义一个小结构体，把别人的类型包在里面，这样就能给它加自己的方法。
> - **编译期 / 运行时**：编译期像做饭前看菜谱——程序还没跑，编译器在检查你的代码；运行时像真正开火炒菜——程序正在跑。第 3 章讲过。

第 10 章里的泛型只带一个短短的约束：`T: PartialOrd`。真实的代码需要更多——几个约束、把两个类型参数联系在一起的约束，还有自带一个类型的 trait。这一章就是那个工具箱。

### 进阶：约束就是对填进空格的类型提的要求

第 10 章说过，泛型是带“空格”的代码模板。调用的时候，编译器把具体类型填进空格。`pick(3, 9)` 这一句，填进空格 `T` 的是 `i32`。

空格不能随便填。还看第 10 章的 `pick`。它的函数体里有一句 `a > b`，是在比较大小。所以填进 `T` 的类型必须会比较大小。不然这一句就没法做。“必须会比较大小”这句话，就是约束 `T: PartialOrd`。

所以约束不是随便写的。函数体里让 `T` 做了什么，填进来的类型就得会做什么。约束是写函数的人对填进空格的类型提的要求。函数体里每用到一种本领，约束里就要有对应的那张清单。

> **💡 生活比喻**
> 还用第 10 章应聘的比方。泛型函数像在招人。约束就是招聘启事上的条件：“必须会比较大小”。来应聘的是各种类型。编译器是看声明的人。它只认签字的声明。谁拿得出 `impl PartialOrd for i32` 这样的声明，就收谁。
>
> 对应到程序里：招人的是泛型函数，比如 `pick`。招聘条件是约束 `T: PartialOrd`。来应聘的是类型，比如 `i32` 和 `&str`。签字的声明是 `impl PartialOrd for i32` 这样的 `impl` 块。这些声明不用你写，Rust 出厂时就替常用类型写好了。条件提了几条，就要拿出几份声明。

JavaScript 的函数不提这种要求。下面这个函数用到两种本领，一样都没有写明：

```js
// JavaScript —— 函数用到了两种本领，却一样都没有写明
function showBigger(a, b) {
  let bigger = a;
  if (b > bigger) bigger = b;        // 用到“会比较大小”
  console.log("bigger:", bigger);    // 用到“能打印”
}

showBigger(3, 9);                    // bigger: 9
showBigger("pear", "fig");           // bigger: pear
showBigger({ name: "Ada" }, { name: "Grace" });    // bigger: { name: 'Ada' } —— 悄悄算错了
```

上面这段 JavaScript 代码做的事：`showBigger`（显示较大的）收两个值 `a`、`b`。它先把 `a` 记进 `bigger`（较大的）。`b` 更大，就改记 `b`。然后打印。`function` 是定义函数。`let` 是定义一个变量。`console.log` 是打印。这些第 10 章见过。

前两次调用传的是数字和字符串。它们会比大小，结果是对的。第三次传的是两个对象。对象和对象之间没法用 `>` 比大小，比出来永远是“不大于”。所以 `bigger` 一直是第一个对象。程序不报错，答案却是错的。

Rust 把要求写在函数头上：

```rust
// Rust —— 函数体用到两种本领，约束里就列两张清单
use std::fmt::Debug;
fn show_bigger<T: PartialOrd + Debug>(a: &T, b: &T) {
    let bigger = if a > b { a } else { b };
    println!("bigger: {bigger:?}");
}

fn main() {
    show_bigger(&3, &9);                  // bigger: 9
    show_bigger(&"pear", &"fig");         // bigger: "pear"
}
```

上面这段 Rust 代码做的事，逐行看。行号把第一行注释算进去。你没抄注释的话，行号各减 1：

- 第 2 行用 `use` 请来 `Debug`。它是“能把值变成给程序员看的文字”的清单，第 3 章讲过。为什么 `Debug` 要请，分两条说：
  - `Debug` 住在 std 里面的 fmt 里，全名是 `std::fmt::Debug`。不写全名，就得 `use` 请进来。
  - `PartialOrd` 不用请。Rust 会自动把一批常用的名字请进每个文件。`PartialOrd` 和 `Clone` 在这一批里，`Debug` 和 `Display` 不在。
- 第 3 行从 `fn` 到 `)` 是函数的头。函数头从 `fn` 写到返回类型为止，不含后面的花括号 `{`。这个函数没有返回类型，到 `)` 就完了。
- 还是第 3 行。尖括号里的 `<T: PartialOrd + Debug>` 是约束。`+` 读作“同时满足”。意思是：填进 `T` 的类型，既会比较大小，又能打印。两个参数都是 `&T`，就是借来的两个同一种类型的值。
- 第 4 行用 `>` 比大小。这一行用到 `PartialOrd`。`if a > b { a } else { b }` 和 `pick` 是一个写法：条件成立，这一句就是 `a`，不然就是 `b`。
- 第 5 行用 `{:?}` 打印。这一行用到 `Debug`。
- 第 9、10 行各调用一次。第 9 行传进来的是 `3`，编译器自己把 `T` 填成 `i32`，打印 `bigger: 9`。第 10 行填的是 `&str`，打印 `bigger: "pear"`。

为什么一个填 `i32`，一个填 `&str`？填进空格的是借来的那个东西的类型，第 10 章说过。`3` 是整数，类型就是 `i32`。`"pear"` 是写在引号里的一段文字。它的类型本来就写成 `&str`，第 10 章讲 `pick` 时出现过。

对照一下。第 4 行对应 `PartialOrd`，第 5 行对应 `Debug`。函数体里用到的两种本领，约束里一张不少。少写一张会怎样？后面“进阶：这一章常见的三个错误”的错误一带你看。

JavaScript 那段的第三次调用，悄悄算错了。Rust 这段只调用了两次，传的都是会比大小、能打印的类型。要是照 JavaScript 那样，传两个自己写的结构体进来呢？比如第 10 章的 `Photo`。`Photo` 两份签字的声明都没有。编译器报两条，都是 `E0277`，程序根本跑不起来。第 10 章“常见错误”的错误三，也是这个编号。

约束还有一个地方可以写：函数头的后面、`{` 的前面。在那里另起一行写上 `where`，约束写在它的下面。两种写法意思完全一样：

```text
写在尖括号里      fn show_bigger<T: PartialOrd + Debug>(a: &T, b: &T) {
写在 where 后面   fn show_bigger<T>(a: &T, b: &T)
                  where
                      T: PartialOrd + Debug,
                  {
```

`where` 下面缩进去的那一行，就是原来尖括号里的约束。它只多了一个逗号。什么时候用哪种？一两个短约束，写在尖括号里就行。约束多了，或者一个约束很长，尖括号里挤成一团，就挪到 `where` 后面。下一节专门讲这种写法。

回头再看这一章开头的那句话。它说，真实的代码需要更多，一共三样。第一样是几个约束，就是用 `+` 连起来的几张清单。第二样是把两个类型参数联系在一起的约束，下一节讲。第三样是自带一个类型的 trait，后面“关联类型”一节讲。

### where 子句：让长约束保持好读

> **📖 名词解释**（这一节用到的词）
> - **`Debug`**：“能把值变成给程序员看的文字”的能力清单，用 `{:?}` 打印。第 3 章讲过。
> - **切片（slice）**：写成 `&[T]`（`T` 是任意一种类型），意思是“把一段值借来看”，不复制。第 7 章讲过。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，写法是 `|参数| 要算的值`，比如 `|item| item == target`。相当于 JavaScript 的箭头函数。第 12 章会细讲。
> - **`Option` 和 `usize`**：`Option` 是“可能有、也可能没有”的盒子，有就是 `Some(值)`，没有就是 `None`（第 6 章讲过）；`usize` 是一种只能装非负整数的类型，常用作下标（第 3 章讲过）。

一个函数有两个类型参数，约束都写在尖括号里，很快就看不清了：`fn print_pairs<T: Debug, U: Debug>(left: &[T], right: &[U])`。`where` 子句把同样的意思放到参数列表后面去说。

```rust
// Rust —— 同样的约束，写在参数的后面
use std::fmt::Debug;

fn print_pairs<T, U>(left: &[T], right: &[U])
where
    T: Debug,
    U: Debug,
{
    for (a, b) in left.iter().zip(right) {
        println!("{a:?} {b:?}");
    }
}

fn main() {
    print_pairs(&[1, 2], &["one", "two"]);   // 先 1 "one"，再 2 "two"
}
```

上面这段 Rust 代码做的事：`print_pairs` 收两个列表，`zip` 把它们像拉链一样一对一对配起来，每一对用 `{:?}` 这种 Debug 格式（给程序员看的模样）打印，先打印 `1 "one"`，再打印 `2 "two"`。`T` 和 `U` 必须会打印（`Debug` 就是“能把值变成给程序员看的文字”的能力清单），这一点由 `where` 下面两行说明。

只有一两个短约束的时候，大多数代码把它们写在尖括号里；约束多了，就用 `where`。两种写法意思完全一样。

约束还可以把两个参数联系起来：

```rust
// Rust —— “T 能和一个 U 比较是否相等”
fn position_of<T, U>(items: &[T], target: &U) -> Option<usize>
where
    T: PartialEq<U>,
{
    items.iter().position(|item| item == target)
}

fn main() {
    let names = vec![String::from("Ada"), String::from("Grace")];
    println!("{:?}", position_of(&names, &"Grace"));    // Some(1)
}
```

上面这段 Rust 代码做的事：`position_of` 在列表里从头往后找，找到第一个和 `target` 相等的项，把它的下标装在 `Some` 里交回来。`"Grace"` 是 `names` 的第二项，下标是 1，所以打印 `Some(1)`。

列表里装的是 `String`（自己拥有内存的字符串），要找的目标却是一个 `&str`（对一段文字的引用）。这样也行，因为标准库里写明了 `String: PartialEq<&str>`——一个 `String` 可以直接和一个 `&str` 比较是否相等，不用先复制一份。

### 进阶：这一章常见的三个错误

泛型函数的约束写错了，编译器迟早会报错。下面三个，几乎人人都会遇到一次。三个都错在写函数的人，不在调用的人。错误一是少写了一张清单。错误二是多写了一张。错误三是 `where` 写错了位置。看报错还是只看三处。`error:` 那行是结论。`-->` 那行是地点。代码下面的箭头指出位置。

先把输入法切到英文。下面几段是写错的代码，看它错在哪就行。想亲眼看报错，照下面四步做：

- 把这一段整个换进 `hello` 项目的 `src/main.rs`。别在上一段的基础上改。
- 在 `hello` 文件夹里运行 `cargo run`。提示符的最后要是 `hello`，不是的话先 `cd hello`。
- 看完把它换下来，再换下一段。
- 每段第一行的中文注释可以不打。不打的话，报错里的行号各减 1。

**错误一：函数体里用到了，约束里却没写。**

把前面 `show_bigger` 的约束挪到 `where` 后面，却只写了 `PartialOrd` 一张清单。下面这段没有 `use` 那一行。别在前面那段的基础上改，要把文件整个换成这一段。不然多出一行 `use`，报错里的行号就各多 1：

```rust,ignore
// Rust —— ❌ 函数体里用 {:?} 打印了 T，约束里却没写 Debug
fn show_bigger<T>(a: &T, b: &T)
where
    T: PartialOrd,
{
    let bigger = if a > b { a } else { b };
    println!("bigger: {bigger:?}");
}
fn main() {
    show_bigger(&3, &9);
}
```

报错里 `help:` 后面的几行建议也一起留着。中间略去了三行：

```text
error[E0277]: `T` doesn't implement `Debug`
 --> src/main.rs:7:23
  |
7 |     println!("bigger: {bigger:?}");
  |                       ^^^^^^^^^^ `T` cannot be formatted using `{:?}` because it doesn't implement `Debug`
help: consider further restricting type parameter `T` with trait `Debug`
4 |     T: PartialOrd + std::fmt::Debug,
  |                   +++++++++++++++++
```

编号 `E0277`，第 10 章的“常见错误”见过。`help:` 是“帮助”。它那行说：可以考虑再给类型参数 `T` 加一条限制，加上 `Debug` 这张清单。最后两行是它替你改好的第 4 行。一串加号标出添上去的那一截。按三处来看。下面说的行号，都是代码的行号，把第一行注释算进去：

- **结论**（第一行）：`T` 没有实现 `Debug`。`doesn't implement` 是“没有实现”。
- **地点**（第二行）：`src/main.rs:7:23`，第 7 行，用 `{:?}` 打印的那一行。地点在函数里面，不在 `main` 里。
- **箭头**：`^^^^^^^^^^` 指着 `bigger`，说不能用 `{:?}` 打印的就是它。后面那句是原因：它背后的 `T` 没有实现 `Debug`。

为什么错：第 7 行让 `T` 用 `{:?}` 打印。可约束 `T: PartialOrd` 只提了“会比大小”一条，没提“能打印”。编译器只认约束里写的要求。没写的本领，它就当 `T` 不会。

怎样改：`help:` 那几行已经替你写好了。在约束里加上 `Debug`。它写的是全名 `std::fmt::Debug`。`::` 读作“里面的”：std 里面的 fmt 里面的 `Debug`。平时先用 `use` 请进来，再写短名：

```rust
// Rust —— ✅ 函数体用到两张清单，where 下面就写两张
use std::fmt::Debug;
fn show_bigger<T>(a: &T, b: &T)
where
    T: PartialOrd + Debug,
{
    let bigger = if a > b { a } else { b };
    println!("bigger: {bigger:?}");
}
fn main() {
    show_bigger(&3, &9);                  // bigger: 9
}
```

上面这段 Rust 代码做的事：和写错的那段相比，多了两处。第 2 行请来 `Debug`。第 5 行的约束多了 `+ Debug`。运行它，打印 `bigger: 9`。

记住一句：函数体里每用到一种本领，约束里就要有那张清单。编译器的 `help:` 会告诉你要加哪一张。

**错误二：函数体里没用到，约束里却多写了。**

`show`（显示）只要打印，约束里却多要了一张 `Clone`。`Ticket`（票）是自己写的类型，`seat`（座位）是它唯一的格子。它上面写了 `#[derive(Debug)]`，所以会打印。`derive` 第 10 章讲过：写上哪张清单，编译器就替你把它实现出来。它没写 `Clone`，所以不会复制：

```rust,ignore
// Rust —— ❌ 函数体里没有复制，约束里却多要了一张 Clone
use std::fmt::Debug;
#[derive(Debug)]
struct Ticket { seat: u32 }
fn show<T: Debug + Clone>(item: &T) {
    println!("{item:?}");
}
fn main() {
    let ticket = Ticket { seat: 7 };
    show(&ticket);
    println!("seat: {}", ticket.seat);
}
```

还是编号 `E0277`。`help:` 后面那段建议先不看。中间略去了几行：

```text
error[E0277]: the trait bound `Ticket: Clone` is not satisfied
  --> src/main.rs:10:10
   |
10 |     show(&ticket);
   |     ---- ^^^^^^^ the trait `Clone` is not implemented for `Ticket`
note: required by a bound in `show`
 5 | fn show<T: Debug + Clone>(item: &T) {
   |                    ^^^^^ required by this bound in `show`
```

按三处来看：

- **结论**（第一行）：`Ticket` 没有满足 `Clone` 这条约束。`the trait bound … is not satisfied` 是第 10 章错误二见过的说法，意思是“约束没满足”。`Clone` 是“复制出一份独立的副本”的清单。
- **地点**（第二行）：第 10 行，调用 `show` 的那一行。
- **箭头**：有两种记号。`^^^^^^^` 指着交进去的 `&ticket`，出问题的就是它。`----` 画在 `show` 下面，指的是这个函数。右边的英文还是那个意思：`Clone` 这张清单，`Ticket` 没有实现。

最后三行是 `note:`（注意）。它说：这条要求写在 `show` 里。`^^^^^` 指着第 5 行的 `Clone`。

为什么错：`show` 的约束要了两张清单，`Debug` 和 `Clone`。可它的函数体只有一句 `println!`，只用到 `Debug`，一次也没有复制。`Ticket` 会打印，不会复制。多要的那张 `Clone`，把 `Ticket` 挡在了门外。

要注意的是，写函数的时候编译器不会提醒你多写了。`show` 自己能编译过。要等有人拿一个不会复制的类型来调用，才报错。所以报错地点在 `main` 里，错却在 `show` 的约束里。

怎样改：编译器的 `help:` 会建议给 `Ticket` 加上 `#[derive(Clone)]`。这次别听它的。函数体里用不到复制，该删的是约束里的 `Clone`：

```rust
// Rust —— ✅ 函数体里没用到复制，约束里就不要写 Clone
use std::fmt::Debug;
#[derive(Debug)]
struct Ticket { seat: u32 }
fn show<T: Debug>(item: &T) {
    println!("{item:?}");
}
fn main() {
    let ticket = Ticket { seat: 7 };
    show(&ticket);                        // Ticket { seat: 7 }
    println!("seat: {}", ticket.seat);    // seat: 7
}
```

上面这段 Rust 代码做的事：和写错的那段相比，只改了第 5 行。运行它，先打印 `Ticket { seat: 7 }`，再打印 `seat: 7`。最后那一行 `println!`，写错的那段里也有。它是特意加的。不加它，`seat` 这一格从来没被读过，编译器会提醒一句。那只是提醒，不是错误。

**错误三：`where` 写到了花括号的后面。**

写函数头的时候顺手打上了 `{`。想起来还有约束，就把 `where` 写在了 `{` 的后面：

```rust,ignore
// Rust —— ❌ where 写到了花括号的后面
use std::fmt::Debug;
fn show<T>(item: &T) {
where
    T: Debug,
    println!("{item:?}");
}
fn main() {
    show(&42);
}
```

这个报错没有编号：

```text
error: expected expression, found keyword `where`
 --> src/main.rs:4:1
  |
4 | where
  | ^^^^^ expected expression
```

按三处来看：

- **结论**（第一行）：这里本该是一个表达式，却看到了关键字 `where`。`expected expression` 是“本该是一个表达式”。`found keyword` 是“找到了关键字”。表达式就是能算出一个值的东西，第 4 章讲过。
- **地点**（第二行）：第 4 行，`where` 那一行。
- **箭头**：`^^^^^` 指着 `where`。

为什么错：在函数里，`where` 只有一个合法的位置：函数头的后面，`{` 的前面。函数头是从 `fn` 写到返回类型为止的那一串，不含 `{`。第 3 行已经写上了 `{`，编译器认为函数体开始了。函数体里只能放语句和表达式，放不下 `where`。

怎样改：把 `{` 挪到约束的后面，单独占一行：

```rust
// Rust —— ✅ where 在花括号的前面
use std::fmt::Debug;
fn show<T>(item: &T)
where
    T: Debug,
{
    println!("{item:?}");
}
fn main() {
    show(&42);                            // 42
}
```

上面这段 Rust 代码做的事：`{` 不再写在第 3 行，挪到了第 6 行。第 4、5 两行是 `where` 和约束，从函数体里搬了出来。运行它，打印 `42`。

运行写错的那段时，报错后面还会多一条提醒。它以 `warning:` 开头，`warning` 是“提醒”。它说第 2 行的 `use std::fmt::Debug;` 没被用到。先不用管它。`where` 没被认出来，`Debug` 就跟着没人用了。改对以后提醒就没了。

还有一种写错的：`where` 写到了 `}` 的后面，也就是整个函数的后面。编译器会说 `expected item, found keyword where`。`item` 在这里指函数、结构体这样的东西。改法一样：把 `where` 那几行挪回 `{` 的前面。

### impl Trait 的细节

`impl Trait` 有两种用法，它们的表现不一样。

**用在参数位置**，`fn print(item: &impl Summary)` 是 `fn print<T: Summary>(item: &T)` 的简写。两者的区别，要到有两个这样的参数时才看得出来：`fn both(a: impl Summary, b: impl Summary)` 允许 `a` 和 `b` 是不同的类型，而 `fn both<T: Summary>(a: T, b: T)` 要求它们是同一个类型。所以参数必须一致的时候，就用给类型参数起名字的写法（`<T: Summary>`）。

**用在返回位置**，`-> impl Summary` 承诺的是恰好一种具体类型，它在函数内部选定，对调用者保密。由此带来两条限制：

- 所有分支必须返回同一种类型（第 10 章看过那个报错了）。
- 调用者只能用这个 trait 上的方法：不能写 `let x: ConcreteType = f();`（`ConcreteType` 在这里代表某个具体的类型名），也不能把这个值传给一个要具体类型的函数。

约束可以组合：`-> impl Summary + Clone` 返回的类型要同时满足两张能力清单。

### 不是每个 trait 都能当 dyn Trait 用

> **📖 名词解释**（这一节的新面孔）
> - **`Self`**：在 trait 里写 `Self`，指的是“实现这个 trait 的那个类型”。比如下文 `Counter` 实现 `Iterator` 时，`Self` 就是 `Counter`。
> - **`Box`**：一个信封。什么大小的东西都能装进去，拿着信封的人不用知道里面装的是什么、有多大。第 9 章讲过。

trait 对象是运行时通过一张方法表去找方法的。这只有在每个方法对每种类型都长得一模一样时才行得通，所以一个 trait 如果有方法直接交回一个 `Self` 类型的值（而不是它的引用），或者有自带类型参数的方法，就不能当成 `dyn Trait` 用。这时编译器报 `E0038`，说这个 trait 不能做成对象。`Box<dyn Clone>` 之所以不存在，就是因为 `clone` 返回的是 `Self`。

常见的绕法是加一个方法，让它返回一个装在信封（`Box`）里的副本：

```rust
// Rust —— 复制一个 trait 对象，又不用说出它具体的类型
trait Summary {
    fn summarize(&self) -> String;
    fn boxed_copy(&self) -> Box<dyn Summary>;
}

#[derive(Clone)]
struct Article {
    title: String,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("Article: {}", self.title)
    }

    fn boxed_copy(&self) -> Box<dyn Summary> {
        Box::new(self.clone())
    }
}

fn main() {
    let original: Box<dyn Summary> = Box::new(Article { title: String::from("Draft") });
    let copy = original.boxed_copy();
    println!("{} | {}", original.summarize(), copy.summarize());    // Article: Draft | Article: Draft
}
```

上面这段 Rust 代码做的事：`original` 是一个装在 `Box` 里的 trait 对象，里面装的是一个 `Article`。调用它的 `boxed_copy()` 时，`Article` 先用 `self.clone()` 复制出一份副本，再把副本装进一个新的 `Box` 交回来。所以原件和副本各调用一次 `summarize()`，打印的都是 `Article: Draft`。

### 关联类型

> **📖 名词解释**（这一节的新面孔）
> - **接口（interface）**：TypeScript（给 JavaScript 加上类型标注的一种写法）里给一种“形状”起的名字。第 10 章讲过。
> - **适配器（adapter）**：搭在迭代器这条传送带上加工元素的方法，比如 `map`（每个元素变一下）、`filter`（只留下符合条件的）、`sum`（加起来）、`collect`（把元素收进一个列表这样的容器）。

TypeScript 把迭代器写成一个带类型参数的接口：`interface Iterator<T>`。Rust 把那个类型**放进** trait 里面：

```rust
// Rust —— 标准库里 Iterator trait 的定义（节选）
trait Iterator {
    type Item;                        // 这个迭代器吐出来的东西的类型

    fn next(&mut self) -> Option<Self::Item>;
}
```

`type Item` 是一个空格，每个实现自己填上具体的类型。下面是一个从 1 数到某个上限的迭代器：

```rust
// Rust —— 实现 Iterator：由实现来决定 Item 是什么类型
struct Counter {
    current: u32,
    limit: u32,
}

impl Iterator for Counter {
    type Item = u32;                  // 这个迭代器吐出的是 u32

    fn next(&mut self) -> Option<u32> {
        if self.current < self.limit {
            self.current += 1;
            Some(self.current)
        } else {
            None                      // 返回 None 表示数完了
        }
    }
}

fn total(values: impl Iterator<Item = u32>) -> u32 {
    values.sum()
}

fn main() {
    println!("{}", total(Counter { current: 0, limit: 5 }));    // 15

    let doubled: Vec<u32> = Counter { current: 0, limit: 3 }.map(|n| n * 2).collect();
    println!("{doubled:?}");                                     // [2, 4, 6]
}
```

上面这段 Rust 代码做的事：`Counter` 记着“数到几了”和“数到哪儿为止”。每调用一次 `next`，计数加一并返回 `Some(当前数字)`；到了上限就返回 `None`。只要实现了 `Iterator`，标准库里所有的“适配器”——`map`、`filter`、`sum`、`collect`——都能用在这个类型上。所以 `total(…)` 能把 1 到 5 加起来，打印 `15`；`main` 的后半段能把 1、2、3 各乘以 2，再收集成一个 `Vec`，打印 `[2, 4, 6]`。第 12 章会细讲这些。

约束 `Iterator<Item = u32>` 读作“吐出来的东西是 `u32` 的迭代器”。一个实现只选一次自己的 `Item`：`Counter` 永远吐出 `u32`。这就是它和类型参数的区别——不存在 `Counter<i64>` 这种东西。

### 进阶（选读）：约束也能提在 trait 自带的类型上

读不懂可以先跳过，不影响后面的章节。

前面的“关联类型”一节讲过，trait 里可以自带一个类型，写成 `type Item;`。`Iterator` 就带一个 `Item`。你自己写的 trait 也能带一个。约束也能提在那个自带的类型上。

```rust
// Rust —— 自己写的 trait 也能带一个类型
trait Team {
    type Score;                         // 这种队用哪种类型记分
    fn best(&self) -> Self::Score;      // 交出最好的一次成绩
}
struct Basketball { best: u32 }         // 篮球队，整数记分
struct Diving { best: f64 }             // 跳水队，小数记分
impl Team for Basketball { type Score = u32; fn best(&self) -> u32 { self.best } }
impl Team for Diving { type Score = f64; fn best(&self) -> f64 { self.best } }
```

上面这段 Rust 代码做的事，逐行看。行号把第一行注释算进去：

- 第 2 到 5 行是清单 `Team`（队）。它自带一个类型 `Score`（分数）。`type Score;` 是一个空格，每个实现自己填。`best`（最好的）这个方法交出最好的一次成绩。
- 第 6、7 行是两个结构体。`Basketball`（篮球队）的 `best` 是整数，`Diving`（跳水队）的 `best` 是小数。
- 第 8、9 行各是一个完整的 `impl` 块。为了装进一个代码框，每个块写在了同一行。`Basketball` 给 `Score` 填 `u32`，`Diving` 填 `f64`。所以两个 `best` 交出的类型不一样。

`Self::Score` 读作“实现这个 trait 的那种类型选的 `Score`”。这些和前面 `Counter` 的 `Item` 是一个道理，只是换了名字。

现在写一个函数，对哪种队都管用。它把最好的一次成绩拼成一句话交出去：

```rust,ignore
// Rust —— 约束提在 T 自带的 Score 上
use std::fmt::Display;
fn report<T>(team: &T) -> String
where
    T: Team,
    T::Score: Display,                  // Score 得能用 {} 打印
{
    format!("best: {}", team.best())
}
fn main() {
    println!("{} | {}", report(&Basketball { best: 35 }), report(&Diving { best: 8.2 }));   // best: 35 | best: 8.2
}
```

这一段要接在上面那段后面，中间空一行，一起换进 `hello` 项目的 `src/main.rs` 才能运行。

下面说这个框里的行号，按这个框自己数，第一行注释算第 1 行。它接到第一个框后面时，行号就变了。第一个框有 9 行，中间还有 1 个空行，所以各加 10。

想运行，先把输入法切到英文。在 `hello` 文件夹里运行 `cargo run`。打印 `best: 35 | best: 8.2`。试完把 `src/main.rs` 改回 `cargo new` 刚建好时的样子：

```rust
fn main() {
    println!("Hello, world!");
}
```

`report`（报告）的 `where` 下面有两行约束，各提一个要求：

- `T: Team`：填进 `T` 的类型得实现过 `Team`。
- `T::Score: Display`：`T` 选的 `Score` 得能用 `{}` 打印。`T::Score` 读作“`T` 选的 `Score`”。

第 8 行的 `format!` 和 `println!` 是一家子。区别是它不打印，而是把拼好的句子交回来。`{}` 的位置填上 `team.best()`。

第二行就是提在自带类型上的约束。少了它，编译器就不知道第 8 行的 `{}` 能不能打印 `team.best()`。编译器会报 `E0277`。`Display` 是“能把值变成文字给人看”的清单，第 10 章讲过。

什么时候会用到它？一个 trait 自带类型，又要写一个对任何实现都管用的泛型函数。函数体里用到了那个自带的类型，就得在它身上提要求。

提要求有两种提法。拿 `Team` 来说：

- `T: Team<Score = u32>`：把 `Score` 定死成 `u32` 这一种。篮球队满足，跳水队不满足。
- `T: Team` 加上 `T::Score: Display`：不定死是哪种，只要求它会打印。两种队都满足。

`report` 用的是第二种。前面的 `impl Iterator<Item = u32>` 是第一种：迭代器吐出来的必须正好是 `u32`。两种写法的记号也不一样。`Team<Score = u32>` 用等号，因为它在说“`Score` 就是 `u32`”。`T::Score: Display` 用冒号，因为它是一条约束，和 `T: Team` 的写法一样。

两个约束互相矛盾时，也会被拦住。比如同时要求 `T: Team<Score = u32>` 和 `T: Team<Score = String>`。一个 `T` 只能选一种 `Score`，没有哪种类型两边都满足。编译器会报错，不让你这么写。报错的编号这一章没见过，这里不展开。

### 泛型实现和新类型模式

> **📖 名词解释**（这一节的新面孔）
> - **`Display`**：“能把值变成文字给人看”的能力清单。第 10 章讲过。
> - **元组结构体（tuple struct）**：字段不起名字的结构体，写起来像 `struct Users(Vec<String>);`。包在里面的值按位置取，第一个就是 `.0`。

**泛型实现**（blanket implementation）是为一整类类型一口气写的 `impl`。标准库里到处都是；你已经用过一个，它实际上就是 `impl<T: Display> ToString for T`，读作“每一个实现了 `Display` 的类型 `T`，都有 `ToString` 这张清单”：每一个能打印的类型，都白得一个 `to_string()` 方法。

第 10 章的结尾讲过一条规则：只能为自己的 crate 里定义的类型或 trait 写 `impl`。你没法给 `Vec<String>` 加方法，但可以用自己的**新类型**把它包起来，然后想加什么就加什么：

```rust
// Rust —— 一个包着 Vec<String> 的新类型，带自己的方法
struct Users(Vec<String>);

impl Users {
    fn count_names_starting_with(&self, letter: char) -> usize {
        self.0.iter().filter(|name| name.starts_with(letter)).count()
    }
}

fn main() {
    let users = Users(vec![String::from("Ada"), String::from("Alan"), String::from("Grace")]);
    println!("{}", users.count_names_starting_with('A'));    // 2
}
```

上面这段 Rust 代码做的事：`Users(vec![…])` 把一个装着三个名字的 `Vec<String>` 包进新类型 `Users`。`count_names_starting_with('A')` 一个名字一个名字地看，数出以 `A` 开头的名字有 `Ada` 和 `Alan` 两个，打印 `2`。

`Users` 是一个元组结构体，`self.0` 就是包在里面的那个 `Vec<String>`。外面这层包装在运行时没有任何开销，而且给了你一个自己的类型名——你想给它实现自己的 trait 也没问题，比如给 `Users` 实现 `Summary`。

### 速查表：泛型约束的各种写法

| 你想要 | 这样写 |
|---|---|
| 很长但要好读的约束 | `fn f<T, U>(…) where T: Debug, U: Clone` |
| 两个有关系的参数 | `where T: PartialEq<U>` |
| 几个参数是同一个类型 | `fn f<T: Summary>(a: T, b: T)`，不要写两个 `impl Trait` |
| 一种保密的具体类型 | `-> impl Summary` |
| 几种类型里的一种，运行时决定 | `Box<dyn Summary>` |
| 一个自带类型的 trait | `type Item;` 和 `T: Iterator<Item = u32>` |
| 给别人的类型加自己的方法 | 新类型：`struct Users(Vec<String>);` |

> 📌 **另请参阅：** [第 10 章 — trait 和泛型](ch10-traits-and-generics.md) 介绍了 trait、泛型和 trait 对象；[第 11 章 — From 和 Into trait](ch11-from-and-into-traits.md) 用到了 `impl Into<T>` 参数；[第 12 章 — 闭包和迭代器](ch12-closures-and-iterators.md) 深入使用 `Iterator` trait。

***

## 练习

<details>
<summary><strong>🏋️ 练习：遍历一个字符串里的单词</strong>（点击展开）</summary>

**挑战**：为一个类型实现 `Iterator`，让它一个一个吐出一段 `&str` 里的单词。

1. 定义 `struct Words<'a> { remaining: &'a str }`。
2. 实现 `Iterator`，其中 `type Item = &'a str`。`next` 先跳过开头的空格，什么都不剩了就返回 `None`，否则切下第一个单词返回。
3. 在 `main` 里，把 `"  the quick   brown fox "` 里的单词收集成一个 `Vec<&str>` 并打印出来。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 一个借用原文的迭代器，所以它也需要一个生命周期
struct Words<'a> {
    remaining: &'a str,
}

impl<'a> Iterator for Words<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        self.remaining = self.remaining.trim_start();
        if self.remaining.is_empty() {
            return None;
        }
        let end = self.remaining.find(' ').unwrap_or(self.remaining.len());
        let (word, rest) = self.remaining.split_at(end);
        self.remaining = rest;
        Some(word)
    }
}

fn main() {
    let words = Words { remaining: "  the quick   brown fox " };
    println!("{:?}", words.collect::<Vec<_>>());    // ["the", "quick", "brown", "fox"]
}
```

**关键要点**：实现里选定了 `Item = &'a str`；又因为单词是从原文借来的，这个结构体就需要第 7.2 章讲的生命周期。除此之外，`collect`、`count`、`map` 这些方法都是实现 `Iterator` 时一起带来的。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：数一数出现了几次</strong>（点击展开）</summary>

**挑战**：写一个泛型函数 `count_matches`（数一数匹配了几次）。它数一数一个值在列表里出现了几次。列表里的东西和要找的目标，可以是两种不同的类型。比如在装着 `String` 的列表里，找一个借来的词 `&str`。

1. 看一眼终端的提示符。它的最后要是某个项目的名字，先输入 `cd ..`，回到上一级文件夹。最后不是项目名字，就不用退。然后用 `cargo new count` 创建项目，再 `cd count` 进入它。用编辑器打开 `count` 项目里的 `src/main.rs`，和第 2 章打开 `hello` 的 `main.rs` 是同一个办法。先把输入法切到英文。
2. 把 `src/main.rs` 整个换成下面两段，中间空一行。第一段是骨架，有两处 `/*  */`。`/*  */` 是一个空位：把 `/*`、`*/` 连同中间的空格整个删掉，把代码写在原来的地方。空位后面的中文说明可以不打。

```rust,ignore
fn count_matches<T, U>(items: &[T], target: &U) -> usize
where
    /*  */                      // (1) 只提一个要求：T 能和 U 比较是否相等
{
    let mut count = 0;
    for item in items {
        if /*  */ {             // (2) item 和 target 相等吗
            count += 1;
        }
    }
    count
}
```

```rust,ignore
fn main() {
    let words = vec![String::from("rust"), String::from("book"), String::from("rust")];
    println!("{}", count_matches(&words, &"rust"));     // 2
    let numbers = [1, 2, 1, 1];
    println!("{}", count_matches(&numbers, &1));        // 3
}
```

3. 先看懂给出的部分。下面说的行号，是第一段的行号。它没有注释行，照原样数：
   - `<T, U>` 是两个空格。`T` 是列表里东西的类型，`U` 是要找的目标的类型。
   - `items`（各项）的类型是 `&[T]`，读作“借来的一列 `T`”，是第 7 章的切片。`target`（目标）的类型是 `&U`，借来的一个 `U`。
   - `count`（次数）先记 0。每找到一个，第 8 行就把它加 1。第 11 行只写了 `count`，没有分号。第 4 章讲过：最后一行不写分号，就是把这个值交出去。
   - 第二段不用改。`words`（单词）是一个列表，用 `vec![…]` 造的。`numbers`（数字）是一个数组，用方括号写，第 5 章见过。
   - 两种都能传给 `count_matches`。它收的是切片 `&[T]`。把 `Vec` 借出去，交过去的就是它里面装的那一串。数组借出去也一样。第 10 章的 `largest` 练习就是这样传的。
4. 提示，两处：
   - (1) 想想这一章 `position_of` 那一段，`where` 下面写的是什么。这里一模一样。只提一个要求，写在 `T:` 的后面。这一处自己写，写完再对照参考答案。
   - (2) 写 `item == target`。`item` 是借来的一个 `T`，`target` 是借来的一个 `U`。`==` 背后的清单是 `PartialEq`，第 10 章讲过。
5. 运行 `cargo run`。应该打印两行：`2`、`3`。
6. 想一想：把 (1) 处的 `PartialEq<U>` 写成 `PartialEq`，去掉尖括号那部分，会怎样？先猜，再试。编译器报 `E0277`，第 10 章见过。结论那行说的是：`T` 不能和 `U` 比较。少了 `<U>`，编译器只当 `T` 会和自己那种类型比，不知道它还要会和 `U` 比。看完改回去。

<details>
<summary>🔑 参考答案</summary>

```rust
fn count_matches<T, U>(items: &[T], target: &U) -> usize
where
    T: PartialEq<U>,
{
    let mut count = 0;
    for item in items {
        if item == target {         // item 是借来的 T，target 是借来的 U
            count += 1;
        }
    }
    count
}
```

第二段不用改，就是题目里那段。

**关键要点**：`T: PartialEq<U>` 把两个空格联系了起来。列表里是一种类型，要找的目标可以是另一种。同一个函数，既数得了 `String` 列表里的 `&str`，也数得了整数列表里的整数。编译的时候，编译器为这两种搭配各抄一份专用代码。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：三种本领，三张清单</strong>（点击展开）</summary>

**挑战**：写一个泛型函数 `award`（发奖）。它从两个值里挑出较大的那一个，打印出来，再复制两份，装进一个列表交出去。数字能用，文字也能用。函数体用到三种本领。约束由你来写。

1. 上一题的 `count` 项目还在，就在它里面做。提示符的最后要是 `count`。还没建 `count` 项目的话，照上一题第 1 步建一个。把 `src/main.rs` 换成下面两段，中间空一行。第一段有一处空位 `/*  */`，填法和上一题一样。

```rust,ignore
fn award<T>(a: &T, b: &T) -> Vec<T>
where
    /*  */                      // (1) 函数体用到三种本领，这里要列三张清单
{
    let winner = if a > b { a } else { b };
    println!("winner: {winner:?}");
    let mut prizes = Vec::new();
    prizes.push(winner.clone());
    prizes.push(winner.clone());
    prizes
}
```

```rust,ignore
fn main() {
    println!("{:?}", award(&3, &9));            // 先打印 winner: 9，再打印 [9, 9]
    println!("{:?}", award(&"pear", &"fig"));   // 先打印 winner: "pear"，再打印 ["pear", "pear"]
}
```

2. 先看懂给出的部分。行号是第一段的，照原样数。这时文件里还没有 `use` 那一行：
   - `-> Vec<T>` 是交出去的东西：一个列表，里面装的是 `T`，第 5 章讲过。
   - 第 5 行用 `>` 比大小，用 `if` 和 `else` 挑出较大的那一个。和前面 `show_bigger` 是一个写法。`winner`（获胜者）是借来的那一个，类型是 `&T`。
   - 第 6 行用 `{:?}` 打印 `winner`。
   - 第 7 行 `Vec::new()` 造一个空列表，起名 `prizes`（奖品）。第 8、9 行各放进去一份 `winner` 的副本。`clone()` 是复制出一份独立的副本，第 10 章讲过。
   - 第 10 行只写了 `prizes`，没有分号，是把列表交出去，和上一题的 `count` 一样。第二段不用改。
3. 提示，一处。它分三步：
   - 第一步，逐行看函数体。第 5 行、第 6 行、第 8 行各用到一种本领。
   - 第二步，找出每种本领对应哪张清单。前两种，去前面“进阶：这一章常见的三个错误”的错误一看。那里改对的 `show_bigger`，约束里列的就是这两张。第三种是复制。第 10 章讲 `pick` 时写过 `T: PartialOrd + Clone`，里面就有它。
   - 第三步，把三张清单用 `+` 连起来，写在 `T:` 的后面。`Debug` 住在 std 里面的 fmt 里，不写全名就得先 `use` 请进来。原因在前面“进阶：约束就是对填进空格的类型提的要求”那一节讲过。所以在文件最上面写一行 `use std::fmt::Debug;`。这一处自己写，写完再对照参考答案。
   - 写完以后，文件里后面的行号各多 1。比如 `.clone()` 第一次出现，原来在第 8 行，现在在第 9 行。
4. 运行 `cargo run`。应该打印四行：`winner: 9`、`[9, 9]`、`winner: "pear"`、`["pear", "pear"]`。前两行是第一次调用，后两行是第二次。
5. 想一想：把 `prizes.push(winner.clone());` 这一行里的 `.clone()` 去掉，改成 `prizes.push(winner);`，行不行？先猜，再试。不行。`winner` 是借来的 `&T`，列表要装的是 `T` 本身，所以要先复制一份。编译器报 `E0308`，类型不匹配，第 10 章见过。看完改回去。

<details>
<summary>🔑 参考答案</summary>

```rust
use std::fmt::Debug;
fn award<T>(a: &T, b: &T) -> Vec<T>
where
    T: PartialOrd + Clone + Debug,
{
    let winner = if a > b { a } else { b };
    println!("winner: {winner:?}");
    let mut prizes = Vec::new();
    prizes.push(winner.clone());
    prizes.push(winner.clone());
    prizes
}
```

第二段不用改，就是题目里那段。参考答案多了第 1 行的 `use`，所以行号比题目里各多 1。

**关键要点**：约束是从函数体里读出来的。`>` 要 `PartialOrd`，`{:?}` 要 `Debug`，`clone()` 要 `Clone`。三张清单用 `+` 连起来。少一张就会报错，可报错不一定落在你以为的那一行。少了 `Debug`，报的是 `E0277`，落在打印那一行。少了 `Clone`，`.clone()` 那一行自己不报错。报的是 `E0308`，落在最后交出 `prizes` 的那一行。

</details>
</details>

***
