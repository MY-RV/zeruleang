package lsp

import (
	"fmt"
	"slices"

	"github.com/my-rv/zeruleang/internal/ir"
	"github.com/my-rv/zeruleang/internal/syntax"
)

// Short Spanish reference excerpts paraphrased from language/v0.md, sections
// 2-17. Kept in Go so the installed binary needs no checkout or network access.
var builtinDocs = map[string]string{
	"countOnes":     "Cuenta los bits en uno del entero.",
	"countZeros":    "Cuenta los bits en cero del entero.",
	"leadingZeros":  "Cuenta los ceros consecutivos desde el bit más significativo. Para cero devuelve el ancho del tipo.",
	"trailingZeros": "Cuenta los ceros consecutivos desde el bit menos significativo. Para cero devuelve el ancho del tipo.",
	"rotateLeft":    "Rota los bits hacia la izquierda. Los bits que salen vuelven a entrar por la derecha.",
	"rotateRight":   "Rota los bits hacia la derecha. Los bits que salen vuelven a entrar por la izquierda.",

	"UTF":        "Interface de utf8, utf16 y utf32; constraint <T: UTF> para texto siempre válido.",
	"Text":       "Conversiones infalibles entre codificaciones y reparación de datos crudos con Text:repair(datos).",
	"repair":     "Lee byte[] o u16[] prestado, también como vista. Reemplaza los tramos inválidos por U+FFFD y devuelve el texto junto con Error?, que indica cuántos tramos se reemplazaron y dónde empieza el primero.",
	"toUtf8":     "Convierte cualquier UTF a utf8 sin fallar.",
	"toText":     "Alias de Text:toUtf8: convierte cualquier UTF a text sin fallar.",
	"toUtf16":    "Convierte cualquier UTF a utf16 sin fallar.",
	"toUtf32":    "Convierte cualquier UTF a utf32 sin fallar.",
	"trim":       "Vista sin espacios Unicode en ambos extremos. En datos crudos conserva los tramos inválidos.",
	"trimStart":  "Vista del texto sin espacios Unicode al inicio.",
	"trimEnd":    "Vista del texto sin espacios Unicode al final.",
	"split":      "Devuelve un array de piezas propias. En datos crudos busca el separador por unidades y conserva los tramos inválidos de las piezas.",
	"replace":    "Copia con todas las coincidencias reemplazadas. En datos crudos busca por unidades.",
	"toUpper":    "Copia en mayúsculas Unicode, con la codificación del receptor.",
	"toLower":    "Copia en minúsculas Unicode, con la codificación del receptor.",
	"startsWith": "Comprueba si el receptor empieza con el argumento. En datos crudos compara unidades.",
	"endsWith":   "Comprueba si el receptor termina con el argumento. En datos crudos compara unidades.",
	"isEmpty":    "Indica si el texto está vacío.",
	"bytes":      "Vista de los bytes del texto en el orden de la máquina, sin copiar.",
	"runes":      "Vista de las runas del texto, sin copiar. Se puede recorrer e indexar.",
	"toFixed":    "Escribe el decimal con esa cantidad de decimales, redondeado.\n\n```zr\ns := precio.toFixed(2)\n```",
	"toBytes":    "Copia modificable byte[] de los bytes en el orden de la máquina.",
	"toRunes":    "Copia modificable rune[] con los escalares Unicode de cualquier UTF.",

	"stdo":      "Salida estándar; `line` agrega un salto y `write` escribe sin salto.\n\n```zr\nstdo.line(\"hola\")\n```",
	"stde":      "Salida de errores estándar.\n\n```zr\nstde.line(\"falló\")\n```",
	"stdi":      "Entrada estándar; `line(): text?` lee sin el salto de línea y devuelve `nil` al llegar al final. Los fallos de I/O son limitaciones capturables.\n\n```zr\nname := stdi.line()\n```",
	"stdp":      "El proceso: `args(): text[]` da los argumentos sin el nombre del programa, `env(nombre): text?` lee una variable de entorno y `exit(n)` termina ahí, sin correr los defer. Lo normal es salir con el return de main.\n\n```zr\npuerto := stdp.env(\"PUERTO\") ?? \"3000\"\n```",
	"len":       "Cantidad de piezas del array o texto (`usize`); en UTF-8 cuenta bytes.\n\n```zr\nn := xs.len()\n```",
	"cap":       "Capacidad reservada del array o texto.\n\n```zr\nn := xs.cap()\n```",
	"push":      "Añade al final y modifica el valor; acepta varios elementos o textos y spread.\n\n```zr\nxs.push(a, b)\n```",
	"pop":       "Quita y devuelve el último elemento o la última runa. Si está vacío, falla y se puede atender con rescue.\n\n```zr\nx := xs.pop()\n```",
	"reserve":   "Reserva capacidad para más elementos.\n\n```zr\nxs.reserve(10)\n```",
	"clear":     "Vacía el array o texto y conserva su capacidad.\n\n```zr\nxs.clear()\n```",
	"pushStart": "Extensión de librería: añade elementos al inicio del array; admite spread y requiere dueño o préstamo exclusivo.",
	"pushAt":    "Extensión de librería: inserta elementos en un índice usize; admite spread y detiene el bloque fuera de rango.",
	"popStart":  "Quita y devuelve el primer elemento del array. Si está vacío, falla y se puede atender con rescue.",
	"popAt":     "Quita y devuelve el elemento del array en el índice usize. Si el índice no existe, falla y se puede atender con rescue.",

	"tryPop":      "Quita el último elemento o la última runa y devuelve un Result. Si está vacío, devuelve un error.",
	"tryPopStart": "Quita el primer elemento del arreglo y devuelve un Result. Si está vacío, devuelve un error.",

	"get":       "Extensión de Iterable<T>: presta el elemento de esa posición, o da un error si no existe.\n\n```zr\nx, e := xs.get(0)\n```",
	"contains":  "En Iterable<T> busca un elemento usando ==.",
	"map":       "Extensión de Iterable<T>: transforma sus elementos y devuelve un array independiente.",
	"indexOf":   "Extensión de Iterable<T>: devuelve la posición del primer elemento igual, o nil si no está.",
	"sort":      "Ordena el mismo arreglo sin copiarlo. Acepta una comparación.\n\n```zr\nxs.sort((a, b) => a.edad < b.edad)\n```",
	"toSorted":  "Extensión de Iterable<T>: devuelve un arreglo nuevo y ordenado, con elementos clonados. Acepta una comparación.",
	"swap":      "Intercambia dos posiciones del arreglo sin clonar los elementos.\n\n```zr\nxs.swap(0, 1)\n```",
	"fill":      "Llena todas las posiciones de un arreglo con el valor.\n\n```zr\nArray:fill(xs, 0)\n```",
	"join":      "Une las partes con un separador.\n\n```zr\nText:join(partes, \", \")\n```",
	"filter":    "Extensión de Iterable<T>: devuelve un array con los elementos que cumplen el predicado.",
	"text":      "Alias de `utf8`: texto UTF-8 siempre válido. Las llaves interpolan expresiones.\n\n```zr\ns: text = \"hola {name}\"\n```",
	"utf8":      "Texto UTF-8 válido; sus piezas son bytes.\n\n```zr\ns: utf8 = \"hola\"\n```",
	"utf16":     "Texto UTF-16 válido; sus piezas son `u16`.\n\n```zr\ns := Text:toUtf16(\"hola\")\n```",
	"utf32":     "Texto UTF-32 válido; sus piezas son runas.\n\n```zr\ns := Text:toUtf32(\"hola\")\n```",
	"byte":      "Alias de `u8`: entero sin signo de 8 bits, sin conversión entre ambos.\n\n```zr\nb: byte = 65\n```",
	"rune":      "Un carácter Unicode válido de 4 bytes.\n\n```zr\nc: rune = 'ñ'\n```",
	"async":     "Lanza una tarea ligera que puede cambiar de hilo al esperar. Devuelve `Async<T>`.\n\n```zr\nt := async getUser(id)\n```",
	"fiber":     "Lanza una tarea ligera que permanece en el hilo que la lanzó. Admite valores `#[sglthrd]` y devuelve `Async<T>`.\n\n```zr\nt := fiber getUser(id)\n```",
	"sglthrd":   "Marca un struct que no puede salir de su hilo. Usa `fiber` para conservarlo durante una espera.",
	"thread":    "Ejecuta un bloque en un hilo real para CPU o llamadas que bloquean.\n\n```zr\nt := thread crunch(data)\n```",
	"defer":     "Ejecuta al salir del bloque; `defer#` se asocia a la función.\n\n```zr\ndefer conn.close()\n```",
	"lock":      "Toma el permiso de una portilla para leer o escribir dentro del bloque.\n\n```zr\nlock r.write { r.write.v.inc() }\n```",
	"checked":   "Captura limitaciones de máquina escritas en su bloque como `T?, Error?`. Es léxico.\n\n```zr\nvalue, err := checked { return 1 / 0 }\n```",
	"unsafe":    "Marca funciones y delimita los bloques desde los que se pueden llamar. El nivel por defecto es `structured`. La opción `{ level: \"unstructured\" }` selecciona el otro nivel.\n\n```zr\nunsafe f() {}\nmain() { unsafe { f() } }\n```",
	"rescue":    "Maneja limitaciones y `raise` del bloque anterior. Recibe un `Error`.\n\n```zr\n{ work() } rescue(e) { stde.line(e.errmsg()) }\n```",
	"raise":     "Lanza un fallo a partir de `text` o `Error`. Un `rescue` exterior puede atenderlo.\n\n```zr\nraise \"sin config\"\n```",
	"ref":       "Mueve un valor a una caja. Sobre un Ref, da otra manija de la misma caja. Para escribir el tipo importa Ref de `zr:sync`.\n\n```zr\nr := ref valor\n```",
	"iref":      "Congela un valor. Si es una tarea, s.v.wait() comparte su resultado. Para escribir el tipo importa IRef de `zr:sync`.",
	"vref":      "Da una manija de solo lectura a la misma caja. Para escribir el tipo importa VRef de `zr:sync`.",
	"clone":     "Usa `[clone]` si el tipo lo define. En otro caso copia campo por campo. Las manijas conservan la misma caja.\n\n```zr\ncopy := clone original\n```",
	"struct":    "Declara un tipo con campos y métodos.\n\n```zr\nstruct User { name: text }\n```",
	"enum":      "Declara constantes nominales; puede incluir una tabla de datos fija.\n\n```zr\nenum Color { Red, Green }\n```",
	"interface": "Contrato de métodos, implícito por defecto.\n\n```zr\ninterface Named { name(): text }\n```",
	"explicit":  "Una interface explícita requiere adhesión declarada en el struct.\n\n```zr\nexplicit interface Named { name(): text }\n```",
	"type":      "Alias o tipo de compilación; no agrega una capa de runtime.\n\n```zr\ntype Pair = { x: i32, y: i32 }\n```",
	"extend":    "Trae extensiones de otro módulo, con alias opcional.\n\n```zr\nextend { clamp } from \"./num.ext\"\n```",
	"import":    "Importa nombres de un módulo.\n\n```zr\nimport { User } from \"./user\"\n```",
	"from":      "Indica el módulo de un `import` o `extend`.\n\n```zr\nimport { User } from \"./user\"\n```",
	"as":        "Convierte valores; las conversiones que fallan devuelven valor y error opcionales. También renombra imports.\n\n```zr\nn, err := \"42\" as i32\n```",
	"for":       "Repite un bloque con o sin condición, o recorre elementos. La posición opcional va al final, es de tipo usize y empieza en cero.\n\n```zr\nfor#rows row, i in rows {\n  if i == 2 { break#rows }\n  stdo.line(row)\n}\n```",
	"in":        "Recorre los elementos de un iterable. Los paréntesis separan las partes de una tupla.\n\n```zr\nfor value, i in xs { stdo.line(\"{i}: {value}\") }\nfor (a, b), i in pairs { stdo.line(\"{i}: {a}, {b}\") }\n```",
	"break":     "Sale del ciclo; `#tag` selecciona el bloque de destino.\n\n```zr\nbreak#rows\n```",
	"continue":  "Pasa a la siguiente iteración del ciclo indicado.\n\n```zr\ncontinue#rows\n```",
	"return":    "Devuelve un valor desde la función o el bloque indicado por un tag.\n\n```zr\nreturn 42\n```",
	"if":        "Ejecuta un bloque según una condición; también puede producir un valor.\n\n```zr\nx := if ok => 1 else => 0\n```",
	"elif":      "Añade otra condición a un `if`.\n\n```zr\nif a { first() } elif b { second() }\n```",
	"else":      "Alternativa de un `if` o `match`.\n\n```zr\nif ok { yes() } else { no() }\n```",
	"match":     "Selecciona un bloque o valor según el sujeto.\n\n```zr\nx := match n { 0 => 1; else => 2 }\n```",
	"yield":     "Entrega un elemento y suspende un iterador perezoso.\n\n```zr\nyield item\n```",
	"nil":       "Ausencia de valor en un tipo opcional `T?`.\n\n```zr\nx: i32? = nil\n```",
	"bool":      "Valor booleano: `true` o `false`.\n\n```zr\nok: bool = true\n```",
	"true":      "Valor booleano verdadero.\n\n```zr\nok := true\n```",
	"false":     "Valor booleano falso.\n\n```zr\nok := false\n```",
	"pub":       "Visibilidad pública, accesible desde otros paquetes.\n\n```zr\npub greet() {}\n```",
	"loc":       "Visibilidad limitada al archivo.\n\n```zr\nloc helper() {}\n```",
	"itn":       "Visibilidad interna al paquete.\n\n```zr\nitn helper() {}\n```",
	"prv":       "Campo o método privado.\n\n```zr\nstruct User { prv id: i32 }\n```",
	"Hashable":  "Puede ser clave de HashMap o elemento de HashSet. Admite enteros, bool, rune, texto, enums y compuestos de esos tipos, sin decimales ni igualdad propia.",
	"Textable":  "Admite escribir el valor como texto. Los tipos propios pueden definir el método `[text]`.",
	"Error":     "Interfaz explícita para errores. Un struct que la declara implementa `errmsg(): text`.",
	"errmsg":    "Devuelve el mensaje de un `Error`.",
	"error":     "Crea un `Error` a partir de un mensaje `text`.\n\n```zr\nerr := error(\"dato inválido\")\n```",
}

func init() {
	for _, name := range []string{"i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize", "f32", "f64"} {
		builtinDocs[name] = "Tipo numérico `" + name + "`; una anotación o parámetro determina el tipo del literal.\n\n```zr\nn: " + name + " = 1\n```"
	}
}

func (x *index) integerBuiltins() {
	for name, owner := range x.primitives {
		t, ok := ir.Lookup(name)
		if !ok || !ir.IsInt(t) || owner.name != name {
			continue
		}
		for _, method := range []string{"countOnes", "countZeros", "leadingZeros", "trailingZeros"} {
			putMethod(x.native, owner, method, &symbol{
				name: method, signature: method + "(): u32", docs: builtinDocs[method], ret: x.primitives["u32"],
			})
		}
		for _, method := range []string{"rotateLeft", "rotateRight"} {
			putMethod(x.native, owner, method, &symbol{
				name: method, signature: method + "(n: u32): " + name, docs: builtinDocs[method], ret: owner,
			})
		}
	}
}

func (x *index) rawTextBuiltins() {
	const repairSignature = "Text:repair(datos: byte[]): (text, Error?)\nText:repair(datos: u16[]): (utf16, Error?)"
	x.primitives["Text"] = &symbol{name: "Text", signature: "Text", docs: builtinDocs["Text"], fields: map[string]*symbol{
		"repair": {name: "repair", signature: repairSignature, docs: builtinDocs["repair"]},
	}}
	for _, width := range []struct{ units, text string }{{"u8", "text"}, {"u16", "utf16"}} {
		array := x.arrayType(x.primitives[width.units])
		arrayName := width.units + "[]"
		pattern := arrayName + " | " + width.text
		method := func(name, signature string, ret *symbol) {
			putMethod(x.native, array, name, &symbol{
				name: name, signature: name + signature, docs: builtinDocs[name], ret: ret,
			})
		}
		method("trim", "(): "+arrayName, array)
		method("split", "(separador: "+pattern+"): "+arrayName+"[]", x.arrayType(array))
		method("replace", "(buscar: "+pattern+", reemplazo: "+pattern+"): "+arrayName, array)
		method("startsWith", "(prefijo: "+pattern+"): bool", x.primitives["bool"])
		method("endsWith", "(sufijo: "+pattern+"): bool", x.primitives["bool"])
	}
}

func (x *index) textRepairResult(input, checked *symbol) *symbol {
	if checked != nil {
		if len(checked.elems) == 0 || checked.elems[0] != x.primitives["text"] {
			return checked
		}
		// La firma pública de repair dice text para el resultado UTF-8.
		result := *checked
		result.elems = slices.Clone(checked.elems)
		result.elems[0] = &symbol{name: "text", alias: checked.elems[0]}
		return &result
	}
	var text *symbol
	switch input {
	case x.arrayType(x.primitives["u8"]):
		text = &symbol{name: "text", alias: x.primitives["text"]}
	case x.arrayType(x.primitives["u16"]):
		text = x.primitives["utf16"]
	default:
		return nil
	}
	return &symbol{elems: []*symbol{text, x.textErrorOptional()}}
}

func (x *index) textErrorOptional() *symbol {
	return &symbol{name: "Error?", alias: x.primitives["Error"]}
}

func (x *index) timeBuiltins() map[string]*symbol {
	duration := &symbol{name: "Time", signature: "Time", docs: "Cantidad de tiempo con precisión de nanosegundos. Se importa de `zr:time`.", fields: map[string]*symbol{}}
	number := func(owner *symbol, name, args, ret, docs string) {
		putMethod(x.native, owner, name, &symbol{name: name, signature: name + "(" + args + "): " + ret, ret: x.primitives[ret], docs: docs})
	}
	readers := func(owner *symbol) {
		for _, unit := range ir.TimeUnits {
			if unit.Reader != "" {
				number(owner, unit.Reader, "", "i32", fmt.Sprintf("Lo que sobra de la unidad siguiente, de 0 a %d.", unit.Cycle-1))
			}
			number(owner, unit.Total, "", "i128", "Todo el tiempo en esta unidad, redondeado hacia abajo.")
		}
		putMethod(x.native, owner, "add", &symbol{name: "add", signature: "add(t: Time): " + owner.name, ret: owner, docs: "Da otro valor. Con un Time negativo, resta."})
	}
	associated := func(owner *symbol, name, args, ret, docs string) {
		owner.fields[name] = &symbol{name: name, signature: owner.name + ":" + name + "(" + args + "): " + ret, ret: owner, docs: docs}
	}
	for _, unit := range ir.TimeUnits {
		if unit.Constructor != "" {
			associated(duration, unit.Constructor, "n: Integer", "Time", "Construye un `Time` a partir de una cantidad entera.")
		}
	}
	readers(duration)
	moment := func(name, docs string) *symbol {
		s := &symbol{name: name, signature: name, docs: docs, fields: map[string]*symbol{}}
		associated(s, "now", "", name, docs)
		readers(s)
		return s
	}
	date := moment("DateTime", "Una fecha con hora, en UTC. Se importa de `zr:time`.")
	associated(date, "fromMillis", "n: Integer", "DateTime", "La fecha a esos milisegundos de 1970.")
	associated(date, "from", "{ year, month, day, hour, minute, second, milli, micro, nano }", "Result<DateTime>", "Crea una fecha. Desde hour, lo que falte vale cero. Da un error si la fecha no existe.")
	associated(date, "parse", "texto: text", "Result<DateTime>", "Lee una fecha como `2026-12-28T22:24:00Z`. Con `-06:00` al final la pasa a UTC.")
	number(date, "years", "", "i64", "El año.")
	number(date, "months", "", "i32", "El mes, de 1 a 12.")
	number(date, "days", "", "i32", "El día del mes, de 1 a 31.")
	number(date, "yearDays", "", "i32", "El día del año, de 1 a 366.")
	for name, unit := range map[string]string{"addMonths": "meses", "addYears": "años"} {
		putMethod(x.native, date, name, &symbol{name: name, signature: name + "(n: i64, { overflow: \"cap\" | \"carry\" }?): DateTime", ret: date,
			docs: "Suma " + unit + " de calendario. Si el día no existe, `cap` da el último del mes y `carry` pasa los días que faltan al siguiente."})
	}
	async := x.primitives["Async"]
	putMethod(x.native, async, "wait", &symbol{
		name: "wait", signature: "wait(" + waitOptions + "): Result<T>", docs: waitDocs, waitOptions: true,
	})
	receipt := &symbol{name: "Async<void>"}
	putMethod(x.native, receipt, "wait", &symbol{
		name: "wait", signature: "wait(" + waitOptions + "): Error?", docs: waitDocs, waitOptions: true,
	})
	x.primitives["Async"].fields["sleep"] = &symbol{
		name: "sleep", signature: "Async:sleep(t: Time): Async<void>", ret: receipt,
		docs: "Espera sin bloquear el hilo.",
	}
	x.primitives["Async"].fields["until"] = &symbol{
		name: "until", signature: "Async:until(condition: () => bool, " + waitOptions + "): Async<void>", ret: receipt,
		docs: "Espera hasta que se cumpla la condición, venza el plazo o se cancele el token.", waitOptions: true,
	}
	x.primitives["Thread"].fields["sleep"] = &symbol{
		name: "sleep", signature: "Thread:sleep(t: Time)", docs: "Detiene el hilo durante el tiempo indicado.",
	}
	return map[string]*symbol{
		"Time":     duration,
		"Instant":  moment("Instant", "Momento de un reloj monótono. Se importa de `zr:time`."),
		"DateTime": date,
	}
}

func (x *index) atomicType(fi *fileIndex, arg *syntax.TypeExpr, env *environment) *symbol {
	return x.atomicSymbol(fi.typeText(arg), x.typeSymbol(fi, arg, env))
}

func (x *index) atomicSymbol(t string, elem *symbol) *symbol {
	name := "Atomic<" + t + ">"
	a := &symbol{name: name, signature: name, docs: x.exports["Atomic"].docs, fields: map[string]*symbol{}}
	a.fields["new"] = &symbol{name: "new", associated: true, signature: name + ":new(v: " + t + "): " + name, ret: a, docs: "Crea un atómico con el valor inicial."}
	method := func(name, signature, docs string, ret *symbol) {
		putMethod(x.native, a, name, &symbol{name: name, signature: name + signature, docs: docs, ret: ret})
	}
	const order = " El orden predeterminado es `seqcst`."
	const options = ", { order: text }?)"
	method("get", "({ order: text }?): "+t, "Lee el valor."+order, elem)
	method("set", "(v: "+t+options, "Guarda el valor."+order, nil)
	method("change", "((de, a): ("+t+", "+t+")"+options+": bool", "Cambia el valor si coincide con de y devuelve si lo logró."+order, x.primitives["bool"])
	method("waitWhileEq", "(v: "+t+options, "Espera mientras valga v. En async o fiber suspende la tarea."+order, nil)
	method("wake", "()", "Despierta a uno de los que esperan en este atómico.", nil)
	method("wakeAll", "()", "Despierta a todos los que esperan en este atómico.", nil)
	if elem == x.primitives["bool"] {
		for _, op := range []string{"and", "or"} {
			method(op, "(v: bool"+options+": bool", "Aplica "+op+" y devuelve el valor anterior."+order, elem)
		}
	} else if typ, ok := ir.Lookup(t); ok && ir.IntegerList().Contains(typ) {
		method("add", "(n: "+t+options+": "+t, "Suma y devuelve el valor anterior. Al desbordarse da la vuelta."+order, elem)
	}
	return a
}
