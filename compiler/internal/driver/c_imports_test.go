package driver

import (
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"

	cadapter "github.com/my-rv/zeruleang/compiler/internal/adapter/c"
	"github.com/my-rv/zeruleang/compiler/internal/backend/rust"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

func fixtureCHeader(cfg cLibrary) (*cadapter.Library, error) {
	base := filepath.Join("testdata", "c", filepath.Base(cfg.Header))
	ast, err := os.ReadFile(base + ".json")
	if err != nil {
		return nil, err
	}
	macros, err := os.ReadFile(base + ".macros")
	if err != nil {
		return nil, err
	}
	return cadapter.Parse(ast, macros)
}

func TestCConfiguration(t *testing.T) {
	dir := t.TempDir()
	config := filepath.Join(dir, "zerulean.comp")
	entry := filepath.Join(dir, "main.zr")
	write := func(src string) {
		t.Helper()
		if err := os.WriteFile(config, []byte(src), 0644); err != nil {
			t.Fatal(err)
		}
	}
	write("c:\n  sample: {header: api.h, link: native, include: [include, /usr/include], lib: lib}\n")
	cfg, err := readConfig(entry)
	if err != nil {
		t.Fatal(err)
	}
	lib := cfg.cLibrary("sample")
	if lib.Header != "api.h" || lib.Link != "native" || len(lib.Include) != 2 || lib.Include[0] != filepath.Join(dir, "include") || lib.Include[1] != "/usr/include" || len(lib.Lib) != 1 || lib.Lib[0] != filepath.Join(dir, "lib") {
		t.Fatalf("C configuration: %+v", lib)
	}
	for name, link := range map[string]string{"math": "m", "sqlite3": "sqlite3", "string": "", "stdlib": "", "stdio": ""} {
		dep := cfg.cLibrary(name)
		if dep.Link != link || dep.Header != name+".h" {
			t.Fatalf("%s: %+v", name, dep)
		}
	}
	for _, bad := range []string{"c: { math: {header: '>'} }", "c: { foo: {include: [false]} }", "c: { math: {typo: m} }", "rust: { cbridge: \"1\" }"} {
		write(bad)
		if _, err := readConfig(entry); err == nil {
			t.Errorf("accepted %s", bad)
		}
	}
}

func TestCSharedModule(t *testing.T) {
	var imports cImports
	a := &syntax.ImportDecl{Path: "c:sample", Names: []syntax.ImportName{{Name: "f", Alias: "uno"}}}
	b := &syntax.ImportDecl{Path: "c:sample", Names: []syntax.ImportName{{Name: "g", Alias: "dos"}}}
	imports.addFile(&syntax.File{Path: "main.zr", Imports: []*syntax.ImportDecl{a}}, &projectConfig{})
	imports.addFile(&syntax.File{Path: "dep.zr", Imports: []*syntax.ImportDecl{b}}, &projectConfig{})
	count := 0
	files, ds := imports.resolve(func(cfg cLibrary) (*cadapter.Library, error) {
		count++
		return cadapter.Parse([]byte(`{"kind":"TranslationUnitDecl","inner":[{"kind":"FunctionDecl","name":"f","type":{"qualType":"void (void)"}},{"kind":"FunctionDecl","name":"g","type":{"qualType":"void (void)"}}]}`), nil)
	})
	if len(ds) != 0 || len(files) != 1 || count != 1 || a.Target != b.Target || a.Target != files[0] || len(files[0].Funcs) != 2 {
		t.Fatalf("duplicate module: %v %v %d", files, ds, count)
	}
}

func TestCBridgeFiles(t *testing.T) {
	dir := t.TempDir()
	cfg := &projectConfig{}
	r := &Runner{Kind: "local"}
	code := rust.Emission{Code: "fn main() {}\n", Bridges: map[string]string{"cbridge": "pub fn f() {}\n"}}
	manifest := cfg.manifest("main", manifestNeeds{bridges: code.Bridges})
	if !strings.Contains(manifest, `"cbridge" = { path = "cbridge" }`) {
		t.Fatal(manifest)
	}
	if err := writeCargoProject(r, dir, manifest, "", code, "/some dir/lib"); err != nil {
		t.Fatal(err)
	}
	source := filepath.Join(dir, "cbridge", "src", "lib.rs")
	assertCargoFile(t, r, source, code.Bridges["cbridge"])
	assertCargoFile(t, r, filepath.Join(dir, ".cargo", "config.toml"), "[build]\nrustflags = [\"-Lnative=/some dir/lib\"]\n")
	if err := writeCargoProject(r, dir, cfg.manifest("main", manifestNeeds{}), "", rust.Emission{Code: code.Code}); err != nil {
		t.Fatal(err)
	}
	for _, path := range []string{source, filepath.Join(dir, "cbridge", "Cargo.toml"), filepath.Join(dir, ".cargo", "config.toml")} {
		if _, err := os.Stat(path); !os.IsNotExist(err) {
			t.Errorf("%s remained: %v", path, err)
		}
	}
}

// Lima monta el repositorio en modo de lectura. Compila el archivo del caso
// en el disco del runner y cambia solo lib en una copia temporal del proyecto.
func preparePointLibrary(t *testing.T, runner *Runner, source string) string {
	t.Helper()
	var dir string
	if runner.Kind == "local" {
		dir = t.TempDir()
	} else {
		dir = sharedTempDir(t)
	}
	entry := filepath.Join(dir, "main.zr")
	build, err := runner.BuildDir(entry, crateName(entry))
	if err != nil {
		t.Fatal(err)
	}
	lib := filepath.Join(build, "lib")
	for _, file := range []string{"main.zr", "zerulean.comp", "include/point.h", "point.c"} {
		data, err := os.ReadFile(filepath.Join(filepath.Dir(source), file))
		if err != nil {
			t.Fatal(err)
		}
		if file == "zerulean.comp" {
			data = []byte(strings.Replace(string(data), "./lib", tomlString(lib), 1))
		}
		path := filepath.Join(dir, file)
		if err := os.MkdirAll(filepath.Dir(path), 0755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(path, data, 0644); err != nil {
			t.Fatal(err)
		}
	}
	const script = `set -eu
mkdir -p "$2"
clang -I "$1/include" -c "$1/point.c" -o "$2/point.o"
ar rcs "$2/libpoint.a" "$2/point.o"`
	if out, err := runner.ExecCmd(nil, nil, "/bin/sh", "-c", script, "point", dir, lib).CombinedOutput(); err != nil {
		t.Fatalf("could not compile point.c: %v\n%s", err, out)
	}
	return entry
}

func TestCBridgeEmission(t *testing.T) {
	for _, tc := range []struct{ name, src, link, symbol, signature string }{
		{"sqlite", `import { sqlite3_libversion_number as version } from "c:sqlite3"
main() { unsafe({ level: "unstructured" }) { stdo.line(version()) } }`, "sqlite3", "sqlite3_libversion_number", "() -> i32"},
		{"extern", `import { Extern } from "zr:c"

interface Sqlite3 { sqlite3_libversion_number(): i32 }
sqlite3! := Extern:new<Sqlite3>("sqlite3")
main() { unsafe({ level: "unstructured" }) { stdo.line(sqlite3.sqlite3_libversion_number()) } }`, "sqlite3", "sqlite3_libversion_number", "() -> i32"},
		{"libc", `import { strlen } from "c:string"
main() { cero := 0u8; unsafe({ level: "unstructured" }) { _len := strlen(@cero) } }`, "", "strlen", "(a0: *mut ::std::ffi::c_void) -> usize"},
		{"layout", `import { Extern as C } from "zr:c"

#[layout("c")]
struct Pair { n: i32; p: @u8? }
interface API { echo(v: Pair): Pair }
api! := C:new<API>("pair")
main() { unsafe({ level: "unstructured" }) { _out := api.echo(Pair { n: 1, p: nil }) } }`, "pair", "echo", "(a0: Record0) -> Record0"},
	} {
		t.Run(tc.name, func(t *testing.T) {
			out, err := compileSource("main.zr", tc.src, Options{readCHeader: fixtureCHeader})
			if err != nil {
				t.Fatal(err)
			}
			if strings.Contains(out.Code, "dyn ") || !strings.Contains(out.Code, "::cbridge::call0(") || strings.Contains(out.Code, "unsafe extern") || strings.Contains(out.Bridges["cbridge"], "zrrt") {
				t.Fatalf("puente: %s\n%s", out.Code, out.Bridges["cbridge"])
			}
			for _, part := range []string{`unsafe extern "C"`, `#[link_name = "` + tc.symbol + `"]`, "fn foreign0" + tc.signature, "pub fn call0" + tc.signature, "unsafe { foreign0("} {
				if !strings.Contains(out.Bridges["cbridge"], part) {
					t.Errorf("missing %q in %s", part, out.Bridges["cbridge"])
				}
			}
			if tc.link == "" && strings.Contains(out.Bridges["cbridge"], "#[link(") || tc.link != "" && !strings.Contains(out.Bridges["cbridge"], `#[link(name = "`+tc.link+`")]`) {
				t.Error(out.Bridges["cbridge"])
			}
			if tc.name == "layout" && !strings.Contains(out.Bridges["cbridge"], "#[repr(C)]\npub struct Record0 { pub f0: i32, pub f1: *mut ::std::ffi::c_void }") {
				t.Error(out.Bridges["cbridge"])
			}
		})
	}
	out, err := compileSource("main.zr", "main() {}", Options{})
	if err != nil || out.Bridges["cbridge"] != "" || strings.Contains(out.Code, "cbridge") {
		t.Fatalf("without C: %v %+v", err, out)
	}
}

func TestLocalCMissingCompiler(t *testing.T) {
	t.Setenv("ZERULEAN_RUNNER", "local")
	t.Setenv("PATH", t.TempDir())
	_, err := CompileSource("main.zr", `import { cos } from "c:math"
main() {}`)
	if err == nil || !strings.Contains(err.Error(), "clang or cc is missing from PATH") {
		t.Fatal(err)
	}
}

func TestLocalCHeaderCompiler(t *testing.T) {
	const compiler = `#!/bin/sh
IFS= read -r include
[ "$include" = '#include <sample.h>' ] || exit 1
printf '%s\n' "${0##*/}" >> "$ZERULEAN_TEST_C_LOG"
case "$*" in
  *-ast-dump=json*) printf '%s\n' '{"kind":"TranslationUnitDecl","inner":[{"kind":"FunctionDecl","name":"f","type":{"qualType":"void (void)"}}]}' ;;
  *'-dM -E'*) ;;
  *) exit 1 ;;
esac
`
	const unexpectedTool = "#!/bin/sh\nprintf '%s\\n' \"${0##*/}\" >> \"$ZERULEAN_TEST_C_LOG\"\nexit 1\n"
	for _, tool := range []string{"clang", "cc"} {
		t.Run(tool, func(t *testing.T) {
			dir := t.TempDir()
			log := filepath.Join(dir, "invocaciones")
			t.Setenv("HOME", dir)
			t.Setenv("XDG_CACHE_HOME", dir)
			t.Setenv("PATH", dir)
			t.Setenv("ZERULEAN_TEST_C_LOG", log)
			t.Setenv("ZERULEAN_RUNNER", "local")
			tools := map[string]string{"cc": compiler}
			if tool == "clang" {
				// En automático basta encontrar cargo. Leer la cabecera no lo ejecuta.
				t.Setenv("ZERULEAN_RUNNER", "")
				tools["clang"] = compiler
				tools["cargo"] = unexpectedTool
				tools["limactl"] = unexpectedTool
			}
			for name, script := range tools {
				if err := os.WriteFile(filepath.Join(dir, name), []byte(script), 0755); err != nil {
					t.Fatal(err)
				}
			}
			out, err := CompileSource(filepath.Join(dir, "main.zr"), `import { f } from "c:sample"
main() { unsafe({ level: "unstructured" }) { f() } }`)
			if err != nil || !strings.Contains(out, "::cbridge::call0(") {
				t.Fatalf("C bridge: %v\n%s", err, out)
			}
			data, err := os.ReadFile(log)
			if err != nil || string(data) != tool+"\n"+tool+"\n" {
				t.Fatalf("C invocations: %q (%v)", data, err)
			}
		})
	}
}

func TestLocalCHeaderIncompatibleCC(t *testing.T) {
	dir := t.TempDir()
	t.Setenv("PATH", dir)
	t.Setenv("ZERULEAN_RUNNER", "local")
	const compiler = "#!/bin/sh\nprintf '%s\\n' 'unknown option -Xclang' >&2\nexit 1\n"
	if err := os.WriteFile(filepath.Join(dir, "cc"), []byte(compiler), 0755); err != nil {
		t.Fatal(err)
	}
	_, err := CompileSource(filepath.Join(dir, "main.zr"), `import { f } from "c:sample"
main() {}`)
	if err == nil || !strings.Contains(err.Error(), "use Clang or a cc that supports -ast-dump=json") {
		t.Fatal(err)
	}
}

// La ejecución de clang es independiente de la suite rápida de instantáneas.
func TestCLocalHeader(t *testing.T) {
	if _, err := exec.LookPath("clang"); err != nil {
		t.Skip(err)
	}
	dir := t.TempDir()
	t.Setenv("HOME", dir)
	t.Setenv("XDG_CACHE_HOME", dir)
	t.Setenv("ZERULEAN_RUNNER", "local")
	entry := filepath.Join(dir, "main.zr")
	src := `import { cos as coseno } from "c:math"
main() { unsafe({ level: "unstructured" }) { stdo.line(coseno(0.0)) } }`
	if _, err := CompileSource(entry, src); err != nil {
		t.Fatal(err)
	}
	if _, err := CompileSource(entry, strings.Replace(src, "c:math", "c:zr_no_such_header", 1)); err == nil || !strings.Contains(err.Error(), "missing C header zr_no_such_header.h") {
		t.Fatal(err)
	}
	t.Setenv("PATH", dir)
	a := Analyze(entry, map[string]string{entry: src})
	if len(a.Diagnostics) != 0 || len(a.Files) != 2 || a.Files[0].Imports[0].Target != a.Files[1] {
		t.Fatalf("snapshot analysis: %v", a.Diagnostics)
	}
}

func TestCPointLibrary(t *testing.T) {
	for _, tool := range []string{"clang", "ar"} {
		if _, err := exec.LookPath(tool); err != nil {
			t.Skip(err)
		}
	}
	dir := t.TempDir()
	t.Setenv("ZERULEAN_RUNNER", "local")
	t.Setenv("HOME", dir)
	t.Setenv("XDG_CACHE_HOME", dir)
	entry := preparePointLibrary(t, &Runner{Kind: "local"}, filepath.Join(root, "modules", "c_point", "main.zr"))
	cfg, err := readConfig(entry)
	if err != nil {
		t.Fatal(err)
	}
	src, err := os.ReadFile(entry)
	if err != nil {
		t.Fatal(err)
	}
	out, err := compileConfigured(entry, string(src), Options{}, cfg)
	if err != nil {
		t.Fatal(err)
	}
	if len(cfg.cLibDirs) != 1 || !strings.Contains(out.Bridges["cbridge"], `#[link(name = "point")]`) || !strings.Contains(out.Bridges["cbridge"], "fn foreign0(a0: Record0, a1: i32) -> Record0") {
		t.Fatalf("enlace: %v\n%s", cfg.cLibDirs, out.Bridges["cbridge"])
	}
	if info, err := os.Stat(filepath.Join(cfg.cLibDirs[0], "libpoint.a")); err != nil || info.Size() == 0 {
		t.Fatalf("libpoint.a: %v", err)
	}
	want, err := os.ReadFile(filepath.Join(root, "modules", "c_point.rs"))
	if err != nil || string(want) != out.Code {
		t.Fatalf("actual AST differs from snapshot: %v\n%s", err, out.Code)
	}
}

func TestAutomaticClangWithoutCargo(t *testing.T) {
	dir := t.TempDir()
	for _, k := range []string{"HOME", "XDG_CACHE_HOME", "PATH"} {
		t.Setenv(k, dir)
	}
	t.Setenv("ZERULEAN_RUNNER", "")
	script := `#!/bin/sh
case "$*" in
 *-ast-dump=json*) echo '{"kind":"TranslationUnitDecl"}';;
esac
`
	if err := os.WriteFile(filepath.Join(dir, "clang"), []byte(script), 0755); err != nil {
		t.Fatal(err)
	}
	if _, err := clangHeader(filepath.Join(dir, "main.zr"))(cLibrary{Header: "api.h"}); err != nil {
		t.Fatal(err)
	}
}
