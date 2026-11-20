// A player's crew as people (`shipCrew.js`) and a ship's crew at their work (`crewLife.js`) as the JS runs them
// (crates/dfo-sea `crew`). Each case is a seeded input and the JS's answer; the Rust tests must give the same answer,
// number for number. Numbers that JSON cannot hold (-0, NaN, Infinity) are written as strings by `enc`.
//
// A hand's name comes from the name banks, which the Rust crate does not have: a load hook writes down each name
// `createShipCrew` makes (its hire, its sex, the name) and the DFRandom seed `handName` draws it on, in a private copy
// of the module (its own URL, `?crew-open`), so src/ is not changed. The Rust test hands the same names back.
//
// The deck (`navalDeck.js` deckOf) is a whole system the crate does not port: each crew runs on a deck made from a
// small grid here, and every question the crew asks of it is written down with its answer (`trace`). The Rust test
// answers the same questions from that trace, and fails on a question the JS did not ask.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { register } from 'node:module';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'sea-crew');
const src = (p) => new URL(`../../src/${p}`, import.meta.url).href;

const HOOK = `export async function load(url, ctx, next) {
  const r = await next(url, ctx);
  if (!url.includes('shipCrew.js?crew-open')) return r;
  let s = String(r.source);
  const a = 'name: handName(seed, hires++, gender, regionIndex, bank),';
  const b = 'srand(s || 1);';
  if (!s.includes(a) || !s.includes(b)) throw new Error('shipCrew.js changed: the crew fixture hook must follow it');
  s = s.replace(a, 'name: globalThis.__crewName(hires, gender, handName(seed, hires++, gender, regionIndex, bank)),');
  s = s.replace(b, 'globalThis.__crewSeed?.(s || 1); ' + b);
  return { ...r, shortCircuit: true, source: s };
}`;
register('data:text/javascript,' + encodeURIComponent(HOOK));

const sc = await import(src('systems/naval/shipCrew.js') + '?crew-open');
const cl = await import(src('systems/naval/crewLife.js'));
const deckMod = await import(src('systems/naval/navalDeck.js'));
const boarding = await import(src('systems/naval/navalBoarding.js'));

/** -0, NaN and the infinities as strings; every other number as itself. */
const enc = (x) => {
  if (typeof x !== 'number') return x;
  if (Number.isNaN(x)) return 'NaN';
  if (x === Infinity) return 'Inf';
  if (x === -Infinity) return '-Inf';
  if (Object.is(x, -0)) return '-0';
  return x;
};
const encAll = (v) =>
  Array.isArray(v) || ArrayBuffer.isView(v)
    ? Array.from(v, encAll)
    : v && typeof v === 'object'
      ? Object.fromEntries(Object.entries(v).map(([k, x]) => [k, encAll(x)]))
      : enc(v);
const asJson = (v) => JSON.parse(JSON.stringify(v));

function rng(seed) {
  let a = seed >>> 0;
  const next = () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
  return {
    f: (lo, hi) => lo + (hi - lo) * next(),
    i: (lo, hi) => lo + Math.floor((hi - lo + 1) * next()),
    pick: (list) => list[Math.floor(next() * list.length)],
    p: (share) => next() < share,
  };
}
const R = rng(0xc4e3);

// ── the tables ─────────────────────────────────────────────────────────────────────────────────────────────────────
const tables = encAll({
  moraleEvent: sc.MORALE_EVENT,
  orderText: sc.ORDER_TEXT,
  roles: sc.ROLES,
  crewRoles: sc.CREW_ROLES,
  spirits: sc.SPIRITS,
  moraleLines: sc.MORALE_LINES,
  veterancy: sc.VETERANCY,
  postWorth: sc.POST_WORTH,
  nums: [sc.MORALE_START, sc.MORALE_MAX, sc.LOSSES_CAP, sc.LOSSES_WINDOW_S, sc.SEA_DECAY_S, sc.PORT_RISE_S, sc.PORT_CAP,
    sc.HIGH_SPIRITS, sc.LOW_SPIRITS, sc.SING_MIN, sc.MORALE_RELOAD, sc.MORALE_MEND, sc.GUNS_RELOAD, sc.SEASONED_HIRE],
  blurbs: cl.CREW_BLURBS,
  talks: cl.CREW_TALKS,
  chanties: cl.CHANTIES,
  playerCrew: cl.PLAYER_CREW,
  shown: cl.CREW_SHOWN,
  rolePosts: cl.ROLE_POSTS,
  lookoutYield: cl.LOOKOUT_YIELD,
  allHands: cl.ALL_HANDS,
  lifeNums: [cl.CREW_WALK, cl.CREW_HURRY, cl.CREW_TURN, ...cl.CREW_IDLE_S, cl.CREW_TALK_REACH, cl.CREW_TALK_SEEK,
    cl.CREW_BLOCKED_S, cl.CREW_LINE_S, ...cl.CREW_BLURB_S, ...cl.CHANTY_S, ...cl.CHANTY_FIRST_S, cl.CREW_MUSTER_M,
    ...cl.WORK_S, ...cl.WORK_SWING_S, cl.CHORE_SHARE, cl.WORK_SHARE, cl.LOOKOUT_BACK, cl.POST_SHARE, cl.POST_REACH,
    cl.POST_STAND, cl.POST_APART],
  mobile: boarding.MOBILE,
  musters: boarding.MUSTERS,
  deckNums: [deckMod.DECK_STEP, deckMod.FLIGHT_OVER],
});

// ── the pure laws ──────────────────────────────────────────────────────────────────────────────────────────────────
const someMorale = () => R.pick([R.i(0, 100), R.f(-20, 130), 50, 80, 20, 0, 100, 85, 65, 45, 25, NaN, -0]);
const orders = [null, 'guns', 'rail', 'repair', 'stand', 'nope'];
const laws = [];
for (let i = 0; i < 200; i++) {
  const m = someMorale(),
    o = R.pick(orders);
  laws.push(encAll({
    m, o,
    spirits: sc.spiritsOf(m).key,
    factor: sc.moraleFactor(m),
    reload: sc.reloadScaleOf(m, o),
    mend: sc.mendScaleOf(m),
    hands: sc.handsBonusOf(m, o),
  }));
}
const roleNames = [...sc.CREW_ROLES, 'Bard', 'Captain', ''];
const someHand = (k) => ({
  name: R.pick(['Ann', 'Bo', 'Cy', 'Di', 'Ed', 'Flo']) + k,
  role: R.pick(roleNames),
  fights: R.pick([0, 1, 2, 5, 13, R.i(0, 40), -3, 2.7, NaN, undefined, 2 ** 32 + 3]),
  boardings: R.pick([0, 1, 3, R.i(0, 20), -1, undefined]),
  prior: R.pick([undefined, 0, 4, 12, R.i(0, 40)]),
});
const service = [];
for (let i = 0; i < 120; i++) {
  const h = R.p(0.05) ? null : someHand(i);
  service.push(encAll({ h, service: sc.serviceOf(h), tier: sc.veteranOf(h).tier }));
}
const worths = [];
for (const role of roleNames)
  for (const tier of [-1, 0, 1, 2, 3, 4, 1.5, NaN, 2 ** 32 + 1])
    worths.push(encAll({ role, tier, worth: sc.postWorth(role, tier), words: sc.postWords(role, tier) }));
const crews = [];
for (let i = 0; i < 30; i++) {
  const hands = Array.from({ length: R.i(0, 9) }, (_, k) => someHand(k));
  const away = R.p(0.4) ? hands.filter(() => R.p(0.3)).map((h) => h.name) : null;
  const morale = someMorale();
  const order = R.pick(['guns', 'rail', 'repair', 'stand', undefined]);
  const ship = R.pick([undefined, 'The Gull', 'Red Wake']);
  const set = away ? new Set(away) : null;
  const card = Number.isNaN(morale) ? null : sc.crewCard({ morale, hands }, { ship, order, ashore: set });
  crews.push(encAll({
    hands: asJson(hands), away, morale, order: order ?? null, ship: ship ?? null,
    posts: sc.postsOf(asJson(hands), set),
    worth: sc.crewWorth(asJson(hands), set),
    card,
    rows: [sc.orderRows({ crewed: true, order }), sc.orderRows({ crewed: false, order })],
  }));
}

// ── a crew's life aboard: scripted ─────────────────────────────────────────────────────────────────────────────────
const NAMES = [];
globalThis.__crewName = (hire, gender, name) => {
  NAMES.push([hire, gender, name]);
  return name;
};
const SEEDS = [];
globalThis.__crewSeed = (s) => SEEDS.push(s);

const kinds = ['win', 'prize', 'plunder', 'grog', 'handLost', 'wrecked', 'knocked', 'boarding', 'nope'];
function someRecord(prev) {
  if (prev && R.p(0.6)) {
    const r = asJson(prev);
    if (R.p(0.3)) r.morale = R.pick(['70', 'x', null, 140, -5, '', ' 42 ', true, [33], 1e400]);
    if (R.p(0.3)) r.hires = R.pick([-1, 2.5, '3', 100]);
    if (R.p(0.3)) r.order = R.pick(['guns', 'nope', 3]);
    if (R.p(0.3)) r.grogDay = R.pick([5, '5', null]);
    if (R.p(0.3) && Array.isArray(r.hands))
      r.hands.push(R.pick([null, 7, { name: 3 }, { name: 'Zed', role: 9, mobile: 134.5, gender: 'x', fights: '4', prior: 99, hall: '', lift: 300 },
        { name: 'Yul', mobile: 134, gender: 'female', fights: -2, boardings: 7, hall: 'h1', lift: 4 }]));
    return r;
  }
  return R.pick([null, 'junk', { morale: 'NaN' }, { hands: 'x', hires: 3 }, {}]);
}
const someName = (crew) => (crew.hands.length && R.p(0.85) ? R.pick(crew.hands).name : 'Nobody');
const sessions = [];
let prevSnap = null;
for (let s = 0; s < 16; s++) {
  NAMES.length = 0;
  SEEDS.length = 0;
  const seed = R.i(0, 2 ** 32 - 1);
  const regionIndex = R.pick([17, R.i(0, 61), -1, 99, undefined]);
  const bank = R.pick([null, null, R.i(0, 9), undefined]);
  const record = s > 0 && R.p(0.35) ? asJson(someRecord(prevSnap)) : null;
  const crew = sc.createShipCrew({ seed, regionIndex, bank, record });
  const ops = [];
  const nOps = R.i(20, 60);
  for (let k = 0; k < nOps; k++) {
    const kind = R.pick(['sync', 'sync', 'assign', 'enlist', 'release', 'event', 'event', 'event', 'fightOver', 'tick', 'tick',
      'give', 'line', 'line', 'grog', 'look']);
    let op, res;
    if (kind === 'sync') {
      const roster = cl.crewRoster({ hull: R.i(0, 4), seed: R.i(0, 2 ** 32 - 1), crew: R.i(0, 60) });
      const service = R.pick([undefined, 0, sc.SEASONED_HIRE, 40, -2, 2.5]);
      op = ['sync', roster, service ?? null];
      const r = crew.sync(roster, service === undefined ? undefined : { service });
      res = { fell: r.fell.map((h) => h.name), joined: r.joined.map((h) => ({ ...h })) };
    } else if (kind === 'assign') {
      const name = someName(crew),
        role = R.pick([...roleNames, 'Lookout', 'First Mate']);
      op = ['assign', name, role];
      res = crew.assign(name, role);
    } else if (kind === 'enlist') {
      const r = asJson(R.pick([
        { name: 'Recruit' + k, role: R.pick(roleNames), mobile: R.pick([134, 144, 141, 'x', 2.5]), gender: R.pick(['female', 'male', 'x']), fights: R.i(-2, 20), boardings: R.pick([3, '2', null]), hall: R.pick(['hall1', '', 5, undefined]) },
        { name: crew.hands[0]?.name ?? 'Recruit', role: 'Cook', mobile: 144, gender: 'male' },
        { name: '', role: 'Cook' },
        null,
      ]));
      const lift = R.pick([undefined, 0, 5, 30, -4, NaN, 2.5]);
      op = ['enlist', r, lift ?? null];
      const h = crew.enlist(r, lift);
      res = h ? { ...h } : null;
    } else if (kind === 'release') {
      const name = someName(crew);
      op = ['release', name];
      const h = crew.release(name);
      res = h ? { ...h } : null;
    } else if (kind === 'event') {
      const e = R.pick(kinds),
        n = R.pick([undefined, 1, 2, 4, 9, NaN, -1, 0.5]);
      op = ['event', e, n === undefined ? null : n];
      if (n === undefined) crew.event(e);
      else crew.event(e, n);
    } else if (kind === 'fightOver') {
      op = ['fightOver'];
      crew.fightOver();
    } else if (kind === 'tick') {
      const dt = R.pick([R.f(0, 400), R.f(0, 30), 0, -1, NaN, 1000]),
        atSea = R.p(0.5),
        inPort = R.p(0.3),
        wear = R.pick([undefined, 1, 1.5, 2, NaN, 0.5]);
      op = ['tick', dt, atSea, inPort, wear ?? null];
      crew.tick(dt, wear === undefined ? { atSea, inPort } : { atSea, inPort, wear });
    } else if (kind === 'give') {
      const o = R.pick(orders);
      op = ['give', o];
      res = crew.give(o);
    } else if (kind === 'line') {
      op = ['line'];
      res = crew.line();
    } else if (kind === 'grog') {
      const day = R.pick([null, 3, 4, NaN]);
      if (R.p(0.5)) {
        op = ['drankGrog', day];
        crew.drankGrog(day);
      } else {
        op = ['grogOn', day];
        res = crew.grogOn(day);
      }
    } else {
      const i = R.i(-1, 8);
      op = ['look', i];
      res = { name: crew.nameOf(i), called: crew.calledOf(i), sings: crew.sings(), spirits: crew.spirits().key, order: crew.order };
    }
    ops.push(encAll({ op, res: res === undefined ? null : res, morale: crew.morale, snap: k % 5 === 4 || k === nOps - 1 ? crew.snapshot() : null }));
  }
  prevSnap = crew.snapshot();
  sessions.push(encAll({ seed, regionIndex: regionIndex ?? null, bank: bank ?? null, record: asJson(record), names: [...NAMES], seeds: [...SEEDS], ops }));
}

// ── rosters ────────────────────────────────────────────────────────────────────────────────────────────────────────
const rosters = [];
for (let i = 0; i < 200; i++) {
  const hull = R.pick([0, 1, 2, 3, 4, 5, 1.5]);
  const seed = R.i(0, 2 ** 32 - 1);
  const shipClass = R.p(0.5) ? { faction: R.pick(['pirate', 'merchant', 'navy', 'smugglers']), boarders: R.pick([R.i(0, 30), 7.5, 1e9]) } : null;
  const crewShare = R.pick([1, R.f(0, 1), -0.5, 1.5, NaN]);
  const crew = R.pick([0, R.i(1, 60), 3, 2.9, -4]);
  const o = { hull, seed, shipClass, crewShare, crew };
  rosters.push(encAll({
    ...o,
    roster: cl.crewRoster(o),
    count: cl.crewCount(o),
    player: cl.playerCrewCount(hull, crew),
    muster: shipClass ? boarding.musterOf(shipClass, crewShare) : null,
  }));
}

// ── a crew at their work, on a traced deck ─────────────────────────────────────────────────────────────────────────
/** A synthetic hull's grid: her main deck at `main`, a raised poop aft, a hatch hole and tapered bow; `nx` by `nz`. */
function grid({ nx, nz, main, poop, hole, empty = false }) {
  const y = new Float32Array(nx * nz);
  for (let k = 0; k < nz; k++)
    for (let i = 0; i < nx; i++) {
      const j = k * nx + i;
      const taper = Math.max(0, Math.floor((k - (nz - 8)) / 2));
      let v = k < poop ? main + 1.4 : main + (k % 7 === 3 && i === 2 ? 0.2 : 0);
      if (i < taper || i >= nx - taper) v = NaN;
      if (hole && k >= hole[0] && k < hole[1] && i >= hole[2] && i < hole[3]) v = NaN;
      if (empty) v = NaN;
      y[j] = v;
    }
  return { cell: 0.5, minX: -nx / 4, minZ: -nz / 4, nx, nz, y };
}
/** The deck's questions, each written down with its answer. */
function traced(d, trace) {
  const rec = (name, args, res) => {
    trace.push([name, encAll(args), encAll(res ?? null)]);
    return res;
  };
  return {
    y: d.y, nx: d.nx, nz: d.nz, minX: d.minX, minZ: d.minZ, cell: d.cell, count: d.count,
    walkable: (x, z) => rec('walkable', [x, z], d.walkable(x, z)),
    heightAt: (x, z, h, piece) => {
      if (h !== undefined || piece !== undefined) throw new Error('heightAt asked more');
      return d.heightAt(x, z); // answered from the grid on both sides
    },
    nearest: (x, z, level = NaN) => rec('nearest', [x, z, level], d.nearest(x, z, level)),
    clamp: (x, z, _out, piece = 0, level = NaN) => {
      if (piece !== 0) throw new Error('clamp asked a piece');
      return rec('clamp', [x, z, level], d.clamp(x, z, undefined, 0, level));
    },
    rail: (side, z, _out, level = NaN) => rec('rail', [side, z, level], d.rail(side, z, undefined, level)),
    spots: (n, level) => rec('spots', [n, level ?? null], d.spots(n, level)),
    path: (a, b) => rec('path', [a[0], a[1], b[0], b[1]], d.path(a, b)),
  };
}
const ix = (list, x) => (x == null ? null : list.indexOf(x));
function dumpMember(life, m) {
  return {
    i: m.i, mobile: m.mobile, gender: m.gender, station: m.station, post: m.post, pos: m.pos, yaw: m.yaw, face: m.face,
    state: m.state, t: m.t, path: m.path?.length ?? null, leg: m.leg, speed: m.speed, mate: m.mate?.i ?? null,
    talk: m.talk ? [ix(cl.CREW_TALKS, m.talk.script), m.talk.line, m.talk.t, m.talk.lead] : null,
    line: m.line ? [m.line.text, m.line.kind, m.line.t] : null,
    blurbT: m.blurbT, moving: m.moving, gone: m.gone, taken: m.taken, below: m.below, swing: m.swing, swingT: m.swingT,
    blockT: m.blockT ?? 0, ashore: !!m.ashore,
  };
}
/** The crew now, copied (a man's position is an array the crew goes on changing). */
function dump(life) {
  return encAll({
    members: life.members.map((m) => dumpMember(life, m)),
    singing: life.singing(), asleep: life.asleep(), below: life.belowCount(), standing: life.standing(),
    speech: life.speech().map((s) => [s.member.i, s.text, s.kind]),
  });
}

const lives = [];
function runLife({ name, g, roster, seed, places, faction, crew, steps, script }) {
  const trace = [];
  const d = g ? deckMod.deckOf(g) : null;
  const deck = d ? traced(d, trace) : null;
  const life = cl.createCrewLife({ deck, roster, seed, places, faction });
  const ctxOf = (k) => script(k, crew);
  const log = [];
  const start = { hatch: life.hatch, bow: life.bow, dump: dump(life) };
  for (let k = 0; k < steps; k++) {
    const { dt, ctx, act } = ctxOf(k);
    const jsCtx = { ...ctx };
    if (ctx.line) jsCtx.line = () => crew.line();
    else delete jsCtx.line;
    if (ctx.avoid) jsCtx.avoid = ctx.avoid;
    life.step(dt, jsCtx);
    let res = null;
    if (act) {
      const [what, ...args] = act;
      if (what === 'trim') life.trim(args[0]);
      else if (what === 'restore') life.restore(args[0], args[1]);
      else if (what === 'away') res = life.away(new Set(args[0]));
      else if (what === 'take') res = life.take(args[0], args[1] == null ? undefined : { from: args[1] });
      else if (what === 'lookout') res = life.lookout()?.i ?? null;
      else if (what === 'postOf') res = life.postOf(args[0]);
    }
    // a named crew's roles and her Lookout are read off that crew on both sides: not written down
    const ctxOut = { ...ctx };
    if (crew) for (const key of ['roles', 'lookout']) delete ctxOut[key];
    // each step [dt, ctx, act, act's answer, the crew after it (every 120th step, each act's and the last)]
    log.push([dt, ctxOut, act ?? null, encAll(res), k % 120 === 119 || act || k === steps - 1 ? dump(life) : null]);
  }
  lives.push(encAll({ name, grid: g ? { ...g, y: Array.from(g.y) } : null, roster, seed, places, faction, crewSeed: crew?.seed ?? null, crewNames: crew?.names ?? null, start, log, trace }));
}

/** A day's script: calm, night, a call, the guns, a muster, struck, work and the rest - each phase `n` steps long. */
function dayScript(n, more = []) {
  return (k, crew) => {
    const ph = Math.floor(k / n);
    const dt = k === 0 ? 0 : k % 37 === 0 ? 0 : 0.2 + (k % 3) * 0.05;
    const roles = crew ? crew.hands.map((h) => h.role) : null;
    const lookout = crew ? crew.hands.findIndex((h) => h.role === 'Lookout') : undefined;
    const ctx = { roles, lookout, line: !!crew, sings: crew ? crew.sings() : undefined };
    let act = null;
    switch (ph) {
      case 0: break;
      case 1: ctx.asleep = true; break;
      case 2: ctx.asleep = true; if (k % 15 === 0) ctx.call = 'Sail ho!'; break;
      case 3: ctx.work = 0.7; if (k % n === 10) act = ['lookout']; break;
      case 4: ctx.order = 'guns'; ctx.battle = true; break;
      case 5: ctx.muster = -1; ctx.way = 'board'; break;
      case 6: ctx.order = 'rail'; break;
      case 7: ctx.struck = true; break;
      case 8: ctx.asleep = true; ctx.order = 'repair'; ctx.work = 1; break;
      case 9: ctx.asleep = true; break;
      case 10: ctx.avoid = [0, 1, 1]; ctx.work = NaN; break;
      default: ctx.sings = false; break;
    }
    if (k === n * 3 + 20) act = ['trim', 2];
    if (k === n * 3 + 40) act = ['restore', 9, more];
    if (k === n * 6 + 5) act = ['away', [1, 2]];
    if (k === n * 7 + 5) act = ['away', []];
    if (k === n * 9 + 30) act = ['postOf', 1];
    if (k === n * 10 + 10) act = ['take', 2, 1];
    if (k === n * 2 + 5) act = ['postOf', 2];
    if (k === n * 9 + 2) act = ['lookout'];
    if (k === n * 4 + 3) ctx.asleep = true;
    return { dt, ctx: Object.fromEntries(Object.entries(ctx).filter(([, v]) => v !== undefined)), act };
  };
}

// a player's boat, her named crew's roles and lines
{
  const seed = 0x51ab0001;
  NAMES.length = 0;
  const crew = sc.createShipCrew({ seed });
  const roster = cl.crewRoster({ hull: 3, seed, crew: 60 });
  crew.sync(roster);
  crew.event('win');
  crew.event('grog');
  crew.seed = seed;
  crew.names = [...NAMES];
  const g = grid({ nx: 14, nz: 44, main: 1, poop: 6, hole: [20, 24, 6, 9] });
  runLife({ name: 'player', g, roster, seed, places: [[0, 2.4, -9.5], [0.5, 1, 2], [9, 1, 9]], faction: null, crew, steps: 12 * 80, script: dayScript(80, cl.crewRoster({ hull: 4, seed, crew: 60 })) });
}
// a pirate of the sea's, her captain at a station
{
  const seed = 0x9e1;
  const shipClass = { faction: 'pirate', boarders: 10 };
  const roster = cl.crewRoster({ hull: 4, seed, shipClass });
  const g = grid({ nx: 16, nz: 48, main: 2, poop: 5, hole: null });
  runLife({ name: 'pirate', g, roster, seed, places: [[0, 3.4, -11.5], [1, 2, 0]], faction: 'pirate', crew: null, steps: 12 * 45, script: dayScript(45) });
}
// a merchantman, the Bard her leader, her hatch to starboard of a hole
{
  const seed = 0x77aa;
  const shipClass = { faction: 'merchant', boarders: 8 };
  const roster = cl.crewRoster({ hull: 3, seed, shipClass });
  const g = grid({ nx: 12, nz: 40, main: 0.5, poop: 4, hole: [18, 22, 6, 8] });
  runLife({ name: 'merchant', g, roster, seed, places: [], faction: 'merchant', crew: null, steps: 12 * 40, script: dayScript(40) });
}
// no deck at all, and a deck with no cells
{
  const roster = cl.crewRoster({ hull: 2, seed: 5, crew: 30 });
  runLife({ name: 'nodeck', g: null, roster, seed: 5, places: [[0, 0, 0]], faction: 'navy', crew: null, steps: 12 * 8, script: dayScript(8) });
  const g = grid({ nx: 6, nz: 10, main: 0, poop: 0, hole: null, empty: true });
  runLife({ name: 'empty', g, roster, seed: 6, places: [], faction: null, crew: null, steps: 12 * 8, script: dayScript(8) });
}

// the deck's own leaves
const extents = [];
for (const g of [grid({ nx: 14, nz: 44, main: 1, poop: 6, hole: [20, 24, 6, 9] }), grid({ nx: 6, nz: 10, main: 0, poop: 3, hole: null }), grid({ nx: 6, nz: 10, main: 0, poop: 0, hole: null, empty: true })]) {
  const d = deckMod.deckOf(g);
  const main = d.count ? deckMod.mainLevel(d) : NaN;
  extents.push(encAll({ grid: { ...g, y: Array.from(g.y) }, count: d.count, main, ext: [cl.deckExtentZ(d), cl.deckExtentZ(d, main), cl.deckExtentZ(d, main + 1.4)] }));
}

mkdirSync(out, { recursive: true });
const write = (file, body) => writeFileSync(join(out, file), JSON.stringify(body));
write('tables.json', tables);
write('laws.json', { laws, service, worths, crews });
write('sessions.json', sessions);
write('rosters.json', rosters);
write('lives.json', { lives, extents });
