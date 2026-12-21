package driver

import (
	"fmt"
	"path/filepath"
	"slices"
)

var bridgeCrates = []string{"asmbridge", "cbridge"}

func internalRustCrate(name string) bool {
	return name == "zrrt" || slices.Contains(bridgeCrates, name)
}

// addBridgeCrates stages the generated libraries alongside main.rs in the same runner update.
// Registered bridge directories are also synced when absent so a rebuild removes old sources.
func addBridgeCrates(dir string, writes map[string]string, bridges map[string]string) []string {
	generated := make([]string, 0, len(bridgeCrates))
	for _, name := range bridgeCrates {
		generated = append(generated, filepath.Join(dir, name))
	}
	for name, code := range bridges {
		root := filepath.Join(dir, name)
		writes[filepath.Join(root, "Cargo.toml")] = fmt.Sprintf("[package]\nname = %s\nversion = \"0.1.0\"\nedition = \"2021\"\npublish = false\n", tomlString(name))
		writes[filepath.Join(root, "src", "lib.rs")] = code
	}
	return generated
}
