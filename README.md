# zerulean

Un TS de bajo nivel: rápido como Rust para los power users, simple como TS para los joy users.

- Lenguaje: [`definition/`](definition/) (`decisions.md` es la fuente de verdad, `defaults.md`
  lo que se tomó del referente).
- Compilador `zer`, en Go: zerulean → IR propia → Rust → ejecutable.

## Requisitos

- Go (el compilador está escrito en Go).
- Rust (zerulean v0 compila a Rust). Instalado el 2026-12-07 así:

```sh
brew install rustup                                   # rustup 1.29.3, keg-only
export PATH=/opt/homebrew/opt/rustup/bin:$PATH        # solo para esta terminal
rustup toolchain install stable --profile minimal     # rustc/cargo 1.100.1
rustup default stable
```

Crates para compilar sin red (tokio para async), descargados el 2026-12-08 con
`scripts/vendor-deps.sh` en `~/.cache/zerulean/vendor` (10 MB; `ZERULEAN_VENDOR` cambia la carpeta).

`zer` encuentra cargo aunque no esté en el PATH. Para tenerlo en la terminal siempre:
`echo 'export PATH=/opt/homebrew/opt/rustup/bin:$PATH' >> ~/.zshrc`.
Desinstalar: `rustup self uninstall` no aplica con Homebrew; usar `rm -rf ~/.rustup ~/.cargo`
y `brew uninstall rustup`.

## Uso

Para tener `zer` como comando: `go install ./cmd/zer` (queda en `~/go/bin`).
En Cursor: abre un `.zr` y `Cmd+Shift+B` lo corre (tarea en `.vscode/tasks.json`; los errores
salen en Problemas). Para experimentar: `playground/`.

```sh
go run ./cmd/zer run examples/hola.zr     # compila y corre (necesita cargo)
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
`export` y los imports `zr:…` responden "todavía no".

Genéricos en funciones, métodos y structs (`max<T: Ordered>`, `Box<T>`), con argumentos
explícitos o inferidos y `Self`. Contratos internos `Ordered`, `Equatable`, `Stringable`,
`Iterator<T>` / `Iterable<T>` y las interfaces del usuario como constraints (`T: Named`).

Protocolos `T.[string]`, `[==]`, `[<]`, operadores aritméticos / bits, unarios, `[[]]`,
`[call]`, `[iterator]` y `[dispose]`. `for` recorre cursores con `next(): T?` y colecciones
que producen uno con `[iterator]`. Extensiones de lectura sobre tipos ajenos y primitivos:
`extend { shout, describe as banner } from "./strings.ext"`.

Lo demás responde "todavía no".
