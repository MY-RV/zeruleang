# La memoria

Había una cola y varias tareas que tenían que sacar cosas de ella. Hasta ahí, nada del otro mundo. Ahora, ¿de cuál de las tareas era la cola?

La pregunta importa porque aquí cada valor tiene un dueño, y cuando el dueño se va, la memoria se libera. Así el lenguaje se ahorra tener un recolector dando vueltas por detrás. Pero un dueño es uno, y en ese programa hacían falta varios.

## La caja y sus llaves

Lo que se quería era algo como un puntero, pero sin sus peligros. Salió `ref`: el valor se mete en una caja y a cada quien se le da una llave. Mientras alguien tenga llave, la caja sigue ahí. Cuando se devuelve la última, se libera.

Ahora, no todo el mundo quiere la llave para lo mismo. La configuración que se lee al arrancar ya no va a cambiar, así que pedir turno cada vez que alguien la mira es hacer fila para nada. Y hay quien nada más quiere asomarse. Al final fueron tres:

| | Para qué |
|---|---|
| `ref` | se comparte y cambia |
| `iref` | se comparte y ya no cambia |
| `vref` | solo mira lo que otros cambian |

## Las portillas

Para abrir la caja había dos métodos, `own()` si se iba a escribir y `read()` si solo se iba a leer. Servían, pero eran un estorbo: cada llamada devolvía un permiso, y el candado había que ponérselo a lo que devolvía la llamada.

La respuesta apareció en un descanso, lejos de la pantalla. ¿Y si no fueran métodos? Podían ser dos campos, que están ahí desde que la caja existe:

```zr
lock r.write {
  r.write.v.a -= amount
  r.write.v.b += amount
}
```

Se les puso portillas, porque son eso: dos entradas al mismo dato. A quien solo le toca leer se le pasa `r.read`, y desde ahí no puede cambiar nada. La `v` es el dato mismo, visto por esa portilla.

## La copia amable

```text
s := buf.summarize()
buf.peek()
```

Si `summarize` se quedó con `buf`, ¿cómo es que en la línea siguiente todavía se puede usar? Pues porque había dos. El segundo lo sacó el compilador, por hacer el favor, y dejó un aviso.

Con tres elementos nadie lo nota. Con un millón sí, y para entonces toca buscar por todo el programa una copia que no está escrita en ninguna parte. Además el favor no era parejo: unas cosas se copiaban, otras avisaban y algunas se copiaban sin decirlo.

El 26 de diciembre se acabaron los favores. Si algo cuesta, se escribe:

```zr
s := (clone buf).summarize()
buf.peek()
```

## Las que estaban escondidas

Decidirlo tomó un minuto. Para sacar esas copias de verdad hubo que cambiar más de trescientos archivos.

Y al apagar esas copias aparecieron otras que estaban detrás. `get` copiaba el elemento en vez de prestarlo. `filter` copiaba los que pasaban el filtro. Había pruebas que llevaban días en verde gracias a copias que nadie había pedido.

Ahora `get` presta. Y `filter`, si copiar los elementos cuesta, se queda con la lista. ¿Que la original todavía hace falta? Se dice, y ahí mismo queda escrito quién está gastando la memoria:

```zr
adults := (clone people).filter((p) => p.age >= 18)
```
