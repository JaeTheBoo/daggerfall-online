-- Sign-in through Discord (src/discordLogin.js). `discord_links` is the Discord account each game account stands on
-- and when Discord last said it holds a role that gets in. Read who is in: SELECT name, checked_at FROM discord_links.
CREATE TABLE IF NOT EXISTS discord_links (
  player      TEXT PRIMARY KEY,
  discord_id  TEXT NOT NULL UNIQUE,
  name        TEXT NOT NULL,
  checked_at  INTEGER NOT NULL,
  FOREIGN KEY (player) REFERENCES players(id) ON DELETE CASCADE
);
-- A sign-in under way, for ten minutes at most. `challenge` is the hash of a word only the page that asked holds;
-- `proof` is the word whose hash went to Discord with the link, which Discord asks back before it spends the code.
-- `outcome` is null until Discord has answered, then `ok` or why not; `terms` and `privacy` are what was ticked.
CREATE TABLE IF NOT EXISTS discord_logins (
  state       TEXT PRIMARY KEY,
  challenge   TEXT NOT NULL,
  proof       TEXT NOT NULL,
  created_at  INTEGER NOT NULL,
  terms       TEXT,
  privacy     TEXT,
  outcome     TEXT,
  discord_id  TEXT,
  name        TEXT,
  checked_at  INTEGER
);
CREATE INDEX IF NOT EXISTS discord_logins_created ON discord_logins (created_at);
