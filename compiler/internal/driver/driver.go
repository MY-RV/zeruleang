// Package driver une las fases: leer → parsear → revisar → emitir Rust → cargo.
package driver

import (
	"bytes"
	"fmt"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"sync"
	"unicode"

	"github.com/my-rv/zeruleang/internal/backend/rust"
	"github.com/my-rv/zeruleang/internal/syntax"
	"github.com/my-rv/zeruleang/internal/zrrt"
)

// Diagnostics: errores de compilación de zerulean, ya con formato.
type Diagnostics struct{ Text string }

func (d *Diagnostics) Error() string { return d.Text }

// Options selects the internal runtime. Empty emits tokio; builds use std if no vendor exists.
type Options struct {
	Runtime string
	// Warnings receives formatted, nonblocking diagnostics; nil keeps library calls silent.
	Warnings     func(string)
	readCHeader  cHeaderReader
	readRustdoc  rustdocReader // Fixture injection for Go-only compiler tests.
	selectRunner func() (*Runner, error)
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

// Los tipos se comparten en tablas de todo el proceso (internal/ir), así que
// se compila de uno en uno. Rust, que es lo lento, corre fuera de este candado.
var compiling sync.Mutex

func compileConfigured(path, src string, options Options, cfg *projectConfig) (rust.Emission, error) {
	compiling.Lock()
	defer compiling.Unlock()
	if options.Runtime == "" {
		options.Runtime = cfg.Runtime.Use
	}
	if options.Runtime != "" && options.Runtime != "tokio" && options.Runtime != "std" {
		return rust.Emission{}, fmt.Errorf("runtime desconocido %q: usa tokio o std", options.Runtime)
	}
	if options.readCHeader == nil {
		options.readCHeader = clangHeader(path)
	}
	if options.selectRunner == nil {
		var release func()
		options.selectRunner, release = buildRunner(path)
		defer release()
	}
	var out Analysis
	p, headers := out.loadModules(path, cfg, loadOptions{
		overlays:    map[string]string{filepath.Clean(path): src},
		runtime:     options.Runtime,
		readCHeader: options.readCHeader,
		rustdoc: func(manifest string) rustdocReader {
			if options.readRustdoc != nil {
				return options.readRustdoc
			}
			docs := cargoDocs{entry: path, manifest: manifest, selectRunner: options.selectRunner}
			return docs.read
		},
	})
	var errs, warnings []syntax.Error
	for _, d := range out.Diagnostics {
		if d.Severity == syntax.Warning {
			warnings = append(warnings, d)
		} else {
			errs = append(errs, d)
		}
	}
	if options.Warnings != nil && len(warnings) > 0 {
		options.Warnings(FormatSources(out.Sources, warnings))
	}
	if len(errs) == 0 {
		cfg.cLibDirs = headers.link(p)
		return rust.EmitArtifact(p, filepath.Base(path), rust.Options{Runtime: options.Runtime}), nil
	}
	return rust.Emission{}, &Diagnostics{Text: FormatSources(out.Sources, errs)}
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
	bin, _, err := BuildProgram(path, release, options)
	return bin, err
}

// BuildProgram devuelve el ejecutable y el entorno que lo compiló.
func BuildProgram(path string, release bool, options Options) (string, *Runner, error) {
	return cargoProject(path, release, false, options)
}

// CheckWithOptions lets rustc check obligations that depend on trait implementations.
// Source-only programs finish as soon as the zerulean checker has accepted them.
func CheckWithOptions(path string, options Options) error {
	_, _, err := cargoProject(path, false, true, options)
	return err
}

// La selección es perezosa: un programa sin imports de Rust se revisa sin Cargo.
// El candado local dura hasta acabar con la documentación y el binario.
func buildRunner(entry string) (find func() (*Runner, error), release func()) {
	var unlock func()
	find = sync.OnceValues(func() (*Runner, error) {
		runner, err := FindRunner()
		if err != nil || runner.Kind != "local" {
			return runner, err
		}
		dir, err := runner.BuildDir(entry, crateName(entry))
		if err != nil {
			return nil, err
		}
		unlock, err = lockLocalBuild(dir)
		return runner, err
	})
	return find, func() {
		if unlock != nil {
			unlock()
		}
	}
}

func cargoProject(path string, release, checkOnly bool, options Options) (string, *Runner, error) {
	cfg, err := readConfig(path)
	if err != nil {
		return "", nil, err
	}
	if options.Runtime == "" {
		options.Runtime = cfg.Runtime.Use
	}
	vendor := VendorDirectory()
	if !checkOnly && options.Runtime == "" && vendor == "" && len(cfg.Rust) == 0 {
		options.Runtime = "std"
	}
	src, err := os.ReadFile(path)
	if err != nil {
		return "", nil, err
	}
	selectRunner, unlock := buildRunner(path)
	defer unlock()
	options.selectRunner = selectRunner
	outCode, err := compileConfigured(path, string(src), options, cfg)
	if err != nil {
		return "", nil, err
	}
	if checkOnly && len(cfg.Rust) == 0 {
		return "", nil, nil
	}
	runner, err := selectRunner()
	if err != nil {
		return "", nil, err
	}
	if runner.Kind == "lima" && len(cfg.Rust) > 0 && vendor == "" {
		return "", nil, fmt.Errorf("faltan los crates vendorizados: ejecuta tools/lima/vendor-deps.sh")
	}
	name := crateName(path)
	dir, err := runner.BuildDir(path, name)
	if err != nil {
		return "", nil, err
	}
	needs := manifestNeeds{
		tokio:     outCode.NeedsTokio || cfg.adapterNeedsTokio(options.Runtime),
		zrrt:      outCode.NeedsZrrt,
		zrrtTokio: outCode.NeedsTokio && outCode.UsesAsyncTasks,
		bridges:   outCode.Bridges,
	}
	toml := cfg.manifest(name, needs)
	if cfg.Name != "" {
		name = cfg.Name
	}
	if !outCode.NeedsZrrt && !outCode.NeedsTokio && len(cfg.Rust) == 0 {
		vendor = ""
	}
	if err := writeCargoProject(runner, dir, toml, vendor, outCode, cfg.cLibDirs...); err != nil {
		return "", nil, err
	}
	if err := runner.checkRustVersion(dir); err != nil {
		return "", nil, err
	}
	action := "build"
	if checkOnly {
		action = "check"
	}
	args := []string{action, "-q", "--manifest-path", filepath.Join(dir, "Cargo.toml")}
	if len(cfg.Rust) > 0 {
		args = append(args, "--message-format=json")
	}
	if vendor != "" {
		args = append(args, "--offline")
	}
	profile := "debug"
	if release {
		args = append(args, "--release")
		profile = "release"
	}
	if runner.Kind == "local" && !checkOnly && outCode.Bridges["cbridge"] != "" {
		if _, err := exec.LookPath("cc"); err != nil {
			clang, err := localCCompiler()
			if err != nil {
				return "", nil, fmt.Errorf("para enlazar las librerías de C: %w", err)
			}
			args = append(args, "--config", "build.rustflags=["+tomlString("-Clinker="+clang)+"]")
		}
	}
	cmd := runner.CargoCmd(dir, nil, args...)
	var out, stderr bytes.Buffer
	cmd.Stdout, cmd.Stderr = &out, &stderr
	if err := cmd.Run(); err != nil {
		if len(cfg.Rust) > 0 {
			return "", nil, rustBuildError(out.Bytes(), stderr.String(), outCode, err)
		}
		return "", nil, fmt.Errorf("el Rust generado no compiló (bug de zer, repórtalo):\n%s%s", stderr.String(), out.String())
	}
	return filepath.Join(dir, "target", profile, name), runner, nil
}

func writeCargoProject(runner *Runner, dir, toml, vendor string, emission rust.Emission, cLibDirs ...string) error {
	writes := map[string]string{
		filepath.Join(dir, "Cargo.toml"):     toml,
		filepath.Join(dir, "src", "main.rs"): emission.Code,
	}
	generatedDirs := addBridgeCrates(dir, writes, emission.Bridges)
	if emission.NeedsZrrt {
		runtimeDir := filepath.Join(dir, "zrrt")
		generatedDirs = append(generatedDirs, runtimeDir)
		err := fs.WalkDir(zrrt.Files, ".", func(path string, entry fs.DirEntry, err error) error {
			if err != nil || entry.IsDir() {
				return err
			}
			data, err := zrrt.Files.ReadFile(path)
			if err != nil {
				return err
			}
			writes[filepath.Join(runtimeDir, filepath.FromSlash(path))] = string(data)
			return nil
		})
		if err != nil {
			return err
		}
	}
	configPath := filepath.Join(dir, ".cargo", "config.toml")
	var removes []string
	if vendor != "" {
		writes[configPath] = vendorConfig(vendor)
	}
	if emission.Bridges["cbridge"] != "" && len(cLibDirs) > 0 {
		var flags []string
		for _, path := range cLibDirs {
			flags = append(flags, tomlString("-Lnative="+path))
		}
		writes[configPath] += "[build]\nrustflags = [" + strings.Join(flags, ", ") + "]\n"
	}
	if writes[configPath] == "" {
		removes = append(removes, configPath)
	}
	return runner.apply(writes, removes, generatedDirs...)
}

// FindCargo se conserva para los tests: falla si no hay dónde compilar Rust.
func FindCargo() (*Runner, error) { return FindRunner() }

func writeIfChanged(path, content string) error {
	return writeIfChangedIn(path, content, filepath.Dir(path))
}

func writeIfChangedIn(path, content, tempDir string) error {
	if old, err := os.ReadFile(path); err == nil && string(old) == content {
		return nil
	}
	// Archivo nuevo + rename (atómico): la VM de Lima lee el repo por un mount compartido y
	// reescribir en el mismo inode puede dejarle un tamaño viejo en caché (archivo cortado).
	tmp, err := os.CreateTemp(tempDir, "."+filepath.Base(path)+".tmp-")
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
	if err := os.Rename(tmp.Name(), path); err != nil {
		os.Remove(tmp.Name())
		return err
	}
	return nil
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
