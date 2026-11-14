-- Discord's word on a role, renewed by the service itself (src/discordLogin.js discordRenew) when it goes stale, so a
-- player who keeps the role keeps playing past the hour they signed in. `refresh` is the refresh token Discord gave at
-- the last sign-in or renewal, sealed under the service's own key (src/sealed.js), never in plain text; NULL where none
-- is kept. `renewing_at` is when a renewal took the link, so one request at a time spends the token, which Discord
-- replaces at each use. `renew_after` holds the next try off after Discord did not answer.
-- Read who can be renewed: SELECT name, checked_at FROM discord_links WHERE refresh IS NOT NULL.
ALTER TABLE discord_links ADD COLUMN refresh TEXT;
ALTER TABLE discord_links ADD COLUMN renewing_at INTEGER;
ALTER TABLE discord_links ADD COLUMN renew_after INTEGER;
ALTER TABLE discord_logins ADD COLUMN refresh TEXT;
