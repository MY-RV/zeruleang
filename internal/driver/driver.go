// Package driver une las fases: leer → parsear → revisar → emitir Rust → cargo.
package driver

import (
	"bytes"
	"errors"
	"fmt"
	"os"
	"os/exec"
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
	if options.Runtime != "" && options.Runtime != "tokio" && options.Runtime != "std" {
		return rust.Emission{}, fmt.Errorf("runtime desconocido %q: usa tokio o std", options.Runtime)
	}
	var files []*syntax.File
	sources := map[string]string{}
	loaded := map[string]*syntax.File{}
	var errs []syntax.Error
	var load func(string, string) *syntax.File
	load = func(path, src string) *syntax.File {
		path = filepath.Clean(path)
		key, _ := filepath.Abs(path)
		if real, err := filepath.EvalSymlinks(key); err == nil {
			key = real
		}
		if f := loaded[key]; f != nil {
			return f
		}
		f, parseErrs := syntax.Parse(src)
		f.Path = path
		loaded[key] = f // Registrar antes de seguir imports permite ciclos.
		files = append(files, f)
		sources[path] = src
		for _, e := range parseErrs {
			e.File = path
			errs = append(errs, e)
		}
		for _, imp := range f.Imports {
			report := func(msg string) { errs = append(errs, syntax.Error{File: path, Pos: imp.Pos, Msg: msg}) }
			if strings.HasPrefix(imp.Path, "zr:") {
				report("todavía no: librería estándar (" + imp.Path + ")")
				continue
			}
			if !strings.HasPrefix(imp.Path, "./") && !strings.HasPrefix(imp.Path, "../") {
				report("el import necesita una ruta relativa: usa ./ o ../")
				continue
			}
			target := filepath.Join(filepath.Dir(path), filepath.FromSlash(imp.Path))
			if !strings.HasSuffix(target, ".zr") {
				target += ".zr"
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
			imp.Target = load(target, string(data))
		}
		return f
	}
	load(path, src)
	if len(errs) == 0 {
		var p *ir.Program
		p, errs = check.CheckProgram(files)
		var failures []syntax.Error
		var warnings []syntax.Error
		for _, diagnostic := range errs {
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
			return rust.EmitArtifact(p, filepath.Base(path), rust.Options{Runtime: options.Runtime}), nil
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
	vendor := VendorDirectory()
	if options.Runtime == "" && vendor == "" {
		options.Runtime = "std"
	}
	src, err := os.ReadFile(path)
	if err != nil {
		return "", err
	}
	outCode, err := compileSource(path, string(src), options)
	code := outCode.Code
	if err != nil {
		return "", err
	}
	cargo, err := FindCargo()
	if err != nil {
		return "", err
	}
	abs, err := filepath.Abs(path)
	if err != nil {
		return "", err
	}
	name := crateName(path)
	dir := filepath.Join(filepath.Dir(abs), ".zer", name)
	if err := os.MkdirAll(filepath.Join(dir, "src"), 0o755); err != nil {
		return "", err
	}
	// overflow revisado también en builds optimizados (decisions: overflow checked).
	toml := fmt.Sprintf(`[package]
name = %q
version = "0.0.0"
edition = "2021"

[profile.release]
overflow-checks = true
`, name)
	if outCode.NeedsTokio {
		toml += "\n[dependencies]\ntokio = { version = \"1\", features = [\"rt\"] }\n"
	}
	if err := writeIfChanged(filepath.Join(dir, "Cargo.toml"), toml); err != nil {
		return "", err
	}
	if err := writeIfChanged(filepath.Join(dir, "src", "main.rs"), code); err != nil {
		return "", err
	}
	configPath := filepath.Join(dir, ".cargo", "config.toml")
	if outCode.NeedsTokio && vendor != "" {
		if err := os.MkdirAll(filepath.Dir(configPath), 0o755); err != nil {
			return "", err
		}
		config := "[source.crates-io]\nreplace-with = \"vendored-sources\"\n\n[source.vendored-sources]\ndirectory = " + tomlString(vendor) + "\n"
		if err := writeIfChanged(configPath, config); err != nil {
			return "", err
		}
	} else if err := os.Remove(configPath); err != nil && !os.IsNotExist(err) {
		return "", err
	}
	args := []string{"build", "-q", "--manifest-path", filepath.Join(dir, "Cargo.toml")}
	if outCode.NeedsTokio && vendor != "" {
		args = append(args, "--offline")
	}
	profile := "debug"
	if release {
		args = append(args, "--release")
		profile = "release"
	}
	cmd := exec.Command(cargo, args...)
	cmd.Dir = dir
	// rustc vive junto a cargo; si cargo no venía del PATH, rustc tampoco.
	cmd.Env = append(os.Environ(), "PATH="+filepath.Dir(cargo)+string(os.PathListSeparator)+os.Getenv("PATH"))
	var out bytes.Buffer
	cmd.Stdout, cmd.Stderr = &out, &out
	if err := cmd.Run(); err != nil {
		return "", fmt.Errorf("el Rust generado no compiló (bug de zer, repórtalo):\n%s", out.String())
	}
	return filepath.Join(dir, "target", profile, name), nil
}

// FindCargo busca cargo en el PATH y, si no está, donde lo dejan rustup de Homebrew
// (keg-only) o el instalador oficial.
func FindCargo() (string, error) {
	if p, err := exec.LookPath("cargo"); err == nil {
		return p, nil
	}
	home, _ := os.UserHomeDir()
	for _, p := range []string{"/opt/homebrew/opt/rustup/bin/cargo", "/usr/local/opt/rustup/bin/cargo", filepath.Join(home, ".cargo", "bin", "cargo")} {
		if _, err := os.Stat(p); err == nil {
			return p, nil
		}
	}
	return "", errors.New("no encuentro cargo: zerulean v0 compila a Rust. Instálalo: brew install rustup && rustup toolchain install stable --profile minimal && rustup default stable (ver README)")
}

func writeIfChanged(path, content string) error {
	if old, err := os.ReadFile(path); err == nil && string(old) == content {
		return nil
	}
	return os.WriteFile(path, []byte(content), 0o644)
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
