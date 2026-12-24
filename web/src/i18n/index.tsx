import { createContext, useContext, useEffect, useState, type ReactNode } from 'react'
import { en, type Dictionary } from './en'
import { id } from './id'

const DICTIONARIES = { en, id }
export type Lang = keyof typeof DICTIONARIES

const STORAGE_KEY = 'lang'

function initial(): Lang {
  const saved = localStorage.getItem(STORAGE_KEY)
  if (saved === 'en' || saved === 'id') return saved
  return navigator.language.startsWith('id') ? 'id' : 'en'
}

// For code outside React, such as the API client.
let current: Dictionary = DICTIONARIES[initial()]
export const dictionary = () => current

const Context = createContext<{ lang: Lang; t: Dictionary; setLang: (lang: Lang) => void } | null>(null)

export function I18nProvider({ children }: { children: ReactNode }) {
  const [lang, setLang] = useState(initial)
  const t = DICTIONARIES[lang]
  current = t
  useEffect(() => {
    localStorage.setItem(STORAGE_KEY, lang)
    document.documentElement.lang = lang
  }, [lang])
  return <Context value={{ lang, t, setLang }}>{children}</Context>
}

export function useI18n() {
  const value = useContext(Context)
  if (!value) throw new Error('useI18n needs I18nProvider')
  return value
}
