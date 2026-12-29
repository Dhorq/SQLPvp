import { motion } from 'motion/react'
import { Button } from '@/components/ui/button'
import { cn } from '@/lib/utils'
import type { Game } from '@/useGame'

type Props = { game: Game; busy: boolean; onRematch: () => void; onLeave: () => void }

export function Finish({ game, busy, onRematch, onLeave }: Props) {
  const me = game.players[game.you]
  const foe = game.players[1 - game.you]
  const diff = me.score - foe.score
  return (
    <main className="mx-auto flex min-h-dvh max-w-4xl flex-col justify-center gap-8 px-5 py-12">
      <h1 className="text-4xl font-medium tracking-tight break-words sm:text-6xl">
        {diff > 0 ? 'You win' : diff < 0 ? `${foe.name} wins` : 'Draw'}
      </h1>
      <motion.div
        initial={{ opacity: 0, y: 12 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.4, ease: [0.22, 1, 0.36, 1] }}
        className="grid grid-cols-2 overflow-hidden rounded-2xl border bg-card"
      >
        {[me, foe].map((p, i) => {
          const won = i === 0 ? diff > 0 : diff < 0
          return (
            <div
              key={i}
              className={cn(
                'min-w-0 p-5 sm:p-8',
                i === 1 && 'border-l',
                won ? (i === 0 ? 'bg-you text-ink' : 'bg-foe text-ink') : i === 0 ? 'text-you' : 'text-foe',
              )}
            >
              <p className="truncate text-lg font-medium">{p.name}</p>
              <p className="mt-6 font-mono text-8xl leading-none font-medium tabular-nums sm:text-[180px]">{p.score}</p>
            </div>
          )
        })}
      </motion.div>
      <div className="flex gap-3">
        <Button onClick={onRematch} disabled={busy || !foe.online} className="h-12 px-8 text-base">
          {foe.online ? 'Play again' : 'Opponent disconnected'}
        </Button>
        <Button variant="ghost" onClick={onLeave} className="h-12 px-5">
          Leave
        </Button>
      </div>
    </main>
  )
}
