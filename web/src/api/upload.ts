import { ApiError, api } from './client'
import type { Profile, Video } from './types'

const CHUNK = 8 * 1024 * 1024
const MAX_TRIES = 8

const titleOf = (file: File) => file.name.replace(/\.[^.]+$/, '') || file.name

/** The upload this file was part of, if it was cut off by a reload or a closed tab. */
export function unfinished(videos: Video[], file: File) {
  const title = titleOf(file).trim()
  return videos.find((v) => v.status === 'uploading' && v.upload_size === file.size && v.title === title)
}

/**
 * Uploads in chunks and continues from the server's offset after a dropped connection.
 * `resume` is the id of an unfinished upload of the same file.
 */
export async function uploadVideo(
  file: File,
  onProgress: (ratio: number) => void,
  profile?: Profile,
  resume?: number,
  { signal, onId }: { signal?: AbortSignal; onId?: (id: number) => void } = {},
) {
  // Not abortable: an id that never arrives could not be cleaned up.
  const id = resume
    ?? (await api<{ id: number }>('POST', '/videos', { title: titleOf(file), size: file.size, ...profile })).id
  onId?.(id)
  let offset = 0
  if (resume !== undefined) {
    offset = (await api<{ offset: number }>('GET', `/videos/${id}/content`)).offset
    onProgress(offset / file.size)
  }
  let tries = 0
  while (offset < file.size) {
    signal?.throwIfAborted()
    try {
      const chunk = file.slice(offset, offset + CHUNK)
      const res = await api<{ offset: number }>('PATCH', `/videos/${id}/content?offset=${offset}`, chunk, signal)
      offset = res.offset
      tries = 0
      onProgress(offset / file.size)
    } catch (e) {
      signal?.throwIfAborted()
      const permanent = e instanceof ApiError && e.status < 500 && e.status !== 409
      if (permanent || ++tries >= MAX_TRIES) throw e
      await new Promise((r) => setTimeout(r, Math.min(1000 * 2 ** tries, 15000)))
      const seen = await api<{ offset: number }>('GET', `/videos/${id}/content`).catch((err) => {
        // The last chunk landed but its reply was lost: no longer 'uploading'.
        if (err instanceof ApiError && err.status === 404) return { offset: file.size }
        return { offset }
      })
      offset = seen.offset
    }
  }
}
