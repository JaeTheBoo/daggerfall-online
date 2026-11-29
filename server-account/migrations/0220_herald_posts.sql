-- The herald's cards the bot posted (server-account/src/heraldBot.js).
--
-- herald_posts   one row a card: its id (the card's hash, server/src/heraldBotLaw.js heraldPostId), when it was
--                posted, where, and Discord's message id. The relay may send a card again; a card with a row is not
--                posted twice. Rows past HERALD_KEEP_S are swept as new cards are posted.

CREATE TABLE IF NOT EXISTS herald_posts (
  id       TEXT PRIMARY KEY,
  at       INTEGER NOT NULL,
  channel  TEXT NOT NULL,
  message  TEXT NOT NULL DEFAULT ''
);
CREATE INDEX IF NOT EXISTS idx_herald_posts_at ON herald_posts (at);
