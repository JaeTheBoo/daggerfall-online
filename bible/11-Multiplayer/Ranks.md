# Ranks

Two tracks a player climbs for good: **activity**, the hours an account has played, and the **market**, the silver it
has sold to other players. Each has three tiers. A tier reached is never taken back. The bot tells it in the market
channel, gives a linked player its Discord role, and keeps a board of the leaders pinned there. In the game each tier
grants a title, a glyph and, while its title is worn, a name painted in the tier.

## The tracks and tiers

The law is `src/net/rankLaw.js`. Each track's tiers are Bronze, Silver and Gold, and each tier's title is its Discord
role's name (`server-account/src/ranks.js` RANK_TITLES; the game words its titles through its text core):

| Track | Bronze | Silver | Gold | Thresholds (default) |
| --- | --- | --- | --- | --- |
| Activity | Wayfarer | Pathfinder | Living Legend | 25, 100, 300 hours played |
| Market | Peddler | Trader | Market Magnate | 250,000, 2,500,000, 25,000,000 silver sold |

The thresholds are config (`RANK_ACTIVITY_HOURS`, `RANK_MARKET_SILVER` in `server-account/wrangler.toml`): three whole
numbers, each above the last, else the defaults. Raising them later keeps every tier already reached. Only registered
accounts rank; a guest does not.

## How it is counted

**Activity** is `players.played_s`, the account's lifetime seconds in the game (`accounts.js` creditPlay), so the
hours played before the ranks began count.

**The market** is silver sold to other players: fixed-price sales in silver (`market_sales.total`), buy orders
filled (`market_fills`, units times price) and auctions sold (`market_auctions.high`). Sales in gold and sales to the
traders' patrons do not count. The sales are counted by their time, a window at a time, into `rank_tally`
(`server-account/src/ranks.js` countSales). The mark (`rank_state` 'count') moves in the same transaction as the
count, and only from where that hour read it, so two clock firings at once count a window once. Sales from the last
two minutes wait for the next hour.

**Catching up.** The first hours count the past sales a week at a time. While the count stands more than three hours
behind, tiers found are kept quietly and not told, so the first hours do not flood the channel.

## In Discord

Each quarter hour, in a firing of their own (`cron.js` CRON_RANKS, RANK_JOBS; `ranks.js` rankHour), never in the
hour's firing of thirty jobs at minute 41. Tiers are found in one statement a track however many are due
(`findTiers`, the hours read by their index, `0224_players_played_idx.sql`). Roles are given first, for the tiers
found by the firings before, then tiers found, told and the board kept. Each step runs on its own: one the database or
Discord refuses never keeps the others from running, its words are kept in `discord_state` ('rank_error'), and the
firing is counted failed in the clock's metrics:

- **Told.** Off: `DISCORD_RANK_TOLD` is "off", so no tier-up is posted and a tier found is kept as told
  (`0225_rank_told_quiet.sql` kept the backlog so). Set "on", new tiers are posted in the market channel
  (`DISCORD_MARKET_CHANNEL`), a few to a post: "**Ann** reached **Pathfinder** (100 hours played)." No one is pinged.
  A banned player is not named.
- **Roles.** A linked player is given the tier role on each track (`rank_roles`), and the lower one the bot gave
  is taken back, as is one on a track where the account holds no tier now. A role goes with its link: an unlink, a
  recovery or an erasure takes it back from that Discord account. A banned account's roles are taken back while the
  ban stands and given again when it ends. Up to 50 members a firing (`RANK_ROLES_MAX`); a refusal from Discord, such
  as a rate limit, waits for the next firing. The bot finds each role by name or makes it (no permissions, never
  mentionable, the tier's colour). A player not in the server is kept as given, so the bot does not ask again. Only a
  linked player is given a role; a link is made by Discord's own sign-in (`Discord-PDA.md`, The link).
- **The board.** One card pinned in the market channel: each track's top ten registered players, banned ones left
  out, with their tier. It is edited only when its lists change.

The bot needs Manage Roles across the server, its own role above the tier roles, and View Channel, Send Messages
and Pin Messages in the market channel. The deploy's summary says what it lacks (`tools/discordModCommands.mjs`
rankNeeds), never red.

## In the game

Each tier grants its title and glyph in the token's vocabulary (`src/net/identityToken.js` TITLES, GLYPHS; the keys
are `rankLaw.js`'s). An account holds every title up to the tier it reached on a track, so a Gold player may still
wear Bronze's, and shows each track's highest glyph alone: a compass for activity, a holed coin for the market, in the
tier's colour (`server-account/src/titles.js`). The tiers are written on the account row too (`players.rank_tiers`,
'a2 m1'), so the token's mint reads them from the row it already reads; `findTiers` keeps it with `rank_tiers`.

**The name.** A worn rank title paints its wearer's name over their head (`src/ui/playerBadge.js` rankNamePaint,
`src/ui/nameLayer.js`): Bronze in its colour, Silver as a gradient across the letters, Gold the same with its light
moving across them (`dfname-shimmer`), held still for a player who asks for less motion. The party's green outranks
it. Wearing another title, or none, clears it. The titles themselves are drawn in their tier's colour, Silver's and
Gold's as gradients; the market's are a shade warmer, so no two titles share a colour.

Each title and glyph has its Collections entry under The Ranks (`src/ui/collections/wardrobeCatalogue.js`), its words
in every complete language, and its glyph label on the account card.

## Rules

- A tier is kept for good, whatever the thresholds become (the owner).
- Only silver sold to other players counts for the market (the owner).
- No tier-up posts in the market channel: the pinned board alone (the owner).
- No post pings anyone; LOOT-GATE holds for every post.

## Daggerfall Unity

Daggerfall Unity has no online service, no market between players and no Discord; none of this is a DFU member.

## Code and tests

- `src/net/rankLaw.js` - the tracks, tiers, titles and thresholds
- `server-account/src/ranks.js` - counting, tiers, roles, the board; `server-account/migrations/0221_ranks.sql`
- `tools/discordModCommands.mjs` rankNeeds - the deploy's report
- `test/server/ranks.test.js`, `test/server/discord_setup.test.js`, `test/net/ranks_game.test.js`, `test/ui/rankname.test.js`
- `server-account/migrations/0222_rank_tiers_row.sql` - the tiers on the account row
- `server-account/migrations/0223_market_tiers_recheck.sql` - the market's tiers cleared once, to be found again on
  its present amounts
