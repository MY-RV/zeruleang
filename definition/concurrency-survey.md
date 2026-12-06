# Concurrencia en otros lenguajes (para decidir)

Aún no decidido para `zerulean`. sugarlang hacía Go: `go` / `chan` / `select`.

## Resumen

| Lenguaje | Modelo | Lo que escribe el usuario | Notas |
|--|--|--|--|
| **Go** | CSP: goroutines + channels | `go`, `chan`, `select` | Simple; GC; shared memory también existe |
| **Rust** | threads / async + `Send`/`Sync` | `thread::spawn`, `async`/`await`, `Mutex`, channels | Sin GC; el tipo sistema policiéa sharing |
| **Java** | threads + futures / virtual threads | `Thread`, `Executor`, `synchronized`, nowadays virtual threads | Runtime pesado; GC |
| **C#** | async/await + tasks | `async`/`await`, `Task`, a veces channels | Muy ergonómico; GC |
| **JS/TS** | event loop + promises | `async`/`await`, microtasks; Worker para CPU | Un hilo por default; no CSP nativo |
| **Python** | asyncio / threads / multiprocessing | `async`/`await`, `threading`, `multiprocessing` | GIL limita threads CPU |
| **Erlang/Elixir** | actores | procesos livianos + mailbox | Fault tolerance first; VM propia |
| **Swift** | structured concurrency | `Task`, `async`/`await`, actors | El scope cancela hijos |
| **Zig** | manual / pools | threads, a veces event loops vía libs | Sin runtime mágico |
| **Nim** | async + threads | `async`, channels en std | Compila a C |

## Familias (cómo pensarlos)

### 1) CSP — Go / sugarlang
“Lanza trabajo barato + habla por canales.”

```go
go worker(ch)
v := <-ch
select { case v := <-ch: ... }
```

- Pros: modelo mental claro; pocos conceptos.
- Contras: suele ir con GC; data races posibles si compartes memoria a mano.

### 2) Async/await — JS, C#, Python, Swift, Rust async
“El hilo no se bloquea; el await suspende la tarea.”

```ts
const data = await fetch(url)
```

- Pros: joy user feliz para I/O.
- Contras: no es paralelismo CPU por sí solo; “colored functions” (async se contagia).

### 3) Threads + locks — Java clásico, Rust `std::thread`
“Hilos OS + Mutex/RwLock.”

- Pros: control, mapea a hardware.
- Contras: fácil de torturar sin tipado fuerte (Rust ayuda; Go/Java menos).

### 4) Actores — Erlang, Elixir, Swift actors
“Cada actor tiene estado privado; solo mensajes.”

- Pros: aislamiento; supervisión.
- Contras: otro runtime/modelo; debugging distinto.

### 5) Structured concurrency — Swift, nursery en Trio, scopes modernos
“Si el scope muere, mueren las tareas hijas.”

- Pros: menos fugas de tareas.
- Contras: hay que diseñar el lenguaje alrededor de eso.

## Si el target es Rust

Opciones típicas de *lenguaje sugar* encima:

| Enfoque en zerulean | Emite / apoya en Rust | Feel |
|--|--|--|
| Nada en v0 | el usuario usa Rust/crates debajo | mínimo |
| Solo `async`/`await` | `async fn` + runtime (tokio…) | I/O joy |
| Go-like `go`/`chan` | threads o tasks + channels | familiar sugarlang |
| Actores | crate tipo actix / homemade | más lejos de sugarlang |

## Pregunta abierta

- [ ] v0 sin concurrencia (dejarla al backend Rust)
- [ ] async/await en el lenguaje
- [ ] go/chan/select (sugarlang)
- [ ] actores / structured
- [ ] otra
