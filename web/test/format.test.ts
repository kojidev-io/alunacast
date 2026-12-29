import { afterEach, describe, expect, it, vi } from 'vitest'
import { en } from '../src/i18n/en'
import { elapsed, fromInput, gigabytes, length, toInput, upcoming } from '../src/lib/format'

afterEach(() => vi.useRealTimers())

describe('format', () => {
  it('uses MB below one gigabyte', () => {
    expect(gigabytes(0)).toBe('0 MB')
    expect(gigabytes(900_000)).toBe('0.9 MB')
    expect(gigabytes(2_500_000_000)).toBe('2.5 GB')
  })

  it('writes a video length as hh:mm:ss', () => {
    expect(length(3725.4)).toBe('01:02:05')
  })

  it('leaves out days and hours that are zero', () => {
    vi.useFakeTimers({ now: 1_000_000_000 })
    const now = Date.now() / 1000
    expect(elapsed(now - 120, en.duration)).toBe('2 min')
    expect(elapsed(now - 90_060, en.duration)).toBe('1 d 1 h 1 min')
    expect(elapsed(now + 60, en.duration)).toBe('0 min')
  })

  it('round trips a datetime-local value', () => {
    const at = 1_798_000_020
    expect(fromInput(toInput(at))).toBe(at)
    expect(toInput(null)).toBe('')
    expect(fromInput('')).toBeNull()
  })

  it('drops a schedule time that has passed, so an old stream can still be saved', () => {
    vi.useFakeTimers({ now: 1_000_000_000 })
    expect(upcoming(999_000)).toBeNull()
    expect(upcoming(1_000_060)).toBe(1_000_060)
    expect(upcoming(null)).toBeNull()
  })
})
