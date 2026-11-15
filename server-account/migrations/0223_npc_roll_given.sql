-- What this service gives a realm character's standing with the guilds itself - a hall writ, a crafting writ, a
-- receipt - while the server holds the guilds (OWN_MODE `guilds:server`, src/rollServed.js). The home that holds the
-- character then holds its standing, and takes each line here onto its save; a commit of that save names the last
-- line it took (`seq`), and the lines up to it go. A line is written in the same batch as the Roll's own credit, under
-- the same write's tag, so the two agree.
-- Read what waits for a home: SELECT char_id, faction_id, amount FROM npc_roll_given ORDER BY seq.
CREATE TABLE IF NOT EXISTS npc_roll_given (
  seq         INTEGER PRIMARY KEY AUTOINCREMENT,
  char_id     TEXT NOT NULL,
  player      TEXT NOT NULL,
  faction_id  INTEGER NOT NULL,
  amount      INTEGER NOT NULL,
  at          INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_npc_roll_given_char ON npc_roll_given (char_id, seq);
