import { useEffect, useRef, useState, type FormEvent } from 'react'
import { api } from '../api'
import { useI18n } from '../i18n'

export function PasswordDialog({ onClose }: { onClose: () => void }) {
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const [done, setDone] = useState(false)
  const dialog = useRef<HTMLDialogElement>(null)
  const { t } = useI18n()
  useEffect(() => {
    if (!dialog.current?.open) dialog.current?.showModal()
  }, [])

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

  const close = () => dialog.current?.close()

  return (
    <dialog ref={dialog} className="narrow" aria-labelledby="password-title" onClose={onClose}>
      <h2 id="password-title">{t.password.change}</h2>
      {done ? (
        <div className="form">
          <p className="wide" role="status">{t.password.done}</p>
          <div className="actions wide">
            <button type="button" onClick={close}>{t.password.close}</button>
          </div>
        </div>
      ) : (
        <form className="form" onSubmit={submit}>
          <label className="wide">
            {t.password.current}
            <input name="current_password" type="password" required autoComplete="current-password" />
          </label>
          <label className="wide">
            {t.password.new}
            <input name="new_password" type="password" required minLength={10} autoComplete="new-password" />
            <small className="muted">{t.login.passwordHint}</small>
          </label>
          <label className="wide">
            {t.password.repeat}
            <input name="repeat" type="password" required autoComplete="new-password" />
          </label>
          {error && <p className="error wide" role="alert">{error}</p>}
          <div className="actions wide">
            <button type="button" className="ghost" onClick={close}>{t.cancel}</button>
            <button disabled={busy}>{t.save}</button>
          </div>
        </form>
      )}
    </dialog>
  )
}
