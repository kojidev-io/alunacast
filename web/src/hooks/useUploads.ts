import { useEffect, useRef, useState } from 'react'
import { api, unfinished, uploadVideo, type Profile, type Video } from '../api'

export type Upload = {
  key: number
  name: string
  ratio: number
  /** Null until there is enough to measure. */
  bytesPerSecond: number | null
  secondsLeft: number | null
  error: string
}

/** Uploads one file after another. Lives above the pages, so switching page keeps it going. */
export function useUploads(videos: Video[], refresh: () => Promise<void>) {
  const [uploads, setUploads] = useState<Upload[]>([])
  const queue = useRef<Promise<unknown>>(Promise.resolve())
  const running = useRef(new Map<number, AbortController>())
  const nextKey = useRef(0)
  const active = uploads.filter((u) => !u.error)

  // Leaving the page would cut the upload short.
  useEffect(() => {
    if (!active.length) return
    const warn = (e: BeforeUnloadEvent) => e.preventDefault()
    addEventListener('beforeunload', warn)
    return () => removeEventListener('beforeunload', warn)
  }, [active.length])

  const patch = (key: number, change: Partial<Upload>) =>
    setUploads((all) => all.map((u) => (u.key === key ? { ...u, ...change } : u)))
  const drop = (key: number) => setUploads((all) => all.filter((u) => u.key !== key))

  async function send(key: number, file: File, profile: Profile, resume: number | undefined) {
    const stop = running.current.get(key)!
    if (stop.signal.aborted) return
    let id = resume
    let first: { at: number; ratio: number } | null = null
    try {
      await uploadVideo(
        file,
        (ratio) => {
          first ??= { at: Date.now(), ratio }
          const seconds = (Date.now() - first.at) / 1000
          const speed = seconds > 1 ? ((ratio - first.ratio) * file.size) / seconds : 0
          patch(key, {
            ratio,
            bytesPerSecond: speed || null,
            secondsLeft: speed ? ((1 - ratio) * file.size) / speed : null,
          })
        },
        profile,
        resume,
        { signal: stop.signal, onId: (created) => (id = created) },
      )
      drop(key)
    } catch (e) {
      if (stop.signal.aborted) {
        // Cancelling means the half-sent file is not wanted.
        if (id !== undefined) await api('DELETE', `/videos/${id}`).catch(() => {})
      } else {
        patch(key, { error: (e as Error).message })
      }
    }
    running.current.delete(key)
    await refresh()
  }

  function add(files: File[], profile: Profile) {
    for (const file of files) {
      const key = ++nextKey.current
      const resume = unfinished(videos, file)?.id
      running.current.set(key, new AbortController())
      setUploads((all) => [...all, { key, name: file.name, ratio: 0, bytesPerSecond: null, secondsLeft: null, error: '' }])
      queue.current = queue.current.then(() => send(key, file, profile, resume))
    }
  }

  function cancel(key: number) {
    running.current.get(key)?.abort()
    drop(key)
  }

  return { uploads, active, add, cancel, dismiss: drop }
}
