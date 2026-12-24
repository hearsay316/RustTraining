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

第 10 章里的泛型只带短短的约束，比如 `T: PartialOrd`。真实的代码需要更多——几个约束、把两个类型参数联系在一起的约束，还有自带一个类型的 trait。这一章就来补上这几样工具。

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

约束还不止一个。函数体里每用到一种本领，约束里就要有对应的那张清单；少写一张，编译器就会指出是哪一行需要它。下面这个函数要用到三种本领，先看 JavaScript 的写法。

```js
// JavaScript —— 函数用到了三种本领，却一样都没有写明
function award(scores, copies) {
  let best = scores[0];
  for (const score of scores) {
    if (score > best) best = score;       // 用到“会比较大小”
  }
  console.log("best:", best);             // 用到“能打印”
  return Array(copies).fill(best);        // 用到“能复制出几份”
}

console.log(award([3, 9, 5], 3));          // 先打印 best: 9，再打印 [ 9, 9, 9 ]
console.log(award(["pear", "fig"], 2));    // 先打印 best: pear，再打印 [ 'pear', 'pear' ]
// 第三次：先打印 best: { name: 'Ada' }，再打印 [ { name: 'Ada' }, { name: 'Ada' } ] —— 悄悄算错了
console.log(award([{ name: "Ada" }, { name: "Grace" }], 2));
```

上面这段 JavaScript 代码做的事：`award(scores, copies)` 先把 `scores` 的第一项当成临时的最高分，再一项一项往后比，谁的分数大就换谁。然后打印最高分，最后用 `Array(copies).fill(best)` 造出一个有 `copies` 项的数组，每一项都是这个最高分。前两次调用传的是数字和字符串，它们都能比大小，结果是对的。第三次传的是两个对象：对象和对象之间没法用 `>` 比大小，比较的结果永远是“不大于”，所以 `best` 一直是第一项 `{ name: "Ada" }`——程序不报错，答案却是错的。

```rust
// Rust —— 用到几种本领，就在 where 里列几张清单
use std::fmt::Debug;

fn award<T>(scores: &[T], copies: usize) -> Vec<T>
where
    T: PartialOrd + Clone + Debug,
{
    let mut best = scores[0].clone();     // Clone：先复制一份
    for score in scores {
        if *score > best {                // PartialOrd：比较大小
            best = score.clone();         // Clone：把胜出的这一项复制下来
        }
    }
    println!("best: {best:?}");           // Debug：打印
    let mut result = Vec::new();
    for _ in 0..copies {
        result.push(best.clone());        // Clone：再复制几份
    }
    result
}

#[derive(Debug, Clone)]
struct Player {
    name: String,
    points: u32,
}

fn main() {
    println!("{:?}", award(&[3, 9, 5], 3));           // 先打印 best: 9，再打印 [9, 9, 9]
    println!("{:?}", award(&["pear", "fig"], 2));     // 先打印 best: "pear"，再打印 ["pear", "pear"]

    let players = [
        Player { name: String::from("Ada"), points: 9 },
        Player { name: String::from("Grace"), points: 4 },
    ];
    println!("{} has {} points", players[0].name, players[0].points);   // Ada has 9 points
    // println!("{:?}", award(&players, 1));          // ❌ error[E0277]: can't compare `Player` with `Player`（Player 还不会比较大小）
}
```

上面这段 Rust 代码做的事：`award` 和 JavaScript 版做的是同样的事，区别全在签名上。`where` 下面那一行 `T: PartialOrd + Clone + Debug` 里，`+` 读作“同时满足”：`T` 既会比较大小，又能复制一份，还能打印。函数体里每一种用法的旁边，都注了它需要哪张清单；删掉其中任何一张，编译器就会在用到它的那一行报错，并在提示里告诉你该补哪张清单（第 10 章的“常见错误”里看过同类的报错）。循环里的 `score` 是借来的引用，所以比较之前要先写 `*score`，意思是“它背后那个值”（`*` 的用法第 7 章讲过）。

`main` 里造了两个带分数的 `Player`。`Player` 能打印、也能复制，可它还没学会比较大小——编译器不知道该按名字比还是按分数比。所以 `award(&players, 1)` 编译不过，报 `E0277`；JavaScript 版里悄悄算错的那一次，在这里根本跑不起来。想让 `Player` 能比较，可以给它加上 `#[derive(PartialEq, PartialOrd)]`，让编译器按字段的先后顺序替你比较：先比 `name`，分不出高低再比 `points`。这是你的决定，编译器不会替你猜。

### impl Trait 的细节

`impl Trait` 有两种用法，它们的表现不一样。

**用在参数位置**，`fn print(item: &impl Summary)` 是 `fn print<T: Summary>(item: &T)` 的简写。两者的区别，要到有两个这样的参数时才看得出来：`fn both(a: impl Summary, b: impl Summary)` 允许 `a` 和 `b` 是不同的类型，而 `fn both<T: Summary>(a: T, b: T)` 要求它们是同一个类型。所以参数必须一致的时候，就用给类型参数起名字的写法（`<T: Summary>`）。

**用在返回位置**，`-> impl Summary` 承诺的是恰好一种具体类型，它在函数内部选定，对调用者保密。由此带来两条限制：

- 所有分支必须返回同一种类型（第 10 章看过那个报错了）。
- 调用者只能用这个 trait 上的方法：不能写 `let x: ConcreteType = f();`（`ConcreteType` 在这里代表某个具体的类型名），也不能把这个值传给一个要具体类型的函数。

约束可以组合：`-> impl Summary + Clone` 返回的类型要同时满足两张能力清单。

第二条限制在 TypeScript（给 JavaScript 加上类型标注的一种写法）里也能看到：函数的返回类型一旦写成接口，调用的人就只看得到接口上的方法。第一条限制在 TypeScript 里就没有：那边的函数可以在不同分支里返回不同类型的对象，第 10 章讲过，那种写法对应的是 Rust 的 `Box<dyn Trait>`。

```ts
// TypeScript —— 返回类型写成接口，函数里面选的是哪个类型，外面不用知道
interface Summarizable {
  summarize(): string;
}

function make(): Summarizable {
  const article = {
    title: "Draft",
    summarize() {
      return `Article: ${this.title}`;
    },
  };
  return article;                  // article 有 summarize 方法，所以符合接口
}

const a = make();
console.log(a.summarize());        // Article: Draft
// console.log(a.title);           // ❌ 编译报错：类型 Summarizable 上没有 title 这个属性
```

上面这段 TypeScript 代码做的事：`make()` 的返回类型写的是 `Summarizable`，也就是第 10 章见过的那个接口，它只要求有一个 `summarize()` 方法。函数里造了一个带 `title` 属性和 `summarize()` 方法的对象，把它返回。调用的人拿到的 `a`，类型是 `Summarizable`：调用 `a.summarize()` 没问题；想读 `a.title` 却不行，因为接口上没有承诺过这个属性——哪怕程序运行的时候它其实在那里。

```rust
// Rust —— 返回位置写的是“承诺”，调用者只能用承诺过的本领
trait Summary {
    fn summarize(&self) -> String;
}

#[derive(Clone)]
struct Article {
    title: String,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("Article: {}", self.title)
    }
}

fn make() -> impl Summary {
    Article { title: String::from("Draft") }
}

fn make_copyable() -> impl Summary + Clone {
    Article { title: String::from("Draft") }
}

fn main() {
    let a = make();
    println!("{}", a.summarize());     // Article: Draft —— Summary 承诺过的方法
    // println!("{}", a.title);        // ❌ error[E0609]: no field `title` on type `impl Summary`（调用的人看不见 Article 的字段）
    // let backup = a.clone();         // ❌ error[E0599]: no method named `clone` found for opaque type `impl Summary`（没承诺过能复制）

    let b = make_copyable();
    let backup = b.clone();            // ✅ 返回类型里承诺了 Clone
    println!("{} | {}", b.summarize(), backup.summarize());    // Article: Draft | Article: Draft
}
```

上面这段 Rust 代码做的事：`make()` 的返回类型是 `impl Summary`，意思是“某一种会做 `Summary` 的类型，具体是哪种不告诉你”。所以 `a.summarize()` 没问题，`a.title` 却不行——和 TypeScript 那段是同一个道理：只看得到承诺过的东西。想复制也不行：`Article` 虽然 `#[derive(Clone)]` 了，返回类型里却没有承诺 `Clone`，调用的人不知道这件事。`make_copyable()` 把返回类型写成 `impl Summary + Clone`，多承诺了一张清单，`b.clone()` 就能用了。

### 不是每个 trait 都能当 dyn Trait 用

> **📖 名词解释**（这一节的新面孔）
> - **`Self`**：在 trait 里写 `Self`，指的是“实现这个 trait 的那个类型”。比如下文 `Counter` 实现 `Iterator` 时，`Self` 就是 `Counter`。
> - **`Box`**：一个信封。什么大小的东西都能装进去，拿着信封的人不用知道里面装的是什么、有多大。第 9 章讲过。

trait 对象是运行时通过一张方法表去找方法的。这只有在每个方法对每种类型都长得一模一样时才行得通，所以一个 trait 如果有方法直接交回一个 `Self` 类型的值（只交回 `&Self` 这样的引用也不行），或者有自带类型参数的方法，就不能当成 `dyn Trait` 用。这时编译器报 `E0038`，原话是 `the trait … is not dyn compatible`，意思就是这个 trait 不能当作 `dyn Trait` 用。`Box<dyn Clone>` 之所以不存在，就是因为 `clone` 返回的是 `Self`。你自己去试，编译器给出的理由会是 `Clone` 要求 `Self: Sized`，也就是“类型的大小在编译时就得知道”。第 10 章说过，编译器并不知道一个 trait 对象具体多大，所以它同样当不了 `Clone`。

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
> - **接口（interface）**：TypeScript 里给一种“形状”起的名字。第 10 章讲过。
> - **适配器（adapter）**：搭在迭代器这条传送带上加工元素的方法，比如 `map`（每个元素变一下）、`filter`（只留下符合条件的）、`sum`（加起来）、`collect`（把元素收进一个列表这样的容器）。

TypeScript 把迭代器写成一个带类型参数的接口：`interface Iterator<T>`。Rust 把那个类型**放进** trait 里面：

```rust
// Rust —— 标准库里 Iterator trait 的定义（节选）
trait Iterator {
    type Item;                        // 这个迭代器吐出来的东西的类型

    fn next(&mut self) -> Option<Self::Item>;
}
```

`type Item` 是一个空格，每个实现自己填上具体的类型；`Self::Item` 读作“实现这个 trait 的那种类型选的 `Item`”。下面是一个从 1 数到某个上限的迭代器：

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

上面这段 Rust 代码做的事：`Counter` 记着“数到几了”和“数到哪儿为止”。每调用一次 `next`，计数加一并返回 `Some(当前数字)`；到了上限就返回 `None`。只要实现了 `Iterator`，标准库里所有的“适配器”——`map`、`filter`、`sum`、`collect`——都能用在这个类型上。所以 `total(…)` 能把 1 到 5 加起来，打印 `15`；`main` 的后半段能把 1、2、3 各乘以 2，再收集成一个列表，打印 `[2, 4, 6]`。第 12 章会细讲这些。

约束 `Iterator<Item = u32>` 读作“吐出来的东西是 `u32` 的迭代器”。一个实现只选一次自己的 `Item`：`Counter` 永远吐出 `u32`。这就是它和类型参数的区别——不存在 `Counter<i64>` 这种东西。

关联类型不是 `Iterator` 的专利，你自己的 trait 也可以带一个。先看 JavaScript 里一个“什么容器都能用”的函数，它靠的是长得像。

```js
// JavaScript —— 只要对象有 length 和下标，这个函数就能用
function describe(collection) {
  if (collection.length === 0) return "0 items, empty";
  return `${collection.length} items, first is ${collection[0]}`;
}

console.log(describe([3, 9, 5]));          // 3 items, first is 3
console.log(describe(["pear", "fig"]));    // 2 items, first is pear
```

上面这段 JavaScript 代码做的事：`describe(collection)` 不关心 `collection` 是哪一种东西，它只用到两样：`length`（有几项）和 `[0]`（第一项）。一项都没有的时候（`collection.length === 0`，`===` 读作“严格相等”），它交回 `"0 items, empty"`；否则交回一句话——反引号包起来的那句里，`${…}` 的位置会填上大括号里算出来的值。数组正好有这两样，所以数字数组和字符串数组都能传进去，分别打印出 `3 items, first is 3` 和 `2 items, first is pear`。函数没有把这个要求写出来，全靠调用的人自觉：传一个数字 `42` 进来也没人拦着，函数照样交回一句没意义的话，`undefined items, first is undefined`（`undefined` 的意思是“这里没有值”）。

```rust
// Rust —— 自己写一个带关联类型的 trait
use std::fmt::Debug;

trait Collection {
    type Item;                              // 这个集合里装的东西

    fn count(&self) -> usize;
    fn first(&self) -> Option<&Self::Item>;
}

struct Scores(Vec<u32>);

struct Playlist(Vec<String>);

impl Collection for Scores {
    type Item = u32;                        // Scores 里装的是 u32

    fn count(&self) -> usize {
        self.0.len()
    }

    fn first(&self) -> Option<&u32> {
        self.0.first()
    }
}

impl Collection for Playlist {
    type Item = String;                     // Playlist 里装的是 String

    fn count(&self) -> usize {
        self.0.len()
    }

    fn first(&self) -> Option<&String> {
        self.0.first()
    }
}

// 对任何 Collection 都管用的函数
fn describe<C>(collection: &C) -> String
where
    C: Collection,
    C::Item: Debug,                         // C 里装的东西要能打印
{
    match collection.first() {
        Some(first) => format!("{} items, first is {:?}", collection.count(), first),
        None => format!("{} items, empty", collection.count()),
    }
}

fn main() {
    let scores = Scores(vec![3, 9, 5]);
    let playlist = Playlist(vec![String::from("pear"), String::from("fig")]);
    println!("{}", describe(&scores));      // 3 items, first is 3
    println!("{}", describe(&playlist));    // 2 items, first is "pear"
}
```

上面这段 Rust 代码做的事：`trait Collection` 规定“一个集合要会做两件事”：说出自己有几项（`count`），交出第一项（`first`；空集合交回 `None`）。`type Item;` 是空格，由每个实现自己填：`Scores` 填 `u32`，`Playlist` 填 `String`。所以两个 `impl` 里 `first` 的返回类型不一样，一个是 `Option<&u32>`，一个是 `Option<&String>`。`describe` 完全不知道自己拿到的是 `Scores` 还是 `Playlist`，它的 `where` 子句写了两条约束：`C` 是一个 `Collection`；`C::Item` 能打印。`C::Item` 读作“`C` 这种集合的 `Item` 类型”，第二条约束就是加在这个关联类型上的。

和 JavaScript 版的区别：那边靠“长得像”，有 `length` 和 `[0]` 就行；这边要先有 `impl Collection for …` 这份声明，函数签名里也把要求写全了。

### 泛型实现和新类型模式

> **📖 名词解释**（这一节的新面孔）
> - **`Display`**：“能把值变成文字给人看”的能力清单。第 10 章讲过。
> - **元组结构体（tuple struct）**：字段不起名字的结构体，写起来像 `struct Users(Vec<String>);`。包在里面的值按位置取，第一个就是 `.0`。

**泛型实现**（blanket implementation）是为一整类类型一口气写的 `impl`。标准库里到处都是；你已经用过一个，它实际上就是 `impl<T: Display> ToString for T`，读作“每一个实现了 `Display` 的类型 `T`，都有 `ToString` 这张清单”：每一个能打印的类型，都白得一个 `to_string()` 方法。

第 10 章讲过一条规则：只能为自己的 crate 里定义的类型或 trait 写 `impl`。你没法给 `Vec<String>` 加方法，但可以用自己的**新类型**把它包起来，然后想加什么就加什么：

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

### 常见错误

泛型函数忘了写约束的报错，第 10 章的“常见错误”已经看过。这一章再看两个新的。

**错误一：`dyn Iterator` 后面忘了写 `Item`。**

```rust,ignore
// Rust —— ❌ 想把一个迭代器装进 Box，却没说它吐出来的是什么类型
fn main() {
    let numbers = vec![1, 2, 3];
    let all: Box<dyn Iterator> = Box::new(numbers.into_iter());
    for n in all {
        println!("{n}");
    }
}
```

```text
error[E0191]: the value of the associated type `Item` in `Iterator` must be specified
 --> src/main.rs:4:22
  |
4 |     let all: Box<dyn Iterator> = Box::new(numbers.into_iter());
  |                      ^^^^^^^^
  |
help: specify the associated type
  |
4 |     let all: Box<dyn Iterator<Item = /* Type */>> = Box::new(numbers.into_iter());
  |                              +++++++++++++++++++
```

`numbers.into_iter()` 把这个列表变成一个迭代器，一次交出一个数字。`dyn Iterator` 只说了“它是个迭代器”，没说它吐出来的是什么。trait 对象要到程序运行时才查表找方法，表上每个方法交回什么类型，必须提前写死，所以 `Item` 在这里不能留空。箭头指着 `Iterator` 这个词，`help:` 已经把该补的那一段替你写好了，只要把 `/* Type */` 换成真正的类型：

```rust
// Rust —— ✅ 写明 Item：这个 trait 对象吐出的是 i32
fn main() {
    let numbers = vec![1, 2, 3];
    let all: Box<dyn Iterator<Item = i32>> = Box::new(numbers.into_iter());
    for n in all {
        println!("{n}");                  // 1、2、3 各占一行
    }
}
```

只有 `dyn Trait` 才有这个要求。前面 `total` 的参数写的是 `impl Iterator<Item = u32>`，那种写在参数位置的 `impl Iterator`，就算不写 `Item`，签名这一行也不报错；只有函数体里真要用到“吐出来的东西是什么类型”的时候，编译器才会在用到的那一行报错。

**错误二：以为新类型会自动带上原来的方法。**

```rust,ignore
// Rust —— ❌ Users 里包着一个 Vec，可 push 不是 Users 的方法
struct Users(Vec<String>);

fn main() {
    let mut users = Users(vec![String::from("Ada")]);
    users.push(String::from("Grace"));
    println!("{}", users.0.len());
}
```

```text
error[E0599]: no method named `push` found for struct `Users` in the current scope
 --> src/main.rs:6:11
  |
2 | struct Users(Vec<String>);
  | ------------ method `push` not found for this struct
...
6 |     users.push(String::from("Grace"));
  |           ^^^^ method not found in `Users`
  |
help: one of the expressions' fields has a method of the same name
  |
6 |     users.0.push(String::from("Grace"));
  |           ++
```

新类型是一个全新的类型：对编译器来说，`Users` 和 `Vec<String>` 没有亲戚关系，`Vec` 的方法一个也不会自动带过来。箭头指着 `push`，说 `Users` 上找不到这个方法。`help:` 很贴心：它发现 `users` 的一个字段（也就是 `.0`）上有同名的方法，于是给出了最省事的改法——写成 `users.0.push(…)`，先拿到包在里面的那个列表，再调用它的 `push`。想让用的人根本不用知道里面包的是谁，就自己写一个方法：

```rust
// Rust —— ✅ 想要哪个方法，就在新类型上自己写一个
struct Users(Vec<String>);

impl Users {
    fn add(&mut self, name: &str) {
        self.0.push(String::from(name));    // 用 .0 拿到包在里面的 Vec，再调用它的 push
    }
}

fn main() {
    let mut users = Users(vec![String::from("Ada")]);
    users.add("Grace");
    println!("{:?}", users.0);              // ["Ada", "Grace"]
}
```

这是新类型模式的代价：原来类型上的方法，要用到哪个，就得自己写哪个（或者直接写 `users.0.push(…)`）。换来的是上一节说的那点好处——一个完全属于你的类型名。

### 深入一点：用 PhantomData 给类型打标记

> **📖 名词解释**（这一节的新面孔）
> - **`PhantomData<T>`**：标准库里一个特殊的类型，名字的意思是“幻影数据”——类型里有它，内存里却没有它。它不占任何内存，写在字段里只是为了告诉编译器：“这个类型把自己当作装着一个 `T`”。它在标准库的 `marker` 模块里，所以要先写 `use std::marker::PhantomData;`。
> - **品牌类型（branded type）**：TypeScript 里的一种写法：给一个普通的类型（比如字符串）加一个只存在于编译期的记号，让“用户编号”和“订单编号”变成两种不同的类型。

前面的新类型模式给一个类型包上了一层壳。最后再看一个更巧的用法：把类型参数当作“标签”，让几种长得一模一样的东西变成不同的类型。先看问题出在哪里。

```js
// JavaScript —— 用户编号和订单编号都是普通数字，拿混了也没人发现
function ship(orderId, userId) {
  return `shipping order ${orderId} to user ${userId}`;
}
const user = 42;
const order = 7;

console.log(ship(order, user));    // shipping order 7 to user 42
console.log(ship(user, order));    // shipping order 42 to user 7 —— 传反了，照样运行
```

上面这段 JavaScript 代码做的事：`ship(orderId, userId)` 收两个编号，拼出一句话。`user` 和 `order` 都是普通的数字。第二次调用把两个参数传反了，程序照常运行，打印出一句张冠李戴的话——数字和数字之间没有任何记号，引擎看不出哪里不对。

> **💡 生活比喻**
> 学校的饭卡和图书卡长得一模一样，卡面上都只有一个号码。要是只有号码，把饭卡号填到借书单上，谁也发现不了。所以每张卡的背面都印着一行小字：“饭卡”或者“图书卡”。这行小字不占地方，也不参与刷卡，却让两种卡成了两种不同的东西。
>
> 对应到程序里：卡面上的号码是结构体里真正的字段（一个 `u32`）；背面的那行小字就是 `PhantomData`，一个不占内存的标记，写成 `PhantomData<User>` 或 `PhantomData<Order>`；于是 `Id<User>` 和 `Id<Order>` 成了两个不同的类型，互相传错时编译器认得出来。

TypeScript 里有一招叫品牌类型，做的是同一件事：

```ts
// TypeScript —— 品牌类型：给 string 的背面加一行“这是哪种编号”的小字
type UserId = string & { readonly brand: "user" };
type OrderId = string & { readonly brand: "order" };

function ship(order: OrderId): string {
  return `shipping order ${order}`;
}

const user = "u-42" as UserId;
const order = "o-07" as OrderId;

console.log(ship(order));       // shipping order o-07
// console.log(ship(user));     // ❌ 编译报错：UserId 不能当成 OrderId 用
```

上面这段 TypeScript 代码做的事：`UserId` 的定义里，`&` 的意思是“既是 `string`，又带一个 `brand` 属性”；`brand` 前面的 `readonly` 表示只读，这个属性的值固定是 `"user"`。程序运行的时候，它仍然只是一个普通的字符串，记号只在编译时存在。`ship` 只收 `OrderId`，所以传 `order` 没问题，传 `user` 编译器就报错。`as UserId` 是在向编译器担保“这是一个用户编号”，记号得由读出编号的那段代码负责贴上。

Rust 用新类型模式加上 `PhantomData` 来做同一件事：

```rust
// Rust —— PhantomData 是一行“不占地方的小字”：Id<User> 和 Id<Order> 从此是两个类型
use std::marker::PhantomData;

struct User;                    // 空壳类型：不带任何数据，这里只拿它的名字当标签
struct Order;

struct Id<T> {
    number: u32,
    marker: PhantomData<T>,     // 标记：字段里没有 T，类型的名字里却留下了 T
}

impl<T> Id<T> {                 // 一套代码，管所有种类的编号
    fn new(number: u32) -> Id<T> {
        Id { number, marker: PhantomData }
    }
}

fn ship(order: Id<Order>) -> String {
    format!("shipping order {}", order.number)
}

fn main() {
    let user: Id<User> = Id::new(42);
    let order: Id<Order> = Id::new(7);
    println!("{}", ship(order));                         // shipping order 7
    // println!("{}", ship(user));                       // ❌ error[E0308]: mismatched types（要的是 Id<Order>，拿到的是 Id<User>）
    println!("{}", user.number);                         // 42 —— user 还在，它的编号是 42
    println!("{}", std::mem::size_of::<Id<User>>());     // 4 —— 和一个 u32 一样大：标记不占空间
}
```

上面这段 Rust 代码做的事：`Id<T>` 只有一个真正装数据的字段 `number`；另一个字段 `marker` 的类型是 `PhantomData<T>`。`T` 没有出现在任何装数据的字段里，只出现在这个标记上——要是把 `marker` 删掉，编译器会报 `E0392`，说类型参数 `T` 从来没有被用到，并且建议你正好加一个像 `PhantomData` 这样的标记。`struct User;` 和 `struct Order;` 是两个空壳类型，不带任何数据，这里只拿它们的名字当标签。`impl<T> Id<T>` 只写了一次，所有种类的编号就都有了 `new` 这个方法。

于是 `Id<User>` 和 `Id<Order>` 是两个不同的类型：`ship(user)` 编译不过，报 `E0308`（类型不匹配），因为编译器看得见两种编号背面的那行小字。而用第 10 章用过的 `size_of` 量一下，`Id<User>` 占 4 个字节，和一个普通的 `u32` 一样大——标记在运行时什么都不占。

什么时候该用它？只有一两种编号时，直接写两个元组结构体（像前面的 `Users` 那样）更简单。编号的种类多、字段和方法都相同，只有“身份”不同的时候，才值得多写一个类型参数。它也有管不到的地方：从文件或网络读进来的编号只是一个普通的数字，`Id::new(42)` 到底该算 `Id<User>` 还是 `Id<Order>`，编译器不知道，这要由读数据的那段代码负责选对。标记防的是“中途传错”，防不了“一开始就贴错”。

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

`next` 里有两个字符串方法是前面没见过的。`trim_start()` 和第 3 章的 `trim()` 是一家子：`trim()` 去掉两头的空白字符，`trim_start()` 只去掉开头连着的那些，这里就是空格。`split_at(end)` 从第 `end` 个字节的地方把一段文字切成两段，交回 `(前一段, 后一段)`，相当于第 3 章练习里用 `&email[..at]` 和 `&email[at..]` 切出来的那两段。还有一处要留意：`find(' ')` 找不到空格时交回 `None`，这时 `unwrap_or(self.remaining.len())` 就改用整段文字的长度当下标，于是整段文字都进了前一半，正好是最后一个单词。

**关键要点**：实现里选定了 `Item = &'a str`；又因为单词是从原文借来的，这个结构体就需要第 7.2 章讲的生命周期。除此之外，`collect`、`count`、`map` 这些方法都是实现 `Iterator` 时一起带来的。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：数一数出现了几次</strong>（点击展开）</summary>

**挑战**：写一个泛型函数 `count_matches`，数一数某个值在一个列表里出现了几次。它既要能数“装着 `String` 的列表里，某个借来的词 `&str` 出现了几次”，也要能数“整数列表里，某个整数出现了几次”。

1. 函数签名是 `fn count_matches<T, U>(items: &[T], target: &U) -> usize`：列表里的东西和要找的目标，是两个不同的类型参数。
2. 用 `where` 子句写约束。只要求一件事：`T` 能和 `U` 比较是否相等。
3. 在 `main` 里调用两次并打印：一次用装着 `String` 的列表和 `"rust"`，一次用 `&[i32]` 和 `1`。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 两个类型参数，一个把它们联系起来的约束
fn count_matches<T, U>(items: &[T], target: &U) -> usize
where
    T: PartialEq<U>,
{
    let mut count = 0;
    for item in items {
        if item == target {         // item 是 &T，target 是 &U：这样比较需要 T: PartialEq<U>
            count += 1;
        }
    }
    count
}

fn main() {
    let words = vec![String::from("rust"), String::from("book"), String::from("rust")];
    println!("{}", count_matches(&words, &"rust"));     // 2
    let numbers = [1, 2, 1, 1];
    println!("{}", count_matches(&numbers, &1));        // 3
}
```

**关键要点**：`T: PartialEq<U>` 把两个类型参数联系了起来：列表里是一种类型，要找的目标可以是另一种。同一个函数既处理了 `String` 加 `&str`，又处理了两个 `i32`——编译的时候，编译器为这两种搭配各抄了一份专用代码。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：一个 trait，两种记分方式</strong>（点击展开）</summary>

**挑战**：自己定义一个带关联类型的 trait，并把它实现两次。

篮球队用整数记分，跳水队用小数记分。两种队都要能交出自己最好的一次成绩。

1. 定义 `trait Team`，里面有一个关联类型 `type Score;`，和一个方法 `fn best(&self) -> Self::Score;`。
2. 定义 `struct Basketball(Vec<u32>);` 和 `struct Diving(Vec<f64>);`，分别为它们实现 `Team`：`Basketball` 的 `Score` 是 `u32`，`Diving` 的 `Score` 是 `f64`。`best` 交出列表里最大的那个数（题目保证列表不是空的）。
3. 写一个泛型函数 `fn report<T>(team: &T) -> String`，用 `where` 子句要求 `T` 实现了 `Team`，并且 `T::Score` 实现了 `Display`（能用 `{}` 打印）。
4. 在 `main` 里对两种队各调用一次 `report` 并打印。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 关联类型由每个实现自己选
use std::fmt::Display;

trait Team {
    type Score;                          // 这种队用哪种类型记分

    fn best(&self) -> Self::Score;
}

struct Basketball(Vec<u32>);
struct Diving(Vec<f64>);

impl Team for Basketball {
    type Score = u32;

    fn best(&self) -> u32 {
        let mut best = self.0[0];        // 列表是空的，这一行就会 panic
        for score in &self.0 {
            if *score > best {
                best = *score;
            }
        }
        best
    }
}

impl Team for Diving {
    type Score = f64;

    fn best(&self) -> f64 {
        let mut best = self.0[0];
        for score in &self.0 {
            if *score > best {
                best = *score;
            }
        }
        best
    }
}

fn report<T>(team: &T) -> String
where
    T: Team,
    T::Score: Display,
{
    format!("best: {}", team.best())
}

fn main() {
    let basketball = Basketball(vec![21, 35, 28]);
    let diving = Diving(vec![7.5, 8.2, 6.9]);
    println!("{}", report(&basketball));    // best: 35
    println!("{}", report(&diving));        // best: 8.2
}
```

**关键要点**：`type Score;` 这个空格，由每个实现自己填一次：`Basketball` 填 `u32`，`Diving` 填 `f64`，所以同一个 `best` 方法在两个实现里的返回类型不一样。泛型函数 `report` 不需要知道队是哪一种，它只要求 `T: Team`，再加上一条加在关联类型上的约束 `T::Score: Display`。

</details>
</details>

***
