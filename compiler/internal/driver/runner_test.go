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

// sharedTempDir es como t.TempDir(), pero dentro del repo: la VM de Lima solo ve el repo.
func sharedTempDir(t *testing.T) string {
	t.Helper()
	root, err := filepath.Abs("../../../.zer-tmp")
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

// Cargo decide si recompilar por mtimes: un cambio en el programa debe verse en el binario.
func TestRebuildAfterChange(t *testing.T) {
	runner := mustRunner(t)
	path := filepath.Join(sharedTempDir(t), "main.zr")
	for _, n := range []string{"1", "2"} {
		if err := os.WriteFile(path, []byte("main() { stdo.line("+n+") }\n"), 0o644); err != nil {
			t.Fatal(err)
		}
		bin, err := BuildWithOptions(path, false, Options{Runtime: "std"})
		if err != nil {
			t.Fatal(err)
		}
		out, err := runner.ExecCmd(nil, nil, bin).Output()
		if err != nil || string(out) != n+"\n" {
			t.Fatalf("esperaba %s, salió %q (%v): binario viejo", n, out, err)
		}
	}
}
