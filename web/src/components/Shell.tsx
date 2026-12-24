import { Film, LayoutDashboard, PanelLeftClose, PanelLeftOpen, Radio, Search, Zap } from 'lucide-react'
import { LanguageSelect } from './LanguageSelect'
import { AccountMenu } from './AccountMenu'
import { useI18n } from '../i18n'
import { useState } from 'react'
import { api } from '../api'
import { useDashboardData } from '../hooks/useDashboardData'
import { usePage } from '../hooks/usePage'
import { useSidebar } from '../hooks/useSidebar'
import { streamState } from '../lib/stream'
import { DashboardPage } from '../pages/DashboardPage'
import { StreamsPage } from '../pages/StreamsPage'
import { VideosPage } from '../pages/VideosPage'

const PAGES = [
  { hash: '#dashboard', key: 'dashboard' as const, Icon: LayoutDashboard },
  { hash: '#stream', key: 'streams' as const, Icon: Radio },
  { hash: '#video', key: 'videos' as const, Icon: Film },
]

export function Shell({ version, onSignedOut }: { version: string; onSignedOut: () => void }) {
  const page = usePage(PAGES)
  const { t } = useI18n()
  const { streams, videos, system, offline, refresh } = useDashboardData(onSignedOut)
  const [query, setQuery] = useState('')
  const [collapsed, toggleSidebar] = useSidebar()
  const toggleLabel = collapsed ? t.sidebar.expand : t.sidebar.collapse
  const live = streams?.filter((s) => streamState(s) === 'live').length ?? 0
  const counts: Record<string, number> = { '#stream': streams?.length ?? 0, '#video': videos.length }
  const used = system ? Math.round((1 - system.disk_free / system.disk_total) * 100) : 0

  return (
    <div className={collapsed ? 'shell collapsed' : 'shell'}>
      <aside className="sidebar">
        <div className="brand">
          <span className="logo"><Zap /></span>
          <span className="brand-text">
            <strong>Alunacast</strong>
            <small>v{version}</small>
          </span>
        </div>
        <span className="nav-label" aria-hidden="true">{t.nav.menu}</span>
        <nav aria-label={t.nav.label}>
          {PAGES.map(({ hash, key, Icon }) => (
            <a key={hash} href={hash} title={t.nav[key]} aria-current={page === hash ? 'page' : undefined}>
              <Icon /> <span>{t.nav[key]}</span>
              {!!counts[hash] && <span className="count">{counts[hash]}</span>}
            </a>
          ))}
        </nav>
        <div className="side-status">
          <span className={live ? 'on-air live' : 'on-air'}>
            <i /> {live ? t.sidebar.live(live) : t.sidebar.offAir}
          </span>
          {system && (
            <>
              <span className="side-disk">
                {t.sidebar.disk} <b>{used}%</b>
              </span>
              <div className="track">
                <div className="fill blue" style={{ width: `${used}%` }} />
              </div>
            </>
          )}
        </div>
      </aside>
      <div className="content">
        <header className="topbar">
          <button
            className="ghost sidebar-toggle"
            title={toggleLabel}
            aria-label={toggleLabel}
            aria-expanded={!collapsed}
            onClick={toggleSidebar}
          >
            {collapsed ? <PanelLeftOpen /> : <PanelLeftClose />}
          </button>
          <div className="search">
            <Search />
            <input
              type="search"
              name="q"
              aria-label={t.search.label}
              placeholder={t.search.placeholder}
              value={query}
              onChange={(e) => {
                setQuery(e.target.value)
                // The stream list filters itself; elsewhere the results are on the dashboard.
                if (location.hash !== '#stream') location.hash = '#dashboard'
              }}
            />
          </div>
          <LanguageSelect />
          <AccountMenu onLogout={() => api('POST', '/auth/logout').finally(onSignedOut)} />
        </header>
        <main>
          {offline && <p className="error" role="alert">{t.errors.offline}</p>}
          {/* Pages stay mounted so an upload survives switching between them. */}
          <div hidden={page !== '#dashboard'}>
            {streams && <DashboardPage streams={streams} videos={videos} system={system} query={query} />}
          </div>
          <div hidden={page !== '#stream'}>
            {streams && <StreamsPage streams={streams} videos={videos} refresh={refresh} query={query} />}
          </div>
          <div hidden={page !== '#video'}>
            {streams && <VideosPage videos={videos} refresh={refresh} />}
          </div>
        </main>
      </div>
    </div>
  )
}
