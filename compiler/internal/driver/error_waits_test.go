package driver

import (
	"context"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
	"time"
)

// main termina sin esperar. El informe debe conducir ambos mensajes
// incluso cuando el error encadenado ya pasó por un rescue.
const waitingErrorSource = `struct Fallo: Error { motivo: text }
pub Fallo.errmsg(): text {
  t := async { return 1 }
  _, err := t.wait()
  if err != nil { raise err }
  return clone this.motivo
}
main() {
  {
    defer { raise Fallo { motivo: "cierre" } }
    raise Fallo { motivo: "cuerpo" }
  } rescue(e) { raise e }
}`

func TestWaitingErrorEmission(t *testing.T) {
	for _, runtime := range []string{"std", "tokio"} {
		emission, err := compileSource("main.zr", waitingErrorSource, Options{Runtime: runtime})
		if err != nil {
			t.Fatal(err)
		}
		if emission.NeedsTokio != (runtime == "tokio") || strings.Contains(emission.Code, "async fn zr_main()") ||
			!strings.Contains(emission.Code, "fn __zr_report(&self) -> ::std::string::String { crate::zr_rt::execute(self.errmsg()) }") {
			t.Errorf("%s: reporting must drive the future outside main", runtime)
		}
	}
}

func TestWaitingErrorReport(t *testing.T) {
	mustRunner(t)
	taskRuntimes(t, func(t *testing.T, runtime string) {
		path := filepath.Join(sharedTempDir(t), "main.zr")
		if err := os.WriteFile(path, []byte(waitingErrorSource), 0o644); err != nil {
			t.Fatal(err)
		}
		cleanBuilds(t)
		bin, err := BuildWithOptions(path, false, Options{Runtime: runtime})
		if err != nil {
			t.Fatal(err)
		}
		ctx, cancel := context.WithTimeout(context.Background(), 15*time.Second)
		defer cancel()
		out, err := mustRunner(t).ExecCmd(ctx, nil, bin).CombinedOutput()
		exit, ok := err.(*exec.ExitError)
		if !ok || exit.ExitCode() != 1 || string(out) != "limitation: cierre\nprevious failure: cuerpo\n" {
			t.Fatalf("output=%q error=%v timeout=%v", out, err, ctx.Err())
		}
	})
}
