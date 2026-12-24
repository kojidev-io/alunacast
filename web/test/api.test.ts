import { afterEach, describe, expect, it, vi } from 'vitest'
import { api } from '../src/api/client'
import { uploadVideo } from '../src/api/upload'

const reply = (status: number, body?: unknown) =>
  new Response(body === undefined ? null : typeof body === 'string' ? body : JSON.stringify(body), { status })

const server = (...replies: (Response | Error)[]) => {
  const fetch = vi.fn(async (_url: string, _init?: RequestInit) => {
    const next = replies.shift()!
    if (next instanceof Error) throw next
    return next
  })
  vi.stubGlobal('fetch', fetch)
  return fetch
}

afterEach(() => {
  vi.unstubAllGlobals()
  vi.useRealTimers()
})

describe('api', () => {
  it('translates the error code', async () => {
    server(reply(401, { error: 'wrong_credentials' }))
    await expect(api('POST', '/auth/login', {})).rejects.toMatchObject({
      status: 401,
      message: 'Wrong username or password',
    })
  })

  it('copes with an error that is not JSON', async () => {
    server(reply(502, '<html>bad gateway</html>'))
    await expect(api('GET', '/streams')).rejects.toThrow('Request failed (502)')
  })

  it('accepts an empty reply', async () => {
    server(reply(204))
    await expect(api('POST', '/auth/logout')).resolves.toBeUndefined()
  })
})

describe('uploadVideo', () => {
  const file = new File(['abcdef'], 'clip.mp4')

  it('continues from the offset the server has', async () => {
    vi.useFakeTimers()
    const fetch = server(
      reply(200, { id: 7 }),
      new TypeError('connection lost'),
      reply(200, { offset: 4 }),
      reply(200, { offset: 6 }),
    )
    const progress = vi.fn()
    const done = uploadVideo(file, progress)
    await vi.runAllTimersAsync()
    await done
    expect(fetch.mock.calls.at(-1)![0]).toBe('/api/videos/7/content?offset=4')
    expect(progress).toHaveBeenLastCalledWith(1)
  })

  it('gives up at once when the server rejects the file', async () => {
    const fetch = server(reply(507, { error: 'not_enough_disk' }))
    await expect(uploadVideo(file, () => {})).rejects.toThrow('Not enough disk space')
    expect(fetch).toHaveBeenCalledTimes(1)
  })
})
