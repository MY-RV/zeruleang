# Defaults: lo que se eligió siguiendo al referente

Regla en `decisions.md` → "Lo no decidido: como el referente". Nada de esto se preguntó:
se copió de Rust (semántica) o TS/Go (sintaxis). **Minor veta lo que no le guste**; lo vetado
sale de aquí y pasa a `open-questions.md`.

Formato: regla · referente · ejemplo corto.

## Strings

- Recortar un string es por **bytes**; cortar a mitad de un carácter se detiene (limitación). · Rust `&s[a..b]`
- Interpolación `"{expr}"`; `{{` y `}}` escriben llaves literales. · Rust `format!`

## Flujo

- `if` usado como valor sin `else` no compila. · Rust
- Un literal de struct en la cabeza de un `for`/`if` va entre paréntesis. · Rust
  `if x == (Point { x: 1, y: 2 }) { }`
- `raise` no devuelve (tipo *never*): sirve en cualquier rama que espera un valor. · Rust `!`

## Números

- Un entero sirve donde se espera decimal: `x: f64 = 1`. · Go, Swift (Rust no)
- División entera trunca; `%` toma el signo del dividendo. · Rust, Go
- `-` sobre un sin signo (`u8`…) no compila. · Rust

## Variables y parámetros

- Los parámetros no se reasignan (son préstamos). · Rust
- `for _ in 0..3 { }`: `_` descarta la variable del for. · Rust, Go
- Mover un string adentro de un `for` (declarado afuera) no compila: la vuelta siguiente
  ya no lo tiene; `clone` o reasignar. · Rust
- En `a, _ := f()` y `a, _ = f()`, `_` descarta ese componente y no declara una variable;
  `_nombre` conserva el valor y admite otra declaración. · Rust / Go (descarte), regla de zerulean (`_nombre`)

## Opcionales y errores

- Imprimir o interpolar un `T?` muestra su valor presente o el texto `nil`, sin moverlo.
  · Rust `Option::as_ref` y `Display`; nombre del vacío de Go / zerulean
- Una asignación de tupla evalúa el retorno una sola vez y promueve cada componente `T`
  que tenga destino `T?`. · Rust (evaluación de tuplas), TS (asignabilidad opcional)
- `error(mensaje)` toma prestado el string y guarda una copia; el mensaje original sigue
  disponible. · Parámetros prestados de zerulean, Rust `String::from`

## Strings (operadores)

- `a + b` concatena strings (crea uno nuevo). · TS, Go
- `<` `>` en strings comparan por bytes (orden lexicográfico). · Rust, Go

## Sintaxis

- `elif` / `else` pueden ir en la línea siguiente al `}`. · TS (Go no)
- Fin de línea termina el statement (como Go); `;` también. · Go

## Structs

- Llamar un método sobre un struct con un campo movido (hueco) no compila. · Rust

## Compilador (slice 1)

- `zer build archivo.zr` genera un proyecto cargo en `.zr/out/` y lo compila. · Go `go build`
- `zer run archivo.zr` compila y corre. · `go run` / `cargo run`
- `zer emit archivo.zr` imprime el Rust generado (para depurar).
