package check

import (
	"strings"
	"testing"

	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

func TestTaskCallWarningScopes(t *testing.T) {
	for _, tt := range []struct {
		name       string
		source     string
		orphanLine int
	}{
		{"wait in rescue handles captured task", `value(): i32 { return 1 }
main() {
 outer := async value()
 task := async value() rescue { _ := outer.wait(); return 0 }
 _ := task.wait()
}`, 0},
		{"stored task warns when nobody waits", `value(): i32 { return 1 }
main() {
 stored := async value()
}`, 3},
		{"direct arguments can wait inside the task", `value(): i32 { return 1 }
read(n: i32): i32 { return n }
ready(): bool => true
main() {
 outer := async value()
 task := async read(if ready() { n, err := outer.wait(); if err != nil { raise err }; return n } else => 0)
 _ := task.wait()
}`, 0},
		{"discarded task warns", `value(): i32 { return 1 }
main() {
 async value()
}`, 3},
	} {
		t.Run(tt.name, func(t *testing.T) {
			file, errs := syntax.Parse(tt.source)
			if len(errs) != 0 {
				t.Fatal(errs)
			}
			file.Path = "tasks.zr"
			_, diagnostics := Check(file)
			var orphanLines []int
			for _, diagnostic := range diagnostics {
				if diagnostic.Severity != syntax.Warning {
					t.Fatalf("unexpected error: %v", diagnostic)
				}
				if strings.Contains(diagnostic.Msg, "orphaned task") {
					orphanLines = append(orphanLines, diagnostic.Pos.Line)
				} else {
					t.Fatalf("unexpected warning: %v", diagnostic)
				}
			}
			if tt.orphanLine == 0 {
				if len(orphanLines) != 0 {
					t.Fatalf("caller joined task, orphan warnings on lines %v", orphanLines)
				}
			} else if len(orphanLines) != 1 || orphanLines[0] != tt.orphanLine {
				t.Fatalf("want orphan warning on line %d, got lines %v", tt.orphanLine, orphanLines)
			}
		})
	}
}
