# Defaults: lo que se eligió siguiendo al referente

Regla en `decisions.md` → "Lo no decidido: como el referente". Nada de esto se preguntó:
se copió de Rust (semántica) o TS/Go (sintaxis). **Minor veta lo que no le guste**; lo vetado
sale de aquí y pasa a `open-questions.md`.

Formato: regla · referente · ejemplo corto.

## Strings

- Recortar un string es por **bytes**; cortar a mitad de un carácter se detiene (limitación). · Rust `&s[a..b]`
- Interpolación `"{expr}"`; `{{` y `}}` escriben llaves literales. · Rust `format!`

## Arrays

- `.len` es una propiedad de tipo `i32`, sin paréntesis. · Java/C# (Rust usa `usize`)
- Guardar o entregar un elemento no copiable de un array (o uno de sus campos) lo clona;
  leerlo no lo mueve. · Rust `Clone`, regla de vistas de zerulean
- `&[T]` presta el array completo de forma exclusiva y permite `push`; `[T]` solo presta
  una vista de lectura y `*[T]` entrega el valor. · Rust `&mut Vec<T>` / `&[T]` / `Vec<T>`
- El método para agregar un elemento se llama `push`. · TS/Rust
- En `for i, v in xs`, el índice `i` es `i32`. · Sintaxis de Go; tipo como Java/C#
- Los índices se evalúan en orden; `=` evalúa primero el valor, `+=` primero el destino,
  y `push` primero el receptor. · Rust

## Flujo

- ~~`if` usado como valor sin `else` no compila~~ → reemplazado por "Valor de un bloque: `T` o `T?`" (decisions.md, 2026-12-08).
- `a ?? b`: si `a` es nil, usa `b` (nil-coalescing). · TS, C#, Swift
- Un literal de struct en la cabeza de un `for`/`if` va entre paréntesis. · Rust
  `if x == (Point { x: 1, y: 2 }) { }`
- `raise` no devuelve (tipo *never*): sirve en cualquier rama que espera un valor. · Rust `!`

## Números

- Un entero sirve donde se espera decimal: `x: f64 = 1`. · Go, Swift (Rust no)
- División entera trunca; `%` toma el signo del dividendo. · Rust, Go
- `-` sobre un sin signo (`u8`…) no compila. · Rust

## Variables y parámetros

- Los parámetros no se reasignan (son préstamos). · Rust
- `for _ in 0..3 { }`: `_` descarta la variable del for. · Rust, Go
- Mover un string adentro de un `for` (declarado afuera) no compila: la vuelta siguiente
  ya no lo tiene; `clone` o reasignar. · Rust
- En `a, _ := f()` y `a, _ = f()`, `_` descarta ese componente y no declara una variable;
  `_nombre` conserva el valor y admite otra declaración. · Rust / Go (descarte), regla de zerulean (`_nombre`)

## Opcionales y errores

- Una condición `bool?` es verdadera solo con `true` presente; `nil` y `false` son falsy.
  Para los demás `T?`, la condición solo prueba presencia. · Decisiones de zerulean; Rust `Some(true)`
- Un campo `n?: T` puede omitirse del literal y empieza en `nil`; un campo `n: T?` sigue
  siendo requerido. · TS (campo opcional), Rust `Option::None`
- Los campos no copiables de un payload opcional se entregan como copias de una vista;
  entregar el payload completo sí mueve el opcional local. · Rust `Option::as_ref` y `Clone`
- Imprimir o interpolar un `T?` muestra su valor presente o el texto `nil`, sin moverlo.
  · Rust `Option::as_ref` y `Display`; nombre del vacío de Go / zerulean
- Una asignación de tupla evalúa el retorno una sola vez y promueve cada componente `T`
  que tenga destino `T?`. · Rust (evaluación de tuplas), TS (asignabilidad opcional)
- `error(mensaje)` toma prestado el string y guarda una copia; el mensaje original sigue
  disponible. · Parámetros prestados de zerulean, Rust `String::from`

## Strings (operadores)

- `a + b` concatena strings (crea uno nuevo). · TS, Go
- `<` `>` en strings comparan por bytes (orden lexicográfico). · Rust, Go

## Sintaxis

- `elif` / `else` pueden ir en la línea siguiente al `}`. · TS (Go no)
- Fin de línea termina el statement (como Go); `;` también. · Go

## Structs

- Struct chico = todos sus campos primitivos sin `string`, u opcionales de esos tipos;
  se copia al asignar o entregar. · Rust `Copy`
- Los demás structs poseen sus campos; `clone` copia el contenido completo. · Rust `Clone`
- Los campos `string` se guardan como valores propios; un literal o préstamo se convierte al guardar. · Rust `String`
- Los parámetros de string, array y struct sin marca prestan; `&T` presta exclusivo y `*T` entrega el valor. · Rust `&T` / `&mut T` / `T`
- Mover un campo propio deja un hueco; reasignarlo lo rellena. Los campos fijos o prestados se clonan al entregar. · Rust (regla de copias de zerulean)
- Los ciclos de campos por valor no compilan: el tipo necesita tamaño finito. · Rust
- Un opcional no rompe un ciclo de campos por valor; un array sí aporta indirección.
  · Rust `Option<T>` / `Vec<T>`
- Métodos y funciones asociadas de un mismo tipo comparten nombres; no se sobrecargan. · Rust `impl`
- Una llamada puede prestar campos distintos; los préstamos exclusivos de rutas solapadas no se combinan. · Rust

- Llamar un método sobre un struct con un campo movido (hueco) no compila. · Rust

## Compilador (slice 1)

- `zer build archivo.zr` genera un proyecto cargo en `.zer/` y lo compila. · Go `go build`
- `zer run archivo.zr` compila y corre. · `go run` / `cargo run`
- `zer emit archivo.zr` imprime el Rust generado (para depurar).

## Spaces y bloques

- Los argumentos de space y los campos de un retorno de space se evalúan en el orden
  de su firma, después de asociarlos por nombre. Un space local inferido se inicializa
  en el orden escrito. · Rust (argumentos y componentes de tupla de izquierda a derecha),
  aplicado al aplanado de zerulean
- Los defaults se comprueban aunque ninguna llamada los omita; se ejecutan una vez
  por campo omitido y llamada. Sus nombres se resuelven en el módulo de la declaración,
  sin capturar locales de quien llama. Referirse a otros parámetros todavía no está
  soportado. · TS (scope léxico de los defaults), limitado al módulo en este slice
- `campo?: T` puede omitirse y recibe `nil`; `campo: T?` sigue siendo requerido.
  · TS (propiedad opcional), Rust `Option::None`
- `{ b, a } := space` asocia por nombre, permite un subconjunto y descarta los demás
  componentes. `{ b, a } = space` reasigna los destinos existentes. · TS (destructuring
  por nombre), Rust (evaluación única y descarte)
- Un space local posee variables independientes; guardarlo mueve sus campos propios,
  y reasignarlo exige la misma forma. Sus campos también pueden reasignarse.
  · Rust (movimientos y asignación de variables)
- Omitir un campo con default u opcional que pide `&T` crea un temporal mutable para
  esa llamada; `clone space` copia cada campo. · Rust (préstamos de temporales y `Clone`)
- En una función con retorno declarado de space, `return { a: valor }` construye ese
  space; un bloque con statements conserva su propio `return`. En otros valores sueltos,
  un space se escribe `({ a: valor })`. · TS (literal contextual y paréntesis para separar
  objetos de bloques), con la regla de posición de zerulean

## Enums y switch

- Los casos y datos de un enum son constantes: literales, spaces, arrays y otros casos;
  no ejecutan llamadas al declararse. · Rust (constantes)
- `fromValue` devuelve el primer caso declarado cuando varios tienen el mismo valor;
  los fallos de `fromKey` / `fromValue` devuelven solo el error. · Rust (primera coincidencia)
- Los datos extraídos con `caso()` son valores independientes; modificar sus campos no
  cambia la tabla del enum. · Rust (valores propios)
- Las claves de `switch` son literales o casos del mismo tipo que el sujeto; no hay
  fallthrough entre ramas. `else` puede aparecer en cualquier posición. · Rust `match`, Go `switch`
- Un `switch` sentencia de enteros o strings sin `else` no hace nada si ninguna clave
  coincide; como valor, cualquier caso sin cubrir produce nil. Las sentencias de enum,
  unión o bool conservan su comprobación de exhaustividad. · Go `switch`, inferencia de
  bloques decidida por zerulean
- `f(): T => expr` devuelve la expresión; `f() => expr` ejecuta una expresión sin valor.
  `=> { … }` conserva los `return` explícitos del cuerpo normal. · TS (arrows), Rust (retorno tipado)

## Módulos y visibilidad

- La entrada ocupa el módulo raíz del crate; cada dependencia se emite como un módulo
  inline con nombre derivado de su ruta y sufijo si choca. · Rust `mod` / `use crate::…`

- Un archivo es un módulo; los imports nombrados usan rutas relativas al archivo importador,
  con `.zr` implícito, y admiten subdirectorios y alias `as`. · JS / TS
- Los imports se resuelven antes de revisar cuerpos: admiten ciclos y cada archivo se carga
  una sola vez, incluso con rutas equivalentes. Solo el archivo de entrada debe declarar `main()`.
  · Rust (resolución independiente del orden), JS (módulos)
- La marca de visibilidad es la exportación: sin marca equivale a `loc` (solo este archivo),
  `itn` permite importar desde el proyecto y `pub` también desde otros proyectos; por ahora
  `pub` se comporta como `itn`. `export` responde «todavía no». · Rust (privado por defecto),
  tabla de visibilidad de zerulean
- Campos y métodos sin marca heredan la visibilidad de su tipo (struct o enum). `prv` se admite solo en
  campos y métodos y permite acceso únicamente desde los métodos del mismo tipo, incluidas
  sus funciones asociadas. · TS (herencia de visibilidad elegida), tabla de zerulean
- Construir un struct exige acceso a todos sus campos, incluso los opcionales omitidos;
  si un campo no es accesible, se usa una función asociada del tipo. · Rust
- Las firmas importadas y los tipos de campos usados desde otro archivo no pueden exponer
  tipos `loc`, tampoco dentro de arrays, opcionales o tuplas; se marca el tipo `itn` o `pub`.
  · Rust (privacidad de tipos)
- Los nombres importados cuentan como nombres del módulo, incluidos los alias y los nombres
  que empiezan con `_`; ante un choque se renombra el import con `as`. · Regla de zerulean / JS
- El alias `_` descarta el nombre importado: carga y valida la declaración, pero no crea
  un nombre que pueda usarse o taparse. Se puede repetir. · Rust `use item as _`
- Los imports no reexportan automáticamente sus nombres; solo se importan declaraciones
  propias del archivo destino. Los métodos viajan con la identidad del tipo importado.
  · JS (reexportación explícita), Rust (métodos inherentes)
- Las rutas `zr:…` responden «todavía no»; la biblioteca estándar queda pendiente.
  Los métodos de tipos ajenos se cargan exclusivamente con `extend`. · Decisiones de zerulean

- `type Nombre = { … }` sigue las mismas marcas de visibilidad e imports que las demás
  declaraciones; importar su nombre no crea un valor en ejecución. Los tipos de sus campos
  conservan el módulo donde se declaró la forma, también al importarla con alias.
  · TS (declaraciones de tipo y scope léxico), privacidad de tipos de Rust
- Los defaults de una forma importada conservan acceso al módulo de origen: una llamada
  omitida puede ejecutar helpers `loc` de ese módulo sin exponerlos en zerulean. Los bloques
  y las ramas de switch con valor usan el scope de `return` más cercano.
  · TS (scope léxico), decisiones de scopes de zerulean

## Salidas, limitaciones y limpieza

- Los nombres de scope son léxicos, no se repiten mientras el anterior siga activo y no
  cruzan una función. Los destinos de `return#` usados como sentencia no aceptan valor.
  · Rust (labels y bloques con valor), con la anatomía de zerulean
- `break` en un `switch` o `for` usado como valor produce nil; un tipo escrito no opcional
  rechaza ese camino. Para salir de un `for` exterior se usa su etiqueta.
  · Inferencia de bloques de zerulean, etiquetas de Rust
- `?.` evalúa cada receptor una vez, conserva su dueño y propaga `nil` por los campos
  siguientes de la cadena; los paréntesis cortan esa propagación. Un campo ya opcional
  se aplana a un solo `?`. · TS (cadenas y paréntesis), Kotlin (opcionales aplanados)
- El cuerpo de `rescue` ve el scope anterior al cuerpo protegido, además del error;
  no ve locales que podrían no haberse inicializado. Redisparar en el handler alcanza
  el rescue exterior. · Rust (scope de closures), Go (`recover`)
- `checked` convierte solo limitaciones originadas en su body, incluidos `raise`, índices
  y limpieza local; no convierte las de funciones llamadas por ese body. `checked f()`
  aplica esto al propio cuerpo de `f`; `checked { return f() }` lo aplica solo a sus llaves.
  Si el body puede terminar sin valor o devolver nil, el éxito puede ser `(nil, nil)`;
  el narrowing de pareja solo se acredita cuando cada salida entrega exactamente uno.
  · C# (comprobación léxica), inferencia y contrato de pareja de zerulean
- Un `defer` toma vistas de las variables que viven hasta su destino: observa su valor
  al salir y entrega copias si el cuerpo consume un valor dueño. Las capturas cuya
  vida termina antes del destino se entregan al registrar el defer; si eran préstamos,
  se copian. · Rust (vistas, `Clone` y capturas por valor), aplicado a scopes de zerulean
- Una captura viva no puede moverse mientras haya limpieza pendiente; se usa `clone`.
  Los opcionales mutables se revisan dentro del defer, y sus hechos de narrowing se
  invalidan al registrar y ejecutar la limpieza. · Rust (préstamos), Kotlin (estabilidad
  para narrowing)
- Los `defer` locales pueden anidarse; una etiqueta de limpieza no cruza el cuerpo de
  otro defer. Si varios fallan, se ejecutan todos en LIFO: durante un fallo original se
  conserva ese fallo; en una salida normal se propaga el último fallo ejecutado.
  · Rust (límites de closures), Go (limpieza durante unwinding)

## Uniones e interfaces

- Una unión no agrega identidad: aliases y uniones inline con el mismo conjunto de
  miembros son intercambiables, sin importar el orden ni los duplicados; un tipo completo
  incluye sus propios literales. · TS (uniones estructurales)
- Una unión se amplía a otra que contiene todos sus casos; no se estrecha sin un `switch`.
  Un entero sin sufijo toma el tipo del literal coincidente, o de un miembro entero en
  cuyo rango quepa. · TS (subconjuntos), contexto numérico de Go
- `as` valida el resultado de las operaciones aritméticas antes de las comparaciones;
  el input se evalúa una sola vez y se presta durante la validación. · TS (precedencia),
  Rust (evaluación y préstamos)
- `c: Circle => …` liga el payload de una rama tipada de `switch`; el nombre solo existe
  en esa rama y presta el valor, sin mover el sujeto. · Ejemplo provisional de zerulean,
  Rust `match` sobre un préstamo
- Las claves literales sobre un miembro de tipo completo comparan su valor; no cubren
  todo ese tipo para exhaustividad. Se agrega `n: Tipo => …` o `else`. · Rust (patrones y guards)
- Las uniones literales admiten strings, enteros con signo/sufijo y bool; conservan la
  representación y los límites del primitivo. `s as Kind` devuelve `Kind?, error?`, con
  exactamente un componente presente, igual que la validación de enums. · TS (sintaxis),
  contrato de errores y narrowing de zerulean
- Los parámetros prestados de interface conservan despacho estático al recibir un tipo
  concreto; campos, retornos y arrays poseen un valor borrado con despacho dinámico.
  `clone` copia el valor concreto completo. · Decisión de despacho de zerulean, Rust (traits)
- `Self` en una firma de interface se sustituye por el tipo concreto que la cumple, también
  dentro de arrays y opcionales. Los métodos que necesitan `Self` se llaman con un tipo
  concreto mediante despacho estático; llamar esos métodos sobre valores borrados todavía
  responde «todavía no». · Rust (compatibilidad de objetos de trait)
- En una llamada estática a un método de interface con parámetro `Self`, pasar el mismo
  receptor conserva la prueba del tipo concreto; combinar dos receptores borrados exige
  una prueba que todavía no está implementada. · Rust (identidad de `Self`)
- Al pasar `Self?` o `[Self]` a un método estático, `nil` y los literales construidos con
  el mismo receptor (también `clone receptor`) conservan la prueba del tipo concreto.
  Los elementos que necesitan propiedad y `*Self` copian el receptor prestado antes de
  entregarlo; un `Self` prestado directo no copia. · Rust (`Self`, préstamos y `Clone`),
  regla de copias de vistas de zerulean


## Genéricos y contratos del preludio

- Los tipos se escriben con `<T>`; las constraints múltiples se unen con `+`. Se infieren
  desde el retorno esperado, los argumentos tipados y después los literales; un contrato
  `Iterator<T>` / `Iterable<T>` también permite inferir su elemento. Si falta información,
  se exigen argumentos explícitos. · TS (sintaxis), Rust (inferencia y límites)
- Los contratos internos son `Equatable` (`==`), `Ordered` (`<` y derivados) y `Stringable`
  (`[string]`), además de `Iterator<T>` / `Iterable<T>`. Los primitivos satisfacen los
  contratos de sus operadores; los structs deben aportar el protocolo visible.
  Las interfaces del usuario también sirven como constraints. · Rust (trait bounds)
- `Ordered` incluye igualdad en el contrato genérico. Cuando solo existe `[<]`, el soporte
  de orden usa igualdad inducida: `!(a < b) && !(b < a)`; eso no habilita `a == b` sobre
  el tipo concreto sin `[==]`. · Rust (`PartialOrd: PartialEq`), limitado al contrato interno
- Un parámetro genérico sin marca presta una vista de `T`; devolverla o guardarla copia
  su contenido, igual que los demás préstamos de zerulean. Las instancias de structs con campos
  primitivos copiables se copian; con strings u otros campos propios, se mueven.
  Los tipos genéricos se conservan en la salida, con límites para las copias. · Rust (`Clone`, `Copy`)
- `Self` en un método significa el tipo receptor completo, incluidos sus argumentos.
  Los parámetros del receptor se declaran en el struct; especializar métodos solamente
  para argumentos concretos todavía no está soportado. · Rust (`Self`, `impl<T>`)
- Un parámetro de struct debe aparecer en sus campos. La recursión genérica que cambia
  argumentos en cada nivel todavía no está soportada. · Rust (parámetros usados y tamaño finito)

## Protocolos y extensiones

- Los operadores evalúan sus operandos una sola vez, de izquierda a derecha; `>` / `<=`
  conservan ese orden aunque inviertan el receptor de `[<]`. `+=` y los demás compuestos
  llaman al operador base y guardan el resultado, también en campos y elementos de arrays.
  · Rust (evaluación y operadores), fórmulas decididas de zerulean
- Los protocolos de comparación reciben el otro valor por lectura. Los demás operadores
  respetan las marcas de sus parámetros. Los unarios y binarios `[-]` se distinguen por
  el número de parámetros. `!` sobre enteros complementa los bits. · Rust
- `[[]]` es un getter con uno o varios argumentos y retorno por valor; asignar a ese índice
  todavía no está soportado. `[[]]` y `[call]` se bajan a llamadas estáticas propias;
  los demás protocolos usan los traits correspondientes del backend. · Decisiones de zerulean,
  Rust (getter y llamadas tipadas)
- Un tipo con `[dispose]` no se copia implícitamente; mover uno de sus campos, aun dentro
  de otro struct, no compila: se usa `clone` para conservar el valor completo hasta el cierre.
  · Rust (`Drop`)
- `[dispose]` en un enum todavía no está soportado; los enums conservan su contrato de copia.
  · Rust (incompatibilidad entre `Drop` y `Copy`)
- Un `next(): T?` de instancia, de lectura o exclusivo, cumple `Iterator<T>`; un receptor
  por valor no lo cumple. Sin `[iterator]`, el `for` entrega el cursor; con `[iterator]`,
  presta la colección y obtiene un cursor nuevo. Los arrays cumplen `Iterable<T>`.
  · Rust (`Iterator`, `IntoIterator`)
- Un valor anotado `Iterator<T>` posee su cursor y se representa con despacho dinámico interno;
  clonarlo copia el estado actual. `Iterable<T>` conserva una fuente propia y produce
  cursores independientes. Los cursores concretos y los genéricos conservan despacho estático.
  · Rust (iteradores propios y trait objects)
- Una extensión sin marca de visibilidad se puede cargar con `extend`; `loc` la limita
  al archivo. Un alias cambia solo el nombre visible del método. Los métodos ajenos no
  se importan con `import`, no se reexportan transitivamente y no reciben acceso `prv`.
  · Decisiones de zerulean, JS (alias y módulos), C# (extensiones)
- Las llamadas a extensiones eligen explícitamente el método importado, incluso cuando
  el tipo de salida tiene un método del mismo nombre. Las extensiones sobre interfaces
  se aplican a los tipos que cumplen el contrato visible en ese archivo. · C# (scope de extensiones), decisiones de zerulean

- Las interfaces declaradas e importadas sirven como constraints de funciones, métodos
  y structs; su identidad es la declaración, también bajo alias. Una interface del
  usuario llamada `Ordered` tiene prioridad sobre el contrato interno de ese nombre.
  · Rust (bounds nominales), scope léxico de TS
- Los métodos visibles de extensiones cuentan al comprobar una interface, incluso con
  alias y sobre primitivos; el adaptador conserva la función elegida y rechaza selecciones
  contradictorias para el mismo par tipo/interface. Los protocolos se declaran en la
  firma de la interface con su nombre entre corchetes. · Go (conformidad), decisiones de zerulean
- Un parámetro `T: A` solo acredita los bounds declarados; para enviarlo a `T: B` se
  agrega también `B`. Las interfaces sin `Self` almacenadas como valores pueden usarse
  como tipos genéricos que cumplen su propia interface. · Rust (prueba explícita de bounds)

## Sub-structs de campos

- Cada `{ … }` escrito directamente como tipo de un campo crea un tipo nominal por
  su ruta; dos campos de igual forma siguen siendo tipos distintos. Los alias de spaces
  conservan su regla: no se almacenan en campos. · Decisión de zerulean, nominalidad de Rust
- El sub-struct hereda la visibilidad del tipo padre; la marca del campo que lo contiene
  controla el acceso al valor por separado. Sus campos y métodos siguen las reglas
  normales de visibilidad, préstamos, movimientos y `!` / `?`. · Rust, visibilidad de zerulean
- Un literal contextual `{ … }` construye el sub-struct esperado en campos, variables,
  argumentos, retornos y arrays; en un cuerpo arrow con bloque se conserva `return`, o
  se escribe `=> ({ … })` para el literal. · Regla de posición de zerulean, sintaxis de TS
- Los hijos de un struct genérico capturan solo los parámetros usados en sus campos,
  incluidos los descendientes. Se nombran `Padre.campo<T>` y sus métodos se declaran
  `Padre.campo<T>.metodo()`. La inferencia recorre los literales contextuales anidados.
  · Rust (parámetros usados), sintaxis por ruta de zerulean

- Un sub-struct captura también los parámetros que aparecen en las constraints de los
  parámetros que usa; se infieren a partir de esos contratos. · Rust (bounds dependientes)
- Especializar un parámetro genérico conserva el préstamo de su firma original aunque
  el tipo concreto sea copiable. · Rust (ABI de funciones genéricas)
- Las uniones con miembros que contienen parámetros de tipo todavía responden
  «todavía no»; las uniones concretas y las uniones literales dentro de structs genéricos
  conservan su comportamiento. · Límite de esta integración; evita representaciones
  ambiguas cuando una especialización absorbe un caso literal

## Limpieza al combinar scopes y protocolos

- Al salir de un scope, primero corren sus `defer` registrados en orden inverso; después
  se destruyen sus locales propios en orden inverso de declaración. Vale también al
  salir por `return#`, `break`, `raise` o una limitación nativa. Una captura movida pertenece
  al callback: se destruye al terminar ese callback, antes del siguiente.
  · Rust (`Drop` y propiedad de closures), orden explícito de limpieza de zerulean
- El cuerpo de `[dispose]` es un método con su propio scope: sus `defer` terminan antes
  de volver del método, y después se destruyen los campos del valor en orden de declaración.
  Un `rescue` del método atrapa las limitaciones de su cuerpo y su limpieza local.
  · Rust (`Drop` del valor antes del de sus campos), scopes de zerulean
- `?.` conserva el tipo nominal de los sub-structs y puede producir una unión opcional
  al seleccionar un campo de unión. Para acceder al payload de una unión se estrecha
  primero con un `switch` tipado; no se inventan campos comunes entre sus miembros.
  · Nominalidad y narrowing de zerulean, Rust (acceso a payloads por patrón)

## Tareas y espera inferida

- `async { … }` y `thread { … }` infieren `Async<T>` (sin retorno: una tarea sin valor).
  `return`, `return#` y `defer#` se detienen en la tarea; etiquetas y loops externos no
  cruzan ese límite. También reciben directamente bloques `if` (incluido `=>`), `switch`,
  `for`, `checked` y `#etiqueta`. Un bloque sin valor, incluido un for de cero vueltas o un
  if de efecto sin else, produce una tarea sin valor; si hay retornos con valor y un camino
  que termina sin él, se infiere `Async<T?>`. Un tipo escrito no opcional exige todos los caminos.
  Se aceptan etiquetas, `()`, `({})`, `({ token })` y `rescue`. · Scopes de funciones de Rust,
  anatomía y aplicación de bloques decididas por zerulean
- `async f(args)` / `thread f(args)` lanzan el propio bloque nombrado: sus `return#`,
  `rescue` y `defer#` conservan el scope de la función. El receptor y los argumentos se
  evalúan una vez, en orden, en el launcher; los valores propios se trasladan a la tarea.
  Si esa evaluación espera, colorea al launcher; esperar dentro de `f` no lo colorea.
  Los adaptadores de runtime evitan un bloque de retorno sintético. · Go (evaluación de
  argumentos al lanzar), bloques nombrados decididos por zerulean
- Un literal sin etiqueta, rescue ni opciones con contenido que solo contiene `f()` o `return f()`
  recibe el warning `bloque innecesario: escribe async f(…)` (o `thread`). No se reescribe
  automáticamente: el bloque literal de efecto sigue descartando el retorno.
  · Decisión de zerulean sobre bloques innecesarios
- Capturar mueve el valor completo del launcher, incluso cuando solo se lee dentro de
  la tarea; los valores copiables se copian. Un préstamo dueño de otro scope se rechaza:
  crea `clone x` en el launcher o recibe `*T`. Usar un dueño después de capturarlo es error.
  · Propiedad de closures `move` de Rust; contrato de esta implementación
- `.wait()` presta el handle y puede repetirse; devuelve `error?`. `.result()` espera si
  hace falta, propaga el fallo con `raise` y consume el handle para entregar el `T` propio.
  Un parámetro que llama `.result()` necesita `*Async<T>`. `clone` del handle comparte la
  tarea y su finalización, sin relanzarla: solo se puede retirar el resultado una vez;
  un segundo retiro se detiene con una limitación rescatable. · Rust (`JoinHandle` y
  extracción por valor), regla zerulean de separar finalización y resultado
- `Async:all([tareas])` y `Async:race([tareas])` consumen un array homogéneo de handles.
  `all` conserva el orden de entrada de los valores y falla en cuanto observa un fallo;
  `race` entrega la primera finalización, buena o mala, según el orden de finalización.
  Las otras tareas siguen corriendo. `all([])` tiene éxito con array vacío (anota el tipo
  del array); `race([])` permanece pendiente. `any` / `allSettled` y las opciones de los
  combinadores responden «todavía no». · JS (`Promise.all`, `Promise.race`)
- La espera se infiere hasta un punto fijo por llamadas directas, métodos y genéricos;
  lanzar una tarea no colorea al launcher. Por ahora el color de una definición genérica
  se comparte entre sus instancias y las llamadas que esperan se fijan en caja para
  admitir recursión. Protocolos, métodos mediante interfaces, arrows y `defer` que esperan
  responden «todavía no»; espera primero en una función normal. · Efectos de Flix,
  futuros recursivos de Rust; límites explícitos del backend actual
- Runtime por defecto: tokio, detrás de `zr_rt`, con scheduler de un hilo y `LocalSet`.
  Los futuros locales permiten limpieza con capturas no trasladables sin inventar `Send`.
  `thread` siempre crea un hilo del sistema operativo y un executor para sus esperas;
  todavía no traslada interfaces, funciones borradas, iteradores borrados o tipos genéricos sin prueba de
  transferencia. · Tokio (`LocalSet`), Rust (`Send`)
- La opción interna `driver.Options{Runtime: "std"}` selecciona un executor cooperativo
  con `std::thread`, futuros y wakers, sin dependencias ni red. Los goldens emiten tokio;
  builds y tests ejecutables usan tokio si existe `~/.cache/zerulean/vendor` (reemplazable por
  `ZERULEAN_VENDOR`) y std únicamente si falta el directorio y no se pidió runtime explícito.
  Un vendor existente pero incompleto falla sin ocultarlo con un fallback. Para tokio
  vendorizado se escribe `.cargo/config.toml` del crate con `vendored-sources`, se ejecuta
  Cargo desde ese crate y con `--offline`; no se descarga ni instala nada. Al cambiar a std
  o a un vendor ausente se elimina la configuración generada obsoleta.
  `runtime.use` en `zerulean.comp` selecciona explícitamente el runtime. El driver agrega
  tokio a Cargo.toml solo cuando la IR necesita tareas y el runtime elegido es tokio;
  programas sin tareas conservan su Rust habitual. · Cargo (source replacement y vendor),
  backend intercambiable decidido por zerulean; std como fallback sin vendor
- Al terminar main se drenan las tareas locales y se esperan los hilos lanzados; no hay
  cancelación implícita por soltar un handle. Una tarea pendiente sin fin también mantiene
  vivo el programa. Un fallo huérfano se registra una vez en stderr, al terminar o al
  liberarse el último handle no observado, y el programa continúa. `rescue` corre dentro
  de la tarea aunque no haya quien espere; `defer` corre antes de observar su finalización.
  El compilador avisa de tareas descartadas o guardadas en una local sin usos, sin rescue
  propio ni del bloque nombrado. Una referencia escapada o usada se conserva como caso
  incierto: el runtime sigue detectando fallos no observados. · Rust (propiedad y limpieza),
  decisión zerulean de fallos huérfanos; drenaje estructurado
- Los warnings tienen severidad propia y el mismo archivo, línea, columna, fuente y caret
  de los errores; no bloquean compilación ni cambian el código de salida del CLI. Las APIs
  de librería los entregan por `Options.Warnings`, sin escribir globalmente a stderr.
  `// WARNING:` se comprueba junto a los fixtures `ok` y `err`. · Go/Rust (diagnósticos con
  severidad), canal no bloqueante de zerulean
## Arrows y tipos de función

- Las arrows `(x: T) => expr` devuelven la expresión; con bloque `{ … }` necesitan
  `return` para devolver un valor. Los parámetros omiten el tipo solo si lo da un tipo
  de función esperado. · TS (sintaxis), decisiones de zerulean (retorno)
- Los tipos de función aceptan `(T, U) => R` y `(x: T, y: U) => R`; los nombres no
  forman parte del tipo. Los parámetros conservan las marcas de préstamo y entrega.
  · TS (sintaxis), Rust (identidad de firmas)
- Una función de lectura usa `(T) => R`; `&(T) => R` permite modificar capturas y
  `*(T) => R` permite entregar capturas al llamarla una sola vez. En parámetros, las
  marcas conservan préstamo exclusivo / entrega del callable. Una arrow de lectura
  también sirve donde se permite modificación o entrega. · Rust (capacidades de closures),
  marcas de memoria de zerulean
- Las arrows capturan por préstamo lo que leen, por préstamo exclusivo lo que modifican
  y por valor lo que consumen. Modificar exige una variable mutable; consumir una captura
  dueña la mueve al crear la arrow. · Rust (inferencia de capturas)
- Retornar una arrow, guardarla en un campo o array, o entregarla a un parámetro `*`
  hace que posea sus capturas desde su creación, también si pasa por aliases locales.
  Un préstamo no copiable que escaparía exige un parámetro dueño `*T` o una copia local
  explícita con `clone`. · Rust (`move` y vida de capturas)
- Los préstamos capturados locales duran hasta terminar el scope de la variable que
  guarda la arrow; esta versión no los acorta por el último uso. · Rust (préstamos
  léxicos, aproximación conservadora a las vidas no léxicas)
- Una firma de función no promete copiar sus capturas: `clone` de funciones o de valores
  que las contienen todavía no está soportado. · Rust (los objetos de callable no
  implementan `Clone` por su firma)
- El retorno `void` en un tipo de función representa una llamada sin valor; una arrow
  de expresión que llama a `stdo`/`stde` también devuelve `void`. · TS (`void`)

- Una tarea puede poseer y devolver una arrow, incluido `Async<(T) => R>`, y `async g(args)`
  acepta callables de lectura, mutación o una entrega. Tareas y arrows usan el mismo
  recolector léxico y validación de propiedad; las capturas de tareas se trasladan completas.
  Una arrow entregada a tarea o defer posee sus capturas desde su definición.
  La ABI de arrows es síncrona: sus cuerpos no pueden esperar; usa una función nombrada.
  Las funciones que esperan no se convierten todavía en valores de función; llama su
  nombre directamente. · Rust (closures y objetos Fn/FnMut/FnOnce), ABI síncrona actual
- `defer f(args)` evalúa el callable, receptor y argumentos una vez al registrarse, y
  ejecuta la función al salir del scope (LIFO). El retorno se descarta; `return#`, `defer#`
  y rescue de la función conservan su scope. `defer#` y `defer#etiqueta` eligen el scope
  de registro como en el bloque literal. Los argumentos propios se mueven; préstamos
  de lectura clonables se guardan como copias. · Go (evaluación y orden de defer),
  Rust/zerulean (propiedad de los argumentos)
- Un préstamo mutable directo en defer conserva el dueño, también en un receptor de
  método, mediante la misma captura estable del defer literal. El dueño no puede
  moverse mientras queda limpieza pendiente. Por ahora el préstamo debe ser una
  variable cuyo scope llegue al destino; campos/índices temporales piden `defer { … }`.
  · Rust (vida de préstamos), representación estable existente del backend
- `defer { f() }` sin etiqueta ni rescue avisa `bloque innecesario: escribe defer f(…)`
  cuando la forma directa está soportada. Es una sugerencia: la forma literal evalúa
  sus argumentos al limpiar y la directa al registrarse. Las esperas en argumentos
  directos suceden antes de registrar la limpieza; esperar en la limpieza sigue como
  «todavía no». · Go (defer directo), decisión zerulean sobre bloques innecesarios

## Librería estándar y comunicación

- Los imports `zr:…` usan un registro de declaraciones del compilador, separado de los
  archivos del proyecto y extensible por módulo. `zr:sync` exporta `Queue`, `Topic` y `CancelToken`;
  admite alias y los mismos conflictos de nombres que un import local. `Yield` está
  en el preludio. Un import sin usos no emite runtime. · Rust (preludio y biblioteca estándar),
  TS (imports), decisiones de zerulean
- `Queue<T>:new()` / `Topic<T>:new()` equivalen a `size: 0, consume: "first"`, sin
  `preserve`. `post` entrega el valor; `next` espera y devuelve `T?`. En un buffer lleno
  sin `preserve`, publicar espera; tamaño cero espera la entrega mano a mano.
  `"newest"` retira el mensaje más antiguo por publicación, incluso al consumir como
  pila; `"oldest"` ignora el nuevo. · Go (canales), opciones decididas de zerulean
- `preserve` necesita tamaño explícito, acotado y positivo. Cero y `"unbounded"`
  conocidos se rechazan al compilar; un `u32` dinámico se comprueba al construir.
  `size` acepta también `u32 | "unbounded"`; `preserve` / `consume` aceptan literales
  o uniones de sus literales válidos. Las opciones se evalúan una vez en orden de
  escritura, también desde spaces locales o de parámetros. · TS (uniones estáticas),
  Rust (evaluación y validación de valores dinámicos)
- `close()` de Queue y Topic impide publicar, despierta a quienes esperan y conserva
  los mensajes ya aceptados en el buffer. Tras drenarlos, `next()` devuelve nil y
  `for` termina. Publicar después del cierre, cerrar dos veces o cerrar mientras un
  publicador espera produce una limitación rescatable; una entrega mano a mano ya
  completada sigue siendo válida. · Go (`close`, envío y drenaje de canales)
- `clone` de Queue y Topic comparte la misma comunicación; de la vista comparte su
  cursor. Cada `Topic.view()` crea un cursor propio, con el buffer y orden configurados.
  Solo recibe publicaciones posteriores: no hay replay; sin observadores se descarta
  la publicación. Un observador lento aplica su backpressure a `post`. Topic clona el
  mensaje para cada observador, por lo que sus elementos deben admitir copia.
  · Tokio (broadcast y handles compartidos), opciones de zerulean
- `Topic.subscribe(cb)` registra una arrow con capturas propias, que puede modificar
  su estado capturado; el mensaje se recibe por lectura. Una tarea
  local llama al callback síncrono por cada mensaje; vive hasta cerrar el Topic o soltar
  su último dueño, y drena lo aceptado antes de terminar. Los posts concurrentes se
  serializan y las vistas reciben el mismo orden de publicación. Soltar la última
  copia de una vista, o `view.close()` (idempotente), deja de observar y libera al
  publicador que esperaba esa vista. · Rust (propiedad y Drop), Tokio (suscriptores)
- `Yield<T>` guarda un futuro suspendido y no lanza tareas ni hilos productores: crear
  el iterador no ejecuta su cuerpo; cada `next()` lo avanza hasta el siguiente `yield`
  o su final. Puede esperar dentro; soltarlo ejecuta la limpieza del cuerpo que alcanzó
  a comenzar. `for` consume ese cursor; un `[iterator]` que devuelve Yield crea uno
  nuevo por recorrido. El cursor puede poseer capturas o tomar prestados `this` o un argumento;
  el préstamo sigue activo mientras vive el cursor. Un retorno se liga a una sola
  entrada prestada y no puede conservar un dueño local ni un temporal.
  Los temporales de una llamada usada directamente por `for` viven hasta terminar
  ese recorrido; descartar el cursor con `_` lo suelta de inmediato.
  · C# (yield y creación perezosa), Rust (futuros, elisión y limpieza al soltar)
- Con mensajes opcionales, el `next()` explícito conserva la normalización `T?? = T?`;
  el `for` distingue internamente un mensaje nil del final y entrega también ese nil.
  · Regla de opcionales de zerulean, Rust (Option interno del recorrido)
- El soporte de comunicación vive detrás de `zr_rt`, con mutex internos y futuros:
  tokio usa `tokio::sync::Notify`; std registra wakers sin bloquear al executor. La
  feature `sync` de tokio y el soporte de comunicación solo se emiten si se usan.
  · Rust (`Future`, `Mutex`, `Waker`), Tokio (`Notify`), runtimes de zerulean
- Por ahora Yield no admite `clone`, traslado de un cursor ya creado a `thread`, ni
  argumentos genéricos que exigen copiar el cursor. Queue/View/Yield se recorren por
  su tipo concreto; borrarlos a Iterator/Iterable o usarlos mediante esas constraints
  responde «todavía no», igual que los protocolos que esperan. `Queue<T>` / `Yield<T>`
  concretos en firmas genéricas y fábricas `[iterator]` de Yield sí funcionan.
  · Límites explícitos de las ABI de iteradores y genéricos existentes

  argumentos genéricos que exigen copiar el cursor. Borrar un `Yield<T>` como
  `Iterator<T>` en un retorno o una local conserva el avance que puede esperar y no
  habilita `clone`. El borrado de Queue/View o de un `Iterable<T>` que espera sigue
  pendiente, al igual que las firmas y constraints que exigen cursores síncronos.
  `Queue<T>` y `Yield<T>` concretos en firmas genéricas siguen funcionando.
  CancelToken y cancelación quedan fuera de esta integración. · Límites explícitos
  de las ABI de iteradores y genéricos existentes
- Devolver un cursor prestado desde una arrow todavía requiere una función nombrada:
  el tipo de arrow actual no expresa la relación de vida entre entrada y retorno.
  · Rust (lifetimes en tipos `Fn`), límite actual de la ABI de arrows

## Bloques: composición y valores inferidos

- Los headers de flujo anidados comparten el listener exterior; `=>` con otro bloque
  como expresión crea un listener intermedio y transporta también nil. Una anotación
  en un header interior da contexto a sus retornos sin descartar el valor exterior.
  · Referencia de bloques de zerulean; bloques con etiquetas y valores de Rust
- Se infiere `T?` al terminar un camino sin valor, también en bloques de ámbito, tareas
  y switches no exhaustivos. Un loop infinito sin salida normal conserva `T` (o never
  cuando no retorna). Para parejas, el camino vacío produce `(nil, nil)`; no se crean
  opcionales alrededor de tuplas. Un bloque de ámbito o flujo usado como valor necesita
  algún camino que entregue un valor: si ninguno lo hace, es error aunque se anote `T?`.
  La excepción es un bloque cuyos caminos divergen todos, que tiene tipo never.
  · Rust (never), contrato de zerulean (Bloque vs space)
- `??` evalúa el operando izquierdo una vez y el derecho solo si falta el valor; se asocia
  a la izquierda, con precedencia menor que los operadores binarios y mayor que el
  ternario. Consume valores propios como cualquier expresión de retorno. · TS (`??`),
  Rust (propiedad y evaluación perezosa)
- Una coma en un body `=> a, b` pertenece a su tupla. Para pasar un bloque con `=>` como
  argumento seguido de otro argumento, se agrupa: `f((if c => a else => b), otro)`.
  `else` se liga al `if` más cercano; los paréntesis separan el `if` de la rama de un switch.
  · Go (retornos múltiples), TS (agrupación y asociación de else)
- `rescue` sin parámetro descarta el error. En composición con una llamada, su rescue
  es del bloque de la llamada; en un body `=> expr`, es del header que tiene ese body.
  Los handlers se comprueban sin locales creados por el body protegido.
  · Go (descarte), scopes léxicos de Rust, pertenencia decidida por zerulean
- La implementación de `checked f()` emite una variante privada del mismo cuerpo con
  un identificador oculto de origen; conserva firma, módulo, parámetros genéricos,
  receptor, etiquetas, rescue y defer. Las llamadas ordinarias siguen entrando sin ese
  origen, incluida la recursión: la comprobación no se vuelve transitiva. Los argumentos
  se evalúan una vez, en orden; sus operaciones escritas en la composición están dentro
  del checked, pero los cuerpos de funciones que calculan argumentos siguen siendo ajenos.
  Un callable borrado sin cuerpo concreto responde «todavía no»; se usa una función nombrada.
  · C# (checked léxico), Rust (especialización interna y evaluación de argumentos)
- Los headers de tareas tipan el resultado antes de envolverlo en `Async`; anotar `T?`
  sobre una llamada que devuelve `T` promueve el valor dentro de la tarea. `checked: T?`
  permite nil sin crear un segundo nivel opcional. · Rust (`Option`), envolturas de zerulean
- `async { f() }`, `thread { f() }` y `defer { f() }` usan el canal de warnings para sugerir
  composición directa (`=>` ya no existe en bloques de comportamiento: decisions § 2). La
  sugerencia no reescribe el programa; en defer cambia cuándo se evalúan los argumentos. El
  valor del body de un defer se descarta al ejecutar la limpieza.
  · Referencia de bloques de zerulean; evaluación de defer de Go

## Memoria compartida: ref y lock

- `ref(x)` convierte un dueño local en una llave y entrega otra; `ref(llave)` entrega
  una llave nueva. Asignar una llave sin `ref` se rechaza. Las tareas consumen su llave
  en el checker y capturan una copia barata de ella; `clone llave` copia su contenido.
  Un campo `ref T` conserva su llave al copiar el struct que lo contiene.
  · Decisiones de zerulean; propiedad de Rust y `Arc::clone`
- Las lecturas compartidas también toman un candado exclusivo durante el acceso; las
  escrituras requieren `lock` o el opt-in `ref(x, { autolock: true })`. Una llave nueva
  hereda autolock salvo opción explícita; activarlo no cambia las otras llaves.
  Un `lock` de una pieza cubre sus descendientes,
  pero no el contenido detrás de un campo que es otra llave `ref`.
  · Rust (`Mutex`), política por pieza decidida por zerulean
- La representación usa `Arc` y un `std::sync::Mutex` por hoja de campos; structs se
  descomponen recursivamente, arrays/opcionales/llaves anidadas son piezas indivisibles.
  Bloquear un agregado toma todos sus candados en orden de declaración. Cada hoja guarda
  su valor en un `Mutex<Option<T>>`; las guardias de agregados reúnen
  los valores mientras conservan todos los candados y los restituyen antes de liberarlos.
  Los tipos con `[dispose]` separan sus campos mediante un respaldo opcional para
  ejecutar la disposición exactamente una vez al liberar la última llave, sin clonar
  al bloquear. Únicamente el backend conoce esta representación segura; no se agregan
  dependencias.
  Las rutas se resuelven contra los campos concretos de la asignación compartida, también
  al acceder desde una firma genérica; no se presuponen posiciones de campos genéricos.
  · Rust (proyecciones disjuntas y guardias RAII)
- Ni un lock explícito ni una expresión que conserve un acceso compartido pueden esperar,
  incluyendo llamadas que esperan transitivamente. Las esperas se verifican después de
  inferir sus efectos; se pide guardar primero el resultado. Ningún guard de `std` cruza
  un await en tokio ni en el executor std. `lock` sentencia deja pasar `return`; usado
  como valor tiene su propio destino. · C# CS1996, regla de bloques de zerulean
- Desarrollo (`cfg(debug_assertions)`) mantiene un grafo de candados y tareas activas;
  detectar un ciclo produce una limitación rescatable con los identificadores y nombres
  de candados involucrados, el identificador de cada tarea y su hilo. El identificador
  se restaura en cada poll, incluso al fallar; main sin tareas tiene el identificador 0.
  Release elimina el grafo, los identificadores y sus comprobaciones.
  · Rust (`debug_assertions`), detección de ciclos de espera
- Convertir por primera vez un dueño de un scope exterior todavía se rechaza: crea `ref`
  antes de entrar al bloque. La primera conversión de una local se escribe en una
  declaración directa `llave := ref(local)`, para conservar el orden de evaluación;
  `ref(llave)` y `ref(expresión temporal)` también admiten posiciones de expresión.
  Convertir una pieza de un dueño en una llave todavía se rechaza; comparte el dueño
  completo o escribe `ref(clone x.pieza)` para obtener contenido independiente.
  Una arrow creada bajo `lock` no captura contenido compartido;
  copia primero con `clone`. Un `defer#` bajo lock se rechaza para no conservar préstamos
  más allá del guard; usa un defer dentro del lock. · Rust (vidas léxicas conservadoras)
- Los accesos de lectura y las llamadas con autolock liberan su guard al terminar la
  operación. Leer un índice o consultar `len` no copia el array; guardar un elemento
  propio copia solo ese elemento. Los argumentos escalares de una llamada lanzada como
  tarea se leen al lanzar; un receptor compartido conserva su llave hasta ejecutarse.
  · Rust (vidas de temporales y vistas), evaluación de argumentos al lanzar de Go
- Una anotación `ref T` acepta una llave con autolock pero exige `lock` dentro de esa
  firma o campo: la anotación conserva la capacidad explícita mínima. · Rust (fronteras
  de capacidades); el mismo almacenamiento sigue protegido por sus candados
- Crear refs de funciones, tipos borrados o parámetros genéricos sin prueba de
  transferencia todavía se rechaza, igual que trasladarlos a un hilo. Los operadores
  compuestos de protocolos sobre una pieza compartida todavía piden un método exclusivo;
  asignación, compuestos numéricos y `string +=` sí están soportados.
  · Rust (`Send` y operaciones bajo un guard), límites explícitos de esta implementación

## Configuración e interop externo

- `zerulean.comp` se busca desde la carpeta de la entrada hacia sus ancestros; gana el
  archivo más cercano. `name` nombra el binario Cargo, `deps` usa claves `rust:crate`
  con versiones string y `runtime.use` elige `tokio` o `std`. La opción explícita del
  driver tiene prioridad. Sin archivo se conservan los defaults anteriores. · Cargo
  (descubrimiento ascendente y dependencias), YAML (tipos explícitos)
- La configuración rechaza claves desconocidas, valores de otro tipo, claves duplicadas
  y varios documentos. Los checks aceptan `implicitClone: warning|error`,
  `dynamicDispatch: allow|warn|forbid`, `extraGroupFields: error|ignore`,
  `orphanTasks: warning|error|stop`, `overflow: checked|unchecked` y
  `limitations: stop|stop-in-dev`. Sus defaults son respectivamente `warning`, `allow`,
  `error`, `warning`, `checked` y `stop`. Se conectan `orphanTasks: error` y overflow
  en desarrollo y release; `implicitClone` explícito y las alternativas sin implementación
  responden «todavía no».
  · Go (config estricta),
  controles decididos de zerulean; nombres tomados del ejemplo de configuración
- El adaptador de interop acepta Rust 1.100.1 y rustdoc JSON 61. El proyecto generado
  fija la ruta de ese toolchain instalado y comprueba la versión exacta en cada carga,
  sin instalar aliases de rustup. Cachea por crate, versión resuelta, features resueltas
  y `rustc -vV`; verifica el formato también en los hits. Cargo opera offline.
  `emit`, `build` y `run` revisan la frontera con `cargo check --message-format=json`.
  · Cargo/rustdoc (identidad del artefacto), pipeline 10 de las decisiones
- Los imports externos conservan nombres y aliases; las reexportaciones públicas
  conservan identidad. Los métodos de un trait importado solo están disponibles en
  ese archivo y se emiten con el trait y receptor concretos elegidos. Las constantes
  asociadas se leen como `Tipo.CONSTANTE`. · Rust (scope de traits y constantes),
  selector de constantes ya usado por los enums de zerulean
- `Result<T, E>` se traduce a `T?, error?` con el texto Display de E. Si T ya es
  opcional, el éxito vacío conserva `nil, nil` y no promete el narrowing de una pareja
  excluyente; hace falta comprobar también el valor. La conversión recorre Option y
  Vec anidados. Los parámetros opacos y sus bounds quedan como obligaciones del
  compilador final; `Into`/`From`, `AsRef`, `Borrow`, `Display`, `IntoIterator` y `Fn*`
  se clasifican sin insertar conversiones implícitas en parámetros genéricos.
  · Rust (Result, bounds y monomorfización), opcionales aplanados de zerulean
- Los retornos prestados externos conservan su vista en locales y propagan a los
  retornos de funciones las dependencias de los parámetros, según elisión o lifetimes
  explícitos. La vista impide mover o modificar su dueño durante su scope; reasignarla
  reemplaza la dependencia, y al unir caminos se conservan las de ambos. `clone` o
  guardar en un campo obtiene un valor propio. Mezclar retornos propios y vistas en
  una función todavía pide `clone` en todos los caminos. · Rust (vidas y préstamos
  léxicos), vistas y campos propios de zerulean
- Los diagnósticos de la frontera conservan el mensaje de rustc y se ubican en la
  sentencia zerulean de origen, incluso en módulos importados; donde no hay correspondencia
  se usa el inicio de la entrada. Un panic del crate sigue siendo una limitación que
  puede atrapar `rescue`. · Rust (verificador final), source maps del pipeline decidido
- Un parámetro externo que contiene `Result` conserva su tipo nativo opaco: una
  pareja de zerulean ya borró el tipo E y no puede reconstruirlo. Enviar esa pareja responde
  «todavía no»; un valor opaco nativo sí puede pasar entre llamadas y rustc comprueba
  la identidad. Los retornos/argumentos con préstamos dentro de Option, Result u
  otros contenedores también conservan la representación opaca, sin declarar que
  poseen T ni habilitar destructuring/narrowing zerulean. Los campos que necesitan una
  conversión de Result o de referencias conservan igualmente su representación
  nativa. El verificador final comprueba las vidas de esos contenedores.
  · Decisión 10.3 (opacidad sin garantías inventadas), Rust (E nominal y lifetimes)
- Las constantes externas usan las mismas adaptaciones de valores que las llamadas;
  una constante `&str` conserva una vista estática y `clone` produce el string propio.
  Las constantes con contenedores de referencias conservan su representación opaca.
  · Rust (constantes y referencias estáticas), regla de vistas de zerulean


## Tiempo y cancelación

- `zr:time` exporta structs nativos copiables `Duration` e `Instant`.
  `Duration:millis(n)`, `:seconds(n)` y `:minutes(n)` reciben `u64`; `d.millis()`
  entrega los milisegundos enteros como `u64` (trunca la fracción). `Instant:now()`
  toma el reloj monótono y `i.elapsed()` devuelve `Duration`. Un valor fuera del
  rango representable se detiene. Imprimir/interpolar una duración escribe sus
  milisegundos con sufijo, por ejemplo `1500ms`, también mediante `Stringable`.
  Solo usar tiempo no agrega runtime de tareas. · Rust `std::time::Duration`
  (`from_millis`, `from_secs`, `as_millis`), `Instant::now/elapsed`; formato elegido con asistencia de IA,
  distinto de `Debug` de Rust
- `CancelToken:new()` crea un token; `token.cancel()` es idempotente y
  `token.cancelled(): bool` consulta su estado. `CancelToken:new({ parent: token })`
  propaga la cancelación del padre al hijo, incluso si el padre ya se canceló;
  el hijo nunca cancela al padre. · C# `CancellationToken` y tokens enlazados
- `async({ token }) { … }`, `thread({ token: t }) f()` y la variante con etiqueta
  `async#worker({ token: t }) { … }` registran solo esa tarea. Las opciones son
  spaces, evaluadas una vez antes de los argumentos y capturas del body. El header
  presta el token y no mueve su llave ni prolonga su vida. Cuando el mismo token
  local o parámetro se usa en ese body (o argumento prestado de la llamada), se
  conserva una vista de control de esa inscripción. Otras capturas siguen sus
  reglas ordinarias. · C# (inscripción explícita por token), anatomía de bloques
  de zerulean y Rust (evaluación de izquierda a derecha)
- Cada tarea tiene su propia señal de cancelación. Se comprueba al entrar o volver
  a un punto de espera; no se interrumpe código síncrono. Un stop de cancelación
  recorre los mismos `rescue`, `defer` y `[dispose]` que cualquier limitación, y el
  recibo solo se completa después de limpiar. El token cancela al soltar su última
  llave propia; las inscripciones de tareas y enlaces de hijos no son llaves
  propias. Una nueva llave explícita `ref(token)` sí prolonga esa vida.
  · C# (cancelación cooperativa), Rust `Arc`/`Drop`, contrato de limpieza de zerulean
- `t.wait({ timeout: d })` espera con una `Duration`; si vence, solicita cancelar
  la tarea y espera su limpieza. `.wait()` siempre retorna `error?`, nunca el
  valor de la tarea; `.result()` entrega el valor o propaga el stop. Un stop de
  cancelación dice `tarea cancelada`, uno de timeout `tiempo agotado`; el primer
  motivo solicitado se conserva. Un `rescue` puede recuperar como con cualquier
  stop. Una tarea ya terminada gana incluso ante timeout cero.
  · C# (cancelación cooperativa), contrato `.wait(): error?` de zerulean
- `Async:any([tareas])` elige el primer éxito por orden real de terminación;
  solicita cancelar las demás tareas. El valor se conserva en `.result()` y
  `.wait()` informa su estado. Si todas se detienen, conserva el último error
  por orden de terminación. Un array vacío se detiene con
  `Async:any necesita al menos una tarea`; un error devuelto como valor de la
  función sigue siendo éxito de tarea. `Async:race` conserva su comportamiento.
  · JavaScript `Promise.any` (primer cumplimiento), separación de errores de zerulean
- `ref(q)` para `Queue`, `Topic` o `CancelToken` copia la llave del mismo objeto,
  incluso desde scopes exteriores o parámetros prestados; no promociona el dueño
  ni lo envuelve en otro ref. `Yield` no se comparte. Las restricciones de primera
  promoción y préstamos de structs ordinarios siguen vigentes.
  · Rust `Arc::clone`, decisión `ref struct` de zerulean

La implementación de CancelToken reemplaza estas expectativas históricas; se
conservan aquí literalmente porque la regla aprobada cambió:

```zr
import { CancelToken } from "zr:sync" // ERROR: todavía no: CancelToken
```

```go
{`import { CancelToken } from "zr:sync"
main() {}`, "todavía no: CancelToken"},
```

También quedan reemplazados por sus errores concretos de tipo/opciones/inferencia
estos casos de `tasks_scope.zr` (los tres siguen siendo inválidos):

```zr
  c := async({ token: 1 }) { return 1 } // ERROR: todavía no: opciones de tareas // WARNING: tarea huérfana
  d.wait(1) // ERROR: todavía no: opciones
  e := Async:any([]) // ERROR: todavía no: Async:any
```

- Las dependencias externas también aceptan `{ version: "0.12", features: [stream],
  default-features: false }`; `features` es una lista de strings y `default-features`
  un booleano. Se conservan al generar Cargo, incluyendo las features de tokio que
  necesita el runtime. · Cargo (features aditivas y activación de defaults)
- Un paquete zerulean local se declara como `deps: { nombre: ../ruta }` y se importa con
  `import { x } from "nombre"`. La ruta es relativa al `zerulean.comp` que la declara;
  su entrada fija es `lib.zr`, sin exigir ni ejecutar `main.zr`. Los imports relativos
  pertenecen al mismo paquete; los imports por nombre usan las dependencias del propio
  paquete. Sólo `pub` cruza entre paquetes; `itn` sigue limitado al paquete.
  · Node (resolución por nombre), Go (visibilidad de paquete), Rust (`lib` como entrada)
- Las dependencias externas de paquetes locales se reúnen en el crate generado;
  sus features se unen y los defaults quedan activos si cualquiera los solicita.
  Versiones escritas de forma distinta para el mismo crate responden «todavía no»:
  por ahora todos los paquetes deben declarar la misma versión. No se añaden paquetes
  zerulean a Cargo. · Cargo (unificación de features), Go (un grafo para el programa)
- Las firmas externas `async fn` y las que devuelven `impl Future<Output = T>` se
  esperan implícitamente; sus llamadas propagan la inferencia async existente de zerulean.
  Se expanden aliases de tipos antes de adaptar Result/Option. Los tipos reexportados
  usan su ruta pública y conservan identidad al cargar sus APIs transitivas.
  · Rust (Future, aliases y reexports), decisión de zerulean de no colorear las llamadas
- Las rutas `rust:crate/submodulo` seleccionan un módulo público del crate. `rust:std/str`
  no requiere deps; en el toolchain sin JSON de std se usa la declaración manual
  de `from_utf8`, siempre comprobada por cargo. Ese adaptador devuelve `string?, error?`
  y copia el `&str` exitoso a un string propio; los demás contenedores de referencias
  conservan su opacidad anterior. Los parámetros `&[T]` aceptan las coerciones de préstamo
  que verifica el compilador externo (incluidos `Bytes` y `Vec<u8>` hacia `&[u8]`).
  · Respaldo manual del pipeline 10.5, Rust (Deref/coerciones de slices), representación
  propia de strings de zerulean en las parejas de resultado

## Strings, recortes y constantes de preview

- Los métodos `trim`, `trim_start` y `trim_end` producen vistas de lectura y reconocen
  whitespace Unicode; `to_uppercase`, `to_lowercase` y `replace` producen dueños.
  `starts_with`, `ends_with`, `contains` e `is_empty` devuelven bool; `find` devuelve
  `usize?` con el desplazamiento en bytes y `len()` cuenta bytes como `usize`.
  · Rust `str` y `usize`
- `split(sep)` devuelve un array dueño de strings propios; conserva vacíos, incluidos
  los extremos, y el separador vacío corta entre caracteres Unicode, no entre bytes.
  · Rust `str::split`, copiando cada fragmento por el contrato `[string]` de zerulean
- `s[a..]`, `s[..b]`, `s[a..b]` (también arrays) son vistas de lectura; `clone`
  obtiene un dueño. Los límites son enteros, se evalúan una vez y el límite superior
  queda excluido. `..` tiene menor precedencia que `+`; los límites fuera de rango o
  dentro de un carácter UTF-8 detienen el bloque. · Rust ranges y slices
- Una línea que empieza con `.` continúa la expresión anterior; las demás líneas
  conservan su terminación de statement. · TS/JS (cadenas de métodos)
- `NAME! := expresión` declara una constante del módulo: literales, operadores puros,
  arrays, structs y referencias a otras constantes, también adelantadas, sin llamadas ni ciclos.
  Se evalúan los operadores al compilar y se rechazan errores aritméticos y overflow;
  los strings constantes son vistas estáticas. Las marcas de visibilidad y la prohibición
  de shadowing son las mismas que para funciones. · Rust `const`, marca fija de zerulean
- `(A, B)` es un tipo tupla también dentro de arrays y argumentos de tipos; `(...) => T`
  conserva su significado de tipo función. · Rust (tuplas) y TS (arrows)
- Dentro de un método, `m()` puede llamar `this.m()`. Si también hay un local,
  parámetro o función del módulo con ese nombre, es ambiguo y exige `this.m()`.
  · Regla de campos implícitos de zerulean, TS (receptor explícito para desambiguar)
