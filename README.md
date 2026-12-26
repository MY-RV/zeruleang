# zerulean

Un lenguaje de propósito general que reúne ideas útiles de varios, sin buscar sustituir a ninguno.

| Carpeta | Qué hay |
| --- | --- |
| [language/](language/) | [Definición de v0](language/v0.md), decisiones, discusiones y bocetos. |
| [compiler/](compiler/) | El compilador `zer`, su servidor de lenguaje, las pruebas de cada etapa y los [apuntes para estudiar su implementación](compiler/learning/). |
| [examples/](examples/) | Programas de zerulean por tema y [proyectos con bibliotecas de Rust](language/rust-adapter.md). |
| [tools/](tools/) | La VM de [Lima](tools/lima/) y la [extensión de Cursor y VS Code](tools/vscode/). |

## Probar un programa

El módulo de Go vive en `compiler/`. Desde la raíz del repositorio, instala el comando
y mira el Rust generado para el [primer programa](examples/basics/hello.zr).

```sh
cd compiler
go install ./cmd/zer
go run ./cmd/zer emit ../examples/basics/hello.zr
```

Para ejecutar un programa, instala Rust 1.100 o posterior y Cargo con [rustup](https://rustup.rs/) si te faltan.
Con `zer` en el `PATH`, desde la raíz del repositorio:

```sh
zer version
zer run examples/basics/hello.zr
```

`zer` usa Cargo local si lo encuentra. Guarda el proyecto de Rust y lo compilado en la
caché del usuario, bajo `zerulean/build/<archivo>-<hash>`. `zer build` deja el ejecutable optimizado
junto al archivo `.zr`. Para experimentar, crea tus archivos en `playground/`, que queda
fuera de Git.

`zer clean` borra las compilaciones de la caché e indica su tamaño en bytes. Espera si
hay una compilación en curso. Las descripciones de crates se conservan.

Para los imports `rust:`, Cargo puede descargar los crates. Si existe `~/.cache/zerulean/vendor`
o la carpeta indicada por `ZERULEAN_VENDOR`, los usa de ahí y compila sin red. El adaptador
lee el formato 61 de rustdoc. Si tu Rust escribe otro formato, `zer` usa Rust 1.100.1
para generar las descripciones y tu Rust habitual para compilar el programa. Prepara esa
versión con `rustup toolchain install 1.100.1 --component rust-src`. Si falta el JSON
de `core`, `zer` lo genera con las fuentes de la versión que use para las descripciones.
Para importar cabeceras con `c:`, instala Clang o un `cc` compatible con su AST JSON.

## Usar la VM de Lima

Si prefieres instalar Rust dentro de una VM, en macOS puedes usar Lima (`brew install lima`).
Rust, Cargo y los ejecutables generados corren dentro de la VM `zerulean`. Lima monta en modo de
solo lectura el repositorio y `~/.cache/zerulean/vendor`, donde se guardan los crates.

Desde la raíz del repositorio, crea la VM una sola vez y prepara las dependencias.

```sh
limactl create --name=zerulean tools/lima/lima-zerulean.yaml
limactl start zerulean
tools/lima/vendor-deps.sh
```

Al reiniciar el Mac basta con `limactl start zerulean`. Los proyectos de Cargo viven en
`~/zerulean-build/<archivo>-<hash>` dentro de la VM. El compilador envía los archivos que cambian
y `zer build` recupera un ejecutable de Linux ARM. Cuando no hay Cargo local, `zer` usa
la VM si está prendida. `ZERULEAN_RUNNER=local` y `ZERULEAN_RUNNER=lima` fuerzan la elección.
`ZERULEAN_LIMA_VM` elige la VM y `ZERULEAN_VENDOR` permite cambiar la carpeta de crates.

Para limpiar las compilaciones de la VM, usa `ZERULEAN_RUNNER=lima zer clean`. Para quitar la VM entera,
`limactl delete --force zerulean`. Los crates descargados se conservan en el Mac
hasta que se borre `~/.cache/zerulean`.

## Verificar el compilador

Desde `compiler/`, elige la prueba según el cambio. Las dos primeras filas funcionan sin Lima.

| Qué quieres comprobar | Comando |
| --- | --- |
| Lexer, parser, tipos, representación intermedia y emisión de Rust | `go test ./internal/syntax ./internal/check ./internal/ir ./internal/backend/rust` |
| [Traducciones y diagnósticos](compiler/testdata/) | `go test -run '^(TestGolden\|TestErrors\|TestWarnings\|TestGoldenSafeRust)$' ./internal/driver` |
| Compilador y ejemplos, con ejecución en Rust local o en Lima | `go test ./...` |
| Solo los [ejemplos y proyectos](examples/README.md#cómo-se-valida-un-ejemplo) | `go test -count=1 -run '^TestExamples' ./internal/driver` |

`go test ./...` también corre las [pruebas de ejemplos](compiler/internal/driver/examples_test.go).
Las pruebas que ejecutan programas necesitan Rust local o una VM encendida.

## Editor

Instala [`zerulean-0.4.1.vsix`](tools/vscode/zerulean-0.4.1.vsix) con **Extensions: Install from VSIX…**.
Al abrir un archivo `.zr`, la extensión inicia `zer lsp`. Si el editor no encuentra
el comando, indica su ruta absoluta en `zerulean.server.path`. El servidor puede revisar
el código y mostrar diagnósticos, firmas y definiciones sin encender Lima.

Con el repositorio abierto, `Cmd+Shift+B` ejecuta el archivo actual mediante
[la tarea del editor](.vscode/tasks.json). La tarea usa el mismo entorno que `zer run`.
La [guía de la extensión](tools/vscode/README.md) explica cómo instalarla, rehacerla y quitarla.

## Lo que ya compila

Funciones top-level y `main()`, `x := …` / `x! := …` / `x: T = …`, primitivos con sufijos,
`if`/`elif`/`else`, `for` (rango, condición, infinito, `#etiqueta`), `break`/`continue`,
ternario, textos con interpolación, `stdo`/`stde`, `clone`, movimientos como Rust,
sin shadowing (con `_nombre` re-inicializable), opcionales `T?` / `nil`, `error("mensaje")`,
retornos múltiples `A, B` y destructuring `a, b := f()` / `a, b = f()`, con narrowing
de locales y de parejas verificadas `T?, error?`.
`struct` (campos `!` y `?`), métodos `T.m` / `&T.m` / `*T.m` / `T:m` con `this`, marcas de
parámetros, arrays `T[]` / `Array<T>` (`push`, `len(): usize`, índices, `for i, v in` con índice `usize`).
Un campo `direccion: { calle: text }` crea el sub-struct `Usuario.direccion`, con
literales contextuales, métodos e identidad propia; también admite padres genéricos.

`text` / `utf8` son el mismo tipo; `byte` / `u8` también. `rune` representa un escalar
Unicode, como `'ñ'`. Los enteros incluyen `isize`, `i128` y `u128`, con sufijos como `5i128`.
Arrays y textos usan `.len()` y devuelven `usize`.
Arrays: `cap()`, `push(...items)`, `pop()`, `reserve(n)` (n elementos adicionales) y `clear()`;
`T[]:new({ cap: n })` o `Array<T>:new({ len: n, fill: valor })`.
Las extensiones `pushStart`/`pushAt`/`popStart`/`popAt` modifican el array;
`get`/`contains`/`map`/`filter` recorren arrays, `Yield` y tipos con `[iterator]`, sin import por ahora.
Los dueños y préstamos `&T[]` permiten modificar; las vistas y recortes solo permiten leer.
`clone xs` produce una copia independiente; `pop` y `clear` conservan la capacidad.
Los textos entre comillas y los multilínea con backticks interpolan `{expr}`; las llaves
literales se escriben `\{` / `\}`. Admiten `\n`, `\t`, `\r`, `\0`, `\\`, `\"`,
`\xHH` (dos dígitos, solo ASCII) y `\uHHHHHH` (seis dígitos, un escalar Unicode válido).
Si el backtick de apertura termina la línea y el de cierre está solo en la suya, se quitan
los saltos exteriores y la sangría del cierre de cada línea de contenido.

Programas de varios archivos con `import { Job, greet as hello } from "./util/jobs"`
(`.zr` implícito), imports transitivos y ciclos. Cada archivo tiene sus propios nombres.
Sin marca, las declaraciones son `loc`; `itn` / `pub` permiten importarlas. Los campos y
métodos heredan la visibilidad del struct, con `prv` limitado a sus propios métodos.
`export` no existe: se marca la declaración con `itn` o `pub`. Solo hay imports nombrados.
El preludio permite usar los tipos base, `error`, `Async`, `Yield`, `Iterator`, `Iterable`, `ref` y
`stdi` / `stdo` / `stde` sin importar. Sus nombres completos (`zr.i32`, `zr.error`,
`zr.stdo`…) también están disponibles. Los nombres del preludio están reservados: no se pueden tapar.
`stdi.line(): text?` lee sin el salto de línea y devuelve `nil` al terminar la entrada;
sus fallos son limitaciones capturables con `rescue` / `checked`.

Genéricos en funciones, métodos y structs (`max<T: Ordered>`, `Box<T>`), con argumentos
explícitos o inferidos. Contratos internos `Ordered`, `Equatable`, `Stringable`,
`Iterator<T>` / `Iterable<T>` y las interfaces del usuario como constraints (`T: Named`).

Protocolos `T.[text]`, `[==]`, `[<]`, operadores aritméticos / bits, unarios, `[[]]`,
`[call]`, `[iterator]` y `[dispose]`. `for` recorre cursores con `next(): T?` y colecciones
que producen uno con `[iterator]`. Extensiones en `.ext.zr` sobre tipos ajenos, arrays y primitivos:
`extend { shout, describe as banner } from "./strings.ext"`.
Usan los receptores de los métodos: `Tipo.m` lee, `&Tipo.m` modifica y `*Tipo.m` consume.
Las extensiones no aportan conformidad a interfaces; los métodos de la definición deben ser
al menos tan visibles como la interface. `===` compara identidad de llaves `ref`; `==` compara contenido.

Las funciones con `yield` y `Yield<T>:new(() => { … yield value … })` producen iteradores
perezosos para `for` y `next()`.

Lo demás responde "todavía no".
