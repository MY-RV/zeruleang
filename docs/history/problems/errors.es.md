# Los errores

¿Cuánto es diez entre cero?

Hasta esa pregunta el plan iba perfecto. Lo que saliera mal se devolvía como un valor más, a la vista, sin fallos saltando de un lado a otro del programa. Muy ordenado. Pero un entero no tiene dónde guardar un infinito, y si cada división devuelve también un error, una cuenta de tres términos se vuelve ilegible.

## Que se caiga solo lo que falló

Dejar que se cayera el programa tampoco servía. Si un servidor atiende miles de peticiones y una sale mal, ¿por qué van a pagar las demás?

Los fallos se repartieron en dos grupos. Los que se ven venir, como querer convertir «hola» en un número, se devuelven. Los otros cortan el bloque donde ocurren, y ese bloque puede recogerlos:

```zr
{
  handle(request)
} rescue(e) {
  stde.line("a request failed")
}
```

También se puede cortar a propósito, con `raise`.

¿Y el diez entre cero? Escrito así, `10 / 0`, ni compila. Si el cero aparece cuando el programa ya está corriendo, la división corta el bloque y un `rescue` puede atender el fallo. Y quien prefiera recibir el error como un valor le pone `checked` a la cuenta.

## Dos canales

Para los que se devuelven, lo de toda la vida es la pareja: el valor y el error.

```zr
n, err := task.wait()
```

Con un valor se ve muy bien. ¿Y si la función devuelve dos? Entonces el error es el tercero. ¿Y si devuelve tres? El cuarto. El error andaba de un puesto a otro según la función, y para encontrarlo había que ir a ver la firma.

Costó verlo, y cuando se vio era sencillísimo. No hacía falta una fila, sino dos canales, uno a la par del otro. Por el primero pasa lo que tenga que pasar, así sean diez cosas. El error va por el suyo:

```zr
(quotient, rest), err := task.wait()
```

## El nil que decía dos cosas

`nil` quiere decir que no hay nada. Con una lista de números, la primera versión funcionaba de maravilla: si `pop()` daba `nil`, se había acabado la lista. Ahora, ¿y si dentro de la lista también hay un `nil`?

```text
xs: i32?[] = [nil]
a := xs.pop()
b := xs.pop()
```

`a` es `nil` porque eso era lo que había guardado. `b` es `nil` porque ya no quedaba nada. Dos respuestas distintas con la misma cara.

Se arregló y pareció un caso suelto. Después volvió a salir por otros lados: al avanzar en un recorrido, al reemplazar algo en un mapa, al pedir una posición que no existe. Era el mismo problema en otro lugar, y a cada uno se le buscó salida. A este, el segundo canal le quedaba a la medida:

```zr
a, errA := xs.tryPop()
b, errB := xs.tryPop()
```

El primer `nil` llega sin error: era un elemento de verdad. El segundo llega con uno: ahí ya no había nada. `pop()` sigue existiendo para cuando se sabe que hay algo, y si la lista está vacía, falla.

## Un cero que nadie pidió

```zr
n, err := "hola" as i32
```

Salió mal, claro. ¿Y cuánto vale `n`? En algunos lenguajes vale cero, y ese es el peligro: un cero se puede sumar, guardar y cobrar sin que nadie note que salió de un «hola».

Aquí `n` viene vacío, y antes de usarlo hay que comprobar que trae algo. Con revisar el error basta:

```zr
if err == nil {
  stdo.line(n + 1)
}
```

El compilador sigue esa revisión. Si no hubo error, hay número, y ahí adentro `n` se suma como cualquier otro.
