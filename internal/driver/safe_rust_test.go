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
	files, err := filepath.Glob(filepath.Join(root, "ok", "*.rs"))
	if err != nil {
		t.Fatal(err)
	}
	if len(files) == 0 {
		t.Fatal("no hay goldens")
	}
	for _, path := range files {
		code, err := os.ReadFile(path)
		if err != nil {
			t.Fatal(err)
		}
		if !strings.HasPrefix(string(code), "#![forbid(unsafe_code)]\n") {
			t.Errorf("%s: falta forbid(unsafe_code) al inicio", path)
		}
		if keyword.Match(code) {
			t.Errorf("%s: contiene unsafe", path)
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
		t.Fatal("defer sin fallos agregó runtime")
	}
	start := strings.Index(code, "fn set(")
	end := strings.Index(code[start:], "\n}") + start
	body := code[start:end]
	for _, machinery := range []string{"catch_unwind", "Live<", "Vec", "Box", "cleanup("} {
		if strings.Contains(body, machinery) {
			t.Fatalf("defer sin fallos introdujo %s:\n%s", machinery, body)
		}
	}
	first, last := strings.Index(body, "value.n = 2;"), strings.Index(body, "value.n = 9;")
	if first < 0 || last < first {
		t.Fatalf("limpieza fuera de orden:\n%s", body)
	}
}

func TestDeferBorrowedArrow(t *testing.T) {
	source := `main(){ x:=1; f:=()=>x; defer# stdo.line("done"); stdo.line(f()) }`
	out, stderr, err := runRefSource(t, source, "std", false)
	if err != nil || stderr != "" || out != "1\ndone\n" {
		t.Fatalf("out=%q stderr=%q error=%v", out, stderr, err)
	}
}

func TestDeferMovedLocalReinitialization(t *testing.T) {
	source := `consume(x: *text) { stdo.line(x) }
pair(): text, text { return "c", "d" }
main() { defer stdo.line("done"); x := "a"; consume(x); x = "b"; stdo.line(x); y := "z"; consume(x); consume(y); x, y = pair(); stdo.line("{x} {y}") }`
	out, stderr, err := runRefSource(t, source, "std", false)
	if err != nil || stderr != "" || out != "a\nb\nb\nz\nc d\ndone\n" {
		t.Fatalf("out=%q stderr=%q error=%v", out, stderr, err)
	}
}

func TestDeferCleanupBeforeReturnDisposal(t *testing.T) {
	source := `struct R { n: i32 }
R.[dispose]() { stdo.line("drop") }
f(): R { defer stdo.line("first"); defer { raise "cleanup" }; return R { n: 0 } }
main(){ { value := f() } rescue(e) { stdo.line(e) } }`
	out, stderr, err := runRefSource(t, source, "std", false)
	if err != nil || stderr != "" || out != "first\ndrop\ncleanup\n" {
		t.Fatalf("out=%q stderr=%q error=%v", out, stderr, err)
	}
}

func TestDeferExternalViews(t *testing.T) {
	fixture := filepath.Join(root, "ok", "rust_views")
	source, err := os.ReadFile(filepath.Join(fixture, "main.zr"))
	if err != nil {
		t.Fatal(err)
	}
	config, err := os.ReadFile(filepath.Join(fixture, "zerulean.comp"))
	if err != nil {
		t.Fatal(err)
	}
	expected, err := os.ReadFile(fixture + ".out")
	if err != nil {
		t.Fatal(err)
	}
	for _, captured := range []bool{false, true} {
		name := "local"
		if captured {
			name = "captured"
		}
		t.Run(name, func(t *testing.T) {
			src := strings.Replace(string(source), "main() {", `main() { defer stdo.line("done")`, 1)
			want := string(expected)
			if captured {
				src = strings.Replace(src, "content := p.as_str()", `content := p.as_str(); defer# { stdo.line(content) }`, 1)
				want += "beta\n"
			}
			want += "done\n"
			dir := sharedTempDir(t)
			file := filepath.Join(dir, "main.zr")
			if err := os.WriteFile(file, []byte(src), 0644); err != nil {
				t.Fatal(err)
			}
			if err := os.WriteFile(filepath.Join(dir, "zerulean.comp"), config, 0644); err != nil {
				t.Fatal(err)
			}
			bin, err := BuildWithOptions(file, false, Options{Runtime: "std"})
			if err != nil {
				t.Fatal(err)
			}
			out, err := mustRunner(t).ExecCmd(nil, nil, bin).CombinedOutput()
			if err != nil || string(out) != want {
				t.Fatalf("out=%q want=%q error=%v", out, want, err)
			}
		})
	}
}

func TestSafeDeferBorrowedYield(t *testing.T) {
	source := `values(content: text): Yield<text> { yield content }
main() {
  defer stdo.line("done")
  content := "borrowed"
  cursor := values(content)
  stdo.line(cursor.next())
}`
	syncRuntimes(t, func(t *testing.T, runtime string) {
		if got := runSyncSource(t, runtime, source); got != "borrowed\ndone\n" {
			t.Fatalf("stdout=%q", got)
		}
	})
}

func TestSafeDeferCancellation(t *testing.T) {
	source := `import { Queue, CancelToken } from "zr:sync"
struct Lease { n: i32 }
Lease.[dispose]() { stdo.line("dispose {n}") }
main() {
  token := CancelToken:new()
  ready := Queue<i32>:new({ size: "unbounded" })
  readyKey := ref(ready)
  blocked := Queue<i32>:new()
  task := async({ token }) {
    value := 1
    lease := Lease { n: 3 }
    defer# { stdo.line("defer {value}") }
    value = 2
    readyKey.post(1)
    blocked.next()
  }
  ready.next()
  token.cancel()
  stdo.line(task.wait())
}`
	syncRuntimes(t, func(t *testing.T, runtime string) {
		if got := runSyncSource(t, runtime, source); got != "defer 2\ndispose 3\ntarea cancelada\n" {
			t.Fatalf("stdout=%q", got)
		}
	})
}

func TestSafeDeferTokenTaskKey(t *testing.T) {
	source := `import { Queue, CancelToken } from "zr:sync"
start(): Async<i32?> {
  defer stdo.line("scope")
  token := CancelToken:new()
  blocked := Queue<i32>:new()
  task := async({ token }) {
    stdo.line(token.cancelled())
    return blocked.next()
  }
  return task
}
main() { task := start(); stdo.line(task.wait()) }`
	syncRuntimes(t, func(t *testing.T, runtime string) {
		if got := runSyncSource(t, runtime, source); got != "scope\ntrue\ntarea cancelada\n" {
			t.Fatalf("stdout=%q", got)
		}
	})
}

func TestSafeRefsTimeAndTokenFields(t *testing.T) {
	source := `import { CancelToken } from "zr:sync"
import { Duration, Instant } from "zr:time"
struct State { duration: Duration; start: Instant; token: CancelToken }
main() {
  value := ref(State { duration: Duration:millis(4), start: Instant:now(), token: CancelToken:new() })
  stdo.line(value.duration.millis())
  stdo.line(value.start.elapsed().millis() >= 0)
  value.token.cancel()
  stdo.line(value.token.cancelled())
}`
	syncRuntimes(t, func(t *testing.T, runtime string) {
		if got := runSyncSource(t, runtime, source); got != "4\ntrue\ntrue\n" {
			t.Fatalf("stdout=%q", got)
		}
	})
}

func TestSafeDeferLocalDisposalOrder(t *testing.T) {
	source := `struct Lease { n: i32 }
Lease.[dispose]() { stdo.line("dispose {n}") }
values(content: text): Yield<text> { yield content }
main() {
  first := Lease { n: 1 }
  defer# { stdo.line("defer {first.n}") }
  second := Lease { n: 2 }
  content := "borrowed"
  cursor := values(content)
  stdo.line(cursor.next())
}`
	syncRuntimes(t, func(t *testing.T, runtime string) {
		if got := runSyncSource(t, runtime, source); got != "borrowed\ndefer 1\ndispose 2\ndispose 1\n" {
			t.Fatalf("stdout=%q", got)
		}
	})
}

func TestSafeDeferBorrowedYieldCapturedOwner(t *testing.T) {
	source := `values(content: text): Yield<text> { yield content }
main() {
  content := "borrowed"
  defer# { stdo.line(content) }
  cursor := values(content)
  stdo.line(cursor.next())
}`
	syncRuntimes(t, func(t *testing.T, runtime string) {
		if got := runSyncSource(t, runtime, source); got != "borrowed\nborrowed\n" {
			t.Fatalf("stdout=%q", got)
		}
	})
}

func TestSafeDeferBorrowedYieldAggregateOwner(t *testing.T) {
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
  stdo.line(cursor.next())
  stdo.line(row.next())
}`
	syncRuntimes(t, func(t *testing.T, runtime string) {
		if got := runSyncSource(t, runtime, source); got != "7\n9\n7\n1\ndispose 7\n" {
			t.Fatalf("stdout=%q", got)
		}
	})
}
