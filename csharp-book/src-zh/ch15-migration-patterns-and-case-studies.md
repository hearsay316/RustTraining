## C# 的常见模式，在 Rust 里怎么写 {#common-c-patterns-in-rust}

> **你将学到什么：** 怎样把 C# 里的仓储模式（Repository pattern）、建造者模式（Builder pattern）、依赖注入（dependency injection）、LINQ 链、Entity Framework 查询和配置模式，翻译成地道的 Rust 写法。
>
> **难度：** 🟡 中级

这一节只做一件事：把你在 C# 里写熟了的几种**模式**，一样一样搬到 Rust 里去。每个小节都一样：先看 C# 的写法，再看 Rust 里对应的写法。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **模式**（pattern）：解决某一类问题时，大家反复用、约定俗成的一种写法。好比一道菜的做法：照着做，省心，别人也看得懂。
> - **地道的写法**（idiomatic）：按 Rust 自己的习惯来写，而不是把 C# 的代码一个词一个词硬翻过来。
> - **仓储模式**（repository pattern）：把“怎样存数据、取数据”包在一个专门的类后面。程序的其他部分只跟它打交道，不操心数据到底放在哪里。
> - **建造者模式**（builder pattern）：先拿一张“点单”，一项一项地填；填完了，再照着点单把东西造出来（第 5 章讲过）。
> - **依赖注入**（dependency injection）：一个对象要用的东西，不由它自己去造，而是别人造好了递给它。
> - **LINQ**（Language Integrated Query，语言集成查询）：C# 自带的一套处理数据的办法，`Where`（筛选）、`Select`（改造）、`OrderBy`（排序）这些方法都算在内。
> - **Entity Framework**：C# 里和数据库打交道的工具，属于 ORM（对象关系映射：把数据库的表和代码里的对象自动对应起来，第 8 章讲过）。
> - **配置模式**（configuration pattern）：程序的各项设置（比如数据库的地址）怎样读取、怎样保管的写法。

```mermaid
graph LR
    subgraph "C# 里的常见写法"
        I["interface IRepo&lt;T&gt;"] --> DI["DI 容器"]
        EX["try / catch"] --> LOG["ILogger"]
        LINQ["LINQ .Where().Select()"] --> LIST["List&lt;T&gt;"]
    end
    subgraph "Rust 里对应的写法"
        TR["trait Repo&lt;T&gt;"] --> GEN["Generic&lt;R: Repo&gt;"]
        RES["Result&lt;T, E&gt; + ?"] --> THISERR["thiserror / anyhow"]
        ITER[".iter().filter().map()"] --> VEC["Vec&lt;T&gt;"]
    end
    I -->|"变成"| TR
    EX -->|"变成"| RES
    LINQ -->|"变成"| ITER

    style TR fill:#c8e6c9,color:#000
    style RES fill:#c8e6c9,color:#000
    style ITER fill:#c8e6c9,color:#000
```

这是一张流程图，从左往右看。左边的大方框是 C# 里常见的写法，右边的大方框是 Rust 里对应的写法；方框里写的都是代码的名字，原样照抄。大方框里面，每个小方框有一条箭头，指向和它搭配着用的东西。最要紧的是中间三条写着“变成”的长箭头：C# 的接口，到 Rust 里变成 trait；C# 的 `try / catch`，到 Rust 里变成 `Result` 加 `?`；C# 的 LINQ，到 Rust 里变成迭代器链。右边三个涂成绿色的小方框，就是这三条箭头的终点。

> **📖 名词解释**
> - **接口**（interface）：C# 里和 trait 很像的东西，只列出“有哪些方法”，不写具体怎么做。trait 是 Rust 的能力清单：规定“会做哪些事”。图里的 `IRepo<T>` 是一个存取 T 这种东西的接口。
> - **泛型**（generic）：带“空格”的代码模板，用的时候把具体类型填进去。图里的 `Generic<R: Repo>` 的意思是：填进空格的类型，必须做到 `Repo` 清单上的事。
> - **`try / catch`**：C# 里处理出错的写法：先试着做（try），出了错就接住（catch）。
> - **`ILogger`**：C# 里记日志用的接口。日志是程序运行时写下的记录。
> - **`Result<T, E>` 和 `?`**：`Result` 表示一次操作的成功（`Ok`）或失败（`Err`）；`?` 的意思是“出了错，就把错误接着往上传”。
> - **`thiserror` 和 `anyhow`**：两个 crate（包），专门帮 Rust 程序处理错误（第 9 章讲过）。

### 仓储模式：把“怎样存数据、取数据”包起来

先打个比方。

> **💡 生活比喻**
> 把程序里的数据想成仓库里的货。你自己不进仓库翻找，而是走到取货窗口，对窗口说：“按编号取一件”“把这一类货全列出来”“存一件进去”。窗口只认这几种请求，不管货堆在哪个仓库、怎样登记。窗口后面换一个办事员，甚至换掉整个仓库，你说话的方式都不用变。
>
> 对应到程序里：窗口贴出来的“服务项目清单”，是 C# 的接口 `IRepository<T>`，也就是 Rust 里的 trait `Repository<T, E>`；窗口后面真正办事的办事员，是 `UserRepository`，它知道怎样和数据库打交道；一件货叫**实体**（entity）；货的编号是 `id`。

```csharp
// C# 的仓储模式
public interface IRepository<T> where T : IEntity
{
    Task<T> GetByIdAsync(int id);
    Task<IEnumerable<T>> GetAllAsync();
    Task<T> AddAsync(T entity);
    Task UpdateAsync(T entity);
    Task DeleteAsync(int id);
}

public class UserRepository : IRepository<User>
{
    private readonly DbContext _context;
    
    public UserRepository(DbContext context)
    {
        _context = context;
    }
    
    public async Task<User> GetByIdAsync(int id)
    {
        return await _context.Users.FindAsync(id);
    }
    
    // ……其余几个方法的实现省略了
}
```

先看 C#。`public interface IRepository<T> where T : IEntity` 定义的就是这张“服务项目清单”。`interface` 说明它是接口：只写方法的名字、参数和返回类型，不写方法体。尖括号里的 `T` 是类型参数，意思是“存的是哪一种东西”；`where T : IEntity` 是约束：`T` 必须是 `IEntity`，也就是“实体”。清单上五个方法的名字都以 `Async` 结尾，返回的都是 `Task`：它们要等一会儿才有结果，比如等数据库回话。

`UserRepository` 是照着清单干活的那个类。`UserRepository : IRepository<User>` 读作“`UserRepository` 做到了 `IRepository` 清单上的事，存的是 `User`”。它没有自己去连数据库，而是在构造函数里收到一个 `DbContext`，存进 `_context`。`GetByIdAsync` 只有一句：请 `_context.Users` 按编号把用户找出来（`FindAsync(id)`），`await` 等它找到，再交出去。其余四个方法，注释里写着省略了。

> **📖 名词解释**
> - **`Task`、`async`、`await`**：C# 里处理“要等一会儿才有结果的事”的写法。`Task<T>` 的意思是“将来会交回一个 T 的一件事”；方法前面的 `async` 说明这个方法里会等；`await` 的意思是“等它有结果，再往下走”。
> - **`DbContext`**：Entity Framework 里专门和数据库打交道的对象。`_context.Users` 指的是数据库里的用户表。
> - **`IEnumerable<T>`**：C# 里“可以一个一个走过去的一串东西”，走一遍就能把每个元素都拿出来。

```rust
// Rust 的仓储模式：用 trait（能力清单）和泛型来写
use async_trait::async_trait;
use std::fmt::Debug;

#[async_trait]
pub trait Repository<T, E> 
where 
    T: Clone + Debug + Send + Sync,
    E: std::error::Error + Send + Sync,
{
    async fn get_by_id(&self, id: u64) -> Result<Option<T>, E>;
    async fn get_all(&self) -> Result<Vec<T>, E>;
    async fn add(&self, entity: T) -> Result<T, E>;
    async fn update(&self, entity: T) -> Result<T, E>;
    async fn delete(&self, id: u64) -> Result<(), E>;
}

#[derive(Debug, Clone)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
}

#[derive(Debug)]
pub enum RepositoryError {
    NotFound(u64),
    DatabaseError(String),
    ValidationError(String),
}

impl std::fmt::Display for RepositoryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RepositoryError::NotFound(id) => write!(f, "Entity with id {} not found", id),
            RepositoryError::DatabaseError(msg) => write!(f, "Database error: {}", msg),
            RepositoryError::ValidationError(msg) => write!(f, "Validation error: {}", msg),
        }
    }
}

impl std::error::Error for RepositoryError {}

pub struct UserRepository {
    // 数据库连接池这些东西，本来该放在这里
}

#[async_trait]
impl Repository<User, RepositoryError> for UserRepository {
    async fn get_by_id(&self, id: u64) -> Result<Option<User>, RepositoryError> {
        // 假装查了一次数据库
        if id == 0 {
            return Ok(None);
        }
        
        Ok(Some(User {
            id,
            name: format!("User {}", id),
            email: format!("user{}@example.com", id),
        }))
    }
    
    async fn get_all(&self) -> Result<Vec<User>, RepositoryError> {
        // 具体实现写在这里
        Ok(vec![])
    }
    
    async fn add(&self, entity: User) -> Result<User, RepositoryError> {
        // 先检查数据合不合法，再往数据库里插入
        if entity.name.is_empty() {
            return Err(RepositoryError::ValidationError("Name cannot be empty".to_string()));
        }
        Ok(entity)
    }
    
    async fn update(&self, entity: User) -> Result<User, RepositoryError> {
        // 具体实现写在这里
        Ok(entity)
    }
    
    async fn delete(&self, id: u64) -> Result<(), RepositoryError> {
        // 具体实现写在这里
        Ok(())
    }
}
```

再看 Rust。“服务项目清单”换成了 trait，方法的名字也改成了 Rust 的习惯写法：全小写，单词之间加下划线。五个方法一一对应：

- `GetByIdAsync(int id)` 对应 `get_by_id(&self, id: u64) -> Result<Option<T>, E>`
- `GetAllAsync()` 对应 `get_all(&self) -> Result<Vec<T>, E>`
- `AddAsync(T entity)` 对应 `add(&self, entity: T) -> Result<T, E>`
- `UpdateAsync(T entity)` 对应 `update(&self, entity: T) -> Result<T, E>`
- `DeleteAsync(int id)` 对应 `delete(&self, id: u64) -> Result<(), E>`

逐样看：

- **两个类型参数**：`Repository<T, E>` 的 `T` 是“存的是哪种东西”，`E` 是“出错时报告哪种错误”。`where` 后面是 trait 约束（第 10 章讲过）：`T` 要会 `Clone`、`Debug`、`Send`、`Sync`；`E` 必须是一种正规的 error 类型（`std::error::Error`）。
- **“没找到”和“出错了”分开说**：`get_by_id` 返回 `Result<Option<T>, E>`。查的时候出了错，是 `Err`；顺利查完但没找到，是 `Ok(None)`；找到了，是 `Ok(Some(...))`。
- **`User` 就是一件货**：`#[derive(Debug, Clone)]` 让编译器自动写好 `Debug` 和 `Clone` 的实现，这样 `User` 才满足对 `T` 提的 `Clone`、`Debug` 这两条要求。
- **`RepositoryError` 是“出错的几种情况”**：一个枚举，三种情况是“没找到”“数据库出错”“数据不合法”。`impl std::fmt::Display for RepositoryError` 规定每种情况显示成什么文字。`impl std::error::Error for RepositoryError {}` 里面是空的，作用只是宣布“它是一种正规的 error 类型”，这样它才满足对 `E` 的要求。
- **`impl Repository<User, RepositoryError> for UserRepository`** 读作“让 `UserRepository` 照着 `Repository` 清单做事，存的是 `User`，出错时报告 `RepositoryError`”。这里的 `UserRepository` 里面是空的，注释说的是：数据库连接池这些东西，本来该放在这里。

这个例子里没有真的数据库。`get_by_id` 只是演示：编号是 0，就回答“没找到”（`Ok(None)`）；否则用 `format!` 拼出一个用户交回去。`add` 会检查名字：名字是空的，就拒绝（`Err(RepositoryError::ValidationError(...))`）。其余三个方法里，注释写着“具体实现写在这里”，都只是占位。

`#[async_trait]` 是什么？在 Rust 的 trait 里写异步方法，有一种常用的办法：用 `async_trait` 这个 crate（包）。写在 trait 和 `impl` 上面的 `#[async_trait]` 是一个宏（会写代码的代码）：它把清单里的 `async fn` 改写成普通的 `fn`，交回一个装在收纳盒里的 Future。这样，异步的方法就能列在清单上了。

> **📖 名词解释**
> - **`Send` 和 `Sync`**：两张和多线程有关的清单。`Send` 的意思是“这个东西可以安全地交给别的线程”；`Sync` 的意思是“这个东西可以安全地让几个线程同时共用”。线程是程序里一条独立干活的流水线，可以想成一个工人。
> - **`Debug` 和 `Clone`**：两张清单。`Debug` 管的是“怎样把自己打印出来给人检查”；`Clone` 管的是“怎样复制一份自己”。
> - **`Display`**：规定“怎样显示成一段文字给人看”的清单，用 `{}` 打印时用的就是它。
> - **`std::error::Error`**：Rust 给“错误类型”定的标准清单。第 9 章的 `thiserror`，帮你自动写好它的实现。
> - **连接池**（connection pool）：事先准备好的一批数据库连接，用的时候拿一条，用完还回去。

### 建造者模式：一项一项填，填好再造

建造者模式第 5 章讲过：先拿一张点单，一项一项地填；填完了，再照着点单把东西造出来。这里的例子是造一个 HTTP 客户端，也就是发网络请求的工具。点单上有三栏：超时时间（等多久算对方没回应）、基础地址（所有请求开头的那段网址）、请求头（随请求一起附带的说明）。

```csharp
// C# 的建造者模式（流式接口：方法一个接一个地链着写）
public class HttpClientBuilder
{
    private TimeSpan? _timeout;
    private string _baseAddress;
    private Dictionary<string, string> _headers = new();
    
    public HttpClientBuilder WithTimeout(TimeSpan timeout)
    {
        _timeout = timeout;
        return this;
    }
    
    public HttpClientBuilder WithBaseAddress(string baseAddress)
    {
        _baseAddress = baseAddress;
        return this;
    }
    
    public HttpClientBuilder WithHeader(string name, string value)
    {
        _headers[name] = value;
        return this;
    }
    
    public HttpClient Build()
    {
        var client = new HttpClient();
        if (_timeout.HasValue)
            client.Timeout = _timeout.Value;
        if (!string.IsNullOrEmpty(_baseAddress))
            client.BaseAddress = new Uri(_baseAddress);
        foreach (var header in _headers)
            client.DefaultRequestHeaders.Add(header.Key, header.Value);
        return client;
    }
}

// 用法
var client = new HttpClientBuilder()
    .WithTimeout(TimeSpan.FromSeconds(30))
    .WithBaseAddress("https://api.example.com")
    .WithHeader("Accept", "application/json")
    .Build();
```

C# 的写法叫**流式接口**（fluent interface）。三个 `With...` 方法只做一件事：往点单上记下你说的那一项，然后 `return this;`，把建造者自己交回去。交回来的还是原来那个对象，所以可以接着往下写：`.WithTimeout(...).WithBaseAddress(...)`，一路连下去。真正造东西的是 `Build()`：它先 `new HttpClient()`，再检查点单：超时时间填了，就设上去；基础地址不是空的，就设上去；请求头一条一条加进去。最后交出造好的客户端。

`TimeSpan?` 是“可能有值、也可能没有”的一段时间，问号表示可以空着，意思和 Rust 的 `Option` 一样。

```rust
// Rust 的建造者模式（消耗型建造者：每个方法都把建造者本身拿走，改完再交回来）
use std::collections::HashMap;
use std::time::Duration;

#[derive(Debug)]
pub struct HttpClient {
    timeout: Duration,
    base_address: String,
    headers: HashMap<String, String>,
}

pub struct HttpClientBuilder {
    timeout: Option<Duration>,
    base_address: Option<String>,
    headers: HashMap<String, String>,
}

impl HttpClientBuilder {
    pub fn new() -> Self {
        HttpClientBuilder {
            timeout: None,
            base_address: None,
            headers: HashMap::new(),
        }
    }
    
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }
    
    pub fn with_base_address<S: Into<String>>(mut self, base_address: S) -> Self {
        self.base_address = Some(base_address.into());
        self
    }
    
    pub fn with_header<K: Into<String>, V: Into<String>>(mut self, name: K, value: V) -> Self {
        self.headers.insert(name.into(), value.into());
        self
    }
    
    pub fn build(self) -> Result<HttpClient, String> {
        let base_address = self.base_address.ok_or("Base address is required")?;
        
        Ok(HttpClient {
            timeout: self.timeout.unwrap_or(Duration::from_secs(30)),
            base_address,
            headers: self.headers,
        })
    }
}

// 用法
let client = HttpClientBuilder::new()
    .with_timeout(Duration::from_secs(30))
    .with_base_address("https://api.example.com")
    .with_header("Accept", "application/json")
    .build()?;

// 另一种写法：常见情况下，用 Default trait 就行
impl Default for HttpClientBuilder {
    fn default() -> Self {
        Self::new()
    }
}
```

Rust 版的点单是 `HttpClientBuilder`，最后要的 HTTP 客户端是 `HttpClient`。有三处值得看。

**第一，可填可不填的两栏，都是 `Option`。** `timeout` 和 `base_address` 的类型是 `Option<Duration>` 和 `Option<String>`：刚拿到点单时都是 `None`（还没填），你填了才变成 `Some(...)`。

**第二，这叫消耗型建造者**（consuming builder）。每个 `with_...` 方法的参数都是 `mut self`：它把建造者本身拿过去，改完再把建造者交回来。和 C# 的 `return this;` 不同，建造者被交出去以后，原来那个变量就不能再用了（所有权已经交出去了），你只能接着用方法交回来的那一份。

**第三，交单的时候要检查。** `build(self)` 的返回类型是 `Result<HttpClient, String>`。`self.base_address.ok_or("Base address is required")?` 的意思是：基础地址这一栏填了，就把值取出来；没填，就带着错误信息离开 `build()`。超时时间没填也不要紧：`self.timeout.unwrap_or(Duration::from_secs(30))` 表示“没填就按 30 秒算”。

另外两处小地方。`with_base_address<S: Into<String>>` 里的 `Into` 是第 11 章讲过的：凡是能变成 `String` 的东西都收，所以 `"https://api.example.com"` 这样的文字可以直接传进去。最后那段 `impl Default for HttpClientBuilder`，让 `HttpClientBuilder::default()` 和 `HttpClientBuilder::new()` 得到一样的点单，这就是注释说的“另一种写法”。

（译注：这段只是片段：“用法”那几行要放进函数里才能编译，而且 `.build()?` 里的 `?` 要求这个函数自己也会交回 `Result`。）

> **📖 名词解释**
> - **`Duration`**：一段时间。`Duration::from_secs(30)` 就是 30 秒。
> - **`HashMap`**：一本“名字 → 值”的对照表，按名字存、按名字取。请求头就存在这里。
> - **`ok_or(...)` 和 `unwrap_or(...)`**：两个开 `Option` 盒子的办法。`ok_or` 是盒子空着就报错；`unwrap_or` 是盒子空着就用括号里的默认值。

***

## C# 概念与 Rust 写法的对照

### 依赖注入 → 构造函数传参 + trait

先打个比方。

> **💡 生活比喻**
> 咖啡店的吧台员干活要用咖啡机。他不用自己上街去买，而是店长排班时替他安排好：谁站吧台，店长就给他配一台。店长手里有一张排班表，写着“要咖啡机的岗位，配哪一种机器”。想换成新机器，只改排班表就行，吧台员什么都不用知道。
>
> 对应到程序里：吧台员是 `UserService`；咖啡机是它要用的 `UserRepository`；店长是 DI 容器；排班表是 `AddScoped` 那两行。到了 Rust 里没有店长：吧台员上班时，由你亲手把咖啡机递到他手上。这就是“构造函数传参”。

> **📖 名词解释**
> - **DI 容器**（DI container）：C# 里专门负责“递东西”的管家。你先登记“谁需要什么”，它造对象的时候，就替你把东西配好。

```csharp
// C# 的写法：靠 DI 容器来分配
services.AddScoped<IUserRepository, UserRepository>();
services.AddScoped<IUserService, UserService>();

public class UserService
{
    private readonly IUserRepository _repository;
    
    public UserService(IUserRepository repository)
    {
        _repository = repository;
    }
}
```

`services.AddScoped<IUserRepository, UserRepository>()` 是往排班表上登记：谁要 `IUserRepository`，就给他一个 `UserRepository`。第二行一样：谁要 `IUserService`，就给他一个 `UserService`。`AddScoped` 里的 Scoped 是一条“用多久”的规矩：每来一个范围（scope，通常是一个网页请求），现造一份；这个范围里，大家都用这一份。

`UserService` 没有自己去 `new` 一个仓库。它只在构造函数里声明“我要一个 `IUserRepository`”，再把递进来的东西存进 `_repository`。造 `UserService` 的人，得先把它要的东西准备好，递进去。标题里的“依赖注入”，说的就是这件事：对象要用的东西，从外面递进来。

```rust
// Rust 的写法：构造函数传参 + trait
pub trait UserRepository {
    async fn find_by_id(&self, id: Uuid) -> Result<Option<User>, Error>;
    async fn save(&self, user: &User) -> Result<(), Error>;
}

pub struct UserService<R> 
where 
    R: UserRepository,
{
    repository: R,
}

impl<R> UserService<R> 
where 
    R: UserRepository,
{
    pub fn new(repository: R) -> Self {
        Self { repository }
    }
    
    pub async fn get_user(&self, id: Uuid) -> Result<Option<User>, Error> {
        self.repository.find_by_id(id).await
    }
}

// 用法
let repository = PostgresUserRepository::new(pool);
let service = UserService::new(repository);
```

Rust 里没有 DI 容器这个“店长”，所以两件事都改由你自己动手做。

**第一，“岗位要求”用 trait 写。** `pub trait UserRepository` 是一张能力清单，上面两件事：按编号找用户（`find_by_id`），保存用户（`save`）。C# 那边，这个要求写在接口 `IUserRepository` 里。

**第二，递东西用 `new`。** `UserService<R>` 是一个泛型结构体，`R` 是类型参数。`where R: UserRepository` 是 trait 约束：`R` 必须做到 `UserRepository` 清单上的事。结构体里只有一个字段 `repository: R`。`new(repository: R)` 收下你递进来的仓库，存进这个字段。这就是标题说的“构造函数传参”（constructor injection）：`new` 在 Rust 里起着构造函数的作用。

用法那两行就是“递咖啡机”：`PostgresUserRepository::new(pool)` 造出一个真正的仓库（Postgres 是一种数据库，`pool` 是连接池）；`UserService::new(repository)` 把它递给 `UserService`。

（译注：这段是片段，`User`、`Uuid`（一种几乎不会重复的编号，C# 里对应 `Guid`）、`Error`、`PostgresUserRepository` 和 `pool` 都没有在这里定义。另外，这里的 trait 直接写了 `async fn`，没有加 `#[async_trait]`。这种写法要较新版本的 Rust 才支持，而且这样的 trait 不能当成 `dyn Trait`（trait 对象，第 10 章讲过）来用。前面仓储模式那一节，用的是 `async_trait` 这个 crate 的写法。）

### LINQ → 迭代器链

先打个比方。

> **💡 生活比喻**
> 第 12 章把 LINQ 和 Rust 迭代器都比作流水线。一批用户放上传送带：先过筛子，只留下成年人；再进加工机，每个人只留下大写的名字；然后排好队；排在最前面的 10 个装进盘子。
>
> 对应到程序里：传送带是迭代器（iterator）；筛子是 `.filter(...)`，加工机是 `.map(...)`，装盘是 `.collect()`。把这几步用点号串成一长条，就是**迭代器链**（iterator chain）。

```csharp
// C# 的 LINQ 查询
var result = users
    .Where(u => u.Age > 18)
    .Select(u => u.Name.ToUpper())
    .OrderBy(name => name)
    .Take(10)
    .ToList();
```

C# 这段是一条 LINQ 链，从上往下读：`.Where(u => u.Age > 18)` 只留下年龄大于 18 的用户；`.Select(u => u.Name.ToUpper())` 把每个用户换成大写的名字；`.OrderBy(name => name)` 按名字排序；`.Take(10)` 只取前 10 个；`.ToList()` 装成一个列表。`=>` 两边的小函数叫 lambda 表达式，用来说明“这一步做什么”。

```rust
// Rust 的写法：迭代器链（零成本！）
let mut result: Vec<String> = users
    .iter()
    .filter(|u| u.age > 18)
    .map(|u| u.name.to_uppercase())
    .collect();
result.sort();
result.truncate(10);

// 或者用 itertools 这个 crate（包），写起来更像 LINQ 的链式写法
use itertools::Itertools;

let result: Vec<String> = users
    .iter()
    .filter(|u| u.age > 18)
    .map(|u| u.name.to_uppercase())
    .sorted()
    .take(10)
    .collect();
```

Rust 这段是一条迭代器链。开头几步和 C# 对得上：`.iter()` 让 `users` 这条传送带开动；`.filter(|u| u.age > 18)` 对应 `Where`；`.map(|u| u.name.to_uppercase())` 对应 `Select`。`.collect()` 对应 `ToList()`，它不知道你要装进什么样的容器，所以前面写明了 `result` 是 `Vec<String>`（一串文字）。竖线里的 `|u| ...` 是闭包，就是 Rust 版的 lambda 表达式。

排序这一步，Rust 标准库的迭代器上没有现成的方法。所以第一种写法先 `collect()` 装盘，再对盘子做两件事：`result.sort()` 就地排序；`result.truncate(10)` 只留前 10 个，其余的丢掉。因为要改盘子里的东西，声明 `result` 时加了 `mut`。

第二种写法借用了 `itertools` 这个 crate：`use itertools::Itertools;` 把它添的方法拿进来用，于是多了一个 `.sorted()`，排序也能写进链里；后面接上 `.take(10)`，整条链看起来更像 LINQ。

注释里的“零成本”，说的是**零成本抽象**：写起来更方便的语法，编译出来的代码和亲手写的高效代码一样快，不多花性能。

> **📖 名词解释**
> - **lambda 表达式**：C# 里可以当值传来传去的一小段代码。`u => u.Age > 18` 读作“给我一个 `u`，我回答它的年龄是不是大于 18”。
> - **闭包**（closure）：Rust 里对应 lambda 的东西：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。
> - **`Vec`**：可以变长的一排格子，用来装一串同类型的值。
> - **`itertools`**：一个 crate，给迭代器添了不少现成的方法。

### Entity Framework → SQLx 加数据库迁移

先打个比方。

> **💡 生活比喻**
> 去档案室查档案，有两种办法。一种是请一位**档案员**：你只说“帮我找邮箱是这个地址的人”，档案室的行话由他替你写，档案也由他去取。另一种是**自己填查询单**：行话你自己写，交到窗口，窗口照着单子去取。办成的是同一件事，区别只在“那句行话由谁来写”。
>
> 对应到程序里：档案员是 C# 的 Entity Framework；行话是 SQL；窗口是 Rust 的 SQLx。

> **📖 名词解释**
> - **Entity Framework（EF）**：C# 的 ORM 库。**ORM**（对象关系映射）是一类工具的统称：把数据库里的表和代码里的对象自动对应起来，你操作对象，它替你去和数据库打交道。
> - **SQL**：和数据库打交道用的语言。
> - **SQLx**：Rust 的一个 crate（包），让你直接写 SQL 去和数据库打交道。
> - **编译期检查的查询（compile-time checked query）**：程序还没运行，就先把 SQL 核对一遍。编译期就是“做饭前看菜谱”的阶段：程序还没跑，检查先做。
> - **数据库迁移（migration）**：数据库里有哪些表、每个表有哪些列，叫表结构。每次要改表结构，就把改动写成一张带编号的“施工单”，按编号顺序执行。换一个环境，照同样的顺序再执行一遍，表结构就一致了。

```csharp
// C# 的写法：Entity Framework
public class ApplicationDbContext : DbContext
{
    public DbSet<User> Users { get; set; }
}

var user = await context.Users
    .Where(u => u.Email == email)
    .FirstOrDefaultAsync();
```

```rust
// Rust 的写法：用 SQLx，查询在编译期就检查过
use sqlx::{PgPool, FromRow};

#[derive(FromRow)]
struct User {
    id: Uuid,
    email: String,
    name: String,
}

// 编译期检查的查询
let user = sqlx::query_as!(
    User,
    "SELECT id, email, name FROM users WHERE email = $1",
    email
)
.fetch_optional(&pool)
.await?;

// 或者用动态查询
let user = sqlx::query_as::<_, User>(
    "SELECT id, email, name FROM users WHERE email = $1"
)
.bind(email)
.fetch_optional(&pool)
.await?;
```

先看 C# 这边。`ApplicationDbContext` 继承了 `DbContext`，这是 Entity Framework 里专门和数据库打交道的类；`DbSet<User> Users` 对应数据库里的 `users` 表。那段查询的意思是：在 `Users` 里筛选（`Where`）邮箱等于 `email` 的用户，取第一个（`FirstOrDefaultAsync`）；一个都没有，就得到 null。`await` 表示等数据库把结果送回来再往下走。

再看 Rust 这边。同一个查询写了两遍，是两种写法。

- `#[derive(FromRow)]` 写在 `struct User` 头上：数据库查出来的一行，自动装进 `User` 的三个字段。`PgPool` 是连接池（pool），也就是一批事先建好、放在那里备用的数据库连接。
- **第一种写法是宏。** `sqlx::query_as!` 名字后面带着 `!`，说明它是宏，也就是“会写代码的代码”。编译的时候，它拿着这条 SQL 去问数据库（这时要能连上数据库，或者用事先存好的离线数据），核对表名、列名写得对不对，查出来的列和 `User` 的字段对不对得上。对不上，程序就编译不过。这就是注释里说的“编译期检查的查询”。
- **第二种写法是函数。** `sqlx::query_as::<_, User>` 不是宏，编译时不检查 SQL，适合要到运行时才定下来的查询，所以注释叫它“动态查询”。`::<_, User>` 是在填空：查出来的每一行都要装进 `User`。

两种写法有几点是一样的。SQL 里的 `$1` 是一个**占位符**（placeholder），真正的邮箱不拼进 SQL 文字里，而是作为参数单独传给数据库：第一种写法直接写 `email`，第二种写法用 `.bind(email)` 绑上去。`.fetch_optional(&pool)` 用连接池执行查询，结果是 `Option<User>`：查到一行就是 `Some`，一行都没有就是 `None`，用不着 null。`.await` 等数据库回应；`?` 表示出了错就把错误交给调用我的人。

### 配置 → config 库

**配置**（configuration）是程序运行要用的各种设置，比如连哪个数据库、用哪个端口。先打个比方。

> **💡 生活比喻**
> 开一家分店，总部先发来一份默认的《开店设置单》。当地要临时改哪一项，不必重写整张单子，贴一张便签就行。开店时先看便签：便签上写了的，就按便签的；没写的，按设置单的。
>
> 对应到程序里：设置单是配置文件；便签是环境变量；两边合起来定下最终的设置，就是合并配置。

> **📖 名词解释**
> - **配置文件（configuration file）**：一个单独的小文件，放着程序的各项设置。想改设置，改这个文件就行，不用改程序代码。
> - **环境变量（environment variable）**：操作系统替每个程序带着的“便签本”，程序一启动就可以去读上面的设置。
> - **`config`**：Rust 的一个 crate，负责从各个“来源”收集设置，再合并成一份。
> - **`serde`**：Rust 的一个 crate，专门做“打包”和“拆包”。把数据打包成文字或字节，叫**序列化**；把文字拆包还原成数据，叫**反序列化**。

```csharp
// C# 的写法：配置
public class AppSettings
{
    public string DatabaseUrl { get; set; }
    public int Port { get; set; }
}

var config = builder.Configuration.Get<AppSettings>();
```

```rust
// Rust 的写法：用 config 库收集配置，再用 serde 拆包
use config::{Config, ConfigError, Environment, File};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct AppSettings {
    database_url: String,
    port: u16,
}

impl AppSettings {
    pub fn new() -> Result<Self, ConfigError> {
        let s = Config::builder()
            .add_source(File::with_name("config/default"))
            .add_source(Environment::with_prefix("APP"))
            .build()?;

        s.try_deserialize()
    }
}

// 用法
let settings = AppSettings::new()?;
```

C# 这边很直接。`AppSettings` 类里列着要用的两项设置：`DatabaseUrl`（数据库地址）和 `Port`（端口）。`builder.Configuration.Get<AppSettings>()` 把配置读出来，装进一个 `AppSettings` 对象。

Rust 这边用了两个 crate，分工是这样的：

- `config` 负责收集。`add_source` 一行加一个来源：先是名叫 `config/default` 的配置文件（`File::with_name("config/default")`，扩展名由库自己去找），再是名字以 `APP` 开头的环境变量（`Environment::with_prefix("APP")`）。`.build()?` 把各处的设置合并成一份，排在后面的来源优先：环境变量里有的设置，就盖过文件里的。
- `serde` 负责拆包。`#[derive(Debug, Deserialize)]` 里的 `Deserialize` 是一张“会拆包”的能力清单；有了它，`s.try_deserialize()` 才能把合并好的设置拆包，装进 `AppSettings` 的两个字段 `database_url` 和 `port`。`Debug` 让这个结构体可以打印出来查看。

还有一处和 C# 不一样：读配置可能失败，所以 `AppSettings::new()` 的返回类型是 `Result<Self, ConfigError>`。成功了，给出设置；失败了，给出一个 `ConfigError`（配置错误）。最后那行 `let settings = AppSettings::new()?;` 就是用法。

---

## 案例研究

**案例研究**（case study）就是拿一个具体的项目，讲清楚三件事：原来是什么样，怎么迁到 Rust，结果怎样。下面是两个案例。

### 案例研究 1：迁移命令行工具（csvtool）

第一个案例，是把一个叫 csvtool 的命令行工具迁移到 Rust。

> **📖 名词解释**
> - **命令行工具（CLI tool）**：不用鼠标点窗口，靠打字输命令来用的程序。C# 里这种程序叫**控制台程序**（console app），在一个只有文字的窗口里运行。
> - **CSV（逗号分隔值）**：一种纯文本的表格格式：一行是一条记录，一行里的各项用逗号隔开。
> - **GC 暂停（GC pause）**：垃圾回收器（GC，C# 里自动回收“没人再用的内存”的清洁工）出来打扫时，程序别的活得先停一停。
> - **模块（module）**：程序里按功能分开的一份份代码，一个大程序由许多模块拼成。

**背景**：一个团队维护着一个 C# 控制台程序 `CsvProcessor`（CSV 处理器）。它读取很大的 CSV 文件，对数据做转换，再把结果写出来。文件大到 500 MB 时，内存占用一下子蹿到 4 GB，GC 暂停还造成了长达 30 秒的卡顿。

**迁移做法**：用 Rust 重写，一共花了 2 周，一次迁移一个模块。

下面这张表是迁移的 6 个步骤，第三列的箭头读作“换成了”。表里最要紧的词是“流式”，先用一个比方说清楚。

> **💡 生活比喻**
> 要从一大箱豆子里挑出坏豆。笨办法是把整箱豆子全倒在桌上，再一颗颗挑：箱子越大，桌子就得越大，桌面上始终堆着整箱豆子。好办法是用一个漏斗：豆子一颗一颗往下漏，你边漏边挑，挑完一颗就装进袋子。桌上任何时刻只有几颗豆子。
>
> 对应到程序里：桌子是内存；整箱倒出来，是把整个文件一次读进内存；漏斗是流式处理，数据一条一条地来，来一条处理一条。

> **📖 名词解释**
> - **流式处理（streaming）**：数据像水流一样一截一截地来，来一截处理一截，不把整个文件一次读进内存。
> - **`CsvHelper` 和 `csv`**：分别是 C# 和 Rust 里读写 CSV 文件的库（Rust 里叫 crate，也就是“包”）。表里的 `Reader` 是 `csv` 的读取器，它能流式地读。
> - **栈上分配（stack-allocated）**：数据放在“栈”上。栈是手边的文具盒，拿取快、空间小、用完即收；仓库（堆）空间大，但要登记、找起来慢一点。
> - **`#[derive(Deserialize)]`**：一行 derive 宏。derive 宏像一项“代办服务”：你在结构体头上写一行，编译器就替你把指定的代码写出来。`Deserialize` 是“会拆包”的能力清单，有了它，`Record` 就能直接从 CSV 文字拆包成一条记录。
> - **LINQ**：C# 自带的一套处理数据的工具。`.Select()` 是“对每一项做变换”，`.Where()` 是“按条件筛选”。Rust 迭代器里对应的两个方法是 `map` 和 `filter`。
> - **`StreamReader` 和 `BufReader<File>`**：分别是 C# 和 Rust 里读文件用的读取器。`BufReader` 带缓冲：先一次读进一大块，再一小份一小份地给你，减少读文件的次数。
> - **`?` 错误传递（error propagation）**：在可能出错的那一步后面写 `?`，意思是“出了错，就把错误交给调用我的人”。
> - **`System.CommandLine` 和 `clap`**：分别是 C# 和 Rust 里解析命令行参数的库。表里的 derive 宏写法，就是在结构体头上写 `#[derive(Parser)]`，让 `clap` 自动生成解析代码。
> - **`Parallel.ForEach` 和 `rayon`**：C# 的 `Parallel.ForEach` 让几个线程同时处理各项数据；`rayon` 是 Rust 里做数据并行的 crate，`.par_iter()` 是并行迭代器。并行，就是几个工人真正同时干活。

| 步骤 | 改了什么 | C# → Rust |
|------|-------------|-----------|
| 1 | 解析 CSV | `CsvHelper` → `csv` crate（带流式处理的 `Reader`） |
| 2 | 数据模型 | `class Record` → `struct Record`（在栈上分配，带 `#[derive(Deserialize)]`） |
| 3 | 数据转换 | LINQ 的 `.Select().Where()` → `.iter().map().filter()` |
| 4 | 文件读写 | `StreamReader` → `BufReader<File>`，用 `?` 传递错误 |
| 5 | 命令行参数 | `System.CommandLine` → `clap`，用 derive 宏 |
| 6 | 并行处理 | `Parallel.ForEach` → `rayon` 的 `.par_iter()` |

**结果**：
- 内存：4 GB → 12 MB（改成了流式处理，不再把整个文件读进内存）
- 速度：处理 500 MB 的文件，45s → 3s
- 可执行文件（executable）的大小：单个 2 MB 的可执行文件，不依赖运行时

**关键教训**：最大的收获并不是 Rust 本身，而是 Rust 的所有权模型*逼着*他们用上了流式设计。在 C# 里，随手一句 `.ToList()` 就能把所有东西装进内存。在 Rust 里，借用检查器自然而然地把他们引向了用 `Iterator`（迭代器）来处理数据的做法。

这句话里有四个词，再对一遍意思：

- **所有权（ownership）**：每个值都有唯一的主人；主人把它交出去（move）以后，自己就不能再用了。这套规矩合起来，就叫所有权模型。
- **`.ToList()`**：LINQ 的一个方法，把一串数据全部收下来，装成一个列表。列表整个放在内存里。
- **借用检查器（borrow checker）**：编译器里专门盯着“借东西的规矩”的那位检查员。你没守规矩，它就报错。
- **`Iterator`（迭代器）**：一条传送带，每次吐出一个元素，直到没有为止。

### 案例研究 2：替换一个微服务（auth-gateway）

第二个案例，是用一个 Rust 写的微服务替换原来的网关服务。

> **📖 名词解释**
> - **微服务（microservice）**：把一个大程序拆成许多各自独立运行的小程序，每个只管一件事，它们之间靠网络互相调用。
> - **网关（gateway）**：请求进来的那道大门，门口有个门卫。**身份验证网关**（authentication gateway）的门卫只管查证件。
> - **JWT（JSON Web Token）**：一张带签名的“通行证”，是一小段文字，写着持有者是谁、能做什么。网关检查签名，就知道通行证是真的还是伪造的。这一步就是 **JWT 验证**（JWT validation）。
> - **限流（rate limiting）**：限制一段时间里放行多少个请求。
> - **后端服务（backend service）**：躲在后面干活、提供功能的程序。用户不直接和它们打交道，请求都先经过网关。
> - **ASP.NET Core**：C# 里用来做网站和网络服务的框架。
> - **req/s**：每秒请求数（requests per second）。10K req/s 就是每秒 1 万个请求。
> - **延迟（latency）**：从提出请求到拿到结果，中间等的那段时间。p50 和 p99 是两种量法，见下面的比方。
> - **GC 尖峰（GC spikes）**：垃圾回收器突然忙起来，让延迟一下子蹿高。

> **💡 生活比喻**
> 把 100 个客人在门口等门卫查证件的时间，从短到长排好队。排在正中间（第 50 位）的那位等了多久，就是 p50，说的是“一般人等多久”；排在第 99 位的那位等了多久，就是 p99，说的是“运气最差的那一小撮人等多久”。门卫要是隔一会儿就停下来打扫（GC 暂停），多数人可能没赶上，可总有几个人正好撞上，等得特别久。p99 看的就是这些人。
>
> 对应到程序里：客人是一个个请求；等门卫的时间是延迟；门卫停下来打扫，是 GC 暂停。

**背景**：一个用 C#（ASP.NET Core）写的身份验证网关，负责给 50 多个后端服务做 JWT 验证和限流。在 10K req/s 的压力下，p99 延迟冲到了 200ms，还伴着 GC 尖峰。

**迁移做法**：换成一个用 Rust 写的服务，用的是 `axum` + `tower`，API 契约保持一模一样。

> **📖 名词解释**
> - **`axum`**：Rust 的一个 crate，用来写网络服务的框架。
> - **`tower`**：Rust 的一个 crate，提供搭中间件用的工具。
> - **中间件（middleware）**：站在“进来的请求”和“处理请求的函数”中间的一道关卡，请求要先经过它。
> - **API 契约（API contract）**：服务对外约定好的规矩：有哪些地址可以访问、发过去什么、返回什么。契约就是双方约好、谁都不能违反的规矩。

```rust
// 之前（C#）：  services.AddAuthentication().AddJwtBearer(...)
// 之后（Rust）：  tower 的中间件层

use axum::{Router, middleware};
use tower::ServiceBuilder;

let app = Router::new()
    .route("/api/*path", any(proxy_handler))
    .layer(
        ServiceBuilder::new()
            .layer(middleware::from_fn(validate_jwt))
            .layer(middleware::from_fn(rate_limit))
    );
```

> **💡 生活比喻**
> 机场。旅客（请求）要登机，不能直接冲到登机口，得按顺序过关：先查证件，再过安检。这样的关卡一道接一道排成的通道，叫中间件管道（middleware pipeline）。ASP.NET Core 里请求走的是这样一条通道；Rust 这边用 `tower` 搭出来的，也是这个样子。
>
> 对应到程序里：旅客是一个个请求；登机口是处理函数 `proxy_handler`；查证件是 `validate_jwt` 这一层；过安检是 `rate_limit` 这一层；把关卡按顺序搭起来的，是 `ServiceBuilder`。

代码从上到下是这样的：

- `Router::new()` 新建一个路由器（router），它按请求的地址决定交给谁处理。`.route("/api/*path", any(proxy_handler))` 是一条路由规则：地址以 `/api/` 开头、后面跟着任意路径的请求，都交给处理函数 `proxy_handler`；`any` 表示不管是哪一种请求方法（GET、POST 这类）都接收。
- `.layer(...)` 给这条路由套上中间件。
- `ServiceBuilder::new()` 是搭中间件用的脚手架；`middleware::from_fn(...)` 把一个现成的函数包成一层中间件。这里套了两层：`validate_jwt`（验证 JWT）和 `rate_limit`（限流）。

下面这张表是新旧两个版本的对比，每一行是一项**指标**（metric），也就是衡量好坏的一个数字。表里的几个词，还有下面四条教训里的几个词，先一起解释。

> **📖 名词解释**
> - **Docker 镜像（Docker image）**：把程序和它运行需要的东西打成的“包装箱”。Docker 是一个工具，能在装了它的机器上把这只箱子原样跑起来。
> - **.NET 运行时（.NET runtime）**：C# 程序运行时必须带着的一套基础程序。
> - **静态二进制文件（static binary）**：程序需要的东西全都已经编进同一个可执行文件里，运行时不依赖机器上另外安装的库。
> - **冷启动（cold start）**：程序从完全没在运行，到启动好、能干活，所花的时间。像冷车点火，得等一会儿。
> - **原位替换件（drop-in replacement）**：不用改旁边任何东西，拔下旧的、插上新的就能用的零件。
> - **热路径（hot path）**：程序里被反复执行、最耗时间的那段路。请求一个接一个都要经过它，所以叫“热”。
> - **瓶颈（bottleneck）**：像瓶子的细脖子：别处再宽，东西也只能一点一点挤过去。
> - **吞吐量（throughput）**：一段时间里能处理完多少请求。**稳态**（steady state）是指服务已经跑顺、进入正常状态之后。
> - **尾部延迟（tail latency）**：最慢的那一部分请求的延迟。p99 是它的一个常用量法。

| 指标 | C#（ASP.NET Core） | Rust（axum） |
|--------|-------------------|-------------|
| p50 延迟 | 5ms | 0.8ms |
| p99 延迟 | 200ms（有 GC 尖峰） | 4ms |
| 内存 | 300 MB | 8 MB |
| Docker 镜像 | 210 MB（.NET 运行时） | 12 MB（静态二进制文件） |
| 冷启动 | 2.1s | 0.05s |

**关键教训**：

1. **保持相同的 API 契约**——客户端不需要任何改动。Rust 服务是一个 drop-in replacement（原位替换件）。
2. **先从热路径下手**——JWT 验证就是瓶颈。哪怕只迁移这一层中间件，也能拿到 80% 的好处。
3. **用 `tower` 中间件**——它照着 ASP.NET Core 的中间件管道模式来，所以 C# 程序员觉得 Rust 这边的架构很眼熟。
4. **p99 延迟的改善**来自消除了 GC 暂停，而不是代码变快了——Rust 在稳态下的吞吐量只快了 2 倍，但正因为没有 GC，尾部延迟变得可以预料了。

---

## 练习

<details>
<summary><strong>🏋️ 练习：迁移一个 C# 服务</strong>（点击展开）</summary>

请把这个 C# 服务改写成地道的 Rust（idiomatic，意思是按 Rust 自己的习惯来写）：

```csharp
public interface IUserService
{
    Task<User?> GetByIdAsync(int id);
    Task<List<User>> SearchAsync(string query);
}

public class UserService : IUserService
{
    private readonly IDatabase _db;
    public UserService(IDatabase db) { _db = db; }

    public async Task<User?> GetByIdAsync(int id)
    {
        try { return await _db.QuerySingleAsync<User>(id); }
        catch (NotFoundException) { return null; }
    }

    public async Task<List<User>> SearchAsync(string query)
    {
        return await _db.QueryAsync<User>($"SELECT * WHERE name LIKE '%{query}%'");
    }
}
```

这段 C# 代码做了什么：

- `IUserService` 是一个**接口**（interface，C# 里和 trait 很像的东西），列了两件事：按 id 找一个用户（`GetByIdAsync`），按关键词搜索用户（`SearchAsync`）。
- `Task` 表示“将来才会做完的事”，前面的 `await` 是“等它做完再往下走”。`User?` 里的问号表示“也可能没有，是 null”。
- `UserService` 实现了这个接口。它保存着一个 `IDatabase` 类型的对象 `_db`，是通过构造函数传进来的。
- `GetByIdAsync` 用了 `try/catch`：查询时要是抛出 `NotFoundException`（“没找到”错误），就返回 null。
- `SearchAsync` 把用户输入的 `query` 直接拼进了 SQL 语句。这里有漏洞，见下面的提示。

**提示**：用一个 trait；用 `Option<User>` 代替 null；用 `Result` 代替 try/catch；再把 SQL 注入漏洞修好。

> **📖 名词解释**
> - **SQL 注入（SQL injection）**：用户输入的内容被直接拼进 SQL 语句。坏人就可以在输入框里写一段 SQL，让它变成语句的一部分，数据库就会照着他的意思执行。
> - **参数化查询（parameterized query）**：SQL 里先留好占位符，用户输入的内容作为参数单独传给数据库。不管输入了什么，数据库都只把它当作“一个值”，不会当成指令。
> - **字符串插值（string interpolation）**：把变量直接拼进字符串里的写法。把用户输入用这种方式拼进 SQL，就会出现 SQL 注入。

> **💡 生活比喻**
> 窗口给你一张白纸，让你写上名字再交上去，工作人员照着纸上的字去办。要是有人在纸上写“张三。另外，把金库打开”，他写的字就被当成了指令。参数化查询相当于窗口给你一张印好的表格：“姓名：________”。横线上不管写什么，都只能是姓名，不会被当成指令。
>
> 对应到程序里：印好的表格是留了占位符的 SQL；横线是占位符（比如 `$1`）；填在横线上的内容是参数。

<details>
<summary>🔑 参考答案</summary>

```rust
use async_trait::async_trait;

#[derive(Debug, Clone)]
struct User { id: i64, name: String }

#[async_trait]
trait Database: Send + Sync {
    async fn get_user(&self, id: i64) -> Result<Option<User>, sqlx::Error>;
    async fn search_users(&self, query: &str) -> Result<Vec<User>, sqlx::Error>;
}

#[async_trait]
trait UserService: Send + Sync {
    async fn get_by_id(&self, id: i64) -> Result<Option<User>, AppError>;
    async fn search(&self, query: &str) -> Result<Vec<User>, AppError>;
}

struct UserServiceImpl<D: Database> {
    db: D,  // 不需要 Arc —— Rust 的所有权会处理好
}

#[async_trait]
impl<D: Database> UserService for UserServiceImpl<D> {
    async fn get_by_id(&self, id: i64) -> Result<Option<User>, AppError> {
        // 用 Option 代替 null；用 Result 代替 try/catch
        Ok(self.db.get_user(id).await?)
    }

    async fn search(&self, query: &str) -> Result<Vec<User>, AppError> {
        // 参数化查询 —— 不会有 SQL 注入！
        // （sqlx 用 $1 这样的占位符，不做字符串插值）
        self.db.search_users(query).await.map_err(Into::into)
    }
}
```

答案里的零件是这样的：

- `#[async_trait]` 来自 `async_trait` 这个 crate，作用是让 trait 里能写 `async fn`（异步函数）。trait 后面的 `Send + Sync` 是两张“保证单”：`Send` 保证这个东西可以放心地交给别的线程（工人），`Sync` 保证几个线程可以同时借用它。
- `trait Database` 是一张能力清单，要求两件事：按 id 找用户、搜索用户。`UserServiceImpl<D: Database>` 是一个泛型结构体：`D` 是填类型的空格，要求填进来的类型实现了 `Database` 这张清单。
- 字段 `db: D` 的意思是，这个结构体就是数据库对象的主人。这就是注释说的“不需要 `Arc`”：`Arc` 是几个人共用一件东西时用的收纳盒，上面记着“现在有几人在用”；这里只有一个主人，用不着它。
- `get_by_id` 里只有一句 `Ok(self.db.get_user(id).await?)`：先等数据库回应（`.await`），出了错就把错误交给调用者（`?`）。没找到用户时，可以给出 `Ok(None)`，不用靠异常来表示“没找到”。
- `search` 里的 `map_err(Into::into)`：成功时原样返回；出错时把错误从 `sqlx::Error` 转换成 `AppError`（答案里没有展示它的定义）。

**和 C# 相比的关键改动**：
- `null` → `Option<User>`（编译期就保证不出空值问题）
- `try/catch` → `Result` + `?`（错误传递写得明明白白）
- 修好了 SQL 注入：用参数化查询，不做字符串插值
- `IDatabase _db` → 泛型 `D: Database`（静态分发，不用装箱）

> **📖 名词解释**
> - **编译期空值安全（compile-time null safety）**：空值（null）的问题在编译期就被拦住。`Option` 是个盒子，你不先看看里面是 `Some` 还是 `None`，编译器就不让你把里面的值取出来。
> - **显式错误传递（explicit error propagation）**：哪里可能出错、错误往哪儿传，都明明白白写在代码里，`?` 就是一个记号。
> - **静态分发（static dispatch）**：编译的时候就定好了调用哪段代码。泛型写法 `D: Database` 属于这一种：编译器为每一种实际填进来的 `D` 各准备一份专用代码，调用时不用再查。
> - **装箱（boxing）**：这里指把具体类型包进 `Box<dyn Database>` 这样的收纳盒，存到堆上；调用时才去查它到底是哪种类型，那叫动态分发。

</details>
</details>

***
