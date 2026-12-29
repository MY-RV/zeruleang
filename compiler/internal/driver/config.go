package driver

import (
	"fmt"
	"io"
	"maps"
	"os"
	"path/filepath"
	"regexp"
	"slices"
	"strings"

	"gopkg.in/yaml.v3"
)

type projectConfig struct {
	C       map[string]cDependency     `yaml:"c"`
	Name    string                     `yaml:"name"`
	Deps    map[string]string          `yaml:"deps"`
	Rust    map[string]crateDependency `yaml:"rust"`
	Members []string                   `yaml:"members"`
	Runtime struct {
		Use string `yaml:"use"`
	} `yaml:"runtime"`
	path     string
	cLibDirs []string
}

// Cargo package spelling is kept in the manifest. Rust import paths use underscores.
type crateDependency struct {
	Version         string
	Features        []string
	DefaultFeatures *bool
	Optional        *bool
	imported        bool // a zerulean file imports this dependency
}

func (d *crateDependency) UnmarshalYAML(n *yaml.Node) error {
	if n.Kind == yaml.ScalarNode && n.Tag == "!!str" {
		d.Version = n.Value
	} else if n.Kind == yaml.MappingNode {
		seen := map[string]bool{}
		for i := 0; i < len(n.Content); i += 2 {
			k, value := n.Content[i], n.Content[i+1]
			if seen[k.Value] {
				return fmt.Errorf("campo repetido en crate: %s", k.Value)
			}
			seen[k.Value] = true
			switch k.Value {
			case "version":
				if value.Kind != yaml.ScalarNode || value.Tag != "!!str" {
					return fmt.Errorf("version necesita un string entre comillas")
				}
				d.Version = value.Value
			case "default-features", "optional":
				if value.Kind != yaml.ScalarNode || value.Tag != "!!bool" {
					return fmt.Errorf("%s necesita true o false", k.Value)
				}
				var enabled bool
				if err := value.Decode(&enabled); err != nil {
					return err
				}
				if k.Value == "optional" {
					d.Optional = &enabled
				} else {
					d.DefaultFeatures = &enabled
				}
			case "features":
				if value.Kind != yaml.SequenceNode {
					return fmt.Errorf("features necesita una lista")
				}
				for _, item := range value.Content {
					if item.Kind != yaml.ScalarNode || item.Tag != "!!str" || strings.TrimSpace(item.Value) == "" {
						return fmt.Errorf("feature de Cargo inválida")
					}
					d.Features = append(d.Features, item.Value)
				}
			default:
				return fmt.Errorf("opción desconocida de crate: %s", k.Value)
			}
		}
	}
	if strings.TrimSpace(d.Version) == "" || strings.ContainsAny(d.Version, "\r\n") {
		return fmt.Errorf("el crate necesita una versión de Cargo entre comillas")
	}
	return nil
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
	for _, member := range c.Members {
		path := member
		if !filepath.IsAbs(path) {
			path = filepath.Join(filepath.Dir(c.path), path)
		}
		if _, err := os.Stat(path); err != nil {
			if os.IsNotExist(err) {
				return fail(fmt.Sprintf("el miembro %q no existe; corrige la ruta en members", member))
			}
			return nil, fmt.Errorf("%s: members: %w", c.path, err)
		}
	}
	names := map[string]bool{}
	for name := range c.Rust {
		ident := strings.ReplaceAll(name, "-", "_")
		if names[ident] {
			return fail("dos crates usan el mismo nombre Rust: " + ident)
		}
		names[ident] = true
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

type manifestNeeds struct {
	tokio     bool
	zrrt      bool
	zrrtTokio bool // El código generado lanza tareas async con Tokio.
	bridges   map[string]string
}

func (c *projectConfig) manifest(name string, needs manifestNeeds) string {
	if c.Name != "" {
		name = c.Name
	}
	out := fmt.Sprintf("[package]\nname = %q\nversion = \"0.0.0\"\nedition = \"2021\"\nrust-version = %q\n\n[profile.dev]\noverflow-checks = true\n\n[profile.release]\noverflow-checks = false\n", name, minimumRust)
	deps := make(map[string]crateDependency, len(c.Rust)+1)
	for k, dep := range c.Rust {
		deps[k] = dep
	}
	if needs.tokio {
		t := deps["tokio"]
		if t.Version == "" {
			t.Version = "1"
		}
		t.Features = append(slices.Clone(t.Features), "rt-multi-thread")
		deps["tokio"] = t
	}
	if len(deps) > 0 || needs.zrrt || len(needs.bridges) > 0 {
		out += "\n[dependencies]\n"
	}
	if needs.zrrt {
		out += `zrrt = { path = "zrrt"`
		if needs.zrrtTokio {
			out += `, features = ["tokio"]`
		}
		out += " }\n"
	}
	for _, name := range slices.Sorted(maps.Keys(needs.bridges)) {
		out += fmt.Sprintf("%s = { path = %s }\n", tomlString(name), tomlString(name))
	}
	var activeOptional []string
	for _, name := range slices.Sorted(maps.Keys(deps)) {
		dep := deps[name]
		if len(dep.Features) == 0 && dep.DefaultFeatures == nil && dep.Optional == nil {
			out += tomlString(name) + " = " + tomlString(dep.Version) + "\n"
			continue
		}
		fields := []string{"version = " + tomlString(dep.Version)}
		if dep.DefaultFeatures != nil {
			fields = append(fields, fmt.Sprintf("default-features = %t", *dep.DefaultFeatures))
		}
		if len(dep.Features) > 0 {
			features := slices.Clone(dep.Features)
			slices.Sort(features)
			var quoted []string
			for _, feature := range slices.Compact(features) {
				quoted = append(quoted, tomlString(feature))
			}
			fields = append(fields, "features = ["+strings.Join(quoted, ", ")+"]")
		}
		if dep.Optional != nil {
			fields = append(fields, fmt.Sprintf("optional = %t", *dep.Optional))
			if *dep.Optional && (dep.imported || name == "tokio" && needs.tokio) {
				activeOptional = append(activeOptional, tomlString("dep:"+name))
			}
		}
		out += fmt.Sprintf("%s = { %s }\n", tomlString(name), strings.Join(fields, ", "))
	}
	if len(activeOptional) > 0 {
		out += "\n[features]\ndefault = [" + strings.Join(activeOptional, ", ") + "]\n"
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
		if strings.HasPrefix(section, "c.") {
			switch key.Value {
			case "include", "lib":
				continue
			case "header", "link":
				if strings.ContainsAny(value.Value, "<>\r\n\x00") || key.Value == "header" && strings.TrimSpace(value.Value) == "" {
					return fmt.Errorf("valor inválido de %s.%s", section, key.Value)
				}
			default:
				return fmt.Errorf("opción desconocida %q: quítala de zerulean.comp", section+"."+key.Value)
			}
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
			case "deps", "runtime", "rust", "c":
				if err := validateConfigNodes(value, key.Value); err != nil {
					return err
				}
				continue
			case "name":
			default:
				return fmt.Errorf("opción desconocida %q: quítala de zerulean.comp", key.Value)
			}
		case "c":
			if !packageName.MatchString(key.Value) || value.Kind != yaml.MappingNode {
				return fmt.Errorf("librería de C inválida %q", key.Value)
			}
			if err := validateConfigNodes(value, "c."+key.Value); err != nil {
				return err
			}
			continue
		case "rust":
			if internalRustCrate(key.Value) {
				return fmt.Errorf("%s es interno del compilador", key.Value)
			}
			if !packageName.MatchString(key.Value) || value.Tag == "!!null" {
				return fmt.Errorf("dependencia Rust inválida %q", key.Value)
			}
			continue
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

func (c *projectConfig) adapterNeedsTokio(runtime string) bool {
	t, ok := c.Rust["tokio"]
	return ok && runtime != "std" && (t.Optional == nil || !*t.Optional || t.imported)
}

// runtime es el motor de las tareas: el propio, salvo que el proyecto pida otro
// o importe crates de Rust, que pueden necesitar Tokio.
func (c *projectConfig) runtime() string {
	if c.Runtime.Use == "" && len(c.Rust) == 0 {
		return "std"
	}
	return c.Runtime.Use
}
