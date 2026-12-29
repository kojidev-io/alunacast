import { useCallback, useEffect, useState } from 'react'
import { Alert, Button, Spinner } from '@kojidev-io/nirma-ui'
import { useI18n } from './i18n'
import { api, type AuthStatus } from './api'
import { Shell } from './components/Shell'
import { LoginPage } from './pages/LoginPage'

export function App() {
  const [auth, setAuth] = useState<AuthStatus | null>(null)
  const [error, setError] = useState('')
  const { t } = useI18n()

  const check = useCallback(() => {
    setError('')
    api<AuthStatus>('GET', '/auth')
      .then(setAuth)
      .catch((e) => setError(e.message))
  }, [])
  useEffect(check, [check])

  if (!auth)
    return (
      <div className="center">
        {error ? (
          <div className="stack" style={{ maxWidth: 360, margin: '0 auto', padding: 16 }}>
            <Alert variant="danger">{error}</Alert>
            <Button onClick={check}>{t.errors.retry}</Button>
          </div>
        ) : (
          <Spinner label={t.loading} />
        )}
      </div>
    )
  if (!auth.logged_in) return <LoginPage setup={auth.needs_setup} onDone={check} />
  return <Shell version={auth.version} onSignedOut={check} />
}
