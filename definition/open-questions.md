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
- Abrir un struct como grupo (`operation(...op)`): viable; Rust presta campos distintos a la vez. Solo choca si se pide el mismo campo dos veces de forma incompatible (error en compilación).
- Mismo valor dos veces en un grupo con `&` (exclusive): no compila (regla de Rust: muchos lectores o un escritor).
- Grupos devueltos: propuesta, llevan valores (copia/move), no préstamos, para evitar lifetimes.

## En exploración: comunicación entre tareas (2026-12-06)

Decidido ya: `async { }` / `thread { }` → `Async<T>` → `.wait()`; topics y queues como
variable aparte. Falta: `yield` (sin urgencia),
qué pasa cuando una tarea se detiene. Lo explorado (nombres viejos: `fire` = `async`):

- **Futures abiertos** estilo `Promise.withResolvers()`: `f := Future<User>:new()` →
  `{ future, resolve, fail }`. Un future abierto = canal de un solo mensaje.
- **`return` vs `yield` dentro de `fire`**: `return` → uno (future, `.wait()`);
  `yield` → varios (stream, `for x in s`, `s.next()` → `T?`). `yield` = pausa y entrega;
  sin cola, sin pérdida.
- **`post` / `view`** (idea de Minor): `post` empuja, `view` ve el último sin consumir,
  `for` consume todos.
- **Tres políticas** cuando el productor va más rápido: mano a mano, cola de N, último valor.
- **Dos modos**: reparto (cada valor a un lector, como Go) o difusión (a todos, como signals).
- **Go**: un canal lleva un tipo (se empaqueta en struct; en zerulean, grupos); `v, ok := <-ch`
  para saber si cerró (en zerulean, `T?`); sin broadcast.
- **Idea aventurera**: un solo tipo-tubo con política (1 valor / mano a mano / cola N /
  último) + modo (reparto / difusión) que unifica future, generador, canal y signal.
- **Combinadores como funciones** (estilo JS): `all`, `allSettled`, `any`, `race`.
- **Fallos de tareas** (sin decidir): ¿hermanas caen?, ¿cómo llega a quien espera?,
  ¿qué pasa con huérfanas?

Brújula para decidir: un diseño sirve si escribe natural estos programas:
1. web API (un request malo no tumba nada)
2. fan-out (N descargas, juntar resultados)
3. pool de workers (cola repartida entre K tareas)
4. eventos / progreso (varios interesados en lo último)

## En pausa

- **Enums:** base decidida (de un solo tipo). Falta: `values()` / `valueOf` (¿`as`?), ordinal, exhaustividad en `switch`, ¿enum vs unión de literales, cuándo cada uno?
- **Concurrencia:** base decidida (sin colores, `async { }`, `thread { }`, `Async<T>`, `.wait()`). Ver la sección de exploración arriba. Idea nueva: concurrencia estructurada con scopes (`#downloads { fire { } fire { } } rescue(e) { }`: el scope es dueño de sus tareas, las espera y atrapa sus limitaciones). Idea en mesa: `Task<T>` + `await`, `Chan<T>` y `fire` como "Rx ligero". Ver [`concurrency-survey.md`](./concurrency-survey.md) y [`concurrency-examples.md`](./concurrency-examples.md).

## Quedan por preguntar

- [ ] Narrowing de `T?` después de revisar (`if m == null { return# }` → `m` es `T`): ¿lo hace el compilador?
- [ ] ¿`Iterable<T>` aparte de `Iterator<T>` (algo que se puede recorrer varias veces)?
- [ ] Nombre exacto del config: `zerulean.comp` o `zerulean.comp.json` (con `.json` los editores lo reconocen solos)
- [ ] Resto de opciones de `zerulean.comp`
- [ ] En qué lenguaje se escribe el compilador (Go, Rust o TS; depende del backend)
- [ ] Interop con Rust (crates)
- [ ] Criterio de éxito del primer milestone
- [ ] Comodín opcional en uniones (`type Status = "ok" | "fail" | else "other"`): sin decidir
