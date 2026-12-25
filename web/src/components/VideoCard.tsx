import { CloudDownload, Film, HardDrive, Loader, Monitor, Trash2, TriangleAlert, Upload } from 'lucide-react'
import { useState } from 'react'
import type { Video } from '../api'
import { useI18n } from '../i18n'
import { gigabytes, length } from '../lib/format'

type Props = { video: Video; uploading: boolean; onRemove: () => void }

const COVER = { uploading: Upload, downloading: CloudDownload, queued: Loader, processing: Loader, ready: Film, failed: TriangleAlert }

export function VideoCard({ video: v, uploading, onRemove }: Props) {
  const { t } = useI18n()
  const Icon = COVER[v.status]
  // Bytes are still on their way in, from this browser or from Drive.
  const partial = v.status === 'downloading' || v.status === 'uploading'
  // Falls back to the icon if there is no picture.
  const [broken, setBroken] = useState(false)
  return (
    <article className="card video-card">
      <div className={`cover ${v.status}`}>
        {v.status === 'ready' && !broken ? (
          <img src={`/api/videos/${v.id}/thumbnail`} alt="" loading="lazy" onError={() => setBroken(true)} />
        ) : (
          <Icon />
        )}
        <span className={`badge ${v.status}`}>{t.videos.status[v.status]}</span>
        {v.duration !== null && <span className="length">{length(v.duration)}</span>}
      </div>
      <div className="video-body">
        <h3 title={v.title}>{v.title}</h3>
        <ul className="meta">
          <li>
            <HardDrive />{' '}
            {partial && v.upload_size
              ? `${gigabytes(v.size ?? 0)} / ${gigabytes(v.upload_size)}`
              : gigabytes(v.size ?? v.upload_size)}
          </li>
          {v.width && <li><Monitor /> {v.width}×{v.height}</li>}
        </ul>
        {partial && (
          // No value while Drive has not said how big the file is.
          <progress value={v.upload_size ? (v.size ?? 0) / v.upload_size : undefined} />
        )}
        {v.status === 'uploading' && !uploading && <p className="muted">{t.videos.resumeHint}</p>}
        {v.error && (
          <p className="error">
            {/* Unknown text comes from before errors were codes. */}
            {t.videos.errors[v.error as keyof typeof t.videos.errors] ?? t.videos.errors.conversion_failed}
          </p>
        )}
      </div>
      {v.status !== 'processing' && !(uploading && v.status === 'uploading') && (
        <div className="card-foot">
          <button className="ghost danger" onClick={onRemove}>
            <Trash2 /> {t.delete}
          </button>
        </div>
      )}
    </article>
  )
}
