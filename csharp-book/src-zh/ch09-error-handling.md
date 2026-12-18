## 异常和 `Result<T, E>` {#exceptions-vs-resultt-e}

> **你将学到什么：** 为什么 Rust 用 `Result<T, E>` 和 `Option<T>` 取代了异常；用来简洁地传递错误的 `?` 运算符；还有明明白白的错误处理，是怎样消灭“藏起来的控制流”的——正是它让 C# 的 `try`/`catch` 代码很头疼。
>
> **难度：** 🟡 中级
>
> **另请参阅：** [整个 crate 通用的错误类型](ch09-1-crate-level-error-types-and-result-alias.md)，讲的是正式项目（production）里配合 `thiserror` 和 `anyhow` 处理错误的写法；还有[必备的 crate](ch15-1-essential-crates-for-c-developers.md)，讲的是错误处理这方面的 crate 生态。

先打个比方。

> **💡 生活比喻**
> 你请一位同事去档案室，帮你取一份文件。
> C# 的异常像火警警报。同事到了档案室，发现文件不见了。他不走回来向你报告，而是就近拉响警报。警报一响，他手上的活全撂下，一层一层往外传，一直传到最近的一间准备好接警报的办公室，才有人来处理。别的办公室都在照常干活，谁也没想到会响警报。要是没有一间办公室准备接警报，整个办公区就得停摆。
> Rust 的 `Result` 像一只回执盒。同事不管办成没办成，都走回来把盒子交到你手上。盒盖上印着“办成了”，里面装着文件；或者印着“没办成”，里面装着一张写着原因的纸条。盒盖就印在那儿，你不看一眼，就没法接着办。
>
> 对应到程序里：同事是函数；拉警报是 `throw`（抛出异常）；警报一层一层往外传，叫栈展开；准备接警报的办公室是 `try`/`catch`；没人接警报，就是程序崩溃；回执盒是 `Result<T, E>`，“办成了”是 `Ok`，“没办成”是 `Err`。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **异常（exception）和 `throw`（抛出）**：C# 报错的一种办法。出错的地方不照常返回，而是用 `throw` 把错误“抛”出去，交给外面的某处去接。
> - **`try`/`catch`**：C# 里“接住异常”的写法。`try` 后面的花括号里放可能出错的代码；`catch` 后面的花括号里放“接住以后怎么办”。
> - **栈展开（stack unwinding）**：异常抛出以后，程序沿着调用链一层一层退出正在执行的函数，直到找到愿意接住它的 `catch`。调用链是“谁叫了谁”的那条线。
> - **控制流（control flow）**：程序按什么顺序往下走。藏起来的控制流，是说程序的走向会在你看不见的地方突然改变，比如函数中途抛出异常跳走。
> - **`Result<T, E>` 和 `Option<T>`**：第 6.1 节讲过的两种盒子。`Result` 装着“成功（`Ok`）或者失败（`Err`）”；`Option` 装着“有（`Some`）或者没有（`None`）”。
> - **`?` 运算符**：写在一个可能出错的表达式后面。结果是 `Ok`，就取出里面的值接着往下走；结果是 `Err`，就立刻结束当前函数，把错误交还给调用它的人。
> - **传递错误（propagate）**：出了错不在这里处理，把错误交回给上一级，由上一级决定怎么办。
> - **`thiserror` 和 `anyhow`**：两个 crate，专门帮 Rust 程序处理错误。这一章的练习会用到 `thiserror`。

### C# 靠异常处理错误

先看 C#。这段代码是一个 `UserService` 类（“用户服务”），里面有两个方法：一个按编号取用户，一个取用户的邮箱。

```csharp
// C# —— 靠异常处理错误
public class UserService
{
    public User GetUser(int userId)
    {
        if (userId <= 0)
        {
            throw new ArgumentException("User ID must be positive");
        }
        
        var user = database.FindUser(userId);
        if (user == null)
        {
            throw new UserNotFoundException($"User {userId} not found");
        }
        
        return user;
    }
    
    public async Task<string> GetUserEmailAsync(int userId)
    {
        try
        {
            var user = GetUser(userId);
            return user.Email ?? throw new InvalidOperationException("User has no email");
        }
        catch (UserNotFoundException ex)
        {
            logger.Warning("User not found: {UserId}", userId);
            return "noreply@company.com";
        }
        catch (Exception ex)
        {
            logger.Error(ex, "Unexpected error getting user email");
            throw; // 重新抛出去
        }
    }
}
```

这段代码分两部分看。

**第一部分是 `GetUser`**，意思是“取用户”。它收下一个用户编号 `userId`，按顺序做三件事：

1. 编号小于或者等于 0，就不往下查了，直接抛出异常：`throw new ArgumentException("User ID must be positive")`。`ArgumentException` 的意思是“传进来的参数不合法”，后面跟着的那句话是“用户编号必须是正数”。
2. 编号合格，就到 `database`（数据库）里去找：`database.FindUser(userId)`。找到的要是 null，就抛出 `UserNotFoundException`（“找不到用户”异常）。`$"User {userId} not found"` 里的 `{userId}` 会被换成真正的编号，比如“User 42 not found”，就是“找不到 42 号用户”。
3. 找到了，就把这个用户交回去：`return user;`。

**第二部分是 `GetUserEmailAsync`**，意思是“取用户的邮箱”。它用的是 `try`/`catch`：

- `try` 后面的花括号里放可能出错的活。先调用 `GetUser(userId)` 取到用户，再写 `user.Email ?? throw new InvalidOperationException("User has no email")`。`??` 读作“左边不是 null 就用左边，是 null 就用右边”。所以这一行是说：用户有邮箱，就把邮箱交回去；邮箱是 null，就抛出 `InvalidOperationException`，意思是“这个东西现在的状态不允许做这件事”，跟着的一句话是“用户没有邮箱”。
- 第一个 `catch (UserNotFoundException ex)` 只接“找不到用户”这一种异常，`ex` 就是接住的那个异常。它用 `logger.Warning(...)` 记一条警告，里面的 `{UserId}` 会被换成编号；然后交回一个默认的邮箱地址 `"noreply@company.com"`。
- 第二个 `catch (Exception ex)` 接其余所有的异常（`Exception` 是所有异常类型的“总上级”）。它用 `logger.Error(...)` 记一条错误，然后只写了一句 `throw;`。行尾的注释说这是“重新抛出”：把接住的异常原样再抛出去，交给更外层的人处理。

要紧的地方来了。看 `public User GetUser(int userId)` 这一行函数签名，你只会知道它交回一个 `User`：看不出它可能出错，更看不出它会抛出哪几种异常。它会不会中途跳走，只有把方法里的代码从头读一遍才知道。这就是“藏起来的控制流”。

> **📖 名词解释**
> - **函数签名（function signature）**：函数开头写明“收哪些参数、交回什么类型”的那一部分。
> - **`async`、`await`、`Task`**：C# 里处理“要等一会儿才有结果的事”的写法。`Task<string>` 的意思是“将来会交回一段文字的一件事”；`await` 的意思是“等它有结果，再往下走”。这一章只关心错误怎样处理，`async` 的细节先不用管。
> - **`logger`（日志记录器）**：程序的本子。`logger.Warning(...)` 记一条警告，`logger.Error(...)` 记一条错误，方便以后查。
> - **`??`（null 合并运算符）**：左边不是 null，结果就是左边；左边是 null，结果就是右边。
> - **`throw;`（重新抛出，re-throw）**：在 `catch` 里单独写一句 `throw;`，就是把刚接住的异常原样再抛出去。

### Rust 靠 `Result` 处理错误

再看 Rust。也是一个 `UserService`，也有“取用户”和“取邮箱”这两件事，可是不用异常了：这件事可能出哪几种错，都写进了枚举 `UserError`；哪个函数会出错，明明白白写在函数签名里。

```rust
use std::fmt;

#[derive(Debug)]
pub enum UserError {
    InvalidId(i32),
    NotFound(i32),
    NoEmail,
    DatabaseError(String),
}

impl fmt::Display for UserError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            UserError::InvalidId(id) => write!(f, "Invalid user ID: {}", id),
            UserError::NotFound(id) => write!(f, "User {} not found", id),
            UserError::NoEmail => write!(f, "User has no email address"),
            UserError::DatabaseError(msg) => write!(f, "Database error: {}", msg),
        }
    }
}

impl std::error::Error for UserError {}

#[derive(Debug, Clone)]
pub struct User {
    pub name: String,
    pub email: Option<String>,
}

pub struct UserService {
    users: Vec<User>,  // 模拟的数据库
}

impl UserService {
    fn database_find_user(&self, user_id: i32) -> Option<User> {
        self.users.get(user_id as usize).cloned()
    }

    pub fn get_user(&self, user_id: i32) -> Result<User, UserError> {
        if user_id <= 0 {
            return Err(UserError::InvalidId(user_id));
        }
        
        // 模拟查数据库
        self.database_find_user(user_id)
            .ok_or(UserError::NotFound(user_id))
    }
    
    pub fn get_user_email(&self, user_id: i32) -> Result<String, UserError> {
        let user = self.get_user(user_id)?; // ? 运算符把错误传出去
        
        user.email
            .ok_or(UserError::NoEmail)
    }
    
    pub fn get_user_email_or_default(&self, user_id: i32) -> String {
        match self.get_user_email(user_id) {
            Ok(email) => email,
            Err(UserError::NotFound(_)) => {
                log::warn!("User not found: {}", user_id);
                "noreply@company.com".to_string()
            }
            Err(err) => {
                log::error!("Error getting user email: {}", err);
                "error@company.com".to_string()
            }
        }
    }
}
```

这段代码分四部分看。

**第一部分是错误枚举 `UserError`**（“用户错误”）。它列出了可能出的四种错：`InvalidId(i32)` 是“编号不合法”，带着那个编号；`NotFound(i32)` 是“找不到”，也带着编号；`NoEmail` 是“没有邮箱”，什么都不带；`DatabaseError(String)` 是“数据库出错”，带着一段说明。

**第二部分告诉 Rust：每种错误该显示成什么文字。** `impl fmt::Display for UserError` 是给 `UserError` 实现 `Display` 这张能力清单（trait）。往下的四行是四种错误的“台词”：`InvalidId` 显示成 `"Invalid user ID: ..."`（用户编号不合法），`NotFound` 显示成 `"User ... not found"`（找不到某个编号的用户），`NoEmail` 显示成 `"User has no email address"`（用户没有邮箱地址），`DatabaseError` 显示成 `"Database error: ..."`（数据库出错）。再往下一行 `impl std::error::Error for UserError {}` 是在宣布：`UserError` 是一种正规的“错误类型”。这两样在第 6.1 节的“自定义错误类型”里都做过。

**第三部分是两种数据。** `User` 是一个用户，带着名字 `name` 和邮箱 `email`。`email: Option<String>` 明明白白写着：可能有邮箱，也可能没有。`UserService` 里只有一项 `users: Vec<User>`，行尾的注释说它是“模拟的数据库”：并没有真的连上数据库，只是拿一个装着用户的列表来代替。

**第四部分是 `UserService` 里的四个函数。**

- `database_find_user`（“到数据库里找用户”）：按编号到列表里去取。`self.users.get(...)` 可能取到，也可能取不到，交回的是一个 `Option`；`.cloned()` 把取到的那个用户复制一份。所以它的返回类型是 `Option<User>`。`user_id as usize` 是把编号换一种整数类型，因为列表的下标要用 `usize`。
- `get_user`（“取用户”）：返回类型是 `Result<User, UserError>`，意思是“要么交回一个用户，要么交回一个 `UserError` 错误”。编号小于或者等于 0，就 `return Err(UserError::InvalidId(user_id))`。不然，就按注释说的“模拟查数据库”：`self.database_find_user(user_id).ok_or(UserError::NotFound(user_id))`。找到了，就是 `Ok(用户)`；没找到，`.ok_or(...)` 把空盒子换成 `Err(UserError::NotFound(user_id))`。这是函数的最后一行，算出来的值就是返回值。
- `get_user_email`（“取邮箱”）：`let user = self.get_user(user_id)?;`，行尾的注释说“`?` 运算符把错误传出去”。`get_user` 要是交回了 `Err`，`?` 就让 `get_user_email` 立刻结束，把这个错误原样交出去，后面的事都不做。拿到了用户，再看他的邮箱：`user.email.ok_or(UserError::NoEmail)`。有邮箱，就是 `Ok(邮箱)`；没有，就是 `Err(UserError::NoEmail)`。
- `get_user_email_or_default`（“取邮箱，出错就用默认的”）：它对应 C# 那边的 `GetUserEmailAsync`，用 `match` 分三种情况。`Ok(email) => email`：拿到了邮箱，直接交回去。`Err(UserError::NotFound(_))`：是“找不到用户”这种错，`_` 表示“里面带的编号我不看”；它用 `log::warn!` 记一条警告，交回默认邮箱 `"noreply@company.com"`。`Err(err) => { ... }`：其余的错都走这里，`err` 就是接住的错误；它用 `log::error!` 记一条错误，交回另一个默认邮箱 `"error@company.com"`。

和 C# 那段对照一下：

- C# 的 `GetUser`，签名里看不出会出错；Rust 的 `get_user`，签名里写着 `Result<User, UserError>`。会出错，而且出的是哪几种错，去看一眼 `UserError` 就知道。
- C# 的 `GetUserEmailAsync` 靠两个 `catch` 接异常；Rust 的 `get_user_email_or_default` 靠 `match` 分情况。`match` 必须把每种情况都写到（第 6 章讲过的穷尽检查），所以错误没法当作没看见。
- 遇到“找不到用户”以外的错，两边的做法不一样：C# 是重新抛出去，交给更外层；Rust 是记一条错误，交回默认邮箱 `"error@company.com"`。

> **📖 名词解释**
> - **`log` crate**：Rust 里专门用来记日志的一个库。`log::warn!(...)` 记一条警告，`log::error!(...)` 记一条错误，括号里的写法和 `println!` 一样。
> - **`Vec<User>`**：一串用户，第 5 章讲过的列表。
> - **`.get(...)` 和 `.cloned()`**：`.get(...)` 按下标取东西，可能取到，也可能取不到；`.cloned()` 把取到的那个复制一份，让调用的人自己拥有一份。
> - **`usize` 和 `as`**：`usize` 是一种整数类型，列表的下标用它；`as` 用来把一种整数换成另一种整数。
> - **`.ok_or(...)`**：把 `Option` 盒子换成 `Result` 盒子。有东西就是 `Ok(东西)`；空的就变成 `Err(...)`，里面是你给的原因（第 6.1 节讲过）。

下面这张图把两种办法画在了一起。看图的方法：上面的大方框是 C# 这一边，下面的大方框是 Rust 这一边；每个小方框是一样东西；箭头是“接下来会怎样”。底色偏红、偏橙的方框是 C# 这边的短处，底色偏绿的方框是 Rust 这边的长处。方框里的“错误”和“正确”，是这张图给每一步下的判断。

```mermaid
graph TD
    subgraph "C# 的异常模型"
        CS_CALL["调用方法"]
        CS_SUCCESS["一路顺利"]
        CS_EXCEPTION["throw（抛出异常）"]
        CS_STACK["栈展开<br/>（有运行时开销）"]
        CS_CATCH["try/catch 块"]
        CS_HIDDEN["[错误] 藏起来的控制流<br/>[错误] 性能开销<br/>[错误] 很容易被忽视"]
        
        CS_CALL --> CS_SUCCESS
        CS_CALL --> CS_EXCEPTION
        CS_EXCEPTION --> CS_STACK
        CS_STACK --> CS_CATCH
        CS_EXCEPTION --> CS_HIDDEN
    end
    
    subgraph "Rust 的 Result 模型"
        RUST_CALL["调用函数"]
        RUST_OK["Ok(value)"]
        RUST_ERR["Err(error)"]
        RUST_MATCH["对结果做 match"]
        RUST_QUESTION["? 运算符<br/>（提前返回）"]
        RUST_EXPLICIT["[正确] 错误处理写得明明白白<br/>[正确] 运行时零开销<br/>[正确] 错误没法忽视"]
        
        RUST_CALL --> RUST_OK
        RUST_CALL --> RUST_ERR
        RUST_OK --> RUST_MATCH
        RUST_ERR --> RUST_MATCH
        RUST_ERR --> RUST_QUESTION
        RUST_MATCH --> RUST_EXPLICIT
        RUST_QUESTION --> RUST_EXPLICIT
    end
    
    style CS_HIDDEN fill:#ffcdd2,color:#000
    style RUST_EXPLICIT fill:#c8e6c9,color:#000
    style CS_STACK fill:#fff3e0,color:#000
    style RUST_QUESTION fill:#c8e6c9,color:#000
```

把图翻译成大白话：

1. C# 这一边：调用一个方法，有两条路。一条是一路顺利，办成了。另一条是 `throw`（抛出异常）。抛出异常以后又分两条路：一条是栈展开，这一步有运行时开销，展开完落到 `try/catch` 块里，被接住；另一条指向三个毛病：藏起来的控制流、性能上的开销、很容易被忽视。
2. Rust 这一边：调用一个函数，交回来的要么是 `Ok(value)`（办成了，带着结果），要么是 `Err(error)`（没办成，带着错误）。两种盒子都可以交给 `match` 去分情况处理；`Err(error)` 还有一条路：用 `?` 运算符提前返回。这两条路最后都指向三个优点：错误处理写得明明白白、运行时零开销、错误没法忽视。

> **📖 名词解释**
> - **运行时开销（runtime cost）和性能开销（performance cost）**：程序跑起来以后，为了处理这件事要多花的时间和力气。图里把它算作 C# 异常的一个短处。
> - **运行时零开销（zero runtime cost）**：处理错误不用额外花时间和力气。`Result` 只是一个普通的枚举值，看它是 `Ok` 还是 `Err`，和看别的枚举是哪一种情况一样，用不着一套专门的机制。

***

### `?` 运算符：简洁地传递错误 {#the--operator-propagating-errors-concisely}

“传递错误”的意思是：出了错不在这里处理，把错误交回给调用你的那个人，由上一级决定怎么办。先看 C# 是怎样传递错误的。

```csharp
// C# —— 异常的传递（隐式的）
public async Task<string> ProcessFileAsync(string path)
{
    var content = await File.ReadAllTextAsync(path);  // 出错时抛异常
    var processed = ProcessContent(content);          // 出错时抛异常
    return processed;
}
```

`ProcessFileAsync`（“处理文件”）做三步：`await File.ReadAllTextAsync(path)` 把文件里的文字全部读出来；`ProcessContent(content)` 把读到的文字加工一下；把加工的结果交回去。两行行尾的注释都写着“出错时抛异常”，第一行注释说这种传递是“隐式的”。隐式（implicit）就是“不明说”：这段代码里一个 `try`、一个 `catch` 都没有，可哪一步出了错，异常照样会抛出去，沿着调用链一层一层往上跑。只看这几行代码，看不出哪一步会出错、会抛出什么异常，这里是靠注释提醒的。

先打个比方。

> **💡 生活比喻**
> 还是用回执盒来说。你请人办事，每做完一步，他都会拿回一只回执盒。你拆开下一只盒子时只看盒盖：印着“办成了”，就把里面的东西拿出来，接着办自己的活；印着“没办成”，你就不再往下办了，把这只盒子原样往回一交，自己的活到此为止。`?` 就是“看盒盖、照着办”这一下。
>
> 对应到程序里：拆开回执盒，是调用一个返回 `Result` 的函数；印着“办成了”，是 `Ok`，取出里面的值接着往下走；把盒子原样往回一交，是从当前函数提前返回，交回的就是那个 `Err`。

```rust
// Rust —— 用 ? 传递错误
fn process_file(path: &str) -> Result<String, ConfigError> {
    let content = read_config(path)?;  // 结果是 Err，? 就把错误传出去
    let processed = process_content(&content)?;  // 结果是 Err，? 就把错误传出去
    Ok(processed)  // 把成功的值包进 Ok
}

fn process_content(content: &str) -> Result<String, ConfigError> {
    if content.is_empty() {
        Err(ConfigError::InvalidFormat)
    } else {
        Ok(content.to_uppercase())
    }
}
```

再看 Rust 的 `process_file`。它做的是同样三步，返回类型是 `Result<String, ConfigError>`：要么交回一段文字，要么交回一个 `ConfigError` 错误。`ConfigError` 和 `read_config`，这段代码都没有给出定义。从名字看，`read_config` 是读配置文件的函数，它可能出错。

- `let content = read_config(path)?;`：读配置文件。`?` 的意思是：结果是 `Ok`，就把里面的文字取出来，交给 `content`，接着往下走；结果是 `Err`，就让 `process_file` 立刻结束，把这个错误交回去。行尾的注释说的就是这件事。
- `let processed = process_content(&content)?;`：加工文字，道理相同。`&content` 是把文字借给它用。
- `Ok(processed)`：行尾的注释说“把成功的值包进 `Ok`”。函数说好了交回的是一个 `Result`，所以成功的结果也要装进盒子再交回去。

`process_content` 收下一段文字：是空的，就交回 `Err(ConfigError::InvalidFormat)`，意思是“格式不对”；不空，就把文字全变成大写，包进 `Ok` 交回去。

两边一比：C# 的代码里，每一步会不会出错，要靠注释提醒；Rust 的代码里，每一步后面跟着一个 `?`，出错就往回传这件事明明白白写在代码里，写起来又短。这就是标题说的“简洁地传递错误”。

> **📖 名词解释**
> - **隐式（implicit）和显式（explicit）**：隐式是“不明说”，程序自己悄悄替你办了；显式是“明明白白写出来”。图里的“错误处理写得明明白白”，说的就是显式的错误处理。

***

### 用 `Option<T>` 表示可能为 null 的值

`Option<T>` 第 6.1 节讲过：Rust 里没有 null，一个值“可能有，也可能没有”，就用这个盒子装。那里把它比作一只袋子，袋盖上必须印着“有东西”或者“空的”，二选一。这一节把 C# 的可空引用类型（比如 `string?`）和 Rust 的 `Option<String>` 放在一起对照。先看 C#。

```csharp
// C# —— 可空引用类型
public string? FindUserName(int userId)
{
    var user = database.FindUser(userId);
    return user?.Name;  // 找不到用户时返回 null
}

public void ProcessUser(int userId)
{
    string? name = FindUserName(userId);
    if (name != null)
    {
        Console.WriteLine($"User: {name}");
    }
    else
    {
        Console.WriteLine("User not found");
    }
}
```

`FindUserName`（“找用户的名字”）返回的类型是 `string?`，意思是“可能是一段文字，也可能是 null”。`user?.Name` 读作：`user` 是 null，就不往下取，整个式子的结果就是 null；`user` 不是 null，才去取 `Name`。行尾的注释说：找不到用户时返回 null。

`ProcessUser`（“处理用户”）拿到名字以后，自己动手检查 `name != null`：不是 null，就打印 `User: 某个名字`；是 null，就打印 `User not found`（找不到用户）。

再看 Rust。

```rust
// Rust —— 用 Option<T> 表示“可能有，也可能没有”的值
fn find_user_name(user_id: u32) -> Option<String> {
    // Simulate database lookup
    if user_id == 1 {
        Some("Alice".to_string())
    } else {
        None
    }
}

fn process_user(user_id: u32) {
    match find_user_name(user_id) {
        Some(name) => println!("User: {}", name),
        None => println!("User not found"),
    }
    
    // 也可以用 if let（模式匹配的简写）
    if let Some(name) = find_user_name(user_id) {
        println!("User: {}", name);
    } else {
        println!("User not found");
    }
}
```

`find_user_name`（“找用户的名字”）返回的是 `Option<String>`：可能有名字，也可能没有。注释“模拟查数据库”的下面，是假装查库的办法：编号是 1，就交回 `Some("Alice".to_string())`；别的编号，一律交回 `None`。

`process_user` 用两种写法处理这个盒子，打印的结果一样：

- 先用 `match`。`Some(name) => println!("User: {}", name)` 是有名字就打印；`None => println!("User not found")` 是没有就打印“找不到用户”。
- 再用 `if let`。注释说它是“模式匹配的简写”：`if let Some(name) = find_user_name(user_id)` 只写“有名字”这一种情况，后面的 `else` 写“没有”的情况。

和 C# 对照一下：C# 这里要自己动手写 `if (name != null)`。Rust 这边，想拿到盒子里的名字，就必须先打开盒子，看清它是 `Some` 还是 `None`。这是编译器的规矩，不让你闭着眼睛当它一定有。

> **📖 名词解释**
> - **可空引用类型（nullable reference types）**：C# 8 起的写法，在引用类型后面加 `?`（比如 `string?`），意思是“这个值可能是 null”。
> - **`?.`（空条件运算符）**：`a?.B` 的意思是：`a` 是 null，就不再往下取，整个式子的结果就是 null；`a` 不是 null，才去取 `B`。
> - **`if let`**：`match` 的简写，只写“有东西”这一个分支。想管“没有”的情况，就在后面加 `else`。

### 把 `Option` 和 `Result` 组合起来用

先打个比方。

> **💡 生活比喻**
> 你网购了一件商品，可能有两种结果：包裹没送到，快递员给你一张“配送失败”的单子，上面写着原因；或者包裹送到了。可是包裹送到了，也不一定里面就有商品，商家可能发了个空盒子。
>
> 对应到程序里：配送失败的单子是 `Err(error)`；送到的包裹是 `Ok(...)`；包裹里的商品是 `Some(结果)`，空盒子是 `None`。套在一起，就是 `Ok(Some(result))`（送到了，有商品）、`Ok(None)`（送到了，可是空盒子）、`Err(error)`（根本没送到）。

这段代码里，“把文字变成数字”可能失败，这是一种出错；“做除法”可能算不出结果，这是一种“没有”。出错用 `Result` 装，“没有”用 `Option` 装，于是就有了套在一起的盒子。

```rust
fn safe_divide(a: f64, b: f64) -> Option<f64> {
    if b != 0.0 {
        Some(a / b)
    } else {
        None
    }
}

fn parse_and_divide(a_str: &str, b_str: &str) -> Result<Option<f64>, ParseFloatError> {
    let a: f64 = a_str.parse()?;  // 文字不合格，就返回解析错误
    let b: f64 = b_str.parse()?;  // 文字不合格，就返回解析错误
    Ok(safe_divide(a, b))         // 返回 Ok(Some(结果)) 或者 Ok(None)
}

use std::num::ParseFloatError;

fn main() {
    match parse_and_divide("10.0", "2.0") {
        Ok(Some(result)) => println!("Result: {}", result),
        Ok(None) => println!("Division by zero"),
        Err(error) => println!("Parse error: {}", error),
    }
}
```

`safe_divide`（“安全地做除法”）收下两个小数 `a` 和 `b`，交回 `Option<f64>`：除数 `b` 不是 0，就交回 `Some(a / b)`；是 0，就交回 `None`。除数是 0，这段代码不当成错误，只当成“没有结果”。

`parse_and_divide`（“解析文字，再做除法”）收下两段文字，交回的类型是 `Result<Option<f64>, ParseFloatError>`。从里往外读：里面是 `Option<f64>`，可能有一个小数，也可能没有；外面再套一层 `Result`，要么成功，要么失败，失败时装的是一个 `ParseFloatError`，也就是“把文字变成小数时出的错”。它做两步：

1. `a_str.parse()?` 和 `b_str.parse()?`：把两段文字变成小数。行尾的注释说：文字不合格，就返回解析错误。`parse()` 发现文字不是合格的数字，就交回 `Err`，`?` 立刻把这个错误交出去。
2. `Ok(safe_divide(a, b))`：两个数都拿到了，就做除法。`safe_divide` 交回的是一个 `Option`，外面再包一层 `Ok`。行尾注释列出了两种结果：`Ok(Some(result))`（办成了，而且有结果）或者 `Ok(None)`（办成了，可是没有结果）。

所以这个函数一共可能交回三种结果：

- `Ok(Some(result))`：文字读对了，除法也算出来了。
- `Ok(None)`：文字读对了，可是除数是 0，没有结果。
- `Err(error)`：有一段文字不是合格的数字。

`main` 里用 `match` 给这三种结果各写了一条分支。调用的是 `parse_and_divide("10.0", "2.0")`：10.0 除以 2.0 等于 5，所以打印的是 `Result: 5`。另外两条分支要是走到，打印的会是 `Division by zero`（除数是 0）和 `Parse error: ...`（解析出错）。

> **📖 名词解释**
> - **解析（parse）**：把一段文字按规矩变成一个值，比如把 `"10.0"` 变成小数 10.0。文字不合规矩，就是解析出错。
> - **`ParseFloatError`**：标准库里的一种错误类型，意思是“这段文字变不成小数”。
> - **`f64`**：能带小数点的数，第 3 章讲过。

***

<details>
<summary><strong>🏋️ 练习：给整个 crate 做一个通用的错误类型</strong>（点击展开）</summary>

**挑战**：给一个处理文件的应用程序做一个 `AppError` 枚举（“应用错误”）。这个程序可能因为三种原因出错：读写文件出错（I/O 错误）、解析 JSON 出错、数据检查不通过（验证错误）。再给它实现 `From` 转换，让 `?` 能自动传递错误。

> **📖 名词解释**
> - **I/O 错误（`io::Error`）**：读写文件时出的错，比如文件不存在。I/O 是输入和输出；`io::Error` 是标准库里表示这种错误的类型。
> - **JSON 和 `serde_json`**：JSON 是一种常见的保存数据的文字格式，长这样：`{"name": "demo", "port": 8080}`。`serde_json` 是一个 crate，专门负责在 JSON 文字和程序里的数据之间来回转换。
> - **`serde`**：Rust 里最常用的序列化库。序列化是把数据打包成文字或字节；反序列化是再拆包还原。
> - **验证错误（validation error）**：数据不合规矩，比如名字是空的。
> - **`From` trait**：一张管“类型转换”的能力清单，上面的事是“会从另一种类型变过来”。`From<io::Error> for AppError` 读作“会把一个 `io::Error` 变成 `AppError`”。第 11 章细讲。
> - **类型别名（type alias）**：给一个已有的类型再起个名字，像起外号。
> - **`thiserror`**：一个专门帮人定义错误类型的 crate。它是外部库，要和 `serde_json`、`serde` 一起，先写进 `Cargo.toml` 的依赖里才能用。

先自己动手写一写，再展开看答案。

```rust
// 起始代码
use std::io;

// TODO（待办）：定义 AppError，带上这几个变体：
//   Io(io::Error), Json(serde_json::Error), Validation(String)
// TODO（待办）：实现 Display 和 Error 这两个 trait
// TODO（待办）：实现 From<io::Error> 和 From<serde_json::Error>
// TODO（待办）：定义类型别名：type Result<T> = std::result::Result<T, AppError>;

fn load_config(path: &str) -> Result<Config> {
    let content = std::fs::read_to_string(path)?;  // io::Error → AppError
    let config: Config = serde_json::from_str(&content)?;  // serde 的错误 → AppError
    if config.name.is_empty() {
        return Err(AppError::Validation("name cannot be empty".into()));
    }
    Ok(config)
}
```

起始代码里，四行 `TODO`（待办）就是要你填的空：

1. 定义 `AppError`，带上三个变体：`Io` 装 I/O 错误，`Json` 装 JSON 解析错误，`Validation` 装一段说明文字。
2. 给它实现 `Display` 和 `Error` 这两个 trait。
3. 给它实现 `From<io::Error>` 和 `From<serde_json::Error>`，也就是这两种错误各自怎样变成 `AppError`。
4. 定义类型别名 `Result<T>`。有了它，写 `Result<Config>` 就是 `std::result::Result<Config, AppError>` 的意思。

写好的部分是 `load_config`（“读取配置”），它按顺序做三件事：

1. `std::fs::read_to_string(path)?`：把文件里的文字读出来。读不出来，交回的是 `io::Error`。行尾注释写着 `io::Error → AppError`：`?` 交回去之前，会把它变成 `AppError`。怎样变，要靠第 3 个空里你实现的 `From`。
2. `serde_json::from_str(&content)?`：把 JSON 文字拆包，变成一个 `Config`。拆不了，交回的是 `serde_json` 的错误，同样由 `?` 变成 `AppError`。
3. `config.name.is_empty()`：名字是空的，就交回 `Err(AppError::Validation("name cannot be empty".into()))`，意思是“名字不能是空的”。检查通过，才交回 `Ok(config)`。

`Config` 在起始代码里也没有给出定义，答案里补上了。

先打个比方。

> **💡 生活比喻**
> 公司规定，各部门往总部报事，只能用一种统一的表格。可是仓库报上来的是仓库的表，档案室报上来的是档案室的表。`From` 转换就是两份“照着旧表填新表”的换算办法。有了它，收发室一看到别的格式的表，就自动换成统一表格再往总部送，不用每个部门自己重填一遍。
>
> 对应到程序里：统一表格是 `AppError`；仓库的表、档案室的表是 `io::Error` 和 `serde_json::Error`；换算办法是 `From<io::Error> for AppError` 和 `From<serde_json::Error> for AppError`；收发室是 `?`。

<details>
<summary>🔑 参考答案</summary>

```rust
use std::io;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Validation: {0}")]
    Validation(String),
}

pub type Result<T> = std::result::Result<T, AppError>;

#[derive(serde::Deserialize)]
struct Config {
    name: String,
    port: u16,
}

fn load_config(path: &str) -> Result<Config> {
    let content = std::fs::read_to_string(path)?;
    let config: Config = serde_json::from_str(&content)?;
    if config.name.is_empty() {
        return Err(AppError::Validation("name cannot be empty".into()));
    }
    Ok(config)
}
```

**关键要点**：
- `thiserror` 根据你写的属性，自动生成 `Display` 和 `Error` 的实现
- `#[from]` 自动生成 `From<T>` 的实现，`?` 就能自动转换错误类型
- 有了 `Result<T>` 别名，整个 crate 里都不用反复写那段样板代码
- 和 C# 的异常不一样：错误类型在每个函数的签名里都看得见

要点里的几个词，放到答案里来看：

- **`#[derive(Error, Debug)]`**：`Error` 是从 `thiserror` 借来的，所以代码开头有一行 `use thiserror::Error;`。写上这一行，`thiserror` 就替你写好了 `impl std::error::Error for AppError` 那一部分，也就是宣布“`AppError` 是一种正规的 error 类型”，用不着自己动手写。`Debug` 是让错误能用调试格式打印。
- **`#[error("I/O error: {0}")]` 这样的属性**：属性是写在 `#[]` 里、贴在代码上的说明。这里的说明是“这种错误显示成什么文字”。`{0}` 的意思是“把变体里带着的那份数据填在这里”。所以三种错误显示出来是：`I/O error: ...`（读写文件出错），`JSON error: ...`（JSON 出错），`Validation: ...`（验证不通过）。这就是第一条要点说的：`thiserror` 根据属性，自动生成 `Display` 的实现。
- **`#[from]`**：写在变体里带的错误类型前面，意思是“会从这种错误变过来”。有了它，`?` 才能自动转换：`std::fs::read_to_string(path)?` 出错时交回的是 `io::Error`，可 `load_config` 说好了交回 `AppError`。`?` 发现两种类型不一样，就照着 `From<io::Error>` 的办法，把它变成 `AppError::Io(...)` 再交出去。这就是第二条要点。`Validation` 前面没有 `#[from]`：它里面是一段 `String`，是自己直接造出来的错误，不是从别的错误变过来的。
- **`pub type Result<T> = std::result::Result<T, AppError>;`**：类型别名。有了它，`load_config` 的返回类型只写 `Result<Config>` 就行，不用写全 `std::result::Result<Config, AppError>`。整个 crate 里的函数都能这样省事，这就是第三条要点说的：不用反复写那段样板代码。
- **`#[derive(serde::Deserialize)] struct Config { ... }`**：`Deserialize` 是 `serde` 的一张能力清单，上面的事是“会从文字拆包还原出自己”。有了它，`serde_json::from_str(&content)` 才知道怎样把 JSON 文字变成一个 `Config`：名字 `name` 是一段文字，端口 `port` 是一个 `u16` 整数。
- **`load_config`**：和起始代码里的一模一样，一个字都没改。四行 `TODO` 填完以后，它就能编译通过了。

最后一条要点说的是 C# 和 Rust 的差别：C# 的方法会抛哪些异常，签名上不写；Rust 的 `load_config(path: &str) -> Result<Config>` 一看签名就知道，出错时交回的是 `AppError`。

> **📖 名词解释**
> - **样板代码（boilerplate）**：为了达到目的，不得不反复写的一堆固定格式的代码，本身没什么花样。
> - **`"...".into()`**：`"name cannot be empty".into()` 是把一段文字变成 `String`。`into()` 用的是 `From` 的搭档 `Into`，第 11 章细讲。

</details>
</details>
