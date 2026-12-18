## 真正的不可变 vs record 的“不可变假象” {#true-immutability-vs-record-illusions}

> **你将学到什么：** 为什么 C# 的 `record` 类型并不是真的不可变（字段还能改，反射还能绕过去），
> Rust 是怎样在编译期就守住真正的不可变的，以及什么时候该用内部可变性（interior mutability）的写法。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **record（记录类型）**：C# 里专门用来装“一份数据”的类型，比如一个人的姓名、年龄。它的属性在创建好以后默认不许再改，所以看上去很“不可变”。
> - **内部可变性（interior mutability）**：别人只是“借来看一看”，你却能改里面的内容。这是 Rust 里一种特别的写法，第 7 章讲智能指针时会细讲。
> - **编译期 / 运行时**：做饭前看菜谱（编译期：程序还没跑，编译器在检查）和真正开火炒菜（运行时：程序正在跑）。

### C# 的 record：一场“不可变”的表演

先打个比方。

> **💡 生活比喻**
> 把 C# 的 record 想成一个档案袋，袋面上印着几格固定栏目：姓名、年龄、爱好。record 的规矩是：栏目一旦填好，就不许涂改。想改年龄？不能动原袋子，只能用 `with` 复印出一个新档案袋，顺手把某一栏改成新的。
>
> 可是“爱好”这一栏里写的并不是爱好清单本身，而是一把钥匙，它通向公共储物柜里的同一本《爱好登记簿》。复印新档案袋时，钥匙也照样配了一把。于是有人拿钥匙在登记簿上添了一行，原来的、改了年龄的、改了名字的这三个档案袋，翻开的都是同一本登记簿，全都能看到这一行。袋面上的栏目确实一个字没改，可袋子里装的东西已经变了。
>
> 对应到程序里：档案袋是 record 对象；固定栏目是 `Name`、`Age` 这些属性；钥匙是 `Hobbies`，它是一个引用，指向同一份 `List<string>`；登记簿就是那个 `List` 里的内容；“复印”是 `with` 表达式。

```csharp
// C# 的 record 看起来不可变，其实留着好几条“后门”
public record Person(string Name, int Age, List<string> Hobbies);

var person = new Person("John", 30, new List<string> { "reading" });

// 下面这几行，看起来都是在创建新的对象：
var older = person with { Age = 31 };  // 新的 record
var renamed = person with { Name = "Jonathan" };  // 新的 record

// 可是引用类型照样能改！
person.Hobbies.Add("gaming");  // 把原来那个也改了！
Console.WriteLine(older.Hobbies.Count);  // 2 —— 改了年龄的那份也受影响！
Console.WriteLine(renamed.Hobbies.Count); // 2 —— 改了名字的那份同样受影响！

// 只能在初始化时赋值的属性（init-only），用反射照样能改
typeof(Person).GetProperty("Age")?.SetValue(person, 25);

// 集合表达式（collection expressions）有帮助，但解决不了根本问题
public record BetterPerson(string Name, int Age, IReadOnlyList<string> Hobbies);

var betterPerson = new BetterPerson("Jane", 25, new List<string> { "painting" });
// 强制转换一下类型，照样能改：
((List<string>)betterPerson.Hobbies).Add("hacking the system");

// 就连号称“不可变”的集合，也不是真的不可变
using System.Collections.Immutable;
public record SafePerson(string Name, int Age, ImmutableList<string> Hobbies);
// 这样写好一些，但要靠大家自觉，而且有性能开销
```

> **📖 名词解释**
> - **`with` 表达式**：`person with { Age = 31 }` 读作“照着 `person` 复制一份，只把 `Age` 改成 31，其余照旧”。它不碰原来的 record，而是造出一个新的。
> - **init-only 属性**：只能在“刚创建”的时候赋值、以后不许再改的属性。上面这种一行写出来的 record，属性默认就是这样。
> - **反射（reflection）**：程序在运行时查看、修改对象内部的一套工具。它不走正门，所以连 init-only 属性也能被它改掉。好比栏目上明明写着“不许涂改”，管理员手里的后门工具却能撬开改掉。
> - **强制类型转换（casting）**：把一个值硬当成另一种类型来用。`(List<string>)x` 就是“把 `x` 当成 `List<string>`”。
> - **`IReadOnlyList`**：只读列表。它只提供“看”的方法，不提供“加”的方法，可它底下装的东西不一定真的改不了。
> - **`ImmutableList`**：名字的意思是“不可变列表”，是 C# 自带的一种集合类型。它不提供直接修改自己的方法：想加东西，得到的是一个新列表。
> - **集合表达式（collection expressions）**：C# 里一种简短的写法，用一对方括号直接列出一个集合，比如 `[1, 2, 3]`。这段代码里实际换用的，是把类型改成 `IReadOnlyList<string>`。

为什么会这样？因为 `with` 复印出来的只是档案袋和上面的栏目，钥匙照样配了一把，登记簿还是同一本。所以 record 守住的只是最上面一层：这种不可变是“浅”的（shallow immutability）。后半段代码试着换集合类型来补救，注释的评价是：先换的 `IReadOnlyList<string>` 有帮助，但解决不了根本问题；再换的 `ImmutableList<string>` 好一些，但要靠团队里每个人都自觉这么写，程序还要多付出一些性能开销。

### Rust：默认就是真正的不可变

再看 Rust 这边，接着上面的比方说。

> **💡 生活比喻**
> 在 Rust 里，`let person = ...`（没写 `mut`）相当于把档案袋连同登记簿一起罩进一个玻璃罩：栏目不能改，隔着罩子往登记簿上添一行也不行。更不一样的是，拦住你的不是程序运行时的保安，而是做饭前看菜谱的那个人——编译器。程序还没跑，这种写法就被判成了编译错误。
>
> 想改？可以，但必须明明白白地写上 `mut`。代码里的做法是先复印一份（`person.clone()`），再在复印件上改，原来的那份不动。
>
> 对应到程序里：玻璃罩是“不可变”这条规矩；看菜谱的人是编译器，它在编译期检查；`person.clone()` 是复印一份；`mut` 是你亲手写下的“这一份可以改”。

```rust
#[derive(Debug, Clone)]
struct Person {
    name: String,
    age: u32,
    hobbies: Vec<String>,
}

let person = Person {
    name: "John".to_string(),
    age: 30,
    hobbies: vec!["reading".to_string()],
};

// 下面这两行根本通不过编译：
// person.age = 31;  // 错误：不能给不可变的字段赋值
// person.hobbies.push("gaming".to_string());  // 错误：不能当成可变的来借用

// 想改，就必须明确写上 'mut'，表示你同意它可变：
let mut older_person = person.clone();
older_person.age = 31;  // 现在一眼就看得出：这是在修改

// 或者用“函数式更新”的写法：
let renamed = Person {
    name: "Jonathan".to_string(),
    ..person  // 其余字段从这里照搬（要按移动语义来算）
};

// 原来的那个保证没被改动（直到它被移动走为止）：
println!("{:?}", person.hobbies);  // 永远是 ["reading"] —— 不可变

// 结构共享：配上高效的不可变数据结构
use std::rc::Rc;

#[derive(Debug, Clone)]
struct EfficientPerson {
    name: String,
    age: u32,
    hobbies: Rc<Vec<String>>,  // 大家共用的、不可变的引用
}

// 造新版本时，高效地共用同一份数据
let person1 = EfficientPerson {
    name: "Alice".to_string(),
    age: 30,
    hobbies: Rc::new(vec!["reading".to_string(), "cycling".to_string()]),
};

let person2 = EfficientPerson {
    name: "Bob".to_string(),
    age: 25,
    hobbies: Rc::clone(&person1.hobbies),  // 共用同一个引用，不做深拷贝
};
```

> **📖 名词解释**
> - **`clone()`**：复印一份，得到一个一模一样的新值，原来的还在。对 `Vec` 这样的类型来说，这是深拷贝：连里面装的元素也照样复制一份。
> - **结构体更新语法**：造一个新的结构体时，只写出要改的字段，其余字段写 `..person`，表示“从 `person` 那里照搬”。注释里说的“函数式更新”，就是这种“不改旧的、只造新的”的思路。
> - **移动（move）**：所有权：每个值都有唯一的主人；主人把它交出去（move）以后，自己就不能再用了。`..person` 搬走的是 `person` 里不能自动复制的字段（这里是 `hobbies`）。第 7 章细讲。
> - **`Rc`**：几个人共用一件东西，上面记着“现在有几人在用”，最后一个走的人负责关灯。`Rc::clone` 只是多记一个使用的人，不复制东西本身。
> - **深拷贝（deep copy）**：连里面装的东西也复制出一份新的，不只是复制一张写着“东西在哪儿”的便条。
> - **结构共享（structural sharing）**：新旧两个值共用没改动过的那部分数据，谁也不用再抄一遍。

和 C# 那边对照一下：record 只守住了档案袋上的栏目，守不住登记簿；Rust 没写 `mut` 的值，从栏目到登记簿一起守住。想改就必须亲手写出 `mut`，于是哪里在改东西，一眼就能看出来。

注释里特意补了一句“直到它被移动走为止”。`..person` 把 `person` 里的 `hobbies` 直接**移动**给了新值 `renamed`，而不是抄一份；被搬走的字段，原主人就不能再用了。所以“原来的那个不变”这条保证，只维持到它被移动走为止。

最后一段换成了 `EfficientPerson`，用的是 `Rc`：`person1` 和 `person2` 的爱好清单是同一份，`Rc::clone` 只是把使用的人数加一，不把清单重抄一遍（不做深拷贝）。新旧版本共用同一份数据，这就是注释里说的**结构共享**。

下面这张图把两边的差别画在一起。两个框，上面是 C# 的 record，下面是 Rust；框里的箭头读作“于是就会引出下一件事”。

```mermaid
graph TD
    subgraph "C# 的 record：只是浅层的不可变"
        CS_RECORD["record Person(...)"]
        CS_WITH["with 表达式"]
        CS_SHALLOW["⚠️ 只有最上面一层不可变"]
        CS_REF_MUT["❌ 引用类型照样能改"]
        CS_REFLECTION["❌ 反射能绕过去"]
        CS_RUNTIME["❌ 运行时冒出意外"]
        CS_DISCIPLINE["😓 全靠团队自觉"]
        
        CS_RECORD --> CS_WITH
        CS_WITH --> CS_SHALLOW
        CS_SHALLOW --> CS_REF_MUT
        CS_RECORD --> CS_REFLECTION
        CS_REF_MUT --> CS_RUNTIME
        CS_RUNTIME --> CS_DISCIPLINE
    end
    
    subgraph "Rust：真正的不可变"
        RUST_STRUCT["struct Person { ... }"]
        RUST_DEFAULT["✅ 默认不可变"]
        RUST_COMPILE["✅ 编译期就把关"]
        RUST_MUT["🔒 必须明确写出 'mut'"]
        RUST_MOVE["🔄 移动语义"]
        RUST_ZERO["⚡ 运行时零开销"]
        RUST_SAFE["🛡️ 内存安全"]
        
        RUST_STRUCT --> RUST_DEFAULT
        RUST_DEFAULT --> RUST_COMPILE
        RUST_COMPILE --> RUST_MUT
        RUST_MUT --> RUST_MOVE
        RUST_MOVE --> RUST_ZERO
        RUST_ZERO --> RUST_SAFE
    end
    
    style CS_REF_MUT fill:#ffcdd2,color:#000
    style CS_REFLECTION fill:#ffcdd2,color:#000
    style CS_RUNTIME fill:#ffcdd2,color:#000
    style RUST_COMPILE fill:#c8e6c9,color:#000
    style RUST_ZERO fill:#c8e6c9,color:#000
    style RUST_SAFE fill:#c8e6c9,color:#000
```

把图翻译成大白话：

- C# 的 record：用 `with` 表达式造新值，可只有最上面一层不可变；引用类型照样能改；反射能绕过去；这些漏洞要到程序跑起来才暴露，是“运行时的意外”；所以只能靠团队自觉。
- Rust：默认不可变；这条规矩在编译期就执行；想改必须明确写出 `mut`；值可以移动；运行时零开销；内存安全。

> **📖 名词解释**
> - **运行时零开销（zero runtime overhead）**：这些检查全在编译期做完了，程序跑起来不用再为它们多花力气。
> - **内存安全（memory safe）**：程序不会去读写不属于自己的内存。

---

## 练习

<details>
<summary><strong>🏋️ 练习：证明它真的不可变</strong>（点击展开）</summary>

一位写 C# 的同事声称，他的 `record` 是不可变的。请把下面这段 C# 代码翻译成 Rust，并解释为什么 Rust 的版本是真正不可变的：

```csharp
public record Config(string Host, int Port, List<string> AllowedOrigins);

var config = new Config("localhost", 8080, new List<string> { "example.com" });
// “不可变”的 record……可是：
config.AllowedOrigins.Add("evil.com"); // 照样能编译通过！因为这个 List 是可变的。
```

这段代码在说什么：`Config` 是一份配置，`Host` 是主机名，`Port` 是端口（一个数字编号），`AllowedOrigins` 是允许放行的来源名单。

1. 写出一个对应的 Rust 结构体，要求它是**真正**不可变的
2. 说明只要试着修改 `allowed_origins`，得到的就是一个**编译错误**
3. 写一个函数：它不做任何修改，而是造出一份改过的副本（换一个新的主机名）

<details>
<summary>🔑 参考答案</summary>

```rust
#[derive(Debug, Clone)]
struct Config {
    host: String,
    port: u16,
    allowed_origins: Vec<String>,
}

impl Config {
    fn with_host(&self, host: impl Into<String>) -> Self {
        Config {
            host: host.into(),
            ..self.clone()
        }
    }
}

fn main() {
    let config = Config {
        host: "localhost".into(),
        port: 8080,
        allowed_origins: vec!["example.com".into()],
    };

    // config.allowed_origins.push("evil.com".into());
    // ❌ 错误：不能把 `config.allowed_origins` 当成可变的来借用

    let production = config.with_host("prod.example.com");
    println!("Dev: {:?}", config);       // 原来的那份没变
    println!("Prod: {:?}", production);  // 新的副本，主机名换成了别的
}
```

答案的思路是“不改旧的，只造新的”。`with_host` 接收一个新的主机名，先调用 `self.clone()` 复制出一份完整的旧配置，再用 `..self.clone()` 把除 `host` 以外的字段从这份副本里搬过来。原来的 `config` 一个字都没动，所以后面还能接着用它。打印出来的 `Dev` 是开发时用的那份，`Prod` 是正式上线用的那份。

> **📖 名词解释**
> - **值树（value tree）**：一个值里面还装着别的值，一层套一层，像一棵倒过来画的树。`config` 是树根；里面的 `allowed_origins`（一个 `Vec`）是树枝；`Vec` 里的每个字符串是叶子。
> - **`&self`**：只读地借用自己：函数只看、不改，也不把这份配置拿走。
> - **`impl Into<String>`**：写在参数位置，意思是“只要能变成 `String` 的东西，都可以传进来”，所以一段普通文字 `"prod.example.com"` 也能直接传（第 11 章细讲）。

**关键洞察**：在 Rust 里，`let config = ...`（没写 `mut`）让 *整棵值树* 都不可变——连嵌套在里面的 `Vec` 也一样。C# 的 record 只让 *引用* 不可变，管不到引用指向的内容。

</details>
</details>

***
