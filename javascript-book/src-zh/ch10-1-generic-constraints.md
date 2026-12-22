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

***
