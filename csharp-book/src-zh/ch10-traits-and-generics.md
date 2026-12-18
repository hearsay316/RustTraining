## trait：Rust 的“接口” {#traits---rusts-interfaces}

> **你将学到什么：** trait 和 C# 接口比起来怎么样；默认方法的实现；trait 对象（`dyn Trait`）和泛型约束（`impl Trait`）比起来怎么样；派生 trait；标准库里常用的 trait；关联类型；还有怎样用 trait 做运算符重载。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。一个类型把清单上的事都做到了，就叫“实现了这个 trait”。用它的时候，不用管它到底是什么类型，只看它会不会做清单上的事。
> - **接口（interface）**：C# 里规定“会做哪些事”的一张清单，和 Rust 的 trait 很像。
> - **默认方法（default method）**：清单上不光列了“要做这件事”，还直接给了做法。实现清单的类型自己不写，就用清单上给的那份。
> - **trait 对象（trait object）**：写成 `dyn Trait`，意思是“任何一个实现了这个 trait 的类型”，不写明具体是哪一种。
> - **泛型（generic）**：带“空格”的代码模板，用的时候把具体类型填进去。
> - **泛型约束（generic constraint）**：对“填进空格的类型”提的要求，也就是“填进来的类型，必须会做清单上的这些事”。在 Rust 里，它也叫 trait 约束（trait bound）。
> - **`impl Trait`**：写在类型的位置，读作“某个实现了这个 trait 的类型”。写在参数的位置时，它就是泛型约束的简写（本章后面细讲）。
> - **派生（derive）**：在类型上方写一行 `#[derive(...)]`，让编译器自动替你实现括号里列出的 trait。
> - **标准库（standard library）**：Rust 自带的一箱工具，有现成的类型和函数，不用另外下载就能用。
> - **关联类型（associated type）**：清单上留的一个空，谁来照着实现，谁就把它填上（本章后面细讲）。
> - **运算符重载（operator overloading）**：给 `+`、`==` 这类运算符配上“遇到你自己定义的类型时该怎么做”。在 Rust 里，这件事也要靠 trait（本章后面细讲）。

trait 是 Rust 用来定义“共同行为”的办法，和 C# 的接口很像，但功能更强。“共同行为”就是好几种类型都会做的事：狗会叫，猫也会叫，“会叫”就是它们共同的行为。

### C# 的接口：先看熟悉的那一边

先打个比方。

> **💡 生活比喻**
> 把接口想成一张贴在墙上的《岗位职责单》，上面写着：干这个岗位要会做哪几件事。至于是谁来干，职责单不管；只要这几件事都会做，就能顶上这个岗位。
>
> C# 的 `IAnimal`（“动物”）就是这样一张职责单，上面写着三件事：报上自己的名字、叫一声、说一句自我介绍。`Dog`（狗）来顶“动物”这个岗位，就得把这三件事都做出来。
>
> 对应到程序里：职责单是接口 `IAnimal`；上面的三行，是一个属性 `Name`（报上名字）和两个方法（method）`MakeSound()`、`Describe()`；顶上岗位的是 `Dog` 这个类（class），它后面写着 `: IAnimal`，意思是“我实现了 `IAnimal`”。

```csharp
// C# 接口的定义
public interface IAnimal
{
    string Name { get; }
    void MakeSound();
    
    // 默认实现（C# 8 及以后的版本才有）
    string Describe()
    {
        return $"{Name} makes a sound";
    }
}

// C# 里实现这个接口
public class Dog : IAnimal
{
    public string Name { get; }
    
    public Dog(string name)
    {
        Name = name;
    }
    
    public void MakeSound()
    {
        Console.WriteLine("Woof!");
    }
    
    // 也可以不照用默认实现，改写成自己的做法
    public string Describe()
    {
        return $"{Name} is a loyal dog";
    }
}

// 泛型约束
public void ProcessAnimal<T>(T animal) where T : IAnimal
{
    animal.MakeSound();
    Console.WriteLine(animal.Describe());
}
```

这段 C# 代码做的事，用职责单的话来说是这样的。

`IAnimal` 这张职责单上，`Describe()` 这一行不光写了“要做这件事”，还直接写了做法。这叫默认实现，是 C# 8 及以后的版本才有的写法。接着，`Dog` 类顶上岗位：名字存下来；叫一声，是打印 `Woof!`；`Describe()` 它没有照用职责单上给的默认做法，而是自己重写了一份，说自己是“一条忠诚的狗”。最后的 `ProcessAnimal<T>` 是一个泛型方法，`where T : IAnimal` 是对空格 `T` 提的要求：填进来的类型必须实现了 `IAnimal`。有了这条要求，方法里只管调用 `MakeSound()` 和 `Describe()`，不用操心传进来的到底是什么。

### Rust 的 trait：怎样定义、怎样实现

接着上面的比方，看 Rust 这边。

> **💡 生活比喻**
> Rust 的 trait 也是一张职责单，这张叫 `Animal`。狗和猫是来顶岗位的，各自交一份“这几件事我是怎样做的”。
>
> 职责单上，“自我介绍”这一项的旁边还印着一份标准做法。狗觉得标准说法不够贴切，自己另写了一份；猫没有另写，就照着印好的那份做。清单上还有一件更省事的事：一个标准做法可以直接借用同一张清单上的别的做法。比如“打招呼”这一项：先照“报名字”那一项报上名字，再照“叫一声”那一项叫一声，就做完了。
>
> 对应到程序里：职责单是 `trait Animal { ... }`；狗交上来的那份是 `impl Animal for Dog { ... }`；印在职责单上的标准做法是默认方法，比如 `describe()`；借用同一张清单上别的做法的，是 `introduce()`，它调用了 `name()` 和 `make_sound()`。

```rust
// trait 的定义
trait Animal {
    fn name(&self) -> &str;
    fn make_sound(&self);
    
    // 默认实现
    fn describe(&self) -> String {
        format!("{} makes a sound", self.name())
    }
    
    // 默认实现，里面用到了这张清单上的其他方法
    fn introduce(&self) {
        println!("Hi, I'm {}", self.name());
        self.make_sound();
    }
}

// 结构体的定义
#[derive(Debug)]
struct Dog {
    name: String,
    breed: String,
}

impl Dog {
    fn new(name: String, breed: String) -> Dog {
        Dog { name, breed }
    }
}

// 给 Dog 实现 Animal 这张清单
impl Animal for Dog {
    fn name(&self) -> &str {
        &self.name
    }
    
    fn make_sound(&self) {
        println!("Woof!");
    }
    
    // 覆盖默认实现：不用清单上给的做法，用自己的
    fn describe(&self) -> String {
        format!("{} is a loyal {} dog", self.name, self.breed)
    }
}

// 换一个类型再实现一次
#[derive(Debug)]
struct Cat {
    name: String,
    indoor: bool,
}

impl Animal for Cat {
    fn name(&self) -> &str {
        &self.name
    }
    
    fn make_sound(&self) {
        println!("Meow!");
    }
    
    // describe() 不自己写，照用默认实现
}

// 带 trait 约束的泛型函数
fn process_animal<T: Animal>(animal: &T) {
    animal.make_sound();
    println!("{}", animal.describe());
    animal.introduce();
}

// 同时提了好几个 trait 约束
fn process_animal_debug<T: Animal + std::fmt::Debug>(animal: &T) {
    println!("Debug: {:?}", animal);
    process_animal(animal);
}

fn main() {
    let dog = Dog::new("Buddy".to_string(), "Golden Retriever".to_string());
    let cat = Cat { name: "Whiskers".to_string(), indoor: true };
    
    process_animal(&dog);
    process_animal(&cat);
    
    process_animal_debug(&dog);
}
```

运行 `main`，会依次打印出这些内容：

1. 处理狗 `Buddy`：`Woof!`（汪！）；`Buddy is a loyal Golden Retriever dog`（“Buddy 是一条忠诚的金毛狗”，用的是狗自己写的 `describe()`）；`Hi, I'm Buddy`，再一声 `Woof!`（这是默认方法 `introduce()` 打印的两行）。
2. 处理猫 `Whiskers`：`Meow!`（喵！）；`Whiskers makes a sound`（“Whiskers 会叫一声”——猫没有写 `describe()`，用的是默认实现）；`Hi, I'm Whiskers`，再一声 `Meow!`。
3. 最后再处理一次狗：先打印 `Debug: Dog { name: "Buddy", breed: "Golden Retriever" }`，再把第 1 步的那几句打印一遍。

再来看两个泛型函数。`process_animal<T: Animal>` 里，`T: Animal` 是 trait 约束，读作“填进 `T` 这个空格的类型，必须实现了 `Animal`”。有了这条要求，函数里才能对 `animal` 调用清单上的方法。`process_animal_debug` 一次提了两个要求，中间用 `+` 连接：既要实现 `Animal`，又要实现 `std::fmt::Debug`。为什么要加第二个？因为函数里要用 `{:?}` 这种调试格式打印它，而这得先会做 `Debug` 清单上的事。

> **📖 名词解释**
> - **方法（method）**：写在 trait 里或者类型里的函数，比如 `name()`、`make_sound()`。
> - **`trait Animal { ... }`**：定义一张能力清单。像 `fn name(&self) -> &str;` 这样只写“有这件事”、不写做法、结尾带分号的，是实现清单的类型必须自己写的；像 `describe()` 这样后面带花括号的，是默认方法。
> - **`impl Animal for Dog { ... }`**：读作“给 `Dog` 实现 `Animal` 这张清单”。花括号里写的，是狗怎样完成清单上的每一件事。
> - **`impl Dog { ... }`**：这个写法和 trait 无关，只是给 `Dog` 添加它自己的方法。代码里的 `new` 就是这样来的：`Dog::new(...)` 造出一只狗。
> - **覆盖（override）**：清单上给了默认做法，实现清单的类型又自己写了一份。调用的时候，用的是它自己写的那份。
> - **`&self`**：只读地借用自己：方法只看、不改，也不把这只动物拿走。
> - **`format!`**：按给定的样子把几个值拼成一段文字，但不打印出来。
> - **`std::fmt::Debug`**：标准库里的一张清单，只有一件事：“用调试格式打印出来”。`println!("{:?}", ...)` 打印时用的就是它。

### trait 对象和动态分发

前面的 `process_animal<T>` 是泛型函数：空格 `T` 到底填哪一种类型，编译器在编译的时候一清二楚。可是有时候，你想把狗和猫放进同一个列表，一起处理。这时列表里既有狗又有猫，“空格填谁”就没法只填一个答案。Rust 的办法是用 trait 对象（`dyn Animal`）。

先打个比方。

> **💡 生活比喻**
> 打电话有两种接法。
>
> 一种是**专线**：装机的时候，线就直接接到了某一个人那里。你一拨，接电话的一定是他，不用问。泛型函数就是这一种：具体是哪种类型，早在编译的时候就定下来了。
>
> 另一种是**总机转接**：你只拨“动物热线”这个号码，接线员看此刻在岗的是谁，就把电话转给谁。狗在岗就转给狗，猫在岗就转给猫。你从头到尾不用知道、也不用关心在岗的具体是谁。
>
> 对应到程序里：专线是泛型函数 `process_animal<T: Animal>`；“动物热线”是 trait 对象 `dyn Animal`；接线员“看在岗的是谁再转接”，就是动态分发——程序跑到那一步，才去看手里拿到的到底是狗还是猫，再调用它各自的 `make_sound()`。

```csharp
// C# 的动态多态
public void ProcessAnimals(List<IAnimal> animals)
{
    foreach (var animal in animals)
    {
        animal.MakeSound(); // 动态分发
        Console.WriteLine(animal.Describe());
    }
}

// 用法
var animals = new List<IAnimal>
{
    new Dog("Buddy"),
    new Cat("Whiskers"),
    new Dog("Rex")
};

ProcessAnimals(animals);
```

C# 这边的写法你很熟悉。`animals` 是一个 `List<IAnimal>`，狗和猫都能放进去。`ProcessAnimals` 用 `foreach` 一格一格地取，每取到一个，就调用它的 `MakeSound()`，再打印它的 `Describe()`。行尾注释写的“动态分发”，指的就是这一步调用：调用的是 `animal` 当时实际指向的那个对象自己的做法——拿到的 `Buddy`，就打印 `Woof!`。Rust 这边用 trait 对象来做同一件事。

```rust
// 在 Rust 里，用 trait 对象来做动态分发
fn process_animals(animals: &[Box<dyn Animal>]) {
    for animal in animals {
        animal.make_sound(); // 动态分发
        println!("{}", animal.describe());
    }
}

// 另一种写法：改用引用
fn process_animal_refs(animals: &[&dyn Animal]) {
    for animal in animals {
        animal.make_sound();
        println!("{}", animal.describe());
    }
}

fn main() {
    // 用 Box<dyn Trait> 的写法
    let animals: Vec<Box<dyn Animal>> = vec![
        Box::new(Dog::new("Buddy".to_string(), "Golden Retriever".to_string())),
        Box::new(Cat { name: "Whiskers".to_string(), indoor: true }),
        Box::new(Dog::new("Rex".to_string(), "German Shepherd".to_string())),
    ];
    
    process_animals(&animals);
    
    // 用引用的写法
    let dog = Dog::new("Buddy".to_string(), "Golden Retriever".to_string());
    let cat = Cat { name: "Whiskers".to_string(), indoor: true };
    
    let animal_refs: Vec<&dyn Animal> = vec![&dog, &cat];
    process_animal_refs(&animal_refs);
}
```

`dyn Animal` 是一个类型，读作“某种会做 `Animal` 清单上的事的东西”，不写明具体是谁。`Box` 是一个收纳盒（智能指针），`Box<dyn Animal>` 就是“一个盒子，里面装着某种会当动物的东西”。盒子的大小是固定的，装狗装猫都一样，所以狗和猫能放进同一个 `Vec`。`process_animals` 接收的 `&[Box<dyn Animal>]`，是“这样一排盒子”的只读借用。循环每拿出一盒，就调用它的 `make_sound()`：装的是狗就打印 `Woof!`，装的是猫就打印 `Meow!`。行尾注释里的“动态分发”说的就是这一步。

第一次调用，`process_animals(&animals)` 按顺序打印：`Woof!`、`Buddy is a loyal Golden Retriever dog`、`Meow!`、`Whiskers makes a sound`、`Woof!`、`Rex is a loyal German Shepherd dog`（最后两行是狗 `Rex` 的）。`main` 的后半段换了一种写法：不把动物装进盒子，只用引用指着它们——`Vec<&dyn Animal>`，再交给 `process_animal_refs`。这一次只有 `Buddy` 和 `Whiskers`，所以只打印上面的前四行。

> **📖 名词解释**
> - **动态分发（dynamic dispatch）**：调用方法的那一步，要等程序**跑起来**才去看“它到底是哪一种类型”，再决定执行谁的做法。上面的“总机转接”就是它。
> - **静态分发（static dispatch）**：和它相反，在**编译的时候**就已经定好了调用谁的做法，好比“专线”。泛型函数走的就是这条路（本章后面细讲）。
> - **动态多态 / 运行时多态（dynamic / runtime polymorphism）**：多态是说同一段代码能对付好几种不同的类型。这里是“动态”的：拿到的到底是狗还是猫，要等程序运行时才知道。
> - **`Box<dyn Trait>`**：装着 trait 对象的收纳盒，里面的东西放在**堆**（heap）上。堆是仓库，空间大，但要登记、找起来慢一点。
> - **引用（reference）**：指向某个东西的“指路条”。`&dog` 是“指着 `dog` 的指路条”，`&dyn Animal` 是“指着某种会当动物的东西的指路条”。
> - **`&[...]`**：一排东西的只读借用，也就是“借来挨个看一遍，不拿走”。

### 派生 trait：让编译器替你写

有些 trait 几乎每个类型都用得上，写法又千篇一律。比如“用调试格式打印”，无非是把字段名和值一个一个列出来。这种事可以让编译器代劳，这就叫派生（derive）。

先打个比方。

> **💡 生活比喻**
> 填申请表的时候，有些栏目人人都填得一模一样，比如姓名、日期。于是表格上干脆印了一行勾选项：“以下栏目请按标准格式替我填好”。你只要打一个勾，写清楚要哪几栏，办事员就替你把这几栏填好。
>
> `#[derive(...)]` 就是那个勾：写在结构体上方，括号里列出要哪几张能力清单。办事员是编译器，它替你把这几张清单一份一份实现好。
>
> 对应到程序里：勾选项是 `#[derive(Debug, Clone, PartialEq, Eq, Hash)]`；要填的栏，是括号里列出的那几个 trait；办事员填出来的内容，就是下面代码里那几段 `impl`。

```rust
// 自动派生常用的 trait（让编译器替你实现）
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Person {
    name: String,
    age: u32,
}

// 编译器替你生成出来的代码是这样的（简化过的）：
impl std::fmt::Debug for Person {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Person")
            .field("name", &self.name)
            .field("age", &self.age)
            .finish()
    }
}

impl Clone for Person {
    fn clone(&self) -> Self {
        Person {
            name: self.name.clone(),
            age: self.age,
        }
    }
}

impl PartialEq for Person {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name && self.age == other.age
    }
}

// 用法
fn main() {
    let person1 = Person {
        name: "Alice".to_string(),
        age: 30,
    };
    
    let person2 = person1.clone(); // 用的是 Clone trait
    
    println!("{:?}", person1); // 用的是 Debug trait
    println!("Equal: {}", person1 == person2); // 用的是 PartialEq trait
}
```

`#[derive(Debug, Clone, PartialEq, Eq, Hash)]` 的意思是：请编译器自动给 `Person` 实现括号里列出的这五个 trait。中间三段 `impl` 是编译器替你写出来的代码的样子（简化过的）：`Debug` 的 `fmt` 方法把字段名和值一个一个列出来；`Clone` 的 `clone` 方法照着原样造一个新的 `Person`；`PartialEq` 的 `eq` 方法挨个比较两边的字段，全部相等才算相等。括号里还有 `Eq` 和 `Hash`，它们的实现这里没有写出来。

`main` 里，`person1.clone()` 用的是 `Clone` 这张清单；`println!("{:?}", person1)` 用的是 `Debug`，打印出 `Person { name: "Alice", age: 30 }`；`person1 == person2` 用的是 `PartialEq`，两个值的名字和年龄都一样，所以打印 `Equal: true`。

> **📖 名词解释**
> - **`Debug`**：能用调试格式打印出来，就是 `println!("{:?}", ...)` 里的 `{:?}`。打印出来像 `Person { name: "Alice", age: 30 }`，字段名和值全列出来，是给写程序的人检查数据用的。
> - **`Clone`**：能复制出一份一模一样的新值，原来的还在，方法叫 `clone()`。
> - **`PartialEq`**：能用 `==` 比较两个值等不等，方法叫 `eq()`。它给出的是一个 `bool`：相等是 `true`，不等是 `false`。
> - **`Eq`**：在 `PartialEq` 之上再加一条保证：每个值都和自己相等，“相等”这件事完全靠得住。
> - **`Hash`**：能算出一个哈希值（hash），也就是一串像“指纹”一样的数字。有了它，这个类型的值才能当 `HashMap` 的键。
> - **`Self`**：在 `impl` 里写 `Self`，指的就是“正在实现这张清单的那个类型”，这里是 `Person`。
> - **`fmt` 方法**：实现 `Debug` 或 `Display` 时要写的那个函数。参数 `f` 是一个 `Formatter`，可以把它想成交到你手里的稿纸，文字都往它上面写。
> - **`f.debug_struct("Person").field(...).finish()`**：往稿纸上写调试格式的三步：先写一个标题 `Person`，再往里添一栏又一栏的“字段名，值”，最后收尾。

### 标准库里常用的 trait {#common-standard-library-traits}

标准库里备着一摞现成的清单，名字全 Rust 通用。你的类型照着哪张清单实现，别的地方不用额外说明，就知道能拿它做什么。

先打个比方。

> **💡 生活比喻**
> 这些清单像统一规格的插头。所有的插座都按同一个标准做，所以一件电器只要装上标准插头，插进哪个插座都能通电。
>
> `Display` 就是一种标准插头。你给 `Person` 实现了 `Display`，`println!("{}", ...)` 这个“插座”就认得它，知道该怎样把它打印出来。`From` 是另一种插头：实现了它，`.into()` 这个“插座”就认得。
>
> 对应到程序里：标准插头是标准库里的 trait；插座是标准库里现成就有的用法，比如 `println!`、`.into()` 和 `for` 循环；给电器装插头，就是给自己定义的类型实现这些 trait。

```rust
use std::collections::HashMap;

// Display trait：管“给人看”的输出格式
impl std::fmt::Display for Person {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} (age {})", self.name, self.age)
    }
}

// From trait：管类型转换
impl From<(String, u32)> for Person {
    fn from((name, age): (String, u32)) -> Self {
        Person { name, age }
    }
}

// 只要实现了 From，Into 就自动有了
fn create_person() {
    let person: Person = ("Alice".to_string(), 30).into();
    println!("{}", person);
}

// 实现 Iterator trait
struct PersonIterator {
    people: Vec<Person>,
    index: usize,
}

impl Iterator for PersonIterator {
    type Item = Person;
    
    fn next(&mut self) -> Option<Self::Item> {
        if self.index < self.people.len() {
            let person = self.people[self.index].clone();
            self.index += 1;
            Some(person)
        } else {
            None
        }
    }
}

impl Person {
    fn iterator(people: Vec<Person>) -> PersonIterator {
        PersonIterator { people, index: 0 }
    }
}

fn main() {
    let people = vec![
        Person::from(("Alice".to_string(), 30)),
        Person::from(("Bob".to_string(), 25)),
        Person::from(("Charlie".to_string(), 35)),
    ];
    
    // 用我们自己写的迭代器
    for person in Person::iterator(people.clone()) {
        println!("{}", person); // 用的是 Display trait
    }
}
```

这段代码接着用上一节的 `Person`，给它实现了标准库里的两张清单（`Display` 和 `From`，顺带有了 `Into`），还动手实现了一个迭代器 `PersonIterator`。

- **`Display`**：规定“怎样打印给人看”。实现以后，`println!("{}", person)` 打印的是 `Alice (age 30)` 这样的样子，不再是 `Debug` 那种带字段名的样子。
- **`From`**：规定“怎样从另一种类型变过来”。`From<(String, u32)>` 的意思是：能从“一对值（一段文字 `String`，一个 `u32` 整数）”变成一个 `Person`。所以 `Person::from(("Alice".to_string(), 30))` 能造出一个人。
- **`Into`**：不用自己实现。只要实现了 `From`，对应的 `Into` 就自动有了。所以 `create_person` 里可以直接写 `("Alice".to_string(), 30).into()`，得到一个 `Person`。（`main` 并没有调用这个函数，它只是用来说明这种写法。）
- **`Iterator`**：迭代器（iterator）的清单。迭代器是一条传送带，每次吐出一个元素，直到没有为止。`PersonIterator` 这条传送带记着两件事：`people` 是等着吐出去的人，`index` 记着吐到第几个了。

`main` 里先把三个人变成 `Person`，放进 `people`；再用 `Person::iterator(people.clone())` 造出一条传送带，交给 `for` 循环。循环每转一圈，传送带吐出一个人，用 `Display` 的格式打印一行：依次是 `Alice (age 30)`、`Bob (age 25)`、`Charlie (age 35)`。

> **📖 名词解释**
> - **`std::fmt`**：标准库里管“格式化”的模块（module），也就是把各种值变成文字的那一组工具。`Display`、`Debug`、`Formatter` 和 `write!` 都在这里面。
> - **`write!`**：往 `Formatter` 这张“稿纸”上按给定的样子写字。比如 `"{} (age {})"`，就是先写名字，再写括号里的年龄。
> - **`Iterator` 和 `next()`**：`Iterator` 清单上要紧的是 `next()`，读作“吐出下一个”。有东西可吐，就给出 `Some(元素)`；吐完了，就给出 `None`。
> - **关联类型（associated type）**：清单上留的一个空，谁来照着实现，谁就把它填上。`Iterator` 清单上留的空是 `Item`，意思是“这条传送带吐出来的东西是什么类型”。`type Item = Person;` 就是把它填上：吐出来的是 `Person`。`Option<Self::Item>` 读作“要么有一个 `Person`，要么什么都没有”。
> - **`&mut self`**：可写借用，方法可以改里面的内容。`next()` 每吐出一个，就要把 `index` 加 1，所以必须能改。
> - **`use std::collections::HashMap;`**：把 `HashMap` 拿进来备用。`HashMap` 是拿“键”查“值”的表（第 5 章讲过）。这一行只是把它拿进来，后面的代码并没有用到它。

***

<details>
<summary><strong>🏋️ 练习：用 trait 做一个画图系统</strong>（点击展开）</summary>

**挑战**：实现一个 `Drawable`（“画得出来”）的 trait，上面有一个 `area()` 方法（算面积）和一个默认方法 `draw()`（画出来）。再创建 `Circle`（圆）和 `Rect`（长方形）两个结构体。然后写一个函数，它接收 `&[Box<dyn Drawable>]`，并打印出所有图形的总面积。

先自己动手写一写，再展开看答案。

<details>
<summary>🔑 参考答案</summary>

```rust
use std::f64::consts::PI;

trait Drawable {
    fn area(&self) -> f64;

    fn draw(&self) {
        println!("Drawing shape with area {:.2}", self.area());
    }
}

struct Circle { radius: f64 }
struct Rect   { w: f64, h: f64 }

impl Drawable for Circle {
    fn area(&self) -> f64 { PI * self.radius * self.radius }
}

impl Drawable for Rect {
    fn area(&self) -> f64 { self.w * self.h }
}

fn total_area(shapes: &[Box<dyn Drawable>]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

fn main() {
    let shapes: Vec<Box<dyn Drawable>> = vec![
        Box::new(Circle { radius: 5.0 }),
        Box::new(Rect { w: 4.0, h: 6.0 }),
        Box::new(Circle { radius: 2.0 }),
    ];
    for s in &shapes { s.draw(); }
    println!("Total area: {:.2}", total_area(&shapes));
}
```

答案的思路是这样的：

- **`Drawable` 清单**：`area()` 只写了“有这件事”，没给做法，所以圆和长方形都得自己写：圆是 π 乘半径的平方，长方形是宽乘高。`draw()` 是默认方法，直接印在清单上，圆和长方形一行都不用写，就能调用它。
- **`total_area`**：接收一排盒子 `&[Box<dyn Drawable>]`，对每个盒子调用它的 `area()`，再把所有面积加起来（`.sum()`）。
- **`main`**：两个圆和一个长方形，装进同一个 `Vec`。`for s in &shapes { s.draw(); }` 让每个图形各画一次；最后一行打印总面积。

运行程序，打印出来的是：

- `Drawing shape with area 78.54`（“画一个面积 78.54 的图形”：半径 5 的圆）
- `Drawing shape with area 24.00`（4 乘 6 的长方形）
- `Drawing shape with area 12.57`（半径 2 的圆）
- `Total area: 115.11`（“总面积：115.11”）

**关键要点**：
- `dyn Trait` 给你运行时的多态（就像 C# 的 `IDrawable`）
- `Box<dyn Trait>` 分配在堆上；要装“各种类型混在一起”的集合，就得用它
- 默认方法的工作方式，和 C# 8 及以后的默认接口方法一模一样

> **📖 名词解释**
> - **运行时多态（runtime polymorphism）**：程序跑起来以后，同一段代码能对付不同的类型。比如 `total_area` 不用知道盒子里是圆还是长方形，照样能算出总面积。C# 里，一个装着 `IDrawable` 的 `List` 也是这个意思。`IDrawable` 是假想中的一个 C# 接口名，意思是“画得出来”；C# 的接口名习惯用 `I` 开头，前面的 `IAnimal` 也是这样。
> - **混合集合（heterogeneous collections）**：一个集合里装着不同的类型，比如狗和猫放进同一个列表，圆和长方形放进同一个 `Vec`。
> - **`f64` 和 `PI`**：`f64` 是带小数点的数字（浮点数）；`PI` 是圆周率。`{:.2}` 的意思是“保留两位小数”。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数。`|s| s.area()` 读作“收到一个 `s`，交出 `s.area()`”。
> - **`.iter()`、`.map()`、`.sum()`**：`iter()` 把盒子一个一个放上传送带；`map` 对每个盒子做一件事，这里是算面积；`sum` 把传送带上的数全部加起来。

</details>
</details>

### 关联类型：trait 里自带的类型空位

先打个比方。

> **💡 生活比喻**
> 把 trait（能力清单）想成一张岗位申请表。表上除了写着“要做哪些事”，还可以留一个空：“你交上来的东西是什么”。谁来填这张表，谁就把这个空填上：负责报数的岗位填“我交的是数字”，负责发牌的岗位填“我交的是牌”。
>
> 这个空就是**关联类型**。对应到程序里：申请表是 trait；表上留的空是关联类型；来填表的是实现这个 trait 的类型；填空的那一笔，就是 `type Item = ...` 这一行。

C# 的接口（interface）没有关联类型，Rust 的 trait 有。`Iterator`（迭代器）就是靠它工作的：

```rust
// Iterator trait 带有一个关联类型 'Item'
trait Iterator {
    type Item;                         // 每个实现它的类型，自己决定 Item 是什么
    fn next(&mut self) -> Option<Self::Item>;
}

struct Counter { max: u32, current: u32 }

impl Iterator for Counter {
    type Item = u32;                   // 这个 Counter 吐出来的是 u32 值
    fn next(&mut self) -> Option<u32> {
        if self.current < self.max {
            self.current += 1;
            Some(self.current)
        } else {
            None
        }
    }
}
```

`Counter` 是一个计数器：`max` 是要数到的上限，`current` 是当前数到的数。它把空位填成了 `u32`。填好以后，`Self::Item` 就等于 `u32`，所以 `next()` 可以直接写成返回 `Option<u32>`。

在 C# 里，“吐出来的东西是什么类型”是用泛型参数来表示的，比如 `IEnumerator<T>` 尖括号里的 `T`。Rust 的关联类型不一样：每实现一次 `Iterator`，就定下**一个** `Item` 类型，它不是写在 trait 那一层的泛型参数。这样，写 trait 约束的时候更简单：Rust 这边写 `impl Iterator<Item = u32>`，C# 那边写 `IEnumerable<int>`。

> **📖 名词解释**
> - **关联类型（associated type）**：清单上留的一个“类型空位”。谁来照着这张清单做（也就是实现这个 trait），谁就把它填成一种具体的类型，比如 `type Item = u32;`。
> - **`Iterator`（迭代器）**：一条传送带，每次吐出一个元素，直到没有为止。空位 `Item` 说的是“吐出来的元素是什么类型”；`next()` 是“吐出下一个”的方法。
> - **`Option`、`Some`、`None`**：盒子里可能有，也可能没有。`Some(x)` 是“有，里面是 x”；`None` 是“没有了”。传送带吐完以后，`next()` 就给出 `None`。
> - **泛型参数（generic parameter）**：代码模板里留的空，尖括号里的大写字母就是它，比如 `IEnumerator<T>` 里的 `T`。用的时候把具体类型填进去。
> - **trait 约束（trait bound）**：对“填进来的类型”提的要求，比如“必须会做 `Iterator` 清单上的事”。`impl Iterator<Item = u32>` 读作“任何实现了 `Iterator`、并且 `Item` 是 `u32` 的类型”。

### 用 trait 做运算符重载

> **💡 生活比喻**
> 计算器上的按键只是个符号，真正干活的是按键背后的功能。你按“+”键，机器就去找叫“相加”的那个功能来做。Rust 里的 `+`、`==`、`<` 这些符号也一样，只是“按键”：每一个符号背后，都对应着 `std::ops` 里的一张能力清单（trait）。你的类型把清单上的事做到了（实现了那个 trait），才能按这个键。
>
> 对应到程序里：按键是运算符；按键背后的功能是 trait；让某个类型“能按这个键”，就是为它实现那个 trait。

在 C# 里，你写 `public static MyType operator+(MyType a, MyType b)`。在 Rust 里，每一个运算符都对应 `std::ops` 里的一个 trait：

```rust
use std::ops::Add;

#[derive(Debug, Clone, Copy)]
struct Vec2 { x: f64, y: f64 }

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, rhs: Vec2) -> Vec2 {
        Vec2 { x: self.x + rhs.x, y: self.y + rhs.y }
    }
}

let a = Vec2 { x: 1.0, y: 2.0 };
let b = Vec2 { x: 3.0, y: 4.0 };
let c = a + b;  // 实际调用的是 <Vec2 as Add>::add(a, b)
```

`Vec2` 是一个带两个数 `x`、`y` 的类型，可以想成平面上的一个箭头。为它实现 `Add` 以后，`a + b` 就能用了。最后一行注释的意思是：你写 `a + b`，Rust 在背后调用的是“给 `Vec2` 写的那个 `Add` 实现里的 `add` 方法”，两个参数就是 `a` 和 `b`。还要留意，`add` 的第一个参数是 `self`：它是把值整个拿走的，不是借来看。

| C# | Rust | 说明 |
|----|------|-------|
| `operator+` | `impl Add` | `self` 按值传入：对不是 `Copy` 的类型，值会被拿走（用掉） |
| `operator==` | `impl PartialEq` | 通常写 `#[derive(PartialEq)]`，让编译器自动生成 |
| `operator<` | `impl PartialOrd` | 通常写 `#[derive(PartialOrd)]`，让编译器自动生成 |
| `ToString()` | `impl fmt::Display` | `println!("{}", x)` 打印时用的就是它 |
| 隐式转换 | 没有对应的写法 | Rust 没有隐式转换：请用 `From`/`Into` |

> **📖 名词解释**
> - **运算符重载（operator overloading）**：给自己的类型规定 `+`、`==`、`<` 这些符号是什么意思。
> - **`std::ops`**：Rust 标准库里专门放“运算符清单”的地方。`Add` 就在里面，它对应 `+` 号。
> - **`Output`**：`Add` 这张清单上的关联类型空位，填的是“算出来的结果是什么类型”。
> - **按值（by value）**：把值整个拿进来，而不是借来看。照所有权的规矩，值被拿走以后，原来的主人就不能再用它了。
> - **`Copy`**：一张“可以随便复印”的清单。实现了 `Copy` 的类型，传给别人的时候只是复印一份，原来的还能用；没实现的类型，传进去就是交出了所有权。
> - **`PartialEq` 和 `PartialOrd`**：两张“会比较”的清单。`PartialEq` 管 `==` 和 `!=`（判断相不相等），`PartialOrd` 管 `<`、`>` 这类比大小。
> - **`#[derive(...)]`**：让编译器替你把清单上的事自动写好，不用自己手写。
> - **`fmt::Display`**：一张“会变成给人看的文字”的清单。`println!("{}", x)` 打印时，就是请它把 `x` 变成文字。
> - **隐式转换（implicit conversion）**：不用你写，编译器自己悄悄把一种类型变成另一种。Rust 不做这种事，要转换就用 `From`/`Into` 这两张清单。

### 一致性规则：孤儿规则

> **💡 生活比喻**
> 给机器装零件有一条规矩：这台机器是你造的，或者这个零件是你设计的，两样至少占一样，你才能动手装。机器和零件都是别人家的，就不许你装。
>
> 为什么要这样管？要是谁都能装，两拨人可能各自给同一台机器做一个“同名零件”，做法还不一样。真要用的时候，就说不清该用哪一个了。
>
> 对应到程序里：机器是类型，零件是 trait，“动手装”是 `impl ... for ...`，两拨人是两个不同的 crate（包）。

只有当 trait 或者类型有一个归你所有时，你才能为这个类型实现这个 trait。这样可以防止不同的 crate 之间出现互相冲突的实现：

```rust
// ✅ 可以 —— MyType 是你自己定义的类型
impl Display for MyType { ... }

// ✅ 可以 —— MyTrait 是你自己定义的 trait
impl MyTrait for String { ... }

// ❌ 报错 —— Display 和 String 都不是你定义的
impl Display for String { ... }
```

C# 没有类似的限制：任何代码都可以给任何类型添加扩展方法（extension method），这可能带来歧义（ambiguity）：调用的时候，说不清该用哪一个。

> **📖 名词解释**
> - **一致性（coherence）**：Rust 的一条要求：对“谁给哪个类型实现了哪个 trait”这件事，全程序只能有一个说法，不能有两个互相打架的版本。
> - **孤儿规则（orphan rule）**：trait 或者类型，必须有一个定义在你自己的 crate 里，你才能写这个实现。两个都不是你的实现，就像“孤儿”一样没有归属，所以不许写。
> - **crate**：一个“包”，可以是一整个程序，也可以是一个库。
> - **扩展方法（extension method）**：C# 的一种写法：不用改原来的类型，也能给它加上新方法。
> - **歧义（ambiguity）**：同一句话有好几种理解，说不清该按哪一种。

<!-- ch10.0a: impl Trait and Dispatch Strategies -->
## `impl Trait`：不装箱也能返回 trait

在 C# 里，接口随时都能当返回类型用。在 Rust 里，想把 trait 当返回类型，你得先做一个选择：静态分发（用 `impl Trait`），还是动态分发（用 `dyn Trait`）。

先打个比方，说说这两种分发各是什么。

> **💡 生活比喻**
> 送一封信有两种办法。
>
> 第一种：信封上直接写好收件人的门牌号。邮递员拿到信，不用问任何人，直接送到那一户。这是**静态分发**：程序还没跑（编译的时候），就把“该调用哪一段代码”定好了。
>
> 第二种：信封上只写“交给这栋楼里某一位住户”。邮递员到了楼下，得先查楼门口的住户表，才知道该敲哪扇门。这是**动态分发**：程序跑起来的时候才查表决定。查表要多花一点工夫，好处是同一封信送给楼里任何一户都行。
>
> 对应到程序里：住户是各种具体类型；门牌号是给某一种类型专用的那段代码；楼门口的住户表，是虚表（vtable）。

> **📖 名词解释**
> - **静态分发（static dispatch）**：编译的时候，编译器就已经定好“该调用哪段代码”。办法叫单态化：为每一种填进来的具体类型，各抄一份专用代码。跑得快，代价是同一段代码抄的份数多。
> - **动态分发（dynamic dispatch）**：程序运行的时候才决定调用哪段代码。办法是查一张叫虚表（vtable）的表，表里记着“这个类型的方法在哪里”。一份代码能应付很多种类型，代价是每次调用都要查表。
> - **`dyn Trait`（trait 对象）**：读作“某种会做这张能力清单上的事的类型，具体是哪种先不说”。它靠动态分发生效。
> - **`impl Trait`**：读作“某个实现了这个 trait 的类型”。写在参数的位置上，它是泛型的简写；写在返回的位置上，它表示“返回的是某一种具体类型，只是不把名字说出来”。
> - **装箱（boxing）**：把值放进 `Box`（一个收纳盒，也就是智能指针），存到堆上。本章前面见过的 `Box<dyn Animal>` 就是装箱的做法。

下面两节按“位置”分开讲：`impl Trait` 写在参数的类型上，叫参数位置（argument position）；写在 `->` 后面，叫返回位置（return position）。

### `impl Trait` 写在参数位置（泛型的简写）

```rust
// 这两种写法效果相同：
fn print_animal(animal: &impl Animal) { animal.make_sound(); }
fn print_animal<T: Animal>(animal: &T)  { animal.make_sound(); }

// impl Trait 只是泛型参数的一种语法糖
// 编译器会为每一种具体类型各生成一份专用代码（单态化）
```

两种写法的意思一样：参数是一个借来用的东西（`&` 表示借用），它可以是任何会做 `Animal` 清单上的事的类型。第一种写法更短。所谓**语法糖**（syntactic sugar），意思是：它不是新功能，只是让同样的东西写起来更短、更顺手。

### `impl Trait` 写在返回位置（关键的区别）

```rust
// 返回一个迭代器，但不暴露它的具体类型
fn even_squares(limit: u32) -> impl Iterator<Item = u32> {
    (0..limit)
        .filter(|n| n % 2 == 0)
        .map(|n| n * n)
}
// 调用的人只看得到“某个实现了 Iterator<Item = u32> 的类型”
// 它真正的类型（Filter<Map<Range<u32>, ...>>）写不出名字 —— impl Trait 解决了这个问题。

fn main() {
    for n in even_squares(20) {
        print!("{n} ");
    }
    // 输出：0 4 16 36 64 100 144 196 256 324
}
```

```csharp
// C# —— 返回一个接口（永远是动态分发，迭代器对象放在堆上）
public IEnumerable<int> EvenSquares(int limit) =>
    Enumerable.Range(0, limit)
        .Where(n => n % 2 == 0)
        .Select(n => n * n);
// 返回类型把具体的迭代器藏在 IEnumerable 接口后面
// 和 Rust 的 Box<dyn Trait> 不一样，C# 不用你亲手装箱 —— 分配内存的事由运行时替你处理
```

关键在哪？看 Rust 这边的返回类型 `impl Iterator<Item = u32>`。`even_squares` 算的是偶数的平方：从 0 到 `limit`，挑出偶数，再把每个偶数平方。它交回来的东西，其实有一个很具体的类型，是 `filter`、`map` 一层一层包出来的。可这个类型的名字你根本写不出来：里面带着闭包，而闭包的类型没有名字。`impl Trait` 替你解决了这个难题：你只要说“它是一个迭代器，吐出来的是 `u32`”，不用说它到底是谁。

调用的人看到的，也只是“某个实现了 `Iterator<Item = u32>` 的类型”。编译器自己记着真实类型，所以这是静态分发，东西放在栈上，不用装箱。

C# 那边，`EvenSquares` 返回的是接口 `IEnumerable<int>`。它把真正的迭代器藏在接口后面，调用一律走动态分发，迭代器对象要放在堆上。和 Rust 的 `Box<dyn Trait>` 不同，C# 不用你亲手写“装箱”：分配内存的事由运行时（runtime）替你处理了。

> **📖 名词解释**
> - **`filter` 和 `map`**：迭代器上的两个工具。`filter` 负责挑出满足条件的元素，`map` 负责把每个元素变成另一个值。
> - **`0..limit`**：一个范围（`Range`），像一条从 0 数起的传送带，数到 `limit` 就停，不包括 `limit`。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。代码里的 `|n| n % 2 == 0` 就是一个闭包：给它一个 `n`，回答“`n` 是不是偶数”。
> - **运行时（runtime）**：C# 里托着程序跑起来的那套系统，分配内存这类杂事归它管。

### 返回闭包：`impl Fn` 和 `Box<dyn Fn>`

```rust
// 返回一个闭包 —— 闭包的类型你根本写不出名字，所以这里非用 impl Fn 不可
fn make_adder(x: i32) -> impl Fn(i32) -> i32 {
    move |y| x + y
}

let add5 = make_adder(5);
println!("{}", add5(3)); // 8

// 如果要根据条件返回不同的闭包，就得用 Box：
fn choose_op(add: bool) -> Box<dyn Fn(i32, i32) -> i32> {
    if add {
        Box::new(|a, b| a + b)
    } else {
        Box::new(|a, b| a * b)
    }
}
// impl Trait 要求只有一个具体类型；不同的闭包就是不同的类型
```

```csharp
// C# —— 委托天生就能处理这件事（永远分配在堆上）
Func<int, int> MakeAdder(int x) => y => x + y;
Func<int, int, int> ChooseOp(bool add) => add ? (a, b) => a + b : (a, b) => a * b;
```

先打个比方。

> **💡 生活比喻**
> 闭包像一台做好的小机器：你放进去一个数，它按记住的算法算出结果给你。`make_adder(5)` 造出来的就是一台“加 5 机”：它记住了 5，你喂它 3，它吐出 8。
>
> 可是“加 5 机”和“乘法机”是两种不同的机器。一个函数要是承诺“我交回来的是一台机器”，那它每次交回来的必须是同一种机器，因为这个承诺上得写明机器的型号。想有时交加法机、有时交乘法机，就得把它们装进同一种统一的箱子，箱子上只写“里面是一台会算的机器”。用的时候再打开箱子，看里面到底是哪一种。
>
> 对应到程序里：机器是闭包；“机器的型号”是闭包的类型；统一的箱子是 `Box<dyn Fn(...)>`；打开箱子看是哪一种，就是动态分发。

为什么第一个函数非用 `impl Fn` 不可？因为闭包的类型没有名字，你写不出“返回某某类型”。`impl Fn(i32) -> i32` 的意思是“返回某种能像函数一样调用的东西：给它一个 `i32`，它还你一个 `i32`”。`Fn` 是一张能力清单，写着“可以像调用函数那样调用我”。`move |y| x + y` 是一个闭包：`move` 表示它把外面用到的 `x` 带在自己身上，所以函数都结束了，它还记得 `x`。

什么时候必须用 `Box`？当你想按条件返回不同的闭包。`impl Trait` 要求整个函数只有一种具体类型，而两个不同的闭包就是两个不同的类型。所以 `choose_op` 的返回类型写成了 `Box<dyn Fn(i32, i32) -> i32>`：一个收纳盒，里面装着“某种能被调用的东西”。这样就是动态分发。

C# 那边不用操心：委托（delegate）天生就能处理这件事。`Func<int, int>` 就是“吃一个 `int`、吐一个 `int` 的东西”，加法器和乘法器都能装进去，而且不管哪一种，都分配在堆上。

> **📖 名词解释**
> - **`Fn`**：一张能力清单，写着“可以像调用函数那样调用我”。`Fn(i32) -> i32` 是“给它一个 `i32`，它还你一个 `i32`”。
> - **`Box<dyn Fn(...)>`**：一个收纳盒（`Box`），里面装着“某种能被调用的东西”。它是 trait 对象，走动态分发。
> - **`move`**：写在闭包前面，表示把外面用到的变量一起带走，归闭包自己所有。
> - **委托（delegate）**：C# 里“把一个函数当成值来存、来传”的办法。`Func<int, int>` 是其中一种：吃一个 `int`，吐一个 `int`。

### 分发方式怎么选：`impl Trait`、`dyn Trait` 还是泛型

这是一个架构层面的决定（架构，就是程序整体上怎么搭），C# 程序员一写 Rust 就会立刻碰到。下面是完整的指南：

```mermaid
graph TD
    START["函数接收或返回的，<br/>是一个用 trait 来描述的类型吗？"]
    POSITION["在参数位置，还是返回位置？"]
    ARG_SAME["所有调用者传进来的<br/>都是同一种类型吗？"]
    RET_SINGLE["是不是每次都返回<br/>同一种具体类型？"]
    COLLECTION["要存进集合里，<br/>还是当结构体的字段？"]

    GENERIC["用泛型<br/><code>fn foo&lt;T: Trait&gt;(x: T)</code>"]
    IMPL_ARG["用 impl Trait<br/><code>fn foo(x: impl Trait)</code>"]
    IMPL_RET["用 impl Trait<br/><code>fn foo() -> impl Trait</code>"]
    DYN_BOX["用 Box&lt;dyn Trait&gt;<br/>动态分发"]
    DYN_REF["用 &dyn Trait<br/>借用方式的动态分发"]

    START --> POSITION
    POSITION -->|参数位置| ARG_SAME
    POSITION -->|返回位置| RET_SINGLE
    ARG_SAME -->|"是（它只是语法糖）"| IMPL_ARG
    ARG_SAME -->|"约束复杂，或者要在多处使用"| GENERIC
    RET_SINGLE -->|是| IMPL_RET
    RET_SINGLE -->|"不是（按条件返回不同类型）"| DYN_BOX
    RET_SINGLE -->|"装着各种不同类型的集合"| COLLECTION
    COLLECTION -->|自己持有| DYN_BOX
    COLLECTION -->|借来用| DYN_REF

    style GENERIC fill:#c8e6c9,color:#000
    style IMPL_ARG fill:#c8e6c9,color:#000
    style IMPL_RET fill:#c8e6c9,color:#000
    style DYN_BOX fill:#fff3e0,color:#000
    style DYN_REF fill:#fff3e0,color:#000
```

这是一张流程图。从最上面的方框出发，顺着箭头走，每个方框问一个问题，最后落到的方框就是该用的写法。绿色方框里的三种写法走静态分发，橙色方框里的两种走动态分发，和下面那张表对得上。用大白话走一遍：

1. 先问：函数接收或返回的，是一个用 trait 来描述的类型吗？图里只画了回答“是”以后的路。
2. 看它出现在哪里：是参数，还是返回值。
3. 在参数位置：看所有调用者传进来的，是不是同一种类型。
    - 是：用 `impl Trait`，它只是语法糖。
    - 约束很复杂，或者同一个类型要在好几个地方用：用泛型。
4. 在返回位置：看这个函数是不是每次都返回同一种具体类型。
    - 是：返回类型写 `impl Trait`。
    - 不是，要根据条件返回不同的类型：用 `Box<dyn Trait>`。
    - 你要的是一个装着各种不同类型的集合：接着看第 5 步。
5. 把它存进集合，或者当作结构体的字段：值归你自己持有，用 `Box<dyn Trait>`；只是借来用，用 `&dyn Trait`。

> **📖 名词解释**
> - **分配（allocation）**：在内存里给一个值找个地方放下来。放东西的地方有两种：栈（stack）是手边的文具盒，拿取快、空间小、用完即收；堆（heap）是仓库，空间大，但要登记、找起来慢一点。
> - **虚表（vtable）**：动态分发时查的那张表，记着“这个类型的方法在哪里”。
> - **turbofish**：`::<类型>` 这种写法，两个冒号加一个尖括号，连起来像一条鱼，所以叫“涡轮鱼”。调用函数时用它把泛型的具体类型明明白白写出来。只有带名字的泛型写法才支持它。
> - **异构集合（heterogeneous collection）**：里面装着各种不同类型的集合，好比一个盒子里既放着狗，又放着猫。
> - **借用（borrow）**：`&` 或 `&mut`，向主人借来用一用，东西还是别人的。
> - **结构体的字段（field）**：结构体里装着的一项项数据。

| 写法 | 分发方式 | 内存分配 | 什么时候用 |
|----------|----------|------------|-------------|
| `fn foo<T: Trait>(x: T)` | 静态（单态化） | 栈 | 有多个 trait 约束、需要用 turbofish、同一种类型要用在好几处 |
| `fn foo(x: impl Trait)` | 静态（单态化） | 栈 | 约束简单、写法更干净、只用一次的参数 |
| `fn foo() -> impl Trait` | 静态 | 栈 | 只返回一种具体类型、迭代器、闭包 |
| `fn foo() -> Box<dyn Trait>` | 动态（查虚表 vtable） | **堆** | 要返回不同的类型、集合里放 trait 对象 |
| `&dyn Trait` / `&mut dyn Trait` | 动态（查虚表 vtable） | 不分配 | 借来用的、指向各种不同类型的引用，函数参数 |

```rust
// 小结：从最快到最灵活
fn static_dispatch(x: impl Display)             { /* 最快，不分配内存 */ }
fn generic_dispatch<T: Display + Clone>(x: T)    { /* 最快，可以同时提多个约束 */ }
fn dynamic_dispatch(x: &dyn Display)             { /* 要查虚表，不分配内存 */ }
fn boxed_dispatch(x: Box<dyn Display>)           { /* 要查虚表，还要在堆上分配内存 */ }
```

这四行再点一遍前两种和后两种的差别：前两种走静态分发，后两种走动态分发。要速度，就选前两种；要在运行时应付“到底是哪一种类型”（比如按条件返回不同的类型，或者把各种类型混在一个集合里），就选后两种。

***
