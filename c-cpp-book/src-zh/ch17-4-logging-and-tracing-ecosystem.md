## 日志和追踪：从 syslog/printf 到 `log` + `tracing` {#logging-and-tracing-syslogprintf--log--tracing}

> **你将学到什么：** Rust 的两层日志结构（门面 + 后端）、`log` 和 `tracing` 这两个 crate、带 span 的结构化日志，以及它们怎样代替用 `printf`/`syslog` 调试的老办法。

先打个比方。

> **💡 生活比喻**
> 把记日志想成寄信。寄信的人只管把信投进门口的邮筒：投信口全国都长一个样，所以不管是谁、在哪儿寄，动作都一样。信被取走之后由哪辆车送、走哪条路、最后送进哪个仓库，寄信人一概不用操心——那是快递公司的事。至于这栋楼请哪一家快递公司，由楼的主人说了算。
>
> 对应到程序里：寄信的人是写日志的代码；全国统一的邮筒是**门面**（facade）；把信真正送出去的快递公司是**后端**（backend），日志最后写到屏幕、文件还是系统日志，都是它的事；挑快递公司的楼主人，是能直接运行的那个程序。

C++ 写诊断代码时，通常直接用 `printf`、`syslog`，或者自己搭一套日志框架。Rust 则有一套标准化的两层日志结构：一个**门面** crate（`log` 或 `tracing`），加一个**后端**（backend，真正负责写日志的那个实现）。

> **📖 名词解释**
> - **日志（logging）**：程序运行时把自己做过的事一条条记下来，出了问题好往回查。
> - **追踪（tracing）**：比日志更进一步。不光记“发生了什么”，还记“这件事是在哪一步、哪项任务里发生的”，能把一件事从头到尾串起来看。
> - **诊断代码（diagnostic code）**：专门用来检查和报告“程序现在状态怎么样”的代码，比如读传感器温度、报告硬件故障。
> - **`printf` 和 `syslog`**：写 C/C++ 程序时常用的两个函数。`printf` 把一行字打印到屏幕上；`syslog` 把一条记录写进**系统日志**——操作系统替全机程序统一保管的一本流水账。
> - **框架（framework）**：别人写好的一整套工具骨架，把自己的东西填进去就能用。
> - **门面（facade）和后端（backend）**：门面是统一对外的“投信口”，写日志的代码只跟它打交道；后端是真正干活的日志记录器（logger），日志写到哪儿、长什么样由它决定。
> - **crate**：一个“包”，可能是一整个程序，也可能是一个库。
> - **库（library）和可执行程序（binary）**：库是给别人借来用的一包代码，自己不能单独运行；可执行程序是能直接运行的那个程序。

### `log` 门面——Rust 通用的日志接口

先打个比方。

> **💡 生活比喻**
> 学校广播站的通知分等级。“教学楼着火，马上撤离”最要紧；“明天有雨，记得带伞”是提醒；“下午三点开会”是普通通知；再往后，是只给广播站自己人看的工作细节，一直细到“几点几分查过哪一台设备”。听的人还可以定一个门槛：“普通通知以下的，别念给我听。”
>
> 对应到程序里：通知的等级就是**级别**（level），`log` 一共分 5 级；门槛就是过滤规则，这一节靠环境变量 `RUST_LOG` 来定。

> **📖 名词解释**
> - **级别（level）**：一条日志有多要紧。`log` 从重到轻分 5 级：`error!`（出错了）、`warn!`（要留神）、`info!`（正常运行的情况）、`debug!`（开发时才看的细节）、`trace!`（最细的一步一步）。
> - **宏（macro）**：会写代码的代码，像印章：编译之前替你盖出一模一样的一段代码。名字后面带 `!` 的 `info!`、`warn!` 这种写法就是宏。
> - **接口（API）**：一套现成的用法。大家都照同一套写法记日志，就不用管背后是哪个后端。
> - **`[dependencies]`**：`Cargo.toml` 里的一栏，写明项目要用哪些包、什么版本。`log = "0.4"` 的意思是“要用 `log` 这个包，版本要求是 0.4 系列”。
> - **`{id}`、`{temp}`**：字符串里留出来的空位，宏会把变量 `id`、`temp` 的值填进去。
> - **环境变量（environment variable）**：操作系统替程序记着的一张便签表，每条便签有一个名字和一段文字。

`log` 这个 crate 提供的宏，是照着 syslog 的严重程度级别来的。库只管用 `log` 的宏写日志；可执行程序负责挑一个后端：

```rust
// Cargo.toml
// [dependencies]
// log = "0.4"
// env_logger = "0.11"    # 可选的后端有很多，这只是其中一个

use log::{info, warn, error, debug, trace};

fn check_sensor(id: u32, temp: f64) {
    trace!("Reading sensor {id}");           // 最细的一级
    debug!("Sensor {id} raw value: {temp}"); // 开发时才看的细节

    if temp > 85.0 {
        warn!("Sensor {id} high temperature: {temp}°C");
    }
    if temp > 95.0 {
        error!("Sensor {id} CRITICAL: {temp}°C — initiating shutdown");
    }
    info!("Sensor {id} check complete");     // 正常运行时也记一笔
}

fn main() {
    // 初始化后端 —— 通常只在 main() 里做一次
    env_logger::init();  // 由环境变量 RUST_LOG 控制

    check_sensor(0, 72.5);
    check_sensor(1, 91.0);
}
```

`check_sensor` 检查一个传感器的温度：超过 85.0 摄氏度记一条 `warn!`，超过 95.0 摄氏度记一条 `error!`。`main` 先把后端准备好，再查两个传感器：0 号是 72.5 度，一切正常；1 号是 91.0 度，会触发高温警告。这些日志到底显示不显示，由下面这个环境变量说了算。

```bash
# Control log level via environment variable
RUST_LOG=debug cargo run          # Show debug and above
RUST_LOG=warn cargo run           # Show only warn and error
RUST_LOG=my_crate=trace cargo run # Per-module filtering
RUST_LOG=my_crate::gpu=debug,warn cargo run  # Mix levels
```

`#` 后面是英文注释，中文意思如下：

- `RUST_LOG=debug cargo run`：显示 debug 级，以及比它更要紧的 info、warn、error。
- `RUST_LOG=warn cargo run`：只显示 warn 和 error。
- `RUST_LOG=my_crate=trace cargo run`：按模块过滤，只给 `my_crate` 这个包打开到 trace 级。
- `RUST_LOG=my_crate::gpu=debug,warn cargo run`：混着设级别。`my_crate::gpu` 这个模块打开到 debug 级，其余地方一律只到 warn 级。

`RUST_LOG=debug cargo run` 这种写法的意思是：只给这一次运行设上 `RUST_LOG` 这个环境变量，然后运行程序。门槛定在哪一级，就显示那一级和比它更要紧的日志。想换门槛，改环境变量就行，不用重新编译。

### 和 C++ 的对照

下表左边是 C++ 的写法，中间是 Rust 里对应的写法，右边是说明。表里新出现的名字，在表后有解释。

| C++ | Rust（`log`） | 说明 |
|-----|-------------|-------|
| `printf("DEBUG: %s\n", msg)` | `debug!("{msg}")` | 格式在编译时就检查 |
| `syslog(LOG_ERR, "...")` | `error!("...")` | 日志送到哪里，由后端决定 |
| `#ifdef DEBUG` 把日志调用包起来 | 设了 `max_level` 之后，`trace!` / `debug!` 在编译时就被去掉 | 关掉时零成本 |
| 自己写的 `Logger::log(level, msg)` | `log::info!("...")`——所有 crate 都用同一套接口 | 通用的门面，后端可以随时换 |
| 每个文件各设各的日志详细程度 | `RUST_LOG=crate::module=level` | 靠环境变量设置，不用重新编译 |

一句话看这张表：C++ 里打印、写系统日志、关日志各用各的办法；Rust 里全走同一个门面，换后端、调门槛都不用改写记日志的那一行代码。

> **📖 名词解释**
> - **`printf("DEBUG: %s\n", msg)`**：C 里打印一行字的老办法。`DEBUG:` 是人手写上去的标记，`%s` 是留给字符串的空位，会把 `msg` 的内容填进去，`\n` 是换行。Rust 这边换成 `debug!("{msg}")`：级别直接写在宏的名字里，`{msg}` 同样是空位。而且空位里写的变量名要是拼错了，编译器会当场报错，不让你把程序编出来——这就是“格式在编译时就检查”。
> - **`syslog(LOG_ERR, "...")`**：往系统日志里写一条，`LOG_ERR` 表示“错误”这个严重程度。Rust 这边只管写 `error!("...")`，不用操心日志最后送到哪里。
> - **`#ifdef DEBUG`**：C 和 C++ 的条件编译指令。用它把打印语句包起来，意思是“只有编译时定义了 `DEBUG` 这个开关，中间这些打印语句才算数”：调试版里定义了 `DEBUG`，它们才编进去；正式版里不定义，它们就不编进去。
> - **`max_level`**：`log` 允许在编译时定一个“最高记到哪一级”的门槛。门槛一定，比它更细的日志（比如 `trace!`、`debug!`）在编译时就被整个去掉，编出来的程序里连这几行代码都没有，运行时一点时间也不花。这就是“关掉时零成本”。
> - **`Logger::log(level, msg)`**：自己写的日志类 `Logger` 和它的方法 `log`，调用时要自己把级别和内容传进去。Rust 里所有 crate 都用 `log::info!("...")` 这同一套接口，所以叫“通用的门面”。
> - **详细程度（verbosity）**：日志记得多细。
> - **`RUST_LOG=crate::module=level`**：一个写法模板：包名、模块名、级别。模块（module）是把一组代码装在一起的小盒子，`::` 读作“……里的……”。

### `tracing` crate——带 span 的结构化日志

先打个比方。

> **💡 生活比喻**
> 普通的日志像一张便条，上面是一句写好的话：“0 号显卡温度 72.5。”人看得懂，可要让电脑去查“温度超过 80 的显卡有哪些”，它得先猜这句话里哪一段才是温度。
>
> **结构化字段**像一张登记表：每一格都有名字——“显卡编号：0”“温度：72.5”“ECC 错误数：0”。电脑照着名字直接取数，不用猜。
>
> **span** 像挂在胸前的工牌：进入“ECC 检查”这道工序时领一块，上面写着“显卡编号 0”。戴着它期间记的每一条，都自动带上工牌上的信息，一看就知道属于哪道工序。交回工牌时，还会记下这道工序是几点开始、几点结束的。
>
> 对应到程序里：登记表的格子，是 `info!` 里 `temp_celsius = 72.5` 这种“名字 = 值”；工牌是 span，由 `info_span!` 造出来；领工牌是 `span.enter()`。

> **📖 名词解释**
> - **作用域（scope）**：一对大括号包住的那段代码。“带计时的作用域”就是：从走进这段代码到走出去，`tracing` 替你记着时间。
> - **结构化字段（structured field）**：一条日志里“有名字的数据”，比如 `gpu_id=0`。它不是拼在句子里的文字，机器可以直接读。
> - **上下文（context）**：一条日志背后的背景：当时在哪个函数里、处理的是哪块显卡、属于哪项任务。
> - **订阅器（subscriber）**：`tracing` 里对“后端”的叫法。所有日志都会送到它那里，由它决定怎么写出来。`tracing-subscriber` 就是一个现成的订阅器 crate。
> - **功能开关（feature）**：crate 的小附件，要用就得在 `Cargo.toml` 里点名打开。`features = ["env-filter"]` 的意思是：打开 `tracing-subscriber` 名叫 `env-filter` 的功能，这样才能写 `.with_env_filter(...)` 那一行。
> - **`&[u8]`**：借来用的一串字节，`u8` 是 0 到 255 的整数。
> - **ECC**：内存用的“纠错码”，能发现并改正内存里的某些错误。`ecc_errors` 就是查到的错误个数。

`tracing` 在 `log` 的基础上多加了两样东西：**结构化字段**（structured fields）和 **span**（带计时的作用域）。写诊断代码时，常常想留住“这件事是在什么背景下发生的”，也就是上下文（context）。这时候这两样东西特别有用：

```rust
// Cargo.toml
// [dependencies]
// tracing = "0.1"
// tracing-subscriber = { version = "0.3", features = ["env-filter"] }

use tracing::{info, warn, error, instrument, info_span};

#[instrument(skip(data), fields(gpu_id = gpu_id, data_len = data.len()))]
fn run_gpu_test(gpu_id: u32, data: &[u8]) -> Result<(), String> {
    info!("Starting GPU test");

    let span = info_span!("ecc_check", gpu_id);
    let _guard = span.enter();  // 这段作用域里的日志都自动带上 gpu_id

    if data.is_empty() {
        error!(gpu_id, "No test data provided");
        return Err("empty data".to_string());
    }

    // 结构化字段 —— 机器能直接解析，而不只是把值拼进一段文字
    info!(
        gpu_id,
        temp_celsius = 72.5,
        ecc_errors = 0,
        "ECC check passed"
    );

    Ok(())
}

fn main() {
    // 初始化 tracing 的订阅器（subscriber）
    tracing_subscriber::fmt()
        .with_env_filter("debug")  // 也可以改用 RUST_LOG 环境变量
        .with_target(true)          // 显示模块路径
        .with_thread_ids(true)      // 显示线程 ID
        .init();

    let _ = run_gpu_test(0, &[1, 2, 3]);
}
```

`run_gpu_test` 这里戴了两层工牌。外层那块是 `#[instrument]` 自动配的，上面有 `gpu_id` 和 `data_len`（数据有几个字节）；传进来的那一大串 `data` 本身不抄上去。内层那块是手动的：用 `info_span!` 造出名叫 `ecc_check` 的工牌，再 `enter()` 戴上。`main` 负责把订阅器准备好。`#[instrument]` 那一行怎么写，下面有一小节专门讲。

用 `tracing-subscriber` 时，输出长这样：

```rust
2026-02-15T10:30:00.123Z DEBUG ThreadId(01) run_gpu_test{gpu_id=0 data_len=3}: my_crate: Starting GPU test
2026-02-15T10:30:00.124Z  INFO ThreadId(01) run_gpu_test{gpu_id=0 data_len=3}:ecc_check{gpu_id=0}: my_crate: ECC check passed gpu_id=0 temp_celsius=72.5 ecc_errors=0
```

这两行日志从左往右读：

- 最前面的 `2026-02-15T10:30:00.123Z` 是时间戳，精确到千分之一秒；末尾的 `Z` 表示用的是世界标准时间。
- `DEBUG`、`INFO` 是这一条的级别。
- `ThreadId(01)` 是线程编号，也就是“哪个工人”写的这条。
- `run_gpu_test{gpu_id=0 data_len=3}` 是外层工牌：函数名加上它的字段。传进去的数据是 `&[1, 2, 3]`，一共 3 个字节，所以 `data_len=3`。
- 第二行多出来的 `ecc_check{gpu_id=0}` 是内层工牌：写这条日志时正戴着它。
- `my_crate` 是目标（target），也就是发日志的代码在哪个模块里。
- 最后是那句消息，后面跟着这条日志自己的结构化字段：`gpu_id=0 temp_celsius=72.5 ecc_errors=0`。

### `#[instrument]`——自动创建 span

先打个比方。

> **💡 生活比喻**
> 还是工牌的比方。给函数贴上 `#[instrument]`，就像在它门口派了一位自动登记员：谁进这个函数，登记员就照着门牌上的函数名发一块工牌，再把来人带的每一样东西（参数）抄在工牌上。这样，函数里记的每一条日志都自动带着“函数名、参数是多少”，不用你手写。有东西太大或者不方便公开，可以嘱咐登记员“这一样别抄”；想多写几项自己算出来的，也可以。

`#[instrument]` 这个属性会自动创建一个 span：名字就是函数名，参数也一并记进去：

```rust
use tracing::instrument;

#[instrument]
fn parse_sel_record(record_id: u16, sensor_type: u8, data: &[u8]) -> Result<(), String> {
    // 这个函数里的每一条日志都自动带上：
    // record_id、sensor_type 和 data（前提是 data 的类型实现了 Debug）
    tracing::debug!("Parsing SEL record");
    Ok(())
}

// skip：把太大或太敏感的参数排除在 span 之外
// fields：加上自己算出来的字段
#[instrument(skip(raw_buffer), fields(buf_len = raw_buffer.len()))]
fn decode_ipmi_response(raw_buffer: &[u8]) -> Result<Vec<u8>, String> {
    tracing::trace!("Decoding {} bytes", raw_buffer.len());
    Ok(raw_buffer.to_vec())
}
```

对照前面的输出格式，进到 `parse_sel_record` 时会有一块这样的工牌：`parse_sel_record{record_id=… sensor_type=… data=…}`，等号后面就是当时传进来的参数。第二个函数的工牌上没有 `raw_buffer`，只有一项 `buf_len`，写着它有几个字节。

> **📖 名词解释**
> - **属性（attribute）**：写在 `#[...]` 里、贴在代码上方的标签，用来告诉编译器一些额外的话。`#[instrument]` 的意思是“给下面这个函数配一块工牌”。
> - **`Debug`**：一张能力清单（trait），做到它的类型知道怎么把自己打印成文字给人看。参数的类型没做到这张清单，就抄不到工牌上，所以注释里说“前提是实现（impl）了 Debug”。
> - **SEL 和 IPMI**：都是管理服务器（机房里的大电脑）时用的东西。SEL 是“系统事件日志”，记硬件上发生的事；IPMI 是远程管理服务器硬件的一套约定。这里不用弄懂它们，只看 span 是怎么建的就行。
> - **`Vec<u8>`**：一串字节的列表，可以改动大小。
> - **`Result<(), String>`**：成功时什么都不带，失败时带一段文字说明原因。

### `log` 还是 `tracing`：该用哪个

下表从几个方面比较两者。

| 方面 | `log` | `tracing` |
|--------|-------|-----------|
| **复杂度** | 简单——只有 5 个宏 | 更丰富——有 span、字段和插桩（instrument） |
| **结构化数据** | 只能把值填进一段文字 | 键值对字段：`info!(gpu_id = 0, "msg")` |
| **计时 / span** | 没有 | 有——`#[instrument]`、`span.enter()` |
| **异步支持** | 基本的 | 一等支持——span 能越过 `.await` 继续带着 |
| **兼容性** | 通用的门面 | 和 `log` 兼容（带一个 `log` 桥接层） |
| **什么时候用** | 简单的应用程序、库 | 诊断工具、异步代码、可观测性 |

> **建议**：正式上线的诊断类项目（带结构化输出的诊断工具），用 `tracing`；简单的库、想把依赖减到最少的，用 `log`。`tracing` 自带一层兼容层，所以那些用 `log` 的宏写日志的库，接到 `tracing` 的订阅器上照样能工作。

> **📖 名词解释**
> - **插桩（instrument）**：在代码里加上“记录自己进出”的标记，比如给函数贴 `#[instrument]`。
> - **键值对字段**：一个名字配一个值，像登记表上的一格。`info!(gpu_id = 0, "msg")` 就是记一条消息 `msg`，同时带上 `gpu_id = 0` 这一格。
> - **`.await` 和异步（async）**：异步是发起一件事之后不站在原地干等，等它有结果了再回来处理；`.await` 就是那个“停下来等结果”的地方。等的时候，别的任务会插进来干活。`tracing` 记得“回来的时候还戴着哪块工牌”，所以 span 能越过 `.await` 一直有效。
> - **`log` 桥接层（bridge）**：一座小桥。只会 `log` 那套用法的库，通过它也能接到 `tracing` 的订阅器上。
> - **可观测性（observability）**：从程序外面能看清它里面正在干什么的能力。日志和追踪都是它的手段。
> - **依赖（dependency）**：你的项目要用到的、别人写好的代码包。

### 后端有哪些可以选

| 后端 crate | 输出 | 适用场景 |
|--------------|--------|----------|
| `env_logger` | stderr，带颜色 | 开发时，简单的命令行工具 |
| `tracing-subscriber` | stderr，排好版的 | 正式产品里配合 `tracing` 用 |
| `syslog` | 系统的 syslog | Linux 系统服务 |
| `tracing-journald` | systemd journal（systemd 的日志） | 由 systemd 管理的服务 |
| `tracing-appender` | 轮换的日志文件 | 长期运行的守护进程 |
| `tracing-opentelemetry` | OpenTelemetry 收集器 | 分布式追踪 |

> **📖 名词解释**
> - **stderr（标准错误输出）**：程序除了正常输出之外的第二条输出通道，平时也连着屏幕。日志走这条通道，就不会和程序的正常结果混在一起。“带颜色”是说不同级别用不同颜色显示，一眼能认出哪条是错误。
> - **命令行工具**：不靠鼠标点窗口，而是在一个文字窗口里敲命令、看文字结果的小程序。
> - **系统服务（service）和守护进程（daemon）**：在后台长期运行、不跟人直接打交道的程序，比如网站的服务器程序。
> - **systemd 和 journal**：systemd 是 Linux 上负责启动、看管各种系统服务的“总管”；journal 是它保管的一本日志，可以用 `journalctl` 命令查看。
> - **轮换（rotating）日志文件**：写满一份就换一个新文件接着写，老文件另存或删掉，免得一个文件越长越大。
> - **OpenTelemetry 和收集器（collector）**：OpenTelemetry 是一套通用的标准，用来把追踪数据统一收集起来分析；收集器就是负责接收、汇总这些数据的那个中间站。
> - **分布式追踪（distributed tracing）**：一件事分散在许多台机器上一起完成，分布式追踪把它在每台机器上经过的步骤串起来看。

----
