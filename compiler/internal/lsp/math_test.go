package lsp

import (
	"encoding/json"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestNumberMathHoverAndDefinition(t *testing.T) {
	path := filepath.Join(t.TempDir(), "main.zr")
	src := `import { pow as potencia, Math as Mate, PI, TAU as tau, E } from "zr:math"
power<T: Integer>(x: T): T => potencia(x, 3)
main() {
  stdo.line(Mate:pow(2.0f32, 3))
  stdo.line(Mate:isFinite(PI))
  stdo.line(power(2u32))
  stdo.line(tau)
  stdo.line(E)
}`
	c := newConversation(t)
	c.open(path, src)
	tests := []struct {
		site   string
		offset int
		want   string
		docs   string
		source string
	}{
		{"potencia(x, 3)", 0, "pow<T, N>(x: T, n: N): T", "Eleva el número", "pub pow<"},
		{"Mate:pow(", 5, "Math:pow<T, N>(x: T, n: N): T", "Eleva el número", "pub Math:pow<"},
		{"Mate:isFinite(", 5, "Math:isFinite<T>(x: T): bool", "número es finito", "pub Math:isFinite<"},
		{"Finite(PI)", 7, "PI!: f64", "circunferencia", "pub PI!"},
		{"line(tau)", 5, "TAU!: f64", "vuelta completa", "pub TAU!"},
		{"line(E)", 5, "E!: f64", "Euler", "pub E!"},
	}
	hovers := make([]int, len(tests))
	definitions := make([]int, len(tests))
	for i, test := range tests {
		hovers[i] = c.at("hover", path, src, test.site, test.offset)
		definitions[i] = c.at("definition", path, src, test.site, test.offset)
	}
	messages := c.finish()
	if ds := diagnostics(t, messages, path); len(ds) != 1 || len(ds[0]) != 0 {
		t.Fatalf("diagnósticos de matemáticas: %v", ds)
	}
	for i, test := range tests {
		var hover struct {
			Contents struct{ Value string }
		}
		if err := json.Unmarshal(response(t, messages, hovers[i]), &hover); err != nil {
			t.Fatal(err)
		}
		if got := hover.Contents.Value; !strings.Contains(got, test.want) || !strings.Contains(got, test.docs) {
			t.Errorf("ayuda para %s: esperaba %q y %q, llegó %s", test.site, test.want, test.docs, got)
		}
		var loc location
		if err := json.Unmarshal(response(t, messages, definitions[i]), &loc); err != nil {
			t.Fatal(err)
		}
		path, err := uriPath(loc.URI)
		if err != nil {
			t.Fatalf("definición para %s: %v", test.site, err)
		}
		source, err := os.ReadFile(path)
		if err != nil {
			t.Fatal(err)
		}
		lines := strings.Split(string(source), "\n")
		if line := loc.Range.Start.Line; line >= len(lines) || !strings.HasPrefix(lines[line], test.source) {
			t.Errorf("definición para %s: esperaba %q en %v", test.site, test.source, loc)
		}
	}
}
