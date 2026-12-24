import { ApiError, api } from './client'
import type { Profile } from './types'

const CHUNK = 8 * 1024 * 1024
const MAX_TRIES = 8

/** Uploads in chunks and continues from the server's offset after a dropped connection. */
export async function uploadVideo(file: File, onProgress: (ratio: number) => void, profile?: Profile) {
  const title = file.name.replace(/\.[^.]+$/, '') || file.name
  const { id } = await api<{ id: number }>('POST', '/videos', { title, size: file.size, ...profile })
  let offset = 0
  let tries = 0
  while (offset < file.size) {
    try {
      const chunk = file.slice(offset, offset + CHUNK)
      const res = await api<{ offset: number }>('PATCH', `/videos/${id}/content?offset=${offset}`, chunk)
      offset = res.offset
      tries = 0
      onProgress(offset / file.size)
    } catch (e) {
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
