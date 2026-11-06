-- THE GAME SERVER'S GRANTS (src/gsGrants.js): each piece and purse the game server gave a seat out of a dungeon's
-- loot, written once by its uid. A checkpoint that brings an owed piece as it was granted counts it witnessed.
CREATE TABLE IF NOT EXISTS gs_grants (
  uid TEXT PRIMARY KEY,                -- the piece's id, 16 hex; a purse's own
  player TEXT NOT NULL,                -- the account
  char_id TEXT NOT NULL,               -- its realm character
  room TEXT NOT NULL,
  canon TEXT NOT NULL,                 -- the container
  gen INTEGER NOT NULL,                -- the container's generation
  place TEXT NOT NULL,                 -- the take's place in it
  bonus INTEGER NOT NULL,              -- 1 for the player's own bonus layer
  worth INTEGER NOT NULL,              -- the budget's price of it
  gold INTEGER NOT NULL,               -- the gold taken, 0 for a piece
  fp TEXT,                             -- the piece's core (src/gsGrants.js grantPrintOf), null for gold or a stack
  at INTEGER NOT NULL,                 -- the take, the game server's ms
  got_at INTEGER NOT NULL,             -- when the service wrote it, s
  credited INTEGER NOT NULL DEFAULT 0  -- 0 owed, 1 witnessed in its save, 2 let go unseen, 3 refused
) WITHOUT ROWID;
-- A checkpoint reads its character's owed grants, oldest first; a credited one leaves the index.
CREATE INDEX IF NOT EXISTS gs_grants_owed ON gs_grants (char_id, at) WHERE credited = 0;
CREATE INDEX IF NOT EXISTS gs_grants_got ON gs_grants (got_at);
