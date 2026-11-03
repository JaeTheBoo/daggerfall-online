# Hosting on our own boxes

How the relay, the account service and the game server run on machines we rent, outside Cloudflare. The beta runs
this way now. Live moves here only if a 2,000-player bot test shows it performs (the owner). Players meet this page's
work as the beta's addresses: `beta.daggerfalljs.dev` for the page, `beta-relay`, `beta-accounts` and `beta-gs` for
the services.

## How it works

### The boxes

**The dedicated box** runs the relay, the account service with its database and saves, and the game server. Caddy
terminates TLS for the three service names, spreads each over its processes, and closes the runtime's own routes
(`/__*`, `/cdn-cgi/*`). Each service is a systemd unit that restarts itself: the account service's supervisor, one
unit a relay process under `dfo-beta-relay.target`, and the game server. **The VPS** serves the built page and runs
the load bots.

**Setup** is four scripts, each safe to run again (`infra/beta/`). `box-base.sh` makes a box: packages, Node, Caddy,
the `dfo` user, the firewall, fail2ban and a GitHub deploy key. `box-tune.sh` raises the kernel's limits for
thousands of sockets and paces them with BBR. `beta-stack.sh` makes the dedicated box's services: keys, the beta's
configs, the relay's rooms laid out for its count, the units and Caddy. `beta-page.sh` points a built page at the
beta and serves it from the VPS.

**The box's threads are split** by `beta-stack.sh`'s counts: 24 game server room workers, 16 relay processes and 8
account workers. That leaves the rest to the game server's main thread, the account store, Caddy and the system.
At 2,000 bots the game server used about 4 cores; at 800, the relay used about 3.

**The beta is apart from live** by generated `wrangler.beta.toml` files, kept out of git. They hold the beta's own
identity keys and addresses. Every staff and title list is blank, and Discord and Patreon are off. A live staff list
left in would make whoever registers that name first staff.

### The relay

**Processes.** The relay runs as `RELAY_PROCS` production `workerd serve` processes, one systemd unit each
(`dfo-beta-relay@<n>`). workerd runs one thread a process, so each process adds a core. Each runs the Worker as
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

**Storage.** Each process keeps its rooms in its own directory, `state/relay/p<n>/daggerfall-online-Room/`: one sqlite
file a room, named as `wrangler dev` names it, and its own alarm file. `layout.json` holds the count the files are laid
out for, and a process refuses to start under another. `infra/relay/relayMigrate.mjs` lays the files out for a new
count and splits the alarms, with every relay process stopped.

**Characters' homes.** Behind a switch, the relay also runs a `Character` object a realm character and the vault
lines that commit them (`Character-Home.md`). Each is a namespace of its own, owned and reached across the processes
as the rooms are. A peer's door names the namespace it opens.

**The rest of the runtime.** `env.ACCOUNTS` is the account service at `RELAY_ACCOUNTS` (`127.0.0.1:8787` unless set).
`env.METRICS` keeps a process's newest 20,000 points in memory, which the load tools read from its door's
`/__dfo/metrics`. A unit writes its process's config before it starts (`infra/relay/relayConfig.mjs`), from the
beta's `wrangler.beta.toml` and the relay's env file.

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
sets it but Caddy, so Caddy must set it to the client's address on every request. Only the load bots' box, `LOAD_FROM`
in `beta-stack.sh`, may name others: its requests that carry the key in `secrets/load.env` give their own address in
`X-DFO-Load-Ip`. Caddy reads the key from its environment, so it is never in the Caddyfile.

**What it holds.** `infra/accounts/bench.mjs` measures each layout. On the dedicated box the store is one thread and
holds about 900 heartbeats a second (about 5,000 statements). A sign-in hashes a password, 11 to 21 ms of a worker's
CPU, so sign-ins grow with the workers: about 490 a second with eight. On the light routes, production workerd
uses about half the CPU `wrangler dev` does.

### The game server

The game server is one Node process (`game-server/src/gameServer.js`) with `GS_WORKERS` room workers
(`pool.js`, `roomWorker.js`), half the machine's threads when it is unset. The main thread holds every socket and
reads only the hello. It checks the token, then passes the seat and each frame after it, as it came, to the worker
its room's key hashes to, so every seat of a room meets on one thread. Each worker has its own rooms, game files,
seat reads and 20 Hz tick. It builds a level only in the gap after a tick, since a dungeon or a building takes tens
of ms to build. A worker that dies closes its seats with 1012, which the client retries, and starts again.
`GS_WORKERS=0` holds every room on the main thread.

**`GS_FOES=1` runs each dungeon's foes on the server** (`Server-Combat.md`). A worker stands a dungeon's layout
foes when its first seat is welcomed, steps them in the room's tick and judges each melee blow a seat claims. The
castle's 103 foes cost about 0.25 ms a tick on the dev machine. Without the flag the clients run the foes.

Every 10 s each worker logs its rooms, seats, tick p50 and p99, how late its ticks began, how busy it was and its
heap. The main thread logs its seats, its loop's delay and how busy it is. A worker logs at most 50 other lines a
second, such as flags, and counts the lines past that in its report. The main thread writes every line, so a flood
from one worker would stall the sockets of all of them.

On the dedicated box a seat costs a worker about 0.1 ms a tick. One worker holds about 250 seats with room to spare
and falls behind past 400. With 2,000 bots, 16 workers tick within 27 ms at p99 and 32 within 14 ms. The main
thread takes about 11 µs a frame, so it holds about 4,500 seats. The VPS's cores are about three times slower:
there a worker holds about 100 seats.

**A worker that falls behind judges nobody for it** (`shadow.js`). A step it runs late gives each seat the time it
was away, so the frames held meanwhile are all replayed. A seat's queue past `QUEUE_MAX` batches joins its two
oldest into one, so no frame is lost. Only a flood past `QUEUE_FRAMES_MAX` frames loses its oldest batch. Without
this, an overloaded worker would flag honest players ahead of it and, when enforcing, put them back.

**Nor does a network that holds a player's batches.** A seat that sends nothing banks the time it waits, up to
`TIME_WAIT_MAX_S` (2 s), beside the usual `TIME_BANK_MAX_S` (0.5 s). So the burst after a hiccup is replayed whole.
A seat that keeps sending banks no more than 0.5 s, so a client cannot save time up and spend it fast. A hold past
2 s is cut, and the player is flagged `ahead`.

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

With no addresses the fleet stands a stack on this box: both Workers under `wrangler dev`, as the harness does, and the
game server beside them on loopback only, trusting the stack's identity key. `--port` and `--inspect-port` keep a
shared box's ports apart. Against a stack already running, the fleet keeps its guests in
`~/.dfo-load/guests-<host>.jsonl`, and the next run signs them in again. `--make-only 1` makes them and stops. With
`DFO_LOAD_KEY` set, each bot names its own address in `X-DFO-Load-Ip` beside the key, which the beta believes from
the VPS alone.

The bots run on the VPS and the stack on the dedicated box, so they never share a core. From a checkout on the VPS,
with `npm ci` run in it and in `server/`:

```sh
export ARENA2_PATH=/root/bench/dfdata/arena2
set -a; . /root/bench/load.env; set +a
B='--accounts https://beta-accounts.daggerfalljs.dev --relay wss://beta-relay.daggerfalljs.dev --gs wss://beta-gs.daggerfalljs.dev'
node tools/loadFleet.mjs $B --steps 2000 --make-only 1
node tools/loadFleet.mjs $B --steps 100,500,1000,2000 --hold 300 --json fleet.json
```

## Open

- There are no backups: a lost box loses every beta character.
- The account store is one thread. Past about 900 heartbeats a second, it is the ceiling.
- A new relay process count means a stop: the room files move before the processes start again.
- The relay's rooms keep their storage on disk and wait for each write to sync. For 50 bots one relay process syncs
  about 400 times a second. On a disk whose sync takes milliseconds, such as the VPS's, the relay waits more than it
  works: joins take seconds and poses arrive tens of seconds late, at half a core. The relay needs a disk with fast
  syncs.
