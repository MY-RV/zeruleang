// Package zrrt lleva las fuentes del runtime Rust en el binario de zer.
package zrrt

import "embed"

// Files contiene el crate necesario para compilar los proyectos generados.
//
//go:embed Cargo.toml src
var Files embed.FS
