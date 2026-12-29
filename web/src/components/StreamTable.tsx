import { ArrowRight } from 'lucide-react'
import type { ComponentProps } from 'react'
import { Card, Table } from '@kojidev-io/nirma-ui'
import { useI18n } from '../i18n'
import type { Stream } from '../api'
import { date } from '../lib/format'
import { streamState } from '../lib/stream'
import { StateBadge } from './StateBadge'

export function StreamTable({ streams, query }: { streams: Stream[]; query: string }) {
  const { t } = useI18n()
  const needle = query.trim().toLowerCase()
  const rows = streams.filter((s) => `${s.title} ${s.video_title}`.toLowerCase().includes(needle))
  const when = (s: number | null) => (s ? date(s, t.locale) : '–')
  const columns: ComponentProps<typeof Table<Stream>>['columns'] = [
    { accessorKey: 'title', header: t.table.name },
    { accessorKey: 'video_title', header: t.table.video },
    { id: 'start', header: t.table.start, cell: ({ row }) => when(row.original.start_at) },
    { id: 'end', header: t.table.end, cell: ({ row }) => when(row.original.end_at) },
    { id: 'status', header: t.table.status, cell: ({ row }) => <StateBadge state={streamState(row.original)} /> },
  ]

  return (
    <Card className="table-card">
      <div className="pad">
        <div className="panel-head">
          <h2>{t.table.title}</h2>
          <a className="more" href="#stream">{t.table.manage} <ArrowRight /></a>
        </div>
        <Table
          data={rows}
          columns={columns}
          getRowId={(s) => String(s.id)}
          emptyMessage={needle ? t.table.noMatch : t.table.empty}
        />
      </div>
    </Card>
  )
}
