# Las tareas

¿Qué tiene de especial la función `process` para poder correr en una tarea?

```zr
t := async process(data)
result, err := t.wait()
```

Nada. Es una función común y corriente. El `async` va ahí, donde se llama, y en otro lado se la puede llamar sin él.

En muchos lenguajes no es así. En cuanto una función tiene que esperar, hay que ponerle una marca, y a la que la llama también, y a la que llama a esa. Para cuando uno se da cuenta, medio programa anda marcado. Aquí decide quien llama. Hasta ahí, todo muy bonito.

## La lechuga

Había un programa pequeño que se quedaba pegado una de cada dos veces. Se entiende mejor en una cocina.

Cada hilo es un cocinero y cada tarea es un pedido. Un cocinero va por la mitad de una hamburguesa y le falta la lechuga, que está sin lavar. ¿A quién le toca lavarla? A él mismo.

Bueno, que deje la hamburguesa un momento, lave la lechuga y siga.

¿Y dónde la deja? En esa cocina no había mesa. El cocinero se quedaba con la hamburguesa en las manos, esperando a que se desocupara él mismo.

A algunas funciones les pasaba eso. Mientras esperaban, lo que llevaban hecho se quedaba en el hilo, y el hilo no tenía dónde ponerlo para atender otro pedido. Eran las funciones flecha, esas cortas que se escriben ahí mismo. Ahora tienen su mesa: guardan lo suyo aparte y el hilo queda libre. Y si a un hilo de verdad le toca quedarse esperando, deja de recibir pedidos y otro lo cubre.

El mismo programa corrió doscientas veces seguidas sin pegarse.

## La fila que faltaba

Después apareció una tarea que creó un dato que no debía salir de su hilo. Y se durmió. Una tarea que se duerme en un hilo puede despertar en otro, con todo y dato.

Se le podía dar un hilo propio, con `thread`. Pero si lo único que ocupa es quedarse en el mismo hilo, ¿para qué quiere uno para ella sola? Al ponerlo en una tabla se vio el hueco:

| | comparte el hilo | puede cambiar de hilo |
|---|---|---|
| `async` | sí | sí |
| `thread` | no | no |
| | sí | no |

A la fila sin nombre se le puso `fiber`, porque un hilo está hecho de fibras. Lo bonito es que por debajo ya casi estaba: cada hilo tenía su propia fila de tareas que no se mueven. Esa fila llevaba tiempo en uso, y lo que le faltaba era un nombre. El tipo que no debe moverse se marca con `#[sglthrd]`, y el compilador se encarga del resto.

## El reporte que nadie va a leer

Alguien pide un reporte que tarda diez segundos. A los dos cierra la pestaña. Quedan ocho segundos de trabajo que ya no le sirven a nadie.

¿Se corta y ya? Cortar de golpe es irse dejando la llave abierta. Cancelar aquí es avisar, y el que quiera enterarse recibe el aviso:

```zr
report(c: CancelToken): text {
  defer stdo.line("done")
  t := async fetchSales()
  sales, err := t.wait({ cancel: c })
  if err != nil { return "" }
  return build(sales)
}
```

Hay que seguirle la pista a la `c`. Se le pasó a `wait`, así que cuando llega el aviso `report` deja de esperar, corre su `defer` y sale. ¿Y `fetchSales`? Sigue trabajando, porque a esa nadie le avisó.

## El motor

Alguien tiene que repartir las tareas entre los hilos. En Rust casi todo el mundo usa Tokio, y por un tiempo el compilador también lo agarraba, si encontraba librerías de Rust en la computadora. El mismo programa podía comportarse distinto con solo cambiar de máquina, y nadie decía nada.

Ahora cada programa lleva su propio motor. Tokio entra cuando se importa una librería de Rust, o cuando se pide.

## Lo que falta

Las colas y los temas llegaron a funcionar en los primeros días, y las señales venían detrás, en una rama aparte. Se sacaron para que la primera versión fuera solo el núcleo. La idea es retomarlos con las referencias y los candados que hay ahora.

Mientras tanto, en [los ejemplos](../../../examples/concurrency/queue.zr) hay una cola hecha en el propio lenguaje.
