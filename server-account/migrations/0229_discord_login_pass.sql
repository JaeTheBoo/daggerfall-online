-- How a Discord sign-in is collected only by the one who began it (server-account/src/discordLogin.js). `back` is where
-- the callback sends the browser on: the game's return page, the staff site's page or the desktop app's loopback
-- address, with a one-time pass kept here as its hash (`pass`), which collecting the sign-in needs.
ALTER TABLE discord_logins ADD COLUMN pass TEXT;
ALTER TABLE discord_logins ADD COLUMN back TEXT;
