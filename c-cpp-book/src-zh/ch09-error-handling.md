## 从枚举讲到 `Option` 和 `Result` {#connecting-enums-to-option-and-result}

> **你将学到什么：** Rust 怎样用 `Option<T>` 代替空指针，用 `Result<T, E>` 代替异常；还有 `?` 运算符怎样让错误传递写起来又短又清楚。这是 Rust 最有特色的写法——错误是值，不是藏起来的控制流。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **枚举（enum）和变体（variant）**：枚举是“多选一”的盒子，一个枚举类型的值只能是列出来的其中一种情况；列出来的每种情况叫一个变体（第 6 章讲过）。
> - **`Option<T>`**：一个“可能有可能没有”的盒子。有东西时是 `Some(东西)`，没有东西时是 `None`。
> - **`Result<T, E>`**：一个“成功或失败，二选一”的盒子。成功时是 `Ok(结果)`，失败时是 `Err(错误)`。`T` 是成功结果的类型，`E` 是错误的类型。
> - **`<T>` 里的 `T`**：一个“空格”。用的时候把具体的类型填进去，比如 `Option<i32>` 就是“可能有一个 `i32` 整数，也可能没有”的盒子。这种带空格的写法叫泛型（generic）。
> - **标准库（standard library，代码里常写成 `std`）**：Rust 自带的一大包常用工具（各种类型和函数），装 Rust 的时候就一起装好了。
> - **空指针（null pointer）**：不指向任何东西的指针。在 C 和 C++ 里，人们用它表示“没有值”。
> - **异常（exception）**：C++ 处理错误的一种办法：出了错就“抛”出去，程序一下子跳到别的地方去接住它。
> - **错误传递（error propagation）**：函数自己处理不了错误，就把它交给调用自己的人，一层层往上传。
> - **控制流（control flow）**：程序按什么顺序往下走。“藏起来的控制流”是说：程序悄悄跳到了别的地方，从调用的位置看不出来。
> - **模式匹配（pattern matching）**：拿一个值去和一串“样子”（模式）逐个比对，对上哪一个，就走哪一段代码。`match` 是 Rust 里做这件事的写法。
> - **编译器（compiler）**：把 Rust 代码翻译成电脑能运行的程序的软件，翻译之前会先替你检查代码。

先打个比方。

> **💡 生活比喻**
> 想一种快递盒，盒盖上只能贴一张标签，标签只能从一张固定的清单里选。拿到盒子的人不用拆开猜，看一眼标签，就知道里面是哪一种情况。
> Rust 的 `Option` 就是这样一种盒子，清单上只有两张标签：`Some`（有东西）和 `None`（没有东西）。`Result` 也是，清单上是 `Ok`（办成了）和 `Err`（没办成，里面还附了一张写着原因的纸条）。
>
> 对应到程序里：这种盒子就是枚举；标签是变体；盒子里装的东西（比如那张写着原因的纸条），是变体带着的数据。

- 还记得前面学过的 `enum` 类型吗？Rust 的 `Option` 和 `Result` 其实就是标准库里定义的两个枚举：
```rust
// Option 在标准库（std）里就是照着下面这样定义的：
enum Option<T> {
    Some(T),  // 装着一个值
    None,     // 没有值
}

// Result 也是这样定义的：
enum Result<T, E> {
    Ok(T),    // 成功，装着值
    Err(E),   // 出错，装着错误的详情
}
```
- 这就是说，你学过的用 `match` 做模式匹配的那些办法，全都能直接用在 `Option` 和 `Result` 上
- Rust 里**没有空指针**——顶替它的是 `Option<T>`，而且编译器会逼你处理 `None` 这种情况

### 和 C++ 对照：异常和 `Result` 的对比

先打个比方。

> **💡 生活比喻**
> 你请一位同学去文件柜取一份材料，这就像调用一个函数。办事可以有两种规矩。
> C++ 异常的规矩是：他到了文件柜，发现柜子锁着，就在走廊里大喊一声“取不到！”（抛出异常），扭头就走。要是事先没人约好“听到喊声怎么办”（`try/catch`），这一声就没人接。更麻烦的是，你交给他的任务单（函数签名）上只写着“去取材料”，没写这件事可能办不成。
> Rust 的 `Result` 规矩是：任务单上写明“回来时交的，要么是材料，要么是一张写着原因的错误单”。你拿到回执，得先看清是哪一种，才能拿到里面的东西——想不看都不行。
>
> 对应到程序里：请人办事是函数调用；任务单是函数签名；大喊一声是 `throw`；“听到喊声怎么办”的约定是 `try/catch`；写着两种结果的回执，是 `Result<T, E>`。

下面这张表把 C++ 里常见的几种写法，和 Rust 里对应的写法放在一起对照：

| **C++ 的写法** | **Rust 里对应的写法** | **好处** |
|----------------|--------------------|--------------|
| `throw std::runtime_error(msg)` | `Err(MyError::Runtime(msg))` | 错误写在返回类型里——不可能忘掉处理 |
| `try { } catch (...) { }` | `match result { Ok(v) => ..., Err(e) => ... }` | 没有藏起来的控制流 |
| `std::optional<T>` | `Option<T>` | 必须写出穷尽的 `match`——不可能忘掉 `None` |
| `noexcept` 标注 | 默认就是这样——Rust 的函数全都是“noexcept” | 异常根本不存在 |
| `errno` / 返回码 | `Result<T, E>` | 类型安全，不可能忽略 |

> **📖 名词解释**
> - **`throw std::runtime_error(msg)`**：C++ 抛出异常的写法。`throw` 是“抛出”；`std::runtime_error` 是 C++ 标准库里的一种异常，表示“程序运行时出的错”；`msg` 是随异常一起带出去的错误文字。
> - **`Err(MyError::Runtime(msg))`**：随手起的例子。`MyError` 是自己定义的一种错误类型，`Runtime` 是它的一种情况，里面带着错误文字 `msg`。
> - **`try { } catch (...) { }`**：C++ 接住异常的写法。`try` 后面花括号里是“试着执行”的代码，那里一旦抛了异常，就跳到 `catch` 去处理；`catch (...)` 里的 `...` 表示“什么异常都接”。
> - **`match result { Ok(v) => ..., Err(e) => ... }`**：Rust 的对应写法。`result` 是一个 `Result` 盒子：是 `Ok`，就把里面的值交给 `v`；是 `Err`，就把里面的错误交给 `e`。两支都要写出来。
> - **`std::optional<T>`**：C++ 里“可能有值、也可能没有”的盒子，和 Rust 的 `Option<T>` 是一个意思。
> - **穷尽（exhaustive）**：所有可能的情况一个不落，全都写到了。Rust 的 `match` 必须是穷尽的。
> - **`noexcept`**：C++ 的一个标记，意思是“这个函数保证不抛出异常”。在 C++ 里，它要你自己动手加上；表里说 Rust“默认就是这样”，是因为 Rust 里根本没有异常。
> - **返回码（return code）和 `errno`**：C 语言里表示出错的办法。函数用一个特殊的返回值告诉调用的人“出错了”；`errno` 是 C 语言准备的一个变量，专门记着“上一次出错的原因”。
> - **类型安全（type-safe）**：类型是数据的种类，比如整数、文字。说一种写法“类型安全”，意思是编译器会替你检查类型对不对，不对就报错。

# Rust 的 `Option` 类型 {#rust-option-type}

先打个比方。

> **💡 生活比喻**
> 通讯录里有一栏“电话”。有的人没留电话。C 的办法是在这一栏里填一个特殊的号码（比如 0），表示“没有电话”。可它看上去和真号码一模一样，谁忘了检查，拿起电话就拨，就要出事。这就是空指针的麻烦。
> `Option` 的办法是把这一栏做成一个小盒子，盒盖上贴着标签：有电话的，标签是 `Some`，盒子里装着号码；没电话的，标签是 `None`，盒子是空的。想拿号码，得先看标签，这一步省不掉。
>
> 对应到程序里：那个特殊号码是空指针；小盒子是 `Option<T>`；标签是两个变体 `Some` 和 `None`；“必须先看标签”，就是编译器逼你处理 `None`。

- Rust 的 ```Option``` 类型是一个 ```enum```，只有两个变体：```Some<T>``` 和 ```None```
    - 它的用意是表示一种```可空```（nullable）的类型，也就是说，它要么装着一个这种类型的有效值（```Some<T>```），要么没有有效值（```None```）
    - ```Option``` 类型用在这样的 API 里：一次操作的结果，要么成功、返回一个有效的值，要么失败（但具体是什么错误并不重要）。比如，设想把一段文字解析成整数

> **📖 名词解释**
> - **可空（nullable）**：允许“没有值”的。一个可空的类型，要么有一个有效的值，要么没有。
> - **API**：一个库或程序提供给别人使用的函数、类型等。说“Rust 的 API”，就是 Rust 提供给你用的那些函数和类型。
> - **解析（parse）**：把一段文字按格式读懂，变成程序能直接用的东西，比如把 `"1234"` 变成整数 1234。
> - **`usize`**：一种无符号整数（只能表示 0 和正数），大小跟着电脑走（第 3 章讲过）。这里用它来记“位置”。

原文这一条举的例子是解析整数；下面这段代码先演示另一件更简单的事：在一段文字里找一小段文字。两件事的共同点是，结果都是“有，或者没有”。

```rust
fn main() {
    // 返回 Option<usize>
    let a = "1234".find("1");
    match a {
        Some(a) => println!("Found 1 at index {a}"),
        None => println!("Couldn't find 1")
    }
}
```

`"1234".find("1")` 是在文字 `"1234"` 里找 `"1"` 第一次出现的位置。找到了，交回来的是 `Some(位置)`；没找到，交回来的是 `None`。`"1234"` 的第一个字符就是 `"1"`，所以结果是 `Some(0)`，`match` 走 `Some(a)` 那一支，打印 `Found 1 at index 0`（在位置 0 找到了 1）。要是没找到，就会走 `None` 那一支，打印 `Couldn't find 1`（找不到 1）。位置也叫下标（index），从 0 开始数。

# Rust 的 `Option` 类型

- Rust 的 ```Option``` 有好几种处理的办法
    - ```unwrap()```：```Option<T>``` 是 ```None``` 时，它会 panic；否则它返回 ```T```。这是最不推荐的办法
    - ```or()``` 可以用来返回一个备用的值
    - ```if let``` 让我们能检验是不是 ```Some<T>```

> **正式项目里的写法**（production patterns）：想看正式项目的 Rust 代码里的真实例子，请读[用 unwrap_or 安全地取值](ch17-2-avoiding-unchecked-indexing.md#safe-value-extraction-with-unwrap_or)和[函数式变换：map、map_err、find_map](ch17-2-avoiding-unchecked-indexing.md#functional-transforms-map-map_err-find_map)。

先打个比方。

> **💡 生活比喻**
> 还是那个贴着标签的小盒子，你有三种办法对待它。
> `unwrap()` 是不看标签，直接伸手往里拿：盒子是空的，就当场出错。
> `or()` 是“没有就用备用的”：盒子是空的，就改用你事先准备好的备用值。
> `if let` 是“先看一眼标签”：标签是 `Some`，才打开盒子，把里面的东西拿出来用；不是，就走 `else` 那一边。
>
> 对应到程序里：盒子是 `Option`；备用值是写在 `or(...)` 括号里的那个值；“先看一眼标签”就是 `if let Some(a) = ...`。

> **📖 名词解释**
> - **panic（崩溃）**：程序运行的时候发现自己做了不允许的事，或者你明确叫它停下，它会报错并停下，不再往下跑。后面的“Rust 的错误处理”一节细讲。
> - **备用值（fallback value）**：想要的东西拿不到时，顶上去用的那个值。
> - **`unwrap()`**：不看盒子有没有东西，直接往里拿。盒子是空的（`None`），程序就 panic。
> - **`if let`**：`if let 模式 = 值` 是只检查一种情况的简写：值对得上这个模式，就执行花括号里的代码，同时把盒子里的东西交给变量；对不上，就走 `else`。
> - **`{a:?}`**：用“调试格式”打印 `a`。这种格式会把盒子的样子整个印出来，比如 `Some(0)`。

```rust
fn main() {
  // 这会返回一个 Option<usize>
  let a = "1234".find("1");
  println!("{a:?} {}", a.unwrap());
  let a = "1234".find("5").or(Some(42));
  println!("{a:?}");
  if let Some(a) = "1234".find("1") {
      println!("{a}");
  } else {
    println!("Not found in string");
  }
  // 这样会 panic
  // "1234".find("5").unwrap();
}
```

运行这段程序，会打印三行：`Some(0) 0`、`Some(42)` 和 `0`。

- 第一行：`a` 是 `Some(0)`。`{a:?}` 用调试格式把整个盒子印出来，所以是 `Some(0)`；`a.unwrap()` 把盒子里的 `0` 取了出来。
- 第二行：`"1234"` 里找不到 `"5"`，`find` 交回 `None`；`or(Some(42))` 把它换成备用的 `Some(42)`。
- 第三行：`find("1")` 找到了，`if let Some(a)` 对上了，打印出里面的 `0`。要是没找到，就会走 `else`，打印 `Not found in string`（不在这段文字里）。

最后两行被注释掉的代码是让你试的：把注释去掉再运行，`find("5")` 得到 `None`，对它调用 `unwrap()` 就会 panic。

# Rust 的 `Result` 类型 {#rust-result-type}

- Result 是一个和 ```Option``` 类似的 ```enum``` 类型，有两个变体：```Ok<T>``` 或者 ```Err<E>```
    - 在 Rust 里那些可能失败的 API 中，```Result``` 用得非常多。它的想法是：成功时，函数返回 ```Ok<T>```；失败时，函数返回一个具体的错误 ```Err<T>```

注意：上面第二条里写的是 ```Err<T>```，但装着错误的变体其实是 ```Err<E>```，本章开头那段定义里就是这么写的。

> **📖 名词解释**
> - **`use`**：把标准库（或者别的 crate）里的东西拿进来用的写法。`use std::num::ParseIntError;` 就是把 `ParseIntError` 拿进来。
> - **`ParseIntError`**：“解析整数出错”时用的错误类型。比如文字里混进了不是数字的字符，解析就会交回这个错误。
> - **`i32`**：32 位有符号整数，也就是能表示负数的整数（第 3 章讲过）。
> - **`parse()`**：把文字解析成某种类型的办法。解析失败时，它交回的不是一个整数，而是一个装着错误的 `Err` 盒子。
> - **`::<i32>`**：写在 `parse()` 后面，告诉它“我要 `i32` 类型的整数”。前两处没有这样写，而是把类型写在了变量 `a` 的声明里，效果一样。

```rust
  use std::num::ParseIntError;
  fn main() {
  let a : Result<i32, ParseIntError>  = "1234z".parse();
  match a {
      Ok(n) => println!("Parsed {n}"),
      Err(e) => println!("Parsing failed {e:?}"),
  }
  let a : Result<i32, ParseIntError>  = "1234z".parse().or(Ok(-1));
  println!("{a:?}");
  if let Ok(a) = "1234".parse::<i32>() {
    println!("Let OK {a}");  
  }
  // 这样会 panic
  //"1234z".parse().unwrap();
}
```

这段程序打印三行：

- `Parsing failed ...`（“解析失败”，后面是错误的详情）：`"1234z".parse()` 想把文字 `"1234z"` 变成一个整数，可末尾的 `z` 不是数字，所以交回来的是 `Err(...)`，里面装着一个 `ParseIntError`。`match` 走 `Err(e)` 那一支。
- `Ok(-1)`：`.or(Ok(-1))` 的意思是“失败了就改用 `Ok(-1)`”。
- `Let OK 1234`：`"1234".parse::<i32>()` 能成功，`if let Ok(a)` 对上了，于是打印出来。

最后两行被注释掉的代码，去掉注释再运行就会 panic，因为 `"1234z"` 解析不成功，`unwrap()` 遇到 `Err` 就 panic。

## `Option` 和 `Result`：一枚硬币的两面

`Option` 和 `Result` 关系很深——`Option<T>` 本质上就是 `Result<T, ()>`（一种错误那一栏什么都不记的 `Result`）：

| `Option<T>` | `Result<T, E>` | 意思 |
|-------------|---------------|---------|
| `Some(value)` | `Ok(value)` | 成功——值在这儿 |
| `None` | `Err(error)` | 失败——没有值（`Option`），或者带着错误的详情（`Result`） |

**两者之间的互相转换**：

```rust
fn main() {
    let opt: Option<i32> = Some(42);
    let res: Result<i32, &str> = opt.ok_or("value was None");  // Option → Result
    
    let res: Result<i32, &str> = Ok(42);
    let opt: Option<i32> = res.ok();  // Result → Option（丢掉错误）
    
    // 它们共用很多相同的方法：
    // .map(), .and_then(), .unwrap_or(), .unwrap_or_else(), .is_some()/is_ok()
}
```

- `ok_or(...)` 把 `Option` 变成 `Result`：`Some(42)` 变成 `Ok(42)`；要是盒子是 `None`，就变成 `Err(...)`，括号里写的就是给 `Err` 准备的错误。例子里准备的错误是一段文字 `"value was None"`（“值是 None”）。
- `ok()` 反过来，把 `Result` 变成 `Option`：`Ok(42)` 变成 `Some(42)`；`Err` 变成 `None`，错误本身被丢掉了。

> **📖 名词解释**
> - **`()`**：一种“什么结果都不带”的类型，读作“单元（unit）”。`Result<T, ()>` 的意思是：失败时只告诉你“失败了”，不说明原因。
> - **`&str`**：一段借来的文字（第 5 章讲过）。

> **经验法则**：“没有”是很正常的事时（比如拿一个键去查值，可能查不到），用 `Option`。失败需要解释原因时（比如读写文件、解析文字），用 `Result`。

# 练习：用 `Option` 实现 `log()` 函数 {#exercise-log-function-implementation-with-option}

🟢 **入门**

> **📖 名词解释**
> - **日志（log）**：程序运行时顺手记下来的一行行文字，用来告诉人“刚才发生了什么”。这里要写的 `log()` 函数，做的事就是往屏幕上打印一行日志。
> - **`Option<&str>`**：一个“可能有可能没有”的盒子，里面装的是一段借来的文字。
> - **`Result<(), ()>`**：一个“成功或失败”的盒子，只不过成功和失败两边都不带任何东西。

- 写一个 ```log()``` 函数，它收下一个 ```Option<&str>``` 类型的参数。如果参数是 ```None```，它应该打印一段默认的文字
- 这个函数应该返回一个 ```Result```，成功和出错两边都是 ```()```（在这个例子里，我们永远不会有错误）

<details><summary>参考答案（点击展开）</summary>

```rust
fn log(message: Option<&str>) -> Result<(), ()> {
    match message {
        Some(msg) => println!("LOG: {msg}"),
        None => println!("LOG: (no message provided)"),
    }
    Ok(())
}

fn main() {
    let _ = log(Some("System initialized"));
    let _ = log(None);
    
    // 另一种写法，用 unwrap_or：
    let msg: Option<&str> = None;
    println!("LOG: {}", msg.unwrap_or("(default message)"));
}
// 输出：
// LOG: System initialized
// LOG: (no message provided)
// LOG: (default message)
```

- `log` 用 `match` 分两种情况：参数里有文字（`Some(msg)`），就打印这段文字；参数是 `None`，就打印一句默认的话。两种情况都算成功，所以最后返回 `Ok(())`。
- `main` 里做的事，打印出来的就是末尾注释里写的那三行：`LOG: System initialized`（日志：系统初始化完成）、`LOG: (no message provided)`（日志：没有提供消息）、`LOG: (default message)`（日志：默认消息）。
- `let _ = ...` 的意思是“返回值我不要了，直接扔掉”。
- 后一种写法里，`msg` 是 `None`；`unwrap_or("(default message)")` 的意思是“盒子是空的，就用括号里的备用值”。

</details>

----

# Rust 的错误处理 {#rust-error-handling}

先打个比方。

> **💡 生活比喻**
> 骑车上学，路上出状况分两种。轻的：常走的那条路在施工，你绕一段别的路，照常到学校，到了跟同学说一声“今天绕路了”。这是还能补救的错，学照常上。重的：骑到半路发现刹车失灵——这时谁也不会“接着骑”，而是马上下车停下来。这是“停下来比接着走更安全”的错。
> Rust 也把错误分成这样两种：能补救的，报告一声，接着往下走；按理根本不该发生的严重问题，就当场停下。
>
> 对应到程序里：绕路、说一声“今天绕路了”，是用 `Result` 报告错误；发现刹车失灵马上停车，就是 panic。出发前捏一捏刹车闸、确认它是好的，就是 `assert!` 这样的自检。

- Rust 的错误分两种：不可恢复的（致命的，fatal）和可恢复的。致命错误会导致 ```panic```
    - 一般来说，会导致 ```panic``` 的情况应该避免。```panic``` 是程序里的 bug 引起的，比如下标越界、对一个 ```Option<None>``` 调用 ```unwrap()```，等等
    - 对于“按理不可能发生”的情况，明明白白地写一个 ```panic``` 是可以的。```panic!``` 和 ```assert!``` 这两个宏可以用来做自检

> **📖 名词解释**
> - **可恢复的错误（recoverable error）**：报告之后，程序还能接着运行的错误。比如要读的文件不存在，报告一声，换一条路走就是了。这种错误用 `Result` 报告。
> - **不可恢复的错误（irrecoverable error，也叫致命错误，fatal error）**：程序没法再往下运行的错误。遇到它，程序就 panic。
> - **bug**：程序里的毛病，会让程序做出不该做的事。
> - **下标越界**：下标是元素在一排格子里的编号，从 0 开始数。编号超出了格子的总数，就叫越界。
> - **`Option<None>`**：原文这样写，意思是“里面是 `None` 的 `Option` 盒子”。
> - **宏（macro）**：会写代码的代码，像印章：编译之前替你盖出一模一样的一段代码。`panic!` 和 `assert!` 是标准库里的两个宏：`panic!("...")` 让程序立刻 panic，并打印你写的那句话；`assert!(条件)` 先检查条件，条件不成立才 panic。
> - **自检（sanity check）**：确认事情还合乎常理的检查。比如“这个数按理应该是 42”，不是，就说明程序出了毛病。
> - **`vec![0, 1]`**：造出一个向量（`Vec`，可以变长的一排格子，第 5 章讲过），里面放着 0 和 1。

```rust
fn main() {
   let x : Option<u32> = None;
   // println!("{x}", x.unwrap()); // 会 panic
   println!("{}", x.unwrap_or(0));  // 没问题——打印 0
   let x = 41;
   //assert!(x == 42); // 会 panic
   //panic!("Something went wrong"); // 无条件 panic
   let _a = vec![0, 1];
   // println!("{}", a[2]); // 越界会 panic；改用 a.get(2)，它会返回 Option<T>
}
```

这段程序只会打印一个 `0`：`x` 是 `None`，`unwrap_or(0)` 在盒子是空的时候用备用的 `0`。其余几行都被注释掉了，去掉注释再运行，每一种都会 panic：

- 对 `None` 调用 `unwrap()`。
- `x` 是 41，`assert!(x == 42)` 检查不通过。
- `panic!("Something went wrong")`（“出毛病了”）不看任何条件，直接 panic。
- `vec![0, 1]` 造出来的向量只有两个元素，用下标 2 去拿第 3 个，就越界了。注释里的建议是：改用 `a.get(2)`，它不 panic，而是返回一个 `Option<T>`：有就给 `Some(值)`，没有就给 `None`。

注意：代码里这个向量起的名字是 `_a`，注释里写的却是 `a`。想亲手试这一行，得把两边的名字统一。

## 错误处理：C++ 和 Rust 的对比

### 用异常处理错误：C++ 这么做的问题

先回顾一下前面那个比方：C++ 的异常像“在走廊里大喊一声”，任务单上却不写这件事可能办不成。下面的 C++ 代码演的就是这一幕。代码本身没有改动，只把注释译成了中文；读的时候对照代码后面的说明。

```cpp
// C++ 的错误处理——异常造成了藏起来的控制流
#include <fstream>
#include <stdexcept>

std::string read_config(const std::string& path) {
    std::ifstream file(path);
    if (!file.is_open()) {
        throw std::runtime_error("Cannot open: " + path);
    }
    std::string content;
    // 要是 getline 抛出了异常呢？文件会被好好地关上吗？
    // 靠 RAII 是会的，可别的资源呢？
    std::getline(file, content);
    return content;  // 要是调用的人没写 try/catch 呢？
}

int main() {
    // 错误：忘了用 try/catch 包起来！
    auto config = read_config("nonexistent.txt");
    // 异常悄悄地往上传，程序崩溃
    // 函数签名里没有任何地方提醒过我们
    return 0;
}
```

这段代码做了什么：

- `read_config` 是“读配置”的函数，收下文件的路径 `path`。它先试着打开这个文件（`std::ifstream file(path);`）。
- 打不开（`!file.is_open()`），就执行 `throw std::runtime_error("Cannot open: " + path);`：抛出一个异常，带着的文字是 `"Cannot open: "`（“打不开：”）后面接上路径。
- 打得开，就用 `std::getline(file, content);` 从文件里读出一行，放进 `content`，然后把它交回去。
- `main` 里去读一个并不存在的文件 `"nonexistent.txt"`，而且没有用 `try/catch` 包起来。异常一路往上抛，没有人接，程序崩溃。
- 最要紧的一点：函数签名 `std::string read_config(const std::string& path)` 里，返回的类型写的是 `std::string`。从签名上完全看不出“这个函数可能会抛异常”。注释里说的“函数签名里没有任何地方提醒过我们”，就是这个意思。

> **📖 名词解释**
> - **`#include <fstream>` 和 `#include <stdexcept>`**：C++ 的写法，把标准库里“读写文件”和“各种异常类”这两部分拿进来用。
> - **`std::string`**：C++ 里装文字的类型。
> - **`std::ifstream`**：C++ 标准库里用来读文件的工具。`std::ifstream file(path);` 是“打开路径为 `path` 的文件，准备读”。
> - **`std::getline(file, content)`**：从 `file` 里读出一行文字，放进 `content`。
> - **`try/catch`**：C++ 接住异常的写法。`try { ... }` 里是“试着执行”的代码，那里抛了异常，就跳到 `catch` 去处理。没写 `try/catch`，异常就没人接。
> - **RAII**：C++ 的一种思路：把“申请”和“释放”绑在对象的出生和销毁上。对象一消失，它管的东西就自动收拾好，比如自动把文件关上。
> - **函数签名（function signature）**：函数开头写明的“收进来的参数是什么类型、交出去的结果是什么类型”。
> - **`auto`**：让编译器自己推断出变量的类型。`auto config = ...` 就是“变量 `config` 的类型，和等号右边交回来的类型一样”。
> - **崩溃（crash）**：程序异常地停止运行，没能正常做完退出。

```mermaid
graph TD
    subgraph "C++ 错误处理的问题"
        CF["函数调用"]
        CR["抛出异常<br/>或者用返回码报错"]
        CIGNORE["[错误] 异常没人接住<br/>或者返回码被无视"]
        CCHECK["try/catch 或者检查返回码"]
        CERROR["藏起来的控制流<br/>抛异常这件事不写在签名里"]
        CERRNO["编译期<br/>不做强制检查"]
        
        CF --> CR
        CR --> CIGNORE
        CR --> CCHECK
        CCHECK --> CERROR
        CERROR --> CERRNO
        
        CPROBLEMS["[错误] 从类型上看不出会抛异常<br/>[错误] 藏起来的控制流<br/>[错误] 很容易忘写 try/catch<br/>[错误] 异常安全很难做到<br/>[错误] noexcept 要自己动手标注"]
    end
    
    subgraph "Rust 的 Result<T, E> 体系"
        RF["函数调用"]
        RR["Result<T, E><br/>Ok(value) | Err(error)"]
        RMUST["[正确] 必须处理<br/>无视它就编译报错"]
        RMATCH["模式匹配<br/>match、if let、?"]
        RDETAIL["详细的错误信息<br/>自定义的错误类型"]
        RSAFE["类型安全<br/>没有全局状态"]
        
        RF --> RR
        RR --> RMUST
        RMUST --> RMATCH
        RMATCH --> RDETAIL
        RDETAIL --> RSAFE
        
        RBENEFITS["[正确] 强制处理错误<br/>[正确] 类型安全的错误<br/>[正确] 详细的错误信息<br/>[正确] 能用 ? 把多步串起来用<br/>[正确] 零运行时开销"]
    end
    
    style CPROBLEMS fill:#ff6b6b,color:#000
    style RBENEFITS fill:#91e5a3,color:#000
    style CIGNORE fill:#ff6b6b,color:#000
    style RMUST fill:#91e5a3,color:#000
```

怎么读这张图：每个方框是一步或者一种情况，箭头是“接下来会怎样”。图分上下两组：上面一组讲 C++ 的问题，下面一组讲 Rust 的 `Result<T, E>`。红色的框是出问题的地方，绿色的框是做对了的地方。

上面一组说的是：调用一个函数，它要么抛出异常，要么用返回码报错。异常可能没人接住，返回码可能被无视；就算你写了 `try/catch` 或者检查了返回码，抛异常造成的跳转也不写在函数签名里，是藏起来的控制流；编译器也不会强制你检查。最后那个红框把问题列成五条：从类型上看不出会抛异常；控制流是藏起来的；很容易忘写 `try/catch`；异常安全很难做到；`noexcept` 得自己动手标注。

下面一组说的是：调用函数，拿到的是 `Result<T, E>`，要么是 `Ok(value)`，要么是 `Err(error)`。你必须处理，无视它会编译报错；处理的办法是模式匹配，也就是 `match`、`if let`、`?`；错误可以带着详细的信息，也可以用自定义的错误类型；它是类型安全的，没有全局状态。绿框把好处列成五条：强制处理错误；错误是类型安全的；错误信息详细；能用 `?` 把多步串起来用；零运行时开销。

> **📖 名词解释**
> - **编译期（compile time）**：程序还没跑、编译器在检查代码的那段时间，像做饭前看菜谱。运行时（runtime）是程序真正跑起来的时候，像真正开火炒菜。
> - **异常安全（exception safety）**：写 C++ 代码时，要保证“就算中途抛了异常，程序也还是对的”：该释放的内存释放了，该关的文件关上了，数据没改坏。这件事很难做到。
> - **全局状态（global state）**：放在公共地方、程序里哪段代码都能读写的变量。C 语言的 `errno` 就是一个。
> - **零运行时开销（zero runtime cost）**：程序跑起来不为这种写法多花时间。

### `Result<T, E>` 图解

下面是一段用 Rust 写的“读文件”例子，可以和前面那段 C++ 对照着看。不同的是，错误明明白白写在了返回类型里。

```rust
// Rust 的错误处理——面面俱到，而且是强制的
use std::fs::File;
use std::io::Read;

fn read_file_content(filename: &str) -> Result<String, std::io::Error> {
    let mut file = File::open(filename)?;  // ? 会自动把错误往上传
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)  // 成功的情况
}

fn main() {
    match read_file_content("example.txt") {
        Ok(content) => println!("File content: {}", content),
        Err(error) => println!("Failed to read file: {}", error),
        // 编译器逼我们把两种情况都处理好！
    }
}
```

- 函数签名 `fn read_file_content(filename: &str) -> Result<String, std::io::Error>` 告诉每一个调用的人：这个函数可能失败。成功时交回一段文字（文件的内容），失败时交回一个 `std::io::Error`（读写时出的错）。
- `file.read_to_string(&mut contents)?`：把文件里的内容全读进 `contents` 这段文字里。它也可能失败，所以后面也写着 `?`。
- 两步都没出错，才走到 `Ok(contents)`，把读到的内容交回去。
- `main` 里用 `match` 接住两种情况：读到了，打印 `File content: ...`（“文件内容：……”）；没读到，打印 `Failed to read file: ...`（“读取文件失败：……”，后面是错误）。

> **📖 名词解释**
> - **`File::open`**：标准库里打开文件的办法，在 `std::fs` 这一部分（`fs` 是“文件系统”，file system 的缩写）。它交回一个 `Result`：打开成功是 `Ok(文件)`，失败是 `Err(错误)`。
> - **I/O（输入/输出）**：读写文件、读写网络这类事。`std::io` 是标准库里管这些事的部分，`std::io::Error` 是它们出错时的错误类型。
> - **`use std::io::Read;`**：`read_to_string` 这个方法写在 `Read` 这张能力清单（trait）上。要用它，得先把 `Read` 拿进来。
> - **`&mut contents`**：把 `contents` 可写地借用出去，让读进来的文字有地方放。`&mut` 的意思是“借来用，并且可以改”。

```mermaid
graph TD
    subgraph "Result<T, E> 的流程"
        START["函数开始"]
        OP1["File::open()"]
        CHECK1{{"检查 Result"}}
        OP2["file.read_to_string()"]
        CHECK2{{"检查 Result"}}
        SUCCESS["Ok(contents)"]
        ERROR1["Err(io::Error)"]
        ERROR2["Err(io::Error)"]
        
        START --> OP1
        OP1 --> CHECK1
        CHECK1 -->|"Ok(file)"| OP2
        CHECK1 -->|"Err(e)"| ERROR1
        OP2 --> CHECK2
        CHECK2 -->|"Ok(())"| SUCCESS
        CHECK2 -->|"Err(e)"| ERROR2
        
        ERROR1 --> PROPAGATE["? 运算符<br/>把错误往上传"]
        ERROR2 --> PROPAGATE
        PROPAGATE --> CALLER["调用的人必须<br/>处理错误"]
    end
    
    subgraph "模式匹配的几种做法"
        MATCH["match result"]
        IFLET["if let Ok(val) = result"]
        UNWRAP["result.unwrap()<br/>[警告] 出错时会 panic"]
        EXPECT["result.expect(msg)<br/>[警告] 出错时带着一条消息 panic"]
        UNWRAP_OR["result.unwrap_or(default)<br/>[正确] 安全的备用值"]
        QUESTION["result?<br/>[正确] 提前返回"]
        
        MATCH --> SAFE1["[正确] 两种情况都处理"]
        IFLET --> SAFE2["[正确] 会处理出错的情况"]
        UNWRAP_OR --> SAFE3["[正确] 总会返回一个值"]
        QUESTION --> SAFE4["[正确] 把错误传给调用的人"]
        UNWRAP --> UNSAFE1["[错误] 可能 panic"]
        EXPECT --> UNSAFE2["[错误] 可能 panic"]
    end
    
    style SUCCESS fill:#91e5a3,color:#000
    style ERROR1 fill:#ffa07a,color:#000
    style ERROR2 fill:#ffa07a,color:#000
    style SAFE1 fill:#91e5a3,color:#000
    style SAFE2 fill:#91e5a3,color:#000
    style SAFE3 fill:#91e5a3,color:#000
    style SAFE4 fill:#91e5a3,color:#000
    style UNSAFE1 fill:#ff6b6b,color:#000
    style UNSAFE2 fill:#ff6b6b,color:#000
```

怎么读这张图：上面一组是一个返回 `Result` 的函数从头到尾的走法，下面一组是拿到一个 `Result` 以后，可以怎么处理。在这张图里，绿色是成功或者安全的做法，橙色是出错了，红色是可能 panic 的做法。

上面一组：函数开始，先做 `File::open()`，然后检查 `Result`。结果是 `Ok(file)`，就接着做 `file.read_to_string()`，再检查一次 `Result`：结果是 `Ok(())`，就成了（`Ok(contents)`）。不管在哪一步得到了 `Err(e)`，都会交出一个装着 `io::Error` 的 `Err`，由 `?` 运算符把错误往上传；调用的人必须处理这个错误。

下面一组列了六种处理办法，每种后面连着一个小框，写着这样做的结果：`match result`，两种情况都处理；`if let Ok(val) = result`，会处理出错的情况；`result.unwrap_or(default)`，总会返回一个值；`result?`，把错误传给调用的人；`result.unwrap()` 和 `result.expect(msg)`，都可能 panic。

> **📖 名词解释**
> - **`result.unwrap_or(default)`**：成功就取出里面的值；失败就用括号里的备用值 `default`，不会 panic。
> - **`result.expect(msg)`**：和 `unwrap()` 一样，失败就 panic；区别是 panic 时会多打印一条你事先写好的消息 `msg`。
> - **`result?`**：用在函数里的 `?`，意思是“成功就取出值接着做，失败就把错误传给调用的人”。下一节细讲。

# Rust 的错误处理

- Rust 用 ```enum Result<T, E>``` 这个枚举来处理可恢复的错误
    - 成功时，```Ok<T>``` 变体里装着结果；```Err<E>``` 里装的是错误

> **📖 名词解释**
> - **`u32`**：32 位无符号整数，也就是只能表示 0 和正数的整数类型（第 3 章讲过）。

```rust
fn main() {
    let x = "1234x".parse::<u32>();
    match x {
        Ok(x) => println!("Parsed number {x}"),
        Err(e) => println!("Parsing error {e:?}"),
    }
    let x  = "1234".parse::<u32>();
    // 和上面一样，只不过这次是有效的数字
    if let Ok(x) = &x {
        println!("Parsed number {x}")
    } else if let Err(e) = &x {
        println!("Error: {e:?}");
    }
}
```

这段程序打印两行：

- `Parsing error ...`（“解析错误”，后面是错误的详情）：`"1234x".parse::<u32>()` 失败了，`match` 走 `Err(e)` 那一支。
- `Parsed number 1234`（“解析出的数字是 1234”）：这一次 `"1234".parse::<u32>()` 成功了，`if let Ok(x) = &x` 对上了。要是失败，就会走到 `else if let Err(e) = &x`，打印 `Error: ...`（“错误：……”）。

`&x` 里的 `&` 表示借用：只是借来看一看，不把 `x` 拿走。`else if let` 是在 `if let` 没对上时，再试另一种情况。

# Rust 的错误处理

- try 运算符 ```?``` 是 ```match``` ```Ok``` / ```Err``` 这种写法的一个方便的简写
    - 注意：这个方法必须返回 ```Result<T, E>```，才能用 ```?```
    - ```Result<T, E>``` 里的类型是可以换的。在下面的例子中，我们返回的错误类型（```std::num::ParseIntError```）和 ```str::parse()``` 返回的是同一种

先打个比方。

> **💡 生活比喻**
> 你请班长帮你取一份材料，班长又把这件事托给了图书馆管理员。管理员发现材料不存在，就在回执上写明原因，交给班长。班长一看回执是“没办成”，不会假装办成了，也不会自己硬扛，而是把这张回执原样往上传，交到你手上。
>
> 对应到程序里：回执是 `Result`。“看一眼回执：办成了，就拿出材料接着做；没办成，就把回执原样往上传，自己到此为止”，这一整套动作写在代码里，就是后面跟着的那个 `?`。所以用了 `?` 的函数，自己也得交出回执，也就是返回 `Result`——不然这张回执没法再往上交。

> **📖 名词解释**
> - **try 运算符（try-operator，就是 `?`）**：写在一步可能失败的操作后面。结果成功，它就取出里面的值，让程序接着往下走；结果失败，它就让所在的函数立刻返回那个错误。
> - **`str::parse()`**：字符串类型 `str` 上的 `parse` 方法，也就是前面用的 `.parse()`。解析整数失败时，它交回的错误类型就是 `std::num::ParseIntError`。

```rust
fn double_string_number(s : &str) -> Result<u32, std::num::ParseIntError> {
   let x = s.parse::<u32>()?; // 出错的话，立刻返回
   Ok(x*2)
}
fn main() {
    let result = double_string_number("1234");
    println!("{result:?}");
    let result = double_string_number("1234x");
    println!("{result:?}");
}
```

- 函数签名里写着：成功时交出一个 `u32`（32 位无符号整数），失败时交出一个 `ParseIntError`。
- `let x = s.parse::<u32>()?;`：`s.parse::<u32>()` 交回一个 `Result`。`?` 看一眼：是 `Ok(值)`，就把值交给 `x`，接着往下走；是 `Err(e)`，函数就立刻返回 `Err(e)`，后面 `Ok(x*2)` 那一行根本不会执行。
- 不用 `?` 的话，就得写一个 `match`：`Ok` 那一支把值留着往下用，`Err` 那一支写上“返回这个错误”。`?` 把这套重复的代码缩成了一个符号。
- 这个函数能直接用 `?`，是因为它自己的错误类型（`ParseIntError`）和 `parse()` 交回来的错误类型一样。
- `main` 里打印的结果：第一次是 `Ok(2468)`（1234 的两倍）；第二次解析失败，打印的是一个 `Err(...)`，里面装着 `ParseIntError`。

# Rust 的错误处理

- 错误可以换成别的类型，也可以换成默认值（文档：https://doc.rust-lang.org/std/result/enum.Result.html#method.unwrap_or_default）

下面三段代码，用的还是同一件事：把文字解析成数字，再乘 2。不同的地方在于，解析出错时怎么办。

```rust
// 出错时，把错误的类型换成 ()
fn double_string_number(s : &str) -> Result<u32, ()> {
   let x = s.parse::<u32>().map_err(|_|())?; // 出错的话，立刻返回
   Ok(x*2)
}
```

第一段：`map_err(...)` 是“把错误换成另一种”。`|_|()` 是一个闭包（可以存起来、以后再调用的小函数），它不管传进来的错误是什么，一律交出 `()`。所以解析失败时，交回去的不再是 `ParseIntError`，而是 `()`，函数的返回类型也就变成了 `Result<u32, ()>`。

```rust
fn double_string_number(s : &str) -> Result<u32, ()> {
   let x = s.parse::<u32>().unwrap_or_default(); // 解析出错时，默认得到 0
   Ok(x*2)
}
```

第二段：`unwrap_or_default()` 的意思是“失败了，就用默认值”。`u32` 的默认值是 0，所以 `"1234x"` 解析失败时，`x` 就是 0，函数返回 `Ok(0)`。

```rust
fn double_optional_number(x : Option<u32>) -> Result<u32, ()> {
    // 在下面这句里，ok_or 把 Option<None> 转换成 Result<u32, ()>
    x.ok_or(()).map(|x|x*2) // .map() 只在 Ok(u32) 的时候才起作用
}
```

第三段换了一个函数：参数不再是文字，而是一个 `Option<u32>` 盒子。

- `ok_or(())` 把 `Option` 变成 `Result`：`Some(值)` 变成 `Ok(值)`；`None` 变成 `Err(())`，括号里写的 `()` 就是给 `Err` 准备的错误。
- `.map(|x|x*2)` 只在盒子是 `Ok` 的时候才起作用：把里面的值交给闭包 `|x|x*2`，乘 2 以后再装回 `Ok`。要是 `Err`，就原样不动。

# 练习：错误处理 {#exercise-error-handling}

🟡 **中级**

> **📖 名词解释**
> - **`Result<(), ()>`**：前面练习里用过的盒子：成功、失败两边都不带东西。
> - **`??`**：起点代码里留给你填的空。把 `??` 换成正确的返回类型，代码才完整。

- 写一个 ```log()``` 函数，它只有一个 `u32` 类型的参数。如果参数不是 42，就返回一个错误。它的 ```Result<>``` 里，成功和出错的类型都是 ```()```
- 调用 ```log()``` 函数：如果 ```log()``` 返回错误，就带着同样的 ```Result<>``` 类型退出；否则打印一条消息，说 log 被成功调用了

下面的代码是起点，两处 `??` 要你自己补上：

```rust
fn log(x: u32) -> ?? {

}

fn call_log(x: u32) -> ?? {
    // 调用 log(x)；如果它返回错误，就立刻退出
    println!("log was successfully called");
}

fn main() {
    call_log(42);
    call_log(43);
}
``` 

<details><summary>参考答案（点击展开）</summary>

```rust
fn log(x: u32) -> Result<(), ()> {
    if x == 42 {
        Ok(())
    } else {
        Err(())
    }
}

fn call_log(x: u32) -> Result<(), ()> {
    log(x)?;  // 如果 log() 返回错误，就立刻退出
    println!("log was successfully called with {x}");
    Ok(())
}

fn main() {
    let _ = call_log(42);  // 打印：log was successfully called with 42
    let _ = call_log(43);  // 返回 Err(())，什么都不打印
}
// 输出：
// log was successfully called with 42
```

- `log` 很简单：参数等于 42，返回 `Ok(())`；不然就返回 `Err(())`。
- `call_log` 里的 `log(x)?;` 就是这一节学的 `?`：`log(x)` 返回 `Ok(())`，就接着往下走，打印一行字，再返回 `Ok(())`；`log(x)` 返回 `Err(())`，`call_log` 就立刻退出，把同一个 `Err(())` 交出去，后面的打印不执行。所以 `call_log` 的返回类型也得是 `Result<(), ()>`。
- `main` 里调用两次：`call_log(42)` 打印 `log was successfully called with 42`（“log 被成功调用了，参数是 42”）；`call_log(43)` 什么都不打印，只是返回 `Err(())`。

</details>
