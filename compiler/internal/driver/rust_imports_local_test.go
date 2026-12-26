package driver

import (
	"os"
	"path/filepath"
	"strings"
	"testing"

	adapter "github.com/my-rv/zeruleang/internal/adapter/rust"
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
	t.Setenv("RUSTUP_TOOLCHAIN", "normal")
	t.Setenv("FAKE_FORMAT_TOOLCHAIN", adapter.FormatToolchain)
	t.Setenv("FAKE_RUSTC_VERSION", adapter.FormatToolchain)
	t.Setenv("FAKE_RUSTDOC_SYSROOT", filepath.Join(dir, "sysroot"))
	t.Setenv("FAKE_RUSTDOC_PINNED_SYSROOT", filepath.Join(dir, "sysroot-fijado"))
	t.Setenv("FAKE_RUSTDOC_LOG", filepath.Join(dir, "cargo.log"))
	t.Setenv("FAKE_RUSTDOC_REVISION", "primera")
	for name, script := range map[string]string{
		"cargo": `#!/bin/sh
set -eu
printf '%s [%s]\n' "$*" "$RUSTUP_TOOLCHAIN" >> "$FAKE_RUSTDOC_LOG"
case "$1" in
    metadata)
        printf '%s\n' '{"packages":[{"id":"registry#strsim@0.11.1","name":"strsim"}],"resolve":{"root":"entry","nodes":[{"id":"entry","deps":[{"pkg":"registry#strsim@0.11.1"}]}]}}'
        ;;
    rustdoc)
        test "$RUSTC_BOOTSTRAP" = 1
        doc="$FAKE_CRATE_DOC"
        if [ "$RUSTUP_TOOLCHAIN" = "$FAKE_FORMAT_TOOLCHAIN" ]; then
            test "$RUSTC" = "$HOME/rustc"
            test "$RUSTDOC" = "$HOME/rustdoc"
            test -z "$RUSTC_WRAPPER"
            doc="$FAKE_PINNED_CRATE_DOC"
        fi
        while [ "$1" != "--target-dir" ]; do shift; done
        /bin/mkdir -p "$2/doc"
        /bin/cp "$doc" "$2/doc/strsim.json"
        ;;
    build) test -s src/main.rs ;;
    --version|-V)
        printf '%s\n' 'cargo de prueba'
        ;;
    *) exit 9 ;;
esac
`,
		"rustc": `#!/bin/sh
set -eu
version="$FAKE_RUSTC_VERSION"
revision="$FAKE_RUSTDOC_REVISION"
sysroot="$FAKE_RUSTDOC_SYSROOT"
if [ "$RUSTUP_TOOLCHAIN" = "$FAKE_FORMAT_TOOLCHAIN" ]; then
    version="$FAKE_FORMAT_TOOLCHAIN"
    revision="fijada"
    sysroot="$FAKE_RUSTDOC_PINNED_SYSROOT"
fi
case "$1" in
    --print) test "$2" = sysroot; printf '%s\n' "$sysroot" ;;
    --version|-V|-vV)
        printf '%s\n' "rustc $version (prueba)" "commit-hash: $revision" 'host: prueba'
        ;;
    *) exit 9 ;;
esac
`,
		"rustdoc": `#!/bin/sh
set -eu
version="$FAKE_RUSTC_VERSION"
doc="${FAKE_CORE_DOC:-}"
if [ "$RUSTUP_TOOLCHAIN" = "$FAKE_FORMAT_TOOLCHAIN" ]; then
    version="$FAKE_FORMAT_TOOLCHAIN"
    doc="${FAKE_PINNED_CORE_DOC:-}"
fi
if [ "$1" = --version ]; then
    printf 'rustdoc %s (prueba)\n' "$version"
    exit 0
fi
printf 'doc core: %s [%s]\n' "$*" "$RUSTUP_TOOLCHAIN" >> "$FAKE_RUSTDOC_LOG"
test "$RUSTC_BOOTSTRAP" = 1
while [ "$1" != "-o" ]; do shift; done
test -f "$3"
/bin/mkdir -p "$2"
/bin/cp "$doc" "$2/core.json"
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

func fakeLocalRustup(t *testing.T, dir string, installed bool) {
	t.Helper()
	if err := os.MkdirAll(dir, 0755); err != nil {
		t.Fatal(err)
	}
	fakeRunnerTool(t, filepath.Join(dir, "rustup"), `
set -eu
test "$RUSTUP_TOOLCHAIN" = "$FAKE_FORMAT_TOOLCHAIN"
printf 'rustup %s\n' "$*" >> "$FAKE_RUSTDOC_LOG"
test "${FAKE_RUSTUP_INSTALLED:-}" = 1
case "$1" in
    which)
        test "$2" = --toolchain
        test "$3" = "$FAKE_FORMAT_TOOLCHAIN"
        printf '%s\n' "$HOME/$4"
        ;;
    run)
        test "$2" = "$FAKE_FORMAT_TOOLCHAIN"
        shift 2
        exec "$@"
        ;;
    *) exit 9 ;;
esac
`)
	if installed {
		t.Setenv("FAKE_RUSTUP_INSTALLED", "1")
	}
}

func localRustdocProject(t *testing.T, body string) string {
	t.Helper()
	dir := t.TempDir()
	entry := filepath.Join(dir, "main.zr")
	writeLocalRustdocFixture(t, filepath.Join(dir, "zerulean.comp"), "rust:\n  strsim: '0.11'\n")
	writeLocalRustdocFixture(t, entry, body)
	return entry
}

func readLocalRustdocFixture(t *testing.T, path string) string {
	t.Helper()
	data, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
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

const localRustdocCrateWithDuration = `{
    "format_version": 61, "root": 1, "index": {
        "1": {"name": "strsim", "visibility": "public", "inner": {"module": {"items": [2]}}},
        "2": {"visibility": "public", "inner": {"use": {"name": "Duration", "id": 3}}}
    },
    "paths": {"3": {"path": ["core", "time", "Duration"], "kind": "struct"}}
}`

const localRustdocCoreWithDuration = `{
    "format_version": 61, "root": 1, "index": {
        "1": {"name": "core", "visibility": "public", "inner": {"module": {"items": [2]}}},
        "2": {"name": "Duration", "visibility": "public", "inner": {"struct": {}}}
    },
    "paths": {"2": {"path": ["core", "time", "Duration"], "kind": "struct"}}
}`

func TestLocalRustdocCore(t *testing.T) {
	sysroot, log := prepareLocalRustdocTools(t)
	entry := localRustdocProject(t, `import { Duration } from "rust:strsim"
main() {}
`)
	dir := filepath.Dir(entry)
	crateDoc := filepath.Join(dir, "strsim.json")
	coreDoc := filepath.Join(dir, "core.json")
	t.Setenv("FAKE_CRATE_DOC", crateDoc)
	t.Setenv("FAKE_CORE_DOC", coreDoc)
	writeLocalRustdocFixture(t, crateDoc, localRustdocCrateWithDuration)
	writeLocalRustdocFixture(t, coreDoc, localRustdocCoreWithDuration)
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

func TestLocalRustdocFormatFallback(t *testing.T) {
	_, log := prepareLocalRustdocTools(t)
	bin := filepath.Dir(log)
	// Cargo está en el PATH. rustup viene de ~/.cargo/bin y el Rust habitual
	// tiene sus propias herramientas configuradas.
	fakeLocalRustup(t, filepath.Join(bin, ".cargo", "bin"), true)
	for _, tool := range []string{"rustc", "rustdoc"} {
		path := filepath.Join(bin, "normal-"+tool)
		if err := os.Symlink(filepath.Join(bin, tool), path); err != nil {
			t.Fatal(err)
		}
		t.Setenv(strings.ToUpper(tool), path)
	}
	t.Setenv("RUSTC_WRAPPER", filepath.Join(bin, "envoltorio"))
	entry := localRustdocProject(t, `import { jaro } from "rust:strsim"
main() { stdo.line(jaro("a", "a")) }
`)
	fixture, err := filepath.Abs(filepath.Join(rustFixtures, "strsim.json"))
	if err != nil {
		t.Fatal(err)
	}
	t.Setenv("FAKE_CRATE_DOC", fixture)
	if _, err := Build(entry, false); err != nil {
		t.Fatal(err)
	}
	cache, err := os.UserCacheDir()
	if err != nil {
		t.Fatal(err)
	}
	files, err := filepath.Glob(filepath.Join(cache, "zerulean", "rustdoc", "*", "actual"))
	if err != nil || len(files) != 1 {
		t.Fatalf("se esperaba una instantánea: %v, %v", files, err)
	}
	marker := files[0]
	old := readLocalRustdocFixture(t, marker)

	incompatible := filepath.Join(filepath.Dir(entry), "nuevo.json")
	writeLocalRustdocFixture(t, incompatible, `{"format_version": 62}`)
	t.Setenv("FAKE_CRATE_DOC", incompatible)
	t.Setenv("FAKE_PINNED_CRATE_DOC", fixture)
	t.Setenv("FAKE_RUSTC_VERSION", "1.101.0")
	if _, err := Build(entry, false); err != nil {
		t.Fatal(err)
	}
	active := readLocalRustdocFixture(t, marker)
	if active == old {
		t.Fatal("la versión de respaldo reemplazó la instantánea de otro generador")
	}
	for _, key := range []string{old, active} {
		if _, err := os.Stat(filepath.Join(filepath.Dir(marker), key+".json")); err != nil {
			t.Fatal(err)
		}
	}
	if a := Analyze(entry, nil); len(a.Diagnostics) != 0 {
		t.Fatalf("el editor no leyó la API de respaldo: %v", a.Diagnostics)
	}
	calls := readLocalRustdocFixture(t, log)
	var toolchains []string
	for line := range strings.SplitSeq(calls, "\n") {
		if strings.HasPrefix(line, "rustdoc ") || strings.HasPrefix(line, "build ") || strings.HasPrefix(line, "metadata ") {
			_, toolchain, _ := strings.Cut(line, " [")
			toolchains = append(toolchains, strings.TrimSuffix(toolchain, "]"))
		}
	}
	if want := "normal normal normal normal normal " + adapter.FormatToolchain + " normal"; strings.Join(toolchains, " ") != want {
		t.Fatalf("solo la API de respaldo debía usar el Rust fijado:\n%s", calls)
	}
}

func TestLocalRustdocFormatMissingToolchain(t *testing.T) {
	_, log := prepareLocalRustdocTools(t)
	entry := localRustdocProject(t, `import { jaro } from "rust:strsim"
main() { stdo.line(jaro("a", "a")) }
`)
	incompatible := filepath.Join(filepath.Dir(entry), "nuevo.json")
	writeLocalRustdocFixture(t, incompatible, `{"format_version": 62}`)
	t.Setenv("FAKE_CRATE_DOC", incompatible)
	t.Setenv("FAKE_RUSTC_VERSION", "1.101.0")
	check := func(t *testing.T) {
		t.Helper()
		_, err := Compile(entry)
		if err == nil {
			t.Fatal("faltó el diagnóstico del formato incompatible")
		}
		for _, want := range []string{"rustc 1.101.0", "formato 62", "formato 61", "para leer crates", "rustup toolchain install 1.100.1 --component rust-src"} {
			if !strings.Contains(err.Error(), want) {
				t.Fatalf("falta %q en %v", want, err)
			}
		}
	}
	t.Run("sin rustup", check)
	t.Run("sin toolchain", func(t *testing.T) {
		fakeLocalRustup(t, filepath.Dir(log), false)
		check(t)
	})
	t.Run("sin imports", func(t *testing.T) {
		entry := filepath.Join(t.TempDir(), "main.zr")
		writeLocalRustdocFixture(t, entry, "main() {}\n")
		if err := os.WriteFile(log, nil, 0644); err != nil {
			t.Fatal(err)
		}
		if _, err := Build(entry, false); err != nil {
			t.Fatal(err)
		}
		calls := readLocalRustdocFixture(t, log)
		if !strings.HasPrefix(calls, "build ") || strings.Count(calls, "\n") != 1 {
			t.Fatalf("se consultó rustdoc para un programa sin imports:\n%s", calls)
		}
	})
}

func TestLocalRustdocCoreFormatFallback(t *testing.T) {
	for _, mismatch := range []string{"crate", "core"} {
		t.Run(mismatch, func(t *testing.T) {
			sysroot, log := prepareLocalRustdocTools(t)
			fakeLocalRustup(t, filepath.Dir(log), true)
			t.Setenv("FAKE_RUSTC_VERSION", "1.101.0")
			entry := localRustdocProject(t, `import { Duration } from "rust:strsim"
main() {}
`)
			dir := filepath.Dir(entry)
			crateDoc := filepath.Join(dir, "strsim.json")
			coreDoc := filepath.Join(dir, "core.json")
			incompatible := filepath.Join(dir, "nuevo.json")
			writeLocalRustdocFixture(t, crateDoc, localRustdocCrateWithDuration)
			writeLocalRustdocFixture(t, coreDoc, localRustdocCoreWithDuration)
			writeLocalRustdocFixture(t, incompatible, `{"format_version": 62}`)
			t.Setenv("FAKE_CRATE_DOC", crateDoc)
			t.Setenv("FAKE_PINNED_CRATE_DOC", crateDoc)
			t.Setenv("FAKE_PINNED_CORE_DOC", coreDoc)
			writeLocalRustdocFixture(t, filepath.Join(sysroot, "share", "doc", "rust", "json", "core.json"), `{"format_version": 62}`)
			if mismatch == "crate" {
				t.Setenv("FAKE_CRATE_DOC", incompatible)
			}
			pin := os.Getenv("FAKE_RUSTDOC_PINNED_SYSROOT")
			src := filepath.Join(pin, "lib", "rustlib", "src", "rust", "library", "core", "src", "lib.rs")
			writeLocalRustdocFixture(t, src, "")
			if _, err := Compile(entry); err != nil {
				t.Fatal(err)
			}
			if err := os.Remove(src); err != nil {
				t.Fatal(err)
			}
			if _, err := Compile(entry); err != nil {
				t.Fatalf("debía reutilizar el core.json del Rust fijado: %v", err)
			}
			calls := readLocalRustdocFixture(t, log)
			if strings.Count(calls, "doc core:") != 1 || !strings.Contains(calls, src+" ["+adapter.FormatToolchain+"]") {
				t.Fatalf("se esperaba generar core una vez con el Rust fijado:\n%s", calls)
			}
		})
	}
}
