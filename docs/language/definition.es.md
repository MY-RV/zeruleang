# Definición de Zerulean

## Qué es Zerulean

Zerulean es un lenguaje de programación de propósito general. Comprueba los tipos antes de ejecutar el programa y se compila a Rust, es decir, el compilador traduce tu código a código de Rust. De Rust viene también su manejo de la memoria: no hay un recolector de basura que recorra los objetos para ver cuáles se pueden liberar. En su lugar, cada dato tiene un dueño, se puede prestar, y solo se cuentan referencias cuando lo compartes a propósito.

Nació como un experimento personal, para ir más allá de lo que se había logrado con SugarLang. Reúne lo que sirve de varios lenguajes sin proponerse sustituir a ninguno: sustituir otro lenguaje sería una tarea titánica, y los gustos de quien diseña Zerulean no tienen por qué ser los de todo el mundo. TypeScript es una inspiración fuerte, pero Zerulean tiene identidad propia.

Escribir el código de todos los días debe ser cómodo, y cambiarlo de estructura también. Cuando importa el rendimiento, tienes que poder decidir cómo se hace una operación, aunque eso te cueste escribir un poco más. En ambos casos se busca lo mismo: tener lo necesario a mano y conservar el control.

Este documento define v0, que es la versión 0.1: solo el núcleo del lenguaje, que hoy compila a través de Rust. Incluye las referencias con candado, los punteros, la memoria de bajo nivel, los arreglos de tamaño fijo y los tipos del tiempo. Para la versión 0.2 la idea es compilar con LLVM, sin cerrarse a eso: también interesa probar GCC y otras opciones, y comparar qué ventajas da cada una. Ese cambio no debería alterar lo que significa un programa. La reactividad y las colas de mensajes llegan después.

Casi todo lo que sigue es una decisión de diseño de Zerulean. Donde no había una preferencia propia, se siguió a Rust, y el texto lo dice. Lo del capítulo 20 son convenciones tomadas de otros lenguajes, que todavía se pueden cambiar. Las razones están en las [decisiones](decisions.es.md), y los principios de los que sale todo esto, en la [guía](guide.es.md).

## Índice

1. [Un programa](#1-un-programa)
2. [Variables y tipos básicos](#2-variables-y-tipos-básicos)
3. [Funciones](#3-funciones)
4. [Decidir y repetir](#4-decidir-y-repetir)
5. [Structs, tuplas y espacios](#5-structs-tuplas-y-espacios)
6. [Enums y uniones](#6-enums-y-uniones)
7. [Valores que pueden faltar](#7-valores-que-pueden-faltar)
8. [Bloques que entregan un valor](#8-bloques-que-entregan-un-valor)
9. [Errores y limpieza](#9-errores-y-limpieza)
10. [Los límites de los números](#10-los-límites-de-los-números)
11. [La memoria](#11-la-memoria)
12. [Arreglos](#12-arreglos)
13. [Texto](#13-texto)
14. [Módulos y proyecto](#14-módulos-y-proyecto)
15. [Métodos, interfaces y extensiones](#15-métodos-interfaces-y-extensiones)
16. [Protocolos, operadores y recorridos](#16-protocolos-operadores-y-recorridos)
17. [Concurrencia](#17-concurrencia)
18. [Lo que Zerulean no tiene](#18-lo-que-zerulean-no-tiene)
19. [Después de v0](#19-después-de-v0)
20. [Lo que se da por hecho](#20-lo-que-se-da-por-hecho)

## 1. Un programa

Fuera de las funciones, un archivo solo contiene declaraciones: funciones, tipos, variables, constantes (`tope! := 42`) e importaciones. El programa empieza a ejecutarse en `main()`, como en Go.

```zr
saludar(nombre: text) {
  stdo.line("Hola, {nombre}")
}

main() {
  saludar("Ana")
}
```

`saludar` recibe un texto y no devuelve nada; `main` la llama. Las llaves dentro de las comillas meten el valor de `nombre` en el texto. `stdo` es la salida normal del programa y su método `line` escribe una línea con su salto; `write` escribe sin añadirlo. Los comentarios van después de `//`. Junto a `stdo` están `stdi`, la entrada, y `stde`, la salida de errores. Los tres se usan sin importar nada.

`main` puede devolver un `i32`, el código con el que termina el programa. Los argumentos y el entorno se leen de `stdp`, el proceso, que está a mano como los tres canales:

```zr
main(): i32 {
  xs := stdp.args()                       // text[], sin el nombre del programa
  if xs.len() == 0 {
    stde.line("falta el archivo")
    return 1
  }
  puerto := stdp.env("PUERTO") ?? "3000"  // text?, nil si no existe
  stdo.line("{xs[0]} en {puerto}")
  return 0
}
```

Al salir con `return` corren los `defer`. `stdp.exit(1)` termina ahí mismo, desde cualquier función y sin correrlos, como en Go y Rust.

## 2. Variables y tipos básicos

Una variable se declara con `:=` y Zerulean deduce su tipo a partir del valor. Si prefieres escribir el tipo, va después del nombre y de dos puntos, y el valor va después de `=`. Esa misma forma, `nombre: tipo`, sirve para los campos y los parámetros. Una vez declarada, la variable se puede cambiar con `=`, salvo que le pongas `!` justo después del nombre: entonces queda fija.

```zr
main() {
  n := 1
  total: i64 = 0
  n = n + 1

  limite!: i32 = 10
  // limite = 20    no compila: es fija

  xs! := [1, 2]
  xs.push(3)       // sí
  // xs = [4]       no compila
}
```

`!` congela la asignación y nada más. A `xs` no le puedes poner otro arreglo, pero al arreglo que tiene sí le puedes agregar elementos. Dentro de una función tampoco quiere decir que el valor se calcule al compilar: `dato! := leer()` es válido aunque `leer` corra con el programa en marcha. Una variable siempre se declara con su valor: `n: i32` sin valor no compila, porque Zerulean no tiene valores por defecto que ponerle.

Fuera de las funciones es distinto: un `x!` del nivel superior es una constante, y su valor se calcula al compilar. Solo puede usar literales, operadores, arreglos y structs hechos de otras constantes, y un resultado decimal tiene que ser finito. Quedan fuera el `? :` y leer por índice. El tipo se fija con el sufijo del número, y la única llamada que se admite es `Extern:new`, para [C](#librerías-de-c):

```zr
TAM! := 4 * 1024
NOMBRES! := ["ana", "luis"]
// INICIO! := calcular()   no compila: no se puede calcular al compilar
```

Las funciones que corren al compilar, como las `const fn` de Rust, llegan después.

Un nombre se declara una sola vez en cada bloque. Y dentro de un bloque no puedes declarar un nombre que tape a otro que ya se veía desde afuera, sea una variable, un parámetro, algo importado o una función del mismo archivo. En los dos casos el programa no compila. La razón es que encontrar un nombre tapado sin querer cuesta mucho tiempo, y es mejor que lo señale el compilador.

Los nombres que empiezan con `_` son la excepción: se pueden volver a inicializar con `:=` en el mismo bloque. Sirve sobre todo para el error que devuelven muchas funciones, porque así no hay que inventarle un nombre nuevo cada vez. Cada `:=` crea un valor nuevo, y un `defer` o una vista de antes siguen con el que tenían:

```zr
main() {
  a, _err := primera()
  b, _err := segunda()
}
```

Cada función devuelve aquí un valor y un error. El segundo `:=` reutiliza `_err`, que no se descarta: después de cada línea puedes consultarlo como cualquier variable.

Los tipos básicos se usan sin importar nada:

| Tipo | Qué guarda |
|---|---|
| `i8`, `i16`, `i32`, `i64` | enteros con signo, de ese número de bits |
| `u8`, `u16`, `u32`, `u64` | enteros sin signo: desde cero |
| `byte` | otro nombre de `u8` |
| `usize` | entero sin signo del tamaño de una dirección de memoria; es el de los largos y los índices |
| `isize` | entero con signo del mismo tamaño |
| `f32`, `f64` | números con decimales |
| `bool` | `true` o `false` |
| `rune` | un valor escalar Unicode, como `'ñ'` |
| `text` | texto en UTF-8 |

Además están los enteros de 128 bits, `i128` y `u128`, que usan los tipos del tiempo. Lo que un programa no use debe poder quedar fuera del binario.

Para fijar el tipo de un número suelto, pégale el nombre del tipo: `42i64`, `65u8`. Sin sufijo, el número toma el tipo que pide el contexto si cabe en él; si nada lo pide, un entero es `i32` y uno con punto decimal es `f64`.

Por último, un arreglo se escribe `[1, 2, 3]`, y su tipo es el del elemento seguido de corchetes: `i32[]`. Si el largo va dentro de los corchetes, `i32[4]`, es un arreglo de tamaño fijo, que se ve en el [capítulo 12](#12-arreglos).

Para medir y fechar hay tres tipos, que se ven en el [capítulo 17](#el-tiempo): `Time`, una cantidad de tiempo; `Instant`, un momento del reloj que nunca retrocede; y `DateTime`, una fecha y hora del calendario.

## 3. Funciones

Una función con nombre se declara escribiendo el nombre, sus parámetros y, después del paréntesis, el tipo que devuelve. No lleva `fn` ni otra palabra delante, porque no hace falta para reconocerla.

```zr
sumar(a: i32, b: i32): i32 {
  return a + b
}

doble(n: i32): i32 => n * 2

main() {
  triple := (n: i32) => n * 3
  stdo.line("{sumar(1, 2)} {doble(4)} {triple(5)}")   // 3 8 15
}
```

Con llaves, el valor se devuelve con `return`; la última expresión no se devuelve sola. Si el cuerpo es una única expresión, puedes escribir `=>` y ahorrarte las llaves y el `return`, como en `doble`. En ambos casos la función con nombre dice qué devuelve; si no lo dice, es que no devuelve nada.

Las funciones con nombre van en el nivel superior del archivo. Dentro de otra función se usan funciones flecha, que no tienen nombre propio y se guardan en una variable, como `triple`. Si después de su `=>` hay llaves, es un cuerpo normal y devuelve con `return`. Una función flecha no necesita decir qué devuelve, porque se ve en su expresión; puedes escribirlo si quieres forzar un tipo o entregar el valor como uno más general, por ejemplo una interfaz.

Una función también puede recibir otra función (un callback) y una cantidad variable de argumentos:

```zr
aplicar(f: (x: i32) => i32, n: i32): i32 => f(n)

contar(...xs: i32[]): usize => xs.len()

main() {
  seis := aplicar((x: i32) => x * 2, 3)

  numeros := [4, 5, 6]
  a := contar(1, 2)        // 2
  b := contar(...numeros)  // 3
}
```

El tipo de una función se escribe como en TypeScript, con paréntesis y flecha: `(x: i32) => i32`. Si no devuelve nada, `(x: i32) => void`. `void` es un tipo y una palabra del lenguaje, así que no sirve de nombre; vale donde va un tipo, también en `Result<void>` y `Async<void>`, y `void?` no existe, porque no hay ningún valor que dejar en `nil`. El callback va siempre en la lista de argumentos: un bloque suelto entre llaves no es un argumento. En cuanto a `...xs`, solo puede llevarlo el último parámetro; dentro de la función es un arreglo que se puede leer pero no modificar. Al llamar, pasas los valores uno por uno o abres un arreglo con `...`.

## 4. Decidir y repetir

Para elegir qué código se ejecuta están `if`, `elif` y `else`. Los paréntesis alrededor de la condición son opcionales, igual que en `for` y `match`. En una condición solo `nil` (la ausencia de valor) y `false` cuentan como falsos; el cero y el texto vacío no. `if 0 { }` y `if "" { }` compilan y entran, y el compilador avisa, porque una condición que siempre se cumple, o que nunca se cumple, casi siempre es un descuido. Si quieres comprobar el cero o el vacío, escribe la comparación: `n == 0`, `s == ""`.

```zr
describir(n: i32) {
  if n < 0 {
    stdo.line("negativo")
  } elif n == 0 {
    stdo.line("cero")
  } else {
    stdo.line(n > 100 ? "grande" : "pequeño")
  }
}
```

El `? :` de la última rama es el ternario de siempre, para elegir entre dos valores. En general, los operadores que Zerulean comparte con TypeScript funcionan como allí, aunque no estén todos.

Cuando comparas un mismo valor contra varios casos, usa `match`:

```zr
responder(codigo: i32) {
  match codigo {
    200, 201 => stdo.line("bien")
    404 => {
      registrar(codigo)
      stdo.line("no existe")
    }
  }
}
```

Los casos que comparten rama se separan con comas. Una rama es una sola expresión después de `=>`, o varias instrucciones entre llaves. Al terminar una rama se sale del `match`: no hace falta `break`, y omitirlo no ejecuta la rama siguiente. Puedes escribir `break` para salir antes de tiempo. Como el valor es un número, este `match` no está obligado a llevar `else`: si llega un 500, no se ejecuta nada. Con texto pasa igual.

Todos los bucles se escriben con `for`, como en Go:

```zr
main() {
  xs := [10, 20, 30]

  for x in xs { usar(x) }              // cada elemento
  for x, i in xs { mostrar(i, x) }     // con su posición; si x es una tupla, (k, v), i
  for i in 0..10 { usar(i) }           // de 0 a 9
  for i in 0..=10 { usar(i) }          // de 0 a 10
  for hayMas() { procesar() }          // mientras se cumpla la condición
  for {                                // sin fin, hasta que algo lo corte
    if terminado() { break }
  }
}
```

El índice de `for x, i in xs` es `usize`, el mismo tipo que devuelve `xs.len()`. Un rango al revés, como `3..0`, no recorre nada, igual que en Rust; si los dos extremos son constantes, el compilador avisa. Y `for x in xs` presta `xs` mientras dura: para cambiarlo, se recorre por posición (capítulo 12).

`break` sale del bucle o del `match` más cercano, y `continue` pasa a la vuelta siguiente del `for` más cercano. Un `if` en medio no los detiene. Fíjate en que un `break` dentro de un `match` de acciones sale del `match` y no del bucle que lo rodea. Para dirigirlos a otro sitio, ponle un nombre al bucle con `#` y úsalo en el salto:

```zr
main() {
  filas := [[1, 2], [-1, 5], [3, 0]]

  for#filas fila in filas {
    for n in fila {
      if n < 0 { continue#filas }   // deja esta fila y pasa a la siguiente
      if n == 0 { break#filas }     // termina los dos bucles
      usar(n)
    }
  }
}
```

## 5. Structs, tuplas y espacios

Zerulean tiene tres formas de juntar varios valores. Un struct es un tipo con nombre, una tupla junta valores por posición y un espacio los junta por nombre para pasarlos a una función o devolverlos.

### Structs

```zr
struct Cuenta {
  id!: i64
  saldo: i64
  alias?: text
}

main() {
  id := 7i64
  cuenta := Cuenta { id, saldo: 100 }
  cuenta.saldo = 50
  // cuenta.id = 8    no compila: el campo es fijo
}
```

Para crear el valor escribes el nombre del tipo y sus campos. Si una variable se llama igual que el campo, basta con escribirla una vez, como `id`. Hay que dar todos los campos, salvo los que llevan `?`: `alias` se omitió y vale `nil`. El `!` significa lo mismo que en una variable, así que `id` no se puede reasignar, mientras que `saldo` sí, siempre que tengas permiso para modificar el struct (ese permiso se explica en [La memoria](#11-la-memoria)). Las dos marcas se combinan en ese orden: `origen!?: text` se puede omitir al crear el valor y después queda fijo.

Un campo puede declarar ahí mismo su propio struct. El tipo nuevo se nombra con el padre, un punto y el campo, y así no tienes que declararlo aparte:

```zr
struct Usuario {
  nombre: text
  direccion: { calle: text }
}

main() {
  casa := Usuario.direccion { calle: "Sol" }
  ana := Usuario { nombre: "Ana", direccion: casa }
}
```

Un struct se identifica por su declaración, no por sus campos. A diferencia de TypeScript, dos structs con los mismos campos son dos tipos distintos. Con los enums y las interfaces pasa igual, y todos ellos, junto con las extensiones, existen mientras el programa corre. Los espacios y lo que se declara con `type`, en cambio, se resuelven por completo al compilar.

### Tuplas

Una tupla agrupa valores por posición. La puedes guardar en un campo o en un arreglo, meterla en otra tupla y devolverla. De hecho, una función que devuelve varios valores está devolviendo una tupla:

```zr
dividir(a: i32, b: i32): i32, Error? {
  if b == 0 { return 0, error("división por cero") }
  return a / b, nil
}

main() {
  cociente, e := dividir(10, 2)

  punto := (3, 4)
  x, y := punto       // 3 y 4
  primero := punto.0  // 3
}
```

Al devolver o recibir varios valores no hacen falta paréntesis, ni siquiera si uno es un error; obligar a ponerlos solo estorbaría. Para separar una tupla en variables se escriben los nombres con comas (también puedes rodearlos de paréntesis), y para leer un solo elemento se usa el punto con su posición, contando desde cero. Una tupla dentro de otra sí conserva sus paréntesis. Separar una tupla se lleva sus partes, como en Rust: las que se copian solas se copian, así que si todas lo hacen la tupla sigue entera.

### Espacios

Un espacio agrupa campos con nombre entre llaves. Con él, una función recibe argumentos por nombre, en cualquier orden y con valores por defecto, sin tener que declarar un struct solo para eso.

```zr
enviar(mensaje: text, { urgente: bool = false, intentos: i32 = 1 }, canal: i32) {
  if urgente { avisar(mensaje, canal) }
  reintentar(intentos)
}

main() {
  enviar("hola", { urgente: true }, 5)      // intentos vale 1

  opciones := ({ intentos: 3, urgente: false })
  enviar("adiós", opciones, 5)
}
```

El espacio puede ir en cualquier puesto, y puede haber varios, mezclados con parámetros normales. Es solo una forma de agrupar: cambia cómo se llama a la función, no lo que hace. Lo que no escribes toma su valor por defecto. Aquí la función usa `urgente` e `intentos` directamente; si prefieres tenerlos bajo un nombre, escribe `op: { urgente: bool = false, intentos: i32 = 1 }` en la firma y usa `op.urgente` y `op.intentos` dentro. La llamada es idéntica. Aunque todos los campos tengan valor por defecto, el espacio se pasa, vacío si hace falta: `f({})`.

También puedes guardar el espacio en una variable local y pasarla, como `opciones`. Lleva paréntesis porque después de `:=`, de `return` o de `=>` unas llaves solas abren un bloque de código, y `({ … })` deja claro que es un grupo de valores. Si los campos ya están en un struct, los abres con `...`: `enviar("hola", ...ajustes, 5)`. En todos los casos el compilador comprueba que nombres y tipos correspondan.

Una función puede devolver un espacio, y quien la llama recoge los campos por nombre, en el orden que quiera:

```zr
type Extremos = { max: i32, min: i32 }

extremos(a: i32, b: i32): Extremos {
  return a > b ? ({ max: a, min: b }) : ({ max: b, min: a })
}

main() {
  { min, max } := extremos(3, 8)
}
```

`type` le da nombre a una forma para reutilizarla en varias firmas. Un espacio puede llevar otro adentro, pero no se puede guardar en un campo ni en un arreglo. Si necesitas conservar esos datos juntos, usa un struct, para que lo guardado tenga un tipo que se pueda identificar.

## 6. Enums y uniones

Un enum es un tipo cuya lista de casos es fija. Los casos pueden no llevar nada, llevar un valor cada uno o llevar todos los mismos campos:

```zr
enum Direccion { Arriba, Abajo }

enum Codigo {
  Ok = 200
  Ausente = 404
}

enum Nota {
  puntos: i32
  aprueba: bool
  A = { puntos: 4, aprueba: true }
  F = { puntos: 0, aprueba: false }
}

Nota.buena(): bool => this().puntos > 3

main() {
  c := Codigo.Ok
  stdo.line("{c} {c()}")              // Ok 200
  puntos := Nota.A().puntos           // 4
  buena := Nota.A.buena()             // true

  for nota in Nota { stdo.line("{nota}") }   // A y F

  porClave := Codigo:fromKey("Ok")
  porValor := Codigo:fromValue(404)
}
```

`Codigo.Ok` es el caso, y al insertarlo en un texto sale su nombre. Si lo llamas con paréntesis obtienes lo que lleva: `c()` es 200, y `Nota.A()` tiene los campos. El tipo de los valores lo deduce Zerulean mirándolos todos juntos, así que no hace falta escribirlo después del nombre del enum. Un enum puede tener métodos, donde `this` es el caso y `this()` son sus datos.

Todos los casos se recorren con `for nota in Nota`, o se piden con `Nota:values()`. Para buscar un caso hay dos operaciones separadas, `fromKey` por su nombre y `fromValue` por su valor. La conversión `as` no hace esa búsqueda, porque tendría que adivinar por cuál de los dos: `"B" as MiEnum` no compila. Dos casos con el mismo valor tampoco compilan, como en Rust, porque `fromValue` no sabría cuál devolver.

Una unión también limita qué valores se admiten, pero no crea casos propios: combina tipos que ya existen, valores concretos, o las dos cosas. No puede llevar un parámetro de tipo suelto, como `T | "nada"`; para eso está un `enum` o un struct genérico.

```zr
type Modo = "leer" | "escribir"
type Tamano = u32 | "sin límite"

struct Circulo { radio: f64 }
struct Cuadrado { lado: f64 }
type Figura = Circulo | Cuadrado

area(figura: Figura): f64 => match figura {
  Circulo => 3.1416 * figura.radio * figura.radio
  Cuadrado => figura.lado * figura.lado
}

mover(d: Direccion) {
  match d {
    Arriba => subir()
    Abajo => bajar()
  }
}
```

Un `match` sobre un enum tiene que cubrir todos sus casos, uno por uno o con un `else` para el resto, y en sus ramas basta el nombre del caso, porque el tipo ya se sabe. Con una unión la exigencia es la misma, todos los casos o un `else`: en ambos la lista es cerrada, mientras que la de los números y los textos no tiene fin. Dentro de la rama de un tipo, el valor ya se usa como ese tipo, con su mismo nombre: `figura.radio` funciona en la rama de `Circulo`. No se le da otro nombre, porque ya se llama `figura`.

## 7. Valores que pueden faltar

Un tipo con `?` es opcional: `text?` contiene un texto o `nil`. Para usar el valor, primero hay que descartar el `nil`, y el compilador sigue esa comprobación:

```zr
saludo(usuario: Usuario?): text {
  if usuario == nil { return "Hola" }
  return "Hola, {usuario.nombre}"
}
```

Después del `if`, `usuario` ya se trata como `Usuario`, porque si fuera `nil` la función habría terminado. Lo mismo vale dentro de un `if usuario != nil { … }`. La comprobación sirve mientras el compilador pueda demostrar que nadie volvió a poner `nil` entre la prueba y el uso.

Hay dos atajos. `usuario?.nombre` lee el campo, o llama al método, si hay valor; si no lo hay, se salta el acceso y el resultado es `nil`. `a ?? b` da `a` si tiene valor y `b` si es `nil`. Solo reemplaza un `nil`: si `a` contiene `false`, se queda en `false`.

```zr
mostrar(usuario: Usuario?, bandera: bool?) {
  nombre := usuario?.nombre ?? "anónimo"
  activa := bandera ?? true
  if bandera != nil { stdo.line("{nombre} ya eligió") }
}
```

Ese último `if` pregunta si hay valor. Escribir `if bandera` sería otra cosa: con un `bool?`, tanto `nil` como `false` cuentan como falsos. Tampoco se puede abreviar una prueba de ausencia junto con una comparación, algo como `n? < 1`, porque no se vería qué pasa con el `nil`. Se escriben las dos: `n == nil || n < 1`.

Un opcional es la unión de `T` y `nil`, así que también se puede separar con `match`, como cualquier unión: una rama para `nil` y otra donde el valor ya se usa como `T`, con su mismo nombre. Un `match` que necesite estrechar el tipo va sobre una variable; si lo que quieres separar es `xs[0]`, guárdalo antes en una, con `clone` si no se copia solo. Un `match` sobre `rune` puede omitir `else`, igual que con los números y el texto.

```zr
mostrarNombre(usuario: Usuario?) {
  match usuario {
    nil => stdo.line("anónimo")
    Usuario => stdo.line(usuario.nombre)
  }
}
```

## 8. Bloques que entregan un valor

Un bloque es un pedazo de código, casi siempre entre llaves, con una cabecera que dice qué hace: `if`, `for`, `match`, `async`, `defer` y otros que verás después. En una función, la cabecera es su nombre. Todos tienen la misma forma, de modo que aprender a leer uno sirve para los demás: cabecera, una etiqueta opcional con `#`, los argumentos, el cuerpo y, si quieres atender un fallo, un `rescue` al final.

Todo bloque abre un scope, o ámbito: la zona donde existen los nombres que declaras adentro. También puedes abrir uno en medio del código con unas llaves solas. (Al revés no siempre se cumple: hay scopes que no son bloques.) Desde un bloque se leen y se cambian las variables de afuera con toda libertad, sin tener que declarar cuáles, al contrario que el `use` de PHP. Los únicos que se comportan distinto son `async`, `fiber` y `thread`, porque pueden seguir corriendo cuando el resto ya siguió de largo ([Concurrencia](#17-concurrencia)).

### A quién le llega un `return`

`if`, `for` y `match` pueden entregar un valor. Cuando alguien está esperando el resultado de un bloque, el `return` de adentro se lo entrega a ese bloque, y la función continúa. Un bloque que solo ejecuta código no tiene a nadie esperando, así que deja pasar el `return` hacia afuera. Los que no lo dejan pasar son `async`, `fiber` y `thread`, porque el `return` termina la tarea, y `defer`, que corre al final.

```zr
precioFinal(esSocio: bool, cantidad: i32): i32 {
  if cantidad == 0 { return 0 }      // sale de la función

  precio := if esSocio {
    descuento := 20
    return 100 - descuento           // le da 80 a precio
  } else {
    return 100
  }
  return precio * cantidad
}
```

Con un `for` usado como valor, el primer `return` termina el recorrido y entrega su valor. Si el recorrido acaba sin encontrar nada, el resultado es `nil`:

```zr
main() {
  numeros := [-3, 5, 8]
  primero := for n in numeros { if n > 0 { return n } }   // 5; el tipo es i32?
}
```

Si de verdad quieres salir de la función desde un bloque cuyo valor alguien espera, escribe `return#`. No repite el nombre de la función, para que al renombrarla no tengas que cambiar también sus salidas. Y si quieres elegir el destino entre varios bloques, ponle una etiqueta, pegada a la palabra que lo abre o delante de las llaves si el bloque está suelto, y usa `return#etiqueta`:

```zr
buscar(filas: i32[][], x: i32): text {
  donde := for#filas fila in filas {
    if fila.len() == 0 { return# "hay una fila vacía" }   // sale de buscar

    posicion := for n, i in fila {
      if n < 0 { return#filas "fila descartada" }         // se lo da a donde
      if n == x { return i }                              // se lo da a posicion
    }
    if posicion != nil { return "en la posición {posicion}" }   // se lo da a donde
  }
  return donde ?? "no está"
}
```

Hay dos bucles cuyo valor alguien espera, `donde` y `posicion`. Un `return` sencillo va al más cercano de los dos, `return#filas` se salta el de adentro y `return#` se salta ambos. Dentro de una tarea o de un callback, `return#` es válido, pero llega solo hasta ahí, porque ese es su tope: están desconectados del flujo de la función de afuera, que quizá ya terminó, así que no pueden sacarte de ella.

### Flechas

En las ramas de `if` y `match`, y en el cuerpo de un `for`, `=> expresión` es la forma corta de un `return` con esa expresión, y como el `return`, va a quien espera el valor; si nadie lo espera, la flecha solo ejecuta la expresión. Las ramas con llaves y las de flecha se pueden mezclar:

```zr
main() {
  n := leerNumero()
  signo := if n < 0 => -1 elif n > 0 => 1 else => 0

  precio := match n {
    0 => 100
    1, 2 => {
      registrar(n)
      return 80
    }
    else => 50
  }

  if n == 0 => avisar()
}
```

La última línea no entrega nada: una flecha puede ser `void`, como en TypeScript, así que una llamada que no devuelve valor también puede ir ahí.

La flecha entrega su valor al bloque, no a la función. Si nadie espera el valor del bloque, el bloque es `void`, como un `match(): void`: cada flecha solo ejecuta su expresión, el valor se descarta y no se revisa su tipo, y el programa sigue después del bloque. Así, `for x in xs => registrar(x)` recorre todo aunque `registrar` devuelva algo. Es como el `=>` de un `match` de Rust o el `->` de un `when` de Kotlin. Para salir de la función desde ahí se escribe `return` entre llaves, que sí pasa hacia afuera.

Varias cabeceras pueden compartir un solo cuerpo. Se leen de izquierda a derecha y cada una envuelve a la siguiente. Si encadenas así y escribes una única flecha al final, el valor llega directo a quien lo necesita; y si hay un `??`, este lo recibe antes que la variable:

```zr
main() {
  filas := [[1, 2], [3, 4]]
  existe := (for fila in filas for n in fila if n == 3 => true) ?? false
}
```

Esto busca en todas las filas. No es lo mismo que poner una flecha en cada cabecera, porque cada flecha es un `return` al bloque que la rodea. En `for fila in filas => for n in fila if n == 3 => true`, el primer `for` devolvería lo que dé el bucle de la primera fila y terminaría ahí, aunque fuera `nil`. Un `for` no salta los `nil` para seguir probando.

### El tipo del resultado

Si todos los caminos de un bloque entregan un valor de tipo `T`, el resultado es `T`. Si alguno termina sin entregarlo, es `T?`; por eso `if listo => 1`, sin `else`, da `i32?`. Si entrega dos valores, el `else` es obligatorio. Si ninguno entrega nada y aun así usas el bloque como valor, no compila.

Puedes anotar el tipo en la variable que recibe o en la cabecera que produce el valor:

```zr
main() {
  listo := hayDatos()
  n: i32 = if listo => 1 else => 0
  nombre := if(listo): text { return "sí" } else { return "no" }
}
```

Si anotas `T`, todos los caminos deben dar un `T`; con `T?` admites que alguno no dé nada. Cuando el bloque envuelve su resultado, el tipo de la cabecera es el de lo que produce el cuerpo, no el de lo que recibes:

| Bloque con un cuerpo de tipo `i32` | Lo que recibes |
|---|---|
| `if`, `for`, `match` | `i32`, o `i32?` si algún camino no entrega valor |
| `async`, `fiber`, `thread` | `Async<i32>`, una tarea |
| `checked` | `Result<i32>`: el número o el error |

Un `break` deja sin valor a quien lo espera, así que el compilador lo vigila. En un `for` usado como valor, señala cada `break` que pueda cortarlo sin entregar nada; si además el tipo pedido no admite `nil`, es un error. En un `match` usado como valor, un `break` dirigido a él no se permite.

También te avisa si un bloque solo envuelve una llamada, como `x := { return calcular() }`, porque puedes quitar las llaves sin cambiar nada.

## 9. Errores y limpieza

Zerulean separa dos situaciones. Los errores normales, como un dato mal escrito, son valores que la función devuelve y que tú revisas, como en Go. Los fallos excepcionales interrumpen la ejecución: se lanzan con `raise` y se atienden con `rescue`. Cada operación falla siempre de la misma manera. Que recojas el error en una variable o no lo hagas no convierte un fallo lanzado en uno devuelto, ni al revés.

### Errores como valores

Una función que puede fallar puede devolver `Error?` junto a su resultado, con `nil` si todo salió bien. El error básico se crea con la palabra `error`: `error("…")`.

```zr
leerEdad(entrada: text): i32?, Error? {
  n, e := entrada as i32
  if e != nil { return nil, e }
  if n < 0 { return nil, error("la edad no puede ser negativa") }
  return n, nil
}

main() {
  edad, e := leerEdad("42")
  if e == nil { stdo.line("tiene {edad} años") }
}
```

`as` convierte un dato a otro tipo y comprueba que se pueda. Lo que entrega es un `Result`.

`Error` es una interfaz explícita con un solo método, `errmsg()`, que da el mensaje. `error("…")` crea el error básico, que la cumple. Un error propio es cualquier struct que la nombre en su línea, así que nada la cumple por accidente; el nombre del método es una sola palabra, como el `sqlite3_errmsg()` de SQLite, para no chocar con un `text()` o un `message()` que el struct tenga para otra cosa:

```zr
pub explicit interface Error {
  errmsg(): text
}

pub struct SinSaldo: Error {
  pub falta!: i64
}

pub SinSaldo.errmsg(): text => "faltan {this.falta} centavos"
```

### `Result`

Lo que trae Zerulean y puede fallar de una forma esperada entrega un `Result<T>`: `as`, `checked`, `lock` y esperar una tarea. Un `Result<T>` es un solo valor que trae el éxito, de tipo `T`, o el error, nunca los dos. El error siempre es un `Error`, así que `Result<T>` es lo mismo que `Result<T, Error>`. Un error no lleva la pila de llamadas, porque capturarla es costoso. El retorno y el error van por canales distintos: `T` es lo que devuelve el bloque, sea un número, una tupla o nada, y que exista un error no le cambia la forma.

Al abrirlo salen dos cosas, el valor y el error, como la pareja `(T?, Error?)`. El que decide es el error: si es `nil`, hubo éxito, aunque el valor también pueda ser `nil`, como al sacar con `tryPop()` un elemento que vale `nil`. Un `Result<void>` no tiene valor que dar: se escribe `err := f()`, o `_, err := f()`. Si el valor es una tupla, llega entera en el primer lugar, o la abres ahí mismo:

```zr
main() {
  n, e := "42" as i32
  if e == nil { usar(n) }               // aquí n ya es un i32

  t := async partir(10, 3)              // partir devuelve (i32, i32)
  (cociente, resto), err := t.wait()
}
```

En cuanto compruebas ahí mismo que el error es `nil`, el compilador te deja usar el valor como un `T`, porque sabe que hubo éxito.

Si no recoges un `Result`, por ejemplo al escribir `lock(cuentas) { … }` o `t.wait()` sin nada a la izquierda, el compilador te avisa, como Rust. Si lo dejas así y llega un error, se pierde: en un `lock`, el cuerpo no corre. Para ignorarlo a propósito y callar el aviso, lo recibes con `_ :=`, como el `let _ =` de Rust:

```zr
_ := t.wait()
```

Tus propias funciones devuelven lo que tú decidas. Una que declara `Result<T>` lo arma con la misma forma de pareja: `return valor, nil` es el éxito y `return nil, err` el error, como el `Ok(valor)` y el `Err(e)` de Rust; si `T` es `void`, `return nil` es el éxito. Además de convertir texto en números, `as` sirve para validar un dato externo contra una unión: con `type Modo = "leer" | "escribir"`, `modo, e := entrada as Modo` da error si `entrada` no es ninguno de los dos.

Si devuelven `T?` y `Error?`, el compilador hace la misma deducción y puede demostrar que cada salida entrega exactamente uno. `leerEdad` cumple, y por eso `edad` se usa directamente. La firma sola no basta para saberlo. Tampoco hay una regla sobre qué acompaña a un error: `dividir`, en el capítulo 5, devuelve `0` junto al suyo, porque su firma promete un `i32`.

### `raise` y `rescue`

`raise` lanza un fallo a partir de un texto o de cualquier `Error`. `rescue`, puesto después de un bloque, protege el cuerpo de ese bloque, no su cabecera: si falla la condición de un `if` o lo que recorre un `for`, el fallo sube. Si falla el cuerpo, se ejecuta el `rescue`, que puede dar un resultado de reemplazo; si no, queda el resultado normal. Con `rescue(e)` recibes el error como un `Error`, la interfaz, sin importar qué struct lo lanzó: va en una caja, como el `Box<dyn Error>` de Rust.

```zr
cargar(ruta: text): i32 {
  if ruta == "" { raise "falta la ruta" }
  return contarLineas(ruta)
} rescue(e) {
  registrar(e)
  return 0
}

main() {
  n := { return cargar("datos.txt") * 2 } rescue => 0

  { procesar(n) } rescue(e) {
    registrar(e)
    raise e
  }
}
```

Todo bloque puede llevar `rescue`. Si lo que entrega es una sola expresión, se escribe con flecha. `raise e` vuelve a lanzar el mismo error para que lo atienda otro más afuera.

Un fallo sube por las llamadas, como una burbuja, hasta el `rescue` más cercano que esté activo. Si `contarLineas` falla, lo atiende `cargar`, y a `main` no le llega nada, a menos que `cargar` lo vuelva a lanzar. Así, por ejemplo, un servidor puede contener el fallo de una petición sin caerse.

En un `if` con varias ramas, la posición del `rescue` decide qué protege:

```zr
main() {
  listo := hayDatos()
  x := leerNumero()
  y := leerNumero()

  // protege solo la primera rama
  a := if listo { return calcular() } rescue { return 0 } else { return cargar() }

  // protege las dos
  b := if listo { return calcular() } else { return cargar() } rescue { return 0 }

  // con flechas; cada camino entrega una pareja
  c, e := if y != 0 => x / y, nil else => nil, error("división por cero") rescue => nil, error("no cabe")
}
```

En una cadena de cabeceras que comparten cuerpo, el `rescue` del final es del último bloque, el más cercano al cuerpo. En `async if listo => x / y rescue => 0`, protege al `if`, incluida la división.

### `defer`

`defer` deja un trabajo para el momento en que se cierra el scope donde lo escribes:

```zr
procesar(rutas: text[]) {
  for ruta in rutas {
    archivo := abrir(ruta)
    defer archivo.cerrar()
    if archivo.vacio() { continue }
    leer(archivo)
  }
}
```

El cuerpo del `for` es un scope, así que cada archivo se cierra al terminar su vuelta, también cuando la corta el `continue`. Para esperar al cierre de otro scope, se usa su etiqueta: `defer#filas`. Un `for` tiene dos scopes, como en Go y en casi todos los lenguajes: el de su cabecera, escondido, que guarda los valores de la cabecera y dura todo el recorrido, y el del cuerpo, que se abre en cada vuelta. La etiqueta nombra el de la cabecera, así que `defer#filas` corre cuando termina el recorrido. Si hay varios `defer` en el mismo, corren al revés de como se escribieron, como platos apilados: el primero que entra es el último que sale. Así lo que abriste después, que casi siempre depende de lo anterior, se cierra antes. Go, C# y Rust hacen lo mismo.

`defer` acepta una llamada o un bloque, y las dos formas son lo mismo: la llamada es un bloque sin llaves, como en `async f()`. Por eso sus argumentos se leen al cerrar el scope, no al escribir el `defer`, y si el bloque solo tiene la llamada, el compilador avisa que sobran las llaves. En un bloque, `return` sin valor termina solo ese trabajo. Con valor no compila, y `return#` tampoco sirve, porque la función ya decidió qué devolver. Tampoco compila un `break` o un `continue` dirigido a un bucle de afuera, ni siquiera con etiqueta.

Los `defer` corren siempre que se cierra su scope, haya salido bien o mal: al terminar normal, con `return`, `break` o `continue`, y también cuando sube un fallo, sea un `raise` o una limitación. Para eso existen: si algo se rompe, la conexión se cierra igual. Corren antes que el `rescue` del mismo bloque, como en Go, donde `recover` vive dentro de un `defer`. Si un `defer` falla, los demás corren igual, porque cada uno es independiente. Y si ya subía un fallo y un `defer` también falla, el `rescue` recibe el último y el primero queda encadenado a él; si nadie lo atiende, el mensaje muestra los dos, como Go con `panic: … panic: …`. Como `defer` es un bloque, y todo bloque puede llevar `rescue`, el fallo de un cierre se puede atender ahí mismo para que no tape al original:

```zr
defer { db.cerrar() } rescue(e) {
  stdo.line("al cerrar: {e}")
}
```

No los corren `stdp.exit` ni las tareas que se cortan al terminar `main`.

## 10. Los límites de los números

Puedes combinar dos enteros de tipos distintos sin escribir nada si todos los valores de uno caben en el otro. Con `usize` e `isize` se cuenta lo que cabe en cualquier máquina: a `usize` entran `u8` y `u16`, a `isize` entran `i8`, `i16` y `u8`, y desde ellos hacia otro tipo se convierte. Si alguno podría no caber, se convierte con `as`, que entrega el número o un error:

```zr
main() {
  a := 10
  b: i64 = 20
  suma := a + b                // i64

  grande := 500
  pequeno, e := grande as u8   // e trae un error: en u8 cabe hasta 255
}
```

Por esa regla, `i32` y `usize` no se mezclan directamente: hay que convertir uno de los dos.

De decimal a entero, `as` quita los decimales y después mira si cabe: `1.9 as i32` da `1`, y `300.5 as i8` da error, porque `300` no cabe en un `i8`. `NaN` también da error. Si quieres otra cosa, lo dices antes: `round(x) as i32` redondea y `trunc(x) as i32` deja explícito que se cortan los decimales. Al revés, de entero a decimal, se hace como en Rust: si el número no cabe exacto, queda el decimal más cercano, sin error. De `f64` a `f32` también se redondea, y da error si un número finito no cabe.

```zr
import { round } from "zr:math"

main() {
  x := 2.7
  a, e := x as i32            // 2
  b, e2 := round(x) as i32    // 3
}
```

Cada tipo de número lleva sus límites: `i32:MAX`, `u8:MIN`, `f64:MAX`. Y para escribir un decimal con las cifras que quieras está `precio.toFixed(2)`, que redondea y da un texto.

Las matemáticas se importan de `zr:math`. Son funciones sueltas, y `Math` las tiene también, por si un nombre te estorba en ese archivo: `Math:max(a, b)` es lo mismo que `max(a, b)`.

```zr
import { sqrt, round, max, PI, Math } from "zr:math"

main() {
  stdo.line(sqrt(9.0))           // 3
  stdo.line(round(2.0 * PI))     // 6
  stdo.line(max(3, 7))           // 7
  stdo.line(Math:min(3, 7))      // 3
}
```

Están las de siempre: `abs`, `min`, `max`, `sign` y `clamp` para todos los números; `sqrt` y `pow`, también en enteros, donde `sqrt` redondea hacia abajo; y para decimales `floor`, `ceil`, `round`, `trunc`, `exp`, `ln`, `log2`, `log10`, `log`, `cbrt`, `hypot`, las trigonométricas (`sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2(y, x)`, `sinh`, `cosh` y `tanh`), `toRadians`, `toDegrees`, `isNaN`, `isInfinite` e `isFinite`. Una potencia entera que no cabe es una limitación, como cualquier cuenta.

### Los bits

Los enteros tienen las operaciones de bits de siempre: `&`, `|`, `^` (uno u otro, pero no los dos), `<<` y `>>`, cada una con su asignación, como `|=`.

```zr
LEER! := 1
ESCRIBIR! := 2

main() {
  permisos := LEER | ESCRIBIR
  if permisos & ESCRIBIR != 0 { stdo.line("puede escribir") }
  permisos ^= ESCRIBIR       // se lo quita
  stdo.line(permisos << 3)   // 8
}
```

`permisos & ESCRIBIR != 0` compara el resultado del `&`, como en Rust. En C y en JavaScript se leería al revés, y es un error clásico. `>>` conserva el signo en los enteros con signo, y correr tantos bits como tiene el tipo, o más, es una limitación. `bool` también tiene `&`, `|` y `^`, que siempre miran los dos lados. `~x` voltea todos los bits de un entero, como en C y en JavaScript, y `!` es para `bool` y para preguntar si un opcional está vacío. Un número se puede escribir en binario, `0b1010`, además de en hexadecimal, `0xff`, y los dígitos se pueden separar con `_`: `0x3F20_001C`. Hay además métodos para contar y girar bits: `countOnes()`, `countZeros()`, `leadingZeros()`, `trailingZeros()`, `rotateLeft(n)` y `rotateRight(n)`.

Si divides un entero entre cero, el cálculo se detiene, y mientras desarrollas también si el resultado de una cuenta no cabe en su tipo. A esto Zerulean lo llama una *limitación*, porque describe un límite de la máquina y no necesariamente un fallo de quien escribió el programa. Como en Rust, el desbordamiento de una suma, resta o multiplicación se revisa mientras desarrollas; en la versión optimizada no se revisa y el número da la vuelta, como en Go, C# y Java: `2147483647 + 1` da `-2147483648`. Dividir entre cero, o el entero más chico entre `-1`, se detiene siempre, también en la versión optimizada, como en Rust. Si en un cálculo te importa enterarte siempre, usa `checked`. Una división entera entre un cero explícito, como `10 / 0` o `10 % 0`, no compila. Con decimales no hay limitación: `1.0 / 0.0` da infinito, con el signo que corresponda, y `0.0 / 0.0` da NaN, el valor que significa «no es un número».

Una limitación se puede atender con `rescue`, como cualquier fallo. Pero si lo que quieres es recibirla como un valor, para no comprobar cada operación a mano, está `checked`:

```zr
sumarTodo(xs: i32[]): i32?, Error? {
  return checked {
    total := 0
    for x in xs { total += x }
    return total
  }
}

main() {
  suma, e := sumarTodo([1, 2, 3])
  if e == nil { stdo.line("{suma}") }
}
```

El cuerpo puede tener bucles y lo que haga falta, y su `return` entrega el valor al `checked`. Por fuera recibes un `Result`: el número o el error.

`checked` solo revisa las cuentas escritas en su bloque. Las de una función que llames desde ahí no, porque son de otro scope: si una se desborda, pasa lo de siempre. Si quieres entrar en ellas, lo pides con la profundidad:

```zr
doble(n: i32): i32 => n * 2

main() {
  n, e := checked({ depth: 1 }) doble(2000000000)   // e trae el desbordamiento
}
```

`depth: 1` entra en las funciones llamadas desde ahí. Sin eso, `checked doble(x)` es lo mismo que `checked { return doble(x) }`, y ninguna de las dos formas revisa nada; el compilador te avisa.

## 11. La memoria

En Zerulean cada dato tiene un dueño: la variable, el campo o la función que lo tiene. A partir de ahí, con un dato se pueden hacer cuatro cosas: moverlo a otro dueño, prestarlo un rato, copiarlo o compartirlo.

### Mover y copiar

Al asignar un dato a otra variable, se mueve: la nueva es la dueña y la anterior ya no sirve. Los pocos tipos que se copian solos, abajo, son la excepción.

```zr
main() {
  a := [1, 2, 3]
  b := a          // se mueve, con un aviso
  // leer(a)        no compila: a ya no tiene el arreglo

  c := clone b    // copia: b y c son independientes
  n := 5
  m := n          // un número se copia solo
}
```

Solo los números, `bool`, `rune`, los casos de un enum y las uniones hechas solo de eso o de literales se copian solos; un caso de enum es como una referencia a su tabla. Todo lo demás se mueve siempre, por pequeño que sea: un texto, un arreglo, un struct, una tupla o un opcional como `i32?`. También una dirección `@T`, los tipos del tiempo (`Time`, `Instant` y `DateTime`) y los arreglos de tamaño fijo, aunque en Rust se copien solos. Para quedarte con dos, pides la copia con `clone`, que copia todo lo que el dato posee, incluidos los arreglos y structs que lleve adentro.

La línea `b := a` da un aviso porque solo le cambia el nombre al dato y no se gana nada. No avisa si se consigue algo: si el dato se copia solo y quedan los dos, si `b! := a` lo deja fijo, si `b: Figura = a` le cambia el tipo, o si se guarda en una variable que ya existía.

### Prestar y entregar

Para pasarle un dato a una función, es ella quien dice en su firma qué va a hacer con él. La marca va delante del tipo; en un método, delante del tipo al que pertenece.

| Parámetro | Método | Qué puede hacer |
|---|---|---|
| `xs: i32[]` | `Contador.leer()` | leerlo: lo toma prestado |
| `xs: &i32[]` | `&Contador.avanzar()` | modificarlo: lo toma prestado en exclusiva |
| `xs: *i32[]` | `*Contador.cerrar()` | quedárselo: pasa a ser su dueño |

El acceso a un dato se marca con símbolos, porque lo describen; las acciones, como `raise` o `rescue`, se escriben con palabras. La llamada se escribe igual en los tres casos:

```zr
contar(xs: i32[]): usize => xs.len()

agregar(xs: &i32[]) { xs.push(4) }

archivar(xs: *i32[]) { guardarEnDisco(xs) }

main() {
  datos := [1, 2, 3]
  agregar(datos)
  stdo.line("{contar(datos)}")   // 4
  archivar(datos)
}
```

`agregar` cambia el arreglo de `main`, que sigue siendo su dueño y ve el cambio. `archivar` se lo queda. Si después de esa línea `main` volviera a usar `datos`, no compilaría: para quedarte con los dos escribes `archivar(clone datos)`. Zerulean nunca clona por ti, así que toda copia se ve en el código; las que hacen `fill` o `toSorted()` son parte de lo que se les pide. Un elemento que sigue dentro de un arreglo, si no se copia solo, tampoco se puede entregar, como en Rust, porque dejaría un hueco; lo clonas o lo quitas del arreglo.

Un préstamo para modificar es exclusivo: mientras dura, nadie más puede leer ni cambiar ese dato, y no puede empezar hasta que terminen los préstamos de lectura. Leer sí pueden varios a la vez, como en Rust. El préstamo local termina en el último uso, no al cerrar el bloque. Por lo mismo, una llamada no puede recibir un dato en exclusiva en un argumento y otra vez el mismo dato en otro, aunque ese otro solo lo lea. Dos campos distintos del mismo struct sí, si ninguno contiene al otro, como en Rust.

### Entregar un campo

Si eres dueño de un struct, puedes entregar uno solo de sus campos. Los demás campos se siguen usando, pero para usar el struct completo tienes que reponer el que se fue.

```zr
mudar(u: *Usuario, nueva: *Usuario.direccion) {
  guardar(u.direccion)      // guardar pide *: el campo se va
  stdo.line(u.nombre)       // los otros siguen ahí
  u.direccion = nueva       // se repone
  guardarUsuario(u)         // vuelve a estar completo
}
```

Un campo opcional tampoco se vacía solo; se repone como cualquier otro, y `nil` sirve, como en Rust. Un campo fijo no se puede reponer: si vas a necesitar el struct entero, entregas desde el principio una copia con `clone`. Y si el struct no es tuyo sino prestado, no puedes sacarle un campo, porque dejarías a su dueño con un hueco: también ahí entregas una copia con `clone`, como en Rust.

### Vistas

Una vista deja leer un dato, o una parte, sin copiarlo. Es lo que obtienes al recortar un texto o un arreglo con un rango, y lo que recibe una función cuyo parámetro de texto o arreglo no lleva marca.

```zr
struct Solicitud { ruta: text }

main() {
  linea := "GET /inicio"
  ruta := linea[4..11]      // vista de "/inicio"
  s := Solicitud { ruta: clone ruta }   // el campo guarda su propia copia
}
```

Una vista puede estar en una variable local, pasar como argumento o devolverse, siempre que el original siga vivo. También puede ir dentro de un arreglo, una tupla, un opcional o una unión, como el `Vec<&str>` de Rust; si el contenedor no puede conservarla, no compila y pide `clone`. Un campo, en cambio, guarda sus propios datos. Por eso, al crear `Solicitud` a partir de una vista, se escribe `clone`. Con un literal, como `Solicitud { ruta: "/" }`, no hace falta.

Cuando una función devuelve algo prestado, hay que saber de dónde salió, porque el resultado solo se puede usar mientras viva ese origen. No se escribe nada: el compilador lo saca del cuerpo de la función, siguiendo el valor aunque se haya renombrado, extraído o pasado por otras llamadas.

```zr
masLargo(a: text, b: text): text {
  if a.len() >= b.len() { return a }
  return b
}
```

Aquí el resultado puede venir de `a` o de `b`, así que vive mientras vivan los dos. Si lo usas cuando alguno ya no existe, no compila; si lo necesitas más tiempo, escribes `clone masLargo(a, b)`. Donde no hay cuerpo que leer, en una interfaz o en el tipo de un callback, vale la regla de Rust: si hay un solo dato prestado sale de ahí, si es un método sale de `this`, y si no, no compila: el resultado se devuelve propio, con `clone`. Un método con `&this` también puede devolver una parte de `this` prestada en exclusiva, con `&` en el retorno, como el `get_mut` de Rust:

```zr
struct Fila { n: i32 }
struct Tabla { filas: Fila[] }

&Tabla.primera(): &Fila => this.filas[0]
```

### Callbacks

Si un callback se guarda o se devuelve, no se sabe cuándo se va a llamar, así que se queda con los datos que usa y afuera ya no están. Si los necesitas, clónalos antes:

```zr
main() {
  dato := [1, 2, 3]
  copia := clone dato
  alGuardar(() => leer(copia))   // el callback se queda con copia
  leer(dato)                     // dato sigue aquí
}
```

Si el callback corre ahí mismo, como el de `xs.map(…)`, se comporta como cualquier bloque y no pierdes nada.

### Compartir con `ref`

Cuando varias partes del programa tienen que usar el mismo dato, se comparte con `ref`. `ref x` mete `x` en una caja compartida y te da una manija; `x` pasa a la caja y ya no se usa, salvo que se copie solo. Es el atajo de `Ref:new(x)`. Otra manija a la misma caja se pide con `ref` sobre la que ya tienes, o con `clone`, que es la forma que sirve también para `iref` y `vref`. Todas llegan a la caja, sin capas:

```zr
struct Contador { n: i32 }

main() {
  a := ref Contador { n: 0 }
  b := ref a              // otra manija, la misma caja
  err := lock a.write {
    a.write.v.n += 1
  }
  n, err2 := lock b.read {
    return b.read.v.n     // 1: es la misma caja
  }
}
```

`tercero := b` no comparte nada: mueve la manija, y `b` deja de servir, como cualquier otro dato. Pasarla a una función que solo va a leer o modificar el dato tampoco crea otra manija, como en Rust. `clone a` da otra manija del mismo tipo, igual que `ref a`, sin tomar el candado: es el `Arc::clone` de Rust. `Ref:new(a)`, en cambio, crea una caja nueva que guarda la manija `a`, y da un `Ref<Ref<Contador>>`.

Lo que hay dentro de la caja se toca por una de sus portillas, y solo con su candado tomado. Las portillas son campos fijos de cada manija: `read`, para leer, y, en un `ref`, `write`, para escribir. Las dos llevan al mismo dato y al mismo candado. Se pasan a `lock`, y dentro del bloque el valor está en su `.v`. Todo lo del candado está en [Concurrencia](#proteger-lo-compartido).

```zr
pub struct RefLock<T>: MustLock<T> {
  pub v: T
}

pub struct VRef<T> {
  pub read!: RefLock<T>
}

pub struct Ref<T> {
  pub read!: RefLock<T>
  pub write!: RefLock<&T>
}

pub struct IRef<T> {
  pub read!: RefLock<T>
  pub v!: T
}
```

Lo prestado sigue la regla de los parámetros, también como argumento de un tipo: sin marca, solo se lee; con `&`, se cambia. `RefLock<T>` deja leer, y lo de solo leer vale también para sus campos: no se asigna un campo, no se hace `push` en un arreglo de adentro ni se llama un método `&`. `RefLock<&T>` deja escribir. Es lo que hace Rust con `&T` y `&mut T`.

Hay tres clases de manijas, cada una con su palabra:

| | `ref` | `vref` | `iref` |
|---|---|---|---|
| Tipo | `Ref<T>` | `VRef<T>` | `IRef<T>` |
| Qué es | la caja compartida | una manija de solo lectura a una caja que otros escriben | una caja congelada: nadie la escribe nunca |
| `read` | sí | sí | sí, y no toma nada |
| `write` | sí | no | no |
| Se crea con | `Ref:new(x)` o `ref x` | `VRef:new(r)` o `vref r` | `IRef:new(x)` o `iref x` |

`VRef` es la base de las otras dos: tiene solo lo que las tres comparten, la portilla `read`. `VRef:new` acepta un `Ref` o un `IRef`, y de un `vref` no se vuelve a un `ref` ni a un `iref`.

Una función que solo lee pide la portilla de lectura, y le sirve cualquiera de las tres manijas, porque las tres tienen la misma. Pasar `r.read` la presta mientras dura la llamada. Para guardarla o mandarla a otra tarea se clona: la portilla clonada es otra manija, con el mismo permiso, y mantiene viva la caja.

```zr
total(p: RefLock<Contador>): i32 {
  n, err := lock p {
    return p.v.n
  }
  if err != nil { return 0 }
  return n
}

main() {
  r := ref Contador { n: 3 }
  i := iref Contador { n: 5 }
  a := total(r.read)
  b := total(i.read)
  lector := clone r.read    // otra manija que solo lee
}
```

Un `iref` se lee directo, sin candado, con `.v`. Nunca presta su `v` con `&`, así que `config.v.nombre = "otro"` no compila, como el `Arc<T>` de Rust. Su portilla `read` existe para que sirva donde se pide leer, y su `lock` no toma nada. Está congelado por dentro, salvo lo que trae su propio candado, como un `Ref`, o es atómico: eso sigue cambiando, con su `lock` o con sus operaciones. Con el `iref` en la mano, `lock i.read { … }` sobra, y el compilador avisa. `ref` sobre un `iref` no compila, porque ya es una caja; otra manija de un `iref` se pide con `clone`.

```zr
struct Config {
  nombre: text
  visitas: Ref<Contador>
}

main() {
  config := iref Config {
    nombre: "zerulean",
    visitas: ref Contador { n: 0 }
  }
  stdo.line(config.v.nombre)     // sin candado
  err := lock(config.v.visitas.write:{v: c}) {
    c.n += 1
  }
}
```

`:{v: c}` es el desarme en línea, opcional: saca el `v` de la portilla con un nombre corto, y ese nombre solo vale con el permiso tomado.

Al comparar manijas, `==` mira lo que la manija tiene a la vista, que es a qué caja apunta; el contenido está detrás del candado y no se lee. `===` compara la dirección de los dos objetos, así que dos manijas de la misma caja dan `false`:

```zr
a := ref 5
b := ref a
c := ref 5
mismaCaja := a == b      // true
otraCaja := a == c       // false
mismaManija := a === b   // false: son dos manijas distintas
```

Para comparar lo de adentro se toman los candados y se comparan los valores.

Dentro de un `lock`, lo que está en la caja no es tuyo. Si una función pide `c: *Contador`, `toma(a.write.v)` no compila: no se puede sacar el valor de la caja sin dejar un hueco, como en Rust. Se escribe `toma(clone a.write.v)`.

### Guardar aparte con `Box`

Un struct guarda sus campos en línea. Por eso un campo no puede ser del mismo tipo que su struct: un `Nodo` tendría que caber dentro de otro `Nodo`, sin fin, y el compilador lo rechaza. Una lista, un árbol o el AST de un intérprete necesitan que el siguiente se guarde aparte. Para eso está `Box<T>`, que se crea con `Box:new(valor)`, y lo que guarda se lee llamándolo, como si fuera una función:

```zr
struct Nodo {
  valor: i32
  next: Box<Nodo>?
}

sumar(n: Nodo): i32 {
  if n.next == nil { return n.valor }
  return n.valor + sumar(n.next())
}

main() {
  lista := Nodo {
    valor: 1,
    next: Box:new(Nodo { valor: 2, next: nil })
  }
  stdo.line("{sumar(lista)}")   // 3
}
```

`Box` no es una pieza especial del lenguaje ni necesita `unsafe`: es un struct escrito en Zerulean normal, que guarda una función que devuelve el valor, y su `[call]` la llama y lo presta. Como el campo que guarda una función ya va aparte, eso basta para romper el ciclo.

### Punteros y `unsafe`

`@T` es el tipo de una dirección de memoria, `@x` la dirección de `x` y `p@` lo que hay en ella. `@this.caja` toma la dirección de todo el camino, y el `@` del final se lee de izquierda a derecha, como un campo: `p@.valor` es el campo `valor` de lo que hay en `p`. Tomar una dirección y pasarla es libre. Seguirla solo se puede dentro de un bloque `unsafe`, porque el compilador no puede garantizar que lo que señala siga vivo. Es lo que hace Rust con sus punteros crudos.

```zr
main() {
  x := 5
  p := @x
  // stdo.line("{p@}")    no compila: seguir un @ pide unsafe
  unsafe {
    stdo.line("{p@}")
  }
}
```

`unsafe` también va como marca delante de una función. Esa función solo se llama desde un bloque `unsafe`, y el requisito termina en el bloque: una función segura puede usarla dentro de su propio `unsafe { }` sin volverse `unsafe` ella.

Un callback que usa un `@` se queda con la dirección, no con el dato, y no lo mantiene vivo.

`unsafe` habilita una lista cerrada, la de Rust sin las uniones de C, que Zerulean no tiene porque sus uniones siempre saben qué llevan: seguir un `@`, llamar una función marcada `unsafe`, tomar un `lock` sobre una dirección que se guardó antes y tocar una variable del módulo que cambia sin `lock`. Todo lo demás se sigue comprobando dentro del bloque. Una variable del módulo que cambia, si alguna tarea la puede tocar, se toca con `lock` o dentro de `unsafe`, como el `static mut` de Rust.

`unsafe` funciona como `checked`: recibe el bloque directo, o unas opciones y después el bloque. Tiene dos niveles, y la línea entre ellos es si se sabe qué tipo hay en la memoria. El nivel por defecto, `structured`, trabaja con memoria con estructura: cada dirección salió de algo real y tiene el tipo que dice. `unstructured` es para la memoria sin estructura: un número que pasa a ser dirección, bytes leídos como otra cosa, o código que el compilador no ve.

```zr
unsafe { x := p@ }
unsafe({ level: "unstructured" }) { … }
```

| Lo que se hace | En Rust | En Zerulean |
|---|---|---|
| Seguir una dirección | desreferenciar `*mut T` | `structured` |
| Llamar una función `unsafe` | `unsafe fn` | el nivel con que se marcó |
| Tocar una variable del módulo sin `lock` | `static mut` | `structured` |
| Moverse dentro de un mismo trozo | `ptr.add` | `structured` |
| Copiar entre direcciones del mismo tipo | `ptr::copy` | `structured` |
| Leer y escribir *volatile* | `read_volatile` | `structured` |
| Ver la memoria como bytes | `slice::from_raw_parts` | `unstructured` |
| Memoria sin iniciar | `MaybeUninit` | `unstructured` |
| Dirección sacada de un número | `n as *mut T` | `unstructured` |
| Leer bits como otro tipo | `transmute` | `unstructured` |
| Assembly | `asm!` | `unstructured` |
| Llamar a C por su ABI | `extern "C"` | `unstructured` |

`unstructured` incluye todo lo de `structured`. Una función marcada en un nivel solo se llama desde un bloque de ese nivel o de uno más alto, y se marca igual que el bloque: `unsafe({ level: "unstructured" })` delante de la función. La marca no se contagia en ningún nivel. Si un bloque `unstructured` no usa nada de ese nivel, el compilador avisa. Los niveles no son una barrera: un error en `structured` puede ser tan grave como uno en `unstructured`. Sirven para que quien lee sepa qué revisar.

Usar un atómico o fijar cómo se acomodan los campos de un struct no pide `unsafe`. Los campos se acomodan como en C con el atributo `#[layout("c")]`, que hace falta para llamar a C por su ABI, como el `#[repr(C)]` de Rust:

```zr
#[layout("c")]
pub struct Punto {
  x: f64
  y: f64
}
```

Un atributo es una línea `#[…]` delante de una declaración, como en Rust. No se escribe con `@`, como en Java, porque `@` son los punteros, y `#[` al principio de una línea no se confunde con el `#` pegado a una palabra de `return#` o `defer#nombre`. El poder del bajo nivel llega como funciones `unsafe`, copiadas de Rust: moverse por las direcciones, sacar una dirección de un número para hablar con el hardware, ver la memoria como bytes, leer y escribir *volatile*, assembly y llamar a C por su ABI, como el `extern "C"` de Rust. Lo que se hace sobre una dirección son métodos de `@T`: `p.add(n)`, `p.sub(n)`, `p.readVolatile()`, `p.writeVolatile(v)` y las copias entre punteros. Lo demás son métodos de `mem`, la fachada de la memoria, como `mem.at<T>(n)`, `mem.bytes(p)`, `mem.uninit<T>()` y `mem.reinterpret`, salvo assembly, que se importa de `zr:asm`, y las librerías de C, que se importan con `c:` ([capítulo 14](#librerías-de-c)). `mem.alloc`, `mem.create` y `dispose` son seguras, porque dan dueños; copiar entre punteros es `structured`, y `mem.at`, ver la memoria como bytes y la memoria sin iniciar son `unstructured`. Con ellas Zerulean puede escribir drivers y su propia biblioteca estándar, y alguien puede escribir su propio `Ref`, su propia `Queue` o su propio `Topic`.

Mientras vivan unas llaves sobre un elemento, `Lock:keys(@xs[0])`, `xs` no puede cambiar de largo, aunque le quede capacidad, porque el elemento podría mudarse. Un `@` suelto, sin llaves, no lo impide: si el arreglo crece y el elemento se muda, la dirección deja de valer.

### Memoria de bajo nivel: `mem`

`mem` es la puerta directa a la memoria del sistema: la API de bajo nivel, para lo que no es seguro. Lo seguro para guardar aparte es `Box:new`. `mem` no es una pieza especial: es una constante escrita en Zerulean, `pub mem! := SystemMem {}`, que se importa de su módulo con `import { mem } from "zr:memory"`.

`mem.alloc<T>(n)` pide un trozo para `n` elementos y sigue las reglas de los arreglos: `n` es la capacidad, y sin nada más el trozo empieza vacío, con largo 0. Para que empiece con valores se le da un relleno o una función por posición:

```zr
import { mem } from "zr:memory"

main() {
  ceros := mem.alloc<i32>(10, { fill: 0 })
  dobles := mem.alloc<usize>(4, { map: (i) => i * 2 })
  vacio := mem.alloc<i32>(8)    // capacidad 8, largo 0
}
```

Con `fill`, el trozo se queda con el relleno y lo clona para cada posición, como el `vec![x; n]` de Rust; por eso el tipo tiene que poder clonarse. Si el trozo crece más allá de su capacidad, puede mudarse a otra memoria, como un `Vec`, y los `@` que apuntaban adentro dejan de valer, aunque la dirección nueva resulte ser la misma. Cuando se suelta, al terminar su scope o con `.dispose()`, cada elemento hasta el largo corre su `[dispose]` una vez, del primero al último, y después se libera la memoria.

`create(valor)` guarda un valor ya hecho y devuelve un dueño. No es lo mismo que un `Box`: el dueño de `create` es la pieza de bajo nivel, con su asignador, y `Box` es el enlace seguro de un struct a otro. El dueño se suelta solo al terminar su scope o con `.dispose()`, y recuerda de qué asignador salió. Si no hay memoria, `alloc` y `create` detienen el programa; `tryAlloc` y `tryCreate` dan `nil`. Un tipo de tamaño cero no pide memoria, `n = 0` da un trozo vacío, y si `n` por el tamaño se desborda, se detiene igual que cuando falta memoria. Soltar una arena mientras quedan dueños que salieron de ella no compila: la tienen prestada.

### Otras memorias: `Memory`

`Memory` es la interfaz de todo aquello a lo que se le puede pedir memoria. Es explícita y pide solo lo mínimo: apartar un pedazo y devolverlo. `create`, `alloc` y sus versiones `try` son extensiones de `Memory`, escritas una sola vez, así que las tiene cualquier memoria. Quien necesita memoria la recibe como parámetro, y quien llama decide de dónde sale:

```zr
import { mem, Memory, ArenaMem } from "zr:memory"

cargar(m: Memory) {
  a := m.create(5)
  xs := m.alloc<i32>(100)
}

main() {
  cargar(mem)               // la memoria del sistema
  arena := ArenaMem:new()
  cargar(arena)             // la misma función, con una arena
}
```

`SystemMem` es la memoria del sistema, y `mem` es su instancia lista para usar. `ArenaMem` pide bloques grandes y va entregando pedazos de ahí; cuando se acaba uno, pide otro, y todos se devuelven juntos al soltar la arena. Sirve cuando muchas cosas nacen y mueren a la vez. Cada dueño que sale de ella corre su `[dispose]` cuando le toca, como siempre; lo que espera hasta el final es la memoria.

Para escribir tu propia memoria basta un struct que nombre `Memory` en su línea, con sus dos métodos:

```zr
pub explicit interface Memory {
  reserve(bytes: usize, align: usize): @u8?
  unsafe release(p: @u8, bytes: usize, align: usize)
}
```

### Assembly: `Asm`

`Asm` se importa de `zr:asm` y tiene tres funciones. `Asm:exec<T>("…")` corre instrucciones del procesador y pide `unsafe` en `unstructured`: las variables entran con `{nombre}`, como en cualquier texto, y el resultado queda en `{out}`, con el tipo `T`; sin tipo, no devuelve nada. `Asm:arch()` dice para qué procesador se compila, y `Asm:has("…")` pregunta si el que lo está corriendo trae una instrucción especial. Los registros que las instrucciones modifican además de sus operandos se indican en las opciones, `{ clobbers: ["x0"] }`.

```zr
import { Asm } from "zr:asm"

sumar(a: u64, b: u64): u64 {
  return unsafe({ level: "unstructured" }) {
    return match Asm:arch() {
      Arm64 => Asm:exec<u64>("add {out}, {a}, {b}")
      X64 => Asm:exec<u64>("lea {out}, [{a} + {b}]")
      else => a + b
    }
  }
}
```

Cada familia de procesadores tiene su propio juego de instrucciones, así que `arch()` se resuelve al compilar: solo queda la rama del procesador para el que se compila, y las demás ni se traducen. Es un enum: `Arm`, `Arm64`, `X86` y `X64`. Lo que sí cambia entre procesadores de una misma familia son los extras, como las instrucciones de cifrado, y eso solo se sabe al correr: para eso está `has`.

## 12. Arreglos

Un arreglo de `T` se escribe `T[]` o `Array<T>`, que son el mismo tipo. Tiene un solo dueño, puede crecer y se puede cambiar. Lo modifican su dueño y quien lo recibe con `&`; un parámetro `T[]` sin marca y un recorte son vistas de lectura.

```zr
main() {
  xs: i32[] = []
  xs.reserve(5)              // aparta espacio; sigue vacío
  xs.push(10, 20, 30)
  xs.pushStart(5)            // [5, 10, 20, 30]
  xs.pushAt(1, 7)            // [5, 7, 10, 20, 30]

  ultimo := xs.pop()         // 30
  primero := xs.popStart()   // 5
  medio := xs.popAt(1)       // 10

  xs[0] = 8                  // [8, 20]
  stdo.line("{xs.len()} {xs.cap()}")
}
```

`xs.swap(i, j)` intercambia dos posiciones sin copiar nada. `push` agrega uno o varios elementos al final, `pushStart` al principio y `pushAt` en la posición que digas. `pop`, `popStart` y `popAt` quitan el elemento de ese mismo sitio y lo devuelven. Si el arreglo está vacío, `pop` se detiene con un error, como un índice que no existe. Para cuando puede estar vacío está `tryPop()`, que da un `Result<T>`: el elemento o el error, sin confundirse con un elemento que valga `nil`. No hace falta un tipo como el `Option` de Rust, porque Zerulean ya tiene `nil` y los opcionales. `popStart` sigue la misma regla, con `tryPopStart()`.

El largo, `len()`, es cuántos elementos hay; se consulta con paréntesis y es un `usize`. La capacidad, `cap()`, es cuántos caben en el espacio ya apartado. Solo se puede leer dentro del largo. Al quitar elementos, o vaciar el arreglo, baja el largo, pero la capacidad queda para lo que agregues luego. `cap()` y `reserve()` son del dueño y de quien tiene el arreglo con `&`; una vista no los tiene. Usar una posición que no existe, en `xs[i]` o en `popAt`, es una limitación: se detiene con un error, que se puede atender con `rescue`. No da `nil`, porque `nil` ya puede ser un valor legítimo del arreglo.

El arreglo trae solo lo imprescindible: el índice, los recortes, el largo, el espacio apartado, poner, quitar e intercambiar. Lo demás son extensiones de `Iterable<T>`, así que sirven en cualquier cosa que se pueda recorrer: `get`, `contains`, `indexOf`, `map`, `filter` y `toSorted`. Vienen con el lenguaje y se usan sin importarlas. Hay tres salvedades. `filter` se queda con el arreglo si sus elementos no se copian solos; para conservarlo se escribe `(clone xs).filter(f)`. Un arreglo de tamaño fijo no tiene `filter`. Y un tipo puede traer su propia versión: en un texto, `contains` e `indexOf` buscan otro texto y no hay `get` (se usa `s.bytes().get(i)`), y en un mapa, `get` y `contains` van por la clave.

`xs.get(i)` presta el elemento o da un error, para cuando la posición puede no existir: `x, e := xs.get(3)`. Para quedarte con él escribes `x, e := clone xs.get(3)`. Si el elemento es una tupla, se separa después de revisar el error. `indexOf(x)` da la posición del primero que sea igual, o `nil`.

`xs.sort()` ordena el mismo arreglo, y `xs.toSorted()` deja `xs` como está y da uno nuevo, como en JavaScript. Los dos aceptan tu propio orden: `personas.sort((a, b) => a.edad < b.edad)`. Sin él, el elemento tiene que tener un orden.

Lo que no pertenece a un arreglo en particular se llama desde `Array`: `Array:fill(xs, 0)` llena todas las posiciones y `Array:join(partes, [0])` une varios arreglos con un separador.

```zr
main() {
  xs := [1, 2, 3]
  ys := xs.map((x) => x + 1)
}
```

`for x in xs` presta el arreglo mientras dura, así que cambiarlo adentro no compila, como en Rust. Para cambiar los elementos, o para un recorrido que hace crecer el arreglo, se recorre por posición:

```zr
main() {
  xs := [1, 2, 3]
  // for x in xs { xs.push(x) }   no compila: xs está prestado al for
  i: usize = 0
  for i < xs.len() {
    xs[i] += 1
    if xs[i] < 3 { xs.push(10) }
    i += 1
  }
}
```

### Arreglos de tamaño fijo

`T[N]` lleva el largo en el tipo y sigue a Rust en todo, salvo en que no se copia solo. Vive en línea, sin memoria aparte. Tiene lo que no cambia el largo: leer y escribir por posición, `len()`, `for`, `map`, que da un `U[N]`, `swap`, ordenar y buscar. No tiene `push`, `pop`, insertar ni quitar.

```zr
sumar<N>(xs: i32[N]): i32 {
  total := 0
  for x in xs { total += x }
  return total
}

main() {
  xs: i32[4] = [1, 2, 3, 4]
  xs[0] = 10
  // xs.push(5)          no compila: el largo es fijo
  lista := xs.toArray()   // un i32[] aparte
  lista.push(5)
  ys, err := lista as i32[4]   // error: lista tiene 5
  stdo.line("{sumar(xs)}")     // 19
}
```

Una función puede recibir el largo como parámetro de tipo, `<N>`, igual que recibe un tipo. Para pasar a un `T[]` se copia a propósito con `xs.toArray()`, como el `to_vec()` de Rust, y para volver se usa `as`, que da error si el largo no coincide. Donde se pide `xs: i32[]` sin marca, un `i32[N]` se presta como vista de lectura, sin copiar. Para mover memoria también se sigue a Rust: `xs.copyFrom(ys)` copia otro arreglo del mismo largo y `xs.swap(i, j)` intercambia dos posiciones. Con punteros, dentro de `unsafe`, `p.copyTo(q, n)` copia aunque las dos zonas se encimen, y `p.copyToNonOverlapping(q, n)` es la copia rápida cuando no se enciman. Las dos copian los bytes, sin clonar ni soltar lo que había en el destino, así que solo valen para tipos sin nada que soltar.

### Mapas y conjuntos

Un `HashMap<K, V>` guarda valores por clave, y un `HashSet<T>` guarda elementos sin repetir. Los dos se importan.

```zr
import { HashMap, HashSet } from "zr:collections"

main() {
  edades := HashMap<text, i32>:new()
  edades.set("Ana", 31)                 // pone o reemplaza
  edades.set("Luis", 28)

  edad, e := edades.get("Ana")          // el valor, o el error de que no está
  if e == nil { stdo.line(edad) }

  for (nombre, n) in edades { stdo.line("{nombre}: {n}") }

  err := edades.trySet("Ana", 40)       // error: la clave ya está
  n, falla := edades.remove("Eva")      // error: la clave no está

  vistos := HashSet<i32>:new()
  vistos.add(3)
  stdo.line(vistos.contains(3))         // true
}
```

`set` no devuelve el valor anterior, porque un `nil` podría querer decir que no había nada o que había un `nil`. Por lo mismo, `get` da el valor y un error, como en los arreglos: así un `nil` guardado no se confunde con una clave que falta. No hay `edades["Ana"]`: los corchetes son para una posición, y aquí hay lógica por debajo.

`getOrSet` presta el valor para cambiarlo y, si la clave no estaba, primero lo crea. Sirve para agrupar, `grupos.getOrSet("rojo", []).push(auto)`, y para contar, `veces.getOrSet(palabra, 0) += 1`. Eso último vale con cualquier método que preste con `&`, y suma en el lugar, no en una copia. Con `=` no: para reemplazar un valor está `set`.

El mapa también tiene `contains(k)`, que busca la clave, `keys()`, `values()`, `len()` y `clear()`; el conjunto, `remove`, `len()` y `clear()`. `trySet`, `getOrSet` y `tryAdd` son atajos de lo anterior. Como los dos se pueden recorrer, valen `map`, `filter` y las demás extensiones. Se recorren en el orden en que agregaste cada cosa, y dos son iguales si tienen lo mismo, en cualquier orden.

Una clave tiene que ser `Hashable`: enteros, `bool`, `rune`, texto, enums, y tuplas, opcionales, arreglos y structs hechos solo de eso. Los decimales no sirven, por el `NaN`, y una tupla puede tener hasta doce partes. Un tipo que define su propio `[==]` tampoco, por ahora, porque el mapa busca con un hash que podría no coincidir con esa igualdad.

## 13. Texto

El texto de Zerulean se construye sobre un arreglo, y de ahí salen casi todas sus reglas: quién puede leerlo, modificarlo o hacerlo crecer, y métodos como `len()`, `push()` y `pop()`. Añade una condición: lo que quede tiene que seguir siendo texto válido.

El tipo normal es `text`, que es otro nombre de `utf8` y guarda bytes. También están `utf16`, que guarda unidades de 16 bits, y `utf32`, donde cada unidad es una runa. Una runa es un carácter Unicode, como `ñ`; su tipo es `rune`, ocupa cuatro bytes y se escribe entre comillas simples. Dentro de un `text` puede ocupar menos: la `ñ` ocupa dos bytes. Y un símbolo que ves como uno solo puede estar hecho de varias runas, como el emoji de una familia.

```zr
main() {
  s := "año"
  stdo.line("{s.len()}")        // 4: la ñ ocupa dos bytes
  b := s[0]                     // el byte de la a
  for r in s.runes() { usar(r) } // a, ñ, o

  s.push("s")                   // "años"
  ultima := s.pop()             // sale la s

  datos := s.toBytes()           // una copia en bytes
  datos.pop()                   // s no cambia
}
```

El largo, los índices, los recortes y el `for` directo cuentan las unidades del arreglo: bytes en `text`, unidades de 16 bits en `utf16` (donde un emoji puede ocupar dos), runas en `utf32`. Para mirar el mismo texto de otra forma, sin copiarlo, `s.bytes()` da sus bytes y `s.runes()` sus runas; `s.runes()[5]` funciona, pero cuenta desde el principio, así que cuesta más. Para modificar las unidades con libertad, `s.toBytes()` y `s.toRunes()` dan una copia.

`pop()` es la excepción a contar por bytes: saca la última runa completa, porque quitarle medio carácter dejaría texto inválido. Por la misma razón, un recorte que corta una letra por la mitad, como `"ñ"[0..1]`, se detiene, y `s[i] = b` no existe en un texto.

Un literal se puede prestar durante todo el programa. Si lo guardas en un campo, el campo tiene su propio texto, sin escribir `clone`.

### Unir, comparar y convertir

`a + b` une dos textos en uno nuevo, y `a.push(b)` agrega `b` al final de `a`. Si tienen codificaciones distintas, manda la de la izquierda y el compilador avisa de que convierte la derecha. `==` compara el contenido aunque la codificación no sea la misma.

Pasar texto de una codificación a otra nunca falla, porque las tres pueden representar los mismos caracteres; esas funciones están en `Text`, con mayúscula: `Text:toUtf8`, `Text:toUtf16` y `Text:toUtf32`. Para lo que sí puede fallar se usa `as`: `n, e := "42" as i32` convierte a número, y `s, e := datos as text` convierte unos bytes en texto si son UTF-8 válido, y si no, da el error. Para que un literal nazca en otra codificación basta con anotarla: `saludo: utf16 = "hola"`.

Una runa también se convierte con `as`: `n, e := 'ñ' as u32` da su número, `r, e := 241 as rune` vuelve a la letra, y `s, e := runas as text` arma un texto con un `rune[]`.

Para buscar están `s.contains("sol")` y `s.indexOf("sol")`, que da la posición contada como `len()`, o `nil`. `Text:join(partes, ", ")` une un `text[]`, lo contrario de `split`.

La biblioteca añade `trim`, `split`, `replace`, `toUpper`, `toLower`, `startsWith` y `endsWith`. Los cinco primeros son extensiones de `UTF`, la interfaz común de las tres codificaciones, para que sirvan con todas.

### Texto que puede venir roto

Un `text` y un `utf16` siempre son válidos, y nadie tiene que comprobarlo. Lo que llega de afuera, de C, de un archivo viejo o de C#, puede no serlo: una `ñ` sin su segundo byte, o medio emoji en un texto de 16 bits. Eso vive en su propio tipo, `byte[]` o `u16[]`, que no promete nada y deja hacer todo, también cortar un carácter por la mitad. Desde ahí hay tres caminos:

```zr
s, err := datos as text         // estricto: si está roto, s es nil y err dice dónde
r, aviso := Text:repair(datos)  // r siempre es texto; lo roto se cambia por �, y aviso dice si hubo que tocar algo
datos                           // tal cual, para devolverlo intacto
```

Ninguno cambia `datos`. Para los de 16 bits es igual: `crudo as utf16` y `Text:repair(crudo)`. Y para trabajar con algo roto sin repararlo primero, `byte[]` y `u16[]` tienen las mismas operaciones que un texto para buscar, partir y recortar: `split`, `trim`, `replace`, `startsWith` y `endsWith`. Las que necesitan saber qué letra es, como `toUpper`, son solo del texto.

### Escribir literales

Entre comillas dobles, lo que va entre llaves se calcula y se inserta: `"Hola, {nombre()}"`. No hace falta ningún prefijo. Un número sale en su forma más corta, como en Rust: `1.0` sale `1` y `0.5` sale `0.5`. Para una llave de verdad se usan `\{` y `\}`. Los demás escapes son los de siempre: `\n`, `\t`, `\\`, `\"`, `\r` y `\0`. Una letra también se puede escribir por su número, siempre con seis cifras y sin llaves, rellenando con ceros: `\u0000F1` es `ñ` y `\u01F600` es 😀. Seis cifras alcanzan para todo Unicode.

Un texto de varias líneas va entre comillas invertidas e interpola igual:

```zr
main() {
  tabla := "usuarios"
  consulta := `
  SELECT *
    FROM {tabla}
  `
  // "SELECT *\n  FROM usuarios"
}
```

La sangría se cuenta desde la columna donde empieza la línea que abre el texto, aquí la de `consulta`. Los espacios hasta esa columna se quitan y los que sobran se quedan, así que el texto puede ir alineado con tu código. Una línea que empiece antes de esa columna no es un error: queda pegada a la izquierda y el compilador avisa, así que un HTML mal sangrado sale todo contra el margen. El salto después de la primera comilla y el de antes de la última no cuentan.

## 14. Módulos y proyecto

Cada archivo es un módulo. Lo que otro archivo deja ver se trae con `import`, como en JavaScript, y puedes cambiarle el nombre con `as` si choca con otro:

```zr
// numeros.zr
pub sumar(a: i32, b: i32): i32 => a + b
```

```zr
// main.zr
import { sumar as sumarEnteros } from "./numeros"

main() {
  stdo.line("{sumarEnteros(2, 3)}")
}
```

La ruta se cuenta desde el archivo que importa: todo lo que no es una librería se importa con rutas relativas.

No hay `export`. Lo que decide desde dónde se puede usar algo es su marca de visibilidad, que va delante del nombre. Hay cuatro:

| Marca | Se ve desde |
|---|---|
| `prv` | el mismo tipo |
| `loc` | el mismo archivo |
| `itn` | el mismo paquete, como `internal` en C# |
| `pub` | cualquier lado, también otras librerías |

Sin marca es `loc`. Los métodos y los campos de un struct usan las mismas marcas: un campo `prv` solo lo ven los métodos de su struct, uno `loc` todo su archivo, y así hacia arriba.

Algunos nombres están en todos los archivos sin importarlos. Es el preludio, y reúne lo que necesita la sintaxis y la entrada y salida básicas: los tipos básicos, `error`, `Error` y `Result`, `Async` y `Thread`, `Yield`, `Array`, `Iterator`, `Iterable`, `Box`, `Text` y `UTF`, las condiciones de los genéricos (`Ordered`, `Equatable`, `Hashable`, `Textable` e `Integer`), y `stdi`, `stdo`, `stde` y `stdp`. `stdi.line()` lee una línea y devuelve `text?`: una línea vacía da `""`, el final de la entrada da `nil` y un fallo de lectura se atiende con `rescue`, como el `ReadLine()` de C#. Lo demás se importa de su módulo, para que siempre se vea de dónde viene cada nombre.

| Módulo | Qué trae |
|---|---|
| `zr:sync` | `Ref`, `IRef`, `VRef`, `RefLock`, `Lock`, `LockKey`, `LockToken`, `ActiveLock`, `LockOptions`, `Lockeable`, `MustLock`, `Atomic`, `CancelToken` |
| `zr:collections` | `HashMap`, `HashSet` |
| `zr:time` | `Time`, `Instant`, `DateTime`, `DateWalker`, `Weekday` |
| `zr:time/inaccurate` | las extensiones que usan meses y años promedio |
| `zr:math` | `Math`, `sqrt`, `pow`, `abs`, `min`, `max`, `round`, `sin`… y `PI`, `TAU`, `E` |
| `zr:memory` | `mem`, `Memory`, `SystemMem`, `ArenaMem` |
| `zr:asm` | `Asm` |
| `zr:c` | `Extern` |

Una palabra del lenguaje no se importa: `ref`, `iref`, `vref` y `lock` funcionan siempre. Su tipo sí, cuando lo escribes, como en `total: Ref<i32>`. Los ejemplos de este documento se saltan esos `import` para ir al grano.

La configuración del proyecto está en un archivo `zerulean.comp`, en formato YAML. Ahí se declaran los paquetes de los que dependes y las opciones del compilador.

### Librerías de Rust

Las librerías de Rust (crates) se usan como cualquier módulo, con el prefijo `rust:` para que no se confundan con uno de Zerulean:

```zr
import { Router, serve } from "rust:axum"
import { get } from "rust:axum/routing"
```

Se declaran en `zerulean.comp`, en la sección `rust:`, con su versión y sus *features*, como en Cargo. Un adaptador lee la descripción publicada del crate y el compilador escribe llamadas de Rust normales, sin ABI de por medio: quien escribe Zerulean no ve el puente. Un `Option<T>` llega como `T?`, y un `Result` de Rust como `Result<T>` de Zerulean, con el error convertido en un `Error`. Un `String` llega como `text`, y un `&str` como una vista al entrar y como una copia en `text` al salir. Las macros llegan después.

### Librerías de C

Las librerías de C se importan igual, con el prefijo `c:`. No hay que escribir las firmas: el compilador las lee de la cabecera de la librería, como el `@cImport` de Zig o el cgo de Go.

```zr
import { sqlite3_libversion_number } from "c:sqlite3"

main() {
  unsafe({ level: "unstructured" }) {
    stdo.line(sqlite3_libversion_number())
  }
}
```

Llamar a C pide `unsafe` en el nivel `unstructured`, porque el compilador no ve lo que hace por dentro. Lo normal es envolverla una vez en una función segura y usar esa. Las macros de C no se importan, y el compilador lo dice.

Cuando no hay cabecera, las firmas se escriben en una interfaz, y `Extern:new`, de `zr:c`, da un valor con esas funciones:

```zr
interface Sqlite3 {
  sqlite3_libversion_number(): i32
}

sqlite3! := Extern:new<Sqlite3>("sqlite3")
```

## 15. Métodos, interfaces y extensiones

### Métodos

Los métodos se declaran fuera del struct, con el nombre del tipo delante:

```zr
struct Contador { n: i32 }

Contador:new(inicio: i32): Contador => Contador { n: inicio }

Contador.leer(): i32 => this.n

&Contador.avanzar() { this.n += 1 }

*Contador.cerrar(): i32 => this.n

main() {
  c := Contador:new(10)
  c.avanzar()
  stdo.line("{c.leer()}")   // 11
  ultimo := c.cerrar()      // c ya no está
}
```

Con punto, el método se llama sobre un valor, que dentro es `this`. La marca de delante dice qué hace con él: `leer` solo lo lee, `avanzar` lo modifica y `cerrar` se lo queda. Con dos puntos, el método es del tipo y no de un valor, de modo que no tiene `this`. Para el que construye valores, la convención es llamarlo `new`.

Las consultas, como el largo, son métodos con paréntesis: `xs.len()`. No hay propiedades que ejecuten código al leerlas, para que las consultas se escriban todas igual.

### Interfaces

Una interfaz dice qué métodos tiene que ofrecer un tipo. Puede cumplirse de dos maneras, y la elige quien la diseña:

```zr
interface Nombrado {
  nombre(): text
}

explicit interface Cerrable {
  &cerrar()
}

struct Archivo: Cerrable {
  ruta: text
  abierto: bool
}

Archivo.nombre(): text => "archivo {this.ruta}"

&Archivo.cerrar() { this.abierto = false }
```

`Nombrado` es implícita: `Archivo` la cumple porque tiene el método, sin decirlo. `Cerrable` es `explicit`, así que además hay que nombrarla en la línea del struct.

Los métodos de la interfaz llevan su marca de memoria, y el tipo tiene que poner la misma aunque por dentro no cambie nada. Para cumplir una interfaz implícita, además, cada método debe ser al menos tan visible como ella, porque quien puede usar la interfaz tiene que poder contar con lo que promete: una `pub` exige métodos `pub`, una `itn` acepta `itn` o `pub`, y una `loc`, también `loc`. Un método `prv` no cuenta nunca. No existe `Self`: una interfaz no puede decir "devuelve el mismo tipo que me cumple". Si un método de la interfaz devuelve algo, lo escribe con un tipo concreto o con la propia interfaz.

Una función o un struct también puede recibir un tipo como parámetro, entre `<` y `>`, como en TypeScript. Ese tipo se puede limitar con una interfaz: `T: Ordered` quiere decir que solo valen tipos que cumplan `Ordered`.

```zr
struct Caja<T> { valor: T }

mayor<T: Ordered>(a: T, b: T): T => a > b ? a : b

interface Fuente<T> {
  &siguiente(): T?
}
```

Una interfaz también puede recibir un tipo, como `Fuente<T>`, igual que los traits de Rust. El preludio trae varias que se usan para limitar tipos. `Ordered` es un orden total, como el `Ord` de Rust: lo cumplen los enteros, `rune` y `text`, y `f64` no, porque `NaN` no se puede ordenar. `Equatable` es lo que se compara con `==`. `Textable` es lo que se puede poner dentro de un texto con `{ }`, como el `Display` de Rust. `UTF` es la interfaz común de las tres codificaciones de texto; lo que pide son sus métodos propios, no las extensiones como `trim` o `split`.

### Extensiones

Un método declarado en un archivo distinto del de su tipo es una extensión. Se escribe igual, y sirve para añadirle métodos a tipos que no son tuyos, a interfaces, también a las del preludio, a primitivos y a arreglos. También puede ser un método del tipo, con `:`, que se trae con su nombre completo: `extend { Color:gris } from "./colores.ext"`. C# 14 y Swift también lo permiten.

Una extensión también puede exigirle algo al genérico del tipo, y entonces solo existe cuando se cumple. Se escribe como la condición de una función, `T: Ordered`, delante del método: `Atomic<T: Integer>.add(n: T): T` solo existe si `T` es un entero, y `Atomic<bool>.add(…)` no compila. `Integer` es un `type` con los enteros de hasta 64 bits, `type Integer = i8 | i16 | i32 | i64 | isize | u8 | u16 | u32 | u64 | usize`, y cuando la condición es un `type` así, quiere decir «`T` es uno de esos», como las listas de tipos de los genéricos de Go. Es la extensión `where` de Swift y el `impl` con condición de Rust.

```zr
Nombrado.saludar(): text => "Hola, {this.nombre()}"

i32.esCero(): bool => this == 0

&i32[].agregarCero() { this.push(0) }

<T>T[].vacio(): bool => this.len() == 0
```

La de `Nombrado` funciona con cualquier tipo que la cumpla. `agregarCero` es solo para arreglos de `i32`; en cambio, `<T>T[]` vale para arreglos de cualquier cosa. Las marcas significan lo de siempre: con `&`, la extensión cambia el valor original, aunque sea un primitivo, y con `*` se lo queda, como un método.

Una extensión de `Iterable<T>` sirve para todo lo que cumple `Iterable`: arreglos, textos, mapas, conjuntos y tus colecciones. Un `Yield` o `s.runes()` se recorren con `for` y tienen `map`, pero no son `Iterable`:

```zr
Iterable<T: Equatable>.veces(x: T): i32 {
  n := 0
  for y in this { if x == y { n += 1 } }
  return n
}
```

Las extensiones se traen con `extend`, para que se note que las estás incorporando. A partir de ahí se llaman como un método más:

```zr
extend { saludar, vacio as estaVacio } from "./utiles.ext"

main() {
  xs: i32[] = []
  if xs.estaVacio() { stdo.line("no hay nada") }
}
```

Si el tipo tiene un método con el mismo nombre que una extensión, gana el del tipo. Así una colección tuya puede traer su propio `contains`, más rápido, y se usa también en una función que solo pide un `Iterable`, siempre que la firma sea la misma. El editor te dice a quién tapa. Si dos extensiones tienen el mismo nombre para el mismo tipo, el compilador lo señala y lo resuelves con `as`. Puedes juntarlas en archivos `.ext.zr`, pero es solo una forma de organizarse, como en C#: un archivo puede tener a la vez definiciones y extensiones, y así puedes hacer una extensión solo para el archivo donde la usas.

Una extensión nunca hace que un tipo cumpla una interfaz. Solo cuentan los métodos de su definición: una extensión te facilita escribir llamadas, pero no es algo que el tipo haya prometido.

## 16. Protocolos, operadores y recorridos

Hay métodos que el lenguaje llama por su cuenta. Se reconocen porque su nombre va entre corchetes:

| Método | Cuándo se usa |
|---|---|
| `[text]` | al insertar el valor en un texto |
| `[clone]` | al clonarlo con `clone` |
| `[call]` | al llamar al valor con paréntesis, como si fuera una función |
| `[iterator]` | al recorrerlo con `for` |
| `[dispose]` | cuando el valor se queda definitivamente sin nadie que lo tenga (sin dueño y sin ninguna referencia), o cuando lo llamas tú |
| `[lock]` | cuando se le pasa a `lock`; se ve en [Concurrencia](#tus-propios-candados) |

`[dispose]` corre de dos formas, como en Rust con `Drop` y `drop(x)`. Si no haces nada, corre sola cuando ya nadie tiene el valor. Si quieres elegir el momento, lo llamas tú:

```zr
conexion := abrir()
defer conexion.dispose()   // se cierra al salir de este bloque, ni antes ni después
```

Al llamarlo, `dispose` se queda con el valor, como un método `*`. La llamada puede esperar, por ejemplo a que la red confirme el cierre; la limpieza automática no, porque correría escondida en cualquier `}`. Si cerrar algo tarda, ciérralo tú: cuando el `[dispose]` de un tipo espera, el compilador pide que cada valor de ese tipo se cierre a mano en todos los caminos, y no compila si alguno se quedaría para la limpieza automática. Cuando hay varias limpiezas automáticas, siguen la misma regla que los `defer`: la última en llegar es la primera en limpiarse. Cuenta el orden en que se declararon las variables, como en Rust: si le das otro valor a una, el nuevo ocupa su lugar y el anterior se limpia en ese momento, siempre que nadie más lo tenga.

Los operadores también se definen así:

```zr
struct Monto { centavos: i64 }

Monto.[==](otro: Monto): bool => this.centavos == otro.centavos
Monto.[<](otro: Monto): bool => this.centavos < otro.centavos
Monto.[+](otro: Monto): Monto => Monto { centavos: this.centavos + otro.centavos }
Monto.[text](): text => "{this.centavos} centavos"

main() {
  a := Monto { centavos: 100 }
  b := Monto { centavos: 50 }
  a += b
  if a >= b { stdo.line("{a}") }   // 150 centavos
}
```

`clone` significa «dame otro», y cada tipo decide qué es otro. Un struct da otros datos, campo por campo, si todos sus campos se pueden clonar; un `ref` da otra manija a la misma caja, como el `Arc` de Rust. Con `[clone]` un tipo propio da su respuesta, y también vale cuando está dentro de otro que se clona:

```zr
struct Sesion { id: i32, visitas: i32 }

Sesion.[clone](): Sesion => Sesion { id: this.id, visitas: 0 }
```

Si un tipo no define `[text]`, el compilador genera cómo se imprime, igual que genera `clone`: sale como se escribe en Zerulean, por ejemplo `[1, 2]` o `Caja { n: 1, nombre: "uno" }`, como el `Debug` de Rust. Lo que no tiene un texto propio, como una función, una tarea o una manija, no se imprime, y un tipo que guarda una de esas cosas pide su `[text]`.

Para escribir por un índice propio, `x[i] = v`, el tipo define también un `[[]]` que presta una parte suya con `&`, como `IndexMut` en Rust:

```zr
struct Tabla { filas: i32[] }

Tabla.[[]](i: i32): i32 => filas[i]
&Tabla.[[]](i: i32): &i32 => filas[i]
```

Si un tipo no define `[==]`, `==` compara lo que el valor tiene a la vista, directo y sin magia escondida, si todo lo que lleva se puede comparar: una función o una tarea no, y una tupla, hasta doce partes. `===` compara la dirección de los dos valores. Con `[==]` viene también `!=`; con `[<]`, también `>`, `<=` y `>=`; y con `[+]`, también `+=`. Las demás asignaciones compuestas funcionan igual. Un tipo puede definir la aritmética (`+`, `-`, `*`, `/`, `%`), los operadores de un solo valor `-`, `!` y `~`, la igualdad, el orden, y el acceso por uno o más índices (`matriz[2, 3]`). También las operaciones de bits (`&`, `|`, `^`, `<<`, `>>`). No se pueden redefinir `&&`, `||`, `=`, el punto ni `? :`.

Para los recorridos, `for` pide el iterador por ti; tú escribes el valor que quieres recorrer y ya. El iterador es el objeto que lleva la cuenta de por dónde va, y su método `next` lleva `&`, porque avanzar lo cambia, como el `Iterator::next(&mut self)` de Rust. `next` entrega cada elemento como la pareja `(T, bool)`, el valor y si ya terminó, como el `{ value, done }` de JavaScript: `x, fin := it.next()`. El final lo marca el `bool`, no un `nil`.

Si lo que quieres es producir una secuencia, la función devuelve `Yield<T>` y entrega cada elemento con `yield`:

```zr
pares(hasta: i32): Yield<i32> {
  for n in 0..hasta {
    if n % 2 == 0 { yield n }
  }
}

main() {
  for p in pares(10) { stdo.line("{p}") }       // 0, 2, 4, 6, 8

  nums := Yield<i32>:new(() => { yield 1 })
}
```

Llamar a `pares` no ejecuta nada todavía. El cuerpo empieza cuando el `for` pide el primer elemento, se detiene en cada `yield` y sigue cuando se le pide otro. Para hacerlo sin una función con nombre, se pasa una función flecha a `Yield<T>:new`.

## 17. Concurrencia

### Lanzar una tarea

Una tarea es un bloque que se ejecuta por su cuenta. Hay tres formas de lanzarla, y la palabra dice dónde corre:

| | Comparte el hilo con otras tareas | Puede cambiar de hilo |
|---|---|---|
| `async` | sí | sí |
| `fiber` | sí | no |
| `thread` | no | no |

`async` lanza una tarea ligera, que comparte los hilos disponibles con las demás y, después de esperar, puede seguir en otro, como en Go. `fiber` también es ligera, pero se queda en el hilo que la lanzó y se turna ahí con las demás cuando esperan, como las tareas de JavaScript. `thread` le dedica un hilo del sistema operativo entero.

```zr
main() {
  t := async calcular(10)        // una función
  u := thread for x in lista() { // un bloque
    procesar(x)
  }

  n, err := t.wait()
  if err == nil { stdo.line("{n}") }
}
```

Lo que recibes es un `Async<T>`, donde `T` es lo que devuelve el bloque, con cualquiera de las tres. La tarea queda lanzada en ese momento, aunque descartes el `Async`; `wait()` solo espera el trabajo que ya está en marcha. Después de la palabra va una llamada, un bloque o un `if`, `for` o `match`. Si es una llamada, no hacen falta llaves: la función ya es un bloque. Un `return` adentro termina la tarea y fija su resultado; quien la lanzó sigue por su lado. Y al revés: una función no espera a las tareas que lanzó, así que puede terminar y dejarlas corriendo. Al terminar `main` se cierra el programa y se corta lo que siga corriendo, como en Go, C# y Rust; si una tarea te importa, la esperas tú, por ejemplo con `defer { _ := t.wait() }`. Lo que se corta no corre sus limpiezas, igual que en esos lenguajes: si una tarea abrió un archivo, se cierra porque termina el programa, no por su `dispose`. Una tarea no tiene `dispose` propio: soltarla no la detiene, y detenerla a propósito es [cancelar](#cancelar-una-tarea). Un servidor se mantiene vivo porque su última llamada, la que escucha peticiones, no regresa.

Para esperar no hay que marcar la función, al contrario que el `async` de TypeScript o C#, que acaba subiendo por toda la cadena de llamadas. Quien la llama decide si quiere lanzarla como tarea. Si una biblioteca quiere dejar claro que lo que devuelve hay que esperarlo, lo pone en su tipo: `pub buscar(id: i64): Async<Usuario> { return async cargar(id) }`.

Con `defer` hay dos órdenes y los dos valen. `defer async cerrar()` lanza la tarea cuando se cierra el scope, y `async defer cerrar()` lanza la tarea ya y ejecuta `cerrar()` cuando ella termina.

### Los datos de una tarea

No se sabe cuánto va a durar una tarea, así que no se le puede prestar nada. Los datos que usa pasan a ser suyos, y afuera usarlos después no compila; lo que se copia solo, como un número, se copia, como siempre. `async procesar(datos)` también cuenta: es un bloque aunque no se vean las llaves. Para lo demás, si lo necesitas afuera, decides antes de lanzarla si lo copias o lo compartes:

```zr
main() {
  datos := [1, 2, 3]
  copia := clone datos
  async procesar(copia)      // la tarea se queda con copia
  leer(datos)

  estado := ref Estado { visitas: 0 }
  otro := ref estado
  async mostrar(otro)        // la tarea se queda con otro, que llega a la misma caja
  mostrar(estado)
}
```

Lo que entra a una tarea se mueve: la tarea se lo queda y quien lo tenía lo pierde. Cruza cualquier valor, también lo que guarda un `@`, sin declarar nada. Para que varias tareas usen lo mismo están `ref`, `iref` y los atómicos. Si un tipo hecho con `unsafe` no aguanta que dos tareas toquen lo que guarda, es responsabilidad de quien escribió ese `unsafe`. Lo único que se marca es lo que solo sirve en un hilo: con `#[sglthrd]`, de *single thread*, el compilador no lo deja salir del suyo. Puede entrar a una `fiber`, que no cambia de hilo, y no a un `async` ni a un `thread`. Si alguien no lo marca, es su responsabilidad.

```zr
#[sglthrd]
pub struct MiRc<T> {
  caja: @Caja<T>
}
```

Una `fiber` se puede lanzar desde cualquier tarea, también desde un `async`: se queda en el hilo donde nació, aunque quien la lanzó siga después en otro. Por eso un `async` no puede quedarse con algo `#[sglthrd]` mientras espera, y si lo intenta no compila: ese trabajo va en una `fiber`.

### Esperar y atender fallos

`t.wait()` espera a la tarea y entrega un `Result<T>`: lo que devolvió, o el error si falló. Su firma es `Async<T>.wait({ opciones }): Result<T>`. El resultado se entrega una sola vez: después de entregado, esperar de nuevo no compila, como con el `join` de Rust, salvo que sea un número, un `bool` o una `rune`. Una espera cuyo plazo vence no lo entrega. Una tarea no se puede clonar: puede haber varias referencias a la misma ejecución, pero la ejecución no se copia.

Para no esperar para siempre, `wait` acepta un `timeout`, que es un `Time`. Si vence, el valor es `nil`, el error dice que se acabó el tiempo y la tarea sigue corriendo; para pedirle que pare está el [token de cancelación](#cancelar-una-tarea). Como el resultado no se entregó, se puede volver a esperar:

```zr
main() {
  t := async calcular(10)
  n, err := t.wait({ timeout: Time:asSeconds(5) })
}
```

Si `err` es porque la tarea falló, el resultado ya se entregó: es el error. Un plazo de cero no espera: si la tarea ya terminó, entrega el resultado, y si no, vence enseguida. Un plazo negativo vale lo mismo que uno de cero. El resultado queda guardado en la tarea hasta que alguien lo consume o se descarta su `Async`.

Para que varias partes esperen el mismo resultado, como con una `Promise` de JavaScript, la tarea se vuelve compartida con `iref`. `iref t` se lleva la tarea y da un `IRef<Async<T>>`: una caja congelada sobre la tarea, que nadie puede tomar para escribir. Cada `clone` da otra manija. Se espera sin `lock`, a través de su vista, con `s.v.wait()`: esperar así no consume la tarea, y cada `wait()` da un `iref` del mismo resultado, a todos los que esperen, sin copias y sin candado; quien lo quiera cambiar se hace su copia del valor, `clone b.v`. Si la tarea falla, a todos les llega el mismo `Error`. Si la tarea no devuelve nada, cada espera da solo el error. `ref t` no compila. Es el `Shared` de Rust, que reparte un `Arc` del resultado.

```zr
main() {
  t := async cargarConfig()
  s := iref t
  s2 := clone s
  a, err := s.v.wait()
  b, err2 := s2.v.wait()     // el mismo resultado que a
  if err2 == nil { stdo.line(b.v.nombre) }
}
```

Que la tarea falle no es lo mismo que el error que devuelve su función, y Zerulean no los mezcla. Si la función devuelve un valor y un error, los dos son parte del resultado:

```zr
main() {
  t := async leerEdad("42")
  (edad, e), err := t.wait()     // err: la tarea falló; e: lo que devolvió leerEdad
  if err == nil && e == nil { stdo.line("{edad}") }
}
```

Para atender el fallo dentro de la propia tarea, se le pone un `rescue` a su bloque. Así un servidor puede lanzar cada petición como tarea y seguir atendiendo aunque una falle:

```zr
servir(pedido: *Pedido) {
  async {
    atender(pedido)
  } rescue(e) {
    registrarFallo(e)
  }
}
```

Si lanzas una tarea sin `rescue` y nadie la espera, la guardes o no, el compilador, cuando lo puede ver, avisa que es una tarea huérfana sin manejo de error. Es solo un aviso. Si esa tarea falla, el programa no se cae y sigue; el error sale una vez en la consola.

Para esperar varias tareas a la vez hay cuatro métodos, iguales a los de las promesas de JavaScript: `Async:all` reúne todos los resultados y falla en cuanto falla una; `Async:allSettled` espera a todas y recoge cómo terminó cada una; `Async:any` da el primer éxito y falla si fallan todas; y `Async:race` da lo primero que termine, sea éxito o fallo. Reciben tareas ya lanzadas:

```zr
main() {
  a := async cargar(1)
  b := async cargar(2)
  grupo := Async:all([a, b])
  valores, err := grupo.wait()
}
```

### Cancelar una tarea

Alguien pide un reporte que tarda diez segundos y a los dos cierra la página. Seguir trabajando no sirve de nada. Para avisar está el `CancelToken`, que se pasa a mano a quien deba enterarse, como el `CancellationToken` de C# o el `context` de Go:

```zr
import { CancelToken } from "zr:sync"

reporte(c: CancelToken): text {
  defer stdo.line("listo")

  t := async buscarVentas()
  ventas, err := t.wait({ cancel: c })
  if err != nil { return "" }     // ya nadie espera el reporte

  return ventas
}

main() {
  c := CancelToken:new()
  otro := clone c
  t := async reporte(otro)
  c.cancel()
  _ := t.wait()
}
```

Cancelar es avisar, no matar. El trabajo se corta solo donde aparece el token: aquí la espera termina en ese momento con un error, `reporte` sale y su `defer` corre. `buscarVentas` no lo recibió, así que sigue trabajando mientras el programa siga abierto; si también debe parar, se le pasa. Un cálculo largo que nunca espera pregunta él mismo con `c.cancelled()`.

`cancel` también va en `Async:until`, y se puede juntar con `timeout`. Si la tarea ya había terminado, `wait` entrega su resultado aunque el token esté cancelado.

El token es compartido: cada `clone` es otra manija al mismo, y soltar una no cancela nada. Para avisar al salir de un scope se escribe `defer c.cancel()`, como en Go. Y `c.child()` da un hijo: cancelar al padre cancela al hijo, y no al revés. Cancelar dos veces no hace nada, y el hijo de un token cancelado nace cancelado.

### Proteger lo compartido

Lo que hay dentro de una caja de `ref` solo se toca con su candado tomado, o el programa no compila. Se toma con `lock` sobre una portilla, `read` para leer o `write` para escribir, y el candado se suelta al terminar su bloque:

```zr
struct Cuentas {
  a: i32
  b: i32
}

transferir(r: Ref<Cuentas>) {
  err := lock r.write {
    r.write.v.a -= 10
    r.write.v.b += 10
  }
  if err != nil { stdo.line("no se pudo: {err}") }
}

total(p: RefLock<Cuentas>): i32 {
  t, err := lock p {
    return p.v.a + p.v.b
  }
  if err != nil { return 0 }
  return t
}
```

Una portilla de escritura que se recibe sin `&`, como `cobrar(p: RefLock<&Cuentas>)`, deja escribir dentro de su `lock`: el permiso lo da el `lock`, no la marca del parámetro, como el `RwLock::write(&self)` de Rust.

Varios pueden leer a la vez, y quien escribe espera a que nadie lea ni escriba, como con el `RwLock` de Rust. El candado de la caja tiene tamaño fijo: no crece con la cantidad de manijas. Un permiso de lectura nunca sube a escritura.

`lock` recibe un solo valor, como las demás palabras del lenguaje: un destino, `lock a { }`, o una tupla de destinos, `lock (a, b) { }`. Un destino puede ser una portilla, `r.read` o `r.write`, cualquier tipo que cumpla `Lockeable`, o una dirección suelta, `@x`, porque lo que protege un `lock` son direcciones: también un entero, un campo o una variable del nivel superior. Una dirección suelta se toma para escribir, y lo que mide cero bytes no se puede bloquear. La tupla de destinos se escribe ahí mismo, no se trae en una variable. Las opciones van al final, en la tupla `((destinos), opciones)`: `lock((a, b), { entry: "immediate" }) { }`.

Con varios destinos es todo o nada: si uno no se puede tomar, se sueltan los que ese `lock` acababa de tomar y el error llega en su `Result`, como con el `std::lock` de C++. La misma dirección dos veces vale si las dos son de lectura, y se toma una vez. Si alguna es de escritura, no compila, porque serían dos nombres para escribir lo mismo, como dos `&mut` en Rust; si solo se sabe al correr, por ejemplo con dos manijas de la misma caja, es un deadlock consigo mismo y llega como error.

`lock` devuelve lo que devuelve su cuerpo, junto al error. Si llega un error, el cuerpo no corre.

Dentro de un `lock` puedes lanzar tareas, pero no esperar, ni a una tarea ni a nada de afuera, ni hacer `yield`: la tarea quedaría detenida con el candado tomado, y si quien la recorre pide la misma pieza, se esperaría a sí misma. Tomar otro `lock` adentro sí se puede: ahí quien espera es el propio candado, y si dos se cruzan, avisa.

```zr
err := lock(r.write:{v: c}) {
  // n, e := t.wait()    no compila: no se espera con un permiso tomado
  c.a += 1
}
```

Zerulean, como los demás lenguajes, no promete que dos candados no se crucen. Si dos tareas se quedan trabadas esperando cada una el candado de la otra (un deadlock), una recibe un error en su `lock` y la otra sigue. Ese error no es un fallo para `rescue`, porque un deadlock en un `lock` se puede esperar: `lock` lo entrega en su `Result`, que es más fácil de atender.

Un `lock` dentro de otro, en la misma tarea, se esperaría a sí mismo si pide algo que el de arriba ya tiene. Para eso está el `token`. El de arriba lo saca de su cabecera con `as {token}` y lo pasa a las funciones que llama; el de adentro lo recibe en sus opciones, entra sin esperar lo que ya está tomado y, al terminar, suelta solo lo que tomó él:

```zr
mover(r: Ref<Cuentas>) {
  err := lock(r.write:{v: c}) as {token} {
    c.a -= 10
    abonar(r, token)       // entra sin esperarse
  }
}

abonar(r: Ref<Cuentas>, t: @LockToken) {
  err := lock(r.write:{v: c}, { token: t }) {
    c.b += 10
  }
}
```

El `token` es un `@LockToken`. No sale de su scope: vive en el bloque del `lock` que lo dio, y se puede pasar a las funciones que se llaman desde ahí, pero no sacar de su scope: ni guardarlo afuera ni devolverlo. Usarlo después de que su permiso se soltó es un error, y tampoco cruza a otra tarea. Y pasarlo es libre salvo en un caso, que es el mismo que Rust no deja escribir: mientras ese mismo dato está prestado arriba, por ejemplo recorriéndolo con un `for`, pasar el `token` no compila.

### Esperar una condición

La espera va en las opciones de `lock`, en `entry`. Con `Async:until(condición, { timeout })`, `lock` toma los destinos y prueba la condición. Si da falso, suelta y la tarea duerme; cada vez que alguien suelta un permiso de escritura sobre esos destinos, se vuelve a probar con todo tomado. Cuando da verdadero, el cuerpo corre sin soltar, así que nadie cambia nada entre la condición y la acción. Es la entrada protegida de Ada, `entry … when …`, y lo que hace un `Condvar` de Rust: soltar y dormirse es un solo paso, así que no se pierde ningún aviso.

```zr
siguiente(trabajo: Ref<Trabajo>): Pedido? {
  pedido, err := lock(trabajo.write:{v: w}, {
    entry: Async:until(() => w.pendientes.len() > 0, { timeout: Time:asSeconds(5) })
  }) {
    return w.pendientes.popStart()
  }
  if err != nil { return nil }
  return pedido
}
```

La condición solo lee lo que viene de los destinos de ese mismo `lock`; así el compilador sabe qué vigilar. Si vence el `timeout`, el cuerpo no corre y el error llega en el `err` del `lock`, igual que el deadlock. Con `entry: "immediate"` no se espera nunca: si algo está ocupado, el cuerpo no corre y el error llega en `err`, como el `tryLock` de otros lenguajes. `entry: "default"` espera como siempre, y es lo mismo que no pasar la opción.

Las opciones de `lock` son un espacio, y ninguna tiene un nulo mágico: si no se escriben, `entry` y `poisoned` valen `"default"`. Solo `token` empieza en `nil`, porque no tener token es no venir de ningún `lock`.

```zr
{
  token: @LockToken? = nil,
  entry: Async<void> | "immediate" | "default" = "default",  // el Async es un Async:until(…) escrito aquí
  poisoned: "error" | "default" = "default",
}
```

### Si un `lock` falla a la mitad

Si un fallo corta el cuerpo de un `lock` que escribe, el dato puede quedar a medias: se restó de una cuenta pero no se sumó a la otra. Para avisar a quien entre después, sus direcciones quedan marcadas como envenenadas, como en Rust. Marca un fallo que sale del cuerpo, incluido el de un `defer` de ese cuerpo, y solo sobre las direcciones de escritura que tomó ese mismo `lock`. No marcan un `return`, un `break`, un error devuelto como valor, un fallo atendido por un `rescue` dentro del cuerpo ni un lector que falla. Con el `token`, el de adentro marca solo lo que tomó él; lo que comparte con el de arriba se marca si el fallo llega al borde del de arriba.

```zr
transferir(r: Ref<Cuentas>) {
  err := lock(r.write:{v: c}) {
    c.a -= 10
    revisar(c)   // falla aquí
    c.b += 10    // nunca corre
  } rescue(e) {
    stdo.line("la transferencia falló: {e}")
  }
  if err != nil { stdo.line("no se pudo entrar: {err}") }
}
```

El `rescue` pegado al `lock` corre después de soltar, con la marca ya puesta, y atender el fallo ahí no la quita. Quien quiera reparar con el permiso tomado pone el `rescue` dentro del cuerpo.

Por defecto, el siguiente `lock` entra igual, aunque haya marca, como en Java, C# y Go. Quien quiere enterarse pide `{ poisoned: "error" }`, y ese `lock` no entra y devuelve el error en su `Result`. La marca se mira con el permiso tomado, antes de probar la condición de `entry` y otra vez en cada reintento.

La marca es de cada dirección, porque un `lock` protege direcciones. En un `ref`, la dirección protegida es la de su caja, la misma para sus dos portillas y sus clones: un fallo con `write` deja marcado lo que después se lee con `read`. Cuando una dirección se libera, su marca se borra.

### Las llaves y el permiso a mano

Debajo de la palabra `lock` hay un struct, `Lock`, que se puede usar directo. `Lock:keys(…)` arma las llaves con portillas y direcciones, separadas por comas o en una tupla escrita ahí mismo, sin tomar nada y sin opciones. Con ellas se pregunta y se limpia la marca:

```zr
revisar(origen: Ref<Cuentas>, destino: Ref<Cuentas>) {
  llaves := Lock:keys(origen.write, destino.write)
  if llaves.anyPoisoned() {
    stdo.line("alguna de las dos quedó a medias")
  }
}
```

`anyPoisoned()` responde por el grupo: con una dirección marcada, basta. Es una foto: entre leerla y la línea siguiente otra tarea puede marcar o limpiar, así que sirve para avisar, no para decidir si se entra; eso lo decide la opción `poisoned`. `clearPoison()` quita la marca de todas sus direcciones, sin pedir el permiso ni el `token`. Así puede borrar una marca nueva que otro puso entre que miraste y limpiaste. Por dentro, las direcciones y la marca las tiene un `LockKey`, y las llaves le pasan la llamada.

El `as` del bloque también entrega las llaves tomadas, en `key`. Así se repara con el permiso tomado, preguntando adentro, porque otra tarea pudo repararlo mientras esta esperaba:

```zr
reparar(r: Ref<Cuentas>) {
  err := lock(r.write:{v: c}) as {key} {
    if key.anyPoisoned() {
      c.a += 10
      key.clearPoison()
    }
  }
}
```

Las llaves cumplen `[lock]`, así que se pasan a `lock` como cualquier destino. El valor se desarma al crearlas, y solo se toca dentro de un `lock` sobre ellas:

```zr
llaves := Lock:keys(r.write:{v})
err := lock llaves {
  v.b += v.a
  v.a = 0
}
```

Para tomar el permiso sin bloque, `llaves.lock(opciones)` devuelve un `Result<ActiveLock>`, que se abre en la misma línea. El `ActiveLock` trae el `token` y la `key`, y lo suelta quien llame a `release()`:

```zr
pub struct ActiveLock {
  pub token!: @LockToken
  pub key!: LockKey
}
```

```zr
mover(r: Ref<Cuentas>) {
  activo, err := Lock:keys(r.write).lock({ poisoned: "error" })
  if err != nil {
    stdo.line("no se pudo tomar: {err}")
    return
  }
  defer activo.release()
  restar(r, activo.token)
  sumar(r, activo.token)
}
```

`release()` lleva `&`, se puede llamar las veces que sea y no falla: la primera suelta y las siguientes no hacen nada. Si nadie lo llama, el compilador avisa, como el `lostcancel` de Go, y si un fallo se lo salta, el permiso queda tomado: es un bug de quien escribió el código. Por eso se suelta con `defer`. Este camino no marca solo: si algo falla entre `lock()` y `release()`, nadie pone la marca. El `ActiveLock` que entrega el `as` de un bloque es el mismo, pero su `release()` no hace nada, porque el bloque suelta solo al cerrarse.

Las reglas del bloque valen igual aquí, dentro de la misma función, entre `lock()` y `release()`: no se espera ni se hace `yield`, lo desarmado en las llaves solo se toca ahí, y el `token` vive hasta el `release`. `llaves.lock()` no gasta las llaves, como el `Mutex::lock(&self)` de Rust: se puede seguir preguntando por la marca y volver a tomarlas después de soltar. Tomarlas otra vez sin soltar, en la misma tarea y sin el `token`, es un deadlock consigo misma y llega como error. Ni el `ActiveLock`, ni su `release`, ni el `token` cruzan a otra tarea, y ninguna de estas piezas, `LockToken`, `LockKey` ni `ActiveLock`, se fabrica desde afuera: las entrega el lenguaje. Un `ActiveLock` tampoco se clona, como el guardián de Rust.

Mientras viva un `RefLock`, unas llaves, un `LockKey` o un `ActiveLock`, el compilador no deja soltar, mover ni hacer `dispose()` de lo que señala, como el `MutexGuard<'a>` de Rust, que no puede vivir más que su `Mutex`.

### Tus propios candados

`Lockeable` es la interfaz de todo lo que se le puede pasar a `lock`, con su `[lock]`. `MustLock` va encima, es explícita y le dice al compilador que los campos de ese tipo solo se tocan con el permiso tomado. `RefLock<T>`, la portilla de las manijas, es un struct que la cumple:

```zr
pub struct RefLock<T>: MustLock<T> {
  pub v: T
}
```

Un tipo propio cumple `Lockeable` pidiendo las llaves de lo que protege, y su `[lock]` devuelve lo mismo que `llaves.lock()`:

```zr
struct Cuentas: Lockeable {
  a: i32
  b: i32
}

pub Cuentas.[lock](opciones: LockOptions): Result<ActiveLock> {
  llaves := Lock:keys(@this.a, @this.b)
  return llaves.lock(opciones)
}
```

La palabra `lock` llama a ese `[lock]` y, si un fallo sale del cuerpo, marca lo que el tipo bloqueó por dentro: aquí, `a` y `b`. Elegir qué se bloquea es cosa de quien escribe el tipo. `Lockeable` sin `MustLock` existe para dar libertad: escribir directamente en una dirección cuando esa escritura no necesita candado.

Se envenena lo que está dentro de la función: lo que tu `[lock]` bloquea en esa instancia, y nada más. Si falla un `lock ana`, otra cuenta `luis` sigue limpia. Como tu `[lock]` les pasa las opciones a los candados de adentro, también se entera si alguno ya estaba envenenado:

```zr
revisar(ana: Cuentas) {
  // no entra si está marcada
  _, err := lock(ana, { poisoned: "error" }) { return ana.a + ana.b }
  if err == nil { return }

  // entra, pregunta y limpia
  _ := lock ana as {key} {
    if key.anyPoisoned() { key.clearPoison() }
  }
}
```

`Lock:keys(ana)` no compila, porque qué se bloquea solo se sabe al correr su `[lock]`; para preguntar se usa `lock ana`, como arriba.

### Atómicos

Un atómico es un valor que se cambia de golpe, de forma indivisible, sin tomar ningún candado. Es la pieza básica con la que se construyen los candados y las referencias; no depende de ellos. Sirve para `bool`, los enteros de `i8` a `i64` y de `u8` a `u64`, `usize`, `isize` y las direcciones `@T`, como en Rust. Quedan fuera `i128` y `u128`, que no todos los procesadores cambian de golpe, los decimales y lo que no cabe en una instrucción, para lo que está `lock`. Usarlo no pide `unsafe`, y se importa de `zr:sync`: `import { Atomic } from "zr:sync"`.

`Atomic<T>` trae lo común: `get()` lee, `set(v)` escribe, `change((de, a))` pasa de `de` a `a` si todavía vale `de` y da `true` si lo logró, `waitWhileEq(v)` duerme mientras valga `v` y `wake()` y `wakeAll()` despiertan a uno o a todos los que duermen en ese atómico. Lo específico llega con extensiones condicionadas: `add` para los enteros, y `and` y `or` para `bool`. `add`, `and` y `or` devuelven el valor que había antes, y `add` da la vuelta al desbordarse, también mientras desarrollas. Un atómico no se clona. El orden de la memoria va en las opciones, `{ order: "relaxed" }`, `"acquire"`, `"release"`, `"acqrel"` o `"seqcst"`, que es el más seguro y el que se usa si no se escribe; uno que la operación no admite no compila.

```zr
listo := IRef:new(Atomic<bool>:new(false))
aviso := clone listo

thread {
  cargarDatos()
  aviso.v.set(true)
  aviso.v.wakeAll()
}

listo.v.waitWhileEq(false)
stdo.line("ya cargó")
```

Para compartir un atómico entre tareas se guarda en un `iref`: el `iref` está congelado, pero el atómico cambia por dentro, como el `Arc<AtomicUsize>` de Rust. También se puede compartir por un `@`, dentro de `unsafe`, por cuenta de quien construye su propia caja. No hay un método que cambie el valor con un callback, como en C#: el cálculo con reintento se escribe a la vista, con `get` y `change` dentro de un `for`, y así nadie cree que bloquea. `change` no deja que dos pasen a la vez de `false` a `true`, y `waitWhileEq` mira el valor y se duerme de golpe, así que nadie se duerme después de que ya lo despertaron. `waitWhileEq` duerme el hilo; dentro de un `async` o una `fiber`, suspende la tarea en lugar del hilo, porque decide quien llama, como en todo lo que espera.

### El tiempo

Los tipos se importan de `zr:time`. `Time` es cuánto: una cantidad de tiempo, sin saber cuándo empieza. `DateTime` es cuándo: una fecha con su hora, en UTC. `Instant` es el reloj que nunca retrocede; cuenta desde que arrancó la máquina si el sistema lo dice, y si no, desde la primera consulta; nadie lo puede ajustar, y es el que usan los `timeout` y las esperas.

```zr
import { DateTime, Instant, Time } from "zr:time"

main() {
  hoy := DateTime:now()
  stdo.line(hoy)                         // 2026-12-28T22:24:00Z
  stdo.line("{hoy.days()} {hoy.weekday()}")   // 28 Monday

  entrega := hoy.add(Time:asDays(45))    // 2027-02-11T22:24:00Z
  falta := entrega - hoy                 // un Time
  stdo.line(falta.totalHours())          // 1080

  inicio := Instant:now()
  trabajar()
  lapso := Instant:now() - inicio
  stdo.line("tardó {lapso.totalMillis()} ms")
}
```

Los tres se leen igual. El nombre sin `total` da lo que sobra después de contar la unidad mayor, y con `total` da la cantidad completa: un lapso de 90 500 milisegundos tiene `minutes()` 1, `seconds()` 30 y `millis()` 500, y `totalSeconds()` es 90. Hay `nanos`, `micros`, `millis`, `seconds`, `minutes` y `hours`, y los totales siguen con `totalDays`, `totalMonths` y `totalYears`. Son enteros, redondeados hacia abajo: lo que sobra es un `i32`, el año de una fecha un `i64` y los totales un `i128`. Un `Time` también se multiplica o se divide por un entero. `Time` se crea con `Time:asSeconds(5)` y sus hermanos, de `asNanos` a `asDays`.

Restar dos momentos da un `Time`, que puede ser negativo, y `add` o `+` suman un `Time` a un momento. Es exacto mientras quepa: `a.add(b - a)` es `b`. Por dentro los tres son un `i128` de nanosegundos, y un día son 24 horas exactas.

**Las fechas.** Además de lo anterior, un `DateTime` tiene `years()`, `months()`, `days()`, `yearDays()`, que es el día del año, y `weekday()`, que da un `Weekday`. Salen del calendario de hoy, aplicado también hacia atrás y sin saltarse ningún día, aunque cada país se saltara algunos al adoptarlo. Se crea con `DateTime:from({ year: 2026, month: 12, day: 28 })`, donde también puedes poner la hora, o leyendo un texto con `DateTime:parse("2026-12-28T16:24:00-06:00")`, que la pasa a UTC. Las dos dan un error si la fecha no existe. `DateTime:fromMillis(n)` cuenta desde 1970.

`addMonths(n)` y `addYears(n)` caen en el último día cuando el que toca no existe: del 31 de enero, al 28 o 29 de febrero. Con `{ overflow: "carry" }` los días que faltan pasan al mes siguiente. Si vas a caminar varios meses, `DateWalker` recuerda el día original:

```zr
import { DateWalker } from "zr:time"

w := DateWalker:new(fecha)   // 31 de enero de 2028
w.addMonths(1)
stdo.line(w.date())          // 29 de febrero
w.addMonths(1)
stdo.line(w.date())          // 31 de marzo
```

**Los meses de un lapso.** Un `Time` no sabe en qué mes empezó, así que sus meses son un promedio: un año son 365.2425 días y un mes, la doceava parte. Por eso los días, meses y años sueltos de un lapso se piden aparte, y el nombre del módulo avisa:

```zr
extend { days, months, years, yearDays, Time:asMonths, Time:asYears } from "zr:time/inaccurate"
```

Las zonas horarias y los formatos de cada región irán en una librería.

Para dormir, `Thread:sleep(t)` detiene el hilo entero y sirve en un `thread`. En un `async` o una `fiber` se usa `Async:sleep(t).wait()`, que suelta el hilo mientras espera.

## 18. Lo que Zerulean no tiene

No hay recolector de basura: la memoria se maneja con dueños, préstamos y referencias contadas. Tampoco hay reflexión, es decir, un programa no puede descubrir los campos de un tipo mientras corre. Rust ha llegado lejos sin ella.

Al declarar, no existen `fn` ni `export`, ni una marca obligatoria en las funciones que esperan. No hay sobrecarga: dos funciones no pueden compartir nombre y distinguirse por sus parámetros. No se puede tapar un nombre con otro ni declararlo dos veces (un nombre con `_` se reinicializa, no se redeclara), y no hay propiedades calculadas.

No hay tuplas con nombres, porque para eso están los espacios; y los espacios no se guardan en campos ni en arreglos. No hay texto crudo, el que deja `\` y `{ }` sin interpretar, así que las rutas y las expresiones regulares se escriben con escapes. No hay un atajo que combine la prueba de `nil` con una comparación. Y un bloque de código no se le puede colgar a una llamada: se le pasa una función.

Para comunicar tareas no hay operadores ni un bloque especial, como los canales y el `select` de Go; cuesta justificar una sintaxis para un solo uso, y bastan tipos y llamadas normales. Una tarea tampoco es un buzón al que se le manden mensajes. En cuanto a qué ejecuta las tareas por debajo, Zerulean trae hoy un motor propio y no está atado a uno solo: si el proyecto usa crates de Rust corre sobre Tokio, y con `runtime.use` en `zerulean.comp` se elige a mano.

Por último, no hay una declaración para que un tipo propio nazca compartido: se comparte con `ref` al usarlo.

## 19. Después de v0

**Colas y temas.** Se importarán de `zr:sync`. Una `Queue` reparte: cada mensaje lo toma un solo lector. Un `Topic` difunde: cada mensaje va a todos los suscritos. `size` es cuántos mensajes caben, o `"unbounded"`; si no se pone es cero, y entonces solo hay entrega en vivo. Cuando se llenan, quien publica espera, salvo que `preserve` diga qué se conserva: lo viejo, `"oldest"`, o lo nuevo, `"newest"`. Con `size: 1` y `"newest"` queda siempre el último mensaje. `consume` elige si se lee primero el más antiguo o el más reciente, con `"first"` o `"last"`. No está decidido, pero lo natural es que `preserve` solo se admita con un `size` finito mayor que cero, que cada mensaje sea un solo valor y que, al cerrar, se pueda terminar de leer lo pendiente. Está abierto quién se queda con el dato publicado, cuánto guarda un tema para un lector lento, qué pasa sin lectores, cómo se llaman las operaciones, si se separan los extremos de leer y escribir, y cómo esperar varias fuentes a la vez. Mientras tanto, quien los necesite los puede programar en una librería con `ref`. La idea es que estos tipos, y las señales, nazcan ya compartidos, como hoy el token de cancelación.

**Reactividad.** Irá en `zr:reactive`: `Signal`, un valor cuyos cambios se pueden seguir; `Computed`, un valor que depende de otros; y `Effect`, una acción que responde a ellos. Angular es una de las referencias. Un cálculo o un efecto sigue las señales que lee en su propio cuerpo; si las lee una función que llama, no cuentan, y el compilador avisará si lo ve. Un efecto dentro de otro no compilará. Una señal compartida podrá cambiar desde otra tarea, y cada efecto reaccionará en la tarea que lo creó. Faltan la interfaz, los ciclos, la limpieza, qué pasa cuando cambia qué señales se leen, si una tarea debe quedarse en su hilo y los operadores al estilo de Rx.

**Tiempo y biblioteca.** Las zonas horarias llegarán con los nombres de IANA, como `"America/Mexico_City"`. Sobre `Time`, `Instant` y `DateTime` vendrán las utilidades para repetir, como `every`, y quizá literales como `5s`, si no chocan con otra cosa. El resto de la biblioteca (HTTP, JSON, archivos, procesos, red) se revisará módulo por módulo, incluido si hará falta un `Stream` aparte de `Yield`.

**Datos y memoria.** Quedan para después los arreglos que nadie puede modificar, las referencias débiles, sacar un campo dejando otro en su lugar, el orden de los campos de un struct en memoria fuera de `#[layout("c")]` y las funciones que corren al compilar. En el texto: los grafemas (los caracteres tal como los ve quien lee), `popStart` y `popAt`, más métodos de búsqueda, decidir si `trim` y `replace` cambian el original, y una variante de UTF-8 con índice de runas.

**Sintaxis.** Las macros transformarán código al compilar y se invocarán con `!`, como `html! { <div /> }`. Son el camino para meter HTML, SQL u otra sintaxis sin atar el lenguaje a ella, y más adelante quizá definan bloques nuevos. También quedan los pipes para encadenar llamadas e instrucciones sueltas fuera de las funciones.

**Otros destinos.** A futuro interesa generar JavaScript o WebAssembly, y con LLVM, que un programa que use C, Rust o C# salga como una sola cosa que se distribuye, con los puentes armados por Zerulean.


**Proyecto y herramientas.** Todos los ajustes del compilador: qué avisos se apagan o se vuelven errores (las tareas huérfanas, elegir el método de una interfaz al ejecutar) y qué hacer si un espacio trae un campo que la función no pide. Además, publicar y descargar paquetes, e incluir archivos en el ejecutable.

Con el lenguaje listo, hay dos pruebas previstas: rehacer en Zerulean algunos módulos de [naoki](https://github.com/rosvelthq/naoki-agents), una plataforma para agentes de código, probablemente los hilos de conversación, la API HTTP, las vistas previas y los *naoki files*; y hacer una base de datos en otro lenguaje, repetirla en Zerulean y comparar la velocidad.

## 20. Lo que se da por hecho

Estos detalles no hacen falta para entender lo anterior, pero el lenguaje tiene que comportarse de alguna manera. Son lo que harían los lenguajes más parecidos, y todos se pueden cambiar.

**Nombres y funciones**
- Un nombre del preludio tampoco se puede tapar: no puedes llamar `i32` o `stdo` a una variable. C# reserva así los suyos.
- Por ahora, el compilador solo avisa de un `_err` sin usar; la idea es que los demás nombres den el mismo aviso. Y `_dato!` queda fijo: el `!` le gana al `_`.
- El valor por defecto de un parámetro puede usar los parámetros anteriores, como en TypeScript.
- La llave que abre una función puede ir en la línea siguiente, como en C#.

**Números**
- No hay un tipo genérico `number` o `int`; siempre es uno concreto, aunque lo deduzca Zerulean.
- No hay `f16` ni decimales exactos para dinero. Rust y Go dejan estos últimos a una librería; C# sí los trae.

**Bloques**
- Si un camino de `checked` no entrega valor y alguien espera el resultado, no compila.
- `checked { return 10 / 0 }` tampoco, porque el error se ve antes de correr.
- Un `if` que entrega dos valores, si alguien los espera, lleva `else`.

**Datos**
- Un índice negativo no cuenta desde el final: `xs[-1]` no compila, y si el índice solo se conoce al correr, es una limitación.
- `+` no une arreglos. Se usa `xs.push(...ys)`.
- `map`, `filter` y las demás extensiones de lo que se puede recorrer se usan sin importarlas.
- Una unión no puede declarar un caso para «todo lo demás». Quien convierte recibe el error y decide.

**Texto**
- Un literal que daría texto inválido no compila.
- `push` en un texto recibe texto, no bytes.
- Dos textos son iguales si tienen las mismas runas. Una `é` hecha de una runa y otra hecha de `e` más acento son distintas, aunque se vean igual; Java hace lo mismo.
- Con cualquier `UTF` se pueden recorrer las letras; lo que depende de la codificación se pide al tipo concreto.
- `.bytes()` en un `utf16` o `utf32` da los bytes en el orden de la memoria de la máquina.
- Si se ofrece el escape `\x`, admite de `00` a `7F`, para que cada uno sea un carácter válido.

**Módulos y versiones**
- Dos módulos se pueden importar mutuamente, porque importar no ejecuta nada, salvo que el ciclo impida calcular el tamaño de un tipo.
- Un proyecto con varios paquetes los enumera en una configuración en la raíz, como en Cargo.
- Si una biblioteca pública con versiones semánticas cambia un retorno de `T` a `Async<T>`, le toca una versión mayor, porque obliga a cambiar a quien la usa. Esperar por dentro sin cambiar la firma no la exige, si se conserva lo que promete.
