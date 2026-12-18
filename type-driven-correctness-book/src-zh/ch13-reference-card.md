# 速查卡

> **全书 14 种以上“构造即正确”模式的速查**，配有：挑选模式的流程图、模式目录、组合规则、各个 crate 的对应表，还有一张“类型即保证”的小抄。
>
> **另请参阅：** 全部章节——这一章是整本书的查阅表。

这一章不讲新知识。它把全书讲过的写法归到一张卡上。你写到一半记不清了，回来查一眼就行。

先打个比方。

> **💡 生活比喻**
> 厨房墙上贴着一张纸。上面是“今天该做哪道菜”的判断办法；中间是“菜谱目录”，每道菜占一行，写着它防的是哪种事故、要多花多少工夫、做法在第几页；再下面是“哪几道菜可以搭配着做”；最后是“千万别这样做”的清单。做菜做到一半拿不准，抬头看一眼，用不着把整本菜谱从头翻一遍。
>
> 对应到程序里：菜谱是**模式**，也就是前人反复试过、好用的固定写法；墙上那张纸，就是这一章的速查卡；“它防的是哪种事故”，是表格里“能防住的 bug”一栏；“搭配着做”，是“组合规则”。

> **📖 名词解释**
> - **速查卡（reference card，直译是“参考卡”；英文里也叫 cheat sheet，就是“小抄”）**：把要点浓缩在一起、方便随时翻看的一页。书里有的地方把这一章叫作“参考卡”，说的是同一样东西。
> - **模式（pattern）**：前人反复试过、证明好用的固定写法，就像菜谱：照着做，菜就不会做砸。
> - **构造即正确（correct-by-construction）**：把规矩直接做进类型里，错的东西从一开始就造不出来。
> - **流程图（flowchart）**：一张“问问题、走分支”的图。顺着回答一路走下去，就知道该选哪个模式。
> - **模式目录（pattern catalogue）**：把所有模式列成一张清单，每个配一句说明。
> - **组合规则（composition rules）**：哪两个模式可以搭配着用，搭配起来又多出了什么保证。
> - **crate 对应表（crate mapping）**：crate 是一个“包”（一整个程序或一个库）。这张表说的是：一个项目的代码分成几个部分，每个部分分别适合用哪些模式。
> - **类型即保证（types as guarantees）**：把“我想要什么保证”翻译成“该用什么样的类型”。

## 速查：“构造即正确”的模式

### 怎样挑选模式

先打个比方。

> **💡 生活比喻**
> 厨房里有两罐白色粉末，一罐盐、一罐糖，罐子长得一模一样。开炒之前，你先问自己一句：“这一把要是抓错了，是不是整锅都毁了？”
>
> - **是，整锅都毁了**：再问一句：“能不能换罐子——把盐罐的口做成方的，糖罐的口做成圆的，配上的勺子只伸得进自己的罐子，让人根本抓不错？”
>   - **能**：就换罐子。
>   - **不能**：只能一边炒一边尝，再多试做很多炉。
> - **不会，顶多味道差一点**：炒的时候尝一口就够了。
>
> 对应到程序里：换罐子，是把规矩写进类型里，也就是“构造即正确”；一边炒一边尝，是运行时检查；多试做很多炉，是大量的测试。

下面这张图保持英文原样。它是一棵“问题树”，图里的 ├──、└──、│ 只是画树枝用的线条，不是代码。

```text
Is the bug catastrophic if missed?
├── Yes → Can it be encoded in types?
│         ├── Yes → USE CORRECT-BY-CONSTRUCTION
│         └── No  → Runtime check + extensive testing
└── No  → Runtime check is fine
```

把图翻译成大白话：

- **这个 bug 要是漏掉了，会不会造成灾难性的后果？**
  - **会**：接着问，这条规矩能不能写进类型里？
    - **能**：用“构造即正确”。图里大写的 USE CORRECT-BY-CONSTRUCTION，就是“用构造即正确”。
    - **不能**：在运行时检查，再加上大量的测试。
  - **不会**：运行时检查就够了。

> **📖 名词解释**
> - **灾难性的（catastrophic）**：后果极其严重、出了就收不回来的那种。
> - **写进类型里（encoded in types）**：让编译器靠类型替你把关。写不进类型里的规矩，编译器管不了，只能等程序跑起来再检查。
> - **运行时检查（runtime check）**：程序跑的时候，用 `if` 这样的判断去查。这时菜已经下锅，问题只能等到那一刻才发现。

### 模式目录

下表每一行是一个模式。模式名后面括号里的英文，是它的原名，方便你对照。“关键 trait / 类型”一栏，是每个模式最有代表性的那行代码，照原样留着，方便你对着查。“运行时开销”说的是：程序跑起来以后，这个模式要多花的工夫。“零”就是一点都不多花。

| # | 模式 | 关键 trait / 类型 | 能防住的 bug | 运行时开销 | 讲它的章 |
|---|---------|---------------|----------|:------:|---------|
| 1 | 类型化的命令（Typed Commands） | `trait IpmiCmd { type Response; }` | 回应类型搞错 | 零 | 第 2 章 |
| 2 | 只能用一次的类型（Single-Use Types） | `struct Nonce`（不带 `Clone` / `Copy`） | nonce 或密钥被重复使用 | 零 | 第 3 章 |
| 3 | 能力令牌（Capability Tokens） | `struct AdminToken { _private: () }` | 越权访问 | 零 | 第 4 章 |
| 4 | 类型状态（Type-State） | `Session<Active>` | 违反协议 | 零 | 第 5 章 |
| 5 | 量纲类型（Dimensional Types） | `struct Celsius(f64)` | 单位搞混 | 零 | 第 6 章 |
| 6 | 经过校验的边界（Validated Boundaries） | `struct ValidFru`（通过 `TryFrom` 得到） | 用了没校验过的数据 | 解析一次 | 第 7 章 |
| 7 | 能力混入（Capability Mixins） | `trait FanDiagMixin: HasSpi + HasI2c` | 要用的总线不存在 | 零 | 第 8 章 |
| 8 | 幻影类型（Phantom Types） | `Register<Width16>` | 宽度或方向对不上 | 零 | 第 9 章 |
| 9 | 哨兵值 → `Option`（Sentinel → Option） | `Option<u8>`（不用 `0xFF`） | 把哨兵值当成真数据的 bug | 零 | 第 11 章 |
| 10 | 封闭 trait（Sealed Traits） | `trait Cmd: private::Sealed` | 外部代码写出不健全的实现 | 零 | 第 11 章 |
| 11 | 非穷尽枚举（Non-Exhaustive Enums） | `#[non_exhaustive] enum Sku` | `match` 悄悄漏掉情况 | 零 | 第 11 章 |
| 12 | 类型状态构造器（Typestate Builder） | `DerBuilder<Set, Missing>` | 造出残缺不全的对象 | 零 | 第 11 章 |
| 13 | `FromStr` 校验（FromStr Validation） | `impl FromStr for DiagLevel` | 用了没校验的字符串输入 | 解析一次 | 第 11 章 |
| 14 | 常量泛型定长（Const-Generic Size） | `RegisterBank<const N: usize>` | 缓冲区大小对不上 | 零 | 第 11 章 |
| 15 | 安全的 `unsafe` 包装（Safe `unsafe` Wrapper） | `MmioRegion::read_u32()` | 没人把关的 MMIO / FFI | 零 | 第 11 章 |
| 16 | 异步的类型状态（Async Type-State） | `AsyncSession<Active>` | 异步代码里违反协议 | 零 | 第 11 章 |
| 17 | 常量断言（Const Assertions） | `SdrSensorId<const N: u8>` | 不合法的编译期 ID | 零 | 第 11 章 |
| 18 | 会话类型（Session Types） | `Chan<SendRequest>` | 通道操作顺序错乱 | 零 | 第 11 章 |
| 19 | 用 `Pin` 固定自引用结构（Pin Self-Referential） | `Pin<Box<StreamParser>>` | 结构体内部的指针悬空 | 零 | 第 11 章 |
| 20 | RAII / `Drop` | `impl Drop for Session` | 从任何一条退出路径离开时泄漏资源 | 零 | 第 11 章 |
| 21 | 错误类型层级（Error Type Hierarchy） | `#[derive(Error)] enum DiagError` | 错误被悄悄吞掉 | 零 | 第 11 章 |
| 22 | `#[must_use]` | `#[must_use] struct Token` | 值被悄悄丢掉 | 零 | 第 11 章 |

> **📖 名词解释**
> - **越权访问（unauthorised access）**：没有得到授权，就去做了那件事。
> - **不健全（unsound）**：实现里有漏洞，会破坏类型系统许下的保证。
> - **MMIO（Memory-Mapped I/O，内存映射输入输出）**：把硬件寄存器映射到内存地址上。程序读写这些地址，就是在跟硬件打交道。
> - **FFI（Foreign Function Interface，外部函数接口）**：Rust 代码去调用 C 语言等其他语言写好的函数时，走的那座“桥”。
> - **常量断言（const assertion）**：在编译期检查一个条件成不成立，不成立就编译不过。

### 组合规则

先打个比方。

> **💡 生活比喻**
> 实验室门口挂着一块进度牌，写着“现在做到第 3 步”。牌子谁都能去翻，这可不行。于是再加一条规矩：只有刷过门禁卡的人，才能翻这块牌。进度牌管的是“现在在哪一步”，门禁卡管的是“你有没有资格”。两样各管一件事，合在一起，就多出一条保证：只有有资格的人，才能把实验往前推进一步。
>
> 对应到程序里：进度牌是类型状态（第 5 章），门禁卡是能力令牌（第 4 章）。它们合起来，就是下面清单的第一行。清单里每一行都是这样读：等号左边是搭在一起的两个模式，等号右边是合起来多出来的保证。

下面的清单保持英文原样。

```text
Capability Token + Type-State = Authorised state transitions
Typed Command + Dimensional Type = Physically-typed responses
Validated Boundary + Phantom Type = Typed register access on validated config
Capability Mixin + Typed Command = Bus-aware typed operations
Single-Use Type + Type-State = Consume-on-transition protocols
Sealed Trait + Typed Command = Closed, sound command set
Sentinel → Option + Validated Boundary = Clean parse-once pipeline
Typestate Builder + Capability Token = Proof-of-complete construction
FromStr + #[non_exhaustive] = Evolvable, fail-fast enum parsing
Const-Generic Size + Validated Boundary = Sized, validated protocol buffers
Safe unsafe Wrapper + Phantom Type = Typed, safe MMIO access
Async Type-State + Capability Token = Authorised async transitions
Session Types + Typed Command = Fully-typed request-response channels
Pin + Type-State = Self-referential state machines that can't move
RAII (Drop) + Type-State = State-dependent cleanup guarantees
Error Hierarchy + Validated Boundary = Typed parse errors with exhaustive handling
#[must_use] + Single-Use Type = Hard-to-ignore, hard-to-reuse tokens
```

把清单翻译成大白话：

- 能力令牌 + 类型状态 = 经过授权的状态转换
- 类型化的命令 + 量纲类型 = 带物理单位的类型化回应
- 经过校验的边界 + 幻影类型 = 在校验过的配置上，做带类型的寄存器访问
- 能力混入 + 类型化的命令 = 知道总线情况（bus-aware）的类型化操作
- 只能用一次的类型 + 类型状态 = “每推进一步，就把旧状态用掉”的协议
- 封闭 trait + 类型化的命令 = 封闭的、健全的命令集合
- 哨兵值 → `Option` + 经过校验的边界 = 干净的“只解析一次”流水线（这一行搭在一起的是“哨兵值 → `Option`”和“经过校验的边界”）
- 类型状态构造器 + 能力令牌 = “已经完整构造好”的证明
- `FromStr` + `#[non_exhaustive]` = 可以演进、出错就立刻报错的枚举解析
- 常量泛型定长 + 经过校验的边界 = 大小已定、又经过校验的协议缓冲区
- 安全的 `unsafe` 包装 + 幻影类型 = 带类型的安全 MMIO 访问
- 异步的类型状态 + 能力令牌 = 经过授权的异步转换
- 会话类型 + 类型化的命令 = 完全类型化的“请求—回应”通道
- `Pin` + 类型状态 = 搬不了家的自引用状态机
- RAII（`Drop`）+ 类型状态 = 按状态决定怎么清理的保证
- 错误层级 + 经过校验的边界 = 带类型的解析错误，可以穷尽地处理
- `#[must_use]` + 只能用一次的类型 = 既难以忽视、又难以重复使用的令牌

> **📖 名词解释**
> - **状态转换（state transition）**：从“现在这一步”走到“下一步”。
> - **可以演进（evolvable）**：以后还能往上加新的情况，已有的代码不会因此悄悄出错。
> - **出错就立刻报错（fail-fast）**：一发现问题马上报错，不拖着。
> - **穷尽地处理（exhaustive handling）**：把每一种情况都写到，漏掉一种，编译器就报错。

### 别这样做：要避开的反模式

下表每一行：左边是错误的写法，也就是“反模式”；中间是它错在哪里，右边是正确的做法。

| 反模式（别这样做） | 为什么不对 | 正确的做法 |
|-------------|---------------|-------------------|
| `fn read_sensor() -> f64` | 没有单位——可能是 °C（摄氏度）、°F（华氏度），也可能是 RPM（每分钟转数） | `fn read_sensor() -> Celsius` |
| `fn encrypt(nonce: &[u8; 12])` | nonce 可以被重复使用（因为只是借来用） | `fn encrypt(nonce: Nonce)`（交出所有权，也就是 move） |
| `fn admin_op(is_admin: bool)` | 调用的人可以撒谎（随手填一个 `true`） | `fn admin_op(_: &AdminToken)` |
| `fn send(session: &Session)` | 对状态没有任何保证 | `fn send(session: &Session<Active>)` |
| `fn process(data: &[u8])` | 数据没有经过校验 | `fn process(data: &ValidFru)` |
| 给用完就该作废的密钥实现 `Clone` | “只能用一次”的保证就不管用了 | 不要派生 `Clone` |
| `let vendor_id: u16 = 0xFFFF` | 把哨兵值一路带在程序内部 | `let vendor_id: Option<u16> = None` |
| 带兜底默认值的 `fn route(level: &str)` | 拼错了也会悄悄用默认值，不报错 | `let level: DiagLevel = s.parse()?` |
| 字段还没填，就调用 `Builder::new().finish()` | 造出了一个残缺的对象 | 用类型状态构造器：`finish()` 这道门，只对 `Set` 状态开放 |
| 给大小固定的硬件缓冲区用 `let buf: Vec<u8>` | 大小只能在运行时检查 | `RegisterBank<4096>`（常量泛型） |
| 到处散落着赤裸裸的 `unsafe { ptr::read(...) }` | 有 UB（未定义行为）的风险，还没法审计 | `MmioRegion::read_u32()` 这样的安全包装 |
| `async fn transition(&mut self)` | 可写借用强制不了状态 | `async fn transition(self) -> NextState` |
| 靠手动调用 `fn cleanup()` | 提前返回或者 panic 的时候，会忘了调用 | `impl Drop`——编译器会自动插入调用 |
| `fn op() -> Result<T, String>` | 错误只是一段不透明的文字，看不出是哪一种，没法按变体分别处理 | `fn op() -> Result<T, DiagError>`，用枚举 |

> **📖 名词解释**
> - **反模式（anti-pattern）**：看着省事、其实会留下 bug 的写法。
> - **兜底默认值（fallback）**：正常情况都对不上时，退一步用的那个默认值。
> - **派生（derive）**：用 `#[derive(...)]` 让编译器自动替你写出 `Clone` 这样的实现。
> - **UB（undefined behaviour，未定义行为）**：程序做了语言规矩不允许的事。之后会发生什么都没准：可能崩溃，也可能悄悄算错。
> - **审计（audit）**：一行一行检查代码，确认它没问题。`unsafe` 散得到处都是，就很难一处一处查过去，所以说“没法审计”。

### 对应到诊断代码库：各模块用哪些模式

下表说的是：一个诊断项目的代码库（codebase，也就是一个项目的全部代码）里，每个模块分别适合用哪些模式。括号里写的是具体用在什么东西上。

| 模块 | 适合用的模式 |
|---------------------|----------------------|
| `protocol_lib` | 类型化的命令、类型状态的会话 |
| `thermal_diag` | 能力混入、量纲类型 |
| `accel_diag` | 经过校验的边界、幻影寄存器 |
| `network_diag` | 类型状态（链路训练）、能力令牌 |
| `pci_topology` | 幻影类型（寄存器宽度）、经过校验的配置、哨兵值 → `Option` |
| `event_handler` | 只能用一次的审计令牌、能力令牌、`FromStr`（用在 `Component` 上） |
| `event_log` | 经过校验的边界（SEL 记录的解析） |
| `compute_diag` | 量纲类型（温度、频率） |
| `memory_diag` | 经过校验的边界（SPD 数据）、量纲类型 |
| `switch_diag` | 类型状态（端口枚举）、幻影类型 |
| `config_loader` | `FromStr`（用在 `DiagLevel`、`FaultStatus`、`DiagAction` 上） |
| `log_analyzer` | 经过校验的边界（`CompiledPatterns`） |
| `diag_framework` | 类型状态构造器（`DerBuilder`）、会话类型（诊断编排器↔工人线程） |
| `topology_lib` | 常量泛型的寄存器组、安全的 MMIO 包装 |

> **📖 名词解释**
> - **模块（module）**：代码库里按功能分开的一块。表里反引号里的名字，就是各个模块的名字。
> - **链路训练（link training）**：两块 PCIe 设备建立连接时要一步一步走完的流程（第 5 章）。
> - **端口枚举（port enumeration）**：把一台设备上的各个端口一个一个数出来、列成清单。
> - **SPD（Serial Presence Detect，串行存在检测）**：内存条上自带的一小块存储，记着这根内存条的厂家、容量、速度等信息。
> - **编排器（orchestrator）和工人（worker）**：编排器是负责派活的那部分；工人是领了活自己埋头干活的线程（thread，程序里一条独立干活的流水线）。中间的 ↔ 表示两者之间来回传递消息。

### 类型即保证——快速对照

先打个比方。

> **💡 生活比喻**
> 游泳馆的更衣柜要用钥匙牌。想要什么样的保证，就得有对应的做法：
>
> - “存在‘交过押金’这回事”：馆方真的发行了一种钥匙牌。
> - “我交过押金”：我手里真的拿着一块这样的牌子。
> - “有牌子，就能开柜子”：前台有一台机器，只认这种牌子。递进去，它就吐出柜门钥匙。
> - “两样都得有”：柜门上装两个锁，钥匙牌和手环要一起出示。
> - “两样有一样就行”：钥匙牌或者手环，出示任意一样都能进。
> - “永远成立”：进门这一步什么证明都不要，谁来都行。
> - “不可能”：馆方根本没发行过这种东西，你想出示也拿不出来。
>
> 对应到程序里：钥匙牌是一种类型；手里那块牌子，是这个类型的一个值；前台那台机器，是函数；柜门上的两个锁，是元组（或者两个参数）；“有一样就行”，是枚举或者 `Result`；“什么证明都不要”，是单元类型 `()`；“拿不出来”，是 never 类型 `!`。

下表把“保证”和 Rust 里的写法对上号：左边是想要的那句保证，中间是 Rust 里对应的东西，右边是例子。

| 保证 | Rust 里对应的东西 | 例子 |
|-----------|----------------|---------|
| “存在这样一份证明” | 一个类型 | `AdminToken` |
| “我手里有这份证明” | 这个类型的一个值 | `let tok = authenticate()?;` |
| “有 A 就能得到 B” | 函数 `fn(A) -> B` | `fn activate(AdminToken) -> Session<Active>` |
| “A 和 B 都成立” | 元组 `(A, B)`，或者多个参数 | `fn op(a: &AdminToken, b: &LinkTrained)` |
| “A 或者 B” | `enum { A(A), B(B) }` 或者 `Result<A, B>` | `Result<Session<Active>, Error>` |
| “永远成立” | `()`（单元类型） | 永远造得出来 |
| “不可能” | `!`（never 类型）或者 `enum Void {}` | 永远造不出来 |

> **📖 名词解释**
> - **元组（tuple）**：把几个值按顺序捆成一捆的类型，比如 `(A, B)`。一个函数收两个参数，效果也一样：两样都得给齐。
> - **单元类型（unit type）`()`**：只有一个值的类型，这个值就是 `()` 本身，意思是“什么结果都不带”。不用任何条件就能写出 `()`，所以说它“永远造得出来”。
> - **never 类型（never type）`!`**：永远造不出值的类型，所以拿它当证明的东西“永远造不出来”。`enum Void {}` 是一个什么变体都没有的枚举，同样造不出值。
> - **构造（construct）**：在这里指“造出某个类型的一个值”。
> - **`authenticate`、`tok`**：`authenticate` 是“验证身份”；`tok` 是 token（令牌）的缩写。

---
