-- How a Discord sign-in is collected only by the one who began it (server-account/src/discordLogin.js). `back` is where
-- the callback sends the browser on: the game's return page or the desktop app's loopback address, with a one-time
-- pass kept here as its hash (`pass`), which collecting the sign-in needs. A sign-in that named no way back is
-- collected only from the network address the browser Discord sent back came from, kept as its hash (`came_from`).
ALTER TABLE discord_logins ADD COLUMN pass TEXT;
ALTER TABLE discord_logins ADD COLUMN back TEXT;
ALTER TABLE discord_logins ADD COLUMN came_from TEXT;
