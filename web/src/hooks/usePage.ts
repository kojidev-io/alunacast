import { useEffect, useState } from 'react'

const currentPage = (pages: readonly { hash: string }[]) =>
  pages.find((p) => p.hash === location.hash)?.hash ?? pages[0].hash

export function usePage(pages: readonly { hash: string }[]) {
  const [page, setPage] = useState(() => currentPage(pages))
  useEffect(() => {
    const update = () => setPage(currentPage(pages))
    addEventListener('hashchange', update)
    return () => removeEventListener('hashchange', update)
  }, [pages])
  return page
}
