// The i18n module reads these when it is first imported.
const store = new Map<string, string>([['lang', 'en']])
globalThis.localStorage = {
  getItem: (k: string) => store.get(k) ?? null,
  setItem: (k: string, v: string) => void store.set(k, v),
} as Storage
