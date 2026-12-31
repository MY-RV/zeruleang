# Rust libraries in Zerulean

The [web example](../../examples/projects/web/main.zr) creates a `Router` and adds two routes with `route` and `get`. It opens a `TcpListener` and passes it and the router to `serve`. The two handlers, `hello` and `currentTime`, are written in Zerulean. The routes and address are defined there too.

## Run the example

You need Go 1.27 or later, and Rust 1.100 or later with Cargo and its sources: `rustup component add rust-src`. Run these commands from the repository root.

```sh
cd compiler
go run ./cmd/zer run ../examples/projects/web/main.zr
```

The first build downloads the crates. The adapter reads format 61 of rustdoc JSON, which Rust 1.100.1 produces. If your Rust writes another format, `zer` uses 1.100.1 to describe the crates and your own Rust to build the program. Install it with `rustup toolchain install 1.100.1 --component rust-src`. If the JSON for `core` is missing, `zer` generates it from the sources of the version it uses for the descriptions.

To build offline, keep the crates in `~/.cache/zerulean/vendor` or in the folder named by `ZERULEAN_VENDOR`. From a Cargo project that uses them, `cargo vendor <folder>` copies them there.

Try the server from another terminal.

```sh
curl -sS http://127.0.0.1:3000/hello
# hello from zerulean
curl -sS http://127.0.0.1:3000/time
# it's 12 o'clock
```

## Three asynchronous examples

| Program | What it checks | Output by line |
| --- | --- | --- |
| [async-fs](../../examples/projects/async-fs/main.zr) | Tokio writes and reads a file in the working directory. A second read checks the error for a missing file. | `hello from a file`, `true` |
| [async-sleep](../../examples/projects/async-sleep/main.zr) | Three tasks wait on timers. Then `Async:race` returns the first outcome from two other tasks. | `fast medium slow`, `b won` |
| [async-http](../../examples/projects/async-http/main.zr) | One task serves the axum route on port 3001. The reqwest client requests the route and uses the response’s `text()` method to wait for the body. | `the client received: hello from zerulean` |

From `compiler/`, run `go run ./cmd/zer run ../examples/projects/async-http/main.zr` to start both the server and the client.

## How the adapter builds a call

The [example manifest](../../examples/projects/web/zerulean.comp) declares the crate versions and features it needs. To try another crate, declare it there and Cargo downloads it. If you build from the vendor folder, put its source there too.

The compiler driver asks Cargo for the resolved package ID and rustdoc for the API of that version. The [adapter](../../compiler/internal/adapter/rust) follows public modules and re-exports, reads signatures, and looks through `impl` blocks. Importing a type lets the adapter find its constructors and inherent methods. The type keeps its identity even if you import it under another name.

A re-export may contain just the type’s path. Tokio exports `Duration`, for example, but the `core` document gives the parameters and return type of `from_millis`. The adapter looks up the signature there and emits the call using Tokio’s public path. To wait for a value like `Sleep`, it reads the `Output` of the type’s own `Future` implementation. The blanket `IntoFuture` implementation that rustdoc lists for all futures uses that same `Output`.

For a function with a concrete signature, such as `strsim::jaro`, the adapter can emit a small function with known parameter types. For a generic call, it emits the operation where you use it. Rust can then infer the type parameters from the whole expression, even when one method consumes the value returned by the previous method.

In the web example, the parameter to `get` has a trait bound. The adapter reads how the trait relates to the handler’s future and wraps the call to the Zerulean function in a closure that returns a future. `TcpListener::bind` is an `async fn`. The value returned by `serve` has an `impl IntoFuture` with a `Result` as its `Output`. The bridge waits for both on the multithreaded Tokio runtime and gives the result to Zerulean.

When your project uses crates, `zer check` uses rustc to check their requirements. If rustc rejects a call, the driver uses spans in the generated Rust to point to the source file and expression in Zerulean. This works even when several calls share a line. The editor can look up signatures in a local copy of the rustdoc data without starting Cargo.

## Decisions for v0

- **Importing from a crate.** Use `import { Router } from "rust:axum"` and `"rust:axum/routing"` for a submodule. The `rust:` prefix identifies Rust imports.
- **Errors.** The bridge uses `error` to turn a Rust error into a basic Zerulean error, as when parsing text. It discards the original error.
- **A bridge without an ABI.** Zerulean compiles to Rust, so the adapter reads the crate’s published API and the compiler writes ordinary Rust calls. The bridge is invisible in your Zerulean code. LLVM will likely use an ABI. The goal for compiled languages is a direct bridge like this one.
- **Included in v0.** The adapter is part of v0 and works transparently.

## Provisional decisions

- **Declaring and importing crates.** Declare crates in the `rust:` section of the YAML file. Use a quoted version or a map with `version`, `features`, `default-features`, and `optional`. The last two keys accept `true` or `false`. One example is `reqwest: { version: "0.12", default-features: false, features: [rustls-tls] }`. Each Zerulean package declares the crates it imports. Use `import { Router, serve } from "rust:axum"` for the crate root and `"rust:axum/routing"` for a submodule. You can use an alias in the import. Spell the package name as Cargo does and keep Rust’s underscores in the library name when you import it.
- **Optional dependencies.** Importing an optional crate enables it in the generated Cargo project. The runtime can also enable Tokio. When several Zerulean packages declare the same crate, Cargo features are combined. If any package requests the default features, they are enabled. If any package marks the crate as required, it is included.
- **Methods and ownership.** Use `Type:name(...)` for an associated function and `value.name(...)` for a method. In Rust, `self` consumes the value, `&self` borrows it, and `&mut self` asks for exclusive access under Zerulean’s existing rules. The adapter treats unknown nominal types as opaque values. Their fields and representation belong to the library.
- **Conversions.** Integers, floats, and booleans keep their types. A `String` moves as owned text. An incoming `&str` borrows text for the call. A returned `&str` is copied into owned `text`. Rust’s `()` becomes `void`, `Option<T>` becomes `T?`, and `Result<T,E>` becomes a single Zerulean `Result<T>`. On failure, the bridge keeps the Rust error message. It discards the identity and fields of `E`.
- **Generics and callbacks.** Rust checks trait bounds against the concrete arguments. If you pass a Zerulean function, the bridge can build a closure that calls it. The closure returns a future if the bound requires one or if the Zerulean function waits. The crate’s requirements still apply, including `Send`, `Sync`, `Clone`, and the lifetimes of captured values.
- **Waiting.** The bridge waits as part of the call for an `async fn`, a return type of `impl Future<Output = T>`, or a type with a recognized `IntoFuture` implementation. Waiting propagates to the caller under Zerulean’s rules. To start an independent task, use `async` as usual.

## Limits

This version covers public free functions and safe inherent methods with signatures the adapter can represent. Arbitrary trait extension methods, macros, foreign variadic functions, ambiguous specialized implementations, borrows returned from opaque data, and a Zerulean function that waits where Rust wants the answer right away need more work. The rustdoc data must include enough information to resolve an associated type or alias.

The library name must match the Cargo package name after hyphens are replaced with underscores. Support for packages that set a different `[lib].name` is still open. Callbacks can capture owned values that allow repeated calls. Exclusive borrow captures and closures that consume what they capture on the first call are still open.

The example accepts only GET requests with no input data. Supporting a Zerulean handler that receives `Query<T>`, `Path<T>`, or `Json<T>` requires representing the extractor in the callback’s signature. It also requires defining how to construct or deserialize `T` and how to report errors. Generating code the way serde does and reading that data from Zerulean are still open.

## Tests

The tests for `strsim::jaro` and `tokio::task::yield_now` compare the emitted Rust with the expected code. Emission and error-location tests use extracts from the rustdoc JSON published by strsim, Tokio, and axum. The extracts include `impl` blocks, bounds, and the `Output` of `IntoFuture`.

The compiler tests use a dedicated [axum project](../../compiler/internal/driver/testdata/rust/axum/) to check the emitted code for two routes and the diagnostic for `get(12345)`. The [example tests](../../compiler/internal/driver/examples_test.go) separately check the output from the three asynchronous programs and the web server’s responses.

With what [running the example](#run-the-example) asks for and ports 3000 and 3001 free, run the adapter and project tests from the repository root.

```sh
cd compiler
go test ./internal/driver -run '^TestRustAdapter' -count=1
go test -count=1 -run '^TestExamples(Async|Web)$' ./internal/driver
```
