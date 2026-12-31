package main

import (
	"fmt"
	"os"
	"testing"

	"github.com/my-rv/zeruleang/compiler/internal/driver"
)

// TestMain borra al final las compilaciones que las pruebas dejaron en la VM.
func TestMain(m *testing.M) {
	code := m.Run()
	if err := driver.RemoveBuiltDirs(); err != nil {
		fmt.Fprintln(os.Stderr, err)
	}
	os.Exit(code)
}
