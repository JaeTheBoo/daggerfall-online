-- Crafts with gems (server-account/src/gemCraft.js). `gem_roll` is what a craft's gems came to, as one JSON text: the
-- result of each gem, the gems the crafter kept, and the choices a Wild gem still offers. A craft with no gem has none.
ALTER TABLE prof_crafts ADD COLUMN gem_roll TEXT;
-- The three Perfect gems of a Master's work, a JSON list of their keys. A work from before them has none.
ALTER TABLE prof_masters ADD COLUMN gems TEXT;

-- A commission may name the gems of its piece: a JSON list, each a gem's kind at the lowest grade that answers it.
ALTER TABLE commissions ADD COLUMN gems TEXT;
-- The accessories of before are made no more, so nobody can fill an open commission for one: it ends now, and its pay
-- goes back to its poster as every ended commission's does.
UPDATE commissions SET expires_at = at
  WHERE state = 'open' AND recipe NOT LIKE '%:set'
    AND substr(recipe, 1, instr(recipe, ':') - 1)
      IN ('ring', 'mark', 'bracelet', 'bracer', 'amulet', 'torc', 'clothamulet', 'wand');

-- A crafting writ may ask for an accessory, whose experience is Jewelcrafting's. SQLite widens no CHECK in place, so the
-- writs are rebuilt as 0245 rebuilt them: every row carried, every index made again.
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
  track      TEXT NOT NULL CHECK (track IN ('provisioning', 'alchemy', 'smithing', 'jewelcrafting')),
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
  SELECT id, player, owner, day, slot, product, faction, tier, qty, pay, xp, renown, track, expires_at, filled_at, filled_char, xp_given, goods, rid, n
  FROM craft_writs;
DROP TABLE craft_writs;
ALTER TABLE craft_writs_new RENAME TO craft_writs;
CREATE UNIQUE INDEX IF NOT EXISTS idx_craft_writs_rid ON craft_writs (player, rid) WHERE rid IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_craft_writs_day ON craft_writs (player, day, filled_at);
CREATE INDEX IF NOT EXISTS idx_craft_writs_taken ON craft_writs (player, filled_char, product) WHERE filled_at IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_craft_writs_open ON craft_writs (expires_at) WHERE filled_at IS NULL;
