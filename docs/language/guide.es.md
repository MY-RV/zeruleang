# Guía de Zerulean

La [definición de Zerulean](definition.es.md) recoge las reglas del lenguaje. Cada regla viene de uno de estos principios o de una decisión concreta, recogida en [las decisiones de diseño](decisions.es.md). Si un caso no se deduce de las reglas ni está resuelto, sigue abierto.

## Los principios

**1. Es código, son bloques.** Los bloques son el corazón de Zerulean. Detrás de las palabras del lenguaje también hay código, con structs que operan sobre la memoria.

**2. Pocas reglas, claras y estándar.** Una regla sirve si, una vez aprendida, se aplica igual en todos lados. Lo que se deduce de otra regla no es una regla nueva.

**3. Lo estándar antes que lo nuevo.** Si los lenguajes conocidos ya resolvieron algo, Zerulean lo resuelve igual, salvo que haya una razón para hacerlo de otra manera.

**4. Rust es el referente.** Zerulean se compila a Rust. Cuando las reglas que ya existen no dan una respuesta, se mira qué hace Rust.

**5. Símbolos para la memoria, palabras para las acciones.** `&`, `*`, `!`, `?` y `@` dicen qué pasa con la memoria. `rescue`, `raise` y `elif` son palabras porque actúan en ese momento.

**6. Nada se copia solo.** Asignar o entregar mueve el valor. Solo se copian solos los números, `bool`, `rune`, los casos de un enum y las uniones hechas solo de eso o de literales. Lo demás, incluidos los tipos de tiempo, `@T` y `T[N]`, se copia pidiéndolo con `clone`, si el tipo se puede copiar.

```zr
struct Punto {
  x: i32
  y: i32
}

main() {
  a := Punto { x: 1, y: 2 }
  b := a        // a se movió
  c := clone b  // copia a propósito
}
```

**7. Sin magia escondida.** Zerulean hace automáticamente lo que ya es habitual en otros lenguajes, como pedir el iterador en un `for`. Lo demás se ve en el código. Sin un método `[==]`, `==` compara directamente lo que se puede comparar.

**8. No hay propiedades.** Una consulta como `xs.len()` es un método y se escribe con paréntesis. Al acceder a un campo se obtiene el dato que guarda.

**9. Una palabra del lenguaje recibe un solo valor.** Si recibe varias cosas, el valor es una tupla entre paréntesis, como en `lock (a, b) { }`. Para un solo dato basta `ref x`.

**10. Las opciones de lo que trae el lenguaje van al final.** Ocupan el mismo lugar en todo el lenguaje, como en `wait({ timeout })` y `lock((a, b), { token: t })`.

**11. Se crea con `Tipo:new`.** Por ejemplo, `Ref:new(datos)` y `Box:new(nodo)`. Las funciones del tipo llevan `:` y los métodos de un valor llevan `.`.

**12. Un nombre se declara una vez.** No se vuelve a declarar ni se tapa con otro.

**13. El lenguaje da herramientas y quien programa decide.** Zerulean no intenta adivinar la intención de quien escribe el código ni toma decisiones en su lugar. Elegir y usar bien las herramientas es responsabilidad de quien programa. Si se usan mal, el error está en el programa.

**14. Lo que se define son las cabeceras.** Una API queda definida por sus firmas y por el comportamiento que se observa al usarla. Los cuerpos y los detalles de implementación sirven para ilustrarla.

**15. Nombres directos.** Una sola palabra corta, fusionada si hace falta, como `len`, `cap` y `errmsg`.

## Cómo se llena un hueco

Cuando algo no está escrito, se sigue este orden.

1. **¿Se deduce de un principio o de una regla que ya existe?** Si se deduce, no hace falta una regla nueva. Por ejemplo, pasar un puntero mueve el valor. El paso por sí solo no pide `unsafe`. Seguir el puntero para acceder al dato sí lo pide.
2. **¿Qué hace hoy `zer`?** Se comprueba con `zer check` o `zer emit`.
3. **¿Qué hace Rust?** Si Rust da una respuesta clara y el caso no depende de una preferencia de diseño, se adopta como convención y se deja por escrito para poder revisarla.
4. **¿Afecta a la identidad del lenguaje o depende de una preferencia?** Se plantea una pregunta corta y clara, con un ejemplo, para resolverla como decisión de diseño.
5. **Un hueco no autoriza a inventar sintaxis ni piezas nuevas.** Si falta una decisión, el caso sigue abierto hasta resolverla.

**Definición y apariencia.** La definición promete las firmas, qué compila y qué pasa al ejecutar el programa. Los ejemplos, los cuerpos de las funciones y los detalles del compilador ayudan a explicarla. Un ejemplo nunca crea una regla. Un detalle de implementación solo forma parte de la promesa si se fija expresamente, como el `i128` del tiempo.

## Reglas de alcance concreto

Estos casos están resueltos en su ámbito y todavía no son principios generales.

- Lo esperable vuelve como valor en un `Result` y los fallos se atienden con `rescue`. Se ha definido caso por caso, por ejemplo para el interbloqueo, `as` y `checked`.
- Las interfaces implícitas siguen el modelo de Go y las explícitas, el de C#. La regla se aplica a las interfaces descritas en el capítulo 15 de la definición.
