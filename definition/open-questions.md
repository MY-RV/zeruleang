# Open questions

## En exploración: compartir valores entre tareas (hueco #1 del preview)

No decidido. Así va (2026-12-07):

- Por defecto: valores con un dueño (préstamo / `&` / `*`). Una tarea no puede tomar prestado
  algo de quien la lanzó (podría vivir más): error con hint.
- **`ref(x)`** (nombre candidato; también `point`, `share`): referencia compartida como un
  objeto de JS; por debajo `Arc`. Acceso directo, sin `.get()` / `.lock()`. `x` pasa a ser la
  referencia.
- Lo mutable que varias tareas escriben se protege **por pieza** (campo), no el contexto entero:
  automático con warning (joy) o marcado a mano (`cache: shared Cache`, power user). Lo que
  tiene `!` y los tipos seguros por dentro (pools, clientes, Queue, Topic) se comparten libres.
- Secuencias atómicas: bloque `lock { }` (como `lock` de C#; adentro nada puede esperar, CS1996).
- Garantías: carreras de datos, préstamos colgantes y préstamos que sobreviven al candado → error
  de compilación siempre. Carreras lógicas y deadlocks → ningún compilador puede en general;
  `lock { }` y detección de deadlocks en runtime en modo desarrollo.
- Referentes: Rust (`Arc`, `Mutex`, `thread::scope`), Swift `actor`, Java `synchronized`, C# `lock`.
  Lección de V: "sin GC" sin reglas de dueño no funcionó (usa Boehm GC por defecto desde 2022).

## Pendiente: ¿forma explícita de copiar?

- [ ] Hoy solo existe el clon implícito (regla B, con warning). ¿Hace falta una forma explícita (como `.clone()` de Rust, `structuredClone` de JS) o un protocolo `[clone]`?

## Pendientes de Minor

Se deciden cuando el lenguaje esté terminado:

- [ ] En qué lenguaje se escribe el compilador
- [ ] Criterio de éxito del primer milestone (brújula: reescribir naoki en zerulean)

## Revisar después de agregar tuplas

- [ ] Ejemplos de `decisions.md` y `preview/` usan `print(...)`: pasar a `stdo.line(...)`
- [ ] Los ejemplos viejos con `(i32, error)` y `return (0, error(...))` siguen válidos, pero ahora los paréntesis son opcionales; homogeneizar cuando se revise el spec

## Propuestas de la IA: pendientes de revisión de Minor

Detalle al final de `decisions.md`. Ninguna es decisión todavía.

**Colores**
- [x] 1. Closure que espera en callback síncrono de crate: igual que Rust, no compila (APROBADA, sin `blocking`)
- [ ] 2. (LUEGO) Tareas con valores locales (signals) + signals multihilo (`{ shared: true }`?)
- [x] 3. Color en API pública: el compilador mapea; desde otro paquete se consume como `Async<T>` (APROBADA)
- [x] 4. Overflow siempre revisado (APROBADA 2026-12-07)

**Cancelación y tiempo**
- [x] 5. `Duration` / `Instant` nativos (APROBADA); literales `5s` = horizonte
- [x] 6. Definición de tarea, tokens, `[dispose]` del token y tokens encadenados (APROBADAS)
- [x] 7. Timeout como opción (APROBADA). Tarea que devuelve `(T, error)`: `.wait()` entrega el par y el fallo de la tarea se propaga (APROBADA, lo más transparente con Rust)
- [x] 8. Cascada vía token (APROBADA): la decide quien pasa el token; sin `detached`
- [ ] 9. (LUEGO, con módulos/stdlib) `Async:sleep(5s)`, tickers

**Interop con Rust**
- [ ] 10. Firmas de crates desde rustdoc JSON
- [ ] 11. `impl Into<String>` y similares se convierten en la frontera
- [ ] 12. Lifetimes de crates inferidos, nunca escritos en zerulean
- [ ] 13. serde con macro tipo derive
- [ ] 14. Macros de crates se llaman tal cual (`sqlx.query!(...)`)

**Paquetes y stdlib**
- [ ] 15. `zerulean.comp` declara dependencias; por debajo cargo
- [ ] 16. Stdlib v0: `http` (streaming/SSE), `json`, `time`, `fs`, `process`, `net`, `env`, `log`
- [ ] 17. `embed!("ruta")` para embeber archivos

**Enums**
- [ ] 18. `Status:values()`; desde afuera `s as Status` → `(Status, error)`
- [ ] 19. `switch` sobre enum exhaustivo
- [ ] 20. Unión si solo son etiquetas; enum si cada caso lleva valor o hay que recorrerlos

**Otros**
- [ ] 21. Config `zerulean.comp`, contenido JSON
- [ ] 22. Opciones de `zerulean.comp`: clon implícito, despacho dinámico, campos de más, huérfanas, overflow, limitaciones
- [ ] 23. Préstamos ambiguos: sin sintaxis en v0 (devolver un valor)
- [ ] 24. Comodín en uniones: fuera de v0
- [ ] 25. Macros propias: después de v0
- [ ] 26. Nombre de los grupos: "grupos" hasta que algo convenza
