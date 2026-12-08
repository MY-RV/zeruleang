package driver

import (
	"encoding/json"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/my-rv/zeruleang/internal/backend/rust"
)

func TestRustdocCacheAndToolchain(t *testing.T) {
	if _, err := FindCargo(); err != nil {
		t.Skip("sin cargo")
	}
	if VendorDirectory() == "" {
		t.Skip("sin vendor offline")
	}
	dir := sharedTempDir(t)
	entry := filepath.Join(dir, "main.zr")
	interopCacheRoot = t.TempDir()
	t.Cleanup(func() { interopCacheRoot = "" })
	cfg := &projectConfig{Deps: map[string]dependency{"rust:semver": {Version: "1"}}}
	if _, err := loadLibrary(entry, "semver", cfg); err != nil {
		t.Fatal(err)
	}
	cache, err := filepath.Glob(filepath.Join(interopCacheRoot, "*.json"))
	if err != nil || len(cache) != 1 {
		t.Fatalf("cache entries %v: %v", cache, err)
	}
	before, err := os.Stat(cache[0])
	if err != nil {
		t.Fatal(err)
	}
	if _, err := loadLibrary(entry, "semver", cfg); err != nil {
		t.Fatal(err)
	}
	after, _ := os.Stat(cache[0])
	if !before.ModTime().Equal(after.ModTime()) {
		t.Fatal("cache hit regenerated rustdoc")
	}
	buildDir, err := buildDirectory(mustRunner(t), entry)
	if err != nil {
		t.Fatal(err)
	}
	pin, err := mustRunner(t).ReadFile(filepath.Join(buildDir, "rust-toolchain.toml"))
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(pin), rust.RustdocToolchainVersion) || !strings.Contains(string(pin), "path = ") {
		t.Fatalf("toolchain not pinned: %s", pin)
	}
	data, err := os.ReadFile(cache[0])
	if err != nil {
		t.Fatal(err)
	}
	var doc map[string]json.RawMessage
	if err := json.Unmarshal(data, &doc); err != nil {
		t.Fatal(err)
	}
	doc["format_version"] = json.RawMessage("60")
	data, err = json.Marshal(doc)
	if err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(cache[0], data, 0644); err != nil {
		t.Fatal(err)
	}
	if _, err := loadLibrary(entry, "semver", cfg); err == nil || !strings.Contains(err.Error(), "formato rustdoc 60") {
		t.Fatalf("cache format not checked: %v", err)
	}
}
