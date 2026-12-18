# 实战演练——类型安全的 Redfish 客户端 🟡

> **你将学到什么：** 怎样把“类型状态”会话、能力令牌、用幻影类型做的资源导航、量纲分析、经过校验的边界、builder（建造者）的类型状态，还有一次性类型，组合成一个完整的、零开销的 Redfish 客户端——在这里，每一种违反协议的操作都是编译错误。
>
> **另请参阅：** [第 2 章](ch02-typed-command-interfaces-request-determi.md)（类型化的命令）、[第 3 章](ch03-single-use-types-cryptographic-guarantee.md)（一次性类型）、[第 4 章](ch04-capability-tokens-zero-cost-proof-of-aut.md)（能力令牌）、[第 5 章](ch05-protocol-state-machines-type-state-for-r.md)（类型状态）、[第 6 章](ch06-dimensional-analysis-making-the-compiler.md)（量纲类型）、[第 7 章](ch07-validated-boundaries-parse-dont-validate.md)（经过校验的边界）、[第 9 章](ch09-phantom-types-for-resource-tracking.md)（幻影类型）、[第 10 章](ch10-putting-it-all-together-a-complete-diagn.md)（把各种模式综合用到 IPMI 上）、[第 11 章](ch11-fourteen-tricks-from-the-trenches.md)（技巧 4 —— 类型状态 builder）

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **Redfish**：一套管理服务器的标准接口。管理员隔着网络，用“网页地址加 JSON”的办法查看和控制服务器，比如读温度、开机、关机。
> - **客户端（client）**：主动去“问”的那一方程序。这一章要写的 Redfish 客户端，就是你派去和服务器上的 BMC 打交道的那段程序。被问的那一方，叫服务端（server）。
> - **BMC**：服务器主板上专门负责管理这台服务器的一块小芯片。电源、风扇、温度传感器这些都归它管，哪怕操作系统关了它也在工作。
> - **HTTP 请求（request）**：客户端发给服务端的一条消息。按“想让对方做什么”分成几种动作：`GET` 是“取数据来看看”，`POST` 是“交上去，请对方处理”，`PATCH` 是“改其中几项”，`DELETE` 是“删掉”。
> - **JSON**：一种通用的文字格式，把数据写成“名字：值”，可以一层套一层。Redfish 来回传的数据都是 JSON。
> - **“类型状态”会话、能力令牌、资源导航、量纲分析、经过校验的边界、builder、一次性类型**：“你将学到什么”里列出来的这几样，都是前面章节讲过的技巧。这一章把它们合起来用。现在不用全部记起来，用到哪里，讲到哪里。
> - **零开销（zero-overhead）**：写法上多了一层东西（类型、令牌），可编译出来的程序和不用它的程序一样快、一样小，运行时不多花一点开销。

## 为什么 Redfish 值得单独用一章来讲

先打个比方。

> **💡 生活比喻**
> 去图书馆借书，你在纸条上写好索书号，递给管理员。索书号要是写错了一位，管理员不会替你核对，而是照着那个位置抽出一本书递给你。你若不翻开看，根本不知道拿错了。
>
> 对应到程序里：纸条上的索书号是**网页地址（URI）**。它只是一串文字，谁都没检查过它写对了没有。递来的书是 **JSON 数据**。拿错了书却不知道，就是悄悄拿到了错误的数据。Redfish 用起来方便，可正因为一切全是“一串文字”和“一页数据”，它带来了一类新的出错方式。

> **📖 名词解释**
> - **IPMI**：服务器上一套远程管理硬件的标准接口，读温度、读风扇转速都算。它和 Redfish 是同一类用途，只是说话的方式不同。
> - **按字节打交道的协议（byte-level protocol）**：像 IPMI 这样，双方直接传来传去的是一串排法固定的数字（字节）。每一格是什么意思，都得事先规定好。
> - **REST API**：**API** 是一套程序提供给别的程序使用的“办事窗口”：能办哪些事、怎么办，都规定好了。**REST** 是设计这类窗口的一种常见风格：每样东西都有一个网页地址，用 `GET`、`POST`、`PATCH`、`DELETE` 这几种动作去取、去交、去改、去删。Redfish 提供的就是这样一套窗口。
> - **URI**：全称 Uniform Resource Identifier（统一资源标识符）。这里就把它理解成网页地址，比如 `/redfish/v1/Chassis/1/Thermal`。它像文件路径一样一层一层往下指，每一层挂在哪个“父节点”下面，是有规定的。

第 10 章把几个核心模式组合起来，用在 IPMI 上——那是一个按字节打交道的协议。可是现在，大多数 BMC 平台在 IPMI 之外，还会同时（或者干脆改为）提供一套 **Redfish** REST API。而 Redfish 自带一类新的正确性隐患：

| 隐患 | 例子 | 后果 |
|--------|---------|-------------|
| 网址（URI）写错了 | `GET /redfish/v1/Chassis/1/Processors`（挂在错误的父节点下） | 返回 404，或者悄悄返回错误的数据 |
| 在错误的电源状态下做操作 | 对一台早已关机的系统执行 `Reset(ForceOff)` | BMC 返回错误；更糟的是，和另一个操作撞车（竞态） |
| 权限不够 | 操作员级别的代码调用 `Manager.ResetToDefaults` | 上线以后得到 403，安全审计时被记为一条问题 |
| PATCH 不完整 | 在 PATCH 请求体里漏掉一个必填的 BIOS 属性 | 悄悄什么都没改，或者配置被改坏一部分 |
| 固件没验证就安装 | 还没做镜像完整性检查，就调用 `SimpleUpdate` | BMC 变砖 |
| schema 版本不匹配 | 在 v1.5 的 BMC 上访问 `LastResetTime`（它是 v1.13 才加上的） | 字段是 `null` → 运行时 panic |
| 遥测里的单位搞混 | 拿进风口温度（°C）去和功耗（W）比较 | 得出毫无道理的阈值判断 |

> **📖 名词解释**（上面这张表里的词）
> - **404、403**：服务端回给客户端的**状态码**，像用编号写的答复。404 的意思是“你找的地址不存在”；403 的意思是“你的身份不够，不给你办”。
> - **竞态（race condition）**：两件事同时发生，先后顺序说不准，结果可能出错。“和另一个操作撞车”就是这种情况。
> - **操作员（operator）**：一种账号角色，权限比管理员低：日常的事能做，只有管理员才能做的事做不了。
> - **安全审计（security audit）**：专门检查“有没有人越权做了事”的核查。“被记为一条问题”，就是这次越权调用被查了出来。
> - **生产环境（production）**：程序正式上线、真正给大家用的地方。表里说的“上线以后”，指的就是这里。
> - **PATCH 请求体（body）**：PATCH 请求里带着的那份“要改什么”的内容。
> - **BIOS**：电脑开机时最先运行的一小段内置软件，负责在把控制权交给操作系统之前检查和初始化硬件。它有很多可以设置的选项，这里叫“BIOS 属性”。
> - **什么都没做（no-op）**：请求发出去了，对方却什么也没改，也不告诉你。
> - **固件（firmware）和固件镜像（image）**：固件是藏在硬件设备里的软件，设备一通电它就开始干活；固件镜像就是一版新的固件文件。“完整性检查”是确认这份文件没有损坏，也没有被掉包。
> - **变砖（bricked）**：设备里的内置软件被刷坏了，整台设备像一块砖头，没法再用了。
> - **schema**：格式说明书，规定每种数据有哪些字段、各是什么类型。表里的 v1.5 和 v1.13 是版本号：`LastResetTime` 是 v1.13 才添上的字段，所以还在 v1.5 的 BMC 上没有它。
> - **`null`**：JSON 里表示“这里没有值”的写法。
> - **遥测（telemetry）**：设备定时报上来的测量数据，比如温度、功耗。进风口温度（°C）是服务器进风处的温度，单位是摄氏度；功耗（W）是机器耗电多少，单位是瓦特。一个是温度，一个是功率，两种量没法比大小。
> - **阈值（threshold）**：一条用来比较的界线，比如“温度超过它就算异常”。

用 C、用 Python，或者用 Rust 却不靠类型来把关，上面每一条都只能靠程序员自觉守纪律，再加上测试来防。这一章要把它们全部变成**编译错误**。

## 不带类型的 Redfish 客户端

先打个比方。

> **💡 生活比喻**
> 一个全凭便签办事的跑腿员。便签上写什么地址，他就去哪儿。拿回来的纸条，他也不看写的是什么，只要上面有数字，就拿来比大小。他不会提醒你“这张纸条上是温度，那张是转速”，也不会提醒你“地址好像写错了”——便签和纸条上除了文字和数字，什么标记都没有。
>
> 对应到程序里：跑腿员是下面这个 `RedfishClient`；便签上的地址，是写成字符串的路径；纸条上的数字，是没带单位的 `f64`（带小数点的数）。

一个典型的 Redfish 客户端长这样：

```rust,ignore
use std::collections::HashMap;

struct RedfishClient {
    base_url: String,
    token: Option<String>,
}

impl RedfishClient {
    fn get(&self, path: &str) -> Result<serde_json::Value, String> {
        // ……发送 HTTP GET 请求……
        Ok(serde_json::json!({})) // 桩（stub）
    }

    fn patch(&self, path: &str, body: &serde_json::Value) -> Result<(), String> {
        // ……发送 HTTP PATCH 请求……
        Ok(()) // 桩（stub）
    }

    fn post_action(&self, path: &str, body: &serde_json::Value) -> Result<(), String> {
        // ……发送 HTTP POST 请求……
        Ok(()) // 桩（stub）
    }
}

fn check_thermal(client: &RedfishClient) -> Result<(), String> {
    let resp = client.get("/redfish/v1/Chassis/1/Thermal")?;

    // 🐛 这个字段一定存在吗？要是 BMC 返回 null 怎么办？
    let cpu_temp = resp["Temperatures"][0]["ReadingCelsius"]
        .as_f64().unwrap();

    let fan_rpm = resp["Fans"][0]["Reading"]
        .as_f64().unwrap();

    // 🐛 拿 °C 去和 RPM 比 —— 两个都是 f64
    if cpu_temp > fan_rpm {
        println!("thermal issue");
    }

    // 🐛 路径写对了吗？编译期没有任何检查。
    client.post_action(
        "/redfish/v1/Systems/1/Actions/ComputerSystem.Reset",
        &serde_json::json!({"ResetType": "ForceOff"})
    )?;

    Ok(())
}
```

这段代码“能跑”——直到有一天跑不通为止。每一处 `unwrap()` 都可能引发 panic；每一个写成字符串的路径，都是一个没人检查过的假设；单位搞混了，也没人看得出来。

> **📖 名词解释**
> - **`HashMap`**：一种“名字 → 值”的查找表。代码第一行把它引进来了，但这段代码后面并没有用到它。
> - **`serde_json::Value`**：`serde_json` 是一个处理 JSON 的包（crate）。`Value` 是它里面“哪种 JSON 值都能装”的类型：数字、文字、列表都行。正因为什么都能装，编译器并不知道里面装的到底是哪一种。
> - **`resp["Temperatures"][0]["ReadingCelsius"]`**：在 JSON 里一层一层往里找。先找名叫 `Temperatures` 的那一项（温度列表），取其中第 0 个（第 0 个就是第一个），再取它的 `ReadingCelsius`（摄氏度读数）。要是这一项不存在，得到的不是报错，而是一个 `null`。
> - **`.as_f64()` 和 `.unwrap()`**：`.as_f64()` 试着把值看成一个带小数点的数，是就给出“有”，不是就给出“没有”（`None`）。`.unwrap()` 是硬把盒子打开拿值，里面要是没有，程序当场出错停下（panic）。
> - **RPM**：每分钟转数，风扇转速的单位。`fan_rpm` 取的是 `Fans`（风扇列表）里第一个风扇的 `Reading`（读数）。
> - **动作（action）**：请服务器做一件事的请求，比如开机、关机。`post_action` 发的就是这种请求。`ComputerSystem.Reset` 是“重置这台系统”的动作；`"ResetType": "ForceOff"` 说的是重置的方式：强制关机。
> - **桩（stub）**：临时拿来占位的假实现。这里的 `get`、`patch`、`post_action` 都没有真的发请求：`get` 交回一个空的 JSON，另外两个只说一声“成功了”。

---

## 第 1 节 —— 会话的生命周期（类型状态，第 5 章）

先打个比方。

> **💡 生活比喻**
> 一家游泳馆管得很严，你手里的东西分好几个阶段：
>
> 1. 走到前台，确认今天开门、有人接待（连接）。
> 2. 出示证件，领一个手环（认证）。
> 3. 从此进更衣室、下水游泳，都刷这个手环（使用）。
> 4. 游完了，把手环交还前台（关闭）。
>
> 更衣室的闸机只认手环。你手里要是只有“已到前台”的凭据，还没领手环，那就不是“刷了闸机不放行”，而是手里压根没有能给闸机刷的东西。手环交还以后，你两手空空，哪个闸机都进不去了。
>
> 对应到程序里：你手里的东西是**类型**，一种东西对应会话的一个状态：没连上是 `Disconnected`，连上了是 `Connected`，认证过了是 `Authenticated`，关掉了是 `Closed`。闸机是那些发请求的方法（比如 `http_get`），它们只写在 `Authenticated` 这一种类型上。

一次 Redfish 会话有严格的生命周期：连接（connect）→ 认证（authenticate）→ 使用（use）→ 关闭（close）。把每一个状态都写成一种单独的类型。

```mermaid
stateDiagram-v2
    [*] --> Disconnected
    Disconnected --> Connected : connect(host)
    Connected --> Authenticated : login(user, pass)
    Authenticated --> Authenticated : get() / patch() / post_action()
    Authenticated --> Closed : logout()
    Closed --> [*]

    note right of Authenticated : API calls only exist here
    note right of Connected : get() → compile error
```

这张图叫**状态图**（state diagram），画的是 Redfish 会话的各个状态，以及怎样从一个走到另一个。图里的英文保留原样，读法如下：

- `[*]` 是起点，也是终点。`[*] --> Disconnected` 表示：一开始处在 `Disconnected`（未连接）。
- `Disconnected --> Connected : connect(host)` 读作“从 `Disconnected` 走到 `Connected`，靠的是 `connect(host)`”。冒号后面写的，就是“做哪件事会走到下一步”。`host` 是那台 BMC 的主机名（地址）。
- `Connected --> Authenticated : login(user, pass)`：用用户名和密码登录，从 `Connected`（已连接）走到 `Authenticated`（已认证）。
- `Authenticated --> Authenticated : get() / patch() / post_action()`：发请求取数据、改数据、执行动作，做完还停在 `Authenticated`，状态不变。
- `Authenticated --> Closed : logout()`：调用 `logout()` 退出登录，进入 `Closed`（已关闭）。`Closed --> [*]` 表示流程到此结束。
- 右边贴着两张便签（note）。贴在 `Authenticated` 旁边的那张说：API 调用只在这里才有。贴在 `Connected` 旁边的那张说：在 `Connected` 里调用 `get()`，得到的是编译错误。

```rust,ignore
use std::marker::PhantomData;

// ──── 会话的各种状态 ────

pub struct Disconnected;
pub struct Connected;
pub struct Authenticated;

pub struct RedfishSession<S> {
    base_url: String,
    auth_token: Option<String>,
    _state: PhantomData<S>,
}

impl RedfishSession<Disconnected> {
    pub fn new(host: &str) -> Self {
        RedfishSession {
            base_url: format!("https://{}", host),
            auth_token: None,
            _state: PhantomData,
        }
    }

    /// 状态切换：Disconnected → Connected。
    /// 确认服务的根路径能访问得到。
    pub fn connect(self) -> Result<RedfishSession<Connected>, RedfishError> {
        // GET /redfish/v1 —— 确认服务根能访问得到
        println!("Connecting to {}/redfish/v1", self.base_url);
        Ok(RedfishSession {
            base_url: self.base_url,
            auth_token: None,
            _state: PhantomData,
        })
    }
}

impl RedfishSession<Connected> {
    /// 状态切换：Connected → Authenticated。
    /// 通过 POST /redfish/v1/SessionService/Sessions 创建一个会话。
    pub fn login(
        self,
        user: &str,
        _pass: &str,
    ) -> Result<(RedfishSession<Authenticated>, LoginToken), RedfishError> {
        // POST /redfish/v1/SessionService/Sessions
        println!("Authenticated as {}", user);
        let token = "X-Auth-Token-abc123".to_string();
        Ok((
            RedfishSession {
                base_url: self.base_url,
                auth_token: Some(token),
                _state: PhantomData,
            },
            LoginToken { _private: () },
        ))
    }
}

impl RedfishSession<Authenticated> {
    /// 只有 Authenticated 状态的会话才有下面这些方法。
    fn http_get(&self, path: &str) -> Result<serde_json::Value, RedfishError> {
        let _url = format!("{}{}", self.base_url, path);
        // ……带着 auth_token 请求头发送 HTTP GET……
        Ok(serde_json::json!({})) // 桩（stub）
    }

    fn http_patch(
        &self,
        path: &str,
        body: &serde_json::Value,
    ) -> Result<serde_json::Value, RedfishError> {
        let _url = format!("{}{}", self.base_url, path);
        let _ = body;
        Ok(serde_json::json!({})) // 桩（stub）
    }

    fn http_post(
        &self,
        path: &str,
        body: &serde_json::Value,
    ) -> Result<serde_json::Value, RedfishError> {
        let _url = format!("{}{}", self.base_url, path);
        let _ = body;
        Ok(serde_json::json!({})) // 桩（stub）
    }

    /// 状态切换：Authenticated → Closed（会话被用掉了）。
    pub fn logout(self) {
        // DELETE /redfish/v1/SessionService/Sessions/{id}
        println!("Session closed");
        // self 被用掉了 —— 退出登录以后，这个会话就不能再用
    }
}

// 想在一个不是 Authenticated 状态的会话上调用 http_get：
//
//   let session = RedfishSession::new("bmc01").connect()?;
//   session.http_get("/redfish/v1/Systems");
//   ❌ 错误：在 `RedfishSession<Connected>` 上找不到 `http_get` 这个方法

#[derive(Debug)]
pub enum RedfishError {
    ConnectionFailed(String),
    AuthenticationFailed(String),
    HttpError { status: u16, message: String },
    ValidationError(String),
}

impl std::fmt::Display for RedfishError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ConnectionFailed(msg) => write!(f, "connection failed: {msg}"),
            Self::AuthenticationFailed(msg) => write!(f, "auth failed: {msg}"),
            Self::HttpError { status, message } =>
                write!(f, "HTTP {status}: {message}"),
            Self::ValidationError(msg) => write!(f, "validation: {msg}"),
        }
    }
}
```

**消灭掉的一类 bug：** 在没连接、或者没认证的会话上发请求。那个方法根本就不存在——也就没有哪条运行时检查是可能漏写的。

代码末尾注释掉的那三行，就是“没领手环就想进更衣室”：`RedfishSession::new("bmc01").connect()?` 交回来的是 `Connected` 状态的会话，而 `http_get` 只写在 `Authenticated` 上，所以编译器报错，说找不到这个方法。

> **📖 名词解释**
> - **服务根（service root）**：Redfish 服务所有网址的起点，也就是 `/redfish/v1`。`connect()` 先访问它一下，确认这台 BMC 上的 Redfish 服务在、而且能应答。
> - **认证令牌（auth token）和请求头（header）**：登录成功后，服务端发给你一串暗号，就是认证令牌。以后每个请求都把它放在请求开头附带的几行说明里带上去，这就是请求头。服务端凭它认出“这是登录过的那个人”。代码里的 `X-Auth-Token` 是 Redfish 里放这串暗号的请求头的名字。
> - **`PhantomData<S>`**：第 5 章用过的零大小类型。结构体里并不真的存一个 `S`，它只是告诉编译器“这个会话属于哪种状态”，运行时不占一点空间。
> - **`self` 写在参数的第一个位置**：把“我自己”整个交出去。`connect(self)` 一调用，手里的 `Disconnected` 会话就用掉了，你手里只剩下它交回来的 `Connected` 会话。`logout(self)` 也一样：交出去以后，这个会话就不能再用了。
> - **`let _ = body;`**：这一句等于说“这个参数我收到了，但暂时不用”，免得编译器提醒“参数没用到”。
> - **`#[derive(Debug)]`**：让编译器自动给这个类型补上“打印出来看”的功能，方便调试。
> - **`std::fmt::Display`**：规定“这种值怎么写成一行文字给人看”的 trait。后面那段 `fmt` 写的，就是四种错误各自的说法。
> - **`u16`**：占两个字节的整数类型，这里用来装 HTTP 状态码（比如 404）。

---

## 第 2 节 —— 权限令牌（能力令牌，第 4 章）

先打个比方。

> **💡 生活比喻**
> 还是第 4 章那栋实验楼：门卫是编译器，通行证是能力令牌。这一次，通行证分好几种，而总控室的门口只认“总控室通行证”这一种。通行证不是自己印的，统一由前台按职务发：访客来登记，只拿到一张入楼证；值班员来登记，拿到入楼证和设备间通行证；主管来登记，三张全有。
>
> 所以值班员想进总控室，不是走到门口才被门卫拦下——是他手里压根没有那张证，连递都递不出来。
>
> 对应到程序里：三种通行证是三种令牌 `LoginToken`、`ConfigureComponentsToken`、`ConfigureManagerToken`；前台是登录函数，以什么身份登录，就拿回哪几种令牌；进总控室，是调用 `reset_to_defaults`，它要你出示 `ConfigureManagerToken`。

Redfish 规定了四个权限等级：`Login`（登录）、`ConfigureComponents`（配置部件）、`ConfigureManager`（配置管理器）、`ConfigureSelf`（配置自己的设置）。我们不在运行时检查权限，而是把它们写成大小为零的证明令牌。

> **📖 名词解释**
> - **权限等级（privilege level）**：做某件事的资格，分成的一档一档。
> - **四个权限名字的意思**：`Login` 是最低的一档，能登录并读取数据；`ConfigureComponents` 能改系统里各个部件的设置；`ConfigureManager` 能改管理器（在这里就是 BMC）自身的设置；`ConfigureSelf` 只能改自己的属性，比如自己的密码。
> - **大小为零（zero-sized）**：这种类型一个字节都不占。令牌里不装任何数据，只给编译器“看”。
> - **角色（role）**：账号的种类。代码里按三种角色登录：管理员（admin）、操作员（operator）、只读用户（readonly）。同一个登录入口，按角色不同，发回的令牌也不一样。

```rust,ignore
// ──── 权限令牌（大小为零） ────

/// 证明调用者拥有 Login 权限。
/// 登录成功后才会发出来 —— 这是拿到它的唯一途径。
pub struct LoginToken { _private: () }

/// 证明调用者拥有 ConfigureComponents 权限。
/// 只有以管理员身份通过认证，才拿得到它。
pub struct ConfigureComponentsToken { _private: () }

/// 证明调用者拥有 ConfigureManager 权限（固件更新等）。
pub struct ConfigureManagerToken { _private: () }

// 给登录功能做扩展：按角色发回权限令牌：

impl RedfishSession<Connected> {
    /// 管理员登录 —— 发回全部权限令牌。
    pub fn login_admin(
        self,
        user: &str,
        pass: &str,
    ) -> Result<(
        RedfishSession<Authenticated>,
        LoginToken,
        ConfigureComponentsToken,
        ConfigureManagerToken,
    ), RedfishError> {
        let (session, login_tok) = self.login(user, pass)?;
        Ok((
            session,
            login_tok,
            ConfigureComponentsToken { _private: () },
            ConfigureManagerToken { _private: () },
        ))
    }

    /// 操作员登录 —— 只发回 Login 和 ConfigureComponents。
    pub fn login_operator(
        self,
        user: &str,
        pass: &str,
    ) -> Result<(
        RedfishSession<Authenticated>,
        LoginToken,
        ConfigureComponentsToken,
    ), RedfishError> {
        let (session, login_tok) = self.login(user, pass)?;
        Ok((
            session,
            login_tok,
            ConfigureComponentsToken { _private: () },
        ))
    }

    /// 只读登录 —— 只发回 Login 令牌。
    pub fn login_readonly(
        self,
        user: &str,
        pass: &str,
    ) -> Result<(RedfishSession<Authenticated>, LoginToken), RedfishError> {
        self.login(user, pass)
    }
}
```

现在，权限要求成了函数签名的一部分：

```rust,ignore
# use std::marker::PhantomData;
# pub struct Authenticated;
# pub struct RedfishSession<S> { base_url: String, auth_token: Option<String>, _state: PhantomData<S> }
# pub struct LoginToken { _private: () }
# pub struct ConfigureComponentsToken { _private: () }
# pub struct ConfigureManagerToken { _private: () }
# #[derive(Debug)] pub enum RedfishError { HttpError { status: u16, message: String } }

/// 任何拿着 Login 令牌的人，都能读散热数据。
fn get_thermal(
    session: &RedfishSession<Authenticated>,
    _proof: &LoginToken,
) -> Result<serde_json::Value, RedfishError> {
    // GET /redfish/v1/Chassis/1/Thermal
    Ok(serde_json::json!({})) // 桩（stub）
}

/// 修改启动顺序，需要 ConfigureComponents 令牌。
fn set_boot_order(
    session: &RedfishSession<Authenticated>,
    _proof: &ConfigureComponentsToken,
    order: &[&str],
) -> Result<(), RedfishError> {
    let _ = order;
    // PATCH /redfish/v1/Systems/1
    Ok(())
}

/// 恢复出厂设置，需要 ConfigureManager 令牌。
fn reset_to_defaults(
    session: &RedfishSession<Authenticated>,
    _proof: &ConfigureManagerToken,
) -> Result<(), RedfishError> {
    // POST .../Actions/Manager.ResetToDefaults
    Ok(())
}

// 操作员写的代码，想调用 reset_to_defaults：
//
//   let (session, login, configure) = session.login_operator("op", "pass")?;
//   reset_to_defaults(&session, &???);
//   ❌ 错误：拿不到 ConfigureManagerToken —— 操作员做不了这件事
```

看三个函数的第二个参数：`_proof: &LoginToken`、`_proof: &ConfigureComponentsToken`、`_proof: &ConfigureManagerToken`。函数体里根本没用到它，可调用的人必须拿得出这张令牌。代码末尾注释掉的那三行，是操作员写的代码：`login_operator` 只交回 `LoginToken` 和 `ConfigureComponentsToken`，所以 `&???` 那个位置填不出 `ConfigureManagerToken`，编译器报错。

**消灭掉的一类 bug：** 提权（privilege escalation）。用操作员身份登录，根本造不出 `ConfigureManagerToken`——编译器不许代码引用它。运行时零开销：在编译出来的程序里，这些令牌根本不存在。

> **📖 名词解释**
> - **提权（privilege escalation）**：本来权限不够的人，却做了只有更高权限的人才能做的事。第 4 章讲过这种安全漏洞。
> - **函数签名（signature）**：函数开头的那几行，写明函数叫什么、要收哪几样东西、各是什么类型、给出什么结果。
> - **`_proof: &LoginToken` 这样的参数**：开头带 `&` 是借用，只借来看看，不拿走。名字前面加下划线，表示函数体里用不到它——它不参与干活，只用来“出示”。
> - **元组（tuple）**：用括号括在一起的一组值，像用回形针别在一起的一叠票据。`login_admin` 交回来的就是一张四件的元组：会话，加上三张令牌。
> - **散热数据（thermal data）**：温度和风扇的读数。
> - **启动顺序（boot order）**：电脑开机时，先从哪个设备（硬盘、网络等）试着启动的先后次序。`set_boot_order` 改的就是它。
> - **恢复出厂设置（factory reset）**：把设置全部改回出厂时的样子。`reset_to_defaults` 做的就是这件事，所以只有“主管”才做得了。

---

## 第 3 节 —— 带类型的资源导航（幻影类型，第 9 章）

先打个比方。

> **💡 生活比喻**
> 网上填收货地址，是一栏一栏往下选的：先选省，再选市，最后选区。选好了省，下一栏的下拉框里只列出这个省的市；选好了市，再下一栏只列出这个市的区。你没法在“省”这一栏里直接填一个区——下拉框里根本没有这个选项。想选到某个区，只能一栏一栏老老实实往下点。
>
> 对应到程序里：你已经选到的位置，就是下面代码里的路径 `RedfishPath<R>`。尖括号里的 `R` 是一张标签，写着“现在选到哪一种资源了”；下一栏能选什么，就是写在这种路径上的方法。只有站在“机箱名单”上（`ChassisCollection`），才有 `.instance(...)` 可选；只有选定了其中一台机箱（`ChassisInstance`），才有 `.thermal()` 可选。想从最顶上的服务根一口气跳到 `Thermal`？没有这个选项。

Redfish 的资源排成一棵**树**（tree）。把“谁挂在谁下面”这种上下级关系写进类型里，不合法的 URI 就造不出来了：

```mermaid
graph TD
    SR[ServiceRoot] --> Systems
    SR --> Chassis
    SR --> Managers
    SR --> UpdateService
    Systems --> CS[ComputerSystem]
    CS --> Processors
    CS --> Memory
    CS --> Bios
    Chassis --> Ch1[Chassis Instance]
    Ch1 --> Thermal
    Ch1 --> Power
    Managers --> Mgr[Manager Instance]
```

这张图是 mermaid 画的树状图，第一行的 `graph TD` 表示“从上往下画”（TD 是 top-down 的缩写）。图里的英文保留原样。读法：每一行 `A --> B` 读作“A 下面挂着 B”；方括号里的字是给节点起的名字，比如 `SR[ServiceRoot]` 说的是节点 `SR` 叫 `ServiceRoot`。

- `SR[ServiceRoot] --> Systems`：最顶上是 `ServiceRoot`（服务根，本章开头讲过，网址是 `/redfish/v1`），它下面挂着 `Systems`（计算机系统的名单）。
- `SR --> Chassis`、`SR --> Managers`、`SR --> UpdateService`：服务根下面还挂着 `Chassis`（机箱的名单）、`Managers`（管理器的名单）和 `UpdateService`（更新服务）。
- `Systems --> CS[ComputerSystem]`：系统名单下面，挂着一台台具体的 `ComputerSystem`（计算机系统）。
- `CS --> Processors`、`CS --> Memory`、`CS --> Bios`：一台计算机系统下面挂着处理器、内存和 BIOS。
- `Chassis --> Ch1[Chassis Instance]`：机箱名单下面，挂着一台台具体的机箱实例。
- `Ch1 --> Thermal`、`Ch1 --> Power`：一台机箱下面挂着 `Thermal`（散热数据）和 `Power`（电源信息）。
- `Managers --> Mgr[Manager Instance]`：管理器名单下面，挂着一台台具体的管理器实例。

图里还画了 `Processors` 和 `Memory` 两个子项。下面的代码只示范了通往 `Bios` 的那一条路，没有写通往它们的导航方法。

```rust,ignore
use std::marker::PhantomData;

// ──── 资源类型标记 ────

pub struct ServiceRoot;
pub struct SystemsCollection;
pub struct ComputerSystem;
pub struct ChassisCollection;
pub struct ChassisInstance;
pub struct ThermalResource;
pub struct PowerResource;
pub struct BiosResource;
pub struct ManagersCollection;
pub struct ManagerInstance;
pub struct UpdateServiceResource;

// ──── 带类型的资源路径 ────

pub struct RedfishPath<R> {
    uri: String,
    _resource: PhantomData<R>,
}

impl RedfishPath<ServiceRoot> {
    pub fn root() -> Self {
        RedfishPath {
            uri: "/redfish/v1".to_string(),
            _resource: PhantomData,
        }
    }

    pub fn systems(&self) -> RedfishPath<SystemsCollection> {
        RedfishPath {
            uri: format!("{}/Systems", self.uri),
            _resource: PhantomData,
        }
    }

    pub fn chassis(&self) -> RedfishPath<ChassisCollection> {
        RedfishPath {
            uri: format!("{}/Chassis", self.uri),
            _resource: PhantomData,
        }
    }

    pub fn managers(&self) -> RedfishPath<ManagersCollection> {
        RedfishPath {
            uri: format!("{}/Managers", self.uri),
            _resource: PhantomData,
        }
    }

    pub fn update_service(&self) -> RedfishPath<UpdateServiceResource> {
        RedfishPath {
            uri: format!("{}/UpdateService", self.uri),
            _resource: PhantomData,
        }
    }
}

impl RedfishPath<SystemsCollection> {
    pub fn system(&self, id: &str) -> RedfishPath<ComputerSystem> {
        RedfishPath {
            uri: format!("{}/{}", self.uri, id),
            _resource: PhantomData,
        }
    }
}

impl RedfishPath<ComputerSystem> {
    pub fn bios(&self) -> RedfishPath<BiosResource> {
        RedfishPath {
            uri: format!("{}/Bios", self.uri),
            _resource: PhantomData,
        }
    }
}

impl RedfishPath<ChassisCollection> {
    pub fn instance(&self, id: &str) -> RedfishPath<ChassisInstance> {
        RedfishPath {
            uri: format!("{}/{}", self.uri, id),
            _resource: PhantomData,
        }
    }
}

impl RedfishPath<ChassisInstance> {
    pub fn thermal(&self) -> RedfishPath<ThermalResource> {
        RedfishPath {
            uri: format!("{}/Thermal", self.uri),
            _resource: PhantomData,
        }
    }

    pub fn power(&self) -> RedfishPath<PowerResource> {
        RedfishPath {
            uri: format!("{}/Power", self.uri),
            _resource: PhantomData,
        }
    }
}

impl RedfishPath<ManagersCollection> {
    pub fn manager(&self, id: &str) -> RedfishPath<ManagerInstance> {
        RedfishPath {
            uri: format!("{}/{}", self.uri, id),
            _resource: PhantomData,
        }
    }
}

impl<R> RedfishPath<R> {
    pub fn uri(&self) -> &str {
        &self.uri
    }
}

// ── 用法 ──

fn build_paths() {
    let root = RedfishPath::root();

    // ✅ 合法的导航
    let thermal = root.chassis().instance("1").thermal();
    assert_eq!(thermal.uri(), "/redfish/v1/Chassis/1/Thermal");

    let bios = root.systems().system("1").bios();
    assert_eq!(bios.uri(), "/redfish/v1/Systems/1/Bios");

    // ❌ 编译错误：ServiceRoot 上没有 .thermal() 这个方法
    // root.thermal();

    // ❌ 编译错误：SystemsCollection 上没有 .bios() 这个方法
    // root.systems().bios();

    // ❌ 编译错误：ChassisInstance 上没有 .bios() 这个方法
    // root.chassis().instance("1").bios();
}
```

**消灭掉的一类 bug：** URI 拼得不成样子，以及想去一个“在这个父资源下面并不存在”的子资源。上下级的规矩是靠结构来强制的——要走到 `Thermal`，只有 `Chassis → Instance → Thermal` 这一条路。

回过头看这段代码，请分三块看：

- **标签。** 开头十一个结构体，从 `ServiceRoot` 到 `UpdateServiceResource`，一个数据都不存。定义里连大括号都没有，只有一个分号，所以它们的大小是零。它们只是十一种“标签”，每种对应图里的一个节点。
- **路径。** `RedfishPath<R>` 是路径本身。它真正存着的只有 `uri`，也就是网址的文字；`_resource: PhantomData<R>` 不占任何空间，只把标签 `R` 挂在路径的类型名字上。
- **站在哪里，能往哪儿走。** 后面每一段 `impl RedfishPath<某一种资源> { ... }` 都是在说：站在这种资源上，可以调用哪几个方法。比如 `.thermal()` 和 `.power()` 只写在 `RedfishPath<ChassisInstance>` 上，`.bios()` 只写在 `RedfishPath<ComputerSystem>` 上。每一个方法都在当前网址的后面接上一段，交回一条带着新标签的新路径。

用法那一小段，`root.chassis().instance("1").thermal()` 要从左往右读：从服务根出发，走到机箱名单，按编号 `"1"` 挑出一台机箱，再走到它的 `Thermal`。`assert_eq!` 检查最后得到的网址，正好是 `/redfish/v1/Chassis/1/Thermal`。再下一组是走到 1 号系统的 `Bios`，网址是 `/redfish/v1/Systems/1/Bios`。

末尾三处被注释掉的 ❌ 示范，都是“在当前这一栏里，选了一个没有的选项”。这三行要是不注释掉，编译器会报错，说找不到方法：

1. `root.thermal()`：`root` 是 `RedfishPath<ServiceRoot>`，站在服务根上。服务根下面没有直接挂着 `Thermal`，所以没有 `.thermal()` 这个方法可调。
2. `root.systems().bios()`：`root.systems()` 是 `RedfishPath<SystemsCollection>`，站在系统名单上。名单下面挂的是一台台系统，不是 BIOS，所以没有 `.bios()`。
3. `root.chassis().instance("1").bios()`：这是一台机箱的路径，`RedfishPath<ChassisInstance>`。BIOS 挂在计算机系统下面，不挂在机箱下面，所以也没有 `.bios()`。

> **📖 名词解释**
> - **导航（navigation）**：在一层套一层的资源里，怎样一步一步找到要操作的那样东西。
> - **树（tree）和节点（node）**：一层套一层的结构，像家谱：最上面是根，往下一层一层分叉。图里的每个名字叫一个节点。箭头从谁出发，谁就是上一级，叫父节点（parent）；箭头指向的，是它的子节点，也就是子资源。
> - **图里的几个名字**：`ServiceRoot` 是服务根。`Systems` 是计算机系统的名单。`Chassis`（机箱）的下面挂着散热数据（`Thermal`）和电源信息（`Power`）。`Processors` 是处理器，`Memory` 是内存，`Bios` 是 BIOS，本章开头讲过。`Managers`（管理器）是“负责管理这台服务器的那块控制器”的名单，BMC 就是其中一个管理器。`UpdateService` 是更新服务，也就是 Redfish 里负责固件更新的那项服务。
> - **集合（collection）和实例（instance）**：集合是“同一类东西的名单”，实例是名单里具体的一个。`SystemsCollection` 是所有系统的名单，`ComputerSystem` 是其中一台。名字里带 `Collection` 的路径，都只有一个“按编号挑出一个”的导航方法，比如 `system("1")`，`"1"` 就是这台系统的编号。
> - **幻影类型（phantom type）和资源类型标记**：幻影类型是只写在类型名字上、不占任何空间的一种标记，只给编译器看，第 9 章讲过。这里的 `ServiceRoot`、`SystemsCollection` 这些结构体就是资源类型标记：它们不存任何数据，只当标签用，告诉编译器“这条路径指向哪一种资源”。
> - **`RedfishPath<R>`**：一条带类型的路径。`R` 是类型参数，也就是尖括号里留的那个空，用的时候把资源类型标记填进去。
> - **`PhantomData<R>`**：第 9 章的幻影类型，第 1 节也用过。它一个字节都不占，只让路径的类型名字里多出一个 `R`。
> - **`uri: String` 前面没有 `pub`**：这个字段是私有的，只有定义它的那段代码（模块）里面能用。所以外面的代码没法自己动手拼一条 `RedfishPath`，只能从 `RedfishPath::root()` 出发，一个方法一个方法地走。
> - **`impl RedfishPath<ServiceRoot> { ... }`**：把方法只写在一种具体的路径上。`Self` 是“这个类型自己”的简写，在这里就是 `RedfishPath<ServiceRoot>`。
> - **`impl<R> RedfishPath<R>`**：紧跟在 `impl` 后面的 `<R>` 表示“不管 `R` 是哪一种资源”，所以 `uri()` 这个方法任何路径都有。
> - **`&self`、`&str`**：开头的 `&` 是借用：只借来用一用，不拿走。`&self` 是借来路径自己，`&str` 是借来的一段文字。
> - **`format!("{}/Systems", self.uri)`**：在当前网址的后面接上 `/Systems`。`{}` 是留出来填值的位置，这里填的是现在的网址。
> - **`assert_eq!`**：一个用来检查的宏：断言（assert）两边相等，不相等程序就出错停下。
> - **URI 拼得不成样子（malformed URI）**：网址的格式不对，比如多了一段、少了一段，或者把两段接错了顺序。

---

## 第 4 节 —— 带类型的遥测读取（类型化的命令 + 量纲分析，第 2 章 + 第 6 章）

先打个比方。

> **💡 生活比喻**
> 第 3 节说的是怎样一栏一栏找到要去的地方。找到了地方，那个窗口发哪一种单子，其实也是定好的。想想体检中心：心电图室只发心电图报告，量血压的地方只发血压记录。单子上每一栏旁边都印着单位，比如“次/分”“毫米汞柱”，所以你不会拿心率和血压去比谁大谁小。而且单子是科室核对过才发出来的：该填的栏都填上了，不会发给你一张缺了项目的单子。
>
> 对应到程序里：科室是一种资源，比如 `ThermalResource`；它发的那张单子，就是 `ValidThermalResponse`；印着单位的每一栏，是 `Celsius`（摄氏度）、`Rpm`（转每分钟）这样的带单位的类型；科室核对以后才发单，是 `parse()` 在解析的同时做了校验（第 7 章）。

这一节要用到三样学过的东西：第 3 节的带类型路径，第 2 章的类型化的命令，第 6 章的量纲分析，也就是带单位的类型。把带类型的资源路径和带单位的返回类型结合起来，编译器就知道每一个读数带的是什么单位：

```rust,ignore
use std::marker::PhantomData;

// ──── 带单位的类型（第 6 章） ────

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Celsius(pub f64);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Rpm(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Watts(pub f64);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Volts(pub f64);

// ──── 带类型的 Redfish GET（把第 2 章的模式用到 REST 上） ────

/// 一种 Redfish 资源的类型，决定了它解析出来的回应是什么类型。
pub trait RedfishResource {
    type Response;
    fn parse(json: &serde_json::Value) -> Result<Self::Response, RedfishError>;
}

// ──── 经过校验的散热回应（第 7 章） ────

#[derive(Debug)]
pub struct ValidThermalResponse {
    pub temperatures: Vec<TemperatureReading>,
    pub fans: Vec<FanReading>,
}

#[derive(Debug)]
pub struct TemperatureReading {
    pub name: String,
    pub reading: Celsius,           // ← 带单位的类型，不是 f64
    pub upper_critical: Celsius,
    pub status: HealthStatus,
}

#[derive(Debug)]
pub struct FanReading {
    pub name: String,
    pub reading: Rpm,               // ← 带单位的类型，不是 u32
    pub status: HealthStatus,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HealthStatus { Ok, Warning, Critical }

impl RedfishResource for ThermalResource {
    type Response = ValidThermalResponse;

    fn parse(json: &serde_json::Value) -> Result<ValidThermalResponse, RedfishError> {
        // 解析和校验一次做完 —— 边界校验（第 7 章）
        let temps = json["Temperatures"]
            .as_array()
            .ok_or_else(|| RedfishError::ValidationError(
                "missing Temperatures array".into(),
            ))?
            .iter()
            .map(|t| {
                Ok(TemperatureReading {
                    name: t["Name"]
                        .as_str()
                        .ok_or_else(|| RedfishError::ValidationError(
                            "missing Name".into(),
                        ))?
                        .to_string(),
                    reading: Celsius(
                        t["ReadingCelsius"]
                            .as_f64()
                            .ok_or_else(|| RedfishError::ValidationError(
                                "missing ReadingCelsius".into(),
                            ))?,
                    ),
                    upper_critical: Celsius(
                        t["UpperThresholdCritical"]
                            .as_f64()
                            .unwrap_or(105.0), // 缺少阈值时，用这个安全的默认值
                    ),
                    status: parse_health(
                        t["Status"]["Health"]
                            .as_str()
                            .unwrap_or("OK"),
                    ),
                })
            })
            .collect::<Result<Vec<_>, _>>()?;

        let fans = json["Fans"]
            .as_array()
            .ok_or_else(|| RedfishError::ValidationError(
                "missing Fans array".into(),
            ))?
            .iter()
            .map(|f| {
                Ok(FanReading {
                    name: f["Name"]
                        .as_str()
                        .ok_or_else(|| RedfishError::ValidationError(
                            "missing Name".into(),
                        ))?
                        .to_string(),
                    reading: Rpm(
                        f["Reading"]
                            .as_u64()
                            .ok_or_else(|| RedfishError::ValidationError(
                                "missing Reading".into(),
                            ))? as u32,
                    ),
                    status: parse_health(
                        f["Status"]["Health"]
                            .as_str()
                            .unwrap_or("OK"),
                    ),
                })
            })
            .collect::<Result<Vec<_>, _>>()?;

        Ok(ValidThermalResponse { temperatures: temps, fans })
    }
}

fn parse_health(s: &str) -> HealthStatus {
    match s {
        "OK" => HealthStatus::Ok,
        "Warning" => HealthStatus::Warning,
        _ => HealthStatus::Critical,
    }
}

// ──── 在已认证的会话上做带类型的 GET ────

impl RedfishSession<Authenticated> {
    pub fn get_resource<R: RedfishResource>(
        &self,
        path: &RedfishPath<R>,
    ) -> Result<R::Response, RedfishError> {
        let json = self.http_get(path.uri())?;
        R::parse(&json)
    }
}

// ── 用法 ──

fn read_thermal(
    session: &RedfishSession<Authenticated>,
    _proof: &LoginToken,
) -> Result<(), RedfishError> {
    let path = RedfishPath::root().chassis().instance("1").thermal();

    // 回应的类型是自动推断出来的：ValidThermalResponse
    let thermal = session.get_resource(&path)?;

    for t in &thermal.temperatures {
        // t.reading 是 Celsius —— 只能和 Celsius 比较
        if t.reading > t.upper_critical {
            println!("CRITICAL: {} at {:?}", t.name, t.reading);
        }

        // ❌ 编译错误：不能拿 Celsius 和 Rpm 比较
        // if t.reading > thermal.fans[0].reading { }

        // ❌ 编译错误：不能拿 Celsius 和 Watts 比较
        // if t.reading > Watts(350.0) { }
    }

    Ok(())
}
```

看这段代码，请抓住四件事：

- **带单位的类型。** `Celsius`、`Rpm`、`Watts`、`Volts` 是第 2 章和第 6 章讲过的新类型（newtype）：给一个数字贴上单位标签，装进一个罐子里。这里 `Rpm` 里面装的是 `u32`（只装 0 和正整数），另外三个装的是 `f64`（能装小数）。
- **一张只有两行的能力清单。** `RedfishResource` 用的是第 2 章“类型化的命令”那一招。`type Response;` 是关联类型：清单上留一个空，谁来照着做，谁就填上“这种资源解析出来的回应是什么类型”。`parse()` 规定：给它一份 JSON，交回 `Self::Response`，也就是填进去的那种回应；解析不成功，就交回一个 `RedfishError`。
- **一张校验过的单子。** `ValidThermalResponse` 名字里的 Valid 是“已校验”。它有两栏：`temperatures` 是温度读数的列表，`fans` 是风扇读数的列表。每条读数的 `reading` 都是带单位的类型，不再是光秃秃的数字。`HealthStatus` 是“多选一”的枚举：`Ok`（正常）、`Warning`（警告）、`Critical`（严重）。
- **把清单落实到散热资源上。** `impl RedfishResource for ThermalResource` 里，`type Response = ValidThermalResponse;` 把“散热资源的回应”钉死成这一种类型。`parse()` 就是第 7 章说的大门，它从 JSON 里一项一项地取值。

`parse()` 对缺了的东西有三种做法。`Temperatures` 列表、每条读数的 `Name`、温度的 `ReadingCelsius`、`Fans` 列表、风扇的 `Reading`，这几样必须有，缺了就交回 `ValidationError`（校验出错），不再往下解析。`UpperThresholdCritical`（严重阈值）缺了，就用 105.0 顶上；`Status` 里的 `Health` 缺了，就当它是 `"OK"`。`Health` 的值是文字，`parse_health` 把它翻译成枚举：`"OK"` 变成 `HealthStatus::Ok`，`"Warning"` 变成 `HealthStatus::Warning`，其余一律当成 `HealthStatus::Critical`。

所以只要手里拿着一个 `ValidThermalResponse`，里面的每条读数就一定是齐全的，后面的代码不用再检查一遍。

再往下，`get_resource` 把前面几节的保证合在了一个方法里：

- 它只写在 `RedfishSession<Authenticated>` 上：手里要是没有认证过的会话，根本没有这个方法（第 1 节）。
- 它要的是一条带类型的路径 `&RedfishPath<R>`，随手写的字符串传不进来（第 3 节）。
- `R: RedfishResource` 是给 `R` 定的门槛：`R` 必须是照着 `RedfishResource` 这张清单做过的资源。这样才写得出来 `R::parse(&json)`，意思是“请 `R` 自己来解析”。
- 它交回的是 `R::Response`：是哪一种资源，就交回哪一种回应，而不是原始的 JSON（第 2 章的类型化的命令）。它自己只做两步：`http_get` 取回 JSON，再交给 `R::parse`。

用法那一小段里，`read_thermal` 要调用的人出示 `&LoginToken`（第 2 节的登录令牌）。`path` 是 1 号机箱的 `Thermal` 路径，类型是 `RedfishPath<ThermalResource>`。调用 `session.get_resource(&path)?` 时，编译器查到 `ThermalResource` 的 `Response` 是 `ValidThermalResponse`，所以 `thermal` 是什么类型不用你写，它自己推断得出来。

`for` 循环里的 `if t.reading > t.upper_critical`，是拿摄氏度和摄氏度比：读数超过了严重阈值，就打印一行警告。两处被注释掉的 ❌ 示范，是比较的两边单位不同：`thermal.fans[0].reading` 是第一个风扇的转速，类型是 `Rpm`；`Watts(350.0)` 是 350 瓦的功率，类型是 `Watts`。它们都不是 `Celsius`，编译器拒绝这样的比较。

**消灭掉的几类 bug：**
- **单位搞混：** `Celsius` ≠ `Rpm` ≠ `Watts` —— 这样的比较，编译器直接拒绝。
- **缺字段导致程序崩溃（panic）：** `parse()` 在边界上就做了校验；拿到了一个 `ValidThermalResponse`，就保证所有字段都在。
- **回应的类型不对：** `get_resource(&thermal_path)` 交回的是 `ValidThermalResponse`，不是原始的 JSON。资源类型在编译期就决定了回应的类型。

> **📖 名词解释**
> - **遥测读取（telemetry read）**：读取设备定时报上来的测量数据。遥测本章开头讲过，比如温度、转速。读数（reading）就是传感器量出来的数。
> - **类型化的命令（typed command）**：第 2 章的模式。用关联类型把“请求”和“回应”绑在一起：请求是哪种类型，交回的回应就是哪种类型，编译期就定死了。
> - **量纲分析（dimensional analysis）**：第 6 章的办法。给每种单位套上它自己的类型，让编译器替你检查单位，单位不同的两个数不能放在一起比大小。
> - **新类型（newtype）**：把一个现成的类型装进一个新的结构体，再起一个贴切的新名字，当成全新的种类来用。`Celsius(pub f64)` 里面只装一个 `f64`；括号里的 `pub` 表示这个值是公开的，外面能直接读到。`Watts` 是瓦特，功率的单位；`Volts` 是伏特，电压的单位。这一段里 `Volts` 定义了但后面没有用到，`Watts` 只出现在注释掉的那行示范里。
> - **`#[derive(...)]`**：请编译器自动替这个类型实现括号里列出的几张清单。`Debug` 是“能打印出来看”；`Clone` 和 `Copy` 是“能复制”；`PartialEq` 是“能用 `==` 判断相等”；`PartialOrd` 是“能用 `>`、`<` 比大小”。比大小只在同一种类型内部进行：`Celsius` 只能和 `Celsius` 比。
> - **关联类型（associated type）**：能力清单上留的一个空，谁来照着做，谁就把它填上，填进去的是一个类型。`type Response;` 就是这个空。第 2 章讲过。
> - **`Self::Response` 和 `R::Response`**：读作“这个类型的 `Response`”。`Self` 指实现这张清单的那种类型，`R` 指传进来的那种资源类型。
> - **`serde_json::Value` 和 `json["Temperatures"]`**：`serde_json` 是一个处理 JSON 的包（crate），`Value` 是它里面“哪种 JSON 值都能装”的类型。`json["Temperatures"]` 是按名字取里面的一项；`t["Status"]["Health"]` 是先取 `Status`，再取它里面的 `Health`。本章开头讲过：这一项不存在时，得到的不是报错，而是一个 `null`。
> - **`.as_array()`、`.as_str()`、`.as_f64()`、`.as_u64()`**：试着把这个值看成“列表”“文字”“小数”“非负整数”。是，就给出 `Some(值)`；不是，就给出 `None`。
> - **`.ok_or_else(|| ...)`**：意思是“要是没有，就报这个错”。括号里是一个闭包，也就是临时写的一个小函数，它交回要报的错误。比如 `RedfishError::ValidationError("missing Name".into())`，就是报一个校验错误，原因是缺了 `Name` 这一项。
> - **`.unwrap_or(某个值)`**：意思是“要是没有，就用这个备用的值”。
> - **`.iter().map(...).collect::<Result<Vec<_>, _>>()`**：一条传送带。`.iter()` 把列表里的元素一个一个送出来；`.map(...)` 对每一个做一遍同样的加工；`.collect()` 把加工的结果收拢成一个列表（`Vec`）。尖括号里写着 `Result`，意思是：只要有一个元素出了错，整件事就交回那个错；全部成功，才交回列表。行尾的 `?` 表示“出了错，就把错误原样往上传”。
> - **`as u32`**：强制类型转换。`as_u64()` 给出的数是 `u64` 类型，而这里的 `Rpm` 里面装的是 `u32`，所以要转一下。
> - **`R: RedfishResource`**：写在尖括号里的“门槛”，叫 trait 约束（trait bound）：类型参数 `R` 必须是实现了 `RedfishResource` 这张清单的类型。
> - **自动推断（inferred）**：类型不用你写，编译器自己推出来。
> - **`println!("CRITICAL: {} at {:?}", ...)`**：`{}` 和 `{:?}` 是留出来填值的位置，按顺序填进 `t.name` 和 `t.reading`。字符串里的英文是程序运行时打印的话，`CRITICAL` 是“严重”，整句的意思是“严重：某个传感器的读数是多少”。

---

## 第 5 节 —— 用 builder 的类型状态发 PATCH（第 11 章，技巧 4）

先打个比方。

> **💡 生活比喻**
> 第 11 章技巧 4 讲过一张“必须填完整才能交”的表：必填项没填完时，这张表上压根没有“提交”按钮；每填完一项，表就换成另一种样式。这一次要改的是服务器的 BIOS 设置，就当是在填一张“改配置申请表”。表上有两个必填栏：启动顺序、TPM 状态。只有两个必填栏都填完，你手里那张表上才有“提交”按钮。栏没填完就想交？按钮根本不在表上。
>
> 对应到程序里：这张表是 `BiosPatchBuilder`；“这一栏填了没有”记在表的类型上，`FieldUnset` 是“没填”，`FieldSet` 是“已填”；“提交”按钮是 `.apply()`，它只写在 `BiosPatchBuilder<FieldSet, FieldSet>` 这一种类型上。

> **📖 名词解释**
> - **PATCH**：本章开头讲过的一种 HTTP 请求，意思是“改其中几项”。它带着的 PATCH 请求体，写明要改哪几项、改成什么。
> - **类型状态 builder**：第 11 章技巧 4 讲过的写法。builder（建造者）是“先填表、后交表”：先造一个半成品，再一项一项地设置，最后一步才交出去。把类型状态用上去，就是让“必填项填了没有”也写在类型上：没填完，最后那一步的方法根本不存在。
> - **类型上的“真 / 假”（type-level boolean）**：用类型来表示的开关。代码里的 `FieldUnset`（没填）当“假”，`FieldSet`（已填）当“真”。它们不存任何数据，运行时也不占地方，只是让编译器看得见“这一栏填了没有”。
> - **启动顺序和 TPM**：启动顺序（boot order）是开机时先从哪个设备试着启动的先后次序，第 2 节讲过。代码里的 `"Pxe"` 表示从网络启动，`"Hdd"` 表示从硬盘启动。TPM（Trusted Platform Module，可信平台模块）是主板上专门管安全的一块小芯片，用来保存密钥、检查开机时系统有没有被改动过。`TpmEnabled` 说的是它开着没有。
> - **`PhantomData<(BootOrder, TpmState)>`**：第 9 章的幻影类型。`_markers` 这个字段不存任何数据，只是把“两个必填栏填了没有”写在 builder 的类型名字上。

Redfish 的 PATCH 请求体必须带上特定的字段。用一个 builder 把 `.apply()` 管起来：必填字段都设置好了，它才存在。这样就能防止发出不完整的 PATCH 或者空的 PATCH：

```rust,ignore
use std::marker::PhantomData;

// ──── 必填字段用的“类型开关”：没填 / 已填 ────

pub struct FieldUnset;
pub struct FieldSet;

// ──── BIOS 设置的 PATCH builder ────

pub struct BiosPatchBuilder<BootOrder, TpmState> {
    boot_order: Option<Vec<String>>,
    tpm_enabled: Option<bool>,
    _markers: PhantomData<(BootOrder, TpmState)>,
}

impl BiosPatchBuilder<FieldUnset, FieldUnset> {
    pub fn new() -> Self {
        BiosPatchBuilder {
            boot_order: None,
            tpm_enabled: None,
            _markers: PhantomData,
        }
    }
}

impl<T> BiosPatchBuilder<FieldUnset, T> {
    /// 设置启动顺序 —— 把 BootOrder 标记换成 FieldSet。
    pub fn boot_order(self, order: Vec<String>) -> BiosPatchBuilder<FieldSet, T> {
        BiosPatchBuilder {
            boot_order: Some(order),
            tpm_enabled: self.tpm_enabled,
            _markers: PhantomData,
        }
    }
}

impl<B> BiosPatchBuilder<B, FieldUnset> {
    /// 设置 TPM 状态 —— 把 TpmState 标记换成 FieldSet。
    pub fn tpm_enabled(self, enabled: bool) -> BiosPatchBuilder<B, FieldSet> {
        BiosPatchBuilder {
            boot_order: self.boot_order,
            tpm_enabled: Some(enabled),
            _markers: PhantomData,
        }
    }
}

impl BiosPatchBuilder<FieldSet, FieldSet> {
    /// 只有在所有必填字段都设置好以后，.apply() 才存在。
    pub fn apply(
        self,
        session: &RedfishSession<Authenticated>,
        _proof: &ConfigureComponentsToken,
        system: &RedfishPath<ComputerSystem>,
    ) -> Result<(), RedfishError> {
        let body = serde_json::json!({
            "Boot": {
                "BootOrder": self.boot_order.unwrap(),
            },
            "Oem": {
                "TpmEnabled": self.tpm_enabled.unwrap(),
            }
        });
        session.http_patch(
            &format!("{}/Bios/Settings", system.uri()),
            &body,
        )?;
        Ok(())
    }
}

// ── 用法 ──

fn configure_bios(
    session: &RedfishSession<Authenticated>,
    configure: &ConfigureComponentsToken,
) -> Result<(), RedfishError> {
    let system = RedfishPath::root().systems().system("1");

    // ✅ 两个必填字段都设置了 —— 这时才有 .apply() 可用
    BiosPatchBuilder::new()
        .boot_order(vec!["Pxe".into(), "Hdd".into()])
        .tpm_enabled(true)
        .apply(session, configure, &system)?;

    // ❌ 编译错误：在 BiosPatchBuilder<FieldSet, FieldUnset> 上找不到 .apply()
    // BiosPatchBuilder::new()
    //     .boot_order(vec!["Pxe".into()])
    //     .apply(session, configure, &system)?;

    // ❌ 编译错误：在 BiosPatchBuilder<FieldUnset, FieldUnset> 上找不到 .apply()
    // BiosPatchBuilder::new()
    //     .apply(session, configure, &system)?;

    Ok(())
}
```

看这段代码，请留意三件事。它们都藏在类型的写法里：

- `BiosPatchBuilder::new()` 造出来的是 `BiosPatchBuilder<FieldUnset, FieldUnset>`：两栏都没填。`impl<T> BiosPatchBuilder<FieldUnset, T>` 的意思是：只要“启动顺序”这一栏还是 `FieldUnset`，就能调用 `.boot_order(...)`，另一栏填没填都行（`T` 表示“随便哪种”）。调用以后，交回来的是 `BiosPatchBuilder<FieldSet, T>`。`.tpm_enabled(...)` 同理，只是换成管“TPM 状态”那一栏。
- 这里有两种记录，是同步变化的。字段 `boot_order` 和 `tpm_enabled` 是运行时真正存值的地方：`None` 是“还没设置”，`Some(...)` 是“设置了”。类型参数 `BootOrder` 和 `TpmState` 是给编译器看的标记。方法每设置一个字段，也同时把对应的标记换成 `FieldSet`。所以能调用 `.apply()` 的时候，两个字段都已经设置过了：里面的两处 `.unwrap()` 取的就是设置进去的值。
- `.apply()` 要三样东西：一个认证过的会话 `&RedfishSession<Authenticated>`，一张“可以改部件配置”的通行证 `&ConfigureComponentsToken`，还有一条指向计算机系统资源的路径 `&RedfishPath<ComputerSystem>`。路径的类型限定了资源：指向别的资源的路径交不进去，随手写的一串字符串更不行。

用法那段里有两处被注释掉的 ❌ 示范：一处只设置了启动顺序，手里的 builder 是 `BiosPatchBuilder<FieldSet, FieldUnset>`；另一处什么都没设置，是 `BiosPatchBuilder<FieldUnset, FieldUnset>`。这两种类型上都没有 `.apply()`，所以编译器直接报错。

> **📖 名词解释**
> - **`serde_json::json!`**：一个宏，让你照着 JSON 的样子把请求体直接写出来。这份请求体里，`Boot` 下面的 `BootOrder` 是启动顺序；`Oem` 下面的 `TpmEnabled` 是“TPM 开没开”。`Oem` 是 Redfish 里留给厂商放自己特有设置的地方。
> - **`format!("{}/Bios/Settings", system.uri())`**：在系统资源的网址后面接上 `/Bios/Settings`，得到这台系统的 BIOS 设置的网址。

**消灭掉的几类 bug：**
- **空的 PATCH：** 必填字段没有每一个都设置，就调用不了 `.apply()`。
- **缺少权限：** `.apply()` 要求拿出 `&ConfigureComponentsToken`。
- **资源搞错了：** 它要的是一个 `&RedfishPath<ComputerSystem>`，不是随手写的一串字符串。

---

## 第 6 节 —— 固件更新的生命周期（一次性类型 + 类型状态，第 3 章 + 第 5 章）

先打个比方。

> **💡 生活比喻**
> 还是第 5 章那台更新系统的游戏机：传文件、检查、安装、重启，一步都不能少，哪一步都不能做两遍。这一次，把整个过程想成一张要跑好几个窗口的单子。上传窗口收走你手里“待上传”的单子，换发一张“已上传”的；检查窗口只收“已上传”的单子，收走以后换发“已校验”的；安装窗口只收“已校验”的单子，而且一装下去，这张单子就被收走了。每换一个窗口，旧单子都被收走，你手里永远只有“当前这一步”的那一张。所以你既跳不过一个窗口，也没法在同一个窗口办两遍。
>
> 对应到程序里：单子是 `FirmwareUpdate<S>`，`S` 就是单子上写的状态：`FwIdle`（待上传）、`FwUploaded`（已上传）、`FwVerified`（已校验）……换发单子，是每一步的方法把自己的 `self` 用掉，再交回下一个状态的 `FirmwareUpdate<...>`。

> **📖 名词解释**
> - **`UpdateService`**：Redfish 里负责固件更新的那项服务，网址是 `/redfish/v1/UpdateService`。**推送镜像（push image）**，就是把新的固件镜像文件传给 BMC。

Redfish 的 `UpdateService` 有一套严格的顺序：推送镜像 → 校验 → 应用 → 重启。每一步都必须恰好做一次，而且要按顺序来。

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Uploading : push_image()
    Uploading --> Uploaded : upload completes
    Uploaded --> Verified : verify() ✓
    Uploaded --> Failed : verify() ✗
    Verified --> Applying : apply() — consumes Verified
    Applying --> NeedsReboot : apply completes
    NeedsReboot --> [*] : reboot()
    Failed --> [*]

    note right of Verified : apply() consumes this state —
    note right of Verified : can't apply twice
```

这张状态图里的英文保留原样，读法和第 1 节的状态图一样：`A --> B : 做的事` 读作“做了这件事，就从 A 走到 B”。它画的是固件更新的流程：

- `[*] --> Idle`：从 `Idle`（空闲）开始。
- `Idle --> Uploading : push_image()`：调用 `push_image()` 推送镜像，进入 `Uploading`（上传中）。
- `Uploading --> Uploaded : upload completes`：上传完成，进入 `Uploaded`（已上传）。
- `Uploaded --> Verified : verify() ✓`：调用 `verify()`，校验通过（✓），进入 `Verified`（已校验）。
- `Uploaded --> Failed : verify() ✗`：调用 `verify()`，校验失败（✗），进入 `Failed`（失败）。
- `Verified --> Applying : apply() — consumes Verified`：调用 `apply()` 开始应用，它会把 `Verified` 状态用掉，进入 `Applying`（应用中）。
- `Applying --> NeedsReboot : apply completes`：应用完成，进入 `NeedsReboot`（需要重启）。
- `NeedsReboot --> [*] : reboot()`：调用 `reboot()` 重启，流程到此结束。
- `Failed --> [*]`：失败以后，流程也到此结束。
- 右边贴着一张便签（note），贴在 `Verified` 旁边，分成两行写，说的是同一句话：`apply()` 会把这个状态用掉——所以不可能应用两次。

```rust,ignore
use std::marker::PhantomData;

// ──── 固件更新的各种状态 ────

pub struct FwIdle;
pub struct FwUploaded;
pub struct FwVerified;
pub struct FwApplying;
pub struct FwNeedsReboot;

pub struct FirmwareUpdate<S> {
    task_uri: String,
    image_hash: String,
    _phase: PhantomData<S>,
}

impl FirmwareUpdate<FwIdle> {
    pub fn push_image(
        session: &RedfishSession<Authenticated>,
        _proof: &ConfigureManagerToken,
        image: &[u8],
    ) -> Result<FirmwareUpdate<FwUploaded>, RedfishError> {
        // POST /redfish/v1/UpdateService/Actions/UpdateService.SimpleUpdate（向这个网址发 POST 请求）
        // 或者用 multipart 这种多段格式，把镜像推送到 /redfish/v1/UpdateService/upload
        let _ = image;
        println!("Image uploaded ({} bytes)", image.len());
        Ok(FirmwareUpdate {
            task_uri: "/redfish/v1/TaskService/Tasks/1".to_string(),
            image_hash: "sha256:abc123".to_string(),
            _phase: PhantomData,
        })
    }
}

impl FirmwareUpdate<FwUploaded> {
    /// 校验镜像是否完好。成功时交回 FwVerified 状态。
    pub fn verify(self) -> Result<FirmwareUpdate<FwVerified>, RedfishError> {
        // 反复查询任务进度（轮询），直到校验完成
        println!("Image verified: {}", self.image_hash);
        Ok(FirmwareUpdate {
            task_uri: self.task_uri,
            image_hash: self.image_hash,
            _phase: PhantomData,
        })
    }
}

impl FirmwareUpdate<FwVerified> {
    /// 应用这次更新。它会把 self 用掉 —— 所以不可能应用两次。
    /// 这就是第 3 章讲的一次性类型模式。
    pub fn apply(self) -> Result<FirmwareUpdate<FwNeedsReboot>, RedfishError> {
        // PATCH /redfish/v1/UpdateService —— 设置 ApplyTime
        println!("Firmware applied from {}", self.task_uri);
        // self 已经被移走 —— 再调用一次 apply() 是编译错误
        Ok(FirmwareUpdate {
            task_uri: self.task_uri,
            image_hash: self.image_hash,
            _phase: PhantomData,
        })
    }
}

impl FirmwareUpdate<FwNeedsReboot> {
    /// 重启，让新固件生效。
    pub fn reboot(
        self,
        session: &RedfishSession<Authenticated>,
        _proof: &ConfigureManagerToken,
    ) -> Result<(), RedfishError> {
        // POST .../Actions/Manager.Reset，正文是 {"ResetType": "GracefulRestart"}
        let _ = session;
        println!("BMC rebooting to activate firmware");
        Ok(())
    }
}

// ── 用法 ──

fn update_bmc_firmware(
    session: &RedfishSession<Authenticated>,
    manager_proof: &ConfigureManagerToken,
    image: &[u8],
) -> Result<(), RedfishError> {
    // 每一步都交回下一个状态 —— 旧的状态被用掉了
    let uploaded = FirmwareUpdate::push_image(session, manager_proof, image)?;
    let verified = uploaded.verify()?;
    let needs_reboot = verified.apply()?;
    needs_reboot.reboot(session, manager_proof)?;

    // ❌ 编译错误：使用了被移走的值 `verified`
    // verified.apply()?;

    // ❌ 编译错误：FirmwareUpdate<FwUploaded> 上没有 .apply() 这个方法
    // uploaded.apply()?;      // 必须先校验！

    // ❌ 编译错误：push_image 要求拿出 &ConfigureManagerToken
    // FirmwareUpdate::push_image(session, &login_token, image)?;

    Ok(())
}
```

和第 1 节一样，这几个方法的方法体都是桩：没有真的上传镜像，只是打印一行字，交回写死的假数据。这里要看的是类型的走法。`update_bmc_firmware()` 中间那四行，正好一步一行：`push_image` 交回 `uploaded`，它是 `FirmwareUpdate<FwUploaded>`；`verify()` 把它用掉，交回 `verified`（`FirmwareUpdate<FwVerified>`）；`apply()` 再把 `verified` 用掉，交回 `needs_reboot`（`FirmwareUpdate<FwNeedsReboot>`）；最后 `reboot()` 把它用掉，流程结束。你手里的值永远只有一个，它的类型写明了“现在走到哪一步”。校验失败时（图里的 `Failed`），`verify()` 交回的是错误（`Err`），手里不再有任何 `FirmwareUpdate`，流程也就到此为止。

后面三处被注释掉的 ❌ 示范，对应三种做错的事：

1. 再调用一次 `verified.apply()`：`verified` 已经在上一步被移走了。
2. 在 `uploaded` 上调用 `.apply()`：它是 `FirmwareUpdate<FwUploaded>`，这个类型上没有 `.apply()`，必须先校验。
3. 拿一张别的令牌去调用 `push_image`（例子里写的是 `&login_token`）：不行，它要的是 `&ConfigureManagerToken`。

> **📖 名词解释**
> - **任务（task）和 `task_uri`**：Redfish 把上传固件这种要花时间的事登记成一项“任务”，给它一个专门的网址。`task_uri` 存的就是这个网址，例子里是 `/redfish/v1/TaskService/Tasks/1`，以后可以照着它去查进度。注释里的“轮询”，就是一遍一遍地去问“做完了吗”。
> - **`image_hash` 和 `sha256`**：`image_hash` 是镜像的摘要，第 5 章讲过：它像文件的指纹，文件哪怕只变了一点，指纹就对不上。`sha256:abc123` 的意思是“用 SHA-256 这种算法算出的指纹是 abc123”，这里是随手写的占位值。校验镜像是否完好，核对的通常就是这样的指纹。
> - **multipart**：一种可以在一个请求里装着文件一起发送的格式。注释里说的另一条路，就是把镜像文件用这种格式直接推送到 `/redfish/v1/UpdateService/upload`。
> - **`ApplyTime`**：Redfish 更新服务里的一个设置项，规定“什么时候应用这次更新”。
> - **`{"ResetType": "GracefulRestart"}`**：请求体。`ResetType` 是重置的方式，`GracefulRestart` 是其中一种：正常地关机再重新启动，不是直接断电。
> - **“等着重启后生效”（staged）**：固件已经应用进去了，但还没重启，所以还没起作用。
> - **`&[u8]`**：借用来的一段字节。`image` 参数就是这个类型，里面装的是固件镜像文件的内容。

**消灭掉的几类 bug：**
- **应用了没校验过的固件：** `.apply()` 只存在于 `FwVerified` 上。
- **重复应用：** `apply()` 会把 `self` 用掉 —— 被移走的值不能再用了。
- **跳过重启：** `FwNeedsReboot` 是一个单独的类型；固件还只是在“等着重启后生效”的阶段时，你不可能不小心接着去做平常的操作。
- **未经授权就更新：** `push_image()` 要求拿出 `&ConfigureManagerToken`。

---

## 第 7 节 —— 把它们全部拼到一起

下面是完整的诊断工作流，它把前面六节的内容全都组合了起来：

```rust,ignore
fn full_redfish_diagnostic() -> Result<(), RedfishError> {
    // ── 1. 会话的生命周期（第 1 节） ──
    let session = RedfishSession::new("bmc01.lab.local");
    let session = session.connect()?;

    // ── 2. 权限令牌（第 2 节） ──
    // 管理员登录 —— 拿到全部能力令牌
    let (session, _login, configure, manager) =
        session.login_admin("admin", "p@ssw0rd")?;

    // ── 3. 带类型的导航（第 3 节） ──
    let thermal_path = RedfishPath::root()
        .chassis()
        .instance("1")
        .thermal();

    // ── 4. 带类型的遥测读取（第 4 节） ──
    let thermal: ValidThermalResponse = session.get_resource(&thermal_path)?;

    for t in &thermal.temperatures {
        // Celsius 只能和 Celsius 比较 —— 这是量纲带来的安全
        if t.reading > t.upper_critical {
            println!("🔥 {} is critical: {:?}", t.name, t.reading);
        }
    }

    for f in &thermal.fans {
        if f.reading < Rpm(1000) {
            println!("⚠ {} below threshold: {:?}", f.name, f.reading);
        }
    }

    // ── 5. 类型安全的 PATCH（第 5 节） ──
    let system_path = RedfishPath::root().systems().system("1");

    BiosPatchBuilder::new()
        .boot_order(vec!["Pxe".into(), "Hdd".into()])
        .tpm_enabled(true)
        .apply(&session, &configure, &system_path)?;

    // ── 6. 固件更新的生命周期（第 6 节） ──
    let firmware_image = include_bytes!("bmc_firmware.bin");
    let uploaded = FirmwareUpdate::push_image(&session, &manager, firmware_image)?;
    let verified = uploaded.verify()?;
    let needs_reboot = verified.apply()?;

    // ── 7. 干净地收尾 ──
    needs_reboot.reboot(&session, &manager)?;
    session.logout();

    Ok(())
}
```

这个函数把前面六节的内容串成了一条线。注意原文说的是“六节”，而代码里的步骤编号排到了 7：前 6 步对应前面六节，第 7 步是收尾——退出登录，把会话交出去。

> **📖 名词解释**
> - **`login_admin("admin", "p@ssw0rd")`**：第 2 节的管理员登录，一次交回四样东西：认证过的会话，加上 `LoginToken`、`ConfigureComponentsToken`、`ConfigureManagerToken` 三张令牌。`let (session, _login, configure, manager) = ...` 把它们分别接住；名字 `_login` 带下划线，是因为后面用不到这张登录令牌。`"admin"` 和 `"p@ssw0rd"` 是例子里随便写的用户名和密码。
> - **`include_bytes!`**：一个宏。编译的时候，它把一个文件的内容原样塞进程序里，变成一段字节。这里塞进去的是固件镜像文件 `bmc_firmware.bin`。
> - **`{}` 和 `{:?}`**：`println!` 里留出来填值的位置，按顺序填进后面的值。字符串里的英文是程序运行时打印的话：`is critical` 是“超过了危险线”，`below threshold` 是“低于警戒线”。
> - **`Rpm(1000)`**：造一个转速值，1000 转每分钟。风扇的读数比它低，就打印一行警告。
> - **`"bmc01.lab.local"`**：例子里那台 BMC 的主机名（地址）。

### 编译器证明了什么

下面这张表把十二类 bug 一个一个对上号：每一类是什么 bug，靠什么挡住，用的是哪个模式、出自哪一节。

| # | bug 类别 | 怎样防住它 | 用的模式（出自哪一节） |
|---|-----------|-------------------|-------------------|
| 1 | 在没通过认证的会话上发请求 | `http_get()` 只写在 `Session<Authenticated>` 上 | 类型状态（第 1 节） |
| 2 | 提权 | 操作员登录不会发回 `ConfigureManagerToken` | 能力令牌（第 2 节） |
| 3 | Redfish 的 URI 拼错 | 导航方法强制“父资源 → 子资源”的层级 | 幻影类型（第 3 节） |
| 4 | 单位搞混（°C、RPM、W 之间） | `Celsius`、`Rpm`、`Watts` 是三种不同的类型 | 量纲分析（第 4 节） |
| 5 | JSON 里缺了字段 → 程序崩溃（panic） | `ValidThermalResponse` 在解析的边界上就做了校验 | 经过校验的边界（第 4 节） |
| 6 | 回应的类型不对 | `RedfishResource::Response` 对每一种资源都是固定的 | 类型化的命令（第 4 节） |
| 7 | PATCH 的请求体不完整 | 只有所有字段都是 `FieldSet` 时，`.apply()` 才存在 | 类型状态 builder（第 5 节） |
| 8 | 做 PATCH 时权限不够 | `.apply()` 要求拿出 `&ConfigureComponentsToken` | 能力令牌（第 5 节） |
| 9 | 应用没校验过的固件 | `.apply()` 只存在于 `FwVerified` 上 | 类型状态（第 6 节） |
| 10 | 固件被应用了两次 | `apply()` 把 `self` 用掉 —— 值被移走了 | 一次性类型（第 6 节） |
| 11 | 没有授权却更新固件 | `push_image()` 要求拿出 `&ConfigureManagerToken` | 能力令牌（第 6 节） |
| 12 | 退出登录之后还在用会话 | `logout()` 把会话用掉了 | 所有权（第 1 节） |

> **📖 名词解释**
> - **解析的边界（parse boundary）**：数据从“外面传来的原始 JSON”变成“程序里带类型的值”的那道门口。第 7 章讲过：在这道门口就把数据检查好，过了门口的值一定是对的。
> - **所有权（ownership）**：每个值都有唯一的主人；主人把它交出去（move）以后，自己就不能再用了。`logout()` 的参数是 `self`，调用它就是把会话交出去，以后再也拿不到它。

**全部十二项保证加在一起，总的运行时开销：零。**

编译出来的程序，发出的 HTTP 请求和不带类型的那一版一模一样——只不过，不带类型的那一版可能出 12 类 bug，而这一版不会。

---

## 对比：IPMI 集成（第 10 章）和 Redfish 集成

先打个比方。

> **💡 生活比喻**
> 一套“办事要出示证件、单子要按顺序换发”的规矩，并不管材料是怎么送到窗口的：装在信封里递进去，或者扫描成电子文件发过去，规矩都一样管用。第 10 章和这一章用的是同一套规矩，只是“送材料的方式”不同。
>
> 对应到程序里：规矩是类型系统里的那些模式；送材料的方式是**传输方式（transport）**：第 10 章（IPMI）送的是原始字节，这一章（Redfish）送的是 JSON。

| 方面 | 第 10 章（IPMI） | 这一章（Redfish） |
|-----------|-------------|----------------------|
| 传输方式 | 用 KCS/LAN 传原始字节 | 用 HTTPS 传 JSON |
| 导航 | 一层平的命令编号（NetFn/Cmd） | 有层级的 URI 树 |
| 回应的绑定 | `IpmiCmd::Response` | `RedfishResource::Response` |
| 权限模型 | 只有一个 `AdminToken` | 按角色发放的多个令牌 |
| 请求正文的构造 | 字节数组 | 针对 JSON 的类型状态 builder |
| 更新的生命周期 | 没有讲到 | 完整的类型状态链 |
| 用到的模式 | 7 | 8（多了类型状态 builder） |

> **📖 名词解释**
> - **KCS / LAN**：IPMI 传消息的两条路。KCS 全称 Keyboard Controller Style（键盘控制器风格），是在机器内部走的一条通路；LAN 是走网络。第 10 章的 IPMI 命令，就是用这两种方式传原始字节的。
> - **NetFn / Cmd**：IPMI 给每条命令编的号。NetFn（network function）说的是“哪一大类”，Cmd 是这一大类里的“第几条”。两个号并排写，是一层平的，没有上下级。
> - **导航（navigation）**：怎样找到要操作的那样东西。IPMI 里靠记命令编号；Redfish 里靠网址一层一层往下找，像一棵树，所以叫“有层级的 URI 树”。
> - **回应的绑定（response binding）**：一条命令“换回来的是哪种结果”是怎样定下来的。两章都用关联类型：第 10 章是 `IpmiCmd::Response`，这一章是 `RedfishResource::Response`。
> - **权限模型**：规定“有哪几种权限凭证”的办法。第 10 章只有一种令牌 `AdminToken`；这一章按角色发好几种令牌。
> - **请求正文（payload）**：请求里真正带着送过去的数据。第 10 章是直接拼字节数组；这一章是用类型状态 builder 拼出 JSON。
> - **完整的类型状态链（full type-state chain）**：像第 6 节那样，从推送、校验、应用到重启，每一步是一个状态，一环扣一环。

这两章正好互为补充：第 10 章展示了这些模式在字节这一层管用；这一章展示了它们在 REST/JSON 这一层照样管用，而且用法一模一样。类型系统不在乎数据是怎么传的——不管走哪条路，它都能证明程序是对的。

## 关键要点

1. **八个模式组合成了一个 Redfish 客户端** —— 会话的类型状态、能力令牌、带幻影类型的 URI、类型化的命令、量纲分析、经过校验的边界、类型状态 builder，还有只能应用一次的固件应用。
2. **十二类 bug 变成了编译错误** —— 见上面的表。
3. **运行时开销为零** —— 每一个证明令牌、幻影类型和类型状态标记，编译以后都消失得干干净净。编译出来的程序，和手写的不带类型的代码一模一样。
4. **REST API 得到的好处，和按字节打交道的协议一样多** —— 第 2 章到第 9 章的那些模式，既适用于“用 HTTPS 传 JSON”（Redfish），也同样适用于“用 KCS 传字节”（IPMI）。
5. **对权限的把关靠的是结构，不是流程** —— 函数签名写明了需要什么；由编译器来强制执行。
6. **这是一份设计模板** —— 把资源类型标记、能力令牌和 builder 改一改，让它们适合你手头那份 Redfish schema，以及你所在组织的角色层级。

> **📖 名词解释**
> - **证明令牌（proof token）**：第 4 章的能力令牌。它是一张“我有权做这件事”的证明，调用函数时出示一下。
> - **编译以后消失（compiles away）**：这些东西只给编译器看，编译完就不留任何痕迹，所以程序运行时不会为它们多花一点时间。
> - **手写的不带类型的代码（hand-rolled untyped code）**：不靠这些类型技巧、全凭程序员自己一步步写出来的版本，就像本章开头那个 `RedfishClient`。
> - **靠结构，不靠流程（structural, not procedural）**：靠流程，是靠人每次都记得“先查一下权限”；靠结构，是把要求写进类型和函数签名里，写错了就编译不过。
> - **设计模板（design template）**：可以照着套用的样板。以后自己搭类似的程序，可以从这一章的代码出发来改。
> - **资源类型标记**：第 9 章的幻影类型，第 3 节用来标明“这条路径指向哪种资源”的那些类型，比如 `ComputerSystem`。
> - **角色层级（role hierarchy）**：一个组织里有哪几种角色，各能做什么，按高低排起来。

---
