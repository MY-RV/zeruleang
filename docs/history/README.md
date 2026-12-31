# The story

Zerulean is a programming language made as a hobby. This is where it came from and what it took to make it.

- [SugarLang](sugarlang.md): the project that came before, a smaller one, back when it was syntactic sugar over another language
- [How it went](experience.md): the good days, the hard ones and everything that had to be learned along the way
- [What it took](problems/README.md): ten problems that took more than one try, and how each one was solved
- [The name](name.md): how it ended up being called Zerulean

## What comes next

So far, the project has been a way to learn. The intention is to keep going as a hobby, without deadlines or promises. But finishing a first version also shows everything that could come after it.

### Aspirations

The first one is a language that can react. Today, tasks share data through references and locks. That same foundation could support queues, which hand out work; topics, which tell everyone who is listening; and signals, values that set off whatever depends on them when they change. References were designed with that in mind.

Then there is speed. Today everything goes through Rust, and that made it possible to get this far without building each piece from scratch. The next step would be to compile with LLVM, though nothing is settled: the idea is to experiment with GCC and others as well, see what each one is good at, and keep optimizing at a lower level, with more control over what ends up running.

And there is the most ambitious idea: talking to other languages more directly. The usual way is to go through an ABI, the agreement compiled programs use to call each other, and a lot gets reduced to what C can understand. Zerulean already has a good set of types of its own, such as text, lists, maps and time. The question is whether those types can work as a bridge, so that each side receives something it already knows and everything comes out as a single program.

Some of these ideas may change once they are tried, or end up as the base for another language. Finding out is part of the hobby too.
