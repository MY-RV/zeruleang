package driver

import (
	"bytes"
	"context"
	"os"
	"path/filepath"
	"testing"
	"time"
)

func TestProcess(t *testing.T) {
	mustRunner(t)
	for _, tc := range []struct {
		name, source string
		args         []string
		out, err     string
		code         int
	}{
		{"arguments", `main() {
  stdo.line("{stdp.args()} {stdp.env("ZERULEAN_NO_EXISTE") == nil} {stdp.env("PATH") != nil}")
}`, []string{"uno", "dos tres", "ñ"}, "[\"uno\", \"dos tres\", \"ñ\"] true true\n", "", 0},
		{"the return of main runs the defers", `main(): i32 {
  defer stdo.line("cierra")
  return stdp.args().len() == 0 ? 4 : 0
}`, nil, "cierra\n", "", 4},
		{"a task before leaving", `main(): i32 {
  defer stdo.line("cierra")
  t := async { return 7 }
  n, _ := t.wait()
  return n ?? 1
}`, nil, "cierra\n", "", 7},
		{"exit stops right there", `elegir(xs: text[]): text {
  if xs.len() > 0 { return clone xs[0] }
  stde.line("falta el archivo")
  stdp.exit(3)
}
main() {
  defer stdo.line("cierra")
  stdo.write("antes ")
  stdo.line(elegir(stdp.args()))
}`, nil, "antes ", "falta el archivo\n", 3},
		{"an unhandled raise", `main(): i32 { raise "mal" }`, nil, "", "limitation: mal\n", 1},
	} {
		t.Run(tc.name, func(t *testing.T) {
			path := filepath.Join(sharedTempDir(t), "main.zr")
			if err := os.WriteFile(path, []byte(tc.source), 0o644); err != nil {
				t.Fatal(err)
			}
			cleanBuilds(t)
			bin, err := Build(path, false)
			if err != nil {
				t.Fatal(err)
			}
			ctx, cancel := context.WithTimeout(context.Background(), 20*time.Second)
			defer cancel()
			cmd := mustRunner(t).ExecCmd(ctx, nil, bin, tc.args...)
			var stdout, stderr bytes.Buffer
			cmd.Stdout, cmd.Stderr = &stdout, &stderr
			_ = cmd.Run()
			if stdout.String() != tc.out || stderr.String() != tc.err || cmd.ProcessState.ExitCode() != tc.code {
				t.Fatalf("stdout=%q stderr=%q code=%d; want %q %q %d", &stdout, &stderr, cmd.ProcessState.ExitCode(), tc.out, tc.err, tc.code)
			}
		})
	}
}
