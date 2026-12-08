package driver

import (
	"bytes"
	"crypto/sha256"
	"encoding/json"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"sort"
	"strings"

	"github.com/my-rv/zeruleang/internal/backend/rust"
	"github.com/my-rv/zeruleang/internal/syntax"
)

func buildDirectory(runner *Runner, path string) (string, error) {
	abs, err := filepath.Abs(path)
	if err != nil {
		return "", err
	}
	return runner.BuildDir(abs, crateName(path))
}

// interopCacheRoot: dónde guarda zer el JSON de rustdoc, en el Mac (la VM no lo ve). Vacío =
// ~/.cache/zerulean/interop; las pruebas usan uno propio.
var interopCacheRoot = ""

func interopCache(key string) string {
	root := interopCacheRoot
	if root == "" {
		home, _ := os.UserHomeDir()
		root = filepath.Join(home, ".cache", "zerulean", "interop")
	}
	return filepath.Join(root, key+".json")
}

// prepareProject escribe Cargo.toml (y main.rs si se da) del lado donde corre cargo.
func prepareProject(runner *Runner, dir, manifest string, deps bool, files map[string]string) error {
	writes := map[string]string{filepath.Join(dir, "Cargo.toml"): manifest}
	for k, v := range files {
		writes[k] = v
	}
	config := filepath.Join(dir, ".cargo", "config.toml")
	var removes []string
	if vendor := VendorDirectory(); deps && vendor != "" {
		writes[config] = "[source.crates-io]\nreplace-with = \"vendored-sources\"\n\n[source.vendored-sources]\ndirectory = " + tomlString(vendor) + "\n"
	} else {
		removes = append(removes, config)
	}
	return runner.Apply(writes, removes)
}
func loadLibrary(entry, module string, cfg *projectConfig) (*rust.Library, error) {
	return (&libraryLoader{entry: entry, cfg: cfg, libraries: map[string]*rust.Library{}, active: map[string]bool{}}).load(module)
}

type libraryLoader struct {
	entry     string
	cfg       *projectConfig
	libraries map[string]*rust.Library
	active    map[string]bool
}

func (l *libraryLoader) load(module string) (*rust.Library, error) {
	if lib := l.libraries[module]; lib != nil {
		return lib, nil
	}
	crate := strings.Split(module, "/")[0]
	if crate == "std" {
		return rust.StandardLibrary(module)
	}
	if module != crate {
		root, err := l.load(crate)
		if err != nil {
			return nil, err
		}
		data, err := readLibrary(l.entry, crate, l.cfg)
		if err != nil {
			return nil, err
		}
		lib, err := rust.ParseRustdoc(data, module, root)
		if err == nil {
			l.libraries[module] = lib
		}
		return lib, err
	}
	if l.active[crate] {
		return nil, fmt.Errorf("todavía no: ciclo de APIs externas en %s", crate)
	}
	l.active[crate] = true
	defer delete(l.active, crate)
	data, err := readLibrary(l.entry, crate, l.cfg)
	if err != nil {
		return nil, err
	}
	declared := map[string]bool{}
	for name := range l.cfg.Deps {
		if strings.HasPrefix(name, "rust:") {
			declared[strings.ReplaceAll(strings.TrimPrefix(name, "rust:"), "-", "_")] = true
		}
	}
	needed, err := rust.RequiredLibraries(data, declared)
	if err != nil {
		return nil, err
	}
	var dependencies []*rust.Library
	for _, dep := range needed {
		if dep == strings.ReplaceAll(crate, "-", "_") {
			continue
		}
		lib, err := l.load(dep)
		if err != nil {
			return nil, err
		}
		dependencies = append(dependencies, lib)
	}
	lib, err := rust.ParseRustdoc(data, module, dependencies...)
	if err == nil {
		l.libraries[module] = lib
	}
	return lib, err
}

func readLibrary(entry, crate string, cfg *projectConfig) ([]byte, error) {
	runner, err := FindRunner()
	if err != nil {
		return nil, err
	}
	dir, err := buildDirectory(runner, entry)
	if err != nil {
		return nil, err
	}
	var stub map[string]string
	if _, err := runner.ReadFile(filepath.Join(dir, "src", "main.rs")); err != nil {
		stub = map[string]string{filepath.Join(dir, "src", "main.rs"): "fn main() {}\n"}
	}
	if err := prepareProject(runner, dir, cfg.manifest(crateName(entry), false, false), true, stub); err != nil {
		return nil, err
	}
	data, err := runner.CargoCmd(dir, nil, "metadata", "--offline", "--format-version=1").Output()
	if err != nil {
		return nil, cargoFailure("no se pudo resolver el crate "+crate, err)
	}
	var meta struct {
		Packages []struct{ ID, Name, Version string }
		Resolve  struct {
			Root  string
			Nodes []struct {
				ID       string
				Features []string
				Deps     []struct{ Name, Pkg string }
			}
		}
	}
	if err := json.Unmarshal(data, &meta); err != nil {
		return nil, err
	}
	version := ""
	pid := ""
	var features []string
	for _, node := range meta.Resolve.Nodes {
		if node.ID == meta.Resolve.Root {
			for _, dep := range node.Deps {
				if dep.Name == strings.ReplaceAll(crate, "-", "_") {
					pid = dep.Pkg
				}
			}
		}
	}
	if pid == "" {
		for _, p := range meta.Packages {
			if p.Name == crate || strings.ReplaceAll(p.Name, "-", "_") == crate {
				if pid != "" {
					return nil, fmt.Errorf("todavía no: varias versiones transitivas de %s; declara la versión en deps", crate)
				}
				pid, crate = p.ID, p.Name
			}
		}
	}
	for _, p := range meta.Packages {
		if p.ID == pid {
			version = p.Version
			break
		}
	}
	if version == "" {
		return nil, fmt.Errorf("crate desconocido %s: revisa deps en zerulean.comp", crate)
	}
	for _, n := range meta.Resolve.Nodes {
		if n.ID == pid {
			features = n.Features
		}
	}
	sort.Strings(features)
	toolchain, err := runner.ToolCmd(dir, nil, "rustc", "-vV").Output()
	if err != nil {
		return nil, err
	}
	if !strings.Contains(string(toolchain), "release: "+rust.RustdocToolchainVersion+"\n") {
		return nil, fmt.Errorf("toolchain no soportado para interop: usa Rust %s (rustdoc %d)", rust.RustdocToolchainVersion, rust.RustdocFormatVersion)
	}
	sysroot, err := runner.ToolCmd(dir, nil, "rustc", "--print", "sysroot").Output()
	if err != nil {
		return nil, err
	}
	// Pin the installed toolchain path without asking rustup to download an alias.
	// The exact release above is checked on every invocation, including cache hits.
	pin := "# zerulean interop: Rust " + rust.RustdocToolchainVersion + ", rustdoc format 61\n[toolchain]\npath = " + tomlString(strings.TrimSpace(string(sysroot))) + "\n"
	if err := runner.Apply(map[string]string{filepath.Join(dir, "rust-toolchain.toml"): pin}, nil); err != nil {
		return nil, err
	}
	key := fmt.Sprintf("%x", sha256.Sum256([]byte(crate+"\n"+version+"\n"+strings.Join(features, ",")+"\n"+string(toolchain))))
	cache := interopCache(key)
	if data, err := os.ReadFile(cache); err == nil {
		return data, nil
	}
	cmd := runner.CargoCmd(dir, []string{"RUSTC_BOOTSTRAP=1"}, "rustdoc", "--offline", "-p", crate+"@"+version, "--", "-Zunstable-options", "--output-format", "json")
	if out, err := cmd.CombinedOutput(); err != nil {
		return nil, fmt.Errorf("no se pudo leer la API de %s: %s", crate, out)
	}
	data, err = runner.ReadFile(filepath.Join(dir, "target", "doc", strings.ReplaceAll(crate, "-", "_")+".json"))
	if err != nil {
		return nil, err
	}
	if err := os.MkdirAll(filepath.Dir(cache), 0755); err != nil {
		return nil, err
	}
	if err := os.WriteFile(cache, data, 0644); err != nil {
		return nil, err
	}
	return data, nil
}
func cargoFailure(context string, err error) error {
	if e, ok := err.(*exec.ExitError); ok {
		return fmt.Errorf("%s: %s", context, e.Stderr)
	}
	return fmt.Errorf("%s: %w", context, err)
}
func checkExternal(entry string, out rust.Emission, cfg *projectConfig, sources map[string]string) error {
	runner, err := FindRunner()
	if err != nil {
		return err
	}
	dir, err := buildDirectory(runner, entry)
	if err != nil {
		return err
	}
	main := map[string]string{filepath.Join(dir, "src", "main.rs"): out.Code}
	if err := prepareProject(runner, dir, cfg.manifest(crateName(entry), out.NeedsTokio, out.NeedsTokioSync), true, main); err != nil {
		return err
	}
	cmd := runner.CargoCmd(dir, nil, "check", "--offline", "--message-format=json")
	var stdout, stderr bytes.Buffer
	cmd.Stdout = &stdout
	cmd.Stderr = &stderr
	runErr := cmd.Run()
	var diagnostics []syntax.Error
	dec := json.NewDecoder(&stdout)
	for dec.More() {
		var msg struct {
			Reason  string
			Message struct {
				Level, Message string
				Spans          []struct {
					FileName  string `json:"file_name"`
					LineStart int    `json:"line_start"`
					IsPrimary bool   `json:"is_primary"`
				}
			}
		}
		if err := dec.Decode(&msg); err != nil {
			break
		}
		if msg.Reason != "compiler-message" || msg.Message.Level != "error" {
			continue
		}
		pos := syntax.Pos{Line: 1, Col: 1}
		file := entry
		for _, span := range msg.Message.Spans {
			if span.IsPrimary && (span.FileName == "src/main.rs" || strings.HasSuffix(span.FileName, "/src/main.rs")) {
				if p, ok := out.Positions[span.LineStart]; ok {
					file = p.File
					pos = syntax.Pos{Line: p.Line, Col: p.Col}
				}
				break
			}
		}
		diagnostics = append(diagnostics, syntax.Error{File: file, Pos: pos, Msg: "frontera externa: " + msg.Message.Message + "; revisa tipos, argumentos y préstamos"})
	}
	if len(diagnostics) > 0 {
		return &Diagnostics{Text: FormatSources(sources, diagnostics)}
	}
	if runErr != nil {
		return fmt.Errorf("no se pudo verificar la frontera externa: %s", stderr.String())
	}
	return nil
}
