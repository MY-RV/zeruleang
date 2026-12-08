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

func runSyncSource(t *testing.T, runtime, source string) string {
	t.Helper()
	path := filepath.Join(sharedTempDir(t), "sync.zr")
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

func syncRuntimes(t *testing.T, test func(*testing.T, string)) {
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

func TestSyncRuntimes(t *testing.T) {
	syncRuntimes(t, func(t *testing.T, runtime string) {
		for _, name := range []string{"sync_queue", "sync_tasks", "sync_topic", "sync_yield", "sync_protocols", "sync_flow_blocks"} {
			t.Run(name, func(t *testing.T) {
				source, err := os.ReadFile(filepath.Join(root, "ok", name+".zr"))
				if err != nil {
					t.Fatal(err)
				}
				want, err := os.ReadFile(filepath.Join(root, "ok", name+".out"))
				if err != nil {
					t.Fatal(err)
				}
				if got := runSyncSource(t, runtime, string(source)); got != string(want) {
					t.Fatalf("stdout=%q want=%q", got, want)
				}
			})
		}
	})
}

func TestSyncCloseAndBackpressure(t *testing.T) {
	source := `import { Queue, Topic } from "zr:sync"
main() {
  q := Queue<i32>:new({ size: 1 })
  q.post(1)
  writer := clone q
  pending := async writer.post(2)
  gate := async { return 0 }
  gate.wait()
  q.close()
  stdo.line(pending.wait())
  stdo.line(q.next())
  stdo.line(q.next())
  handoff := Queue<i32>:new()
  sender := clone handoff
  blocked := async sender.post(3)
  turn := async { return 0 }
  turn.wait()
  handoff.close()
  stdo.line(blocked.wait())
  stdo.line(handoff.next())
  receiver := Queue<i32>:new()
  reader := clone receiver
  waiting := async reader.next()
  receiver.close()
  stdo.line(waiting.result())
  events := Topic<i32>:new({ size: 1 })
  left := events.view()
  right := events.view()
  events.post(4)
  publisher := clone events
  broadcast := thread publisher.post(5)
  stdo.line(left.next())
  stdo.line(left.next())
  stdo.line(right.next())
  stdo.line(right.next())
  stdo.line(broadcast.wait())
  events.close()
  stdo.line(left.next())
  stdo.line(right.next())
}`
	want := "no se puede publicar en una Queue cerrada\n1\nnil\nno se puede publicar en una Queue cerrada\nnil\nnil\n4\n5\n4\n5\nnil\nnil\nnil\n"
	syncRuntimes(t, func(t *testing.T, runtime string) {
		if got := runSyncSource(t, runtime, source); got != want {
			t.Fatalf("stdout=%q want=%q", got, want)
		}
	})
}

func TestSyncTopicDropAndYieldFailure(t *testing.T) {
	source := `import { Topic } from "zr:sync"
observe() {
  topic := Topic<i32>:new({ size: 1 })
  topic.subscribe((value) => stdo.line(value))
  topic.post(6)
}
broken(): Yield<i32> {
  defer stdo.line("limpio")
  yield 1
  raise "generador"
}
main() {
  observe()
  values := broken()
  stdo.line(values.next())
  { values.next() } rescue(e) { stdo.line(e) }
  stdo.line(values.next())
}`
	// The callback is scheduled independently; its line may precede or follow main.
	syncRuntimes(t, func(t *testing.T, runtime string) {
		out := runSyncSource(t, runtime, source)
		if strings.Count(out, "6\n") != 1 || strings.ReplaceAll(out, "6\n", "") != "1\nlimpio\ngenerador\nnil\n" {
			t.Fatalf("stdout=%q", out)
		}
	})
}

func TestSyncImportWithoutUseIsNative(t *testing.T) {
	code, err := compileSource("main.zr", `import { Queue, Topic as Events } from "zr:sync"
main() { stdo.line("native") }`, Options{})
	if err != nil {
		t.Fatal(err)
	}
	if code.NeedsTokio || strings.Contains(code.Code, "mod zr_rt") || strings.Contains(code.Code, "use crate::") {
		t.Fatalf("un import sin usos emite soporte: %s", code.Code)
	}
}

func TestSyncReentrantPayloadDisposal(t *testing.T) {
	source := `import { Queue, Topic } from "zr:sync"
struct Message { queue: Queue<Message> }
Message.[dispose]() { { queue.close() } rescue(e) {} }
struct Event { topic: Topic<Event> }
Event.[dispose]() { { topic.close() } rescue(e) {} }
main() {
  queue := Queue<Message>:new({ size: 1, preserve: "newest" })
  queue.post(Message { queue: clone queue })
  queue.post(Message { queue: clone queue })
  queue.next()
  topic := Topic<Event>:new()
  view := topic.view()
  writer := clone topic
  pending := async writer.post(Event { topic: clone writer })
  gate := async { return 0 }
  gate.wait()
  topic.close()
  stdo.line(pending.wait())
  view.close()
  stdo.line("limpio")
}`
	syncRuntimes(t, func(t *testing.T, runtime string) {
		want := "no se puede publicar en un Topic cerrado\nlimpio\n"
		if got := runSyncSource(t, runtime, source); got != want {
			t.Fatalf("stdout=%q want=%q", got, want)
		}
	})
}

func TestSyncLastTopicOwnersAcrossThreads(t *testing.T) {
	source := `import { Queue, Topic } from "zr:sync"
main() {
  for i in 0..100 {
    topic := Topic<i32>:new({ size: "unbounded" })
    topic.subscribe((value) => {})
    other := clone topic
    gate := Queue<i32>:new()
    leftGate := clone gate
    rightGate := clone gate
    left := thread { leftGate.next(); topic.post(1) }
    right := thread { rightGate.next(); other.post(2) }
    gate.post(1)
    gate.post(2)
    left.wait()
    right.wait()
  }
  stdo.line("cerrados")
}`
	syncRuntimes(t, func(t *testing.T, runtime string) {
		if got := runSyncSource(t, runtime, source); got != "cerrados\n" {
			t.Fatalf("stdout=%q", got)
		}
	})
}
