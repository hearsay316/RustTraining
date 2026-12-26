## Ownership and Borrowing

> **What you'll learn:** why `let other = cart` makes `cart` unusable (JavaScript copies the reference instead),
> the three ownership rules, `Copy` types versus types that move, borrowing a value with `&` and `&mut`,
> the two borrowing rules, slices, and how ownership replaces garbage collection.
>
> **Difficulty:** 🟡 Intermediate

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Ownership**: in Rust, every value has exactly one owner. The owner has the say: only the owner
>   decides when a value is no longer needed and can be thrown away.
> - **Move**: changing who owns a value. Once the previous owner has handed it over, it cannot use the
>   value any more.
> - **Borrow**: using a value without touching its ownership — you only borrow it from the owner for a
>   while. It has to be returned afterwards, and the thing still belongs to the owner.
> - **Reference**: a signpost that says "the thing is over there"; it is not the thing itself. In
>   JavaScript, a variable that holds an object or an array holds just such a signpost.
> - **Slice**: in Rust, a "borrowed view of one stretch" of a sequence. It copies nothing; it points
>   straight at a contiguous run of the values. Chapter 5 covered it.
> - **Garbage collection**: the cleaner inside the JavaScript engine (the program that runs JavaScript
>   code). Every now and then it makes its rounds, and when it finds a value nobody uses any more, it
>   takes back the memory. The program that does this job is called the garbage collector.
> - **`Copy`**: the class of small things in Rust that can simply be photocopied, such as numbers and
>   booleans (`true` / `false`).
> - **Compiler**: the program that translates the code you write into instructions a computer can
>   execute. Rust's compiler is strict: before translating, it checks whether the code breaks any rules.
> - **Memory**: where a program keeps its data while it runs; think of it as a row of numbered lockers.

This is the chapter where Rust stops looking like a stricter JavaScript. Everything here is about one
question: who owns a value, and who is allowed to touch it? JavaScript almost never makes you ask that
question because its engine cleans up behind you. Rust has no engine doing that, so the rules are
explicit — and the compiler checks them before your program ever runs.

First, an analogy.

> **💡 Analogy**
> JavaScript's way is like "one tool shed that everyone shares". Whoever needs the hammer takes a slip of
> paper that says "the hammer is in locker 3". The slip can be photocopied many times, one copy per
> person, and anyone who holds a slip may use the hammer — and even change it. The tool shed also has a
> caretaker who makes the rounds regularly, and when a tool has no slip pointing at it any more, the
> caretaker takes it away.
>
> Rust's way is like a "tool register". Every tool has exactly one person in charge, whose name is
> written on it. Somebody else who wants to use it either has that person hand the tool over (ownership
> moves) or borrows it from that person for a while (a borrow), and it must be returned after use.
>
> In program terms: the slips (the signposts mentioned above) are references; the caretaker of the tool
> shed is the garbage collector; "handing it over" is a move; "borrowing it for a while" is a borrow.

### JavaScript's Model: Shared References

In JavaScript, an object or an array lives somewhere in memory and every variable holds a reference to it.
Assigning a variable copies the reference, never the thing itself.

```js
// JavaScript — objects and arrays are shared by reference
const cart = ["apple", "bread"];
const other = cart;            // copies the reference, not the array
other.push("milk");
console.log(cart);              // ["apple", "bread", "milk"] — the same array

function take(items) {
  items.push("pear");           // the caller's array changes
}
take(cart);
console.log(cart.length);       // 4
```

Nothing is ever "used up". Any number of variables can point at the same object and all of them may
change it. When the last reference disappears, the garbage collector reclaims the memory.

```js
// JavaScript — copying is explicit
const cart = ["apple", "bread"];
const copy = [...cart];         // a new array with the same items
copy.push("milk");
console.log(cart.length);        // 2 — unchanged
```

### Rust's Model: One Owner

In Rust, every value has exactly one owner at a time: the variable that holds it. Assigning the
variable to another one hands the value over. This is called a **move**.

```rust
// Rust — a value has exactly one owner
fn main() {
    let cart = vec!["apple", "bread"];
    let other = cart;             // the Vec is MOVED: `other` owns it now
    // println!("{:?}", cart);    // ❌ error[E0382]: borrow of moved value: `cart`
    println!("{:?}", other);      // ["apple", "bread"]
}
```

What the Rust code above does: `vec![...]` builds a `Vec` (Rust's growable list, from Chapter 5) and
hands it to the variable `cart`. `let other = cart` moves the ownership of that `Vec` from `cart` to
`other`. When `cart` is used again afterwards, the compiler reports `E0382`, which means "you used a
value that has already been moved" — that is why that line has to stay commented out.

Nothing was copied. The same memory is now owned by `other`, and the compiler refuses any further use
of `cart`, because allowing two owners would bring back the shared-mutation problem you just saw in
JavaScript. If you do want an independent copy, ask for one.

```rust
// Rust — clone() makes an independent copy
fn main() {
    let cart = vec![String::from("apple"), String::from("bread")];
    let copy = cart.clone();       // a new Vec with equal contents
    println!("{} {}", cart.len(), copy.len());   // 2 2 — both are still usable
}
```

`.clone()` copies the whole `Vec`, which gives you a new `Vec` of its own. After the copy both variables
are usable, and each has its own data.

### The Three Ownership Rules

1. Each value in Rust has a single owner.
2. When the owner goes out of scope, the value is dropped (its memory is freed).
3. Assignment, passing a function argument and returning a value all move ownership.

Moving into a function works exactly like moving into a variable:

```rust
// Rust — passing a value moves it
fn take(items: Vec<String>) {
    println!("took {} items", items.len());
}   // `items` is dropped here: the Vec is freed

fn main() {
    let names = vec![String::from("Ada"), String::from("Grace")];
    take(names);                  // the Vec moves into `take`
    // take(names);               // ❌ error[E0382]: use of moved value: `names`
}
```

> **💡 Analogy**
> Passing a value to a function that "takes the thing away" is like giving a book to somebody: once the
> book is in their hands, they may get rid of it when they have read it. So after giving it away you no
> longer have the book, and you cannot give it away a second time.
>
> In program terms: `take` asks for the `Vec` itself, not a borrow; `items` goes out of scope when
> `take` ends and the `Vec` is dropped; so a second `take(names)` has nothing left to pass, and the
> compiler reports `E0382`.

### `Copy` Types: The Exceptions

Small values that are nothing but bytes — integers, floats, booleans, characters — are copied instead
of moved, because copying them is as cheap as copying a reference.

```rust
// Rust — integers are Copy
fn main() {
    let count = 3;
    let also_count = count;       // i32 is Copy: both variables hold a 3
    println!("{count} {also_count}");   // 3 3

    let point = (1.5, 2.5);       // a tuple of Copy values is Copy too
    let same = point;
    println!("{point:?} {same:?}");     // (1.5, 2.5) (1.5, 2.5)
}
```

`String`, `Vec`, `HashMap` and your own structs are **not** `Copy` by default: the first three own memory
on the heap, so they are moved, and a struct of your own is copied automatically only when you mark it
`Copy` explicitly (the Going Deeper section below shows how). The rule of thumb: if a type manages
memory of its own, assigning it moves it.

### Return Values and Struct Fields Move Too

The words "returning a value from a function" in rule 3 deserve a look of their own: a value returned
from a function, or put into a struct, is moved as well.

```js
// JavaScript — a function hands an array out, and whoever gets it can keep changing it
function makeCart() {
  const cart = ["apple", "bread"];
  return cart;
}

const mine = makeCart();
mine.push("milk");
console.log(mine);             // [ 'apple', 'bread', 'milk' ]
```

```rust
// Rust — returning a value hands ownership out; putting it into a struct hands ownership in
fn make_cart() -> Vec<String> {
    let cart = vec![String::from("apple"), String::from("bread")];
    cart                              // no semicolon: hands `cart` out
}

struct Order {
    items: Vec<String>,
}

fn main() {
    let mine = make_cart();          // `mine` owns it now
    println!("{:?}", mine);          // ["apple", "bread"]

    let items = vec![String::from("milk")];
    let order = Order { items };     // the ownership of `items` moves into `order`
    // println!("{:?}", items);      // ❌ error[E0382]: borrow of moved value: `items` (printing borrows it, but it has been moved)
    println!("{:?}", order.items);   // ["milk"]
}
```

What the Rust code above does: two things. First, the last line of `make_cart` is `cart` without a
semicolon, which means "hand this value out"; so the local variable `cart` inside the function gives
its ownership to the caller, and `mine` receives the whole list. Second, `Order { items }` moves `items`
into the struct `order`, and from then on the data belongs to `order`. Here `Order { items }` is short
for `Order { items: items }`: when the field name and the variable name are the same, you write it
once. Using `items` directly after the move is an `E0382`; to see the list, write `order.items`.

> **💡 Analogy**
> A function returning a value is like a courier delivering a parcel to your door: once the parcel is in
> your hands, the courier's hands are empty, and the parcel cannot be "delivered again". Putting
> something into a struct is like locking a tool into a toolbox: from then on, you have to open the
> toolbox to use it.
>
> In program terms: `cart` in `make_cart` is the parcel in the courier's hands, and `return` (here: the
> last line without a semicolon) is the delivery; `order` is the toolbox, and `order.items` is opening
> the toolbox to use the tool.

***

## Borrowing

Moving a value every time a function needs to look at it would be exhausting: the caller would lose the
value. The way out is **borrowing** it instead — taking a **reference**.

> **💡 Analogy**
> You have a very thick dictionary, and the person at the next desk wants to look up a word. They do not
> need to carry the dictionary home (a move of ownership); they only have to say "let me borrow it for a
> moment". You pass the dictionary over, they look the word up and give it back — from beginning to end,
> the dictionary is yours.
>
> In program terms: the dictionary is the value; the act of passing it over is the borrow, written `&`;
> the signpost that gets passed is the reference. `&` is read as "a reference to", so `&names` is read
> as "a reference to `names`".

### References: Borrowing a Value

A reference is written with `&`. The function that receives it does not own the value; it may only
use it for as long as the owner lets it.

```rust
// Rust — & borrows a value; the owner keeps it
fn total_length(names: &[String]) -> usize {
    let mut total = 0;
    for name in names {
        total += name.len();
    }
    total
}

fn main() {
    let names = vec![String::from("Ada"), String::from("Grace")];
    let total = total_length(&names);      // borrow the Vec
    println!("{total} {}", names.len());   // 8 2 — `names` is still ours
}
```

`&[String]` is a reference to a slice — a view of the whole list — and `&names` borrows the whole `Vec`
as such a view. The function cannot take ownership, so the caller still has the list afterwards.

### The Borrowing Rules

> **📖 Glossary** (terms of this section)
> - **Shared reference (`&T`)**: a reference that can only be used for reading. Any number of people can
>   hold one at the same time, because nobody who holds one changes the value.
> - **Mutable reference (`&mut T`)**: a reference through which the value can be changed. Only one
>   person can hold it at a time.

Two rules, both checked at compile time:

- At any time you may have **any number of shared references** (`&T`) **or exactly one mutable
  reference** (`&mut T`), never both.
- A reference may never outlive the value it points to.

In plain words: **any number of people can borrow for reading at the same time, but only one person at
a time can borrow for writing.**

The first rule is the fix for shared mutation. While someone is reading through a reference, nobody
else may change the value under them.

```rust
// Rust — shared references exclude a mutable one
fn main() {
    let mut scores = vec![10, 20, 30];

    let first = &scores[0];       // shared reference: reading only
    let second = &scores[1];      // another shared reference: fine
    // let last = &mut scores[2]; // ❌ error[E0502]: cannot borrow `scores` as mutable because it is also borrowed as immutable
    println!("{first} {second}"); // 10 20 — both shared references end with their last use

    let last = &mut scores[2];    // ✅ nothing else borrows `scores` now
    *last += 5;
    println!("{last}");           // 35
}
```

The `*` in `*last += 5` means "the value behind the reference". You need it to change the value
through a reference; the next line reads it for printing without `*`.

A borrow ends at its **last use**, not at the end of the block. That is why the code above is fine:
`first` and `second` are used for the last time in the `println!`, and the mutable reference is
created after that.

The same rule appears in its most famous form when you hold a reference into a `Vec` and then try to
grow the `Vec`, which may have to move its elements to new memory:

```rust
// Rust — a reference into a Vec blocks a push
fn main() {
    let mut numbers = vec![1, 2, 3];
    let first = &numbers[0];
    // numbers.push(4);           // ❌ error[E0502]: cannot borrow `numbers` as mutable because it is also borrowed as immutable
    println!("{first}");          // 1
    numbers.push(4);              // ✅ `first` is no longer used
    println!("{:?}", numbers);    // [1, 2, 3, 4]
}
```

In JavaScript the equivalent is allowed, and nothing goes wrong: the engine keeps every reference
valid when it moves the elements. Without a garbage collector this is how a program ends up with a
pointer to memory that was just freed — the kind of error this rule rules out before the program runs.

### Mutable References

A function that should change its argument takes `&mut`. There is still only one owner; the function
is allowed to write through the reference for a while.

```rust
// Rust — &mut borrows a value for writing
fn add_item(cart: &mut Vec<String>, item: &str) {
    cart.push(item.to_string());
}

fn main() {
    let mut cart = vec![String::from("apple")];
    add_item(&mut cart, "bread");
    add_item(&mut cart, "milk");
    println!("{:?}", cart);       // ["apple", "bread", "milk"]
}
```

`let mut` on the owner is required: borrowing something for writing makes no sense if the owner promised
not to change it.

### Example: Swapping Two Items

Now put the pieces together: write a function that swaps two items of a list. The function has to
**change** the list it is given, so it has to take a mutable reference.

```js
// JavaScript — swapping two items of an array
function swap(list, i, j) {
  [list[i], list[j]] = [list[j], list[i]];
}

const scores = [10, 20, 30];
swap(scores, 0, 2);
console.log(scores);           // [ 30, 20, 10 ]
```

```rust
// Rust — a function that changes the list borrows a mutable reference
fn swap(list: &mut [i32], i: usize, j: usize) {
    let temp = list[i];
    list[i] = list[j];
    list[j] = temp;
}

fn main() {
    let mut scores = [10, 20, 30];
    swap(&mut scores, 0, 2);
    println!("{scores:?}");       // [30, 20, 10]
}
```

What the Rust code above does: the parameter `list: &mut [i32]` is "a mutable reference to a slice",
that is, "a run of integers borrowed for changing". `let temp = list[i]` saves item `i` first; then
`list[i] = list[j]` overwrites item `i` with item `j`; finally `list[j] = temp` puts the saved value
into item `j`. At the call, `&mut scores` means "borrow `scores` so that it can be changed"; that is
why `scores` itself has to be declared with `let mut`.

Rust can swap in one line as well: the list has a `swap(i, j)` method of its own, and the destructuring
assignment of the JavaScript version, `[list[i], list[j]] = [list[j], list[i]]`, compiles in Rust too.
The temporary variable `temp` is used here to write the swap out step by step, so that you can see
what happens. Note also that this function only changes existing elements and adds or removes none, so
borrowing a slice is enough; `add_item` earlier adds items to the list, which is why it needs to borrow
the whole `Vec`.

This borrows one list at a time. If a function has to change two different variables at once, it can
take two mutable references, one for each; they do not get in each other's way, because they come from
two different owners.

### Slices: Borrowing Part of a Collection

JavaScript's `slice()` copies part of an array into a new array. A Rust slice borrows a stretch of
elements without copying anything.

```js
// JavaScript — slice() returns a new array
const numbers = [10, 20, 30, 40];
const part = numbers.slice(1, 3);   // [20, 30]
console.log(part.length);            // 2
```

```rust
// Rust — a slice is a borrowed view: no copy
fn sum(slice: &[i32]) -> i32 {
    let mut total = 0;
    for n in slice {
        total += n;
    }
    total
}

fn main() {
    let numbers = [10, 20, 30, 40];
    println!("{}", sum(&numbers));          // 100 — the whole array
    println!("{}", sum(&numbers[1..3]));   // 50 — the elements at indexes 1 and 2
    let v = vec![5, 6];
    println!("{}", sum(&v));                // 11 — a Vec can be borrowed as a slice too
}
```

A function that takes `&[T]` accepts an array and a `Vec` alike, which makes slices the preferred
parameter type for "a sequence of values" — the same job `Array.from()` or rest parameters do in
JavaScript, without any allocation.

***

## Memory Management: Garbage Collection vs Ownership

> **📖 Glossary** (terms of this section)
> - **Trait**: a list of abilities that says "what a type can do". When a type implements a trait, it
>   can do what is on the list. Chapter 10 explains traits in detail.
> - **`Drop`**: a list of abilities with a single entry: what to do when the owner of a value goes out
>   of scope and the value is about to be dropped. Implementing `Drop` for a type means writing down
>   how it is to tidy up after itself.
> - **`finally`**: in JavaScript, the block that follows `try`; it always runs, whether what came
>   before went well or not.

JavaScript's engine watches every object and frees it once nothing references it. You never think about
it, and you also never know exactly when it happens — a garbage-collection pause can hit in the middle
of an animation frame.

```js
// JavaScript — the engine frees memory nobody references
function load() {
  const big = new Array(1_000_000).fill(0);
  return big.length;
}
console.log(load());   // the array becomes garbage once `load` returns
```

Rust frees a value at the moment its owner goes out of scope. There is no pause to wait for, and
nothing to keep alive by accident (Chapter 7.1 covers one exception: values that reference each other
in a ring through `Rc`).

```rust
// Rust — the owner's scope decides when memory is freed
struct TempFile {
    name: String,
}

impl Drop for TempFile {
    fn drop(&mut self) {
        println!("closing {}", self.name);   // runs when the owner goes out of scope
    }
}

fn main() {
    let file = TempFile { name: String::from("notes.txt") };
    println!("using {}", file.name);
}   // `file` is dropped here: `drop` runs, then the memory is freed
```

`Drop` is a trait with one method that Rust calls for you. It replaces the `finally` block you write in
JavaScript to close a file or a database connection: the cleanup happens exactly when the owner
disappears, and it cannot be forgotten.

```js
// JavaScript — closing resources is manual
const file = openFile("notes.txt");
try {
  console.log(file.read());
} finally {
  file.close();   // you must remember this
}
```

### Reading Borrow-Checker Errors

> **📖 Glossary** (terms of this section)
> - **Borrow checker**: the part of the compiler that checks the borrowing rules. The errors in this
>   chapter all come from it.

Two errors cover most of what you will meet in your first week. `E0382` — using a value after it was
moved — means you have to borrow it (`&`) or copy it (`.clone()`). `E0502` — two ways of borrowing at
once — means you are still holding a reference you no longer need.

```text
error[E0382]: borrow of moved value: `cart`
 --> src/main.rs:5:22
  |
3 |     let cart = vec!["apple", "bread"];
  |         ---- move occurs because `cart` has type `Vec<&str>`, which does not implement the `Copy` trait
4 |     let other = cart;
  |                ---- value moved here
5 |     println!("{:?}", cart);
  |                      ^^^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
4 |     let other = cart.clone();
  |                    ++++++++
```

You do not need to read the whole message; look only at the arrows and the lines. The `-->` at the top points at line 5: that is where the error
is. The `----` under `cart` on line 4 says `value moved here`, which tells you where the value was
moved; the `^^^^` under `cart` on line 5 says `value borrowed here after move`, which tells you where
it was used again after the move.

### Common Mistakes

Almost every error in this chapter comes from one of the two situations below.

**Mistake 1: wanting to use a value again after handing it to a function.**

```rust,ignore
// Rust — ❌ by the second call to `wrap`, `name` is gone
fn wrap(label: String) -> String {
    format!("[{}]", label)
}

fn main() {
    let name = String::from("Ada");
    println!("{}", wrap(name));
    println!("{}", wrap(name));
}
```

```text
error[E0382]: use of moved value: `name`
 --> src/main.rs:9:25
  |
7 |     let name = String::from("Ada");
  |         ---- move occurs because `name` has type `String`, which does not implement the `Copy` trait
8 |     println!("{}", wrap(name));
  |                         ---- value moved here
9 |     println!("{}", wrap(name));
  |                         ^^^^ value used here after move
  |
note: consider changing this parameter type in function `wrap` to borrow instead if owning the value isn't necessary
 --> src/main.rs:2:16
  |
2 | fn wrap(label: String) -> String {
  |    ----        ^^^^^^ this parameter takes ownership of the value
  |    |
  |    in this function
help: consider cloning the value if the performance cost is acceptable
  |
8 |     println!("{}", wrap(name.clone()));
  |                             ++++++++
```

The arrows say it clearly: line 8 hands `name` to `wrap` (`value moved here`), and line 9 tries to use
it again (`value used here after move`; the `-->` at the top points at this line too). The compiler
adds a hint as well: if the function does not necessarily need to own the value, change the parameter
to a borrow.

```rust
// Rust — ✅ read without taking: the parameter becomes a borrow
fn wrap(label: &str) -> String {
    format!("[{}]", label)
}

fn main() {
    let name = String::from("Ada");
    println!("{}", wrap(&name));    // [Ada]
    println!("{}", wrap(&name));    // [Ada] — `name` is still there
}
```

`wrap` only puts the text inside a pair of brackets; it does not need to own it at all, so the
parameter changes from `String` to `&str` (a borrowed piece of text). At the call you write `&name`;
the function uses it, and `name` stays with the caller.

**Mistake 2: changing a list while looping over it.**

```rust,ignore
// Rust — ❌ adding items while looping over the list
fn main() {
    let mut numbers = vec![1, 2, 3];
    for n in &numbers {
        if *n == 2 {
            numbers.push(20);
        }
    }
    println!("{numbers:?}");
}
```

```text
error[E0502]: cannot borrow `numbers` as mutable because it is also borrowed as immutable
 --> src/main.rs:6:13
  |
4 |       for n in &numbers {
  |       -        --------
  |       |        |
  |       |        immutable borrow occurs here
  |  _____|        immutable borrow later used here
  | |
5 | |         if *n == 2 {
6 | |             numbers.push(20);
  | |             ^^^^^^^^^^^^^^^^ mutable borrow occurs here
7 | |         }
8 | |     }
  | |_____- this for loop borrows `numbers` immutably, preventing mutation within its body
  |
  = help: consider using an index-based loop instead, or collecting modifications into a separate collection
```

`for n in &numbers` borrows the list for reading during the whole loop; the `push` in the loop body
has to borrow it for writing at the same time — the two borrows collide. The last `help` line of the
compiler offers two ways out: use an index-based loop instead, or first collect the items to add in a
separate list. Here is the second way, adding them once the loop is over:

```rust
// Rust — ✅ note the items down first, add them after the loop
fn main() {
    let mut numbers = vec![1, 2, 3];
    let mut extra = Vec::new();         // note down what to add in another list first
    for n in &numbers {
        if *n == 2 {
            extra.push(20);
        }
    }
    numbers.extend(extra);              // the loop is over: now the list can be changed
    println!("{numbers:?}");            // [1, 2, 3, 20]
}
```

### Going Deeper: Partially Moved Structs, `Copy` and `Clone`

The moves above all hand a whole value over to somebody else. For a struct, a move can also happen to
one field only.

```rust
// Rust — moving one field out of a struct
struct User {
    name: String,
    email: Option<String>,
}

fn main() {
    let user = User {
        name: String::from("Ada"),
        email: Some(String::from("ada@example.com")),
    };
    let name = user.name;                   // only the `name` field is moved out
    // println!("{}", user.name);           // ❌ error[E0382]: borrow of moved value: `user.name`
    println!("{name} {:?}", user.email);    // Ada Some("ada@example.com")
}
```

`let name = user.name` moves the `String` in the `name` field into the new variable. When `user.name`
is used again afterwards, the compiler reports `E0382`: this value has been moved. The `email` field
was not moved, though, and can be used as usual — the compiler keeps its books field by field. But
`user` is now missing a field and can no longer be used as a whole: handing it to another variable or
function makes the compiler report `E0382` as well, meaning "a value that was partly moved was used"
(`use of partially moved value`). Chapter 5 said, when it explained the update syntax, that after a
field has been moved "you cannot use a base variable as a whole afterwards"; this is what it meant.

> **💡 Analogy**
> A struct is like the registration form of Chapter 5: it is divided into boxes, and each box records
> one thing. A "move" can take the contents of just one of those boxes — the contents of the "name"
> box, say, are taken out and given to somebody. From then on that box is empty, and reading it gives
> nothing; the other boxes are untouched and can be read as before. Only, the form is now missing a
> box and can no longer be handed over as a whole.
>
> In program terms: the registration form is `user`, the boxes are the fields; taking one box out is
> `let name = user.name`; "this box is empty" is the error `E0382`; the other boxes are `user.email`;
> "the whole form cannot be handed over" is `user` no longer being usable as a whole.

There is a related rule as well: once a type implements `Drop` (explained earlier in this chapter), its
fields can no longer be moved out one at a time. When `drop` runs, every field inside has to still be
there, so the compiler stops you with `E0509`.

Now look at the difference between `Copy` and `Clone`. A type such as `String` is moved on assignment
because it owns a block of memory; but some small structs are just as simple — why are they moved too?
Because "copying automatically on assignment" is something a type has to declare for itself, with
`Copy`.

```rust
// Rust — a struct without Copy is moved on assignment; for a copy you have to call clone() yourself
#[derive(Clone)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let a = Point { x: 1, y: 2 };
    let b = a;                   // Point is not Copy: `a` is moved
    // println!("{}", a.x);      // ❌ error[E0382]: borrow of moved value: `a`
    let c = b.clone();           // Clone: copied because you asked
    println!("{} {} {} {}", b.x, b.y, c.x, c.y); // 1 2 1 2 — `c` is exactly the same as `b`
}
```

```rust
// Rust — with Copy added, assignment becomes copying
#[derive(Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let a = Point { x: 1, y: 2 };
    let b = a;                     // Point is Copy: a copy is made, `a` is still there
    println!("{} {} {} {}", a.x, a.y, b.x, b.y); // 1 2 1 2 — `a` and `b` have one each
}
```

`Clone` means "a copy is made for you when you call `clone()`", and that copy may take a lot of work
(copying a whole `Vec`, for example); `Copy` means "this type is small enough to photocopy casually,
and the copy is made automatically on assignment". A struct can be marked `Copy` only when every one of
its fields is a `Copy` type (and when you mark it, you have to add `Clone` as well). The compiler
checks it: a struct with a field that manages memory, such as `String` or `Vec`, cannot be marked
`Copy`.

### Quick Reference: Ownership in JavaScript and Rust

| Action | JavaScript | Rust |
|---|---|---|
| `let b = a` with an array or object | copies the reference; both usable | moves; `a` becomes unusable |
| `let b = a` with a number or boolean | copies the value | copies the value (`Copy`) |
| Pass an array to a function | reference is copied | moved, or borrowed with `&` / `&mut` |
| Make an independent copy | `[...a]`, `structuredClone(a)` | `a.clone()` |
| Change an argument inside a function | always possible | only with `&mut` |
| Part of an array | `a.slice(1, 3)` (a copy) | `&a[1..3]` (a borrow) |
| Free memory | garbage collector | the owner going out of scope, `Drop` |
| Two references that both write | allowed, a common source of bugs | a compile error |

> 📌 **See also**: [Ch. 7.1 — Shared Values: Rc, RefCell, and Arc](ch07-1-shared-values-smart-pointers.md) shows how to get JavaScript-like shared values back when you truly need them, and [Ch. 7.2 — Lifetimes Deep Dive](ch07-2-lifetimes-deep-dive.md) explains the second borrowing rule.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Fix the Move</strong> (click to expand)</summary>

**Challenge**: This program is refused by the compiler. Make it compile and print `2` without
changing what `print_items` does.

1. Keep `items` usable after the call.
2. Change the function signature so that it only borrows.

```rust,ignore
// ❌ this does not compile
fn print_items(items: Vec<String>) {
    println!("{}", items.len());
}

fn main() {
    let items = vec![String::from("a"), String::from("b")];
    print_items(items);
    println!("{}", items.len());
}
```

<details>
<summary>🔑 Solution</summary>

```rust
fn print_items(items: &[String]) {     // borrow instead of taking ownership
    println!("{}", items.len());
}

fn main() {
    let items = vec![String::from("a"), String::from("b")];
    print_items(&items);               // borrow the Vec
    println!("{}", items.len());       // 2 — still ours
}
```

**Key takeaway**: a function that only reads a value should borrow it with `&`; taking the value itself
moves it away from the caller.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Average Word Length</strong> (click to expand)</summary>

**Challenge**: Write `fn average_length(words: &[String]) -> f64` that returns the average number of
characters per word, and `0.0` for an empty list.

1. Call `len()` on each word and add up the lengths.
2. Call it with a `Vec<String>` and with an empty list.

<details>
<summary>🔑 Solution</summary>

```rust
fn average_length(words: &[String]) -> f64 {
    if words.is_empty() {
        return 0.0;
    }
    let total: usize = words.iter().map(|w| w.len()).sum();
    total as f64 / words.len() as f64
}

fn main() {
    let words = vec![String::from("rust"), String::from("is"), String::from("fun")];
    println!("{:.2}", average_length(&words));   // 3.00
    println!("{:.2}", average_length(&[]));       // 0.00
}
```

The `words.iter().map(|w| w.len()).sum()` in the solution uses iterators (Chapter 12 explains them in
detail). It does exactly what step 1 of the task says: call `len()` on each word and add up the
lengths. For now you can follow the `total_length` example in this chapter and add the lengths into a
variable with a `for` loop; the result is exactly the same.

**Key takeaway**: `&[String]` accepts a `Vec<String>` through `&words` and an empty list through `&[]`;
the function never takes ownership, so the caller keeps its data.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: A Counter with Methods</strong> (click to expand)</summary>

**Challenge**: Write a `Counter` struct with a `value: u32` field, a `new()` function, a method
`increment` and a method `value` that returns the current number.

1. `increment` must change the counter, so it needs `&mut self`.
2. `value` only reads, so it takes `&self`.

<details>
<summary>🔑 Solution</summary>

```rust
struct Counter {
    value: u32,
}

impl Counter {
    fn new() -> Self {
        Counter { value: 0 }
    }

    fn increment(&mut self) {
        self.value += 1;
    }

    fn value(&self) -> u32 {
        self.value
    }
}

fn main() {
    let mut visits = Counter::new();
    visits.increment();
    visits.increment();
    println!("{}", visits.value());   // 2
}
```

**Key takeaway**: `&self`, `&mut self` and a plain `self` in a method are the three ways of dealing
with the value the method is called on: borrow it for reading, borrow it for writing, or take it.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Three Methods for a Playlist</strong> (click to expand)</summary>

**Challenge**: Give a playlist struct methods of its own and get a feel for the difference between
`self`, `&self` and `&mut self`.

Given this struct:

```rust
struct Playlist {
    songs: Vec<String>,
}
```

1. Write the associated function `Playlist::new()`, which returns an empty playlist.
2. Write the method `count(&self) -> usize`, which returns the number of songs.
3. Write the method `add(&mut self, song: &str)`, which adds a song at the end.
4. In `main`, build a playlist, call `count` once and print it, add two songs, then call it once more
   and print. Think about it: what would happen if `count` were written as `count(self)` (without `&`)?

<details>
<summary>🔑 Solution</summary>

```rust
struct Playlist {
    songs: Vec<String>,
}

impl Playlist {
    fn new() -> Playlist {
        Playlist { songs: Vec::new() }
    }

    fn count(&self) -> usize {           // only reads, so it borrows a shared reference
        self.songs.len()
    }

    fn add(&mut self, song: &str) {      // changes, so it borrows a mutable reference
        self.songs.push(String::from(song));
    }
}

fn main() {
    let mut list = Playlist::new();
    println!("{}", list.count());         // 0
    list.add("Blue");
    list.add("Rust");
    println!("{}", list.count());         // 2 — `list` is still usable, which shows `count` did not take it
}
```

If `count` were written as `count(self)`, the first call would move the whole playlist into the method,
and it would be dropped when the method ends; calling `list.add(…)` afterwards would report `E0382`
(use of a moved value). A method that only reads always takes `&self`.

**Key takeaway**: when a method only reads, use `&self`; when it changes, use `&mut self`; use a plain
`self` only when you really mean to consume the value.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Checking Out a Shopping Cart</strong> (click to expand)</summary>

**Challenge**: Rewrite a piece of JavaScript shopping-cart logic with borrows.

```js
// JavaScript — compute the total, then apply a discount
function total(cart) {
  return cart.reduce((sum, item) => sum + item[1], 0);
}

function applyDiscount(cart, percent) {
  for (const item of cart) {
    item[1] = Math.round(item[1] * (100 - percent) / 100);
  }
}

const cart = [["apple", 300], ["bread", 250]];
console.log(total(cart));        // 550
applyDiscount(cart, 10);
console.log(total(cart));        // 495
```

1. Write `fn total(cart: &[(String, u32)]) -> u32`: it borrows for reading and returns the total price.
2. Write `fn apply_discount(cart: &mut [(String, u32)], percent: u32)`: it borrows for changing, and
   recomputes each price with the discount (the price times `(100 - percent)`, divided by 100).
3. Call them in `main` with the same cart, and print `550` and `495`.

<details>
<summary>🔑 Solution</summary>

```rust
fn total(cart: &[(String, u32)]) -> u32 {         // borrowed for reading
    let mut sum = 0;
    for item in cart {
        sum += item.1;                            // the 2nd item of the tuple: the price
    }
    sum
}

fn apply_discount(cart: &mut [(String, u32)], percent: u32) {   // borrowed for changing
    for item in cart {                              // `cart` is itself the borrowed list: loop over it directly, and every item can be changed
        item.1 = item.1 * (100 - percent) / 100;
    }
}

fn main() {
    let mut cart = vec![
        (String::from("apple"), 300),
        (String::from("bread"), 250),
    ];
    println!("{}", total(&cart));                 // 550
    apply_discount(&mut cart, 10);
    println!("{}", total(&cart));                 // 495
}
```

There is one more difference from the JavaScript version: the JavaScript version rounds with
`Math.round`, while the Rust version uses integer division, which simply cuts off the decimal part.
The prices in this task happen to divide evenly (300 becomes 270, 250 becomes 225), so both versions
give the same result; with a price that does not divide evenly they differ — 333 with a 10 percent
discount gives 300 in the JavaScript version and 299 in the Rust version.

**Key takeaway**: `total` borrows `cart` for reading with `&cart`, `apply_discount` borrows it for
changing with `&mut cart`, and the cart stays in the hands of `main` from beginning to end. `item.1` is
the 2nd item of the tuple (the price). `for item in cart` loops over the borrowed list itself, so
`item` in the loop can be changed, and what changes is `cart` itself — the same thing as the
`for item in &mut cart` of Chapter 5.

</details>
</details>

***
