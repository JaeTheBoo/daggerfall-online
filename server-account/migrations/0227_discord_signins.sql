-- Sign-in through Discord (src/discordLogin.js): the Discord account each game account stands on, when Discord last
-- said it holds a role that gets in, and the sealed refresh token that renews that word. It has its own name because
-- `discord_links` means two shapes: a database that ran 0215_discord_pda holds that migration's table under the name,
-- and 0220's `IF NOT EXISTS` left it so. A database whose `discord_links` is 0220's carries its rows over by hand.
-- Read who is in: SELECT name, checked_at FROM discord_signins.
CREATE TABLE IF NOT EXISTS discord_signins (
  player      TEXT PRIMARY KEY,
  discord_id  TEXT NOT NULL UNIQUE,
  name        TEXT NOT NULL,
  checked_at  INTEGER NOT NULL,
  refresh     TEXT,
  renewing_at INTEGER,
  renew_after INTEGER,
  FOREIGN KEY (player) REFERENCES players(id) ON DELETE CASCADE
);
