# Concurrencia — casos y consumos (borrador de feel)

Sintaxis inventada de `zerulean`. No es spec cerrada.  
Núcleo ilustrado: `Task<T>`, `Chan<T>`, `fire`, `await`, y un `Stream<T>` mínimo.

Tipado estático + inferencia: las anotaciones aparecen cuando ayudan.

---

## 0. Piezas

| Pieza | Idea | One-shot / muchos |
|--|--|--|
| `Task<T>` | resultado futuro | 1 |
| `Chan<T>` | tubería caliente tipada | 0..N |
| `Stream<T>` | secuencia async (iter) | 0..N |
| `fire { }` | lanza y no esperas | efecto |
| `await` | espera un `Task` o un recv one-shot | — |

---

## 1. One-shot — Promise / Task

### Producción

```zr
fun loadUser(id: i32): Task<User> {
  // I/O suspendible; no es un hilo por llamada
  return fetchUser(id)
}
```

### Consumo

```zr
let user = await loadUser(1)
print(user.name)

// o componer
let name = await loadUser(1).map(u => u.name)  // opcional después
```

### Errores (estilo sugarlang, no Result)

```zr
fun loadUser(id: i32): (Task<User>, error) { ... }

let (t, err) = loadUser(1)
if err != nil { return err }
let user = await t
```

*Nota: la forma exacta Task vs `(T, error)` async está abierta; el feel es one-shot tipado.*

---

## 2. Fire-and-forget **sin** comunicación

```zr
fire {
  writeLog("boot")
}
// sigue el caller; nadie recibe nada
```

Útil para side effects. Si necesitas respuesta → canal o Task.

---

## 3. Fire + `Chan` — el fuego habla

### Producción / wiring

```zr
let ch: Chan<i32> = Chan()

fire {
  ch.send(1)
  ch.send(2)
  ch.close()
}
```

### Consumo A — un valor

```zr
let x = await ch.recv()   // Task<i32> o recv awaitable
print(x)
```

### Consumo B — drenar hasta close

```zr
for await v in ch {
  print(v)
}
```

### Consumo C — varios consumidores (fan-out) *si el Chan lo permite*

```zr
// diseño abierto: broadcast vs competir por mensajes
fire { for await v in ch { print("a", v) } }
fire { for await v in ch { print("b", v) } }
```

---

## 4. Request/response por canal (worker)

### Setup

```zr
struct Req { id: i32, reply: Chan<string> }

let inbox: Chan<Req> = Chan()

fire {
  for await req in inbox {
    req.reply.send("ok:" + req.id.toString())
    req.reply.close()
  }
}
```

### Consumo (caller)

```zr
let reply: Chan<string> = Chan()
inbox.send(Req { id: 7, reply: reply })
let msg = await reply.recv()
print(msg)  // "ok:7"
```

---

## 5. `Stream` — secuencia tipada (Rx ligero / Flow-ish)

Frío: cada consumo arranca la producción.

### Producción

```zr
fun ticks(ms: i32): Stream<i32> {
  return stream {
    var i: i32 = 0
    while true {
      emit(i)
      i = i + 1
      sleep(ms)
    }
  }
}
```

### Consumo

```zr
for await n in ticks(100) {
  print(n)
  if n >= 3 { break }
}
```

### Transform (operators después, no núcleo obligatorio)

```zr
for await n in ticks(100).map(x => x * 2).filter(x => x > 2) {
  print(n)
}
```

---

## 6. Stream caliente vs Chan

| | `Chan<T>` | `Stream<T>` frío |
|--|--|--|
| Push desde `fire` | natural | hay que “connect” / hot wrapper |
| Varios `for await` | compiten o broadcast (decidir) | cada uno re-ejecuta el productor |
| Uso típico | mailbox, workers | pipeline de datos / generators async |

Hot stream (si se agrega):

```zr
let hot: Stream<i32> = Chan<i32>().toStream()  // borrador
fire { hot /* via chan */ }
```

---

## 7. Joy path vs verbose

### Joy — I/O one-shot

```zr
let user = await loadUser(1)
```

### Joy — lanzar trabajo con respuesta

```zr
let ch = Chan<string>()
fire { ch.send(heavyWork()) }
let result = await ch.recv()
```

### Verbose — tipos explícitos

```zr
let ch: Chan<User> = Chan()
let t: Task<User> = loadUser(1)
let u: User = await t
```

---

## 8. Casos que **no** resolvemos aquí (después)

- `select` / race entre varios canales
- cancelación structured (`nursery` / scope)
- backpressure fina
- Rx completo (schedulers, marble, 40 ops)
- threads OS expuestos
- `go` keyword estilo Go

---

## 9. Checklist de decisión

- [ ] `Task<T>` + `await` en v0
- [ ] `Chan<T>` + `send` / `recv` / `close` en v0
- [ ] `fire { }` en v0
- [ ] `Stream<T>` + `for await` en v0 o después
- [ ] operators (`map`/`filter`) lib vs núcleo
- [ ] errores async: `(T, error)` vs Task que carga error sugarlang
