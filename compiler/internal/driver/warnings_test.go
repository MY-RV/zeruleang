package driver

import (
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"
	"testing"
)

var diagnosticMarker = regexp.MustCompile(`// (WARNING|ERROR):`)
var warningLine = regexp.MustCompile(`^(.+):(\d+):\d+: warning: (.*)$`)

func TestWarnings(t *testing.T) {
	for _, kind := range []string{"ok", "err"} {
		for _, file := range programFiles(t, kind) {
			t.Run(kind+"/"+strings.TrimPrefix(file, root+string(filepath.Separator)), func(t *testing.T) {
				sources := []string{file}
				if filepath.Base(file) == "main.zr" {
					sources = nil
					if err := filepath.WalkDir(filepath.Dir(file), func(path string, d fs.DirEntry, err error) error {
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
					}); err != nil {
						t.Fatal(err)
					}
				}
				want := map[errorLine][]string{}
				for _, source := range sources {
					data, err := os.ReadFile(source)
					if err != nil {
						t.Fatal(err)
					}
					for index, line := range strings.Split(string(data), "\n") {
						if markers := diagnosticMarkers(line, "WARNING"); len(markers) > 0 {
							want[errorLine{filepath.Clean(source), index + 1}] = markers
						}
					}
				}
				var diagnostics strings.Builder
				_, _ = CompileWithOptions(file, Options{readCHeader: fixtureCHeader, Warnings: func(text string) { diagnostics.WriteString(text) }})
				got := map[errorLine][]string{}
				for _, line := range strings.Split(diagnostics.String(), "\n") {
					if match := warningLine.FindStringSubmatch(line); match != nil {
						n, _ := strconv.Atoi(match[2])
						key := errorLine{filepath.Clean(match[1]), n}
						got[key] = append(got[key], match[3])
					}
				}
				checkDiagnostics(t, "warning", want, got)
			})
		}
	}
}

func TestGenericRescueHasNoOrphanWarning(t *testing.T) {
	var warnings strings.Builder
	source := `main() { async safe(1) }
safe<T>(value: *T) { raise "caught" } rescue(e) {}`
	_, err := CompileSourceWithOptions("test.zr", source, Options{Warnings: func(text string) { warnings.WriteString(text) }})
	if err != nil || warnings.Len() != 0 {
		t.Fatalf("err=%v warnings=%s", err, warnings.String())
	}
}

func diagnosticMarkers(line, kind string) []string {
	indexes := diagnosticMarker.FindAllStringSubmatchIndex(line, -1)
	var out []string
	for i, match := range indexes {
		if line[match[2]:match[3]] != kind {
			continue
		}
		end := len(line)
		if i+1 < len(indexes) {
			end = indexes[i+1][0]
		}
		marker := strings.TrimSpace(line[match[1]:end])
		out = append(out, strings.TrimSuffix(marker, " */"))
	}
	return out
}

func checkDiagnostics(t *testing.T, kind string, want, got map[errorLine][]string) {
	t.Helper()
	for line, expected := range want {
		actual := got[line]
		consumed := make([]bool, len(actual))
		for _, marker := range expected {
			found := false
			for i, message := range actual {
				if !consumed[i] && strings.Contains(message, marker) {
					consumed[i], found = true, true
					break
				}
			}
			if !found {
				t.Errorf("%s:%d: expected %s %q, got %q", line.file, line.line, kind, marker, actual)
			}
		}
		for i, message := range actual {
			if !consumed[i] {
				t.Errorf("%s:%d: unexpected %s %q", line.file, line.line, kind, message)
			}
		}
	}
	for line, messages := range got {
		if _, ok := want[line]; !ok {
			t.Errorf("%s:%d: unexpected %s %q", line.file, line.line, kind, messages)
		}
	}
}

func TestDiagnosticSuggestionsCompile(t *testing.T) {
	const source = `import { sin } from "zr:math"
enum E { A = 1f32, B = 2f32 }
number(): i32 => 1
work() {}

main() {
  value, err := 4000000000u32 as u8
  if err != nil { stdo.line(err) }
  f := 2
  f1, err1 := f as f64
  if err1 != nil { raise err1 }
  sin(f1)
  n := number()
  _ := lock @n { async work() rescue(e) { stdo.line(e) } }
}`
	var warnings strings.Builder
	_, err := CompileSourceWithOptions("main.zr", source, Options{Warnings: func(text string) { warnings.WriteString(text) }})
	if err != nil || warnings.Len() != 0 {
		t.Fatalf("err=%v warnings=%s", err, warnings.String())
	}
}
