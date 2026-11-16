# Discord Bot

The game's own Discord bot: one application for the community server and the game. It answers slash commands and
buttons, keeps a live connection to Discord's Gateway, and is managed from a panel on the game's site
(`https://daggerfalljs.dev/panel/`) and on the website (`https://daggerfallonline.com/panel/`). The moderators' case cards and `/mod` (`Chat-Safety-Arc.md`) reach the game through
it. Features arrive as modules, each with its own settings in the panel.

## How it works

**The Worker.** `server-bot/` is its own Cloudflare Worker, `daggerfall-bot`, with its own D1 database, so the bot's load
never reaches the account service's. `server-bot/src/botWorker.js` wires the routes: `/v1/discord/interactions`,
the panel's sign-in under `/v1/auth/`, the panel's API under `/v1/panel/`, and `/health`.

**The Gateway.** One Durable Object, `BotGateway` (`server-bot/src/botGateway.js`), holds the one WebSocket to Discord.
The state machine is `server-bot/src/botGatewayCore.js`; the protocol is `server-bot/src/botGatewayLaw.js`. The
heartbeat runs on the object's alarm, not a timer: an alarm keeps the object resident, and an outbound socket alone
holds it fifteen minutes at most. The session's id, resume address and sequence are kept in storage. The stored
sequence is the last event handled, not the last received, so an evicted or redeployed object wakes on its next alarm,
finds no socket, and resumes from there: Discord replays what was missed or not yet handled.

The clock checks the Gateway each minute (`tick`) without cutting short a planned back-off. A fatal close (a refused
token, invalid intents) or a missing token stops it with the reason in its status. The stop keeps a digest of the
token and intents it met, never the token: once a deploy puts or rotates the token, or changes the intents, the next
check starts again. An owner's own Stop holds until Start. Intents the Developer Portal has not allowed yet (4014) wait
`INTENTS_WAIT_MS` (an hour) and are asked again. Every other close resumes or identifies again, backing off from one
second to a minute. Two starts at once share one attempt.

Events are handled one after another, in Discord's order, so no module's read and write runs beside another event's.
The heartbeat and the socket's own frames never wait behind them. An event held past `DISPATCH_HOLD_MS` (thirty
seconds) is logged and the next ones go on. The stored sequence only moves forward. Events for every server share the
one queue, as Discord sends them in one stream.

**Intents.** `BOT_INTENTS`: servers, members, moderation, server emoji, invites, voice, messages and reactions, message
content, scheduled events and AutoMod actions. Presences are left out. The deploy turns on the two privileged intents
(Server Members, Message Content) through Discord's API, which allows it for a bot in fewer than 100 servers. A session
keeps the intents it was identified with, and one saved with others is never resumed, so a deploy that changes them
takes effect at once.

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
behind its Discord permission, checked again from the interaction's own permissions, so a server's own command
settings never open one wider. One path (`moderate`) does every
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

**Welcome** (`server-bot/src/botWelcome.js`). A message when a member joins, mentioning only them; a direct message;
a goodbye; and roles for new members and for new bots. A message left empty is not sent. Roles wait for a set delay,
or until a member passes Discord's rules screening, since Discord refuses roles to a member still pending
(`welcome_pending`); the clock gives them.

**Welcome cards** (`server-bot/src/botCard.js`). `{welcome_card}` in an image link becomes a picture of the new member:
their avatar in a ring, their name, and two lines the settings set, in the server's colours and Jacquard 12. The bot
draws it with the account service's kit (`server-account/src/journalArt.js`) and reads the avatar with
`server-bot/src/botPng.js`. Its address carries its words, signed with a key drawn from the bot's token, so the bot
draws only cards it handed out and fetches avatars only from Discord. The key is `CARD_SIGNING_KEY`, which the deploy
makes once and never replaces, so rotating the bot's token breaks no card already posted. Discord keeps each card once
fetched.

**Levels** (`server-bot/src/botLevels.js`). Experience for one message a cooldown, a random amount in a set range,
and for each minute in voice (counted when a member leaves or moves, at most six hours a stay). Each level needs
5L² + 50L + 100 more than the last. No-experience channels and roles, and boosts for some roles. A level reached is
said once (in the channel, a set channel, or a direct message) and its reward roles given; rewards stack or only the
highest is kept. Experience given from the panel that reaches a reward is refused unless the giver could give its
role in Discord (`roleRefusal`).

`/rank` and `/leaderboard` answer in Discord. The leaderboard is public on the website
(`panel/index.html#lb=<server id>`, read from `/v1/public/levels/<server id>`) where the settings allow, with names and
levels and no user ids, so no avatars: Discord's avatar addresses hold them. It pages to `BOARD_OFFSET_MAX`. Managers can give, take and reset experience from the panel; a grant there is never announced.
Whether the level-up post mentions the member is a setting.
The cooldown is held in the Gateway object's memory, so most messages cost no database read.

**Role menus** (`server-bot/src/botRoleMenus.js`). Buttons, a list or reactions that members use to pick roles: any
number with take-back, one at a time, or kept once given. Publishing posts a menu, or edits the message it posted
(`rolemenu_posts`). The bot gives or takes only the roles a menu offers.

**Tags** (`server-bot/src/botTags.js`). Saved answers called up with the prefix in chat or with `/tag`, whose names
Discord offers as they are typed; a tag can be kept to some roles. A tag with an empty answer posts nothing.

**Announcements** (`server-bot/src/botAnnounce.js`). A message posted in each of up to ten channels, from the panel
now, or once, hourly, daily or weekly at a time in UTC. Each is sent once a time it falls due (`announce_sent`); a
missed minute is caught up, but one more than a quarter hour late is skipped. It mentions only the role or everyone its
settings name, put before its words. Send now says how many of its channels took it. Set to edit, an announcement
changes the post it made last in each channel (`announce_posts`) instead of posting again. Only a post Discord says
is gone is posted afresh; an edit refused for any other reason leaves that channel untold, so no second copy appears.
A save forgets the posts of announcements renamed or no longer edited. A mention pings only a new post.

A save that newly mentions everyone needs Discord's Mention Everyone, as in Discord itself (`everyoneSpots`); one an
owner set is kept by the managers' later saves.

**Giveaways** (`server-bot/src/botGiveaways.js`). `/giveaway start | end | reroll`, or the panel: a card with an Enter
button (pressed again to leave), an optional role required to enter, ended by the clock or by hand. Winners are drawn
with the platform's secure random source, each entry equally likely; a reroll leaves out the last winners where
enough entered. Only the winners are mentioned, and only where the setting says so. One draw is taken: the clock and
a manager's End at once draw once.

**Polls and suggestions** (`server-bot/src/botPolls.js`). `/poll` and the panel post Discord's own poll, two to ten
answers. `/suggest` posts a card with two votes; staff (Manage Messages) press Take it or Decline, and the card shows
who did. Nothing is stored: the card carries its state.

**Starboard** (`server-bot/src/botStarboard.js`). A message with enough of the set emoji is shown again in the starboard
channel with its count, edited as the count moves and taken down below the threshold (`starboard_posts`). The author's
own star counts only where the settings say.

**Tickets** (`server-bot/src/botTickets.js`). A posted button opens `ticket-<n>`, a channel hidden from everyone but
the member, the staff roles and the bot, up to a set number open a member. `/ticket add | remove` changes who sees it.
The member or staff close it: its messages go to the log channel as a file, then the channel is deleted.

**Birthdays** (`server-bot/src/botBirthdays.js`). `/birthday set | remove`. On the day, at the set hour in UTC, the bot
wishes the member well and gives the day's role, taken back the next day. Where the setting says so, the member is
mentioned before the words, since a mention inside an embed pings no one. 29 February is kept on the 28th in other
years.

**Voice rooms** (`server-bot/src/botTempVoice.js`). Joining the hub channel makes the member a voice room they manage
and moves them in; the room is deleted when the Gateway's cache shows it empty (`temp_voice`). A room no one could be
moved into goes at once, and one left empty while the bot was away goes when the server arrives again.

**Invites** (`server-bot/src/botInvites.js`). Each invite's use count is kept in the Gateway's cache; on a join the one
whose count rose is the one used (`invite_joins`). `/invites` counts a member's; the panel lists the top inviters.

**Stat channels** (`server-bot/src/botStats.js`). Channel names with live numbers (`{members}`, `{roles}`,
`{channels}`), renamed every ten minutes and only when the name changed, within Discord's limit of two renames in ten
minutes.

**Feeds** (`server-bot/src/botSocials.js`). New YouTube videos and RSS or Atom posts, read every ten minutes. The first
read only marks where a feed stands (`social_seen`); after that each new item is posted, oldest first, five at most a
read, mentioning only the role it names. A feed is read to `FEED_BYTES_MAX` (512 KiB) and its first `FEED_ITEMS_MAX`
(50) items, by index in one pass, so no feed holds up the others.

## The panel

**Sign-in** (`server-bot/src/botAuth.js`). Discord OAuth2 with PKCE and the `identify` scope alone. The bot reads who the
person is, then revokes Discord's token. The finished sign-in comes back to the page it started on, where that page is
on the panel's own site or one `PANEL_ORIGINS` names (`safeReturn`), as a one-use ticket in the address's fragment,
which never reaches a server or a Referer. The panel trades it for a session token sent as a bearer header, so the API
needs no CSRF defence. Only hashes of states, tickets and tokens are stored. A session ends after a week idle or a
month in all.

The panel trades only a ticket its own tab asked for in the last ten minutes (`SIGNING_KEY`, in the tab's storage),
sent with no session, so a link with someone else's ticket signs no one in and no one out. A refusal lets go only of
the session that call carried. A sign-out that cannot reach the bot is told at the next load.

**Levels** (`src/bot/botAccessLaw.js`). Each request works out the person's level in that server from Discord itself:
the server's owner and `BOT_OWNERS` are owners; Administrator or Manage Server is manager; Kick, Ban, Timeout or Manage
Messages is moderator; View Audit Log is viewer. The owners can grant a role panel access up to manager. A member's
roles are trusted for a minute, so a role taken away in Discord takes the panel away within a minute. While Discord
does not answer, roles read in the last `MEMBER_STALE_MS` (ten minutes) stand in; older ones do not.

**Settings** (`src/bot/botModules.js`, `src/bot/botConfigLaw.js`). Each module names its group, the levels that may see
and change it, and the shape of its settings. The panel draws its form from that shape (`src/panel/panelForm.js`) and
the bot checks every save against the same shape (`server-bot/src/botPanel.js`). A save carries the revision it read;
a newer one wins and the person is told to reload. A saved setting that no longer fits a changed shape is kept as far
as it can be (`salvage`): cut to a lowered limit, brought inside a range, or defaulted alone.

**Roles in settings** (`roleRefusal`). A role a save names where it was not named before is held to Discord's own rule
for giving it: the server's own and givable, and below the highest role of a person who holds Manage Roles. Where is
the setting (`roleSpots`), so a role the owner only named, in no-experience roles say, is new when moved into a reward
or a welcome's roles. A reward is where its level is, so one moved to a lower level is new there too. The server's owner and `BOT_OWNERS` are held only to the first. So no setting hands out a role its
author could not hand out in Discord.

**Channels in settings.** The bot's token reaches every server it is in, so a channel a save or an act names must be
one of that server's own (`snap.channels`); any other is refused. Every saved config is also read back through
`channelsWithin` with the server's channels, so no setting, whenever it was saved, makes the bot post in or rename
another server's channel.

**Messages** (`src/bot/messageLaw.js`, `src/panel/panelMessage.js`). Every message the bot posts for a server is a
message setting: words and up to ten embeds, each with Discord's parts (colour, author, title and link, description,
thumbnail, image, up to 25 fields, footer, time). The welcome, goodbye and direct message, tags, level-ups, birthdays
and announcements all use it. Placeholders such as `{user}`, `{name}`, `{server}` and `{avatar}` are filled when it
is sent (`fillSlots`, which every module's placeholders use); an unknown one stays as typed, so a typo shows.

A message may also carry up to 25 link buttons, five to a row, each with a link and words or an emoji. A button's emoji
is a real emoji or one of the server's own: another server's is refused on save, and one the server has lost is dropped
when the settings are read, since Discord refuses a whole message for an emoji it cannot show. A link may hold only the
placeholders its message can fill; any other is refused where it was typed. The values come from
`server-bot/src/botSlots.js`, which asks the account service and signs a card only when the message names them.

`messagePayload` builds what Discord is sent, and the bot and the panel both call it. It holds Discord's limits: 2000
characters of words, 6000 across the embeds, and no empty embed, field or button. A save is held to 6000, but filled
names can pass it; then the last descriptions are cut first, then the last fields go, then the last embeds. A link is
sent only when it is https once filled. A name's markdown is escaped where Discord reads markdown, and left as typed
in the author, footer and buttons. A message that cannot be read back takes its setting's default.

**The game's placeholders.** `{character}` and `{rank}` are a linked member's character and highest rank title
(`server-account/src/discordMember.js`). The account service answers only the bot's binding, only in the game's own
server, and only for a member who shows their DFO profile and is not banned. For anyone else `{character}` is their
name and `{rank}` says Unranked.

**The composer** (`src/panel/panelMessage.js`, `src/panel/panelComposerTools.js`). A message setting is drawn as an
editor beside a live preview (`src/panel/panelPreview.js`). The preview is drawn from `messagePayload` with this
server's name and the signed-in person's own details, card and character, and reads Discord's markdown in full:
headings, subtext, lists, quotes, code blocks, spoilers, mentions, server emoji and live times. Pickers put a
placeholder, a channel or role mention, a server emoji (`GUILD_EXPRESSIONS` keeps them) or a live time where the person
was typing. Every change can be undone, a burst of typing at a time. Starting designs (`src/panel/panelTemplates.js`)
are offered where the setting fills their placeholders. Discord's JSON goes out with its placeholders and comes in from
Discohook or a Discord message (`src/bot/messageJson.js`), held to the settings. The running total turns red past
6000 characters, and the bot refuses such a save. Leaving a page with changes not saved asks first.

**Test sends** (`server-bot/src/botPanelMessages.js`). Send a test posts the message as drawn, filled with the person's
own details, to their direct messages or a text channel of this server. It pings no one, needs the level that changes
the module, goes to the audit log, and a person may send six a minute.

**Pictures** (`server-bot/src/botMedia.js`, `src/panel/panelPictures.js`). Managers upload PNG, JPEG, GIF or WebP
pictures, up to 8 MB, from an image link's Upload button or the Pictures page. The bot knows a picture's kind by its
first bytes, keeps only what draws it (`server-bot/src/botScrub.js`): a JPEG its scans, colour profile and orientation;
a PNG and a WebP their picture chunks; a GIF its frames and loop count. EXIF with any GPS position, XMP, IPTC, comments,
thumbnails and anything after the file's end go. It keeps the picture in the `BOT_MEDIA` bucket under 128 random
bits, and serves it to anyone with the address, as Discord needs. A server keeps at most 100 pictures and 200 MB, held in
one statement so uploads at once cannot pass it; each upload and removal is audited.

**Tables and acts** (`src/panel/panelParts.js`). A module's tables page with the bot's own cursor; its acts are forms
drawn from their inputs' shape and checked by the bot against it. An act needs both its panel level and the Discord
permission it names, so a panel grant never adds a permission. Every save, every act, and every Gateway restart or stop
goes to the audit log, kept 180 days.

**Where it runs.** The panel is one of the website's pages, Discord bot (`panel/index.html`, `10-UI/Website.md`).
Its entry (`src/site/pages/panelPage.js`) starts the site's shell, then `startPanel` (`src/panel/panelMain.js`), which
draws into the page's root, `.bot-panel`. The panel's sheet is `src/panel/panel.css`: each rule names that root, so the
site's rules do not reach in, and it leaves the colours of windows, cards, plaques and fields to the kit, whose roles
name the panel's boxes (`scripts/siteSkin.mjs`). The skip link takes the focus to the panel and leaves its hash alone.
Every word from Discord is set as text, never as markup.

The website's own repository carries the panel as the game's parts (`tools/siteRepo.mjs`): each module it reaches, cut
to what the site reads, and its sheet whole. After a change to the panel, `node tools/siteRepo.mjs --game <checkout>`
writes them there again. That repository's `HOSTING.md` names what the page reaches: the bot, its database and bucket,
the account service and Discord.

`PANEL_ORIGINS` names every live site the panel runs on: only these may call the bot, and a sign-in comes back only
to them. It names no address on a person's own machine; a panel there signs in to a bot run there.
`PANEL_URL` is where `/panel` and the leaderboard's link send people. It moves to the website's address when the
website goes live.

## The game's side

The game's Discord features are the journal (`Discord-PDA.md`), the ranks and the herald's cards. They stay the
account service's: the bot passes each interaction it does not own to the service through its `ACCOUNTS` binding,
unchanged, and the game's `/mod` and journal commands ship in the bot's command list.

**Linking an account** by Discord's sign-in runs through the bot (`server-bot/src/botLink.js`). The game asks the
account service for an address on the bot with a sealed state. The bot runs the same sign-in as the panel, but keeps
Discord's token. Its own page names both accounts and runs no script. Only **Link** posts a one-use ticket back, and the
service asks Discord whose token it is. The token is revoked once used; the minute's clock drops a ticket nobody
confirmed in five minutes and revokes its token.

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
- `server-bot/src/botLink.js`, `server-bot/migrations/0006_link.sql`, `server-account/src/discordOauth.js` - linking an
  account by Discord's sign-in; `test/server/botlink.test.js`
- `src/bot/` - the law both ends read, and each module's shape; `test/bot/botlaw.test.js`
- `src/bot/messageLaw.js`, `src/bot/messageJson.js`, `src/panel/panelMessage.js`, `src/panel/panelPreview.js`,
  `src/panel/panelComposerTools.js`, `src/panel/panelTemplates.js` - messages, embeds, buttons, the composer and its
  preview; `test/bot/messagelaw.test.js`, `test/bot/messagejson.test.js`, `test/panel/composer.test.js`
- `server-bot/src/botSlots.js`, `server-bot/src/botCard.js`, `server-bot/src/botPng.js`,
  `server-bot/src/botPanelMessages.js`, `server-bot/src/botMedia.js`, `server-bot/src/botScrub.js`, `src/panel/panelPictures.js`,
  `server-bot/migrations/0007_messages.sql`, `server-account/src/discordMember.js` - placeholders, welcome cards, test
  sends and pictures; `test/server/botmessages.test.js`, `test/server/botscrub.test.js`,
  `test/server/discord_member.test.js`
- `server-bot/src/botKit.js`, `server-bot/src/botRegistry.js`, `server-bot/src/botCache.js` - the modules' context, their
  list and the Gateway's cache
- `server-bot/src/botModeration.js`, `server-bot/migrations/0002_moderation.sql` - moderation;
  `test/server/botmoderation.test.js`
- `server-bot/src/botLogs.js`, `server-bot/src/botAutomod.js`, `server-bot/src/botAntiraid.js`,
  `server-bot/migrations/0003_antiraid.sql` - logs, auto-mod and the raid guard; `test/server/botguard.test.js`
- `server-bot/src/botWelcome.js`, `server-bot/src/botLevels.js`, `server-bot/src/botRoleMenus.js`,
  `server-bot/src/botTags.js`, `server-bot/src/botAnnounce.js`, `src/bot/communityShape.js`,
  `server-bot/migrations/0004_community.sql` - the community modules; `test/server/botcommunity.test.js`
- `server-bot/src/botGiveaways.js`, `server-bot/src/botPolls.js`, `server-bot/src/botStarboard.js`,
  `server-bot/src/botTickets.js`, `server-bot/src/botBirthdays.js`, `server-bot/src/botTempVoice.js`,
  `server-bot/src/botInvites.js`, `server-bot/src/botStats.js`, `server-bot/src/botSocials.js`,
  `src/bot/engagementShape.js`, `server-bot/migrations/0005_engagement.sql` - the engagement modules;
  `test/server/botengagement.test.js`
- `panel/index.html`, `src/site/pages/panelPage.js`, `src/panel/` - the panel's page, its entry and its sheet;
  `test/panel/panel.test.js`, `test/site/panel_page.test.js`
- `.github/workflows/bot-deploy.yml`, `tools/botSetup.mjs` - the deploy; `test/server/botdeploy.test.js`
- `test/botRig.mjs` - the rig: a D1, a fake Discord, signed interactions, the Gateway and the account service

## Open

- The Privacy Policy does not yet name what the bot keeps: a signed-in person's Discord id, name and avatar, the audit
  log, moderation cases, a week of messages' words where logs are on, and the pictures servers upload. Nor does it
  say that a linked player who shows their profile has their character and rank named in the game's server. Adding
  them re-dates the policy, which is the owner's call.
- Twitch alerts need a Twitch application's client id and secret; until the owner adds them, feeds cover YouTube and
  RSS only.
- Music is not offered: a Worker cannot carry Discord's voice connection.
