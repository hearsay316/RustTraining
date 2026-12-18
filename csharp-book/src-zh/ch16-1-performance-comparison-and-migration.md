## 性能对比：托管和原生 {#performance-comparison-managed-vs-native}

> **你将学到什么：** C# 和 Rust 在真实场景里的性能差别——启动时间、内存占用、吞吐量基准测试、CPU 密集型任务；还有一棵决策树，帮你判断什么时候该迁移到 Rust，什么时候该继续留在 C#。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **托管（managed）和原生（native）**：C# 编译出来的程序，通常交给 .NET 运行时照管着运行，这叫“托管”；Rust 编译出来的程序直接就是电脑芯片能执行的机器码，这叫“原生”。
> - **启动时间（startup time）**：从你运行程序，到它真正开始干活，中间等的那段时间。
> - **内存占用（memory usage）**：程序跑起来以后，占了电脑的多少内存。内存是程序运行时存放数据的地方，可以想成一排编了号的格子。
> - **吞吐量（throughput）**：一段时间里能处理完多少请求。
> - **基准测试（benchmark）**：给代码计时、量内存，看它跑得有多快、占多少地方。
> - **CPU 密集型（CPU-intensive）**：大部分时间都在让 CPU 算数的任务。CPU 是电脑里负责计算的零件。
> - **迁移（migration）**：把原来用 C# 写的程序，或者其中一部分，改用 Rust 来写。
> - **决策树（decision tree）**：一张“一路回答问题”的问路图：从最上面的问题出发，按你的回答顺着线往下走，最后落到一个答案上。

先打个比方。

> **💡 生活比喻**
> 同样是出一趟门。C# 程序像参加旅行团：出发前要先集合，导游（.NET 运行时）要清点人数、当场给大家排行程（把代码翻译成电脑能执行的指令），所以起步慢一些；一路上导游自己也占一个座位（多占内存），隔一段还要喊“停一下，清点人数”（垃圾回收造成的停顿）。Rust 程序像一个出发前把功课做足的独自旅行者：路线早就背熟了（编译的时候就已经翻译好），背上包就能走，路上也不用带着谁。
>
> 对应到程序里：旅行团是托管的 C# 程序，独自旅行者是原生的 Rust 程序；“集合、排行程”是启动时间；导游占的座位，是运行时、垃圾回收器和元数据多占的内存；中途清点人数，是 GC 暂停。

### 真实场景下的性能特点

下面这张表把 C#（.NET）和 Rust 放在一起比：同一个方面，各自的数字是多少，对性能有什么影响。

| **方面** | **C#（.NET）** | **Rust** | **对性能的影响** |
|------------|---------------|----------|------------------------|
| **启动时间** | 100-500ms（JIT）；5-30ms（.NET 8 AOT） | 1-10ms（原生二进制文件） | 🚀 **快 10-50 倍**（和 JIT 比） |
| **内存占用** | 多 30-100%（GC 开销 + 元数据） | 基准（运行时极小） | 💾 **少用 30-50% 内存** |
| **GC 暂停** | 每隔一阵暂停 1-100ms | 从不（没有 GC） | ⚡ **延迟稳定** |
| **CPU 占用** | 多 10-20%（GC + JIT 开销） | 基准（直接执行） | 🔋 **效率高 10-20%** |
| **二进制文件大小** | 30-200MB（带运行时）；10-30MB（AOT 裁剪后） | 1-20MB（静态二进制文件） | 📦 **部署包更小** |
| **内存安全** | 运行时检查 | 编译期证明 | 🛡️ **零开销的安全** |
| **并发性能** | 不错（要小心做好同步） | 极好（无畏并发） | 🏃 **扩展性更出色** |

> **📖 名词解释**
> - **JIT 和 AOT**：JIT（即时编译）是程序运行的时候，才把代码一段一段翻译成机器码；AOT（Ahead-Of-Time，提前编译）是在程序运行之前，就全部翻译好（第 1 章讲过）。原生 AOT（Native AOT）是 .NET 新版本带的一种提前编译办法，所以表里写着“5-30ms（.NET 8 AOT）”。
> - **毫秒（ms）和 MB**：毫秒是一秒的千分之一。MB 是衡量文件大小、内存容量的单位，1MB 大约是一百万个字节。
> - **基准（baseline）**：比大小的参照物。表里拿 Rust 当基准，C# 的数字写的是比这个基准多多少。
> - **开销（overhead）**：为了多做一件管理上的事，额外花掉的时间和内存。
> - **元数据（metadata）**：“关于数据的数据”。.NET 运行时记着每个类型的名字、有哪些成员这类信息，程序跑的时候可以随时查问；这些信息也要占内存。
> - **二进制文件（binary）**：编译出来、电脑能直接运行的程序文件。**自包含**（self-contained）是说发布时把 .NET 运行时也一起打包进去，所以表里写着“带运行时”；**裁剪**（trimming）是说发布时把用不到的代码删掉，文件就变小了。
> - **静态二进制文件（static binary）**：程序要用的东西全都编进了这一个文件，运行时不用再去别处找别的库。
> - **部署（deployment）**：把程序安装到电脑或服务器上，让它跑起来。
> - **同步（synchronization）**：想办法协调几个线程的先后顺序，让它们别撞车，最常见的就是加锁。
> - **无畏并发（fearless concurrency）**：Rust 的一个有名说法。写并发的代码不用害怕，因为有类型系统在编译期替你把关。
> - **可扩展性（scalability）**：活变多了（用户更多、数据更多）的时候，程序还撑不撑得住、快不快。
> - **工作负载（workload）**：你的程序实际要干的那份活。

> **关于 .NET 8 及以后版本的 AOT**：原生 AOT 编译让启动时间上的差距缩小了很多（5-30ms）。可在吞吐量和内存方面，GC 的开销和暂停依然存在。评估要不要迁移时，请拿你 *自己的具体工作负载* 去跑基准测试——标题里那些吸引人的数字，可能会误导人。

### 基准测试的例子

先打个比方。

> **💡 生活比喻**
> 学校运动会比谁跑得快，规矩是：同一个跑道，同一声发令枪，同一块秒表。要是让一位同学绕着操场跑、另一位跑直线，成绩就没法比。基准测试也一样：给两段代码同样的题目，再量同样的几项，比出来的数字才有意义。
>
> 对应到程序里：题目是同一份输入，这里是一个 100MB 的 JSON 文件；秒表量的是运行时间；另外还要量内存占了多少、程序文件有多大。

这一次的题目是处理 JSON 文件。JSON 是一种用文字写数据的格式（第 8 章讲过）。两段代码做的是同一件事：把文件里的 JSON 文字读进来，拆包还原成一张用户列表；只留下年龄大于 18 岁的用户；按名字排好序；再取前 1000 个。

```csharp
// C# —— JSON 处理的基准测试
public class JsonProcessor
{
    public async Task<List<User>> ProcessJsonFile(string path)
    {
        var json = await File.ReadAllTextAsync(path);
        var users = JsonSerializer.Deserialize<List<User>>(json);
        
        return users.Where(u => u.Age > 18)
                   .OrderBy(u => u.Name)
                   .Take(1000)
                   .ToList();
    }
}

// 典型性能：处理 100MB 的文件约 200ms
// 内存占用：峰值约 500MB（算上了 GC 开销）
// 二进制文件大小：约 80MB（自包含）
```

```rust
// Rust —— 同样的 JSON 处理
use serde::{Deserialize, Serialize};
use tokio::fs;

#[derive(Deserialize, Serialize)]
struct User {
    name: String,
    age: u32,
}

pub async fn process_json_file(path: &str) -> Result<Vec<User>, Box<dyn std::error::Error>> {
    let json = fs::read_to_string(path).await?;
    let mut users: Vec<User> = serde_json::from_str(&json)?;
    
    users.retain(|u| u.age > 18);
    users.sort_by(|a, b| a.name.cmp(&b.name));
    users.truncate(1000);
    
    Ok(users)
}

// 典型性能：同一个 100MB 的文件，约 120ms
// 内存占用：峰值约 200MB（没有 GC 开销）
// 二进制文件大小：约 8MB（静态二进制文件）
```

两段代码得到的是同一张列表，做法稍有不同。C# 版用 LINQ 搭了一条流水线（第 1 章讲过）：`Where` 筛选，`OrderBy` 排序，`Take` 取前 1000 个，`ToList` 把结果收进一张新列表。Rust 版是在原来那张列表上直接动手：`retain` 筛选，`sort_by` 排序，`truncate` 把列表截到只剩前 1000 个。

注释里的结果是：处理同一个 100MB 的文件，C# 版约 200ms，Rust 版约 120ms；内存峰值一个约 500MB，一个约 200MB；程序文件一个约 80MB，一个约 8MB。

> **📖 名词解释**
> - **`JsonSerializer.Deserialize`**：C# 里把 JSON 文字拆包还原成对象的工具。`List<User>` 是“装着一个个 `User` 对象的列表”。
> - **`serde` 和 `serde_json`**：Rust 里管打包、拆包的库。`serde_json::from_str(&json)` 把 JSON 文字拆包还原；`#[derive(Deserialize, Serialize)]` 贴在 `User` 上，让它既能被拆包还原，也能被打包。
> - **`tokio`**：Rust 的一个异步运行时（第 13 章讲过）。`fs::read_to_string(path).await?` 是异步地读文件：读的时候不站在原地干等。`?` 的意思是“出了错就把错误交回去，不再往下走”。
> - **`Vec<User>`**：装着一个个 `User` 的 Rust 列表。`Vec` 是可以变长的列表。
> - **`Result<Vec<User>, Box<dyn std::error::Error>>`**：一个“多选一”的盒子：成功时里面是用户列表，失败时里面是一个错误。`Box<dyn std::error::Error>` 的意思是“不管是哪一种错误都装得下”。
> - **`&str`**：借来用的一段文字（第 3 章讲过）。

### CPU 密集型任务：时间主要花在“算”上的活

先打个比方。

> **💡 生活比喻**
> 老师要把一大摞卷子批完。只有一位老师，就只能从头批到尾；有 8 位老师，就把卷子分成几份，各批各的，谁也不用等谁。这份活特别适合分着干：每份卷子互不相干，批哪一份都不用看别人的结果。
>
> 对应到程序里：卷子是图上的每一行；8 位老师是 8 核 CPU 里的 8 个核；把卷子分下去，是 C# 的 `Parallel.For` 和 Rust 的 `rayon`。

CPU 密集型是说，这件活的时间主要花在“算”上：CPU 一个劲儿地做计算，而不是在等网络、等硬盘。这里的例子是算曼德博集合（Mandelbrot），它是数学里一个有名的图案。办法是把图当成一张大格子纸：对每一个格子点反复做同一个计算，数一数要算多少遍，这个点才会“跑远”。把每个点算出来的遍数记下来，以后按遍数涂颜色，就能画出那种一圈一圈、带着无数细小花纹的图案。

```csharp
// C# —— 数学计算
public class Mandelbrot
{
    public static int[,] Generate(int width, int height, int maxIterations)
    {
        var result = new int[height, width];
        
        Parallel.For(0, height, y =>
        {
            for (int x = 0; x < width; x++)
            {
                var c = new Complex(
                    (x - width / 2.0) * 4.0 / width,
                    (y - height / 2.0) * 4.0 / height);
                
                result[y, x] = CalculateIterations(c, maxIterations);
            }
        });
        
        return result;
    }
}

// 性能：约 2.3 秒（8 核机器）
// 内存：约 500MB
```

```rust
// Rust —— 用 Rayon 做同样的计算
use rayon::prelude::*;
use num_complex::Complex;

pub fn generate_mandelbrot(width: usize, height: usize, max_iterations: u32) -> Vec<Vec<u32>> {
    (0..height)
        .into_par_iter()
        .map(|y| {
            (0..width)
                .map(|x| {
                    let c = Complex::new(
                        (x as f64 - width as f64 / 2.0) * 4.0 / width as f64,
                        (y as f64 - height as f64 / 2.0) * 4.0 / height as f64,
                    );
                    calculate_iterations(c, max_iterations)
                })
                .collect()
        })
        .collect()
}

// 性能：约 1.1 秒（同一台 8 核机器）  
// 内存：约 200MB
// 快 2 倍，内存少用 60%
```

C# 版用 `Parallel.For` 把从 0 到 `height - 1` 的行号分给几个线程：每行的每个点先算出一个复数 `c`，再交给 `CalculateIterations` 去数遍数，结果记进一张二维表格 `result[y, x]`。`CalculateIterations` 具体怎样数，这段代码里没有列出来。Rust 版用 `rayon` 做同样的事：`into_par_iter()` 把行号分给几个线程同时处理，每一行算出来是一个装着遍数的列表，所有行收起来，就是结果 `Vec<Vec<u32>>`。

注释里的结果是：在同一台 8 核机器上，C# 版约 2.3 秒，内存约 500MB；Rust 版约 1.1 秒，内存约 200MB。也就是快 2 倍，内存少用 60%。

> **📖 名词解释**
> - **核（core）**：CPU 里真正干计算的那部分。8 核，就是有 8 个能真正同时干活的核，像 8 个工人。
> - **`Parallel.For`**：C# 的工具，把一个 `for` 循环里的活拆给几个线程同时干。
> - **`rayon`**：一个 crate（一个“包”），帮你把循环里的活儿拆给几个线程同时去做（第 13 章讲过）。`into_par_iter()` 是它提供的“并行迭代器”。
> - **迭代（iteration）**：重复做同一步计算。`maxIterations` 是迭代次数的上限，免得在某些点上无限算下去。
> - **复数（complex number）**：由两部分组成的数，一个普通的部分叫实部，一个带 i 的部分叫虚部，i 的平方等于 -1。`num_complex` 是 Rust 里提供复数的库，`Complex::new(...)` 造出一个复数。
> - **`Vec<Vec<u32>>`**：列表的列表。外层的每一项是一行，每一行是一个装着 `u32`（不带负号的 32 位整数）遍数的列表。

### 什么时候选哪种语言

下面两张清单，每一条先是选它的原因，破折号后面是这条原因具体是什么样子。

**这几种情况选 C#：**

- **开发速度最要紧** —— 工具生态很丰富
- **团队精通 .NET** —— 已有的知识和技能都用得上
- **企业集成** —— 大量使用微软的生态
- **性能要求适中** —— 性能够用
- **界面丰富的应用程序** —— WPF、WinUI、Blazor 应用程序
- **做原型和 MVP** —— 能很快上市

**这几种情况选 Rust：**

- **性能至关重要** —— 很吃 CPU 或内存的应用程序
- **资源限制要紧** —— 嵌入式、边缘计算、无服务器
- **长期运行的服务** —— Web 服务器、数据库、系统服务
- **系统级编程** —— 操作系统组件、驱动程序、网络工具
- **可靠性要求高** —— 金融系统、安全关键的应用程序
- **并发或并行的任务** —— 高吞吐量的数据处理

> **📖 名词解释**
> - **生态（ecosystem）**：围绕一个工具或框架，大家做好的一整套现成的库、文档和辅助工具。
> - **企业集成（enterprise integration）**：把新系统和公司里已有的系统连起来，一起干活。
> - **原型（prototype）**：为了快点试想法而写的、还没打算做正式的小程序。
> - **MVP（Minimum Viable Product，最小可行产品）**：功能刚好够用的第一版产品，先拿给人用，看方向对不对。
> - **上市时间（time to market）**：从开始做，到产品能拿出来给人用，中间花的时间。
> - **WPF、WinUI、Blazor**：微软提供的三种做应用程序界面的工具。WPF 和 WinUI 用来做 Windows 桌面应用的窗口和按钮；Blazor 用来做网页应用，让你用 C# 写网页里运行的代码。
> - **无服务器（serverless）**：在“云”上跑代码的一种办法（云就是租来用的远程电脑）。你不用自己买、自己管服务器，代码交给云平台，有用到的时候它才跑起来。
> - **嵌入式、边缘计算**：嵌入式系统是藏在家电、汽车、传感器这类设备里的小电脑系统；边缘计算是不把数据送到很远的大机房，而是在离用户、离设备近的小机房里就近处理。
> - **系统级编程（system-level programming）**：写操作系统这类“离硬件很近”的软件。**驱动程序**（driver）是操作系统用来和某种硬件设备“对话”的那段软件。**系统服务**是在后台一直运行着、随时给操作系统或别的程序帮忙的程序，没有窗口，不用人去点。
> - **安全关键（safety-critical）**：出了错会危及人身安全的，比如医疗设备、汽车、飞机里的控制程序。

### 迁移策略决策树：搬到 Rust，还是留在 C#？

决策树就是一张“一路回答问题”的问路图：从最上面的问题出发，按你的回答顺着线往下走，最后落到一个答案上。下面这张图从上往下读：方框是问题或者答案，线上的字是你的回答。

```mermaid
graph TD
    START["在考虑用 Rust？"]
    PERFORMANCE["性能要紧吗？"]
    TEAM["团队有时间学吗？"]
    EXISTING["已有大量 C# 代码吗？"]
    NEW_PROJECT["是新项目或新组件吗？"]
    
    INCREMENTAL["逐渐采用：<br/>• 先做命令行工具<br/>• 性能要紧的组件<br/>• 新的微服务"]
    
    FULL_RUST["全面采用 Rust：<br/>• 全新的项目<br/>• 系统级服务<br/>• 高性能 API"]
    
    STAY_CSHARP["继续用 C#：<br/>• 优化现有代码<br/>• 用上 .NET AOT 和各种性能功能<br/>• 考虑 .NET Native"]
    
    START --> PERFORMANCE
    PERFORMANCE -->|是| TEAM
    PERFORMANCE -->|否| STAY_CSHARP
    
    TEAM -->|是| EXISTING
    TEAM -->|否| STAY_CSHARP
    
    EXISTING -->|是| NEW_PROJECT
    EXISTING -->|否| FULL_RUST
    
    NEW_PROJECT -->|新的| FULL_RUST
    NEW_PROJECT -->|现有的| INCREMENTAL
    
    style FULL_RUST fill:#c8e6c9,color:#000
    style INCREMENTAL fill:#fff3e0,color:#000
    style STAY_CSHARP fill:#e3f2fd,color:#000
```

把图翻译成大白话：

- 图从“在考虑用 Rust？”出发，往下是第一个问题：“性能要紧吗？”
- “性能要紧吗？”答“否”，落到“继续用 C#”；答“是”，接着问：“团队有时间学吗？”
- “团队有时间学吗？”答“否”，也落到“继续用 C#”；答“是”，接着问：“已有大量 C# 代码吗？”
- “已有大量 C# 代码吗？”答“否”，落到“全面采用 Rust”；答“是”，接着问：“是新项目或新组件吗？”
- “是新项目或新组件吗？”答“新的”，落到“全面采用 Rust”；答“现有的”，落到“逐渐采用”。

三个终点各有三条建议：

- “全面采用 Rust”：全新的项目；系统级服务；高性能 API。
- “逐渐采用”：先做命令行工具；性能要紧的组件；新的微服务。
- “继续用 C#”：优化现有代码；用上 .NET AOT 和各种性能功能；考虑 .NET Native。

> **📖 名词解释**
> - **逐渐采用（incremental adoption）**：不一口气把整个程序都改写，而是一小块一小块地换成 Rust（第 15 章专门讲这个策略）。
> - **全新的项目（greenfield project）**：从零开始、不带旧代码的新项目。greenfield 的字面意思是“还没盖房子的绿地”。
> - **命令行工具（CLI tool）**：不用鼠标点窗口，靠打字输命令来用的程序。
> - **微服务（microservice）**：把一个大程序拆成许多各自独立运行的小程序，每个只管一件事，它们之间靠网络互相调用。
> - **API**：一个程序提供给别的程序调用的一组接口。
> - **.NET Native**：微软的另一种提前编译技术，同样把 C# 程序直接编译成机器码。

***
