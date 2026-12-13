# Types

## v0: dinámico

No hay checker estático. Los tipos viven en runtime tags:

```
Number | String | Bool | Function | Nil
```

## Camino futuro (no implementar aún)

Opciones abiertas (ver `open-questions.md`):

1. Permanecer dinámico
2. Tipado gradual (`x: Number`)
3. Inferencia estilo Hindley–Milner en un subconjunto

## Reglas deseadas si se añade checker

- `if` exige que ambas ramas sean del mismo tipo (o unan via union)
- `fun` anota o infiere parámetros y retorno
- Literales tienen tipo obvio
- `nil` es su propio tipo o parte de option — decidir antes de tipar

## No objetivos de tipado v0

- Generics
- Traits / typeclasses
- Subtipado estructural complejo
