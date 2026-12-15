# Decisiones cerradas

Fuente de verdad. Solo entra aquí lo que Minor confirmó. Todo lo demás vive en
[`open-questions.md`](./open-questions.md) o en borradores.


## Tipado

- **Estático con inferencia.** Nada de dinámico. Se anota cuando hace falta; el checker infiere el resto.
- **Anotaciones como sugarlang:** `nombre: Tipo`.

```zr
n := 42            // inferido
m: i64 = 42       // anotado
```

## Primitivos

- **Explícitos:** `i32`, `i64`, … Nunca un `int` / `number` ambiguo.
- **`byte`** = `u8` (nombre de Go). Siempre sin signo (no como el `byte` de Java).
- **`rune`** = un carácter Unicode válido, 4 bytes (nombre de Go, semántica del `char` de Rust:
  excluye los surrogates). Literal con comilla simple: `c: rune = 'ñ'`. Decidido por Minor
  2026-12-08 después de comparar 27 lenguajes: `char` significa cosas distintas según el lenguaje
  (byte en C, media unidad UTF-16 en Java/C#, grafema en Swift); `rune` solo significa esto.
- Un emoji simple es una runa (😀); uno compuesto es un grafema de varias runas
  (👨‍👩‍👧‍👦 = 7 runas, 25 bytes).
- **Grafema = `text`** (Minor 2026-12-08). No hay tipo propio: lo que una persona ve como una letra es una vista de texto,
  como en Mojo y Elixir. `for g in s.grph()` da textos; vive en la librería estándar
  (después de v0, necesita las tablas de Unicode). `==` de textos compara el contenido
  (runas, sin normalizar); en la misma codificación equivale a bytes.
- **Arrays: primitivo de segundo nivel** (Minor 2026-12-09): del lenguaje es la sintaxis (`T[]`,
  `[1, 2]`, índice, recorte); en concepto son un struct genérico (cabecera `ptr`, `len`, `cap`)
  cuya definición trae sus métodos nativos.
- **Métodos de arrays** (Minor 2026-12-09). Modifican el array directo (como Rust `Vec`); para
  conservar el original, `clone`. Los hereda `text`.
  - **Nativos** (la definición; tocan la cabecera por dentro): `len()`, `cap()`, `push`, `pop`,
    `reserve(n)`, `clear()`. Crear: `i32[]:new({ cap: 5 })` (espacio sin valores) o
    `i32[]:new({ len: 5, fill: 0 })` (valores explícitos; sin cero automático).
  - **Dos escrituras, como TS:** `T[]` y `Array<T>` son el mismo tipo (un array es un struct).
  - Quitar (`pop`, `clear`…) baja `len` pero no devuelve la memoria; `cap` solo crece al llenarse.
- **Qué puede hacer cada forma de tener un array** (Minor 2026-12-09); igual para `text`:

| Cómo lo tienes | Leer | Cambiar elementos | Crecer (`push`, `cap`, `reserve`, `clear`) | Rust |
|--|--|--|--|--|
| dueño: `xs := []`, campo, `*T[]` | sí | sí | sí | `Vec<T>` |
| préstamo exclusivo: `xs: &T[]` | sí | sí | sí | `&mut Vec<T>` |
| vista: `xs: T[]`, recorte `xs[0..3]` | sí | no | no (no compila) | `&[T]` |

  Una vista nunca crece, así que nunca pisa memoria ajena (el bug de `append` en Go).
  Arrays de tamaño fijo en el stack (`[T; N]`): después de v0.
  - **Extensiones** (librería): `pushStart`, `pushAt`, `popStart`, `popAt`.
  - **Lo demás** (Minor 2026-12-09): `get`, `map`, `filter`, `contains`, `sort`… son extensiones de
    la librería sobre `Iterable<T>`, estilo LINQ (sirven para todo lo recorrible).

```zr
xs.len()               // usize
xs.push(a, b)          // al final; variádico (...items: T[])
x := xs.pop()          // del final: T? (nil si está vacío)

xs.pushStart(...ys)    // extensión: al inicio
xs.pushAt(3, a)        // extensión: en una posición
y := xs.popStart()     // extensión: T?
z := xs.popAt(3)       // extensión: T (fuera de rango se detiene, como el índice)
```

  Nombres: el verbo estándar para el final (como Python `append` / `appendleft`); `Start` y `At`
  marcan lo demás. `popAt` como el `pop(i)` de Python.
- **`text` es azúcar sobre `byte[]`** (Minor 2026-12-09): primitivo del
  lenguaje, pero no en concepto. **Todo texto sigue las mismas reglas que un arreglo de bytes**
  (índice, recorte, `for`, métodos, tipos de retorno), más sus superpoderes de texto.
  `s[i]` da un `byte` y `for b in s` recorre bytes.
- **Tres tipos de texto, nombrados como los números** (Minor 2026-12-09):
  `utf8` (`u8[]` con texto), `utf16` (`u16[]` con texto: CJK más compacto, habla con JS/Java/Windows)
  y `utf32` (`rune[]`: índice por runa inmediato).
- **`text` es el alias de `utf8`** (Minor 2026-12-09), como `byte` de `u8`. **Reemplaza a `string`**:
  `string` era una metáfora (hilo de cuentas); `text` dice lo que es (como `text` de PostgreSQL).
- **Familia de texto** (Minor 2026-12-09):
  - **`Utf`**: la interface que cumplen todas las representaciones de texto (`utf8`, `utf16`, `utf32`).
  - **`Text`**: struct usado como espacio de nombres de funciones estáticas de conversión
    (`Text:toUtf16(x)`, `Text:toText(x)`…). No es un valor: `text` es el primitivo; `Text`, las funciones.
  - **Mezclar codificaciones** (`utf8 + utf16`, `push`): gana la de la izquierda, **con warning**.
- **Idea para después de v0** (Minor 2026-12-09): `utf8i` (nombre aceptado por Minor, revisable), UTF-8 con
  migajas explícitas (índice cada ~64 runas) para saltar por runa; en Swift son automáticas e invisibles.
- **Literales de texto** (Minor 2026-12-09; al final del día, después de probar `$"…"` y `${…}`):
  - **Sin prefijo: las llaves interpolan siempre**, como al inicio: `"hola {name}"`. Una llave
    literal se escapa con `\{` y `\}` (Minor: con `\` y la llave basta; sin `{{` / `}}`).
  - **Sin strings crudos** (Minor: Java no los tiene y Go casi no). Para
    rutas o regex se escribe `\\`.
  - Multilínea con backticks, como JS (interpola igual que `"…"`). **Sangría: la marca el cierre**
    (Minor; C# 11, Swift, Java y PHP 7.3): si el backtick de apertura termina su
    línea y el de cierre está solo en la suya, se quitan ese primer y último salto y, de cada línea,
    la sangría del cierre. Una línea con menos sangría, o tabs y espacios mezclados, no compila.
  - Escapes: `\x41` (byte, 2 dígitos); el de runa, **largo fijo rellenado con ceros** (Minor: las
    llaves se ven como ruido): `\u` + 6 dígitos (`\u01F600`); los 6 dígitos son el valor por defecto.
- **`push` sobre texto suma texto** (Minor 2026-12-09), igual que `+`: `s.push("abc")`.
- **Métodos de texto** (Minor 2026-12-09): librería estándar, como extensiones sobre `Utf` (sirven
  para los tres), en camelCase: `trim`, `split`, `replace`, `toUpper`, `toLower`, `startsWith`,
  `endsWith`. Unir: `a + b` y `push`. Convertir: `as` (`"42" as i32`) y la librería.
- **Todo texto es válido siempre** (Minor 2026-12-09). El compilador valida los literales; lo que
  entra de afuera pasa por `as` (`bytes as utf8` → `utf8?, error?`). Sin escotilla sin validar;
  bytes libres = `u8[]`, que ya no es texto.
- **Accesos, como métodos** (sin propiedades): `s.byte()`, `s.rune()`, `s.grph()`.
- **El índice de `for i, v in xs` es `usize`** (Minor 2026-12-09), como `len()`: `if i < xs.len()`
  compila directo.
- **Cada texto es un arreglo de su pieza** (Minor 2026-12-09): `s[i]`, `len()`, `for` y el recorte van por la pieza del tipo: byte en `utf8`, `u16`
  en `utf16`, runa en `utf32`.
- **Grafemas después de v0** (Minor 2026-12-09): `s.grph()` / `s.toGrph()` necesitan las tablas de
  Unicode; en v0 solo `byte` y `rune`.
- **Convertir entre `utfX` nunca falla** (Minor 2026-12-09):
  `Text:toUtf8/toUtf16/toUtf32(x)`. `as` queda para lo que sí puede fallar (bytes → texto, texto → número).
- **`==` entre codificaciones compara el contenido** (Minor 2026-12-09, como `equals` de Java):
  `utf8("año") == utf16("año")` es `true`.
- **`===` es identidad, solo para `ref`** (Minor 2026-12-09, como Swift y Kotlin): ¿las dos llaves
  apuntan al mismo objeto? `==` siempre compara contenido. `<=>` queda libre (en otros lenguajes ordena).
- **Sin `to` se mira, con `to` se tiene** (Minor 2026-12-09; como `toSorted` de JS y `as_`/`to_` de
  Rust): `s.byte()`, `s.rune()`, `s.grph()` son vistas (sin copiar); `s.toByte()`, `s.toRune()`,
  `s.toGrph()` devuelven copias modificables (`byte[]`, `rune[]`, `text[]`). `.byte()` es una vista
  real (índice inmediato); `.rune()` y `.grph()` son recorridos que decodifican al vuelo.
- **Quitar de un texto, como Rust** (Minor 2026-12-09): `pop` (y `popStart`, `popAt`) quita el
  **carácter completo** y lo devuelve (`rune?`), nunca medio carácter. Tocar bytes a mano que partan un
  carácter (escribir `s[i]`, recortar a la mitad) **se detiene**. Para trabajar con bytes libres:
  `s.toByte()` da un `byte[]`, y de vuelta con `as`. Así el texto siempre es válido.
- **Límite conocido:** para modificar por grafemas se copia con `toGrph()`, se modifica la copia y
  se arma un texto nuevo.
- **Arrays y textos son structs** (Minor 2026-12-09): por debajo, una cabecera binaria
  (`ptr`, `len`, `cap`) con superpoderes (adjuntar texto, etc.). Todo lo suyo es **método**,
  estandarizado en ambos: `xs.len()` y `s.len()`, nunca `.len` sin paréntesis.
- **`isize`, `i128`, `u128`: sí** (Rust los soporta; lo que no se usa no pesa en el binario).

## Errores

- **Como sugarlang:** `error` como valor + `nil` = sin error. Sin `Result` en v0.

```zr
n, err := parse("42")
if err != nil {
  // manejar
}
```

## Opcionales

- **`T?` se queda** en el núcleo.

## Campos

Como TS y sugarlang:

```zr
n: T      // mutable, requerido
n!: T     // no reasignable, requerido
n?: T     // mutable, puede no venir
n!?: T    // no reasignable, puede no venir
```

- `?` = "puede estar vacío", tanto en el campo (`n?: T`) como en el tipo (`T?`).
- `!` = no reasignable.

## Memoria: borrow / exclusive / value

Los sigils van **en la firma**, nunca en la llamada. Quien llama escribe normal.
Precedente: Mojo ("Python de bajo nivel").

| Estado | Firma | Significado | Rust |
|--|--|--|--|
| borrow (joy) | `b: Buffer` | solo lo mira | `b: &Buffer` |
| exclusive | `b: &Buffer` | lo modifica; nadie más lo toca mientras | `b: &mut Buffer` |
| value | `b: *Buffer` | se lo queda; quien llama lo pierde | `b: Buffer` |

Receivers, igual que sugarlang:

```zr
Buffer.peek(): u64            { ... }   // borrow
&Buffer.fill(n: u64)          { ... }   // exclusive
*Buffer.summarize(): Stats    { ... }   // value
```

```zr
buf := Buffer:new()
buf.fill(10)
n := buf.peek()
s := buf.summarize()   // buf se consume aquí
// buf.peek()             // error: buf ya fue consumido
```

- Primitivos (`i32`, …) siempre se copian; los sigils no les afectan.
- Cada sigil tiene un solo significado: `?` opcional, `!` no reasignable, `&` exclusive, `*` value.
- `&` en zerulean **no** es el `&` de Rust (allí es lectura); `*` **no** es puntero ni deref.
- `*` confirmado. Se descartaron `^` (Mojo) y `_` (blank de Go).

### Usar algo después de entregarlo

Si una función pide `*T` y quien llama sigue usando el valor después, **el compilador
clona solo y emite un warning**. Siempre compila (joy). El power user puede convertir
ese warning en error desde `zerulean.comp`.

```zr
s := buf.summarize()
buf.peek()
// warning: buf se clona en la línea 1 porque se usa después (línea 2)
```

## Arquitectura del compilador

```
código zerulean → FRONTEND → IR propia → BACKEND → ejecutable
```

- El **frontend** (lexer, parser, checker, inferencia, genéricos, borrow/exclusive/value)
  nunca habla en el lenguaje destino; produce una **IR propia**.
- El **backend** traduce la IR. Es intercambiable.
- Backend de v0: **Rust** (decidido 2026-12-06). Casi todo lo decidido mapea 1 a 1
  (borrow/`&`/`*`, `Drop`, `Option`, genéricos, `dyn`, bloques con etiqueta), y `rescue`
  sale gratis con `catch_unwind`; en C habría que limpiar la pila a mano.
- La IR propia se mantiene: C u otro backend siguen siendo posibles después.

| Backend | Lo bueno | Lo malo |
|--|--|--|
| Rust | `rustc` optimiza y revisa de nuevo la memoria; acceso a crates | compila lento; errores de Rust si el emit falla |
| C | compila rapidísimo; corre en cualquier lado | no revisa nada; un bug del checker explota en runtime |

- Más adelante, si hace falta: QBE, Cranelift o LLVM, cambiando solo el backend.

## Config del compilador: `zerulean.comp`

- Archivo **YAML** en la raíz del proyecto (Minor 2026-12-07, propuesta 21). Reemplaza "JSON,
  como `tsconfig.json`".
- Primera opción conocida: convertir el warning de clon implícito en error.

## Módulos

- ~~**Reglas de módulos JS:** 1 archivo = 1 módulo, `import` / `export`.~~
- **1 archivo = 1 módulo, `import` sin `export`** (Minor 2026-12-10): la marca de visibilidad es la
  exportación (sin marca = `loc`), como `pub` en Rust. El `export` venía del primer resumen, no de Minor.

## Visibilidad

Cuatro niveles, como sugarlang (`itn`, no `int`, para no chocar con enteros):

| | mismo tipo | mismo archivo | mismo proyecto | otro proyecto (lib) |
|---|---|---|---|---|
| `prv` | sí | no | no | no |
| `loc` | sí | sí | no | no |
| `itn` | sí | sí | sí | no |
| `pub` | sí | sí | sí | sí |

## Extensions

- **Sí.** Métodos externos estilo C# / `extend` de sugarlang.
- **Módulos dedicados:** las extensiones viven en sus propios archivos y se importan con
  `extend`, no con `import`.
- **Choques = error** (extensión vs método real, o dos extensiones con el mismo nombre).
  Se resuelven con alias, como en JS.
- **Sobre interfaces: sí.** `Named.greet()` aplica a todo lo que cumpla `Named`. El cuidado
  queda del lado de quien la escribe.
- **Sobre primitivos: sí** (`i32.clamp(min, max)`).
- **Una extensión puede modificar** (Minor 2026-12-09, reemplaza "solo lee, sin `&` ni `*`"). Usa los mismos receivers que un método: `Tipo.m()` mira,
  `&Tipo.m()` modifica, `*Tipo.m()` se lo queda. La firma decide qué versión necesita.

```zr
// textos.ext.zr (nombre ilustrativo)
i32.clamp(min: i32, max: i32): i32 {
  return this < min ? min : this > max ? max : this
}

// main.zr
extend { clamp } from "./textos.ext"
extend { describe as describeJob } from "./jobs.ext"   // alias si choca
```

- **Se definen sin marca**, como sugarlang: `Tipo.m` en un archivo donde `Tipo` no está
  declarado es una extensión. Como viven en archivos dedicados, ahí todo es extensión.

```zr
// jobs.ext.zr
import { Job } from "./jobs"

Job.shout(): text {       // extensión: Job no está declarado aquí
  return name.toUpper()
}
```

## Genéricos

- **Genéricos completos:** parámetros de tipo, constraints y `Self`, como mínimo al nivel de sugarlang.

```zr
interface Ordered { gt(other: Self): bool }
pub max<T: Ordered>(a: T, b: T): T
```

## Retorno

- **Funciones: con cuerpo `{ }`, `return` siempre; con `=> expr`, la expresión es el valor.**
- **Arrows sin bloque: el valor es el retorno.** Arrows con `{}`: `return`, como funciones.

```zr
add(a: i32, b: i32): i32 {
  return a + b
}

double := (x: i32) => x * 2

f := (x: i32) => {
  t := heavy(x)
  return t + 1
}
```

## Control de flujo: `switch`

- **Azúcar estilo Java.** Lo importante:
  1. varias claves → misma rama (`1, 2, 3 =>`)
  2. con valor (expresión) **o** sin valor (solo efecto)
  3. ramas con bloque `{}` para lógica real
- **`return` es por scope:** cada rama `{}` es su propio scope (como las lambdas de la
  tabla de dispatch), y `return` dentro de ella devuelve el valor **de la rama**.

```zr
// con valor
n := switch x {
  1, 2, 3 => 0
  4 => {
    t := heavy(x)
    return t + 1       // valor de la rama
  }
  else => -1
}

// sin valor
switch x {
  1, 2 => {
    log("small")
    bump()
  }
  else => log("other")
}
```

Inspiración: dispatch por tabla `({ [key: T]: () => R })[t]`.
`switch` sobre uniones y enums es exhaustivo; `else` cubre los casos restantes.
`switch` sobre números o texto no pide `else` (Minor 2026-12-10): como sentencia, si nada coincide no pasa
nada; si da valor, sin coincidencia da nil (`T?`), y si el destino exige `T`, no compila.

## Salir de scopes: `return`, `break` y `#`

> Consolidado en "Bloques: referencia" (2026-12-08); si algo aquí la contradice, manda la referencia.


### Qué scope atrapa qué

| Scope | `return` | `break` |
|--|--|--|
| función (incluye arrows) | sí | no |
| rama de `switch` | sí | — |
| bloque suelto `{ }` / `checked { }` | sí | no |
| `async { }` / `thread { }` | sí | no |
| `switch` | — | sí (`continue` no) |
| `for` | no | sí (también `continue`) |
| `if` | no (sí si alguien espera su valor o tiene `#`) | no |

- **Scopes de return:** funciones, ramas de `switch` y bloques (`{ }`, `checked { }`, `async { }`, `thread { }`).
- **Scopes de break:** `switch` y `for`.
- **`if` usado como sentencia** deja pasar el `return`: sale de la función, así que el guard funciona:

```zr
if err != nil {
  return err      // sale de la función
}
```


### Nombres de scope: `#`

`#` = **nombre de scope**. Se declara y se usa con la misma forma: `keyword#nombre`.

| Escribes | Sale de |
|--|--|
| `return v` | el scope de return más cercano (rama de `switch` o función) |
| `break` | el scope de break más cercano (`switch` o `for`) |
| `return#nombre v` / `break#nombre` | el scope que se llama así |
| `return# v` | la función en la que estoy |
| `defer f()` / `defer#nombre { }` / `defer# { }` | igual, pero programa código para la salida |

```zr
process(x: i32): i32 {
  r := switch x {
    0 => {
      return -1                 // sale de la rama
    }
    -1 => {
      return# -2                // sale de process()
    }
    else => x * 2
  }
  return r
}

for#rows r in rows {
  for c in cols {
    if c == 0 { break#rows }    // sale de los dos for
  }
}

n := switch#pick x {
  1 => {
    for v in items {
      if v == x { return#pick v } // sale del for y de la rama, con valor
    }
    return 0
  }
  else => -1
}
```

- Las funciones **no** se nombran con `#`: `return#` sin nombre las cubre, así un refactor
  de nombre no rompe nada.
- `return#` sale de la **función más cercana**, y una arrow cuenta como función. Ni `return#`
  ni los nombres `#` cruzan el borde de una función.
- Lexer: `keyword#nombre` y `keyword#` son un solo token.
- Lowering: Rust → bloques etiquetados (`break 'rama v`); C → `goto`.

## Loops: solo `for`, como Go

```zr
for v in items { }      // recorrer
for i in 0..10 { }      // rango
for x > 0 { }           // condición (el while de otros lenguajes)
for { }                 // infinito
```

- No hay `while`, `loop` ni `for` estilo C (`for (;;)`); el rango cubre ese caso.
- Rangos como Rust: `0..10` llega a 9 (sin el final), `0..=10` llega a 10.
  `for i in 0..items.len()` nunca se pasa.
- Índice + valor, como Go: `for i, v in items { }`.
- Todas las formas aceptan nombre: `for#rows r in rows { }`.

## Operadores, falsy y `x?`

- **Operadores: lógica de TS.** La regla "un sigil, un significado" aplica a **tipos y
  declaraciones**. En expresiones, `? :` es ternario, `!` negación, `*` multiplicación,
  `&` AND de bits. La posición deja claro qué es.
- **`nil`** (no `null`; decidido 2026-12-07): el valor vacío, linaje Lisp → Pascal → Go.
- **Falsy: solo `nil` (vacío) y `false`.** `0` y `""` son valores normales.
- **`if` acepta `bool` o `T?`.** `if val { }` = "¿tiene valor?". `if count` con `count: i32`
  no compila.

Condiciones con **expresiones completas**, sin atajos para "vacío":

```zr
if val == nil || val < 1 { }       // vacío o menor a 1
if val != nil && val.trim() != "" { }
```

- Descartado: un escape `x?` en comparaciones (`val? != ""`). Quitaba más de lo que daba.

## Variables

Misma forma que los campos: `nombre: Tipo`, `!` = fija. `:=` es `: Tipo =` con el tipo
omitido (como Odin / Jai). Sin `let`, `const` ni `var`.

```zr
x := 1              // mutable, tipo inferido
x: i32 = 1          // mutable, con tipo
x! := 1             // fija, inferida
x!: i32 = 1         // fija, con tipo
x = 2               // asignar (sin `:` no declara)
```

- Mutable por defecto, igual que los campos.

### Sin redeclaraciones ni shadowing

- **No se redeclara** en el mismo scope: `x := 1` y luego `x := 2` es error (como `let` en TS).
- **Un subscope no puede declarar un nombre que ya existe en un scope superior** (como C#).
  Elimina la trampa de Go donde el `err` de adentro tapa al de afuera.
- **También contra nombres del módulo** (imports, funciones top-level). Mejor estricto que
  algo que el lenguaje esconda. Si choca, se renombra el import (`import { len as strLen }`).
- **Excepción: `_nombre` es re-inicializable.** Se puede volver a declarar con `:=` sin queja.
  **No** significa descartable.

```zr
x, _err := f()
if _err != nil { return# _err }
y, _err := g()          // ✅ _err es re-inicializable

z, err := h()
z, err := k()           // ❌ redeclaración: usa `=`, o `_err`

n := 1
if ok {
  n := 2                // ❌ n ya existe en un scope superior
}
```

## Funciones

Sin palabra clave, como sugarlang.

- **Las funciones viven solo en el top level.** Dentro de una función, lo local son arrows
  (`helper := (x: i32) => x * 2`), que por sí solas no tienen nombre.
- **Top level: solo declaraciones, como Go.** Funciones, structs, types, imports,
  constantes. El programa arranca en `main()`. Los ejemplos con llamadas sueltas son
  solo ilustrativos.
- Por eso no hay ambigüedad: `nombre(...)` en el top level es declaración; dentro de una
  función es llamada. No hace falta regla de llaves.
- **Variádicos** (Minor 2026-12-09), como TS:
  `log(level: text, ...parts: text[])`. Solo el último parámetro; adentro es una vista `T[]`;
  quien llama pasa sueltos (`log("info", a, b)`) o esparce un array (`log("info", ...xs)`).
  En Rust se baja a un recorte, sin costo.

```zr
add(a: i32, b: i32): i32 {
  return a + b
}

pub max<T: Ordered>(a: T, b: T): T {
  return a.gt(b) ? a : b
}
```

## Structs

Como sugarlang: valor, sin `class`.

```zr
struct Job {
  id!: i64            // fijo, se exige en el literal
  name: text        // mutable, se exige en el literal
  retries?: i32       // puede no venir; arranca vacío
}

Job.describe(): text { ... }          // borrow
&Job.retry() { ... }                    // exclusive
*Job.finish(): Report { ... }           // value

Job:new({ name: text, retries: i32 = 4 }): Job {
  return Job { id: nextId(), name, retries }
}

main() {
  job := Job:new({ name: "build" })     // retries = 4
  job.retry()
}
```

- **Literal `Tipo { campos }`**: exige los requeridos. `{ name }` = `{ name: name }`, como TS.
- **`Tipo.m`** sobre una instancia; **`Tipo:m`** asociado al tipo, sin `this`. `new` no es
  especial, es un nombre más.
- **Defaults en spaces de parámetros**: `retries: i32 = 4`, misma forma que una variable.
  Se resuelven en la llamada (el space se aplana), sin costo.

## Interfaces

Decide quien escribe la interface:

```zr
interface Named { describe(): text }             // implícita: como Go
explicit interface Sorted { get(i: i32): i32 }     // explícita: hay que declararla
```

- **Implícita:** si un tipo tiene los métodos, la cumple. Solo cuentan los métodos **de su
  definición**: **las extensiones no hacen que un tipo cumpla una interface** (Minor 2026-12-09). Así un tipo
  cumple lo mismo en todos los módulos, importe lo que importe.
- **Visibilidad** (Minor 2026-12-09, como C#): un método solo cuenta para una interface si es **al menos tan visible como la
  interface**. `pub` → solo métodos `pub`; `itn` → `itn` o `pub`; `loc` → `loc`, `itn` o `pub`;
  un método `prv` nunca cumple una interface. La visibilidad de los métodos sigue las mismas
  reglas que todo lo demás.
- **Explícita:** el tipo tiene que declarar que la cumple, aunque ya tenga los métodos.
  Para contratos con significado, no solo de forma. En un tipo propio, en la declaración:

```zr
struct Numbers: Sorted, Named {
  items: i32[]
}
```
- La explícita **solo se declara en la definición del struct**. Un tipo ajeno no puede
  agregarse una interface explícita (el dueño decide); para eso están las implícitas.
- Habrá quien use una, otra, ambas o ninguna.
- Rendimiento: implícita o explícita **no** cambia el costo; lo que cambia es el despacho.

### Despacho: lo decide el compilador

- **Sin sintaxis.** `x: Named` es solo `x: Named`; el programa se comporta igual en
  ambos casos, solo cambia la velocidad.
- El compilador ve el programa completo y elige: **estático** (una copia por tipo,
  llamada directa, inlining) siempre que puede; **dinámico** (vtable) solo donde los
  tipos se mezclan, p. ej. `things: Named[] = [job, user]`.
- `zerulean.comp`: opción para avisar o prohibir el despacho dinámico.
- Futuro: librerías precompiladas o plugins (el compilador ya no ve todo). Más fácil que
  en sugarlang: con IR y backend propios no hay que heredar reglas de nombres de Go
  (`Pub_`, `Struct_Func`).

## `type` en la frontera

`type` solo existe en compilación. Dentro del programa un valor de un `type` siempre es
válido (no hay `any`). Lo que entra de afuera (input, archivos, JSON, red, FFI) **siempre
se valida**: sin casts a ciegas.

```zr
type Kind = "a" | "x"

k, err := s as Kind      // valida; "z" → err
if err != nil { return# err }
```

- `as` es la palabra de TS, pero en zerulean **siempre valida** y devuelve `T?, error?`.
- `type` no tiene métodos (eso es de structs), por eso no es `Kind:from(s)`.
- Escotilla sin validar para power users: no por ahora.
- "Fallar" en zerulean **nunca** es tronar: es recibir un `err` y decidir.
- **Representación:** una unión de literales es un número (`u8`) + constantes, no un enum
  de Rust. Rápido, y un valor raro (FFI, bug) se puede atrapar sin tronar con `else` en el
  `switch`:

```zr
switch k {
  "a" => ...
  "x" => ...          // exhaustivo: si falta un caso, no compila
  else => ...         // cinturón: atrapa un valor corrupto en runtime
}
```

## Limitaciones de la máquina

Dos categorías separadas:

- **Errores de datos** (`as`, input, JSON): siempre son valores (`err`). Es el cinturón.
- **Limitaciones** (overflow, división entera entre 0, índice fuera de rango): no son bugs,
  son límites de la máquina. Por defecto **se detienen con un mensaje claro**, como el
  estándar moderno (Rust, Swift, Zig). `zerulean.comp` decide si se detienen siempre o solo
  en desarrollo.

| Caso | Por defecto | Atajo |
|--|--|--|
| float `/ 0` | `+Inf` / `NaN` (IEEE, como JS) | — |
| overflow entero | se detiene | `checked { }` |
| entero `/ 0` | se detiene | `checked { }` |
| índice fuera de rango | se detiene | `items.get(i)` → `T?` |

### `checked { }`: solo matemática

```zr
total, err := checked {
  for v in items {
    sum = sum + v
  }
  return sum * 2          // overflow o /0 en cualquier línea → err
}
```

- Acepta cualquier cosa adentro (loops, `if`, `switch`).
- **Léxico**, como C#: solo se chequea lo escrito dentro de las llaves, no lo que hay
  dentro de las funciones que se llaman.
- Es un **scope de return** más (junto a funciones y ramas de `switch`); devuelve `T?, error?`.
- Costo: una comparación por operación; en loops se pierde la vectorización (SIMD).

### Bloques y `rescue`: try/catch sin try/catch

```zr
handle(req: Request): Response {
  res := {
    return route(req)               // si algo adentro se detiene…
  } rescue(e) {
    log(e)
    return Response:status(500)     // …este request da 500 y el servidor sigue vivo
  }
  return res
}
```

- **Bloque suelto `{ }`** (como C# / Go): scope propio; al cerrar se libera lo creado
  adentro y terminan los préstamos. Es un **scope de return** (devuelve valor).
  Nombre opcional: `#nombre { }`.
- **`rescue(e)`** se pega a un bloque y atrapa **todas las limitaciones** que ocurran
  adentro, como `recover` de Go.
- Los **errores de datos (`err`) nunca llegan al `rescue`**: son valores, no se lanzan.
- **Fatales no se atrapan** (sin memoria, stack overflow): matan el proceso, como en Go.
- Uso típico: una web API que no se cae por un fallo independiente.
- **`raise`** (como T-SQL): el usuario puede lanzar una limitación a propósito, para
  "esto nunca debería pasar". Los errores de datos siguen siendo `err`.

```zr
main() {
  config, err := loadConfig()
  if config == nil {
    raise "sin config, no puedo arrancar"
  }
}
```

- `raise` acepta un texto o un `error`. `e` en `rescue(e)` es un **`error`, el struct
  nativo** del modelo Go. Así se puede **redisparar** desde un `rescue`:

```zr
res := {
  return route(req)
} rescue(e) {
  if !canHandle(e) {
    raise e             // redispara hacia el rescue de afuera
  }
  return fallback()
}
```
- Con backend Rust es gratis (`catch_unwind`); con C es difícil (`setjmp`/`longjmp`).

## Concurrencia: base

- **Sin colores, como Go.** No hay `async fn` ni `await`: cualquier función puede esperar y
  cualquiera se puede lanzar en paralelo. Nada se contagia (easy to refactor).
- Por debajo: muchas tareas ligeras sobre pocos hilos reales. El compilador decide qué
  funciones esperan y genera el `async` de Rust; el usuario nunca lo ve.
- Tres piezas: **hilos virtuales, hilos reales y futures** (como los virtual threads de Java 21).
  Superficie estilo JS (promises), sin colores.

| Pieza | En zerulean | Qué es |
|--|--|--|
| hilo virtual | `async { }` | tarea ligera; muchas sobre pocos hilos reales |
| hilo real | `thread { }` | hilo propio del sistema operativo (CPU pesado, librerías que bloquean) |
| future | `Async<T>` | lo que devuelven ambos; `.wait()` lo espera |

```zr
user := async getUser(id)                   // Async<User>
heavy := thread crunch(bigData)             // Async<T>
// … otras cosas …
u := user.result()
```

- `async { }` y `thread { }` son **scopes de return** (como funciones).
- `async` **no** colorea funciones como en JS: es solo el lanzador (como `async { }` de
  Kotlin). `.wait()` funciona en cualquier función.
- **Topics y queues: variable declarada aparte** y pasada a las tareas. Más simple que
  inventar sintaxis. API pendiente.

```zr
events := Topic<Event>:new()
async events.post(click)
```

- **Sin sintaxis especial para comunicarse** (nada de `<-`, `select { }`, `for range ch`):
  tipos y métodos normales.

### Queue vs Topic

| | Queue | Topic |
|--|--|--|
| Cada mensaje llega a | **uno** (el que lo toma) | **todos** los suscritos |
| Se lee con | `for j in q` / `q.next()` (tomar) | `t.subscribe(cb)` / `t.view()` (observar) |
| Ejemplo | cocina, pool de workers | WhatsApp, eventos de UI |

Opciones (space con defaults, validado en compilación):

```zr
size: u32 | "unbounded"           // 0 = solo en vivo (mano a mano, como canal sin buffer de Go)
preserve?: "oldest" | "newest"    // al llenarse, qué se guarda; sin preserve = no se pierde nada
consume: "first" | "last"         // orden: cola (FIFO, default) o pila (LIFO)
```

| Opciones | Comportamiento |
|--|--|
| `{ size: 100 }` | al llenarse, el que publica espera; sin pérdida |
| `{ size: 100, preserve: "newest" }` | cola con pérdida: sale el más viejo |
| `{ size: 100, preserve: "oldest" }` | se ignora el nuevo |
| `{ size: 1, preserve: "newest" }` | solo el último (signal) |
| `{ consume: "last" }` | pila |
| `{ preserve: ... }` sin `size` | no compila (unión de formas) |

```zr
jobs := Queue<Job>:new({ size: 100 })
readings := Queue<Reading>:new({ size: 100, preserve: "newest" })
mouse := Topic<Point>:new({ size: 1, preserve: "newest" })
```

- Nada de números mágicos (`-1`, `-2` de Kotlin): `"unbounded"` se lee y `u32` rechaza negativos.
- **`:new()` es el estándar para crear** (structs, Queue, Topic, todo).
- **Default de `size`: `0`** (solo en vivo, mano a mano), como Go y Kotlin. Nunca crece
  solo; para buffer o sin límite hay que pedirlo (`size: 100`, `size: "unbounded"`).
- Una Promise / Task / Future **no es un hilo**: es un recibo de "el resultado llegará".
  Una goroutine parece un hilo al escribirla, pero cuesta como un recibo (~2 KB).

## Uniones de cualquier cosa

Las uniones no se limitan a literales de un dominio: mezclan tipos y literales. `T?` ya era
una (`T | vacío`). **Siguen siendo estáticas**: el compilador conoce todos los casos; solo
varía en runtime cuál es.

```zr
type Kind = "a" | "x"
size: u32 | "unbounded"

switch size {
  "unbounded" => grow()
  n: u32 => reserve(n)      // narrowing: aquí n es u32
}
```

- `switch` exhaustivo: si falta un caso, no compila.
- En Rust: enum con datos (`enum Size { Bounded(u32), Unbounded }`); a veces sin costo
  extra (el compilador usa un valor imposible como etiqueta, como `Option`).
- Sintaxis exacta del narrowing en `switch` (`n: u32 =>`): provisional.

## Detalles de flujo

- **Paréntesis opcionales** en condiciones: `if x > 0 { }` y `if (x > 0) { }` valen igual.
  Las llaves siguen siendo obligatorias.
- ~~**`break` en `switch`: opcional**, y solo en un `switch` **sin** valor (sin `return` en
  las ramas). En un `switch` con valor, cada rama da su valor (`=> expr` o `return` en `{ }`);
  `break` no compila.~~ → reemplazado por "Bloques: referencia" § 6 (2026-12-08, manda la referencia): un `break` en un bloque que da valor es un camino sin valor (nil).

## Combinadores de `Async`: los de JS

```zr
pages := Async:all([a, b, c]).result()           // todas; falla con la primera que falla
results := Async:allSettled([a, b, c]).result()  // todas, con éxito o fallo de cada una
fastest := Async:any([a, b, c]).result()         // la primera que sale bien
first := Async:race([a, b, c]).result()          // la primera que termina, bien o mal
```

- Ninguna dispara nada: las tareas ya corren; solo deciden cómo escuchar.
- Options al final del array, p. ej. `Async:race([a, b, c], { cancelRest: true })`.

## Iterador normalizado

```zr
interface Iterator<T> { next(): T? }        // vacío = se terminó

for x in algo { }                           // funciona con todo lo que cumpla Iterator
```

- Interface implícita: cualquier tipo con `next(): T?` se puede recorrer con `for`.
- Mismo estándar que Rust (`next → Option`), JS y Python.
- `yield` produce los valores de un `Yield<T>`, que cumple `Iterator<T>`.
- **`for` pide el recorrido en silencio** (como JS, Rust, Python): si el valor tiene
  `[iterator]`, el `for` lo llama y recorre un iterador nuevo cada vez. Esa magia existe
  en todos los lenguajes; no hay razón para jugar de especial.

```zr
interface Iterable<T> { [iterator](): Iterator<T> }   // se puede recorrer varias veces
```

## Métodos de protocolo: `.[nombre]`

Como los símbolos de JS (`Symbol.iterator`, `Symbol.dispose`): métodos que usa el lenguaje,
en un espacio de nombres aparte, así nunca chocan con los del usuario.

```zr
Numbers.[iterator](): Iterator<i32> { ... }   // lo usa el for
Numbers.iterator() { ... }                    // ✅ método propio, no choca

File.[dispose]() { close(fd) }                // corre solo al cerrar el scope
```

| Protocolo | Lo usa |
|--|--|
| `[iterator]` | `for x in algo` |
| `[dispose]` | el cierre del scope (`}`), también con unwinding; el `Drop` de Rust |
| `[text]` | interpolación `"{x}"` (antes `[string]`; renombrado con `text`, Minor 2026-12-09) |
| `[==]` | `==` y `!=` |
| `[<]` | `<`, `>`, `<=`, `>=` (derivados: `a > b` = `b < a`, `a <= b` = `!(b < a)`) |
| `[+]` (y demás operadores) | `a + b` |
| `[call]` | `x()`: structs llamables |

```zr
struct Money { amount: i64, currency: text }

Money.[text](): text { return "{amount} {currency}" }
Money.[==](other: Money): bool { return amount == other.amount && currency == other.currency }
Money.[<](other: Money): bool { return amount < other.amount }
Money.[+](other: Money): Money { return Money { amount: amount + other.amount, currency } }

stdo.line("total: {a + b}")       // [+] y luego `[text]`

struct Counter { n: i32 }
Counter.[call](): i32 { return n }
c := Counter { n: 3 }
c()                           // 3
```

- `defer` = algo puntual en un scope; `[dispose]` = del tipo, corre siempre.
- Operadores con su propio símbolo: `[==]`, `[<]`, `[+]`… se lee qué operador activa.
- **Sobrecargables:** `+ - * / %`, unarios `-x` / `!x`, `==` / `<` (y derivados), índice
  `x[i]` (`[[]]`, admite varios: `m[2, 3]`), bits `& | ^ << >>`. `+=` y similares salen
  solos del operador base.
- **No sobrecargables:** `&&` / `||` (cortocircuito), `=`, `.`, `? :`.

```zr
Matrix.[*](other: Matrix): Matrix { ... }
Matrix.[[]](row: i32, col: i32): f64 { ... }    // m[2, 3]
```
- Todo se resuelve en compilación (llamada directa), como los traits de Rust
  (`Add`, `Display`, `PartialEq`, `PartialOrd`, `Fn`).

## Tareas que se detienen: `rescue` y `defer`

El mismo `rescue` de los bloques se pega a `async { }` y `thread { }`. Sin métodos
`.rescue()` / `.catch()`: no hace falta guardar referencia.

```zr
async {
  conn := db.open()
  defer conn.close()            // al salir, pase lo que pase
  procesar(conn)
} rescue(e) {
  log(e)
}
```

- **Huérfanas:** el `rescue` va pegado a la tarea; nada se pierde aunque nadie espere.
- **Con `.result()`:** si hay `rescue`, `.result()` devuelve lo que devuelva el `rescue`.
- **Sin `rescue`:** `.wait()` devuelve cómo terminó (`error?`) y `.result()` lo que devolvió; ver
  "`.wait()` y `.result()`". Lo de la izquierda nunca cambia el comportamiento (Minor
  2026-12-08): se quitó la regla anterior de `u := t.wait()` vs `u, err := t.wait()`.

- **En un par `T?, error?` lo decide la firma**, sin magia: el lenguaje no convierte nada.
  No hay valor cero automático; quien escribe la función siempre devuelve algo explícito.

```zr
parseOrZero(s: text): i32, error? {
  return 0, error("no es número")      // un 0 a propósito, como Go
}

parse(s: text): i32?, error? {
  return nil, error("no es número")   // vacío a propósito
}

n, err := parseOrZero("abc")   // n: i32  → 0 (limitación conocida, visible en la API)
m, err2 := parse("abc")        // m: i32? → vacío
```

### Tareas huérfanas

Un `async { }` / `thread { }` sin `rescue` y sin nadie que lo espere:

- **Al compilar: warning.**

```
warning: función huérfana sin manejo de error (handle.zr:2)
  hint: agrega rescue(e) { }  o guarda el Async y llama .wait()
```

- **En runtime, si se detiene: log y el programa sigue** (por el principio de cinturón de
  seguridad). `zerulean.comp` puede subir el warning a error o hacer que se detenga todo.
- **Guardada pero nunca esperada** (el compilador no siempre lo ve): igual, log al liberarse.
- **`defer { }`** (Go, sugarlang) reemplaza a `finally`. También corre cuando la tarea se
  detiene (el unwinding de Rust ejecuta los `defer`).
- **`defer` es por scope** (como Zig / Swift, no como Go): corre al salir del bloque `{ }`
  donde está. En un `for`, corre en cada vuelta. Varios `defer` corren en orden inverso.

- Con nombre de scope, como `return` / `break`:

| Escribes | Corre al salir de |
|--|--|
| `defer { }` | el scope más cercano |
| `defer#nombre { }` | el scope que se llama así |
| `defer# { }` | la función (como Go) |

```zr
procesar(files: text[]) {
  log := openLog()
  defer# log.close()              // al salir de la función

  for#files f in files {
    h := open(f)
    defer h.close()               // al salir de esta vuelta

    for line in h.lines() {
      t := lockTemp()
      defer#files t.release()     // al salir del for#files completo
    }
  }
}
```

## Enums: tabla de constantes

Rediseño de Minor 2026-12-07. **Reemplaza** "Enums: de un solo tipo" (sin la forma
structural, `Caso{ valor }`): ese recorte venía de cómo se generaba Go en sugarlang; con Rust no
cuesta nada.

```zr
enum Color { Red, Green }            // simple

enum Code {                          // con valor; tipo inferido (i32)
  Ok = 200
  NotFound = 404
}

enum Grade {                         // con campos: cada caso es un space
  points: i32
  A = { points: 4 }
  F = { points: 0 }
}

Grade.passing(): bool => this().points > 0   // métodos: extensiones normales
```

**Cómo se usa, sin choques de nombres:**

| Escribes | Qué es |
|--|--|
| `Grade.A` | un caso (en el tipo con `.` solo hay casos) |
| `Code.Ok()` | su valor: `200` |
| `Grade.A().points` | sus datos: `4` |
| `g.passing()` | métodos |
| `Grade:values()` | todos los casos |
| `for g in Grade { }` | recorre los casos (`[iterator]`) |
| `"{g}"` | la key: `"A"` (`[text]`) |
| `"{g()}"` | el valor, como cualquier expresión |
| `Code:fromKey("Ok")` | valida lo de afuera por key → `Code?, error?` |
| `Code:fromValue(200)` | valida lo de afuera por valor → `Code?, error?` |

- **Dentro de los métodos, la misma regla** (Minor 2026-12-07): `this` es el caso y `this()`
  sus datos (`this().points`). Sin excepción para `this`.
- **Costo cero:** el valor ocupa 1 byte; los datos viven en una tabla fija en el binario.

```rust
enum Grade { A, F }
impl Grade {
  fn points(&self) -> i32 { match self { Grade::A => 4, Grade::F => 0 } }
}
```

- **Enum vs unión:** las uniones cubren las etiquetas (`"up" | "down"`) y los casos con datos
  distintos (`Circle | Rect`); el enum es una tabla de constantes con campos y métodos.
- **Key / value** (Minor 2026-12-07): el par estándar (Map, `Object.entries`, JSON). En lugar de
  `as`, que no dice contra qué compara, dos funciones explícitas: `fromKey` y `fromValue`
  (palabras completas, como `values()`). Referentes: Java `valueOf`, Swift `init(rawValue:)`.

## Runtime nominal + spaces de compilación

| Capa | Qué es | Identidad | Métodos |
|--|--|--|--|
| Runtime | `struct`, `interface`, extensiones, `enum` | nominal | sí |
| Compilación | `type`, spaces `{ ... }` | ninguna: nombres que viajan juntos | no |

Los **spaces** (espacios de nombres; nombre de Minor) son un **espacio de nombres**, no
un objeto. Toman lo mejor de cada mundo: la forma de TS, sin costo en runtime.

```zr
// bien: la función recibe un space
operation({ kind: "*" | "/" | "+" | "-", num1: i32, num2: i32 }) { ... }
operation({ kind: "+", num1: 14, num2: 24 })

// mal: Operation es un struct (runtime), operation pide un space
struct Operation { kind: "*" | "/" | "+" | "-", num1: i32, num2: i32 }
operation(Operation { kind: "+", num1: 14, num2: 24 })
```

- **Se aplanan al compilar:** `operation(Kind::Add, 14, 24)`. Nunca existen en memoria;
  cada nombre es una variable independiente con su propio valor o préstamo.
- **Se pueden devolver y desarmar:**

```zr
minMax(xs: i32[]): { min: i32, max: i32 } { ... }
{ min, max } := minMax(xs)          // en Rust: min, max := min_max(&xs);
```

- El orden no importa (van por nombre). Rust no tiene nada así: lo pone el compilador de zerulean.
- **No se guardan** en campos ni arrays. Si hace falta, se declara `Struct.SubStruct`
  (struct real, tipado, anidado bajo su dueño).
- **Defaults:** `{ name: text, retries: i32 = 4 }`, misma forma que una variable.
- **Dos formas de recibir, ambas válidas** (decide quien escribe la función; quien llama
  escribe igual):

```zr
operation({ kind: Kind, num1: i32, num2: i32 }) {        // campos sueltos
  return switch kind { ... }
}

operation(args: { kind: Kind, num1: i32, num2: i32 }) {  // con nombre
  validate(args)                                          // pasar el space completo
  return switch args.kind { ... }
}
```

- `args` no es un objeto: `args.kind` es un nombre con prefijo, resuelto en compilación.
- La forma con nombre evita choques (sin shadowing, ni contra el módulo) cuando hay
  muchos campos o nombres comunes.
- **Mezclar con parámetros normales, en cualquier posición y varios spaces:**

```zr
send(to: text, body: text, { retries: i32 = 3, timeout: i32 = 30 }) { ... }
send("a@b.c", "hola", { retries: 5 })

something(0, { a: 1 }, "", { b: true })   // Rust: something(0, 1, "", true)
```

- **Space en una variable local:** permitido. El compilador deduce su forma del literal
  y la revisa en cada llamada (cuesta en compilación, no en runtime). Sigue sin poder
  guardarse en campos ni arrays.

```zr
opts := ({ retries: 5, timeout: 10 })
send("a@b.c", "hola", opts)
send("x@y.z", "chao", opts)
```

- **Luz amarilla:** es una comodidad que se usa con cuidado. Es responsabilidad del
  compilador mapear cada variable al argumento correcto, sin adivinar:
  **por posición, y luego revisa por nombre.** Todos los choques son errores de compilación.

```zr
something(n: i32, { a: i32 }, s: text, { b: bool })

opts1 := ({ a: 1 })
opts2 := ({ b: true })
something(0, opts1, "", opts2)     // ✅ posición 2 → { a }, posición 4 → { b }
something(0, opts2, "", opts1)     // ❌ posición 2 espera { a }, llegó { b }
```

- Choques entre campos de un space suelto y otros parámetros: los cubre "sin shadowing".
- **Campos de más** para la función que recibe: **error por defecto**, configurable en
  `zerulean.comp` para ignorarlos (como TS).
- **`type`** le pone nombre a una forma de space para reusarla; solo existe en compilación.
- **Abrir un struct como space (`operation(...op)`)**: viable; Rust presta campos distintos
  a la vez. Solo choca si se pide el mismo campo dos veces de forma incompatible.
- **Mismo valor dos veces con `&`** en un space: no compila (muchos lectores o un escritor).
- **Devolver préstamos, con la regla de elisión de Rust:** si la función recibe **un solo**
  préstamo, puede devolver un préstamo sin escribir nada (cero copias, sin lifetimes a la
  vista). Si hay ambigüedad (dos o más préstamos de entrada), se devuelve un valor, o el
  power user indica de cuál viene (forma pendiente).

```zr
first(xs: Item[]): Item { return xs[0] }   // préstamo de xs, sin copiar
```

## Narrowing de `T?` y `?.`

El compilador sigue el flujo (como TS / Kotlin): después de revisar, `T?` se trata como `T`.

```zr
user := findUser(id)          // User?
if user == nil {
  return# error("no existe")  // vale también break, raise, cualquier salida
}
stdo.line(user.name)              // ✅ aquí user es User

v := findUser(id)
stdo.line(v.name)                 // ❌ no compila: v puede estar vacío
```

- **Solo si el valor no puede cambiar** entre la revisión y el uso (regla de Kotlin):

| Qué es | ¿Narrowing? |
|--|--|
| variable local | sí, hasta que se reasigne |
| variable o campo con `!` | sí, siempre |
| campo mutable de un struct | no (otra función o tarea podría cambiarlo); copiar a una local primero |

- **`user?.name`** (comodidad, como TS): si `user` está vacío, el resultado es vacío
  (`text?`). Solo encadena; no es el escape `x?` en comparaciones que se descartó.

## Macros como Rust

- **Sí, macros que reciben el texto y generan código al compilar** (como `html!` de Yew,
  `sqlx::query!`, `json!`). Permiten mini-lenguajes dentro de zerulean, revisados por el compilador.
- zerulean no es de un ámbito específico (ni web ni otro): por eso no se integra ningún
  mini-lenguaje (como JSX); cada quien trae el suyo con macros.

```zr
view := html! {
  <div class="card">{ title }</div>
}
```

- Sintaxis para definir macros: pendiente. Cuidar errores legibles y soporte de editor
  (lo más difícil de las macros de Rust).

## `Yield<T>`: tercer compañero de Queue y Topic

| | Quién manda | A cuántos | Cuándo corre el productor |
|--|--|--|--|
| Queue | el productor empuja | a uno | cuando quiere |
| Topic | el productor empuja | a todos | cuando quiere |
| **Yield** | **el consumidor pide** | a uno | **solo cuando le piden** (perezoso) |

Dos formas:

```zr
// con nombre: una función que devuelve Yield<T> (como C# con IEnumerable)
naturals(): Yield<i32> {
  for i in 0.. { yield i }
}

// anónimo: inline con :new()
evens := Yield<i32>:new(() => {
  for i in 0.. { yield i * 2 }
})

for n in naturals() {
  if n > 3 { break }          // 0 1 2 3
}
```

- Nombre: `Yield` completa el trío con palabras completas (Queue, Topic, Yield); quien ve
  `yield` adentro ya sabe qué tipo devuelve. Descartados: `Generator` (largo), `Seq` (cortado).
- El tipo de retorno avisa que es perezoso: llamarlo no ejecuta nada hasta el primer `next()`.
- `yield` solo compila dentro de algo que devuelve `Yield<T>`.
- Cumple `Iterator<T>`: funciona con `for` y `.next()` → `T?`.
- Sin colores puede esperar adentro. Caso naoki, parser de SSE:

```zr
events(res: Response): Yield<Event> {
  for line in res.lines() {
    if line.startsWith("data:") { yield parse(line) }
  }
}
```

### Cardinalidad completa de la comunicación

| | Uno | Muchos, el consumidor pide | Muchos, el productor empuja |
|--|--|--|--|
| A un consumidor | `Async<T>` | `Yield<T>` | `Queue<T>` |
| A todos | `Async<T>` esperado por varios | (no aplica: cada uno recorre su `Yield`) | `Topic<T>` |

- No hay tipo `Stream` aparte: el `Stream` de Rust, `async function*` de JS y `Readable` de
  Node son `Yield` (sin colores puede esperar adentro); `Observable` de Rx es `Topic`.
- Hilos: `async { }` (virtual) y `thread { }` (real). Signals: concepto aparte (pendiente).

## Signals

Concepto aparte de Queue / Topic / Yield. Referentes: Angular y experimentos anteriores.
Sin sintaxis nueva: `:new()`, `[call]`, spaces con default, métodos normales.

```zr
count := Signal<i32>:new(0)
count()                          // leer (se vuelve dependencia)      ← [call]
count({ hidden: true })          // leer sin volverse dependencia
count.set(5)
count.update((v) => v + 1)
view := count.readonly()         // punta de solo lectura (el asComputed de un experimento anterior)

double := Computed<i32>:new(() => count() * 2)
Effect:new(() => stdo.line("doble: {double()}"))
```

### Dependencias: lo escrito en el cuerpo, la llamada a función es la frontera

```zr
total := Computed<i32>:new(() => {
  if discount() {                     // ✅ cuenta: está en el cuerpo
    for item in items() { ... }       // ✅ cuenta: bloques anidados (scope expandido)
  }
  return price() + calcTax()          // ✅ price cuenta
})                                    // ❌ lo que calcTax() lea por dentro NO cuenta
```

- Lo que ves es lo que depende: se revisa a ojo.
- **Warning** si una función llamada adentro lee signals (el compilador lo sabe):

```
warning: calcTax() lee el signal rate, pero no es dependencia de total
  hint: lee rate() en el cuerpo y pásalo como parámetro: calcTax(rate())
```

- Las dependencias **se rehacen en cada ejecución**: solo cuentan las de la última vez
  (el bug de un experimento anterior: nunca se limpiaban).
- Ciclos (`a` depende de `b` y `b` de `a`): no compila.

### Reglas

- **Effect dentro de effect: prohibido** (no compila). Tampoco dentro de un `Computed`.
- **`Computed` es puro:** no escribe signals (`set` no compila adentro).
- **El scope es el dueño:** un effect muere con `[dispose]` al cerrar el `}` donde se creó.
  Por eso no hace falta la restricción de Angular (crear solo al inicializar un
  componente): Angular la necesita para saber a quién atarlo; en zerulean ya lo sabe el scope.
- Por defecto no notifica si el valor no cambió (`[==]`); `{ emitOnSameValue: true }` para
  notificar siempre.
- **Un signal vive en la tarea que lo creó.** Entre tareas, `Topic`.

## Interop con Rust: transparente

```zr
import { PgPool } from "rust:sqlx"

pool, err := PgPool:connect(url)
rows, err := sqlx.query("select 1").fetch_all(pool)   // nombres tal cual, snake_case de Rust
```

- **Interoperabilidad transparente:** lo de Rust se escribe **tal cual** (nombres, mayúsculas).
  zerulean no renombra nada.
- `import { … } from "rust:<crate>"`: un crate es un módulo más.
- Traducción en la frontera (automática):

| Rust | zerulean |
|--|--|
| `i32`, `bool`, `f64`, … | igual |
| `Option<T>` | `T?` |
| `Result<T, E>` | `T?, error?`; el error de Rust se envuelve en el `error` nativo |
| `Vec<T>` | `T[]` |
| `&T` / `&mut T` / `T` | sin marca / `&` / `*` |
| `panic!` dentro del crate | limitación: la atrapa `rescue` |

- **Async: el compilador colorea por debajo** (la opción más directa). zerulean detecta qué
  funciones esperan algo (directa o indirectamente) y solo esas se generan como `async fn`;
  las demás quedan normales. Llamar un crate async es un `.await` directo; el Rust generado
  es el que escribiría a mano un programador de Rust. Tu código zerulean sigue sin colores.
- **Runtime intercambiable** (decidido 2026-12-06). Rust no trae runtime async oficial; lo
  pone una librería (tokio, smol, embassy, glommio). zerulean define el runtime como una interface
  (como el `ReactivityAdapter` de un experimento anterior) y usa **tokio por defecto**. Un crate atado a un
  runtime (sqlx y reqwest a tokio) solo funciona con ese runtime.

```zr
rows, err := sqlx.query("select 1").fetch_all(pool)
// Rust: rows := sqlx::query("select 1").fetch_all(&pool).await;
```

- Descartado: corrutinas con pila propia (Go / Java Loom); necesitan un puente en cada
  llamada a un crate async.
- Los crates se distribuyen como código fuente: `cargo` compila zerulean + crates como un solo
  programa.
- Pendiente: traits en firmas (`impl Into<String>`), lifetimes en tipos, implementar traits de Rust para tipos de zerulean (serde),
  macros de crates, y cómo el compilador lee las firmas (probable: rustdoc JSON).

## `[dispose]` que espera: lo decide quien programa

- Si `[dispose]` **no espera**: es un `Drop` normal de Rust.
- Si `[dispose]` **espera** (p. ej. cerrar una conexión): la inferencia lo detecta y aplica
  la regla del scope: el compilador inserta la espera al cerrar el `}`; si el valor escapa
  (lo guardas en una lista, se devuelve, etc.), no compila. Rust no tiene `Drop` async
  estable; esto lo resuelve zerulean.
- Quien programa decide escribiendo su `[dispose]`; el compilador solo hace cumplir la
  consecuencia. Ver `research/colores.md`.

## Tuplas (como Rust)

Decidido por Minor 2026-12-07, por la interop transparente: Rust usa tuplas en todos lados
(`async fn -> (String, String)`, `Vec<(String, i32)>`, `for (k, v) in map`,
`Result<(User, Vec<Post>), Error>`).

- **Tuplas posicionales, valores reales** (como Rust): se guardan en arrays y campos,
  se acceden con `.0`, `.1`, se desarman y se pueden anidar.
- El **retorno múltiple estilo Go es una tupla**: no hay dos conceptos.
- Las tuplas **con nombre** siguen descartadas: para eso están los spaces.

| | Spaces | Tuplas |
|--|--|--|
| Acceso | por nombre | por posición (`.0`, `.1`) |
| Existen | solo en compilación | en runtime (valores) |
| Se guardan en arrays / campos | no | sí |
| Para | parámetros y opciones | interop con Rust y retornos múltiples |

### Paréntesis solo cuando hacen falta (como Go)

```zr
parse(s: text): i32?, error? {     // tipo de retorno: sin paréntesis
  if s == "" {
    return nil, error("vacío")     // return: sin paréntesis
  }
  return 42, nil
}

n, err := parse("42")               // desarmar: sin paréntesis
```

Obligatorios solo si hay ambigüedad:

```zr
p := ("ana", 30)                    // tupla como valor suelto en una expresión
pares: (text, i32)[]              // tupla dentro de otro tipo
(a, b), c := anidada()              // desarmar algo anidado
```

## Bloque vs space: decide la posición

Decidido por Minor 2026-12-07. Un argumento nunca es un scope suelto (para pasar lógica está
la arrow), así que solo se marca el space donde de verdad hay ambigüedad:

| Dónde | `{ … }` es | Ejemplo |
|--|--|--|
| argumento de una llamada | siempre space | `Job:new({ name: "build" })` |
| antes de `:=` (desarmar) | siempre space | `{ min, max } := minMax(xs)` |
| valor suelto (después de `:=`, `return`, `=>`) | bloque | `x := { t := heavy(); return t + 1 }` |
| valor suelto que debe ser space | se envuelve en `( )` | `opts := ({ retries: 5 })`, `() => ({ a: 1 })` |

- Convención de JS (`() => ({ a: 1 })`) **sin su trampa**: en JS olvidar el paréntesis
  devuelve `undefined` en silencio; en zerulean `x := { a: 1 }` es un bloque sin `return` y no compila:

```
error: este bloque no devuelve nada; ¿querías un space? usa ({ a: 1 })
```

- **Warning** para un bloque que solo devuelve una expresión:

```
warning: bloque innecesario; escribe x := heavy()
  x := { return heavy() }
```

## "O valor, o error": narrowing de la pareja

Decidido por Minor 2026-12-07. `as` y `checked { }` devuelven `T?, error?` y
cumplen siempre: **o hay valor, o hay error; nunca los dos ni ninguno**. Con revisar uno,
el compilador sabe el otro (mismo narrowing de `T?`):

```zr
k, err := s as Kind          // k: Kind?
if err != nil { return# err }
use(k)                       // ✅ aquí k es Kind
```

- Funciones propias `T?, error?`: aplica igual **si el compilador puede verificarlo**, es decir,
  si cada `return` pone exactamente uno de los dos (`return v, nil` o `return nil, err`).

## `if` / `elif` / `else` y `continue`

Decidido por Minor 2026-12-07.

```zr
if x > 0 {
  ...
} elif x < 0 {
  ...
} else {
  ...
}

for#rows r in rows {
  for c in cols {
    if c == 0 { continue }          // siguiente vuelta del for de adentro
    if r.skip { continue#rows }     // siguiente fila
  }
}
```

- **`elif`** (como Python, Bash, `#elif` de C), no `else if`. Paréntesis opcionales, llaves
  obligatorias.
- **`continue`** con `#` igual que `break`. Solo en loops (en un `switch` no aplica).

## `.wait()` y `.result()`: cómo terminó vs qué devolvió

Decidido por Minor 2026-12-07. **Reemplaza** las reglas anteriores de `.wait()` con uno o dos
valores (`u := t.wait()`, `u, err := t.wait()`, y "tarea con par entrega el par") y la
propuesta de `.settle()`. Patrón de Go con `errgroup` (`if err := g.Wait(); err != nil`).

```zr
t := async getUser()             // async sobre el bloque de getUser

err := t.wait()                  // espera; error de la TAREA (detenida, cancelada, timeout) o nil
if err != nil { return# err }
u := t.result()                  // User; como err fue nil, el compilador sabe que no falla

t2 := async parse(s)             // devuelve i32?, error?
n, perr := t2.result()           // la tupla tal cual: nunca ambiguo
```

- **`.wait(): error?`**: siempre cómo terminó la tarea. Acepta options: `t.wait({ timeout: 5s })`.
- **`.result(): T`**: siempre exactamente lo que devolvió la tarea. Si no se esperó antes,
  espera; si la tarea falló, se propaga (lo atrapa un `rescue`).
- El error de la tarea y el de la función **nunca se mezclan**.
- **`async f()`** (y `thread f()`): `async` sobre el bloque de la función (ver "`async` y `thread` sobre cualquier bloque").
- Nombre `result`: como Python (`future.result()`) y C# (`t.Result`). Revisable.

## Préstamos y movimientos de campos de un struct

Decidido por Minor 2026-12-07.

```zr
struct User { name: text, address: Address, nick?: text }

peek(a: Address) { ... }       // solo mira
fix(a: &Address) { ... }       // modifica
keep(a: *Address) { ... }      // se lo queda
```

- **Prestar un campo para mirar:** sin problema; el struct sigue completo.
- **Prestar un campo exclusivo:** se bloquea **solo ese campo**; los demás siguen usables
  (Rust presta campos distintos por separado).
- **Quedarse con un campo** (movimiento parcial, como Rust):

| Situación | Qué pasa |
|--|--|
| struct propio, campo normal | queda un hueco; el compilador sigue qué campos faltan; usar el struct completo con un hueco no compila; asignar el campo lo rellena |
| campo opcional (`nick?:`) | se lo lleva y el campo queda en `nil` (como `Option::take`) |
| campo con `!` | el hueco no se podría rellenar: se clona con warning (regla B) |
| struct prestado (dentro de un método) | no se deja un hueco en algo ajeno: se clona con warning (regla B) |

```zr
keep(u.address)                    // hueco en u.address
stdo.line(u.name)                      // ✅
save(u)                            // ❌ falta address
u.address = Address:new({ ... })   // relleno
save(u)                            // ✅

viejo := u.address.replace(Address:new({ ... }))   // power user: sacar y dejar otro en un paso (mem::replace)
```

## Objeto global `zerulean` + preludio

Decidido por Minor 2026-12-07. Conviven:

- **`zerulean`**: objeto global donde vive todo lo del lenguaje (como `globalThis` de JS). El
  nombre completo siempre funciona: `zr.ref(x)`.
- **Preludio** (como Rust): una lista corta y documentada de nombres usables sin `import`
  ni prefijo: `ref(x)`. Lo demás se importa de módulos de la stdlib.
- Nada queda suelto: palabras clave (sintaxis), tipos del lenguaje y funciones viven en
  lugares con nombre.
- **Sin `print` suelto. Entrada y salida con `stdi`, `stdo`, `stde`** (`std` + inicial:
  stdin, stdout, stderr; Minor 2026-12-07). Sin chocar con `in` (palabra clave del `for`):

```zr
name := stdi.line()           // leer una línea
stdo.line("hola {name}")      // stdout con salto
stdo.write("cargando...")     // stdout sin salto
stde.line("falló: {e}")       // stderr
```

- Las palabras clave siguen cortas (`prv`, `loc`, `itn`, `pub`); los objetos de la stdlib
  pueden ser más largos: no tienen que medir lo mismo.

- **Preludio** (Minor 2026-12-07). Regla: **solo lo que la propia sintaxis necesita, más la
  entrada y salida básica**; todo lo demás se importa.

| En el preludio | Por qué |
|--|--|
| `i8`…`i64`, `u8`…`u64`, `f32`, `f64`, `bool`, `text` | tipos base |
| `error` | lo usan `T?, error?`, `raise`, `rescue` |
| `Async` | lo devuelven `async { }` / `thread { }` |
| `Yield` | lo exige `yield` |
| `Iterator`, `Iterable` | los usa `for x in` |
| `ref` | compartir es parte del modelo de memoria |
| `stdi`, `stdo`, `stde` | entrada y salida básica |

```zr
import { Queue, Topic, CancelToken } from "zr:sync"
import { Signal, Computed, Effect } from "zr:reactive"
import { Duration, Instant } from "zr:time"
import { json } from "zr:json"
// y http, fs, process, net, env, log
```

## Profundidad de las copias

Decidido por Minor 2026-12-07 (regla de Rust, sin sorpresas a medias como Go):
**lo que el struct posee se copia completo; lo que es `ref` comparte su llave.**

```zr
struct Team {
  name: text            // se copia
  members: User[]         // se copia completo (cada User también)
  store: ref Store        // NO se copia: la copia apunta al mismo store
}
```

- Esta regla dice **qué tan profunda** es una copia cuando ocurre (clon implícito de la
  regla B, o `clone` explícito).
- **`clone x`** (Minor 2026-12-07): copia completa e independiente (desvinculada). Lo opuesto
  a `ref`. Aunque `x` sea un ref, `clone` copia el **contenido**, no la llave. Escribir
  `clone` apaga el warning de la regla B (ya se pidió). Con options: `clone(x, { … })`.

| | `ref x` | `clone x` |
|--|--|--|
| Resultado | otra llave al mismo objeto | otro objeto independiente |
| Cambiar uno afecta al otro | sí | no |
| Costo | un contador | copiar los datos |

- Primitivos y structs chicos (`i32`, `bool`, `Point { x, y }`): copia gratis, sin aviso.
- Lo que tenga textos, arrays u otros structs grandes: el clon implícito avisa (regla B).
- Contraste: Go copia el struct pero comparte el array de adentro (bug clásico); JS no copia.

## Números: defaults y sufijos

Decidido por Minor 2026-12-07 (lo más estándar: Rust y C).

- Sin anotación ni contexto: entero → **`i32`**, decimal → **`f64`**. Si el contexto
  (anotación, parámetro) dice otro tipo, manda el contexto.
- **Mezclar tamaños** (Minor 2026-12-09):
  - **Agrandar, solo:** si el valor siempre cabe (`i32` → `i64`, `u8` → `usize`), se convierte
    sin escribir nada, como C#. `i32 + i64` da `i64`.
  - **Achicar o cambiar de signo, con `as`**, que valida y devuelve `T?, error?`: `b as i32`,
    `a as usize`. Nunca corta en silencio (`300 as u8` es error, no 44 como en Rust).
  - `i32 + usize` no se mezcla solo: ninguno cabe siempre en el otro.
- Sufijos como Rust y guiones bajos para leer:

```zr
a := 42            // i32
b := 42i64         // i64
c := 255u8         // u8
d := 3.0f32        // f32
e := 1_000_000
```

- Contraste: Zig no da default (`comptime_int`) y obliga a anotar variables mutables.


## Memoria entre tareas: `ref` y `lock`

Decidido por Minor 2026-12-07.

### `ref(x)`: compartir como en JS

```zr
struct Counter { n: i32 }
&Counter.inc() { n = n + 1 }
Counter.get(): i32 { return n }

main() {
  c := Counter { n: 0 }
  shared := ref(c)                  // c pasa a ser compartible

  t := async shared.inc()           // la tarea usa el MISMO counter
  t.wait()

  stdo.line("{shared.get()}")       // 1
}
```

- `ref(x)` convierte un valor con un solo dueño en algo **compartido**: varias tareas
  apuntan al mismo, como un objeto de JS. Acceso directo, sin `.get()` ni `.lock()`.
- Por debajo: `Arc` (llave + contador; se libera al soltar la última llave). Nunca se escribe.

### `lock(x) { }`: secuencias con un solo candado

Como `lock (obj) { }` de C#.

```zr
lock(shared) {
  if shared.get() == 0 { shared.inc() }   // toda la secuencia, sin que otra tarea entre en medio
}
```

- Adentro **nada puede esperar** (como C#, error CS1996).

### Proteger lo compartido: como Rust, claro y decidido por quien programa

Decidido por Minor 2026-12-07.

- Por defecto, escribir algo compartido desde varias tareas **sin candado no compila**
  (como Rust: nada mutable compartido sin `Mutex`). El error dice dónde ponerlo.
- **`lock(x.pieza) { }`** protege **solo esa pieza**; el resto del contexto (p. ej. `config!`)
  sigue libre. Se protege solo lo necesario.
- **`ref(x, { autolock: true })`**: comodidad pedida explícitamente; el compilador protege
  cada pieza que se escribe desde varias tareas. Sin warning (ya se pidió).

```zr
app := ref(state)
async app.cache.add("a")             // ❌ sin candado
lock(app.cache) app.cache.add("a")      // ✅ solo esa pieza

auto := ref(state, { autolock: true })
async auto.cache.add("a")            // ✅ directo
```

```
error: app.cache se escribe desde varias tareas sin candado
  hint: lock(app.cache) { … }   o compártelo con ref(state, { autolock: true })
```

- **Detección de deadlocks en runtime, solo en modo desarrollo** (Minor 2026-12-07): avisa con
  las dos tareas y los dos candados involucrados (como Go: "all goroutines are asleep -
  deadlock!"). En producción no se revisa.

### `ref struct`: tipos que nacen compartidos (sin excepciones)

Decidido por Minor 2026-12-07.

- `Queue`, `Topic`, `Signal`, `CancelToken` **no son excepciones mágicas**: son `ref struct`
  de la stdlib. Cada valor ya es una llave y siguen las mismas reglas que cualquier `ref`
  (otra llave con `ref(x)`, una tarea se lleva su llave).
- Un `ref struct` protege sus campos por dentro (candados o atómicos); el compilador lo exige
  porque por definición es compartido (como el `Sender` de Rust, un `Arc` con sincronización).
- Idea tomada de Swift / C# (`class` vs `struct`), pero cada llave nueva sigue viéndose con `ref`.
- **En v0, `ref struct` solo lo usa la stdlib**: existe en la definición, pero quien programa
  en zerulean todavía no puede declarar los suyos.

```zr
events := Topic<Event>:new()           // ya es una llave
mine := ref(events)                    // otra llave: se ve
async mine.post(click)                 // la tarea se lleva su llave
events.subscribe((e) => …)             // ✅
```

### Signals y el movimiento

- Dentro de su tarea, `Computed` / `Effect` **prestan** los signals (no llaves, no copias);
  válido porque viven en el mismo scope o uno interior.
- Como `Signal` es un `ref struct`, **cruza tareas igual que un `Topic`**: cualquier tarea
  puede leer o hacer `set`. Lo que queda atado a su tarea es **quién reacciona**: un `Effect`
  o `Computed` corre en la tarea que lo creó (el signal le avisa por dentro, como un mensaje).
  Precedente: Leptos 0.7 (Rust) usa signals seguros entre hilos por defecto, basados en `Arc`.


### Tareas se llevan lo que usan; llaves con `ref`

Decidido por Minor 2026-12-07.

- Una tarea (`async` / `thread`) **se lleva** lo que usa (`*`, value): no es un préstamo,
  porque no se sabe cuándo termina. Si el valor se usa después afuera: regla B (clon con
  warning).
- Con un `ref`, la tarea se lleva **la llave**. Para seguir usándolo afuera, se le da su
  propia llave, siempre visible con `ref`:

```zr
shared := ref(c)                 // c sigue siendo llave (la 0, como Swift)
mine := ref(shared)              // llave nueva: siempre lleva ref
async mine.inc()                 // la tarea se lleva mine
shared.get()                     // ✅
```

- **Toda llave nueva lleva un `ref` escrito** (comodidad de Swift, visibilidad de Rust):
  `b := shared` no compila (`error: para otra llave escribe ref(shared)`).
- **`ref(x, { opts })`** como `async({ token }) { }`; la diferencia es que `async` lleva
  bloque. Options candidatas: `{ weak: true }` (llave débil, rompe ciclos; Rust `Weak`).
  Un solo hilo (`Rc`) y candado de lectores (`RwLock`) los puede decidir el compilador.
- Forma corta de tareas: `async process(data)`, `async shared.inc()`.

## Una sola forma para todo bloque

> Consolidado en "Bloques: referencia" (2026-12-08); si algo aquí la contradice, manda la referencia.


Observación de Minor 2026-12-07: todo bloque sigue la misma anatomía.

```
palabra#etiqueta(opciones) { cuerpo } rescue(e) { }
```

```zr
async#job({ token }) { … } rescue(e) { … }
thread#crunch { … }
for#rows r in rows { … }
switch#pick x { … }
lock(shared) { … }
checked { … }
defer#files { … }
#scope { … } rescue(e) { … }       // bloque suelto: sin palabra, solo etiqueta
```

- Cada pieza es opcional salvo el cuerpo.
- **Partes** (Minor 2026-12-08): **block** = **header** (type, tag, args) + **body** + **security**.

```
type#tag(args) { body } rescue(e) { }
└──── header ────┘ └ body ┘ └ security ┘
```

- **Familias de type:** Flujo (`if`, `for`, `switch`), Comportamiento (`async`, `thread`,
  `lock`, `checked`, `defer`), Invocables (funciones, métodos, arrows) y Ámbito (bloque suelto).
  Todos esperan un body (ver "Bloques: referencia").
- **Se llama "bloque"** (Minor 2026-12-07). Equivale a las *special forms* de Lisp: un
  puñado fijo con la misma forma que todo lo demás; las macros pueden crear bloques nuevos
  con la misma anatomía.
- **`rescue` en `for`:** sí (si una vuelta se detiene).
- **`if`** no atrapa `return` (el guard sigue saliendo de la función). **Con `#tag` se
  vuelve un destino**: `return#tag` lo corta (como los bloques
  etiquetados de Rust `'calc: { break 'calc v }`). Si se usa como valor, todas las salidas
  dan el mismo tipo.

```zr
if#deep user != nil {
  if !user.active { return#deep }        // corta todo el if, sin anidar más
  if user.banned { return#deep }
  process(user)
}
```

- **Regla general (Minor 2026-12-07): todo `{ }` es un bloque, y todo bloque acepta
  `rescue`.** `rescue` se aplica a un scope; la consistencia pesa más que lo estético.
  Vale en: funciones, ramas de `if` / `elif` / `else`, `switch`, `for`, `async`, `thread`,
  `checked`, bloques sueltos.

```zr
pub load(id: i64): User {        // función: también es un scope
  return fetch(id)
} rescue(e) {
  return User:guest()
}
```

- **El ternario `c ? a : b` convive**: es la versión ligera del `if` compacto.
- **`if` como valor** (ternario de varias ramas): ramas con `=>` para una sola expresión,
  o con bloque; cada bloque puede llevar su propio `rescue`.

```zr
label := if n > 0 => "positivo" elif n < 0 => "negativo" else => "cero"

asd := if a {
  return risky()
} rescue(e) {
  return nil
} elif b => other()
else => nil
```


## Strings, arrays y vistas

Decidido por Minor 2026-12-07 (facilita la traducción a Rust).

- **Dueño** tiene los datos; **vista** mira una parte sin copiar (puntero + largo).
- Un parámetro sin marca ya es un préstamo, o sea una **vista**:

```zr
count(s: text): i32 { … }       // vista      → Rust: fn count(s: &str)
keep(s: *text) { … }            // dueño      → Rust: fn keep(s: String)
sum(xs: i32[]): i32 { … }         // vista      → Rust: fn sum(xs: &[i32])
```

- **Recortar da una vista:**

```zr
line := "GET /users HTTP/1.1"
method := line[0..3]              // "GET", sin copiar
first3 := items[0..3]             // primeros 3, sin copiar
```

- **Regla: las vistas viven en variables locales, parámetros y retornos; los campos de un
  struct siempre son dueños.** Guardar una vista en un campo la copia (regla B, con warning).
  Así nunca aparecen lifetimes en structs (`struct R<'a> { path: &'a str }`); quien los
  necesite, escribe esa parte en Rust (interop).
- Un literal (`"hola"`) es una vista que vive todo el programa: no cuesta. Al guardarlo en un
  campo se vuelve dueño **sin warning** (es lo esperado).
- Comparación: Rust `String`/`&str`, `Vec`/`&[T]`; Go comparte subcadenas y slices; Swift
  `Substring`; C# `Span<T>`.

## `x := y`: mueve, como Rust

Decidido por Minor 2026-12-07. Asignar un valor que no es primitivo a otra variable lo
**mueve**, igual que `let x = y;` en Rust: `x` queda como dueño y `y` ya no lo tiene. Los
primitivos se copian (como ya estaba decidido).

```zr
a := Job:new({ name: "build" })
b := a              // mueve: b es el dueño ahora
n := 1
m := n              // primitivo: copia; n sigue usable
```

```rust
let a = Job::new("build");
let b = a;          // move
let n = 1;
let m = n;          // Copy
```

**Usar lo que ya se movió: no compila, como Rust** (Minor 2026-12-07). Para una copia,
`clone` explícito.

```zr
a := Job:new({ name: "build" })
b := a
a.run()             // error: a se movió a b (línea 2)

c := clone a        // así sí: copia desvinculada
```

- Solo cubre la asignación. La regla B (pasar con `*` a una función y seguir usando el valor:
  clon con warning) no se tocó.

## `return` en un `if` o `switch`: decide si alguien espera el valor

> Consolidado en "Bloques: referencia" (2026-12-08); si algo aquí la contradice, manda la referencia.


Decidido por Minor 2026-12-07. **Reemplaza** "`if` no atrapa `return`" y "Para un valor
condicional: ternario… Si hace falta lógica, `switch`".

- **Si algo espera el valor** (`x := if …`, `x := switch …`, `return if …`), `return` da el
  valor de la rama.
- **Si nada espera el valor**, es un `if` / `switch` normal: `return` sale de la función, o del
  scope que diga `return#nombre`. Así el guard funciona igual dentro de una rama de un `switch`
  usado como sentencia.

```zr
label := if n > 0 {
  return "positivo"          // alguien espera: valor de la rama
} else => "otro"

switch job.kind {
  "build" => {
    if err != nil { return err }   // nadie espera el switch: sale de la función
    run(job)
  }
  else => skip(job)
}
```

## `error?`: el error lleva `?`

Decidido por Minor 2026-12-07. Un error que puede ser `nil` se escribe `error?`, como
cualquier otro valor que puede estar vacío. Corrige la firma de tuplas:

```zr
parse(s: text): i32?, error? {
  if s == "" { return nil, error("vacío") }
  return 42, nil
}
```

- Coincide con `.wait(): error?`.


## Lo no decidido: como el referente

Decidido por Minor 2026-12-07.

- Lo que este archivo no cubre se comporta **como Rust** (semántica) o **como TS/Go**
  (sintaxis). No se pregunta: se elige y se anota en [`defaults.md`](./defaults.md).
- Minor lee esa lista y veta lo que no le guste. Lo vetado pasa a pregunta.
- Solo se pregunta lo que es de gusto o identidad de zerulean.

## Compilador: en Go

Decidido 2026-12-07 (Minor).

- El compilador (`zer`) se escribe en **Go**: ya está instalado, Minor lo conoce (naoki es Go),
  compila al instante y facilita pivotear.
- El Rust que emite se compila con `cargo` / `rustc` (hace falta instalar Rust).
- Primer milestone: un **slice mínimo** (funciones, variables, `if`, `for`, `stdo.line`)
  que llega hasta un ejecutable. Después, crecer hacia una cola de trabajos (`preview/`).


## Structs anónimos en campos: sub-structs

Decidido por Minor 2026-12-08. Si un campo de un struct tiene como tipo un struct sin nombre,
ese struct se crea solo como sub-struct y se nombra por la ruta: **padre + nombre del campo**.
No se declara aparte.

```zr
struct Usuario {
  nombre: text
  direccion: {
    calle: text
    numero: i32
  }
}

u.direccion.calle                    // acceso normal
guardar(d: Usuario.direccion) { … }  // el tipo existe sin definirlo
```

- En un campo, `{ … }` no puede ser space (los spaces no se guardan en campos): la posición
  decide, igual que en "Bloque vs space".
- Reemplaza la forma inventada `struct Job.Limits { … }` del preview.

## `switch` sobre un enum: el caso sin el nombre del enum

Decidido por Minor 2026-12-08, como Java: en las ramas basta el nombre del caso.

```zr
switch p {
  High => stdo.line("urgente")
  Low, Normal => stdo.line("normal")
}
```

- `Priority.High =>` también vale.


## `async` y `thread` sobre cualquier bloque

Decidido por Minor 2026-12-08 (y dicho antes varias veces). `async` y `thread` trabajan sobre un
**bloque**, y todo bloque sigue `palabra#tag(opciones) { } rescue { }`. Una función es un bloque
con nombre, igual que `if`, `switch` o `for`. Por eso se lanzan directo:

```zr
t := async getUser(id)              // el bloque de getUser es la tarea
async process(data)
n := async switch kind {            // Async<i32>
  "llm" => 2
  else => 1
}
async for j in jobs { run(j) }
async if ready { flush() }
t2 := thread crunch(bigData)
async { a(); b() }                  // bloque escrito ahí: solo cuando hay varias cosas
```

- `async f()` **no es una forma corta**: es la forma directa. `async { f() }` crea un bloque
  extra que solo llama a otro bloque (y tira su valor); `async { return f() }` es boilerplate,
  como `x > 0 ? true : false`. El compilador lo señala y propone `async f()` (cuando haya
  warnings; mientras tanto, sugerencia).
- Lo mismo para `thread`, `defer` (`defer conn.close()`, como Go), `lock(x) x.add(v)` y toda palabra que recibe
  un bloque. Las posibilidades salen de las reglas, no de casos especiales:
  como en `Concurrency:async({ops}, () => {})`, la palabra recibe opciones y un bloque.


## Headers encadenados

Decidido por Minor 2026-12-08. Varios headers seguidos con un solo body son bloques anidados;
**el de la izquierda es el de afuera**.

```zr
thread for() checked lock(x) { … }
// =
thread { for { checked { lock(x) { … } } } }
```

- **Quién corta el `return`:** el scope de return más cercano.

| | type | `return` adentro |
|--|--|--|
| Flujo | `if`, `for`, `switch` | lo deja pasar (salvo usado como valor o con `#`) |
| Comportamiento | `async`, `thread` | lo corta: termina la tarea |
| Comportamiento | `checked` | lo corta |
| Comportamiento | `lock` | lo deja pasar |
| Comportamiento | `defer` | lo corta: termina el defer (Minor 2026-12-10) |
| Invocables | funciones, métodos, arrows | lo cortan |
| Ámbito | `{ }` suelto | lo corta |

- El orden importa, y todas las combinaciones son válidas:

```zr
defer async close()   // al salir del scope, lanza close() en una tarea
async defer close()   // tarea que difiere close() a su propio final
```


## Valor de un bloque: `T` o `T?` por inferencia

Decidido por Minor 2026-12-08. Cuando alguien espera el valor de un bloque, su tipo sale de
los caminos: **si todos terminan con `return`, es `T`; si alguno puede terminar sin valor, es `T?`**
(nil por ese camino). Vale para todo bloque: `if` sin `else`, `for`, `switch` sin cubrir, etc.

```zr
label := if n > 0 => "positivo"            // text?: sin else puede no haber valor
first := for v in xs {                     // i32?: el primer return gana; si no hay, nil
  if v > 10 { return v }
}
```

- Un `break` en un bloque que da valor es un camino sin valor (nil).
- **Bloques tipables** (Minor 2026-12-08), como cualquier función: el header lleva el tipo,
  `type#tag(args): T { body } rescue(e) { }`. El tipo escrito manda sobre la inferencia.

```zr
x := if(ok): text { … }      // todos los caminos deben devolver; si no, no compila
x: text = if(ok) { … }       // lo mismo, con el tipo en la variable
y := if(ok): text? { … }     // nil aceptado a propósito
t := async(): i32 { … }        // Async<i32>: el tipo es del body, la envoltura va afuera
n := checked: i32 { … }        // i32?, error?
```

- En headers encadenados: ver "Bloques: referencia" § 6.

### Directo vs pasamanos

Decidido por Minor 2026-12-08. `=>` señala un `return` hacia el bloque padre. Un valor sin
`return` de por medio burbujea directo al siguiente que lo escucha.

```zr
x = w y z => 0      // directo: la cadena es un solo bloque; el 0 va derecho al que escucha
x = w => y => z => 0  // pasamanos: z lo devuelve a y, y a w, w al que escucha
```

- **Directo** (headers encadenados, un solo `=>`): el `return` atraviesa los bloques de flujo
  hasta el primero que escucha (una variable, un `??`, un argumento…).
- **Pasamanos** (`=>` en cada nivel): cada nivel es su propio scope de return y recibe lo que
  devuelve el de adentro, **nil incluido**.

```zr
// directo: el true llega al ?? y de ahí a exists
exists := (for (r in rows) for (c in r) if (c == x) => true) ?? false

// pasamanos: el for de afuera recibe lo de la primera fila; sin coincidencia es nil
// y lo devuelve ahí mismo: no revisa las demás filas
exists := (for (r in rows) => for (c in r) => if (c == x) => true) ?? false
```
- Los headers encadenados dan el valor al bloque de afuera: el `return` de adentro atraviesa los
  bloques de flujo hasta el que se usa como valor.


## Bloques: referencia

Consolidado 2026-12-08 a partir de las decisiones de Minor ("Una sola forma para todo bloque",
"Salir de scopes", "`return` en un `if` o `switch`", "`async` y `thread` sobre cualquier
bloque", "Headers encadenados", "Valor de un bloque", "Directo vs pasamanos"). **Si algo en esas
secciones contradice esta, manda esta.** Es también la base para definir macros.

### 1. Anatomía

```
type#tag(args): T { body } rescue(e) { }
└────── header ──────┘ └ body ┘ └ security ┘
```

- **block** = **header** (type, tag, args, tipo) + **body** + **security**. Solo el body es obligatorio.
- `type`: la palabra (`if`, `for`, `async`…) o el nombre de una función. En una función, `args`
  son sus parámetros.
- En los bloques de flujo los paréntesis de `args` son opcionales: `if ready`, `for x in xs`,
  `switch kind`.

### 2. Tres formas de body

| Forma | Qué es | Ejemplo |
|--|--|--|
| `{ … }` | cuerpo escrito ahí | `async { a(); b() }` |
| `=> expr` | `return expr` hacia el bloque padre | `x := if c => 1 else => 2` |
| otro bloque | composición: el body es ese bloque | `async getUser(id)`, `defer close()` |

- Una llamada a función es un bloque (el de la función): `async f()` no es una forma corta, es la
  forma directa. `async { f() }` / `async { return f() }` son boilerplate → warning
  "bloque innecesario".
- `=> expr` es el body del bloque, no un bloque aparte: su security es la del bloque (§ 8).
- **Los bloques de comportamiento no llevan `=>`** (Minor 2026-12-08): `async`, `thread`, `defer`, `lock`, `checked` van con `{ … }` o con
  composición. `async => f()` es error: "async no lleva =>: escribe async f(…) o async { … }".

### 3. Familias

| Familia | type | Body de una línea | `return` adentro |
|--|--|--|--|
| Flujo | `if`/`elif`/`else`, `for`, `switch` | `=> expr` | lo deja pasar (salvo valor o `#`) |
| Comportamiento | `async`, `thread`, `defer`, `lock`, `checked` | composición | ver tabla 4 |
| Invocables | funciones, métodos, arrows | `=> expr` | lo corta |
| Ámbito | `{ }`, `#tag { }` | — | lo corta |

### 4. Quién corta qué

| | `return` | `break` | `continue` |
|--|--|--|--|
| funciones, arrows | corta | — | — |
| `async`, `thread` | corta (termina la tarea) | — | — |
| `checked`, `{ }` suelto | corta | — | — |
| `for` | deja pasar | corta | corta |
| `switch` | deja pasar | corta | — |
| `if` | deja pasar | — | — |
| `lock` | deja pasar | — | — |
| `defer` | corta: termina el defer; `return valor` no compila (Minor 2026-12-10) | — | — |

- Un bloque de flujo **cuyo valor alguien espera** (o con `#tag`) se vuelve destino: el `return`
  de adentro da su valor.
- `return#tag v` / `break#tag` salen del bloque con ese tag; `return# v` sale de la función.
  Ni `return#` ni los tags cruzan el borde de una función o arrow.

### 5. Headers encadenados

```zr
thread for() checked lock(x) { … }
// = thread { for { checked { lock(x) { … } } } }
```

- La izquierda es la de afuera. El orden importa y toda combinación es válida
  (`defer async close()` ≠ `async defer close()`).

### 6. Valor

- **El que escucha** es el primero que espera el valor: una variable, un `??`, un argumento,
  un `return`.
- **Inferencia:** si todos los caminos devuelven, `T`; si alguno puede terminar sin valor
  (`if` sin `else`, `for` que termina, `break`), `T?`.
- **Tipado:** `type#tag(args): T { }`, o el tipo en la variable. El tipo escrito manda: con `: T`
  todos los caminos deben devolver.
- **En una cadena** (Minor 2026-12-08): el tipo va en cualquier header que genere el valor, o,
  más elegante, en el que escucha:

```zr
exists: bool? = for (r in rows) for (c in r) if (c == x) => true
```
- **Transporte:**
  - **directo** (cadena con un solo `=>`): el `return` atraviesa los bloques de flujo hasta el
    que escucha: `exists := (for (r in rows) for (c in r) if (c == x) => true) ?? false`.
  - **pasamanos** (`=>` en cada nivel): cada nivel devuelve a su padre, nil incluido.

### 7. Encapsulación

| Bloque | Sale |
|--|--|
| flujo, invocables, `{ }`, `lock` | `T` o `T?` tal cual |
| `async`, `thread` | `Async<T>` (se cobra después: `.wait()` / `.result()`) |
| `checked` | `T?, error?` |

- `checked` es léxico sobre su body: `checked dobla(100)` revisa el bloque de `dobla`;
  `checked { return dobla(100) }` solo lo escrito en sus llaves (no ve adentro de `dobla`).

### 8. Security

- Todo bloque acepta `rescue(e) { }`; atrapa limitaciones y `raise` de su body (dinámico).
- **El `rescue` pertenece al último bloque** (el más cercano; Minor 2026-12-08) y cubre su body
  completo, sea `{ … }` o `=> expr`: un `=>` también puede fallar. En una cadena, es del de más
  adentro.
- La security también es un bloque: `rescue(e) { … }` o, de una línea, `rescue => valor`.

```zr
n := if (c == x) => x / y rescue => 0     // el rescue es del if; y == 0: da 0
```

- En bloques puros (sin envoltura), el body y el `rescue` pueden dar una pareja valor/error
  (tuplas sin paréntesis). Con `else`, cada camino da exactamente uno de los dos y aplica el
  narrowing de "o valor, o error"; sin `else`, ese camino da nil en los dos.

```zr
n, e := if (c == x) => x / y, nil
        else => nil, error("no coincide")
        rescue => nil, error("división entre 0")
```
- Los errores de datos (`err`) nunca llegan al `rescue`: son valores.

### 9. Para macros

Una macro que crea una palabra nueva declara lo mismo que tienen las palabras del lenguaje:
familia (flujo o comportamiento), qué corta (`return`, `break`, `continue`), qué hace con la
salida (transparente o qué envoltura) y la forma de sus `args`. Sintaxis: pendiente.



## Sin reflexión en runtime

Decidido por Minor 2026-12-08: como Rust, zerulean no tiene reflexión en runtime (listar campos de un
tipo desconocido). Lo que otros lenguajes resuelven con reflexión (clonar, imprimir, comparar,
serializar) lo genera el compilador al compilar, porque conoce todos los tipos (como `derive` de Rust).

---

# Propuestas de la IA (PENDIENTES de aprobación de Minor)

Minor pidió el 2026-12-06 que la IA propusiera estos puntos para cerrar rápido. **No son
decisiones hasta que Minor los apruebe.** Siguen los principios de `goals.md` y lo ya decidido.

## Colores (ver `research/colores.md`)

- **Closure que espera hacia un callback síncrono de un crate** (APROBADA por Minor
  2026-12-07): **igual que Rust**, no compila (en Rust: `error[E0728]: await is only allowed
  inside async functions`). El mensaje sugiere la forma de Rust: esperar primero, después
  ordenar / mapear. Sin escotilla `blocking`. Los adaptadores propios de zerulean (`map`, `filter`,
  `for_each` sobre colecciones de zerulean) se reescriben a loops y nunca dan este error.

```zr
users.sort_by((a, b) => score(a).cmp(score(b)))    // ❌ score espera; sort_by de Rust no puede pausarse

scored := users.map((u) => (score(u), u))  // ✅ primero espera
scored.sort_by((a, b) => a.0.cmp(b.0))     //    después ordena
```
- **Tareas y valores locales:** `async { }` es movible entre hilos por defecto. Si la tarea
  captura valores locales a su tarea (signals, `Rc`, etc.), el compilador la corre como tarea
  local automáticamente. Sin sintaxis. Si algo obliga a moverla, error con el valor exacto.
- **El color en la API pública** (APROBADA por Minor 2026-12-07): como un bundler que expone
  CommonJS y ES modules, **el dominio es el mismo, cambia el consumo**. El compilador hace el
  mapeo: dentro del paquete se llama directo; desde otro paquete, lo que espera se consume
  como `Async<T>`. Sin misterios a través de librerías. Comando `zerulean why-waits <función>`.

```zr
// paquete users
pub fetchUser(id: i64): User { ... }     // espera adentro (base de datos)

// otro paquete
u := fetchUser(5).result()                 // se consume como Async<User>
```
- **Overflow rescatable siempre** (APROBADA por Minor 2026-12-07): el chequeo de overflow
  queda activo también en builds optimizados. `zerulean.comp` puede apagarlo por rendimiento.

## Cancelación y timeouts

- **Tiempo como struct nativo** (APROBADA por Minor 2026-12-07): `Duration` e `Instant`.
  Literales (`5s`, `100ms`): **horizonte**, después de terminar el lenguaje (pueden chocar en
  el lexer). Rust no los tiene; C++ sí.

- **Qué es una tarea** (APROBADA por Minor 2026-12-07): el cuerpo de un `async { }` o `thread { }`
  que corre por su cuenta. Es la unidad de `cancel`, `rescue`, `defer` y de pertenencia de
  signals; se maneja con su `Async<T>`. Las que lanza adentro son sus hijas; `main` es la raíz.
  Estados: corriendo, terminada, detenida (limitación), cancelada.
- Al cancelar, la tarea se detiene en su siguiente punto de espera (nunca a mitad de una
  operación); corren sus `defer` y `[dispose]`.
- **Timeout como option** (APROBADA por Minor 2026-12-07): `err := t.wait({ timeout: 5s })`
  (vencido = error de la tarea; `.wait()` devuelve `error?`).
- `Async<T>` lleva cualquier `T` (spaces, pares). **Sin fusionar errores** y **sin tuplas
  anidadas** (Go no las tiene). Criterio de Minor: lo más transparente con Rust (APROBADA
  2026-12-07). Si la tarea devuelve un par `T?, error?`,
  `.result()` entrega ese par y **el fallo de la tarea se propaga** (lo atrapa un `rescue`),
  como el Rust real: `handle.await.unwrap()` + `?`. Si devuelve un `T` solo, `.result()` entrega `T`.

```zr
t := async parse(s)                 // i32?, error?
n, err := t.result()                  // err: el de parse; si la tarea se detiene, se propaga
```

- **Cancelación con tokens** (APROBADA por Minor 2026-12-07, como C#): el token da el control;
  quien no lo recibe no se cancela. La cascada la decide quien pasa el token.

```zr
token := CancelToken:new()
t := async({ token }) {
  hija := async({ token }) { ... }  // comparte el token → se cancela junto
}
token.cancel()
```

- **El token cancela lo suyo con `[dispose]`** al cerrar su scope (APROBADA por Minor 2026-12-07).
- **Tokens encadenados** con `CancelToken:new({ parent: token })`, como los linked tokens de
  C#: si se cancela el padre, se cancela el hijo; no al revés (APROBADA por Minor 2026-12-07).

```zr
{
  token := CancelToken:new()
  async({ token }) poll()
}                                    // el token muere aquí → la tarea se cancela
```
- `Async:sleep(5s)` y tickers: `Topic<Instant>:every(1s)`.

## Interop con Rust (detalles)

10–12 **decididas con asistencia de IA (2026-12-07)**, con investigación
(`research/interop-rust.md`). Revisables.

- **10. Cómo conoce zerulean las firmas de los crates** (pipeline v0):
  1. Toolchain de Rust **fijado** por el proyecto (`rust-toolchain.toml`); el JSON de rustdoc
     es inestable, así que zerulean soporta una versión de formato por release (como
     cargo-semver-checks).
  2. Por cada `import … from "rust:X"`: `cargo rustdoc` con salida JSON y las features del
     proyecto; se cachea por (crate, versión, features, toolchain).
  3. Se traduce a un **módulo externo de zerulean** (funciones, métodos, `is_async`, bounds,
     lifetimes). Lo que no se pueda representar queda **opaco** (como los *platform types*
     `T!` de Kotlin): se puede usar, sin garantías del lado de zerulean.
  4. Siempre se compila con `cargo check --message-format=json` y los errores de rustc se
     traducen a líneas de zerulean (source map). **rustc es el verificador final de la frontera.**
  5. Respaldo: archivos de declaración a mano (estilo `.d.ts`) para crates problemáticos.
  6. Pospuesto: rust-analyzer como librería (futuro LSP), `rustc_public`, trait solving completo.
- **11. Parámetros como `impl Into<String>`:** zerulean no convierte nada (emite Rust y rustc
  monomorfiza). El checker clasifica una tabla chica de traits de conversión (`Into`/`From`,
  `AsRef`, `Borrow`, `Display`, `IntoIterator`, `Fn*`) usando los `impl From` del propio
  rustdoc; cualquier otro bound (`T: Serialize`) se deja como obligación que revisa rustc.
- **12. Lifetimes de los crates:** nunca se escriben en zerulean. Se leen del JSON y se aplican las
  reglas de elisión de Rust; se representan como "el retorno depende de los parámetros {p}"
  ('static = sin dependencia) y se revisan con las reglas de préstamo de zerulean.
- **13.** Implementar traits de Rust para tipos de zerulean (serde): con macros tipo derive
  (APROBADA por Minor 2026-12-07).
- **14.** Macros de crates: se llaman tal cual (`sqlx.query!(...)`); macros = `nombre!` + bloque,
  como Rust (APROBADA por Minor 2026-12-07). Nota de la investigación: el resultado de una macro
  de crate es **opaco** para zerulean y lo verifica rustc.

## Paquetes y build

- **`zerulean.comp` declara dependencias** (paquetes de zerulean y crates de Rust); por debajo genera lo
  que cargo necesita. Un monorepo = un workspace (un `zerulean.comp` raíz que lista los paquetes).
  (APROBADA por Minor 2026-12-07.)

```yaml
name: jobqueue
deps:
  rust:sqlx: "0.9"
  rust:reqwest: "0.12"
  users: ../users
runtime:
  use: tokio
```

- Formato: YAML (propuesta 21, APROBADA por Minor 2026-12-07).

## Librería estándar v0

- **Pendiente, módulo por módulo** (Minor 2026-12-07). Candidatos: `zr:http` (servidor y
  cliente, streaming / SSE), `zr:json`, `zr:time`, `zr:fs`, `zr:process`, `zr:net`,
  `zr:env`, `zr:log`. Ya decididos: `zr:sync`, `zr:reactive`.
- `sleep` / `every` (tickers): **fuera de v0**.

## Embeber archivos

**FUERA DE v0** (Minor 2026-12-07: no frena v0). Cuando vuelva: lo estándar, como Go
(siempre en el binario, misma interface que el disco). Propuesta original: macro `embed!("ruta")`.

## Enums (detalles)

- 18 y 20: resueltas por "Enums: tabla de constantes" (arriba).
- **APROBADA por Minor 2026-12-07:** `switch` sobre un enum es exhaustivo, igual que en las
  uniones: si falta un caso, no compila. `else` también vale, como en las uniones (cubre lo
  que falte y es el cinturón ante un valor corrupto).

```zr
enum Simple { A, B, C }

switch s {
  Simple.A => ...
  Simple.B => ...     // error: el switch no cubre Simple.C
}

switch s {
  Simple.A => ...
  else => ...         // ✅
}
```

## Otros

- **Config:** se llama `zerulean.comp` (nombre de Minor), contenido YAML (APROBADA, 21).
- **Opciones de `zerulean.comp` acumuladas:** clon implícito (warning/error), despacho dinámico
  (avisar/prohibir), campos de más en spaces (error/ignorar), tareas huérfanas
  (warning/error/detener), overflow (chequeo on/off), limitaciones (detener siempre / solo en
  desarrollo).
- **Devolver préstamos ambiguos:** en v0 no hay sintaxis; el compilador pide devolver un
  valor. Se diseña si aparece un caso real.
- **Comodín en uniones (`| else "other"`):** fuera de v0; `as` con `err` ya cubre el caso.
- **Sintaxis para definir macros:** después de v0. En v0 se usan las macros de crates.
- **Nombre:** **space** (espacio de nombres). Minor siempre los llamó así; "grupo" fue un nombre que se coló (corregido 2026-12-08).
