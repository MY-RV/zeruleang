package driver

import (
	"context"
	"flag"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"sort"
	"strconv"
	"strings"
	"testing"
	"time"
)

var update = flag.Bool("update", false, "reescribe los .rs esperados")

const root = "../../testdata"

// programFiles incluye casos de un archivo y directorios con main.zr.
func programFiles(t *testing.T, kind string) []string {
	t.Helper()
	files, err := filepath.Glob(filepath.Join(root, kind, "*.zr"))
	if err != nil {
		t.Fatal(err)
	}
	modules, err := filepath.Glob(filepath.Join(root, kind, "*", "main.zr"))
	if err != nil {
		t.Fatal(err)
	}
	files = append(files, modules...)
	sort.Strings(files)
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
	if len(files) == 0 {
		t.Fatal("no hay casos")
	}
	for _, f := range files {
		t.Run(strings.TrimPrefix(f, filepath.Join(root, "ok")+string(filepath.Separator)), func(t *testing.T) {
			got, err := Compile(f)
			if err != nil {
				t.Fatalf("no compiló:\n%v", err)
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
				t.Fatalf("falta %s (corre go test ./... -update)", want)
			}
			if string(exp) != got {
				t.Errorf("Rust distinto a %s:\n%s", want, got)
			}
		})
	}
}

var errMark = regexp.MustCompile(`// ERROR: (.*)$`)
var diagLine = regexp.MustCompile(`^(.+):(\d+):\d+: error: (.*)$`)

type errorLine struct {
	file string
	line int
}

// TestErrors comprueba también los diagnósticos de archivos importados.
func TestErrors(t *testing.T) {
	for _, f := range programFiles(t, "err") {
		t.Run(strings.TrimPrefix(f, filepath.Join(root, "err")+string(filepath.Separator)), func(t *testing.T) {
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
			want := map[errorLine]string{}
			for _, path := range sources {
				src, err := os.ReadFile(path)
				if err != nil {
					t.Fatal(err)
				}
				for i, l := range strings.Split(string(src), "\n") {
					if m := errMark.FindStringSubmatch(l); m != nil {
						want[errorLine{filepath.Clean(path), i + 1}] = strings.TrimSpace(m[1])
					}
				}
			}
			_, err := Compile(f)
			d, ok := err.(*Diagnostics)
			if !ok {
				t.Fatalf("esperaba errores de zerulean, llegó %v", err)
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
				t.Fatalf("diagnósticos sin ubicación: %s", d.Text)
			}
			for line, w := range want {
				found := false
				for _, g := range got[line] {
					if strings.Contains(g, w) {
						found = true
					}
				}
				if !found {
					t.Errorf("%s:%d: esperaba %q, llegó %q", line.file, line.line, w, got[line])
				}
			}
			for line, gs := range got {
				if _, ok := want[line]; !ok {
					t.Errorf("%s:%d: error inesperado %q", line.file, line.line, gs)
				}
			}
		})
	}
}

// TestRun: compila con cargo y compara la salida con x.out. Se salta sin Rust.
func TestRun(t *testing.T) {
	if _, err := FindCargo(); err != nil {
		t.Skip("sin cargo: instala Rust para correr los ejecutables")
	}
	files := programFiles(t, "ok")
	for _, f := range files {
		outFile := programBase(f) + ".out"
		exp, err := os.ReadFile(outFile)
		if err != nil {
			continue
		}
		t.Run(strings.TrimPrefix(f, filepath.Join(root, "ok")+string(filepath.Separator)), func(t *testing.T) {
			bin, err := BuildWithOptions(f, false, Options{Runtime: "std"})
			if err != nil {
				t.Fatal(err)
			}
			ctx, cancel := context.WithTimeout(context.Background(), 20*time.Second)
			defer cancel()
			out, err := exec.CommandContext(ctx, bin).Output()
			if err != nil {
				t.Fatal(err)
			}
			if string(out) != string(exp) {
				t.Errorf("salida distinta:\n--- obtuve\n%s--- esperaba\n%s", out, exp)
			}
		})
	}
}

func TestCompileSourceImportedDiagnostic(t *testing.T) {
	dir := t.TempDir()
	dep := filepath.Join(dir, "broken.zr")
	source := "itn value(): i32 { return absent() }\n"
	if err := os.WriteFile(dep, []byte(source), 0o644); err != nil {
		t.Fatal(err)
	}
	_, err := CompileSource(filepath.Join(dir, "main.zr"), "import { value } from \"./broken\"\nmain() { stdo.line(value()) }\n")
	d, ok := err.(*Diagnostics)
	if !ok {
		t.Fatalf("esperaba diagnóstico, llegó %v", err)
	}
	if !strings.Contains(d.Text, dep+":1:") || !strings.Contains(d.Text, strings.TrimSpace(source)) {
		t.Fatalf("ubicación o fuente incorrecta: %s", d.Text)
	}
}
