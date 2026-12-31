package driver

import (
	"context"
	"flag"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

var update = flag.Bool("update", false, "rewrite the expected .rs files")

const root = "../../testdata"

// Cada tema contiene casos nombre.zr o nombre/main.zr. El sufijo .err marca los negativos.
func programFiles(t *testing.T, kind string) []string {
	t.Helper()
	files, err := filepath.Glob(filepath.Join(root, "*", "*.zr"))
	if err != nil {
		t.Fatal(err)
	}
	modules, err := filepath.Glob(filepath.Join(root, "*", "*", "main.zr"))
	if err != nil {
		t.Fatal(err)
	}
	files = append(files, modules...)
	files = slices.DeleteFunc(files, func(path string) bool {
		return strings.HasSuffix(programBase(path), ".err") != (kind == "err")
	})
	if len(files) == 0 {
		t.Fatalf("no cases of type %s", kind)
	}
	slices.Sort(files)
	return files
}

func programBase(path string) string {
	if filepath.Base(path) == "main.zr" {
		return filepath.Dir(path)
	}
	return strings.TrimSuffix(path, ".zr")
}

// TestGolden compara el crate completo con el .rs del programa.
func TestGolden(t *testing.T) {
	files := programFiles(t, "ok")
	for _, f := range files {
		t.Run(strings.TrimPrefix(f, root+string(filepath.Separator)), func(t *testing.T) {
			got, err := CompileWithOptions(f, Options{readCHeader: fixtureCHeader})
			if err != nil {
				t.Fatalf("does not compile:\n%v", err)
			}
			want := programBase(f) + ".rs"
			if *update {
				if err := os.WriteFile(want, []byte(got), 0o644); err != nil {
					t.Fatal(err)
				}
				return
			}
			exp, err := os.ReadFile(want)
			if err != nil {
				t.Fatalf("missing %s (run go test ./internal/driver -run TestGolden -update)", want)
			}
			if string(exp) != got {
				t.Errorf("Rust differs from %s:\n%s", want, got)
			}
		})
	}
}

func TestUnusedSourcePreludeKeepsRust(t *testing.T) {
	src := `struct Dato { n: i32 }
Dato.leer(): i32 => n
main() {
  stdo.line("Box")
  d: Dato? = Dato { n: 7 }
  stdo.line(d?.leer())
}`
	got, err := CompileSource("main.zr", src)
	if err != nil {
		t.Fatal(err)
	}
	want, err := CompileSource("main.zr", strings.Replace(src, `"Box"`, `"Otro"`, 1))
	if err != nil {
		t.Fatal(err)
	}
	if got != strings.Replace(want, `"Otro"`, `"Box"`, 1) {
		t.Errorf("mentioning Box as text changed the Rust output:\n%s", got)
	}
}

var diagLine = regexp.MustCompile(`^(.+):(\d+):\d+: error: (.*)$`)

type errorLine struct {
	file string
	line int
}

// TestErrors comprueba también los diagnósticos de archivos importados.
func TestErrors(t *testing.T) {
	for _, f := range programFiles(t, "err") {
		t.Run(strings.TrimPrefix(f, root+string(filepath.Separator)), func(t *testing.T) {
			sources := []string{f}
			if filepath.Base(f) == "main.zr" {
				sources = nil
				err := filepath.WalkDir(filepath.Dir(f), func(path string, d fs.DirEntry, err error) error {
					if err != nil {
						return err
					}
					if d.IsDir() && strings.HasPrefix(d.Name(), ".") {
						return filepath.SkipDir
					}
					if !d.IsDir() && filepath.Ext(path) == ".zr" {
						sources = append(sources, path)
					}
					return nil
				})
				if err != nil {
					t.Fatal(err)
				}
			}
			want := map[errorLine][]string{}
			for _, path := range sources {
				src, err := os.ReadFile(path)
				if err != nil {
					t.Fatal(err)
				}
				for i, l := range strings.Split(string(src), "\n") {
					if markers := diagnosticMarkers(l, "ERROR"); len(markers) > 0 {
						want[errorLine{filepath.Clean(path), i + 1}] = markers
					}
				}
			}
			_, err := CompileWithOptions(f, Options{readCHeader: fixtureCHeader})
			d, ok := err.(*Diagnostics)
			if !ok {
				t.Fatalf("expected Zerulean errors, got %v", err)
			}
			got := map[errorLine][]string{}
			for _, l := range strings.Split(d.Text, "\n") {
				if m := diagLine.FindStringSubmatch(l); m != nil {
					n, _ := strconv.Atoi(m[2])
					key := errorLine{filepath.Clean(m[1]), n}
					got[key] = append(got[key], m[3])
				}
			}
			if len(got) == 0 {
				t.Fatalf("diagnostics are missing locations: %s", d.Text)
			}
			checkDiagnostics(t, "error", want, got)
		})
	}
}

// TestRun: compila con cargo y compara la salida con x.out. Se salta sin Rust.
func TestRun(t *testing.T) {
	if _, err := FindCargo(); err != nil {
		t.Skip("cargo unavailable: install Rust to run the executables")
	}
	files := programFiles(t, "ok")
	for _, f := range files {
		t.Run(strings.TrimPrefix(f, root+string(filepath.Separator)), func(t *testing.T) {
			t.Parallel()
			exp, err := os.ReadFile(programBase(f) + ".out")
			if err != nil {
				t.Fatal(err)
			}
			entry := f
			if programBase(f) == filepath.Join(root, "modules", "c_point") {
				entry = preparePointLibrary(t, mustRunner(t), f)
			}
			bin, err := Build(entry, false)
			if err != nil && strings.Contains(err.Error(), "use Clang or a cc that supports") {
				t.Skip(err)
			}
			if err != nil {
				t.Fatal(err)
			}
			cleanBuild(t, bin)
			ctx, cancel := context.WithTimeout(context.Background(), 20*time.Second)
			defer cancel()
			out, err := mustRunner(t).ExecCmd(ctx, nil, bin).Output()
			if err != nil {
				t.Fatal(err)
			}
			if string(out) != string(exp) {
				t.Errorf("output differs:\n--- got\n%s--- expected\n%s", out, exp)
			}
		})
	}
}

func TestCompileSourceImportedDiagnostic(t *testing.T) {
	dir := sharedTempDir(t)
	dep := filepath.Join(dir, "broken.zr")
	source := "itn value(): i32 { return absent() }\n"
	if err := os.WriteFile(dep, []byte(source), 0o644); err != nil {
		t.Fatal(err)
	}
	_, err := CompileSource(filepath.Join(dir, "main.zr"), "import { value } from \"./broken\"\nmain() { stdo.line(value()) }\n")
	d, ok := err.(*Diagnostics)
	if !ok {
		t.Fatalf("expected a diagnostic, got %v", err)
	}
	if !strings.Contains(d.Text, dep+":1:") || !strings.Contains(d.Text, strings.TrimSpace(source)) {
		t.Fatalf("incorrect location or source: %s", d.Text)
	}
}

func TestDiagnosticColumnsAndDuplicates(t *testing.T) {
	e := syntax.Error{Pos: syntax.Pos{Line: 1, Col: 14}, Msg: "missing"}
	w := e
	w.Severity = syntax.Warning
	got := Format("a.zr", "  año := 1; noExiste()", []syntax.Error{e, e, w})
	if strings.Count(got, "a.zr:1:13:") != 2 || strings.Count(got, "error: missing") != 1 || strings.Count(got, "warning: missing") != 1 || strings.Count(got, "\n                ^\n") != 2 {
		t.Fatal(got)
	}
}
