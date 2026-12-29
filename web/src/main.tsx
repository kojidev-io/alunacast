import '@fontsource-variable/inter'
import '@fontsource-variable/jetbrains-mono'
import '@kojidev-io/nirma-ui/styles.css'
import './styles/index.css'
import { StrictMode, type ReactNode } from 'react'
import { createRoot } from 'react-dom/client'
import { I18nProvider as UiText, ThemeProvider, ToastProvider } from '@kojidev-io/nirma-ui'
import { App } from './App'
import { I18nProvider, useI18n } from './i18n'
import { useSystemTheme } from './theme'

/** Gives nirma-ui the app's language and the system's light or dark mode. */
function Ui({ children }: { children: ReactNode }) {
  const { lang } = useI18n()
  const theme = useSystemTheme()
  return (
    <UiText locale={lang}>
      <ThemeProvider theme={theme}>
        <ToastProvider position="bottom-right">{children}</ToastProvider>
      </ThemeProvider>
    </UiText>
  )
}

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <I18nProvider>
      <Ui>
        <App />
      </Ui>
    </I18nProvider>
  </StrictMode>,
)
