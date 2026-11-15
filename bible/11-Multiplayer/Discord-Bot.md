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
count) in `guild_snapshot` from the Gateway's events, so the panel's pickers never ask Discord. Feature modules add
their handlers by event name; a handler that throws is logged and stops no other.

**Interactions.** `server-bot/src/botInteractions.js` checks Discord's Ed25519 signature over the exact bytes and
refuses one older than five minutes. A command the bot declares (`server-bot/src/botCommands.js`), or a component
whose custom id starts `bot:`, is the bot's. Everything else goes to the account service through its `ACCOUNTS`
binding, bytes and signature unchanged, at the service's public address because it builds links from it. The bot's
own answers are private and ping no one.

**Discord's API.** Every call goes through `server-bot/src/botRest.js`: the User-Agent Discord asks for, an 8-second
timeout, the per-route buckets and the global limit from Discord's headers, one wait of up to five seconds on a 429,
and an audit-log reason where an action takes one. A call never throws and never logs the token or a webhook's token.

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

**Modules** (`src/bot/botModules.js`, `src/bot/botConfigLaw.js`). Each module names its group, the levels that may see
and change it, and the shape of its settings. The panel draws its form from that shape (`src/panel/panelForm.js`) and
the bot checks every save against the same shape (`server-bot/src/botPanel.js`). A save carries the revision it read;
a newer one wins and the person is told to reload. Every save, and every Gateway restart or stop, goes to the audit
log, kept 180 days.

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
- `src/bot/` - the law both ends read; `test/bot/botlaw.test.js`
- `panel/index.html`, `src/panel/` - the panel; `test/panel/panel.test.js`
- `.github/workflows/bot-deploy.yml`, `tools/botSetup.mjs` - the deploy; `test/server/botdeploy.test.js`
- `test/botRig.mjs` - the rig: a D1, a fake Discord, signed interactions, the Gateway and the account service

## Open

- The Privacy Policy does not yet name what the panel keeps: a signed-in person's Discord id, name and avatar, and the
  audit log. Adding it re-dates the policy, which is the owner's call.
- The modules to come: moderation and logs, community, engagement, and the game's own features through the bot.
