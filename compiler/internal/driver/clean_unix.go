//go:build unix

package driver

import (
	"io/fs"
	"os"
	"syscall"
)

func cacheHardLinks(_ *os.Root, _ string, info fs.FileInfo) (cacheFileID, uint64, error) {
	stat, ok := info.Sys().(*syscall.Stat_t)
	if !ok {
		return cacheFileID{}, 0, nil
	}
	return cacheFileID{uint64(stat.Dev), uint64(stat.Ino)}, uint64(stat.Nlink), nil
}
