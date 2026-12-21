-- A potion writ is Alchemy's: its XP goes to the Alchemy track, its draw reads the account's best Alchemy rank. SQLite
-- widens no CHECK in place, so the writs are rebuilt as 0214 rebuilt the listings - every row carried, every index made
-- again. A potion writ still open moves to Alchemy; a filled one keeps the track it paid.
--
--   npx wrangler d1 migrations apply daggerfall-accounts --remote

CREATE TABLE IF NOT EXISTS craft_writs_new (
  id         TEXT PRIMARY KEY,
  player     TEXT NOT NULL,
  owner      TEXT NOT NULL,
  day        INTEGER NOT NULL,
  slot       INTEGER NOT NULL CHECK (slot BETWEEN 0 AND 2),
  product    TEXT NOT NULL,
  faction    INTEGER NOT NULL,
  tier       INTEGER NOT NULL CHECK (tier BETWEEN 1 AND 7),
  qty        INTEGER NOT NULL CHECK (qty BETWEEN 1 AND 20),
  pay        INTEGER NOT NULL CHECK (pay >= 1),
  xp         INTEGER NOT NULL CHECK (xp >= 0),
  renown     INTEGER NOT NULL CHECK (renown >= 0),
  track      TEXT NOT NULL CHECK (track IN ('provisioning', 'alchemy', 'smithing')),
  expires_at INTEGER NOT NULL,
  filled_at  INTEGER,
  filled_char TEXT,
  xp_given   INTEGER CHECK (xp_given IS NULL OR xp_given >= 0),
  goods      TEXT,
  rid        TEXT,
  n          TEXT,
  UNIQUE (day, player, slot),
  FOREIGN KEY (player) REFERENCES players(id) ON DELETE CASCADE
);
INSERT INTO craft_writs_new (id, player, owner, day, slot, product, faction, tier, qty, pay, xp, renown, track, expires_at, filled_at, filled_char, xp_given, goods, rid, n)
  SELECT id, player, owner, day, slot, product, faction, tier, qty, pay, xp, renown,
    CASE WHEN filled_at IS NULL AND product LIKE 'potion:%' THEN 'alchemy' ELSE track END,
    expires_at, filled_at, filled_char, xp_given, goods, rid, n
  FROM craft_writs;
DROP TABLE craft_writs;
ALTER TABLE craft_writs_new RENAME TO craft_writs;
CREATE UNIQUE INDEX IF NOT EXISTS idx_craft_writs_rid ON craft_writs (player, rid) WHERE rid IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_craft_writs_day ON craft_writs (player, day, filled_at);
CREATE INDEX IF NOT EXISTS idx_craft_writs_taken ON craft_writs (player, filled_char, product) WHERE filled_at IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_craft_writs_open ON craft_writs (expires_at) WHERE filled_at IS NULL;
