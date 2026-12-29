import { useState } from 'react'
import { SqlCode } from '@/components/SqlCode'
import { cn } from '@/lib/utils'
import { teamMembers } from '@/players'
import type { Blank, Game } from '@/useGame'

type Props = { game: Game; playing: boolean; onFill: (blank: number, text: string) => void; onSubmit: () => void }

export function Puzzle({ game, playing, onFill, onSubmit }: Props) {
  const { parts, blanks } = game.puzzle!
  const values = game.fills!.values
  const mates = game.teams ? teamMembers(game, game.players[game.you].side).slice(1).map((i) => game.players[i].name) : []
  const firstMine = blanks.findIndex((b) => b.mine)
  return (
    <div
      id="puzzle"
      onKeyDown={(e) => {
        if (e.key === 'Enter') onSubmit()
      }}
      className={cn(
        'h-full overflow-y-auto p-4 font-mono text-[15px] whitespace-pre-wrap sm:p-6',
        // Nama pemegang tampil di bawah kotaknya, jadi barisnya lebih renggang.
        game.teams ? 'leading-14' : 'leading-12',
      )}
    >
      {mates.length > 0 && (
        <p role="status" className="mb-2 font-sans text-lg leading-6 font-medium text-you">
          Team round, you are with {mates.join(' and ')}
        </p>
      )}
      {parts.map((part, i) =>
        typeof part === 'string' ? (
          <SqlCode key={i} inline code={part} />
        ) : (
          <BlankInput
            key={i}
            blank={blanks[part]}
            number={part + 1}
            value={values[part]}
            showOwner={game.teams}
            disabled={!playing || !blanks[part].editable}
            autoFocus={part === firstMine}
            onChange={(text) => onFill(part, text)}
          />
        ),
      )}
    </div>
  )
}

type BlankProps = {
  blank: Blank
  number: number
  value: string
  showOwner: boolean
  disabled: boolean
  autoFocus: boolean
  onChange: (text: string) => void
}

function BlankInput({ blank, number, value, showOwner, disabled, autoFocus, onChange }: BlankProps) {
  // Saat mengetik, pakai teks lokal supaya kursor tidak menunggu balasan server.
  const [draft, setDraft] = useState<string | null>(null)
  const shown = draft ?? value
  const hint = blank.words === 1 ? '1 word' : `${blank.words} words`
  const owner = blank.mine ? 'you' : (blank.owner ?? 'anyone')
  const width = Math.max(hint.length, shown.length) + 3
  return (
    <span className="relative inline-block max-w-full align-baseline">
      <input
        value={shown}
        disabled={disabled}
        autoFocus={autoFocus}
        maxLength={200}
        autoComplete="off"
        autoCapitalize="off"
        spellCheck={false}
        placeholder={hint}
        aria-label={`Blank ${number}, ${hint}${showOwner ? `, ${owner}` : ''}`}
        style={{ width: `${width}ch` }}
        onFocus={() => setDraft(value)}
        onBlur={() => setDraft(null)}
        onChange={(e) => {
          setDraft(e.target.value)
          onChange(e.target.value)
        }}
        className={cn(
          'h-8 max-w-full rounded border bg-raised px-2 text-foreground outline-none placeholder:text-muted-foreground focus:ring-2 focus:ring-ring/50',
          blank.mine ? 'border-you' : 'border-dashed border-input',
        )}
      />
      {showOwner && (
        <span
          aria-hidden
          className={cn(
            'absolute top-full left-1 max-w-full truncate font-sans text-[11px] leading-3',
            blank.mine ? 'text-you' : 'text-muted-foreground',
          )}
        >
          {owner}
        </span>
      )}
    </span>
  )
}
