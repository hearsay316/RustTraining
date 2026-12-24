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
> - **数组方法**：JavaScript 里 `map`、`filter`、`reduce` 这类写在数组后面的方法。每个方法一调用就立刻执行，马上交出结果，不会拖到以后。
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
> - **可变引用**：借的时候说好“我要改它”。同一时刻只能有一个人这样借。第 7 章讲过。
> - **`mut`**：写在变量前面，表示“这个变量的值可以变”。调用一个会改东西的闭包，也算在改变量，所以存它的变量要写成 `mut`。
> - **`Copy`**：Rust 里一类可以直接“复印”的小东西，比如数字和布尔值。第 7 章讲过。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。第 13 章会讲。

JavaScript 的闭包可以读、也可以改它外面的变量，而且这些变量仍然和外面的代码共用。Rust 的闭包做的是同一件事，但要守第 7 章的所有权规则：只读的变量，它**借用**；要改的变量，它可变地借用；要把里面的值移走的变量，它必须**拥有**这个变量。而在闭包前面写上 `move`，就是让它把自己用到的变量全部变成自己的。

> **💡 生活比喻**
> JavaScript 的做法像大家共用一个抽屉：谁需要什么就伸手拿，用完放回去，谁也不问这东西是谁的。Rust 的做法像工具登记制：闭包要用外面的东西，要么向主人借——只看看，是借用；要涂改，是可变引用；要么干脆把东西收归己有，这就是 `move`。
>
> 对应到程序里：抽屉里共用的东西，是闭包外面的变量；借来用是借用，借来改是可变引用，“收归己有”是 `move` 闭包。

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
    let mut increment = || count += 1;          // 要改 `count`：得可变引用它，所以 `increment` 得是 mut
    increment();
    // println!("{count}");                     // ❌ error[E0502]: cannot borrow `count` as immutable because it is also borrowed as mutable（`count` 已经被 `increment` 借去改了，这里不能再读它）
    increment();
    println!("{count}");                        // 2 —— 没问题：`increment` 以后再也不用了
    let name = String::from("Ada");
    let greet = move || println!("hi {name}");  // move：闭包成了 `name` 的主人
    // println!("{name}");                      // ❌ error[E0382]: borrow of moved value（借用了已经被移走的值 `name`）
    greet();                                    // hi Ada
}
```

上面这段 Rust 代码做的事：`increment` 这个闭包要给 `count` 加 1，所以它是可变地借用了 `count`。只要 `increment` 还可能被调用，这个可变引用就一直有效，所以夹在两次调用中间的那句 `println!` 被编译器拒绝了：同一时刻不能又有人借去改、又有人借来读。等 `increment` 再也不用了，`count` 就解放了，于是第二次调用之后打印出 2。接着的 `greet` 是一个 `move` 闭包，它把 `name` 收归己有；外面再想打印 `name` 就不行了。调用 `greet()` 照样打印 `hi Ada`。

`move` 带来的变化主要在不是 `Copy` 的值上，比如一个 `String`：闭包成了这个值的主人，外面的变量就不能再用它。对 `Copy` 类型，比如 `i32`，`move` 只是复制一份，闭包记住的是写它时的那一份，外面的变量照旧能用。只要闭包要比“写它的那个地方”活得更久，就得写 `move`：把闭包从函数里返回出去（下面的 `make_adder`），或者把它交给一个线程（[第 13 章 — 并发](ch13-concurrency.md)），都属于这种情况。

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
    // call_twice(tick);                        // ❌ error[E0525]: expected a closure that implements the `Fn` trait, but this closure only implements `FnMut`（这个闭包只会 FnMut，不会 Fn）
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
    // |x| x + n                    // ❌ error[E0373]: closure may outlive the current function, but it borrows `n`, which is owned by the current function（闭包可能比当前函数活得久，它却只是借用了 `n`，而 `n` 属于当前这个函数）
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

### 例子：每个计数器记住自己的数

`make_adder` 返回的闭包只是读它记下的 `n`。还有一种也很常见的用法：返回的闭包要**改**自己记下的东西。JavaScript 里一个经典的例子是计数器：一个专门“造函数”的函数，造出来的那个函数每调用一次，交出的数就比上一次大 1。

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

上面这段 JavaScript 代码做的事：每调用一次 `makeCounter()`，它里面就新造一个变量 `count`（从 0 开始），然后交出一个箭头函数 `() => { count += 1; return count; }`。这个箭头函数没有参数，做的事是把 `count` 加 1，再把加完以后的 `count` 交出来（花括号体里要靠 `return` 交出结果）。`a` 和 `b` 是两次分别造出来的计数器，各记各的 `count`：`a` 被调用了三次，得到 1、2、3；`b` 被调用了两次，得到 1、2。互不干扰。

```rust
// Rust —— 返回的闭包要改自己记下的 count：它是 FnMut，拿到它的人得写 mut
fn make_counter() -> impl FnMut() -> i32 {
    let mut count = 0;             // 闭包要改这一份，所以它得是 mut 的
    move || {                      // move：count 归闭包自己所有
        count += 1;                // 改的是闭包自己的那一份
        count
    }
}

fn main() {
    let mut a = make_counter();    // a 每调用一次自己就会变，所以 a 也得是 mut 的
    let mut b = make_counter();
    println!("{} {} {}", a(), a(), b());   // 1 2 1
    println!("{} {}", a(), b());           // 3 2
}
```

上面这段 Rust 代码做的事和 JavaScript 那段一样，打印的也是 `1 2 1` 和 `3 2`。和前面的 `make_adder` 比，有四处不一样，全都来自“闭包要改东西”这一件事：

- 返回类型是 `impl FnMut() -> i32`，不是 `impl Fn() -> i32`：闭包会改 `count`，它实现的是 `FnMut` 这张清单。
- `count` 要声明成 `let mut count`：闭包拿进去的那一份能不能改，看的是原来这个变量能不能改。
- `a` 和 `b` 也要写成 `let mut`：调用一个 `FnMut` 闭包，就是在改它。
- 还是少不了 `move`。`count` 是 `i32`，属于 `Copy` 类型，所以每次调用 `make_counter()`，`move` 都是把 0 复制一份，交给新造的闭包。两个计数器各拿一份，所以各数各的。

这三个 `mut` 少写任何一个，编译器都会报错，并且在提示里告诉你该把 `mut` 加回哪一行。

***

## 迭代器对比数组方法

> **📖 名词解释**（这一节的词）
> - **适配器（adapter）**：搭在迭代器这条传送带上加工元素的方法，比如 `map`、`filter`。它只记下“要做什么”，不动手。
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

`reduce` 和 `fold` 干的是同一件事——交给它们的回调函数都带两个参数，累积值在前、当前元素在后——但这两个方法自己的参数顺序正好相反：`reduce(callback, start)` 是回调函数在前、起始值在后；`fold(start, closure)` 是起始值在前、闭包在后。`fold` 一定要给起始值；`reduce` 不给的话，就拿数组的第一个元素当起始值，碰上空数组则会抛出一个异常。把 `collect` 去掉，就什么也不会运行：编译器会发现这个迭代器没有被用上，报错或者警告你（见后面的“常见错误”）。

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

三种办法交回的都是一个**迭代器**：一个实现了 `Iterator` trait 的值。这张清单的核心只有一个方法，`fn next(&mut self) -> Option<Self::Item>`——交出下一个元素，到了尽头就交出 `None`（`Self::Item` 的意思是“这个迭代器送出的元素的类型”）。`for` 循环和下面的每一个方法，都是靠一遍遍调用 `next` 来拿元素的。

下面有三条规则，整章都成立：

1. `map`、`position`、`any`、`all` 把元素本身交给闭包，而 `filter` 和 `find` 交给闭包的是元素的一个*引用*（所以才有 `*x`）。
2. `.iter().copied()` 把每个 `&T` 变成 `T` 本身的一份复印件（只对 `Copy` 类型管用）。不写它的话，`filter` 交给闭包的就是一个 `&&i32`：`*x > 5` 是在拿一个 `&i32` 和数字比大小，编译不过（要写成 `**x > 5` 才行），而且 `collect` 造出来的也会是 `Vec<&i32>`。
3. `collect` 和 `sum` 需要知道它们要产出哪种类型：把类型写在 `let` 上，像 `let doubled: Vec<i32>`；或者写在方法上，像 `.collect::<Vec<_>>()`（方法名后面的 `::<类型>` 就是在说“要产出这种类型”，`_` 表示“这一处的类型你自己推”）。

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

- `find` 相当于 JavaScript 的 `arr.find(f)`：从开头往后一个一个地找，交出第一个让回调函数给出 `true` 的元素，找不到交出 `undefined`（JavaScript 里表示“这里没有值”的特殊值）。Rust 的 `find` 交出的是 `Option`：找到了是 `Some(23)`，找不到是 `None`。
- `position` 相当于 `findIndex`：交出第一个符合条件的元素的编号（下标），这里是 4。找不到时，`findIndex` 和 `indexOf` 给 `-1`，Rust 给 `None`。（`indexOf` 是按值找下标，`findIndex` 是按条件找下标。）
- `any` 相当于 `some`（“有没有至少一个满足条件？”），`all` 相当于 `every`（“是不是每一个都满足？”）。这个数组里有奇数，所以 `any` 是 `true`；全是正数，所以 `all` 也是 `true`。
- `filter(…).count()` 相当于 `arr.filter(f).length`：先筛出大于 15 的元素，再数一数，是 3 个。
- `sum` 把所有元素加起来，是 108。它和 `collect` 一样要知道产出什么类型，这次写在 `::<i32>` 里；这种写在方法名后面的 `::<类型>` 写法有个名字，叫 turbofish。
- `fold(1, |acc, x| acc * x)` 从 1 开始，把所有元素乘起来，得到 7418880。

`any` 和 `all` 也和 `some`、`every` 一样，碰到第一个能决定答案的元素就停下。`sum` 负责加；`fold` 是它们里最通用的：`sum` 和 `count` 都是它的特例。

### 例子：什么时候停下，找不到时给什么

上一节的代码只打印了答案。这一节在回调函数里各加一句打印，亲眼看一看两边的数组方法和迭代器什么时候停下。

```js
// JavaScript —— some 和 every 碰到能定答案的那个元素就停下；找不到时给 undefined 和 -1
const nums = [1, 3, 5, 8, 10];
const hasEven = nums.some((x) => { console.log(`checking ${x}`); return x % 2 === 0; });
console.log(hasEven);                            // true —— 查到 8 就停了，10 根本没被查
const allOdd = nums.every((x) => { console.log(`checking ${x}`); return x % 2 === 1; });
console.log(allOdd);                             // false —— 查到 8 就停了，10 也没被查
console.log(nums.find((x) => x > 100));          // undefined —— 没有这样的数
console.log(nums.findIndex((x) => x > 100));     // -1 —— 没有这样的数
try {
  [].reduce((sum, x) => sum + x);                // 空数组，又不给起始值：抛出一个异常
} catch (e) {
  console.log(e instanceof TypeError, e.message);   // true Reduce of empty array with no initial value
}
```

上面这段 JavaScript 代码做的事：`some` 问“是不是至少有一个满足？”，它从头往后一个一个地查，问每个数是不是偶数。查到 8 的时候答案已经定了，有一个偶数，它就立刻停下，所以只打印四行 `checking`，10 没被查。`every` 问“是不是每一个都满足？”，它也一样：问到 8，发现它不是奇数，答案肯定是 `false`，于是停下。

接着是找不到的时候：`find` 找不到大于 100 的数，交出 `undefined`；`findIndex` 找不到，交出 `-1`。最后一段套着 `try { … } catch (e) { … }`（第 9 章讲过：`try` 里放着可能出事的代码，出了事就跳进 `catch`，出错的东西交给变量 `e`）：对空数组 `[]` 调用 `reduce`，又没给起始值，它拿不到可以当起点的东西，于是抛出一个 `TypeError`（JavaScript 里的一种错误，名字的意思是“类型错误”）。所以最后打印的是 `true`（`e instanceof TypeError` 是在问“`e` 是不是 `TypeError` 这一种错误”）和错误自带的那句话 `Reduce of empty array with no initial value`。

```rust
// Rust —— any 和 all 也会提前停下；找不到和空列表，都由 Option 和起始值来回答
fn main() {
    let nums = vec![1, 3, 5, 8, 10];
    let has_even = nums.iter().any(|x| { println!("checking {x}"); x % 2 == 0 });
    println!("{has_even}");                           // true —— 查到 8 就停了，10 根本没被查
    let all_odd = nums.iter().all(|x| { println!("checking {x}"); x % 2 == 1 });
    println!("{all_odd}");                            // false —— 查到 8 就停了
    println!("{:?}", nums.iter().copied().find(|x| *x > 100));   // None —— 没有这样的数
    println!("{:?}", nums.iter().position(|x| *x > 100));        // None —— 这里也不给 -1
    let empty: Vec<i32> = Vec::new();
    println!("{} {}", empty.iter().sum::<i32>(), empty.iter().fold(0, |sum, x| sum + x));   // 0 0
}
```

上面这段 Rust 代码做的事：`any` 和 `all` 的表现和 `some`、`every` 一模一样，两边打印的 `checking`、`true`、`false` 一个字不差，也是查到 8 就停。不一样的在后面。找不到的时候，`find` 和 `position` 交出的不是 `undefined` 和 `-1`，而是一个 `Option`：找到了是 `Some(…)`，找不到是 `None`。空列表呢，不会出错：`sum` 给 0，`fold` 给你写的起始值，因为永远有一个起点。

这两种“没有”的区别值得记住。在 JavaScript 里，`find` 找不到时交出的 `undefined` 和一个正常的答案长得不一样，可程序不会提醒你要先检查它；`findIndex` 交出的 `-1` 是一个普通的整数，忘了检查、直接拿它当下标，取到的是 `undefined`，同样没有任何提示。在 Rust 里，`None` 装在 `Option` 盒子里，不打开盒子就取不出数字，所以编译器会逼你先回答“找不到怎么办”。办法是第 6 章讲过的那些：`match`、`if let`，或者 `unwrap_or(默认值)`。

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
- `zip(names)` 把两条传送带并排着走，每次各取一个配成一对：第一个数字配第一个名字，第二个配第二个。JavaScript 的数组没有 `zip` 方法，想做同样的事通常得自己写。

`zip` 走到较短的那个序列的尽头就停：`names` 只有三个，所以只配出三对。

### 筛掉不合格的结果：`filter_map`

前面的链都是在已有的元素上做文章。真实的项目里还有很常见的一步是“转换”：把一段文字读成数字，有的读得成，有的读不成。这时要把两件事一起做：转得成的留下来，转不成的丢掉。

```js
// JavaScript —— map 以后再 filter：把读不成数字的那几项（NaN）丢掉
const inputs = ["12", "7", "oops", "40"];
const numbers = inputs.map((s) => Number.parseInt(s, 10)).filter((n) => !Number.isNaN(n));
console.log(numbers);                            // [ 12, 7, 40 ]
```

上面这段 JavaScript 代码做的事：这是一条连写的链。`map` 先对每一项调用 `Number.parseInt(s, 10)`，它把一段文字按十进制读成整数（第二个参数 `10` 的意思就是“十进制”，`parseInt` 第 11 章讲过）：`"12"` 读成 12，`"oops"` 一个数字都没有，得到的是 `NaN`，意思是“这不是一个数”（第 1 章讲过）。接着 `filter` 把 `NaN` 丢掉：`Number.isNaN(n)` 是在问“`n` 是不是 NaN”，前面的 `!` 把答案反过来，所以留下的是“不是 NaN”的那几项，结果是 `[ 12, 7, 40 ]`。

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

上面这段 Rust 代码做的事和 JavaScript 那段一样，结果也是 `[12, 7, 40]`，可链上只用了 `filter_map` 一步。`filter_map` 把每个元素交给闭包，要闭包交出一个 `Option`：`Some(值)` 表示“留下这个值”，`None` 表示“丢掉它”。`s.parse::<i32>()`（第 11 章讲过）交出的是一个 `Result`：读得成是 `Ok(数字)`，读不成是 `Err(错误)`。接上 `.ok()`（第 9 章讲过），它就变成了 `Option`：`Ok(数字)` 变成 `Some(数字)`，`Err` 变成 `None`。于是“转换”和“筛选”一步做完，读不成的那一项悄悄丢掉了。

什么时候该用它：手里的方法“可能成功、可能失败”，交出 `Option` 或 `Result`，而失败的那些你不在乎，丢掉就行。失败不能丢的时候，别写 `.ok()`：老老实实用 `for` 循环加 `match`，把每一种情况都处理到（第 9 章）。JavaScript 那段也一样是悄悄丢掉了 `"oops"`；想告诉用户“第 3 项读不出来”，两边都得换成 `for` 循环。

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

上面这段 Rust 代码做的事：`collect` 像传送带末端的一个容器，你说要什么容器，它就把元素收进什么容器。第一处，`map` 把每个用户变成一对 `(编号, 名字)`（`u.name.as_str()` 是把名字借出来，当 `&str` 用），`collect` 把这些对收进一个 `HashMap`，于是 `by_id.get(&2)` 能按编号 2 查到 `"Grace"`，交出的是 `Some("Grace")`。这和 JavaScript 的 `Object.fromEntries(pairs)` 很像：它把一对对的键值收进一个普通对象。注释掉的那一行没有写出目标类型，编译器猜不出你要的是 `HashMap` 还是别的什么，报 `E0283`。第二处把类型写在了方法上：`::<Vec<_>>` 说“收进一个 `Vec`”，里面的 `_` 表示“元素是什么类型，你自己推”。第三处，传送带上的元素是一片片文字 `&str`，`collect` 把它们一个挨一个粘成一个 `String`，结果是 `rustisfun`，和 JavaScript 的 `words.join("")` 一样。

`collect` 对任何实现了 `FromIterator` 的类型都管用：`Vec`、`HashMap`（从 `(key, value)` 对收集）、`HashSet`、`String`（从 `char` 和 `&str` 收集），还有别的。想把一片片文字用分隔符连起来，先收进一个 `Vec`，再对它调用 `join`，和 JavaScript 里一样。

把一条链写成一串步骤，一行一个适配器，消费方法放在最后（第一个练习就是这么写的）。哪一步都不造列表，所以再长的链也不需要数组方法链里那些中间数组；至于在你的具体场景里是不是更快，要自己量一量。链不好读懂的时候，用 `let` 给中间结果起个名字，或者改用 `for` 循环。排序不是迭代器方法：`vec.sort_by(|a, b| b.cmp(a))` 把一个 `Vec` 从大到小排，相当于 `arr.sort((a, b) => b - a)`（`cmp` 比较两个值，说明谁大谁小；写成 `b.cmp(a)`，大的就排在前面）。

### 常见错误

这一章的报错，多半出在两件事上：忘了迭代器是惰性的，忘了传送带上送来的可能是借用。下面两个，几乎人人都会遇到一次。

**错误一：写好了 `map`，忘了接消费方法。**

在 JavaScript 里，`arr.map(f)` 的结果是一个数组。照着这个印象，很容易把 Rust 写成下面这样：

```rust,ignore
// Rust —— ❌ 写好了 map，却忘了在最后接 collect
fn main() {
    let nums = vec![1, 2, 3];
    let doubled: Vec<i32> = nums.iter().map(|x| x * 2);
    println!("{doubled:?}");
}
```

```text
error[E0308]: mismatched types
 --> src/main.rs:4:29
  |
4 |     let doubled: Vec<i32> = nums.iter().map(|x| x * 2);
  |                  --------   ^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Vec<i32>`, found `Map<Iter<'_, {integer}>, {closure@...}>`
  |                  |
  |                  expected due to this
  |
  = note: expected struct `Vec<i32>`
             found struct `Map<std::slice::Iter<'_, {integer}>, {closure@src/main.rs:4:45: 4:48}>`
help: consider using `.collect()` to convert the `Iterator` into a `Vec<i32>`
  |
4 |     let doubled: Vec<i32> = nums.iter().map(|x| x * 2).collect();
  |                                                       ++++++++++
```

只看箭头：它指着等号右边，这句话说的是“你说过 `doubled` 是一个 `Vec<i32>`，可这里交出来的东西类型叫 `Map<…>`”。`Map` 不是列表，它是一条已经在 `map` 这一站挂好、还没转起来的传送带，也就是这一章一直在说的迭代器。适配器只记下“要做什么”，不会自己交出列表；想要列表，就得让传送带转起来，也就是在最后接上 `collect`。编译器很贴心，`help` 下面已经把改法写出来了。

```rust
// Rust —— ✅ 链的末尾接上 collect，它才变成一个 Vec
fn main() {
    let nums = vec![1, 2, 3];
    let doubled: Vec<i32> = nums.iter().map(|x| x * 2).collect();
    println!("{doubled:?}");           // [2, 4, 6]
    println!("{nums:?}");              // [1, 2, 3] —— 原来的 Vec 没有变
}
```

如果连 `let` 都没写，只单独写一句 `nums.iter().map(|x| x * 2);`，编译器不报错，只给一个警告：第一行是 ``unused `Map` that must be used``（你造出来的这个 `Map` 必须被用上，却没有用），下面还有一句 `iterators are lazy and do nothing unless consumed`（迭代器是惰性的，没有东西来消费它，它就什么也不做）。看到这句话，就去找链的末尾：少的就是 `collect`、`sum` 这样的消费方法。

**错误二：传送带上送来的是借用，你却想要东西本身。**

前面的例子传送带上多半是数字，复制一份不费什么。换成 `String` 就出问题了：

```rust,ignore
// Rust —— ❌ 从 Vec<String> 出发，却想收出一个新的 Vec<String>
fn main() {
    let words = vec![String::from("apple"), String::from("fig"), String::from("banana")];
    let short: Vec<String> = words.iter().filter(|w| w.len() < 5).collect();
    println!("{short:?}");
}
```

```text
error[E0277]: a value of type `Vec<String>` cannot be built from an iterator over elements of type `&String`
    --> src/main.rs:4:67
     |
   4 |     let short: Vec<String> = words.iter().filter(|w| w.len() < 5).collect();
     |                                                                   ^^^^^^^ value of type `Vec<String>` cannot be built from `std::iter::Iterator<Item=&String>`
     |
help: the trait `FromIterator<&String>` is not implemented for `Vec<String>`
      but trait `FromIterator<String>` is implemented for it
```

第一行就是答案：你要造的是一个装 `String` 的 `Vec`，可传送带上的元素是 `&String`，指向那些字符串的指路牌，不是字符串本身。原因在 `iter()`：它只是把 `words` 里的东西**借**出来，`collect` 不能把借来的东西当成自己的装进新列表。改法有两种，看你还要不要用原来的 `words`：

```rust
// Rust —— ✅ 想要 String 本身：接一个 cloned()，或者改用 into_iter()
fn main() {
    let words = vec![String::from("apple"), String::from("fig"), String::from("banana")];
    let short: Vec<String> = words.iter().filter(|w| w.len() < 5).cloned().collect();   // cloned：每个 String 复制一份
    println!("{short:?} {words:?}");       // ["fig"] ["apple", "fig", "banana"] —— words 还在
    let short: Vec<String> = words.into_iter().filter(|w| w.len() < 5).collect();        // into_iter：words 被用掉了
    println!("{short:?}");                 // ["fig"]
}
```

还要用 `words`，就在 `filter` 后面接 `cloned()`：它和 `.copied()` 是一对，区别是 `cloned()` 复制的是 `String` 这种不能随手复印的大东西（就是第 7 章的 `clone()`）。之后不再用 `words` 了，就直接写 `into_iter()`：元素一个一个从 `words` 里搬出来，传送带上送来的就是 `String` 本身。

### 深入一点：一个元素走完全程，才轮到下一个

这一章开头说：JavaScript 的数组方法整箱整箱地处理，Rust 的迭代器一个一个地传。这一节把这条流水线看仔细，再亲眼看一看它的运转。

> **💡 生活比喻**
> JavaScript 的做法像三个人各坐一个房间：第一个人把一整箱零件全部检查完，装进一个新箱子，送到第二个房间；第二个人把这箱全部加工完，再送到第三个房间，哪怕最后只要一个零件。Rust 的迭代器像三个人坐在同一条传送带旁：第一个零件被第一个人检查、交给第二个人加工、再交给第三个人，然后第二个零件才上来。第三个人说“够了”，传送带就停。
>
> 对应到程序里：三个人是链上的三步（`filter`、`map`、`take`），零件是元素；“整箱送过去”是数组方法造出来的中间数组，“一个一个传”是 `next()` 被一个接一个地调用。

> **📖 名词解释**（这一节的词）
> - **`next()`**：`Iterator` trait 里最核心的方法，意思是“给我下一个元素”。迭代器每被叫一次 `next`，就往前挪一格。
> - **`inspect`**：迭代器链上的一个方法，像传送带旁边的一面小镜子：元素经过时让它看一眼。你可以在这里打印，它不改动元素。

先看 JavaScript。让每个元素经过时都报个到：

```js
// JavaScript —— 数组方法一道工序一道工序地做：filter 全部看完，才轮到 map
const nums = [1, 2, 3, 4, 5];
const taken = nums
  .filter((x) => { console.log(`filter sees ${x}`); return x % 2 === 0; })
  .map((x) => { console.log(`map sees ${x}`); return x * 10; })
  .slice(0, 1);                              // 只留第一个
console.log(taken);                          // [ 20 ]
// 打印的先后：先是 filter sees 1 到 filter sees 5，然后才是 map sees 2、map sees 4
```

上面这段 JavaScript 代码做的事：这是一条连写的链，方法之间用点号接起来，写成一行一步。`filter` 留下偶数，`map` 把留下的乘 10，`slice(0, 1)` 只取结果里的第一个（`slice` 是“截一段”：从开头截到下标 1，不包含下标 1）。两个回调函数里各有一句打印。注意打印的先后：先是五行 `filter sees`，1 到 5 全部看了一遍，然后才是两行 `map sees`。也就是说，`filter` 把活全部干完、交出一个新数组 `[2, 4]` 以后，`map` 才开始动手；最后 `slice` 只留下 20，另一个 40 白算了。

```rust
// Rust —— 迭代器链一个元素一个元素地走：inspect 在元素经过时看一眼，不改动它
fn main() {
    let nums = vec![1, 2, 3, 4, 5];
    let taken: Vec<i32> = nums.iter().copied()
        .inspect(|x| println!("filter sees {x}"))
        .filter(|x| x % 2 == 0)
        .inspect(|x| println!("map sees {x}"))
        .map(|x| x * 10)
        .take(1)                            // 只取第一个
        .collect();
    println!("{taken:?}");                  // [20]
    // 打印的先后：filter sees 1、filter sees 2、map sees 2，最后才是 [20]
}
```

上面这段 Rust 代码做的事：同样的三步，结果同样只有 20，过程却大不一样，正是比喻里那条传送带。`collect` 站在传送带末端喊第一声“下一个！”，这一声穿过 `take`、`map`，传到 `filter`。`filter` 向 `nums` 要来 1，一看是奇数，不要，马上再要一个：2 是偶数，放行。2 往下走，经过第二面镜子，被 `map` 变成 20，`take(1)` 收下了它，它的名额满了。`collect` 喊第二声时，`take` 直接回答“没有了”，传送带就此停住：3、4、5 从来没有上过传送带。

这个差别什么时候要紧？当链条的后半段只要前面的一小部分时。JavaScript 那段白算了 40，还造出两个中间数组；Rust 这段只做该做的活，中间什么都不造。反过来说，如果链的每一步都要处理全部元素，最后也全部收下来，两种做法的工作量就差不多，这时链的用处只是写得短、读起来顺。

什么时候不该用链？闭包里要“顺手做事”的时候，比如打印、改外面的变量。元素是一个一个流过所有加工站的，做事的顺序和直觉不一样：上面两段代码是同一个“程序”，打印出来的次序却不同。这种时候用 `for` 循环一步一步写清楚，更好读。调试一条看不懂的链时，`inspect` 很有用：它不改动任何东西，只让你看见元素什么时候流到了哪一站。

最后揭开谜底：`for` 循环和所有的消费方法，底下做的都是同一件事，不停地调用 `next()`。

```rust
// Rust —— for 循环的真面目：一遍一遍地要“下一个”
fn main() {
    let nums = vec![1, 2, 3];
    let mut belt = nums.iter();        // 调用 next 会把传送带往前挪，所以 belt 得是 mut 的
    println!("{:?}", belt.next());     // Some(1)
    println!("{:?}", belt.next());     // Some(2)
    println!("{:?}", belt.next());     // Some(3)
    println!("{:?}", belt.next());     // None —— 传送带空了
    for n in &nums {                   // for 循环做的事和上面一样：要一个，处理一个，直到 None
        println!("{n}");
    }
}
```

`belt.next()` 每次交出一个 `Option`：有元素是 `Some(元素)`，传送带空了是 `None`。`for n in &nums { … }` 就是编译器替你写好的“循环调用 `next`：拿到 `Some` 就进入花括号，拿到 `None` 就结束”。链上的每个方法也守同一套规矩：`filter` 被叫 `next` 时，去向它的上游要一个元素，检查以后决定交出去，还是再要一个；`map`、`take` 也是这样一层套一层。所以元素总是一个一个地从最上游流到最下游，这就是惰性的真正含义。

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

> 📌 **另请参阅：** [第 10.1 章 — 泛型约束](ch10-1-generic-constraints.md) 讲的是关联类型，`Iterator` trait 里的 `Item` 就是一个关联类型，那里还亲手为一个类型实现了 `Iterator`；[第 13 章 — 并发](ch13-concurrency.md) 讲的是把 `move` 闭包交给线程。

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

1. 写 `fn word_counts(text: &str) -> HashMap<&str, i32>`，在 `text.split_whitespace()`（它把一句话按空白切成一个个词，交出一个迭代器）上用 `fold`。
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

**挑战**：同一件事有两种写法。先把下面这段 `for` 循环改写成一条迭代器链，再把链改写回循环。每一次的输出都要和原来一样。

要改写的循环（挑出奇数，乘 3，收进一个 `Vec`）：

```rust
let nums = vec![4, 7, 2, 9, 5, 8, 11];
let mut tripled = Vec::new();
for n in &nums {
    if n % 2 == 1 {
        tripled.push(n * 3);
    }
}
println!("{tripled:?}");   // [21, 27, 15, 33]
```

1. 用 `filter` 和 `map` 把它写成一条链，以 `collect` 结尾，收进一个 `Vec<i32>`。
2. 在链上加上 `take(3)`，只留前三个：结果是 `[21, 27, 15]`。
3. 反过来，用 `for` 循环写出 `take(3)` 的效果：收满三个就用 `break` 跳出循环（第 4 章讲过）。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 同一件事的两种写法：循环和链
fn main() {
    let nums = vec![4, 7, 2, 9, 5, 8, 11];
    let tripled: Vec<i32> = nums.iter().filter(|n| *n % 2 == 1).map(|n| n * 3).collect();   // 1.
    println!("{tripled:?}");                    // [21, 27, 15, 33]
    let first_three: Vec<i32> = nums.iter().filter(|n| *n % 2 == 1).map(|n| n * 3).take(3).collect();   // 2.
    println!("{first_three:?}");                // [21, 27, 15]
    let mut first_three_loop = Vec::new();      // 3.
    for n in &nums {
        if n % 2 == 1 {
            first_three_loop.push(n * 3);
            if first_three_loop.len() == 3 {
                break;
            }
        }
    }
    println!("{first_three_loop:?}");           // [21, 27, 15]
}
```

运行它，依次打印 `[21, 27, 15, 33]` 和两次 `[21, 27, 15]`。

**关键要点**：这一章里的迭代器链都能改写成循环：`filter` 是循环里的 `if`，`map` 是循环里的一句计算，`take(n)` 是“收满 n 个就 `break`”。把循环改写成链的时候，别忘了末尾要有消费方法。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：一个存钱罐闭包</strong>（点击展开）</summary>

**挑战**：照着这一章的计数器，写一个函数 `make_piggy_bank()`。它交出一个闭包，这个闭包收一个数，把它加到“到目前为止的总和”上，再交出新的总和。它像一个存钱罐：每投一次钱，告诉你里面一共有多少。

1. 函数的返回类型是 `impl FnMut(i32) -> i32`：闭包会改自己记下的总和。
2. 总和从 0 开始，只存在闭包里：写 `let mut total = 0;`，再给闭包加上 `move`。函数外面谁也碰不到它。
3. 闭包把收到的数加到 `total` 上，然后交出 `total`。
4. 在 `main` 里造两个存钱罐。给第一个依次投 5 和 10，给第二个投 100。三次调用的结果依次是 `5`、`15`、`100`，把它们打印在同一行。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 每个存钱罐有自己的一份 total
fn make_piggy_bank() -> impl FnMut(i32) -> i32 {
    let mut total = 0;
    move |amount| {
        total += amount;
        total
    }
}

fn main() {
    let mut mine = make_piggy_bank();
    let mut yours = make_piggy_bank();
    println!("{} {} {}", mine(5), mine(10), yours(100));   // 5 15 100
}
```

运行它，打印 `5 15 100`。再把第 1 条里的返回类型改成 `impl Fn(i32) -> i32` 试一下：编译不过，报 `E0594`，意思是“不能在 `Fn` 闭包里给 `total` 赋值”。会改自己记下的东西的闭包不会是 `Fn`。

**关键要点**：一个会改自己记下的东西的闭包是 `FnMut`。返回它时，返回类型要写 `FnMut`，调用它的人手里的变量也要写 `mut`。每次调用 `make_piggy_bank()` 都造出一份新的 `total`，所以两个存钱罐互不干扰。

</details>
</details>

***
