import type { ReactNode } from 'react'
import { useI18n, type Lang } from '../i18n'

// Drawn here because Windows shows flag emoji as two letters.
const FLAGS: Record<Lang, ReactNode> = {
  en: (
    <svg viewBox="0 0 60 40" preserveAspectRatio="xMidYMid slice">
      <path fill="#012169" d="M0 0h60v40H0z" />
      <path stroke="#fff" strokeWidth="8" d="M0 0l60 40M60 0L0 40" />
      <path stroke="#c8102e" strokeWidth="3" d="M0 0l60 40M60 0L0 40" />
      <path stroke="#fff" strokeWidth="13" d="M30 0v40M0 20h60" />
      <path stroke="#c8102e" strokeWidth="8" d="M30 0v40M0 20h60" />
    </svg>
  ),
  id: (
    <svg viewBox="0 0 60 40" preserveAspectRatio="xMidYMid slice">
      <path fill="#fff" d="M0 0h60v40H0z" />
      <path fill="#ce1126" d="M0 0h60v20H0z" />
    </svg>
  ),
}

const OPTIONS: { code: Lang; short: string; name: string }[] = [
  { code: 'en', short: 'EN', name: 'English' },
  { code: 'id', short: 'ID', name: 'Bahasa Indonesia' },
]

export function LanguageSelect() {
  const { lang, t, setLang } = useI18n()
  return (
    <div className="language" role="group" aria-label={t.language}>
      {OPTIONS.map(({ code, short, name }) => (
        <button
          key={code}
          type="button"
          title={name}
          aria-label={name}
          aria-pressed={lang === code}
          onClick={() => setLang(code)}
        >
          <span className="flag" aria-hidden="true">{FLAGS[code]}</span>
          <span>{short}</span>
        </button>
      ))}
    </div>
  )
}
