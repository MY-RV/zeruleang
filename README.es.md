Zerulean es un lenguaje de programación que compila a Rust. Cada valor tiene un dueño y la memoria se maneja sin recolector de basura. El compilador deduce los *lifetimes* y, cuando no puede, lo indica con un error.

Surgió de imaginar cómo sería un lenguaje de programación hecho a gusto propio, y de querer materializarlo. Es un primer lenguaje, y hasta este punto se ha hecho para aprender. Sigue avanzando como hobby, sin prometer nada, y es probable que evolucione o que lleve a crear otros.

El diseño busca que el código de todos los días sea cómodo de escribir y que se pueda bajar hasta la memoria cuando haga falta, con pocas reglas.

Leer una cantidad. Si el texto no es un número, el error llega como un valor más:

```zr
amount, err := input as i32
if err != nil { stdo.line("No es una cantidad: {input}"); return }
```

Moverla de una cuenta a otra. Se toman los dos candados o ninguno, y un *deadlock* llega como error:

```zr
err := lock (payer.write:{v: a}, payee.write:{v: b}) {
  a.money -= amount
  b.money += amount
}
```

Escoger de dónde sale la memoria. Esta función pide espacio para cien cantidades, y quien la llama decide si se lo da el sistema o una arena, que reserva bloques grandes y los suelta juntos al final:

```zr
record(m: Memory, amount: i32) {
  history := m.alloc<i32>(100)
  history.push(amount)
}

record(mem, amount)               // la del sistema
record(ArenaMem:new(), amount)    // una arena
```

- [La historia](docs/history/README.es.md)
- [Las decisiones](docs/language/decisions.es.md)
- [La definición del lenguaje](docs/language/definition.es.md)
- [Los ejemplos](examples/README.es.md)
- [Cómo correrlo](docs/running.es.md)
- [El resto de los documentos](docs/README.es.md)

## Sobre la marcha

Las decisiones se tomaron a mano, y para construirlo hubo apoyo de herramientas de IA. Todavía no hay descargas ni versión estable, así que lo de hoy puede cambiar mañana. Faltan JSON, números al azar, colas y zonas horarias; para archivos y HTTP, por ahora, se usan librerías de Rust.

Si algo falla, un reporte ayuda mucho. Si algo te sirvió, sería genial saberlo. Una mención se agradece, pero no es obligatoria: lo único que hay que seguir es la licencia, [Apache 2.0](LICENSE).
