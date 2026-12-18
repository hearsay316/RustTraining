## `Vec<T>` 和 `List<T>` 的对比 {#vect-vs-listt}

> **你将学到什么：** `Vec<T>` 和 `List<T>` 的对比，`HashMap` 和 `Dictionary` 的对比，安全的取值写法
> （为什么 Rust 交回的是 `Option`，而不是抛出异常），以及使用集合时要注意的所有权问题。
>
> **难度：** 🟢 入门

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **集合**（collection）：用来装一堆数据的类型。这一节讲的 `Vec` 和 `HashMap` 都是集合。
> - **`Vec<T>`**：Rust 里可以变长的一排格子。尖括号里的 `T` 是个空格，用的时候填上元素的类型：`Vec<i32>` 就是“装 `i32` 整数的 `Vec`”。
> - **`List<T>`、`Dictionary<K,V>`**：C# 里的两种集合。`List<T>` 和 `Vec<T>` 一样，是可以变长的一排格子；`Dictionary<K,V>` 是拿“键”查“值”的表，像一本电话簿。
> - **`HashMap`**：Rust 里拿“键”查“值”的表，和 C# 的 `Dictionary<K,V>` 对应。
> - **所有权**（ownership）：每个值都有唯一的主人。主人把它整个交出去（这叫 move，移动）以后，自己就不能再用它了。第 7 章细讲。
> - **借用**（borrow）：向主人借来用一用。很多人可以同时只读借，但同一时刻只能有一个人可写借。
> - **`Option`**：盒子里可能有，也可能没有：有就是 `Some(值)`，没有就是 `None`。
> - **异常**（exception）：C# 处理出错的一种办法。出了错，方法不交回正常的值，而是“抛出”一个异常。

`Vec<T>` 是 Rust 里和 C# 的 `List<T>` 对应的东西，只不过多了一套所有权的规矩。

先打个比方。

> **💡 生活比喻**
> 把 `List` 和 `Vec` 都想成一排能随时往后加格子的储物柜。
>
> 在 C# 里，把列表交给一个方法，就像把柜子的钥匙复印一份交给它：两个人的钥匙开的是同一个柜子。它往柜子里放了一件东西，你回头打开，东西就在里面。
>
> 在 Rust 里，把 `Vec` 直接交给方法，是把整个柜子送给了它（这叫移动，move）。从这一刻起，柜子归它，你手上再也没有这个柜子，连看一眼都不行。要是你只想请它帮忙往柜子里放点东西，可以把柜子借给它（这叫借用，borrow）：它用完，柜子还是你的。
>
> 对应到程序里：储物柜是 `Vec`；“把柜子送人”是 `process_vec(numbers)`；“把柜子借出去”是 `process_vec_borrowed(&mut numbers)`，`&mut` 的意思是“借给你用，而且允许你改”。

### C# 的 `List<T>`

```csharp
// C# 的 List<T> —— 引用类型，分配在堆上
var numbers = new List<int>();
numbers.Add(1);
numbers.Add(2);
numbers.Add(3);

// 传给方法 —— 复制的是引用
ProcessList(numbers);
Console.WriteLine(numbers.Count);  // 仍然可以访问

void ProcessList(List<int> list)
{
    list.Add(4);  // 改的是原来的那个列表
    Console.WriteLine($"Count in method: {list.Count}");
}
```

`numbers` 里先放了 1、2、3。交给 `ProcessList` 以后，方法里又加了一个 4。所以方法里打印的是 `Count in method: 4`（“方法里的个数：4”）；回到外面数一数 `numbers.Count`，也是 4。里外两个名字指的是同一个列表，注释里说的“仍然可以访问”就是这个意思。

> **📖 名词解释**
> - **引用类型**（reference type）：变量里存的不是列表本身，而是一张写着“列表放在哪”的便条，这张便条叫引用（reference）。把变量复制一份，复印的只是便条，列表还是同一个。
> - **堆**（heap）：仓库，空间大，但要登记、找起来慢一点。注释说“分配在堆上”，意思是列表的数据放在堆里。

### Rust 的 `Vec<T>`

```rust
// Rust 的 Vec<T> —— 自己拥有数据的类型，分配在堆上
let mut numbers = Vec::new();
numbers.push(1);
numbers.push(2);
numbers.push(3);

// 接收所有权的方法
process_vec(numbers);
// println!("{:?}", numbers);  // ❌ 错误：numbers 已经被移走了

// 借用 Vec 的方法
let mut numbers = vec![1, 2, 3];  // 用 vec! 宏，写起来省事
process_vec_borrowed(&mut numbers);
println!("{:?}", numbers);  // ✅ 仍然可以用

fn process_vec(mut vec: Vec<i32>) {  // 接过所有权
    vec.push(4);
    println!("Count in method: {}", vec.len());
    // vec 在这里被销毁（drop）
}

fn process_vec_borrowed(vec: &mut Vec<i32>) {  // 可变借用
    vec.push(4);
    println!("Count in method: {}", vec.len());
}
```

这段代码里有两件事要记住：

- `process_vec(numbers)`：`process_vec` 的参数写的是 `vec: Vec<i32>`，前面没有 `&`，所以它接过的是整个 `Vec`。`numbers` 就这样被移走了，后面再想打印它就会出错。那行被注释掉的 `println!` 旁边标的 ❌，说的就是这个。
- `process_vec_borrowed(&mut numbers)`：这个函数的参数是 `&mut Vec<i32>`，它只是可变借用 `numbers`。借来的东西用完要还，所以后面还能接着用 `numbers`，打印出来是 `[1, 2, 3, 4]`。

> **📖 名词解释**
> - **`mut vec`**：参数名前面的 `mut` 表示“在这个函数里可以改它”。`process_vec` 写了 `mut vec`，所以能往里 `push`。
> - **drop（销毁）**：注释里的“`vec` 在这里被销毁”，说的是函数结束时，`vec` 用完了，它占的地方被还回去。这件事叫 drop。
> - **`vec!`**：第 4 章用过的宏（macro）。宏像一枚印章：编译之前，编译器照着它替你写出一段代码。`vec![1, 2, 3]` 就直接造出一个装着 1、2、3 的 `Vec`。
> - **`len()`**：数一数 `Vec` 里现在有几个元素，相当于 C# 的 `Count`。

### 创建和初始化 Vec

标题里的 Vectors（向量）说的就是 `Vec`：它是英文 vector 的缩写，在程序里的意思是“可以变长的一排格子”。

先打个比方。

> **💡 生活比喻**
> “容量”像餐厅提前订好的座位。订 10 个座位，客人还没到（元素是 0 个），但地方已经占好了，等客人来了，不用现找桌子。
>
> 对应到程序里：提前订座位是 C# 的 `new List<int>(10)` 和 Rust 的 `Vec::with_capacity(10)`。括号里的 10 是容量（capacity），不是元素的个数。

```csharp
// C# List 的初始化
var numbers = new List<int> { 1, 2, 3, 4, 5 };
var empty = new List<int>();
var sized = new List<int>(10);  // 初始容量

// 从别的集合复制出来
var fromArray = new List<int>(new[] { 1, 2, 3 });
```

C# 这边的注释说的是：第一行造 `List` 的时候，直接把 1 到 5 写在花括号里；第二行造了一个空的；第三行括号里的 10 是初始容量；最后两行是从别的集合造出一个新的 `List`：`new[] { 1, 2, 3 }` 是一个数组，照着它复制出一个 `List`。

```rust
// Rust Vec 的初始化
let numbers = vec![1, 2, 3, 4, 5];  // vec! 宏
let empty: Vec<i32> = Vec::new();   // 空的 Vec 必须写明类型
let sized = Vec::with_capacity(10); // 提前占好容量

// 从迭代器收集出来
let from_range: Vec<i32> = (1..=5).collect();
let from_array = vec![1, 2, 3];
```

Rust 这边一行一行对照：

- `vec![1, 2, 3, 4, 5]`：用宏直接造出来。
- `Vec::new()` 造的是一个空的 `Vec`。它里面还没有元素，编译器猜不出以后要装什么，所以要写明类型 `Vec<i32>`。
- `Vec::with_capacity(10)`：提前占好 10 个位置的容量。
- `(1..=5).collect()`：`1..=5` 是一个范围，从 1 到 5，包括 5。`.collect()` 把范围里的数一个一个收进容器。写明类型 `Vec<i32>`，是告诉 `collect()` 要收进一个 `Vec`。

> **📖 名词解释**
> - **类型标注**（type annotation）：用冒号写明一个变量是什么类型，比如 `: Vec<i32>`。
> - **范围**（range）：一串连续的数字。`1..=5` 读作“从 1 到 5，包括 5”；第 4 章的 `0..5` 则不包括 5。
> - **迭代器**（iterator）：一条传送带，每次吐出一个元素，直到没有为止。范围 `1..=5` 能变成一条传送带，`collect()` 在传送带尽头把送出来的东西收进容器。后面“遍历的写法”一节会细讲。
> - **`collect()`**：把传送带送出来的东西一个一个收进一个容器，比如 `Vec`。

### 常用操作对比

先打个比方。

> **💡 生活比喻**
> 这一节的注释里会出现一种新写法：两条竖线夹着的一小段代码，比如 `|&x| x != 2`。这叫闭包（closure）。它像一张写给检查员的便条：“不是 2 的留下。”你不用自己一格一格去翻，把便条交给 `retain`，它就替你逐个检查每一个元素。

```csharp
// C# List 的常用操作
var list = new List<int> { 1, 2, 3 };

list.Add(4);                    // 加一个元素
list.Insert(0, 0);              // 在指定的下标处插进去
list.Remove(2);                 // 删掉第一个等于它的元素
list.RemoveAt(1);               // 删掉指定下标处的元素
list.Clear();                   // 全部删光

int first = list[0];            // 按下标取值
int count = list.Count;         // 取元素个数
bool contains = list.Contains(3); // 查一查里面有没有
```

```rust
// Rust Vec 的常用操作
let mut vec = vec![1, 2, 3];

vec.push(4);                    // 加一个元素
vec.insert(0, 0);               // 在指定的下标处插进去
vec.retain(|&x| x != 2);        // 删掉元素（函数式的写法）
vec.remove(1);                  // 删掉指定下标处的元素
vec.clear();                    // 全部删光

let first = vec[0];             // 按下标取值（越界会 panic）
let safe_first = vec.get(0);    // 安全的取值，交回 Option<&T>
let count = vec.len();          // 取元素个数
let contains = vec.contains(&3); // 查一查里面有没有
```

两边带注释的行是一一对应的。有三处值得单独说一说：

- C# 的 `list.Remove(2)` 只删掉第一个 2。Rust 这一行用的是 `vec.retain(|&x| x != 2)`：`retain` 的意思是“只留下让条件成立的元素”，括号里的条件是“`x` 不等于 2”，所以所有等于 2 的元素都被删掉了。
- `vec[0]` 是直接按下标取值。下标超出了范围（这叫越界），程序就会 panic，当场报错停下。`vec.get(0)` 是安全的取值，交回的是 `Option<&T>`：可能有，也可能没有。
- `vec.contains(&3)` 里的 `&3` 多了一个 `&`：`contains` 只要借来看一眼，不接管这个值，所以要交一个引用给它。

> **📖 名词解释**
> - **下标**（index）：元素的编号，从 0 开始数。
> - **panic（出错崩溃）**：程序运行的时候发现自己做了不允许的事，比如下标越界。它会报错并停下，不再往下跑。
> - **`Option<&T>`**：“可能有、也可能没有”的盒子，有的是一个借用，指向那个元素。
> - **函数式的写法**（functional style）：不自己写循环一个个处理，而是把一条规则交给方法（这里是 `retain`），让它替你处理每一个元素。闭包和它第 12 章细讲。

### 安全的取值写法

先打个比方。

> **💡 生活比喻**
> 你请管理员帮忙：“拿一下第 10 格里的东西。”
>
> C# 的 `list[index]` 和 Rust 的 `vec[index]` 都像不看就伸手拿的管理员：有这一格，就把东西递给你；没有这一格，就当场喊一声“出错了”。在 C# 里，喊出来的是一个异常，可以有人接住；在 Rust 里，喊出来的是 panic，程序会停下。
>
> Rust 的 `vec.get(index)` 不一样。它像先看一眼再回答的管理员：有这一格，回答“有，是这个”；没有，回答“没有”。它不喊，只是如实回答。

```csharp
// C# —— 靠异常来做越界检查
public int SafeAccess(List<int> list, int index)
{
    try
    {
        return list[index];
    }
    catch (ArgumentOutOfRangeException)
    {
        return -1;  // 兜底的默认值
    }
}
```

C# 的 `SafeAccess`（“安全取值”）是这样做的：先试着交回 `list[index]`。要是下标超出了范围，这一句会抛出一个 `ArgumentOutOfRangeException`（名字的意思是“参数超出了范围”）；`catch` 把这个异常接住，改成交回 -1。这就是注释里说的“靠异常来做越界检查”。

```rust
// Rust —— 靠 Option 来安全取值
fn safe_access(vec: &[i32], index: usize) -> Option<i32> {
    vec.get(index).copied()  // 交回 Option<i32>
}

fn main() {
    let vec = vec![1, 2, 3];
    
    // 安全取值的写法
    match vec.get(10) {
        Some(value) => println!("Value: {}", value),
        None => println!("Index out of bounds"),
    }
    
    // 或者用 unwrap_or
    let value = vec.get(10).copied().unwrap_or(-1);
    println!("Value: {}", value);
}
```

Rust 不靠异常，而是靠 `Option`：

- `safe_access` 的第一个参数 `&[i32]` 是借来的一串 `i32`。`vec.get(index)` 交回 `Option<&i32>`（可能指向一个元素，也可能是 `None`）；`.copied()` 把借来的那个数复制一份，于是交回的是 `Option<i32>`。
- `main` 里，`vec` 只有 3 个元素，没有第 10 个。`match vec.get(10)` 对上的是 `None` 这一支，所以打印 `Index out of bounds`（“下标越界”）。
- `vec.get(10).copied().unwrap_or(-1)`：`unwrap_or(-1)` 的意思是“有就取出值，没有就用 -1”。所以最后打印 `Value: -1`。这和 C# 版交回 -1 是同一个效果。

> **📖 名词解释**
> - **越界**（out of bounds）：下标超出了范围。`Vec` 里只有 3 个元素，下标 10 就越界了。
> - **`try` / `catch`**：C# 的写法。`try` 后面大括号里是“先试着做”的代码；`catch` 后面大括号里是“要是抛出了这种异常，就这样处理”的代码。
> - **`ArgumentOutOfRangeException`**：C# 自带的一种异常，名字的意思是“参数超出了范围”。下标太大或太小，`list[index]` 就会抛出它。
> - **`match` 匹配**：第 4 章讲过，把一个值和几种“样子”逐个对比，对上哪一种，就做哪一种。`Some(value) => ...` 是“盒子里有值，把它取出来叫 `value`”；`None => ...` 是“盒子里没有”。
> - **`unwrap_or(默认值)`**：从“可能有、可能没有”的盒子里取值，没有就用你给的默认值。
> - **切片**（slice）：`&[i32]` 这样的类型，借来的一串 `i32`。它只是指着原来的数据，不另复制一份。

***

## `HashMap` 和 `Dictionary` 的对比 {#hashmap-vs-dictionary}

`HashMap` 是 Rust 里和 C# 的 `Dictionary<K,V>` 对应的东西。

先打个比方。

> **💡 生活比喻**
> `HashMap` 和 `Dictionary` 像一本电话簿：你报一个名字，它告诉你这个人的号码。名字叫键（key），号码叫值（value）。一个名字只登记一个号码，所以再登记一次“小明”，新号码就把旧号码改掉了。
>
> 对应到程序里：电话簿是 `HashMap` 或 `Dictionary`；名字是键；号码是值。`HashMap<String, i32>` 的意思是“键是 `String`（一段文字），值是 `i32`（一个整数）”。

### C# 的 `Dictionary`

```csharp
// C# 的 Dictionary<TKey, TValue>
var scores = new Dictionary<string, int>
{
    ["Alice"] = 100,
    ["Bob"] = 85,
    ["Charlie"] = 92
};

// 添加 / 更新
scores["Dave"] = 78;
scores["Alice"] = 105;  // 更新已有的那一项

// 安全的查法
if (scores.TryGetValue("Eve", out int score))
{
    Console.WriteLine($"Eve's score: {score}");
}
else
{
    Console.WriteLine("Eve not found");
}

// 遍历
foreach (var kvp in scores)
{
    Console.WriteLine($"{kvp.Key}: {kvp.Value}");
}
```

这张表拿名字当键、拿分数当值，记的是几个人的得分：`Alice` 100 分，`Bob` 85 分，`Charlie` 92 分。

- `scores["Dave"] = 78;`：添上一项。`scores["Alice"] = 105;`：键 `Alice` 已经有了，就把原来的 100 改成 105。
- `scores.TryGetValue("Eve", out int score)`：先试着找 `Eve`。找到了，它回答 `true`，并把找到的分数放进变量 `score`；没找到，回答 `false`。表里没有 `Eve`，所以走 `else` 那一路，打印 `Eve not found`（“没找到 Eve”）。
- `foreach (var kvp in scores)`：把表里的每一项依次取出来。每一项是一对键和值，`kvp.Key` 是键，`kvp.Value` 是值（`kvp` 是 key-value pair 的缩写，就是“键值对”）。每一行打印的都是“名字: 分数”。

### Rust 的 `HashMap`

```rust
use std::collections::HashMap;

// 创建并初始化 HashMap
let mut scores = HashMap::new();
scores.insert("Alice".to_string(), 100);
scores.insert("Bob".to_string(), 85);
scores.insert("Charlie".to_string(), 92);

// 或者从迭代器收集出来
let scores: HashMap<String, i32> = [
    ("Alice".to_string(), 100),
    ("Bob".to_string(), 85),
    ("Charlie".to_string(), 92),
].into_iter().collect();

// 添加 / 更新
let mut scores = scores;  // 变成可变的
scores.insert("Dave".to_string(), 78);
scores.insert("Alice".to_string(), 105);  // 更新已有的那一项

// 安全的查法
match scores.get("Eve") {
    Some(score) => println!("Eve's score: {}", score),
    None => println!("Eve not found"),
}

// 遍历
for (name, score) in &scores {
    println!("{}: {}", name, score);
}
```

Rust 这边一步一步对着看：

- 第一行的 `use std::collections::HashMap;`，是把标准库（`std`，Rust 自带的一大包工具）里 `collections` 那一栏的 `HashMap` 拿进来，后面才能直接写 `HashMap::new()`。
- `HashMap::new()` 造出一张空表。`insert` 每次放进一对：前面是键，后面是值。`"Alice".to_string()` 是把写死的文字 `"Alice"` 复制成一个 `String`，因为这张表的键是 `String` 类型的。
- 第二种造法：把三对键和值排在一个数组里，`.into_iter()` 让它们一个接一个排上传送带，`.collect()` 把它们收进一个 `HashMap`。写明类型 `HashMap<String, i32>`，是在说“键是 `String`，值是 `i32`”。
- `let mut scores = scores;`：上一步的 `scores` 没有 `mut`，不能改。这一行重新声明了一个可变的 `scores`，表还是那张表。这样才能往里 `insert`。
- `scores.get("Eve")`：交回一个 `Option`，查到了是 `Some(分数)`，没查到是 `None`。它和上面 C# 的 `TryGetValue` 做的是同一件事。
- `for (name, score) in &scores`：`&scores` 是借用这张表。每一项的一对键和值被拆开，交给 `name` 和 `score`，每轮打印一行“名字: 分数”。

> **📖 名词解释**
> - **键和值**（key / value）：表里每一项的两半。查的时候报键，得到的是值。
> - **`String`**：自己拥有的、可以变长的一段文字。
> - **哈希**（hash）：`HashMap` 名字里的 Hash，说的是它找格子的办法。它把键交给一条折算规则（哈希函数，hash function），算出这一项该放在哪一格；找的时候直接翻到那一格，不用从头翻到尾。

### `HashMap` 的常用操作

```csharp
// C# Dictionary 的常用操作
var dict = new Dictionary<string, int>();

dict["key"] = 42;                    // 插入 / 更新
bool exists = dict.ContainsKey("key"); // 查一查这个键在不在
bool removed = dict.Remove("key");    // 删除
dict.Clear();                        // 全部清空

// 取值，找不到就用默认值
int value = dict.GetValueOrDefault("missing", 0);
```

```rust
use std::collections::HashMap;

// Rust HashMap 的常用操作
let mut map = HashMap::new();

map.insert("key".to_string(), 42);   // 插入 / 更新
let exists = map.contains_key("key"); // 查一查这个键在不在
let removed = map.remove("key");      // 删除，交回 Option<V>
map.clear();                         // 全部清空

// Entry 这一套用法，用来做更进一步的操作
let mut map = HashMap::new();
map.entry("key".to_string()).or_insert(42);  // 这个键不存在时才插入
map.entry("key".to_string()).and_modify(|v| *v += 1); // 这个键存在时才修改

// 取值，找不到就用默认值
let value = map.get("missing").copied().unwrap_or(0);
```

两边带注释的行是一一对应的。有三处要补一句：

- 删除：C# 的 `Remove` 回答一个 `bool`，告诉你删没删掉；Rust 的 `map.remove("key")` 交回的是 `Option<V>`：删掉了，就是 `Some(被删掉的值)`；没有这个键，就是 `None`。
- 找不到就用默认值：`GetValueOrDefault("missing", 0)` 和 `map.get("missing").copied().unwrap_or(0)` 做的是同一件事。表里没有 `missing`，两边得到的都是 0。
- Entry 这一套是 Rust 特有的写法，下面用一个比方来说明。

> **💡 生活比喻**
> `entry` 像去仓库领东西时翻登记册：先翻到你名字（键）那一行，然后分两种情况：
>
> - `or_insert(42)` 是“册子上还没有你的名字？那就先给你登上一行，写上 42”。已经有你的名字，就什么也不改。
> - `and_modify(...)` 是“已经有你的名字？那就照这条规矩，改你那一行”。没有你的名字，就什么也不做。
>
> 对应到程序里：登记册是 `map`；你的名字是键 `"key"`；那一行上写的数是值。

所以这两行跑完，`"key"` 对应的值是 43：先是 `or_insert(42)` 放进去一个 42，接着 `and_modify(|v| *v += 1)` 把它加 1。

> **📖 名词解释**
> - **`Option<V>`**：“可能有、也可能没有”的盒子，`V` 是值的那种类型。
> - **解引用**（dereference，写作 `*`）：第 4 章讲过，顺着引用走到值本身。`and_modify` 交给你的 `v` 是一个指向那一格的引用，`*v += 1` 才是“把那一格里的数加 1”。

### `HashMap` 的键和值的所有权问题

```rust
// 弄明白 HashMap 里的所有权
fn ownership_example() {
    let mut map = HashMap::new();
    
    // String 类型的键和值会被移进表里
    let key = String::from("name");
    let value = String::from("Alice");
    
    map.insert(key, value);
    // println!("{}", key);   // ❌ 错误：key 已经被移走了
    // println!("{}", value); // ❌ 错误：value 已经被移走了
    
    // 通过引用来访问
    if let Some(name) = map.get("name") {
        println!("Name: {}", name);  // 借用这个值
    }
}

// 用 &str 当键（不转移所有权）
fn string_slice_keys() {
    let mut map = HashMap::new();
    
    map.insert("name", "Alice");     // 键和值都是 &str
    map.insert("age", "30");
    
    // 用字符串字面量没有所有权的问题
    println!("Name exists: {}", map.contains_key("name"));
}
```

这个代码块讲的是：往 `HashMap` 里放东西时，所有权归谁。

- 第一个函数 `ownership_example`：`key` 和 `value` 是两个 `String`，是你自己拥有的文字。`map.insert(key, value)` 把它们整个放进了表里：从这一刻起，它们归表所有，原来的主人不能再用了。所以那两行 `println!` 被注释掉了，旁边还标了 ❌。
- 想看表里的东西，可以借。`map.get("name")` 交回的是一个引用，不是值本身。`if let Some(name) = map.get("name")` 的意思是“要是查到了，就把借来的值叫作 `name`”，然后打印 `Name: Alice`。注释里的“借用这个值”，说的就是这里只借、不拿走。
- 第二个函数 `string_slice_keys`：键和值用的都是 `&str`，也就是直接写在代码里的字符串字面量，比如 `"name"`。放进去的只是指着这段文字的引用，并没有把哪样东西交出去，所以注释说“用字符串字面量没有所有权的问题”。

> **📖 名词解释**
> - **`if let`**：`match` 的简写，只关心其中一种情况。
> - **字符串字面量**（string literal）：直接写在代码里、用引号括起来的一段文字，比如 `"name"`。它的类型是 `&str`，也就是借来的一段文字。

***

## 使用集合

### 遍历的写法

先打个比方。

> **💡 生活比喻**
> 迭代器是一条传送带，每次吐出一个元素。`map`、`filter` 这些方法，就是在传送带旁边装机器：`map` 是一台改造机，每个零件经过它，就被换成加工后的样子；`filter` 是一台筛选机，不合格的零件当场被拦下，不再往后走。装机器的时候，传送带并不动；到最后喊一声 `collect()`（“收工，装箱”），传送带才转起来，零件一个一个流过所有机器，落进箱子里。
>
> 对应到程序里：零件是元素；传送带是迭代器；`map`、`filter` 是传送带上的机器；`collect()` 是最后装箱的那一步。C# 的 LINQ（`Select`、`Where`）也是同一个思路。

```csharp
// C# 的遍历写法
var numbers = new List<int> { 1, 2, 3, 4, 5 };

// 带下标的 for 循环
for (int i = 0; i < numbers.Count; i++)
{
    Console.WriteLine($"Index {i}: {numbers[i]}");
}

// foreach 循环
foreach (int num in numbers)
{
    Console.WriteLine(num);
}

// LINQ 方法
var doubled = numbers.Select(x => x * 2).ToList();
var evens = numbers.Where(x => x % 2 == 0).ToList();
```

C# 这边有三种写法：第一种是带下标的 `for` 循环，`i` 从 0 数到 4，每一轮打印下标和对应的数，比如 `Index 0: 1`；第二种是 `foreach` 循环，把每个数依次取出来打印；第三种是 LINQ 方法，`Select(x => x * 2)` 把每个数变成它的 2 倍，`Where(x => x % 2 == 0)` 只留下偶数，`ToList()` 把结果收成一个列表。

```rust
// Rust 的遍历写法
let numbers = vec![1, 2, 3, 4, 5];

// 带下标的 for 循环
for (i, num) in numbers.iter().enumerate() {
    println!("Index {}: {}", i, num);
}

// 逐个取出值的 for 循环
for num in &numbers {  // 每个元素都是借来用的
    println!("{}", num);
}

// 迭代器方法（像 LINQ）
let doubled: Vec<i32> = numbers.iter().map(|x| x * 2).collect();
let evens: Vec<i32> = numbers.iter().filter(|&x| x % 2 == 0).cloned().collect();

// 或者更高效：改用会“用掉”Vec 的迭代器
let doubled: Vec<i32> = numbers.into_iter().map(|x| x * 2).collect();
```

Rust 这边对着看：

- `numbers.iter().enumerate()`：`iter()` 把 `Vec` 里的元素一个一个放上传送带，只是借来看。`enumerate()` 给每个元素配上它的编号，编号从 0 开始。所以每一轮拿到的是一对 `(i, num)`，打印出来和 C# 的第一种一样。
- `for num in &numbers`：第 4 章见过的写法，`&numbers` 是借用，每一轮借出一个元素。
- `.map(|x| x * 2)`：在传送带上装一台改造机，对应 C# 的 `Select`，规则由括号里的闭包给出。`.collect()` 把结果收进一个 `Vec<i32>`。
- `.filter(|&x| x % 2 == 0)`：装一台筛选机，对应 C# 的 `Where`，只放行偶数（`x % 2 == 0` 是“除以 2 的余数是 0”）。`.cloned()` 把借来的元素复制一份，变成自己的，最后 `collect()`。
- `numbers.into_iter()`：这一次不借了，直接把 `Vec` 里的元素整个交出来，这个 `Vec` 也就被用掉了。注释说，这样“更高效”。

> **📖 名词解释**
> - **LINQ**（Language Integrated Query）：C# 里处理集合的一套方法，名字很长，记不住没关系，认得 `Where`（筛选）、`Select`（改造）、`OrderBy`（排序）这几个就行。`x => x * 2` 是 C# 里的小函数写法，叫 lambda 表达式，相当于 Rust 的闭包。
> - **`enumerate()`**：给传送带上的每个元素配一个编号，编号从 0 开始数。
> - **`%`**：取余数。`4 % 2` 是 0，`3 % 2` 是 1。
> - **`.cloned()`**：把借来的元素复制一份，变成自己的。

### `Iterator`、`IntoIterator`、`Iter` 有什么区别

标题里的三个名字不用怕：`Iterator` 就是“迭代器”的英文；`IntoIterator` 是另一张能力清单的名字，`into_iter()` 这个方法就来自它；`Iter` 指的是 `iter()`。下面这段代码讲的是三种遍历方法。

```rust
// 弄明白几种不同的遍历方法
fn iteration_methods() {
    let vec = vec![1, 2, 3, 4, 5];
    
    // 1. iter() —— 借用元素（&T）
    for item in vec.iter() {
        println!("{}", item);  // item 是 &i32
    }
    // 到这里 vec 还能用
    
    // 2. into_iter() —— 接管元素（T）
    for item in vec.into_iter() {
        println!("{}", item);  // item 是 i32
    }
    // 到这里 vec 已经不能用了
    
    let mut vec = vec![1, 2, 3, 4, 5];
    
    // 3. iter_mut() —— 可变借用元素（&mut T）
    for item in vec.iter_mut() {
        *item *= 2;  // item 是 &mut i32
    }
    println!("{:?}", vec);  // [2, 4, 6, 8, 10]
}
```

这三种方法，正好是开头那排储物柜的三种处置办法：

- `vec.iter()` 是“借来看”：一个一个元素借着看，看完了柜子还是你的。所以注释说，到这里 `vec` 还能用。
- `vec.into_iter()` 是“整个送人”：元素被一个一个拿走，用完以后柜子就不是你的了。所以注释说，到这里 `vec` 已经不能用了。
- `vec.iter_mut()` 是“借来改”：可以动手改每个元素，改完柜子还是你的。`*item *= 2` 把每个数变成它的 2 倍，所以最后打印 `[2, 4, 6, 8, 10]`。

每种方法交出来的东西也差一点，注释里都标了：`iter()` 交出的 `item` 是 `&i32`（一个借用），`into_iter()` 交出的是 `i32`（值本身），`iter_mut()` 交出的是 `&mut i32`（可变借用）。

> **📖 名词解释**
> - **`Iterator` 和 `IntoIterator`**：两张能力清单（trait，规定“会做哪些事”）。前一张写着“我能一次吐出一个元素”，后一张写着“我能变成一条传送带”。

### 用 `collect()` 收集结果

这一节的任务是：把一串文字变成整数，其中有一段文字不是数字。C# 和 Rust 各有各的处理办法。

```csharp
// C# —— 处理可能出错的集合
public List<int> ParseNumbers(List<string> inputs)
{
    var results = new List<int>();
    foreach (string input in inputs)
    {
        if (int.TryParse(input, out int result))
        {
            results.Add(result);
        }
        // 不合格的输入悄悄跳过
    }
    return results;
}
```

C# 的 `ParseNumbers`（“解析数字”）把每一项输入 `input` 试着转成整数。`int.TryParse(input, out int result)` 转得成，就回答 `true`，并把转出来的整数放进 `result`；转不成，就回答 `false`，什么也不抱怨。所以转不成的输入被悄悄跳过，最后交回的列表里只有转成功的那些。

```rust
// Rust —— 用 collect 明明白白地处理错误
fn parse_numbers(inputs: Vec<String>) -> Result<Vec<i32>, std::num::ParseIntError> {
    inputs.into_iter()
        .map(|s| s.parse::<i32>())  // 交回 Result<i32, ParseIntError>
        .collect()                  // 收进 Result<Vec<i32>, ParseIntError>
}

// 另一种办法：把出错的滤掉
fn parse_numbers_filter(inputs: Vec<String>) -> Vec<i32> {
    inputs.into_iter()
        .filter_map(|s| s.parse::<i32>().ok())  // 只留下 Ok 的值
        .collect()
}

fn main() {
    let inputs = vec!["1".to_string(), "2".to_string(), "invalid".to_string(), "4".to_string()];
    
    // 一碰到错误就整体失败的版本
    match parse_numbers(inputs.clone()) {
        Ok(numbers) => println!("All parsed: {:?}", numbers),
        Err(error) => println!("Parse error: {}", error),
    }
    
    // 跳过错误的版本
    let numbers = parse_numbers_filter(inputs);
    println!("Successfully parsed: {:?}", numbers);  // [1, 2, 4]
}
```

Rust 这边有两种版本：

- `s.parse::<i32>()`：把一段文字 `s` 转成 `i32`。它交回的不是一个整数，而是一个 `Result`：成功是 `Ok(整数)`，失败是 `Err(错误)`。`ParseIntError` 是“解析整数时出的错”。
- `parse_numbers`（第一个版本）：把每个 `Result` 直接交给 `collect()`。当你告诉它要的是 `Result<Vec<i32>, ParseIntError>` 时，它的做法是：全都成功，就交回 `Ok(装着所有整数的 Vec)`；只要有任何一项失败，就交回 `Err(第一个错误)`。`"invalid"` 转不成整数，所以 `match` 走的是 `Err(error)` 这一支，打印 `Parse error: ...`。注释说这是“一碰到错误就整体失败”的版本。
- `parse_numbers_filter`（第二个版本）：`filter_map` 只保留“有结果”的那一部分。`.ok()` 把 `Result` 变成 `Option`：成功是 `Some(整数)`，失败是 `None`；`None` 被扔掉，只留下 `Some` 里的整数。所以结果是 `[1, 2, 4]`，`"invalid"` 被悄悄跳过了，和 C# 的版本一样。
- `inputs.clone()`：`parse_numbers` 接过整个 `inputs`，也就是把它用掉了。所以先复制一份再交出去，原来的 `inputs` 还留着，后面第二个版本才能接着用。

> **📖 名词解释**
> - **`Result<T, E>`**：第 4 章讲过，一次操作的成功或失败：成功是 `Ok(结果)`，失败是 `Err(错误)`。`T` 是成功时那个结果的类型，`E` 是失败时那个错误的类型。第 9 章细讲。
> - **解析**（parse）：把一段文字按规矩读出来，变成程序里能用的值，比如把 `"42"` 变成整数 42。
> - **`filter_map`**：传送带上的一台机器，它一边筛选一边改造：闭包交回 `Some(值)` 的，值被放行；交回 `None` 的，被扔掉。

---

## 练习

<details>
<summary><strong>🏋️ 练习：把 LINQ 查询改写成 Rust 迭代器</strong>（点击展开）</summary>

把下面这段 C# 的 LINQ 查询改写成地道的 Rust 迭代器写法：

```csharp
var result = students
    .Where(s => s.Grade >= 90)
    .OrderByDescending(s => s.Grade)
    .Select(s => $"{s.Name}: {s.Grade}")
    .Take(3)
    .ToList();
```

这段查询像流水线一样，从上往下读，一共五步：

- `Where(s => s.Grade >= 90)`：只留下成绩大于等于 90 分的学生。
- `OrderByDescending(s => s.Grade)`：按成绩从高到低排好序。名字里的 Descending 是“降序”，也就是“从高到低”。
- `Select(s => $"{s.Name}: {s.Grade}")`：把每个学生变成一段文字，格式是“名字: 成绩”。`$"..."` 是 C# 拼接文字的写法，花括号里的变量会被换成实际的值。
- `Take(3)`：只取前 3 个。
- `ToList()`：把结果收成一个列表。

`=>` 两边是一个 C# 的小函数（lambda 表达式），相当于 Rust 的闭包。`s => s.Grade >= 90` 读作“给我一个学生 `s`，我回答他的成绩是不是大于等于 90”。

请用下面这个结构体：

```rust
struct Student { name: String, grade: u32 }
```

交回一个 `Vec<String>`，里面是成绩 ≥ 90 的前 3 名学生，每一条的格式是 `"Name: Grade"`（“名字: 成绩”）。

<details>
<summary>🔑 参考答案</summary>

```rust
#[derive(Debug)]
struct Student { name: String, grade: u32 }

fn top_students(students: &mut [Student]) -> Vec<String> {
    students.sort_by(|a, b| b.grade.cmp(&a.grade)); // 按从高到低排序
    students.iter()
        .filter(|s| s.grade >= 90)
        .take(3)
        .map(|s| format!("{}: {}", s.name, s.grade))
        .collect()
}

fn main() {
    let mut students = vec![
        Student { name: "Alice".into(), grade: 95 },
        Student { name: "Bob".into(), grade: 88 },
        Student { name: "Carol".into(), grade: 92 },
        Student { name: "Dave".into(), grade: 97 },
        Student { name: "Eve".into(), grade: 91 },
    ];
    let result = top_students(&mut students);
    assert_eq!(result, vec!["Dave: 97", "Alice: 95", "Carol: 92"]);
    println!("{result:?}");
}
```

把答案读一遍：

- `sort_by(...)`：先排序。它直接在原来的 `Vec` 上改（这叫原地排序），所以参数是 `&mut [Student]`：借来，而且允许改。括号里的闭包告诉它怎么比：对两个学生 `a` 和 `b`，比较 `b.grade` 和 `a.grade`。注意 `b` 写在了前面，这样分数高的就排在前面，效果和 `OrderByDescending` 一样。
- `students.iter().filter(...).take(3).map(...).collect()`：这一条链和 C# 的后几步对应：`filter` 对应 `Where`，只留下成绩 ≥ 90 的；`take(3)` 对应 `Take(3)`；`map` 对应 `Select`，用 `format!` 把每个学生拼成“名字: 成绩”；`collect()` 对应 `ToList()`。
- `main` 里有五个学生。`top_students(&mut students)` 算出结果以后，`assert_eq!` 检查结果正好是 `["Dave: 97", "Alice: 95", "Carol: 92"]`：Bob 是 88 分，不到 90，被筛掉；其余四人按分数从高到低是 Dave、Alice、Carol、Eve，只取前 3 个。

**和 C# 的关键区别**：Rust 的迭代器是惰性的（和 LINQ 一样），但 `.sort_by()` 是急切的、原地的——Rust 没有“惰性的 `OrderBy`”。所以要先排序，再往后接惰性的操作。

> **📖 名词解释**
> - **惰性**（lazy）：不催不动。写 `filter`、`map` 的时候什么计算都不做，等到最后 `collect()` 来要结果，才真正开始算。
> - **急切**（eager）和**原地**（in place）：急切是“一写完立刻全算好”；原地是“直接在原来那份上改，不另造一份”。`.sort_by()` 两样都是。
> - **`cmp`**：比一比。`b.grade.cmp(&a.grade)` 比较两个学生的成绩，回答谁大谁小。
> - **`assert_eq!`**：检查两个值相等；不相等，程序就 panic。

</details>
</details>

***
