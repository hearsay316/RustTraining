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

## 进阶：值还会从两个地方交出去：返回值和结构体

前面“所有权的三条规则”的第 3 条列了三件事：赋值、把值传给函数、从函数返回。这三件事都会移动所有权。移动，就是把值交出去：东西不动，主人换了人。这一节看两个地方：从函数返回，前面提过，这里看仔细。放进结构体，是新加的。最后再顺带说一个更少见的情况：从结构体里拿走一格。

### 函数交出来的值，也是交给你

前面把传值给函数比作送书：书送出去，你手上就没有了。函数交出返回值，是反过来的：函数送你一本书。

> **💡 生活比喻**
> 函数像一个要搬走的同学。他手里的东西，搬走时就全扔了。他想把一本书留给你，就得在搬走之前交到你手上。书一旦交给你，就是你的了。他搬走，不影响你的书。
>
> 对应到程序里：
>
> - 要搬走的同学是函数。
> - “搬走时全扔了”，是函数里的变量离开作用域时被丢弃。
> - 把书交到你手上，是函数最后一行写上那个变量、不写分号。
> - 你手里的书，是接住返回值的那个变量。

JavaScript 里，函数交出一个数组，没有任何限制：

```js
// JavaScript —— 函数把一个数组交出来，之后谁拿到都能接着改
function makeCart() {
  const cart = ["apple", "bread"];
  return cart;
}

const mine = makeCart();
mine.push("milk");
console.log(mine);             // [ 'apple', 'bread', 'milk' ]
```

上面这段 JavaScript 代码做的事：`makeCart` 在里面造了一个数组，用 `return` 交出来。外面的 `mine` 接住它，往里加了一项 `"milk"`，打印出三项。

Rust 里也是这样。关键在函数的最后一行：

```rust
// Rust —— 最后一行不写分号，就是把 cart 交出去
fn make_cart() -> Vec<String> {
    let cart = vec![String::from("apple"), String::from("bread")];
    cart
}

fn main() {
    let mut mine = make_cart();         // 购物车的主人现在是 mine
    mine.push("milk".to_string());
    println!("{:?}", mine);             // ["apple", "bread", "milk"]
}
```

上面这段 Rust 代码做的事，逐行看。这一节说的行号，都把代码框第一行的注释算进去。不打那行注释的话，行号各减 1。

- 第 2 行到第 5 行是函数 `make_cart`。`-> Vec<String>` 说的是：它交出来的是一个 `Vec`。
- 第 3 行在函数里造出一个 `Vec`，起名叫 `cart`。
- 第 4 行只写了 `cart`，后面没有分号。第 4 章讲过：最后一行不写分号，就是把这个值交出来。
- 这里的“交出来”就是交出去。主人从函数里的 `cart`，换成了外面的 `mine`。
- 第 8 行的 `mine` 前面有 `mut`。因为下一行要往里 `push`，它得是能改的（第 3 章讲过）。
- 第 9 行的 `"milk".to_string()` 把一段文字变成 `String`（第 3 章讲过）。因为 `push` 要的是一个 `String`。
- 第 10 行用 `{:?}` 打印，得到 `["apple", "bread", "milk"]`。

这里要想一件事。`cart` 是在函数里声明的。函数一结束，它就离开作用域，值会被丢弃。可是它已经交给了 `mine`，不再归函数里的 `cart` 管。所以它没被丢弃，跟着 `mine` 活了下去。交出来的用处，就是让一个值离开它出生的地方。

### 把值放进结构体，也是交出去

结构体是第 5 章说的登记表，一格一格的。把一个值填进某一格，也是交出去。

```rust
// Rust —— 放进结构体，也是交出去
struct Order {
    items: Vec<String>,
}

fn main() {
    let items = vec![String::from("milk")];
    let order = Order { items };                     // items 交给了 order
    // println!("{:?}", items);                      // ❌ error[E0382]: borrow of moved value: `items`
    println!("{:?}", order.items);                   // ["milk"]
}
```

上面这段 Rust 代码做的事，逐行看：

- 第 2 行到第 4 行声明了一个结构体 `Order`。它有一格，叫 `items`。
- 第 7 行造出一个 `Vec`，起名叫 `items`。
- 第 8 行造出一个 `Order`，把 `items` 填进 `items` 那一格。从这一行起，这份 `Vec` 的主人是 `order`。
- 第 9 行是故意写错的。它想在交出去以后再打印 `items`，编译器不让。
- 第 10 行要看那个 `Vec`，得通过 `order`。`order.items` 的意思是“`order` 里面的 `items` 那一格”。打印 `["milk"]`。

第 8 行的 `Order { items }` 是 `Order { items: items }` 的简写。格子名和变量名相同时，可以只写一次。

所以，值被交出去的地方，前面讲了三个，这一节补上第四个：

- 赋值：`let b = a;`。前面讲过。
- 传给函数：`take(a);`。前面讲过。
- 从函数交出来：最后一行写 `a`，不写分号。前面讲过，这一节看仔细了。
- 放进结构体：`Order { items: a }`。这一节新加的。变量也叫 `items` 时，简写成 `Order { items }`

四个地方是同一条规则：都是移动，都是交出去。

### 反过来，只拿走一格，也是交出去

还有一种更少见的情况。放进结构体是交出去。从结构体里拿走一格里的东西，也是交出去。而且可以只拿一格。

```rust
// Rust —— 只拿走一格，也是交出去
struct User {
    name: String,
    age: u32,
}

fn main() {
    let user = User { name: String::from("Ada"), age: 14 };
    let name = user.name;                // 只把 name 这一格交给新变量
    // println!("{}", user.name);        // ❌ error[E0382]: borrow of moved value: `user.name`
    println!("{name} {}", user.age);     // Ada 14 —— age 这一格没动过，照常能用
}
```

上面这段 Rust 代码做的事，逐行看：

- 第 2 行到第 5 行声明了一张登记表 `User`。它有两格：`name` 和 `age`。
- 第 8 行照着登记表造出一个 `user`。
- 第 9 行的 `user.name` 是“`user` 里面的 `name` 那一格”。这一行把格子里的东西交给了新变量 `name`。
- 第 10 行是故意写错的。格子里的东西交出去以后，再想看这一格，编译器不让。
- 第 11 行打印 `name` 和 `user.age`。`age` 这一格没动过，照常能用。打印 `Ada 14`。

只是这张登记表缺了一格。从这以后，不能再把整个 `user` 交给别的变量或函数。

***

## 进阶（选读）：给你自己的结构体贴上 `Copy` 标签

这一节有点难。第一遍读不懂可以先跳过，不影响后面的章节。

前面“例外：`Copy` 类型”那一节说过：你自己定义的结构体不是 `Copy`，赋值时会交给。说得再准一点：它们默认不是 `Copy`。你可以给它贴上 `Copy` 标签，让它像数字一样自动复印。

第 5 章讲过 `#[derive(Debug)]`：写在 `#[…]` 里、给编译器看的备注。`derive` 的意思是“请编译器替我写好”。下面这段程序，就在 `Point` 上面贴了两张标签：

```rust
// Rust —— 贴上 Copy 标签：赋值变成复印
#[derive(Clone, Copy)]
struct Point { x: i32, y: i32 }

fn main() {
    let a = Point { x: 1, y: 2 };
    let b = a;                   // 复印：a 还在
    println!("{} {} {} {}", a.x, a.y, b.x, b.y);   // 1 2 1 2
}
```

上面这段 Rust 代码做的事，逐行看。行号把第一行注释算进去，不打注释就各减 1。

- 第 2 行贴了两张标签：`Clone` 和 `Copy`。它们的意思，下面说。
- 第 3 行声明了一张登记表 `Point`。它有两格 `x` 和 `y`，都是数字。
- 第 6 行造出一个 `Point`，起名叫 `a`。`a` 是它的主人。
- 第 7 行的 `let b = a;` 是复印。`b` 是新的一份，`a` 还在。
- 第 8 行同时打印 `a` 和 `b`，得到 `1 2 1 2`。

两张标签的意思：

- **`Clone`**：你调用 `.clone()` 的时候，它才替你复印一份。
- **`Copy`**：这个东西小得可以随手复印。赋值的时候自动复印，不用你调用 `.clone()`。

`Vec`、`String` 这些 Rust 自带的类型，出厂时就带着 `Clone` 标签。所以前面直接写 `cart.clone()` 就行，不用自己贴。要自己贴标签的，只有你自己定义的结构体。

要是第 2 行只贴 `Clone`，不贴 `Copy`，第 7 行就又变成移动了。`a` 不能再用，第 8 行编译不过。那时想要复印件，得自己调用 `.clone()`：把第 7 行改成 `let b = a.clone();`。这样 `a` 还在。

贴 `Copy` 有两个条件：

- 每个格子里的东西都得是 `Copy` 的。`Point` 的两格都是 `i32`，满足。要是有一格是 `String`，就不能贴。
- 贴 `Copy` 必须连 `Clone` 一起贴。所以写成 `#[derive(Clone, Copy)]`。Rust 规定：贴了 `Copy` 的类型，必须也能 `Clone`。

两条编译器都会检查。格子里有 `String`、`Vec` 这类管着内存的东西，还硬贴 `Copy`，编译器报 `E0204`。意思是：`Copy` 不能用在这种类型上。只贴 `Copy`、漏了 `Clone`，编译器报 `E0277`。意思是：`Point` 还不会 `Clone`，先得贴上 `Clone`。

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

## 进阶：一个要改列表的函数——交换两项

前面的 `add_item` 是一个“借来改”的函数。这一节再写一个，把每一步走完整。想自己试，就把 `hello` 项目里的 `src/main.rs` 换成下面的 Rust 代码。然后在 `hello` 文件夹里运行 `cargo run`。

任务：写一个函数 `swap`。给它一个列表和两个下标，它把这两项调换位置。

JavaScript 这样写：

```js
// JavaScript —— 交换数组里的两项
function swap(list, i, j) {
  const temp = list[i];
  list[i] = list[j];
  list[j] = temp;
}

const scores = [10, 20, 30];
swap(scores, 0, 2);
console.log(scores);           // [ 30, 20, 10 ]
```

上面这段 JavaScript 代码做的事，逐行看。行号把第一行注释算进去。不打那行注释的话，行号各减 1。

- 第 2 行到第 6 行定义函数 `swap`（英文是“交换”）。它收到三样东西：列表 `list`，两个下标 `i` 和 `j`。
- 第 3 行先把第 `i` 项存进 `temp`（“临时的”）。不先存，它待会儿就被盖掉了。
- 第 4 行用第 `j` 项盖住第 `i` 项。第 5 行把存着的原第 `i` 项放进第 `j` 项。两项就换好了。
- 第 8 行造出数组 `scores`。第 9 行调用 `swap`，要换下标 0 和下标 2。
- `swap` 收到的 `list` 是 `scores` 的便条，不是副本。所以函数里改的就是外面的 `scores`。打印 `[ 30, 20, 10 ]`。

Rust 的写法，最要紧的区别是两处：参数前面多了 `&mut`，调用时也多了 `&mut`。其余只是写法不同：函数用 `fn` 开头，参数要写类型；声明变量用 `let`，能改的要加 `mut`；打印用 `println!`。这些前面几章都见过。

```rust
// Rust —— 函数要改列表，就借一个可变引用
fn swap(list: &mut [i32], i: usize, j: usize) {
    let temp = list[i];
    list[i] = list[j];
    list[j] = temp;
}

fn main() {
    let mut scores = vec![10, 20, 30];
    swap(&mut scores, 0, 2);
    println!("{scores:?}");       // [30, 20, 10]
}
```

上面这段 Rust 代码做的事，逐行看。行号的数法和上面一样。

- 第 2 行是函数的声明。它要三样东西，下面一条一条说。
- `list: &mut [i32]`：借一串整数来改。`&[i32]` 是前面“切片”那一节讲的：借一串整数来看。中间加一个 `mut`，就是“借来改”。
- `i: usize, j: usize`：两个下标。下标用的就是 `usize`，第 3 章说过。
- 第 3 行的 `let temp = list[i];` 是从列表里拿出第 `i` 项，存进 `temp`。列表没有少东西。因为数字是 `Copy` 的，拿的时候自动复印了一份。
- 第 4 行用第 `j` 项盖住第 `i` 项。第 5 行把 `temp` 放进第 `j` 项。这和 JavaScript 一模一样。
- 第 9 行造出一个 `Vec`，起名叫 `scores`。JavaScript 的数组对应的就是 `Vec`（第 5 章说过），所以写 `vec![...]`。前面加了 `mut`，因为待会儿要改它。
- 第 10 行的 `&mut scores` 是“把 `scores` 借出去让人改”。它在函数里的名字是 `list`。
- 第 11 行打印 `[30, 20, 10]`。`scores` 还在 `main` 手里，因为只是借出去，没有交出去。

两个地方容易写错：

- 第 10 行要写 `&mut scores`。写成 `swap(scores, 0, 2)` 编译不过。报错的第一行是 `error[E0308]: mismatched types`，意思是“类型对不上”。函数要的是“借来改的列表”，直接写 `scores` 不是它要的。
- 第 9 行的 `scores` 前面要有 `mut`。不加的话编译不过，报 `E0596`（第 3 章见过）。意思是“想借出去让人改，可它没有声明成能改的”。主人自己都说了“不改”，就没法借给别人去改。

为什么借的是 `&mut [i32]`，不是 `&mut Vec<i32>`？`&mut [i32]` 是“借来改的一串数”。它能接住整个列表，也能只接其中一段。这里接的是整个列表。定长数组和 `Vec` 这样都能传进来，第 5 章讲过它只读的版本。前面的 `add_item` 要往列表里加东西，长度会变，才借整个 `Vec`。

Rust 其实还有更省事的写法。列表自带一个 `swap` 方法，写 `scores.swap(0, 2);` 就行。这里自己写一遍，是为了看清“借来改”的每一步。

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

***

## 进阶：交给、复印、借走——一个值到别人手里的三条路

这一章讲了所有权、移动、`Copy` 和借用。规则分散在好几处，容易记混。这一节把它们收拢成三条路，一次看清。

先回顾一句话：在 Rust 里，每个值只有一个主人。主人就是握着这个值的那个变量。别的变量、别的函数想用这个值，只有三条路：借走、复印、交给。

> **📖 名词解释**（这一节的词）
> - **交给**：就是前面说的移动。东西不动，主人换了人。
> - **复印**：照着一个值，再做一个一模一样的新值。原件还在，多出一份。写法是 `.clone()`。
> - **`Copy`**：Rust 里一类小类型的名字，大写的 C。数字、布尔值都是 `Copy` 的。它们赋值时不用写 `.clone()`，Rust 自动复印。

> **💡 生活比喻**
> 工具房实行登记制。每件工具的登记卡上只写一个名字，这个人就是它的负责人。你想用一样东西，只有三种办法。
>
> 一是**借**。负责人把锤子递给你，你用一会儿就还给他。登记卡上的名字没有变。
>
> 二是**复印**。负责人不把锤子给你，而是照着它再做一把，给你新做的那把。原件还在他手里。从此两份各用各的。
>
> 三是**交给**。负责人把锤子给你，登记卡上的名字改成你的。从此这把锤子归你管。他想用，得向你借。
>
> 现实和电脑有一点不一样。现实里把锤子交给别人，锤子得从他手里搬到你的手里。电脑里的“交给”什么都不搬。东西还在原来的地方，只是登记的主人换了。所以 Rust 管它叫移动，其实什么都没动。
>
> 对应到程序里：
>
> - 锤子是值。
> - 登记卡上的名字是主人，也就是握着它的变量。
> - 递过去用一会儿是借用，写 `&`。
> - 照着锤子再做一把，是 `.clone()`。
> - 登记卡改名是移动，也就是交给。

三种办法过后，原来的负责人手里还有没有这件东西？借：有，名字没变。复印：有，原件还在。交给：没有了。他名下已经没有这把锤子。想再用，只能向新主人借。

为什么不每次都复印一份？因为照着做一把锤子很费事。Rust 也一样，只对小东西随手复印：

- 小东西：整数、小数、布尔值、字符。复印不费事，赋值时 Rust 自动复印。它们是 `Copy` 类型。
- 大东西：`String`、`Vec`。照着再做一份费事，所以赋值时不复印，而是交给。
- 大东西真的想要一份复印件：自己写一行 `cart.clone()`。Rust 照着做一份新的，原件还在。

先看 JavaScript。它没有“交给”这回事。变量里装的是便条，赋值时复制的是便条。所以赋值以后，两个变量都能用。

```js
// JavaScript —— 两个变量是不是指着同一个购物车
const cart = ["apple", "bread"];
const same = cart;              // 复制的是便条
const copy = [...cart];         // 复印：做出一个新的购物车
console.log(cart === same);     // true —— 同一个购物车
console.log(cart === copy);     // false —— 两个购物车
```

上面这段 JavaScript 代码做的事，逐行看。行号把第一行注释算进去。不打那行注释的话，下面说的行号各减 1。

- 第 2 行造出一个购物车数组 `cart`。
- 第 3 行把 `cart` 赋给 `same`。复制的是便条，两个变量指着同一个购物车。
- 第 4 行的 `[...cart]` 造出一个新数组，内容相同。这是复印。
- 第 5 行的 `===` 是在问：“等号两边是同一个东西吗？”`cart` 和 `same` 是同一个数组，所以打印 `true`。
- 第 6 行打印 `false`。`copy` 是另一个数组，只是内容相同。

所以 JavaScript 分得出“同一个”和“两份”。它没有“交给”这回事：没有哪个变量会因为赋值就不能再用。

Rust 里，三条路是三种不同的写法。下面把三条路写进同一段程序：

```rust
// Rust —— 三条路，一次看清
fn main() {
    let cart = vec![String::from("apple"), String::from("bread")];
    let borrowed = &cart;                   // 借：cart 还是主人
    println!("{}", borrowed.len());         // 2 —— borrowed 用完了，这次借用到此为止
    let copied = cart.clone();              // 复印：多了一份，cart 还在
    let given = cart;                       // 交给：主人换成 given
    // println!("{}", cart.len());          // ❌ error[E0382]: borrow of moved value: `cart`
    let again = &given;                     // 还想用它：从新主人 given 那里借
    println!("{} {} {}", copied.len(), given.len(), again.len());   // 2 2 2
}
```

上面这段 Rust 代码做的事，逐行看。行号的数法和上面一样，第一行注释算第 1 行。

- 第 3 行造出一个 `Vec`，起名叫 `cart`。`cart` 就是它的主人。
- 第 4 行的 `&cart` 是借。`borrowed`（“借来的”）拿到的是一张指路牌，不是购物车。主人还是 `cart`。
- 第 5 行通过指路牌看了一眼长度，打印 `2`。`borrowed` 到这里就用完了，这次借用到此为止。
- 第 6 行的 `cart.clone()` 是复印。`copied`（“复印”）是一份新的购物车，归 `copied` 所有。`cart` 还在。
- 第 7 行是交给。主人从 `cart` 换成了 `given`（“交出去以后的新主人”）。东西没动，只是换了主人。
- 第 8 行是故意写错的。它想用旧名字 `cart`，编译器不让。东西交出去以后，旧名字就不能用了。
- 第 9 行是 `&given`，从新主人那里借。`again`（“再借一次”）拿到一张新的指路牌。交出去的东西还能用，只是得通过新主人的名字。
- 第 10 行打印三个名字各自看到的购物车长度，都是 `2`。购物车其实只有两个：一个是 `copied`，另一个交出去以后改叫 `given`。

想亲眼看第 8 行的报错，照这样做。先把 `hello` 项目里的 `src/main.rs` 换成上面这段，再去掉第 8 行开头的 `//`。然后在 `hello` 文件夹里运行 `cargo run`。看完把它换下来，换回 `main` 里只有一行 `println!("Hello, world!");` 的那段。

三条路的区别，一张表看清：

| 路 | 怎么写 | 原来的变量还能用吗 | 东西有几份 |
|---|---|---|---|
| 借 | `&cart` 只读；`&mut cart` 能改 | 能 | 还是 1 份 |
| 复印 | `Copy` 类型直接 `let b = a;`；其他写 `a.clone()` | 能 | 变成 2 份 |
| 交给 | `let b = a;`，`a` 是 `String`、`Vec` 这些 | 不能 | 还是 1 份，换了主人 |

最常用的是借。只想看一眼，或者改一改，之后自己还要用，就借。真的需要两份各管各的，才写 `.clone()`。复印大东西要花时间，别随手用。

最后说清一个词。前面的章节里，“复制”有两个意思。这本书把它们分开叫：

- **复制便条**：JavaScript 里写 `const other = cart`，复制的是便条。购物车本身只有一份。
- **复印**：照着东西再做一个新的。JavaScript 的 `[...cart]`、Rust 的 `.clone()` 和 `Copy` 类型，都是复印。东西多出一份。

以后看到“复制”，先问一句：是复制便条，还是复印东西？

下面“另请参阅”里的 `Rc`、`RefCell`、`Arc`，是三个类型的名字，第 7.1 章讲。它们不翻译，照着认就行。

> 📌 **另请参阅：** [第 7.1 章 — 共享的值：Rc、RefCell 和 Arc](ch07-1-shared-values-smart-pointers.md) 讲的是确实需要“像 JavaScript 那样共用一个值”时该怎么办；[第 7.2 章 — 深入探究：生命周期](ch07-2-lifetimes-deep-dive.md) 讲的是借用的第二条规则。

***

## 进阶：这一章最常见的两个报错

这一章的报错，几乎都出在两个地方。一个是交出去以后还想用。一个是正借着读，又想改。下面各看一个真实的报错，学会自己认。

看报错的方法第 2 章讲过：只看三处。`error:` 开头的那一行是结论。`-->` 开头的那一行是地点，说出错在第几行。代码下面的箭头，指出在这一行的哪个位置。英文不用全认得。这一章常见的编号只有两个，记住中文意思就行。`E0382` 是“用了已经被移走的值”。`E0502` 是“正借着读，又想改”。

下面两段都是写错的代码，看它错在哪就行。想亲眼看报错，就把它换进 `hello` 项目的 `src/main.rs`，运行一次 `cargo run`。看完换回下一段改对的代码。

### 报错一：交出去以后还想用（E0382）

```rust,ignore
// Rust —— ❌ 第二次调用 `wrap` 的时候，`name` 已经不在了
fn wrap(label: String) -> String {
    format!("[{}]", label)
}

fn main() {
    let name = String::from("Ada");
    println!("{}", wrap(name));
    println!("{}", wrap(name));
}
```

`wrap`（英文是“包起来”）收到一段文字，给它加上一对方括号，再交回来。它的参数 `label` 是“标签”的意思。`main` 想用 `wrap` 两次。编译器报的错很长，下面是挑出来的几行。最后两行是编译器附带的一条提示：

```text
error[E0382]: use of moved value: `name`
 --> src/main.rs:9:25
8 |     println!("{}", wrap(name));
  |                         ---- value moved here
9 |     println!("{}", wrap(name));
  |                         ^^^^ value used here after move
note: consider changing this parameter type in function `wrap` to borrow instead if owning the value isn't necessary
 --> src/main.rs:2:16
```

按三处来看：

- **结论**（第一行）：`use of moved value`，意思是“用了已经被移走的值”。被移走的值叫 `name`。
- **地点**（第二行）：`src/main.rs:9:25`，第 9 行。行号把代码框第一行的注释算进去了。你没抄那行注释的话，行号减 1。
- **箭头**（中间四行）：第 8 行下面的 `---- value moved here` 说：值是在这里被移走的。第 9 行下面的 `^^^^ value used here after move` 说：移走以后又在这里用了它。

最后两行是一条提示。`note` 就是“提示”的意思。翻译过来是：函数不是非要拥有这个值的话，就考虑把这个参数改成借用。它下面的 `-->` 指着第 2 行，就是参数 `label: String` 那里。

为什么错：`wrap(label: String)` 要的是 `String` 本身，不是借用。所以第 8 行的 `wrap(name)` 是把 `name` 交给了 `wrap`。`wrap` 用完，`label` 离开作用域，这个值就被丢弃了。第 9 行再写 `wrap(name)`，`name` 手里已经没有东西了。

怎样改：照提示说的，把参数改成借用。`wrap` 只是把文字放进方括号，看一眼就够了：

```rust
// Rust —— ✅ 只读不拿：参数改成借用
fn wrap(label: &str) -> String {
    format!("[{}]", label)
}

fn main() {
    let name = String::from("Ada");
    println!("{}", wrap(&name));    // [Ada]
    println!("{}", wrap(&name));    // [Ada] —— name 一直在
}
```

改了两处：

- 第 2 行的参数，从 `label: String` 改成 `label: &str`。`&str` 是“借来的一段文字”，第 3 章讲过。
- 第 8 行和第 9 行调用时，写成 `wrap(&name)`。`&name` 是把 `name` 借出去。

这样 `wrap` 从头到尾只是借用。`name` 一直在 `main` 手里，想用几次都行。要是函数真的要拥有这个值，可你之后还想用它，那就交一份复印件过去：`wrap(name.clone())`。

### 报错二：正借着读，又想改（E0502）

```rust,ignore
// Rust —— ❌ 遍历列表的时候往里加东西
fn main() {
    let mut numbers = vec![1, 2, 3];
    for n in &numbers {
        if *n == 2 {
            numbers.push(20);
        }
    }
    println!("{numbers:?}");
}
```

它想一边遍历列表，一边往里加东西。编译器报的错很长，下面是挑出来的几行，中间省略了几行。最后一行是编译器附带的一条提示：

```text
error[E0502]: cannot borrow `numbers` as mutable because it is also borrowed as immutable
 --> src/main.rs:6:13
4 |       for n in &numbers {
  |       -        --------
  |       |        immutable borrow occurs here
6 | |             numbers.push(20);
  | |             ^^^^^^^^^^^^^^^^ mutable borrow occurs here
  = help: consider using an index-based loop instead, or collecting modifications into a separate collection
```

按三处来看：

- **结论**（第一行）：意思是“`numbers` 正被借着读，不能再借着改”。`mutable` 是“可改”，`immutable` 是“不可改”。
- **地点**（第二行）：`src/main.rs:6:13`，第 6 行。就是 `numbers.push(20)` 那一行。
- **箭头**（中间几行）：第 4 行的 `&numbers` 下面是 `--------`，旁边写着 `immutable borrow occurs here`：这里借着读了。`for` 下面还有一个小小的 `-`，它是那条竖线的起点：从这个 `for` 循环开始，都算这次借用。第 6 行下面是 `^^^^`，旁边写着 `mutable borrow occurs here`：这里又要借着改。

省略的是第 5 行 `if *n == 2 {`，它下面没有标注。还有第 7、8 行也省略了。第 6 行的行号后面多了一个 `|`，那是编译器画的一条竖线，从 `for` 下面那个 `-` 开始。完整的报错里，它一直画到第 8 行。它在说：这一整段都归第 4 行那次借用管。看不懂可以不管它。

为什么错：`for n in &numbers` 借着读整个列表。这个借用要一直用到循环结束。循环还没完，第 6 行的 `push` 又要借着改同一个列表。借用的第一条规则是：同一时刻，读和改不能同时借。所以撞上了。为什么要有这条规则，前面“借用的两条规则”一节讲过。

最后一行是一条提示。`help` 就是“帮助”的意思。翻译过来是：改用按下标的循环，或者先把要改的内容记到另一个列表里。照后一种做：

```rust
// Rust —— ✅ 先记下来，遍历结束以后再加
fn main() {
    let mut numbers = vec![1, 2, 3];
    let mut extra = Vec::new();         // 先把要加的记在另一个列表里
    for n in &numbers {
        if *n == 2 {
            extra.push(20);
        }
    }
    numbers.extend(extra);              // 遍历结束了，现在可以改了
    println!("{numbers:?}");            // [1, 2, 3, 20]
}
```

上面这段 Rust 代码做的事，逐行看。行号一样把第一行注释算进去。

- 第 4 行新建一个空列表 `extra`（“额外的”）。它先当记事本，不动 `numbers`。第 5 行到第 9 行的循环，改成往 `extra` 里记。
- 第 10 行循环已经结束，那次借用到此为止。`numbers.extend(extra)` 把 `extra` 里的东西全接到 `numbers` 的末尾。`extend` 是 `Vec` 自带的方法。注意这里没写 `&`：`extra` 被交出去了。后面不再用它，所以没问题。想留着 `extra`，就写 `extend(&extra)`。
- 第 11 行打印 `[1, 2, 3, 20]`。

以后遇到 `E0502`，先找两处：哪里借着读，哪里又想改。再想办法把“改”挪到读结束以后。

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

<details>
<summary><strong>🏋️ 练习：给播放列表配上两个方法</strong>（点击展开）</summary>

**挑战**：有一个播放列表结构体 `Playlist`，里面是一张歌单。给它补上两个方法：`count` 数有几首歌，`add` 往末尾加一首。体会“只是读”和“要改”各借哪一种引用。

1. 看一眼终端的提示符。它的最后要是某个项目的名字，先输入 `cd ..`，回到上一级文件夹。然后用 `cargo new playlist` 创建项目，再 `cd playlist` 进入它。下面的命令都在这个窗口里运行。
2. 先把输入法切到英文。把 `src/main.rs` 整个换成下面这段。代码里的中文注释和 ① ② 可以不打。它有两处 `/*  */`。`/*  */` 是一个空位：把 `/*`、`*/` 连同中间的空格整个删掉，把代码写在原来的地方。

```rust,ignore
struct Playlist { songs: Vec<String> }
impl Playlist {
    // ① 只是读：借一个共享引用
    fn count(/*  */self) -> usize {
        self.songs.len()
    }
    // ② 要改：借一个可变引用
    fn add(/*  */self, song: &str) {
        self.songs.push(String::from(song));
    }
}
```

3. 这段只有结构体和方法，还缺 `main`。把下面这段接在它后面，中间空一行。这段不用改。

```rust,ignore
fn main() {
    let mut list = Playlist { songs: Vec::new() };
    list.add("Blue");
    list.add("Rust");
    println!("{}", list.count());   // 2
}
```

4. 先想清楚每个方法要不要改自己。`count` 只是数一数，不改。`add` 要往歌单里加，要改。
5. 提示。`self` 已经写在空位后面了，不用打。空位里填的是 `self` 前面的符号，翻回前面两个函数去看。`add_item` 要改列表，参数是 `cart: &mut Vec<String>`：抄它 `cart` 前面的 `&mut`，填进 ②。`total_length` 只是读，参数是 `names: &[String]`：只抄 `names` 前面的 `&`，填进 ①。填 `&mut` 时，后面留一个空格。改完运行 `cargo run`，应该打印 `2`。

<details>
<summary>🔑 参考答案</summary>

```rust
struct Playlist { songs: Vec<String> }
impl Playlist {
    fn count(&self) -> usize {           // 只是读，所以借来读
        self.songs.len()
    }
    fn add(&mut self, song: &str) {      // 要改，所以借来改
        self.songs.push(String::from(song));
    }
}
```

`main` 不用改，就是题目里那段。

再想一想：要是 `count` 写成 `count(self)`，前面不加 `&`，会怎样？照题目给的 `main`，它照样能跑。`count` 是最后一行，列表被拿走以后程序正好结束。现在在它后面再加一句 `list.add("Blue");`，再运行 `cargo run`。编译器报 `E0382`，说 `list` 已经被移走了。所以只读的方法一律写 `&self`。

**关键要点**：只是读的方法，用 `&self`；要改的方法，用 `&mut self`。前面“一个带方法的计数器”那道题，也是这个道理。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：购物车结算（改错）</strong>（点击展开）</summary>

**挑战**：一段购物的逻辑，算完总价再打九折。Rust 版编译不过。先读懂报错，再把它改对。

购物车里每一项是“名字加价格”。`total`（“总价”）算出所有价格的和。`apply_discount`（“打折”）给每项降价，`percent` 是减掉的百分比。下面这两个函数，一个只是读，一个要改，却借得一模一样。

1. 如果提示符的最后是 `playlist`，先输入 `cd ..`。然后用 `cargo new checkout` 创建项目，再 `cd checkout` 进入它。
2. 输入法保持在英文。把 `src/main.rs` 整个换成下面两段，中间空一行。中文注释可以不打。先运行 `cargo run`，看到报错再往下做。

```rust,ignore
fn total(cart: &[(String, u32)]) -> u32 {
    let mut sum = 0;
    for item in cart {
        sum += item.1;
    }
    sum
}
fn apply_discount(cart: &[(String, u32)], percent: u32) {   // ❌ 想改，却只借来读
    for item in cart {
        item.1 = item.1 * (100 - percent) / 100;
    }
}
```

```rust,ignore
fn main() {
    let mut cart = vec![("apple".to_string(), 300), ("bread".to_string(), 250)];
    println!("{}", total(&cart));            // 550
    apply_discount(&cart, 10);
    println!("{}", total(&cart));            // 495
}
```

3. 先认识几个写法。`("apple".to_string(), 300)` 是一个元组（第 3 章）：把名字和价格捆成一项。`.to_string()` 把那段文字变成 `String`。`item.1` 是这项的第 2 个东西，也就是价格。`.0` 是第 1 个。从 0 开始数，和下标一样。`&[(String, u32)]` 是“借来读的一串项”。`&mut [(String, u32)]` 是“借来改的一串项”，和前面交换两项的 `swap` 一样。
4. 运行以后，编译器先给一条黄色警告，说 `cart` 不需要 `mut`。这条先不用管，改对以后它就没了。真正的错是报错，编号 `E0594`。这一章前面没讲过它。它的意思是：你隔着一张只读的指路牌去改东西，这不行。下面是从报错里挑出来的几行。`total` 是对的，出错的是 `apply_discount`：

```text
error[E0594]: cannot assign to `item.1`, which is behind a `&` reference
  --> src/main.rs:10:9
   |
 9 |     for item in cart {
   |                 ---- this iterator yields `&` references
10 |         item.1 = item.1 * (100 - percent) / 100;
   |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ `item` is a `&` reference, so it cannot be written to
```

5. 看报错的三处。结论，`error` 那行说：不能给 `item.1` 赋值，因为它在一张只读的指路牌后面。地点，`-->` 那行说：第 10 行，就是 `item.1 = ...` 那一行。箭头有两处。第 9 行下面的 `----` 说：这个循环给出的是一张张只读的指路牌。第 10 行下面的 `^^^^` 说：不能隔着只读的指路牌写。指路牌只读，是因为参数写的是 `&[...]`。
6. 提示。报错说这东西只借来读，改不了。想想前面的 `swap`：要改列表的函数，参数是怎么写的？调用它时，列表前面又多了什么？照着改这里，一共两处。改完运行 `cargo run`，应该打印 `550` 和 `495`。

<details>
<summary>🔑 参考答案</summary>

```rust
fn apply_discount(cart: &mut [(String, u32)], percent: u32) {   // 借来改
    for item in cart {
        item.1 = item.1 * (100 - percent) / 100;
    }
}
```

`main` 里改一处：`apply_discount(&mut cart, 10);`。只改函数的参数、不改这一行的话，编译器会换一个报错，说两边的类型对不上。

**关键要点**：`total` 用 `&cart` 借来读，`apply_discount` 用 `&mut cart` 借来改。购物车从头到尾都在 `main` 手里。JavaScript 里两者写法相同，Rust 要你明说是读还是改。

</details>
</details>

***
