import { useEffect, useLayoutEffect, useRef, useState } from 'react'
import { CopyButton } from '@kojidev-io/nirma-ui'
import { useI18n } from '../i18n'
import { api } from '../api'

export function StreamLog({ id }: { id: number }) {
  const [lines, setLines] = useState<string[]>([])
  const box = useRef<HTMLPreElement>(null)
  // Follows the newest line unless the reader has scrolled up.
  const follow = useRef(true)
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

  const text = lines
    .map((l) => {
      const cut = l.indexOf(' ')
      return `${new Date(Number(l.slice(0, cut)) * 1000).toLocaleTimeString(t.locale)}  ${l.slice(cut + 1)}`
    })
    .join('\n')

  useLayoutEffect(() => {
    if (follow.current && box.current) box.current.scrollTop = box.current.scrollHeight
  }, [text])

  return (
    <div className="stack">
      <pre
        ref={box}
        className="log"
        onScroll={(e) => {
          const el = e.currentTarget
          follow.current = el.scrollHeight - el.scrollTop - el.clientHeight < 24
        }}
      >
        {text || t.streams.emptyLog}
      </pre>
      {text && (
        <div className="actions">
          <CopyButton value={text} label={t.streams.copyLog} copiedLabel={t.streams.copied} />
        </div>
      )}
    </div>
  )
}
