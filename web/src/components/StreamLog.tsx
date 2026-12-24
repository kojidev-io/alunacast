import { useEffect, useState } from 'react'
import { useI18n } from '../i18n'
import { api } from '../api'

export function StreamLog({ id }: { id: number }) {
  const [lines, setLines] = useState<string[]>([])
  const { t } = useI18n()
  useEffect(() => {
    const load = () =>
      api<{ lines: string[] }>('GET', `/streams/${id}/logs`)
        .then((r) => setLines(r.lines))
        .catch(() => {})
    load()
    const timer = setInterval(load, 3000)
    return () => clearInterval(timer)
  }, [id])

  const text = lines.map((l) => {
    const cut = l.indexOf(' ')
    return `${new Date(Number(l.slice(0, cut)) * 1000).toLocaleTimeString(t.locale)}  ${l.slice(cut + 1)}`
  })
  return <pre>{text.join('\n') || t.streams.emptyLog}</pre>
}
