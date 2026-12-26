package driver

import (
	"crypto/sha256"
	"encoding/json"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"slices"
	"strings"

	contract "github.com/my-rv/zeruleang/internal/adapter"
	adapter "github.com/my-rv/zeruleang/internal/adapter/rust"
	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

// One build has one Cargo dependency graph, even if several zerulean packages import crates.
type crateImports struct {
	deps     map[string]crateDependency
	packages map[string]string // Rust identifier → Cargo package
	pending  []crateImport
}

type crateImport struct {
	file, module, pkg string
	imp               *syntax.ImportDecl
}

func (c *crateImports) addConfig(cfg *projectConfig) error {
	if len(cfg.Rust) == 0 {
		return nil
	}
	if c.deps == nil {
		c.deps = map[string]crateDependency{}
		c.packages = map[string]string{}
	}
	for name, dep := range cfg.Rust {
		ident := strings.ReplaceAll(name, "-", "_")
		if pkg := c.packages[ident]; pkg != "" && pkg != name {
			return fmt.Errorf("dos paquetes Cargo usan el nombre Rust %s", ident)
		}
		if old, ok := c.deps[name]; ok {
			if dep.Version != old.Version {
				return fmt.Errorf("versiones distintas de %s entre paquetes zerulean: usa la misma versión", name)
			}
			dep.Features = append(slices.Clone(old.Features), dep.Features...)
			dep.DefaultFeatures = mergeCargoFlag(old.DefaultFeatures, dep.DefaultFeatures, true)
			dep.Optional = mergeCargoFlag(old.Optional, dep.Optional, false)
			dep.imported = old.imported
		}
		slices.Sort(dep.Features)
		dep.Features = slices.Compact(dep.Features)
		c.packages[ident], c.deps[name] = name, dep
	}
	return nil
}

// Cargo enables defaults if any package requests them, and includes a dependency
// unconditionally if any package requires it. In both cases the implicit value wins.
func mergeCargoFlag(a, b *bool, implicit bool) *bool {
	if a == nil || b == nil {
		return nil
	}
	if *a == implicit {
		return a
	}
	return b
}

func (c *crateImports) add(file string, cfg *projectConfig, imp *syntax.ImportDecl) error {
	module := strings.TrimPrefix(imp.Path, "rust:")
	crate, _, _ := strings.Cut(module, "/")
	if internalRustCrate(crate) {
		return fmt.Errorf("%s es interno del compilador", crate)
	}
	pkg := c.packages[crate]
	if _, ok := cfg.Rust[pkg]; !ok || pkg == "" {
		return fmt.Errorf("módulo desconocido %q: declara el crate en rust de zerulean.comp", imp.Path)
	}
	if imp.Extend {
		return fmt.Errorf("el adaptador Rust admite importaciones de tipos y funciones")
	}
	dep := c.deps[pkg]
	dep.imported = true
	c.deps[pkg] = dep
	c.pending = append(c.pending, crateImport{file, module, pkg, imp})
	return nil
}

type rustdocReader func(pkg string) ([]byte, error)

// A single virtual module is shared by aliases and repeated imports. Only requested
// names cross the boundary, so an unsupported item elsewhere in a crate is harmless.
func (c *crateImports) resolve(read rustdocReader, runtime string) (files []*syntax.File, diagnostics []syntax.Error) {
	docs := map[string][]byte{}
	libraries := map[string]*adapter.Library{}
	modules := map[string]*syntax.File{}
	type moduleMembers struct {
		types     map[string]bool
		functions map[[2]string]bool
	}
	seen := map[string]moduleMembers{}
	load := func(module, pkg string) (*adapter.Library, error) {
		if lib := libraries[module]; lib != nil {
			return lib, nil
		}
		data := docs[pkg]
		if data == nil {
			var err error
			data, err = read(pkg)
			if err != nil {
				return nil, err
			}
			docs[pkg] = data
		}
		lib, err := adapter.ParseRustdoc(data, module)
		if err == nil {
			libraries[module] = lib
		}
		return lib, err
	}
	external := func(crate string) (*adapter.Library, error) {
		pkg := c.packages[crate]
		if pkg == "" {
			pkg = crate
		}
		return load(crate, pkg)
	}
	for _, req := range c.pending {
		err := func() error {
			lib, err := load(req.module, req.pkg)
			if err != nil {
				return err
			}
			f, err := lib.ImportWithExternal(req.imp.Names, external)
			if err != nil {
				return err
			}
			for _, fn := range f.Funcs {
				if _, inline := fn.Bridge.(*contract.Call); !inline && runtime == "std" && fn.Bridge.Waits() {
					return fmt.Errorf("%s necesita runtime.use tokio", fn.Name)
				}
			}
			target := modules[req.module]
			if target == nil {
				target = &syntax.File{Path: f.Path, Package: f.Package}
				files = append(files, target)
				modules[req.module] = target
				seen[req.module] = moduleMembers{types: map[string]bool{}, functions: map[[2]string]bool{}}
			}
			req.imp.Target = target
			members := seen[req.module]
			for _, st := range f.Structs {
				if !members.types[st.Name] {
					target.Structs = append(target.Structs, st)
					members.types[st.Name] = true
				}
			}
			for _, fn := range f.Funcs {
				key := [2]string{fn.Receiver, fn.Name}
				if !members.functions[key] {
					target.Funcs = append(target.Funcs, fn)
					members.functions[key] = true
				}
			}
			return nil
		}()
		if err != nil {
			diagnostics = append(diagnostics, syntax.Error{File: req.file, Pos: req.imp.Pos, Msg: err.Error()})
		}
	}
	return
}

// Imported types can expose unused async methods even in a synchronous program.
func rustRuntimeDiagnostics(program *ir.Program, runtime string) []syntax.Error {
	if runtime != "std" || program == nil {
		return nil
	}
	var diagnostics []syntax.Error
	for _, fn := range program.Funcs {
		ir.Walk(fn.Body, func(node any) bool {
			call, ok := node.(*ir.Call)
			if ok && call.Func != nil {
				if spec, ok := call.Func.Bridge.(*contract.Call); ok && spec.Async {
					diagnostics = append(diagnostics, syntax.Error{File: call.File, Pos: syntax.Pos{Line: call.Site.Line, Col: call.Site.Col}, Msg: spec.Path + " necesita runtime.use tokio"})
				}
			}
			return true
		})
	}
	return diagnostics
}

// Cache a snapshot for source-only editor diagnostics. Compilation always asks Cargo,
// which tracks the lockfile, resolved features and toolchain in its own target directory.
func rustdocSnapshot(entry, manifest, pkg string) string {
	cache, err := os.UserCacheDir()
	if err != nil {
		return ""
	}
	abs, err := filepath.Abs(entry)
	if err != nil {
		return ""
	}
	key := fmt.Sprintf("%x", sha256.Sum256([]byte(abs+"\x00"+manifest+"\x00"+pkg)))
	return filepath.Join(cache, "zerulean", "rustdoc", key+".json")
}

func cachedRustdoc(entry, manifest string) rustdocReader {
	return func(pkg string) ([]byte, error) {
		data, err := os.ReadFile(rustdocSnapshot(entry, manifest, pkg))
		if err != nil {
			return nil, fmt.Errorf("falta la API de %s para el editor: ejecuta zer check desde el proyecto", pkg)
		}
		return data, nil
	}
}

type cargoDocs struct {
	entry, manifest string
	selectRunner    func() (*Runner, error)
	runner          *Runner
	dir             string
	offline         []string
	crates          map[string]string // direct dependency → exact Cargo package ID
}

func (d *cargoDocs) prepare() error {
	selectRunner := d.selectRunner
	if selectRunner == nil {
		selectRunner = FindRunner
	}
	runner, err := selectRunner()
	if err != nil {
		return err
	}
	vendor := VendorDirectory()
	if vendor == "" && runner.Kind == "lima" {
		return fmt.Errorf("faltan los crates vendorizados: ejecuta tools/lima/vendor-deps.sh")
	}
	abs, err := filepath.Abs(d.entry)
	if err != nil {
		return err
	}
	// La documentación y el binario se construyen con el mismo Cargo.lock.
	dir, err := runner.BuildDir(abs, crateName(abs))
	if err != nil {
		return err
	}
	writes := map[string]string{
		filepath.Join(dir, "Cargo.toml"): d.manifest,
	}
	config := filepath.Join(dir, ".cargo", "config.toml")
	var removes, offline []string
	if vendor == "" {
		removes = append(removes, config)
	} else {
		writes[config] = vendorConfig(vendor)
		offline = append(offline, "--offline")
	}
	main := filepath.Join(dir, "src", "main.rs")
	if _, err := runner.ReadFile(main); err != nil {
		writes[main] = "fn main() {}\n"
	}
	if err := runner.Apply(writes, removes); err != nil {
		return err
	}
	if err := runner.checkRustVersion(dir); err != nil {
		return err
	}
	cmd := runner.CargoCmd(dir, nil, append([]string{"metadata", "--format-version=1"}, offline...)...)
	data, err := cmd.Output()
	if err != nil {
		return fmt.Errorf("cargo metadata: %s", commandError(err))
	}
	var meta struct {
		Packages []struct{ ID, Name string }
		Resolve  struct {
			Root  string
			Nodes []struct {
				ID   string
				Deps []struct{ Pkg string }
			}
		}
	}
	if err := json.Unmarshal(data, &meta); err != nil {
		return err
	}
	names := map[string]string{}
	for _, pkg := range meta.Packages {
		names[pkg.ID] = pkg.Name
	}
	d.crates = map[string]string{}
	for _, node := range meta.Resolve.Nodes {
		if node.ID == meta.Resolve.Root {
			for _, dep := range node.Deps {
				d.crates[names[dep.Pkg]] = dep.Pkg
			}
		}
	}
	d.runner, d.dir, d.offline = runner, dir, offline
	return nil
}

func (d *cargoDocs) read(pkg string) ([]byte, error) {
	if d.runner == nil {
		if err := d.prepare(); err != nil {
			return nil, err
		}
	}
	var data []byte
	var err error
	if id := d.crates[pkg]; id != "" {
		args := append([]string{"rustdoc"}, d.offline...)
		args = append(args, "-p", id, "--lib", "--", "-Zunstable-options", "--output-format", "json")
		cmd := d.runner.CargoCmd(d.dir, []string{"RUSTC_BOOTSTRAP=1"}, args...)
		if out, err := cmd.CombinedOutput(); err != nil {
			return nil, fmt.Errorf("rustdoc de %s: %w\n%s", pkg, err, out)
		}
		data, err = d.runner.ReadFile(filepath.Join(d.dir, "target", "doc", strings.ReplaceAll(pkg, "-", "_")+".json"))
	} else if d.runner.Kind == "local" {
		data, err = d.localToolchainDoc(pkg)
	} else {
		// La VM guarda la API de core al preparar los crates.
		const script = `set -eu
sysroot=$("$HOME/.cargo/bin/rustc" --print sysroot)
doc="$sysroot/share/doc/rust/json/$1.json"
if [ ! -f "$doc" ]; then
    revision=$("$HOME/.cargo/bin/rustc" -vV | sed -n 's/^commit-hash: //p')
    doc="$HOME/.cache/zerulean/rustdoc/$revision/$1.json"
fi
exec cat -- "$doc"`
		data, err = d.runner.ExecCmd(nil, nil, "/bin/sh", "-c", script, "rustdoc", pkg).Output()
		if err != nil {
			return nil, fmt.Errorf("falta la API externa de %s: declara el crate en zerulean.comp o prepara la documentación del toolchain con tools/lima/vendor-deps.sh: %w", pkg, err)
		}
	}
	if err != nil {
		return nil, err
	}
	if snapshot := rustdocSnapshot(d.entry, d.manifest, pkg); snapshot != "" {
		if os.MkdirAll(filepath.Dir(snapshot), 0755) == nil {
			_ = writeIfChanged(snapshot, string(data))
		}
	}
	return data, nil
}

// El toolchain no aparece en cargo metadata. Si no trae su API en JSON,
// generamos core con el mismo Rust que usó Cargo y guardamos el resultado.
func (d *cargoDocs) localToolchainDoc(pkg string) ([]byte, error) {
	switch pkg {
	case "core", "std", "alloc", "proc_macro", "test":
	default:
		return nil, fmt.Errorf("falta la API externa de %s: declara el crate en zerulean.comp", pkg)
	}
	rustc := d.runner.RustToolCmd(d.dir, "rustc", nil, "--print", "sysroot")
	out, err := rustc.Output()
	if err != nil {
		return nil, fmt.Errorf("no pude leer el sysroot de Rust: %s", commandError(err))
	}
	sysroot := strings.TrimSpace(string(out))
	doc := filepath.Join(sysroot, "share", "doc", "rust", "json", pkg+".json")
	if data, err := os.ReadFile(doc); err == nil && len(data) > 0 {
		return data, nil
	}
	if pkg != "core" {
		return nil, fmt.Errorf("falta la API de %s en %s: instala la documentación JSON del toolchain (rustup component add rust-docs-json, si está disponible)", pkg, doc)
	}
	return d.localCoreDoc(sysroot)
}

func (d *cargoDocs) localCoreDoc(sysroot string) ([]byte, error) {
	out, err := d.runner.RustToolCmd(d.dir, "rustc", nil, "-vV").Output()
	if err != nil {
		return nil, fmt.Errorf("no pude identificar el toolchain de Rust: %s", commandError(err))
	}
	cache, err := os.UserCacheDir()
	if err != nil {
		return nil, fmt.Errorf("no pude ubicar la caché de rustdoc: %w", err)
	}
	key := fmt.Sprintf("%x", sha256.Sum256([]byte(sysroot+"\x00"+string(out))))
	dir := filepath.Join(cache, "zerulean", "rustdoc", key)
	dest := filepath.Join(dir, "core.json")
	if data, err := os.ReadFile(dest); err == nil && len(data) > 0 {
		return data, nil
	}
	src := filepath.Join(sysroot, "lib", "rustlib", "src", "rust", "library", "core", "src", "lib.rs")
	if _, err := os.Stat(src); os.IsNotExist(err) {
		return nil, fmt.Errorf("falta rust-src para generar la API de core: ejecuta rustup component add rust-src")
	} else if err != nil {
		return nil, err
	}
	if err := os.MkdirAll(dir, 0755); err != nil {
		return nil, err
	}
	stage, err := os.MkdirTemp(dir, "core-")
	if err != nil {
		return nil, err
	}
	defer os.RemoveAll(stage)
	cmd := d.runner.RustToolCmd(d.dir, "rustdoc", []string{"RUSTC_BOOTSTRAP=1"}, "--edition=2024", "--crate-name", "core",
		"--crate-type", "lib", "-Zunstable-options", "--output-format", "json", "-o", stage, src)
	if out, err := cmd.CombinedOutput(); err != nil {
		return nil, fmt.Errorf("no pude generar la API de core con rustdoc: %v\n%s", err, out)
	}
	generated := filepath.Join(stage, "core.json")
	data, err := os.ReadFile(generated)
	if err != nil {
		return nil, fmt.Errorf("no pude leer la API generada de core: %w", err)
	}
	return data, os.Rename(generated, dest)
}

func commandError(err error) string {
	if e, ok := err.(*exec.ExitError); ok && len(e.Stderr) > 0 {
		return strings.TrimSpace(string(e.Stderr))
	}
	return err.Error()
}

func rustRunner() (*Runner, error) {
	return FindRunner()
}

func vendorConfig(vendor string) string {
	return "[source.crates-io]\nreplace-with = \"vendored-sources\"\n\n[source.vendored-sources]\ndirectory = " + tomlString(vendor) + "\n"
}
