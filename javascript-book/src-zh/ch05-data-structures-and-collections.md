## 数据结构和集合

> **你将学到什么：** 用元组、数组和切片把几个值归成一组；用 `struct` 建模一条记录，并在 `impl` 块里写它的方法；用 `Vec<T>`、`HashMap<K, V>` 和 `HashSet<T>` 来做列表、映射和集合。
>
> **难度：** 🟢 入门

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **数据结构（data structure）**：把几个值组织在一起的办法。排成一排、贴上名字、按名字去查，都是不同的数据结构。
> - **集合（collection）**：装着许多个值的容器。一张购物清单、一本电话簿，在程序里都是集合。章标题里说的就是它。
> - **对象（object）**：JavaScript 里最常用的容器，里面放着一对一对的“名字：值”。这一章拿它当对照。
> - **数组（array）**：把一串值排成一排、按编号去找的容器。编号叫下标，从 0 开始数。
> - **元组（tuple）**：Rust 里把固定几个值按顺序捆成一组的东西。
> - **切片（slice）**：Rust 里“只借来看一段”的东西。它不复制，直接指向数组里连续的一小段。
> - **记录（record）**：一条带着几个命名字段的数据，比如一个用户的编号、姓名和邮箱。
> - **结构体（struct）**：Rust 里定义记录的办法。字段的名字和类型写一次，之后不能变。
> - **方法（method）**：属于某个类型、用点号调用的函数，写成 `值.方法名()`。
> - **`impl` 块**：给一个类型写方法的地方。
> - **`Vec<T>`**：Rust 里可以随时增减的列表（list）。尖括号里的 `T` 是一个留着的空位，用的时候把元素的类型填进去。
> - **`HashMap<K, V>`**：Rust 里的映射（map）。给一个键，查一个值。
> - **`HashSet<T>`**：Rust 里的 `Set`，每个值只放一份的容器。英文 set 和上面的 collection 都译作“集合”，但它只是集合的一种。
> - **编译器（compiler）**：把你写的代码翻译成计算机能执行的指令的程序。Rust 的编译器很严格，翻译之前会先检查代码有没有违反规则。

在 JavaScript 里，一个对象或者一个数组几乎能应付所有需要：一条记录、一张清单、一本字典、一堆不许重复的值。Rust 给每一件事单独配了一种类型，每种类型的形状是固定的，编译器会照着检查。这一章就一件一件地讲：先看 JavaScript 怎么做，再看 Rust 怎么做。

> **💡 生活比喻**
> JavaScript 的办法像一个大书包：什么都往里塞，要用什么就伸手翻什么。很灵活，可是东西放错了地方，要到伸手去拿的时候才会发现。
> Rust 的办法像一套分好格的收纳盒：铅笔格、橡皮格、尺子格，每一格只放规定的东西。装错了，出门前就有人提醒你。
>
> 对应到程序里：书包是对象和数组；收纳格是 Rust 的各种类型，每种的形状是固定的；出门前的提醒是编译器的检查。

### 元组和解构

> **📖 名词解释**（这一节的词）
> - **解构（destructuring）**：把容器里的东西按位置一次交给几个变量的写法。等号左边先写好一个“形状”，右边的值就照着形状拆开。
> - **模式（pattern）**：Rust 对这个“形状”的叫法。`let (width, height) = pair;` 里的 `(width, height)` 就是一个模式。

> **💡 生活比喻**
> 元组像一个分成固定几格的小盒子：一共几格是定好的，每格放一样东西，格子上不写名字。要取东西，只说“要第 0 格”。
>
> 对应到程序里：盒子是元组，格子是它的元素，`user.0` 就是“第 0 格”。格子的编号从 0 开始数。

在 JavaScript 里，想把几个值凑成一组，就把它们放进一个数组；想把它们取出来，用解构：按位置把数组里的每一项分别交给几个变量。Rust 为“一小组值”专门准备了一种类型：**元组**。

```js
// JavaScript —— 用一个数组当“一对值”，再用解构拆开
const pair = [1920, 1080];
const [width, height] = pair;
console.log(`${width}x${height}`);     // 1920x1080
```

上面这段 JavaScript 代码做的事：`pair`（一对）是一个数组，装着 `1920` 和 `1080` 两个数。`const [width, height] = pair;` 是解构：按位置把第一项交给 `width`（宽），第二项交给 `height`（高）。`console.log(…)` 是 JavaScript 里打印东西的办法。最后一行用模板字符串（template literal，反引号里可以嵌变量的写法）把两个数拼成一行打印出来。

```rust
// Rust —— 元组的元素个数固定，每个元素有自己的类型
fn main() {
    let pair = (1920, 1080);
    let (width, height) = pair;             // 解构的写法一样
    println!("{width}x{height}");           // 1920x1080
    let user = (1, "Ada", true);            // 类型是 (i32, &str, bool)
    println!("{} {}", user.0, user.1);      // 1 Ada —— 按位置读元素
}
```

上面这段 Rust 代码做的事：`(1920, 1080)` 是一个元组，括号里用逗号隔开的就是它的元素。`let (width, height) = pair;` 同样是解构，写法和 JavaScript 几乎一样。第二个元组 `user` 装了三样类型不同的东西：一个整数、一段文字、一个布尔值，所以它的类型是 `(i32, &str, bool)`。`user.0` 和 `user.1` 是按位置读元素。

元组的元素个数固定，类型可以各不相同，元素没有名字。想取其中一个，按位置写 `user.0`；想全部取出来，用一个模式把元组拆开。Rust 的函数要一次返回好几个值，返回的就是一个元组。

### 数组和切片

> **📖 名词解释**（这一节的词）
> - **定长数组**：长度永远不变的数组，类型写成 `[T; N]`，读作“`T` 数组，长度 `N`”：`T` 是元素的类型，`N` 是元素的个数。
> - **属性（property）**：JavaScript 里写在点号后面、不加括号就能读的东西，比如数组的 `length`。方法要加括号，比如 `push(…)`。
> - **引用（reference）**：一张“指路牌”，上面写着东西放在哪里。它本身不是那个东西。
> - **`panic`**：程序带着一条错误信息当场停下来，因为做了一件不被允许的事，比如读一个不存在的下标。
> - **`Option`**：Rust 里表示“盒子里可能有，也可能没有”的类型。有东西时是 `Some(值)`，没有时是 `None`。

> **💡 生活比喻**
> 数组像走廊里一排编了号的储物柜，柜子的个数焊死了，不能加也不能拆。切片像一张便条，上面写着“只看 1 号柜到 3 号柜，不含 3 号”。拿着便条的人能看这几格里的东西；柜子还在原地，没有人把东西搬出去复印一份。
>
> 对应到程序里：储物柜是数组，柜子里的东西是元素；便条是切片，便条上的范围就是 `1..3`。`&numbers[1..3]` 就是在写这张便条。

JavaScript 只有一种数组，什么活都干：它可以变长，也能装各种类型的值。Rust 把这份活拆开了。**定长数组** `[T; N]` 恰好有 `N` 个类型为 `T` 的元素，长度永远不变；能变长的列表是 `Vec<T>`（这一章后面会讲）。

```js
// JavaScript —— 数组会变长，什么类型都能装
const numbers = [3, 1, 2];
numbers.push(4);
console.log(numbers[0], numbers[10]);   // 3 undefined —— 没有这个下标，也不报错
console.log(numbers.slice(1, 3));       // [ 1, 2 ] —— 一个新数组
```

上面这段 JavaScript 代码做的事：`numbers` 一开始是 `[3, 1, 2]`。`push(4)` 在末尾添上 `4`，数组变成了四个元素，长度就这样变了。`numbers[0]` 按下标取第一个元素，得到 `3`；`numbers[10]` 想取第 11 个元素，可数组里根本没有这么多，JavaScript 不报错，只给出 `undefined`（意思是“这里没有值”）。`slice(1, 3)` 把下标 1 到下标 3 之间（不含 3）的元素复制出来，装进一个新数组。

```rust
// Rust —— [T; N] 是一个数组，恰好有 N 个类型为 T 的值
fn sum(items: &[i32]) -> i32 {      // 一个切片：数组和 Vec 都能传进来
    let mut total = 0;
    for n in items {
        total += *n;                // n 是指向一个元素的引用；*n 才是元素本身
    }
    total
}

fn main() {
    let numbers = [3, 1, 2];        // 类型是 [i32; 3]
    // println!("{}", numbers[10]);             // ❌ error: this operation will panic at runtime（这个操作运行时会 panic）—— 编译器看得出来，拒绝构建
    println!("{:?}", numbers.get(10));          // ✅ None —— get 是安全的取法
    println!("{} {}", sum(&numbers), sum(&numbers[1..3]));   // 6 3 —— 先传整个数组，再传它的一段切片
}
```

上面这段 Rust 代码做的事：函数 `sum` 收一个切片 `&[i32]`，把里面的数加起来。`main` 里先是一个三个元素的数组，类型是 `[i32; 3]`。用 `get(10)` 去读不存在的下标 10，得到 `None`，程序照常往下走。最后调用两次 `sum`：一次传整个数组，加起来是 6；一次只传下标 1 到下标 3 之间（不含 3）的那一段，也就是 `1` 和 `2` 这两个数，加起来是 3。

Rust 这边，`numbers[0]` 的写法和 JavaScript 一样。长度要调用方法 `numbers.len()`：JavaScript 的 `length` 是一个属性，Rust 这里是一个方法。越界的下标在 Rust 里混不过去。编译器看得出来的（三个元素的数组取 `numbers[10]`），程序根本构建不出来；下标要到运行时才算得出来的，程序会 **panic**（崩溃），带着一条错误信息停下来。安全的取法是 `get`：它返回一个 **`Option`**，也就是“盒子里可能有也可能没有”。有值时是 `Some(value)`，没有时是 `None`。它是 Rust 用来代替 `undefined` 的东西，第 6 章会细讲。

`&numbers[1..3]` 是一个**切片**：指向从下标 1 开始、到下标 3 为止（不含下标 3）的那几个元素的引用。范围和 `slice(1, 3)` 一样，但是什么都不复制。它的类型是 `&[i32]`。数组和 `Vec` 都可以当成切片借出去，所以一个接收 `&[i32]` 的函数两种都能用：`scores` 是一个 `Vec<i32>` 时，`sum(&scores)` 也行。

***

## 结构体对比对象

> **📖 名词解释**（这一节的词）
> - **对象字面量（object literal）**：直接用花括号 `{ … }` 写出来的对象，花括号里是一对一对的“字段名：值”。
> - **字段（field）**：对象或结构体里的一对“名字：值”，比如 `name: "Ada"`。
> - **类（class）**：JavaScript 里给对象配方法的写法，可以当成一张“造对象的图纸”。
> - **实例（instance）**：照着类造出来的一个具体对象。
> - **静态方法（static method）**：直接在类上调用、不用先造对象的方法。
> - **展开运算符（spread operator）**：`...`。把一个对象里的字段全部摊开，放进一个新的对象字面量。
> - **属性（attribute）**：Rust 里写在 `#[…]` 中、给编译器看的备注。它和 JavaScript 的属性（property）不是一回事，只是中文译名相同。

> **💡 生活比喻**
> JavaScript 的对象像一张白纸：想到什么就往上写一条，“姓名：Ada”“角色：管理员”，已有的条目随时能涂改。
> Rust 的结构体像一张印好的登记表：上面印着几个格子，格子的名字和该填什么都定死了，一人一张，谁也不能自己加格子。`impl` 块像贴在表格背面的使用说明：这张表能办哪些事，都写在上面。
>
> 对应到程序里：白纸是对象，登记表是 `struct`，格子是字段，使用说明是 `impl` 块里的方法。

JavaScript 的**对象字面量**是一条带命名字段的记录，字段随时可以加、改、删。Rust 里对应的东西是**结构体（`struct`）**：字段和它们的类型只声明一次，之后不能变。

```js
// JavaScript —— 对象字面量装数据；类给它加上方法
const user = { id: 1, name: "Ada", email: "ada@example.com", isActive: true };
user.isActive = false;               // 字段可以改……
user.role = "admin";                 // ……新字段也随时能加
class User {
  constructor(id, name) { this.id = id; this.name = name; }
  greeting() { return `Hi, I am ${this.name}`; }      // this 是“调用这个方法的那个对象”
  static guest() { return new User(0, "guest"); }     // 在类上调用，不在某个实例上调用
}
const guest = { ...User.guest(), id: 7, name: "Grace" };   // 一份改了几处的副本
console.log(User.guest().greeting(), guest.name);          // Hi, I am guest Grace
```

上面这段 JavaScript 代码做的事：`user` 是一个对象字面量，花括号里是四对“字段名：值”，比如 `id: 1`。`user.isActive = false` 把一个已有的字段改掉；`user.role = "admin"` 添了一个原本没有的字段。两种操作都不需要事先声明。

下半部分是一个类 `User`。`constructor`（构造函数）在造对象时运行，把传进来的编号和名字写到 `this` 上；`this` 指的是“现在这个对象自己”。`greeting()` 是一个方法，它用 `this.name` 拼出一句问候。前面的 `static` 说明 `guest()` 是静态方法：不用先造对象，直接写成 `User.guest()` 调用，它造出一个编号为 0、名叫 `guest`（访客）的实例。`const guest = …` 这一行里的 `...` 是展开运算符：`{ ...User.guest(), id: 7, name: "Grace" }` 先把访客的字段全部摊开，再把 `id` 改成 7、`name` 改成 `Grace`，得到一个新的对象。最后一行的 `console.log(…)` 打印两样东西，中间用空格隔开：一是 `User.guest()` 造出的访客的问候 `Hi, I am guest`，二是新对象的名字 `guest.name`，也就是 `Grace`。所以输出是 `Hi, I am guest Grace`。

```rust
// Rust —— 字段在 struct 里只声明一次；方法写在 impl 块里
#[derive(Debug)]
struct User {
    id: u32,
    name: String,
    email: Option<String>,           // Some(地址) 或 None，用来代替可能为空的字符串
    is_active: bool,
}

impl User {
    fn greeting(&self) -> String {   // &self 就是 Rust 的 this
        format!("Hi, I am {}", self.name)
    }
    fn guest() -> Self {             // 没有 self：关联函数，类似静态方法
        User { id: 0, name: String::from("guest"), email: None, is_active: true }
    }
}

fn main() {
    let mut user = User {
        id: 1,
        name: String::from("Ada"),
        email: Some(String::from("ada@example.com")),
        is_active: true,
    };
    println!("{}", user.greeting()); // Hi, I am Ada
    user.is_active = false;          // 改字段需要 let mut
    println!("{} {:?} {}", user.id, user.email, user.is_active);   // 1 Some("ada@example.com") false
    // user.role = String::from("admin");   // ❌ error[E0609]: no field `role` on type `User`（类型 `User` 上没有 `role` 这个字段）
    let grace = User { id: 7, name: String::from("Grace"), ..User::guest() };   // 一份改了几处的副本
    println!("{:?}", grace);         // User { id: 7, name: "Grace", email: None, is_active: true }
}
```

上面这段 Rust 代码做的事：`struct User { … }` 声明了这张“登记表”有哪几个格子，每个格子里能放什么类型。`email` 的类型是 `Option<String>`：用户可能没有邮箱，有邮箱就写成 `Some(邮箱)`，没有就写 `None`。`impl User { … }` 里是它会的两件事：`greeting` 读出自己的名字，拼一句问候；`guest` 不带 `self`，它的任务就是造出一个访客。`main` 里先照着声明造出一个 `user`，把 `is_active` 改成 `false`，然后用 `..User::guest()` 造出 `grace`：编号写 7，名字写 `Grace`，剩下没写的两个字段是从访客那里取来的（其中一个其实是被拿走的，下面会讲）。

`#[derive(Debug)]` 是一个**属性（attribute）**：写在 `#[…]` 里、给编译器看的一条备注。`derive` 的意思是“请编译器自动替我写好”。这一条让 `User` 能用 `{:?}` 打印出来。没有它，`println!("{:?}", grace)` 编译不过：你自己定义的类型，Rust 本来不知道该怎么打印。每一个 `User` 恰好有这四个字段、这四种类型。想给一个已经造好的值添一个新字段（`user.role = …`）是编译错误（`E0609`，`User` 上没有 `role` 这个字段）。字段名要用 `snake_case`（蛇形命名：单词全小写，用下划线连接）；写成 `camelCase`（驼峰命名，像 `isActive`）编译器会给出警告。

方法写在 `impl` 块里。方法的第一个参数是 `self`，它就是 Rust 里的 `this`；`&self` 表示这个方法只读值，`&mut self` 表示它可以改值（第 4 章讲过这两个）。`self` 从来不用你自己传：它永远就是点号前面的那个值。`impl` 块里的 `Self` 指的就是 `User`。块里不带 `self` 的函数叫**关联函数（associated function）**，用 `::` 接在类型后面调用，类似静态方法：`User::guest()`。负责造出一个值的那一个通常叫 `new`：`Vec::new()` 和 `HashMap::new()` 都是这个套路。

`..User::guest()` 是**更新语法（update syntax）**：你写出来的字段用你给的值，其余字段全部取自 `..` 后面那个值（下面叫它基底值），就像 `{ ...base, id: 7, name: "Grace" }`。注意顺序：在 JavaScript 里，写在后面的展开会覆盖前面的字段；在 Rust 里，你亲手写出来的字段赢过基底值。你没写出来的字段是从基底值里拿出来的：`email` 被拿走了，这叫**移动**（move），它归了新造的那个值；`is_active` 是 `bool`，只是复制了一份。所以之后不能再把一个基底变量当成整体来用。想留住它，就在 derive 列表里加上 `Clone`（`#[derive(Debug, Clone)]`），并写成 `..base.clone()`。`Clone` 的意思是“请编译器替 `User` 写好整份复制的办法”；`base.clone()` 就是照这个办法复制出一份新的来用，基底值本身还留在你手里。同样道理，`let other = user;` 会把整个结构体也移走，之后 `user` 就不能再用——[第 7 章 — 所有权与借用](ch07-ownership-and-borrowing.md) 解释了原因。

***

## `Vec` 对比数组

> **📖 名词解释**（这一节的词）
> - **列表**：元素有先后顺序、每个有自己的下标的一串值。`Vec<T>` 就是 Rust 里可以变长的列表。
> - **`vec![…]`**：用一列值造出一个 `Vec` 的写法，相当于 JavaScript 的数组字面量 `[ … ]`。

> **💡 生活比喻**
> 玩具火车有两款。一款的车厢是焊死的：出厂几节就是几节，这是定长数组。另一款随时能在车尾挂上一节，也能把最后一节摘下来，这是 `Vec`。
>
> 对应到程序里：车厢是元素，`push` 是挂上一节，`pop` 是把最后一节摘下来拿走。

JavaScript 的数组大多会伸长、缩短。Rust 里对应的是 `Vec<T>`（*vector*，向量的缩写）：一个有序的列表，里面的值全是同一种类型 `T`。

```js
// JavaScript —— 数组会伸长、缩短
const cart = ["apple", "bread"];
cart.push("milk");                     // 在末尾加一项
console.log(cart.pop());               // milk —— 从末尾取走一项
cart.splice(1, 0, "pear");             // 在下标 1 处插入一项
console.log(cart.splice(1, 1)[0]);     // pear —— 删掉下标 1 处的元素
console.log(cart.includes("bread"));   // true
```

上面这段 JavaScript 代码做的事：`cart`（购物车）一开始是 `["apple", "bread"]`。`push("milk")` 在末尾添上 `"milk"`。`pop()` 把末尾那一项取走并交回来，所以打印出 `milk`，数组又变回两项。`splice(1, 0, "pear")` 在下标 1 处插入 `"pear"`，中间那个 `0` 表示“一个也不删”。`splice(1, 1)` 删掉下标 1 处的 1 项，并把删掉的东西交回来，所以打印出 `pear`。最后 `includes("bread")` 问一句“数组里有 `"bread"` 吗”，答案是 `true`。

```rust
// Rust —— Vec<T> 是可以变长的列表
fn main() {
    let mut cart = vec!["apple", "bread"];        // Vec<&str>：一个装着字符串切片的列表
    cart.push("milk");                            // 在末尾加一项
    println!("{:?}", cart.pop());                 // Some("milk") —— 列表为空时是 None
    cart.insert(1, "pear");                       // 在下标 1 处插入一项
    println!("{}", cart.remove(1));               // pear —— 删掉下标 1 处的元素
    println!("{}", cart.contains(&"bread"));      // true —— contains 接收的是值的引用
    // println!("{}", cart[10]);                  // ❌ 能编译，但运行时会 panic：index out of bounds（下标越界）
    println!("{:?}", cart.get(10));               // ✅ None —— get 是安全的取法
    println!("{} {:?}", cart.len(), &cart[0..1]); // 2 ["apple"] —— Vec 的一段切片，不复制
    for item in &cart {                           // 按顺序访问每一个元素
        println!("{item}");                       // 先 apple，再 bread
    }
}
```

上面这段 Rust 代码做的事：`vec![…]` 造出一个 `Vec`，后面几步和 JavaScript 那段一一对应：`push` 在末尾加，`pop` 从末尾取走，`insert(1, "pear")` 在下标 1 处插入，`remove(1)` 删掉下标 1 处的元素，`contains` 问有没有某一项。有两处不同。第一，`pop` 打印出来的是 `Some("milk")` 而不是 `milk`：列表可能已经是空的，所以它交回来的是一个 `Option`。第二，`contains` 要写成 `contains(&"bread")`，多了一个 `&`。最后两行先打印列表的长度，和从它开头切下来的一小段（只含第一项），再用 `for` 循环把每一项按顺序打印出来。

`vec![…]` 用一列值造出一个 `Vec`，就像数组字面量。`T` 是元素的类型：这里的 `cart` 是 `Vec<&str>`，一个装着字符串切片（`&str`，也就是借来的一段文字）的列表；一列自己拥有数据的字符串（`String`）就是 `Vec<String>`，那时要写 `cart.push(String::from("milk"))`。空列表写成 `let mut cart: Vec<String> = Vec::new();`：类型必须写出来，因为没有元素可以让编译器推断。`pop` 返回一个 `Option`，`remove` 返回被删掉的那个元素，`&cart[0..1]` 是 `Vec` 的一段切片，相当于 `cart.slice(0, 1)`，但不复制。

注意：前面定长数组里，像 `numbers[10]` 这样明明白白写出来的越界下标，编译器直接报错；这里对 `Vec`，同样的写法编译器不拦，要到运行时才 panic。所以 `get` 才是安全的取法。

`for item in &cart` 逐个访问元素，但不把它们从列表里拿走；`cart.iter()` 就是这个循环背后调用的方法。写成 `for item in &mut cart`，就能一边遍历一边改每个元素（第 12 章讲得更多）。

***

## `HashMap` 对比对象和 `Map`

> **📖 名词解释**（这一节的词）
> - **键（key）和值（value）**：查的时候用的名字叫键，查到的东西叫值。“键值对”就是一对“名字：内容”。
> - **字典（dictionary）**：按键查值的容器，也叫映射（map）。JavaScript 里用普通对象或 `Map`，Rust 里用 `HashMap`。
> - **`Map`**：JavaScript 自带的一种字典，键可以是任何类型的值。
> - **哈希表（hash table）**：`HashMap` 背后的办法。它拿键算出一个存放位置，不用从头到尾翻，就能直接找到值。
> - **计数器（counter）**：记录“每个东西出现了几次”的字典。
> - **导入（`import`）**：把别处写好的东西拿进来用的语句。Rust 的写法是 `use`。

> **💡 生活比喻**
> 一排不按名字排序的储物柜。管理员手里有一套算法：你报一个名字，他一算就知道该开哪一格，一步走过去，不用一格一格地找。
>
> 对应到程序里：名字是键，格子里的东西是值，“按名字算位置”就是哈希表在做的事。代价是格子不按你放东西的先后排，想按放进来的顺序看一遍，它给不出顺序。

JavaScript 用一个普通对象或者一个 `Map` 来“给一个键，存一个值”。Rust 用 `HashMap<K, V>`：键的类型是 `K`，值的类型是 `V`。

```js
// JavaScript —— 普通对象当字典用，再看一眼 Set
const stock = { apple: 3, milk: 2 };
stock.pear = 1;                        // 插入……
stock.apple = 0;                       // ……或者更新：写法一样
console.log(stock.pear, stock.plum);   // 1 undefined —— 没有这个键，也不报错
const counts = {};                     // 计数器的“插入或更新”
for (const word of ["apple", "pear", "apple"]) {
  counts[word] = (counts[word] ?? 0) + 1;
}
console.log(counts);                   // { apple: 2, pear: 1 }
const tags = new Set(["rust", "js"]);  // Set 里每个值只存一份
tags.add("rust");                      // 已经有了：什么也不发生
console.log(tags.size, tags.has("js"));   // 2 true
```

上面这段 JavaScript 代码做的事：`stock`（库存）是一个普通对象，`apple` 有 3 个，`milk` 有 2 个。`stock.pear = 1` 是插入一个新键，`stock.apple = 0` 是改一个旧键，写法完全一样。读一个不存在的键 `stock.plum`，不报错，得到 `undefined`。

中间几行在数单词出现了几次。`counts` 一开始是空对象。循环每拿到一个单词，就把它的次数加一：`counts[word]` 是这个单词原来的次数，`??` 的意思是“左边是 `null` 或 `undefined`（两者都表示“这里没有值”）时，就用右边的 `0`”。`"apple"` 出现了两次，所以最后打印出 `{ apple: 2, pear: 1 }`。

最后三行是 `Set`：每个值只放一份的容器。`tags` 里已经有 `"rust"` 和 `"js"`，再 `add("rust")` 什么也不会变，所以 `size`（里面有几个值）还是 2；`has("js")` 问“有 `"js"` 吗”，答案是 `true`。

```rust
// Rust —— HashMap<K, V> 为每个类型为 K 的键，存一个类型为 V 的值
use std::collections::{HashMap, HashSet};

fn main() {
    let mut stock = HashMap::from([("apple", 3), ("milk", 2)]);
    stock.insert("pear", 1);                  // 插入……
    println!("{:?}", stock.insert("apple", 0));   // Some(3) —— 替换：旧值被返回
    println!("{:?}", stock.get("plum"));      // None —— 没有这个键，也不报错
    println!("{}", stock.get("apple").unwrap());   // 0 —— unwrap：拿到值；键不存在时 panic
    if let Some(milk) = stock.get("milk") {   // 安全的写法：只有键存在时才运行花括号里的代码
        println!("milk: {milk}");             // milk: 2
    }
    println!("{:?}", stock.remove("pear"));   // Some(1) —— 被删掉的值
    for (name, count) in &stock {             // 每一项各一次；顺序没有保证
        println!("{name}: {count}");
    }
    let mut counts: HashMap<&str, i32> = HashMap::new();   // 计数器的“插入或更新”
    for word in ["apple", "pear", "apple"] {
        let count = counts.entry(word).or_insert(0);       // 已经存的值，或者新放进去的 0
        *count += 1;                                       // 就地修改它
    }
    println!("{}", counts.get("apple").unwrap());          // 2
    let mut tags = HashSet::from(["rust", "js"]);          // HashSet 里每个值只存一份
    println!("{} {}", tags.insert("rust"), tags.len());    // false 2 —— 这个值已经在里面了
}
```

上面这段 Rust 代码做的事：`stock` 是一个 `HashMap`。`insert` 既能插入新键，也能替换旧键；替换时把旧值交回来，所以打印出 `Some(3)`。`get("plum")` 找不到键，交回 `None`。`if let Some(milk) = stock.get("milk") { … }` 读作：如果 `stock.get("milk")` 交回来的是 `Some(值)`，就把值交给 `milk`，运行花括号里的代码；是 `None` 就跳过。`remove` 删掉一项，并把删掉的值交回来。中间的 `counts` 和 JavaScript 那段一样是数单词次数，用的是 `entry`。最后的 `tags` 是一个 `HashSet`，再插入一次 `"rust"`，交回来 `false`，因为它已经在里面了。

`HashMap` 是一张**哈希表**：给一个键，它能直接算出该去哪儿找对应的值，不用从头翻一遍。和 JavaScript 的 `Map` 一样，键不必是字符串（普通对象的键只能是字符串和 Symbol，一种特殊的值）。它默认没有导入，所以要先写一行 `use`（`use` 就是 Rust 的 `import`；第 8 章讲模块）。

`get` 返回一个 `Option<&V>`：要么是指向值的引用，要么是 `None`。JavaScript 在同样的位置给出的是 `undefined`。`unwrap()` 把值取出来，遇到 `None` 就 panic，所以只在“这个键一定存在”时才用它。`if let Some(v) = map.get(k) { … }` 只在键存在时才运行花括号里的代码，后面还可以加一个 `else` 处理另一种情况。第 6 章会回头讲 `if let`，以及第三种办法，对 `Option` 做 `match`。`get` 接收的是键的引用：像 `"milk"` 这样的字符串字面量（直接写在代码里的那段文字）本来就是引用；数字则要加 `&`（`users.get(&id)`）。用下标写法（`stock["milk"]`）也行，但键不存在时会 panic。

`for (name, count) in &stock` 把每一项当成一个元组交出来。`HashMap` 不保证任何顺序，而 JavaScript 的 `Map` 会保持插入顺序（普通对象也是，只要键不是整数样子的）。想要排好序的键，改用 `BTreeMap`。

`entry(key)` 是**entry API**：它只查找一次这个键，然后交回字典里那个值的引用。可能是已经存着的那个，也可能是 `or_insert(0)` 刚放进去的 0；`*count` 就是它背后的那个值。这是 Rust 里“插入或更新”的惯用写法，代替了 `counts[word] = (counts[word] ?? 0) + 1`。

### `HashSet` 对比 `Set`

> **💡 生活比喻**
> `Set` 和 `HashSet` 像班级的名册：同一个名字只写一次，有人再报一次名字，册子上也不会多出一行。
>
> 对应到程序里：名字是值，名册是 `Set` 或 `HashSet`，`add` / `insert` 是往册子上报名字，`has` / `contains` 是查一查名字在不在册上。

上面两段代码的最后几行，分别是 `Set` 和 `HashSet<T>`。`HashSet<T>` 相当于一个只有键、没有值的 `HashMap`，每个值只存一份。值已经在里面时，`insert` 什么都不改，并返回 `false`；`remove` 在值原本在里面时返回 `true`。`Set` 会保持插入顺序，`HashSet` 没有顺序。

### 集合套集合

元素类型自己也可以是一个集合或一个结构体，类型是可以套起来的。

```js
// JavaScript —— 一个对象，它的每个值都是数组
const lists = {};
for (const [list, item] of [["fruit", "apple"], ["fruit", "pear"], ["dairy", "milk"]]) {
  lists[list] ??= [];                 // 这个键还没有数组时，先建一个空数组
  lists[list].push(item);
}
console.log(lists.fruit, lists.dairy);   // [ 'apple', 'pear' ] [ 'milk' ]
```

上面这段 JavaScript 代码做的事：`lists` 是一个空对象，它的每个键对应一个数组。循环逐个处理“清单名，商品”这样的配对，并用解构把配对拆成 `list` 和 `item`。`lists[list] ??= []` 的意思是“这个键下面还没有数组，就先建一个空数组”，然后 `push` 把商品放进去。三轮下来，`fruit`（水果）下面有 `apple` 和 `pear`，`dairy`（乳制品）下面有 `milk`。

```rust
// Rust —— HashMap<String, Vec<String>>：一个字典，它的值是列表
use std::collections::HashMap;

fn main() {
    let mut lists: HashMap<String, Vec<String>> = HashMap::new();
    for (list, item) in [("fruit", "apple"), ("fruit", "pear"), ("dairy", "milk")] {
        lists.entry(String::from(list)).or_default().push(String::from(item));
    }
    println!("{:?}", lists.get("fruit").unwrap());   // ["apple", "pear"]
}
```

Rust 这边的类型写成 `HashMap<String, Vec<String>>`，读作“键是 `String`，值是 `Vec<String>`”，也就是 TypeScript 里写的 `Map<string, string[]>`。因为键和值的类型都是 `String`，循环里拿到的 `list` 和 `item` 却是借来的文字（`&str`），所以要先用 `String::from(…)` 变成 `String`。`or_default()` 和 `or_insert` 是一回事，只是放进去的是这种类型默认的值，对 `Vec` 来说就是一个空列表。所以这一行的效果是：遇到新键就先建列表，遇到已有的键就直接往后加。

### 速查表：JavaScript 和 Rust 里的集合

| 任务 | JavaScript | Rust |
|---|---|---|
| 定长列表 / 可变长的列表 | 数组 | 数组 `[i32; 3]` / `Vec<T>` |
| 在末尾加 / 删 | `push(x)` / `pop()` | `push(x)` / `pop()`（返回 `Option<T>`） |
| 按下标安全地读 | `a[i]` 得到 `undefined` | `v.get(i)` 得到 `Option<&T>` |
| 取列表的一部分 | `a.slice(1, 3)`（一份副本） | `&v[1..3]`（一个切片，不复制） |
| 带字段和方法的记录 | 对象字面量 / 类 | `struct` + `impl` |
| 字典：按键安全地读 | `obj[k]` 得到 `undefined` | `map.get(&k)` 得到 `Option<&V>` |
| 计数 | `obj[k] = (obj[k] ?? 0) + 1` | `*map.entry(k).or_insert(0) += 1` |
| 不重复的值 | `Set` | `HashSet<T>` |

> 📌 **另请参阅：** [第 6 章 — 枚举与模式匹配](ch06-enums-and-pattern-matching.md) 讲 `Option` 和 `match`；[第 7 章 — 所有权与借用](ch07-ownership-and-borrowing.md) 解释移动和引用；[第 12 章 — 闭包和迭代器](ch12-closures-and-iterators.md) 展示 `iter()` 还能做什么。

---

## 练习

<details>
<summary><strong>🏋️ 练习：购物车</strong>（点击展开）</summary>

**挑战**：给一个购物车建模，算出它的总价，并按 id（编号）找到某一件商品。

1. 定义一个 `CartItem` 结构体，有 `id: u32`、`name: String`、`price: f64` 和 `quantity: u32` 四个字段。
2. 给它写一个方法 `line_total(&self) -> f64`，返回单价乘以数量。
3. 写 `fn cart_total(items: &[CartItem]) -> f64`，把每一项的小计加起来。
4. 写 `fn find_item(items: &[CartItem], id: u32) -> Option<&CartItem>`，返回 id 对应的那一项；没有这样的一项时返回 `None`。
5. 在 `main` 里，用两位小数打印总价。然后查找 id `2` 和 `9`，打印那一项的名字，或者打印 `no item with that id`。

<details>
<summary>🔑 参考答案</summary>

```rust
struct CartItem {
    id: u32,
    name: String,
    price: f64,
    quantity: u32,
}

impl CartItem {
    fn line_total(&self) -> f64 {
        self.price * self.quantity as f64      // 小计 = 单价 × 数量；as f64 把整数换成小数
    }
}

fn cart_total(items: &[CartItem]) -> f64 {
    let mut total = 0.0;
    for item in items {
        total += item.line_total();
    }
    total
}

fn find_item(items: &[CartItem], id: u32) -> Option<&CartItem> {
    for item in items {
        if item.id == id {
            return Some(item);         // 找到了：交回指向这一项的引用
        }
    }
    None                               // 找遍了也没有
}

fn main() {
    let cart = vec![
        CartItem { id: 1, name: String::from("apple"), price: 0.5, quantity: 3 },
        CartItem { id: 2, name: String::from("bread"), price: 2.25, quantity: 1 },
    ];
    println!("{:.2}", cart_total(&cart));   // 3.75
    for id in [2, 9] {
        if let Some(item) = find_item(&cart, id) {
            println!("{id}: {}", item.name);            // 2: bread
        } else {
            println!("{id}: no item with that id");     // 9: no item with that id
        }
    }
}
```

**关键要点**：结构体负责装数据，`impl` 块负责装“这些数据能做的事”。一个接收 `&[CartItem]` 的函数可以处理整个 `Vec`，却不用把它拿走。`find_item` 交回来的东西和 `HashMap::get` 交回来的是同一种：一个 `Option`，里面是指向某一件商品的引用，商品本身还留在购物车里。

</details>
</details>

***
