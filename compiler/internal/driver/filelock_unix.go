//go:build unix

package driver

import (
	"errors"
	"os"
	"syscall"
)

const canCleanBuilds = true

// waitLock espera el candado del archivo. El sistema lo suelta al cerrarlo.
func waitLock(f *os.File, exclusive bool) error {
	mode := syscall.LOCK_SH
	if exclusive {
		mode = syscall.LOCK_EX
	}
	for {
		if err := syscall.Flock(int(f.Fd()), mode); !errors.Is(err, syscall.EINTR) {
			return err
		}
	}
}
