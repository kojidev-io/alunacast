import { useState } from 'react'

const STORAGE_KEY = 'sidebar'

/** Whether the sidebar shows icons only. Remembered; narrow screens start collapsed. */
export function useSidebar() {
  const [collapsed, setCollapsed] = useState(() => {
    const saved = localStorage.getItem(STORAGE_KEY)
    return saved ? saved === 'collapsed' : innerWidth < 1024
  })
  function toggle() {
    localStorage.setItem(STORAGE_KEY, collapsed ? 'expanded' : 'collapsed')
    setCollapsed(!collapsed)
  }
  return [collapsed, toggle] as const
}
