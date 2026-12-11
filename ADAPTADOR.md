# Bibliotecas de Rust en zerulean

[El ejemplo web](examples/web/main.zr) crea un `Router`, añade dos rutas con `route` y `get`, abre un `TcpListener` y entrega el listener y el router a `serve`. Los handlers `hola` y `hora`, las rutas y la dirección se escriben en zerulean.

## Ejecutar el ejemplo

Con Lima `zerulean` encendida, ejecuta estos comandos desde la raíz del repositorio.

```sh
scripts/vendor-deps.sh
go run ./cmd/zer run examples/web/main.zr
```

El script prepara las dependencias una vez y hay que repetirlo al cambiar los crates disponibles. El compilador lee la API y construye el binario dentro de Lima, sin red. El lector admite el formato 61 de rustdoc JSON que produce Rust 1.100.1. Se puede probar el servidor desde otra terminal.

```sh
limactl shell zerulean -- curl -sS http://127.0.0.1:3000/hola
# hola desde zerulean
limactl shell zerulean -- curl -sS http://127.0.0.1:3000/hora
# son las 12
```

## Cómo se forma una llamada

[El manifiesto del ejemplo](examples/web/zerulean.comp) declara las versiones de Cargo y las *features* necesarias. Para probar otro crate, decláralo también en las dependencias de `scripts/vendor-deps.sh` para incluir sus fuentes en el vendor.

El driver pide a Cargo el identificador del paquete resuelto y a rustdoc la API de esa versión. [El adaptador](internal/adapter/rust) sigue módulos y reexportaciones públicas, lee las firmas y examina los bloques `impl`. Un import de un tipo permite encontrar sus constructores y métodos inherentes. Zerulean conserva la identidad del tipo aunque se importe con otro nombre.

Para una función con una firma concreta como `strsim::jaro`, el adaptador puede emitir una función pequeña con parámetros de tipos conocidos. Para una llamada genérica emite la operación en el lugar donde se usa. Así Rust puede inferir los parámetros a partir de toda la expresión, incluso cuando un método consume el valor que devolvió el anterior.

En el ejemplo, el parámetro de `get` tiene una restricción de trait. El adaptador lee la relación entre ese trait y el futuro de su handler y envuelve la llamada a la función zerulean en una clausura que devuelve un futuro. `TcpListener::bind` es una `async fn`. En cambio, `serve` devuelve un tipo cuyo `impl IntoFuture` declara un `Output` de tipo `Result`. El puente espera ambos en el runtime Tokio multihilo y entrega el resultado a zerulean. [API publicada de Serve](https://docs.rs/axum/0.8.9/axum/serve/struct.Serve.html)

`zer check` verifica con rustc las obligaciones de los proyectos que usan crates. Si rustc rechaza una llamada, el driver utiliza los rangos del Rust generado para señalar el archivo y la expresión zerulean, incluso si hay varias llamadas en la misma línea. El editor puede usar una copia local de rustdoc para revisar las firmas sin iniciar Cargo.

## Decisiones provisionales

- **Declaración e importación.** Los crates se declaran en la sección YAML `rust:`, con una versión entre comillas o un mapa de versión y *features*. Cada paquete zerulean declara los crates que importa. Se usa `import { Router, serve } from "rust:axum"` en la raíz y `"rust:axum/routing"` para un submódulo. El import permite alias. El nombre del paquete se escribe como en Cargo y el nombre de biblioteca en el import conserva los guiones bajos de Rust.
- **Métodos y propiedad.** `Tipo:nombre(...)` llama a una función asociada y `valor.nombre(...)` llama a un método. Un receptor Rust `self` consume el valor, `&self` lo presta y `&mut self` pide acceso exclusivo conforme a las reglas existentes de zerulean. Los tipos nominales desconocidos se tratan como valores opacos. Sus campos y su representación pertenecen a la biblioteca.
- **Conversiones.** Los enteros, flotantes y booleanos conservan el tipo. `String` se mueve como texto propio. Un `&str` de entrada toma prestado el texto durante la llamada. Un `&str` devuelto se copia a un `text` propio. `()` se traduce a `void`, `Option<T>` a `T?` y `Result<T,E>` a un solo `Result<T>` de zerulean. Al fallar, el puente guarda el mensaje del error Rust. La identidad y los campos de `E` se pierden.
- **Genéricos y callbacks.** Rust comprueba los bounds usando los argumentos concretos. Cuando el argumento es una función zerulean, el puente puede formar una clausura que la llama. Si el bound requiere un futuro, o si la función zerulean espera, la clausura devuelve un futuro. Los requisitos concretos del crate, como `Send`, `Sync`, `Clone` y la duración de lo capturado, siguen vigentes.
- **Espera.** Una `async fn`, un retorno `impl Future<Output = T>` o un tipo con una implementación reconocida de `IntoFuture` se espera como parte de la llamada. La espera se propaga a quien la llama por las reglas de zerulean. Para lanzar una tarea independiente se usa el `async` habitual del lenguaje.

## Límites

Esta versión cubre funciones libres públicas y métodos inherentes seguros cuyas firmas se pueden representar. Los métodos de extensión de traits arbitrarios, los macros, las funciones variádicas externas, las implementaciones especializadas ambiguas y los préstamos de retorno sobre datos opacos necesitan más trabajo. Para resolver un tipo asociado o un alias, el documento de rustdoc debe proporcionar suficiente información sobre él.

El nombre de la biblioteca debe coincidir con el del paquete Cargo después de convertir los guiones en guiones bajos. Quedan pendientes los paquetes que eligen otro nombre en `[lib].name`. Los callbacks pueden capturar valores propios que permitan llamadas repetidas. Las capturas con préstamo exclusivo y las clausuras que consumen su captura en la primera llamada quedan pendientes.

El ejemplo solo recibe peticiones GET sin datos de entrada. Para escribir en zerulean un handler que reciba `Query<T>`, `Path<T>` o `Json<T>`, habría que representar el extractor en la firma del callback, definir cómo se construye o deserializa `T` y acordar cómo se comunican sus errores. La generación de código al estilo de serde y el acceso desde zerulean a esos datos quedan pendientes.

## Pruebas

Los goldens de `strsim::jaro` y `tokio::task::yield_now` comparan el Rust emitido. Las pruebas de la demo y de ubicación de errores usan extractos de los documentos publicados, incluidos los `impl`, los bounds y el `Output` de `IntoFuture`. [Rustdoc JSON de strsim](https://docs.rs/crate/strsim/0.11.1/json/61), [de Tokio](https://docs.rs/crate/tokio/1.54.1/json/61) y [de axum](https://docs.rs/crate/axum/0.8.9/json/61).

Con el vendor preparado y el puerto 3000 de Lima disponible, estas pruebas compilan la demo, hacen las dos peticiones y verifican también que `get(12345)` produzca un error en la línea zerulean correspondiente.

```sh
go test ./internal/driver -run '^TestRustAdapter' -count=1
go test ./...
```
