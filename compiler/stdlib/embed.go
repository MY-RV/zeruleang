// Package stdlib lleva las fuentes zerulean de la biblioteca en el binario de zer.
package stdlib

import (
	"embed"
	"slices"
	"strings"
)

//go:embed *.zr
var sources embed.FS

// Source resuelve solo nombres de la biblioteca, nunca rutas del proyecto.
func Source(module string) (string, bool) {
	name, ok := strings.CutPrefix(module, "zr:")
	if !ok || strings.ContainsAny(name, "_.\\") {
		return "", false
	}
	// Un submódulo como zr:time/inaccurate vive en time_inaccurate.zr.
	data, err := sources.ReadFile(strings.ReplaceAll(name, "/", "_") + ".zr")
	return string(data), err == nil
}

// Los módulos nativos también pueden exportar declaraciones escritas en
// zerulean. El editor y el revisor consultan la misma lista de nombres públicos.
var nativeModules = map[string][]string{
	"zr:collections": {"HashMap", "HashSet"},
	"zr:time":        {"Time", "Instant", "DateTime"},
	"zr:asm":         {"Asm"},
	"zr:c":           {"Extern"},
	"zr:sync": {"Atomic", "CancelToken", "Ref", "IRef", "VRef", "RefLock",
		"Lock", "LockKey", "LockToken", "ActiveLock", "LockOptions", "Lockeable", "MustLock"},
}

func NativeModule(path string) bool { return nativeModules[path] != nil }

// ModuleOf indica de dónde se importa un nombre nativo.
func ModuleOf(name string) string {
	for path, names := range nativeModules {
		if slices.Contains(names, name) {
			return path
		}
	}
	return ""
}
