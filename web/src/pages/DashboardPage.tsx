import { CalendarClock, Film, HardDrive, Plus, Radio } from 'lucide-react'
import { useI18n } from '../i18n'
import type { Stream, System, Video } from '../api'
import { LoadChart } from '../components/LoadChart'
import { StatCard } from '../components/StatCard'
import { StoragePanel } from '../components/StoragePanel'
import { StreamTable } from '../components/StreamTable'
import { gigabytes } from '../lib/format'
import { streamState } from '../lib/stream'

type Props = { streams: Stream[]; videos: Video[]; system: System | null; query: string }

export function DashboardPage({ streams, videos, system, query }: Props) {
  const { t } = useI18n()
  const live = streams.filter((s) => streamState(s) === 'live').length
  const troubled = streams.filter((s) => streamState(s) === 'retrying').length
  const scheduled = streams.filter((s) => s.desired === 'scheduled').length
  const ready = videos.filter((v) => v.status === 'ready').length
  const pending = videos.filter((v) => v.status === 'queued' || v.status === 'processing').length
  const used = system ? Math.round((1 - system.disk_free / system.disk_total) * 100) : 0

  return (
    <section className="overview">
      <div className="title">
        <div>
          <h1>Dashboard</h1>
          <p className="muted">{t.dashboard.subtitle}</p>
        </div>
        <a className="button" href="#stream"><Plus /> {t.dashboard.newStream}</a>
      </div>

      <div className="stats">
        <StatCard
          Icon={Radio}
          tone="blue"
          label={t.dashboard.liveStreams}
          value={String(live)}
          badge={troubled ? t.dashboard.troubled(troubled) : t.dashboard.ofTotal(streams.length)}
          badgeClass={troubled ? 'retrying' : live ? 'live' : ''}
        />
        <StatCard Icon={CalendarClock} tone="violet" label={t.dashboard.scheduled} value={String(scheduled)} />
        <StatCard
          Icon={Film}
          tone="orange"
          label={t.dashboard.readyVideos}
          value={String(ready)}
          badge={pending ? t.dashboard.processing(pending) : undefined}
          badgeClass="processing"
        />
        <StatCard
          Icon={HardDrive}
          tone="green"
          label={t.dashboard.freeDisk}
          value={system ? gigabytes(system.disk_free) : '–'}
          badge={system ? t.dashboard.used(used) : undefined}
          badgeClass={used >= 90 ? 'failed' : used >= 75 ? 'retrying' : 'live'}
        />
      </div>

      <div className="panels">
        <LoadChart samples={system?.load ?? []} />
        <StoragePanel videos={videos} system={system} />
      </div>

      <StreamTable streams={streams} query={query} />
    </section>
  )
}
