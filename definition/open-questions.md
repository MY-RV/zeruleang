# Open questions

## Siguiente: acuerdo de sigils (pendiente de confirmar)

Propuesta: **cada sigil tiene un solo significado en todo el lenguaje.**

| Sigil | Significado | Dónde |
|--|--|--|
| *(nada)* | joy / default | campos mutables y requeridos; las llamadas eligen el préstamo solas |
| `?` | **solo tipo opcional** | `T?`, nunca `n?:` |
| `!` | **no reasignable** | `n!: T` |
| `&` | **préstamo** | `&buf`, firmas |
| `*` | **move / consume** | `*buf`, `*Buffer.consume` |

Consecuencias:

- Campos de sugarlang simplificados, sin `n?:` ni `n!?:`:

  ```zr
  n: T      // mutable, requerido
  n!: T     // fijo, requerido
  n: T?     // mutable, opcional
  n!: T?    // fijo, opcional
  ```

- El `&Type.m` de sugarlang ("receiver mutable") **no** se trae tal cual: `&` pasa a ser préstamo.
- `*` en `zerulean` significa move, **no** el deref de Rust. Hay que documentarlo así.
- Préstamo mutable: falta elegir entre `&mut`, un sigil extra, o receivers marcados solo en la definición (`Buffer.m` / `mut Buffer.m` / `*Buffer.m`) con llamadas siempre joy (`buf.m()`).

- [ ] ¿Se acepta el acuerdo?
- [ ] ¿Cómo se marca el préstamo mutable?

## En pausa

- **Memoria / ownership:** A (explícito), B (dulce) o C (dulce + escape). Ver [`memory-models.md`](./memory-models.md). Depende del acuerdo de sigils.
- **Structs y receivers:** dependen de memoria.
- **Enums:** ignorados por ahora (sugarlang: estilo Java). Exhaustividad del `switch` va con esto.
- **Concurrencia:** sin decidir. Idea en mesa: `Task<T>` + `await`, `Chan<T>` y `fire` como "Rx ligero". Ver [`concurrency-survey.md`](./concurrency-survey.md) y [`concurrency-examples.md`](./concurrency-examples.md).

## Quedan por preguntar

- [ ] Qué es concretamente el "más allá" respecto a sugarlang
- [ ] En qué lenguaje se escribe el compilador
- [ ] Transpiler a Rust vs compilador con Rust como IR
- [ ] Interop con Rust (crates / std)
- [ ] Criterio de éxito del primer milestone
- [ ] Sintaxis de extensions (¿`extend * from "./path"` como sugarlang?)
- [ ] Resto del flow: `if`, `for`, ¿última expresión = return como en sugarlang?
