import { SqlCode } from '@/components/SqlCode'
import { cn } from '@/lib/utils'

const YOURS = `SELECT city, COUNT(*)
FROM customers
GROUP BY city
HAVING COUNT(*) >= 3`
const THEIRS = `SELECT city, COUNT(*)
FROM customers
GROUP BY city`

function Pane({ side, code, note }: { side: 'you' | 'foe'; code: string; note: string }) {
  const you = side === 'you'
  return (
    <div className={cn('flex flex-col', !you && 'border-t sm:border-t-0 sm:border-l')}>
      <p className={cn('px-5 pt-4 font-mono text-xs', you ? 'text-you' : 'text-foe')}>{you ? 'you.sql' : 'rival.sql'}</p>
      <SqlCode code={code} className="flex-1 px-5 py-3 sm:min-h-32" />
      <p className={cn('border-t px-5 py-3 text-sm', you ? 'bg-you font-medium text-ink' : 'text-muted-foreground')}>
        {note}
      </p>
    </div>
  )
}

/** Cuplikan satu ronde, memakai soal dan pesan penilaian yang asli. */
export function DuelPreview() {
  return (
    <div role="img" aria-label="Sample round: your query is correct, your rival's is not yet" className="overflow-hidden rounded-2xl border bg-card">
      <div className="grid grid-cols-[1fr_auto_1fr] items-center px-5 py-4">
        <span className="font-mono text-4xl font-medium text-you tabular-nums">3</span>
        <span className="font-mono text-xl tabular-nums">1:42</span>
        <span className="text-right font-mono text-4xl font-medium text-foe tabular-nums">2</span>
      </div>
      <div className="flex h-0.5">
        <div className="w-[57%] bg-foreground" />
        <div className="flex-1 bg-raised" />
      </div>
      <div className="border-b px-5 py-5">
        <p className="text-lg font-medium">Busy cities</p>
        <p className="mt-1 text-sm text-muted-foreground">
          Show cities with at least 3 customers, along with their customer count.
        </p>
      </div>
      <div className="grid sm:grid-cols-2">
        <Pane side="you" code={YOURS} note="Correct, your point" />
        <Pane side="foe" code={THEIRS} note="Expected 1 row, got 4" />
      </div>
    </div>
  )
}
