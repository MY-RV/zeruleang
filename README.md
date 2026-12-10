# zerulean

Un lenguaje de propósito general que reúne ideas útiles de varios, sin buscar sustituir a ninguno.

- Lenguaje: [`definition/`](definition/) (`decisions.md` es la fuente de verdad, `defaults.md`
  lo que se tomó del referente).
- Compilador `zer`, en Go: zerulean → IR propia → Rust → ejecutable.

## Requisitos

- **Go** (el compilador `zer` está escrito en Go) y **Lima** (`brew install lima`).
- **Rust no se instala en el Mac.** Por seguridad (desde 2026-12-08), cargo y los ejecutables
  generados corren dentro de la VM de Lima `zerulean`. Del Mac solo ve, en **solo lectura**:
  - el repo,
  - `~/.cache/zerulean/vendor` (crates descargados).
  Nada más del home, y no puede escribir en el Mac. Así ni personas ni agentes compilan o corren
  Rust en el Mac.

```sh
limactl create --name=zerulean scripts/lima-zerulean.yaml   # una vez: Ubuntu 24.04 ARM + rustup (stable, minimal)
limactl start zerulean                                  # al reiniciar el Mac
scripts/vendor-deps.sh                             # crates sin red (tokio, semver, heck), con cargo de la VM
```

- `zer` (en el Mac) revisa y genera el Rust; para compilar y correr llama a la VM
  (`limactl shell zerulean -- cargo …`). Los ejecutables son Linux ARM: corren dentro de la VM.
  `zer build` deja un binario de Linux.
- Variables: `ZERULEAN_RUNNER=lima` (por defecto) o `local` (solo si alguien instala Rust a propósito);
  `ZERULEAN_LIMA_VM` cambia el nombre de la VM; `ZERULEAN_VENDOR` cambia la carpeta de crates.
- Los proyectos cargo (`Cargo.toml`, `main.rs`, `target/`) viven en el disco propio de la VM, en
  `~/zerulean-build/<archivo>-<hash>`, como un volumen de Docker: nunca cruzan el mount compartido (que
  puede mostrar versiones viejas y es lento con `target/`). zer manda los archivos por un tar
  (solo reemplaza los que cambiaron) y lee de vuelta lo que necesita (el binario de `zer build`,
  el JSON de `rustdoc`). La caché de `rustdoc` queda en el Mac, en `~/.cache/zerulean/interop`.
- Limpiar builds: `limactl shell zerulean -- rm -rf ~/zerulean-build`.
- Borrar todo: `limactl delete --force zerulean` y `rm -rf ~/.cache/zerulean`.
- Rust que se instaló en el Mac al principio (2026-12-07) y se quitó el 2026-12-08: `brew uninstall
  rustup`, `~/.rustup`, `~/.cargo` y `/opt/homebrew/etc/rustup` (brew no borra esa al desinstalar).

## Uso

Para tener `zer` como comando: `go install ./cmd/zer` (queda en `~/go/bin`).
En Cursor: abre un `.zr` y `Cmd+Shift+B` lo corre (tarea en `.vscode/tasks.json`; los errores
salen en Problemas). Para experimentar: `playground/`.

```sh
go run ./cmd/zer run testdata/ok/hola.zr     # compila y corre (en la VM de Lima)
go run ./cmd/zer emit testdata/ok/hola.zr    # muestra el Rust generado
go test ./...                               # casos en testdata/
```

## Editor

Colores, errores y advertencias en vivo, Ctrl/Cmd+click para ir a la definición y hover
con firmas y documentación. Construye el servidor en el Mac (solo Go):

```sh
mkdir -p ~/go/bin
go build -o ~/go/bin/zer ./cmd/zer
```

En Cursor / VS Code: **Extensions: Install from VSIX…** →
[`editors/vscode/zerulean-0.4.0.vsix`](editors/vscode/zerulean-0.4.0.vsix). Abre un `.zr`;
la extensión inicia `zer lsp`. Si `~/go/bin` no está en el PATH del editor, configura
`zerulean.server.path` con la ruta absoluta a `zer` y reinicia el editor.
El servidor solo revisa fuentes, sin ejecutar cargo/rustc ni necesitar Lima.

Para quitarlo: desinstala **zerulean** (`my-rv.zerulean`) desde Extensiones y elimina el binario
con `rm ~/go/bin/zer`. Más detalles y limitaciones en
[`editors/vscode/README.md`](editors/vscode/README.md).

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
El preludio permite usar los tipos base, `error`, `Async`, `Iterator`, `Iterable`, `ref` y
`stdi` / `stdo` / `stde` sin importar. Sus nombres completos (`zr.i32`, `zr.error`,
`zr.stdo`…) también están disponibles. Los nombres del preludio están reservados: no se pueden tapar.
`stdi.line(): text?` lee sin el salto de línea y devuelve `nil` al terminar la entrada;
sus fallos son limitaciones capturables con `rescue` / `checked`.
Los imports `zr:…` resuelven declaraciones provistas
por el compilador; el primer módulo es `zr:sync`, con `Queue<T>` y `Topic<T>`.

Genéricos en funciones, métodos y structs (`max<T: Ordered>`, `Box<T>`), con argumentos
explícitos o inferidos y `Self`. Contratos internos `Ordered`, `Equatable`, `Stringable`,
`Iterator<T>` / `Iterable<T>` y las interfaces del usuario como constraints (`T: Named`).

Protocolos `T.[text]`, `[==]`, `[<]`, operadores aritméticos / bits, unarios, `[[]]`,
`[call]`, `[iterator]` y `[dispose]`. `for` recorre cursores con `next(): T?` y colecciones
que producen uno con `[iterator]`. Extensiones en `.ext.zr` sobre tipos ajenos, arrays y primitivos:
`extend { shout, describe as banner } from "./strings.ext"`.
Usan los receptores de los métodos: `Tipo.m` lee, `&Tipo.m` modifica y `*Tipo.m` consume.
Las extensiones no aportan conformidad a interfaces; los métodos de la definición deben ser
al menos tan visibles como la interface. `===` compara identidad de llaves `ref`; `==` compara contenido.

`import { Queue, Topic } from "zr:sync"`: colas FIFO/LIFO, buffers acotados o sin
límite, políticas `preserve`, cierre y comunicación entre tareas y threads.
`Topic` ofrece `subscribe((value) => …)` y `view()` para observar mensajes.
`Yield<T>` pertenece al preludio: funciones con `yield` y
`Yield<T>:new(() => { … yield value … })` producen iteradores perezosos para `for` / `next()`.

Lo demás responde "todavía no".
