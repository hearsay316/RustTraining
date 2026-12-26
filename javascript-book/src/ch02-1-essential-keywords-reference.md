## Essential Keywords Reference *(optional)*

> **What you'll learn:** the Rust keywords you meet in almost every file — `let`, `mut`, `const`, `static`,
> `&`, `&mut`, `move`, `if`, `match`, `loop`, `for`, `fn`, `pub`, `struct`, `enum`, `impl`, `trait`, `if let`,
> `unsafe` — each with a short example, plus a table from JavaScript keywords to their Rust equivalents.
>
> **Difficulty:** 🟢 Beginner

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Keyword**: a word the language keeps for itself. Each one has a fixed meaning, and you cannot use it as a variable name. The "essential keywords" in this chapter's title are the ones that turn up in almost every Rust file.
> - **`let`, `mut`, `const`, `static`**: four words to do with giving a value a name. They decide whether a variable can change and whether the value is fixed from the start.
> - **`&`, `&mut`, `move`**: three words to do with who owns a value and how others may borrow it.
> - **`if`, `match`, `loop`, `for`**: the words that decide what the program does this step and what it does next; together they are called control flow.
> - **`fn`, `pub`**: `fn` defines a function; `pub` makes something available from outside.
> - **`struct`, `enum`, `impl`, `trait`**: the words for defining your own types. `struct` is a struct, `enum` is an enum, `impl` means "give a type its methods", and `trait` is a list of abilities (it says "which things it can do").
> - **`if let`**: a special form of `if` that works together with a *pattern*; see the Patterns section later in this chapter.
> - **`unsafe`**: a small place where the safety rails are taken down. Inside it the compiler no longer checks for you, and when something goes wrong it is your responsibility.

This is a reference, not a tutorial. When a Rust word makes you stop, look it up here, then read the
chapter named next to it. Every Rust block below is a complete program: paste it into `src/main.rs` and it
runs. There are only two exceptions: the Common Mistakes section, with its two deliberately wrong programs,
which do not compile on purpose, so that you can see the errors; and one block in the Async section that is
only there to compare the syntax and cannot run on its own — that section says why.

> **💡 Analogy**
> This chapter is like the parts index at the back of an instruction manual. While you are assembling a
> model (writing a program), you see the name of a part you do not recognize on the bag it came in (say
> `mut`). You do not need to read the whole manual again: turn to the index. There you find what the part
> looks like (a short example) and "for details see page N" (the chapter it points to).
>
> In program terms: the part's name is the keyword; the short entry in the index is a code block in this
> chapter; "for details see page N" is the link at the end of each section.

The first seven groups each end with a self-test: a small program is given, you guess what it prints, and
the answer is folded away underneath, to open once you have guessed. After the seven groups come two
more sections with other keywords ("Modules and Paths" and "Async"). Before the quick reference there are
three more sections for those who want to get things straight: "Easily Confused Pairs" puts look-alike
words side by side, "Common Mistakes" lists the two easiest mistakes to make in this chapter, and "Going
Deeper" explains `self` and `Self`. If you only came to look a word up, you can leave once you have found
its entry.

### Variables: `let`, `mut`, `const`, `static`

> **📖 Glossary**
> - **Variable**: a name given to a value; from then on you can find the value and use it through that name.
> - **Constant**: a value that is fixed before the program runs and does not change while it runs.
> - **Compile time**: the time before the program runs, while the compiler is checking and translating your code — like checking the ingredients against the recipe before you start cooking.

First, how JavaScript makes a variable and changes it.

```js
// JavaScript — `const` only forbids reassignment
let count = 1;
const limit = 3;
count += limit;                  // fine; `limit += 1` would throw a TypeError
```

`const` does not go that far: it forbids one thing only, reassignment. Once `const cart = []` has made an
array, `cart.push(…)` (adding to the array) is still allowed, because `cart` still points at the same
array; only what is inside the array changes.

> **💡 Analogy**
> A variable made with Rust's `let` is like a name carved on a stone tablet: once carved, it may not
> change. Add `mut` and it becomes a name written on a whiteboard: you can wipe it off and write it again
> at any time. `const` is like "3 pieces per box" printed on a biscuit tin: it was fixed at the factory,
> and every buyer gets the same one. `static` is like the sign hanging at the shop door: for as long as
> the shop is open it hangs in the same place, and the shop has only one.
>
> In program terms: the stone tablet is an ordinary `let` variable in Rust; the whiteboard is a `let mut`
> variable; the number printed on the biscuit tin is `const`, a value fixed at compile time; the sign at
> the door is `static`, a value that exists for the whole run of the program, at a fixed place.

```rust
// Rust — let, mut, const, static
const MAX_ITEMS: u32 = 3;          // const: a value fixed at compile time; the type is required
static APP_NAME: &str = "cart";    // static: one value at a fixed address, alive for the whole program
fn main() {
    let count = 1;                 // let: a binding that cannot change
    // count += 1;                 // ❌ error[E0384]: cannot assign twice to immutable variable
    let mut total = count;         // mut: the binding may now change
    total += 1;
    println!("{count} {total} {MAX_ITEMS} {APP_NAME}");   // 1 2 3 cart
}
```

What the Rust code above does: the first two lines sit outside `main`. `const MAX_ITEMS: u32 = 3` defines
the constant `MAX_ITEMS` with the value 3; the `u32` after the colon is its type (a type that holds only
non-negative whole numbers), and it cannot be left out. `static APP_NAME: &str = "cart"` defines a value
`APP_NAME` that exists for the whole run of the program; for now you can read its type `&str` as "a piece
of text". Inside `main`, `let count = 1` makes the variable `count`, but it cannot change: the `count += 1`
line has to stay commented out, and if you really wrote it the compiler would report `E0384`, which means
"cannot assign twice to immutable variable". For a variable that can change you have to write
`let mut total = count`, so the `total += 1` that follows is fine. The last line prints `1 2 3 cart`.

JavaScript's `const` only forbids reassignment: `const cart = []` still allows `cart.push(…)`. In Rust, plain
`let` forbids both, and `mut` allows both. `const` and `static` both need a type and a value the compiler can
compute in advance. [Ch. 3 — Built-in Types and Variables](ch03-built-in-types-and-variables.md) explains `const`.
This is where people coming from JavaScript most easily get stuck: they assume that `let` can change, as
JavaScript's `let` can. In Rust, to change a value you add `mut`.

Now look at "changing what is inside". First JavaScript: can an array made with `const` have things added to it?

```js
// JavaScript — `const` only forbids reassignment; it does not reach the contents
const cart = [];
cart.push("milk");                 // fine: cart still points at the same array
console.log(cart.length);          // 1
```

`cart` was made with `const`, yet `cart.push("milk")` is legal: it does not make `cart` point at another
array, only the content of the array changes, and `cart.length` is 1.

```rust
// Rust — adding to a Vec: the variable has to be mutable too
fn main() {
    let mut cart = Vec::new();              // Vec: a list that can grow and shrink; mut: its contents may change
    cart.push(String::from("milk"));        // push: add an item at the end; String::from("milk") makes a piece of text
    println!("{}", cart.len());             // 1
}
```

What the Rust code above does: the same as the JavaScript before it — it makes an empty list, adds the item
`"milk"`, then prints how many items the list has. `Vec::new()` makes an empty `Vec` (Rust's list that can
grow and shrink), `String::from("milk")` makes a piece of text, and `push` adds it at the end. There is
only one difference from JavaScript: the extra `mut` after `let`. In JavaScript, an array made with `const`
can still be `push`ed to; in Rust, a variable without `mut` cannot even have its contents changed. For the
error you get when you leave `mut` out, see Common Mistakes later in this chapter.

**Self-test 1: without running it, guess which two numbers this program prints.**

```rust
// Rust — self-test: one total inside the braces and one outside
const BASE: i32 = 10;

fn main() {
    let mut total = BASE;
    {
        let total = total * 2;
        println!("{total}");
    }
    total += 1;
    println!("{total}");
}
```

<details>
<summary>🔑 Solution</summary>

It prints `20` first, then `11`. The `let total = total * 2` inside the braces makes a new `total`: the
`total` on the right of the `=` is still the outer one (10), and the new `total` gets 20. When the braces
end, the inner one disappears; the outer one has not changed at all and is still 10, so after `total += 1`
the program prints 11. If you removed the `let` on that inner line, it would be the outer `total` that
changes, and the two numbers would be 20 and 21.

</details>

### Ownership: `move`, `&`, `&mut`, `ref`

> **📖 Glossary**
> - **Ownership**: in Rust every value has exactly one owner. Only the owner decides when the value is no longer needed and may be thrown away.
> - **Reference**: a signpost that says "the thing is over there"; it is not the thing itself. In JavaScript, a variable holding an object or an array holds just such a signpost.
> - **Borrow**: use a value without touching its ownership, only borrowing it from the owner for a while. It has to be given back afterwards, and the thing still belongs to the owner.
> - **`move`**: hand a value over to a new owner. Once the old owner has given it away, the old owner can no longer use it. Written in front of a closure, it means: the closure takes ownership of the values it uses.
> - **Closure**: a small function that can be stored and called later, and that remembers the variables it uses from outside.
> - **Arrow function**: a short way of writing a function in JavaScript; `=>` connects the parameters to what the function does.
> - **Tuple**: several values packed together in order, in parentheses.

First, a JavaScript function that uses a variable from outside.

```js
// JavaScript — a closure just uses the outer variables; nobody owns anything
const name = "Ada";
const greet = () => console.log(`hi ${name}`);
greet();                          // hi Ada — `name` is still ours afterwards
```

The function is stored in `greet` and uses the `name` defined outside it. In JavaScript that is nothing
special: the function simply picks `name` up and uses it, and after the call `name` is still there — nobody
asks who owns it.

> **💡 Analogy**
> You have a book and a friend wants to use it. There are three ways: let them borrow it to read only;
> let them borrow it and write in it; or simply give it to them. Once you have given it away the book is
> theirs, and you no longer have it.
>
> In program terms: the book is a value; borrowing it to read only is a shared reference `&`; borrowing it
> to write in it is a mutable reference `&mut`; giving it away is `move`. `move` written in front of a
> closure means just this: the closure takes ownership of the values it uses and becomes their new owner.

```rust
// Rust — move, &, &mut, ref
fn push(cart: &mut Vec<String>, item: &str) {   // &mut: a mutable reference, for writing
    cart.push(item.to_string());
}
fn main() {
    let mut cart = vec![String::from("apple")];
    push(&mut cart, "milk");                    // borrow the Vec for writing
    let first = &cart[0];                       // &: a shared reference, for reading
    println!("{first} {}", cart.len());         // apple 2
    let name = String::from("Ada");
    let greet = move || println!("hi {name}");  // move: the closure takes ownership of `name`
    // println!("{name}");                      // ❌ error[E0382]: borrow of moved value: `name`
    greet();                                    // hi Ada
    let user = (String::from("Grace"), 36);
    let (ref who, age) = user;                  // ref: bind a reference instead of taking the value
    println!("{who} {age} {}", user.0);         // Grace 36 Grace — `user` still owns the String
}
```

What the Rust code above does: the first parameter of the function `push` is written `&mut Vec<String>`,
which means "borrow a `Vec` (a list that can grow and shrink), and I want to write into it". In `main`,
`vec![String::from("apple")]` first makes a `cart` holding only `"apple"`, then `push(&mut cart, "milk")`
borrows it for writing, so it gains the item `"milk"`. The `&` in `let first = &cart[0]` means "borrow to
read": `first` points at the first item and takes nothing away, so `cart.len()` can still count 2 and print
`apple 2`. Next comes the part that matches the JavaScript above: `move || println!("hi {name}")` defines a
closure, and the `move` in front of it makes it take over ownership of `name`; printing `name` after that is
no longer allowed, and the compiler reports `E0382`. Calling `greet()` still prints `hi Ada`. Finally, `user`
is a tuple holding `"Grace"` and 36; `let (ref who, age) = user` takes it apart, `age` gets 36, and `ref who`
gets only a reference to the first value, without taking the value away. So the program prints
`Grace 36 Grace`: the last `Grace` comes from `user.0`, the item at index 0 of the tuple, which is still in
the hands of `user`.

JavaScript copies references and never asks who owns a value. Rust does: `&` borrows a value for reading,
`&mut` borrows it for writing, and `move` makes a closure take ownership of the values it uses; `ref` appears
only inside patterns (what a pattern is comes later in this chapter, in the Patterns section).
[Ch. 7 — Ownership and Borrowing](ch07-ownership-and-borrowing.md) explains the rules,
and [Ch. 12 — Closures and Iterators](ch12-closures-and-iterators.md) returns to `move`.

**Self-test 2: the closure below has no `move` in front of it. Without running it, guess what each of the three printed lines says.**

```rust
// Rust — self-test: a closure without move, and an integer
fn main() {
    let name = String::from("Ada");
    let greet = || println!("hi {name}");
    greet();
    println!("{name}");
    let year = 36;
    let also_year = year;
    println!("{year} {also_year}");
}
```

<details>
<summary>🔑 Solution</summary>

It prints `hi Ada`, then `Ada`, then `36 36`. This closure has no `move` in front of it: it only borrows
`name` and does not take `name` away, so after the call `name` still works; with the earlier `move ||`
instead, the line that prints `name` would be rejected by the compiler (`E0382`). In the last three lines an
integer is handed to another variable, and it is not moved: integers are of a `Copy` type (small things that
can simply be photocopied), so assignment copies the value instead of moving it, and `year` and `also_year`
each hold a 36. With a type such as `String`, the same code would be a move, and the original variable could
no longer be used.

</details>

### Control Flow: `if`, `else`, `match`, `loop`, `while`, `for`, `in`, `break`, `continue`

> **📖 Glossary**
> - **Control flow**: the constructs that decide what the program does this step and what it does next, such as decisions and loops.
> - **Condition**: a test with only two possible answers, "true" or "false", such as `2 > 1`.
> - **Expression**: code that works out a value, such as `2 > 1` or `a + b`. In Rust a whole `if`/`else` counts as one expression too: it has a value of its own, which can be given to a variable.
> - **Arm**: one line of a `match`, split by `=>`; on the left is "what has to match", on the right "what to do then".
> - **Truthy**: in JavaScript, things such as numbers and strings can be used directly as conditions: any number other than 0 and any non-empty string count as "true". Rust has none of this.

First, two JavaScript constructs.

```js
// JavaScript — the same ideas with other words
const label = 2 > 1 ? "bigger" : "smaller";               // the ternary operator ≈ if/else as a value
for (const item of ["apple", "bread"]) console.log(item); // for…of ≈ for … in
```

The ternary operator on the first line gives a value (`"bigger"`, since 2 is greater than 1); the `for…of`
loop on the second prints `apple`, then `bread`.

> **💡 Analogy**
> A stack of letters is to be sorted into a row of mailboxes, each with a condition written on it. You take
> a letter, look from top to bottom for the first mailbox it fits, put it in, and stop; you do not go on
> and drop a copy into each of the later mailboxes. `match` works the same way: from top to bottom, the
> first arm that fits wins and the ones after it are not looked at. JavaScript's `switch` (another way of
> branching on a value) does not: each case has to end with a `break` (meaning "stop here"), and if you
> forget it, the program runs on from one case into the next.
>
> In program terms: the letter is the value being examined, here `2`; the conditions on the mailboxes are
> the arms, such as `2 | 3`; "one mailbox with several numbers on it" is `|`; "all the remaining letters" is
> `_`.

```rust
// Rust — if, else, match, loop, while, for, in, break, continue
fn main() {
    let label = if 2 > 1 { "bigger" } else { "smaller" };   // if/else is an expression; there is no ternary operator
    match 2 {                                  // match: the first arm that fits wins; nothing falls through
        2 | 3 => println!("two or three"),      // `|` lists alternatives
        _ => println!("something else"),        // `_` catches everything else
    }
    let mut i = 0;
    let first_big = loop {                     // loop: repeat until break
        i += 1;
        if i % 2 == 0 { continue; }            // continue: start the next turn
        if i * i > 20 { break i; }             // break: leave the loop, handing `i` back as its value
    };
    println!("{label} {first_big}");           // bigger 5
    while i > 3 { i -= 1; }                    // while: repeat as long as the condition holds
    for item in ["apple", "bread"] {           // for … in: walk the values, like for…of
        println!("{item} {i}");                // apple 3 — then bread 3
    }
}
```

What the Rust code above does: the first line treats the whole of `if 2 > 1 { "bigger" } else { "smaller" }`
as one value and gives it to `label`. In Rust `if`/`else` has a value of its own, so no ternary operator is
needed; here `label` gets `"bigger"`. Then `match 2` compares `2` with the arms: the first arm says `2 | 3`,
meaning "2 or 3 both count"; it fits, and `two or three` is printed. Then comes the `loop`: `i` starts at 0
and is increased by 1 at the start of every turn; if `i` is even (`i % 2 == 0`, where `%` gives the
remainder), `continue` skips the rest of this turn; otherwise the code checks whether `i * i` is greater
than 20, and if so `break i` leaves the loop and hands `i` out as the value of the whole loop. The first
number that is odd and whose square is greater than 20 is 5, so `first_big` is 5 and `bigger 5` is printed;
at that moment `i` is 5 too. Then `while i > 3` keeps subtracting 1 from `i` as long as the condition
holds, until it reaches 3. Finally `for item in […]` means the same as JavaScript's `for…of`: it takes
`"apple"` and then `"bread"`, and for each one prints it together with `i` at that moment, so `apple 3` and
`bread 3`.

Conditions have no parentheses around them and must be a `bool` — there are no truthy values. Rust's
`in` belongs to the `for` loop: `for item in collection` is `for (const item of collection)`.
[Ch. 4 — Control Flow](ch04-control-flow.md) covers the rest, including ranges such as `0..3`.

The most common counting loop in JavaScript is `for (let i = 0; i < 3; i++)`. Rust has no such three-part
form and no `++`; counting is done with a range: in `for i in 0..3 { … }`, `0..3` reads as "from 0 up to 3,
not including 3", and `i` takes 0, 1 and 2 in turn. To include the 3 as well, write `0..=3`.

**Self-test 3: without running it, guess what it prints.**

```rust
// Rust — self-test: loop hands out a number, then it goes into a match
fn main() {
    let mut i = 0;
    let hits = loop {
        i += 1;
        if i % 2 == 0 { continue; }
        if i > 5 { break i; }
    };
    let label = match hits {
        3 | 7 => "lucky",
        1..=9 => "small",
        _ => "big",
    };
    println!("{label}");
}
```

<details>
<summary>🔑 Solution</summary>

It prints `lucky`. Follow the `loop` through: when `i` is even it `continue`s, so only odd numbers get
checked; the first odd number greater than 5 is 7, `break i` hands out 7, and `hits` is 7. Then comes the
`match`: the first arm says `3 | 7`, 7 fits, so `"lucky"` is chosen and the arms after it are not looked at.
If you swapped the order of the first two arms, 7 would fit `1..=9` first and the program would print `small`
instead: `match` only honours the first arm that fits.

</details>

### Types: `struct`, `enum`, `impl`, `trait`, `type`, `dyn`, `Self`, `crate`

> **📖 Glossary**
> - **Class**: in TypeScript, a template that packages data and methods together; many objects can be made from it.
> - **Interface**: in TypeScript, the name of a "shape", for example "something with a `greet()` method". The closest thing in Rust is a trait.
> - **Struct**: in Rust, a type you define that packages a few pieces of data together. Each piece inside is called a field.
> - **Enum**: a "pick one" box: a value can only be one of a fixed set of cases, and each case is called a variant.
> - **Method**: a function attached to a type, called with `.`, for example `member.greet()`.
> - **Trait**: a list of abilities that says "which things can be done". When a type implements a trait, it can do the things on the list.
> - **Trait object** (`dyn Trait`): a value of which you only know "it can do the things on the list", not which type it concretely is.
> - **Crate**: a "package" — either a whole program or a library. A Rust crate is what a package is to npm.

This group starts with TypeScript. It has types, which JavaScript lacks, so the comparison is clearer.

```ts
// TypeScript — the words each Rust keyword replaces
interface Greet { greet(): string; }              // ≈ trait
type Status = "active" | "banned";                // ≈ enum
class User implements Greet {                     // ≈ struct + impl
  constructor(public name: string, public status: Status) {}
  greet() { return `hello, ${this.name}`; }       // `this` ≈ self
}
```

> **💡 Analogy**
> A TypeScript `class` is like an all-in-one machine: the materials (the data) and the buttons (the
> methods) sit in the same shell. Rust takes it apart into three things: `struct` is a chest of drawers
> that holds data only; `impl` is the set of buttons fitted to that chest; `trait` is a list saying "which
> buttons there have to be", and other chests can be fitted with buttons following the same list.
>
> In program terms: the chest of drawers is `struct`; the buttons are the methods in the `impl` block; the
> list of "which buttons there have to be" is `trait`; and writing `impl Greet for User` announces that
> "the chest `User` has been fitted with all the buttons on the `Greet` list".

```rust
// Rust — struct, enum, impl, trait, type, dyn, Self, crate
enum Status { Active, Banned }                // enum: a value that is exactly one of a fixed set of variants
struct User {                                // struct: a record with named fields — the data of a class
    name: String,
    status: Status,
}
trait Greet {                                // trait: methods a type must provide (≈ an interface)
    fn greet(&self) -> String;
}
impl User {                                  // impl: methods that belong to User
    fn new(name: &str, status: Status) -> Self {   // Self: the type this impl block is for
        User { name: name.to_string(), status }
    }
}
impl Greet for User {                         // impl … for …: User now implements Greet
    fn greet(&self) -> String {
        match self.status {
            Status::Active => format!("hello, {}", self.name),
            Status::Banned => format!("{} is banned", self.name),
        }
    }
}
fn main() {
    type Team = Vec<User>;                    // type: a new name for an existing type, like `type Team = User[]`
    let ada = User::new("Ada", Status::Active);           // `new` is not a keyword, just a function you wrote
    let grace = crate::User::new("Grace", Status::Banned);   // `crate::` is a path from the root of the current crate
    let team: Team = vec![ada, grace];
    let member: &dyn Greet = &team[0];        // dyn: a value of some type that implements Greet, like an interface-typed variable
    println!("{}", member.greet());           // hello, Ada
}
```

What the Rust code above does: `enum Status { Active, Banned }` defines the enum `Status`: a `Status` value
is either `Status::Active` or `Status::Banned`, never anything else.
`struct User { name: String, status: Status }` defines the struct `User`; every `User` carries two pieces
of data (fields): `name` and `status`. `trait Greet` is a list of abilities with just one method on it,
`greet`, and it does not say how the method is done. The `impl User` block gives `User` a function named
`new`, which does roughly the job of TypeScript's `constructor`: it takes in a name and a status and
returns a `User` built from them. Its return type is written `Self`, meaning "the type this `impl` block
is for", here `User`. By the way, `new` is not a keyword in Rust; it is just a function name made up here.
`impl Greet for User` is where the `greet` on the list is actually done: when the status is `Active` it
returns "hello, followed by the name"; when it is `Banned` it returns "the name, then is banned". In
`main`, `type Team = Vec<User>` gives `Vec<User>` (a list of `User`s) the new name `Team`. Then a `User` is
built in two ways: `User::new("Ada", …)` and `crate::User::new("Grace", …)`, written out in full from the
root of the crate; the two do the same thing. Once the two `User`s are in `team`,
`let member: &dyn Greet = &team[0]` means: `member` is a reference, and all I care about is "the thing it
points to can do what is on the `Greet` list", without saying which type it concretely is; that is what
`dyn` expresses. Finally `member.greet()` is called and `hello, Ada` is printed.

A class holds data and methods together; Rust splits it into `struct`, `impl` and `trait`.
[Ch. 5 — Data Structures and Collections](ch05-data-structures-and-collections.md) covers structs,
[Ch. 6 — Enums and Pattern Matching](ch06-enums-and-pattern-matching.md) covers enums, and
[Ch. 10 — Traits and Generics](ch10-traits-and-generics.md) covers traits and `dyn`.

**Self-test 4: without running it, guess what it prints.**

```rust
// Rust — self-test: give a struct a method, then pick a sentence by the value of a field
enum Mood { Happy, Tired }

struct Pet {
    name: String,
    mood: Mood,
}

impl Pet {
    fn status(&self) -> &str {
        match self.mood {
            Mood::Happy => "says hi",
            Mood::Tired => "is asleep",
        }
    }
}

fn main() {
    let pets = [
        Pet { name: String::from("Mimi"), mood: Mood::Tired },
        Pet { name: String::from("Coco"), mood: Mood::Happy },
    ];
    let pet = &pets[0];
    println!("{} {}", pet.name, pet.status());
}
```

<details>
<summary>🔑 Solution</summary>

It prints `Mimi is asleep`. `pets` is an array holding two pets, and `&pets[0]` borrows the one at index 0,
that is `Mimi`. `pet.status()` calls the method in the `impl Pet` block: it reads `self` through a borrow
(here `self` is `Mimi`) and uses `match` to look at its mood, `self.mood`. `Mimi`'s mood is `Tired`, which
fits the second arm and returns `is asleep`, so together that makes `Mimi is asleep`. Change the index to 1
and it becomes `Coco says hi`.

</details>

### Functions: `fn`, `->`, `return`, `where`, `pub`

> **📖 Glossary**
> - **Return value**: the result a function hands back.
> - **Generics**: code templates with "blanks" in them; a concrete type is filled in when the code is used. `<T>` is one such blank, named `T`.
> - **Constraint**: a limit on which types may go into the blank, for example "must be able to compare for equality".
> - **Module**: a part of a crate; the code is stored module by module. Anything not marked `pub` can be used only inside the same module.
> - **`Option`**: a box for "maybe there is, maybe there is not": if there is, it is `Some(value)`; if not, it is `None`.

This group has Rust code only; the JavaScript comparison comes after the code.

```rust
// Rust — fn, ->, return, where, pub
pub fn add(a: i32, b: i32) -> i32 {          // pub: usable outside this module; -> names the return type
    a + b                                    // the last expression is the return value
    // a + b;                                // ❌ a semicolon drops the value: error[E0308]: mismatched types
}
fn find<T>(items: &[T], target: &T) -> Option<usize>
where
    T: PartialEq,                            // where: what T must be able to do (≈ `T extends …`)
{
    for (i, item) in items.iter().enumerate() {
        if item == target {
            return Some(i);                  // return: leave the function here
        }
    }
    None                                     // the value when nothing matched
}

fn main() {
    println!("{} {}", add(2, 3), find(&[10, 20, 30], &30).unwrap());   // 5 2
}
```

What the Rust code above does: `pub fn add(a: i32, b: i32) -> i32` defines a function `add`: it takes two
integers, `-> i32` says "it hands back an integer", and `pub` says "it can be used outside this module
too". The body of the function is a single line, `a + b`, with no `return` in front: in Rust the last
expression of a function, the one without a semicolon, is the return value. If you wrote `a + b;`, the extra
semicolon would drop the value, the function would hand back nothing, the types would not match, and the
compiler would report `E0308`. `find` is a generic function: `<T>` is a blank that is filled with a concrete
type when the function is called; the `T: PartialEq` under `where` is a limit on the blank, meaning "the
type filled in must be able to compare for equality". It looks through `items` one by one for an item equal
to `target`. `items.iter().enumerate()` tells you as it goes "which number item is this" (the index `i`)
and "what is this item" (`item`). When it finds one, `return Some(i)` leaves the function at once and hands
the index back wrapped in `Some`; if it gets to the end without a match, it returns `None`. The return type
`Option<usize>` means "there may be an index, or there may not" (`usize` is a non-negative integer type,
often used for indexes). `main` prints two things: the 5 that `add(2, 3)` gives, and the index 2 that
`find(&[10, 20, 30], &30)` finds (`.unwrap()` means "there is certainly something in the box; take it out").

JavaScript needs `return`; only the short arrow form `(a, b) => a + b` omits it. In Rust the last
expression without a semicolon is the result, and `where` lists what a generic type must be able to do,
like `T extends …` in TypeScript. [Ch. 8 — Crates and Modules](ch08-crates-and-modules.md) explains
`pub`, and [Ch. 10 — Traits and Generics](ch10-traits-and-generics.md) explains generic functions.

**Self-test 5: without running it, guess what it prints.**

```rust
// Rust — self-test: one early return, one result handed back by the last line
fn shipping(subtotal: i32) -> i32 {
    if subtotal >= 50 {
        return 0;
    }
    subtotal / 10 + 5
}

fn main() {
    println!("{} {}", shipping(60), shipping(34));
}
```

<details>
<summary>🔑 Solution</summary>

It prints `0 8`. `shipping(60)`: 60 is not less than 50, so `return 0` leaves the function on the spot and
the line after it is never reached. `shipping(34)`: the condition fails, so the code drops to the last line,
`subtotal / 10 + 5`. When two integers are divided the result is still an integer and the fractional part is
simply dropped, so 34 divided by 10 is 3, and 3 plus 5 is 8. This line has no `return` and no semicolon at
the end: the last expression of a function without a semicolon is the return value.

</details>

### Patterns: `_`, `|`, `..`, `@`, `if let`, `let else`

> **📖 Glossary**
> - **Pattern**: a way of describing "what a value looks like", for example "a `Some` holding an integer" or "an array of four items whose first item is 10". When it fits, it can also take parts out of the value and give them names.
> - **Destructuring**: taking a packed value apart and giving its pieces to several variables.
> - **Guard clause**: a check placed at the very top of a piece of code: when the condition is not met, it stops at once instead of going on.

First, the JavaScript way.

```js
// JavaScript — destructuring and a guard clause play the same roles
const [first, , , last] = [10, 20, 30, 40];     // ≈ `..`: leave out what you do not need
if (last === undefined) throw new Error("empty");   // ≈ let else: stop right here
```

The first line takes the array apart: `first` gets 10, the two middle items are skipped, and `last` gets
40. The second line is a guard clause: when `last` is `undefined`, the program throws and stops right there.

> **💡 Analogy**
> A pattern is like a collection slip that shows what the parcel should look like: how many compartments it
> has and what goes in each. When a parcel arrives, you first compare it with the slip. If it matches, you
> take out what is in each compartment under the names written on the slip; if it does not, you take out
> nothing and either skip this step altogether or go to the "otherwise" step prepared in advance.
>
> In program terms: the parcel is a value; the collection slip is the pattern; the names on the slip are
> new variables such as `first`, `last` and `n`; "what to do when it does not match" is written in two
> ways: `if let` simply skips the code in the braces; `let else` runs the `else` block.

```rust
// Rust — _, |, .., @, if let, let else
fn main() {
    let status = Some(2);
    if let Some(n) = status {                   // if let: run the block only when the pattern fits
        println!("got {n}");                    // got 2
    }
    let Some(n) = status else {                 // let else: when the pattern does not fit, the else block runs and
        return;                                 // must exit the function — here it ends main
    };
    let [first, .., last] = [10, 20, 30, 40];   // `..` skips what you do not need
    println!("{first} {last} {n}");             // 10 40 2 — `n` is an ordinary i32 from here on
    match n {
        digit @ 1..=9 => println!("{digit} is a single digit"),   // @: bind the value and test it at once
        10 | 11 => println!("{n} is ten or eleven"),              // |: either value fits this arm
        _ => println!("something else"),                          // _: everything the arms above missed
    }
}
```

What the Rust code above does: `let status = Some(2)` makes a value of type `Option`: a box that says "maybe
there is something, maybe there is not". Here there is, and the box holds 2. `if let Some(n) = status` means
"if `status` has the shape `Some(there is a number inside)`, take that number out, call it `n`, and run the
code in the braces". It fits, so `got 2` is printed. `let Some(n) = status else { return; };` is another way
to write it: when the pattern fits, the value inside is handed to `n` and the code goes on as normal; when
it does not fit, the `else` block runs, and that `else` block must make the program leave the function — it
cannot simply carry on (here it says `return`, which ends `main`). Past this line, `n` is an ordinary
integer and no longer a box. `let [first, .., last] = […]` is the same thing as the JavaScript destructuring
above, except that the parts you do not want are replaced by one `..` instead of being left empty one slot
at a time: `first` is 10, `last` is 40, and `10 40 2` is printed. The final `match n` shows three ways of
writing a pattern: `digit @ 1..=9` both checks "`n` is between 1 and 9 (1 and 9 included)" and gives the
value the name `digit`; `10 | 11` means that 10 or 11 both go to this arm; `_` catches every other case. `n`
is 2, so `2 is a single digit` is printed.

A pattern describes the shape of a value — a tuple, a variant of an enum, a literal (a value written
directly in the code, such as `10`), a range — and it is Rust's answer to destructuring and `switch`.
`let else` lets the code after it work with a plain value instead of an `Option`.
[Ch. 6 — Enums and Pattern Matching](ch06-enums-and-pattern-matching.md) covers the most commonly used
kinds: `|`, ranges, `_`, destructuring, `if let` and `let else`.

**Self-test 6: when the pattern does not fit, what do `if let` and `let else` each do? Without running it, guess how many lines are printed and what each one says.**

```rust
// Rust — self-test: a pattern that does not fit, with if let and with let else
fn main() {
    let scores = [Some(7), None];
    if let Some(n) = scores[0] {
        println!("first {n}");
    }
    if let Some(n) = scores[1] {
        println!("second {n}");
    }
    let Some(n) = scores[1] else {
        println!("no second score");
        return;
    };
    println!("{n}");
}
```

<details>
<summary>🔑 Solution</summary>

Only two lines are printed: first `first 7`, then `no second score`. `scores` is an array holding two
`Option`s: the first item is `Some(7)` and the second is `None`. The first `if let` fits, takes out the 7 and
calls it `n`, and prints `first 7`. The second `if let` does not fit (the second item is `None`); it simply
skips the code in its braces, prints nothing, and the program carries on. At the `let else`, the same value
still does not fit, and this time the `else` block has to run: it prints `no second score`, and then
`return` makes the program leave `main`. So the last line, `println!("{n}")`, is never reached. If you
replaced the `None` with `Some(12)`, three lines would be printed: `first 7`, `second 12` and `12`.

</details>

### Safety: `unsafe`, `as`

> **📖 Glossary**
> - **Raw pointer**: an address that only records "where the thing is in memory". The compiler does no safety checks on it for you.
> - **Dereference**: follow a reference or a pointer to the value behind it; it is written `*`.
> - **Bit**: the smallest unit of storage in a computer; it can only be 0 or 1. Numbers are written in a computer as a string of 0s and 1s, which is called binary. Eight bits can represent non-negative integers up to 255.

This group has Rust code only.

> **💡 Analogy**
> `unsafe` is like the small area in a workshop where the safety rails have been taken down: here the
> compiler no longer checks for you, and when something goes wrong it is your responsibility; everything
> outside the rails is checked as usual. `as` converting numbers is like an odometer with only 8 cells, each
> of which can show only 0 or 1: it counts up to 255 at most, and beyond that it rolls over and counts from
> 0 again, so 300 lands on 44, and it does not stop to warn you.
>
> In program terms: the place without rails is the `unsafe { … }` block, and what goes on inside it is
> fetching a value through a raw pointer; the odometer is `u8` (an integer type that holds only 8 bits);
> "rolling over and counting from 0" means keeping only the lowest 8 bits of 300 written in binary and
> dropping the part above those 8 bits, which leaves 44. This "rolling over" is called wrap around; the
> term comes back in Chapter 3 when it covers integer overflow.

```rust
// Rust — unsafe, as
fn main() {
    let big: i32 = 300;                 // a variable: the compiler rejects the literal in `300 as u8`
    let small = big as u8;              // as: convert between number types; 300 does not fit in u8
    println!("{small}");                // 44 — only the lowest 8 bits are kept
    let x = 5;
    let raw = &x as *const i32;         // as also turns a reference into a raw pointer
    let value = unsafe { *raw };        // dereferencing a raw pointer is only allowed inside unsafe
    println!("{value}");                // 5
}
```

What the Rust code above does: `big` is an `i32` (an integer type that can hold negative numbers) with the
value 300. `big as u8` converts it to `u8`. A `u8` holds at most 255, so 300 does not fit; `as` does not
report an error, it keeps only the lowest 8 bits of the number in binary and throws the rest away, that is,
it starts counting again from 0 after 255: 300 minus 256 is 44. Next, the reference to `x` (whose value is
5) is turned with `as` into a raw pointer and stored in `raw`. `*raw` means "follow this address and fetch
the value"; this operation is allowed only inside `unsafe { … }`. What it fetches is 5, and that is printed.
The comment on the first line wants to remind you: if you wrote `300 as u8` directly, the compiler would
refuse, because 300 plainly lies outside the range of `u8`; put it in a variable first and then convert, and
the compiler does not stop you.

JavaScript has no `unsafe`: the language has no way to switch its checks off. In Rust, `unsafe` marks the
few operations the compiler cannot check for you; everything else is still checked, and application code
rarely needs it. `as` converts between number types and never fails at run time: an `i32` holding `300`
becomes `44` as a `u8`, because only the lowest eight bits are kept. TypeScript's `as` only promises a
type to the compiler; Rust's `as` really converts the value. [Ch. 11 — From and Into Traits](ch11-from-and-into-traits.md)
shows safer conversions, and [Ch. 14 — Unsafe Rust and WebAssembly](ch14-unsafe-rust-and-webassembly.md) explains when `unsafe` is justified.

**Self-test 7: without running it, guess what it prints.**

```rust
// Rust — self-test: two as conversions; what does each give?
fn main() {
    let too_big: i32 = 260;
    let fits: u8 = 200;
    println!("{} {}", too_big as u8, fits as u16);
}
```

<details>
<summary>🔑 Solution</summary>

It prints `4 200`. On the left: 260 does not fit in a `u8` (which holds at most 255), `as` does not report an
error, it keeps only the lowest 8 bits, that is 260 minus 256, which leaves 4. On the right: 200 is within
the range of `u8` to begin with, and `u16` has 16 bits, more than the 8 bits of `u8`; pouring from a small
cup into a large one loses nothing, so it is still 200. Remember this difference: a conversion such as `u8`
to `u16`, where both hold only non-negative integers and you go from fewer bits to more, leaves the value as
it is; the other way round, from more bits to fewer, small numbers are fine, but a number too large to fit
loses its extra high bits, and `as` does not warn you.

</details>

### Modules and Paths: `mod`, `pub`, `use`, `crate`, `super`

> **📖 Glossary** (terms of this section)
> - **Module**: a block that groups a related piece of code together. What is inside is, by default, usable only inside the module.
> - **Path**: the "address" of something, written out level by level with `::` between the levels, for example `crate::math::add`.
> - **`export` and `import`**: the two JavaScript constructs that correspond to `pub` and `use`. `export` means "make public"; `import` means "bring in to use".

The words in this group deal with splitting the code into pieces and finding each piece again. While a
program is small, all the code can live in one file; once there is a lot of it, it has to be split into
pieces. First, how JavaScript splits it.

```js
// JavaScript — the file math.js: export makes add available to other files
export function add(a, b) {
  return a + b;
}
```

This is a file named `math.js`. It defines the function `add`, which adds two numbers; the `export` in front
says that other files may use it too.

```js
// JavaScript — the file main.js: import brings add in from math.js
import { add } from "./math.js";
console.log(add(2, 3));            // 5
```

This is another file, `main.js`. `import { add } from "./math.js"` reads as "bring `add` in from the file
`math.js`"; after that it can be called like a function of your own, and `add(2, 3)` gives 5.

> **💡 Analogy**
> An office building is divided into rooms. What is in a room can, by default, be used only by the people
> in that room; to let everyone come and take it, you put a "shared" label on it. When you look for
> something you have to give the address, for example "in through the main door of the building, second
> room on the left, the one called `math`". If you go to the same room for the same thing every day, you
> simply note down in your address book "`add` of `math`", and from then on the name is enough.
>
> In program terms: the rooms are modules (`mod`); the "shared" label is `pub`; "in through the main door"
> is `crate::`; "go back to the corridor first, then into another room" is `super::`; the entry in the
> address book is `use`.

```rust
// Rust — mod, pub, use, crate, super
mod math {                                   // mod: make a module; everything in the braces belongs to it
    pub fn add(a: i32, b: i32) -> i32 {      // pub: usable outside the module too; without pub, only inside it
        a + b
    }
}

mod shop {                                   // a second module, at the same level as math
    use crate::math::add;                    // use: give a path a short name; crate:: counts from the root of the current crate
    pub fn total() -> i32 {
        add(2, 3) + super::math::add(4, 4)   // super::: go up one level first (here to the root of the crate), then down into math
    }
}

fn main() {
    println!("{}", shop::total());           // 13 — main sits at the root of the crate like the two modules, so shop:: is enough
}
```

What the Rust code above does: `mod math { … }` makes a module named `math`; it does the job of a file in
JavaScript. The function `add` inside the module has `pub` in front of it, so it can be used outside the
module too. `shop` is another module, at the same level as `math`. The `use crate::math::add;` inside it
says "shorten the long path `crate::math::add` to the name `add`"; `crate::` means "start looking from the
root of the current crate". The root is the outermost level, and both `main` and the two modules live at
that level. So the next line can simply say `add(2, 3)`. The `super::math::add(4, 4)` on the same line has
no short name; instead the path is written out in full: `super::` means "go back up one level first", here
back to the root, and then into `math` to find `add`. Each half is worked out once: 5 and 8, which add up
to 13. `main` itself lives at the root too, so when it looks for `shop` it can simply write `shop::total()`.

JavaScript keeps code in separate files; Rust uses modules, and one file can hold several modules, with
modules nested inside modules. `mod` makes a module; `use` only copies a shortcut: it makes nothing itself,
and it does not make anything public for you — to let something be used outside the module, you still need
`pub`. [Ch. 8 — Crates and Modules](ch08-crates-and-modules.md) explains how to move a module into a file
of its own, and the three places a path can start.

### Async: `async`, `await`

> **📖 Glossary** (terms of this section)
> - **Async**: after starting something, not standing still waiting for it; the result is dealt with once it is there.
> - **Promise**: JavaScript's ticket for "a result that comes later".
> - **Future**: Rust's "order slip" (the analogy below says more): it stands for something whose result comes later, but a slip by itself makes nobody do the work; it only starts once somebody comes along to push it.
> - **Runtime / executor**: the service counter in charge of pushing orders along, constantly driving async tasks forward. Rust's standard library does not come with one; the usual choice is the `tokio` crate.

Some things take time: fetching a piece of data from the web, reading a very large file. While it waits, the
program should do other work; that is called async. The Rust code in this section looks very much like the
JavaScript, with only two differences, which come after the example. First, JavaScript.

```js
// JavaScript — inside an async function you can await: wait for the result, then go on
function fetchPrice() {
  return Promise.resolve(42);         // make a Promise that has its result right away, 42
}

async function showTotal() {
  const price = await fetchPrice();   // await: wait for fetchPrice's result, then go on
  console.log(`total ${price}`);
}

showTotal();                          // total 42
```

The moment `showTotal()` is called, its body starts running: `await fetchPrice()` waits for the promise's
result, hands it to `price`, and the function goes on to print `total 42`.

> **💡 Analogy**
> After you order at a fast-food counter, the clerk hands you an order slip. You do not have to stand at
> the window waiting; you can go and find a seat, and when your number is called you take the slip and
> collect your food. `await` is "stand here with the slip and wait; once it is ready, go on".
>
> In program terms: the order slip is Rust's Future (its JavaScript counterpart is called a Promise);
> `await` is the point where the result is waited for. In JavaScript the clerk gets the order moving on
> their own; in Rust the slip does not buzz on its own — there has to be a service counter that pushes
> orders (the executor) and keeps asking "done yet?" before anything moves forward.

```rust
// Rust — async, await: first just get to know the syntax. This block is only for comparison and cannot run on its own; the reason comes after the code
async fn fetch_price() -> u32 {
    42
}

async fn show_total() {
    let price = fetch_price().await;    // .await: wait for the result. Compared with JavaScript, there is an extra dot
    println!("total {price}");
}
```

Compare this Rust code line by line with the JavaScript before it. `async fn` matches `async function`; both
say "inside this function it is possible to stop and wait". `fetch_price` says it returns a `u32` (a type
that holds only non-negative whole numbers), but what it really hands back is not a `u32` — it is a Future,
an order slip that says "a `u32` will be given to you in the future". `fetch_price().await` matches
`await fetchPrice()`: the meaning is the same, there is just an extra dot, written `.await`; read it as "the
slip before the dot — I want to wait for its result".

That is the first difference: the extra dot in the way it is written. The second difference is the reason
this code cannot run on its own. In JavaScript, the moment `showTotal()` is called, the body of the function
starts running; the clerk gets the order moving on their own. In Rust, calling `show_total()` only makes an
order slip; not one step of the function body has run. To make it run, the slip has to be handed to an
executor, such as the `tokio` crate. Do it the way the start of Chapter 13.1 shows: add that line of
dependency to `Cargo.toml`, make `main` async too (a line `#[tokio::main]` above `main`, and `async` in
front of `fn`), and inside it write `show_total().await;`. Run that, and it prints:

```text
total 42
```

One more rule you can learn right now: `.await` may only be written inside an `async` function (or inside a
small block written `async { … }`). [Ch. 13.1 — Async Programming: Promises vs Futures](ch13-1-promises-vs-futures.md)
teaches all of this from the beginning.

### Easily Confused Pairs

Three pairs of words mean something similar and are the easiest to mix up when you are starting out: `let`
and `const`, `String` and `&str`, `mod` and `use`. The program below uses all three pairs.

```rust
// Rust — three easily confused pairs: let and const, String and &str, mod and use
mod menu {                                    // mod: make a module (a box that holds code)
    pub fn price(dish: &str) -> i32 {         // &str: borrowed text; the function only reads it and does not take it
        match dish {
            "noodles" => 12,
            _ => 8,
        }
    }
}

fn main() {
    use crate::menu::price;                   // use: give something that already exists a short name; it makes nothing new
    const TAX: i32 = 1;                       // const: a value fixed at compile time; the type must be written
    let mut dish = String::from("noodles");   // String: text that owns a space of its own and can grow and shrink
    println!("{}", price(&dish) + TAX);       // 13
    dish.push_str(" soup");                   // a String can change: append a few characters
    println!("{dish} {}", price("rice") + TAX);   // noodles soup 9
}
```

What the Rust code above does: `mod menu { … }` makes a module with just one function inside it, `price`:
when the dish is `"noodles"` it returns 12; every other dish returns 8. In `main`, `use` first gives `price`
a short name. Then `const TAX: i32 = 1` makes the constant `TAX` with the value 1, and
`let mut dish = String::from("noodles")` makes a piece of changeable text, `dish`. `price(&dish) + TAX` is
12 plus 1, and 13 is printed. Then `dish.push_str(" soup")` appends `" soup"` to that text, and `dish`
becomes `"noodles soup"`. Finally it is worked out once more: `price("rice")` is 8, plus 1 makes 9, so
`noodles soup 9` is printed.

**`let` and `const`.** Both give a value a name; the difference is when the value is fixed. The value of a
`let` only exists when the program reaches that line, and the variables you use every day are all `let`s;
JavaScript's `const`, moved over to Rust, corresponds most closely to a `let` without `mut`. The value of a
`const` has to be something the compiler can work out at compile time, so its type must be written out, and
it can never change afterwards.

**`String` and `&str`.** Both are "a piece of text". A `String` owns a space of its own; you may add or
remove characters as you like, and `dish.push_str(…)` is changing it. A `&str` is "text borrowed to look at": it points at a piece of text that already exists and does not change it. A quoted `"rice"` is a `&str`;
`&dish` is a reference to a `String`, and when it is passed to a function Rust automatically treats it as a
`&str`. When a function only reads the text (like `price`), write the parameter as `&str`, and both kinds
can be passed in.

**`mod` and `use`.** `mod` makes a module; `use` gives something that already exists a short name. A module
can be made with `mod` only once; make it twice and the compiler reports `E0428` (defined multiple times:
the name is defined more than once). A `use` can be written inside a function (as above), and it then has
effect only inside that function.

### Common Mistakes

Of the words in this chapter, two cause the most trouble when you are starting out: `mut`, and the
condition after `if`.

**Mistake 1: wanting to change a value but forgetting `mut`.**

```rust,ignore
// Rust — ❌ wanting to add a name to the list, but forgetting mut
fn main() {
    let names = Vec::new();
    names.push(String::from("Ada"));
    println!("{}", names.len());
}
```

```text
error[E0596]: cannot borrow `names` as mutable, as it is not declared as mutable
 --> src/main.rs:4:5
  |
4 |     names.push(String::from("Ada"));
  |     ^^^^^ cannot borrow as mutable
  |
help: consider changing this to be mutable
  |
3 |     let mut names = Vec::new();
  |         +++
```

Why it goes wrong: `let names = Vec::new()` makes an immutable variable. Immutable means "it cannot be
reassigned, and its contents cannot be changed either", and `push`, which adds something inside, is exactly
"changing the contents". In JavaScript an array made with `const` can still be `push`ed to, so people
coming from JavaScript slip up here easily.

You do not need to read the whole message; look at two places only. The first is the end of the line the
arrow points at: ``cannot borrow as mutable``, which says exactly "you want to change it, but this variable
is not allowed to change". The second is more useful: the line under `help:` is the corrected version, with
`mut` added after `let`, and the plus signs underneath mark what was added. Change it that way:

```rust
// Rust — ✅ to change it, write mut after let
fn main() {
    let mut names = Vec::new();
    names.push(String::from("Ada"));
    println!("{}", names.len());          // 1
}
```

From now on, whenever you see `E0596` (or its sibling `E0384`, "cannot assign twice to immutable
variable"), first look for the `let` that is missing `mut`.

**Mistake 2: using a number directly as the condition of `if`, as in JavaScript.**

```rust,ignore
// Rust — ❌ using a number directly as a condition, as in JavaScript
fn main() {
    let items = 2;
    if items {
        println!("not empty");
    }
}
```

```text
error[E0308]: mismatched types
 --> src/main.rs:4:8
  |
4 |     if items {
  |        ^^^^^ expected `bool`, found integer
```

Why it goes wrong: in JavaScript, `if (items) { … }` is a common thing to write, and any number other than 0
counts as "true". Rust has none of this: what follows `if` must be a test whose result is only `true` or
`false`. In this code `items` is 2, an integer, not a `bool`, so the compiler stops.

Look only at the line behind the arrow: ``expected `bool`, found integer`` — a `bool` was wanted, an integer
was given. This time the compiler does not offer a corrected version; you have to write the condition as a
test yourself. To say "the list is not empty", write `items > 0`:

```rust
// Rust — ✅ the condition written as an explicit test
fn main() {
    let items = 2;
    if items > 0 {
        println!("not empty");            // not empty
    }
}
```

The condition of a `while` follows the same rule.

### Going Deeper: `self` and `Self`

`self` and `Self` differ only in capitalization, yet their meanings are completely different: one is a
value, the other a type. They have turned up several times in this chapter; here they are explained
together.

> **💡 Analogy**
> On a TV remote control every button controls only "this one in your hand": pressing volume-up changes
> the volume of this set. "This one" is `self`. On the back of the remote there is also a line saying
> "suitable for model so-and-so", which talks about "which kind", not "which one". That "model so-and-so"
> is `Self`: it is the name of a type, not any one particular TV set.
>
> In program terms: the TV in your hand is the value in front of the dot when a method is called, written
> `self`; the model is the type the `impl` block is for, written `Self`. `self` is a value; `Self` is a
> type.

```rust
// Rust — self is "this one value", Self is "this one type"
struct Score {
    points: u32,
}

trait Doubled {
    fn doubled(&self) -> Self;             // written in a trait: Self is "the type this trait is implemented for"
}

impl Score {
    // fn new(points: u32) -> self { Self { points: points } }   // ❌ error[E0573]: expected type, found module `self` (`self` is not a type; write `Self` here)
    fn new(points: u32) -> Self {          // written in an impl: Self is simply the type this impl block is for, here Score
        Self { points: points }            // the same as writing `Score { points: points }`
    }
}

impl Doubled for Score {
    fn doubled(&self) -> Self {            // in this impl block, Self is still Score
        Self { points: self.points * 2 }   // self.points: the points of this very Score
    }
}

fn main() {
    let first = Score::new(21);
    let second = first.doubled();
    println!("{} {}", first.points, second.points);   // 21 42
}
```

What the Rust code above does: `Score` is a struct with just one field, `points` (the score). `Score::new(21)`
makes a `Score` with 21 points and gives it to `first`. `first.doubled()` returns another `Score` whose
points are twice those of `first`, that is 42; `first` itself does not change. So `21 42` is printed.

Now the two words, one at a time.

**`self` is a value, and it can only be the first parameter of a method.** It is "the value in front of the
dot": when `first.doubled()` is called, `self` is `first`. You do not pass it in yourself: you write
`first.doubled()`, not `first.doubled(first)`. The `&` and `&mut` in front of it mean what they mean for any
parameter: `&self` borrows the value to read it, `&mut self` borrows it to change it; plain `self` takes the
whole value (that is Chapter 7's subject).

**`Self` is a type, and inside an `impl` block it is shorthand for "who this block is for".** In
`impl Score { … }`, `Self` is `Score`: `-> Self` is the same as `-> Score`, and `Self { points: points }`
is the same as `Score { points: points }`. Inside the same `impl` block you can also write `Self::new(21)`,
the same as `Score::new(21)`. But away from `impl` blocks and traits (in `main`, for example), `Self` has
no meaning, and you can only write `Score`.

**Inside a trait, `Self` cannot be replaced by a concrete name.** `trait Doubled` is a list of abilities,
and it only says "there has to be a `doubled`, and it returns a `Self` too". Whoever implements it is who
`Self` is: here it is `Score`. If `Doubled` is then implemented for another struct, `Self` in that `impl`
block is that struct. When you write a trait you do not yet know who will use it later, so `Self` is the
only thing you can write.

**Whether there is a `self` also decides how the function is called.** When the first parameter is `self`
(a `&self` or `&mut self` counts too), you call it with a dot, as in `first.doubled()`. When the first
parameter is not `self`, as with `new`, you write `Score::new(21)`: the type name, two colons, the function
name. Such a function is called an associated function.

Finally, a spot where it is easy to go wrong. When you write the lowercase `self` where a type is wanted
instead of `Self`, the compiler reports `E0573`, and it can tell what you meant: it first says
``expected type, found module `self` `` (a type was wanted, `self` was found), then adds
``a self type with a similar name exists (notice the capitalization)`` (there is a type that differs only
in capitalization: note the capital letter), and then gives you the corrected line. From now on, when you
see `E0573`, look first at "what was found": when it says ``module `self` ``, change `self` to `Self`.

One more small warning, so that you do not take two things for one: the `self::` at the start of a path
(lowercase, followed by two colons) has nothing to do with the `self` parameter here; it means "the module
you are in right now", and Chapter 8 covers it.

One sentence to remember it by: lowercase `self` is "this one", a value; capital `Self` is "this kind", a
type.

### Quick Reference: JavaScript Keywords and Their Rust Equivalents

The left column is the JavaScript way of writing it, the middle column the Rust equivalent, and the right
column what changes when you switch.

| JavaScript | Rust | What changes |
|:---|:---|:---|
| `function add(a, b) {}` | `fn add(a: i32, b: i32) -> i32 {}` | parameter and return types are written out |
| `class User {}` | `struct User {}` + `impl User {}` | data and methods are separate items |
| `extends` | traits and composition | no inheritance: share behaviour with a trait, or embed one struct in another |
| `this` | `self` | the first parameter of a method: `&self` to read, `&mut self` to change |
| `typeof x` | — | a value's type is fixed at compile time, so there is nothing to ask at run time |
| `x instanceof Circle` | `match` on an enum | a value that can be several things is an enum; `match` tells the variants apart |
| `import { add } from "./math.js"` | `use crate::math::add;` | a path starts at the root of the current crate (`crate::`) or at another crate's name |
| `export` | `pub` | items are private to their module unless marked `pub` |
| `switch` / `case` | `match` | no fall-through, and the compiler checks that every case is handled |
| `throw` | `Result` / `panic!` | an expected failure is a return value; `panic!` is for bugs only |
| `try` / `catch` | `Result` + `?` | errors travel through return values; `?` hands them to the caller |
| `async` / `await` | `async` / `.await` | the same idea; `.await` is written with a dot |
| `null` / `undefined` | `Option<T>` | "no value" is the variant `None`, not a value that can turn up anywhere |
| `let` / `const` | `let mut` / `let` | a binding cannot change unless you write `mut`; `const` is a value fixed at compile time |

***
