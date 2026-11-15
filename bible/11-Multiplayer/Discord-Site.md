# Discord and the website

What the website adds to Discord: an account linked to a Discord account, a sign-in with that link, one role for
linked members, each release's news in a channel, and the week's Reckoning on the server's calendar. The
moderators' queue (`11-Multiplayer/Chat-Safety-Arc.md`) is separate and unchanged. Each part is behind a switch,
off until the owner turns it on.

## How it works

**The link** (`server-account/src/discordSite.js`). A signed-in account is sent to Discord's own sign-in and comes
back to `/v1/discord/callback`. The trip carries a state the service marks with its own key, for one trip, for ten
minutes. The service keeps the Discord account's id and name and nothing else. A Discord account another player
holds is not taken, and the asker keeps its own link.

**Signing in with Discord** (`discordLoginStart`). The page asks for a device code first. The trip to Discord
approves that code for the linked account, and the page takes its session as any device does
(`server-account/src/deviceSignIn.js`). A banned account is approved nothing.

**The linked role** (`setLinkedRole`). The bot gives one role to a member who links and takes it back on unlink. A
member who is not on the server has no role to give; that is no failure.

**The news** (`server-account/src/discordClock.js` `discordNewsStep`). Once an hour the site's firing posts the
releases the channel has not heard, a few at a time, and marks each told.

**The Reckoning** (`discordEventsStep`). The next Reckoning is put on the server's calendar once, from the seat
week's own law (`src/net/townSeatLaw.js`).

**Appeals** (`server-account/src/appeals.js` `tellAppeals`). A new appeal's card links to the panel.

## Rules

- The bot never tries again what Discord refused. What Discord could not take waits for the next step.
- The bot's posts allow no mention.
- No step reads a player's play. LOOT-GATE holds for every post.
- Discord is code: the switches and ids are in `server-account/wrangler.toml`.

## Code and tests

- `server-account/migrations/0229_discord_site.sql` - the events the bot made
- `test/server/site_discord.test.js` - each part, with Discord a stand-in
- `test/site/site_discord_page.test.js` - the Account page's row and sign-in

## Open

- The application's redirect address is set in Discord's Developer Portal. The deploy cannot set it.
- Guild notes are not mirrored to Discord: they are a guild's own, and a channel would show them to everyone.
- Rich presence in the desktop app is not built. It needs the application's id and a switch in the launcher.
