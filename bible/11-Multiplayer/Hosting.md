# Hosting on our own boxes

How the relay, the account service and the game server run on machines we rent, outside Cloudflare. The beta runs
this way now. Live moves here only if a 2,000-player bot test shows it performs (the owner). Players meet this page's
work as the beta's addresses: `beta.daggerfalljs.dev` for the page, `beta-relay`, `beta-accounts` and `beta-gs` for
the services.

## How it works

### The boxes

**The dedicated box** runs the relay, the account service with its database and saves, and the game server. Caddy
terminates TLS for the three service names and closes the runtime's own routes (`/__*`, `/cdn-cgi/*`). Each service
is a systemd unit that restarts itself. **The VPS** serves the built page and nothing else for now.

**Setup** is three scripts, each safe to run again (`infra/beta/`). `box-base.sh` makes a box: packages, Node, Caddy,
the `dfo` user, the firewall, fail2ban and a GitHub deploy key. `beta-stack.sh` makes the dedicated box's services:
keys, the beta's configs, the migrations, the units, the cron timers and Caddy. `beta-page.sh` points a built page at
the beta and serves it from the VPS.

**The beta is apart from live** by generated `wrangler.beta.toml` files, kept out of git. They hold the beta's own
identity keys and addresses. Every staff and title list is blank, and Discord and Patreon are off. A live staff list
left in would make whoever registers that name first staff.

### The relay

The relay runs under `wrangler dev` in one process, with its rooms' storage on the box's disk.

### The account service

The account service runs under `wrangler dev` in one process, with its database on the box's disk. Systemd timers
fire its two crons.

### The game server

The game server is one Node process (`game-server/src/gameServer.js`), all of its rooms on one thread.

### Load tests

`tools/loadHarness.mjs` runs a local bot fleet against the relay.

## Open

- There are no backups: a lost box loses every beta character.
- The relay and the account service run in a development mode, one thread each.
