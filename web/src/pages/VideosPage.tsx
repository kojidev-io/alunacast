import { CloudDownload, Film, Upload } from 'lucide-react'
import { useI18n } from '../i18n'
import { useEffect, useState, type ChangeEvent, type FormEvent } from 'react'
import { api, unfinished, uploadVideo, type Orientation, type Profile, type Quality, type Video } from '../api'
import { VideoCard } from '../components/VideoCard'

const QUALITIES: Quality[] = ['1080p', '720p', '480p']
const ORIENTATIONS: Orientation[] = ['original', 'landscape', 'portrait']

export function VideosPage({ videos, refresh }: { videos: Video[]; refresh: () => Promise<void> }) {
  const [upload, setUpload] = useState<{ name: string; ratio: number } | null>(null)
  const [error, setError] = useState('')
  const [profile, setProfile] = useState<Profile>({ quality: '1080p', orientation: 'original' })
  const { t } = useI18n()

  // Leaving the page would cut the upload short.
  useEffect(() => {
    if (!upload) return
    const warn = (e: BeforeUnloadEvent) => e.preventDefault()
    addEventListener('beforeunload', warn)
    return () => removeEventListener('beforeunload', warn)
  }, [upload])

  async function pick(e: ChangeEvent<HTMLInputElement>) {
    const files = [...(e.target.files ?? [])]
    e.target.value = ''
    setError('')
    for (const file of files) {
      setUpload({ name: file.name, ratio: 0 })
      try {
        const resume = unfinished(videos, file)?.id
        await uploadVideo(file, (ratio) => setUpload({ name: file.name, ratio }), profile, resume)
      } catch (err) {
        setError(`${file.name}: ${(err as Error).message}`)
      }
      await refresh()
    }
    setUpload(null)
  }

  const [link, setLink] = useState('')
  const [importing, setImporting] = useState(false)
  async function importLink(e: FormEvent) {
    e.preventDefault()
    setError('')
    setImporting(true)
    try {
      await api('POST', '/videos/import', { url: link, ...profile })
      setLink('')
    } catch (err) {
      setError((err as Error).message)
    }
    await refresh()
    setImporting(false)
  }

  async function remove(v: Video) {
    if (!confirm(t.videos.confirmDelete(v.title))) return
    setError('')
    try {
      await api('DELETE', `/videos/${v.id}`)
    } catch (e) {
      setError((e as Error).message)
    }
    await refresh()
  }

  return (
    <section>
      <div className="title">
        <h1>{t.videos.title}</h1>
        <label className={`button ${upload ? 'disabled' : ''}`}>
          <Upload /> {t.videos.upload}
          <input type="file" accept="video/*,.mkv" multiple disabled={!!upload} onChange={pick} />
        </label>
      </div>
      <div className="card upload-options">
        <label>
          {t.videos.quality}
          <select
            value={profile.quality}
            disabled={!!upload}
            onChange={(e) => setProfile({ ...profile, quality: e.target.value as Quality })}
          >
            {QUALITIES.map((q) => <option key={q} value={q}>{t.videos.qualities[q]}</option>)}
          </select>
        </label>
        <label>
          {t.videos.orientation}
          <select
            value={profile.orientation}
            disabled={!!upload}
            onChange={(e) => setProfile({ ...profile, orientation: e.target.value as Orientation })}
          >
            {ORIENTATIONS.map((o) => <option key={o} value={o}>{t.videos.orientations[o]}</option>)}
          </select>
        </label>
        <p className="muted">{t.videos.optionsHint}</p>
        <form className="import" onSubmit={importLink}>
          <label>
            {t.videos.driveLink}
            <input
              type="url"
              required
              value={link}
              placeholder="https://drive.google.com/file/d/…"
              onChange={(e) => setLink(e.target.value)}
            />
          </label>
          <button disabled={importing}>
            <CloudDownload /> {t.videos.import}
          </button>
          <p className="muted">{t.videos.driveHint}</p>
        </form>
      </div>
      {upload && (
        <div className="card">
          {t.videos.uploading(upload.name, Math.round(upload.ratio * 100))}
          <progress value={upload.ratio} />
        </div>
      )}
      {error && <p className="error" role="alert">{error}</p>}
      {!videos.length && !upload && <p className="empty"><Film /> {t.videos.empty}</p>}
      <div className="video-grid">
        {videos.map((v) => (
          <VideoCard key={v.id} video={v} uploading={!!upload} onRemove={() => remove(v)} />
        ))}
      </div>
    </section>
  )
}
