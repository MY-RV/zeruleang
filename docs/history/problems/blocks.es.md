# Los bloques

```zr
process(x: i32): i32 {
  match x {
    0 => {
      log("zero, leaving")
      return -1
    }
    else => log("going on")
  }
  return x * 2
}
```

Ese `return -1`, ¿de dónde sale? ¿De toda la función o nada más de la rama del cero?

Lo malo es que las dos respuestas sonaban bien.

## A quién le toca

Quedó una regla sencilla: un `return` va para el bloque más cercano que esté esperando un valor. Aquí nadie recoge lo que dé el `match`, así que el `-1` pasa de largo y sale de la función.

¿Y si alguien sí está esperando, y aun así hay que irse del todo? Para eso está `return#`. El `#` ya andaba por ahí desde antes, para ponerle nombre a un bucle, `for#rows`, y que un `break` dijera cuál de todos estaba cortando.

## Todos iguales

Una función abre llaves. Un `if` también, y un `for`, y una tarea. Si se parecen tanto, ¿por qué no tratarlos igual? Una palabra que abre el bloque, un cuerpo y, al final, un `rescue` por si algo falla.

Muy bonito, hasta que le tocó a una función:

```zr
pub load() {

} rescue(e) {

}
```

Se veía rarísimo, ahí colgando. Tan raro que por un momento las funciones iban a ser la excepción. Pero una regla pareja con una excepción ya son dos reglas. Se quedó el `rescue`, y con el uso dejó de verse raro.

A cambio salió algo bueno: los bloques se pueden enganchar uno con otro. `async process(data)` va sin llaves, porque una función ya es un bloque. Ponérselas es envolver un regalo que ya venía envuelto, y el compilador lo hace ver.

## La búsqueda que se rendía

Con los bloques enganchados se podía buscar en toda una tabla en una sola línea:

```zr
exists := (for r in rows => for c in r => if c == x => true) ?? false
```

Se lee de corrido y se ve muy bien. El detalle es que solo revisaba la primera celda.

Cada flecha entrega un valor al bloque de afuera. Si la primera celda no era la que se buscaba, el `if` entregaba un `nil`, el bucle lo tomaba como la respuesta, el otro bucle también, y ahí se acababa la búsqueda. El resto de la tabla quedaba sin mirar.

Había dos maneras de mandar un valor. De mano en mano, con una flecha en cada bloque, o directo a quien lo está esperando, con una sola al final:

```zr
exists := (for r in rows for c in r if c == x => true) ?? false
```

Dos flechas menos, y ahora sí busca hasta encontrarlo. Si se acaba la tabla sin que aparezca, el `?? false` del final pone la respuesta.

## Una lista que crece mientras la leen

```text
for x in xs {
  xs.push(x + 3)
}
```

Cuando a una lista se le acaba el espacio, se muda a otra parte de la memoria. El `for` no se entera de la mudanza y sigue leyendo donde la lista estaba antes.

Se pensó en sacarle una copia antes de recorrerla. Se pensó en que fallara al correr. Y después de tanto pensarlo, alguien probó el ejemplo más simple, y el compilador ya lo rechazaba. Un `for` pide prestado lo que recorre, y lo prestado no se toca. La regla estaba ahí desde antes.

Si de verdad se quiere que crezca, se pregunta el largo en cada vuelta y ya nadie se pierde:

```zr
i: usize = 0
for i < xs.len() {
  x := xs[i]
  if x < 5 { xs.push(x + 3) }
  i += 1
}
```

## Al salir

`defer` deja algo encargado para el final, como cerrar una conexión. Con varios encargos, lo natural parecía hacerlos en el orden en que se pidieron.

A ver: se abre la conexión, se abre la transacción. Al salir se cierra la conexión y después… ¿la transacción de qué conexión? Iba al revés. Lo último que se abre es lo primero que se cierra. El compilador, por cierto, ya lo estaba haciendo así.
