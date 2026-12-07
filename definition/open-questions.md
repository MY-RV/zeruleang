# Open questions

## Pendientes de Minor

Se deciden cuando el lenguaje esté terminado:

- [ ] En qué lenguaje se escribe el compilador
- [ ] Criterio de éxito del primer milestone (brújula: reescribir naoki en zerulean)

## Propuestas de la IA: pendientes de revisión de Minor

Detalle al final de `decisions.md`. Ninguna es decisión todavía.

**Colores**
- [ ] 1. Closure que espera dentro de un callback síncrono de un crate: no compila; salida explícita `blocking(...)`
- [ ] 2. Tareas con valores locales (signals): el compilador las corre como tarea local, sin sintaxis. Nuevo: `Signal:new(0, { shared: true })` para signals multihilo
- [ ] 3. El color es API pública de librerías. Idea de Minor: en la API pública, lo que espera se expone como `Async<T>` (por confirmar)
- [x] 4. Overflow siempre revisado (APROBADA 2026-12-07)

**Cancelación y tiempo**
- [ ] 5. Literales de duración: `100ms`, `5s`, `2m`, `1h`
- [ ] 6. `t.cancel()`: se detiene en la próxima espera; corren `defer` y `[dispose]`
- [ ] 7. Timeout como opción: `t.wait({ timeout: 5s })`
- [ ] 8. Cancelar una tarea cancela las que lanzó adentro
- [ ] 9. `Async:sleep(5s)` y `Topic<Instant>:every(1s)`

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
