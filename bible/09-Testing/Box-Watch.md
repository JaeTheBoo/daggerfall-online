# Watching the boxes

Both boxes, the game server and the CI box, run the same watch. Prometheus keeps their figures, Loki keeps their logs,
Grafana shows both, and Alertmanager sends the alerts to Discord. Each box keeps itself and the other, so when one box
is down the other still shows it. Each box's Grafana is a web page behind GitHub sign-in: `watch.daggerfalljs.dev` on
the game server and `ci-watch.daggerfalljs.dev` on the CI box. The scripts in `infra/ops/` set it up and are safe to
run again. Players never meet it. A third box, the beta's, is a leaf: both boxes read it and send its alerts, and
it shows itself at `watch.beta.daggerfalljs.dev` (A box the watch reads, below).

## What runs on each box

- **node_exporter** gives the box's CPU, memory, disks, network and RAID, and systemd's view of each service and
  timer. It answers on port 9100 over TLS, and the firewall opens that port to the other box alone.
- **The collectors** (`prometheus-node-exporter-collectors`) add each drive's own health check, its wear, temperature
  and failed reads and writes, and whether the box waits for a reboot. Their timers write files for node_exporter.
- **dfo-ops-units** (`infra/ops/ops-units.sh`) adds what node_exporter lacks: each watched service's CPU time, memory,
  disk reads and writes and restarts, and every listening socket with the program and the service that own it. It
  writes them for node_exporter's textfile collector every 15 seconds. It runs as root, since only root may see who
  owns a socket or what another user's process reads and writes.
- **dfo-ops-database** (`infra/ops/ops-database.sh`) adds the game's databases, each minute. See "The Database
  dashboard" below.
- **The blackbox exporter** asks endpoints whether they answer (`infra/ops/blackbox.yml`). Both boxes ask the beta's
  public names as players reach them, wherever DNS points. The game server also asks each relay process, the account
  service and the game server on the box itself, while its unit starts at boot.
- **Prometheus** reads all of it every 15 seconds, keeps 90 days or 10 GB, and evaluates the alerts in
  `infra/ops/rules.yml`.
- **Alertmanager** gets the alerts and posts them to a Discord channel.
- **Alloy** reads the box's systemd journal and sends each line to both boxes' Loki.
- **Loki** keeps the logs of both boxes for 30 days.
- **Grafana** shows the Boxes dashboard (`infra/ops/dashboards/boxes.json`) as its home page, the Database dashboard
  (`database.json`) and the Combat dashboard (`combat.json`) beside it, and both boxes' logs. Each dashboard links to
  the others at its top.
- **Caddy** serves Grafana at the box's public name, with a certificate from Let's Encrypt.

Prometheus, the blackbox exporter, Alertmanager's page, Loki, Alloy and Grafana answer on 127.0.0.1 alone. The
packages' own files are untouched: systemd drop-ins named `dfo-ops.conf` set each service's flags, and the configs
are in `/etc/dfo-ops/`. The firewall opens three ports to the other box alone: 9100 for its metrics, 9094 for the
Alertmanager cluster and 3101 for its logs. It opens 3101 to each leaf as well.

**Caddy's config.** The beta's deploy writes `/etc/caddy/Caddyfile` whole. So Caddy starts from
`/etc/caddy/main.caddy`, which imports the Caddyfile and the watch's sites in `/etc/caddy/dfo-ops/`. The deploy needs
no change, and its reload keeps the watch's sites. On the CI box the Caddyfile holds only a comment.

## The Boxes dashboard

- **Both boxes.** Each box's state, CPU, memory, disk, load and time since boot. The alerts that fire. Every
  endpoint, up or down, with its answer time.
- **One box**, picked in the Box menu. CPU, memory and network over time. The watched services with their state,
  CPU, memory, restarts and time running. The listening ports. Each service's CPU and memory over time. The game's
  timers, the RAID arrays and the disks. Each drive's health, wear and temperature. The box's log lines at warning or
  worse, newest first.

The watched services are the game's (`dfo-*`), Caddy, fail2ban and the watch itself. A oneshot
service, such as a collector's, shows as stopped between its runs.

## The Database dashboard

The game server's account store is one SQLite file, which miniflare keeps for the account service under the state.
The dashboard shows it in three parts. The Box menu lists only a box with the game's state.

- **The account store.** Its size, the free pages inside it, its growth in a day, its rows, and the time since its
  last write. Its size over time, beside the part that holds data. The account service's disk reads and writes, CPU,
  memory, and the time its health check takes.
- **Tables.** Each table's rows and bytes, its indexes apart, and what each gained in a day. The largest tables over
  time, and the tables that gain the most rows each hour.
- **Every store.** Each store of the state, such as the saves' index and the relay's rooms, with its databases and
  their bytes. A relay room keeps a database while it is open.

**Where the figures come from.** The sizes are the files' own, read each minute. The free space and the tables come
from the backup's copy of the store (`Backups.md`), read once for each new copy. So they are up to 15 minutes old,
and the "Table age" tile gives their age. A reader on the live store would share its locks with the account
service. The collector reads the copy between backups, under the backup's lock, and SQLite reads it as a file that
never changes. A box with no backup shows the sizes only. Reading the copy takes about 3 seconds for a 4 GB store.

**Disk use.** The box counts no disk reads or writes for each service. `dfo-ops-units` adds up each process's own
count, so a process that ends takes its share away, and Prometheus reads that as a new count.

## The Combat dashboard

What hurts players most, from the `harm` and `death` lines of the game server's balance log
(`05-Combat/Balance-Log.md`). Its menus pick the game server, live's or the beta's, the place and the player's level.

- **All that hurt players.** The health taken in whole health bars, the deaths, and the part whose cause is not named.
  Then each enemy and each other cause, with its share of all harm, its deaths, its average and biggest hit, its hits
  and the visits it hurt.
- **How it hurts.** The same by attack and by rank: plain, elite, champion, boss, or no enemy.
- **Over time.** The average hit and the deaths by place, a point each 6 hours.

A hit is a share of the full health of the player it struck, so players of every level weigh alike. A death counts for
what took the most health in its last 10 seconds.

**What a load costs.** The page shows 7 days and does not load itself again, since each load searches the game server's
whole log for the time picked. Open it on the CI box, whose Loki holds the same lines, so the search takes no time
from the game. The other panels read what the two tables that search have found. Loki answers with at most 500 rows,
so no query groups by enemy, attack and rank together.

## Alerts

The rules fire for a box whose metrics cannot be read, a stalled `dfo-ops-units` or `dfo-ops-database`, a failed
service, and a service
that starts at boot but is not running. They fire for more than 3 restarts in 15 minutes, and an endpoint that does
not answer. They fire for a disk or memory under 10% free, a RAID array missing a disk, and a drive that says it is
failing. They fire for a drive past 80% of its rated writes, or one that failed a read or a write. They fire for a box
that has waited 6 hours for a reboot, and an alert Alertmanager could not send. They fire for a game server backup
missing for 30 minutes, and a backup upkeep that is late (`Backups.md`).

- **Sent once.** Both boxes raise every alert, since each reads both. The two Alertmanagers form one cluster over
  mutual TLS, with the boxes' own certificates, and the cluster sends each alert once. That needs the same labels
  from both boxes, so Prometheus takes from each alert which box read the figure and which box probed the endpoint.
- **In Discord.** Each message names the alert and the box, with one line for each alert in it. A message comes when
  an alert starts and when it ends. One still firing comes again every 12 hours, or every day for a reboot to make.
- **The webhook.** Its URL is in `/etc/dfo-ops/discord-webhook` on each box, readable by root and Alertmanager alone.
  Anyone with the URL can post to the channel. Without the file, the alerts show on the dashboard and in Grafana's
  alert list only.

## Logs

Alloy reads the journal twice, once for each box's Loki. Each line carries the box, the systemd unit, the program
and the level. Grafana's Explore, with the Loki source, searches every line of both boxes. For example,
`{box="game-server", unit="caddy.service"} |= "error"`.

- **The other box's logs.** Loki answers on 127.0.0.1 alone. The other box sends its lines to Caddy on port 3101,
  which lets in only a client holding that box's own key, and passes on only a push. A Caddy that asks for a client
  certificate also refuses a request whose TLS name differs from its Host. A box that connects by IP always differs,
  so `main.caddy` turns that check off for port 3101 alone, where every request needs the certificate.
- **When a box is down.** Each Loki has its own reader, so the other box's Loki keeps its lines. The reader for the
  box that is down waits where it stopped, for up to a day, and sends what it missed when the box is back.

## A box the watch reads

**A leaf** is a box both boxes read without being their peer, such as the beta's own box, `beta-box`. It runs
node_exporter, the collectors' update and reboot check, `dfo-ops-units`, `dfo-ops-database` and Alloy. It runs no
Alertmanager, since the two boxes send its alerts. Its drives are its host's to watch.

**A leaf's own view.** With `PUBLIC_NAME` and `GITHUB_USERS`, a leaf also keeps its figures and logs in a Prometheus
and a Loki of its own, and shows them on its own Grafana at that name, behind GitHub sign-in. The beta's box does,
at `watch.beta.daggerfalljs.dev`. Its Prometheus evaluates the same rules, so its dashboard shows what fires, but it
sends nothing. It also asks each of the beta's services on the box. The view costs the box about 0.8 GB.

- **Its figures.** Port 9100 answers the two boxes alone, over TLS with the leaf's own certificate. Each box reads it
  as the job `node-<name>`, so its alerts lose which box read them, and the cluster sends each once.
- **Its logs.** Alloy reads the journal once for each box and sends each line to that box's log door on 3101, which
  lets in the leaf's own key.
- **Its services.** Each box asks the beta's public names, wherever they point. Only the leaf's own view asks its
  relay processes one by one, but a stopped or failed unit raises its alert at both boxes.
- **A box whose realm left.** Its realm's units are off at boot, and the next run of `setup`, `trust` or `watch` drops
  their probes, so the stopped copy raises no alert.

On the leaf, `leaf` sets it up from `BOX_NAME` and `WATCHER_IPS`, with `PUBLIC_NAME` and `GITHUB_USERS` for its view,
and `leaf-trust IP` takes a box's certificate. Its view signs in as a box's does, with an OAuth app of its own and
`github`. On each box, `watch NAME IP` takes the leaf's certificate, and `unwatch NAME` stops reading it.

```
scp -r infra/ops debian@LEAF:
ssh debian@LEAF "sudo BOX_NAME=beta-box WATCHER_IPS=<game server>,<CI box> PUBLIC_NAME=watch.beta.daggerfalljs.dev \
  GITHUB_USERS=<login> bash ops/ops-box.sh leaf"
ssh debian@LEAF cat /etc/dfo-ops/tls/cert.pem | ssh debian@GAME_SERVER sudo bash ops/ops-box.sh watch beta-box <leaf>
ssh debian@LEAF cat /etc/dfo-ops/tls/cert.pem | ssh ubuntu@CI_BOX sudo bash ops/ops-box.sh watch beta-box <leaf>
ssh debian@GAME_SERVER cat /etc/dfo-ops/tls/cert.pem | ssh debian@LEAF sudo bash ops/ops-box.sh leaf-trust <game server>
ssh ubuntu@CI_BOX cat /etc/dfo-ops/tls/cert.pem | ssh debian@LEAF sudo bash ops/ops-box.sh leaf-trust <CI box>
ssh -t debian@LEAF sudo bash ops/ops-box.sh github
ssh debian@LEAF sudo bash ops/box-upkeep.sh
```

## Upkeep

`infra/ops/box-upkeep.sh` keeps each box easy to look after, a leaf too. Run it as root, with sudo from an account
that signs in by key.

- **Tools for an incident**: `lsof`, `strace`, `sar`, `tmux`, `mtr`, `iotop` and `ncdu`.
- **Upgrades that take effect.** Upgrades install on their own each day. needrestart then restarts each service still
  running an old library. The game's services wait for a deploy or a reboot, since a restart would drop the players.
  A new kernel waits for a reboot, and the reboot alert says so.
- **A record of load.** sysstat keeps the CPU, memory, disk and network every 10 minutes. `sar` reads it back.
- **SSH by key alone.** `/etc/ssh/sshd_config.d/10-dfo-keys-only.conf` turns passwords off. It sorts before
  cloud-init's file, which turns them on, and sshd keeps the first value it reads. The script stops before the change
  if the account that ran sudo has no key. OVH's rescue mode is the way in when every key is lost.

## Signing in

Every page needs a sign-in. The page sends a visitor to GitHub, and Grafana lets in only the GitHub logins named in
`GITHUB_USERS`, as server admins. GitHub vouches for anyone else too, but they get no role, so Grafana turns them
away. GitHub's two-factor login guards the page.

- **When GitHub is down**, `/login?disableAutoLogin` shows Grafana's own form. Its `admin` password is in
  `/etc/dfo-ops/grafana-admin-password` on each box, readable by root alone. Grafana locks a name for 5 minutes after
  5 wrong passwords.
- **The OAuth apps.** Each box has its own GitHub OAuth app, since an app allows one callback host. The app's client
  secret is in `/etc/dfo-ops/grafana-github.env`, readable by root alone, and reaches Grafana as its environment.
- **Grafana's own metrics page is off**, since it would face the world, and the health page names no version.
- **The dashboards** are provisioned from the repository, so Grafana cannot save an edit to them: change their files
  in `infra/ops/dashboards/` and run the setup again.

## Setting it up again

1. Point each public name at its box: an A record at Porkbun, which holds the domain's DNS.
2. Make a GitHub OAuth app for each box, at github.com/settings/applications/new. Its homepage is
   `https://<public name>` and its callback URL `https://<public name>/login/github`. Generate a client secret.
3. Copy the folder to each box and run it as root, naming the box, the other box, the public name and the logins.
4. Give each box the other's certificate. A certificate is public, so it may pass through a screen. Until a box trusts
   its peer, it keeps only itself, and its Alertmanager works alone.
5. On each box, run `github` in a terminal and type the app's client ID and secret. They go into the root-only file,
   never a command line or a shell history.
6. Make a webhook in the Discord channel for the alerts: the channel's settings, then Integrations. Run `discord` on
   one box and type its URL. Then pipe that box's copy into the other box, so the URL never passes through a screen.
   Each box posts a test message.
7. Run `box-upkeep.sh` on each box.

```
scp -r infra/ops debian@GAME_SERVER:
ssh debian@GAME_SERVER "sudo BOX_NAME=game-server PEER_NAME=ci-box PEER_IP=<CI box> \
  PUBLIC_NAME=watch.daggerfalljs.dev GITHUB_USERS=<login> bash ops/ops-box.sh"
scp -r infra/ops ubuntu@CI_BOX:
ssh ubuntu@CI_BOX "sudo BOX_NAME=ci-box PEER_NAME=game-server PEER_IP=<game server> \
  PUBLIC_NAME=ci-watch.daggerfalljs.dev GITHUB_USERS=<login> bash ops/ops-box.sh"
ssh debian@GAME_SERVER cat /etc/dfo-ops/tls/cert.pem | ssh ubuntu@CI_BOX sudo bash ops/ops-box.sh trust
ssh ubuntu@CI_BOX cat /etc/dfo-ops/tls/cert.pem | ssh debian@GAME_SERVER sudo bash ops/ops-box.sh trust
ssh -t debian@GAME_SERVER sudo bash ops/ops-box.sh github
ssh -t ubuntu@CI_BOX sudo bash ops/ops-box.sh github
ssh -t debian@GAME_SERVER sudo bash ops/ops-box.sh discord
ssh debian@GAME_SERVER sudo cat /etc/dfo-ops/discord-webhook | ssh ubuntu@CI_BOX sudo bash ops/ops-box.sh discord
ssh debian@GAME_SERVER sudo bash ops/box-upkeep.sh
ssh ubuntu@CI_BOX sudo bash ops/box-upkeep.sh
```

- **A name added after the setup.** Caddy retries its certificate less often the longer it fails. Once the A record
  is in place, `sudo systemctl reload caddy` asks again at once.
- **The relay count.** The game server's own probes follow its relay count, read from `relay.conf` when the setup
  runs. After a new count, run the setup again.
- **Versions.** Prometheus, Alertmanager and the exporters come from each system's own archive. Grafana, Loki and
  Alloy come from Grafana Labs' archive, each held to one major version (`GRAFANA_MAJOR`, `LOKI_MAJOR` and
  `ALLOY_MAJOR` in `ops-box.sh`). The boxes' automatic upgrades take their updates, since Grafana faces the world. A
  Caddy already on a box is left as it is: an upgrade restarts it.

## Open

- The game's own figures are not in it: players online, rooms, tick times. The relay's `/__dfo/metrics` and the game
  server's 10-second report need a small adapter.
- When both boxes are down, nothing tells anyone. A check off OVH that expects a heartbeat would.
- Each box asks its own endpoints, so the game server's local services show on its own Grafana alone.
- The account store's queries are not in it: how many, how long each takes, and the rows each reads and writes. The
  account service would have to count them.
