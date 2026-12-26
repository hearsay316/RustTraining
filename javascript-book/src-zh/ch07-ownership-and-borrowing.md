## 所有权与借用

> **你将学到什么：** 为什么写了 `let other = cart` 以后，`cart` 就不能再用了（在 JavaScript 里两边都能用，因为它复制的是引用）；所有权的三条规则；`Copy` 类型和会“移动”的类型有什么区别；用 `&` 和 `&mut` 把东西借出去用；借用的两条规则；切片是什么；Rust 怎样用所有权来代替垃圾回收。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **所有权（ownership）**：在 Rust 里，每个值都有唯一的主人。谁是主人，谁说了算：只有主人能决定这个值什么时候不要了、可以扔掉。
> - **移动（move）**：把一个值的主人换成别人。原来的主人把它交出去以后，自己就不能再用它了。
> - **借用（borrow）**：不动所有权，只是向主人借来用一用。用完要还，东西还是主人的。
> - **引用（reference）**：一张“指路牌”，上面写着“东西在那里”，它本身不是东西。JavaScript 的变量里装的就是这样的指路牌。
> - **切片（slice）**：Rust 里“只借来看一段”的东西。它不复制，直接指向一串值里连续的一小段。第 5 章讲过。
> - **垃圾回收（garbage collection）**：JavaScript 引擎（负责运行 JavaScript 代码的程序）里的清洁工。它时不时巡一圈，发现哪个值已经没人用了，就把占的内存收回去。干这件活的程序叫垃圾回收器（garbage collector）。
> - **`Copy`**：Rust 里一类可以直接“复印”的小东西，比如数字和布尔值（`true` / `false`）。
> - **编译器（compiler）**：把你写的代码翻译成计算机能执行的指令的程序。Rust 的编译器很严格，翻译之前会先检查代码有没有违反规则。
> - **内存（memory）**：程序运行时存放数据的地方，可以想成一排带编号的储物格。

这一章是 Rust 和 JavaScript 真正拉开差距的地方。整章只讲一个问题：**一个值归谁所有，谁有资格动它？** 写 JavaScript 的时候你几乎从不用想这个问题，因为有引擎在背后帮你收拾。Rust 没有这个清洁工，所以规则要明明白白写出来——而且编译器会在程序运行之前就替你检查一遍。

先打个比方。

> **💡 生活比喻**
> JavaScript 的办法像“共用一间工具房”。谁需要锤子，就去拿一张写着“锤子在 3 号柜”的便条。便条可以复印好多张，人手一张，而且谁都可以拿着便条去用这把锤子，甚至把它改一改。工具房还有个管理员，定期巡一圈，发现某件工具已经没有任何便条指着它了，就把它收走。
>
> Rust 的办法像“工具登记制”。每件工具上都写着唯一的一个负责人。别人想用，要么负责人把工具交给对方（所有权移动了），要么负责人把工具借给对方用一会儿（借用），用完必须还。
>
> 对应到程序里：便条（也就是前面说的指路牌）是引用；工具房的管理员是垃圾回收器；“交给对方”是移动（move）；“借出去用一会儿”是借用（borrow）。

### JavaScript 的做法：大家共用一个引用

在 JavaScript 里，一个对象或者数组放在内存里的某个地方，变量里装的只是指向它的引用。把变量赋给另一个变量，复制的是引用，东西本身没有动。

```js
// JavaScript —— 对象和数组是靠引用共用的
const cart = ["apple", "bread"];
const other = cart;            // 复制的是引用，不是数组本身
other.push("milk");
console.log(cart);              // ["apple", "bread", "milk"] —— 还是同一个数组

function take(items) {
  items.push("pear");           // 调用者手里的数组也跟着变了
}
take(cart);
console.log(cart.length);       // 4
```

上面这段 JavaScript 代码做的事：先建了一个购物车数组 `cart`，里面有两件商品。`const other = cart` 并没有复制数组，只是让 `other` 也指向同一个数组。所以往 `other` 里 `push`（往末尾加一项）一个 `"milk"`，打印 `cart` 时也能看到它。接着定义了一个函数 `take`，它收到数组以后往里面加了一个 `"pear"`；传进去的同样是这个数组的引用，所以调用完以后 `cart` 的长度（`length`）变成了 4。

在这个过程中，数组从来没有被“用掉”。想让多少个变量指向同一个对象都行，而且每一个都可以去改它。直到最后一个引用也消失，垃圾回收器才会把内存收回去。

```js
// JavaScript —— 想要一份副本，得明确地复制
const cart = ["apple", "bread"];
const copy = [...cart];         // 新建一个数组，内容相同
copy.push("milk");
console.log(cart.length);        // 2 —— 原数组没有变
```

`[...cart]` 里的 `...` 叫展开运算符，意思是“把 `cart` 里的元素一个一个摊开，装进一个新数组”。这样得到的 `copy` 是一个全新的数组，改它不会影响 `cart`。

### Rust 的做法：只有一个主人

在 Rust 里，每个值在同一时刻恰好有一个主人：就是手里握着它的那个变量。把它赋给另一个变量，等于把它交出去，这叫**移动**。

```rust
// Rust —— 每个值只有一个主人
fn main() {
    let cart = vec!["apple", "bread"];
    let other = cart;             // 这个 Vec 被“移动”（move）了：现在归 other
    // println!("{:?}", cart);    // ❌ error[E0382]: borrow of moved value: `cart`（用了已经被移走的值）
    println!("{:?}", other);      // ["apple", "bread"]
}
```

上面这段 Rust 代码做的事：`vec![...]` 建了一个 `Vec`（第 5 章讲过的、可以变长的列表），交给变量 `cart`。`let other = cart` 把这个 `Vec` 的所有权从 `cart` 手里移动到了 `other` 手里。之后再想用 `cart`，编译器就会报错 `E0382`，意思是“你用了一个已经被移走的值”，所以那一行只能注释掉。

注意，移动的时候什么都没有复制：还是原来那块内存，只是现在归 `other` 所有；而编译器拒绝你再用 `cart`。为什么这样设计？因为如果允许两个主人同时存在，就又回到了前面 JavaScript 那种“谁都能改、改了别人也不知道”的局面。如果你确实想要一份独立的副本，就明确地说出来。

```rust
// Rust —— clone() 做出一份独立的副本
fn main() {
    let cart = vec![String::from("apple"), String::from("bread")];
    let copy = cart.clone();       // 一个新的 Vec，内容相同
    println!("{} {}", cart.len(), copy.len());   // 2 2 —— 两个都还能用
}
```

`.clone()` 会复制整个 `Vec`，得到一个互不相干的新 `Vec`。复制以后两个变量都能用，各有各的数据。

### 所有权的三条规则

1. Rust 里每个值都有唯一的主人。
2. 主人离开作用域（scope，也就是包着它的那对花括号）的时候，这个值会被丢弃（drop），占的内存随之释放。
3. 赋值、把值传给函数、从函数返回一个值，都会移动所有权。

把值传给函数，和赋值是一回事：

```rust
// Rust —— 把值传给函数，就是把它移动过去
fn take(items: Vec<String>) {
    println!("took {} items", items.len());
}   // `items` 在这里离开作用域：这个 Vec 被释放了

fn main() {
    let names = vec![String::from("Ada"), String::from("Grace")];
    take(names);                  // 这个 Vec 移动进了 `take`
    // take(names);               // ❌ error[E0382]: use of moved value: `names`
}
```

> **💡 生活比喻**
> 把值传给一个“要把东西拿走”的函数，就像把一本书送人：书到了对方手里，对方看完可能随手处理掉。所以送出去以后，你手上就没有这本书了，想再送一次也无从送起。
>
> 对应到程序里：`take` 要的是 `Vec` 本身，不是借用；`items` 在 `take` 结束时离开作用域，`Vec` 被释放；于是第二次再调用 `take(names)` 就没东西可传了，编译器报 `E0382`。

### 例外：`Copy` 类型

有些值本身就是几个字节的小东西——整数、小数、布尔值、字符——赋值时不会移动，而是直接复制一份。因为复制它们和复制一个引用一样便宜。

```rust
// Rust —— 整数是 Copy 类型
fn main() {
    let count = 3;
    let also_count = count;       // i32 是 Copy 的：两个变量里各有一个 3
    println!("{count} {also_count}");   // 3 3

    let point = (1.5, 2.5);       // 由 Copy 的值组成的元组也是 Copy 的
    let same = point;
    println!("{point:?} {same:?}");     // (1.5, 2.5) (1.5, 2.5)
}
```

`String`、`Vec`、`HashMap`（第 5 章讲的按键查值的表）和你自己定义的结构体都**不是** `Copy`：它们自己在堆（heap，程序运行时才去申请的大仓库）上管着一块内存，所以赋值时会移动。经验法则：一个类型如果自己管着内存，赋值就是移动。

***

## 借用

如果函数只是想看一眼某个值，却每次都要把它整个拿走，那就太折腾了：调用者会失去这个值。解决办法是**借**，也就是拿一个**引用**。

> **💡 生活比喻**
> 你有一本很厚的词典，同桌想查个词。他不需要把词典搬回家（移动所有权），只要说一句“借我看一下”。你把词典递过去，他查完还给你——从头到尾词典都是你的。
>
> 对应到程序里：词典是值；“递过去”这个动作就是借用，用符号 `&` 表示；递过去的那张指路牌就是引用。`&` 读作“某某的引用”，比如 `&names` 读作“`names` 的引用”。

### 引用：把东西借给别人用

引用写成 `&`。收到引用的函数并不拥有这个值，它只能在主人允许的这段时间里使用。

```rust
// Rust —— & 是把东西借出去；主人还是主人
fn total_length(names: &[String]) -> usize {
    let mut total = 0;
    for name in names {
        total += name.len();
    }
    total
}

fn main() {
    let names = vec![String::from("Ada"), String::from("Grace")];
    let total = total_length(&names);      // 把这个 Vec 借出去
    println!("{total} {}", names.len());   // 8 2 —— `names` 还在我们手里
}
```

`&[String]` 是对一个**切片**的引用，可以先把它理解成“借来看的一个视图”：它不复制数据，只是指向一串值里连续的一段，这里就是整个列表。`&names` 把整个 `Vec` 当成这样的视图借出去。函数拿不到所有权，所以调用完以后，列表还在调用者手里。

### 借用的两条规则

> **📖 名词解释**（这一节的词）
> - **共享引用（shared reference，`&T`）**：只能用来读的引用。很多人可以同时拿着它，因为拿着它谁也不会改值。
> - **可变引用（mutable reference，`&mut T`）**：可以通过它去改值的引用。同一时刻只能有一个人拿着它。

两条规则，都由编译器在编译期（程序还没跑的时候）检查：

- 同一时刻，你要么有**任意多个共享引用**（`&T`），要么有**恰好一个可变引用**（`&mut T`），两种不能同时存在。
- 引用不能比它指向的值活得更久。

换成大白话就是：**很多人可以同时只读借，但同一时刻只能有一个人可写借。**

第一条规则专门对付“边读边改”。只要有人正在通过引用读一个值，别人就不能在这期间改它。

```rust
// Rust —— 有共享引用的时候，不能再有可变引用
fn main() {
    let mut scores = vec![10, 20, 30];

    let first = &scores[0];       // 共享引用：只能读
    let second = &scores[1];      // 再来一个共享引用：没问题
    // let last = &mut scores[2]; // ❌ error[E0502]: cannot borrow `scores` as mutable, because it is also borrowed as immutable
    println!("{first} {second}"); // 10 20 —— 两个共享引用到各自最后一次使用时结束

    let last = &mut scores[2];    // ✅ 现在没有别的引用借用了
    *last += 5;
    println!("{last}");           // 35
}
```

`*last += 5` 里的 `*` 意思是“引用背后的那个值”。要通过引用去修改值，就得写它；下一行只是读出来打印，不用写。

一次借用（手里拿着引用的这段时间）到这个引用**最后一次被使用**为止，而不是到花括号结束。所以上面的代码没有问题：`first` 和 `second` 最后一次出现在 `println!` 里，之后才创建可变引用。

这条规则最出名的样子，是你手里拿着一个指向 `Vec` 里某个元素的引用，又想往 `Vec` 里加东西。`Vec` 变大的时候，可能要把所有元素搬到一块新的内存去，留在旧位置上的引用就指空了。

```rust
// Rust —— 一个指向 Vec 里元素的引用，会挡住 push
fn main() {
    let mut numbers = vec![1, 2, 3];
    let first = &numbers[0];
    // numbers.push(4);           // ❌ error[E0502]: cannot borrow `numbers` as mutable because it is also borrowed as immutable
    println!("{first}");          // 1
    numbers.push(4);              // ✅ `first` 已经用完了
    println!("{:?}", numbers);    // [1, 2, 3, 4]
}
```

在 JavaScript 里对应的写法是允许的，而且不会出任何问题：引擎搬动元素的时候，会让所有引用继续有效。可是在没有垃圾回收器的语言里，这样写就会让程序拿着一个指向刚被释放的内存的指针——这条规则在程序运行之前就把这种错误挡住了。

### 可变引用

如果函数需要修改传进来的东西，就用 `&mut`。主人还是只有一个，只是允许函数在借用期间通过这个引用去写。

```rust
// Rust —— &mut 是把东西借出去写
fn add_item(cart: &mut Vec<String>, item: &str) {
    cart.push(item.to_string());
}

fn main() {
    let mut cart = vec![String::from("apple")];
    add_item(&mut cart, "bread");
    add_item(&mut cart, "milk");
    println!("{:?}", cart);       // ["apple", "bread", "milk"]
}
```

变量前面的 `let mut` 不能省：主人自己都承诺了“不改”，再把东西借给别人去写就说不通了。

### 切片：只借一部分

JavaScript 的 `slice()` 会把数组的一部分复制到一个新数组里。Rust 的切片只是借一段元素，什么都不复制。

```js
// JavaScript —— slice() 返回一个新数组
const numbers = [10, 20, 30, 40];
const part = numbers.slice(1, 3);   // [20, 30]
console.log(part.length);            // 2
```

上面这段 JavaScript 代码做的事：`numbers.slice(1, 3)` 把下标 1 到下标 3 之间（不含 3）的元素复制出来，装进一个新数组 `part`，所以 `part` 是 `[20, 30]`，它的长度（`length`）是 2。

```rust
// Rust —— 切片是一个借来的视图：不复制
fn sum(slice: &[i32]) -> i32 {
    let mut total = 0;
    for n in slice {
        total += n;
    }
    total
}

fn main() {
    let numbers = [10, 20, 30, 40];
    println!("{}", sum(&numbers));          // 100 —— 整个数组
    println!("{}", sum(&numbers[1..3]));   // 50 —— 下标 1 和 2 上的元素
    let v = vec![5, 6];
    println!("{}", sum(&v));                // 11 —— Vec 也可以当成切片借出去
}
```

接受 `&[T]` 的函数（`T` 表示任意一种元素类型），数组和 `Vec` 都能传，所以“一串值”当参数时首选切片——它干的是 JavaScript 里 `Array.from()`（把一串值复制成一个新数组）或者剩余参数（`...args`）的活，但不用另外申请内存。

***

## 内存管理：垃圾回收对比所有权

> **📖 名词解释**（这一节的词）
> - **trait**：能力清单，规定“一个类型会做哪些事”。一个类型实现了某个 trait，就说明它会做清单上的事。第 10 章会细讲。
> - **`Drop`**：一张只有一件事的能力清单：一个值的主人离开作用域、这个值要被丢弃时，该做点什么。给一个类型实现 `Drop`，就是替它写好“收拾身后事”的办法。
> - **`finally`**：JavaScript 里跟在 `try` 后面的一段代码，不管前面顺不顺利，它都一定会执行。

JavaScript 引擎盯着每一个对象，一旦没有东西引用它了，就把它释放。你从来不用操心，但也从来不知道它具体什么时候发生——一次垃圾回收有可能正好卡在一个动画帧（画面刷新一次）的中间。

```js
// JavaScript —— 没有任何东西引用的内存，引擎会自己释放
function load() {
  const big = new Array(1_000_000).fill(0);
  return big.length;
}
console.log(load());   // `load` 返回以后，这个数组就成了垃圾
```

上面这段 JavaScript 代码做的事：函数 `load` 在里面建了一个有一百万个 0 的大数组，但只把它的长度返回出来。函数一返回，数组本身就没人引用了，要等引擎的垃圾回收器来收拾。

Rust 在主人离开作用域的那一刻释放值。没有需要等待的停顿，也不会不小心让什么东西一直占着内存。

```rust
// Rust —— 主人的作用域决定了内存什么时候释放
struct TempFile {
    name: String,
}

impl Drop for TempFile {
    fn drop(&mut self) {
        println!("closing {}", self.name);   // 主人离开作用域时，这里会被执行
    }
}

fn main() {
    let file = TempFile { name: String::from("notes.txt") };
    println!("using {}", file.name);
}   // `file` 在这里被丢弃：先运行 drop，再释放内存
```

`Drop` 是一个 trait（能力清单），上面只有一个方法，Rust 会自动替你调用它。它代替了 JavaScript 里你手写的 `finally`：清理工作恰好在主人消失的那一刻执行，忘不掉。

```js
// JavaScript —— 关闭资源要自己动手
const file = openFile("notes.txt");
try {
  console.log(file.read());
} finally {
  file.close();   // 这一行你得自己记着写
}
```

上面这段 JavaScript 代码做的事：`openFile(…)` 打开一个文件，交给变量 `file`。`try { … }` 里放着要用这个文件的代码，这里是读出文件的内容并打印出来。`finally { … }` 里的代码不管前面顺不顺利都一定会执行，所以把 `file.close()`（关闭文件）写在里面。只是这一行得你自己记着写，忘了就没人替你关。

### 读懂借用检查器的报错

> **📖 名词解释**（这一节的词）
> - **借用检查器（borrow checker）**：编译器里专门检查借用规则的那一部分。这一章里的这些报错，都是它给出的。

头一个星期你会遇到的大多数报错，其实是两种。`E0382`：用了移动以后的值——解决办法是借用（`&`）或者复制（`.clone()`）。`E0502`：共享引用和可变引用同时存在——说明你手里还攥着一个已经用不着的引用。

```text
error[E0382]: borrow of moved value: `cart`
 --> src/main.rs:5:22
  |
3 |     let cart = vec!["apple", "bread"];
  |         ---- move occurs because `cart` has type `Vec<&str>`, which does not implement the `Copy` trait
4 |     let other = cart;
  |                ---- value moved here
5 |     println!("{:?}", cart);
  |                      ^^^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
4 |     let other = cart.clone();
  |                    ++++++++
```

不用读完整段话，只看箭头：箭头指着“移动发生在哪里”，以及“移动之后又在哪里用了它”。

### 速查表：JavaScript 和 Rust 里的所有权

| 操作 | JavaScript | Rust |
|---|---|---|
| 数组或对象写 `let b = a` | 复制引用，两个都能用 | 移动，`a` 不能再用 |
| 数字或布尔值写 `let b = a` | 复制值 | 复制值（`Copy`） |
| 把数组传给函数 | 复制引用 | 移动，或者用 `&` / `&mut` 借出去 |
| 做一份独立的副本 | `[...a]`、`structuredClone(a)` | `a.clone()` |
| 在函数里修改传进来的参数 | 随时可以 | 只有用 `&mut` 才行 |
| 取数组的一部分 | `a.slice(1, 3)`（一份副本） | `&a[1..3]`（一次借用） |
| 释放内存 | 垃圾回收器 | 主人离开作用域、`Drop` |
| 两个引用同时写 | 允许，是常见的 bug 来源 | 编译错误 |

> 📌 **另请参阅：** [第 7.1 章 — 共享的值：Rc、RefCell 和 Arc](ch07-1-shared-values-smart-pointers.md) 讲的是确实需要“像 JavaScript 那样共用一个值”时该怎么办；[第 7.2 章 — 深入探究：生命周期](ch07-2-lifetimes-deep-dive.md) 讲的是借用的第二条规则。

---

## 练习

<details>
<summary><strong>🏋️ 练习：修复移动带来的问题</strong>（点击展开）</summary>

**挑战**：下面这段程序编译器不肯收。在不改变 `print_items` 所做的事的前提下，让它能编译，并且打印出 `2`。

1. 调用之后，`items` 还要能用。
2. 修改函数的签名，让它只借用。

```rust,ignore
// Rust —— ❌ 这段代码编译不过
fn print_items(items: Vec<String>) {
    println!("{}", items.len());
}

fn main() {
    let items = vec![String::from("a"), String::from("b")];
    print_items(items);
    println!("{}", items.len());
}
```

<details>
<summary>🔑 参考答案</summary>

```rust
fn print_items(items: &[String]) {     // 改成借用，而不是拿走所有权
    println!("{}", items.len());
}

fn main() {
    let items = vec![String::from("a"), String::from("b")];
    print_items(&items);               // 把这个 Vec 借出去
    println!("{}", items.len());       // 2 —— 还在我们手里
}
```

**关键要点**：一个只是读值的函数，应该用 `&` 借用；直接把值拿走的话，它就从调用者那里被移走了。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：单词的平均长度</strong>（点击展开）</summary>

**挑战**：写一个函数 `fn average_length(words: &[String]) -> f64`，返回平均每个单词有几个字符；如果列表是空的，返回 `0.0`。

1. 对每个单词调用 `len()`，再把长度加起来。
2. 分别用一个 `Vec<String>` 和一个空列表来调用它。

<details>
<summary>🔑 参考答案</summary>

```rust
fn average_length(words: &[String]) -> f64 {
    if words.is_empty() {
        return 0.0;
    }
    let total: usize = words.iter().map(|w| w.len()).sum();
    total as f64 / words.len() as f64
}

fn main() {
    let words = vec![String::from("rust"), String::from("is"), String::from("fun")];
    println!("{:.2}", average_length(&words));   // 3.00
    println!("{:.2}", average_length(&[]));       // 0.00
}
```

**关键要点**：`&[String]` 既能接收一个 `Vec<String>`（写成 `&words`），也能接收一个空列表（写成 `&[]`）；函数从来不拿走所有权，所以数据一直留在调用者手里。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：一个带方法的计数器</strong>（点击展开）</summary>

**挑战**：写一个结构体 `Counter`，有一个字段 `value: u32`，一个构造函数 `new()`，一个方法 `increment`，还有一个返回当前数字的方法 `value`。

1. `increment` 要修改计数器，所以要用 `&mut self`。
2. `value` 只是读，所以用 `&self`。

<details>
<summary>🔑 参考答案</summary>

```rust
struct Counter {
    value: u32,
}

impl Counter {
    fn new() -> Self {
        Counter { value: 0 }
    }

    fn increment(&mut self) {
        self.value += 1;
    }

    fn value(&self) -> u32 {
        self.value
    }
}

fn main() {
    let mut visits = Counter::new();
    visits.increment();
    visits.increment();
    println!("{}", visits.value());   // 2
}
```

**关键要点**：方法签名里的 `&self`、`&mut self` 和不带 `&` 的 `self`，是处理“这个方法作用在谁身上”的三种方式：借着读、借着写，或者直接拿走。

</details>
</details>

***
