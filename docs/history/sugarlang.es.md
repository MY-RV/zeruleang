# SugarLang

El 30 de noviembre de 2026, tres días antes de empezar Zerulean, se cerró la quinta versión de SugarLang, un proyecto más pequeño que era azúcar sobre Go: una forma más cómoda de escribir programas pensados para convertirse en Go. No tenía motor propio: cada pieza se explicaba mostrando en qué se convertía. Un `match` terminaba en un `switch`, un opcional en una caja con un valor o nada, y al lado de cada ejemplo estaba el Go que debía salir.

El problema era depender del lenguaje de abajo. Go distingue lo público de lo privado solo por la mayúscula inicial, así que para tener cuatro niveles (el tipo, el archivo, el paquete y todos) había que ponerles un prefijo a los nombres, como `Pub_` e `Itn_`. Ahí estaba el límite: por más azúcar que se pusiera, mandaban las reglas de otro.

Después vino la idea de hacer un lenguaje completo, y no se empezó de cero. Los números que dicen su tamaño, como `i32`; el `?` de lo que puede faltar; agregarle métodos a un tipo desde fuera; los cuatro niveles de lo público y lo privado. Todo eso ya estaba ahí, y sigue en Zerulean.
