# How `zer` works inside

`zer` is written in Go. It reads a Zerulean program, checks all of it and writes a Rust project, which Cargo compiles. The paths in this document start from `compiler/`.

```text
.zr file → syntax → check → ir → backend/rust → Cargo → executable
           lexer    types,   checked   generated
           and AST  owners   program   Rust
```

## The pieces

| Folder | What it does |
|---|---|
| `cmd/zer` | The commands: `check`, `emit`, `build`, `run`, `clean`, `version` and `lsp`. |
| `internal/driver` | Joins the phases. It loads the modules and `zerulean.comp`, formats the diagnostics, and prepares and calls Cargo. |
| `internal/syntax` | The lexer, the parser and the AST. After an error it recovers and keeps going, so the editor has something to work with. |
| `internal/check` | Names, types, moves, borrows, locks and tasks. It turns the AST into the intermediate representation. |
| `internal/ir` | The intermediate representation and its types. This is what the Rust generator receives. |
| `internal/backend/rust` | Writes the Rust. |
| `internal/adapter` | Reads outside libraries: `rust/`, the rustdoc JSON of a crate; `c/`, the AST Clang gives for a header. |
| `internal/zrrt` | The runtime in Rust, included in the `zer` binary. |
| `internal/lsp` | The language server. |
| `stdlib` | The parts of the library written in Zerulean and the list of native modules. |

## Loading

`internal/driver/loader.go` is the only loader: both the commands and the editor use it. It starts with the prelude, follows the imports and registers each file before entering the ones it imports, so an import cycle is not a problem. `rust:` and `c:` imports go through the adapters, which hand back Zerulean signatures.

## Checking

`internal/check/program.go` keeps the order for the whole program:

1. `prepare` registers the names in every module and `resolveImports` connects them.
2. `checkHeaders` checks signatures and declared types, without looking at the bodies.
3. `checkInitializers` checks constants and module variables.
4. `stabilizeEffects` checks the bodies and repeats as long as it finds something that affects other functions, such as one of them waiting.
5. `finalChecks` checks what needs the whole program, and `result` gathers and sorts the diagnostics.

Inside `check`, each topic has its own file: `moves.go`, `loans.go`, `locks.go`, `tasks.go`, `generics.go` and so on. Calls start in `calls.go`. When something has to be tried without leaving a trace, `probe.go` provides a separate checker.

## Generating Rust

The generator works in two steps. First, `scan.go` goes through the program and fills in the plan in `plan.go`: which helpers are needed and which names are taken. Then `emit.go` writes the code by looking at that plan. The longer cases live in one file per topic, many of them with the same name as in `check`.

The generated program carries `#![forbid(unsafe_code)]`. Whatever needs `unsafe` is in `zrrt` or in separate crates generated only when needed, such as the bridges to C. A program that doesn't use `zrrt` doesn't include it.

## Compiling and running

`internal/driver/runner.go` chooses where Cargo runs: the installed Rust, if there is one, or a running Lima virtual machine. Each program has its folder in the cache, and only the files that change are rewritten. `internal/driver/clean.go` deletes that cache.

The `ir` types are kept in tables shared by the whole process. That is why `driver` checks programs one at a time; Cargo runs outside that lock.

## The editor

`internal/lsp` calls `driver.AnalyzeWithTypes`, which uses the same loader and the same checker on the unsaved text, and keeps going even if there are errors. With that result it builds the index for help and definitions. It doesn't generate Rust or call Cargo.

## The tests

The cases are in `testdata/`, by topic. The tests in `internal/driver` use them in several ways:

- `TestGolden` compares the generated Rust with the `.rs` stored next to it. `TestGoldenSafeRust` checks that none of them uses `unsafe`.
- `TestErrors` and `TestWarnings` look for each diagnostic on the line marked with `// ERROR:` or `// WARNING:`.
- `TestRun` compiles and runs the programs, and compares the output with the `.out`. It needs Rust.
- `TestExamples` does the same with [the examples](../examples/README.md).

From `compiler/`, `go test -timeout 30m ./...` runs the Go suite. If you change the generated Rust on purpose, `go test ./internal/driver -run TestGolden -update` updates the `.rs` files.
