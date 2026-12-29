import type { ReactNode } from 'react'
import { SegmentedControl } from '@kojidev-io/nirma-ui'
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

const label = (code: Lang, short: string, name: string) => ({
  value: code,
  label: (
    <span title={name}>
      <span className="flag" aria-hidden="true">{FLAGS[code]}</span>
      {short}
    </span>
  ),
})

const OPTIONS = [label('en', 'EN', 'English'), label('id', 'ID', 'Bahasa Indonesia')]

export function LanguageSelect() {
  const { lang, t, setLang } = useI18n()
  return (
    <div className="language">
      <SegmentedControl
        size="sm"
        aria-label={t.language}
        options={OPTIONS}
        value={lang}
        onValueChange={(v) => setLang(v as Lang)}
      />
    </div>
  )
}
