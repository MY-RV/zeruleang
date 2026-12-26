package driver

import (
	"flag"
	"fmt"
	"os"
	"strconv"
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
	// ssh admite diez sesiones por conexión con la VM; con más, las pruebas
	// reciben sus avisos mezclados con la salida del programa.
	flag.Parse()
	if n, err := strconv.Atoi(flag.Lookup("test.parallel").Value.String()); err == nil && n > 8 {
		if err := flag.Set("test.parallel", "8"); err != nil {
			panic(err)
		}
	}
	code := m.Run()
	if err := RemoveBuiltDirs(); err != nil {
		fmt.Fprintln(os.Stderr, err)
	}
	os.Exit(code)
}
