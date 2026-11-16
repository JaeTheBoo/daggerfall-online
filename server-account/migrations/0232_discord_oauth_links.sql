-- A link by Discord's own sign-in through the bot, started in the launcher (src/discordOauth.js). One row a start, one
-- live start an account, spent by the finish that uses it: the address the launcher opened links one Discord account,
-- once, within ten minutes. It is the session's that began it: a sign-out, a new password or a recovery
-- that ends that session ends the start with it.
CREATE TABLE IF NOT EXISTS discord_oauth_links (
  nonce TEXT PRIMARY KEY,
  player_id TEXT NOT NULL,
  session_id TEXT NOT NULL,
  expires_at INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS discord_oauth_links_player ON discord_oauth_links (player_id);
