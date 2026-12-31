# La historia

Zerulean es un lenguaje de programación hecho como hobby. Aquí se cuenta de dónde salió y qué costó hacerlo.

- [SugarLang](sugarlang.es.md): el proyecto que hubo antes, más pequeño, cuando todavía era azúcar sobre otro lenguaje
- [Cómo fue](experience.es.md): los días buenos, los pesados y todo lo que hubo que aprender en el camino
- [Lo que costó](problems/README.es.md): diez problemas que no salieron a la primera, y cómo terminó cada uno
- [El nombre](name.es.md): las vueltas que dio antes de quedarse

## Lo que sigue

Hasta aquí, el proyecto ha servido para aprender. La intención es seguirlo como hobby, sin fechas ni promesas. Pero cerrar una primera versión también deja ver todo lo que podría venir después.

### Aspiraciones

Lo primero es que el lenguaje sepa reaccionar. Hoy las tareas comparten datos con referencias y candados. Sobre esa misma base podrían venir las colas, que reparten trabajo; los temas, que avisan a todos los que escuchan; y las señales, valores que al cambiar mueven lo que depende de ellos. Las referencias se pensaron con eso en mente.

Después está la velocidad. Hoy todo pasa por Rust, y eso permitió llegar hasta aquí sin construir cada pieza desde cero. El siguiente paso sería compilar con LLVM, aunque nada está cerrado: la idea es experimentar también con GCC y con otros, ver qué ventajas tiene cada uno, y seguir optimizando desde más abajo, con más control sobre lo que termina corriendo.

Y está la idea más ambiciosa: hablar con otros lenguajes de forma más directa. Lo común es pasar por una ABI, el acuerdo que usan los programas compilados para llamarse entre sí, y ahí mucho se reduce a lo que C puede entender. Zerulean ya tiene un buen grupo de tipos propios, como el texto, las listas, los mapas y el tiempo. La pregunta es si esos tipos pueden servir de puente, para que cada lado reciba algo que ya conoce y todo salga como un solo programa.

Puede que algunas de estas ideas cambien al intentarlas, o que terminen siendo la base de otro lenguaje. Averiguarlo también es parte del hobby.
