//go:build !unix

package driver

import "os"

// Fuera de Unix solo queda el candado de Cargo sobre target.
func waitLock(*os.File) error { return nil }
