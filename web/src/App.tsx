import { useCallback, useEffect, useState } from 'react'
import { useI18n } from './i18n'
import { api, type AuthStatus } from './api'
import { Shell } from './components/Shell'
import { LoginPage } from './pages/LoginPage'

export function App() {
  const [auth, setAuth] = useState<AuthStatus | null>(null)
  const [error, setError] = useState('')
  const { t } = useI18n()

  const check = useCallback(() => {
    api<AuthStatus>('GET', '/auth')
      .then((a) => {
        setAuth(a)
        setError('')
      })
      .catch((e) => setError(e.message))
  }, [])
  useEffect(check, [check])

  if (!auth) return <p className="center">{error || t.loading}</p>
  if (!auth.logged_in) return <LoginPage setup={auth.needs_setup} onDone={check} />
  return <Shell version={auth.version} onSignedOut={check} />
}
