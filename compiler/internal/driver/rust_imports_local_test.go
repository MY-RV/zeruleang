package driver

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func prepareLocalRustdocTools(t *testing.T) (sysroot, log string) {
	t.Helper()
	dir := t.TempDir()
	t.Setenv("HOME", dir)
	t.Setenv("XDG_CACHE_HOME", dir)
	t.Setenv("PATH", dir)
	t.Setenv("ZERULEAN_RUNNER", "")
	t.Setenv("ZERULEAN_VENDOR", "")
	t.Setenv("RUSTC", "")
	t.Setenv("RUSTDOC", "")
	t.Setenv("FAKE_RUSTDOC_SYSROOT", filepath.Join(dir, "sysroot"))
	t.Setenv("FAKE_RUSTDOC_LOG", filepath.Join(dir, "cargo.log"))
	t.Setenv("FAKE_RUSTDOC_REVISION", "primera")
	for name, script := range map[string]string{
		"cargo": `#!/bin/sh
set -eu
printf '%s\n' "$*" >> "$FAKE_RUSTDOC_LOG"
case "$1" in
    metadata)
        printf '%s\n' '{"packages":[{"id":"registry#strsim@0.11.1","name":"strsim"}],"resolve":{"root":"entry","nodes":[{"id":"entry","deps":[{"pkg":"registry#strsim@0.11.1"}]}]}}'
        ;;
    rustdoc)
        test "$RUSTC_BOOTSTRAP" = 1
        /bin/mkdir -p target/doc
        /bin/cp "$FAKE_CRATE_DOC" target/doc/strsim.json
        ;;
    build) test -s src/main.rs ;;
    --version|-V)
        printf '%s\n' 'cargo 1.99.0 (prueba)'
        ;;
    *) exit 9 ;;
esac
`,
		"rustc": `#!/bin/sh
set -eu
case "$1" in
    --print) test "$2" = sysroot; printf '%s\n' "$FAKE_RUSTDOC_SYSROOT" ;;
    --version|-V|-vV)
        printf '%s\n' 'rustc 1.99.0 (prueba)' "commit-hash: $FAKE_RUSTDOC_REVISION" 'host: prueba'
        ;;
    *) exit 9 ;;
esac
`,
		"rustdoc": `#!/bin/sh
set -eu
printf 'doc core: %s\n' "$*" >> "$FAKE_RUSTDOC_LOG"
test "$RUSTC_BOOTSTRAP" = 1
while [ "$1" != "-o" ]; do shift; done
test -f "$3"
/bin/cp "$FAKE_CORE_DOC" "$2/core.json"
`,
		"limactl": `#!/bin/sh
printf '%s\n' "limactl $*" >> "$FAKE_RUSTDOC_LOG"
exit 9
`,
	} {
		if err := os.WriteFile(filepath.Join(dir, name), []byte(script), 0755); err != nil {
			t.Fatal(err)
		}
	}
	return os.Getenv("FAKE_RUSTDOC_SYSROOT"), os.Getenv("FAKE_RUSTDOC_LOG")
}

func writeLocalRustdocFixture(t *testing.T, file, contents string) {
	t.Helper()
	if err := os.MkdirAll(filepath.Dir(file), 0755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(file, []byte(contents), 0644); err != nil {
		t.Fatal(err)
	}
}

func TestLocalRustdocVendor(t *testing.T) {
	_, log := prepareLocalRustdocTools(t)
	dir := t.TempDir()
	entry := filepath.Join(dir, "main.zr")
	fixture, err := filepath.Abs(filepath.Join(rustFixtures, "strsim.json"))
	if err != nil {
		t.Fatal(err)
	}
	t.Setenv("FAKE_CRATE_DOC", fixture)
	writeLocalRustdocFixture(t, filepath.Join(dir, "zerulean.comp"), "rust:\n  strsim: '0.11'\n")
	writeLocalRustdocFixture(t, entry, `import { jaro } from "rust:strsim"
main() { stdo.line(jaro("hola", "hola")) }
`)
	vendor := t.TempDir()
	runner, err := FindRunner()
	if err != nil {
		t.Fatal(err)
	}
	build, err := runner.BuildDir(entry, "main")
	if err != nil {
		t.Fatal(err)
	}
	config := filepath.Join(build, ".cargo", "config.toml")
	for _, path := range []string{vendor, ""} {
		t.Setenv("ZERULEAN_VENDOR", path)
		if err := os.WriteFile(log, nil, 0644); err != nil {
			t.Fatal(err)
		}
		if _, err := Build(entry, false); err != nil {
			t.Fatal(err)
		}
		code, err := os.ReadFile(filepath.Join(build, "src", "main.rs"))
		if err != nil || !strings.Contains(string(code), "::strsim::jaro(") {
			t.Fatalf("no se usó la API local de strsim: %v\n%s", err, code)
		}
		if path == "" {
			if _, err := os.Stat(config); !os.IsNotExist(err) {
				t.Fatalf("quedó la configuración de vendor: %v", err)
			}
		} else {
			assertCargoFile(t, runner, config, vendorConfig(vendor))
		}
		data, err := os.ReadFile(log)
		if err != nil {
			t.Fatal(err)
		}
		calls := string(data)
		if !strings.Contains(calls, "metadata --format-version=1") ||
			!strings.Contains(calls, "-p registry#strsim@0.11.1 --lib -- -Zunstable-options --output-format json") ||
			!strings.Contains(calls, "build -q --manifest-path") ||
			strings.Contains(calls, "limactl") {
			t.Fatalf("llamadas a las herramientas:\n%s", calls)
		}
		wantOffline := 0
		if path != "" {
			wantOffline = 3
		}
		if strings.Count(calls, "--offline") != wantOffline {
			t.Fatalf("vendor %q: llamadas a las herramientas:\n%s", path, calls)
		}
	}
	if analysis := Analyze(entry, nil); len(analysis.Diagnostics) != 0 {
		t.Fatalf("el editor no leyó la API guardada: %v", analysis.Diagnostics)
	}
}

func TestLocalRustdocCore(t *testing.T) {
	sysroot, log := prepareLocalRustdocTools(t)
	dir := t.TempDir()
	entry := filepath.Join(dir, "main.zr")
	crateDoc := filepath.Join(dir, "strsim.json")
	coreDoc := filepath.Join(dir, "core.json")
	t.Setenv("FAKE_CRATE_DOC", crateDoc)
	t.Setenv("FAKE_CORE_DOC", coreDoc)
	writeLocalRustdocFixture(t, crateDoc, `{
    "format_version": 61, "root": 1, "index": {
        "1": {"name": "strsim", "visibility": "public", "inner": {"module": {"items": [2]}}},
        "2": {"visibility": "public", "inner": {"use": {"name": "Duration", "id": 3}}}
    },
    "paths": {"3": {"path": ["core", "time", "Duration"], "kind": "struct"}}
}`)
	writeLocalRustdocFixture(t, coreDoc, `{
    "format_version": 61, "root": 1, "index": {
        "1": {"name": "core", "visibility": "public", "inner": {"module": {"items": [2]}}},
        "2": {"name": "Duration", "visibility": "public", "inner": {"struct": {}}}
    },
    "paths": {"2": {"path": ["core", "time", "Duration"], "kind": "struct"}}
}`)
	writeLocalRustdocFixture(t, filepath.Join(dir, "zerulean.comp"), "rust:\n  strsim: '0.11'\n")
	writeLocalRustdocFixture(t, entry, `import { Duration } from "rust:strsim"
main() {}
`)
	missing := func() {
		t.Helper()
		_, err := Compile(entry)
		if err == nil || !strings.Contains(err.Error(), "rustup component add rust-src") {
			t.Fatalf("debía indicar cómo instalar rust-src: %v", err)
		}
	}
	missing()
	src := filepath.Join(sysroot, "lib", "rustlib", "src", "rust", "library", "core", "src", "lib.rs")
	writeLocalRustdocFixture(t, src, "")
	if _, err := Compile(entry); err != nil {
		t.Fatal(err)
	}
	if err := os.Remove(src); err != nil {
		t.Fatal(err)
	}
	if _, err := Compile(entry); err != nil {
		t.Fatalf("debía reutilizar core.json: %v", err)
	}
	t.Setenv("FAKE_RUSTDOC_REVISION", "segunda")
	missing()
	installed, err := os.ReadFile(coreDoc)
	if err != nil {
		t.Fatal(err)
	}
	writeLocalRustdocFixture(t, filepath.Join(sysroot, "share", "doc", "rust", "json", "core.json"), string(installed))
	if _, err := Compile(entry); err != nil {
		t.Fatalf("debía usar el JSON del toolchain instalado: %v", err)
	}
	calls, err := os.ReadFile(log)
	if err != nil || strings.Count(string(calls), "doc core:") != 1 || strings.Contains(string(calls), "limactl") {
		t.Fatalf("llamadas a las herramientas: %v\n%s", err, calls)
	}
}
