-- Linking a Discord account to an account that is signed in (server-account/src/discordLogin.js linkDiscordStart).
-- A link is begun and collected as a sign-in is; `link_player` names the account it adds the Discord account to, and
-- its finish links instead of opening a session. Null for a sign-in.
ALTER TABLE discord_logins ADD COLUMN link_player TEXT;
