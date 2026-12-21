package main

import (
	"bytes"
	"flag"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// Accept the repository-wide golden update command; this package has no goldens.
var _ = flag.Bool("update", false, "golden update compatibility")

func TestWarningsDoNotFailCommands(t *testing.T) {
	path := filepath.Join(t.TempDir(), "warning.zr")
	if err := os.WriteFile(path, []byte("hello() { stdo.line(\"hello\") }\nmain() { t := async { hello() }; _ := t.wait() }\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	for _, command := range []string{"check", "emit", "build", "run"} {
		var stdout, stderr bytes.Buffer
		if code := run([]string{command, path}, &stdout, &stderr); code != 0 {
			t.Fatalf("%s: salida %d: %s", command, code, stderr.String())
		}
		warning := path + ":2:15: warning: bloque innecesario: escribe async f(…)"
		if !strings.Contains(stderr.String(), warning) || strings.Count(stderr.String(), "warning:") != 1 || !strings.Contains(stderr.String(), "    main()") || !strings.Contains(stderr.String(), "^") {
			t.Fatalf("%s: warning incorrecto: %s", command, stderr.String())
		}
		if command == "run" && stdout.String() != "hello\n" {
			t.Fatalf("stdout: %q", stdout.String())
		}
	}
}
func TestWarningsAndErrors(t *testing.T) {
	path := filepath.Join(t.TempDir(), "bad.zr")
	if err := os.WriteFile(path, []byte("work() {}\nmain() { t := async { work() }; _ := t.wait(); missing() }\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	var stdout, stderr bytes.Buffer
	if code := run([]string{"check", path}, &stdout, &stderr); code != 1 {
		t.Fatalf("salida %d", code)
	}
	if strings.Count(stderr.String(), "warning:") != 1 || !strings.Contains(stderr.String(), "error: la función missing no existe") {
		t.Fatal(stderr.String())
	}
}
