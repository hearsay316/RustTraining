## 闭包和迭代器

> **你将学到什么：** 在 JavaScript 里你会写箭头函数的地方，到了 Rust 里怎样写成一个闭包（`|x| x * 2`）；它怎样“记住”外面用到的变量，`move` 又会改变什么；怎样用 `impl Fn(i32) -> i32` 和 `Box<dyn Fn(i32) -> i32>` 来接收闭包、返回闭包；怎样把数组方法换成惰性的迭代器链，最后用 `collect` 收尾。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **JavaScript**：另一种编程语言。这本书先写它的写法，再对照着讲 Rust 的写法。
> - **函数（function）和变量（variable）**：函数是一段写好、随时可以调用的代码，调用就是“运行它”；变量是一个取了名字、里面装着值的地方。
> - **数组（array）**：按顺序排在一起的一列值，比如 `[1, 2, 3]`。
> - **编译器（compiler）**：把你写的代码翻译成计算机能执行的指令的程序。Rust 的编译器很严格，翻译之前会先检查代码有没有违反规则。
> - **箭头函数（arrow function）**：JavaScript 里一种简短的函数写法，形如 `(x) => x * 2`：箭头左边是参数，右边是算出来的结果。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。Rust 里写成 `|x| x * 2`，参数夹在两条竖线之间。
> - **捕获（capture）**：闭包把它外面用到的变量“记下来”，留着自己用。这件事叫捕获。
> - **借用（borrow）和移动（move）**：借用是不动所有权，只是向主人借来用一用；移动是把一个值的主人换成别人，原来的主人交出去以后自己就不能再用。第 7 章讲过。
> - **`move` 闭包**：前面写了 `move` 的闭包。它把外面用到的变量正式转给自己，让闭包自己拥有它们。
> - **trait**：能力清单，规定“会做哪些事”。`Fn`、`FnMut`、`FnOnce` 是三张清单，说的是“这个闭包能被调用几次、调用时会不会改东西”。第 10 章讲过 trait。
> - **`impl Trait` 和 `Box<dyn Trait>`**：两种写“会做某件事的类型”的办法。`impl Trait` 写在参数位置，表示“任何会做这件事的类型都收”；写在返回值位置，只能代表一种具体类型。`Box<dyn Trait>` 是一个信封（`Box`），里面装着“某个会做清单上的事的值”，几种不同的类型都能装。第 10 章讲过。
> - **迭代器（iterator）**：一条传送带，每次吐出一个元素，直到没有为止。
> - **迭代器链**：把 `map`、`filter` 这样的方法用点号一个个连起来的一串。
> - **数组方法**：JavaScript 里 `map`、`filter`、`reduce` 这类写在数组后面的方法。每个方法都会把数组从头到尾走一遍。
> - **惰性（lazy）**：先记下要做什么，等到真正需要结果时才动手。
> - **消费方法（consuming method）**：站在传送带末端把元素收走的方法，比如 `collect`、`sum`。它一出手，整条传送带才真正转起来。
> - **`collect`**：把传送带上的元素收进一个容器，比如一个 `Vec`。

这一章讲 Rust 里两样最常拿来和 JavaScript 对照的东西。如果你写过 `users.filter((u) => u.active).map((u) => u.name)`，这一章的大部分内容你就已经会了：先筛出活跃（`active`）的用户，再取出他们的名字。Rust 里做这两件事的，是**闭包**和**迭代器**：闭包是写在原地的小函数，参数夹在两条竖线 `|` 之间；迭代器干的活相当于数组方法。

先打个比方。

> **💡 生活比喻**
> 闭包是一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。你可以把它想成一张写着“要做的事”的便条：上面除了要做的步骤，还顺手记下了几个常用的电话号码。以后不管谁拿着这张便条，都能照着号码打过去。
>
> 迭代器是一条传送带，每次吐出一个元素，直到没有为止。JavaScript 的数组方法像是把一整箱零件倒出来，一道工序做完再装进一个新箱子，整个交给下一道工序；Rust 的迭代器只在传送带旁边装上一台台加工站，零件一个一个传过去，中间不装箱。
>
> 对应到程序里：便条上“要做的步骤”是闭包的代码，“记下的电话号码”是它捕获的变量；传送带是迭代器，加工站是 `map`、`filter` 这些方法。

有两个习惯要花点时间才能养成。第一，Rust 的闭包对它用到的变量，要么是借来的，要么是自己的（第 7 章的所有权规则在这里照样管用）。第二，迭代器的方法是**惰性**的：一条链什么也不干，直到有东西来消费它。

### 从箭头函数到闭包

在 JavaScript 里，函数是一个值，需要用到哪里就写到哪里。Rust 里干这个活的值叫闭包：参数写在两条竖线 `|…|` 之间，后面是函数体，类型通常可以不写。

```js
// JavaScript —— 箭头函数：一个表达式、两个参数、一个带 return 的花括号体
const double = (x) => x * 2;
const add = (a, b) => a + b;
const formatPrice = (cents) => {
  return `€${(cents / 100).toFixed(2)}`;   // 花括号体里要写 return 才能交出结果
};
console.log(double(21), add(1, 2), formatPrice(4200));   // 42 3 €42.00
```

上面这段 JavaScript 代码做的事：`(x) => x * 2` 是一个箭头函数，读作“收到 `x`，交出 `x * 2`”。它被存进了变量 `double`，所以 `double(21)` 就是调用它，得到 42。`add` 收两个参数，`add(1, 2)` 得到 3。`formatPrice` 的函数体用花括号包着，这种函数体要靠 `return` 才能交出结果：`cents / 100` 把分变成欧元，`.toFixed(2)` 保留两位小数，再用反引号拼出字符串（这种写法叫模板字符串，`${…}` 里面可以填算式），结果是 `€42.00`。最后一行把三个结果一起打印出来。

```rust
// Rust —— 闭包：参数写在 |…| 之间，后面就是函数体
fn main() {
    let double = |x| x * 2;                       // 一个参数：不用圆括号，也不用写类型
    let add = |a, b| a + b;
    let format_price = |cents: i32| -> String {   // 花括号体；最后一个表达式的值就是结果
        let euros = cents as f64 / 100.0;
        format!("€{:.2}", euros)
    };
    println!("{} {} {}", double(21), add(1, 2), format_price(4200));   // 42 3 €42.00
    // let identity = |x| x;                     // ❌ error[E0282]: type annotations needed（需要写明类型）—— 没有任何地方说明 `x` 是什么
}
```

上面这段 Rust 代码做的事和 JavaScript 那段一模一样，打印的也是 `42 3 €42.00`。不同的地方有两点：

- `|x| x * 2` 和 `|a, b| a + b` 分别相当于 `x => x * 2` 和 `(a, b) => a + b`；把类型全部写出来是 `|x: i32| -> i32 { x * 2 }`。一个闭包里要写好几条语句时，就得用花括号包起来，最后一个表达式的值就是它的结果——`return` 只用来提前离开，和 `fn` 一样（第 4 章）。
- 闭包的参数类型是在第一次调用时由编译器推算出来的（这叫推断），从那以后就定死了（第二次用另一种类型去调用，会报错）；如果没有任何地方能看出类型，就自己写上：`|x: i32| x`。注释掉的那一行就是这种情况：`|x| x` 原样交出 `x`，可谁也说不清 `x` 是什么类型，编译器只好报错。

### 捕获变量：借用还是移动

> **📖 名词解释**（这一节的词）
> - **捕获（capture）**：闭包把它外面用到的变量记下来，留着自己用。
> - **可变借用**：借的时候说好“我要改它”。同一时刻只能有一个人这样借。第 7 章讲过。
> - **`mut`**：写在变量前面，表示“这个变量的值可以变”。调用一个会改东西的闭包，也算在改变量，所以存它的变量要写成 `mut`。
> - **`Copy`**：Rust 里一类可以直接“复印”的小东西，比如数字和布尔值。第 7 章讲过。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。第 13 章会讲。

JavaScript 的闭包可以读、也可以改它外面的变量，而且这些变量仍然和外面的代码共用。Rust 的闭包做的是同一件事，但要守第 7 章的所有权规则：只读的变量，它**借用**；要改的变量，它可变地借用；要把里面的值移走的变量，它必须**拥有**这个变量。而在闭包前面写上 `move`，就是让它把自己用到的变量全部变成自己的。

> **💡 生活比喻**
> JavaScript 的做法像大家共用一个抽屉：谁需要什么就伸手拿，用完放回去，谁也不问这东西是谁的。Rust 的做法像工具登记制：闭包要用外面的东西，要么向主人借——只看看，是借用；要涂改，是可变借用；要么干脆把东西收归己有，这就是 `move`。
>
> 对应到程序里：抽屉里共用的东西，是闭包外面的变量；借来用是借用，借来改是可变借用，“收归己有”是 `move` 闭包。

```js
// JavaScript —— 闭包会读、也会改它外面的变量；什么都没有复制
let count = 0;
const increment = () => { count += 1; };
increment();
increment();
console.log(count);                      // 2 —— 闭包改动了外面那个变量
```

上面这段 JavaScript 代码做的事：先准备一个变量 `count`，从 0 开始。`() => { count += 1; }` 是一个不带参数的箭头函数，它做的事是把 `count` 加 1；它被存进了变量 `increment`。调用两次 `increment()` 以后，`count` 变成了 2。注意 `count` 是在函数外面定义的，函数照样能改它，而且改的就是外面那一个，没有谁复制过一份。

```rust
// Rust —— 闭包借用它用到的东西，或者用 move 把它们变成自己的
fn main() {
    let mut count = 0;
    let mut increment = || count += 1;          // 要改 `count`：得可变借用它，所以 `increment` 得是 mut
    increment();
    // println!("{count}");                     // ❌ error[E0502]: `count` is already borrowed mutably（`count` 已经被 `increment` 借去改了，这里不能再读它）
    increment();
    println!("{count}");                        // 2 —— 没问题：`increment` 以后再也不用了
    let name = String::from("Ada");
    let greet = move || println!("hi {name}");  // move：闭包成了 `name` 的主人
    // println!("{name}");                      // ❌ error[E0382]: borrow of moved value（借用了已经被移走的值 `name`）
    greet();                                    // hi Ada
}
```

上面这段 Rust 代码做的事：`increment` 这个闭包要给 `count` 加 1，所以它是可变地借用了 `count`。只要 `increment` 还可能被调用，这个可变借用就一直有效，所以夹在两次调用中间的那句 `println!` 被编译器拒绝了：同一时刻不能又有人借去改、又有人借来读。等 `increment` 再也不用了，`count` 就解放了，于是第二次调用之后打印出 2。接着的 `greet` 是一个 `move` 闭包，它把 `name` 收归己有；外面再想打印 `name` 就不行了。调用 `greet()` 照样打印 `hi Ada`。

`move` 只对那些不是 `Copy` 的值有影响，比如一个 `String`：闭包成了这个值的主人，外面的变量就不能再用它。对 `Copy` 类型，比如 `i32`，`move` 只是复制一份，外面的变量照旧能用。只要闭包要比“写它的那个地方”活得更久，就得写 `move`：把闭包从函数里返回出去（下面的 `make_adder`），或者把它交给一个线程（[第 13 章 — 并发](ch13-concurrency.md)），都属于这种情况。

### Fn、FnMut 和 FnOnce

一个闭包对它捕获的值做了什么，决定了它实现三张 trait 清单中的哪一张。

> **📖 名词解释**（这一节的词）
> - **`Fn`**：一张能力清单，意思是“这个闭包只读它捕获的东西，调用多少次都行”。
> - **`FnMut`**：另一张清单，意思是“这个闭包会改它捕获的东西；可以调用多次，但每调用一次，捕获的东西可能就变了”。
> - **`FnOnce`**：第三张清单，意思是“这个闭包会把捕获的东西交出去，所以只能调用一次”。
> - **实现（implement，简写 impl）**：为一个类型把清单上的事情真正做出来。第 10 章讲过。

> **💡 生活比喻**
> `Fn` 闭包像借一本书来翻看：看完书还是原样，想翻几次就翻几次。`FnMut` 闭包像借一本可以往上写字的笔记本：每写一次，本子就变一个样，写几次都行，但拿着它的人得先声明“我手里这本是要写的”。`FnOnce` 闭包像把东西送人：送出去一次，手里就空了。
>
> 对应到程序里：书、笔记本和送出去的东西，是闭包捕获的变量；翻看、写字、送人，是闭包对它们做的事。“声明我手里这本是要写的”，就是把存闭包的变量写成 `mut`。

```rust
// Rust —— 读、改、送走：三个闭包，三张不同的 trait 清单
fn call_twice(f: impl Fn()) { f(); f(); }

fn main() {
    let name = String::from("Ada");
    let greet = || println!("hi {name}");       // Fn —— 它只是读 `name`，`name` 还是外面的
    call_twice(greet);                          // hi Ada，打印两次
    let mut count = 0;
    let mut tick = || count += 1;               // FnMut —— 它会改 `count`
    tick();
    tick();
    // call_twice(tick);                        // ❌ error[E0525]: this closure only implements `FnMut`（这个闭包只会 FnMut，不会 Fn）
    println!("{count}");                        // 2
    let give_away = || name;                    // FnOnce —— 它把 `name` 交出去，所以它得先拥有 `name`
    println!("{}", give_away());                // Ada
    // give_away();                             // ❌ error[E0382]: use of moved value（用了已经被移走的值 `give_away`）
}
```

上面这段 Rust 代码做的事：`call_twice` 是一个普通函数，它收一个闭包，调用两次。`greet` 只读 `name`，是 `Fn` 闭包，所以能交给 `call_twice`，打印两遍 `hi Ada`。`tick` 每次调用都给 `count` 加 1，是 `FnMut` 闭包；`call_twice` 要的是 `Fn`，所以那一行只能注释掉。`give_away` 交出的是 `name` 本身——它一调用，`name` 就被送出去了——所以是 `FnOnce` 闭包，第二次调用就不行了。

`Fn` 闭包可以调用任意多次；`FnMut` 闭包也可以，但存它的变量必须是 `mut` 的，因为每次调用都可能改掉它捕获的东西。`FnOnce` 闭包恰好只能调用一次：这一次调用就把它用掉了。三张清单是层层叠上去的——每个 `Fn` 闭包同时也是 `FnMut` 和 `FnOnce`，每个 `FnMut` 闭包同时也是 `FnOnce`。所以，一个要 `FnOnce` 的参数，任何闭包都收；一个要 `Fn` 的参数，只收那些只是读一读的闭包。普通的 `fn` 函数三张清单都实现了。参数也可以要求 `impl FnMut(i32) -> i32` 或 `impl FnOnce(i32) -> i32`。

### 闭包作参数和返回值

```js
// JavaScript —— 函数是一个值：可以传进去，也可以返回出来
function apply(f, x) {              // TypeScript 的写法：function apply(f: (x: number) => number, x: number)
  return f(x);
}
console.log(apply((x) => x * 2, 21));     // 42
function makeAdder(n) {             // 每次调用都交出一个新函数，它记得 `n`
  return (x) => x + n;
}
console.log(makeAdder(5)(1), makeAdder(10)(1));     // 6 11
```

上面这段 JavaScript 代码做的事：`apply` 是一个函数，它收两个参数——一个函数 `f` 和一个数 `x`——然后交出 `f(x)`，也就是“把 `x` 交给 `f` 去算”。所以 `apply((x) => x * 2, 21)` 的结果是 42：函数和数字一样，可以被当作值传给别的函数。`makeAdder` 更进一步：它收一个数 `n`，交出一个新的箭头函数 `(x) => x + n`。这个新函数记住了当时那个 `n`，所以 `makeAdder(5)(1)` 是 6，`makeAdder(10)(1)` 是 11。注释里提到的 TypeScript，是给 JavaScript 加上类型标注的一种写法：`f: (x: number) => number` 的意思是“`f` 是一个收数字、交出数字的函数”。

```rust
// Rust —— “任何从 i32 到 i32 的函数”写成 impl Fn(i32) -> i32
fn apply(f: impl Fn(i32) -> i32, x: i32) -> i32 { f(x) }

fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    // |x| x + n                    // ❌ error[E0373]: closure may outlive the current function, but it borrows `n`（闭包可能比当前函数活得久，它却只是借用了 `n`）
    move |x| x + n                  // ✅ move：闭包有了一份自己的 `n`
}

fn make_operation(kind: &str) -> Box<dyn Fn(i32) -> i32> {
    // 两个闭包的类型不同；impl Fn 只许一种类型，Box<dyn Fn> 两种都能装
    if kind == "double" { Box::new(|x| x * 2) } else { Box::new(|x| x + 2) }
}

fn main() {
    println!("{} {}", apply(|x| x * 2, 21), make_adder(5)(1));         // 42 6
    println!("{}", make_operation("double")(21));                       // 42
}
```

上面这段 Rust 代码做的事：`apply` 的第一个参数写成 `impl Fn(i32) -> i32`，读作“任何一个收 `i32`、交出 `i32` 的闭包”。`make_adder` 返回的也是一个这样的闭包。注释掉的那一行没有写 `move`：闭包只是借用了 `n`，可 `n` 在函数结束时就没了，闭包却还要活下去，编译器不允许，报 `E0373`。加上 `move`，闭包有了一份自己的 `n`，问题就没了。`make_operation` 按 `kind` 返回两种闭包中的一种：这两种闭包的类型不同，`impl Fn` 只能代表一种，所以要换成 `Box<dyn Fn(i32) -> i32>`——把闭包装进信封，两种都能装。

- `impl Fn(i32) -> i32` 就是第 10 章的 `impl Trait`，相当于 TypeScript 里的 `(x: number) => number`；写全了是 `fn apply<F: Fn(i32) -> i32>(f: F, x: i32)`。
- 被返回的闭包不能借用任何会随函数一起消失的东西，所以要 `move`。写成 `-> impl Fn(i32) -> i32`，函数只能返回一种具体的闭包；要装好几种，比如放进一个列表（`Vec<Box<dyn Fn(i32) -> i32>>`）或结构体的一个字段里，类型就得是 `Box<dyn Fn(i32) -> i32>`，和第 10 章一样。

### 进阶（选读）：每个计数器记住自己的数

读不懂可以先跳过，不影响后面的章节。

上一节的 `make_adder` 交出一个闭包。那个闭包只是读它记下的 `n`，从来不改它。这一节换一种也很常见的用法：交出来的闭包要**改**自己记下的东西。JavaScript 里有一个经典的例子，计数器。

```js
// JavaScript —— makeCounter 每被调用一次，就造出一个新的、互不相干的计数器
function makeCounter() {
  let count = 0;                     // 每次进到 makeCounter，都新造一个 count，从 0 开始
  return () => { count += 1; return count; };
}
const a = makeCounter();
const b = makeCounter();
console.log(a(), a(), b());          // 1 2 1
console.log(a(), b());               // 3 2 —— a 和 b 各数各的
```

上面这段 JavaScript 代码做的事：`makeCounter` 是“造计数器”的函数。每调用它一次，它就新造一个变量 `count`（次数），从 0 开始。然后交出一个箭头函数。这个箭头函数没有参数，做的事有两步：把 `count` 加 1，再把加完以后的 `count` 交出来。花括号体里要靠 `return` 交出结果。`a` 和 `b` 是两次分别造出来的计数器。`a` 被调用三次，得到 1、2、3。`b` 被调用两次，得到 1、2。它们各记各的 `count`，互不干扰。

```rust
// Rust —— 返回的闭包要改自己记下的 count：拿到它的人得写 mut
fn make_counter() -> impl FnMut() -> i32 {
    let mut count = 0;                  // 闭包要改这一份，所以它是 mut 的
    move || { count += 1; count }       // move：count 归闭包自己所有
}

fn main() {
    let mut a = make_counter();         // a 每调用一次自己就会变，所以 a 也是 mut 的
    let mut b = make_counter();
    println!("{} {} {}", a(), a(), b());   // 1 2 1
    println!("{} {}", a(), b());           // 3 2
}
```

上面这段 Rust 代码做的事和 JavaScript 那段一样。打印的也是 `1 2 1` 和 `3 2`。想亲眼看，就把它换进 `hello` 项目的 `src/main.rs`，运行一次 `cargo run`。和 `make_adder` 比，有三处不一样，全都来自“闭包要改东西”这一件事：

- 返回类型是 `impl FnMut() -> i32`，不是 `impl Fn() -> i32`。括号是空的，意思是这个闭包不收参数。闭包会改 `count`，它是 `FnMut` 闭包。三种闭包是前面“Fn、FnMut 和 FnOnce”那一节讲的。
- `count` 要写成 `let mut count`。闭包拿进去的那一份能不能改，看的是原来这个变量能不能改。打比方：闭包带走的是 `count` 的复印件。原来那份不许改，复印件也就不许改。
- `a` 和 `b` 也要写 `let mut`。调用一个会改东西的闭包，就是在改存它的那个变量。

这里同样要写 `move`，这一点和 `make_adder` 一样。原因也一样：闭包要被返回出去，不能只借函数里的东西，得把它带走。少了它会怎样，见本章常见错误二的后一半。`count` 是 `i32`，属于 `Copy` 类型。所以 `move` 只是把 0 复制一份，交给新造的闭包。每调用一次 `make_counter()`，就复制一份新的 0。两个计数器各拿一份，所以各数各的。

Rust 那段代码的第 4 行是 `move || { count += 1; count }`，行号把第一行注释算进去了。把这段代码整个换进 `src/main.rs`、第一行就是那条注释的话，它在你的文件里也是第 4 行。编译器报错时数的就是这个行号。这一行的花括号里有两句。前一句 `count += 1;` 末尾有分号，是给 `count` 加 1。后一句只有一个 `count`，末尾没有分号。这是第 4 章“代码也能算出一个值”那一节讲的：花括号里最后一句不加分号，就是把它交出去。

代码里一共有三个 `let mut`，分别写在 `count`、`a`、`b` 前面。少写任何一个，编译器都会拦下来。它还会在 `help`（帮助）里告诉你该把 `mut` 加回哪一行。其中少写 `a` 前面那个会怎样，见常见错误二的前一半。那里的变量叫 `tick`，不叫 `a`。错误二里两种少写都有：前一半讲少写 `mut`，后一半讲少写 `move`。

***

## 迭代器对比数组方法

> **📖 名词解释**（这一节的词）
> - **迭代器（iterator）**：一条传送带，每次吐出一个元素，直到没有为止。
> - **适配器（adapter）**：搭在迭代器这条传送带上加工元素的方法，比如 `map`、`filter`。它只记下“要做什么”，不动手。
> - **惰性（lazy）**：先记下要做什么，等到真正需要结果时才动手。
> - **消费方法（consuming method）**：站在传送带末端把元素收走的方法，比如 `collect`、`sum`、`count`。它一出手，整条传送带才转起来。
> - **`collect`**：把传送带上的元素收进一个容器，比如一个 `Vec`。
> - **回调函数（callback）**：交给一个方法、由这个方法去调用的函数，比如交给 `map` 的 `(x) => x * 2`。
> - **生成器（generator）**：JavaScript 里一种特殊的函数，写法是 `function*`。调用它不会马上运行里面的代码，而是交出一个可以逐个“要下一个”的对象。

在 JavaScript 里，`map`、`filter` 这些方法一调用就立刻执行：`map` 把整个数组走一遍，交出一个新数组；下一个方法再去走这个新数组。Rust 里同名的这些方法叫**适配器**：`map` 和 `filter` 只是把“要做什么”记下来，什么也不运行，直到一个**消费方法**——比如 `collect`、`sum` 或 `count`——或者一个 `for` 循环来要元素。这时整条链才一个元素一个元素地从头跑到尾，中途不造任何列表。（生成器也是惰性的，但数组方法不是。）

> **💡 生活比喻**
> JavaScript 的数组方法像流水线上一台台“整箱处理”的机器：`map` 把一整箱零件倒出来，每个都加工一遍，再装进一个新箱子；`filter` 又把这箱倒出来，挑一遍，再装一箱。Rust 的迭代器像一条真正的传送带：`map`、`filter` 是传送带旁的加工站，零件一个一个经过。关键在于：传送带末端没有人站着收东西，传送带就不动。
>
> 对应到程序里：箱子是数组，加工站是适配器，站在末端收东西的人是消费方法（比如 `collect`）。

```js
// JavaScript —— 每个数组方法都立刻执行，并把一个新数组交给下一个方法
const nums = [1, 2, 3, 4, 5, 6];
const doubled = nums.map((x) => x * 2);              // 从这一行起，第二个数组就存在了
const big = doubled.filter((x) => x > 5);            // 第三个数组
const total = big.reduce((sum, x) => sum + x, 0);    // 回调函数在前，起始值在后
console.log(doubled, big, total);                    // [ 2, 4, 6, 8, 10, 12 ] [ 6, 8, 10, 12 ] 36
```

上面这段 JavaScript 代码做的事：`nums` 是一个装着 1 到 6 的数组。`map((x) => x * 2)` 对每一项都调用一次箭头函数——这种交给方法去调用的函数叫回调函数（callback）——把每一项变成两倍，交出一个新数组 `doubled`。`filter((x) => x > 5)` 只留下大于 5 的项，又交出一个新数组 `big`。`reduce` 把整个数组“折叠”成一个值：它带着一个累积值从头走到尾，每一步都调用回调函数，用“上一步的累积值 `sum`”和“当前这一项 `x`”算出新的累积值；写在后面的 `0` 是累积值的起点。于是 `total` 是 6 + 8 + 10 + 12 = 36。到这儿，连同原来的 `nums`，一共是三个数组。

```rust
// Rust —— map 和 filter 只描述步骤；collect 和 fold 才真正运行它们
fn main() {
    let nums = vec![1, 2, 3, 4, 5, 6];
    let doubled: Vec<i32> = nums.iter().map(|x| x * 2).collect();          // collect：运行整条链，造出一个 Vec
    let big: Vec<i32> = doubled.iter().copied().filter(|x| *x > 5).collect();   // copied：交出数字本身，而不是指向数字的引用
    let total = big.iter().copied().fold(0, |sum, x| sum + x);             // fold：起始值在前，闭包在后
    println!("{doubled:?} {big:?} {total}");                               // [2, 4, 6, 8, 10, 12] [6, 8, 10, 12] 36
    let loud = nums.iter().map(|x| { println!("mapping {x}"); x * 2 });    // 一个惰性的计划：现在还什么都不打印
    println!("nothing has run yet");                                       // 这一行先出现
    let again: Vec<i32> = loud.collect();                                  // 直到这时才打印 "mapping 1" … "mapping 6"
    println!("{again:?}");                                                 // [2, 4, 6, 8, 10, 12]
}
```

上面这段 Rust 代码做的事：前半段和 JavaScript 那段一样，`map`、`filter`、`collect` 造出 `doubled` 和 `big`，`fold` 算出 36，打印的结果分毫不差。后半段是专门用来看“惰性”的：`loud` 是一条只写好了计划的迭代器链，每映射一项都要打印一句 `mapping …`；可它造好之后什么也没打印，反倒是后面那句 `nothing has run yet` 先出现。直到 `loud.collect()` 真正来要元素，六句 `mapping` 才一口气冒出来。

`reduce` 和 `fold` 干的是同一件事——都是一个带两个参数的函数，累积值在前——但参数的顺序正好相反：`reduce(callback, start)` 是回调函数在前、起始值在后；`fold(start, closure)` 是起始值在前、闭包在后。`fold` 一定要给起始值；`reduce` 不给的话，就拿数组的第一个元素当起始值，碰上空数组则会抛出一个异常。把 `collect` 去掉，就什么也不会运行：编译器会警告说这个迭代器没有被用上。

### 进阶：用最简单的话再说一遍：闭包和迭代器

这一章前面出现了很多词：捕获、借用、`move`、`Fn`、`FnMut`、`FnOnce`、适配器、消费方法、惰性。词一多，人就容易糊涂。这一节先把这些词放到一边，只用最简单的话，把两样东西各说成一句。

- **闭包**：一张写着“要做的事”的便条。上面除了要做的步骤，还顺手记下了它用到的、外面的变量。
- **迭代器**：一条传送带。`map`、`filter` 是在传送带旁边记下要加的加工站，这是画图纸，这时不开工。要等最后 `collect` 或 `for` 来收东西，才照着图纸开工。

> **💡 生活比喻**
> 便条的比方，这一章开头讲过：闭包是一张写着“要做的事”的便条。上面除了要做的步骤，还顺手记下了几个常用的电话号码。以后不管谁拿着这张便条，都能照着号码打过去。传送带的比方，前面“迭代器对比数组方法”那一节讲过：迭代器是一条传送带，旁边装着一台台加工站，零件一个一个传过去。关键在于：传送带末端没有人站着收东西，传送带就不动。这一节多说一句：`map`、`filter` 做的事，是在传送带旁边记下要加的加工站、它要做什么。这一步是画图纸。图纸画好了，传送带还是那条传送带，只是还没开。
>
> 对应到程序里：便条上“要做的步骤”是闭包的代码。便条上“记下的电话号码”，是它记住的外面的变量，专业名字叫**捕获**。传送带是迭代器。记在传送带旁边的加工站，是 `map`、`filter` 这些方法，专业名字叫**适配器**。照着图纸开工、站在末端收东西的人，是 `collect` 这样的**消费方法**，或者一个 `for` 循环。先画图纸、不开工，专业名字叫**惰性**。

先看闭包。下面这段代码里，闭包用到了外面的一个变量：

```rust
// Rust —— 便条上顺手记下它用到的 bonus
fn main() {
    let bonus = 10;                        // 外面的一个变量
    let add_bonus = |x| x + bonus;         // 便条上记下 bonus
    println!("{}", add_bonus(5));          // 15 —— 便条上记的 bonus 是 10
}
```

上面这段 Rust 代码做的事，逐行看。行号把第一行注释算进去：

- 第 3 行造了一个变量 `bonus`（奖金），它的值是 10。
- 第 4 行是一个闭包，存进了 `add_bonus`（加奖金）。它就是一张便条。两条竖线之间写的是参数，也就是交给它的东西。这里只有 `x`。竖线后面写的是它要做的活：`x + bonus`。活里用到了 `bonus`。可 `bonus` 不是传进来的，是它从外面记下的变量。便条上就顺手记下了 `bonus`。
- 第 5 行调用 `add_bonus(5)`。把 5 当作 `x` 交给它。它照着便条上记的 `bonus` 是 10，算出 5 + 10，打印 `15`。

这就是“捕获”：闭包把外面用到的变量记下来，留着自己用。JavaScript 的闭包也这么干。Rust 只多管一件事：闭包记下来的这些东西，是借来用的，还是归它自己的。这些是前面“捕获变量：借用还是移动”那一节讲的，这里不再重复。

再看迭代器。下面这段代码里，`map` 后面那对花括号里有一句打印。看它什么时候才打印：

```rust
// Rust —— map 只是画图纸：collect 一来收东西，花括号里的活才开始干
fn main() {
    let nums = vec![1, 2, 3];
    let plan = nums.iter().map(|x| {               // 只是画图纸：花括号里的活一样也还没干
        println!("working on {x}");
        x * 2
    });
    println!("plan is ready");                        // 这一行先出现
    let result: Vec<i32> = plan.collect();            // collect 一来收东西，才打印 working on 1、2、3
    println!("{result:?}");                           // [2, 4, 6]
}
```

运行它，程序自己打印五行。cargo 打印的 `Compiling`、`Finished`、`Running` 三行不算。五行是：先 `plan is ready`（图纸画好了），再三句 `working on`（正在加工），最后 `[2, 4, 6]`。逐行看：

- 第 3 行，`nums` 是一列数：1、2、3。
- 第 4 行到第 7 行是一整句，画的是一张图纸。`nums.iter()` 是传送带。`map` 是在传送带旁边记下一个加工站。`plan`（计划）里存的就是这条传送带，连同记下的加工站。这时传送带还没开。
- 加工站里写的活有两步：打印一句 `working on`，再把数乘 2。画图纸时只是写下这些活。所以这时候一句 `working on` 都没打印。
- 第 8 行打印 `plan is ready`。它先出现，证明上面真的没开工。
- 第 9 行 `collect()` 来收东西了。它照着图纸开工，传送带这才开起来。一口气打印三句 `working on`，算出三个新数，存进 `result`（结果）。
- 第 10 行打印 `[2, 4, 6]`。

传送带是这样开起来的。链上排在后面的站，向前面的站要东西。`collect` 排在最后，它向排在它前面的 `map` 要东西。要一个，`map` 才向传送带要一个数、加工一个。排在后面的站不要了，前面的站就不做。

这里没有写 `.copied()`，下面 `for` 循环那段也没写。规则是这样。`nums.iter()` 放上传送带的是指向数字的引用，也就是 `&i32`（第 7 章讲过）。只要链上算出了新的数字，比如这里的 `map` 把数乘 2，收进 `Vec` 时就不用 `.copied()`。只有想把传送带上的数字原样收进 `Vec`，比如 `filter` 完不再 `map`，才要接一个 `.copied()`。后面“三条规则”的第二条说的也是它。

`for` 循环也算“来收东西的人”。一进循环，传送带就开：

```rust
// Rust —— for 循环也是一样：一进循环，传送带才开
fn main() {
    let nums = vec![1, 2, 3];
    for doubled in nums.iter().map(|x| x * 2) {
        println!("{doubled}");               // 2、4、6，各占一行
    }
}
```

上面这段 Rust 代码做的事：`for` 后面的 `nums.iter().map(|x| x * 2)` 是一条传送带，旁边记好了加工站 `map`。图纸已经画好，只是还没开工。循环每转一圈，就向它要一个数。要一个，它才加工一个。加工出来的数交给 `doubled`（翻倍后的数），打印 `2`、`4`、`6`，各占一行。

为什么要先画图纸，不直接干活？因为图纸画好以后，还能接着加站。比如只想要前两个。可以再接一个站，叫 `.take(2)`，接在 `map` 后面、`collect` 前面。`take(2)` 只放行两个。后面“调整序列的形状”那一节会讲它。接上它以后，排在后面的 `take` 放行两个就不要了。前面的 `map` 就不做。后面用不上的数，真的不用加工。想亲眼看一遍，做本章练习里的“传送带在哪儿停下”那一题。

回头再看这一章前面的几句话，现在能读懂了：

- 这一章开头的名词表说“惰性：先记下要做什么，等到真正需要结果时才动手”。记下的就是图纸。动手，就是 `collect` 或 `for` 来收东西。
- 开头还说“一条链什么也不干，直到有东西来消费它”。消费它，就是来收东西。
- “迭代器对比数组方法”那一节的名词表里，适配器那一条说：只记下“要做什么”，不动手。适配器就是 `map`、`filter` 这些加工站。

### iter()、into_iter() 和 iter_mut()

> **📖 名词解释**（这一节的词）
> - **`Vec`**：可以变长变短的列表。第 5 章讲过。
> - **`&i32` 和 `&mut i32`**：指向一个数字的引用，也就是“指路牌”。只读的是 `&i32`，可以借去改的是 `&mut i32`。第 7 章讲过。
> - **`Iterator` trait**：规定“怎样当迭代器”的能力清单。第 10.1 章讲过。
> - **`Option<T>`**：一个盒子，里面可能有一个 `T`，也可能什么都没有（`Some` / `None`）。第 6 章讲过。

```rust
// Rust —— 从一个 Vec 得到迭代器的三种办法；它们交出的元素不一样
fn main() {
    let mut nums = vec![1, 2, 3];
    let sum: i32 = nums.iter().sum();                  // iter()：元素是 &i32 —— Vec 只是借出去
    for n in nums.iter_mut() {                  // iter_mut()：元素是 &mut i32 —— 和 `for n in &mut nums` 一样
        *n *= 10;
    }
    println!("{sum} {nums:?}");                        // 6 [10, 20, 30]
    println!("{}", nums.into_iter().sum::<i32>());     // 60 —— into_iter()：元素是 i32；Vec 被用掉了
    // println!("{nums:?}");                           // ❌ error[E0382]: borrow of moved value（借用了已经被移走的值 `nums`）
}
```

上面这段 Rust 代码做的事：同一个 `Vec`，有三种办法把它变成迭代器，区别在于传送带上交出来的东西是什么。`iter()` 交出的是每个数字的引用 `&i32`：`Vec` 只是借出去，还在自己手里，所以后面还能接着用。`iter_mut()` 交出的是可以借去改的引用 `&mut i32`，循环里的 `*n *= 10` 把每一项都乘以 10，`nums` 变成了 `[10, 20, 30]`；这个写法和 `for n in &mut nums` 完全一样。`into_iter()` 交出的是数字本身 `i32`：它们一个一个从 `Vec` 里搬走了，`Vec` 就用掉了，之后再想打印 `nums`，编译器报 `E0382`。三个数的和先是 6，乘以 10 之后是 60。

三种办法交回的都是一个**迭代器**：一个实现了 `Iterator` trait 的值。这张清单的核心只有一个方法，`fn next(&mut self) -> Option<Self::Item>`——交出下一个元素，到了尽头就交出 `None`。`for` 循环和下面的每一个方法，都是靠一遍遍调用 `next` 来拿元素的。

下面有三条规则，整章都成立：

1. `map`、`position`、`any`、`all` 把元素本身交给闭包，而 `filter` 和 `find` 交给闭包的是元素的一个*引用*（所以才有 `*x`）。
2. `.iter().copied()` 把每个 `&T` 变成 `T` 本身的一份复印件（只对 `Copy` 类型管用）。不写它的话，`filter` 交给闭包的就是一个 `&&i32`：`*x > 5` 是在拿一个 `&i32` 和数字比大小，编译不过（要写成 `**x > 5` 才行），而且 `collect` 造出来的也会是 `Vec<&i32>`。
3. `collect` 和 `sum` 需要知道它们要产出哪种类型：把类型写在 `let` 上，像 `let doubled: Vec<i32>`；或者写在方法上，像 `.collect::<Vec<_>>()`。

另外，`for n in &nums` 就是 `iter()`；`for n in nums` 就是 `into_iter()`。

> **💡 生活比喻**
> `iter()` 交出的是一张张指路牌，上面写着“数字在那里”。`.copied()` 照着指路牌走过去，把数字复印一份，交出复印件本身——复印件是你自己的，想怎么算就怎么算。
>
> 对应到程序里：指路牌是 `&i32`，复印件是 `i32`。数字这类 `Copy` 类型复印起来不费什么，所以可以这么做；`String` 这样的大东西就不行。

### 查找、判断和折叠

```rust
// Rust —— 每个消费方法都拉着元素穿过迭代器，最后交出一个值
fn main() {
    let nums = vec![4, 8, 15, 16, 23, 42];
    let found = nums.iter().copied().find(|x| *x > 20);          // find：相当于 nums.find(x => x > 20)
    println!("{found:?}");                                       // Some(23) —— 找不到就是 None；find 找不到时给 undefined
    println!("{:?}", nums.iter().copied().position(|x| x > 20)); // Some(4) —— 或者 None；findIndex 和 indexOf 找不到时给 -1
    println!("{} {}", nums.iter().copied().any(|x| x % 2 == 1), nums.iter().copied().all(|x| x > 0)); // true true
    println!("{}", nums.iter().copied().filter(|x| *x > 15).count());   // 3 —— 相当于 filter(...).length
    println!("{}", nums.iter().copied().sum::<i32>());           // 108 —— 这里类型写在 turbofish 里
    let product = nums.iter().copied().fold(1, |acc, x| acc * x);   // 起始值和每一步做什么，都随你定
    println!("{product}");                                       // 7418880
}
```

上面这段 Rust 代码做的事，可以对着 JavaScript 的数组方法一个一个看：

- `find` 相当于 JavaScript 的 `arr.find(f)`：把数组从头走到尾，交出第一个让回调函数给出 `true` 的元素，找不到交出 `undefined`（JavaScript 里表示“这里没有值”的特殊值）。Rust 的 `find` 交出的是 `Option`：找到了是 `Some(23)`，找不到是 `None`。
- `position` 相当于 `findIndex`：交出第一个符合条件的元素的编号（下标），这里是 4。找不到时，`findIndex` 和 `indexOf` 给 `-1`，Rust 给 `None`。（`indexOf` 是按值找下标，`findIndex` 是按条件找下标。）
- `any` 相当于 `some`（“有没有至少一个满足条件？”），`all` 相当于 `every`（“是不是每一个都满足？”）。这个数组里有奇数，所以 `any` 是 `true`；全是正数，所以 `all` 也是 `true`。
- `filter(…).count()` 相当于 `arr.filter(f).length`：先筛出大于 15 的元素，再数一数，是 3 个。
- `sum` 把所有元素加起来，是 108。它和 `collect` 一样要知道产出什么类型，这次写在 `::<i32>` 里；这种写在方法名后面的 `::<类型>` 写法有个名字，叫 turbofish。
- `fold(1, |acc, x| acc * x)` 从 1 开始，把所有元素乘起来，得到 7418880。

`any` 和 `all` 对应 `some` 和 `every`，而且和它们一样，碰到第一个能决定答案的元素就停下。`sum` 负责加；`fold` 是它们里最通用的：`sum` 和 `count` 都是它的特例。

### 调整序列的形状

```rust
// Rust —— 给序列改形状的适配器：全是惰性的，而且谁都不改动 `nums` 和 `names`
fn main() {
    let nums = vec![1, 2, 3, 4, 5];
    let names = ["Ada", "Grace", "Linus"];
    let first: Vec<i32> = nums.iter().copied().take(3).collect();          // take(3)：相当于 nums.slice(0, 3)
    let rest: Vec<i32> = nums.iter().copied().skip(2).collect();           // skip(2)：相当于 nums.slice(2)
    let joined: Vec<i32> = nums.iter().copied().chain([6, 7]).collect();   // chain：相当于 [1, 2].concat([3, 4])
    let backwards: Vec<i32> = nums.iter().copied().rev().collect();        // rev：相当于 [...nums].reverse()
    let numbered: Vec<(usize, &i32)> = nums.iter().enumerate().collect(); // enumerate：交出 (下标, 元素)，相当于 entries()
    let pairs: Vec<(i32, &str)> = nums.iter().copied().zip(names).collect();   // zip：把两个序列配成对 —— 数组没有 zip 方法
    println!("{first:?} {rest:?} {joined:?} {backwards:?}"); // [1, 2, 3] [3, 4, 5] [1, 2, 3, 4, 5, 6, 7] [5, 4, 3, 2, 1]
    println!("{numbered:?}");                                 // [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5)]
    println!("{pairs:?}");                                    // [(1, "Ada"), (2, "Grace"), (3, "Linus")]
}
```

上面这段 Rust 代码做的事：这一组适配器不改每个元素本身，而是改序列的形状。对着 JavaScript 的写法看：

- `take(3)` 只取前 3 个，相当于 `arr.slice(0, 3)`（`slice` 从数组里截一段出来：第一个参数是起点，第二个参数是终点，不包含终点）；`skip(2)` 跳过前 2 个，相当于 `arr.slice(2)`。
- `chain([6, 7])` 把另一个序列接在后面，相当于 `[1, 2].concat([3, 4])`（`concat` 把两个数组拼成一个新数组）。
- `rev()` 让传送带倒着走，交出来的元素顺序就反了，相当于 `[...nums].reverse()`（`...` 是展开运算符，先把数组复制一份，`reverse` 再把这份副本整个翻转）。因为它只是倒着走，`collect` 造出来的是一个新列表，原来的 `Vec` 一点没变。
- `enumerate()` 给每个元素配上它的下标，交出 `(下标, 元素)` 这样的对，相当于 `arr.entries()`。类型里的 `usize` 是用来数个数、当下标的那种整数。
- `zip(names)` 把两条传送带并排着走，每次各取一个配成一对：第一个数字配第一个名字，第二个配第二个。JavaScript 的数组没有 `zip` 方法，想做同样的事得自己写。

`zip` 走到较短的那个序列的尽头就停：`names` 只有三个，所以只配出三对。

### 进阶：筛掉不合格的结果：`filter_map`

前面的链都是对已有的元素加工。真实的项目里还有很常见的一步：把一段文字解析成数字。有的解析得成，有的解析不成。这时要把两件事一起做：解析得成的留下来，解析不成的丢掉。`filter_map` 就是干这个的一站。它的名字是 `filter` 和 `map` 合起来的。一站做两件事：先像 `map` 那样变换每个元素，再像 `filter` 那样把不合格的丢掉。

> **📖 名词解释**（这一节的词）
> - **`filter_map`**：`filter` 和 `map` 合成的一站。它把每个元素交给闭包，要闭包交出一个 `Option` 盒子。`Some(值)` 就留下这个值，`None` 就丢掉这一项。

先看 JavaScript 怎么写：

```js
// JavaScript —— map 以后再 filter：把解析不成数字的那几项（NaN）丢掉
const inputs = ["12", "7", "oops", "40"];
const numbers = inputs.map((s) => Number.parseInt(s, 10)).filter((n) => !Number.isNaN(n));
console.log(numbers);                            // [ 12, 7, 40 ]
```

上面这段 JavaScript 代码做的事：`inputs`（输入的文字）是四段文字。`map` 先对每一段调用 `Number.parseInt(s, 10)`，把文字解析成整数。第二个参数 `10` 的意思是“按十进制”。`"12"` 解析成 12。`"oops"` 里一个数字都没有，得到的是 `NaN`，意思是“这不是一个数”（第 1 章讲过）。接着 `filter` 把 `NaN` 丢掉。`Number.isNaN(n)` 是在问“`n` 是不是 NaN”。前面的 `!` 把答案反过来。所以留下的是“不是 NaN”的那几项，结果是 `[ 12, 7, 40 ]`。

```rust
// Rust —— filter_map：一步做完“转换，不合格的丢掉”
fn main() {
    let inputs = ["12", "7", "oops", "40"];
    let numbers: Vec<i32> = inputs.iter()
        .filter_map(|s| s.parse::<i32>().ok())   // parse 给 Result；ok() 把它变成 Option
        .collect();
    println!("{numbers:?}");                      // [12, 7, 40]
}
```

上面这段 Rust 代码做的事和 JavaScript 那段一样，结果也是 `[12, 7, 40]`。可链上只用了 `filter_map` 一站。逐行看。行号把第一行注释算进去：

- 第 3 行，`inputs` 是同样四段文字。
- 第 4 行到第 6 行是一整句。`inputs.iter()` 是传送带，`filter_map` 是加工站。`collect` 在末端收东西，收进 `numbers`（解析出来的数）。
- 第 5 行是加工站里的活。`filter_map(|s| …)` 把每个元素交给闭包。元素是一段文字，交到闭包手里就是 `s`（一段文字）。闭包里写的是 `s.parse::<i32>().ok()`，这一串分两层，从里往外看。
- 里层 `s.parse::<i32>()` 把一段文字解析成 `i32` 这种数字（第 2 章讲过）。它交出的是一个 `Result` 盒子：解析得成是 `Ok(数字)`，解析不成是 `Err(错误)`（第 9 章讲过）。
- 外层 `.ok()` 把它变成 `Option` 盒子：`Ok(数字)` 变 `Some(数字)`，`Err` 变 `None`。
- `filter_map` 看闭包交回来的盒子。`Some` 就把里面的值放到传送带上，`None` 就当这一项没来过。
- 所以 `"12"`、`"7"`、`"40"` 解析出来的数字 12、7、40 留下。`"oops"` 解析不出来，悄悄丢掉。最后打印 `[12, 7, 40]`。

什么时候该用它：链上某一步可能成功、可能失败，比如这里的 `parse`。它交出 `Option` 或 `Result`。失败的那些你不在乎，丢掉就行。失败不能丢的时候，别写 `.ok()`。老老实实用 `for` 循环加 `match`，把每一种情况都处理到（第 9 章）。JavaScript 那段也一样悄悄丢掉了 `"oops"`。想告诉用户“第 3 项解析不出来”，两边都得换成 `for` 循环。

### 用 collect 收进 Vec、HashMap 或 String

> **📖 名词解释**（这一节的词）
> - **`HashMap`**：按键查值的表。第 5 章讲过。
> - **`&str` 和 `String`**：一段借来的文字，和自己拥有一份的文字。第 3 章讲过。
> - **`FromIterator`**：一张能力清单，意思是“能把一条传送带上的元素收进来”。

```rust
// Rust —— collect 你说要什么就造什么：一个 Vec、一个 HashMap、一个 String
use std::collections::HashMap;

struct User { id: u32, name: String }

fn main() {
    let users = vec![User { id: 1, name: String::from("Ada") }, User { id: 2, name: String::from("Grace") }];
    // 编译器猜不出目标类型：把它写在 `let` 上（JavaScript 里相当于 Object.fromEntries）
    let by_id: HashMap<u32, &str> = users.iter().map(|u| (u.id, u.name.as_str())).collect();   // 一对一对的 (键, 值)
    println!("{:?}", by_id.get(&2));                   // Some("Grace")
    // let by_id = users.iter().map(|u| (u.id, u.name.as_str())).collect(); // ❌ error[E0283]: type annotations needed（需要写明类型）
    let names = users.iter().map(|u| u.name.clone()).collect::<Vec<_>>();   // 或者写在调用里：::<Vec<_>>
    println!("{names:?}");                            // ["Ada", "Grace"]
    let words = ["rust", "is", "fun"];
    let glued: String = words.iter().copied().collect();          // 一片片 &str，像 words.join("") 那样粘起来
    println!("{glued}");                                // rustisfun
}
```

上面这段 Rust 代码做的事：`collect` 像传送带末端的一个容器，你说要什么容器，它就把元素收进什么容器。第一处，`map` 把每个用户变成一对 `(编号, 名字)`，`collect` 把这些对收进一个 `HashMap`，于是 `by_id.get(&2)` 能按编号 2 查到 `"Grace"`，交出的是 `Some("Grace")`。这和 JavaScript 的 `Object.fromEntries(pairs)` 很像：它把一对对的键值收进一个普通对象。注释掉的那一行没有写出目标类型，编译器猜不出你要的是 `HashMap` 还是别的什么，报 `E0283`。第二处把类型写在了方法上：`::<Vec<_>>` 说“收进一个 `Vec`”，里面的 `_` 表示“元素是什么类型，你自己推”。第三处，传送带上的元素是一片片文字 `&str`，`collect` 把它们一个挨一个粘成一个 `String`，结果是 `rustisfun`，和 JavaScript 的 `words.join("")` 一样。

`collect` 对任何实现了 `FromIterator` 的类型都管用：`Vec`、`HashMap`（从 `(key, value)` 对收集）、`HashSet`、`String`（从 `char` 和 `&str` 收集），还有别的。想把一片片文字用分隔符连起来，先收进一个 `Vec`，再对它调用 `join`，和 JavaScript 里一样。

把一条链写成一串步骤，一行一个适配器，消费方法放在最后（第一个练习就是这么写的）。哪一步都不造列表，所以再长的链也不需要数组方法链里那些中间数组；至于在你的具体场景里是不是更快，要自己量一量。链不好读懂的时候，用 `let` 给中间结果起个名字，或者改用 `for` 循环。排序不是迭代器方法：`vec.sort_by(|a, b| b.cmp(a))` 把一个 `Vec` 从大到小排，相当于 `arr.sort((a, b) => b - a)`。

### 速查表：数组方法和迭代器

| JavaScript | Rust |
|---|---|
| `(x) => x * 2` / `(x) => { …; return y; }` | `\|x\| x * 2` / `\|x\| { …; y }` |
| 参数标注成 `(x: number) => number`（TypeScript） | 参数写成 `f: impl Fn(i32) -> i32` |
| 一个返回函数的函数 | `-> impl Fn(i32) -> i32`；要装好几种就写 `Box<dyn Fn(i32) -> i32>` |
| `arr.map(f)` / `arr.filter(f)` —— 立刻执行 | `.iter().map(f)` / `.filter(f)` —— 惰性，直到消费方法出手 |
| `arr.reduce((acc, x) => …, start)` | `.fold(start, \|acc, x\| …)` |
| `arr.find(f)` → 元素或 `undefined`；`findIndex` / `indexOf` → `-1` | `.find(f)` → `Option<T>`；`.position(f)` → `Option<usize>` |
| `arr.some(f)` / `arr.every(f)` | `.any(f)` / `.all(f)` |
| `arr.filter(f).length` / `arr.reduce((s, x) => s + x, 0)` | `.filter(f).count()` / `.sum()` |
| `arr.slice(0, n)` / `arr.slice(n)` | `.take(n)` / `.skip(n)` |
| `arr.map((x, i) => …)` / 数组没有 `zip` | `.enumerate()` / `.zip(other)` |
| `arr1.concat(arr2)` / `[...arr].reverse()` | `.chain(other)` / `.rev()` |
| `arr.join("")` / `Object.fromEntries(pairs)` | `.collect::<String>()` / `.collect::<HashMap<_, _>>()` |

***

## 进阶：这一章常见的三个错误

这一章的代码，闭包和迭代器各占一半。最容易卡住人的是三个小地方。下面一个一个看。

下面几段是写错的代码，看它错在哪就行。想亲眼看报错，就把它换进 `hello` 项目的 `src/main.rs`，运行一次。看完把它换下来，再换下一段。每段改好的代码也换进去运行一次，看它打印什么。操作办法和前面几章一样：

- 先把输入法切到英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。
- 用编辑器打开 `hello` 项目里的 `src/main.rs`。把要试的那段代码粘进去，原来的内容整个换掉。保存。
- 用文件资源管理器打开 `hello` 文件夹。在地址栏输入 `powershell`，按回车。提示符的最后是 `hello`，就说明对了。
- 在这个窗口里运行 `cargo run`。第一行中文注释可以不打。不打的话，报错里的行号各减 1，下面说的“代码第 N 行”也各减 1。

看报错只看三处，第 2 章说过。`error:` 或 `warning:` 开头的那一行是结论。`-->` 开头的那一行是地点。代码下面的箭头指出位置。别的行先不用管。

这一章有两种数行的说法：

- **代码第 N 行**：你打进 `main.rs` 的行，第一行注释也算。
- **报错第 N 行**：书里引的那段报错，从 `warning:` 或 `error:` 那一行数起。

下面的报错照 Windows 的屏幕抄，路径里的斜杠是 `\`。macOS 和 Linux 上写成 `src/main.rs`。

### 错误一：写了 `map`，没有人来收东西

在 JavaScript 里，`arr.map(f)` 一调用就立刻执行，交出一个新数组。照着这个印象，很容易把 Rust 写成下面这样：

```rust,ignore
// Rust —— ❌ 写了 map，没有接 collect，结果也没有人用
fn main() {
    let nums = vec![1, 2, 3];
    nums.iter().map(|x| x * 2);
    println!("{nums:?}");
}
```

这一次编译能通过，程序也跑了。第一次运行时，cargo 先打印一行 `Compiling`（正在编译），然后才是 `warning`。书里省略了 `Compiling` 那一行，从你输入的命令开始抄：

```bash
$ cargo run
warning: unused `Map` that must be used
 --> src\main.rs:4:5
  |
4 |     nums.iter().map(|x| x * 2);
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: iterators are lazy and do nothing unless consumed
...
[1, 2, 3]
```

`warning` 那一段完了，cargo 还会打印 `Finished`、`Running`（编译完成、正在运行）。然后才是程序打印的 `[1, 2, 3]`。书里用 `...` 省略了这些，还省略了另一句 `note`。报错里只画着一条竖线的行，是代码左边的边框，不用管。

按三处来看：

- **结论**（报错第 1 行）：`warning` 是“警告”。`unused` 是“没用上”，`that must be used` 是“必须被用上”。说的是你造出来的这个 `Map` 没有人用。`Map` 是“接了 `map` 这一站的传送带”的类型名。
- **地点**（报错第 2 行）：`src\main.rs:4:5`，代码第 4 行、第 5 个字符。数的时候，行首的空格也算一个字符。这一行开头有 4 个空格，所以第 5 个字符正是 `nums` 的 `n`。
- **箭头**（报错第 5 行）：`^^^^` 指着 `nums.iter().map(|x| x * 2)` 这一整句。

下面那行 `note` 是“说明”。它写的是 `iterators are lazy and do nothing unless consumed`。意思是“迭代器是惰性的，没有东西来消费它，它就什么也不做”。这正是前面刚讲过的：`map` 只是画图纸。第 4 行画好了图纸，这一句就结束了。没有人来收东西，传送带没开。乘 2 的活一样也没干，算出来的结果也没人收，等于白写了。能证明这一点的，是上面那条警告。不是最后那行 `[1, 2, 3]`：那一行打印的是 `nums`，它本来就是 `[1, 2, 3]`。

为什么只是警告，不是报错：编译器不知道你是不是故意只画图纸。可它知道，造了传送带又不用，十有八九是忘了什么。所以它提醒一句，程序照常运行。

怎样改：在链的末尾接上 `collect`，把结果收进一个 `Vec`：

```rust
// Rust —— ✅ 链的末尾接上 collect：有人来收，传送带才开
fn main() {
    let nums = vec![1, 2, 3];
    let doubled: Vec<i32> = nums.iter().map(|x| x * 2).collect();
    println!("{doubled:?}");           // [2, 4, 6]
    println!("{nums:?}");              // [1, 2, 3] —— 原来的 Vec 没有变
}
```

上面这段 Rust 代码做的事：第 4 行接上了 `collect`。传送带开起来，三个数各乘 2，收进 `doubled`（翻倍后的数）。第 5 行打印 `[2, 4, 6]`。原来的 `nums` 没有变，第 6 行打印的还是 `[1, 2, 3]`。

还有一种也会出错的情况：把结果交给一个写明类型的变量，却不接 `collect`。

```rust,ignore
// Rust —— ❌ 把结果交给写明类型的变量，却忘了接 collect
fn main() {
    let nums = vec![1, 2, 3];
    let doubled: Vec<i32> = nums.iter().map(|x| x * 2);
    println!("{doubled:?}");
}
```

这时编译器不再只是警告，直接报错。结论那行是 `mismatched types`，“类型对不上”：

```text
error[E0308]: mismatched types
 --> src\main.rs:4:29
  |
4 |     let doubled: Vec<i32> = nums.iter().map(|x| x * 2);
```

再往下一行书里没抄，它太长。它的意思是：你说了要 `Vec<i32>`，等号后面交出来的却是一个 `Map`。`Map` 就是一条传送带，不是 `Vec`。改法一样，末尾接 `collect`。

### 错误二：闭包要改外面的变量，少写了一个词

少写的词有两个，一个是 `mut`，一个是 `move`。先说 `mut`。前面“捕获变量”那一节的例子里，`increment` 这个闭包要给 `count` 加 1。所以存它的变量写成了 `mut`。照着抄的时候，很容易漏掉。下面是同一个闭包，改名叫 `tick`（滴答一下），故意不写 `mut`：

```rust,ignore
// Rust —— ❌ 闭包要改 count，存闭包的变量却没写 mut
fn main() {
    let mut count = 0;
    let tick = || count += 1;
    tick();
    println!("{count}");
}
```

编译器报的错，只留重要的几行：

```text
error[E0596]: cannot borrow `tick` as mutable, as it is not declared as mutable
 --> src\main.rs:5:5
  |
4 |     let tick = || count += 1;
  |                   ----- calling `tick` requires mutable binding due to mutable borrow of `count`
5 |     tick();
  |     ^^^^ cannot borrow as mutable
help: consider changing this to be mutable
```

按三处来看：

- **结论**（报错第 1 行）：`tick` 没有声明成可变的，所以不能改它。`E0596` 这个编号第 5 章的常见错误里见过。说的都是“变量没写 `mut`，却有人要改它”。
- **地点**（报错第 2 行）：`src\main.rs:5:5`，代码第 5 行、第 5 个字符，空格也算。正是 `tick();` 这一句。
- **箭头**：有两组。`^^^^` 在代码第 5 行，指着 `tick`。`-----` 在代码第 4 行，指着 `count`。它旁边那句英文，前半句是说“调用 `tick` 需要一个可变的变量”。后半句 `due to mutable borrow` 是说原因：这个闭包借去改了 `count`。

为什么错：调用 `tick()`，就是让闭包去改 `count`。对编译器来说，这就是在改 `tick` 自己带着的东西。第 3 章讲过，不带 `mut` 的变量不能改。`count` 写了 `mut`，只说明 `count` 能改。`tick` 没写，所以调用不了。

怎样改：`help`（帮助）已经把改法写出来了。上面引的报错，最后一行就是它的第一句。它下面还有三行，补全了是这样：

```text
help: consider changing this to be mutable
  |
4 |     let mut tick = || count += 1;
  |         +++
```

`consider changing this to be mutable` 是“考虑把这个变量改成可变的”。它摘出了代码第 4 行，已经改好。`+++` 画在 `let` 后面空着的那个位置上，正是要加 `mut` 的地方。照它改：

```rust
// Rust —— ✅ 存闭包的变量写成 mut，才能调用它
fn main() {
    let mut count = 0;
    let mut tick = || count += 1;      // 调用 tick 会改 count，所以 tick 得是 mut 的
    tick();
    tick();
    println!("{count}");               // 2
}
```

上面这段 Rust 代码做的事：`tick` 加了 `mut`，就能调用了。调用两次，`count` 变成 2。打印 `2`。

再说 `move`。把闭包返回出去的时候，容易少写的是它。前面的进阶选读里，`make_counter` 的闭包前面有一个 `move`。没读过那一节也不要紧，下面的代码是完整的。`make_ticker`（造一个会滴答的计数器）和它差不多，把 `move` 漏掉了。第一行 `-> impl FnMut() -> i32` 是返回类型：交出来的是一个 `FnMut` 闭包，括号是空的，不收参数，交出一个 `i32`。

```rust,ignore
// Rust —— ❌ 把闭包返回出去，却忘了 move
fn make_ticker() -> impl FnMut() -> i32 {
    let mut count = 0;
    || { count += 1; count }
}

fn main() {
    let mut tick = make_ticker();
    println!("{} {}", tick(), tick());   // 想打印 1 2
}
```

编译器报的错，只留重要的几行：

```text
error[E0373]: closure may outlive the current function, but it borrows `count`, which is owned by the current function
 --> src\main.rs:4:5
  |
4 |     || { count += 1; count }
  |     ^^   ----- `count` is borrowed here
  |     |
  |     may outlive borrowed value `count`
```

按三处来看：

- **结论**（报错第 1 行）：闭包可能比当前这个函数活得久。可它只是借用了 `count`，而 `count` 属于当前这个函数。`outlive` 是“活得比……久”，`borrows` 是“借用”，`owned by` 是“归……所有”。
- **地点**（报错第 2 行）：代码第 4 行、第 5 个字符，空格也算。正是闭包开头的那两条竖线。
- **箭头**：`^^` 指着 `||`，也就是这个闭包。`-----` 指着 `count`，旁边说“`count` 是在这里被借用的”。报错第 6 行那根竖线不是边框。它是从 `^^` 底下画下来的线，连到报错第 7 行那句话。那句话是 `may outlive borrowed value`，“可能比借来的值活得更久”，说的是这个闭包。

为什么错：`count` 是在 `make_ticker` 里造的。函数一结束，它就没了。可闭包被返回出去，还要继续活，继续改 `count`。借来的东西不能带出函数。`make_adder` 那一节讲过同一个编号 `E0373`，当时也是忘了 `move`。

怎样改：闭包前面加上 `move`，写成 `move || { count += 1; count }`。`count` 就归闭包自己所有，跟着闭包一起离开函数。前面进阶选读里的 `make_counter` 就是这么写的。改完编译通过，打印 `1 2`。

### 错误三：对迭代器取下标

`Vec` 能用下标取一项，比如 `nums[0]`。传送带不能。写成下面这样就错了：

```rust,ignore
// Rust —— ❌ 对迭代器取下标
fn main() {
    let nums = vec![1, 2, 3];
    let first = nums.iter()[0];
    println!("{first}");
}
```

编译器报的错，全文只有几行：

```text
error[E0608]: cannot index into a value of type `std::slice::Iter<'_, {integer}>`
 --> src\main.rs:4:28
  |
4 |     let first = nums.iter()[0];
  |                            ^^^
```

按三处来看：

- **结论**（报错第 1 行）：不能对这样的值取下标。`index into` 是“取下标”。后面的 `std::slice::Iter<'_, {integer}>` 是这个值的类型名。它读作“std 里面的 slice 里面的 Iter”。`slice` 是“切片”，`Iter` 就是迭代器的英文。中间的 `'_, {integer}` 是编译器的写法，先不用管。
- **地点**（报错第 2 行）：`src\main.rs:4:28`，代码第 4 行、第 28 个字符，空格也算。数下去正好落在 `[0]` 的那个方括号上。
- **箭头**（报错第 5 行）：`^^^` 指着 `[0]`。

为什么错：`nums.iter()` 交回来的是一条传送带，不是 `Vec`。传送带只能往前走，不能挑着拿。第 2 章的进阶选读说过：走过去的格子就空了。想从头数，得换一条新的传送带。所以它没有“第 0 个”可取。

怎样改：两种办法，看你要什么。要第 0 个，下标写在 `Vec` 上。要“下一个”，先把传送带存进一个变量，再对它调用 `next()`。`next` 的意思就是“下一个”：

```rust
// Rust —— ✅ 取第一个：下标写在 Vec 上，或者把传送带存进变量，一次一次要“下一个”
fn main() {
    let nums = vec![1, 2, 3];
    println!("{}", nums[0]);                  // 1 —— 下标写在 Vec 上
    let mut belt = nums.iter();               // belt：把传送带存进一个变量。next 要挪它，所以写 mut
    println!("{:?}", belt.next());            // Some(1)
    println!("{:?}", belt.next());            // Some(2) —— 还是同一条传送带，往前走了一格
}
```

上面这段 Rust 代码做的事：第 4 行对 `Vec` 取下标，打印 `1`。第 5 行把一条新传送带存进 `belt`（传送带）。调用 `next` 会把它往前挪，所以 `belt` 得写 `mut`。第 6 行调用 `belt.next()`，要一个，交回 `Some(1)`。第 7 行再要一个，交回 `Some(2)`。还是同一条传送带，往前走了一格。传送带空了时，`next()` 交回 `None`。交回来的是 `Option` 盒子，这样的盒子要用第 3 章的 `{:?}` 才能打印，所以这里写的是 `{:?}`。

注意，每行都写 `nums.iter().next()` 也能编译，程序也会跑。可是每写一次 `nums.iter()`，都是一条新传送带。第 2 章的进阶选读说过这件事。所以每次都是 `Some(1)`，永远拿不到第二个。想要好几个，就像上面这样存进一个变量，再一次一次调用 `next()`。或者直接用 `for` 循环。

写错的三段、改好的三段都试完，把 `hello` 项目里的 `main.rs` 改回去。`main` 里只留原来那一行 `println!("Hello, world!");`。

> 📌 **另请参阅：** [第 10.1 章 — 泛型约束](ch10-1-generic-constraints.md) 讲过怎样亲手为一个类型实现 `Iterator` 这张清单；[第 13 章 — 并发](ch13-concurrency.md) 会讲把 `move` 闭包交给线程。

---

## 练习

<details>
<summary><strong>🏋️ 练习：一条处理交易记录的流水线</strong>（点击展开）</summary>

**挑战**：对一张银行交易清单回答三个问题，每个问题各用一条迭代器链。

1. 把支出（下面 `amount` 小于 0 的交易）的说明文字收进一个 `Vec<&str>`。
2. 算出总共花了多少钱：一个正的 `i32`，用一条以 `sum` 结尾的链算出来。
3. 找到第一笔转出超过 2_000 分的交易，交出它的 `id`（一个 `Option<u32>`，用 `position`）。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 三个问题，三条链
struct Transaction {
    id: u32,
    description: &'static str,   // 一个字符串字面量：和程序活得一样长的一段文字
    amount: i32,                 // 单位是分；钱离开账户时是负数
}

fn main() {
    let transactions = vec![
        Transaction { id: 1, description: "salary", amount: 90_000 },
        Transaction { id: 2, description: "groceries", amount: -420 },
        Transaction { id: 3, description: "rent", amount: -120_000 },
    ];
    let outgoing: Vec<&str> = transactions.iter()   // 1. filter 留下支出的，map 取出说明文字
        .filter(|t| t.amount < 0)
        .map(|t| t.description)
        .collect();
    println!("{outgoing:?}");                        // ["groceries", "rent"]
    let spent: i32 = transactions.iter().filter(|t| t.amount < 0).map(|t| -t.amount).sum();   // 2. 总共花掉的钱
    println!("{spent}");                             // 120420
    let first_big = transactions.iter().position(|t| t.amount < -2_000).map(|i| transactions[i].id);
    println!("{first_big:?}");                       // 3. Some(3)：position 给出下标，map 把它变成 id
}
```

运行它，依次打印 `["groceries", "rent"]`、`120420` 和 `Some(3)`。

**关键要点**：适配器（`filter`、`map`）只描述步骤；最后一个方法（`collect`、`sum`、`position`）才真正运行它们，并且决定了答案长什么样。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：用 fold 统计词频</strong>（点击展开）</summary>

**挑战**：数一数一句话里每个词各出现了几次。

1. 写 `fn word_counts(text: &str) -> HashMap<&str, i32>`，在 `text.split_whitespace()` 上用 `fold`。
2. 用第 5 章的 entry API 来计数：`*map.entry(word).or_insert(0) += 1`。
3. 在 `main` 里，打印 `"the"` 出现了几次，以及一共有多少个不同的词。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— fold 把一个迭代器折叠成一个累积值：这里是一个 HashMap
use std::collections::HashMap;

fn word_counts(text: &str) -> HashMap<&str, i32> {
    text.split_whitespace()                        // 起始值在前，闭包在后
        .fold(HashMap::new(), |mut counts, word| {
            *counts.entry(word).or_insert(0) += 1;
            counts                                 // 闭包交出累积值，留给下一个词用
        })
}

fn main() {
    let text = "the quick brown fox jumps over the lazy dog the end";
    let counts = word_counts(text);
    println!("{} {}", counts.get("the").copied().unwrap_or(0), counts.len());   // 3 9
}
```

运行它，打印 `3 9`：`"the"` 出现了 3 次，一共有 9 个不同的词。

**关键要点**：`fold` 收一个起始值和一个闭包，闭包交出下一轮的累积值；用 `HashMap` 当累积值、在闭包里用 `entry`，它就成了一个数词频的工具。用 `for` 循环加 entry API 也能做同样的事，而且在这里更好读；`fold` 适合的是很短的一步。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：迭代器链和循环互相改写</strong>（点击展开）</summary>

**挑战**：一列数里挑出奇数，各乘 3。分两步。第一步用迭代器链写，再在链上加一个 `take(3)`。第二步用 `for` 循环做出 `take(3)` 的效果。

1. 先做准备：
   - 把输入法切到英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。
   - 用编辑器打开 `hello` 项目里的 `src/main.rs`。
   - 用文件资源管理器打开 `hello` 文件夹。在地址栏输入 `powershell`，按回车。提示符的最后是 `hello`，就说明对了。下面的命令都在这个窗口里运行。
2. 第一步，把 `src/main.rs` 的内容整个换成下面的骨架，保存。中文注释可以不打。
   - 把两处 `/*  */` 换成真正的代码。
   - `/*  */` 平时是注释的写法，这里当成留给你的空位：整个删掉，把代码写在那里。
   - `tripled` 是“乘了 3 的结果”，`first_three` 是“前三个”。`nums` 里的奇数有四个：7、9、5、11。各乘 3 是 21、27、15、33。

```rust,ignore
fn main() {
    let nums = vec![4, 7, 2, 9, 5, 8, 11];
    let tripled: Vec<i32> = /* (1) */;           // 用 filter 和 map 写一条链，以 collect 结尾
    println!("{tripled:?}");                      // [21, 27, 15, 33]
    let first_three: Vec<i32> = /* (2) */;       // 同一条链，再加一个 take(3)
    println!("{first_three:?}");                  // [21, 27, 15]
}
```

3. 第一步的提示，分两处：
   - **(1)** 给代码。写 `nums.iter().filter(|n| *n % 2 == 1).map(|n| n * 3).collect()`。`filter` 留下奇数，`map` 乘 3。链上有 `map`，算出了新的数字，所以收进 `Vec` 时不用接 `.copied()`。
   - **(1) 里的星号**是固定写法，照着写就行：`filter` 里写 `*n % 2 == 1`，`map` 里写 `n * 3`。想知道为什么：`filter` 交给闭包的，比传送带上的东西多包了一层，`*n` 是拆掉这层包装。`map` 交给闭包的就是传送带上的东西，不用拆。Rust 允许拿着它直接乘，它自己去取后面的数字。前面“三条规则”的第一条说的就是这个。
   - **(2)** 不给代码。想一想前面“调整序列的形状”那一节里的 `take(3)`。把它接在 `map` 后面、`collect` 前面。照 (1) 的样子，整条链再写一遍。
4. 运行 `cargo run`。应该打印两行：`[21, 27, 15, 33]` 和 `[21, 27, 15]`。
5. 第二步，把 `src/main.rs` 的内容整个换成下面的骨架，保存。只有一处空位，要写三行。
   - 第一步用的是 `vec![ … ]`，造的是 `Vec`。这一步换成了方括号 `[ … ]`，它造的是数组，长度固定不变。为什么换？这一步要走一遍的那列数，不用往里添东西，也不用拿走东西，用数组就够了。
   - `for n in [ … ]` 里没有写 `.iter()`。数组自己走一遍，交出来的就是数字本身，不是引用。所以 `n % 2` 和 `n * 3` 都不用星号。

```rust,ignore
fn main() {
    let mut first_three_loop = Vec::new();       // 用循环收的前三个：先来一个空的 Vec
    for n in [4, 7, 2, 9, 5, 8, 11] {            // 数组里的数一个一个交给 n，和 for n in nums 一样
        if n % 2 == 1 {
            first_three_loop.push(n * 3);        // 奇数：乘 3 以后放进去
            /* (3) */                            // 放满 3 个了：用什么跳出循环？
        }
    }
    println!("{first_three_loop:?}");            // [21, 27, 15]
}
```

6. 第二步的提示：
   - **(3)** 不给代码。先问 `first_three_loop` 里已经有几个了（`len()`，第 5 章讲过）。够 3 个，就用第 4 章讲过的那个词跳出循环。写成一个 `if`，样子照上面的 `if n % 2 == 1 { … }`。
7. 运行 `cargo run`。应该只打印一行：`[21, 27, 15]`。

<details>
<summary>🔑 参考答案</summary>

第一步：

```rust
// Rust —— 同一条链，加上 take(3) 就只留前三个
fn main() {
    let nums = vec![4, 7, 2, 9, 5, 8, 11];
    let tripled: Vec<i32> = nums.iter().filter(|n| *n % 2 == 1).map(|n| n * 3).collect();
    println!("{tripled:?}");                      // [21, 27, 15, 33]
    let first_three: Vec<i32> = nums.iter().filter(|n| *n % 2 == 1).map(|n| n * 3).take(3).collect();
    println!("{first_three:?}");                  // [21, 27, 15]
}
```

第二步：

```rust
fn main() {
    let mut first_three_loop = Vec::new();       // 用循环收的前三个：先来一个空的 Vec
    for n in [4, 7, 2, 9, 5, 8, 11] {            // 数组里的数一个一个交给 n，和 for n in nums 一样
        if n % 2 == 1 {
            first_three_loop.push(n * 3);        // 奇数：乘 3 以后放进去
            if first_three_loop.len() == 3 {
                break;
            }
        }
    }
    println!("{first_three_loop:?}");            // [21, 27, 15]
}
```

上面两段 Rust 代码做的事：第一步，`take(3)` 只放行前三个。第四个开始，排在后面的 `take` 不要了，前面的 `map` 就不做，11 根本没轮到。第二步，循环里放满三个就 `break`，效果一样。

**关键要点**：这一章里的迭代器链都能改写成循环。`filter` 是循环里的 `if`，`map` 是循环里的一句计算。`take(n)` 只放行 n 个，相当于循环里“收满 n 个就 `break`”。把循环改写成链的时候，末尾别忘了写消费方法。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：一个存钱罐闭包</strong>（点击展开）</summary>

**挑战**：照着计数器那一节，写一个函数 `make_piggy_bank()`（造一个存钱罐）。它交出一个闭包。闭包收一个数，把它加到“到目前为止的总和”上，再交出新的总和。它像一个存钱罐：每投一次钱，告诉你里面一共有多少。没读过计数器那一节的，回去读一遍。或者跳过它，照下面的提示做。

1. 还是在 `hello` 项目里。把 `src/main.rs` 的内容整个换成下面的骨架，保存。中文注释可以不打。
   - 把三处 `/* ( ) */` 换成真正的代码。每处都很短，只有一个词。
   - 第一行的后半截 `-> impl FnMut(i32) -> i32` 是返回类型。它的意思是：交出来的是一个闭包，收一个 `i32`，交出一个 `i32`。它是 `FnMut`，因为它会改自己记下的 `total`。

```rust,ignore
fn make_piggy_bank() -> impl FnMut(i32) -> i32 {
    let mut total = 0;                    // total：到目前为止的总和
    /* (1) */ |amount| {                  // amount：这一次投进来的钱
        total += amount;
        /* (2) */                         // 把新的总和交出去
    }
}

fn main() {
    let /* (3) */ mine = make_piggy_bank();   // mine：我的存钱罐
    println!("{} {} {}", mine(5), mine(10), mine(100));   // 5 15 115
}
```

2. 提示，分三处：
   - **(1)** 想一想计数器那一节：闭包前面加的是哪个词？没读过那一节的，直接写 `move`。想知道为什么，回去读那一节。
   - **(2)** 给代码。写 `total`。这是第 4 章讲过的“代码也能算出一个值”：花括号里最后一句不加分号，就是把它交出去。
   - **(3)** 不给代码。想一想计数器那一节：`make_counter()` 交回来的东西，为什么写成 `let mut a`？这里也一样。
3. 运行 `cargo run`。应该只打印一行：`5 15 115`。
4. 再想一想。在 `main` 里加两行。`let mut yours = make_piggy_bank();` 加在 `let mut mine` 那一行的下面。`println!("{}", yours(100));` 加在最后。`yours`（你的存钱罐）会显示多少？是 100，还是接着 `mine` 的 115，显示 215？先猜，再试。
5. 再把 `mine` 那一行里、`let` 后面的 `mut` 去掉，`yours` 那一行不动。运行一次。会看到哪个编号的报错？看完把 `mut` 加回去。

<details>
<summary>🔑 参考答案</summary>

```rust
fn make_piggy_bank() -> impl FnMut(i32) -> i32 {
    let mut total = 0;                    // total：到目前为止的总和
    move |amount| {                       // amount：这一次投进来的钱
        total += amount;
        total                             // 把新的总和交出去
    }
}

fn main() {
    let mut mine = make_piggy_bank();     // mine：我的存钱罐
    println!("{} {} {}", mine(5), mine(10), mine(100));   // 5 15 115
}
```

上面这段 Rust 代码做的事：闭包前面加了 `move`，`total` 归闭包自己所有。花括号里最后一句 `total` 把新的总和交出去。`main` 里写了 `mut`，存钱罐才能调用。

第 4 步：`yours` 显示 100。每调用一次 `make_piggy_bank()`，都新造一个 `total`，从 0 算起。给它投 100，它就显示 100。它不会接着 `mine` 的 115 算成 215。两个存钱罐各记各的，互不干扰。第 5 步会看到 `E0596`，就是“常见错误”里的错误二。

**关键要点**：会改自己记下的东西的闭包，是 `FnMut` 闭包。返回它时，返回类型要写 `FnMut`。调用它的人手里的变量也要写 `mut`。闭包前面少不了 `move`。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：传送带在哪儿停下</strong>（点击展开）</summary>

**挑战**：这一题不用写代码。先猜，再运行，看屏幕和你猜的一样不一样。

1. 还是在 `hello` 项目里。把 `src/main.rs` 的内容整个换成下面这样，保存。第一行中文注释可以不打，不打的话下面说的行号各减 1。

```rust
// Rust —— 猜一猜：working on 会打印几行？
fn main() {
    let nums = vec![1, 2, 3, 4, 5];
    let result: Vec<i32> = nums.iter()               // result：收下来的结果
        .map(|x| { println!("working on {x}"); x * 2 })
        .take(2)
        .collect();
    println!("{result:?}");              // [2, 4]
}
```

2. 猜之前先记住一件事：链上排在后面的站，向前面的站要东西。要一个，前面的站才做一个。排在后面的站不要了，前面的站就不做。前面的“用最简单的话再说一遍”那一节讲过。
3. 先别运行，猜一猜：`working on` 会打印几行？是五行，还是两行？
4. 运行 `cargo run`。程序自己打印三行，cargo 的 `Compiling` 那几行不算。三行是：`working on 1`、`working on 2`、`[2, 4]`。
5. 再想一想：把第 6 行的 `take(2)` 改成 `take(10)`，`working on` 会打印几行？先猜，再试。试完改回 `take(2)`。
6. 想一想为什么：`map` 站在 `take` 的前面。为什么 3、4、5 没有被加工？

<details>
<summary>🔑 参考答案</summary>

只打印两行 `working on`。`take(2)` 只放行两个。第三个一开始，排在后面的 `take` 就不要了，不再向前面的 `map` 要。它直接对来收东西的 `collect` 说“没有了”。前面的 `map` 就不做。所以 3、4、5 根本没被加工，不是先加工再扔掉。改成 `take(10)`，五个数全部加工，打印五行 `working on`，最后是 `[2, 4, 6, 8, 10]`。传送带上只有五个，要十个也只能给五个。

**关键要点**：传送带只在有人收东西时才开。链上排在后面的站说“够了”，前面的站就不干活。先画图纸的好处就在这里：用不上的活，真的不用干。

</details>
</details>

***
