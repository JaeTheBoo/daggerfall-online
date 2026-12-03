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

## Running it

```
sudo bash /srv/dfo/app/infra/live-move/live-d1-copy.sh   # hours; run it again to carry on
sudo bash /srv/dfo/app/infra/live-move/live-r2-copy.sh
sudo bash /srv/dfo/app/infra/live-move/live-finish.sh    # just before the swap
sudo bash /srv/dfo/app/infra/live-move/live-swap.sh
```

`test/tooling/livemove.test.js` runs each step against local SQLite files in place of live.

## Open

- Live keeps running while the scripts read it. A save made on live after the last pass stays on live.
- The swap replaces the box's accounts with live's. What the box held before is only in the `before-live-swap`
  snapshot.
