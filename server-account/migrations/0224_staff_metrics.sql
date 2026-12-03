-- The staff's measure of the servers (src/staffMetrics.js; its shapes are src/net/metricsLaw.js), told a batch a minute.
-- metric_minutes: a key's number for a source and a minute. `v` adds each teller's value, `n` counts the tellers and
-- `most` keeps the largest one: several relay processes tell the same key for one minute.
-- metric_hours: an hour of the minutes once no batch can change it, the sources together: `v` its total, `m` its
-- minutes with a row, `most` its largest minute, `srcs` who told (1 the game server, 2 the homes).
-- metric_events: one notable thing each; `sev` its kind's gravity, `d` its detail as JSON. metric_rooms: a room's
-- minute. metric_batches: a batch's id, kept so one told twice counts once, and when each source last told.
-- Read the newest: SELECT k, v FROM metric_minutes ORDER BY minute DESC LIMIT 40.
CREATE TABLE IF NOT EXISTS metric_minutes (
  minute  INTEGER NOT NULL,
  src     TEXT NOT NULL,
  k       TEXT NOT NULL,
  v       REAL NOT NULL,
  n       INTEGER NOT NULL,
  most    REAL NOT NULL,
  PRIMARY KEY (minute, src, k)
) WITHOUT ROWID;

CREATE TABLE IF NOT EXISTS metric_hours (
  hour    INTEGER NOT NULL,
  k       TEXT NOT NULL,
  v       REAL NOT NULL,
  m       INTEGER NOT NULL,
  most    REAL NOT NULL,
  srcs    INTEGER NOT NULL,
  PRIMARY KEY (hour, k)
) WITHOUT ROWID;

CREATE TABLE IF NOT EXISTS metric_events (
  id      INTEGER PRIMARY KEY,
  at      INTEGER NOT NULL,
  src     TEXT NOT NULL,
  k       TEXT NOT NULL,
  w       TEXT NOT NULL,
  sev     INTEGER NOT NULL,
  c       TEXT,
  a       TEXT,
  r       TEXT,
  x       INTEGER,
  y       INTEGER,
  n       INTEGER NOT NULL DEFAULT 1,
  d       TEXT
);
CREATE INDEX IF NOT EXISTS idx_metric_events_at ON metric_events (at);
CREATE INDEX IF NOT EXISTS idx_metric_events_kind ON metric_events (k, at);

CREATE TABLE IF NOT EXISTS metric_rooms (
  minute    INTEGER NOT NULL,
  room      TEXT NOT NULL,
  x         INTEGER,
  y         INTEGER,
  seats     REAL NOT NULL,
  foes      REAL NOT NULL,
  tick_ms   REAL NOT NULL,
  tick_most REAL NOT NULL,
  ticks     REAL NOT NULL,
  PRIMARY KEY (minute, room)
) WITHOUT ROWID;

CREATE TABLE IF NOT EXISTS metric_batches (
  id      TEXT PRIMARY KEY,
  src     TEXT NOT NULL,
  at      INTEGER NOT NULL
) WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS idx_metric_batches_src ON metric_batches (src, at);
