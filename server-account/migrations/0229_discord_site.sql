-- Discord on the website.
--
-- discord_events: a Discord scheduled event the bot made for a moment of the game's calendar, by the moment's own
-- key, so each is made once. `discord_id` is NULL for one Discord refused, which is not tried again.
CREATE TABLE IF NOT EXISTS discord_events (
  key        TEXT PRIMARY KEY,
  discord_id TEXT,
  starts_at  INTEGER NOT NULL,
  made_at    INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_discord_events_starts ON discord_events (starts_at);
