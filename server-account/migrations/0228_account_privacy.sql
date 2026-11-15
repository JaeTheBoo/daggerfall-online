-- An account's own standing and privacy on the website.
--
-- appeals: a banned or muted account's one appeal against the sanction that stands. `action_id` is the row of
-- mod_actions it answers, so a sanction is appealed once. `told` is 1 once the moderators' channel was told.
CREATE TABLE IF NOT EXISTS appeals (
  id            TEXT PRIMARY KEY,
  player_id     TEXT NOT NULL,
  kind          TEXT NOT NULL CHECK (kind IN ('ban', 'mute')),
  action_id     INTEGER,
  text          TEXT NOT NULL,
  status        TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'granted', 'upheld')),
  created_at    INTEGER NOT NULL,
  answered_at   INTEGER,
  answered_by   TEXT,
  answered_name TEXT,
  answer        TEXT,
  told          INTEGER NOT NULL DEFAULT 0,
  FOREIGN KEY (player_id) REFERENCES players(id) ON DELETE CASCADE
);
CREATE INDEX IF NOT EXISTS idx_appeals_status ON appeals (status, created_at);
CREATE INDEX IF NOT EXISTS idx_appeals_player ON appeals (player_id, created_at);
CREATE INDEX IF NOT EXISTS idx_appeals_untold ON appeals (told, created_at) WHERE told = 0;

-- account_deletions: an account its owner asked to delete. Until `due_at` the owner may take the request back; past
-- it the clock erases the account, and `erased_at` says when that finished. `tried_at` is when the clock last worked
-- on it: the one tried longest ago is next, so an account that must wait holds up no other. The row outlives the
-- erasure, so the service can say an account was erased without keeping anything of whose it was.
CREATE TABLE IF NOT EXISTS account_deletions (
  player_id    TEXT PRIMARY KEY,
  requested_at INTEGER NOT NULL,
  due_at       INTEGER NOT NULL,
  erased_at    INTEGER,
  tried_at     INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_account_deletions_due ON account_deletions (due_at) WHERE erased_at IS NULL;
