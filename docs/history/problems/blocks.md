# Blocks

```zr
process(x: i32): i32 {
  match x {
    0 => {
      log("zero, leaving")
      return -1
    }
    else => log("going on")
  }
  return x * 2
}
```

That `return -1`: what exactly is it leaving? The whole function, or just the zero branch?

The annoying part is that both answers sounded right.

## Where a return goes

The rule that stayed is simple: a `return` goes to the nearest block that's waiting for a value. Nobody here is collecting what the `match` produces, so the `-1` walks right past it and out of the function.

And if somebody *is* waiting, but you need to get out of there altogether? That's `return#`. The `#` was already around, for giving a loop a name, `for#rows`, so that a `break` could say which one it was breaking.

## All the same

A function opens with a brace. So does an `if`, and a `for`, and a task. If they look that much alike, why not treat them alike? A word to open the block, a body and, at the end, a `rescue` in case things go wrong.

Lovely, until it was a function's turn:

```zr
pub load() {

} rescue(e) {

}
```

It looked bizarre, just dangling there. Bizarre enough that, for a moment, functions were going to be the exception. But one rule with an exception is really two rules. The `rescue` stayed, and after a while it stopped looking strange.

There was a payoff: blocks can be hitched together. `async process(data)` takes no braces, because a function is already a block. Adding them is gift-wrapping something that came gift-wrapped, and the compiler will say so.

## The search that gave up

With blocks hitched together, you could search a whole table in one line:

```zr
exists := (for r in rows => for c in r => if c == x => true) ?? false
```

Reads smoothly. Looks great. Only ever checked the first cell.

Each arrow hands a value to the block outside it. If the first cell wasn't a match, the `if` handed over a `nil`, the loop took that for the answer, so did the other loop, and the search ended there, with the rest of the table unchecked.

It turned out there were two ways to send a value. Hand to hand, with an arrow at every block, or straight to whoever is waiting for it, with a single arrow at the end:

```zr
exists := (for r in rows for c in r if c == x => true) ?? false
```

Two arrows fewer, and now it keeps looking until it finds it. If the table runs out first, the `?? false` at the end supplies the answer.

## A list that grows while you read it

```text
for x in xs {
  xs.push(x + 3)
}
```

When a list runs out of room, it moves somewhere else in memory. Nobody tells the `for`, which carries on reading at the old address.

One idea was to copy the list before looping over it. Another was to let it fail at run time. After a good deal of thinking, someone tried the simplest possible example, and the compiler was already turning it down. A `for` borrows what it walks through, and you don't mess with what's borrowed. The rule had been there the whole time.

If you do want the list to grow, ask for its length on every pass and nobody gets lost:

```zr
i: usize = 0
for i < xs.len() {
  x := xs[i]
  if x < 5 { xs.push(x + 3) }
  i += 1
}
```

## On the way out

`defer` leaves a chore for the end, like closing a connection. With several chores, it seemed only natural to do them in the order they were left.

Let's see. Open the connection, open the transaction. On the way out, close the connection, and then close the transaction on… what connection? It had to be the other way around: last one opened, first one closed. The compiler, as it happens, had been doing that all along.
