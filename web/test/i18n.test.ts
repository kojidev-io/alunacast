import { readdirSync, readFileSync } from 'node:fs'
import { describe, expect, it } from 'vitest'
import { en } from '../src/i18n/en'
import { id } from '../src/i18n/id'

const source = (dir: string) =>
  readdirSync(new URL(dir, import.meta.url))
    .map((name) => readFileSync(new URL(dir + name, import.meta.url), 'utf8'))
    .join('\n')

describe('error codes', () => {
  // Reads the Rust source, so a code added there without a translation fails here.
  const rust = source('../../backend/src/services/') + source('../../backend/src/api/')
  const sent = [
    ...rust.matchAll(/(?:ServiceError::\w+\(|ServiceError::NotFound => \(StatusCode::NOT_FOUND, |StatusCode::INTERNAL_SERVER_ERROR,\s*|Self::NotFound => \(StatusCode::NOT_FOUND, )"([a-z_]+)"/g),
  ].map((m) => m[1])

  it('finds the codes in the backend', () => {
    expect(sent).toContain('wrong_credentials')
    expect(sent).toContain('not_found')
    expect(sent).toContain('server_error')
    expect(sent.length).toBeGreaterThan(15)
  })

  it.each([['en', en], ['id', id]])('are all translated in %s', (_, dictionary) => {
    expect(sent.filter((code) => !(code in dictionary.errors.codes))).toEqual([])
  })
})
