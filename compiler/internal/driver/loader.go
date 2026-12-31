package driver

import (
	"fmt"
	"os"
	"path/filepath"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/check"
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

type loadOptions struct {
	overlays  map[string]string // Tienen prioridad sobre el disco.
	keepGoing bool              // Revisar también los árboles recuperados.
	runtime   string
	// Un lector nil omite la resolución del adaptador.
	readCHeader cHeaderReader
	rustdoc     func(manifest string) rustdocReader
}

func realPath(path string) string {
	if real, err := filepath.EvalSymlinks(path); err == nil {
		return real
	}
	return path
}

func (o loadOptions) source(path, key string) (string, error) {
	if src, ok := o.overlays[path]; ok {
		return src, nil
	}
	if src, ok := o.overlays[key]; ok {
		return src, nil
	}
	data, err := os.ReadFile(path)
	return string(data), err
}

func importTarget(path, name, pkg string, cfg *projectConfig) (string, string, *projectConfig, error) {
	if strings.HasPrefix(name, "./") || strings.HasPrefix(name, "../") {
		return relativeModule(path, name, pkg, cfg)
	}
	dep, ok := cfg.Deps[name]
	if !ok {
		return "", "", nil, fmt.Errorf("unknown module %q: use a relative path starting with ./ or ../, or declare the package in deps in zerulean.comp", name)
	}
	dir, _ := filepath.Abs(filepath.Join(filepath.Dir(cfg.path), filepath.FromSlash(dep)))
	dir = realPath(dir)
	target := filepath.Join(dir, "lib.zr")
	local, err := readConfig(target)
	if err != nil {
		return "", "", nil, err
	}
	if local.path != filepath.Join(dir, "zerulean.comp") {
		local = &projectConfig{}
	}
	return target, dir, local, nil
}

// Se recorren todos los imports antes de decidir si se pasa a la fase siguiente.
func (out *Analysis) loadModules(entry string, cfg *projectConfig, opts loadOptions) (*ir.Program, cImports) {
	out.Sources = map[string]string{}
	prelude, tokens, diagnostics := loadPrelude(out.Sources)
	out.Prelude = prelude
	if out.Tokens != nil {
		out.Tokens[prelude.Path] = tokens
	}
	// El preludio va antes de los errores de configuración de la entrada.
	out.Diagnostics = append(diagnostics, out.Diagnostics...)
	preludeTypes := preludeTypeNames(prelude)
	lib := library{loaded: map[string]*syntax.File{}, sources: out.Sources, tokens: out.Tokens}
	var crates crateImports
	var headers cImports
	loaded := map[string]*syntax.File{}
	fileError := func(path string, err error) {
		out.Diagnostics = append(out.Diagnostics, syntax.Error{File: path, Pos: syntax.Pos{Line: 1, Col: 1}, Msg: err.Error()})
	}
	var load func(string, string, *projectConfig) (*syntax.File, error)
	load = func(path, pkg string, local *projectConfig) (*syntax.File, error) {
		path = filepath.Clean(path)
		abs, _ := filepath.Abs(path)
		key := realPath(abs)
		if f := loaded[key]; f != nil {
			return f, nil
		}
		src, err := opts.source(path, key)
		if err != nil {
			return nil, err
		}
		f, tokens, errs := syntax.ParseWithTokens(src, preludeTypes...)
		f.Path, f.Package = path, pkg
		loaded[key] = f // Registrar antes de seguir imports permite ciclos.
		out.Files = append(out.Files, f)
		out.Sources[path] = src
		if out.Tokens != nil {
			out.Tokens[path] = tokens
		}
		for _, e := range errs {
			e.File = path
			out.Diagnostics = append(out.Diagnostics, e)
		}
		headers.addFile(f, local)
		if err := crates.addConfig(local); err != nil {
			fileError(path, err)
		}
		for _, imp := range f.Imports {
			report := func(msg string) {
				out.Diagnostics = append(out.Diagnostics, syntax.Error{File: path, Pos: imp.Pos, Msg: msg})
			}
			switch {
			case strings.HasPrefix(imp.Path, "rust:"):
				if err := crates.add(path, local, imp); err != nil {
					report(err.Error())
				}
			case strings.HasPrefix(imp.Path, "c:"):
				// Ya se registró con las demás cabeceras del archivo.
			case strings.HasPrefix(imp.Path, "zr:"):
				if imp.Path != "zr:time" || mentionsCalendar(src) {
					imp.Target = lib.load(imp.Path, preludeTypes...)
				}
			default:
				target, targetPkg, targetCfg, err := importTarget(path, imp.Path, pkg, local)
				if err != nil {
					report(err.Error())
					continue
				}
				imp.Target, err = load(target, targetPkg, targetCfg)
				if err != nil {
					if opts.keepGoing {
						fileError(target, err)
					}
					report(fmt.Sprintf("could not import %q: %v", imp.Path, err))
				}
			}
		}
		return f, nil
	}

	rootPkg, _ := filepath.Abs(filepath.Dir(entry))
	if cfg.path != "" {
		rootPkg = filepath.Dir(cfg.path)
	}
	if _, err := load(entry, realPath(rootPkg), cfg); err != nil {
		fileError(entry, err)
	}
	out.Files = append(out.Files, lib.files...)
	out.Diagnostics = append(out.Diagnostics, lib.diagnostics...)
	cfg.Rust = crates.deps

	proceed := func() bool {
		if opts.keepGoing {
			return true
		}
		for _, d := range out.Diagnostics {
			if d.Severity != syntax.Warning {
				return false
			}
		}
		return true
	}
	if len(headers.pending) > 0 && opts.readCHeader != nil && proceed() {
		modules, ds := headers.resolve(opts.readCHeader)
		out.Files = append(out.Files, modules...)
		out.Diagnostics = append(out.Diagnostics, ds...)
	}
	if len(crates.pending) > 0 && opts.rustdoc != nil && proceed() {
		manifest := cfg.manifest(crateName(entry), manifestNeeds{tokio: cfg.adapterNeedsTokio(opts.runtime)})
		modules, ds := crates.resolve(opts.rustdoc(manifest), opts.runtime)
		out.Files = append(out.Files, modules...)
		out.Diagnostics = append(out.Diagnostics, ds...)
	}
	if !proceed() {
		return nil, headers
	}
	program, ds := check.CheckProgramWithTypes(out.Files, prelude, out.Types)
	if len(crates.pending) > 0 {
		ds = append(ds, rustRuntimeDiagnostics(program, opts.runtime)...)
	}
	out.Diagnostics = append(out.Diagnostics, ds...)
	return program, headers
}
