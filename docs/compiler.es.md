# Cómo es `zer` por dentro

`zer` está escrito en Go. Lee un programa de Zerulean, lo revisa entero y escribe un proyecto de Rust, que Cargo compila. Las rutas de este documento parten de `compiler/`.

```text
archivo .zr → syntax → check → ir → backend/rust → Cargo → ejecutable
              lexer    tipos,   programa  Rust
              y AST    dueños   revisado  generado
```

## Las piezas

| Carpeta | Qué hace |
|---|---|
| `cmd/zer` | Los comandos: `check`, `emit`, `build`, `run`, `clean`, `version` y `lsp`. |
| `internal/driver` | Une las fases. Carga los módulos y `zerulean.comp`, da formato a los diagnósticos, y prepara y llama a Cargo. |
| `internal/syntax` | El lexer, el parser y el AST. Tras un error se recupera y sigue, para que el editor tenga con qué trabajar. |
| `internal/check` | Nombres, tipos, movimientos, préstamos, candados y tareas. Convierte el AST en la representación intermedia. |
| `internal/ir` | La representación intermedia y sus tipos. Es lo que recibe el generador de Rust. |
| `internal/backend/rust` | Escribe el Rust. |
| `internal/adapter` | Lee las librerías de fuera: `rust/`, el JSON de rustdoc de un crate; `c/`, el AST que da Clang de una cabecera. |
| `internal/zrrt` | El runtime en Rust, incluido en el binario de `zer`. |
| `internal/lsp` | El servidor de lenguaje. |
| `stdlib` | Las partes de la biblioteca escritas en Zerulean y la lista de los módulos nativos. |

## Cargar

`internal/driver/loader.go` es el único cargador: lo usan los comandos y el editor. Empieza por el preludio, sigue los imports y registra cada archivo antes de seguir los imports de ese archivo, así que un ciclo de imports no es un problema. Los imports `rust:` y `c:` pasan por los adaptadores, que entregan firmas de Zerulean.

## Revisar

`internal/check/program.go` lleva el orden para todo el programa:

1. `prepare` registra los nombres de todos los módulos y `resolveImports` los conecta.
2. `checkHeaders` revisa las firmas y los tipos declarados, sin mirar los cuerpos.
3. `checkInitializers` revisa las constantes y las variables de módulo.
4. `stabilizeEffects` revisa los cuerpos y repite mientras descubra algo que afecte a otras funciones, como que una de ellas espera.
5. `finalChecks` comprueba lo que necesita el programa entero, y `result` reúne y ordena los diagnósticos.

Dentro de `check`, cada tema tiene su archivo: `moves.go`, `loans.go`, `locks.go`, `tasks.go`, `generics.go` y así. Las llamadas empiezan en `calls.go`. Cuando hay que probar algo sin dejar rastro, `probe.go` da un revisor aparte.

## Generar Rust

El generador trabaja en dos pasos. Primero `scan.go` recorre el programa y llena el plan de `plan.go`: qué ayudas hacen falta y qué nombres están ocupados. Después `emit.go` escribe el código consultando ese plan. Los casos largos viven en un archivo por tema, muchos con el mismo nombre que en `check`.

El programa generado lleva `#![forbid(unsafe_code)]`. Lo que necesita `unsafe` está en `zrrt` o en crates aparte que se generan solo si hacen falta, como los puentes con C. Un programa que no usa `zrrt` no lo incluye.

## Compilar y correr

`internal/driver/runner.go` elige dónde corre Cargo: el Rust instalado, si lo hay, o una máquina virtual de Lima encendida. Cada programa tiene su carpeta en la caché, y solo se reescriben los archivos que cambian. `internal/driver/clean.go` borra esa caché.

Los tipos de `ir` se guardan en tablas compartidas por todo el proceso. Por eso `driver` revisa los programas de uno en uno; Cargo corre fuera de ese candado.

## El editor

`internal/lsp` llama a `driver.AnalyzeWithTypes`, que usa el mismo cargador y el mismo revisor con el texto sin guardar, y sigue aunque haya errores. Con ese resultado construye el índice para la ayuda y las definiciones. No genera Rust ni llama a Cargo.

## Las pruebas

Los casos están en `testdata/`, por tema. Las pruebas de `internal/driver` los usan de varias formas:

- `TestGolden` compara el Rust generado con el `.rs` guardado al lado. `TestGoldenSafeRust` comprueba que ninguno use `unsafe`.
- `TestErrors` y `TestWarnings` buscan cada diagnóstico en la línea marcada con `// ERROR:` o `// WARNING:`.
- `TestRun` compila y corre los programas, y compara la salida con el `.out`. Necesita Rust.
- `TestExamples` hace lo mismo con [los ejemplos](../examples/README.es.md).

Desde `compiler/`, `go test -timeout 30m ./...` corre la suite de Go. Si cambias el Rust generado a propósito, `go test ./internal/driver -run TestGolden -update` actualiza los `.rs`.
