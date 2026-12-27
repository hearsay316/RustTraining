## 控制流

> **你将学到什么：** 用 `fn` 定义函数，给参数写上类型，用 `-> return_type` 说明返回值的类型；写不带括号的 `if`/`else`，而且条件必须是一个 `bool`；用 `match` 代替 `switch`；让一个块里最后的表达式成为这个块的值；以及运行 `for`、`while` 和 `loop` 三种循环，并用 `break`、`continue` 和标签来控制它们。
>
> **难度：** 🟢 入门

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **控制流（control flow）**：程序运行的顺序。默认是一句接一句往下走；有了判断和循环，就能跳着走、绕回去走。章标题说的就是它。
> - **函数（function）**：一段写好、起了名字的代码。你调用它，它就把这段代码跑一遍，还可以交给你一个结果。
> - **参数** 和 **返回值**：调用函数时你递给它的值叫参数；函数跑完交出来的值叫返回值。`-> return_type` 是在声明“返回值是什么类型”。
> - **表达式（expression）**：一段会算出一个值的代码，比如 `a + b`。只做一件事、不产出值的代码叫语句（statement）。
> - **块（block）**：用一对花括号 `{ … }` 包起来的一段代码。
> - **类型**：一个值的“种类”，比如整数、文字、真或假。`bool` 是只有 `true` 和 `false` 两个值的类型。
> - **编译器（compiler）**：把你写的代码翻译成计算机能执行的指令的程序。Rust 的编译器很严格，翻译之前会先检查代码有没有违反规则。它检查代码的那段时间叫**编译期**，这时程序还没有运行，像做饭前先看菜谱。
> - **条件语句**：`if` / `else` 这种写法。条件成立就做这一段，否则做另一段。
> - **`switch`** 和 **`match`**：`switch` 是 JavaScript 里的另一种条件语句，拿一个值去和好几种情况逐个比较；`match` 是 Rust 里和它对应的写法，而且整个 `match` 自己有一个值。
> - **循环**：让一段代码重复执行的写法。`for`、`while`、`loop` 是 Rust 的三种循环。
> - **`break`** 和 **`continue`**：循环里的两个开关。`break` 是“整个循环到此结束”；`continue` 是“这一轮不走了，直接开始下一轮”。
> - **标签（label）**：给某个循环起的名字，用来说明 `break` 或 `continue` 管的是哪一个循环。

一个程序做的事，大部分是两类：判断，和重复。JavaScript 和 Rust 用的是同一套零件，但 Rust 的摆法不一样：没有“真值性”（truthiness，把各种值自动当成真或假），没有三元运算符（`?:`，在两个值里选一个的简写，后面会讲），也没有 `switch`；而且 `if`、`match` 和 `loop` 自己都能产出一个值。这一章先讲函数，再讲条件判断，最后讲循环。

> **💡 生活比喻**
> 把程序想成一张路线图。路线上大多是路口：“如果下雨，就带伞，否则不带”（条件判断）。也有要来回走的路段：“一圈一圈地跑，跑够十圈为止”（循环）。还有被起了名字的一段路，比如“从家到学校”：名字本身不是路，但一喊它，你就知道该怎么走（函数）。
>
> 对应到程序里：路口是 `if` / `else` 和 `match`；来回走的路段是 `for`、`while` 和 `loop`；起了名字的一段路是函数。JavaScript 和 Rust 走的是同一张路线图，区别在于 Rust 在每个路口都要求你把话说清楚：条件只能是“真”或“假”，不能拿一个数字或一段文字来顶替。

## 函数

> **📖 名词解释**（这一节的词）
> - **箭头函数（arrow function）**：JavaScript 里一种简短的函数写法，形如 `(a, b) => a + b`：箭头左边是参数，右边是算出来的结果。
> - **单元类型**：Rust 里一种只有一个值的类型，这个值写作 `()`，意思是“没有值”。
> - **结构体（struct）**：Rust 里把几个相关的值打包在一起的东西，对应 JavaScript 的对象。
> - **方法（method）**：属于某个类型的函数，调用时写成 `值.方法名()`。
> - **`impl` 块**：给某个类型写方法的地方。
> - **关联函数（associated function）**：写在 `impl` 块里、但第一个参数不是 `self` 的函数，用 `类型名::函数名()` 调用。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，写法像 `|a, b| a + b`。

> **💡 生活比喻**
> 函数像一份菜谱：参数是你递进去的食材，返回值是最后端出来的那道菜。`return` 像喊一声“菜好了，端出去”。在 Rust 里，最后做出来的那道菜会自动端出去，不用喊；只有想提前收工的时候，才需要喊一声 `return`。
>
> 对应到程序里：食材是参数 `a` 和 `b`；端出去的菜是 `a + b` 的值；`return 0` 是“免运费”那一次的提前收工。

### 从箭头函数到 `fn`

JavaScript 有好几种写函数的办法。不管用哪一种，得到的都是同一类东西：一个带参数和函数体（花括号里要执行的那段代码）的值。

```js
// JavaScript —— 一个箭头函数，和一个会提前返回的函数
const add = (a, b) => a + b;           // 箭头右边是一个表达式，这个表达式的值就是返回值

function shippingCost(total) {
  if (total >= 50) {
    return 0;                          // 免运费：到这里就离开函数
  }
  return total + 5;
}
console.log(add(2, 3), shippingCost(60), shippingCost(10));   // 5 0 15
```

上面这段 JavaScript 代码做的事：`const add = (a, b) => a + b;` 用 `const` 声明了一个叫 `add` 的变量，里面存的是一个函数。箭头 `=>` 左边是参数 `a` 和 `b`，右边是要算的东西，所以 `add(2, 3)` 算出 5。下面的 `shippingCost`（运费）换了一种写法：`function` 后面是函数名，括号里是参数 `total`（订单金额），花括号里是要做的事。金额满 50 就 `return 0`，也就是免运费，直接离开函数；否则 `return total + 5`。最后一行 `console.log` 是“打印”，它把三个结果印在一行里：`add(2, 3)` 是 5，`shippingCost(60)` 是 0，`shippingCost(10)` 是 15。

```rust
// Rust —— 只有一种写法：`fn`。每个参数都有类型，返回值也有
fn add(a: i32, b: i32) -> i32 {
    a + b                              // 最后一个表达式就是返回值：不用 `return`，也不加分号
}

// fn broken(a: i32, b: i32) -> i32 { a + b; }   // ❌ error[E0308]: expected `i32`, found `()`（要的是 i32，得到的是“没有值”）

fn shipping_cost(total: i32) -> i32 {
    if total >= 50 {
        return 0;                      // `return` 让函数提前结束，和 JavaScript 里一样
    }
    total + 5                          // 正常的出口：最后一个表达式
}

fn main() {
    println!("{} {} {}", add(2, 3), shipping_cost(60), shipping_cost(10));   // 5 0 15
}
```

上面这段 Rust 代码做的事：和 JavaScript 那段一模一样，定义了 `add` 和 `shipping_cost` 两个函数，再在 `main` 里把三个结果打印出来。不同的只是写法。

函数的样子是 `fn name(parameter: type, …) -> return_type { body }`。它和 TypeScript（给 JavaScript 加上类型标注的一种写法）的写法很像，但参数的类型不能省：编译器不会替你猜参数的类型。函数体里面的类型照常自动推断（第 3 章讲过）。不写 `-> …` 的函数返回 `()`，也就是**单元类型**：一种只有一个值的类型，这个值就写作 `()`。它表示“没有值”，相当于 JavaScript 里不写 `return` 的函数返回的 `undefined`。

只有想提前离开函数时才需要 `return`。其他时候，最后一个表达式就是返回值，而分号决定一切：`a + b` 是一个表达式，它的值会作为返回值交出去；`a + b;` 是一条语句，算出了和，然后把它扔掉。你迟早会犯这个错，解决办法永远一样：删掉分号。这条规则对任何“当作值来用”的块都成立：`let total = { let tax = 20; 100 + tax };` 让 `total` 得到 `120`，而 JavaScript 的块 `{ … }` 自己没有值。因为 `if`、`match`、`loop` 和块都是表达式，Rust 用不着三元运算符。

还有三点不同。第一，函数在文件里的先后顺序无所谓：你可以调用一个定义在下面的函数（JavaScript 里，`const add = …` 这种写法在轮到它自己那一行之前是用不了的）。第二，函数收到的参数和声明的一模一样：没有默认值，也没有“剩余参数”（rest parameter，写成 `...args`，意思是“接下来随便来多少个”）。想要默认值，把参数改成 `Option`（第 6 章会讲）；想要“随便多少个值”，用切片（第 5 章会讲）。第三，和“把箭头函数当作一个值传来传去”对应的，是闭包，写成 `|a, b| a + b`（第 12 章会讲）。

### 方法：`self`、`&self` 和 `&mut self`

JavaScript 的类（class）把数据和方法都聚在 `this`（意思是“这个对象自己”）周围，每个方法都可以改这些数据。Rust 把数据放在结构体（`struct`）里，把方法放在 `impl` 块里（结构体在第 5 章细讲）。

```rust
// Rust —— 数据放在结构体里，方法放在 `impl` 块里
struct Counter {
    value: u32,                        // 默认是私有的：别的模块碰不到它（第 8 章会讲）
}

impl Counter {
    fn increment(&mut self) {          // 会改计数器：把它借来写
        self.value += 1;
    }
    fn value(&self) -> u32 {           // 只是读：把它借来读
        self.value
    }
}

fn main() {
    let mut visits = Counter { value: 0 };   // 要写 `mut`，因为 `increment` 会改计数器
    visits.increment();
    visits.increment();
    println!("{}", visits.value());    // 2
}
```

上面这段 Rust 代码做的事：定义了一个叫 `Counter`（计数器）的结构体，它只有一个字段 `value`。`impl Counter { … }` 块里给它写了两个方法：`increment` 把 `value` 加 1；`value` 把当前的数字交出来。`main` 里建了一个计数器 `visits`，调用两次 `increment`，最后打印出 2。

> **💡 生活比喻**
> 方法像电器上的按钮。“开机”这个按钮不会孤零零地存在，它装在某台电视机上，按下去动的也是这台电视机。Rust 要求每个按钮都写明它会怎么对待这台电视机：只看看面板（`&self`），要改它的设置（`&mut self`），还是把整机搬走（`self`）。
>
> 对应到程序里：电视机是 `Counter` 的值，比如 `visits`；按钮是方法 `increment` 和 `value`；“这台电视机”就是 `self`，相当于 JavaScript 里的 `this`。

方法的第一个参数，就是这个方法作用在哪个值上。调用时你不用写它：`visits.increment()` 的意思就是 `Counter::increment(&mut visits)`。`self` 扮演的是 `this` 的角色，但它是一个明明白白写出来的普通参数，所以不会像 `this` 那样指到别处去。它有四种写法：

- `&self`：方法只读这个值。
- `&mut self`：方法要改这个值，所以调用它的那个变量必须声明成 `mut`。
- `self`：方法把整个值拿走；对大多数类型来说，调用者之后就不能再用它了（第 7 章会讲）。
- 不写 `self`：这是**关联函数**，比如构造函数 `Counter::new()`（专门用来造出一个新值的函数），相当于静态方法（static method）。

***

## 条件语句

> **📖 名词解释**（这一节的词）
> - **真值 / 假值（truthy / falsy）**：JavaScript 会把任何一个值当成“真”或“假”来用。被当成假的值叫假值，被当成真的叫真值。
> - **模式（pattern）**：`match` 里每个箭头左边的东西，是一个用来比对的形状。值和形状对得上，这个分支就被选中。
> - **分支**：条件判断里“走这一条路”的其中一条，比如 `if` 后面的一段，或者 `match` 里的一个箭头。
> - **短路**：`&&` 和 `||` 在左边已经能决定结果时，不再去算右边。

### 不写括号的 `if` 和 `else`

两种语言的逻辑完全一样，变的只是标点。Rust 不要条件外面的括号，但花括号必须写。

```js
// JavaScript —— 括号必须有，花括号可以省；`?:` 在两个值里选一个
const temperature = 30;
if (temperature > 25) {
  console.log("hot");
} else {
  console.log("not hot");
}
console.log(temperature > 25 ? "hot" : "not hot");   // hot
```

上面这段 JavaScript 代码做的事：变量 `temperature`（气温）是 30。`if (temperature > 25) { … } else { … }` 读作“气温大于 25 就打印 `hot`（热），否则打印 `not hot`（不热）”，所以先打印出 `hot`。最后一行里的 `?:` 叫三元运算符，写法是 `条件 ? 甲 : 乙`：条件成立，结果就是甲，否则就是乙。这里条件成立，所以又打印了一次 `hot`。

```rust
// Rust —— 不写括号，但花括号必须写；`if` 是表达式，所以不需要 `?:`
fn main() {
    let temperature = 30;
    if temperature > 25 {
        println!("hot");
    } else {
        println!("not hot");
    }
    let label = if temperature > 25 { "hot" } else { "not hot" };
    println!("{label}");               // hot
}
```

上面这段 Rust 代码做的事：前半部分和 JavaScript 一样，先判断再打印。后半部分把整个 `if` / `else` 当做一个值交给变量 `label`：条件成立，`label` 就是 `"hot"`，否则是 `"not hot"`。这就是 Rust 用不着三元运算符的原因。

把 `if` 当做值来用时，它必须带 `else`，而且所有分支给出的值必须是同一种类型。不然条件不成立的时候，编译器不知道这个值该是什么。`else if` 的连写和 JavaScript 一样，只是去掉括号。

### 条件必须是 `bool`

> **💡 生活比喻**
> 条件判断像地铁闸机。JavaScript 的闸机很随和：你递过去一张白卡、一个空卡包，它都替你判断“算通过”还是“算不通过”。Rust 的闸机只认两种票：`true` 和 `false`。你递一个数字过去它不收，而且是在你出门之前（编译期）就告诉你“票不对”。
>
> 对应到程序里：闸机是 `if`；票是条件；把“数字 0”换成一张合规的票，比如 `count != 0`，就是 Rust 要你写出来的明确检查。

JavaScript 会替你把条件换成 `true` 或 `false`：`0`、`""`（空字符串）、`null` 和 `undefined`（这两个都表示“这里没有值”）、`NaN`（“不是数字”的计算结果）都算假，空数组和空对象算真。Rust 不做这种转换：`if` 和 `while` 的条件，以及 `&&` 和 `||` 两边的值，都必须是 `bool`。

```js
// JavaScript —— `if (x)` 就是 `if (Boolean(x))`：0、"" 和 null 是假值，空数组是真值
console.log(Boolean(0), Boolean(""), Boolean(null), Boolean([]));   // false false false true
```

上面这段 JavaScript 代码做的事：`Boolean(x)` 把任何一个值换成 `true` 或 `false`。前三个都换成 `false`，只有空数组 `[]` 换成 `true`。所以在 JavaScript 里写 `if (cart)`，一个空购物车也会被当成“有东西”。

```rust
// Rust —— 条件必须是 `bool`；把你真正想检查的事写出来
fn main() {
    let count = 0;
    // if count { }                    // ❌ error[E0308]: expected `bool`, found integer（要的是 bool，给的是整数）
    if count != 0 {
        println!("count is not zero");
    }
    let name = "";
    // if name { }                     // ❌ error[E0308]: expected `bool`, found `&str`（要的是 bool，给的是一段文字）
    if !name.is_empty() {
        println!("name is set");
    }
    let email: Option<String> = None;  // `null` 在 Rust 里换成 `Option`（第 6 章会讲）
    // if email { }                    // ❌ error[E0308]: expected `bool`, found `Option<String>`（Option 自己不是 bool）
    if email.is_some() {
        println!("email is set");
    }
    let cart: Vec<String> = Vec::new();
    // if cart { }                     // ❌ error[E0308]: expected `bool`, found `Vec<String>`（Vec 自己不是 bool）
    if !cart.is_empty() {
        println!("cart has items");
    }
    println!("{} {} {} {}", count != 0, !name.is_empty(), email.is_some(), !cart.is_empty());   // false false false false
}
```

上面这段 Rust 代码做的事：四个被注释掉的 `if`，一旦取消注释就编译不过，因为条件的位置给的是整数、文字、`Option` 和 `Vec`，不是 `bool`。每一处下面都跟着正确的写法：`count != 0`（count 不是 0）、`!name.is_empty()`（name 不是空的；`!` 读作“非”）、`email.is_some()`（email 里有值）、`!cart.is_empty()`（cart 里有东西）。这四个条件在这里都是 `false`，所以四次“打印一句话”都没有发生，只有最后一行打印出四个 `false`。

`&&`（读作“并且”）和 `||`（读作“或者”）都会短路，这一点和 JavaScript 一样：左边已经能定结果时，右边就不再算了。JavaScript 里给备选值的写法 `email || "none"`（email 没有值就用 `"none"`），在 Rust 里换成 `Option` 上的一个方法，比如 `unwrap_or`（第 6 章会讲）。JavaScript 的 `==` 在比较之前会先自动转换两边的类型，比如数字 `1` 和文字 `"1"` 会被判成相等，所以它另有一个不转换的严格比较 `===`。Rust 的 `==` 没有这种松散的转换，所以也就不需要 `===`。

### 初识 `match`：代替 `switch`

`switch` 是 JavaScript 里的另一种条件语句，写法是 `switch (x) { case …: …; break; }`。它拿一个值去和好几个 `case`（情况）逐个比较，对上哪个就从哪个情况开始执行；每个情况的末尾要写一句 `break`，不然程序会接着跑进下一个情况。Rust 的 `match` 是拿一个值去和好几个**模式**比较。它没有“掉进下一个情况”这回事：每个分支用逗号结束，互不干扰，而且整个 `match` 自己就是一个表达式。

```rust
// Rust —— match 是表达式：每个分支直接给出值
fn main() {
    let status = "Inactive";
    let message = match status {
        "Active" => "ready",
        "Inactive" | "Banned" => "blocked",   // `|` 把几个模式并进同一个分支
        _ => "unknown",                       // `_` 什么都匹配：相当于默认情况
    };
    println!("{message}");                    // blocked
}
```

上面这段 Rust 代码做的事：`status`（状态）是 `"Inactive"`。`match` 拿它从上往下和每个模式比：`"Active"` 对不上；`"Inactive" | "Banned"` 对上了（`|` 读作“或者”），于是 `message` 得到 `"blocked"`；最后的 `_ => "unknown"` 根本没轮到。所以打印出 `blocked`。

> **💡 生活比喻**
> `match` 像一台分拣机：把一个包裹放上去，它从上往下挨个比对每个格子上的标签，第一个对得上的格子把包裹收走，后面的格子看都不看。`switch` 像一排没装挡板的斜坡滑道：包裹滑进一个格子以后，如果没人喊停（`break`），它会继续滑进下一个格子。
>
> 对应到程序里：包裹是 `status` 的值；格子上的标签是模式，比如 `"Active"`、`"Inactive" | "Banned"` 和 `_`；“喊停”就是 `break`。

想用 `switch` 得到一个值，JavaScript 得先声明一个变量，再让每个情况各给它赋一次值；而且忘写 `break` 的话，程序会一路跑进下一个情况。`match` 两个毛病都没有：它直接给出值，每个分支互相独立。模式是从上往下挨个试的，第一个对上的说了算。`match` 必须处理所有可能的值，而一段文字的可能性列不完，所以对文字做 `match` 要以 `_` 收尾。第 6 章会更深入：枚举、带条件的模式、`if let` 等等。

***

## 循环与遍历

> **📖 名词解释**（这一节的词）
> - **遍历**：把一组东西从头到尾一个一个走一遍。
> - **可迭代（iterable）**：能一个一个交出自己的元素的东西。`for` 循环只认可迭代的东西。
> - **范围（range）**：Rust 里“从几到几”的写法，比如 `0..5`。
> - **码元（code unit）**：JavaScript 内部存文字用的小格子。一个普通字符占一个格子，一个表情通常占两个。
> - **字节（byte）**：计算机衡量存储大小的基本单位。Rust 的字符串用 UTF-8 编码存成一排字节，一个字符占一到四个字节。
> - **嵌套**：一个东西套在另一个同样的东西里面，比如循环里还有循环。

### `for` 循环

JavaScript 有两种常用的 `for` 循环：一种数着转，一种叫 `for…of`，直接把值一个一个拿出来。Rust 只有一种 `for` 循环，凡是能逐个取值的东西它都能用：数组、`Vec`（可以增减的数组）、范围、映射（map，一种“名字对值”的对照表）。

```js
// JavaScript —— 一个数着转的循环，和 for…of
const cart = ["apple", "bread", "milk"];
for (let i = 0; i < cart.length; i++) {
  console.log(i, cart[i]);             // 0 apple、1 bread、2 milk —— 每行一对
}
for (const item of cart) {
  console.log(item);                   // apple、bread、milk —— 每行一个
}
```

上面这段 JavaScript 代码做的事：`cart`（购物车）是一个数组，里面有三件商品。第一个循环的括号里用分号隔成三段：`let i = 0` 是“从 0 开始数”；`i < cart.length` 是“只要 i 小于数组长度就接着转”；`i++` 是“每转完一圈，把 i 加 1”。花括号里每一圈都要做一遍的那段代码叫循环体。循环体里的 `cart[i]` 是“按下标取数组里的元素”：方括号里的 `i` 叫下标，是元素在数组里的编号，从 0 开始数，所以 `cart[0]` 是第一个。因此三行依次打印 `0 apple`、`1 bread`、`2 milk`。第二个循环 `for (const item of cart)` 不管下标，直接把每个元素依次交给 `item`，所以三行各打印一个商品名。

```rust
// Rust —— 一个 `for` 循环走遍所有能逐个取值的东西
fn main() {
    let cart = ["apple", "bread", "milk"];
    for item in cart {                 // 只拿值，像 for…of
        println!("{item}");            // apple、bread、milk —— 每行一个
    }
    for i in 0..cart.len() {           // 数着转：`0..cart.len()` 是一个范围
        println!("{i} {}", cart[i]);   // 0 apple、1 bread、2 milk —— 每行一对
    }
}
```

上面这段 Rust 代码做的事：第一个循环 `for item in cart` 对应 JavaScript 的 `for…of`：`in` 后面放要遍历的东西，每一轮把一个元素交给 `item`。第二个循环对应数着转的循环：`in` 后面放一个范围 `0..cart.len()`，`i` 依次取 0、1、2。两次的输出和 JavaScript 那段完全一样。

JavaScript 那种三段式的 `for (let i = 0; i < n; i++)` 在 Rust 里不存在。数数靠的是 `in` 后面的一个**范围**：`0..5` 是从 0 到 4，不含末尾；`0..=5` 是从 0 到 5，含末尾。想隔几个数取一个，用方法 `step_by`，比如 `(0..=5).step_by(2)` 得到 0、2、4。

注意，`for item in cart` 是把整个集合交给循环。对由 `&str`（一段借来的文字）组成的数组来说这没事，因为这样的数组会被复制一份；但换成一个 `Vec<String>`，它就会被移走（move，它的主人把它交了出去），之后不能再用了。只想读、不想交出去，就遍历 `&cart`（第 7 章会讲借用）。

字符串也能逐个遍历，在这里两种语言的数法不一样。JavaScript 的字符串是一排 UTF-16 码元：`"aé😀".length` 是 `4`，因为那个表情占了两个码元；`word[2]` 取到的是半个表情；而 `for…of` 是按整个字符走的。Rust 的 `String` 用 UTF-8 编码，是一排字节，一个字符占一到四个字节（第 3 章讲过）。

```rust
// Rust —— String 用 .chars() 一个一个走，从不按位置取下标
fn main() {
    let word = String::from("aé😀");
    println!("{}", word.len());        // 7：字节数（a 占 1 个，é 占 2 个，😀 占 4 个）
    for ch in word.chars() {           // 每次一个 char，也就是一个 Unicode 字符，像 for…of
        println!("{ch}");              // a、é、😀 —— 每行一个
    }
    // let first = word[0];            // ❌ error[E0277]: the type `str` cannot be indexed by `{integer}`（文字不能用整数当位置来取）
    println!("{:?}", word.chars().nth(0));   // Some('a')：nth(0) 是第一个字符，装在 Option 里
}
```

上面这段 Rust 代码做的事：`word.len()` 数的是字节，所以是 7。`word.chars()` 把字符串拆成一个个字符，`for` 循环打印出 `a`、`é`、`😀`。被注释掉的那一行想用 `word[0]` 取第一个字符，编译器不允许：Rust 的文字不能按整数下标取值。想要第几个字符，用 `word.chars().nth(0)`。它的结果是 `Some('a')`，意思是“有，是 `a`”。结果之所以装在 `Option` 里，是因为字符串可能没那么长，到时候什么都取不到。

### `while`、`loop`、`break` 和 `continue`

`while` 循环的用法和 JavaScript 一样，只是去掉括号。它的意思是：先看条件，成立就转一轮；每转完一轮再回头看一次条件，不成立就停。无限循环写成 `loop`，而且 `loop` 能做一件 JavaScript 的任何循环都做不到的事：产出一个值。

> **💡 生活比喻**
> `loop` 加上带值的 `break`，像夹娃娃机：你一次一次地投币、操作（循环一轮又一轮），没夹到就再来一次（`continue`），夹到的那一刻停下，手里的娃娃就是这一整次的结果（`break` 后面带的值）。`while` 和 `for` 像跑步机：`while` 转到条件不成立为止，`for` 转到东西发完为止，停下来时手里什么也没有。
>
> 对应到程序里：一轮就是循环体执行一遍；`continue` 是“这轮不算，直接下一轮”；`break attempts * 10` 既结束循环，又把 `attempts * 10` 交给外面的变量 `answer`。

```rust
// Rust —— `while`；一个能产出值的 `loop`；用一个标签跳出嵌套循环
fn main() {
    let mut n = 10;
    while n > 0 {
        n /= 2;
    }
    println!("{n}");                   // 0

    let mut attempts = 0;
    let answer = loop {                // 无限循环，直到 `break` 或 `return`
        attempts += 1;
        if attempts < 3 {
            continue;                  // 还没到：直接开始下一轮
        }
        break attempts * 10;           // 这就是整个循环的值
    };
    println!("{answer}");              // 30

    'outer: for i in 0..3 {
        for j in 0..3 {
            if j == 2 {
                continue 'outer;       // 跳到外层循环的下一轮
            }
            if i == 1 && j == 1 {
                break 'outer;          // 两个循环一起跳出
            }
            println!("{i} {j}");       // 0 0、0 1、1 0 —— 每行一对
        }
    }
}
```

上面这段 Rust 代码做的事，分三段。第一段是 `while`：`n` 从 10 开始，每轮除以 2，直到不大于 0，所以打印出 0。第二段是 `loop`：每轮先把 `attempts`（尝试次数）加 1；不满 3 次就 `continue`，这一轮到此为止，回到开头；满 3 次就 `break attempts * 10`，循环结束，它的值 30 交给 `answer`。第三段是两个套在一起的 `for` 循环，外层起了个名字 `'outer`。`j` 等于 2 时执行 `continue 'outer`：里层循环不走了，直接回到外层的下一轮。`i` 和 `j` 都等于 1 时执行 `break 'outer`：两个循环一起结束。所以只打印出 `0 0`、`0 1`、`1 0` 三行。

只有 `loop` 能产出值：`while` 和 `for` 的值永远是 `()`，所以它们的 `break` 后面不能带值。因此，“反复尝试直到成功”这类事正适合用 `loop`，比如重试一个请求，而你要的就是那个结果。写成 `while true` 也能编译，但编译器会警告，让你改写成 `loop`。

JavaScript 还有一种 `do…while` 循环：先干一轮活，再检查条件，条件成立就再来一轮。Rust 没有 `do…while`。写成 `loop`，先干活，再用 `if !condition { break; }` 检查：条件不成立就跳出循环。

`break` 和 `continue` 的用法和 JavaScript 一样，而 `return` 哪怕写在循环里面，离开的也是整个函数。`break` 只能离开它所在的那一层循环。想一次跳出好几层套着的循环，就给循环起一个**标签**，JavaScript 也是这么做的：在循环前面写 `outer:`，然后写 `break outer;`。Rust 的标签多一个单引号，写成 `'outer`。

> 📌 **另请参阅：** [第 6 章 — 枚举与模式匹配](ch06-enums-and-pattern-matching.md) 完整讲解 `match` 和 `Option`；[第 12 章 — 闭包和迭代器](ch12-closures-and-iterators.md) 讲迭代器链怎样代替许多循环。

## 进阶：代码也能算出一个值

讲函数的那一节，有一句难懂的话。“因为 `if`、`match`、`loop` 和块都是表达式，Rust 用不着三元运算符。”这句话说到四样东西：`if`、`match`、`loop` 和块。这一节讲其中三样：`if`、花括号块、`loop`。`match` 能算出值，前面讲 `match` 时已经见过。

先从最熟悉的开始。`2 + 3` 是一段代码，它会算出 `5`。算出来的这个 `5`，叫这段代码的**值**。会算出值的代码，专业名字叫**表达式**。本章开头讲过。下面是新的一点。在 Rust 里，不只是算式有值。`if`、花括号 `{ }`、`loop`，这三样也都有值。

> **📖 名词解释**（这一节的词）
> - **值**：一段代码最后算出来的那个东西。比如 `2 + 3` 的值是 `5`。
> - **分号 `;`**：一句代码写完，末尾就加一个分号。加了分号，这一句的值就不再往下交。前三章每一句写完的代码，末尾都有分号，就是这个规矩。
> - **不加分号的行**：有两种。一种是以 `{` 或 `}` 结尾的行，比如 `fn main() {`，还有单独一行的 `}`。另一种是你要交出去的那一行：它算出的值要交给等号左边，或者交给函数外面。
> - **一句话记法**：以 `{` 或 `}` 结尾的行不加分号。要交出去的那一行不加分号。其余写完的句子，末尾加分号。

有人会问：`let a = 5;` 有分号，5 是不是被扔掉了？没有。5 已经存进了 `a`。分号只是说“这一句到此为止，不用再交给谁”。

> **💡 生活比喻**
> 还记得本章开头那张路线图吗？路口就是 `if`。现在给每条路的尽头立一块牌子，牌子上写着这条路算出来的数。这个路口的问题是“a 比 b 大吗？”。回答“是”，走左边那条路，尽头的牌子写着 a 的值。回答“不是”，走右边那条路，尽头的牌子写着 b 的值。你顺着一条路走到头，看到的就是那块牌子上的数。
>
> 对应到程序里：路口的问题是 `if` 后面的条件 `a > b`；两条路是 `if` 和 `else` 两段代码；牌子上的数，是每段代码最后一行算出的值；你看到的数，记在了等号左边的变量里。

先看 JavaScript。它的 `if` 不会算出值。所以要“二选一”，得用三元运算符 `?:`：

```js
// JavaScript —— 三元运算符 `?:`：在两个值里挑一个
const a = 7;
const b = 12;
const bigger = a > b ? a : b;          // 条件 ? 甲 : 乙：条件成立得甲，不成立得乙
const label = a > 10 ? "big" : "small";
console.log(bigger, label);            // 12 small
```

上面这段 JavaScript 代码做的事：`bigger`（更大的那个）由 `a > b ? a : b` 算出来。它读作“a 大于 b 吗？是就得 a，不是就得 b”。a 是 7，不比 12 大，所以 `bigger` 是 `12`。`label`（标签）同理：7 不大于 10，得 `"small"`（小）。`"big"` 是“大”。

Rust 不用另学一个运算符。`if` 自己就能算出值：

```rust
// Rust —— 整个 if / else 算出一个值，交给左边的变量
fn main() {
    let a = 7;
    let b = 12;
    let bigger = if a > b { a } else { b };            // 算出 12
    let label = if a > 10 { "big" } else { "small" };  // 算出 "small"
    println!("{bigger} {label}");                      // 12 small
}
```

下面说“第几行”，是把第一行注释算进去数的。注释是中文的，可以不打。你不打注释，行号各减 1。

上面这段 Rust 代码做的事：第 5 行里，条件 `a > b` 不成立，走的是 `else` 那一段。那一段的花括号里写着 `b`。`b` 后面紧跟的是花括号的 `}`，中间没有分号。所以 `b` 是这一段要交出去的值。整个 `if` / `else` 算出 `12`，交给了左边的 `bigger`。再往右看，`}` 的外面有一个分号。它结束的是 `let bigger = …;` 这一整句。值已经交给 `bigger` 了，所以这个分号没问题。第 6 行一样，`label` 得到 `"small"`。

和 JavaScript 比：`条件 ? 甲 : 乙` 换成了 `if 条件 { 甲 } else { 乙 }`。意思一样，只是写法不同。

花括号 `{ }` 也能算出值。它的值是里面最后一行算出的东西。什么时候用得上它？想先算几步，再把最后的结果当成一个值交出去。比如算总价：先算出税，再加起来：

```rust
// Rust —— 花括号 { } 的值：里面最后一行的值
fn main() {
    let price = 100;
    let total = {
        let tax = 20;
        price + tax          // 最后一行不写分号：它就是整个 { } 的值
    };
    println!("{total}");     // 120
}
```

上面这段 Rust 代码做的事：`price`（价格）是 100。第 4 行到第 7 行，等号右边是一个花括号块。里面先算出 `tax`（税）是 20。第 6 行 `price + tax` 算出 120。它是这个块要交出去的值，所以不写分号。`total`（总价）得到 120。

再看这里的分号，都合规矩。块里面只有一个：第 5 行 `let tax = 20;`。20 已经存进了 `tax`，下一行照样能用它。第 7 行的 `}` 关上花括号块。紧跟在 `}` 外面的 `;` 结束的是 `let total = …;` 这一整句。值已经交给 `total` 了。第 8 行是打印，打印完照常加分号。

`loop` 也能算出值。它的值是 `break` 后面带的那个东西。前面夹娃娃机的比喻说的就是它：停下的那一刻，手里的娃娃就是结果。

```rust
// Rust —— loop 的值：break 后面带的那个值
fn main() {
    let mut saved = 0;
    let result = loop {
        saved += 30;             // 每一轮攒 30 元
        if saved >= 100 {
            break saved;         // 够 100 了：停下，把 saved 交出去
        }
    };
    println!("{result}");        // 120
}
```

上面这段 Rust 代码做的事：`saved`（攒到的钱）一开始是 0。循环一轮一轮地攒钱，30、60、90、120。第 6 行的 `>=` 读作“大于或等于”。`saved >= 100` 就是“攒到的钱够 100 了”。第 4 轮攒到 120，够了，就 `break saved`。循环停下，它的值是 120，交给了 `result`（结果）。注意 `break saved;` 后面照常加分号。值是 `break` 交出去的，不靠省略分号。

JavaScript 的循环停下时手里什么也没有。要得到这个 120，得先在循环外面准备一个变量，循环里给它赋值。Rust 的 `break` 把两件事合在了一起：停下，交出值。

### 用它们的值时，记住三条

- **要写完整。** 用 `if` 的值，就必须带 `else`。不然条件不成立时，没有值可交。
- **两边的值要是同一种类型。** `if` 里给 `3`，`else` 里给 `"三"`，编译器会报错。错误编号是 `E0308`，不用背。一个变量只能装一种类型的值。
- **只有 `loop` 能带值出来。** `while` 和 `for` 的值永远是“没有值”。所以它们的 `break` 后面不能带东西。

### 回头再看那句话

现在再读一遍：“因为 `if`、`match`、`loop` 和块都是表达式，Rust 用不着三元运算符。”

翻译成大白话：`if`、`match`、`loop`、花括号，这四样都能算出一个值。`match` 前面见过，另外三样这一节刚讲。所以要“二选一”的时候，直接把 `if` 写在等号右边就行。不用再学一个 `?:`。

***
## 进阶：倒着数、隔着数、只重复几次

前面说过，Rust 没有 JavaScript 那种三段式的 `for (let i = 0; i < n; i++)`。数数靠 `in` 后面的一个**范围**。倒着数、隔着数这些花样，JavaScript 是改括号里的三段。Rust 是在范围上做文章。

```js
// JavaScript —— 三段式循环的几种常见写法
for (let i = 5; i > 0; i--) {
  console.log(`launch in ${i}`);     // 打印 launch in 5，一直到 launch in 1
}
for (let i = 0; i < 10; i += 3) {
  console.log(i);                    // 0、3、6、9 —— 每行一个
}
for (let i = 0; i < 3; i++) {        // 只是想重复 3 次，可 i 不声明不行
  console.log("beep");               // beep、beep、beep —— 每行一个
}
```

上面这段 JavaScript 代码做的事，逐个看：

- 第一个循环倒着数。`i` 从 5 开始，只要大于 0 就接着转。每转完一圈，`i--` 把 `i` 减 1。所以打印 `launch in 5`，一直到 `launch in 1`。`launch in 5` 的意思是“5 秒后发射”，像火箭发射前的倒数。
- 第二个循环隔着数。括号里的第三段是 `i += 3`，所以 `i` 是 0、3、6、9。
- 第三个循环只是想把 `beep` 打印三遍。`beep` 是“哔”的一声。可三段式非得声明一个 `i` 不可，声明完又用不上。
- 第一个循环里，用反引号包起来的字符串叫模板字符串。反引号是键盘左上角、数字 1 左边那个键。`${i}` 的位置会换成 `i` 的值。

Rust 这边，三个花样都写在范围上：

```rust
// Rust —— 范围自己就能倒着数、隔着数；用不到计数器就写 `_`
fn main() {
    for i in (1..=5).rev() {         // rev：把范围倒过来走。括号不能省
        println!("launch in {i}");   // launch in 5 到 launch in 1 —— 每行一个
    }
    for i in (0..10).step_by(3) {    // step_by：从 0 起，每次往后跳 3 个数
        println!("{i}");             // 0、3、6、9 —— 每行一个
    }
    for _ in 0..3 {                  // 只重复 3 次：用不到计数器，就写 `_`
        println!("beep");            // beep、beep、beep —— 每行一个
    }
}
```

上面这段 Rust 代码做的事：三个循环和 JavaScript 的三个一一对应。输出也一样。逐个看：

- 第 3 行的 `rev` 是英文 reverse（倒过来）的缩写。它让范围 `1..=5` 从 5 走到 1。
- 第 6 行的 `step_by(3)` 让范围 `0..10` 从 0 起，每次往后跳 3 个数：0、3、6、9。
- 第 9 行的 `_` 是一个特殊的名字。第三个循环用不到那个数数的变量，它叫计数器。`_` 的意思是“这里会有一个数，但我不关心它是几”。前面 `match` 里的 `_` 也是“什么都行”的意思。

`rev` 和 `step_by` 是加在范围后面的**方法**。方法是属于某个类型的函数，写成 `值.方法名()`。调用它们之前，要先用括号把范围包起来。忘了括号会怎样？下面是写错的代码，看它错在哪就行。想亲眼看报错，先把输入法切到英文。办法第 2 章说过：按一下 Shift。或者点任务栏右下角的“中”，让它变成“英”。再把它换进 `hello` 项目的 `src/main.rs`，在 `hello` 文件夹里运行一次 `cargo run`，看完把它换下来。中文注释可以不打：

```rust,ignore
// Rust —— ❌ 忘了给范围加括号
fn main() {
    for i in 1..=5.rev() {           // 编译器以为你要对数字 5 说 rev
        println!("{i}");
    }
}
```

编译器说：

```text
error[E0689]: can't call method `rev` on type `{integer}`
 --> src/main.rs:3:20
  |
3 |     for i in 1..=5.rev() {
  |                    ^^^ can't call method `rev` on type `{integer}`
  |
help: you must surround the range in parentheses to call its `rev` function
```

按三处来看。第 2 章讲过，看报错只看三处。报错第 1 行的 `error:` 是结论。第 2 行的 `-->` 是地点。下面的箭头指出位置。

- **结论**（报错的第 1 行）：不能对 `{integer}` 这种类型调用 `rev`。`{integer}` 的意思是“某个整数”。这里的整数就是 `5`。
- **地点**（报错的第 2 行）：`src/main.rs:3:20`，代码的第 3 行、第 20 个字符。数的时候，空格也算。没打第一行注释的话，行号减 1。
- **箭头**（报错的第 5 行）：指着 `5.rev` 里的 `rev`。

为什么错：没有括号时，编译器先把 `5` 和 `.rev()` 连在一起读。它以为你要让数字 `5` 倒过来。可整数没有这个本事。最后一行 `help` 是编译器在帮忙。它的意思是：请用括号把范围围起来，再调用它的 `rev`。照它说的，加上括号，就对了。

***
## 进阶：三种循环，怎么选

`for`、`while`、`loop` 是三种循环。同一件事，三种都能做。那用哪一种？看的是“什么时候停”。

> **💡 生活比喻**
> 三种循环，是三种“什么时候停”的约定。`for` 像照着名单点名：最后一个名字点完了，自然就停。`while` 像每圈开跑前看一眼手表：到点了就停。看表的时刻是固定的，就是每一圈的开头。`loop` 像教练说“一直跑，什么时候停，你自己看着办”。跑的人一边跑一边判断。停下来的时候，他还可以带回一句话，比如“我跑了 12 圈”。
>
> 对应到程序里：名单是 `for` 后面的范围或数组；手表是 `while` 后面的条件；“自己看着办”的那个判断，写在 `loop` 的循环体里；带回的那句话，是 `break` 后面的值。

下面把 1 到 4 加起来，写了三遍。三段代码各自是一个完整的程序，输出都是 `10`。`sum` 是“总和”。这三段代码都带中文注释，可以不打。它们没有第一行的说明注释，行号不用减。

第一遍用 `for`，数完了自然停：

```rust
fn main() {
    let mut sum = 0;
    for n in 1..=4 {               // 名单：1、2、3、4
        sum += n;
    }
    println!("{sum}");             // 10
}
```

上面这段 Rust 代码做的事：`n` 依次是 1、2、3、4，每个都加进 `sum`。名单走完，循环自己停。`for` 的值是“没有值”，交不出什么来。答案一直在 `sum` 里。所以循环停下来以后，要用 `println!` 打印 `sum`。

第二遍用 `while`，每一圈开头先看条件：

```rust
fn main() {
    let mut sum = 0;
    let mut n = 1;
    while n <= 4 {                 // 手表：n 还没超过 4，就接着跑
        sum += n;
        n += 1;                    // 计数器得自己往前挪
    }
    println!("{sum}");             // 10
}
```

上面这段 Rust 代码做的事：这里得自己准备一个用来数数的变量 `n`，它叫计数器。`<=` 读作“小于或等于”。每一圈开头检查 `n <= 4`，每一圈末尾把 `n` 加 1。两件事都得自己写。

第三遍用 `loop`。它的值直接就是答案：

```rust
fn main() {
    let mut sum = 0;
    let mut n = 1;
    let total = loop {                 // 什么时候停，写在循环体里
        if n > 4 {                     // 跑的人自己判断：n 超过 4 就停
            break sum;                 // 停下，并把 sum 交出去
        }
        sum += n;
        n += 1;
    };
    println!("{total}");               // 10
}
```

上面这段 Rust 代码做的事：`while` 说的是“什么条件下接着跑”，就是 `n <= 4`。搬进 `loop` 里要反过来写，变成“什么条件下停”，就是 `n > 4`。第 5 行的 `if n > 4`，就是比喻里“自己看着办”的那个判断。条件一成立，就 `break sum`。循环的值直接就是答案，交给了 `total`（总和）。

三种写法，结果一样。`for` 最短，也最不容易出错。另外两种都得自己挪计数器，就是那句 `n += 1`。不写它，`while` 的条件就一直成立，循环停不下来。这种循环叫**死循环**。`loop` 本身没有条件，里面必须有一句 `break`，不然永远不停。这一章后面的“常见错误”里，带你看一次死循环。

所以选哪一种，看的是“什么时候停”：

- 走完一串东西，或者数够多少次就停：用 `for`。
- 停不停只看一个条件，而且每一圈开头都要检查一次：用 `while`。
- 想在循环体中间停下来，或者要把一个值带出去：用 `loop`。停的条件可以写在循环体的任何地方。

### 带值的 `break` 不能写在 `for` 里

前面“代码也能算出一个值”那一节说过，只有 `loop` 能带值出来。写在 `for` 里会怎样？下面是写错的代码，看它错在哪就行。想亲眼看报错，就把它换进 `hello` 项目的 `src/main.rs`，运行一次，看完把它换下来：

```rust,ignore
// Rust —— ❌ 想从 for 循环里带出一个值
fn main() {
    let scores = [72, 91, 88, 45];
    let first_low = for score in scores {
        if score < 60 {
            break score;             // for 的 break 后面不能带值
        }
    };
    println!("{first_low}");
}
```

`scores` 是“分数”。这段想找出第一个不及格的分数，交给 `first_low`（第一个低分）。编译器说：

```text
error[E0571]: `break` with value from a `for` loop
 --> src/main.rs:6:13
  |
4 |     let first_low = for score in scores {
  |                     ------------------- you can't `break` with a value in a `for` loop
5 |         if score < 60 {
6 |             break score;
  |             ^^^^^^^^^^^ can only break with a value inside `loop` or breakable block
```

按三处来看：

- **结论**（报错的第 1 行）：在一个 `for` 循环里，`break` 带了值。
- **地点**（报错的第 2 行）：`src/main.rs:6:13`，代码的第 6 行、第 13 个字符。数的时候，空格也算。没打第一行注释的话，行号减 1。
- **第一处记号**：报错里先摘出了代码的第 4 行 `let first_low = for score in scores {`。它下面那一排 `-`，指着 `for score in scores`。后面的英文是说“在 `for` 循环里，不能带值 `break`”。
- **第二处记号**：报错接着摘出了代码的第 6 行 `break score;`。它下面那一排 `^`，指着 `break score`。后面那句是说“带值的 `break` 只能用在 `loop` 里”。原文里的 `breakable block` 是另一种很少用的写法，这本书用不到。

为什么错：这是 Rust 定的规矩。`for` 循环按设计不交出值，所以它的 `break` 后面不许带东西。哪怕你手里有一个想交出去的值，也不行。想从循环里带一个值出去，就用 `loop`。

怎样改：把 `for` 换成 `loop`，再用一个变量 `index`（位置）记住走到哪儿了。下面的 `scores` 里保证有一个不及格的，所以不用管找不到的情况：

```rust
// Rust —— ✅ 要从循环里带出一个值，就用 loop
fn main() {
    let scores = [72, 91, 88, 45];
    let mut index = 0;
    let first_low = loop {
        if scores[index] < 60 {
            break scores[index];    // 找到了：它就是整个循环的值
        }
        index += 1;
    };
    println!("{first_low}");        // 45
}
```

上面这段 Rust 代码做的事：`index` 从 0 开始，它记的是“现在看到第几个”。每一轮先看 `scores[index]`。够 60 分，就不停，把 `index` 加 1，再看下一个。看到 `index` 是 3 时，`scores[3]` 是 45，小于 60。这时 `break scores[index]` 让循环停下，交出 45。所以打印 `45`。

***
## 进阶：这一章常见的三个错误

这一章的代码，卡住人的多半是三个小地方。下面一个一个看。

第 2 章说过，看报错只看三处。`error:` 开头的那一行是结论。`-->` 开头的那一行是地点。代码下面的箭头指出位置。

下面几段是写错的代码，看它错在哪就行。想亲眼看报错，就把它换进 `hello` 项目的 `src/main.rs`，运行一次，看完把它换下来，再换下一段。怎么进入 `hello` 文件夹，第 2 章讲过。抄的时候先把输入法切到英文，中文注释可以不打。编译没通过时，程序不会运行，屏幕上只有报错。报错里的行号，是把第一行注释算进去数的。你没打注释，行号各减 1。行号后面那个数是第几个字符，数的时候空格也算。

### 错误一：行尾的分号

前面定过规矩：要交出去的那一行不加分号，其余写完的句子末尾加分号。下面看两种写反的情况。

```rust,ignore
// Rust —— ❌ 函数说好交出一个 i32，要交出去的那一行却多写了分号
fn add(a: i32, b: i32) -> i32 {
    a + b;                // 这个分号让算出来的值交不出去了
}

fn main() {
    println!("{}", add(2, 3));
}
```

编译器报的错很长，只留最重要的几行：

```text
error[E0308]: mismatched types
 --> src/main.rs:2:27
  |
2 | fn add(a: i32, b: i32) -> i32 {
  |    ---                    ^^^ expected `i32`, found `()`
3 |     a + b;
  |          - help: remove this semicolon to return this value
```

按三处来看：

- **结论**（报错的第 1 行）：`mismatched types`，类型对不上。`E0308` 是这类错误的编号，不用背。
- **地点**（报错的第 2 行）：`src/main.rs:2:27`，代码的第 2 行。指的是 `-> i32` 里那个 `i32`。
- **箭头**（报错的最后三行）：`add` 下面那排 `---` 是说：这个函数最后一行没有可交的值。所以它只好交出 `()`。`^^^` 指着返回值的类型 `i32`，旁边写着 `expected i32, found ()`。要的是 `i32`，给的是“没有值”。第 3 行下面的小横线 `-` 指着分号。

为什么错：函数要交给外面的，是它最后一行算出的值。那一行不写分号，值才会交出去。这里写了分号。按规矩，这一句的值就不再往下交。函数只好交出“没有值”，也就是 `()`。可函数说好了要交一个 `i32`。对不上。

怎样改：编译器已经说了，`help: remove this semicolon to return this value`。把分号删掉，就能交出这个值。删掉以后运行，打印 `5`。

再看另一种写反的：一句普通的代码写完了，却忘了分号。

```rust,ignore
// Rust —— ❌ 第 3 行末尾漏了分号
fn main() {
    let sum = 1 + 2
    println!("{sum}");
}
```

```text
error: expected `;`, found `println`
 --> src/main.rs:3:20
  |
3 |     let sum = 1 + 2
  |                    ^ help: add `;` here
4 |     println!("{sum}");
  |     ------- unexpected token
```

为什么错：`let sum = 1 + 2` 这一句已经写完了。它不是要交出去的值，它是把 3 存进 `sum`。按规矩，句末必须加分号。结论那行的意思是：我在等一个分号，却等到了 `println`。箭头指着代码第 3 行的末尾。旁边的 `help` 是说：在这儿补一个分号就行。最后一行的 `unexpected token` 是“不该在这时候出现的东西”，指的就是那个早到的 `println`。

记住两句：编译器说 `expected ;`，是漏了分号。报错里 `found` 后面跟着 `()`，多半是多了分号。

### 错误二：循环停不下来

有的错编译器拦不住。循环停不下来就是一种。程序跑起来了，却一直不结束。这就是前面说的死循环。下面亲眼看一次。

**第一步：换成停不下来的代码。** 先把输入法切到英文。把 `hello` 项目里的 `src/main.rs` 整个换成下面这样，中文注释可以不打。这是一个 `while` 循环，本想打印 3、2、1。它也是写错的代码。别的段可以只看，这一段一定要亲自运行一次：停不下来的样子，只有看到才明白。

```rust,ignore
// Rust —— ⚠️ 这个循环停不下来
fn main() {
    let mut n = 3;
    while n > 0 {
        println!("{n}");      // 一遍又一遍地打印 3
    }
    println!("done");         // 第 7 行：循环停了，才轮到它
}
```

`done` 是“做完了”。逐行说明。下面的行号，是把第一行注释算进去的。第 3 行，`n` 从 3 开始。第 4 行，只要 `n` 大于 0，就接着转。第 5 行，打印 `n`。

**第二步：运行。** 在 `hello` 文件夹里运行 `cargo run`：

```bash
$ cargo run
    Compiling hello v0.1.0 (C:\Users\you\hello)
     Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.31s
      Running `target\debug\hello.exe`
3
3
…
```

屏幕上不停地冒出 `3`，一行一个。它不会自己停。按住 Ctrl 键，再按一下 C 键，然后都松开。程序就被强制停下了。一般会看到一个 `^C`。它表示你刚按的 Ctrl+C。然后回到提示符。开头三行英文是 cargo 编译时打印的。路径和时间，你的电脑上会不一样。

**哪里错了：** 循环里没有一句让 `n` 变小。`n` 一直是 3，`n > 0` 一直成立，循环就永远转下去。

**第三步：改好再运行。** 在第 5 行后面加一句 `n -= 1;`。`-=` 的意思是“减去”，和 `n = n - 1` 一样。改完是这样：

```rust
// Rust —— ✅ 每一圈让 n 减 1，转三圈就停
fn main() {
    let mut n = 3;
    while n > 0 {
        println!("{n}");
        n -= 1;              // 别忘了让 n 往前走
    }
    println!("done");        // 3、2、1、done —— 每行一个
}
```

再运行 `cargo run`，打印 `3`、`2`、`1`、`done`，程序自己结束。

死循环还有另一种样子：循环里没有打印，屏幕上什么都没有，程序就一直待在那里，不结束。以后运行一个程序，发现它停不下来，先想两件事。循环里管“停”的那个变量，是不是忘记改了？改的方向，是不是写反了？比如该减却写成了加。然后在终端里按 Ctrl+C，把它停下。按了还停不下来，就用第 2 章的办法。按 Ctrl+Shift+Esc 打开任务管理器。找到 `hello.exe`，点“结束任务”。

### 错误三：范围的两头，含不含末尾

范围有两种写法，差一个等号。`0..5` 是 0、1、2、3、4，**不含** 5。`0..=5` 是 0、1、2、3、4、5，**含** 5。前面说过。可写的时候很容易顺手写错。这种错编译器不报，程序会跑起来，只是结果少一个，或者跑到一半停下。

最容易看出问题的地方，是用范围按下标去取数组里的东西。数组的下标从 0 开始，到“长度减 1”为止。`cart` 有 3 件东西，下标最大是 2。所以范围要写 `0..cart.len()`，不加等号，正好。多写了等号会怎样？下标会走到 3。3 已经超出了最后一个，那里没有东西可取。这种事叫**越界**。下面是写错的代码，看它错在哪就行。想亲眼看报错，就把它换进 `hello` 项目的 `src/main.rs`，运行一次，看完把它换下来，再换下一段：

```rust,ignore
// Rust —— ❌ 0..=cart.len() 多走了一步
fn main() {
    let cart = ["apple", "bread", "milk"];
    for i in 0..=cart.len() {         // cart.len() 是 3，可下标 3 已经越界
        println!("{i} {}", cart[i]);
    }
}
```

这次编译能通过，程序也跑起来了。可它跑到一半停下了，屏幕上是：

```text
0 apple
1 bread
2 milk

thread 'main' panicked at src/main.rs:5:28:
index out of bounds: the len is 3 but the index is 3
```

`thread 'main' panicked` 的意思是：名叫 `main` 的线程崩了。`thread` 是“线程”，第 2 章讲过，它是进程里真正干活的那个。`main` 是你的程序一开始就在跑的那一个。`panicked` 是“崩了”。Rust 把程序崩溃叫 **panic**，第 3 章说过。后面那句是说：长度是 3，下标却是 3。`cart` 只有 3 件东西，下标到 2 为止。下标 3 超出了最后一个，没有东西可取，这就叫越界，程序只好停下。书上只抄了这几行。你屏幕上的样子可能是 `thread 'main' (12345) panicked at …`，`main` 后面多一对括号，里面一个数字，每次都不一样。再后面还有两行英文，先不用管。

为什么错：`0..=cart.len()` 里，`cart.len()` 是 3。多了一个等号，范围就多走一步，走到了 3。

怎样改：按下标取东西，范围写 `0..cart.len()`，不加等号。这样 `i` 是 0、1、2，正好对上。

两种写法再记一遍，别弄反：`0..3` 是 0、1、2，不含 3。`0..=3` 是 0、1、2、3，含 3。前面“只重复 3 次”写的是 `0..3`，走 0、1、2 三步，正好三步。想按下标走遍 `cart`，下标是 0、1、2，所以写 `0..cart.len()`。

最后，把 `hello` 项目里的 `main.rs` 改回去。`main` 里只留原来那一行 `println!("Hello, world!");`。

---

## 练习

<details>
<summary><strong>🏋️ 练习：用 `match` 写 FizzBuzz</strong>（点击展开）</summary>

**挑战**：打印 1 到 20，每行一个数字，按 FizzBuzz 的规则：是 3 的倍数就打印 `Fizz`，是 5 的倍数就打印 `Buzz`，两者都是就打印 `FizzBuzz`，其余的数字照原样打印。

提示：`%` 是取余数，`n % 3` 就是 `n` 除以 3 剩下的数；余数是 0，说明能整除。

1. 遍历 `1..=20`，对一对值 `(n % 3, n % 5)` 做一次 `match`。这一对值叫元组（tuple）。每个分支同时比较两部分：`(0, 0)` 表示两个余数都是 0，`_` 能对上任何值。
2. 让 `match` 产出一个 `String`，再把它打印出来。

<details>
<summary>🔑 参考答案</summary>

```rust
fn main() {
    for n in 1..=20 {
        let line = match (n % 3, n % 5) {
            (0, 0) => String::from("FizzBuzz"),   // 同时被 3 和 5 整除
            (0, _) => String::from("Fizz"),       // 只被 3 整除：`_` 能对上任何余数
            (_, 0) => String::from("Buzz"),       // 只被 5 整除
            _ => n.to_string(),                   // 其余情况：把这个数字变成文字
        };
        println!("{line}");
    }
}
```

**关键要点**：`match` 是表达式，所以每个分支直接给出要打印的那一行。分支是按顺序试的，所以 `(0, 0)` 必须排在 `(0, _)` 前面，因为 15 的倍数也能对上 `(0, _)`。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：一直加，直到碰到哨兵值</strong>（点击展开）</summary>

**挑战**：写一个函数 `fn sum_until(numbers: &[i32], sentinel: i32) -> i32`，它从左边开始把数字一个个加起来，碰到第一个等于 `sentinel` 的数字就停下，返回它前面那些数字的和。`sentinel` 叫哨兵值，意思是“到这里停”。

1. 用 `loop`，并用一个带着总和的 `break` 跳出循环。
2. 用一个 `mut` 变量记住当前的位置，用 `numbers[index]` 读出每个数字。你可以假设哨兵值一定在列表里；如果不在，下标会越过末尾，程序会崩溃（panic）。

<details>
<summary>🔑 参考答案</summary>

```rust
fn sum_until(numbers: &[i32], sentinel: i32) -> i32 {
    let mut total = 0;
    let mut index = 0;
    loop {
        let current = numbers[index];
        if current == sentinel {
            break total;                  // 循环的值就是总和
        }
        total += current;
        index += 1;
    }
}

fn main() {
    println!("{}", sum_until(&[4, 8, 15, 0, 16, 23], 0));   // 27
    println!("{}", sum_until(&[5, -1, 5, -1], -1));         // 5
}
```

**关键要点**：当出口在循环体中间，而你想从循环里带出一个值时，`loop` 配上 `break value` 就是顺手的工具：`break total` 既结束循环，又让 `total` 成为它的值。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：找出第一个不及格的分数</strong>（点击展开）</summary>

**挑战**：一张成绩单里放着几个分数，60 分算及格。找出第一个不及格的分数，报告它在第几个位置、多少分。全部及格，就报告 `all passed`（全部及格）。

1. 先把输入法切到英文。打开 `hello` 项目。提示符的最后要是 `hello`。把 `src/main.rs` 换成下面的骨架，中文注释可以不打。把两处 `/*  */` 换成真正的代码。`/*  */` 是一个空位：整个删掉，把代码写在原来的地方。

```rust,ignore
fn main() {
    let scores = [91, 78, 55, 84, 40];
    let mut result = String::from("all passed");   // 先假定全部及格
    for i in 0..scores.len() {                     // 按下标走一遍
        /*  */ {                                   // ① 如果 scores[i] 小于 60
            // ② 把 result 改成一个 String，形如 "index 2: 55"
            result = /*  */;
            break;                                 // 只找第一个：后面的不再看
        }
    }
    println!("{result}");
}
```

2. `scores` 是“分数”，`result` 是“结果”，`i` 是“位置”，从 0 数起。输出里的 `index` 也是“位置”的意思，说的就是 `i`。提示。① 想一想：这个分数小于 60，就是不及格。用 `if` 写出这个条件。② 写 `format!("index {i}: {}", scores[i])`。`format!` 第 3 章讲过：它像 `println!`，但不打印，而是把拼好的话当作一个 `String` 交给你。
3. `result` 要改，所以第 3 行写了 `mut`。运行 `cargo run`，应该只打印一行：`index 2: 55`。位置从 0 数起，所以第 3 个分数 55，它的位置是 2。后面的 84 和 40，根本没被看一眼。
4. 把 `scores` 换成 `[100, 60, 73]`，再运行，应该打印 `all passed`。

<details>
<summary>🔑 参考答案</summary>

```rust
fn main() {
    let scores = [91, 78, 55, 84, 40];
    let mut result = String::from("all passed");   // 先假定全部及格
    for i in 0..scores.len() {                     // 按下标走一遍
        if scores[i] < 60 {
            result = format!("index {i}: {}", scores[i]);
            break;                                 // 只找第一个：后面的不再看
        }
    }
    println!("{result}");                          // index 2: 55
}
```

**关键要点**：`break` 之后，循环里剩下的元素不再被检查。这就是“只找第一个”。这里用 `for` 加一个先准备好的 `result`。前面“带值的 `break` 不能写在 `for` 里”那一节说过，想从循环里带出一个值，就用 `loop`。两种写法都行。用 `for`，结果先放进 `result`。用 `loop`，结果由 `break` 直接带出去。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：失败了就再试一次，最多五次</strong>（点击展开）</summary>

**挑战**：往一个网络不好的地方发一条消息。失败了要再发一次，但最多试五次。为了练习，先假装总是第 3 次才成功。写一个循环照着这个规矩试，最后报告结果。

1. 把 `hello` 项目里的 `src/main.rs` 换成下面的骨架，中文注释可以不打。把两处 `/*  */` 换成真正的代码。两处后面都已经有了分号。

```rust,ignore
fn main() {
    let mut attempt = 0;                // 已经试了几次
    let report = loop {
        attempt += 1;                   // 开始第 attempt 次尝试
        if attempt == 3 {               // 假装第 3 次才成功
            /*  */;                     // ① 带出一句话，形如 "ok after 3 attempts"
        }
        if attempt == 5 { /*  */; }     // ② 试满 5 次还没成功：把 "gave up" 这个结果带出去
    };
    println!("{report}");               // ok after 3 attempts
}
```

2. `attempt` 是“第几次尝试”，`report` 是“报告”。`ok after 3 attempts` 是“试了 3 次，成功了”。`gave up` 是“放弃了”。提示。① 写 `break format!("ok after {attempt} attempts")`。② 照着 ① 的样子写：先 `break`，后面跟一个值。为什么不能直接写 `"gave up"`？因为两个出口要交同一种类型的值。① 交出来的是 `String`。`"gave up"` 本身还不是 `String`，第 7 章会讲为什么。用 `String::from(…)` 把它包起来，它才是 `String`。
3. 这个 `loop` 有两个出口。两个出口带出的值都是 `String`，类型一样，所以整个 `loop` 的值就是一个 `String`。
4. 运行 `cargo run`，应该只打印一行：`ok after 3 attempts`。
5. 把第 5 行的 `attempt == 3` 改成 `attempt == 33`，再运行。这次试满五次也没成功，打印 `gave up`。

<details>
<summary>🔑 参考答案</summary>

```rust
fn main() {
    let mut attempt = 0;                // 已经试了几次
    let report = loop {
        attempt += 1;                   // 开始第 attempt 次尝试
        if attempt == 3 {               // 假装第 3 次才成功
            break format!("ok after {attempt} attempts");
        }
        if attempt == 5 { break String::from("gave up"); }   // 试满 5 次还没成功
    };
    println!("{report}");               // ok after 3 attempts
}
```

**关键要点**：“没成功就再来一圈，成功了还要把结果带出去”，这种事用 `loop` 最顺手。出口想放在循环体的哪里都行，结果由带值的 `break` 交出去。

</details>
</details>

***
