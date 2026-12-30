-- Special gems (server-account/src/gemRefine.js). A gem's record of kind 'special' names its gem, one of the seventy-six
-- of src/net/specialGemLaw.js. An Unknown Gem's names none.
ALTER TABLE gem_records ADD COLUMN gem TEXT;

-- When a save first showed an Unknown Gem with no row in gem_records. The game server's word of a gem may come after
-- that save. A gem still without a row when the grace ends is a finding (server-account/src/gemRecords.js).
CREATE TABLE IF NOT EXISTS gem_waits (
  id       TEXT PRIMARY KEY,
  shown_at INTEGER NOT NULL
);

-- One row for each Unknown Gem opened and each three special gems traded for one, by its request id, so a request asked
-- twice answers the same gem. `spent` is a JSON list of the records the work used up, and `made` the record it gave.
-- `type` is what the Unknown Gem was, or the one asked for in a trade. An opening also keeps what its stone is played
-- by: the `gem` in it, its `seed` and the jeweler's `rank`. `origin` is the most walled origin of the Essence it used:
-- a clean opening gives that Essence back as the same, once, and `clean_at` says when.
CREATE TABLE IF NOT EXISTS prof_refines (
  player   TEXT NOT NULL,
  rid      TEXT NOT NULL,
  char_id  TEXT NOT NULL,
  work     TEXT NOT NULL CHECK (work IN ('open', 'swap')),
  spent    TEXT NOT NULL,
  type     TEXT NOT NULL CHECK (type IN ('weapon', 'technique', 'armour', 'accessory')),
  gem      TEXT,
  made     TEXT NOT NULL,
  seed     INTEGER,
  rank     INTEGER NOT NULL,
  origin   TEXT CHECK (origin IN ('own', 'bought', 'gold', 'loose')),
  xp       INTEGER NOT NULL CHECK (xp >= 0),
  at       INTEGER NOT NULL,
  clean_at INTEGER,
  n        TEXT NOT NULL,
  PRIMARY KEY (player, rid),
  FOREIGN KEY (player) REFERENCES players(id) ON DELETE CASCADE
);
CREATE INDEX IF NOT EXISTS idx_prof_refines_at ON prof_refines (at);
