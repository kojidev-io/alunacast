-- All timestamps are unix seconds (UTC).
CREATE TABLE users (
    id            INTEGER PRIMARY KEY,
    username      TEXT NOT NULL UNIQUE,
    password_hash TEXT NOT NULL,
    created_at    INTEGER NOT NULL
);

CREATE TABLE sessions (
    token_hash TEXT PRIMARY KEY,
    user_id    INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    expires_at INTEGER NOT NULL
);

-- status: uploading -> queued -> processing -> ready | failed
CREATE TABLE videos (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    title       TEXT NOT NULL,
    status      TEXT NOT NULL,
    upload_size INTEGER NOT NULL,
    size        INTEGER,
    duration    REAL,
    width       INTEGER,
    height      INTEGER,
    error       TEXT,
    created_at  INTEGER NOT NULL
);

-- desired: what the user wants. The supervisor makes reality match it,
-- which is why streams come back by themselves after a restart.
CREATE TABLE streams (
    id             INTEGER PRIMARY KEY AUTOINCREMENT,
    title          TEXT NOT NULL,
    video_id       INTEGER NOT NULL REFERENCES videos(id) ON DELETE RESTRICT,
    rtmp_url       TEXT NOT NULL,
    stream_key_enc TEXT NOT NULL,
    loop_video     INTEGER NOT NULL DEFAULT 1,
    desired        TEXT NOT NULL DEFAULT 'stopped'
                   CHECK (desired IN ('stopped', 'scheduled', 'live')),
    start_at       INTEGER,
    end_at         INTEGER,
    created_at     INTEGER NOT NULL
);
