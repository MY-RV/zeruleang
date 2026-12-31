# The low level

One day curiosity won, and Rust's shared box was cracked open to see how it was made. No secrets in there. Ordinary code, a few pointers and a dash of `unsafe`.

The awkward part was the next question. Could the same thing be written here? It could not. There weren't even any pointers.

Leaving it at that would have been the safe choice: live off parts written elsewhere. But it's an odd sort of language that can't build its own box. So that became the yardstick. Anyone should be able to write one like the one it ships with.

## A stubborn key

First on the list was a symbol for "the address of this". `^` looked the part. Typing it was another matter: on a Spanish keyboard, `^` sits and waits for the next letter, and `^a` comes out as `â`. Fighting the keyboard every time you touch memory had no future.

`@` got the job. `@x` is the address of `x`, and `p@` is whatever lives there.

## One light, two cars

Adding one looks like a single step. It's three: read, add, store. If two threads read the same number before either one stores it, one of the additions vanishes.

Think of a one-lane bridge with a traffic light that drivers change themselves: if it's green, turn it red and cross. What if two cars arrive at the same moment, one from each side? Both see green, and both drive on. The trouble is the moment between looking at the light and changing it. An atomic operation makes that a single step: one driver finds it green and changes it, and the other finds it already red.

That was enough to sketch out a lock. The first one read like a coded message: `cas`, `store`, `wait(true)`. Does that wait until it's true, or while it's true? So someone read out loud what the code was doing, and it made far more sense spoken than written. The names were changed until the code said the same thing:

```zr
for {
  if this.busy.change((false, true)) {
    return
  }
  this.busy.waitWhileEq(true)
}
```

Try to change it from false to true. Did it work? Done, the lock is yours. It didn't? Off to sleep for as long as it stays true.

## Dangerous, and more dangerous

`unsafe` tells the compiler that from here on, it's on you. But there's danger and there's danger. Moving a piece of data when you know what it is, fine. Picking a number out of the air, declaring it an address and seeing what's there is something else.

```zr
unsafe { x := p@ }
unsafe({ level: "unstructured" }) { … }
```

More theatrical names made the rounds, `death` among them. Terrifying, and no help at all. `unstructured` is less frightening and says what's going on: past this point, nobody knows what shape the memory is in. For whoever reviews the code, it marks where to look more closely.

## What turned out not to be needed

With those parts on the bench, several things that were headed for a special keyword ended up as everyday code.

Take a node that contains the next node, which contains the next. How big is it? The sum has no end. The next one has to live somewhere else, and that called for a different kind of box, one that shares nothing and only stores. It came out in three lines, not an `unsafe` in sight: a function that remembers the value.

```zr
pub struct Box<T> { prv read: () => T }
pub Box<T>:new(value: *T): Box<T> => Box<T> { read: () => value }
pub Box<T>.[call](): T => this.read()
```

The `[call]` lets you use the box as if it were a function: if it's named `b`, you read what's inside with `b()`.

Memory went the same way. If you're about to create a thousand things that will all be thrown out together, you're better off asking for a whole notebook than for one sheet at a time. That was going to get its own keyword, too. Until the question came up: if `mem` is the thing that hands out memory, why not pass it around like any other value?

```zr
record(m: Memory, amount: i32) {
  history := m.alloc<i32>(100)
  history.push(amount)
}
```

The caller picks the notebook. The function writes in whichever one it gets.
