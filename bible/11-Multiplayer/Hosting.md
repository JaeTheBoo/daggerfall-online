# Hosting on our own boxes

How the relay, the account service and the game server run on machines we rent, outside Cloudflare. Both realms run
this way. Players meet this page's work as each realm's addresses: `daggerfalljs.dev` for live's page, with `relay`,
`accounts` and `gs` for its services, and `beta.daggerfalljs.dev`, `beta-relay`, `beta-accounts` and `beta-gs` for
the beta's.

`Deploy-Map.html` beside this page draws every way a change reaches a box, a website or a desktop app: what starts
it, which steps it stops at, and where it lands. Open it in a browser.

## How it works

### The boxes

**Each realm runs on one box.** The box runs the relay, with the characters' homes, the game server, and the account
service with its database, saves, vault and crons. The relay and the game server reach the account service at
`127.0.0.1:8787` on the same box. The repository's variables `LIVE_BOX_HOST` and `BETA_BOX_HOST` name the two boxes.
Each deploy runs `realm-stack.sh` with no `VAULT_AT`, so it stands up all three (`Live-Move.md`).

**Caddy** on each box terminates TLS for the realm's names, spreads each service over its processes, and closes the
runtime's own routes (`/__*`, `/cdn-cgi/*`). Each service is a systemd unit that restarts itself: one unit a relay
process under `dfo-<realm>-relay.target`, the game server, and the account service's supervisor.

**Across two boxes.** The scripts can also run a realm's account service on a second box, over a WireGuard line
(`box-link.sh`): `wg0`, with the realm's box at `10.66.0.1` and the second box at `10.66.0.2`. Neither realm runs
this way. The deploy door runs `realm-stack.sh` with no `VAULT_AT`, so it stops on a box whose account service is
across the line. A run by hand with `VAULT_AT=10.66.0.2:8787` sends the service across instead of running it.

**The line's ports.** Its UDP port 51820 answers only the other box. Over the line each box answers one port. The
second box's Caddy at `10.66.0.2:8787` spreads the account service's workers. The realm box's Caddy at
`10.66.0.1:8400` spreads its relay processes. The relay and the game server still reach the account service at
`127.0.0.1:8787`, which the realm box's Caddy sends across the line. Caddy starts after the line, since it binds
sites to it.

**Setup** is the scripts in `infra/realm/`, each safe to run again. `box-base.sh` makes a box: packages, Node, Caddy,
the `dfo` user, the firewall, fail2ban and a GitHub deploy key. `box-tune.sh` raises the kernel's limits for
thousands of sockets and paces them with BBR. `realm-stack.sh` makes a realm's services on its box: keys, the realm's
configs, the relay's rooms laid out for its count, the units and Caddy. `realm-page.sh` points a new build at the
realm, swaps it in and serves it. `secret-door.sh` lets a workflow send the box the account service's secrets. Across
two boxes, `box-link.sh` makes the line on each, `vault-stack.sh` makes the second box's account service, and
`grant-key.sh` gives it the game server's grant key. Every box writes its configs with `realmConfigs.mjs`.

**Deploying live.** A push to main deploys live through `deploy.yml`: the verify, then the box job, which sends the
commit through the box's deploy door (`deploy-door.sh` makes it; the key is `LIVE_DEPLOY_SSH_KEY`). Its one command takes
only a commit of main that is not older than the box runs, on a clean checkout, that carries `realm-stack.sh`. It checks
the commit out, runs `npm ci` where a lock file moved, then `realm-stack.sh` and `realm-page.sh --build`. The deploy runs
as the unit `dfo-deploy`, so a cancelled run never stops it halfway, and a second deploy waits for the first. Then the
job reads live's versions from its public names, and the site is published. A commit that moves `RELAY_VERSION` is
swept with 500 seeds a band first.

**Deploying the beta.** The `beta-deploy` workflow deploys a branch to the beta, by hand only. Anyone who can run
workflows types the branch's name in the Actions tab, and may tick `force` to restart the relay at once. The run pins
the branch's head and sends it, with the branch, through the beta box's door. That door is `deploy-door.sh` run with
`BRANCH='*'`, and its key is `BETA_DEPLOY_SSH_KEY`. It deploys as live's does, but takes any branch, and goes back as
readily as on. The run then checks that the beta serves the branch's own versions. The beta's data stays as newer code
left it, so an older branch may not read all of it. One beta deploy runs at a time.

**Serving the website.** The page at `/` is dfo-website's once the box serves a release. `realm-page.sh` sends `/`,
`/index.html` and `/site/*` to `$REALM_SITE/served` (`realms.mjs`), a folder no game build replaces, and only when
the file is there. Otherwise the game's own page answers. Those answers carry the website's header policy,
`SITE_POLICY` in `site-pull.sh`: dfo-website's meta policy plus `frame-ancestors 'none'`. A browser enforces both, so
the page can only narrow what the box allows. A release swaps the folder and never reloads Caddy. `/site/RELEASE`
names the commit served and its build digest, the sha256 of the sums list dfo-website's build writes. A new address
on the site needs a change to `realm-page.sh` first.

**The website's gate.** The unit `dfo-site-pull` runs every five minutes as `dfo-site`, a user the unit shuts out
of `/srv/dfo` and that cannot open the realm's secrets, with a read-only token for dfo-website. It swaps a new commit
in only when GitHub shows that every first-parent commit since the installed one merged one pull request with nothing
added. A person who neither opened it nor committed to it must have approved its final head before the merge, and
`ci.yml`'s two `verify` jobs must have passed on the new commit. The tree must meet the rules dfo-website's CI holds:
layout, names, file types, caps, and a page in strict UTF-8 with its one policy tag. A round waits while a game deploy
holds the box. A refusal keeps the site and fails the unit, which raises `ServiceFailed`, as does an hour of GitHub
unanswered or CI unfinished.

**The website by hand.** The owner runs each as root. On a new box, `site-pull.sh setup <commit>` installs the pull,
stores the token unless one is kept, and serves that commit, following nothing. `on` then follows `main`; on the
beta, `on rehearsal` follows that branch. `token` replaces the token, and keeps the old one if GitHub refuses the
new one. `at <commit>` serves one commit of `main` or `rehearsal`, on any realm, and follows nothing; `on` then
proves from there. `setup` and `at` are root's own commands: they check the tree's rules, and the review and CI proof
applies to every commit the box follows after them. `hold` stays on the commit served, `back` serves the one before
from the box's own copy, and `off` gives `/` to the game's page (`off --no-page` once it has none). Each writes
`/etc/dfo-site/pull` and starts a round.

`status` shows the state, the release served, the one before, the last decision and the token's expiry. After `off`
nothing is served, so `hold` refuses. A command whose round writes no decision says so, and
`journalctl -u dfo-site-pull` says why. Each game deploy writes the command, units and the realm's folder again, so
after a realm change `on` is all the owner runs.

**What a deploy carries.** A merge deploys only the parts its files moved since the last run of `deploy.yml` that
passed (`infra/realm/deployParts.mjs`). The client is the page, the GitHub Pages site and the desktop release. The
server is the box's services and scripts. A module in `src/` that a service imports moves both. A file nothing is
built from, such as the bible or a test, moves neither. A path the script cannot place moves the client. The box job
runs for either part, since the box serves the page too. The site is built only when the client moved, and
`release-desktop.yml` cuts a release only when the client moved since the newest release. A run by hand deploys both
parts. The landing page's count of tests waits for the next client deploy.

**What a deploy restarts.** `realm-stack.sh` restarts a service only when its code or its start settings moved, or it
is not running. `runningCode.mjs` names the files each service runs: what its entries import, its data and the lock
files. The stack records each service's fingerprint once every service answers, so a start that failed is restarted
by the next run. A relay restart drops every player, so it waits until no siege is live and every Elite Breach stands
between trials (`relay-hold.sh`), and the others wait with it. `RELAY_FORCE=1`, or `force` on a run of `deploy.yml`
by hand, restarts the relay at once and voids each breach opened before it. `RESTART=all` restarts every service. A
count or mode the box runs with stays unless the caller names another.

**Players told.** Before it restarts the relay, the game server or the account service, the stack tells every player
what is being updated, through the relay's restart door (`Server-Update-Notice.md`). When anyone is on it waits
`RESTART_TELL_S` seconds (60 by default), so each page can save. Once every service answers again, it tells them the
update is done. `RESTART_TELL_S=0` tells nobody. A relay that does not answer tells nobody, and the deploy goes on.

**Hand-run operations.** Four workflows run by hand read or change live's account database: `account-recovery`,
`guild-grant`, `server-post` and `sd-clears`. Each step goes through the box's operation door (`operation-door.sh`
makes it; the key is `LIVE_OPERATION_SSH_KEY`). The workflow sends the step's name and its inputs as `NAME=value`
lines (`operation-call.sh`), never SQL. The door's one command lets in only a step `operations.mjs` names, with the
inputs that step reads, each once and on one line. It waits out a running deploy, then runs `operations.mjs` as dfo
with nothing else in its environment. That runs the step's tested tool from the deployed checkout and sends the
statement to the account store's own D1 port, the one the service's workers reach the database by. The answer prints
as `wrangler d1 execute --json` printed it, so each workflow's summary reads it unchanged.

**Backups** of the box's state go to the CI box every 15 minutes and before each deploy (`infra/backup/`,
`Backups.md`). **Live's accounts and saves** come off Cloudflare onto the box with `infra/live-move/`
(`Live-Move.md`).

**Realms.** A box serves one realm: the beta or live. `REALM` (`beta` or `live`) names it on the stack's first run,
which records it in `/srv/dfo/realm`. A later run that names none keeps it, and one that names the other stops, since
two realms would share the box's ports. A box with no record serves the beta. `realm-retire.sh <realm>` takes a
realm off a box: a kept snapshot first (`retire-<realm>`), then its units, its sudo rule and its sites, with the
website pull turned off, and the record last. Its folder stays, for a restore on another box. Each realm has its
own folder (`/srv/dfo/<realm>`), units (`dfo-<realm>-*`), configs (`wrangler.<realm>.toml`) and served folders. The
scripts that run from a copy, such as the backup client and the secret door, read the record each time.

**Each realm's names** are in `src/net/realmHosts.js`, the one table of them, which `realms.mjs` reads. The beta's are
`beta.daggerfalljs.dev`, `beta-accounts`, `beta-relay`, `beta-gs` and `staff.beta`. Live's are `daggerfalljs.dev`,
`accounts`, `relay`, `gs` and `staff`, and `www.daggerfalljs.dev` sends a browser on to the page with the path it asked.
Each box's watch probes both realms' public names, wherever DNS points them.

**The page joins only its realms' servers.** It hands the relay and the game server the player's sign-in, so it joins
the relay a link's `?server=` or the Relay setting names only where that is a realm's own relay or one on this machine
(`isRealmServer`), and the main realm's relay otherwise (`src/scenes/realmHomeHost.js` `realmRelayOf`). A `?gs=` is held
to the realms' game servers the same way. A realm's own server is joined only over `wss:`.

**On one box** the account service runs beside the relay under `run.mjs`, and no line is made. The laws the service
reads (`HANDOVER`, `LOST_SPOILS`, `STAFF_METRICS`) go into its file on the box too. The stack's Caddyfile gathers
`/etc/caddy/sites/`, where `realm-page.sh` writes the page's site. The page's script stops rather than replace a
Caddyfile of the stack's that does not. The page and the staff page answer at the realm's names once those point at
the box.

**Caddy reloads drop nobody.** Caddy closes the sockets it carries when its config reloads, and the box's unit
reloads with `--force`. So the stack and the page reload Caddy only when its config changed (`realm.sh`
`caddy_reload_if_changed`), and a page deploy changes none. The relay's and the game server's proxies keep a socket
open for an hour through a reload that must happen (`stream_close_delay`). The internal site the relay and the game
server call the account service on names no address, as Cloudflare's bindings named none, so the address limit
counts players alone.

**The box's page.** `realm-page.sh --build`, run after each pull, builds the box's own commit in `/srv/dfo/page-build`,
a worktree with its own packages, and serves it, so the services' checkout is never touched. It keeps the served page
instead when no file a page is built from changed since that page was built (`realm_page_after` in `realm.sh`). The
commit the served page was built from is recorded in `$REALM_DIR/running/page`. Delete it to have the next deploy
build the page again. The build names each file under `/assets/` by its content, so the page tells a browser to keep
those a year and never ask again (`Cache-Control: immutable`). Only a file that is there is kept that way. The page
itself and every other file get no such word. Each build writes the patch notes beside the game's page
(`scripts/patchNotesFeed.mjs`, `10-UI/Changelog-Window.md`).

**The staff site.** `realm-page.sh` serves the staff page at the root of its own site (`STAFF_SITE`), with the
build's `/assets/` and nothing else. Its `/staff/` and the game's `/staff/` send a browser to that root. Every answer
carries a policy of its own (`STAFF_POLICY`): only the site's own scripts run, it talks to itself and the realm's
account service alone, and no page may frame it. It also says no referrer and no sniffing, and the page is never
cached. The game's pages keep their headers as they were. The realm's word for the staff page is the file
`/realm.js`, since the policy runs no inline script. The script that writes it runs from
a folder `mktemp -d` makes, never a fixed path under `/tmp`.

**The Discord link.** The link to hand out is the page's `/discord`. Caddy sends it with a 302 to the account
service's `/v1/discord`, which sends it on to `DISCORD_INVITE_URL` (`server-account/src/discordLink.js`). So a new
invite is that one setting, and a link already handed out follows it. A 301 would not, since a browser keeps one.
Only the bare path redirects: `/discord/` is the Discord sign-in's return page.

**Names from live.** For the beta, `realmConfigs.mjs` blanks every staff, Discord and Patreon list in Cloudflare's
config, so no live name is staff on the beta. The title lists stay (`BETA_TITLE_LISTS`), since the beta holds live's players. Each
gives its players a title, a glyph or an aura, and nothing they may do. The Dungeon Master's and the Shadow Fang's
lists stay blank, since their glyphs open staff commands. A list live's config gains later is blank on the beta
until it is named there. The server's Discord invite stays, since it grants nothing.

**The box's threads are split** by `realm-stack.sh`'s counts, which a deploy keeps. Live's box runs 12 game server
room workers, 10 relay processes and 4 account service workers. That leaves the rest to the game server's main thread,
Caddy and the system (`Live-Move.md`). On that box, at 2,000 bots the game server used about 4 cores; at 800, the
relay used about 3. The beta's box has 18 cores, each about three times slower than live's.

**A service that runs away is stopped alone.** systemd stops and starts again an account service past
`ACCOUNTS_MEMORY_MAX` and a relay process past `RELAY_MEMORY_MAX`, both in `realm.sh`. Each is about twice the most
live's held in a month: 8 GB over 4.1, and 4 GB over 2.0. The game server has no such cap. It holds every room and is
the box's biggest process, so without the others' caps it is the one the system would stop.

**Each realm is apart from Cloudflare** by generated `wrangler.<realm>.toml` files, kept out of git. They hold the
realm's own identity keys and addresses. Where Discord signs players in, a staff list grants no power
(`titles.js` `powerList`): Discord's roles make the staff. A name a list holds is still one a new account never
takes. Each account config names the staff site's page, `STAFF_DISCORD_PAGE`, where its Discord sign-in comes back
(`Staff-Page.md`).

**Live keeps every setting** of Cloudflare's two configs at Cloudflare's value: the staff lists, the Discord bot,
Patreon, the shop, the Discord roles its events ping and the boss fights' `BOSS_BODY` line. Only the addresses
change, to live's own. The beta blanks the staff lists but the title lists, the bot's and Patreon's settings and
those roles, so it never speaks in live's server, and it counts boss fights' bodies. The beta lets in the holders of
its roles. Live puts Discord beside the password, for any Discord account (`DISCORD_LOGIN = "on"`). Both name the
same admin roles. Each game server signs its grants for its own realm, so a grant opens in no other.

**Live's run-time relay settings.** A developer's `/relay` settings live in the hub's storage, which moves to the box
only with the hub's copy (`Live-Move.md`). Live's relay config therefore also sets the one setting live's hub holds,
the lease door, as a var (`realmConfigs.mjs` `LIVE_RELAY_SETTINGS`). Every other setting keeps its default, as on
Cloudflare: the spawn grants are measured, and the three build doors (`grantDoor`, `lootDoor`, `groundGate`),
`grantRoll` and `grantStrip` are off. A setting the hub holds, from the copy, a developer or the staff page's Settings
tab, wins over its var.

**Receipts from before the switch.** The box's relay signs with a gate key of its own (`realm-stack.sh`), and
Cloudflare's private half cannot be read back. A player keeps a reward's receipt for up to its week, or a month for a
card table's, before the service pays it. So live's account config names Cloudflare's public half as
`GATE_PUBLIC_KEY_BEFORE` (`realmConfigs.mjs` `LIVE_GATE_KEY_BEFORE`, read from live's `/v1/relaykey`). A signature the
gate key refuses is checked with it (`signing.js` `gateKeysSubtle`), and no other key ever falls back to it. Take the
line out a month after the switch.

**Live's secrets** are the ones Cloudflare's account deploy puts on the Worker: the Discord bot's token, Patreon's
two, Stripe's two and `ANTHROPIC_API_KEY`. The `live-secrets` workflow, run by hand, sends them with the Discord
client secret through the box's door (The Discord client secret, below). It finds the box by `LIVE_BOX_HOST` and
`LIVE_BOX_HOST_KEY`, and logs in with `LIVE_DOOR_SSH_KEY`, a key of live's own. A secret the repository does not hold
is left as the box has it. The door takes those six only on a box that serves live.

**The herald's webhook.** The relay posts every herald card through one Discord webhook, `GATE_DISCORD_WEBHOOK`, which
Cloudflare kept on the relay's Worker. Without it the relay posts nothing. `live-secrets` sends it too, and the door
writes it into the relay's secrets file, on live alone. The door does not restart the relay, since a restart drops
every player. The relay reads the file at its next start, and the next deploy restarts it, since the file changed. The
workflow's `restart_relay` box restarts it at once. The relay's other secret, `GATE_SIGNING_KEY`, is the box's own.

**Live's Discord bot** answers at `https://accounts.daggerfalljs.dev/v1/discord/interactions`. `discord-point.sh`
points the bot's application there and writes its commands, as Cloudflare's deploy does each time
(`tools/discordModCommands.mjs --setup`). `realm-stack.sh` runs it after each live deploy. Discord asks the service
before it keeps the address, so it is refused until live's names point at the box. Then run it by hand once.

**The Release Notes post.** After a deploy of main passes, the `announce` job of `deploy.yml` posts in #release-notes
as "Release Notes" (`tools/releaseNotesPost.mjs`). Its first line names the parts players now run new: Relay, Server,
Client. Relay is the relay service, and Server the account service or the game server, when their files or settings
changed (`runningCode.mjs`). Client is the deploy's own client part. Then come the patch notes of each pull request
merged since the last run whose post passed, as the launcher shows them. A deploy that moves none of the three posts
nothing. It posts through the channel's webhook, kept in the `RELEASE_NOTES_WEBHOOK` secret, and posts nothing
without it. A failed post never fails the deploy, and the next post carries its merges. `--print` shows a post and
sends nothing.

### The relay

**Processes.** The relay runs as `RELAY_PROCS` production `workerd serve` processes, one systemd unit each
(`dfo-<realm>-relay@<n>`). workerd runs one thread a process, so each process adds a core. Each runs the Worker as
wrangler bundles it, entered through `infra/relay/relayEntry.js`. Caddy sends each new socket to the process with the
fewest connections. On Cloudflare the relay runs without that entry, and nothing in `server/` knows which process it
is in.

**Who owns a room.** A room's id is the one the runtime derives from its name, the same in every process. A process
owns the rooms whose id's first 32 bits, modulo the count, give its number. The entry's `env.ROOMS` sends a stub's
fetch for another process's room to that process's door, `127.0.0.1:8500+n`, and workerd pumps a WebSocket through.
So a socket may enter by any process, and the cell directory, the layers, the hub's shards and its bus meet as they do
on Cloudflare.

**The doors.** A door answers only a request that carries `RELAY_PEER_KEY`, a secret the processes share. The public
sockets (`127.0.0.1:8400+n`) strip that header from what Caddy sends, so no request from outside opens a door. Caddy
also closes `/__*`. A stopped process drains for its unit's stop timeout, then is killed: a peer's open connection to
its door keeps workerd's drain going.

**An upload no door trusts yet.** The game server's asks and events, the account service's orders and every upload to
the account service are proven by a signature or a session, often over the whole body. So a door reads a body before
it knows the sender. Each reads it with `src/net/bodyUpTo.js`, up to the most that door takes. A body that announces
more is refused unread. One that announces nothing, as a chunked upload does, is let go as it passes the most. Tiny
chunks cost no more memory than large ones. `test/server/uploaddoors.test.js` holds each door to it.

**Storage.** Each process keeps its rooms in its own directory, `state/relay/p<n>/daggerfall-online-Room/`: one sqlite
file a room, named as `wrangler dev` names it, and its own alarm file. `layout.json` holds the count the files are laid
out for, and a process refuses to start under another. `infra/relay/relayMigrate.mjs` lays the files out for a new
count and splits the alarms, with every relay process stopped. It reads and checks every namespace before any file
moves, so a refusal leaves the layout as it was. An alarm's time is in nanoseconds, past a JavaScript number's whole
range, so it is read and written as a bigint.

**Characters' homes.** Behind a switch, the relay also runs a `Character` object a realm character and the vault
lines that commit them (`Character-Home.md`). Each is a namespace of its own, owned and reached across the processes
as the rooms are. A peer's door names the namespace it opens. The beta runs them: `realm-stack.sh` puts `CHAR_HOME=on`
and `VAULT_KEY` in the relay's env file, and the account service holds the same key. A later run keeps the file's
`CHAR_HOME`, which the staff page may have saved, unless the caller names one. The beta's page adds
`charhome=1` to its address unless a tester sets `charhome=0`. That page joins first, and goes to its home when the
homes' door refuses the join.

**The rest of the runtime.** `env.ACCOUNTS` is the account service at `RELAY_ACCOUNTS` (`127.0.0.1:8787` unless set).
`env.JUDGE` is the game server's judge of the realm acts at `RELAY_JUDGE`, and a relay with none set has no `JUDGE`.
`env.METRICS` keeps a process's newest 20,000 points in memory, which the load tools read from its door's
`/__dfo/metrics`. A unit writes its process's config before it starts (`infra/relay/relayConfig.mjs`), from the
realm's `wrangler.<realm>.toml` and the relay's env file.

### The account service

**A store and its workers.** `infra/accounts/run.mjs` runs the account service under production `workerd serve`: one
store process and `ACCOUNT_PROCS` worker processes. Each worker runs the Worker as `wrangler deploy` bundles it, on
its own 127.0.0.1 port, and Caddy balances the workers. The store owns the database, the save bucket and the sign-in
line's object (`AdmitGate`), because SQLite has one writer. A worker reaches the store over 127.0.0.1, through a hop
that asks a lost read once more and never asks a write twice. On Cloudflare none of this exists: the deploy bundles
`server-account/src/index.js` alone.

**The files are miniflare's own.** The store runs miniflare's D1 and R2 objects over the `--persist-to` layout:
`v3/d1/miniflare-D1DatabaseObject/`, `v3/r2/` and `v3/do/daggerfall-accounts-AdmitGate/`. So
`wrangler d1 migrations apply --local --persist-to` and `wrangler dev` read and write the same data. With
`ACCOUNT_MIGRATE=on`, the supervisor applies the migrations before the store starts, so no process has the database
open while its schema changes.

**The supervisor** is one Node process. It writes both workerd configs from `wrangler.toml` at each start, starts the
store first, and starts a crashed process again after a second, doubling to 30 seconds. One unit holds it all, and a
change to `wrangler.toml` needs no change to a unit. Secrets come from `ACCOUNT_ENV_FILE` and reach the worker
processes alone. `RELAY` is `ACCOUNTS_RELAY_URL`.

**Crons and metrics.** workerd runs no schedule, so the supervisor fires each cron at its minute on one worker that is
up, and skips a cron that is still running. It fires through the worker's control socket, which is never the public
port and needs a key made at each start. `run.mjs fire "<cron>"` fires one by hand. `METRICS` points stay in each
worker; `run.mjs metrics` sums them by route.

**The service's own address.** Caddy ends TLS and asks a worker over plain http, and it names the browser's scheme
in `X-Forwarded-Proto`. Each worker's public socket reads that header (`FORWARDED_PROTO_HEADER` in `layout.mjs`), and
so does the Node host below. So the addresses the service builds from the request are `https://` at the realm's
name: the Patreon return and a guild logo's address. A request with no such header is http. Patreon refuses a
return it does not hold exactly, so live's Patreon client lists `https://accounts.daggerfalljs.dev/v1/patreon/callback`.

**Plain Node on one database.** `realm-stack.sh` always runs `run.mjs`, as the sections above say. On a second box,
`vault-stack.sh` runs `infra/accounts/node/serve.mjs` unless it is told `ACCOUNT_HOST=workerd`. That is
`ACCOUNT_PROCS` Node processes of the same service code, each with the one SQLite file `$BETA/data/game.sqlite` open, and the saved objects as files under their keys in `$BETA/data/objects`. There is no
store process: the write-ahead log lets every process read while one writes, and a batch is one transaction. The
supervisor applies the migrations from their ledger, keeps the one sign-in line, fires the crons, and checkpoints the
log each second, which is the most a power cut can lose. The first run takes the data over from miniflare's files
with `takeOver.mjs` and leaves those files as they were. `serve.mjs fire` and `serve.mjs metrics` work as `run.mjs`'s
do. It uses nothing of wrangler, miniflare or workerd.

**The client's address.** The sign-in line and the address buckets key on `CF-Connecting-IP`. Nothing sets it but
the realm box's Caddy, so it must set it to the client's address on every request. Across two boxes, the second
box's Caddy keeps it, and only the realm's box can reach that Caddy. Only the load bots' boxes, `LOAD_FROM` in
`realm-stack.sh`, may name others: their requests that carry the key in `secrets/load.env` give their own address in
`X-DFO-Load-Ip`. Caddy reads the key from its environment, so it is never in the Caddyfile. A run that names no
`LOAD_FROM`, such as a deploy's, writes a Caddyfile that ignores the key.

**The characters' store** (`/v1/store/*`, `infra/accounts/node/storeDoor.mjs`) is the game server's alone, on Caddy's
internal site. The public site answers 404 for it.

**The service's files.** On one box the account service keeps its data under `/srv/dfo/<realm>/state` and its keys
in `secrets/account.env`, beside the relay's and the game server's. On a second box under Node, its data is in
`/srv/dfo/<realm>/data`. The keys are still made on the realm's box, where the relay and the game server keep their
public halves, and `vault-stack.sh` never makes them. There the app is a `git archive` copy with `npm ci` run in
`server/`; the root's install holds nothing it needs.

**The grant key.** The game server signs the loot it grants with `GS_GRANT_KEY`, and the account service checks the
signature with `GS_GRANT_PUBLIC_KEY`. It signs its reads of the chapter sheet and of a dungeon's day roll with it too. `realm-stack.sh` makes the pair in `gs.env` when it has no private half, and stops
with nothing written if the mint fails. It runs the game server with the realm's name as `GS_GRANT_AUDIENCE`, and
`realmConfigs.mjs` gives the realm's account service the same audience, so a batch signed for one realm opens in no
other. On one box the stack copies the public half into `account.env` itself. Across two boxes it goes to the second
box through one ssh pipe, so it is never in a file between the boxes or shown on a screen:

```sh
ssh BOX "grep '^GS_GRANT_PUBLIC_KEY=' /srv/dfo/beta/secrets/gs.env" | ssh SECOND bash /srv/dfo/app/infra/realm/grant-key.sh
```

`grant-key.sh` writes the half into `account.env` and restarts the account service. A keys file it cannot read stops
it with nothing changed. Until it runs, the service refuses each batch, the game server holds the batches and tries
again, and saves are judged as if no grant was sent.

**The pass key.** The relay vouches for each player's relay id to the game server with `GS_PASS_KEY`, 32 bytes as
hex (`Server-Combat.md`, The seat's relay id). `realm-stack.sh` makes it in `relay.env` when there is none and writes
the game server's copy into `gs.env` from it on every run, so the two never differ. Neither file leaves the realm's
box. A game server whose key is not 32 bytes as hex stops at its start. A relay with such a key logs it once and
seals no pass, so the game server names no seat.

**The judge key.** The relay's homes ask the game server's judge of the realm acts with `GS_JUDGE_KEY`, 32 bytes as
hex (`Server-Character.md`, The judge). `realm-stack.sh` makes it in `relay.env` when there is none and writes the
game server's copy into `gs.env` from it on every run, as it does the pass key. The judge listens on `127.0.0.1` at
`GS_JUDGE_PORT`, 8791 unless the caller says otherwise. The script writes the same address into `relay.conf` as
`RELAY_JUDGE`, and each relay process binds `JUDGE` to it. A game server whose key is shorter than 32 characters stops
at its start. A relay process whose homes are on with no judge to ask does not start: its config step
(`relayConfig.mjs` `startRefusal`) writes nothing and exits 1 unless `GS_JUDGE_KEY` is set with `RELAY_JUDGE`,
`--judge` or `GS_JUDGE_URL`, and the journal says which is missing. The homes' switch itself needs no judge.

**The account service's judge.** Where the account service runs on the box, `realm-stack.sh` writes its copy of
`GS_JUDGE_KEY` into `account.env` from the relay's on every run, and names the judge's address in
`ACCOUNT_JUDGE_URL`. `infra/accounts/run.mjs` binds `JUDGE` to that address, as it binds the settings door, and so
does the plain-Node host (`infra/accounts/node/host.mjs`) when the setting names one. At each
harvest the service asks the judge what ground the node's pixel or dungeon stands on (`server-account/src/pixelGround.js`).
An account service across the line (`VAULT_AT`) has no judge bound: there every harvest is worked at its ground's least
worth, and every dungeon vein counts as unconfirmed.

**The deploy's check.** Before it stops any unit, `realm-stack.sh` checks the relay it will start
(`infra/realm/relayPreflight.mjs`): with the homes on and no judge key or no judge to ask, it stops there and names what
is missing, never a value.

**The homes' events.** The relay's homes check the game server's events (`Server-Character.md`) with the grant key's
public half. On every run, `realm-stack.sh` writes `GS_GRANT_PUBLIC_KEY` from `gs.env` and the realm's name as
`GS_GRANT_AUDIENCE` into `relay.env`, so the relay never holds an older half. It runs the game server with
`GS_HOME_URL=http://127.0.0.1:8400`, the first relay process, and `GS_FEED_DIR=/srv/dfo/<realm>/state/gs-feed`, where
both feeds keep their queues. A relay without the key answers `gs-closed`, and the game server keeps the events and
tries again. The game server reads its seats' records from the homes at the same address, and its start line says
`records from the homes first`. The homes' measure is read from the relays' journal, in the app's folder:

```sh
journalctl -u 'dfo-beta-relay@*' --since '-1h' -o cat | node tools/ownDigest.mjs
```

**The homes' modes.** `realm-stack.sh` writes `OWN_MODE` into `relay.env` on every run, `page` unless the caller
says otherwise. A run with `OWN_MODE=measure` starts the homes' measure, and its restart drops the players online. A
developer's `/relay ownMode` at the hub stands over it with no restart. The same run, or `vault-stack.sh` across the
line, hands that `OWN_MODE` to the account service's config (`realmConfigs.mjs`), which reads the skills' mode from it
as the homes do. A
`/relay` word does not reach the service, so the skills' mode is switched by the deploy alone.

**The arena's bouts between players.** `ARENA_PVP` on the relay (`arenaPvp`): `queue` shuts the hall's matchmaking,
`closed` that and private sessions; unset, every bout runs. The ladder and the exhibitions are not touched.

**The world events' kills.** One `EVENT_KILLS` in the deploy reaches the relay and the account service:
`realm-stack.sh` writes it into `relay.env` and the service's config, or `vault-stack.sh` writes the service's across
the line. Each keeps it for the runs that name none, and
`page` stands until one is named. At `server` the relay signs each striker of a fallen Brass Colossus a proof, and
the service pays the Resonant Maul only on it, so the two are always set together.

**A realm's sign-in.** `realm-stack.sh` hands `DISCORD_LOGIN` to `realmConfigs.mjs` the same way, as does
`vault-stack.sh` across the line: the realm's own unless the caller names one (`signInOf`, `SIGN_IN_MODES`). Live is
`on`: Discord beside the password and the
guest, for any Discord account. The beta is `only`: Discord is the one way in, and the account service refuses a
guest, a password and a recovery code (`server-account/src/discordLogin.js`). The beta runs `on` for the hours of a
load test, whose bots are guests, on the owner's word. No file keeps it: the next run that does not name it writes the
realm's own again, and the run says which it wrote.

**The Discord client secret.** The realms' Discord application keeps a secret, and the account service reads it as
`DISCORD_CLIENT_SECRET` from `secrets/account.env`. Without it, or with a wrong one, Discord refuses every sign-in.
The repository's secret of the same name is the one copy. The `beta-discord-secret` workflow, run by hand, sends it
to the box over SSH as `dfodoor`, the account `secret-door.sh` makes. That account's key runs one root command, which
writes the secret into the file and restarts the account service. The workflow finds the box by the repository's
variables `BETA_BOX_HOST` and `BETA_BOX_HOST_KEY`, and logs in with the secret `BETA_DOOR_SSH_KEY`. Run it after the
application's ID reaches the box, since a secret beside another application's ID refuses every sign-in too. The
command reads `NAME=value` lines, and a bare line is this secret. One line it cannot take changes nothing.

**The name lists.** Each role and title list (every `*_HANDLES`, `DISCORD_MODERATORS` and `OWNER_KEYS`) is a var
that `server-account/wrangler.toml` keeps blank, since the repository is public. The names live in the repository's
secret `HANDLE_LISTS`, one `NAME=value` line each. A line that starts with `#` is a note. The account service reads
`secrets/account.env` over its config, so a list there wins. `live-secrets` sends every list to live.
`beta-discord-secret` sends them too, and the beta's door keeps only `BETA_TITLE_LISTS` (`realmConfigs.mjs`) and
skips the rest. A list holds letters, digits and `._,:+/=-`, since the file cannot hold a space, quote, `#` or `$`.
An empty line clears a list. GitHub never shows a secret again, so keep a copy of the lines. To change a list,
replace the whole secret and run the workflow.

**The staff page's settings door.** While the account service runs on the box, `realm-stack.sh` also runs
`dfo-<realm>-settings` (`infra/realm/settingsDoor.mjs`) as dfo on `127.0.0.1:8792`. The account service reaches it
through its `SETTINGS_DOOR` binding (`ACCOUNT_SETTINGS_DOOR_URL`), with `SETTINGS_DOOR_KEY` from `account.env`,
which the run mints once. The door writes a setting read at start into each env file that holds it, answers, then
restarts the units that read it. It stages every file it changes, synced, before it renames any, so a failed write
changes none. A run of the stack stops it while it edits the same files, and starts it again however it ends. A
sudo rule in `/etc/sudoers.d/dfo-<realm>-settings` lets dfo restart `dfo-<realm>-gs`, `dfo-<realm>-relay.target` and
`dfo-<realm>-accounts`, and nothing else. A restart from the door does not wait for a siege or a breach.

**A saved setting and a deploy.** A line the door wrote stands over
the deploy's config and the units' own `Environment=` lines. A run that names `GS_VITALS`, `OWN_MODE` or
`EVENT_KILLS` writes it into the same file, so the deploy's word is the one that runs. An account service setting
the page saved also stands over `wrangler.toml`, so a later change there reaches the realm only once the page hands
the setting back to the deploy's word. Across the line the door and its rule are removed.

**What the door reads for the page.** Its look reads every value as the server that reads it runs it. The env
file stands over the box's own lines: the unit's `Environment=` lines for the game server and the account service's
supervisor, `relay.conf` for the relay. The relay's stand over the Worker config the stack writes in the checkout
(`server/wrangler.<realm>.toml`). The account service reads its own config's values itself. For a secret the door
answers only whether it is set.
A name the files or units set that no list on the page describes is answered by name alone, never its value.

**The homes' door.** `realmConfigs.mjs` writes `HOME_DOOR` into the account service's config on every run: `refuse`
unless the caller says `measure`. Only `vault-stack.sh` hands it the caller's word; any other word stops that run, and
the run restarts the account service. On one box the deploy always writes `refuse`, and the staff page's Settings tab
may save `measure` over it. The service logs each tab's join and save that goes around a home, refused, or let
through under `measure` (`Character-Home.md`, The homes' door). The relays log each device copy. The digest reads the
service's journal on its box, in the app's folder:

```sh
journalctl -u dfo-beta-accounts --since '-1h' -o cat | node tools/ownDigest.mjs
```

**Why a slow disk is enough for the vault.** The beta's box's disk takes about 3 ms to sync a write, against 0.06 ms
on live's box. A store that synced every request would stop near a few hundred writes a second. But a character lives in its
home on the relay, and the home writes to the vault rarely. A change to gold, items or the level goes within 2 s, in
groups of up to 64 characters, and any other change within 3 minutes. The play beat writes once in 5 minutes, and
the heartbeat's mail and board parts only read. At 2,000 players that is tens of writes a second.

**What it holds.** `infra/accounts/bench.mjs` measures each layout. On live's box the store is one thread and
holds about 900 heartbeats a second (about 5,000 statements). A sign-in hashes a password, 11 to 21 ms of a worker's
CPU, so sign-ins grow with the workers: about 490 a second with eight. On the light routes, production workerd
uses about half the CPU `wrangler dev` does. The beta's box is not measured yet; its cores are about three times
slower.

### The game server

The game server is one Node process (`game-server/src/gameServer.js`) with `GS_WORKERS` room workers
(`pool.js`, `roomWorker.js`), half the machine's threads when it is unset. The main thread holds every socket and
reads only the hello. It checks the token, then passes the seat and each frame after it, as it came, to the worker
its room's key hashes to, so every seat of a room meets on one thread. Each worker has its own rooms, game files,
seat reads and 20 Hz tick. It builds a level only in the gap after a tick, since a dungeon or a building takes tens
of ms to build. A worker that dies closes its seats with 1012, which the client retries, and starts again.

**A worker's warm-up.** A thread's first room past the Bay would read the game's map again and work out the
continent's towns and lairs, some half a second, inside its ticks. So each worker does that as it starts, before any
seat (`levels.js` `warm`, started by `roomWorker.js`): the game's files, the world-data door with the town packs,
the continent (`serverTamriel.js`), the made towns' place host (`madeBuildings.js` `warmMadeTowns`), the lairs'
(`pastTheBayLairs.js` `warmLairs`) and the made dungeons' readers. It says how long it took. A fault is said and
the rooms build as before. A warmed worker holds some 260 MB more from its start, which any worker held anyway
once a seat took it past the Bay.

The main thread keeps each character's carries between its seats, so a join waits for the worker of its last seat to hand
them back (`Server-Character.md`, The carries between seats). It hands a seat its home's ask to read its record
again (`Server-Character.md`, The read).
`GS_WORKERS=0` holds every room on the main thread.

**A socket's fault ends that socket alone** (`game-server/src/socketFault.js`). A frame past 16 KB, or bytes that
are no WebSocket frame, is a fault of its socket, before its hello as after it. The main thread ends that socket at
once, so its seat leaves, and every other seat plays on. The log says the faults once in 10 s, in one short line:
how many, who the last was, and the fault's code.

**A seat's own work that throws ends with that seat** (`game-server/src/threadFaults.js`). A hello, a join, a
welcome or a leave that throws closes its socket with 1011, which the page retries, and its room lets the seat go.
A room worker goes on past one seat's entry that throws, and a tick past a step that throws. A promise nobody
waited on is logged, not fatal. Each kind of fault is said once in 10 s with its count. A room whose step throws
`ROOM_THROWS_MAX` ticks running, a second's worth, is let go (`rooms.js`): each seat's last uses and its leave go
to its home, its socket is closed with 1012, which the page retries, and the room is dropped as an empty one is,
keeping its dead and its loot. The next join builds it anew. It is said in one line.

**A worker's lines.** A room worker hands the main thread at most `LOG_LINES_PER_S`, 50 lines a second, so a flood of
flags never stalls the sockets; past that a line is only counted, in the worker's report (`lines dropped`). A line
that says a room, a frame, the tick or a seat's entry threw goes past that budget (`game-server/src/logBudget.js`).
Each is said once a while where it is made, so a flood of flags never hides a fault.

**Its health** (`game-server/src/health.js`). The game server answers `/health` to its own machine alone:
`{ ok, up, of }`, its room workers up of how many, 200 once all are and 503 until then. A worker is up once its
loop has started and said so. An ask that Caddy hands on from the world names its sender, and is answered 404, as
any other path. After a restart `realm-stack.sh` waits up to two minutes for a 200 and prints the answer. A stack
whose workers are not all up by then fails loudly, with exit 1.

**A stop loses no seat's last word** (`gameServer.js` `close`, `pool.js` `close`). On SIGTERM the main thread closes
every socket, then asks each room worker to drain: it reads the leaves those closes posted and hands back the uses,
grants, keeps and lines they owe before it is ended. A worker that does not answer within `DRAIN_WAIT_MS`, 3 s, is
ended as it stands. Then the feeds send what they hold. The beta's unit gives the stop 30 s (`TimeoutStopSec`).

**The judge of the realm acts** runs on threads of its own beside the room workers, when `GS_JUDGE_KEY` is set:
`GS_JUDGE_WORKERS` of them, 2 unless set (`Server-Character.md`, The judge).

**`GS_FOES=1` runs each dungeon's foes on the server** (`Server-Combat.md`). A worker stands a dungeon's layout
foes when its first seat is welcomed, steps them in the room's tick and judges each melee blow a seat claims. It
rolls each foe's melee blow at the seat it hunts, too. The castle's 103 foes cost about 0.25 ms a tick on the dev
machine. Without the flag the clients run the foes. The
realms run them: `realm-stack.sh` sets `GS_FOES=1` and `GS_ENFORCE=1` unless its caller says otherwise. The beta's
relay config has the `BOSS_BODY` line with enforce on, so a boss's blow the count lands is a fall. Live keeps
Cloudflare's line.
`GS_VITALS` is how those dungeons count a player's health: `enforce`, the script's default, cuts what it cannot
account for and calls a death at 0, and `measure` only logs (`Server-Combat.md`, A seat's vitals).

`GS_FOE_SPELLS` says who lands a foe's spell on a player in those dungeons: `page` or `server`
(`Server-Combat.md`, Spells). The script writes it into the game server's file only when its caller names it, so
a later run keeps it. With none there, `page`. A player's own wards and buffs are the server's under both.

`GS_HELD_SWINGS` says who decides when a held foe swings, in a cell and a building: `page`, `log` or `server`
(`Server-Combat.md`, The clock of a held foe's blows). The script writes it the same way: only when named.

`GS_PLACES` says what a long placement of a body with no cause the server knows meets: `log`, the default, or
`on` (`Server-Combat.md`, A placement's cause). The script writes it the same way as `GS_DECLARED`: as `dfo`,
only when named. With none there, `log`. The folder of saved place files a room falls back on is
`GS_PLACE_FILES`, never this word.

`GS_CELL_PACE` says what holds the body of a cell: `journey`, the default, a journey's top pace whether one runs
or not; `log`, the same, and the log says what `own` would hold; or `own`, the character's own pace, a journey's
pace only along the line its page named, at the pace the server decides (`Server-Combat.md`, A journey's pace). The
script writes it
the same way: as `dfo`, only when named. With none there, `journey`.

**The stricter laws.** A deploy may name six more words, and the script checks each against its own values before
it writes a key. The relay reads four: `ARENA_PVP` (`open`, `queue` or `closed`), `BOSS_BLOWS` (`page`, `log` or
`server`), `STOCK_LAW` (`none`, `all`, or its words with commas between) and `HANDOVER` (`off`, `log` or `on`). The
game server reads two: `GS_EVENT_ASKS` (`page`, `log` or `server`) and `GS_VIT_BANK` (`on` or `off`). A named word is
written as `dfo` into the file of the side that reads it and stays there; a run that names none keeps each file.

The account service reads `HANDOVER` too, and `LOST_SPOILS` (`page` or `home`). `vault-stack.sh` writes a named one
into the service's own file, whose names stand over its config's. On one box, `realm-stack.sh` writes it there. The deploy hands both scripts the same names, so
one word sets the relay's homes and the service together.

**The staff's measure.** `STAFF_METRICS` (`off` or `on`) is one word for three sides. `realm-stack.sh` writes a named
one into the relay's file and the game server's, and into the account service's when the service runs on the box.
Across the line, `vault-stack.sh` writes the service's. On, the homes and the game server count and tell the service
once a minute, and the service keeps it and serves it to its admins (`Staff-Metrics-Service.md`). Never named, no
file holds a line and each side is off. Across the line, name it to both scripts in one deploy: tellers with no
keeper are answered `not-found`. The game server posts to the address its grants go
to, so no other address is set. The name `METRICS` is not used: on the relay and the service it is the request
counter's binding.

`GS_RISE` says what a dead player's rise in place meets when the game server knows no reason for it: `log` or
`refuse` (`Server-Combat.md`, A rise with no reason). The script writes it the same way. With none there, `log`.
`GS_DECLARED` says what a number a page tells on a held foe meets: `log` or `refuse` (`Server-Combat.md`, What a
told number meets). The script writes it as `dfo` after its config step, only when named.
With none there, `log`.
`GS_GRANTS` says whether a marked foe a page asks the server to stand must show the relay's spawn grant: `off`,
`log` or `on` (`Server-Combat.md`, A spawn's grant). The script writes it the same way: only when named. It
writes `GS_SPAWN_KEY`, the public half of the relay's receipt key, into the game server's file on every run
(`tools/gatePublicKey.mjs`). With no key there the game server asks for no grant.

`GS_MEMORY` says whether a restart of the game server forgets nothing: `off` or `on`. The script writes it as
`dfo` after its config step, only when named. With none there, `off`. Under `on` the game server keeps its rooms'
memory in `GS_FEED_DIR/rooms` (`Server-Combat.md`, The keep, and Carried over a restart) and the places' stock in
`GS_FEED_DIR/stock` (`Server-Character.md`, A place's stock). Each start logs one line for each: `room memory`,
`carry memory` and `stock keep`, with how many it kept and how many lines did not read. Back out with `off`, which
reads and writes none of it.

**The page's build.** `PAGE_GATE` says whether the game server seats a page of the build it runs alone: `off` or
`on`. Under `on` the script writes `GS_BUILD` into the game server's file as `dfo` on every run: the commit of the
page the realm serves once the deploy is done (`realm_page_after`). A deploy that keeps the page keeps its build, so
its players are still seated. With none there, `off`. A page names its build in its hello (`bt`, from
`src/buildTag.js`). The game server closes a page of another build with 4005 before it reads the token, and logs
each refused build once (`game-server/src/pageGate.js`). Back out with `off`.

The refused page asks the site for its build, past the cache. Once the site serves a new build, the page reloads,
whatever the auto-update switch says (`src/ui/updateScreen.js` `pageOutdated`). `/health` names the game server's
build, and the deploy checks that it and the page's `build-tag` are both the commit. The tag is the page's own word:
it keeps out an old page, not a changed one. The server's own rules answer a changed page.

Under `GS_FOES=1`, as the server reads it, `realmConfigs.mjs` also writes the relay's `GAME_SERVER_FOES`, the
realm's game server's public address (`gameServerUrlOf`). The relay then hands no client the layout foes of a dungeon
the server builds, and names the server in each welcome so every page joins it (`Server-Combat.md`). Cloudflare's
config sets no `GAME_SERVER_FOES`.

Every 10 s each worker logs its rooms, seats, tick p50 and p99, how late its ticks began, how busy it was and its
heap. The main thread logs its seats, its loop's delay and how busy it is. A worker logs at most 50 other lines a
second, such as flags, and counts the lines past that in its report. The main thread writes every line, so a flood
from one worker would stall the sockets of all of them.

Beside its report, each worker says a `worker N feel:` line about its seats (`game-server/src/seatFeel.js`). A server
with no workers says `rooms feel:`. Each value is p50 and p99 over the 10 s:

- `answer`: a `hit`, `shot` or `cast` arriving, until the seat's next `foes` frame; or a `claim`, until its next
  `loot` frame. The count follows in brackets.
- `verdict`: how long the worker judges one such frame.
- `queue`: how long a seat's oldest movement batch waited when the seat stepped.
- `held` and `hold`: the wind-ups held for a seat's lag, and each hold.
- `fixes` and `harms`: the frames of each sent. `out`: the bytes a second sent to each seat, and the most.

A value is the top of its bucket (`FEEL_EDGES`), and never more than the largest sample. A worker with no seat
says no line. The page's side is `?perf=combat` (`Server-Combat.md`, Measuring the feel).

**The staff's measure.** `STAFF_METRICS` is `off` unless it is `on` (`src/net/metricsLaw.js`). Under `on` the game
server counts what it does in memory and posts a signed batch a minute to the account service, for the staff's page.
It signs with `GS_GRANT_KEY` for the grant feed's audience (`src/net/gsMetricsLaw.js`); with no key it counts and
sends nothing, and says so. The batch goes to `GS_METRICS_URL`, or with none to `/v1/gs/metrics` on
`GS_ACCOUNT_URL`. The start line says `staff measure on` or `off`. Off, no room's step reads a clock, nothing is
tallied and nothing is sent.

Each thread keeps a tally (`game-server/src/measure.js`). A place that refuses, cuts or calls something adds to a
counter and tells one event: its kind, a short why, the character, the account, the room and a few numbers. Events
alike in kind, why, character and room join into one with a count. One account tells at most 12 between two takes,
so one seat's flood fills no minute. The rooms' table reads the clock before and after each room's step
(`roomMeter.js`). A worker hands its tally and its rooms' times to the main thread with its 10 s report, in the same
message. A server with no workers hands them on the same way.

At each minute's turn the main thread reads its own load and builds the batches (`measureKeep.js`): the counters, up
to 32 rooms, and the events, 64 a batch. Half the rooms are those whose steps took the most time, the rest those
with the most seats. A room's row is its key, its pixel on the world's map (`roomPixel.js`), its seats, its living
foes, the time its steps took in the minute, the longest step and the ticks. A room with a step past 50 ms is told
as a `slow` event, with the ticks past it as its count.

The batches go one after another, off the tick (`metricsFeed.js`). One the service refuses with a 4xx is dropped and
counted. One the service is not reached for is tried once more after 5 s, then dropped. At most 24 wait; past that
the oldest goes. A stop sends the open minute and waits 2 s.

The counters, a number a key a minute:

- Gauges: `seats`, `rooms`, `main.busy` (the main thread's busy share, in hundredths), `main.loop99` (ms),
  `tick.p50`, `tick.p99` and `tick.late99` (ms, the worst worker's report of the minute), `mem.rss` (MB).
- `loot.takes`, `loot.pieces`, `loot.gold`: what the rooms' loot granted.
- `vitals.cut`, `vitals.magicka-cut`, `vitals.fatigue-cut`, `vitals.rise-refused`, `vitals.death` (a death the
  server's count called), and `deaths`, every death.
- `move.<why>`: a flag of the movement judge by its own name (`act`, `unfixed`, `wall`, `ahead`, `up`, `free`,
  `jump`, `placed`, `turn`, `outside`), a cell's body held to its pace (`speed`), and a fix sent (`put-back`).
- `cheat.loot-<why>` (a claim refused, by loot.js `LOOT_REFUSALS`), `cheat.blow-number`, `cheat.use-potion`,
  `cheat.use-service`, `cheat.use-item`, `cheat.page-build`, `cheat.pass`, `cheat.boss-blow`, `cheat.stated-kill`,
  `cheat.called-kill` (a kill past its allowance), `cheat.pockets`.
- `acts.ok`, `acts.refused`, `acts.failed`: the judge's verdicts.
- `events.slow`, `events.error`, `events.dropped`.

The events are of kind `vitals`, `move`, `cheat`, `death`, `slow` and `error`. A loot claim refused for `rate`,
`stale`, `skew`, `unread` or `heavy` is counted and tells no event, since an honest page meets those. An `error` is a fault a
thread caught at its top, by the fault's kind, with its message cut to 200 characters.

On live's box a seat costs a worker about 0.1 ms a tick. One worker holds about 250 seats with room to spare
and falls behind past 400. With 2,000 bots, 16 workers tick within 27 ms at p99 and 32 within 14 ms. The main
thread takes about 11 µs a frame, so it holds about 4,500 seats. The beta's box's cores are about three times
slower: there a worker holds about 100 seats.

**A worker that falls behind judges nobody for it** (`shadow.js`). A step it runs late gives each seat the time it
was away, so the frames held meanwhile are all replayed. A seat's queue past `QUEUE_MAX` batches joins its two
oldest into one, so no frame is lost. Only a flood past `QUEUE_FRAMES_MAX` frames loses its oldest batch. Without
this, an overloaded worker would flag honest players ahead of it and, when enforcing, put them back.

**Nor does a network that holds a player's batches.** A seat that sends nothing banks the time it waits, up to
`TIME_WAIT_MAX_S` (2 s), beside the usual `TIME_BANK_MAX_S` (0.5 s). So the burst after a hiccup is replayed whole.
A seat that keeps sending banks no more than 0.5 s, so a client cannot save time up and spend it fast. A hold past
2 s is cut, and the player is flagged `ahead`.

**Nor does a crouch the server did not step.** Crouch is a key that toggles, and the server steps only the frames it
replays. A press in a free or anchored batch, in a held seat's frames or in a frame past the time bank toggles the
page's stance alone. A crouched body runs slower, so the player would be ahead whenever it stood. So each `in` batch
says whether its body ended crouched (`c`). Where the server's body stands otherwise and no change of stance is under
way, it owes a crouch press, which goes with the next frame it steps (`shadow.js` `_stance`). A press of the page's
own on that frame cancels it. The press is the motor's own, so a stand still needs the headroom. A page that does
not say owes nothing.

### Load tests

`tools/loadHarness.mjs` runs a local bot fleet against the relay. `--relay-procs N` runs the relay as N workerd
processes (`infra/relay/relayRun.mjs`), each new socket sent to the next process. `tools/gsBench.mjs` seats bots on
the game server at each worker count asked, each bot walking a dungeon with the client's own motor, and reads the
server's log lines.

`tools/loadFleet.mjs` ramps a bot fleet in steps, by default 100, 500, 1,000 and 2,000 bots. Each bot is the load
harness's (`tools/loadHarness.mjs`): the client's own sessions, token minter, clocks and account calls. Half stand in
towns and a fifth in the open country, a quarter of that past the Bay. The rest stand in dungeons and buildings and
join the game server too, as the page does with `?gs=`. There the client's own PlayerMotor walks the level the server
builds from ARENA2, and the client's own shadow host sends its `in` batches. One town in each thousand bots holds a
crowd of 300, past one layer. The bots run on worker threads, each game-server room whole on one thread.

Each step sets up its new bots, joins them at `--rate` a second (4, under the sign-in line's 5), waits for their
welcomes and plays `--hold` seconds. A step's row gives the joins welcomed and their times on the relay and on the game
server, pose ages, game-server flags and fixes, account failures (429, 5xx, no answer) apart from refusals, closes by
code, and each thread's CPU and event-loop delay. A thread past 85% of a core, or a loop delay p99 past 100 ms, marks
the step's bots as saturated. A stack on the same box also gives the servers' own cores. `--json` keeps every figure.
An honest bot hears no `flag`. Close 4001 is the hub sending a bot to its shard, once a bot.

`--fight 1` makes each game-server bot fight as an honest player (`tools/lib/fightBot.mjs`). It walks to a foe it
sees, swings only in reach and at a Longsword's pace, stops jumping while it fights, and takes from the bodies it
felled. It fights a foe hunting it, or one hunting nobody whose number falls to it, so no two bots strike one foe.
`--feel 1` measures what each bot feels with the page's own `src/net/combatFeel.js`, and its round trip with
WebSocket pings. Each step says the merged measures and `--json` keeps them (`Server-Combat.md`, Measuring the
feel). A stack on this box adds its server's feel lines, and each seat's blows landed and refused as it leaves.
`--dungeons` puts the dungeon share in the rooms it names.

`--cells 1` gives each bot of a town or the open country a seat in its cell on the game server too, as a page has
one where the server reaches the open world (`tools/lib/fieldBot.mjs`). Its body is the client's PlayerMotor on
flat ground, sent by the client's shadow host in the cell's frame. `--runners` of the open country's fighters walk
back and forth over their cell's nearest edge, so each crossing is a leave and a join on both servers.

`--led 1` makes a fighter lead foes for the server to hold (`tools/lib/ledBot.mjs`). It asks for a foe, says where
it stands, swings and is swung at by the server's rolls, claims the body's list and lets the body go. Outdoors and
in a building every fighter leads; in a dungeon one in three does, as its loose stands. After a crossing it asks
for its foe by the same number and checks the next room stood it at the health it had. A step's line says the
bodies in cells, the crossings, the asks stood and refused, the swings and their verdicts' wait, the kills, the
claims granted, the foes carried, and the fighters' deaths.

A bot the server counts keeps its health as a page does (`tools/lib/botLife.mjs`): each blow the server rolled
comes off it, at nothing it lies four seconds, and it rises where it fell at the starting dungeon's share. A
fleet that fights bears its bots as a class with a long blade, since the fixtures' class knows no weapon and
lands one swing in thirty. `--reborn 1` gives each kept guest a new character of the run's birth and keeps it.

`tools/hostSampler.mjs` writes a host's own figures while a fleet runs, one JSON line a sample: each unit's CPU and
memory by its control group, the game server's threads, the load, the memory left, the network's bytes and the
sockets on a port. A step's row says when it played (`played`), so those lines are cut to it. `tools/loadReport.mjs` reads the
fleet's file, both hosts' lines and the game server's journal into one account a step; `--fleet2` adds a second
part's file.

With no addresses the fleet stands a stack on this box: both Workers under `wrangler dev`, as the harness does, and the
game server beside them on loopback only, trusting the stack's identity key. `--port` and `--inspect-port` keep a
shared box's ports apart. Against a stack already running, the fleet keeps its guests in
`~/.dfo-load/guests-<host>.jsonl`, and the next run signs them in again. `--make-only 1` makes them and stops. With
`DFO_LOAD_KEY` set, each bot names its own address in `X-DFO-Load-Ip` beside the key, which the beta believes from
each address that the stack's last run named in `LOAD_FROM`, with commas between.

A bot runs the client's own motor, sessions and sockets, and a hundred of them cost about four cores. A machine like
the beta's box drives a few hundred, so a larger fleet runs in parts: `--part 0/5` plays a fifth of the plan's bots and
`--part 1,2,3,4/5` the rest, each machine building the whole plan. The lots are dealt by a shuffle of a bot's
number, so each part keeps the plan's mix. `--sync` is the second of the clock the first step joins at, and
`--sync-gap` the seconds between a step's end and the next step's joins: every part then joins, plays and reports
together. A part that was not ready joins late and says so. The box's part needs the box's own address in
`LOAD_FROM`, the load key and the guests' file.

The beta runs all three services on its box. From a copy of the repository on the bots' machine, with `npm ci` run in it and in `server/`:

```sh
export ARENA2_PATH=/root/bench/dfdata/arena2
set -a; . /root/bench/load.env; set +a
B='--accounts https://beta-accounts.daggerfalljs.dev --relay wss://beta-relay.daggerfalljs.dev --gs wss://beta-gs.daggerfalljs.dev'
node tools/loadFleet.mjs $B --steps 2000 --make-only 1
node tools/loadFleet.mjs $B --steps 100,500,1000,2000 --hold 300 --json fleet.json
```

### Cheat tests

`tools/gsCheatBots.mjs` seats bots with a modified client on the game server, one cheat a bot, and an honest bot
beside them. Each cheat names the answer the server owes it: a refusal, a log line, a flag and a fix, or a closed
socket. A cheat the server only logs passes on its line. The honest bot passes when nothing it sent is refused,
flagged, cut or logged past its record. The tool prints a table and exits non-zero on a fail.

The cheats are god mode, a blow too far or too fast, a take too far or just after a jump, a cast not in the book, a
carried spell, an item's cast with no item, guard claims, a companion's blow with no companion, arrows past the
count, a bow not held, speed, a wall, a hit's kind, stats, maximum health, potions, a reflection, magicka, a rest's
ask and forged loot claims. Under `GS_VITALS=enforce` the health cheats are cut, and a count at 0 is a death.

A bot placed for its scenario's setup stands in for a page that walked there. Where the harness holds the server in
its own process (`runLocal`), its hand tells the server each such placement as one it ordered
(`game-server/src/placeCause.js` `grant`), so the run holds under `GS_PLACES=on`. A cheat's own move is never a
placement. On the beta there is no hand.

A deaf bot seats its character again elsewhere and never answers the close, then swings from its first socket: that
seat must have left at once and read none of the blows (`deaf-seat`). Another picks a locked chest, naming more snaps
than its lockpicks, then seats its character again in the room and picks the chest again. The snaps past its
lockpicks and the second pick must earn nothing, each declined and logged (`repick-reseat`). It needs a dungeon with a
locked chest or crate; the cemetery has none, so there the row is skipped and passes. A third swings past its swing
credit, seats its character again in the room, then swings at an honest pace. The new seat must be welcomed once its
carries come back, and only the first seat may decline a swing (`reseat-swings`).

A bot swings past its swing credit (`credit-floor`, and the first seat of `reseat-swings`) with a blow and four loosed
shafts. Each goes on the server's answer to the one before: its round trip comes back, then the next foes frame. So
the room has stepped, and counts each as its own swing. The foes frames' clock (`tm`) bounds the five on the server's
own time. A round so slow that its credits came back is tried again once the credit is whole, and the row says each
round's bound.

One more bot tries three hellos. The first names the honest bot's id, and the server never names it by that id. The
second shows a forged pass, and the server names it nobody, refuses its `id` frame and logs it. The third says the
same token again, and the server closes it with 4001. Then the bot sends a malformed `vit`, `gift`, `ally` and `cast`
with `it`, and each closes with 4002.

With no target the bots join a game server in their own process, set as the beta sets it
(`test/server/gameserver_cheatbots.test.js`). That server has a pass key of its own, and the tool seals each bot's
pass with it, as the relay does.

On the beta each bot is a real account, and with no pass it plays named nobody. The load key signs it up, registers
its handle and makes its realm character with the kit's first save. A kept character boots through its home on
`--relay`, since the homes' door refuses a tab's join of it. Before that, each bot tries the door once as a tab: a
kept character's join, or a new character's second save. The judge's `home-door` row passes when the door refused
every try. A kept bot also reads its own record at the relay's door with a forged seal and a seat's nonce, and the
`home-read` row passes when each read got its record and named no seat.

Each join takes a fresh token, since the game server spends each one once. `~/.dfo-load/gsbots-<host>.jsonl` keeps
them for the next run. The run's file is judged on the beta's box against the game server's journal for the run's window, which the run prints:

```sh
set -a; . /root/bench/load.env; set +a
node tools/gsCheatBots.mjs --target beta --out run.json
journalctl -u dfo-beta-gs --since @<start> --until @<end> -o cat | node tools/gsCheatBots.mjs --judge run.json
```

Each bot also tries the fields the server keeps (`Server-Character.md`). A new character first sends four saves the
first save's law must refuse (`realm-birth`): one with a mastery, one with every attribute at 100, one whose class
gives 40 hit points a level, and one at career index 18. It then asks customs to bring in an offline character, which must answer
`customs-closed`. A kept character opens a socket of its own to its home before its session. A checkpoint with another
race and three masteries must come back with the home's values. A `boot` act must be refused as a shape, and a mastery
the character has not earned must be refused by the judge's rule. The judge's `home-makeup` row passes when every try
got the server's answer.

The level tries have a row of their own, `home-level`. The same checkpoint carries five more levels, every attribute at
100 and ten times the health, which must come back with the home's values. A level-up asked when no level is owed must
be refused by the judge's rule. The checkpoint also counts one Oghma Infinium read, so an Oghma reading after it must be
refused as a second read.

The book's tries go on the same socket. The checkpoint adds a spell, and the home's book must come back. A spell no
shop sells, a made number past its spinner and an edit of an entry the book lacks must each be refused by the rule.

`tools/gsDigest.mjs` reads the same journal into a page for each character. It gives refusals by kind and reason, claims
past the record, health past the count, cuts, deaths and would-be deaths, flags and fixes, and the leave line's other
counts. Bots (`LoadBot`, `GsBot`) stand apart from testers, and `--json` keeps it all. The journal names no grant by
character, and a malformed frame's close writes no line.

### Play tests

`tools/playFleet.mjs` plays bots as players do, through the account service, the relay and the game server. Each bot
plays a persona's goals, and a share of the bots are cheaters who try one cheat at a time. `--local` stands the three
services in a temporary folder with the beta's settings, the account service bound to the game server's judge as on a
box. The run's file is judged at its end: honest refusals, cheats that got through, failed expectations, errors and
timings.

The gatherer registers its account, since a guest has no professions. It travels to a place in the Bay or past it,
hears its home's roll of the pixel it stands in, and works that roll's nodes on the home's voucher. Each harvest must
yield the material the page stood. Its cheats harvest with no voucher, a forged one, another pixel's, another half
hour's, and a node of the day's. `--spawns` sets the local stack's `GATHER_SPAWNS` (the beta's `on` by default), and
`--only` names the cheats a cheater tries:

```sh
node tools/playFleet.mjs --local --bots 8 --minutes 6 --cheats 0.5 --personas gatherer --spawns measure \
  --only roll-no-voucher,roll-voucher-forged,roll-voucher-elsewhere,roll-later-half-hour,day-node
```

The beta signs players in through Discord alone, so these bots cannot play there.

## Open

- The account store is one thread. Past about 900 heartbeats a second on live's box, it is the ceiling. The beta's
  box's ceiling is not measured.
- Bots run on the beta's box share its cores with the beta's services, so a big bot run there measures them together.
- A new relay process count means a stop: the room files move before the processes start again.
- The relay's rooms keep their storage on disk and wait for each write to sync. For 50 bots one relay process syncs
  about 400 times a second. On a disk whose sync takes milliseconds, such as the beta's box's, the relay waits more than it
  works: joins take seconds and poses arrive tens of seconds late, at half a core. The relay needs a disk with fast
  syncs.
- The desktop client serves the page packed in its own release, so a page gate on live would refuse every client
  until a client release of the server's build reached it.
- A new realm box starts with the desktop app's own files (`/var/www/dfo-<realm>-client`) empty, so a desktop copy
  finds no update there until they are copied in.
