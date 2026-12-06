# Goals

## Qué es

`zerulean` es un **experimento**: ir más allá de lo que se logró con
`sugarlang`, que transpilaba a Go.

## Target

- Lo más probable: **compilar a Rust**.
- Por qué Rust: **sin garbage collector**, memoria predecible, y proyectos grandes
  (Discord, Minecraft) ya tienen piezas en Rust.
- Pendiente: ¿transpiler (como sugarlang → Go) o compilador propio que emite Rust como IR?

## Feel

- **Verbose cuando hace falta, simple para el joy user.** El camino por defecto no
  obliga a pensar en memoria; los sigils aparecen solo cuando importa.
- **Pocas palabras.** Se prefiere un sigil a una keyword extra.

## Pendiente

- [ ] Frase de propósito en una línea
- [ ] Qué es concretamente el "más allá" respecto a sugarlang
- [ ] Criterio de éxito del primer milestone
