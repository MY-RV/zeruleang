package driver

import (
	"bytes"
	"context"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"
)

func TestStdiLineInput(t *testing.T) {
	bin, err := Build(filepath.Join(root, "ok", "v0_s15_stdi.zr"), false)
	if err != nil {
		t.Fatal(err)
	}
	for _, tc := range []struct {
		name, input, want string
	}{
		{"line endings and EOF", "uno\nDOS\r\n\nfinal", "1:[uno]\n2:[DOS]\n3:[]\n4:[final]\n5:EOF\n"},
		{"empty input", "", "1:EOF\n2:EOF\n3:EOF\n4:EOF\n5:EOF\n"},
		{"Unicode and bare carriage return", "año😀\nlast\r", "1:[año😀]\n2:[last\r]\n3:EOF\n4:EOF\n5:EOF\n"},
	} {
		t.Run(tc.name, func(t *testing.T) {
			ctx, cancel := context.WithTimeout(context.Background(), 20*time.Second)
			defer cancel()
			cmd := mustRunner(t).ExecCmd(ctx, nil, bin)
			cmd.Stdin = strings.NewReader(tc.input)
			var stdout, stderr bytes.Buffer
			cmd.Stdout, cmd.Stderr = &stdout, &stderr
			if err := cmd.Run(); err != nil {
				t.Fatalf("run: %v; stderr=%s", err, &stderr)
			}
			if stdout.String() != tc.want || stderr.Len() != 0 {
				t.Fatalf("stdout=%q, stderr=%q; want %q", &stdout, &stderr, tc.want)
			}
		})
	}
}

func TestStdiFailureIsLimitation(t *testing.T) {
	for _, tc := range []struct{ name, source string }{
		{"rescue", `main() {
 { zr.stdo.line(zr.stdi.line()) } rescue(e) { zr.stdo.line("caught") }
}`},
		{"checked", `main() {
 value, err := checked zr.stdi.line()
 zr.stdo.line(err != nil)
}`},
	} {
		t.Run(tc.name, func(t *testing.T) {
			path := filepath.Join(sharedTempDir(t), "main.zr")
			if err := os.WriteFile(path, []byte(tc.source), 0o644); err != nil {
				t.Fatal(err)
			}
			bin, err := Build(path, false)
			if err != nil {
				t.Fatal(err)
			}
			ctx, cancel := context.WithTimeout(context.Background(), 20*time.Second)
			defer cancel()
			cmd := mustRunner(t).ExecCmd(ctx, nil, bin)
			cmd.Stdin = bytes.NewReader([]byte{0xff, '\n'})
			var stdout, stderr bytes.Buffer
			cmd.Stdout, cmd.Stderr = &stdout, &stderr
			if err := cmd.Run(); err != nil {
				t.Fatalf("run: %v; stderr=%s", err, &stderr)
			}
			want := "caught\n"
			if tc.name == "checked" {
				want = "true\n"
			}
			if stdout.String() != want || stderr.Len() != 0 {
				t.Fatalf("stdout=%q, stderr=%q; want %q", &stdout, &stderr, want)
			}
		})
	}
}
