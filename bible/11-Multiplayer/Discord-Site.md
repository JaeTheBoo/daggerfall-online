# Discord and the website

What the website adds to Discord: an account linked to a Discord account, a sign-in with that link, one role for
linked members, each release's news in a channel, and the week's Reckoning on the server's calendar. The
moderators' queue (`11-Multiplayer/Chat-Safety-Arc.md`) is separate and unchanged. Each part is behind a switch,
off until the owner turns it on.

## How it works

**The trip** (`server-account/src/discordSite.js`). A browser is sent to Discord's own sign-in and comes back to
`/v1/discord/callback`. The trip carries a state the service marks with its own key, good for ten minutes. The
address that begins a trip can be handed to anyone, so the door a browser comes back to changes nothing. It sends
the browser on to the Account page with a ticket in the address's fragment, good for two minutes. The trip ends
only where the ticket is shown with what the browser that began it alone holds.

**The link** (`discordLinkStart`, `discordLinkFinish`). A signed-in account begins it and proves its password
first. A guest has no password and links nothing. It ends when the same account's session shows the ticket. The
bot's door (`Discord-PDA.md`, from the launcher) is held to the same: the password first, Discord's own sign-in after.
Both end in one writer (`pdaLink.js` `writeLink`, with the role by `keepLink`). The service keeps the Discord
account's id and name, and what the journal's notices need. A Discord account another player holds is not taken,
and the asker keeps its own link. The only links kept are the ones Discord's own sign-in made.

**Signing in with Discord** (`discordLoginStart`, `discordLoginFinish`). The page asks for a device code first and
keeps the code's secret in its tab. It ends when the page shows the ticket and that secret together: the code is
approved in the link's own name and handed over as any device's is (`server-account/src/deviceSignIn.js`). A
banned account is handed no ticket. The session is written only while the link still joins that Discord account to
that player, so a code left approved opens nothing once the account is recovered, unlinked or erased.

**The linked role** (`setLinkedRole`). The bot gives one role to a member who links, and takes it back on unlink,
on a recovery, on a registration that found a link on a guest's row, and on erasure. A member who is not on the
server has no role to give; that is no failure. An erasure takes the role back before it removes the link, and
waits for a later firing where Discord could not take the ask (`server-account/src/accountErase.js`).

**The news** (`server-account/src/discordClock.js` `discordNewsStep`). About once an hour, for each running copy of
the service, the site's firing posts the releases the channel has not heard, a few at a time, and marks each told.
Only news newer than `NEWS_FRESH_S` is posted, so a channel switched on late hears the newest release and not
every one before it. Older rows are marked told unsent only in a step in which Discord answered a post and did not
refuse the bot. While nobody could hear it, no news is written off.

**The Reckoning** (`discordEventsStep`). The next Reckoning is put on the server's calendar once, from the seat
week's own law (`src/net/townSeatLaw.js`).

**Appeals** (`server-account/src/appeals.js` `tellAppeals`). An open appeal's card links to the panel. An appeal
answered before the channel heard of it has no card.

**The release a post is of** (`.github/workflows/site-news.yml`). After a release's notes are written again, the
workflow reads which release that was from the run's own log, and refreshes that one.

## Rules

- The bot never tries again a post Discord refused. What Discord could not take waits for the next step.
- A refusal of the bot itself is no post's fault: its token (401), its leave in the channel or server (403), or a
  channel or server that is not there (404). The step stops, marks nothing, and tries again at its next turn. It
  says so once for each running copy of the service, by the switch it holds up and the status (`botRefusedSaid`).
- The door a browser comes back to is counted in the database by the address's block, so every running copy of the
  service sees the count.
- Unlinking has no switch: it only closes something.
- The bot's posts allow no mention.
- No step reads a player's play. LOOT-GATE holds for every post.
- Discord is code: the switches and ids are in `server-account/wrangler.toml`.

## Code and tests

- `server-account/migrations/0229_discord_site.sql` - the events the bot made
- `server-account/migrations/0231_site_hardening.sql` - the links that Discord's own sign-in did not make, removed
- `test/server/site_discord.test.js` - each part, with Discord a stand-in
- `test/site/site_discord_page.test.js` - the Account page's row and sign-in

## Open

- The application's redirect address is set in Discord's Developer Portal. The deploy cannot set it.
- Guild notes are not mirrored to Discord: they are a guild's own, and a channel would show them to everyone.
- Rich presence in the desktop app is not built. It needs the application's id and a switch in the launcher.
