import { useEffect, useRef, useState, type FormEvent } from 'react'
import { useI18n } from '../i18n'
import { api, type Stream, type Video } from '../api'
import { fromInput, toInput } from '../lib/format'
import { PLATFORMS } from '../lib/stream'

export function StreamForm({ stream, videos, onClose }: {
  stream: Stream | null
  videos: Video[]
  onClose: () => void
}) {
  const [url, setUrl] = useState(stream?.rtmp_url ?? PLATFORMS[0].url)
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const { t } = useI18n()
  const dialog = useRef<HTMLDialogElement>(null)
  // Native modal: brings the focus trap and Escape with it.
  useEffect(() => {
    if (!dialog.current?.open) dialog.current?.showModal()
  }, [])
  const platform = PLATFORMS.find((p) => p.url === url)?.name ?? ''

  async function submit(e: FormEvent<HTMLFormElement>) {
    e.preventDefault()
    const f = new FormData(e.currentTarget)
    setBusy(true)
    setError('')
    try {
      await api(stream ? 'PUT' : 'POST', stream ? `/streams/${stream.id}` : '/streams', {
        title: f.get('title'),
        video_id: Number(f.get('video_id')),
        rtmp_url: url,
        stream_key: f.get('stream_key'),
        loop_video: f.get('loop_video') === 'on',
        start_at: fromInput(f.get('start_at')),
        end_at: fromInput(f.get('end_at')),
      })
      dialog.current?.close()
    } catch (err) {
      setError((err as Error).message)
      setBusy(false)
    }
  }

  return (
    <dialog ref={dialog} aria-labelledby="form-title" onClose={onClose}>
      <h2 id="form-title">{stream ? t.form.editTitle : t.form.newTitle}</h2>
      <form className="form" onSubmit={submit}>
        <label>
          {t.form.name}
          <input name="title" required defaultValue={stream?.title} />
        </label>
        <label>
          {t.form.video}
          <select name="video_id" defaultValue={stream?.video_id}>
            {videos.map((v) => <option key={v.id} value={v.id}>{v.title}</option>)}
          </select>
        </label>
        <label>
          {t.form.platform}
          <select
            value={platform}
            onChange={(e) => setUrl(PLATFORMS.find((p) => p.name === e.target.value)!.url)}
          >
            {PLATFORMS.map((p) => (
              <option key={p.name} value={p.name}>{p.name || t.form.otherPlatform}</option>
            ))}
          </select>
        </label>
        <label>
          {t.form.url}
          <input value={url} onChange={(e) => setUrl(e.target.value)} required placeholder="rtmp://" />
        </label>
        <label className="wide">
          {t.form.key}
          <input
            name="stream_key"
            type="password"
            autoComplete="off"
            required={!stream}
            placeholder={stream ? t.form.keepKey : ''}
          />
        </label>
        <label>
          {t.form.startAt}
          <input name="start_at" type="datetime-local" defaultValue={toInput(stream?.start_at)} />
        </label>
        <label>
          {t.form.endAt}
          <input name="end_at" type="datetime-local" defaultValue={toInput(stream?.end_at)} />
        </label>
        <label className="check wide">
          <input name="loop_video" type="checkbox" defaultChecked={stream?.loop_video ?? true} />
          {t.form.loop}
        </label>
        {error && <p className="error wide" role="alert">{error}</p>}
        <div className="actions wide">
          <button type="button" className="ghost" onClick={() => dialog.current?.close()}>{t.cancel}</button>
          <button disabled={busy}>{t.save}</button>
        </div>
      </form>
    </dialog>
  )
}
