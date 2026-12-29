-- Gem veins and Amber Trees (server-account/src/gemHarvest.js). A harvest of one may give an Unknown Gem beside its
-- ordinary gems: its type and its own id stand on the harvest's row, so a request asked twice answers the same gem.
ALTER TABLE node_harvests ADD COLUMN unknown_type TEXT CHECK (unknown_type IN ('weapon', 'technique', 'armour', 'accessory'));
ALTER TABLE node_harvests ADD COLUMN unknown_id TEXT;

-- One row for each gem that is one of a kind, by its id. The gem in a pack carries the id, and the row says it was truly
-- found: a copy names a row that can be spent only once. `kind` is what the gem is, `type` what an Unknown Gem can
-- become. `player` and `char_id` are its finder's, kept for the record as the gem changes hands.
CREATE TABLE IF NOT EXISTS gem_records (
  id       TEXT PRIMARY KEY,
  kind     TEXT NOT NULL,
  type     TEXT NOT NULL CHECK (type IN ('weapon', 'technique', 'armour', 'accessory')),
  source   TEXT NOT NULL,
  player   TEXT NOT NULL,
  char_id  TEXT NOT NULL,
  found_at INTEGER NOT NULL,
  spent_at INTEGER
);
CREATE INDEX IF NOT EXISTS idx_gem_records_finder ON gem_records (player, char_id);

-- How many gem veins and Amber Trees a character has worked since its last Unknown Gem: each adds to the next one's chance.
CREATE TABLE IF NOT EXISTS gem_vein_misses (
  player  TEXT NOT NULL,
  char_id TEXT NOT NULL,
  misses  INTEGER NOT NULL CHECK (misses >= 0),
  PRIMARY KEY (player, char_id)
);
