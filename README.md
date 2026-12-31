Zerulean is a programming language that compiles to Rust. Every value has an owner, and memory is managed without a garbage collector. The compiler infers lifetimes and reports an error when it can't.

It came from imagining what a programming language made to personal taste would look like, and from wanting to make it real. It is a first attempt at a language, and up to this point it has been built in order to learn. It keeps moving forward as a hobby, with no promises, and it will probably evolve or lead to others.

The design aims for everyday code that is comfortable to write, with direct access to memory when it is needed, and with few rules.

Read an amount. If the text isn't a number, the error arrives as one more value:

```zr
amount, err := input as i32
if err != nil { stdo.line("Not an amount: {input}"); return }
```

Move it from one account to another. Both locks are taken or neither is, and a deadlock comes back as an error:

```zr
err := lock (payer.write:{v: a}, payee.write:{v: b}) {
  a.money -= amount
  b.money += amount
}
```

Choose where the memory comes from. This function asks for room for a hundred amounts, and the caller decides whether it comes from the system or from an arena, which sets aside large blocks and releases them together at the end:

```zr
record(m: Memory, amount: i32) {
  history := m.alloc<i32>(100)
  history.push(amount)
}

record(mem, amount)               // system memory
record(ArenaMem:new(), amount)    // an arena
```

- [The story](docs/history/README.md)
- [The decisions](docs/language/decisions.md)
- [The language definition](docs/language/definition.md)
- [The examples](examples/README.md)
- [How to run it](docs/running.md)
- [The rest of the documents](docs/README.md)

## Work in motion

The decisions were made by hand, and AI tools helped with building it. There are no downloads and no stable version yet, so what is here today may change tomorrow. JSON, random numbers, queues and time zones are missing; for files and HTTP, Rust libraries fill in for now.

If something breaks, a report helps a lot. If something here helped you, it would be great to hear about it. A mention is appreciated, not required: the license, [Apache 2.0](LICENSE), is all you need to follow.
