package driver

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestVendoredTokioBuild(t *testing.T) {
	vendor := VendorDirectory()
	if vendor == "" {
		t.Skip("local vendor directory unavailable")
	}
	path := filepath.Join(sharedTempDir(t), "main.zr")
	if err := os.WriteFile(path, []byte("value(): i32 { return 31 }\nmain() { t := async value(); n, _err := t.wait(); stdo.line(n) }\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	override := filepath.Join(sharedTempDir(t), "vendor with \"quotes\"")
	if err := os.Symlink(vendor, override); err != nil {
		t.Fatal(err)
	}
	t.Setenv("ZERULEAN_VENDOR", override)
	bin, err := BuildWithOptions(path, false, Options{Runtime: "tokio"})
	if err != nil {
		t.Fatal(err)
	}
	out, err := mustRunner(t).ExecCmd(nil, nil, bin).Output()
	if err != nil || string(out) != "31\n" {
		t.Fatalf("%q %v", out, err)
	}
	runner := mustRunner(t)
	abs, _ := filepath.Abs(path)
	dir, err := runner.BuildDir(abs, "main")
	if err != nil {
		t.Fatal(err)
	}
	configPath := filepath.Join(dir, ".cargo", "config.toml")
	data, err := runner.ReadFile(configPath)
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), `replace-with = "vendored-sources"`) || !strings.Contains(string(data), "directory = "+tomlString(override)) {
		t.Fatalf("config: %s", data)
	}
	lock, err := runner.ReadFile(filepath.Join(dir, "Cargo.lock"))
	if err != nil || !strings.Contains(string(lock), `name = "tokio"`) {
		t.Fatalf("tokio did not compile: %s %v", lock, err)
	}
	source, err := runner.ReadFile(filepath.Join(dir, "src", "main.rs"))
	if err != nil || !strings.Contains(string(source), "::tokio::runtime::Builder::new_multi_thread()") {
		t.Fatal("runtime is not tokio")
	}
	// Sin pedirlo, la carpeta de crates no cambia el motor.
	if _, err := Build(path, false); err != nil {
		t.Fatal(err)
	}
	if _, err := runner.ReadFile(configPath); err == nil {
		t.Fatalf("config obsoleta: %v", err)
	}
	t.Setenv("ZERULEAN_VENDOR", filepath.Join(sharedTempDir(t), "absent"))
	if _, err := Build(path, false); err != nil {
		t.Fatal(err)
	}
	manifest, err := runner.ReadFile(filepath.Join(dir, "Cargo.toml"))
	if err != nil || strings.Contains(string(manifest), "tokio") {
		t.Fatalf("fallback std: %s %v", manifest, err)
	}
}
func TestBrokenVendorDoesNotFallback(t *testing.T) {
	mustRunner(t)
	vendor := sharedTempDir(t)
	t.Setenv("ZERULEAN_VENDOR", vendor)
	if VendorDirectory() != vendor {
		t.Fatal("an existing directory must be used")
	}
	path := filepath.Join(sharedTempDir(t), "main.zr")
	if err := os.WriteFile(path, []byte("main() { t := async {}; t.wait() }"), 0o644); err != nil {
		t.Fatal(err)
	}
	_, err := BuildWithOptions(path, false, Options{Runtime: "tokio"})
	if err == nil || !strings.Contains(err.Error(), "tokio") {
		t.Fatalf("incomplete vendor directory must fail offline: %v", err)
	}
}
func TestTomlString(t *testing.T) {
	if got, want := tomlString("a\\b\"c\n\t\x01"), `"a\\b\"c\n\t\u0001"`; got != want {
		t.Fatalf("%q != %q", got, want)
	}
}
