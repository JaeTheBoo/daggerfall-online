-- Gift codes, public character pages and web push.
--
-- gift_codes: a code staff make that gives Aurum to each account that redeems it, `uses` times in all. The code is
-- kept only as its hash; `id` is the short name staff and the ledger know it by. A redemption is the account's own
-- line in aurum_ledger (kind 'gift', ref the code's id), so an account redeems a code once.
CREATE TABLE IF NOT EXISTS gift_codes (
  code_hash  TEXT PRIMARY KEY,
  id         TEXT NOT NULL UNIQUE,
  aurum      INTEGER NOT NULL CHECK (aurum > 0),
  uses       INTEGER NOT NULL CHECK (uses > 0),
  used       INTEGER NOT NULL DEFAULT 0,
  note       TEXT,
  made_by    TEXT NOT NULL,
  made_name  TEXT,
  made_at    INTEGER NOT NULL,
  expires_at INTEGER NOT NULL,
  void_at    INTEGER
);
CREATE INDEX IF NOT EXISTS idx_gift_codes_made ON gift_codes (made_at);

-- site_public_chars: a character its owner chose to show on the website. No row, no page.
CREATE TABLE IF NOT EXISTS site_public_chars (
  char_id   TEXT PRIMARY KEY,
  player_id TEXT NOT NULL,
  opened_at INTEGER NOT NULL,
  FOREIGN KEY (player_id) REFERENCES players(id) ON DELETE CASCADE
);
CREATE INDEX IF NOT EXISTS idx_site_public_chars_player ON site_public_chars (player_id);

-- push_subs: a browser an account asked to be told on. `endpoint` and the two keys are the browser's own
-- subscription; `fails` counts sends its push service refused, and a subscription it says is gone is deleted.
CREATE TABLE IF NOT EXISTS push_subs (
  endpoint_hash TEXT PRIMARY KEY,
  player_id     TEXT NOT NULL,
  endpoint      TEXT NOT NULL,
  p256dh        TEXT NOT NULL,
  auth          TEXT NOT NULL,
  made_at       INTEGER NOT NULL,
  fails         INTEGER NOT NULL DEFAULT 0,
  FOREIGN KEY (player_id) REFERENCES players(id) ON DELETE CASCADE
);
CREATE INDEX IF NOT EXISTS idx_push_subs_player ON push_subs (player_id);

-- An answered appeal is told to its account's browsers once.
ALTER TABLE appeals ADD COLUMN pushed INTEGER NOT NULL DEFAULT 0;
CREATE INDEX IF NOT EXISTS idx_appeals_unpushed ON appeals (pushed, answered_at) WHERE pushed = 0 AND answered_at IS NOT NULL;
