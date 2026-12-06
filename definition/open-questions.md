# Open questions

## En exploración: runtime nominal + grupos de compilación

No decidido. Así va la idea (2026-12-06):

| Capa | Qué es | Identidad | Métodos |
|--|--|--|--|
| Runtime | `struct`, `interface`, extensiones | nominal | sí |
| Compilación | `type`, grupos `{ ... }` | ninguna: valores con nombre que viajan juntos | no |

```zr
// bien: la función recibe un grupo
operation({ kind: "*" | "/" | "+" | "-", num1: i32, num2: i32 }) { }
operation({ kind: "+", num1: 14, num2: 24 })

// mal: Operation es un struct (runtime), operation pide un grupo
struct Operation { kind: "*" | "/" | "+" | "-", num1: i32, num2: i32 }
operation(Operation { kind: "+", num1: 14, num2: 24 })
```

- El grupo se aplana al compilar: `operation(Kind::Add, 14, 24)`. No existe en memoria.
- `type` = nombre para una forma de grupo, para reusarla. Posible "espacio de nombres"
  (Minor lo explica después).
- Los grupos **se pueden devolver** (en principio).
- Los grupos de parámetros aceptan **defaults**: `{ name: string, retries: i32 = 4 }` (ver decisions → Structs).
- Los grupos **no se guardan** en campos ni arrays. Si hace falta, se declara
  `Struct.SubStruct`: struct real, tipado, anidado bajo su dueño.
- Incierto: abrir un struct como grupo (`operation(...op)`), por cómo choca con `&` / `*`.

## En pausa

- **Enums:** ignorados por ahora (sugarlang: estilo Java). Exhaustividad del `switch` va con esto.
- **Concurrencia:** base decidida (sin colores, `fire`, `thread`, futures). Falta: qué devuelve `.wait()` si la tarea se detiene, API de canales, `select` como función, scopes dueños de tareas. Idea nueva: concurrencia estructurada con scopes (`#downloads { fire { } fire { } } rescue(e) { }`: el scope es dueño de sus tareas, las espera y atrapa sus limitaciones). Idea en mesa: `Task<T>` + `await`, `Chan<T>` y `fire` como "Rx ligero". Ver [`concurrency-survey.md`](./concurrency-survey.md) y [`concurrency-examples.md`](./concurrency-examples.md).

## Quedan por preguntar

- [ ] Nombre exacto del config: `zerulean.comp` o `zerulean.comp.json` (con `.json` los editores lo reconocen solos)
- [ ] Resto de opciones de `zerulean.comp`
- [ ] En qué lenguaje se escribe el compilador (Go, Rust o TS; depende del backend)
- [ ] Interop con Rust (crates)
- [ ] Criterio de éxito del primer milestone
- [ ] Comodín opcional en uniones (`type Status = "ok" | "fail" | else "other"`): sin decidir
- [ ] `if` / `for` / `switch`: ¿condición con paréntesis o sin (como Go)?
- [ ] `break` dentro de un `switch` con valor: ¿prohibido (la rama debe hacer `return`)?
