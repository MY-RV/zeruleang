package ir

import (
	"slices"
	"strings"
)

// Las instancias pertenecen a la declaración, incluso cuando distintos
// módulos la importan con otros nombres. Cada una tiene sus propios métodos
// e implementaciones; las firmas pueden resolverse después de los imports.
func (i *Interface) Instantiate(args []Type) *Interface {
	if len(args) == 0 {
		return i
	}
	for _, instance := range i.Instances {
		if slices.Equal(instance.Args, args) {
			return instance
		}
	}
	instance := &Interface{Base: i, Args: slices.Clone(args), Name: i.Name, Vis: i.Vis, Module: i.Module, Explicit: i.Explicit}
	i.Instances = append(i.Instances, instance)
	return instance
}

func (i *Interface) String() string {
	if len(i.Args) == 0 {
		return i.Name
	}
	var args []string
	for _, a := range i.Args {
		args = append(args, a.String())
	}
	return i.Name + "<" + strings.Join(args, ", ") + ">"
}

func substituteInterfaces(base *Struct, sub map[*TypeParam]Type) []*Interface {
	if len(base.Interfaces) == 0 {
		return nil
	}
	out := make([]*Interface, len(base.Interfaces))
	for n, i := range base.Interfaces {
		out[n] = Substitute(i, sub).(*Interface)
	}
	return out
}
