package driver

import (
	"os"
	"path/filepath"
	"testing"
)

// mustRunner devuelve el runner de pruebas; las pruebas que ejecutan Rust ya se saltan antes
// si no hay dónde compilar (FindCargo).
func mustRunner(t *testing.T) *Runner {
	t.Helper()
	r, err := FindRunner()
	if err != nil {
		t.Skip(err)
	}
	return r
}

// sharedTempDir es como sharedTempDir(t), pero dentro del repo: la VM de Lima solo ve el repo.
func sharedTempDir(t *testing.T) string {
	t.Helper()
	root, err := filepath.Abs("../../.zer-tmp")
	if err != nil {
		t.Fatal(err)
	}
	if err := os.MkdirAll(root, 0o755); err != nil {
		t.Fatal(err)
	}
	dir, err := os.MkdirTemp(root, "t-")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { os.RemoveAll(dir) })
	return dir
}
