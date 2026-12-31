# Try Zerulean

With `zer` and Rust installed, you can run an example from the repository root. You can also pass data through standard input.

```sh
zer run examples/basics/hello.zr
zer run examples/io/numbers.zr < examples/io/test/numbers.in
```

The second program reads `12`, `eight`, and `-3` on separate lines. It reports the line it couldn’t convert and adds the other two.

```text
Not a number: eight
Total: 9
```

## Single-file programs

| Topic in the definition | Program | What it shows | Output |
|---|---|---|---|
| [A program](../docs/language/definition.md#1-a-program) | [Hello](basics/hello.zr) | Call a function and interpolate text. | [View](basics/test/hello.out) |
| [Control flow](../docs/language/definition.md#4-decisions-and-loops) | [Ranges](basics/ranges.zr) | Add numbers up to a limit and exit with `break`. | [View](basics/test/ranges.out) |
| [Functions](../docs/language/definition.md#tuples) | [Hours and minutes](functions/returns.zr) | Get two values from one call. | [View](functions/test/returns.out) |
| [Standard input](../docs/language/definition.md#14-modules-and-project-structure) | [Number lines](io/lines.zr) | Read [city names](io/test/lines.in) until you get `nil`. | [View](io/test/lines.out) |
| [Conversions](../docs/language/definition.md#13-text) | [Add numbers](io/numbers.zr) | Convert [text](io/test/numbers.in) with `as` and handle the error. | [View](io/test/numbers.out) |
| [Arrays](../docs/language/definition.md#12-arrays) | [Discounts](arrays/pipeline.zr) | Filter prices and apply a discount with `map`. | [View](arrays/test/pipeline.out) |
| [Arrays](../docs/language/definition.md#12-arrays) | [History](arrays/stack.zr) | Go back through visited pages with `pop`. | [View](arrays/test/stack.out) |
| [Structs](../docs/language/definition.md#5-structs-tuples-and-argument-groups) | [Player](types/player.zr) | Combine a substruct, an enum, and a method that changes state. | [View](types/test/player.out) |
| [Optionals](../docs/language/definition.md#7-values-that-may-be-missing) | [Addresses](types/optionals.zr) | Read the city when the address may be missing. | [View](types/test/optionals.out) |
| [Methods](../docs/language/definition.md#15-methods-interfaces-and-extensions) | [Generic pairs](types/generics.zr) | Swap the fields in a `Pair<T>`. | [View](types/test/generics.out) |
| [Interfaces](../docs/language/definition.md#15-methods-interfaces-and-extensions) | [Files and folders](types/interfaces.zr) | Use an implicit interface with two types. | [View](types/test/interfaces.out) |
| [Memory](../docs/language/definition.md#11-memory) | [Borrowing](memory/borrow.zr) | Change an array through `&`, then read it. | [View](memory/test/borrow.out) |
| [Memory](../docs/language/definition.md#11-memory) | [Copying](memory/clone.zr) | Grow a copy without changing the original. | [View](memory/test/clone.out) |
| [Concurrency](../docs/language/definition.md#17-concurrency) | [Tasks](concurrency/tasks.zr) | Wait for two results with `Async:all`. | [View](concurrency/test/tasks.out) |
| [Concurrency](../docs/language/definition.md#cancelling-a-task) | [Cancel a wait](concurrency/cancel.zr) | Use a `CancelToken` and retrieve the task’s result later. | [View](concurrency/test/cancel.out) |
| [Concurrency](../docs/language/definition.md#17-concurrency) | [Counter](concurrency/refs.zr) | Share a counter across threads with `ref` and `lock`. | [View](concurrency/test/refs.out) |
| [Concurrency](../docs/language/definition.md#17-concurrency) | [Queue](concurrency/queue.zr) | Pass numbers between tasks and close the queue when you’re done. | [View](concurrency/test/queue.out) |

## Projects with Rust libraries

Each project declares its dependencies in `zerulean.comp`. The [Rust adapter guide](../docs/language/rust-adapter.md) explains how to prepare them and what responses to expect.

- [Files](projects/async-fs/main.zr) writes and reads a file with Tokio.
- [Timers](projects/async-sleep/main.zr) waits for three timers and then races two with `Async:race`.
- [Client and server](projects/async-http/main.zr) makes a local HTTP request.
- [Web server](projects/web/main.zr) serves `hello from zerulean` at `/hello` and `it's 12 o'clock` at `/time`.

## How example tests work

You can save a program as `<topic>/<name>.zr` without adding tests. Each `.out` file in the `test/` subfolder defines a case. The [example test](../compiler/internal/driver/examples_test.go) compiles the program once and runs each case separately. It compares the full output, including line breaks, and checks that standard error is empty.

For a single case, use `<name>.out`. To add more cases for the same program, use `<name>.<case>.out`. The first dot separates the program name from the case name. An `.in` file with the same base name supplies standard input. If there’s no `.in` file, the program receives empty input.

For example, [numbers.zr](io/numbers.zr) runs four times.

| Case | Input | Expected output |
| --- | --- | --- |
| Mix of numbers and text | [numbers.in](io/test/numbers.in) | [numbers.out](io/test/numbers.out) |
| Sum with negative numbers | [numbers.balance.in](io/test/numbers.balance.in) | [numbers.balance.out](io/test/numbers.balance.out) |
| No data | Empty | [numbers.empty.out](io/test/numbers.empty.out) |
| Number outside the `i32` range | [numbers.overflow.in](io/test/numbers.overflow.in) | [numbers.overflow.out](io/test/numbers.overflow.out) |

With Go, Rust, the `rust-src` component and ports 3000 and 3001 free, run the examples and the projects that use Rust libraries from the repository root.

```sh
cd compiler
go test -count=1 -run '^TestExamples' ./internal/driver
```

To rerun just the overflow case from `compiler/`, use
`go test -count=1 -run '^TestExamples$/^io$/^numbers[.]zr$/^overflow$' ./internal/driver`.

The programs in `projects/` have dedicated integration tests. For example, the web server test sends requests to two routes and checks the HTTP status code and body of each response.
