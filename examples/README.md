# Probar zerulean

Desde la raíz, con `zer` instalado y Lima encendida, ejecuta un ejemplo o pásale datos por la entrada estándar.

```sh
zer run examples/basics/hello.zr
zer run examples/io/numbers.zr < examples/io/test/numbers.in
```

En el segundo programa, `12`, `ocho` y `-3` llegan en líneas separadas. El programa avisa de la línea que no pudo convertir y suma las otras dos.

```text
No es un número: ocho
Total: 9
```

## Programas de un archivo

| Tema en la definición | Programa | Qué muestra | Salida |
|---|---|---|---|
| [Un programa](../language/v0.md#1-un-programa) | [Saludo](basics/hello.zr) | Llamar a una función e interpolar texto. | [Ver](basics/test/hello.out) |
| [Control de flujo](../language/v0.md#4-decidir-y-repetir) | [Rangos](basics/ranges.zr) | Sumar hasta alcanzar un límite y salir con `break`. | [Ver](basics/test/ranges.out) |
| [Funciones](../language/v0.md#3-funciones) | [Horas y minutos](functions/returns.zr) | Recibir dos resultados de una llamada. | [Ver](functions/test/returns.out) |
| [Entrada estándar](../language/v0.md#1-un-programa) | [Numerar líneas](io/lines.zr) | Leer [ciudades](io/test/lines.in) hasta encontrar `nil`. | [Ver](io/test/lines.out) |
| [Conversiones](../language/v0.md#13-texto) | [Sumar números](io/numbers.zr) | Convertir [texto](io/test/numbers.in) con `as` y manejar el error. | [Ver](io/test/numbers.out) |
| [Arreglos](../language/v0.md#12-arreglos) | [Ofertas](arrays/pipeline.zr) | Filtrar precios y aplicar un descuento con `map`. | [Ver](arrays/test/pipeline.out) |
| [Arreglos](../language/v0.md#12-arreglos) | [Historial](arrays/stack.zr) | Volver por las páginas visitadas con `pop`. | [Ver](arrays/test/stack.out) |
| [Structs](../language/v0.md#5-structs-tuplas-y-espacios) | [Jugador](types/player.zr) | Combinar un substruct, un enum y un método que modifica el estado. | [Ver](types/test/player.out) |
| [Opcionales](../language/v0.md#7-valores-que-pueden-faltar) | [Direcciones](types/optionals.zr) | Leer la ciudad cuando la dirección puede faltar. | [Ver](types/test/optionals.out) |
| [Métodos](../language/v0.md#15-métodos-interfaces-y-extensiones) | [Pares genéricos](types/generics.zr) | Invertir los campos de un `Par<T>`. | [Ver](types/test/generics.out) |
| [Interfaces](../language/v0.md#15-métodos-interfaces-y-extensiones) | [Archivos y carpetas](types/interfaces.zr) | Usar una interfaz implícita con dos tipos. | [Ver](types/test/interfaces.out) |
| [Memoria](../language/v0.md#11-la-memoria) | [Préstamos](memory/borrow.zr) | Modificar el arreglo con `&` y luego leerlo. | [Ver](memory/test/borrow.out) |
| [Memoria](../language/v0.md#11-la-memoria) | [Copia](memory/clone.zr) | Ampliar una copia sin modificar el original. | [Ver](memory/test/clone.out) |
| [Concurrencia](../language/v0.md#17-concurrencia) | [Tareas](concurrency/tasks.zr) | Esperar dos resultados con `Async:all`. | [Ver](concurrency/test/tasks.out) |
| [Concurrencia](../language/v0.md#cancelar-una-tarea) | [Cancelar una espera](concurrency/cancel.zr) | Usar `CancelToken` y recuperar después el resultado de la tarea. | [Ver](concurrency/test/cancel.out) |
| [Concurrencia](../language/v0.md#17-concurrencia) | [Contador](concurrency/refs.zr) | Compartir un contador entre hilos con `ref` y `lock`. | [Ver](concurrency/test/refs.out) |
| [Concurrencia](../language/v0.md#17-concurrencia) | [Cola](concurrency/queue.zr) | Pasar números de unas tareas a otras y cerrar la cola al terminar. | [Ver](concurrency/test/queue.out) |

## Proyectos con bibliotecas de Rust

Cada proyecto declara sus dependencias en `zerulean.comp`. La [guía del adaptador](../language/rust-adapter.md) explica cómo prepararlas y qué respuestas esperar.

- [Archivos](projects/async-fs/main.zr) escribe y lee un archivo con Tokio.
- [Temporizadores](projects/async-sleep/main.zr) compara el orden de espera con el de finalización.
- [Cliente y servidor](projects/async-http/main.zr) hace una petición HTTP local.
- [Servidor web](projects/web/main.zr) atiende las rutas `/hola` y `/hora`.

## Cómo se valida un ejemplo

Puedes guardar un programa en `<tema>/<nombre>.zr` sin agregarle pruebas. Cada archivo `.out` en la subcarpeta `test/` registra un caso. La [prueba de ejemplos](../compiler/internal/driver/examples_test.go) compila el programa una vez y ejecuta cada caso por separado en Lima. Compara la salida completa, incluidos los saltos de línea, y comprueba que la salida de errores esté vacía.

Para un solo caso, usa `<nombre>.out`. Para agregar otros al mismo programa, usa `<nombre>.<caso>.out`. El primer punto separa el nombre del programa del caso. Un archivo `.in` con la misma base proporciona la entrada estándar. Si falta, el programa recibe una entrada vacía.

Por ejemplo, [numbers.zr](io/numbers.zr) se ejecuta cuatro veces.

| Caso | Entrada | Salida esperada |
| --- | --- | --- |
| Mezcla de números y texto | [numbers.in](io/test/numbers.in) | [numbers.out](io/test/numbers.out) |
| Suma con negativos | [numbers.balance.in](io/test/numbers.balance.in) | [numbers.balance.out](io/test/numbers.balance.out) |
| Sin datos | Vacía | [numbers.empty.out](io/test/numbers.empty.out) |
| Número fuera del rango de `i32` | [numbers.overflow.in](io/test/numbers.overflow.in) | [numbers.overflow.out](io/test/numbers.overflow.out) |

Desde la raíz, con Lima encendida, ejecuta los ejemplos y los proyectos con bibliotecas de Rust.

```sh
cd compiler
go test -count=1 -run '^TestExamples' ./internal/driver
```

Para repetir solo el caso de desbordamiento desde `compiler/`, usa
`go test -count=1 -run '^TestExamples$/^io$/^numbers[.]zr$/^overflow$' ./internal/driver`.

Los programas en `projects/` tienen pruebas de integración específicas. Por ejemplo, la prueba del servidor web hace peticiones a dos rutas y comprueba el código HTTP y el contenido de cada respuesta.
