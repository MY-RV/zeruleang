package driver

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestBorrowedYieldRuntimes(t *testing.T) {
	mustRunner(t)
	source, err := os.ReadFile(filepath.Join(root, "protocols", "borrowed_yield.zr"))
	if err != nil {
		t.Fatal(err)
	}
	want, err := os.ReadFile(filepath.Join(root, "protocols", "borrowed_yield.out"))
	if err != nil {
		t.Fatal(err)
	}
	taskRuntimes(t, func(t *testing.T, runtime string) {
		if got := runTaskRuntimeSource(t, runtime, string(source)); got != string(want) {
			t.Fatalf("stdout=%q want=%q", got, want)
		}
	})
}

func TestPlainStringMethodsHaveNoRuntime(t *testing.T) {
	code, err := Compile(filepath.Join(root, "text", "string_plain.zr"))
	if err != nil {
		t.Fatal(err)
	}
	if strings.Contains(code, "mod zr_rt") {
		t.Fatal("pure text methods do not need the runtime")
	}
}
