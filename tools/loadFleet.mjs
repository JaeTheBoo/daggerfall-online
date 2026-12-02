#!/usr/bin/env node
// A bot fleet at scale, in steps: against a stack it stands on this box, or against addresses already running. Each
// bot is the load harness's (tools/loadHarness.mjs): the client's own sessions, minter, clocks and account calls. Most
// stand in towns and the open country on the relay; a share stand in dungeons and buildings, where the client's own
// PlayerMotor walks the level the server builds and the client's own shadow host sends it to the game server; a few
// crowds go past one layer. The bots run on worker threads and report their own CPU, so a step shows whether the bots
// or the servers were the limit. `--help` names every knob.
import { spawn } from 'node:child_process';
import {
  appendFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { availableParallelism, cpus, homedir, tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { monitorEventLoopDelay } from 'node:perf_hooks';
import { Worker, isMainThread, parentPort, workerData } from 'node:worker_threads';

import { isMain } from './lib/isMain.mjs';
import { devSpawnOptions, killTree } from './lib/wranglerLaunch.mjs';
import { OnlineSession } from '../src/net/online.js';
import { accountTokenMinter, SESSION_KEY, SERVICE_KEY, register as registerCall } from '../src/net/accountClient.js';
import { reconnectWave } from '../src/net/reconnectWave.js';
import {
  realmIo,
  realmCreate,
  realmJoin,
  realmFetch,
  realmLeave,
  createRealmSession,
} from '../src/systems/realmSaves.js';
import { cellHaloFor, CHAT_WORLD_ROOM, chatRegionRoom } from '../src/net/wire.js';
import { ACCEPTED } from '../src/net/legalLaw.js';
import { utcDayOfMs } from '../src/net/nodeLaw.js';
import { createLevelSource } from '../game-server/src/levels.js';
import {
  accountClocks,
  botStorage,
  homeSessionOf,
  localWebSocket,
  mergeFleets,
  poseAt,
  relayTally,
  reservoir,
  rolesOf,
  standServices,
  stopAll,
} from './loadHarness.mjs';
import {
  CROWD_SIZE,
  ROOM_SHARES,
  addCounts,
  boxBusy,
  costOf,
  fleetTable,
  guestLine,
  guestsOf,
  planFleet,
  rampOf,
  stepRow,
  threadsFor,
  partOf,
  inPart,
  syncSchedule,
} from './lib/fleetPlan.mjs';
import { fleetPlacesFor } from './lib/fleetPlaces.mjs';
import { WebSocket as PingingSocket } from 'ws';
import { startFighter, FightWalker, armFighter, feelOfFighters, mergeFeel, feelLine } from './lib/fightBot.mjs';
import { startFieldBody, pixelOfWire } from './lib/fieldBot.mjs';
import { LedBrain, ledFigures, resetLed } from './lib/ledBot.mjs';
import { ledOf, mergeLed, ledLine, fieldHome } from './lib/fleetLed.mjs';
import { BotLife, lifeFigures, mergeLife, lifeLine } from './lib/botLife.mjs';
import { lawfulBirth, FIGHTER_SKILLS } from './lib/lawfulBirth.mjs';
import {
  accountWay,
  freshCharacter,
  gsSocket,
  gsTally,
  resetGsTally,
  saveOf,
  signUp,
  startBody,
  statsOf,
} from './lib/fleetBot.mjs';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const sleep = (ms) => new Promise((r) => setTimeout(r, Math.max(0, ms)));
const quietly = async (fn) => {
  try {
    return await fn();
  } catch {
    return null;
  }
};

// ═══ THE KNOBS ═════════════════════════════════════════════════════════════════════════════════════════════════════

/** Every knob, its default and what it means: `--help` prints them. */
export const FLEET_KNOBS = Object.freeze({
  steps: ['100,500,1000,2000', 'the bots in at each step of the ramp'],
  hold: [120, 'seconds each step plays once its bots are in'],
  rate: [4, "bots a second that join, over the whole fleet: under the sign-in line's 5 a second"],
  threads: [0, 'worker threads the bots run on (0: as many as the bots cost, up to the cores less two)'],
  accounts: ['', 'the account service, https://host or http://127.0.0.1:port (none: stand a stack here)'],
  relay: ['', 'the relay, wss://host or ws://127.0.0.1:port'],
  gs: ['', 'the game server, wss://host or ws://127.0.0.1:port'],
  guests: ['', 'the file a run keeps its guests in for the next (a remote run: ~/.dfo-load/guests-<host>.jsonl)'],
  'make-only': [0, '1 makes the guests the last step needs, keeps them and stops'],
  registered: [0.3, 'the share of guests registered'],
  movers: [0.7, 'the share walking (the rest stand)'],
  fighters: [0.3, 'the share fighting (each owes Renown on the client clock)'],
  'chat-every': [300, "seconds between a bot's lines on the hub (0: silent)"],
  'save-kb': [48, 'the KB of JSON a checkpoint carries'],
  shares: [Object.values(ROOM_SHARES).join(','), 'the shares in towns, the open country, dungeons and buildings'],
  crowds: [-1, 'towns crowded past one layer (-1: one for each thousand bots)'],
  'crowd-size': [CROWD_SIZE, 'the bots in a crowd'],
  setup: [8, 'the bots a thread sets up at once'],
  port: [8870, 'a local stack: the account service here, the relay on the next port, the game server on the next'],
  'inspect-port': [0, "a local stack: wrangler's inspectors here and on the next port (0: --port + 100)"],
  'welcome-wait': [60, "seconds a step waits for its bots' welcomes before it plays"],
  wire: [2, 'the wire every relay socket offers: 2, or 1 for a before-and-after'],
  json: ['', 'a file for every figure, written after each step'],
  keep: [0, "1 keeps a local stack's state directory"],
  home: [
    1,
    "1 plays each bot's realm character through its home on the relay, as a page does (0: by a tab, which the homes' door refuses)",
  ],
  fight: [0, '1: a game-server bot walks to the foes it sees, swings in reach at its pace and takes from its kills'],
  feel: [0, '1: each game-server bot measures the combat feel, said and kept each step'],
  dungeons: ['', 'the dungeon rooms the dungeon share plays in, as dungeon:m1,dungeon:m2 (none: spread over the Bay)'],
  cells: [
    0,
    '1: a bot of a town or the open country takes a seat in its cell on the game server too, as a page does where the server reaches the open world',
  ],
  led: [
    0,
    "1: a fighter stands foes for the server to hold, leads them, fights them by the server's rolls and claims their bodies (outdoors, in buildings, loose in dungeons)",
  ],
  runners: [
    0.5,
    "with --cells: the share of the open country's fighters that walk back and forth over the edge of their cell",
  ],
  reborn: [
    0,
    '1: each kept guest is given a new character, born as this run bears one, and that one is kept (an account holds six)',
  ],
  part: [
    '',
    'the bots this run plays of the whole plan, by a shuffle of their numbers: 0/5 a fifth, 1,2,3,4/5 the rest (a fleet on two machines)',
  ],
  sync: [
    0,
    'with --part: the second of the clock the first step joins at, so every part joins, plays and reports together (0: each step when it is ready)',
  ],
  'sync-gap': [
    120,
    "with --sync: seconds from a step's end to the next step's joins, the time a part has to set its next bots up",
  ],
});

const ADDRESS = Object.freeze({
  accounts: /^(?:https:\/\/[^/?#]+|http:\/\/127\.0\.0\.1:\d+)$/,
  relay: /^(?:wss:\/\/[^/?#]+|ws:\/\/127\.0\.0\.1:\d+)$/,
  gs: /^(?:wss:\/\/[^/?#]+|ws:\/\/127\.0\.0\.1:\d+)$/,
});

/** `--name value` and `--name=value` over the knobs' defaults, typed as the default is, checked. */
export function parseFleetArgs(argv) {
  const out = Object.fromEntries(Object.entries(FLEET_KNOBS).map(([k, [v]]) => [k, v]));
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === '--help' || a === '-h') return { help: true };
    const m = /^--([a-z0-9-]+)(?:=(.*))?$/.exec(a);
    if (!m || !(m[1] in FLEET_KNOBS)) throw new Error(`unknown argument ${a} (--help names them)`);
    const raw = m[2] ?? argv[++i];
    if (raw === undefined) throw new Error(`--${m[1]} needs a value`);
    const number = typeof FLEET_KNOBS[m[1]][0] === 'number';
    const v = number ? Number(raw) : String(raw);
    if (number && !Number.isFinite(v)) throw new Error(`--${m[1]} takes a number, not ${raw}`);
    out[m[1]] = v;
  }
  out.ramp = rampOf(out.steps);
  for (const k of ['setup', 'port', 'crowd-size'])
    if (!Number.isSafeInteger(out[k]) || out[k] < 1) throw new Error(`--${k} takes a whole number from 1`);
  for (const k of ['threads', 'inspect-port'])
    if (!Number.isSafeInteger(out[k]) || out[k] < 0) throw new Error(`--${k} takes a whole number from 0`);
  if (!Number.isSafeInteger(out.crowds) || out.crowds < -1) throw new Error('--crowds takes -1 or a whole number');
  for (const k of ['registered', 'movers', 'fighters'])
    if (!(out[k] >= 0 && out[k] <= 1)) throw new Error(`--${k} is a share, 0 to 1`);
  if (!(out.hold > 0 && out.rate > 0)) throw new Error('--hold and --rate must be positive');
  for (const k of ['chat-every', 'save-kb', 'welcome-wait'])
    if (!(out[k] >= 0)) throw new Error(`--${k} cannot be negative`);
  if (out.wire !== 1 && out.wire !== 2) throw new Error('--wire is 1 or 2');
  for (const k of ['fight', 'feel', 'cells', 'led', 'reborn'])
    if (out[k] !== 0 && out[k] !== 1) throw new Error(`--${k} is 0 or 1`);
  out.partOf = partOf(out.part);
  if (!(out.sync >= 0) || !(out['sync-gap'] >= 0)) throw new Error('--sync and --sync-gap cannot be negative');
  if (!(out.runners >= 0 && out.runners <= 1)) throw new Error('--runners is a share, 0 to 1');
  if (out.dungeons && !/^dungeon:m\d+(\.[a-z])?(,dungeon:m\d+(\.[a-z])?)*$/.test(out.dungeons))
    throw new Error('--dungeons takes dungeon:m<location>, comma-separated');
  const shares = out.shares.split(',').map(Number);
  if (shares.length !== 4 || shares.some((s) => !(s >= 0)) || !(shares.reduce((a, b) => a + b, 0) > 0))
    throw new Error('--shares takes four shares, as 0.5,0.2,0.18,0.12');
  out.roomShares = { town: shares[0], country: shares[1], dungeon: shares[2], interior: shares[3] };
  const given = ['accounts', 'relay', 'gs'].filter((k) => out[k]);
  if (given.length && given.length < 3) throw new Error('--accounts, --relay and --gs go together, or none of them');
  for (const k of given) if (!ADDRESS[k].test(out[k])) throw new Error(`--${k} is not an address it takes: ${out[k]}`);
  out.remote = given.length === 3;
  if (out.guests && !out.remote) throw new Error('--guests keeps the guests of a service already running');
  if (out.remote && !out.guests)
    out.guests = join(homedir(), '.dfo-load', `guests-${new URL(out.accounts.replace(/^http:/, 'https:')).host}.jsonl`);
  return out;
}

/** Threads for a plan: one for each this much of BOT_COST, up to the cores less two (the servers' and the main's). */
export const COST_A_THREAD = 300;

/** The threads a run takes when `--threads 0`. */
export const autoThreads = (plan, cores = availableParallelism()) =>
  Math.max(1, Math.min(Math.max(1, cores - 2), Math.ceil(plan.reduce((s, b) => s + costOf(b), 0) / COST_A_THREAD)));

// ═══ A THREAD OF BOTS ══════════════════════════════════════════════════════════════════════════════════════════════

const LOOK = Object.freeze({ race: 'Nord', gender: 'male', faceIndex: 0, items: [] });
/** The newborn a fighting fleet's bots are: a class with a long blade, so a blow lands as a new player's does. */
const FIGHTER_BIRTH = lawfulBirth({ skills: FIGHTER_SKILLS, name: 'Sellsword' });
const PASSWORD = 'a long load-test password';
/** Ticks a bot's 50 ms is cut into, each a share of the thread's bots, so their sends do not all land at once. */
const TICK_SLOTS = 5;
const TICK_MS = 50 / TICK_SLOTS;

/** The client's account tally: route to calls, statuses and times. */
const accountTally = () => new Map();
function noteCall(byRoute, route, status, ms) {
  const row = byRoute.get(route) ?? { n: 0, statuses: {}, ms: [] };
  row.n += 1;
  row.statuses[status] = (row.statuses[status] ?? 0) + 1;
  row.ms.push(ms);
  byRoute.set(route, row);
}

/** A thread's share of the fleet: its bots set up, joined, ticked and asked how they stand. */
export class BotThread {
  constructor({ plan, o, targets, kept, runTag, loadKey = '', arena2 = '', say = () => {}, keep = () => {} }) {
    this.o = o;
    this.targets = targets;
    this.kept = new Map(kept.map((r) => [r.n, r]));
    this.runTag = runTag;
    this.say = say;
    this.keep = keep;
    this.relay = relayTally();
    this.poseSeen = 0;
    const kept0 = this.relay.poseMs;
    this.relay.poseMs = {
      push: (v) => {
        this.poseSeen += 1;
        reservoir(kept0, v, this.poseSeen);
      },
      list: kept0,
    };
    this.ownerOf = new WeakMap();
    this.relay.onWelcome = (ws, room) => this.ownerOf.get(ws)?.relayWelcome(room);
    this.gs = gsTally();
    this.account = accountTally();
    this.WS = localWebSocket({ port: 0, tally: this.relay, allowed: `${targets.relay}/room/` });
    // a socket that pings, so a fighter times its round trip on a server that answers no `rt` frame
    this.GS = gsSocket({ url: targets.gs, tally: this.gs, ...(o.feel ? { Base: PingingSocket } : {}) });
    this.levelOf = plan.some((b) => b.gs) && arena2 ? createLevelSource(arena2) : null;
    this.levels = new Map();
    this.bots = plan.map((entry) => this.makeBot(entry, loadKey));
    this.byN = new Map(this.bots.map((b) => [b.n, b]));
    this.loop = monitorEventLoopDelay({ resolution: 10 });
    this.loop.enable();
    this.mark = { cpu: process.threadCpuUsage(), at: Date.now() };
    this.ticks = 0;
    this.ticker = null;
    this.windowAt = 0;
  }

  makeBot(entry, loadKey) {
    const { n } = entry;
    const tag = this.runTag;
    const bot = {
      ...entry,
      name: `Load Bot ${n}`,
      handle: `LoadBot${n.toString(36)}x${tag}`,
      town: { px: entry.px, py: entry.py },
      ...rolesOf(n, this.o),
      phase: Math.random() * Math.PI * 2,
      speed: 0.4 + Math.random() * 0.4,
      radius: 0.1 + Math.random() * 0.2,
      ip: `10.${(n >> 16) & 255}.${(n >> 8) & 255}.${n & 255}`,
      id: `pload${n.toString(36).padStart(6, '0')}${tag}`,
      secret: `loadsecret${n.toString(36)}x${tag}`.padEnd(24, 'q'),
      acct: `aload${n.toString(36).padStart(6, '0')}${tag}`,
      asecret: `loadacct${n.toString(36)}x${tag}`.padEnd(24, 'w'),
      entity: freshCharacter(`Load Bot ${n}`, this.o.fight || this.o.led ? FIGHTER_BIRTH : undefined),
      slot: n % TICK_SLOTS,
      account: null,
      realm: null,
      sessions: [],
      presence: null,
      body: null,
      clocks: [],
      failed: null,
      startedAt: null,
      relayMs: null,
      gsMs: null,
    };
    const way = accountWay(this.targets.accounts, {
      ip: bot.ip,
      key: loadKey,
      note: (route, status, ms) => noteCall(this.account, route, status, ms),
    });
    bot.fetch = way.fetch;
    bot.base = way.base;
    if (this.o.fight || this.o.led) armFighter(bot.entity);
    bot.saveText = (at) => saveOf(bot.entity, bot, this.o['save-kb'], at);
    // the welcome in the bot's own room, whatever layer it was seated in
    bot.relayWelcome = (room) => {
      if (bot.relayMs == null && String(room).split('?')[0] === bot.room) bot.relayMs = Date.now() - bot.startedAt;
    };
    return bot;
  }

  mine(from, to) {
    return this.bots.filter((b) => b.n >= from && b.n < to);
  }

  /** Bots `from`..`to` signed in and seated in the realm, their guests kept or made; their levels built. */
  async setUp(from, to) {
    const bots = this.mine(from, to);
    const out = { made: 0, reused: 0, failed: 0, why: {} };
    for (let i = 0; i < bots.length; i += this.o.setup) {
      await Promise.all(
        bots.slice(i, i + this.o.setup).map(async (b) => {
          try {
            out[(await this.setUpBot(b)) ? 'reused' : 'made'] += 1;
          } catch (e) {
            b.failed = String(e?.message ?? e).slice(0, 80);
            out.failed += 1;
            out.why[b.failed] = (out.why[b.failed] ?? 0) + 1;
          }
        }),
      );
    }
    // built now, not as a bot joins: a level costs its thread seconds, which a join would take from every other bot
    for (const b of bots) if (b.gs && !b.failed) await this.levelFor(b.room);
    return out;
  }

  /** One bot's sign-in and seat. True when its guest was kept from a run before. */
  async setUpBot(bot) {
    const rec = this.kept.get(bot.n);
    if (rec) {
      bot.account = { id: rec.id, secret: rec.secret, name: rec.name };
      Object.assign(bot, { id: rec.pid, secret: rec.psecret, acct: rec.acct, asecret: rec.asecret });
    } else {
      const made = await signUp(bot.fetch, bot.base, { onWindow: (until) => this.say({ window: until }) });
      if (!made?.secret) throw new Error(`no guest (${made?.error ?? 'offline'})`);
      bot.account = { id: made.id, secret: made.secret, name: made.name };
      if (bot.registered) {
        const io = { fetch: bot.fetch, base: bot.base, secret: made.secret };
        const r = await registerCall(io, bot.handle, PASSWORD, ACCEPTED);
        if (!r.ok) throw new Error(`not registered (${r.error})`);
        bot.account.name = bot.handle;
      }
    }
    bot.storage = botStorage({ [SESSION_KEY]: JSON.stringify(bot.account), [SERVICE_KEY]: bot.base });
    const io = realmIo({ fetch: bot.fetch, storage: bot.storage });
    // a kept character boots through its home, as a page boots it: the homes' door refuses a tab's join of it.
    // A run that bears its bots anew keeps the guest and makes it a character of this run's birth
    const born = this.o.reborn === 1 ? null : (rec?.realm ?? null);
    if (born && this.o.home === 1) {
      const home = await homeSessionOf({ io, id: born, relayUrl: this.targets.relay, WS: this.WS }).catch(() => null);
      if (home) {
        bot.realm = { id: born, session: home, io };
        bot.minter = accountTokenMinter({ fetch: bot.fetch, storage: bot.storage, character: () => bot.realm.id });
        return true;
      }
    }
    let seat = null;
    const joined = born && this.o.home !== 1 ? await realmJoin(io, born) : null;
    if (joined?.ok) {
      seat = { id: born, ...joined.data, fresh: false };
      await quietly(() => realmFetch(io, born));
    } else {
      const c = await realmCreate(io, bot.name, null);
      if (!c.ok) throw new Error(`no realm character (${c.error})`);
      seat = { ...c.data, fresh: true };
    }
    const rs = createRealmSession({
      io,
      id: seat.id,
      lease: seat.lease,
      seq: seat.seq ?? 0,
      gzip: seat.gzip === true,
      hidden: () => false,
      watchHidden: () => {},
    });
    bot.entity.characterId = seat.id; // the realm's id, as the page's boot sets it: a first save names its own character
    if (seat.fresh) {
      const first = await rs.checkpoint(bot.saveText(Date.now()));
      if (!first?.ok) throw new Error(`the first save did not land (${first?.error})`);
    }
    const session =
      this.o.home === 1 ? await homeSessionOf({ io, id: seat.id, relayUrl: this.targets.relay, WS: this.WS }) : rs;
    bot.realm = { id: seat.id, session, io };
    bot.minter = accountTokenMinter({ fetch: bot.fetch, storage: bot.storage, character: () => bot.realm.id });
    if (!rec || rec.realm !== seat.id) {
      const { id, secret, name } = bot.account;
      this.keep({ base: this.o.accounts, n: bot.n, id, secret, name, realm: seat.id, ...this.seatOf(bot) });
    }
    return !!rec;
  }

  seatOf(bot) {
    return { pid: bot.id, psecret: bot.secret, acct: bot.acct, asecret: bot.asecret };
  }

  levelFor(room) {
    if (!this.levels.has(room))
      this.levels.set(
        room,
        Promise.resolve(this.levelOf?.(room) ?? null).catch(() => null),
      );
    return this.levels.get(room);
  }

  /** Bots `from`..`to` join, bot n at `startAt` + (n - from) / `rate` s, so the threads together join `rate` a second. */
  async connect(from, to, startAt, rate) {
    console.warn = () => {};
    console.info = () => {};
    this.ticker ??= setInterval(() => this.tick(), TICK_MS);
    for (const b of this.mine(from, to)) {
      if (b.failed) continue;
      await sleep(startAt + ((b.n - from) / rate) * 1000 - Date.now());
      await this.join(b);
    }
    return true;
  }

  /** The bot's rooms, as the world host opens them; in a dungeon or a building, its body on the game server too. */
  async join(bot) {
    bot.startedAt = Date.now();
    const level = bot.gs ? await this.levelFor(bot.room) : null;
    const WS = this.botSockets(bot);
    const page = { wave: reconnectWave(), wire2: this.o.wire !== 1 };
    const common = { url: this.targets.relay, name: bot.account.name, look: LOOK, id: bot.id, secret: bot.secret };
    const presence = new OnlineSession({ ...common, mintToken: bot.minter, WebSocketImpl: WS.relay, ...page });
    if (level && (this.o.fight || this.o.feel)) {
      bot.fightBot = startFighter({
        rid: bot.id,
        rank: bot.fightRank ?? 0,
        of: bot.fightOf ?? 1,
        level,
        pos: () => bot.body?.motor.pos ?? null,
        sendHit: (data) => presence.sendHit(data),
        fight: this.o.fight === 1,
      });
    }
    // which bots lead foes for the server to hold: outdoors and in a building every fighter, in a dungeon one in
    // three, the rest of a dungeon's fighters keeping to its layout's foes
    const leads = ledOf(bot, this.o);
    // a body whose health the server counts keeps it as a page does: every blow off it, death and the rise
    if ((bot.field && !level) || (level && this.o.led)) bot.life = new BotLife({ entity: bot.entity });
    if (leads)
      bot.led = new LedBrain({ rid: bot.id, wild: bot.kind === 'country', entity: bot.entity, life: bot.life });
    if (bot.field && !level) {
      const at = fieldHome(bot, this.o);
      bot.body = startFieldBody({
        home: at.home,
        edge: at.edge,
        stats: statsOf(bot.entity),
        mover: bot.mover || !!at.edge,
        url: this.targets.gs,
        session: () => presence,
        WebSocketImpl: WS.gs,
        entity: bot.entity,
      });
      bot.room = bot.body.roomNow();
    }
    if (level) {
      bot.body = startBody({
        level,
        stats: statsOf(bot.entity),
        mover: bot.mover,
        url: this.targets.gs,
        session: () => presence,
        WebSocketImpl: WS.gs,
        k: bot.n,
        entity: this.o.led ? bot.entity : null,
      });
      if (bot.body && this.o.fight && !leads)
        bot.body.walker = new FightWalker({ level, motor: bot.body.motor, brain: bot.fightBot.brain });
    }
    presence.join(bot.room, this.poseOf(bot));
    if (!bot.gs) presence.setHalo(cellHaloFor(bot.px, bot.py));
    const hub = new OnlineSession({ ...common, presence: false, WebSocketImpl: WS.relay, ...page });
    hub.mintToken = bot.minter;
    hub.join(CHAT_WORLD_ROOM);
    hub.acct = bot.acct;
    hub.asecret = bot.asecret;
    hub.claim = true;
    const region = new OnlineSession({ ...common, presence: false, WebSocketImpl: WS.relay, ...page });
    region.mintToken = bot.minter;
    region.join(chatRegionRoom(bot.region) ?? chatRegionRoom(17));
    bot.presence = presence;
    bot.hub = hub;
    bot.sessions = [presence, hub, region];
    bot.lastStep = Date.now();
    bot.nextLine = Date.now() + Math.random() * this.o['chat-every'] * 1000;
    // a town's yards are read only by a player standing in its streets
    const inTown = bot.kind === 'town' || bot.kind === 'crowd';
    bot.clocks = accountClocks(bot, this.o).filter((c) => inTown || c.name !== 'yards');
  }

  /** The bot's own socket classes over the thread's: any socket a session opens, a retry or a halo, is known as its. */
  botSockets(bot) {
    const owner = this.ownerOf;
    const relay = class extends this.WS {
      constructor(url, protocols) {
        super(url, protocols);
        owner.set(this, bot);
      }
    };
    const gs = class extends this.GS {
      constructor(url, protocols) {
        super(url, protocols);
        this.onWelcome = (ms) => {
          bot.gsMs ??= ms;
        };
        bot.gsSock = this;
        if (bot.led)
          this.addEventListener('message', (e) => {
            if (typeof e.data === 'string' && !e.data.startsWith('{"t":"fix"')) bot.led.heard(JSON.parse(e.data));
          });
        else if (bot.life)
          this.addEventListener('message', (e) => {
            if (typeof e.data === 'string' && e.data.startsWith('{"t":"harm"')) bot.life.harm(JSON.parse(e.data));
          });
        if (!bot.fightBot) return;
        bot.fightBot.tap(this);
        this.addEventListener('message', (e) => {
          if (typeof e.data === 'string') bot.fightBot.heard(e.data);
        });
      }
      send(data) {
        bot.fightBot?.said(String(data));
        return super.send(data);
      }
    };
    return { relay, gs };
  }

  poseOf(bot) {
    if (!bot.body) return poseAt(bot, (Date.now() - this.mark.at) / 1000);
    if (bot.body.field) {
      const w = bot.body.wire();
      return { x: w[0], y: w[1], z: w[2], yaw: bot.body.walker.yaw, pitch: 0, mv: bot.body.walker.moving ? 1 : 0 };
    }
    const p = bot.body.motor.pos;
    return { x: p[0], y: p[1], z: p[2], yaw: bot.body.walker.yaw, pitch: 0, mv: bot.body.walker.moving ? 1 : 0 };
  }

  tick() {
    const slot = this.ticks++ % TICK_SLOTS;
    const now = Date.now();
    for (const b of this.bots) {
      if (b.slot !== slot || !b.presence) continue;
      if (b.body) {
        if (b.led && b.body.field) b.body.walker.goal = b.led.goal;
        b.body.walker.step((now - b.lastStep) / 1000);
        b.lastStep = now;
        // a bot that lies dead swings at nothing; a led fighter's brain steps its own life
        if (!b.led && !b.life?.step(now)) b.fightBot?.act(b.body.walker.jumpedAt ?? 0);
        b.led?.act(b.body.field ? b.body.walker.at : b.body.motor.pos, now, { send: (frame) => this.gsSend(b, frame) });
        if (b.body.field) this.cross(b);
      }
      b.presence.sendPose(this.poseOf(b));
      for (const s of b.sessions) s.tick();
      if (this.o['chat-every'] > 0 && now >= b.nextLine) {
        b.nextLine = now + this.o['chat-every'] * 1000 * (0.5 + Math.random());
        b.hub.sendChat(`the fleet says hello (${b.n})`);
      }
      if (b.registered && b.profState && utcDayOfMs(now) !== b.profDay) {
        b.profDay = utcDayOfMs(now);
        b.profState();
      }
      for (const c of b.clocks) {
        if (c.busy || now < c.next) continue;
        c.busy = true;
        c.next = now + c.every;
        Promise.resolve()
          .then(c.call)
          .catch(() => null)
          .finally(() => {
            c.busy = false;
          });
      }
    }
  }

  /** A frame of a bot's own on its game-server socket; false while the socket is not open. */
  gsSend(bot, frame) {
    const s = bot.gsSock;
    if (!s || s.readyState !== 1) return false;
    s.send(JSON.stringify(frame));
    return true;
  }

  /** A body of the open world that walked into another cell: its presence joins that cell, as the world host joins
   *  it, and the shadow host follows the session to the cell's room on the game server. */
  cross(bot) {
    const room = bot.body.roomNow();
    if (room === bot.room) return;
    bot.room = room;
    bot.crossings = (bot.crossings ?? 0) + 1;
    Object.assign(bot, pixelOfWire(bot.body.wire()));
    bot.presence.join(room, this.poseOf(bot));
    bot.presence.setHalo(cellHaloFor(bot.px, bot.py));
  }

  /** How bots `from`..`to` stand: started, welcomed on the relay, and on the game server of those that go there. */
  progress(from, to) {
    const bots = this.mine(from, to).filter((b) => !b.failed);
    return {
      want: bots.length,
      started: bots.filter((b) => b.startedAt != null).length,
      relayIn: bots.filter((b) => b.relayMs != null).length,
      gsWant: bots.filter((b) => b.body).length,
      gsIn: bots.filter((b) => b.gsMs != null).length,
    };
  }

  /** A step begins: what the bots hear and the service answers, from nought. */
  window() {
    const r = this.relay;
    for (const k of ['opened', 'synthetic', 'inFrames', 'inBytes', 'outFrames', 'outBytes']) r[k] = 0;
    for (const k of ['inByType', 'saidByType', 'outByType', 'closes', 'refusals']) r[k] = {};
    r.refusedAt.length = 0;
    resetGsTally(this.gs);
    this.account.clear();
    return true;
  }

  /** The step's bots are in: the poses, the thread's CPU and its loop's delay, from nought. */
  hold() {
    this.relay.poseMs.list.length = 0;
    this.poseSeen = 0;
    this.loop.reset();
    for (const b of this.bots) b.fightBot?.reset();
    for (const b of this.bots) {
      if (b.led) resetLed(b.led);
      b.life?.reset();
      b.crossings = 0;
    }
    this.mark = { ...this.mark, cpu: process.threadCpuUsage(), heldAt: Date.now() };
    return true;
  }

  /** The step's figures: each new bot's joins, who is still in, the tallies and what the thread cost. */
  report(from, to) {
    const all = this.bots.filter((b) => b.startedAt != null);
    const used = process.threadCpuUsage(this.mark.cpu);
    const wallMs = Math.max(1, Date.now() - this.mark.heldAt);
    const r = this.relay;
    return {
      bots: all.length,
      joins: this.mine(from, to).map((b) => ({ gs: !!b.gs, relayMs: b.relayMs, gsMs: b.gsMs, failed: b.failed })),
      held: all.filter((b) => b.presence?.welcomed).length,
      layered: all.filter((b) => b.presence?.welcomed && b.presence.layer > 0).length,
      gsHeld: all.filter((b) => b.body?.host?.open).length,
      gsWant: all.filter((b) => b.body).length,
      relay: { ...r, onWelcome: null, refusedAt: [], poseMs: r.poseMs.list, poseSeen: this.poseSeen },
      account: [...this.account],
      gs: { ...this.gs },
      cpu: (used.user + used.system) / 1000 / wallMs,
      loopP99Ms: this.loop.percentile(99) / 1e6,
      loopMaxMs: this.loop.max / 1e6,
      feel: this.o.feel ? feelOfFighters(this.bots.filter((b) => b.fightBot).map((b) => b.fightBot)) : null,
      life: this.o.led || this.o.cells ? lifeFigures(this.bots.filter((b) => b.life).map((b) => b.life)) : null,
      led:
        this.o.led || this.o.cells
          ? {
              ...ledFigures(this.bots.filter((b) => b.led).map((b) => b.led)),
              field: all.filter((b) => b.body?.field).length,
              crossings: all.reduce((s, b) => s + (b.crossings ?? 0), 0),
            }
          : null,
    };
  }

  /** The run ends: every session left, every clock stopped, every seat in the realm let go. */
  async finish() {
    clearInterval(this.ticker);
    for (const b of this.bots) {
      for (const s of b.sessions) quietly(() => s.leave());
      b.fightBot?.close();
      b.heartbeat?.stop();
      b.stopBeat?.();
    }
    const seated = this.bots.filter((b) => b.realm);
    for (let i = 0; i < seated.length; i += this.o.setup)
      await Promise.all(
        seated
          .slice(i, i + this.o.setup)
          .map((b) =>
            quietly(() =>
              b.realm.session.home
                ? b.realm.session.leave()
                : realmLeave(b.realm.io, b.realm.id, b.realm.session.lease),
            ),
          ),
      );
    return true;
  }
}

// a fleet's worker thread answers the main thread's questions as they come
if (!isMainThread && workerData?.role === 'fleet-bots') {
  const thread = new BotThread({
    ...workerData,
    say: (said) => parentPort.postMessage({ said }),
    keep: (guest) => parentPort.postMessage({ guest }),
  });
  parentPort.on('message', async (m) => {
    try {
      parentPort.postMessage({ id: m.id, r: await thread[m.t](...(m.args ?? [])) });
    } catch (e) {
      parentPort.postMessage({ id: m.id, error: String(e?.stack ?? e) });
    }
  });
}

/** A thread of bots, asked by message. `heard(m)` hears what it says unasked: a guest to keep, a wait to report. */
function botWorker(data, heard) {
  const w = new Worker(new URL(import.meta.url), { workerData: { role: 'fleet-bots', ...data } });
  let seq = 0;
  const waiting = new Map();
  w.on('message', (m) => {
    if (m.id == null) return heard(m);
    const f = waiting.get(m.id);
    waiting.delete(m.id);
    if (m.error) f?.reject(new Error(m.error));
    else f?.resolve(m.r);
    return undefined;
  });
  w.on('error', (e) => {
    for (const f of waiting.values()) f.reject(e);
    waiting.clear();
  });
  const ask = (t, ...args) =>
    new Promise((resolve, reject) => {
      const id = ++seq;
      waiting.set(id, { resolve, reject });
      w.postMessage({ id, t, args });
    });
  return { ask, stop: () => w.terminate() };
}

// ═══ THE SERVERS' OWN CPU, WHERE THE STACK IS ON THIS BOX ═══════════════════════════════════════════════════════════

/** CPU seconds used by `pid` and every process under it, read from /proc; null off Linux. */
export function treeCpuSeconds(pid, proc = '/proc') {
  if (!pid || !existsSync(proc)) return null;
  const stats = new Map();
  for (const d of readdirSync(proc)) {
    if (!/^\d+$/.test(d)) continue;
    try {
      const s = readFileSync(join(proc, d, 'stat'), 'utf8');
      const f = s.slice(s.lastIndexOf(')') + 2).split(' ');
      stats.set(Number(d), { ppid: Number(f[1]), ticks: Number(f[11]) + Number(f[12]) });
    } catch {
      /* gone */
    }
  }
  const under = new Set([pid]);
  for (let grew = true; grew;) {
    grew = false;
    for (const [p, s] of stats)
      if (!under.has(p) && under.has(s.ppid)) {
        under.add(p);
        grew = true;
      }
  }
  let ticks = 0;
  for (const p of under) ticks += stats.get(p)?.ticks ?? 0;
  return ticks / 100;
}

// ═══ THE RUN ═══════════════════════════════════════════════════════════════════════════════════════════════════════

/** A game server beside the local stack, believing its tokens, on loopback only. Resolves once it listens. */
async function standGameServer({ port, publicKey, accountPort, arena2, lines }) {
  const p = spawn(
    process.execPath,
    [
      '--import',
      pathToFileURL(join(ROOT, 'tools/lib/loopbackOnly.mjs')).href,
      join(ROOT, 'game-server/src/gameServer.js'),
    ],
    devSpawnOptions({
      cwd: ROOT,
      env: {
        ...process.env,
        IDENTITY_PUBLIC_KEY: publicKey,
        GS_PORT: String(port),
        ARENA2_PATH: arena2,
        GS_ACCOUNT_URL: `http://127.0.0.1:${accountPort}`,
      },
      stdio: ['ignore', 'pipe', 'pipe'],
    }),
  );
  let log = '';
  const hear = (d) => {
    log = (log + d).slice(-20_000);
    for (const line of String(d).split('\n')) {
      if (/^rooms \d+ ticks/.test(line)) lines.push([Date.now(), line]);
      if (/^(rooms|worker \d+) feel:|blows landed/.test(line)) lines.feel?.push([Date.now(), line]);
    }
  };
  p.stdout.on('data', hear);
  p.stderr.on('data', hear);
  for (let i = 0; i < 600 && !/listening on/.test(log); i++) {
    if (p.exitCode != null) break;
    await sleep(100);
  }
  if (!/listening on/.test(log)) {
    try {
      killTree(p.pid, 'SIGKILL');
    } catch {
      /* gone */
    }
    throw new Error(`the game server did not start:\n${log.slice(-2000)}`);
  }
  return p;
}

const say = (text) => console.log(text);
const clock = (ms) => new Date(ms).toISOString().slice(11, 19);

async function main(o) {
  const arena2 = process.env.ARENA2_PATH;
  if (!arena2) throw new Error('ARENA2_PATH names the game files: the places and the levels come from them');
  const total = o.ramp[o.ramp.length - 1];
  say(`== the places for ${total} bots, from the game files`);
  const places = fleetPlacesFor(arena2, total);
  if (o.dungeons)
    places.dungeons = o.dungeons
      .split(',')
      .map((room) => places.dungeons.find((p) => p.room === room) ?? { room, px: null, py: null, region: null });
  const plan = planFleet(total, places, {
    shares: o.roomShares,
    crowds: o.crowds < 0 ? null : o.crowds,
    crowdSize: o['crowd-size'],
  });
  // each room's bots in turn, so a fighter owns the foes whose number falls to it and no two swing at one foe
  const ranked = new Map();
  for (const b of plan) {
    if (!b.gs) continue;
    b.fightRank = ranked.get(b.room) ?? 0;
    ranked.set(b.room, b.fightRank + 1);
  }
  for (const b of plan) if (b.gs) b.fightOf = ranked.get(b.room);
  // a bot of a town or the open country with a seat in its cell on the game server, as a page has one there
  if (o.cells) for (const b of plan) if (!b.gs) b.field = true;
  // a fleet on two machines: each builds the whole plan and plays its own part of it
  const mine = plan.filter((b) => inPart(o.partOf, b.n));
  const own = (to) => mine.reduce((s, b) => s + (b.n < to ? 1 : 0), 0);
  const threads = o.threads || autoThreads(mine);
  const lists = threadsFor(mine, threads);
  const kinds = {};
  for (const b of plan) kinds[b.kind] = (kinds[b.kind] ?? 0) + 1;
  const rooms = new Set(plan.map((b) => b.room)).size;
  say(
    `== ${total} bots in ${rooms} rooms (${Object.entries(kinds)
      .map(([k, n]) => `${k} ${n}`)
      .join(', ')}), ${o.partOf ? `this part ${mine.length} of them, ` : ''}${threads} threads`,
  );
  const clockOf =
    o.sync > 0
      ? syncSchedule(o.ramp, {
          at: o.sync,
          rate: o.rate,
          welcomeWait: o['welcome-wait'],
          hold: o.hold,
          gap: o['sync-gap'],
        })
      : null;

  const out = { knobs: { ...o, ramp: undefined, roomShares: undefined }, started: new Date().toISOString(), steps: [] };
  const state = o.remote ? null : mkdtempSync(join(tmpdir(), 'dfo-fleet-'));
  const gsLines = [];
  gsLines.feel = [];
  let gsProc = null;
  let svc = null;
  let workers = [];
  const cleanUp = () => {
    for (const w of workers) w.stop();
    workers = [];
    try {
      if (gsProc) killTree(gsProc.pid, 'SIGKILL');
    } catch {
      /* gone */
    }
    gsProc = null;
    stopAll();
    if (!state || o.keep) return;
    try {
      rmSync(state, { recursive: true, force: true, maxRetries: 20, retryDelay: 250 });
    } catch {
      // Windows holds a killed workerd's files a while longer
      console.log(`== the state could not be removed: ${state}`);
    }
  };
  const onSignal = () => {
    cleanUp();
    process.exit(130);
  };
  process.on('SIGINT', onSignal);
  process.on('SIGTERM', onSignal);
  try {
    let targets = { accounts: o.accounts, relay: o.relay, gs: o.gs };
    if (!o.remote) {
      svc = await standServices(o, state);
      gsProc = await standGameServer({
        port: o.port + 2,
        publicKey: svc.identityPublicKey,
        accountPort: svc.accountPort,
        arena2,
        lines: gsLines,
      });
      targets = {
        accounts: `http://127.0.0.1:${svc.accountPort}`,
        relay: `ws://127.0.0.1:${svc.relayPort}`,
        gs: `ws://127.0.0.1:${o.port + 2}`,
      };
      say(`== a local stack: ${targets.accounts}, ${targets.relay}, ${targets.gs}`);
    }
    const oo = { ...o, accounts: targets.accounts };
    const kept = o.guests && existsSync(o.guests) ? guestsOf(readFileSync(o.guests, 'utf8'), o.accounts) : new Map();
    if (o.guests) {
      mkdirSync(dirname(o.guests), { recursive: true, mode: 0o700 });
      say(`== guests kept in ${o.guests}: ${kept.size} there`);
    }
    const runTag = Math.random().toString(36).slice(2, 6);
    const windows = new Set();
    const heard = (m) => {
      if (m.guest && o.guests) appendFileSync(o.guests, guestLine(m.guest), { mode: 0o600 });
      if (m.said?.window && !windows.has(Math.floor(m.said.window / 60_000))) {
        windows.add(Math.floor(m.said.window / 60_000));
        say(`   the address has made its sign-ups for this window: the rest wait until ${clock(m.said.window)} UTC`);
      }
    };
    workers = lists.map((bots) =>
      botWorker(
        {
          plan: bots.map((n) => plan[n]),
          o: oo,
          targets,
          kept: bots.map((n) => kept.get(n)).filter(Boolean),
          runTag,
          loadKey: process.env.DFO_LOAD_KEY ?? '',
          arena2,
        },
        heard,
      ),
    );
    const all = (t, ...args) => Promise.all(workers.map((w) => w.ask(t, ...args)));

    if (o['make-only']) {
      say(`== making the guests for ${total} bots`);
      const made = await all('setUp', 0, total);
      const sum = made.reduce(
        (s, m) => ({ made: s.made + m.made, reused: s.reused + m.reused, failed: s.failed + m.failed }),
        {
          made: 0,
          reused: 0,
          failed: 0,
        },
      );
      say(`== ${sum.made} made, ${sum.reused} kept from before, ${sum.failed} failed`);
      for (const m of made) for (const [why, n] of Object.entries(m.why)) say(`   ${n}: ${why}`);
      await all('finish');
      return out;
    }

    const rows = [];
    let from = 0;
    for (const [k, step] of o.ramp.entries()) {
      say(`== step ${step}: setting up bots ${from} to ${step - 1}`);
      const set = await all('setUp', from, step);
      await all('window');
      // on a shared clock the step joins at its second, or at once and said late if its bots were not ready
      const due = clockOf?.[k] ?? null;
      const late = due ? Math.max(0, Date.now() + 1000 - due.joinAt) : 0;
      const startAt = due ? due.joinAt + late : Date.now() + 1000;
      if (late > 0)
        say(`== step ${step}: LATE by ${Math.round(late / 1000)} s: its bots were not set up by the clock's second`);
      say(
        `== step ${step}: ${own(step) - own(from)} bots join at ${o.rate} a second${due ? `, from ${clock(startAt)} UTC` : ''}`,
      );
      await all('connect', from, step, startAt, o.rate);
      // a part's last bot may join before the whole step's last: the clock's play begins when every part's has
      const waitUntil = due ? due.holdAt + late : Date.now() + o['welcome-wait'] * 1000;
      for (;;) {
        const p = (await all('progress', from, step)).reduce((s, x) => addCounts(s, x), {});
        if ((!due && p.relayIn >= p.want && p.gsIn >= p.gsWant) || Date.now() >= waitUntil) break;
        await sleep(Math.min(1000, Math.max(1, waitUntil - Date.now())));
      }
      say(`== step ${step}: playing ${o.hold} s`);
      await all('hold');
      const box0 = cpus();
      const proc0 = process.cpuUsage();
      const servers0 = svc ? serversCpu(svc, gsProc) : null;
      const heldAt = Date.now();
      await sleep(o.hold * 1000);
      const reports = await all('report', from, step);
      const wallS = (Date.now() - heldAt) / 1000;
      const used = process.cpuUsage(proc0);
      const merged = mergeFleets(reports);
      const gs = reports.reduce(
        (s, r) => ({
          batches: s.batches + r.gs.batches,
          fixes: s.fixes + r.gs.fixes,
          flags: addCounts(s.flags, r.gs.flags),
          closes: addCounts(s.closes, r.gs.closes),
        }),
        { batches: 0, fixes: 0, flags: {}, closes: {} },
      );
      const row = stepRow({
        step,
        bots: own(step),
        fresh: own(step) - own(from),
        joins: reports.flatMap((r) => r.joins.filter((j) => !j.failed)),
        relay: merged.relay,
        poseSeen: merged.poseSeen,
        gs,
        account: merged.account,
        threads: reports,
        box: boxBusy(box0, cpus()),
        process: (used.user + used.system) / 1e6 / wallS,
        gsLog: gsLines.filter(([at]) => at >= heldAt).map(([, line]) => line),
      });
      row.setup = set.reduce(
        (s, m) => ({
          made: s.made + m.made,
          reused: s.reused + m.reused,
          failed: s.failed + m.failed,
          why: addCounts(s.why, m.why),
        }),
        { made: 0, reused: 0, failed: 0, why: {} },
      );
      row.gs.held = reports.reduce((s, r) => s + r.gsHeld, 0);
      row.gs.want = reports.reduce((s, r) => s + r.gsWant, 0);
      if (servers0) {
        const servers1 = serversCpu(svc, gsProc);
        row.servers = Object.fromEntries(
          Object.entries(servers1).map(([k, v]) => [
            k,
            v == null || servers0[k] == null ? null : (v - servers0[k]) / wallS,
          ]),
        );
      }
      // when the step played, on this machine's clock: a host's own figures are cut to it (tools/loadReport.mjs)
      row.played = { from: heldAt, to: Math.round(heldAt + wallS * 1000) };
      // the whole fleet's bots at this step, of which this run played `bots`, and how late its joins began
      row.whole = step;
      if (o.partOf) row.part = o.part;
      if (due) row.late = Math.round(late / 1000);
      if (o.led || o.cells) {
        row.led = mergeLed(reports.map((r) => r.led));
        say(`  ${ledLine(row.led)}`);
        row.life = mergeLife(reports.map((r) => r.life));
        say(`  ${lifeLine(row.life)}`);
      }
      if (o.feel) {
        row.feel = mergeFeel(reports.map((r) => r.feel));
        row.feel.gsLines = gsLines.feel
          .filter(([at, line]) => at >= heldAt && / feel:/.test(line))
          .map(([, line]) => line);
        say(`  ${feelLine(row.feel)}`);
      }
      rows.push(row);
      out.steps = rows;
      for (const line of fleetTable(rows)) say(line);
      for (const r of rows)
        if (r.servers) say(`  ${r.bots}: the servers' cores ${serversText(r.servers)}; ${r.gs.log.at(-1) ?? ''}`);
      if (o.json) writeFileSync(o.json, JSON.stringify(out, null, 2));
      from = step;
    }
    await all('finish');
    if (o.feel && gsProc) {
      await sleep(2000);
      out.leaves = gsLines.feel.map(([, line]) => line).filter((line) => /blows landed/.test(line));
      for (const line of out.leaves) say(`  ${line}`);
      if (o.json) writeFileSync(o.json, JSON.stringify(out, null, 2));
    }
  } finally {
    cleanUp();
  }
  return out;
}

function serversCpu(svc, gsProc) {
  return {
    accounts: treeCpuSeconds(svc.account?.pid),
    relay: treeCpuSeconds(svc.relay?.pid),
    gs: treeCpuSeconds(gsProc?.pid),
  };
}

const serversText = (s) =>
  Object.entries(s)
    .map(([k, v]) => `${k} ${v == null ? '-' : v.toFixed(2)}`)
    .join(', ');

if (isMainThread && isMain(import.meta.url)) {
  let o;
  try {
    o = parseFleetArgs(process.argv.slice(2));
  } catch (e) {
    console.error(String(e?.message ?? e));
    process.exit(2);
  }
  if (o.help) {
    console.log('node tools/loadFleet.mjs [--knob value]...   (ARENA2_PATH names the game files)\n');
    for (const [k, [v, what]] of Object.entries(FLEET_KNOBS))
      console.log(`  --${k.padEnd(13)} ${JSON.stringify(v).padEnd(20)} ${what}`);
    process.exit(0);
  }
  main(o).then(
    () => process.exit(0),
    (e) => {
      console.error(`\nthe fleet run failed: ${e?.stack ?? e}`);
      stopAll();
      process.exit(1);
    },
  );
}
