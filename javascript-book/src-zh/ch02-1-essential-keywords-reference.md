## 必备关键字参考（选读）

> **你将学到什么：** 几乎每个 Rust 文件里都会碰到的关键字——`let`、`mut`、`const`、`static`、`&`、`&mut`、`move`、`if`、`match`、`loop`、`for`、`fn`、`pub`、`struct`、`enum`、`impl`、`trait`、`if let`、`unsafe`——每一个都配一小段例子；另有一张表，从 JavaScript 的关键字查到它们在 Rust 里对应的写法。
>
> **难度：** 🟢 入门

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **关键字（keyword）**：编程语言里留给自己用的词，每个都有固定的意思，你不能拿它当变量名。这一章标题里的“必备关键字”，说的就是那些几乎每个 Rust 文件里都会出现的关键字。
> - **`let`、`mut`、`const`、`static`**：和“给一个值起名字”有关的四个词，管的是“这个变量能不能改”“这个值是不是一开始就定死”。
> - **`&`、`&mut`、`move`**：和“一个值归谁、怎么借给别人用”有关的三个词。
> - **`if`、`match`、`loop`、`for`**：决定程序“这一步做什么、下一步做什么”的词，合起来叫控制流。
> - **`fn`、`pub`**：`fn` 用来定义函数；`pub` 用来把一样东西开放给外面用。
> - **`struct`、`enum`、`impl`、`trait`**：自定义类型用的词。`struct` 是结构体，`enum` 是枚举，`impl` 是“给类型配上方法”，`trait` 是能力清单（规定“会做哪些事”）。
> - **`if let`**：`if` 的一种特殊写法，要和“模式”配合着用，见本章后面的“模式”一节。
> - **`unsafe`**：拆掉安全护栏的一小块地方。在这里编译器不再替你把关，出了问题你自己负责。

这一章是一本小字典，不是教程。你读别的章节时，碰到一个 Rust 的词卡住了，就到这里来查，再去读它旁边注明的那一章。下面每一段 Rust 代码都是一个完整的程序：把它们粘到 `src/main.rs` 里就能运行。只有两处例外：“常见错误”一节里有两段故意写错的程序，粘进去会编译不过，为的是让你看见报错；“异步”那一节的一段只用来对照写法，不能单独运行，那一节会说明原因。

没学过 JavaScript 也没关系。大多数组都是先看 JavaScript 怎么写（其中一组用的是 TypeScript，它是给 JavaScript 加上类型标注的一种写法），再看 Rust 怎么写；每一段 JavaScript 代码后面，都先用大白话说清楚它做了什么。只有 Rust 代码的两组，JavaScript 的对照写在代码后面。

> **💡 生活比喻**
> 这一章像一本说明书后面的“零件索引”。你拼一个模型（写一个程序）时，看到包装袋上印着一个不认识的零件名（比如 `mut`），不用把整本说明书从头读一遍，翻到索引那一页就行：上面有这个零件长什么样（一小段例子），还有“详细用法见第几页”（对应的章节）。
>
> 对应到程序里：零件名是关键字；索引里的那一小段，是这一章的代码块；“详细用法见第几页”，是每一节末尾的链接。

前面七组关键字，每组的最后都有一道“自测”：先给你一段小程序，让你猜它打印什么，答案折叠在下面，猜完再打开。七组之后还有两节，收的是另外几个关键字（“模块和路径”和“异步”）。速查表前面另有三节，是给想弄个明白的人准备的：“容易混淆的几对”把意思相近、容易用混的词放在一起对比，“常见错误”列出这一章最容易犯的两个错，“深入一点”把 `self` 和 `Self` 讲清楚。只是来查个词的话，查到词条就可以走。

### 变量：`let`、`mut`、`const`、`static`

> **📖 名词解释**
> - **变量（variable）**：给一个值起的名字，以后用这个名字就能找到它、用它。
> - **常量（constant）**：程序运行以前就定下来、运行期间不会变的值。
> - **编译期**：程序还没跑、编译器正在检查和翻译你写的代码的那段时间，像做菜之前对着菜谱检查材料。

先看 JavaScript 怎么造变量、怎么改它。

```js
// JavaScript —— const 只禁止“重新赋值”
let count = 1;
const limit = 3;
count += limit;                  // 没问题；要是写成 `limit += 1`，程序就会报 TypeError（类型错误）
```

上面这段 JavaScript 代码做的事：`let count = 1` 造了一个叫 `count` 的变量，值是 1。在 JavaScript 里，`let` 的意思是“造一个变量，以后可以改”。`const limit = 3` 也造了一个变量，值是 3，不过 `const` 是 constant（常量）的缩写：用它造的变量，不许再指向别的值。`count += limit` 是“把 `limit` 加到 `count` 上，结果存回 `count`”的简写，所以 `count` 变成了 4。被改的是用 `let` 造的 `count`，所以这一行没问题；要是写成 `limit += 1`，JavaScript 会报一个 TypeError（类型错误）。

`const` 管得没有那么宽：它只禁止“重新赋值”这一件事。`const cart = []` 造好一个数组以后，`cart.push(…)`（往数组里加东西）照样允许，因为 `cart` 还是指向同一个数组，变的只是数组里面的内容。

> **💡 生活比喻**
> Rust 里 `let` 造的变量，像刻在石碑上的名字：刻好了就不许改。加上 `mut`，就像改成写在白板上：随时可以擦掉重写。`const` 像印在饼干盒上的“每盒 3 块”：出厂以前就印定了，谁买到的都一样。`static` 像挂在店门口的招牌：整家店营业期间，它都挂在同一个位置，而且全店只有这一块。
>
> 对应到程序里：石碑是 Rust 里普通的 `let` 变量；白板是 `let mut` 变量；饼干盒上印好的数字是 `const`，也就是编译时就定下来的值；门口的招牌是 `static`，也就是整个程序运行期间都在、位置固定的一个值。

```rust
// Rust —— 四个和变量有关的词：let、mut、const、static
const MAX_ITEMS: u32 = 3;          // const：编译时就定下来的值；必须写明类型
static APP_NAME: &str = "cart";    // static：整个程序运行期间都在的一个值，放在固定的位置上
fn main() {
    let count = 1;                 // let：造一个不能改的变量
    // count += 1;                 // ❌ error[E0384]: cannot assign twice to immutable variable（不能给不可变变量赋第二次值）
    let mut total = count;         // mut：这个变量现在可以改了
    total += 1;
    println!("{count} {total} {MAX_ITEMS} {APP_NAME}");   // 1 2 3 cart
}
```

上面这段 Rust 代码做的事：最上面两行写在 `main` 的外面。`const MAX_ITEMS: u32 = 3` 定义了常量 `MAX_ITEMS`，值是 3；冒号后面的 `u32` 是它的类型（一种只能装非负整数的类型），不能省。`static APP_NAME: &str = "cart"` 定义了一个整个程序运行期间都在的值 `APP_NAME`，它的类型 `&str` 可以先理解成“一段文字”。进入 `main` 以后，`let count = 1` 造了变量 `count`，但它不能改：`count += 1` 那一行只能注释掉，真这样写的话，编译器会报 `E0384`，意思是“不能给不可变变量赋第二次值”。想要能改的变量，得写 `let mut total = count`，所以接下来 `total += 1` 没问题。最后打印出 `1 2 3 cart`。

和 JavaScript 的区别在这里：JavaScript 的 `const` 只禁止重新赋值；Rust 里普通的 `let` 把“重新赋值”和“改里面的内容”两件事都禁止了，写上 `mut` 才把两件事都放开。从 JavaScript 过来的人最容易在这里卡住：以为 `let` 和 JavaScript 的 `let` 一样能改。在 Rust 里要改，就加 `mut`。还有一点：`const` 和 `static` 都必须写明类型，值也必须是编译器事先就能算出来的。[第 3 章 — 内置类型和变量](ch03-built-in-types-and-variables.md) 专门讲 `const`。

再看“改里面的内容”这件事。先看 JavaScript：用 `const` 造的数组，能不能往里加东西？

```js
// JavaScript —— const 只禁止重新赋值，管不到里面的内容
const cart = [];
cart.push("milk");                 // 没问题：cart 还是指向原来那个数组
console.log(cart.length);          // 1
```

上面这段 JavaScript 代码做的事：`const cart = []` 造了一个空数组，交给变量 `cart`。`cart.push("milk")` 往这个数组里加了一项 `"milk"`。`cart` 是用 `const` 造的，可这一行完全合法：它没有让 `cart` 改指别的数组，变的只是数组里面的内容。最后一行 `console.log(cart.length)` 把数组的长度（`length`，也就是数组里有几项）打印到屏幕上，结果是 1。

```rust
// Rust —— 往 Vec 里加东西，变量也得是可变的
fn main() {
    let mut cart = Vec::new();              // Vec：可以变长变短的列表；mut：允许改它里面的内容
    cart.push(String::from("milk"));        // push：往末尾加一项；String::from("milk") 造出一段文字
    println!("{}", cart.len());             // 1
}
```

这段 Rust 代码做的事和前面那段 JavaScript 一样：造一个空的清单，加一项 `"milk"`，再打印清单里有几项。`Vec::new()` 造出一个空的 `Vec`（Rust 里可以变长变短的列表），`String::from("milk")` 造出一段文字，`push` 把它加到末尾。和 JavaScript 只有一处不同：`let` 后面多了一个 `mut`。在 JavaScript 里，用 `const` 造的数组照样能 `push`；在 Rust 里，不写 `mut` 的变量连里面的内容都不能动。把 `mut` 去掉会报什么错，见本章后面的“常见错误”。

**自测 1：先别运行，猜猜这段程序会打印哪两个数。**

```rust
// Rust —— 自测：花括号里外各有一个 total
const BASE: i32 = 10;

fn main() {
    let mut total = BASE;
    {
        let total = total * 2;
        println!("{total}");
    }
    total += 1;
    println!("{total}");
}
```

<details>
<summary>🔑 参考答案</summary>

先打印 `20`，再打印 `11`。花括号里的 `let total = total * 2` 造了一个新的 `total`：等号右边的 `total` 还是外面那个（10），新的 `total` 拿到 20。花括号一结束，里面那个就消失了，外面那个一点没变，还是 10，所以 `total += 1` 之后打印 11。要是把里面那行的 `let` 去掉，改的就是外面那个 `total`，两个数会变成 20 和 21。

</details>

### 所有权：`move`、`&`、`&mut`、`ref`

> **📖 名词解释**
> - **所有权（ownership）**：在 Rust 里，每个值都有唯一的主人。只有主人能决定这个值什么时候不用了、可以扔掉。
> - **引用（reference）**：一张“指路牌”，上面写着“东西在那里”，它本身不是那个东西。JavaScript 里，装着对象或数组的变量，装的就是这样的指路牌。
> - **借用（borrow）**：不动所有权，只是向主人借来用一用。用完要还，东西还是主人的。
> - **`move`（移动）**：把一个值的主人换成别人。原来的主人把它交出去以后，自己就不能再用它了。写在闭包前面时，意思是：闭包把它用到的值收归己有。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，它还能记住外面用到的变量。
> - **箭头函数（arrow function）**：JavaScript 里写函数的一种简写，用 `=>` 把“参数”和“要做的事”连起来。
> - **元组（tuple）**：把几个值按顺序打包在一起的东西，用圆括号括起来。

先看 JavaScript 里一个用到了外面变量的函数。

```js
// JavaScript —— 闭包直接拿外面的变量来用，没有“谁拥有谁”的说法
const name = "Ada";
const greet = () => console.log(`hi ${name}`);
greet();                          // hi Ada —— 调用之后 `name` 仍然可以照常用
```

上面这段 JavaScript 代码做的事：先造了一个变量 `name`，值是 `"Ada"`。接着的 `() => console.log(...)` 是一个箭头函数：`() =>` 读作“一个不带参数的函数，它会……”，箭头后面就是它要做的事，这里是打印一句话。这个函数被存进了变量 `greet`，所以 `greet()` 就是“调用它”。代码里用反引号包起来的那一段叫模板字符串（template literal），其中的 `${name}` 意思是“把变量 `name` 的值填到这里”，所以打印出来是 `hi Ada`。这个函数用到了在它外面定义的 `name`，这样的小函数叫闭包。在 JavaScript 里这没什么特别：函数只是顺手拿 `name` 来用一用，用完 `name` 还在，没有谁在乎 `name` 归谁。

> **💡 生活比喻**
> 你有一本书，朋友想用。办法有三个：借给他，只能看；借给他，可以往上写字；或者干脆把书送给他。送出去以后，书就归他了，你手里再也没有这本书。
>
> 对应到程序里：书是值；借给他只看，是共享引用 `&`；借给他写字，是可变引用 `&mut`；把书送人，是 `move`。`move` 写在闭包的前面，意思就是：闭包把它用到的值收归己有，成了新的主人。

```rust
// Rust —— 四个和“值归谁”有关的词：move、&、&mut、ref
fn push(cart: &mut Vec<String>, item: &str) {   // &mut：可变引用，用来写
    cart.push(item.to_string());
}
fn main() {
    let mut cart = vec![String::from("apple")];
    push(&mut cart, "milk");                    // 把这个 Vec 借出去，让对方往里写
    let first = &cart[0];                       // &：共享引用，用来读
    println!("{first} {}", cart.len());         // apple 2
    let name = String::from("Ada");
    let greet = move || println!("hi {name}");  // move：闭包把 `name` 的所有权拿了过来
    // println!("{name}");                      // ❌ error[E0382]: borrow of moved value: `name`（用了已经被移走的值 `name`）
    greet();                                    // hi Ada
    let user = (String::from("Grace"), 36);
    let (ref who, age) = user;                  // ref：绑定一个引用，而不是把值拿走
    println!("{who} {age} {}", user.0);         // Grace 36 Grace —— 这个 String 仍然归 `user`
}
```

上面这段 Rust 代码做的事：函数 `push` 的第一个参数写的是 `&mut Vec<String>`，意思是“把一个 `Vec`（可以变长变短的列表）借进来，而且我要往里面写”。`main` 里先用 `vec![String::from("apple")]` 造了一个只装着 `"apple"` 的 `cart`，再用 `push(&mut cart, "milk")` 把它借出去写了一笔，于是多了一项 `"milk"`。`let first = &cart[0]` 里的 `&` 表示“借来读”：`first` 指向第一项，什么都没拿走，所以后面 `cart.len()` 还能数出 2，打印 `apple 2`。接下来是和上面那段 JavaScript 对应的部分：`move || println!("hi {name}")` 定义了一个闭包，前面的 `move` 让它把 `name` 的所有权收走；之后再打印 `name` 就不行了，编译器会报 `E0382`。调用 `greet()` 照样打印 `hi Ada`。最后，`user` 是一个元组，里面装着 `"Grace"` 和 36；`let (ref who, age) = user` 把它拆开，`age` 拿到 36，而 `ref who` 只拿到第一个值的引用，没有把值拿走。所以打印出 `Grace 36 Grace`：最后一个 `Grace` 来自 `user.0`，也就是元组的第 0 项，它还在 `user` 手里。

JavaScript 里，对象和数组赋值时复制的是引用，从来不问一个值归谁。Rust 要问：`&` 把值借出去读，`&mut` 把值借出去写，`move` 让闭包把它用到的值收归己有；`ref` 只出现在模式里（模式是什么，见本章后面的“模式”一节）。[第 7 章 — 所有权与借用](ch07-ownership-and-borrowing.md) 讲这里的规则，[第 12 章 — 闭包和迭代器](ch12-closures-and-iterators.md) 会再回到 `move`。

**自测 2：下面的闭包前面没有 `move`。先别运行，猜猜三行各打印什么。**

```rust
// Rust —— 自测：一个没有 move 的闭包，和一个整数
fn main() {
    let name = String::from("Ada");
    let greet = || println!("hi {name}");
    greet();
    println!("{name}");
    let year = 36;
    let also_year = year;
    println!("{year} {also_year}");
}
```

<details>
<summary>🔑 参考答案</summary>

依次打印 `hi Ada`、`Ada`、`36 36`。这个闭包前面没有 `move`，它只是借用了 `name`，没有把 `name` 拿走，所以调用完以后 `name` 照样能用；换成前面的 `move ||`，打印 `name` 的那一行就会被编译器拒绝（`E0382`）。最后三行把一个整数交给另一个变量，它不会被移走：整数属于 `Copy` 类型（可以直接复印的小东西），赋值时复制一份，而不是移动，所以 `year` 和 `also_year` 里各有一个 36。换成 `String` 这样的类型，同样的写法就是移动，原来的变量不能再用了。

</details>

### 控制流：`if`、`else`、`match`、`loop`、`while`、`for`、`in`、`break`、`continue`

> **📖 名词解释**
> - **控制流（control flow）**：决定程序“这一步做什么、下一步做什么”的写法，比如判断和循环。
> - **条件**：一个只有“成立”或“不成立”两种答案的判断，比如 `2 > 1`。
> - **表达式（expression）**：会算出一个值的写法，比如 `2 > 1` 或 `a + b`。在 Rust 里，`if`/`else` 整个也算一个表达式，有自己的值，可以交给变量。
> - **分支（arm）**：`match` 里用 `=>` 隔开的一行，左边写“对得上什么”，右边写“就做什么”。
> - **真值（truthy）**：JavaScript 里，数字、字符串这些东西也可以直接当条件用：非 0 的数字、非空的字符串都算“真”。Rust 没有这一套。

先看 JavaScript 里的两个写法。

```js
// JavaScript —— 同样的意思，换了一套词
const label = 2 > 1 ? "bigger" : "smaller";               // 三元运算符 ≈ 把 if/else 当成一个值来用
for (const item of ["apple", "bread"]) console.log(item); // for…of ≈ Rust 的 for … in
```

上面这段 JavaScript 代码做的事：第一行里的 `2 > 1 ? "bigger" : "smaller"` 叫三元运算符，读作“`2 > 1` 成立吗？成立就取问号后面的 `"bigger"`，不成立就取冒号后面的 `"smaller"`”。2 确实大于 1，所以变量 `label` 得到 `"bigger"`。第二行是 `for…of` 循环。把方括号里的 `["apple", "bread"]` 想成一排格子；`for (const item of …)` 的意思是“从这排格子里一个一个地取，每取出一个，就叫它 `item`，然后做后面的事”。后面的事是 `console.log(item)`，也就是把它打印到屏幕上。所以先打印 `apple`，再打印 `bread`。

> **💡 生活比喻**
> 一叠信要分进一排信箱，每个信箱上写着条件。你拿一封信，从上往下找第一个对得上的信箱投进去，投完就结束，不会再往后面的信箱各投一份。`match` 就是这样：从上往下，第一个对得上的分支胜出，后面的不再看。JavaScript 的 `switch`（另一种按值分情况的写法）不是这样：每种情况末尾要写一句 `break`（意思是“到此为止”），漏写的话，程序会从一种情况（一个 `case`）接着跑进下一种情况。
>
> 对应到程序里：信是被检查的那个值，这里是 `2`；信箱上的条件是各个分支，比如 `2 | 3`；“一个信箱写着好几个号”就是 `|`；“其余所有的信”就是 `_`。

```rust
// Rust —— 控制流程用的词：if、else、match、loop、while、for、in、break、continue
fn main() {
    let label = if 2 > 1 { "bigger" } else { "smaller" };   // if/else 本身就是一个表达式（有值）；Rust 没有三元运算符
    match 2 {                                  // match：第一个对得上的分支胜出；不会“掉”到下一个分支
        2 | 3 => println!("two or three"),      // `|` 列出几个可选的值
        _ => println!("something else"),        // `_` 接住其余所有情况
    }
    let mut i = 0;
    let first_big = loop {                     // loop：一直重复，直到 break
        i += 1;
        if i % 2 == 0 { continue; }            // continue：跳过这一轮剩下的部分，直接开始下一轮
        if i * i > 20 { break i; }             // break：跳出循环，并把 `i` 当作整个循环的值交出来
    };
    println!("{label} {first_big}");           // bigger 5
    while i > 3 { i -= 1; }                    // while：只要条件还成立，就一直重复
    for item in ["apple", "bread"] {           // for … in：把各个值走一遍，像 JavaScript 的 for…of
        println!("{item} {i}");                // apple 3 —— 然后是 bread 3
    }
}
```

上面这段 Rust 代码做的事：第一行把 `if 2 > 1 { "bigger" } else { "smaller" }` 整个当成一个值，交给 `label`。在 Rust 里，`if`/`else` 自己就有值，所以用不着三元运算符；这里 `label` 得到 `"bigger"`。接着 `match 2` 拿 `2` 去和各个分支比：第一个分支写的是 `2 | 3`，意思是“2 或者 3 都算”，对上了，打印 `two or three`。然后是 `loop` 循环：`i` 从 0 开始，每一轮先加 1；如果 `i` 是偶数（`i % 2 == 0`，`%` 是取余数），就 `continue`，跳过这一轮剩下的部分；不然就看 `i * i` 有没有超过 20，超过了就 `break i`，跳出循环，并把 `i` 交出来当作整个循环的值。第一个“是奇数、并且平方超过 20”的数是 5，所以 `first_big` 是 5，打印 `bigger 5`；这时 `i` 也是 5。接着 `while i > 3` 只要条件成立，就一直把 `i` 减 1，减到 3 为止。最后的 `for item in [...]` 和 JavaScript 的 `for…of` 是一个意思：依次取出 `"apple"` 和 `"bread"`，每取一个就打印它和此时的 `i`，所以是 `apple 3` 和 `bread 3`。

两个容易踩的坑。第一，Rust 的条件外面不写括号，而且条件必须是 `bool`（只有 `true` 和 `false` 两种值）：Rust 里没有真值，不能拿 `2` 或者一段文字直接当条件。第二，Rust 的 `in` 只属于 `for` 循环：`for item in collection` 就是 JavaScript 的 `for (const item of collection)`。[第 4 章 — 控制流](ch04-control-flow.md) 讲剩下的用法，包括 `0..3` 这样的范围（range）。

JavaScript 里最常见的计数循环是 `for (let i = 0; i < 3; i++)`。Rust 没有这种三段式的写法，也没有 `++`，数数要靠范围：`for i in 0..3 { … }` 里的 `0..3` 读作“从 0 到 3，不含 3”，`i` 依次拿到 0、1、2；想连 3 也要，就写 `0..=3`。

**自测 3：先别运行，猜猜打印什么。**

```rust
// Rust —— 自测：loop 交出来一个数，再拿它去 match
fn main() {
    let mut i = 0;
    let hits = loop {
        i += 1;
        if i % 2 == 0 { continue; }
        if i > 5 { break i; }
    };
    let label = match hits {
        3 | 7 => "lucky",
        1..=9 => "small",
        _ => "big",
    };
    println!("{label}");
}
```

<details>
<summary>🔑 参考答案</summary>

打印 `lucky`。跟着 `loop` 走一遍：`i` 是偶数就 `continue`，所以只有奇数会被检查到，第一个大于 5 的奇数是 7，`break i` 把 7 交出来，`hits` 就是 7。到了 `match`：第一个分支写着 `3 | 7`，7 对上了，于是选中 `"lucky"`，后面的分支不再看。要是把前两个分支的顺序调换，7 会先对上 `1..=9`，打印的就变成 `small`：`match` 只认第一个对得上的分支。

</details>

### 类型：`struct`、`enum`、`impl`、`trait`、`type`、`dyn`、`Self`、`crate`

> **📖 名词解释**
> - **类（class）**：TypeScript 里把“数据”和“方法”装在一起的一种模板，可以照着它造出很多个对象。
> - **接口（interface）**：TypeScript 里给一种“形状”起的名字，比如“有 `greet()` 方法的东西”。Rust 里和它最像的是 trait。
> - **结构体（struct）**：Rust 里把几样数据打包在一起的自定义类型。里面的每一样叫一个字段（field）。
> - **枚举（enum）**：“多选一”的盒子：一个值只能是固定几种情况中的一种，每种情况叫一个变体（variant）。
> - **方法（method）**：挂在某个类型上的函数，用 `.` 来调用，比如 `member.greet()`。
> - **trait**：能力清单，规定“会做哪些事”。一个类型实现了某个 trait，就说明它会做清单上的事。
> - **trait 对象（`dyn Trait`）**：一个“只知道它会做清单上的事、不知道它具体是哪个类型”的值。
> - **crate**：一个“包”——可能是一整个程序，也可能是一个库。Rust 的 crate 就相当于 npm 的包。

这一组先看 TypeScript。它比 JavaScript 多了“类型”，所以对照起来更清楚。

```ts
// TypeScript —— 下面这些写法，就是 Rust 那几个关键字要顶替的东西
interface Greet { greet(): string; }              // ≈ trait
type Status = "active" | "banned";                // ≈ enum
class User implements Greet {                     // ≈ struct + impl
  constructor(public name: string, public status: Status) {}
  greet() { return `hello, ${this.name}`; }       // 这里的 `this` ≈ Rust 的 `self`
}
```

上面这段 TypeScript 代码做的事：`interface Greet { greet(): string; }` 声明了一个接口，意思是“凡是说自己是 `Greet` 的东西，都得有一个 `greet()` 方法，而且它交回来的是一段文字”。`type Status = "active" | "banned"` 给一种类型起了名字：一个 `Status` 只能是字符串 `"active"` 或者 `"banned"`，二选一；`|` 读作“或者”。接下来是一个类：`class User implements Greet` 造了一个叫 `User` 的模板，`implements Greet` 是在保证“`User` 满足 `Greet` 接口的要求”。花括号里有两样东西。`constructor(...)` 说的是“每造一个 `User`，要做这些事”：括号里的 `public name: string` 等于说“每个 `User` 都带一个叫 `name` 的数据，它是字符串”，造的时候传进来什么名字，就存什么名字；后面的 `status` 同理。`greet()` 是一个方法（挂在 `User` 上的函数），里面的 `this.name` 是“这个 `User` 自己的名字”，它会交回类似 `hello, Ada` 的一句话。这一段只是声明，没有造出任何 `User`，所以什么也不打印。

> **💡 生活比喻**
> TypeScript 的 `class` 像一台全能一体机：材料（数据）和按钮（方法）装在同一个壳里。Rust 把它拆成三样：`struct` 是一个只放数据的抽屉柜；`impl` 是给这个柜子配的一套操作按钮；`trait` 是一张“必须有哪些按钮”的清单，别的柜子也可以照着它配按钮。
>
> 对应到程序里：抽屉柜是 `struct`；按钮是 `impl` 块里的方法；“必须有哪些按钮”的清单是 `trait`；写下 `impl Greet for User`，就是宣布“`User` 这个柜子照着 `Greet` 清单把按钮配齐了”。

```rust
// Rust —— 八个和类型有关的词：struct、enum、impl、trait、type、dyn、Self、crate
enum Status { Active, Banned }                // enum：一个值，只能是固定几种变体中的一种
struct User {                                // struct：一组带名字的字段 —— 相当于一个类里的数据部分
    name: String,
    status: Status,
}
trait Greet {                                // trait：一个类型必须提供的方法（≈ 接口）
    fn greet(&self) -> String;
}
impl User {                                  // impl：属于 User 的方法
    fn new(name: &str, status: Status) -> Self {   // Self：这个 impl 块所针对的那个类型
        User { name: name.to_string(), status }
    }
}
impl Greet for User {                         // impl … for …：现在 User 实现了 Greet
    fn greet(&self) -> String {
        match self.status {
            Status::Active => format!("hello, {}", self.name),
            Status::Banned => format!("{} is banned", self.name),
        }
    }
}
fn main() {
    type Team = Vec<User>;                    // type：给一个已有的类型起个新名字，就像 `type Team = User[]`
    let ada = User::new("Ada", Status::Active);           // `new` 不是关键字，只是你自己写的一个函数
    let grace = crate::User::new("Grace", Status::Banned);   // `crate::` 是一条从当前 crate 的根开始的路径
    let team: Team = vec![ada, grace];
    let member: &dyn Greet = &team[0];        // dyn：某个实现了 Greet 的类型的值，就像一个标注成接口类型的变量
    println!("{}", member.greet());           // hello, Ada
}
```

上面这段 Rust 代码做的事：`enum Status { Active, Banned }` 定义了枚举 `Status`：一个 `Status` 的值，要么是 `Status::Active`，要么是 `Status::Banned`，只能是其中一种。`struct User { name: String, status: Status }` 定义了结构体 `User`，每个 `User` 带着两样数据（字段）：`name` 和 `status`。`trait Greet` 是一张能力清单，只列了一个方法 `greet`，没有说它具体怎么做。`impl User` 块给 `User` 配了一个名叫 `new` 的函数，它干的活和 TypeScript 里的 `constructor` 差不多：收进一个名字和一个状态，造出一个 `User` 交回去。它的返回类型写的是 `Self`，意思是“这个 `impl` 块针对的那个类型”，在这里就是 `User`。顺便说一句，`new` 在 Rust 里不是关键字，它只是这里自己起的一个函数名。`impl Greet for User` 才是把清单上的 `greet` 真正做出来：状态是 `Active`，就交回“hello, 加上名字”；是 `Banned`，就交回“名字 is banned”。到了 `main` 里，`type Team = Vec<User>` 给 `Vec<User>`（一个装 `User` 的列表）起了个新名字 `Team`。接着用两种写法各造了一个 `User`：`User::new("Ada", …)`，和从 crate 的根开始写全的 `crate::User::new("Grace", …)`，两种写法效果一样。把这两个 `User` 装进 `team` 以后，`let member: &dyn Greet = &team[0]` 的意思是：`member` 是一个引用，我只关心“它指的东西会做 `Greet` 清单上的事”，不写明它具体是哪个类型，`dyn` 表达的就是这个意思。最后调用 `member.greet()`，打印 `hello, Ada`。

一个类把数据和方法装在一起；Rust 把它拆成 `struct`、`impl` 和 `trait`。[第 5 章 — 数据结构和集合](ch05-data-structures-and-collections.md) 讲结构体，[第 6 章 — 枚举与模式匹配](ch06-enums-and-pattern-matching.md) 讲枚举，[第 10 章 — trait 和泛型](ch10-traits-and-generics.md) 讲 trait 和 `dyn`。

**自测 4：先别运行，猜猜打印什么。**

```rust
// Rust —— 自测：给结构体配上方法，再按字段里的值选一句话
enum Mood { Happy, Tired }

struct Pet {
    name: String,
    mood: Mood,
}

impl Pet {
    fn status(&self) -> &str {
        match self.mood {
            Mood::Happy => "says hi",
            Mood::Tired => "is asleep",
        }
    }
}

fn main() {
    let pets = [
        Pet { name: String::from("Mimi"), mood: Mood::Tired },
        Pet { name: String::from("Coco"), mood: Mood::Happy },
    ];
    let pet = &pets[0];
    println!("{} {}", pet.name, pet.status());
}
```

<details>
<summary>🔑 参考答案</summary>

打印 `Mimi is asleep`。`pets` 是一个装着两只宠物的数组，`&pets[0]` 借来的是下标 0 上的那一只，也就是 `Mimi`。`pet.status()` 调用的是 `impl Pet` 块里的方法：它借着读 `self`（这里的 `self` 就是 `Mimi`），用 `match` 看它的心情 `self.mood`。`Mimi` 的心情是 `Tired`，对上第二个分支，交回 `is asleep`，所以合起来是 `Mimi is asleep`。把下标换成 1，就变成 `Coco says hi`。

</details>

### 函数：`fn`、`->`、`return`、`where`、`pub`

> **📖 名词解释**
> - **返回值**：函数交回来的那个结果。
> - **泛型（generics）**：带“空格”的代码模板，用的时候把具体类型填进去。`<T>` 就是一个空位，名字叫 `T`。
> - **约束**：对空格里能填什么类型的限制，比如“必须能比较是否相等”。
> - **模块（module）**：一个 crate 里的一块，代码按模块分开存放；没标 `pub` 的东西，只有同一个模块里能用。
> - **`Option`**：“可能有、也可能没有”的盒子：有就是 `Some(值)`，没有就是 `None`。

这一组只有 Rust 代码，JavaScript 的对照写在代码后面。

```rust
// Rust —— 五个和函数有关的词：fn、->、return、where、pub
pub fn add(a: i32, b: i32) -> i32 {          // pub：这个模块外面也能用；-> 后面写返回值的类型
    a + b                                    // 最后一个表达式就是返回值
    // a + b;                                // ❌ 多一个分号就把值丢掉了：error[E0308]: mismatched types（类型不匹配）
}
fn find<T>(items: &[T], target: &T) -> Option<usize>
where
    T: PartialEq,                            // where：T 必须会做什么（≈ TypeScript 里的 `T extends …`）
{
    for (i, item) in items.iter().enumerate() {
        if item == target {
            return Some(i);                  // return：在这里就离开函数
        }
    }
    None                                     // 什么都没找到时的值
}

fn main() {
    println!("{} {}", add(2, 3), find(&[10, 20, 30], &30).unwrap());   // 5 2
}
```

上面这段 Rust 代码做的事：`pub fn add(a: i32, b: i32) -> i32` 定义了一个函数 `add`：它收两个整数，`-> i32` 说的是“它交回来的是一个整数”，`pub` 说的是“这个模块外面也能用它”。函数体里只有一行 `a + b`，前面没有 `return`：在 Rust 里，函数最后一行那个不带分号的表达式，就是返回值。要是写成 `a + b;`，多出来的分号会把值丢掉，函数就什么都没交回去，类型对不上，编译器报 `E0308`。`find` 是一个泛型函数：`<T>` 是一个空位，调用的时候再填具体类型；`where` 下面的 `T: PartialEq` 是对空位的限制，意思是“填进来的类型必须能比较是否相等”。它在 `items` 里一个一个地找和 `target` 相等的项。`items.iter().enumerate()` 一边走一边告诉你“这是第几项”（下标 `i`）和“这一项是什么”（`item`）。找到了，`return Some(i)` 就立刻离开函数，把下标装在 `Some` 里交回去；走到头都没找到，就返回 `None`。返回类型 `Option<usize>` 的意思是“可能有一个下标，也可能没有”（`usize` 是一种非负整数类型，常用作下标）。`main` 里打印两样东西：`add(2, 3)` 得到的 5，和 `find(&[10, 20, 30], &30)` 找到的下标 2（`.unwrap()` 的意思是“盒子里肯定有东西，把它取出来”）。

JavaScript 的函数一般要写 `return`，只有箭头函数的简写形式可以省掉：`(a, b) => a + b` 读作“一个带两个参数 `a`、`b` 的函数，它的结果就是 `a + b`”，箭头后面直接写结果。Rust 的写法更像这个简写：最后一个不带分号的表达式就是结果。`where` 列出一个泛型类型必须会做什么，和 TypeScript 里的 `T extends …` 一样。[第 8 章 — crate 和模块](ch08-crates-and-modules.md) 讲 `pub`，[第 10 章 — trait 和泛型](ch10-traits-and-generics.md) 讲泛型函数。

**自测 5：先别运行，猜猜打印什么。**

```rust
// Rust —— 自测：一次提前 return，一次靠最后一行交回结果
fn shipping(subtotal: i32) -> i32 {
    if subtotal >= 50 {
        return 0;
    }
    subtotal / 10 + 5
}

fn main() {
    println!("{} {}", shipping(60), shipping(34));
}
```

<details>
<summary>🔑 参考答案</summary>

打印 `0 8`。`shipping(60)`：60 不小于 50，`return 0` 当场离开函数，后面那一行根本没执行到。`shipping(34)`：条件不成立，落到最后一行 `subtotal / 10 + 5`。两个整数相除，结果还是整数，小数部分直接去掉，所以 34 除以 10 得 3，再加 5 是 8。这一行没有 `return`，末尾也没有分号：函数最后一个不带分号的表达式，就是返回值。

</details>

### 模式：`_`、`|`、`..`、`@`、`if let`、`let else`

> **📖 名词解释**
> - **模式（pattern）**：描述“一个值长什么样”的写法，比如“一个装着整数的 `Some`”，或者“一个四项的数组，第一项是 10”。对得上的时候，还能顺手把值里的部分取出来，起个名字。
> - **解构（destructuring）**：把一个打包在一起的值拆开，把里面的几部分分别交给几个变量。
> - **守卫子句（guard clause）**：放在一段代码最前面的一个检查：条件不满足，就立刻停下，不往下走。

先看 JavaScript 的写法。

```js
// JavaScript —— 解构和守卫子句，扮演同样的角色
const [first, , , last] = [10, 20, 30, 40];     // ≈ `..`：不需要的就跳过
if (last === undefined) throw new Error("empty");   // ≈ let else：不满足条件就当场停下
```

上面这段 JavaScript 代码做的事：第一行是解构。右边是一个装着四个数的数组；左边用方括号画出四个格子，意思是“把右边的数组拆开，按顺序往格子里放”。第一个格子写着 `first`，所以 `first` 得到 10；中间两个格子是空的，意思是“20 和 30 我不要”；最后一个格子写着 `last`，所以 `last` 得到 40。第二行是一个检查：`===` 是“严格相等”的比较，`last === undefined` 问的是“`last` 是不是 `undefined`”（JavaScript 里表示“这里没有值”的一个特殊值）。如果是，`throw new Error("empty")` 就让程序带着一条错误信息停下来。这种“条件不对就立刻停”的写法叫守卫子句。这里 `last` 是 40，所以什么也没发生。

> **💡 生活比喻**
> 模式像一张取件单，上面画着包裹应该长什么样：有几个格子，每个格子放什么。拿到一个包裹，先和取件单对一对。对得上，就按单子上写的名字，把每个格子里的东西取出来；对不上，就什么都不取，直接跳过这一步，或者去做事先准备好的“否则”那一步。
>
> 对应到程序里：包裹是值；取件单是模式；单子上的名字是 `first`、`last`、`n` 这些新变量；“对不上的时候怎么办”有两种写法：`if let` 是直接跳过花括号里的代码；`let else` 是去运行 `else` 块。

```rust
// Rust —— 六个和模式有关的写法：_、|、..、@、if let、let else
fn main() {
    let status = Some(2);
    if let Some(n) = status {                   // if let：只有当模式对得上时，才运行花括号里的代码
        println!("got {n}");                    // got 2
    }
    let Some(n) = status else {                 // let else：模式对不上时，就运行 else 块，而且
        return;                                 // else 块必须离开这个函数 —— 这里是结束 main
    };
    let [first, .., last] = [10, 20, 30, 40];   // `..` 跳过你不需要的部分
    println!("{first} {last} {n}");             // 10 40 2 —— 从这里起 `n` 就是一个普通的 i32
    match n {
        digit @ 1..=9 => println!("{digit} is a single digit"),   // @：一边给这个值起名字，一边测试它
        10 | 11 => println!("{n} is ten or eleven"),              // |：两个值里哪个都对得上这个分支
        _ => println!("something else"),                          // _：上面几个分支没接住的所有情况
    }
}
```

上面这段 Rust 代码做的事：`let status = Some(2)` 造了一个 `Option` 类型的值：一个“可能有、也可能没有”的盒子，这里是“有”，里面装着 2。`if let Some(n) = status` 的意思是“如果 `status` 的样子是 `Some(里面有个数)`，就把那个数取出来叫它 `n`，然后运行花括号里的代码”。对得上，所以打印 `got 2`。`let Some(n) = status else { return; };` 是另一种写法：模式对得上，就把里面的值交给 `n`，然后正常往下走；对不上，就运行 `else` 块，而 `else` 块必须让程序离开这个函数，不能接着往下走（这里写的是 `return`，也就是结束 `main`）。过了这一行，`n` 就是一个普通的整数，不再是盒子。`let [first, .., last] = [...]` 和前面 JavaScript 的解构是一回事，只是中间不要的部分用一个 `..` 代替，不用一格一格地空着：`first` 是 10，`last` 是 40，打印 `10 40 2`。最后的 `match n` 示范了三种写法：`digit @ 1..=9` 一边检查“`n` 在 1 到 9 之间（包括 1 和 9）”，一边给它起个名字 `digit`；`10 | 11` 表示 10 或 11 都走这个分支；`_` 接住其余所有情况。`n` 是 2，所以打印 `2 is a single digit`。

一个模式描述的是一个值的形状：一个元组、枚举的某一种变体、一个字面量（直接写在代码里的值，比如 `10`），或者一个范围。JavaScript 里靠解构和 `switch` 做的事，Rust 都交给模式来做。`let else` 让它后面的代码直接用一个普通的值，不用一直捧着一个 `Option`。[第 6 章 — 枚举与模式匹配](ch06-enums-and-pattern-matching.md) 讲其中最常用的几种写法：`|`、范围、`_`、解构、`if let` 和 `let else`。

**自测 6：同样是对不上，`if let` 和 `let else` 各会怎样？先别运行，猜猜打印几行、各是什么。**

```rust
// Rust —— 自测：if let 对不上，let else 对不上，各会怎样
fn main() {
    let scores = [Some(7), None];
    if let Some(n) = scores[0] {
        println!("first {n}");
    }
    if let Some(n) = scores[1] {
        println!("second {n}");
    }
    let Some(n) = scores[1] else {
        println!("no second score");
        return;
    };
    println!("{n}");
}
```

<details>
<summary>🔑 参考答案</summary>

只打印两行：先是 `first 7`，然后是 `no second score`。`scores` 是一个数组，装着两个 `Option`：第一项是 `Some(7)`，第二项是 `None`。第一个 `if let` 对上了，把 7 取出来叫它 `n`，打印 `first 7`。第二个 `if let` 对不上（第二项是 `None`），它只是把花括号里的代码跳过去，什么都不打印，程序接着往下走。到了 `let else`，同一个值还是对不上，这一回必须去运行 `else` 块：打印 `no second score`，然后 `return` 让程序离开 `main`。所以最后一行 `println!("{n}")` 根本没执行到。要是把 `None` 换成 `Some(12)`，就会打印三行：`first 7`、`second 12`、`12`。

</details>

### 安全：`unsafe`、`as`

> **📖 名词解释**
> - **原生指针（raw pointer）**：只记着“东西在内存的哪个位置”的一个地址。编译器不替它做安全检查。
> - **解引用（dereference）**：顺着引用或者指针找到背后的那个值，写成 `*`。
> - **位（bit）**：计算机里最小的一格存储，只能是 0 或 1。数在计算机里就是用一串 0 和 1 写出来的，这种写法叫二进制。8 个位能表示的非负整数最大到 255。

这一组也只有 Rust 代码。

> **💡 生活比喻**
> `unsafe` 像车间里拆掉安全护栏的一小块地方：在这里编译器不再替你把关，出了问题你自己负责；护栏外面的一切照旧有人检查。`as` 转换数字，像一只只有 8 格的里程表，每一格只能显示 0 或 1：它最多数到 255，再往上就翻回去从 0 数起，所以 300 会落在 44 上，而且它不会停下来提醒你。
>
> 对应到程序里：拆掉护栏的地方是 `unsafe { … }` 这一块，里面做的事是顺着原生指针取值；这只里程表是 `u8`（只能装 8 位的整数类型）；“翻回去从 0 数起”，就是只保留 300 的二进制写法里最低的 8 位，把比 8 位高的那部分丢掉，剩下的就是 44。这种“翻回去”的情况叫回绕（wrap around），第 3 章讲整数溢出时还会用到这个词。

```rust
// Rust —— unsafe、as
fn main() {
    let big: i32 = 300;                 // 先装进变量里：要是直接写 `300 as u8`，编译器会拒绝这个字面量
    let small = big as u8;              // as：在数字类型之间转换；300 装不进 u8
    println!("{small}");                // 44 —— 只保留最低的 8 位
    let x = 5;
    let raw = &x as *const i32;         // as 也能把一个引用变成原生指针
    let value = unsafe { *raw };        // 解引用一个原生指针，只允许在 unsafe 里做
    println!("{value}");                // 5
}
```

上面这段 Rust 代码做的事：`big` 是一个 `i32`（一种整数类型，可以装负数），值是 300。`big as u8` 把它转换成 `u8`。`u8` 最多只能装到 255，300 装不下；`as` 不会报错，而是只保留这个数的二进制写法里最低的 8 位，其余的丢掉，也就是过了 255 以后从 0 重新数：300 减去 256，结果是 44。接着把 `x`（值是 5）的引用用 `as` 转成了一个原生指针，存进 `raw`。`*raw` 是“顺着这个地址把值取出来”，这种操作只允许写在 `unsafe { … }` 里面；取出来是 5，打印出来。第一行注释想提醒的是：如果直接写 `300 as u8`，编译器会拒绝，因为 300 明摆着超出了 `u8` 的范围；先装进一个变量再转换，编译器就不拦了。

JavaScript 里没有 `unsafe`：这门语言没有办法把自己的检查关掉。在 Rust 里，`unsafe` 标出的是那几件编译器没法替你检查的事；其余的一切照样检查，而且写应用程序时很少用得到它。`as` 在数字类型之间转换，运行时从不失败：一个装着 `300` 的 `i32`，变成 `u8` 就是 `44`，因为只保留最低的 8 位。TypeScript 的 `as` 只是向编译器承诺一个类型；Rust 的 `as` 是真的把值转换了。[第 11 章 — From 和 Into trait](ch11-from-and-into-traits.md) 讲更安全的转换，[第 14 章 — 不安全的 Rust 与 WebAssembly](ch14-unsafe-rust-and-webassembly.md) 讲什么时候用 `unsafe` 才说得过去。

**自测 7：先别运行，猜猜打印什么。**

```rust
// Rust —— 自测：两个 as 转换，各得到什么
fn main() {
    let too_big: i32 = 260;
    let fits: u8 = 200;
    println!("{} {}", too_big as u8, fits as u16);
}
```

<details>
<summary>🔑 参考答案</summary>

打印 `4 200`。左边：260 装不进 `u8`（它最大只能装到 255），`as` 不会报错，只保留最低的 8 位，也就是 260 减去 256，剩下 4。右边：200 本来就在 `u8` 的范围里，而且 `u16` 有 16 位，比 `u8` 的 8 位多，从小杯子倒进大杯子，一点都不会丢，所以还是 200。记住这个差别：像 `u8` 转到 `u16` 这样，两种都只装非负整数、又是从位数少转到位数多，值原样不变；反过来，从位数多转到位数少，数小的时候没事，数大了装不下，多出来的高位就被丢掉，而且 `as` 不会提醒你。

</details>

### 模块和路径：`mod`、`pub`、`use`、`crate`、`super`

> **📖 名词解释**（这一节的词）
> - **模块（module）**：把一段相关的代码圈在一起的一块。圈里的东西，默认只有模块里面自己能用。
> - **路径（path）**：一样东西的“地址”，一层一层写出来，层和层之间用 `::` 隔开，比如 `crate::math::add`。
> - **`export` 和 `import`**：JavaScript 里和 `pub`、`use` 对应的两个写法。`export` 是“公开出去”，`import` 是“拿进来用”。

这一组的词，管的是“代码分开放在哪里、怎样找到它”。程序小的时候，所有代码写在一个文件里就行；代码一多，就要分成一块一块。先看 JavaScript 怎么分。

```js
// JavaScript —— 文件 math.js：export 把 add 公开给别的文件
export function add(a, b) {
  return a + b;
}
```

上面这段 JavaScript 代码做的事：这是一个叫 `math.js` 的文件。里面定义了一个函数 `add`，它把两个数相加；最前面的 `export` 是说“别的文件也可以用它”。

```js
// JavaScript —— 文件 main.js：import 把 add 从 math.js 里拿进来
import { add } from "./math.js";
console.log(add(2, 3));            // 5
```

上面这段 JavaScript 代码做的事：这是另一个文件，叫 `main.js`。第一行 `import { add } from "./math.js"` 读作“从 `math.js` 这个文件里，把 `add` 拿进来”。拿进来以后，就能像自己写的函数一样调用：`add(2, 3)` 得到 5，再打印出来。

> **💡 生活比喻**
> 一栋办公楼里隔着一间间房间，每间房间里的东西，默认只有本房间的人能用；想让大家都能来取，就得在这件东西上贴一张“公用”的标签。找东西的时候要说清地址，比如“从大楼大门进去，左转第二间，叫 `math` 的那间”。天天去同一间取同一样东西，就干脆在通讯录里记一条“`math` 的 `add`”，以后说名字就行。
>
> 对应到程序里：房间是模块（`mod`）；“公用”的标签是 `pub`；“从大门进去”是 `crate::`；“先回到走廊，再进另一间”是 `super::`；通讯录里的那一条是 `use`。

```rust
// Rust —— mod、pub、use、crate、super
mod math {                                   // mod：造出一个模块，花括号里的东西都归它管
    pub fn add(a: i32, b: i32) -> i32 {      // pub：模块外面也能用；不写 pub，就只有模块里面能用
        a + b
    }
}

mod shop {                                   // 再造一个模块，和 math 是平级的
    use crate::math::add;                    // use：给一条路径起个短名字；crate:: 从当前 crate 的根算起
    pub fn total() -> i32 {
        add(2, 3) + super::math::add(4, 4)   // super::：先回到上一级（这里是 crate 的根），再往下找 math
    }
}

fn main() {
    println!("{}", shop::total());           // 13 —— main 和这两个模块一样，都在 crate 的根上，所以直接写 shop::
}
```

上面这段 Rust 代码做的事：`mod math { … }` 造出一个叫 `math` 的模块，它的作用相当于 JavaScript 里的一个文件。模块里的函数 `add` 前面写着 `pub`，所以模块外面也用得到它。`shop` 是另一个模块，和 `math` 平级。它里面的 `use crate::math::add;` 是“把 `crate::math::add` 这条长长的路径，简化成名字 `add`”；`crate::` 的意思是“从当前 crate 的根开始找”，根就是最外面那一层，`main` 和这两个模块都住在这一层。所以下一行直接写 `add(2, 3)`。同一行里的 `super::math::add(4, 4)` 没有起短名字，而是把路径写全：`super::` 的意思是“先回到上一级”，这里是回到根，再进 `math` 找 `add`。两半各算一次：5 和 8，加起来是 13。`main` 自己也住在根上，所以它找 `shop` 的时候直接写 `shop::total()` 就行。

JavaScript 靠文件分开放代码；Rust 靠模块，而且一个文件里可以有多个模块，模块里还能再套模块。`mod` 是造出模块；`use` 只是抄一条近路，它自己不造任何东西，也不会替你把东西公开出去：想让模块外面用得到，还得靠 `pub`。[第 8 章 — crate 和模块](ch08-crates-and-modules.md) 讲怎样把模块搬到单独的文件里，以及路径的三种起点。

### 异步：`async`、`await`

> **📖 名词解释**（这一节的词）
> - **异步（async）**：发起一件事之后不站在原地干等，等它有结果了再回来处理。
> - **Promise**：JavaScript 里“以后才会有结果”的凭证。
> - **Future**：Rust 里对应的“取餐小票”：它代表一件将来才有结果的事，但光有小票没人去做，要等有人来催才开始。
> - **运行时 / 执行器（runtime / executor）**：负责催单的服务台，不停地推动异步任务往前走。Rust 标准库不带，通常用 `tokio` 这个 crate。

有些事要等：从网上取一个数据、读一个很大的文件。等的时候，程序最好去干别的活，这叫异步。这一节的 Rust 写法和 JavaScript 很像，只有两个地方不同，看完例子再说。先看 JavaScript。

```js
// JavaScript —— async 函数里可以 await：等到结果，再往下走
function fetchPrice() {
  return Promise.resolve(42);         // 造一个马上就有结果的 Promise，结果是 42
}

async function showTotal() {
  const price = await fetchPrice();   // await：等 fetchPrice 的结果，拿到了再往下走
  console.log(`total ${price}`);
}

showTotal();                          // total 42
```

上面这段 JavaScript 代码做的事：`fetchPrice` 是一个普通函数，它交回一个 Promise，也就是一张“以后才会有结果”的凭证；这张凭证里的结果马上就有，是 42。`async function showTotal()` 定义的是一个异步函数，`async` 这个词是在说“这个函数里面可以停下来等”。停在哪里？停在 `await` 上：`await fetchPrice()` 读作“等 `fetchPrice` 的结果，拿到了再往下走”，拿到以后交给变量 `price`。所以最后打印 `total 42`。

> **💡 生活比喻**
> 在快餐店点完餐，店员递给你一张取餐小票，你不用站在窗口干等，可以先去找座位；叫到号了，再凭小票去取。`await` 就是“凭小票站在这儿等，等到了再往下走”。
>
> 对应到程序里：取餐小票是 Rust 的 Future（JavaScript 里对应的东西叫 Promise）；`await` 是等结果的那个点。JavaScript 的店员会自己去催单，而 Rust 的小票自己不会响：得有一个催单的服务台（执行器）不停地问“好了吗？”，事情才会往前走。

```rust
// Rust —— async、await：先认一认写法。这一段只用来对照，不能单独运行，原因见代码后面
async fn fetch_price() -> u32 {
    42
}

async fn show_total() {
    let price = fetch_price().await;    // .await：等结果。和 JavaScript 相比，多了一个点
    println!("total {price}");
}
```

把这段 Rust 代码和前面那段 JavaScript 逐行对一下。`async fn` 对应 `async function`，都是在说“这个函数里可以停下来等”。`fetch_price` 写的是返回 `u32`（一种只能装非负整数的类型），可它真正交回来的不是 `u32`，而是一张 Future，一张“将来会给你一个 `u32`”的小票。`fetch_price().await` 对应 `await fetchPrice()`：意思一样，只是多了一个点，写成 `.await`，读的时候想成“点号前面那张小票，我要等它的结果”。

这就是第一处不同：写法上多了一个点。第二处不同，是这段代码不能单独运行的原因。在 JavaScript 里，调用 `showTotal()` 的那一刻，函数体就开始执行了，店员自己去催单。在 Rust 里，调用 `show_total()` 只是造出一张小票，函数体一步都没跑。要让它跑起来，得把小票交给一个执行器，比如 `tokio` 这个 crate。做法照第 13.1 章开头来：在 `Cargo.toml` 里加上那一行依赖，把 `main` 也变成异步的（`main` 上面加一行 `#[tokio::main]`，`fn` 前面加上 `async`），再在里面写一句 `show_total().await;`。那样运行，打印的是：

```text
total 42
```

还有一条规矩现在就能记住：`.await` 只能写在 `async` 函数里面（或者 `async { … }` 这样的小块里面）。[第 13.1 章 — 异步编程：Promise 与 Future](ch13-1-promises-vs-futures.md) 从头讲这些。

### 容易混淆的几对

有三对词意思相近，初学时最容易用混：`let` 和 `const`、`String` 和 `&str`、`mod` 和 `use`。下面这段程序把三对都用上了。

```rust
// Rust —— 三对容易混淆的词：let 和 const、String 和 &str、mod 和 use
mod menu {                                    // mod：造出一个模块（一个装代码的盒子）
    pub fn price(dish: &str) -> i32 {         // &str：借来的一段文字，函数只读一读，不拿走
        match dish {
            "noodles" => 12,
            _ => 8,
        }
    }
}

fn main() {
    use crate::menu::price;                   // use：给已经存在的东西起个短名字，自己不新造任何东西
    const TAX: i32 = 1;                       // const：编译时就定下来的值，必须写类型
    let mut dish = String::from("noodles");   // String：自己占着一块地方、可以变长变短的一段文字
    println!("{}", price(&dish) + TAX);       // 13
    dish.push_str(" soup");                   // String 能改：在后面接上几个字
    println!("{dish} {}", price("rice") + TAX);   // noodles soup 9
}
```

上面这段 Rust 代码做的事：`mod menu { … }` 造出一个模块，里面只有一个函数 `price`：菜名是 `"noodles"`，交回 12；别的菜一律交回 8。`main` 里先用 `use` 给 `price` 起了个短名字。接着 `const TAX: i32 = 1` 造了常量 `TAX`，值是 1；`let mut dish = String::from("noodles")` 造了一段能改的文字 `dish`。`price(&dish) + TAX` 是 12 加 1，打印 13。然后 `dish.push_str(" soup")` 在那段文字后面接上 `" soup"`，`dish` 变成 `"noodles soup"`。最后再算一次：`price("rice")` 是 8，加 1 得 9，所以打印 `noodles soup 9`。

**`let` 和 `const`。** 两个都给一个值起名字，区别在“值是什么时候定下来的”。`let` 的值是程序运行到这一行时才有的，平时用的变量都是它；JavaScript 的 `const` 搬到 Rust 里，最贴切的就是不带 `mut` 的 `let`。`const` 的值要在编译时就能算出来，所以必须写明类型，而且以后永远不能改。

**`String` 和 `&str`。** 两个都是“一段文字”。`String` 自己占着一块地方，想加字、删字都行，`dish.push_str(…)` 就是在改它。`&str` 是“借来看一看的文字”：它指着一段已经存在的文字，自己不改它。带引号的 `"rice"` 就是 `&str`；`&dish` 是对 `String` 的引用，传给函数的时候 Rust 会自动把它当成 `&str`。一个函数只是读一读文字（像 `price`），参数就写 `&str`，这两种都能传进去。

**`mod` 和 `use`。** `mod` 造出一个模块；`use` 给已经存在的东西起个短名字。同一个模块只能用 `mod` 造一次，造两次编译器会报 `E0428`（defined multiple times，这个名字定义了不止一次）。`use` 可以写在一个函数里面（像上面那样），只在这个函数里有效。

### 常见错误

这一章的词里，初学时最容易出错的是两个：`mut`，和 `if` 后面的条件。

**错误一：想改，却忘了写 `mut`。**

```rust,ignore
// Rust —— ❌ 想往名单里加一个名字，却忘了写 mut
fn main() {
    let names = Vec::new();
    names.push(String::from("Ada"));
    println!("{}", names.len());
}
```

```text
error[E0596]: cannot borrow `names` as mutable, as it is not declared as mutable
 --> src/main.rs:4:5
  |
4 |     names.push(String::from("Ada"));
  |     ^^^^^ cannot borrow as mutable
  |
help: consider changing this to be mutable
  |
3 |     let mut names = Vec::new();
  |         +++
```

为什么错：`let names = Vec::new()` 造的是一个不可变的变量。不可变的意思是“不能重新赋值，也不能改里面的内容”，而 `push` 要往里面加东西，正是“改里面的内容”。JavaScript 里用 `const` 造的数组照样能 `push`，所以从 JavaScript 过来的人很容易在这里出错。

不用读完整段话，只看两处。第一处在箭头指着的那一行末尾：``cannot borrow as mutable``（不能借出去写），说的就是“你想改，可这个变量不许改”。第二处更好用：`help:` 下面那一行，编译器已经把改好的样子写出来了，`let` 后面加上 `mut`，底下的加号标出多出来的部分。照着改：

```rust
// Rust —— ✅ 想改它，就在 let 后面写上 mut
fn main() {
    let mut names = Vec::new();
    names.push(String::from("Ada"));
    println!("{}", names.len());          // 1
}
```

以后再看到 `E0596`（或者它的兄弟 `E0384`，“不能给不可变变量赋第二次值”），先去找那个少了 `mut` 的 `let`。

**错误二：像 JavaScript 那样，直接拿一个数字当 `if` 的条件。**

```rust,ignore
// Rust —— ❌ 像 JavaScript 那样，直接拿一个数字当条件
fn main() {
    let items = 2;
    if items {
        println!("not empty");
    }
}
```

```text
error[E0308]: mismatched types
 --> src/main.rs:4:8
  |
4 |     if items {
  |        ^^^^^ expected `bool`, found integer
```

为什么错：在 JavaScript 里，`if (items) { … }` 是常见写法，数字不是 0 就算“真”。Rust 没有这一套：`if` 后面必须是一个结果只有 `true` 或 `false` 的判断。这段代码里 `items` 是 2，是一个整数（integer），不是 `bool`，所以编译器停了下来。

只看箭头后面的那一行：``expected `bool`, found integer``，要的是 `bool`，给的是整数。这次编译器没有给出改好的版本，得你自己把条件写成一个判断。想说“清单不是空的”，就写 `items > 0`：

```rust
// Rust —— ✅ 条件写成一个明确的判断
fn main() {
    let items = 2;
    if items > 0 {
        println!("not empty");            // not empty
    }
}
```

`while` 的条件也是同一条规矩。

### 深入一点：`self` 和 `Self`

`self` 和 `Self` 只差大小写，意思却完全不同：一个是值，一个是类型。这一章里它们出现过好几次了，这里放到一起讲清楚。

> **💡 生活比喻**
> 一台电视机的遥控器上，每个按钮都只管“手里这一台”：按音量加，调的是这一台的音量。“这一台”就是 `self`。遥控器背面还印着一行“适用于某某型号”，说的是“哪一种”，不是“哪一台”。这个“某某型号”就是 `Self`：它是一个类型的名字，不是哪一台具体的电视机。
>
> 对应到程序里：手里的这一台电视，是调用方法时点号前面的那个值，写成 `self`；型号是 `impl` 块针对的那个类型，写成 `Self`。`self` 是一个值，`Self` 是一个类型。

```rust
// Rust —— self 是“这一个值”，Self 是“这一个类型”
struct Score {
    points: u32,
}

trait Doubled {
    fn doubled(&self) -> Self;             // 写在 trait 里：Self 是“来实现这个 trait 的那个类型”
}

impl Score {
    // fn new(points: u32) -> self { Self { points: points } }   // ❌ error[E0573]: expected type, found module `self`（`self` 不是类型，这里要写 `Self`）
    fn new(points: u32) -> Self {          // 写在 impl 里：Self 就是这个 impl 块针对的类型，在这里是 Score
        Self { points: points }            // 等于写 `Score { points: points }`
    }
}

impl Doubled for Score {
    fn doubled(&self) -> Self {            // 在这个 impl 块里，Self 还是 Score
        Self { points: self.points * 2 }   // self.points：这一个 Score 自己的 points
    }
}

fn main() {
    let first = Score::new(21);
    let second = first.doubled();
    println!("{} {}", first.points, second.points);   // 21 42
}
```

上面这段 Rust 代码做的事：`Score` 是一个结构体，只有一个字段 `points`（得分）。`Score::new(21)` 造出一个得 21 分的 `Score`，交给 `first`。`first.doubled()` 交回另一个 `Score`，得分是 `first` 的两倍，也就是 42；`first` 自己没变。所以打印 `21 42`。

下面把这两个词分开说。

**`self` 是一个值，只能当方法的第一个参数。** 它就是“点号前面的那个值”：调用 `first.doubled()` 的时候，`self` 就是 `first`。你不用自己把它传进去，写 `first.doubled()`，不用写 `first.doubled(first)`。它前面的 `&` 和 `&mut` 跟普通参数一个意思：`&self` 是借来读一读，`&mut self` 是借来改一改；直接写 `self`，是把值整个拿过来（那是第 7 章的内容）。

**`Self` 是一个类型，在 `impl` 块里，它是“这个块针对谁”的简写。** 在 `impl Score { … }` 里，`Self` 就是 `Score`：`-> Self` 等于 `-> Score`，`Self { points: points }` 等于 `Score { points: points }`。同一个 `impl` 块里还能写 `Self::new(21)`，等于 `Score::new(21)`。可是离开了 `impl` 块和 trait（比如到了 `main` 里），`Self` 就没有意义了，只能写 `Score`。

**写在 trait 里的时候，`Self` 没法换成具体的名字。** `trait Doubled` 是一张能力清单，它只规定“要有一个 `doubled`，它交回来的还是 `Self`”。谁来实现它，`Self` 就是谁：这里是 `Score`。要是再给别的结构体实现 `Doubled`，那一个 `impl` 块里的 `Self` 就是那个结构体。写 trait 的时候还不知道以后谁来用它，所以只能写 `Self`。

**有没有 `self`，还决定了怎样调用。** 第一个参数是 `self` 的（带着 `&` 或 `&mut` 也算），用点号调用，比如 `first.doubled()`。第一个参数不是 `self` 的，比如 `new`，要写成 `Score::new(21)`：类型名、两个冒号、函数名。这种函数叫关联函数（associated function）。

最后说一个容易写错的地方。把类型位置的 `Self` 写成了小写的 `self`，编译器会报 `E0573`，而且看得出来你想写什么：它先说 ``expected type, found module `self` ``（要的是类型，找到的是 `self`），再提醒一句 ``a self type with a similar name exists (notice the capitalization)``（有一个只是大小写不同的类型，注意大写），然后把改好的那一行给你。以后看到 `E0573`，先看“找到的是什么”：写的是 ``module `self` ``，就把 `self` 改成 `Self`。

还有一个小提醒，免得你把两样东西当成一样：路径开头的 `self::`（小写，后面跟着两个冒号）和这里的 `self` 参数没有关系，它的意思是“现在所在的这个模块”，第 8 章会讲。

一句话记住：小写的 `self` 是“这一个”，一个值；大写的 `Self` 是“这一种”，一个类型。

### 速查表：JavaScript 关键字和它们在 Rust 里的对应写法

左栏是 JavaScript 里的写法，中栏是 Rust 里对应的写法，右栏是换了以后有什么变化。没学过 JavaScript 的话，左栏只要知道“有这么个词”就行，重点看中栏和右栏。

| JavaScript | Rust | 有什么变化 |
|:---|:---|:---|
| `function add(a, b) {}` | `fn add(a: i32, b: i32) -> i32 {}` | 参数和返回值的类型都要写出来 |
| `class User {}` | `struct User {}` + `impl User {}` | 数据和方法是分开的两样东西 |
| `extends` | trait 和组合 | 没有继承：用 trait 共用行为，或者把一个结构体装进另一个结构体里 |
| `this` | `self` | 方法的第一个参数：`&self` 用来读，`&mut self` 用来改 |
| `typeof x` | — | 值的类型在编译时就定下了，运行时没有什么可问的 |
| `x instanceof Circle` | 对枚举用 `match` | 一个值可能是好几种东西之一时，用枚举；`match` 负责分清是哪一种 |
| `import { add } from "./math.js"` | `use crate::math::add;` | 路径从当前 crate 的根（`crate::`）开始，或者从另一个 crate 的名字开始 |
| `export` | `pub` | 每样东西默认只在它所在的模块里能用，标了 `pub` 才对外开放 |
| `switch` / `case` | `match` | 不会“掉到下一个分支”，而且编译器会检查每一种情况都处理到了 |
| `throw` | `Result` / `panic!` | 预料之中的失败是一个返回值；`panic!` 只用在程序有 bug（写错的代码）的时候 |
| `try` / `catch` | `Result` + `?` | 错误靠返回值传递；`?` 把错误交给调用者 |
| `async` / `await` | `async` / `.await` | 思路一样；`.await` 要带一个点 |
| `null` / `undefined` | `Option<T>` | “没有值”是 `None` 这个变体，不是一个到处都可能冒出来的值 |
| `let` / `const` | `let mut` / `let` | 变量不写 `mut` 就不能改；`const` 是编译时就定下来的值 |

***
