package driver

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestCancellationRuntimes(t *testing.T) {
	syncRuntimes(t, func(t *testing.T, runtime string) {
		for _, name := range []string{"time", "cancel_token", "cancel_timeout", "cancel_waits", "tasks_any", "sync_ref_keys"} {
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

func TestTimeAndUnusedTokenImportsAreNative(t *testing.T) {
	for _, source := range []string{
		`import { Duration, Instant } from "zr:time"
import { CancelToken } from "zr:sync"
main() { stdo.line("native") }`,
		`import { Duration, Instant } from "zr:time"
main() { start := Instant:now(); elapsed := start.elapsed(); stdo.line(Duration:seconds(1)) }`,
	} {
		code, err := compileSource("main.zr", source, Options{})
		if err != nil {
			t.Fatal(err)
		}
		if code.NeedsTokio || strings.Contains(code.Code, "mod zr_rt") {
			t.Fatalf("native time unexpectedly needs runtime: %s", code.Code)
		}
	}
}
