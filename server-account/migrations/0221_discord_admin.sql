-- Discord's word on who is an admin (src/discordLogin.js, src/titles.js discordAdmin). Where the config names
-- Discord's admin roles (DISCORD_ADMIN_ROLES), an account that held one at its last sign-in through Discord is a
-- developer. `discord_logins.admin` is Discord's word at the callback of a sign-in under way; `players.discord_admin`
-- is that word as of the account's last sign-in, written at each one, so a role taken away is gone at the next.
-- Read who it makes an admin: SELECT handle FROM players WHERE discord_admin = 1.
ALTER TABLE discord_logins ADD COLUMN admin INTEGER NOT NULL DEFAULT 0;
ALTER TABLE players ADD COLUMN discord_admin INTEGER NOT NULL DEFAULT 0;
