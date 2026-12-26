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
func librarySourceFile(module, name string) func() (string, error) {
	return sync.OnceValues(func() (string, error) {
		dir, err := os.MkdirTemp("", "zer-stdlib-")
		if err != nil {
			return "", err
		}
		path := filepath.Join(dir, name)
		source, _ := stdlib.Source(module)
		return path, os.WriteFile(path, []byte(source), 0o444)
	})
}

var librarySources = map[string]func() (string, error){
	pathURI(mathSourcePath): librarySourceFile(ir.MathModule, "math.zr"),
	pathURI("zr:refs.zr"):   librarySourceFile("zr:refs", "refs.zr"),
}

func definitionLocation(loc location) *location {
	if source := librarySources[loc.URI]; source != nil {
		path, err := source()
		if err != nil {
			return nil
		}
		loc.URI = pathURI(path)
	}
	return &loc
}
