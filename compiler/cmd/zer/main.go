// zer: el compilador de zerulean.
//
//	zer check archivo.zr     revisa sin compilar
//	zer emit  archivo.zr     imprime el Rust generado
//	zer build archivo.zr     genera un ejecutable optimizado junto al archivo
//	zer run   archivo.zr …   compila y corre (args van al programa)
//	zer clean                 borra las compilaciones de la caché
//	zer version               muestra la versión y el entorno de Rust
package main

import (
	"context"
	"errors"
	"fmt"
	"io"
	"os"
	"os/exec"
	"os/signal"
	"path/filepath"
	"strings"
	"sync"
	"syscall"
	"time"

	"github.com/my-rv/zeruleang/compiler/internal/driver"
	"github.com/my-rv/zeruleang/compiler/internal/lsp"
)

const version = "0.1.0"

const usage = `usage: zer <check|emit|build> file.zr
       zer run file.zr [args...]
       zer <clean|version|lsp>

  check    check the program
  emit     print the generated Rust
  build    leave an optimized executable next to the file
  run      build and run (remaining arguments go to the program)
  clean    delete cached builds and show how much was freed
  version  show the zer and Rust versions and the environment
  lsp      start the language server over stdio

Uses local Cargo if it is installed, or a Lima VM if one is running.
ZERULEAN_RUNNER=local or ZERULEAN_RUNNER=lima forces the environment.
`

func main() {
	os.Exit(run(os.Args[1:], os.Stdout, os.Stderr))
}

func run(args []string, stdout, stderr io.Writer) int {
	if len(args) == 1 {
		switch args[0] {
		case "help", "-h", "--help":
			fmt.Fprint(stdout, usage)
			return 0
		case "version":
			printVersion(stdout, stderr)
			return 0
		case "clean":
			size, err := driver.CleanBuilds()
			if err != nil {
				return fail(stderr, err)
			}
			fmt.Fprintf(stdout, "Freed %.1f MB from the build cache.\n", float64(size)/1e6)
			return 0
		}
	}
	// Los clientes de LSP (VS Code, Cursor) suelen agregar --stdio: es lo mismo.
	if len(args) >= 1 && args[0] == "lsp" && (len(args) == 1 || (len(args) == 2 && args[1] == "--stdio")) {
		if err := lsp.Serve(os.Stdin, stdout); err != nil {
			return fail(stderr, err)
		}
		return 0
	}
	if len(args) < 2 || len(args) > 2 && args[0] != "run" {
		fmt.Fprint(stderr, usage)
		return 2
	}
	cmd, path := args[0], args[1]
	options := driver.Options{Warnings: func(text string) { fmt.Fprint(stderr, text) }}
	switch cmd {
	case "check":
		if err := driver.CheckWithOptions(path, options); err != nil {
			return fail(stderr, err)
		}
		return 0
	case "emit":
		code, err := driver.CompileWithOptions(path, options)
		if err != nil {
			return fail(stderr, err)
		}
		fmt.Fprint(stdout, code)
		return 0
	case "build":
		// Sin extensión, el ejecutable tendría el mismo nombre que el programa y lo reemplazaría.
		if filepath.Ext(path) != ".zr" {
			return fail(stderr, errors.New("zer build expects a .zr file"))
		}
		dst := strings.TrimSuffix(path, ".zr")
		if strings.EqualFold(filepath.Ext(dst), ".zr") || filepath.Base(path) == ".zr" {
			return fail(stderr, errors.New("build would overwrite a source file; rename the input"))
		}
		bin, runner, err := driver.BuildProgram(path, true, options)
		if err != nil {
			return fail(stderr, err)
		}
		data, err := runner.ReadFile(bin)
		if err != nil {
			return fail(stderr, err)
		}
		if err := installExecutable(dst, data); err != nil {
			return fail(stderr, err)
		}
		fmt.Fprintf(stdout, "done: %s\n", dst)
		return 0
	case "run":
		return runProgram(path, args[2:], stdout, stderr, options)
	}
	fmt.Fprint(stderr, usage)
	return 2
}

func printVersion(stdout, stderr io.Writer) {
	fmt.Fprintln(stdout, "zer", version)
	runner, err := driver.FindRunner()
	if err != nil {
		fmt.Fprintln(stdout, "Rust: not available\nEnvironment: none")
		fail(stderr, err)
		return
	}
	rust, err := runner.RustVersion("")
	if err != nil {
		rust = "not available"
		fail(stderr, err)
	}
	fmt.Fprintln(stdout, "Rust:", rust)
	if runner.Kind == "lima" {
		fmt.Fprintf(stdout, "Environment: Lima VM (%s)\n", runner.VM)
	} else {
		fmt.Fprintln(stdout, "Environment: local")
	}
}

func runProgram(path string, args []string, stdout, stderr io.Writer, options driver.Options) int {
	var output sync.Mutex
	warn := options.Warnings
	options.Warnings = func(text string) {
		output.Lock()
		defer output.Unlock()
		warn(text)
	}
	done := make(chan struct{})
	timer := time.AfterFunc(time.Second, func() {
		defer close(done)
		output.Lock()
		defer output.Unlock()
		fmt.Fprintln(stderr, "Building with Rust…")
	})
	bin, runner, err := driver.BuildProgram(path, false, options)
	if !timer.Stop() {
		<-done
	}
	if err != nil {
		return fail(stderr, err)
	}
	ctx, stop := signal.NotifyContext(context.Background(), os.Interrupt)
	defer stop()
	cmd := runner.ExecCmd(ctx, nil, bin, args...)
	cmd.Stdin, cmd.Stdout, cmd.Stderr = os.Stdin, stdout, stderr
	err = cmd.Run()
	if ctx.Err() != nil {
		return 130
	}
	var exit *exec.ExitError
	if errors.As(err, &exit) {
		if status, ok := exit.Sys().(syscall.WaitStatus); ok && status.Signaled() {
			return 128 + int(status.Signal())
		}
		return exit.ExitCode()
	}
	if err != nil {
		return fail(stderr, err)
	}
	return 0
}

func fail(w io.Writer, err error) int {
	var d *driver.Diagnostics
	if errors.As(err, &d) {
		fmt.Fprint(w, d.Text)
	} else {
		fmt.Fprintln(w, "zer:", err)
	}
	return 1
}
