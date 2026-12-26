package driver

import (
	"io/fs"
	"os"
	"syscall"
)

func cacheHardLinks(root *os.Root, name string, _ fs.FileInfo) (cacheFileID, uint64, error) {
	file, err := root.Open(name)
	if err != nil {
		return cacheFileID{}, 0, err
	}
	defer file.Close()
	var data syscall.ByHandleFileInformation
	if err := syscall.GetFileInformationByHandle(syscall.Handle(file.Fd()), &data); err != nil {
		return cacheFileID{}, 0, err
	}
	index := uint64(data.FileIndexHigh)<<32 | uint64(data.FileIndexLow)
	return cacheFileID{uint64(data.VolumeSerialNumber), index}, uint64(data.NumberOfLinks), nil
}
