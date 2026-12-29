import { CloudDownload, Film, HardDrive, Loader, Monitor, RotateCcw, Trash2, TriangleAlert, Upload } from 'lucide-react'
import { useState } from 'react'
import { Alert, Badge, Button, Card, Progress } from '@kojidev-io/nirma-ui'
import type { Video } from '../api'
import { useI18n } from '../i18n'
import { gigabytes, length } from '../lib/format'

type Props = { video: Video; uploading: boolean; onRemove: () => void; onRetry: () => void }

const COVER = { uploading: Upload, downloading: CloudDownload, queued: Loader, processing: Loader, ready: Film, failed: TriangleAlert }
const TONE = { uploading: 'warning', downloading: 'primary', queued: 'warning', processing: 'warning', ready: 'success', failed: 'danger' } as const

export function VideoCard({ video: v, uploading, onRemove, onRetry }: Props) {
  const { t } = useI18n()
  const Icon = COVER[v.status]
  // Bytes are still on their way in, from this browser or from Drive.
  const partial = v.status === 'downloading' || v.status === 'uploading'
  const percent = Math.round((v.progress ?? 0) * 100)
  // Falls back to the icon if there is no picture.
  const [broken, setBroken] = useState(false)
  return (
    <Card className="video-card">
      <div className={`cover ${v.status}`}>
        {v.status === 'ready' && !broken ? (
          <img src={`/api/videos/${v.id}/thumbnail`} alt="" loading="lazy" onError={() => setBroken(true)} />
        ) : (
          <Icon />
        )}
        <span className="cover-badge"><Badge variant={TONE[v.status]}>{t.videos.status[v.status]}</Badge></span>
        {v.duration !== null && <span className="length">{length(v.duration)}</span>}
      </div>
      <div className="video-body">
        <h3 title={v.title}>{v.title}</h3>
        <ul className="meta">
          <li>
            <HardDrive />
            {partial && v.upload_size
              ? `${gigabytes(v.size ?? 0)} / ${gigabytes(v.upload_size)}`
              : gigabytes(v.size ?? v.upload_size)}
          </li>
          {v.width && <li><Monitor /> {v.width}×{v.height}</li>}
        </ul>
        {partial && (
          // No value while Drive has not said how big the file is.
          <Progress value={v.upload_size ? ((v.size ?? 0) / v.upload_size) * 100 : undefined} />
        )}
        {v.status === 'processing' && v.progress !== null && (
          <Progress value={percent} label={t.videos.converting(percent)} />
        )}
        {v.status === 'uploading' && !uploading && <p className="muted">{t.videos.resumeHint}</p>}
        {v.error && (
          <Alert variant="danger">
            {/* Unknown text comes from before errors were codes. */}
            {t.videos.errors[v.error as keyof typeof t.videos.errors] ?? t.videos.errors.conversion_failed}
          </Alert>
        )}
      </div>
      {v.status !== 'processing' && !(uploading && v.status === 'uploading') && (
        <div className="card-foot">
          {v.can_retry && (
            <Button variant="outline" leftIcon={<RotateCcw />} onClick={onRetry}>{t.videos.retry}</Button>
          )}
          <Button variant="ghost" leftIcon={<Trash2 />} onClick={onRemove}>{t.delete}</Button>
        </div>
      )}
    </Card>
  )
}
