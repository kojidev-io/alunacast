import { ArrowRight } from 'lucide-react'
import { useI18n } from '../i18n'
import type { Stream } from '../api'
import { date } from '../lib/format'
import { streamState } from '../lib/stream'

export function StreamTable({ streams, query }: { streams: Stream[]; query: string }) {
  const { t } = useI18n()
  const needle = query.trim().toLowerCase()
  const rows = streams.filter((s) => `${s.title} ${s.video_title}`.toLowerCase().includes(needle))

  return (
    <div className="card table-card">
      <div className="panel-head">
        <h2>{t.table.title}</h2>
        <a className="more" href="#stream">{t.table.manage} <ArrowRight /></a>
      </div>
      <div className="table-scroll">
        <table>
          <thead>
            <tr>
              <th>{t.table.name}</th><th>{t.table.video}</th><th>{t.table.start}</th><th>{t.table.end}</th>
              <th>{t.table.status}</th>
            </tr>
          </thead>
          <tbody>
            {rows.map((s) => {
              const state = streamState(s)
              return (
                <tr key={s.id}>
                  <td><strong>{s.title}</strong></td>
                  <td>{s.video_title}</td>
                  <td>{s.start_at ? date(s.start_at, t.locale) : '–'}</td>
                  <td>{s.end_at ? date(s.end_at, t.locale) : '–'}</td>
                  <td><span className={`badge ${state}`}>{t.streamState[state]}</span></td>
                </tr>
              )
            })}
            {!rows.length && (
              <tr><td colSpan={5} className="muted">{needle ? t.table.noMatch : t.table.empty}</td></tr>
            )}
          </tbody>
        </table>
      </div>
    </div>
  )
}
