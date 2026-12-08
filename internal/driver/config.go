package driver

import (
	"fmt"
	"io"
	"os"
	"path/filepath"
	"regexp"
	"sort"
	"strings"

	"gopkg.in/yaml.v3"
)

type projectConfig struct {
	Name    string            `yaml:"name"`
	Deps    map[string]string `yaml:"deps"`
	Runtime struct {
		Use string `yaml:"use"`
	} `yaml:"runtime"`
	Checks map[string]string `yaml:"checks"`
	path   string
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
			if err := validateConfigNodes(&node); err != nil {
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
	for name, version := range c.Deps {
		if !strings.HasPrefix(name, "rust:") {
			return fail("todavía no: paquetes zerulean locales (" + name + ")")
		}
		if !packageName.MatchString(strings.TrimPrefix(name, "rust:")) || strings.TrimSpace(version) == "" || strings.ContainsAny(version, "\n\r") {
			return fail("dependencia inválida: usa rust:crate y una versión")
		}
	}
	choices := map[string][]string{"implicitClone": {"warning", "error"}, "dynamicDispatch": {"allow", "warn", "forbid"}, "extraGroupFields": {"error", "ignore"}, "orphanTasks": {"warning", "error", "stop"}, "overflow": {"checked", "unchecked"}, "limitations": {"stop", "stop-in-dev"}}
	defaults := map[string]string{"implicitClone": "warning", "dynamicDispatch": "allow", "extraGroupFields": "error", "orphanTasks": "warning", "overflow": "checked", "limitations": "stop"}
	for key, value := range c.Checks {
		allowed, ok := choices[key]
		if !ok {
			return fail("check desconocido: " + key)
		}
		valid := false
		for _, v := range allowed {
			valid = valid || v == value
		}
		if !valid {
			return fail("checks." + key + ": usa " + strings.Join(allowed, " | "))
		}
		if key == "implicitClone" || key != "overflow" && !(key == "orphanTasks" && value != "stop") && value != defaults[key] {
			return fail("todavía no: checks." + key + " = " + value)
		}
	}
	return c, nil
}
func (c *projectConfig) manifest(name string, tokio, tokioSync bool) string {
	if c.Name != "" {
		name = c.Name
	}
	checked := c.Checks["overflow"] != "unchecked"
	out := fmt.Sprintf("[package]\nname = %q\nversion = \"0.0.0\"\nedition = \"2021\"\n\n[profile.release]\noverflow-checks = %t\n", name, checked)
	if !checked {
		out += "\n[profile.dev]\noverflow-checks = false\n"
	}
	deps := map[string]string{}
	for k, v := range c.Deps {
		deps[strings.TrimPrefix(k, "rust:")] = v
	}
	if len(deps) > 0 || tokio {
		out += "\n[dependencies]\n"
	}
	if tokio && deps["tokio"] == "" {
		deps["tokio"] = "1"
	}
	keys := make([]string, 0, len(deps))
	for k := range deps {
		keys = append(keys, k)
	}
	sort.Strings(keys)
	for _, k := range keys {
		if k == "tokio" && tokio {
			features := `"rt"`
			if tokioSync {
				features += `, "sync"`
			}
			out += fmt.Sprintf("%s = { version = %s, features = [%s] }\n", tomlString(k), tomlString(deps[k]), features)
		} else {
			out += fmt.Sprintf("%s = %s\n", tomlString(k), tomlString(deps[k]))
		}
	}
	return out
}

func validateConfigNodes(n *yaml.Node) error {
	if n.Kind == yaml.DocumentNode {
		if len(n.Content) == 0 {
			return fmt.Errorf("config vacía: usa un mapa YAML")
		}
		return validateConfigNodes(n.Content[0])
	}
	if n.Kind != yaml.MappingNode {
		return fmt.Errorf("config inválida: usa un mapa YAML")
	}
	for i := 0; i < len(n.Content); i += 2 {
		key, value := n.Content[i], n.Content[i+1]
		if key.Kind != yaml.ScalarNode || key.Tag != "!!str" {
			return fmt.Errorf("clave inválida en config")
		}
		if value.Kind == yaml.MappingNode {
			if err := validateConfigNodes(value); err != nil {
				return err
			}
		} else if value.Kind != yaml.ScalarNode || value.Tag != "!!str" {
			return fmt.Errorf("%s necesita un string: escribe el valor entre comillas", key.Value)
		}
	}
	return nil
}
