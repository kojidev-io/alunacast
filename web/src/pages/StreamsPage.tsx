import { Plus, Radio } from 'lucide-react'
import { useState } from 'react'
import { Button, EmptyState, FilterChip } from '@kojidev-io/nirma-ui'
import { useI18n } from '../i18n'
import type { Stream, Video } from '../api'
import { StreamCard } from '../components/StreamCard'
import { StreamForm } from '../components/StreamForm'
import { FILTERS, matches, type Filter } from '../lib/stream'

type Props = { streams: Stream[]; videos: Video[]; refresh: () => Promise<void>; query: string }

export function StreamsPage({ streams, videos, refresh, query }: Props) {
  const { t } = useI18n()
  const [editing, setEditing] = useState<Stream | 'new' | null>(null)
  const [filter, setFilter] = useState<Filter>('all')
  const needle = query.trim().toLowerCase()
  const found = streams.filter((s) => `${s.title} ${s.video_title}`.toLowerCase().includes(needle))
  const shown = found.filter((s) => matches(s, filter))
  const ready = videos.filter((v) => v.status === 'ready')

  return (
    <section>
      <div className="title">
        <h1>{t.streams.title}</h1>
        <Button leftIcon={<Plus />} disabled={!ready.length} onClick={() => setEditing('new')}>
          {t.streams.new}
        </Button>
      </div>
      {editing && (
        <StreamForm
          stream={editing === 'new' ? null : editing}
          videos={ready}
          onClose={() => {
            setEditing(null)
            refresh()
          }}
        />
      )}
      {!streams.length ? (
        <EmptyState icon={<Radio />} title={ready.length ? t.streams.empty : t.streams.needVideo} />
      ) : (
        <>
          <div className="filters" role="group" aria-label={t.streams.filterLabel}>
            {FILTERS.map((f) => (
              <FilterChip
                key={f}
                label={t.streams.filters[f]}
                count={found.filter((s) => matches(s, f)).length}
                active={filter === f}
                onClick={() => setFilter(f)}
              />
            ))}
          </div>
          <div className="stream-list">
            {shown.map((s) => (
              <StreamCard
                key={s.id}
                stream={s}
                video={videos.find((v) => v.id === s.video_id)}
                refresh={refresh}
                onEdit={() => setEditing(s)}
              />
            ))}
            {!shown.length && <EmptyState title={needle ? t.table.noMatch : t.streams.noneInFilter} />}
          </div>
        </>
      )}
    </section>
  )
}
