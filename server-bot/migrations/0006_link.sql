-- Linking a game account with Discord's sign-in. A sign-in in flight carries the account service's sealed state.
ALTER TABLE oauth_states ADD COLUMN link_state TEXT NOT NULL DEFAULT '';

-- A link waiting for the person to confirm it on the bot's page: one use, five minutes. Discord's token is kept only
-- this long, for the account service to ask Discord whose it is; it is revoked once the link is made or refused.
CREATE TABLE link_tickets (
  ticket_hash TEXT PRIMARY KEY,
  link_state TEXT NOT NULL,
  access_token TEXT NOT NULL,
  discord_name TEXT NOT NULL,
  account_name TEXT NOT NULL,
  created_at INTEGER NOT NULL
);
