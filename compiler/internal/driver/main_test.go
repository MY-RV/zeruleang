package driver

import (
	"fmt"
	"os"
	"testing"
)

// cleanBuilds borra lo compilado en cuanto acaba la prueba que lo usó. Con
// cientos de programas, dejarlo todo para el final llena el disco de la VM.
// Vale porque las pruebas no corren en paralelo.
func cleanBuilds(t *testing.T) {
	t.Helper()
	t.Cleanup(func() {
		if err := RemoveBuiltDirs(); err != nil {
			t.Error(err)
		}
	})
}

// TestMain borra al final las otras compilaciones que las pruebas dejaron en la VM (ver RemoveBuiltDirs).
func TestMain(m *testing.M) {
	code := m.Run()
	if err := RemoveBuiltDirs(); err != nil {
		fmt.Fprintln(os.Stderr, err)
	}
	os.Exit(code)
}
