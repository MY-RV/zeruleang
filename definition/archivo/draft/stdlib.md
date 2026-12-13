# Standard library

Mínima. Nada entra aquí sin aparecer también en `examples.md`.

## v0 propuesta

| Nombre | Firma informal | Notas |
|--------|----------------|-------|
| `print` | `(value) -> nil` | Escribe representación a stdout |
| `type_of` | `(value) -> string` | `"number"`, `"string"`, … |
| `len` | `(string) -> number` | Solo strings en v0 |

## Fuera de v0

- I/O de archivos
- Colecciones (`list`, `map`)
- Math avanzada
- Red / async

## Convención

Built-ins viven en el entorno global al arrancar el programa. No requieren `import` en v0.
