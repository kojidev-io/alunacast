import { useEffect, useState } from 'react'
import { createTheme, themes, type ThemeConfig } from '@kojidev-io/nirma-ui'

/** The nirma-ui themes in the Alunacast colours of DESIGN.md. */
const brand = (base: ThemeConfig, colors: Partial<ThemeConfig['colors']>): ThemeConfig => ({
  ...createTheme(base, { name: `alunacast-${base.scheme}`, colors, font: 'inter' }),
  vars: { '--font-sans': "'Inter Variable', system-ui, sans-serif", '--font-display': "'Inter Variable', system-ui, sans-serif" },
})

const light = brand(themes.light, { primary: '#2563eb', base100: '#ffffff', base200: '#f3f4f6', content: '#111827', danger: '#dc2626' })
const dark = brand(themes.dark, { primary: '#3b82f6', base100: '#0f172a', base200: '#1e293b', content: '#f1f5f9' })

export function useMediaQuery(query: string) {
  const [matches, setMatches] = useState(() => matchMedia(query).matches)
  useEffect(() => {
    const list = matchMedia(query)
    const update = () => setMatches(list.matches)
    update()
    list.addEventListener('change', update)
    return () => list.removeEventListener('change', update)
  }, [query])
  return matches
}

export const useSystemTheme = () => (useMediaQuery('(prefers-color-scheme: dark)') ? dark : light)
