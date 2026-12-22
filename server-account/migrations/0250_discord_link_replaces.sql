-- Changing the Discord account an account signs in with (server-account/src/discordLogin.js changeDiscordStart). A
-- change is begun and collected as a link is; `link_replaces` names the Discord account it replaces, and its finish
-- moves the account's sign-in to the Discord account that answered, only while that one is still the account's link.
-- Null for a sign-in or a link.
ALTER TABLE discord_logins ADD COLUMN link_replaces TEXT;
