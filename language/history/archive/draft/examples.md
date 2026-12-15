# Examples

Programas canónicos. Si el spec y estos ejemplos divergen, ganan los ejemplos solo tras actualizar el resto del spec.

## Aceptar (v0)

### 1. Literales y binding

```zr
let x = 1
let name = "zerulean"
let ok = true
```

### 2. Expresiones aritméticas

```zr
let n = 1 + 2 * 3
```

### 3. if como expresión

```zr
let abs = if n < 0 then -n else n
```

### 4. Función y llamada

```zr
let add = fun(a, b) { a + b }
let sum = add(1, 2)
```

### 5. Función recursiva

```zr
let fact = fun(n) {
  if n <= 1 then 1 else n * fact(n - 1)
}
fact(5)
```

## Rechazar (v0)

### R1. Keyword como identificador

```zr
let if = 1
```

### R2. Binding sin valor

```zr
let x
```

### R3. if incompleto

```zr
if true then 1
```

### R4. Llamada a no-función

```zr
let x = 1
x(2)
```

### R5. Identificador no definido

```zr
print(missing)
```
