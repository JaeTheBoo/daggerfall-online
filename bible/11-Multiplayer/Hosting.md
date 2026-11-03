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

**The client's address.** The sign-in line and the address buckets key on `CF-Connecting-IP`. Nothing on the box
sets it but Caddy, so Caddy must set it to the client's address on every request.

**What it holds.** `infra/accounts/bench.mjs` measures each layout. On the dedicated box the store is one thread and
holds about 900 heartbeats a second (about 5,000 statements). A sign-in hashes a password, 11 to 21 ms of a worker's
CPU, so sign-ins grow with the workers: about 490 a second with eight. On the light routes, production workerd
uses about half the CPU `wrangler dev` does.

### The game server

The game server is one Node process (`game-server/src/gameServer.js`), all of its rooms on one thread.

### Load tests

`tools/loadHarness.mjs` runs a local bot fleet against the relay.

## Open

- There are no backups: a lost box loses every beta character.
- The relay runs in a development mode, one thread.
- The account store is one thread. Past about 900 heartbeats a second, it is the ceiling.
