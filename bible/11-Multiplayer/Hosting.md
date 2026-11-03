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

**Processes.** The relay runs as `RELAY_PROCS` production `workerd serve` processes, one systemd unit each
(`dfo-beta-relay@<n>`). workerd runs one thread a process, so each process adds a core. Each runs the Worker as
wrangler bundles it, entered through `infra/relay/relayEntry.js`. Caddy sends each new socket to the process with the
fewest connections. On Cloudflare the relay runs without that entry, and nothing in `server/` knows which process it
is in.

**Who owns a room.** A room's id is the one the runtime derives from its name, the same in every process. A process
owns the rooms whose id's first 32 bits, modulo the count, give its number. The entry's `env.ROOMS` sends a stub's
fetch for another process's room to that process's door, `127.0.0.1:8900+n`, and workerd pumps a WebSocket through.
So a socket may enter by any process, and the cell directory, the layers, the hub's shards and its bus meet as they do
on Cloudflare.

**The doors.** A door answers only a request that carries `RELAY_PEER_KEY`, a secret the processes share. The public
sockets (`127.0.0.1:8800+n`) strip that header from what Caddy sends, so no request from outside opens a door. Caddy
also closes `/__*`. A stopped process drains for its unit's stop timeout, then is killed: a peer's open connection to
its door keeps workerd's drain going.

**Storage.** Each process keeps its rooms in its own directory, `state/relay/p<n>/daggerfall-online-Room/`: one sqlite
file a room, named as `wrangler dev` names it, and its own alarm file. `layout.json` holds the count the files are laid
out for, and a process refuses to start under another. `infra/relay/relayMigrate.mjs` lays the files out for a new
count and splits the alarms, with every relay process stopped.

**The rest of the runtime.** `env.ACCOUNTS` is the account service at `RELAY_ACCOUNTS` (`127.0.0.1:8787` unless set).
`env.METRICS` keeps a process's newest 20,000 points in memory, which the load tools read from its door's
`/__dfo/metrics`. A unit writes its process's config before it starts (`infra/relay/relayConfig.mjs`), from the
beta's `wrangler.beta.toml` and the relay's env file.

### The account service

The account service runs under `wrangler dev` in one process, with its database on the box's disk. Systemd timers
fire its two crons.

### The game server

The game server is one Node process (`game-server/src/gameServer.js`), all of its rooms on one thread.

### Load tests

`tools/loadHarness.mjs` runs a local bot fleet against the relay. `--relay-procs N` runs the relay as N workerd
processes (`infra/relay/relayRun.mjs`), each new socket sent to the next process.

## Open

- There are no backups: a lost box loses every beta character.
- The account service runs in a development mode, one thread.
- A new relay process count means a stop: the room files move before the processes start again.
