## 迭代器常用工具速查 {#iterator-power-tools-reference}

> **你将学到什么：** 比 `filter`/`map`/`collect` 更进一步的迭代器组合器（combinator）—— `enumerate`、`zip`、`chain`、`flat_map`、`scan`、`windows` 和 `chunks`。要把 C 风格里靠下标的 `for` 循环，换成又安全、表达力又强的 Rust 迭代器，它们必不可少。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **迭代器（iterator）**：一条传送带，每次吐出一个元素，直到没有为止（第 12 章讲过）。
> - **组合器（combinator）**：迭代器的“改装”方法。接在迭代器后面调用，它收进一条传送带，交回一条改造过的传送带：元素照旧一个一个吐出来，只是途中被编了号、配了对，或者被加工过。
> - **迭代器链（iterator chain）**：把几个组合器用点号一个接一个串起来，前一台交出的元素直接喂给后一台，比如 `names.iter().zip(&statuses).zip(&durations_ms)`。整条链也叫流水线（pipeline）。

> **💡 生活比喻**
> 英文标题里的 power tools 是“电动工具”：原来要用手拧半天的螺丝，换成电钻，一按开关就拧好了。这一节讲的方法，就是迭代器的“电动工具”。
>
> 把迭代器想成一条传送带，`enumerate`、`zip`、`fold` 这些方法就是挂在传送带旁的一台台小机器。零件从这头进、那头出，中间经过哪几台机器，出来就是什么样。
>
> 对应到程序里：传送带是迭代器；小机器是各个方法；串起来的机器是迭代器链；从最后一台机器出来的元素，最后用 `collect` 收进箱子（比如一个 `Vec`）。

只用 `filter`/`map`/`collect` 这条基本链，就能应付很多情况，不过 Rust 的迭代器库还要丰富得多。这一节讲的是你每天都会用到的工具——尤其是把下面这几种 C 循环翻译成 Rust 的时候：自己动手记下标的循环、把结果一点点累积起来的循环，以及把数据按固定大小分块处理的循环。

### 速查表

| 方法 | 对应的 C 写法 | 它做什么 | 交出什么 |
|--------|-------------|-------------|---------|
| `enumerate()` | `for (int i=0; ...)` | 让每个元素和它的下标配成一对 | `(usize, T)` |
| `zip(other)` | 几个数组用同一个下标一起遍历 | 把两个迭代器吐出的元素两两配对 | `(A, B)` |
| `chain(other)` | 先处理数组 1，再处理数组 2 | 把两个迭代器首尾相接 | `T` |
| `flat_map(f)` | 嵌套循环（循环里还套着循环） | 先做变换，再摊平一层 | `U` |
| `windows(n)` | `for (int i=0; i<len-n+1; i++) &arr[i..i+n]` | 长度为 `n`、互相有重叠的切片 | `&[T]` |
| `chunks(n)` | 一次处理 `n` 个元素 | 长度为 `n`、互不重叠的切片 | `&[T]` |
| `fold(init, f)` | `int acc = init; for (...) acc = f(acc, x);` | 归并成一个值 | `Acc` |
| `scan(init, f)` | 一边累积，一边输出 | 和 `fold` 类似，但会把中间结果也交出来 | `Option<B>` |
| `take(n)` / `skip(n)` | 让循环从某个偏移量开始 / 限制循环次数 | 取前 `n` 个 / 跳过前 `n` 个元素 | `T` |
| `take_while(f)` / `skip_while(f)` | `while (pred) {...}` | 条件成立期间一直取 / 一直跳过 | `T` |
| `peekable()` | 用 `arr[i+1]` 往前多看一位 | 可以调用 `.peek()` 偷看下一个元素，但不把它取走 | `T` |
| `step_by(n)` | `for (i=0; i<len; i+=n)` | 每次往前跳 `n` 步，取一个元素 | `T` |
| `unzip()` | 把并行的几个数组拆开 | 把一对对的元素分别收进两个集合 | `(A, B)` |
| `sum()` / `product()` | 累加 / 累乘 | 用 `+` 或 `*` 归并 | `T` |
| `min()` / `max()` | 找最大值和最小值 | 返回 `Option<T>` | `Option<T>` |
| `any(f)` / `all(f)` | `bool found = false; for (...) ...` | 布尔查找，结果一确定就提前停下（短路） | `bool` |
| `position(f)` | `for (i=0; ...) if (pred) return i;` | 第一个符合条件的元素的下标 | `Option<usize>` |

这张表这样读：

- 第一列是方法名，括号里是参数：`other` 是另一个迭代器，`f` 是你传进去的闭包，`n` 是个数，`init` 是起始值。
- 第二列是 C 里做同一件事的典型写法。
- 第四列是“交出什么”，写的是元素的类型。`T`、`A`、`B`、`U` 都是占位字母，表示“元素是什么类型”，用到的时候把具体类型填进去（这就是泛型：带“空格”的代码模板）。比如 `enumerate()` 那一行的 `(usize, T)`，意思是“一对：下标加元素”，其中 `usize` 是表示下标和长度的非负整数类型。`Acc` 是累积器（accumulator）的类型，也就是一路累积下来、最后交出的那个值的类型。
- 带 `Option` 的，表示“盒子里可能有、也可能没有”。比如 `min()` / `max()` 碰到一个元素都没有的传送带，就交出 `None`。
- `&[T]` 是一段切片的借用：切片是向主人借来用的一小段连续的数据。

> **📖 名词解释**
> - **谓词（predicate）**：一个判断条件，回答只有 `true` 或 `false` 两种。表里的 `pred` 就是它的简写。
> - **累积器（accumulator）**：一个“到目前为止的结果”。每来一个元素，就把它并进去，更新一次。
> - **短路（short-circuit）**：答案一确定就马上停下，不再往下看。比如 `any(f)` 只要碰到一个符合条件的元素，就已经知道结果是 `true` 了。

### `enumerate`：下标加值（代替 C 里靠下标的循环）

先打个比方。

> **💡 生活比喻**
> 体育课排队报数，每个人要报两样东西：“我是第几个”和“我是谁”。`enumerate` 就是让传送带上的元素这样报数：先报下标，再报自己，编号从 0 开始。
>
> 对应到程序里：“第几个”是下标 `i`，“我是谁”是元素本身，两个合起来是一对。

```rust
fn main() {
    let sensors = ["GPU_TEMP", "CPU_TEMP", "FAN_RPM", "PSU_WATT"];

    // C 风格的写法：for (int i = 0; i < 4; i++) printf("[%d] %s\n", i, sensors[i]);
    for (i, name) in sensors.iter().enumerate() {
        println!("[{i}] {name}");
    }

    // 查找某个指定传感器的下标
    let gpu_idx = sensors.iter().position(|&s| s == "GPU_TEMP");
    println!("GPU sensor at index: {gpu_idx:?}");  // 输出 Some(0)
}
```

程序打印出四行：`[0] GPU_TEMP`、`[1] CPU_TEMP`、`[2] FAN_RPM`、`[3] PSU_WATT`。有三个要点：

- `sensors.iter()` 把数组变成一条传送带，一次吐出一个元素的借用。
- `.enumerate()` 给每个元素配上它的下标，吐出来的从“一个元素”变成“一对：下标和元素”。
- `for (i, name) in ...` 用模式匹配把这一对当场拆开：`i` 是下标，`name` 是元素。

对照一下注释里的 C 写法：C 里要自己管一个计数器 `i`，每一轮再用 `sensors[i]` 去数组里取值。Rust 里“按顺序取出下一个元素”这件事交给了传送带，你只管接。开头说的“安全”就有这一层意思：没有自己算的下标，也就没有把下标算错的机会。

后半段用的是速查表最后一行的 `position`：找出第一个符合条件的元素的下标。传给它的闭包 `|&s| s == "GPU_TEMP"` 读作“把元素外面那层借用剥掉，看看它是不是 `GPU_TEMP`”。找到了，交出 `Some(下标)`；一个也没找到，交出 `None`。`GPU_TEMP` 排在第 0 个，所以打印 `GPU sensor at index: Some(0)`，意思是“GPU 传感器在下标 0 处”。

### `zip`：并行遍历（代替几个数组共用一个下标的循环）

> **💡 生活比喻**
> zip 的本义是“拉链”：左右两排链齿，一个咬着一个，拉下来就合成一条。`zip` 也是这样：两条传送带各吐出一个元素，马上配成一对。
>
> 对应到程序里：两排链齿是两个迭代器；咬在一起的每一对，就是交出来的 `(A, B)`。

```rust
fn main() {
    let names = ["accel_diag", "nic_diag", "cpu_diag"];
    let statuses = [true, false, true];
    let durations_ms = [1200, 850, 3400];

    // 用 C 写：for (int i=0; i<3; i++) printf("%s: %s (%d ms)\n", names[i], ...);
    for ((name, passed), ms) in names.iter().zip(&statuses).zip(&durations_ms) {
        let status = if *passed { "PASS" } else { "FAIL" };
        println!("{name}: {status} ({ms} ms)");
    }
}
```

三个数组一样长，同一个下标上的三个值说的是同一项诊断：名字、有没有通过、花了多少毫秒。程序打印出三行：`accel_diag: PASS (1200 ms)`、`nic_diag: FAIL (850 ms)`、`cpu_diag: PASS (3400 ms)`。

这里连着用了两次 `.zip()`，所以每一轮交出来的是“一对，再配一个”：`((name, passed), ms)`。第一次 `zip` 把名字和“通过与否”配成一对，第二次 `zip` 再把这一对和毫秒数配起来。`for` 后面写的 `((name, passed), ms)` 就是照着这个一层套一层的形状拆开的。`*passed` 取出布尔值本身：它是 `true`，`status` 就是 `"PASS"`（通过）；否则就是 `"FAIL"`（没通过）。

C 里做同一件事，要让三个数组共用一个下标 `i`，一起往前走。`zip` 不用下标：两条传送带一样长时正好两两配完；长短不同时，短的那条用完就停。

### `chain`：把两个迭代器首尾相接

> **💡 生活比喻**
> 两支队伍排成一支：第一队全部走完，第二队才接着走，中间不插队。`chain` 就是把两条传送带接成一条：先吐完第一条上的元素，再吐第二条上的。

```rust
fn main() {
    let critical = vec!["ECC error", "Thermal shutdown"];
    let warnings = vec!["Link degraded", "Fan slow"];

    // 按优先级顺序处理所有事件
    let all_events: Vec<_> = critical.iter().chain(warnings.iter()).collect();
    println!("{all_events:?}");
    // 输出：["ECC error", "Thermal shutdown", "Link degraded", "Fan slow"]
}
```

`critical`（严重事件）和 `warnings`（警告事件）是两个 `Vec`。`critical.iter().chain(warnings.iter())` 先吐出第一个里的元素，吐完了接着吐第二个里的，前后顺序不乱：严重的排在前，警告的排在后。最后 `collect` 把它们收进一个新的 `Vec`，所以打印出来是一整串：`["ECC error", "Thermal shutdown", "Link degraded", "Fan slow"]`。

### `flat_map`：把嵌套的结果摊平

> **💡 生活比喻**
> 每个人手里都提着一小袋零件。`flat_map` 让大家把袋子打开，把里面的东西全倒到同一条传送带上，排成一行。flat 就是“压平、摊平”的意思。
>
> 对应到程序里：每个人是原来的一个元素；他手里那一小袋，是经过 `map` 变换后交出的一小串；倒出来排成一行，就是摊平一层。

```rust
fn main() {
    let lines = vec!["gpu:42:ok", "nic:99:fail", "cpu:7:ok"];

    // 从用冒号分隔的几行文字里，取出所有的数值
    let numbers: Vec<u32> = lines.iter()
        .flat_map(|line| line.split(':'))
        .filter_map(|token| token.parse::<u32>().ok())
        .collect();
    println!("{numbers:?}");  // 输出 [42, 99, 7]
}
```

`lines` 里是三行文字，每行都用冒号分成三段。程序最后打印 `[42, 99, 7]`，它分两步算出来：

- `flat_map(|line| line.split(':'))`：闭包先把每一行按冒号切开（`split`），一行变成一小串。`flat_map` 再把各人的“一小串”首尾接成一条，于是依次是 `"gpu"`、`"42"`、`"ok"`、`"nic"`、`"99"`、`"fail"`、`"cpu"`、`"7"`、`"ok"`。
- `filter_map(|token| token.parse::<u32>().ok())`：`token.parse::<u32>()` 试着把这一小段文字变成一个 `u32` 整数，中间的 `::<u32>` 是在告诉 `parse`“我要变成 `u32`”。变得成，`.ok()` 就给你 `Some(数字)`；变不成（比如 `"gpu"`），就给你 `None`。`filter_map` 是 `filter` 和 `map` 的合体：闭包交出 `Some(新值)`，就留下这个新值；交出 `None`，就丢掉这个元素。所以最后只剩下 42、99、7。

### `windows` 和 `chunks`：滑动分组和固定大小分组

> **💡 生活比喻**
> `windows(3)` 像一个刚好能框住连续 3 天的取景框：今天框第 1 到第 3 天，明天只往后挪一天，框第 2 到第 4 天。框每次只挪一格，所以相邻的两框有重叠。
>
> `chunks(2)` 像把鸡蛋每 2 个装一盒：装满一盒再装下一盒，盒和盒之间不重叠；最后剩下的不够一盒，就单独算一小盒。
>
> 对应到程序里：取景框框住的 3 个数是一组“窗口”（window）；一盒鸡蛋是一组“块”（chunk）。

```rust
fn main() {
    let temps = [65, 68, 72, 71, 75, 80, 78, 76];

    // windows(3)：每 3 个一组，组与组之间有重叠（就像在算“滑动平均”）
    // 用 C 写：for (int i = 0; i <= len-3; i++) avg(arr[i], arr[i+1], arr[i+2]);
    let moving_avg: Vec<f64> = temps.windows(3)
        .map(|w| w.iter().sum::<i32>() as f64 / 3.0)
        .collect();
    println!("Moving avg: {moving_avg:.1?}");

    // chunks(2)：每 2 个一组，组与组之间不重叠
    // 用 C 写：for (int i = 0; i < len; i += 2) process(arr[i], arr[i+1]);
    for pair in temps.chunks(2) {
        println!("Chunk: {pair:?}");
    }

    // chunks_exact(2)：和它一样，但如果最后有凑不满一组的剩余元素，就会 panic
    // 另外：.remainder() 给出剩下的元素
}
```

`temps` 里有 8 个温度。`windows(3)` 每次给出连续的 3 个数，下一组只往后挪 1 个数，所以一共给出 6 组（8 - 3 + 1）。`.map(|w| w.iter().sum::<i32>() as f64 / 3.0)` 把每一组的 3 个数加起来，再除以 3.0，这就是注释里说的滑动平均（sliding average），也就是常说的“移动平均”。其中 `sum::<i32>()` 是在告诉 `sum`“把它们加成一个 `i32`”，`as f64` 把整数换成小数类型 `f64`，好让它能和 `3.0` 相除。打印结果是 `Moving avg: [68.3, 70.3, 72.7, 75.3, 77.7, 78.0]`，小数点后只留 1 位（格式里的 `:.1` 就是这个意思）。

`chunks(2)` 每 2 个一组，组与组之间不重叠，所以 `for` 循环打印四行：`Chunk: [65, 68]`、`Chunk: [72, 71]`、`Chunk: [75, 80]`、`Chunk: [78, 76]`。这次 8 个数正好装成 4 组；要是总数是奇数，`chunks` 的最后一组会短一些，只有 1 个。

对照 C 的写法：`windows` 和 `chunks` 替你算好了下标，不用自己写 `i <= len-3` 这样的边界条件。

> **📖 名词解释**
> - **panic**：程序出错后直接停下来，并打印一条错误信息。
> - **剩下的元素（remainder）**：按固定大小分组以后，最后凑不满一组的那些元素。

### `fold` 和 `scan`：累积

> **💡 生活比喻**
> 累积器像一只存钱罐。`fold` 是一路往罐里投钱，最后只打开一次，告诉你一共存了多少。`scan` 像记账：每投一笔，都报一次“到现在一共有多少”。
>
> 对应到程序里：存钱罐是累积器；投进去的每一笔是一个元素；最后打开罐子看到的总数，是 `fold` 交出的结果；“到现在一共有多少”的那一串数，是 `scan` 交出来的中间结果。

```rust
fn main() {
    let values = [10, 20, 30, 40, 50];

    // fold：只得到一个最终结果（就像 C 里的累积器循环）
    let sum = values.iter().fold(0, |acc, &x| acc + x);
    println!("Sum: {sum}");  // 输出 150

    // 用 fold 拼出一个字符串
    let csv = values.iter()
        .fold(String::new(), |acc, x| {
            if acc.is_empty() { format!("{x}") }
            else { format!("{acc},{x}") }
        });
    println!("CSV: {csv}");  // 输出 "10,20,30,40,50"

    // scan：和 fold 类似，但会把中间结果也交出来
    let running_sum: Vec<i32> = values.iter()
        .scan(0, |state, &x| {
            *state += x;
            Some(*state)
        })
        .collect();
    println!("Running sum: {running_sum:?}");  // 输出 [10, 30, 60, 100, 150]
}
```

`values` 是 5 个数。程序依次打印 `Sum: 150`、`CSV: 10,20,30,40,50` 和 `Running sum: [10, 30, 60, 100, 150]`。三段代码用的是同一个套路：

- `fold(0, |acc, &x| acc + x)`：`0` 是起始值，也就是一开始罐里的钱。闭包每一轮收到两样东西：`acc` 是累积器（到目前为止的结果），`x` 是这一轮的元素（`&x` 同样是先剥掉一层借用）。它交出的 `acc + x` 成为新的累积值，传给下一轮。传送带走完，`fold` 交出最后的 `acc`，也就是 150。
- 第二个 `fold` 用 `String::new()`（一个空字符串）当起点，闭包每一轮把新的数接上去。`acc.is_empty()` 判断累积器是不是还空着：空着，说明是第一个数，直接写 `format!("{x}")`；不空，就写成 `format!("{acc},{x}")`，中间加一个逗号。拼出来的是 `"10,20,30,40,50"`。CSV 是“用逗号隔开的值”（comma-separated values）的意思。
- `scan(0, |state, &x| { *state += x; Some(*state) })`：`state` 是一个可以直接修改的累积器，`*state += x` 把当前元素加进去；`Some(*state)` 是在说“这一步交出的结果就是它”。于是传送带上依次流过 10、30、60、100、150，`collect` 把它们收成一个 `Vec<i32>`。要是闭包交出的是 `None`，`scan` 就到此为止，不再往下走。

### 练习：传感器数据流水线

给你一批原始的传感器读数（每行一条，格式是 `"sensor_name:value:unit"`，也就是“传感器名字:数值:单位”），请写一条迭代器流水线，做到下面四件事：

1. 把每一行解析成 `(name, f64, unit)`，也就是“名字、一个 `f64` 小数、单位”这样的一组。
2. 过滤掉低于阈值的读数。
3. 用 `fold` 按传感器的名字分组，收进一个 `HashMap`。
4. 打印每个传感器的平均读数。

> **📖 名词解释**
> - **流水线（pipeline）**：把几步处理串起来，上一步交出来的东西直接喂给下一步。在 Rust 里，它就是一条迭代器链。
> - **解析（parse）**：把一段文字按格式拆开，变成程序能直接用的东西，比如把 `"72.5"` 变成小数 `72.5`。
> - **阈值（threshold）**：一条门槛线。低于它的读数不要。
> - **`HashMap`**：一本“按名字查东西”的登记簿。给它一个键（key），它给你对应的值（value）。

下面的起始代码已经给出了原始数据和阈值，`TODO` 那一行就是你要补上的四步。

```rust
// 起始代码（已经帮你开了个头）
fn main() {
    let raw_data = vec![
        "gpu_temp:72.5:C",
        "cpu_temp:65.0:C",
        "gpu_temp:74.2:C",
        "fan_rpm:1200.0:RPM",
        "cpu_temp:63.8:C",
        "gpu_temp:80.1:C",
        "fan_rpm:1150.0:RPM",
    ];
    let threshold = 70.0;
    // TODO（待办）：解析每一行，过滤出 >= threshold 的值，按名字分组，算出平均值
}
```

<details><summary>参考答案（点击展开）</summary>

```rust
use std::collections::HashMap;

fn main() {
    let raw_data = vec![
        "gpu_temp:72.5:C",
        "cpu_temp:65.0:C",
        "gpu_temp:74.2:C",
        "fan_rpm:1200.0:RPM",
        "cpu_temp:63.8:C",
        "gpu_temp:80.1:C",
        "fan_rpm:1150.0:RPM",
    ];
    let threshold = 70.0;

    // 解析 → 过滤 → 分组 → 求平均
    let grouped = raw_data.iter()
        .filter_map(|line| {
            let parts: Vec<&str> = line.splitn(3, ':').collect();
            if parts.len() == 3 {
                let value: f64 = parts[1].parse().ok()?;
                Some((parts[0], value, parts[2]))
            } else {
                None
            }
        })
        .filter(|(_, value, _)| *value >= threshold)
        .fold(HashMap::<&str, Vec<f64>>::new(), |mut acc, (name, value, _)| {
            acc.entry(name).or_default().push(value);
            acc
        });

    for (name, values) in &grouped {
        let avg = values.iter().sum::<f64>() / values.len() as f64;
        println!("{name}: avg={avg:.1} ({} readings)", values.len());
    }
}
// 输出（顺序可能不同）：
// gpu_temp: avg=75.6 (3 readings)
// fan_rpm: avg=1175.0 (2 readings)
```

</details>

答案正好分四步，对应题目的四个要求：

- **解析**：`filter_map` 里的闭包先用 `line.splitn(3, ':')` 把每一行最多切成 3 段。切出来正好 3 段，就用 `parts[1].parse()` 把中间那段变成 `f64`，交出 `Some((parts[0], value, parts[2]))`，也就是“名字、数值、单位”三样；切不出 3 段，或者数变不出来，就交出 `None`，这一行被丢掉。`parts[1].parse().ok()?` 末尾的 `?` 用在闭包里，意思是“这里要是得到了 `None`，就提前交出 `None`”。
- **过滤**：`.filter(|(_, value, _)| *value >= threshold)` 只留下数值大于等于阈值的读数。`(_, value, _)` 里的两个下划线表示“这两个位置的东西我用不着”。
- **分组**：`fold` 的起始值是一个空的 `HashMap`：键是传感器名字，值是一个 `Vec<f64>`，用来装这个传感器的所有读数。`acc.entry(name).or_default().push(value)` 读作：在登记簿里找到 `name` 这一栏，没有就新建一个空 `Vec`，再把 `value` 加进去。闭包参数里的 `mut acc` 表示累积器可以被修改，改完还要把 `acc` 交回去。
- **求平均**：对每个名字，把 `Vec` 里的读数加起来，除以读数的个数，再打印出来。

注释里的输出没有 `cpu_temp`，因为它的两次读数（65.0 和 63.8）都低于阈值 70.0，在过滤那一步就被去掉了。`HashMap` 不保证顺序，所以两行谁先谁后可能不同，注释也提醒了“顺序可能不同”。

# Rust 迭代器

下面这几条说的是：怎样给你自己定义的类型写一个迭代器。

- 一张叫 ```Iterator``` 的 trait（能力清单），用来给你自己定义的类型实现迭代（文档：https://doc.rust-lang.org/std/iter/trait.IntoIterator.html）
    - 在例子里，我们会给斐波那契数列写一个迭代器。这个数列从 1、1、2……开始，后面的每个数都是前两个数的和
    - 在 ```Iterator``` 里，```associated type```（关联类型，例子里写的是 ```type Item = u32;```）规定了我们的迭代器交出来的值是什么类型（这里是 ```u32```）
    - 方法 ```next()``` 里写的就是实现这个迭代器的逻辑。在这个例子里，所有状态信息都在 ```Fibonacci``` 这个结构体里
    - 我们本来还可以实现另一个叫 ```IntoIterator``` 的 trait，用它的 ```into_iter()``` 方法来做更专门的迭代器
    - Rust Playground（Rust 在线演练场）的链接：https://play.rust-lang.org/?version=stable&mode=debug&edition=2021&gist=ab367dc2611e1b5a0bf98f1185b38f3f

> **📖 名词解释**
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。一个类型把清单上的事都做到了，就叫“实现了这个 trait”。```Iterator``` 就是“能当迭代器用”的那张清单。
> - **你自己定义的类型**：不是 Rust 自带的，而是你用 `struct` 或 `enum` 自己造出来的类型。
> - **斐波那契数列（Fibonacci sequence）**：1、1、2、3、5、8……从第三个数起，每个数都是前两个数的和。
> - **关联类型（associated type）**：清单上留的一个空，谁来照着做，谁就把它填上。`type Item = u32;` 填的是“这个迭代器交出来的值是 `u32` 类型”。
> - **`next()`**：迭代器“往前走一步”的方法。调用一次，交出下一个元素；没有了，就交出 `None`。
> - **状态（state）**：程序走到某一步时需要记住的东西。
> - **`IntoIterator` 和 `into_iter()`**：另一张能力清单和它规定的方法，说的是怎样把一个类型变成一条迭代器（传送带）。`for x in 集合` 这种写法，背后就是在调用 `into_iter()`。
