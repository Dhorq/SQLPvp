import { cn } from '@/lib/utils'

const TOKENS =
  /('[^']*')|\b(\d+)\b|\b(SELECT|FROM|WHERE|GROUP|ORDER|BY|HAVING|LIMIT|JOIN|LEFT|ON|AS|IN|NOT|AND|OR|WITH|OVER|PARTITION|DESC|ASC|DISTINCT|CASE|WHEN|THEN|ELSE|END|UNION|ALL|NULL|IS|LIKE|BETWEEN|EXISTS)\b/gi

/** SQL berwarna untuk tampilan saja. Warnanya sama dengan editor. */
export function SqlCode({ code, className }: { code: string; className?: string }) {
  const parts = []
  let last = 0
  for (const m of code.matchAll(TOKENS)) {
    parts.push(code.slice(last, m.index))
    const color = m[1] ? 'text-success' : m[2] ? 'text-clock' : 'text-foreground font-medium'
    parts.push(
      <span key={m.index} className={color}>
        {m[0]}
      </span>,
    )
    last = m.index + m[0].length
  }
  parts.push(code.slice(last))
  return (
    <pre className={cn('font-mono text-[13px] leading-6 whitespace-pre-wrap text-muted-foreground', className)}>
      {parts}
    </pre>
  )
}
