import { useEffect, useMemo, useRef, useState } from 'react'
import { SQLite, sql as sqlLang } from '@codemirror/lang-sql'
import CodeMirror, { EditorView, Prec, keymap } from '@uiw/react-codemirror'
import { motion } from 'motion/react'
import { DataTable } from '@/components/DataTable'
import { Puzzle } from '@/components/Puzzle'
import { SqlCode } from '@/components/SqlCode'
import { Button } from '@/components/ui/button'
import { editorTheme } from '@/editor'
import { cn } from '@/lib/utils'
import { playerColor, sideColor, teamMembers, youFirst, yourTeamFirst } from '@/players'
import type { Game, Verdict } from '@/useGame'

const EASE = [0.22, 1, 0.36, 1] as const

function useSecondsLeft(endsAt: number) {
  const [now, setNow] = useState(Date.now)
  useEffect(() => {
    const id = setInterval(() => setNow(Date.now()), 250)
    return () => clearInterval(id)
  }, [])
  return Math.max(0, Math.ceil((endsAt - now) / 1000))
}

function Score({ score, name, note, color }: { score: number | string; name: string; note: string; color: string }) {
  return (
    <li className="flex min-w-0 flex-col gap-x-3 px-3 py-2 sm:flex-row sm:items-center sm:px-5 sm:py-3">
      <motion.span
        key={score}
        initial={{ opacity: 0, y: 8 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.3, ease: EASE }}
        style={{ color }}
        className="font-mono text-3xl font-medium tabular-nums sm:text-5xl"
      >
        {score}
      </motion.span>
      <div className="min-w-0">
        <p className="truncate text-sm font-medium sm:text-base">{name}</p>
        <p className="truncate text-xs text-muted-foreground">{note}</p>
      </div>
    </li>
  )
}

function Scores({ game }: { game: Game }) {
  const { teams, players, puzzle, fills } = game
  const filled = (side: number) => `${fills!.filled[side]} of ${puzzle!.blanks.length} filled`
  if (teams) {
    // Poin tetap milik masing-masing pemain, jadi angka besarnya kemajuan mengisi.
    return yourTeamFirst(game).map((side) => (
      <Score
        key={side}
        score={`${fills!.filled[side]}/${puzzle!.blanks.length}`}
        name={side === players[game.you].side ? 'Your team' : 'Rival team'}
        note={teamMembers(game, side)
          .map((i) => `${players[i].name} ${players[i].score}`)
          .join(', ')}
        color={sideColor(game, side)}
      />
    ))
  }
  return youFirst(game).map((i) => {
    const p = players[i]
    const tries = `${p.attempts} ${p.attempts === 1 ? 'try' : 'tries'}`
    return (
      <Score
        key={p.name}
        score={p.score}
        name={p.name}
        note={!p.online ? 'Offline' : puzzle ? filled(p.side) : tries}
        color={playerColor(game, i)}
      />
    )
  })
}

function Scoreboard({ game, onLeave }: { game: Game; onLeave: () => void }) {
  const left = useSecondsLeft(game.endsAt)
  const playing = game.status === 'playing'
  const urgent = playing && left <= 20
  return (
    <header>
      <div className="flex flex-col sm:flex-row">
        <div
          role="timer"
          aria-label={playing ? 'Time left' : 'Next level'}
          className={cn(
            'flex items-center justify-center border-b py-2 font-mono text-2xl font-medium tabular-nums sm:w-44 sm:shrink-0 sm:border-r sm:border-b-0 sm:text-4xl',
            urgent && 'text-clock',
          )}
        >
          {playing ? `${Math.floor(left / 60)}:${String(left % 60).padStart(2, '0')}` : left}
        </div>
        <ul aria-label="Scores" className="grid min-w-0 flex-1 auto-cols-fr grid-flow-col divide-x">
          <Scores game={game} />
        </ul>
      </div>
      <div className="h-0.5 bg-raised">
        <div
          className={cn('h-full origin-left transition-transform duration-300 ease-linear', urgent ? 'bg-clock' : 'bg-foreground')}
          style={{ transform: `scaleX(${playing ? Math.min(1, left / game.question!.seconds) : 0})` }}
        />
      </div>
      <div className="flex h-11 items-center justify-between border-b px-4 text-sm sm:px-6">
        <div className="flex items-center gap-3">
          <span className="text-muted-foreground">
            Level {game.round} of {game.rounds}
          </span>
          <span aria-hidden className="flex gap-1">
            {Array.from({ length: game.rounds }, (_, i) => (
              <span key={i} className={cn('h-1 w-5 rounded-full', i < game.round ? 'bg-foreground' : 'bg-raised')} />
            ))}
          </span>
        </div>
        <Button variant="ghost" size="sm" onClick={() => confirm('Leave the match?') && onLeave()}>
          Leave
        </Button>
      </div>
    </header>
  )
}

function RoundResult({ game }: { game: Game }) {
  const { winner, side, sql, answer } = game.result!
  const mine = side === game.players[game.you].side
  const color = game.teams ? sideColor(game, side ?? -1) : playerColor(game, game.players.findIndex((p) => p.name === winner))
  const bare = (s: string) => s.replace(/[\s;]+/g, ' ').trim().toLowerCase()
  return (
    <motion.div
      role="status"
      initial={{ opacity: 0, y: 8 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.3, ease: EASE }}
      className="overflow-hidden rounded-xl border bg-card"
    >
      <p
        style={winner ? { backgroundColor: color } : undefined}
        className={cn('px-5 py-4 text-2xl font-medium tracking-tight', winner ? 'text-ink' : 'bg-raised')}
      >
        {!winner ? 'Time is up, no point' : mine ? (game.teams ? 'Point to everyone on your team' : 'Your point') : `Point to ${winner}`}
      </p>
      <div className="divide-y">
        {sql && <Answer title="Winning query" code={sql} />}
        {(!sql || bare(sql) !== bare(answer)) && <Answer title="Sample answer" code={answer} />}
      </div>
    </motion.div>
  )
}

function Answer({ title, code }: { title: string; code: string }) {
  return (
    <div className="px-5 py-4">
      <p className="mb-2 text-sm text-muted-foreground">{title}</p>
      <SqlCode code={code} />
    </div>
  )
}

type Props = {
  game: Game
  verdict: Verdict | null
  error: string | null
  pending: boolean
  onSubmit: (sql: string) => void
  onFill: (blank: number, text: string) => void
  onLeave: () => void
}

export function Arena({ game, verdict, error, pending, onSubmit, onFill, onLeave }: Props) {
  const [sql, setSql] = useState('')
  const [tab, setTab] = useState(0)
  const question = game.question!
  // Arena dipasang ulang tiap level, jadi cukup dibaca sekali. Editor tidak perlu disusun ulang tiap pesan server.
  const [tables] = useState(question.tables)
  const playing = game.status === 'playing'

  const missing = game.puzzle ? game.fills!.values.filter((v) => !v.trim()).length : 0
  const complete = game.puzzle ? missing === 0 : sql.trim() !== ''

  function submit() {
    if (playing && !pending && complete) onSubmit(game.puzzle ? '' : sql)
  }
  // Keymap dibuat sekali, jadi ia membaca submit terbaru lewat ref.
  const latest = useRef(submit)
  useEffect(() => {
    latest.current = submit
  })

  const extensions = useMemo(
    () => [
      sqlLang({
        dialect: SQLite,
        upperCaseKeywords: true,
        schema: Object.fromEntries(tables.map((t) => [t.name, t.columns])),
      }),
      EditorView.lineWrapping,
      EditorView.contentAttributes.of({ 'aria-label': 'SQL editor' }),
      editorTheme,
      Prec.highest(keymap.of([{ key: 'Mod-Enter', run: () => (latest.current(), true) }])),
    ],
    [tables],
  )

  // Di HP: soal, editor, lalu database. Di desktop: soal dan database di kiri, editor di kanan.
  return (
    <div className="flex min-h-dvh flex-col lg:h-dvh">
      <Scoreboard game={game} onLeave={onLeave} />
      <main className="grid min-h-0 flex-1 lg:grid-cols-[minmax(360px,2fr)_3fr] lg:grid-rows-2">
        <section className="min-w-0 p-4 sm:p-6 lg:overflow-y-auto lg:border-r">
          <p className="text-sm text-muted-foreground">
            {question.seconds / 60} min, {game.teams ? 'team round, fill in the blanks together' : game.puzzle ? 'fill in the blanks' : 'write the query'}, {question.ordered ? 'row order matters' : 'any row order'}
          </p>
          <h1 className="mt-1 text-2xl font-medium tracking-tight sm:text-3xl">{question.title}</h1>
          <p className="mt-2 max-w-prose leading-6">{question.prompt}</p>
          <h2 className="mt-6 mb-2 text-sm text-muted-foreground">Expected result</h2>
          <DataTable table={question.expected} label="Expected result" />
        </section>

        <section className="flex min-w-0 flex-col border-t lg:col-start-2 lg:row-span-2 lg:row-start-1 lg:min-h-0 lg:border-t-0">
          <div className={cn('bg-card lg:h-auto lg:min-h-0 lg:flex-1', game.puzzle ? 'min-h-40' : 'h-56')}>
            {game.puzzle ? (
              <Puzzle game={game} playing={playing} onFill={onFill} onSubmit={submit} />
            ) : (
              <CodeMirror
                value={sql}
                onChange={setSql}
                extensions={extensions}
                theme="none"
                editable={playing}
                autoFocus
                height="100%"
                className="h-full"
                placeholder="SELECT ..."
              />
            )}
          </div>
          <div className="flex items-center gap-4 border-y px-4 py-3 sm:px-6">
            <Button onClick={submit} disabled={!playing || pending || !complete} className="h-10 px-5">
              {pending ? 'Checking' : 'Submit query'}
            </Button>
            <span className="hidden items-center gap-1 sm:flex">
              {(game.puzzle ? ['Enter'] : ['Ctrl', 'Enter']).map((k) => (
                <kbd key={k} className="rounded border bg-raised px-1.5 py-0.5 font-mono text-xs text-muted-foreground">
                  {k}
                </kbd>
              ))}
            </span>
            {playing && missing > 0 && (
              <span className="text-sm text-muted-foreground">
                {missing} {missing === 1 ? 'blank' : 'blanks'} left
              </span>
            )}
          </div>
          <div aria-live="polite" className="space-y-4 p-4 sm:p-6 lg:h-[46%] lg:overflow-y-auto">
            {game.result && <RoundResult game={game} />}
            {error && <p className="text-destructive">{error}</p>}
            {verdict && (
              <>
                <p className={verdict.correct ? 'text-success' : 'text-destructive'}>{verdict.message}</p>
                {verdict.output && <DataTable table={verdict.output} label="Your result" />}
              </>
            )}
            {!game.result && !error && !verdict && (
              <p className="text-sm text-muted-foreground">Your result shows up here</p>
            )}
          </div>
        </section>

        <section className="min-w-0 border-t p-4 sm:p-6 lg:overflow-y-auto lg:border-r">
          <h2 className="text-sm text-muted-foreground">{question.database} database</h2>
          <div className="my-3 flex flex-wrap gap-1">
            {tables.map((t, i) => (
              <Button
                key={t.name}
                size="sm"
                variant={i === tab ? 'secondary' : 'ghost'}
                aria-pressed={i === tab}
                onClick={() => setTab(i)}
                className={cn('font-mono font-normal', i === tab ? 'border-input' : 'text-muted-foreground')}
              >
                {t.name}
              </Button>
            ))}
          </div>
          {tables[tab] && <DataTable table={tables[tab]} label={`Contents of ${tables[tab].name}`} />}
        </section>
      </main>
    </div>
  )
}
