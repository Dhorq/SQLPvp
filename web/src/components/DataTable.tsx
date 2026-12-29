import type { Table } from '@/useGame'

export function DataTable({ table, label }: { table: Table; label: string }) {
  return (
    <div className="overflow-x-auto rounded-lg border" tabIndex={0} role="region" aria-label={label}>
      <table className="w-full border-collapse font-mono text-xs">
        <thead className="bg-secondary text-muted-foreground">
          <tr>
            {table.columns.map((c, i) => (
              <th key={i} className="border-b px-3 py-2 text-left font-normal whitespace-nowrap">
                {c}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {table.rows.map((row, i) => (
            <tr key={i} className="border-b last:border-b-0 hover:bg-secondary/60">
              {row.map((cell, j) => (
                <td key={j} className="max-w-60 truncate px-3 py-1.5 whitespace-nowrap tabular-nums">
                  {cell === null ? <span className="text-muted-foreground">NULL</span> : cell}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
      {table.rows.length === 0 && <p className="px-3 py-2 text-xs text-muted-foreground">0 rows</p>}
    </div>
  )
}
