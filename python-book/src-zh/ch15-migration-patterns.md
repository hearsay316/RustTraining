## Python 的常见写法，在 Rust 里怎么写 {#common-python-patterns-in-rust}

> **你将学到什么：** 怎样把 Python 的 dict 换成 struct、class 换成 struct 加 impl、列表推导式换成迭代器链，
> 装饰器换成 trait、上下文管理器换成 `Drop`/RAII；还有几个必用的 crate，以及一套逐步采用 Rust 的策略。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **struct（结构体）和 `impl` 块**：struct 是一张登记表，表上的每一栏都有名字；`impl` 块是使用说明，写着这张表能办的事。Python 把数据和方法都写在 class（类）里，Rust 把它们分开写。
> - **列表推导式（list comprehension）**：Python 里用一行“从一个列表造出另一个列表”的写法。
> - **迭代器链（iterator chain）**：迭代器是一条传送带，每次吐出一个元素。把几个迭代器首尾相接，像流水线上一道接一道的工序，就是迭代器链。
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。一个类型把清单上的事都做到了，就叫“实现了这个 trait”。
> - **装饰器（decorator）**：Python 里写在函数定义上方、以 `@` 开头的那一行。它接手下面这个函数，加工一下，再交还给你。
> - **上下文管理器（context manager）**：能跟在 `with` 后面用的对象，进入 `with` 块时做一件事，离开时再做一件事，常用来“用完自动收拾”。
> - **`Drop` 和 RAII**：`Drop` 是一张“扔掉东西之前要做的事”的清单。RAII 是 Rust 的一条规矩：把一份资源交给一个值看管，这个值一消失，资源就自动收拾好。
> - **crate（包）**：一个“包”——一整个程序，或者一个库。
> - **逐步采用（incremental adoption）**：不用一口气把整个项目改完，而是一小块一小块地把 Rust 加进已有的项目。

### 字典（dict）→ 结构体（struct）

先打个比方。

> **💡 生活比喻**
> Python 的 dict 像一个布做的收纳袋：想装什么就塞什么，每样东西挂一个小标签（键），找的时候按标签翻。袋子不规定必须装哪几样，也不规定每样是什么种类——今天放数字 30，明天换成文字“三十”，也没人拦你。
>
> Rust 的 struct 像一个印好格子的收纳盒：有几格、每格贴什么标签、每格只放哪一类东西，都是事先定好的。往“年龄”那一格塞一段文字？检查员（编译器）当场就拦下来。
>
> 对应到程序里：标签是字段（field）名；“这一格只放哪一类东西”是字段的类型。

```python
# Python — dict as data container (very common)
user = {
    "name": "Alice",
    "age": 30,
    "email": "alice@example.com",
    "active": True,
}
print(user["name"])
```

这段 Python 代码把一位用户的信息装进一个 dict：姓名、年龄、邮箱，还有 `active`（是不是活跃用户），然后打印出姓名。注释的意思是：在 Python 里，拿 dict 当装数据的容器，是非常常见的做法。

换成 Rust 的写法：

```rust
// Rust —— 用带字段名的 struct（结构体）
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct User {
    name: String,
    age: i32,
    email: String,
    active: bool,
}

let user = User {
    name: "Alice".into(),
    age: 30,
    email: "alice@example.com".into(),
    active: true,
};
println!("{}", user.name);
```

struct 的每一栏叫作**字段**（field）。和 dict 相比，它多做了两件事：

- 每个字段的类型都写明了：`name` 和 `email` 是 `String`，`age` 是 `i32`（整数），`active` 是 `bool`（真或假）。
- struct 上方的 `#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]` 是一个**派生宏**（derive macro）：你列出想让结构体具备哪些能力，编译器就替你写好。这里是四种：`Debug`（能按调试格式打印）、`Clone`（能复制一份），还有 `serde` 这个 crate 提供的 `Serialize` 和 `Deserialize`（能序列化，也就是打包成文字；也能反序列化，也就是拆包还原）。

> **📖 名词解释**
> - **`String`**：Rust 里自己拥有一段文字的类型。代码里的 `"Alice".into()` 是类型转换：`"Alice"` 原本是一段借来的文字，而 `name` 字段要求的是 `String`，所以用 `.into()` 转过去（第 11 章讲过 `Into`）。
> - **`serde`**：Rust 的一个 crate（包），专门负责序列化和反序列化。

### 上下文管理器（context manager）→ RAII（Drop）

先打个比方。

> **💡 生活比喻**
> 你向朋友借了一本书，约好离开房间时必须还。Python 的办法是：你在门上贴一张“出门前还书”的便签，每次离开都靠它提醒你去还。Rust 的办法像给书施了魔法：你一走出房间，书自己就飞回朋友手里，谁都不用惦记，也不可能忘。
>
> 对应到程序里：书是打开的文件；走出房间，是变量出了作用域；门上的便签，是 Python 的 `__exit__` 方法；书自己飞回去，是 Rust 的 `Drop` trait 自动运行，这条规矩叫 RAII。

```python
# Python — context manager for resource cleanup
class FileManager:
    def __init__(self, path):
        self.file = open(path, 'w')

    def __enter__(self):
        return self.file

    def __exit__(self, *args):
        self.file.close()

with FileManager("output.txt") as f:
    f.write("hello")
# File automatically closed when exiting `with`
```

这段 Python 代码自己写了一个上下文管理器类 `FileManager`。创建它时，`__init__` 按“写入”的模式打开文件；进入 `with` 时，`__enter__` 把打开的文件交给 `f`；离开 `with` 时，`__exit__` 把文件关掉。注释的意思是：Python——用上下文管理器来清理资源；退出 `with` 时，文件自动关闭。

Rust 这边用不着 `with`：

```rust
// Rust —— RAII：值出了作用域，Drop trait 就会运行
use std::fs::File;
use std::io::Write;

fn write_file() -> std::io::Result<()> {
    let mut file = File::create("output.txt")?;
    file.write_all(b"hello")?;
    Ok(())
    // `file` 出了作用域，文件就自动关闭
    // 用不着 `with` —— RAII 全包了！
}
```

函数 `write_file` 做的事一样：新建 `output.txt`，往里写入 `hello`，最后交回 `Ok(())`，表示成功、什么结果都不带。行末的 `?` 表示：这一步出了错，就把错误交回给调用者。

`Drop` 的规矩是：一个值被扔掉之前，先运行它的 `Drop` 实现。`File` 已经写好了这一步，就是“关掉文件”。函数一结束，`file` 就出了作用域，被扔掉，文件随之关闭。所以你不用写 `with`，也没有“忘了关文件”这回事。

> **📖 名词解释**
> - **作用域（scope）**：一对花括号 `{ }` 里面的范围。出了右花括号，里面定义的变量就不能再用了。
> - **`Drop` trait**：一张“扔掉东西之前要做的事”的清单。一个类型照着它做（实现了它），Rust 就会在它的值被扔掉时自动照做。RAII 就是靠它做到的。
> - **`b"hello"`**：一串字节，也就是把文字 `hello` 按字节写进文件。

### 装饰器（decorator）→ 高阶函数或宏

先打个比方。

> **💡 生活比喻**
> 你把一件东西送到礼品店，请它包上一层包装纸。东西还是原来那件东西，可是现在你每次用它，都先经过这层包装；包装还可以顺手做点自己的事，比如记下开封的时间。Python 的装饰器就是替你自动包这一层的 `@` 写法。Rust 没有 `@` 这种写法：要么把东西亲手交给店员（把函数当参数，传给另一个函数去包），要么用宏在编译之前替你生成包装。
>
> 对应到程序里：被包的东西是原函数；包装纸是“包装函数”（wrapper）；礼品店是高阶函数或宏。

```python
# Python — decorator for timing
import functools, time

def timed(func):
    @functools.wraps(func)
    def wrapper(*args, **kwargs):
        start = time.perf_counter()
        result = func(*args, **kwargs)
        elapsed = time.perf_counter() - start
        print(f"{func.__name__} took {elapsed:.4f}s")
        return result
    return wrapper

@timed
def slow_function():
    time.sleep(1)
```

这段 Python 代码写了一个用来计时的装饰器 `timed`。它接手原函数 `func`，交还一个新函数 `wrapper`：`wrapper` 先记下开始时间，调用原函数，算出一共花了多少秒，打印“函数名 took 秒数s”，再把结果交回去。把 `@timed` 贴在 `slow_function` 上面以后，调用 `slow_function()` 就会打印它花的时间（它故意睡 1 秒）。注释的意思是：Python——用来计时的装饰器。

> **📖 名词解释**
> - **高阶函数（higher-order function）**：把函数当参数传给别的函数，或者交回一个函数的函数。
> - **包装函数（wrapper function）**：套在原函数外面、先做点事再调用原函数的那一层。
> - **宏（macro）**：会写代码的代码，像印章：编译之前替你盖出一模一样的一段代码。

Rust 没有 `@` 装饰器，改用一个高阶函数：

```rust
// Rust —— 没有装饰器，改用包装函数或宏
use std::time::Instant;

fn timed<F, R>(name: &str, f: F) -> R
where
    F: FnOnce() -> R,
{
    let start = Instant::now();
    let result = f();
    println!("{} took {:.4?}", name, start.elapsed());
    result
}

// 用法：
let result = timed("slow_function", || {
    std::thread::sleep(std::time::Duration::from_secs(1));
    42
});
```

思路一样，只是要你自己把函数交过去。`timed` 接收一个名字和一个函数 `f`：记下开始时间，调用 `f()`，打印花了多久，再把结果交回去。用法那一段传进去的是一个**闭包**——一个可以存起来、以后再调用的小函数。这个闭包睡 1 秒，然后交出 42。

> **📖 名词解释**
> - **`fn timed<F, R>(...)`**：`<F, R>` 是两个“空格”（泛型）：`F` 是传进来的函数的类型，`R` 是它交回的结果的类型。这样，任何“不带参数、交回某种结果”的函数或闭包都能拿来计时。
> - **`where F: FnOnce() -> R`**：trait 约束（trait bound），写在空格旁边的条件：“填进 `F` 的类型，必须能不带参数地调用，并且交回 `R`”。`FnOnce` 是第 12 章讲过的三张能力清单（`Fn`、`FnMut`、`FnOnce`）里最宽松的一张：对闭包怎样用捕获来的变量不做限制，代价是只能调用一次。
> - **`Instant::now()` 和 `start.elapsed()`**：记下现在的时刻；算出从那时到现在过了多久。`{:.4?}` 把这段时长按调试格式打印，保留 4 位小数。

### 迭代器流水线（数据处理）

先打个比方。

> **💡 生活比喻**
> 一条传送带把一箱销售记录一张一张往前送，中途站着几个工人。第一个只放行“金额超过 100”的记录；第二个按地区往几个桶里丢小石子，一条记录丢一颗；最后一个人数一数哪些桶的石子最多，挑出前 5 名交上来。
>
> 对应到程序里：传送带是迭代器，一道接一道的工序是迭代器链。

```python
# Python — chain of transformations
import csv
from collections import Counter

def analyze_sales(filename):
    with open(filename) as f:
        reader = csv.DictReader(f)
        sales = [
            row for row in reader
            if float(row["amount"]) > 100
        ]
    by_region = Counter(sale["region"] for sale in sales)
    top_regions = by_region.most_common(5)
    return top_regions
```

这段 Python 代码读一个销售记录文件，做了三步。文件是 CSV 格式：一种表格式的文本文件，每一行是一条记录，列与列之间用逗号隔开。

1. 用列表推导式，只留下金额（`amount`）大于 100 的记录。
2. 用 `Counter` 按地区（`region`）计数：每个地区有几条记录。
3. `most_common(5)` 取出数量最多的前 5 个地区，作为结果交回。

注释的意思是：Python——一串接一串的转换步骤。

换成 Rust 的写法：

```rust
// Rust —— 类型严格的迭代器链
use std::collections::HashMap;

#[derive(Debug, serde::Deserialize)]
struct Sale {
    region: String,
    amount: f64,
}

fn analyze_sales(filename: &str) -> Vec<(String, usize)> {
    let data = std::fs::read_to_string(filename).unwrap();
    let mut reader = csv::Reader::from_reader(data.as_bytes());

    let mut by_region: HashMap<String, usize> = HashMap::new();
    for sale in reader.deserialize::<Sale>().flatten() {
        if sale.amount > 100.0 {
            *by_region.entry(sale.region).or_insert(0) += 1;
        }
    }

    let mut top: Vec<_> = by_region.into_iter().collect();
    top.sort_by(|a, b| b.1.cmp(&a.1));
    top.truncate(5);
    top
}
```

这个函数做的是同一件事，分四段看：

- `struct Sale` 规定了一条销售记录长什么样：一个地区名和一个金额。上方的派生宏里有 `serde::Deserialize`，所以每行文字都能直接“拆包”成一个 `Sale`。
- `read_to_string(filename).unwrap()` 把整个文件读成一段文字，交给 `csv` 这个 crate 的读取器。
- `reader.deserialize::<Sale>()` 是一个迭代器，每次吐出一行记录转成的 `Sale`；`.flatten()` 跳过转换失败的行。后面的 `for` 循环只看金额大于 100 的记录，按地区计数。`by_region.entry(sale.region).or_insert(0)` 读作：“这个地区在表里，就把它的计数取出来；不在，就先放入 0”，然后加上 1。
- 最后把表变成一个列表，每一项是“（地区， 计数）”这样的一对值。`sort_by` 按计数从大到小排，`truncate(5)` 只留前 5 个。

> **📖 名词解释**
> - **`HashMap`**：Rust 的“字典”，也就是这里按地区计数的表，按一个键找出对应的值。
> - **`.unwrap()`**：从 `Result` 盒子里取出成功的值；要是里面装的是错误，程序就当场报错停下。

### 全局配置 / 单例

先打个比方。

> **💡 生活比喻**
> 全班同学都想看课程表。与其每人复印一份，不如在墙上贴一张，谁想看，抬头看到的都是同一张。而且它不用一开学就贴好：第一个来问的人到了，才打印出来贴上，以后所有人看的都是这一张。
>
> 对应到程序里：墙上的课程表是配置对象（单例）；第一个来问时才打印，是“懒加载”——第一次用到时才去读配置文件。

```python
# Python — module-level singleton (common pattern)
# config.py
import json

class Config:
    _instance = None

    def __new__(cls):
        if cls._instance is None:
            cls._instance = super().__new__(cls)
            with open("config.json") as f:
                cls._instance.data = json.load(f)
        return cls._instance

config = Config()  # Module-level singleton
```

这段 Python 代码把配置做成了一个全局只有一份的对象。注释的意思是：Python——模块级的单例（常见写法）；这个文件叫 `config.py`；最后一行写的是“模块级单例”。做法是改写 `__new__`：第一次创建 `Config()` 时才真正造出对象，并打开 `config.json` 把配置读进来；以后再创建，都把那个对象原样交回来。

换成 Rust 的写法：

```rust
// Rust —— 用 OnceLock 做懒加载的静态初始化（Rust 1.70+）
use std::sync::OnceLock;
use serde_json::Value;

static CONFIG: OnceLock<Value> = OnceLock::new();

fn get_config() -> &'static Value {
    CONFIG.get_or_init(|| {
        let data = std::fs::read_to_string("config.json")
            .expect("Failed to read config");
        serde_json::from_str(&data)
            .expect("Failed to parse config")
    })
}

// 在任何地方都可以这样用：
let db_host = get_config()["database"]["host"].as_str().unwrap();
```

注释的意思是：Rust——用 `OnceLock` 做“懒”的静态初始化，需要 Rust 1.70 或更新的版本；最后一行写的是“在任何地方都可以这样用”。

- `static CONFIG: OnceLock<Value> = OnceLock::new();` 造了一个程序级的收纳盒。`OnceLock` 是这样一种盒子：一开始是空的，而且只能往里放一次东西。
- `get_config()` 调用 `get_or_init`：“盒子里已经有东西，就把它交出来；还没有，就先运行后面那个闭包，把闭包交回的结果放进去”。闭包里读 `config.json`，再解析成 JSON 值。所以配置文件只在第一次用到时读一次。
- 两处 `.expect("...")` 的意思是：读文件或解析出了错，就用括号里那句英文当报错信息，让程序停下来。
- 最后那行是用法：取出配置里 `database` 下面的 `host`，当成一段文字。`get_config()` 交回的类型是 `&'static Value`，`'static` 表示这份引用在程序运行的整个期间都有效，因为 `CONFIG` 一直都在。

> **📖 名词解释**
> - **单例（singleton）**：整个程序里只有一个的对象，谁要用的都是同一个。
> - **懒加载（lazy initialization）**：不提前准备，等到第一次用的时候才创建。
> - **静态变量（`static`）**：在程序运行的整个期间都在、程序的很多地方都能看到的变量。
> - **JSON 和 `Value`**：JSON 是一种用文字写数据的格式，把数据写成“键值对”和列表的样子。`serde_json` 是处理 JSON 的 crate；`Value` 是它里面的一种类型，JSON 里的任何一种值都能用它来装。`serde_json::from_str(&data)` 把一段 JSON 文字解析成 `Value`。

***

## Python 开发者必用的 crate

下面四张表是查找表。每一行的第一列是要做的事，第二列是 Python 里常用的库，第三列是 Rust 里对应的 crate，第四列是一句说明。

### 数据处理和序列化

| 要做的事 | Python | Rust 的 crate | 说明 |
|------|--------|-----------|-------|
| JSON | `json` | `serde_json` | 类型安全的序列化 |
| CSV | `csv`、`pandas` | `csv` | 流式处理，内存占用低 |
| YAML | `pyyaml` | `serde_yaml` | 配置文件 |
| TOML | `tomllib` | `toml` | 配置文件 |
| 数据校验 | `pydantic` | `serde` + 自定义 | 编译期校验 |
| 日期 / 时间 | `datetime` | `chrono` | 完整支持时区 |
| 正则表达式 | `re` | `regex` | 非常快 |
| UUID | `uuid` | `uuid` | 概念一样 |

> **📖 名词解释**（上面这张表里的词）
> - **类型安全的序列化**：打包和还原时，数据装进哪种类型是写明白的，由编译器检查。
> - **CSV**：一种表格式的文本文件，每一行是一条记录，列与列之间用逗号隔开。`pandas` 是 Python 里做数据分析的库。“流式处理，内存占用低”是说：文件不是一口气全读进内存，而是读一行、处理一行。
> - **YAML 和 TOML**：另外两种常用来写配置文件的文字格式。`Cargo.toml` 就是 TOML 格式。
> - **数据校验（data validation）**：检查数据合不合要求。`pydantic` 是 Python 里做数据校验的库。“编译期校验”是说：数据该有哪些栏目、每栏是什么类型，都事先写在代码里，由编译器在编译期检查。“自定义”（custom）是说，更细的规矩要你自己写代码检查。
> - **时区**：地球上不同地方用的钟不一样，这就是时区。
> - **正则表达式（regex）**：一种描述“文字长什么样”的式子，比如“以 1 开头的 11 位数字”，常用来在文字里查找和匹配。
> - **UUID**：通用唯一识别码：一串很长、几乎不会重复的编号，常用来给东西分配互不相同的“身份证号”。

### Web 和网络

| 要做的事 | Python | Rust 的 crate | 说明 |
|------|--------|-----------|-------|
| HTTP 客户端 | `requests` | `reqwest` | 异步优先 |
| Web 框架 | `FastAPI`/`Flask` | `axum` / `actix-web` | 非常快 |
| WebSocket | `websockets` | `tokio-tungstenite` | 异步 |
| gRPC | `grpcio` | `tonic` | 完整支持 |
| 数据库（SQL） | `sqlalchemy` | `sqlx` / `diesel` | 编译期检查 SQL |
| Redis | `redis-py` | `redis` | 支持异步 |

> **📖 名词解释**（上面这张表里的词）
> - **HTTP 客户端（client）**：HTTP 是浏览器和网页服务器之间说话用的规矩。HTTP 客户端是“替你去访问网页、把结果拿回来”的程序。“异步优先”是说它一开始就是按异步的思路设计的（异步：发起一件事之后不站在原地干等，等它有结果了再回来处理）。
> - **Web 框架（framework）**：帮你写网站服务器程序的半成品。你只要写“收到这样的请求就这样回答”，收发请求这类杂事它包了。
> - **WebSocket**：让浏览器和服务器之间一直连着一条线，两边随时可以互发消息，不像普通网页那样一问一答就结束。
> - **gRPC**：一种让两个程序隔着网络互相调用函数的规矩。
> - **数据库（SQL）**：SQL 是跟数据库说话用的语言。“编译期检查 SQL”是说：SQL 语句写得对不对，在编译的时候就能查出来，不用等程序跑起来。
> - **Redis**：一种把数据放在内存里、读写特别快的数据库。

### 命令行和系统

| 要做的事 | Python | Rust 的 crate | 说明 |
|------|--------|-----------|-------|
| 命令行参数 | `argparse`/`click` | `clap` | 派生宏 |
| 彩色输出 | `colorama` | `colored` | 终端里的颜色 |
| 进度条 | `tqdm` | `indicatif` | 体验一样 |
| 盯着文件变化 | `watchdog` | `notify` | 跨平台 |
| 记日志 | `logging` | `tracing` | 结构化的，为异步准备好了 |
| 环境变量 | `os.environ` | `std::env` + `dotenvy` | 支持 `.env` 文件 |
| 子进程 | `subprocess` | `std::process::Command` | 内置 |
| 临时文件 | `tempfile` | `tempfile` | 名字一样！ |

> **📖 名词解释**（上面这张表里的词）
> - **命令行参数（CLI args）**：在文字窗口里运行程序时，跟在程序名后面写的内容。“派生宏”是说：你只要在一个 struct 上贴好 `#[derive(...)]` 标签、写明有哪些参数，`clap` 就自动生成读参数的代码。
> - **进度条（progress bar）**：下载或处理东西时那条“完成了百分之多少”的横条。“体验一样”说的是 UX（用户体验，user experience）一样。
> - **盯着文件变化（file watching）**：程序一直留意着某个文件夹，里面的文件一被修改，它就知道。“跨平台”是说 Windows、Linux、macOS 上都能用。
> - **记日志（logging）**：程序运行时把自己做过的事记下来，出了问题好回头查。“结构化的”是说每条日志都带着规整的字段（比如时间、事件名），方便程序去查；“为异步准备好了”是说它能配合异步代码使用。
> - **环境变量（environment variable）**：操作系统交给程序的一组“名字=值”设置，程序启动时能读到。`.env` 文件是把这类设置一行写一条的文件，`dotenvy` 这个 crate 负责把它读进来。
> - **子进程（subprocess）**：你的程序启动起来的另一个程序。“内置”是说它已经在 Rust 的标准库里，不用另外安装。
> - **临时文件（temp file）**：用完就删的文件。

### 测试

| 要做的事 | Python | Rust 的 crate | 说明 |
|------|--------|-----------|-------|
| 测试框架 | `pytest` | 内置 + `rstest` | `cargo test` |
| mock 测试 | `unittest.mock` | `mockall` | 基于 trait |
| 属性测试 | `hypothesis` | `proptest` | API 相似 |
| 快照测试 | `syrupy` | `insta` | 快照需要人工确认 |
| 基准测试 | `pytest-benchmark` | `criterion` | 用统计方法 |
| 代码覆盖率 | `coverage.py` | `cargo-tarpaulin` | 基于 LLVM |

> **📖 名词解释**（上面这张表里的词）
> - **测试框架**：帮你写测试、跑测试、报告哪些通过哪些没通过的工具。Rust 自带测试功能（“内置”），用 `cargo test` 来运行；`rstest` 是一个额外的 crate，第 14 章用它做过参数化测试。
> - **mock 测试**：测试的时候用一个“替身”顶替真实的对象（第 14 章讲过）。“基于 trait”是说：在 Rust 里，替身是照着 trait（能力清单）做出来的。
> - **属性测试（property testing）**：不写一个个具体的例子，而是写一条“对所有输入都应该成立”的规律（属性），让工具自动生成很多随机输入去试。
> - **API**：一个库（或程序）提供给别人的“服务窗口”：照约定的写法去调用，它就交回结果。“API 相似”是说两个库的写法很像。
> - **快照测试（snapshot testing）**：把程序的一次输出“拍张照”存下来，以后每次测试都和这张照片比，不一样就告诉你。“快照需要人工确认”是说：新拍的照片，或者照片变了，都要由人看一眼、点头同意，才算数。
> - **基准测试（benchmarking）**：给程序计时的测试，看它跑得有多快。“用统计方法”是说：不只跑一次看时间，而是跑很多次再做统计，结果更可靠。
> - **代码覆盖率（code coverage）**：测试跑完以后，程序的代码有多大比例被真正执行过。LLVM 是 Rust 编译器背后的一套工具，负责把代码变成机器能执行的指令；“基于 LLVM”是说这个工具建立在它之上。

***

## 逐步采用 Rust 的策略 {#incremental-adoption-strategy}

这一部分讲的是：怎样把 Rust 用到一个已经在跑的 Python 项目里。办法不是一口气全部重写，而是照着下面的流程图，一小步一小步地来。

先打个比方。

> **💡 生活比喻**
> 一条老路，车走得慢。先派人去看堵在哪里，发现是一个只有一条通道的收费站。不用把整条路推倒重修：先在收费站旁边多开几条通道，出入口还留在原来的位置，车照原来的路线走。一段一段地修，每修好一段，路就快一点。最后再合计：剩下的旧路，值不值得全部重修？值得就全修；不值得，就新路旧路一起用。
>
> 对应到程序里：路是你的 Python 项目；收费站是热点，也就是程序里花费时间最多的那一小段代码；派人去看堵在哪里，是性能分析；多开通道，是把热点函数换成 Rust；出入口位置不变，是 Python 那边的调用方式不变。

```mermaid
flowchart TB
    A["1️⃣ 给 Python 做性能分析<br/>（找出热点）"] --> B["2️⃣ 写 Rust 扩展<br/>（PyO3 + maturin）"]
    B --> C["3️⃣ 把 Python 调用换成 Rust 调用<br/>（API 不变）"]
    C --> D["4️⃣ 逐步扩大范围<br/>（换更多函数）"]
    D --> E{"整个程序全部重写成 Rust<br/>值得吗？"}
    E -->|值得| F["纯 Rust🦀"]
    E -->|不值得| G["Python 和 Rust 混着用🐍+🦀"]
    style A fill:#ffeeba
    style B fill:#fff3cd
    style C fill:#d4edda
    style D fill:#d4edda
    style F fill:#c3e6cb
    style G fill:#c3e6cb
```

把图翻译成大白话。这是一张**流程图**（flowchart）：方框是一步要做的事，菱形是要你判断的问题，箭头是“接下来去哪一步”，从上往下看。

1. 给 Python 程序做性能分析，找出热点。
2. 写一个 Rust 扩展（用 PyO3 和 maturin）。
3. 把 Python 里的调用换成调用 Rust（API 不变）。
4. 逐步扩大范围（换掉更多函数）。
5. 判断：整个程序全部重写成 Rust，值得吗？值得（图里的 Yes）→ 做成纯 Rust；不值得（No）→ Python 和 Rust 混着用（hybrid 就是“混合”的意思）。

> **📖 名词解释**
> - **性能分析（profiling）**：测量程序的各个部分各花了多少时间，找出慢在哪里。
> - **Rust 扩展（extension）**：用 Rust 写出来、专门给 Python 用的一块功能，Python 用 `import` 就能把它拿进来。PyO3 是 Python 和 Rust 之间的桥；maturin 是一个构建工具，专门用来编译 Rust 扩展。第 14 章讲过。

> 📌 **另请参阅**：[第 14 章 — 不安全的 Rust 和 FFI](ch14-unsafe-rust-and-ffi.md) 讲了 PyO3 绑定需要的底层 FFI 细节。绑定（binding）是让两种语言的代码接上头的那层代码。

### 第 1 步：找出热点

```python
# Profile your Python code first
import cProfile
cProfile.run('main()')  # Find the CPU-intensive functions

# Or use py-spy for sampling profiler:
# py-spy top --pid <python-pid>
# py-spy record -o profile.svg -- python main.py
```

这段 Python 代码用 `cProfile` 给 `main()` 做性能分析。注释的意思是：先给你的 Python 代码做性能分析；找出吃 CPU 的函数。后面几行是另一种办法：改用 py-spy，它是一个采样式的性能分析工具，两条命令是 `py-spy top --pid <python-pid>` 和 `py-spy record -o profile.svg -- python main.py`。

> **📖 名词解释**
> - **`cProfile`**：Python 自带的性能分析工具。`cProfile.run('main()')` 的意思是“运行 `main()`，同时把每个函数各花了多少时间记下来”。
> - **吃 CPU 的（CPU-intensive）**：时间主要花在计算上的。第 13 章叫“吃 CPU 的活”。
> - **采样（sampling）**：隔一小会儿看一眼程序此刻在执行哪个函数，看很多次以后，统计出哪些函数最常被看到。py-spy 就是这样从外面“看”正在运行的 Python 程序的，不用改动你的程序。
> - **两条命令**：`py-spy top --pid <python-pid>` 是实时盯着某一个正在运行的 Python 进程，列出最占时间的函数。进程是一个正在运行的程序，pid 是操作系统给它的编号，`<python-pid>` 那里填这个编号。`py-spy record -o profile.svg -- python main.py` 是运行 `python main.py`，把测到的东西记录下来，画成一张 `profile.svg` 图。

### 第 2 步：给热点写 Rust 扩展

```bash
# Create a Rust extension with maturin
cd my_python_project
maturin init --bindings pyo3

# Write the hot function in Rust (see PyO3 section above)
# Build and install:
maturin develop --release
```

这是几条命令。注释的意思是：用 maturin 创建一个 Rust 扩展；用 Rust 写出那个跑得慢的热点函数（做法见前面讲 PyO3 的那一节，也就是第 14 章）；然后编译并安装。逐行看：

- `cd my_python_project`：进入你的 Python 项目的文件夹。
- `maturin init --bindings pyo3`：让 maturin 初始化一个 Rust 扩展项目。`--bindings pyo3` 指定用 PyO3 来在 Python 和 Rust 之间搭桥。
- `maturin develop --release`：编译扩展，并把它安装进当前的虚拟环境。虚拟环境是一个独立的 Python 环境。`--release` 的意思是按优化过的正式版本来编译。

### 第 3 步：把 Python 调用换成 Rust 调用

```python
# Before:
result = python_hot_function(data)  # Slow

# After:
import my_rust_extension
result = my_rust_extension.hot_function(data)  # Fast!

# Same API, same tests, 10-100x faster
```

这段 Python 代码对比了改之前和改之后。注释的意思是：

- 改之前：调用 Python 写的热点函数，慢。
- 改之后：先 `import my_rust_extension`，像用自带模块一样把 Rust 扩展拿进来，再调用它的 `hot_function`，快！
- 调用方式（API）没变，测试没变，速度快了 10 到 100 倍。

### 第 4 步：逐步扩大范围

```rust
Week 1-2: Replace one CPU-bound function with Rust
Week 3-4: Replace data parsing/validation layer
Month 2:  Replace core data pipeline
Month 3+: Consider full Rust rewrite if benefits justify it

Key principle: keep Python for orchestration, use Rust for computation.
```

这个代码块里写的不是 Rust 代码，而是一份英文的时间表。意思是：

- 第 1–2 周：先用 Rust 替换一个吃 CPU 的函数。
- 第 3–4 周：替换“解析和校验数据”的那一层。
- 第 2 个月：替换核心的数据流水线。
- 第 3 个月以后：如果好处确实值得，再考虑把整个程序全部用 Rust 重写。

关键原则：让 Python 负责调度，让 Rust 负责计算。

> **📖 名词解释**
> - **解析（parsing）**：把一串文字按格式读懂，拆成程序能用的数据。**校验（validation）**：检查数据合不合要求。
> - **层（layer）**：程序里专门负责某一类事情的那部分代码。
> - **数据流水线（data pipeline）**：数据像在流水线上一样，一道工序接一道工序地被处理。
> - **调度（orchestration）**：总指挥的活：决定先做什么、后做什么，把各个部分串起来。**计算（computation）**：真正费 CPU 的算活。

---

## 💼 案例：用 PyO3 给数据流水线提速

有一家做金融科技（fintech，用软件来做金融业务的行业）的创业公司（startup，刚创办不久的小公司）。它有一条用 Python 写的数据流水线，每天要处理 2GB 的交易记录 CSV 文件。最卡的地方是“校验 + 转换”这一步：

```python
# Python — the slow part (~12 minutes for 2GB)
import csv
from decimal import Decimal
from datetime import datetime

def validate_and_transform(filepath: str) -> list[dict]:
    results = []
    with open(filepath) as f:
        reader = csv.DictReader(f)
        for row in reader:
            # Parse and validate each field
            amount = Decimal(row["amount"])
            if amount < 0:
                raise ValueError(f"Negative amount: {amount}")
            date = datetime.strptime(row["date"], "%Y-%m-%d")
            category = categorize(row["merchant"])  # String matching, ~50 rules

            results.append({
                "amount_cents": int(amount * 100),
                "date": date.isoformat(),
                "category": category,
                "merchant": row["merchant"].strip().lower(),
            })
    return results
# ~12 minutes for 15M rows. Tried pandas — got to ~8 minutes but 6GB RAM.
```

这段 Python 代码就是慢的那部分：处理 2GB 大约要 12 分钟。函数 `validate_and_transform` 一行一行地读交易记录，对每一行做这几件事：

1. 把金额转成 `Decimal`，它是负数就报错。
2. 把日期文字按“年-月-日”的格式解析成日期。
3. 调用 `categorize`，按商家名（`merchant`）给这笔交易归类。这一步靠字符串匹配，大约有 50 条规则。
4. 把结果收进列表：金额换成“分”（乘 100 取整），日期转成 ISO 格式的文字，商家名去掉首尾空格并转成小写，再加上类别。

注释的意思是：Python——慢的那部分（2GB 大约要 12 分钟）；解析并校验每一个字段；字符串匹配，大约 50 条规则；1500 万行大约要 12 分钟。试过改用 pandas，降到了大约 8 分钟，但是要占 6GB 内存。

> **📖 名词解释**
> - **`Decimal`**：Python 里的一种小数类型，按十进制计算，不会像普通小数那样出现细小的舍入误差。
> - **ISO 格式**：国际上通用的一种日期写法，比如 `2024-01-31`。
> - **瓶颈（bottleneck）**：瓶子最细的那一段，水从这里过不去，整个瓶子就倒不快。程序里花时间最多的那一环，就是瓶颈。

**第 1 步**：做性能分析，找出热点（解析 CSV + 转换 `Decimal` + 字符串匹配，一共占 95% 的时间）。

**第 2 步**：写 Rust 扩展：

```rust
// src/lib.rs —— PyO3 扩展
use pyo3::prelude::*;
use pyo3::types::PyList;
use std::fs::File;
use std::io::BufReader;

#[derive(Debug)]
struct Transaction {
    amount_cents: i64,
    date: String,
    category: String,
    merchant: String,
}

fn categorize(merchant: &str) -> &'static str {
    // 用 Aho-Corasick 算法或者简单的规则 —— 只编译一次，快得惊人
    if merchant.contains("amazon") { "shopping" }
    else if merchant.contains("uber") || merchant.contains("lyft") { "transport" }
    else if merchant.contains("starbucks") { "food" }
    else { "other" }
}

#[pyfunction]
fn process_transactions(path: &str) -> PyResult<Vec<(i64, String, String, String)>> {
    let file = File::open(path).map_err(|e| pyo3::exceptions::PyIOError::new_err(e.to_string()))?;
    let mut reader = csv::Reader::from_reader(BufReader::new(file));

    let mut results = Vec::with_capacity(15_000_000); // 预先分配好空间

    for record in reader.records() {
        let record = record.map_err(|e| pyo3::exceptions::PyValueError::new_err(e.to_string()))?;
        let amount_str = &record[0];
        let amount_cents = parse_amount_cents(amount_str)?;  // 你自己写的解析函数（用不着 Decimal）
        let date = &record[1];  // 已经是 ISO 格式，只要校验一下
        let merchant = record[2].trim().to_lowercase();
        let category = categorize(&merchant).to_string();

        results.push((amount_cents, date.to_string(), category, merchant));
    }
    Ok(results)
}

#[pymodule]
fn fast_pipeline(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(process_transactions, m)?)?;
    Ok(())
}
```

这段 Rust 代码就是那个扩展，文件是 `src/lib.rs`。要点如下：

- 开头的 `Transaction` 是一个 struct，四个字段对应一笔交易的四样信息。
- `categorize` 按商家名归类：名字里含有 `amazon` 归为 `shopping`，含有 `uber` 或 `lyft` 归为 `transport`，含有 `starbucks` 归为 `food`，其余都归为 `other`。
- `#[pyfunction]` 标记的 `process_transactions` 是交给 Python 调用的函数。它打开文件，用 `csv` 这个 crate 的读取器一行一行地读。每读出一行，就把第 0 列的金额文字交给 `parse_amount_cents` 解析成“分”；第 1 列的日期只校验一下；第 2 列的商家名去掉首尾空格、转成小写，再归类。最后把四样装成一个元组，推进 `results`。打开文件或读记录时出了错，就把它变成 Python 那边的错误交回去。
- 末尾 `#[pymodule]` 标记的 `fast_pipeline` 定义了 Python 里的模块，把 `process_transactions` 登记进去。Python 代码里的 `import fast_pipeline`，导入的就是它。

> **📖 名词解释**
> - **`parse_amount_cents`**：注释说是“你自己写的解析函数”。Rust 这边用不着 `Decimal`，直接把金额文字解析成以“分”为单位的整数。
> - **预先分配（pre-allocate）**：`Vec::with_capacity(15_000_000)` 事先把能装 1500 万个元素的位置一次性占好，省得后面一边加一边扩容。
> - **`BufReader`**：带缓冲的读取器，一次多读一些，少来回跑几趟。
> - **Aho-Corasick**：一种字符串匹配算法，能在一大段文字里同时查找很多个关键词。
> - **元组（tuple）**：把几个值按顺序打包成的一包，比如 `(1, 2)`。

**第 3 步**：只改 Python 里的一行：

```python
# Before:
results = validate_and_transform("transactions.csv")  # 12 minutes

# After:
import fast_pipeline
results = fast_pipeline.process_transactions("transactions.csv")  # 45 seconds

# Same Python orchestration, same tests, same deployment
# Just one function replaced
```

这段 Python 代码对比了改之前和改之后。注释的意思是：

- 改之前：调用 Python 的 `validate_and_transform`，要 12 分钟。
- 改之后：先 `import fast_pipeline`，再调用它的 `process_transactions`，只要 45 秒。
- Python 负责调度的部分没变，测试没变，部署方式也没变。部署就是把程序装到正式运行的环境里。
- 只换了一个函数。

**结果**：
| 指标 | Python（csv + Decimal） | Rust（PyO3 + csv crate） |
|--------|----------------------|------------------------|
| 时间（2GB / 1500 万行） | 12 分钟 | 45 秒 |
| 内存峰值 | 6GB（pandas）/ 2GB（csv） | 200MB |
| Python 里改动的行数 | — | 1（导入 + 调用） |
| 写了多少 Rust 代码 | — | ~60 行 |
| 测试通过 | 47/47 | 47/47（没变） |

> **关键一课**：你不需要把整个应用都重写一遍。找出占了 95% 时间的那 5% 代码，用 PyO3 把它改成 Rust，其余部分照样留在 Python 里。这个团队的说法从“我们得再加几台服务器”变成了“一台服务器就够了”。

---

## 练习

<details>
<summary><strong>🏋️ 练习：迁移决策表</strong>（点击展开）</summary>

**挑战**：你有一个用 Python 写的网站应用，它由下面这几个部分组成。对每一个部分，请你做决定：**留在 Python 里**、**改写成 Rust**，还是**用 PyO3 搭桥**。每个选择都要说明理由。

先弄清题目里的几个词：

> **📖 名词解释**
> - **决策表（decision matrix）**：把每个选项和“怎么决定、为什么这么定”列成的表。
> - **PyO3 搭桥（bridge）**：Python 和 Rust 之间靠 PyO3 这座桥连起来——Python 那边的用法不变，慢的那部分交给 Rust 做。
> - **路由处理函数（route handler）**：有人在浏览器里打开某个网址时，服务器上负责处理这个网址的函数。Flask 是 Python 的一个 Web 框架。请求是浏览器发来的内容，响应是回给浏览器的内容。
> - **缩略图（thumbnail）**：把大图缩小成的小图。
> - **ORM**：叫“对象关系映射”，让你用程序里的对象去表示数据库里的数据，查数据库时不用手写 SQL。SQLAlchemy 是 Python 的一个 ORM 库。
> - **Jinja2 模板**：先写好一张带空格的网页“模板”，再用数据把空格填上，生成真正的网页。
> - **管理后台（admin dashboard）**：给管理员用的网页。

1. Flask 的路由处理函数（解析请求、返回 JSON 响应）
2. 生成图片缩略图（吃 CPU 的活，每天处理 1 万张图片）
3. 数据库的 ORM 查询（用 SQLAlchemy）
4. 用来解析 2GB 金融文件的 CSV 解析器（每天夜里运行一次）
5. 管理后台（用 Jinja2 模板）

<details>
<summary>🔑 参考答案</summary>

| 组件 | 决定 | 理由 |
|---|---|---|
| Flask 的路由处理函数 | 🐍 留在 Python 里 | 等输入输出的活，大量依赖框架，换成 Rust 好处不大 |
| 生成图片缩略图 | 🦀 用 PyO3 搭桥 | 吃 CPU 的热点路径，Python 那边的 API 不变，内部换成 Rust |
| 数据库的 ORM 查询 | 🐍 留在 Python 里 | SQLAlchemy 很成熟，查询是等输入输出的活 |
| CSV 解析器（2GB） | 🦀 用 PyO3 搭桥，或者整个用 Rust | 既吃 CPU 又吃内存，Rust 的零拷贝解析大显身手 |
| 管理后台 | 🐍 留在 Python 里 | 界面和模板代码，不用操心性能 |

> **📖 名词解释**（上面这张表里的词）
> - **等输入输出的活（I/O-bound）**：时间主要花在“等”上的任务，比如等网络、等数据库回答。第 13 章讲过的“吃 CPU 的活”（CPU-bound）则是时间主要花在计算上的任务。
> - **热点路径（hot path）**：程序里经常被执行、又很花时间的那条路线。
> - **零拷贝（zero-copy）**：解析数据时不另外复制一份，直接借用原来的那一片。少复制，就又快又省内存。

**关键要点**：迁移最划算的地方，原文叫 sweet spot，直译是“最甜的那一点”，比如球拍上最好打的那个位置。这样的代码是：吃 CPU、对性能很关键，而且和别的代码之间有一条清楚的分界线。不要重写胶水代码，也不要重写等输入输出的处理函数——得到的好处，抵不上花掉的功夫。

> **📖 名词解释**
> - **干净的边界（clean boundary）**：这条分界线是说：这块代码和别的代码之间分得清清楚楚，进来什么、出去什么一目了然，换掉它不用牵动别处。
> - **胶水代码（glue code）**：自己不做复杂的计算，只负责把几个现成的程序或服务“粘”在一起。

</details>
</details>

***
