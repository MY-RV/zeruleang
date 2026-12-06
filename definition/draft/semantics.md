# Semantics

## Modelo de evaluación

- Eager (estricto): los argumentos se evalúan antes de entrar a la función.
- Single-threaded en v0.
- Sin lazy bindings.

## Valores

En runtime v0 existen:

- `number`
- `string`
- `bool`
- `function` (cierre)
- `nil` (solo como valor de bloque vacío / ausencia; ver open-questions)

## `let`

```
let x = expr
```

1. Evalúa `expr` en el entorno actual.
2. Enlaza `x` al valor en el entorno actual.
3. Redeclarar `x` en el mismo scope: error (propuesta v0).
4. Shadowing en scope anidado: permitido.

## Scope

- Global: top-level del programa.
- Block `{ ... }`: scope hijo.
- Función: scope hijo; los parámetros son bindings locales.
- Closures: la función captura el entorno léxico donde se creó.

## `if`

```
if cond then a else b
```

1. Evalúa `cond`.
2. Truthiness: solo `false` y `nil` son falsy; todo lo demás es truthy (propuesta).
3. Evalúa y devuelve exactamente una rama.

## Funciones

```
fun(a, b) { ... body ... }
```

- Valor de primera clase.
- Aridad fija en v0: número de args debe coincidir o error.
- El cuerpo es un block; su valor es el valor de retorno.

## Operadores

| Op | Significado |
|----|-------------|
| `+ - * / %` | Aritmética sobre `number`; `/` es división flotante en v0 |
| `== !=` | Igualdad estructural superficial |
| `< <= > >=` | Solo `number` |
| `-` unario | Negación numérica |
| `!` | Negación lógica sobre truthiness |

Errores de tipo en operadores: runtime error en v0 dinámico.

## Errores

- Identificador no definido
- Aridad incorrecta
- Llamar algo que no es función
- Operandos inválidos

Mensaje mínimo: tipo de error + ubicación (línea/col) cuando el frontend exista.
