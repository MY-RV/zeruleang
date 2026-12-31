# El texto

A «añ» se le quita lo último y queda «a», ¿verdad?

Bueno, depende. ¿Lo último de qué?

## Media ñ

Escribir un texto es tan fácil como escribir un número: comillas y listo. Por debajo hay un arreglo de bytes, así que lo más cómodo era darle los métodos de los arreglos tal cual. Con casi todos salió bien.

Hasta que le tocó a `pop()`, el que quita el último elemento:

```text
"añ"  →  [61] [C3] [B1]
          a    └─ ñ ─┘
```

Hizo exactamente lo que se le pidió. Quitó el último elemento, `B1`, y dejó una «a» entera y media «ñ». Tampoco se le puede reclamar nada: ¿cómo iba a saber un arreglo que ese byte y el que tenía a la par eran una sola letra?

## Una celda para cada letra

Si el problema es que unas letras ocupan más que otras, se le da a cada una su celda y se acabó. Una matriz. Para buscar la letra cien se va directo a la celda cien, sin contar las noventa y nueve de antes.

La idea tenía su encanto, hasta que se sacó la cuenta. Con celdas donde cupiera cualquier letra, un texto corto pasaba a ocupar unas ocho veces más.

Las letras no son nada parejas. En UTF-8, la «a» ocupa un byte, la «ñ» dos y «中» tres. ¿Y este emoji, 👨‍👩‍👧‍👦? Se ve uno, pero son cuatro personas y tres uniones invisibles: siete piezas en veinticinco bytes.

Entonces, que cada letra ocupe nada más lo suyo, con alguna seña para saber dónde empieza la siguiente. Se le dieron unas cuantas vueltas más y quedó muy bien. Quedó tan bien que ya existía: era UTF-8, y tenía más de treinta años.

## Los tres niveles

La matriz se fue y el arreglo de bytes se quedó. Faltaba decir qué es entonces un texto, porque se usa como un número, pero por dentro no se parece en nada. Los primitivos del lenguaje terminaron acomodados en tres niveles, según de qué dependen:

| Nivel | Qué es | Ejemplos |
|---|---|---|
| Primero | un valor que se sostiene solo | `i32`, `f64`, `bool` |
| Segundo | una estructura hecha con otros valores | `i32[]`, `byte[]` |
| Tercero | una envoltura sobre una estructura | `text` |

Un número no necesita de nadie. Un arreglo se ve igual de sencillo, un par de corchetes, pero detrás lleva una dirección, cuántos elementos tiene y cuántos le caben.

El texto es un primitivo de tercer nivel. Va montado sobre un arreglo del segundo, y sin ese arreglo no hay texto. Lo que agrega es una condición: sus bytes tienen que formar texto válido.

Y ahora sí, volviendo a la «ñ»: el `pop()` del texto se lleva los dos bytes juntos. Con el emoji de la familia se lleva solo al último integrante, porque para él cada persona es una pieza completa. El del arreglo estaba bien desde el principio, solo que ese no era su trabajo.

## Lo que ya viene roto

Un archivo viejo, o la respuesta de otro programa, puede traer bytes que no forman ninguna letra. En un `byte[]` caben sin problema, porque ahí nadie prometió que se pudieran leer. Donde puede fallar es al subir de nivel:

```zr
s, err := data as text
```

Y si hay que enseñarlo de todas formas, `Text:repair(data)` pone un `�` en lugar de lo que no se entiende, y devuelve también un error que avisa si tuvo que hacerlo.

## El nombre

Se llamaba `string`, por pura costumbre. ¿Y qué es un string? Una sarta, una cosa detrás de otra. Ya había que ponerse a explicar. `text` sonaba un poco a columna de base de datos, pero se entendía a la primera, y con eso ganó.
