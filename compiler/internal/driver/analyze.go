package driver

import (
	"fmt"
	"maps"
	"path/filepath"
	"slices"

	"github.com/my-rv/zeruleang/compiler/internal/check"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

// Analysis is a source-only snapshot. Analyze never emits code or runs a toolchain.
type Analysis struct {
	Files       []*syntax.File
	Prelude     *syntax.File
	Sources     map[string]string
	Tokens      map[string][]syntax.Token   // Outer tokens for each source in this snapshot.
	Types       map[string]*check.FileTypes // Solo se llena en AnalyzeWithTypes.
	Diagnostics []syntax.Error
}

// Analyze reads entry and its imports, preferring unsaved absolute-path overlays.
func Analyze(entry string, overlays map[string]string) Analysis {
	return analyze(entry, overlays, false)
}

// AnalyzeWithTypes recoge también los tipos que usa el editor.
func AnalyzeWithTypes(entry string, overlays map[string]string) Analysis {
	return analyze(entry, overlays, true)
}

func analyze(entry string, overlays map[string]string, withTypes bool) (out Analysis) {
	compiling.Lock()
	defer compiling.Unlock()
	defer func() {
		if r := recover(); r != nil {
			out.Diagnostics = append(out.Diagnostics, syntax.Error{File: entry, Pos: syntax.Pos{Line: 1, Col: 1}, Msg: fmt.Sprintf("could not check this incomplete fragment: %v", r)})
		}
	}()
	entry, _ = filepath.Abs(entry)
	cfg, err := readConfig(entry)
	if err != nil {
		out.Diagnostics = append(out.Diagnostics, syntax.Error{File: entry, Pos: syntax.Pos{Line: 1, Col: 1}, Msg: err.Error()})
		cfg = &projectConfig{}
	}
	out.Tokens = map[string][]syntax.Token{}
	if withTypes {
		out.Types = map[string]*check.FileTypes{}
	}
	out.loadModules(entry, cfg, loadOptions{
		overlays:    editorSources(overlays),
		keepGoing:   true,
		runtime:     cfg.Runtime.Use,
		readCHeader: cachedCHeader(entry),
		rustdoc: func(manifest string) rustdocReader {
			return cachedRustdoc(entry, manifest)
		},
	})
	return out
}

// Un archivo abierto por el enlace también vale al cargar el paquete por su ruta real.
func editorSources(overlays map[string]string) map[string]string {
	sources := maps.Clone(overlays)
	for _, path := range slices.Sorted(maps.Keys(overlays)) {
		key := filepath.Join(realPath(filepath.Dir(path)), filepath.Base(path))
		if _, ok := sources[key]; !ok {
			sources[key] = overlays[path]
		}
	}
	return sources
}
