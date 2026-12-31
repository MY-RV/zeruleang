# Guide to Zerulean

The [Zerulean definition](definition.md) sets out the rules of the language. Each rule comes from one of these principles or from a specific [design decision](decisions.md). If the rules leave a question unanswered, it stays open.

## Principles

**1. Blocks are at the heart of Zerulean.** The keywords have code behind them too. Structs carry out their operations on memory.

**2. Keep rules few, clear, and familiar.** Once you learn a rule, you can apply it the same way everywhere. Anything that follows from an existing rule needs no rule of its own.

**3. Start with what’s standard.** If familiar languages already have a solution, Zerulean follows it unless there’s a reason to do things differently.

**4. Rust is the reference.** Zerulean compiles to Rust. When the existing rules don't settle a question, see how Rust handles it.

**5. Symbols for memory, words for actions.** `&`, `*`, `!`, `?`, and `@` tell you what happens to memory. `rescue`, `raise`, and `elif` are words because they act at that point in the program.

**6. Copies are explicit.** Assigning a value or giving it away moves it. Only numbers, `bool`, `rune`, enum cases, and unions made only of these or of literals copy automatically. Everything else, including time types, `@T`, and `T[N]`, is copied with `clone`, if the type can be copied.

```zr
struct Point {
  x: i32
  y: i32
}

main() {
  a := Point { x: 1, y: 2 }
  b := a        // moves a
  c := clone b  // makes an explicit copy
}
```

**7. Keep behavior visible.** Zerulean does what you’d expect from other languages, like getting an iterator for a `for` loop. The rest is visible in the code. Without a `[==]` method, `==` directly compares what can be compared.

**8. No properties.** To ask for something like an array’s length, call a method with parentheses, as in `xs.len()`. A field access gives you the field itself.

**9. A keyword takes one value.** If you need to pass several things, put them in a tuple with parentheses, as in `lock (a, b) { }`. For a single value, you can write `ref x`.

**10. Built-in options go last.** They go in the same place across the language, as in `wait({ timeout })` and `lock((a, b), { token: t })`.

**11. Create values with `Type:new`.** For example, write `Ref:new(data)` or `Box:new(node)`. Use `:` for a type’s functions and `.` for a value’s methods.

**12. Declare a name once.** You can’t redeclare or shadow it.

**13. You decide how to use the tools.** Zerulean gives you the tools and leaves the choices to you. You decide what your code should do. If you use a tool incorrectly, that’s a bug in your program.

**14. Headers define an API.** The API promises its signatures and the behavior you can observe when you use it. Bodies and implementation details help illustrate it.

**15. Use direct names.** Use one short word. Combine words if you need to, as in `len`, `cap`, and `errmsg`.

## How to fill a gap

When you find a case that isn’t written down, follow these steps in order.

1. **Does it follow from a principle or an existing rule?** If so, you already have a rule for it. For example, passing a pointer moves the value and requires no `unsafe` on its own. You need `unsafe` when you dereference it.
2. **What does `zer` do today?** Try it with `zer check` or `zer emit`.
3. **What does Rust do?** If Rust gives a clear answer and the case involves no design preference, use that convention. Write it down so it can be reviewed.
4. **Does it affect the language’s identity or come down to a preference?** Ask a short, plain question with an example so it can be resolved as a design decision.
5. **Leave new syntax and features to design decisions.** If the existing rules leave a gap, keep it open until there’s a decision.

**Definition and illustration.** The definition promises signatures, what compiles, and what happens when you run a program. Examples, function bodies, and compiler details help explain it. An example never creates a rule. An implementation detail is a promise only when it’s explicitly specified, as with `i128` for time.

## Rules with a specific scope

These rules cover specific cases. They aren’t general principles yet.

- Expected outcomes come back as values in a `Result`, and you handle failures with `rescue`. This is settled case by case, for deadlock, `as`, and `checked`, among others.
- Implicit interfaces follow Go, and explicit interfaces follow C#. The rule applies to the interfaces described in chapter 15 of the definition.
