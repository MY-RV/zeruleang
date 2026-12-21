// Package stdlib lleva las fuentes zerulean del preludio en el binario de zer.
package stdlib

import _ "embed"

//go:embed box.zr
var Box string
