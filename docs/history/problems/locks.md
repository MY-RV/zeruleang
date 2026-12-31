# Locks

Two tasks share a counter. If it's at zero, add one. The program had its protection switched on:

```text
if counter.n == 0 {
  counter.n += 1
}
```

And every so often it ended up at two.

## The convenience that wasn't

The protection was called `autolock`. Turn it on once and every operation took the lock by itself, nothing to write. Wonderfully convenient.

It is easier to see step by step. The first line takes the lock, reads, lets go. The second takes it, adds, lets go. Each one is perfectly safe. And between them? Room for a whole other task, which also saw the zero and is also on its way to add one.

The worst of it is how right it looked. `autolock` was removed, and since then a lock gets written out, with a beginning and an end:

```zr
err := lock(counter.write:{v}) {
  if v.n == 0 { v.n += 1 }
}
```

That was the first thing to be redone, with several days of locks still ahead.

## What a lock protects

If it had to be written now, somebody had to know what goes in the parentheses. The box? What's in the box? That ate an entire afternoon, and the answer was one level deeper: a lock guards a place in memory. What lives there, a box, a lone number, one field of a struct, makes no difference.

It also had to be something anyone could build. A `for` knows nothing about lists; it just checks whether the type has `[iterator]`. Same deal for `lock`: if the type has `[lock]`, it can be locked, and it says which places in memory to take.

```zr
pub Accounts.[lock](options: LockOptions): Result<ActiveLock> {
  return Lock:keys(@this.a, @this.b).lock(options)
}
```

To see whether that held up, the lock of a box was sketched in the language itself. It took six tries. The real test came later, with a queue: four tasks putting numbers in, four taking them out. All eight hundred came through, none of them twice.

## Going in for nothing

A task that picks up orders waits its turn, takes the lock, steps in… and the list is empty. Now what?

It has to let go, go to sleep and come back when there's something there. The trouble is the moment between letting go and falling asleep. If an order arrives right then, the notification is lost, and the task goes to sleep with an order waiting for it.

New keywords were tried, and notifications sent by hand, and several more ideas that looked different and kept circling the same spot. In the end it came down to an option that says when to go in:

```zr
order, err := lock(work.write:{v: w}, {
  entry: Async:until(() => w.pending.len() > 0)
}) {
  return w.pending.popStart()
}
```

Go in when there's something to do. If there isn't, let go and fall asleep in a single step. And each time someone hands back the write permit, take another look.

## Poison

```zr
lock(accounts.write:{v}) {
  v.a -= 10
  check(v)
  v.b += 10
}
```

Ten have left the first account. They haven't reached the second. And that's the moment `check` picks to raise a failure, the kind that cuts the block short. The lock lets go, as it should, and the next task walks in. What does it find? Two accounts that are ten short between them, and not a clue as to why.

Rust calls that a poisoned lock, and from then on anyone who reaches for it gets an error. It's good protection, provided you've heard of it. If you haven't, one fine day your locks all start failing and your first thought is that they're broken.

Here you get in regardless, and the mark stays up. You can ask about it with `anyPoisoned()` and take it down with `clearPoison()`, once the accounts are back in order. If you'd rather have the error, ask for it: `{ poisoned: "error" }`.

## Two tasks waiting for each other

One task has account A and needs B. Another has B and needs A. Each waits for the other to let go, neither does, and the program is stuck.

The way out was borrowed from databases, which have been at this for decades. When the waiting forms a circle, one of them gets an error and the rest move along. Hunting for that circle has a price, so nobody goes looking until a lock has been waiting a while. In return, a deadlock arrives as an error you can read, instead of a program that froze and won't say why.
