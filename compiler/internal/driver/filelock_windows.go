package driver

import (
	"os"
	"syscall"
	"unsafe"
)

const canCleanBuilds = true

var lockFileEx = syscall.NewLazyDLL("kernel32.dll").NewProc("LockFileEx")

// El candado cubre el primer byte y dura hasta que se cierra el archivo.
func waitLock(f *os.File, exclusive bool) error {
	const exclusiveLock = 2 // LOCKFILE_EXCLUSIVE_LOCK
	var mode uintptr
	if exclusive {
		mode = exclusiveLock
	}
	var offset syscall.Overlapped
	result, _, err := lockFileEx.Call(f.Fd(), mode, 0, 1, 0, uintptr(unsafe.Pointer(&offset)))
	if result == 0 {
		return err
	}
	return nil
}
