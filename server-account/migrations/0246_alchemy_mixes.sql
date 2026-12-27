-- A MIX (src/net/mixLaw.js, server-account/src/mixing.js): its request's row, the one statement that decides it. The
-- ingredients as the Stores held them (`keys`, JSON, one an ingredient), the potion's record (`record`, JSON: its
-- effects, magnitudes and rounds, and its maker's name), the tries asked, the potions made (a Brewer's seconds among
-- them) and the tries failed, the units of each key spent (`spent`, JSON), the worth of each potion in gold, the Alchemy
-- XP credited and the effects found for the first time. Read back to answer a request asked twice.
--
--   npx wrangler d1 migrations apply daggerfall-accounts --remote

CREATE TABLE IF NOT EXISTS prof_mixes (
  player    TEXT NOT NULL,
  rid       TEXT NOT NULL,
  char_id   TEXT NOT NULL,
  keys      TEXT NOT NULL,
  record    TEXT NOT NULL,
  tries     INTEGER NOT NULL CHECK (tries BETWEEN 1 AND 20),
  made      INTEGER NOT NULL CHECK (made BETWEEN 0 AND 40),
  failed    INTEGER NOT NULL CHECK (failed BETWEEN 0 AND 20),
  spent     TEXT NOT NULL,
  worth     INTEGER NOT NULL CHECK (worth >= 0),
  xp        INTEGER NOT NULL CHECK (xp >= 0),
  found     INTEGER NOT NULL CHECK (found BETWEEN 0 AND 8),
  at        INTEGER NOT NULL,
  n         TEXT NOT NULL,
  witnessed INTEGER NOT NULL DEFAULT 0 CHECK (witnessed IN (0, 1)),
  PRIMARY KEY (player, rid),
  FOREIGN KEY (player) REFERENCES players(id) ON DELETE CASCADE
);

-- Each effect a character has made a potion of: the first potion of an effect is a discovery, once.
CREATE TABLE IF NOT EXISTS prof_mix_found (
  player  TEXT NOT NULL,
  char_id TEXT NOT NULL,
  effect  TEXT NOT NULL,
  at      INTEGER NOT NULL,
  PRIMARY KEY (player, char_id, effect),
  FOREIGN KEY (player) REFERENCES players(id) ON DELETE CASCADE
);
