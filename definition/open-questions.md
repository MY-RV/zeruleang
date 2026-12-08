# Open questions

## En exploración: compartir valores entre tareas (hueco #1 del preview)

No decidido. Así va (2026-12-07):

- Por defecto: valores con un dueño (préstamo / `&` / `*`). Una tarea no puede tomar prestado
  algo de quien la lanzó (podría vivir más): error con hint.
- ✅ DECIDIDO: `ref(x)` (ver decisions.md).
- ✅ DECIDIDO: protección por pieza con `lock(x.pieza) { }`; `{ autolock: true }` opt-in.
- ✅ DECIDIDO: `lock(x) { }` (ver decisions.md).
- Garantías: carreras de datos, préstamos colgantes y préstamos que sobreviven al candado → error
  de compilación siempre. Carreras lógicas y deadlocks → ningún compilador puede en general;
  `lock { }` y detección de deadlocks en runtime en modo desarrollo.
- Referentes: Rust (`Arc`, `Mutex`, `thread::scope`), Swift `actor`, Java `synchronized`, C# `lock`.
  Lección de V: "sin GC" sin reglas de dueño no funcionó (usa Boehm GC por defecto desde 2022).

## Pendientes de Minor

- [x] En qué lenguaje se escribe el compilador: **Go** (ver decisions.md)
- [x] Primer milestone: slice mínimo hasta ejecutable; luego una cola de trabajos (`preview/`)

## Revisar después de agregar tuplas

- [ ] Ejemplos de `decisions.md` y `preview/` usan `print(...)`: pasar a `stdo.line(...)`
- [ ] Firmas viejas `T?, error` → `T?, error?` (decidido 2026-12-07)
- [ ] Los ejemplos viejos con `(i32, error)` y `return (0, error(...))` siguen válidos, pero ahora los paréntesis son opcionales; homogeneizar cuando se revise el spec
- [x] `let` en ejemplos de zerulean → `:=` (2026-12-08)

## Propuestas de la IA: pendientes de revisión de Minor

Detalle al final de `decisions.md`. Ninguna es decisión todavía.

**Colores**
- [x] 1. Closure que espera en callback síncrono de crate: igual que Rust, no compila (APROBADA, sin `blocking`)
- [x] 2. Resuelto por `ref struct`: los signals cruzan tareas; los effects corren en su tarea
- [x] 3. Color en API pública: el compilador mapea; desde otro paquete se consume como `Async<T>` (APROBADA)
- [x] 4. Overflow siempre revisado (APROBADA 2026-12-07)

**Cancelación y tiempo**
- [x] 5. `Duration` / `Instant` nativos (APROBADA); literales `5s` = horizonte
- [x] 6. Definición de tarea, tokens, `[dispose]` del token y tokens encadenados (APROBADAS)
- [x] 7. Timeout como opción (APROBADA). Tarea que devuelve `(T, error)`: `.wait()` entrega el par y el fallo de la tarea se propaga (APROBADA, lo más transparente con Rust)
- [x] 8. Cascada vía token (APROBADA): la decide quien pasa el token; sin `detached`
- [x] 9. `sleep` / tickers: fuera de v0

**Interop con Rust**
- [x] 10. Firmas de crates: rustdoc JSON + toolchain fijado + rustc verifica (con asistencia de IA)
- [x] 11. Traits de conversión: los acepta el checker y los resuelve rustc (con asistencia de IA)
- [x] 12. Lifetimes de crates: elisión + "depende de" (con asistencia de IA)
- [x] 13. serde con macro tipo derive (APROBADA)
- [x] 14. Macros de crates tal cual; `nombre!` + bloque (APROBADA)

**Paquetes y stdlib**
- [x] 15. `zerulean.comp` declara dependencias (APROBADA); formato YAML (21)
- [ ] 16. Stdlib v0: PENDIENTE, módulo por módulo (después)
- [x] 17. Embeber archivos: fuera de v0 (cuando vuelva, como Go)

**Enums**
- [x] 18. Resuelta: enums como tabla de constantes (`Grade:values()`, `for g in Grade`, `Code.Ok()`)
- [x] 19. `switch` sobre enum exhaustivo, con `else` como en uniones (APROBADA)
- [x] 20. Resuelta: uniones para etiquetas y casos con datos distintos; enum = tabla de constantes

**Otros**
- [x] 21. Config `zerulean.comp` en YAML (Minor)
- [x] 22. Opciones de `zerulean.comp`: después de v0 (Minor: no frena v0). Lista en preview/zerulean.comp
- [ ] 23. Préstamos ambiguos: sin sintaxis en v0 (devolver un valor)
- [ ] 24. Comodín en uniones: fuera de v0
- [ ] 25. Macros propias: después de v0
- [ ] 26. Nombre de los spaces: "spaces" hasta que algo convenza

## Ideas abiertas (no descartadas)

- **Islas sin garantías** (Minor 2026-12-08), como bloques con la anatomía de siempre, vía macro o
  librería: `unsafe { }` (se traduce al `unsafe` de Rust: punteros crudos, FFI, operaciones sin revisar)
  y `dynamic { }` (variables sin tipo, estilo Python; posible con un tipo "cualquier valor" tipo
  `serde_json::Value` o embebiendo un scripting como `rhai`). Para después de la sintaxis de macros.
  - Pueden ser macros o ir dentro del lenguaje. `unsafe` está bien como nombre.
  - `dynamic` **no es el nombre**: no corre nada dinámico, solo apaga la revisión de tipos. Nombre
    pendiente. **v2.**
