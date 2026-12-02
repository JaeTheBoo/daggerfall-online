-- Discord's word on the staff page's positions (src/staffAccess.js, src/net/staffGrants.js). Where the config names
-- Discord roles as positions (DISCORD_STAFF_ROLES), `players.discord_staff` keeps the ones the account held at its
-- last sign-in or renewal through Discord, as comma-separated role ids, written at each one, so a role taken away is
-- gone at the next. `discord_logins.staff` is that word at the callback of a sign-in under way.
-- Read who holds one: SELECT handle, discord_staff FROM players WHERE discord_staff <> ''.
ALTER TABLE discord_logins ADD COLUMN staff TEXT NOT NULL DEFAULT '';
ALTER TABLE players ADD COLUMN discord_staff TEXT NOT NULL DEFAULT '';
