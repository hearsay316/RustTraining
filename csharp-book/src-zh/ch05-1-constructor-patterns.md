## 构造模式：Rust 里怎样“造”出一个值 {#constructor-patterns}

> **你将学到什么：** Rust 没有传统意义上的构造函数，那要怎样创建结构体呢？这一节讲 `new()` 的命名惯例、`Default` trait、工厂方法，以及给复杂的初始化用的建造者模式。
>
> **难度：** 🟢 入门

这一节讲的是**构造模式**（constructor patterns）：在 Rust 里，怎样把一个结构体“造”出来。下面先看 C# 的写法，再看 Rust 怎样做同样的事。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **构造函数（constructor）**：C# 里专门用来“造出一个新对象”的函数。你写 `new Configuration()` 的时候，跑的就是它。
> - **初始化（initialization）**：刚造出一个值的时候，把它的各项内容填好。要填的项目多、规矩也多，就叫复杂初始化。
> - **惯例（convention）**：大家约定好、都照着做的写法。它不是语言的规定，但写 Rust 的人几乎都这么写。
> - **`Default` trait**：标准库里一张现成的能力清单（trait 就是“能力清单”）。照着它做的类型，要能交出一份自己的“默认值”。
> - **工厂方法（factory method）**：一个专门负责“造出对象并交回来”的方法。你不用自己一项一项去填，调用它就行。
> - **建造者模式（builder pattern）**：先拿一张“点单”，一项一项地填；填完了，再照着点单把东西造出来。要填的项目多的时候，用它最合适。

先打个比方。

> **💡 生活比喻**
> 把“造出一个值”想成在奶茶店点一杯奶茶。
>
> - 你只说“来一杯”，店员就按店里的标准配方做。这是最省事的点法。
> - 有些事必须你开口说，比如要大杯还是中杯。你报了这几样，其余的照标准配方。
> - 菜单上还印着几款套餐。你只要报出套餐的名字，店员就知道整套做法。
> - 想样样自己定，就填一张点单：加珍珠、去冰、少糖……一项一项地填，填完把点单交回去，店员才动手做。
> - 店门口贴着一条规矩：“每一种饮品，都有一款标准做法。”你说“按标准做”，店员就知道该怎么做。
>
> 对应到程序里：做好的那杯奶茶，是结构体的值（下面的 `Configuration`）；标准配方是 `new()`；点单时必须报的几样，是 `with_database(...)` 的参数；套餐是 `for_production()`；点单是建造者，在点单上填一项，是 `.host(...)` 这样的方法，交单是 `build()`；“按标准做”是 `Configuration::default()`。

### C# 的构造写法

C# 把“怎样造对象”写在类的内部：名字和类同名的那几个函数，就是构造函数。下面这个 `Configuration` 类里，一共有三种造法。

```csharp
public class Configuration
{
    public string DatabaseUrl { get; set; }
    public int MaxConnections { get; set; }
    public bool EnableLogging { get; set; }
    
    // 默认构造函数
    public Configuration()
    {
        DatabaseUrl = "localhost";
        MaxConnections = 10;
        EnableLogging = false;
    }
    
    // 带参数的构造函数
    public Configuration(string databaseUrl, int maxConnections)
    {
        DatabaseUrl = databaseUrl;
        MaxConnections = maxConnections;
        EnableLogging = false;
    }
    
    // 工厂方法
    public static Configuration ForProduction()
    {
        return new Configuration("prod.db.server", 100)
        {
            EnableLogging = true
        };
    }
}
```

这三种造法，和上面的比方一一对应：

1. **默认构造函数**：就是不带参数的 `public Configuration()`。你说“来一杯”，它给三个属性填上固定的默认值——数据库地址是 `"localhost"`，最多 10 个连接，日志不打开。
2. **带参数的构造函数**：就是 `public Configuration(string databaseUrl, int maxConnections)`。有两件事必须你亲口说：数据库地址，和最多几个连接。它把你说的值填进去，剩下的 `EnableLogging` 照样用默认值 `false`。
3. **工厂方法**：就是 `ForProduction()`，一份“套餐”。它先调用带参数的构造函数，地址填 `"prod.db.server"`，连接数填 `100`；再紧跟一对大括号 `{ EnableLogging = true }`，把剩下的那一项改成 `true`。以后想要一份生产环境（production，正式给用户用的环境）的配置，只要写 `Configuration.ForProduction()`，不用记住这三个值。

> **📖 名词解释**
> - **属性（property）**：`DatabaseUrl`、`MaxConnections`、`EnableLogging` 是这个类的三个属性。后面的 `{ get; set; }` 表示：这个值可以读（get），也可以改（set）。
> - **`static` 方法**：直接属于类的方法，不用先造出对象就能调用。写法是 `Configuration.ForProduction()`：类名、点号、方法名。
> - **对象初始化器（object initializer）**：`new Configuration("prod.db.server", 100)` 后面跟着的 `{ EnableLogging = true }`。意思是：对象造出来以后，马上在大括号里再给属性赋值。

### Rust 的构造写法

Rust 里没有构造函数这种专门的东西。那怎样造出一个 `Configuration` 呢？

```rust
#[derive(Debug)]
pub struct Configuration {
    pub database_url: String,
    pub max_connections: u32,
    pub enable_logging: bool,
}

impl Configuration {
    // 默认构造函数
    pub fn new() -> Configuration {
        Configuration {
            database_url: "localhost".to_string(),
            max_connections: 10,
            enable_logging: false,
        }
    }
    
    // 带参数的构造函数
    pub fn with_database(database_url: String, max_connections: u32) -> Configuration {
        Configuration {
            database_url,
            max_connections,
            enable_logging: false,
        }
    }
    
    // 工厂方法
    pub fn for_production() -> Configuration {
        Configuration {
            database_url: "prod.db.server".to_string(),
            max_connections: 100,
            enable_logging: true,
        }
    }
    
    // 建造者模式的方法
    pub fn enable_logging(mut self) -> Configuration {
        self.enable_logging = true;
        self  // 把自己交回去，好让调用一个接一个地连起来
    }
    
    pub fn max_connections(mut self, count: u32) -> Configuration {
        self.max_connections = count;
        self
    }
}

// Default trait 的实现
impl Default for Configuration {
    fn default() -> Self {
        Self::new()
    }
}

fn main() {
    // 各种构造写法
    let config1 = Configuration::new();
    let config2 = Configuration::with_database("localhost:5432".to_string(), 20);
    let config3 = Configuration::for_production();
    
    // 建造者模式
    let config4 = Configuration::new()
        .enable_logging()
        .max_connections(50);
    
    // 使用 Default trait
    let config5 = Configuration::default();
    
    println!("{:?}", config4);
}
```

**前三个函数，对应 C# 的三种造法。** `new()` 造出默认配置；`with_database(...)` 要你报出地址和连接数；`for_production()` 是那款“套餐”。可它们都不是构造函数，只是三个普通的函数。第 5 章讲过，写在 `impl Configuration { ... }` 里、参数中没有 `self` 的函数，叫**关联函数**（associated function），调用时写 `Configuration::new()`。`new` 也不是 Rust 的关键字，只是一个函数名：大家习惯把“造出默认值”的那个关联函数取名叫 `new`，这就是开头说的 `new()` 惯例。名字的样子也跟着 Rust 的习惯变了：函数名全小写，单词之间加下划线，所以 C# 的 `ForProduction` 到这里写成 `for_production`。

**中间两个函数，用的是建造者模式。** 看 `enable_logging`：它的参数是 `mut self`，所以能把值本身拿过来改。它把 `enable_logging` 改成 `true`，最后一行写一个 `self`，把改过的值交回去。值回到了你手里，你就能接着“填下一项”：

`Configuration::new().enable_logging().max_connections(50)`

从左往右读：先造一份默认配置，打开日志，再把连接数改成 50。像这样一个方法接着一个方法地连着写，叫**链式调用**（chaining）。

**最后是 `Default` trait 的实现。** `impl Default for Configuration` 的意思是：让 `Configuration` 照着 `Default` 这张清单做。清单上只有一件事——提供一个叫 `default()` 的函数，交出这个类型的默认值。这里的 `default()` 只是调用 `new()`，把结果原样交出去。所以 `Configuration::default()` 和 `Configuration::new()` 得到的配置一模一样。

`main` 把这五种写法各用了一遍，最后打印 `config4`，打印出来是 `Configuration { database_url: "localhost", max_connections: 50, enable_logging: true }`。（译注：另外四个变量造出来以后没有被用到，编译时编译器会提醒“有变量没用到”。那只是提醒，不是错误。）

> **📖 名词解释**
> - **`impl` 块**：`impl Configuration { ... }` 这样的一段，是给 `Configuration` 挂上函数的地方。写方法、写关联函数，都在这里面。
> - **`mut self`**：把值本身拿过来，而不是借来看一眼，而且可以修改它。改完再用 `self` 交回去，值就又回到调用的人手里。
> - **`Self`**：指“眼下这个类型”。在 `impl Default for Configuration` 里，`Self::new()` 就是 `Configuration::new()`。
> - **`#[derive(Debug)]` 和 `{:?}`**：`#[derive(Debug)]` 让编译器替这个结构体写好“怎样把自己打印出来”。有了它，才能用 `println!("{:?}", config4)` 把各个字段打印出来。

### 建造者模式：完整的实现

上面的建造者方法，是在一份已经造好的配置上“补几项”。下面换成前面比方里那张真正的点单：先一项一项地填，最后交单。

```rust
// 更复杂的建造者模式
#[derive(Debug)]
pub struct DatabaseConfig {
    host: String,
    port: u16,
    username: String,
    password: Option<String>,
    ssl_enabled: bool,
    timeout_seconds: u64,
}

pub struct DatabaseConfigBuilder {
    host: Option<String>,
    port: Option<u16>,
    username: Option<String>,
    password: Option<String>,
    ssl_enabled: bool,
    timeout_seconds: u64,
}

impl DatabaseConfigBuilder {
    pub fn new() -> Self {
        DatabaseConfigBuilder {
            host: None,
            port: None,
            username: None,
            password: None,
            ssl_enabled: false,
            timeout_seconds: 30,
        }
    }
    
    pub fn host(mut self, host: impl Into<String>) -> Self {
        self.host = Some(host.into());
        self
    }
    
    pub fn port(mut self, port: u16) -> Self {
        self.port = Some(port);
        self
    }
    
    pub fn username(mut self, username: impl Into<String>) -> Self {
        self.username = Some(username.into());
        self
    }
    
    pub fn password(mut self, password: impl Into<String>) -> Self {
        self.password = Some(password.into());
        self
    }
    
    pub fn enable_ssl(mut self) -> Self {
        self.ssl_enabled = true;
        self
    }
    
    pub fn timeout(mut self, seconds: u64) -> Self {
        self.timeout_seconds = seconds;
        self
    }
    
    pub fn build(self) -> Result<DatabaseConfig, String> {
        let host = self.host.ok_or("Host is required")?;
        let port = self.port.ok_or("Port is required")?;
        let username = self.username.ok_or("Username is required")?;
        
        Ok(DatabaseConfig {
            host,
            port,
            username,
            password: self.password,
            ssl_enabled: self.ssl_enabled,
            timeout_seconds: self.timeout_seconds,
        })
    }
}

fn main() {
    let config = DatabaseConfigBuilder::new()
        .host("localhost")
        .port(5432)
        .username("admin")
        .password("secret123")
        .enable_ssl()
        .timeout(60)
        .build()
        .expect("Failed to build config");
    
    println!("{:?}", config);
}
```

要点有三个。

**第一，建造者是单独的一个结构体。** `DatabaseConfig` 是最后想要的配置，`DatabaseConfigBuilder` 是那张“点单”。`DatabaseConfig` 的字段前面都没有 `pub`，外面的代码不能自己动手一项一项去填，只能走建造者这条路。点单上，`host`、`port`、`username`、`password` 这四栏的类型都是 `Option`，也就是“可能有、也可能没有”的盒子。刚拿到点单时（`DatabaseConfigBuilder::new()`），这四栏都是 `None`，表示“还没填”。另外两栏一上来就带着默认值：`ssl_enabled` 是 `false`，`timeout_seconds` 是 `30`。

**第二，每填一项，点单都会交回你手里。** `.host("localhost")` 这样的方法，参数同样是 `mut self`，同样是改完就 `self` 交回去。所以 `main` 里能把它们连成一串，一直连到 `.build()`。参数里的 `impl Into<String>`，意思是“凡是能变成 `String` 的东西都收”，所以 `"localhost"` 这样的文字可以直接传进去；方法里的 `.into()` 负责把它真正变成 `String`。

**第三，交单的时候要检查。** `build()` 的返回类型不再是 `Self`，而是 `Result<DatabaseConfig, String>`：造好了是 `Ok`，里面装着 `DatabaseConfig`；没造好是 `Err`，里面装着一条说明原因的文字。检查靠的是 `ok_or`。拿第一行来说，`self.host.ok_or("Host is required")?` 的意思是：打开 `host` 这个盒子，里面有值，就把值取出来；是空的，就立刻带着 `Err("Host is required")` 离开 `build()`。`host`、`port`、`username` 按顺序各查一遍，缺哪一个，错误信息就说哪一个。

`main` 里这三栏都填了，所以 `build()` 交出的是 `Ok`，打印出来是 `DatabaseConfig { host: "localhost", port: 5432, username: "admin", password: Some("secret123"), ssl_enabled: true, timeout_seconds: 60 }`。

> **📖 名词解释**
> - **`Option`、`Some` 和 `None`**：前面见过的“可能有、也可能没有”的盒子。`Some(...)` 是“有”，`None` 是“没有”。
> - **`Result<T, E>` 和 `?`**：`Result` 表示一次操作的成功或失败：成功是 `Ok(值)`，失败是 `Err(错误)`。跟在后面的 `?` 的意思是：碰到 `Err`，就带着错误马上从函数返回；碰到 `Ok`，就把值取出来，继续往下走。
> - **`ok_or(...)`**：用在 `Option` 盒子上的办法。盒子里有值，就变成 `Ok(值)`；盒子是空的，就变成 `Err`，错误信息就是括号里写的那句话。
> - **`.expect("...")`**：打开 `Result` 盒子。是 `Ok`，就把里面的值取出来用；是 `Err`，程序就停下来（panic），并显示括号里的那句提示。

---

## 练习

<details>
<summary><strong>🏋️ 练习：会检查内容的建造者</strong>（点击展开）</summary>

写一个 `EmailBuilder`，要求如下：
1. `to` 和 `subject` 是必填的（少了它们，建造者根本编译不过——可以用类型状态（typestate）的写法，或者在 `build()` 里检查）
2. `body` 和 `cc` 是可选的（`cc` 是一个 `Vec`，里面装的是一串地址）
3. `build()` 返回 `Result<Email, String>`——`to` 或 `subject` 是空字符串时要拒绝
4. 写测试，证明不合法的输入会被拒绝

> **📖 名词解释**
> - **邮件里的几个词**：`EmailBuilder` 造的是一封邮件。`to` 是收件人，`subject` 是主题，`body` 是正文，`cc` 是抄送（cc 是 carbon copy 的缩写）。
> - **`Vec`**：可以变长的一排格子，用来装一串同类型的值。所以 `cc` 这一栏装的是一串抄送地址。
> - **类型状态（typestate）**：用“类型”来记住“点单填到了哪一步”。没填必填栏时，建造者是一种类型，这种类型上没有 `build()` 方法，你想交单也交不了；填齐必填栏以后，它变成另一种类型，这时才有 `build()` 可用。所以用这种写法，少了必填项，程序在编译的时候就会报错。

先自己动手写一写，再展开看答案。

<details>
<summary>🔑 参考答案</summary>

```rust
#[derive(Debug)]
struct Email {
    to: String,
    subject: String,
    body: Option<String>,
    cc: Vec<String>,
}

#[derive(Default)]
struct EmailBuilder {
    to: Option<String>,
    subject: Option<String>,
    body: Option<String>,
    cc: Vec<String>,
}

impl EmailBuilder {
    fn new() -> Self { Self::default() }

    fn to(mut self, to: impl Into<String>) -> Self {
        self.to = Some(to.into()); self
    }
    fn subject(mut self, subject: impl Into<String>) -> Self {
        self.subject = Some(subject.into()); self
    }
    fn body(mut self, body: impl Into<String>) -> Self {
        self.body = Some(body.into()); self
    }
    fn cc(mut self, addr: impl Into<String>) -> Self {
        self.cc.push(addr.into()); self
    }
    fn build(self) -> Result<Email, String> {
        let to = self.to.filter(|s| !s.is_empty())
            .ok_or("'to' is required")?;
        let subject = self.subject.filter(|s| !s.is_empty())
            .ok_or("'subject' is required")?;
        Ok(Email { to, subject, body: self.body, cc: self.cc })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn valid_email() {
        let email = EmailBuilder::new()
            .to("alice@example.com")
            .subject("Hello")
            .build();
        assert!(email.is_ok());
    }
    #[test]
    fn missing_to_fails() {
        let email = EmailBuilder::new().subject("Hello").build();
        assert!(email.is_err());
    }
}
```

参考答案用的是括号里的第二种办法：在 `build()` 里检查。逐个看：

- **默认值是自动来的**：`#[derive(Default)]` 让编译器自动写好 `Default` 的实现，给每个字段填上“它那种类型的默认值”。所以 `new()` 里只写了一句 `Self::default()`：三个 `Option<String>` 栏都是 `None`（还没填），`cc` 是空的。
- **填栏目的方法**：`to`、`subject`、`body` 三个方法和上面一样：往盒子里放一个值，再把建造者交回去。`cc` 不一样，它是 `Vec`，所以每调用一次 `.cc(...)`，就往里面追加一个地址。
- **交单时的检查**：`self.to.filter(|s| !s.is_empty())` 是在盒子上再加一道检查：有值时，还要看它是不是空字符串；是空字符串，就当作没填。后面的 `.ok_or("'to' is required")?` 你已经认识了：没填，就带着错误信息离开 `build()`。这正是题目第 3 条说的“空的 `to` 或 `subject` 要拒绝”。
- **两个测试**：`#[cfg(test)] mod tests { ... }` 是测试模块。平常编译、运行程序时，它不参加；跑测试（`cargo test`）时才编译它。`use super::*;` 的意思是“把外面一层的代码都拿进来用”。带 `#[test]` 标记的函数，每个是一个测试；`assert!(条件)` 在条件不成立时，会让测试失败。`valid_email` 把 `to` 和 `subject` 都填了，断言结果是 `Ok`（`is_ok()`）；`missing_to_fails` 只填了 `subject`，断言结果是 `Err`（`is_err()`）。

</details>
</details>

***
