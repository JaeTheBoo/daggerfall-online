-- The ranks' activity track (server-account/src/ranks.js findTiers): the accounts past a number of hours played, read
-- each quarter hour. Without this the read walks every player row, and the database refuses the next statements as
-- overloaded ("too many resources consumed within a 10 second window"); with it, only the accounts past the line.

CREATE INDEX IF NOT EXISTS idx_players_played ON players (played_s);
