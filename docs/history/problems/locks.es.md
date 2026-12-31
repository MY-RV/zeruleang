# Los candados

Dos tareas comparten un contador. Si está en cero, hay que sumarle uno. El programa tenía la protección puesta:

```text
if counter.n == 0 {
  counter.n += 1
}
```

Y a veces terminaba en dos.

## La comodidad que falló

La protección se llamaba `autolock`. Se activaba una vez y después el candado se tomaba solo en cada operación, sin escribir nada. Comodísimo.

Despacio se ve mejor. La primera línea toma el candado, lee y lo suelta. La segunda lo toma, suma y lo suelta. Cada una está bien cuidada. ¿Y entre una y otra? Ahí cabe otra tarea completa, que también vio el cero y también viene a sumar.

Lo peor es que se veía perfecto. `autolock` se fue, y desde entonces el candado se escribe, con principio y final:

```zr
err := lock(counter.write:{v}) {
  if v.n == 0 { v.n += 1 }
}
```

Fue lo primero que hubo que rehacer, y quedaban varios días de candados por delante.

## Qué es lo que se cierra

Si ahora había que escribirlo, había que saber qué se le pone entre los paréntesis. ¿La caja? ¿Lo que tiene adentro? Se fue una tarde entera en eso, y la respuesta estaba más abajo: un candado cuida un lugar de la memoria. Lo que viva en ese lugar, sea una caja, un número suelto o el campo de un struct, le da igual.

Además, cualquiera tenía que poder hacer un tipo que se bloquee. Con el `for` ya pasaba algo así: no sabe nada de listas, nada más busca si el tipo tiene `[iterator]`. Pues `lock` igual: si el tipo tiene `[lock]`, se puede bloquear, y ahí mismo dice qué lugares de la memoria hay que tomar.

```zr
pub Accounts.[lock](options: LockOptions): Result<ActiveLock> {
  return Lock:keys(@this.a, @this.b).lock(options)
}
```

Para ver si era cierto se intentó dibujar, en el propio lenguaje, el candado de una caja. Hicieron falta seis intentos. La prueba buena vino después, con una cola: cuatro tareas metiendo números, cuatro sacándolos. Los ochocientos salieron, y ninguno repetido.

## Entrar para nada

Una tarea que saca pedidos espera su turno, toma el candado, entra… y la lista está vacía. ¿Y ahora?

Tiene que soltar el candado, dormirse y volver cuando haya algo. El problema está entre soltar y dormirse. Si el pedido llega justo en ese momento, el aviso se pierde, y la tarea se duerme con un pedido esperándola.

Se probaron palabras nuevas, avisos a mano y varias formas más que parecían distintas y daban vueltas en el mismo sitio. Al final era una opción de la entrada:

```zr
order, err := lock(work.write:{v: w}, {
  entry: Async:until(() => w.pending.len() > 0)
}) {
  return w.pending.popStart()
}
```

Entrar cuando haya algo que hacer. Si no hay, suelta y se duerme en un solo paso. Y cada vez que alguien suelta el permiso de escritura, vuelve a revisar.

## El veneno

```zr
lock(accounts.write:{v}) {
  v.a -= 10
  check(v)
  v.b += 10
}
```

De la primera cuenta ya salieron los diez. A la segunda todavía no han llegado. Y justo ahí `check` lanza un fallo, de los que cortan el bloque. El candado se suelta, como debe ser, y entra la siguiente tarea. ¿Qué se encuentra? Dos cuentas a las que les faltan diez, y ni una pista de lo que pasó.

Rust llama a eso un candado envenenado, y desde ese momento quien intente tomarlo recibe un error. Es una buena protección, si uno sabe que existe. Al que no, un día le empiezan a fallar todos los candados y lo primero que piensa es que están malos.

Aquí se entra igual, y la marca queda puesta. Se puede preguntar por ella con `anyPoisoned()` y quitarla con `clearPoison()`, cuando las cuentas ya estén arregladas. El que prefiera el error lo pide con `{ poisoned: "error" }`.

## Dos tareas que se esperan

Una tarea ya tomó la cuenta A y le falta la B. Otra ya tomó la B y le falta la A. Cada una espera a que la otra suelte, ninguna suelta, y el programa se queda trabado.

La salida se copió de las bases de datos, que llevan décadas en eso. Cuando las esperas forman un círculo, a una le toca un error y las demás siguen. Buscar ese círculo cuesta, así que solo se busca cuando un candado lleva rato esperando. A cambio, un cruce llega como un error que se puede leer, en lugar de un programa que se quedó pegado y no dice por qué.
