# Open questions

## Concurrencia: lo que queda

Casi todo está en `decisions.md` (async / thread, `Async<T>`, Queue / Topic, combinadores,
rescue, defer, huérfanas). Queda:

- [ ] **`Generator<T>`** como tercer compañero de Queue y Topic (propuesta, sin confirmar):
  el consumidor pide, el productor corre solo cuando le piden (perezoso). `yield` solo existe
  dentro de un `Generator`; cumple `Iterator`. Sin colores puede esperar adentro (parser SSE).

```zr
nums := Generator<i32>:new(() => {
  for i in 0.. { yield i }
})
for n in nums { if n > 3 { break } }
```
- [ ] **Signals: concepto aparte** (no son un Topic). Referentes: Angular y experimentos anteriores
  de Minor (`signal`, `computed`, `effect`, `asComputed()`, lectura `{ hidden: true }`,
  `emitOnSameValue`, `subscribe`). Ya caben con lo decidido: `[call]` para `count()`,
  grupos con default, dependencias vistas por el compilador. Falta la API.

## En pausa

- **Enums:** base decidida (de un solo tipo). Falta: `values()` / `valueOf` (¿`as`?), ordinal, exhaustividad en `switch`, ¿enum vs unión de literales, cuándo cada uno?
- **Concurrencia:** base decidida (sin colores, `async { }`, `thread { }`, `Async<T>`, `.wait()`). Ver la sección de exploración arriba. Idea nueva: concurrencia estructurada con scopes (`#downloads { fire { } fire { } } rescue(e) { }`: el scope es dueño de sus tareas, las espera y atrapa sus limitaciones). Idea en mesa: `Task<T>` + `await`, `Chan<T>` y `fire` como "Rx ligero". Ver [`concurrency-survey.md`](./concurrency-survey.md) y [`concurrency-examples.md`](./concurrency-examples.md).

## Quedan por preguntar

### Lo que pide naoki (por prioridad)

- [ ] **Interop con crates de Rust** (hueco #1: Postgres, websockets, AWS, Stripe, GitHub, pty)
- [ ] **Librería estándar**: HTTP (servidor + cliente con streaming), JSON, tiempo, procesos, archivos
- [ ] **Cancelación y timeouts** (el `context` de Go): deadlines, tickers, literales de duración (`5s`)
- [ ] **Paquetes y build**: gestor de paquetes, monorepo de muchos módulos
- [ ] Embeber archivos al compilar (como `go:embed`), posible con macros

### Lenguaje

- [ ] Devolver préstamos ambiguos: ¿cómo indica el power user de qué entrada viene?
- [ ] Nombre de los "grupos" (Minor les dice spaces; nada convence todavía)
- [ ] Nombre exacto del config: `zerulean.comp` o `zerulean.comp.json` (con `.json` los editores lo reconocen solos)
- [ ] Resto de opciones de `zerulean.comp`
- [ ] En qué lenguaje se escribe el compilador (Go, Rust o TS; depende del backend)
- [ ] Criterio de éxito del primer milestone (brújula: reescribir naoki en zerulean)
- [ ] Sintaxis para definir macros
- [ ] Comodín opcional en uniones (`type Status = "ok" | "fail" | else "other"`): sin decidir
