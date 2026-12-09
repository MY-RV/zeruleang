// Package driver une las fases: leer → parsear → revisar → emitir Rust → cargo.
package driver

import (
	"bytes"
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"unicode"

	"github.com/my-rv/zeruleang/internal/backend/rust"
	"github.com/my-rv/zeruleang/internal/check"
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

// Diagnostics: errores de compilación de zerulean, ya con formato.
type Diagnostics struct{ Text string }

func (d *Diagnostics) Error() string { return d.Text }

// Options selects the internal runtime. Empty emits tokio; builds use std if no vendor exists.
type Options struct {
	Runtime string
	// Warnings receives formatted, nonblocking diagnostics; nil keeps library calls silent.
	Warnings func(string)
}

// Compile lee el módulo de entrada y sus imports transitivos.
func Compile(path string) (string, error) { return CompileWithOptions(path, Options{}) }
func CompileWithOptions(path string, options Options) (string, error) {
	src, err := os.ReadFile(path)
	if err != nil {
		return "", err
	}
	return CompileSourceWithOptions(path, string(src), options)
}

// CompileSource compila src como entrada; los imports se leen junto a path.
func CompileSource(path, src string) (string, error) {
	return CompileSourceWithOptions(path, src, Options{})
}
func CompileSourceWithOptions(path, src string, options Options) (string, error) {
	out, err := compileSource(path, src, options)
	return out.Code, err
}
func compileSource(path, src string, options Options) (rust.Emission, error) {
	cfg, configErr := readConfig(path)
	if configErr != nil {
		return rust.Emission{}, configErr
	}
	return compileConfigured(path, src, options, cfg)
}
func compileConfigured(path, src string, options Options, cfg *projectConfig) (rust.Emission, error) {
	if options.Runtime == "" {
		options.Runtime = cfg.Runtime.Use
	}
	libraries := map[string]*rust.Library{}
	externals := map[string]*ir.ExternalModule{}
	var libraryList []*rust.Library
	if options.Runtime != "" && options.Runtime != "tokio" && options.Runtime != "std" {
		return rust.Emission{}, fmt.Errorf("runtime desconocido %q: usa tokio o std", options.Runtime)
	}
	var files []*syntax.File
	sources := map[string]string{}
	loaded := map[string]*syntax.File{}
	var errs []syntax.Error
	pathEntry := path
	type externalImport struct {
		path string
		imp  *syntax.ImportDecl
	}
	var pending []externalImport
	configs := map[string]*projectConfig{cfg.path: cfg}
	var load func(string, string, string, *projectConfig) *syntax.File
	load = func(path, src, pkg string, local *projectConfig) *syntax.File {
		path = filepath.Clean(path)
		key, _ := filepath.Abs(path)
		if real, err := filepath.EvalSymlinks(key); err == nil {
			key = real
		}
		if f := loaded[key]; f != nil {
			return f
		}
		f, parseErrs := syntax.Parse(src)
		f.Path, f.Package = path, pkg
		loaded[key] = f // Registrar antes de seguir imports permite ciclos.
		files = append(files, f)
		sources[path] = src
		for _, e := range parseErrs {
			e.File = path
			errs = append(errs, e)
		}
		for _, imp := range f.Imports {
			report := func(msg string) { errs = append(errs, syntax.Error{File: path, Pos: imp.Pos, Msg: msg}) }
			if strings.HasPrefix(imp.Path, "rust:") {
				crate := strings.Split(strings.TrimPrefix(imp.Path, "rust:"), "/")[0]
				if crate != "std" && local.Deps["rust:"+crate].Version == "" {
					report("crate " + crate + " no declarado: agrégalo a deps en zerulean.comp")
				} else {
					pending = append(pending, externalImport{path, imp})
				}
				continue
			}
			if strings.HasPrefix(imp.Path, "zr:") {
				continue
			}
			target, targetPkg, targetConfig := "", pkg, local
			if strings.HasPrefix(imp.Path, "./") || strings.HasPrefix(imp.Path, "../") {
				target = filepath.Join(filepath.Dir(path), filepath.FromSlash(imp.Path))
				if !strings.HasSuffix(target, ".zr") {
					target += ".zr"
				}
			} else if dep, ok := local.Deps[imp.Path]; ok && dep.Path != "" {
				dir, _ := filepath.Abs(filepath.Join(filepath.Dir(local.path), filepath.FromSlash(dep.Path)))
				if real, err := filepath.EvalSymlinks(dir); err == nil {
					dir = real
				}
				target, targetPkg = filepath.Join(dir, "lib.zr"), dir
				var err error
				targetConfig, err = readConfig(target)
				if err != nil {
					report(err.Error())
					continue
				}
				if targetConfig.path != filepath.Join(dir, "zerulean.comp") {
					targetConfig = &projectConfig{}
				}
				if targetConfig.path != "" {
					configs[targetConfig.path] = targetConfig
				}
			} else {
				report("el import necesita una ruta relativa: usa ./ o ../, o declara el paquete en deps de zerulean.comp")
				continue
			}

			targetKey, _ := filepath.Abs(target)
			if real, err := filepath.EvalSymlinks(targetKey); err == nil {
				targetKey = real
			}
			if prior := loaded[targetKey]; prior != nil {
				imp.Target = prior
				continue
			}
			data, err := os.ReadFile(target)
			if err != nil {
				report(fmt.Sprintf("no se pudo importar %q: %v", imp.Path, err))
				continue
			}
			imp.Target = load(target, string(data), targetPkg, targetConfig)
		}
		return f
	}
	rootPkg, _ := filepath.Abs(filepath.Dir(path))
	if cfg.path != "" {
		rootPkg = filepath.Dir(cfg.path)
	}
	load(path, src, rootPkg, cfg)
	if len(errs) == 0 {
		merged := map[string]dependency{}
		for _, config := range configs {
			for name, dep := range config.Deps {
				if !strings.HasPrefix(name, "rust:") {
					continue
				}
				if old, ok := merged[name]; ok {
					if old.Version != dep.Version {
						return rust.Emission{}, fmt.Errorf("todavía no: versiones distintas de %s entre paquetes; usa la misma versión", name)
					}
					dep.Features = append(append([]string(nil), old.Features...), dep.Features...)
					if old.DefaultFeatures == nil || *old.DefaultFeatures || dep.DefaultFeatures == nil || *dep.DefaultFeatures {
						dep.DefaultFeatures = nil
					}
				}
				merged[name] = dep
			}
		}
		cfg.Deps = merged
		loader := &libraryLoader{entry: pathEntry, cfg: cfg, libraries: map[string]*rust.Library{}, active: map[string]bool{}}
		for _, request := range pending {
			imp := request.imp
			if libraries[imp.Path] != nil {
				continue
			}
			lib, err := loader.load(strings.TrimPrefix(imp.Path, "rust:"))
			if err != nil {
				errs = append(errs, syntax.Error{File: request.path, Pos: imp.Pos, Msg: err.Error()})
				continue
			}
			libraries[imp.Path], externals[imp.Path] = lib, lib.Module
			libraryList = append(libraryList, lib)
		}
	}
	if len(errs) == 0 {
		var p *ir.Program
		p, errs = check.CheckProgramWithExternals(files, externals)
		var failures []syntax.Error
		var warnings []syntax.Error
		for _, diagnostic := range errs {
			if diagnostic.Severity == syntax.Warning && cfg.Checks["orphanTasks"] == "error" && strings.Contains(diagnostic.Msg, "tarea huérfana") {
				diagnostic.Severity = ""
			}
			if diagnostic.Severity == syntax.Warning && cfg.Checks["implicitClone"] == "error" && strings.Contains(diagnostic.Msg, " se clona ") {
				diagnostic.Severity = ""
			}
			if diagnostic.Severity == syntax.Warning {
				warnings = append(warnings, diagnostic)
			} else {
				failures = append(failures, diagnostic)
			}
		}
		if options.Warnings != nil && len(warnings) > 0 {
			options.Warnings(FormatSources(sources, warnings))
		}
		errs = failures
		if len(errs) == 0 {
			out := rust.EmitArtifact(p, filepath.Base(path), rust.Options{Runtime: options.Runtime, Libraries: libraryList})
			if len(libraryList) > 0 {
				if err := checkExternal(path, out, cfg, sources); err != nil {
					return rust.Emission{}, err
				}
			}
			return out, nil
		}
	}
	return rust.Emission{}, &Diagnostics{Text: FormatSources(sources, errs)}
}

// Format conserva el formato de diagnósticos de un único archivo.
func Format(path, src string, errs []syntax.Error) string {
	located := append([]syntax.Error(nil), errs...)
	for i := range located {
		if located[i].File == "" {
			located[i].File = path
		}
	}
	return FormatSources(map[string]string{path: src}, located)
}

// FormatSources imprime cada error con su archivo, línea de origen y marca.
func FormatSources(sources map[string]string, errs []syntax.Error) string {
	var b strings.Builder
	for _, e := range errs {
		lines := strings.Split(sources[e.File], "\n")
		severity := string(e.Severity)
		if severity == "" {
			severity = "error"
		}
		fmt.Fprintf(&b, "%s:%d:%d: %s: %s\n", e.File, e.Pos.Line, e.Pos.Col, severity, e.Msg)
		if e.Pos.Line >= 1 && e.Pos.Line <= len(lines) {
			l := strings.ReplaceAll(lines[e.Pos.Line-1], "\t", " ")
			fmt.Fprintf(&b, "    %s\n", l)
			col := e.Pos.Col - 1
			if col < 0 {
				col = 0
			}
			if col > len(l) {
				col = len(l)
			}
			fmt.Fprintf(&b, "    %s^\n", strings.Repeat(" ", col))
		}
	}
	return b.String()
}

// crateName deriva un nombre válido para cargo a partir del archivo.
func crateName(path string) string {
	base := strings.TrimSuffix(filepath.Base(path), filepath.Ext(path))
	var b strings.Builder
	for _, r := range strings.ToLower(base) {
		if r < 128 && (unicode.IsLetter(r) || unicode.IsDigit(r)) {
			b.WriteRune(r)
		} else {
			b.WriteByte('_')
		}
	}
	n := b.String()
	if n == "" || unicode.IsDigit(rune(n[0])) {
		n = "zr_" + n
	}
	return n
}

// Build compila path a un ejecutable y devuelve su ruta. release = optimizado.
func Build(path string, release bool) (string, error) {
	return BuildWithOptions(path, release, Options{})
}
func BuildWithOptions(path string, release bool, options Options) (string, error) {
	cfg, err := readConfig(path)
	if err != nil {
		return "", err
	}
	if options.Runtime == "" {
		options.Runtime = cfg.Runtime.Use
	}
	vendor := VendorDirectory()
	if options.Runtime == "" && vendor == "" {
		options.Runtime = "std"
	}
	src, err := os.ReadFile(path)
	if err != nil {
		return "", err
	}
	outCode, err := compileConfigured(path, string(src), options, cfg)
	code := outCode.Code
	if err != nil {
		return "", err
	}
	runner, err := FindRunner()
	if err != nil {
		return "", err
	}
	abs, err := filepath.Abs(path)
	if err != nil {
		return "", err
	}
	name := crateName(path)
	dir, err := runner.BuildDir(abs, name)
	if err != nil {
		return "", err
	}
	toml := cfg.manifest(name, outCode.NeedsTokio, outCode.NeedsTokioSync)
	if cfg.Name != "" {
		name = cfg.Name
	}
	configPath := filepath.Join(dir, ".cargo", "config.toml")
	writes := map[string]string{
		filepath.Join(dir, "Cargo.toml"):     toml,
		filepath.Join(dir, "src", "main.rs"): code,
	}
	var removes []string
	if (outCode.NeedsTokio || len(cfg.Deps) > 0) && vendor != "" {
		writes[configPath] = "[source.crates-io]\nreplace-with = \"vendored-sources\"\n\n[source.vendored-sources]\ndirectory = " + tomlString(vendor) + "\n"
	} else {
		removes = append(removes, configPath)
	}
	if err := runner.Apply(writes, removes); err != nil {
		return "", err
	}
	args := []string{"build", "-q", "--manifest-path", filepath.Join(dir, "Cargo.toml")}
	if (outCode.NeedsTokio || len(cfg.Deps) > 0) && vendor != "" {
		args = append(args, "--offline")
	}
	profile := "debug"
	if release {
		args = append(args, "--release")
		profile = "release"
	}
	cmd := runner.CargoCmd(dir, nil, args...)
	var out bytes.Buffer
	cmd.Stdout, cmd.Stderr = &out, &out
	if err := cmd.Run(); err != nil {
		return "", fmt.Errorf("el Rust generado no compiló (bug de zer, repórtalo):\n%s", out.String())
	}
	return filepath.Join(dir, "target", profile, name), nil
}

// FindCargo se conserva para los tests: falla si no hay dónde compilar Rust.
func FindCargo() (*Runner, error) { return FindRunner() }

func writeIfChanged(path, content string) error {
	if old, err := os.ReadFile(path); err == nil && string(old) == content {
		return nil
	}
	// Archivo nuevo + rename (atómico): la VM de Lima lee el repo por un mount compartido y
	// reescribir en el mismo inode puede dejarle un tamaño viejo en caché (archivo cortado).
	tmp, err := os.CreateTemp(filepath.Dir(path), "."+filepath.Base(path)+".tmp-")
	if err != nil {
		return err
	}
	if _, err := tmp.WriteString(content); err != nil {
		tmp.Close()
		os.Remove(tmp.Name())
		return err
	}
	if err := tmp.Close(); err != nil {
		os.Remove(tmp.Name())
		return err
	}
	if err := os.Chmod(tmp.Name(), 0o644); err != nil {
		os.Remove(tmp.Name())
		return err
	}
	return os.Rename(tmp.Name(), path)
}

// VendorDirectory is a read-only source cache, never an installation destination.
func VendorDirectory() string {
	dir, explicit := os.LookupEnv("ZERULEAN_VENDOR")
	if !explicit {
		home, err := os.UserHomeDir()
		if err != nil {
			return ""
		}
		dir = filepath.Join(home, ".cache", "zerulean", "vendor")
	}
	if dir == "" {
		return ""
	}
	absolute, err := filepath.Abs(dir)
	if err != nil {
		return ""
	}
	if info, err := os.Stat(absolute); err != nil || !info.IsDir() {
		return ""
	}
	return absolute
}
func tomlString(s string) string {
	var out strings.Builder
	out.WriteByte('"')
	for _, r := range s {
		switch r {
		case '\\':
			out.WriteString(`\\`)
		case '"':
			out.WriteString(`\"`)
		case '\n':
			out.WriteString(`\n`)
		case '\r':
			out.WriteString(`\r`)
		case '\t':
			out.WriteString(`\t`)
		default:
			if r < 0x20 || r == 0x7f {
				fmt.Fprintf(&out, `\u%04X`, r)
			} else {
				out.WriteRune(r)
			}
		}
	}
	out.WriteByte('"')
	return out.String()
}
