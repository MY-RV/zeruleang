package driver

import (
	"fmt"
	"os"
	"testing"
)

// cleanBuilds borra lo compilado en cuanto acaba la prueba que lo usó. Con
// cientos de programas, dejarlo todo para el final llena el disco de la VM.
// Borra las de todos: una prueba en paralelo usa cleanBuild.
func cleanBuilds(t *testing.T) {
	t.Helper()
	t.Cleanup(func() {
		if err := RemoveBuiltDirs(); err != nil {
			t.Error(err)
		}
	})
}

// cleanBuild borra al acabar solo lo que compiló esta prueba.
func cleanBuild(t *testing.T, binary string) {
	t.Helper()
	t.Cleanup(func() {
		if err := removeBuild(binary); err != nil {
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
