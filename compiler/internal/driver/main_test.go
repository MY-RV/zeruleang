package driver

import (
	"fmt"
	"os"
	"testing"
)

// TestMain borra al final las compilaciones que las pruebas dejaron en la VM (ver RemoveBuiltDirs).
func TestMain(m *testing.M) {
	code := m.Run()
	if err := RemoveBuiltDirs(); err != nil {
		fmt.Fprintln(os.Stderr, err)
	}
	os.Exit(code)
}
