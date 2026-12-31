package main

import (
	"bytes"
	"encoding/binary"
	"fmt"
	"io"
	"os"
	"path/filepath"
)

// Inicios de un ejecutable de Linux y de macOS (de un procesador y universal).
var executableMagic = []string{"\x7fELF", "\xcf\xfa\xed\xfe", "\xca\xfe\xba\xbe"}

// installExecutable solo reemplaza otro ejecutable: un archivo de texto con ese nombre es de alguien.
func installExecutable(dst string, data []byte) error {
	if info, err := os.Lstat(dst); err == nil {
		if !info.Mode().IsRegular() || !isExecutable(dst) {
			return fmt.Errorf("%s already exists and is not an executable; move it or rename the source", dst)
		}
	} else if !os.IsNotExist(err) {
		return err
	}
	tmp, err := os.CreateTemp(filepath.Dir(dst), ".zer-*")
	if err != nil {
		return err
	}
	defer os.Remove(tmp.Name())
	if _, err = tmp.Write(data); err == nil {
		err = tmp.Chmod(0o755)
	}
	if closeErr := tmp.Close(); err == nil {
		err = closeErr
	}
	if err != nil {
		return err
	}
	return os.Rename(tmp.Name(), dst)
}

func isExecutable(path string) bool {
	f, err := os.Open(path)
	if err != nil {
		return false
	}
	defer f.Close()
	head := make([]byte, 64)
	n, _ := io.ReadFull(f, head)
	for _, magic := range executableMagic {
		if bytes.HasPrefix(head[:n], []byte(magic)) {
			return true
		}
	}
	// En Windows, «MZ» solo no basta: la cabecera dice dónde está la marca PE.
	mark := make([]byte, 4)
	if n < 64 || string(head[:2]) != "MZ" {
		return false
	}
	_, err = f.ReadAt(mark, int64(binary.LittleEndian.Uint32(head[60:])))
	return err == nil && string(mark) == "PE\x00\x00"
}
