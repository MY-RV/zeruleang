package driver

import (
	"strings"
	"testing"
)

func TestTimedWaitProofs(t *testing.T) {
	const header = `import { Time } from "zr:time"
main() {
  t := async { return [1] }
`
	const wait = `t.wait({timeout: Time:asNanos(0)})`
	const test = "x, e := " + wait + "; ok := e == nil; "
	const moved = "task result has already been moved out"
	for _, tc := range []struct{ body, want string }{
		{test + "ok |= true; if ok { stdo.line(x[0]) }", "only arrays can be indexed"},
		{test + "ok &= false; if ok { stdo.line(x[0]) }", "only arrays can be indexed"},
		{test + "ok ^= true; if ok { stdo.line(x[0]) }", "only arrays can be indexed"},
		{test + "match ok { true => { _ := t.wait() }; else => {} }", moved},
		{test + "match ok { false => {}; else => { _ := t.wait() } }", moved},
		{test + "match ok { true => stdo.line(x[0]); false => { _ := t.wait() } }", ""},
		{test + "if ok { stdo.line(x[0]) }; _ := t.wait()", ""},
		{test + "for { done := ok; if !done { break }; stdo.line(x[0]) }", ""},
		{test + "for { if e != nil { break }; _, other := t.wait(); stdo.line(other) }", moved},
		{"r := " + wait + "; _, e := r; if e == nil { _ := t.wait() }", moved},
		{"r := " + wait + "; s! := r; _, e := s; if e == nil { _ := t.wait() }", moved},
		{"r := " + wait + "; _, e := r; if e != nil { _ := t.wait() }", ""},
		{"r := " + wait + "; r = " + wait + "; _, e := r; if e == nil { _ := t.wait() }", moved},
		{"r := " + wait + "; _, e := r; if e == nil { stdo.line(1) }; _ := t.wait()", ""},
		{"for { _, e := " + wait + "; if e != nil { break } }", "next iteration"},
		{"for { _, e := " + wait + "; if e == nil { continue }; break }", "next iteration"},
		{"for { _, e := " + wait + "; if e == nil { break } }", ""},
		{"for { _, e := " + wait + "; if e == nil { continue } }", "next iteration"},
		{"for { _, e := " + wait + "; if e != nil { continue }; break }", ""},
		{"for { _, e := " + wait + "; if e != nil { break }; t = async { return [2] } }", ""},
		{"for { u := async { return [2] }; _, e := u.wait({timeout: Time:asNanos(0)}); if e != nil { break } }", ""},
		{"for { _, e := " + wait + "; if e == nil { stdo.line(1) } }", ""},
	} {
		t.Run(tc.body, func(t *testing.T) {
			_, err := CompileSource("main.zr", header+tc.body+"\n}")
			if tc.want == "" && err != nil || tc.want != "" && (err == nil || !strings.Contains(err.Error(), tc.want)) {
				t.Errorf("want %q, got %v", tc.want, err)
			}
		})
	}
}

func TestTimedWaitLoopParameter(t *testing.T) {
	_, err := CompileSource("main.zr", `import { Time } from "zr:time"
consume(t: *Async<i32[]>) {
  for {
    _, e := t.wait({timeout: Time:asNanos(0)})
    if e != nil { break }
  }
}
main() { consume(async { return [1] }) }`)
	if err == nil || !strings.Contains(err.Error(), "next iteration") {
		t.Fatalf("expected repeated delivery, got %v", err)
	}
}
