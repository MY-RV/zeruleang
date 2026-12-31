# Tasks

What's so special about `process` that it gets to run as a task?

```zr
t := async process(data)
result, err := t.wait()
```

Not a thing. It's a plain old function. The `async` goes right there, where you call it, and somewhere else you can call it without.

In a lot of languages it doesn't work that way. The moment a function has to wait, it needs a mark, and so does its caller, and its caller's caller. Next thing you know, half the program is wearing one. Here the caller decides. So far, so good.

## The lettuce

There was a little program that froze about half the time. It makes more sense in a kitchen.

Every thread is a cook and every task is an order. One cook is halfway through a burger and needs lettuce, and the lettuce hasn't been washed. Whose job is that? Same cook.

Fine. Put the burger down for a second, wash the lettuce, carry on.

Put it down where? There was no counter in that kitchen. So there stood the poor cook, burger in hand, waiting for the cook to be free.

Some functions were in exactly that spot. While they waited, whatever they'd done so far stayed on the thread, and the thread had nowhere to set it down and take another order. They were the arrow functions, those short ones you write on the spot. So they got a counter: now they stash their work off to the side, and the thread's hands are free. And if a thread truly has no choice but to stand and wait, it stops taking orders and another one covers for it.

The same little program ran two hundred times in a row without freezing.

## The missing row

Then along came a task that made a value that wasn't supposed to leave its thread. And dozed off. A task that falls asleep on one thread can wake up on another, and take that value with it.

It could have been given a thread of its own, with `thread`. But wanting to stay on the same thread is one thing, and wanting it all to yourself is another. Laid out in a table, the gap was hard to miss:

| | shares the thread | can change threads |
|---|---|---|
| `async` | yes | yes |
| `thread` | no | no |
| | yes | no |

The nameless row became `fiber`, since fibers are what thread is made of. The nice part is that it was nearly built already: each thread had a little line of tasks that stay put. That line had been in use for some time. What it lacked was a name. A type that has to stay put is marked `#[sglthrd]`, and the compiler takes it from there.

## A report for nobody

Someone asks for a report that takes ten seconds. Two seconds in, they get bored and close the tab. That leaves eight seconds of hard work for an audience of zero.

Just kill it? That's walking out with the tap still running. Canceling here means passing the word along, and whoever wants to hear it can:

```zr
report(c: CancelToken): text {
  defer stdo.line("done")
  t := async fetchSales()
  sales, err := t.wait({ cancel: c })
  if err != nil { return "" }
  return build(sales)
}
```

Keep an eye on the `c`. It went to `wait`, so when word arrives `report` stops waiting, runs its `defer` and heads out. And `fetchSales`? Still at it. Nobody told `fetchSales`.

## The engine

Somebody has to deal the tasks out among the threads. In Rust, nearly everyone reaches for Tokio, and for a while so did the compiler, if it happened to find Rust libraries lying around on the computer. The same program could behave differently just by moving to another computer, and nothing warned about it.

Now every program carries its own engine. Tokio joins in when a Rust library is imported, or when it's chosen explicitly.

## Still to come back

Queues and topics were up and running in the first few days, with signals close behind on a branch of their own. They were taken out so the first version could be the core and nothing else. The idea is to pick them up again on top of today's references and locks.

In the meantime, [the examples](../../../examples/concurrency/queue.zr) have a queue written in the language itself.
