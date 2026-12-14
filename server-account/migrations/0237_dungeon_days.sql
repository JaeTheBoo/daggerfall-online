-- A rerolling dungeon past the Bay stands for a UTC day on one roll (server-account/src/dungeonDays.js): drawn the first
-- time anyone asks for its map id that day, and read by every page and the game server after. `roll` is the JSON
-- src/world/dungeon/dungeonDayRoll.js checks. The hourly clock deletes the days past their keeping, by `day`.
CREATE TABLE IF NOT EXISTS dungeon_days (
  map_id    INTEGER NOT NULL CHECK (map_id > 0),
  day       INTEGER NOT NULL CHECK (day >= 0),
  roll      TEXT NOT NULL CHECK (json_valid(roll)),
  rolled_at INTEGER NOT NULL,
  PRIMARY KEY (map_id, day)
);
CREATE INDEX IF NOT EXISTS dungeon_days_by_day ON dungeon_days (day);
