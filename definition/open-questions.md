# Open questions

## En pausa

- **Structs:** sigils de receivers ya decididos; falta el resto (literales, métodos estáticos `Type:m`, etc.).
- **Enums:** ignorados por ahora (sugarlang: estilo Java). Exhaustividad del `switch` va con esto.
- **Concurrencia:** sin decidir. Idea en mesa: `Task<T>` + `await`, `Chan<T>` y `fire` como "Rx ligero". Ver [`concurrency-survey.md`](./concurrency-survey.md) y [`concurrency-examples.md`](./concurrency-examples.md).

## Quedan por preguntar

- [ ] Nombre exacto del config: `zerulean.comp` o `zerulean.comp.json` (con `.json` los editores lo reconocen solos)
- [ ] Resto de opciones de `zerulean.comp`
- [ ] Backend de v0: Rust o C
- [ ] En qué lenguaje se escribe el compilador (Go, Rust o TS; depende del backend)
- [ ] Interop con el destino (crates de Rust / librerías de C)
- [ ] Criterio de éxito del primer milestone
- [ ] Sintaxis de extensions (¿`extend * from "./path"` como sugarlang?)
- [ ] `if` / `for` / `switch`: ¿condición con paréntesis o sin (como Go)?
- [ ] `break` dentro de un `switch` con valor: ¿prohibido (la rama debe hacer `return`)?
- [ ] Sigils vs operadores: `?` ternario, `!` negación, `*` multiplicación, `&` bitwise. ¿La regla "un sigil, un significado" aplica solo a tipos y declaraciones?
