package driver

import (
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
	"time"

	"github.com/my-rv/zeruleang/internal/backend/rust"
	"github.com/my-rv/zeruleang/internal/zrrt"
)

// mustRunner devuelve el runner de pruebas; las pruebas que ejecutan Rust ya se saltan antes
// si no hay dónde compilar (FindCargo).
func mustRunner(t *testing.T) *Runner {
	t.Helper()
	r, err := FindRunner()
	if err != nil {
		t.Skip(err)
	}
	return r
}

// sharedTempDir es como t.TempDir(), pero dentro del repo: la VM de Lima solo ve el repo.
func sharedTempDir(t *testing.T) string {
	t.Helper()
	root, err := filepath.Abs("../../../.zer-tmp")
	if err != nil {
		t.Fatal(err)
	}
	if err := os.MkdirAll(root, 0o755); err != nil {
		t.Fatal(err)
	}
	dir, err := os.MkdirTemp(root, "t-")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { os.RemoveAll(dir) })
	return dir
}

// Cargo decide si recompilar por mtimes: un cambio en el programa debe verse en el binario.
func TestRebuildAfterChange(t *testing.T) {
	runner := mustRunner(t)
	path := filepath.Join(sharedTempDir(t), "main.zr")
	for _, n := range []string{"1", "2"} {
		if err := os.WriteFile(path, []byte("main() { stdo.line("+n+") }\n"), 0o644); err != nil {
			t.Fatal(err)
		}
		bin, err := BuildWithOptions(path, false, Options{Runtime: "std"})
		if err != nil {
			t.Fatal(err)
		}
		out, err := runner.ExecCmd(nil, nil, bin).Output()
		if err != nil || string(out) != n+"\n" {
			t.Fatalf("esperaba %s, salió %q (%v): binario viejo", n, out, err)
		}
	}
}

func TestZrrtMemory(t *testing.T) {
	for _, expr := range []string{"mem.create(1)", "mem.tryCreate(1)", "mem.alloc<i32>(2)", "mem.tryAlloc<i32>(2)"} {
		t.Run(expr, func(t *testing.T) {
			out, err := compileSource("mem.zr", "import { mem } from \"zr:memory\"\nmain() { x := "+expr+" }", Options{Runtime: "std"})
			if err != nil {
				t.Fatal(err)
			}
			if !out.NeedsZrrt {
				t.Fatalf("%s necesita zrrt incluso sin tomar direcciones", expr)
			}
		})
	}
}

func TestZrrtTransportLocal(t *testing.T) {
	entry := filepath.Join(t.TempDir(), "main.zr")
	const source = "main() { stdo.line(42) }\n"
	emission, err := compileSource(entry, source, Options{Runtime: "std"})
	if err != nil {
		t.Fatal(err)
	}
	if emission.NeedsZrrt || !strings.HasPrefix(emission.Code, "#![forbid(unsafe_code)]\n") || regexp.MustCompile(`\bunsafe\b`).MatchString(emission.Code) {
		t.Fatalf("emisión inesperada sin primitivas de zrrt:\n%s", emission.Code)
	}
	runner := &Runner{Kind: "local"}
	dir, err := runner.BuildDir(entry, "main")
	if err != nil {
		t.Fatal(err)
	}
	cfg := &projectConfig{}
	if err := writeCargoProject(runner, dir, cfg.manifest("main", manifestNeeds{}), "", emission); err != nil {
		t.Fatal(err)
	}
	manifest, err := runner.ReadFile(filepath.Join(dir, "Cargo.toml"))
	if err != nil || strings.Contains(string(manifest), "[dependencies]") {
		t.Fatalf("manifest ordinario: %q (%v)", manifest, err)
	}
	if _, err := os.Stat(filepath.Join(dir, "zrrt")); !os.IsNotExist(err) {
		t.Fatalf("se materializó zrrt sin necesitarlo: %v", err)
	}

	emission, err = compileSource(entry, "main() { x := 42; p := @x; unsafe { stdo.line(p@) } }", Options{Runtime: "std"})
	if err != nil {
		t.Fatal(err)
	}
	if !emission.NeedsZrrt || !strings.Contains(emission.Code, "::zrrt::pointer::Ptr") ||
		!strings.HasPrefix(emission.Code, "#![forbid(unsafe_code)]\n") || regexp.MustCompile(`\bunsafe\b`).MatchString(emission.Code) {
		t.Fatalf("emisión inesperada con punteros:\n%s", emission.Code)
	}
	toml := cfg.manifest("main", manifestNeeds{zrrt: emission.NeedsZrrt})
	apply := func() {
		t.Helper()
		if err := writeCargoProject(runner, dir, toml, "", emission); err != nil {
			t.Fatal(err)
		}
	}
	apply()
	assertCargoFile(t, runner, filepath.Join(dir, "Cargo.toml"), toml)
	assertCargoFile(t, runner, filepath.Join(dir, "src", "main.rs"), emission.Code)
	for _, name := range []string{"Cargo.toml", "src/lib.rs", "src/owner.rs", "src/buffer.rs", "src/lock.rs", "src/pointer.rs", "src/raw.rs", "src/atomic.rs", "src/wait.rs"} {
		want, err := zrrt.Files.ReadFile(name)
		if err != nil {
			t.Fatal(err)
		}
		assertCargoFile(t, runner, filepath.Join(dir, "zrrt", name), string(want))
	}
	if _, err := os.Stat(filepath.Join(dir, "zrrt", "tests")); !os.IsNotExist(err) {
		t.Fatalf("se materializaron las pruebas del runtime: %v", err)
	}
	lib := filepath.Join(dir, "zrrt", "src", "lib.rs")
	stamp := time.Unix(1000, 0)
	if err := os.Chtimes(lib, stamp, stamp); err != nil {
		t.Fatal(err)
	}
	apply()
	stat, err := os.Stat(lib)
	if err != nil {
		t.Fatal(err)
	}
	if !stat.ModTime().Equal(stamp) {
		t.Fatalf("se reescribió una fuente idéntica: %v", stat.ModTime())
	}
	if err := runner.Apply(map[string]string{lib: "// fuente previa"}, nil); err != nil {
		t.Fatal(err)
	}
	apply()
	want, err := zrrt.Files.ReadFile("src/lib.rs")
	if err != nil {
		t.Fatal(err)
	}
	assertCargoFile(t, runner, lib, string(want))
}

func TestZrrtTransportPrunesOldTree(t *testing.T) {
	for _, kind := range []string{"local", "lima"} {
		t.Run(kind, func(t *testing.T) {
			if kind == "lima" {
				// Ejecuta el mismo script de Apply con el mismo tar, sin arrancar una VM.
				for _, name := range []string{"bash", "tar"} {
					if _, err := exec.LookPath(name); err != nil {
						t.Skip(err)
					}
				}
				bin := t.TempDir()
				if err := os.WriteFile(filepath.Join(bin, "limactl"), []byte("#!/bin/sh\nshift 3\nexec \"$@\"\n"), 0o755); err != nil {
					t.Fatal(err)
				}
				t.Setenv("PATH", bin+string(os.PathListSeparator)+os.Getenv("PATH"))
			}
			dir := t.TempDir()
			runner := &Runner{Kind: kind, VM: "test"}
			runtimeDir := filepath.Join(dir, "zrrt")
			lib := filepath.Join(runtimeDir, "src", "lib.rs")
			oldOwner := filepath.Join(runtimeDir, "src", "owner", "mod.rs")
			oldLock := filepath.Join(runtimeDir, "src", "lock.rs", "mod.rs")
			buildOutput := filepath.Join(dir, "target", "debug", "main")
			libSource, err := zrrt.Files.ReadFile("src/lib.rs")
			if err != nil {
				t.Fatal(err)
			}
			if err := runner.Apply(map[string]string{
				lib:         string(libSource),
				oldOwner:    "// antiguo módulo owner",
				oldLock:     "// directorio que ocupa el lugar de un archivo",
				buildOutput: "compilación previa",
			}, nil); err != nil {
				t.Fatal(err)
			}
			stamp := time.Unix(1000, 0)
			if err := os.Chtimes(lib, stamp, stamp); err != nil {
				t.Fatal(err)
			}
			toml := (&projectConfig{}).manifest("main", manifestNeeds{zrrt: true})
			emission := rust.Emission{NeedsZrrt: true, Code: "#![forbid(unsafe_code)]\nfn main() {}\n"}
			if err := writeCargoProject(runner, dir, toml, "", emission); err != nil {
				t.Fatal(err)
			}
			if _, err := os.Lstat(filepath.Dir(oldOwner)); !os.IsNotExist(err) {
				t.Fatalf("quedó el módulo obsoleto %s: %v", oldOwner, err)
			}
			for _, name := range []string{"owner.rs", "buffer.rs", "lock.rs", "pointer.rs", "raw.rs", "atomic.rs", "wait.rs"} {
				want, err := zrrt.Files.ReadFile("src/" + name)
				if err != nil {
					t.Fatal(err)
				}
				assertCargoFile(t, runner, filepath.Join(runtimeDir, "src", name), string(want))
			}
			stat, err := os.Stat(lib)
			if err != nil {
				t.Fatal(err)
			}
			if !stat.ModTime().Equal(stamp) {
				t.Fatalf("se reescribió una fuente idéntica: %v", stat.ModTime())
			}
			assertCargoFile(t, runner, buildOutput, "compilación previa")
		})
	}
}

func TestZrrtCheckWithoutRunner(t *testing.T) {
	t.Setenv("ZERULEAN_RUNNER", "unavailable")
	if err := CheckWithOptions(filepath.Join(root, "memory", "runtime_boundary.zr"), Options{}); err != nil {
		t.Fatal(err)
	}
}

func TestZrrtImportInAnalysis(t *testing.T) {
	analysis := Analyze(filepath.Join(root, "memory", "runtime_boundary.err.zr"), nil)
	if len(analysis.Diagnostics) != 2 {
		t.Fatalf("diagnósticos inesperados: %v", analysis.Diagnostics)
	}
	for i, diagnostic := range analysis.Diagnostics {
		if diagnostic.Pos.Line != i+1 || diagnostic.Msg != "zrrt es interno del compilador" {
			t.Errorf("diagnóstico inesperado: %v", diagnostic)
		}
	}
}

func TestZrrtCargoRebuild(t *testing.T) {
	runner := mustRunner(t)
	entry := filepath.Join(sharedTempDir(t), "zrrt_transport.zr")
	name := crateName(entry)
	dir, err := runner.BuildDir(entry, name)
	if err != nil {
		t.Fatal(err)
	}
	cfg := &projectConfig{}
	emission := rust.Emission{
		NeedsZrrt: true,
		Code:      "#![forbid(unsafe_code)]\nfn main() { println!(\"{}\", zrrt::owner::Owned::new(1).get()); }\n",
	}
	toml := cfg.manifest(name, manifestNeeds{zrrt: emission.NeedsZrrt})
	vendor := VendorDirectory()
	if err := writeCargoProject(runner, dir, toml, vendor, emission); err != nil {
		t.Fatal(err)
	}
	src := filepath.Join(dir, "zrrt", "src")
	// Simula un proyecto ya compilado por una versión con otra estructura del crate.
	if err := runner.Apply(map[string]string{
		filepath.Join(src, "lib.rs"): "pub mod owner;\n",
		filepath.Join(src, "owner", "mod.rs"): `pub struct Owned(i32);
impl Owned {
    pub fn new(value: i32) -> Self { Self(value + 1) }
    pub fn get(&self) -> &i32 { &self.0 }
}
`,
	}, []string{filepath.Join(src, "owner.rs")}); err != nil {
		t.Fatal(err)
	}
	build := func(want string) {
		t.Helper()
		cmd := runner.CargoCmd(dir, nil, "build", "-q", "--offline", "--manifest-path", filepath.Join(dir, "Cargo.toml"))
		if out, err := cmd.CombinedOutput(); err != nil {
			t.Fatalf("Cargo: %v\n%s", err, out)
		}
		bin := filepath.Join(dir, "target", "debug", name)
		out, err := runner.ExecCmd(nil, nil, bin).Output()
		if err != nil || string(out) != want {
			t.Fatalf("esperaba %q, salió %q (%v)", want, out, err)
		}
	}
	build("2\n")
	if err := writeCargoProject(runner, dir, toml, vendor, emission); err != nil {
		t.Fatal(err)
	}
	build("1\n")
}

func assertCargoFile(t *testing.T, runner *Runner, path, want string) {
	t.Helper()
	got, err := runner.ReadFile(path)
	if err != nil || string(got) != want {
		t.Fatalf("archivo %s no coincide con la fuente (%v)", path, err)
	}
}
