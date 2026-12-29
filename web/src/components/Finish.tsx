import { motion } from 'motion/react'
import { Button } from '@/components/ui/button'
import { cn } from '@/lib/utils'
import { playerColor, youFirst } from '@/players'
import type { Game } from '@/useGame'

type Props = { game: Game; busy: boolean; onRematch: () => void; onLeave: () => void }

export function Finish({ game, busy, onRematch, onLeave }: Props) {
  const { players, you } = game
  const best = Math.max(...players.map((p) => p.score))
  const winners = players.filter((p) => p.score === best)
  const ranking = youFirst(game).sort((a, b) => players[b].score - players[a].score)
  const ready = players.filter((p) => p.online).length >= 2
  return (
    <main className="mx-auto flex min-h-dvh max-w-5xl flex-col justify-center gap-8 px-5 py-12">
      <h1 className="text-4xl font-medium tracking-tight break-words sm:text-6xl">
        {winners.length > 1 ? 'Draw' : winners[0] === players[you] ? 'You win' : `${winners[0].name} wins`}
      </h1>
      <motion.ol
        initial={{ opacity: 0, y: 12 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.4, ease: [0.22, 1, 0.36, 1] }}
        className="grid divide-y overflow-hidden rounded-2xl border bg-card sm:auto-cols-fr sm:grid-flow-col sm:divide-x sm:divide-y-0"
      >
        {ranking.map((i) => {
          const won = players[i].score === best && best > 0
          const color = playerColor(game, i)
          return (
            <li
              key={players[i].name}
              style={won ? { backgroundColor: color } : { color }}
              className={cn('flex min-w-0 items-center justify-between gap-4 px-5 py-4 sm:block sm:p-6', won && 'text-ink')}
            >
              <p className="truncate text-lg font-medium">{players[i].name}</p>
              <p className="font-mono text-5xl leading-none font-medium tabular-nums sm:mt-8 sm:text-[128px]">
                {players[i].score}
              </p>
            </li>
          )
        })}
      </motion.ol>
      <div className="flex gap-3">
        <Button onClick={onRematch} disabled={busy || !ready} className="h-12 px-8 text-base">
          {ready ? 'Play again' : 'Waiting for players'}
        </Button>
        <Button variant="ghost" onClick={onLeave} className="h-12 px-5">
          Leave
        </Button>
      </div>
    </main>
  )
}
