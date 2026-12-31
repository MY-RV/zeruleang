package driver

import (
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func TestGoldenSafeRust(t *testing.T) {
	keyword := regexp.MustCompile(`\bunsafe\b`)
	files, err := filepath.Glob(filepath.Join(root, "*", "*.rs"))
	if err != nil {
		t.Fatal(err)
	}
	if len(files) == 0 {
		t.Fatal("no golden files")
	}
	for _, path := range files {
		code, err := os.ReadFile(path)
		if err != nil {
			t.Fatal(err)
		}
		if !strings.HasPrefix(string(code), "#![forbid(unsafe_code)]\n") {
			t.Errorf("%s: missing forbid(unsafe_code) at the start", path)
		}
		if keyword.Match(code) {
			t.Errorf("%s: contains unsafe", path)
		}
	}
}

func TestDeferStraightLine(t *testing.T) {
	code, err := CompileSource("plain.zr", `struct Counter { n: i32 }
set(value: &Counter) { defer { value.n = 9 }; value.n = 2 }
main() { value := Counter { n: 0 }; set(value); stdo.line(value.n) }`)
	if err != nil {
		t.Fatal(err)
	}
	if strings.Contains(code, "mod zr_rt") {
		t.Fatal("defer without failures added the runtime")
	}
	start := strings.Index(code, "fn set(")
	end := strings.Index(code[start:], "\n}") + start
	body := code[start:end]
	for _, machinery := range []string{"catch_unwind", "Live<", "Vec", "Box", "cleanup("} {
		if strings.Contains(body, machinery) {
			t.Fatalf("defer without failures introduced %s:\n%s", machinery, body)
		}
	}
	first, last := strings.Index(body, "value.n = 2;"), strings.Index(body, "value.n = 9;")
	if first < 0 || last < first {
		t.Fatalf("cleanup out of order:\n%s", body)
	}
}

func TestDeferBorrowedArrow(t *testing.T) {
	mustRunner(t)
	source := `main(){ x:=1; f:=()=>x; defer# stdo.line("done"); stdo.line(f()) }`
	out, stderr, err := runRefSource(t, source, "std", false)
	if err != nil || stderr != "" || out != "1\ndone\n" {
		t.Fatalf("out=%q stderr=%q error=%v", out, stderr, err)
	}
}

func TestDeferMovedLocalReinitialization(t *testing.T) {
	mustRunner(t)
	source := `consume(x: *text) { stdo.line(x) }
pair(): text, text { return "c", "d" }
main() { defer stdo.line("done"); x := "a"; consume(x); x = "b"; stdo.line(x); y := "z"; consume(x); consume(y); x, y = pair(); stdo.line("{x} {y}") }`
	out, stderr, err := runRefSource(t, source, "std", false)
	if err != nil || stderr != "" || out != "a\nb\nb\nz\nc d\ndone\n" {
		t.Fatalf("out=%q stderr=%q error=%v", out, stderr, err)
	}
}

func TestDeferCleanupBeforeReturnDisposal(t *testing.T) {
	mustRunner(t)
	source := `struct R { n: i32 }
R.[dispose]() { stdo.line("drop") }
f(): R { defer stdo.line("first"); defer { raise "cleanup" }; return R { n: 0 } }
main(){ { value := f() } rescue(e) { stdo.line(e) } }`
	out, stderr, err := runRefSource(t, source, "std", false)
	if err != nil || stderr != "" || out != "first\ndrop\ncleanup\n" {
		t.Fatalf("out=%q stderr=%q error=%v", out, stderr, err)
	}
}

func TestDeferBorrowedViews(t *testing.T) {
	mustRunner(t)
	source := `suffix(value: text): text { tail := value[1..]; return tail }
main() {
    defer stdo.line("done")
    first := "xalpha"
    second := "xbeta"
    content := suffix(first)
    copied := clone content
    stdo.line(content)
    content = suffix(second)
    first = "unused"
    stdo.line(content)
    stdo.line(suffix(second))
    stdo.line(copied)
}`
	for _, captured := range []bool{false, true} {
		name := "local"
		if captured {
			name = "captured"
		}
		t.Run(name, func(t *testing.T) {
			src := source
			want := "alpha\nbeta\nbeta\nalpha\n"
			if captured {
				src = strings.Replace(src, "content := suffix(first)", `content := suffix(first); defer# { stdo.line(content) }`, 1)
				want += "beta\n"
			}
			want += "done\n"
			out, stderr, err := runRefSource(t, src, "std", false)
			if err != nil || out != want || stderr != "" {
				t.Fatalf("out=%q want=%q stderr=%q error=%v", out, want, stderr, err)
			}
		})
	}
}

func TestSafeDeferBorrowedYield(t *testing.T) {
	mustRunner(t)
	source := `values(content: text): Yield<text> { yield clone content }
main() {
  defer stdo.line("done")
  content := "borrowed"
  cursor := values(content)
  for value in cursor { stdo.line(value) }
}`
	taskRuntimes(t, func(t *testing.T, runtime string) {
		if got := runTaskRuntimeSource(t, runtime, source); got != "borrowed\ndone\n" {
			t.Fatalf("stdout=%q", got)
		}
	})
}

func TestSafeDeferLocalDisposalOrder(t *testing.T) {
	mustRunner(t)
	source := `struct Lease { n: i32 }
Lease.[dispose]() { stdo.line("dispose {n}") }
values(content: text): Yield<text> { yield clone content }
main() {
  first := Lease { n: 1 }
  defer# { stdo.line("defer {first.n}") }
  second := Lease { n: 2 }
  content := "borrowed"
  cursor := values(content)
  for value in cursor { stdo.line(value) }
}`
	taskRuntimes(t, func(t *testing.T, runtime string) {
		if got := runTaskRuntimeSource(t, runtime, source); got != "borrowed\ndispose 2\ndefer 1\ndispose 1\n" {
			t.Fatalf("stdout=%q", got)
		}
	})
}

func TestSafeDeferBorrowedYieldCapturedOwner(t *testing.T) {
	mustRunner(t)
	source := `values(content: text): Yield<text> { yield clone content }
main() {
  content := "borrowed"
  defer# { stdo.line(content) }
  cursor := values(content)
  for value in cursor { stdo.line(value) }
}`
	taskRuntimes(t, func(t *testing.T, runtime string) {
		if got := runTaskRuntimeSource(t, runtime, source); got != "borrowed\nborrowed\n" {
			t.Fatalf("stdout=%q", got)
		}
	})
}

func TestSafeDeferBorrowedYieldAggregateOwner(t *testing.T) {
	mustRunner(t)
	source := `struct Item { n: i32 }
Item.[dispose]() { stdo.line("dispose {n}") }
values(item: Item): Yield<i32> { yield item.n }
rows(items: i32[]): Yield<i32> { for value in items { yield value } }
main() {
  item := Item { n: 7 }
  data := [9]
  defer# { stdo.line(item.n); stdo.line(data.len()) }
  cursor := values(item)
  row := rows(data)
  for value in cursor { stdo.line(value) }
  for value in row { stdo.line(value) }
}`
	taskRuntimes(t, func(t *testing.T, runtime string) {
		if got := runTaskRuntimeSource(t, runtime, source); got != "7\n9\n7\n1\ndispose 7\n" {
			t.Fatalf("stdout=%q", got)
		}
	})
}
