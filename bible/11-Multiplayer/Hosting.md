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

The game server is one Node process (`game-server/src/gameServer.js`) with `GS_WORKERS` room workers
(`pool.js`, `roomWorker.js`), half the machine's threads when it is unset. The main thread holds every socket and
reads only the hello. It checks the token, then passes the seat and each frame after it, as it came, to the worker
its room's key hashes to, so every seat of a room meets on one thread. Each worker has its own rooms, game files,
seat reads and 20 Hz tick. It builds a level only in the gap after a tick, since a dungeon or a building takes tens
of ms to build. A worker that dies closes its seats with 1012, which the client retries, and starts again.
`GS_WORKERS=0` holds every room on the main thread.

Every 10 s each worker logs its rooms, seats, tick p50 and p99, how late its ticks began, how busy it was and its
heap. The main thread logs its seats, its loop's delay and how busy it is. A worker logs at most 50 other lines a
second, such as flags, and counts the lines past that in its report. The main thread writes every line, so a flood
from one worker would stall the sockets of all of them.

On the dedicated box a seat costs a worker about 0.1 ms a tick. One worker holds about 250 seats with room to spare
and falls behind past 400. With 2,000 bots, 16 workers tick within 27 ms at p99 and 32 within 14 ms. The main
thread takes about 11 µs a frame, so it holds about 4,500 seats. The VPS's cores are about three times slower:
there a worker holds about 100 seats.

### Load tests

`tools/loadHarness.mjs` runs a local bot fleet against the relay. `tools/gsBench.mjs` seats bots on the game server
at each worker count asked, each bot walking a dungeon with the client's own motor, and reads the server's log lines.

## Open

- There are no backups: a lost box loses every beta character.
- The relay and the account service run in a development mode, one thread each.
