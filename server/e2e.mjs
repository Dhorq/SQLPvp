// Satu pertandingan penuh lewat WebSocket. Jalankan server dulu, lalu: node e2e.mjs [url]
import assert from 'node:assert/strict'
import { readFileSync, readdirSync } from 'node:fs'

const url = process.argv[2] ?? 'ws://localhost:3000/ws'
const dir = new URL('./src/questions/', import.meta.url)
const source = readdirSync(dir).map((f) => readFileSync(new URL(f, dir), 'utf8')).join('\n')
const answers = Object.fromEntries(
  [...source.matchAll(/title: "(.*?)",[\s\S]*?answer: "(.*?)",\r?\n/g)].map((m) => [m[1], m[2]]),
)

async function client() {
  const ws = new WebSocket(url)
  const inbox = []
  let wake = () => {}
  ws.onmessage = (e) => (inbox.push(JSON.parse(e.data)), wake())
  await new Promise((ok, fail) => ((ws.onopen = ok), (ws.onerror = fail)))
  return {
    ws,
    send: (msg) => ws.send(JSON.stringify(msg)),
    async until(test, ms = 15000) {
      const end = Date.now() + ms
      while (Date.now() < end) {
        while (inbox.length) {
          const msg = inbox.shift()
          if (test(msg)) return msg
        }
        await new Promise((ok) => ((wake = ok), setTimeout(ok, 200)))
      }
      throw new Error(`Tidak ada pesan yang cocok: ${test}`)
    },
  }
}
/** Isi asli setiap bagian kosong, dicocokkan dari query jawaban. */
function blanksOf(q) {
  const escape = (t) => t.replace(/[.*+?^${}()|[\]\\]/g, '\\$&').replace(/\s+/g, '\\s+')
  const pattern = q.puzzle.parts.map((p) => (typeof p === 'string' ? escape(p) : '(.+?)')).join('')
  return answers[q.question.title].match(new RegExp(`^${pattern}$`)).slice(1)
}

/** Mengirim jawaban benar: mengisi bagian kosong, atau menulis query penuh. */
function solve(player, st) {
  if (st.puzzle) blanksOf(st).forEach((text, blank) => player.send({ type: 'fill', blank, text }))
  player.send({ type: 'submit', sql: answers[st.question.title] })
}

const state = (status, round) => (m) => m.type === 'state' && m.status === status && (!round || m.round === round)
const type = (t) => (m) => m.type === t

const a = await client()
a.send({ type: 'join', code: 'ZZZZZ', name: 'A' })
assert.match((await a.until(type('error'))).message, /not found/)
a.send({ type: 'create', name: 'Ridho' })
const { code } = await a.until(type('joined'))
a.send({ type: 'start' })
assert.match((await a.until(type('error'))).message, /at least one more/)

let b = await client()
b.send({ type: 'join', code, name: 'ridho' })
assert.match((await b.until(type('error'))).message, /already uses/)
b.send({ type: 'join', code: code.toLowerCase(), name: 'Bima' })
const { token } = await b.until(type('joined'))
const others = []
for (const name of ['Citra', 'Dewa', 'Eka']) {
  const p = await client()
  p.send({ type: 'join', code, name })
  await p.until(type('joined'))
  others.push(p)
}
const late = await client()
late.send({ type: 'join', code, name: 'Fajar' })
assert.match((await late.until(type('error'))).message, /full/)
// Sisakan 3 pemain: di bawah 4 pemain, soal isian tidak pernah jadi ronde tim.
for (let i = 0; i < 2; i++) others.pop().send({ type: 'leave' })
for (const n of [5, 3]) await a.until((m) => m.type === 'state' && m.players.length === n)

a.send({ type: 'start' })
let puzzles = 0
for (let round = 1; round <= 6; round++) {
  const [sa, sb] = await Promise.all([a.until(state('playing', round)), b.until(state('playing', round))])
  assert.equal(sa.result, null, 'jawaban bocor saat ronde berjalan')
  assert.ok(!JSON.stringify(sa).includes(token), 'token lawan bocor')

  if (round === 1) {
    b.send({ type: 'submit', sql: 'DROP TABLE products' })
    if (sb.puzzle) assert.match((await b.until(type('error'))).message, /every blank/)
    else assert.equal((await b.until(type('verdict'))).verdict.correct, false)
    // Koneksi putus lalu kembali di tengah ronde.
    b.ws.close()
    await a.until((m) => m.type === 'state' && !m.players[1].online)
    b = await client()
    b.send({ type: 'rejoin', code, token })
    assert.equal((await b.until(state('playing', 1))).you, 1)
    // Satu pemain keluar: pertandingan lanjut, dan tempatnya tidak bisa diisi di tengah jalan.
    others.pop().send({ type: 'leave' })
    assert.equal((await a.until((m) => m.type === 'state' && m.players.length === 2)).status, 'playing')
    late.send({ type: 'join', code, name: 'Fajar' })
    assert.match((await late.until(type('error'))).message, /already started/)
  }

  // Ridho menang ronde ganjil, Bima ronde genap.
  const winner = round % 2 ? a : b
  puzzles += sa.puzzle ? 1 : 0
  assert.equal(sa.teams, false)
  solve(winner, winner === a ? sa : sb)
  assert.ok((await winner.until(type('verdict'))).verdict.correct, sa.question.title)
  const over = await a.until(state('break', round))
  assert.equal(over.result.winner, round % 2 ? 'Ridho' : 'Bima')
  console.log(`solo ${round} ok (${sa.puzzle ? 'isian' : 'penuh'}): ${sa.question.database}, ${sa.question.title}`)
}
assert.ok(puzzles >= 2 && puzzles <= 4, `${puzzles} ronde isian`)
const end = await a.until(state('finished'))
assert.deepEqual(end.players.map((p) => p.score), [3, 3])

b.send({ type: 'start' })
assert.deepEqual((await a.until(state('playing', 1))).players.map((p) => p.score), [0, 0])
b.send({ type: 'leave' })
assert.equal((await a.until(state('lobby'))).players.length, 1)
console.log('Solo lolos')
process.exit(0)
