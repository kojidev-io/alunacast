# Alunacast

A self-hosted panel that streams your videos to YouTube, Facebook, or any other RTMP server, 24/7.
You run it on your own VPS, so your videos and stream keys stay with you.

**Contents:** [Features](#features) · [Install](#install-on-a-vps) · [First stream](#your-first-stream) ·
[Alerts](#alerts) · [Passwords](#passwords) · [Backups and updates](#backups-and-updates) ·
[Troubleshooting](#troubleshooting) · [Configuration](#configuration) · [Development](#development) ·
[Architecture](#architecture) · [Status](#status)

## Features

- Upload videos in the browser, or import them from a Google Drive link. An interrupted upload continues
  where it stopped.
- Each video is prepared once after upload, so streaming itself uses very little CPU.
- Choose quality (1080p, 720p, 480p) and orientation; every video gets a preview picture.
- Looping streams that reconnect by themselves and resume after a server restart.
- Scheduled start and stop, and a log per stream that is kept across restarts.
- Optional Telegram alert when a stream stays down.
- Dashboard with CPU, memory, and disk usage.
- English and Indonesian interface, light and dark mode, works on phones.
- One admin account, stream keys encrypted on disk.

## Install on a VPS

You need:

- a Linux VPS with Docker, Docker Compose, nginx, and certbot;
- a domain (or subdomain) pointing to the VPS;
- ports 80 and 443 open. Port 8080 stays closed to the internet.

### 1. Start the app

Get the code onto the server (for example with `git clone`), then run this in its folder:

```sh
docker compose up -d --build
docker compose logs app | grep "SETUP TOKEN"
```

The first build takes a while. The app listens on `127.0.0.1:8080`, so only the VPS itself can reach it.
Keep the setup token for step 3.

### 2. Set up nginx and HTTPS

Add this site to nginx, with your own domain:

```nginx
# Slows down password guessing.
limit_req_zone $binary_remote_addr zone=alunacast_login:1m rate=10r/m;

server {
    listen 80;
    server_name stream.example.com;

    # Uploads arrive in chunks of up to 16 MB; the nginx default is 1 MB.
    client_max_body_size 17m;

    proxy_set_header Host $host;
    proxy_set_header X-Forwarded-Proto $scheme;
    # Lets the app block one address that keeps guessing the password.
    proxy_set_header X-Real-IP $remote_addr;

    location = /api/auth/login {
        limit_req zone=alunacast_login burst=5 nodelay;
        limit_req_status 429;
        proxy_pass http://127.0.0.1:8080;
    }

    location / {
        proxy_pass http://127.0.0.1:8080;
    }
}
```

Reload nginx, then get a certificate, for example with `sudo certbot --nginx -d stream.example.com`.
Without HTTPS, your password and stream keys travel over plain HTTP.

### 3. Create the admin account

Open `https://your-domain`, enter the setup token, and choose a username and a password of at least 10
characters. The token changes every time the app restarts, so use the latest one in the log.

### Small servers

Compiling Rust is slow and memory hungry on a small VPS. You can build the image once on a bigger machine,
push it to a registry, and set `ALUNACAST_IMAGE` in `.env` on each server. Then run
`docker compose pull && docker compose up -d --no-build`.

## Your first stream

### 1. Add a video

On the **Videos** page, pick a quality and orientation, then upload a file or import one from Google Drive.
Wait until it shows **Ready**.

- Keep the page open while uploading. If it was reloaded or closed, choose the same file again and the
  upload continues where it stopped. Google Drive imports run on the server, so you can close the page.
- You need free disk space of at least twice the file size, plus 1 GB.
- A video with a different shape than the chosen orientation is fitted with black bars.
- If the conversion fails, the upload is kept: press **Try again**, or delete the video to free the space.
- To change quality or orientation, upload the video again.
- For Google Drive, share the file as **Anyone with the link** first.

### 2. Get your stream key

**YouTube:** open [YouTube Studio](https://studio.youtube.com) on a computer, click **Create**, then
**Go live**, and open the **Stream** tab. Copy the **Stream key**. A channel that has never streamed must
enable live streaming first, which can take up to 24 hours.

**Facebook:** copy the stream key from Facebook Live Producer.

Treat the stream key like a password: anyone who has it can broadcast to your channel.

### 3. Create and start the stream

On the **Streams** page, create a stream, choose the video and the platform, and paste the stream key.
Keep **Loop the video forever** on for a non-stop broadcast. Press **Start**, or set start and end times.

To edit a stream, stop it first. A video cannot be deleted while a stream uses it.

## Alerts

Alunacast can message you on Telegram when a stream fails three times in a row, and again once it has been
back for a minute. A short drop that recovers sends nothing.

1. In Telegram, message **@BotFather**, send `/newbot`, and copy the bot token.
2. Open your new bot (not BotFather), press **Start**, and send it a message. Then open
   `https://api.telegram.org/bot<token>/getUpdates` and copy the number in `"chat":{"id":...}`.
3. Put both in `.env` next to `compose.yml`, then run `docker compose up -d`:

```sh
TELEGRAM_BOT_TOKEN=your-bot-token
TELEGRAM_CHAT_ID=your-chat-id
```

Anyone with the bot token can control the bot, so do not share it.

## Passwords

To change your password, click your name in the top bar. Other devices are signed out.

If you are locked out, run this on the server. It prints a new random password and ends every session.

```sh
docker compose exec app alunacast reset-password

# without Docker, from the backend folder
cargo run -- reset-password
```

## Backups and updates

Everything lives in `./data`: the database, videos, logs, and `secret.key`. To back it up:

```sh
docker compose stop app
sudo tar czf alunacast-backup.tar.gz data
docker compose start app
```

Keep `secret.key` with the database. Without it, saved stream keys cannot be decrypted.

To update, back up, get the new code, and run `docker compose up -d --build`. Running streams stop for a
moment and then reconnect, and the video starts again from the beginning.

`--build` reuses cached layers, so FFmpeg and the system libraries stay at the version first installed. About
once a month, pick up their security fixes with:

```sh
docker compose build --pull --no-cache && docker compose up -d
```

## Troubleshooting

Start with the **Log** button on the stream, and `docker compose logs app` on the server.

| Problem | What to check |
|---|---|
| The domain shows "502 Bad Gateway" | Is the app running? `docker compose ps` |
| Upload fails with status 413 | `client_max_body_size 17m;` is missing from the nginx site |
| Signing in shows status 429 | Too many attempts. Wait a minute, or five after ten wrong passwords |
| "This request came from another site" | Open the panel on its own domain, not inside another page |
| "Wrong setup token" | Use the latest token in the log |
| The stream keeps reconnecting | Check the stream key and RTMP URL, then read the stream log |
| The stream is live here but not on YouTube | Check that the key matches the one in YouTube Studio |
| A video shows **Failed** | Try another file, and read `docker compose logs app` |
| Telegram `getUpdates` returns an empty `result` | Send a message to your bot first, then reload |
| No Telegram alert | Both variables must be in `.env`; then run `docker compose up -d` |

## Configuration

| Variable | Default | Meaning |
|---|---|---|
| `ALUNACAST_IMAGE` | `alunacast:local` | Image to run (in `.env`) |
| `DATA_DIR` | `data` (`/data` in Docker) | Database, videos, and secret key |
| `BIND` | `127.0.0.1:8080` (`0.0.0.0:8080` in Docker) | Address the server listens on |
| `TELEGRAM_BOT_TOKEN`, `TELEGRAM_CHAT_ID` | empty | Stream alerts, see [Alerts](#alerts) (in `.env`) |
| `FFMPEG`, `FFPROBE` | `ffmpeg`, `ffprobe` | Paths, if they are not on `PATH` |
| `DRIVE_URL` | Google's download address | Only changed by the end-to-end test |
| `RUST_LOG` | `info` | Log level |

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
  src/infra/          database, encryption, Telegram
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

Early version. Streaming to YouTube with a real stream key has been tried once by hand. These have **not**
been verified yet, so test them before relying on Alunacast:

- running for several days without a break;
- the Docker image and Compose setup, including running as an unprivileged user;
- the full-length keyframe check with real videos;
- Telegram alerts with a real bot;
- importing from the real Google Drive (the tests use a local stand-in);
- streaming to Facebook.

## License

© 2026 kojidev-io. All rights reserved.
