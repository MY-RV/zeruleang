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

func runRefSource(t *testing.T, source, runtime string, release bool) (string, string, error) {
	t.Helper()
	file := filepath.Join(sharedTempDir(t), "refs.zr")
	if err := os.WriteFile(file, []byte(source), 0644); err != nil {
		t.Fatal(err)
	}
	binary, err := BuildWithOptions(file, release, Options{Runtime: runtime})
	if err != nil {
		t.Fatal(err)
	}
	cleanBuild(t, binary)
	ctx, cancel := context.WithTimeout(context.Background(), 20*time.Second)
	defer cancel()
	command := mustRunner(t).ExecCmd(ctx, nil, binary)
	var stdout, stderr bytes.Buffer
	command.Stdout = &stdout
	command.Stderr = &stderr
	err = command.Run()
	if ctx.Err() != nil {
		t.Fatalf("programa bloqueado: %v; stdout=%q stderr=%q", ctx.Err(), stdout.String(), stderr.String())
	}
	return stdout.String(), stderr.String(), err
}
func TestRefsRuntimes(t *testing.T) {
	mustRunner(t)
	testRefFixtures(t, "memory/refs", "memory/refs_values", "memory/refs_access", "concurrency/v0_lock_tuple")
}

// El caso rota la caja ocupada. En una de las tres vueltas el último
// destino escrito es también el último en el orden físico. Sin salir del
// lock exterior se vuelven a tomar los otros dos y se comprueba el padre.
func TestRefsLockRollback(t *testing.T) {
	mustRunner(t)
	testRefFixtures(t, "concurrency/lock_rollback")
}

func TestRefsLockOptions(t *testing.T) {
	mustRunner(t)
	testRefFixtures(t, "concurrency/lock_options", "concurrency/lock_immediate", "concurrency/lock_unused_result")
}

func TestRefsLockUntil(t *testing.T) {
	mustRunner(t)
	testRefFixtures(t, "concurrency/lock_until", "concurrency/lock_until_multi", "concurrency/lock_until_timeout")
}

func TestRefsLockToken(t *testing.T) {
	mustRunner(t)
	testRefFixtures(t, "concurrency/lock_token", "concurrency/lock_token_subset", "concurrency/lock_token_borrow")
}

func TestRefsLockPoison(t *testing.T) {
	mustRunner(t)
	testRefFixtures(t, "concurrency/lock_poison", "concurrency/lock_poison_defer", "concurrency/lock_poison_token", "memory/refs_dispose_safe")
}

func TestRefsLockKeys(t *testing.T) {
	mustRunner(t)
	testRefFixtures(t, "concurrency/lock_keys", "concurrency/lock_key_repair", "concurrency/lock_keys_lifetime")
}

func TestRefsActiveLock(t *testing.T) {
	mustRunner(t)
	testRefFixtures(t, "concurrency/active_lock", "concurrency/active_release", "concurrency/active_flow", "concurrency/active_lost")
}

func TestRefsCustomLock(t *testing.T) {
	mustRunner(t)
	testRefFixtures(t, "concurrency/lockeable", "concurrency/must_lock", "concurrency/lock_custom_group", "concurrency/lock_custom_poison", "concurrency/lock_custom_cross", "concurrency/lock_custom_fiber")
}

func TestRefsQueue(t *testing.T) {
	mustRunner(t)
	testRefFixtures(t, "concurrency/queue_many", "concurrency/queue_timeout", "concurrency/result_reassign")
}

func TestRefsLockTargets(t *testing.T) {
	mustRunner(t)
	testRefFixtures(t, "concurrency/lock_multi", "concurrency/lock_address", "memory/lock_lifetime", "memory/lock_arena")
}

func TestPortLockTasks(t *testing.T) {
	mustRunner(t)
	testRefFixtures(t, "concurrency/lock_tasks", "concurrency/portilla_transfer", "concurrency/portilla_sglthrd", "concurrency/iref_atomic")
}

func TestSharedTaskRuntimes(t *testing.T) {
	mustRunner(t)
	testRefFixtures(t, "concurrency/task_shared", "concurrency/task_shared_failure", "concurrency/task_shared_timeout")
}

func testRefFixtures(t *testing.T, fixtures ...string) {
	t.Helper()
	for _, fixture := range fixtures {
		source, err := os.ReadFile(filepath.Join(root, fixture+".zr"))
		if err != nil {
			t.Fatal(err)
		}
		expected, err := os.ReadFile(filepath.Join(root, fixture+".out"))
		if err != nil {
			t.Fatal(err)
		}
		for _, runtime := range []string{"std", "tokio"} {
			for _, release := range []bool{false, true} {
				name := runtime + "/dev"
				if release {
					name = runtime + "/release"
				}
				t.Run(fixture+"/"+name, func(t *testing.T) {
					t.Parallel()
					out, stderr, err := runRefSource(t, string(source), runtime, release)
					if err != nil || out != string(expected) || stderr != "" {
						t.Fatalf("out=%q stderr=%q error=%v", out, stderr, err)
					}
				})
			}
		}
	}
}

func TestRefsManualSynchronous(t *testing.T) {
	code, err := CompileSource("manual.zr", `import { Lock } from "zr:sync"

main() {
  t := async {}
  _ := t.wait()
  r := ref 0
  a, err := Lock:keys(r.write).lock()
  if err != nil { return }
  { _ := lock(r.write, { token: a.token }) { r.write.v += 1 } } rescue(e) {}
  a.release()
  _ := lock r.read { stdo.line(r.read.v) }
}`)
	if err != nil {
		t.Fatal(err)
	}
	_, entry, ok := strings.Cut(code, ".__zr_manual_async(")
	if !ok {
		t.Fatal("missing suspendable manual acquisition")
	}
	_, body, ok := strings.Cut(entry, ".await")
	held, after, released := strings.Cut(body, ".__zr_release()")
	if !ok || !released || !strings.Contains(held, ".__zr_lock_async()") || strings.Contains(held, ".await") || !strings.Contains(after, ".__zr_lock_async().await") {
		t.Fatal("suspension is only allowed before acquiring the manual permit or after releasing it")
	}
}

func TestRefsSynchronousRescue(t *testing.T) {
	source := `import { Ref, Lock } from "zr:sync"

main() {
  t := async {}
  t.wait()
  caja := Ref:new(0)
  lock(caja.write:{v}) {
    { if v == 0 { raise "fallo" } } rescue(e) { v += 1 }
  }
  llaves := Lock:keys(caja.write:{v})
  lock(llaves, { poisoned: "error" }) as {key} {
    defer key.clearPoison()
    { if v == 0 { raise "fallo" } } rescue(e) { v += 1 }
  }
}`
	code, err := CompileSource("refs_rescue.zr", source)
	if err != nil {
		t.Fatal(err)
	}
	entry, body, rescue := strings.LastIndex(code, "__zr_lock_async().await"), strings.LastIndex(code, ".__zr_body()"), strings.LastIndex(code, "match ::std::panic::catch_unwind(")
	if entry < 0 || body < entry || rescue < body || !strings.Contains(code, "poisoned_error: true") ||
		!strings.Contains(code[body:], ".__zr_clear_poison()") || strings.Contains(code[body:], ".await") ||
		strings.Count(code, "match ::std::panic::catch_unwind(") < 2 || strings.Count(code, "__zr_lock_async().await") < 2 ||
		strings.Contains(code, "catch_future(async {") {
		t.Fatal("lock must wait before entry and run its rescue without suspending while holding the permit")
	}
}

func TestRefsBoxExclusion(t *testing.T) {
	mustRunner(t)
	testRefFixtures(t, "concurrency/ref_box_exclusion")
}

func TestRefsIndependentBoxes(t *testing.T) {
	mustRunner(t)
	testRefFixtures(t, "concurrency/ref_independent_boxes")
}

func TestRefsDeadlockBetweenThreads(t *testing.T) {
	mustRunner(t)
	testRefFixtures(t, "concurrency/v0_lock_deadlock")
}

func TestRefsDeadlock(t *testing.T) {
	mustRunner(t)
	testRefFixtures(t, "concurrency/lock_cycle", "concurrency/lock_cycle_three", "concurrency/lock_same_task")
}
