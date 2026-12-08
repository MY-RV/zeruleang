# zerulean

Un TS de bajo nivel: rápido como Rust para los power users, simple como TS para los joy users.

- Lenguaje: [`definition/`](definition/) (`decisions.md` es la fuente de verdad, `defaults.md`
  lo que se tomó del referente).
- Compilador `zer`, en Go: zerulean → IR propia → Rust → ejecutable.

## Requisitos

- **Go** (el compilador `zer` está escrito en Go) y **Lima** (`brew install lima`).
- **Rust no se instala en el Mac.** Por seguridad (desde 2026-12-08), cargo y los ejecutables
  generados corren dentro de la VM de Lima `zerulean`, que solo ve:
  - el repo (escritura),
  - `~/.cache/zerulean/build` (escritura: builds de `.zr` que están fuera del repo),
  - `~/.cache/zerulean/vendor` (solo lectura: crates descargados).
  Nada más del home. Así ni personas ni agentes compilan o corren Rust en el Mac.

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
- Detalle técnico: en modo Lima los archivos generados los escribe la propia VM (un tar por stdin),
  porque el mount compartido puede mostrarle a la VM una versión vieja de un archivo recién escrito.
- Borrar todo: `limactl delete --force zerulean`.

## Uso

Para tener `zer` como comando: `go install ./cmd/zer` (queda en `~/go/bin`).
En Cursor: abre un `.zr` y `Cmd+Shift+B` lo corre (tarea en `.vscode/tasks.json`; los errores
salen en Problemas). Para experimentar: `playground/`.

```sh
go run ./cmd/zer run examples/hola.zr     # compila y corre (en la VM de Lima)
go run ./cmd/zer emit examples/hola.zr    # muestra el Rust generado
go test ./...                               # casos en testdata/
```

## Editor

Colores para Cursor / VS Code en [`editors/vscode/`](editors/vscode/): instalar
`zerulean-0.3.0.vsix` con **Extensions: Install from VSIX…**.

## Lo que ya compila

Funciones top-level y `main()`, `x := …` / `x! := …` / `x: T = …`, primitivos con sufijos,
`if`/`elif`/`else`, `for` (rango, condición, infinito, `#etiqueta`), `break`/`continue`,
ternario, strings con interpolación, `stdo`/`stde`, `clone`, movimientos como Rust,
sin shadowing (con `_nombre` re-inicializable), opcionales `T?` / `nil`, `error("mensaje")`,
retornos múltiples `A, B` y destructuring `a, b := f()` / `a, b = f()`, con narrowing
de locales y de parejas verificadas `T?, error?`.
`struct` (campos `!` y `?`), métodos `T.m` / `&T.m` / `*T.m` / `T:m` con `this`, marcas de
parámetros, arrays `[T]` (`push`, `.len`, índices, `for i, v in`).
Un campo `direccion: { calle: string }` crea el sub-struct `Usuario.direccion`, con
literales contextuales, métodos e identidad propia; también admite padres genéricos.

Programas de varios archivos con `import { Job, greet as hello } from "./util/jobs"`
(`.zr` implícito), imports transitivos y ciclos. Cada archivo tiene sus propios nombres.
Sin marca, las declaraciones son `loc`; `itn` / `pub` permiten importarlas. Los campos y
métodos heredan la visibilidad del struct, con `prv` limitado a sus propios métodos.
`export` responde "todavía no". Los imports `zr:…` resuelven declaraciones provistas
por el compilador; el primer módulo es `zr:sync`, con `Queue<T>` y `Topic<T>`.

Genéricos en funciones, métodos y structs (`max<T: Ordered>`, `Box<T>`), con argumentos
explícitos o inferidos y `Self`. Contratos internos `Ordered`, `Equatable`, `Stringable`,
`Iterator<T>` / `Iterable<T>` y las interfaces del usuario como constraints (`T: Named`).

Protocolos `T.[string]`, `[==]`, `[<]`, operadores aritméticos / bits, unarios, `[[]]`,
`[call]`, `[iterator]` y `[dispose]`. `for` recorre cursores con `next(): T?` y colecciones
que producen uno con `[iterator]`. Extensiones de lectura sobre tipos ajenos y primitivos:
`extend { shout, describe as banner } from "./strings.ext"`.

`import { Queue, Topic } from "zr:sync"`: colas FIFO/LIFO, buffers acotados o sin
límite, políticas `preserve`, cierre y comunicación entre tareas y threads.
`Topic` ofrece `subscribe((value) => …)` y `view()` para observar mensajes.
`Yield<T>` pertenece al preludio: funciones con `yield` y
`Yield<T>:new(() => { … yield value … })` producen iteradores perezosos para `for` / `next()`.

Lo demás responde "todavía no".
