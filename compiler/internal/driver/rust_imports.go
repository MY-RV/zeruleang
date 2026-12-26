package driver

import (
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"errors"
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

// El editor usa la última API compatible sin ejecutar Cargo. Las instantáneas
// de cada generador se guardan por separado.
func rustdocSnapshot(entry, manifest, pkg string) string {
	cache, err := os.UserCacheDir()
	if err != nil {
		return ""
	}
	abs, err := filepath.Abs(entry)
	if err != nil {
		return ""
	}
	return filepath.Join(cache, "zerulean", "rustdoc", rustdocKey(abs, manifest, pkg))
}

func cachedRustdoc(entry, manifest string) rustdocReader {
	return func(pkg string) ([]byte, error) {
		if dir := rustdocSnapshot(entry, manifest, pkg); dir != "" {
			key, _ := os.ReadFile(filepath.Join(dir, "actual"))
			if hash, err := hex.DecodeString(string(key)); err == nil && len(hash) == sha256.Size {
				if data, err := os.ReadFile(filepath.Join(dir, string(key)+".json")); err == nil {
					return data, nil
				}
			}
			// Instantáneas escritas por versiones anteriores de zer.
			if data, err := os.ReadFile(dir + ".json"); err == nil {
				return data, nil
			}
		}
		return nil, fmt.Errorf("falta la API de %s para el editor: ejecuta zer check desde el proyecto", pkg)
	}
}

func rustdocKey(parts ...string) string {
	return fmt.Sprintf("%x", sha256.Sum256([]byte(strings.Join(parts, "\x00"))))
}

type cargoDocs struct {
	entry, manifest string
	selectRunner    func() (*Runner, error)
	runner          *Runner
	dir             string
	offline         []string
	crates          map[string]string // direct dependency → exact Cargo package ID
	current         *rustdocGenerator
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
	if d.current == nil {
		toolchain, err := d.generator(false)
		if err != nil {
			return nil, err
		}
		d.current = toolchain
	}
	generator := d.current
	data, format, err := generator.read(pkg)
	if err != nil {
		return nil, err
	}
	if format != adapter.FormatVersion {
		reason := fmt.Sprintf("%s genera rustdoc JSON en formato %d; zer necesita el formato %d para leer crates", generator.version, format, adapter.FormatVersion)
		if generator.pinned {
			return nil, errors.New(reason)
		}
		fallback, err := d.generator(true)
		if err != nil {
			return nil, fmt.Errorf("%s. Ejecuta: %s", reason, installRustdocToolchain())
		}
		data, format, err = fallback.read(pkg)
		if err != nil {
			return nil, fmt.Errorf("%s. Falló la generación de la API de %s con Rust %s: %w", reason, pkg, adapter.FormatToolchain, err)
		}
		if format != adapter.FormatVersion {
			return nil, fmt.Errorf("%s. %s generó el formato %d", reason, fallback.version, format)
		}
		generator, d.current = fallback, fallback
	}
	if dir := rustdocSnapshot(d.entry, d.manifest, pkg); dir != "" {
		if os.MkdirAll(dir, 0755) == nil && writeIfChanged(filepath.Join(dir, generator.key+".json"), string(data)) == nil {
			_ = writeIfChanged(filepath.Join(dir, "actual"), generator.key)
		}
	}
	return data, nil
}

func installRustdocToolchain() string {
	return "rustup toolchain install " + adapter.FormatToolchain + " --component rust-src"
}

type rustdocGenerator struct {
	docs                   *cargoDocs
	pinned                 bool
	cargo, rustc, rustdoc  string // binarios de rustup cuando se fija la versión
	version, revision, key string
}

func (d *cargoDocs) generator(pinned bool) (*rustdocGenerator, error) {
	g := &rustdocGenerator{docs: d, pinned: pinned}
	if pinned {
		// which falla si el toolchain no está instalado. Nunca lo instalamos aquí.
		for _, tool := range []struct {
			name string
			path *string
		}{{"cargo", &g.cargo}, {"rustc", &g.rustc}, {"rustdoc", &g.rustdoc}} {
			data, err := g.rustupCmd(nil, "which", "--toolchain", adapter.FormatToolchain, tool.name).Output()
			if err != nil {
				return nil, err
			}
			*tool.path = strings.TrimSpace(string(data))
			if *tool.path == "" {
				return nil, fmt.Errorf("rustup no encontró %s", tool.name)
			}
		}
	}
	rustc, err := g.cmd("rustc", nil, "-vV").Output()
	if err != nil {
		return nil, fmt.Errorf("no pude consultar la versión de rustc: %s", commandError(err))
	}
	rustdoc, err := g.cmd("rustdoc", nil, "--version").Output()
	if err != nil {
		return nil, fmt.Errorf("no pude consultar la versión de rustdoc: %s", commandError(err))
	}
	g.version, _, _ = strings.Cut(strings.TrimSpace(string(rustc)), "\n")
	for line := range strings.SplitSeq(string(rustc), "\n") {
		if rev, ok := strings.CutPrefix(line, "commit-hash: "); ok {
			g.revision = strings.TrimSpace(rev)
		}
	}
	g.key = rustdocKey(d.runner.Kind, d.runner.VM, string(rustc), string(rustdoc))
	return g, nil
}

func (g *rustdocGenerator) rustupCmd(env []string, args ...string) *exec.Cmd {
	d := g.docs
	env = append(slices.Clone(env), "RUSTUP_TOOLCHAIN="+adapter.FormatToolchain)
	cmd := d.runner.RustToolCmd(d.dir, "rustup", env, args...)
	if cmd.Err != nil && d.runner.Kind == "local" {
		// Cargo puede venir del sistema y rustup de ~/.cargo/bin fuera del PATH.
		if home, err := os.UserHomeDir(); err == nil {
			if bin, err := exec.LookPath(filepath.Join(home, ".cargo", "bin", "rustup")); err == nil {
				cmd = exec.Command(bin, args...)
				cmd.Dir = d.dir
				cmd.Env = append(cmd.Environ(), env...)
			}
		}
	}
	return cmd
}

func (g *rustdocGenerator) cmd(tool string, env []string, args ...string) *exec.Cmd {
	d := g.docs
	if !g.pinned {
		if tool == "cargo" {
			return d.runner.CargoCmd(d.dir, env, args...)
		}
		return d.runner.RustToolCmd(d.dir, tool, env, args...)
	}
	var bin string
	switch tool {
	case "cargo":
		bin = g.cargo
		// El cargo fijado necesita los metadatos de su propio compilador.
		env = append(slices.Clone(env), "RUSTC="+g.rustc, "RUSTDOC="+g.rustdoc, "RUSTC_WRAPPER=", "RUSTC_WORKSPACE_WRAPPER=")
	case "rustc":
		bin = g.rustc
	case "rustdoc":
		bin = g.rustdoc
	}
	return g.rustupCmd(env, append([]string{"run", adapter.FormatToolchain, bin}, args...)...)
}

func (g *rustdocGenerator) read(pkg string) ([]byte, int, error) {
	d := g.docs
	var data []byte
	var err error
	if id := d.crates[pkg]; id != "" {
		target := filepath.Join(d.dir, "target")
		if g.pinned {
			target = filepath.Join(target, "rustdoc", g.key)
		}
		args := append([]string{"rustdoc"}, d.offline...)
		args = append(args, "--target-dir", target, "-p", id, "--lib", "--", "-Zunstable-options", "--output-format", "json")
		cmd := g.cmd("cargo", []string{"RUSTC_BOOTSTRAP=1"}, args...)
		if out, err := cmd.CombinedOutput(); err != nil {
			return nil, 0, fmt.Errorf("rustdoc de %s: %w\n%s", pkg, err, out)
		}
		data, err = d.runner.ReadFile(filepath.Join(target, "doc", strings.ReplaceAll(pkg, "-", "_")+".json"))
	} else {
		data, err = g.toolchainDoc(pkg)
	}
	if err != nil {
		return nil, 0, err
	}
	// Leemos solo el formato, sin materializar el índice ni las firmas.
	var header struct {
		Format int `json:"format_version"`
	}
	if err := json.Unmarshal(data, &header); err != nil {
		return nil, 0, fmt.Errorf("rustdoc JSON inválido para %s: %w", pkg, err)
	}
	return data, header.Format, nil
}

func (g *rustdocGenerator) toolchainDoc(pkg string) ([]byte, error) {
	d := g.docs
	switch pkg {
	case "core", "std", "alloc", "proc_macro", "test":
	default:
		return nil, fmt.Errorf("falta la API externa de %s: declara el crate en zerulean.comp", pkg)
	}
	out, err := g.cmd("rustc", nil, "--print", "sysroot").Output()
	if err != nil {
		return nil, fmt.Errorf("no pude leer el sysroot de Rust: %s", commandError(err))
	}
	sysroot := strings.TrimSpace(string(out))
	doc := filepath.Join(sysroot, "share", "doc", "rust", "json", pkg+".json")
	if data, err := d.runner.ReadFile(doc); err == nil && len(data) > 0 {
		return data, nil
	}
	if pkg != "core" {
		return nil, fmt.Errorf("falta la API de %s en %s: instala la documentación JSON del toolchain (rustup component add rust-docs-json, si está disponible)", pkg, doc)
	}
	if d.runner.Kind == "lima" && g.revision != "" {
		// La VM puede tener la API que creó tools/lima/vendor-deps.sh.
		if home, err := d.runner.vmHome(); err == nil {
			if data, err := d.runner.ReadFile(filepath.Join(home, ".cache", "zerulean", "rustdoc", g.revision, "core.json")); err == nil && len(data) > 0 {
				return data, nil
			}
		}
	}
	return g.coreDoc(sysroot)
}

func (g *rustdocGenerator) coreDoc(sysroot string) ([]byte, error) {
	d := g.docs
	cache, err := os.UserCacheDir()
	if err != nil {
		return nil, fmt.Errorf("no pude ubicar la caché de rustdoc: %w", err)
	}
	key := rustdocKey(sysroot, g.key)
	dir := filepath.Join(cache, "zerulean", "rustdoc", key)
	dest := filepath.Join(dir, "core.json")
	if data, err := os.ReadFile(dest); err == nil && len(data) > 0 {
		return data, nil
	}
	src := filepath.Join(sysroot, "lib", "rustlib", "src", "rust", "library", "core", "src", "lib.rs")
	if _, err := d.runner.ReadFile(src); err != nil {
		if errors.Is(err, os.ErrNotExist) {
			install := "rustup component add rust-src"
			if g.pinned {
				install = installRustdocToolchain()
			}
			return nil, fmt.Errorf("falta rust-src para generar la API de core: ejecuta %s", install)
		}
		return nil, err
	}
	if err := os.MkdirAll(dir, 0755); err != nil {
		return nil, err
	}
	stage := filepath.Join(d.dir, "target", "rustdoc", key, "sysroot")
	if d.runner.Kind == "local" {
		stage, err = os.MkdirTemp(dir, "core-")
		if err != nil {
			return nil, err
		}
		defer os.RemoveAll(stage)
	}
	cmd := g.cmd("rustdoc", []string{"RUSTC_BOOTSTRAP=1"}, "--edition=2024", "--crate-name", "core",
		"--crate-type", "lib", "-Zunstable-options", "--output-format", "json", "-o", stage, src)
	if out, err := cmd.CombinedOutput(); err != nil {
		return nil, fmt.Errorf("no pude generar la API de core con rustdoc: %v\n%s", err, out)
	}
	generated := filepath.Join(stage, "core.json")
	data, err := d.runner.ReadFile(generated)
	if err != nil {
		return nil, fmt.Errorf("no pude leer la API generada de core: %w", err)
	}
	return data, writeIfChanged(dest, string(data))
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
