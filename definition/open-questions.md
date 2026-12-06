# Open questions

## En pausa

- **Structs:** sigils de receivers ya decididos; falta el resto (literales, métodos estáticos `Type:m`, etc.).
- **Enums:** ignorados por ahora (sugarlang: estilo Java). Exhaustividad del `switch` va con esto.
- **Concurrencia:** sin decidir. Idea en mesa: `Task<T>` + `await`, `Chan<T>` y `fire` como "Rx ligero". Ver [`concurrency-survey.md`](./concurrency-survey.md) y [`concurrency-examples.md`](./concurrency-examples.md).

## Quedan por preguntar

- [ ] Nombre exacto del config: `zerulean.comp` o `zerulean.comp.json` (con `.json` los editores lo reconocen solos)
- [ ] Resto de opciones de `zerulean.comp`
- [ ] En qué lenguaje se escribe el compilador
- [ ] Transpiler a Rust vs compilador con Rust como IR
- [ ] Interop con Rust (crates / std)
- [ ] Criterio de éxito del primer milestone
- [ ] Sintaxis de extensions (¿`extend * from "./path"` como sugarlang?)
- [ ] Resto del flow: `if`, `for`, ¿última expresión = return como en sugarlang?
