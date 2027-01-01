-- Sockets (server-account/src/sockets.js). One row for each try for a socket, by its request id, so a request asked twice
-- answers the same result. `gear` and `nth` name the socket, `fails` and `hard` the piece as the page said it stood (the
-- character's home lays the result on its own copy and refuses one that differs), `opened` whether the try worked. `gem`
-- is the ordinary gem and `ore` the tier 6 ore of a try by hand. `kit` is the record id of the Socket Kit a kit's try
-- used up. `kept` is the gem a Lapidary's work saved: by hand it never left the Stores, and a kit's goes into them.
CREATE TABLE IF NOT EXISTS prof_sockets (
  player  TEXT NOT NULL,
  rid     TEXT NOT NULL,
  char_id TEXT NOT NULL,
  gear    TEXT NOT NULL CHECK (gear IN ('weapon', 'armour', 'accessory')),
  nth     INTEGER NOT NULL CHECK (nth BETWEEN 1 AND 3),
  fails   INTEGER NOT NULL CHECK (fails >= 0),
  hard    INTEGER NOT NULL CHECK (hard IN (0, 1)),
  opened  INTEGER NOT NULL CHECK (opened IN (0, 1)),
  gem     TEXT,
  ore     TEXT,
  kit     TEXT,
  kept    TEXT,
  xp      INTEGER NOT NULL CHECK (xp >= 0),
  at      INTEGER NOT NULL,
  n       TEXT NOT NULL,
  PRIMARY KEY (player, rid),
  FOREIGN KEY (player) REFERENCES players(id) ON DELETE CASCADE
);
CREATE INDEX IF NOT EXISTS idx_prof_sockets_at ON prof_sockets (at);
CREATE UNIQUE INDEX IF NOT EXISTS idx_prof_sockets_kit ON prof_sockets (kit) WHERE kit IS NOT NULL;
