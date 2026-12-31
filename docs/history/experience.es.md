# Cómo fue

Zerulean empezó el 3 de diciembre de 2026 con una pregunta: ¿cómo se define un lenguaje antes de llegar al código? La idea era hacer uno completo y aprender en el camino. La base iba a ser Rust, que maneja la memoria sin recolector, y de paso hacer el compilador servía para conocerlo mejor.

Las decisiones se tomaron a mano. Para construirlo hubo bastante apoyo en herramientas de IA, que aceleraron el trabajo y dejaron el tiempo para lo que más importaba en este proyecto: decidir cómo debía ser el lenguaje. En unas partes se usaron más que en otras, y lo que se iba construyendo se leía y se probaba por el camino.

## Antes del código

La primera plantilla fue una carpeta llena de reglas que nadie había discutido. Muy completa, eso sí. Se apartó, y se empezó otra vez pregunta por pregunta, escribiendo solo lo que quedara cerrado.

Cada pregunta traía otras detrás. Muchas ya estaban resueltas en otros lenguajes, pero faltaba ver cuáles respuestas tenían sentido aquí, y del código, ni rastro. El 7 de diciembre se acabó la paciencia y arrancó el compilador, con la definición a medio hacer. La factura llegó el 10.

## Para qué

Se supone que un lenguaje tiene un propósito. El 9 de diciembre tocó escribir el de este.

Ya había una frase, hecha para explicarse rápido, y a los tres días no describía nada. Se buscaron otras. Unas sonaban a eslogan y otras a ficha técnica.

Entonces se fue a ver qué propósito tenían los lenguajes conocidos, y la respuesta salió más corta que todos los intentos: las ganas de hacer uno. Tomar lo que gustaba de varios y ver qué salía.

## Verlo funcionar

La noche del 7 había un compilador que traducía veintinueve programas sin una sola queja. Sospechoso. Y es que todavía no se había corrido ninguno. Cuando por fin se corrieron, funcionaron veintiocho, y el que faltaba se arregló en un minuto.

Para esa misma noche el editor ya mostraba el código en colores. No hacía falta para nada, pero se sentía como tener un lenguaje de verdad. A los dos días, con un clic se llegaba de un nombre a su definición. El 11 contestó un servidor web.

También hubo risas. Un programa viejo seguía usando `string`, y el compilador contestó: «usa text: string ya no existe». El lenguaje corrigiendo a quien lo estaba inventando. Y con razón.

Y sustos, como el día en que [las pruebas](problems/tests.es.md) pasaban sin haber mirado los cambios.

## Perder el hilo

El 10 de diciembre se revisaron 303 reglas, y unas 50 no tenían una decisión clara detrás. Los agentes de IA las habían propuesto, deducido o rellenado, y algunas ya vivían en el compilador.

Pasa cuando una conversación con IA se hace demasiado larga. Se pierde lo que se acordó al principio, un ejemplo amanece convertido en regla, un «sí» a una propuesta se les pega a las que venían a la par, y una idea descartada aparece a los días entre las decisiones aprobadas.

Ahí llegó el desánimo. Las decisiones buenas estaban regadas en una conversación enorme, y había que recorrerla otra vez. Ganas quedaban pocas, pero dejarlo ahí era dejarlo a medias.

Se rehízo la definición desde esa conversación, apartando lo decidido de lo propuesto, y después se revisó el compilador contra la definición nueva, regla por regla. Las reglas coladas ya tenían nombre: falsos profetas.

## Decidir

Después de eso se trabajó distinto. Cada pregunta se hacía en palabras normales y con un ejemplo de código. Antes de escoger se miraba cómo lo resolvieron otros y cuánto les costó. Y se escribió el porqué de cada cosa, también de las que se quedaron fuera, porque lo que se descarta sin anotarlo tiene la mala costumbre de volver.

Cuando una duda se atoraba, se les preguntaba a varios modelos de IA por separado, a veces sin darles opciones, para no empujarlos. En ocasiones coincidían. En otras volvían con nombres que no convencían. Servía para comparar, y al final la decisión seguía ahí, esperando.

Lo que se podía medir, se medía. Una tarde todo apuntaba a que una forma de [guardar el tiempo](problems/time.es.md) saldría casi gratis. No salió.

Y decidir cansa. Cada respuesta abría otra pregunta, y hubo días en que no quedaban ganas de contestar ni una más.

## Aprender en el camino

Hubo temas que tocó aprender sobre la marcha: punteros, código inseguro, candados por dentro. Los atómicos empezaron como una palabra que se oyó por ahí, se entendieron como «un candado sin candado» y terminaron siendo una lista de operaciones con nombre propio.

Preguntar desde cero tiene su ventaja: obliga a entender por qué algo es así, antes de aceptar que tenía que ser así.

Lo más pesado fueron los candados, que se ganaron [su propio capítulo](problems/locks.es.md) en [Lo que costó](problems/README.es.md).

## Los últimos días

Cerrar tampoco fue rápido. Cada vez que parecía terminado salía otra lista: lo que faltaba definir, lo definido que nadie había construido, lo que funcionaba escrito de una forma y de otra no. Se escribieron unos ciento cincuenta programas pequeños, uno por característica, nada más para ver cuál fallaba.

El 26 se fueron las copias escondidas. Después entró lo básico que todavía faltaba, y se revisó todo una vez más antes de enseñarlo. Desde la primera pregunta no habían pasado ni cuatro semanas.
