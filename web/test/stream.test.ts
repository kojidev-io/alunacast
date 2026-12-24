import { describe, expect, it } from 'vitest'
import type { Stream } from '../src/api'
import { destination, streamState, studio } from '../src/lib/stream'

const stream = (changes: Partial<Stream>) => ({ desired: 'stopped', runtime: null, ...changes }) as Stream

describe('streamState', () => {
  it('shows the intent while no process exists', () => {
    expect(streamState(stream({}))).toBe('stopped')
    expect(streamState(stream({ desired: 'scheduled' }))).toBe('scheduled')
    expect(streamState(stream({ desired: 'live' }))).toBe('connecting')
  })

  it('prefers what the process reports', () => {
    const runtime = { state: 'retrying' as const, since: 0, reconnects: 1, last_error: null }
    expect(streamState(stream({ desired: 'live', runtime }))).toBe('retrying')
  })
})

describe('destination', () => {
  it('names the known platforms and shows the host of other servers', () => {
    expect(destination('rtmp://a.rtmp.youtube.com/live2')).toBe('YouTube')
    expect(destination('rtmps://live-api-s.facebook.com:443/rtmp')).toBe('Facebook')
    expect(destination('rtmp://youtube.com.example.org/live')).toBe('youtube.com.example.org')
  })
})

describe('studio', () => {
  it('links only the platforms we know', () => {
    expect(studio('rtmp://a.rtmp.youtube.com/live2')).toBe('https://studio.youtube.com')
    expect(studio('rtmp://example.org/live')).toBeUndefined()
  })
})
