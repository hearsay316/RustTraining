# 案例研究总览：把 C++ 翻译成 Rust

> **你将学到什么：** 从一次真实的翻译里学来的经验：把约 100K（10 万）行 C++ 代码翻译成约 90K（9 万）行 Rust 代码，分放在约 20 个 crate 里。还有五种关键的转换模式，以及它们背后的架构决策。

先打个比方。

> **💡 生活比喻**
> 把一大套 C++ 程序翻译成 Rust，不是把每个词换成对应的词就完事了。它更像翻译一本老菜谱：好的译者会先找出原文反复使用的几种固定写法，想好每一种在新菜谱里该换成什么做法，然后从头到尾照着换。这一节先列出这次翻译里最要紧的五种“换法”，后面的案例再一种一种细讲。
>
> 对应到程序里：老菜谱是原来的 C++ 代码；新菜谱是翻译出来的 Rust 代码；“换法”就是下面表里的转换模式。

> **📖 名词解释**
> - **诊断系统（diagnostic system）**：给电脑硬件做“体检”的软件。它查一查各个零件有没有出毛病，出了毛病就把情况报告出来。
> - **crate**：一个“包”，可能是一整个程序，也可能是一个库。
> - **模式（pattern）**：解决某一类问题的固定写法。把一种写法整体换成另一种写法，就叫一次转换（transformation）。
> - **架构决策（architectural decision）**：决定一个程序大体怎么搭：分成哪几块，各块之间怎么联系。
> - **生产代码（production code）**：正式上线、真实用户正在用的代码。它和“玩具例子”正相反：玩具例子只是为了讲解而写的小程序。

- 我们把一个很大的 C++ 诊断系统（约 100K 行 C++ 代码）翻译成了 Rust 实现（约 20 个 Rust crate，约 90K 行）
- 这一节展示的是**实际用到的模式**——不是玩具例子，而是真正的生产代码
- 五种关键转换：

| **#** | **C++ 的写法** | **Rust 的写法** | **效果** |
|-------|-----------------|-----------------|-----------|
| 1 | 类继承体系 + `dynamic_cast` | 枚举分派（enum dispatch）+ `match` | `dynamic_cast` 从约 400 处降到 0 |
| 2 | 用 `shared_ptr` / `enable_shared_from_this` 搭的树 | arena 加下标连接 | 再也没有引用循环 |
| 3 | 每个模块里都有一个 `Framework*` 裸指针 | 带生命周期借用的 `DiagContext<'a>` | 编译期就保证有效 |
| 4 | 万能对象（god object） | 可组合的状态结构体 | 方便测试、模块化 |
| 5 | 到处都是 `vector<unique_ptr<Base>>` | 只在**需要的地方**用 trait 对象（约 25 处） | 默认用静态分派 |

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **类继承体系（class hierarchy）和 `dynamic_cast`**：C++ 里先写一个父类，再让一个个子类去继承它，这一家子类型就叫类继承体系。拿着一个“父类指针”时，程序并不知道它指的是哪个子类的对象。`dynamic_cast` 就是在程序运行时问一句“你其实是哪个子类的对象？”，问对了，才能把它当成那个子类来用。
> - **分派（dispatch）**：手里的东西有好几种，程序要决定“交给哪一段代码去处理”，这就叫分派。用枚举来分派，就是把几种情况列成枚举的几种取值，再用 `match` 一种一种处理。
> - **静态分派（static dispatch）和动态分派（dynamic dispatch）**：调用一个函数时，“到底该跳到哪段代码去”是什么时候定下来的。编译期就定死，叫静态分派；等程序跑起来再查表，叫动态分派。表里说“默认用静态分派”，意思是大部分调用在编译期就定好了。
> - **`shared_ptr` 树**：像家谱一样一层连一层的结构，节点之间用 C++ 的智能指针 `shared_ptr` 互相指着。`shared_ptr` 是几个人共用一件东西的收纳盒，上面记着“现在有几人在用”。
> - **`enable_shared_from_this`**：C++ 的一套辅助写法，让一个对象能拿到指向它自己的 `shared_ptr`。
> - **arena 加下标连接**：arena 是一个专门存放东西的大容器，可以想成一个仓库。把所有东西都放进这个仓库，东西之间不记地址，只记“你是仓库里的第几号”。这个编号叫下标（index）。要找谁，就拿编号去仓库里取。
> - **引用循环（reference cycle）**：两个（或几个）东西互相记着“对方在用我”，各自的“有几人在用”永远减不到 0，谁都不会被收走，内存一直被占着。
> - **裸指针（raw pointer）**：没有任何管理的普通指针。`Framework*` 是“指向 `Framework` 的指针”的 C++ 写法。
> - **生命周期借用（lifetime borrowing）**：向主人借来用，并且给“能借用多久”做一个标记，保证借来的东西还在用时不会被主人扔掉。`DiagContext<'a>` 里的 `'a` 就是这种标记。
> - **编译期和运行时（compile time / runtime）**：编译期是“做饭前看菜谱”，程序还没跑，编译器在检查代码；运行时是“真正开火炒菜”，程序正在跑。“编译期就保证有效”是说，还没等程序跑起来，编译器就已经查过了。
> - **万能对象（God object）**：一个什么都管的类：数据、流程、对外联络全堆在它一个人身上，又大又难改。
> - **可组合的状态结构体（composable state structs）**：把一大坨状态拆成一小块一小块的结构体（struct），用的时候像积木一样拼起来。
> - **模块化（modular）**：把程序拆成一块一块的模块，每块可以单独拿出来用，也可以单独测试。
> - **trait 对象（trait object）**：一个只说明“它会做这张清单上的事”、不写明具体类型的值，运行时才知道它到底是什么类型。

### 翻译前后的指标对比

下面这张表把原来的 C++ 和翻译后的 Rust 放在一起比。“指标”就是拿来衡量代码的数字，这里数的都是“一共有多少处”。

| **指标** | **C++（原版）** | **Rust（重写版）** |
|------------|---------------------|------------------------|
| `dynamic_cast` / 类型向下转型 | 约 400 | 0 |
| `virtual` / `override` 方法 | 约 900 | 约 25（`Box<dyn Trait>`） |
| 裸 `new` 分配 | 约 200 | 0（全是有主人的类型） |
| `shared_ptr` / 引用计数 | 约 10（拓扑库里） | 0（`Arc` 只用在 FFI 边界） |
| `enum class` 定义 | 约 60 | 约 190 个 `pub enum` |
| 模式匹配表达式 | 不适用（N/A） | 约 750 个 `match` |
| 万能对象（超过 5K 行） | 2 | 0 |

> **📖 名词解释**
> - **向下转型（downcast）**：拿着一个“父类”类型的指针，把它变回某个具体子类的类型。`dynamic_cast` 就是 C++ 里做向下转型的写法。
> - **`virtual` / `override` 方法**：`virtual` 说明一个成员函数可以被子类改写，`override` 标明“这是在改写父类的那个函数”。调用这类函数时，程序要到运行时查一张“函数地址表”（虚表，vtable），才知道该执行哪一个版本。
> - **裸 `new` 分配**：C++ 里用 `new` 在堆上造出一个对象。“裸”是说它只交给你一个普通的指针，没有人替你记得释放它。
> - **有主人的类型**：Rust 里每个值都有唯一的主人，主人负责在用完以后把它收拾掉，用不着手动地 `new` 和释放。
> - **引用计数（reference counting）**：给一份数据记一个数：“现在有几人在用”。数减到 0，数据就可以释放了。
> - **拓扑库（topology lib）**：程序里负责记录“哪个设备连着哪个设备”的那一部分。设备之间谁连着谁的结构，叫拓扑（topology）。
> - **`Arc`**：能跨线程使用的 `Rc`，同样是“几个人共用一件东西，上面记着‘现在有几人在用’，最后一个走的人负责关灯”。
> - **FFI 边界**：FFI 是外部函数接口（Foreign Function Interface），也就是 Rust 代码调用 C/C++ 函数的交界处。“边界”说的就是这个交界的地方。
> - **`enum class` 和 `pub enum`**：前一种是 C++ 的枚举写法，后一种是 Rust 的枚举写法。`pub` 表示“公开，别的模块也能用”。
> - **模式匹配（pattern matching）和 `match`**：把一个值可能是哪几种情况列出来，一种情况配一段处理代码。Rust 里用 `match` 来写。
> - **`Box<dyn Trait>`**：装着 trait 对象的收纳盒 `Box`。
> - **不适用（N/A）**：没有这一项，数不了。C++ 里没有 `match` 这样的模式匹配表达式，所以这一格写的是 N/A。

----

# 案例研究 1：继承体系 → 枚举分派 {#case-study-1-inheritance-hierarchy--enum-dispatch}

## C++ 的写法：事件类的继承体系

先打个比方。

> **💡 生活比喻**
> 设想一个传达室，会收到各种关于显卡（GPU）的消息：链路降速了、出了致命错误、启动了，等等。C++ 的做法是先定一种“消息基类”，每一种具体消息都是它底下的一种。传达室拿到一条消息时，只知道“这是一条基类消息”，只好一条一条地问：“你是降速消息吗？不是。那是致命错误消息吗？”问出它是哪一种，才好按那一种的办法处理。
>
> 对应到程序里：消息基类是 `GpuEventBase`；各种具体消息是 `GpuPcieDegradeEvent`、`GpuPcieFatalEvent` 这些子类；“一条一条地问你是哪一种”，就是 `dynamic_cast`。

```cpp
// C++ 原版：每一种 GPU 事件都是一个类，都从 GpuEventBase 继承而来
class GpuEventBase {
public:
    virtual ~GpuEventBase() = default;
    virtual void Process(DiagFramework* fw) = 0;
    uint16_t m_recordId;
    uint8_t  m_sensorType;
    // ... 公共字段
};

class GpuPcieDegradeEvent : public GpuEventBase {
public:
    void Process(DiagFramework* fw) override;
    uint8_t m_linkSpeed;
    uint8_t m_linkWidth;
};

class GpuPcieFatalEvent : public GpuEventBase { /* ... */ };
class GpuBootEvent : public GpuEventBase { /* ... */ };
// ... 还有 10 多个事件类，也都从 GpuEventBase 继承

// 处理事件时必须用 dynamic_cast：
void ProcessEvents(std::vector<std::unique_ptr<GpuEventBase>>& events,
                   DiagFramework* fw) {
    for (auto& event : events) {
        if (auto* degrade = dynamic_cast<GpuPcieDegradeEvent*>(event.get())) {
            // 处理降速（degrade）事件...
        } else if (auto* fatal = dynamic_cast<GpuPcieFatalEvent*>(event.get())) {
            // 处理致命（fatal）事件...
        }
        // ... 还有 10 个分支
    }
}
```

看 `ProcessEvents` 里那一串 `if` / `else if`：每认出一种事件，就要写一次 `dynamic_cast`；十多种事件，就得写十多个分支。

> **📖 名词解释**
> - **GPU**：显卡上的处理器。GPU 事件，就是它报告出来的各种情况。
> - **PCIe**：电脑里连接设备用的一种高速接口，显卡一般就插在 PCIe 插槽上。代码里的 PcieDegrade 是“PCIe 降速”，PcieFatal 是“PCIe 致命错误”。
> - **父类和子类**：子类沿用父类的数据和功能，还能加上自己的。代码里的 `GpuEventBase` 是父类，`GpuPcieDegradeEvent` 这些是子类。
> - **虚函数（`virtual`）**：父类里声明、由子类各自改写的函数。代码里的 `= 0` 表示“父类只声明，不给做法，必须由子类来写”。
> - **`std::vector<std::unique_ptr<GpuEventBase>>`**：一个列表，里面每一项装着一个事件对象，但都只按父类 `GpuEventBase` 的身份来装。所以从列表里拿出来时，只知道“这是一个事件”，不知道具体是哪一种，这才需要向下转型。

## Rust 的解法：枚举分派

Rust 这边换了思路，做了两件事：用一个枚举把“事件一共有哪些种类”列清楚；再给每一种事件各准备一个 `Vec`。

先打个比方。

> **💡 生活比喻**
> 不再有“消息基类”，而是先贴一张清单：“消息一共就这十种”，一种一种写明。拿到一条消息，对一下清单就知道是哪一种，直接按那一种的办法处理。清单上没有的种类根本不存在，所以不用一条一条地问。
>
> 存放消息的办法也变了，像分类摆放的文件柜：降速消息放一格，致命错误消息放一格，启动消息再放一格。谁要降速消息，直接去那一格拿。拿到的肯定全是降速消息，用不着再逐条翻看“这一条到底是什么”。
>
> 对应到程序里：清单是枚举 `GpuEventKind`；文件柜的一格是一个 `Vec`，比如 `degrade_events` 这一格只放 `GpuPcieDegradeEvent`。

```rust
// 示例：types.rs —— 没有继承，没有虚表（vtable），没有 dynamic_cast
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GpuEventKind {
    PcieDegrade,
    PcieFatal,
    PcieUncorr,
    Boot,
    BaseboardState,
    EccError,
    OverTemp,
    PowerRail,
    ErotStatus,
    Unknown,
}
```

```rust
// 示例：manager.rs —— 每种事件各用一个有明确类型的 Vec，用不着向下转型
pub struct GpuEventManager {
    sku: SkuVariant,
    degrade_events: Vec<GpuPcieDegradeEvent>,   // 具体的类型，不是 Box<dyn>
    fatal_events: Vec<GpuPcieFatalEvent>,
    uncorr_events: Vec<GpuPcieUncorrEvent>,
    boot_events: Vec<GpuBootEvent>,
    baseboard_events: Vec<GpuBaseboardEvent>,
    ecc_events: Vec<GpuEccEvent>,
    // ... 每一种事件都有自己的 Vec
}

// 这些取值的函数返回有明确类型的切片 —— 一点儿不含糊
impl GpuEventManager {
    pub fn degrade_events(&self) -> &[GpuPcieDegradeEvent] {
        &self.degrade_events
    }
    pub fn fatal_events(&self) -> &[GpuPcieFatalEvent] {
        &self.fatal_events
    }
}
```

> **📖 名词解释**
> - **枚举（enum）和变体（variant）**：枚举是“多选一”的盒子，只能是其中一种情况；每一种情况叫一个变体。`GpuEventKind` 列出的 `PcieDegrade`、`PcieFatal`、`Boot` 等，就是各种事件的变体。`Unknown` 表示“不认识的事件”。
> - **虚表（vtable）**：一张“函数地址表”。C++ 调用虚函数时，程序要到运行时查这张表，才知道该执行哪一个版本。枚举没有这张表。
> - **`#[derive(...)]`**：让编译器自动替一个类型实现一些通用功能的指令。`Debug` 让它能打印出来，`Clone` 让它能复制，`PartialEq` 和 `Eq` 让它能比较是否相等，`Serialize` 和 `Deserialize` 让它能被序列化（打包成文字或字节）和反序列化（拆包还原）。
> - **切片（slice）**：向主人借来用的一小段连续的数据。`&[GpuPcieDegradeEvent]` 读作“一段 `GpuPcieDegradeEvent` 的借用”，它只是借来看看，不把事件拿走。
> - **`Box<dyn>`**：装着 trait 对象的收纳盒，里面装的东西具体是哪种类型，要到运行时才知道。

### 为什么不用 `Vec<Box<dyn GpuEvent>>`？

要是照字面把 C++ 直译过来，很容易写出一个 `Vec<Box<dyn GpuEvent>>`：一个列表，里面混装着各种事件。这里说明为什么不这样做。

- **错误的做法**（照字面直译）：把所有事件放进同一个混杂的集合（heterogeneous collection，里面什么类型都有），用的时候再向下转型——C++ 用 `vector<unique_ptr<Base>>` 做的正是这件事
- **正确的做法**：每种事件各用一个有明确类型的 Vec，*所有*向下转型都省掉了。谁来用事件，就恰好拿到它需要的那一种事件类型
- **性能**：分开的 Vec 缓存局部性（cache locality）更好（所有降速事件在内存里是连续存放的）

> **💡 生活比喻**
> 缓存局部性说的是“同类东西放在一起，找起来快”。CPU（中央处理器）是电脑里负责计算的零件，它读内存时，不是只读它要的那一个，而是把挨着的一小段一起读进来，先放在手边备用。降速事件全都挨着放，读到一个，旁边几个多半已经顺手带进来了。各种事件混在一个列表里就不一样：相邻的两个多半是不同种类，顺手带进来的常常用不上。

> **📖 名词解释**
> - **`Box<dyn GpuEvent>`**：一个收纳盒，里面装着“某种会处理 GPU 事件的类型”，具体是哪一种要到运行时才知道。`Vec<Box<dyn GpuEvent>>` 就是装着一堆这种盒子的列表。
> - **混杂的集合（heterogeneous collection）**：一个列表里装着好几种不同类型的东西。
> - **缓存局部性（cache locality）**：接下来要用的数据，恰好就在刚用过的数据旁边。这时它们多半已经被处理器一起读进来了，不用再跑一趟内存。
> - **连续（contiguous）**：一个紧挨着一个，中间没有插着别的东西。

----

# 案例研究 2：用 `shared_ptr` 搭的树 → Arena/index 模式 {#case-study-2-shared_ptr-tree--arenaindex-pattern}

## C++ 的写法：靠引用计数连起来的树

先打个比方。

> **💡 生活比喻**
> 想一张家谱，每个人手里都捏着“我父亲的名片”和“我所有孩子的名片”，孩子手里也捏着父亲的名片。捏着名片，就等于说“对方还在用我”。按“最后一个走的人关灯”的规矩，父亲和孩子互相捏着对方的名片，谁都算“还有人在用”，谁都不是最后一个走的，灯永远关不掉，东西永远不会被释放。这就是引用循环。
>
> 对应到程序里：家谱是一棵树，每个节点是一个 `PcieDevice`（一个 PCIe 设备）；名片是 `shared_ptr`；“关灯”是释放内存。

```cpp
// C++ 的拓扑库（topology library）：PcieDevice 用了 enable_shared_from_this 
// 因为父节点和子节点需要互相引用
class PcieDevice : public std::enable_shared_from_this<PcieDevice> {
public:
    std::shared_ptr<PcieDevice> m_upstream;
    std::vector<std::shared_ptr<PcieDevice>> m_downstream;
    // ... 设备数据
    
    void AddChild(std::shared_ptr<PcieDevice> child) {
        child->m_upstream = shared_from_this();  // 父节点 ↔ 子节点，成环了！
        m_downstream.push_back(child);
    }
};
// 问题：父→子、子→父互相引用，造成了引用循环
// 得用 weak_ptr 来打破循环，可是很容易忘
```

> **📖 名词解释**
> - **树（tree）、父节点和子节点**：像家谱一样的结构，每一个成员叫一个节点。直接连在它上一层、比它高一级的节点，叫父节点（parent）；直接连在它下一层的，叫子节点（child）。
> - **`shared_from_this()`**：用了 `enable_shared_from_this` 以后，对象就能调用它，拿到一个指向自己的 `shared_ptr`。代码里 `AddChild` 做的事是：给孩子记下“我的父节点是你”，再把它加进自己的孩子列表。
> - **`weak_ptr`**：C++ 的另一种智能指针。它指着 `shared_ptr` 管着的东西，却不计入“有几人在用”，所以能用来打破引用循环。

## Rust 的解法：用下标连起来的 Arena

Rust 这边的办法是：所有设备放进同一个 `Vec`，这个 `Vec` 就是 arena。设备之间不再互相拿着指针，只记对方在这个 `Vec` 里的下标。

先打个比方。

> **💡 生活比喻**
> 把所有设备放进同一个仓库，每个设备占一个有编号的格子。设备之间不再互捏名片，只在格子里贴一张小纸条：“我的上游在 0 号格，我的下游在 1 号和 2 号格。”纸条上只是一个编号，不算“有人在用我”，所以谁都不会被卡住收不走。想找某个设备的上游，就拿纸条上的编号去仓库里取。
>
> 对应到程序里：仓库是 `DeviceTree` 里的 `devices`（一个 `Vec<PcieDevice>`）；每个格子是一个 `PcieDevice`；小纸条是 `upstream_idx` 和 `downstream_idxs` 两个下标字段。

```rust
// 示例：components.rs —— 一个平铺的 Vec 拥有所有设备
pub struct PcieDevice {
    pub base: PcieDeviceBase,
    pub kind: PcieDeviceKind,

    // 用下标把树连起来 —— 没有引用计数，也没有循环
    pub upstream_idx: Option<usize>,      // 在 arena 那个 Vec 里的下标
    pub downstream_idxs: Vec<usize>,      // 一组下标，都在 arena 那个 Vec 里
}

// 所谓“arena”，就是这棵树拥有的一个 Vec<PcieDevice>：
pub struct DeviceTree {
    devices: Vec<PcieDevice>,  // 平铺的所有权 —— 一个 Vec 拥有全部设备
}

impl DeviceTree {
    pub fn parent(&self, device_idx: usize) -> Option<&PcieDevice> {
        self.devices[device_idx].upstream_idx
            .map(|idx| &self.devices[idx])
    }
    
    pub fn children(&self, device_idx: usize) -> Vec<&PcieDevice> {
        self.devices[device_idx].downstream_idxs
            .iter()
            .map(|&idx| &self.devices[idx])
            .collect()
    }
}
```

> **📖 名词解释**
> - **`usize`**：一种整数类型，常用来当下标。
> - **`Option<usize>`**：盒子里可能有、也可能没有，有的时候装的是一个 `usize`。`Some(0)` 表示“有，是 0”；`None` 表示“没有”。
> - **根节点（root）**：树最顶上的那个节点，它上面没有节点，所以它的上游是 `None`。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。`|idx| &self.devices[idx]` 读作“给我一个下标 `idx`，我交出 `idx` 号格子里的设备”。
> - **`Vec<&PcieDevice>`**：一个列表，每一项都是向仓库借来用的一次“查看”，并不把设备拿走。

### 关键洞察

- **不用 `shared_ptr`，不用 `weak_ptr`，也不用 `enable_shared_from_this`**
- **不可能出现引用循环**——下标不过是一些 `usize` 值
- **缓存性能更好**——所有设备在内存里连续存放
- **更容易想明白**——只有一个主人（那个 `Vec`），有很多观看者（那些下标）

下面这张图把两种做法放在一起比。

```mermaid
graph LR
    subgraph "C++ 的 shared_ptr 树"
        A1["shared_ptr<Device>"] -->|"shared_ptr"| B1["shared_ptr<Device>"]
        B1 -->|"shared_ptr（指回父节点）"| A1
        A1 -->|"shared_ptr"| C1["shared_ptr<Device>"]
        C1 -->|"shared_ptr（指回父节点）"| A1
        style A1 fill:#ff6b6b,color:#000
        style B1 fill:#ffa07a,color:#000
        style C1 fill:#ffa07a,color:#000
    end

    subgraph "Rust 的 Arena + 下标"
        V["Vec<PcieDevice>"]
        V --> D0["[0] 根节点<br/>上游: None<br/>下游: [1,2]"]
        V --> D1["[1] 子节点<br/>上游: Some(0)<br/>下游: []"]
        V --> D2["[2] 子节点<br/>上游: Some(0)<br/>下游: []"]
        style V fill:#51cf66,color:#000
        style D0 fill:#91e5a3,color:#000
        style D1 fill:#91e5a3,color:#000
        style D2 fill:#91e5a3,color:#000
    end
```

把图翻译成大白话。图分两块，红色的一块是 C++ 的做法，绿色的一块是 Rust 的做法。

- 红色一块是 C++ 用 `shared_ptr` 搭的树。三个节点都是 `shared_ptr<Device>`：`A1` 在上面，`B1` 和 `C1` 在下面。写着 `shared_ptr` 的箭头，是 `A1` 指向 `B1` 和 `C1`；写着 `shared_ptr（指回父节点）` 的箭头，是 `B1` 和 `C1` 又指回 `A1`。上指下、下指上，围成了一个圈，这就是引用循环。
- 绿色一块是 Rust 的 Arena 加下标。`Vec<PcieDevice>` 拥有所有设备。`[0]` 号是根节点：上游是 `None`（没有上游），下游是 `[1,2]`（1 号和 2 号）。`[1]` 号和 `[2]` 号是子节点：上游都是 `Some(0)`（都是 0 号），下游是 `[]`（没有下游）。三个节点之间没有互相指来指去的箭头，只有从 `Vec` 出发、指向每个节点的线。

----
