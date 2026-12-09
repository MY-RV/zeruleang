// zer: el compilador de zerulean.
//
//	zer check archivo.zr     revisa sin compilar
//	zer emit  archivo.zr     imprime el Rust generado
//	zer build archivo.zr     genera un ejecutable optimizado junto al archivo
//	zer run   archivo.zr …   compila y corre (args van al programa)
package main

import (
	"errors"
	"fmt"
	"io"
	"os"
	"os/exec"
	"path/filepath"
	"strings"

	"github.com/my-rv/zeruleang/internal/driver"
	"github.com/my-rv/zeruleang/internal/lsp"
)

const usage = `uso: zer <comando> archivo.zr

  check   revisa sin compilar
  emit    imprime el Rust generado
  build   genera un ejecutable optimizado
  run     compila y corre
  lsp     inicia el servidor de lenguaje por stdio (sin archivo)
`

func main() {
	os.Exit(run(os.Args[1:], os.Stdout, os.Stderr))
}

func run(args []string, stdout, stderr io.Writer) int {
	// Los clientes de LSP (VS Code, Cursor) suelen agregar --stdio: es lo mismo.
	if len(args) >= 1 && args[0] == "lsp" && (len(args) == 1 || (len(args) == 2 && args[1] == "--stdio")) {
		if err := lsp.Serve(os.Stdin, stdout); err != nil {
			return fail(stderr, err)
		}
		return 0
	}
	if len(args) < 2 {
		fmt.Fprint(stderr, usage)
		return 2
	}
	cmd, path := args[0], args[1]
	options := driver.Options{Warnings: func(text string) { fmt.Fprint(stderr, text) }}
	switch cmd {
	case "check":
		if _, err := driver.CompileWithOptions(path, options); err != nil {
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
		bin, err := driver.BuildWithOptions(path, true, options)
		if err != nil {
			return fail(stderr, err)
		}
		dst := strings.TrimSuffix(path, filepath.Ext(path))
		runner, err := driver.FindRunner()
		if err != nil {
			return fail(stderr, err)
		}
		data, err := runner.ReadFile(bin)
		if err != nil {
			return fail(stderr, err)
		}
		if err := os.WriteFile(dst, data, 0o755); err != nil {
			return fail(stderr, err)
		}
		fmt.Fprintf(stdout, "listo: %s\n", dst)
		return 0
	case "run":
		bin, err := driver.BuildWithOptions(path, false, options)
		if err != nil {
			return fail(stderr, err)
		}
		runner, err := driver.FindRunner()
		if err != nil {
			return fail(stderr, err)
		}
		c := runner.ExecCmd(nil, nil, bin, args[2:]...)
		c.Stdin, c.Stdout, c.Stderr = os.Stdin, stdout, stderr
		if err := c.Run(); err != nil {
			var ee *exec.ExitError
			if errors.As(err, &ee) {
				return ee.ExitCode()
			}
			return fail(stderr, err)
		}
		return 0
	}
	fmt.Fprint(stderr, usage)
	return 2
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
