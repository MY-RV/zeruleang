# The Zerulean definition

## What is Zerulean?

Zerulean is a general-purpose programming language. It checks types before your program runs and compiles to Rust. That means the compiler translates your code into Rust code. Zerulean also takes its approach to memory management from Rust. There’s no garbage collector that scans objects to see which ones it can free. Instead, each piece of data has an owner. You can lend it, and references are counted only when you explicitly share it.

Zerulean began as a personal experiment to see how much further the ideas behind SugarLang could go. It draws on useful features from several languages without trying to replace any of them. Replacing a language would be a massive undertaking, and the designer’s preferences won’t suit everyone. TypeScript is a major influence, but Zerulean has an identity of its own.

Everyday code should be easy to write and easy to restructure. When performance matters, you should be able to choose how an operation works, even if that means writing a little more code. The goal is the same in both cases. You should have what you need at hand and stay in control.

This document defines v0, which is version 0.1. It covers just the core of the language, which compiles through Rust today. That includes references with locks, pointers, low-level memory, fixed-size arrays, and time types. The idea for version 0.2 is to compile with LLVM, without ruling out the alternatives. GCC and other options are worth trying too, to compare what each one has to offer. That change shouldn’t alter what a program means. Reactivity and message queues come later.

Most of what follows is a deliberate design choice in Zerulean. Where Zerulean had no preference of its own, it follows Rust, and the text says so. Chapter 20 lists conventions borrowed from other languages that may still change. The reasons are in the [decisions](decisions.md), and the principles behind them are in the [guide](guide.md).

## Contents

1. [A program](#1-a-program)
2. [Variables and basic types](#2-variables-and-basic-types)
3. [Functions](#3-functions)
4. [Decisions and loops](#4-decisions-and-loops)
5. [Structs, tuples, and argument groups](#5-structs-tuples-and-argument-groups)
6. [Enums and unions](#6-enums-and-unions)
7. [Values that may be missing](#7-values-that-may-be-missing)
8. [Blocks that produce a value](#8-blocks-that-produce-a-value)
9. [Errors and cleanup](#9-errors-and-cleanup)
10. [Numeric limits](#10-numeric-limits)
11. [Memory](#11-memory)
12. [Arrays](#12-arrays)
13. [Text](#13-text)
14. [Modules and project structure](#14-modules-and-project-structure)
15. [Methods, interfaces, and extensions](#15-methods-interfaces-and-extensions)
16. [Protocols, operators, and iteration](#16-protocols-operators-and-iteration)
17. [Concurrency](#17-concurrency)
18. [What Zerulean leaves out](#18-what-zerulean-leaves-out)
19. [After v0](#19-after-v0)
20. [Assumptions](#20-assumptions)

## 1. A program

Outside functions, a file contains only declarations. You can declare functions, types, variables, constants (`limit! := 42`), and imports. As in Go, execution starts in `main()`.

```zr
greet(name: text) {
  stdo.line("Hello, {name}")
}

main() {
  greet("Anne")
}
```

`greet` takes a text value and returns nothing. `main` calls it. The braces inside the quotation marks insert the value of `name` into the text. `stdo` is the program’s standard output. Its `line` method writes a line with a trailing newline. `write` omits the newline. Comments start with `//`. Alongside `stdo`, you have `stdi` for standard input and `stde` for standard error. You can use all three without importing anything.

`main` can return an `i32`, the code the program exits with. You read the arguments and the environment from `stdp`, the process, which is at hand like the three streams.

```zr
main(): i32 {
  xs := stdp.args()                   // text[], without the program name
  if xs.len() == 0 {
    stde.line("missing file")
    return 1
  }
  port := stdp.env("PORT") ?? "3000"  // text?, nil if it doesn't exist
  stdo.line("{xs[0]} on {port}")
  return 0
}
```

Leaving with `return` runs the `defer` actions. `stdp.exit(1)` ends the program right there, from any function and without running them, as in Go and Rust.

## 2. Variables and basic types

Declare a variable with `:=` and Zerulean infers its type from the value. To specify the type yourself, put a colon and the type after the name, then write `=` followed by the value. Fields and parameters use the same `name: T` syntax. Once you’ve declared a variable, you can reassign it with `=` unless you put `!` immediately after the name. That makes the binding fixed.

```zr
main() {
  n := 1
  total: i64 = 0
  n = n + 1

  limit!: i32 = 10
  // limit = 20    does not compile because the binding is fixed

  xs! := [1, 2]
  xs.push(3)       // allowed
  // xs = [4]      does not compile
}
```

`!` prevents reassignment and nothing more. You can’t assign a different array to `xs`, but you can add elements to the array it holds. Inside a function, `!` says nothing about when the value is computed. `data! := readData()` is valid even when `readData` runs only after the program starts. You always give a variable a value when you declare it. A bare `n: i32` does not compile because Zerulean has no default value to give it.

Outside functions, the rules change. A top-level `x!` is a constant whose value is computed at compile time. You can use only literals, operators, arrays, and structs built from other constants, and a floating-point result must be finite. The `? :` conditional and reading by index are left out. The type is set with the number’s suffix, and the only call allowed is `Extern:new`, for [C](#c-libraries).

```zr
SIZE! := 4 * 1024
NAMES! := ["anne", "louis"]
// START! := calculate()   does not compile because the call can’t be evaluated at compile time
```

Functions that run at compile time, like Rust’s `const fn`, will come later.

You can declare a name only once per block. You also can’t declare a name that hides one already visible from an outer scope. That includes variables, parameters, imports, and functions in the same file. In either case, the program does not compile. Accidental shadowing can take a long time to track down, so it’s better to have the compiler flag it.

Names that start with `_` are the exception. You can reinitialize them with `:=` in the same block. This is particularly useful for the error that many functions return. You don’t have to come up with a new name for it each time. Each time, a new value is created. An earlier `defer` or view keeps the one it had.

```zr
main() {
  a, _err := first()
  b, _err := second()
}
```

Each function here returns a value and an error. The second `:=` reuses `_err`. The error isn’t discarded. After either line, you can read `_err` like any other variable.

You can use the basic types without importing anything.

| Type | What it holds |
|---|---|
| `i8`, `i16`, `i32`, `i64` | Signed integers with the indicated number of bits |
| `u8`, `u16`, `u32`, `u64` | Unsigned integers, starting at zero |
| `byte` | Another name for `u8` |
| `usize` | An unsigned integer the size of a memory address, used for lengths and indexes |
| `isize` | A signed integer of the same size |
| `f32`, `f64` | Floating-point numbers |
| `bool` | `true` or `false` |
| `rune` | A Unicode scalar value, such as `'ñ'` |
| `text` | UTF-8 text |

Zerulean also has two 128-bit integer types, `i128` and `u128`, which the time types use. It should be possible to leave anything your program doesn’t use out of the binary.

To give a numeric literal a specific type, append the type name directly, as in `42i64` or `65u8`. Without a suffix, the number takes the type the context requires if it fits. If the context doesn’t specify a type, an integer defaults to `i32` and a number with a decimal point defaults to `f64`.

Write an array as `[1, 2, 3]`. Its type is the element type followed by brackets, as in `i32[]`. Put the length inside the brackets, as in `i32[4]`, for a fixed-size array. See [chapter 12](#12-arrays).

For measurements and dates, you have three types, covered in [chapter 17](#time). `Time` is a duration, `Instant` is a point on a clock that never runs backward, and `DateTime` is a calendar date and time.

## 3. Functions

To declare a named function, write its name and parameters, then the return type after the closing parenthesis. There’s no need for `fn` or any other keyword before the name. The syntax already identifies the declaration as a function.

```zr
sum(a: i32, b: i32): i32 {
  return a + b
}

double(n: i32): i32 => n * 2

main() {
  triple := (n: i32) => n * 3
  stdo.line("{sum(1, 2)} {double(4)} {triple(5)}")   // 3 8 15
}
```

With braces, you use `return` to return a value. The last expression doesn’t return its value automatically. If the body is a single expression, you can use `=>` and leave out both the braces and `return`, as in `double`. Either way, a named function declares its return type. If it omits the type, it returns nothing.

Named functions go at the top level of the file. Inside another function, you use arrow functions. They have no name of their own, but you can store them in a variable like `triple`. Braces after `=>` introduce a regular function body, where you use `return`. An arrow function’s expression tells you what it returns, so the return type is optional. You can specify it to force a particular type or return the value as a more general type, such as an interface.

A function can also take another function (a callback) and a variable number of arguments.

```zr
apply(f: (x: i32) => i32, n: i32): i32 => f(n)

count(...xs: i32[]): usize => xs.len()

main() {
  six := apply((x: i32) => x * 2, 3)

  numbers := [4, 5, 6]
  a := count(1, 2)         // 2
  b := count(...numbers)  // 3
}
```

Write a function type as you would in TypeScript, with parentheses and an arrow, as in `(x: i32) => i32`. If it returns nothing, write `(x: i32) => void`. `void` is both a type and a keyword, so you can’t use it as a name. You can use it wherever a type goes, including in `Result<void>` and `Async<void>`. There’s no `void?` because there’s no value that could be `nil`. A callback always goes in the argument list. A standalone block in braces doesn’t count as an argument. Only the last parameter can take the `...xs` form. Inside the function, it’s an array you can read but can’t modify. At the call site, pass the values one at a time or spread an array with `...`.

## 4. Decisions and loops

Use `if`, `elif`, and `else` to choose which code runs. Parentheses around the condition are optional, just as they are in `for` and `match`. Only `nil` (the absence of a value) and `false` count as false in a condition. Zero and empty text both count as true. Both `if 0 { }` and `if "" { }` compile and enter the block. The compiler issues a warning because a condition that always or never holds is usually a mistake. To check for zero or empty text, write the comparison explicitly, as in `n == 0` or `s == ""`.

```zr
describe(n: i32) {
  if n < 0 {
    stdo.line("negative")
  } elif n == 0 {
    stdo.line("zero")
  } else {
    stdo.line(n > 100 ? "large" : "small")
  }
}
```

The `? :` in the last branch is the familiar ternary operator. It chooses between two values. In general, the operators Zerulean shares with TypeScript work the same way in both languages. Zerulean doesn’t have all of TypeScript’s operators.

Use `match` to compare one value against several cases.

```zr
respond(code: i32) {
  match code {
    200, 201 => stdo.line("OK")
    404 => {
      logCode(code)
      stdo.line("not found")
    }
  }
}
```

Separate cases that share a branch with commas. A branch is either a single expression after `=>` or several statements in braces. When a branch ends, execution leaves the `match`. You don’t need `break`, and leaving it out won’t cause execution to fall through to the next branch. You can use `break` to exit early. Since the value here is a number, this `match` doesn’t require an `else`. If the code is 500, nothing runs. The same rule applies to text.

As in Go, you write every loop with `for`.

```zr
main() {
  xs := [10, 20, 30]

  for x in xs { useValue(x) }         // each element
  for x, i in xs { show(i, x) }       // with its index; if x is a tuple, (k, v), i
  for i in 0..10 { useValue(i) }      // 0 through 9
  for i in 0..=10 { useValue(i) }     // 0 through 10
  for hasMore() { process() }         // while the condition holds
  for {                               // forever, until something breaks the loop
    if done() { break }
  }
}
```

The index in `for x, i in xs` is a `usize`, the same type that `xs.len()` returns. A descending range like `3..0` is empty, just as in Rust. If both endpoints are constants, the compiler issues a warning. A `for x in xs` loop borrows `xs` for the duration of the loop. To modify it, iterate by index (chapter 12).

`break` exits the nearest loop or `match`. `continue` starts the next iteration of the nearest `for`. An intervening `if` doesn’t stop either one. In particular, a `break` inside a `match` that performs actions exits just the `match` and leaves the surrounding loop running. To target a different loop, give it a label with `#` and use that label in the jump.

```zr
main() {
  rows := [[1, 2], [-1, 5], [3, 0]]

  for#rows row in rows {
    for n in row {
      if n < 0 { continue#rows }   // skip the rest of this row and move on to the next
      if n == 0 { break#rows }     // exit both loops
      useValue(n)
    }
  }
}
```

## 5. Structs, tuples, and argument groups

Zerulean gives you three ways to group values. A struct is a named type. A tuple groups values by position. An argument group collects values by name so you can pass them to a function or return them.

### Structs

```zr
struct Account {
  id!: i64
  balance: i64
  alias?: text
}

main() {
  id := 7i64
  account := Account { id, balance: 100 }
  account.balance = 50
  // account.id = 8    does not compile because the field is fixed
}
```

To create a value, write the type name followed by its fields. If a variable has the same name as the field, you only need to write the name once, as with `id`. Supply every field except those marked with `?`. Here we omitted `alias`, so its value is `nil`. The `!` means the same thing as it does on a variable. You can’t reassign `id`. You can reassign `balance` as long as you have permission to modify the struct (see [Memory](#11-memory)). Combine the two marks in that order. You can omit `source!?: text` when you create the value, and the field is fixed from then on.

A field can declare its own struct inline. Refer to the new type by the parent’s name, a dot, and the field name. That saves you a separate declaration.

```zr
struct User {
  name: text
  address: { street: text }
}

main() {
  home := User.address { street: "Sun" }
  anne := User { name: "Anne", address: home }
}
```

A struct’s declaration determines its identity. Unlike in TypeScript, two structs with identical fields are distinct types. The same goes for enums and interfaces. All three, along with extensions, exist at runtime. The compiler resolves argument groups and `type` declarations entirely at compile time.

### Tuples

A tuple groups values by position. You can store it in a field or an array, nest it in another tuple, or return it. In fact, a function that returns several values returns a tuple.

```zr
divide(a: i32, b: i32): i32, Error? {
  if b == 0 { return 0, error("division by zero") }
  return a / b, nil
}

main() {
  quotient, e := divide(10, 2)

  point := (3, 4)
  x, y := point       // 3 and 4
  first := point.0    // 3
}
```

You don’t need parentheses to return or receive several values, even when one is an error. Requiring them would only get in the way. To destructure a tuple into variables, separate the names with commas. You can put parentheses around them if you like. To read one element, use a dot and its zero-based position. A nested tuple keeps its parentheses. As in Rust, destructuring a tuple moves its parts out. Parts that copy automatically are copied, so if all of them do, the tuple stays intact.

### Argument groups

An argument group collects named fields in braces. It lets a function take named arguments in any order, with default values, without making you declare a struct just for that purpose.

```zr
send(message: text, { urgent: bool = false, attempts: i32 = 1 }, channel: i32) {
  if urgent { notifyUser(message, channel) }
  retry(attempts)
}

main() {
  send("hello", { urgent: true }, 5)      // attempts is 1

  options := ({ attempts: 3, urgent: false })
  send("goodbye", options, 5)
}
```

An argument group can go in any position. You can mix several groups with ordinary parameters. Grouping changes how you call a function without changing what it does. Any field you omit takes its default value. Here the function uses `urgent` and `attempts` directly. To give the group a name, write `opts: { urgent: bool = false, attempts: i32 = 1 }` in the signature and use `opts.urgent` and `opts.attempts` in the body. The call stays the same. Even if every field has a default, you still pass the group, empty if need be: `f({})`.

You can also store the group in a local variable and pass it along, as with `options`. You need the parentheses because bare braces after `:=`, `return`, or `=>` start a block of code. Writing `({ … })` makes it clear that you’re grouping values. If the fields are already in a struct, spread them with `...`, as in `send("hello", ...settings, 5)`. In every case, the compiler checks that the names and types match.

A function can return an argument group. The caller picks up the fields by name, in any order.

```zr
type Bounds = { max: i32, min: i32 }

bounds(a: i32, b: i32): Bounds {
  return a > b ? ({ max: a, min: b }) : ({ max: b, min: a })
}

main() {
  { min, max } := bounds(3, 8)
}
```

`type` names a shape so you can reuse it in several signatures. You can nest one argument group inside another, but you can’t store a group in a field or an array. If you need to keep those values together, use a struct so the stored data has an identifiable type.

## 6. Enums and unions

An enum is a type with a fixed list of cases. The cases can carry no data, each carry a single value, or all carry the same set of fields.

```zr
enum Direction { Up, Down }

enum Code {
  Ok = 200
  Missing = 404
}

enum Grade {
  points: i32
  passing: bool
  A = { points: 4, passing: true }
  F = { points: 0, passing: false }
}

Grade.good(): bool => this().points > 3

main() {
  c := Code.Ok
  stdo.line("{c} {c()}")              // Ok 200
  points := Grade.A().points          // 4
  good := Grade.A.good()              // true

  for grade in Grade { stdo.line("{grade}") }   // A and F

  byKey := Code:fromKey("Ok")
  byValue := Code:fromValue(404)
}
```

`Code.Ok` is the case itself. Interpolating it into text gives you its name. Call it with parentheses to get the data it carries. Here `c()` is 200, and `Grade.A()` holds the fields. Zerulean considers all the values together to infer their type, so you don’t need to write it after the enum name. An enum can have methods. Inside them, `this` is the case and `this()` is its data.

Use `for grade in Grade` to iterate over all the cases or `Grade:values()` to retrieve them. There are two separate ways to look up a case. `fromKey` looks it up by name and `fromValue` by value. The `as` conversion would have to guess which lookup you meant, so `"B" as MyEnum` does not compile. As in Rust, an enum with two cases that have the same value does not compile either. `fromValue` wouldn’t know which one to return.

A union also restricts the values you can use, but it doesn’t create cases of its own. It combines existing types, specific values, or both. It can’t hold a bare type parameter, as in `T | "nothing"`. Use an `enum` or a generic struct for that.

```zr
type Mode = "read" | "write"
type Size = u32 | "unlimited"

struct Circle { radius: f64 }
struct Square { side: f64 }
type Shape = Circle | Square

area(shape: Shape): f64 => match shape {
  Circle => 3.1416 * shape.radius * shape.radius
  Square => shape.side * shape.side
}

moveItem(d: Direction) {
  match d {
    Up => goUp()
    Down => goDown()
  }
}
```

A `match` on an enum must cover every case. You can list them individually or use `else` for the rest. The case name alone is enough in each branch because the type is already known. Unions have the same requirement. Cover every case or include an `else`. Both lists are closed, whereas the possibilities for numbers and text are open-ended. Inside a type’s branch, you can use the value as that type under its original name. That’s why `shape.radius` works in the `Circle` branch. There’s no need to give the value another name. It’s already called `shape`.

## 7. Values that may be missing

A `?` makes a type optional. A `text?` holds either text or `nil`. Before you use the value, you have to rule out `nil`. The compiler keeps track of that check.

```zr
greeting(user: User?): text {
  if user == nil { return "Hello" }
  return "Hello, {user.name}"
}
```

After the `if`, the compiler treats `user` as a `User` because the function would have returned if `user` were `nil`. The same applies inside `if user != nil { … }`. The check holds as long as the compiler can prove that nothing set the variable back to `nil` between the check and the use.

There are two shortcuts. With `user?.name`, the field access or method call runs only if a value is present. Otherwise, Zerulean skips the access and the result is `nil`. The expression `a ?? b` gives you `a` if it has a value and `b` if it’s `nil`. It replaces only `nil`. If `a` holds `false`, the result is still `false`.

```zr
show(user: User?, flag: bool?) {
  name := user?.name ?? "anonymous"
  enabled := flag ?? true
  if flag != nil { stdo.line("{name} has already chosen") }
}
```

That last `if` asks whether a value is present. Writing `if flag` would ask a different question. For a `bool?`, both `nil` and `false` count as false. You can’t combine an absence check and a comparison into shorthand like `n? < 1` either. It would be unclear what happens with `nil`. Write both tests explicitly, as in `n == nil || n < 1`.

An optional is a union of `T` and `nil`, so you can use `match` to distinguish the two just as you would with any union. One branch handles `nil`. In the other, you use the value as a `T` under its original name. A `match` that needs to narrow a type must operate on a variable. To match on `xs[0]`, store it in a variable first, with `clone` if it doesn’t copy automatically. A `match` on a `rune` can omit `else`, just as it can for numbers and text.

```zr
showName(user: User?) {
  match user {
    nil => stdo.line("anonymous")
    User => stdo.line(user.name)
  }
}
```

## 8. Blocks that produce a value

A block is a piece of code, usually in braces, with a header that tells you what it does. You’ve seen `if`, `for`, and `match`. You’ll also see `async`, `defer`, and others. For a function, the header is its name. All blocks have the same shape, so once you can read one, you can read the others. The header comes first, followed by an optional label with `#`, the arguments, the body, and a final `rescue` if you want to handle a failure.

Every block opens a scope, the region where the names you declare inside it exist. You can also open one in the middle of your code with just a pair of braces. (The converse doesn’t always hold. Some scopes aren’t blocks.) Inside a block, you can freely read and change variables from outer scopes. Unlike PHP’s `use`, Zerulean doesn’t require you to declare which ones. The only exceptions are `async`, `fiber`, and `thread`, which can keep running long after the surrounding code has moved on (see [Concurrency](#17-concurrency)).

### Where a `return` goes

An `if`, `for`, or `match` can produce a value. When something expects a block’s result, a `return` inside the block supplies that result and the function continues. If the block just runs code, nothing expects a result, so the `return` passes through to the enclosing scope. In `async`, `fiber`, and `thread`, a `return` ends the task, so it can’t pass through. A `defer` also stops it because it runs at the end of the scope.

```zr
finalPrice(isMember: bool, quantity: i32): i32 {
  if quantity == 0 { return 0 }      // exits the function

  price := if isMember {
    discount := 20
    return 100 - discount           // gives price the value 80
  } else {
    return 100
  }
  return price * quantity
}
```

When you use a `for` as a value, the first `return` ends the loop and supplies the result. If the loop finishes without finding anything, the result is `nil`.

```zr
main() {
  numbers := [-3, 5, 8]
  first := for n in numbers { if n > 0 { return n } }   // 5, of type i32?
}
```

To exit the function from inside a block whose value is expected, write `return#`. You don’t repeat the function name, so renaming the function won’t force you to update its exit points. To choose a target among several blocks, give the target a label. Attach it to the opening keyword or put it before the braces of a standalone block. Then use `return#label`.

```zr
find(rows: i32[][], x: i32): text {
  location := for#rows row in rows {
    if row.len() == 0 { return# "there’s an empty row" }   // exits find

    position := for n, i in row {
      if n < 0 { return#rows "row discarded" }             // supplies location
      if n == x { return i }                               // supplies position
    }
    if position != nil { return "at position {position}" }   // supplies location
  }
  return location ?? "not found"
}
```

Two loops here have results that go into variables, `location` and `position`. A plain `return` goes to the nearer of the two. `return#rows` skips the inner loop and `return#` skips both. You can use `return#` inside a task or callback, but it goes only as far as that task or callback. Each has its own control flow. Neither can make the outer function return, since it may already have finished.

### Arrows

In an `if` or `match` branch or the body of a `for`, `=> expression` is shorthand for a `return` with that expression. Like `return`, it supplies the value where it’s expected. If nothing expects a value, the arrow just evaluates the expression. You can mix branches that use braces with branches that use arrows.

```zr
main() {
  n := readNumber()
  sign := if n < 0 => -1 elif n > 0 => 1 else => 0

  price := match n {
    0 => 100
    1, 2 => {
      logNumber(n)
      return 80
    }
    else => 50
  }

  if n == 0 => notifyUser()
}
```

The last line produces nothing. As in TypeScript, an arrow can have type `void`, so a call that returns no value can go there too.

An arrow supplies a value to the block itself. It doesn’t return from the function. If nothing expects the block’s value, the block has type `void`, as in `match(): void`. Each arrow simply evaluates its expression. Zerulean discards the value without checking its type, and execution continues after the block. So `for x in xs => logValue(x)` runs through every element even if `logValue` returns something. This works like `=>` in a Rust `match` or `->` in a Kotlin `when`. To exit the function here, write `return` inside braces. That lets the `return` pass through to the outer scope.

Several headers can share one body. Read them from left to right, with each header enclosing the next. If you chain headers this way and put a single arrow at the end, the value goes straight to where it’s needed. If there’s a `??`, it gets the value before the variable does.

```zr
main() {
  rows := [[1, 2], [3, 4]]
  found := (for row in rows for n in row if n == 3 => true) ?? false
}
```

This searches all the rows. Putting an arrow after each header changes the behavior because each arrow acts as a `return` to its enclosing block. In `for row in rows => for n in row if n == 3 => true`, the outer `for` would return the result of the loop over the first row and stop there, even if that result were `nil`. A `for` doesn’t skip `nil` results and keep looking.

### The result type

If every path through a block produces a value of type `T`, the result type is `T`. If any path ends without producing a value, the type is `T?`. That’s why `if ready => 1` without an `else` gives you an `i32?`. If it produces two values, the `else` is required. If no path produces a value and you still use the block as a value, the code does not compile.

You can annotate the variable that receives the value or the header of the block that produces it.

```zr
main() {
  ready := hasData()
  n: i32 = if ready => 1 else => 0
  name := if(ready): text { return "yes" } else { return "no" }
}
```

If you specify `T`, every path must produce a `T`. With `T?`, some paths can produce nothing. When the block wraps its result, the header gives the type the body produces. What you receive includes the wrapper.

| Block with a body of type `i32` | What you receive |
|---|---|
| `if`, `for`, `match` | `i32`, or `i32?` if any path produces no value |
| `async`, `fiber`, `thread` | `Async<i32>`, a task |
| `checked` | `Result<i32>`, either the number or the error |

A `break` can leave a block without an expected value, so the compiler checks for it. In a `for` used as a value, it flags every `break` that could end the loop without supplying a value. If the required type also rules out `nil`, that’s an error. In a `match` used as a value, you can’t target the `match` with a `break`.

The compiler also warns you when a block just wraps a call, as in `x := { return calculate() }`, because you can remove the braces without changing the behavior.

## 9. Errors and cleanup

Zerulean distinguishes two situations. Ordinary errors, such as mistyped input, are values a function returns for you to check, as in Go. Exceptional failures interrupt execution. You raise them with `raise` and handle them with `rescue`. Each operation always fails in the same way. Whether you capture the error in a variable has no effect on whether the operation raises a failure or returns an error.

### Errors as values

A function that can fail may return an `Error?` alongside its result, with `nil` indicating success. Use the keyword `error` to create a basic error, as in `error("…")`.

```zr
readAge(input: text): i32?, Error? {
  n, e := input as i32
  if e != nil { return nil, e }
  if n < 0 { return nil, error("age cannot be negative") }
  return n, nil
}

main() {
  age, e := readAge("42")
  if e == nil { stdo.line("They’re {age} years old") }
}
```

`as` converts a value to another type and checks that the conversion is possible. It produces a `Result`.

`Error` is an explicit interface with a single method, `errmsg()`, which returns the message. The basic error created by `error("…")` implements it. To define your own error, name the interface in a struct declaration. That way, no struct implements it by accident. The method name is a single word, like SQLite’s `sqlite3_errmsg()`, to avoid clashes with a `text()` or `message()` method the struct might use for something else.

```zr
pub explicit interface Error {
  errmsg(): text
}

pub struct InsufficientFunds: Error {
  pub shortfall!: i64
}

pub InsufficientFunds.errmsg(): text => "short by {this.shortfall} cents"
```

### `Result`

Built-in operations that can fail in an expected way produce a `Result<T>`. These include `as`, `checked`, `lock`, and waiting for a task. A `Result<T>` is a single value that holds either a successful result of type `T` or an error, never both. The error always has type `Error`, so `Result<T>` is equivalent to `Result<T, Error>`. Errors don’t carry a call stack because capturing one is expensive. The return value and the error travel separately. `T` describes what the block returns, whether that’s a number, a tuple, or nothing at all. An error doesn’t change its shape.

Destructuring a result gives you two things, the value and the error, like the pair `(T?, Error?)`. The error tells you which outcome you got. If it’s `nil`, the operation succeeded, even if the value can also be `nil`, as when `tryPop()` removes an element whose value is `nil`. A `Result<void>` has no value to give, so you write `err := f()`, or `_, err := f()`. If the value is a tuple, you get the whole tuple in the first position, or you can destructure it right there.

```zr
main() {
  n, e := "42" as i32
  if e == nil { useValue(n) }           // n is now an i32

  t := async divideWithRemainder(10, 3)   // divideWithRemainder returns (i32, i32)
  (quotient, remainder), err := t.wait()
}
```

As soon as you check directly that the error is `nil`, the compiler knows the operation succeeded and lets you use the value as a `T`.

If you don’t capture a `Result`, the compiler warns you, as Rust does. For example, this happens if you write `lock(accounts) { … }` or `t.wait()` with nothing on the left. If you leave it that way and an error occurs, the error is lost. In the case of `lock`, the body doesn’t run. To ignore the result deliberately and silence the warning, capture it with `_ :=`, like Rust’s `let _ =`.

```zr
_ := t.wait()
```

Your own functions return whatever you choose. A function that declares `Result<T>` constructs it using the same pair syntax. Write `return value, nil` for success and `return nil, err` for an error, like Rust’s `Ok(value)` and `Err(e)`. If `T` is `void`, `return nil` signals success. Besides converting text to numbers, `as` can validate external data against a union. Given `type Mode = "read" | "write"`, the conversion `mode, e := input as Mode` produces an error if `input` is neither of those values.

For functions that return `T?` and `Error?`, the compiler can draw the same conclusion when it can prove that every return supplies exactly one of the two. `readAge` meets that condition, so you can use `age` directly. The signature alone isn’t enough to tell. There’s also no general rule about what accompanies an error. In chapter 5, `divide` returns `0` alongside its error because its signature promises an `i32`.

### `raise` and `rescue`

Use `raise` to raise a failure from text or any `Error`. A `rescue` after a block protects that block’s body, not its header. If the condition of an `if` or what a `for` iterates over fails, the failure goes up. If the body fails, the `rescue` runs and can supply a replacement result. Otherwise, you get the normal result. With `rescue(e)`, you receive the error through the `Error` interface, regardless of the underlying struct. It comes in a box, like Rust’s `Box<dyn Error>`.

```zr
load(path: text): i32 {
  if path == "" { raise "missing path" }
  return countLines(path)
} rescue(e) {
  logError(e)
  return 0
}

main() {
  n := { return load("data.txt") * 2 } rescue => 0

  { process(n) } rescue(e) {
    logError(e)
    raise e
  }
}
```

Any block can have a `rescue`. Use an arrow when a single expression supplies the result. Write `raise e` to raise the same error again so an outer handler can deal with it.

A failure propagates up the call stack to the nearest active `rescue`. If `countLines` fails, `load` handles the failure. It never reaches `main` unless `load` raises it again. This lets a server, for example, contain a failure in one request and keep running.

In an `if` with several branches, where you put the `rescue` determines what it protects.

```zr
main() {
  ready := hasData()
  x := readNumber()
  y := readNumber()

  // protects only the first branch
  a := if ready { return calculate() } rescue { return 0 } else { return load() }

  // protects both branches
  b := if ready { return calculate() } else { return load() } rescue { return 0 }

  // with arrows, each path produces a pair
  c, e := if y != 0 => x / y, nil else => nil, error("division by zero") rescue => nil, error("out of range")
}
```

When a chain of headers shares a body, the final `rescue` belongs to the last block, the one closest to the body. In `async if ready => x / y rescue => 0`, it protects the `if`, including the division.

### `defer`

Use `defer` to schedule work for the end of the scope where you write it.

```zr
process(paths: text[]) {
  for path in paths {
    file := open(path)
    defer file.close()
    if file.empty() { continue }
    readFile(file)
  }
}
```

The body of the `for` is a scope, so each file closes at the end of its iteration, even when `continue` cuts it short. To wait until another scope ends, use its label, as in `defer#rows`. As in Go and most other languages, a `for` has two scopes. A hidden header scope holds the header’s values for the entire loop. The body gets a fresh scope on each iteration. The label names the header scope, so `defer#rows` runs when the loop ends. Multiple `defer` statements in the same scope run in reverse order, like a stack of plates. The first one in is the last one out. That way, whatever you opened last closes first, since it usually depends on what you opened earlier. Go, C#, and Rust do the same.

A `defer` accepts a call or a block. Both forms mean the same thing. The call is a block without braces, as in `async f()`. The arguments are read only when the scope ends. Reaching the `defer` simply schedules the call. If a block contains only the call, the compiler warns you that the braces are redundant. Inside the block, a bare `return` ends only that deferred action. A `return` with a value does not compile, and you can’t use `return#` either, because the function has already decided what to return. A `break` or `continue` that targets an outer loop does not compile, even with a label.

Deferred actions run whenever their scope ends, whether it succeeds or fails. They run on normal completion, on `return`, `break`, or `continue`, and when a failure propagates, whether from a `raise` or a limitation. That’s their purpose. Even if something goes wrong, the connection still closes. They run before the same block’s `rescue`, as in Go, where `recover` lives inside a `defer`. If one deferred action fails, the others still run because each is independent. If a failure is already propagating and a `defer` also fails, the `rescue` receives the latest failure with the original chained to it. If nothing handles it, the message shows both, like Go’s `panic: … panic: …`. A `defer` is a block, and any block can have a `rescue`. You can handle a failure while closing a resource right there so it won’t mask the original failure.

```zr
defer { db.close() } rescue(e) {
  stdo.line("while closing: {e}")
}
```

`stdp.exit` and tasks cut short when `main` ends skip their `defer` blocks.

## 10. Numeric limits

You can combine integers of two different types without an explicit conversion if every value of one type fits in the other. For `usize` and `isize`, what counts is what fits on any machine. `u8` and `u16` go into `usize`, and `i8`, `i16`, and `u8` go into `isize`. Going from either one to another type takes a conversion. If some values might not fit, use `as` to convert one of the integers. It gives you either the number or an error.

```zr
main() {
  a := 10
  b: i64 = 20
  sum := a + b              // i64

  large := 500
  small, e := large as u8   // e holds an error because u8 only goes up to 255
}
```

Under this rule, you can’t mix `i32` and `usize` directly. You have to convert one of them.

When converting a float to an integer, `as` drops the fractional part and then checks whether the result fits. `1.9 as i32` gives you `1`, and `300.5 as i8` gives you an error because `300` won’t fit in an `i8`. `NaN` also produces an error. You can choose the behavior before the conversion. Use `round(x) as i32` to round first or `trunc(x) as i32` to make truncation explicit. Converting an integer to a float works as it does in Rust. If the number can’t be represented exactly, you get the nearest float without an error. Going from `f64` to `f32` also rounds, and gives an error if a finite number doesn’t fit.

```zr
import { round } from "zr:math"

main() {
  x := 2.7
  a, e := x as i32            // 2
  b, e2 := round(x) as i32    // 3
}
```

Each number type carries its limits: `i32:MAX`, `u8:MIN`, `f64:MAX`. To write a float with as many digits as you want, use `price.toFixed(2)`, which rounds and gives you text.

Math comes from `zr:math`. Its functions stand on their own, and `Math` has them too, in case a name gets in your way in that file. `Math:max(a, b)` is the same as `max(a, b)`.

```zr
import { sqrt, round, max, PI, Math } from "zr:math"

main() {
  stdo.line(sqrt(9.0))           // 3
  stdo.line(round(2.0 * PI))     // 6
  stdo.line(max(3, 7))           // 7
  stdo.line(Math:min(3, 7))      // 3
}
```

You’ll find the usual ones. All numbers have `abs`, `min`, `max`, `sign`, and `clamp`. `sqrt` and `pow` work on integers too, where `sqrt` rounds down. Floats also have `floor`, `ceil`, `round`, `trunc`, `exp`, `ln`, `log2`, `log10`, `log`, `cbrt`, `hypot`, the trigonometric functions (`sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2(y, x)`, `sinh`, `cosh`, and `tanh`), `toRadians`, `toDegrees`, `isNaN`, `isInfinite`, and `isFinite`. An integer power that won’t fit is a limitation, like any other calculation.

### Bits

Integers have the usual bitwise operations: `&`, `|`, `^` (one or the other, but not both), `<<`, and `>>`. Each has its assignment form, such as `|=`.

```zr
READ! := 1
WRITE! := 2

main() {
  access := READ | WRITE
  if access & WRITE != 0 { stdo.line("can write") }
  access ^= WRITE            // takes it away
  stdo.line(access << 3)     // 8
}
```

`access & WRITE != 0` compares the result of `&`, as in Rust. C and JavaScript would read it the other way around, which is a classic mistake. `>>` keeps the sign on signed integers, and shifting by as many bits as the type has, or more, is a limitation. `bool` also has `&`, `|`, and `^`, which always look at both sides. `~x` flips every bit of an integer, as in C and JavaScript, and `!` is for `bool` and for asking whether an optional is empty. You can write a number in binary, `0b1010`, as well as in hexadecimal, `0xff`, and separate the digits with `_`, as in `0x3F20_001C`. There are methods for counting and rotating bits as well: `countOnes()`, `countZeros()`, `leadingZeros()`, `trailingZeros()`, `rotateLeft(n)`, and `rotateRight(n)`.

Dividing an integer by zero stops the calculation. In development builds, so does an arithmetic result that won’t fit in its type. Zerulean calls this a *limitation* because it reflects a limit of the machine and doesn’t necessarily mean you’ve made a mistake. As in Rust, development builds check addition, subtraction, and multiplication for overflow. Optimized builds skip the check and let the number wrap around, as in Go, C#, and Java. For example, `2147483647 + 1` gives you `-2147483648`. Dividing by zero or dividing the smallest integer by `-1` always stops the calculation, even in optimized builds, as in Rust. Use `checked` if you always need to know when a calculation overflows. Integer division by a literal zero, as in `10 / 0` or `10 % 0`, does not compile. Floats have no such limitation. `1.0 / 0.0` gives infinity with the appropriate sign, and `0.0 / 0.0` gives NaN, short for “not a number.”

You can handle a limitation with `rescue` like any other failure. To receive it as a value without checking each operation by hand, use `checked`.

```zr
sumAll(xs: i32[]): i32?, Error? {
  return checked {
    total := 0
    for x in xs { total += x }
    return total
  }
}

main() {
  sum, e := sumAll([1, 2, 3])
  if e == nil { stdo.line("{sum}") }
}
```

The body can contain loops and whatever else you need. Its `return` supplies the value to `checked`. Outside the block, you receive a `Result` containing either the number or the error.

By default, `checked` checks only arithmetic written inside its block. A function you call from there has its own scope, so overflow inside it has the usual behavior. To include calculations in those functions, specify a depth.

```zr
double(n: i32): i32 => n * 2

main() {
  n, e := checked({ depth: 1 }) double(2000000000)   // e holds the overflow error
}
```

`depth: 1` extends the checks to functions called directly from the block. Without it, `checked double(x)` is equivalent to `checked { return double(x) }`. Neither form checks anything, and the compiler warns you.

## 11. Memory

In Zerulean, every piece of data has an owner. That’s the variable, field, or function that holds it. You can do four things with the data. You can move it to another owner, lend it for a while, copy it, or share it.

### Moving and copying

Assigning a value to another variable moves it. The new variable owns it, and you can no longer use the old one. The exceptions are the few types listed below that copy automatically.

```zr
main() {
  a := [1, 2, 3]
  b := a          // moves the array, with a warning
  // readData(a)    does not compile because a no longer holds the array

  c := clone b    // copies the array, so b and c are independent
  n := 5
  m := n          // numbers copy automatically
}
```

Only numbers, `bool`, `rune`, enum cases, and unions made only of these or of literals copy automatically. An enum case is like a reference to its table. Everything else always moves, however small it is. That includes text, arrays, structs, tuples, and optionals like `i32?`. It also includes addresses (`@T`), the time types (`Time`, `Instant`, and `DateTime`), and fixed-size arrays, even though Rust copies them automatically. To keep both values, request a copy with `clone`. It copies everything the value owns, including any arrays and structs inside it.

The line `b := a` triggers a warning because all it does is rename the data. There’s no warning when the assignment achieves something. For example, a value that copies automatically leaves you with both, `b! := a` fixes the binding, `b: Shape = a` changes the type, and an assignment to an existing variable stores the value there.

### Borrowing and giving away ownership

When you pass data to a function, the function’s signature tells you what it will do with that data. The marker goes before the parameter type. For a method, it goes before the type the method belongs to.

| Parameter | Method | What it can do |
|---|---|---|
| `xs: i32[]` | `Counter.readCount()` | Read the value by borrowing it |
| `xs: &i32[]` | `&Counter.advance()` | Modify the value by borrowing it exclusively |
| `xs: *i32[]` | `*Counter.close()` | Keep the value by taking ownership |

Symbols describe how you can access data. Actions like `raise` and `rescue` are words. The call looks the same in all three cases.

```zr
count(xs: i32[]): usize => xs.len()

appendItem(xs: &i32[]) { xs.push(4) }

archive(xs: *i32[]) { saveToDisk(xs) }

main() {
  data := [1, 2, 3]
  appendItem(data)
  stdo.line("{count(data)}")   // 4
  archive(data)
}
```

`appendItem` changes the array that belongs to `main`. `main` still owns it and sees the change. `archive` takes ownership. If `main` used `data` again after that line, the code wouldn’t compile. To keep a copy, write `archive(clone data)`. Zerulean never clones a value for you, so every clone is visible in the code. The copies made by `fill` or `toSorted()` are part of what you ask them for. As in Rust, you can’t give away an element that’s still in an array, unless it copies automatically, because that would leave a hole. Clone it or remove it from the array.

A borrow that allows modification is exclusive. While it lasts, no one else can read or change the data. It can’t start until all read borrows have ended. As in Rust, several readers can borrow the same data at once. A local borrow ends at its last use, even if the block stays open. For the same reason, a call can’t take an exclusive borrow of a value in one argument and take the same value again in another, even for reading alone. As in Rust, you can pass two distinct fields of the same struct this way as long as neither contains the other.

### Moving a field out of a struct

If you own a struct, you can give away just one of its fields. You can still use the other fields, but you have to replace the missing one before you can use the whole struct again.

```zr
relocate(u: *User, newAddress: *User.address) {
  save(u.address)           // save requires *, so the field moves out
  stdo.line(u.name)         // the other fields are still there
  u.address = newAddress    // replaces the missing field
  saveUser(u)               // the struct is whole again
}
```

Even an optional field doesn’t reset itself to `nil`. You have to replace it like any other field, and `nil` will do, as in Rust. A fixed field can’t be replaced. If you’re going to need the whole struct, give away a copy with `clone` from the start. If you’ve borrowed the struct, you can’t move a field out of it because that would leave the owner with a hole. As in Rust, you can use `clone` to give away a copy instead.

### Views

A view lets you read all or part of a value without copying it. You get a view when you slice text or an array with a range. A function also receives a view when its text or array parameter has no marker.

```zr
struct Request { path: text }

main() {
  requestLine := "GET /portal"
  path := requestLine[4..11]      // a view of "/portal"
  s := Request { path: clone path }   // the field stores its own copy
}
```

You can store a view in a local variable, pass it as an argument, or return it as long as the original stays alive. You can also put a view inside an array, tuple, optional, or union, as in Rust’s `Vec<&str>`. If the container can’t keep the view, the code does not compile and the compiler asks you to use `clone`. A field owns its data. That’s why you write `clone` when creating a `Request` from a view. With a literal, as in `Request { path: "/" }`, you don’t need it.

When a function returns borrowed data, you need to know where it came from. You can use the result only while its source is alive. You don’t have to write anything extra. The compiler infers the source from the function body by tracing the value, even if you’ve renamed it, extracted it, or passed it through other calls.

```zr
longer(a: text, b: text): text {
  if a.len() >= b.len() { return a }
  return b
}
```

Here the result can come from `a` or `b`, so it lives only as long as both do. Using it after either one is gone does not compile. If you need it for longer, write `clone longer(a, b)`. Where there’s no body to inspect, as in an interface or a callback type, Rust’s rule applies. A single borrowed input is the source of the result. For a method, the source is `this`. Otherwise, the code does not compile and you need to return an owned value with `clone`. A method with `&this` can also return an exclusive borrow of part of `this`. Put `&` on the return type, as in Rust’s `get_mut`.

```zr
struct Row { n: i32 }
struct Table { rows: Row[] }

&Table.first(): &Row => this.rows[0]
```

### Callbacks

When you store or return a callback, there’s no telling when it will run. It takes ownership of the data it uses, so that data is no longer available outside the callback. If you still need it, clone it first.

```zr
main() {
  data := [1, 2, 3]
  copy := clone data
  onSave(() => readData(copy))   // the callback takes ownership of copy
  readData(data)                 // data is still here
}
```

If the callback runs right away, like the one in `xs.map(…)`, it behaves like any other block and you keep everything.

### Sharing with `ref`

When several parts of your program need the same data, share it with `ref`. The expression `ref x` puts `x` in a shared box and gives you a handle. The value moves into the box, so you can no longer use `x` unless it copies automatically. This is shorthand for `Ref:new(x)`. To get another handle to the same box, apply `ref` to one you already have, or use `clone`, which also works for `iref` and `vref`. All the handles point directly to the same box.

```zr
struct Counter { n: i32 }

main() {
  a := ref Counter { n: 0 }
  b := ref a              // another handle to the same box
  err := lock a.write {
    a.write.v.n += 1
  }
  n, err2 := lock b.read {
    return b.read.v.n     // 1 because it’s the same box
  }
}
```

Writing `third := b` doesn’t share anything. It moves the handle, so `b` becomes unusable, just as it would with any other value. As in Rust, passing a handle to a function that only reads or modifies the data doesn’t create another handle either. Like `ref a`, `clone a` gives you another handle of the same type without acquiring the lock. It’s the equivalent of Rust’s `Arc::clone`. By contrast, `Ref:new(a)` creates a new box that holds the handle `a` and gives you a `Ref<Ref<Counter>>`.

You can access the contents of the box only through one of its gates and only while holding its lock. Gates are fixed fields on each handle. Use `read` for reading and, on a `ref`, `write` for writing. Both lead to the same data and the same lock. Pass a gate to `lock` and use its `.v` field to access the value inside the block. See [Concurrency](#protecting-shared-data) for the full locking rules.

```zr
pub struct RefLock<T>: MustLock<T> {
  pub v: T
}

pub struct VRef<T> {
  pub read!: RefLock<T>
}

pub struct Ref<T> {
  pub read!: RefLock<T>
  pub write!: RefLock<&T>
}

pub struct IRef<T> {
  pub read!: RefLock<T>
  pub v!: T
}
```

Borrowed data follows the parameter rules even in a type argument. An unmarked type allows only reading. With `&`, you can modify the value. `RefLock<T>` gives you read access, and that restriction extends to every field. You can’t assign to a field, call `push` on a nested array, or call an `&` method. `RefLock<&T>` gives you write access. Rust makes the same distinction with `&T` and `&mut T`.

There are three kinds of handles, each with its own keyword.

| | `ref` | `vref` | `iref` |
|---|---|---|---|
| Type | `Ref<T>` | `VRef<T>` | `IRef<T>` |
| What it represents | A shared box | A read-only handle to a box others can write to | A frozen box that no one can ever write to |
| `read` | Yes | Yes | Yes, without acquiring a lock |
| `write` | Yes | No | No |
| Created with | `Ref:new(x)` or `ref x` | `VRef:new(r)` or `vref r` | `IRef:new(x)` or `iref x` |

`VRef` is the basis for the other two. It has only what all three share, the `read` gate. `VRef:new` accepts a `Ref` or an `IRef`. Once you have a `vref`, you can’t turn it back into a `ref` or an `iref`.

A function that only reads data asks for the read gate. Any of the three handles will do because they all have the same gate. Passing `r.read` lends the gate for the duration of the call. To store it or send it to another task, clone it. The cloned gate is another handle with the same access rights, and it keeps the box alive.

```zr
total(p: RefLock<Counter>): i32 {
  n, err := lock p {
    return p.v.n
  }
  if err != nil { return 0 }
  return n
}

main() {
  r := ref Counter { n: 3 }
  i := iref Counter { n: 5 }
  a := total(r.read)
  b := total(i.read)
  reader := clone r.read    // another read-only handle
}
```

You can read an `iref` directly through `.v` without a lock. It never lends `v` with `&`, so `config.v.name = "other"` does not compile, just as with Rust’s `Arc<T>`. Its `read` gate lets you use it wherever a read gate is required, and `lock` on that gate acquires nothing. Everything inside is frozen except values with their own locks, such as a `Ref`, and atomic values. Those can still change through their own `lock` or atomic operations. If you already have the `iref`, `lock i.read { … }` is redundant and the compiler warns you. Applying `ref` to an `iref` does not compile because it’s already a box. Use `clone` to get another handle to an `iref`.

```zr
struct Config {
  name: text
  visits: Ref<Counter>
}

main() {
  config := iref Config {
    name: "zerulean",
    visits: ref Counter { n: 0 }
  }
  stdo.line(config.v.name)     // no lock
  err := lock(config.v.visits.write:{v: c}) {
    c.n += 1
  }
}
```

The optional `:{v: c}` is inline destructuring. It gives the gate’s `v` field a short name that’s valid only while you hold the permit.

When you compare handles, `==` looks at what’s visible on the handle itself, namely which box it points to. The contents stay behind the lock and aren’t read. `===` compares the addresses of the two objects, so two handles to the same box give you `false`.

```zr
a := ref 5
b := ref a
c := ref 5
sameBox := a == b      // true
otherBox := a == c     // false
sameHandle := a === b  // false because these are distinct handles
```

To compare the contents, acquire the locks and compare the values.

Inside a `lock`, you don’t own the contents of the box. If a function requires `c: *Counter`, then `take(a.write.v)` does not compile. As in Rust, moving the value out of the box would leave a hole. Write `take(clone a.write.v)`.

### Storing data separately with `Box`

A struct stores its fields inline. That’s why a field can’t have the same type as its enclosing struct. A `Node` would have to fit inside another `Node`, and so on forever. The compiler rejects this. A list, a tree, or an interpreter’s AST needs a way to store the next node separately. That’s what `Box<T>` is for. Create one with `Box:new(value)` and read its contents by calling it like a function.

```zr
struct Node {
  value: i32
  next: Box<Node>?
}

sum(n: Node): i32 {
  if n.next == nil { return n.value }
  return n.value + sum(n.next())
}

main() {
  list := Node {
    value: 1,
    next: Box:new(Node { value: 2, next: nil })
  }
  stdo.line("{sum(list)}")   // 3
}
```

`Box` needs neither special language support nor `unsafe`. It’s a struct written in ordinary Zerulean. It stores a function that returns the value. Its `[call]` invokes that function and lends the value. A field that holds a function already uses separate storage, which is enough to break the cycle.

### Pointers and `unsafe`

`@T` is the type of a memory address, `@x` is the address of `x`, and `p@` is the value at that address. In `@this.box`, the prefix `@` takes the address of the entire path. Read a trailing `@` from left to right like a field access. For example, `p@.value` is the `value` field of the data at `p`. You can freely take an address and pass it around. You can dereference it only inside an `unsafe` block because the compiler can’t guarantee that the data it points to is still alive. Rust treats raw pointers the same way.

```zr
main() {
  x := 5
  p := @x
  // stdo.line("{p@}")    does not compile because dereferencing @ requires unsafe
  unsafe {
    stdo.line("{p@}")
  }
}
```

You can also put `unsafe` before a function declaration. You can call that function only from an `unsafe` block. The requirement stops at the block boundary. A safe function can make the call inside its own `unsafe { }` without becoming `unsafe` itself.

A callback that uses an `@` captures the address alone. It doesn’t keep the data alive.

`unsafe` enables a fixed set of operations. It’s Rust’s set minus C unions, which Zerulean doesn’t have because its unions always know what they hold. You can dereference an `@`, call a function marked `unsafe`, take a `lock` on an address you stored earlier, and access a mutable module variable without `lock`. The compiler still checks everything else inside the block. If any task can access a mutable module variable, you must use `lock` or access it inside `unsafe`, as with Rust’s `static mut`.

Like `checked`, `unsafe` takes either a block on its own or options followed by a block. It has two levels. The distinction is whether you know the type of the data in memory. The default level, `structured`, works with structured memory. Each address comes from an actual object and has the declared type. Use `unstructured` for memory without that structure, such as a number turned into an address, bytes interpreted as another type, or code the compiler can’t see.

```zr
unsafe { x := p@ }
unsafe({ level: "unstructured" }) { … }
```

| Operation | In Rust | In Zerulean |
|---|---|---|
| Dereference an address | Dereference `*mut T` | `structured` |
| Call an `unsafe` function | `unsafe fn` | The level on the function |
| Access a module variable without `lock` | `static mut` | `structured` |
| Move within a single chunk | `ptr.add` | `structured` |
| Copy between addresses of the same type | `ptr::copy` | `structured` |
| Perform *volatile* reads and writes | `read_volatile` | `structured` |
| View memory as bytes | `slice::from_raw_parts` | `unstructured` |
| Work with uninitialized memory | `MaybeUninit` | `unstructured` |
| Get an address from a number | `n as *mut T` | `unstructured` |
| Interpret bits as another type | `transmute` | `unstructured` |
| Run assembly code | `asm!` | `unstructured` |
| Call C through its ABI | `extern "C"` | `unstructured` |

`unstructured` includes everything in `structured`. You can call a function marked with a level only from a block at that level or higher. Mark the function just as you would a block, by putting `unsafe({ level: "unstructured" })` before it. At neither level does the marker propagate to callers. If an `unstructured` block uses nothing specific to that level, the compiler warns you. The levels don’t provide a safety barrier. A mistake in `structured` can be just as serious as one in `unstructured`. The levels tell readers what to review.

Using an atomic or specifying the layout of a struct’s fields doesn’t require `unsafe`. The `#[layout("c")]` attribute gives the fields the same layout as in C. You need it to call C through its ABI, just like Rust’s `#[repr(C)]`.

```zr
#[layout("c")]
pub struct Point {
  x: f64
  y: f64
}
```

As in Rust, an attribute is a `#[…]` line before a declaration. Java uses `@` for annotations. Zerulean reserves `@` for pointers. A `#[` at the start of a line is easy to distinguish from the `#` attached to a keyword in `return#` or `defer#name`. Low-level operations come from `unsafe` functions modeled on Rust’s. They let you move between addresses, turn a number into an address to talk to hardware, view memory as bytes, perform *volatile* reads and writes, run assembly code, and call C through its ABI, as with Rust’s `extern "C"`. Whatever you do to an address is a method on `@T`: `p.add(n)`, `p.sub(n)`, `p.readVolatile()`, `p.writeVolatile(v)`, and copying between pointers. The rest are methods on `mem`, the memory facade, such as `mem.at<T>(n)`, `mem.bytes(p)`, `mem.uninit<T>()`, and `mem.reinterpret`, with two exceptions. You import assembly support from `zr:asm` and C libraries with `c:` ([chapter 14](#c-libraries)). `mem.alloc`, `mem.create`, and `dispose` are safe because they work through owners. Copying between pointers is `structured`. Using `mem.at`, viewing memory as bytes, and working with uninitialized memory are `unstructured`. With these operations, you can write drivers and Zerulean’s own standard library in Zerulean. You can also write your own `Ref`, `Queue`, or `Topic`.

As long as lock keys for an element are alive, as in `Lock:keys(@xs[0])`, you can’t change the length of `xs`, even if it has spare capacity. The element could move. A bare `@` without lock keys doesn’t prevent this. If the array grows and the element moves, the address becomes invalid.

### Low-level memory with `mem`

`mem` gives you direct access to system memory. It’s the low-level API for unsafe operations. For safe separate storage, use `Box:new`. There’s nothing special about `mem`. It’s a constant written in Zerulean, `pub mem! := SystemMem {}`. Import it from its module with `import { mem } from "zr:memory"`.

`mem.alloc<T>(n)` requests a chunk for `n` elements and follows the array rules. `n` is the capacity. By default, the chunk starts empty, with a length of 0. To give it initial values, supply a fill value or a function to run at each index.

```zr
import { mem } from "zr:memory"

main() {
  zeros := mem.alloc<i32>(10, { fill: 0 })
  doubles := mem.alloc<usize>(4, { map: (i) => i * 2 })
  emptyChunk := mem.alloc<i32>(8)    // capacity 8, length 0
}
```

With `fill`, the chunk takes ownership of the fill value and clones it for each position, like Rust’s `vec![x; n]`. The type must therefore support cloning. If the chunk grows beyond its capacity, it may move to a different region of memory, like a `Vec`. Any `@` pointers into the old chunk become invalid, even if the new address happens to be the same. When you drop the chunk, either at the end of its scope or with `.dispose()`, each element up to its current length runs its `[dispose]` once, from first to last. Zerulean then frees the memory.

`create(value)` stores an existing value and returns an owner. This differs from a `Box`. The owner returned by `create` is a low-level object tied to its allocator. A `Box` is a safe link from one struct to another. The owner remembers which allocator it came from. It drops automatically at the end of its scope, or you can drop it with `.dispose()`. If memory runs out, `alloc` and `create` stop the program. `tryAlloc` and `tryCreate` return `nil`. A zero-sized type requests no memory, and `n = 0` gives you an empty chunk. If multiplying `n` by the element size overflows, the program stops just as it does when memory runs out. Dropping an arena while owners it created still exist does not compile because those owners borrow the arena.

### Other allocators with `Memory`

`Memory` is the interface for anything you can request memory from. It’s explicit and requires just two operations, reserving a region of memory and giving it back. `create`, `alloc`, and their `try` variants are extensions of `Memory`. You write them once and every allocator gets them. Code that needs memory takes an allocator as a parameter. The caller decides where the memory comes from.

```zr
import { mem, Memory, ArenaMem } from "zr:memory"

load(m: Memory) {
  a := m.create(5)
  xs := m.alloc<i32>(100)
}

main() {
  load(mem)                 // system memory
  arena := ArenaMem:new()
  load(arena)               // the same function with an arena
}
```

`SystemMem` represents system memory, and `mem` is its ready-to-use instance. `ArenaMem` requests large blocks and hands out pieces of each one. When it runs out of space in one block, it requests another. Dropping the arena returns all the blocks together. This works well when many objects share the same lifetime. Each owner the arena creates runs its `[dispose]` at the usual time. Only the memory waits until the end.

To write your own allocator, declare a struct that names `Memory` in its declaration and implements these two methods.

```zr
pub explicit interface Memory {
  reserve(bytes: usize, align: usize): @u8?
  unsafe release(p: @u8, bytes: usize, align: usize)
}
```

### Assembly with `Asm`

Import `Asm` from `zr:asm`. It provides three functions. `Asm:exec<T>("…")` runs processor instructions and requires `unsafe` at the `unstructured` level. Insert variables with `{name}` as you would in any text. The result goes in `{out}` and has type `T`. Without a type, the call returns nothing. `Asm:arch()` tells you which processor you’re compiling for. `Asm:has("…")` checks whether the processor running the program supports a particular instruction. Registers that the instructions alter besides their operands go in the options, `{ clobbers: ["x0"] }`.

```zr
import { Asm } from "zr:asm"

sum(a: u64, b: u64): u64 {
  return unsafe({ level: "unstructured" }) {
    return match Asm:arch() {
      Arm64 => Asm:exec<u64>("add {out}, {a}, {b}")
      X64 => Asm:exec<u64>("lea {out}, [{a} + {b}]")
      else => a + b
    }
  }
}
```

Each processor family has its own instruction set, so the compiler resolves `arch()` at compile time. Only the branch for the target processor remains. The compiler doesn’t even translate the other branches. The result is an enum with cases `Arm`, `Arm64`, `X86`, and `X64`. Processors within a family can differ in the extra instructions they support, such as encryption instructions. You can only check for those at runtime. That’s what `has` is for.

## 12. Arrays

You can write an array of `T` as `T[]` or `Array<T>`. Both denote the same type. An array has a single owner, can grow, and can change. Its owner and anyone who receives it with `&` can modify it. An unmarked `T[]` parameter and a slice are both read-only views.

```zr
main() {
  xs: i32[] = []
  xs.reserve(5)              // reserves space but leaves the array empty
  xs.push(10, 20, 30)
  xs.pushStart(5)            // [5, 10, 20, 30]
  xs.pushAt(1, 7)            // [5, 7, 10, 20, 30]

  last := xs.pop()           // 30
  first := xs.popStart()     // 5
  middle := xs.popAt(1)      // 10

  xs[0] = 8                  // [8, 20]
  stdo.line("{xs.len()} {xs.cap()}")
}
```

`xs.swap(i, j)` swaps two positions without copying anything. `push` adds one or more elements at the end, `pushStart` at the beginning, and `pushAt` at the index you specify. `pop`, `popStart`, and `popAt` remove and return the element at the corresponding position. If the array is empty, `pop` stops with an error, just like an out-of-bounds access. If the array might be empty, use `tryPop()`. It returns a `Result<T>` containing the element or the error, so you can tell an error apart from an element whose value is `nil`. Zerulean already has `nil` and optionals, so it doesn’t need a type like Rust’s `Option`. The same rule applies to `popStart` and `tryPopStart()`.

The length, `len()`, tells you how many elements the array holds. Call it with parentheses. It returns a `usize`. The capacity, `cap()`, tells you how many elements fit in the space already reserved. You can read only within the current length. Removing elements or emptying the array reduces the length but leaves the capacity available for future additions. Only the owner and anyone who has the array with `&` can use `cap()` and `reserve()`. A view has neither method. An invalid index in `xs[i]` or `popAt` is a limitation. The operation stops with an error you can handle with `rescue`. It doesn’t return `nil` because `nil` may be a valid element of the array.

Arrays provide only the essentials directly: indexing, slices, length, reserved space, and adding, removing, and swapping elements. Everything else is an extension of `Iterable<T>`, so it works on anything you can iterate over: `get`, `contains`, `indexOf`, `map`, `filter`, and `toSorted`. These come with the language, and you use them without importing them. There are three caveats. `filter` takes ownership of the array if its elements don’t copy automatically. To keep the array, write `(clone xs).filter(f)`. A fixed-size array has no `filter`. And a type can bring its own version. In text, `contains` and `indexOf` look for other text and there’s no `get` (use `s.bytes().get(i)`), and in a map, `get` and `contains` go by key.

`xs.get(i)` lends you the element or gives you an error, for when the position may not exist: `x, e := xs.get(3)`. To keep the element, write `x, e := clone xs.get(3)`. If the element is a tuple, take it apart after checking the error. `indexOf(x)` gives you the position of the first element that is equal, or `nil`.

`xs.sort()` sorts the array itself, while `xs.toSorted()` leaves `xs` as it is and gives you a new one, as in JavaScript. Both accept your own order: `people.sort((a, b) => a.age < b.age)`. Without one, the element must have an order.

What doesn’t belong to one particular array is called on `Array`. `Array:fill(xs, 0)` fills every position, and `Array:join(parts, [0])` joins several arrays with a separator.

```zr
main() {
  xs := [1, 2, 3]
  ys := xs.map((x) => x + 1)
}
```

A `for x in xs` loop borrows the array for the duration of the loop, so changing it inside the loop does not compile, just as in Rust. To change elements or grow the array as you go, iterate by index.

```zr
main() {
  xs := [1, 2, 3]
  // for x in xs { xs.push(x) }   does not compile because the loop borrows xs
  i: usize = 0
  for i < xs.len() {
    xs[i] += 1
    if xs[i] < 3 { xs.push(10) }
    i += 1
  }
}
```

### Fixed-size arrays

`T[N]` includes the length in the type. It follows Rust’s rules in every respect except that it doesn’t copy automatically. It lives inline and needs no separate storage. It supports operations that preserve length. You can read and write by index, use `len()` and `for`, call `map` to get a `U[N]`, use `swap`, sort, and search. There’s no `push`, `pop`, insertion, or removal.

```zr
sum<N>(xs: i32[N]): i32 {
  total := 0
  for x in xs { total += x }
  return total
}

main() {
  xs: i32[4] = [1, 2, 3, 4]
  xs[0] = 10
  // xs.push(5)          does not compile because the length is fixed
  list := xs.toArray()   // a separate i32[]
  list.push(5)
  ys, err := list as i32[4]   // error because list has 5 elements
  stdo.line("{sum(xs)}")      // 19
}
```

A function can take a length as a type parameter, `<N>`, just as it can take a type. To convert to a `T[]`, explicitly request a copy with `xs.toArray()`, like Rust’s `to_vec()`. To convert back, use `as`. It produces an error if the length doesn’t match. Where an unmarked `xs: i32[]` is expected, you can lend a fixed-size `T[N]` of the corresponding element type as a read-only view without copying. Memory operations also follow Rust. `xs.copyFrom(ys)` copies from another array of the same length, and `xs.swap(i, j)` swaps two positions. With pointers inside `unsafe`, `p.copyTo(q, n)` copies even if the two regions overlap. Use `p.copyToNonOverlapping(q, n)` for a fast copy when they don’t. Both copy the bytes without cloning or dropping what was at the destination, so they only work for types with nothing to drop.

### Maps and sets

A `HashMap<K, V>` stores values by key, and a `HashSet<T>` stores elements without repeats. You import both.

```zr
import { HashMap, HashSet } from "zr:collections"

main() {
  ages := HashMap<text, i32>:new()
  ages.set("Ana", 31)                 // adds or replaces
  ages.set("Luis", 28)

  age, e := ages.get("Ana")           // the value, or the error that it's missing
  if e == nil { stdo.line(age) }

  for (name, n) in ages { stdo.line("{name}: {n}") }

  err := ages.trySet("Ana", 40)       // error: the key is already there
  n, missing := ages.remove("Eva")    // error: no such key

  seen := HashSet<i32>:new()
  seen.add(3)
  stdo.line(seen.contains(3))         // true
}
```

`set` doesn’t return the previous value, because a `nil` could mean either that nothing was there or that a `nil` was. For the same reason, `get` gives you the value and an error, as it does for arrays. That way, a stored `nil` can’t be confused with a missing key. There is no `ages["Ana"]`. Brackets are for a position, and a map has to search for its key.

`getOrSet` lends you the value so you can change it, and creates it first if the key was missing. Use it for grouping, `groups.getOrSet("red", []).push(car)`, and for counting, `counts.getOrSet(word, 0) += 1`. The second form works with any method that lends with `&`, and it adds in place, not to a copy. It doesn’t work with `=`. To replace a value, use `set`.

A map also has `contains(k)`, which looks for the key, `keys()`, `values()`, `len()`, and `clear()`. A set has `remove`, `len()`, and `clear()`. `trySet`, `getOrSet`, and `tryAdd` are shortcuts for the above. You can iterate over both, so `map`, `filter`, and the other extensions work too. They go in the order you added things, and two are equal if they hold the same things in any order.

A key must be `Hashable`. That covers integers, `bool`, `rune`, text, enums, and tuples, optionals, arrays, and structs made only of those. Floats don’t qualify because of `NaN`, and a tuple can have up to twelve parts. For now, a type that defines its own `[==]` doesn’t qualify either, because the map searches by a hash that might not match that equality.

## 13. Text

Zerulean builds text on top of an array. That’s where most of its rules come from, including who can read, modify, or grow it and how methods such as `len()`, `push()`, and `pop()` work. Text adds one constraint. The result must still be valid text.

The usual type is `text`, another name for `utf8`. It stores bytes. There’s also `utf16`, which stores 16-bit units, and `utf32`, where each unit is a rune. A rune is a Unicode character such as `ñ`. It has type `rune`, occupies four bytes, and goes in single quotes. Inside a `text` value it can take up less space. For example, `ñ` takes two bytes. A symbol you see as a single unit, such as a family emoji, can consist of several runes.

```zr
main() {
  s := "Léo"
  stdo.line("{s.len()}")            // 4 because é takes two bytes
  b := s[0]                         // the byte for L
  for r in s.runes() { useValue(r) } // L, é, o

  s.push("s")                       // "Léos"
  last := s.pop()                   // removes the s

  data := s.toBytes()               // a copy as bytes
  data.pop()                        // s stays the same
}
```

Length, indexing, slicing, and a direct `for` loop all count the underlying array’s units. Those are bytes in `text`, 16-bit units in `utf16` (where an emoji can take two units), and runes in `utf32`. To view the same text another way without copying it, use `s.bytes()` for its bytes or `s.runes()` for its runes. You can write `s.runes()[5]`, but it counts from the beginning, so it costs more. To modify the units freely, get a copy with `s.toBytes()` or `s.toRunes()`.

`pop()` is the exception to counting bytes. It removes the last complete rune because removing half a character would leave invalid text. For the same reason, a slice that cuts a character in half, like `"ñ"[0..1]`, stops execution, and text doesn’t support `s[i] = b`.

You can borrow a literal for the entire lifetime of the program. If you store it in a field, the field gets its own text without an explicit `clone`.

### Joining, comparing, and converting text

`a + b` joins two text values into a new one. `a.push(b)` appends `b` to `a`. If the encodings differ, the left side determines the encoding and the compiler warns you that it’s converting the right side. `==` compares the contents even when the encodings differ.

Converting text between encodings never fails because all three can represent the same characters. You’ll find those functions on `Text`, with a capital T: `Text:toUtf8`, `Text:toUtf16`, and `Text:toUtf32`. Use `as` for conversions that can fail. For example, `n, e := "42" as i32` converts text to a number. The conversion `s, e := data as text` turns bytes into text if they’re valid UTF-8 and returns an error otherwise. To create a literal in another encoding, specify the type, as in `greeting: utf16 = "hello"`.

You also convert a rune with `as`. `n, e := 'ñ' as u32` gives you its number, `r, e := 241 as rune` goes back to the letter, and `s, e := runes as text` builds text from a `rune[]`.

To search, use `s.contains("sun")` and `s.indexOf("sun")`, which gives you the position, counted like `len()`, or `nil`. `Text:join(parts, ", ")` joins a `text[]`, the opposite of `split`.

The library adds `trim`, `split`, `replace`, `toUpper`, `toLower`, `startsWith`, and `endsWith`. The first five are extensions of `UTF`, the interface the three encodings share, so they work with all three.

### Handling potentially invalid text

A `text` or `utf16` value is always valid. You never need to check it. Data from outside your program, whether from C, an old file, or C#, might be malformed. You might get a `ñ` missing its second byte or half an emoji in 16-bit text. That data lives in its own type, `byte[]` or `u16[]`. These types make no guarantees and let you do anything, even cut a character in half. You have three options.

```zr
s, err := data as text         // strict conversion. If the data is malformed, s is nil and err tells you where
r, warning := Text:repair(data)  // r is always text. � replaces invalid sequences and warning reports whether repairs were needed
data                           // keep the original data so you can return it unchanged
```

None of these changes `data`. The same options apply to 16-bit data with `raw as utf16` and `Text:repair(raw)`. To work with malformed data without repairing it first, `byte[]` and `u16[]` support the same search, split, and trim operations as text. These include `split`, `trim`, `replace`, `startsWith`, and `endsWith`. Operations that need to identify individual letters, such as `toUpper`, are available only on text.

### Writing literals

Inside double quotes, Zerulean evaluates expressions in braces and inserts their values, as in `"Hello, {name()}"`. You don’t need a prefix. Numbers appear in their shortest form, as in Rust. `1.0` appears as `1` and `0.5` as `0.5`. For literal braces, use `\{` and `\}`. The other escapes are the familiar `\n`, `\t`, `\\`, `\"`, `\r`, and `\0`. You can also write a character by its code point. Always use six digits without braces, padding with leading zeros. For example, `\u0000F1` is `ñ` and `\u01F600` is 😀. Six digits cover all of Unicode.

Enclose multiline text in backticks. Interpolation works the same way.

```zr
main() {
  table := "users"
  query := `
  SELECT *
    FROM {table}
  `
  // "SELECT *\n  FROM users"
}
```

Indentation is measured from the column where the line that opens the literal begins. Here that’s the column of `query`. Zerulean removes spaces up to that column and keeps any extra spaces, so you can line up the text with your code. A line that starts before that column isn’t an error. It ends up flush left and the compiler warns you, so poorly indented HTML can end up entirely against the left margin. The newline after the opening backtick and the one before the closing backtick don’t count.

## 14. Modules and project structure

Each file is a module. As in JavaScript, use `import` to bring in names another file makes visible. If a name clashes with another, you can rename it with `as`.

```zr
// numbers.zr
pub sum(a: i32, b: i32): i32 => a + b
```

```zr
// main.zr
import { sum as sumIntegers } from "./numbers"

main() {
  stdo.line("{sumIntegers(2, 3)}")
}
```

Paths are relative to the importing file. Use relative paths for everything except libraries.

There’s no `export`. A visibility marker before the name determines where you can use it. There are four markers.

| Marker | Visible from |
|---|---|
| `prv` | The same type |
| `loc` | The same file |
| `itn` | The same package, like `internal` in C# |
| `pub` | Anywhere, including other libraries |

The default is `loc`. Struct methods and fields use the same markers. Only the struct’s methods can see a `prv` field. The entire file can see a `loc` field, and so on up the list of visibility levels.

Some names are available in every file without an import. Together they form the prelude, which provides what the syntax and basic input and output need. It includes the basic types, `error`, `Error`, and `Result`, `Async` and `Thread`, `Yield`, `Array`, `Iterator`, `Iterable`, `Box`, `Text` and `UTF`, the generic constraints (`Ordered`, `Equatable`, `Hashable`, `Textable`, and `Integer`), and `stdi`, `stdo`, `stde`, and `stdp`. The call `stdi.line()` reads a line and returns `text?`. An empty line gives you `""`, the end of input gives you `nil`, and you handle a read failure with `rescue`, as with C#’s `ReadLine()`. You import everything else from its module, so you can always see where each name comes from.

| Module | What it has |
|---|---|
| `zr:sync` | `Ref`, `IRef`, `VRef`, `RefLock`, `Lock`, `LockKey`, `LockToken`, `ActiveLock`, `LockOptions`, `Lockeable`, `MustLock`, `Atomic`, `CancelToken` |
| `zr:collections` | `HashMap`, `HashSet` |
| `zr:time` | `Time`, `Instant`, `DateTime`, `DateWalker`, `Weekday` |
| `zr:time/inaccurate` | The extensions that use average months and years |
| `zr:math` | `Math`, `sqrt`, `pow`, `abs`, `min`, `max`, `round`, `sin`… and `PI`, `TAU`, `E` |
| `zr:memory` | `mem`, `Memory`, `SystemMem`, `ArenaMem` |
| `zr:asm` | `Asm` |
| `zr:c` | `Extern` |

You never import a word of the language. `ref`, `iref`, `vref`, and `lock` always work. You do import their types when you write them, as in `total: Ref<i32>`. The examples in this document skip those imports to get to the point.

Project settings go in a YAML file called `zerulean.comp`. That’s where you declare package dependencies and compiler options.

### Rust libraries

You use Rust libraries (crates) like any other module. The `rust:` prefix distinguishes them from Zerulean modules.

```zr
import { Router, serve } from "rust:axum"
import { get } from "rust:axum/routing"
```

Declare crates in the `rust:` section of `zerulean.comp`, with their versions and *features*, as in Cargo. An adapter reads the crate’s published description, and the compiler generates ordinary Rust calls with no intervening ABI. You don’t see the bridge in your Zerulean code. An `Option<T>` comes through as `T?` and a Rust `Result` as a Zerulean `Result<T>`, with the error converted to an `Error`. A `String` becomes `text`. An `&str` is a view on the way in and a copy in `text` on the way out. Macro support comes later.

### C libraries

Import C libraries the same way, with the prefix `c:`. You don’t need to write the signatures. The compiler reads them from the library’s header, as with Zig’s `@cImport` or Go’s cgo.

```zr
import { sqlite3_libversion_number } from "c:sqlite3"

main() {
  unsafe({ level: "unstructured" }) {
    stdo.line(sqlite3_libversion_number())
  }
}
```

Calling C requires `unsafe` at the `unstructured` level because the compiler can’t see what happens inside the call. The usual approach is to wrap the call once in a safe function and use that function. The compiler tells you that it doesn’t import C macros.

When there’s no header, write the signatures in an interface. `Extern:new`, from `zr:c`, gives you a value with those functions.

```zr
interface Sqlite3 {
  sqlite3_libversion_number(): i32
}

sqlite3! := Extern:new<Sqlite3>("sqlite3")
```

## 15. Methods, interfaces, and extensions

### Methods

Declare methods outside the struct, with the type name first.

```zr
struct Counter { n: i32 }

Counter:new(start: i32): Counter => Counter { n: start }

Counter.readCount(): i32 => this.n

&Counter.advance() { this.n += 1 }

*Counter.close(): i32 => this.n

main() {
  c := Counter:new(10)
  c.advance()
  stdo.line("{c.readCount()}")   // 11
  last := c.close()              // c is gone
}
```

A dot means you call the method on a value, which becomes `this` inside the method. The marker before the type tells you how the method uses that value. `readCount` only reads it, `advance` modifies it, and `close` takes ownership. A colon means the method belongs to the type itself, so it has no `this`. By convention, a method that constructs values is called `new`.

Queries such as asking for the length are method calls with parentheses, as in `xs.len()`. There are no properties that run code when you read them. That keeps the syntax consistent across queries.

### Interfaces

An interface specifies which methods a type must offer. When you design the interface, you choose one of two ways for types to implement it.

```zr
interface Named {
  name(): text
}

explicit interface Closable {
  &close()
}

struct File: Closable {
  path: text
  isOpen: bool
}

File.name(): text => "file {this.path}"

&File.close() { this.isOpen = false }
```

`Named` is implicit. `File` implements it simply by having the method, without saying so. `Closable` is `explicit`, so you also have to name it in the struct declaration.

Each interface method specifies its memory access marker. The implementing type must use the same marker even if the method changes nothing internally. To implement an implicit interface, each method must also be at least as visible as the interface. Anyone who can use the interface must be able to rely on what it promises. A `pub` interface requires `pub` methods. An `itn` interface accepts `itn` or `pub` methods, and a `loc` interface also accepts `loc` methods. A `prv` method never counts. There’s no `Self`, so an interface can’t require a method to return the very type that implements it. If an interface method returns a value, it must specify a concrete type or the interface itself.

A function or struct can also take a type parameter between `<` and `>`, as in TypeScript. You can constrain that type with an interface. For example, `T: Ordered` admits only types that implement `Ordered`.

```zr
struct Container<T> { value: T }

larger<T: Ordered>(a: T, b: T): T => a > b ? a : b

interface Source<T> {
  &nextItem(): T?
}
```

An interface can take a type parameter too, as in `Source<T>`, just like Rust traits. The prelude provides several interfaces you can use as type constraints. `Ordered` represents a total order, like Rust’s `Ord`. Integers, `rune`, and `text` implement it. `f64` doesn’t, because `NaN` can’t be ordered. `Equatable` covers values you can compare with `==`. `Textable` covers values you can interpolate into text with `{ }`, like Rust’s `Display`. `UTF` is the common interface for the three text encodings. It requires their own methods and excludes extensions such as `trim` and `split` from its requirements.

### Extensions

A method declared in a different file from its type is an extension. You write it the same way as any other method. You can add methods to types you don’t own, interfaces (including those in the prelude), primitives, and arrays. An extension can also be a type method, with `:`, which you bring in by its full name: `extend { Color:gray } from "./colors.ext"`. C# 14 and Swift allow this too.

An extension can also constrain a type’s generic parameter. The extension then exists only when the constraint holds. Write the constraint before the method, just as you would on a function, as in `T: Ordered`. For example, `Atomic<T: Integer>.add(n: T): T` exists only when `T` is an integer, so `Atomic<bool>.add(…)` does not compile. `Integer` is a `type` that lists the integers of up to 64 bits, `type Integer = i8 | i16 | i32 | i64 | isize | u8 | u16 | u32 | u64 | usize`. When you use a `type` like this as a constraint, the type argument must be one of the listed types, as with type lists in Go generics. This is the equivalent of a Swift extension with `where` or a conditional `impl` in Rust.

```zr
Named.greet(): text => "Hello, {this.name()}"

i32.isZero(): bool => this == 0

&i32[].appendZero() { this.push(0) }

<T>T[].empty(): bool => this.len() == 0
```

The extension on `Named` works with any type that implements it. `appendZero` works only on arrays of `i32`, while `<T>T[]` covers arrays of any element type. The markers have their usual meanings. With `&`, the extension modifies the original value, even a primitive. With `*`, it takes ownership, just like a method.

An extension of `Iterable<T>` works on everything that satisfies `Iterable`: arrays, text, maps, sets, and your own collections. You can use a `for` and `map` on a `Yield` or `s.runes()`, but they aren’t `Iterable`.

```zr
Iterable<T: Equatable>.occurrences(x: T): i32 {
  n := 0
  for y in this { if x == y { n += 1 } }
  return n
}
```

Use `extend` to bring in extensions so readers can see you’re adding them. From then on, you call them like any other method.

```zr
extend { greet, empty as isEmpty } from "./utils.ext"

main() {
  xs: i32[] = []
  if xs.isEmpty() { stdo.line("nothing here") }
}
```

If the type has a method with the same name as an extension, the type’s own method wins. That way, a collection of yours can bring its own faster `contains`, and it’s also used in a function that only asks for an `Iterable`, as long as the signature is the same. The editor tells you what it shadows. If two extensions have the same name for the same type, the compiler flags the conflict and you resolve it with `as`. You can group extensions in `.ext.zr` files, but as in C#, that’s just a way to organize your code. One file can contain both definitions and extensions, so you can write an extension just for the file that uses it.

An extension never makes a type implement an interface. Only the methods in the type’s own definition count. Extensions make calls easier to write without adding to the type’s promises.

## 16. Protocols, operators, and iteration

Zerulean calls some methods automatically. You can recognize them by the brackets around their names.

| Method | When Zerulean uses it |
|---|---|
| `[text]` | When you interpolate the value into text |
| `[clone]` | When you clone it with `clone` |
| `[call]` | When you call the value with parentheses as if it were a function |
| `[iterator]` | When you iterate over it with `for` |
| `[dispose]` | When the value loses its last holder (no owner and no references left), or when you call it yourself |
| `[lock]` | When you pass it to `lock`, as described in [Concurrency](#writing-your-own-locks) |

There are two ways to run `[dispose]`, much like `Drop` and `drop(x)` in Rust. By default, it runs automatically when no one holds the value anymore. You can also call it yourself to choose the exact moment.

```zr
connection := open()
defer connection.dispose()   // closes exactly when you leave this block
```

When you call `dispose`, it takes ownership of the value like a `*` method. The call can wait, for example, for the network to confirm that a connection has closed. Automatic cleanup can’t wait because that could hide a wait at any `}`. If closing something takes time, close it yourself. When a type’s `[dispose]` waits, the compiler requires you to close every value of that type explicitly on every path. If any path would leave a value for automatic cleanup, the code does not compile. Multiple automatic cleanups follow the same rule as `defer`. The last value in is the first one cleaned up. As in Rust, the order that counts is the order of variable declarations. If you reassign a variable, the new value takes its place in that order. The old value gets cleaned up immediately if no one else holds it.

You define operators the same way.

```zr
struct Amount { cents: i64 }

Amount.[==](other: Amount): bool => this.cents == other.cents
Amount.[<](other: Amount): bool => this.cents < other.cents
Amount.[+](other: Amount): Amount => Amount { cents: this.cents + other.cents }
Amount.[text](): text => "{this.cents} cents"

main() {
  a := Amount { cents: 100 }
  b := Amount { cents: 50 }
  a += b
  if a >= b { stdo.line("{a}") }   // 150 cents
}
```

`clone` means “give me another one.” Each type decides what that means. A struct gives you a new set of data, field by field, if all its fields can be cloned. A `ref` gives you another handle to the same box, like Rust’s `Arc`. Define `[clone]` to specify what your own type does. That definition also applies when you clone a value that contains it.

```zr
struct Session { id: i32, visits: i32 }

Session.[clone](): Session => Session { id: this.id, visits: 0 }
```

If a type doesn’t define `[text]`, the compiler generates its printed representation just as it generates `clone`. The output looks like the value as you’d write it in Zerulean, for example `[1, 2]` or `Container { n: 1, name: "one" }`, much like Rust’s `Debug`. Values with no text representation of their own, such as functions, tasks, or handles, can’t be printed. A type that stores one of these values needs its own `[text]`.

To support assignment through a custom index, as in `x[i] = v`, the type also defines a `[[]]` method that lends part of itself with `&`, like Rust’s `IndexMut`.

```zr
struct Table { rows: i32[] }

Table.[[]](i: i32): i32 => rows[i]
&Table.[[]](i: i32): &i32 => rows[i]
```

If a type doesn’t define `[==]`, `==` directly compares what’s visible on the value, with no hidden steps, as long as everything in it can be compared. A function or a task can’t, and a tuple can have up to twelve parts. `===` compares the addresses of the two values. Defining `[==]` also gives you `!=`. Defining `[<]` gives you `>`, `<=`, and `>=`, and `[+]` gives you `+=`. Other compound assignments work the same way. A type can define arithmetic (`+`, `-`, `*`, `/`, `%`), the unary operators `-`, `!`, and `~`, equality, ordering, and access by one or more indexes (`matrix[2, 3]`). It can define bitwise operations too (`&`, `|`, `^`, `<<`, `>>`). You can’t redefine `&&`, `||`, `=`, the dot, or `? :`.

For iteration, `for` requests the iterator for you. Just write the value you want to iterate over. The iterator is the object that tracks the current position. Its `next` method takes `&` because advancing changes the iterator, as in Rust’s `Iterator::next(&mut self)`. Each call to `next` gives you a pair `(T, bool)` containing the value and a flag that tells you whether iteration is complete, like JavaScript’s `{ value, done }`. Write `x, done := it.next()`. The `bool` marks the end, so there’s no need for a `nil` sentinel.

To produce a sequence, have your function return `Yield<T>` and supply each element with `yield`.

```zr
evens(limit: i32): Yield<i32> {
  for n in 0..limit {
    if n % 2 == 0 { yield n }
  }
}

main() {
  for p in evens(10) { stdo.line("{p}") }       // 0, 2, 4, 6, 8

  nums := Yield<i32>:new(() => { yield 1 })
}
```

Calling `evens` doesn’t run anything yet. The body starts when the `for` requests the first element, pauses at each `yield`, and resumes when the loop requests another element. To do this without a named function, pass an arrow function to `Yield<T>:new`.

## 17. Concurrency

### Starting a task

A task is a block that runs independently. There are three ways to start one. The keyword tells you where it runs.

| | Shares a thread with other tasks | Can switch threads |
|---|---|---|
| `async` | Yes | Yes |
| `fiber` | Yes | No |
| `thread` | No | No |

`async` starts a lightweight task that shares the available threads with other tasks. After a wait, it can resume on a different thread, as in Go. A `fiber` is also lightweight, but it stays on the thread that started it. Tasks on that thread take turns whenever they wait, like JavaScript tasks. A `thread` gets an entire operating system thread to itself.

```zr
main() {
  t := async calculate(10)      // a function
  u := thread for x in list() { // a block
    process(x)
  }

  n, err := t.wait()
  if err == nil { stdo.line("{n}") }
}
```

All three forms give you an `Async<T>`, where `T` is the block’s return type. The task starts right away, even if you discard the `Async`. Calling `wait()` simply waits for work that’s already underway. The keyword can take a call, a block, or an `if`, `for`, or `match`. A call needs no braces because the function is already a block. A `return` inside the task ends it and sets its result. The code that started it continues independently. Likewise, a function doesn’t wait for the tasks it starts, so they can keep running after it returns. When `main` ends, the program exits and cuts short anything still running, as in Go, C#, and Rust. If a task matters to you, wait for it explicitly, for example with `defer { _ := t.wait() }`. As in those languages, tasks cut short this way skip cleanup. If a task opened a file, the file closes because the program exits. Its `dispose` never runs. A task has no `dispose` of its own. Dropping it doesn’t stop it. To ask it to stop, use [cancellation](#cancelling-a-task). A server stays alive because its last call, the one listening for requests, never returns.

A function needs no special marker to wait. In TypeScript and C#, the `async` marker tends to spread up the entire call chain. In Zerulean, the caller decides whether to start it as a task. A library can make it clear that you need to wait for a result by putting that information in the return type, as in `pub find(id: i64): Async<User> { return async load(id) }`.

Both orders work with `defer`. Writing `defer async close()` starts the task when the scope ends. Writing `async defer close()` starts the task now and runs `close()` when the task ends.

### A task’s data

You can’t lend anything to a task because you don’t know how long it will run. The task takes ownership of the data it uses. Using that data afterward outside the task does not compile. Anything that copies automatically, like a number, copies as usual. This applies to `async process(data)` too. It’s a block even without visible braces. For other values you still need outside the task, decide whether to copy or share them before you start it.

```zr
main() {
  data := [1, 2, 3]
  copy := clone data
  async process(copy)      // the task takes ownership of copy
  readData(data)

  state := ref State { visits: 0 }
  other := ref state
  async show(other)        // the task takes ownership of other, which points to the same box
  show(state)
}
```

When a value moves into a task, the task takes ownership and the previous owner loses it. Any value can cross that boundary without a special declaration, even one that holds an `@`. Use `ref`, `iref`, and atomics to let several tasks use the same data. If a type built with `unsafe` can’t tolerate two tasks accessing its contents, the author of the `unsafe` code is responsible. Only types confined to a single thread need a marker. With `#[sglthrd]`, short for *single thread*, the compiler won’t let a value leave its thread. It can enter a `fiber`, which never switches threads, but it can’t enter an `async` or a `thread`. If you omit the marker, you’re responsible for the consequences.

```zr
#[sglthrd]
pub struct MyRc<T> {
  box: @Container<T>
}
```

You can start a `fiber` from any task, including an `async`. It stays on the thread where it started, even if the task that started it later resumes on another thread. That’s why an `async` can’t hold on to a `#[sglthrd]` value across a wait. Code that tries to do so does not compile. Put that work in a `fiber`.

### Waiting and handling failures

`t.wait()` waits for the task and gives you a `Result<T>` containing its return value or an error if it failed. The signature is `Async<T>.wait({ options }): Result<T>`. The task hands over its result only once. As with Rust’s `join`, once you’ve received the result, waiting again does not compile unless the result is a number, a `bool`, or a `rune`. A wait that times out doesn’t deliver the result. You can’t clone a task. An execution is a flow of control, and all you can do with a flow is refer to it.

To avoid waiting forever, pass a `timeout` of type `Time` to `wait`. If the timeout expires, the value is `nil`, the error reports that the wait timed out, and the task keeps running. To ask it to stop, use a [cancellation token](#cancelling-a-task). Since you haven’t received the result, you can wait again.

```zr
main() {
  t := async calculate(10)
  n, err := t.wait({ timeout: Time:asSeconds(5) })
}
```

If you got `err` because the task failed, you’ve already received the result. It’s the error itself. A timeout of zero never waits. If the task has already finished, you get the result. Otherwise, the wait times out immediately. A negative timeout works like zero. The task stores its result until someone consumes it or discards its `Async`.

To let several parts of your program wait for the same result, as with a JavaScript `Promise`, share the task with `iref`. The expression `iref t` takes ownership of the task and gives you an `IRef<Async<T>>`, a frozen box around the task that no one can acquire for writing. Each `clone` gives you another handle. Use `s.v.wait()` to wait through the view without a `lock`. Waiting this way doesn’t consume the task. Every call to `wait()` gives each waiter an `iref` to the same result, with no copies and no lock. To change the value, make your own copy with `clone b.v`. If the task fails, everyone receives the same `Error`. If the task returns nothing, each wait gives you only the error. `ref t` does not compile. This is like Rust’s `Shared` distributing an `Arc` to the result.

```zr
main() {
  t := async loadConfig()
  s := iref t
  s2 := clone s
  a, err := s.v.wait()
  b, err2 := s2.v.wait()     // the same result as a
  if err2 == nil { stdo.line(b.v.name) }
}
```

Zerulean keeps a task failure separate from an error returned by the function it runs. If the function returns a value and an error, both are part of the task’s result.

```zr
main() {
  t := async readAge("42")
  (age, e), err := t.wait()     // err signals task failure, e is the error readAge returned
  if err == nil && e == nil { stdo.line("{age}") }
}
```

To handle a failure inside the task itself, attach a `rescue` to its block. This lets a server start a task for each request and keep serving other requests even if one fails.

```zr
serve(request: *Request) {
  async {
    handle(request)
  } rescue(e) {
    logFailure(e)
  }
}
```

If you start a task without a `rescue` and no one waits for it, the compiler warns you when it can see it, whether or not you store the task. It’s only a warning. If the task fails, the program keeps running and the error appears once on the console.

Four methods let you wait for several tasks at once. They work like their JavaScript promise counterparts. `Async:all` collects all the results and fails as soon as any task fails. `Async:allSettled` waits for every task and records how each one finished. `Async:any` gives you the first success and fails if every task fails. `Async:race` gives you the first outcome, whether it’s a success or a failure. All four take tasks that have already started.

```zr
main() {
  a := async load(1)
  b := async load(2)
  group := Async:all([a, b])
  results, err := group.wait()
}
```

### Cancelling a task

Someone requests a report that takes ten seconds to generate and closes the page two seconds later. There’s no point in continuing the work. To signal cancellation, pass a `CancelToken` explicitly to anyone who needs to know, like `CancellationToken` in C# or `context` in Go.

```zr
import { CancelToken } from "zr:sync"

report(c: CancelToken): text {
  defer stdo.line("done")

  t := async fetchSales()
  sales, err := t.wait({ cancel: c })
  if err != nil { return "" }     // no one is waiting for the report anymore

  return sales
}

main() {
  c := CancelToken:new()
  other := clone c
  t := async report(other)
  c.cancel()
  _ := t.wait()
}
```

Cancellation sends a signal. It doesn’t kill the task. Work stops only where the token is used. Here the wait ends immediately with an error, `report` returns, and its `defer` runs. Since `fetchSales` never received the token, it keeps working for as long as the program is open. Pass it the token too if it should also stop. A long calculation that never waits can check `c.cancelled()` itself.

You can also pass `cancel` to `Async:until` and combine it with `timeout`. If the task has already finished, `wait` delivers its result even if the token has been cancelled.

The token is shared. Each `clone` gives you another handle to the same token, and dropping a handle doesn’t cancel anything. To signal cancellation when a scope ends, write `defer c.cancel()`, as in Go. Use `c.child()` to get a child token. Cancelling the parent cancels the child. Cancelling the child leaves the parent alone. Cancelling twice does nothing, and a child of a cancelled token starts out cancelled.

### Protecting shared data

You can access the contents of a `ref` box only while holding its lock. Otherwise, the program does not compile. Use `lock` on a gate, `read` for reading or `write` for writing. The lock is released when the block ends.

```zr
struct Accounts {
  a: i32
  b: i32
}

transfer(r: Ref<Accounts>) {
  err := lock r.write {
    r.write.v.a -= 10
    r.write.v.b += 10
  }
  if err != nil { stdo.line("transfer failed: {err}") }
}

total(p: RefLock<Accounts>): i32 {
  t, err := lock p {
    return p.v.a + p.v.b
  }
  if err != nil { return 0 }
  return t
}
```

Even if you receive a write gate without an `&` on the parameter, as in `charge(p: RefLock<&Accounts>)`, you can write inside its `lock`. The `lock` grants the permit independently of the parameter marker, as with Rust’s `RwLock::write(&self)`.

Several readers can read at once. A writer waits until there are no readers or writers, as with Rust’s `RwLock`. The box’s lock has a fixed size regardless of how many handles you create. You can never upgrade a read permit to a write permit.

Like other Zerulean keywords, `lock` takes a single value. That can be one target, `lock a { }`, or a tuple of targets, `lock (a, b) { }`. A target can be a gate such as `r.read` or `r.write`, any type that implements `Lockeable`, or a bare address such as `@x`. A `lock` protects addresses, so it can also protect an integer, a field, or a top-level variable. A bare address is taken for writing, and anything zero bytes in size can’t be locked. The tuple of targets is written in place, not brought in through a variable. Options go last in the tuple `((targets), options)`, as in `lock((a, b), { entry: "immediate" }) { }`.

With multiple targets, acquisition is all or nothing. If it can’t acquire one of the targets, `lock` releases the ones it just acquired and returns the error in its `Result`, as with C++’s `std::lock`. You can specify the same address twice for reading. The lock acquires it once. If either access is for writing, the code does not compile because you’d have two names for writing to the same location, like two `&mut` borrows in Rust. If Zerulean can detect the conflict only at runtime, for example with two handles to the same box, it’s a self-deadlock and you get an error.

A `lock` returns its body’s result along with the error. If acquisition fails, the body doesn’t run.

Inside a `lock`, you can start tasks, but you can’t wait for a task or anything external, and you can’t use `yield`. The task would suspend while holding the lock. If the code iterating over it requested the same resource, the task would end up waiting for itself. Taking another `lock` inside is allowed. There it’s the lock itself that waits, and it tells you if two of them deadlock.

```zr
err := lock(r.write:{v: c}) {
  // n, e := t.wait()    does not compile because you can’t wait while holding a permit
  c.a += 1
}
```

Like other languages, Zerulean can’t guarantee that two locks won’t conflict. If two tasks get stuck waiting for each other’s locks (a deadlock), one receives an error from its `lock` and the other continues. A deadlock is an expected way for `lock` to fail, so the error comes through its `Result`, where it’s easier to handle. It doesn’t trigger `rescue`.

A nested `lock` in the same task would wait for itself if it requested something the outer `lock` already held. That’s what `token` is for. The outer `lock` extracts the token from its header with `as {token}` and passes it to the functions it calls. The inner `lock` takes the token in its options, enters without waiting for resources already held, and releases only what it acquired itself.

```zr
moveFunds(r: Ref<Accounts>) {
  err := lock(r.write:{v: c}) as {token} {
    c.a -= 10
    credit(r, token)       // enters without waiting for itself
  }
}

credit(r: Ref<Accounts>, t: @LockToken) {
  err := lock(r.write:{v: c}, { token: t }) {
    c.b += 10
  }
}
```

The `token` is an `@LockToken`. Its lifetime is the block of the `lock` that issued it. You can pass it to functions called from that block, but you can’t store it outside the scope or return it. Using it after its permit has been released is an error. It can’t cross into another task either. Within these limits, you can pass it freely with one exception, the same case Rust rules out. Passing the `token` while the outer code still borrows the same data, for example in a `for` loop over it, does not compile.

### Waiting for a condition

Use the `entry` option of `lock` to specify how to wait. With `Async:until(condition, { timeout })`, `lock` acquires the targets and tests the condition. If it’s false, the lock releases the targets and the task sleeps. Each time someone releases a write permit on those targets, the task tests the condition again with every target held. Once the condition is true, the body runs without releasing the targets, so no one can change anything between the test and the action. This works like Ada’s guarded entry, `entry … when …`, and Rust’s `Condvar`. Releasing the targets and going to sleep happen in one step, so no notification gets lost.

```zr
nextRequest(work: Ref<Work>): Request? {
  request, err := lock(work.write:{v: w}, {
    entry: Async:until(() => w.pending.len() > 0, { timeout: Time:asSeconds(5) })
  }) {
    return w.pending.popStart()
  }
  if err != nil { return nil }
  return request
}
```

The condition can read only data from that same `lock`’s targets. That tells the compiler what to watch. If the `timeout` expires, the body doesn’t run and the error appears in the `lock`’s `err`, just like a deadlock. With `entry: "immediate"`, you never wait. If anything is busy, the body doesn’t run and you get an error in `err`, like `tryLock` in other languages. With `entry: "default"`, the lock waits as usual, just as if you’d omitted the option.

The options for `lock` form an argument group. None uses a special null value to select a default. If you omit `entry` or `poisoned`, each defaults to `"default"`. Only `token` starts as `nil` because the absence of a token means you didn’t come from another `lock`.

```zr
{
  token: @LockToken? = nil,
  entry: Async<void> | "immediate" | "default" = "default",  // the Async is an Async:until(…) written here
  poisoned: "error" | "default" = "default",
}
```

### When a `lock` fails partway through

If a failure interrupts the body of a `lock` that writes, the data may be only partly updated. You may have debited one account without crediting the other. To warn the next caller, Zerulean marks the addresses as poisoned, as Rust does. A failure that escapes the body, including a failure in one of its deferred actions, leaves a poison mark only on the addresses that this `lock` itself acquired for writing. A `return`, a `break`, an error returned as a value, a failure handled by a `rescue` inside the body, or a reader’s failure leaves no mark. With a `token`, the inner `lock` marks only what it acquired itself. Anything it shares with the outer `lock` gets marked if the failure reaches the outer block’s boundary.

```zr
transfer(r: Ref<Accounts>) {
  err := lock(r.write:{v: c}) {
    c.a -= 10
    checkAccounts(c)   // fails here
    c.b += 10          // never runs
  } rescue(e) {
    stdo.line("transfer failed: {e}")
  }
  if err != nil { stdo.line("could not acquire the lock: {err}") }
}
```

A `rescue` attached to the `lock` runs after release, with the poison mark already in place. Handling the failure there doesn’t remove the mark. To repair the data while you still hold the permit, put the `rescue` inside the body.

By default, the next `lock` enters even if there’s a poison mark, as in Java, C#, and Go. To be notified, request `{ poisoned: "error" }`. That `lock` won’t enter and will return the error in its `Result`. Zerulean checks the mark while holding the permit, before testing the `entry` condition and again on every retry.

Each address has its own poison mark because a `lock` protects addresses. For a `ref`, the protected address is the address of its box. Both gates and all their clones share it. A failure with `write` leaves a mark on what you later read through `read`. Freeing an address clears its mark.

### Managing lock keys and permits by hand

Behind the `lock` keyword is a struct called `Lock` that you can use directly. `Lock:keys(…)` builds lock keys from gates and addresses, separated by commas or grouped in a tuple written in place. It takes no options and acquires nothing. You can use the keys to check and clear poison marks.

```zr
checkAccounts(source: Ref<Accounts>, destination: Ref<Accounts>) {
  lockKeys := Lock:keys(source.write, destination.write)
  if lockKeys.anyPoisoned() {
    stdo.line("one of the two updates was left unfinished")
  }
}
```

`anyPoisoned()` answers for the whole group. A single marked address is enough. The answer is a snapshot. Another task can set or clear a mark between that check and the next line. Use it to report a problem. Leave the decision about whether to enter to the `poisoned` option. Calling `clearPoison()` clears the mark on every address in the group without requiring a permit or a `token`. That means it can erase a new mark that someone else set between your check and the call. Internally, a `LockKey` holds the addresses and the poison mark. The lock keys forward the call to it.

The block’s `as` clause also gives you the acquired lock keys in `key`. That lets you repair the data while holding the permit. Check inside the block because another task may have repaired the data while you waited.

```zr
repairAccounts(r: Ref<Accounts>) {
  err := lock(r.write:{v: c}) as {key} {
    if key.anyPoisoned() {
      c.a += 10
      key.clearPoison()
    }
  }
}
```

Lock keys implement `[lock]`, so you can pass them to `lock` like any other target. Destructure the value when you create the keys. You can access it only inside a `lock` on those keys.

```zr
lockKeys := Lock:keys(r.write:{v})
err := lock lockKeys {
  v.b += v.a
  v.a = 0
}
```

To acquire a permit without a block, call `lockKeys.lock(options)`. It returns a `Result<ActiveLock>`, which you open on the same line. The `ActiveLock` holds the `token` and `key`. Whoever calls `release()` releases the permit.

```zr
pub struct ActiveLock {
  pub token!: @LockToken
  pub key!: LockKey
}
```

```zr
moveFunds(r: Ref<Accounts>) {
  active, err := Lock:keys(r.write).lock({ poisoned: "error" })
  if err != nil {
    stdo.line("could not acquire the lock: {err}")
    return
  }
  defer active.release()
  debit(r, active.token)
  credit(r, active.token)
}
```

`release()` takes `&`. You can call it as often as you like, and it never fails. The first call releases the permit. Subsequent calls do nothing. If no one calls it, the compiler warns you, much like Go’s `lostcancel` check. If a failure skips the call, the permit stays held. That’s a bug in your code. That’s why you use `defer` to release it. Manual acquisition doesn’t set a poison mark automatically. If something fails between `lock()` and `release()`, nothing sets the mark. A block’s `as` clause gives you the same kind of `ActiveLock`, but its `release()` does nothing because the block releases the permit automatically when it ends.

The block rules also apply within the same function between `lock()` and `release()`. You can’t wait or use `yield`. You can access values destructured in the lock keys only during that interval, and the `token` lives until `release`. Like Rust’s `Mutex::lock(&self)`, `lockKeys.lock()` doesn’t consume the keys. You can keep checking for a poison mark and acquire the keys again after release. If the same task tries to acquire them again without releasing them first and without a `token`, it deadlocks with itself and gets an error. Neither the `ActiveLock`, its `release`, nor the `token` can cross into another task. You can’t construct a `LockToken`, `LockKey`, or `ActiveLock` yourself. Zerulean supplies them. Like a Rust guard, an `ActiveLock` can’t be cloned.

As long as a `RefLock`, a set of lock keys, a `LockKey`, or an `ActiveLock` is alive, the compiler won’t let you drop, move, or call `dispose()` on what it points to. Likewise, Rust’s `MutexGuard<'a>` can’t outlive its `Mutex`.

### Writing your own locks

`Lockeable` is the interface for anything you can pass to `lock`. It provides `[lock]`. The explicit interface `MustLock` builds on it and tells the compiler that you can access fields of that type only while holding the permit. The struct `RefLock<T>`, the gate on a handle, implements it.

```zr
pub struct RefLock<T>: MustLock<T> {
  pub v: T
}
```

Your own type implements `Lockeable` by requesting lock keys for the data it protects. Its `[lock]` returns the same result as `lockKeys.lock()`.

```zr
struct Accounts: Lockeable {
  a: i32
  b: i32
}

pub Accounts.[lock](options: LockOptions): Result<ActiveLock> {
  lockKeys := Lock:keys(@this.a, @this.b)
  return lockKeys.lock(options)
}
```

The `lock` keyword calls that `[lock]`. If a failure escapes the body, Zerulean marks whatever the type locked internally, here `a` and `b`. You decide what to lock when you write the type. Using `Lockeable` without `MustLock` gives you the freedom to write directly to an address whenever that particular write doesn’t need a lock.

Poisoning affects only what your `[lock]` locks inside the function for that particular instance. If `lock anne` fails, a separate account `louis` stays clean. Since your `[lock]` passes the options along to the internal locks, it can also tell if any of them were already poisoned.

```zr
checkAccounts(anne: Accounts) {
  // skips the body if the account is marked
  _, err := lock(anne, { poisoned: "error" }) { return anne.a + anne.b }
  if err == nil { return }

  // enters, checks, and clears the mark
  _ := lock anne as {key} {
    if key.anyPoisoned() { key.clearPoison() }
  }
}
```

`Lock:keys(anne)` does not compile because Zerulean knows what to lock only when it runs the type’s `[lock]`. To check for a mark, use `lock anne` as above.

### Atomics

An atomic is a value you can change indivisibly without acquiring a lock. It gives you the effect of a lock without needing one. It’s the underlying primitive used to build locks and references and has no dependency on either. As in Rust, you can use atomics with `bool`, integers from `i8` through `i64` and `u8` through `u64`, `usize`, `isize`, and addresses of type `@T`. This excludes `i128` and `u128` because some processors can’t change them in one step. It also excludes floats and anything that won’t fit in one instruction. Use `lock` for those. Atomics don’t require `unsafe`. Import them from `zr:sync` with `import { Atomic } from "zr:sync"`.

`Atomic<T>` provides the common operations. `get()` reads the value and `set(v)` writes it. `change((expected, desired))` changes the value from `expected` to `desired` if it still equals `expected` and returns `true` on success. `waitWhileEq(v)` sleeps while the value equals `v`. `wake()` wakes one waiter on that atomic and `wakeAll()` wakes them all. Constrained extensions provide type-specific operations, including `add` for integers and `and` and `or` for `bool`. `add`, `and`, and `or` return the previous value, and `add` wraps on overflow, even in development builds. An atomic can’t be cloned. Memory ordering goes in the options, `{ order: "relaxed" }`, `"acquire"`, `"release"`, `"acqrel"`, or `"seqcst"`, which is the safest and the default. An ordering the operation doesn’t allow won’t compile.

```zr
ready := IRef:new(Atomic<bool>:new(false))
signal := clone ready

thread {
  loadData()
  signal.v.set(true)
  signal.v.wakeAll()
}

ready.v.waitWhileEq(false)
stdo.line("data loaded")
```

To share an atomic across tasks, store it in an `iref`. The `iref` is frozen, but the atomic can change internally, like Rust’s `Arc<AtomicUsize>`. You can also share it through an `@` inside `unsafe` if you take responsibility for building your own box. As in C#, there’s no method that updates the value through a callback. Write the retry loop explicitly with `get` and `change` inside a `for` so no one mistakes it for a blocking operation. With `change`, two callers can’t both make the transition from `false` to `true` at once. The check and the sleep in `waitWhileEq` happen in one step, so no one goes to sleep after a wake-up has already arrived. Normally, `waitWhileEq` puts the thread to sleep. Inside an `async` or a `fiber`, it suspends just the task. As with any wait, the caller determines the behavior.

### Time

You import the types from `zr:time`. `Time` is how long: an amount of time, without knowing when it starts. `DateTime` is when: a date with its time of day, in UTC. `Instant` is the clock that never runs backward. It counts from system startup where the system reports it, and otherwise from the first reading. No one can adjust it, and it’s the clock used by waits and `timeout` values.

```zr
import { DateTime, Instant, Time } from "zr:time"

main() {
  today := DateTime:now()
  stdo.line(today)                       // 2026-12-28T22:24:00Z
  stdo.line("{today.days()} {today.weekday()}")   // 28 Monday

  due := today.add(Time:asDays(45))      // 2027-02-11T22:24:00Z
  remaining := due - today               // a Time
  stdo.line(remaining.totalHours())      // 1080

  start := Instant:now()
  work()
  elapsed := Instant:now() - start
  stdo.line("took {elapsed.totalMillis()} ms")
}
```

You read all three the same way. A plain name gives you only what’s left over from the next unit up, and with `total` it gives you everything. A duration of 90,500 milliseconds has `minutes()` 1, `seconds()` 30, and `millis()` 500, and its `totalSeconds()` is 90. There are `nanos`, `micros`, `millis`, `seconds`, `minutes`, and `hours`, and the totals continue with `totalDays`, `totalMonths`, and `totalYears`. They’re integers, rounded down. The leftovers are `i32`, the year of a date is an `i64`, and the totals are `i128`. You can also multiply or divide a `Time` by an integer. You create a `Time` with `Time:asSeconds(5)` and its siblings, from `asNanos` to `asDays`.

Subtracting two points in time gives you a `Time`, which can be negative, and `add` or `+` adds a `Time` to a point in time. It’s exact as long as it fits: `a.add(b - a)` is `b`. Internally, all three are an `i128` count of nanoseconds, and a day is exactly 24 hours.

**Dates.** In addition to the above, a `DateTime` has `years()`, `months()`, `days()`, `yearDays()`, which is the day of the year, and `weekday()`, which gives a `Weekday`. They come from today’s calendar, applied backward as well and without skipping any days, even though each country skipped some when adopting it. You create one with `DateTime:from({ year: 2026, month: 12, day: 28 })`, where you can also give the time of day, or by reading text with `DateTime:parse("2026-12-28T16:24:00-06:00")`, which converts it to UTC. Both give you an error if the date doesn’t exist. `DateTime:fromMillis(n)` counts from 1970.

`addMonths(n)` and `addYears(n)` land on the last day when the expected one doesn’t exist: from January 31 to February 28 or 29. With `{ overflow: "carry" }`, the missing days carry over to the next month. If you’re going to walk through several months, `DateWalker` remembers the original day.

```zr
import { DateWalker } from "zr:time"

w := DateWalker:new(date)    // January 31, 2028
w.addMonths(1)
stdo.line(w.date())          // February 29
w.addMonths(1)
stdo.line(w.date())          // March 31
```

**The months of a duration.** A `Time` doesn’t know which month it started in, so its months are an average. A year is 365.2425 days and a month is one twelfth of that. That’s why you ask for the leftover days, months, and years of a duration separately, and the module’s name warns you.

```zr
extend { days, months, years, yearDays, Time:asMonths, Time:asYears } from "zr:time/inaccurate"
```

Time zones and regional formats will go in a library.

To sleep in a `thread`, use `Thread:sleep(t)`. It stops the entire thread. In an `async` or a `fiber`, use `Async:sleep(t).wait()`, which frees the thread while the task waits.

## 18. What Zerulean leaves out

There’s no garbage collector. Zerulean manages memory through ownership, borrowing, and reference counting. There’s no reflection either. A program can’t discover a type’s fields at runtime. Rust has come a long way without it.

Declarations use neither `fn` nor `export`, and functions that wait need no special marker. There’s no overloading. Two functions can’t share a name and differ only in their parameters. You can’t shadow a name or declare it twice. A name starting with `_` can be reinitialized, which is distinct from redeclaring it. There are no computed properties.

There are no named tuples because argument groups serve that purpose. You can’t store argument groups in fields or arrays. There are no raw text literals that leave `\` and `{ }` uninterpreted, so you need escapes in paths and regular expressions. There’s no shorthand that combines a `nil` check with a comparison. You can’t attach a trailing block of code to a call. Pass a function instead.

There are no dedicated operators or special blocks for communication between tasks like Go’s channels and `select`. It’s hard to justify special syntax for a single use when ordinary types and calls suffice. A task isn’t a mailbox you can send messages to, either. Under the hood, Zerulean runs tasks on its own engine today, without being tied to a single one. If the project uses Rust crates it runs on Tokio, and `runtime.use` in `zerulean.comp` picks one by hand.

Finally, there’s no declaration that makes your own type start out shared. You share it with `ref` when you use it.

## 19. After v0

**Queues and topics.** You’ll import these from `zr:sync`. A `Queue` distributes messages, with each message going to just one reader. A `Topic` broadcasts each message to every subscriber. The `size` option specifies how many messages fit, or you can set it to `"unbounded"`. It defaults to zero, which allows only live delivery. When the queue or topic fills up, the publisher waits unless `preserve` specifies which messages to keep, the oldest (`"oldest"`) or the newest (`"newest"`). With `size: 1` and `"newest"`, you always keep the latest message. The `consume` option selects whether to read the oldest message first, `"first"`, or the newest, `"last"`. Three rules are still tentative. The `preserve` option would require a finite `size` greater than zero, each message would be a single value, and readers could finish reading pending messages after closure. Several questions remain open. Who takes ownership of published data? How much does a topic retain for a slow reader? What happens when there are no readers? What should the operations be called? Should the read and write endpoints be separate? How do you wait on several sources at once? In the meantime, you can implement queues and topics in a library with `ref`. The idea is for these types, along with signals, to be shared from creation, as the cancellation token is today.

**Reactivity.** The `zr:reactive` module will provide `Signal`, a value whose changes you can track, `Computed`, a value that depends on others, and `Effect`, an action that responds to them. Angular is one of the reference points. A computation or effect tracks the signals it reads in its own body. Reads inside a function it calls don’t count, and the compiler will warn you when it detects them. An effect nested inside another effect won’t compile. A shared signal will be able to change from another task, and each effect will react in the task that created it. Open questions include the interface, cycles, cleanup, what happens when the set of signals being read changes, whether a task must stay on its thread, and Rx-style operators.

**Time and the library.** Time zones will arrive with the IANA names, such as `"America/Mexico_City"`. Utilities for recurring work, such as `every`, will build on `Time`, `Instant`, and `DateTime`. Literals like `5s` may follow if they don’t conflict with anything else. The rest of the library (HTTP, JSON, files, processes, and networking) will be reviewed module by module. That review will also consider whether Zerulean needs a `Stream` separate from `Yield`.

**Data and memory.** Future work includes arrays no one can modify, weak references, moving a field out while leaving a replacement, the memory layout of struct fields outside `#[layout("c")]`, and compile-time functions. For text, the list includes graphemes (characters as readers perceive them), `popStart` and `popAt`, more search methods, deciding whether `trim` and `replace` modify the original, and a UTF-8 variant with a rune index.

**Syntax.** Macros will transform code at compile time. You’ll invoke them with `!`, as in `html! { <div /> }`. They’ll let you embed HTML, SQL, or other syntax without tying the language to it. Eventually they may also define new blocks. Pipes for chaining calls and standalone statements outside functions are also on the list.

**Other targets.** Future targets of interest include JavaScript and WebAssembly. With LLVM, the aim is for a program that uses C, Rust, or C# to ship as a single unit, with Zerulean building the bridges.


**Projects and tools.** Compiler settings still need to be defined. These include which warnings you can turn off or promote to errors (such as warnings about orphaned tasks or selecting an interface method at runtime) and what to do when an argument group contains a field the function didn’t ask for. Other work includes publishing and downloading packages and embedding files in the executable.

Two tests are planned once the language is ready. One is to rebuild some modules of [naoki](https://github.com/rosvelthq/naoki-agents), a platform for coding agents, in Zerulean, most likely the conversation threads, the HTTP API, the previews and the *naoki files*. The other is to build a database in another language, build it again in Zerulean, and compare their speed.

## 20. Assumptions

You don’t need these details to understand the preceding chapters, but the language needs a rule for each case. These conventions follow what the most similar languages would do. All of them may change.

**Names and functions**
- You can’t shadow a name from the prelude either. For example, you can’t call a variable `i32` or `stdo`. C# reserves its own names this way.
- For now, the compiler only warns about an unused `_err`. The plan is for the other names to get the same warning. A binding like `_data!` stays fixed because `!` takes precedence over `_`.
- A parameter’s default value can use earlier parameters, as in TypeScript.
- The opening brace of a function can go on the next line, as in C#.

**Numbers**
- There’s no general `number` or `int` type. Every number has a specific type, even when Zerulean infers it.
- There’s no `f16` or exact decimal type for money. Rust and Go leave exact decimals to libraries. C# provides them directly.

**Blocks**
- If a path through `checked` produces no value and something expects the result, the code does not compile.
- The expression `checked { return 10 / 0 }` does not compile either because the error is visible before the program runs.
- If an `if` produces two values and something expects them, it needs an `else`.

**Data**
- A negative index doesn’t count from the end. `xs[-1]` does not compile, and if the index is only known at run time, it’s a limitation.
- You can’t join arrays with `+`. Use `xs.push(...ys)`.
- You can use `map`, `filter`, and the other extensions for iterable values without importing them.
- A union can’t declare a fallback case for input that matches none of its members. The code performing the conversion gets the error and decides what to do.

**Text**
- A literal that would produce invalid text does not compile.
- On text, `push` takes text and won’t accept bytes.
- Two text values are equal if they contain the same sequence of runes. A single-rune `é` and an `e` followed by an accent are different even though they look alike. Java does the same.
- You can iterate over the characters of any `UTF` value. For encoding-specific operations, use the concrete type.
- On `utf16` or `utf32`, `.bytes()` gives you the bytes in the machine’s native memory order.
- If the `\x` escape is available, it accepts values from `00` through `7F` so that each one represents a valid character.

**Modules and versions**
- Two modules can import each other because imports don’t execute anything. The exception is a cycle that prevents the compiler from calculating a type’s size.
- A project with several packages lists them in a configuration file at the root, as in Cargo.
- If a public library that follows semantic versioning changes a return type from `T` to `Async<T>`, it needs a new major version because callers must change their code. Waiting internally without changing the signature doesn’t require a new major version as long as the library still honors its contract.
