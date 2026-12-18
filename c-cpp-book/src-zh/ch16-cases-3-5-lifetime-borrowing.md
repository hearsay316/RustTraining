# 案例 3：和框架通信 → 用生命周期来借用 {#case-study-3-framework-communication--lifetime-borrowing}

> **你将学到什么：** 怎样把 C++ 里“用裸指针和框架通信”的写法，换成 Rust 里基于生命周期的借用机制，消除悬空指针的风险，同时保持零成本抽象。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **框架（framework）**：别人写好的一副“骨架”，你的代码填进去干活。这里说的是诊断程序的主干，它负责调用各个诊断模块。
> - **诊断模块（diagnostic module）**：专门给电脑查某一类毛病的代码组件。诊断（diagnostic）就是“做体检、找毛病”。
> - **裸指针（raw pointer）**：C++ 里最普通的指针，比如 `DiagFramework*`。它只是一张记着“东西在哪儿”的便条，没有任何人替你核对这张便条还有没有效。
> - **悬空指针（dangling pointer）**：便条上的地址还在，可那格东西已经被收走了；照着便条去找，找到的是不属于自己的东西。
> - **未定义行为（undefined behavior，简称 UB）**：语言的规矩没有说明“这时会发生什么”的情况。程序可能崩溃，可能悄悄算错，也可能看起来一切正常——谁都说不准。
> - **生命周期（lifetime）**：给“借用关系能维持多久”做的标记，保证借来的东西还在用时，不会被主人扔掉。
> - **借用检查器（borrow checker）**：编译器里专门核对“借来的东西还在不在、能借用多久”的那一部分。
> - **零成本抽象（zero-cost abstraction）**：写起来更方便的语法，编译出来的代码和亲手写的高效代码一样快，不多花性能。

## C++ 的写法：用裸指针指向框架

先打个比方。

> **💡 生活比喻**
> 把框架想成一家公司，把各个诊断模块想成公司请来的帮手。帮手干活时要用公司的东西（比如公司的记录本）。
>
> C++ 的做法：每个帮手都把公司的地址抄在自己的小本子上。以后要用公司的东西，就照着地址找上门去。麻烦在于：万一公司哪天注销了（框架被销毁），小本子上的地址还留着。帮手照着找过去，要么找不到人，要么找错了地方——这就是悬空指针。所以帮手每次找上门，心里都在念叨：“但愿公司还在。”
>
> 对应到程序里：公司是框架；帮手是诊断模块；抄在小本子上的地址是裸指针 `m_pFramework`；“公司注销了，帮手还照着地址去找”，就是框架被销毁以后，模块还在用它。

```cpp
// C++ 原版代码：每个诊断模块都存着一个指向框架的裸指针
class DiagBase {
protected:
    DiagFramework* m_pFramework;  // 裸指针 —— 这东西归谁管？
public:
    DiagBase(DiagFramework* fw) : m_pFramework(fw) {}
    
    void LogEvent(uint32_t code, const std::string& msg) {
        m_pFramework->GetEventLog()->Record(code, msg);  // 但愿它还活着！
    }
};
// 问题：m_pFramework 是一个裸指针，没有任何生命周期保证
// 如果框架已经被销毁了，模块却还指着它 → 未定义行为（UB）
```

## Rust 的解法：带生命周期借用的 DiagContext

先换个规矩，再看代码。

> **💡 生活比喻**
> 还是那家公司请帮手干活，这回换了个规矩。
>
> Rust 的做法：帮手不许自己记公司的地址。每次公司派活，当场把这次要用的东西装进一个资料袋，**借**给帮手。袋子上贴着借用期限（生命周期 `'a`）。规矩只有一条：东西借出去、还在用的这段时间里，公司不能把它收走、扔掉，公司自己也不能散伙。活干完，资料袋交回去，这次借用就结束了。
>
> 这条规矩不是口头约定。程序还没跑，门卫（借用检查器）就把每一张借用期限核对过一遍：只要有可能是“公司都没了，资料袋还在用”，程序就编译不过。
>
> 对应到程序里：公司是框架；帮手是诊断模块；资料袋是上下文 `DiagContext`；袋子里装的东西，是 `&'a mut EventLogManager` 这些从框架借来的引用；借用期限是生命周期 `'a`；门卫是借用检查器。

Rust 的办法是：模块不存指向框架的指针。每次框架调用模块，都把一个上下文 `DiagContext` 当作参数**交**给模块。上下文里装的是从框架借来的引用，并且用生命周期 `'a` 标明：框架一定比这个上下文活得久。

```rust
// 示例：module.rs —— 借来用，不要存起来

/// 执行期间传给各个诊断模块的上下文。
/// 生命周期 'a 保证：框架一定比这个上下文活得更久。
pub struct DiagContext<'a> {
    pub der_log: &'a mut EventLogManager,
    pub config: &'a ModuleConfig,
    pub framework_opts: &'a HashMap<String, String>,
}

/// 模块是通过参数收到上下文的 —— 千万不要存指向框架的指针
pub trait DiagModule {
    fn id(&self) -> &str;
    fn execute(&mut self, ctx: &mut DiagContext) -> DiagResult<()>;
    fn pre_execute(&mut self, _ctx: &mut DiagContext) -> DiagResult<()> {
        Ok(())
    }
    fn post_execute(&mut self, _ctx: &mut DiagContext) -> DiagResult<()> {
        Ok(())
    }
}
```

> **📖 名词解释**
> - **上下文（context）**：调用的时候顺手交过去的一个“小包”，里面装着这次干活要用的东西。`DiagContext` 就是“诊断上下文”。
> - **`DiagContext<'a>`**：名字后面的 `<'a>` 是在声明“这个结构体里装有借用，它们的有效期都是 `'a`”。
> - **`&'a mut T` 和 `&'a T`**：贴着 `'a` 标签的借用。`&mut` 是可写借用（借来还能改），`&` 是只读借用。`EventLogManager` 是事件日志的管理者，`ModuleConfig` 是模块的配置，`HashMap<String, String>` 是一张“从一段文字查另一段文字”的查找表。
> - **`DiagResult<()>`**：一次操作的成功或失败（`Ok` / `Err`）；成功时不带任何结果（`()` 的意思是“什么都不带”）。
> - **trait `DiagModule`**：一张能力清单，规定诊断模块要会做哪些事。`id()` 报上自己的名字；`execute()` 干活，它拿到的 `ctx` 就是上下文；`pre_execute()` 和 `post_execute()` 是干活前后各做的一点事，默认什么都不做（直接返回 `Ok(())`）。

### 关键要点

- C++ 模块把一个指向框架的指针**存**起来（危险：万一框架先被销毁了呢？）
- Rust 模块是通过函数参数**收到**一个上下文——借用检查器保证：调用进行期间，框架一定还活着
- 没有裸指针，没有说不清的生命周期，也不用“但愿它还活着”

----

# 案例 4：什么都管的“万能对象” → 可组合的状态 {#case-study-4-god-object--composable-state}

## C++ 的写法：什么都堆在一起的大框架类

先打个比方。

> **💡 生活比喻**
> 你书桌上只有一个大抽屉，所有科目的东西全堆在里面：数学作业、体育服、实验器材、借书卡……想找任何一样东西，都得把整个抽屉翻一遍。想只把“数学作业”借给同学看，也办不到，只能把整个抽屉一起搬走。而且东西互相压着，抽走一件，旁边的一摞可能就倒了。
>
> 对应到程序里：大抽屉是 C++ 里的 `DiagFramework` 类，也就是“万能对象”；抽屉里的东西，是它存着的一堆字段（数据）；“只能把整个抽屉搬走”，是函数哪怕只用得上其中一点数据，也得拿到整个框架对象；“抽走一件，旁边一摞就倒”，就是代码注释里说的“所有东西都互相依赖”。

C++ 的写法就是这样：健康监控、GPU 诊断、PCIe 树、事件日志，还有好几个方法，全都塞在 `DiagFramework` 这一个类里。

```cpp
// C++ 原版代码：这个框架就是一个万能对象
class DiagFramework {
    // 健康监控的陷阱（trap）处理
    std::vector<AlertTriggerInfo> m_alertTriggers;
    std::vector<WarnTriggerInfo> m_warnTriggers;
    bool m_healthMonHasBootTimeError;
    uint32_t m_healthMonActionCounter;
    
    // GPU 诊断
    std::map<uint32_t, GpuPcieInfo> m_gpuPcieMap;
    bool m_isRecoveryContext;
    bool m_healthcheckDetectedDevices;
    // ... 另外还有 30 多个和 GPU 有关的字段
    
    // PCIe 树
    std::shared_ptr<CPcieTreeLinux> m_pPcieTree;
    
    // 事件日志
    CEventLogMgr* m_pEventLogMgr;
    
    // ... 另外几个方法
    void HandleGpuEvents();
    void HandleNicEvents();
    void RunGpuDiag();
    // 所有东西都互相依赖
};
```

> **📖 名词解释**
> - **万能对象（God object）**：也常译作“上帝对象”。一个什么都管的类：数据、流程、对外联络全堆在它一个人身上，又大又难改。
> - **字段（field）**：一个类（或结构体）里存的一项数据，比如 `m_alertTriggers`。
> - **GPU**：图形处理器，也就是显卡的核心部件。
> - **PCIe**：电脑里把各种设备连起来的高速通道。“PCIe 树”是按“谁接在谁下面”的关系排出来的一张设备“家谱”。
> - **`std::shared_ptr`**：C++ 里的智能指针。几个 `shared_ptr` 可以共用同一份东西，上面记着“现在有几人在用”。
> - **事件日志（event log）**：程序把“什么时候发生了什么事”一条条记下来的本子。

## Rust 的解法：可以组合的状态结构体

> **💡 生活比喻**
> 现在把大抽屉换成一排小收纳盒：健康监控的东西放一盒，GPU 诊断的东西放一盒，各管各的。要用哪一盒，就只拿出那一盒。想检查“健康监控盒”里的东西对不对，不用把别的盒搬出来。整理“GPU 盒”，也不会把健康监控那盒弄乱。
>
> 可组合，是说这几个盒子并不是各过各的：要用的时候，把它们一起摆到桌上就行。它们还是放在一起用的，只是各装各的。
>
> 对应到程序里：小收纳盒是 `HealthMonitorState`、`GpuDiagState` 这样的小结构体；“把几个盒子一起摆到桌上”，是框架 `DiagFramework` 把它们当作自己的字段装进来（`health`、`gpu`）。这就是“组合”。

Rust 的办法是把一大坨状态拆开：每一摊事情单独做成一个小结构体，只放自己用得着的字段；框架再把这些小结构体组合起来。

```rust
// 示例：main.rs —— 把状态拆成几个各管一摊的结构体

#[derive(Default)]
struct HealthMonitorState {
    alert_triggers: Vec<AlertTriggerInfo>,
    warn_triggers: Vec<WarnTriggerInfo>,
    health_monitor_action_counter: u32,
    health_monitor_has_boot_time_error: bool,
    // 只放和健康监控有关的字段
}

#[derive(Default)]
struct GpuDiagState {
    gpu_pcie_map: HashMap<u32, GpuPcieInfo>,
    is_recovery_context: bool,
    healthcheck_detected_devices: bool,
    // 只放和 GPU 有关的字段
}

/// 框架把这些状态组合起来用，而不是把所有东西平铺着直接归自己
struct DiagFramework {
    ctx: DiagContext,             // 执行上下文
    args: Args,                   // 命令行参数
    pcie_tree: Option<DeviceTree>,  // 用不着 shared_ptr
    event_log_mgr: EventLogManager,   // 自己拥有，不是裸指针
    fc_manager: FcManager,        // 故障代码管理
    health: HealthMonitorState,   // 健康监控状态 —— 它自己单独有一个结构体
    gpu: GpuDiagState,           // GPU 状态 —— 它自己单独有一个结构体
}
```

### 关键要点

- **好测试**：每个状态结构体都可以单独做单元测试
- **好读懂**：`self.health.alert_triggers` 对比 `m_alertTriggers`——一眼看得出数据归谁
- **放心重构**：修改 `GpuDiagState`，不会不小心影响到健康监控的处理
- **不会变成“方法大杂烩”**：只需要健康监控状态的函数，参数只要一个 `&mut HealthMonitorState`，不用把整个框架都传进去

> **📖 名词解释**
> - **单元测试（unit test）**：只检查一小块代码做得对不对的小测试。
> - **重构（refactoring）**：程序对外的表现不变，只把代码内部整理得更清楚、更好改。
> - **方法（method）和“方法大杂烩”（method soup）**：方法是写在类（或结构体）里面的函数。“方法大杂烩”是说一大堆方法全堆在一个类里，分不清哪个管哪一摊。
> - **`#[derive(Default)]`**：让结构体自动获得“默认值”：每个字段都先用它那种类型默认的值，比如 `0`、`false`、空列表。
> - **CLI**：命令行界面（Command-Line Interface），也就是在黑窗口里敲命令来运行程序；命令行参数，就是运行时跟在命令后面的那些选项。

----

# 案例 5：trait 对象——什么时候用它才是对的 {#case-study-5-trait-objects--when-they-are-right}

前面反复提醒“先用枚举”。那是不是什么都可以做成枚举呢？先打个比方。

> **💡 生活比喻**
> 枚举像老式电视机机身上的那几个按键：开机、音量加大、音量减小、换台。出厂（编译）的时候就已经定死，一共就这几个，以后多不出来。按到哪个键，电视机做哪件事，一种键对应一种做法。
>
> trait 对象像电视机旁边的 USB 插口。电视机（框架）不规定你会插什么设备：鼠标、U 盘、键盘都行，只要按 USB 的规矩做（实现 `DiagModule` 这张能力清单）。以后出了新设备，直接插上就能用，电视机不用改。
>
> 什么时候用哪种？种类在“出厂时”就全知道、以后不会增加，用按键（枚举）；种类以后还会不断增加，就留插口（trait 对象）。
>
> 对应到程序里：电视机是框架 `DiagFramework`；USB 的规矩是 trait `DiagModule`；插上去的各种设备是各种各样的诊断模块；`Vec<Box<dyn DiagModule>>` 就是电视机上那一排插口，每个插口里插着一个设备。

- 不是什么东西都该做成枚举！**诊断模块插件系统**就是一个真正该用 trait 对象的地方
- 为什么？因为诊断模块是**对扩展开放**的——不用修改框架，就能添加新模块

下面的 Rust 代码是框架这一侧的写法：框架里放着一个列表，每个元素都是一个 trait 对象 `Box<dyn DiagModule>`。`register_module` 用来登记新模块：不管传来的是什么类型，只要实现了 `DiagModule`，就收进这个列表。

```rust
// 示例：framework.rs —— 在这里，用 Vec<Box<dyn DiagModule>> 是对的
pub struct DiagFramework {
    modules: Vec<Box<dyn DiagModule>>,        // 运行时多态
    pre_diag_modules: Vec<Box<dyn DiagModule>>,
    event_log_mgr: EventLogManager,
    // ...
}

impl DiagFramework {
    /// 登记一个诊断模块 —— 任何实现了 DiagModule 的类型都行
    pub fn register_module(&mut self, module: Box<dyn DiagModule>) {
        info!("Registering module: {}", module.id());
        self.modules.push(module);
    }
}
```

> **📖 名词解释**
> - **插件（plugin）**：不用改动主程序，就能往上添的小组件。插件系统，就是让插件可以不断添加进来的那套做法。
> - **trait 对象（trait object）**：`Box<dyn DiagModule>` 这样的值。它只说“我会做这张清单上的事”，不点明具体是哪种类型，运行时才知道它到底是什么。
> - **对扩展开放（open for extension）**：种类以后还能往上加新的。
> - **运行时多态（runtime polymorphism）**：同一段调用，作用在不同类型的对象上，会有不同的行为；到底用哪一种，要到程序运行时才决定。

### 每种写法什么时候用

| **使用场景** | **写法** | **为什么** |
|-------------|-----------|--------|
| 变体的种类固定，编译时就全都知道 | `enum` + `match` | 能做穷尽检查，没有 vtable |
| 硬件事件的类型（Degrade、Fatal、Boot 等） | `enum GpuEventKind` | 所有变体都已知，性能很重要 |
| PCIe 设备的类型（GPU、NIC、Switch 等） | `enum PcieDeviceKind` | 种类固定，每个变体带的数据不一样 |
| 插件 / 模块系统（对扩展开放） | `Box<dyn Trait>` | 不用修改框架就能添加新模块 |
| 测试时用替身顶替真实对象（mocking） | `Box<dyn Trait>` | 把测试替身塞进去 |

> **📖 名词解释**
> - **变体（variant）**：枚举里的一种情况。
> - **穷尽检查（exhaustive checking）**：用 `match` 处理枚举时，每一种情况都必须写到；漏了一种，编译器就报错。
> - **vtable（虚表）**：一张“函数地址表”。用 trait 对象（或者 C++ 的虚函数）调用方法时，程序要到运行时查这张表，才知道该执行哪一个版本。
> - **Degrade、Fatal、Boot**：代码里给几种硬件事件起的名字，字面意思是“降级”“致命”“启动”。
> - **NIC**：网卡，电脑连接网络用的部件。
> - **Switch**：交换机，一种把几台设备连到一起的网络设备。
> - **测试替身（test double，也叫 mock）**：测试时用来顶替真实对象的假对象。它按你事先安排好的内容回答，所以结果可以预料。

### 练习：翻译之前先想一想 {#exercise-think-before-you-translate}

先看这段 C++ 代码：

```cpp
class Shape { public: virtual double area() = 0; };
class Circle : public Shape { double r; double area() override { return 3.14*r*r; } };
class Rect : public Shape { double w, h; double area() override { return w*h; } };
std::vector<std::unique_ptr<Shape>> shapes;
```

这段代码的意思：`Shape` 是“图形”这个基类，`area()` 用来算面积。`Circle`（圆）和 `Rect`（矩形，rectangle 的缩写）是它的两个子类，各自写了怎么算面积。最后那行 `shapes` 是一个列表，里面每个元素都是“指向某个图形”的智能指针，所以圆和矩形可以混着放。

**问题**：把它翻译成 Rust 时，应该用 `enum Shape`，还是 `Vec<Box<dyn Shape>>`？

<details><summary>参考答案（点击展开）</summary>

**答案**：用 `enum Shape`——因为图形的种类是**封闭**的（编译时就全都知道）。只有当使用者可以在运行时添加新的图形类型时，才需要用 `Box<dyn Shape>`。

```rust
// 正确的 Rust 翻译：
enum Shape {
    Circle { r: f64 },
    Rect { w: f64, h: f64 },
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle { r } => std::f64::consts::PI * r * r,
            Shape::Rect { w, h } => w * h,
        }
    }
}

fn main() {
    let shapes: Vec<Shape> = vec![
        Shape::Circle { r: 5.0 },
        Shape::Rect { w: 3.0, h: 4.0 },
    ];
    for shape in &shapes {
        println!("Area: {:.2}", shape.area());
    }
}
// 输出：
// Area: 78.54
// Area: 12.00
```

这段程序打印两行：`Area: 78.54` 是半径为 5 的圆的面积（π × 5 × 5，保留两位小数）；`Area: 12.00` 是宽 3、高 4 的矩形的面积（3 × 4）。

</details>

> **📖 名词解释**
> - **纯虚函数（pure virtual function）**：C++ 基类里只声明、不写实现的虚函数（写成 `= 0`），留给子类去写。练习里的 `area()` 就是一个。
> - **`std::unique_ptr`**：C++ 的智能指针，整件东西只归它一个管。
> - **`f64`**：能带小数的数字（64 位浮点数）。`r`、`w`、`h` 分别是半径、宽、高。
> - **封闭（closed）和开放（open）**：封闭是说种类在编译时就全知道了，固定不变；开放是说以后还会加新的。
> - **`Vec<Shape>` 和 `Vec<Box<dyn Shape>>`**：前者是一个列表，每个格子直接放着一个图形，是圆还是矩形由枚举标明；后者是一个列表，每个格子放着一个 trait 对象，要到运行时才知道它是哪一种图形。

----

# 翻译的数据统计和经验教训

下面的经验，来自把一个约 100K（10 万）行代码的 C++ 诊断系统翻译成 Rust 的真实项目。

## 我们学到了什么

> **📖 名词解释**
> - **分派（dispatch）**：手里的东西有好几种，程序要决定“交给哪一段代码去处理”，这就叫分派。用枚举来分派，就是把几种情况列成枚举的几种取值，再用 `match` 一种一种处理。
> - **虚方法（virtual method）**：C++ 里可以被子类改写的成员函数，程序运行时才知道实际调用的是哪一个版本。
> - **竞技场模式（arena pattern）**：案例 2 里的做法。把所有对象放进同一个大容器（一个 `Vec`），由它统一拥有；对象之间不存指向对方的智能指针，只记“你是容器里的第几号”。
> - **引用循环（reference cycle）**：两个（或几个）东西互相记着“对方在用我”，各自的“有几人在用”就永远减不到 0，谁都不会被收走，内存一直被占着。
> - **`enable_shared_from_this`**：C++ 的一个工具，让一个对象能拿到指向它自己的 `shared_ptr`。
> - **结对编程（pair programming）**：两个程序员坐在一台电脑前一起干活：一个敲代码，另一个盯着找错、提意见。
> - **`dynamic_cast`**：C++ 的一种写法：在程序运行时检查“这个指针指向的对象是不是某个特定的类型”，是就转换成功，不是就得到空指针。

1. **默认用枚举来分派**——在大约 100K 行的 C++ 代码里，真正需要 `Box<dyn Trait>` 的只有大约 25 处（插件系统、测试替身）。其余大约 900 个虚方法，都改成了“枚举加 `match`”
2. **竞技场模式消除了引用循环**——要用 `shared_ptr` 和 `enable_shared_from_this`，其实是“所有权没理清”的症状。先想清楚数据归谁**拥有**
3. **传上下文，不要存指针**——用生命周期约束住的 `DiagContext<'a>`，比在每个模块里存一个 `Framework*` 更安全、更清楚
4. **拆开万能对象**——如果一个结构体有 30 多个字段，它多半是 3 到 4 个结构体穿着一件风衣装出来的一个（这是个玩笑：像几个小孩叠在一起、套进一件大风衣，冒充一个大人）
5. **编译器就是你的结对程序员**——大约 400 处 `dynamic_cast` 调用，意味着大约 400 个潜在的运行时失败。Rust 里 `dynamic_cast` 的等价物是零个，这就意味着运行时的类型错误也是零个

## 最难的地方

- **生命周期标注**：习惯了用裸指针的人，要把借用写对得花些时间——不过一旦编译通过，就说明借用写对了
- **和借用检查器较劲**：想在两个地方同时拿到 `&mut self`。解决办法：把状态拆成几个分开的结构体
- **抵挡逐字直译的诱惑**：总忍不住到处都写 `Vec<Box<dyn Base>>`。先问一句：“这一组变体是封闭的吗？” → 如果是，就用枚举

> **📖 名词解释**
> - **生命周期标注（lifetime annotation）**：你亲手写在代码里的生命周期标记，比如 `DiagContext<'a>` 里的 `'a`。
> - **`&mut self`**：写在方法参数位置上的“可写借用调用这个方法的那个东西自己”。
> - **逐字直译（literal translation）**：照着原来的代码一个字一个字地翻，连写法都照搬，不去想 Rust 有没有更合适的办法。

第二条为什么难？Rust 规定：同一个东西，同一时刻只能有一个人可写借用。所以“两个地方同时要 `&mut self`”会编译不过。把状态拆成几个结构体以后，两个地方就可以各借各的那一块，不用同时可写借用同一个东西。

## 给 C++ 团队的建议

1. 从一个小而独立的模块开始（别从万能对象开始）
2. 先翻译数据结构，再翻译行为
3. 让编译器给你带路——它的错误信息写得非常好
4. 优先选 `enum`，其次才是 `dyn Trait`
5. 先把各种写法放到 [Rust playground](https://play.rust-lang.org/) 里做个原型试一试，再整合进项目

> **📖 名词解释**
> - **Rust playground**：一个网页，打开就能在线写和运行 Rust 小程序，不用在自己电脑上安装任何东西。
> - **原型（prototype）**：先粗粗做一个能跑的小样子，用来试试想法行不行。


----
