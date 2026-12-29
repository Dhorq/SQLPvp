import { useCallback, useEffect, useRef, useState } from 'react'

export type Cell = string | number | null
export type Table = { columns: string[]; rows: Cell[][] }
export type NamedTable = Table & { name: string }
export type Verdict = { correct: boolean; message: string; output: Table | null }
export type Player = { name: string; score: number; attempts: number; online: boolean }
export type Question = {
  title: string
  prompt: string
  level: number
  seconds: number
  ordered: boolean
  expected: Table
}
export type Game = {
  code: string
  you: number
  status: 'lobby' | 'playing' | 'break' | 'finished'
  maxPlayers: number
  round: number
  rounds: number
  players: Player[]
  question: Question | null
  result: { winner: string | null; sql: string | null; answer: string } | null
  phase: number
  endsAt: number
}

type ServerMsg =
  | ({ type: 'state'; remainingMs: number } & Omit<Game, 'endsAt'>)
  | { type: 'joined'; code: string; token: string; tables: NamedTable[] }
  | { type: 'verdict'; verdict: Verdict }
  | { type: 'error'; message: string }
  | { type: 'expired' }

type ClientMsg =
  | { type: 'create'; name: string }
  | { type: 'join'; code: string; name: string }
  | { type: 'rejoin'; code: string; token: string }
  | { type: 'start' | 'leave' }
  | { type: 'submit'; sql: string }

const SEAT_KEY = 'sqlpvp-seat'

function serverUrl() {
  const fromEnv = import.meta.env.VITE_WS_URL as string | undefined
  if (fromEnv) return fromEnv
  return `${location.protocol === 'https:' ? 'wss' : 'ws'}://${location.host}/ws`
}

export function useGame() {
  const [connected, setConnected] = useState(false)
  const [game, setGame] = useState<Game | null>(null)
  const [tables, setTables] = useState<NamedTable[]>([])
  const [verdict, setVerdict] = useState<Verdict | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [pending, setPending] = useState(false)
  const socket = useRef<WebSocket | null>(null)
  const phase = useRef(-1)

  useEffect(() => {
    let closed = false
    let retry = 0
    let timer: ReturnType<typeof setTimeout>

    function receive(msg: ServerMsg) {
      switch (msg.type) {
        case 'joined':
          sessionStorage.setItem(SEAT_KEY, JSON.stringify({ code: msg.code, token: msg.token }))
          setTables(msg.tables)
          setPending(false)
          setError(null)
          break
        case 'state': {
          const { remainingMs, ...rest } = msg
          setGame({ ...rest, endsAt: Date.now() + remainingMs })
          if (phase.current !== msg.phase) {
            phase.current = msg.phase
            setPending(false)
            setError(null)
            if (msg.status === 'playing') setVerdict(null)
          }
          break
        }
        case 'verdict':
          setVerdict(msg.verdict)
          setPending(false)
          setError(null)
          break
        case 'error':
          setError(msg.message)
          setPending(false)
          break
        case 'expired':
          sessionStorage.removeItem(SEAT_KEY)
          setGame(null)
          setError('Your previous room is closed.')
      }
    }

    function connect() {
      const ws = new WebSocket(serverUrl())
      socket.current = ws
      ws.onopen = () => {
        retry = 0
        setConnected(true)
        const seat = sessionStorage.getItem(SEAT_KEY)
        if (seat) ws.send(JSON.stringify({ type: 'rejoin', ...JSON.parse(seat) }))
      }
      ws.onmessage = (e) => receive(JSON.parse(e.data))
      ws.onclose = () => {
        if (closed) return
        setConnected(false)
        setPending(false)
        timer = setTimeout(connect, Math.min(5000, 500 * 2 ** retry++))
      }
    }

    connect()
    return () => {
      closed = true
      clearTimeout(timer)
      socket.current?.close()
    }
  }, [])

  const send = useCallback((msg: ClientMsg) => {
    if (socket.current?.readyState !== WebSocket.OPEN) return
    if (msg.type === 'leave') {
      sessionStorage.removeItem(SEAT_KEY)
      phase.current = -1
      setGame(null)
      setVerdict(null)
      setError(null)
    } else {
      setPending(true)
    }
    socket.current.send(JSON.stringify(msg))
  }, [])

  return { connected, game, tables, verdict, error, pending, send }
}
