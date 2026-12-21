// Package stdlib lleva las fuentes zerulean de la biblioteca en el binario de zer.
package stdlib

import (
	"embed"
	"strings"
)

//go:embed *.zr
var sources embed.FS

// Source resuelve solo nombres de la biblioteca, nunca rutas del proyecto.
func Source(module string) (string, bool) {
	name, ok := strings.CutPrefix(module, "zr:")
	if !ok || strings.Contains(name, "/") {
		return "", false
	}
	data, err := sources.ReadFile(name + ".zr")
	return string(data), err == nil
}
