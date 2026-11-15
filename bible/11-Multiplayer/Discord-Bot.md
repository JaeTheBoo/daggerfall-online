# Discord Bot

The game's own Discord bot: one application for the community server and the game. It answers slash commands and
buttons, keeps a live connection to Discord's Gateway, and is managed from a panel on the website
(`https://daggerfalljs.dev/panel/`). The moderators' case cards and `/mod` (`Chat-Safety-Arc.md`) reach the game through
it. Features arrive as modules, each with its own settings in the panel.

## How it works

**The Worker.** `server-bot/` is its own Cloudflare Worker, `daggerfall-bot`, with its own D1 database, so the bot's load
never reaches the account service's. `server-bot/src/botWorker.js` wires the routes: `/v1/discord/interactions`,
the panel's sign-in under `/v1/auth/`, the panel's API under `/v1/panel/`, and `/health`.

**The Gateway.** One Durable Object, `BotGateway` (`server-bot/src/botGateway.js`), holds the one WebSocket to Discord.
The state machine is `server-bot/src/botGatewayCore.js`; the protocol is `server-bot/src/botGatewayLaw.js`. The
heartbeat runs on the object's alarm, not a timer: an alarm keeps the object resident, and an outbound socket alone
holds it fifteen minutes at most. The session's id, resume address and sequence are kept in storage. An evicted or
redeployed object wakes on its next alarm, finds no socket, and resumes, so Discord replays what was missed.

The clock checks the Gateway each minute (`tick`) without cutting short a planned back-off. Fatal closes (a refused
token, refused intents) stop it with the reason in its status until an owner restarts it. Every other close resumes or
identifies again, backing off from one second to a minute. Two starts at once share one attempt.

**Intents.** `BOT_INTENTS`: servers, members, moderation, invites, voice, messages and reactions, message content,
scheduled events and AutoMod actions. Presences are left out. The deploy turns on the two privileged intents (Server
Members, Message Content) through Discord's API, which allows it for a bot in fewer than 100 servers.

**What it keeps.** `server-bot/src/botDispatch.js` keeps each server's snapshot (name, owner, roles, channels, member
count) in `guild_snapshot` from the Gateway's events, so the panel's pickers never ask Discord. The Gateway object's
own SQLite (`server-bot/src/botCache.js`) keeps what Discord does not resend: members' nicknames and roles, who sits in
which voice channel, invites' use counts, and a message's words for a week, kept only where the logs module is on.
Before an update or a deletion reaches the modules, the dispatcher puts the earlier state on the event as `previous`.

**Interactions.** `server-bot/src/botInteractions.js` checks Discord's Ed25519 signature over the exact bytes and
refuses one older than five minutes. A command the bot declares (`server-bot/src/botCommands.js`), or a component
whose custom id starts `bot:`, is the bot's. Everything else goes to the account service through its `ACCOUNTS`
binding, bytes and signature unchanged, at the service's public address because it builds links from it. The bot's
own answers are private and ping no one.

**Discord's API.** Every call goes through `server-bot/src/botRest.js`: the User-Agent Discord asks for, an 8-second
timeout, the per-route buckets and the global limit from Discord's headers, one wait of up to five seconds on a 429,
and an audit-log reason where an action takes one. A call never throws and never logs the token or a webhook's token.

## Modules

A feature is a module: its shape in `src/bot/` (settings, the panel's tables and acts) and its server side in
`server-bot/src/`, listed once in `server-bot/src/botRegistry.js`. A module may declare slash commands, buttons
(custom id `bot:<module>:...`), Gateway handlers, a job for the minute's clock, tables, acts, and a step after its
settings are saved. Its handlers, commands and buttons run only in a server where it is on, and are handed its settings.
Each module is handed the same context (`server-bot/src/botKit.js` `BotCtx`); a module that acts through another
calls that module's exported function, so an act is the same wherever it starts.

**Moderation** (`server-bot/src/botModeration.js`). `/warn`, `/timeout`, `/untimeout`, `/kick`, `/ban` (with an end and
the messages to delete), `/unban`, `/note`, `/cases`, `/unwarn`, `/purge`, `/slowmode`, `/lock` and `/unlock`, each
behind its Discord permission, checked again from the interaction's own permissions. One path (`moderate`) does every
act: Discord first, then a case numbered per server (`mod_cases`), the member's direct message (before a kick or a ban,
while it can still reach them), and a card in the log channel. No one acts on the owner, themselves, the bot, or a
member whose highest role is not below both theirs and the bot's.

Warnings count for a set number of days. Automatic steps time out, kick or ban at a count of warnings, as the bot.
Temporary bans are lifted by the clock, a bounded number a minute, each with a case of its own. The panel shows the
cases and the bans, and offers every act; an act there needs the Discord permission it names, as a command does.

**Logs** (`server-bot/src/botLogs.js`). Edits and deletions with the words before and after, deletions in bulk, joins
with the account's age, leaves with the roles held, nickname and role changes, voice joins, moves and leaves, bans
made outside the bot, and channels and roles made or deleted, each kind to its own channel. Ignored channels and bots'
messages are left out. A message the bot never saw is said to be unseen.

**Auto-mod** (`server-bot/src/botAutomod.js`). Discord's own AutoMod blocks the blocked words, Discord's word lists,
spam and mass mentions before anyone sees them. On each save the bot makes, changes or deletes its own rules, named
"DFO: ...", and leaves rules made by hand alone. The bot's own filters read each message for invites, links to sites
not allowed, capitals, emoji, floods and repeats; each deletes, warns or times out, and a warning or a time-out is a
moderation case. Moderators (Manage Messages), exempt roles and exempt channels are left alone.

**Raid guard** (`server-bot/src/botAntiraid.js`). Enough joins inside the window start raid mode (`raid_mode`), which
outlives a restart. While it lasts, each new member is reported, timed out or kicked, and the server's verification
level can be raised and is given back when the clock ends it. Accounts younger than a set age are reported, timed out
or kicked. The panel starts and ends raid mode.

## The panel

**Sign-in** (`server-bot/src/botAuth.js`). Discord OAuth2 with PKCE and the `identify` scope alone. The bot reads who the
person is, then revokes Discord's token. The finished sign-in comes back as a one-use ticket in the address's fragment,
which never reaches a server or a Referer. The panel trades it for a session token sent as a bearer header, so the API
needs no CSRF defence. Only hashes of states, tickets and tokens are stored. A session ends after a week idle or a
month in all.

**Levels** (`src/bot/botAccessLaw.js`). Each request works out the person's level in that server from Discord itself:
the server's owner and `BOT_OWNERS` are owners; Administrator or Manage Server is manager; Kick, Ban, Timeout or Manage
Messages is moderator; View Audit Log is viewer. The owners can grant a role panel access up to manager. A member's
roles are trusted for a minute, so a role taken away in Discord takes the panel away within a minute.

**Settings** (`src/bot/botModules.js`, `src/bot/botConfigLaw.js`). Each module names its group, the levels that may see
and change it, and the shape of its settings. The panel draws its form from that shape (`src/panel/panelForm.js`) and
the bot checks every save against the same shape (`server-bot/src/botPanel.js`). A save carries the revision it read;
a newer one wins and the person is told to reload.

**Tables and acts** (`src/panel/panelParts.js`). A module's tables page with the bot's own cursor; its acts are forms
drawn from their inputs' shape and checked by the bot against it. An act needs both its panel level and the Discord
permission it names, so a panel grant never adds a permission. Every save, every act, and every Gateway restart or stop
goes to the audit log, kept 180 days.

The page is `panel/index.html` with `src/panel/panelMain.js`. It takes the site's skin from `scripts/landingHtml.mjs`
`transformPanel`, as the landing page and the documents do. Every word from Discord is set as text, never as markup.

## The deploy

`bot-deploy.yml` creates the database if it is missing, runs the migrations, reads the application's id from Discord,
deploys, puts `DISCORD_BOT_TOKEN` and `DISCORD_CLIENT_SECRET`, checks `/health` for `BOT_VERSION`, and last points
Discord at the bot (`tools/botSetup.mjs`): the Interactions Endpoint URL, the whole command list, the bot's permissions
in the moderators' channel, and the two intents. The account deploy no longer touches Discord's end.

Two steps stay a person's, because Discord offers them in its Developer Portal alone: copying the application's OAuth2
client secret into the repository secret `DISCORD_CLIENT_SECRET`, and adding the bot's
`/v1/auth/discord/callback` under OAuth2, Redirects. The deploy's summary says when either is missing. A person also
invites the bot and places its role.

## Rules

- Discord is code: the bot changes by changing `server-bot/` and merging.
- The panel never grants more than Discord does, and only the owners hold owner.
- The game's moderation of accounts stays the account service's: the bot passes it on and never decides it.
- The bot's own answers ping no one. LOOT-GATE holds for every post.
- One Gateway connection for the whole bot.

## Daggerfall Unity

Daggerfall Unity has no Discord bot and no online service; none of this is a DFU member.

## Code and tests

- `server-bot/src/botWorker.js`, `server-bot/wrangler.toml`, `server-bot/migrations/0001_core.sql` - the Worker, its
  config and its database
- `server-bot/src/botGateway.js`, `server-bot/src/botGatewayCore.js`, `server-bot/src/botGatewayLaw.js`,
  `server-bot/src/botDispatch.js` - the Gateway; `test/server/botgateway.test.js`
- `server-bot/src/botRest.js` - Discord's API; `test/server/botrest.test.js`
- `server-bot/src/botInteractions.js`, `server-bot/src/botCommands.js`, `server-bot/src/botAuth.js`,
  `server-bot/src/botPanel.js`, `server-bot/src/botStore.js` - interactions, sign-in and the panel's API;
  `test/server/botworker.test.js`
- `src/bot/` - the law both ends read, and each module's shape; `test/bot/botlaw.test.js`
- `server-bot/src/botKit.js`, `server-bot/src/botRegistry.js`, `server-bot/src/botCache.js` - the modules' context, their
  list and the Gateway's cache
- `server-bot/src/botModeration.js`, `server-bot/migrations/0002_moderation.sql` - moderation;
  `test/server/botmoderation.test.js`
- `server-bot/src/botLogs.js`, `server-bot/src/botAutomod.js`, `server-bot/src/botAntiraid.js`,
  `server-bot/migrations/0003_antiraid.sql` - logs, auto-mod and the raid guard; `test/server/botguard.test.js`
- `panel/index.html`, `src/panel/` - the panel; `test/panel/panel.test.js`
- `.github/workflows/bot-deploy.yml`, `tools/botSetup.mjs` - the deploy; `test/server/botdeploy.test.js`
- `test/botRig.mjs` - the rig: a D1, a fake Discord, signed interactions, the Gateway and the account service

## Open

- The Privacy Policy does not yet name what the bot keeps: a signed-in person's Discord id, name and avatar, the audit
  log, moderation cases, and a week of messages' words where logs are on. Adding it re-dates the policy, which is the
  owner's call.
- The modules to come: community, engagement, and the game's own features through the bot.
