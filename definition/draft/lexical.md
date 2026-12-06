# Lexical

## Whitespace

Espacios, tabs y newlines separan tokens. No son significativos salvo como separadores.

## Comentarios

```
// línea
/* bloque */
```

Los comentarios se descartan en el lexer.

## Keywords (reservadas)

```
let fun if then else true false
```

## Identificadores

```
ident := letter (letter | digit | '_')*
letter := 'a'..'z' | 'A'..'Z' | '_'
digit  := '0'..'9'
```

Case-sensitive. No pueden coincidir con keywords.

## Literales

| Forma | Ejemplo | Tipo runtime (v0) |
|-------|---------|-------------------|
| Entero | `0`, `42`, `-3` (menos unario en parser) | `number` |
| Float | `3.14` | `number` |
| String | `"hola"`, escapes: `\\`, `\"`, `\n` | `string` |
| Bool | `true`, `false` | `bool` |

## Operadores y puntuación

```
+  -  *  /  %
== != <  <= >  >=
=  (  )  {  }  ,  ;
```

## Notas

- `-` unario vs binario se resuelve en el parser, no en el lexer.
- Strings multilínea: abierto (ver `open-questions.md`).
