# Las pruebas

El 8 de diciembre, un programa imprimía `1`. Se le cambió el `1` por un `2`, se corrió otra vez e imprimió `1`.

El archivo decía `2`.

## Archivos de 1970

Los programas se compilaban en otra máquina, y los archivos llegaban allá con fecha de 1970. La herramienta que decide si algo hay que compilarlo de nuevo los veía viejísimos, así que volvía a usar lo que ya tenía. Y según su regla, estaba en lo correcto.

O sea que podía llevar toda la tarde aprobando programas que ni siquiera había mirado. Hubo que borrar todo, correr desde cero y cruzar los dedos. Pasaron de verdad, por dicha.

De ese susto quedó una costumbre. Una prueba nueva se corre primero contra el código malo. Si ahí también pasa, no está cuidando nada de lo que se quería cuidar.

## Todo en verde, y con fallas

Y vaya que hizo falta. Los prototipos del candado y de la memoria pasaron sus veinticuatro pruebas de un tirón, y al leer el código del candado aparecieron cinco fallas graves. Ninguna de las veinticuatro miraba para ese lado.

Con `checked` fue más irónico. Existe para una sola cosa, avisar cuando una cuenta no cabe, y en los programas ya optimizados no avisaba. ¿Y las pruebas? En verde, porque solo revisaban la versión de desarrollo. Hoy se prueba en las dos.

Desde entonces, lo delicado se repite cientos de veces, y lo importante se rompe a propósito, a ver si alguien se queja.

## Los que no avisan

Un error que tumba el programa por lo menos da la cara. Los pesados son los otros, los que siguen como si nada con el resultado equivocado:

- `x := xs[0]` copiaba el elemento sin decirlo, y las propias pruebas tenían anotada esa copia como la respuesta correcta.
- Una función recibía `&i32` para cambiar un número, y cambiaba una copia. El de afuera seguía igual.
- `!5` daba `-6`. Aquí `!` es para verdadero y falso, y con un 5 no tenía nada que hacer.

La única forma de agarrarlos fue la más aburrida: poner la definición a un lado, el programa al otro, e ir regla por regla. Eran 489. Veinticinco no coincidían.

## Dieciséis gigas

Una mañana la computadora empezó a arrastrarse. Había un sospechoso perfecto, un programa de prueba con cien mil paréntesis. No era ese. Era este:

```text
main() {
  a := ref(1, { autolock: true })
  a = ref(a)
}
```

Con la sintaxis de entonces, eso guarda en `a` otra llave de la misma `a`. Al pasar esa línea a Rust, el compilador se volvía a topar con la misma línea, y para terminarla tenía que empezarla otra vez, y así. En una corrida llegó como a dieciséis gigas. Y ni siquiera estaba corriendo el programa. Apenas lo estaba traduciendo. Hoy, ya sin `autolock`, compila y termina como cualquier programa.

Aquella revisión dejó noventa y ocho hallazgos en una lista. Uno decía que una suma muy larga colgaba el compilador. Ahí se quedó, anotado y muy bien descrito, hasta que once días después alguien volvió a leer la lista, buscando material para contar esta historia.

Se probó, por curiosidad. Seguía colgándose. Se arregló esa noche, y al arreglarlo apareció otro igual que no estaba en ninguna lista. También se arregló.
