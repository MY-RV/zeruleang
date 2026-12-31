package driver

import (
	"bytes"
	"context"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"
)

func runTaskSource(t *testing.T, source string, release bool) (string, string, error) {
	t.Helper()
	path := filepath.Join(sharedTempDir(t), "tasks.zr")
	if err := os.WriteFile(path, []byte(source), 0o644); err != nil {
		t.Fatal(err)
	}
	bin, err := BuildWithOptions(path, release, Options{Runtime: "std"})
	if err != nil {
		t.Fatal(err)
	}
	cleanBuild(t, bin)
	ctx, cancel := context.WithTimeout(context.Background(), 15*time.Second)
	defer cancel()
	cmd := mustRunner(t).ExecCmd(ctx, nil, bin)
	var out, stderr bytes.Buffer
	cmd.Stdout, cmd.Stderr = &out, &stderr
	err = cmd.Run()
	if ctx.Err() != nil {
		t.Fatalf("task did not finish: %v; stdout=%q stderr=%q", ctx.Err(), out.String(), stderr.String())
	}
	return out.String(), stderr.String(), err
}

func TestTaskRescue(t *testing.T) {
	mustRunner(t)
	out, stderr, err := runTaskSource(t, `main() {
 trapped := async { raise "atrapada" } rescue(e) { stdo.line(e) }
 _, waitErr := trapped.wait()
 if waitErr != nil { raise waitErr }
 stdo.line("sigue")
}`, false)
	if err != nil || out != "atrapada\nsigue\n" || stderr != "" {
		t.Fatalf("stdout=%q stderr=%q err=%v", out, stderr, err)
	}
}

func TestTaskFailurePropagation(t *testing.T) {
	mustRunner(t)
	for _, release := range []bool{false, true} {
		out, stderr, err := runTaskSource(t, `main() {
 t := async { defer { stdo.line("limpio") }; d := 0; return 1 / d }
 _, err := t.wait()
 if err != nil { raise err }
}`, release)
		if err == nil || out != "limpio\n" || stderr != "limitation: integer division by zero\n" {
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
			if got.NeedsTokio != (task && runtime == "tokio") {
				t.Fatalf("runtime=%q tasks=%v: NeedsTokio=%v", runtime, task, got.NeedsTokio)
			}
			if got.UsesAsyncTasks != task || got.NeedsZrrt {
				t.Fatalf("runtime=%q tasks=%v: UsesAsyncTasks=%v, NeedsZrrt=%v", runtime, task, got.UsesAsyncTasks, got.NeedsZrrt)
			}
			if task {
				if strings.Contains(got.Code, "while ACTIVE.load") || strings.Contains(got.Code, "WORKERS.get().unwrap().stop()") {
					t.Fatal("main must not wait for tasks it has not received")
				}
				if !strings.Contains(got.Code, "fn zr_main()") || strings.Contains(got.Code, "async fn zr_main()") {
					t.Fatal("launching a task must not make main async")
				}
				if runtime != "tokio" {
					if strings.Contains(got.Code, "::tokio::") || !strings.Contains(got.Code, "::std::thread::spawn(move || run_worker(started))") {
						t.Fatal("std is not using its thread pool")
					}
				} else if !strings.Contains(got.Code, "::tokio::runtime::Builder::new_multi_thread()") {
					t.Fatal("tokio is not using a multithreaded runtime")
				}
			} else if strings.Contains(got.Code, "mod zr_rt") {
				t.Fatal("simple program uses the runtime")
			}
		}
	}
	if _, err := CompileSourceWithOptions("main.zr", "main() {}", Options{Runtime: "unknown"}); err == nil {
		t.Fatal("accepted an unknown runtime")
	}
	thread, err := compileSource("main.zr", `main() { task := thread { }; task.wait() }`, Options{Runtime: "tokio"})
	if err != nil || thread.UsesAsyncTasks || thread.NeedsZrrt {
		t.Fatalf("thread emission: UsesAsyncTasks=%v, NeedsZrrt=%v, error=%v", thread.UsesAsyncTasks, thread.NeedsZrrt, err)
	}
}

func TestTaskCompletionOrder(t *testing.T) {
	mustRunner(t)
	out, stderr, err := runTaskSource(t, `main() {
 first := async { return 2 }
 first.wait()
 second := async { return 1 }
 second.wait()
 winner, _raceErr := Async:race([second, first]).wait()
 stdo.line(winner)
 slow := async { gate := async { return 0 }; gate.wait(); return 9 }
 failure: Async<i32> = async { raise "primero" }
 joined := Async:all([slow, failure])
 _, joinErr := joined.wait()
 stdo.line(joinErr)
}`, false)
	if err != nil || out != "2\nprimero\n" || stderr != "" {
		t.Fatalf("stdout=%q stderr=%q err=%v", out, stderr, err)
	}
}

func TestTaskCheckedCleanupProvenance(t *testing.T) {
	mustRunner(t)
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
 received, waitErr := t.wait()
 stdo.line(received)
 stdo.line(waitErr)
}`, false)
	if err != nil || out != "nil\nlimpieza\n" || stderr != "" {
		t.Fatalf("stdout=%q stderr=%q err=%v", out, stderr, err)
	}
}

func TestTaskVoidReturnRunsOnce(t *testing.T) {
	mustRunner(t)
	out, stderr, err := runTaskSource(t, `message() { stdo.line("once") }
main() {
 t := async { { return# message() } rescue(e) { return# } }
 t.wait()
}`, false)
	if err != nil || out != "once\n" || stderr != "" {
		t.Fatalf("stdout=%q stderr=%q err=%v", out, stderr, err)
	}
}

func TestDirectTaskEvaluation(t *testing.T) {
	mustRunner(t)
	source := `next(): i32 { stdo.line("input"); return 2 }
work(n: i32): i32 { defer# { stdo.line("defer") }; return# n }
waitInput(): i32 {
 t := async { return 6 }
 value, err := t.wait()
 if err != nil { raise err }
 return value
}
main() {
 t := async work(next())
 received, _waitErr := t.wait()
 stdo.line(received)
 child := thread work(waitInput())
 childValue, _childErr := child.wait()
 stdo.line(childValue)
 async match 0 { else => { raise "handled match" } } rescue(e) {}
 async for i in 0..1 { raise "handled for" } rescue(e) {}
}`
	out, stderr, err := runTaskSource(t, source, false)
	if err != nil || out != "input\ndefer\n2\ndefer\n6\n" || stderr != "" {
		t.Fatalf("stdout=%q stderr=%q err=%v", out, stderr, err)
	}
}

func TestDirectPrintFormattingInsideTask(t *testing.T) {
	mustRunner(t)
	out, stderr, err := runTaskSource(t, `interface Textual { [text](): text }
struct Broken {}
Broken.[text](): text { raise "format failed" }
main() {
 value: Textual = Broken {}
 t := async stdo.line(value)
 stdo.line("launched")
 _, err := t.wait()
 stdo.line(err)
}`, false)
	if err != nil || out != "launched\nformat failed\n" || stderr != "" {
		t.Fatalf("stdout=%q stderr=%q err=%v", out, stderr, err)
	}
}

func TestTasksClosuresAndDirectDeferStd(t *testing.T) {
	mustRunner(t)
	for _, name := range []string{"concurrency/tasks_arrows", "errors/defer_calls", "concurrency/tasks_defer_call", "concurrency/tasks_defer_capture"} {
		t.Run(name, func(t *testing.T) {
			source, err := os.ReadFile(filepath.Join(root, name+".zr"))
			if err != nil {
				t.Fatal(err)
			}
			want, err := os.ReadFile(filepath.Join(root, name+".out"))
			if err != nil {
				t.Fatal(err)
			}
			out, stderr, err := runTaskSource(t, string(source), false)
			if err != nil || out != string(want) || stderr != "" {
				t.Fatalf("stdout=%q stderr=%q err=%v", out, stderr, err)
			}
		})
	}
}

// El desbordamiento se revisa en desarrollo y da la vuelta en la versión optimizada, como Rust (definition.es.md, cap. 10).
func TestOverflowWrapsInRelease(t *testing.T) {
	mustRunner(t)
	for _, release := range []bool{false, true} {
		out, stderr, err := runTaskSource(t, `main() {
 n := 2147483647
 stdo.line(n + 1)
}`, release)
		if release {
			if err != nil || out != "-2147483648\n" || stderr != "" {
				t.Fatalf("release: stdout=%q stderr=%q err=%v", out, stderr, err)
			}
		} else if err == nil || stderr != "limitation: integer overflow\n" {
			t.Fatalf("debug: stdout=%q stderr=%q err=%v", out, stderr, err)
		}
	}
}

func TestAtomicWaitRuntimeSelection(t *testing.T) {
	const source = `import { Atomic } from "zr:sync"
esperar(a: Atomic<i32>) { a.waitWhileEq(0) }
main() {
  a := Atomic<i32>:new(1)
  a.waitWhileEq(0)
  hilo := thread {
    b := Atomic<i32>:new(1)
    b.waitWhileEq(0)
  }
  tarea := async {
    c := Atomic<i32>:new(1)
    c.waitWhileEq(0)
    esperar(c)
    p := @c
    comprobar := () => { esperar(c) }
    comprobar()
    conDireccion := () => { unsafe { p@.waitWhileEq(0) } }
    conDireccion()
  }
  hilo.wait()
  tarea.wait()
}`
	for _, runtime := range []string{"std", "tokio"} {
		got, err := compileSource("main.zr", source, Options{Runtime: runtime})
		if err != nil {
			t.Fatal(err)
		}
		if !got.NeedsZrrt || !got.UsesAsyncTasks || got.NeedsTokio != (runtime == "tokio") {
			t.Fatalf("incorrect selection for %s", runtime)
		}
		if strings.Count(got.Code, ".wait_while_eq(") != 2 || strings.Count(got.Code, ".wait_while_eq_async(") != 3 ||
			strings.Contains(got.Code, ".clone_ptr()") || strings.Contains(got.Code, "crate::zr_rt::execute(") {
			t.Fatalf("waits for %s:\n%s", runtime, got.Code)
		}
	}
}
