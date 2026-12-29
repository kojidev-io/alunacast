import { CalendarX, ExternalLink, Film, Pencil, Play, ScrollText, Square, Trash2 } from 'lucide-react'
import { useState } from 'react'
import { Alert, AlertDialog, Button, Card } from '@kojidev-io/nirma-ui'
import { api, type Stream, type Video } from '../api'
import { useI18n } from '../i18n'
import { date, elapsed } from '../lib/format'
import { destination, studio, streamState } from '../lib/stream'
import { StateBadge } from './StateBadge'
import { StreamLogDialog } from './StreamLogDialog'

export function StreamCard({ stream: s, video, refresh, onEdit }: {
  stream: Stream
  video?: Video
  refresh: () => Promise<void>
  onEdit: () => void
}) {
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const [asking, setAsking] = useState<'stop' | 'delete' | null>(null)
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
    setBusy(true)
    try {
      await api(method, `/streams/${s.id}${path}`)
    } catch (e) {
      setError((e as Error).message)
    }
    await refresh()
    setBusy(false)
    setAsking(null)
  }

  const icon = (label: string, Icon: typeof Play, onClick: () => void) => (
    <Button variant="ghost" aria-label={label} title={label} disabled={busy} onClick={onClick}>
      <Icon />
    </Button>
  )

  return (
    <Card>
      <div className="stream-row">
        <div className="stream-main">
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
          </div>
        </div>
        <div className="stream-facts">
          <StateBadge state={state} />
          {state === 'live' && s.runtime && <span>{elapsed(s.runtime.since, t.duration)}</span>}
          {!!s.runtime?.reconnects && <span>{t.streams.retries(s.runtime.reconnects)}</span>}
          <span>{destination(s.rtmp_url)}</span>
          {studioUrl && (
            <a className="studio" href={studioUrl} target="_blank" rel="noreferrer">
              {t.streams.studio} <ExternalLink />
            </a>
          )}
          {s.start_at && <span>{t.streams.starts(date(s.start_at, t.locale))}</span>}
          {s.end_at && <span>{t.streams.ends(date(s.end_at, t.locale))}</span>}
        </div>
        <div className="stream-actions">
          {s.desired === 'live' ? (
            <Button variant="danger" leftIcon={<Square />} onClick={() => setAsking('stop')}>
              {t.streams.stop}
            </Button>
          ) : (
            <Button leftIcon={<Play />} isLoading={busy} onClick={() => act('POST', '/start')}>
              {t.streams.start}
            </Button>
          )}
          {s.desired === 'scheduled' && icon(t.streams.cancelSchedule, CalendarX, () => act('POST', '/stop'))}
          {icon(t.streams.log, ScrollText, () => setShowLog(true))}
          {idle && icon(t.streams.edit, Pencil, onEdit)}
          {idle && icon(t.delete, Trash2, () => setAsking('delete'))}
        </div>
      </div>
      {problem && (
        <div className="stream-alert">
          <Alert variant="danger">{problem}</Alert>
        </div>
      )}
      <AlertDialog
        open={asking !== null}
        variant="danger"
        title={asking === 'stop' ? t.streams.confirmStop(s.title) : t.streams.confirmDelete(s.title)}
        description={asking === 'stop' ? t.streams.confirmStopText : undefined}
        confirmLabel={asking === 'stop' ? t.streams.stop : t.delete}
        cancelLabel={t.cancel}
        isLoading={busy}
        onCancel={() => setAsking(null)}
        onConfirm={() => (asking === 'stop' ? act('POST', '/stop') : act('DELETE'))}
      />
      {showLog && <StreamLogDialog id={s.id} title={s.title} onClose={() => setShowLog(false)} />}
    </Card>
  )
}
