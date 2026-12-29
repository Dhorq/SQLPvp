import { useState } from 'react'
import { Button } from '@/components/ui/button'
import { playerColor, youFirst } from '@/players'
import type { Game } from '@/useGame'

type Props = {
  game: Game
  busy: boolean
  onStart: () => void
  onLeave: () => void
}

function PlayerRow({ game, index }: { game: Game; index: number }) {
  const player = game.players[index]
  return (
    <li className="flex h-14 items-center justify-between gap-4 px-5">
      <span className="truncate text-xl font-medium" style={{ color: playerColor(game, index) }}>
        {player.name}
      </span>
      <span className="shrink-0 text-sm text-muted-foreground">
        {index === game.you ? 'You' : player.online ? 'Ready' : 'Disconnected'}
      </span>
    </li>
  )
}

export function Lobby({ game, busy, onStart, onLeave }: Props) {
  const [copied, setCopied] = useState(false)
  const link = `${location.origin}/?room=${game.code}`
  const open = game.maxPlayers - game.players.length
  const ready = game.players.filter((p) => p.online).length >= 2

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
            className="flex h-20 items-center justify-center rounded-xl border bg-card font-mono text-5xl font-medium sm:h-28 sm:text-7xl"
          >
            {char}
          </span>
        ))}
      </p>
      <Button variant="outline" onClick={copy} className="mt-3 h-11 w-full">
        {copied ? 'Link copied' : 'Copy invite link'}
      </Button>

      <h2 className="mt-10 text-sm text-muted-foreground">
        Players, {game.players.length} of {game.maxPlayers}
      </h2>
      <ul className="mt-3 divide-y rounded-xl border bg-card">
        {youFirst(game).map((i) => (
          <PlayerRow key={game.players[i].name} game={game} index={i} />
        ))}
        {open > 0 && (
          <li className="flex h-14 items-center px-5 text-sm text-muted-foreground">
            {ready ? `Room for ${open} more` : 'Waiting for at least one more player'}
          </li>
        )}
      </ul>

      <div className="mt-4 flex gap-3">
        <Button onClick={onStart} disabled={busy || !ready} className="h-12 flex-1 text-base">
          Start duel
        </Button>
        <Button variant="ghost" onClick={onLeave} className="h-12 px-5">
          Leave
        </Button>
      </div>
    </main>
  )
}
