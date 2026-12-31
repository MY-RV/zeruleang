package c

import (
	"strings"
	"testing"

	"github.com/my-rv/zeruleang/compiler/internal/adapter"
	"github.com/my-rv/zeruleang/compiler/internal/syntax"
)

// Reduced clang -ast-dump=json snapshot. Deliberately mix translatable and
// unsupported declarations in the same header.
const header = `{"kind":"TranslationUnitDecl","inner":[
	{"kind":"RecordDecl","tagUsed":"struct","name":"Handle"},
	{"kind":"TypedefDecl","name":"Handle","type":{"qualType":"struct Handle"}},
	{"kind":"EnumDecl","name":"Mode","fixedUnderlyingType":{"qualType":"unsigned short"}},
	{"kind":"RecordDecl","tagUsed":"struct","id":"1","completeDefinition":true,"inner":[
		{"kind":"FieldDecl","name":"x","type":{"qualType":"long"}},
		{"kind":"FieldDecl","name":"mode","type":{"qualType":"enum Mode"}}]},
	{"kind":"TypedefDecl","name":"Point","type":{"qualType":"struct Point"},"inner":[
		{"kind":"ElaboratedType","ownedTagDecl":{"id":"1"}}]},
	{"kind":"FunctionDecl","name":"open_handle","type":{"qualType":"Handle *(Point, const char *, size_t, void *)"},"inner":[
		{"kind":"ParmVarDecl","type":{"qualType":"Point"}},
		{"kind":"ParmVarDecl","type":{"qualType":"const char *"}},
		{"kind":"ParmVarDecl","type":{"qualType":"size_t"}},
		{"kind":"ParmVarDecl","type":{"qualType":"void *"}}]},
	{"kind":"FunctionDecl","name":"print","variadic":true},
	{"kind":"FunctionDecl","name":"bad","type":{"qualType":"Handle (void)"}},
	{"kind":"TypedefDecl","name":"Callback","type":{"qualType":"void (*)(int)"}},
	{"kind":"RecordDecl","tagUsed":"union","name":"Choice","completeDefinition":true},
	{"kind":"RecordDecl","tagUsed":"struct","name":"Bits","completeDefinition":true,"inner":[
		{"kind":"FieldDecl","name":"x","isBitfield":true,"type":{"qualType":"int"}}]},
	{"kind":"TypedefDecl","name":"Buffer","type":{"qualType":"int[4]"}}
]}`

func TestImport(t *testing.T) {
	for size, want := range map[string]string{"4": "i32", "8": "i64"} {
		l, err := Parse([]byte(header), []byte("#define __SIZEOF_SHORT__ 2\n#define __SIZEOF_LONG__ "+size))
		if err != nil {
			t.Fatal(err)
		}
		f, err := l.Import("c:test", "sample", []syntax.ImportName{{Name: "open_handle", Alias: "open"}, {Name: "Point"}, {Name: "Mode"}})
		if err != nil {
			t.Fatal(err)
		}
		fn := f.Funcs[0]
		b := fn.Bridge.(*adapter.CFunction)
		if b.Link != "sample" || b.Symbol != "open_handle" || !fn.Unsafe || fn.UnsafeLevel != syntax.UnsafeUnstructured || !fn.Ret.Optional || fn.Ret.Pointer.Name != "Handle" {
			t.Fatalf("bad signature: %+v", fn)
		}
		if len(fn.Params) != 4 || fn.Params[0].Type.Name != "Point" || fn.Params[2].Type.Name != "usize" {
			t.Fatalf("bad parameters: %+v", fn.Params)
		}
		for _, i := range []int{1, 3} {
			if p := fn.Params[i].Type; !p.Optional || p.Pointer.Name != "u8" {
				t.Fatalf("bad pointer: %+v", p)
			}
		}
		if len(f.Structs) != 2 || !f.Structs[0].COpaque || f.Structs[1].COpaque {
			t.Fatalf("bad records: %+v", f.Structs)
		}
		point := f.Structs[1]
		if *point.Attrs[0].Value != "c" || point.Fields[0].Type.Name != want || point.Fields[1].Type.Name != "u16" || f.Types[0].Type.Name != "u16" {
			t.Fatalf("bad layout: %+v", point)
		}
	}
}

func TestUnsupported(t *testing.T) {
	l, err := Parse([]byte(header), []byte("#define INC(x) ((x)+1)"))
	if err != nil {
		t.Fatal(err)
	}
	for name, want := range map[string]string{
		"INC": "macro", "missing": "does not exist", "print": "variadic", "bad": "opaque",
		"Callback": "function pointers", "Choice": "unions", "Bits": "bitfield", "Buffer": "arrays",
	} {
		_, err := l.Import("c:test", "", []syntax.ImportName{{Name: name}})
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("%s: want %q, got %v", name, want, err)
		}
	}
}
