# Watching the boxes

Both boxes, the game server and the CI box, run the same watch: Prometheus keeps their figures and Grafana shows
them. Each box reads itself and the other, so when one box is down the other still shows it. Each box's Grafana is a
web page behind GitHub sign-in: `watch.daggerfalljs.dev` on the game server and `ci-watch.daggerfalljs.dev` on the CI
box. The scripts in `infra/ops/` set it up and are safe to run again. Players never meet it.

## What runs on each box

- **node_exporter** gives the box's CPU, memory, disks, network and RAID, and systemd's view of each service and
  timer. It answers on port 9100 over TLS, and the firewall opens that port to the other box alone.
- **dfo-ops-units** (`infra/ops/ops-units.sh`) adds what node_exporter lacks: each watched service's CPU time, memory
  and restarts, and every listening socket with the program and the service that own it. It writes them for
  node_exporter's textfile collector every 15 seconds. It runs as root, since only root may see who owns a socket.
- **The blackbox exporter** asks endpoints whether they answer (`infra/ops/blackbox.yml`). Both boxes ask the beta's
  public names as players reach them, wherever DNS points. The game server also asks each relay process, the account
  service and the game server on the box itself.
- **Prometheus** reads all of it every 15 seconds, keeps 90 days or 10 GB, and evaluates the alerts in
  `infra/ops/rules.yml`.
- **Grafana** shows the Boxes dashboard (`infra/ops/dashboards/boxes.json`) as its home page.
- **Caddy** serves Grafana at the box's public name, with a certificate from Let's Encrypt.

Prometheus, the blackbox exporter and Grafana answer on 127.0.0.1 alone. The packages' own files are untouched:
systemd drop-ins named `dfo-ops.conf` set each service's flags, and the configs are in `/etc/dfo-ops/`.

**Caddy's config.** The beta's deploy writes `/etc/caddy/Caddyfile` whole. So Caddy starts from
`/etc/caddy/main.caddy`, which imports the Caddyfile and the watch's site in `/etc/caddy/dfo-ops/`. The deploy needs
no change, and its reload keeps the watch's site. On the CI box the Caddyfile holds only a comment.

## The dashboard

- **Both boxes.** Each box's state, CPU, memory, disk, load and time since boot. The alerts that fire. Every
  endpoint, up or down, with its answer time.
- **One box**, picked in the Box menu. CPU, memory and network over time. The watched services with their state,
  CPU, memory, restarts and time running. The listening ports. Each service's CPU and memory over time. The game's
  timers, the RAID arrays and the disks.

The watched services are the game's (`dfo-*`), the CI runners, Caddy, fail2ban and the watch itself. A oneshot
service, such as the hourly backup, shows as stopped between its runs.

## Alerts

The rules fire for a box whose metrics cannot be read, a stalled `dfo-ops-units`, a failed service, and a service
that starts at boot but is not running. They fire for more than 3 restarts in 15 minutes, and an endpoint that does
not answer. They fire for a disk or memory under 10% free, and a RAID array missing a disk. They fire when the hourly
backup has not run for two hours, or the backup upkeep for a day. They show on the dashboard and in Grafana's alert
list. Nothing sends them anywhere yet.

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
- **The dashboard** is provisioned from the repository, so Grafana cannot save an edit to it: change `boxes.json` and
  run the setup again.

## Setting it up again

1. Point each public name at its box: an A record at Porkbun, which holds the domain's DNS.
2. Make a GitHub OAuth app for each box, at github.com/settings/applications/new. Its homepage is
   `https://<public name>` and its callback URL `https://<public name>/login/github`. Generate a client secret.
3. Copy the folder to each box and run it as root, naming the box, the other box, the public name and the logins.
4. Give each box the other's certificate. A certificate is public, so it may pass through a screen. Until a box trusts
   its peer, it reads only itself.
5. On each box, run `github` in a terminal and type the app's client ID and secret. They go into the root-only file,
   never a command line or a shell history.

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
```

- **A name added after the setup.** Caddy retries its certificate less often the longer it fails. Once the A record
  is in place, `sudo systemctl reload caddy` asks again at once.
- **The relay count.** The game server's own probes follow its relay count, read from `relay.conf` when the setup
  runs. After a new count, run the setup again.
- **Versions.** Prometheus and the exporters come from each system's own archive. Grafana comes from Grafana Labs'
  archive, held to one major version (`GRAFANA_MAJOR` in `ops-box.sh`), and the boxes' automatic upgrades take its
  updates, since it faces the world. A Caddy already on a box is left as it is: an upgrade restarts it.

## Open

- Nothing sends an alert yet. Alertmanager posting to a Discord channel would.
- The game's own figures are not in it: players online, rooms, tick times. The relay's `/__dfo/metrics` and the game
  server's 10-second report need a small adapter.
- When both boxes are down, nothing tells anyone. A check off OVH that expects a heartbeat would.
- Each box asks its own endpoints, so the game server's local services show on its own Grafana alone.
