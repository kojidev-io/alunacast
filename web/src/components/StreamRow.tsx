import { CalendarX, ExternalLink, Film, Pencil, Play, ScrollText, Square, Trash2 } from 'lucide-react'
import { useState } from 'react'
import { api, type Stream, type Video } from '../api'
import { useI18n } from '../i18n'
import { date, elapsed } from '../lib/format'
import { destination, studio, streamState } from '../lib/stream'
import { StreamLogDialog } from './StreamLogDialog'

export function StreamRow({ stream: s, video, refresh, onEdit }: {
  stream: Stream
  video?: Video
  refresh: () => Promise<void>
  onEdit: () => void
}) {
  const [error, setError] = useState('')
  const [showLog, setShowLog] = useState(false)
  // Falls back to the icon if the video has no picture.
  const [broken, setBroken] = useState(false)
  const { t } = useI18n()
  const state = streamState(s)
  const idle = !s.runtime && s.desired !== 'live'
  const studioUrl = studio(s.rtmp_url)
  const problem = error || (state === 'retrying' ? s.runtime?.last_error : '')

  async function act(method: string, path = '') {
    setError('')
    try {
      await api(method, `/streams/${s.id}${path}`)
    } catch (e) {
      setError((e as Error).message)
    }
    await refresh()
  }

  const icon = (label: string, Icon: typeof Play, onClick: () => void) => (
    <button className="ghost icon" aria-label={label} title={label} onClick={onClick}>
      <Icon />
    </button>
  )

  return (
    <tr>
      <td className="name">
        <div className="stream-name">
          <span className="thumb">
            {broken ? <Film /> : <img src={`/api/videos/${s.video_id}/thumbnail`} alt="" loading="lazy" onError={() => setBroken(true)} />}
          </span>
          <div>
            <strong>{s.title}</strong>
            <small>
              {[s.video_title, video?.width && `${video.width}×${video.height}`, s.loop_video && t.streams.looping]
                .filter(Boolean)
                .join(' · ')}
            </small>
            {problem && <small className="error" role="alert">{problem}</small>}
          </div>
        </div>
      </td>
      <td data-label={t.streams.columns.platform}>
        {destination(s.rtmp_url)}
        {studioUrl && (
          <a className="studio" href={studioUrl} target="_blank" rel="noreferrer">
            {t.streams.studio} <ExternalLink />
          </a>
        )}
      </td>
      <td data-label={t.streams.columns.schedule}>
        {!s.start_at && !s.end_at && '–'}
        {s.start_at && <span className="when">{t.streams.starts(date(s.start_at, t.locale))}</span>}
        {s.end_at && <span className="when">{t.streams.ends(date(s.end_at, t.locale))}</span>}
      </td>
      <td data-label={t.streams.columns.status}>
        <span className={`badge ${state}`}>{t.streamState[state]}</span>
        {state === 'live' && s.runtime && <small>{elapsed(s.runtime.since, t.duration)}</small>}
        {!!s.runtime?.reconnects && <small>{t.streams.retries(s.runtime.reconnects)}</small>}
      </td>
      <td className="actions-cell">
        <div>
          {s.desired === 'live' ? (
            <button className="destructive" onClick={() => act('POST', '/stop')}>
              <Square /> {t.streams.stop}
            </button>
          ) : (
            <button onClick={() => act('POST', '/start')}>
              <Play /> {t.streams.start}
            </button>
          )}
          {s.desired === 'scheduled' && icon(t.streams.cancelSchedule, CalendarX, () => act('POST', '/stop'))}
          {icon(t.streams.log, ScrollText, () => setShowLog(true))}
          {idle && icon(t.streams.edit, Pencil, onEdit)}
          {idle && icon(t.delete, Trash2, () => confirm(t.streams.confirmDelete(s.title)) && act('DELETE'))}
        </div>
        {showLog && <StreamLogDialog id={s.id} title={s.title} onClose={() => setShowLog(false)} />}
      </td>
    </tr>
  )
}
