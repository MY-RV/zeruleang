package lsp

import (
	"os"
	"path/filepath"
	"sync"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/stdlib"
)

const mathSourcePath = ir.MathModule + ".zr"

// El cliente necesita un archivo que pueda abrir para navegar a la biblioteca
// embebida, incluso cuando el ejecutable se instaló sin el árbol de fuentes.
var mathSourceFile = sync.OnceValues(func() (string, error) {
	dir, err := os.MkdirTemp("", "zer-stdlib-")
	if err != nil {
		return "", err
	}
	path := filepath.Join(dir, "math.zr")
	source, _ := stdlib.Source(ir.MathModule)
	return path, os.WriteFile(path, []byte(source), 0o444)
})

func definitionLocation(loc location) *location {
	if loc.URI == pathURI(mathSourcePath) {
		path, err := mathSourceFile()
		if err != nil {
			return nil
		}
		loc.URI = pathURI(path)
	}
	return &loc
}
