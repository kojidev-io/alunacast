import { useEffect, useRef } from 'react'
import { useI18n } from '../i18n'
import { StreamLog } from './StreamLog'

export function StreamLogDialog({ id, title, onClose }: { id: number; title: string; onClose: () => void }) {
  const { t } = useI18n()
  const dialog = useRef<HTMLDialogElement>(null)
  useEffect(() => {
    if (!dialog.current?.open) dialog.current?.showModal()
  }, [])
  return (
    <dialog ref={dialog} aria-labelledby="log-title" onClose={onClose}>
      <h3 id="log-title">{t.streams.log}: {title}</h3>
      <StreamLog id={id} />
      <div className="actions end">
        <button className="ghost" onClick={() => dialog.current?.close()}>{t.streams.close}</button>
      </div>
    </dialog>
  )
}
