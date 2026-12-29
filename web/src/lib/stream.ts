import type { Stream } from '../api'
import type { Dictionary } from '../i18n/en'

export type State = keyof Dictionary['streamState']

/** What the badge shows: the process state if there is one, otherwise the intent. */
export const streamState = (s: Stream): State =>
  s.runtime?.state ?? (s.desired === 'live' ? 'connecting' : s.desired)

export const FILTERS = ['all', 'live', 'scheduled', 'stopped'] as const
export type Filter = (typeof FILTERS)[number]

/** Connecting, retrying and stopping streams count as live: they need watching. */
export const matches = (s: Stream, filter: Filter) => {
  if (filter === 'all') return true
  const state = streamState(s)
  return filter === 'scheduled' || filter === 'stopped' ? state === filter : state !== 'scheduled' && state !== 'stopped'
}

export const PLATFORMS = [
  { name: 'YouTube', url: 'rtmps://a.rtmps.youtube.com/live2' },
  { name: 'Facebook', url: 'rtmps://live-api-s.facebook.com:443/rtmp' },
  { name: '', url: '' }, // any other server
]

/** The unencrypted YouTube address older streams were saved with sends the key in the clear. */
export const secureUrl = (url: string) => (url === 'rtmp://a.rtmp.youtube.com/live2' ? PLATFORMS[0].url : url)

/** A short name for where a stream goes: the platform, or else the server's host. */
export function destination(rtmpUrl: string) {
  const host = rtmpUrl.split('://')[1]?.split(/[/:]/)[0] ?? ''
  if (/(^|\.)youtube\.com$/.test(host)) return 'YouTube'
  if (/(^|\.)(facebook\.com|fbcdn\.net)$/.test(host)) return 'Facebook'
  return host || rtmpUrl
}

/** Where the platform shows the broadcast itself, if it is a platform we know. */
export const studio = (rtmpUrl: string) =>
  ({
    YouTube: 'https://studio.youtube.com',
    Facebook: 'https://www.facebook.com/live/producer',
  })[destination(rtmpUrl)]
