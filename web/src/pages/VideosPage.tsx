import { CloudDownload, Film, X } from 'lucide-react'
import { useState, type FormEvent } from 'react'
import { Alert, AlertDialog, Button, Card, EmptyState, FileUpload, Input, Progress, Select } from '@kojidev-io/nirma-ui'
import { useI18n } from '../i18n'
import { api, type Orientation, type Profile, type Quality, type Video } from '../api'
import { VideoCard } from '../components/VideoCard'
import type { useUploads } from '../hooks/useUploads'
import { gigabytes, length } from '../lib/format'

const QUALITIES: Quality[] = ['1080p', '720p', '480p']
const ORIENTATIONS: Orientation[] = ['original', 'landscape', 'portrait']

type Props = {
  videos: Video[]
  refresh: () => Promise<void>
  query: string
  uploads: ReturnType<typeof useUploads>
}

export function VideosPage({ videos, refresh, query, uploads }: Props) {
  const [error, setError] = useState('')
  const [profile, setProfile] = useState<Profile>({ quality: '1080p', orientation: 'original' })
  const [link, setLink] = useState('')
  const [importing, setImporting] = useState(false)
  const [removing, setRemoving] = useState<Video | null>(null)
  const [deleting, setDeleting] = useState(false)
  // A new key empties the drop zone once its files are queued.
  const [picked, setPicked] = useState(0)
  const { t } = useI18n()
  const needle = query.trim().toLowerCase()
  const shown = videos.filter((v) => v.title.toLowerCase().includes(needle))

  async function run(action: () => Promise<unknown>) {
    setError('')
    try {
      await action()
    } catch (e) {
      setError((e as Error).message)
    }
    await refresh()
  }

  async function importLink(e: FormEvent) {
    e.preventDefault()
    setImporting(true)
    await run(async () => {
      await api('POST', '/videos/import', { url: link, ...profile })
      setLink('')
    })
    setImporting(false)
  }

  async function remove() {
    setDeleting(true)
    await run(() => api('DELETE', `/videos/${removing!.id}`))
    setDeleting(false)
    setRemoving(null)
  }

  return (
    <section>
      <div className="title">
        <h1>{t.videos.title}</h1>
      </div>
      <Card>
        <div className="upload-options">
          <Select
            label={t.videos.quality}
            options={QUALITIES.map((q) => ({ value: q, label: t.videos.qualities[q] }))}
            value={profile.quality}
            onValueChange={(q) => setProfile({ ...profile, quality: q as Quality })}
          />
          <Select
            label={t.videos.orientation}
            options={ORIENTATIONS.map((o) => ({ value: o, label: t.videos.orientations[o] }))}
            value={profile.orientation}
            onValueChange={(o) => setProfile({ ...profile, orientation: o as Orientation })}
          />
          <p className="muted">{t.videos.optionsHint}</p>
          <div className="wide">
            <FileUpload
              key={picked}
              multiple
              accept="video/*,.mkv"
              title={t.videos.dropTitle}
              onFilesChange={(files) => {
                if (!files.length) return
                uploads.add(files, profile)
                setPicked((n) => n + 1)
              }}
            />
          </div>
          <form className="wide import" onSubmit={importLink}>
            <Input
              label={t.videos.driveLink}
              type="url"
              required
              value={link}
              onValueChange={setLink}
              placeholder="https://drive.google.com/file/d/…"
            />
            <Button type="submit" variant="outline" leftIcon={<CloudDownload />} isLoading={importing}>
              {t.videos.import}
            </Button>
            <p className="muted">{t.videos.driveHint}</p>
          </form>
        </div>
      </Card>
      {uploads.uploads.map((u) => {
        const percent = Math.round(u.ratio * 100)
        return (
          <Card key={u.key}>
            <div className="upload-row">
              <div>
                <strong>{t.videos.uploading(u.name, percent)}</strong>
                {u.error ? (
                  <Alert variant="danger">{u.error}</Alert>
                ) : (
                  <>
                    <Progress value={percent} />
                    <small>
                      {u.bytesPerSecond && u.secondsLeft !== null
                        ? t.videos.speed(gigabytes(u.bytesPerSecond), length(u.secondsLeft))
                        : t.videos.waiting}
                    </small>
                  </>
                )}
              </div>
              <Button
                variant="ghost"
                aria-label={u.error ? t.videos.dismiss : t.videos.cancelUpload}
                title={u.error ? t.videos.dismiss : t.videos.cancelUpload}
                onClick={() => (u.error ? uploads.dismiss(u.key) : uploads.cancel(u.key))}
              >
                <X />
              </Button>
            </div>
          </Card>
        )
      })}
      {error && <Alert variant="danger">{error}</Alert>}
      {!videos.length && !uploads.active.length && <EmptyState icon={<Film />} title={t.videos.empty} />}
      {!!videos.length && !shown.length && <EmptyState title={t.videos.noMatch} />}
      <div className="video-grid">
        {shown.map((v) => (
          <VideoCard
            key={v.id}
            video={v}
            uploading={uploads.active.length > 0}
            onRemove={() => setRemoving(v)}
            onRetry={() => run(() => api('POST', `/videos/${v.id}/retry`))}
          />
        ))}
      </div>
      <AlertDialog
        open={removing !== null}
        variant="danger"
        title={removing ? t.videos.confirmDelete(removing.title) : ''}
        confirmLabel={t.delete}
        cancelLabel={t.cancel}
        isLoading={deleting}
        onCancel={() => setRemoving(null)}
        onConfirm={remove}
      />
    </section>
  )
}
