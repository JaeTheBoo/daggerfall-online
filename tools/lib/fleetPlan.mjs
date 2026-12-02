// What a bot fleet does at scale, worked out before a bot connects: the room each bot stands in, the threads the bots
// run on, the steps of the ramp, the guests a run keeps for the next, and the figures each step reports. Pure, so the
// law is held without a toolchain; tools/loadFleet.mjs runs it.
import { SOCKETS_MAX, worldRoom } from '../../src/net/wire.js';
import { LOGIN_WINDOW_S } from '../../server-account/src/accounts.js';
import { percentile } from '../loadHarness.mjs';

/** The share of a fleet in each kind of room: towns and the open country on the relay, dungeons and buildings on the game server too. */
export const ROOM_SHARES = Object.freeze({ town: 0.5, country: 0.2, dungeon: 0.18, interior: 0.12 });
/** Bots a room of each kind holds once every bot is in: a town is busy, a cell of open country nearly empty. */
export const ROOM_DENSITY = Object.freeze({ town: 20, country: 2, dungeon: 6, interior: 3 });
/** A crowd is past one layer: the relay seats SOCKETS_MAX in a place and opens a copy of it for the rest. */
export const CROWD_SIZE = SOCKETS_MAX + 44;
/** One crowd for each this many bots in the fleet. */
export const CROWD_EVERY = 1000;
/** The kinds of room a bot also takes to the game server. */
export const GS_KINDS = Object.freeze(['dungeon', 'interior']);
/** What one bot costs its thread, by where it stands: a body replayed 60 times a second, a crowd's poses, a quiet cell. */
export const BOT_COST = Object.freeze({ gs: 3, crowd: 2, cell: 1, field: 2 });
/** A thread past this share of a core, or this event-loop delay, may be what a step measured. */
export const SATURATED_CPU = 0.85;
export const SATURATED_LOOP_MS = 100;

const KINDS = Object.freeze(['crowd', 'town', 'country', 'dungeon', 'interior']);

/**
 * Each bot's room, bot `n` at index `n`. The kinds are dealt in a smooth round, so the first `k` bots - a step of the
 * ramp - hold the shares, and a kind's bots go round its rooms in turn, so every room fills as the ramp climbs. Crowds
 * are the largest towns, and their bots come out of the towns' share. `places` lists `towns`, `country`, `dungeons`
 * and `interiors`, each `{ px, py, mapId, region }` and a game-server place its `room` too.
 */
export function planFleet(
  total,
  places,
  { shares = ROOM_SHARES, density = ROOM_DENSITY, crowds = null, crowdSize = CROWD_SIZE } = {},
) {
  const towns = places.towns ?? [];
  const crowdCount = Math.min(towns.length, Math.max(0, crowds ?? Math.floor(total / CROWD_EVERY)));
  const lists = {
    crowd: towns.slice(0, crowdCount),
    town: towns.slice(crowdCount),
    country: places.country ?? [],
    dungeon: places.dungeons ?? [],
    interior: places.interiors ?? [],
  };
  const crowdShare = Math.min(shares.town ?? 0, (crowdCount * crowdSize) / total);
  const want = {
    crowd: crowdShare,
    town: (shares.town ?? 0) - crowdShare,
    country: shares.country ?? 0,
    dungeon: shares.dungeon ?? 0,
    interior: shares.interior ?? 0,
  };
  // a kind with nowhere to stand gives its share to the towns, or to the open country when there are none
  for (const k of KINDS) {
    if (lists[k].length || !want[k]) continue;
    const to = lists.town.length ? 'town' : 'country';
    if (to !== k && lists[to].length) want[to] += want[k];
    want[k] = 0;
  }
  const sum = KINDS.reduce((s, k) => s + want[k], 0);
  if (!(sum > 0)) throw new Error('the fleet has no room to stand in');
  for (const k of KINDS) want[k] /= sum;
  const rooms = {};
  for (const k of KINDS) {
    const n = Math.ceil(want[k] * total);
    rooms[k] = k === 'crowd' ? lists.crowd : lists[k].slice(0, Math.max(1, Math.ceil(n / density[k])));
  }
  const dealt = Object.fromEntries(KINDS.map((k) => [k, 0]));
  const plan = [];
  for (let n = 0; n < total; n++) {
    let kind = null;
    let owed = -Infinity;
    for (const k of KINDS) {
      if (!want[k] || !rooms[k].length) continue;
      const d = want[k] * (n + 1) - dealt[k];
      if (d > owed) {
        owed = d;
        kind = k;
      }
    }
    const place = rooms[kind][dealt[kind] % rooms[kind].length];
    dealt[kind] += 1;
    const gs = GS_KINDS.includes(kind);
    plan.push({
      n,
      kind,
      room: gs ? place.room : worldRoom(place.px, place.py),
      px: place.px,
      py: place.py,
      mapId: kind === 'dungeon' ? null : (place.mapId ?? null),
      region: place.region ?? null,
      gs,
    });
  }
  return plan;
}

/** What a bot of the plan costs its thread (BOT_COST). A bot of the open world with a seat in its cell on the game
 *  server (`field`) runs a body there, lighter than a dungeon's: flat ground, and no walls to meet. */
export const costOf = (bot) =>
  bot.gs ? BOT_COST.gs : bot.kind === 'crowd' ? BOT_COST.crowd : bot.field ? BOT_COST.field : BOT_COST.cell;

/**
 * The plan's bots dealt to `threads` threads, as lists of bot numbers. A game-server room goes whole to one thread, so
 * its level is built once there; every other bot goes to the thread that costs least so far.
 */
export function threadsFor(plan, threads) {
  const out = Array.from({ length: threads }, () => ({ cost: 0, bots: [] }));
  const least = () => out.reduce((a, b) => (b.cost < a.cost ? b : a));
  const gsRooms = new Map();
  for (const b of plan) if (b.gs) gsRooms.set(b.room, [...(gsRooms.get(b.room) ?? []), b]);
  for (const bots of [...gsRooms.values()].sort((a, b) => b.length - a.length)) {
    const t = least();
    for (const b of bots) {
      t.bots.push(b.n);
      t.cost += costOf(b);
    }
  }
  for (const b of plan) {
    if (b.gs) continue;
    const t = least();
    t.bots.push(b.n);
    t.cost += costOf(b);
  }
  return out.map((t) => t.bots.sort((a, b) => a - b));
}

/**
 * `--part 0/5` or `1,2,3,4/5`: the bots one run plays of the whole plan, a fleet's part on one of several machines.
 * Null is the whole fleet. The lots are dealt by a shuffle of a bot's number (inPart), so each part has the plan's
 * own mix of places and roles: a bot's role goes by its number's remainder, and a plain remainder would skew it.
 */
export function partOf(spec) {
  if (!spec) return null;
  const m = /^(\d+(?:,\d+)*)\/(\d+)$/.exec(String(spec));
  const mod = Number(m?.[2]);
  const set = new Set((m?.[1] ?? '').split(',').map(Number));
  if (!m || !(mod >= 2) || set.size >= mod || [...set].some((r) => r >= mod))
    throw new Error(`--part takes lots of a count, as 0/5 or 1,2,3,4/5 - not ${spec}`);
  return { mod, set };
}

/** Whether bot `n` falls to `part`: its number shuffled, then its remainder. Every bot falls to the whole fleet. */
export const inPart = (part, n) => !part || part.set.has(((Math.imul(n + 1, 0x9e3779b1) >>> 16) & 0xffff) % part.mod);

/**
 * A ramp on a wall clock, for a fleet run in parts: every part joins, plays and reports each step at the same
 * moments, whatever each took to set its bots up. A step's joins take its new bots over the rate, its welcomes a
 * fixed wait and its play the hold; the next step's joins begin `gap` seconds after. Times are milliseconds.
 */
export function syncSchedule(ramp, { at, rate, welcomeWait, hold, gap }) {
  const out = [];
  let joinAt = at * 1000;
  let from = 0;
  for (const step of ramp) {
    const holdAt = joinAt + ((step - from) / rate + welcomeWait) * 1000;
    const endAt = holdAt + hold * 1000;
    out.push({ step, joinAt, holdAt, endAt });
    joinAt = endAt + gap * 1000;
    from = step;
  }
  return out;
}

/** The ramp's steps, `100,500,1000,2000`: whole numbers, each past the one before. */
export function rampOf(spec) {
  const steps = String(spec)
    .split(',')
    .map((s) => Number(s.trim()));
  if (!steps.length || steps.some((n, i) => !Number.isSafeInteger(n) || n < 1 || (i > 0 && n <= steps[i - 1])))
    throw new Error(`--steps takes rising whole numbers, as 100,500,1000,2000 - not ${spec}`);
  return steps;
}

// ═══ THE GUESTS A RUN KEEPS ═════════════════════════════════════════════════════════════════════════════════════════

/** One kept guest, a line: the service it belongs to, the bot's number, and what the bot signs in and plays with. */
export const guestLine = (rec) => `${JSON.stringify(rec)}\n`;

/** The guests kept for service `base`, by bot number. A later line for a bot stands over an earlier one. */
export function guestsOf(text, base) {
  const out = new Map();
  for (const line of String(text ?? '').split('\n')) {
    if (!line.trim()) continue;
    let rec = null;
    try {
      rec = JSON.parse(line);
    } catch {
      continue;
    }
    if (rec?.base === base && Number.isSafeInteger(rec.n) && typeof rec.secret === 'string') out.set(rec.n, rec);
  }
  return out;
}

/** When the account service's per-address window next turns, ms: it counts sign-ups in fixed windows from the epoch. */
export const nextWindowMs = (nowMs, windowS = LOGIN_WINDOW_S) =>
  (Math.floor(nowMs / 1000 / windowS) + 1) * windowS * 1000;

// ═══ WHAT A STEP REPORTS ════════════════════════════════════════════════════════════════════════════════════════════

/** The share of every core busy between two readings of os.cpus(), or null when no time passed. */
export function boxBusy(before, after) {
  let busy = 0;
  let all = 0;
  for (let i = 0; i < Math.min(before.length, after.length); i++) {
    const d = (k) => (after[i].times[k] ?? 0) - (before[i].times[k] ?? 0);
    const sum = d('user') + d('nice') + d('sys') + d('idle') + d('irq');
    busy += sum - d('idle');
    all += sum;
  }
  return all > 0 ? busy / all : null;
}

/** A tally of counts by key, summed into `into`. */
export function addCounts(into, from) {
  for (const [k, v] of Object.entries(from ?? {})) into[k] = (into[k] ?? 0) + v;
  return into;
}

/** Statuses that are an answer: 2xx and 304. */
const fine = (status) => /^(?:2\d\d|304)$/.test(String(status));
/** Statuses that are a failure: a bound (429), the service's own (5xx) and none at all. The rest of 4xx is the
 *  service's word to its caller, as a guest is told it needs an account. */
const failed = (status) => /^(?:429|5\d\d)/.test(String(status)) || !/^\d/.test(String(status));

/** The account calls out of the merged tally's routes: how many, and the failures and refusals by route and status. */
export function accountCalls(byRoute) {
  const out = { calls: 0, errors: {}, refusals: {} };
  for (const [route, row] of byRoute) {
    out.calls += row.n;
    for (const [status, n] of Object.entries(row.statuses)) {
      if (fine(status)) continue;
      const into = failed(status) ? out.errors : out.refusals;
      into[route] ??= {};
      into[route][status] = n;
    }
  }
  return out;
}

/**
 * One step's row, from its threads' reports merged: who got in and how fast, what the relay and the game server said,
 * and what the bots cost their box. `threads` is each thread's own CPU and loop delay.
 */
export function stepRow({
  step,
  bots,
  fresh,
  joins,
  relay,
  poseSeen,
  gs,
  account,
  threads,
  box,
  process: proc,
  gsLog,
}) {
  const relayIn = joins.filter((j) => j.relayMs != null);
  const gsJoins = joins.filter((j) => j.gs);
  const gsIn = gsJoins.filter((j) => j.gsMs != null);
  const cpu = threads.map((t) => t.cpu);
  const loopP99 = Math.max(0, ...threads.map((t) => t.loopP99Ms ?? 0));
  const loopMax = Math.max(0, ...threads.map((t) => t.loopMaxMs ?? 0));
  const threadMax = Math.max(0, ...cpu);
  const flags = Object.values(gs.flags).reduce((s, n) => s + n, 0);
  return {
    step,
    bots,
    fresh,
    relay: {
      welcomed: relayIn.length,
      of: joins.length,
      p50: percentile(
        relayIn.map((j) => j.relayMs),
        0.5,
      ),
      p99: percentile(
        relayIn.map((j) => j.relayMs),
        0.99,
      ),
      held: threads.reduce((s, t) => s + (t.held ?? 0), 0),
      layered: threads.reduce((s, t) => s + (t.layered ?? 0), 0),
      closes: relay.closes,
      refusals: relay.refusals,
    },
    gs: {
      welcomed: gsIn.length,
      of: gsJoins.length,
      p50: percentile(
        gsIn.map((j) => j.gsMs),
        0.5,
      ),
      p99: percentile(
        gsIn.map((j) => j.gsMs),
        0.99,
      ),
      batches: gs.batches,
      flags,
      flagsByWhy: gs.flags,
      fixes: gs.fixes,
      closes: gs.closes,
      log: gsLog ?? null,
    },
    pose: { p50: percentile(relay.poseMs, 0.5), p99: percentile(relay.poseMs, 0.99), heard: poseSeen },
    account: accountCalls(account.byRoute),
    cpu: {
      threads: cpu,
      threadMax,
      threadMean: cpu.length ? cpu.reduce((s, v) => s + v, 0) / cpu.length : null,
      process: proc,
      box,
      loopP99Ms: loopP99,
      loopMaxMs: loopMax,
      saturated: threadMax > SATURATED_CPU || loopP99 > SATURATED_LOOP_MS,
    },
  };
}

const pct = (v) => (v == null ? '-' : `${Math.round(v * 100)}%`);
const ms = (v) => (v == null ? '-' : String(Math.round(v)));
const sumOf = (o) => Object.values(o ?? {}).reduce((s, n) => s + n, 0);
const countsText = (o) =>
  Object.entries(o ?? {})
    .map(([k, v]) => `${k}:${v}`)
    .join(' ') || '-';
const byRouteText = (o) => countsText(Object.fromEntries(Object.entries(o).map(([k, v]) => [k, countsText(v)])));

/** The steps as a short table for a person: one line a step, the closes and errors spelled out under it. */
export function fleetTable(rows) {
  const head = [
    'bots',
    'relay in',
    'ms p50/p99',
    'gs in',
    'ms p50/p99',
    'pose p50/p99',
    'flags',
    'fixes',
    'errors',
    'bot cpu',
    'loop p99',
    'box',
  ];
  const lines = [head.map((h, i) => (i ? h.padStart(13) : h.padStart(6))).join('')];
  for (const r of rows) {
    const errs = Object.values(r.account.errors).reduce((s, v) => s + sumOf(v), 0);
    const cells = [
      `${r.relay.welcomed}/${r.relay.of}`,
      `${ms(r.relay.p50)}/${ms(r.relay.p99)}`,
      `${r.gs.welcomed}/${r.gs.of}`,
      `${ms(r.gs.p50)}/${ms(r.gs.p99)}`,
      `${ms(r.pose.p50)}/${ms(r.pose.p99)}`,
      String(r.gs.flags),
      String(r.gs.fixes),
      String(errs),
      pct(r.cpu.threadMax),
      `${ms(r.cpu.loopP99Ms)} ms`,
      pct(r.cpu.box),
    ];
    lines.push(String(r.bots).padStart(6) + cells.map((c) => c.padStart(13)).join(''));
  }
  for (const r of rows) {
    lines.push(
      `  ${r.bots}: relay closes ${countsText(r.relay.closes)}; refusals ${countsText(r.relay.refusals)}; ` +
        `past a layer ${r.relay.layered}; still in ${r.relay.held}` +
        (r.gs.want != null ? `, on the game server ${r.gs.held}/${r.gs.want}` : '') +
        `; gs closes ${countsText(r.gs.closes)}; flags ${countsText(r.gs.flagsByWhy)}; ` +
        `errors ${byRouteText(r.account.errors)}; refused ${byRouteText(r.account.refusals)}` +
        (r.cpu.saturated ? '; THE BOTS WERE SATURATED - this step may measure them' : ''),
    );
  }
  return lines;
}
