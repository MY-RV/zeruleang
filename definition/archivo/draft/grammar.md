# Grammar

EBNF del núcleo v0. `*` = cero o más, `+` = uno o más, `?` = opcional.

```ebnf
program        ::= stmt*

stmt           ::= let_stmt
                 | expr_stmt

let_stmt       ::= "let" Ident "=" expr
expr_stmt      ::= expr

expr           ::= if_expr
                 | fun_expr
                 | or_expr   (* placeholder; v0 usa equality como tope *)

if_expr        ::= "if" expr "then" expr "else" expr
fun_expr       ::= "fun" "(" params? ")" block

params         ::= Ident ("," Ident)*
block          ::= "{" stmt* expr? "}"

(* precedencia, de menor a mayor binding power *)
equality       ::= comparison (("==" | "!=") comparison)*
comparison     ::= term (("<" | "<=" | ">" | ">=") term)*
term           ::= factor (("+" | "-") factor)*
factor         ::= unary (("*" | "/" | "%") unary)*
unary          ::= ("-" | "!") unary | call
call           ::= primary ("(" args? ")")*
args           ::= expr ("," expr)*

primary        ::= Ident
                 | literal
                 | "(" expr ")"

literal        ::= Number | String | "true" | "false"
```

## Notas de diseño

- `if` es expresión: siempre tiene `then` y `else`.
- El valor de un `block` es la última expresión (si existe); si solo hay stmts, el valor es `nil` (ver semantics / open-questions).
- `;` es opcional como separador; newlines bastan entre stmts.
