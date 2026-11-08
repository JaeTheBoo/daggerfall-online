-- THE TOYBOX'S EVENTS, WHO RAN THEM (server-account/src/devEvents.js; bible/11-Multiplayer/Toybox.md).
--
--   npx wrangler d1 migrations apply daggerfall-accounts --remote
--
-- Applied exactly once through the `d1_migrations` ledger, which the deploy runs, before the Worker that reads it.
--
-- user_ran_events  one row for each invasion or dragon attack a developer or a moderator staged from the toybox. Kept
--                  for good, unlike staff_events. `role` 'developer' or 'moderator'; `kind` 'invasion' or 'dragon';
--                  `state` 'staged', or 'failed' when the relay did not take it. A moderator's staged rows of a kind
--                  since the UTC day began count against that kind's daily allowance.
CREATE TABLE IF NOT EXISTS user_ran_events (
  event_id TEXT PRIMARY KEY,
  account  TEXT NOT NULL,
  name     TEXT NOT NULL,
  role     TEXT NOT NULL,
  kind     TEXT NOT NULL,
  place    TEXT NOT NULL,
  at       INTEGER NOT NULL,
  state    TEXT NOT NULL DEFAULT 'staged'
);
CREATE INDEX IF NOT EXISTS user_ran_events_day ON user_ran_events (kind, role, at);
CREATE INDEX IF NOT EXISTS user_ran_events_account ON user_ran_events (account, at);
