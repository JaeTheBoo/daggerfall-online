-- The staff page's Settlements tab (staffSettlement.js, boardPlaces.js).
--
-- A town's name and map pixel as a player's game gave them when it stood at that town's board. The game builds the
-- towns past the Iliac Bay itself, so the service learns their names only this way. One row a map id, the newest word.
CREATE TABLE IF NOT EXISTS board_places (
  map_id  INTEGER PRIMARY KEY CHECK (map_id >= 0 AND map_id <= 4294967295),
  name    TEXT NOT NULL,
  name_lc TEXT NOT NULL,
  px      INTEGER NOT NULL,
  py      INTEGER NOT NULL,
  by      TEXT,
  at      INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_board_places_name ON board_places (name_lc);

-- A board note a moderator removed, kept 30 days so staff can read what was taken down. The next removal deletes a
-- row past `until` (boardPlaces.js keepRemovedNote), and no read shows one.
CREATE TABLE IF NOT EXISTS board_notes_removed (
  id              TEXT PRIMARY KEY,
  map_id          INTEGER NOT NULL,
  author          TEXT,
  author_name     TEXT NOT NULL,
  subject         TEXT NOT NULL,
  body            TEXT NOT NULL,
  at              INTEGER NOT NULL,
  removed_at      INTEGER NOT NULL,
  removed_by      TEXT,
  removed_by_name TEXT,
  until           INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_board_notes_removed_map ON board_notes_removed (map_id, removed_at);
CREATE INDEX IF NOT EXISTS idx_board_notes_removed_until ON board_notes_removed (until);

-- A town's open listings and auctions, found by the board pixel they were posted at.
CREATE INDEX IF NOT EXISTS idx_market_listings_board ON market_listings (board_x, board_y) WHERE state = 'open';
CREATE INDEX IF NOT EXISTS idx_market_auctions_board ON market_auctions (board_x, board_y) WHERE state = 'open';
