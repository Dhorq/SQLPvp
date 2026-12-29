import { motion } from 'motion/react'
import { Button } from '@/components/ui/button'
import { cn } from '@/lib/utils'
import { playerColor, youFirst } from '@/players'
import type { Game } from '@/useGame'

type Props = { game: Game; busy: boolean; onRematch: () => void; onLobby: () => void; onLeave: () => void }

function ranking(game: Game) {
  return youFirst(game)
    .map((i) => ({
      name: game.players[i].name,
      score: game.players[i].score,
      color: playerColor(game, i),
      mine: i === game.you,
    }))
    .sort((a, b) => b.score - a.score)
}

export function Finish({ game, busy, onRematch, onLobby, onLeave }: Props) {
  const entries = ranking(game)
  const best = entries[0].score
  const winners = entries.filter((e) => e.score === best)
  const ready = game.players.filter((p) => p.online).length >= 2
  return (
    <main className="mx-auto flex min-h-dvh max-w-5xl flex-col justify-center gap-8 px-5 py-12">
      <h1 className="text-4xl font-medium tracking-tight break-words sm:text-6xl">
        {winners.length > 1 ? 'Draw' : winners[0].mine ? 'You win' : `${winners[0].name} wins`}
      </h1>
      <motion.ol
        initial={{ opacity: 0, y: 12 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.4, ease: [0.22, 1, 0.36, 1] }}
        className="grid divide-y overflow-hidden rounded-2xl border bg-card sm:auto-cols-fr sm:grid-flow-col sm:divide-x sm:divide-y-0"
      >
        {entries.map((e) => {
          const won = e.score === best && best > 0
          return (
            <li
              key={e.name}
              style={won ? { backgroundColor: e.color } : { color: e.color }}
              className={cn('flex min-w-0 items-center justify-between gap-4 px-5 py-4 sm:block sm:p-6', won && 'text-ink')}
            >
              <p className="truncate text-lg font-medium">{e.name}</p>
              <p className="font-mono text-5xl leading-none font-medium tabular-nums sm:mt-8 sm:text-[128px]">{e.score}</p>
            </li>
          )
        })}
      </motion.ol>
      <div className="flex flex-wrap gap-3">
        <Button onClick={onRematch} disabled={busy || !ready} className="h-12 px-6 text-base sm:px-8">
          {ready ? 'Play again' : 'Waiting for players'}
        </Button>
        <Button variant="outline" onClick={onLobby} className="h-12 px-4 sm:px-5">
          Back to room
        </Button>
        <Button variant="ghost" onClick={onLeave} className="h-12 px-3 sm:px-5">
          Leave
        </Button>
      </div>
    </main>
  )
}
