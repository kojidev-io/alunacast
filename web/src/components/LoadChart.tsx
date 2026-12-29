import { useState, type PointerEvent } from 'react'
import { Card } from '@kojidev-io/nirma-ui'
import { useI18n } from '../i18n'
import type { Sample } from '../api'

const SERIES = [
  { key: 'cpu', label: 'CPU' },
  { key: 'memory', label: 'RAM' },
] as const

const clockIn = (locale: string) => (s: number) =>
  new Date(s * 1000).toLocaleTimeString(locale, { hour: '2-digit', minute: '2-digit', second: '2-digit' })
const percent = (n: number) => `${Math.round(n)}%`

export function LoadChart({ samples }: { samples: Sample[] }) {
  const [hover, setHover] = useState<number | null>(null)
  const { t } = useI18n()
  const clock = clockIn(t.locale)
  const first = samples[0]
  const last = samples.at(-1)
  const span = first && last ? Math.max(1, last.at - first.at) : 1
  // Everything is positioned in percent of the plot, so it scales with the card.
  const x = (s: Sample) => ((s.at - first.at) / span) * 100
  const path = (key: 'cpu' | 'memory') =>
    samples.map((s, i) => `${i ? 'L' : 'M'}${x(s).toFixed(2)},${(100 - s[key]).toFixed(2)}`).join('')
  const active = hover !== null ? samples[hover] : undefined

  function track(e: PointerEvent<HTMLDivElement>) {
    const box = e.currentTarget.getBoundingClientRect()
    const at = ((e.clientX - box.left) / box.width) * 100
    let nearest = 0
    samples.forEach((s, i) => {
      if (Math.abs(x(s) - at) < Math.abs(x(samples[nearest]) - at)) nearest = i
    })
    setHover(nearest)
  }

  return (
    <Card className="chart">
      <div className="pad">
      <div className="panel-head">
        <h2>{t.chart.title}</h2>
        <div className="legend">
          {SERIES.map(({ key, label }) => (
            <span key={key}>
              <i className={key} /> {label} {last && <b>{percent(last[key])}</b>}
            </span>
          ))}
        </div>
      </div>
      {samples.length < 2 ? (
        <p className="chart-wait muted">{t.chart.collecting}</p>
      ) : (
        <>
          <div className="plot-row">
            <div className="y-axis muted" aria-hidden="true">
              <span>100%</span><span>50%</span><span>0%</span>
            </div>
            <div className="plot" onPointerMove={track} onPointerLeave={() => setHover(null)}>
              <svg viewBox="0 0 100 100" preserveAspectRatio="none" role="img" aria-label={t.chart.label}>
                <path className="area" d={`${path('cpu')}L100,100L0,100Z`} />
                {SERIES.map(({ key }) => <path key={key} className={`line ${key}`} d={path(key)} />)}
              </svg>
              {active && (
                <>
                  <span className="crosshair" style={{ left: `${x(active)}%` }} />
                  {SERIES.map(({ key }) => (
                    <i key={key} className={`dot ${key}`} style={{ left: `${x(active)}%`, top: `${100 - active[key]}%` }} />
                  ))}
                  <div className={`tooltip ${x(active) > 50 ? 'left' : ''}`} style={{ left: `${x(active)}%` }}>
                    <span>{clock(active.at)}</span>
                    {SERIES.map(({ key, label }) => <b key={key}>{label} {percent(active[key])}</b>)}
                  </div>
                </>
              )}
            </div>
          </div>
          <div className="x-axis muted">
            <span>{clock(first.at)}</span>
            <span>{clock(last!.at)}</span>
          </div>
          <details>
            <summary>{t.chart.showTable}</summary>
            <div className="table-scroll short">
              <table>
                <thead><tr><th>{t.chart.time}</th><th>CPU</th><th>RAM</th></tr></thead>
                <tbody>
                  {samples.slice(-12).reverse().map((s) => (
                    <tr key={s.at}><td>{clock(s.at)}</td><td>{percent(s.cpu)}</td><td>{percent(s.memory)}</td></tr>
                  ))}
                </tbody>
              </table>
            </div>
          </details>
        </>
      )}
      </div>
    </Card>
  )
}
