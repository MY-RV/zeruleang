package driver

import (
	"crypto/sha256"
	"encoding/json"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"slices"
	"strings"

	"github.com/my-rv/zeruleang/compiler/internal/adapter"
	cadapter "github.com/my-rv/zeruleang/compiler/internal/adapter/c"
	"github.com/my-rv/zeruleang/compiler/internal/ir"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
	"gopkg.in/yaml.v3"
)

type cPaths []string

func (p *cPaths) UnmarshalYAML(n *yaml.Node) error {
	nodes := n.Content
	if n.Kind != yaml.SequenceNode {
		nodes = []*yaml.Node{n}
	}
	for _, node := range nodes {
		if node.Kind != yaml.ScalarNode || node.Tag != "!!str" || strings.TrimSpace(node.Value) == "" || strings.ContainsAny(node.Value, "\r\n\x00") {
			return fmt.Errorf("include and lib need a path or a list of paths")
		}
		*p = append(*p, node.Value)
	}
	return nil
}

type cDependency struct {
	Header       string
	Link         *string
	Include, Lib cPaths
}

type cLibrary struct {
	Header, Link string
	Include, Lib []string
}

func (cfg *projectConfig) cLibrary(name string) cLibrary {
	d := cfg.C[name]
	l := cLibrary{Header: d.Header, Link: name}
	if l.Header == "" {
		l.Header = name + ".h"
	}
	switch name {
	case "math", "complex", "fenv":
		l.Link = "m"
	case "assert", "ctype", "errno", "float", "inttypes", "iso646", "limits", "locale", "setjmp", "signal", "stdalign", "stdarg", "stdatomic", "stdbool", "stddef", "stdint", "stdio", "stdlib", "stdnoreturn", "string", "strings", "tgmath", "threads", "time", "uchar", "unistd", "wchar", "wctype":
		l.Link = ""
	}
	if d.Link != nil {
		l.Link = *d.Link
	}
	abs := func(path string) string {
		if filepath.IsAbs(path) {
			return path
		}
		return filepath.Join(filepath.Dir(cfg.path), path)
	}
	if strings.HasPrefix(l.Header, "./") || strings.HasPrefix(l.Header, "../") {
		l.Header = abs(l.Header)
	}
	for _, path := range d.Include {
		l.Include = append(l.Include, abs(path))
	}
	for _, path := range d.Lib {
		l.Lib = append(l.Lib, abs(path))
	}
	return l
}

type cImport struct {
	file string
	imp  *syntax.ImportDecl
}

type cImports struct {
	configs map[string]*projectConfig
	pending []cImport
}

func (c *cImports) addFile(file *syntax.File, cfg *projectConfig) {
	if c.configs == nil {
		c.configs = map[string]*projectConfig{}
	}
	c.configs[file.Path] = cfg
	for _, imp := range file.Imports {
		if strings.HasPrefix(imp.Path, "c:") {
			c.pending = append(c.pending, cImport{file.Path, imp})
		}
	}
}

type cHeaderReader func(cLibrary) (*cadapter.Library, error)

func (c *cImports) resolve(read cHeaderReader) (files []*syntax.File, diagnostics []syntax.Error) {
	type module struct {
		cfg    cLibrary
		lib    *cadapter.Library
		err    error
		target *syntax.File
		names  []syntax.ImportName
	}
	modules := map[string]*module{}
	for _, req := range c.pending {
		imp := req.imp
		report := func(msg string) {
			diagnostics = append(diagnostics, syntax.Error{File: req.file, Pos: imp.Pos, Msg: msg})
		}
		name := strings.TrimPrefix(imp.Path, "c:")
		if !packageName.MatchString(name) || imp.Extend {
			report("use import { name } from \"c:library\" and configure the header in zerulean.comp")
			continue
		}
		cfg := c.configs[req.file].cLibrary(name)
		m := modules[imp.Path]
		if m == nil {
			m = &module{cfg: cfg}
			m.lib, m.err = read(cfg)
			modules[imp.Path] = m
		} else if m.cfg.Header != cfg.Header || m.cfg.Link != cfg.Link || !slices.Equal(m.cfg.Include, cfg.Include) || !slices.Equal(m.cfg.Lib, cfg.Lib) {
			report("conflicting configurations for " + imp.Path + " between Zerulean packages")
			continue
		}
		if m.err != nil {
			report(m.err.Error())
			continue
		}
		// Las importaciones repetidas comparten una sola identidad nominal.
		names := append(m.names, imp.Names...)
		f, err := m.lib.Import(imp.Path, cfg.Link, names)
		if err != nil {
			report(err.Error())
			continue
		}
		m.names = names
		if m.target == nil {
			m.target = f
			files = append(files, f)
		} else {
			*m.target = *f
		}
		imp.Target = m.target
	}
	return
}

// Extern:new no necesita cabecera, pero comparte las rutas y el nombre de enlace.
func (c *cImports) link(p *ir.Program) []string {
	var paths []string
	for _, req := range c.pending {
		cfg := c.configs[req.file].cLibrary(strings.TrimPrefix(req.imp.Path, "c:"))
		paths = append(paths, cfg.Lib...)
	}
	for _, f := range p.Funcs {
		b, ok := f.Bridge.(*adapter.CFunction)
		if !ok || f.Module == nil {
			continue
		}
		if cfg := c.configs[f.Module.Path]; cfg != nil {
			dep := cfg.cLibrary(b.Link)
			b.Link = dep.Link
			paths = append(paths, dep.Lib...)
		}
	}
	var dirs []string
	for _, path := range paths {
		if !slices.Contains(dirs, path) {
			dirs = append(dirs, path)
		}
	}
	return dirs
}

func cSnapshot(entry string, cfg cLibrary) string {
	dir, err := os.UserCacheDir()
	if err != nil {
		return ""
	}
	abs, err := filepath.Abs(entry)
	if err != nil {
		return ""
	}
	key, _ := json.Marshal([]any{abs, cfg, os.Getenv("ZERULEAN_RUNNER"), os.Getenv("ZERULEAN_LIMA_VM")})
	return filepath.Join(dir, "zerulean", "clang", fmt.Sprintf("%x.json", sha256.Sum256(key)))
}

type clangOutput struct {
	AST    json.RawMessage
	Macros string
}

func cachedCHeader(entry string) cHeaderReader {
	return func(cfg cLibrary) (*cadapter.Library, error) {
		data, err := os.ReadFile(cSnapshot(entry, cfg))
		var out clangOutput
		if err != nil || json.Unmarshal(data, &out) != nil {
			return nil, fmt.Errorf("header %s is missing for the editor; run zer check <entry.zr> from the project", cfg.Header)
		}
		return cadapter.Parse(out.AST, []byte(out.Macros))
	}
}

func localCCompiler() (string, error) {
	for _, name := range []string{"clang", "cc"} {
		if path, err := exec.LookPath(name); err == nil {
			return path, nil
		}
	}
	return "", fmt.Errorf("clang or cc is missing from PATH: install a C compiler")
}

func clangHeader(entry string) cHeaderReader {
	return func(cfg cLibrary) (*cadapter.Library, error) {
		runner := &Runner{Kind: "local"}
		if kind := os.Getenv("ZERULEAN_RUNNER"); kind != "local" {
			if found, err := FindRunner(); err == nil {
				runner = found
			} else if kind != "" {
				return nil, err
			}
		}
		compiler, executable := "clang", "/usr/bin/env"
		if runner.Kind == "local" {
			var err error
			executable, err = localCCompiler()
			if err != nil {
				return nil, fmt.Errorf("C header %s: %w", cfg.Header, err)
			}
			// cc también puede ser Clang, como en macOS.
			compiler = filepath.Base(executable)
		}
		run := func(flags ...string) ([]byte, error) {
			var args []string
			if runner.Kind == "lima" {
				args = append(args, compiler)
			}
			args = append(args, "-x", "c", "-fno-builtin")
			for _, dir := range cfg.Include {
				args = append(args, "-I", dir)
			}
			args = append(args, flags...)
			cmd := runner.ExecCmd(nil, nil, executable, append(args, "-")...)
			cmd.Stdin = strings.NewReader("#include <" + cfg.Header + ">\n")
			data, err := cmd.Output()
			if err != nil {
				if runner.Kind == "lima" && cmd.ProcessState != nil && cmd.ProcessState.ExitCode() == 127 {
					return nil, fmt.Errorf("clang is needed to read C header %s; install it in the build environment", cfg.Header)
				}
				msg := commandError(err)
				if strings.Contains(msg, "file not found") {
					return nil, fmt.Errorf("missing C header %s or one of its dependencies: %s", cfg.Header, msg)
				}
				if compiler == "cc" {
					return nil, fmt.Errorf("could not read header %s with cc: use Clang or a cc that supports -ast-dump=json: %s", cfg.Header, msg)
				}
				return nil, fmt.Errorf("could not read header %s with clang; check that clang is installed: %s", cfg.Header, msg)
			}
			return data, nil
		}
		ast, err := run("-Xclang", "-ast-dump=json", "-fsyntax-only")
		if err != nil {
			return nil, err
		}
		macros, err := run("-dM", "-E")
		if err != nil {
			return nil, err
		}
		lib, err := cadapter.Parse(ast, macros)
		if err != nil {
			return nil, err
		}
		if path := cSnapshot(entry, cfg); path != "" && os.MkdirAll(filepath.Dir(path), 0755) == nil {
			if data, err := json.Marshal(clangOutput{ast, string(macros)}); err == nil {
				_ = writeIfChanged(path, string(data))
			}
		}
		return lib, nil
	}
}
