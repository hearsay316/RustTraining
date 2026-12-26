## From and Into Traits

> **What you'll learn:** how Rust replaces JavaScript's automatic conversions with explicit ones: the
> traits `From`, `Into` and `TryFrom`, a parameter that takes several types with `impl Into<T>`, number
> casts with `as`, and `Display` and `FromStr` behind `to_string()` and `parse()`.
>
> **Difficulty:** 🟡 Intermediate

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Type conversion**: turning a value of one type into a value of another type, for example the text `"42"` into the number `42`.
> - **Implicit conversion**: a conversion you did not write down and the program does by itself. "Implicit" means "not said out loud". JavaScript is full of them.
> - **Explicit conversion**: a conversion you write yourself. Rust only has this kind.
> - **Trait**: a list of abilities that says "what can be done". When a type implements a trait, it can do what is on the list.
> - **`From` and `Into`**: the two lists that promise "this conversion always works". `From` says "how to make me from something else", `Into` says "how to turn me into something else".
> - **`TryFrom`**: the "check first, it may fail" list: it returns the result when the value passes, and an error when it does not.
> - **`as`**: Rust's conversion operator for numbers. It never fails: when the value does not fit, it forces the number to fit.
> - **`Display` and `FromStr`**: the two lists in charge of text. `Display` is "how to turn a value into text for people to read", `FromStr` is "how to make a value from text".
> - **`Result`**: a box that holds either the successful result (`Ok`) or the reason for the failure (`Err`).

JavaScript converts values for you all the time: `"5" * "2"` is `10`, `"" == 0` is `true`, and a template
literal turns a number into text. The rules are long, and a conversion that cannot work gives `NaN`
(Not a Number — a value that is still a number) instead of an error. Rust converts nothing unless you
say so. This chapter shows how: `From` and `Into` for conversions that always work, `TryFrom` for those
that can fail, `as` for numbers, `Display` and `FromStr` for text.

An analogy first.

> **💡 Analogy**
> Think of types as plugs of different shapes. JavaScript is a universal socket that takes any plug: you
> hand it text, it turns it into a number by a long set of rules and carries on; and when it cannot, it
> does not tell you — the later results simply come out as "cannot be calculated". Rust is a box of
> clearly labelled adapters: for every conversion you pick, by hand, the adapter marked "from this type
> to that one"; with no matching adapter the thing cannot be done, and the compiler tells you so on the
> spot.
>
> In program terms: the labelled adapters are the traits `From`, `Into` and `TryFrom` and the operator
> `as`; "cannot be calculated" is `NaN`; "told on the spot" is a compile error: the compiler finds the
> problem before the program ever runs.

### JavaScript's Conversion Rules

First look at how JavaScript converts values by itself.

```js
// JavaScript — the language converts values by itself, by rules you have to know
console.log(Number("42"));          // 42 — text becomes a number
console.log(Number(""));            // 0 — an empty string counts as zero
console.log(Number("42px"));        // NaN — a failed conversion is still a number
console.log(parseInt("42px"));      // 42 — parseInt reads the digits and stops at "px"
console.log(+"42");                 // 42 — the unary plus does what Number() does
console.log("42" == 42);            // true — == converts the string before it compares
console.log(`Total: ${9.99}`);      // Total: 9.99 — a number becomes text
```

```rust
// Rust — every conversion is written out, and one that can fail says so in its type
fn main() {
    let price: f64 = "9.99".parse().expect("not a number");   // text → number: parse() returns a Result
    let whole = price as i32;                                 // f64 → i32: a cast with `as`
    let text = format!("Total: {whole}");                     // number → text: through Display
    println!("{price} {whole} {text}");                       // 9.99 9 Total: 9
    // let sum = "42" + 1;                                    // ❌ error[E0369]: cannot add `{integer}` to `&str`
    // let same = "42" == 42;                                 // ❌ error[E0277]: can't compare `&str` with `{integer}`
}
```

What the Rust code above does: `"9.99".parse()` turns the text `"9.99"` into the float `9.99`. `parse()`
may fail, so it does not return the number but a `Result` box, and `.expect(…)` opens it (and stops the
program if it finds an `Err`). `price as i32` turns the float `9.99` into the integer `9` — the decimals
are cut off — and `format!` puts the number into a piece of text. So the program prints
`9.99 9 Total: 9`. The last two lines are commented out because they do not compile at all: text and
numbers are never added, and `==` never converts.

`Number(value)` applies the whole rulebook: text is trimmed and must be a number as a whole, the empty
string `""` is a special case and gives `0`, and `"42px"` gives `NaN`; `null` gives `0`, `undefined`
gives `NaN`, `true` gives `1`, an empty array gives `0`, and `[7]` gives `7`. `parseInt` is more
forgiving: it skips leading spaces, reads as many digits as it finds and ignores the rest (`NaN` when
there are none). The unary `+` does what `Number()` does, and the loose `==` may convert one side
before it compares (`===` never converts).

`String(x)` turns anything into text (`String([1, 2])` is `"1,2"`), and `NaN` is an ordinary value that
flows into every later calculation (`NaN + 1` is `NaN`): nothing stops the program. Where JavaScript
produces `NaN`, Rust gives you a `Result` — `parse()` returns `Ok(9.99)` or an `Err`, and there is no
way to the number without dealing with the `Err` ([Ch. 9 — Error Handling](ch09-error-handling.md)).

### One Piece of Text, Three Ways to Read It

`Number()` and `parseInt()` are not the only "text to number" functions in JavaScript; there is also
`parseFloat()`. They read "dirty" text in different ways, and handing the same text to all three makes
the differences plain to see.

```js
// JavaScript — the same text goes to three functions, and each reads it its own way
console.log(Number("12.9"), parseInt("12.9", 10), parseFloat("12.9"));   // 12.9 12 12.9
console.log(Number("1e3"), parseInt("1e3", 10), parseFloat("1e3"));      // 1000 1 1000
console.log(Number(""), parseInt("", 10), parseFloat(""));               // 0 NaN NaN
console.log(Number("42px"), parseInt("42px", 10), parseFloat("42px"));   // NaN 42 42
console.log(Number(" 42 "), parseInt(" 42 ", 10), parseFloat(" 42 "));   // 42 42 42
```

Each line hands the same text to the three functions. There are three traps in the results. First,
`parseInt("12.9", 10)` gives `12`: the `.9` after the decimal point is silently dropped. Second,
`parseInt("1e3", 10)` gives `1`, not `1000`: `1e3` is JavaScript's way of writing "1 times 10 to the
power of 3", and `parseInt` stops at the letter `e`. Third, the empty string `""` is `0` for `Number`
and `NaN` for the other two. Text with spaces around it, `" 42 "`, all three accept.

In Rust, the usual way to turn text into a number is `parse()` alone, and it has one rule: the whole
piece of text has to be exactly one number, or the result is an `Err`.

```rust
// Rust — parse() accepts the text as a whole: all of it is a number, or it is an Err
fn whole(text: &str) -> String {
    match text.parse::<i32>() {
        Ok(number) => format!("Ok({number})"),
        Err(error) => format!("Err({error})"),
    }
}

fn decimal(text: &str) -> String {
    match text.parse::<f64>() {
        Ok(number) => format!("Ok({number})"),
        Err(error) => format!("Err({error})"),
    }
}

fn main() {
    for text in ["42", " 42 ", "12.9", "1e3", "", "42px"] {
        println!("{text:?} → {:<46} {}", whole(text), decimal(text));
    }
}
```

```text
"42" → Ok(42)                                         Ok(42)
" 42 " → Err(invalid digit found in string)             Err(invalid float literal)
"12.9" → Err(invalid digit found in string)             Ok(12.9)
"1e3" → Err(invalid digit found in string)             Ok(1000)
"" → Err(cannot parse integer from empty string)    Err(cannot parse float from empty string)
"42px" → Err(invalid digit found in string)             Err(invalid float literal)
```

What the output above shows: each line is one piece of text in quotes, an arrow, and two results — the
left one from parsing it as an integer (`parse::<i32>()`), the right one from parsing it as a float
(`parse::<f64>()`). A success is written as `Ok(number)`; a failure is written as the reason. The `for`
loop in `main` prints one line for each of the six pieces of text. `{text:?}` prints the text with its
quotes, and `{:<46}` means "this column is at least 46 characters wide, padded with spaces", so that
the right-hand column lines up. Of the six, only `"42"` gets an `Ok` in both columns.

Side by side, Rust refuses wherever JavaScript lets things slip through. `" 42 "` has spaces at both
ends, so it is an `Err`; to accept input with spaces, write `text.trim()` yourself first. `"12.9"`
parsed as an integer is an `Err` too: Rust does not do what `parseInt` does, read the start and drop
the `.9`; for `12`, parse as a `f64` first and then decide how to round. The empty string is an `Err`,
not `0`. And every failure carries a reason: `invalid digit found in string` (a character that is not
a digit), `invalid float literal` (not a valid way of writing a float) and `cannot parse integer from
empty string`.

### The Strange Behaviour of Loose `==`

`"42" == 42` is `true` because loose equality (`==`) converts one side to the other side's type when the
two differ. The rule chains on itself, and the results are often a surprise.

```js
// JavaScript — loose == converts one side first, and the results are often a surprise
console.log(0 == "");            // true — "" becomes 0 first
console.log("" == "0");          // false — both sides are text, nothing to convert
console.log(0 == "0");           // true — "0" becomes 0 first
console.log(null == undefined);  // true — this pair is the special case: nothing is converted, they simply count as equal
console.log(null == 0);          // false
console.log([] == 0);            // true — [] becomes "", then 0
console.log(NaN == NaN);         // false — NaN is not equal even to itself
```

Put the first three lines together: `""` equals `0` (line 1), `0` equals `"0"` (line 3), yet `""` does
not equal `"0"` (line 2). Two values that both equal `0` do not equal each other. The last line holds
in Rust as well as in JavaScript: `NaN` is not equal to any value, itself included. So in JavaScript you
cannot ask "is this `NaN`?" with `x == NaN`; use `Number.isNaN(x)`.

Rust's `==` never converts, so most of this list cannot even be written:

```rust
// Rust — == never converts: values of two different types simply cannot be compared
fn main() {
    // let text_matches = 0 == "";          // ❌ error[E0277]: can't compare `{integer}` with `&str`
    // let same_number = 7_i64 == 7_i32;    // ❌ error[E0308]: mismatched types
    // let both_empty = null == undefined;  // ❌ error[E0425]: cannot find value `null` in this scope
    let nan = f64::NAN;
    println!("{}", 7_i64 == i64::from(7_i32));   // true — comparable only once both sides are i64
    println!("{}", nan == nan);                  // false — NaN is not equal to itself, the same as in JavaScript
    println!("{}", nan.is_nan());                // true — to ask "is it NaN?", use is_nan()
}
```

What the Rust code above does: the first three lines in `main` are commented out because they do not
compile. Comparing an integer with text using `==` gets `E0277` from the compiler; even `i64` and `i32`
will not do, because they are two types (`E0308`); and `null` does not exist in Rust at all, so the
error is "cannot find value `null`" (`E0425`). To compare, convert first: `i64::from(7_i32)` turns the
`i32` on the right into an `i64`, and only when both sides are the same type does the comparison go
ahead. So the three `println!` lines print `true`, `false` and `true`. The last two of them are about
`NaN`: `f64::NAN` is a ready-made `NaN` value in the standard library; it is not equal to itself, so you
ask `is_nan()`. As for `null == undefined`: Rust has neither `null` nor `undefined`; "no value" is the
`Option` of Chapter 6.

***

## `From` and `Into`

> **📖 Glossary**
> - **`Self`**: written in an `impl` block, `Self` means "the type this trait is being implemented for". In `impl From<u32> for UserId`, `Self` is `UserId`.
> - **`&str` and `String`**: both are strings. `&str` is a reference to a piece of text (borrowed), `String` is text that owns a piece of memory of its own (Chapter 3).
> - **Blanket implementation**: an `impl` written for a whole family of types at once, not for one type.
> - **`Display`**: the list that says "can turn a value into text for people to read".

The two traits at the centre of this chapter say the same thing in two directions: a value of type `A`
can be turned into a value of type `B`, and this never fails. `From<A>` has one method,
`fn from(value: A) -> Self`; `Into<B>` has the mirror method, `fn into(self) -> B`. You have been calling
the first one since [Ch. 3 — Built-in Types and Variables](ch03-built-in-types-and-variables.md):
`String::from("hello")` is `from` in the standard library's `impl From<&str> for String`.

### A Parameter That Accepts Several Types

In JavaScript a function does not say what it takes, so it is normal to accept a string *or* a number and
convert inside.

```js
// JavaScript — one function, two kinds of input: it converts whatever it gets
function shout(value) {
  return `${String(value).toUpperCase()}!`;
}
console.log(shout("rust"));         // RUST!
console.log(shout(42));             // 42!
```

```rust
// Rust — impl Into<String> accepts every type that can become a String, and nothing else
fn shout(text: impl Into<String>) -> String {
    let text: String = text.into();         // the conversion happens here, once
    format!("{}!", text.to_uppercase())
}

fn main() {
    println!("{}", shout("rust"));                  // RUST!
    println!("{}", shout(String::from("rust")));    // RUST! — a String is moved in, nothing is copied
    // println!("{}", shout(42));          // ❌ error[E0277]: the trait bound `String: From<{integer}>` is not satisfied
}
```

What the Rust code above does: the parameter is written `impl Into<String>`, so the function takes any
type that can become a `String`. The first line of the function, `let text: String = text.into();`,
is where the argument really becomes a `String`; from then on the function works with that one type
only. So you can pass a `&str` or a `String`, and both calls print `RUST!`. The number `42` cannot be
passed: the compiler reports `E0277`, so that line has to stay commented out.

- `impl Into<String>` means "any type that can be converted into a `String`". It is a type parameter
  with a constraint, as in Chapter 10; the long form is `fn shout<T: Into<String>>(text: T)`. Take it
  for parameters — their type is what tells `into()` what to produce — and convert on the first line,
  as here; from then on the function works with one type.
- What it accepts is decided by the `From` implementations that exist — among them `&str` and `String`,
  but not `i32`, because there is no `From<i32> for String`: turning a number into text is printing,
  not converting. For "anything that can become text", take `impl std::fmt::Display` instead and call
  `to_string()` on it; that parameter accepts `42` as well.
- You almost never write `impl Into<…>` yourself. A blanket implementation in the standard library
  ([Ch. 10.1 — Generic Constraints](ch10-1-generic-constraints.md)) gives every `From` an `Into`:
  `impl<T, U> Into<U> for T` holds whenever `U: From<T>`. For a type of your own you write the `From`,
  as the `UserId` below does; `fn find_user(id: impl Into<UserId>)` then takes a `u32` or a `UserId`.

> **💡 Analogy**
> A counter that accepts one kind of membership card only is rigid. Another way: the counter puts up a
> notice — "any card that can be exchanged for ours is accepted". A customer with an exchangeable card is
> served at the window; one without is stopped at the door.
>
> In program terms: the counter is the parameter of the function and the "notice" is `impl Into<String>`;
> which cards "can be exchanged for ours" is decided by the `From` implementations that already exist in
> the standard library; being stopped at the door is the compile error `E0277`.

### Accepting Anything Printable: `impl Display` Parameters

`impl Into<String>` takes only types that "can become a `String`", and numbers are not among them.
JavaScript has no such line: any value that meets text turns into text by itself.

```js
// JavaScript — when + meets text, it turns the other side into text as well
function label(name, value) {
  return name + "=" + value;
}
console.log(label("count", 3));        // count=3
console.log(label("list", [1, 2]));    // list=1,2
console.log(label("missing", null));   // missing=null
console.log(1 + 2 + "3");              // 33 — 1 + 2 first, then "3" is appended
console.log("3" + 2 + 1);              // 321 — left to right, it all becomes text
console.log("3" - 1);                  // 2 — - only subtracts: "3" becomes a number first
```

`label` never says what `value` is: a number, an array and `null` all go in, because `+` turns whatever
meets a string into a string. In Rust, "I want text" is two different needs, and each has its own
spelling:

```rust
// Rust — need a String: the parameter is impl Into<String>; only print: the parameter is impl Display
use std::fmt::Display;

fn label(name: impl Into<String>, value: impl Display) -> String {
    format!("{}={}", name.into(), value)
}

fn main() {
    println!("{}", label("count", 3));                   // count=3
    println!("{}", label(String::from("price"), 9.99));  // price=9.99
    println!("{}", label("ok", true));                   // ok=true
    // println!("{}", label("list", vec![1, 2]));        // ❌ error[E0277]: `Vec<{integer}>` doesn't implement `std::fmt::Display`
}
```

What the Rust code above does: the two parameters have different constraints. `name: impl Into<String>`
means "any type that can become a `String`", as with `shout` above, and `name.into()` in the function
really builds a new `String`. `value: impl Display` means "any type that can be printed": it converts
nothing; it only lets the `{}` in `format!` print the value. `Display` is a list of abilities that says
"I can turn myself into text for people to read"; numbers, floats, booleans and strings all implement
it, and the section "A Domain Type: `From`, `Display` and `FromStr`" later in this chapter writes an
implementation for it by hand. So the first line prints `count=3`, exactly like the first line of the
JavaScript, and the next two lines pass other values and print `price=9.99` and `ok=true`. The last line
passes `vec![1, 2]`: `Vec` has no `Display` (printing a list takes `{:?}`), the compiler reports
`E0277`, and that line has to stay commented out.

Remember this division of labour: **when you need a `String`, write `impl Into<String>`; when you only
print, write `impl Display`**. Turning a number into text is printing, not converting, which is why the
standard library has no `From<i32> for String` and why `shout(42)` above fails; `label("count", 3)`
works because `3` is only printed here. The other half of the difference is worth a look as well:
JavaScript's `+` turns the array into `"1,2"` whether you wanted that or not; Rust stops at compile time
when a type cannot be printed, and leaves the choice of `{:?}` or another way to you.

***

## `TryFrom`: Conversions That Can Fail

> **📖 Glossary**
> - **`u16`**: an integer type from Chapter 3 that holds whole numbers from 0 to 65535 only.
> - **Associated type**: a type declared in the trait and chosen by each implementation. `type Error` in `TryFrom` is one.
> - **Error type**: the type of the thing that goes into `Err` when something fails.
> - **`TryInto`**: `TryFrom` in method form, written `x.try_into()`.

`From` promises that the conversion always works, so there are conversions it cannot describe: `70000`
does not fit in a `u16`. `TryFrom` is the version with a failure case.

> **💡 Analogy**
> At the entrance of an amusement park ride there is a bar for measuring height: tall enough and you go
> in, not tall enough and you are kept out, and the attendant tells you by how much. Only entrances where
> nobody can ever fail the check may leave the bar out.
>
> In program terms: the entrance with the bar is `TryFrom`, and measuring the height is the check written
> in `try_from`; the customers let in are the value packed in `Ok(…)`; "by how much" is the reason packed
> in `Err(…)`; the entrance without a bar is `From`, used only where everyone always qualifies.

```js
// JavaScript — a number is not confined to a range like a u16's, and a failed conversion is NaN
console.log(Number("70000") + 1);    // 70001 — nothing fails, nothing wraps
console.log(Number("http") + 1);     // NaN — and nothing stops the calculation
```

```rust
// Rust — TryFrom returns a Result, so a value that does not fit cannot slip through
#[derive(Debug)]
struct Hour(u8);                       // an hour of the day: 0 to 23
impl TryFrom<i32> for Hour {
    type Error = String;               // this implementation reports a failure as text

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        if value >= 0 && value < 24 {
            Ok(Hour(value as u8))      // safe here: the check above shows that value fits in a u8
        } else {
            Err(format!("{value} is not an hour of the day"))
        }
    }
}

fn main() {
    println!("{}", u16::try_from(70000_i32).unwrap_err());   // number too large to fit in target type
    println!("{:?}", Hour::try_from(9));                     // Ok(Hour(9))
    println!("{}", Hour::try_from(24).unwrap_err());         // 24 is not an hour of the day
    // let port = u16::from(70000_i32);      // ❌ error[E0277]: the trait bound `u16: From<i32>` is not satisfied
}
```

What the Rust code above does: `u16::try_from(70000_i32)` tries to turn the `i32` 70000 into a `u16`,
but a `u16` only goes up to 65535, so the call returns an `Err`; `.unwrap_err()` takes the reason out of
the `Err`, and the first line printed is that reason, `number too large to fit in target type`. Then
comes the `Hour` type written by hand (an hour of the day, so 0 to 23): the line `type Error = String;`
declares that "on failure, the `Err` holds a piece of text". `9` qualifies and gives `Ok(Hour(9))`;
`24` does not, and gives an `Err` carrying the reason, `24 is not an hour of the day`. The last line
tries a direct conversion with `u16::from(…)`, but `u16` does not implement `From<i32>`, so the
compiler reports `E0277`. When you compile this block yourself you will also see a warning that field
`0` is never read: the number inside `Hour` is only printed here and never read, so the compiler
considers it superfluous. The warning does not affect the run.

In JavaScript the failed conversion is `NaN`, a value that moves on into every later calculation. Rust
takes another road for every conversion that can fail: a `Result` you have to deal with before there is
a value ([Ch. 9 — Error Handling](ch09-error-handling.md)). `TryFrom<A>` has one method,
`fn try_from(value: A) -> Result<Self, Self::Error>`, and it declares the error type with `type Error`,
so each implementation chooses its own: the standard library uses `TryFromIntError` for numbers, `Hour`
uses a `String`. `TryInto` is `TryFrom` in method form: `70000_i32.try_into()` gives a `Result<u16, _>`
once the target type is known, and every `TryFrom` brings its `TryInto` with it.

### Conversion Chains with `?`

Real code converts several times in a row: text from the command line becomes a number, which is then
checked and narrowed. Each step returns a `Result`, so the steps join with `?` — and `?` itself uses
`From`: an error of another type is converted into the error type of the function.

```rust
// Rust — a chain of fallible conversions joined with ?; From converts each error on the way out
use std::error::Error;

fn config_from(args: &[&str]) -> Result<(String, u16), Box<dyn Error>> {
    let port: i32 = args[1].parse()?;      // text → i32: an Err leaves the function here
    let port = u16::try_from(port)?;       // i32 → u16: an Err leaves here
    Ok((args[0].into(), port))             // &str → String, through From
}

fn main() {
    for args in [
        ["localhost", "8080"],     // localhost on port 8080
        ["localhost", "http"],     // error: invalid digit found in string
        ["localhost", "70000"],    // error: number too large to fit in target type
    ] {
        match config_from(&args) {
            Ok((host, port)) => println!("{host} on port {port}"),
            Err(error) => println!("error: {error}"),
        }
    }
}
```

Run the program and the three calls print `localhost on port 8080`, `error: invalid digit found in
string` and `error: number too large to fit in target type`, one after the other.

Four conversions are in `config_from`: `&str` to `i32` through `parse()`, `i32` to `u16` through
`TryFrom`, `&str` to `String` through `From`, and — only when something fails — the error to
`Box<dyn Error>`, through `From` as well. That last one is why the two `?` need no `map_err`: `?` turns
the error it got into the error type of the function through `From`, and `Box<dyn Error>` (Chapter 9)
can be built from every error type. The `#[from]` attribute of `thiserror` (Chapter 9) uses the same
mechanism: it writes an `impl From<ParseIntError> for ConfigError` (`ConfigError` being the error type
of Chapter 9), and `?` calls it. `"http"` fails at `parse`, `"70000"` at `try_from`, and each failure
stops the function at once.

### Putting the Rule in the Type: Invalid Values Cannot Get In

`Hour` checks a range. More common in real projects is "is this text valid?": a user name cannot be
empty, an email address has to contain an `@`, an order number has to follow a fixed format. First the
usual JavaScript:

```js
// JavaScript — the rule "the name cannot be empty" has to be remembered at every place that uses a name
function signUp(rawName) {
  const name = rawName.trim();
  if (name.length === 0) return null;       // checked here
  return `welcome, ${name}`;
}
function rename(user, rawName) {
  return `${user} is now "${rawName.trim()}"`;   // the check is forgotten here
}
console.log(signUp("   "));                 // null
console.log(rename("Ada", "   "));          // Ada is now ""
```

So an empty name slips through: the second line prints `Ada is now ""` with nothing between the quotes.
The problem is not a careless programmer but a rule without a home: it is written again in every
function, and the function that forgets to write it is the one that leaks. Rust's way is to write the
rule into one conversion, so that anyone who wants to make such a value has to go through it.

```rust
// Rust — the rule is written once, in TryFrom; whatever is a UserName has been checked
struct UserName(String);

enum NameError {
    Empty,
    TooLong,
}

impl TryFrom<String> for UserName {
    type Error = NameError;                 // what is returned on failure: a variant of this enum

    fn try_from(raw: String) -> Result<Self, NameError> {
        let name = raw.trim();              // cut the spaces at both ends, borrowing only
        if name.is_empty() {
            Err(NameError::Empty)
        } else if name.chars().count() > 20 {
            Err(NameError::TooLong)
        } else {
            Ok(UserName(name.to_string()))  // copy it and store the copy in the struct
        }
    }
}

fn main() {
    for raw in ["  Ada  ", "   ", "name that is way, way too long"] {
        match UserName::try_from(raw.to_string()) {
            Ok(name) => println!("ok: {:?}", name.0),
            Err(NameError::Empty) => println!("rejected: the name is empty"),
            Err(NameError::TooLong) => println!("rejected: the name has more than 20 characters"),
        }
    }
}
```

What the Rust code above does: `TryFrom<String> for UserName` says "make a `UserName` from a `String`,
and this may fail". It takes the whole `String` (the parameter is `raw: String`), cuts the spaces at
both ends with `trim()`, and then checks two rules in order: an empty name gives `Err(NameError::Empty)`,
a name of more than 20 characters gives `Err(NameError::TooLong)`, and only a valid one is wrapped into
`Ok(UserName(…))`. This time `type Error` is an enum, so `main` can use `match` to deal with each kind
of failure separately. The three lines of output are `ok: "Ada"`, `rejected: the name is empty` and
`rejected: the name has more than 20 characters`.

Two details. First, `raw.trim()` only borrows a stretch of text that still lives inside `raw`; the
struct has to keep text of its own, so `to_string()` copies it. Second, the `raw` the loop hands out is
a `&str`, while `try_from` takes ownership of a `String`, so the call says `raw.to_string()`.

The bigger difference comes after the conversion. To write a function like `rename(user, rawName)`,
make its second parameter a `UserName`: the caller has to convert first, and the conversion is the
check. As long as everyone makes a `UserName` through the conversion and nobody writes `UserName(…)`
directly, code that forgets the check cannot be written: with only a `String` in hand, you cannot hand
over a `UserName`. This idea is called **parse, don't validate**: the rule is written once, at the
entrance of the type, instead of being scattered over every place that uses it.

***

## Numeric Casts with `as`

> **📖 Glossary**
> - **Truncation**: cutting the decimal part off and keeping only the whole number, with no rounding.
> - **Wrap-around**: a number goes beyond what the type can hold and starts again from the other end of the range, like an odometer rolling over to 0.
> - **Bit**: computers count in 0s and 1s; a single 0 or 1 is one bit.
> - **Bitwise operator**: a symbol that operates directly on those 0s and 1s, such as `&` and `>>>`.

`From` exists only where nothing is lost, which is why there is no `From<i32> for u16`. To go from a wider
type to a narrower one, or from a float to an integer, Rust has the cast operator `as`. A cast never
fails, so the value is made to fit instead.

> **💡 Analogy**
> `as` is like two tools that never speak up. For decimals it is a paper knife: the decimal part is cut
> straight off, and nobody asks whether you wanted rounding. For integers that do not fit it is an
> odometer: past the maximum it rolls over and counts from zero again. Neither stops to ask "are you
> sure?", and neither tells you afterwards that it did anything.
>
> In program terms: cutting the decimals off is truncation; the odometer rolling over is wrap-around, so
> `70000` put into a `u16` becomes `4464`.

```js
// JavaScript — one number type: nothing to convert to, except by cutting or wrapping on purpose
console.log(Number("300.7"));        // 300.7 — Number() keeps the decimals
console.log(Math.trunc(300.7));      // 300 — the decimals are cut off
console.log(Math.trunc(-300.7));     // -300 — towards zero; Math.floor would give -301
console.log(-1 >>> 0);               // 4294967295 — as 32 bits without a sign, -1 is all ones
console.log(300 & 255);              // 44 — only the lowest 8 bits are kept
```

Rust's `as` does the same kind of thing:

```rust
// Rust — as between number types: it cuts, it wraps, and it never fails
fn main() {
    println!("{}", 300.7_f64 as i32);          // 300 — the decimals are cut off, towards zero
    println!("{}", -300.7_f64 as i32);         // -300 — like Math.trunc, not like Math.floor
    println!("{}", -1_i32 as u8);              // 255 — only the lowest 8 bits are kept
    println!("{}", 300_i32 as u8);             // 44 — the same as JavaScript's `300 & 255`
    println!("{}", 70000_i32 as u16);          // 4464 — 70000 - 65536: it wraps, silently
    println!("{}", f64::NAN as i32);           // 0 — a float that is not a number becomes 0
}
```

Three rules cover the block. A float becomes an integer by cutting the decimals off towards zero, as
`Math.trunc` does. An integer that does not fit keeps only the bits the target type has, so it wraps
around — the same thing JavaScript's bitwise operators do; `300 & 255` is `44` in both languages. A
float that is `NaN` becomes `0`, and a float beyond the range of the target type stops at the nearest
limit. None of this is checked: `16777217_u32 as f32` is `16777216`, because an `f32` cannot hold
every `u32` exactly. When the value has to be right, use:

- Small to wide: `i64::from(42_i32)` and `f64::from(42_i32)` cannot lose anything, and `.into()` does the
  same.
- Wide to narrow, with a check: `70000_i32.try_into()` is an `Err`; `70000_i32 as u16` would be `4464`.
- Another kind of rounding: round first, then cast — `300.7_f64.round() as i32` is `301` and
  `(-300.7_f64).floor() as i32` is `-301`.
- TypeScript's `as` is not a conversion: `value as number` is a promise to the compiler, and the value
  is unchanged at run time. Rust's `as` really changes the value.

### When It Does Not Fit: Wrap Around, Stop at the Limit, or Fail

> **📖 Glossary** (terms of this section)
> - **Saturation**: when a value does not fit, stop at the nearest limit instead of counting on. Also called "clamping".
> - **`clamp`**: a method on Rust's numbers that holds a value between two limits. `value.clamp(0, 255)` keeps `value` between 0 and 255: below 0 it counts as 0, above 255 as 255.
> - **`Uint8Array`**: in JavaScript, a row of fixed-size integer slots, 8 bits each, holding whole numbers from 0 to 255 only. It is used for reading and writing files and for image pixels.

Above, `as` was described as wrapping around silently. JavaScript's ordinary numbers never wrap, but
it has "fixed-size integer slots" as well, and putting a number into one of those wraps in the same way.

```js
// JavaScript — ordinary numbers never wrap; only storing one in a "fixed-size integer slot" does
const wrapped = new Uint8Array(1);          // an 8-bit slot without a sign: it holds 0 to 255
const clamped = new Uint8ClampedArray(1);   // a slot of the same size that stops at the limit instead
for (const value of [300, -5, 45.6, 45]) {
  wrapped[0] = value;
  clamped[0] = value;
  console.log(value, "→", wrapped[0], clamped[0]);
}
```

The run prints `300 → 44 255`, `-5 → 251 0`, `45.6 → 45 46` and `45 → 45 45`. `300` becomes `44` in
the ordinary slot (300 − 256) and stops at `255` in the clamping one; `-5` becomes `251`, and `0` in the
other kind. `45.6` has its decimals cut off in the ordinary slot, giving `45`; the clamping kind rounds
first, giving `46`. Image pixels in the browser are stored in a `Uint8ClampedArray`, which is why
turning the brightness up never wraps from 255 back to 0.

On the Rust side come first four `as` casts that are easy to get wrong, and then the same integer put
into a `u8` in three ways:

```rust
// Rust — the same number into a u8: as wraps, clamp then cast stops at the limit, try_from fails
fn main() {
    println!("{}", 200_u8 as i8);           // -56 — the bits are unchanged, only read as signed now
    println!("{}", 1e10_f64 as i32);        // 2147483647 — the float does not fit an i32: it stops at the maximum
    println!("{}", -5.0_f64 as u8);         // 0 — below 0: it stops at the minimum
    println!("{}", 45.6_f64.round() as u8); // 46 — to round: round first, then cast

    for value in [300_i32, -5, 45] {
        println!("{value} → {} {} {}", value as u8, value.clamp(0, 255), u8::try_from(value).is_ok());
    }
}
```

What the Rust code above does: the first four lines are four cases that are easy to get wrong.
`200_u8 as i8`: `200` was unsigned, and reading the same 8 bits as signed gives `-56` (200 − 256).
`1e10_f64 as i32`: ten billion is far beyond the range of `i32`, and the result stops at the `i32`
maximum `2147483647`; `-5.0_f64 as u8` stops at `0`. In other words, **when a float becomes an
integer, a value that does not fit stops at the limit — it does not wrap**; wrapping happens only when
an integer becomes a smaller integer type. `45.6_f64.round() as u8` rounds first and then casts, giving
`46`.

The three lines of the loop are `300 → 44 255 false`, `-5 → 251 0 false` and `45 → 45 45 true`. Each
line puts the same integer into a `u8` three ways, and the three results after the arrow are: the result
of `value as u8`, the result of `clamp(0, 255)` first and then `as u8`, and whether `u8::try_from(value)`
succeeded (`is_ok()` asks "did it succeed?"). Compared with JavaScript: `as` wraps like `Uint8Array`;
`clamp` then cast stops at the limit like `Uint8ClampedArray`; and `try_from` is a third way JavaScript
does not have — it does not guess, it tells you that it failed. Which one to use is decided by where
the number comes from. The hardest bugs come from the first: the program runs on as usual, only the
number is wrong.

***

## A Domain Type: `From`, `Display` and `FromStr`

> **📖 Glossary**
> - **Domain type**: a type defined on purpose to stand for one particular thing in a program, such as a "user id" or a "port number".
> - **New type**: a small struct of your own that wraps a plain value to give it a meaning.
> - **`Debug`**: the list that says "can turn a value into text for programmers", printed with `{:?}`.
> - **`ParseIntError`**: the error type that goes into `Err` when `parse()` fails to parse text as an integer.

A new type ([Ch. 10.1 — Generic Constraints](ch10-1-generic-constraints.md)) wraps a plain value to give it a
meaning: a `UserId` is a number, but a function that takes a `UserId` can no longer be handed an order
number by mistake. `From` is the door through which plain values go in; `Display` and `FromStr` are the
standard traits for text in both directions — `to_string()` and `parse()` work through them.

> **💡 Analogy**
> The same slip of paper with "7" written on it means something completely different in an envelope
> marked "student number" and in an envelope marked "order number"; the recipient only looks at the
> envelope, so the wrong envelope shows at a glance. The envelope also has to say how its content is
> read out; and the other way round, there has to be a rule for what line of text such an envelope may
> be written from.
>
> In program terms: the envelope is the new type `UserId` and the slip of paper is the number `7` inside
> it; `From<u32>` is the act of putting the slip into the envelope; `Display` decides that it prints as
> `user-7`; `FromStr` covers the opposite direction — reading a value from text.

```rust
// Rust — a domain type with From and Display; parse() and to_string() work through the two traits
use std::fmt::{self, Display};

struct UserId(u32);

impl From<u32> for UserId {            // every u32 is a valid id, so this conversion cannot fail
    fn from(id: u32) -> Self {
        UserId(id)                     // Self is UserId: this is where the number is wrapped
    }
}

impl Display for UserId {              // → to_string() and {} work for UserId
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "user-{}", self.0)   // the one place that decides what a UserId looks like as text
    }
}

fn main() {
    let id: UserId = 7.into();                        // into() exists because From exists; the type must be written
    println!("{id} {}", id.to_string());              // user-7 user-7 — {} and to_string() both run fmt above
    let n = "42".parse::<i32>().unwrap();             // parse() calls FromStr on i32; ::<i32> names the type
    println!("{id} {} {}", n, 9.99_f64.to_string());     // user-7 42 9.99 — number types have FromStr and Display
}
```

What the Rust code above does: `impl From<u32> for UserId` says "hand me a `u32`, and you get a
`UserId` back"; inside, it only wraps the number in `UserId(…)`. `impl Display for UserId` says "when
a `UserId` is printed as text, write `user-` followed by the number". Because `From` exists, `7.into()`
works; because `Display` exists, `{id}` and `id.to_string()` both print `user-7`. The last two lines
are examples with number types: `"42".parse::<i32>()` makes the integer `42` from text, and
`9.99_f64.to_string()` turns the float into the text `9.99`. So the program prints `user-7 user-7` and
`user-7 42 9.99`.

- `impl From<u32> for UserId` reads "here is how to make a `UserId` from a `u32`", and `Self` inside
  is `UserId`. Every `u32` is a valid id, so `From` is the right trait. A type with a rule — an id
  above `0`, a port from 1 to 65535 — needs `TryFrom` instead, so that a bad value is an `Err`.
  `7.into()` works because `From` exists; the annotation is needed because `into()` does not say what
  it produces. A function taking `impl Into<UserId>` has only `UserId` inside; the number is `id.0`.
- `to_string()` belongs to the trait `ToString`, which the standard library implements for every
  type that implements `Display` — another blanket implementation. So: **implement `Display`, and
  `to_string()` works**; `format!` and the `{}` in `println!` call the same `fmt` method. `Display`
  says how a value looks for people, `Debug` (`{:?}`, Chapter 3) how it looks for programmers.
  Numbers, `bool`, `char` and `String` have `Display`; a `Vec`, a `HashMap` or your own struct does
  not until you write it, and `{}` then refuses to print it. The `<'_>` in `Formatter<'_>` is a
  lifetime ([Ch. 7.2 — Lifetimes Deep Dive](ch07-2-lifetimes-deep-dive.md)): copy the signature as it is.
- `FromStr` is the trait for types that can be built from text. `"42".parse::<i32>()` calls its
  method on `i32` and gives `Ok(42)`; `"42px"` gives `Err(ParseIntError)`. `parse()` is written
  after the string, but the logic belongs to the *target* type, so it must be told the type: by the
  annotation on the variable or by `::<i32>`. All number types implement `FromStr`, and so do `bool`
  (only `"true"` and `"false"`; `"1"` is an error), `char` and `String`; a type of your own implements
  it in the same shape as `TryFrom` above. `parse` is strict: `Number(" 42 ")` and `parseInt("42px")`
  succeed where `" 42".parse::<i32>()` and `"42px".parse::<i32>()` are errors.

### Reading It Back from Text: `FromStr` for `UserId`

`Display` covers "how a `UserId` is written as text". The opposite direction — making a `UserId` from a
piece of text — belongs to `FromStr`. `"42".parse::<i32>()` calls the implementation the standard
library wrote for `i32`; for a type of your own you write one yourself. First the usual JavaScript:

```js
// JavaScript — an object and text turn into each other by hand: you build the text and take it apart yourself
const id = { value: 7 };
const text = `user-${id.value}`;                 // object → text: built by hand
console.log(text);                               // user-7
const back = { value: Number(text.slice(5)) };   // text → object: taken apart by hand; 5 is the length of "user-"
console.log(back.value);                         // 7
console.log(Number("7".slice(5)));               // 0 — no prefix: nothing is left after the cut, and Number("") is 0
console.log(Number("user-x".slice(5)));          // NaN — and nothing stops it
```

In JavaScript the rule for adding the prefix and the rule for taking it off live in two places that know
nothing about each other, and a bad value such as `0` or `NaN` goes through unchecked. In Rust each
direction has its own trait, and the two rules sit in two `impl` blocks side by side:

```rust
// Rust — Display covers "how to write it out", FromStr "how to read it back"; once written, parse() knows UserId
use std::fmt::{self, Display};
use std::str::FromStr;

struct UserId(u32);

impl Display for UserId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "user-{}", self.0)
    }
}

impl FromStr for UserId {
    type Err = String;                               // note: the associated type here is called Err, not Error

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text.strip_prefix("user-") {           // does it start with "user-"? if so, hand over the rest
            Some(digits) => digits
                .parse::<u32>()
                .map(UserId)                         // u32 → UserId: wrap the number
                .map_err(|error| format!("{text:?} is not a user id: {error}")),
            None => Err(format!("{text:?} does not start with \"user-\"")),
        }
    }
}

fn main() {
    for text in ["user-7", "7", "user-x", "order-7"] {
        match text.parse::<UserId>() {
            Ok(id) => println!("{text:?} → {id}"),
            Err(error) => println!("{text:?} → {error}"),
        }
    }
}
```

```text
"user-7" → user-7
"7" → "7" does not start with "user-"
"user-x" → "user-x" is not a user id: invalid digit found in string
"order-7" → "order-7" does not start with "user-"
```

What the output above shows: each line is the text in quotes, an arrow, and what `parse()` made of it —
the id printed as `user-7` when it worked, the error message when it did not. `impl FromStr for UserId`
has an associated type as well, only here it is called `Err`, not `Error`; the method is called
`from_str`, takes a `&str`, and returns `Result<Self, Self::Err>`. `text.strip_prefix("user-")` asks
"does `text` start with `user-`? If so, hand over the rest". Its result is an `Option`: `Some(the rest)`
when it does, `None` when it does not. So the two arms of the `match` line up with the two cases: with
the prefix, the rest is turned into a number with `parse::<u32>()` and wrapped into a `UserId`, and on
failure `map_err` replaces the error with a message that quotes the original text; without the prefix,
an `Err` is returned at once.

Once this implementation is written, `parse()` knows `UserId`. `"user-7".parse::<UserId>()` gives
`Ok(UserId(7))`, and printing it with `{id}` gives `user-7` again: a round trip without a single
character changed. The other three pieces of text each give an `Err` with a reason: `"7"` without the
prefix, `"order-7"` with the wrong prefix, and `"user-x"`, which has the right prefix but no number
after it — all of them are rejected. The `"7"` that slipped through in JavaScript has to be dealt with
here.

Three things to look out for when you write `FromStr` yourself:

- Start with `use std::str::FromStr;`, otherwise the compiler cannot find the trait on the
  `impl FromStr for …` line.
- The associated type is called `Err` and the method `from_str`; on the `TryFrom` side they are `Error`
  and `try_from` — do not mix them up.
- The target type of `parse()` still has to be told to the compiler: with `::<UserId>`, or with the
  annotation on the variable, as in `let id: UserId = text.parse()?;`.

### Common Mistakes

Most of the errors in this chapter come from one of two situations.

**Mistake 1: calling `into()` without saying what to turn it into.**

```rust,ignore
// Rust — ❌ into() does not say what the target type is, and the compiler cannot guess
fn main() {
    let id = 7.into();
    println!("{id}");
}
```

```text
error[E0283]: type annotations needed
 --> src/main.rs:3:9
  |
3 |     let id = 7.into();
  |         ^^     ---- type must be known at this point
  |
  = note: multiple `impl`s satisfying `_: From<i32>` found in the `core` crate:
          - impl From<i32> for Atomic<i32>;
          - impl From<i32> for f128
            where feature(f128) is enabled;
          - impl From<i32> for f64;
          - impl From<i32> for i128;
          - impl From<i32> for i64;
  = note: required for `i32` to implement `Into<_>`
help: consider giving `id` an explicit type
  |
3 |     let id: /* Type */ = 7.into();
  |           ++++++++++++
```

Look only at two places. The first is under the code: `^^` points at `id`, `----` is drawn under
`into`, with `type must be known at this point` beside it. The second is at the end: the `help`
suggests giving `id` an explicit type, and shows the change. The list of `impl From<i32> for …` lines
in between is the compiler giving examples: an `i32` can become `f64`, `i64` and several other types,
each with its own `into()`, and it does not know which one you want.

Why it goes wrong: the result type of `into()` is "the type to turn into", but no target type appears
anywhere in `7.into()`, so the compiler has to guess, and there is more than one candidate. How to fix
it: write down the target type, or use `from` instead.

```rust
// Rust — ✅ write down the target type; or use from, where the type is in the name
struct UserId(u32);

impl From<u32> for UserId {
    fn from(id: u32) -> Self {
        UserId(id)
    }
}

fn main() {
    let id: UserId = 7.into();         // written on the left of the =: I want a UserId
    let same = UserId::from(7);        // from needs no annotation: UserId is already in front
    println!("{} {}", id.0, same.0);   // 7 7
}
```

Either spelling will do: `let id: UserId = …` tells the compiler what `into()` should produce;
`UserId::from(7)` puts the type in the name of the function, which reads more directly. There are also
moments when no annotation is needed: when the result goes straight to a place whose type is already
written out, such as the return value of a function. The `Ok((args[0].into(), port))` earlier in this
chapter has no annotation, because the return type of that function already says that a `String` is
wanted there.

**Mistake 2: using the result of `try_from` as if it were the number.**

```rust,ignore
// Rust — ❌ try_from returns a Result box, which cannot be used as a u16 directly
fn main() {
    let port: u16 = u16::try_from(8080);
    println!("{port}");
}
```

```text
error[E0308]: mismatched types
 --> src/main.rs:3:21
  |
3 |     let port: u16 = u16::try_from(8080);
  |               ---   ^^^^^^^^^^^^^^^^^^^ expected `u16`, found `Result<u16, _>`
  |               |
  |               expected due to this
  |
  = note: expected type `u16`
             found enum `Result<u16, _>`
help: consider using `Result::expect` to unwrap the `Result<u16, _>` value, panicking if the value is a `Result::Err`
  |
3 |     let port: u16 = u16::try_from(8080).expect("REASON");
  |                                        +++++++++++++++++
```

Look only at the middle half-line: `---` is drawn under the `u16` on the left of the `=`, `^^^^` under
`u16::try_from(8080)`, and the `expected … found …` behind it says: the left side wants a `u16`, but the
right side returns a `Result`. Because `try_from` may fail, all it can return is a box, which may hold
a `u16` or may hold the reason for the failure. A box and a number are two types, and they cannot be
written as equal.

The compiler's last suggestion is to add `.expect("REASON")` at the end, which means "open the box by
force, and let the program crash (panic) if there is an `Err` inside". When the number is one you wrote
down yourself and know to fit, that is fine; when the number comes from somewhere else, the failure
half has to be handled properly:

```rust
// Rust — ✅ open the Result first: expect when the number is known to fit, match when it may not
fn main() {
    let port: u16 = u16::try_from(8080).expect("8080 always fits in a u16");   // a number written here by hand: known to fit
    println!("{port}");                                    // 8080
    match u16::try_from(70000_i32) {                       // the number comes from elsewhere: it may not fit, so handle both cases
        Ok(port) => println!("{port}"),
        Err(error) => println!("error: {error}"),
    }
}
```

`match` separates the two cases: only inside `Ok(port)` is there a real `u16`; inside `Err(error)` is
the reason for the failure. So the program prints `8080` and `error: number too large to fit in target
type`. Inside a function that returns a `Result`, you can also write
`let port = u16::try_from(port)?;` and let `?` deal with the failure half for you.

### Going Deeper: Which Conversions Deserve a `From`

The same sentence keeps coming back in this chapter: "there is no `From<i32> for u16`", "there is no
`From<i32> for String`". By what standard does the standard library decide which `From` exist and which
do not?

> **💡 Analogy**
> A bank has a window with a sign that says "guaranteed exchange", and four rules: the exchange always
> works; not a cent is lost; what you get back is still the same amount of money; and there is only one
> answer to how much you get. Exchanging one 100-dollar bill for two 50s meets all four. But "exchange
> 100 dollars for Japanese yen" does not: the rate changes every day, so there is no single answer to how
> much you get. So it is not done at this window; it goes to a special foreign-exchange counter, at
> whatever rate is on the counter's board that day.
>
> In program terms: this window is `From`; the four rules are the standard library's contract for `From`
> implementations; "exchange for yen" is a conversion that can fail, loses something or changes the
> meaning, and each of those has its own counter: `TryFrom`, `as`, `Display`.

The documentation of the standard library defines `From` by exactly four rules:

- **It always succeeds.** A conversion that can fail uses `TryFrom`. `70000` does not fit in a `u16`, so
  there is no `From<i32> for u16`.
- **Nothing is lost.** A small type can become a big one: `u16::from(7_u8)`, `i64::from(7_u32)`. The
  other direction loses something, so it does not exist.
- **It is still the same value.** This one is the easiest to get wrong. `-1_i8 as u8` is `255`, and
  casting back gives `-1` again — not a bit is lost; but `-1` and `255` are two different numbers, so
  there is no `From<i8> for u8` all the same. The other way round, `f32::from(1_i16)` does exist: `1`
  and `1.0` are the same number, written differently.
- **It is the same kind of thing, and there is only one way to convert.** The number `7` and the text
  `"7"` are two different kinds of thing, so there is no `From<u32> for String` — turning a value into
  text belongs to `Display`. A `char` is text to begin with, so `String::from('a')` exists.

Follow the same four rules when you write a `From` yourself: wrapping a `u32` into a `UserId` does not
change the value, so that is fine; but "turn a string that may be empty into a user name" can fail,
which is why `TryFrom` was used above.

There is one more limit, from the rule in Chapter 10: someone else's trait cannot be implemented for
someone else's type. `From` is a trait of the standard library, so in `impl From<A> for B` at least one
of `A` and `B` has to be a type you defined yourself. `impl From<i32> for UserId` is fine;
`impl From<i32> for String` is not, and the compiler reports `E0117`. In other words, you cannot supply
the `From<i32> for String` the standard library lacks either.

Now look back at something this chapter has used again and again: why does `into()` come for free once
`From` is written? The standard library has a blanket implementation (the word was explained in Chapter
10.1) that reads `impl<T, U> Into<U> for T where U: From<T>`: "for every type `T`, as long as the target
type `U` can be made from it, `into()` works automatically". Its body is really one line. Below, the
mechanism is rebuilt under a separate name, so that you can see with your own eyes how it works:

```rust
// Rust — rebuilding the "a From brings an Into for free" mechanism under a separate name
struct UserId(u32);

trait IntoUserId {                    // a trait written by hand in the shape of Into<UserId>
    fn into_user_id(self) -> UserId;
}

impl<T> IntoUserId for T              // blanket implementation: tried for every type T
where
    UserId: From<T>,                  // the condition: a UserId can be made from T
{
    fn into_user_id(self) -> UserId {
        UserId::from(self)            // it does one thing only: turn around and call from
    }
}

impl From<u32> for UserId {
    fn from(id: u32) -> Self {
        UserId(id)
    }
}

fn main() {
    let id = 7_u32.into_user_id();    // into_user_id was never written for u32 on its own
    println!("{}", id.0);             // 7
}
```

What the Rust code above does: `IntoUserId` is a trait written by hand in the shape of `Into<UserId>`,
with one method. The `impl` in the middle is a blanket implementation, with its condition after the
`where`; the body of the method is a single line, `UserId::from(self)` — it turns around and calls
`from`. `From` was written for `u32` only, nothing else, yet `7_u32.into_user_id()` works and the
program prints `7`: the compiler finds that `UserId: From<u32>` holds, so the copy of the blanket
implementation with `T` being `u32` applies. That is where the standard library's `into()` comes from.

Two conventions follow:

- **Write `From` when you implement, not `Into`.** Once `From` is written, `Into` comes free. Writing
  both makes the compiler report `E0119` (`conflicting implementations`), and it points straight at the
  clash with the standard library's blanket implementation.
- **Put `Into` in the constraint of a parameter.** That is how `fn shout(text: impl Into<String>)` in
  this chapter is written: the function cares about one thing only — whether what is passed in can
  become a `String`.

Finally, when not to use an `impl Into<…>` parameter. It makes the function generic, and the compiler
compiles one copy for every type that is passed in (Chapter 10); and someone reading the signature
cannot see which types are accepted, but has to look up the `From` implementations. So: use it when the
function really has to take several types; when it takes one, spelling out that type is clearer.

***

## Quick Reference: Type Conversion in JavaScript and Rust

| JavaScript | Rust |
|---|---|
| `Number("42")`, `+"42"` → `42` or `NaN` | `"42".parse::<i32>()` → `Ok(42)` or `Err(ParseIntError)` |
| `String(x)`, `` `${x}` `` — any value | `x.to_string()` — types that implement `Display` |
| a function takes a string or a number | `fn f(x: impl Into<String>)` for `&str` and `String`; `fn f(x: impl Display)` for anything printable |
| validation is code you write, which throws | `impl TryFrom<T> for MyType` → `Ok` or `Err` |
| `300 & 255` → `44`, `-1 >>> 0` → `4294967295` | `300_i32 as u8` → `44`, `-1_i32 as u32` → `4294967295` |
| `70000` is an ordinary number | `u16::try_from(70000_i32)` is an `Err`; `70000_i32 as u16` is `4464` |
| `1n + 1` throws: convert with `Number(…)` or `BigInt(…)` | `1_i64 + 1_i32` does not compile: convert with `i64::from(n)`, `n.try_into()?` or `n as i64` |

> 📌 **See also**: [Ch. 9 — Error Handling](ch09-error-handling.md) explains `?`, `map_err` and `Box<dyn Error>`;
> [Ch. 10.1 — Generic Constraints](ch10-1-generic-constraints.md) goes deeper into blanket implementations;
> [Ch. 14 — Unsafe Rust and WebAssembly](ch14-unsafe-rust-and-webassembly.md) covers `unsafe`: `as` can also make raw pointers
> (pointers that hold a memory address directly), and reading the value such a pointer points to takes `unsafe`.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Two Temperature Types</strong> (click to expand)</summary>

**Challenge**: Model temperatures with two new types that convert into each other.

1. Define `struct Celsius(f64)` and `struct Fahrenheit(f64)`.
2. Implement `From<Celsius> for Fahrenheit` (F = C × 9 / 5 + 32) and `From<Fahrenheit> for Celsius`
   (C = (F − 32) × 5 / 9).
3. From `main`, turn `Celsius(100.0)` into a `Fahrenheit` with `.into()` and `Fahrenheit(41.0)` into a
   `Celsius` with `from`, and print both numbers.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — a From in each direction: from and into both work, both ways
struct Celsius(f64);
struct Fahrenheit(f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

impl From<Fahrenheit> for Celsius {
    fn from(f: Fahrenheit) -> Self {
        Celsius((f.0 - 32.0) * 5.0 / 9.0)
    }
}

fn main() {
    let boiling: Fahrenheit = Celsius(100.0).into();   // into() needs the target type
    println!("{} {}", boiling.0, Celsius::from(Fahrenheit(41.0)).0);   // 212 5 — the other way round uses from
}
```

**Key takeaway**: a `From` in each direction gives `into()` in each direction. A conversion that
cannot fail is written with `From`.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: A Port Number That Cannot Be Wrong</strong> (click to expand)</summary>

**Challenge**: Make a `Port` type that can only be built from valid input, with `TryFrom`.

1. Define `struct Port(u16)`.
2. Implement `TryFrom<&str>` for `Port` with `type Error = String`: `trim()` the text, `parse()` it as a
   `u16`, turn the `ParseIntError` into a `String` with `map_err`, and reject a number below `1` — a
   port runs from 1 to 65535.
3. From `main`, print the outcome for `" 8080 "`, `"0"`, `"http"` and `"70000"`.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — TryFrom<&str> for Port: parsing and the range check live in one place
struct Port(u16);

impl TryFrom<&str> for Port {
    type Error = String;

    fn try_from(text: &str) -> Result<Self, Self::Error> {
        let number: u16 = text.trim().parse()   // " 8080 " → "8080", then text → u16
            .map_err(|error| format!("{text:?} is not a port number: {error}"))?;
        if number < 1 { return Err(format!("{number} is too small: a port is 1 to 65535")); }
        Ok(Port(number))
    }
}

fn main() {
    for text in [
        " 8080 ",   // " 8080 " -> listening on port 8080
        "0",        // "0" -> 0 is too small: a port is 1 to 65535
        "http",     // "http" -> "http" is not a port number: invalid digit found in string
        "70000",    // "70000" -> "70000" is not a port number: number too large to fit in target type
    ] {
        match Port::try_from(text) {
            Ok(port) => println!("{text:?} -> listening on port {}", port.0),
            Err(error) => println!("{text:?} -> {error}"),
        }
    }
}
```

**Key takeaway**: `TryFrom<&str>` puts the parsing and the range check in one place. Every later
`Port::try_from(text)?` gets both, and a `Port` built that way is always a valid port.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Keep a Brightness Between 0 and 255</strong> (click to expand)</summary>

**Challenge**: Rewrite a JavaScript function in Rust, and handle a number that does not fit in one byte
in three ways. Each pixel of an image stores its red, green and blue brightness as an integer from 0 to
255; when the brightness is adjusted, the result must not leave that range.

```js
// JavaScript — a brightness outside 0 to 255 stops at the limit
function toByte(value) {
  return Math.max(0, Math.min(255, value));
}
console.log(toByte(-20), toByte(45), toByte(300));   // 0 45 255
```

1. Write `fn to_byte(value: i32) -> u8`: clamp `value` into the range with `clamp(0, 255)`, then cast
   with `as u8`.
2. Write `fn checked_byte(value: i32) -> Result<u8, String>`: do a checked conversion with
   `u8::try_from(value)`, then use `map_err` to turn the error into a message that contains `value`.
3. From `main`, call both functions once each for `-20`, `45` and `300` and print; then print
   `300_i32 as u8`, to see what a plain `as` gives.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — clamp first then cast, or simply do a checked conversion
fn to_byte(value: i32) -> u8 {
    value.clamp(0, 255) as u8                      // clamped into 0 to 255 first, so the cast is always safe
}

fn checked_byte(value: i32) -> Result<u8, String> {
    u8::try_from(value).map_err(|error| format!("{value} does not fit in a byte: {error}"))
}

fn main() {
    for value in [-20, 45, 300] {
        println!("{value} → {} / {:?}", to_byte(value), checked_byte(value));
    }
    println!("300_i32 as u8 = {}", 300_i32 as u8);  // a plain as: it wraps silently
}
```

Run it and it prints four lines:

```text
-20 → 0 / Err("-20 does not fit in a byte: number too small to fit in target type")
45 → 45 / Ok(45)
300 → 255 / Err("300 does not fit in a byte: number too large to fit in target type")
300_i32 as u8 = 44
```

The same `300`: clamped it is `255`, checked it is an `Err`, and with a plain `as` it silently becomes
`44`. By the way, the exercise says `300_i32 as u8` and not `300 as u8`. In the second spelling the
compiler takes `300` as a `u8` literal, sees at once that it does not fit in a `u8`, and rejects it with
an error — it never gets as far as wrapping.

**Key takeaway**: to turn an integer that may be out of range into a smaller type, either `clamp` and
then `as`, or `try_from`; a plain `as` is for when you know the value is in range.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: A Player Number That Only Accepts Valid Numbers</strong> (click to expand)</summary>

**Challenge**: Give a `PlayerId` all three things: a checked conversion, printing, and reading back from
text. A valid player id is from 1 to 9999, and written as text it looks like this: `#7`.

1. Define `struct PlayerId(u32)` and implement `TryFrom<u32> for PlayerId` (`type Error = String`): an
   id from 1 to 9999 is `Ok`, anything else returns a message saying why.
2. Implement `Display`: the id prints as `#` followed by the number, for example `#7`.
3. Implement `FromStr` (`type Err = String`): the text has to start with `#`. Turn the rest into a
   number with `parse::<u32>()` (use `map_err` to turn the error into a message that quotes the original
   text), then hand it to `PlayerId::try_from` for the range check. Join the two steps with `?`.
4. From `main`, call `.parse::<PlayerId>()` on `"#7"`, `"#0"`, `"#10000"`, `"#x"` and `"7"`; print the
   id on success and the reason on failure.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — three doors of one id: TryFrom checks the range, Display prints, FromStr reads back from text
use std::fmt::{self, Display};
use std::str::FromStr;

struct PlayerId(u32);

impl TryFrom<u32> for PlayerId {
    type Error = String;

    fn try_from(value: u32) -> Result<Self, Self::Error> {
        if value >= 1 && value <= 9999 {
            Ok(PlayerId(value))
        } else {
            Err(format!("{value} is not a player id: it must be from 1 to 9999"))
        }
    }
}

impl Display for PlayerId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{}", self.0)
    }
}

impl FromStr for PlayerId {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text.strip_prefix('#') {
            Some(digits) => {
                // text → u32: on failure the error is replaced with a message that is easier to understand
                let number = digits
                    .parse::<u32>()
                    .map_err(|error| format!("{text:?} is not a player id: {error}"))?;
                // u32 → PlayerId: the range check is left to TryFrom, and the result is returned as it is
                PlayerId::try_from(number)
            }
            None => Err(format!("{text:?} does not start with #")),
        }
    }
}

fn main() {
    for text in ["#7", "#0", "#10000", "#x", "7"] {
        match text.parse::<PlayerId>() {
            Ok(id) => println!("{text:?} → {id}"),
            Err(error) => println!("{text:?} → {error}"),
        }
    }
}
```

Run it and it prints `"#7" → #7`, `"#0" → 0 is not a player id: it must be from 1 to 9999`,
`"#10000" → 10000 is not a player id: it must be from 1 to 9999`,
`"#x" → "#x" is not a player id: invalid digit found in string` and `"7" → "7" does not start with #`.
Of the five pieces of text only the first gets through the whole way: first `FromStr` checks the prefix
and reads the number, then `TryFrom` checks the range.

**Key takeaway**: `FromStr` reads the text, `TryFrom` checks the rule, and `Display` writes it out.
Three lists around one type, with someone guarding every door into it and out of it.

</details>
</details>

***
