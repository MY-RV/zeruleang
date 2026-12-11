package driver

import (
	"fmt"
	"io"
	"os"
	"path/filepath"
	"regexp"
	"strings"

	"gopkg.in/yaml.v3"
)

type projectConfig struct {
	Name    string            `yaml:"name"`
	Deps    map[string]string `yaml:"deps"`
	Members []string          `yaml:"members"`
	Runtime struct {
		Use string `yaml:"use"`
	} `yaml:"runtime"`
	path string
}

var packageName = regexp.MustCompile(`^[A-Za-z][A-Za-z0-9_-]*$`)

func readConfig(entry string) (*projectConfig, error) {
	abs, err := filepath.Abs(entry)
	if err != nil {
		return nil, err
	}
	c := &projectConfig{}
	for dir := filepath.Dir(abs); ; dir = filepath.Dir(dir) {
		path := filepath.Join(dir, "zerulean.comp")
		data, err := os.ReadFile(path)
		if err == nil {
			c.path = path
			var node yaml.Node
			if err := yaml.Unmarshal(data, &node); err != nil {
				return nil, fmt.Errorf("%s: config inválida: %v", path, err)
			}
			if err := validateConfigNodes(&node, ""); err != nil {
				return nil, fmt.Errorf("%s: %w", path, err)
			}
			dec := yaml.NewDecoder(strings.NewReader(string(data)))
			dec.KnownFields(true)
			if err := dec.Decode(c); err != nil {
				return nil, fmt.Errorf("%s: config inválida: %v", path, err)
			}
			var extra any
			if err := dec.Decode(&extra); err != io.EOF {
				return nil, fmt.Errorf("%s: usa un solo documento YAML", path)
			}
			break
		}
		if !os.IsNotExist(err) {
			return nil, err
		}
		if filepath.Dir(dir) == dir {
			break
		}
	}
	fail := func(msg string) (*projectConfig, error) { return nil, fmt.Errorf("%s: %s", c.path, msg) }
	if c.Name != "" && !packageName.MatchString(c.Name) {
		return fail("name inválido: usa letras, números, - o _")
	}
	if c.Runtime.Use != "" && c.Runtime.Use != "std" && c.Runtime.Use != "tokio" {
		return fail("runtime.use desconocido: usa tokio o std")
	}
	return c, nil
}

// A relative import can cross into a project with its own zerulean.comp.
func relativeModule(path, name, pkg string, local *projectConfig) (string, string, *projectConfig, error) {
	target := filepath.Join(filepath.Dir(path), filepath.FromSlash(name))
	if !strings.HasSuffix(target, ".zr") {
		target += ".zr"
	}
	configPath := target
	if real, err := filepath.EvalSymlinks(target); err == nil {
		configPath = real
	}
	cfg, err := readConfig(configPath)
	if err != nil {
		return target, pkg, local, err
	}
	if cfg.path == "" {
		return target, pkg, local, nil
	}
	dir := filepath.Dir(cfg.path)
	if real, err := filepath.EvalSymlinks(dir); err == nil {
		dir = real
	}
	if local.path == "" && dir != pkg {
		// An explicitly loaded dependency without a manifest keeps its own
		// identity even when it lives under the importer's project directory.
		if rel, err := filepath.Rel(dir, pkg); err == nil && rel != ".." && !strings.HasPrefix(rel, ".."+string(filepath.Separator)) {
			return target, pkg, local, nil
		}
	}
	return target, dir, cfg, nil
}
func (c *projectConfig) manifest(name string, tokio bool) string {
	if c.Name != "" {
		name = c.Name
	}
	out := fmt.Sprintf("[package]\nname = %q\nversion = \"0.0.0\"\nedition = \"2021\"\n\n[profile.dev]\noverflow-checks = true\n\n[profile.release]\noverflow-checks = false\n", name)
	if tokio {
		out += "\n[dependencies]\n\"tokio\" = { version = \"1\", features = [\"rt-multi-thread\"] }\n"
	}
	return out
}

func validateConfigNodes(n *yaml.Node, section string) error {
	if n.Kind == yaml.DocumentNode {
		if len(n.Content) == 0 {
			return fmt.Errorf("config vacía: usa un mapa YAML")
		}
		return validateConfigNodes(n.Content[0], section)
	}
	if n.Kind != yaml.MappingNode {
		return fmt.Errorf("config inválida: usa un mapa YAML")
	}
	for i := 0; i < len(n.Content); i += 2 {
		key, value := n.Content[i], n.Content[i+1]
		if key.Kind != yaml.ScalarNode || key.Tag != "!!str" {
			return fmt.Errorf("clave inválida en config")
		}
		switch section {
		case "":
			switch key.Value {
			case "members":
				if value.Kind != yaml.SequenceNode {
					return fmt.Errorf("members necesita una lista de rutas")
				}
				for _, member := range value.Content {
					if member.Kind != yaml.ScalarNode || member.Tag != "!!str" {
						return fmt.Errorf("cada miembro necesita una ruta de texto")
					}
				}
				continue
			case "deps", "runtime":
				if err := validateConfigNodes(value, key.Value); err != nil {
					return err
				}
				continue
			case "name":
			default:
				return fmt.Errorf("opción desconocida %q: quítala de zerulean.comp", key.Value)
			}
		case "deps":
			if !packageName.MatchString(key.Value) || value.Kind != yaml.ScalarNode || value.Tag != "!!str" || !(strings.HasPrefix(value.Value, "./") || strings.HasPrefix(value.Value, "../")) {
				return fmt.Errorf("dependencia local inválida %q: usa nombre: ../ruta o ./ruta", key.Value)
			}
		case "runtime":
			if key.Value != "use" {
				return fmt.Errorf("opción desconocida %q: quítala de zerulean.comp", "runtime."+key.Value)
			}
		}
		if value.Kind != yaml.ScalarNode || value.Tag != "!!str" {
			return fmt.Errorf("%s necesita un string: escribe el valor entre comillas", key.Value)
		}
	}
	return nil
}
