# Open questions

## Concurrencia: lo que queda

Casi todo está en `decisions.md` (async / thread, `Async<T>`, Queue / Topic, combinadores,
rescue, defer, huérfanas). Queda:


## En pausa

- **Enums:** base decidida (de un solo tipo). Falta: `values()` / `valueOf` (¿`as`?), ordinal, exhaustividad en `switch`, ¿enum vs unión de literales, cuándo cada uno?
- **Concurrencia:** base decidida (sin colores, `async { }`, `thread { }`, `Async<T>`, `.wait()`). Ver la sección de exploración arriba. Idea nueva: concurrencia estructurada con scopes (`#downloads { fire { } fire { } } rescue(e) { }`: el scope es dueño de sus tareas, las espera y atrapa sus limitaciones). Idea en mesa: `Task<T>` + `await`, `Chan<T>` y `fire` como "Rx ligero". Ver [`concurrency-survey.md`](./concurrency-survey.md) y [`concurrency-examples.md`](./concurrency-examples.md).

## Quedan por preguntar

### Colores (ver research/colores.md)

- [ ] Runtime async (tokio u otro): sin decidir; afecta qué crates sirven
- [ ] Closure que espera hacia un callback síncrono de un crate: ¿escotilla `blocking(...)`?
- [ ] Tareas y `Send`: `tokio::spawn` vs `LocalSet` para tareas con valores locales (signals)
- [ ] El color como API pública de librerías (metadata + semver)
- [ ] Overflow rescatable en builds optimizados

### Lo que pide naoki (por prioridad)

- [ ] **Interop con Rust**: base decidida (transparente, nombres tal cual). Falta: traits en firmas, lifetimes en tipos, traits de Rust para tipos de zerulean, macros de crates, lectura de firmas (rustdoc JSON)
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
