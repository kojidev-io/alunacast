import { Badge } from '@kojidev-io/nirma-ui'
import { useI18n } from '../i18n'
import type { State } from '../lib/stream'

export const TONES: Record<State, 'success' | 'primary' | 'warning' | 'default'> = {
  live: 'success',
  connecting: 'warning',
  retrying: 'warning',
  stopping: 'warning',
  scheduled: 'primary',
  stopped: 'default',
}

export function StateBadge({ state }: { state: State }) {
  const { t } = useI18n()
  return <Badge variant={TONES[state]} dot ping={state === 'live'}>{t.streamState[state]}</Badge>
}
