import { useState, type FormEvent } from 'react'
import { Alert, Button, Input, Modal } from '@kojidev-io/nirma-ui'
import { api } from '../api'
import { useI18n } from '../i18n'

export function PasswordDialog({ onClose }: { onClose: () => void }) {
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const [done, setDone] = useState(false)
  const { t } = useI18n()

  async function submit(e: FormEvent<HTMLFormElement>) {
    e.preventDefault()
    const f = new FormData(e.currentTarget)
    if (f.get('new_password') !== f.get('repeat')) return setError(t.password.mismatch)
    setBusy(true)
    setError('')
    try {
      await api('PUT', '/password', {
        current_password: f.get('current_password'),
        new_password: f.get('new_password'),
      })
      setDone(true)
    } catch (err) {
      setError((err as Error).message)
    } finally {
      setBusy(false)
    }
  }

  return (
    <Modal open onClose={onClose} title={t.password.change} size="sm">
      {done ? (
        <div className="stack">
          <Alert variant="success">{t.password.done}</Alert>
          <div className="actions end">
            <Button onClick={onClose}>{t.password.close}</Button>
          </div>
        </div>
      ) : (
        <form className="stack" onSubmit={submit}>
          <Input label={t.password.current} name="current_password" type="password" required autoComplete="current-password" />
          <Input
            label={t.password.new}
            name="new_password"
            type="password"
            required
            minLength={10}
            autoComplete="new-password"
            helperText={t.login.passwordHint}
          />
          <Input label={t.password.repeat} name="repeat" type="password" required autoComplete="new-password" />
          {error && <Alert variant="danger">{error}</Alert>}
          <div className="actions end">
            <Button type="button" variant="ghost" onClick={onClose}>{t.cancel}</Button>
            <Button type="submit" isLoading={busy}>{t.save}</Button>
          </div>
        </form>
      )}
    </Modal>
  )
}
