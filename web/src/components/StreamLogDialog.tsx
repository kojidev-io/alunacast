import { Modal } from '@kojidev-io/nirma-ui'
import { useI18n } from '../i18n'
import { StreamLog } from './StreamLog'

export function StreamLogDialog({ id, title, onClose }: { id: number; title: string; onClose: () => void }) {
  const { t } = useI18n()
  return (
    <Modal open onClose={onClose} title={`${t.streams.log}: ${title}`} size="lg">
      <StreamLog id={id} />
    </Modal>
  )
}
