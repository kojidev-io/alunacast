import { ChevronDown, KeyRound, LogOut } from 'lucide-react'
import { useRef, useState } from 'react'
import { useI18n } from '../i18n'
import { PasswordDialog } from './PasswordDialog'

export function AccountMenu({ onLogout }: { onLogout: () => void }) {
  const [changingPassword, setChangingPassword] = useState(false)
  // A native popover closes by itself on Escape or a click elsewhere.
  const menu = useRef<HTMLDivElement>(null)
  const { t } = useI18n()

  function pick(action: () => void) {
    menu.current?.hidePopover()
    action()
  }

  return (
    <>
      <button className="ghost account" popoverTarget="account-menu" aria-label={t.account}>
        <span className="avatar" aria-hidden="true">A</span>
        <span className="user">Admin</span>
        <ChevronDown />
      </button>
      <div ref={menu} id="account-menu" className="account-menu" popover="auto">
        <button className="ghost" onClick={() => pick(() => setChangingPassword(true))}>
          <KeyRound /> {t.password.change}
        </button>
        <button className="ghost danger" onClick={() => pick(onLogout)}>
          <LogOut /> {t.logout}
        </button>
      </div>
      {changingPassword && <PasswordDialog onClose={() => setChangingPassword(false)} />}
    </>
  )
}
