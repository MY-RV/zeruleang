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
	Sources     map[string]string
	Diagnostics []syntax.Error
}

// Analyze reads entry and its imports, preferring unsaved absolute-path overlays.
// Rust interop requires rustdoc/toolchain work and is deliberately not loaded here.
func Analyze(entry string, overlays map[string]string) (out Analysis) {
	defer func() {
		if r := recover(); r != nil {
			out.Diagnostics = append(out.Diagnostics, syntax.Error{File: entry, Pos: syntax.Pos{Line: 1, Col: 1}, Msg: fmt.Sprintf("no se pudo revisar este fragmento incompleto: %v", r)})
		}
	}()
	out.Sources = map[string]string{}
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
		f, errs := syntax.Parse(src)
		f.Path, f.Package = path, pkg
		loaded[key] = f
		out.Files = append(out.Files, f)
		out.Sources[path] = src
		for _, e := range errs {
			e.File = path
			out.Diagnostics = append(out.Diagnostics, e)
		}
		for _, imp := range f.Imports {
			report := func(msg string) {
				out.Diagnostics = append(out.Diagnostics, syntax.Error{File: path, Pos: imp.Pos, Msg: msg})
			}
			if strings.HasPrefix(imp.Path, "zr:") {
				continue
			}
			if strings.HasPrefix(imp.Path, "rust:") {
				report("el servidor no carga interop Rust: comprueba este import con zer check")
				continue
			}
			target, targetPkg, targetCfg := "", pkg, cfg
			if strings.HasPrefix(imp.Path, "./") || strings.HasPrefix(imp.Path, "../") {
				target = filepath.Join(filepath.Dir(path), filepath.FromSlash(imp.Path))
				if !strings.HasSuffix(target, ".zr") {
					target += ".zr"
				}
			} else if dep, ok := cfg.Deps[imp.Path]; ok && dep.Path != "" {
				dir, _ := filepath.Abs(filepath.Join(filepath.Dir(cfg.path), filepath.FromSlash(dep.Path)))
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
				report("el import necesita una ruta relativa: usa ./ o ../, o declara el paquete en deps de zerulean.comp")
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
	load(entry, pkg, cfg)
	// The checker accepts recovered ASTs, so valid portions still receive diagnostics.
	_, diagnostics := check.CheckProgram(out.Files)
	for _, d := range diagnostics {
		if cfg.Checks["orphanTasks"] == "error" && d.Severity == syntax.Warning && strings.Contains(d.Msg, "tarea huérfana") {
			d.Severity = ""
		}
		out.Diagnostics = append(out.Diagnostics, d)
	}
	return out
}
