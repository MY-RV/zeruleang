//go:build !unix && !windows

package driver

import "os"

// Fuera de Unix solo queda el candado de Cargo sobre target.
func waitLock(*os.File, bool) error { return nil }

const canCleanBuilds = false
