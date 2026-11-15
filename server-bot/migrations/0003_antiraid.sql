-- A server in raid mode: until when, and the verification level to give back when it ends (-1: left as it was).
CREATE TABLE raid_mode (
  guild_id TEXT PRIMARY KEY,
  started_at INTEGER NOT NULL,
  until_s INTEGER NOT NULL,
  prior_level INTEGER NOT NULL DEFAULT -1
);
