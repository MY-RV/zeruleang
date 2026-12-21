# Guía de zerulean

Esta guía es para que nadie invente. Cada regla de `v0.md` sale de uno de estos principios, o es una decisión puntual de Minor. Si algo no sale de aquí ni está decidido, no existe todavía.

## Los principios

**1. Es código, son bloques.** Los bloques son el corazón de zerulean, y las palabras del lenguaje son código por debajo: structs que hacen algo con la memoria. Nada sale de la nada.

**2. Pocas reglas, claras y estándar.** Una regla sirve si, una vez aprendida, se aplica igual en todos lados. Lo que se deduce de otra regla no es una regla nueva.

**3. Lo estándar antes que lo nuevo.** Si los lenguajes conocidos ya resolvieron algo, zerulean lo resuelve igual, salvo que haya una razón propia.

**4. Rust es el referente.** zerulean se compila a Rust, así que, cuando falta una respuesta, se mira primero qué hace Rust.

**5. Símbolos para la memoria, palabras para las acciones.** `&`, `*`, `!`, `?` y `@` dicen qué pasa con la memoria. `rescue`, `raise` o `elif` son palabras porque hacen algo en ese momento.

**6. Nada se copia solo.** Asignar o entregar mueve el valor. Solo se copian solos los números, `bool`, `rune` y los casos de un enum; para lo demás, se escribe `clone`.

```zr
struct Punto {
  x: i32
  y: i32
}

a := Punto { x: 1, y: 2 }
b := a        // a se movió
c := clone b  // copia a propósito
```

**7. Sin magia escondida.** Lo que el lenguaje hace por ti es lo que hacen todos los lenguajes, como pedir el iterador en un `for`. Lo demás se ve en el código: `==` sin un `[==]` compara directo.

**8. No hay propiedades.** Lo que se consulta es un método, con paréntesis: `xs.len()`. Un campo es un campo.

**9. Una palabra del lenguaje recibe un solo valor.** Si son varias cosas, ese valor es una tupla, con paréntesis: `ref x`, `lock (a, b) { }`.

**10. Las opciones van siempre al final.** Es el mismo lugar en todo el lenguaje: `wait({ timeout })`, `lock((a, b), { token: t })`.

**11. Se crea con `Tipo:new`.** `Ref:new(datos)`, `Box:new(nodo)`. Las funciones del tipo llevan `:`, y los métodos de un valor, `.`.

**12. Un nombre se declara una vez.** No se vuelve a declarar ni se tapa con otro.

**13. El lenguaje da herramientas; el programador decide.** zerulean no adivina qué quiso hacer quien escribe, ni lo protege de sus propias decisiones. Si las usa mal, es un bug suyo.

**14. Lo que se define son las cabeceras.** La definición de una API son sus firmas y lo que se ve al usarlas. Los cuerpos y los detalles de cómo se implementa son ilustración.

**15. Nombres directos.** Una sola palabra corta, fusionada si hace falta: `len`, `cap`, `errmsg`.

## Cómo se llena un hueco

Cuando algo no está escrito, se sigue este orden, sin saltarse pasos:

1. **¿Sale de un principio o de una regla que ya existe?** Entonces no es un hueco y no se escribe una regla nueva. Por ejemplo, «pasar un `token` no pide `unsafe`» no es una regla: lo único que pide `unsafe` es seguir un `@`, y pasar un valor es solo moverlo.
2. **¿Qué hace hoy `zer`?** Se prueba con `zer check` o `zer emit` antes de opinar.
3. **¿Qué hace Rust?** Si es una elección sin gusto, con una respuesta clara en Rust, se cierra así y se anota como convencional, para que Minor pueda objetarla.
4. **¿Es de identidad o de gusto?** Entonces se le pregunta a Minor: una pregunta, en corto, sin tecnicismos y con un ejemplo.
5. **Nunca se inventa** sintaxis ni piezas nuevas para tapar un hueco. Una regla que Minor no dijo es un falso profeta: se quita o se le pregunta.

**Definición y apariencia.** La definición es lo que se promete: las firmas, qué compila y qué no, y qué pasa al correr. La apariencia es cómo se explica: los ejemplos, los cuerpos de las funciones y cómo lo implementa el compilador. Un ejemplo nunca crea una regla, y un detalle de implementación no es una promesa salvo que Minor lo haya decidido, como el `i128` del tiempo.

## Candidatos sin cita general

Estos no entraron como principios porque no hay una cita de Minor que los diga en general:

- Lo esperable vuelve como valor en un `Result`, y los fallos se atienden con `rescue`. Está decidido caso por caso (deadlock, `as`, `checked`), pero no como principio.
- Interfaces implícitas como Go y explícitas como C#. Es una regla puntual del capítulo 15 (6 y 13 dic), no un principio general.
