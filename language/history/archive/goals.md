# Goals

## Qué es

`zerulean` es un **experimento**: ir más allá de lo que se logró con
`sugarlang`, que transpilaba a Go.

## Por qué existe zerulean

Un lenguaje de propósito general que reúne ideas útiles de varios, sin buscar sustituir a ninguno.

Un lenguaje tipado, con checks en compilación, que **no obligue a crear tipos para todo**:
tipos inline, uniones de literales y `switch` sobre ellos, pero
compilado a código nativo sin costo extra.

```zr
operation({ kind: "*" | "/" | "+" | "-", num1: i32, num2: i32 }) {
  return switch kind {
    "*" => num1 * num2
    "/" => num1 / num2
    "+" => num1 + num2
    "-" => num1 - num2
  }
}

operation({ kind: "+", num1: 14, num2: 24 })
```

O sin desestructurar:

```zr
operation(args: { kind: "*" | "/" | "+" | "-", num1: i32, num2: i32 }) {
  return switch args.kind {
    "*" => args.num1 * args.num2
    "/" => args.num1 / args.num2
    "+" => args.num1 + args.num2
    "-" => args.num1 - args.num2
  }
}
```

## Identidad: las palabras son azúcar

Test de identidad (Minor 2026-12-07): toda palabra clave debe poder escribirse como una
llamada normal con options en un space y un cuerpo. No es sintaxis que vaya a existir; es la
prueba de que nada es magia aparte (como las special forms de Lisp, o `launch { }` de Kotlin,
que es una función).

| Con palabra | Sin palabra (solo la prueba) |
|--|--|
| `async({ token }) { … }` | `Concurrency:async({ token }, () => { … })` |
| `thread { … }` | `Concurrency:thread({}, () => { … })` |
| `ref(x, { weak: true })` | `Arc:ref({ weak: true }, *x)` |
| `checked { … }` | `Math:check({}, () => { … })` |
| `lock(x) { … }` | `Sync:lock({}, x, () => { … })` |

Regla para cosas nuevas: si una palabra nueva no se puede escribir así, algo está mal.

## Para quién

Un lenguaje personal. No pretende gustarle a todos. Una comodidad
(*commodity*) sin ser Python o Ruby.

## Principios

| Principio | Qué significa | Ya se ve en |
|--|--|--|
| **Performance power** | lo rápido es posible y no se paga lo que no se usa | spaces aplanados, uniones de literales como enums, despacho estático |
| **Power user** | control fino cuando se pide | sigils `&` / `*` en firmas, `zerulean.comp` estricto |
| **Joy user** | lo común se escribe sin ceremonia | sin sigils = borrow, clon implícito con warning, `:=` |
| **Things at hand** | lo que necesitas está a la mano, sin crear tipos para todo | spaces inline, defaults en parámetros, `{ name }` |
| **Workspace control** | sabes siempre qué nombre es qué y de dónde sales | sin shadowing, `_nombre`, scopes de return/break, `#` |
| **Easy to refactor** | renombrar o mover no rompe cosas lejanas | `return#` sin nombre de función, imports renombrables |
| **Cinturón de seguridad** | errores de datos = valores (`T?, error?`); las limitaciones detienen el bloque y las atrapa `rescue`; `raise` a propósito | `as` devuelve `T?, error?`, `else` en `switch` |
| **Verbose necesario** | se escribe más solo donde aporta | `explicit interface`, con cuerpo `{ }`, `return` siempre; con `=> expr`, la expresión es el valor |

## Target

- **Sin garbage collector**, memoria predecible, código nativo.
- Backend de v0: **Rust**
  (ver [`decisions.md`](./decisions.md#arquitectura-del-compilador)).
- Por qué Rust era la primera idea: sin GC, y proyectos grandes (Discord, Minecraft)
  ya tienen piezas en Rust.

## Feel

- **Verbose cuando hace falta, simple para el joy user.** El camino por defecto no
  obliga a pensar en memoria; los sigils aparecen solo cuando importa.
- **Pocas palabras.** Se prefiere un sigil a una keyword extra.

## Brújula: reescribir naoki en zerulean

Minor quiere reescribir **naoki** en zerulean. Es el programa real contra el cual
probar el lenguaje y la base para el criterio del primer milestone.

- El objetivo real es **naoki-agents**, escrito en Go.
- Candidatos para el primer milestone: las terminales por websocket o
  una cola de trabajos.

## Pendiente

- [ ] Criterio de éxito del primer milestone
