import { Film, LayoutDashboard, PanelLeftClose, PanelLeftOpen, Radio, Search, Upload, Zap } from 'lucide-react'
import { useState } from 'react'
import { Alert, Badge, Button, Input, Sidebar, SidebarItem, Skeleton } from '@kojidev-io/nirma-ui'
import { LanguageSelect } from './LanguageSelect'
import { AccountMenu } from './AccountMenu'
import { useI18n } from '../i18n'
import { api } from '../api'
import { useDashboardData } from '../hooks/useDashboardData'
import { usePage } from '../hooks/usePage'
import { useSidebar } from '../hooks/useSidebar'
import { useUploads } from '../hooks/useUploads'
import { streamState } from '../lib/stream'
import { useMediaQuery } from '../theme'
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
  const uploads = useUploads(videos, refresh)
  const [query, setQuery] = useState('')
  const [collapsed, toggleSidebar] = useSidebar()
  const phone = useMediaQuery('(max-width: 767px)')
  // The bottom bar on phones always shows the names.
  const compact = collapsed && !phone
  const toggleLabel = collapsed ? t.sidebar.expand : t.sidebar.collapse
  const live = streams?.filter((s) => streamState(s) === 'live').length ?? 0
  const counts: Record<string, number> = { '#stream': streams?.length ?? 0, '#video': videos.length }
  const used = system ? Math.round((1 - system.disk_free / system.disk_total) * 100) : 0

  function search(value: string) {
    setQuery(value)
    // The stream and video lists filter themselves; elsewhere the results are on the dashboard.
    if (location.hash !== '#stream' && location.hash !== '#video') location.hash = '#dashboard'
  }

  return (
    <div className="shell">
      <Sidebar
        className="app-sidebar"
        collapsed={compact}
        header={
          phone ? undefined : (
            <div className="brand">
              <span className="logo"><Zap /></span>
              {!compact && (
                <span className="brand-text">
                  <strong>Alunacast</strong>
                  <small>v{version}</small>
                </span>
              )}
            </div>
          )
        }
        footer={
          phone || compact ? undefined : (
            <div className="side-status">
              <span className={live ? 'on-air live' : 'on-air'}>
                <i /> {live ? t.sidebar.live(live) : t.sidebar.offAir}
              </span>
              {system && (
                <span className="side-disk">
                  {t.sidebar.disk} <b>{used}%</b>
                </span>
              )}
            </div>
          )
        }
      >
        {PAGES.map(({ hash, key, Icon }) => (
          <SidebarItem
            key={hash}
            href={hash}
            icon={<Icon />}
            active={page === hash}
            aria-label={t.nav[key]}
            badge={!phone && counts[hash] ? <Badge size="sm">{counts[hash]}</Badge> : undefined}
          >
            {t.nav[key]}
          </SidebarItem>
        ))}
      </Sidebar>
      <div className="content">
        <header className="topbar">
          <Button
            variant="ghost"
            className="sidebar-toggle"
            title={toggleLabel}
            aria-label={toggleLabel}
            aria-expanded={!collapsed}
            onClick={toggleSidebar}
          >
            {collapsed ? <PanelLeftOpen /> : <PanelLeftClose />}
          </Button>
          <div className="search">
            <Input
              type="search"
              name="q"
              leftIcon={<Search />}
              aria-label={t.search.label}
              placeholder={t.search.placeholder}
              value={query}
              onValueChange={search}
            />
          </div>
          {uploads.active.length > 0 && page !== '#video' && (
            <a className="upload-chip" href="#video">
              <Badge variant="primary" icon={<Upload />}>{t.videos.uploadingCount(uploads.active.length)}</Badge>
            </a>
          )}
          <LanguageSelect />
          <AccountMenu onLogout={() => api('POST', '/auth/logout').finally(onSignedOut)} />
        </header>
        <main>
          {offline && <Alert variant="danger">{t.errors.offline}</Alert>}
          {!streams && !offline && <Skeleton shape="rect" height={240} />}
          {/* Pages stay mounted so what you typed survives switching between them. */}
          <div hidden={page !== '#dashboard'}>
            {streams && <DashboardPage streams={streams} videos={videos} system={system} query={query} />}
          </div>
          <div hidden={page !== '#stream'}>
            {streams && <StreamsPage streams={streams} videos={videos} refresh={refresh} query={query} />}
          </div>
          <div hidden={page !== '#video'}>
            {streams && <VideosPage videos={videos} refresh={refresh} query={query} uploads={uploads} />}
          </div>
        </main>
      </div>
    </div>
  )
}
