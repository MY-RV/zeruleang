# Copias explícitas y protocolo `[clone]`

Si el destino necesita un dueño, el verificador intenta mover el valor. Si acepta una vista, conserva su origen. Cuando ninguna opción sirve, el error indica la expresión que hay que copiar. Por ejemplo, `guardar(clone dato)`, `nombre: clone this.nombre` o `clone masLargo(a, local)`.

## Inventario de sitios

Las rutas de esta tabla parten de `internal/`. Las líneas de la columna inicial corresponden a la revisión anterior al cambio. Los nombres de función permiten encontrar el sitio tras la migración.

| Sitio | Antes | Ahora |
|---|---|---|
| `check/moves.go` 253–270, `cloneTransfer`, `copyAdvice`, `implicitCopy` | Aviso y copia diferida al detectar otro uso. | Se eliminan el aviso y `ir.Transfer`. `reusedArgument` señala la primera entrega, incluidas las alternativas de una rama y la siguiente vuelta del bucle. |
| `check/moves.go` 389 y `check/arrows.go` 292 | `ir.Clone` para repetir casos con destructor. | Copia del discriminante por nombre. Un `[clone]` observable se ejecuta solo al pedir la copia. |
| `check/moves.go` 405 | Copia silenciosa desde una global. | Se permite leerla. Extraer su contenido exige `clone`. |
| `check/moves.go` 466, 484 | Aviso al guardar una vista en un campo o entregar un resultado prestado. | `consumeValue` pide el operando propio. Un literal de texto sigue siendo válido. |
| `check/moves.go` 492–509 | Un argumento prestado podía copiarse aunque se usara una sola vez. Un alias o una captura de `defer` se copiaba sin aviso. | El destino que se lo queda exige `clone` en la entrega. `dispose` conserva sus comprobaciones. |
| `check/moves.go` 512–525, `check/borrowed_values.go` | Copia de campo, índice o contenido opcional, en ocasiones silenciosa. | Un campo propio se puede mover respetando los huecos. Un campo prestado o un elemento que sigue en el arreglo exige copia explícita para entregarlo. |
| `check/views.go` 423, `keepReturnedView` | Copia si el origen era temporal, salía del bloque o se reemplazaba. | Error en la llamada que produjo la vista. El análisis conserva los orígenes hasta el último uso. |
| `check/views.go` 585, `keepGroupFields` | Copia por campo del grupo devuelto. | Se identifica el campo que escapa y se indica `clone llamada(...)`. |
| `check/views.go` 685, 723, `returnedView` y `returnSources` | Se materializaba el resultado al morir su dueño. | Se presta la proyección de una entrada si la vida lo permite. El retorno que depende de un dueño local exige copia. |
| `check/container_views.go`, `finishContainers` | Aviso y conversión de la vista a datos propios. | Se conservan vistas locales compatibles, también anidadas. El error apunta a cada hoja que necesita ser propia. |
| `check/views.go`, `borrowArgument`, y `backend/rust/expr.go` | `copyExpr` construía opcionales, tuplas y uniones temporales para pasarlos por referencia. | Se presta el opcional original cuando se puede y se mueven los componentes de valores nuevos. Se comprueba su reutilización. |
| `check/optional_loans.go` 52 y `backend/rust/optional_loans.go` | Se copiaba un préstamo exclusivo opcional para adaptarlo a un valor. | Se mantiene el préstamo o se pide la copia en el destino. |
| `check/optionals.go`, `backend/rust/exits.go`, `optionalField` y `optionalCallCode` | `?.` clonaba campos intermedios y resultados prestados. | Las selecciones conservan referencias, incluido el texto prestado por el receptor. La materialización de un resultado prestado requiere `clone`. |
| `check/expr.go`, `binary`, y `backend/rust/expr.go` | `??` podía duplicar el campo de texto antes de elegir. | Una selección de texto con alternativa literal conserva la vista. Se pueden leer escalares opcionales por valor. |
| `check/stmt.go` 660 | Asignar una vista a una global insertaba `ir.Clone`. | La asignación exige `clone` en su lado derecho. |
| `check/stmt.go` 910 y `check/protocols.go` 240 | Se copiaba un cursor prestado para recorrerlo o borrar su tipo. | Se mueve el cursor propio. Para avanzar o guardar un cursor prestado se pide una copia explícita. |
| `check/arrows.go` 224 | Una salida mixta de una función anónima podía copiar un local. | Se pide una salida propia en esa expresión. |
| `check/arrows.go` 467, `check/structs.go` y `backend/rust/arrows.go` | El adaptador genérico copiaba una subvista si no coincidía con el parámetro entero. | Se permite devolver el argumento entero o un valor propio. El recorte que no cabe en la firma requiere `clone`. |
| `check/arrows.go` 522, 556, `functionValue` y `adaptCallback` | La conversión de una función a callback podía copiar el retorno. | Se comprueba el origen en la conversión. Para una función nombrada se sugiere una función anónima que copia su resultado. |
| `check/arrows.go` 603 y `check/expr.go` 1280 | Se avisaba en cada invocación de una firma ambigua. | Se exige que la implementación entregue un valor propio. Invocar una implementación que ya lo produce no tiene coste adicional. |
| `check/modules.go` 841 | El adaptador de interfaz copiaba resultados que provenían de otro argumento. | Se revisan las salidas del método tras estabilizar sus orígenes. El error señala el retorno incompatible. |
| `check/expr.go` 1442 | Se copiaba el resultado que dependía de un argumento temporal preparado. | Se indica la llamada completa. `clone` obtiene su valor antes de destruir los temporales. |
| `check/arrays.go` 205 y `backend/rust/arrays.go`, `stageArrayArgs` | La expansión de un arreglo se marcaba como clon y se copiaban sus elementos. | Se mueve el arreglo de elementos propios. Reutilizarlo exige `...clone xs`. Los elementos copiables se toman por valor, incluso en autoexpansiones. |
| `check/strings.go` 178 y `backend/rust/text.go` | `ir.Clone` marcaba una expansión de cadenas. | Se lee la colección para construir el texto. La expansión y el clon explícito se distinguen. |
| `backend/rust/arrays.go`, `iterableCall` | `iter().cloned()` duplicaba incluso los elementos descartados. `contains` también copiaba el objetivo. | `map` y `contains` leen. `get` clona el elemento encontrado y `filter` solo los aceptados, después del predicado. Los iteradores que entregan valores los mueven. |
| `backend/rust/calls.go`, `variadics.go` y `interfaces.go` | Se fabricaban vectores, cadenas y temporales para adaptar referencias. | Se especializa la función libre para aceptar vistas. Pasar un variádico de préstamos como un arreglo propio, o una vista sin representación en el contrato, exige `clone`. |
| `backend/rust/expr.go`, `Raise`, `VarRef`, `Index`, `Unwrap` y `views.go` | La emisión en contexto propio podía copiar errores, parámetros, índices y vistas. | `raise` mueve el error. Se comprueba el destino antes de emitir la extracción. La conversión de una vista a su contenido propio queda disponible para `clone`. |
| `backend/rust/places.go` y `expr.go` | Se insertaba un clon al preparar `+=` sobre texto y se construían cadenas para comparar dos textos UTF-8. | Se prestan el operando y las cadenas comparadas. |
| `backend/rust/enums.go` y `expr.go`, `EnumValues` | Copiar desde la tabla o enumerar casos podía llamar al clon del tipo. | Se lee la tabla por referencia y se reconstruye el caso cuando Rust no permite `Copy`. |
| `ir/callbacks.go` y `backend/rust/arrows.go` | Se copiaban capturas y argumentos para construir el futuro de una función que espera. | Para datos prestados se usa la firma que conserva el préstamo. Las manijas internas pueden retenerse. |
| `check/tasks.go`, `taskJoin` | Una espera diferida podía copiar la tarea. | Se espera mediante el préstamo de la tarea. |
| `check/handles.go` 50, 114 | `clone` de manija y `ref` sobre un `Ref`. | Se mantienen ambas operaciones explícitas. Tareas y `Yield` siguen sin poder clonarse directamente. |
| `check/expr.go` 409, 433, 435, `check/clone.go` | El clon escrito por el usuario era estructural. | Se resuelve el protocolo concreto antes de promover el resultado. Se rechaza la recursión directa sobre `this`. |
| `backend/rust/functions.go`, `protocols.go`, `unions.go`, `pointers.go` | Derivación o copia por campos. | Se emite `impl Clone` para un protocolo síncrono. Las copias estructurales lo invocan también en arreglos, tuplas, opcionales, uniones y genéricos. |
| `backend/rust/arrays.go`, `mem.go` y `protocols.go` | Relleno, copias solicitadas mediante métodos y creación del iterador propio de un arreglo como `Iterable`. | Se conserva la semántica de estas operaciones. Usan `Clone` del elemento. El relleno de Rust mueve el último valor y clona los anteriores. |
| `backend/rust/tasks.go`, `task_shared.go`, `time.go`, `yield.go`, `cancel.go`, `result.go` y `failure_chain.go` | Retención de estado, señales, errores de ejecución y resultados compartidos. | Se mantienen los contratos del runtime. Estas operaciones no convierten una entrega de usuario en una copia. |

## Protocolo y herramientas

- `check/clone.go`, `ir/clone.go` y `check/protocol_waits.go` separan la llamada directa, que puede esperar y fallar, del contrato síncrono de Rust. Una copia estructural se detiene en un protocolo propio, incluso si el tipo contiene un atómico. Las firmas genéricas, interfaces y extensiones que requieren el trait síncrono rechazan un clon que espera.
- `syntax/expression_span.go`, `parser.go` y `parse_expr.go` conservan los límites de la expresión, incluidas interpolaciones. `check/explicit_copy.go` usa esos límites en las sugerencias.
- `lsp/clone.go`, `builtins.go`, `index.go` y `server.go` reconocen la cabecera, completan `[clone]` y enlazan la palabra `clone` con su implementación. `lsp/clone_test.go` comprueba la ayuda, la navegación y la edición propuesta para un genérico.
- Los demás consumidores de `ir.Transfer` pierden su rama de compatibilidad. Las pruebas Go de movimientos, salidas, tipos y adaptador Rust distinguen una entrega de una copia solicitada.

## Programas y expectativas

En [async-sleep](../examples/projects/async-sleep/main.zr), la tarea recibe el nombre con `*text` y lo devuelve por movimiento. En [task.err.zr](testdata/clone_protocol/task.err.zr) se comprueba el fallo original sin depender de Tokio.

Los casos de [clone_protocol](testdata/clone_protocol/) incluyen firmas, extensiones, recursión, fallos recuperables, esperas, campos no clonables, genéricos, contenedores, casos de enum y copias observables en extensiones. Los bloques de [Solicitud](testdata/definition/c11_vista_a_campo.zr) y [Sesion](testdata/definition/c16_clone.zr) se conservan literalmente. En el primer caso, `[dispose]` imprime la ruta fuera del bloque de la definición para conservar la comprobación de salida.

En la tabla, las líneas de avisos corresponden al archivo original. Se mantienen los errores ajenos a la migración y los avisos sobre condiciones constantes, resultados ignorados y renombres. Los archivos Rust esperados se regeneran con `TestGolden -update`.

| Programa bajo `testdata/` | Líneas con aviso de copia | Cambio |
|---|---|---|
| [`arrays/arrays_borrows.zr`](testdata/arrays/arrays_borrows.zr) | 6, 8, 10, 12, 14, 16, 18 | Copia explícita en `clone indexed`, `clone words`, `clone interpolated`, `clone args`, `clone pushed`, `clone assigned`, `clone added`. |
| [`arrays/arrays_moves.err.zr`](testdata/arrays/arrays_moves.err.zr) | 6, 10, 16 | Copia explícita en `clone ys`, `clone s`, `clone pushedRow`. |
| [`arrays/arrays_store.zr`](testdata/arrays/arrays_store.zr) | 6, 8 | Copia explícita en `clone name`, `clone s.jobs`. |
| [`arrays/arrays_struct_aliases.err.zr`](testdata/arrays/arrays_struct_aliases.err.zr) | 5 | Copia explícita en `clone name`. |
| [`arrays/arrays_struct_errors.err.zr`](testdata/arrays/arrays_struct_errors.err.zr) | 3, 14, 25 | Copia explícita en `clone name`, `clone j`, `clone owned`. |
| [`arrays/arrays_structs.zr`](testdata/arrays/arrays_structs.zr) | 2 | Copia explícita en `clone name`. |
| [`arrays/arrays_views.zr`](testdata/arrays/arrays_views.zr) | Sin aviso de copia | Copia explícita en `clone owned`. |
| [`arrays/view_arguments.zr`](testdata/arrays/view_arguments.zr) | 10 | Copia explícita en `clone xs`. |
| [`blocks/blocks_checked_forms.zr`](testdata/blocks/blocks_checked_forms.zr) | Sin aviso de copia | Copia explícita en `clone pick<text>("x", false)`. |
| [`definition/c11_origen_de_vistas.zr`](testdata/definition/c11_origen_de_vistas.zr) | 15 | Se copia el resultado antes de salir del bloque del segundo origen. |
| [`definition/c11_vista_a_campo.zr`](testdata/definition/c11_vista_a_campo.zr) | 7 | Se copia la vista al llenar el campo y se conserva la salida /inicio. |
| [`enums-unions/exits_union_switch.zr`](testdata/enums-unions/exits_union_switch.zr) | Sin aviso de copia | El defer conserva el radio numérico del caso y evita duplicar la estructura prestada. |
| [`enums-unions/unions_more.zr`](testdata/enums-unions/unions_more.zr) | 14 | Copia explícita en `clone c.name`, `clone shape`, `clone x`. |
| [`errors/defer_late.zr`](testdata/errors/defer_late.zr) | Sin aviso de copia | Copia explícita en `clone f`. |
| [`errors/defer_scopes.zr`](testdata/errors/defer_scopes.zr) | Sin aviso de copia | Se clonan el texto capturado y el elemento de la vuelta. Se conserva el aviso por renombre dentro de defer. |
| [`functions/v0_s04_variadic_values.zr`](testdata/functions/v0_s04_variadic_values.zr) | 33, 36 | Copia explícita en `clone a`, `clone values`. |
| [`functions/v0_s05_calls.zr`](testdata/functions/v0_s05_calls.zr) | 11, 16, 18, 21, 24, 27, 30, 30, 33, 35 | Se explicita cada entrega cuyo argumento se reutiliza. Siguen los dos avisos por condiciones constantes. |
| [`generics/generic_constraints.zr`](testdata/generics/generic_constraints.zr) | 8 | Copia explícita en `clone max(Rank { n: 2 }, Rank { n: 7 })`. |
| [`generics/generic_context.zr`](testdata/generics/generic_context.zr) | 4, 8 | Copia explícita en `clone this.value`, `clone id(Caja { value: 3 })`. |
| [`generics/generic_interfaces.zr`](testdata/generics/generic_interfaces.zr) | 6, 30 | Copia explícita en `clone this.name`, `clone max(Score { n: 2 }, Score { n: 7 })`. |
| [`generics/generic_methods.zr`](testdata/generics/generic_methods.zr) | 2 | Copia explícita en `clone v`. |
| [`generics/move_yield.err.zr`](testdata/generics/move_yield.err.zr) | 4 | Falla la primera entrega en el genérico. Se conserva el error de Yield en la segunda. |
| [`generics/v0_batch14_generics.zr`](testdata/generics/v0_batch14_generics.zr) | 28 | Copia explícita en `clone elegir(a, a + b, false)`. |
| [`memory/container_copies.zr`](testdata/memory/container_copies.zr) | 5, 11, 17, 21 | Copia explícita en `clone local[..1]`, `clone s[1..]`, `clone s[..1]`. |
| [`memory/mem_bytes.zr`](testdata/memory/mem_bytes.zr) | 10 | Copia explícita en `clone mem.bytes(@x)`. |
| [`memory/nested_views.zr`](testdata/memory/nested_views.zr) | 20, 23, 25, 29 | Copia explícita en `clone s[..2]`, `clone s[2..4]`. |
| [`memory/union_views.zr`](testdata/memory/union_views.zr) | 8, 30, 33, 39, 43 | Copia explícita en `clone s[..2]`, `clone s[2..]`, `clone local[2..]`, `clone origen[..3]`. |
| [`memory/v0_batch13_borrow.zr`](testdata/memory/v0_batch13_borrow.zr) | 13, 28, 48, 59 | Se copia en el callback con dos orígenes. El método que concatena ya devuelve texto propio. |
| [`memory/v0_batch14_callbacks.zr`](testdata/memory/v0_batch14_callbacks.zr) | 19, 22, 26, 29, 32 | Los callbacks que proyectan subvistas devuelven copias. La identidad presta el argumento. |
| [`memory/v0_batch14_handles.zr`](testdata/memory/v0_batch14_handles.zr) | 6, 17, 26 | Se conserva la tarea en una variable. El callback y la copia de la manija indican qué duplican. |
| [`memory/v0_borrow_origins.zr`](testdata/memory/v0_borrow_origins.zr) | 32, 50, 51, 55, 57, 63, 67, 74 | Se copian las vistas y grupos que sobreviven a las entradas de la llamada. |
| [`memory/v0_callback_borrow.zr`](testdata/memory/v0_callback_borrow.zr) | 7, 20 | Se copia en la función anónima ambigua y al conservar el valor tras reemplazar el origen. |
| [`memory/v0_returned_views.err.zr`](testdata/memory/v0_returned_views.err.zr) | 5, 11, 17, 39 | Los cuatro avisos por orígenes efímeros pasan a errores. Se mantienen los conflictos de préstamos. |
| [`memory/v0_s05_implicit_clone.zr`](testdata/memory/v0_s05_implicit_clone.zr) | 5 | Copia explícita en `clone value`. |
| [`memory/v0_s05_implicit_clone_warning.err.zr`](testdata/memory/v0_s05_implicit_clone_warning.err.zr) | 4 | El caso del aviso pasó a negativo. Se retiran el Rust y la salida de la antigua carpeta v0_s05_implicit_clone_warning. |
| [`memory/v0_s05_views.zr`](testdata/memory/v0_s05_views.zr) | 5, 9, 11, 18 | Copia explícita en `clone value`, `clone view`, `clone head(content)`, `clone slice`. |
| [`methods-interfaces/interface_blanket/model.zr`](testdata/methods-interfaces/interface_blanket/model.zr) | 3 | Copia explícita en `clone this.name`. |
| [`methods-interfaces/interface_extension_conflict.err/a.zr`](testdata/methods-interfaces/interface_extension_conflict.err/a.zr) | 4 | Se copia el resultado de show y se conserva el error por la extensión. |
| [`methods-interfaces/interface_extension_conflict.err/b.zr`](testdata/methods-interfaces/interface_extension_conflict.err/b.zr) | 4 | Se copia el resultado de show y se conserva el error por la extensión. |
| [`methods-interfaces/interface_signatures.zr`](testdata/methods-interfaces/interface_signatures.zr) | 7, 9, 18 | Copia explícita en `clone this.s`, `clone other.name()`, `clone copyMaybe(Number { n: 3 })`. |
| [`methods-interfaces/interfaces.zr`](testdata/methods-interfaces/interfaces.zr) | 9, 38 | Copia explícita en `clone this.name`, `clone dup(Item { value: 7 })`. |
| [`methods-interfaces/interfaces_enums.zr`](testdata/methods-interfaces/interfaces_enums.zr) | 8 | Copia explícita en `clone this.text`. |
| [`methods-interfaces/interfaces_storage.zr`](testdata/methods-interfaces/interfaces_storage.zr) | 3 | Copia explícita en `clone this.s`, `clone x`. |
| [`methods-interfaces/struct_methods.err.zr`](testdata/methods-interfaces/struct_methods.err.zr) | 19, 22 | Copia explícita en `clone j`, `clone k`. |
| [`methods-interfaces/struct_methods.zr`](testdata/methods-interfaces/struct_methods.zr) | 2, 4 | Copia explícita en `clone n`, `clone name`. |
| [`methods-interfaces/substructs_generic.zr`](testdata/methods-interfaces/substructs_generic.zr) | 3 | Copia explícita en `clone value`. |
| [`methods-interfaces/v0_batch14_interfaces.zr`](testdata/methods-interfaces/v0_batch14_interfaces.zr) | 21, 23 | Copia explícita en `clone elegir(a, Numero { n: 9 }, false)`, `clone identidad(b)`. |
| [`methods-interfaces/v0_interface_borrow.zr`](testdata/methods-interfaces/v0_interface_borrow.zr) | 11 | Copia explícita en `clone other[..]`. |
| [`methods-interfaces/v0_s07_blanket_conformity.err/model.zr`](testdata/methods-interfaces/v0_s07_blanket_conformity.err/model.zr) | 3 | Copia explícita en `clone this.name`. |
| [`methods-interfaces/v0_t6_interface_receivers.zr`](testdata/methods-interfaces/v0_t6_interface_receivers.zr) | 25 | Copia explícita en `clone z`. |
| [`modules/generic_modules/lib.zr`](testdata/modules/generic_modules/lib.zr) | 2 | Copia explícita en `clone v`. |
| [`modules/modules_groups/jobs.zr`](testdata/modules/modules_groups/jobs.zr) | 4, 7 | Copia explícita en `clone name`. |
| [`modules/modules_interfaces/facade.zr`](testdata/modules/modules_interfaces/facade.zr) | 4 | Copia explícita en `clone apply(Item { name: "local" })`. |
| [`modules/modules_interfaces/main.zr`](testdata/modules/modules_interfaces/main.zr) | 3 | Copia explícita en `clone i.name`. |
| [`modules/modules_interfaces/models.zr`](testdata/modules/modules_interfaces/models.zr) | 4 | Copia explícita en `clone this.name`. |
| [`modules/modules_jobs/jobs.zr`](testdata/modules/modules_jobs/jobs.zr) | 2 | Copia explícita en `clone name`. |
| [`modules/mutable_global/main.zr`](testdata/modules/mutable_global/main.zr) | Sin aviso de copia | Copia explícita en `clone etiqueta`. |
| [`modules/substruct_modules/model.zr`](testdata/modules/substruct_modules/model.zr) | 10, 14 | Copia explícita en `clone calle`. |
| [`optionals/batch3_optional.zr`](testdata/optionals/batch3_optional.zr) | 4, 5 | Se lee el escalar y se presta el campo opcional. Se copia r al construir los argumentos opcionales. |
| [`optionals/optional_combinations.err.zr`](testdata/optionals/optional_combinations.err.zr) | 2, 12 | Copia explícita en `clone name`, `clone j`. |
| [`optionals/optional_ownership.zr`](testdata/optionals/optional_ownership.zr) | Sin aviso de copia | Copia explícita en `clone content`. |
| [`optionals/optional_structs.zr`](testdata/optionals/optional_structs.zr) | 7, 8 | Copia explícita en `clone this.name`, `clone name`, `clone j.name`, `clone j.values`. |
| [`protocols/borrowed_yield.err.zr`](testdata/protocols/borrowed_yield.err.zr) | Sin aviso de copia | Copia explícita en `clone s`. |
| [`protocols/borrowed_yield.zr`](testdata/protocols/borrowed_yield.zr) | Sin aviso de copia | Copia explícita en `clone value`, `clone content`. |
| [`protocols/cursor_callbacks.zr`](testdata/protocols/cursor_callbacks.zr) | Sin aviso de copia | Copia explícita en `clone x`. |
| [`protocols/exits_generic_protocols.zr`](testdata/protocols/exits_generic_protocols.zr) | 5 | Copia explícita en `clone this.text`. |
| [`protocols/generic_iterators.zr`](testdata/protocols/generic_iterators.zr) | 10 | Se copia el contenido del iterador y el cursor prestado. El cursor local se mueve. |
| [`protocols/protocol_values.zr`](testdata/protocols/protocol_values.zr) | 5, 6, 7, 8, 9 | Copia explícita en `clone this.currency`. |
| [`protocols/sync_yield.err.zr`](testdata/protocols/sync_yield.err.zr) | Sin aviso de copia | Copia explícita en `clone owner`. |
| [`protocols/v0_batch14_iterators.zr`](testdata/protocols/v0_batch14_iterators.zr) | 9, 18, 19 | Copia explícita en `clone x`, `clone identidad(cursor)`, `clone identidad(Cursor { n: 6 })`. |
| [`protocols/wait_error_message.zr`](testdata/protocols/wait_error_message.zr) | Sin aviso de copia | Copia explícita en `clone this.msg[..]`. |
| [`structs/audit13_spread_space.zr`](testdata/structs/audit13_spread_space.zr) | 15 | Copia explícita en `clone vista(...fabricar())`. |
| [`structs/groups.err.zr`](testdata/structs/groups.err.zr) | 43, 47 | Copia explícita en `clone name`, `clone ys`. |
| [`structs/groups.zr`](testdata/structs/groups.zr) | 17 | Copia explícita en `clone name`. |
| [`structs/struct_expression_moves.err.zr`](testdata/structs/struct_expression_moves.err.zr) | 5, 7, 9 | Copia explícita en `clone a`, `clone b`, `clone c`. |
| [`structs/struct_fields.zr`](testdata/structs/struct_fields.zr) | 3, 5 | Copia explícita en `clone this.text`, `clone this.id`. |
| [`structs/struct_names.zr`](testdata/structs/struct_names.zr) | 4 | Copia explícita en `clone this.switch`. |
| [`structs/struct_params.zr`](testdata/structs/struct_params.zr) | 30 | Copia explícita en `clone s`. |
| [`structs/substructs.zr`](testdata/structs/substructs.zr) | 14 | Copia explícita en `clone calle`. |
| [`text/string_plain.zr`](testdata/text/string_plain.zr) | 8 | Copia explícita en `clone TEXT`. |
| [`variables/language_gaps.err.zr`](testdata/variables/language_gaps.err.zr) | 19 | El retorno de la vista local falla en s.trim(). |
