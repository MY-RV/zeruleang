// muestra.js: lo mismo que muestra.zr, en JS, para comparar cómo pinta el editor.
/* comentario
   de bloque */

import { Topic } from "./sync.js"

const Priority = Object.freeze({ Low: 0, Normal: 1, High: 2 })

class Job {
  /** @type {number} */ id      // fijo
  name                          // mutable
  retries = undefined           // opcional
  tags = []
  priority = Priority.Normal

  constructor(id, name) {
    this.id = id
    this.name = name
  }

  static new(id, name) {
    return new Job(id, name)
  }

  describe() {
    return `#${this.id} ${this.name} (${this.tags.length} tags)`
  }

  retry() {
    if (this.retries == null || this.retries < 1) { return false }
    this.retries = this.retries - 1
    return true
  }
}

function find(xs, name) {
  for (const j of xs) {
    if (j.name === name) { return [j, null] }
  }
  return [null, new Error(`no existe: ${name}`)]
}

async function main() {
  const jobs = [Job.new(1, "build"), Job.new(2, "test")]
  const limit = 3
  let ratio = 0.75
  let big = 1_000_000n

  rows: for (const [i, job] of jobs.entries()) {
    for (let c = 0; c <= limit; c++) {
      if (c === 2) { continue rows }
      if (i > 5) { break rows }
      process.stdout.write(`${i}:${c} `)
    }
  }
  console.log()

  const [j, err] = find(jobs, "build")
  if (err !== null) {
    console.error(`falló: ${err.message}`)
    return
  }
  j.retry()
  const copia = structuredClone(j)
  const nivel = ratio > 0.5 ? "alto" : "bajo"
  console.log(`${copia.name} ${nivel} ${big} {llaves} \n fin`, /^\d+$/.test("42"))

  switch (j.priority) {
    case Priority.High: console.log("urgente"); break
    default: console.log("normal")
  }
}

main()
