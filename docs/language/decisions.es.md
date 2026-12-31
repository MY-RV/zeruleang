# Zerulean: lo que está decidido

Aquí se recogen las reglas de Zerulean y las razones que las explican. La referencia del lenguaje es [definition.es.md](definition.es.md).

## Qué es Zerulean

**Origen de Zerulean en SugarLang.** Zerulean nació como un experimento personal para ir más allá de lo que se había logrado con SugarLang.

**Un lenguaje para una forma concreta de programar.** Zerulean reúne ideas útiles de varios lenguajes sin buscar sustituir a ninguno.

Por qué: Sustituir otro lenguaje sería una tarea titánica y las preferencias al programar varían de una persona a otra.

**Lenguaje de propósito general y sintaxis de dominio.** Zerulean es de propósito general. Si alguien necesita una sintaxis propia para HTML, SQL u otro ámbito, después de v0 podrá definirla con una macro, una construcción que se transforma en código al compilar. Eso no exige incorporar HTML al lenguaje.

Por qué: El lenguaje debe servir en cualquier ámbito.

**Rehacer módulos de naoki en Zerulean.** [naoki](https://github.com/rosvelthq/naoki-agents) es una plataforma para agentes de código hecha en Go. La idea es rehacer en Zerulean algunos de sus módulos, probablemente los hilos de conversación, la API HTTP, las vistas previas y los *naoki files*. Es una aspiración, y ninguno tiene que funcionar para poder cerrar v0.

**Comodidad de uso y control del rendimiento.** Escribir el código de todos los días debe ser cómodo. Cuando importa el rendimiento, Zerulean permite decidir cómo se hace una operación, aunque eso suponga escribir más código.

**Facilidad para refactorizar.** Debe ser fácil cambiar la estructura del código. En particular, renombrar una función no debería obligarte a buscar y cambiar también las salidas que vuelven a esa misma función.

**Acceso a lo necesario y control del espacio de trabajo.** Tener lo necesario a mano y mantener el control del espacio de trabajo son dos objetivos de Zerulean. Por ahora no se concretan en comandos, permisos ni reglas del lenguaje.

**Tipado estático e inferencia.** Zerulean comprueba los tipos antes de ejecutar el programa. Puede deducir el tipo de una variable a partir de su valor, así que puedes omitirlo cuando se entiende por el código.

```zr
n := 1
```

**Alcance del núcleo y criterio de cierre de v0.** v0 debe cerrar con el núcleo del lenguaje. La primera meta del compilador fue ejecutar funciones, estructuras, condiciones, bucles y selección de casos pasando por Rust. Hacer funcionar toda una aplicación de naoki no es la medida del cierre. La reactividad queda para después; el tiempo y la cancelación de tareas entran en 0.1. La biblioteca estándar se revisará por partes.

Por qué: La primera versión debe centrarse en el núcleo.

**Lo que no existe en v0.** La reactividad, las colas y los temas no existen en v0. Quien necesite colas o temas los puede programar en una librería con `ref`.

**Una base de datos para medir a Zerulean.** Cuando Zerulean esté listo, la idea es hacer una base de datos en otro lenguaje, repetirla en Zerulean y comparar qué tan rápido va cada una.

**Versiones.** v0 es la versión 0.1, el núcleo del lenguaje compilado a través de Rust. Los prototipos anteriores fueron 0.0.x, llamados v0-. La idea para 0.2, o v0+, es compilar con LLVM, sin cerrarse a eso: también interesa probar GCC y otras opciones, y comparar qué ventajas da cada una.

## Cómo se escribe

**Símbolos de memoria y palabras de acción.** Las marcas de memoria indican cómo se recibe o se presta un valor. Acciones inmediatas como `rescue`, `raise` y `elif` se escriben con palabras. Esta distinción se refiere a esos usos.

Por qué: Una marca de memoria describe el acceso al valor. Una palabra como `raise` actúa en ese punto del programa.

```zr
s: &text
```

**Significado de los operadores en expresiones.** En las expresiones, los operadores siguen la lógica de TypeScript cuando Zerulean les da el mismo uso. La posición permite distinguir, por ejemplo, el `?` de un tipo opcional del `?` que elige entre dos valores. Esto no incorpora todos los operadores de TypeScript.

```zr
listo ? a : b
```

**Anotaciones de tipo con dos puntos.** Para anotar el tipo de una variable, un campo o un parámetro, escribe el nombre, dos puntos y el tipo.

```zr
cantidad: i32 = 3
```

**Distinción entre bloques y espacios escritos con llaves.** En un argumento, `{ ... }` agrupa campos. A la izquierda de `:=`, las llaves extraen campos por nombre. Después de `:=`, `return` o `=>`, las llaves solas abren un bloque. Si ahí quieres un grupo como valor, escribe `({ ... })`. Un bloque usado como valor debe devolver algo. Si solo envuelve una llamada que ya produce ese valor, corresponde un aviso.

Por qué: Para pasar código que la función pueda ejecutar, puedes pasarle otra función.

```zr
opciones := ({ intentos: 3 })
```

**Operadores lógicos.** `&&`, `||` y `!` son los de siempre. No hay otros operadores lógicos; `bool` tiene además `^`, que viene de las operaciones de bits.

## Variables

**Declaración local con tipo inferido o escrito.** Para declarar una variable local, escribe el nombre y un valor inicial. Con `:=`, Zerulean deduce el tipo del valor. Si escribes el tipo, va después de `:` y el valor va después de `=`.

```zr
a := 1
b: i32 = 1
```

**Reasignación de una variable mutable.** Una variable local es reasignable por defecto. Después de declararla, usa `=` para cambiar su valor.

```zr
n := 1
n = 2
```

**Marca de variable fija con o sin anotación de tipo.** Para impedir que se asigne otro valor a una variable, escribe `!` justo después del nombre. La marca ocupa el mismo lugar cuando escribes el tipo y cuando dejas que Zerulean lo deduzca.

```zr
a! := 1
b!: i32 = 2
```

**Qué congela el signo !.** `!` congela la asignación y nada más: no puedes ponerle otro valor a la variable, pero sí cambiar lo que hay adentro, como agregarle elementos a un arreglo. Significa lo mismo en variables y en campos.

```zr
xs! := [1, 2]
xs.push(3)      // sí
xs = [4]        // no compila
```

**Choques con otras declaraciones del módulo.** Una variable local tampoco puede ocultar una declaración visible del módulo, incluida una función definida en el archivo. La regla también se aplica a los nombres importados.

Por qué: Así el lenguaje señala los nombres que se ocultan.

**Reinicialización y conservación de nombres como _err.** Un nombre que empieza por `_`, como `_err`, puede volver a inicializarse con `:=` en el mismo ámbito. El valor de `_err` sigue disponible para consultarlo, incluso cuando recibes otro resultado en la misma declaración.

Por qué: Así se puede reutilizar el nombre del error al declarar el siguiente resultado.

```zr
a, _err := primera()
b, _err := segunda()
```

## Números

**Tipos enteros y flotantes básicos.** Los enteros básicos tienen 8, 16, 32 o 64 bits. El prefijo `i` indica que admiten negativos y `u` que solo admiten valores desde cero. Para números con parte fraccionaria en coma flotante están `f32` y `f64`. Todos se usan sin importar un módulo.

```zr
n: u16 = 500
```

**Nombre del tipo booleano.** El tipo de los valores `true` y `false` se llama `bool`.

```zr
listo: bool = true
```

**Enteros del tamaño de la máquina.** `usize` es un entero sin signo del tamaño de una dirección en la máquina de destino. Es el tipo del largo de un arreglo y del índice que entrega `for`. Su pareja con signo es `isize`.

Por qué: El índice y el largo del mismo arreglo se pueden comparar directamente.

```zr
n: usize = xs.len()
```

**Soporte para enteros adicionales de hasta 128 bits.** Zerulean admite `i128` y `u128`, enteros de 128 bits con y sin signo respectivamente, si el compilador puede soportarlos. Lo que un programa no use debe poder quedar fuera del binario.

```zr
n: u128 = 1
```

**Alias byte para el entero sin signo de ocho bits.** `byte` y `u8` son dos nombres del mismo entero de ocho bits sin signo. `i8` sigue siendo el entero de ocho bits con signo.

```zr
b: byte = 65u8
```

**Sufijos de tipo en literales numéricos.** Puedes fijar el tipo de un literal numérico pegándole el nombre del tipo, sin espacio.

```zr
42i32
```

**Cuándo una conversión de enteros es implícita y cuándo exige as.** Puedes combinar enteros de distinto tipo sin escribir una conversión si todo el rango de uno cabe en el otro. Así, `i32 + i64` da `i64`. Si el origen puede contener valores fuera del destino, usa `as`. Obtienes el valor si cabe o un error si no cabe. Para mezclar `i32` y `usize` debes convertir uno explícitamente.

```zr
n, err := grande as u8
```

**Comportamiento del desbordamiento entero.** Si el resultado de una operación entera no cabe en su tipo, el cálculo se detiene por defecto. Puedes manejar esa limitación con `rescue` o usar `checked { ... }` para recibir el fallo matemático como valor.

Por qué: Se prefirió que el límite de la máquina se pueda manejar explícitamente.

```zr
n, err := checked { return a + b }
```

**Desbordamiento en la versión optimizada.** Como en Rust: el desbordamiento de una suma, resta o multiplicación se revisa mientras desarrollas y se detiene; en la versión optimizada no se revisa y el número da la vuelta. `checked` lo atrapa siempre.

**División entera entre cero.** Una división entera cuyo divisor resulta ser cero detiene el cálculo. Con `checked { ... }` puedes recibir el error, y con `rescue` puedes manejar la interrupción del bloque. La división entera conserva su tipo.

```zr
q, err := checked { return a / b }
```

**División de coma flotante entre cero.** En coma flotante, dividir un número finito distinto de cero entre cero da infinito con el signo correspondiente. Dividir cero entre cero da NaN, el valor que representa un resultado numérico indefinido.

```zr
x := 1.0 / 0.0
```

**Nombre de las limitaciones aritméticas.** Un desbordamiento entero o una división entera entre cero se llama «limitación». El término describe un límite del cálculo y evita atribuirle de entrada un fallo a quien escribió el programa.

**Decimal a entero con as.** `as` quita los decimales y después mira si cabe: `1.9 as i32` da `1`, y da error si no cabe o si es `NaN`. Quien quiera otra cosa usa antes `round` o `trunc`, de `zr:math`. De entero a decimal se redondea al más cercano, sin error, como en Rust.

**Time, Instant y DateTime.** `Time` es una cantidad de tiempo, sin ancla; `Instant` es el reloj que nunca retrocede, contado desde el arranque de la máquina si el sistema lo dice, y si no, desde la primera consulta, sin calendario, y es el que usan `timeout` y `sleep`; `DateTime` es la fecha y la hora, en UTC y sin zona. Restar dos momentos da un `Time`, y sumarle un `Time` a un momento da otro momento. `Instant` y `DateTime` se pueden mezclar: si eso causa un error, es responsabilidad de quien lo escribe. Un año de `Time` son 365.2425 días y un mes, la doceava parte.

```zr
lapso := Instant:now() - inicio
```

**Cómo se guarda el tiempo.** `Time`, `Instant` y `DateTime` son por dentro un `i128` en nanosegundos, entero y alineado a 8. El tipo es cerrado: se crea con constructores como `Time:asMillis`, se lee con `.millis()` o `.totalMillis()`, y sus bytes nunca se ven. `==` compara el valor exacto. Al pasarlo a otra unidad, se redondea hacia abajo.

**El tiempo se importa.** Todo lo del tiempo (`Time`, `Instant` y `DateTime`) se importa de `zr:time`; no está en el preludio: `import { Instant, DateTime, Time } from "zr:time"`.

**Integer es un type.** `Integer` es un `type` con la lista de los enteros, no una interfaz: `type Integer = i8 | i16 | i32 | i64 | isize | u8 | u16 | u32 | u64 | usize`. `T: Integer` quiere decir que `T` es uno de esos, como las listas de tipos de los genéricos de Go.

**Operaciones de bits.** Los enteros tienen `&`, `|`, `^`, `<<` y `>>`, con `&=`, `|=`, `^=`, `<<=` y `>>=`. `bool` tiene `&`, `|` y `^`, que siempre miran los dos lados. Los dos lados tienen el mismo tipo, o uno que cabe en el otro, menos en un corrimiento, donde la cantidad puede ser cualquier entero.

```zr
permisos := LEER | ESCRIBIR
if permisos & ESCRIBIR != 0 { guardar() }
```

**Matemáticas.** Se importan de `zr:math`, como funciones sueltas o desde `Math`: `Math:max(a, b)` es lo mismo que `max(a, b)`. No son métodos del número, tampoco `abs`, `min`, `max`, `round` y `trunc`. Las constantes `PI`, `TAU` y `E` salen de ahí también.

```zr
import { sqrt, max, Math } from "zr:math"

sqrt(9.0)
max(a, b)
Math:max(a, b)
```

**Voltear los bits y escribir en binario.** `~x` voltea todos los bits de un entero, y `!` es para `bool` y para preguntar si un opcional está vacío. Un entero también se escribe en binario, `0b1010`. Cada tipo de número tiene sus límites, `i32:MAX` e `i32:MIN`, y un decimal se escribe con las cifras que quieras con `x.toFixed(2)`, que da un texto. Un tipo propio puede definir `[~]`.

```zr
sinEscribir := permisos & ~ESCRIBIR
```

## Texto

**Texto como arreglo de unidades de codificación.** Zerulean ofrece texto como tipo propio construido sobre un arreglo. En UTF-8 ese arreglo contiene bytes. El texto sigue las reglas de acceso y propiedad del arreglo, y añade operaciones que conservan su codificación.

Por qué: Puedes escribir texto directamente y seguir sabiendo qué unidades ocupa en memoria.

```zr
s.bytes()
```

**Codificaciones de texto y sus unidades.** Puedes elegir entre tres codificaciones. `utf8` guarda unidades de ocho bits (`u8`), `utf16` guarda unidades de dieciséis bits (`u16`) y `utf32` guarda una runa, un valor Unicode, por unidad de treinta y dos bits. En UTF-8 y UTF-16 una runa puede ocupar varias unidades.

**Nombre habitual del texto UTF-8.** `text` es el nombre habitual de `utf8`. Ambos designan el mismo tipo. `string` era el nombre anterior.

Por qué: El nombre debe ser claro incluso para quien se encuentra con UTF-8 por primera vez.

```zr
nombre: text = "Ana"
```

**Tipo rune para un valor Unicode.** Una `rune` ocupa cuatro bytes y representa un valor escalar Unicode, como la `ñ`. Un símbolo visible puede reunir varias runas, como el emoji de una familia. Los cuatro bytes corresponden al valor de tipo `rune`; ese mismo valor puede ocupar menos en un texto UTF-8.

```zr
letra: rune = 'ñ'
```

**Garantía de validez de los tipos UTF.** Un valor de `text`, `utf8`, `utf16` o `utf32` debe ser texto válido en la codificación que indica su tipo. Si necesitas conservar datos arbitrarios, puedes guardarlos en un arreglo de unidades como `byte[]`.

Por qué: El compilador se encarga de las diferencias entre Zerulean y el lenguaje de destino.

```zr
datos := s.toBytes()
```

**Interfaz común de las codificaciones UTF.** `UTF` es la interfaz común de `utf8`, `utf16` y `utf32`. Una interfaz expresa qué puedes pedirle a un valor con independencia de su tipo concreto.

**Funciones estáticas de conversión en Text.** `Text`, con mayúscula, es el tipo que agrupa las funciones para convertir entre representaciones de texto. Son estáticas, es decir, las llamas desde el propio `Text`. El tipo de un texto UTF-8 se escribe `text`, con minúscula. Son `Text:toUtf8`, `Text:toUtf16` y `Text:toUtf32`.

**Conversión entre codificaciones UTF válidas.** Al convertir texto válido entre UTF-8, UTF-16 y UTF-32 se conserva la secuencia de runas. La cantidad de unidades puede cambiar, pero ningún carácter produce un error de conversión. Estas conversiones se piden mediante `Text`.

Por qué: Las tres codificaciones pueden representar los mismos valores Unicode.

**Conversión comprobada de texto a número.** Puedes usar `as` para convertir texto a un tipo numérico. Obtienes el número si el contenido representa un valor que cabe en el tipo pedido, o un error si la conversión falla.

```zr
n, err := "42" as i32
```

**Unidad del índice y recorrido directos de UTF-8.** En `text` o `utf8`, `s.len()` cuenta bytes, `s[i]` lee un byte y `for b in s` recorre esos mismos bytes. Por ejemplo, `"ñ"` ocupa dos posiciones. Para recorrer runas puedes pedir `s.runes()`.

Por qué: El acceso directo sigue la unidad del arreglo sobre el que se construye el texto.

```zr
for b in s { usar(b) }
```

**Unidad de largo, índice y recorrido de UTF-16 y UTF-32.** El largo, los índices, el recorrido directo y las posiciones de un recorte usan las unidades del arreglo correspondiente. En `utf16` se cuentan unidades `u16`, así que un emoji puede ocupar dos posiciones. En `utf32` se cuentan runas. Un recorte que produce texto debe respetar los límites de las runas.

Por qué: El texto hereda el acceso del arreglo de su codificación.

```zr
s.len()
```

**Vistas de bytes, runas y grafemas.** `s.bytes()` y `s.runes()` permiten leer el texto original sin copiarlo. La primera vista expone bytes y la segunda permite recorrer runas. Se escriben con paréntesis porque son llamadas a métodos. La vista por grafemas, los caracteres tal como los percibe el lector, queda para después de v0.

```zr
for r in s.runes() { usar(r) }
```

**Copias modificables de las unidades de texto.** `s.toBytes()` crea un arreglo propio de bytes y `s.toRunes()` uno de runas. Puedes modificar esos arreglos y el texto original conserva su contenido. La copia por grafemas se aplaza junto con el soporte de grafemas.

Por qué: Así se pueden quitar o cambiar elementos en la copia.

```zr
datos := s.toBytes()
datos.pop()
```

**Modificación y crecimiento del texto según el acceso.** Un parámetro `s: text` presta una vista de lectura. Si eres dueño del texto o lo recibes como préstamo exclusivo (`s: &text`), puedes modificarlo y hacerlo crecer con sus métodos, siempre que siga siendo texto válido. Un parámetro `s: *text` recibe la propiedad.

```zr
agrega(s: &text) { s.push("!") }
```

**Propiedad y duración de un literal de texto.** Un literal como `"hola"` puede prestarse como vista durante toda la ejecución del programa. Al guardarlo en un campo dueño, el campo obtiene su propio texto sin pedir `clone`. Un acceso de solo lectura al literal no permite hacerlo crecer.

Por qué: Esta duración facilita generar Rust a partir de Zerulean.

```zr
saluda("hola")
```

**Operaciones que el texto hereda del arreglo.** El texto hereda las operaciones del arreglo de su codificación, como `len()`, `push()` y `pop()`, siempre que lo que quede siga siendo texto válido. Por eso `pop()` saca la última letra completa y no su último byte.

Por qué: Así se mantiene un núcleo pequeño con nombres que se reconocen al leer el código.

```zr
s.len()
```

**Extracción del último carácter con pop.** Si el texto contiene alguna runa, `s.pop()` quita la última y la devuelve completa. Por ejemplo, de `"añ"` sale `ñ` y queda `"a"`. Para quitar un solo byte puedes llamar a `pop()` sobre la copia que devuelve `s.toBytes()`.

Por qué: Al quitar la runa completa, el texto que queda sigue siendo válido.

```zr
ultima := s.pop()
```

**Recortes y escrituras que partirían una runa.** Un recorte que termina o empieza en medio de una letra se detiene. Por ejemplo, el primer byte de `ñ` no puede devolverse solo como texto UTF-8. Con `s.toBytes()` puedes recortar o modificar los bytes de una copia libremente. Tampoco puedes cambiar un byte suelto del texto con `s[i] = b`.

```zr
"ñ"[0..1]
```

**Unión de texto mediante suma o push.** `a + b` une dos textos y devuelve el resultado. Si tienes acceso para modificar `a`, `a.push(b)` añade el contenido de `b` al final de `a`.

```zr
saludo := "Hola, " + nombre
```

**Codificación resultante al unir textos distintos.** Al unir dos textos de codificaciones distintas, el resultado conserva la codificación del texto de la izquierda. El compilador avisa de que convierte el contenido de la derecha.

```zr
a + b
```

**Igualdad del contenido entre codificaciones.** `==` compara el contenido aunque los dos textos tengan codificaciones distintas. `===` compara la dirección de los dos valores.

```zr
a == b
```

**Métodos de recorte, división, reemplazo y cambio de mayúsculas.** La biblioteca ofrece `trim` para quitar espacios de los extremos, `split` para separar un texto, `replace` para reemplazar contenido y `toUpper` y `toLower` para pasar a mayúsculas o a minúsculas. Estos métodos se añaden a la interfaz `UTF` como extensiones para que sirvan con las tres codificaciones.

```zr
partes := linea.split(",")
```

**Comprobación de prefijos y sufijos.** La biblioteca incluye `startsWith` y `endsWith` para comprobar si un texto empieza o termina con otro. La decisión final incluye ambos métodos.

```zr
ruta.endsWith(".zr")
```

**Escritura de expresiones y llamadas interpoladas en texto normal.** En un literal de texto normal, escribe una expresión entre llaves para insertar su resultado. Puedes llamar a una función dentro de las llaves. La interpolación está activa sin prefijo y se abre directamente con `{`.

```zr
"Hola, {nombre()}"
```

**Protocolo de representación de un valor como texto.** Un tipo puede definir `[text]` para indicar cómo se representa uno de sus valores al interpolarlo. Los corchetes forman parte del nombre de este método especial. Su nombre anterior era `[string]`.

```zr
"{valor}"
```

**Llaves literales dentro de texto interpolado.** En texto normal, escribe `\{` para obtener una llave de apertura literal y `\}` para una de cierre. Así puedes incluir llaves en el resultado junto a una expresión interpolada.

```zr
"\{valor: {n}\}"
```

**Texto de varias líneas.** Un texto de varias líneas va entre comillas invertidas, e interpola con `{ }` como cualquier texto. Los espacios del principio de cada línea se cuentan desde la columna donde empieza la línea que lo abre: hasta ahí se quitan, y los que sobran se quedan.

```zr
query := `
SELECT *
  FROM users
`
// "SELECT *\n  FROM users"
```

**Secuencias de escape básicas.** En texto normal, `\n` representa un salto de línea y `\t` una tabulación. Para los demás escapes básicos se puede seguir la convención de C# y Rust. `\\` representa una barra invertida, `\"` una comilla doble, `\r` un retorno de carro y `\0` el carácter nulo. Estos cuatro quedaron como convenciones.

```zr
"nombre\tvalor\n"
```

**Sangría mal puesta en texto de varias líneas.** Una línea con menos sangría que la de apertura no es un error: queda pegada a la izquierda y el compilador da un warning.

**Escribir una letra por su número.** Una letra se escribe por su número con `\u` y siempre seis cifras, sin llaves y rellenando con ceros: `\u0000F1`, `\u01F600`.

Por qué: Una sola forma, sin llaves, y alcanza para todo Unicode.

**El texto que puede venir roto.** Un `text` o un `utf16` siempre es válido. Lo que puede venir roto de afuera vive en `byte[]` o `u16[]`. `datos as text` y `crudo as utf16` son estrictos: si está roto, el valor es `nil` y el error dice dónde. `Text:repair(datos)` devuelve siempre un texto, con lo roto cambiado por �, y junto a él un `Error?` que avisa si hubo que cambiar algo. `byte[]` y `u16[]` tienen `split`, `trim`, `replace`, `startsWith` y `endsWith`, como un texto.

```zr
s, err := Text:repair(datos)
```

**Buscar en un texto.** `s.contains(t)` dice si está y `s.indexOf(t)` da su posición, contada como `len()`, o `nil`. Las vistas del texto son `s.bytes()` y `s.runes()`, y las copias, `s.toBytes()` y `s.toRunes()`. Una runa se convierte a número y de vuelta con `as`, y un `rune[]` a texto también.

## Memoria

**Marcas de acceso en la firma y llamada sin marcas.** La firma de una función indica si recibe un dato para leerlo, modificarlo en exclusiva o quedárselo. En un parámetro, la marca va delante del tipo. En un método, va delante del tipo al que pertenece. La llamada se escribe igual en los tres casos.

```zr
buf.fill(10)
```

**Préstamo de lectura por defecto.** Un parámetro sin marca, o un método sin marca delante del tipo, toma prestado el valor para leerlo. El valor sigue perteneciendo a su dueño. Para modificarlo en exclusiva hay que esperar a que terminen los préstamos de lectura.

```zr
cantidad(xs: i32[]): usize => xs.len()
```

**Préstamo exclusivo para modificar.** `&` delante del tipo permite modificar el dato prestado. Mientras dure ese préstamo exclusivo, nadie más puede leer ni modificar el mismo dato. El dueño ve los cambios al terminar la llamada.

```zr
agregar(xs: &i32[]) { xs.push(1) }
```

**Entrega de propiedad con asterisco.** Con `*` delante del tipo, la función recibe la propiedad del valor y puede quedárselo. En un método, `*` delante del tipo indica que el método se queda con la instancia. Se descartaron `^` y `_` para ese uso.

Por qué: El signo `^` resulta extraño para indicar una entrega, y `_` recuerda un uso de Go que aquí se quiere evitar.

```zr
guardar(dato: *Dato) { guardarEnDisco(dato) }
```

**Un struct pequeño también se mueve.** Un struct se mueve siempre, por pequeño que sea: después de `b := a`, `a` ya no está. Para quedarte con los dos escribes `b := clone a`.

**Movimiento por asignación y uso posterior del origen.** Al asignar un valor que no se copia automáticamente, la variable de destino pasa a ser su dueña. Volver a usar el origen después del movimiento da error al compilar. Si necesitas dos valores independientes, pide la copia al asignar.

```zr
b := clone a
```

**Escritura de la copia explícita.** Para pedir una copia, escribe `clone` delante de la expresión que quieres copiar.

```zr
b := clone a
```

**Profundidad de la copia de valores con campos propios o compartidos.** Al clonar una estructura, se copian todos los datos que posee, incluidos los arreglos y las estructuras que contiene. Si un campo guarda una referencia compartida, la copia del campo sigue apuntando al mismo objeto.

```zr
equipo2 := clone equipo
```

**Origen único de un préstamo devuelto.** Si una función recibe un solo dato prestado, puede devolver un préstamo de ese dato sin escribir de dónde viene. Quien recibe el resultado solo puede usarlo mientras el dato de origen siga disponible.

**Movimiento parcial de un struct y reposición del campo.** Si eres dueño de una estructura y entregas uno de sus campos a una función, puedes seguir usando los demás campos. Para volver a usar la estructura completa debes reponer el campo que entregaste.

```zr
guardar(u.direccion)
u.direccion = nuevaDireccion
guardarUsuario(u)
```

**Préstamo o entrega de un elemento que sigue en el arreglo.** Un elemento que sigue dentro de un arreglo, si no se copia solo, no se le puede entregar a una función que se lo queda: como en Rust, no compila. Lo clonas o lo quitas del arreglo.

**Vistas sin copia al recortar texto o arreglos.** Un recorte de texto o de un arreglo produce una vista, es decir, acceso de lectura a una parte de los datos originales sin copiarlos.

Por qué: Así se facilita la traducción de Zerulean a Rust.

```zr
inicio := datos[0..3]
```

**Parámetros de texto y arreglos como vistas de lectura.** Un parámetro de texto o de arreglo sin marca recibe una vista de lectura sin copiar los datos. Con `&` puedes cambiar el contenido y hacerlo crecer. Con `*` recibes el valor como dueño.

Por qué: La distinción entre dueño y vista facilita generar Rust.

```zr
agregar(xs: &i32[]) { xs.push(4) }
```

**Dónde se guarda una vista y cuándo exige copia.** Puedes conservar una vista en una variable local, pasarla como parámetro o devolverla mientras su origen siga vivo. Un campo de texto o arreglo guarda sus propios datos. Para llenarlo desde una vista escribes `clone`; un literal no lo pide.

Por qué: Así las vistas se traducen directamente a Rust.

```zr
ruta := linea[4..10]
r := Solicitud { ruta: clone ruta }
```

**Warning por cambiarle el nombre a una variable.** Si `b := a` solo mueve el dato a otro nombre, el compilador avisa: es un rename, y no se obtiene nada a cambio.

```zr
b := a   // warning: solo le cambias el nombre a a
```

**Préstamo hasta el último uso.** Un préstamo local termina en su último uso, no al cerrar el bloque.

**Campo fijo entregado.** Un campo fijo no se puede reponer: si vas a necesitar el struct entero, entregas desde el principio una copia con `clone`.

**Rust como referencia en memoria.** Para las decisiones de memoria, la referencia es Rust.

**Lo que es de solo lectura.** Una vista de solo lectura se puede guardar en otra variable, que sigue siendo una vista. Para tener el dato propio hay que clonarlo.

**Avisos al definir una variable sobre otra.** Definir una variable a partir de otra da un aviso cuando solo le cambia el nombre a un valor que se mueve, y un error si después se usa la original.

**Qué se copia solo.** Solo se copian solos los números, `bool`, `rune`, los casos de un enum, que son como una referencia a su tabla, y las uniones hechas solo de eso o de literales. Nada más se copia solo: una tupla o un opcional también se mueven. Tampoco se copian solos los tipos de 0.1 que por dentro son un número: `@T`, `Time`, `Instant`, `DateTime` y `T[N]`. Para usarlos dos veces se escribe `clone`.

**Origen de un préstamo devuelto.** El origen de un préstamo devuelto no se escribe. El compilador lo saca del cuerpo, siguiendo el valor a través de renombres, extracciones y llamadas, y escribe por ti las etiquetas de Rust. Cuando no alcanza, porque el origen muere antes de que uses el resultado o porque no hay cuerpo que leer y la firma no permite saberlo (puede pasar en interfaces y tipos de callback), no compila: quien necesita un valor propio escribe `clone`.

Por qué: Rust pide escribirlo en la firma (`<'a>`); C no lo revisa y el programa falla al correr; Swift lo evita contando referencias de todos los objetos. Zerulean lo deduce, y donde no alcanza pide el `clone` a la vista.

**ref envuelve de verdad.** `ref x` mete `x` en una caja compartida y te da una manija; `x` pasa a la caja y ya no se usa. Es el atajo de `Ref:new(x)`, que sigue la convención de `Tipo:new`. Otra manija a la misma caja se pide con `ref` sobre una manija, y todas llegan a la caja sin capas. `b := a` mueve la manija, como cualquier otro dato. `Ref:new(a)`, con `a` ya compartida, crea una caja nueva que guarda la manija y da un `Ref<Ref<T>>`.

```zr
a := ref Contador { n: 0 }
b := ref a
```

**Tres clases de referencia.** Hay tres manijas, cada una con su palabra y su tipo: `ref` (`Ref<T>`), la caja compartida; `vref` (`VRef<T>`), una manija de solo lectura a una caja que otros escriben; e `iref` (`IRef<T>`), una caja congelada que nadie escribe nunca. Se crean con `Ref:new`, `VRef:new` e `IRef:new`. `VRef` es la base común: tiene solo la portilla `read`, que comparten las tres. `VRef:new` acepta un `Ref` o un `IRef`, y un `vref` nunca da un `ref`, porque le falta `write`.

**El iref se lee directo.** `IRef<T>` es un struct con `pub read!: RefLock<T>` y `pub v!: T`. Se lee directo con `.v`, sin candado, y nunca presta su `v` con `&`, como el `Arc` de Rust. Su portilla `read` existe para que sirva donde se pide leer, y su `lock` no toma nada; con el `iref` en la mano, `lock i.read` sobra y el compilador avisa. Está congelado también por dentro, salvo lo que trae su propio candado o es atómico.

```zr
pub struct IRef<T> {
  pub read!: RefLock<T>
  pub v!: T
}
```

**Un iref está congelado por fuera.** Como el `Arc` de Rust, los campos de un `iref` no cambian, pero lo que adentro tiene su propio candado, como un `Ref`, sigue funcionando con él y se escribe con un `lock`.

**Clonar una manija.** `clone` sobre una referencia da otra manija del mismo tipo, sin tomar el candado: de un `ref` sale un `ref`, de un `vref` un `vref` y de un `iref` un `iref`, como el `Arc::clone` de Rust.

**== y === entre manijas.** `==` compara lo que el objeto tiene a la vista, sin leer lo que está detrás de un candado: entre dos manijas, eso dice si apuntan a la misma caja. `===` compara la dirección de los dos objetos, así que dos manijas de la misma caja dan `false`. Si un tipo quiere comparar otra cosa, define su `[==]`.

```zr
a := ref 5
b := ref a
mismaCaja := a == b      // true
mismaManija := a === b   // false
```

**Box para guardar aparte.** Un struct no puede tener un campo de su mismo tipo, porque guarda sus campos en línea. Para una lista, un árbol o un AST, el enlace se escribe con `Box<T>`, que se crea con `Box:new(valor)` y se lee llamándolo, con `[call]`, como una función. `Box` es seguro y no tiene que ver con `mem`: es un struct escrito en Zerulean normal que guarda una función que devuelve el valor. Su `[call]` presta lo guardado cada vez que se llama.

```zr
struct Nodo {
  valor: i32
  next: Box<Nodo>?
}
```

**Punteros con @.** `@T` es el tipo de una dirección, `@x` la dirección de `x` y `p@` lo que hay en ella. Tomar y pasar una dirección es libre; seguirla pide `unsafe`.

**Bloques y funciones unsafe.** `unsafe` es un bloque y también una marca delante de una función. Una función `unsafe` solo se llama desde un bloque `unsafe`, y el requisito termina en el bloque: una función segura puede usarla dentro de su propio `unsafe { }` sin volverse `unsafe` ella.

**mem es una instancia.** `mem` es la puerta directa a la memoria del sistema, para el código de bajo nivel; lo seguro para guardar aparte es `Box:new`. No es una pieza especial del compilador: es una constante escrita en Zerulean, `pub mem! := SystemMem {}`, que se importa de `zr:memory`. A cada memoria se le pide directo: `arena.create(valor)`. Se quita la opción `{ allocator: arena }`.

```zr
import { mem } from "zr:memory"
```

**Memory, la interfaz de las memorias.** `Memory` es una interfaz explícita con lo mínimo: apartar un pedazo de memoria y devolverlo. `create`, `alloc` y sus versiones `try` son extensiones de `Memory`, escritas una sola vez, y las tiene cualquier memoria. `SystemMem` es la del sistema y `ArenaMem` la arena, que se crea con `ArenaMem:new()`. Cualquiera puede escribir la suya. Una función recibe `m: Memory`, y quien la llama decide de dónde sale la memoria.

```zr
cargar(m: Memory) { a := m.create(5) }
```

**Cómo empiezan los elementos de mem.alloc.** `mem.alloc<T>(n)` sigue las reglas de los arreglos: `n` es la capacidad y, sin nada más, el trozo empieza vacío. Para que empiece con valores se le da `{ fill: valor }` o `{ map: (i) => … }`. Solo se lee hasta el largo, y el largo solo crece al escribir. Al soltarse, cada elemento hasta el largo corre su `[dispose]` una vez, del primero al último, como en Rust, y después se libera la memoria.

```zr
xs := mem.alloc<i32>(10, { fill: 0 })
```

**Casos límite de mem.** Un tipo de tamaño cero no pide memoria. Con `n = 0` se obtiene un trozo vacío. Si `n × tamaño` se desborda, el programa se detiene como cuando falta memoria, y `tryAlloc` da `nil`. El nombre `mem` se queda.

**mem.create sigue.** `mem.create(valor)` sigue existiendo y no es lo mismo que un `Box`: es el dueño de bajo nivel que sale de un asignador, mientras que `Box` es el enlace seguro.

**Las portillas de una manija.** Cada manija tiene sus portillas como campos fijos: `read`, un `RefLock<T>`, y, solo en un `ref`, `write`, un `RefLock<&T>`. Las dos llevan al mismo dato y al mismo candado. Se van `read()` y `own()` como métodos y `Readonly<T>`.

```zr
pub struct Ref<T> {
  pub read!: RefLock<T>
  pub write!: RefLock<&T>
}
```

**Sin marca solo lee.** Lo prestado sigue la regla de los parámetros, también como argumento de un tipo: sin marca, solo se lee; con `&`, se cambia (`RefLock<&T>`). Lo de solo leer vale también para sus campos: no se asigna un campo, no se hace `push` en un arreglo de adentro ni se llama un método `&`. Vale para parámetros, portillas e `iref`, no para las variables propias. Una portilla de escritura recibida sin `&` deja escribir dentro de su `lock`: el permiso lo da el `lock`, como el `RwLock::write(&self)` de Rust. De un `vref` no se vuelve a un `ref` ni a un `iref`.

**Pasar y clonar una portilla.** Una función que solo lee pide la portilla de lectura, y le sirve cualquiera de las tres manijas. Pasar `r.read` la presta mientras dura la llamada. Clonar una portilla da otra manija con el mismo permiso, que mantiene viva la caja y se puede guardar o mandar a otra tarea.

```zr
total(r.read)
lector := clone r.read
```

**Ref sobre un iref no compila.** `ref` sobre un `iref` no compila, porque ya es una caja. Otra manija de un `iref` se pide con `clone`.

**Cuándo está completo el bajo nivel.** El bajo nivel está completo cuando alguien puede escribir en Zerulean su propio `Ref`, su propia `Queue` y su propio `Topic`, como pasa en Rust.

**Qué habilita unsafe.** `unsafe` habilita una lista cerrada: seguir un `@`, llamar una función marcada `unsafe`, tomar un `lock` sobre una dirección guardada de antes y tocar una variable del módulo que cambia sin `lock`. Todo lo demás se sigue comprobando.

**Dos niveles de unsafe.** `unsafe` funciona como `checked`: recibe el bloque o unas opciones y el bloque. El nivel por defecto, `structured`, trabaja con memoria con estructura; `unstructured` incluye todo lo anterior y la memoria sin estructura: ver bytes, memoria sin iniciar, direcciones sacadas de un número, leer bits como otro tipo, assembly y llamar a C por su ABI. Una función marcada en un nivel solo se llama desde ese nivel o uno más alto. Los niveles marcan qué revisar, no son una barrera.

```zr
unsafe { x := p@ }
unsafe({ level: "unstructured" }) { … }
```

**El poder del bajo nivel.** El poder del bajo nivel llega como funciones `unsafe`, copiadas de Rust: moverse por las direcciones, sacar una dirección de un número, ver la memoria como bytes, *volatile*, assembly y llamar a C por su ABI. Con ellas Zerulean escribe drivers y su propia biblioteca sin depender de terceros.

**Atributos con #[…].** Un atributo es una línea `#[…]` delante de una declaración, como en Rust. No se escribe con `@`, porque `@` son los punteros. `#[sglthrd]`, de *single thread*, marca un tipo que solo sirve en un hilo: el compilador no lo deja salir del suyo. Solo se marca eso; lo demás cruza sin marca. `#[layout("c")]` acomoda los campos como en C, para llamar a C por su ABI, como el `#[repr(C)]` de Rust.

```zr
#[sglthrd]
pub struct MiRc<T> {
  caja: @Caja<T>
}
```

**Asm, el assembly.** `Asm` se importa de `zr:asm`. `Asm:exec<T>("…")` corre instrucciones del procesador, en `unstructured`; las variables entran con `{nombre}` y el resultado sale en `{out}`. `Asm:arch()` es un enum con la familia de procesador para la que se compila y se resuelve al compilar: solo queda su rama. `Asm:has("…")` pregunta al correr si el procesador trae una instrucción especial. `asm` deja de ser una palabra del lenguaje.

```zr
Asm:exec<u64>("add {out}, {a}, {b}")
```

**Nada se clona solo.** Zerulean no clona por su cuenta para conservar un dato. Lo que da algo nuevo porque eso es lo que se le pide, como `fill` o `toSorted()`, sí lo copia. Cuando hace falta otro valor propio se escribe `clone`; si falta, no compila, y el error dice dónde ponerlo. Vale igual al volver a usar un dato entregado con `*`, al guardar una vista en un campo y al usar un préstamo después de que murió su origen.

```zr
guardar(clone dato)
leer(dato)
```

## Funciones

**Declaración de una función con nombre.** Para declarar una función con nombre, escribe el nombre seguido de los parámetros entre paréntesis. Si lleva una marca de visibilidad, esta va antes del nombre. No hace falta una palabra como `fn`.

Por qué: No se vio qué necesidad cubriría una palabra adicional.

```zr
sumar(a: i32, b: i32): i32 { return a + b }
```

**Ámbito de declaración de funciones con nombre y anónimas.** Las funciones con nombre se declaran en el nivel superior del archivo. Dentro de otra función puedes escribir una función flecha anónima y guardarla en una variable local.

```zr
doble := (n: i32) => n * 2
```

**Tipo de retorno en la firma de función.** Para indicar qué tipo devuelve una función o un método, escribe `:` y el tipo después del paréntesis que cierra los parámetros.

```zr
doble(n: i32): i32 { return n * 2 }
```

**Retorno explícito en cuerpos entre llaves.** En una función con cuerpo entre llaves, escribe `return` para devolver un valor. Una expresión al final del cuerpo no se devuelve por sí sola.

```zr
doble(n: i32): i32 { return n * 2 }
```

**Funciones y métodos con cuerpo de una expresión.** Una función con nombre o un método puede tener una sola expresión como cuerpo. Escribe `=>` después de la firma para devolver el valor de la expresión.

```zr
doble(n: i32): i32 => n * 2
```

**Cuerpo y resultado de una función flecha.** Una función flecha con una expresión después de `=>` devuelve su resultado. Si después de `=>` abre llaves, es un cuerpo normal y devuelve con `return`.

```zr
doble := (n: i32) => n * 2
```

**Los datos de un callback.** Un callback que se guarda o se devuelve se queda con los datos que usa, porque no se sabe cuándo se va a llamar. Afuera ya no están; si los necesitas, los clonas antes. Si el callback corre ahí mismo, como en `map`, se comporta como cualquier bloque y no pierdes nada.

```zr
copia := clone dato
alGuardar(() => leer(copia))
leer(dato)
```

**Parámetros variádicos y expansión de arreglos.** Cualquier función puede aceptar una cantidad variable de argumentos. Solo el último parámetro puede escribirse como `...nombre: T[]`. Dentro de la función es una vista de lectura. En la llamada puedes escribir varios valores o usar `...` para pasar los elementos de un arreglo.

Por qué: Es una convención conocida que sirve para cualquier función.

```zr
contar(...xs: i32[]): usize => xs.len()
n := contar(...numeros)
```

**Decir qué devuelve una función.** Una función con nombre siempre dice qué devuelve; si no dice nada, es que no devuelve nada. En una función flecha no hace falta, porque se entiende por su expresión. Ahí el tipo se puede escribir si quieres forzar uno, o meter el valor en otro tipo más general, como una interfaz.

```zr
doble(n: i32): i32 { return n + n }
ys := xs.map((x) => x + 1)
```

**Tipo de una función.** El tipo de una función se escribe como en TypeScript, con paréntesis y flecha: `(x: i32) => i32`. Es la forma definitiva.

**Una flecha puede ser void.** Una flecha puede no devolver nada, como en TypeScript: `if listo => guardar()` vale aunque `guardar` sea `void`.

**void.** `void` es un tipo y una palabra del lenguaje: dice que no hay ningún valor. Se escribe donde va un tipo, como en `(): void`, `() => void`, `Result<void>` o `Async<void>`. Por ser palabra del lenguaje, no sirve de nombre para una variable, una función ni un campo. `void?` no existe, porque no hay ningún valor que dejar en `nil`.

```zr
avisar(f: (n: i32) => void): void { f(1) }
```

## Bloques

**Forma común y nombre de los bloques.** La pieza se llama bloque. Puede llevar una cabecera que indica qué hace, una etiqueta con `#`, los argumentos que correspondan, un cuerpo y un `rescue` para atender un fallo. En una función, su propio nombre encabeza el bloque.

Por qué: Aprender a leer una cabecera sirve también para los demás bloques.

```zr
for#filas fila in filas { procesar(fila) }
```

**Relación entre bloque y ámbito.** Todo bloque abre un ámbito, es decir, una parte del programa donde se pueden usar los nombres declarados allí. También hay ámbitos que no son bloques.

**Bloque independiente como ámbito propio.** Puedes abrir un ámbito en medio del código con un par de llaves. Lo que declares dentro deja de estar disponible al salir. También puedes darle un nombre al bloque.

```zr
{ copia := origen
  usar(copia) }
```

**Familias de bloques según cómo entregan el resultado.** `if`, `for` y `match` controlan qué código se ejecuta y pueden entregar un valor directamente. `async`, `fiber` y `thread` entregan una tarea de tipo `Async<T>`, cuyo resultado es de tipo `T`. `checked` tiene un tratamiento propio porque entrega el resultado de la cuenta junto con un posible error.

```zr
t := async calcular()
```

**Etiquetas para nombrar un bloque y dirigirle una salida.** Para nombrar un bloque, añade `#nombre` a la palabra que lo abre o escribe `#nombre` delante de las llaves si es un bloque suelto. Desde dentro, `return#nombre` entrega el control y, si corresponde, el valor a ese bloque. Con `break#nombre` puedes salir de un bucle o de un `match` sin resultado.

```zr
for#filas fila in filas { for dato in fila { if dato == 0 { break#filas } } }
```

**Retorno directo a la función desde otro bloque.** Dentro de un bloque que recibiría un `return`, puedes escribir `return#` sin etiqueta para salir directamente de la función que estás escribiendo. Después de `#` puede ir el valor que devuelve la función. No sirve dentro de `defer`, que no puede devolver nada.

Por qué: Repetir el nombre de la función obligaría a cambiar también esas salidas al renombrarla.

```zr
return# error("dato inválido")
```

**Anidamiento de encabezados que comparten cuerpo.** Varias cabeceras seguidas pueden compartir el cuerpo que aparece al final. Se leen de izquierda a derecha. La de más a la izquierda envuelve a la segunda y así sucesivamente.

```zr
thread for x in xs { procesar(x) }
```

**Destino de return según quién espera el resultado.** Cuando se usa el resultado de un bloque, un `return` dirigido a ese bloque entrega el valor a quien lo espera. Un `if` que solo ejecuta código deja pasar el `return` hacia el destino exterior que corresponda. Una etiqueta permite elegir el destino explícitamente.

```zr
n := if listo { return 1 } else { return 0 }
```

**Inferencia del resultado con caminos sin valor.** Si todas las rutas por las que un bloque puede terminar entregan un valor de tipo `T`, su resultado es `T`. Si unas entregan valor y otras terminan sin él, el resultado es `T?`, que admite `nil`.

```zr
n := if listo => 1
```

**Exigencia de retorno en todos los caminos al anotar el tipo.** Si anotas un resultado de tipo `T`, cada camino que termina normalmente debe entregar un `T`. Con `T?` admites que algunos caminos terminen sin valor.

```zr
n: i32 = if listo => 1 else => 0
```

**Lugar de la anotación de tipo del resultado de un bloque.** Puedes escribir `: Tipo` en la cabecera que genera el valor o indicar el tipo en la variable que lo recibe. En una cadena de cabeceras puedes anotar cualquiera que produzca ese valor.

```zr
nombre := if(listo): text { return "sí" } else { return "no" }
```

**Tipo anotado en bloques que envuelven el resultado.** En un bloque que envuelve el resultado, el tipo de la cabecera describe lo que produce el cuerpo. Con un cuerpo de tipo `i32`, `async`, `fiber` y `thread` dan una tarea de tipo `Async<i32>`. En `checked`, el mismo tipo de cuerpo da un `Result<i32>`.

```zr
t := async(): i32 { return 1 }
```

**Flecha de valor en los bloques de flujo.** En un bloque de flujo, `=> expresión` entrega el valor de esa expresión como haría un `return`. Se puede usar en las ramas de `if` y `match`, y también en el cuerpo de `for`. Si nadie espera el valor del bloque, la flecha ya no hace de `return`: solo ejecuta su expresión. Un `return` explícito sí sigue saliendo hacia afuera.

```zr
signo := if n < 0 => -1 elif n > 0 => 1 else => 0
```

**Destino del valor con una o varias flechas encadenadas.** Si cada bloque tiene una flecha, su resultado pasa al bloque inmediatamente exterior. Si encadenas las cabeceras y escribes una sola flecha al final, el valor llega directamente a la expresión que lo necesita. Si hay un `??`, ese operador recibe el resultado antes de la asignación.

```zr
existe := (for fila in filas for n in fila if n == x => true) ?? false
```

**Llamada o bloque al lanzar una tarea.** Para ejecutar una función como tarea, escribe `async f()`, `fiber f()` o `thread f()`. La llamada ya aporta el bloque que se ejecuta. Para un cálculo suelto se escribe un cuerpo entre llaves.

Por qué: Una llamada directa ya identifica el cuerpo de la función.

```zr
t := async { return a + b }
```

**Ternario e if compacto.** Puedes elegir entre dos valores con el ternario `condición ? a : b` o con un `if` compacto. Con `elif`, el `if` compacto también admite más de dos ramas.

Por qué: El ternario es la forma ligera del caso de dos ramas.

```zr
n := listo ? 1 : 0
```

**Escritura de las ramas alternativas con elif y else.** Para probar otra condición después de un `if`, escribe `elif`. Para el caso restante, escribe `else`.

```zr
signo := if n < 0 => -1 elif n > 0 => 1 else => 0
```

**Paréntesis en las condiciones de control.** Los paréntesis son opcionales alrededor de la condición de `if`, del recorrido o condición de `for` y del valor que examina `match`.

```zr
if listo { guardar() }
```

**Selección de ramas con match.** Usa `match` para elegir una rama según el valor. Puede ejecutar una acción o producir un resultado. Las llaves permiten escribir varios pasos en la misma rama.

Por qué: Así se puede elegir entre varios casos y escribir lógica dentro de una rama.

```zr
n := match x { 0 => 1
  else => x }
```

**Varios valores en una rama de match.** En un `match`, separa con comas los valores que deban elegir la misma rama.

```zr
n := match x { 1, 2, 3 => 0
  else => x }
```

**Entrega del valor de una rama de match.** Si el `match` produce un valor, una rama con una sola expresión lo entrega con `=>`. En una rama con llaves puedes hacer varias operaciones y entregar el resultado con `return`.

```zr
n := match x { 0 => { registrar(x)
  return 1 }
  else => x }
```

**Destino de break sin etiqueta.** Sin etiqueta, `break` sale del bucle o del `match` más cercano al que pueda dirigirse. Un `if` entre el salto y su destino deja pasar el `break`.

```zr
for x in xs { if x == 0 { break } }
```

**Terminación de las ramas de un match sin valor.** En un `match` usado para ejecutar acciones, la rama termina por sí sola. Puedes escribir `break` para salir antes. Omitirlo no ejecuta la rama siguiente.

```zr
match x { 0 => guardar()
  else => cerrar() }
```

**Cobertura de los casos de un enum en match.** Un `match` sobre un `enum`, un tipo con casos nombrados, debe cubrir todos sus casos. Puedes nombrarlos uno por uno o usar `else` para cubrir los restantes.

```zr
n := match color { Rojo => 1
  else => 0 }
```

**Claves de enum sin prefijo en las ramas.** Dentro de un `match` sobre un `enum`, puedes escribir el nombre del caso sin repetir el nombre del tipo, como en Java.

Por qué: El tipo que se está examinando ya identifica de qué enumeración viene el caso.

```zr
match color { Rojo => parar()
  else => seguir() }
```

**Falta de coincidencia en un match de números o texto.** Un `match` sobre números o texto puede omitir `else`. Si nada coincide, no se ejecuta ninguna rama y, si se recoge un resultado opcional, se obtiene `nil`. Si el destino exige un valor que no puede ser `nil`, el compilador debe comprobar que todos los caminos lo entregan.

Por qué: Con números o texto puede haber valores sin enumerar. Si solo se quieren ejecutar ciertas acciones, es válido que ninguna corresponda.

```zr
n: i32 = match codigo { 200 => 1
  else => 0 }
```

**El valor en la rama de un tipo.** Dentro de la rama de un tipo en un `match`, el valor ya se usa como ese tipo con su mismo nombre: en la rama `Circulo`, `figura.radio` funciona. No se le da otro nombre.

**For como forma general de bucle.** El bucle general de Zerulean se escribe con `for`, como en Go. Puedes recorrer elementos o un rango, repetir mientras se cumpla una condición o escribir `for { … }` para repetir hasta que el cuerpo dé una salida.

Por qué: Go cubre esos usos con una sola palabra.

```zr
for pendiente() { procesar() }
```

**Recorrido con posición y con tuplas.** Con `for x in xs` recibes el elemento. Si también quieres su posición, va al final: `for x, i in xs`. Si el elemento es una tupla, los paréntesis la abren: `for (k, v) in m`, y con posición `for (k, v), i in m`.

```zr
for x, i in xs { mostrar(x, i) }
for (k, v) in edades { stdo.line("{k}: {v}") }
```

**Tipo del índice entregado por for.** El índice de `for v, i in xs` tiene tipo `usize`, el entero sin signo que se usa para tamaños e índices. Puedes compararlo directamente con el resultado de `xs.len()`.

Por qué: El tamaño y las posiciones se refieren al mismo recorrido.

```zr
for v, i in xs { usar(v, i) }
```

**Rangos con extremo incluido o excluido.** El rango `a..b` empieza en `a` y excluye `b`. El rango `a..=b` incluye ambos extremos. Así, `0..10` llega a 9 y `0..=10` llega a 10.

```zr
for i in 0..=10 { usar(i) }
```

**Destino de continue con o sin etiqueta.** `continue` pasa a la siguiente vuelta del `for` más cercano. Con `continue#nombre` eliges qué bucle debe pasar a su siguiente vuelta, aunque estés dentro de otro.

```zr
for#filas fila in filas { for n in fila { if n == 0 { continue#filas } } }
```

**Primer return como resultado de un for.** Cuando usas un `for` como valor, el primer `return` dirigido al bucle termina el recorrido y entrega su resultado. Si el recorrido acaba sin alcanzar ninguno de los retornos posibles, obtienes `nil`.

```zr
primero := for n in numeros { if n > 0 { return n } }
```

**Diagnóstico de break en un for usado como valor.** Si alguien espera el resultado de un `for`, el compilador debe señalar todo `break` que pueda terminar ese recorrido sin entregarlo. Si el tipo exigido tampoco admite `nil`, esa salida incumple el tipo.

Por qué: Un `break` puede dejar sin valor a quien espera el resultado.

**Ámbito de ejecución de defer y destino etiquetado.** `defer` deja trabajo para la salida del ámbito donde lo escribes. Dentro del cuerpo de un `for` se ejecuta al cerrar esa vuelta. Con `defer#nombre` puedes elegir el ámbito cuyo cierre debe disparar el trabajo. Dentro de un `for`, cada vuelta que pasa por el `defer#nombre` registra uno, y al cerrar corren todos, del último al primero, como en Go.

```zr
for archivo in archivos { defer archivo.cerrar()
  leer(archivo) }
```

**Aplicación directa de defer a una llamada.** Puedes dar a `defer` una llamada directamente. `defer cerrar()` programa esa llamada para cuando se cierre el ámbito. Es un bloque sin llaves, como `async f()`: `defer f(x)` y `defer { f(x) }` son lo mismo, y los argumentos se leen al cerrar el ámbito, no al escribir el `defer`. Por eso, si el bloque solo tiene la llamada, el compilador avisa que sobran las llaves.

Por qué: La función ya aporta el bloque que se quiere ejecutar.

```zr
defer cerrar()
```

**Composición de defer y async en ambos órdenes.** `defer async cerrar()` espera a la salida del ámbito para lanzar la tarea. `async defer cerrar()` lanza la tarea en ese punto y programa `cerrar()` para la salida del ámbito de la propia tarea. Los dos órdenes son válidos.

```zr
defer async cerrar()
```

**Return con o sin valor dentro de defer.** Un `return` sin valor termina solo el cuerpo de `defer`. Un `return` con valor dentro de ese cuerpo da error de compilación. El trabajo diferido no puede sustituir lo que la función ya decidió devolver.

Por qué: El trabajo diferido se ejecuta cuando su ámbito ya está saliendo.

```zr
defer { if cerrado { return }
  cerrar() }
```

**Operaciones aritméticas que comprueba checked.** `checked` comprueba los límites de la aritmética entera. Si una operación se desborda o divide por cero, puedes recibir el fallo como un valor de error. El cuerpo puede contener bucles y otras instrucciones.

Por qué: Así se pueden manejar los límites conocidos de la máquina sin escribir a mano la comprobación de cada operación.

```zr
n, e := checked { return a * b }
```

**Hasta dónde revisa checked.** `checked` revisa solo las cuentas escritas en su propio bloque. Si adentro se llama a una función, lo que esa función calcula no se revisa, porque es otro scope. Para entrar se usa el parámetro de profundidad: con `depth: 1` entra a las funciones que se llaman desde ahí.

```zr
n, e := checked({ depth: 1 }) doble(x)
```

**checked delante de una llamada.** `checked doble(x)` es lo mismo que `checked { return doble(x) }`: un bloque que llama a una función. Ninguna de las dos revisa lo que pasa dentro de `doble`.

**Resultado y destino de return dentro de checked.** Cuando recoges el resultado de `checked`, el `return` del cuerpo entrega el valor de la cuenta al bloque. Por fuera recibes un `Result`, que se desarma en dos valores opcionales. Si la cuenta sale bien, recibes el valor y `nil`. Si ocurre un fallo matemático comprobado, recibes `nil` y el error.

```zr
n, e := checked { return a / b }
```

**Aplicación de lock a una llamada directa.** Puedes escribir una llamada directamente después de `lock(pieza)`. El candado de la pieza se mantiene mientras se ejecuta esa llamada, igual que si fuera el cuerpo entre llaves.

```zr
lock(app.cache) app.cache.add(x)
```

**Lanzar y esperar dentro de lock.** Dentro de un `lock` puedes lanzar tareas, pero en v0 no puedes esperar: ni a una tarea ni a nada de afuera. Se espera antes o después. Tampoco se hace `yield` con un permiso tomado. La promesa de poder esperar adentro con `lock(cache, { wait: true })` quedó reemplazada por esa regla; si algún día hace falta sostener un permiso a través de una espera, el lugar sería un semáforo.

```zr
lock(cache) {
  cache.push(dato)
  async avisar()
}
```

**Error devuelto por lock ante un bloqueo mutuo.** Si dos tareas se quedan trabadas esperando el candado de la otra, una de las dos recibe un error en su `lock` y la otra sigue. Pasa igual en producción, con la lógica de las bases de datos: solo se revisa cuando un `lock` lleva rato esperando, para que no cueste nada cuando todo va bien.

Por qué: Para que el programa pueda reconocer que dos tareas se están esperando mutuamente.

**Un lock sobre varios datos.** `lock` recibe un dato o una tupla de datos, y el cuerpo corre cuando los tiene todos. La tupla se escribe ahí mismo, dentro del `lock`: solo señala los datos, no los guarda ni los mueve.

```zr
lock((cache, counter)) {
  cache.push(dato)
  counter.n += 1
}
```

**Un lugar fijo para las opciones.** En las palabras y los métodos que trae Zerulean, primero va lo que se recibe y las opciones van siempre al final. Si lo que se recibe son varias cosas, van juntas en una tupla o un arreglo, para que las opciones no se corran de lugar. Las funciones que escribe cada quien no tienen esta regla: ahí un espacio es solo una forma de agrupar y va en cualquier puesto.

Por qué: Cuando algo empieza a variar sin control, nada te protege de los errores al escribir.

```zr
lock((a, b), { entry: "immediate" }) { }
```

**Qué puede hacer un bloque con los datos de afuera.** Un bloque puede leer y cambiar los datos de afuera sin declarar cuáles usa. `if`, `match`, `for` y los demás se comportan igual. Solo cambia si el bloque es `async`, `fiber` o `thread`: ahí el dato pasa a ser de la tarea.

Por qué: No se sabe cuánto va a durar una tarea, así que no se le puede prestar nada. Los demás bloques terminan antes de seguir. PHP sí obliga a declarar, con `use`, porque sus funciones no ven nada de afuera y porque con `$$nombre` no puede saber qué variables se van a usar; en Zerulean no pasa ninguna de las dos cosas.

**El error de deadlock es un valor.** Cuando `lock` detecta un deadlock, lo entrega como un error esperado, no como un fallo para `rescue`. Un deadlock en un `lock` se puede esperar; `rescue` es para lo que no se espera.

Por qué: Un objeto de error es más fácil de atender que un rescue entero.

**return# dentro de una tarea o un callback.** Dentro de una tarea o de un callback, `return#` es válido y no es un error, pero llega solo hasta la tarea o el callback, que son su tope. No puede subir a la función de afuera.

Por qué: Una tarea o un callback están desconectados del flujo síncrono: cuando corren, la función de afuera puede haber terminado ya.

**Los dos scopes de un for.** Un `for` tiene dos scopes: el de su cabecera, escondido, que guarda los valores de la cabecera y dura todo el recorrido, y el del cuerpo, que se abre en cada vuelta. La etiqueta del `for` nombra el de la cabecera, así que `defer#etiqueta` corre al terminar el recorrido, una vez por cada registro.

Por qué: Así lo manejan Go (también en sus `if`) y casi todos los lenguajes.

**Flecha en un bloque que nadie espera.** La flecha entrega su valor al bloque, no a la función. Si nadie espera el valor del bloque, el bloque es `void`, como un `match(): void`: cada flecha solo ejecuta su expresión, el valor se descarta y no se revisa su tipo, y el programa sigue después del bloque. `for x in xs => registrar(x)` recorre todo aunque `registrar` devuelva algo. Para salir de la función se escribe `return` entre llaves.

Por qué: Una línea hace lo que parece. Es el `=>` de un `match` de Rust y el `->` de un `when` de Kotlin. Se descartó que la flecha fuera siempre un `return` que sale de la función, porque `for x in xs => avisar(x)` se detendría en la primera vuelta. La flecha solo se distingue de `return` cuando nadie espera el valor. El compilador siempre puede saber si alguien espera el valor, porque está escrito.

```zr
for x in xs => registrar(x)
```

**Los defer corren siempre.** Los `defer` corren siempre que se cierra su scope, haya salido bien o mal: al terminar normal, con `return`, `break` o `continue`, y también cuando sube un fallo (`raise` o una limitación). Corren antes que el `rescue` del mismo bloque. Si un `defer` falla, los demás corren igual. Si ya subía un fallo y un `defer` también falla, el `rescue` recibe el último y el primero queda encadenado; si nadie lo atiende, el mensaje muestra los dos. No los corren `stdp.exit` ni las tareas cortadas al terminar `main`.

Por qué: Es lo que hace Go: los `defer` corren también durante un `panic`, `recover` vive dentro de un `defer`, un `defer` que falla no impide los demás y el último `panic` es el que se recupera, con los anteriores impresos en cadena. Java entrega la causa original y pega el fallo del cierre como suprimido; en Zerulean no hace falta, porque el fallo del cierre se atiende con el `rescue` del propio `defer`.

**match en vez de switch.** La selección de ramas se llama `match`, no `switch`. Hace lo mismo que antes: ramas con `=>`, sin caída de una rama a la siguiente, y puede entregar un valor o ser `void`. El nombre anterior, `switch`, venía de Java, de donde solo interesaban las ramas con flecha.

Por qué: Es el nombre de Rust y describe lo que hace. Ninguna regla dependía del nombre. Se descartó `when`, de Kotlin.

```zr
n := match x {
  0 => 1
  else => x
}
```

**Las palabras reciben un solo valor.** Una palabra del lenguaje (`ref`, `clone`, `async`, `thread`, `checked`, `lock`…) recibe un solo valor, sin paréntesis de llamada. Si son varias cosas, ese valor es una tupla, y las opciones van al final de la tupla, o solas entre paréntesis: `lock a { }`, `lock (a, b) { }`, `lock((a, b), { token: t }) { }`.


## Errores y nil

**Errores ordinarios como valores y fallos excepcionales.** Una función comunica los errores habituales como valores, al estilo de Go. Puede devolver el resultado y el error por separado. Para un fallo excepcional que interrumpe la ejecución existen `raise` y `rescue`.

Por qué: Así se puede manejar un dato inválido en el mismo camino que lo recibe, sin que una asignación normal interrumpa el programa.

```zr
k, e := entrada as Tipo
```

**Tipo del error que puede faltar.** Escribe `Error?` si una función puede devolver un error o indicar con `nil` que la operación salió bien. El signo `?` corresponde al tipo del error, independientemente del tipo del otro resultado.

Por qué: El caso de éxito tiene que poder expresarse en el tipo.

```zr
return 42, nil
```

**Valor que acompaña al error de una función ordinaria.** En una función ordinaria, la firma y el contrato de esa función determinan qué acompaña al error. Puede ser un valor del tipo declarado, como `0`, o `nil` si ese tipo es opcional. Recibir un error no basta por sí solo para deducir qué contiene el otro resultado.

```zr
return 0, error("entrada inválida")
```

**Deducción entre valor y error en as y checked.** Tanto `as` como `checked` entregan un valor opcional y un error opcional. Exactamente uno está presente. Si compruebas que el error es `nil`, el compilador te deja usar el valor directamente. Si compruebas que falta el valor, sabe que hay un error.

```zr
k, e := entrada as Tipo
if e == nil { usar(k) }
```

**Deducción entre valor y error en funciones propias.** Si tu función devuelve `T?` y `Error?`, el compilador puede relacionar los dos resultados cuando demuestra que cada salida entrega exactamente uno de ellos. En ese caso basta comprobar uno para saber si el otro está presente. La firma por sí sola no da esa garantía.

```zr
n, e := leerNumero()
if e == nil { usar(n) }
```

**Tipo opcional T? y ausencia de valor con nil.** `T?` es un tipo opcional. Puede contener un valor del tipo `T` o `nil`, que representa su ausencia.

```zr
n: i32? = nil
```

**Valores considerados falsos.** Solo `nil` y `false` cuentan como falsos al evaluar una condición. Para que cero, el texto vacío u otro valor cuenten como falsos en una prueba concreta, escribe la comparación que necesitas.

```zr
if texto == nil || texto == "" { avisar() }
```

**Prueba directa de un opcional en una condición.** Al probar directamente un opcional en una condición, `nil` cuenta como falso. Si el tipo es `bool?`, también cuenta como falso el valor presente `false`. Para preguntar exclusivamente si hay un valor, escribe `valor != nil`.

```zr
if bandera != nil { usar(bandera) }
```

**Acceso opcional a campos y métodos.** Con `?.` puedes leer un campo o llamar a un método sobre un valor opcional. Si hay un valor, se hace el acceso. Si el valor es `nil`, el acceso se omite y el resultado queda en `nil`.

Por qué: Permite hacer el acceso en una sola expresión.

```zr
nombre := usuario?.nombre
```

**Uso de un opcional después de comprobar su presencia.** Una vez descartado `nil`, puedes usar un `T?` como `T` mientras el compilador pueda demostrar que sigue teniendo valor. Esto sirve tanto dentro de la rama que comprueba la presencia como después de una rama que sale cuando el valor falta.

Por qué: La comprobación anterior basta si entre la prueba y el uso no hay manera de reasignar `nil`.

```zr
if usuario == nil { return# }
mostrar(usuario.nombre)
```

**Valor de respaldo mediante doble interrogación.** `a ?? b` entrega `a` si contiene un valor y usa `b` si `a` es `nil`. Un `false` presente se conserva. Cuando `a` es una cadena de bloques, `??` recibe su resultado antes que la variable de destino.

```zr
cantidad := posibleCantidad ?? 0
```

**Rescate de un bloque y resultado de reemplazo.** Escribe `rescue` después del bloque que quieres proteger. Si el bloque lanza un fallo, `rescue(e)` recibe el error y puede entregar un resultado de reemplazo. Si el cuerpo termina normalmente, se conserva su resultado.

Por qué: El fallo de una sola petición se puede contener sin tumbar el servicio.

```zr
n := { return calcular() } rescue(e) { return 0 }
```

**Rescue después del cuerpo de una función.** Puedes poner `rescue(e)` inmediatamente después del cuerpo de una función, incluso si está declarada en el nivel superior del archivo.

Por qué: El rescate pertenece a un ámbito y la función tiene el suyo.

```zr
leer(): i32 { return calcular() } rescue(e) { return 0 }
```

**Rescue en bloques de control de flujo.** Puedes poner `rescue` en un `for`, un `match` o un `if`. Protege el cuerpo del bloque al que está unido, incluso cuando ese cuerpo se escribe con una flecha.

Por qué: El rescate se aplica al ámbito del bloque.

```zr
n := if divisor != 0 => calcular() rescue => 0
```

**Rescate de una rama o de toda la selección.** Puedes proteger una sola rama, poniendo su `rescue` antes del siguiente `elif` o `else`, o la selección entera, con un único `rescue` al final.

```zr
n := if listo { return calcular() } else { return cargar() } rescue { return 0 }
```

**Bloque protegido por rescue al final de una cadena.** En una cadena de cabeceras que comparten cuerpo, el `rescue` final pertenece al último bloque, el más cercano al cuerpo. También cubre el fallo de la expresión que sigue a `=>`.

```zr
t := async if listo => x / y rescue => 0
```

**Rescue con cuerpo de una expresión.** El cuerpo de un rescate puede ser una sola expresión. Escribe `rescue => expresión` para entregar el resultado de esa expresión cuando falle el cuerpo protegido.

```zr
n := if listo => x / y rescue => 0
```

**Retorno de una pareja en ramas y rescates compactos.** Una rama con flecha y su `rescue` pueden entregar dos valores separados por una coma. Si todos los caminos entregan una pareja, puedes recogerla en dos variables.

```zr
c, e := if y != 0 => x / y, nil else => nil, error("división por cero") rescue => nil, error("no cabe")
```

**Lanzamiento con raise de un texto o un error nativo.** Puedes lanzar un fallo con `raise` seguido de un texto o de cualquier `Error`. En ambos casos, `rescue(e)` recibe un `Error`, la interfaz base, en una caja.

Por qué: Esta salida sirve para situaciones excepcionales.

```zr
raise "configuración inválida"
```

**Relanzamiento del fallo recibido en rescue.** Dentro de `rescue(e)`, escribe `raise e` para volver a lanzar el mismo error y permitir que lo atienda un rescate exterior.

```zr
{ procesar() } rescue(e) { registrar(e)
  raise e }
```

**Condiciones con números y texto.** `if 0 { }` y `if "" { }` compilan y entran, porque solo `nil` y `false` son falsos. El compilador avisa con un warning cuando una condición siempre se cumple o nunca se cumple.

```zr
if 0 { }   // warning: siempre se cumple
```

**Result.** `Result<T>` es un solo valor: trae el éxito, de tipo `T`, o el error, nunca los dos. Por dentro es un enum de dos casos, como en Rust. `T` puede ser cualquier cosa, también una tupla o nada, así que el error no cambia la forma del retorno. En Zerulean el error siempre es un `Error`: `Result<T>` es `Result<T, Error>`. Lo usan las operaciones de Zerulean que pueden fallar de forma esperada: `lock`, `checked`, `as` y esperar una tarea, `Async<T>.wait({ opciones }): Result<T, Error>`. Al abrirlo, `Result<T, Error>` da la pareja `(T?, Error?)`: al abrirlo salen siempre el valor y el error, y si el valor es una tupla llega entera o se abre ahí mismo, `(cociente, resto), err := t.wait()`. `.result()` ya no existe. Si no hay valor, valen `err := …` y `_, err := …`. Las funciones de cada quien devuelven lo que su autor decida.

Por qué: El retorno y el error son canales distintos: el error no debe cambiar la forma de lo que se devuelve.

**Un fallo sube por las llamadas.** Un fallo lanzado con `raise` sube por las llamadas, como una burbuja, hasta el `rescue` más cercano que esté activo. Si una función de en medio tiene su `rescue`, se queda ahí, salvo que lo vuelva a lanzar.

**Orden de los defer.** Varios `defer` del mismo bloque, y las limpiezas automáticas, corren al revés de como se registraron: el primero que entra es el último que sale. Lo que se abrió después, que depende de lo anterior, se cierra antes. Go, C# y Rust hacen lo mismo.

Por qué: Por las dependencias: una transacción se termina antes de cerrar su conexión.

**Un Result que nadie recoge.** Si no recoges un `Result`, por ejemplo al escribir `lock(cuentas) { … }` o `t.wait()` sin nada a la izquierda, el compilador avisa. Si lo dejas así y llega un error, se pierde: en un `lock`, el cuerpo no corre.

Por qué: Es lo que hace Rust, que avisa por un `Result` sin usar. Se descartó convertir el error no recogido en un fallo para `rescue`, como el `await` de JavaScript.

**Callar el aviso de un Result.** Para ignorar un `Result` a propósito se recibe con `_ :=`, y el aviso se calla: `_ := t.wait()`, o `defer { _ := t.wait() }` para esperar una tarea al salir.

Por qué: `_` ya es el descarte en `_, err := …`. Es el `let _ =` de Rust y el `_ =` de Go.

```zr
_ := t.wait()
```

**Todo bloque puede llevar rescue, también defer.** `defer` es un bloque, y todo bloque puede llevar `rescue`. Así el fallo de un cierre se atiende ahí mismo y no tapa al fallo original. Si en algún lugar un bloque no admite `rescue`, se rompe la lógica del lenguaje.

```zr
defer { db.cerrar() } rescue(e) {
  stdo.line("al cerrar: {e}")
}
```

**Error es una interfaz explícita.** `Error` es una interfaz explícita con un solo método, `errmsg()`. Un error propio es un struct que la nombra en su línea, así que nada la cumple por accidente. El nombre del método es una sola palabra para que se lea directo y no choque con un método que el struct tenga para otra cosa.

```zr
pub explicit interface Error {
  errmsg(): text
}
```

**error es una palabra; Error, el tipo.** `error` en minúscula no es un tipo: es la palabra que crea el error básico, `error("…")`. El tipo es `Error`, así que las firmas escriben `Error?`.

**Los errores de los candados no llevan clase.** Un `lock` que falla entrega un `Error` con su `errmsg()`, sin un campo que diga la clase. Si algún día hace falta distinguirlos, se agregan tipos de error propios.

**Un error no lleva la pila.** Un error no guarda la pila de llamadas, porque capturarla es costoso.

## Datos

**Tipos nominales en ejecución y formas de compilación.** En Zerulean, la identidad de un struct, una interfaz o un enum depende de qué tipo se declaró. Los tres y las extensiones existen al ejecutar el programa. Los espacios de variables y las descripciones escritas con `type` se resuelven al compilar.

**Definiciones reutilizables con type.** Con `type` puedes nombrar una forma reutilizable, por ejemplo los campos de un espacio o las alternativas de una unión. Declararla permite comprobar el código al compilar. Para validar un dato externo al ejecutar el programa hace falta una conversión.

Por qué: Así puedes usar la misma descripción en varias firmas.

```zr
type Modo = "auto" | "manual"
```

**Declaración de un struct y sus campos.** Un `struct` define un tipo con nombre. Dentro de las llaves escribes el nombre y el tipo de cada campo.

```zr
struct Punto {
  x: i32
  y: i32
}
```

**Literal de struct y abreviatura de campo.** Para crear un valor de un struct, escribes el nombre del tipo y das sus campos entre llaves. Debes incluir todos los campos obligatorios. Si una variable se llama igual que el campo, basta con escribir el nombre una vez.

```zr
p := Punto { x, y: 0 }
```

**Reasignación de campos y marca de campo fijo.** Un campo ordinario admite reasignación cuando tienes permiso para modificar el struct. Con `!` después del nombre, el campo queda fijo y no puedes asignarle otro valor.

```zr
struct Cuenta {
  id!: i64
  saldo: i64
}
```

**Campos omitibles y combinación con la marca de campo fijo.** Con `nombre?: T` puedes omitir el campo al crear el struct. Si lo omites, empieza en `nil`. Con `nombre!?: T` también puedes omitirlo y, una vez construido el valor, el campo queda fijo.

```zr
struct Ficha {
  alias?: text
  origen!?: text
}
```

**Declaración y nombre de un substruct dentro del campo.** Si declaras los campos de una estructura directamente dentro de un campo de otra, Zerulean crea el tipo anidado. Para nombrarlo, escribes el tipo padre, un punto y el nombre del campo.

Por qué: Puedes usar el tipo del campo sin tener que declararlo una segunda vez.

```zr
struct Usuario {
  direccion: { calle: text }
}
d := Usuario.direccion { calle: "Sol" }
```

**Campos nombrados del espacio y aplanamiento al compilar.** Un espacio reúne campos entre llaves. Puedes pasarlos en cualquier orden porque el compilador los identifica por nombre. Al ejecutar la llamada se pasan los valores por separado, sin crear un objeto para contenerlos.

Por qué: Puedes definir y llamar una función con varios parámetros por nombre sin declarar un struct para ellos.

```zr
mover({ y: 2, x: 1 })
```

**Recepción del espacio por campos o bajo un nombre local.** Puedes recibir un espacio de dos maneras. Con `{ x: i32 }` en la firma usas `x` en el cuerpo. Con `p: { x: i32 }` usas `p.x`. En ambos casos la llamada pasa los mismos campos entre llaves.

```zr
leer(p: { x: i32 }): i32 => p.x
leer({ x: 3 })
```

**Valores por defecto en un espacio de parámetros.** Puedes dar un valor por defecto a un campo de un espacio de parámetros con `campo: Tipo = valor`. La función usa ese valor si omites el campo en la llamada.

```zr
intentar({ veces: i32 = 4 }): i32 => veces
intentar({})
```

**Combinación y posición de varios espacios en una firma.** En una función puedes poner espacios en cualquier puesto, mezclados con parámetros normales. Un espacio es solo una forma de agrupar: cambia cómo se llama a la función, no lo que hace. Lo que no se escribe toma su valor por defecto. No hay sobrecarga.

```zr
enviar("hola", { urgente: true }, 5)
```

**Uso de un espacio local como argumento.** Puedes guardar un espacio en una variable local y pasarla como argumento. El compilador relaciona sus campos con los parámetros de la función y comprueba sus tipos. Para crear el espacio como valor local, rodeas las llaves con paréntesis.

Por qué: Así puedes reutilizar los argumentos. Como sus nombres pueden chocar, el compilador debe comprobar la correspondencia.

```zr
opciones := ({ veces: 2 })
intentar(opciones)
```

**Campos sobrantes en un espacio de argumentos.** El proyecto debe poder elegir qué pasa si un espacio de argumentos trae un campo que la firma no pide. Esto también vale cuando pasas una variable local. El valor por defecto quedó sin fijar y el ajuste del proyecto puede esperar hasta después de v0.

Por qué: Un campo sobrante puede indicar que la llamada y la firma ya no coinciden.

**Expansión de un struct como espacio de argumentos.** Puedes usar `...` para pasar los campos de un struct a una función que espera un espacio de argumentos. Si la llamada se lleva uno de sus campos, ese campo queda movido y los demás se siguen usando, como el movimiento parcial de Rust.

Por qué: Abrir los campos puede afectar los préstamos que siguen activos.

```zr
operar(...op)
```

**Retorno y desarme por nombre de un espacio.** Una función puede devolver un espacio de variables. Quien llama puede recoger sus campos por nombre entre llaves, aunque cambie el orden.

```zr
{ max, min } := extremos(xs)
```

**Tuplas posicionales como valores y retornos múltiples.** Una tupla reúne valores por posición y existe durante la ejecución. Puedes devolverla, guardarla en un campo o un arreglo y anidarla en otra tupla. Un retorno múltiple, incluido el par de valor y error, usa esa misma construcción.

Por qué: Zerulean necesita poder representar lo que devuelve Rust, incluso cuando una tarea devuelve una tupla.

```zr
par := ("Ana", 30)
```

**Paréntesis en retornos múltiples con o sin error.** Al devolver o recibir varios valores en una lista simple, puedes separarlos con comas sin envolverlos en paréntesis. Esto también vale si uno de los valores es un error. Una tupla anidada conserva su agrupación.

Por qué: Evita tener que encerrar los resultados entre paréntesis solo para acompañarlos de un error.

```zr
n, e := dividir(a, b)
```

**Desarme y acceso por posición en tuplas.** Puedes separar una tupla en variables por posición o leer un elemento con un punto y su posición, contando desde cero.

```zr
punto := (3, 4)
x, y := punto
primero := punto.0
```

**Uniones que combinan tipos y valores literales.** Una unión puede mezclar tipos y valores literales. El compilador conoce las alternativas permitidas y el valor concreto determina cuál se usa en cada ejecución.

Por qué: Así puedes expresar que un tamaño es un número o que no tiene límite.

```zr
type Tamano = u32 | "sin límite"
```

**Validación con as al convertir a una unión.** Al convertir un dato externo con `as` a una unión de literales, Zerulean comprueba que coincida con uno de los valores permitidos. Si coincide, obtienes el valor y el error es `nil`. Si no coincide, el valor es `nil` y recibes un error que puedes manejar.

Por qué: Así se pueden manejar datos inesperados sin que la conversión interrumpa el programa.

```zr
modo, e := entrada as Modo
```

**Diferencia entre un enum y una unión de literales.** Una unión de literales describe qué valores puedes usar. Un `enum` declara un tipo con casos propios, que puedes recorrer y que pueden tener datos y métodos. También puedes declarar un enum cuyos casos carezcan de datos.

```zr
type Sentido = "subir" | "bajar"
enum Direccion { Arriba, Abajo }
```

**Formas de enum y datos asociados a sus casos.** Puedes declarar un enum con casos simples, con un valor por caso o con un conjunto de campos común a todos los casos. En la tercera forma cada caso aporta los valores de esos campos.

```zr
enum Codigo {
  Ok = 200
  Ausente = 404
}
```

**Inferencia del tipo de los valores de un enum.** Si los casos de un enum tienen valores que permiten deducir su tipo, puedes omitir la anotación de tipo después del nombre del enum.

Por qué: El tipo ya se puede leer en los valores de los casos.

```zr
enum Codigo {
  Ok = 200
  Ausente = 404
}
```

**Declaración de casos de enum con varios campos.** En un enum con varios campos, declaras sus nombres y tipos en el cuerpo del enum. Para cada caso asignas entre llaves los valores correspondientes, identificados por nombre.

```zr
enum Nota {
  puntos: i32
  aprueba: bool
  A = { puntos: 4, aprueba: true }
  F = { puntos: 0, aprueba: false }
}
```

**Acceso al caso de enum y a sus datos.** Con `Enum.Caso` obtienes el caso. Si tiene un valor asociado, `Enum.Caso()` te lo devuelve. Si tiene varios campos, puedes leerlos después de llamar al caso.

```zr
puntos := Nota.A().puntos
```

**Métodos del enum y significado de this.** Puedes definir métodos sobre un enum. Dentro del método, `this` representa el caso que recibió la llamada y `this()` devuelve los datos de ese caso.

```zr
Nota.pasa(): bool => this().puntos > 0
```

**Enumeración y recorrido de los casos de un enum.** Puedes pedir todos los casos con `Enum:values()` o recorrer directamente el tipo con `for`. En ese recorrido el bucle obtiene el iterador por su cuenta.

```zr
for nota in Nota { usar(nota) }
```

**Interpolación de la clave o los datos de un enum.** Al insertar un caso de enum entre las llaves de un texto, obtienes su clave, por ejemplo `Ok`. Si lo llamas dentro de las llaves, se inserta el resultado de la llamada, por ejemplo `200`.

```zr
c := Codigo.Ok
linea := "{c} {c()}"
```

**Búsquedas separadas por clave y por valor de enum.** Buscar un caso por su clave y por su valor son dos operaciones distintas: `fromKey` y `fromValue`.

Por qué: Los nombres reflejan el par de clave y valor.

```zr
Codigo:fromKey("Ok")
Codigo:fromValue(200)
```

**Arreglo como struct genérico con almacenamiento propio.** Un arreglo es un struct genérico, es decir, el tipo de sus elementos forma parte de su tipo. Zerulean le da sintaxis propia. Su almacenamiento tiene un solo dueño y se puede prestar para trabajar con los mismos elementos.

```zr
xs: i32[] = [1, 2, 3]
```

**Escrituras equivalentes del tipo arreglo.** `T[]` y `Array<T>` nombran el mismo tipo de arreglo. Los corchetes que indican el tipo van después del tipo del elemento. La forma `[T]` quedó descartada.

Por qué: TypeScript ofrece las dos formas de escribirlo.

```zr
numeros: i32[] = [1, 2]
otros: Array<i32> = [3]
```

**Acceso para modificar o ampliar un arreglo.** El dueño de un arreglo y quien lo recibe en préstamo exclusivo con `&T[]` pueden leer, cambiar elementos y hacer crecer el mismo arreglo. Un parámetro `T[]` y un recorte prestan una vista de solo lectura. El texto sigue la misma distinción entre dueño, préstamo exclusivo y vista.

Por qué: Así se accede al texto de la misma forma que a su arreglo subyacente.

```zr
agregar(xs: &i32[]) { xs.push(4) }
```

**Consulta del largo de arreglos y texto mediante len().** Tanto en un arreglo como en un texto consultas el largo llamando al método `len()` con paréntesis.

Por qué: La consulta se escribe de la misma manera en ambos tipos.

```zr
n := xs.len()
m := palabra.len()
```

**Distinción entre capacidad reservada y largo.** El largo cuenta los elementos que existen. La capacidad cuenta cuántos caben en el espacio reservado. Puedes tener un arreglo vacío con capacidad disponible. Solo puedes leer las posiciones comprendidas en el largo.

```zr
xs: i32[] = []
xs.reserve(5)
xs.push(7)
```

**Acceso a cap y reserve según la propiedad del arreglo o texto.** Puedes consultar la capacidad con `cap()` o reservar espacio con `reserve()` si tienes el arreglo en propiedad o en préstamo exclusivo. Una vista de lectura no expone la capacidad del dueño. La misma regla se aplica al texto.

```zr
preparar(xs: &i32[]) { xs.reserve(32) }
```

**La capacidad al vaciar o reducir un arreglo.** Al quitar elementos baja el largo y la capacidad sigue disponible para futuras inserciones. Vaciar el arreglo deja el largo en cero. No se acordó un método específico para devolver de inmediato la memoria sobrante.

**Inserción al final, al principio o por posición.** `push` añade uno o varios elementos al final del mismo arreglo. `pushStart` añade al principio y `pushAt` inserta en la posición indicada. Los nombres se aplican también si las variantes se ofrecen como extensiones.

```zr
xs.push(1, 2)
xs.pushStart(0)
xs.pushAt(1, 7)
```

**Extracción al final, al principio o por posición.** `pop` quita y devuelve el último elemento, `popStart` el primero y `popAt` el que ocupa la posición que indiques. Cada operación modifica el arreglo sobre el que la llamas.

```zr
ultimo := xs.pop()
primero := xs.popStart()
tercero := xs.popAt(2)
```

**Arreglos mutables por defecto.** Un arreglo en una variable se puede cambiar: agregarle, quitarle y reemplazar elementos. Un texto también, porque sigue las reglas de un arreglo: `s := "hola"` y después `s.push("!")` funciona.

**Leer fuera del arreglo.** Leer o quitar en una posición que no existe se detiene con un error, que se puede atender con `rescue`. No da `nil`.

Por qué: `nil` ya puede ser un valor legítimo, así que no puede significar también que la posición no existe.

```zr
x := xs[5]
```

**pop y tryPop.** `pop()` da el elemento, de tipo `T`, y se detiene con un error si el arreglo está vacío. `tryPop()` da un `Result<T>` para cuando puede estar vacío. Así lo hacen Swift, Kotlin, C# y Java, con dos métodos.

Por qué: No hace falta un `Option` como el de Rust: Zerulean ya tiene `nil` y los opcionales, y el `Result` no se confunde con un elemento que vale `nil`.

```zr
x := xs.pop()
y, err := xs.tryPop()
```

**Arreglos de tamaño fijo.** `T[N]` sigue a Rust en todo, salvo en que no se copia solo. Tiene lo que no cambia el largo: leer y escribir por posición, `len()`, `for`, `map`, `swap`, ordenar y buscar; no tiene `push`, `pop`, insertar ni quitar. Pasa a `T[]` con `xs.toArray()` y vuelve con `lista as i32[4]`, que da error si el largo no coincide. Vive en línea y se presta como vista de lectura donde se pide `xs: i32[]`. Para mover memoria están `xs.copyFrom(ys)` y `xs.swap(i, j)`, y con punteros, dentro de `unsafe`, `p.copyTo(q, n)` y `p.copyToNonOverlapping(q, n)`. Una función puede recibir el largo como parámetro: `sumar<N>(xs: i32[N])`.

```zr
xs: i32[4] = [1, 2, 3, 4]
```

**Cambiar los elementos al recorrer.** `for x in xs` presta el arreglo mientras dura, como en Rust: cambiarlo adentro no compila. Para cambiar los elementos, o para un arreglo que crece mientras se recorre, se va por posición: `for i < xs.len() { … }`.

**HashMap.** `HashMap<K, V>` guarda valores por clave y se importa de `zr:collections`. `set(k, v)` pone o reemplaza y no devuelve nada; `trySet(k, v)` pone solo si la clave es nueva; `get(k)` presta el valor o da un error; `getOrSet(k, v)` presta el valor para cambiarlo y, si no estaba, lo crea; `remove(k)` da un `Result` con el valor; `contains(k)` dice si está. Además `keys()`, `values()`, `len()` y `clear()`. No se lee ni se escribe con corchetes, porque hay lógica por debajo.

Por qué: Devolver el valor anterior en `set` podría mentir: un `nil` no distingue si no había nada o si había un `nil`.

```zr
edades := HashMap<text, i32>:new()
edades.set("Ana", 31)
edad, e := edades.get("Ana")
for (nombre, n) in edades { stdo.line("{nombre}: {n}") }
```

**HashSet.** `HashSet<T>` guarda elementos sin repetir y se importa de `zr:collections`. Tiene `add`, `tryAdd`, `remove`, `contains`, `len` y `clear`. Lo demás sale con lo que ya existe: `a.filter((x) => b.contains(x))`.

**Lo esencial de un arreglo.** Un arreglo tiene por sí mismo el índice, los recortes, `len`, `cap`, `reserve`, `push`, `pop`, sus versiones del inicio y de una posición, y `swap`. Todo lo demás son extensiones que vienen con el lenguaje y se usan sin importar. Un texto comparte buena parte. No tiene lo que podría romper una letra, escribir por posición e intercambiar, y `popStart` y `popAt` quedan pendientes.

```zr
xs.swap(0, 1)
```

**get da el valor o un error.** `get` da un `Result`, en arreglos, en mapas y en todo lo que se recorre: `x, e := xs.get(i)`. El elemento queda prestado, y para quedarse con él se escribe `clone xs.get(i)`. Un elemento que vale `nil` no se confunde con uno que no está.

```zr
edad, e := edades.get("Ana")
```

**Ordenar.** `sort()` ordena el mismo arreglo. `toSorted()` da uno nuevo y sirve en cualquier `Iterable`. Los dos aceptan una comparación, `(a, b) => a.edad < b.edad`; sin ella, no compilan si el elemento no tiene un orden.

```zr
personas.sort((a, b) => a.edad < b.edad)
ys := xs.toSorted()
```

**Unir y llenar.** `Text:join(partes, ", ")` une textos y `Array:join(partes, [0])` une arreglos. `Array:fill(xs, v)` llena todas las posiciones. Son funciones del tipo, porque no pertenecen a un valor en particular.

## Interfaces, métodos y extensiones

**Métodos asociados al tipo y llamadas sobre una instancia.** Con `Tipo:m()` declaras o llamas un método asociado al tipo. Ese método se puede llamar sin tener una instancia y por eso no tiene `this`. Para llamar un método sobre una instancia usas un punto. Otro archivo también puede añadirlos, como una extensión.

```zr
job := Job:new({ name: "build" })
job.retry()
```

**Convención de construcción con el método new.** Cuando un tipo ofrece un método para construir valores, la convención es llamarlo `new` y escribir `Tipo:new(...)`. Se declara como cualquier otro método asociado al tipo y devuelve el valor que construye.

```zr
Punto:new(x: i32, y: i32): Punto => Punto { x, y }
```

**Marcas de acceso en el receptor de un método.** La firma de un método indica qué puede hacer con su instancia. `Tipo.m()` la toma prestada para leer, `&Tipo.m()` la toma en exclusiva para modificarla y `*Tipo.m()` recibe su propiedad. En los tres casos llamas al método con `valor.m()`.

```zr
&Contador.avanzar() { this.n += 1 }
```

**Propiedades calculadas y métodos de consulta.** Consultas como el largo de un arreglo o las vistas de un texto se escriben como métodos con paréntesis. Una propiedad calculada sería un acceso como `x.total` que ejecutara código al leerlo. No se acordó introducir esa capacidad para los tipos en general.

Por qué: Las consultas equivalentes se escriben igual.

```zr
n := xs.len()
```

**Interfaces de cumplimiento implícito o explícito.** Una `interface` describe los métodos que debe ofrecer un tipo. Si tiene los métodos exigidos con las firmas y la visibilidad adecuadas, cumple la interfaz implícitamente. Con `explicit interface` también debe declarar que la cumple.

Por qué: Quien diseña una interfaz puede elegir cualquiera de las dos formas.

```zr
interface Nombrado { nombre(): text }
explicit interface Cerrable { cerrar() }
```

**Declaración de cumplimiento explícito en la definición del struct.** Las interfaces explícitas que cumple un struct se enumeran después de su nombre, en la misma línea de la definición. No puedes añadir esa declaración desde otro archivo para un tipo ajeno.

```zr
explicit interface Etiquetado { }
struct Ficha: Etiquetado { id: i32 }
```

**Visibilidad mínima de métodos que satisfacen una interfaz.** Para cumplir una interfaz implícita, un método propio debe ser al menos tan visible como la interfaz. Una interfaz pública (`pub`) exige un método público. Una interna (`itn`) admite `itn` o `pub`. Una local (`loc`) también admite `loc`. Un método privado (`prv`) nunca cuenta.

Por qué: Quien puede usar la interfaz debe poder contar con los métodos que promete.

**Marcas de memoria en una interfaz.** Los métodos de una interfaz llevan la misma marca de memoria que los de un tipo: sin marca solo leen, con `&` modifican y con `*` se quedan con el objeto. El tipo que la cumple pone la misma marca, aunque por dentro no cambie nada.

```zr
interface Contador {
  hora(): i32
  &avanzar()
}
```

**Declaración de métodos de extensión fuera del archivo del tipo.** Para añadir un método a un tipo desde otro archivo, escribes `Tipo.metodo()` igual que para un método propio. Si el tipo está definido en ese archivo, el método es propio. Si está definido en otro, el método es una extensión.

**Importación de extensiones con extend.** Para traer extensiones a un archivo se usa `extend`. Una vez disponible la extensión, puedes llamarla como un método del valor.

Por qué: Así queda claro cuándo se incorporan extensiones.

```zr
extend { actives } from "./users.ext"
activos := users.actives()
```

**Choques de nombres de extensiones y resolución con alias.** Si dos extensiones disponibles ofrecen el mismo nombre para el mismo tipo, el compilador señala el choque. Si una coincide con un método del propio tipo, gana el del tipo. Puedes importar una extensión con otro nombre mediante `as` y llamarla con ese nombre.

```zr
extend { describir as resumir } from "./resumen.ext"
job.resumir()
```

**Extensiones sobre interfaces.** Puedes declarar una extensión sobre una interfaz. Al traerla a un archivo, puedes usarla con cualquier tipo que ya cumpla esa interfaz. También sobre las interfaces del preludio.

```zr
Nombrado.saludar(): text => "Hola {this.nombre()}"
```

**Extensiones sobre tipos primitivos.** Puedes definir extensiones sobre tipos primitivos como `i32`.

```zr
i32.esCero(): bool => this == 0
```

**Extensiones sobre tipos de arreglo.** Puedes extender un arreglo de un tipo concreto escribiendo el tipo como `User[]` delante del punto. Para extender los arreglos de cualquier tipo de elemento, declaras `T` antes del arreglo con `<T>T[]`.

```zr
<T>T[].vacio(): bool => this.len() == 0
```

**Modificación del receptor desde una extensión.** Una extensión puede modificar la instancia sobre la que la llamas, también si es un primitivo. La firma pide el acceso que necesita, igual que la de un método propio. Con `&` pide un préstamo exclusivo y los cambios se ven en el valor original. Esta regla reemplaza la anterior, según la cual una extensión nunca cambiaba el valor original de un primitivo.

Por qué: Así se pueden escribir operaciones que modifiquen un arreglo sin tener que incorporarlas al tipo.

```zr
&i32[].agregarCero() { this.push(0) }
```

**Restricciones de los parámetros genéricos.** Un parámetro de tipo puede llevar una restricción como `T: Ordered`. Quien use ese genérico debe elegir un tipo que cumpla el contrato de `Ordered`.

**Nombres entre corchetes para métodos de protocolo como dispose.** Los métodos que Zerulean llama por una convención del lenguaje llevan su nombre entre corchetes. `.[iterator]` da acceso al recorrido, `.[dispose]` sirve para limpiar un valor y `.[text]` indica cómo representarlo como texto.

```zr
Cuenta.[text](): text => "{this.id}"
```

**Valores invocables mediante el protocolo call.** Si un struct define `[call]`, puedes llamar a una instancia con paréntesis como si fuera una función. Esa llamada ejecuta el método `[call]` de la instancia.

```zr
Contador.[call](): i32 => this.n
n := contador()
```

**Operadores que admiten o excluyen sobrecarga.** Un tipo puede definir la aritmética (`+`, `-`, `*`, `/`, `%`), los unarios `-`, `!` y `~`, la igualdad, el orden, el acceso por uno o más índices y las operaciones de bits (`&`, `|`, `^`, `<<`, `>>`). Quedan fuera los operadores lógicos `&&` y `||`, la asignación `=`, el punto y el condicional `? :`.

```zr
v := matriz[2, 3]
```

**Operadores derivados de los protocolos de igualdad y orden.** Los métodos de comparación se nombran con el símbolo del operador entre corchetes. Al definir `[==]` también obtienes `!=`. Al definir `[<]` obtienes `>`, `<=` y `>=`.

```zr
Monto.[==](otro: Monto): bool => this.centavos == otro.centavos
```

**Asignaciones compuestas derivadas del operador.** Si un tipo define una operación como `[+]`, la asignación compuesta `+=` utiliza esa operación. Lo mismo vale para las demás asignaciones compuestas cuando el tipo admite el operador correspondiente.

```zr
saldo += ingreso
```

**Obtención automática del iterador por for.** Al recorrer un valor con `for`, el bucle llama automáticamente a `.[iterator]()` para obtener el objeto que entrega los elementos de uno en uno. Basta con escribir el valor que quieres recorrer.

Por qué: El recorrido sigue una convención conocida de otros lenguajes.

```zr
for n in numeros { usar(n) }
```

**Contratos de Iterable e Iterator y firma de next.** Zerulean tiene una interfaz común para recorrer valores. El valor que se puede recorrer entrega un iterador, y el iterador lleva la cuenta de por dónde va. Avanza con `&next(): (T, bool)`, donde el `bool` dice si ya se terminó.

**Nombre del tipo de secuencia producida con yield.** El tipo de una secuencia que produce elementos con `yield` se llama `Yield<T>`. `T` indica el tipo de cada elemento.

Por qué: `Generator` es largo y `Seq` parece una palabra cortada.

**Producción perezosa con yield en una función con nombre.** Una función con nombre puede devolver `Yield<T>` y producir elementos con `yield`. Llamarla crea la secuencia. El cuerpo empieza al pedir el primer elemento y se reanuda después de cada `yield` cuando se pide el siguiente.

Por qué: Así se puede escribir la función directamente sin envolver todos los generadores en un constructor.

```zr
dos(): Yield<i32> {
  yield 1
  yield 2
}
```

**Construcción de generadores anónimos.** Para crear una secuencia sin declarar una función con nombre, puedes pasar a `Yield<T>:new()` una función anónima que produzca los elementos con `yield`.

```zr
nums := Yield<i32>:new(() => { yield 1 })
```

**Sintaxis propia de macros e invocación con exclamación.** Una macro puede aceptar su propia sintaxis dentro de un bloque y transformarla en código al compilar. Se invoca con el nombre, un signo de exclamación y el bloque.

Por qué: Así se pueden rehacer partes de naoki en Zerulean sin atar el lenguaje a la web.

```zr
vista := html! { <div /> }
```

**Extensiones en cualquier archivo.** Los archivos `.ext.zr` son solo una forma de ordenarse. Como en C#, un archivo puede tener a la vez definiciones y extensiones, y así puedes hacer una extensión solo para el archivo donde la usas.

**Cuándo corre [dispose].** `[dispose]` corre de dos formas, como en Rust (`Drop` y `drop(x)`). Sola, cuando el valor se queda definitivamente sin nadie que lo tenga, sin dueño y sin ninguna referencia; esa no puede esperar, porque correría escondida en cualquier `}`. O llamada por ti, `x.dispose()` o `defer x.dispose()`: se queda con el valor, que ya no se puede usar ni se limpia dos veces, y esta sí puede esperar.

Por qué: La automática evita que se te olvide; la llamada te da el momento exacto, que es lo que hace falta para cerrar una conexión o para un manejo atómico. Go y C# se apoyan en la llamada (`Close()`, `Dispose()` con `using`): si se te olvida, queda abierta hasta que pase el recolector, que Zerulean no tiene.

**next devuelve una tupla.** El `next` del iterador entrega cada elemento como la pareja `(T, bool)`, valor y `done`, como el `{ value, done }` de JavaScript: `x, fin := it.next()`. El final lo marca el `bool`, así que un elemento `nil` no se confunde con el final.

```zr
x, fin := it.next()
```

**Extensiones condicionadas.** Una extensión puede exigirle algo al genérico del tipo, y entonces solo existe cuando se cumple: `Atomic<T: Integer>.add(n: T): T`. La condición se escribe como en las funciones, `T: Ordered`. Si lo que va después de los dos puntos es un `type` con una lista de tipos, la condición es «`T` es uno de esos».

**Tu propio clone.** Un tipo puede definir `[clone]` para decidir qué da `clone`. Si no lo define, el compilador copia campo por campo, siempre que todos se puedan clonar. También se usa cuando el valor está dentro de otro que se clona.

```zr
struct Sesion { id: i32, visitas: i32 }

Sesion.[clone](): Sesion => Sesion { id: this.id, visitas: 0 }
```

**Lo propio tapa a la extensión.** Si un tipo tiene un método con el nombre de una extensión, gana el del tipo. Vale también en una función que pide un `Iterable`, si la firma es la misma. El editor dice a quién tapa.

```zr
Bolsa.contains(x: i32): bool => buscar(x)
```

**Extensiones de Iterable y del tipo.** Una extensión de `Iterable<T>` sirve para todo lo que se recorre. Un archivo puede añadir también funciones asociadas a un tipo ajeno, y se traen con su nombre completo.

```zr
Iterable<T>.contar(): i32 { … }
extend { contar, Color:gris } from "./utiles.ext"
```

## Módulos y visibilidad

**Correspondencia entre archivo y módulo.** Cada archivo de Zerulean constituye un módulo. Para usar una declaración visible de otro archivo, la importas desde ese módulo.

```zr
import { sumar } from "./numeros"
```

**Importación de nombres, alias y espacios de módulo.** Para traer un nombre de otro módulo, usa `import` al estilo de JavaScript. Puedes darle un alias con `as` para evitar un choque. La forma de poner todo un módulo bajo un nombre, `import * as`, tiene precedente en JavaScript, pero su uso todavía no está definido.

```zr
import { sumar as sumarEnteros } from "./numeros"
```

**Nombres de las cuatro marcas de visibilidad.** Las cuatro marcas de visibilidad se escriben `prv`, `loc`, `itn` y `pub`, de menor a mayor alcance. La tercera se escribe `itn`. Las variantes de cuatro letras quedaron como una idea.

**Fronteras de visibilidad de métodos y declaraciones.** Los métodos usan los mismos niveles de visibilidad que las demás declaraciones. Para que un método cuente como parte de una interfaz implícita, debe ser al menos tan visible como ella; en una explícita, el tipo ya declaró que la cumple y basta con que no sea `prv`. Un método `prv` no cuenta.

Por qué: Una interfaz pública solo se debe poder cumplir con operaciones accesibles desde fuera.

**Punto de entrada main y declaraciones superiores en v0.** En v0 el archivo contiene declaraciones en su nivel superior. La ejecución del programa empieza en `main()`, como en Go. Las llamadas que quieras ejecutar al arrancar van dentro de una función.

```zr
main() {
  iniciar()
}
```

**Declaración de dependencias de Zerulean y crates de Rust.** En `zerulean.comp` declaras tanto los paquetes de Zerulean como los paquetes de Rust, llamados crates, de los que depende tu proyecto. El compilador prepara la información para Cargo, el gestor de paquetes de Rust.

**Consumo de crates con sus identificadores originales.** Al llamar desde Zerulean a código de un paquete de Rust, importa el nombre original de la función o del tipo, incluida la posición de los guiones bajos; ahí mismo puedes darle un alias. El compilador no cambia la ortografía del identificador.

```zr
pool.connect_with(opciones)
```

**Visibilidad de los campos.** Los campos de un struct llevan las mismas marcas de visibilidad que todo lo demás: `prv` solo lo ven los métodos de su struct, `loc` su archivo, y así hacia arriba. Sin marca es `loc`.

**Rutas relativas.** La ruta de un import se cuenta desde el archivo que importa: todo lo que no es una librería se importa con rutas relativas.

**Puente con Rust.** v0 trae el adaptador de Rust: `import { Router } from "rust:axum"` y se usa como cualquier módulo. No pasa por una ABI: como Zerulean compila a Rust, el compilador lee la descripción publicada del crate y escribe llamadas de Rust normales. Con LLVM probablemente se use una ABI, pero para los lenguajes compilados se busca un puente directo.

Por qué: Una ABI obliga a pasar todo por tipos de C y pierde los genéricos, los traits y los futuros de Rust; escribir Rust directo los conserva y la llamada no cuesta nada de más; lo que se convierte, como un `&str` que vuelve, sí se copia.

**El adaptador de Rust.** Las librerías de Rust se usan por medio de un adaptador, una pieza aparte que lee lo que la librería expone y crea el puente para los dos lados. Si lo que se usa es asíncrono, también arma la envoltura. Cómo usarlo está en [el adaptador de Rust](rust-adapter.es.md).

**Importar de un crate de Rust.** Lo de un crate se importa con el prefijo `rust:` y la ruta del módulo con `/`, como `import { get } from "rust:axum/routing"`. El prefijo hace que no se confunda con un módulo de Zerulean y deja lugar a otros adaptadores.

**Errores de Rust.** El error de Rust se transforma en un `Error` de Zerulean. El original no se guarda adentro.

**Librerías de C.** Las librerías de C se importan con el prefijo `c:`, como las de Rust con `rust:`, y el compilador lee las firmas de la cabecera. Llamarlas pide `unsafe` en `unstructured`. Cuando no hay cabecera, las firmas se escriben en una interfaz y `Extern:new<Interfaz>("libreria")` da un valor con esas funciones. `extern` deja de ser una palabra del lenguaje.

```zr
import { sqlite3_libversion_number } from "c:sqlite3"
```

## Concurrencia

**Tareas ligeras e hilos dedicados y sus lanzadores.** Usa `async` para lanzar una tarea ligera que comparte los hilos disponibles. Usa `thread` cuando quieras dedicarle un hilo del sistema operativo.

Por qué: `fire` sonaba demasiado informal.

```zr
t := thread calcular(datos)
```

**Definición de tarea y distinción entre el trabajo y su Async.** Una tarea es el trabajo que un bloque ejecuta por su cuenta. Al lanzarlo obtienes un valor de tipo `Async<T>` con el que puedes esperar ese trabajo y consultar lo que devolvió. Si llamas «tarea» también a ese valor, conviene explicar qué representa.

Por qué: La definición debe ser precisa incluso si se explica con una comparación.

```zr
t := async buscar(id)
```

**Tipo Async que envuelve el resultado de los tres lanzadores.** `async`, `fiber` y `thread` devuelven un `Async<T>`. La `T` es el tipo de lo que devuelve el bloque. Elegir un hilo dedicado cambia dónde corre el trabajo y conserva el tipo que recibe quien lo lanza.

```zr
t := thread calcular(datos)
```

**Funciones que pueden esperar sin una marca async.** Puedes esperar dentro de una función sin marcar su declaración ni las de las funciones que la llaman. Quien llama decide si quiere ejecutar un bloque como tarea.

Por qué: Una marca obligatoria para esperar se extendería por toda la cadena de llamadas.

```zr
consultar() {
  t := async cargar()
  t.wait()
}
```

**Exposición de Async en la firma de una biblioteca.** Una biblioteca puede declarar que una función devuelve `Async<T>`. Así, quien la llama sabe por el tipo de retorno que recibe una tarea y puede decidir cuándo esperarla.

Por qué: La operación puede seguir haciendo el mismo trabajo aunque cambie la forma de obtener su resultado.

```zr
pub buscar(id: i64): Async<User> { return async cargar(id) }
```

**Aplicación directa de async, fiber y thread a llamadas o bloques.** Puedes aplicar `async`, `fiber` o `thread` a un bloque escrito ahí mismo, al cuerpo de una función mediante una llamada directa o a un bloque de control como `if`, `for` o `match`. Para lanzar una función escribe la llamada directamente después de la palabra.

Por qué: La función ya tiene un bloque. Envolver una llamada sola en otro par de llaves añade un bloque innecesario.

```zr
async process(data)
```

**Destino de return en el cuerpo de una tarea.** Un `return` del cuerpo de `async`, `fiber` o `thread` termina la tarea y fija su resultado. La función que lanzó la tarea sigue su propia ejecución. Si lanzas una llamada directa, el cuerpo y el `return` son los de la función llamada.

```zr
t := async { return 42 }
```

**Movimiento de valores y referencias capturados por tareas.** Una tarea se lleva los valores externos que usa. Si el valor es una referencia compartida, se lleva esa referencia al mismo objeto. Para conservar acceso desde fuera puedes crear otra referencia con `ref` antes de lanzar la tarea.

Por qué: Al lanzar la tarea aún no sabes cuándo terminará y podría devolver el acceso.

```zr
otra := ref compartido
async procesar(otra)
```

**Usar un dato que ya se llevó una tarea.** Lo que una tarea usa pasa a ser de la tarea, y afuera ya no está: usarlo después no compila. `async procesar(datos)` es un bloque aunque no se vean las llaves, lo mismo que `async { return procesar(datos) }`. Para seguir usándolo afuera, se copia con `clone` o se comparte con `ref` antes de lanzarla. Lo que se copia solo, como un número, se copia, como siempre.

**Una función no espera a sus tareas al terminar.** Si una función termina y dejó una tarea corriendo, no la espera: la función termina y la tarea sigue por su lado.

**Inicio del trabajo representado por Async.** Al ejecutar `async`, `fiber` o `thread`, el trabajo queda lanzado aunque descartes el `Async`. Llamar a `.wait()` más tarde espera ese mismo trabajo. El momento exacto en que consigue un hilo para avanzar puede variar.

```zr
async guardarAuditoria()
```

**Recepción de tuplas como resultado de una tarea.** Una tarea puede devolver una tupla, es decir, varios valores agrupados por posición. La tupla completa es el resultado de la tarea y puedes desarmarla al leerlo.

Por qué: Así se conservan los valores que devuelve Rust sin tener que envolverlos en otro par de paréntesis para recoger además un fallo de la tarea.

```zr
t := async partir(s)
(n, resto), err := t.wait()
```

**Rescate adjunto al bloque para aislar el fallo de una tarea.** Puedes adjuntar `rescue(e)` al bloque de una tarea para atender un fallo allí mismo, incluso si descartas el `Async`. Dentro del bloque también puedes usar `defer` para programar una limpieza al salir.

Por qué: Así cada petición puede manejar su propio fallo mientras el servidor sigue atendiendo las demás.

```zr
async {
  atender(pedido)
  registrar(pedido)
} rescue(e) { registrarFallo(e) }
```

**Aviso de compilación por tarea huérfana sin rescate.** Si el compilador detecta que se lanza una tarea sin esperarla y sin manejar su fallo, la guardes o no, emite un aviso. El aviso permite compilar el programa.

```zr
async guardarAuditoria()
```

**Una tarea que falla sin que nadie la atienda.** Si lanzas una tarea sin `rescue` y nadie la va a esperar, el compilador te avisa con un warning, y solo eso: que falle no tumba el programa. El aviso se podrá configurar en el compilador.

**Combinadores de espera de varias tareas.** Los cuatro métodos de `Async` siguen a las promesas de JavaScript. `all` reúne los resultados si todas tienen éxito y falla en cuanto falla una. `allSettled` espera a todas y recoge cómo terminó cada una. `any` devuelve el primer éxito y falla si fallan todas. `race` toma el primer desenlace, sea éxito o fallo. Los cuatro esperan trabajos ya lanzados.

```zr
grupo := Async:all([a, b])
valores, err := grupo.wait()
```

**Qué concurrencia entra en v0.** v0 incluye lanzar tareas con `async`, `fiber` y `thread`, esperarlas y compartir datos entre ellas con `ref` y `lock`. Las colas y los temas para mandarse mensajes quedan fuera; quien los necesite antes puede armarlos en una librería, con `ref`.

**Tareas vivas al terminar main.** Al terminar `main` se cierra el programa y se corta lo que siga corriendo, como en Go, C# y Rust. Si una tarea importa, se espera a mano. Un servidor sigue vivo porque su última llamada no regresa.

```zr
t := async guardarAuditoria()
defer { _ := t.wait() }
```

**Una tarea no se clona.** Puede haber varias referencias a la misma ejecución, pero la ejecución no se copia. `Async<T>` es la forma de referirse a ella, y `clone` sobre una tarea no compila. Para que varios esperen el mismo resultado, la tarea se vuelve compartida con `iref`.

Por qué: Lo que se copia de un `async` serían solo los datos de la fachada; la ejecución de abajo no se puede copiar.

```zr
s := iref t
```

**Tareas sin dispose.** Una tarea no tiene `dispose`. Lo que usa le pertenece, así que sus cosas se limpian cuando termina, como en una función. Soltar el `Async` no la detiene, y detenerla a propósito es cancelar, con un `CancelToken`.

Por qué: Si al quedarse sin dueño la tarea se detuviera, todo `async { }` que no se guarda en una variable moriría al nacer. C# le pone `Dispose()` a `Task`, pero no cancela nada y Microsoft dice que no hace falta llamarlo.

**Limpiezas de las tareas cortadas.** Al terminar `main`, lo que se corta no corre sus limpiezas: ni sus `defer` ni sus `dispose`. Lo abierto se cierra porque termina el programa. Si una tarea te importa, la esperas.

Por qué: Es lo que pasa en Go, C# y con los hilos de Rust, que ya son la referencia para el final de `main`. Correr limpiezas de tareas cortadas obligaría a esperarlas, y eso es justo lo que se decidió no hacer.

**Tareas compartidas, como Promise.** `iref t` vuelve compartida una tarea: se la lleva y da un `IRef<Async<T>>`, una caja congelada sobre la tarea, que nadie puede tomar para escribir. Otra manija se pide con `clone`. Se espera sin `lock`, a través de su vista, `s.v.wait()`; esperar así no consume la tarea, y cada `wait()` da un `iref` del mismo resultado, a todos los que esperen, sin copias y sin candado. Si la tarea falla, a todos les llega el mismo `Error`. Es el `Shared` de Rust.

```zr
s := iref t
s2 := clone s
x, err := s.v.wait()
```

**El timeout de wait.** `t.wait({ timeout: Time:asSeconds(5) })`: si vence, el valor es `nil`, el error dice que se acabó el tiempo y la tarea sigue corriendo. Una espera con `timeout` que vence no consume el resultado, así que se puede volver a esperar.

**Lock sobre las portillas.** Lo que hay dentro de un `ref` solo se toca con su candado tomado, por una de sus portillas: `read` para leer y `write` para escribir. Se pasan a `lock`, y dentro del bloque el valor está en su `.v`. Varios leen a la vez y quien escribe va solo, con un candado de tamaño fijo. `:{v: c}` desarma en línea, de forma opcional, y `as {}` saca nombres de la cabecera de un bloque. `lock` también toma direcciones sueltas (`@x`) y cualquier `Lockeable`, y con varios destinos es todo o nada. Un permiso de lectura no sube a escritura.

```zr
err := lock r.write {
  r.write.v.a -= 10
  r.write.v.b += 10
}
```

**Esperar una condición con entry.** La espera va en la opción `entry` de `lock`. `Async:until(condición, { timeout })` toma los destinos y prueba la condición; si da falso, suelta y duerme, y vuelve a probar cuando alguien suelta un permiso de escritura sobre ellos. Cuando da verdadero, el cuerpo corre sin soltar. `"immediate"` no espera nunca y `"default"` espera como siempre. Si vence el `timeout`, el cuerpo no corre y el error llega en el `err` del `lock`.

**El token.** El `token` deja que un `lock` de adentro, en la misma tarea, entre sin esperar lo que el de arriba ya tiene. Sale de la cabecera con `as {token}` o del `ActiveLock`, y el de adentro lo recibe en `{ token: t }`. Al terminar, el de adentro suelta solo lo que no comparte con el de arriba. El `token` no sale de su scope: con la palabra vive en el bloque, y con las llaves hasta el `release`; usarlo después es un error.

**No se suspende con el permiso tomado.** Ni esperar ni `yield` compilan dentro de un `lock`, ni entre `keys.lock()` y `release()` en la misma función. Como C# y Kotlin.

**Pasar el token mientras se recorre.** Pasar el `token` a una función es decisión del programador. Solo no compila mientras ese mismo dato está prestado arriba (un `for`, una vista), que es lo que Rust tampoco deja escribir: cada función firma qué hace con el valor, y el compilador lo detecta.

**Por defecto se entra aunque haya marca.** Si un fallo corta el cuerpo de un `lock` que escribe, sus direcciones quedan marcadas como envenenadas. Por defecto, el siguiente `lock` entra igual, como en Java, C# y Go; la marca se queda. Con `{ poisoned: "error" }`, en cambio, no se entra y se devuelve el error.

**La marca es por dirección.** La marca no vive en la caja de un `ref`, porque `lock` también bloquea direcciones sueltas. Es de cada dirección, y se borra cuando la dirección se libera. En un `ref`, la dirección protegida es la de su caja, común a sus dos portillas y sus clones.

**Las llaves.** `Lock:keys(…)` arma las llaves con portillas y direcciones, separadas por comas o en una tupla, sin tomar nada. `anyPoisoned()` dice si alguna dirección está marcada y `clearPoison()` quita la marca de todas, sin permiso ni `token`. Las dos las hace su `LockKey` y van sin marca de memoria. Las llaves cumplen `[lock]`, así que se pasan a `lock`, y el valor se desarma al crearlas: `Lock:keys(r.write:{v})`.

```zr
keys := Lock:keys(@a, @b)
if keys.anyPoisoned() { … }
keys.clearPoison()
```

**Sin ulock: el permiso a mano.** No hay `ulock`. El camino manual es `Lock:keys(…).lock(opciones)`, que devuelve un `Result<ActiveLock>` con el `token` y la `key`. `&ActiveLock.release()` suelta, y se puede llamar varias veces: solo la primera hace algo. Si un fallo se salta el `release`, es un bug de quien escribió el código. El camino manual no marca solo. El `as` del bloque entrega el mismo `ActiveLock`, pero su `release` no hace nada.

**RefLock y Lock.** `RefLock<T>` es la portilla de las manijas: un struct que cumple `MustLock`, con su `.v` como campo. `Lock` es el struct de las llaves, y `Lock:keys` una función del tipo. `Lockeable` es la interfaz base, y `MustLock`, explícita, le dice al compilador que los campos solo se tocan con el permiso tomado.

**El [lock] de un tipo propio.** Un tipo propio cumple `Lockeable` con un `[lock]` que devuelve lo mismo que `keys.lock()`, un `Result<ActiveLock>`. La palabra `lock` pone la marca sobre lo que ese `[lock]` bloqueó por dentro; elegir qué se bloquea es responsabilidad de quien escribe el tipo. Por eso `Lock:keys` no recibe un tipo así: para saber si está marcado se le pregunta con `lock`.

**Dormir.** `Thread:sleep(t)` duerme el hilo entero y sirve en un `thread`. En una tarea `async` se usa `Async:sleep(t).wait()`, que suelta el hilo mientras espera.

**wait con plazo cero.** Un `wait` con plazo cero entrega el resultado si la tarea ya terminó. El valor queda guardado en la tarea hasta que se descarta su `Async` o alguien lo consume.

**Atómicos.** Un atómico es un valor que se cambia de golpe, de forma indivisible, sin tomar ningún candado. `Atomic<T>` vale para `bool`, los enteros de 8 a 64 bits, `usize`, `isize` y `@T`; no pide `unsafe`. Trae `get`, `set`, `change((de, a))`, `waitWhileEq(v)`, `wake()` y `wakeAll()`; `add` solo para los enteros, y `and` y `or` para `bool`. El orden de la memoria va en las opciones, con el más seguro por defecto. Se comparte entre tareas guardado en un `iref`, o por un `@` dentro de `unsafe`. No hay un método que cambie con un callback: el reintento se escribe a la vista con `change`. Fijar el layout de un struct no pide `unsafe`.

```zr
listo.v.waitWhileEq(false)
```

**Cruzar de tarea es responsabilidad del desarrollador.** Lo que entra a una tarea se mueve, también lo que guarda un `@`: cruza como cualquier valor, sin declararlo. Si un tipo hecho con `unsafe` no aguanta dos tareas, es responsabilidad de quien escribió ese `unsafe`. Se quita la regla de que lo que guarda un `@` no cruza salvo declararlo a mano, como el `unsafe impl Send` de Rust.

**fiber, la tarea que no cambia de hilo.** Hay tres palabras para lanzar una tarea, y las tres devuelven un `Async<T>`. `async` comparte los hilos disponibles y puede cambiar de uno a otro al esperar, como en Go. `fiber` se queda en el hilo que la lanzó y se turna ahí con las demás, como las tareas de JavaScript. `thread` tiene un hilo del sistema entero.

```zr
fiber { stdo.line("sigo en este hilo") }
```

**La marca es #[sglthrd].** La marca de lo que solo sirve en un hilo se llama `#[sglthrd]`; reemplaza a `#[local]`. Lo marcado, o lo que lo lleva adentro, puede entrar a una `fiber`, y no a un `async` ni a un `thread`. Un `async` tampoco puede quedarse con algo así mientras espera, porque puede despertar en otro hilo. Una `fiber` se puede lanzar desde un `async`, y se queda en el hilo donde nació.

```zr
#[sglthrd]
struct Contador { n: i32 }
```

**Cancelar es avisar.** Una tarea se cancela con un `CancelToken`, de `zr:sync`, que se pasa a mano a quien deba enterarse. Cancelar avisa, no mata: el trabajo se corta solo donde aparece el token, y lo que no lo recibe sigue hasta terminar. Los `defer` corren como siempre.

```zr
guardar(c: CancelToken) {
  t := async subir()
  err := t.wait({ cancel: c })
  if err != nil { return }
}
```

**El CancelToken.** `CancelToken:new()` crea uno; `cancel()` avisa y `cancelled()` pregunta. Es compartido: cada `clone` es otra manija al mismo token. `child()` da un hijo: cancelar al padre cancela al hijo, y no al revés. Soltar una manija no cancela; para avisar al salir de un scope se escribe `defer c.cancel()`, como en Go.

```zr
c := CancelToken:new()
defer c.cancel()
hijo := c.child()
```

**La opción cancel de una espera.** `wait` y `Async:until` aceptan `{ cancel: c }`, solo o junto con `timeout`. Al cancelar, la espera termina en ese momento con un error, la tarea esperada sigue corriendo y su resultado se puede volver a esperar.

**Lo que sobra y el total.** `seconds()` da lo que sobra de los minutos y `totalSeconds()` da todos los segundos, y así con cada unidad, en `Time`, `DateTime` e `Instant`. Son enteros, redondeados hacia abajo. Las unidades más pequeñas se llaman `nanos`, `micros` y `millis`. `add` suma un `Time`; con uno negativo, resta, y no lleva opciones.

```zr
t := Time:asMillis(90500)
t.seconds()        // 30
t.totalSeconds()   // 90
```

**Los meses de un lapso.** Un año de `Time` son 365.2425 días y un mes, la doceava parte. Como un lapso no sabe en qué mes empezó, `days()`, `months()`, `years()`, `yearDays()`, `Time:asMonths` y `Time:asYears` se traen aparte, de `zr:time/inaccurate`.

```zr
extend { days, months, Time:asMonths } from "zr:time/inaccurate"
```

**Las fechas.** Un `DateTime` da `years()`, `months()`, `days()`, `yearDays()` y `weekday()` según el calendario. Se crea con `DateTime:from({ year, month, day })`, con `DateTime:parse(texto)` o con `DateTime:fromMillis(n)`. Si la fecha no existe, da un error.

```zr
f, e := DateTime:from({ year: 2026, month: 12, day: 28 })
```

**Sumar meses a una fecha.** `addMonths` y `addYears` caen en el último día si el que toca no existe, o pasan los días que faltan con `{ overflow: "carry" }`. `DateWalker` camina varios meses sin perder el día original.

```zr
f.addMonths(1, { overflow: "carry" })
```

## Lo que trae sin importar

**Existencia de una biblioteca estándar de Zerulean.** Zerulean tendrá una biblioteca estándar. Entre los usos previstos están trabajar con HTTP, JSON, tiempo, procesos y archivos. Aceptar que la biblioteca hace falta no fijó qué módulos estarán listos para v0.

**Si hay palabra clave, el tipo se importa.** Las palabras `ref`, `iref`, `vref` y `lock` no necesitan importar nada. Sus tipos sí: `Ref`, `IRef`, `VRef`, `RefLock`, `Lock`, `LockKey`, `LockToken`, `ActiveLock`, `LockOptions`, `Lockeable` y `MustLock` se importan de `zr:sync`, junto a `Atomic` y `CancelToken`. Solo hacen falta cuando escribes el tipo, por ejemplo en una firma.

Por qué: Un candado no tiene por qué estar más a mano que el tiempo, que también se importa.

```zr
import { Ref } from "zr:sync"

sumar(total: Ref<i32>, n: i32) {
  _ := lock total.write:{v} { v += n }
}
```

**El proceso.** `stdp` está sin importar, como `stdi`, `stdo` y `stde`. `stdp.args()` da los argumentos sin el nombre del programa, `stdp.env(nombre)` una variable de entorno o `nil`, y `stdp.exit(n)` termina ahí sin correr los `defer`. Lo normal es salir con el `return` de `main`, que puede devolver un `i32`.

```zr
main(): i32 {
  if stdp.args().len() == 0 { return 1 }
  return 0
}
```

**Sin objeto global del lenguaje.** No hay un objeto `zr` del que cuelguen las operaciones. Sería otra forma de escribir lo mismo (`zr.stdo` por `stdo`) y no aportaría nada: lo global es una lista corta, y lo demás se importa. Una declaración local no puede ocultar un nombre del preludio.

Por qué: Así es fácil encontrar de dónde viene cada nombre.

**Criterio de inclusión en el preludio.** El preludio reúne los nombres que necesita la sintaxis y lo necesario para la entrada y la salida básicas. Puedes usarlos directamente. Lo demás se importa del módulo que lo ofrece.

```zr
stdo.line("hola")
```

**Tipos y operaciones disponibles sin importación en el preludio.** Sin importar están los tipos básicos de números, booleanos y texto, `void`, `error` y `Error`, `Result`, `Async`, `Thread`, `Yield`, `Array`, `Iterator`, `Iterable`, `Box`, `Text`, `UTF`, las condiciones de los genéricos (`Ordered`, `Equatable`, `Hashable`, `Textable`, `Integer`) y `stdi`, `stdo`, `stde` y `stdp`.

```zr
mensaje: text = "hola"
```

**Nombres y acceso directo a los canales estándar.** Usa `stdi` para la entrada estándar, `stdo` para la salida normal y `stde` para los errores. Son los tres canales que el programa tiene disponibles sin escribir una importación.

```zr
stdo.line("listo")
```

**Operaciones de colección como extensiones de Iterable.** Operaciones como `get`, `map`, `filter`, `contains`, `indexOf` y `toSorted` se ofrecen como extensiones de biblioteca sobre `Iterable<T>`, la interfaz que permite recorrer valores de tipo `T`. Así pueden usarse en más colecciones y el arreglo conserva solo las operaciones que necesita como tipo.

Por qué: Así se puede usar la misma interfaz para completar u optimizar otras colecciones sin ampliar el núcleo de los arreglos.

**Leer una línea con stdi.** `stdi.line()` da `text?`: una línea vacía da `""`, el final de la entrada da `nil`, y un fallo de lectura se atiende con `rescue`, como el `ReadLine()` de C#.

## El compilador

**Rust como destino de compilación de v0.** El compilador de v0 traduce el código Zerulean a Rust. C se consideró antes de elegir el destino de esta versión.

Por qué: Rust permite manejar la memoria sin un recolector de basura.

**Aviso por un bloque redundante que envuelve una llamada.** Si asignas el resultado de un bloque cuya única acción es devolver una llamada, el compilador avisa que puedes asignar la llamada directamente. La sugerencia procede cuando quitar las llaves conserva el resultado y el comportamiento.

Por qué: El bloque añade escritura sin hacer trabajo alguno.

```zr
x := heavy()
```

**Nombre y formato del archivo de configuración.** El archivo de dependencias y opciones del compilador se llama `zerulean.comp` y usa YAML. El nombre se escribe sin una extensión adicional como `.yaml`.

**Adaptaciones del compilador para preservar las reglas de Zerulean ante Rust.** Cuando una biblioteca usa tipos o formas de llamar distintos de los de Zerulean, el compilador se encarga de adaptarlos para conservar la forma de programar en Zerulean. Al importar de Rust se conserva el nombre original de la función.

Por qué: Así se conservan las facilidades de Zerulean aunque Rust exprese la misma operación de otra manera.

**Todo lo de afuera entra por adaptadores.** Todo lo que viene de otro lenguaje entra por adaptadores: envoltorios pequeños para lo que haga falta, como un struct de Rust o sus errores, lo más transparentes posible. Hoy se usa para Rust y C, y la misma forma debería servir más adelante para otros, como JavaScript.

Por qué: Para que Zerulean no quede atado a Rust cuando compile con LLVM, y pueda hablar con otros lenguajes.

**Bajo nivel sobre Rust.** Las primitivas inseguras van en un runtime aparte, chico y auditado, y el programa generado conserva `#![forbid(unsafe_code)]`.

## Lo que Zerulean no tiene

Las ideas descartadas también forman parte del diseño. Quedan aquí para evitar que se vuelvan a incorporar.

**Uso como valor de un bloque que nunca devuelve.** Un bloque que termina sin entregar un valor en ninguno de sus caminos da error si lo usas como valor. Por ejemplo, declarar una variable local dentro de las llaves no proporciona un resultado para la asignación exterior.

**Tratamiento de nil en un for con flecha.** Un `for` con flecha no descarta automáticamente un `nil` para probar la siguiente vuelta. Si la expresión de la flecha entrega `nil`, ese es el resultado que recibe el bloque exterior. Para buscar en varias filas, puedes encadenar los bucles y poner la flecha solo en la coincidencia.

Por qué: La flecha señala un retorno, aunque el valor entregado sea `nil`.

```zr
existe := (for fila in filas for n in fila if n == x => true) ?? false
```

**Uso de break en un match que produce valor.** Un `match` que produce un resultado no admite un `break` dirigido al propio `match`. La rama entrega su valor con `=>` o con `return`.

**Saltos de defer a un bucle exterior.** Dentro de `defer`, un `break` o un `continue` dirigido a un `for` exterior da error de compilación. Esto también vale si indicas el destino con una etiqueta.

**Independencia del fallo respecto a los nombres que reciben la salida.** Una operación tiene la misma forma de comunicar un fallo independientemente de cuántos nombres escribas a la izquierda de la asignación. Añadir un nombre para recibir un error no convierte un fallo lanzado en un error devuelto, ni omitirlo hace lo contrario.

Por qué: Cambiar cómo recoges la salida no debe cambiar lo que ejecuta la llamada.

**Atajo de interrogación en comparaciones.** No se usa `valor?` para combinar una prueba de ausencia con una comparación. Escribe ambas condiciones y elige cómo se combinan.

Por qué: La abreviatura ocultaba cuáles eran los valores que la comparación debía aceptar.

```zr
if n == nil || n < 1 { avisar() }
```

**Separación entre el fallo de la tarea y el error de su función.** Zerulean no mezcla el fallo de la tarea con el error que devuelve normalmente la función ejecutada. Si la función devuelve un valor y un error, ambos forman parte de su resultado. Con `wait()` compruebas si la tarea llegó a producirlo.

Por qué: Así se puede manejar el error de la función igual que al llamarla directamente.

**Comunicación por tipos y llamadas en lugar de sintaxis de canal.** Zerulean descarta introducir operadores de envío y recepción o un bloque especial de selección como los canales de Go. Las tareas se comunicarán con tipos como `Queue` y `Topic` y llamadas normales sobre sus valores. Esos tipos todavía no existen; los ejemplos de esta parte muestran la forma prevista.

Por qué: Un único caso de comunicación no justifica una sintaxis propia.

```zr
cola := Queue<Job>:new()
```

**Objeto de mensajería separado de la tarea.** La tarea no es el buzón. Creas una cola o un tema como valor independiente y lo usas desde las tareas que deban intercambiar mensajes. El valor devuelto por el lanzamiento sigue representando el resultado del trabajo.

```zr
eventos := Topic<Event>:new()
```

**Almacenamiento de espacios en campos o arreglos.** Un espacio de variables no puede guardarse como campo de un struct ni como elemento de un arreglo. Si necesitas conservar esos datos juntos, usa un struct. Puedes declarar su forma dentro del propio campo.

Por qué: Así los datos que guardas tienen un tipo identificable.

**Tuplas nombradas frente a espacios.** Las tuplas de Zerulean son posicionales. Para reunir argumentos o resultados por nombre ya tienes los espacios de variables.

Por qué: Los espacios ya cubren el caso para el que se propusieron las tuplas con nombre.

**Cumplimiento de interfaces mediante métodos de extensión.** Una extensión no hace que un tipo cumpla una interfaz. Los métodos que cuentan son los de la definición del tipo. Importar una extensión en un archivo no cambia ese contrato.

Por qué: Una extensión facilita escribir llamadas sobre el tipo. Sus métodos no forman parte de lo que el tipo declara ofrecer.

**Texto crudo.** No hay texto crudo, el que no interpreta `\` ni `{ }`. Las rutas y expresiones regulares se escriben escapando.

**Declarar sin valor.** Una variable se declara siempre con su valor. `n: i32` sin valor no compila, porque Zerulean no tiene valores por defecto que ponerle.

**Redeclaración en el mismo ámbito.** Declarar dos veces un nombre normal en el mismo bloque da error. Si quieres cambiar el valor, usa `=`. Los nombres que empiezan por `_` tienen un permiso específico para reinicializarse.

Por qué: Así se evitan errores al volver a declarar nombres.

**Ocultación de nombres exteriores e importados.** Dentro de un bloque no puedes declarar una variable que oculte otra variable o un parámetro visible desde fuera del bloque. Tampoco puedes ocultar un nombre importado en el archivo.

Por qué: Detectar el choque al compilar ahorra el tiempo de buscar qué nombre quedó oculto.

**Modelo de memoria sin recolector de basura.** Zerulean prescinde de un recolector de basura que recorra los objetos para averiguar cuáles puede liberar. La propiedad, los préstamos y el conteo de referencias para los datos compartidos permiten gestionar la memoria.

Por qué: El control de la memoria sin recolector fue una razón para elegir Rust como referencia.

**Uso repetido de un préstamo exclusivo en los argumentos.** Una llamada no puede prestar el mismo dato en exclusiva para un argumento y prestarlo de nuevo para otro, aunque el segundo solo lo lea. Los préstamos de ambos argumentos durarían durante la misma llamada.

**Tipos que nacen compartidos.** En v0 no hay una declaración para que un tipo propio nazca compartido: se comparte con `ref` al usarlo. Se consideró escribirla `ref struct` y dejarla solo para la biblioteca, y no se ha construido.

**Paso de código como argumento y bloque tras la llamada.** Una llamada puede recibir una función como argumento para ejecutarla después. Un bloque suelto entre llaves no es un argumento. La forma acordada para pasar código es colocar la función en la lista de argumentos. No se acordó una segunda escritura con el bloque colgando tras la llamada.

```zr
aplicar((n: i32) => n * 2, 3)
```

**Exportación de declaraciones mediante visibilidad.** Zerulean no tiene una palabra `export` separada. La visibilidad de la declaración determina desde dónde se puede importar.

```zr
pub sumar(a: i32, b: i32): i32 => a + b
```

**Identidad propia e inspiración en TypeScript.** TypeScript sigue siendo una gran inspiración para Zerulean, que tiene identidad propia.

**Nombre del objetivo de rendimiento.** Se descartó «performance killer» como nombre del objetivo de rendimiento de Zerulean.

Por qué: La frase suena a que Zerulean perjudica el rendimiento.

**Reflexión durante la ejecución.** Zerulean prescinde de la reflexión en ejecución, es decir, de la posibilidad de descubrir los campos de un tipo mientras corre el programa. La propuesta posterior de permitir código dinámico en un espacio delimitado no cambió esa regla.

Por qué: Rust ofrece un precedente de un lenguaje que ha llegado lejos sin esa capacidad.

**Motor de ejecución de tareas.** Las tareas corren hoy con un motor propio, incluido en el programa. Si el proyecto importa crates de Rust, se usa Tokio, porque algunos lo necesitan. En `zerulean.comp`, `runtime.use` lo elige a mano: `std` es el propio. Queda abierto con qué motor seguir más adelante.

**Esperar o cancelar todas las tareas al salir de un scope.** No hay un método que, al salir de un scope, espere o cancele todo lo que se lanzó ahí: podría alcanzar tareas que no debía. Cada tarea se espera con `wait()` y se cancela con su `CancelToken`.

**Self.** No existe `Self` en las interfaces: un método escribe su tipo concreto o la propia interfaz.

Por qué: Para encadenar llamadas basta con que el método devuelva su propio tipo, como en `Consulta.donde(...): Consulta`.

## Después de v0

Decisiones y propuestas que quedan fuera de lo necesario para cerrar v0.

- **Reparto de Queue y difusión de Topic.** Una `Queue` reparte trabajo. De todos los lectores de la cola, solo uno toma cada mensaje entregado. Un `Topic` difunde una publicación a quienes están suscritos a ese tema. La diferencia es a cuántos destinatarios va cada mensaje.
- **Capacidad numérica o ilimitada de los canales.** En una cola o un tema, `size` indica cuántos mensajes caben. Admite un entero sin signo de 32 bits o el valor de texto `"unbounded"`, que permite crecer sin límite. La unión de ambos casos evita reservar un número negativo para representar el infinito.
- **Capacidad predeterminada y significado del tamaño cero.** Si omites `size`, la capacidad es cero. Con capacidad cero solo hay entrega en vivo y el canal no guarda mensajes para entregarlos más tarde.
- **Publicación en vivo sin lector disponible.** Al concretar la biblioteca de canales queda por distinguir dos casos de entrega en vivo. En una cola, si se exige entregar sin pérdida, el envío tiene que esperar a un lector. En un tema falta precisar si se espera al suscriptor que aún no está listo y qué ocurre cuando ni siquiera hay suscriptores. Un tamaño de cero solo resuelve cuánto se guarda.
- **Política de conservación de mensajes al llenarse un canal.** Cuando un canal con plazas se llena, `preserve: "oldest"` conserva los mensajes pendientes y descarta el que llega. Con `preserve: "newest"` entra el nuevo y sale el más antiguo. Si omites `preserve`, se conserva todo y quien publica espera hasta que haya sitio. Así se expresa la entrega sin pérdida y sobra un valor separado `"all"`.
- **Configuración para conservar solo el último mensaje.** Con una plaza y `preserve: "newest"`, cada mensaje nuevo reemplaza al pendiente. Al leer obtienes el más reciente que quede guardado. La configuración define qué se conserva y por sí sola no promete reproducirlo a quien se suscriba más tarde.
- **Orden de lectura con consume en Queue y Topic.** La opción `consume` elige el orden de lectura de los mensajes pendientes. Con `"first"` sale primero el más antiguo y con `"last"` el más reciente. Tomar primero el más antiguo al omitir la opción es la convención de una cola, como en Go. Falta concretar a qué mensajes pendientes se aplica ese orden para cada suscriptor de un tema.
- **Almacenamiento de Topic y suscriptores lentos.** Al revisar `Topic` habrá que precisar si `size` limita los pendientes del tema entero o los de cada suscriptor. La diferencia visible es si un lector lento frena a los demás o puede perder mensajes por su cuenta. Una vez definido eso, la biblioteca podrá elegir cómo almacenarlos.
- **Separación de los extremos de lectura y publicación.** Al diseñar la interfaz de los canales queda por decidir si un mismo valor permite leer y publicar o si puedes entregar a otra tarea un extremo que solo lea o solo publique. Separar el canal de la tarea resuelve dónde viven los mensajes, pero no quién tiene permiso para enviarlos.
- **Operaciones para publicar, leer y suscribirse.** Se busca una forma uniforme de leer un mensaje o recorrer varios. Para la revisión de los canales quedan los nombres y las operaciones de publicar, tomar un mensaje, observarlo y suscribirse. `post` y `view` son posibles nombres.
- **Copia, préstamo o entrega del valor publicado.** Al definir la publicación en la biblioteca queda por precisar quién conserva el dato publicado. En una cola puede recibirlo un solo dueño. En un tema que entrega el mismo mensaje a varios lectores habrá que distinguir entre compartir una referencia y dar copias independientes. Compartir el canal no resuelve quién es dueño de cada mensaje.
- **Espera entre varias fuentes de mensajes.** Una llamada de biblioteca que espere el primer mensaje disponible entre varios canales quedó como posibilidad. Los combinadores de `Async` ya sirven para tareas. No quedó elegida una operación equivalente para las fuentes de mensajes.
- **Operadores reactivos al estilo de Rx.** Una opción es una interfaz ligera al estilo de Rx, una biblioteca para trabajar con secuencias de eventos. Transformar, filtrar o combinar eventos queda para una revisión posterior de la reactividad. Todavía no hay un catálogo de operaciones para v0.
- **Señales como concepto aparte de los canales.** Una señal representa un valor observable cuyos cambios pueden activar otros cálculos. Una señal se distingue de una cola y de un tema, incluso de un tema que solo conserva el mensaje más reciente. Las señales quedan para después de v0.
- **Interfaz de señales.** Angular sirve de referencia para diseñar las señales después de v0. Quedaron por elegir las operaciones para leer, escribir y suscribirse.
- **Lecturas que forman las dependencias de un cálculo reactivo.** Para el diseño posterior a v0, un cálculo reactivo produce un valor a partir de señales y un efecto ejecuta una acción cuando cambian. Ambos siguen las señales que leen en su cuerpo, incluidos los bloques anidados. Una lectura hecha dentro de otra función llamada desde el cuerpo queda fuera del seguimiento.
- **Aviso por lectura de una señal oculta en una función.** Cuando se incorpore la reactividad, el compilador avisará si puede ver que una función llamada lee una señal que queda fuera del seguimiento. Así puedes saber por qué un cambio en esa señal no vuelve a ejecutar tu cálculo o efecto.
- **Anidamiento de efectos reactivos.** En el diseño de reactividad posterior a v0, crear un efecto reactivo dentro de otro da error de compilación. La prohibición alcanza a los efectos anidados. Los bloques ordinarios dentro del cuerpo de un efecto siguen sirviendo para organizar su trabajo.
- **Actualización de dependencias, ciclos y limpieza reactiva.** Queda para el diseño de reactividad decidir cuándo deja de seguirse una señal que ya no se lee, si un cálculo puede escribir señales, cómo se libera una suscripción y qué pasa si varios cálculos se activan entre sí formando un ciclo. El límite de las lecturas dentro del cuerpo no resuelve esos casos.
- **Detección estática o dinámica de dependencias reactivas.** Si una condición cambia qué señal se lee, queda por decidir si se siguen todas las lecturas posibles del cuerpo o solo las que ocurrieron al ejecutarlo. Eso cambia cuándo vuelve a correr un efecto y pertenece al diseño posterior a v0. Cómo detectar las dependencias una vez fijado ese comportamiento sí es una decisión interna.
- **Señales compartidas y tarea de ejecución de sus reacciones.** Una señal podrá compartirse entre tareas igual que un `Topic`. En el diseño propuesto, otra tarea puede cambiar la señal y cada cálculo o efecto reacciona en la tarea que lo creó. Esa distribución se presentó junto con los tipos compartidos. El mecanismo para avisar a la tarea de origen quedó para cuando se incorpore la reactividad.
- **Alcance de la reactividad en v0.** La reactividad queda fuera de v0. Esto incluye `Signal` para valores observables, `Computed` para valores que dependen de ellos y `Effect` para acciones que responden a sus cambios.
- **Contenido de la biblioteca estándar en v0.** Queda pendiente revisar la biblioteca estándar módulo por módulo. El catálogo propuesto abarcaba HTTP, JSON, tiempo, archivos, procesos, red, entorno y registro de mensajes. Esa enumeración no fija el contenido de v0. El tiempo entra en 0.1 y la reactividad queda fuera de v0.
- **Módulos de sincronización y reactividad.** En la organización prevista de la biblioteca, `Queue` y `Topic` se importan de `zr:sync`, donde ya está `CancelToken`. Las señales, los cálculos y los efectos se importarán de `zr:reactive` después de v0.
- **Literales de duración y sufijos de tiempo.** La posibilidad de escribir duraciones con un sufijo, como `100ms` o `5s`, queda para después de v0. Las unidades admitidas y la escritura final siguen abiertas.
- **Utilidades de espera y avisos periódicos.** Recibir avisos periódicos, con un nombre como `every`, es una utilidad de biblioteca para después de v0. Dormir ya está en 0.1: `Thread:sleep(t)` y `Async:sleep(t).wait()`.
- **Aviso o error por despacho dinámico.** El proyecto podrá pedir un aviso o un error de compilación cuando el método de una interfaz tenga que elegirse durante la ejecución. Los nombres, los niveles y los valores por defecto de estas opciones de configuración se dejan para después de v0.
- **Despacho de interfaces con bibliotecas precompiladas.** Cuando Zerulean admita bibliotecas ya compiladas, habrá que resolver las llamadas de interfaz para las que el compilador desconozca los tipos concretos. Esa situación quedó para más adelante.
- **Relación entre Yield y los flujos de datos.** `Yield<T>` cubre las secuencias cuyos elementos se piden uno a uno. Si un flujo que recibe datos con el tiempo necesita un tipo `Stream` aparte queda para el diseño de las bibliotecas que lo usen.
- **Macros que definen nuevos bloques.** Para más adelante queda la posibilidad de que una macro introduzca una palabra que abra un bloque y decida cómo se ejecuta su cuerpo. La sintaxis común de los bloques serviría de base. Todavía no hay un contrato para definir esas palabras.
- **Atributos o macros para generar implementaciones como serde.** Queda para la integración con bibliotecas decidir cómo generar el código que necesita un struct, por ejemplo para convertir sus datos con la biblioteca serde de Rust. No se eligió si se marcará la declaración del tipo con un atributo o si se usará una macro.
- **Soporte de grafemas después de v0.** Agrupar runas en grafemas queda para después de v0. Esto aplaza tanto `grph()`, para recorrer lo que se percibe como un carácter, como `toGrph()`, para obtener una copia.
- **Representación de un grafema como valor.** La representación de un grafema se resolverá después de v0. Se consideraron un tipo propio y un fragmento de texto que pueda abarcar varias runas. El tipo propio sigue siendo una propuesta.
- **Extracción de caracteres al inicio o por posición.** `popStart` y `popAt` se consideraron extensiones para quitar al inicio o por posición. Al definirlas para texto habrá que precisar qué quitan y cómo se cuenta la posición. La decisión de quitar una runa completa se tomó específicamente para `pop()` al final.
- **Mutación del original en métodos como trim y replace.** El efecto de `trim` y `replace` sobre el texto original queda para el diseño de estas extensiones de biblioteca. En Zerulean una extensión puede modificar un valor si su firma pide el acceso necesario. El nombre del método por sí solo no resuelve si devuelve otro texto.
- **Texto UTF-8 con índice auxiliar de runas.** `utf8i` quedó como nombre para explorar, después de v0, una variante de UTF-8 que guarda posiciones auxiliares para llegar a una runa sin volver a contar desde el inicio. La organización del índice sigue abierta.
- **Reemplazo de un campo para recuperar su valor anterior.** La posibilidad de sacar un campo y dejar otro valor en su lugar en una sola operación queda como posible utilidad de biblioteca. No hay un método `replace` acordado para v0.
- **Referencias débiles para romper ciclos.** Una referencia débil permitiría apuntar a un objeto sin mantenerlo vivo. Serviría para romper un ciclo en el que dos objetos se mantienen vivos entre sí. Queda como ampliación del manejo de referencias, sin una opción `weak` acordada para v0.
- **Tipos de biblioteca que nacen compartidos.** La propuesta aceptada para `Queue`, `Topic` y `Signal` es que nazcan compartidos y que cada referencia adicional se pida con `ref`. La biblioteca se revisará por partes. La reactividad quedó expresamente para después de v0.
- **Encadenamiento de llamadas mediante pipes.** El operador para encadenar llamadas pasando el resultado de una a la siguiente queda para después de resolver el resto del lenguaje. No tiene una escritura decidida para v0.
- **Instrucciones superiores e inicialización de módulos.** Ejecutar instrucciones sueltas al nivel del archivo queda para después de v0. También queda pendiente si se permitirían solo en el archivo de entrada o en cada módulo, y si una inicialización correría al arrancar, al importar o al usar el valor por primera vez.
- **Distribución, descarga y resolución de paquetes.** La declaración de dependencias no fija un sistema para publicar paquetes de Zerulean, elegir versiones compatibles o reutilizar descargas sin conexión. Esas decisiones sobre la distribución quedan fuera del núcleo de v0.
- **Ruta y espacio de nombres al importar un crate.** Al concretar las importaciones de paquetes de Rust hubo que elegir cómo se distingue el paquete en la ruta y cómo se nombra en Zerulean. Se consideró agrupar sus nombres bajo un prefijo. El prefijo elegido fue `rust:`.
- **Alcance de la integración de crates en v0.** Poder usar paquetes de Rust es una meta de Zerulean. Para cerrar el núcleo de v0 no se exige ningún conjunto obligatorio de paquetes, funciones o conversiones que deban funcionar.
- **Primer módulo de naoki para probar Zerulean.** Por cuál de los módulos de naoki empezar se decidirá cuando el lenguaje esté listo.
- **Zerulean como puente hacia otros lenguajes y destinos.** Queda por explorar si Zerulean puede servir de puente entre lenguajes. Generar JavaScript o WebAssembly y decidir cómo representar allí las tuplas son posibilidades futuras. El único destino elegido para v0 es Rust.
- **Alcance de la configuración de avisos y comprobaciones en v0.** La lista completa de avisos y comprobaciones configurables puede esperar. Para cerrar v0 no hace falta decidir cómo se llama cada ajuste ni qué valor trae de fábrica. Esto incluye la lista propuesta para copias, selección de métodos, campos de más, tareas, desbordamientos aritméticos y otros fallos.
- **Conversión implícita de argumentos que Rust sabe convertir.** Además de las conversiones que ya hace el adaptador, queda por concretar cuándo puedes pasar un valor de Zerulean y dejar que el compilador lo convierta. Una función que admite valores convertibles a `String`, el texto propio de Rust, es uno de esos casos. El acuerdo de facilitar la llamada no elige todas las conversiones que deben ser automáticas.
- **Inferencia de la duración de préstamos en firmas de Rust.** Cuando Zerulean use préstamos de una biblioteca de Rust, tendrá que respetar cuánto dura el dato original. Se propuso deducir esa duración de la declaración de la función en Rust. Quedó pendiente qué puede escribir quien llama si esa información no basta.
- **Invocación de macros importadas de crates.** Una llamada a una macro de Zerulean se escribe con un nombre seguido de `!` y un bloque. Al incorporar las macros de paquetes de Rust quedará por definir cuáles aceptan ese molde y cómo se llaman las que esperan otra clase de entrada. Conservar los nombres de las funciones importadas no resuelve ese caso.
- **Inclusión de archivos y carpetas en el ejecutable.** Incluir archivos en el ejecutable no frena v0. Quedaron para después la elección entre una macro y un `import`, la lectura de directorios, el trato de archivos grandes y el acceso a esos datos durante el desarrollo.
- **Herramienta para explicar por qué espera una función.** Un comando que muestre qué llamada hace esperar a una función quedó como propuesta de herramienta. Una biblioteca puede exponer la espera mediante el tipo nativo `Async`. Eso no fija un comando de diagnóstico ni obliga a cambiar el número de versión de la biblioteca.
- **Callback de Zerulean que espera en una llamada síncrona de Rust.** Al pasar funciones a bibliotecas de Rust, falta resolver el caso en que Rust necesita la respuesta en el acto y la función de Zerulean tiene que esperar. Queda por decidir si se rechaza la llamada o se permite que el hilo se quede esperando. No hay una propuesta para una operación llamada `blocking`.
- **Afinidad de hilo inferida para tareas.** Mantener automáticamente una tarea en el hilo donde se creó se propuso para señales reactivas que no pueden pasar a otro hilo. La reactividad queda fuera de v0 y el ejemplo no fija una regla para todas las tareas.
- **Página web para probar Zerulean.** El entorno web para probar Zerulean es una propuesta. Queda abierta incluso la diferencia entre mostrar errores y ejecutar el programa en el navegador. No forma parte del cierre de v0.
- **Arreglos que no se pueden cambiar.** Una forma de declarar un arreglo que nadie pueda modificar. No se sabe todavía cómo se escribiría.
- **Una sola distribución con varios lenguajes.** Un programa Zerulean sale como una sola cosa que se distribuye, aunque use C, Rust o C#. Al compilar, Zerulean lee la API pública de cada lenguaje (sus clases, structs y funciones, y qué se puede llamar según su nivel de acceso) con un lector dedicado a ese lenguaje, y arma los puentes solo. Donde haga falta una ABI, nadie tiene que escribir a mano el código que los conecta. El adaptador de Rust ya trabaja así, con la descripción publicada de un crate, y escribe llamadas de Rust directamente.
- **.then en las tareas.** Queda por diseñar la propuesta de añadir `.then` a `Async` para encadenar lo que sigue cuando la tarea termina, como en JavaScript.
- **Zonas horarias.** `DateTime` está en UTC. Las zonas irán en una librería, como un `type` con los nombres de IANA: `"America/Mexico_City"`.

## Lo que se da por hecho

Estas convenciones siguen lo que hacen casi todos los lenguajes o recogen la única salida razonable que se ha encontrado. Quedan abiertas a revisión.

- **Llamada sin resultado como cuerpo compacto de if.** Una llamada que no devuelve nada también puede ir en una flecha: `if listo => guardar()`. TypeScript lo permite igual en sus funciones flecha.
- **Cobertura y rama de respaldo en un match de unión.** Un `match` sobre una unión cubre todas sus alternativas o lleva `else`, igual que el de un enum, porque la lista es cerrada. Números y texto no lo piden porque su lista no tiene fin.
- **Orden entre varios defer del mismo ámbito.** Por defecto, los `defer` de un mismo ámbito se ejecutan en orden inverso al de su registro, como los `defer` de Go. Si registras primero el cierre del archivo y después el vaciado de su búfer, el búfer se vacía antes de cerrar el archivo.
- **Alcance del rescate sobre fallos de llamadas internas.** Por defecto, como en C# con `catch`, un fallo lanzado en una llamada alcanza el `rescue` más cercano que esté activo en esa misma cadena de llamadas. Si una función intermedia ya lo rescata, solo llega al rescate exterior si vuelve a lanzarlo. Un `error` devuelto de manera ordinaria sigue siendo un valor.
- **Compatibilidad de versión cuando una función empieza a esperar.** Si una biblioteca pública que usa versiones semánticas cambia el retorno de `T` a `Async<T>`, corresponde una versión mayor porque el código que la llama debe cambiar. Es el criterio de compatibilidad de los módulos estables de Go. Una espera interna, por sí sola, no cambia la versión mayor si se conserva el comportamiento prometido.
- **Consumo del resultado de una tarea por varios lectores.** El resultado de una tarea se entrega una vez. Si lo lees dos veces y no es un número, un `bool` o una `rune`, la segunda lectura no compila. Rust hace lo mismo. Una tarea compartida con `iref` es la excepción: cada espera recibe un `iref` del mismo resultado.
- **Combinaciones válidas de capacidad y política de conservación.** Por defecto, admitiría `preserve` solo con una capacidad finita mayor que cero. Con cero plazas, incluso al omitir `size`, no hay mensajes guardados entre los que elegir. Con capacidad ilimitada nunca se alcanza el límite. Rechazar esas combinaciones al compilar sigue el criterio de TypeScript de expresar solo las combinaciones útiles en el tipo de opciones.
- **Cierre de canales y fin del recorrido.** Por defecto seguiría a Go al cerrar una fuente de mensajes. El cierre impide nuevos envíos, los lectores pueden terminar de leer lo pendiente y el recorrido acaba después. Una lectura individual debe distinguir el fin de un mensaje válido, incluso si su valor es `nil`. El nombre de la operación de cierre quedó abierto.
- **Envío de varios valores en un mensaje.** Como en los canales tipados de Rust y Go, cada envío transportaría un solo valor del tipo declarado. Para transmitir varios datos juntos, Zerulean ya dispone de las tuplas, que agrupan los datos en un valor, y de las estructuras con campos nombrados.
- **Operaciones de línea y escritura en los canales estándar.** Como convención, `stdi.line()` lee una línea, `stdo.line(texto)` y `stde.line(texto)` escriben con salto final, y `write(texto)` escribe en esos canales sin añadirlo. La distinción sigue a `ReadLine`, `WriteLine` y `Write` de C#. Se eligieron los nombres de los canales, pero no se ratificó cada método por separado.
- **Fin de entrada y fallo al leer con stdi.line().** Sigue la convención de `ReadLine()` de C# y `readLine()` de Java. `stdi.line()` devuelve `text?`, es decir, texto o `nil`. Una línea vacía da `""`, el fin normal de la entrada da `nil` y un fallo de lectura se puede atender con `rescue`.
- **Dependencias entre parámetros en un valor por defecto.** El valor por defecto de un parámetro puede usar los parámetros que van antes, como en TypeScript.
- **Anidamiento de espacios.** Un espacio puede llevar otro adentro, como los objetos que se desarman en TypeScript.
- **Caso comodín declarado en una unión.** Una unión no declara un caso comodín. Quien convierte recibe el error y decide.
- **Conversión a enum con as y resultado sin coincidencia.** Un enum se busca por clave o por valor, diciendo cuál. `as` no adivina.
- **Tipo que devuelve len().** Por defecto, `len()` devuelve `usize` en arreglos y texto, como en Rust. Es un entero sin signo del tamaño que usa la máquina para las posiciones de memoria. Así coincide con el índice de `for` y se puede comparar con él directamente.
- **Construcción de arreglos con reserva o relleno.** Por defecto se distinguen las dos formas de construir un arreglo, como en Rust. Reservar capacidad crea un arreglo de largo cero. Pedir un largo y un valor de relleno crea ese número de elementos con ese valor. Las opciones `cap` y `len, fill` de `:new()` son una escritura propuesta.
- **Resultado de pop en vacío o fuera de rango.** `pop()` y `popStart()` se detienen con un error si el arreglo está vacío, y `tryPop()` y `tryPopStart()` dan un `Result<T>`, según la regla de `pop`. Para `popAt(i)`, el referente es `Vec::remove(i)` de Rust, que exige una posición válida y se detiene si está fuera del largo.
- **Acceso por índice fuera de rango.** Leer fuera del arreglo es una limitación: detiene el bloque y se atrapa con `rescue`. Go, Rust, C# y Java hacen lo mismo; TypeScript da `undefined`.
- **Tratamiento de índices negativos.** Por defecto, como en Rust, una posición se expresa con un entero sin signo. El literal `-1` como índice se rechaza al compilar. Nunca designa el último elemento del arreglo.
- **Concatenación de arreglos con suma.** Por defecto, como en Go y Rust, `+` no concatena dos arreglos. Puedes añadir los elementos del segundo al primero pasándolos a `push` con `...`.
- **Archivos dedicados a extensiones.** Por defecto puedes organizar las extensiones en archivos dedicados, como en C#. Que un método sea una extensión depende de dónde se declaró su tipo. El nombre del archivo y un sufijo como `.ext.zr` quedan como convenciones de organización.
- **Extensiones que toman posesión del receptor.** Por defecto, una extensión con `*Tipo.m()` recibe la propiedad de la instancia con las mismas consecuencias que un método propio. Se sigue el modelo de Rust para un método que recibe `self` por valor. La regla que permite modificar una instancia con `&` solo cubre el préstamo exclusivo.
- **Macros disponibles en v0.** Las macros llegan después de v0.
- **Tipo numérico sin tamaño explícito.** Por defecto, como en Rust, puedes dejar que se deduzca el tipo de un número o escribir uno concreto, como `i32`, `usize` o `f64`. No hay un tipo genérico `number` o `int`.
- **Soporte de coma flotante de 16 bits.** `f16`, el número con decimales de 16 bits, no entra: los básicos son `f32` y `f64`, los mismos que traen Go y Rust. Queda abierto si se incorpora más adelante.
- **Aritmética decimal exacta.** Los decimales exactos, los que sirven para dinero, no vienen en el lenguaje. Rust y Go los dejan a una librería; C# sí trae `decimal`. Queda abierto si se incorporan más adelante.
- **Tipo inferido de un literal numérico sin sufijo.** Como en Rust, un literal sin sufijo toma el tipo numérico que pide el contexto si su valor cabe. Sin una indicación de tipo, un entero se toma como `i32` y un número con punto decimal como `f64`.
- **Detección de un divisor cero constante.** Como en Go, si el divisor de una división entera es una constante cuyo valor es cero, el compilador rechaza la operación. Si el valor del divisor solo se conoce al ejecutar, se aplica la regla de división entera de Zerulean.
- **Escritura de un literal de runa.** Como en Go y Rust, las comillas simples delimitan una runa. El contenido debe representar un solo valor Unicode.
- **Validación de literales de texto al compilar.** Como en Rust, el compilador rechaza un literal si los caracteres y escapes que contiene producirían texto inválido. Toda la información necesaria ya está en el código fuente.
- **Codificación de un literal según su contexto.** La anotación basta: `saludo: utf16 = "hola"` nace en UTF-16.
- **Conversión comprobada de bytes a texto.** Por defecto, como con `from_utf8` en Rust, al pasar de bytes arbitrarios a texto UTF-8 se comprueba la secuencia completa. En Zerulean corresponde usar `as` para esa conversión comprobada. Si los bytes forman UTF-8 válido, obtienes el texto. Si están mal codificados, obtienes un error.
- **Métodos exigidos por la interfaz UTF.** Con cualquier `UTF` puedes recorrer las letras. Lo que depende de la codificación se pide al tipo concreto.
- **Acceso por posición en vistas de runas.** `s.runes()[5]` funciona y cuenta desde el principio.
- **Orden de bytes de las vistas UTF-16 y UTF-32.** Por defecto, `.bytes()` muestra los bytes de un `utf16` o `utf32` en el orden que tienen en la memoria de la máquina, como `MemoryMarshal.AsBytes` en C#. Así sigue siendo una vista sin copia. Especificar el orden para guardar el texto en un archivo es otra operación.
- **Qué admite push en texto.** `push` sobre un texto recibe uno o varios textos. Para trabajar con bytes sueltos se usa `s.toBytes()`.
- **Igualdad de composiciones Unicode equivalentes.** Por defecto, como en Java con `String.equals`, dos textos deben contener la misma secuencia de valores Unicode para ser iguales. Una `é` formada por una sola runa y una `e` seguida de un acento combinante dan distinto con `==`, aunque se vean iguales.
- **Representación de números mediante interpolación.** Como en C#, al interpolar un número se inserta su representación escrita. Por ejemplo, si `n` vale 42, `"total {n}"` produce `"total 42"`. Se aplica la regla general de las expresiones entre llaves.
- **Escape hexadecimal de un byte.** Si se ofrece `\x` dentro de texto normal, el valor convencional de Rust es aceptar dos dígitos hexadecimales entre `00` y `7F`, los valores ASCII. Así cada escape representa un carácter válido por sí solo. Para expresar cualquier byte, incluidos los valores hasta `FF`, ya existe `byte[]`. El escape específico de un byte no quedó aprobado.
- **Constantes evaluadas al compilar.** Dentro de una función, `!` impide reasignar el nombre aunque su valor solo se conozca al ejecutar el programa. Un `x!` del nivel superior es una constante: se calcula al compilar y solo admite literales, operadores, arreglos y structs de constantes. Las funciones que corren al compilar llegan después.
- **Ocultación de nombres del preludio.** Por defecto, trata los nombres que Zerulean ofrece sin importarlos como nombres ya visibles. Declarar una variable llamada `i32` o `stdo` daría error. Para los tipos básicos, el precedente es C#, que reserva nombres como `int`. Aplicar el criterio a los demás nombres predefinidos es una convención de Zerulean.
- **Aviso por un nombre sin usar que empieza por guion bajo.** Por ahora, el compilador solo avisa de un `_err` sin usar. La idea es que `_err` y `err` reciban el mismo aviso. Es una convención de Zerulean para conservar el único significado acordado del prefijo. Sigue la distinción de Go entre un nombre ordinario como `_err` y el descarte con `_`.
- **Duración de un préstamo local.** Por defecto, sigue a Rust y termina un préstamo local después de su último uso. Desde ese momento puedes volver a modificar el dato aunque sigas en el mismo bloque.
- **Solapamiento de préstamos de lectura.** Por defecto, sigue a Rust y permite que varias partes del programa lean el mismo dato prestado al mismo tiempo. Para modificarlo con acceso exclusivo tienen que haber terminado todos esos préstamos.
- **Préstamos simultáneos de campos distintos.** Por defecto, sigue a Rust y considera cada campo por separado. Una llamada puede modificar un campo en exclusiva y leer otro de la misma estructura cuando son campos distintos y ninguno contiene al otro.
- **Movimiento de un campo opcional.** Al entregar un campo opcional, el campo no se vacía solo: se repone como cualquier otro, y `nil` sirve.
- **Entrega de un campo fijo.** Por defecto, sigue el movimiento parcial de Rust para un campo fijo de una estructura propia. Si entregas el campo, puedes usar los restantes. Como no puedes reasignar el campo fijo, para conservar la estructura entera puedes entregar una copia explícita desde el principio.
- **Entrega de un campo de un struct prestado.** Por defecto, sigue a Rust y conserva intacto el campo de una estructura prestada. Si la función necesita quedarse con el contenido, puedes entregarle una copia con `clone`. Sacar el original dejaría al dueño con un campo sin valor.
- **Préstamo de una referencia durante una llamada.** Por defecto, sigue a Rust al prestar una referencia compartida. Una función que la recibe para leer o modificar el dato durante la llamada usa la referencia existente. El préstamo por sí solo no añade otra referencia al contador y siguen aplicándose las condiciones de acceso exclusivo.
- **Posición de la llave inicial de una función.** Por defecto, escribe la llave inicial en la misma línea que la firma, como en el estilo de Go. Para la sintaxis, acepta también la línea siguiente, como en C#. La posición de la llave quedó como preferencia de estilo.
- **Resolución de rutas y ciclos entre módulos.** Por defecto, resuelve una ruta relativa desde el archivo que contiene el `import`, como en los módulos de TypeScript. Para v0, donde importar no ejecuta instrucciones, admite ciclos entre declaraciones que puedan resolverse por nombre. Si el ciclo impide calcular el tamaño de un tipo, da error por la definición del tipo. Queda sin fijar la búsqueda de extensiones o archivos implícitos.
- **Configuración raíz de proyectos con varios paquetes.** Por defecto, sigue el modelo de espacios de trabajo de Cargo en Rust. Un archivo de configuración en la raíz enumera los paquetes que se construyen juntos. La sintaxis para enumerarlos y enlazar paquetes locales no quedó decidida.
- **Terminología de préstamos y vistas.** Como en Rust, usa «préstamo» para el acceso temporal a un valor que sigue teniendo otro dueño. En un ejemplo puedes llamar «vista» al dato que permite consultar una parte de otro sin copiarla. Es una convención para explicar el código que puedes cambiar, sin introducir dos mecanismos de memoria.
- **Qué marca la palabra lock.** Marca un fallo que sale del cuerpo de un `lock` de escritura, también el de un `defer` de ese cuerpo, y solo sobre lo que tomó ese mismo `lock`. No marcan un `return`, un `break`, un error devuelto, un fallo atendido por un `rescue` dentro del cuerpo ni un lector. Con el `token`, lo compartido se marca si el fallo llega al borde del de arriba.
- **El rescue pegado al lock.** Corre después de soltar, con la marca ya puesta, y atenderlo ahí no la quita.
- **Cuándo se mira la marca.** Con el permiso tomado, antes de probar `entry` y en cada reintento.
- **Varios destinos: todos o ninguno.** Si uno no se puede tomar, se sueltan los que ese `lock` acababa de tomar y el error llega en el `Result`, como `std::lock` de C++.
- **La misma dirección dos veces.** Dos lecturas valen y se toma una vez. Con una escritura no compila; si solo se sabe al correr, es un deadlock y llega como error.
- **Las llaves no se gastan.** `keys.lock()` no consume las llaves, como `Mutex::lock(&self)`.
- **Lo que señalan las llaves vive más que ellas.** Mientras vivan un `RefLock`, unas llaves, un `LockKey` o un `ActiveLock`, no se puede soltar, mover ni hacer `dispose()` de lo que señalan, como el `MutexGuard<'a>` de Rust. Unas llaves armadas con un `@` guardado de antes van dentro de `unsafe`. Mientras vivan llaves sobre `@xs[0]`, `xs` no puede cambiar de largo, aunque le quede capacidad; un `@` suelto no lo impide.
- **El permiso no cruza tareas.** Ni el `ActiveLock`, ni su `release`, ni el `token`, como el `MutexGuard` de Rust, que no es `Send`. Nadie fabrica un `LockToken`, un `LockKey` ni un `ActiveLock` desde afuera, un `ActiveLock` no se clona y `release` no falla.
- **replacePoisoned no entra.** Se repara con un `lock` y `clearPoison()`.
- **Vistas dentro de contenedores.** Una vista puede ir dentro de un arreglo, una tupla, un opcional o una unión mientras viva su origen; si no se puede, no compila y pide `clone`.
- **Entregar algo que está dentro de un ref.** Dentro de un `lock`, pasar a una función con `*` algo que no es tuyo y no se copia solo no compila: se escribe `clone`.
- **Punteros y caminos.** `@this.caja` toma la dirección de todo el camino y `p@.valor` es el campo de lo que hay en `p`. Un callback que usa un `@` se queda con la dirección y no mantiene vivo el dato.
- **mem.alloc al llenarse.** Crece como un `Vec`: puede mudarse, y los `@` que apuntaban adentro dejan de valer, aunque la dirección nueva resulte ser la misma.
- **Arenas y fill.** Soltar una arena con dueños vivos no compila. `fill` con un tipo que no se copia solo clona el relleno para cada posición.
- **Devolver una parte en exclusiva.** Un método con `&this` puede devolver un `&` a una parte de `this`, como `get_mut`.
- **El iterador.** `next` lleva `&`, como `Iterator::next(&mut self)`.
- **Interfaces con tipo como parámetro.** Una interfaz propia puede recibir un tipo, `interface Fuente<T>`.
- **Contratos del preludio.** `Ordered` es un orden total, como `Ord` (`f64` no lo cumple); `Equatable` es lo que se compara con `==`; `Textable` es lo que se puede volver `text` y va en una interpolación, como `Display`; `UTF` pide los métodos propios de las tres codificaciones.
- **Crear un Result propio.** Una función que declara `Result<T>` lo arma con `return valor, nil` o `return nil, err`. Si `T` es `void`, `return nil` es el éxito. Al abrirlo decide el error: si es `nil`, hubo éxito aunque el valor también sea `nil`.
- **Los bordes del tiempo.** Las cuentas siguen las de un `i128`, un `Time` puede ser negativo, pasar a otra unidad redondea hacia abajo y pasar a un tipo más chico es un `as`. El reloj se pide con `Instant:now()` y `DateTime:now()`.
- **match sobre un opcional, sobre rune y sobre algo sin nombre.** Un opcional se separa como una unión, con una rama `nil`. Un `match` sobre `rune` puede omitir `else`. Un `match` que necesite estrechar va sobre una variable.
- **Enum con valores repetidos y rangos al revés.** Dos casos con el mismo valor no compilan. `3..0` no recorre nada, y con extremos constantes el compilador avisa.
- **El puente con Rust.** `String` llega como `text`, `&str` como vista al entrar y como copia en `text` al salir, `Option<T>` como `T?` y `Result<T, E>` como `Result<T>`, con el error convertido en un `Error`.
- **Un plazo negativo.** Un plazo negativo en `wait` vale lo mismo que uno de cero.
- **Detalles de las manijas.** `vref r` y `VRef:new(r)` dan otra manija y `r` sigue disponible; donde se pide un `VRef<T>` se escribe la conversión. `==` entre manijas de distinta clase y del mismo `T` compara la caja. `ref t` sobre una tarea no compila y sugiere `iref t`. Una tarea compartida sin resultado entrega solo el error al esperarla.
- **Detalles de los candados.** `lock @x` siempre es exclusivo. Lo que mide cero bytes no se puede bloquear. En una variable del módulo, bloquear un campo bloquea la variable entera. `entry` admite `"default"`, `"immediate"` o una llamada directa a `Async:until(…)`, y esta última no sirve cuando todos los destinos son `iref`, porque ahí ningún candado se suelta y despierta.
- **Detalles de Asm.** Como en Rust: en x86 y x64 se escribe con la sintaxis de Intel. Entran enteros, decimales y direcciones `@T`; lo que se escribe es un texto fijo, no uno armado al correr. Los registros que las instrucciones modifican además de sus operandos se indican en las opciones: `Asm:exec("…", { clobbers: ["x0"] })`. Un `has` con un nombre que esa familia no conoce no compila.
- **Cómo se encuentra una librería de C.** `"c:sqlite3"` lee la cabecera `sqlite3.h` y enlaza la librería `sqlite3`. Si se llaman distinto o están en otro lado, se dice en la sección `c:` de `zerulean.comp`. Los tipos de C llegan por su tamaño: `int` como `i32`, `double` como `f64`, `size_t` como `usize`, `char*` como `@u8`, y un struct de la cabecera como un struct con `#[layout("c")]`. Un puntero que puede ser nulo llega como opcional.
- **Los dos métodos de Memory.** `reserve(bytes, align): @u8?` aparta un pedazo, o da `nil` si no hay; `unsafe release(p, bytes, align)` lo devuelve, y es `unsafe` porque recibe una dirección, como el `dealloc` de Rust. `mem.at`, `mem.bytes`, `mem.uninit` y `mem.reinterpret` son solo de `SystemMem`. La arena crece por bloques, y cada dueño que sale de ella corre su `[dispose]` cuando le toca; la memoria se devuelve toda junta al soltar la arena.
- **Nombres para moverse por la memoria.** Como en Rust: `p.add(n)` y `p.sub(n)` avanzan y retroceden `n` elementos dentro del mismo trozo; `p.readVolatile()` y `p.writeVolatile(v)` leen y escriben sin que el compilador lo quite. `p.copyTo(q, n)` y `p.copyToNonOverlapping(q, n)` copian los bytes de `n` elementos sin clonarlos ni soltar lo que había en el destino, así que solo valen para tipos sin nada que soltar.
- **Memoria cruda.** Como en Rust, y en `unstructured`: `mem.at<T>(n)` da la dirección que dice el número, que no puede ser cero; `mem.bytes(p)` da los bytes de lo que hay en `p` como vista de lectura; `mem.uninit<T>()` da un lugar sin iniciar, que se escribe por su dirección y se convierte en valor con `assumeInit()`; `mem.reinterpret<T>(x)` lee los mismos bits como otro tipo del mismo tamaño.
- **Variables del módulo que cambian.** Como el `static mut` de Rust: su valor inicial es una constante y no se suelta al terminar el programa. Si algo que corre en una tarea la puede tocar, todos los accesos a esa variable van con `lock` o dentro de `unsafe`; si solo la toca el hilo principal, se usa directo.
- **Detalles de los atómicos.** Como en Rust: `add`, `and` y `or` devuelven el valor que había antes, y `add` da la vuelta al desbordarse. El orden se pide con `{ order: "relaxed" }`, `"acquire"`, `"release"`, `"acqrel"` o `"seqcst"`, que es el de siempre si no se escribe; un orden que la operación no admite (leer con `"release"`, escribir con `"acquire"`) no compila. Un atómico no se clona. `wake()` y `wakeAll()` no devuelven nada.
- **Box está en el preludio.** `Box` se usa sin importarlo, como en Rust y como en el ejemplo de la definición.
- **Tomar una dirección con @ y llegar a lo que hay en ella.** Como los punteros crudos de Rust: `@` toma la dirección de cualquier lugar, una variable, un campo o un elemento. Dentro de `unsafe`, `p@ = valor` escribe en esa dirección y suelta lo que había, como `*p = v`. Leer `p@` de un tipo que no se copia solo lo presta, no lo saca: para quedarte con él, `clone p@`.
- **El nivel de unsafe es léxico.** Como en Rust, una arrow, una tarea o un bloque escrito dentro de un `unsafe` heredan su nivel, y lo que hagan ahí cuenta como uso de ese bloque. Con bloques anidados, el uso cuenta para el más interno que alcanza el nivel, y el de afuera, si queda sin uso, avisa, como el `unused_unsafe` de Rust. Un `unsafe` que no usa nada inseguro también avisa.
- **Comentarios.** Los comentarios van después de `//`, como en C, Java, JavaScript, Go y Rust.
- **Separar una tupla.** Separar una tupla se lleva sus partes, como en Rust: las que se copian solas se copian, así que si todas lo hacen la tupla sigue entera.
- **Dividir entre cero y el entero más chico entre -1.** Dividir un entero entre cero, o el entero más chico entre `-1`, se detiene siempre, también en la versión optimizada, como en Rust.
- **De dónde sale un préstamo cuando no se ve el cuerpo de la función.** En una interfaz o en el tipo de un callback, donde no hay cuerpo que leer, vale la regla de Rust: si hay un solo dato prestado, el préstamo sale de ahí; si es un método, de `this`; si no, no compila: el resultado se devuelve propio, con `clone`.
- **El relleno de mem.alloc.** Con `fill`, el trozo se queda con el relleno y lo clona para cada posición, como `vec![x; n]` en Rust; por eso el tipo tiene que poder clonarse.
- **tryCreate.** `create` se detiene si no hay memoria y `tryCreate` da `nil`, igual que `alloc` y `tryAlloc`.
- **Números dentro de un texto.** Un número dentro de una interpolación sale en su forma más corta, como el `Display` de Rust: `1.0` sale `1` y `0.5` sale `0.5`.
- **Un dispose que espera.** Si el `[dispose]` de un tipo espera, cada valor de ese tipo se cierra a mano en todos los caminos, porque la limpieza automática no puede esperar; Rust tampoco tiene un `Drop` que espere.
- **Orden de las limpiezas automáticas.** Las limpiezas automáticas van al revés del orden en que se declararon las variables, como el `Drop` de Rust; si le das otro valor a una, el anterior se limpia en ese momento.
- **Hasta dónde llega un rescue.** Un `rescue` protege el cuerpo de su bloque, no su cabecera: si falla la condición de un `if` o de un `elif`, o lo que recorre un `for`, el fallo sube. Al final de un `if/elif/else` protege el cuerpo de todas las ramas.
- **Crates en `zerulean.comp`.** Los crates de Rust se declaran en `zerulean.comp`, en la sección `rust:`, con su versión y sus *features*, como en Cargo.
- **Esperar sobre un atómico en una tarea.** Dentro de una tarea `async`, `waitWhileEq` suspende la tarea en lugar de dormir el hilo: decide quien llama, como en todo lo que espera.
- **Variables del módulo que cambian.** Tocar una variable del módulo que cambia, si puede correr en varias tareas, pide `lock` o `unsafe`, como el `static mut` de Rust. Basta con que una tarea la pueda tocar.
- **Las funciones de mem y sus niveles.** `mem.alloc`, `mem.create` y `dispose` son seguras, porque dan dueños. Copiar entre punteros es `structured`. `mem.at`, ver la memoria como bytes y la memoria sin iniciar son `unstructured`.
- **Literales hexadecimales.** Un entero se puede escribir en hexadecimal con `0x`, y los dígitos se pueden separar con `_`: `0x3F20_001C`. Es la forma de Rust, C y casi todos los lenguajes; la usan las direcciones y los registros del bajo nivel.
- **De dónde salen Atomic y el bajo nivel.** `Atomic` se importa de `zr:sync`, como el `std::sync::atomic` de Rust. Las funciones de bajo nivel son métodos de `mem`, la fachada de la memoria, y las que actúan sobre una dirección, métodos de `@T`. Assembly se importa de `zr:asm`, y las librerías de C con `c:`.
- **Imprimir un valor compuesto.** El compilador genera cómo se imprime un struct, un arreglo, una tupla o un enum con datos, como genera `clone`. Sale como se escribe en Zerulean: `[1, 2]`, `(1, "a")`, `Caja { n: 1, nombre: "uno" }`; adentro, el texto va entre comillas. Es el `Debug` de Rust. Si el tipo define `[text]`, vale el suyo.
- **Lo que no se puede imprimir.** Una función, una tarea, un `Yield`, una dirección o una manija no tienen un texto propio. Un tipo que guarda una de ellas pide su `[text]` para imprimirse.
- **Escribir por un índice propio.** Un tipo permite `x[i] = v` con un `[[]]` de receptor `&` que devuelve `&T`: `&Tabla.[[]](i: i32): &Fila`, como `IndexMut` de Rust. Con solo el de lectura, asignar no compila.
- **De f64 a f32.** `as` redondea al más cercano, como Rust, y da error si un número finito no cabe.
- **Lo que no se clona ni se une.** Un `Yield` no se clona, y una unión no lleva un parámetro de tipo suelto (`T | "nada"`): para eso está un `enum` o un struct genérico.
- **Cancelar cuando el resultado ya está.** Si la tarea ya terminó, `wait` entrega su resultado aunque el token esté cancelado, como `Task.WaitAsync` de C#. Una condición de `Async:until` que ya se cumple también entra.
- **Cancelar otra vez.** Cancelar un token ya cancelado no hace nada, y un hijo de un token cancelado nace cancelado.
- **get y filter tampoco clonan.** `xs.get(i)` presta el elemento, como `get` de Rust. `xs.filter(f)` se lleva los elementos que pasan: si se copian solos, `xs` sigue igual; si no, se queda con el arreglo, como `into_iter().filter()`, y para conservarlo se escribe `(clone xs).filter(f)`.
- **Orden de las limpiezas.** Los `defer` y las limpiezas automáticas corren al revés de como se abrieron: lo último que abriste se cierra primero. Así lo hacen Go, C# y Rust.
- **Fin de un recorrido.** El final de un recorrido es distinto de un elemento que vale `nil`, así que un arreglo de opcionales se recorre completo.
- **Frontera de itn.** `itn` llega hasta donde llega el paquete, como `internal` en C#.
- **Un camino vacío dentro de checked.** Si un camino de `checked` no entrega valor, no compila cuando alguien espera el resultado.
- **División constante entre cero en checked.** `checked { return 10 / 0 }` no compila: se ve el error antes de correr.
- **Pareja sin else.** Si un `if` entrega dos valores y alguien los espera, lleva `else`.
- **Un nombre con guion bajo y fijo.** `_dato!` queda fijo: el `!` le gana al `_`.
- **Dónde se ve el fallo de una tarea suelta.** Si una tarea suelta falla, el error sale una vez en la consola y el programa sigue.
- **Cuándo no es un rename.** No sale el warning si se obtiene algo: lo que se copia solo se copia y quedan los dos, `b! := a` lo deja fijo, `b: Figura = a` le cambia el tipo, y `mejor = a` guarda en una variable que ya existía.
- **checked que no revisa nada.** `checked doble(x)` sin profundidad da un warning, porque ahí no hay ninguna cuenta que revisar.
- **Qué tipo tiene cada parte del tiempo.** Lo que sobra y las partes de una fecha son `i32`; el año, un `i64`; el día de la semana, un `Weekday`; los totales, `i128`, con signo. Un `Time` también se multiplica o divide por un entero, como el `Duration` de Rust.
- **Argumentos y variables que no son texto.** Si un argumento o una variable de entorno no es UTF-8 válido, leerlo es una limitación. No se repara a escondidas.
- **Detalles de los bits.** La precedencia es la de Rust: `a & b == 0` compara el resultado de `a & b`, y no lo contrario, como en C. `>>` conserva el signo en los enteros con signo. Correr tantos bits como tiene el tipo, o más, es una limitación, como un desbordamiento, igual que en Rust y en Zig. Un tipo propio puede definir `[&]`, `[|]`, `[^]`, `[<<]` y `[>>]`. Los enteros tienen además `countOnes()`, `countZeros()`, `leadingZeros()`, `trailingZeros()`, `rotateLeft(n)` y `rotateRight(n)`.
- **Qué trae zr:math.** Para decimales: `sqrt`, `cbrt`, `pow`, `exp`, `ln`, `log2`, `log10`, `log(x, base)`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2(y, x)`, `sinh`, `cosh`, `tanh`, `hypot`, `floor`, `ceil`, `round`, `trunc`, `toRadians`, `toDegrees`, `isNaN`, `isInfinite` e `isFinite`. Para todos los números: `abs`, `min`, `max`, `sign` y `clamp(x, min, max)`. Para enteros, además, `pow` y `sqrt`, que da la raíz hacia abajo. Un `pow` entero que no cabe es una limitación.
- **Extern se importa.** `Extern` se importa de `zr:c`, porque solo sirve para llamar a C sin cabecera.
- **Sumar en lo que presta una llamada.** Si un método presta con `&`, una asignación compuesta puede escribir ahí mismo: `veces.getOrSet(palabra, 0) += 1`. Es lo mismo que guardar el préstamo en un nombre y sumarle. La asignación simple no: `f() = v` no compila, igual que un nombre que guarda un préstamo no se reasigna con `=`.
- **El orden de un mapa.** Un mapa y un conjunto se recorren en el orden en que se agregó cada cosa. Reemplazar un valor no mueve su clave, y quitar una no desordena las demás. Dos son iguales si tienen lo mismo, en cualquier orden. Se imprimen como `{"Ana": 31}` y `{1, 2}`.
- **Qué puede ser clave.** La condición es `Hashable`: enteros, `bool`, `rune`, texto, enums, y tuplas, opcionales, arreglos y structs hechos solo de eso. Los decimales no, por el `NaN`. Un tipo con su propio `[==]` tampoco, por ahora: el mapa busca con un hash que podría no coincidir con esa igualdad.
- **El calendario hacia atrás.** Las reglas de hoy valen también para el pasado, sin saltarse ningún día, aunque cada país se saltara algunos al adoptar el calendario gregoriano, como en Python, Go y JavaScript. Un día son 24 horas exactas; los segundos intercalares no cuentan, como en el tiempo Unix.
- **Límites de comparar por partes.** `==` compara arreglos, structs, tuplas, opcionales y uniones por lo que tienen, y un `T` con un `T?`. Una tupla se compara hasta 12 partes. Una función o una tarea no se comparan, ni lo que las guarda.
