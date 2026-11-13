-- The ranks (server-account/src/ranks.js, src/net/rankLaw.js).
--
-- rank_tally   each account's points on a counted track: the market's silver sold to other players, added up a
--              window of sales at a time. Activity reads players.played_s and keeps no tally.
-- rank_tiers   the highest tier an account has reached on a track, kept for good, and whether it was told in the
--              market channel (1 when it was, or when it was found while the ranks were catching up).
-- rank_state   the ranks' own marks: how far each sales table is counted, and 'live' once counting has caught up.
-- rank_roles   the tier role the bot gave a Discord user on a track, so it gives each one once.

CREATE TABLE IF NOT EXISTS rank_tally (
  player_id  TEXT NOT NULL,
  track      TEXT NOT NULL,
  points     INTEGER NOT NULL DEFAULT 0 CHECK (points >= 0),
  PRIMARY KEY (player_id, track),
  FOREIGN KEY (player_id) REFERENCES players(id) ON DELETE CASCADE
);
CREATE INDEX IF NOT EXISTS idx_rank_tally_track ON rank_tally (track, points DESC);

CREATE TABLE IF NOT EXISTS rank_tiers (
  player_id  TEXT NOT NULL,
  track      TEXT NOT NULL,
  tier       INTEGER NOT NULL CHECK (tier >= 1 AND tier <= 3),
  at         INTEGER NOT NULL,
  told       INTEGER NOT NULL DEFAULT 0 CHECK (told IN (0, 1)),
  PRIMARY KEY (player_id, track),
  FOREIGN KEY (player_id) REFERENCES players(id) ON DELETE CASCADE
);
CREATE INDEX IF NOT EXISTS idx_rank_tiers_untold ON rank_tiers (told, at);

CREATE TABLE IF NOT EXISTS rank_state (
  key    TEXT PRIMARY KEY,
  value  INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS rank_roles (
  discord_id  TEXT NOT NULL,
  track       TEXT NOT NULL,
  tier        INTEGER NOT NULL,
  at          INTEGER NOT NULL,
  PRIMARY KEY (discord_id, track)
);
