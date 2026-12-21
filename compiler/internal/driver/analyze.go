package driver

import (
	"fmt"
	"os"
	"path/filepath"
	"strings"

	"github.com/my-rv/zeruleang/internal/check"
	"github.com/my-rv/zeruleang/internal/syntax"
)

// Analysis is a source-only snapshot. Analyze never emits code or runs a toolchain.
type Analysis struct {
	Files       []*syntax.File
	Prelude     *syntax.File
	Sources     map[string]string
	Tokens      map[string][]syntax.Token // Outer tokens for each source in this snapshot.
	Diagnostics []syntax.Error
}

// Analyze reads entry and its imports, preferring unsaved absolute-path overlays.
func Analyze(entry string, overlays map[string]string) (out Analysis) {
	defer func() {
		if r := recover(); r != nil {
			out.Diagnostics = append(out.Diagnostics, syntax.Error{File: entry, Pos: syntax.Pos{Line: 1, Col: 1}, Msg: fmt.Sprintf("no se pudo revisar este fragmento incompleto: %v", r)})
		}
	}()
	out.Sources = map[string]string{}
	out.Tokens = map[string][]syntax.Token{}
	prelude, tokens, preludeDiagnostics := loadPrelude(out.Sources)
	out.Prelude = prelude
	out.Tokens[prelude.Path] = tokens
	out.Diagnostics = append(out.Diagnostics, preludeDiagnostics...)
	preludeTypes := preludeTypeNames(prelude)
	lib := library{loaded: map[string]*syntax.File{}, sources: out.Sources, tokens: out.Tokens}
	var crates crateImports
	var headers cImports
	loaded := map[string]*syntax.File{}
	var load func(string, string, *projectConfig) *syntax.File
	load = func(path, pkg string, cfg *projectConfig) *syntax.File {
		path, _ = filepath.Abs(path)
		path = filepath.Clean(path)
		key := path
		if real, err := filepath.EvalSymlinks(path); err == nil {
			key = real
		}
		if f := loaded[key]; f != nil {
			return f
		}
		src, ok := overlays[path]
		if !ok {
			src, ok = overlays[key]
		}
		if !ok {
			data, err := os.ReadFile(path)
			if err != nil {
				out.Diagnostics = append(out.Diagnostics, syntax.Error{File: path, Pos: syntax.Pos{Line: 1, Col: 1}, Msg: err.Error()})
				return nil
			}
			src = string(data)
		}
		f, tokens, errs := syntax.ParseWithTokens(src, preludeTypes...)
		f.Path, f.Package = path, pkg
		loaded[key] = f
		out.Files = append(out.Files, f)
		out.Sources[path] = src
		out.Tokens[path] = tokens
		for _, e := range errs {
			e.File = path
			out.Diagnostics = append(out.Diagnostics, e)
		}
		headers.addFile(f, cfg)
		if err := crates.addConfig(cfg); err != nil {
			out.Diagnostics = append(out.Diagnostics, syntax.Error{File: path, Pos: syntax.Pos{Line: 1, Col: 1}, Msg: err.Error()})
		}
		for _, imp := range f.Imports {
			report := func(msg string) {
				out.Diagnostics = append(out.Diagnostics, syntax.Error{File: path, Pos: imp.Pos, Msg: msg})
			}
			if strings.HasPrefix(imp.Path, "rust:") {
				if err := crates.add(path, cfg, imp); err != nil {
					report(err.Error())
				}
				continue
			}
			if strings.HasPrefix(imp.Path, "c:") {
				continue
			}
			if strings.HasPrefix(imp.Path, "zr:") {
				imp.Target = lib.load(imp.Path, preludeTypes...)
				continue
			}
			target, targetPkg, targetCfg := "", pkg, cfg
			if strings.HasPrefix(imp.Path, "./") || strings.HasPrefix(imp.Path, "../") {
				var err error
				target, targetPkg, targetCfg, err = relativeModule(path, imp.Path, pkg, cfg)
				if err != nil {
					report(err.Error())
					continue
				}
			} else if dep, ok := cfg.Deps[imp.Path]; ok {
				dir, _ := filepath.Abs(filepath.Join(filepath.Dir(cfg.path), filepath.FromSlash(dep)))
				target, targetPkg = filepath.Join(dir, "lib.zr"), dir
				var err error
				targetCfg, err = readConfig(target)
				if err != nil {
					report(err.Error())
					continue
				}
				if targetCfg.path != filepath.Join(dir, "zerulean.comp") {
					targetCfg = &projectConfig{}
				}
			} else {
				report(fmt.Sprintf("módulo desconocido %q: usa una ruta relativa con ./ o ../, o declara el paquete en deps de zerulean.comp", imp.Path))
				continue
			}
			before := len(out.Diagnostics)
			imp.Target = load(target, targetPkg, targetCfg)
			if imp.Target == nil && len(out.Diagnostics) > before {
				report(fmt.Sprintf("no se pudo importar %q: %s", imp.Path, out.Diagnostics[before].Msg))
			}
		}
		return f
	}
	entry, _ = filepath.Abs(entry)
	cfg, err := readConfig(entry)
	if err != nil {
		out.Diagnostics = append(out.Diagnostics, syntax.Error{File: entry, Pos: syntax.Pos{Line: 1, Col: 1}, Msg: err.Error()})
		cfg = &projectConfig{}
	}
	pkg := filepath.Dir(entry)
	if cfg.path != "" {
		pkg = filepath.Dir(cfg.path)
	}
	if real, err := filepath.EvalSymlinks(pkg); err == nil {
		pkg = real
	}
	load(entry, pkg, cfg)
	out.Files = append(out.Files, lib.files...)
	out.Diagnostics = append(out.Diagnostics, lib.diagnostics...)
	cfg.Rust = crates.deps
	if len(headers.pending) > 0 {
		modules, ds := headers.resolve(cachedCHeader(entry))
		out.Files = append(out.Files, modules...)
		out.Diagnostics = append(out.Diagnostics, ds...)
	}
	if len(crates.pending) > 0 {
		manifest := cfg.manifest(crateName(entry), manifestNeeds{tokio: cfg.adapterNeedsTokio(cfg.Runtime.Use)})
		modules, ds := crates.resolve(cachedRustdoc(entry, manifest), cfg.Runtime.Use)
		out.Files = append(out.Files, modules...)
		out.Diagnostics = append(out.Diagnostics, ds...)
	}
	// The checker accepts recovered ASTs, so valid portions still receive diagnostics.
	program, diagnostics := check.CheckProgramWithPrelude(out.Files, prelude)
	if len(crates.pending) > 0 {
		diagnostics = append(diagnostics, rustRuntimeDiagnostics(program, cfg.Runtime.Use)...)
	}
	out.Diagnostics = append(out.Diagnostics, diagnostics...)
	return out
}
