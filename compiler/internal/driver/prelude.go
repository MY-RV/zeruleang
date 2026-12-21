package driver

import (
	"github.com/my-rv/zeruleang/internal/syntax"
	"github.com/my-rv/zeruleang/stdlib"
)

func loadPrelude(sources map[string]string) (*syntax.File, []syntax.Token, []syntax.Error) {
	file, tokens, diagnostics := syntax.ParseWithTokens(stdlib.Box)
	file.Path, file.Package = "zr:prelude/box.zr", "zr:prelude"
	sources[file.Path] = stdlib.Box
	for i := range diagnostics {
		diagnostics[i].File = file.Path
	}
	return file, tokens, diagnostics
}

func preludeTypeNames(file *syntax.File) []string {
	var names []string
	for _, decl := range file.Structs {
		names = append(names, decl.Name, "zr."+decl.Name)
	}
	return names
}
