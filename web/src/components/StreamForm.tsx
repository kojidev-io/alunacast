import { Eye, EyeOff } from 'lucide-react'
import { useState, type FormEvent } from 'react'
import { Alert, Button, Checkbox, Input, Modal, Select, useToast } from '@kojidev-io/nirma-ui'
import { useI18n } from '../i18n'
import { api, type Stream, type Video } from '../api'
import { fromInput, toInput, upcoming } from '../lib/format'
import { PLATFORMS, secureUrl } from '../lib/stream'

export function StreamForm({ stream, videos, onClose }: {
  stream: Stream | null
  videos: Video[]
  onClose: () => void
}) {
  const [url, setUrl] = useState(stream ? secureUrl(stream.rtmp_url) : PLATFORMS[0].url)
  const [videoId, setVideoId] = useState(String(stream?.video_id ?? videos[0]?.id ?? ''))
  const [loop, setLoop] = useState(stream?.loop_video ?? true)
  const [reveal, setReveal] = useState(false)
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const { t } = useI18n()
  const { toast } = useToast()
  const platform = PLATFORMS.find((p) => p.url === url)?.name ?? ''

  async function submit(e: FormEvent<HTMLFormElement>) {
    e.preventDefault()
    const f = new FormData(e.currentTarget)
    setBusy(true)
    setError('')
    try {
      await api(stream ? 'PUT' : 'POST', stream ? `/streams/${stream.id}` : '/streams', {
        title: f.get('title'),
        video_id: Number(videoId),
        rtmp_url: url,
        stream_key: f.get('stream_key'),
        loop_video: loop,
        start_at: fromInput(f.get('start_at')),
        end_at: fromInput(f.get('end_at')),
      })
      toast({ title: t.form.saved, variant: 'success' })
      onClose()
    } catch (err) {
      setError((err as Error).message)
      setBusy(false)
    }
  }

  return (
    <Modal open onClose={onClose} title={stream ? t.form.editTitle : t.form.newTitle} size="lg" closeOnOverlayClick={false}>
      <form className="stack" onSubmit={submit}>
        <div className="pair">
          <Input label={t.form.name} name="title" required defaultValue={stream?.title} />
          <Select
            label={t.form.video}
            options={videos.map((v) => ({ value: String(v.id), label: v.title }))}
            value={videoId}
            onValueChange={setVideoId}
          />
          <Select
            label={t.form.platform}
            options={PLATFORMS.map((p) => ({ value: p.name, label: p.name || t.form.otherPlatform }))}
            value={platform}
            onValueChange={(name) => setUrl(PLATFORMS.find((p) => p.name === name)!.url)}
          />
          <Input label={t.form.url} value={url} onValueChange={setUrl} required placeholder="rtmps://" />
        </div>
        <Input
          label={t.form.key}
          name="stream_key"
          type={reveal ? 'text' : 'password'}
          autoComplete="off"
          required={!stream}
          placeholder={stream ? t.form.keepKey : ''}
          helperText={t.form.keyHint}
          rightIcon={
            <Button type="button" size="sm" variant="ghost" aria-label={t.form.showKey} aria-pressed={reveal} onClick={() => setReveal(!reveal)}>
              {reveal ? <EyeOff /> : <Eye />}
            </Button>
          }
        />
        <div className="pair">
          <Input label={t.form.startAt} name="start_at" type="datetime-local" defaultValue={toInput(upcoming(stream?.start_at))} />
          <Input label={t.form.endAt} name="end_at" type="datetime-local" defaultValue={toInput(upcoming(stream?.end_at))} />
        </div>
        <Checkbox label={t.form.loop} checked={loop} onCheckedChange={setLoop} />
        {error && <Alert variant="danger">{error}</Alert>}
        <div className="actions end">
          <Button type="button" variant="ghost" onClick={onClose}>{t.cancel}</Button>
          <Button type="submit" isLoading={busy}>{t.save}</Button>
        </div>
      </form>
    </Modal>
  )
}
