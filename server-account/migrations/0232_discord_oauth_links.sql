-- A link by Discord's own sign-in, started in the game, the launcher or the website (src/discordOauth.js). One row a
-- start, one live start an account, spent by the finish that uses it: the address the game opened links one Discord
-- account, once, within ten minutes.
CREATE TABLE IF NOT EXISTS discord_oauth_links (
  nonce TEXT PRIMARY KEY,
  player_id TEXT NOT NULL,
  expires_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS discord_oauth_links_player ON discord_oauth_links (player_id);
