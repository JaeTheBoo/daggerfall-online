-- The dungeons past the Bay that reroll (server-account/src/dungeonDays.js). One row is a whole UTC day: `secret`, 32
-- random bytes as hex, and `odds`, the odds in force at the day's first ask. Each dungeon's roll is worked out from them
-- and its map id, so no dungeon has a row of its own. A row never changes and is never deleted: a quest may keep a
-- dungeon of any past day, and the game server asks for its roll again.
CREATE TABLE IF NOT EXISTS dungeon_days (
  day      INTEGER PRIMARY KEY CHECK (day >= 0),
  secret   TEXT NOT NULL CHECK (length(secret) = 64),
  odds     TEXT NOT NULL CHECK (json_valid(odds)),
  drawn_at INTEGER NOT NULL
);
