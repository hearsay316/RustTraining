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

// fn broken(a: i32, b: i32) -> i32 { a + b; }   // ❌ error[E0308]: mismatched types（类型不匹配：expected `i32`, found `()` —— 要的是 i32，得到的是“没有值”）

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
    // if count { }                    // ❌ error[E0308]: mismatched types（类型不匹配：expected `bool`, found integer —— 要的是 bool，给的是整数）
    if count != 0 {
        println!("count is not zero");
    }
    let name = "";
    // if name { }                     // ❌ error[E0308]: mismatched types（类型不匹配：expected `bool`, found `&str` —— 要的是 bool，给的是一段文字）
    if !name.is_empty() {
        println!("name is set");
    }
    let email: Option<String> = None;  // `null` 在 Rust 里换成 `Option`（第 6 章会讲）
    // if email { }                    // ❌ error[E0308]: mismatched types（类型不匹配：expected `bool`, found `Option<String>` —— Option 自己不是 bool）
    if email.is_some() {
        println!("email is set");
    }
    let cart: Vec<String> = Vec::new();
    // if cart { }                     // ❌ error[E0308]: mismatched types（类型不匹配：expected `bool`, found `Vec<String>` —— Vec 自己不是 bool）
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

### `switch` 掉进下一个情况，`match` 不会

> **📖 名词解释**（这一节的词）
> - **`case` 和 `default`**：`switch` 里的“情况”和“其他情况”。`case` 后面写要比对的值；`default` 是“哪个值都对不上就走这里”，相当于 `match` 里的 `_`。
> - **贯穿（fall-through）**：`switch` 里某个情况跑完了，却没有遇到 `break`，程序接着跑进下一个情况。有时是你故意的，有时是忘了写 `break`。

上面只看了 Rust 的 `match`。`switch` 最容易出事的地方，要亲眼看一段 JavaScript 代码才知道。下面的函数按星期的缩写，返回这一天是一周里的哪一段。

```js
// JavaScript —— switch 里忘写 break，程序会接着跑进下一个 case
function dayType(day) {
  let type = "";
  switch (day) {
    case "Sat":               // 下面什么都不写：故意让它掉到下一行，和 "Sun" 共用代码
    case "Sun":
      type = "weekend";
      break;
    case "Mon":
      type = "start of week"; // 这里忘了写 break
    case "Tue":
    case "Wed":
    case "Thu":
      type = "midweek";
      break;
    case "Fri":
      type = "almost weekend";
      break;
    default:
      type = "unknown";
  }
  return type;
}
console.log(dayType("Sat"), dayType("Mon"), dayType("Fri"), dayType("Friday"));
// weekend midweek almost weekend unknown
```

上面这段 JavaScript 代码做的事：函数 `dayType` 收一个星期的缩写 `day`（`"Sat"` 是 Saturday，星期六），先声明一个变量 `type`，内容是空字符串 `""`，准备装结果。`switch (day)` 拿这个缩写从上往下和每个 `case` 后面的值比。`"Sat"` 对上了第一个 `case`，可这个 `case` 下面什么都没写，程序就掉进下一行，和 `"Sun"` 共用一段代码：把 `type` 设成 `"weekend"`，然后 `break`，离开整个 `switch`。这是故意的贯穿，用来把几个情况并成一组。`"Mon"` 那一段出了事：把 `type` 设成 `"start of week"` 以后忘了写 `break`，程序接着掉进 `"Tue"` 那一段，把 `type` 改成了 `"midweek"`。所以最后一行打印的是 `weekend midweek almost weekend unknown`：星期一被算成了一周中间，程序却没有任何提示。最后的 `"unknown"` 是因为 `"Friday"` 这个完整的拼法和哪个 `case` 都对不上，走了 `default`。

```rust
// Rust —— match 的分支各管各的：没有 break，也不会掉进下一个分支
fn day_type(day: &str) -> &str {
    match day {
        "Sat" | "Sun" => "weekend",   // 想把几个情况并在一起，就用 `|` 明明白白写出来
        "Mon" => "start of week",
        "Tue" | "Wed" | "Thu" => "midweek",
        "Fri" => "almost weekend",
        _ => "unknown",
    }
}

fn main() {
    for day in ["Sat", "Mon", "Fri", "Friday"] {
        println!("{}: {}", day, day_type(day));
        // Sat: weekend、Mon: start of week、Fri: almost weekend、Friday: unknown —— 每行一个
    }
}
```

上面这段 Rust 代码做的事：`day_type` 用 `match` 做同一件事，参数 `day` 的类型 `&str` 是一段借来的文字。`"Sat" | "Sun"` 把两个情况并在一起，对上其中任何一个都返回 `"weekend"`；`"Tue" | "Wed" | "Thu"` 也一样。其余每个分支各管各的，分支之间用逗号隔开，不存在“掉进下一个分支”这回事。`_ => "unknown"` 相当于 `default`。`main` 用 `for` 循环把四个输入各试一遍，星期一这次是对的：打印的是 `Mon: start of week`。

这就是前面比喻里那排没装挡板的滑道：包裹滑进一个格子，没人喊停，就接着滑进下一个格子。对照下来有两点不同。第一，在 `switch` 里，“故意让它掉下去”和“忘了写 `break`”都只是少写了一句 `break`，语言不区分这两种情况，读代码的人只能靠猜；在 `match` 里，合并几个情况只能用 `|` 明明白白写出来。第二，`switch` 自己没有值，所以 JavaScript 要先声明 `type`，再在每个情况里给它赋值，最后 `return type;`；`match` 自己就是值，分支里直接写结果。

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

JavaScript 有两种常用的 `for` 循环：一种数着转，一种叫 `for…of`，直接把值一个一个拿出来。Rust 只有一种 `for` 循环，凡是能逐个取值的东西它都能用：数组、`Vec`（可以增减的列表）、范围、字典（map，按键查值的表）。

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

上面这段 Rust 代码做的事：第一个循环 `for item in cart` 对应 JavaScript 的 `for…of`：`in` 后面放要遍历的东西，每一轮把一个元素交给 `item`。第二个循环对应数着转的循环：`in` 后面放一个范围 `0..cart.len()`（`cart.len()` 是数组的长度，相当于 JavaScript 的 `cart.length`），`i` 依次取 0、1、2。两次的输出和 JavaScript 那段完全一样。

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

### 倒着数、隔着数、只重复几次

JavaScript 的三段式循环，改一改括号里的三段，就能倒着数、隔着数，或者只是重复几次。Rust 没有三段式，这些花样都写在范围上。

```js
// JavaScript —— 三段式循环的几种常见写法
for (let i = 5; i > 0; i--) {
  console.log(`launch in ${i}`);     // launch in 5、4、3、2、1 —— 每行一个
}
for (let i = 0; i < 10; i += 3) {
  console.log(i);                    // 0、3、6、9 —— 每行一个
}
for (let i = 0; i < 3; i++) {        // 只是想重复 3 次，可 i 不声明不行
  console.log("beep");               // beep、beep、beep —— 每行一个
}
```

上面这段 JavaScript 代码做的事：第一个循环是倒着数的。`i` 从 5 开始，只要大于 0 就接着转，每转完一圈 `i--` 把 `i` 减 1，所以打印出 `launch in 5` 一直到 `launch in 1`（launch 是“发射”的意思，像火箭发射前的倒数）。用反引号包起来的字符串叫模板字符串，`${i}` 的位置会被换成变量 `i` 的值。第二个循环的第三段是 `i += 3`，所以 `i` 依次是 0、3、6、9。第三个循环只是想把 `beep` 打印三遍，根本用不到 `i`，可三段式循环非得声明它不可。

```rust
// Rust —— 范围本身就能倒着数、隔着数；用不到计数器就写 `_`
fn main() {
    for i in (1..=5).rev() {         // rev：把范围倒过来走。括号不能省
        println!("launch in {i}");   // launch in 5、4、3、2、1 —— 每行一个
    }
    for i in (0..10).step_by(3) {    // step_by：每 3 个数取一个
        println!("{i}");             // 0、3、6、9 —— 每行一个
    }
    for _ in 0..3 {                  // 只重复 3 次：计数器用不到，就写 `_`
        println!("beep");            // beep、beep、beep —— 每行一个
    }
    // for i in 1..=5.rev() { }     // ❌ error[E0689]: can't call method `rev` on type `{integer}`（要对范围调用 rev，得先用括号把范围包起来）
}
```

上面这段 Rust 代码做的事：三个 `for` 循环和 JavaScript 那三个一一对应，输出也一样。倒着数写 `(1..=5).rev()`：`rev` 是“倒过来”（reverse）的缩写，它让范围从 5 走到 1。隔着数写 `(0..10).step_by(3)`。第三个循环写 `for _ in 0..3`：计数器用不到，就写 `_`，意思是“这里会有一个数，但我不关心它是几”。

`rev` 和 `step_by` 都是加在范围后面的方法，调用它们之前要先用括号把范围包起来。最后一行注释里就是忘了括号的样子：编译器以为你想对数字 `5` 调用 `rev`，可整数上没有这个方法，于是报 `E0689`。

JavaScript 还有两种和循环沾边的写法，Rust 没有直接对应的东西。`forEach` 是把一个函数交给数组，让它对每个元素调用一次；Rust 里干这种活的是迭代器方法（迭代器是让 `for` 循环一个一个拿到东西的那套办法），第 12 章讲。`for…in` 是挨个走一个对象的字段名；Rust 的结构体不能这样走，第 5 章讲字典时，会看到怎样把键和值一对一对地走一遍。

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

### 在套着的循环里找东西：标签加上带值的 `break`

把这一节学的东西合起来用一次：两层循环套在一起，在最里层找到了要找的东西，要让所有循环一起停下，还要把找到的结果带出来。

```js
// JavaScript —— 在两层循环里找第一个等于 6 的乘积，找到就一起跳出
let found = null;                       // 先准备一个变量，等着装结果；null 表示“现在还没有值”
outer: for (let a = 1; a <= 5; a++) {
  for (let b = 1; b <= 5; b++) {
    if (a * b === 6) {
      found = `${a} x ${b}`;
      break outer;                      // 两层循环一起结束
    }
  }
}
console.log(found);                     // 2 x 3
```

上面这段 JavaScript 代码做的事：循环前面的 `outer:` 是给外层循环起的标签（outer 是“外层”的意思）。外层让 `a` 从 1 数到 5，里层让 `b` 从 1 数到 5，所以每一对 `a` 和 `b` 的乘积都会被算到。哪个乘积正好等于 6，就做两件事：把模板字符串 `${a} x ${b}` 的结果（比如 `2 x 3`）存进早就准备好的变量 `found`；然后执行 `break outer;`。`break` 后面写的是标签，所以停下的不是里层循环，而是带着这个标签的外层循环，里层自然也跟着停了。所以打印 `2 x 3`，而另一个乘积也等于 6 的组合 `3 x 2` 根本没轮到。

```rust
// Rust —— 给 loop 起标签：从最里层的循环直接把结果交给最外面
fn main() {
    let found = 'search: loop {                      // 整个 loop 的值交给 found
        for a in 1..=5 {
            for b in 1..=5 {
                if a * b == 6 {
                    break 'search format!("{a} x {b}");   // 找到了：带着结果，三层一起结束
                }
            }
        }
        break 'search String::from("not found");     // 两层 for 都走完了还没找到：也得停下来
    };
    println!("{found}");                             // 2 x 3
}
```

上面这段 Rust 代码做的事：最外面是一个 `loop`，标签是 `'search`（search 是“查找”的意思）。里面两层 `for` 同样把每一对 `a` 和 `b` 的乘积算了一遍。算到 `a * b == 6` 时执行 `break 'search format!("{a} x {b}")`，它做了两件事：让带着 `'search` 标签的循环结束；把 `format!` 拼出来的那句话当作这个循环的值交出去。这个值直接交给了变量 `found`，不用像 JavaScript 那样先声明一个变量、再进循环里给它赋值。最后那句 `break 'search String::from("not found");` 是给“找不到”准备的：两层 `for` 都走完了还没有停下，就轮到它让 `loop` 停下，交出 `"not found"`。

带值的 `break` 只能结束 `loop`。所以想从套着的循环里直接把一个结果带出去，办法是固定的三步：把它们包在一个 `loop` 里，给这个 `loop` 起标签，然后写 `break '标签 值`。再前面 `'outer: for` 那个例子里，外层是带标签的 `for`：它的 `break` 后面不能带值，因为 `for` 不产出值。

### 常见错误

这一章的报错，多半出在两件事上：把只有 `loop` 才有的本事用到了别的循环上，以及把 `if` 当成值来用时，两个分支给的值类型不一样。

**错误一：在 `for` 循环里写带值的 `break`。**

```rust,ignore
// Rust —— ❌ 想从 for 循环里带出一个值
fn main() {
    let scores = [72, 91, 88, 45];
    let first_low = for score in scores {
        if score < 60 {
            break score;
        }
    };
    println!("{first_low}");
}
```

```text
error[E0571]: `break` with value from a `for` loop
 --> src/main.rs:6:13
  |
4 |     let first_low = for score in scores {
  |                     ------------------- you can't `break` with a value in a `for` loop
5 |         if score < 60 {
6 |             break score;
  |             ^^^^^^^^^^^ can only break with a value inside `loop` or breakable block
  |
help: use `break` on its own without a value inside this `for` loop
  |
6 -             break score;
6 +             break;
  |
```

只看两处记号。第一处在 `for score in scores` 下面，说的是“在 `for` 循环里不能带值 `break`”；第二处在 `break score;` 下面，说的是“带值的 `break` 只能用在 `loop` 里”（原文里的 breakable block 是另一种很少用的写法，这本书用不到）。编译器接着还会报第二个错（`E0277`），书上没有抄：`first_low` 拿到的是 `()`，而 `()` 没法用 `{}` 打印。把第一个改掉，它也跟着消失。

为什么错：前面说过，只有 `loop` 能产出值。原因是 `loop` 不会自己停下来，想让它结束并且产出一个值，只有 `break 值` 这一条路；而 `for` 循环走完最后一个元素会自己停下来，停下来的那一刻手里没有值可交，所以编译器干脆不许它的 `break` 带值。改法是把 `for` 换成 `loop`，自己用一个变量记住走到哪儿了：

```rust
// Rust —— ✅ 要从循环里带出一个值，就用 loop（这里保证一定找得到）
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

如果不需要把值带出去，只是想在第一个不及格的分数上停下来做点事，那就用普通的 `for` 循环：把要做的事写进循环体，找到以后写一句 `break;`，不要把整个循环赋给变量。编译器的 `help` 下面画的，就是把 `break score;` 换成 `break;`。

**错误二：`if` 的两个分支给出了不同类型的值。**

```rust,ignore
// Rust —— ❌ if 的两个分支给出了不同类型的值
fn main() {
    let total = 60;
    let fee = if total >= 50 { 0 } else { "5 yuan" };
    println!("{fee}");
}
```

```text
error[E0308]: `if` and `else` have incompatible types
 --> src/main.rs:4:43
  |
4 |     let fee = if total >= 50 { 0 } else { "5 yuan" };
  |                                -          ^^^^^^^^ expected integer, found `&str`
  |                                |
  |                                expected because of this
```

第一行 `if` and `else` have incompatible types 是结论：`if` 和 `else` 给出的类型对不上。往下有两个记号。一排 `^` 指着 `"5 yuan"`，同一行后面写着 expected integer、found `&str`，意思是“要的是整数，给的是一段文字”。另一个是 `0` 下面那一小横 `-`，它下面的 expected because of this 是在说“要的是整数，就是因为这个 `0`”：`if` 分支先给出了整数 `0`，这整个 `if` / `else` 的值就被定成了整数，`else` 分支也必须给整数。

为什么错：`let fee = if … else …;` 是把整个 `if` / `else` 当成一个值交给 `fee`，而一个变量只能有一种类型，所以各个分支给出的值必须是同一种类型。同样的道理，只要分支里给出了一个值，把 `if` 当成值来用时就不能少了 `else`：少了的话，条件不成立的时候没有值可交，编译器会报 `E0317`（`if` may be missing an `else` clause，意思是“这个 `if` 可能少了一个 `else`”）。改法是让两边统一：

```rust
// Rust —— ✅ 同一个 if 的各个分支，给出同一种类型的值
fn main() {
    let total = 60;
    let fee = if total >= 50 { 0 } else { 5 };                 // 两边都是整数
    let label = if total >= 50 { "free" } else { "5 yuan" };   // 两边都是文字
    println!("{fee} {label}");                                // 0 free
}
```

### 深入一点：三种循环可以互相改写

> **💡 生活比喻**
> 三种循环，是三种“什么时候停”的约定。`for` 像照着名单点名：最后一个名字点完了，自然就停，停不停只看名单。`while` 像每圈开跑前看一眼手表：到点了就停，看表的时刻是固定的，就是每一圈的开头。`loop` 像教练说“一直跑，直到我叫停”：什么时候停、为什么停，全由跑的人自己判断；而且停下来的时候，他可以带回一句话，比如“我跑了 12 圈”。
>
> 对应到程序里：名单是 `for` 后面的范围或数组；看手表是 `while` 后面的条件；教练叫停是 `break`，带回的那句话是 `break` 后面的值，也就是整个循环的值。

> **📖 名词解释**（这一节的词）
> - **死循环（infinite loop）**：永远停不下来的循环。多数时候是写错了，比如忘了让计数器加 1；故意写的死循环就是 `loop { … }`，所以里面一定要有一句在某个条件下会执行的 `break`（在函数里写 `return` 也行：它离开的是整个函数，循环自然也停了）。

前面三种循环是分开讲的。其实同一件事，三种循环都能做，结果一模一样。下面把 1 到 4 加起来，写了三遍：

```rust
// Rust —— 同一件事（把 1 到 4 加起来）的三种写法
fn sum_for() -> i32 {
    let mut sum = 0;
    for n in 1..=4 {               // for：数完了自然停
        sum += n;
    }
    sum
}

fn sum_while() -> i32 {
    let mut sum = 0;
    let mut n = 1;
    while n <= 4 {                 // while：每一圈开头先检查条件
        sum += n;
        n += 1;                    // 计数器得自己往前挪
    }
    sum
}

fn sum_loop() -> i32 {
    let mut sum = 0;
    let mut n = 1;
    loop {                         // loop：什么时候停、停的时候交出什么，都写在循环体里
        if n > 4 {
            break sum;             // 循环的值就是这个函数的返回值
        }
        sum += n;
        n += 1;
    }
}

fn main() {
    println!("{} {} {}", sum_for(), sum_while(), sum_loop());   // 10 10 10
}
```

上面这段 Rust 代码做的事：三个函数算的都是 1 + 2 + 3 + 4，都交出 10。`sum_for` 把“数到 4 为止”和“每圈把 `n` 加 1”都交给了范围 `1..=4`。`sum_while` 自己准备了一个计数器 `n`：每一圈开头检查 `n <= 4`，每一圈末尾把 `n` 加 1。`sum_loop` 把 `while` 后面的条件搬进了循环体。`while` 说的是“什么条件下接着转”，搬进来要反过来写成“什么条件下停”，也就是 `if n > 4 { break sum; }`，并且顺手让 `break` 把总和带了出去。这个 `loop` 是函数的最后一个表达式，它的值就是函数的返回值，所以不用再写一句 `sum`。

三种写法里，`for` 最短，也最不容易出错。另外两种都得自己挪计数器：少写一句 `n += 1`，条件就永远成立，程序就成了死循环，只能手动关掉。

所以选哪一种，看的是“什么时候停”：

- 走完一串东西，或者数够多少次就停：用 `for`。
- 停不停只看一个条件，而且每一圈开头都要检查一次：用 `while`。
- 出口在循环体的中间，或者要把一个值带出去：用 `loop`，需要时给 `break` 带上值。

前面说过 Rust 没有 `do…while`，要用 `loop` 来改写，道理和 `sum_loop` 一样：先干活，把检查放到循环体的末尾，反过来写成 `if !condition { break; }`，条件不成立就 `break`。

什么时候不该用 `loop`？只是把每个元素看一遍的时候，别把它硬拆成 `loop` 加一个记位置的变量。那样写出来的代码更长，还得自己提防两件事：忘记给位置加 1，位置越过末尾。能用 `for` 就用 `for`，等真的需要从循环体中间带一个值出来，再换成 `loop`。

### 速查表：JavaScript 和 Rust 里的控制流

| 想做的事 | JavaScript | Rust |
|---|---|---|
| 定义函数 | `function f(a, b) { … }` 或 `(a, b) => …` | `fn f(a: i32, b: i32) -> i32 { … }` |
| 交出返回值 | `return x;` | `x`（最后一个表达式，不加分号）；只有提前离开才写 `return x;` |
| 条件判断 | `if (cond) { … } else { … }` | `if cond { … } else { … }`，`cond` 必须是 `bool` |
| 在两个值里选一个 | `cond ? a : b` | `if cond { a } else { b }` |
| 按情况分支 | `switch (x) { case …: …; break; }` | `match x { 模式 => 值, }` |
| 把几个情况并成一组 | 几个 `case` 叠在一起，中间不写 `break` | `"a" \| "b" => …` |
| 重复固定次数 | `for (let i = 0; i < n; i++) { … }` | `for i in 0..n { … }`；用不到 `i` 就写 `for _ in 0..n` |
| 遍历数组 | `for (const x of xs) { … }` | `for x in xs { … }` |
| 按下标遍历 | `for (let i = 0; i < xs.length; i++) { … }` | `for i in 0..xs.len() { … }` |
| 条件成立就一直循环 | `while (cond) { … }` | `while cond { … }` |
| 无限循环 | `for (;;) { … }` 或 `while (true) { … }` | `loop { … }` |
| 先做一轮再检查 | `do { … } while (cond);` | `loop { …; if !cond { break; } }` |
| 结束循环 / 进入下一轮 | `break;` / `continue;` | `break;` / `continue;` |
| 结束外层循环 | `outer: …` 加 `break outer;` | `'outer: …` 加 `break 'outer;` |
| 带着一个值结束循环 | 循环前先声明变量，循环里赋值，再 `break` | `break 值;`，只能用在 `loop` 里 |

> 📌 **另请参阅：** [第 6 章 — 枚举与模式匹配](ch06-enums-and-pattern-matching.md) 完整讲解 `match` 和 `Option`；[第 12 章 — 闭包和迭代器](ch12-closures-and-iterators.md) 讲迭代器链怎样代替许多循环。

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

**挑战**：写一个函数 `fn sum_until(numbers: &[i32], sentinel: i32) -> i32`，它从左边开始把数字一个个加起来，碰到第一个等于 `sentinel` 的数字就停下，返回它前面那些数字的和。`sentinel` 叫哨兵值，意思是“到这里停”。参数里的 `&[i32]` 叫切片（slice），可以当成“借来的一列整数”（第 5 章会讲）；调用时在列表前面加 `&`，比如 `sum_until(&[4, 8, 15], 0)`。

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

**挑战**：一张成绩单里放着几个分数，60 分算及格。找出第一个不及格的分数，报告它的下标和分数；全部及格就报告 `all passed`。

1. 写 `fn first_failed(scores: &[i32]) -> String`。在循环前面声明一个 `mut` 变量 `result`，先让它等于 `"all passed"`，也就是先假定全部及格。
2. 用 `for i in 0..scores.len()` 按下标走一遍。每走到一项，先打印一行 `checking index {i}`，等一下要用它看出循环在哪里停。
3. 发现 `scores[i] < 60`，就用 `format!` 把 `result` 改成形如 `index 2: 55` 的一句话，然后 `break`。
4. 循环结束以后，`result` 就是函数的最后一个表达式。在 `main` 里用两张成绩单调用它：`&[91, 78, 55, 84, 40]` 和 `&[100, 60, 73]`，各打印一句话。

<details>
<summary>🔑 参考答案</summary>

```rust
fn first_failed(scores: &[i32]) -> String {
    let mut result = String::from("all passed");   // 先假定全部及格
    for i in 0..scores.len() {                     // 按下标走一遍
        println!("checking index {i}");            // 用来看一看循环在第几项停下
        if scores[i] < 60 {
            result = format!("index {i}: {}", scores[i]);
            break;                                 // 只找第一个：后面的不再看
        }
    }
    result
}

fn main() {
    println!("{}", first_failed(&[91, 78, 55, 84, 40]));   // 三行 checking，然后是 index 2: 55
    println!("{}", first_failed(&[100, 60, 73]));         // 三行 checking，然后是 all passed
}
```

第一张成绩单只打印了三行 `checking`：走到下标 2 就找到 55 并 `break` 了，后面的 84 和 40 根本没有被看一眼，所以 40 这个不及格的分数没有被报告。第二张要走到最后一项才确认全部及格。

**关键要点**：`break` 之后，循环里剩下的元素不再被检查，这就是“只找第一个”。用 `for` 循环时，在循环里算出来的结果要带到循环外面去用，得在循环前面先声明一个变量；想省掉这个变量，就换成 `loop`，让带值的 `break` 把结果带出去（练习 2 就是那样写的）。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：失败了就再试一次，最多三次</strong>（点击展开）</summary>

**挑战**：往一个网络不好的地方发一条消息，失败了要再发一次，但最多试三次。写一个函数模拟这件事：每次尝试成不成功，已经提前记录在一张表里；函数照着表一次次地试，最后报告结果。

1. 写 `fn send_with_retry(outcomes: &[bool]) -> String`。参数 `outcomes` 是一个切片，和上一道练习里的 `scores` 一样，只是里面装的是 `bool`：每一项是一次尝试的结果，`true` 是成功，`false` 是失败。
2. 用 `loop`，再用一个 `mut` 变量 `attempt` 记下已经试了几次（从 0 开始）。
3. 每一圈先看 `attempt` 是不是已经等于 `outcomes.len()`。等于，说明机会用完了：`break` 带出 `String::from("gave up")`。
4. 否则把 `attempt` 加 1，这一次的结果是 `outcomes[attempt - 1]`。成功就 `break` 带出 `format!("ok after {attempt} attempt(s)")`；失败就打印一行 `attempt {attempt} failed`，然后进入下一圈。
5. 在 `main` 里用 `&[true]`、`&[false, false, true]`、`&[false, false, false]` 各调用一次，把返回的字符串打印出来。

<details>
<summary>🔑 参考答案</summary>

```rust
fn send_with_retry(outcomes: &[bool]) -> String {
    let mut attempt = 0;                            // 已经试了几次
    loop {
        if attempt == outcomes.len() {              // 机会用完了，还没成功
            break String::from("gave up");          // 循环的值是“放弃”
        }
        attempt += 1;                               // 开始第 attempt 次尝试
        if outcomes[attempt - 1] {
            break format!("ok after {attempt} attempt(s)");   // 成功了：循环的值是“第几次成功”
        }
        println!("attempt {attempt} failed");
    }
}

fn main() {
    println!("{}", send_with_retry(&[true]));                 // ok after 1 attempt(s)
    println!("{}", send_with_retry(&[false, false, true]));   // 两行 attempt … failed，然后是 ok after 3 attempt(s)
    println!("{}", send_with_retry(&[false, false, false]));  // 三行 attempt … failed，然后是 gave up
}
```

**关键要点**：`loop` 的出口在循环体中间，两个出口带出的值类型相同（都是 `String`），所以整个 `loop` 的值就是一个 `String`。“没成功就再来一圈，成功了还要把结果带出去”，这种事用 `loop` 最顺手：出口想放在循环体的哪里都行，结果由带值的 `break` 交出去。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：打印九九乘法表</strong>（点击展开）</summary>

**挑战**：用两层套着的循环打印九九乘法表，并且让每一行在乘积超过 30 的那个算式之前停下。

1. 外层写 `for i in 1..=9`，里层写 `for j in 1..=i`。想一想：为什么里层是 `1..=i`，而不是 `1..=9`？
2. 在里层循环里，如果 `i * j > 30`，就 `break`。里层的 `break` 只结束里层循环，所以这一行到此为止，外层照常开始下一行。
3. 否则用 `print!("{}x{}={:<4}", j, i, i * j)` 打印一个算式。`print!` 是不换行的 `println!`（第 3 章讲过）；`{:<4}` 让乘积至少占 4 个字符宽，不够就在右边补空格，算式之间才空得开。
4. 里层循环结束以后，用 `println!()` 换一行。

<details>
<summary>🔑 参考答案</summary>

```rust
fn main() {
    for i in 1..=9 {
        for j in 1..=i {
            if i * j > 30 {
                break;                      // 只结束里层循环：这一行到此为止
            }
            print!("{}x{}={:<4}", j, i, i * j);
        }
        println!();                         // 里层循环结束了：换一行
    }
}
```

运行它：第一行只有 `1x1=1`；往下到第 5 行为止，每行多一个算式；从 `1x6=6` 那一行起，每行都提前停下；最后一行是 `1x9=9 2x9=18 3x9=27`。第 1 步那道“想一想”：里层要是写成 `1..=9`，第 2 行会一直列到 `9x2=18`，`3x2=6` 就和第 3 行的 `2x3=6` 重复了；写成 `1..=i`，里层只数到 `i x i`，每个乘积只出现一次。

**关键要点**：`break` 和 `continue` 只管它们所在的那一层循环。里层循环的范围可以依赖外层的循环变量（`1..=i`），所以前 5 行里第 `i` 行正好有 `i` 个算式，后面的行是被 `break` 截短的。想一次跳出两层，得用标签：`break '标签;`。

</details>
</details>

***
