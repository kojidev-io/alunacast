import type { LucideIcon } from 'lucide-react'
import { Badge, Stat } from '@kojidev-io/nirma-ui'

type Props = {
  Icon: LucideIcon
  tone: 'blue' | 'violet' | 'orange' | 'green'
  label: string
  value: string
  badge?: string
  badgeTone?: 'success' | 'warning' | 'danger' | 'default'
}

export function StatCard({ Icon, tone, label, value, badge, badgeTone = 'default' }: Props) {
  return (
    <Stat
      label={label}
      value={value}
      icon={<span className={`tile ${tone}`}><Icon /></span>}
      helper={badge ? <Badge variant={badgeTone}>{badge}</Badge> : undefined}
    />
  )
}
