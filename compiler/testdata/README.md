# Compiler cases

Each folder groups one topic. To test a rule, use a small program that shows whether that rule changes. The tests of each package stay next to its Go code. The [usage examples](../../examples/) have their own checks.

| Case | What is checked |
|---|---|
| [`functions/multiple_returns.zr`](functions/multiple_returns.zr) | `TestGolden` compares the [emitted Rust](functions/multiple_returns.rs). `TestRun` runs the program and compares [its output](functions/multiple_returns.out). |
| [`functions/multiple_returns.err.zr`](functions/multiple_returns.err.zr) | `TestErrors` checks the errors marked with `// ERROR:` on the matching line. |
| [`modules/local_packages/main.zr`](modules/local_packages/main.zr) | In projects with several files, the results are named after the folder, like [`local_packages.out`](modules/local_packages.out). Negative projects use `<name>.err/main.zr`. |

In both kinds of case, `TestWarnings` checks the warnings marked with `// WARNING:`. The `packages/` folder holds the local dependencies of the module cases. The [lexer](../internal/syntax/testdata/) tests and the [Rust adapter](../internal/driver/testdata/rust/) data belong to their own packages.

This command checks the translations and the diagnostics from `compiler/` without running the programs.

```sh
go test -run '^(TestGolden|TestErrors|TestWarnings|TestGoldenSafeRust)$' ./internal/driver
```

To check the executables and the integrations too, use `go test -timeout 30m ./...` with Rust installed.
