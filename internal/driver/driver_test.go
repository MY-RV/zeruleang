package driver

import (
	"flag"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"
	"testing"
)

var update = flag.Bool("update", false, "reescribe los .rs esperados")

const root = "../../testdata"

// TestGolden: cada testdata/ok/x.zr genera exactamente x.rs.
func TestGolden(t *testing.T) {
	files, _ := filepath.Glob(filepath.Join(root, "ok", "*.zr"))
	if len(files) == 0 {
		t.Fatal("no hay casos")
	}
	for _, f := range files {
		t.Run(filepath.Base(f), func(t *testing.T) {
			got, err := Compile(f)
			if err != nil {
				t.Fatalf("no compiló:\n%v", err)
			}
			want := strings.TrimSuffix(f, ".zr") + ".rs"
			if *update {
				os.WriteFile(want, []byte(got), 0o644)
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
var diagLine = regexp.MustCompile(`^[^:\n]+:(\d+):\d+: error: (.*)$`)

// TestErrors: cada línea con "// ERROR: texto" debe dar un error que contenga texto,
// y no puede haber errores en otras líneas.
func TestErrors(t *testing.T) {
	files, _ := filepath.Glob(filepath.Join(root, "err", "*.zr"))
	for _, f := range files {
		t.Run(filepath.Base(f), func(t *testing.T) {
			src, _ := os.ReadFile(f)
			want := map[int]string{}
			for i, l := range strings.Split(string(src), "\n") {
				if m := errMark.FindStringSubmatch(l); m != nil {
					want[i+1] = strings.TrimSpace(m[1])
				}
			}
			_, err := Compile(f)
			d, ok := err.(*Diagnostics)
			if !ok {
				t.Fatalf("esperaba errores de zerulean, llegó %v", err)
			}
			got := map[int][]string{}
			for _, l := range strings.Split(d.Text, "\n") {
				if m := diagLine.FindStringSubmatch(l); m != nil {
					n, _ := strconv.Atoi(m[1])
					got[n] = append(got[n], m[2])
				}
			}
			for line, w := range want {
				found := false
				for _, g := range got[line] {
					if strings.Contains(g, w) {
						found = true
					}
				}
				if !found {
					t.Errorf("línea %d: esperaba %q, llegó %q", line, w, got[line])
				}
			}
			for line, gs := range got {
				if _, ok := want[line]; !ok {
					t.Errorf("línea %d: error inesperado %q", line, gs)
				}
			}
		})
	}
}

// TestRun: compila con cargo y compara la salida con x.out. Se salta sin Rust.
func TestRun(t *testing.T) {
	if _, err := exec.LookPath("cargo"); err != nil {
		t.Skip("sin cargo: instala Rust para correr los ejecutables")
	}
	files, _ := filepath.Glob(filepath.Join(root, "ok", "*.zr"))
	for _, f := range files {
		outFile := strings.TrimSuffix(f, ".zr") + ".out"
		exp, err := os.ReadFile(outFile)
		if err != nil {
			continue
		}
		t.Run(filepath.Base(f), func(t *testing.T) {
			bin, err := Build(f, false)
			if err != nil {
				t.Fatal(err)
			}
			out, err := exec.Command(bin).Output()
			if err != nil {
				t.Fatal(err)
			}
			if string(out) != string(exp) {
				t.Errorf("salida distinta:\n--- obtuve\n%s--- esperaba\n%s", out, exp)
			}
		})
	}
}
