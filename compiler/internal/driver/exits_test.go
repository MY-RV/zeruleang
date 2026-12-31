package driver

import (
	"bytes"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
)

func TestUnrescuedLimitations(t *testing.T) {
	mustRunner(t)
	if _, err := FindCargo(); err != nil {
		t.Fatal(err)
	}
	cases := []struct{ name, body, message string }{
		{"raise", `raise "sin configuración"`, "sin configuración"},
		{"error", `raise error("falló")`, "falló"},
		{"defer", `defer { raise "cierre" }; raise "cuerpo"`, "cierre\nprevious failure: cuerpo"},
		{"defers", `defer { raise "último" }; defer { raise "primero" }`, "último\nprevious failure: primero"},
		{"relanzado", `{ defer { raise error("cierre") }; raise "cuerpo" } rescue(e) { raise e }`, "cierre\nprevious failure: cuerpo"},
		{"overflow", `n := 2147483647; stdo.line(n + 1)`, "integer overflow"},
		{"division", `divisor := 0; stdo.line(1 / divisor)`, "integer division by zero"},
		{"index", `xs := [1]; stdo.line(xs[2])`, "index out of bounds"},
	}
	for _, release := range []bool{false, true} {
		profile := "debug"
		if release {
			profile = "release"
		}
		for _, tc := range cases {
			if release && tc.name == "overflow" {
				continue // en la versión optimizada da la vuelta, como Rust (definition.es.md, cap. 10)
			}
			t.Run(profile+"/"+tc.name, func(t *testing.T) {
				path := filepath.Join(sharedTempDir(t), "main.zr")
				source := "main() { defer { stdo.line(\"limpio\") }; " + tc.body + " }\n"
				if err := os.WriteFile(path, []byte(source), 0o644); err != nil {
					t.Fatal(err)
				}
				cleanBuilds(t)
				bin, err := Build(path, release)
				if err != nil {
					t.Fatal(err)
				}
				cmd := mustRunner(t).ExecCmd(nil, []string{"RUST_BACKTRACE=1"}, bin)
				var stdout, stderr bytes.Buffer
				cmd.Stdout, cmd.Stderr = &stdout, &stderr
				err = cmd.Run()
				exit, ok := err.(*exec.ExitError)
				if !ok || exit.ExitCode() != 1 {
					t.Fatalf("expected exit code 1, got %v; stderr: %s", err, stderr.String())
				}
				if stdout.String() != "limpio\n" {
					t.Fatalf("defer did not run: %q", stdout.String())
				}
				if want := "limitation: " + tc.message + "\n"; stderr.String() != want {
					t.Fatalf("message differs or backend emitted extra output: %q; expected %q", stderr.String(), want)
				}
			})
		}
	}
}

func TestRescuedLimitationsAreSilent(t *testing.T) {
	mustRunner(t)
	path := filepath.Join(sharedTempDir(t), "main.zr")
	source := `main() {
 { defer { stdo.line("limpio") }; raise "atrapado" } rescue(e) { stdo.line(e) }
}`
	if err := os.WriteFile(path, []byte(source), 0o644); err != nil {
		t.Fatal(err)
	}
	bin, err := Build(path, false)
	if err != nil {
		t.Fatal(err)
	}
	cmd := mustRunner(t).ExecCmd(nil, []string{"RUST_BACKTRACE=1"}, bin)
	var stdout, stderr bytes.Buffer
	cmd.Stdout, cmd.Stderr = &stdout, &stderr
	if err := cmd.Run(); err != nil {
		t.Fatal(err)
	}
	if stdout.String() != "limpio\natrapado\n" || strings.TrimSpace(stderr.String()) != "" {
		t.Fatalf("salida inesperada: stdout=%q stderr=%q", stdout.String(), stderr.String())
	}
}
