import { CalendarClock, Film, HardDrive, Plus, Radio } from 'lucide-react'
import { Button } from '@kojidev-io/nirma-ui'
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
        <Button leftIcon={<Plus />} onClick={() => (location.hash = '#stream')}>
          {t.dashboard.newStream}
        </Button>
      </div>

      <div className="stats">
        <StatCard
          Icon={Radio}
          tone="blue"
          label={t.dashboard.liveStreams}
          value={String(live)}
          badge={troubled ? t.dashboard.troubled(troubled) : t.dashboard.ofTotal(streams.length)}
          badgeTone={troubled ? 'warning' : live ? 'success' : 'default'}
        />
        <StatCard Icon={CalendarClock} tone="violet" label={t.dashboard.scheduled} value={String(scheduled)} />
        <StatCard
          Icon={Film}
          tone="orange"
          label={t.dashboard.readyVideos}
          value={String(ready)}
          badge={pending ? t.dashboard.processing(pending) : undefined}
          badgeTone="warning"
        />
        <StatCard
          Icon={HardDrive}
          tone="green"
          label={t.dashboard.freeDisk}
          value={system ? gigabytes(system.disk_free) : '–'}
          badge={system ? t.dashboard.used(used) : undefined}
          badgeTone={used >= 90 ? 'danger' : used >= 75 ? 'warning' : 'success'}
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
