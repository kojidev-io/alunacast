import { dictionary } from '../i18n'

export class ApiError extends Error {
  constructor(
    public status: number,
    message: string,
  ) {
    super(message)
  }
}

export async function api<T = void>(
  method: string,
  path: string,
  body?: unknown,
  signal?: AbortSignal,
): Promise<T> {
  const raw = body instanceof Blob
  const res = await fetch('/api' + path, {
    method,
    headers: body && !raw ? { 'content-type': 'application/json' } : undefined,
    body: raw ? body : body ? JSON.stringify(body) : undefined,
    signal,
  })
  const text = await res.text()
  if (!res.ok) {
    const { errors } = dictionary()
    let message = errors.requestFailed(res.status)
    try {
      // The server sends a code; anything unknown is shown as it came.
      const code: string | undefined = JSON.parse(text).error
      if (code) message = errors.codes[code as keyof typeof errors.codes] ?? code
    } catch {
      // Not JSON, for example an error page from the proxy.
    }
    throw new ApiError(res.status, message)
  }
  return (text ? JSON.parse(text) : undefined) as T
}
