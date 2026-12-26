//go:build !unix && !windows

package driver

import (
	"io/fs"
	"os"
)

func cacheHardLinks(*os.Root, string, fs.FileInfo) (cacheFileID, uint64, error) {
	return cacheFileID{}, 0, nil
}
