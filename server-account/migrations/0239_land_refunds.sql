-- The land a home was claimed on (src/world/tamriel/landLaw.js LAND_LAW). Every home here was claimed before the lore
-- land, so it reads 0. A countryside place past the Bay takes its id from its pixel, so a countryside home claimed on
-- an older land names other ground now: the service's clock gives each one back whole (server-account/src/landRefunds.js).
ALTER TABLE homes ADD COLUMN land INTEGER NOT NULL DEFAULT 0;

-- One row for each home given back, or held back for staff. `state` is 'done' once the home is gone and paid, or
-- 'held' when a record would not move (`why`): the clock tries a held home again a day later. `gold` is what was paid
-- back and `goods` the things mailed; `char_id` is the record the gold went into, NULL where it went by mail or to a
-- guild. Nothing deletes a row: it is the refund's own account.
CREATE TABLE IF NOT EXISTS land_refunds (
  id           INTEGER PRIMARY KEY,
  map_id       INTEGER NOT NULL,
  building_key INTEGER NOT NULL,
  player       TEXT NOT NULL,
  guild_id     TEXT,
  char_id      TEXT,
  region       INTEGER NOT NULL,
  state        TEXT NOT NULL CHECK (state IN ('done', 'held')),
  why          TEXT,
  gold         INTEGER NOT NULL DEFAULT 0 CHECK (gold >= 0),
  goods        INTEGER NOT NULL DEFAULT 0 CHECK (goods >= 0),
  at           INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_land_refunds_home ON land_refunds (map_id, building_key, at);
