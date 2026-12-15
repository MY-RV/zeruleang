# Bibliotecas de Rust en zerulean

[El ejemplo web](../examples/projects/web/main.zr) crea un `Router`, añade dos rutas con `route` y `get`, abre un `TcpListener` y entrega el listener y el router a `serve`. Los handlers `hola` y `hora`, las rutas y la dirección se escriben en zerulean.

## Ejecutar el ejemplo

Con Lima `zerulean` encendida, ejecuta estos comandos desde la raíz del repositorio.

```sh
tools/lima/vendor-deps.sh
cd compiler
go run ./cmd/zer run ../examples/projects/web/main.zr
```

El script prepara las dependencias y la API de `core` dentro de Lima. Si ya tienes reqwest en el vendor, vuelve a ejecutar el script una vez para preparar también `core`. Cuando el toolchain carece de su JSON, el script obtiene `rust-src` y genera el documento con el rustdoc de esa misma revisión. Las compilaciones siguientes funcionan sin red. El lector admite el formato 61 que produce Rust 1.100.1. Se puede probar el servidor desde otra terminal.

```sh
limactl shell zerulean -- curl -sS http://127.0.0.1:3000/hola
# hola desde zerulean
limactl shell zerulean -- curl -sS http://127.0.0.1:3000/hora
# son las 12
```

## Tres ejemplos asíncronos

| Programa | Qué comprueba | Salida por línea |
| --- | --- | --- |
| [async-fs](../examples/projects/async-fs/main.zr) | Tokio escribe y lee un archivo en el directorio de ejecución. Una segunda lectura comprueba el error de archivo ausente. | `hola desde un archivo`, `true` |
| [async-sleep](../examples/projects/async-sleep/main.zr) | Tres tareas esperan temporizadores. Después, `Async:race` devuelve la primera de otras dos tareas. | `rápida media lenta`, `ganó b` |
| [async-http](../examples/projects/async-http/main.zr) | Una tarea sirve la ruta de axum en el puerto 3001. El cliente reqwest pide esa ruta y espera el cuerpo con `respuesta.text()`. | `el cliente recibió: hola desde zerulean` |

Desde `compiler/`, `go run ./cmd/zer run ../examples/projects/async-http/main.zr` ejecuta tanto el servidor como el cliente en Lima.

## Cómo se forma una llamada

[El manifiesto del ejemplo](../examples/projects/web/zerulean.comp) declara las versiones de Cargo y las *features* necesarias. Para probar otro crate, decláralo también en las dependencias de `tools/lima/vendor-deps.sh` para incluir sus fuentes en el vendor.

El driver pide a Cargo el identificador del paquete resuelto y a rustdoc la API de esa versión. [El adaptador](../compiler/internal/adapter/rust) sigue módulos y reexportaciones públicas, lee las firmas y examina los bloques `impl`. Un import de un tipo permite encontrar sus constructores y métodos inherentes. Zerulean conserva la identidad del tipo aunque se importe con otro nombre.

Una reexportación puede contener solo la ruta del tipo. Por ejemplo, Tokio publica `Duration`, pero los parámetros y el retorno de `from_millis` están en el documento de `core`. El adaptador consulta allí la firma y emite la llamada por la ruta pública de Tokio. Para esperar un valor como `Sleep`, lee el `Output` de la implementación de `Future` del propio tipo. La implementación general de `IntoFuture` que rustdoc enumera para todos los futuros delega en ese mismo `Output`.

Para una función con una firma concreta como `strsim::jaro`, el adaptador puede emitir una función pequeña con parámetros de tipos conocidos. Para una llamada genérica emite la operación en el lugar donde se usa. Así Rust puede inferir los parámetros a partir de toda la expresión, incluso cuando un método consume el valor que devolvió el anterior.

En el ejemplo, el parámetro de `get` tiene una restricción de trait. El adaptador lee la relación entre ese trait y el futuro de su handler y envuelve la llamada a la función zerulean en una clausura que devuelve un futuro. `TcpListener::bind` es una `async fn`. En cambio, `serve` devuelve un tipo cuyo `impl IntoFuture` declara un `Output` de tipo `Result`. El puente espera ambos en el runtime Tokio multihilo y entrega el resultado a zerulean. [API publicada de Serve](https://docs.rs/axum/0.8.9/axum/serve/struct.Serve.html)

`zer check` verifica con rustc las obligaciones de los proyectos que usan crates. Si rustc rechaza una llamada, el driver utiliza los rangos del Rust generado para señalar el archivo y la expresión zerulean, incluso si hay varias llamadas en la misma línea. El editor puede usar una copia local de rustdoc para revisar las firmas sin iniciar Cargo.

## Decidido por Minor

- **Importar de un crate (12 dic):** `import { Router } from "rust:axum"` y `"rust:axum/routing"` para un submódulo. El prefijo `rust:` es para que no se confunda con un módulo de zerulean.
- **Errores (12 dic):** el error de Rust se transforma en el `error` de zerulean, como un parse. El original no se guarda.
- **Sin ABI (12 dic):** el puente con Rust no pasa por una ABI. Como zerulean compila a Rust, el adaptador lee la descripción publicada del crate y el compilador escribe llamadas de Rust normales; quien escribe zerulean no ve el puente. Más adelante, con LLVM, probablemente se use una ABI, pero con los lenguajes compilados se busca un puente directo como este.
- **Entra en v0 (12 dic):** el adaptador queda listo en v0 para que funcione de forma transparente.

## Decisiones provisionales

- **Declaración e importación.** Los crates se declaran en la sección YAML `rust:`, con una versión entre comillas o un mapa con `version`, `features`, `default-features` y `optional`. Las dos últimas claves aceptan `true` o `false`. Por ejemplo, `reqwest: { version: "0.12", default-features: false, features: [rustls-tls] }`. Cada paquete zerulean declara los crates que importa. Se usa `import { Router, serve } from "rust:axum"` en la raíz y `"rust:axum/routing"` para un submódulo. El import permite alias. El nombre del paquete se escribe como en Cargo y el nombre de biblioteca en el import conserva los guiones bajos de Rust.
- **Dependencias opcionales.** Importar un crate opcional lo activa en el proyecto Cargo generado. El runtime también puede activar Tokio. Si varios paquetes zerulean declaran el mismo crate, se combinan sus *features*. Basta que uno pida las predeterminadas para activarlas, y basta que uno marque el crate como obligatorio para incluirlo.
- **Métodos y propiedad.** `Tipo:nombre(...)` llama a una función asociada y `valor.nombre(...)` llama a un método. Un receptor Rust `self` consume el valor, `&self` lo presta y `&mut self` pide acceso exclusivo conforme a las reglas existentes de zerulean. Los tipos nominales desconocidos se tratan como valores opacos. Sus campos y su representación pertenecen a la biblioteca.
- **Conversiones.** Los enteros, flotantes y booleanos conservan el tipo. `String` se mueve como texto propio. Un `&str` de entrada toma prestado el texto durante la llamada. Un `&str` devuelto se copia a un `text` propio. `()` se traduce a `void`, `Option<T>` a `T?` y `Result<T,E>` a un solo `Result<T>` de zerulean. Al fallar, el puente guarda el mensaje del error Rust. La identidad y los campos de `E` se pierden.
- **Genéricos y callbacks.** Rust comprueba los bounds usando los argumentos concretos. Cuando el argumento es una función zerulean, el puente puede formar una clausura que la llama. Si el bound requiere un futuro, o si la función zerulean espera, la clausura devuelve un futuro. Los requisitos concretos del crate, como `Send`, `Sync`, `Clone` y la duración de lo capturado, siguen vigentes.
- **Espera.** Una `async fn`, un retorno `impl Future<Output = T>` o un tipo con una implementación reconocida de `IntoFuture` se espera como parte de la llamada. La espera se propaga a quien la llama por las reglas de zerulean. Para lanzar una tarea independiente se usa el `async` habitual del lenguaje.

## Límites

Esta versión cubre funciones libres públicas y métodos inherentes seguros cuyas firmas se pueden representar. Los métodos de extensión de traits arbitrarios, los macros, las funciones variádicas externas, las implementaciones especializadas ambiguas y los préstamos de retorno sobre datos opacos necesitan más trabajo. Para resolver un tipo asociado o un alias, el documento de rustdoc debe proporcionar suficiente información sobre él.

El nombre de la biblioteca debe coincidir con el del paquete Cargo después de convertir los guiones en guiones bajos. Quedan pendientes los paquetes que eligen otro nombre en `[lib].name`. Los callbacks pueden capturar valores propios que permitan llamadas repetidas. Las capturas con préstamo exclusivo y las clausuras que consumen su captura en la primera llamada quedan pendientes.

El ejemplo solo recibe peticiones GET sin datos de entrada. Para escribir en zerulean un handler que reciba `Query<T>`, `Path<T>` o `Json<T>`, habría que representar el extractor en la firma del callback, definir cómo se construye o deserializa `T` y acordar cómo se comunican sus errores. La generación de código al estilo de serde y el acceso desde zerulean a esos datos quedan pendientes.

## Pruebas

Los goldens de `strsim::jaro` y `tokio::task::yield_now` comparan el Rust emitido. Las pruebas de emisión y de ubicación de errores usan extractos de los documentos publicados, incluidos los `impl`, los bounds y el `Output` de `IntoFuture`. [Rustdoc JSON de strsim](https://docs.rs/crate/strsim/0.11.1/json/61), [de Tokio](https://docs.rs/crate/tokio/1.54.1/json/61) y [de axum](https://docs.rs/crate/axum/0.8.9/json/61).

Las pruebas del compilador usan un [proyecto de axum](../compiler/internal/driver/testdata/rust/axum/) propio para comprobar la emisión de dos rutas y el diagnóstico de `get(12345)`. Las [pruebas de los ejemplos](../compiler/internal/driver/examples_test.go) comprueban por separado las salidas de los tres programas asíncronos y las respuestas del servidor web.

Con el vendor preparado, Lima encendida y los puertos 3000 y 3001 disponibles en la VM, ejecuta desde la raíz la prueba del adaptador y luego la de los proyectos.

```sh
cd compiler
go test ./internal/driver -run '^TestRustAdapter' -count=1
go test -tags examples -count=1 -run '^TestExamples(Async|Web)$' ./internal/driver
```
