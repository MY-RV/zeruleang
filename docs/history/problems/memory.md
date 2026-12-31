# Memory

There was a queue, and there were several tasks that needed to take things out of it. Nothing exotic so far. So which of the tasks owned the queue?

It matters, because here every value has an owner, and when the owner leaves, the memory is freed. That spares the language from having a garbage collector shuffling around in the background. But an owner is one owner, and this program needed several.

## The box and its keys

The wish was for something like a pointer, minus the scares. What came out was `ref`: the value goes into a box, and everyone who needs it gets a key. As long as somebody holds a key, the box stays put. When the last one is handed in, it's gone.

Then again, not everyone wants the key for the same reason. Settings that are read at startup aren't going to change, so making every reader wait in line is a wait for nothing. And some just want to peek. In the end there were three:

| | What for |
|---|---|
| `ref` | shared, and it changes |
| `iref` | shared, and it no longer changes |
| `vref` | only looks at what others change |

## The gates

Opening the box took one of two methods, `own()` if you meant to write and `read()` if you only meant to read. They worked, and they got in the way: each call gave you a permit, and the lock had to go on whatever the call gave back.

The answer turned up during a break, away from the screen. What if they weren't methods at all? They could be two fields, sitting there for as long as the box exists:

```zr
lock r.write {
  r.write.v.a -= amount
  r.write.v.b += amount
}
```

They're called gates, two of them, opening onto the same data. Code that's only there to read gets handed `r.read`, and that gate is read-only. The `v` is the data itself, seen through the gate.

## The helpful copy

```text
s := buf.summarize()
buf.peek()
```

If `summarize` kept `buf`, how can the next line still be using it? Because there were two. The compiler had made a second one, to be helpful, and left a warning.

With three items nobody notices. With a million somebody does, and now they're combing the program for a copy that isn't written down anywhere. The help wasn't even consistent: some things got copied, some got a warning, and a few got copied without a word.

On December 26 the compiler stopped making copies on its own. If it costs something, you write it:

```zr
s := (clone buf).summarize()
buf.peek()
```

## More hidden copies

Deciding took a minute. Actually removing those copies meant changing more than three hundred files.

And with those copies switched off, others came into view behind them. `get` was copying the item instead of lending it. `filter` was copying everything that made it through. Some tests had been green for days on the strength of copies nobody had asked for.

These days `get` lends. And `filter`, when copying the items would cost something, takes the list for itself. Still need the original? Say so, and there it is in writing, exactly where the memory is going:

```zr
adults := (clone people).filter((p) => p.age >= 18)
```
