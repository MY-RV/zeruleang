package driver

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// La selección del runtime se puede comprobar también donde no hay Cargo.
func TestCancelRuntimeSelection(t *testing.T) {
	for _, runtime := range []string{"std", "tokio"} {
		for _, name := range []string{"cancel_block", "cancel_token", "cancel_wait", "cancel_stress", "cancel_lock"} {
			t.Run(runtime+"/"+name, func(t *testing.T) {
				path := filepath.Join(root, "concurrency", name+".zr")
				source, err := os.ReadFile(path)
				if err != nil {
					t.Fatal(err)
				}
				out, err := compileSource(path, string(source), Options{Runtime: runtime})
				if err != nil {
					t.Fatal(err)
				}
				if !out.NeedsZrrt || !strings.Contains(out.Code, "::zrrt::cancel::CancelToken") || strings.Contains(out.Code, "use crate::CancelToken") {
					t.Fatal("CancelToken debe resolverse en zrrt")
				}
				if out.NeedsTokio != (runtime == "tokio" && name != "cancel_block") {
					t.Fatalf("selección de Tokio inesperada: %v", out.NeedsTokio)
				}
				if name == "cancel_stress" && strings.Contains(out.Code, "struct Timer") {
					t.Fatal("cancel sin timeout no necesita un temporizador")
				}
			})
		}
	}
}
