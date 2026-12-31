# Zerulean decisions

This document records the rules of Zerulean and the reasons behind them. The language reference is [definition.md](definition.md).

## What Zerulean is

**Zerulean's origins in SugarLang.** Zerulean began as a personal experiment to go beyond what SugarLang had achieved.

**A language for a particular way of programming.** Zerulean brings together ideas from several languages. It does not aim to replace any of them.

Why: Replacing another language would be an enormous task, and programming preferences vary.

**General-purpose language and domain-specific syntax.** Zerulean is a general-purpose language. After v0, a macro will be able to define custom syntax for HTML, SQL, or another domain. A macro is a construct that turns into code at compile time. Zerulean can support HTML syntax this way without building it into the language.

Why: The language should be useful in any domain.

**Rebuilding naoki modules in Zerulean.** [naoki](https://github.com/rosvelthq/naoki-agents) is a platform for coding agents written in Go. The idea is to rebuild some of its modules in Zerulean, most likely the conversation threads, the HTTP API, the previews and the *naoki files*. It is an aspiration, and v0 can ship without any of them working.

**Ease of use and performance control.** Everyday code should be easy to write. Where performance matters, Zerulean gives programmers control over how an operation runs, even if that takes more code.

**Ease of refactoring.** Zerulean should make it easy to restructure code. In particular, renaming a function should leave the exits that return to it intact.

**Access to essentials and control of the workspace.** Zerulean aims to keep essentials within reach and give programmers control of their workspace. No specific commands, permissions, or language rules are defined for these goals.

**Static typing and inference.** Zerulean checks types before running the program. It can infer a variable's type from its value, so the type annotation is optional when the code makes the type clear.

```zr
n := 1
```

**Core scope and v0 completion criteria.** v0 covers the language core. The initial compiler target was to run functions, structs, conditionals, loops, and case selection through Rust. v0 can ship without running an entire naoki application. Reactivity is deferred. Time and task cancellation are part of 0.1. The standard library will be reviewed in parts.

Why: The first release should stay focused on the core.

**Features outside v0.** Reactivity, queues, and topics are outside v0. Libraries can implement queues and topics with `ref`.

**A database benchmark for Zerulean.** Once Zerulean is ready, the plan is to build a database in another language, implement it again in Zerulean, and compare their speed.

**Versions.** v0 is version 0.1, the core of the language compiled through Rust. Earlier prototypes were 0.0.x, called v0-. The idea for 0.2, or v0+, is to compile with LLVM, without ruling out the alternatives. GCC and other options are worth trying too, to compare what each one has to offer.

## Syntax

**Memory symbols and action keywords.** Memory markers indicate how code receives or borrows a value. Immediate actions such as `rescue`, `raise`, and `elif` use keywords. The distinction applies to these uses.

Why: A memory marker describes access to a value. A keyword such as `raise` acts at that point in the program.

```zr
s: &text
```

**Operator meanings in expressions.** Expression operators follow TypeScript semantics where Zerulean uses them for the same purpose. Position distinguishes, for example, the `?` of an optional type from the `?` that chooses between two values. This rule covers only the operators Zerulean provides.

```zr
ready ? a : b
```

**Type annotations with a colon.** A variable, field, or parameter type annotation puts a colon and the type after the name.

```zr
count: i32 = 3
```

**Distinguishing blocks from argument groups in braces.** In an argument, `{ ... }` groups fields. To the left of `:=`, braces extract fields by name. After `:=`, `return`, or `=>`, bare braces open a block. An argument group used as a value there takes the form `({ ... })`. A block used as a value must return something. A block that only wraps a call that already produces that value triggers a warning.

Why: A function can take another function as an argument and execute it.

```zr
options := ({ attempts: 3 })
```

**Logical operators.** `&&`, `||`, and `!` have their usual meanings. There are no other logical operators. `bool` also has `^`, which comes from the bitwise operations.

## Variables

**Local declarations with inferred or explicit types.** A local declaration gives a name and an initial value. With `:=`, Zerulean infers the type from the value. An explicit type follows `:`, and its value follows `=`.

```zr
a := 1
b: i32 = 1
```

**Reassigning a mutable variable.** A local variable can be reassigned by default. After declaration, `=` changes its value.

```zr
n := 1
n = 2
```

**Fixed variable marker with or without a type annotation.** A `!` immediately after the name prevents reassignment. The marker has the same position whether the type is explicit or inferred.

```zr
a! := 1
b!: i32 = 2
```

**What ! freezes.** `!` freezes assignment only. The value's contents can still change, for example by adding elements to an array. The marker means the same thing on variables and fields.

```zr
xs! := [1, 2]
xs.push(3)      // allowed
xs = [4]        // does not compile
```

**Conflicts with other module declarations.** A local variable cannot shadow a visible declaration from the module. This includes imported names and functions defined in the file.

Why: Zerulean should flag shadowed names.

**Reinitializing and retaining names such as _err.** A name that starts with `_`, such as `_err`, can be reinitialized with `:=` in the same scope. The value of `_err` remains available for inspection even when the same declaration receives another result.

Why: This lets a declaration reuse the error name when it receives the next result.

```zr
a, _err := first()
b, _err := second()
```

## Numbers

**Basic integer and floating-point types.** The basic integers have 8, 16, 32, or 64 bits. The `i` prefix indicates signed integers, and `u` indicates unsigned integers with a minimum of zero. The types `f32` and `f64` represent floating-point numbers. All these types are available without a module import.

```zr
n: u16 = 500
```

**Boolean type name.** The type of `true` and `false` is `bool`.

```zr
ready: bool = true
```

**Machine-sized integers.** `usize` is an unsigned integer the size of an address on the target machine. It is the type of an array's length and of the index produced by `for`. Its signed counterpart is `isize`.

Why: An array's index and length can be compared directly.

```zr
n: usize = xs.len()
```

**Support for additional integers up to 128 bits.** Zerulean supports `i128` and `u128`, signed and unsigned 128-bit integers, respectively, if the compiler can support them. The compiler must be able to omit anything the program does not use from the binary.

```zr
n: u128 = 1
```

**byte alias for the eight-bit unsigned integer.** `byte` and `u8` name the same eight-bit unsigned integer. `i8` remains the eight-bit signed integer.

```zr
b: byte = 65u8
```

**Type suffixes on numeric literals.** A numeric literal can specify its type by appending the type name without a space.

```zr
42i32
```

**When integer conversions are implicit and when they require as.** Integer types can be mixed without an explicit conversion if the entire range of one fits in the other. For example, `i32 + i64` produces `i64`. When the source may contain values outside the target range, the conversion requires `as`. It produces the value if it fits or an error if it does not. Mixing `i32` and `usize` requires an explicit conversion of one operand.

```zr
n, err := large as u8
```

**Integer overflow behavior.** If the result of an integer operation does not fit its type, the calculation stops by default. `rescue` can handle this limitation. `checked { ... }` can return the arithmetic failure as a value.

Why: The machine's limits should be possible to handle explicitly.

```zr
n, err := checked { return a + b }
```

**Overflow in optimized builds.** As in Rust, development builds check addition, subtraction, and multiplication for overflow and stop when it occurs. Optimized builds skip the check, and the number wraps around. `checked` always catches overflow.

**Integer division by zero.** Integer division stops the calculation if the divisor is zero. `checked { ... }` can return the error, and `rescue` can handle the interruption to the block. Integer division keeps its type.

```zr
q, err := checked { return a / b }
```

**Floating-point division by zero.** Dividing a finite nonzero floating-point number by zero produces infinity with the corresponding sign. Dividing zero by zero produces NaN, the value for an undefined numeric result.

```zr
x := 1.0 / 0.0
```

**Name for arithmetic limitations.** Integer overflow and integer division by zero are called limitations. The term describes a limit of the calculation and avoids assuming that the programmer made a mistake.

**Float-to-integer conversion with as.** `as` discards the fractional part and then checks whether the result fits. `1.9 as i32` produces `1`. The conversion returns an error if the result does not fit or if the input is `NaN`. Code can call `round` or `trunc` from `zr:math` first to choose a different behavior. Converting an integer to a float rounds to the nearest representable value without an error, as in Rust.

**Time, Instant, and DateTime.** `Time` is an unanchored duration. `Instant` is a monotonic clock measured from machine startup where the system reports it, and otherwise from the first reading, with no calendar. `timeout` and `sleep` use it. `DateTime` is a date and time in UTC without a time zone. Subtracting two points in time produces a `Time`, and adding a `Time` to a point in time produces another point in time. `Instant` and `DateTime` can be mixed. The programmer is responsible for any resulting error. A `Time` year is 365.2425 days, and a month is one twelfth of that.

```zr
elapsed := Instant:now() - start
```

**Time representation.** Internally, `Time`, `Instant`, and `DateTime` are `i128` integers in nanoseconds, aligned to 8 bytes. The representation is opaque. Constructors such as `Time:asMillis` create values, and `.millis()` or `.totalMillis()` read them. The underlying bytes are never exposed. `==` compares exactly. Conversions at external boundaries round down.

**Importing time types.** The time types (`Time`, `Instant`, and `DateTime`) come from `zr:time` and are outside the prelude. The import is `import { Instant, DateTime, Time } from "zr:time"`.

**Integer is a type.** `Integer` is a `type` that lists the integer types and has no interface contract. Its definition is `type Integer = i8 | i16 | i32 | i64 | isize | u8 | u16 | u32 | u64 | usize`. `T: Integer` means `T` is one of those types, as in Go's generic type lists.

**Bitwise operations.** Integers have `&`, `|`, `^`, `<<`, and `>>`, with `&=`, `|=`, `^=`, `<<=`, and `>>=`. `bool` has `&`, `|`, and `^`, which always look at both sides. Both sides have the same type, or one that fits in the other, except in a shift, where the amount can be any integer.

```zr
access := READ | WRITE
if access & WRITE != 0 { save() }
```

**Math.** Math is imported from `zr:math`, as standalone functions or through `Math`. `Math:max(a, b)` is the same as `max(a, b)`. These are not methods on numbers, and that includes `abs`, `min`, `max`, `round`, and `trunc`. The constants `PI`, `TAU`, and `E` come from there too.

```zr
import { sqrt, max, Math } from "zr:math"

sqrt(9.0)
max(a, b)
Math:max(a, b)
```

**Flipping bits and writing in binary.** `~x` flips every bit of an integer, and `!` is for `bool` and for asking whether an optional is empty. An integer can also be written in binary, `0b1010`. Each number type has its limits, `i32:MAX` and `i32:MIN`, and a float is written with any number of digits with `x.toFixed(2)`, which gives text. A user-defined type can define `[~]`.

```zr
withoutWrite := access & ~WRITE
```

## Text

**Text as an array of encoding units.** Zerulean has a dedicated text type built on an array. In UTF-8, that array contains bytes. Text follows the array's access and ownership rules and adds operations that preserve its encoding.

Why: Code can use text directly while making its units in memory clear.

```zr
s.bytes()
```

**Text encodings and their units.** Zerulean offers three encodings. `utf8` stores eight-bit units (`u8`), `utf16` stores sixteen-bit units (`u16`), and `utf32` stores one rune, a Unicode value, per thirty-two-bit unit. In UTF-8 and UTF-16, one rune can span several units.

**Usual name for UTF-8 text.** `text` is the usual name for `utf8`. Both name the same type. The former name was `string`.

Why: The name should be understandable to someone encountering UTF-8 for the first time.

```zr
name: text = "Anna"
```

**The rune type for a Unicode value.** A `rune` takes four bytes and represents a Unicode scalar value such as `ñ`. A visible symbol can consist of several runes, as in a family emoji. The four bytes are the size of the `rune` value. The same value can take fewer bytes in UTF-8 text.

```zr
letter: rune = 'ñ'
```

**Validity guarantee for UTF types.** A value of type `text`, `utf8`, `utf16`, or `utf32` must contain valid text in the encoding specified by its type. An array of units such as `byte[]` can store arbitrary data.

Why: The compiler should handle differences between Zerulean and the target language.

```zr
data := s.toBytes()
```

**Common interface for UTF encodings.** `UTF` is the common interface of `utf8`, `utf16`, and `utf32`. An interface specifies which operations are available on a value regardless of its concrete type.

**Static conversion functions on Text.** `Text`, with an uppercase T, groups the functions for converting between text representations. They are static functions called on `Text` itself. The UTF-8 text type is `text`, with a lowercase t. They are `Text:toUtf8`, `Text:toUtf16`, and `Text:toUtf32`.

**Conversion between valid UTF encodings.** Converting valid text between UTF-8, UTF-16, and UTF-32 preserves the sequence of runes. The number of units may change. Every character converts without error. These conversions are available through `Text`.

Why: All three encodings can represent the same Unicode values.

**Checked conversion from text to number.** `as` converts text to a numeric type. It returns the number if the text represents a value that fits the requested type. Otherwise it returns an error.

```zr
n, err := "42" as i32
```

**Units for direct UTF-8 indexing and iteration.** For `text` and `utf8`, `s.len()` counts bytes, `s[i]` reads a byte, and `for b in s` iterates over those same bytes. For example, `"ñ"` occupies two positions. `s.runes()` provides iteration over runes.

Why: Direct access uses the units of the array underlying the text.

```zr
for b in s { consume(b) }
```

**Units for UTF-16 and UTF-32 length, indexing, and iteration.** Length, indices, direct iteration, and slice positions use the units of the underlying array. `utf16` counts `u16` units, so an emoji can occupy two positions. `utf32` counts runes. A slice that produces text must respect rune boundaries.

Why: Text inherits the access rules of the array for its encoding.

```zr
s.len()
```

**Byte, rune, and grapheme views.** `s.bytes()` and `s.runes()` read the original text without copying it. The first view exposes bytes, and the second lets code iterate over runes. Both use parentheses because they are method calls. A view by grapheme, the characters as a reader perceives them, is deferred until after v0.

```zr
for r in s.runes() { consume(r) }
```

**Mutable copies of text units.** `s.toBytes()` creates a separate byte array, and `s.toRunes()` creates a separate rune array. Changes to either array leave the original text intact. Grapheme copying is deferred along with grapheme support.

Why: A copy allows elements to be removed or changed.

```zr
data := s.toBytes()
data.pop()
```

**Modifying and growing text according to access.** A parameter `s: text` borrows a read-only view. An owner or an exclusive borrower (`s: &text`) can use methods to modify and grow the text as long as it remains valid. A parameter `s: *text` takes ownership.

```zr
appendMark(s: &text) { s.push("!") }
```

**Ownership and lifetime of a text literal.** A literal such as `"hello"` can be borrowed as a view for the entire lifetime of the program. An owning field gets its own text when the literal is stored in it, without a `clone` call. Read-only access to the literal prevents it from growing.

Why: This lifetime makes it easier to generate Rust from Zerulean.

```zr
greet("hello")
```

**Operations text inherits from arrays.** Text inherits operations such as `len()`, `push()`, and `pop()` from the array for its encoding, provided the remaining text stays valid. As a result, `pop()` removes the entire last letter.

Why: This keeps the core small and the names recognizable when reading the code.

```zr
s.len()
```

**Removing the last character with pop.** If the text contains a rune, `s.pop()` removes the last rune and returns it in full. For example, `"añ"` yields `ñ` and leaves `"a"`. To remove a single byte, code can call `pop()` on the copy returned by `s.toBytes()`.

Why: Removing the whole rune keeps the remaining text valid.

```zr
last := s.pop()
```

**Slices and writes that would split a rune.** A slice stops if it starts or ends in the middle of a letter. For example, the first byte of `ñ` cannot be returned on its own as UTF-8 text. `s.toBytes()` makes a copy whose bytes can be freely sliced or modified. A write such as `s[i] = b` cannot change an individual byte of text.

```zr
"ñ"[0..1]
```

**Joining text with addition or push.** `a + b` joins two texts and returns the result. With write access to `a`, `a.push(b)` appends the contents of `b` to `a`.

```zr
greeting := "Hello, " + name
```

**Result encoding when joining texts with different encodings.** Joining texts with different encodings produces a result in the encoding of the left operand. The compiler warns that it converts the contents of the right operand.

```zr
a + b
```

**Content equality across encodings.** `==` compares content even when the two texts use different encodings. `===` compares the addresses of the two values.

```zr
a == b
```

**Trimming, splitting, replacement, and case conversion methods.** The library offers `trim` to remove spaces at the ends, `split` to divide a text, `replace` to replace content, and `toUpper` and `toLower` to change case. These methods extend the `UTF` interface so they work with all three encodings.

```zr
parts := line.split(",")
```

**Prefix and suffix checks.** The library includes `startsWith` and `endsWith` to check whether one text starts or ends with another.

```zr
path.endsWith(".zr")
```

**Interpolating expressions and calls in ordinary text.** An expression in braces inside an ordinary text literal inserts its result. The expression can include a function call. Interpolation is active without a prefix and opens directly with `{`.

```zr
"Hello, {name()}"
```

**Protocol for representing a value as text.** A type can define `[text]` to specify how its values appear in interpolation. The brackets are part of this special method's name. Its former name was `[string]`.

```zr
"{value}"
```

**Literal braces in interpolated text.** In ordinary text, `\{` produces a literal opening brace and `\}` produces a literal closing brace. This allows literal braces and interpolated expressions in the same result.

```zr
"\{value: {n}\}"
```

**Multiline text.** Multiline text is delimited by backticks and interpolates with `{ }` like other text. Each line has its leading spaces stripped up to the column where the opening line begins. Any extra spaces remain.

```zr
query := `
SELECT *
  FROM users
`
// "SELECT *\n  FROM users"
```

**Basic escape sequences.** In ordinary text, `\n` represents a line break and `\t` represents a tab. The other basic escapes can follow the C# and Rust convention. `\\` represents a backslash, `\"` a double quote, `\r` a carriage return, and `\0` the null character. These four follow the convention.

```zr
"name\tvalue\n"
```

**Under-indented lines in multiline text.** A line with less indentation than the opening line begins at the left edge and triggers a compiler warning.

**Writing a character by its number.** A character can be written as `\u` followed by exactly six digits. The digits are padded with zeros and use no braces, as in `\u0000F1` and `\u01F600`.

Why: One form without braces covers all of Unicode.

**Handling potentially invalid text.** A `text` or `utf16` value is always valid. Potentially invalid external data is stored in `byte[]` or `u16[]`. `data as text` and `raw as utf16` are strict. If the data is invalid, the value is `nil` and the error gives the location. `Text:repair(data)` always returns text, replacing invalid parts with �. It also returns an `Error?` that reports whether any replacements were needed. `byte[]` and `u16[]` have `split`, `trim`, `replace`, `startsWith`, and `endsWith` just like text.

```zr
s, err := Text:repair(data)
```

**Searching text.** `s.contains(t)` tells whether it is there, and `s.indexOf(t)` gives its position, counted like `len()`, or `nil`. The views of text are `s.bytes()` and `s.runes()`, and the copies are `s.toBytes()` and `s.toRunes()`. With `as`, a rune converts to a number and back, and a `rune[]` converts to text.

## Memory

**Access markers in signatures and unmarked calls.** A function signature says whether it borrows a value for reading, borrows it for exclusive modification, or takes ownership. On a parameter, the marker precedes the type. On a method, it precedes the type the method belongs to. The call has the same syntax in all three cases.

```zr
buf.fill(10)
```

**Read borrowing by default.** An unmarked parameter or a method with no marker before its type borrows the value for reading. The owner retains ownership. Exclusive modification must wait until the read borrows end.

```zr
count(xs: i32[]): usize => xs.len()
```

**Exclusive borrowing for modification.** `&` before the type allows modification of the borrowed value. While the exclusive borrow lasts, no other code can read or modify that value. The owner sees the changes when the call ends.

```zr
addItem(xs: &i32[]) { xs.push(1) }
```

**Moving ownership with an asterisk.** With `*` before the type, the function takes ownership of the value and can keep it. On a method, `*` before the type means the method takes ownership of the instance. The alternatives `^` and `_` were ruled out for this use.

Why: `^` felt unfamiliar, and `_` had an undesirable association with its use in Go.

```zr
save(record: *Record) { saveToDisk(record) }
```

**Small structs also move.** A struct always moves, regardless of size. After `b := a`, `a` is unavailable. `b := clone a` keeps both values.

**Moving by assignment and using the source afterward.** When a value that does not copy automatically is assigned, the destination becomes its owner. Using the source after the move is a compile-time error. The assignment can request a copy to produce two independent values.

```zr
b := clone a
```

**Explicit copy syntax.** `clone` before an expression requests a copy of it.

```zr
b := clone a
```

**Copy depth for values with owned or shared fields.** Cloning a struct copies all the data it owns, including the arrays and structs it contains. A copy of a field holding a shared reference still points to the same object.

```zr
team2 := clone team
```

**Single source for a returned borrow.** A function that receives one borrowed value can return a borrow of that value without specifying where it came from. The caller can use the result only while the source value remains available.

**Partial struct moves and field replacement.** When an owner moves one field of a struct into a function, the other fields remain usable. The moved field must be replaced before the whole struct can be used again.

```zr
save(u.address)
u.address = newAddress
saveUser(u)
```

**Borrowing or moving an element still in an array.** An element still in an array, unless it copies automatically, cannot move into a function that takes ownership. As in Rust, this does not compile. The element must be cloned or removed from the array.

**Copy-free views when slicing text or arrays.** Slicing text or an array produces a view. The view gives read access to part of the original data without copying it.

Why: This makes it easier to translate Zerulean to Rust.

```zr
head := data[0..3]
```

**Text and array parameters as read views.** An unmarked text or array parameter receives a read view without copying the data. `&` allows the function to change the contents and grow the value. `*` gives the function ownership.

Why: The distinction between owner and view makes it easier to generate Rust.

```zr
addItem(xs: &i32[]) { xs.push(4) }
```

**Where a view can be stored and when it needs a copy.** A view can be kept in a local variable, passed as a parameter, or returned while its source remains alive. A text or array field owns its data. Initializing it from a view requires `clone`. A literal needs no `clone`.

Why: Views should translate directly to Rust.

```zr
path := line[4..10]
r := Request { path: clone path }
```

**Warning for renaming a variable.** When `b := a` only moves the data to another name, the compiler warns that the statement merely renames the variable and achieves nothing else.

```zr
b := a   // warning: this only renames a
```

**Borrowing through the last use.** A local borrow ends at its last use, even if its block stays open.

**Moving a fixed field.** A fixed field cannot be replaced. If the whole struct will be needed later, the field must be copied with `clone` before giving it away.

**Rust as the reference for memory.** Zerulean uses Rust as its reference for memory decisions.

**Read-only values.** A read-only view can be stored in another variable, which is still a view. Owning the data requires a clone.

**Warnings when defining one variable from another.** Defining one variable from another gives a warning when it merely renames a value that moves, and an error if the original is used afterwards.

**What copies automatically.** Only numbers, `bool`, `rune`, enum cases, and unions made only of these or of literals copy automatically. Enum cases act like references to their table. Everything else moves, including tuples and optionals. The 0.1 types represented internally as numbers, `@T`, `Time`, `Instant`, `DateTime`, and `T[N]`, also move. Using them twice requires `clone`.

**Source of a returned borrow.** The source of a returned borrow is not written. The compiler infers it from the body by following the value through renames, extractions, and calls, and generates the Rust lifetime annotations. The code does not compile if the source dies before the result is used or if there is no body to inspect and the signature leaves the source ambiguous, as can happen with interfaces and callback types. An owned result requires `clone`.

Why: Rust requires the source in the signature (`<'a>`). C skips the check and the program fails at runtime. Swift avoids this by reference-counting every object. Zerulean infers the source and requires an explicit `clone` where inference is insufficient.

**ref wraps the value.** `ref x` puts `x` in a shared box and returns a handle. `x` moves into the box and is no longer usable. This is shorthand for `Ref:new(x)`, which follows the `Type:new` convention. `ref` on a handle returns another handle to the same box. All handles reach the box directly. `b := a` moves the handle like any other value. If `a` is already shared, `Ref:new(a)` makes a new box containing the handle and returns a `Ref<Ref<T>>`.

```zr
a := ref Counter { n: 0 }
b := ref a
```

**Three kinds of reference.** There are three handles, each with its own keyword and type. `ref` (`Ref<T>`) is a shared box. `vref` (`VRef<T>`) is a read-only handle to a box that other handles can write. `iref` (`IRef<T>`) is a frozen box that no one can write. They are created with `Ref:new`, `VRef:new`, and `IRef:new`. `VRef` is the common base. It has only the `read` gate, which all three share. `VRef:new` accepts a `Ref` or an `IRef`. A `vref` cannot yield a `ref` because it lacks `write`.

**Direct reads from an iref.** `IRef<T>` is a struct with `pub read!: RefLock<T>` and `pub v!: T`. Code reads it directly with `.v` without a lock. Like Rust's `Arc`, it never lends its `v` with `&`. Its `read` gate lets it serve where read access is requested, and its `lock` acquires nothing. With an `iref` in hand, `lock i.read` is redundant and triggers a compiler warning. Its contents are also frozen, except for values with their own locks or atomic values.

```zr
pub struct IRef<T> {
  pub read!: RefLock<T>
  pub v!: T
}
```

**An iref is frozen on the outside.** As with Rust's `Arc`, the fields of an `iref` are fixed. Contents with their own lock, such as a `Ref`, still use that lock and can be written with `lock`.

**Cloning a handle.** `clone` on a reference gives another handle of the same type without acquiring the lock. A `ref` yields a `ref`, a `vref` yields a `vref`, and an `iref` yields an `iref`, as with Rust's `Arc::clone`.

**== and === between handles.** `==` compares the visible state of an object without reading anything behind a lock. For two handles, this tests whether they point to the same box. `===` compares the addresses of the two objects. Two handles to the same box therefore give `false`. A type can define `[==]` to compare something else.

```zr
a := ref 5
b := ref a
sameBox := a == b      // true
sameHandle := a === b   // false
```

**Box for separate storage.** A field cannot have the type of its own struct because a struct stores fields inline. A list, tree, or AST uses `Box<T>` for links. `Box:new(value)` creates one, and calling it like a function reads it through `[call]`. `Box` is safe and independent of `mem`. It is a struct written in ordinary Zerulean that stores a function returning the value. Its `[call]` lends the stored value on every call.

```zr
struct Node {
  value: i32
  next: Box<Node>?
}
```

**Pointers with @.** `@T` is the type of an address, `@x` is the address of `x`, and `p@` is the value at the address. Taking and passing an address is unrestricted. Dereferencing it requires `unsafe`.

**Unsafe blocks and functions.** `unsafe` can introduce a block or mark a function. A function marked `unsafe` can only be called from an `unsafe` block. The block contains the requirement. A safe function can call an unsafe function inside its own `unsafe { }` and remain safe.

**mem is an instance.** `mem` gives low-level code direct access to system memory. `Box:new` is the safe way to store a value separately. `mem` is an ordinary Zerulean constant, `pub mem! := SystemMem {}`, imported from `zr:memory`. Each allocator is called directly, as in `arena.create(value)`. The `{ allocator: arena }` option is removed.

```zr
import { mem } from "zr:memory"
```

**Memory, the allocator interface.** `Memory` is an explicit interface with the minimum operations to reserve a chunk of memory and return it. `create`, `alloc`, and their `try` versions are extensions of `Memory`, written once and available on every allocator. `SystemMem` is the system allocator. `ArenaMem` is the arena allocator, created with `ArenaMem:new()`. Code can also implement its own allocator. A function takes `m: Memory`, and the caller decides where the memory comes from.

```zr
loadItems(m: Memory) { a := m.create(5) }
```

**How elements in mem.alloc are initialized.** `mem.alloc<T>(n)` follows array rules. `n` is the capacity, and by default the chunk starts empty. `{ fill: value }` or `{ map: (i) => … }` starts it with values. Reads are limited to the length, and the length only grows on writes. When the chunk is dropped, every element up to the length runs its `[dispose]` once, from first to last, as in Rust. The memory is then freed.

```zr
xs := mem.alloc<i32>(10, { fill: 0 })
```

**mem edge cases.** A zero-sized type requests no memory. `n = 0` gives an empty chunk. If `n × size` overflows, the program stops as it does when it runs out of memory, and `tryAlloc` returns `nil`. The name remains `mem`.

**mem.create remains available.** `mem.create(value)` produces the low-level owner from an allocator. `Box` serves as the safe link.

**A handle's gates.** Each handle has its gates as fixed fields. `read` is a `RefLock<T>`. Only a `ref` has `write`, a `RefLock<&T>`. Both reach the same data and lock. The `read()` and `own()` methods and `Readonly<T>` are removed.

```zr
pub struct Ref<T> {
  pub read!: RefLock<T>
  pub write!: RefLock<&T>
}
```

**Unmarked borrows are read-only.** Borrowed values follow the parameter rule even as type arguments. An unmarked borrow allows reads only. `&` allows writes, as in `RefLock<&T>`. Read-only access extends through fields. It prevents field assignment, `push` on a nested array, and calls to an `&` method. The rule applies to parameters, gates, and `iref`. Owned variables are outside this rule. A write gate received without `&` allows writes within its `lock`. The `lock` grants the permit, like Rust's `RwLock::write(&self)`. A `vref` cannot be converted back to a `ref` or an `iref`.

**Passing and cloning a gate.** A read-only function requests the read gate and can use any of the three handles. Passing `r.read` lends it for the duration of the call. Cloning a gate gives another handle with the same access rights. It keeps the box alive and can be stored or sent to another task.

```zr
total(r.read)
reader := clone r.read
```

**Using ref on an iref does not compile.** `ref` on an `iref` does not compile because the value is already a box. `clone` gives another handle to an `iref`.

**Completion criteria for low-level support.** Low-level support is complete when programmers can write their own `Ref`, `Queue`, and `Topic` in Zerulean, as in Rust.

**What unsafe enables.** `unsafe` enables a fixed set of operations. It allows dereferencing a `@`, calling a function marked `unsafe`, taking a `lock` on an address stored earlier, and accessing a mutable module variable without `lock`. All other checks still apply.

**Two levels of unsafe.** Like `checked`, `unsafe` takes either a block or options followed by the block. The default level, `structured`, works with structured memory. `unstructured` adds unstructured memory operations. These include viewing bytes, uninitialized memory, addresses obtained from numbers, interpreting bits as another type, assembly, and calling C through its ABI. A function marked at one level can only be called from that level or a higher one. The levels indicate what to review and enforce no safety boundary of their own.

```zr
unsafe { x := p@ }
unsafe({ level: "unstructured" }) { … }
```

**Low-level capabilities.** Low-level capabilities are exposed through `unsafe` functions modeled on Rust. They include address arithmetic, taking an address from a number, viewing memory as bytes, volatile access, assembly, and calling C through its ABI. With these functions, Zerulean can implement drivers and its own library without depending on third parties.

**Attributes with #[…].** An attribute is a `#[…]` line before a declaration, as in Rust. `@` is reserved for pointers. `#[sglthrd]`, short for *single thread*, marks a type that can only be used on one thread. The compiler keeps it on that thread. This is the only case that needs a marker. Other types cross threads without one. `#[layout("c")]` lays out fields as C does for calls through the C ABI, like Rust's `#[repr(C)]`.

```zr
#[sglthrd]
pub struct MyRc<T> {
  box: @RcBox<T>
}
```

**Asm for assembly.** `Asm` is imported from `zr:asm`. `Asm:exec<T>("…")` runs processor instructions at the `unstructured` level. Variables go in through `{name}`, and the result comes out through `{out}`. `Asm:arch()` is an enum for the target processor family. It resolves at compile time, leaving only the selected branch. `Asm:has("…")` checks at runtime whether the processor provides a special instruction. `asm` is no longer a keyword.

```zr
Asm:exec<u64>("add {out}, {a}, {b}")
```

**Cloning is always explicit.** Zerulean doesn't clone on its own to keep a value. Operations that give something new because that is what they are for, such as `fill` or `toSorted()`, do copy it. A second owned value requires `clone`. Without it, the code does not compile, and the error says where to put it. This applies to using a value again after moving it with `*`, storing a view in a field, and using a borrow after its source has died.

```zr
save(clone record)
inspect(record)
```

## Functions

**Declaring a named function.** A named function declaration consists of the name followed by the parameters in parentheses. A visibility marker, if present, goes before the name. The declaration needs no keyword such as `fn`.

Why: An extra keyword would serve no purpose.

```zr
sum(a: i32, b: i32): i32 { return a + b }
```

**Declaration scope of named and anonymous functions.** Named functions are declared at file scope. Inside another function, an anonymous arrow function can be stored in a local variable.

```zr
twice := (n: i32) => n * 2
```

**Return type in a function signature.** A function or method specifies its return type with `:` and the type after the closing parenthesis of the parameter list.

```zr
twice(n: i32): i32 { return n * 2 }
```

**Explicit return in bodies with braces.** A function body in braces uses `return` to return a value. An expression at the end of the body does not return on its own.

```zr
twice(n: i32): i32 { return n * 2 }
```

**Functions and methods with a single-expression body.** A named function or method can have a single expression as its body. `=>` after the signature returns the value of that expression.

```zr
twice(n: i32): i32 => n * 2
```

**Body and result of an arrow function.** An arrow function with an expression after `=>` returns the expression's result. Braces after `=>` open an ordinary body that returns with `return`.

```zr
twice := (n: i32) => n * 2
```

**Data captured by a callback.** A callback that is stored or returned takes ownership of the data it uses because the time of the call is unknown. The data is then unavailable outside the callback. A clone made first keeps a copy available. A callback that runs immediately, as in `map`, behaves like any other block and leaves the data available.

```zr
copy := clone record
onSave(() => inspect(copy))
inspect(record)
```

**Variadic parameters and array expansion.** Any function can take a variable number of arguments. Only the last parameter can use the form `...name: T[]`. Inside the function it is a read view. At the call site, individual values can be listed, or `...` can pass the elements of an array.

Why: This follows a familiar convention that works for all functions.

```zr
count(...xs: i32[]): usize => xs.len()
n := count(...numbers)
```

**Specifying a function's return value.** A named function declares its return type if it returns a value. Omitting the type means the function returns nothing. An arrow function can infer its return type from its expression. An explicit annotation can require a specific type or place the value in a more general type, such as an interface.

```zr
twice(n: i32): i32 { return n + n }
ys := xs.map((x) => x + 1)
```

**Function types.** A function type uses TypeScript syntax with parentheses and an arrow, as in `(x: i32) => i32`.

**An arrow can be void.** An arrow can produce no value, as in TypeScript. `if ready => save()` is valid even if `save` returns `void`.

**void.** `void` is a type and a keyword. It means there is no value. It can appear wherever a type goes, as in `(): void`, `() => void`, `Result<void>`, or `Async<void>`. As a keyword, `void` cannot name a variable, function, or field. `void?` does not exist because there is no value that could be `nil`.

```zr
notify(f: (n: i32) => void): void { f(1) }
```

## Blocks

**Common block form and name.** This construct is called a block. It can have a header indicating what it does, a `#` label, the applicable arguments, a body, and a `rescue` to handle a failure. A function's name heads its block.

Why: Learning to read one header helps in reading the others.

```zr
for#rows row in rows { process(row) }
```

**How blocks relate to scopes.** Every block opens a scope, a region of the program where the names declared there are usable. Other constructs can also open scopes.

**Standalone block as a separate scope.** A pair of braces can open a scope in the middle of the code. Declarations inside it become unavailable on exit. The block can also have a name.

```zr
{ copy := source
  consume(copy) }
```

**Block families by how they deliver results.** `if`, `for`, and `match` control what code runs and can deliver a value directly. `async`, `fiber`, and `thread` produce a task of type `Async<T>` whose result is of type `T`. `checked` has its own treatment because it yields the calculation result together with a possible error.

```zr
t := async compute()
```

**Labels for naming a block and directing an exit.** A block is named by appending `#name` to its opening keyword or placing `#name` before the braces of a standalone block. From inside, `return#name` transfers control and, where applicable, a value to that block. `break#name` exits a loop or a `match` without a result.

```zr
for#rows row in rows { for item in row { if item == 0 { break#rows } } }
```

**Returning directly to the function from another block.** Inside a block that would receive a `return`, `return#` without a label exits the current function directly. The function's return value can follow the `#`. This form is unavailable inside `defer`, which cannot return a value.

Why: Repeating the function name would force a change to those exits whenever the function is renamed.

```zr
return# error("invalid data")
```

**Nesting headers that share a body.** Consecutive headers can share the body that appears at the end. They read from left to right. The leftmost wraps the second, and so on.

```zr
thread for x in xs { process(x) }
```

**The return target depends on who expects the result.** When a block's result is used, a `return` aimed at the block delivers the value to the code expecting it. An `if` that only runs code lets `return` pass through to the appropriate outer target. A label selects the target explicitly.

```zr
n := if ready { return 1 } else { return 0 }
```

**Result inference when some paths have no value.** If every path out of a block gives a value of type `T`, its result is `T`. If some paths deliver a value and others end without one, the result is `T?`, which allows `nil`.

```zr
n := if ready => 1
```

**Annotated return types and all paths.** With a result annotated as `T`, every path that finishes normally must deliver a `T`. An annotation of `T?` allows some paths to end without a value.

```zr
n: i32 = if ready => 1 else => 0
```

**Placement of a block's result type annotation.** A block's result type can be specified with `: Type` in the header that produces the value or on the variable that receives it. In a chain of headers, the annotation can go on any header that produces that value.

```zr
name := if(ready): text { return "yes" } else { return "no" }
```

**Type annotations on blocks that wrap results.** In a block that wraps a result, the type in the header describes what the body produces. With a body of type `i32`, `async`, `fiber`, and `thread` produce a task of type `Async<i32>`. In `checked`, the same body type yields a `Result<i32>`.

```zr
t := async(): i32 { return 1 }
```

**Value arrow in control-flow blocks.** In a control-flow block, `=> expression` delivers the value of the expression as `return` would. It can appear in `if` and `match` branches and in a `for` body. If no code expects the block's value, the arrow only evaluates its expression. An explicit `return` still exits to an outer target.

```zr
sign := if n < 0 => -1 elif n > 0 => 1 else => 0
```

**Where values go with one or more chained arrows.** If each block has an arrow, its result goes to the block immediately outside it. If chained headers share a single arrow at the end, the value goes directly to the expression that needs it. If `??` is present, it receives the result before assignment.

```zr
found := (for row in rows for n in row if n == x => true) ?? false
```

**A call or a block when launching a task.** `async f()`, `fiber f()`, or `thread f()` runs a function as a task. The call already supplies the block to execute. A standalone calculation uses a body in braces.

Why: A direct call already identifies the function body.

```zr
t := async { return a + b }
```

**Ternary operator and compact if.** The ternary form `condition ? a : b` and the compact `if` both select between two values. With `elif`, the compact `if` can also have more than two branches.

Why: The ternary form keeps the two-branch case short.

```zr
n := ready ? 1 : 0
```

**Alternative branches with elif and else.** `elif` tests another condition after an `if`. `else` handles the remaining case.

```zr
sign := if n < 0 => -1 elif n > 0 => 1 else => 0
```

**Parentheses in control-flow conditions.** Parentheses are optional around the condition of `if`, the iteration or condition of `for`, and the value inspected by `match`.

```zr
if ready { save() }
```

**Branch selection with match.** `match` chooses a branch based on a value. It can execute an action or produce a result. Braces allow several steps in one branch.

Why: A `match` can choose among several cases and run logic inside each branch.

```zr
n := match x { 0 => 1
  else => x }
```

**Multiple values in one match branch.** Commas separate values that select the same `match` branch.

```zr
n := match x { 1, 2, 3 => 0
  else => x }
```

**Returning the value of a match branch.** If a `match` produces a value, a single-expression branch delivers it with `=>`. A branch in braces can perform several operations and deliver the result with `return`.

```zr
n := match x { 0 => { recordValue(x)
  return 1 }
  else => x }
```

**Target of an unlabeled break.** An unlabeled `break` exits the nearest eligible loop or `match`. An `if` between the jump and its target lets `break` pass through.

```zr
for x in xs { if x == 0 { break } }
```

**Ending branches of a match without a value.** In a `match` used to execute actions, each branch ends on its own. `break` can exit early. Without `break`, the branch still ends without falling through to the next one.

```zr
match x { 0 => save()
  else => finish() }
```

**Covering enum cases in match.** A `match` on an `enum`, a type with named cases, must cover every case. It can list cases individually or use `else` to cover the rest.

```zr
n := match color { Red => 1
  else => 0 }
```

**Unqualified enum cases in branches.** Inside a `match` on an `enum`, a case name can appear without its type name, as in Java.

Why: The type being examined already identifies the enum that defines the case.

```zr
match color { Red => stop()
  else => proceed() }
```

**No matching branch for a number or text.** A `match` on numbers or text can omit `else`. If nothing matches, no branch runs. If the caller collects an optional result, it gets `nil`. If the destination requires a non-`nil` value, the compiler must check that every path delivers one.

Why: A number or text value may be absent from the list of cases. When only certain actions are needed, it is valid for none to apply.

```zr
n: i32 = match code { 200 => 1
  else => 0 }
```

**The value in a type branch.** In a type branch of a `match`, the value keeps its original name and can be used as that type. For example, `shape.radius` works in the `Circle` branch.

**For as the general loop form.** Zerulean uses `for` for general loops, as in Go. It can iterate over elements or a range, repeat under a condition, or use `for { … }` to repeat until the body exits.

Why: A single keyword covers all these cases, as in Go.

```zr
for hasPending() { process() }
```

**Iterating with a position and with tuples.** `for x in xs` yields the element. Its position, when wanted, goes last: `for x, i in xs`. If the element is a tuple, parentheses open it: `for (k, v) in m`, and with a position `for (k, v), i in m`.

```zr
for x, i in xs { display(x, i) }
for (k, v) in ages { stdo.line("{k}: {v}") }
```

**Type of the index yielded by for.** The index in `for v, i in xs` has type `usize`, the unsigned integer type for sizes and indices. The index can be compared directly with `xs.len()`.

Why: The size and positions refer to the same iteration.

```zr
for v, i in xs { consume(v, i) }
```

**Ranges with inclusive or exclusive endpoints.** The range `a..b` starts at `a` and excludes `b`. The range `a..=b` includes both endpoints. Thus `0..10` goes through 9 and `0..=10` goes through 10.

```zr
for i in 0..=10 { consume(i) }
```

**Target of continue with or without a label.** `continue` goes to the next iteration of the nearest `for`. `continue#name` selects the loop that should go to its next iteration, even from within another loop.

```zr
for#rows row in rows { for n in row { if n == 0 { continue#rows } } }
```

**First return as the result of a for.** When a `for` is used as a value, the first `return` aimed at the loop ends iteration and delivers the result. If the iteration ends without reaching any possible return, the result is `nil`.

```zr
first := for n in numbers { if n > 0 { return n } }
```

**Diagnostic for break in a for used as a value.** If code expects a `for` result, the compiler must flag every `break` that could end the iteration without delivering it. If the required type also disallows `nil`, that exit violates the type.

Why: A `break` can leave the receiving code without a value.

**Execution scope of defer and labeled targets.** `defer` schedules work for the exit of its scope. Inside a `for` body, it runs when that iteration ends. `defer#name` selects the scope whose exit triggers the work. In a `for`, each iteration that reaches `defer#name` registers one action. When the selected scope exits, all actions run from last to first, as in Go.

```zr
for file in files { defer file.close()
  inspect(file) }
```

**Applying defer directly to a call.** `defer` can take a call directly. `defer closeFile()` schedules the call for the end of the scope. This is a block without braces, like `async f()`. `defer f(x)` and `defer { f(x) }` are equivalent. Arguments are read when the scope exits. When a block contains only the call, the compiler warns that the braces are redundant.

Why: The function already supplies the block to run.

```zr
defer closeFile()
```

**Combining defer and async in either order.** `defer async closeFile()` waits until scope exit to launch the task. `async defer closeFile()` launches the task immediately and schedules `closeFile()` for the exit of the task's own scope. Both orders are valid.

```zr
defer async closeFile()
```

**Return with or without a value inside defer.** A `return` without a value ends only the `defer` body. A `return` with a value inside that body is a compile-time error. Deferred work cannot replace what the function has already selected to return.

Why: Deferred work runs when its scope is already exiting.

```zr
defer { if closed { return }
  closeFile() }
```

**Arithmetic operations checked by checked.** `checked` checks integer arithmetic limits. If an operation overflows or divides by zero, the failure can be received as an error value. The body can contain loops and other statements.

Why: Known machine limits should be possible to handle without writing a check for every operation.

```zr
n, e := checked { return a * b }
```

**How far checked reaches.** `checked` checks only calculations written in its own block. A call inside the block executes in another scope, so the calculations in that function are unchecked. The depth option extends the check. `depth: 1` reaches the functions called from the block.

```zr
n, e := checked({ depth: 1 }) twice(x)
```

**checked before a call.** `checked twice(x)` is the same as `checked { return twice(x) }`. Both create a block that calls a function. Neither checks what happens inside `twice`.

**Result and return target inside checked.** When the `checked` result is collected, `return` in the body delivers the result of the calculation to the block. The surrounding code receives a `Result`, which can be destructured into two optional values. On success it receives the value and `nil`. On a checked arithmetic failure it receives `nil` and the error.

```zr
n, e := checked { return a / b }
```

**Applying lock to a direct call.** A call can appear directly after `lock(item)`. The item's lock is held while the call runs, just as it would be for a body in braces.

```zr
lock(app.cache) app.cache.add(x)
```

**Launching and waiting inside lock.** Tasks can be launched inside a `lock`. In v0, waits for tasks or anything external must happen before or after the block. Code also cannot `yield` while holding a permit. This rule supersedes the proposed `lock(cache, { wait: true })` option. If a permit ever needs to span a wait, a semaphore would be the place for it.

```zr
lock(cache) {
  cache.push(item)
  async notify()
}
```

**Error returned by lock on deadlock.** If two tasks get stuck waiting for each other's lock, one receives an error from its `lock` and the other proceeds. This also applies in production, following the approach used by databases. Detection runs only after a `lock` has waited for some time, so it adds no cost when all goes well.

Why: A program should be able to detect when two tasks are waiting on each other.

**One lock for several values.** `lock` takes a value or a tuple of values, and the body runs when it holds all their locks. The tuple appears directly inside `lock`. It identifies the values without storing or moving them.

```zr
lock((cache, counter)) {
  cache.push(item)
  counter.n += 1
}
```

**A fixed place for options.** Zerulean keywords and built-in methods take the input first and options last. Several inputs go together in a tuple or array so the position of the options stays fixed. User-defined functions are exempt. An argument group in those functions can go in any position.

Why: A fixed order helps prevent mistakes when writing calls.

```zr
lock((a, b), { entry: "immediate" }) { }
```

**What blocks can do with outside data.** A block can freely read and change outside data without declaring which values it uses. `if`, `match`, `for`, and the other ordinary blocks behave alike. In an `async`, `fiber`, or `thread` block, the task takes ownership of the data.

Why: The lifetime of a task is unknown, so it cannot borrow data. Other blocks finish before execution continues. PHP requires a `use` declaration because its functions cannot see outside variables and `$$name` makes it impossible to tell which variables will be used. Zerulean has neither constraint.

**A deadlock error is a value.** When `lock` detects a deadlock, it returns an expected error as a value. Deadlock is an expected possibility in a `lock`. `rescue` handles unexpected failures.

Why: An error object is easier to handle than a whole `rescue`.

**return# inside a task or callback.** `return#` is valid inside a task or callback. The task or callback is its outermost target. It cannot reach the enclosing function.

Why: A task or callback runs outside the synchronous flow. By the time it runs, the outer function may already have returned.

**The two scopes of a for.** A `for` has a hidden header scope that holds header values and lasts for the full iteration, and a body scope that opens on every pass. The `for` label names the header scope, so `defer#label` runs when iteration ends, once for each time it was registered.

Why: Go handles this the same way, including in `if`, as do most languages.

**Arrow in a block whose result is unused.** An arrow delivers its value to the block. If no code expects the block's value, the block is `void`, as in `match(): void`. Each arrow only evaluates its expression, discards the result without checking its type, and execution proceeds past the block when it ends. `for x in xs => recordValue(x)` iterates over everything even if `recordValue` returns a value. A `return` inside braces exits the function.

Why: The line does what it appears to do. It follows `=>` in a Rust `match` and `->` in a Kotlin `when`. If the arrow always returned from the function, `for x in xs => notify(x)` would stop on its first iteration. The difference from `return` applies only when no code expects the block's value. The compiler can always tell from the written code whether the value is expected.

```zr
for x in xs => recordValue(x)
```

**Deferred work always runs.** `defer` actions run whenever their scope exits, on success or failure. This includes normal completion, `return`, `break`, `continue`, and propagation of a failure from `raise` or a limitation. They run before `rescue` in the same block. If a `defer` fails, the rest still run. If a failure was already propagating when a `defer` also fails, `rescue` receives the latest failure and the first stays chained. If nothing handles it, the message shows both. The exceptions are `stdp.exit` and a task cut off when `main` ends. Its `defer` actions do not run.

Why: In Go, deferred actions also run during a `panic`. `recover` lives inside a deferred action, a deferred action that fails leaves the others free to run, and recovery receives the last `panic` with earlier ones printed in a chain. Java returns the original cause and attaches the failure on close as a suppressed exception. Zerulean handles a failure on close with the `rescue` of its own `defer`.

**match as the branch selection keyword.** The branch selection keyword is `match`. It retains branches with `=>`, no fallthrough, and the ability to produce a value or be `void`. The earlier name, `switch`, drew on Java only for the arrow branches.

Why: The name comes from Rust and describes the operation. The rules are independent of the name. Kotlin's `when` was also considered and ruled out.

```zr
n := match x {
  0 => 1
  else => x
}
```

**Keywords take one value.** A keyword such as `ref`, `clone`, `async`, `thread`, `checked`, or `lock` takes one value without call parentheses. Multiple inputs go in a tuple. Options go at the end of the tuple or on their own in parentheses. Examples are `lock a { }`, `lock (a, b) { }`, and `lock((a, b), { token: t }) { }`.

## Errors and nil

**Ordinary errors as values and exceptional failures.** A function communicates ordinary errors as values, as in Go. It can return its result and the error separately. `raise` and `rescue` handle exceptional failures that interrupt execution.

Why: Invalid data can be handled on the same path that receives it, without making an ordinary assignment interrupt the program.

```zr
k, e := input as Target
```

**Type of an error that may be absent.** A function that can return an error or indicate success with `nil` uses `Error?`. The `?` applies to the error type independently of the type of the other result.

Why: The type must be able to express success.

```zr
return 42, nil
```

**The value that accompanies an ordinary function error.** An ordinary function's signature and contract determine what accompanies its error. It can be a value of the declared type, such as `0`, or `nil` if that type is optional. The error alone does not determine what the other result contains.

```zr
return 0, error("invalid input")
```

**Inference between value and error in as and checked.** Both `as` and `checked` yield an optional value and an optional error. Exactly one is present. If the error is checked to be `nil`, the compiler allows direct use of the value. If the value is checked to be absent, the compiler knows the error is present.

```zr
k, e := input as Target
if e == nil { consume(k) }
```

**Inference between value and error in user-defined functions.** If a function returns `T?` and `Error?`, the compiler can relate the results when it proves that every exit delivers exactly one of them. Then checking one establishes whether the other is present. This requires evidence beyond the signature.

```zr
n, e := readNumber()
if e == nil { consume(n) }
```

**Optional type T? and missing values with nil.** `T?` is an optional type. It holds a value of type `T` or `nil`, which represents its absence.

```zr
n: i32? = nil
```

**Values treated as false.** Only `nil` and `false` count as false in a condition. Testing zero, empty text, or another value as false requires an explicit comparison.

```zr
if message == nil || message == "" { notify() }
```

**Testing an optional directly in a condition.** For a direct test of an optional, `nil` counts as false. For `bool?`, a present value of `false` also counts as false. `value != nil` tests only whether a value is present.

```zr
if flag != nil { consume(flag) }
```

**Optional access to fields and methods.** `?.` can read a field or call a method on an optional value. If a value is present, the access proceeds. If it is `nil`, the access is skipped and the result is `nil`.

Why: This allows the access in a single expression.

```zr
name := user?.name
```

**Using an optional after checking for a value.** After `nil` has been ruled out, a `T?` can be used as a `T` while the compiler can prove it still holds a value. This works both inside a branch that checks for presence and after a branch that exits when the value is absent.

Why: The earlier check suffices if the value cannot be reassigned to `nil` between the check and the use.

```zr
if user == nil { return# }
display(user.name)
```

**Fallback value with a double question mark.** `a ?? b` delivers `a` if it contains a value and uses `b` when `a` is `nil`. A present `false` is preserved. When `a` is a chain of blocks, `??` receives its result before the destination variable does.

```zr
count := possibleCount ?? 0
```

**Rescuing a block and providing a replacement result.** `rescue` follows the block it protects. If the block raises a failure, `rescue(e)` receives the error and can provide a replacement result. If the body ends normally, its result is preserved.

Why: A single request's failure should be containable without bringing down the service.

```zr
n := { return compute() } rescue(e) { return 0 }
```

**Rescue after a function body.** `rescue(e)` can immediately follow a function body, including for a function declared at file scope.

Why: A `rescue` belongs to a scope, and a function has its own scope.

```zr
readValue(): i32 { return compute() } rescue(e) { return 0 }
```

**Rescue on control-flow blocks.** `for`, `match`, and `if` can carry a `rescue`. It protects the block body it is attached to, including a body written with an arrow.

Why: `rescue` applies to the block's scope.

```zr
n := if divisor != 0 => compute() rescue => 0
```

**Rescuing a branch or the whole selection.** A `rescue` before the next `elif` or `else` protects one branch. A single `rescue` at the end can protect the whole selection.

```zr
n := if ready { return compute() } else { return loadValue() } rescue { return 0 }
```

**Block protected by rescue at the end of a chain.** When a chain of headers shares a body, a final `rescue` belongs to the last block, closest to the body. It also covers failures in the expression after `=>`.

```zr
t := async if ready => x / y rescue => 0
```

**Rescue with a single-expression body.** A `rescue` body can be a single expression. `rescue => expression` delivers the value of that expression when the protected body fails.

```zr
n := if ready => x / y rescue => 0
```

**Returning a pair in compact branches and rescues.** An arrow branch and its `rescue` can return two values separated by a comma. If every path delivers a pair, two variables can receive it.

```zr
c, e := if y != 0 => x / y, nil else => nil, error("division by zero") rescue => nil, error("out of range")
```

**Raising text or a native error.** `raise` can raise a failure from text or from any `Error`. In both cases, `rescue(e)` receives a boxed `Error`, the base interface.

Why: This exit is for exceptional situations.

```zr
raise "invalid configuration"
```

**Reraising a failure received in rescue.** Inside `rescue(e)`, `raise e` raises the same error again so an outer `rescue` can handle it.

```zr
{ process() } rescue(e) { recordValue(e)
  raise e }
```

**Conditions with numbers and text.** `if 0 { }` and `if "" { }` compile and enter the body because only `nil` and `false` are false. The compiler warns when a condition is always true or always false.

```zr
if 0 { }   // warning: always true
```

**Result.** `Result<T>` is a single value. It contains either a success of type `T` or an error, exclusively. Internally it is a two-case enum, as in Rust. `T` can be anything, including a tuple or no value, so an error leaves the return shape intact. In Zerulean the error is always an `Error`. `Result<T>` is `Result<T, Error>`. Zerulean uses it for built-in operations that can fail in an expected way. These include `lock`, `checked`, `as`, and waiting on a task with `Async<T>.wait({ options }): Result<T, Error>`. When destructured, `Result<T, Error>` gives the pair `(T?, Error?)`. Destructuring always yields a value and an error. A tuple value can be received whole or destructured in place, as in `(quotient, remainder), err := t.wait()`. `.result()` is no longer available. With no value, `err := …` and `_, err := …` are both valid. User-defined functions can choose what they return.

Why: The result and the error are separate channels. An error should leave the return shape intact.

**A failure propagates through calls.** A failure raised with `raise` propagates through calls to the nearest active `rescue`. If an intervening function has its own `rescue`, the failure stops there unless that `rescue` raises it again.

**Order of deferred actions.** Multiple `defer` actions in the same block and automatic cleanups run in reverse registration order, last in, first out. A resource opened later depends on the earlier one and is closed first. Go, C#, and Rust do the same.

Why: Dependencies determine cleanup order. A transaction finishes before its connection closes.

**An uncollected Result.** The compiler warns if a `Result` is left uncollected, as in `lock(accounts) { … }` or `t.wait()` with nothing on the left. Any error that occurs is lost. For `lock`, the body does not run on error.

Why: Rust warns about an unused `Result`. Treating an uncollected error as a failure for `rescue`, like JavaScript's `await`, was ruled out.

**Silencing a Result warning.** `_ :=` deliberately ignores a `Result` and silences the warning. `_ := t.wait()` does this directly, and `defer { _ := t.wait() }` waits for a task at scope exit.

Why: `_` already means discard in `_, err := …`. This follows `let _ =` in Rust and `_ =` in Go.

```zr
_ := t.wait()
```

**Every block can carry rescue, including defer.** `defer` is a block, and every block can carry `rescue`. This allows a failure on close to be handled on the spot and keeps the original failure visible. A block that disallows `rescue` would break the rules of the language.

```zr
defer { db.close() } rescue(e) {
  stdo.line("on close: {e}")
}
```

**Error is an explicit interface.** `Error` is an explicit interface with one method, `errmsg()`. A custom error is a struct that names the interface in its declaration, preventing accidental conformance. The method name is one word to read directly and to avoid collisions with a method the struct uses for something else.

```zr
pub explicit interface Error {
  errmsg(): text
}
```

**error is a keyword, and Error is the type.** Lowercase `error` is the keyword that creates a basic error, as in `error("…")`. `Error` is the type, so signatures use `Error?`.

**Lock errors have no category.** A failing `lock` returns an `Error` with `errmsg()` and no category field. Custom error types can be added if those errors ever need to be distinguished.

**An error carries no call stack.** An error does not store the call stack because capturing it is expensive.

## Data

**Nominal types at runtime and compile-time forms.** In Zerulean, the identity of a struct, interface, or enum depends on which type was declared. All three, along with extensions, exist at runtime. Argument groups and descriptions written with `type` are resolved at compile time.

**Reusable definitions with type.** `type` names a reusable shape, such as the fields of an argument group or the alternatives of a union. The declaration enables compile-time checks. Validating external data at runtime requires a conversion.

Why: The same description can be used in several signatures.

```zr
type Mode = "auto" | "manual"
```

**Declaring a struct and its fields.** A `struct` defines a named type. The braces contain each field's name and type.

```zr
struct Point {
  x: i32
  y: i32
}
```

**Struct literals and field shorthand.** A struct value is created by naming the type and supplying its fields in braces. All required fields must be present. If a variable and a field have the same name, the name only needs to appear once.

```zr
p := Point { x, y: 0 }
```

**Reassigning fields and marking fields as fixed.** An ordinary field can be reassigned when the code has permission to modify the struct. A `!` after the name fixes the field and prevents reassignment.

```zr
struct Account {
  id!: i64
  balance: i64
}
```

**Omittable fields and the fixed field marker.** With `name?: T`, a field can be omitted when the struct is created. An omitted field starts at `nil`. With `name!?: T`, the field can also be omitted and becomes fixed once the value is constructed.

```zr
struct Entry {
  alias?: text
  origin!?: text
}
```

**Declaring and naming a nested struct within a field.** When a struct field directly declares the fields of another struct, Zerulean creates the nested type. Its name is the parent type, a dot, and the field name.

Why: The field type can be used without declaring it a second time.

```zr
struct User {
  address: { street: text }
}
d := User.address { street: "Sun" }
```

**Named fields and compile-time flattening of argument groups.** An argument group gathers fields in braces. The fields can appear in any order because the compiler identifies them by name. At runtime the call passes the values separately without creating an object to contain them.

Why: A function can define and accept several named parameters without declaring a struct for them.

```zr
movePoint({ y: 2, x: 1 })
```

**Receiving an argument group by field or under a local name.** An argument group can be received in two ways. With `{ x: i32 }` in the signature, the body uses `x`. With `p: { x: i32 }`, it uses `p.x`. The call passes the same fields in braces in either case.

```zr
readValue(p: { x: i32 }): i32 => p.x
readValue({ x: 3 })
```

**Default values in an argument group.** A field in an argument group can take a default with `field: Type = value`. The function uses the default when the call omits the field.

```zr
attempt({ times: i32 = 4 }): i32 => times
attempt({})
```

**Combining and positioning multiple groups in a signature.** A function can place argument groups anywhere among ordinary parameters. A group only changes how the function is called. Omitted arguments take their default values. There is no overloading.

```zr
sendMessage("hello", { urgent: true }, 5)
```

**Using a local argument group as an argument.** An argument group can be stored in a local variable and passed as an argument. The compiler matches its fields to the function's parameters and checks their types. A local argument group value uses parentheses around the braces.

Why: This lets calls reuse arguments. Because names can conflict, the compiler must check the match.

```zr
options := ({ times: 2 })
attempt(options)
```

**Extra fields in an argument group.** A project must be able to choose what happens when an argument group contains a field absent from the signature. This applies when passing a local variable too. The default is undecided, and project configuration can wait until after v0.

Why: An extra field can indicate that the call and signature no longer match.

**Expanding a struct as an argument group.** `...` can pass fields from a struct to a function expecting an argument group. If the call takes ownership of a field, that field moves and the other fields stay usable, as in a Rust partial move.

Why: Expanding the fields can affect active borrows.

```zr
perform(...op)
```

**Returning and destructuring an argument group by name.** A function can return an argument group. The caller can receive its fields by name in braces, even in a different order.

```zr
{ maximum, minimum } := extremes(xs)
```

**Positional tuples as values and multiple returns.** A tuple groups values by position and exists at runtime. It can be returned, stored in a field or array, or nested in another tuple. A multiple return, including a value and error pair, uses the same construct.

Why: Zerulean needs to represent what Rust returns, including a tuple returned by a task.

```zr
pair := ("Anna", 30)
```

**Parentheses in multiple returns with or without an error.** When returning or receiving multiple values in a flat list, commas can separate them without enclosing parentheses. This also applies when one value is an error. A nested tuple keeps its grouping.

Why: Results do not need parentheses simply because they come with an error.

```zr
n, e := divide(a, b)
```

**Destructuring and positional access in tuples.** A tuple can be destructured into variables by position. An element can also be read with a dot and its zero-based position.

```zr
point := (3, 4)
x, y := point
first := point.0
```

**Unions that combine types and literal values.** A union can mix types and literals. The compiler knows the allowed alternatives, and the concrete value determines which one is used at runtime.

Why: A size can be expressed as either a number or unlimited.

```zr
type Size = u32 | "unlimited"
```

**Validation with as when converting to a union.** When converting external data to a literal union with `as`, Zerulean checks that the data matches an allowed value. If it does, the conversion yields the value and a `nil` error. Otherwise, it yields `nil` and an error that can be handled.

Why: Unexpected data should be manageable without the conversion interrupting the program.

```zr
mode, e := input as Mode
```

**The difference between an enum and a literal union.** A literal union describes which values are allowed. An `enum` declares a type with cases that can be iterated over and can have data and methods. An enum can also have cases with no associated data.

```zr
type Trend = "up" | "down"
enum Direction { Up, Down }
```

**Enum forms and associated case data.** An enum can have simple cases, one value per case, or a set of fields shared by all cases. In the third form, each case supplies values for those fields.

```zr
enum StatusCode {
  Ok = 200
  Missing = 404
}
```

**Inferring the type of enum values.** When the case values determine the type, the type annotation after the enum name can be omitted.

Why: The type is already apparent from the case values.

```zr
enum StatusCode {
  Ok = 200
  Missing = 404
}
```

**Declaring enum cases with several fields.** A multi-field enum declares the field names and types in its body. Each case assigns values to those fields by name in braces.

```zr
enum Grade {
  points: i32
  passes: bool
  A = { points: 4, passes: true }
  F = { points: 0, passes: false }
}
```

**Accessing an enum case and its data.** `Enum.Case` yields the case. If the case has an associated value, `Enum.Case()` returns it. If the case has several fields, those fields can be read after calling the case.

```zr
points := Grade.A().points
```

**Enum methods and the meaning of this.** An enum can define methods. Inside the method, `this` represents the case that received the call, and `this()` returns that case's data.

```zr
Grade.isPassing(): bool => this().points > 0
```

**Listing and iterating over enum cases.** `Enum:values()` returns all cases. `for` can also iterate directly over the type. The loop obtains the iterator on its own.

```zr
for grade in Grade { consume(grade) }
```

**Interpolating the key or data of an enum case.** Interpolating an enum case in text inserts its key, such as `Ok`. Calling the case inside the braces inserts the call result, such as `200`.

```zr
c := StatusCode.Ok
line := "{c} {c()}"
```

**Separate enum lookups by key and value.** Looking up an enum case by key and by value uses two operations, `fromKey` and `fromValue`.

Why: The method names reflect the key and value pair.

```zr
StatusCode:fromKey("Ok")
StatusCode:fromValue(200)
```

**Array as a generic struct with owned storage.** An array is a generic struct. Its element type is part of its type. Zerulean gives it dedicated syntax. Its storage has one owner and can be lent to work with the same elements.

```zr
xs: i32[] = [1, 2, 3]
```

**Equivalent array type syntax.** `T[]` and `Array<T>` name the same array type. The type brackets follow the element type. The form `[T]` was ruled out.

Why: These are the two familiar forms from TypeScript.

```zr
numbers: i32[] = [1, 2]
others: Array<i32> = [3]
```

**Access for modifying or growing an array.** The owner of an array or a function that borrows it exclusively with `&T[]` can read it, change elements, and grow the same array. A `T[]` parameter and a slice borrow a read-only view. Text follows the same distinction between owner, exclusive borrow, and view.

Why: Text should follow the access rules of its underlying array.

```zr
addItem(xs: &i32[]) { xs.push(4) }
```

**Querying array and text length with len().** The length of an array or text is obtained by calling `len()` with parentheses.

Why: The query should have the same syntax for both types.

```zr
n := xs.len()
m := word.len()
```

**Reserved capacity and length.** Length counts the elements that exist. Capacity counts the elements that fit in the reserved space. An empty array can have spare capacity. Only positions within the length can be read.

```zr
xs: i32[] = []
xs.reserve(5)
xs.push(7)
```

**Access to cap and reserve based on array or text ownership.** `cap()` queries capacity and `reserve()` reserves space when the array is owned or borrowed exclusively. A read view does not expose the owner's capacity. The same rule applies to text.

```zr
prepare(xs: &i32[]) { xs.reserve(32) }
```

**Capacity when clearing or shrinking an array.** Removing elements reduces the length, and the capacity stays available for future insertions. Clearing the array sets its length to zero. No specific method is defined for immediately returning spare memory.

**Insertion at the end, start, or a given position.** `push` adds one or more elements to the end of the same array. `pushStart` adds them at the start, and `pushAt` inserts them at the specified position. The names also apply if the variants are provided as extensions.

```zr
xs.push(1, 2)
xs.pushStart(0)
xs.pushAt(1, 7)
```

**Removal from the end, start, or a given position.** `pop` removes and returns the last element, `popStart` the first, and `popAt` the element at the specified position. Each operation modifies the array it is called on.

```zr
last := xs.pop()
first := xs.popStart()
third := xs.popAt(2)
```

**Arrays are mutable by default.** An array in a variable can be changed by adding, removing, or replacing elements. Text follows the same rules, so `s := "hello"` followed by `s.push("!")` works.

**Access outside an array.** Reading or removing an element at a nonexistent position stops with an error that `rescue` can handle. This operation never returns `nil` for an invalid position.

Why: `nil` can be a legitimate element, so it cannot also indicate a nonexistent position.

```zr
x := xs[5]
```

**pop and tryPop.** `pop()` returns the element of type `T` and stops with an error if the array is empty. `tryPop()` returns a `Result<T>` for use when the array could be empty. Swift, Kotlin, C#, and Java also use two methods.

Why: Zerulean already has `nil` and optionals, so it needs no Rust-style `Option`. A `Result` can be distinguished from an element whose value is `nil`.

```zr
x := xs.pop()
y, err := xs.tryPop()
```

**Fixed-size arrays.** `T[N]` follows Rust except that it requires an explicit copy. It has operations that leave the length unchanged, including indexed reads and writes, `len()`, `for`, `map`, `swap`, sorting, and searching. It has no `push`, `pop`, insertion, or removal. `xs.toArray()` converts it to `T[]`. `list as i32[4]` converts it back and returns an error if the length differs. It is stored inline and can be lent as a read view where `xs: i32[]` is requested. `xs.copyFrom(ys)` and `xs.swap(i, j)` move memory. With pointers, inside `unsafe`, the operations are `p.copyTo(q, n)` and `p.copyToNonOverlapping(q, n)`. A function can take the length as a parameter, as in `sum<N>(xs: i32[N])`.

```zr
xs: i32[4] = [1, 2, 3, 4]
```

**Changing elements during iteration.** `for x in xs` borrows the array for the duration of the loop, as in Rust. Mutating it inside the loop does not compile. Iterating by index, with `for i < xs.len() { … }`, allows changes to elements and iteration over an array that grows during the loop.

**HashMap.** `HashMap<K, V>` stores values by key and is imported from `zr:collections`. `set(k, v)` adds or replaces and returns nothing. `trySet(k, v)` adds only if the key is new. `get(k)` lends the value or gives an error. `getOrSet(k, v)` lends the value for changing and creates it if it was missing. `remove(k)` gives a `Result` with the value. `contains(k)` tells whether it is there. There are also `keys()`, `values()`, `len()`, and `clear()`. Brackets neither read nor write a map, because a map has to search for its key.

Why: Returning the previous value from `set` could mislead. A `nil` does not tell whether nothing was there or a `nil` was.

```zr
ages := HashMap<text, i32>:new()
ages.set("Ana", 31)
age, e := ages.get("Ana")
for (name, n) in ages { stdo.line("{name}: {n}") }
```

**HashSet.** `HashSet<T>` stores elements without repeats and is imported from `zr:collections`. It has `add`, `tryAdd`, `remove`, `contains`, `len`, and `clear`. The rest follows from what already exists: `a.filter((x) => b.contains(x))`.

**The essentials of an array.** An array itself has indexing, slices, `len`, `cap`, `reserve`, `push`, `pop`, their variants for the start and for a given position, and `swap`. Everything else is an extension that comes with the language and is used without an import. Text shares most of this. It leaves out the operations that could break a letter, which are writing by position and swapping. `popStart` and `popAt` are still pending.

```zr
xs.swap(0, 1)
```

**get gives the value or an error.** `get` gives a `Result`, on arrays, on maps, and on everything that can be iterated over: `x, e := xs.get(i)`. The element is borrowed, and `clone xs.get(i)` keeps it. An element whose value is `nil` is not confused with one that is missing.

```zr
age, e := ages.get("Ana")
```

**Sorting.** `sort()` sorts the array itself. `toSorted()` gives a new one and works on any `Iterable`. Both accept a comparison, `(a, b) => a.age < b.age`. Without it, they do not compile if the element has no order.

```zr
people.sort((a, b) => a.age < b.age)
ys := xs.toSorted()
```

**Joining and filling.** `Text:join(parts, ", ")` joins texts, and `Array:join(parts, [0])` joins arrays. `Array:fill(xs, v)` fills every position. They are functions of the type because they do not belong to one particular value.

## Interfaces, methods, and extensions

**Type-associated methods and instance calls.** `Type:m()` declares or calls a method associated with a type. It can be called without an instance and has no `this`. An instance method is called with a dot. Another file can add them too, as an extension.

```zr
job := Job:new({ name: "build" })
job.retry()
```

**Construction convention with new.** A method that constructs values is conventionally named `new` and called as `Type:new(...)`. It is declared like any other type-associated method and returns the value it constructs.

```zr
Point:new(x: i32, y: i32): Point => Point { x, y }
```

**Access markers on a method receiver.** A method signature specifies how it can access its instance. `Type.m()` borrows it for reading, `&Type.m()` borrows it exclusively for modification, and `*Type.m()` takes ownership. The call is `value.m()` in all three cases.

```zr
&Counter.advance() { this.n += 1 }
```

**Computed properties and query methods.** Queries such as an array's length or a text's views use methods with parentheses. A computed property would be an access such as `x.total` that ran code on read. No general support for computed properties is specified.

Why: Equivalent queries should use the same syntax.

```zr
n := xs.len()
```

**Interfaces with implicit or explicit conformance.** An `interface` describes the methods a type must offer. A type conforms implicitly if its required methods have the correct signatures and visibility. With `explicit interface`, the type must also declare its conformance.

Why: The interface designer can choose either form.

```zr
interface Named { name(): text }
explicit interface Closable { close() }
```

**Declaring explicit conformance in a struct definition.** The explicit interfaces a struct conforms to are listed after its name on the same line as the definition. Conformance for another type cannot be added from a different file.

```zr
explicit interface Tagged { }
struct Entry: Tagged { id: i32 }
```

**Minimum visibility of methods that satisfy an interface.** To satisfy an implicit interface, a type's own method must be at least as visible as the interface. A public interface (`pub`) requires a public method. An internal interface (`itn`) accepts `itn` or `pub`. A local interface (`loc`) also accepts `loc`. A private method (`prv`) never counts.

Why: Code that can use the interface must have access to the methods it promises.

**Memory markers on an interface.** Interface methods use the same memory markers as methods on a type. An unmarked method only reads, `&` modifies, and `*` takes ownership of the object. The conforming type uses the same marker even if its implementation makes no change.

```zr
interface Counter {
  hour(): i32
  &advance()
}
```

**Declaring extension methods outside a type's file.** A method can be added to a type from another file with `Type.method()`, the same form as a type's own method. If the type is defined in that file, the method belongs to it. If it is defined in another file, the method is an extension.

**Importing extensions with extend.** `extend` brings extensions into a file. Once an extension is available, it can be called as a method on the value.

Why: The syntax makes it clear when extensions are being added.

```zr
extend { actives } from "./users.ext"
activeUsers := users.actives()
```

**Extension name conflicts and aliases.** The compiler flags a conflict if two available extensions offer the same name for the same type. If one has the name of a method on the type itself, the type's own method wins. An extension can be imported under another name with `as` and called by that name.

```zr
extend { describe as summarize } from "./summary.ext"
job.summarize()
```

**Extensions on interfaces.** An extension can be declared on an interface, including a prelude interface. Once brought into a file, it is available on any type that already conforms to the interface.

```zr
Named.greet(): text => "Hello {this.name()}"
```

**Extensions on primitive types.** Extensions can be defined on primitive types such as `i32`.

```zr
i32.isZero(): bool => this == 0
```

**Extensions on array types.** An extension for an array of a specific type writes the type before the dot, as in `User[]`. An extension for arrays of any element type declares `T` before the array, as in `<T>T[]`.

```zr
<T>T[].isEmpty(): bool => this.len() == 0
```

**Modifying the receiver from an extension.** An extension can modify the instance it is called on, even if it is a primitive. Its signature requests the access it needs, just as a type's own method does. `&` requests an exclusive borrow, and changes are visible in the original value. This supersedes the earlier rule that a primitive receiver's original value could never change.

Why: Extensions can provide operations that modify an array without adding them to the type itself.

```zr
&i32[].addZero() { this.push(0) }
```

**Constraints on generic parameters.** A type parameter can carry a constraint such as `T: Ordered`. Code that uses the generic must choose a type that satisfies the `Ordered` contract.

**Bracketed names for protocol methods such as dispose.** The names of methods Zerulean calls by language convention are in brackets. `.[iterator]` provides access to iteration, `.[dispose]` cleans up a value, and `.[text]` specifies its text representation.

```zr
Account.[text](): text => "{this.id}"
```

**Callable values through the call protocol.** If a struct defines `[call]`, an instance can be called with parentheses like a function. That call runs the instance's `[call]` method.

```zr
Counter.[call](): i32 => this.n
n := counter()
```

**Operators that can be overloaded.** A type can define arithmetic (`+`, `-`, `*`, `/`, `%`), unary `-`, `!`, and `~`, equality, ordering, access by one or more indices, and bitwise operations (`&`, `|`, `^`, `<<`, `>>`). Logical `&&` and `||`, assignment `=`, the dot, and conditional `? :` cannot be overloaded.

```zr
v := matrix[2, 3]
```

**Operators derived from equality and ordering protocols.** Comparison methods use the operator symbol in brackets as their name. Defining `[==]` also provides `!=`. Defining `[<]` provides `>`, `<=`, and `>=`.

```zr
Amount.[==](other: Amount): bool => this.cents == other.cents
```

**Compound assignments derived from the operator.** If a type defines an operation such as `[+]`, compound assignment `+=` uses it. The same rule applies to other compound assignments when the type supports the corresponding operator.

```zr
balance += income
```

**How for obtains an iterator automatically.** When iterating over a value, `for` automatically calls `.[iterator]()` to get the object that supplies elements one at a time. The loop only needs the value to iterate over.

Why: Iteration follows a familiar convention from other languages.

```zr
for n in numbers { consume(n) }
```

**Iterable and Iterator contracts and the next signature.** Zerulean has a common interface for iterating over values. An iterable value provides an iterator, which keeps track of its position. It advances with `&next(): (T, bool)`, where the `bool` says whether it has finished.

**Type name for a sequence produced with yield.** A sequence that produces elements with `yield` has type `Yield<T>`. `T` is the type of each element.

Why: `Generator` is long, and `Seq` reads as an abbreviation.

**Lazy production with yield in a named function.** A named function can return `Yield<T>` and produce elements with `yield`. Calling it creates the sequence. The body starts when the first element is requested and resumes after each `yield` when the next element is requested.

Why: The function can be written directly without wrapping every generator in a constructor.

```zr
twoItems(): Yield<i32> {
  yield 1
  yield 2
}
```

**Constructing anonymous generators.** To create a sequence without declaring a named function, `Yield<T>:new()` can take an anonymous function that produces elements with `yield`.

```zr
nums := Yield<i32>:new(() => { yield 1 })
```

**Custom macro syntax and invocation with an exclamation mark.** A macro can accept custom syntax in a block and transform it into code at compile time. A macro invocation consists of its name, an exclamation mark, and the block.

Why: This makes it possible to rebuild parts of naoki in Zerulean while keeping the language independent of the web.

```zr
pageView := html! { <div /> }
```

**Extensions in any file.** The `.ext.zr` suffix is only an organizational convention. As in C#, a file can contain both definitions and extensions, including an extension local to the file that uses it.

**When [dispose] runs.** `[dispose]` runs in two ways, as in Rust (`Drop` and `drop(x)`). It runs automatically when the value has permanently lost its owner and all references. Automatic cleanup cannot wait because it may run invisibly at any `}`. It can also be called explicitly with `x.dispose()` or `defer x.dispose()`. The explicit call takes ownership of the value and can wait. The value cannot be used again or cleaned up twice.

Why: Automatic cleanup prevents omissions. An explicit call gives control over the exact time, which is needed to close a connection or perform atomic handling. Go and C# rely on explicit cleanup (`Close()` and `Dispose()` with `using`). A resource left open may stay open until garbage collection. Zerulean has no garbage collector.

**next returns a tuple.** An iterator's `next` delivers each element as a `(T, bool)` pair, the value and `done`, like JavaScript's `{ value, done }`. For example, `x, done := it.next()`. The `bool` marks the end, so a `nil` element can be distinguished from the end.

```zr
x, done := it.next()
```

**Constrained extensions.** An extension can constrain a generic parameter of the type. It exists only when the constraint holds, as in `Atomic<T: Integer>.add(n: T): T`. The constraint has the same syntax as in functions, as in `T: Ordered`. When the colon is followed by a `type` listing types, the constraint means that `T` is one of those types.

**Custom clone behavior.** A type can define `[clone]` to specify what `clone` returns. Otherwise, the compiler copies each field, as long as all of them can be cloned. The protocol also applies when the value is part of another value being cloned.

```zr
struct Session { id: i32, visits: i32 }

Session.[clone](): Session => Session { id: this.id, visits: 0 }
```

**A type's own method shadows the extension.** If a type has a method with the name of an extension, the type's own method wins. This also holds in a function that asks for an `Iterable`, if the signature is the same. The editor shows which extension is shadowed.

```zr
Bag.contains(x: i32): bool => find(x)
```

**Extensions of Iterable and of the type.** An extension of `Iterable<T>` works on everything that can be iterated over. A file can also add associated functions to a type it does not own, and they are brought in by their full name.

```zr
Iterable<T>.count(): i32 { … }
extend { count, Color:gray } from "./utils.ext"
```

## Modules and visibility

**One module per file.** Each Zerulean file is a module. A visible declaration from another file can be used by importing it from that module.

```zr
import { sum } from "./numbers"
```

**Name imports, aliases, and module namespaces.** `import` brings a name in from another module, as in JavaScript. `as` gives it an alias to avoid conflicts. JavaScript provides a precedent for importing a whole module under one name with `import * as`. That form has no specified support yet.

```zr
import { sum as sumIntegers } from "./numbers"
```

**Names of the four visibility markers.** The four visibility markers are `prv`, `loc`, `itn`, and `pub`, from narrowest to widest. The third is spelled `itn`. Four-letter variants remain an idea.

**Visibility boundaries for methods and declarations.** Methods use the same visibility levels as other declarations. A method must be at least as visible as an implicit interface to count toward conformance. With an explicit one, the type has already declared that it conforms, and the method only has to be other than `prv`. A `prv` method never counts.

Why: A public interface must be satisfied by operations that are accessible from outside.

**The main entry point and top-level declarations in v0.** In v0, a file contains declarations at its top level. Program execution starts at `main()`, as in Go. Calls to run at startup go inside a function.

```zr
main() {
  initialize()
}
```

**Declaring Zerulean dependencies and Rust crates.** `zerulean.comp` declares the Zerulean packages and Rust packages, known as crates, that the project depends on. The compiler prepares the information for Cargo, Rust's package manager.

**Using crate identifiers as written.** An import from a Rust package uses the original function or type name, including the position of each underscore, and can give it an alias. The compiler keeps the original spelling.

```zr
pool.connect_with(options)
```

**Field visibility.** Struct fields use the same visibility markers as other declarations. `prv` is visible only to methods on the struct, and `loc` is visible within the file. Higher levels extend visibility in the usual order. An unmarked field is `loc`.

**Relative paths.** An import path is relative to the file doing the import. Everything outside a library is imported with relative paths.

**The Rust bridge.** v0 provides a Rust adapter. `import { Router } from "rust:axum"` imports it like any other module. Since Zerulean compiles to Rust, the compiler reads the crate's published description and writes ordinary Rust calls without going through an ABI. LLVM will probably use an ABI, though the goal for compiled languages is a direct bridge.

Why: An ABI would push everything through C types and lose Rust generics, traits, and futures. Generating Rust directly preserves them, and the call itself costs nothing extra. What gets converted, such as a returned `&str`, is copied.

**The Rust adapter.** Rust library support is one of Zerulean's adapters. A separate component reads what the library exposes and builds the bridge for both sides. For asynchronous code, it also builds the wrapper. [The Rust adapter](rust-adapter.md) explains how to use it.

**Importing from a Rust crate.** The Rust adapter imports crate items with the `rust:` prefix and uses `/` for the module path, as in `import { get } from "rust:axum/routing"`. The prefix distinguishes the name from a Zerulean module and leaves room for other adapters.

**Rust errors.** The adapter converts a Rust error into a Zerulean `Error`, for example on a parse error. It does not store the original inside the result.

**C libraries.** C libraries are imported with the `c:` prefix, like `rust:` for Rust libraries. The compiler reads the signatures from the header. Calling them requires `unsafe` at the `unstructured` level. If there is no header, an interface supplies the signatures and `Extern:new<Interface>("library")` returns a value with those functions. `extern` is no longer a keyword.

```zr
import { sqlite3_libversion_number } from "c:sqlite3"
```

## Concurrency

**Lightweight tasks, dedicated threads, and their launchers.** `async` launches a lightweight task that shares the available threads. `thread` launches a task on a dedicated operating system thread.

Why: `async` avoids the informal tone of `fire`.

```zr
t := thread compute(data)
```

**What a task is and how Async represents it.** A task is the work a block runs on its own. Launching it yields an `Async<T>` value that can be used to wait for the work and inspect what it returned. The term “task” can also refer to that value when its meaning is clear.

Why: The definition should stay precise even when explained with an analogy.

```zr
t := async findUser(id)
```

**The Async type wraps results from all three launchers.** `async`, `fiber`, and `thread` return an `Async<T>`. `T` is the type returned by the block. A dedicated thread changes where the work runs and preserves the type received by the launcher.

```zr
t := thread compute(data)
```

**Functions can wait without an async marker.** A function can wait without marking its declaration or the declarations of its callers. The caller decides whether to run a block as a task.

Why: A mandatory marker for waiting would spread through the call chain.

```zr
fetchValue() {
  t := async loadValue()
  t.wait()
}
```

**Exposing Async in a library signature.** A library can declare that a function returns `Async<T>`. The return type tells the caller it receives a task and can decide when to wait for it.

Why: An operation can keep doing the same work even if the way to obtain its result changes.

```zr
pub findUser(id: i64): Async<User> { return async loadUser(id) }
```

**Applying async, fiber, and thread directly to calls or blocks.** `async`, `fiber`, and `thread` can take an inline block, a function body through a direct call, or a control-flow block such as `if`, `for`, or `match`. Launching a function means writing the call directly after the keyword.

Why: The function already has a block. Braces around a lone call add an unnecessary block.

```zr
async process(data)
```

**Target of return in a task body.** A `return` in an `async`, `fiber`, or `thread` body ends the task and sets its result. The function that launched the task continues its own execution. With a direct call, the body and `return` are those of the called function.

```zr
t := async { return 42 }
```

**Moving values and references captured by tasks.** A task takes ownership of the outside values it uses. If a value is a shared reference, the task takes that reference to the same object. To keep access outside the task, another reference can be created with `ref` before launch.

Why: At launch time, the point when the task will finish and might return access is unknown.

```zr
other := ref shared
async process(other)
```

**Using data after a task takes it.** A task takes ownership of what it uses. The data becomes unavailable outside the task, and using it afterward does not compile. `async process(data)` is a block even without visible braces, just like `async { return process(data) }`. To keep using the data outside the task, it can be copied with `clone` or shared with `ref` before launch. Anything that copies automatically, like a number, copies as usual.

**A function exits without waiting for its tasks.** If a function finishes while a task it launched is still running, the function exits and the task continues independently.

**Starting work represented by Async.** Running `async`, `fiber`, or `thread` launches the work even if the `Async` is discarded. Calling `.wait()` later waits for that same work. The exact point when the task gets a thread to make progress may vary.

```zr
async saveAuditLog()
```

**Receiving tuples as task results.** A task can return a tuple, a group of values organized by position. The whole tuple is the task's result and can be destructured when read.

Why: Zerulean should preserve values returned by Rust without requiring another pair of parentheses to also receive a task failure.

```zr
t := async split(s)
(n, rest), err := t.wait()
```

**Rescue attached to a block to isolate a task failure.** `rescue(e)` can be attached to a task block to handle a failure there even if the `Async` is discarded. The block can also use `defer` to schedule cleanup on exit.

Why: A failed request should be able to handle its own failure while the server continues processing others.

```zr
async {
  handleRequest(request)
  recordValue(request)
} rescue(e) { logFailure(e) }
```

**Compile-time warning for an orphaned task without rescue.** If the compiler sees a task launched without waiting for it or handling its failure, whether or not it is stored, it emits a warning. The program still compiles.

```zr
async saveAuditLog()
```

**A task that fails without a handler.** If a task is launched without `rescue` and no code will wait for it, the compiler emits a warning. A failure in that task leaves the program running. The warning will be configurable in the compiler.

**Combinators for waiting on multiple tasks.** The four `Async` methods follow JavaScript promises. `all` collects all results if every task succeeds and fails as soon as one fails. `allSettled` waits for every task and collects each outcome. `any` returns the first success and fails if every task fails. `race` takes the first outcome, whether success or failure. All four wait for work that has already been launched.

```zr
group := Async:all([a, b])
values, err := group.wait()
```

**Concurrency in v0.** v0 includes launching tasks with `async`, `fiber`, and `thread`, waiting for them, and sharing data between them with `ref` and `lock`. Message queues and topics are deferred. A library can implement them sooner with `ref`.

**Tasks still running when main ends.** When `main` ends, the program exits and cuts off anything still running, as in Go, C#, and Rust. A task that matters must be waited for explicitly. A server stays alive because its last call does not return.

```zr
t := async saveAuditLog()
defer { _ := t.wait() }
```

**A task cannot be cloned.** Execution is a flow. A flow can be referred to but cannot be copied. `Async<T>` is the facade for that flow, and `clone` on a task does not compile. To let multiple callers wait for the same result, `iref` makes the task shared.

Why: A copy of an `async` would only copy the facade's data. The underlying execution cannot be copied.

```zr
s := iref t
```

**Tasks have no dispose.** A task has no `dispose`. It owns what it uses, so its values are cleaned up when it finishes, as in a function. Dropping the `Async` leaves it running. Stopping it deliberately requires cancellation with a `CancelToken`.

Why: If losing its owner stopped a task, every `async { }` that was never stored in a variable would end as soon as it started. C# gives `Task` a `Dispose()` method, but it does not cancel the task and Microsoft says calling it is unnecessary.

**Cleanup for tasks that are cut off.** Tasks cut off at the end of `main` skip both `defer` and `dispose`. Open resources close because the program ends. A task that matters must be waited for.

Why: Go, C#, and Rust threads behave this way and are the reference for how `main` ends. Running cleanup for tasks that are cut off would require waiting for them, which would keep the program running.

**Shared tasks, like Promise.** `iref t` makes a task shared. It takes ownership of the task and returns an `IRef<Async<T>>`, a frozen box around the task that no one can take for writing. `clone` gives another handle. Code waits without a `lock` through the view, `s.v.wait()`. This form of waiting does not consume the task. Every `wait()` gives all callers an `iref` to the same result, without copies or a lock. If the task fails, all callers receive the same `Error`. This is like Rust's `Shared`.

```zr
s := iref t
s2 := clone s
x, err := s.v.wait()
```

**The wait timeout.** In `t.wait({ timeout: Time:asSeconds(5) })`, if the deadline expires, the value is `nil`, the error reports that time ran out, and the task keeps running. A wait that times out leaves the result available for another wait.

**Locking through gates.** The contents of a `ref` can only be accessed with its lock held through a gate. `read` grants read access and `write` grants write access. Gates are passed to `lock`, and the value inside the block is in the gate's `.v`. Multiple readers can enter together, and a writer is exclusive. The lock has a fixed size. `:{v: c}` optionally destructures in place, and `as {}` extracts names from a block header. `lock` also accepts standalone addresses (`@x`) and any `Lockeable`. Locking multiple targets is all or nothing. A read permit cannot be upgraded to write.

```zr
err := lock r.write {
  r.write.v.a -= 10
  r.write.v.b += 10
}
```

**Waiting for a condition with entry.** The wait goes in the `entry` option of `lock`. `Async:until(condition, { timeout })` acquires the targets and tests the condition. If it is false, it releases them, sleeps, and retries when someone releases a write permit on them. When it is true, the body runs without releasing them. `"immediate"` never waits, and `"default"` waits as usual. If the `timeout` expires, the body does not run and the error arrives in the `err` from `lock`.

**The token.** A `token` lets an inner `lock` in the same task enter without waiting for what the outer `lock` already holds. It comes from the header with `as {token}` or from the `ActiveLock`. The inner lock takes it as `{ token: t }`. When it ends, it releases only what it does not share with the outer lock. The `token` stays in its scope. With the keyword it lives in the block, and with lock keys it lives until `release`. Using it afterward is an error.

**No suspension while holding a permit.** Waiting and `yield` do not compile inside a `lock` or between `keys.lock()` and `release()` in the same function. This follows C# and Kotlin.

**Passing a token during iteration.** The programmer decides whether to pass the `token` to a function. It only fails to compile while that same value is already borrowed in an outer scope, for example by a `for` or a view. As in Rust, each function declares what it does with the value, and the compiler detects the conflict.

**Poisoned locks allow entry by default.** If a failure interrupts a writing `lock` body, its addresses receive poison marks. By default, the next `lock` still enters, as in Java, C#, and Go. The poison marks remain. Code that requests `{ poisoned: "error" }` sees the marks, skips the body, and receives an error.

**Poison marks belong to addresses.** Each address carries its own poison mark, which is cleared when the address is freed. The mark is not stored in a `ref` box because `lock` also accepts standalone addresses. In a `ref`, the protected address is that of its box, shared by both gates and their clones.

**Lock keys.** `Lock:keys(…)` assembles lock keys from gates and addresses, separated by commas or wrapped in a tuple, without acquiring them. `anyPoisoned()` reports whether any address is marked. `clearPoison()` clears all the marks without a permit or `token`. Both are unmarked methods on its `LockKey`. The lock keys implement `[lock]`, so they can be passed to `lock`. A value can be destructured when creating them, as in `Lock:keys(r.write:{v})`.

```zr
keys := Lock:keys(@a, @b)
if keys.anyPoisoned() { … }
keys.clearPoison()
```

**Manual permits without ulock.** There is no `ulock`. The manual form is `Lock:keys(…).lock(options)`, which returns a `Result<ActiveLock>` with the `token` and the `key`. `&ActiveLock.release()` releases it. It can be called repeatedly, and only the first call has an effect. If a failure skips `release`, that is a bug in the calling code. The manual form does not poison automatically. The block's `as` provides the same `ActiveLock`, but its `release` has no effect.

**RefLock and Lock.** `RefLock<T>` is a handle's gate. It is a struct that conforms to `MustLock` and has `.v` as a field. `Lock` is the lock key struct, and `Lock:keys` is a type-associated function. `Lockeable` is the base interface. `MustLock` is explicit and tells the compiler that the fields can only be accessed while the permit is held.

**The [lock] method of a custom type.** A custom type conforms to `Lockeable` with a `[lock]` method that returns the same thing as `keys.lock()`, a `Result<ActiveLock>`. The `lock` keyword applies poison marks to whatever the `[lock]` method locked internally. The type's author chooses what to lock. For this reason, `Lock:keys` does not take such a type. `lock` is used to check whether it is poisoned.

**Sleeping.** `Thread:sleep(t)` sleeps the whole thread and is suited to a `thread`. An `async` task uses `Async:sleep(t).wait()`, which releases the thread while it waits.

**wait with a zero deadline.** A zero-deadline `wait` delivers the result if the task has already finished. The task keeps the value until its `Async` is discarded or someone consumes it.

**Atomics.** An atomic is a value that changes indivisibly, without acquiring a lock. `Atomic<T>` supports `bool`, integers from 8 to 64 bits, `usize`, `isize`, and `@T`. It requires no `unsafe`. It provides `get`, `set`, `change((fromValue, toValue))`, `waitWhileEq(v)`, `wake()`, and `wakeAll()`. `add` is for integers only, and `and` and `or` are for `bool`. Memory ordering goes in the options and defaults to the safest order. Atomics can be shared across tasks in an `iref` or through a `@` inside `unsafe`. There is no method that changes the value through a callback. Retries are written explicitly with `change`. Fixing a struct's layout requires no `unsafe`.

```zr
ready.v.waitWhileEq(false)
```

**Crossing task boundaries is the developer's responsibility.** Values move into a task, including values that contain a `@`. They cross like any other value without a declaration. If a type built with `unsafe` cannot safely be used by two tasks, that is the responsibility of whoever wrote that `unsafe`. This removes the earlier rule that values containing a `@` required an explicit declaration to cross, like Rust's `unsafe impl Send`.

**fiber is a task that stays on one thread.** Three keywords launch tasks, and all three return an `Async<T>`. `async` shares the available threads and can move between them when waiting, as in Go. `fiber` stays on the thread that launched it and takes turns there with other tasks, like JavaScript tasks. `thread` has a whole operating system thread to itself.

```zr
fiber { stdo.line("still on this thread") }
```

**The marker is #[sglthrd].** `#[sglthrd]` marks values usable on one thread only and replaces `#[local]`. A marked value or a value containing it can enter a `fiber`. It is prohibited from entering an `async` or `thread`. An `async` cannot keep such a value across a wait because it might resume on another thread. A `fiber` can be launched from an `async` and stays on the thread where it started.

```zr
#[sglthrd]
struct Counter { n: i32 }
```

**Cancellation is a notification.** A task is cancelled with a `CancelToken` from `zr:sync`, passed explicitly to the code that needs to see it. Cancellation signals the request. The work stops only where the token is supplied. Work that does not receive it runs to completion. `defer` actions run as usual.

```zr
save(c: CancelToken) {
  t := async upload()
  err := t.wait({ cancel: c })
  if err != nil { return }
}
```

**The CancelToken.** `CancelToken:new()` creates a token. `cancel()` signals it, and `cancelled()` checks it. The token is shared. Each `clone` produces a handle to the same token. `child()` makes a child token. Cancelling the parent cancels the child, while cancelling the child leaves the parent active. Dropping a handle leaves the token active. `defer c.cancel()` signals it on scope exit, as in Go.

```zr
c := CancelToken:new()
defer c.cancel()
childToken := c.child()
```

**The cancel option for a wait.** `wait` and `Async:until` accept `{ cancel: c }`, alone or with `timeout`. On cancellation, the wait ends immediately with an error. The task being waited for keeps running, and its result can be waited for again.

**The leftover and the total.** `seconds()` gives what is left over from the minutes, and `totalSeconds()` gives all the seconds. The same goes for every unit, in `Time`, `DateTime`, and `Instant`. They are integers, rounded down. The smallest units are named `nanos`, `micros`, and `millis`. `add` adds a `Time`. With a negative one, it subtracts, and it takes no options.

```zr
t := Time:asMillis(90500)
t.seconds()        // 30
t.totalSeconds()   // 90
```

**The months of a duration.** A `Time` year is 365.2425 days, and a month is one twelfth of that. Because a duration does not know which month it started in, `days()`, `months()`, `years()`, `yearDays()`, `Time:asMonths`, and `Time:asYears` are brought in separately, from `zr:time/inaccurate`.

```zr
extend { days, months, Time:asMonths } from "zr:time/inaccurate"
```

**Dates.** A `DateTime` gives `years()`, `months()`, `days()`, `yearDays()`, and `weekday()` according to the calendar. It is created with `DateTime:from({ year, month, day })`, `DateTime:parse(text)`, or `DateTime:fromMillis(n)`. If the date does not exist, it gives an error.

```zr
d, e := DateTime:from({ year: 2026, month: 12, day: 28 })
```

**Adding months to a date.** `addMonths` and `addYears` land on the last day if the expected one does not exist, or carry over the missing days with `{ overflow: "carry" }`. `DateWalker` walks through several months without losing the original day.

```zr
d.addMonths(1, { overflow: "carry" })
```

## What is available without imports

**A Zerulean standard library.** Zerulean will have a standard library. Planned uses include HTTP, JSON, time, processes, and files. Which modules will be ready for v0 remains open.

**If there is a keyword, its type is imported.** The words `ref`, `iref`, `vref`, and `lock` need no import. Their types do: `Ref`, `IRef`, `VRef`, `RefLock`, `Lock`, `LockKey`, `LockToken`, `ActiveLock`, `LockOptions`, `Lockeable`, and `MustLock` come from `zr:sync`, next to `Atomic` and `CancelToken`. They are needed only where the type is written, such as in a signature.

Why: A lock has no reason to be closer at hand than time, which is imported too.

```zr
import { Ref } from "zr:sync"

add(total: Ref<i32>, n: i32) {
  _ := lock total.write:{v} { v += n }
}
```

**The process.** `stdp` is available without an import, like `stdi`, `stdo`, and `stde`. `stdp.args()` gives the arguments without the program name, `stdp.env(name)` gives an environment variable or `nil`, and `stdp.exit(n)` ends the program right there without running the `defer` actions. The normal way out is the `return` of `main`, which can return an `i32`.

```zr
main(): i32 {
  if stdp.args().len() == 0 { return 1 }
  return 0
}
```

**No global language object.** There is no `zr` object holding the operations. It would be another way to write the same thing (`zr.stdo` for `stdo`) and would add nothing. What is global is a short list, and the rest is imported. A local declaration cannot shadow a prelude name.

Why: The source of each name should be easy to find.

**What belongs in the prelude.** The prelude includes names required by the syntax and by basic input and output. These names are available directly. Everything else is imported from the module that provides it.

```zr
stdo.line("hello")
```

**Types and operations available in the prelude without an import.** These are the basic numeric, Boolean, and text types, `void`, `error` and `Error`, `Result`, `Async`, `Thread`, `Yield`, `Array`, `Iterator`, `Iterable`, `Box`, `Text`, `UTF`, the generic constraints (`Ordered`, `Equatable`, `Hashable`, `Textable`, `Integer`), and `stdi`, `stdo`, `stde`, and `stdp`.

```zr
message: text = "hello"
```

**Names and direct access for standard streams.** `stdi` is standard input, `stdo` is standard output, and `stde` is standard error. These three streams are available to the program without an import.

```zr
stdo.line("ready")
```

**Collection operations as extensions to Iterable.** Operations such as `get`, `map`, `filter`, `contains`, `indexOf`, and `toSorted` are library extensions on `Iterable<T>`, the interface for iterating over values of type `T`. This makes them available to more collections and keeps only the operations the array needs on the type itself.

Why: The same interface can fill out or optimize other collections without expanding the array core.

**Reading a line with stdi.** `stdi.line()` returns `text?`. An empty line gives `""`, end of input gives `nil`, and `rescue` handles a read failure, as with C#'s `ReadLine()`.

## The compiler

**Rust as the v0 compilation target.** The v0 compiler translates Zerulean code to Rust. C was also considered as a target for this version.

Why: Rust provides memory management without garbage collection.

**Warning for a redundant block around a call.** When an assignment uses a block whose only action is to return a call's value, the compiler warns that the call can be assigned directly. It makes this suggestion when removing the braces preserves the result and behavior.

Why: The block adds syntax without doing any work.

```zr
x := heavy()
```

**Configuration file name and format.** The compiler reads dependencies and options from a YAML file named `zerulean.comp`. The name has no additional extension such as `.yaml`.

**Compiler adaptations that preserve Zerulean rules when calling Rust.** When a library uses types or calling conventions that differ from Zerulean's, the compiler adapts them to preserve the way code is written in Zerulean. Imports from Rust keep the function's original name.

Why: Zerulean should keep its conveniences when Rust expresses the same operation differently.

**External code enters through adapters.** Code from another language comes through adapters. These are small, transparent wrappers wherever needed, such as for a Rust struct or its errors. The same approach must work for C or JavaScript as well as Rust.

Why: Zerulean should be able to talk to other languages and remain independent of Rust when it compiles with LLVM.

**Low-level operations on Rust.** Unsafe primitives live in a separate, small, audited runtime. The generated program keeps `#![forbid(unsafe_code)]`.

## Features Zerulean leaves out

This section records designs that were ruled out so they stay out of the language.

**Using a block that never returns as a value.** A block that delivers a value on none of its paths is an error when used as a value. For example, declaring a local variable within the braces supplies no result for the outer assignment.

**Handling nil in a for with an arrow.** A `for` with an arrow does not automatically skip a `nil` result and try the next iteration. If the arrow expression yields `nil`, the outer block receives `nil`. A search across several rows can chain loops and put the arrow only at the match.

Why: The arrow marks a return even when the returned value is `nil`.

```zr
found := (for row in rows for n in row if n == x => true) ?? false
```

**Using break in a match that produces a value.** A `match` that produces a value disallows a `break` aimed at that `match`. The branch delivers its value with `=>` or `return`.

**Jumps from defer to an outer loop.** Inside `defer`, `break` or `continue` targeting an outer `for` is a compile-time error. This also applies to a labeled target.

**Failure behavior is independent of the names receiving the result.** An operation communicates a failure the same way regardless of how many names appear on the left of the assignment. Adding a name for the error does not turn a raised failure into a returned one, and leaving it out does not turn a returned error into a raised failure.

Why: How the result is collected should leave the call's behavior intact.

**Question mark shortcut in comparisons.** `value?` cannot combine an absence test with a comparison. The code must give both conditions and specify how they combine.

Why: The shorthand obscured which values the condition should accept.

```zr
if n == nil || n < 1 { notify() }
```

**Task failures and ordinary function errors are separate.** Zerulean keeps task failures separate from the ordinary errors returned by the function it runs. If the function returns a value and an error, both are part of the task's result. `wait()` checks whether the task produced that result.

Why: The function's error should be handled the same way as in a direct call.

**Communication through types and calls.** Zerulean rules out send and receive operators and a special selection block like those for Go channels. Tasks will communicate using types such as `Queue` and `Topic` and ordinary calls on their values. Those types don't exist yet. The examples in this part show the planned form.

Why: A single kind of communication does not justify distinct syntax.

```zr
queue := Queue<Job>:new()
```

**Messaging objects are separate from tasks.** A queue or topic is a separate value used by the tasks that need to exchange messages. The value returned at launch still represents the result of the work.

```zr
events := Topic<Event>:new()
```

**Storing argument groups in fields or arrays.** An argument group cannot be stored as a struct field or array element. A struct can keep that data together, and its shape can be declared within the field itself.

Why: Stored data gets an identifiable type this way.

**Positional tuples and named argument groups.** Zerulean tuples are positional. Argument groups collect arguments or results by name.

Why: Argument groups already cover the use case proposed for named tuples.

**Interface conformance through extension methods.** An extension cannot make a type conform to an interface. Only methods from the type's definition count. Importing an extension into a file leaves the contract unchanged.

Why: An extension makes calls on the type easier to write. Its methods are outside the set that the type declares it offers.

**Raw text.** Raw text, which would leave `\` and `{ }` uninterpreted, is unavailable. Paths and regular expressions use escapes.

**Declarations without values.** A variable declaration always includes its value. `n: i32` without a value does not compile because Zerulean has no default value to assign to it.

**Redeclaration in the same scope.** Declaring an ordinary name twice in the same block is an error. `=` changes the value. Names beginning with `_` have specific permission to be reinitialized.

Why: This prevents accidental redeclarations.

**Shadowing outer and imported names.** A block cannot declare a variable that shadows a variable or parameter visible from outside the block. It also cannot shadow a name imported into the file.

Why: A compile-time diagnostic saves time spent finding what was shadowed.

**Memory model without a garbage collector.** Zerulean has no garbage collector that traverses objects to find what it can free. Memory is managed through ownership, borrowing, and reference counting for shared data.

Why: Control over memory without a garbage collector was a reason for using Rust as a reference.

**Reusing an exclusive borrow across arguments.** A call cannot exclusively borrow a value for one argument and borrow it again for another, even if the second argument only reads it. Both borrows would last throughout the same call.

**Types that start out shared.** v0 has no declaration that makes your own type start out shared. You share it with `ref` when you use it. Writing it as `ref struct`, for the library only, was considered and hasn't been built.

**Passing code as an argument and blocks after a call.** A call can take a function as an argument and run it later. A standalone block in braces cannot serve as an argument. To pass code, the function goes in the argument list. A trailing block after the call has no specified syntax.

```zr
applyTo((n: i32) => n * 2, 3)
```

**Exporting declarations through visibility.** Zerulean has no separate `export` keyword. A declaration's visibility determines where it can be imported.

```zr
pub sum(a: i32, b: i32): i32 => a + b
```

**Zerulean's identity and TypeScript inspiration.** TypeScript remains a major inspiration, and Zerulean has its own identity.

**Name of the performance goal.** Zerulean rules out “performance killer” as the name of its performance goal.

Why: The phrase suggests that Zerulean harms performance.

**Runtime reflection.** Zerulean does without runtime reflection, the ability to discover a type's fields while the program is running. The proposal to allow dynamic code in a limited scope leaves this rule in place.

Why: Rust provides a precedent for working without this capability.

**Task runtime.** Tasks run today on Zerulean's own engine, included in the program. If the project imports Rust crates, Tokio is used, because some of them need it. In `zerulean.comp`, `runtime.use` picks one by hand: `std` is Zerulean's own. Which engine to continue with later remains open.

**Waiting for or cancelling every task on scope exit.** There is no method that, on leaving a scope, waits for or cancels everything launched there. It could reach tasks it should not. Each task is waited for with `wait()` and cancelled with its `CancelToken`.

**Self.** `Self` is unavailable in interfaces. A method writes its concrete type or the interface itself.

Why: A method can support chaining by returning its own type, as in `Query.where(...): Query`.

## After v0

These are decisions and proposals outside the requirements for completing v0.

- **Work distribution with Queue and broadcasting with Topic.** A `Queue` distributes work. Only one reader of the queue takes each delivered message. A `Topic` broadcasts a publication to its subscribers. The number of recipients per message is what distinguishes them.
- **Numeric or unlimited channel capacity.** In a queue or topic, `size` specifies how many messages fit. It accepts a 32-bit unsigned integer or the text value `"unbounded"`, which allows unlimited growth. The union of the two cases avoids reserving a negative number for infinity.
- **Default capacity and the meaning of zero.** When `size` is omitted, capacity is zero. At zero capacity, delivery is live only and the channel stores no messages for later delivery.
- **Live publication without a reader ready.** The channel library still needs to distinguish two cases of live delivery. For a queue, lossless delivery requires the send to wait for a reader. For a topic, it remains open whether to wait for a subscriber who is not ready and what happens when there are no subscribers. A size of zero determines only how much is stored.
- **Message retention when a channel is full.** When a bounded channel fills, `preserve: "oldest"` keeps pending messages and discards the incoming one. With `preserve: "newest"`, the new message enters and the oldest leaves. With `preserve` omitted, all messages are kept and the publisher waits for space. This expresses lossless delivery without a separate `"all"` option.
- **Keeping only the latest message.** With one slot and `preserve: "newest"`, each new message replaces the pending one. A read returns the most recent message still stored. This setting specifies retention and makes no guarantee of replay to later subscribers.
- **Read order with consume in Queue and Topic.** The `consume` option sets the order for reading pending messages. `"first"` yields the oldest first, and `"last"` yields the newest first. When the option is omitted, the oldest goes first by the usual queue convention, as in Go. Which pending messages the order applies to for each topic subscriber remains open.
- **Topic storage and slow subscribers.** The `Topic` design needs to specify whether `size` limits pending messages for the whole topic or for each subscriber. This determines whether a slow reader holds back the others or can lose messages independently. Once that is decided, the library can choose how to store the messages.
- **Separating read and publish endpoints.** The channel interface still needs to decide whether one value supports reading and publishing or whether a read-only or publish-only endpoint can be given to another task. Keeping the channel separate from the task determines where messages live. Permission to send them remains a separate question.
- **Operations for publishing, reading, and subscribing.** The design aims for a uniform way to read one message or iterate over several. The channel review will cover names and operations for publishing, taking a message, viewing it, and subscribing. `post` and `view` are possible names.
- **Copying, borrowing, or giving away a published value.** The publication design still needs to specify who keeps the published value. For a queue, one owner can receive it. For a topic that delivers the same message to multiple readers, the design must distinguish between sharing a reference and giving each reader an independent copy. A shared channel leaves ownership of its messages open.
- **Waiting on several message sources.** A library call to wait for the first available message from several channels is a possibility. `Async` combinators already serve that role for tasks. An equivalent operation for message sources remains undecided.
- **Rx-style reactive operators.** A lightweight interface modeled on Rx, a library for working with event sequences, was considered. Transforming, filtering, and combining events is deferred to the later review of reactivity. v0 has no selected set of these operations.
- **Signals as a separate concept from channels.** A signal represents an observable value whose changes can trigger other calculations. A signal is distinct from a queue or topic, including a topic that keeps only the most recent message. Signals are deferred until after v0.
- **The signal interface.** Angular is a reference for designing signals after v0. The operations for reading, writing, and subscribing remain open.
- **Reads that form the dependencies of a reactive calculation.** In the post-v0 design, a reactive calculation produces a value from signals and an effect runs an action when they change. Both track the signals they read in their bodies, including nested blocks. A read in another function called from the body is outside that tracking.
- **Warning for a signal read hidden inside a function.** Once reactivity is introduced, the compiler warns if it can see that a called function reads a signal outside tracking. This explains why a change to that signal does not rerun the calculation or effect.
- **Nesting reactive effects.** In the post-v0 reactivity design, creating a reactive effect inside another is a compile-time error. The prohibition applies to nested effects. Ordinary blocks can still organize work inside an effect's body.
- **Dependency updates, cycles, and reactive cleanup.** The reactivity design still needs to specify when a signal that is no longer read stops being tracked, whether a calculation can write signals, how a subscription is released, and what happens when calculations trigger one another in a cycle. Restricting tracking to reads in the body leaves these questions open.
- **Static or dynamic detection of reactive dependencies.** If a condition changes which signal is read, it remains open whether to track every possible read in the body or only the reads that occurred at runtime. That changes when an effect reruns and belongs to the post-v0 design. How dependencies are detected once the behavior is set is an internal decision.
- **Shared signals and which task runs their reactions.** A signal can be shared across tasks like a `Topic`. In the proposed design, another task can change the signal. Each calculation or effect reacts in the task that created it. This arrangement was proposed with the shared types. The mechanism for notifying the originating task is deferred until reactivity is introduced.
- **Scope of reactivity in v0.** Reactivity is outside v0. This includes `Signal` for observable values, `Computed` for values that depend on them, and `Effect` for actions that respond to their changes.
- **Standard library contents in v0.** The standard library still needs a module-by-module review. The proposed catalog included HTTP, JSON, time, files, processes, networking, the environment, and logging. The catalog leaves v0 contents open. Time is part of 0.1, and reactivity is outside v0.
- **Synchronization and reactivity modules.** In the planned library layout, `Queue` and `Topic` are imported from `zr:sync`, which already contains `CancelToken`. Signals, calculations, and effects will be imported from `zr:reactive` after v0.
- **Duration literals and time suffixes.** Duration suffixes such as `100ms` and `5s` are deferred until the language is ready. The allowed units and final syntax remain open.
- **Waiting utilities and periodic notifications.** Periodic notifications, under a name such as `every`, are a library utility for after v0. Sleep is already in 0.1, with `Thread:sleep(t)` and `Async:sleep(t).wait()`.
- **Warning or error for dynamic dispatch.** A project will be able to request a warning or a compile-time error when an interface method must be selected at runtime. The names, levels, and defaults of these settings are deferred until after v0.
- **Interface dispatch with precompiled libraries.** Once Zerulean supports precompiled libraries, it will need to handle interface calls whose concrete types are unknown to the compiler. This case is deferred.
- **Relationship between Yield and data streams.** `Yield<T>` covers sequences whose elements are requested one at a time. Whether a stream that receives data over time needs a separate `Stream` type is a design question for the libraries that use it.
- **Macros that define new blocks.** A macro that introduces a keyword to open a block and control how the body runs is a future option. The common block syntax could provide the foundation. There is no contract for defining those keywords yet.
- **Attributes or macros for generating implementations such as serde.** Library integration will need to decide how to generate code a struct needs, for example to convert its data with Rust's serde library. Whether to use an attribute on the type declaration or a macro remains open.
- **Grapheme support after v0.** Grouping runes into graphemes is deferred until after v0. This delays both `grph()`, to iterate over what is perceived as one character, and `toGrph()`, to get a copy.
- **Representing a grapheme as a value.** The representation of a grapheme is deferred until after v0. A dedicated type and a piece of text that can span several runes were considered. A dedicated type remains a proposal.
- **Removing characters at the start or at a position.** `popStart` and `popAt` were considered as extensions for removal at the start or at a specified position. Defining them for text requires specifying what they remove and how the position is counted. The rule about removing a whole rune applies specifically to `pop()` at the end.
- **Mutation of the original in methods such as trim and replace.** What `trim` and `replace` do to the original text is part of the design of these library extensions. In Zerulean, an extension can modify a value if its signature requests the necessary access. The method name alone leaves open whether it returns another text.
- **UTF-8 text with an auxiliary rune index.** `utf8i` is a candidate name for a UTF-8 variant to explore after v0. It would store auxiliary positions for reaching a rune without counting from the beginning. The structure of the index remains open.
- **Replacing a field and recovering its previous value.** Taking a field out and leaving another value in its place in one operation is a possible library utility. A `replace` method is undecided for v0.
- **Weak references to break cycles.** A weak reference would point to an object without keeping it alive. It could break a cycle where two objects keep each other alive. It remains a possible extension to reference management. v0 has no agreed `weak` option.
- **Library types that start shared.** The plan is for `Queue`, `Topic`, and `Signal` to start out shared, with `ref` requesting each additional reference. The library will be reviewed in parts. Reactivity is explicitly deferred until after v0.
- **Chaining calls with pipes.** An operator for chaining calls by passing one result to the next is deferred until the rest of the language is settled. It has no specified syntax for v0.
- **Top-level statements and module initialization.** Running standalone statements at file scope is deferred until after v0. It remains open whether they would be allowed only in the entry file or in every module, and whether initialization would run at startup, at import, or at first use of the value.
- **Package distribution, downloads, and resolution.** Dependency declarations leave open how to publish Zerulean packages, choose compatible versions, or reuse downloads offline. These distribution decisions are outside the v0 core.
- **Path and namespace when importing a crate.** The design for Rust package imports needed to specify how to identify the package in the path and how to name it in Zerulean. Grouping its names under a prefix was considered, and `rust:` was the one chosen.
- **Scope of crate integration in v0.** Using Rust packages is a Zerulean goal. No specific packages, functions, or conversions are required to work before the v0 core can be completed.
- **First naoki module for testing Zerulean.** Which naoki module to start with can be decided once the language is ready.
- **Zerulean as a bridge to other languages and targets.** Zerulean may be able to serve as a bridge between languages. Generating JavaScript or WebAssembly and deciding how to represent tuples on those targets are future possibilities. Rust is the only target selected for v0.
- **Scope of configurable warnings and checks in v0.** The full set of configurable warnings and checks can wait. Completing v0 does not require a name and default for every setting. This includes proposed settings for copying, method selection, extra fields, tasks, arithmetic overflow, and other failures.
- **Implicit conversion of arguments Rust can convert.** Beyond the conversions the adapter already makes, it still needs to be specified when a Zerulean value can be passed and converted by the compiler. A function that accepts values convertible to `String`, Rust's owned text, is one example. The goal of making calls easy leaves the exact set of automatic conversions open.
- **Inferring borrow lifetimes from Rust signatures.** When Zerulean uses borrows from a Rust library, it must respect the lifetime of the source value. Inferring that lifetime from the Rust function declaration is a proposal. What the caller can write when that information is insufficient remains open.
- **Calling macros imported from crates.** A Zerulean macro invocation uses a name followed by `!` and a block. Integration with Rust package macros needs to specify which ones accept that form and how to call macros that expect a different input. Keeping the names of imported functions does not settle the macro case.
- **Embedding files and directories in the executable.** Embedding files in the executable is outside the requirements for v0. Deferred decisions include using a macro or an `import`, reading directories, handling large files, and accessing the data during development.
- **A tool to explain why a function waits.** A command that shows which call makes a function wait remains a tool proposal. A library can expose the wait through the native `Async` type. The diagnostic command and any library version change are separate decisions.
- **A waiting Zerulean callback in a synchronous Rust call.** When passing functions to Rust libraries, there is still the case where Rust requires an immediate answer and the Zerulean function needs to wait. Rejecting the call and letting the thread wait are open possibilities. There is no proposed `blocking` operation.
- **Inferred thread affinity for tasks.** Automatically keeping a task on the thread where it was created was proposed for reactive signals that cannot cross threads. Reactivity is outside v0. This example leaves the general rule for tasks open.
- **A web playground for Zerulean.** A web environment for trying Zerulean is a feasibility proposal. Even the choice between displaying errors and running programs in the browser remains open. It is outside the requirements for v0.
- **Immutable arrays.** A form for declaring an array that nobody can modify is a possibility. Its syntax is undecided.
- **One distributable program across languages.** A Zerulean program ships as one artifact even if it uses C, Rust, or C#. At compile time, Zerulean uses a dedicated reader for each language's public API, including classes, structs, functions, and what is callable at each access level. It builds the bridges automatically. Where an ABI is needed, nobody writes the glue code by hand. The Rust adapter already works this way, using a crate's published description, and writes Rust calls directly.
- **.then on tasks.** An open proposal would add `.then` to `Async` to chain what happens when a task finishes, as in JavaScript.
- **Time zones.** `DateTime` is in UTC. Time zones will go in a library, as a `type` with the IANA names: `"America/Mexico_City"`.

## Assumed defaults

These defaults follow common language conventions or the only practical behavior identified so far. They remain open to revision.

- **A call without a result in a compact if body.** A call that returns nothing can appear after an arrow, as in `if ready => save()`. TypeScript also permits this in arrow functions.
- **Coverage and fallback in a match on a union.** A `match` on a union must cover all alternatives or have an `else`, just like a match on an enum, because the list is closed. Numbers and text do not have this requirement because the list of values is open-ended.
- **Ordering multiple deferred actions in one scope.** By default, `defer` actions in a scope run in reverse registration order, like Go's `defer`. If closing a file is registered first and flushing its buffer second, the buffer is flushed before the file is closed.
- **How rescue covers failures from inner calls.** By default, as with `catch` in C#, a failure raised in a call reaches the nearest active `rescue` on that call chain. If an intervening function rescues it, it only reaches the outer `rescue` if it is raised again. An ordinary returned `error` remains a value.
- **Version compatibility when a function starts waiting.** If a public library using semantic versioning changes a return type from `T` to `Async<T>`, it requires a major version because calling code must change. This follows the compatibility criteria of stable Go modules. An internal wait alone leaves the major version intact if the promised behavior is preserved.
- **Consuming a task result with multiple readers.** A task delivers its result once. Unless the result is a number, a `bool`, or a `rune`, a second read does not compile, as in Rust. A task shared with `iref` is the exception. Each wait gets an `iref` to the same result.
- **Valid combinations of capacity and retention policy.** The proposed default allows `preserve` only with finite capacity greater than zero. At zero capacity, including when `size` is omitted, there are no stored messages to choose between. Unlimited capacity never reaches a limit. Rejecting these combinations at compile time follows the TypeScript practice of representing only useful combinations in an options type.
- **Closing channels and ending iteration.** The proposed default follows Go when closing a message source. Closing prevents new sends. Readers can finish consuming pending messages, and then iteration ends. An individual read must distinguish the end from a valid message, even if its value is `nil`. The name of the close operation remains open.
- **Sending multiple values in a message.** As with typed channels in Rust and Go, each send would carry one value of the declared type. Zerulean can send several pieces of data together in a tuple, which groups them in one value, or in a struct with named fields.
- **Line and write operations on standard streams.** By convention, `stdi.line()` reads a line, `stdo.line(message)` and `stde.line(message)` write with a trailing line break, and `write(message)` writes without adding one. The distinction follows C#'s `ReadLine`, `WriteLine`, and `Write`. The stream names are fixed, and individual methods remain conventions.
- **End of input and read failures with stdi.line().** It follows C#'s `ReadLine()` and Java's `readLine()`. `stdi.line()` returns `text?`, either text or `nil`. An empty line gives `""`, normal end of input gives `nil`, and `rescue` can handle a read failure.
- **Parameter dependencies in default values.** The default value of a parameter can use earlier parameters, as in TypeScript.
- **Nested argument groups.** An argument group can contain another, like destructured objects in TypeScript.
- **Wildcard cases in union declarations.** A union has no declared wildcard case. The code that performs the conversion receives the error and decides how to handle it.
- **Conversion to an enum with as and unmatched results.** An enum lookup must specify whether it uses a key or a value. `as` does not infer which lookup to use.
- **Return type of len().** By default, `len()` returns `usize` for arrays and text, as in Rust. This is an unsigned integer the size the machine uses for memory positions. It matches the type of the `for` index and can be compared with it directly.
- **Constructing arrays with reservation or fill.** The default distinguishes two forms of array construction, as in Rust. Reserving capacity creates an array of length zero. Requesting a length and fill value creates that many elements with the given value. `cap` and `len, fill` are proposed options to `:new()`.
- **Result of pop on an empty array or outside its range.** `pop()` and `popStart()` stop with an error if the array is empty. `tryPop()` and `tryPopStart()` yield a `Result<T>`, following the rule for `pop`. `popAt(i)` follows Rust's `Vec::remove(i)`, which requires a valid position and stops if it is outside the length.
- **Out-of-range index access.** Reading outside an array is a limitation. It stops the block and can be caught with `rescue`. Go, Rust, C#, and Java also stop. TypeScript yields `undefined`.
- **Handling negative indices.** By default, a position is expressed as an unsigned integer, as in Rust. The compiler rejects the literal `-1` as an index. It never designates the last element of the array.
- **Concatenating arrays with addition.** By default, `+` does not concatenate two arrays, as in Go and Rust. The elements of the second can be appended to the first by passing them to `push` with `...`.
- **Files dedicated to extensions.** Extensions can be organized in dedicated files by default, as in C#. Whether a method is an extension depends on where its type is declared. File names and suffixes such as `.ext.zr` are organizational conventions.
- **Extensions that take ownership of their receiver.** By default, an extension with `*Type.m()` takes ownership of the instance, with the same consequences as a type's own method. This follows Rust's model for a method that receives `self` by value. The separate rule allowing an extension to modify an instance settles only the exclusive borrowing case.
- **Macro availability in v0.** Macros are deferred until after v0.
- **Numeric types without an explicit size.** By default, as in Rust, the type of a number can be inferred or written as a concrete type such as `i32`, `usize`, or `f64`. There is no generic `number` or `int` type.
- **16-bit floating-point support.** The basic floating-point types are `f32` and `f64`, as in Go and Rust. The 16-bit floating-point type `f16` is outside that set. Its future support remains open.
- **Exact decimal arithmetic.** Exact decimal numbers, such as those used for money, are outside the language. Rust and Go leave them to libraries. C# provides `decimal`. Their future inclusion remains open.
- **Inferred type of a numeric literal without a suffix.** As in Rust, a literal without a suffix takes the numeric type required by its context if its value fits. Without a type indication, an integer is `i32` and a number with a decimal point is `f64`.
- **Detecting a constant zero divisor.** As in Go, the compiler rejects an integer division whose divisor is a constant zero. If the divisor is known only at runtime, Zerulean's integer division rule applies.
- **Rune literal syntax.** As in Go and Rust, single quotes delimit a rune. The contents must represent one Unicode value.
- **Compile-time validation of text literals.** As in Rust, the compiler rejects a literal whose characters and escapes would produce invalid text. All the information needed to check it is in the source code.
- **Encoding a literal according to its context.** The annotation is sufficient. `greeting: utf16 = "hello"` starts out in UTF-16.
- **Checked conversion from bytes to text.** By default, converting arbitrary bytes to UTF-8 text checks the entire sequence, as with Rust's `from_utf8`. Zerulean uses `as` for this checked conversion. Valid UTF-8 yields text, and invalid encoding yields an error.
- **Methods required by the UTF interface.** Every `UTF` supports iteration over letters. Encoding-specific operations are requested from the concrete type.
- **Positional access in rune views.** `s.runes()[5]` works and counts from the start.
- **Byte order of UTF-16 and UTF-32 views.** By default, `.bytes()` shows the bytes of a `utf16` or `utf32` in the machine's memory order, like `MemoryMarshal.AsBytes` in C#. This keeps the view copy-free. Selecting a byte order when saving text to a file is a separate operation.
- **What push accepts on text.** `push` on text takes one or more texts. `s.toBytes()` allows work with individual bytes.
- **Equality of equivalent Unicode compositions.** By default, as with Java's `String.equals`, two texts are equal when they have the same sequence of Unicode values. A single-rune `é` and an `e` followed by a combining accent compare unequal with `==` even though they look the same.
- **Representing numbers in interpolation.** As in C#, interpolating a number inserts its written representation. For example, if `n` is 42, `"total {n}"` produces `"total 42"`. The general rule for expressions in braces applies.
- **Hexadecimal escape for a byte.** If `\x` is provided in ordinary text, the Rust convention is to accept two hexadecimal digits from `00` through `7F`, the ASCII values. Each escape then represents a valid character on its own. `byte[]` already represents arbitrary bytes, including values through `FF`. The byte escape has not been approved.
- **Compile-time constants.** Inside a function, `!` prevents reassignment even if the value is only known at runtime. A top-level `x!` is a constant. It is evaluated at compile time and allows only literals, operators, arrays, and structs of constants. Functions that run at compile time will come later.
- **Shadowing prelude names.** By default, names available without imports are already visible. Declaring a variable named `i32` or `stdo` would be an error. C# provides a precedent for basic types by reserving names such as `int`. Applying the rule to other predefined names is a Zerulean convention.
- **Warning for an unused name beginning with an underscore.** For now, the compiler only warns about an unused `_err`. The plan is for `_err` and `err` to receive the same diagnostic. This convention preserves the sole agreed meaning of the prefix. It follows Go's distinction between an ordinary name such as `_err` and the discard `_`.
- **Lifetime of a local borrow.** By default, a local borrow ends after its last use, as in Rust. The data can be modified again from that point, even while the same block remains open.
- **Overlapping read borrows.** By default, several parts of a program can read the same borrowed value at once, as in Rust. Exclusive modification requires all those borrows to end.
- **Simultaneous borrows of distinct fields.** By default, Zerulean treats each field separately, as in Rust. A call can modify one field exclusively and read another from the same struct if the two fields are distinct and neither contains the other.
- **Moving an optional field.** Moving an optional field does not reset it to `nil`. It must be replaced like any other field, and `nil` is a valid replacement.
- **Moving a fixed field.** By default, a fixed field in an owned struct follows Rust's partial move rules. Moving the field leaves the remaining fields usable. Reassignment of the fixed field is prohibited, so an explicit copy can be given away up front to preserve the whole struct.
- **Moving a field from a borrowed struct.** By default, Zerulean keeps the field of a borrowed struct intact, as in Rust. If a function needs to take ownership of its contents, it can take an explicit copy with `clone`. Removing the original would leave the owner with a field missing its value.
- **Borrowing a reference during a call.** By default, Zerulean follows Rust when lending a shared reference. A function that receives it to read or modify data during the call uses the existing reference. The borrow itself does not increase the reference count, and the rules for exclusive access still apply.
- **Position of a function's opening brace.** By default, the opening brace goes on the same line as the signature, in Go style. The syntax also accepts it on the next line, as in C#. The position is a style preference.
- **Path resolution and module cycles.** By default, a relative path is resolved from the file containing `import`, as in TypeScript modules. In v0, imports execute no statements, so cycles are allowed between declarations that can be resolved by name. A cycle that prevents the compiler from calculating the size of a type results in an error for that type definition. The search for extensions or implicit files remains unspecified.
- **Root configuration for projects with several packages.** By default, Zerulean follows the Cargo workspace model in Rust. A root configuration file lists the packages built together. The syntax for listing and linking local packages remains open.
- **Borrow and view terminology.** As in Rust, a borrow is temporary access to a value still owned by someone else. In an example, a view is a value that exposes part of another without copying it. This explanatory convention can change without adding a second memory mechanism.
- **What the lock keyword poisons.** A failure that escapes a write `lock` body, including from a `defer` in that body, poisons only the targets acquired by that `lock`. A `return`, `break`, returned error, failure handled by a `rescue` inside the body, or reader sets no poison mark. With a `token`, shared targets are poisoned if the failure reaches the boundary of the outer lock.
- **The rescue attached to a lock.** It runs after release, with the poison mark already set. Handling the failure there leaves the mark in place.
- **When the poison mark is checked.** The mark is checked while the permit is held, before testing `entry` and on every retry.
- **Multiple targets are all or nothing.** If one target cannot be acquired, the targets that `lock` just acquired are released, and the error arrives in the `Result`, as with C++'s `std::lock`.
- **The same address twice.** Two read requests are valid, and the lock is acquired once. If one is a write, the code does not compile. If that is only known at runtime, a deadlock error is returned.
- **Lock keys are reusable.** `keys.lock()` does not consume the lock keys, like `Mutex::lock(&self)`.
- **Lock targets outlive the lock keys.** While a `RefLock`, a set of lock keys, a `LockKey`, or an `ActiveLock` is alive, its target cannot be dropped, moved, or passed to `dispose()`. This follows Rust's `MutexGuard<'a>`. Creating lock keys from a previously stored `@` requires `unsafe`. While lock keys for `@xs[0]` are live, `xs` cannot change length even if it has spare capacity. A standalone `@` imposes no such restriction.
- **A permit cannot cross tasks.** `ActiveLock`, its `release`, and the `token` cannot cross task boundaries, like Rust's `MutexGuard`, which is not `Send`. Outside code cannot construct a `LockToken`, `LockKey`, or `ActiveLock`. An `ActiveLock` cannot be cloned, and `release` cannot fail.
- **replacePoisoned is unavailable.** Repair uses a `lock` and `clearPoison()`.
- **Views inside containers.** A view can appear in an array, tuple, optional, or union while its source is alive. If that is impossible, the code does not compile and requires `clone`.
- **Giving away a value inside a ref.** Inside a `lock`, passing an unowned value that does not copy automatically to a `*` parameter does not compile. It requires `clone`.
- **Pointers and paths.** `@this.box` takes the address of the full path, and `p@.value` accesses the field of what is at `p`. A callback that uses a `@` takes ownership of the address without keeping the data alive.
- **When mem.alloc fills up.** The chunk grows like a `Vec`. It can move, invalidating any `@` that pointed inside it, even if the new address turns out to be the same.
- **Arenas and fill.** Dropping an arena with live owners does not compile. For a type that does not copy automatically, `fill` clones the fill value for every position.
- **Returning an exclusive borrow of a part.** A method with `&this` can return a `&` to part of `this`, like `get_mut`.
- **The iterator.** `next` takes `&`, like `Iterator::next(&mut self)`.
- **Interfaces with type parameters.** A custom interface can take a type parameter, as in `interface Source<T>`.
- **Prelude contracts.** `Ordered` is a total order, like `Ord`. `f64` does not satisfy it. `Equatable` is what can be compared with `==`. `Textable` is what can become `text` and be interpolated, like `Display`. `UTF` requires the methods common to the three encodings.
- **Creating a custom Result.** A function declaring `Result<T>` creates it with `return value, nil` or `return nil, err`. If `T` is `void`, `return nil` is success. On destructuring, the error determines the outcome. A `nil` error means success even if the value is also `nil`.
- **Time limits and conversions.** Arithmetic follows the rules of `i128`, and a `Time` can be negative. Converting to another unit rounds down. Converting to a smaller type uses `as`. The clocks are read with `Instant:now()` and `DateTime:now()`.
- **match on an optional, a rune, or an unnamed value.** An optional is split like a union, with a `nil` branch. A `match` on `rune` can omit `else`. A `match` that needs to narrow a value operates on a variable.
- **Enum cases with repeated values and reversed ranges.** Two cases with the same value do not compile. `3..0` iterates over nothing, and the compiler warns if the endpoints are constant.
- **The Rust bridge.** `String` arrives as `text`. `&str` arrives as a view on input and a copy in `text` on output. `Option<T>` becomes `T?`, and `Result<T, E>` becomes `Result<T>` with the error converted to an `Error`.
- **A negative deadline.** A negative deadline for `wait` is equivalent to a deadline of zero.
- **Handle details.** `vref r` and `VRef:new(r)` produce another handle and leave `r` available. Where a `VRef<T>` is required, the conversion is explicit. `==` for handles of different kinds with the same `T` compares boxes. `ref t` on a task does not compile and suggests `iref t`. Waiting on a shared task with no result yields only the error.
- **Lock details.** `lock @x` is always exclusive. Values of zero bytes cannot be locked. Locking a field of a module variable locks the whole variable. `entry` accepts `"default"`, `"immediate"`, or a direct `Async:until(…)` call. `Async:until` is unavailable when all targets are `iref` because there is no lock release to wake a waiting task.
- **Asm details.** As in Rust, x86 and x64 use Intel syntax. Integers, floats, and `@T` addresses can be passed in. The assembly source is fixed text written in the program. Any registers clobbered beyond the operands are listed in the options, as in `Asm:exec("…", { clobbers: ["x0"] })`. A `has` call with a name unknown to that processor family does not compile.
- **Finding a C library.** `"c:sqlite3"` reads `sqlite3.h` and links the `sqlite3` library. Different names or locations can be specified in the `c:` section of `zerulean.comp`. C types map by size. `int` maps to `i32`, `double` to `f64`, `size_t` to `usize`, `char*` to `@u8`, and a struct from the header to a struct with `#[layout("c")]`. A nullable pointer becomes an optional.
- **The two Memory methods.** `reserve(bytes, align): @u8?` reserves a chunk or returns `nil` if none is available. `unsafe release(p, bytes, align)` returns it and is `unsafe` because it takes an address, like Rust's `dealloc`. `mem.at`, `mem.bytes`, `mem.uninit`, and `mem.reinterpret` are specific to `SystemMem`. The arena grows in chunks, and each owner it produces runs its `[dispose]` when due. All memory is returned together when the arena is dropped.
- **Names for moving through memory.** As in Rust, `p.add(n)` and `p.sub(n)` move forward and backward by `n` elements in the same chunk. `p.readVolatile()` and `p.writeVolatile(v)` read and write without the compiler removing the operation. `p.copyTo(q, n)` and `p.copyToNonOverlapping(q, n)` copy the bytes of `n` elements without cloning them or dropping what was at the destination. They are valid only for types with nothing to drop.
- **Raw memory.** As in Rust, `unstructured` provides operations for raw memory. `mem.at<T>(n)` gives the address specified by a nonzero number. `mem.bytes(p)` gives a read view of the bytes at `p`. `mem.uninit<T>()` returns uninitialized storage, which is written through its address and converted to a value with `assumeInit()`. `mem.reinterpret<T>(x)` reads the same bits as another type of the same size.
- **Mutable module variables.** As with Rust's `static mut`, the initial value is a constant, and it is not dropped when the program ends. If a task can access the variable, all accesses use `lock` or happen inside `unsafe`. If only the main thread accesses it, it can be used directly.
- **Atomic details.** As in Rust, `add`, `and`, and `or` return the previous value, and `add` wraps on overflow. The memory order is requested with `{ order: "relaxed" }`, `"acquire"`, `"release"`, `"acqrel"`, or `"seqcst"`. The last is the default. An order the operation disallows, such as a read with `"release"` or a write with `"acquire"`, does not compile. An atomic cannot be cloned. `wake()` and `wakeAll()` return nothing.
- **Box is in the prelude.** `Box` is usable without an import, as in Rust and in the example in `definition.md`.
- **What pointers can address and what dereferencing does.** As with Rust's raw pointers, `@` takes the address of any location, including a variable, field, or element. Inside `unsafe`, `p@ = value` writes to the address and drops the previous contents, like `*p = v`. Reading `p@` on a type that does not copy automatically borrows it in place. `clone p@` gets an owned copy.
- **The unsafe level is lexical.** As in Rust, an arrow function, task, or block written inside an `unsafe` inherits its level, and what it does counts as use of that block. In nested blocks, the use counts toward the innermost block that supports the level. An outer block left unused triggers a warning, like Rust's `unused_unsafe`. An `unsafe` with no unsafe operations also triggers a warning.
- **Comments.** Comments follow `//`, as in C, Java, JavaScript, Go, and Rust.
- **Destructuring a tuple.** Destructuring a tuple moves its parts, as in Rust. Parts that copy automatically are copied, so the tuple stays whole if all its parts copy.
- **Division by zero and division of the smallest integer by -1.** Dividing an integer by zero or dividing the smallest integer by `-1` always stops, even in optimized builds, as in Rust.
- **Source of a borrow when there is no body to inspect.** An interface or callback type, where there is no body to inspect, follows Rust's rule. With one borrowed value, the returned borrow comes from it. For a method, the borrow comes from `this`. Otherwise, the borrow does not compile, and the result must be returned as an owned value with `clone`.
- **The mem.alloc fill value.** With `fill`, the chunk takes ownership of the fill value and clones it for each position, like `vec![x; n]` in Rust. The type must therefore support cloning.
- **tryCreate.** `create` stops if memory runs out, and `tryCreate` returns `nil`. The same applies to `alloc` and `tryAlloc`.
- **Numbers in text.** An interpolated number uses its shortest form, like Rust's `Display`. `1.0` yields `1`, and `0.5` yields `0.5`.
- **A dispose that waits.** If a type's `[dispose]` waits, each value of that type must be closed explicitly on every path because automatic cleanup cannot wait. Rust also lacks a `Drop` that can wait.
- **Order of automatic cleanups.** Automatic cleanups run in reverse declaration order, as with Rust's `Drop`. Reassigning a variable cleans up its old value immediately.
- **How far rescue reaches.** A `rescue` protects its block's body. Failures in the header still propagate, such as in an `if` or `elif` condition or a value that a `for` iterates over. At the end of an `if/elif/else`, `rescue` protects every branch body.
- **Crates in zerulean.comp.** Rust crates are declared under `rust:` in `zerulean.comp` with their version and *features*, as in Cargo.
- **Waiting on an atomic in a task.** Inside an `async` task, `waitWhileEq` suspends the task and leaves the thread available. The caller determines this behavior, as for every operation that waits.
- **Mutable module variables.** Access to a mutable module variable that any task can reach requires `lock` or `unsafe`, like Rust's `static mut`.
- **mem functions and their levels.** `mem.alloc`, `mem.create`, and `dispose` are safe because they provide owners. Copying between pointers is `structured`. `mem.at`, viewing memory as bytes, and uninitialized memory are `unstructured`.
- **Hexadecimal literals.** An integer can be written in hexadecimal with `0x` and digits separated by `_`, as in `0x3F20_001C`. This is the form used by Rust, C, and most languages. Low-level addresses and registers use it.
- **Where Atomic and low-level operations come from.** `Atomic` is imported from `zr:sync`, like Rust's `std::sync::atomic`. Low-level functions are methods on `mem`, the memory facade, and those that act on an address are methods on `@T`. Assembly is imported from `zr:asm` and C libraries use `c:`.
- **Printing a compound value.** The compiler generates printing for a struct, array, tuple, or enum with data, as it generates `clone`. The output matches Zerulean syntax, for example `[1, 2]`, `(1, "a")`, and `Crate { n: 1, name: "one" }`. Text inside the representation is quoted. This is like Rust's `Debug`. A type's own `[text]` takes precedence if it defines one.
- **Values that cannot be printed.** A function, task, `Yield`, address, or handle has no text representation of its own. A type containing one of these must define `[text]` to be printable.
- **Writing through a custom index.** A type supports `x[i] = v` with a `[[]]` method with an `&` receiver that returns `&T`, as in `&Table.[[]](i: i32): &Row`. This is like Rust's `IndexMut`. Assignment does not compile with only the read method.
- **From f64 to f32.** `as` rounds to the nearest representable value, as in Rust, and returns an error if a finite number does not fit.
- **Restrictions on cloning and unions.** A `Yield` cannot be cloned. A union cannot have a bare type parameter, as in `T | "nothing"`. An `enum` or generic struct serves that purpose.
- **Cancelling when the result is already available.** If a task has already finished, `wait` yields its result even if the token has been cancelled, as with C#'s `Task.WaitAsync`. An `Async:until` condition that is already true also allows entry.
- **Cancelling again.** Cancelling an already cancelled token has no effect. A child of a cancelled token starts cancelled.
- **get and filter also avoid cloning.** `xs.get(i)` borrows the element, like Rust's `get`. `xs.filter(f)` takes the elements that pass. If the elements copy automatically, `xs` stays intact. Otherwise, `filter` takes ownership of the array, like `into_iter().filter()`. `(clone xs).filter(f)` preserves the original array.
- **Cleanup order.** `defer` actions and automatic cleanups run in reverse opening order. The last thing opened is closed first. Go, C#, and Rust do the same.
- **End of iteration.** The end of iteration is distinct from an element whose value is `nil`, so an array of optionals is traversed in full.
- **Boundary of itn.** `itn` is visible throughout the package, like `internal` in C#.
- **A path without a value inside checked.** If a `checked` path delivers no value, it does not compile when code expects the result.
- **Constant division by zero in checked.** `checked { return 10 / 0 }` does not compile because the error is visible before the program runs.
- **A pair without else.** If an `if` delivers two values and code expects them, it requires `else`.
- **A fixed name beginning with an underscore.** `_item!` is fixed. `!` takes precedence over `_`.
- **Where a detached task's failure appears.** If a detached task fails, the error appears once in the console and the program continues.
- **When a move is more than a rename.** There is no warning if the code achieves something. A value that copies automatically is copied and both are kept. `b! := a` fixes the binding, `b: Shape = a` changes its type, and `better = a` stores the value in an existing variable.
- **checked with nothing to check.** `checked twice(x)` without a depth option triggers a warning because there is no calculation to check in the block.
- **The type of each part of time.** The leftovers and the parts of a date are `i32`. The year is an `i64`. The weekday is a `Weekday`. The totals are `i128`, signed. A `Time` can also be multiplied or divided by an integer, like Rust's `Duration`.
- **Arguments and variables that are not text.** If an argument or an environment variable is not valid UTF-8, reading it is a limitation. It is not repaired behind the scenes.
- **Details of bitwise operations.** Precedence follows Rust. `a & b == 0` compares the result of `a & b`, unlike C. `>>` keeps the sign on signed integers. Shifting by as many bits as the type has, or more, is a limitation, like an overflow, as in Rust and Zig. A user-defined type can define `[&]`, `[|]`, `[^]`, `[<<]`, and `[>>]`. Integers also have `countOnes()`, `countZeros()`, `leadingZeros()`, `trailingZeros()`, `rotateLeft(n)`, and `rotateRight(n)`.
- **What zr:math has.** For floats: `sqrt`, `cbrt`, `pow`, `exp`, `ln`, `log2`, `log10`, `log(x, base)`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2(y, x)`, `sinh`, `cosh`, `tanh`, `hypot`, `floor`, `ceil`, `round`, `trunc`, `toRadians`, `toDegrees`, `isNaN`, `isInfinite`, and `isFinite`. For all numbers: `abs`, `min`, `max`, `sign`, and `clamp(x, min, max)`. Integers also have `pow` and `sqrt`, which rounds the root down. An integer `pow` that does not fit is a limitation.
- **Extern is imported.** `Extern` comes from `zr:c`, because its only use is calling C without a header.
- **Adding to what a call lends.** If a method lends with `&`, a compound assignment can write right there: `counts.getOrSet(word, 0) += 1`. It is the same as storing the borrow in a name and adding to it. Plain assignment is not allowed. `f() = v` does not compile, just as a name holding a borrow cannot be reassigned with `=`.
- **The order of a map.** Maps and sets iterate in the order things were added. Replacing a value does not move its key, and removing one does not disturb the others. Two are equal if they hold the same things, in any order. They print as `{"Ana": 31}` and `{1, 2}`.
- **What can be a key.** The constraint is `Hashable`: integers, `bool`, `rune`, text, enums, and tuples, optionals, arrays, and structs made only of those. Floats are excluded because of `NaN`. A type with its own `[==]` is excluded too, for now, because the map searches by a hash that might not match that equality.
- **The calendar going backward.** Today's rules also apply to the past without skipping any days, even though each country skipped some when adopting the Gregorian calendar, as in Python, Go, and JavaScript. A day is exactly 24 hours. Leap seconds do not count, as in Unix time.
- **Limits of comparing by parts.** `==` compares arrays, structs, tuples, optionals, and unions by what they contain, and a `T` with a `T?`. A tuple can be compared up to 12 parts. A function or a task cannot be compared, and neither can anything that stores one.
