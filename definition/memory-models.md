# Modelos de memoria (superficie del lenguaje)

> **Decidido:** ver [`decisions.md`](./decisions.md#memoria-borrow--exclusive--value). Este archivo queda como contexto histórico.

Tres feels que se evaluaron.

Cada bloque muestra:
1. cómo se vería en **zerulean** (inventado)
2. el equivalente aproximado en **Rust** (lo que realmente significa)

Caso: un `Buffer`, llenarlo, mirarlo, y “resumirlo”.

---

## A — Ownership explícito (el programador pelea el borrow checker)

### zerulean

```zr
fun summarize(data: Buffer) -> Stats { ... }      // se queda con data
fun peek(data: &Buffer) -> u64 { ... }            // solo mira
fun fill(data: &mut Buffer, n: u64) { ... }       // presta y modifica

let buf = Buffer:new()
fill(&mut buf, 10)
let n = peek(&buf)
let s = summarize(buf)   // move: buf ya no se puede usar
// peek(&buf)            // error
```

### Rust (equivalente)

```rust
struct Buffer { /* ... */ }
struct Stats { /* ... */ }

fn summarize(data: Buffer) -> Stats { /* consume data */ todo!() }
fn peek(data: &Buffer) -> u64 { /* read-only borrow */ todo!() }
fn fill(data: &mut Buffer, n: u64) { /* mutable borrow */ todo!() }

fn main() {
    let mut buf = Buffer { /* ... */ };
    fill(&mut buf, 10);
    let n = peek(&buf);
    let s = summarize(buf); // move
    // let n2 = peek(&buf); // error[E0382]: borrow of moved value: `buf`
}
```

**Qué notas en Rust:** aparecen `&`, `&mut` y el move. El compilador te bloquea si reusas `buf` después de `summarize`.

---

## B — Dulce en zerulean; debajo el compilador “apaña” (p.ej. con `clone` o `Rc`)

En superficie no hay `&` ni move. Por debajo suele haber copia, clone, o contador de referencias.

### zerulean

```zr
fun summarize(data: Buffer) -> Stats { ... }
fun peek(data: Buffer) -> u64 { ... }
fun fill(data: Buffer, n: u64) { ... }

let buf = Buffer:new()
fill(buf, 10)
let n = peek(buf)
let s = summarize(buf)
peek(buf)   // sigue ok en la superficie
```

### Rust — variante B1: clonar siempre (simple, puede ser caro)

```rust
fn summarize(data: Buffer) -> Stats { todo!() }
fn peek(data: &Buffer) -> u64 { todo!() }
fn fill(data: &mut Buffer, n: u64) { todo!() }

fn main() {
    let mut buf = Buffer { /* ... */ };
    fill(&mut buf, 10);
    let n = peek(&buf);
    let s = summarize(buf.clone()); // zerulean ocultó el .clone()
    let n2 = peek(&buf);            // buf sigue vivo
}
```

### Rust — variante B2: `Rc` / shared ownership (compartir sin GC clásico)

```rust
use std::rc::Rc;
use std::cell::RefCell;

fn summarize(data: Rc<RefCell<Buffer>>) -> Stats { todo!() }
fn peek(data: Rc<RefCell<Buffer>>) -> u64 { todo!() }
fn fill(data: Rc<RefCell<Buffer>>, n: u64) {
    data.borrow_mut(); /* ... */
    todo!()
}

fn main() {
    let buf = Rc::new(RefCell::new(Buffer { /* ... */ }));
    fill(Rc::clone(&buf), 10);      // zerulean: fill(buf, 10)
    let n = peek(Rc::clone(&buf));  // zerulean: peek(buf)
    let s = summarize(Rc::clone(&buf));
    let n2 = peek(Rc::clone(&buf)); // sigue ok
}
```

**Qué notas en Rust:** el usuario de zerulean no escribe esto; el emit/compilador lo genera. Hay costo (`clone`) o `Rc` + `RefCell` (runtime checks).

---

## C — Dulce por defecto + escape `move` (híbrido)

### zerulean

```zr
let s = summarize(buf)       // dulce: clone/Rc por debajo
let s = summarize(move buf)  // explícito: transfieres ownership
// peek(buf)                 // error solo si usaste move
```

### Rust (equivalente aproximado)

```rust
fn summarize(data: Buffer) -> Stats { todo!() }
fn peek(data: &Buffer) -> u64 { todo!() }

fn main() {
    let buf = Buffer { /* ... */ };

    // camino dulce que zerulean podría emitir:
    let s1 = summarize(buf.clone());
    let n = peek(&buf);

    // camino `move` en zerulean:
    let s2 = summarize(buf); // move real
    // let n2 = peek(&buf);  // error: moved
}
```

**Qué notas en Rust:** la mayoría del tiempo zerulean emite `.clone()` / `Rc`; `move` enseña el diente de ownership solo cuando tú lo pides.

---

## Resumen rápido

| | En zerulean ves | En Rust suele ser |
|--|--|--|
| **A** | `&`, `&mut`, moves | Rust “tal cual” |
| **B** | solo valores | `.clone()` o `Rc`/`Arc` escondidos |
| **C** | dulce + `move` opcional | mezcla de B y A |

## Decisión

- [ ] A
- [ ] B
- [ ] C
- [ ] otra (anotar abajo)
