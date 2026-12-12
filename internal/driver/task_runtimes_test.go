package driver

import (
	"bytes"
	"context"
	"os"
	"path/filepath"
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
				t.Skip("sin tokio vendorizado")
			}
			test(t, runtime)
		})
	}
}

func TestTaskAndYieldRuntimes(t *testing.T) {
	taskRuntimes(t, func(t *testing.T, runtime string) {
		for _, name := range []string{"sync_tasks", "sync_yield", "sync_protocols", "sync_flow_blocks", "tasks_any", "tasks_race", "v0_async_parallel", "v0_cut_tasks", "tasks_waiting_arrows", "tasks_waiting_callback", "tasks_waiting_arrow_modes"} {
			t.Run(name, func(t *testing.T) {
				source, err := os.ReadFile(filepath.Join(root, "ok", name+".zr"))
				if err != nil {
					t.Fatal(err)
				}
				want, err := os.ReadFile(filepath.Join(root, "ok", name+".out"))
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
	source := `broken(): Yield<i32> {
  defer stdo.line("limpio")
  yield 1
  raise "generador"
}
main() {
  values := broken()
  stdo.line(values.next())
  { values.next() } rescue(e) { stdo.line(e) }
  stdo.line(values.next())
}`
	taskRuntimes(t, func(t *testing.T, runtime string) {
		if got := runTaskRuntimeSource(t, runtime, source); got != "1\nlimpio\ngenerador\nnil\n" {
			t.Fatalf("stdout=%q", got)
		}
	})
}
