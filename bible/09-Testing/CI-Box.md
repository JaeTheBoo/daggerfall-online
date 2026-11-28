# The CI box

One dedicated server runs most of the repository's CI jobs and keeps the beta game server's backups. It is an OVH
RISE-1 (6 cores, 12 threads, 32 GB) on Ubuntu 24.04, in a different data centre from the game server. The scripts in
`infra/ci/` set it up and are safe to run again. Players never meet it: it checks changes before they ship and keeps
the beta's characters safe if the game server is lost.

## Runners

- **Four runners.** `runner1` to `runner4` are GitHub Actions runners for this repository, with the label `dfo-ci`.
  Each is its own user without sudo and its own systemd service, pinned to 3 of the 12 CPUs. `tools/testShards.mjs`
  sets `--test-concurrency` from the CPUs a process may use, so a shard keeps to its share.
- **Memory.** A runner may use twice its share, about 14 GB, and the box has an 8 GB swap file as GitHub's runners do:
  the build's bundler needs both at its peak. A job that runs out of memory fails on its own. Its runner stays up, and
  a runner that exits comes back by itself.
- **Which jobs.** The jobs of `verify.yml`, `eg-sweep.yml` and `test-times.yml`, and `check.yml`'s `check`, run on
  `${{ vars.CI_RUNNER || 'ubuntu-latest' }}`. The repository variable `CI_RUNNER=dfo-ci` sends them to the box. When
  the box is down, `gh variable delete CI_RUNNER` sends them back to GitHub at once.
- **Secrets stay on GitHub.** Deploys, releases and the realm tools run on GitHub's runners. They call `verify.yml`,
  whose jobs run on the box, but those jobs hold no secrets and a read-only token. `intro-quality.yml` stays on GitHub
  because it installs `ffmpeg` with sudo.
- **What a runner keeps.** A runner keeps its checkout between jobs, so a checkout fetches only the new commit. Runners
  update themselves. With four runners, a verify run's eight shards go in two rounds, and two runs at once queue.
- **Its own `/tmp`.** Each runner's service has `PrivateTmp=yes`, so it sees its own `/tmp` and `/var/tmp`. Workflow
  steps, and the tests that run them, write fixed names such as `/tmp/insights.err`. With one shared `/tmp`, the
  first runner to write a name owns the file, and the box refuses the others' writes to it.

## Backups

- **What is kept.** The game server's state in `/srv/dfo/beta/state` (the relay's and the account service's SQLite
  databases and object files), its secrets and `relay.conf`, Caddy's config and the `dfo-beta-*` units. The checkout
  and ARENA2 are not kept: git and `tools/fetch-data.sh` bring them back.
- **Every hour.** `dfo-backup.timer` on the game server runs `infra/ci/backup-client.sh run`. It copies each database
  with SQLite's `VACUUM INTO`, which makes a whole copy while the services write, and fails unless each copy passes
  `PRAGMA integrity_check`. restic then encrypts the copies and sends them to the CI box.
- **The store.** `dfo-backup-store.service` on the CI box is restic's `rest-server`, with `--append-only`,
  `--private-repos` and TLS. Its port is open to the game server's address only. The game server can add snapshots
  but never remove one, so a game server that is taken over cannot erase its own history.
- **Every day.** `dfo-backup-upkeep.timer` on the CI box runs `infra/ci/backup-upkeep.sh` as the store's own user,
  `dfo-backup`. It keeps 48 hourly, 30 daily, 12 weekly and 12 monthly snapshots and removes the rest. It reads a tenth
  of the stored data back, then restores the newest hourly snapshot and fails unless every database in it is whole.
- **The password.** restic's password is in `/srv/backup/secrets/restic-password` on the CI box and in
  `/etc/dfo-backup/` on the game server. The owner keeps a copy in a password manager. Without it no backup can be read.

## Restore

The game server restores with its own settings: the store lets it read, only not remove. A new game server gets them
from `backup-client.sh install` first (see below). Its first backup waits until it has a state.

1. List the snapshots and restore one. Name a snapshot in place of `latest` to go further back.
   ```
   sudo bash -c 'set -a; . /etc/dfo-backup/client.env; set +a
     restic --cacert /etc/dfo-backup/store.pem snapshots --tag hourly
     restic --cacert /etc/dfo-backup/store.pem restore latest --tag hourly --target /tmp/restore'
   ```
2. Stop `dfo-beta-relay.target`, `dfo-beta-accounts` and `dfo-beta-gs`.
3. Delete every `*.sqlite-wal` and `*.sqlite-shm` file under `/srv/dfo/beta/state`. The restored databases are whole
   without them, and an old write-ahead log laid over a restored database damages it.
4. Copy `/tmp/restore/var/lib/dfo-backup/stage/state/` over `/srv/dfo/beta/state/`, run `chown -R dfo:dfo` on it, and
   start the services. The secrets, `relay.conf`, Caddy's config and the units are under `/tmp/restore` at their own
   paths.

## Setting it up again

- **The CI box.** Copy the folder and run it as root. The registration token is needed only for a runner that is not
  registered yet.
  ```
  scp -r infra/ci ubuntu@CI_BOX:
  TOKEN=$(gh api -X POST repos/JaeTheBoo/dfo-online-source/actions/runners/registration-token -q .token)
  ssh ubuntu@CI_BOX "sudo GAME_SERVER_IP=<game server> RUNNER_TOKEN=$TOKEN bash ci/ci-box.sh"
  ```
- **The game server.** Copy `backup-client.sh` over, then pipe the bundle the CI box wrote into it. The passwords go
  through one pipe and are never in a file or on a screen between the boxes.
  ```
  scp infra/ci/backup-client.sh debian@GAME_SERVER:/tmp/
  ssh ubuntu@CI_BOX sudo cat /srv/backup/secrets/dfo-beta.bundle |
    ssh debian@GAME_SERVER sudo bash /tmp/backup-client.sh install
  ```

## Open

- A failed or late backup or upkeep is an alert on both boxes' dashboards (`Box-Watch.md`), but nothing sends
  it anywhere yet.
- Deploys to the beta game server are still made by hand. A deploy that waits for green CI needs the beta's branch
  green first.
- All the backups live with one provider. A copy off OVH, such as an R2 bucket, would survive the loss of the account.
