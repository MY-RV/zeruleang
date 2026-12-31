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

func runTaskRuntimeSource(t *testing.T, runtime, source string) string {
	t.Helper()
	path := filepath.Join(sharedTempDir(t), "tasks.zr")
	if err := os.WriteFile(path, []byte(source), 0o644); err != nil {
		t.Fatal(err)
	}
	bin, err := BuildWithOptions(path, false, Options{Runtime: runtime})
	if err != nil {
		t.Fatal(err)
	}
	cleanBuild(t, bin)
	return runTaskRuntimeBinary(t, runtime, bin)
}

func runTaskRuntimeBinary(t *testing.T, runtime, bin string) string {
	t.Helper()
	ctx, cancel := context.WithTimeout(context.Background(), 15*time.Second)
	defer cancel()
	cmd := mustRunner(t).ExecCmd(ctx, nil, bin)
	var stdout, stderr bytes.Buffer
	cmd.Stdout, cmd.Stderr = &stdout, &stderr
	if err := cmd.Run(); err != nil || stderr.Len() != 0 {
		t.Fatalf("runtime=%s: err=%v timeout=%v stdout=%q stderr=%q", runtime, err, ctx.Err(), stdout.String(), stderr.String())
	}
	return stdout.String()
}

func taskRuntimes(t *testing.T, test func(*testing.T, string)) {
	t.Helper()
	for _, runtime := range []string{"std", "tokio"} {
		t.Run(runtime, func(t *testing.T) {
			if runtime == "tokio" && VendorDirectory() == "" {
				t.Skip("vendored tokio unavailable")
			}
			test(t, runtime)
		})
	}
}

func TestTaskAndYieldRuntimes(t *testing.T) {
	mustRunner(t)
	taskRuntimes(t, func(t *testing.T, runtime string) {
		for _, name := range []string{
			"concurrency/atomic_wait",
			"concurrency/atomic_wake",
			"concurrency/atomic_wake_all",
			"definition/c17_cancelar",
			"concurrency/cancel_token",
			"concurrency/cancel_wait",
			"concurrency/cancel_stress", // runTaskRuntimeBinary limita el proceso a 15 s.
			"concurrency/cancel_lock",
			"concurrency/cancel_block",
			"concurrency/fiber",
			"concurrency/fiber_sglthrd",
			"concurrency/fiber_from_async",
			"concurrency/fiber_thread_outlives",
			"concurrency/local_affinity",
			"concurrency/local",
			"concurrency/local_replaced",
			"concurrency/task_transfer",
			"concurrency/task_transfer_rust",
			"concurrency/sync_tasks",
			"protocols/sync_yield",
			"protocols/sync_protocols",
			"protocols/wait_error_message",
			"blocks/sync_flow_blocks",
			"concurrency/tasks_any",
			"concurrency/tasks_race",
			"concurrency/v0_async_parallel",
			"concurrency/v0_cut_tasks",
			"concurrency/tasks_waiting_arrows",
			"concurrency/tasks_waiting_callback",
			"concurrency/tasks_waiting_arrow_modes",
		} {
			t.Run(name, func(t *testing.T) {
				t.Parallel()
				source, err := os.ReadFile(filepath.Join(root, name+".zr"))
				if err != nil {
					t.Fatal(err)
				}
				want, err := os.ReadFile(filepath.Join(root, name+".out"))
				if err != nil {
					t.Fatal(err)
				}
				if got := runTaskRuntimeSource(t, runtime, string(source)); got != string(want) {
					t.Fatalf("stdout=%q want=%q", got, want)
				}
			})
		}
	})
}

func TestYieldFailureRuntimes(t *testing.T) {
	mustRunner(t)
	source := `broken(): Yield<i32> {
  defer stdo.line("limpio")
  yield 1
  raise "generador"
}
main() {
  values := broken()
  { for value in values { stdo.line(value) } } rescue(e) { stdo.line(e) }
}`
	taskRuntimes(t, func(t *testing.T, runtime string) {
		if got := runTaskRuntimeSource(t, runtime, source); got != "1\nlimpio\ngenerador\n" {
			t.Fatalf("stdout=%q", got)
		}
	})
}

func TestFiberThreadAffinity(t *testing.T) {
	const source = `import { Time } from "zr:time"
stamp() {}
launch(): Async<i32> {
  stamp()
  return fiber {
    stamp()
    for i in 0..64 {
      Async:sleep(Time:asMillis(1)).wait()
      stamp()
    }
    return 42
  }
}
check(t: *Async<i32>) {
  n, err := t.wait()
  if err != nil { raise err }
  if n != 42 { raise "resultado inesperado" }
}
main() {
  check(launch())
  dedicated := thread launch()
  a, ea := dedicated.wait()
  if ea != nil { raise ea }
  check(a)
  pooled := async launch()
  b, eb := pooled.wait()
  if eb != nil { raise eb }
  check(b)
}`
	taskRuntimes(t, func(t *testing.T, runtime string) {
		emission, err := compileSource("affinity.zr", source, Options{Runtime: runtime})
		if err != nil {
			t.Fatal(err)
		}
		// La identidad de un hilo no está expuesta en zerulean. Instrumentar solo
		// esta función conserva las llamadas y suspensiones del programa real.
		const stamp = "fn stamp() {"
		if strings.Count(emission.Code, stamp) != 1 {
			t.Fatal("stamp() was not found in the generated Rust")
		}
		emission.Code = strings.Replace(emission.Code, stamp, stamp+` println!("{:?}", ::std::thread::current().id());`, 1)
		runner := mustRunner(t)
		dir, err := runner.BuildDir(filepath.Join(sharedTempDir(t), "affinity.zr"), "affinity")
		if err != nil {
			t.Fatal(err)
		}
		toml := (&projectConfig{}).manifest("affinity", manifestNeeds{tokio: emission.NeedsTokio})
		if err := writeCargoProject(runner, dir, toml, VendorDirectory(), emission); err != nil {
			t.Fatal(err)
		}
		if out, err := runner.CargoCmd(dir, nil, "build", "--offline", "-q").CombinedOutput(); err != nil {
			t.Fatalf("%v\n%s", err, out)
		}
		ids := strings.Fields(runTaskRuntimeBinary(t, runtime, filepath.Join(dir, "target", "debug", "affinity")))
		const samples = 2 + 64 // lanzamiento, primer turno y cada reanudación
		if len(ids) != 3*samples {
			t.Fatalf("got %d identifiers, expected %d", len(ids), 3*samples)
		}
		for i, origin := range []string{"main", "thread", "async"} {
			group := ids[i*samples : (i+1)*samples]
			for j, id := range group {
				if id != group[0] {
					t.Fatalf("%s, sample %d: thread %s, expected %s", origin, j, id, group[0])
				}
			}
		}
	})
}
