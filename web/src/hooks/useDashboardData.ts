import { useCallback, useEffect, useState } from 'react'
import { ApiError, api, type Stream, type System, type Video } from '../api'

/** Polls everything the dashboard shows. */
export function useDashboardData(onSignedOut: () => void) {
  const [streams, setStreams] = useState<Stream[] | null>(null)
  const [videos, setVideos] = useState<Video[]>([])
  const [system, setSystem] = useState<System | null>(null)
  const [offline, setOffline] = useState(false)

  const refresh = useCallback(async () => {
    try {
      const [s, v, sys] = await Promise.all([
        api<Stream[]>('GET', '/streams'),
        api<Video[]>('GET', '/videos'),
        api<System>('GET', '/system'),
      ])
      setStreams(s)
      setVideos(v)
      setSystem(sys)
      setOffline(false)
    } catch (e) {
      if (e instanceof ApiError && e.status === 401) onSignedOut()
      else setOffline(true)
    }
  }, [onSignedOut])

  useEffect(() => {
    refresh()
    const timer = setInterval(() => !document.hidden && refresh(), 3000)
    return () => clearInterval(timer)
  }, [refresh])

  return { streams, videos, system, offline, refresh }
}
