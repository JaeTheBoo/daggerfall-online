# Backups

How the game server's state is backed up to the CI box, and how it comes back. The scripts are in `infra/backup/`.
Players meet this page's work only when a box is lost: the game comes back as it was at the last snapshot, at most
15 minutes before.

## How it works

### What a snapshot holds

- **Every database** under the state of the realm the box serves, `/srv/dfo/<realm>/state` (`Hosting.md`): the
  account database, the index of the saves, the relay's rooms and the rest. The client reads the realm from the box's
  record at each run, and the upkeep reads the state's folder from each snapshot's own paths. `sqlite3_rsync` keeps a copy of each in `/var/lib/dfo-backup/stage`. It writes only the pages that
  changed, and it gives a whole copy of one moment while the services write. A plain file copy could catch half a
  write.
- **The saves**, from a held copy in the stage (below), never from the state's own folder.
- **The state's other files**, read as they are.
- **The keys and configs**: `secrets/`, `relay.conf`, Caddy's config and certificates, the watch's `/etc/dfo-ops`
  and Alertmanager's silences, and the `dfo-*` units.
- **The box's identity**: its SSH host keys, which the `beta-discord-secret` workflow pins, and the keys whose other
  half GitHub holds: the secret door's (`/var/lib/dfodoor/.ssh`) and the checkout's deploy key (`/srv/dfo/.ssh`).
  A new box that takes them back needs no change on GitHub.
- **Grafana's database**, copied with SQLite's own backup into `/var/lib/dfo-backup/stage/side`. Grafana writes it
  while the box runs, so it is never read as a plain file.
- **Not kept**: the checkout and ARENA2, since git and `tools/fetch-data.sh` bring them back, and the metrics and logs.

`backup-client.sh` pins SQLite's own tools by version and hash, since Debian's SQLite has no `sqlite3_rsync`. restic
encrypts each snapshot before it leaves the box.

### Every 15 minutes

`dfo-backup.timer` runs `backup-client.sh run`. It copies the account database first, then the index of the saves.
Each copy must pass `PRAGMA quick_check`. A 4 GB account database takes about 15 seconds to copy and check.

Next it holds the saves: it hard-links each save into `/var/lib/dfo-backup/stage/state/v3/r2/daggerfall-saves/blobs`,
and the snapshot reads that folder. Only then does it copy the other databases, about 100 seconds for 7,000 on live.
The game drops a character's save two back, so a player who saves twice in that time drops a save the index's copy
names. Its held link keeps the file, so every save the copy names is in the snapshot. After the snapshot, the run
unlinks each held save the game has dropped. A link takes no room, but the stage must be on the state's filesystem.
A run that cannot link a save fails.

The first backup sends the whole state: 20 GB took 17 minutes between the boxes, at about 14 MiB/s. After that a run
sends only what changed. A save never changes once written, and its held link stays from run to run, so restic reads
only the new ones.

One run goes at a time, under a lock in `/var/lib/dfo-backup`. A deploy's backup waits for the timer's run to end,
and a restore holds the timer off until the new state is in place. Two runs at once would write the same copies, and
restic could read a copy halfway through a rewrite. Enabling the timer starts a run at once, so the install's own
first backup waits for it too.

### Before each deploy

On a box with `/etc/dfo-backup/client.env`, `realm-stack.sh` runs `backup-client.sh deploy` with the commit it
deploys. This comes after the checks that can stop a deploy, and before any unit stops or room moves. The snapshot
is tagged `predeploy` and `commit-<sha>`, so going back to before a deploy is one name. A failed snapshot stops the
deploy. `BACKUP_SKIP=1` deploys without one, for when the store cannot be reached.

### The store

`dfo-backup-store.service` on the CI box is restic's `rest-server`, with `--append-only`, `--private-repos` and TLS
on port 8000. The port is open to the game server's address only. The game server can add snapshots but never remove
one, so a game server that is taken over cannot erase its own history. Only the store's own user, `dfo-backup`,
thins them. It runs at the lowest CPU priority.

### The upkeep

- **Every day at 10:00 UTC**, the game's quietest hours. It forgets snapshots past their time and reads a tenth of the
  stored data back. It restores the newest snapshot's databases, and each must pass `PRAGMA integrity_check`. Then
  each character's current save must be in that same snapshot: `realm_characters.obj` names a key, the index names
  the key's file, and the file must be stored, in the held copy or, in older snapshots, the state's folder. A key
  missing from the index is the game's own loss, not the backup's, so it is counted and not failed.
- **Every Sunday at 12:00 UTC.** It prunes the data only forgotten snapshots held, and restores the whole newest
  snapshot with `--verify`, which reads every file back.

Each run starts with `restic unlock`. A restic that is killed leaves its lock in the store, and forget, check and
prune wait for every lock to go. `unlock` removes only a lock that nobody has renewed for 30 minutes, or one whose
process on the CI box is gone. A running restic renews its lock every 5 minutes, so a backup in progress keeps it.
A restic run by hand that only reads, such as `snapshots`, `ls` or `dump`, takes `--no-lock` and leaves nothing.

### How long snapshots stay

| Snapshots | Kept |
|---|---|
| Every 15 minutes, tagged `timer` | All of the last day, then one an hour for 2 days, a day for 30 days, a week for 12 weeks and a month for 12 months |
| Before a deploy, tagged `predeploy` | The last 10 |
| Any other tag | Until removed by hand |

To keep a snapshot past these times, take it with `backup-client.sh keep NAME`. It is tagged `kept` and NAME, and
the upkeep never thins either tag. The live move keeps the state it replaces this way (`Live-Move.md`), and
`realm-retire.sh` keeps a realm's state before it takes the realm off a box (`retire-<realm>`).

A deleted account stays in the snapshots for up to 12 months.

### The watch

Each box's `dfo-backup` metrics feed two alerts (`Box-Watch.md`). `BackupLate` fires when no backup has reached the
store for 30 minutes, two missed runs. `BackupUpkeepLate` fires when the daily upkeep has not finished for 26 hours,
or the weekly one for 8 days. A run that fails on either box is `ServiceFailed`.

The watch's Database dashboard reads the account database's copy in the stage, between runs and under the backup's
lock, so the live database is never opened for it. A change to the stage's path or its lock moves `ops-database.sh`
with it, and `test/tooling/opsdatabase.test.js` fails until it does.

### The password

restic's password is in `/srv/backup/secrets/restic-password` on the CI box and in `/etc/dfo-backup/` on the game
server. The owner keeps a copy in a password manager. Without it no snapshot can be read.

## Restore

**Over the same box.** List the snapshots, then restore one:

```
sudo bash -c 'set -a; . /etc/dfo-backup/client.env; set +a
  restic --cacert /etc/dfo-backup/store.pem snapshots --no-lock --host "$BACKUP_HOST"'
sudo bash /srv/dfo/app/infra/backup/backup-client.sh restore <snapshot>
```

The restore links the stage's database copies and held saves back into the state's folder, and checks each database
before it touches the game. Then it stops the game, moves the state aside to `state.before-restore-<time>`, puts the
snapshot's state in place and starts the game. A box with keys keeps its own.
A restore comes down far faster than a backup goes up: the 4 GB account database took 29 seconds, at about 145 MiB/s.

**On a new box:**

1. Make the box and its checkout (`Hosting.md`).
2. Run `backup-client.sh install` with the store's bundle (below). It takes no backup while the box has no state.
3. Run `backup-client.sh restore <snapshot>`. A box with no keys takes the snapshot's, so the players' sign-ins and the
   homes' seals still hold.
4. Run `realm-stack.sh` with the box's counts. It keeps the keys and the state it finds, and starts the game.
5. The rest of the snapshot is in the restore folder it names: Caddy's and the watch's files, Grafana's database
   under `var/lib/dfo-backup/stage/side`, and the box's identity. Put the SSH host keys back in `/etc/ssh` and
   restart `ssh`, so the workflow's pinned key still matches. Put the two `.ssh` folders back, owned by their
   users. `ops-box.sh` makes the watch.

## Setting it up

The CI box, as root, from a copy of the folder:

```
scp -r infra/backup ubuntu@CI_BOX:
ssh ubuntu@CI_BOX "sudo GAME_SERVER_IP=<game server> bash backup/backup-store.sh"
```

The game server, from its checkout. The bundle holds the passwords and goes through one pipe, so it is never in a
file or on a screen between the boxes:

```
ssh ubuntu@CI_BOX sudo cat /srv/backup/secrets/game-server.bundle |
  ssh debian@GAME_SERVER sudo bash /srv/dfo/app/infra/backup/backup-client.sh install
```

The alerts are in `infra/ops/rules.yml`: run `ops-box.sh` again on both boxes to load them.

## Open

- Every snapshot is with one provider. A copy away from OVH would survive the loss of the account.
- The copy of the account database and the upkeep's save check read SQLite. A Postgres account database needs
  Postgres's own tools for both.
- The upkeep proves a snapshot restores, not that the game starts on it.
