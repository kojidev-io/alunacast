# Alunacast

A self-hosted panel that streams your videos to YouTube, Facebook, or any other RTMP server, 24/7.
You run it on your own VPS, so your videos and stream keys stay with you.

**Contents:** [Features](#features) · [Install](#install-on-a-vps) · [Using it](#using-it) ·
[Configuration](#configuration) · [Passwords](#passwords) · [Backups and updates](#backups-and-updates) ·
[Development](#development) · [Architecture](#architecture) · [Status](#status)

## Features

- Resumable video upload. An interrupted upload continues where it stopped.
- Import from a Google Drive link: the server downloads the file itself.
- Each video is prepared once after upload, so streaming itself uses very little CPU.
- Choose quality (1080p, 720p, 480p) and orientation at upload; every video gets a preview picture.
- Looping streams that reconnect by themselves and resume after a server restart.
- Scheduled start and stop, and a live log per stream.
- Dashboard with CPU, memory, and disk usage.
- English and Indonesian interface, light and dark mode, works on phones.
- One admin account, stream keys encrypted on disk.

## Install on a VPS

You need Docker with Docker Compose. Copy this folder to the server, then run:

```sh
docker compose up -d --build
docker compose logs app | grep "SETUP TOKEN"
```

The app listens on `127.0.0.1:8080` of the VPS only. Set up nginx as below, then open your domain and
create the admin account with that token.

### nginx and HTTPS

Point a domain at the VPS and add this site to nginx:

```nginx
server {
    listen 80;
    server_name stream.example.com;

    # Uploads arrive in chunks of up to 16 MB; the nginx default is 1 MB.
    client_max_body_size 17m;

    location / {
        proxy_pass http://127.0.0.1:8080;
        proxy_set_header Host $host;
        proxy_set_header X-Forwarded-Proto $scheme;
    }
}
```

Reload nginx, then get a certificate, for example with `sudo certbot --nginx -d stream.example.com`.
Without HTTPS, your password and stream keys travel over plain HTTP.

### Small servers

Compiling Rust is slow and memory hungry on a small VPS. You can build the image once on a bigger machine,
push it to a registry, and set `ALUNACAST_IMAGE` in `.env` on each server. Then run
`docker compose pull && docker compose up -d --no-build`.

## Using it

1. **Videos:** pick a quality and orientation, upload a file, and wait until it shows **Ready**. A different
   shape is fitted with black bars. To change these settings for a video, upload it again.
2. **Streams:** create a stream, choose the video and the platform, and paste your stream key.
3. Press **Start**, or set a start and end time.

To import from Google Drive instead, share the file as **Anyone with the link** and paste the link on the
Videos page. A download that is cut off by a restart has to be started again.

The stream key comes from your platform's live streaming settings (YouTube Studio, Facebook Live Producer).
A video cannot be deleted while a stream uses it, and a running stream must be stopped before you edit it.

## Configuration

| Variable | Default | Meaning |
|---|---|---|
| `ALUNACAST_IMAGE` | `alunacast:local` | Image to run (in `.env`) |
| `DATA_DIR` | `data` (`/data` in Docker) | Database, videos, and secret key |
| `BIND` | `127.0.0.1:8080` (`0.0.0.0:8080` in Docker) | Address the server listens on |
| `FFMPEG`, `FFPROBE` | `ffmpeg`, `ffprobe` | Paths, if they are not on `PATH` |
| `DRIVE_URL` | Google's download address | Only changed by the end-to-end test |
| `RUST_LOG` | `info` | Log level |

## Passwords

To change your password, click your name in the top bar. Other devices are signed out.

If you are locked out, run this on the server. It prints a new random password and ends every session.

```sh
docker compose exec app alunacast reset-password

# without Docker, from the backend folder
cargo run -- reset-password
```

## Backups and updates

Everything lives in `./data`. To back it up, stop the app and copy the whole folder:

```sh
docker compose stop app
tar czf alunacast-backup.tar.gz data
docker compose start app
```

Keep `secret.key` with the database. Without it, saved stream keys cannot be decrypted.

To update, get the new code and run `docker compose up -d --build`. Running streams stop for a moment and
then reconnect, and a looping video starts again from the beginning.

## Development

The backend and the web app run separately while you develop.

**Requirements:** a recent stable Rust, Node.js 22.12 or newer, and FFmpeg (with `ffprobe`).
If FFmpeg is missing, see [Installing FFmpeg](#installing-ffmpeg).

```sh
# terminal 1: API on http://localhost:8080
cd backend
cargo run

# terminal 2: web app on http://localhost:5173
cd web
npm install
npm run dev
```

Open the web app on port **5173**. Port 8080 shows a status page for the backend (database, FFmpeg, disk,
streams), also available as JSON at `/health`. The status page exists only in development builds.

A release build embeds the web app into a single binary and serves everything from one port. Docker does
this for you. To build it by hand, run `npm run build` in `web`, then `cargo build --release` in `backend`.

### Installing FFmpeg

Check first. Both commands should print a version:

```sh
ffmpeg -version
ffprobe -version
```

If they are not found, install FFmpeg (`ffprobe` comes with it):

| System | Command |
|---|---|
| Windows | `winget install Gyan.FFmpeg` |
| macOS ([Homebrew](https://brew.sh)) | `brew install ffmpeg` |
| Ubuntu, Debian | `sudo apt update && sudo apt install ffmpeg` |

Then **open a new terminal** so it picks up the new `PATH`. In VS Code, close and reopen the whole
application. Check the version again and restart `cargo run`; the status page on port 8080 shows whether the
server found FFmpeg.

To use a copy that is not on `PATH`, point to it instead:

```powershell
$env:FFMPEG = "C:\ffmpeg\bin\ffmpeg.exe"
$env:FFPROBE = "C:\ffmpeg\bin\ffprobe.exe"
cargo run
```

With Docker there is nothing to install: the image includes FFmpeg.

### Tests

Run each line from the project root.

```sh
(cd web && npm test)                                     # frontend unit tests
(cd backend && cargo test)                               # backend tests, no FFmpeg needed
(cd backend && cargo build) && node scripts/e2e.mjs      # end to end, needs FFmpeg
```

## Architecture

A Rust server (Axum, Tokio, SQLite) with a React frontend. FFmpeg runs as a child process.

- The database stores what you want for each stream (`desired`): `stopped`, `scheduled`, or `live`.
- The **supervisor** keeps one FFmpeg process per `live` stream, reconnects when it drops, and starts
  everything again after a restart.
- The **media worker** prepares each video after upload, so streaming only needs `-c copy`.

```
backend/
  migrations/         database schema
  src/api/            controllers: routes, requests, responses
  src/services/       business rules and their errors (no HTTP)
  src/repositories/   all SQL
  src/models/         rows shared between layers
  src/workers/        stream supervisor, video processor, load sampler
  src/infra/          database and encryption
  test/               backend tests
web/
  src/api/            HTTP client, types, upload
  src/pages/          one file per screen
  src/components/     cards, forms, menus, charts
  src/i18n/           translations
  src/hooks/          data polling, routing, sidebar
  src/lib/            formatting helpers
  src/styles/         CSS, following DESIGN.md
  test/               frontend tests
scripts/              end-to-end test
```

The API returns error codes and the web app translates them. Add new text to `web/src/i18n/en.ts`
first: a translation missing from `id.ts` fails the build. FFmpeg output and stream logs are in English.

## Status

Early version. The automated tests stream to a local RTMP receiver. These have **not** been verified yet,
so test them before relying on Alunacast:

- the Docker image and Compose setup;
- importing from the real Google Drive (the tests use a local stand-in);
- streaming to YouTube or Facebook with a real stream key;
- running for several days without a break.
