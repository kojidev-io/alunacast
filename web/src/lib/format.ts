import type { Dictionary } from '../i18n/en'

export const date = (s: number, locale: string) =>
  new Date(s * 1000).toLocaleString(locale, { dateStyle: 'medium', timeStyle: 'short' })

export function elapsed(since: number, unit: Dictionary['duration']) {
  const min = Math.max(0, Math.floor((Date.now() / 1000 - since) / 60))
  const [d, h, m] = [Math.floor(min / 1440), Math.floor(min / 60) % 24, min % 60]
  return [d && `${d} ${unit.day}`, h && `${h} ${unit.hour}`, `${m} ${unit.minute}`].filter(Boolean).join(' ')
}

export function length(sec: number) {
  const s = Math.round(sec)
  const parts = [Math.floor(s / 3600), Math.floor(s / 60) % 60, s % 60]
  return parts.map((n) => String(n).padStart(2, '0')).join(':')
}

/** Unix seconds to the local value of a datetime-local input. */
export function toInput(s: number | null | undefined) {
  if (!s) return ''
  const d = new Date(s * 1000)
  return new Date(d.getTime() - d.getTimezoneOffset() * 60000).toISOString().slice(0, 16)
}
export const fromInput = (v: FormDataEntryValue | null) =>
  v ? Math.floor(new Date(String(v)).getTime() / 1000) : null

/** A time worth putting back in the form: one that has passed would be refused. */
export const upcoming = (s: number | null | undefined) => (s && s > Date.now() / 1000 ? s : null)

export const gigabytes = (bytes: number) =>
  bytes < 1e9 ? `${(bytes / 1e6).toFixed(bytes ? 1 : 0)} MB` : `${(bytes / 1e9).toFixed(1)} GB`
