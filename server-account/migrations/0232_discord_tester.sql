-- Discord's word on who is a QA Tester (src/discordLogin.js, src/titles.js discordTester). Where the config names
-- Discord's tester roles (DISCORD_TESTER_ROLES), an account that held one at its last sign-in or renewal through
-- Discord holds the title The Prototype. `discord_logins.tester` is that word at the callback of a sign-in under way;
-- `players.discord_tester` is that word as of the account's last sign-in or renewal, written at each one, so a role
-- taken away is gone at the next.
-- Read who holds it: SELECT handle FROM players WHERE discord_tester = 1.
ALTER TABLE discord_logins ADD COLUMN tester INTEGER NOT NULL DEFAULT 0;
ALTER TABLE players ADD COLUMN discord_tester INTEGER NOT NULL DEFAULT 0;
