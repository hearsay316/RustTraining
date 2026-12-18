## 写给 C# 开发者的最佳实践 {#best-practices-for-c-developers}

> **你将学到什么：** 五个关键的思路转变（从垃圾回收转到所有权、从异常转到 `Result`、从继承转到组合），地道的项目组织方式，错误处理策略，测试的常用写法，还有 C# 开发者在 Rust 里最常犯的错误。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **最佳实践（best practices）**：大家试过很多回以后总结出来的“这样做最省心、最不容易出问题”的做法。它不是必须遵守的法律，但照着做能少走弯路。
> - **思路转变（mindset shift）**：脑子里的想法换个方向。
> - **地道（idiomatic）**：符合 Rust 程序员习惯的、大家公认的规范写法。好比说一门外语说得像本地人：语法没错，本地人却另有习惯的说法。

打个比方：换了新学校（Rust），老学校（C#）的一些习惯得对着一张“对照表”改一改，这一章就是那张表。里面的代码大多是片段，不是能直接运行的完整程序。

### 1. **思路转变**

- **从垃圾回收（GC）转向所有权**：想清楚数据归谁所有，以及它什么时候被释放
- **从异常转向 `Result`**：让错误处理写得明明白白，一眼看得见
- **从继承转向组合**：用 trait 把行为拼装起来
- **从 `null` 转向 `Option`**：让“没有值”这件事在类型系统里写得明明白白

开头说的“五个”转变，这里列出来的是四条。

先打个比方。

> **💡 生活比喻**
> 转学以后，规矩变了，想法也得跟着变，一共四样。
>
> 1. **东西归谁管。** 旧学校有清洁工，随手扔下的纸屑自有人打扫；新学校没有清洁工，每样东西都有主人，谁的东西谁负责还。
> 2. **结果怎么报。** 旧学校托人办事，办砸了对方只会大喊一声；新学校要求回来交一张单子，写明“办成了”，还是“没办成，原因是……”。
> 3. **本事从哪里来。** 旧学校认家谱，长辈会的事，晚辈“生下来”就会；新学校只看能力清单，你会哪些事，就领哪些清单。
> 4. **“没有”怎么表示。** 旧学校的储物柜可能空着，标签上却不写；新学校可能空着的柜子，标签上都写着“可能空”，用之前必须先看一眼。
>
> 对应到程序里：清洁工是垃圾回收（GC），东西有主人是所有权；大喊一声是异常，交单子是返回 `Result`；家谱是继承，能力清单是 trait，靠清单拼出本领就是组合；写着“可能空”的标签是 `Option`。

> **📖 名词解释**
> - **垃圾回收（Garbage Collection，GC）**：C# 里自动打扫内存的“清洁工”，所以你不用操心内存什么时候还。
> - **所有权（ownership）**：第 7 章讲过。每个值都有唯一的主人；主人一走，值就被释放。
> - **异常（exception）**：C# 报错的一种办法：出错的地方把错误“抛”出去，交给外面的某处去接。函数会抛什么异常，从它的声明上看不出来。
> - **`Result`**：装着“成功（`Ok`）或者失败（`Err`）”的盒子。把它写在返回类型上，“可能失败”就人人看得见。
> - **继承和组合**：第 10 章讲过。继承靠“父类传给子类”获得本领，Rust 没有这一套；组合是给类型实现 trait（能力清单），把本领一份一份拼上去。
> - **`null` 和 `Option`**：`null` 是 C# 里“这里没有东西”的特殊值；`Option` 是 Rust 的盒子，有就是 `Some(值)`，没有就是 `None`，类型上写得明明白白。
> - **类型系统（type system）**：一门语言里关于“有哪些类型、它们怎么相处”的全部规矩，由编译器来执行。

### 2. **代码的组织方式**

先打个比方。

> **💡 生活比喻**
> 收拾书包：课本放一格，作业放一格，每格贴上标签。换了新书包，格子里的东西换了样子，分格的办法不用变。
>
> 对应到程序里：书包是项目，格子是文件夹。旧书包是 C# 的解决方案，新书包是 Rust 项目。

下面这张图是一个 Rust 项目的文件夹结构，照着 C# 的解决方案来分格。读图的方法：`src/` 是最上面的一层；下面每一行是它里面的一个文件或者文件夹；`├──` 和 `└──` 是画树用的“树枝”，`│` 是接着上一行的竖线。

```rust
// 照着 C# 解决方案的样子来组织项目
src/
├── main.rs          // 相当于 Program.cs
├── lib.rs           // 库的入口
├── models/          // 相当于 C# 里的 Models/ 文件夹
│   ├── mod.rs
│   ├── user.rs
│   └── product.rs
├── services/        // 相当于 Services/ 文件夹
│   ├── mod.rs
│   ├── user_service.rs
│   └── product_service.rs
├── controllers/     // 相当于 Controllers/（网站程序用）
├── repositories/    // 相当于 Repositories/
└── utils/          // 相当于 Utilities/
```

> **📖 名词解释**
> - **解决方案（solution）**：C# 里装着一个或者几个项目的大盒子（第 8 章讲过）。
> - **入口（entry point）**：程序或者库“从哪里开始”的那个文件。`main.rs` 相当于 C# 的 `Program.cs`；`lib.rs` 是库的入口。
> - **`mod.rs`**：第 8 章讲过。文件夹里的“目录卡”，写着这个文件夹里有哪些小模块（module，装着一组相关代码的小盒子）。所以每个文件夹里都多了一个 `mod.rs`。
> - **五个 C# 文件夹**：`Models/` 放“数据长什么样”；`Services/` 放业务逻辑（business logic，这摊事自己的规矩和流程）；`Controllers/` 接待网页发来的请求，网站程序里才有；`Repositories/` 负责把数据存进数据库、再取出来；`Utilities/` 放零碎的通用小工具。Rust 这边的文件夹名字和分工都照着来。

### 3. **错误处理策略**

策略是：给整个应用程序定一个通用的错误类型，再配一个通用的 `Result` 类型，全程序都用这两个。

先打个比方。

> **💡 生活比喻**
> 一家公司报告“事情没办成”时，全公司都用同一种表格：只有固定的几种勾选项，每一项后面留一栏写具体原因。收到的人看勾的是哪一项，就知道该找谁。
>
> 对应到程序里：表格是错误类型 `AppError`，勾选项是它的四种情况，写原因的那一栏是 `{0}` 和 `{message}`。

```rust
// 给你的应用程序定一个通用的 Result 类型
pub type AppResult<T> = Result<T, AppError>;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),
    
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),
    
    #[error("Validation error: {message}")]
    Validation { message: String },
    
    #[error("Business logic error: {message}")]
    Business { message: String },
}

// 在整个应用程序里都这样用
pub async fn create_user(data: CreateUserRequest) -> AppResult<User> {
    validate_user_data(&data)?;  // 返回的是 AppError::Validation
    let user = repository.create_user(data).await?;  // 返回的是 AppError::Database
    Ok(user)
}
```

- `pub type AppResult<T> = Result<T, AppError>;` 是一个**类型别名**（type alias）：给 `Result<T, AppError>` 起了个短名字，意思是“成功时带着一个 `T`，失败时带着一张 `AppError` 出错单”。
- `#[derive(Error, Debug)]`、`#[error("……")]` 和 `#[from]` 都来自 `thiserror`，一个专门帮人定义错误类型的 crate（包），第 9.1 节讲过。`#[error("……")]` 里的文字规定这种错误显示出来是什么样子，四句英文的意思是：“数据库错误：{0}”“HTTP 错误：{0}”“校验错误：{message}”“业务逻辑错误：{message}”。
- `AppError` 有四个变体（variant，枚举里的一种情况）：`Database(#[from] sqlx::Error)` 是数据库出错，`Http(#[from] reqwest::Error)` 是 HTTP 出错，`Validation { message: String }` 是数据校验不合格，`Business { message: String }` 是违反了业务逻辑。`sqlx` 是操作数据库的工具包，`reqwest` 是 HTTP 客户端，相当于 C# 的 `HttpClient`（第 8.1 节讲过）；`#[from]` 让它们报的错自动换成这边的出错单。
- 下半段是用法。`create_user` 是异步函数（第 13 章讲过），返回 `AppResult<User>`。`validate_user_data(&data)?` 先检查数据，不合格就交回 `AppError::Validation`；`repository.create_user(data).await?` 把用户存进数据库，失败了交回 `AppError::Database`；都顺利就 `Ok(user)`。`?` 的意思是“出了错就把错误交回上一级”（第 9 章讲过）。

> **📖 名词解释**
> - **校验（validation）**：检查交来的数据合不合要求。
> - **业务逻辑（business logic）**：程序真正管的那摊事自己的规矩和流程。

### 4. **测试的常用写法**

先打个比方。

> **💡 生活比喻**
> 老师出题分三步：写好题目条件，让学生做题，拿标准答案来对。想考得更全，就用同一道题换几组数字各做一遍。
>
> 对应到程序里：题目条件是输入，做题是调用被检查的函数，对答案是断言；换几组数字各做一遍，是参数化测试。

下面这段代码把三种测试写在一起，套路照着 C# 的单元测试（unit test，单独检查一小块代码的测试，第 14.1 节讲过）来。

```rust
// 照着 C# 单元测试的样子来组织测试
#[cfg(test)]
mod tests {
    use super::*;
    use rstest::*;  // 用来写参数化测试，就像 C# 的 [Theory]
    
    #[test]
    fn test_basic_functionality() {
        // 第 1 步：准备（Arrange）
        let input = "test data";
        
        // 第 2 步：执行（Act）
        let result = process_data(input);
        
        // 第 3 步：断言（Assert）
        assert_eq!(result, "expected output");
    }
    
    #[rstest]
    #[case(1, 2, 3)]
    #[case(5, 5, 10)]
    #[case(0, 0, 0)]
    fn test_addition(#[case] a: i32, #[case] b: i32, #[case] expected: i32) {
        assert_eq!(add(a, b), expected);
    }
    
    #[tokio::test]  // 用于异步测试
    async fn test_async_functionality() {
        let result = async_function().await;
        assert!(result.is_ok());
    }
}
```

- 测试都写在 `tests` 模块里。外面的 `#[cfg(test)]` 表示这个模块只在跑测试时才编译；`use super::*;` 把上一层（父模块）里的东西全拿进来。
- **普通测试。** `#[test]` 把 `test_basic_functionality` 标成一个测试，里面是三步：准备（Arrange），摆好输入 `input`；执行（Act），调用 `process_data(input)`；断言（Assert），写一句“结果必须等于期望的输出”，不成立测试就失败。这里用的是 `assert_eq!(result, "expected output")`。
- **参数化测试（parameterized test）。** `rstest` 是一个 crate（包），注释说它相当于 C# 的 `[Theory]`。`#[rstest]` 下面的三行 `#[case(...)]` 是三组数据，测试自动跑三遍，每遍检查 `add(a, b)` 是不是等于 `expected`。
- **异步测试。** `#[tokio::test]` 的意思是：这是一个 `async` 函数写的测试，tokio（Rust 的异步运行时）先替它做好准备，`.await` 才能用。`assert!(result.is_ok())` 检查结果是不是 `Ok`。

> **📖 名词解释**
> - **准备—执行—断言（Arrange–Act–Assert）**：写测试的三步套路：摆好输入，调用被检查的代码，检查结果。

### 5. **要避开的常见错误**

下面是四个片段，每个先给错误做法，再给正确做法：注释里标着 `[错误]` 的是错误做法，标着 `[正确]` 的是正确做法。

```rust
// [错误] 别想着实现继承
// 不要这样写：
// struct Manager : Employee  // Rust 里没有这种写法

// [正确] 用 trait 做组合
trait Employee {
    fn get_salary(&self) -> u32;
}

trait Manager: Employee {
    fn get_team_size(&self) -> usize;
}

// [错误] 别到处用 unwrap()（这就像对异常置之不理）
let value = might_fail().unwrap();  // 可能会 panic！

// [正确] 好好处理错误
let value = match might_fail() {
    Ok(v) => v,
    Err(e) => {
        log::error!("Operation failed: {}", e);
        return Err(e.into());
    }
};

// [错误] 别什么都 clone 一份（就像没必要地复制对象）
let data = expensive_data.clone();  // 很费工夫！

// [正确] 能借用就借用
let data = &expensive_data;  // 只是一个引用

// [错误] 别到处用 RefCell（就像把什么都变成可改的）
struct Data {
    value: RefCell<i32>,  // 内部可变性——要少用
}

// [正确] 优先用自己拥有的数据，或者借来的数据
struct Data {
    value: i32,  // 简单又清楚
}
```

**一、别想着实现继承。** 开头三行全是注释：`struct Manager : Employee` 是照 C# 的写法顺手写出来的，Rust 里没有这种写法。正确的做法是用 trait 做组合。`trait Employee` 这张清单只要求会报工资 `get_salary()`。`trait Manager: Employee` 读作“`Manager` 清单是加在 `Employee` 清单之上的要求”：想领它，得先做到 `Employee` 清单上的事，再多会一件报团队人数 `get_team_size()`。这和 C# 里一个接口继承另一个接口是一个思路。

**二、别到处用 `unwrap()`。** 注释说这就像对异常置之不理。`might_fail()` 返回一个 `Result`，`.unwrap()` 不看成败直接往外拿值，碰上失败程序就恐慌（panic，报错并马上停下）——好比拆快递不看单子就往外拿，没送到时当场愣住。正确做法是分情况写：`Ok(v) => v` 是“成功就把值 `v` 取出来接着用”；`Err(e) => { ... }` 是“失败就这么办”——用 `log::error!` 记一条错误日志（`"Operation failed: {}"` 意思是“操作失败：{}”），再 `return Err(e.into())` 带着错误返回，交给上一级。`.into()` 是把错误换成另一种类型（第 11 章讲过）。

**三、别什么都复制一份。** `expensive_data.clone()` 把数据整个复制一份，数据大时很费工夫。能借用时写 `&expensive_data` 就行：它只是一个引用（reference），借来看看，不复制。

**四、别到处用 `RefCell`。** `RefCell<i32>` 带来内部可变性（interior mutability）：别人只是“借来看一看”，你却能改里面的内容。它要等程序运行到那一步才检查借用规矩，所以要少用（第 7.3 节讲过）。能不用就不用：直接写 `value: i32`，简单又清楚。

这份指南帮 C# 开发者全面弄懂一件事：他们会的东西怎样搬到 Rust 里。它既指出两门语言相似的地方，也指出做法上的根本差别。关键是要明白：Rust 的那些限制（比如所有权）是特意设计出来的，为的是防住 C# 里可能出现的整类整类的 bug；代价是一开始会觉得有点复杂。

---

### 6. **别滥用 `clone()`** 🟡

C# 开发者会下意识地复制数据，因为开销有 GC 兜着。在 Rust 里，每一次 `.clone()` 都是一次明明白白的分配（allocation，向内存要一块地方放新数据）。其中大多数都可以用借用来消除。

先打个比方。

> **💡 生活比喻**
> 同学想看你的笔记，把笔记本借给他看就行，不必跑去复印店整本复印。只有几种情况值得复印：他要把笔记带回家自己留着用；你要留一份底稿，原笔记以后怎么改都不影响它；或者你只想先赶紧做出个大概，以后再收拾。至于全家共用的那本工具书，多一个人用只要在登记牌上添个名字，用不着再买一本。
>
> 对应到程序里：复印是 `.clone()`，借给他看是借用。“带回家自己留着用”是把数据移交给线程，“留底稿”是做缓存，“先做出个大概”是做原型，登记牌上添名字是 `Arc::clone`。

```rust
// [错误] C# 的习惯：把字符串复制一份再传给别人
fn greet(name: String) {
    println!("Hello, {name}");
}

let user_name = String::from("Alice");
greet(user_name.clone());  // 多余的一次分配
greet(user_name.clone());  // 又来一次

// [正确] 改成借用——零分配
fn greet(name: &str) {
    println!("Hello, {name}");
}

let user_name = String::from("Alice");
greet(&user_name);  // 借用
greet(&user_name);  // 再借用一次——没有开销
```

两段代码打印的都是 `"Hello, {name}"`（“你好，{name}”）。`[错误]` 那一段的 `greet` 要一个 `String`，为了把 `user_name` 留着继续用，每次调用都得 `user_name.clone()` 复制一份。`[正确]` 那一段的 `greet` 只要一个借来的 `&str`，`greet(&user_name)` 把它借出去就行，所以注释说是“零分配”（一块新地方也不要）。

**什么时候 clone 是合适的：**
- 要把数据移交给线程，或者移交给 `'static` 闭包时（`Arc::clone` 很便宜——它只是把计数器加 1）
- 做缓存时：你确实需要一份独立的副本
- 做原型时：先让程序跑起来，以后再去掉 clone

**决策检查清单：**
1. 能改成传 `&T` 或者 `&str` 吗？→ 那就这么做
2. 被调用的一方需要所有权吗？→ 那就按移动交出去，别 clone
3. 这份数据要在几个线程之间共享吗？→ 用 `Arc<T>`（clone 只是把引用计数加 1）
4. 以上都不是？→ 那 `clone()` 就是合理的

> **📖 名词解释**
> - **`'static` 闭包**：带着 `'static` 标记的闭包。`'static` 是最长的生命周期：程序运行多久，它就有效多久（第 7.2 节讲过）。新开的线程可能比创建它的函数活得还久，所以交给它的数据不能是那个函数里借来的。
> - **引用计数（reference count）和 `Arc::clone`**：第 13 章讲过。`Arc` 是几个人共用一件东西，上面记着“现在有几人在用”，这块记人数的牌子就是引用计数。`Arc::clone` 只是在牌子上加 1，不复制东西本身。
> - **缓存（cache）**：把结果存一份，下次直接用，省得再算、再取。
> - **原型（prototype）**：为了快点看效果而写的试验版代码，之后会重写。

---

### 7. **别在正式项目的代码里用 `unwrap()`** 🟡

对异常置之不理的 C# 开发者，写 Rust 时会到处写 `.unwrap()`。这两样一样危险。

先打个比方。

> **💡 生活比喻**
> 你托人买票，票可能卖完。`.unwrap()` 是嘴上说“肯定买得到”，买不到就当场愣住。`?` 是买不到就把“没买到”原样带回来，让托他办事的人拿主意。`expect("……")` 也是买不到就愣住，但会喊一句你事先写好的话。`unwrap_or(备用票)` 是买不到就改用手边备着的票；`unwrap_or_else(...)` 也改用备用票，不过这张票做起来很费工夫，所以只在真的买不到时才去做。
>
> 对应到程序里：买票是可能失败的操作，“没买到”是 `Err`，当场愣住是 panic，手边备着的票是备用值。

```rust
// [错误] “我以后再修”的陷阱
let config = std::fs::read_to_string("config.toml").unwrap();
let port: u16 = config_value.parse().unwrap();
let conn = db_pool.get().await.unwrap();

// [正确] 在应用程序代码里，用 ? 把错误传给上一级
let config = std::fs::read_to_string("config.toml")?;
let port: u16 = config_value.parse()?;
let conn = db_pool.get().await?;

// [正确] 只有在“失败就一定是 bug”的时候，才用 expect()
let home = std::env::var("HOME")
    .expect("HOME environment variable must be set");  // 写明了不变量
```

`[错误]` 那三行是“我以后再修”的陷阱：读配置文件、把文字解析成端口号、从连接池（事先准备好的一批数据库连接，第 13 章讲过）里取连接，三件事都可能失败，却都用 `.unwrap()` 一把抓。

`[正确]` 的第一组改用 `?`，把错误交给调用的人。第二组用 `expect(...)`：失败时程序照样停下，但会喊出括号里你写的那句话，这里是“必须设置 `HOME` 这个环境变量”（环境变量是操作系统替程序带着的一张设置便签）。注释说它“写明了不变量”：把“这条规矩一定成立，不成立就是程序写错了”写在了代码里。只有这种“失败就一定是 bug”的情况，才这样用。

**经验法则：**

| 方法 | 什么时候用 |
|--------|------------|
| `?` | 应用程序或者库的代码——把错误交给调用的人 |
| `expect("reason")` | 启动时做的断言，以及*必须*成立的不变量 |
| `unwrap()` | 只在测试里用，或者已经用 `is_some()`/`is_ok()` 检查过之后 |
| `unwrap_or(default)` | 你有一个合理的备用值时 |
| `unwrap_or_else(|| ...)` | 备用值算起来很费工夫时 |

> **📖 名词解释**
> - **正式项目的代码（production code）**：真正交给用户用的那版程序，不是练手用的。
> - **经验法则（rule of thumb）**：大多数时候都适用、照着走一般不会错的做法。
> - **断言（assertion）**：写一句“这件事必须成立”，不成立程序就报错停下。
> - **不变量（invariant）**：一段代码要正常工作，必须一直成立的条件。
> - **备用值（fallback）**：想要的东西拿不到时，顶上去用的那个值。
> - **`is_some()` 和 `is_ok()`**：先看一眼盒子的方法，问里面是不是有东西、是不是 `Ok`。

---

### 8. **和借用检查器较劲，以及怎样停手** 🟡

每个 C# 开发者都会经历一个阶段：自己觉得没问题的代码，借用检查器却非要报错。解决办法通常是改一改代码的结构，而不是找个窍门绕过去。

先打个比方。

> **💡 生活比喻**
> 你正沿着书架一格一格地找书，手里记着“看到第三格了”。这时有人往书架上塞新书，装不下，干脆把整排书搬去更大的书架。你记的“第三格”就作废了。所以图书管理员定了规矩：有人在看着，谁也不许动书架。想添书？先记在便签上，等人家看完了再一起放上去。
>
> 对应到程序里：找书是 `for item in &items`，只读地借用 `items`；塞书是 `items.push(...)`；便签是 `extras`；盯着规矩的图书管理员是借用检查器。

```rust
// [错误] 一边遍历，一边修改（C# 里 foreach 循环里改集合的写法）
let mut items = vec![1, 2, 3, 4, 5];
for item in &items {
    if *item > 3 {
        items.push(*item * 2);  // 错误：不能把 items 当成可变的来借用
    }
}

// [正确] 先收集，再修改
let extras: Vec<i32> = items.iter()
    .filter(|&&x| x > 3)
    .map(|&x| x * 2)
    .collect();
items.extend(extras);
```

`[错误]` 那一段在只读借用 `items` 的同时想往里 `push`，借用检查器不答应。`[正确]` 那一段先把要添的数字收集到 `extras` 里：`.filter(...)` 只留下大于 3 的，`.map(...)` 把每一个乘 2，`.collect()` 装进 `extras`；遍历结束，`items.extend(extras)` 再一起添到后面。

第二种常见的较劲和返回值有关：

```rust
// [错误] 返回一个指向局部变量的引用（C# 靠 GC，返回引用可以很随意）
fn get_greeting() -> &str {
    let s = String::from("hello");
    &s  // 错误：函数结束时，s 已经被丢弃
}

// [正确] 返回归自己所有的数据
fn get_greeting() -> String {
    String::from("hello")  // 归调用者所有
}
```

`[错误]` 那一段返回了指向局部变量 `s` 的引用 `&s`，可函数一结束 `s` 就被丢弃（drop）了。这样的引用叫悬垂引用，编译器直接拦下。`[正确]` 那一段直接交出一个 `String`，归调用者所有。注释括号里说的是 C#：那里有 GC 打扫，返回引用可以很随意。

**能化解借用检查器冲突的常见写法：**

| C# 的习惯 | Rust 的解决办法 |
|----------|--------------|
| 在结构体里存引用 | 用归自己所有的数据，或者加上生命周期参数 |
| 随意修改共享的状态 | 用 `Arc<Mutex<T>>`，或者重新安排代码，避免共享 |
| 返回指向局部变量的引用 | 返回归自己所有的值 |
| 一边遍历集合，一边修改 | 先把要改的收集起来，再一起应用 |
| 同时有好几个可变引用 | 把结构体拆成互相独立的几部分 |

五行说的都是“换个写法，别硬顶”。第一行：结构体里存着借来的引用，就得加上生命周期参数（第 7.2 节讲过），说清楚能借多久。第二行的 `Arc<Mutex<T>>` 第 13 章讲过：`Arc` 让几个人共用，`Mutex` 保证同一时刻只有一个人在改。最后一行：同一时刻只能有一个人可写借用，把结构体里互不相干的几块数据拆成几个独立的结构体，就能各借各的。

> **📖 名词解释**
> - **借用检查器（borrow checker）**：编译器里专门盯着“借东西的规矩”的那位检查员。第 7 章讲过规矩：同一时刻，要么大家都只是读，要么只有一个人在写。
> - **生命周期参数（lifetime parameter）**：写在类型里的标记（比如 `'a`），说明“这个借用能维持多久”。
> - **悬垂引用（dangling reference）**：引用还在，它指着的东西已经没了。
> - **归自己所有的数据（owned data）**：自己当主人的数据，想用多久就用多久，用完由自己负责还。

---

### 9. **把赋值金字塔压平** 🟢

C# 开发者会写出一串套在一起的 `if (x != null) { if (x.Value > 0) { ... } }`。Rust 的 `match`、`if let` 和 `?` 能把这种一层套一层的检查压平。

先打个比方。

> **💡 生活比喻**
> 礼物盒里还套着小盒子：要拿到最里面的礼物，得一层层打开，每多套一层，手就得多伸进去一层。条件一层套一层的代码也是这样，`if` 里再写 `if`，一层比一层往右缩，看上去像一座横过来的金字塔。压平它的办法，是把“一层层打开”改写成一张从上往下排的清单：一步一行，哪一步不满足，就在那一步停下。
>
> 对应到程序里：一层层套着的盒子，是 `match` 里套着 `if`、`if` 里又套着 `match`；从上往下排的清单，是用组合器接起来的一条链。

```rust
// [错误] 从 C# 带过来的、层层嵌套的空值检查写法
fn process(input: Option<String>) -> Option<usize> {
    match input {
        Some(s) => {
            if !s.is_empty() {
                match s.parse::<usize>() {
                    Ok(n) => {
                        if n > 0 {
                            Some(n * 2)
                        } else {
                            None
                        }
                    }
                    Err(_) => None,
                }
            } else {
                None
            }
        }
        None => None,
    }
}

// [正确] 用组合器压平
fn process(input: Option<String>) -> Option<usize> {
    input
        .filter(|s| !s.is_empty())
        .and_then(|s| s.parse::<usize>().ok())
        .filter(|&n| n > 0)
        .map(|n| n * 2)
}
```

`[错误]` 那一段是从 C# 带过来的层层检查空值的习惯。它要做的事其实是四步：有输入；输入不是空串；输入能变成一个 `usize`（一种只能表示 0 和正数的整数类型）；这个数大于 0。四步都过了，就把这个数乘 2，装在 `Some` 里交回去；任何一步没过，都交回 `None`。

`[正确]` 那一段用组合器把这四步写成一条链，一步一行：`.filter(|s| !s.is_empty())` 留下不是空串的；`.and_then(|s| s.parse::<usize>().ok())` 试着把文字变成整数，变不成就是 `None`（`.ok()` 把“成功或者失败”的 `Result` 变成“有或者没有”的 `Option`）；`.filter(|&n| n > 0)` 留下大于 0 的；`.map(|n| n * 2)` 把它乘 2。哪一步让盒子变成了 `None`，后面每一步都会把 `None` 原样往下传，所以用不着再一层层地写 `else`。

**每个 C# 开发者都该认识的关键组合器：**

| 组合器 | 它做什么 | C# 里的对应写法 |
|-----------|-------------|---------------|
| `map` | 转换盒子里的值 | `Select` / 空条件运算符 `?.` |
| `and_then` | 把会返回 `Option` 或者 `Result` 的操作串起来 | `SelectMany` / `?.Method()` |
| `filter` | 判断条件通过了才保留值 | `Where` |
| `unwrap_or` | 提供默认值 | `?? defaultValue` |
| `ok()` | 把 `Result` 转成 `Option`（丢掉错误） | — |
| `transpose` | 把 `Option<Result>` 翻转成 `Result<Option>` | — |

最后两个组合器是新面孔：`.ok()` 把 `Ok(5)` 变成 `Some(5)`，把 `Err` 变成 `None`；`.transpose()` 把里外两层调个个儿，`Some(Ok(5))` 变成 `Ok(Some(5))`，`Some(Err(...))` 变成 `Err(...)`，`None` 变成 `Ok(None)`。C# 那一栏里，`Select`、`Where`、`SelectMany` 是 LINQ（C# 自带的一套处理数据的办法）里的方法；`?.` 是空条件运算符，前面是 null 就不再往下取；`??` 读作“左边是 null 就用右边”；“—”表示 C# 里没有直接对应的写法。

> **📖 名词解释**
> - **赋值金字塔（assignment pyramid）**：算一个结果时条件一层套一层，代码一步一步往右缩，形状像一座金字塔。
> - **组合器（combinator）**：`Option`（以及 `Result`）盒子上的一套小工具，像积木，能一个接一个地接起来用（第 6.1 节讲过）。
> - **`match` 和 `if let`**：第 6 章讲过。`match` 把盒子打开、分情况处理；`if let` 是它的简写，只写“有东西”这一个分支。
> - **判断条件（predicate）**：回答“是”或者“否”的条件，`filter` 靠它决定一个值留不留。
