# El tiempo

```zr
Async:sleep(Time:asSeconds(5)).wait()
```

Esperar cinco segundos. ¿Qué puede salir mal?

Que justo en ese momento alguien atrase el reloj de la computadora una hora. Si la espera se guía por ese reloj, dura una hora y cinco segundos.

Entonces hacen falta dos: uno para saber qué hora es y otro para saber cuánto ha pasado. De ahí salieron tres tipos. `DateTime` es una fecha con su hora. `Instant` es el reloj al que nadie le puede mover las agujas. Y `Time` es una cantidad y nada más: cinco segundos, tres horas, sin decir desde cuándo.

## Casi gratis

Había que guardar milisegundos y también nanosegundos. Primero iban por separado, hasta que se cayó en la cuenta de que todo se podía contar en nanosegundos. Un solo número, bien grande, de 128 bits, y listo.

Vino una propuesta más fina: guardar ese número partido en dos mitades, para que se acomodara mejor dentro de un struct. Y no iba a costar casi nada. Cuando algo suena así de bien, lo mejor es medirlo.

Costaba. Con el número en dos pedazos, el compilador ya no lo reconocía como un número y perdía sus atajos. Se midió eso, y después otra cosa, y otra, hasta juntar veintiocho variantes. Ganó el número en una sola pieza: en la prueba de sumar tardó 2.4 milisegundos, contra 3.6 del que iba en dos.

## Cuarenta y cinco días

¿Cuántos días hay en cuarenta y cinco días?

Cuarenta y cinco, claro. Ahora, noventa minutos son una hora y treinta minutos, y nadie se extraña. Con la misma idea, cuarenta y cinco días son un mes y catorce días. ¿Entonces `days()` contesta 45 o 14?

La culpa es del mes. Sin saber cuándo empieza, no hay forma de saber cuánto dura. Con meses de treinta días, al año le faltan cinco. Con meses de treinta y uno, le sobran siete. Quedó el promedio, unos 30.44 días. En cuarenta y cinco cabe uno y sobran catorce y pico, y el pico no se cuenta. Como un promedio no deja de ser un «más o menos», hay que ir a buscarlo a un módulo que lo advierte en el nombre:

```zr
import { Time } from "zr:time"
extend { days, months } from "zr:time/inaccurate"

t := Time:asDays(45)
t.totalDays()   // 45
t.months()      // 1
t.days()        // 14
```

## El año empieza en marzo

Las fechas son puras excepciones. Meses de 30, meses de 31, y febrero, que gana un día cada año bisiesto y corre todas las fechas que vienen después. Con eso parece imposible sacar una fecha solo con cuentas.

Pero hay un truco viejísimo: hacer como que el año empieza en marzo. Así febrero queda de último, y el día que a veces le sobra ya no mueve a los demás. El resto sigue un patrón. Si marzo es el mes 0, los días que hay antes del mes `m` salen de esta división entera:

```text
(153 * m + 2) / 5
```

Y ya. Se escribió en el propio lenguaje y se comparó con un calendario de confianza, día por día, desde el año 1 hasta el 9999. Fueron 3 652 059 fechas, y coincidieron todas.

Lo que ninguna cuenta puede sacar es lo que decidió un gobierno. En Inglaterra, después del 2 de septiembre de 1752 vino el 14. Cambiaron de calendario, y once días se quedaron sin existir. Aquí las reglas de hoy se aplican también para atrás, sin ese brinco.

## El 31 de enero

Al 31 de enero de 2028 se le suma un mes. Febrero ese año llega hasta el 29, así que 29 de febrero. Se le suma otro mes: 29 de marzo.

Un momento. Si se venía de un 31, ¿dónde quedaron los otros dos días?

Se quedaron en febrero. Al recortar la fecha se perdió el día original. Lo que hacía falta era algo que caminara por el calendario y se acordara del día en que salió:

```zr
w := DateWalker:new(date)   // 31 de enero de 2028
w.addMonths(1)              // 29 de febrero
w.addMonths(1)              // 31 de marzo
```

Febrero llegó hasta donde pudo. En marzo volvió a aparecer el 31, como si nada.
