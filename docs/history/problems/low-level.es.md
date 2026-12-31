# El bajo nivel

Un día hubo curiosidad por ver cómo estaba hecha por dentro la caja compartida de Rust. Se abrió, y ahí no había ningún misterio: código normal, unos punteros y un poco de `unsafe`.

Lo incómodo fue lo siguiente. ¿Se podía escribir eso mismo aquí? No. Ni punteros había.

Se podía dejar así, que era lo más seguro, y vivir de piezas ajenas. Pero queda raro un lenguaje que no puede hacer ni su propia caja. Entonces esa fue la medida: que cualquiera pudiera escribir una como la que el lenguaje ya trae.

## Una tecla necia

Lo primero era un signo para decir «la dirección de esto». `^` se veía bien. El problema fue escribirlo: en un teclado en español, `^` se queda esperando la letra que sigue, y `^a` sale `â`. Pelear con el teclado cada vez que se toca la memoria no tenía mucho futuro.

Ganó `@`. `@x` es la dirección de `x`, y `p@` es lo que hay en ella.

## Un semáforo para dos carros

Sumar uno parece un solo paso, y son tres: leer, sumar, guardar. Si dos hilos leen el mismo número antes de que alguno guarde, una de las sumas se pierde.

Es como un puente de un solo carril donde cada quien cambia el semáforo antes de pasar: si está en verde, lo pone en rojo y entra. ¿Y si llegan dos carros a la vez, uno por cada lado? Los dos ven el verde y los dos entran. El problema está en ese momento entre verlo y cambiarlo. Una operación atómica junta las dos cosas en un solo paso: uno encuentra el verde y lo cambia, y el otro ya lo encuentra en rojo.

Con eso ya se podía dibujar un candado. El primero parecía escrito en clave: `cas`, `store`, `wait(true)`. ¿Espera a que sea verdadero, o mientras lo sea? Entonces se leyó en voz alta lo que hacía, y resultó que hablado se entendía mejor que escrito. Se le cambiaron los nombres hasta que el código dijera lo mismo:

```zr
for {
  if this.busy.change((false, true)) {
    return
  }
  this.busy.waitWhileEq(true)
}
```

Se intenta cambiar de falso a verdadero. ¿Se pudo? Listo, el candado está tomado. ¿No se pudo? A dormir mientras siga en verdadero.

## Peligroso y más peligroso

`unsafe` es decirle al compilador que de ahí en adelante responde quien escribe. Pero hay de peligros a peligros. Una cosa es mover un dato sabiendo qué es, y otra agarrar un número cualquiera, decir que es una dirección y ver qué sale.

```zr
unsafe { x := p@ }
unsafe({ level: "unstructured" }) { … }
```

Por ahí anduvieron nombres más dramáticos, como `death`, que asustaban muchísimo y no explicaban nada. `unstructured` asusta menos y dice lo que pasa: ahí ya no se sabe qué forma tiene la memoria. A quien revisa el código le sirve para saber dónde poner más atención.

## Lo que ya no hizo falta

Con esas piezas en la mano, varias cosas que iban para palabra especial terminaron siendo código corriente.

Por ejemplo, un nodo que lleva dentro el siguiente nodo, que lleva dentro el siguiente. ¿Cuánto mide? No hay cómo terminar la cuenta. El siguiente tiene que vivir en otra parte, y para eso hacía falta otra clase de caja, una que no comparte nada, solo guarda. Salió en tres líneas y sin `unsafe`: una función que se acuerda del valor.

```zr
pub struct Box<T> { prv read: () => T }
pub Box<T>:new(value: *T): Box<T> => Box<T> { read: () => value }
pub Box<T>.[call](): T => this.read()
```

El `[call]` deja usar la caja como si fuera una función: si se llama `b`, lo que guarda se lee con `b()`.

Con la memoria fue parecido. Si se van a crear mil cosas que se van a botar juntas, sale mejor pedir un cuaderno entero que ir hoja por hoja. Eso también iba a tener su palabra. Hasta que surgió la pregunta: si `mem` es lo que da memoria, ¿por qué no pasarlo como cualquier otro valor?

```zr
record(m: Memory, amount: i32) {
  history := m.alloc<i32>(100)
  history.push(amount)
}
```

Quien llama escoge el cuaderno. La función escribe en el que le den.
