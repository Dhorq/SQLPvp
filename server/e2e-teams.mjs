// Satu pertandingan berlima, soal isiannya otomatis 3 lawan 2, lewat WebSocket. Jalankan server dulu, lalu: node e2e-teams.mjs [url]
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

const state = (status, round) => (m) => m.type === 'state' && m.status === status && (!round || m.round === round)
const type = (t) => (m) => m.type === t

const names = ['Ridho', 'Bima', 'Citra', 'Dewa', 'Eka']
const all = []
let code
for (const name of names) {
  const p = await client()
  p.name = name
  p.send(code ? { type: 'join', code, name } : { type: 'create', name })
  code = (await p.until(type('joined'))).code
  all.push(p)
}
all[0].send({ type: 'start' })

const scores = Object.fromEntries(names.map((n) => [n, 0]))
let puzzles = 0
for (let round = 1; round <= 6; round++) {
  const states = await Promise.all(all.map((p) => p.until(state('playing', round), 20000)))
  states.forEach((st, i) => (all[i].side = st.players[st.you].side))
  assert.ok(states.every((st) => st.teams === !!st.puzzle), 'tim hanya di soal isian')
  const teams = [...new Set(all.map((p) => p.side))].map((side) => all.filter((p) => p.side === side))
  assert.deepEqual(teams.map((t) => t.length).sort(), states[0].puzzle ? [2, 3] : [1, 1, 1, 1, 1])
  const team = teams[round % 2]
  const rival = teams[1 - (round % 2)][0]
  const st = states[all.indexOf(team[0])]

  if (st.puzzle) {
    puzzles++
    const texts = blanksOf(st)
    const mine = team.map((p) => states[all.indexOf(p)].puzzle.blanks.map((b) => b.mine))
    assert.ok(mine.every((m) => m.some(Boolean)), 'setiap anggota kebagian')
    texts.forEach((_, b) => assert.equal(mine.filter((m) => m[b]).length, 1, 'satu pemegang per bagian'))

    // Bagian teman tidak bisa diisi, dan belum lengkap berarti belum bisa submit.
    team[0].send({ type: 'fill', blank: mine[1].indexOf(true), text: 'x' })
    assert.match((await team[0].until(type('error'))).message, /teammate/)
    const fillAll = (p, i) => texts.forEach((text, blank) => mine[i][blank] && p.send({ type: 'fill', blank, text }))
    team.slice(0, -1).forEach(fillAll)
    team[0].send({ type: 'submit' })
    assert.match((await team[0].until(type('error'))).message, /every blank/)

    fillAll(team.at(-1), team.length - 1)
    // Server membatasi satu submit per 500 ms.
    await new Promise((ok) => setTimeout(ok, 600))
    const full = (m) => m.type === 'fills' && m.fills.filled[team[0].side] === texts.length
    assert.deepEqual((await team[0].until(full)).fills.values, texts)
    assert.ok((await rival.until(full)).fills.values.every((v) => v === ''), 'isian bocor ke lawan')
    team[0].send({ type: 'submit' })
    assert.ok((await team.at(-1).until(type('verdict'))).verdict.correct, 'teman setim ikut melihat hasil')
  } else {
    team.at(-1).send({ type: 'submit', sql: answers[st.question.title] })
  }
  for (const p of team) scores[p.name]++
  const over = await rival.until(state('break', round))
  assert.equal(over.result.side, team[0].side)
  assert.deepEqual(Object.fromEntries(over.players.map((p) => [p.name, p.score])), scores)
  console.log(`tim ${round} ok (${st.puzzle ? 'isian' : 'penuh'}): ${st.question.title}`)
}
assert.ok(puzzles >= 2 && puzzles <= 4)
await all[0].until(state('finished'), 20000)
all[0].send({ type: 'lobby' })
await all[1].until(state('lobby'))

// Pemegang bagian keluar di tengah ronde: teman setimnya boleh mengisi.
for (let tries = 0; ; tries++) {
  assert.ok(tries < 40, 'ronde pertama tidak pernah isian')
  all[0].send({ type: 'start' })
  // Hanya pesan pemain pertama yang pasti baru, yang lain bisa menyimpan sisa ronde sebelumnya.
  const now = await all[0].until(state('playing', 1))
  const sideOf = (p) => now.players.find((x) => x.name === p.name).side
  if (!now.puzzle) {
    // Yang lain keluar supaya kembali ke lobby, lalu coba lagi.
    const others = all.slice(1)
    for (const p of others) p.send({ type: 'leave' })
    await all[0].until(state('lobby'))
    for (const p of others) {
      p.send({ type: 'join', code, name: p.name })
      await p.until(type('joined'))
    }
    continue
  }
  const mate = all.find((p) => p !== all[0] && sideOf(p) === sideOf(all[0]))
  mate.ws.close()
  await all[0].until((m) => m.type === 'state' && m.puzzle?.blanks.some((b) => !b.mine && b.editable))
  break
}
console.log('Tim lolos')
process.exit(0)
