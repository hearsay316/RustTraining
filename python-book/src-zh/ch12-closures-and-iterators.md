## Rust 的闭包和 Python 的 lambda 有什么不同 {#rust-closures-vs-python-lambdas}

> **你将学到什么：** 能写多行的闭包（不只是只有一个式子的 lambda），`Fn`/`FnMut`/`FnOnce` 这三个 trait 关于“捕获”的规矩，迭代器链和列表推导式的对比，`map`/`filter`/`fold`，还有 `macro_rules!` 的基础知识。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **lambda**：Python 里不取名字的小函数。冒号左边写参数，右边只能写一个式子。
> - **捕获（capture）**：闭包把它外面用到的变量带在身上，以后调用时还能用。
> - **`Fn`/`FnMut`/`FnOnce`**：三张能力清单（trait），分别规定闭包能被怎样调用：只读地用、可以改着用、只能用一次。
> - **`map`/`filter`/`fold`**：迭代器上的三个方法。`map` 给每个元素做一次加工，`filter` 筛出符合条件的元素，`fold` 把一串元素一点点合并成一个结果。
> - **`macro_rules!`**：Rust 里定义宏的一种写法。宏是会写代码的代码，这一章的最后部分会讲。

### Python 的闭包和 lambda

先打个比方。

> **💡 生活比喻**
> 奶茶店的店长定下了一个数字 `n`（每杯加几毫升糖浆），然后交给店员一张做法卡片：“来一杯饮料，就往里加 `n` 毫升糖浆”。店员把卡片揣进口袋。以后不管什么时候照着卡片做，他都还记得当时的 `n` 是多少。
>
> 对应到程序里：做法卡片就是**闭包**（closure）——一个可以存起来、以后再调用的小函数；它“记得”外面的 `n`，这件事叫**捕获**（capture）。店长定数字、发卡片，就是函数 `make_adder`；`make_adder(5)` 发出来的，是一张“加 5”的卡片。

```python
# Python — lambdas are one-expression anonymous functions
double = lambda x: x * 2
result = double(5)  # 10

# Full closures capture variables from enclosing scope:
def make_adder(n):
    def adder(x):
        return x + n    # Captures `n` from outer scope
    return adder

add_5 = make_adder(5)
print(add_5(10))  # 15

# Higher-order functions:
numbers = [1, 2, 3, 4, 5]
doubled = list(map(lambda x: x * 2, numbers))
evens = list(filter(lambda x: x % 2 == 0, numbers))
```

这段 Python 代码（注释是英文的，这里用中文讲一遍）做了三件事：

- `double = lambda x: x * 2`：**lambda** 是 Python 里不取名字的小函数，也叫**匿名函数**（anonymous function）。它只能有一个式子，这个式子的值就是返回值。所以 `double(5)` 的结果是 10。
- `make_adder(n)` 里面又定义了一个 `adder(x)`，它的函数体用到了外层的 `n`。注释说“完整的闭包会捕获外层作用域里的变量”：**作用域**（scope）指一个变量在哪些地方能被用到。`add_5 = make_adder(5)` 拿到的是“加 5”的小函数，所以 `add_5(10)` 打印出 15。
- 最后是**高阶函数**（higher-order function）：把函数当参数传给别的函数。`map(lambda x: x * 2, numbers)` 把每个元素乘以 2，`filter(lambda x: x % 2 == 0, numbers)` 只留下偶数。外面套一层 `list(...)`，是把结果变成列表。

### Rust 的闭包

同一件事，Rust 这样写：

```rust
// Rust —— 闭包的写法是 |参数| 函数体
let double = |x: i32| x * 2;
let result = double(5);  // 10

// 闭包能捕获（记住）外层作用域里的变量：
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n    // `move` 把 `n` 的所有权转交给这个闭包
}

let add_5 = make_adder(5);
println!("{}", add_5(10));  // 15

// 用迭代器写的高阶函数：
let numbers = vec![1, 2, 3, 4, 5];
let doubled: Vec<i32> = numbers.iter().map(|x| x * 2).collect();
let evens: Vec<i32> = numbers.iter().filter(|&&x| x % 2 == 0).copied().collect();
```

和 Python 那段相比，结果一样（10 和 15），写法上有三处不同：

- 参数写在两根竖线之间：`|x: i32| x * 2`。竖线后面直接跟着函数体，不用写 `return`。
- `make_adder` 的返回类型写成 `impl Fn(i32) -> i32`，读作“返回一个能像函数一样调用的东西：给它一个 `i32`，它还回一个 `i32`”。`Fn` 是一张能力清单（trait），专门给闭包用，这一节最后细讲。
- `move |x| x + n` 里的 `move` 是一句明确的命令：让闭包把 `n` 的所有权一起带走。这里必须写 `move`，因为 `make_adder` 要把闭包交到函数外面去用；不带走的话，闭包只是借用函数里的 `n`，函数一结束 `n` 就没了。

最后两行是和 Python 对应的 `map`、`filter`，只是换成了迭代器的写法。`.filter(|&&x| x % 2 == 0)` 里的 `&&x` 是把“引用的引用”拆成数字本身；后面的 `.copied()` 再把数字复制一份，这样收集出来的才是一个 `Vec<i32>`，而不是一串引用。

> **📖 名词解释**
> - **匿名函数（anonymous function）**：不取名字的小函数。用一次就丢的短小函数，常常不取名字。
> - **`impl Trait` 写法**：在参数或返回值的位置写 `impl` 加一个 trait，意思是“任何实现了这个 trait 的东西都行”。`impl Fn(i32) -> i32` 就是“任何能收一个 `i32`、还回一个 `i32` 的闭包”。
> - **`move`**：写在闭包最前面，让闭包把它用到的变量一起带走，而不是只是借用。

### 闭包的写法对比

```text
Python:                              Rust:
─────────                            ─────
lambda x: x * 2                      |x| x * 2
lambda x, y: x + y                   |x, y| x + y
lambda: 42                           || 42

# Multi-line
def f(x):                            |x| {
    y = x * 2                            let y = x * 2;
    return y + 1                         y + 1
                                      }
```

这张对照表（左边 Python，右边 Rust）列了四种情况：

- 一个参数：`lambda x: x * 2` 对应 `|x| x * 2`。
- 两个参数：`lambda x, y: x + y` 对应 `|x, y| x + y`，参数之间用逗号隔开。
- 不要参数：`lambda: 42` 对应 `|| 42`，两根竖线紧挨着，中间什么都不写。
- 多行（表里的 Multi-line）：Python 的 lambda 写不了多行，只好改用 `def` 写一个有名字的函数 `f`；Rust 的闭包用花括号 `{ }` 把函数体包起来，就能写多行，而且照样不取名字。花括号里最后一行的 `y + 1` 后面没有分号，它就是返回值，相当于 Python 的 `return y + 1`。

这正是开头说的“能写多行的闭包”：Rust 的闭包不只是“一个式子”，它可以是好几行的一整段。

### 闭包的捕获 —— Rust 有什么不同

这一段讲一个 Python 里有名的坑，以及 Rust 是怎样躲开它的。

```python
# Python — closures capture by reference (late binding!)
funcs = [lambda: i for i in range(3)]
print([f() for f in funcs])  # [2, 2, 2] — surprise! All captured the same `i`

# Fix with default arg trick:
funcs = [lambda i=i: i for i in range(3)]
print([f() for f in funcs])  # [0, 1, 2]
```

这段 Python 代码演示了什么：

- `funcs = [lambda: i for i in range(3)]` 用列表推导式造出 3 个小函数，每一个的函数体都是“返回 `i`”。
- 可是调用它们，打印出来的是 `[2, 2, 2]`，不是 `[0, 1, 2]`。注释里说的**按引用捕获**（capture by reference）和**晚绑定**（late binding）就是原因：闭包带在身上的不是“`i` 当时的值”，而是“去找 `i` 这个变量”的一条线索。等到真正调用 `f()` 的时候才去查 `i`，这时循环早就结束了，`i` 停在 2。三个闭包找到的是同一个 `i`，所以全是 2。
- 修补的办法是一个小技巧：默认参数。写成 `lambda i=i: i`，括号里的 `i=i` 会在定义这个 lambda 的当下，就把当时 `i` 的值固定下来当作默认参数。于是每个闭包各自记住了一个数，打印出正确的 `[0, 1, 2]`。

> **💡 生活比喻**
> 老师给三个同学每人发一张便签，让他们以后报出“编号”。
>
> 第一种写法（`lambda: i`）：便签上写的是“去讲台上的号码牌看一眼，上面是几就报几”。下课时，号码牌最后停在 2，所以三个人都报 2。
>
> 第二种写法（`lambda i=i: i`）：发便签的时候，当场把号码抄在便签上。三个人拿到的分别是 0、1、2，以后号码牌怎么变都跟他们没关系。
>
> 对应到程序里：号码牌就是循环变量 `i`；“抄在便签上”就是让每个闭包各自拿到一份当时的值。

```rust
// Rust —— 闭包的捕获不会出错（没有“晚绑定”这个坑）
let funcs: Vec<Box<dyn Fn() -> i32>> = (0..3)
    .map(|i| Box::new(move || i) as Box<dyn Fn() -> i32>)
    .collect();

let results: Vec<i32> = funcs.iter().map(|f| f()).collect();
println!("{:?}", results);  // [0, 1, 2] —— 正确！

// `move` 让每个闭包都拿到一份 `i` 的副本 —— 没有“晚绑定”的意外。
```

Rust 这边用不着小技巧：`move || i` 让每个闭包拿到一份 `i` 的副本，相当于发便签时当场把数字抄下来。所以结果是正确的 `[0, 1, 2]`。

代码里还有两处写法值得认识：

- `Vec<Box<dyn Fn() -> i32>>`：一个列表，每个元素是一个 `Box`（收纳盒），盒子里装着“实现了 `Fn` 这张清单、调用时不用给参数、会还回一个 `i32`”的东西。`dyn` 表示这是 **trait 对象**（trait object）：不写明盒子里到底是哪一个闭包，只知道它能像函数一样调用。每个闭包的类型都是编译器私下起的、各不相同，要想把 3 个闭包放进同一个 `Vec`，就得像这样统一说成“装在收纳盒里的 `Fn`”。
- `Box::new(move || i) as Box<dyn Fn() -> i32>`：先造出一个收纳盒，`as` 后面的部分是在说“把这个盒子看成上面那一种统一的类型”。`.map(|f| f())` 则是对列表里的每个闭包 `f`，调用一次 `f()`，再把返回的数字收集进 `results`。

> **📖 名词解释**
> - **晚绑定（late binding）**：“绑定”是说闭包和变量挂上钩。晚绑定是钩子挂得晚：闭包不记下变量当时的值，等到被调用的那一刻才去看变量现在是多少。
> - **按引用捕获（capture by reference）**：闭包带走的只是“去哪里找这个变量”的线索，不是变量当时的值。

### 闭包的三个 trait

Rust 把闭包分成三种，看它怎样对待捕获来的变量。

```rust
// Rust 的闭包会实现下面这三个 trait 中的一个或几个：

// Fn —— 可以调用多次，不会修改捕获来的变量（最常见）
fn apply(f: impl Fn(i32) -> i32, x: i32) -> i32 { f(x) }

// FnMut —— 可以调用多次，可能会修改捕获来的变量
fn apply_mut(mut f: impl FnMut(i32) -> i32, x: i32) -> i32 { f(x) }

// FnOnce —— 只能调用一次（会把捕获来的变量用掉）
fn apply_once(f: impl FnOnce() -> String) -> String { f() }

// Python 里没有对应的东西 —— 闭包永远都像 Fn。
// 在 Rust 里，该用哪个 trait 由编译器自动判断。
```

先打个比方。

> **💡 生活比喻**
> - `Fn`：像从图书馆**借来一本只许看的书**。你可以一遍又一遍地翻看，但不能在上面写字。每看一次，书都还是原样。
> - `FnMut`：像借来一本**练习本**。可以反复用，但每用一次都可能在上面写写画画，所以下一次打开时，它可能已经变了。
> - `FnOnce`：像别人把一件东西**整个送给你**。东西交出去就没有了，所以只能送一次。
>
> 对应到程序里：“看”和“用”就是调用这个闭包；书、练习本和送掉的东西，就是闭包捕获的变量。

对照代码来看：

- `apply` 的参数 `f: impl Fn(i32) -> i32`：`f` 是一个可以反复调用、不会修改捕获变量的闭包，调用时收一个 `i32`、还回一个 `i32`。这是最常见的一种。
- `apply_mut` 的参数 `mut f: impl FnMut(i32) -> i32`：这个闭包可能会修改自己捕获的变量，所以参数前面多了个 `mut`，允许它被改动。
- `apply_once` 的参数 `f: impl FnOnce() -> String`：这个闭包只能调用一次，因为它会把捕获的变量用掉。调用完还回一段文字 `String`。

三个函数的函数体都只是把闭包调用了一次：`f(x)` 或者 `f()`。

注释里最后两行是和 Python 的对比：Python 里没有这样的区分，闭包永远都像 `Fn` 那样。在 Rust 里，该用哪一个 trait 不用你操心：编译器会看你实际怎样使用闭包，自动判断。

***

## 迭代器和生成器的对比 {#iterators-vs-generators}

### Python 的生成器

先打个比方。

> **💡 生活比喻**
> 自动售货机不把饮料提前全摆在台面上。你投一次币、按一下按钮，它才掉出一瓶；要多少，给多少。
>
> 对应到程序里：售货机就是**生成器**（generator）；按一下按钮，就是调用一次 `next()`；掉出来的那瓶饮料，就是这次吐出的值。

```python
# Python — generators with yield
def fibonacci():
    a, b = 0, 1
    while True:
        yield a
        a, b = b, a + b

# Lazy — values computed on demand
fib = fibonacci()
first_10 = [next(fib) for _ in range(10)]

# Generator expressions — like lazy list comprehensions
squares = (x ** 2 for x in range(1000000))  # No memory allocation
first_5 = [next(squares) for _ in range(5)]
```

这段 Python 代码讲了三样东西：

- **生成器**：带 `yield` 的函数。`yield a` 的意思是“先交出 `a` 这个值，然后停在原地歇着；下次有人要，再从停下的地方接着算”。斐波那契数列从 0、1 开始，每个数都是前两个数的和（`a, b = b, a + b` 就是让它往前走一步）。这个数列有无穷多个数，本来就没法一口气算完，正好用“要一个、给一个”的办法。
- 注释里的 **lazy（惰性）**：值等到有人要的时候才计算。`fib = fibonacci()` 只是造好了机器，一个数都还没算；调用 `next(fib)` 按一下，才吐出下一个数。所以 `[next(fib) for _ in range(10)]` 取到的是前 10 个数。
- **生成器表达式**（generator expression）：`(x ** 2 for x in range(1000000))`，样子像列表推导式，只是外面套的是圆括号。注释说它像“惰性的列表推导式”：一百万个平方并没有真的算出来，也不占内存（No memory allocation 就是“没有分配内存”），每次调用 `next(squares)` 才算一个。这里只取了前 5 个。

> **📖 名词解释**
> - **生成器（generator）**：Python 里用 `yield` 做出来的“要一个、给一个”的东西。
> - **`yield`**：Python 的关键字。程序跑到它这里，就先交出一个值、暂停，下次再从这儿继续。
> - **惰性（lazy）**：不催不动。值不提前算，等有人要的时候才算。
> - **斐波那契数列**：0、1、1、2、3、5、8……从第三个数起，每个数都是前两个数的和。

### Rust 的迭代器

Rust 没有 `yield`，不过能做到同样的事：给自己的类型实现 `Iterator` 这张清单。迭代器像一条传送带，每次吐出一个元素，直到没有为止。

```rust
// Rust —— Iterator trait（意思相近，写法不同）
struct Fibonacci {
    a: u64,
    b: u64,
}

impl Fibonacci {
    fn new() -> Self {
        Fibonacci { a: 0, b: 1 }
    }
}

impl Iterator for Fibonacci {
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        let current = self.a;
        self.a = self.b;
        self.b = current + self.b;
        Some(current)
    }
}

// 惰性求值 —— 值等到要用时才计算（和 Python 的生成器一模一样）
let first_10: Vec<u64> = Fibonacci::new().take(10).collect();

// 迭代器链 —— 相当于 Python 的生成器表达式
let squares: Vec<u64> = (0..1_000_000u64).map(|x| x * x).take(5).collect();
```

把这段代码拆开看：

- `struct Fibonacci { a: u64, b: u64 }`：一台会算斐波那契数列的小机器，身上只记着两个数 `a` 和 `b`。`u64` 是 64 位的无符号整数类型。
- `Fibonacci::new()`：造一台新机器，一开始 `a` 是 0、`b` 是 1。
- `impl Iterator for Fibonacci`：清单上要填两样。`type Item = u64;` 是**关联类型**（associated type），说明这台机器吐出的是 `u64` 类型的数；`next(&mut self)` 是被叫一下就走一步：先把当前的 `a` 交出去，再把 `a`、`b` 往前挪一格。
- 还有数可给的时候，`next` 返回 `Some(current)`，也就是盒子里装着当前的数。这个数列永远算不完，所以它永远不会给出 `None`（`None` 是迭代器用来表示“没有了”的信号）。

最后两行就是注释里说的“惰性”和“迭代器链”：

- `Fibonacci::new().take(10).collect()`：`take(10)` 表示“只要前 10 个”，`collect()` 把它们收进一个 `Vec<u64>`。传送带只走了 10 步就停，不会没完没了地算下去。
- `(0..1_000_000u64).map(|x| x * x).take(5).collect()`：这一条迭代器链相当于 Python 的生成器表达式。`0..1_000_000u64` 是从 0 到 999 999 的范围（数字里的下划线只是为了好读），`map` 负责算平方。范围虽然写的是一百万，但 `take(5)` 只要 5 个，所以实际上只算了 5 个平方。

***

## 推导式和迭代器链的对比

这一节把 Python 的推导式写法，一一对应到 Rust 的迭代器链上。

### 列表推导式 → map/filter/collect

```python
# Python comprehensions:
squares = [x ** 2 for x in range(10)]
evens = [x for x in range(20) if x % 2 == 0]
names = [user.name for user in users if user.active]
pairs = [(x, y) for x in range(3) for y in range(3)]
flat = [item for sublist in nested for item in sublist]
```

Python 的五种列表推导式，逐行看：

- `squares`：0 到 9，每个数平方。
- `evens`：0 到 19 里的偶数。后面跟着的 `if x % 2 == 0` 是筛选条件。
- `names`：只留下“活跃”的用户（`user.active` 为真），取出他们的名字。
- `pairs`：两层 `for`，造出所有 `(x, y)` 组合，一共 9 对。
- `flat`：`nested` 是“列表套列表”，这一句把它摊平成一层。

```mermaid
flowchart LR
    A["原始数据<br/>[1,2,3,4,5]"] -->|".iter()"| B["迭代器"]
    B -->|".filter(x: x%2==0)"| C["[2, 4]"]
    C -->|".map(x: x*x)"| D["[4, 16]"]
    D -->|".collect()"| E["Vec&lt;i32&gt;<br/>[4, 16]"]
    style A fill:#ffeeba
    style E fill:#d4edda
```

这张流程图画的是一条迭代器链的工作过程，从左往右看：

1. 最左边的 `A` 是原始数据 `[1,2,3,4,5]`。
2. `.iter()` 把它变成一个迭代器。
3. `.filter(...)` 只留下偶数，剩下 `[2, 4]`。
4. `.map(...)` 把每个数平方，得到 `[4, 16]`。
5. `.collect()` 把结果收进一个 `Vec<i32>`，也就是最后的 `[4, 16]`。

> **关键洞察**：Rust 的迭代器是惰性的 —— 不调用 `.collect()`，就什么都不会发生。Python 的生成器也是这样工作的，但列表推导式是急切求值的。

```rust
// Rust 的迭代器链：
let squares: Vec<i32> = (0..10).map(|x| x * x).collect();
let evens: Vec<i32> = (0..20).filter(|x| x % 2 == 0).collect();
let names: Vec<&str> = users.iter()
    .filter(|u| u.active)
    .map(|u| u.name.as_str())
    .collect();
let pairs: Vec<(i32, i32)> = (0..3)
    .flat_map(|x| (0..3).map(move |y| (x, y)))
    .collect();
let flat: Vec<i32> = nested.iter()
    .flat_map(|sublist| sublist.iter().copied())
    .collect();
```

这五行 Rust 代码和上面的 Python 推导式一一对应：

- 前两行（平方、偶数）直接对应 `squares` 和 `evens`。
- `names`：`users.iter()` 让用户列表变成一条传送带；`.filter(|u| u.active)` 留下活跃的用户；`.map(|u| u.name.as_str())` 取出名字，其中 `as_str()` 把 `String` 变成一段文字的借用 `&str`；最后 `collect()` 收进 `Vec<&str>`。
- `pairs`：对应两层 `for` 的推导式。外层 `(0..3)` 的每个 `x`，经过 `.flat_map(...)` 变成一条内层传送带 `(0..3).map(move |y| (x, y))`；`flat_map` 再把这些内层传送带首尾相接。内层闭包里的 `move` 让它把 `x` 带在身上。
- `flat`：对应“摊平”的那一句。`nested.iter()` 吐出一个个子列表，`.flat_map(|sublist| sublist.iter().copied())` 把每个子列表里的元素接成一条传送带，`.copied()` 负责把借来的数字复制一份。

> **📖 名词解释**
> - **推导式（comprehension）**：Python 里用一行写出“遍历、加工、收集”三件事的写法。方括号是列表推导式，花括号写“键: 值”是字典推导式，只写一个值是集合推导式。
> - **元组（tuple）**：把几个值按顺序捆在一起，比如 `(x, y)`。
> - **`&str`**：一段文字的借用。`String` 是自己拥有文字本身的类型，`&str` 只是借来看。

### 字典推导式 → 用 collect 收进 HashMap

```python
# Python
word_lengths = {word: len(word) for word in words}
inverted = {v: k for k, v in mapping.items()}
```

```rust
// Rust
let word_lengths: HashMap<&str, usize> = words.iter()
    .map(|w| (*w, w.len()))
    .collect();
let inverted: HashMap<&V, &K> = mapping.iter()
    .map(|(k, v)| (v, k))
    .collect();
```

Python 的两种**字典推导式**（dict comprehension），Rust 都用 `collect` 收进 `HashMap`（哈希表，相当于 Python 的字典）：

- `word_lengths`：每个单词对上它的长度。Rust 这边 `words.iter()` 吐出的是单词的借用，所以 `.map(|w| (*w, w.len()))` 先用 `*w` 取出单词本身（一段文字 `&str`），再和长度 `w.len()` 配成一对。`collect()` 看到左边写着 `HashMap<&str, usize>`，就知道要把每一对当成“键和值”收进哈希表。`usize` 是表示“长度、个数”的非负整数类型。
- `inverted`：把字典反过来，键和值交换。`mapping.iter()` 吐出的每一项是 `(k, v)` 这样的一对；`.map(|(k, v)| (v, k))` 用**模式匹配**把这一对拆开，再交换位置。

### 集合推导式 → 用 collect 收进 HashSet

```python
# Python
unique_lengths = {len(word) for word in words}
```

```rust
// Rust
let unique_lengths: HashSet<usize> = words.iter()
    .map(|w| w.len())
    .collect();
```

**集合推导式**（set comprehension）：`{len(word) for word in words}` 收集所有单词的长度，重复的只留一份。Rust 这边把 `collect` 的目标写成 `HashSet<usize>`（哈希集合，相当于 Python 的 `set`），其余的交给 `.map(|w| w.len())`。

### 常用的迭代器方法

| Python | Rust | 说明 |
|--------|------|-------|
| `map(f, iter)` | `.map(f)` | 给每个元素做一次变换 |
| `filter(f, iter)` | `.filter(f)` | 留下符合条件的元素 |
| `sum(iter)` | `.sum()` | 把所有元素加起来 |
| `min(iter)` / `max(iter)` | `.min()` / `.max()` | 返回 `Option` |
| `any(f(x) for x in iter)` | `.any(f)` | 只要有一个符合就为真 |
| `all(f(x) for x in iter)` | `.all(f)` | 全部符合才为真 |
| `enumerate(iter)` | `.enumerate()` | 序号加值 |
| `zip(a, b)` | `a.zip(b)` | 把元素配成对 |
| `len(list)` | `.count()`（会消耗掉！）或者 `.len()` | 数一数有几个元素 |
| `list(reversed(x))` | `.rev()` | 倒着迭代 |
| `itertools.chain(a, b)` | `a.chain(b)` | 把迭代器首尾相接 |
| `next(iter)` | `.next()` | 取下一个元素 |
| `next(iter, default)` | `.next().unwrap_or(default)` | 带默认值 |
| `list(iter)` | `.collect::<Vec<_>>()` | 变成实实在在的集合 |
| `sorted(iter)` | 先 `collect`，再 `.sort()` | 没有惰性的排序迭代器 |
| `functools.reduce(f, iter)` | `.fold(init, f)` 或者 `.reduce(f)` | 累积 |

表里有几处容易看漏：

- **`.count()` 后面的感叹号**：`count()` 要把传送带从头走到尾才数得出来，走完以后这个迭代器就用掉了，不能再走第二遍。表里还给了另一种办法 `.len()`：对 `Vec` 这种已经存好全部元素的集合，直接问它长度就行。
- **`sorted(iter)` 那一行**：Rust 没有“惰性的排序迭代器”。要排序，只能先 `collect` 收进一个集合，再调用 `.sort()`。
- **`.fold(init, f)`**：fold 的意思是“折叠”，把一串元素一点点合并成一个结果。`init` 是起点值，`f` 规定“怎样把当前的结果和下一个元素合并”。它相当于 Python 的 `functools.reduce(f, iter)`，也就是开头提到的 `fold`。
- **“返回 `Option`”那一行**：一串数字可能是空的，找不到最小值或最大值时，`.min()` 和 `.max()` 就返回 `None`。盒子里可能有、也可能没有，所以用 `Option`。

### 关键区别

```text
Python iterators:                     Rust iterators:
─────────────────                     ──────────────
- Lazy by default (generators)       - Lazy by default (all iterator chains)
- yield creates generators            - impl Iterator { fn next() }
- StopIteration to end               - None to end
- Can be consumed once               - Can be consumed once
- No type safety                      - Fully type-safe
- Slightly slower (interpreter)       - Zero-cost (compiled away)
```

上面这张对照表（左边是 Python 的迭代器，右边是 Rust 的迭代器）逐行说：

- **默认都是惰性的**：Python 靠生成器做到惰性；Rust 所有的迭代器链天生就是惰性的。
- **怎样造出来**：Python 用 `yield` 造出生成器；Rust 是为自己的类型实现 `Iterator`，也就是写出 `impl Iterator { fn next() }`。
- **怎样表示“没有了”**：Python 吐完以后用 `StopIteration` 异常表示结束；Rust 的 `next()` 用返回 `None` 表示结束。
- **只能消耗一次**：两边一样，一条传送带走完就不能再走第二遍。
- **类型安全**：Python 没有类型保证；Rust 完全有类型保证。
- **快慢**：Python 稍微慢一点，因为要经过解释器；Rust 是零成本的（编译时就被“编译没了”，compiled away）。

> **📖 名词解释**
> - **`StopIteration`**：Python 的一种**异常**（exception）。程序“抛出”异常，是在说“出事了，这里处理不了”。迭代器没有东西可给时，就抛出 `StopIteration` 来表示“结束了”。
> - **解释器（interpreter）**：负责读懂并一行行运行 Python 代码的那个程序。Python 代码每次运行都要经过它，所以会慢一些。
> - **零成本（zero-cost）**：写起来更方便的语法，编译出来的代码和亲手写的高效代码一样快，不多花性能。编译器会把迭代器链直接优化成和手写循环一样的代码。

***


<!-- ch12a: Macros -->
## Rust 为什么要有宏 {#why-macros-exist-in-rust}

Python 没有宏系统 —— 它做元编程，靠的是装饰器、元类和运行时的自省。Rust 则用宏在编译期生成代码。

先打个比方。

> **💡 生活比喻**
> 宏像一枚**印章**：你先刻好一个花样（定义宏），以后在纸上需要的地方盖一下（调用宏），就印出一整段一模一样的图案（代码）。盖章发生在“印刷之前”，也就是**编译期**——程序还没跑，编译器正在检查和翻译你的代码。
>
> Python 没有印章。它用的是另一套办法：程序跑起来的时候，让代码去查看别的代码、给它们加功能。这叫**元编程**。

> **📖 名词解释**
> - **宏（macro）**：会写代码的代码，像印章：编译之前替你盖出一模一样的一段代码。Rust 里调用宏时，名字后面跟着感叹号，比如 `println!`。
> - **元编程（metaprogramming）**：写出来的代码不直接干活，而是用来生成、查看或者加工别的代码。
> - **装饰器（decorator）**：Python 里写在函数或类定义的上方、以 `@` 开头的那一行。它接手下面这个函数或类，加工一下，再交还给你。
> - **元类（metaclass）**：Python 里“类的类”。类是用来造对象的，元类是用来造类的，可以在造类的时候插一手。
> - **自省（introspection）**：程序运行的时候查看自己：某个对象有哪些属性、叫什么名字、是什么类型。
> - **编译期**：做饭前看菜谱——程序还没跑，编译器在检查和翻译你的代码。

### Python 的元编程和 Rust 的宏对比

```python
# Python — decorators and metaclasses for metaprogramming
from dataclasses import dataclass
from functools import wraps

@dataclass              # Generates __init__, __repr__, __eq__ at import time
class Point:
    x: float
    y: float

# Custom decorator
def log_calls(func):
    @wraps(func)
    def wrapper(*args, **kwargs):
        print(f"Calling {func.__name__}")
        return func(*args, **kwargs)
    return wrapper

@log_calls
def process(data):
    return data.upper()
```

这段 Python 代码用了两种手段：

- `@dataclass`：一个**装饰器**，写在 `class Point` 的上面。它在**导入**（import）的时候就自动替你生成 `__init__`（创建对象的方法）、`__repr__`（把对象变成文字的方法）和 `__eq__`（判断两个对象是否相等的方法）。注释里的 “at import time” 就是“在导入的时候”。
- 自己写的装饰器 `log_calls`：它接收一个函数 `func`，交还一个新函数 `wrapper`。`wrapper` 先打印 `Calling` 加上函数的名字，再调用原来的函数。`@wraps(func)` 让新函数保留原函数的名字这些信息。把 `@log_calls` 贴在 `process` 上面以后，每次调用 `process(data)` 都会先打印一行 `Calling process`，再把文字变成大写交回来。

```rust
// Rust —— 用派生宏和声明式宏来生成代码
#[derive(Debug, Clone, PartialEq)]  // 在 COMPILE time（编译期）生成 Debug、Clone、PartialEq 的实现
struct Point {
    x: f64,
    y: f64,
}

// 声明式宏（就像一个模板）
macro_rules! log_call {
    ($func_name:expr, $body:expr) => {
        {
            println!("Calling {}", $func_name);
            $body
        }
    };
}

fn process(data: &str) -> String {
    log_call!("process", data.to_uppercase())
}
```

Rust 做同样的事，用的是两样工具：

- `#[derive(Debug, Clone, PartialEq)]`：**派生宏**（derive macro）。它和 Python 的 `@dataclass` 干的是同一类活：你写上名字，它替你生成实现。位置从类的上面挪到了 `struct` 的上面，写法从 `@名字` 变成了 `#[derive(...)]`。最大的不同在时间点：注释里特意大写的 **COMPILE time** 是说，这些实现是在**编译期**生成的，不是等到程序运行的时候。
- `macro_rules! log_call { ... }`：自己写的一个**声明式宏**（declarative macro），像一个模板。模板的左边是“长什么样才算匹配”：`($func_name:expr, $body:expr)` 是两个用逗号隔开的表达式，分别起名叫 `$func_name` 和 `$body`；右边是“展开成什么”：先打印 `Calling` 和 `$func_name`，再给出 `$body`。所以 `log_call!("process", data.to_uppercase())` 在编译之前就会被换成这样一段代码：打印 `Calling process`，然后算出 `data.to_uppercase()` 交回来。

和 Python 的 `log_calls` 对比一下：Python 的 `wrapper` 是程序运行时套在原函数外面的一层新函数；Rust 的宏是在编译之前就把代码展开、贴到原处。

> **📖 名词解释**
> - **派生宏（derive macro）**：以 `#[derive(...)]` 的形式使用的宏。你列出想让结构体具备哪些能力（trait），它替你把这些能力的实现写出来。
> - **声明式宏（declarative macro）**：用 `macro_rules!` 定义的宏。你写出“匹配的写法”和“展开成的模板”，编译器照着替换。
> - **导入（import）**：Python 里把别的文件里的代码拿进来用的那一步（`import` 这一行执行的时候）。

### 常用的内置宏

```rust
// 下面这些宏在 Rust 里到处都在用：

println!("Hello, {}!", name);           // 带格式打印
format!("Value: {}", x);               // 生成带格式的 String
vec![1, 2, 3];                          // 创建一个 Vec
assert_eq!(2 + 2, 4);                  // 测试用的断言
assert!(value > 0, "must be positive"); // 布尔断言
dbg!(expression);                       // 调试打印：把表达式本身和它的值都打印出来
todo!();                                // 占位符 —— 能编译通过，但程序一旦跑到这里就会 panic（崩溃）
unimplemented!();                       // 标记这段代码还没写
panic!("something went wrong");         // 带着一条信息崩溃（就像 Python 里 raise RuntimeError）

// 这些为什么不做成函数，而要做成宏？
// - println! 能接收个数不固定的参数（Rust 的函数做不到）
// - vec! 能为任何类型、任何长度生成代码
// - assert_eq! 知道你比较的那段源代码长什么样
// - dbg! 知道文件名和行号
```

记住一个标志：名字后面跟着感叹号的，就是在调用宏，比如 `println!`、`vec!`、`assert_eq!`。这些都是 Rust 自带的宏。

> **📖 名词解释**
> - **断言（assertion）**：在代码里立下一条“必须成立”的规矩。程序跑到这里就检查一次，不成立就报错。
> - **panic（崩溃）**：程序自己发现出了不该出的事，停下来报错，不再继续往下跑。
> - **占位符（placeholder）**：先放一个东西占着位置，表示“这里的代码以后再写”。
> - **源代码（source code）**：你自己写的那份代码。**行号（line number）**：某一行代码在文件里排第几行。

## 用 macro_rules! 写一个简单的宏

```rust
// 相当于 Python 的 dict()
// Python: d = dict(a=1, b=2)
// Rust:   let d = hashmap!{ "a" => 1, "b" => 2 };

macro_rules! hashmap {
    ($($key:expr => $value:expr),* $(,)?) => {
        {
            let mut map = std::collections::HashMap::new();
            $(map.insert($key, $value);)*
            map
        }
    };
}

let scores = hashmap! {
    "Alice" => 100,
    "Bob" => 85,
    "Charlie" => 90,
};
```

来拆开看这个 `hashmap!` 宏。它的格式是 `macro_rules! 名字 { 规则 }`，每条规则写成 `(写法) => { 展开成的代码 }`：`=>` 的左边是匹配规则，右边是模板。

- `$key:expr`：`$key` 是一个随便起的名字，`:expr` 规定填进来的必须是一个**表达式**（expression），也就是能算出一个值的式子。`$key:expr => $value:expr` 描述的是一对“键 => 值”。
- `$( ... ),*`：括号里的内容可以重复出现零次或多次，每次之间用逗号隔开。
- `$(,)?`：最后可以再跟一个逗号，也可以不跟。所以例子末尾 `"Charlie" => 90,` 后面多出来的那个逗号不会出问题。
- 模板里的 `$(map.insert($key, $value);)*`：左边每匹配到一对键值，这里就照着盖出一句 `map.insert(...)`。

于是 `hashmap! { "Alice" => 100, "Bob" => 85, "Charlie" => 90, }` 在编译之前就被换成这样一段代码：先新建一个空的 `HashMap`，再依次插入三对，最后把这个 `HashMap` 交出来。效果和注释里 Python 的 `dict(a=1, b=2)` 一样，只是写法更像 Rust 自己的语法。

## 派生宏 —— 自动实现 trait

```rust
// #[derive(...)] 是 Rust 里对应 Python @dataclass 装饰器的东西

// Python:
// @dataclass(frozen=True, order=True)
// class Student:
//     name: str
//     grade: int

// Rust:
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Student {
    name: String,
    grade: i32,
}

// 常见的派生宏：
// Debug         → 用 {:?} 格式打印（相当于 __repr__）
// Clone         → .clone() 深拷贝
// Copy          → 隐式复制：赋值时自动复制一份（只有简单的类型才行）
// PartialEq, Eq → 用 == 比较（相当于 __eq__）
// PartialOrd, Ord → <、> 的比较和排序（相当于 __lt__ 等）
// Hash          → 可以当 HashMap 的键（相当于 __hash__）
// Default       → MyType::default()（相当于不带参数的 __init__）

// 各个 crate 提供的派生宏：
// Serialize, Deserialize（来自 serde）→ JSON/YAML/TOML 序列化
//                                  （相当于 Python 的 json.dumps/loads，但有类型保证）
```

注释里那段 Python 代码是拿来对照的。`@dataclass` 的两个开关：`frozen=True` 表示对象做好以后不许再改，`order=True` 表示对象之间可以比较大小、排序。Rust 这边，变量默认就不许改；比较和排序的本事，由 `derive` 列表里的 `PartialOrd`、`Ord` 提供。

注释最后两行提到的几个名字：`serde` 是 Rust 的一个 crate（包），专门做转换；JSON、YAML、TOML 是三种常用的文本格式，都用简单的文字把数据写成“键值对”的样子，方便保存和传输。

### Python 装饰器和 Rust 派生宏的对比

| Python 装饰器 | Rust 的 derive | 用途 |
|-----------------|-------------|---------|
| `@dataclass` | `#[derive(Debug, Clone, PartialEq)]` | 数据类 |
| `@dataclass(frozen=True)` | 默认就不可变 | 不可变性 |
| `@dataclass(order=True)` | `#[derive(Ord, PartialOrd)]` | 比较和排序 |
| `@total_ordering` | `#[derive(PartialOrd, Ord)]` | 完整的排序 |
| JSON 的 `json.dumps(obj.__dict__)` | `#[derive(Serialize)]` | 序列化 |
| JSON 的 `MyClass(**json.loads(s))` | `#[derive(Deserialize)]` | 反序列化 |

这张表里有两处要说明一下：

- 第二行：Python 要专门写上 `frozen=True`，对象才不可修改；Rust 的变量默认就不可变，所以这一格写的不是某个派生宏，而是“默认就不可变”。
- 最后两行：Python 里，把对象变成 JSON 文字要自己动手调用 `json.dumps`（把对象的属性字典打包成 JSON 文字），还原要调用 `json.loads` 再拆回对象；Rust 只要派生 `Serialize` 和 `Deserialize` 就行。

> **📖 名词解释**
> - **数据类（data class）**：主要用来装数据的类，字段多、方法少。
> - **`@total_ordering`**：Python 的一个装饰器。你只要写出一两个比较大小的方法，它替你把剩下的比较方法补齐。
> - **序列化 / 反序列化（serialization / deserialization）**：把东西打包成文字或字节，方便保存和运输；拆包还原。

---

## 练习

<details>
<summary><strong>🏋️ 练习：派生宏和自定义 Debug</strong>（点击展开）</summary>

**挑战**：创建一个 `User` 结构体，它有三个字段：`name: String`、`email: String` 和 `password_hash: String`。用 derive 派生 `Clone` 和 `PartialEq`，但 `Debug` 要自己手动实现，让它打印名字和邮箱，却把密码遮住（显示成 `"***"`）。

> **💡 生活比喻**
> 这就像快递单上把手机号的中间几位打成 `****`：该给别人看的（收件人、地址）照常显示，不该泄露的那几位用星号代替。
>
> 对应到程序里：快递单就是打印出来的 `Debug` 信息。名字和邮箱照常打印，`password_hash` 那一格换成写死的 `"***"`。

<details>
<summary>🔑 参考答案</summary>

```rust
use std::fmt;

#[derive(Clone, PartialEq)]
struct User {
    name: String,
    email: String,
    password_hash: String,
}

impl fmt::Debug for User {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("User")
            .field("name", &self.name)
            .field("email", &self.email)
            .field("password_hash", &"***")
            .finish()
    }
}

fn main() {
    let user = User {
        name: "Alice".into(),
        email: "alice@example.com".into(),
        password_hash: "a1b2c3d4e5f6".into(),
    };
    println!("{user:?}");
    // 输出：User { name: "Alice", email: "alice@example.com", password_hash: "***" }
}
```

参考答案做了什么：

- `#[derive(Clone, PartialEq)]`：`Clone` 和 `PartialEq` 照常派生。`Debug` 没有写在括号里，因为它要自己写。
- `impl fmt::Debug for User` 里的 `fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result`：这是 `Debug` 这张清单规定要写的方法。`f` 是打印时递给你的一支“笔”，往上面写什么，打印出来就是什么。
- `f.debug_struct("User").field(...).field(...).field(...).finish()`：像填一张表。先写上表名 `User`，再一格一格地填“字段名、内容”，最后 `.finish()` 表示填完了。关键在第三格：内容给的不是 `self.password_hash`，而是写死的字符串 `"***"`，所以真正的密码哈希值不会被打印出来。
- `"Alice".into()`：把文字转换成 `String`。`println!("{user:?}")` 里的 `:?` 表示“按 `Debug` 的格式打印”，于是调用的是我们手写的这段 `fmt`。

> **📖 名词解释**
> - **哈希（hash）**：把一段数据用固定的算法算出一串定长的值，相当于给数据算出一个“指纹”。`password_hash` 就是密码的指纹，系统通常存它，而不是存密码本身。
> - **敏感字段（sensitive field）**：存着不该给别人看的信息的字段，比如密码、密钥。

**关键要点**：和 Python 的 `__repr__` 不同，Rust 让你不费力气就能派生出 `Debug` —— 不过遇到敏感字段，你也可以自己重写它。这比 Python 更安全：在 Python 里，`print(user)` 可能一不小心就把秘密泄露出去。

</details>
</details>

***
