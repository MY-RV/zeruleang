package driver

import (
	"bytes"
	"context"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
	"time"
)

func runRefSource(t *testing.T, source, runtime string, release bool) (string, string, error) {
	t.Helper()
	file := filepath.Join(sharedTempDir(t), "refs.zr")
	if err := os.WriteFile(file, []byte(source), 0644); err != nil {
		t.Fatal(err)
	}
	binary, err := BuildWithOptions(file, release, Options{Runtime: runtime})
	if err != nil {
		t.Fatal(err)
	}
	ctx, cancel := context.WithTimeout(context.Background(), 20*time.Second)
	defer cancel()
	command := mustRunner(t).ExecCmd(ctx, nil, binary)
	var stdout, stderr bytes.Buffer
	command.Stdout = &stdout
	command.Stderr = &stderr
	err = command.Run()
	if ctx.Err() != nil {
		t.Fatalf("programa bloqueado: %v; stdout=%q stderr=%q", ctx.Err(), stdout.String(), stderr.String())
	}
	return stdout.String(), stderr.String(), err
}
func TestRefsRuntimes(t *testing.T) {
	for _, fixture := range []string{"refs", "refs_values", "refs_access"} {
		source, err := os.ReadFile(filepath.Join(root, "ok", fixture+".zr"))
		if err != nil {
			t.Fatal(err)
		}
		expected, err := os.ReadFile(filepath.Join(root, "ok", fixture+".out"))
		if err != nil {
			t.Fatal(err)
		}
		for _, runtime := range []string{"std", "tokio"} {
			for _, release := range []bool{false, true} {
				name := runtime + "/dev"
				if release {
					name = runtime + "/release"
				}
				t.Run(fixture+"/"+name, func(t *testing.T) {
					out, stderr, err := runRefSource(t, string(source), runtime, release)
					if err != nil || out != string(expected) || stderr != "" {
						t.Fatalf("out=%q stderr=%q error=%v", out, stderr, err)
					}
				})
			}
		}
	}
}

func TestRefsSynchronousRescue(t *testing.T) {
	source, err := os.ReadFile(filepath.Join(root, "ok", "refs_access.zr"))
	if err != nil {
		t.Fatal(err)
	}
	code, err := CompileSource("refs_access.zr", string(source))
	if err != nil {
		t.Fatal(err)
	}
	if strings.Contains(code, "catch_future(async {") {
		t.Fatal("rescue dentro de lock introdujo un await mientras vive el guard")
	}
}

// Each OS thread holds one piece while waiting for its sibling to enter the other
// piece. A hidden aggregate lock would deadlock instead of producing 2.
func TestRefsIndependentPieces(t *testing.T) {
	source := `struct State { left: i32; right: i32 }
struct Gate { a: bool; b: bool }
main() {
 state := ref(State { left: 0, right: 0 })
 gate := ref(Gate { a: false, b: false }, { autolock: true })
 first := ref(state); second := ref(state)
 ga := ref(gate); gb := ref(gate)
 a := thread { lock(first.left) { ga.a = true; for !ga.b { }; first.left += 1 } }
 b := thread { lock(second.right) { gb.b = true; for !gb.a { }; second.right += 1 } }
 a.wait(); b.wait()
 stdo.line(state.left + state.right)
}`
	for _, runtime := range []string{"std", "tokio"} {
		t.Run(runtime, func(t *testing.T) {
			out, stderr, err := runRefSource(t, source, runtime, false)
			if err != nil || out != "2\n" || stderr != "" {
				t.Fatalf("out=%q stderr=%q error=%v", out, stderr, err)
			}
		})
	}
}
func TestRefsDeadlock(t *testing.T) {
	source := `struct Counter { n: i32 }
main() {
 c := ref(Counter { n: 0 })
 alias := ref(c)
 lock(c) { lock(alias) { alias.n += 1 } }
}`
	out, stderr, err := runRefSource(t, source, "std", false)
	if err == nil || out != "" || !strings.Contains(stderr, "deadlock:") || !strings.Contains(stderr, "candado") || !strings.Contains(stderr, "tarea") {
		t.Fatalf("out=%q stderr=%q error=%v", out, stderr, err)
	}
}
func TestRefsDeadlockBetweenThreads(t *testing.T) {
	source := `struct Counter { n: i32 }
struct Gate { a: bool; b: bool }
main() {
 left := ref(Counter { n: 0 }); right := ref(Counter { n: 0 })
 gate := ref(Gate { a: false, b: false }, { autolock: true })
 la := ref(left); lb := ref(left); ra := ref(right); rb := ref(right)
 ga := ref(gate); gb := ref(gate)
 a := thread { lock(la) { ga.a = true; for !ga.b { }; lock(ra) { ra.n += 1 } } }
 b := thread { lock(rb) { gb.b = true; for !gb.a { }; lock(lb) { lb.n += 1 } } }
 _, aErr := a.wait(); _, bErr := b.wait()
 stdo.line(aErr); stdo.line(bErr)
}`
	for _, runtime := range []string{"std", "tokio"} {
		t.Run(runtime, func(t *testing.T) {
			out, stderr, err := runRefSource(t, source, runtime, false)
			if err != nil || stderr != "" || strings.Count(out, "deadlock:") != 1 || !strings.Contains(out, "nil\n") || strings.Count(out, "tarea") < 2 || strings.Count(out, "candado") < 2 {
				t.Fatalf("out=%q stderr=%q error=%v", out, stderr, err)
			}
			ids := map[string]bool{}
			for _, match := range regexp.MustCompile(`tarea ([0-9]+)`).FindAllStringSubmatch(out, -1) {
				ids[match[1]] = true
			}
			if len(ids) != 2 || ids["0"] {
				t.Fatalf("el deadlock debe identificar las dos tareas: %q", out)
			}
		})
	}
}
