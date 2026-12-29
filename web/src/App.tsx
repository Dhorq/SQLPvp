import { useEffect, useState } from 'react'
import { MotionConfig } from 'motion/react'
import { Arena } from '@/components/Arena'
import { Finish } from '@/components/Finish'
import { Home } from '@/components/Home'
import { Lobby } from '@/components/Lobby'
import { useGame } from '@/useGame'

function Offline() {
  const [slow, setSlow] = useState(false)
  useEffect(() => {
    const id = setTimeout(() => setSlow(true), 4000)
    return () => clearTimeout(id)
  }, [])
  return (
    <p role="status" className="fixed inset-x-0 bottom-0 z-10 bg-clock px-4 py-3 text-center font-medium text-ink">
      {slow ? 'Still connecting. An idle server takes about 1 minute to wake up.' : 'Connecting to the server'}
    </p>
  )
}

export default function App() {
  const { connected, game, verdict, error, pending, send } = useGame()
  const busy = !connected || pending
  const start = () => send({ type: 'start' })
  const leave = () => send({ type: 'leave' })

  return (
    <MotionConfig reducedMotion="user">
      {!game ? (
        <Home
          busy={busy}
          onCreate={(name) => send({ type: 'create', name })}
          onJoin={(code, name) => send({ type: 'join', code, name })}
        />
      ) : game.status === 'lobby' ? (
        <Lobby game={game} busy={busy} onStart={start} onLeave={leave} />
      ) : game.status === 'finished' ? (
        <Finish game={game} busy={busy} onRematch={start} onLobby={() => send({ type: 'lobby' })} onLeave={leave} />
      ) : (
        <Arena
          key={game.round}
          game={game}
          verdict={verdict}
          error={error}
          pending={busy}
          onSubmit={(sql) => send({ type: 'submit', sql })}
          onFill={(blank, text) => send({ type: 'fill', blank, text })}
          onLeave={leave}
        />
      )}
      {error && (!game || game.status === 'lobby' || game.status === 'finished') && (
        <p role="alert" className="fixed inset-x-0 top-0 z-10 bg-destructive px-4 py-3 text-center font-medium text-ink">
          {error}
        </p>
      )}
      {!connected && <Offline />}
    </MotionConfig>
  )
}
