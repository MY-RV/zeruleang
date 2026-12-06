# Open questions

## Concurrencia: lo que queda

Casi todo está en `decisions.md` (async / thread, `Async<T>`, Queue / Topic, combinadores,
rescue, defer, huérfanas). Queda:

- [ ] `yield` (sin urgencia): secuencias perezosas; sería una forma cómoda de escribir un `Iterator`.
- [ ] Signals: ¿son un `Topic` con `{ size: 1, preserve: "newest" }` o algo aparte?
  (referencia: experimentos anteriores: `signal`, `computed`, `effect`, `asComputed()`)

## En pausa

- **Enums:** base decidida (de un solo tipo). Falta: `values()` / `valueOf` (¿`as`?), ordinal, exhaustividad en `switch`, ¿enum vs unión de literales, cuándo cada uno?
- **Concurrencia:** base decidida (sin colores, `async { }`, `thread { }`, `Async<T>`, `.wait()`). Ver la sección de exploración arriba. Idea nueva: concurrencia estructurada con scopes (`#downloads { fire { } fire { } } rescue(e) { }`: el scope es dueño de sus tareas, las espera y atrapa sus limitaciones). Idea en mesa: `Task<T>` + `await`, `Chan<T>` y `fire` como "Rx ligero". Ver [`concurrency-survey.md`](./concurrency-survey.md) y [`concurrency-examples.md`](./concurrency-examples.md).

## Quedan por preguntar

- [ ] Devolver préstamos ambiguos: ¿cómo indica el power user de qué entrada viene?
- [ ] Nombre de los "grupos" (Minor les dice spaces; nada convence todavía)
- [ ] Narrowing de `T?` después de revisar (`if m == null { return# }` → `m` es `T`): ¿lo hace el compilador?
- [ ] ¿`Iterable<T>` aparte de `Iterator<T>` (algo que se puede recorrer varias veces)?
- [ ] Nombre exacto del config: `zerulean.comp` o `zerulean.comp.json` (con `.json` los editores lo reconocen solos)
- [ ] Resto de opciones de `zerulean.comp`
- [ ] En qué lenguaje se escribe el compilador (Go, Rust o TS; depende del backend)
- [ ] Interop con Rust (crates)
- [ ] Criterio de éxito del primer milestone
- [ ] Comodín opcional en uniones (`type Status = "ok" | "fail" | else "other"`): sin decidir
