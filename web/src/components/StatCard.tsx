import type { LucideIcon } from 'lucide-react'

type Props = {
  Icon: LucideIcon
  tone: 'blue' | 'violet' | 'orange' | 'green'
  label: string
  value: string
  badge?: string
  badgeClass?: string
}

export function StatCard({ Icon, tone, label, value, badge, badgeClass = '' }: Props) {
  return (
    <div className="card stat">
      <div className="stat-top">
        <span className={`tile ${tone}`}><Icon /></span>
        {badge && <span className={`badge ${badgeClass}`}>{badge}</span>}
      </div>
      <span className="stat-label">{label}</span>
      <strong className="stat-value">{value}</strong>
    </div>
  )
}
