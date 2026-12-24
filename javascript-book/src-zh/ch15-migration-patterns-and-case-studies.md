## 迁移模式和案例研究

> **你将学到什么：** 类（class）、`extends` 和 Express 的中间件怎样换成 Rust 的写法；哪个 crate 顶替哪个 npm 包；以及怎样用 axum、clap 和普通的 Rust 重建三个小程序。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **迁移（migration）**：把一个用 JavaScript 写的程序改写成 Rust 的过程。**迁移模式**就是改写时常用的套路：看到 JavaScript 里的某一种写法，就知道该换成 Rust 里的哪一种。
> - **案例研究（case study）**：一个完整的小例子，从 JavaScript 版本一路看到 Rust 版本。这一章有三个。
> - **类（class）**：JavaScript 的一种写法，把几个相关的数据（比如购物车里的商品）和操作这些数据的函数装在一起。
> - **`extends`（继承，inheritance）**：让一个类直接拿来用另一个类已经写好的代码。子类“继承”父类。
> - **Express**：在 Node.js 上写服务器时常用的一个库。服务器就是一直运行着、等人来要东西、要了就给的那个程序。
> - **Node.js**：在浏览器之外运行 JavaScript 的程序。用 JavaScript 写服务器、写命令行工具，都靠它。
> - **TypeScript**：给 JavaScript 加上类型标注的一种写法（第 10 章讲过）。下面“继承变成 trait”那一节，对照的 JavaScript 一侧就用它来写。
> - **中间件（middleware）**：夹在“收到请求”和“正式处理”中间的一段代码，比如先检查对方有没有带对通行证。
> - **crate**：Rust 的“包”：别人写好、你可以直接拿来用的一个库，或者一整个程序。
> - **npm**：JavaScript 的包管理器，管着 JavaScript 的包。Rust 这边管 crate 的工具叫 Cargo。
> - **axum**：Rust 里写服务器用的一个 Web 框架（帮你搭好程序骨架、你只管往里填逻辑的代码），干的活和 Express 差不多。
> - **clap**：Rust 里读取命令行参数用的 crate，干的活和 commander（Node.js 上一个解析命令行参数的包）差不多。

这本书前面几乎每一章都是先看 JavaScript（有时是 TypeScript）怎么写，再看 Rust 怎么写。读到这里，Rust 的大部分你已经学过了，还差的是中间那座桥：手边是一个 TypeScript 文件，该换成 Rust 里的哪种写法？这一章的每一种模式都把两种写法并排摆出来，照着比一比，你就能给自己的代码找到答案。

先打个比方。

> **💡 生活比喻**
> 搬家的时候，东西还是那些东西，只是每样东西在新家里都有了新的位置：书从床头搬到了书架，锅从地上搬进了橱柜。老朋友第一次来，按老经验问“剪刀是不是在电视柜第二个抽屉”，那就找不到了，得记住新家的规矩。
>
> 对应到程序里：搬家就是把程序从 JavaScript 改写成 Rust。东西是数据和对数据的操作，它们本身没有变；变的是放的位置和叫的名字。JavaScript 里的 `class` 搬进 Rust，成了“结构体加 impl 块”；`extends` 搬过去，成了 trait。这一章就是那张“旧家放在哪儿、新家放在哪儿”的对照表。

### 类变成结构体和 impl 块

> **📖 名词解释**
> - **构造函数（constructor）**：写 `new Cart("Ada")` 时自动运行的那个函数，负责把一个新对象造出来、把数据填好。
> - **方法（method）**：写在类里面、用点号调用的函数，比如 `cart.add("apple")`。
> - **结构体（struct）**：Rust 里把几个数据打包在一起的写法（第 5 章讲过）。
> - **impl 块**：Rust 里专门放某个结构体的方法的一段代码。
> - **关联函数（associated function）**：写在 `impl` 块里、但第一个参数不是 `self` 的函数，用 `::` 调用，比如 `Cart::new`。它属于这个类型，不属于某一个具体的购物车（第 5 章讲过）。
> - **模块（module）**：Rust 里把代码分开放的一个个文件或段落。每个模块里的东西默认只有自己人能用（第 8 章讲过）。

类把数据和读写这些数据的方法打包在一起。Rust 把这两样拆开：数据放进 `struct`（结构体），方法放进 `impl` 块，构造函数变成一个关联函数。

```js
// JavaScript —— 一个类：带一个构造函数、一个私有字段和一个方法
class Cart {
  #items = [];                                // 私有（private）：只有这个类自己的方法能碰它
  constructor(user) { this.user = user; }
  add(item) {                                 // 返回加入之后一共有几件商品
    this.#items.push(item);
    return this.#items.length;
  }
}
const cart = new Cart("Ada");
console.log(cart.add("apple"), cart.add("bread"));   // 1 2（加完第一件是 1 件，加完第二件是 2 件）
```

上面这段 JavaScript 代码做的事：`class Cart` 定义了一个叫 `Cart`（购物车）的类。名字前面带 `#` 的 `#items` 是一个**私有字段**：类的外面碰不到它，只能靠类自己的方法去改。`constructor(user)` 是构造函数：`new Cart("Ada")` 造出一个新购物车，同时把 `"Ada"` 存进它的 `user` 属性（对象里的一项数据）。`add(item)` 把一件商品加进 `#items`，然后返回现在一共有几件。所以最后一行打印的是 `1 2`：加完 `"apple"` 是 1 件，加完 `"bread"` 是 2 件。

```rust
// Rust —— 数据放进结构体，方法放进 impl 块，构造函数变成 new()
struct Cart {
    user: String,
    items: Vec<String>,            // 私有：没写 `pub` 的字段，只能在它所在的模块里用
}

impl Cart {
    fn new(user: &str) -> Self {   // 构造函数：一个关联函数（第 5 章讲过）
        Cart { user: user.to_string(), items: Vec::new() }
    }

    fn add(&mut self, item: &str) -> usize {    // &mut self：这个方法要修改购物车
        self.items.push(item.to_string());
        self.items.len()
    }
}

fn main() {
    let mut cart = Cart::new("Ada");        // 写 `let mut`：购物车待会儿要被修改
    let first = cart.add("apple");
    let second = cart.add("bread");
    println!("{} {} {}", cart.user, first, second);   // Ada 1 2 —— 用户名，第一次加完是 1 件，第二次加完是 2 件
}
```

上面这段 Rust 代码做的事：先定义结构体 `Cart`，它有两个字段，`user` 和 `items`。`impl Cart { … }` 里放了两个函数。`new` 是构造函数：它接收一段借来的文字（`&str`），用 `to_string()` 做出一份 `String`，再配一个空的 `Vec`，拼成一个 `Cart` 交回来。`add` 是方法：它把商品加进 `items`，再返回 `items` 的长度。`main` 里造出购物车，调用两次 `add`，最后打印用户名和两次的返回值：`Ada 1 2`。

几处不同，值得你留意：

- `new Cart("Ada")` 变成了 `Cart::new("Ada")`。`new` 在 Rust 里不是关键字，只是大家给“造出一个值”的函数起的习惯名字。
- `this` 变成了 `self`。写 `&mut self`，方法才能修改购物车；写 `&self`，方法只能读。写错了编译器会拦下来，而 JavaScript 里没有这种检查。
- 变量要写 `let mut cart`，否则 `cart.add(…)` 编译不过：因为 `add` 要修改购物车，等于把它可变地借出去（第 7 章讲过）。
- 没写 `pub` 的字段是私有的：只能在它所在的模块里用。

### 继承变成 trait

> **📖 名词解释**
> - **抽象类（abstract class）**：只写了一部分、故意留几个方法空着的类。它自己不能直接 `new`，只能当父类，由子类把空着的方法补上。
> - **子类（subclass）**：用 `extends` 接在另一个类后面的那个类，比如 `class Rect extends Shape` 里的 `Rect`（矩形）。
> - **trait**：能力清单，上面列着“会做哪些事”。一个类型实现了某个 trait，就说明它会做清单上的事（第 10 章讲过）。
> - **默认方法（default method）**：trait 里自带函数体的方法。实现这个 trait 的类型不写也能直接用（第 10 章讲过）。
> - **trait 对象（`dyn Trait`）**：一个“只知道它会做清单上的事、不知道它具体是哪个类型”的值。

`extends` 有两种用处：一是在几个类之间共用代码，二是让一个函数能接收任何一个子类。trait 两样都办得到：它的默认方法就是共用的代码，`impl Trait` 就是“任何子类都行”的参数。

```ts
// TypeScript —— 抽象类里放着共用的代码；每个子类把剩下的部分补上
abstract class Shape {
  abstract area(): number;                  // 抽象方法：每个子类都必须自己把它写出来
  describe(): string { return `a shape of area ${this.area()}`; }   // 只写一次，所有子类都能用
}
class Rect extends Shape {
  constructor(public width: number, public height: number) { super(); }   // super() 先运行父类 Shape 的构造函数
  area() { return this.width * this.height; }
}
console.log(new Rect(3, 4).describe());     // a shape of area 12（一个面积是 12 的形状）
```

上面这段 TypeScript 代码做的事：`abstract class Shape`（形状）是一个抽象类。`abstract area()` 只声明“要有 `area` 这个方法”，没有函数体，所以每个子类都得自己把它写出来。`describe()` 写了一次，里面调用 `this.area()`，所有子类都直接拿去用。`class Rect extends Shape` 定义子类 `Rect`：构造函数里写 `public width: number`，这是 TypeScript 的简写，意思是“接收一个参数，同时把它存成同名属性”。`super()` 先运行父类的构造函数，TypeScript 规定这一句不能省。`area()` 返回宽乘高。最后 `new Rect(3, 4).describe()`：面积是 12，所以打印 `a shape of area 12`（一个面积是 12 的形状）。

```rust
// Rust —— 没有 `extends`：trait 里放着共用的代码，每个类型自己去实现它
trait Shape {
    fn area(&self) -> f64;                 // 没有函数体：每个实现 Shape 的类型都要自己写这个方法
    fn describe(&self) -> String {         // 一个默认方法，和上面的 describe() 一样只写一次
        format!("a shape of area {}", self.area())
    }
}

struct Rect {
    width: f64,
    height: f64,
}

impl Shape for Rect {
    fn area(&self) -> f64 {                // 把 trait 要求的那一项补上
        self.width * self.height
    }
}

fn main() {
    let rect = Rect { width: 3.0, height: 4.0 };
    println!("{}", rect.describe());       // a shape of area 12（一个面积是 12 的形状）
}
```

上面这段 Rust 代码做的事：`trait Shape` 是一张能力清单。`area` 没有函数体，谁想当 `Shape`，谁就得自己写；`describe` 有函数体，是默认方法。结构体 `Rect` 自己声明了 `width` 和 `height` 两个字段。`impl Shape for Rect` 把 `area` 补上。`main` 造一个 3 乘 4 的矩形，调用 `describe()`，打印的和 TypeScript 版一模一样：`a shape of area 12`。

对应关系，一条一条看：

- `abstract area()` 变成没有函数体的 trait 方法；`describe()` 变成**默认方法**（第 10 章讲过）；`class Rect extends Shape` 变成 `impl Shape for Rect`。
- 在 Rust 里，字段不会被继承：`Rect` 的两个字段是它自己声明的。所以当很多类型都需要同样的字段时，办法是把这些字段放进一个小结构体，再让每个类型都有一个“这个小结构体”的字段。这叫**组合**（composition）：不去继承，而是把东西装进来。
- 参数 `shape: Shape` 能接收任何子类，它变成 `shape: &impl Shape`。当具体是哪个类型要到运行时才能决定，或者一个列表里要装不同的形状时，改用 `Box<dyn Shape>`。

> **💡 生活比喻**
> 继承像“孩子直接拿来用父母的整套工具”：省事，但父母换了工具，孩子手里的也跟着变，而且自己没法挑。组合像“自己准备一个工具箱，需要什么就放进什么”：箱子里每件工具是独立的，想换就换。
>
> 对应到程序里：父母的整套工具是父类 `Shape` 和它的方法。Rust 里没有“继承一套工具”的写法：共用的代码放在 trait 的默认方法里，谁实现了这张能力清单，谁就能用。自己准备的工具箱，就是自己声明的结构体；把需要的东西（比如一个小结构体）作为字段装进去，这就是组合。

### 父类里有数据时：用组合，不用继承

> **📖 名词解释**（这一节的词）
> - **组合（composition）**：不去继承，而是把需要的东西（比如一个装着共用数据的小结构体）作为字段，装进自己的类型里。
> - **`Box<T>`**：一个信封，什么大小的东西都能装进去，拿着信封的人不用知道里面的东西有多大（第 10 章讲过）。
> - **`instanceof`**：JavaScript 里的一个问句：“这个东西是某个类造出来的吗？”答案是 `true` 或 `false`。

上面的 `Shape` 自己不存任何数据，一个 trait 就够用了。可是真实项目里的父类往往带着数据，比如每件商品都有名字和价格；子类也常常不止一种，会被混着放进同一个列表。这两件事到了 Rust 里怎么办？先看 JavaScript 的写法。

```js
// JavaScript —— 父类里存着共用的数据，子类各有自己的数据；一个数组里混着不同的子类
class Product {
  constructor(name, price) {
    this.name = name;                  // 共用的数据放在父类里：子类不用再写一遍
    this.price = price;
  }
  label() {                            // 共用的代码：所有子类直接拿来用
    return `${this.name} ($${this.price}), ${this.describe()}`;
  }
  describe() {                         // 父类不知道自己是什么：留给子类回答
    throw new Error("subclass must implement describe()");
  }
}
class Book extends Product {
  constructor(name, price, pages) {
    super(name, price);                // 先运行父类的构造函数，把 name 和 price 存好
    this.pages = pages;                // 书自己的数据
  }
  describe() { return `a book of ${this.pages} pages`; }
}
class Movie extends Product {
  constructor(name, price, minutes) {
    super(name, price);
    this.minutes = minutes;            // 电影自己的数据
  }
  describe() { return `a movie of ${this.minutes} minutes`; }
}
const cart = [new Book("Rust for beginners", 20, 300), new Movie("Ownership", 10, 120)];   // 两种不同的类混在一个数组里
for (const item of cart) console.log(item.label(), item instanceof Movie);
// Rust for beginners ($20), a book of 300 pages false
// Ownership ($10), a movie of 120 minutes true
```

上面这段 JavaScript 代码做的事：`class Product`（商品）是父类。构造函数 `constructor(name, price)` 收进两个值，存成 `this.name` 和 `this.price`：以后不管用哪个子类造对象，都自带这两项数据。`label()` 是共用的代码：它读出名字和价格，再调用 `this.describe()`。其中的 `${…}` 是模板字符串的“填空”，把花括号里的值填进去；`($${this.price})` 里，第一个 `$` 是普通的美元符号，后面才是填空。`describe()` 在父类里没有真正的答案，所以函数体只有一句 `throw new Error(…)`：抛出一个错误（异常），让程序停下来，提醒你“子类忘了写 `describe()`”。`class Book extends Product` 定义子类 `Book`：`super(name, price)` 先运行父类的构造函数，把共用的数据存好；`this.pages = pages` 存下书自己的数据。`Movie`（电影）也是这样，它自己的数据是片长，单位是分钟。`cart` 是一个数组，里面一件是书、一件是电影，两种不同的类混在一起。循环对每一项调用 `label()`，所以打印出那两行。行尾的 `false` 和 `true` 来自 `item instanceof Movie`：书不是 `Movie` 造的，电影才是。

```rust
// Rust —— 类拆成两半：数据是结构体，方法是 trait；共用的数据搬进一个小结构体
struct Info {                          // 原来父类构造函数存的两样数据，搬进这个小组
    name: String,
    price: u32,
}

trait Product {
    fn info(&self) -> &Info;           // trait 里存不下数据：只能要求“你会把你那一组 Info 交出来”
    fn describe(&self) -> String;      // 没有函数体：每个类型用自己的数据来回答

    fn label(&self) -> String {        // 共用的代码只写一次；它读不到字段，只能调用上面两个方法
        let info = self.info();        // 借来那一组数据
        format!("{} (${}), {}", info.name, info.price, self.describe())
    }
}

struct Book {
    info: Info,                        // 组合：不继承，而是把共用的数据装进来当一个字段
    pages: u32,                        // 书自己的数据
}

struct Movie {
    info: Info,
    minutes: u32,
}

impl Product for Book {
    fn info(&self) -> &Info { &self.info }       // 交出字段 info 的引用：只借出去，不交出所有权
    fn describe(&self) -> String { format!("a book of {} pages", self.pages) }
}

impl Product for Movie {
    fn info(&self) -> &Info { &self.info }
    fn describe(&self) -> String { format!("a movie of {} minutes", self.minutes) }
}

fn main() {
    let cart: Vec<Box<dyn Product>> = vec![    // 列表里混着两种类型：每一项装进 Box，只当“一件商品”看待
        Box::new(Book { info: Info { name: String::from("Rust for beginners"), price: 20 }, pages: 300 }),
        Box::new(Movie { info: Info { name: String::from("Ownership"), price: 10 }, minutes: 120 }),
    ];
    for item in &cart {
        println!("{}", item.label());           // Rust for beginners ($20), a book of 300 pages，然后 Ownership ($10), a movie of 120 minutes
    }
}
```

上面这段 Rust 代码做的事：JavaScript 的 `class Product` 在这里被拆成了两样。数据是结构体 `Info`，它只有 `name` 和 `price` 两个字段，正好是原来父类构造函数存的那两样。方法是 trait `Product`，上面有三项。`info()` 没有函数体，每个类型用它来交出自己存的那一组 `Info`；`describe()` 也没有函数体，每个类型用自己的数据来回答；`label()` 是默认方法，只写一次。`Book` 和 `Movie` 是两个普通的结构体：各有一个 `info` 字段，装着共用的数据；自己的数据 `pages`、`minutes` 照常放在自己的结构体里。两个 `impl Product for …` 块把清单上没有函数体的两项补上。`main` 里，`cart` 的类型是 `Vec<Box<dyn Product>>`：一个列表，每一项都装在 `Box` 里，只当“一件商品”看待，所以书和电影能放在一起。循环里逐个调用 `label()`，打印的和 JavaScript 版一模一样。

- **父类的字段搬到哪：组合。** JavaScript 的子类通过 `extends` 直接拿来用父类的字段；Rust 里没有这回事。办法是把共用的字段搬进一个小结构体（这里是 `Info`），再让每个类型都有一个这样的字段。这就是前面说的组合：“自己准备一个工具箱，需要什么就装进去”。
- **默认方法读不到字段。** `label()` 里不能写 `self.name`：`Product` 是一张能力清单，它不知道 `Book` 里面有哪些字段。所以清单上要多列一项 `info()`，让每个类型自己交出数据，`label()` 再通过 `self.info()` 去拿。多出来的这几行，就是不继承字段的代价。
- **没有 `super`。** JavaScript 的子类可以写 `super.describe()`，调用父类写好的版本；Rust 里没有这条通道（Rust 的 `super::` 是另一回事，指的是上一级模块，第 8 章讲过）。想让几个类型共用一段代码，就把它写成默认方法，或者一个普通的函数，谁需要谁去调用。
- **混装的列表用 `Box<dyn Trait>`。** 一个 `Vec` 只能装一种类型（第 10 章讲过），而 `Book` 和 `Movie` 是两种。`Box<dyn Product>` 读作“装在信封里的、某一件会做 `Product` 清单上的事的商品”，两种都能装。一个只收一种类型的函数，参数照样可以写 `&impl Product`，不必换成 `dyn`；要在一个地方混着装不同的类型，就得用 `Box<dyn Product>`。
- **`instanceof` 没有对应的写法。** 通过 `Box<dyn Product>`，你只能调用清单上的方法，没有办法问“你是书还是电影”。要是程序经常要按“是哪一种”分别处理，就别用 trait，改用枚举加 `match`（第 6 章讲过）。第 9 章把几个错误类改写成一个枚举，用的就是这个办法。

### 中间件变成套起来的函数

> **📖 名词解释**
> - **请求（request，简写 req）**：浏览器或别的程序发给服务器的一条消息，意思是“我要某个网址上的东西”。
> - **响应（response，简写 res）**：服务器发回去的内容。它开头带一个**状态码**（status code）：`200` 表示“成功”，`401` 表示“你没有带对身份证明”，`404` 表示“没找到”。
> - **路由（route）**：“哪个网址交给哪几个函数处理”的登记，比如 `/report` 这个网址。
> - **处理函数（handler）**：真正生成响应的那个函数。
> - **JSON**：一种用文字表示数据的通用格式。`{"revenue":42}` 的意思是“revenue（收入）是 42”。
> - **令牌（token）**：一串只有自己人知道的字符，作用像一张通行证。带着对的通行证，才让你看数据。
> - **箭头函数（arrow function）**：`(req, res, next) => { … }` 这种写法，就是省掉了 `function` 关键字的函数。

在 Express 里，中间件是一个 `(req, res, next)` 这样的函数，括号里的三个参数分别是请求（`req`）、响应（`res`）和一个函数 `next`。它可以修改请求，可以自己直接响应，也可以调用 `next()` 把请求交给下一个函数。一个路由就是一串这样的函数。同样的设计用普通的 Rust 也能写：处理函数是一个“从请求到响应”的函数，中间件是一个把处理函数包一层的函数。

> **💡 生活比喻**
> 办事大厅里，访客要先过门卫这一关。门卫查通行证：通行证不对，就在门口把人打发走，访客根本到不了窗口；通行证对，门卫一挥手“进去”，访客这才走到窗口，由办事员给出答复。大厅还可以设两道岗：第一道登记来访，第二道查通行证，都过了才到窗口。
>
> 对应到程序里：访客是请求（`Request`），他手里的通行证就是令牌（`token` 字段）；门卫是中间件 `require_token`，一挥手“进去”就是 `next()`；窗口里的办事员是处理函数 `report`。两道岗加一个窗口，排起来就是 `logger(require_token(report))`。

```js
// JavaScript —— Express 的中间件，夹在请求和处理函数之间（`app` 是一个 Express 应用）
const requireToken = (req, res, next) => {
  if (req.query.token !== "secret") {       // req.query.token：网址里 ?token=… 后面的值
    return res.status(401).json({ error: "missing token" });   // 在这里直接响应：不调用 next()
  }
  next();                                   // 把请求交给下一个处理函数
};
app.get("/report", requireToken, (req, res) => res.json({ revenue: 42 }));
```

上面这段 JavaScript 代码做的事：`requireToken`（“要求令牌”）是一个中间件。它看 `req.query.token`，也就是网址里 `?token=` 后面的值。这个值不等于 `"secret"`，它就调用 `res.status(401).json(…)`，直接回一份状态码为 401 的 JSON，写着 `missing token`（缺少令牌），后面的函数不用再跑了；等于 `"secret"`，它就调用 `next()` 放行。最后一行登记了一条路由：访问 `/report`（报告）时，先经过 `requireToken`，通过了才交给最后一个函数，由它回一份 `{"revenue":42}`。

```rust
// Rust —— 处理函数是一个“从请求到响应”的函数；中间件是一个把处理函数包一层的函数
struct Request {
    token: Option<String>,                 // 网址里 ?token=… 的值；没有就是 None
}

fn require_token(next: impl Fn(&Request) -> (u16, String)) -> impl Fn(&Request) -> (u16, String) {
    move |req| match req.token.as_deref() {          // as_deref：把 Option<String> 变成 Option<&str>
        Some("secret") => next(req),                 // 闭包要把 next 存下来带着走，所以要写 move
        _ => (401, String::from(r#"{"error":"missing token"}"#)),   // 在这里直接响应：不调用 next
    }
}

fn report(_: &Request) -> (u16, String) { (200, String::from(r#"{"revenue":42}"#)) }

fn main() {
    let app = require_token(report);         // 套好的一个处理函数：先检查，再出报告
    let ok = Request { token: Some(String::from("secret")) };
    let denied = Request { token: None };
    for request in [&ok, &denied] {
        let (status, body) = app(request);
        println!("{status} {body}");          // 200 {"revenue":42}，然后 401 {"error":"missing token"}
    }
}
```

上面这段 Rust 代码做的事：`Request` 结构体只有一个字段 `token`：有令牌就是 `Some(…)`，没有就是 `None`。`require_token` 是中间件：它接收里面那个处理函数 `next`，返回一个新函数（一个闭包）。新函数收到请求后看令牌：是 `"secret"` 就把请求原样交给 `next`，否则直接回 `(401, …)`。`report` 是真正的处理函数：它不看请求（所以参数写成 `_`），直接回 `(200, …)`。返回值是一个二元组：状态码和响应内容。`main` 里把两层套在一起得到 `app`，再造两个请求，一个带着对的令牌、一个不带，分别交给 `app`，于是先打印 `200 {"revenue":42}`，再打印 `401 {"error":"missing token"}`。

- 只有 `require_token` 没有自己先响应，请求才会走到 `report`，和 `app.get` 里排成一串的函数一样。
- 再加一个中间件，就是把同样的动作再做一次：`logger(require_token(report))`，`logger` 在最外面。
- 两个容易踩的坑。第一，这个闭包会被返回，要在函数结束以后继续存在，所以必须用 `move` 把 `next` 搬进闭包里（第 12 章讲过）。第二，`as_deref()` 把 `Option<String>` 变成 `Option<&str>`，这样才能直接和 `"secret"` 比较，而不用再复制一份字符串。

axum 把这种“包一层”的东西叫**层**（layer）：`Router::layer` 包住调用它之前加进路由器的每一条路由，`axum::middleware::from_fn` 把一个 `async fn` 变成一层。层来自 `tower` 这个 crate。

***

## JavaScript 到 Rust 的概念对照表

> **📖 名词解释**（这一节提到的几种 JavaScript 写法）
> - **依赖（dependency）**：一段代码要靠别人提供的东西，比如“现在几点”要靠一个时钟。
> - **构造函数注入**（constructor injection）：不在类里自己造依赖，而是造对象的时候从构造函数把依赖递进去。
> - **单例（singleton）**：整个程序里只有一个、大家共用的那个对象。**模块级**的意思是它写在文件的最外层，不属于任何函数。
> - **流式建造器**（fluent builder）：一行接一行地调用方法，一点点把一个对象搭出来。每个方法都返回“它自己”，所以能接着往下点。
> - **`EventEmitter`**：Node.js 里的一种“广播站”：别人先登记“发生了某件事就告诉我”，事情发生时它挨个通知。
> - **回调函数（callback）**：事先交给对方、让对方“到时候调用”的函数。
> - **通道（channel）**：快递传送带：一头送，一头收（第 13 章讲过）。
> - **`static`**：写在它后面的值，整个程序运行期间一直存在，而且只有一份。
> - **`OnceLock<T>`**：Rust 标准库里的一个“只能填一次”的格子。第一次往里放值，以后再问，它只会把已经放好的值给你。

**构造函数注入**（把依赖从构造函数递进去）在 Rust 里变成两样东西之一。一种是一个带约束的类型参数，比如 `struct Greeter<C: Clock>`，读作“`Greeter` 可以配任何一种会报时的类型 `C`”；另一种是一个 trait 对象 `Box<dyn Clock>`，具体是哪一种时钟，等到运行时再定（第 10 章讲过）。**模块级的单例**变成一个类型是 `OnceLock<T>` 的 `static`：它的 `get_or_init` 第一次被调用时把值填进去，而且每次调用都返回这个值的引用。**流式建造器**还是一个建造器结构体：它的每个方法都把建造器自己（`self`）整个拿走，改完再交回来（返回类型 `Self`），所以能一行接一行地接着调用。**`EventEmitter`** 在 Rust 里没有对应的写法：改用回调函数 `impl Fn(&Event)`，或者 `mpsc::channel`（第 13 章讲过）。

| JavaScript / TypeScript | Rust | 讲解的地方 |
|---|---|---|
| 带构造函数和方法的 `class` | `struct` + `impl` 块，加一个 `new()` 函数 | 本章，以及 [第 5 章 — 数据结构和集合](ch05-data-structures-and-collections.md) |
| `extends`、`interface`（接口） | 一个 `trait`，共用的代码写成默认方法 | 本章，以及 [第 10 章 — trait 和泛型](ch10-traits-and-generics.md) |
| 带数据的联合类型，比如可辨识联合（discriminated union） | 一个各个变体都带着数据的 `enum` | [第 6 章 — 枚举与模式匹配](ch06-enums-and-pattern-matching.md) |
| `Promise<T>`、`async`/`await` | 返回 `Result<T, E>` 的 `async fn`，还有 `.await` | [第 13.1 章 — 异步编程：Promise 与 Future](ch13-1-promises-vs-futures.md) |
| `JSON.parse`、`JSON.stringify` | `serde_json::from_str`、`serde_json::to_string` | [第 15.1 章 — JS 开发者必备的 crate](ch15-1-essential-crates-for-javascript-developers.md) |
| `fetch` | `reqwest` | [第 15.1 章 — JS 开发者必备的 crate](ch15-1-essential-crates-for-javascript-developers.md) |
| Express：路由和中间件 | axum：`Router`、处理函数、来自 `tower` 的层 | 本章，以及 [第 17 章 — 综合大项目：做一个短链接服务](ch17-capstone-project.md) |
| npm | cargo | [第 8.1 章 — 包管理：Cargo 和 npm](ch08-1-package-management-cargo-vs-npm.md) |

***

## 案例研究

### 案例 1：Express 的路由，改写成 axum 的处理函数

> **📖 名词解释**
> - **GET**：请求的一种，意思是“我要读这个东西”。
> - **路径参数（path parameter）**：网址里会变的那一段，比如 `/users/1` 和 `/users/99` 里的 `1` 和 `99`。
> - **路由器（router）**：管着“哪条路径交给哪个处理函数”的那张表。
> - **提取器（extractor）**：写在 axum 处理函数参数位置上的东西。每一项都说明“我要请求里的哪一样东西”，axum 会替你取出来。
> - **状态（state）**：交给路由器保管的一份数据；处理函数要用的时候，由路由器递进来。
> - **`Arc`**：几个人共用一件东西的写法，上面记着“现在有几人在用”（第 7.1 章讲过）。可以把它想成东西上的把手：谁要用，就各自拿一个把手；多一个把手，东西本身不会被复制。
> - **`Serialize`**：serde 这个 crate 里的一张能力清单：会做“把自己打包成文字或字节”这件事（序列化），比如打包成 JSON。

一条典型的“读数据”的路由：`GET /users/:id` 用 JSON 回一个用户；找不到，就回 404 和一条错误信息。

> **💡 生活比喻**
> 到窗口办事，有两种风格。Express 的处理函数像“递给你一整只档案袋（`req`），要什么自己翻，翻完把结果写进另一只袋子（`res`）”。axum 的处理函数像“在申请表上打勾：我要证件号，我要共享资料”，工作人员（axum）看一眼，提前把这几样递到你手上。你勾的东西不对，比如证件号那一栏不是数字，工作人员当场就拒收，你的窗口根本不开。
>
> 对应到程序里：申请表上打的勾就是提取器。`Path(id): Path<u32>` 是“我要路径里的 `id`”，`State(users)` 是“我要那份共享资料”；资料是 `with_state` 提前交进去的；“当场拒收”就是 axum 自己回的 400。

```js
// JavaScript —— 一个 Express 路由：要么回 JSON，要么回 404
import express from "express";
const users = new Map([[1, { id: 1, name: "Ada" }]]);
const app = express();
app.get("/users/:id", (req, res) => {
  const id = Number(req.params.id);          // 路径参数拿到手是字符串："1"，不是数字 1
  const user = users.get(id);
  if (!user) {
    return res.status(404).json({ error: `user ${id} not found` });
  }
  res.json(user);                            // 把这个对象作为 JSON 发出去，状态码是 200
});
app.listen(3000);
```

上面这段 JavaScript 代码做的事：`users` 是一张字典（`Map`）：编号 1 对应一个用户对象 `{ id: 1, name: "Ada" }`。`app.get("/users/:id", …)` 登记路由，`:id` 表示“这一段写什么都可以”。处理函数里，先从 `req.params.id` 取出这一段：拿到的是字符串 `"1"`，所以用 `Number(…)` 转成数字；再用这个数字去字典里找用户。找不到（`users.get` 返回 `undefined`），就回 404 和一条错误 JSON；找得到，就用 `res.json(user)` 把这个用户对象作为 JSON 发回去。最后一行 `app.listen(3000)` 让服务器守在 3000 号端口上，开始等请求。

```rust
// Rust —— 用 axum 写的同一条路由（用到的 crate：axum、tokio、serde、serde_json）：一个路由器、一个处理函数、一份数据
use axum::{extract::{Path, State}, http::StatusCode, response::Json, routing::get, Router};
use serde::Serialize;
use std::{collections::HashMap, sync::Arc};

#[derive(Clone, Serialize)]
struct User {
    id: u32,
    name: String,
}

async fn get_user(
    Path(id): Path<u32>,                               // 相当于 req.params.id，而且已经是数字
    State(users): State<Arc<HashMap<u32, User>>>,      // 那份数据，由路由器递进来
) -> Result<Json<User>, (StatusCode, Json<serde_json::Value>)> {
    match users.get(&id) {
        Some(user) => Ok(Json(user.clone())),          // 相当于 res.json(user)；Json 拥有它要发出去的数据
        None => Err((StatusCode::NOT_FOUND, Json(serde_json::json!({ "error": format!("user {id} not found") })))),
    }
}

#[tokio::main]
async fn main() {
    let ada = User { id: 1, name: String::from("Ada") };
    let router = Router::new()
        .route("/users/{id}", get(get_user))           // axum 0.8 把路径参数写成 {id}
        .with_state(Arc::new(HashMap::from([(1, ada)])));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("listening on http://127.0.0.1:3000");
    axum::serve(listener, router).await.unwrap();
}
```

上面这段 Rust 代码做的事：`User` 是结构体，`#[derive(Clone, Serialize)]` 让它能被复制、能被打包成 JSON。`get_user` 是处理函数：参数里的 `Path(id): Path<u32>` 取出路径里的 `id`，`State(users)` 取出那张字典（一个 `HashMap`）。它返回一个 `Result`：找到了，是 `Ok(Json(…))`，把用户打包成 JSON；没找到，是 `Err(…)`，里面是状态码 404（`StatusCode::NOT_FOUND`）和一段 JSON，`serde_json::json!` 这个宏负责拼出这段 JSON。`main` 里造出一个路由器（`Router`），登记一条路由 `/users/{id}`，再用 `with_state` 把字典交给它。然后打开 3000 号端口，`axum::serve` 开始不停地响应请求。

- **路由**：`app.get("/users/:id", …)` 变成 `Router::new().route("/users/{id}", get(get_user))`。一条路由一行，`get`、`post`、`delete` 说明这是哪一种请求。
- **处理函数**：Express 的处理函数收到 `req` 和 `res`，要什么自己从中取；axum 的处理函数把要用的东西声明成**提取器**。`Path(id): Path<u32>` 就是路径里的 `{id}` 那一段，而且已经解析成了数字。请求 `/users/abc` 会得到 400，处理函数根本不会运行；Express 不做这种检查，上面那个路由对 `/users/abc` 回的是 404，内容是 `user NaN not found`。`req.query` 对应的是 `Query<T>`。`State(users)` 是交给 `with_state` 的那个值的一份副本：它是一个 `Arc`，所以复制的是一个把手，不是整张字典。像 `get_user` 这样直接写在文件最外层的函数，够不着 `main` 里的局部变量，所以数据要装在状态里递进来。
- **响应**：`res.json(user)` 变成 `Ok(Json(user.clone()))`；`res.status(404).json({…})` 变成一个 `Err`，里面装着状态码和 JSON。`/users/1` 回 `{"id":1,"name":"Ada"}`；`/users/99` 回 404，内容是 `{"error":"user 99 not found"}`。`app.listen(3000)` 变成两步：`TcpListener::bind` 打开端口，`axum::serve` 响应请求，直到你按 Ctrl+C 停掉它。这两个都是 `async`，所以 `main` 头上要写 `#[tokio::main]`（第 13.1 章讲过）。

想自己试一遍：新建一个项目，用 `cargo add`（第 8.1 章讲过）把注释里列出的 crate 加进去：`cargo add axum`、`cargo add serde`、`cargo add serde_json`，tokio 要带上 `full` 这组特性，写成 `cargo add tokio --features full`（不带特性，`#[tokio::main]` 用不了）。把代码存成 `src/main.rs`，运行 `cargo run`。看到 `listening on http://127.0.0.1:3000` 以后，在浏览器里打开 http://127.0.0.1:3000/users/1，就能看到 `{"id":1,"name":"Ada"}`。服务器会一直运行，直到你在运行它的那个终端窗口里按 Ctrl+C；不停掉它，3000 号端口就一直被它占着。这一章后面用到 axum 的例子，都放在这样的项目里运行；axum 和 serde 的更多用法，第 15.1 章会接着细讲。

### 查询参数：从 `req.query` 到 `Query<T>`

> **📖 名词解释**（这一节的词）
> - **查询参数（query parameter）**：网址里问号后面的那一部分。一项写成 `名字=值`，几项之间用 `&` 隔开，比如 `/search?q=safe&limit=1` 里的 `q=safe` 和 `limit=1`。
> - **`Deserialize`**：serde 这个 crate 里的一张能力清单：会做“把文字或字节拆包、还原成自己”这件事（反序列化），比如从网址里的 `q=safe` 还原出字段 `q`。第 1 章用它拆开过 JSON。它和案例 1 的 `Serialize` 正好相反。
> - **`oneshot`**：tower 提供的一个方法，名字的意思是“只做一次”：把一条请求直接交给路由器，拿回响应。不开端口，也不走网络。

案例 1 用的是路径里会变的那一段，`/users/1` 里的 `1`。网址里还有一个常放数据的地方：问号后面。比如 `/search?q=safe&limit=1` 的意思是“搜 `safe`，只留 1 条”。Express 把这一部分放进 `req.query`；axum 用一个提取器 `Query<T>` 来接。这个例子还会用到一个叫 `oneshot` 的小工具，让你不用开端口就能试一条路由。先看 Express 的写法。

```js
// JavaScript —— Express 的查询参数（`app` 是一个 Express 应用）
const notes = ["rust is fast", "rust is safe", "javascript is flexible"];
app.get("/search", (req, res) => {
  const q = (req.query.q ?? "").toLowerCase();      // 拿到的是文字而不是数字；没写 q 就是 undefined，?? 把它换成空字符串
  const limit = Number(req.query.limit ?? 10);      // 要自己转成数字，默认值 10 也要自己给
  const hits = notes.filter((note) => note.includes(q)).slice(0, limit);
  res.json({ q, limit, hits });                     // { q, limit, hits } 是 { q: q, limit: limit, hits: hits } 的简写
});
// GET /search?q=safe&limit=1  →  {"q":"safe","limit":1,"hits":["rust is safe"]}
// GET /search?q=safe           →  {"q":"safe","limit":10,"hits":["rust is safe"]}
// GET /search?limit=abc        →  {"q":"","limit":null,"hits":[]}   "abc" 转不成数字，没有任何提醒
```

上面这段 JavaScript 代码做的事：`notes` 是一个数组，里面是三条便条。`app.get("/search", …)` 登记一条路由，处理搜索。`req.query` 是一个对象，问号后面的每一项都是它的一项：网址是 `/search?q=safe` 时，`req.query.q` 就是文字 `"safe"`。第一行取出 `q`。`??` 只替换 `null` 和 `undefined`（都是“这里没有值”），所以没写 `q` 时它把结果换成空字符串；接着用 `toLowerCase()` 把文字变成小写。第二行取出 `limit`，用 `Number(…)` 把文字变成数字，没写就按 10 算。`filter(…)` 留下含有 `q` 的便条，`slice(0, limit)` 只留前 `limit` 条。最后一行把三项数据作为 JSON 发回去。再看第三条请求的结果：`"abc"` 转不成数字，`limit` 成了 `NaN`（“不是数字”），写进 JSON 时变成 `null`，`hits` 也是空的。服务器照样回答“成功”（状态码 200），没有任何提醒。

```rust
// Rust —— 查询参数声明成一个结构体，axum 替你取出来、转成数字、做检查（用到的 crate：axum、tokio、serde、tower）
use axum::{body::{to_bytes, Body}, extract::Query, http::Request, response::Json, routing::get, Router};
use serde::{Deserialize, Serialize};
use tower::ServiceExt;                 // 把 oneshot 引进来

const NOTES: [&str; 3] = ["rust is fast", "rust is safe", "javascript is flexible"];

#[derive(Deserialize)]                 // 有了它，axum 才能把网址里的文字还原成 SearchQuery
struct SearchQuery {
    q: String,                         // 必须有：网址里没写 q，axum 直接回 400
    limit: Option<u32>,                // 可选：网址里没写 limit，就是 None
}

#[derive(Serialize)]                   // 有了它，SearchResults 才能被打包成 JSON 发出去
struct SearchResults {
    q: String,
    limit: u32,
    hits: Vec<String>,
}

async fn search(Query(query): Query<SearchQuery>) -> Json<SearchResults> {
    let limit = query.limit.unwrap_or(10);              // 相当于 req.query.limit ?? 10
    let q = query.q.to_lowercase();                     // 相当于 q.toLowerCase()
    let hits = NOTES.iter()
        .filter(|note| note.to_lowercase().contains(&q))    // 相当于 notes.filter(…)
        .take(limit as usize)                           // 相当于 .slice(0, limit)：只留前 limit 条
        .map(|note| note.to_string())
        .collect();
    Json(SearchResults { q, limit, hits })
}

#[tokio::main]
async fn main() {
    let router = Router::new().route("/search", get(search));
    for uri in ["/search?q=safe&limit=1", "/search?q=safe", "/search?limit=abc", "/search"] {
        let request = Request::builder().uri(uri).body(Body::empty()).unwrap();   // 造一条请求：只有网址，不带正文
        let response = router.clone().oneshot(request).await.unwrap();            // 直接交给路由器，不开端口
        let status = response.status().as_u16();                                  // 状态码，比如 200
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();     // 取出响应的正文
        println!("{uri} -> {status} {}", String::from_utf8_lossy(&body));
    }
    // /search?q=safe&limit=1 -> 200 {"q":"safe","limit":1,"hits":["rust is safe"]}
    // /search?q=safe -> 200 {"q":"safe","limit":10,"hits":["rust is safe"]}
    // /search?limit=abc -> 400 Failed to deserialize query string: limit: invalid digit found in string
    // /search -> 400 Failed to deserialize query string: missing field `q`
}
```

上面这段 Rust 代码做的事：`SearchQuery` 是一个小结构体，`#[derive(Deserialize)]` 让它能从网址里的文字还原出来。处理函数 `search` 只有一个参数：`Query(query): Query<SearchQuery>`。axum 看着这个类型，从问号后面取出每一项，按字段名对号入座，能转成数字的转成数字；全都对上了，才调用 `search`，把填好的 `SearchQuery` 递给它。函数体和 Express 版一一对应：`unwrap_or(10)` 是“没写就是 10”，`to_lowercase()`、`filter(…)`、`take(…)` 各干各的活，最后把结果装进 `Json(…)` 交回去，这就是 `res.json(…)`。`main` 没有打开端口：`Request::builder().uri(…)` 造出一条请求，`oneshot` 把它直接交给路由器，拿回响应，再把状态码和正文打印出来。四条请求的结果，写在代码末尾的注释里。

- **对不上就不放行。** `q: String` 的意思是“`q` 必须有”；`limit: Option<u32>` 的意思是“`limit` 可有可无，有就必须是整数”。最后两条请求都违反了声明，所以 axum 直接回 400，处理函数根本没有运行，正文里还写明了原因（原文在代码末尾的注释里）：一条是 `limit` 里有转不成整数的文字，另一条是少了 `q`。Express 版对这两条请求都回 200，什么也没说。要是你也想允许不写 `q`，就把字段声明成 `q: Option<String>`，再自己给默认值。
- **`??` 对应 `unwrap_or`。** 两边都是“没有就用默认值”。不同的是，Rust 这边不存在“有了、却不是数字”的 `limit`：那种请求在进函数之前就被拦下了。Express 的 `req.query` 里放的是文字，不会自动变成数字；转数字、给默认值、检查有没有出错，都得你自己写。
- **不开端口也能试。** 案例 1 的服务器要一直运行，再从浏览器去访问。`oneshot` 把试一条路由变得像调用一个函数：造一条请求，交过去，看响应。`oneshot` 由 `tower` 这个 crate 提供，所以项目里要先 `cargo add tower`，否则编译器在 `use tower::ServiceExt;` 这一行找不到 `tower`。`Body::empty()` 表示这条请求不带正文；`to_bytes(…)` 把响应的正文读出来。`oneshot` 会把路由器拿走（移动），所以每一轮先 `router.clone()` 复制一份再交出去，原来的 `router` 留给下一轮用。第 17 章会用这个办法给服务器写测试。

最后说明一下版本。这一章里 Express 的表现是在 Express 4 上试出来的，书里的这几条请求换成 Express 5，结果相同。不过 Express 5 改过查询参数的解析规则，比如 `?a[b]=c` 这种带方括号的写法，两个版本读出来的就不一样。你的结果和书上对不上时，先看看自己装的是哪个版本。

### 案例 2：用 commander 写的工具，改用 clap

> **📖 名词解释**
> - **子命令（subcommand）**：命令行工具里跟在工具名后面的那个词，它决定这次要做什么。比如 `celsius`（转成摄氏度）和 `fahrenheit`（转成华氏度）。
> - **变体（variant）**：枚举里的一种情况。`Command` 这个枚举有两个变体：`Celsius` 和 `Fahrenheit`。
> - **派生宏（derive macro）**：在类型前面写 `#[derive(…)]`，编译器就替你写出一段代码（第 12.1 章讲过）。第 10 章的 `#[derive(Debug, Clone, PartialEq)]` 是同一个机制。

一个小工具，用来换算温度：`convert celsius 212` 打印 `100`。用 commander 的时候，每个子命令都是对 `program` 的一次调用，配一个函数；用 clap 的时候，子命令是一个枚举的各个变体。

```js
// JavaScript —— 用 commander 写的换算工具：一个子命令对应一次调用
import { Command } from "commander";
const program = new Command();
program.command("celsius <f>").action((f) => console.log(((Number(f) - 32) * 5) / 9));
program.command("fahrenheit <c>").action((c) => console.log((Number(c) * 9) / 5 + 32));
program.parse();
```

上面这段 JavaScript 代码做的事：`new Command()` 造出一个叫 `program` 的命令行程序对象。`program.command("celsius <f>")` 登记一个子命令 `celsius`；尖括号里的 `<f>` 表示“后面必须跟一个值”。`.action(…)` 给出这个子命令要做的事：`(f) => console.log(…)` 是一个箭头函数，收到的 `f` 是字符串 `"212"`，先用 `Number(f)` 转成数字，再按“华氏度减 32，乘 5，除以 9”算出摄氏度，打印出来。第二个 `program.command(…)` 是同样的套路，反过来把摄氏度算成华氏度。最后 `program.parse()` 让程序去读真正的命令行参数（`process.argv`），认出是哪个子命令，再调用对应的函数。

```rust
// Rust —— 用 clap 写的同一个工具：一个结构体描述整个程序，一个枚举描述它的子命令
use clap::{Parser, Subcommand};

#[derive(Parser)]
struct Args {
    #[command(subcommand)]               // 必须选一个子命令
    command: Command,
}

#[derive(Subcommand)]                    // 每个变体就是一个子命令
enum Command {
    Celsius { fahrenheit: f64 },         // 对应命令 celsius <FAHRENHEIT>
    Fahrenheit { celsius: f64 },         // 对应命令 fahrenheit <CELSIUS>
}

fn main() {
    let result = match Args::parse().command {        // Args::parse() 读取命令行
        Command::Celsius { fahrenheit } => (fahrenheit - 32.0) * 5.0 / 9.0,
        Command::Fahrenheit { celsius } => celsius * 9.0 / 5.0 + 32.0,
    };
    println!("{result}");
}
```

上面这段 Rust 代码做的事：`Args` 是一个结构体，`#[derive(Parser)]` 让 clap 知道“它描述整个程序的参数”。它只有一个字段 `command`，上面标着 `#[command(subcommand)]`，意思是“这里装的是一个子命令”。`Command` 是一个枚举，`#[derive(Subcommand)]` 让每个变体各成为一个子命令：`Celsius { fahrenheit: f64 }` 对应子命令 `celsius`，带一个必须是数字的值；`Fahrenheit { celsius: f64 }` 同理。`main` 里，`Args::parse()` 读取命令行并填好 `Args`，`match` 看是哪个变体，算出结果再打印。

想运行它：新建一个项目，`cargo add clap --features derive`（第 2 章讲过），把代码存成 `src/main.rs`，再运行 `cargo run -- celsius 212`。`--` 后面的词是交给程序自己的参数（第 2 章讲过），所以这次会打印 `100`。不带参数直接 `cargo run`，clap 会打印一段用法提示，然后结束。

- commander 是一个调用接一个调用地串出来的：`program.command("celsius <f>")`。clap 则从类型里推出同样的信息：`#[derive(Parser)]` 描述整个程序，`#[command(subcommand)]` 标出“这个字段装的是子命令”，`#[derive(Subcommand)]` 让枚举的每个变体各成为一个子命令。
- commander 递给你的是字符串 `"212"`，把它转成数字是你自己的活，得靠 `Number(f)`。所以 `convert celsius abc` 不会报错，照样打印 `NaN`（“不是数字”）。clap 这边，字段类型写成 `f64`，clap 就替你把文字变成数字；遇到 `abc`，它直接拒绝，打印自己的报错：`error: invalid value 'abc' for '<FAHRENHEIT>': invalid float literal`。
- `program.parse()` 读 `process.argv`；`Args::parse()` 读命令行。参数不对的时候（比如少了一个必须有的值），两者都打印一条错误信息，然后结束程序；两者也都支持用 `--help` 打印帮助文字。

### 案例 3：逐个像素处理的图片循环

> **📖 名词解释**
> - **画布（canvas）**：网页上一块可以用代码在上面画图的区域。
> - **像素（pixel）**：图片上的一个小方格。一张图片就是很多像素排成一行一行。
> - **`ImageData`**：浏览器交出来的“一整张图的像素”。
> - **字节（byte）**：电脑里的一种小格子，这里每个格子能存 0 到 255 的整数。
> - **`Uint8ClampedArray`**：JavaScript 里专门装字节的数组。每个格子只能放 0 到 255 的整数；放进去的数超出范围，会被“夹”回范围里；带小数的，会被四舍五入。
> - **灰度（grayscale）**：只有深浅、没有颜色。做法是把红、绿、蓝三个值换成它们的平均值。
> - **溢出（overflow）**：一个数超出了它的类型能装下的范围，比如两个 `u8` 相加超过了 255。
> - **调试构建（debug build）**：`cargo run` 默认做出来的程序版本。它带着额外的检查，发现整数溢出就让程序停下来（panic）。

最后一个程序不涉及框架，它的核心是一个循环。浏览器里的画布把它的像素交给你：一个 `ImageData`，它的 `data` 是一个 `Uint8ClampedArray`，每个像素占四个字节：红、绿、蓝，还有透明度（alpha）。

> **💡 生活比喻**
> 把这一长条字节想成电影院的座位：一排接一排，每个座位固定占四个小格子（红、绿、蓝、透明度）。要找“第 `y` 排第 `x` 座”的格子，得先数过前面 `y` 整排，再数过这一排前面的 `x` 个座位，最后乘以 4，因为每个座位有四个格子。
>
> 对应到程序里：影厅是 `pixels`（或者 `data`）这一长条字节；排号是 `y`，座号是 `x`；一个像素的序号是 `y * width + x`，乘 4 以后就是它的红色字节的下标 `i`。

```js
// JavaScript —— 对画布（一个 ImageData）的像素逐个处理的循环：每个像素四个字节
function grayscale(image) {
  const data = image.data;                  // 排列顺序是 r, g, b, a, r, g, b, a, …，一行接一行
  for (let y = 0; y < image.height; y++) {
    for (let x = 0; x < image.width; x++) {
      const i = (y * image.width + x) * 4;  // 像素 (x, y) 的“红色字节”的下标
      const average = (data[i] + data[i + 1] + data[i + 2]) / 3;
      data[i] = data[i + 1] = data[i + 2] = average;   // 下标 i + 3 的透明度字节不动
    }
  }
}
```

上面这段 JavaScript 代码做的事：函数 `grayscale(image)` 收一张图。两层 `for` 循环一行一行（`y` 是行号）、一列一列（`x` 是列号）地走过每个像素。像素像一条长队一样挨个存着，所以像素 `(x, y)` 的红色字节在下标 `(y * image.width + x) * 4`。接着把它的红、绿、蓝三个字节加起来除以 3，得到平均值 `average`，再把三个字节都改成这个值：红绿蓝一样，看上去就是灰色。第四个字节是透明度，不动。

```rust
// Rust —— 同一个循环，跑在一长条字节上：每个像素四个字节，一行接一行
fn grayscale(pixels: &mut [u8], width: usize, height: usize) {   // &mut：原地修改，什么都不复制
    for y in 0..height {
        for x in 0..width {
            let i = (y * width + x) * 4;                    // 像素 (x, y) 的“红色字节”的下标
            let red = u16::from(pixels[i]);                 // 先加宽成 u16：三个 u8 加起来可能超过 255
            let green = u16::from(pixels[i + 1]);
            let blue = u16::from(pixels[i + 2]);
            let average = ((red + green + blue) / 3) as u8;
            pixels[i] = average;
            pixels[i + 1] = average;
            pixels[i + 2] = average;                        // 下标 i + 3 的透明度字节不动
        }
    }
}

fn main() {
    let mut pixels = vec![255, 0, 0, 255, 0, 200, 100, 255];   // 两个像素：一个纯红，一个绿蓝混合
    grayscale(&mut pixels, 2, 1);
    println!("{:?}", pixels);               // [85, 85, 85, 255, 100, 100, 100, 255]
}
```

上面这段 Rust 代码做的事：`grayscale` 收三样东西：`pixels`，一长条可以修改的字节（`&mut [u8]`）；还有宽和高。循环和下标的算法和 JavaScript 版一模一样。不同的是：每个字节先用 `u16::from` 加宽成更大的数，三个数加起来除以 3，再用 `as u8` 变回一个字节。`main` 里准备了两个像素：`255, 0, 0, 255` 是纯红（不透明），平均值是 85；`0, 200, 100, 255` 是绿和蓝的混合，平均值是 100。所以打印 `[85, 85, 85, 255, 100, 100, 100, 255]`。

- 两种语言里下标的算法一模一样：`(y * width + x) * 4` 找到像素 `(x, y)` 的红色字节，因为像素是一行接一行存的，每个占四个字节。
- `data[i] + data[i + 1] + data[i + 2]` 加的是 JavaScript 的数字，三个 255 相加也不在话下。在 Rust 里这些字节是 `u8`，最大只能装到 255：如果直接按 `u8` 相加，三个数加起来一旦超过 255 就溢出，调试构建里程序会当场停下（panic）（第 3 章讲过）。所以先用 `u16::from` 把每个字节加宽，算完再用 `as u8` 变回一个字节。JavaScript 做的是小数除法，所以 `average` 可能带小数；存进 `Uint8ClampedArray` 时它会被四舍五入，正好卡在两个整数中间的，取偶数那一个。Rust 对整数用 `/`，直接把小数部分砍掉。比如红、绿、蓝加起来是 254，平均值约是 84.67：JavaScript 存进去的是 85，Rust 得到的是 84。
- 每个 `pixels[i]` 在运行时都会检查下标，下标不对就会 panic（第 5 章讲过）；这个循环算不出错的下标。用不到 `x` 和 `y` 的时候，可以把两层循环去掉：`pixels.chunks_exact_mut(4)` 每次借出四个字节，也就是一个像素。这样连下标都没有了，也就没有下标可以算错。别想当然地认为会变快：用 `cargo run --release` 在你自己的图片上量一量。要让这样的循环在网页里运行，可以把它编译成 WebAssembly，再从 JavaScript 里调用它（第 14 章讲过）。

### 常见错误

把 JavaScript 的习惯带进 Rust，最容易在下面两处出错。

**错误一：写了 `area`，却没说它是替 `Shape` 写的。**

```rust,ignore
// Rust —— ❌ 想调用 trait 上的 describe()，area 却写在一个和 Shape 没关系的块里
trait Shape {
    fn area(&self) -> f64;
    fn describe(&self) -> String {
        format!("a shape of area {}", self.area())
    }
}

struct Triangle {
    base: f64,
    height: f64,
}

impl Triangle {                        // 这里写的是 impl Triangle，不是 impl Shape for Triangle
    fn area(&self) -> f64 {
        self.base * self.height / 2.0
    }
}

fn main() {
    let triangle = Triangle { base: 6.0, height: 4.0 };
    println!("{}", triangle.describe());
}
```

```text
error[E0599]: no method named `describe` found for struct `Triangle` in the current scope
  --> src/main.rs:22:29
   |
 9 | struct Triangle {
   | --------------- method `describe` not found for this struct
...
22 |     println!("{}", triangle.describe());
   |                             ^^^^^^^^ method not found in `Triangle`
   |
   = help: items from traits can only be used if the trait is implemented and in scope
note: `Shape` defines an item `describe`, perhaps you need to implement it
  --> src/main.rs:2:1
   |
 2 | trait Shape {
   | ^^^^^^^^^^^
```

不用读完整段话，只看两处。第一处是中间那行 `^^^^^^^^`：它在第 22 行那句 `println!` 的下面，正对着 `triangle.describe()` 里的 `describe`，说在 `Triangle` 上找不到这个方法（上面的 `--> src/main.rs:22:29` 说的就是第 22 行第 29 列）。最后那条 `note` 连补救的办法都告诉你了：`Shape` 里有一项 `describe`，也许你需要为这个类型实现 `Shape`。原因就在 `impl Triangle { … }` 这个标题上：它只是把 `area` 挂在了 `Triangle` 自己身上，和 `Shape` 这张清单没有关系。“替清单补上一项”的动作，只能发生在 `impl Shape for Triangle { … }` 里。

```rust
// Rust —— ✅ 把 area 搬进 impl Shape for Triangle：describe 跟着一起来了
trait Shape {
    fn area(&self) -> f64;
    fn describe(&self) -> String {
        format!("a shape of area {}", self.area())
    }
}

struct Triangle {
    base: f64,
    height: f64,
}

impl Shape for Triangle {              // 这一行是在说：Triangle 会做 Shape 清单上的事
    fn area(&self) -> f64 {
        self.base * self.height / 2.0
    }
}

fn main() {
    let triangle = Triangle { base: 6.0, height: 4.0 };
    println!("{}", triangle.describe());    // a shape of area 12
}
```

`area` 的代码一个字没改，只是搬了个家：从 `impl Triangle` 搬进 `impl Shape for Triangle`。在 JavaScript 里，方法写在这个类的花括号里面，就属于这个类。在 Rust 里，一个方法是类型自己的（`impl Triangle`），还是写在某张能力清单上的（`impl Shape for Triangle`），全看它所在的 `impl` 块的标题怎么写；清单上的默认方法，只对实现了这张清单的类型开放。

**错误二：照着 Express 的习惯，把路径写成 `/users/:id`。**

这一个编译器帮不上忙：程序能编译，一运行到那一行就崩溃（panic）。

```rust,ignore
// Rust —— ❌ 照着 Express 的习惯，把路径写成了 /users/:id
use axum::{routing::get, Router};

async fn get_user() -> &'static str {
    "Ada"
}

#[tokio::main]
async fn main() {
    let router: Router = Router::new().route("/users/:id", get(get_user));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("listening on http://127.0.0.1:3000");
    axum::serve(listener, router).await.unwrap();
}
```

```text
thread 'main' panicked at src/main.rs:10:40:
Path segments must not start with `:`. For capture groups, use `{capture}`. If you meant to literally match a segment starting with a colon, call `without_v07_checks` on the router.
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

你的输出可能有两处和这里不同，都不用管：`'main'` 后面多一个括号里的数字（每次运行都不一样）；Windows 上路径里的斜杠是反的，写成 `src\main.rs`。只看第二行，`Path segments must not start with` 后面跟着一个冒号：意思是“路径里的一段不能以冒号开头”。同一行后面的 `use {capture}` 是提示：想标记“这一段会变”，用花括号。Express 用 `:id`，axum 0.8 改成了 `{id}`。路径是一段文字，要到程序运行、登记路由的那一刻才被检查，所以编译器拦不住它，`listening on …` 那一行也就永远打印不出来。把冒号换成花括号：

```rust
// Rust —— ✅ axum 0.8 里，会变的那一段写成 {id}；用 oneshot 发一条请求试一试
use axum::{body::{to_bytes, Body}, extract::Path, http::Request, routing::get, Router};
use tower::ServiceExt;

async fn get_user(Path(id): Path<u32>) -> String {
    format!("user {id}")
}

#[tokio::main]
async fn main() {
    let router: Router = Router::new().route("/users/{id}", get(get_user));
    let request = Request::builder().uri("/users/1").body(Body::empty()).unwrap();
    let response = router.oneshot(request).await.unwrap();
    let status = response.status().as_u16();                                // 先记下状态码
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();    // 再取出正文：response 在这里被用掉
    println!("{status} {}", String::from_utf8_lossy(&body));                // 200 user 1
}
```

这条路由登记成功，`/users/1` 走到了处理函数，交回 `200` 和 `user 1`。为了马上看到结果，这里的 `main` 用 `oneshot` 发了一条请求，没有去打开端口。记住这条对照：Express 的 `/users/:id`，在 axum 0.8 里写成 `/users/{id}`。

### 深入一点：一串中间件，是怎样一层层套上去的

前面的 `require_token(report)` 只套了一层。真要挂的中间件多起来，或者“挂哪几个、按什么顺序”要到运行的时候才知道（比如看设置里有没有打开日志），就不能再手工一层层地写。办法是先把中间件放进一个列表，再让程序自己去套。Express 里就是把这个列表直接写在路由上。

> **💡 生活比喻**
> 冬天出门要穿三层：衬衫、毛衣、外套。穿的时候只能从里往外：先穿衬衫，再套毛衣，最后才是外套。可你写在纸上的清单，是按“别人看到的顺序”排的：外套、毛衣、衬衫。照着清单穿，就得把它倒过来。
>
> 对应到程序里：衬衫是处理函数 `report`，毛衣是 `require_token`，外套是 `logger`（一个先记一笔、再放行的中间件）。清单就是列表，写的顺序等于请求经过的顺序：请求先碰到外套 `logger`，最后才到衬衫 `report`。程序替你“穿衣服”的时候，要从紧挨着衬衫的毛衣开始，一层一层往外套，也就是把列表倒过来走。

```js
// JavaScript —— Express：一条路由上挂一串中间件，按写的顺序一个接一个（`app` 是一个 Express 应用，`requireToken` 是前面那个中间件）
const logger = (req, res, next) => {
  console.log(`${req.method} ${req.path}`);       // 记一笔：这是什么请求（GET）、要的是哪个路径
  next();                                         // 然后放行
};
app.get("/report", logger, requireToken, (req, res) => res.json({ revenue: 42 }));
// GET /report?token=secret  →  先打印 GET /report，再回 {"revenue":42}
// GET /report               →  先打印 GET /report，再回 401（最后那个函数没有运行）
```

上面这段 JavaScript 代码做的事：`logger` 是一个新的中间件，它打印 `req.method`（请求的种类，这里是 `GET`）和 `req.path`（要的是哪个路径），然后调用 `next()` 放行。`app.get(…)` 那一行里，路径后面跟着三个函数：`logger`、前面写过的 `requireToken`，和一个生成响应的函数。请求按这个顺序一个一个经过它们。所以带着正确令牌的请求，先被记上一笔，再拿到 `{"revenue":42}`；不带令牌的请求同样先被记上一笔，然后被 `requireToken` 拒绝，最后那个函数根本不会运行。

```rust
// Rust —— 中间件装进一个列表，再从后往前一层层套到处理函数上
struct Request {
    token: Option<String>,
    path: String,
}

type Handler = Box<dyn Fn(&Request) -> (u16, String)>;      // 处理函数：从请求到响应
type Middleware = Box<dyn Fn(Handler) -> Handler>;          // 中间件：把一个处理函数包成新的处理函数

fn logger(next: Handler) -> Handler {
    Box::new(move |req| {
        println!("{} came in", req.path);                  // 先记一笔
        next(req)                                          // 再放行，相当于 next()
    })
}

fn require_token(next: Handler) -> Handler {
    Box::new(move |req| match req.token.as_deref() {
        Some("secret") => next(req),
        _ => (401, String::from(r#"{"error":"missing token"}"#)),
    })
}

fn report(req: &Request) -> (u16, String) {
    (200, format!(r#"{{"path":"{}"}}"#, req.path))
}

fn main() {
    let middlewares: Vec<Middleware> = vec![Box::new(logger), Box::new(require_token)];   // 按写的顺序排队，和 Express 一样
    let mut app: Handler = Box::new(report);               // 最里面的一层是处理函数
    for middleware in middlewares.into_iter().rev() {      // 从最后一个中间件开始，一个一个往外套
        app = middleware(app);
    }
    let ok = Request { token: Some(String::from("secret")), path: String::from("/report") };
    let denied = Request { token: None, path: String::from("/report") };
    for request in [&ok, &denied] {
        let (status, body) = app(request);
        println!("{status} {body}");
    }
    // 先后打印四行：/report came in，200 {"path":"/report"}，/report came in，401 {"error":"missing token"}
}
```

上面这段 Rust 代码做的事：`type Handler = …` 和 `type Middleware = …` 给两个很长的类型各起了一个短名字，这叫类型别名（第 9.1 章讲过）。`Handler` 是“装在信封里的、从请求到响应的函数”；`Middleware` 是“装在信封里的、把一个 `Handler` 包成新 `Handler` 的函数”。`logger` 和 `require_token` 的写法和前面一样：收一个处理函数，交回一个闭包，只是交回来的类型从 `impl Fn(…)` 换成了 `Handler`。`main` 里先把两个中间件按顺序放进 `Vec`，再从 `report` 开始，用 `rev()` 倒着把列表走一遍：每转一圈，`app = middleware(app)` 就把手里的东西再包一层。走完以后，`app` 是“`logger` 包着（`require_token` 包着 `report`）”。两个请求交给它，先后顺序和 Express 版一样：每个请求都先被记上一笔（`/report came in`），然后一个拿到 `200`，一个被 `401` 拒绝。这一节打印的字句和 Express 版不完全一样：这里的 `Request` 没有“请求的种类”这一项，所以 `logger` 只记下路径；`report` 回的也是路径，不是收入。要比的是先后顺序。

- **为什么要换成 `Box<dyn Fn(…)>`。** 一个 `Vec` 只能装一种类型，而 `logger` 和 `require_token` 交回来的两个闭包，类型各不相同。`impl Fn(…)` 一次只能代表一种类型，装不进同一个列表；`Box<dyn Fn(…)>` 的意思是“某一个会做这件事的函数”，两种都能装（第 12 章讲过）。这和上面 `Vec<Box<dyn Product>>` 是同一个道理。
- **顺序为什么对得上。** 倒着套以后，先写的 `logger` 在最外面，请求最先经过它，和 Express 里写的顺序一致。要是忘了 `rev()`，`require_token` 就成了最外面一层：令牌不对的请求不再被记上一笔，日志就少了。
- **什么时候不该用列表。** 中间件就是固定的两三个时，直接写 `logger(require_token(report))` 更短、更容易看懂，编译器也知道每一层的确切类型（第 10 章讲过，这叫静态分发）。列表的用处在于“运行时才决定”：比如只有设置里打开了日志，才把 `logger` 放进列表。axum 的层（layer，前面说过）替你做的也是“包一层”这件事。

---

## 练习

<details>
<summary><strong>🏋️ 练习：第三种形状</strong>（点击展开）</summary>

**挑战**：给这一章的形状再添一个 `Square`（正方形）：一个结构体，有一个字段 `side: f64`，实现 `Shape`。要求边长为 3 的正方形调用 `describe()` 时打印 `a shape of area 9`（一个面积是 9 的形状）。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 第三个类型加入了这个 trait；describe 仍然只写一次
trait Shape {
    fn area(&self) -> f64;

    fn describe(&self) -> String {
        format!("a shape of area {}", self.area())
    }
}

struct Square {
    side: f64,
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
}

fn main() {
    let square = Square { side: 3.0 };
    println!("{}", square.describe());    // a shape of area 9（一个面积是 9 的形状）
}
```

**关键要点**：一个新的类型只要实现了这个 trait，就和别的类型站到了一起；其他地方什么都不用改。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：把一组类层次搬到 Rust</strong>（点击展开）</summary>

**挑战**：下面这段 JavaScript 是一组类：父类 `Vehicle` 存着共用的数据，两个子类各自回答“我是谁”，然后混着放进同一个数组。照着“父类里有数据时”那一节的办法，把它改写成 Rust，打印出注释里那两行，再打印一个车轮总数。

1. 共用的数据 `wheels` 搬进一个小结构体（参考答案里叫 `Info`），`Bike` 和 `Car` 各有一个这样的字段；汽车自己的 `seats` 放在 `Car` 里。
2. 写一个 trait `Vehicle`，上面有三项：`info()` 交出自己那一组 `Info`；`name()` 没有函数体，两个类型各自实现；`describe()` 是默认方法，只写一次。
3. `garage` 的类型是 `Vec<Box<dyn Vehicle>>`，循环打印出 `bike, 2 wheels` 和 `car with 5 seats, 4 wheels`。
4. 再写一个普通函数 `fn total_wheels(garage: &[Box<dyn Vehicle>]) -> u32`，交出车轮总数；`main` 里打印它，结果是 `6`。

```js
// JavaScript —— 一组类：父类存着共用的数据，两个子类各自回答“我是谁”
class Vehicle {
  constructor(wheels) {
    this.wheels = wheels;                       // 共用的数据放在父类里
  }
  describe() {                                  // 共用的代码
    return `${this.name()}, ${this.wheels} wheels`;
  }
  name() {                                      // 留给子类回答
    throw new Error("subclass must implement name()");
  }
}
class Bike extends Vehicle {
  constructor() { super(2); }
  name() { return "bike"; }
}
class Car extends Vehicle {
  constructor(seats) {
    super(4);
    this.seats = seats;                         // 汽车自己的数据
  }
  name() { return `car with ${this.seats} seats`; }
}
const garage = [new Bike(), new Car(5)];        // 两种不同的类混在一个数组里
for (const vehicle of garage) console.log(vehicle.describe());
// bike, 2 wheels
// car with 5 seats, 4 wheels
```

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 父类的数据搬进小结构体 Info；共用的代码是 trait 的默认方法
struct Info {
    wheels: u32,                          // 原来父类里的数据
}

trait Vehicle {
    fn info(&self) -> &Info;              // 每个类型交出自己那一组共用数据
    fn name(&self) -> String;             // 每个类型自己回答“我是谁”

    fn describe(&self) -> String {        // 共用的代码只写一次
        format!("{}, {} wheels", self.name(), self.info().wheels)
    }
}

struct Bike {
    info: Info,
}

struct Car {
    info: Info,
    seats: u32,                           // 汽车自己的数据
}

impl Vehicle for Bike {
    fn info(&self) -> &Info { &self.info }
    fn name(&self) -> String { String::from("bike") }
}

impl Vehicle for Car {
    fn info(&self) -> &Info { &self.info }
    fn name(&self) -> String { format!("car with {} seats", self.seats) }
}

fn total_wheels(garage: &[Box<dyn Vehicle>]) -> u32 {
    garage.iter().map(|vehicle| vehicle.info().wheels).sum()   // 通过 Box<dyn Vehicle> 只能调用 trait 上的方法
}

fn main() {
    let garage: Vec<Box<dyn Vehicle>> = vec![
        Box::new(Bike { info: Info { wheels: 2 } }),
        Box::new(Car { info: Info { wheels: 4 }, seats: 5 }),
    ];
    for vehicle in &garage {
        println!("{}", vehicle.describe());     // bike, 2 wheels，然后 car with 5 seats, 4 wheels
    }
    println!("{}", total_wheels(&garage));      // 6
}
```

**关键要点**：父类的字段没法继承：要么每个类型自己各写一份，要么搬进一个小结构体、由每个类型各存一份。默认方法要用到这些数据，就得通过 trait 上的方法去拿；`total_wheels` 面对的是 `Box<dyn Vehicle>`，同样只能调用 `info()`。只有一个字段时，两种做法差不了多少；要共用的字段越多，小结构体才越划算。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：把一条 Express 路由搬到 axum</strong>（点击展开）</summary>

**挑战**：下面这条 Express 路由用来查价格：路径里是要查的东西，问号后面是数量。把它改写成 axum 的版本，并用 `oneshot` 发三条请求，打印出和注释里一致的状态码和正文。

1. 路径写成 `/prices/{item}`。处理函数用 `Path(item): Path<String>` 取路径里的那一段，用 `Query(query): Query<Quantity>` 取查询参数；`Quantity` 只有一个字段 `quantity: Option<u32>`，要带上 `#[derive(Deserialize)]`。
2. 价格表写成一个普通函数 `fn price(item: &str) -> Option<u32>`，用 `match` 查（这样暂时用不着 `State`）。
3. 找到价格：回 200 和 JSON（响应用的结构体要带上 `#[derive(Serialize)]`），`total` 是单价乘数量，数量没写就按 1 算。找不到：回 404 和 `{"error":"no price for pear"}`。做法照案例 1：返回类型写成 `Result<Json<…>, (StatusCode, Json<serde_json::Value>)>`。
4. `main` 里不开端口：造三条请求，逐条交给 `router.clone().oneshot(…)`，打印状态码和正文。

```js
// JavaScript —— 一条查价格的 Express 路由（`app` 是一个 Express 应用）
const prices = { apple: 4, bread: 6 };          // 价格表
app.get("/prices/:item", (req, res) => {
  const quantity = Number(req.query.quantity ?? 1);            // ?quantity=3；没写就是 1
  const price = prices[req.params.item];                       // 用路径里的那一段当名字，从价格表里取单价
  if (price === undefined) {
    return res.status(404).json({ error: `no price for ${req.params.item}` });
  }
  res.json({ item: req.params.item, total: price * quantity });
});
// GET /prices/apple?quantity=3  →  {"item":"apple","total":12}
// GET /prices/apple             →  {"item":"apple","total":4}
// GET /prices/pear              →  404 {"error":"no price for pear"}
```

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 路径参数用 Path，查询参数用 Query；找不到就回 404
use axum::{body::{to_bytes, Body}, extract::{Path, Query}, http::{Request, StatusCode}, response::Json, routing::get, Router};
use serde::{Deserialize, Serialize};
use tower::ServiceExt;

#[derive(Deserialize)]
struct Quantity {
    quantity: Option<u32>,               // ?quantity=3；没写就是 None
}

#[derive(Serialize)]
struct Bill {
    item: String,
    total: u32,
}

fn price(item: &str) -> Option<u32> {    // 价格表：找不到就是 None
    match item {
        "apple" => Some(4),
        "bread" => Some(6),
        _ => None,
    }
}

async fn get_price(
    Path(item): Path<String>,            // 路径里的 {item}
    Query(query): Query<Quantity>,       // 问号后面的部分
) -> Result<Json<Bill>, (StatusCode, Json<serde_json::Value>)> {
    match price(&item) {
        Some(price) => {
            let total = price * query.quantity.unwrap_or(1);       // 相当于 req.query.quantity ?? 1
            Ok(Json(Bill { item, total }))
        }
        None => Err((StatusCode::NOT_FOUND, Json(serde_json::json!({ "error": format!("no price for {item}") })))),
    }
}

#[tokio::main]
async fn main() {
    let router = Router::new().route("/prices/{item}", get(get_price));
    for uri in ["/prices/apple?quantity=3", "/prices/apple", "/prices/pear"] {
        let request = Request::builder().uri(uri).body(Body::empty()).unwrap();
        let response = router.clone().oneshot(request).await.unwrap();
        let status = response.status().as_u16();
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        println!("{uri} -> {status} {}", String::from_utf8_lossy(&body));
    }
    // /prices/apple?quantity=3 -> 200 {"item":"apple","total":12}
    // /prices/apple -> 200 {"item":"apple","total":4}
    // /prices/pear -> 404 {"error":"no price for pear"}
}
```

**关键要点**：Express 把检查都留给你自己做：转数字、给默认值、判断有没有，漏了一步也不报错。axum 的办法是把“这条路由要什么”写进提取器的类型里：`Option<u32>` 一行就说明了“可有可无，有就得是整数”，对不上的请求由 axum 直接回 400。剩下的逻辑（查表、算总价、回 404）和 Express 版一一对应。

</details>
</details>

***
