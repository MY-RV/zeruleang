package driver

import (
	"bytes"
	"context"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
	"time"
)

func runTaskSource(t *testing.T, source string, release bool) (string, string, error) {
	t.Helper()
	path := filepath.Join(t.TempDir(), "tasks.zr")
	if err := os.WriteFile(path, []byte(source), 0o644); err != nil {
		t.Fatal(err)
	}
	bin, err := BuildWithOptions(path, release, Options{Runtime: "std"})
	if err != nil {
		t.Fatal(err)
	}
	ctx, cancel := context.WithTimeout(context.Background(), 15*time.Second)
	defer cancel()
	cmd := exec.CommandContext(ctx, bin)
	var out, stderr bytes.Buffer
	cmd.Stdout, cmd.Stderr = &out, &stderr
	err = cmd.Run()
	if ctx.Err() != nil {
		t.Fatalf("la tarea no terminó: %v; stdout=%q stderr=%q", ctx.Err(), out.String(), stderr.String())
	}
	return out.String(), stderr.String(), err
}

func TestTaskOrphans(t *testing.T) {
	out, stderr, err := runTaskSource(t, `main() {
 async { raise "descartada" }
 saved := async { raise "guardada" }
 gate := async { return 1 }
 gate.wait()
 async { raise "atrapada" } rescue(e) { stdo.line(e) }
 thread { raise "hilo" }
 stdo.line("sigue")
}`, false)
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(out, "sigue\n") || !strings.Contains(out, "atrapada\n") {
		t.Fatalf("stdout: %q", out)
	}
	for _, message := range []string{"descartada", "guardada", "hilo"} {
		if strings.Count(stderr, "tarea huérfana: "+message+"\n") != 1 {
			t.Fatalf("stderr: %q", stderr)
		}
	}
	if strings.Contains(stderr, "atrapada") || strings.Count(stderr, "\n") != 3 {
		t.Fatalf("stderr inesperado: %q", stderr)
	}
}

func TestTaskFailurePropagation(t *testing.T) {
	for _, release := range []bool{false, true} {
		out, stderr, err := runTaskSource(t, `main() {
 t := async { defer { stdo.line("limpio") }; n := 2147483647; return n + 1 }
 t.result()
}`, release)
		if err == nil || out != "limpio\n" || stderr != "limitación: overflow entero\n" {
			t.Fatalf("release=%v: stdout=%q stderr=%q err=%v", release, out, stderr, err)
		}
	}
}

func TestTaskRuntimeSelection(t *testing.T) {
	for _, runtime := range []string{"", "tokio", "std"} {
		for _, source := range []string{`main() { stdo.line("::tokio:: async thread") }`, `main() { async { } }`} {
			got, err := compileSource("main.zr", source, Options{Runtime: runtime})
			if err != nil {
				t.Fatal(err)
			}
			task := strings.Contains(source, "async {")
			if got.NeedsTokio != (task && runtime != "std") {
				t.Fatalf("runtime=%q tasks=%v: NeedsTokio=%v", runtime, task, got.NeedsTokio)
			}
			if task {
				if !strings.Contains(got.Code, "fn zr_main()") || strings.Contains(got.Code, "async fn zr_main()") {
					t.Fatal("lanzar no debe colorear main")
				}
				if runtime == "std" && strings.Contains(got.Code, "::tokio::task::") {
					t.Fatal("std depende de tokio")
				}
			} else if strings.Contains(got.Code, "mod zr_rt") {
				t.Fatal("programa sencillo usa runtime")
			}
		}
	}
	if _, err := CompileSourceWithOptions("main.zr", "main() {}", Options{Runtime: "unknown"}); err == nil {
		t.Fatal("runtime desconocido aceptado")
	}
}

func TestTaskCompletionOrder(t *testing.T) {
	out, stderr, err := runTaskSource(t, `main() {
 first := async { return 2 }
 first.wait()
 second := async { return 1 }
 second.wait()
 stdo.line(Async:race([second, first]).result())
 slow := async { gate := async { return 0 }; gate.wait(); return 9 }
 failure: Async<i32> = async { raise "primero" }
 joined := Async:all([slow, failure])
 stdo.line(joined.wait())
}`, false)
	if err != nil || out != "2\nprimero\n" || stderr != "" {
		t.Fatalf("stdout=%q stderr=%q err=%v", out, stderr, err)
	}
}

func TestTaskCheckedCleanupProvenance(t *testing.T) {
	out, stderr, err := runTaskSource(t, `main() {
 t := async {
  value, failure := checked {
   defer { raise "limpieza" }
   gate := async { return 0 }
   gate.wait()
   zero := 0
   return 1 / zero
  }
  stdo.line(failure)
  return 1
 }
 stdo.line(t.result())
}`, false)
	if err != nil || out != "división entera por cero\n1\n" || stderr != "" {
		t.Fatalf("stdout=%q stderr=%q err=%v", out, stderr, err)
	}
}

func TestTaskVoidReturnRunsOnce(t *testing.T) {
	out, stderr, err := runTaskSource(t, `message() { stdo.line("once") }
main() {
 t := async { { return# message() } rescue(e) { return# } }
 t.wait()
}`, false)
	if err != nil || out != "once\n" || stderr != "" {
		t.Fatalf("stdout=%q stderr=%q err=%v", out, stderr, err)
	}
}
