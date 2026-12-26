//go:build unix

package driver

import (
	"errors"
	"os"
	"syscall"
)

// waitLock espera el candado del archivo. El sistema lo suelta al cerrarlo.
func waitLock(f *os.File) error {
	for {
		if err := syscall.Flock(int(f.Fd()), syscall.LOCK_EX); !errors.Is(err, syscall.EINTR) {
			return err
		}
	}
}
