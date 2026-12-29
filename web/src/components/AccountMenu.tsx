import { ChevronDown, KeyRound, LogOut } from 'lucide-react'
import { useState } from 'react'
import { Avatar, Button, DropdownMenu } from '@kojidev-io/nirma-ui'
import { useI18n } from '../i18n'
import { PasswordDialog } from './PasswordDialog'

export function AccountMenu({ onLogout }: { onLogout: () => void }) {
  const [changingPassword, setChangingPassword] = useState(false)
  const { t } = useI18n()

  return (
    <>
      <DropdownMenu
        align="end"
        items={[
          { label: t.password.change, icon: <KeyRound />, onSelect: () => setChangingPassword(true) },
          { label: t.logout, icon: <LogOut />, danger: true, onSelect: onLogout },
        ]}
      >
        <Button variant="ghost" aria-label={t.account}>
          <Avatar size="sm" fallback="A" />
          <span className="avatar-label">Admin</span>
          <ChevronDown />
        </Button>
      </DropdownMenu>
      {changingPassword && <PasswordDialog onClose={() => setChangingPassword(false)} />}
    </>
  )
}
