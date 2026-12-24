import { CalendarClock, Eye, EyeOff, KeyRound, Lock, RefreshCw, Repeat, User, Zap } from 'lucide-react'
import { LanguageSelect } from '../components/LanguageSelect'
import { useI18n } from '../i18n'
import { useState, type FormEvent } from 'react'
import { api } from '../api'

const FEATURES = [
  { Icon: Repeat, key: 'loop' },
  { Icon: RefreshCw, key: 'reconnect' },
  { Icon: CalendarClock, key: 'schedule' },
] as const

export function LoginPage({ setup, onDone }: { setup: boolean; onDone: () => void }) {
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const [reveal, setReveal] = useState(false)
  const { t } = useI18n()

  async function submit(e: FormEvent<HTMLFormElement>) {
    e.preventDefault()
    const data = Object.fromEntries(new FormData(e.currentTarget))
    setBusy(true)
    setError('')
    try {
      await api('POST', setup ? '/auth/setup' : '/auth/login', data)
      onDone()
    } catch (err) {
      setError((err as Error).message)
    } finally {
      setBusy(false)
    }
  }

  return (
    <div className="auth">
      <aside className="auth-hero">
        <div className="auth-brand">
          <span className="logo"><Zap /></span> Alunacast
        </div>
        <div className="auth-pitch">
          <h1>{t.login.headline}</h1>
          <ul>
            {FEATURES.map(({ Icon, key }) => (
              <li key={key}>
                <span className="auth-icon"><Icon /></span>
                <div>
                  <strong>{t.login.features[key].title}</strong>
                  <p>{t.login.features[key].text}</p>
                </div>
              </li>
            ))}
          </ul>
        </div>
        <small>{t.login.footer}</small>
      </aside>

      <main className="auth-main">
        <LanguageSelect />
        <form className="card login" onSubmit={submit}>
          <div>
            <h2>{setup ? t.login.setupTitle : t.login.title}</h2>
            <p className="muted">
              {setup ? t.login.setupIntro : t.login.intro}
            </p>
          </div>
          {setup && (
            <label>
              {t.login.setupToken}
              <span className="field">
                <KeyRound />
                <input name="setup_token" required autoComplete="off" />
              </span>
              <small className="muted">{t.login.setupTokenHint}</small>
            </label>
          )}
          <label>
            {t.login.username}
            <span className="field">
              <User />
              <input name="username" required autoComplete="username" autoFocus={!setup} />
            </span>
          </label>
          <div className="password">
            <label htmlFor="password">{t.login.password}</label>
            <span className="field">
              <Lock />
              <input
                id="password"
                name="password"
                type={reveal ? 'text' : 'password'}
                required
                minLength={setup ? 10 : undefined}
                autoComplete={setup ? 'new-password' : 'current-password'}
              />
              <button
                type="button"
                className="ghost reveal"
                aria-label={t.login.showPassword}
                aria-pressed={reveal}
                onClick={() => setReveal(!reveal)}
              >
                {reveal ? <EyeOff /> : <Eye />}
              </button>
            </span>
            {setup && <small className="muted">{t.login.passwordHint}</small>}
          </div>
          {error && <p className="error" role="alert">{error}</p>}
          <button className="submit" disabled={busy}>
            {busy ? t.login.busy : setup ? t.login.create : t.login.signIn}
          </button>
          {!setup && (
            <small className="muted forgot">
              {t.password.forgot} <code>alunacast reset-password</code>
            </small>
          )}
        </form>
      </main>
    </div>
  )
}
