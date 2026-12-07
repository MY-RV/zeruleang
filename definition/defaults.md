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

## Structs

- Llamar un método sobre un struct con un campo movido (hueco) no compila. · Rust

## Compilador (slice 1)

- `zer build archivo.zr` genera un proyecto cargo en `.zr/out/` y lo compila. · Go `go build`
- `zer run archivo.zr` compila y corre. · `go run` / `cargo run`
- `zer emit archivo.zr` imprime el Rust generado (para depurar).
