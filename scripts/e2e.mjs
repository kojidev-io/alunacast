// End-to-end check against a real FFmpeg and a local RTMP receiver.
// Usage: node scripts/e2e.mjs   (build web and cargo first; FFMPEG/FFPROBE may point to binaries)
// Runs its scenarios in parallel, each with its own server and data folder.
import assert from 'node:assert/strict'
import { spawn, spawnSync } from 'node:child_process'
import { createServer } from 'node:http'
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'

const FFMPEG = process.env.FFMPEG ?? 'ffmpeg'
const BIN = resolve(
  process.env.BIN ??
    join(import.meta.dirname, '../backend/target/debug/alunacast' + (process.platform === 'win32' ? '.exe' : '')),
)
const KEY = 'super-secret-key'
const root = mkdtempSync(join(tmpdir(), 'alunacast-e2e-'))
const children = new Set()
const sleep = (ms) => new Promise((r) => setTimeout(r, ms))

function start(cmd, args, opts = {}) {
  const p = spawn(cmd, args, { stdio: ['ignore', 'pipe', 'pipe'], ...opts })
  children.add(p)
  p.output = ''
  p.stdout.on('data', (d) => (p.output += d))
  p.stderr.on('data', (d) => (p.output += d))
  p.done = new Promise((r) => p.on('exit', r)).then(() => children.delete(p))
  return p
}
async function kill(p) {
  p.kill('SIGKILL')
  await p.done
}
async function until(what, fn, ms = 25000) {
  const end = Date.now() + ms
  for (;;) {
    const v = await fn()
    if (v) return v
    if (Date.now() > end) throw new Error('timeout: ' + what)
    await sleep(200)
  }
}

function makeVideo(name, args) {
  const file = join(root, name)
  const r = spawnSync(FFMPEG, ['-v', 'error', '-y', ...args, file])
  assert.equal(r.status, 0, String(r.stderr))
  return readFileSync(file)
}

class Server {
  constructor(name, port) {
    this.dir = join(root, name)
    this.base = `http://127.0.0.1:${port}`
    this.port = port
  }
  async boot() {
    this.proc = start(BIN, [], {
      env: { ...process.env, DATA_DIR: this.dir, BIND: `127.0.0.1:${this.port}`, NO_COLOR: '1', ...this.env },
    })
    await until('server up', () => fetch(this.base + '/healthz').then((r) => r.ok, () => false))
  }
  async call(method, path, body) {
    const raw = body instanceof Uint8Array
    const res = await fetch(this.base + '/api' + path, {
      method,
      headers: { cookie: this.cookie ?? '', ...(raw || !body ? {} : { 'content-type': 'application/json' }) },
      body: raw ? body : body && JSON.stringify(body),
    })
    const cookie = res.headers.get('set-cookie')
    if (cookie) this.cookie = cookie.split(';')[0]
    const text = await res.text()
    return { status: res.status, body: text ? JSON.parse(text) : null }
  }
  async ok(...a) {
    const r = await this.call(...a)
    assert.ok(r.status < 300, `${a[0]} ${a[1]}: ${r.status} ${JSON.stringify(r.body)}`)
    return r.body
  }
  async setup() {
    await this.boot()
    const token = await until('setup token', () => this.proc.output.match(/SETUP TOKEN: (\w+)/)?.[1])
    await this.ok('POST', '/auth/setup', { username: 'admin', password: 'password-123', setup_token: token })
  }
  async upload(bytes, title = 'v') {
    const { id } = await this.ok('POST', '/videos', { title, size: bytes.length })
    await this.ok('PATCH', `/videos/${id}/content?offset=0`, bytes)
    return id
  }
  async settled(id) {
    return until('video processed', async () =>
      (await this.ok('GET', '/videos')).find((v) => v.id === id && ['ready', 'failed'].includes(v.status)))
  }
  async addStream(video_id, port, extra = {}) {
    const body = { title: 's', video_id, rtmp_url: `rtmp://127.0.0.1:${port}/live`, stream_key: KEY, loop_video: true, ...extra }
    return (await this.ok('POST', '/streams', body)).id
  }
  stream(id) {
    return this.ok('GET', '/streams').then((l) => l.find((s) => s.id === id))
  }
  state(id, want, ms) {
    return until('state ' + want, async () => {
      const s = await this.stream(id)
      return (s.runtime?.state ?? s.desired) === want && s
    }, ms)
  }
}

const receiver = (port) =>
  start(FFMPEG, ['-v', 'info', '-listen', '1', '-i', `rtmp://127.0.0.1:${port}/live/${KEY}`, '-c', 'copy', '-f', 'null', '-'])

const h264 = (sec, gop = 50) => [
  '-f', 'lavfi', '-i', `testsrc2=s=320x240:r=25:d=${sec}`, '-f', 'lavfi', '-i', `sine=d=${sec}`,
  '-c:v', 'libx264', '-preset', 'ultrafast', '-pix_fmt', 'yuv420p', '-g', String(gop), '-c:a', 'aac', '-ar', '44100',
]

const scenarios = {
  async auth() {
    const s = new Server('auth', 18081)
    await s.boot()
    assert.equal((await s.call('GET', '/videos')).status, 401)
    assert.equal((await s.call('POST', '/auth/setup', { username: 'x', password: 'password-123', setup_token: 'no' })).status, 401)
    await kill(s.proc)
    await s.setup()
    assert.equal((await s.call('POST', '/auth/setup', { username: 'y', password: 'password-123', setup_token: 'no' })).status, 409)
    assert.equal((await s.call('GET', '/videos')).status, 200)
    await s.ok('POST', '/auth/logout')
    assert.equal((await s.call('GET', '/videos')).status, 401)
    assert.equal((await s.call('POST', '/auth/login', { username: 'admin', password: 'wrong' })).status, 401)
    await s.ok('POST', '/auth/login', { username: 'admin', password: 'password-123' })
    assert.equal((await s.call('GET', '/videos')).status, 200)
    const page = await fetch(s.base + '/').then((r) => r.text())
    // Only release builds embed the web app; development shows the server status.
    assert.match(page, /[\\/]release[\\/]/.test(BIN) ? /<div id="root">/ : /Alunacast backend/)
  },

  async media() {
    // Stands in for Google Drive: one shared file, everything else is a sign-in page.
    const shared = makeVideo('drive.mp4', h264(3))
    const drive = createServer((req, res) => {
      if (new URL(req.url, 'http://x').searchParams.get('id') !== 'shared-file-id') {
        res.writeHead(200, { 'content-type': 'text/html' }).end('<html>Sign in</html>')
        return
      }
      res.writeHead(200, {
        'content-type': 'video/mp4',
        'content-length': shared.length,
        'content-disposition': 'attachment; filename="from drive.mp4"',
      }).end(shared)
    })
    await new Promise((r) => drive.listen(0, '127.0.0.1', r))
    drive.unref()
    const s = new Server('media', 18082)
    s.env = { DRIVE_URL: `http://127.0.0.1:${drive.address().port}/download` }
    await s.setup()
    // Resumable upload: wrong offsets are refused and the server reports the right one.
    const wide = makeVideo('wide.mp4', h264(3))
    const made = await s.ok('POST', '/videos', { title: 'tall', size: wide.length, quality: '720p', orientation: 'portrait' })
    await s.ok('PATCH', `/videos/${made.id}/content?offset=0`, wide)
    const p = await s.settled(made.id)
    assert.deepEqual([p.status, p.width, p.height], ['ready', 720, 1280], p.error)
    const thumb = await fetch(`${s.base}/api/videos/${made.id}/thumbnail`, { headers: { cookie: s.cookie } })
    assert.equal(thumb.headers.get('content-type'), 'image/jpeg')
    assert.deepEqual([...new Uint8Array(await thumb.arrayBuffer()).slice(0, 2)], [0xff, 0xd8])
    await s.ok('DELETE', `/videos/${made.id}`)
    assert.equal((await s.call('GET', `/videos/${made.id}/thumbnail`)).status, 404)
    assert.equal((await s.call('POST', '/videos/import', { url: 'https://example.com/a.mp4' })).body.error, 'invalid_drive_link')
    assert.equal((await s.call('POST', '/videos/import', { url: 'https://drive.google.com/file/d/private-file-id/view' })).body.error, 'drive_not_public')
    const imported = await s.ok('POST', '/videos/import', { url: 'https://drive.google.com/file/d/shared-file-id/view', quality: '480p' })
    const d = await s.settled(imported.id)
    assert.deepEqual([d.status, d.title, d.quality], ['ready', 'from drive', '480p'], d.error)
    await s.ok('DELETE', `/videos/${imported.id}`)
    const unreadable = await s.settled(await s.upload(new TextEncoder().encode('not a video'), 'junk'))
    assert.deepEqual([unreadable.status, unreadable.error], ['failed', 'not_a_video'])
    await s.ok('DELETE', `/videos/${unreadable.id}`)
    const good = makeVideo('good.mp4', h264(6))
    const { id } = await s.ok('POST', '/videos', { title: 'good', size: good.length })
    const cut = good.length >> 1
    await s.ok('PATCH', `/videos/${id}/content?offset=0`, good.subarray(0, cut))
    assert.equal((await s.call('PATCH', `/videos/${id}/content?offset=0`, good.subarray(0, 10))).status, 409)
    assert.equal((await s.ok('GET', `/videos/${id}/content`)).offset, cut)
    await s.ok('PATCH', `/videos/${id}/content?offset=${cut}`, good.subarray(cut))
    // Large, non-H.264, silent; and a file that is no video at all.
    const big = await s.upload(makeVideo('big.mkv', ['-f', 'lavfi', '-i', 'testsrc2=s=2560x1440:r=25:d=2', '-c:v', 'mpeg4', '-q:v', '5']))
    const tall = await s.upload(makeVideo('tall.mkv', ['-f', 'lavfi', '-i', 'testsrc2=s=1440x2560:r=25:d=2', '-c:v', 'mpeg4', '-q:v', '5']))
    const sparse = await s.upload(makeVideo('sparse.mp4', h264(12, 1000)))
    const junk = await s.upload(Buffer.from('this is not a video'))
    assert.equal((await s.settled(id)).status, 'ready')
    const b = await s.settled(big)
    assert.deepEqual([b.status, b.width, b.height], ['ready', 1920, 1080], b.error)
    const t = await s.settled(tall)
    assert.deepEqual([t.status, t.width, t.height], ['ready', 1080, 1920], t.error)
    assert.equal((await s.settled(sparse)).status, 'ready')
    assert.equal((await s.settled(junk)).status, 'failed')
    // Sparse keyframes must have been re-encoded to one every 2 seconds.
    const probe = spawnSync(process.env.FFPROBE ?? 'ffprobe', ['-v', 'error', '-select_streams', 'v', '-skip_frame', 'nokey',
      '-show_entries', 'frame=pts_time', '-of', 'csv=p=0', join(s.dir, 'videos', `${sparse}.mp4`)])
    assert.equal(String(probe.stdout).trim().split(/\s+/).length, 6)
    assert.equal(readdirSync(join(s.dir, 'uploads')).length, 0)
  },

  async reconnect() {
    const s = new Server('reconnect', 18083)
    await s.setup()
    const video = await s.upload(makeVideo('loop.mp4', h264(3)))
    await s.settled(video)
    let rx = receiver(19353)
    await sleep(700)
    const id = await s.addStream(video, 19353)
    await s.ok('POST', `/streams/${id}/start`)
    await s.state(id, 'live')
    await sleep(5000) // longer than the video, so it must have looped
    assert.equal((await s.stream(id)).runtime.reconnects, 0)
    assert.equal((await s.call('DELETE', `/streams/${id}`)).status, 409)
    assert.equal((await s.call('DELETE', `/videos/${video}`)).status, 409)

    // The platform drops the connection.
    await kill(rx)
    await s.state(id, 'retrying')
    rx = receiver(19353)
    assert.ok((await s.state(id, 'live', 40000)).runtime.reconnects >= 1)

    // The server dies hard; the stream must come back without a click.
    await kill(s.proc)
    await kill(rx)
    rx = receiver(19353)
    await sleep(700)
    await s.boot()
    await s.state(id, 'live', 40000)

    await s.ok('POST', `/streams/${id}/stop`)
    await s.state(id, 'stopped')
    await until('receiver sees the end', () => rx.exitCode !== null)
    const { lines } = await s.ok('GET', `/streams/${id}/logs`)
    assert.ok(lines.length > 0)
    assert.ok(!(lines.join() + s.proc.output).includes(KEY), 'stream key leaked')
    assert.ok(!readFileSync(join(s.dir, 'alunacast.db')).includes(KEY), 'plaintext key in db')
    await s.ok('DELETE', `/streams/${id}`)
    await s.ok('DELETE', `/videos/${video}`)
    assert.ok(!existsSync(join(s.dir, 'videos', `${video}.mp4`)))
  },

  async schedule() {
    const s = new Server('schedule', 18084)
    await s.setup()
    const video = await s.upload(makeVideo('sched.mp4', h264(4)))
    await s.settled(video)
    const [a, b] = [receiver(19354), receiver(19355)]
    await sleep(700)
    const t = Math.floor(Date.now() / 1000)
    const timed = await s.addStream(video, 19354, { start_at: t + 4, end_at: t + 16 })
    const once = await s.addStream(video, 19355, { loop_video: false })
    assert.equal((await s.stream(timed)).desired, 'scheduled')
    await s.ok('POST', `/streams/${once}/start`)
    await s.state(timed, 'live')
    assert.ok(Date.now() / 1000 >= t + 4, 'started too early')
    await s.state(timed, 'stopped')
    assert.ok(Date.now() / 1000 >= t + 16, 'stopped too early')
    await s.state(once, 'stopped') // ends by itself
    await Promise.all([a, b].map((r) => until('receiver end', () => r.exitCode !== null)))
  },
}

const names = process.argv.length > 2 ? process.argv.slice(2) : Object.keys(scenarios)
const results = await Promise.allSettled(names.map(async (n) => {
  const t = Date.now()
  await scenarios[n]()
  return ((Date.now() - t) / 1000).toFixed(0)
}))
results.forEach((r, i) => {
  if (r.status === 'fulfilled') console.log(`ok    ${names[i]} (${r.value}s)`)
  else console.log(`FAIL  ${names[i]}\n${r.reason.stack}`)
})
await Promise.all([...children].map(kill))
await sleep(500)
rmSync(root, { recursive: true, force: true, maxRetries: 5 })
process.exit(results.some((r) => r.status === 'rejected') ? 1 : 0)
