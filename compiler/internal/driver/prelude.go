package driver

import (
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/syntax"
	"github.com/my-rv/zeruleang/compiler/stdlib"
)

// Una sola copia de cada módulo por compilación, también en el editor.
type library struct {
	files       []*syntax.File
	sources     map[string]string
	tokens      map[string][]syntax.Token
	diagnostics []syntax.Error
	loaded      map[string]*syntax.File
}

func (lib *library) load(module string, types ...string) *syntax.File {
	if f := lib.loaded[module]; f != nil {
		return f
	}
	source, ok := stdlib.Source(module)
	if !ok || module == "zr:box" || module == "zr:refs" {
		return nil
	}
	file, tokens, diagnostics := parseLibrary(source, module+".zr", module, types...)
	lib.loaded[module] = file
	lib.files = append(lib.files, file)
	lib.sources[file.Path] = source
	if lib.tokens != nil {
		lib.tokens[file.Path] = tokens
	}
	lib.diagnostics = append(lib.diagnostics, diagnostics...)
	for _, imp := range file.Imports {
		imp.Target = lib.load(imp.Path, types...)
	}
	return file
}

// Los tipos de zr:time son nativos. Su parte escrita en zerulean solo hace falta
// si el archivo la nombra.
func mentionsCalendar(source string) bool {
	return strings.Contains(source, "eekday") || strings.Contains(source, "DateWalker")
}

func loadPrelude(sources map[string]string) (*syntax.File, []syntax.Token, []syntax.Error) {
	source, _ := stdlib.Source("zr:box")
	refs, _ := stdlib.Source("zr:refs")
	source += "\n" + refs
	sources["zr:prelude/box.zr"] = source
	return parseLibrary(source, "zr:prelude/box.zr", "zr:prelude")
}

func parseLibrary(source, path, pkg string, types ...string) (*syntax.File, []syntax.Token, []syntax.Error) {
	file, tokens, diagnostics := syntax.ParseWithTokens(source, types...)
	file.Path, file.Package = path, pkg
	for i := range diagnostics {
		diagnostics[i].File = file.Path
	}
	return file, tokens, diagnostics
}

func preludeTypeNames(file *syntax.File) []string {
	var names []string
	for _, decl := range file.Structs {
		if stdlib.ModuleOf(decl.Name) == "" {
			names = append(names, decl.Name)
		}
	}
	return names
}
