# Los puentes

Un lenguaje nuevo empieza sin librerías. ¿Un servidor web? Hay que escribirlo desde cero. ¿Una base de datos? También. La otra opción es pedir prestado, y como este lenguaje se convierte en Rust, había de dónde.

## Demasiado fácil

El 11 de diciembre se dejó el encargo: un servidor web, con las respuestas escritas aquí y una librería de Rust por debajo. Al cuarto de hora ya había algo. Demasiado fácil.

Y sí. El ejemplo usaba una función que la librería no tiene, y para que calzara había que ponerle piezas a mano, hechas para ese programa y para ningún otro. Con la siguiente librería habría que empezar de nuevo.

Se descartó completo, y en su lugar quedó una regla: ni una línea escrita para una librería en particular. El puente lee la descripción que trae la librería y con eso arma las llamadas. Si sirve para una, que sirva para la que sigue.

A las cinco y media de esa misma tarde, el servidor contestó:

```zr
import { Router, serve } from "rust:axum"
import { get } from "rust:axum/routing"
import { TcpListener } from "rust:tokio/net"

hello(): text => "hola"

main() {
  app := Router:new().route("/hola", get(hello))
  listener, err := TcpListener:bind("127.0.0.1:3000")
  if err != nil { raise err }
  _, serveErr := serve(listener, app)
  if serveErr != nil { raise serveErr }
}
```

Dijo «hola». Fue de los mejores días.

## Sin pasar por la aduana

Cuando dos lenguajes compilados se hablan, por lo general hay una aduana en medio. Se llama ABI. Todo lo que cruza se declara en tipos muy simples, y lo que no calza en el formulario se queda del otro lado.

Con Rust no hizo falta hacer esa fila. El compilador escribe las llamadas en Rust, como las escribiría una persona, así que un texto cruza como texto y un error llega como error.

## Cada seis semanas

Todo funcionaba. Hasta que se revisó cada cuánto sale una versión de Rust: seis semanas. Y el puente solo sabía leer el formato de la que había ese día.

O sea que a cualquiera que actualizara Rust al mes siguiente se le iban a romper los `import` sin haber tocado una letra. Ahora, si el Rust instalado escribe otro formato, se usa una versión conocida para leer la librería, y nada más para eso. Se compila con la que ya estaba.

## Seis por siete

Con C sí hay aduana, y alguien tiene que llenar los formularios: la firma de cada función, una por una. La primera idea era copiarlas a mano, con una palabra nueva, `extern`. Daba pereza de solo pensarlo.

Resulta que ya estaban escritas. Las librerías de C suelen traer una cabecera, un archivo con todas sus firmas, y hay herramientas que la leen. La palabra nueva se fue sin estrenarse, y usar C se parece a usar cualquier otra cosa:

```zr
import { sqlite3_libversion_number } from "c:sqlite3"
```

Esa función solo dice qué versión de SQLite hay. El 21 de diciembre se trajeron por el mismo puente las que abren una base de datos, y se le hizo la primera consulta. Se le preguntó cuánto es seis por siete.

Contestó 42.
