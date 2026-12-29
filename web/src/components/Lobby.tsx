import { useState } from 'react'
import { Button } from '@/components/ui/button'
import { cn } from '@/lib/utils'
import type { Game } from '@/useGame'

type Props = { game: Game; busy: boolean; onStart: () => void; onLeave: () => void }

function Seat({ name, note, side }: { name?: string; note: string; side: 'you' | 'foe' }) {
  return (
    <div className={cn('min-w-0 p-6', side === 'foe' && 'border-t sm:border-t-0 sm:border-l')}>
      <p className={cn('truncate text-3xl font-medium tracking-tight', !name ? 'text-muted-foreground' : side === 'you' ? 'text-you' : 'text-foe')}>
        {name ?? 'Empty'}
      </p>
      <p className="mt-1 text-sm text-muted-foreground">{note}</p>
    </div>
  )
}

export function Lobby({ game, busy, onStart, onLeave }: Props) {
  const [copied, setCopied] = useState(false)
  const link = `${location.origin}/?room=${game.code}`
  const foe = game.players[1 - game.you]

  async function copy() {
    try {
      await navigator.clipboard.writeText(link)
      setCopied(true)
      setTimeout(() => setCopied(false), 2000)
    } catch {
      prompt('Copy this link:', link)
    }
  }

  return (
    <main className="mx-auto flex min-h-dvh max-w-2xl flex-col justify-center px-5 py-12">
      <h1 className="text-sm text-muted-foreground">Room code</h1>
      <p aria-label={game.code} className="mt-3 grid grid-cols-5 gap-2 sm:gap-3">
        {[...game.code].map((char, i) => (
          <span
            key={i}
            aria-hidden
            className="flex h-20 items-center justify-center rounded-xl border bg-card font-mono text-5xl font-medium sm:h-32 sm:text-7xl"
          >
            {char}
          </span>
        ))}
      </p>
      <Button variant="outline" onClick={copy} className="mt-3 h-11 w-full">
        {copied ? 'Link copied' : 'Copy invite link'}
      </Button>

      <div className="mt-10 grid overflow-hidden rounded-xl border bg-card sm:grid-cols-2">
        <Seat side="you" name={game.players[game.you].name} note="You" />
        <Seat
          side="foe"
          name={foe?.name}
          note={!foe ? 'Waiting for your opponent' : foe.online ? 'Ready' : 'Disconnected'}
        />
      </div>

      <div className="mt-4 flex gap-3">
        <Button onClick={onStart} disabled={busy || !foe?.online} className="h-12 flex-1 text-base">
          Start duel
        </Button>
        <Button variant="ghost" onClick={onLeave} className="h-12 px-5">
          Leave
        </Button>
      </div>
    </main>
  )
}
