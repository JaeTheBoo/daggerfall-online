-- The rules a character's gains met (src/net/realm/claimBook.js): one row for each commit whose home counted any.
-- `detail` is the counts by rule, as JSON: a name the home refused or paid short by, or `log-` and the name where
-- the rule only watched. Read by account: SELECT player, COUNT(*) FROM claim_flags GROUP BY player.
CREATE TABLE IF NOT EXISTS claim_flags (
  id        INTEGER PRIMARY KEY,
  player    TEXT NOT NULL,
  char_id   TEXT NOT NULL,
  seq       INTEGER NOT NULL,
  at        INTEGER NOT NULL,
  detail    TEXT NOT NULL CHECK (json_valid(detail))
);
CREATE INDEX IF NOT EXISTS claim_flags_player ON claim_flags (player, at);
