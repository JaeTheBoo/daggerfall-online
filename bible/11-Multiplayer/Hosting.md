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
`DFO_LOAD_KEY` set, each bot names its own address in `X-DFO-Load-Ip` beside the key, for a front that checks it.

The bots run on the VPS and the stack on the dedicated box, so they never share a core. From a checkout on the VPS,
with `npm ci` run in it and in `server/`:

```sh
export ARENA2_PATH=/root/bench/dfdata/arena2
B='--accounts https://beta-accounts.daggerfalljs.dev --relay wss://beta-relay.daggerfalljs.dev --gs wss://beta-gs.daggerfalljs.dev'
node tools/loadFleet.mjs $B --steps 2000 --make-only 1
node tools/loadFleet.mjs $B --steps 100,500,1000,2000 --hold 300 --json fleet.json
```

## Open

- There are no backups: a lost box loses every beta character.
- The relay and the account service run in a development mode, one thread each.
- Caddy passes a request's own `CF-Connecting-IP` through and sets none. The account service then sees every player
  as 127.0.0.1, so they share one address's bounds: 60 sign-ups and sign-ins each 15 minutes, 240 yard reads a minute
  and one place in the sign-in line. A client can also name any address. From one address, 2,000 guests take eight
  hours to make, and 2,000 players' yard reads are mostly refused.
- The game server's motor takes its fixed steps out of phase with the client's: it places the anchoring batch without
  replaying it, and the remainder the motor carries between steps is not sent. In a batch it can then take one step
  fewer than the client, and an honest mover is flagged `ahead`. A jump held for one frame can fire on one side only
  (`up`). Long frames, as at 30 Hz or after a stall, make it more likely.
