import { ArrowRight } from 'lucide-react'
import { useI18n } from '../i18n'
import type { System, Video } from '../api'
import { gigabytes } from '../lib/format'

export function StoragePanel({ videos, system }: { videos: Video[]; system: System | null }) {
  const { t } = useI18n()
  const ready = videos.reduce((sum, v) => sum + (v.status === 'ready' ? (v.size ?? 0) : 0), 0)
  // Unfinished videos still hold their original upload.
  const waiting = videos.reduce((sum, v) => sum + (v.status === 'ready' ? 0 : v.upload_size), 0)
  const used = system ? system.disk_total - system.disk_free : 0
  const rows = [
    { label: t.storage.ready, bytes: ready, tone: 'blue' },
    { label: t.storage.pending, bytes: waiting, tone: 'orange' },
    { label: t.storage.other, bytes: Math.max(0, used - ready - waiting), tone: 'violet' },
    { label: t.storage.free, bytes: system?.disk_free ?? 0, tone: 'green' },
  ]

  return (
    <div className="card storage">
      <div className="panel-head">
        <h2>{t.storage.title}</h2>
        {system && <span className="muted">{gigabytes(system.disk_total)}</span>}
      </div>
      {rows.map(({ label, bytes, tone }) => {
        const share = system ? (bytes / system.disk_total) * 100 : 0
        return (
          <div key={label} className="meter">
            <span>{label}</span>
            <span className="muted">{gigabytes(bytes)}</span>
            <div className="track"><div className={`fill ${tone}`} style={{ width: `${Math.min(100, share)}%` }} /></div>
          </div>
        )
      })}
      <a className="more" href="#video">{t.storage.manage} <ArrowRight /></a>
    </div>
  )
}
