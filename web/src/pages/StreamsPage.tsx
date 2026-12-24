import { Plus, Radio } from 'lucide-react'
import { useI18n } from '../i18n'
import { useState } from 'react'
import type { Stream, Video } from '../api'
import { StreamRow } from '../components/StreamRow'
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
        <button disabled={!ready.length} onClick={() => setEditing('new')}>
          <Plus /> {t.streams.new}
        </button>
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
      {!streams.length && (
        <p className="empty">
          <Radio />
          {ready.length ? t.streams.empty : t.streams.needVideo}
        </p>
      )}
      {streams.length > 0 && (
        <div className="filters" role="group" aria-label={t.streams.filterLabel}>
          {FILTERS.map((f) => (
            <button key={f} aria-pressed={filter === f} onClick={() => setFilter(f)}>
              {t.streams.filters[f]}
              <span>{found.filter((s) => matches(s, f)).length}</span>
            </button>
          ))}
        </div>
      )}
      {streams.length > 0 && (
        <div className="card stream-table">
          <table>
            <thead>
              <tr>
                <th>{t.streams.columns.name}</th>
                <th>{t.streams.columns.platform}</th>
                <th>{t.streams.columns.schedule}</th>
                <th>{t.streams.columns.status}</th>
                <th>{t.streams.columns.actions}</th>
              </tr>
            </thead>
            <tbody>
              {shown.map((s) => (
                <StreamRow
                  key={s.id}
                  stream={s}
                  video={videos.find((v) => v.id === s.video_id)}
                  refresh={refresh}
                  onEdit={() => setEditing(s)}
                />
              ))}
              {!shown.length && (
                <tr><td colSpan={5} className="muted">{needle ? t.table.noMatch : t.streams.noneInFilter}</td></tr>
              )}
            </tbody>
          </table>
        </div>
      )}
    </section>
  )
}
