# Build and run

The compiler is written in Go. Checking a program and seeing the Rust it produces takes Go 1.27 or later. If the program imports Rust crates you also need Rust, and if it imports C headers, Clang:

```sh
cd compiler
go install ./cmd/zer
export PATH="$PATH:$(go env GOPATH)/bin"
zer check ../examples/basics/hello.zr
zer emit ../examples/basics/hello.zr
```

`go install` leaves `zer` in `$(go env GOPATH)/bin`. The `export` line puts it within reach of this terminal; to make it permanent, add it to your shell's configuration file.

Running a program needs Rust 1.100 or later. If you don't have it, install it with [rustup](https://rustup.rs). For programs that import Rust crates, add its sources too, with `rustup component add rust-src`. If your Rust is newer and the format the adapter reads has changed, [the Rust adapter page](language/rust-adapter.md#run-the-example) explains which version to add. Then go back to the root of the repository and run it:

```sh
cd ..
zer version
zer run examples/basics/hello.zr
```

`zer build` leaves an executable next to the file, and `zer clean` deletes the cached builds. The programs that import Rust crates are explained in [the Rust adapter](language/rust-adapter.md#run-the-example).

There is an [extension for VS Code and Cursor](../tools/vscode/) with live errors, definitions and help on hover.

To run the tests, from `compiler/`: `go test -timeout 30m ./...`. It can take ten minutes or more. The tests that execute programs are skipped if there is no Rust, either installed or in the virtual machine. The project tests need `rust-src` and ports 3000 and 3001 free. The first run also downloads the crates. The ones that use C headers need Clang.

## Development setup

This part is optional. Zerulean is developed on a Mac without Rust installed: programs are built and run inside a [Lima](https://lima-vm.io) virtual machine that sees the repository as read-only. It was chosen for safety and peace of mind, not because the language needs it. There are probably more direct ways, and with Rust installed the steps above are enough.

In case it is useful to someone, the configuration is in [`lima-zerulean.yaml`](../tools/lima/lima-zerulean.yaml), for a Mac with Apple Silicon. Set the path of the clone there, and then:

```sh
brew install lima
mkdir -p ~/.cache/zerulean/vendor
limactl create --name=zerulean tools/lima/lima-zerulean.yaml
limactl start zerulean
tools/lima/vendor-deps.sh
```

`zer` uses local Rust if it finds it, and otherwise the virtual machine if it is running. `ZERULEAN_RUNNER=local` or `ZERULEAN_RUNNER=lima` picks one by hand. To reach a server running inside, put `limactl shell zerulean --` in front of `curl`.
