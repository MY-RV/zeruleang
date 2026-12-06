# Decisiones cerradas

Fuente de verdad. Solo entra aquí lo que Minor confirmó. Todo lo demás vive en
[`open-questions.md`](./open-questions.md) o en borradores.


## Tipado

- **Estático con inferencia.** Nada de dinámico. Se anota cuando hace falta; el checker infiere el resto.
- **Anotaciones como sugarlang:** `nombre: Tipo`.

```zr
let n = 42            // inferido
let m: i64 = 42       // anotado
```

## Primitivos

- **Explícitos:** `i32`, `i64`, … Nunca un `int` / `number` ambiguo.

## Errores

- **Como sugarlang:** `error` como valor + `nil` = sin error. Sin `Result` en v0.

```zr
let (n, err) = parse("42")
if err != nil {
  // manejar
}
```

## Opcionales

- **`T?` se queda** en el núcleo.

## Módulos

- **Reglas de módulos JS:** 1 archivo = 1 módulo, `import` / `export`.

## Visibilidad

Cuatro niveles, como sugarlang (`itn`, no `int`, para no chocar con enteros):

| | mismo tipo | mismo archivo | mismo proyecto | otro proyecto (lib) |
|---|---|---|---|---|
| `prv` | sí | no | no | no |
| `loc` | sí | sí | no | no |
| `itn` | sí | sí | sí | no |
| `pub` | sí | sí | sí | sí |

## Extensions

- **Sí.** Métodos externos estilo C# / `extend` de sugarlang.
- Sintaxis y reglas de import: pendientes (ver open-questions).

## Genéricos

- **Genéricos completos:** parámetros de tipo, constraints y `Self`, como mínimo al nivel de sugarlang.

```zr
interface Ordered { gt(other: Self): bool }
pub max<T: Ordered>(a: T, b: T): T
```

## Control de flujo: `switch`

- **Azúcar estilo Java.** Lo importante:
  1. varias claves → misma rama (`1, 2, 3 =>`)
  2. con valor (expresión) **o** sin valor (solo efecto)
  3. ramas con bloque `{}` para lógica real; la última expresión del bloque es el valor de la rama

```zr
// con valor
let n = switch x {
  1, 2, 3 => 0
  4 => {
    let t = heavy(x)
    t + 1
  }
  else => -1
}

// sin valor
switch x {
  1, 2 => {
    log("small")
    bump()
  }
  else => log("other")
}
```

Inspiración: dispatch por tabla `({ [key: T]: () => R })[t]`.
Exhaustividad: se decide junto con enums.
