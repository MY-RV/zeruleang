package driver

import (
	"bytes"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
)

func TestReadableNativeRust(t *testing.T) {
	cases := []struct {
		name, src    string
		want, absent []string
	}{
		{"no_failure", `main(){stdo.line("hola")}`, []string{"fn main() {", `println!("hola");`}, []string{"mod zr_rt", "catch_unwind", "zr_main"}},
		{"float", `main(){n:=1.0;stdo.line(n/0.0)}`, []string{"n / 0.0"}, []string{"mod zr_rt", "catch_unwind"}},
		{"native_math", `fib(n:i64):i64 {if n<2{return n};return fib(n-1)+fib(n-2)}
main(){total:=0;for i in 0..3{total+=i};stdo.line(fib(3))}`, []string{"mod zr_rt {", "fn zr_main() {", "zr_rt::run(zr_main)", "return fib(n - 1i64) + fib(n - 2i64);", "total += i;", "for i in 0..3 {"}, []string{"checked_add", "checked_sub", "checked_mul", "checked_div", "checked_rem", "checked_neg", "Defers", "struct Failure", "struct Origin", "enum __", "'__zr", "__zr_tuple"}},
		{"native_index", `main(){xs:=[1];stdo.line(xs[2])}`, []string{"mod zr_rt {", "zr_rt::run(zr_main)", "index out of bounds"}, []string{"struct Failure", "struct Origin", "Defers", "enum __"}},
		{"raise_only", `main(){raise "falló"}`, []string{"mod zr_rt {", "zr_rt::run(zr_main)"}, []string{"struct Origin", "Defers", "NEXT_ORIGIN", "enum __"}},
		{"imported_failure", `import { value } from "./other"
main(){stdo.line(value())}`, []string{"mod zr_rt {", "zr_rt::run(zr_main)"}, []string{"struct Failure", "struct Origin", "Defers", "enum __"}},
	}
	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			dir := sharedTempDir(t)
			if tc.name == "imported_failure" {
				if err := os.WriteFile(filepath.Join(dir, "other.zr"), []byte(`itn value():i32 {n:=2147483647;return n+1}`), 0o644); err != nil {
					t.Fatal(err)
				}
			}
			code, err := CompileSource(filepath.Join(dir, "main.zr"), tc.src)
			if err != nil {
				t.Fatal(err)
			}
			for _, s := range tc.want {
				if !strings.Contains(code, s) {
					t.Errorf("missing %q:\n%s", s, code)
				}
			}
			for _, s := range tc.absent {
				if strings.Contains(code, s) {
					t.Errorf("must not emit %q:\n%s", s, code)
				}
			}
		})
	}
}

func TestMinimalRuntimeFailures(t *testing.T) {
	mustRunner(t)
	cases := []struct{ name, body, message string }{
		{"overflow", `n:=2147483647;stdo.line(n+1)`, "integer overflow"},
		{"division", `divisor:=0;stdo.line(1/divisor)`, "integer division by zero"},
		{"remainder", `divisor:=0;stdo.line(1%divisor)`, "integer division by zero"},
		{"index", `xs:=[1];stdo.line(xs[2])`, "index out of bounds"},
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
				if err := os.WriteFile(path, []byte("main(){"+tc.body+"}"), 0o644); err != nil {
					t.Fatal(err)
				}
				cleanBuilds(t)
				bin, err := Build(path, release)
				if err != nil {
					t.Fatal(err)
				}
				cmd := mustRunner(t).ExecCmd(nil, []string{"RUST_BACKTRACE=1"}, bin)
				var stdout, stderr bytes.Buffer
				cmd.Stdout = &stdout
				cmd.Stderr = &stderr
				err = cmd.Run()
				exit, ok := err.(*exec.ExitError)
				if !ok || exit.ExitCode() != 1 {
					t.Fatalf("expected exit code 1: %v; stderr=%q", err, stderr.String())
				}
				if stdout.Len() != 0 || stderr.String() != "limitation: "+tc.message+"\n" {
					t.Fatalf("stdout=%q stderr=%q", stdout.String(), stderr.String())
				}
			})
		}
	}
}
