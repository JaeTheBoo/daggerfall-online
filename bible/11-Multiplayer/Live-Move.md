# Live move

How live's accounts and saves come off Cloudflare onto the game server. The scripts are in `infra/live-move/` and run
as root on the box. Players meet this page's work once: after the swap they are still signed in, and their characters
and saves are as live had them.

## How it works

### The keys

The owner makes two keys, each read-only on live's side. A D1 Read token goes in `/root/d1-read.env`
(`D1_READ_TOKEN=`). An R2 key for the `daggerfall-saves` bucket goes in `/root/r2-saves.env` (`R2_ACCESS_KEY_ID=`,
`R2_SECRET_ACCESS_KEY=`). Both stay outside the checkout and the backups. A D1 token can be held to the box's IPv4
address, so every request goes out over IPv4 (`preferIpv4` in `liveDatabase.mjs`).

### The database copy

`live-d1-copy.sh` reads live's database through Cloudflare's API into `/srv/dfo/live-d1/live.sqlite`. It reads one
small page per request, with a pause between, while live keeps running. An export would block live for its whole
length. Each value keeps its SQLite type through the API's JSON (`typedColumn`, `decodeCell`), so an integer past
2^53, a blob and the text `NULL` come across as they went in.

A run that stops carries on after the last row the copy holds. Live's indexes, views and triggers go in last, and a
run drops the copy's triggers first, so no row going in fires one. Cloudflare's own `_cf_` tables stay behind. A copy
whose `PRAGMA integrity_check` passes gets `live.sqlite.done`.

### The bucket copy

`live-r2-copy.sh` copies the bucket with rclone into `/srv/dfo/live-r2/daggerfall-saves`. A second run fetches only
what changed. `live-rclone.sh` is rclone with the key, as the remote `live:`.

### The last pass

Live rewrites rows in place, and it drops a playing character's older saves within minutes. A copy read over hours
therefore names some saves that are gone. `live-finish.sh` closes that gap just before the swap:

1. It fetches the saves new since the bucket copy.
2. It lists each save the database copy names that the bucket copy lacks (`listMissingSaves.mjs`). The tables that
   name saves are read again from their first row, and the missing saves are fetched at once. This runs twice.
3. It settles each character still short of its current save (`settleLiveCopy.mjs`). If live's row has moved on,
   the row is read again and its saves fetched. If live names the same save, live has lost it too, and the row stays
   as live has it.

Then it writes `/srv/dfo/live-r2/finished`.

### The hub

Cloudflare's relay keeps some of the game in its hub's storage alone: friend lists and requests, parties, the rewards
the hub holds for players who were away, the Abyss Dungeons' slots, the staff events and the relay's settings. No
Cloudflare API reads a Durable Object's storage, so the relay itself must answer.

The branch `feature/cloudflare-hub-export` adds a read-only door to Cloudflare's relay (its `server/src/hubExport.js`).
It answers the box's address alone (`HUB_EXPORT_FROM`), with the hub's keys 500 at a time. Each value travels in a
tagged form that keeps maps, sets, bytes, dates and bigints (`infra/relay/hubCopy.js`). The branch is deployed by
hand after the freeze and never merged. Its relay keeps world311, so live's pages are not told to update.

`live-hub.sh` reads the whole hub into `/srv/dfo/live-hub` (`hubExport.mjs`). It logs how many keys of each kind it
read, and the relay's settings.

### The swap

`live-swap.sh` loads the copies into the state of the realm the box serves (`Hosting.md`), and stops and starts
that realm's units. It refuses unless the last pass ran after the last database read. A box that backs up first takes a
snapshot named `before-live-swap`, which the upkeep never thins (`Backups.md`). A box without backups keeps a
tarball of its state in `/root/predeploy`. Then the swap stops the game and runs `loadLiveCopy.mjs`:

- The store's account database keeps workerd's own tables. Every other table is replaced by live's, with its row ids
  and its AUTOINCREMENT sequences. Players' sessions are kept, so every device stays signed in: a guest has no
  other way in. The old staff panel's sessions are emptied, and staff sign in again with Discord.
- Every copied object goes in through miniflare's own bucket code, into the files the store reads. Guild logos and
  map pictures keep their image type.
- Every save a row names must be in the bucket. The log names any that are not.

The account service starts first and runs the box's own migrations. The game server and the relays follow.

Then the swap writes the hub's copy into the box's hub (`hubImport.mjs`), through a relay process's door and its key
(`infra/relay/relayEntry.js`). It lays in each Abyss Dungeon lane's highest slot that live's database counted a kill
on, so a new Hollow never takes an old one's number. A hub that serves accounts already is refused unless
`HUB_FORCE=1`. The relays then start again, before any player comes, so the hub reads what it holds. The swap refuses
to start without a whole copy of the hub unless `HUB_COPY=skip`, and then only the slots go in.

## Running it

Live is stood up on the box first, empty, with the counts the beta ran on the same box: 10 relay processes (enough for
about 2,500 players), 12 game server workers and 4 account service workers. `BACKUP_SKIP=1` is for this first run
alone, since an empty realm has no database to back up.

```
sudo env REALM=live BACKUP_SKIP=1 RELAY_PROCS=10 GS_WORKERS=12 ACCOUNT_PROCS=4 bash /srv/dfo/app/infra/realm/realm-stack.sh
sudo bash /srv/dfo/app/infra/realm/realm-page.sh --build
```

Before the freeze, if an Elite Breach is open on Cloudflare: `/relay egDrain on` in the game, and wait until
`/v1/eg/live` on Cloudflare's relay says `"live":0`. A breach open at the switch keeps its Weir Keys. Then:

```
# freeze Cloudflare (MAINTENANCE = "1"), then deploy the export door from a checkout of the branch:
#   git checkout feature/cloudflare-hub-export && cd server && npm ci && npx wrangler deploy
sudo bash /srv/dfo/app/infra/live-move/live-d1-copy.sh   # hours; after the freeze, read it all again
sudo bash /srv/dfo/app/infra/live-move/live-r2-copy.sh
sudo bash /srv/dfo/app/infra/live-move/live-finish.sh    # just before the swap
sudo bash /srv/dfo/app/infra/live-move/live-hub.sh       # once the export door is on Cloudflare's relay
sudo bash /srv/dfo/app/infra/live-move/live-swap.sh
```

A copy of the database read before the freeze carries on after the last row it holds. A row live rewrote after it was
read stays stale, so after the freeze move `live.sqlite` aside and read again, about an hour.

After the switch, delete `GATE_DISCORD_WEBHOOK` and `GATE_SIGNING_KEY` from Cloudflare's relay Worker. Its hub keeps
running, and with the webhook it posts herald cards beside the box's.

`test/tooling/livemove.test.js` runs each step against local SQLite files in place of live. `hubcopy.test.js` runs the
hub's copy on stand-ins, and `test/server/hubimportbox.test.js` runs it into three real workerd processes.

## Open

- Live keeps running while the scripts read it. A save made on live after the last pass stays on live.
- The swap replaces the box's accounts with live's. What the box held before is only in the `before-live-swap`
  snapshot.
- Only the hub is copied. The other rooms keep their storage on Cloudflare: a cell's cleared lairs and searched graves,
  parked wagons, sieges, the arena's halls and the card tables start empty on the box.
