import { useState, type FormEvent } from 'react'
import { DuelPreview } from '@/components/DuelPreview'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'

type Props = {
  busy: boolean
  onCreate: (name: string) => void
  onJoin: (code: string, name: string) => void
}

const invite = new URLSearchParams(location.search).get('room') ?? ''

export function Home({ busy, onCreate, onJoin }: Props) {
  const [name, setName] = useState(
    // Tamu dari link undangan mengisi namanya sendiri, supaya tidak bentrok dengan pembuat room.
    () => localStorage.getItem('sqlpvp-name') ?? (invite ? '' : 'Ridho'),
  )
  const [code, setCode] = useState(invite)

  function submit(e: FormEvent) {
    e.preventDefault()
    localStorage.setItem('sqlpvp-name', name.trim())
    if (code.trim()) onJoin(code, name)
    else onCreate(name)
  }

  return (
    <div className="mx-auto flex min-h-dvh max-w-[1360px] flex-col px-5 sm:px-8 lg:px-12">
      <header className="flex h-16 items-center font-mono text-base font-medium">
        SQL&nbsp;<span className="text-you">P</span>v<span className="text-foe">P</span>
      </header>
      <main className="grid flex-1 items-center gap-12 pt-8 pb-16 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.15fr)] lg:gap-16 lg:pt-0">
        <div>
          <h1 className="text-[40px] leading-[1.04] font-medium tracking-[-0.03em] text-balance sm:text-6xl">
            Outquery your friends in SQL
          </h1>
          <p className="mt-5 max-w-md text-lg leading-7 text-muted-foreground">
            Five levels, from one minute up to five. The first correct query takes each point.
          </p>
          <form onSubmit={submit} className="mt-10 max-w-md">
            <div className="grid gap-4 sm:grid-cols-[1fr_160px]">
              <label className="block space-y-2">
                <span className="text-sm text-muted-foreground">Your name</span>
                <Input
                  required
                  maxLength={16}
                  autoComplete="nickname"
                  value={name}
                  onChange={(e) => setName(e.target.value)}
                  className="h-12 px-4 text-base md:text-base"
                />
              </label>
              <label className="block space-y-2">
                <span className="text-sm text-muted-foreground">Room code</span>
                <Input
                  maxLength={5}
                  autoComplete="off"
                  spellCheck={false}
                  aria-describedby="code-hint"
                  value={code}
                  onChange={(e) => setCode(e.target.value.toUpperCase())}
                  className="h-12 px-4 font-mono text-base md:text-base"
                />
              </label>
            </div>
            <Button type="submit" disabled={busy} className="mt-4 h-12 w-full text-base">
              {code.trim() ? 'Join room' : 'Create room'}
            </Button>
            <p id="code-hint" className="mt-3 text-sm text-muted-foreground">
              Leave the code empty to create a room for 2 to 5 players
            </p>
          </form>
        </div>
        <DuelPreview />
      </main>
    </div>
  )
}
