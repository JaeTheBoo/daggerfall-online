// The sea's client rules as the JS runs them (crates/dfo-sea): the naval and Come Sail Away wires, the ballistics and the
// guns, the helm and a peer boat's lead, the damage shown and the boards read. Each case is a seeded input and the JS's
// answer; the Rust tests must give the same answer, number for number. Numbers that JSON cannot hold (-0, NaN,
// Infinity) are written as strings by `enc`.
//
// The helm (`navalAI.js` helm, moveShip, drift) is not exported: a load hook adds an export line to a private copy of
// the module (its own URL, `?sea-open`), so src/ is not changed.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { register } from 'node:module';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'sea');
const src = (p) => new URL(`../../src/${p}`, import.meta.url).href;

const HOOK = `export async function load(url, ctx, next) {
  const r = await next(url, ctx);
  if (!url.includes('navalAI.js?sea-open')) return r;
  return { ...r, shortCircuit: true, source: String(r.source) + '\\nexport { helm, moveShip, drift, offRunOf };' };
}`;
register('data:text/javascript,' + encodeURIComponent(HOOK));

const wire = await import(src('systems/naval/navalWire.js'));
const csa = await import(src('systems/comeSailAway/comeSailAwayWire.js'));
const fleet = await import(src('systems/fleet.js'));
const shipFlag = await import(src('systems/naval/shipFlag.js'));
const livery = await import(src('systems/naval/shipLivery.js'));
const fittings = await import(src('systems/naval/deckFittings.js'));
const figurehead = await import(src('systems/naval/figurehead.js'));
const heraldry = await import(src('net/heraldryLaw.js'));
const sailCloth = await import(src('systems/naval/sailCloth.js'));
const ball = await import(src('systems/naval/navalBallistics.js'));
const gunnery = await import(src('systems/naval/navalGunnery.js'));
const ships = await import(src('systems/naval/navalShips.js'));
const shotKinds = await import(src('systems/naval/shotKinds.js'));
const damage = await import(src('systems/naval/navalDamage.js'));
const helmWay = await import(src('systems/helmWay.js'));
const peers = await import(src('scenes/comeSailAway/comeSailAwayPeers.js'));
const bounty = await import(src('net/sea/seaBountyLaw.js'));
const season = await import(src('net/sea/seaSeasonLaw.js'));
const host = await import(src('scenes/naval/navalHost.js'));
const ai = await import(src('systems/naval/navalAI.js') + '?sea-open');
const plunder = await import(src('systems/naval/navalPlunder.js'));
const law = await import(src('systems/naval/navalLaw.js'));
const director = await import(src('systems/naval/navalDirector.js'));
const maps = await import(src('formats/mapsTables.js'));
const grid = await import(src('world/worldWide/worldGrid.js'));
const boat = await import(src('systems/comeSailAway/comeSailAwayBoat.js'));
const net = await import(src('net/wire.js'));
const mat4 = await import(src('world/mat4.js'));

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
  Array.isArray(v)
    ? v.map(encAll)
    : v && typeof v === 'object'
      ? Object.fromEntries(Object.entries(v).map(([k, x]) => [k, encAll(x)]))
      : enc(v);
/** What Rust reads: the input as JSON gives it back (an undefined field is no field). */
const asJson = (v) => JSON.parse(JSON.stringify(v));

// mulberry32, seeded per stream: the inputs' own draw
function rng(seed) {
  let a = seed >>> 0;
  const next = () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
  const r = {
    f: (lo, hi) => lo + (hi - lo) * next(),
    i: (lo, hi) => lo + Math.floor((hi - lo + 1) * next()),
    pick: (list) => list[Math.floor(next() * list.length)],
    p: (share) => next() < share,
  };
  return r;
}

// ── the tables ─────────────────────────────────────────────────────────────────────────────────────────────────────
const tables = {
  classes: ships.SHIP_CLASSES.map((c) => [c.id, c.hull, c.speed, c.turn]),
  crowns: ships.CROWNS.map((c) => c.name),
  lots: plunder.LOT_KEYS,
  salvage: plunder.SALVAGE_LOT,
  notorietyMax: law.NOTORIETY.max,
  density: director.DENSITY_KEYS,
  bayRegions: maps.BAY_REGION_COUNT,
  cyrodiil: maps.CYRODIIL_REGION,
  bayAreas: grid.BAY_AREA_COUNT,
  areas: grid.AREA_COUNT,
  hullNames: boat.HULL_NAMES,
  hullVariants: boat.HULL_VARIANT_COUNTS,
  tempers: wire.TEMPER_CODES,
  modes: wire.MODE_CODES,
  states: wire.WIRE_STATES,
  sides: wire.SIDE_CODES,
  shotOrder: shotKinds.SHOT_ORDER,
  poseBound: net.POSE_BOUND,
  poseY: net.POSE_Y_BOUND,
  aboard: net.POSE_ABOARD_SLOTS,
  genMax: wire.NAVAL_GEN_MAX,
  guns: Object.entries(ships.GUNS).map(([k, g]) => [
    k,
    [g.speed, g.minEl, g.maxEl, g.reload, g.yawSpread, g.pitchSpread, g.radius, g.hull, g.sail, g.crew],
  ]),
  shot: Object.entries(shotKinds.SHOT).map(([k, s]) => [k, [s.speed, s.spread, s.sweep, s.reload, s.hull, s.sail, s.crew]]),
  builds: [0, 1, 2, 3, 4].map((h) => {
    const b = ships.hullBuild(h);
    return [b.gun, b.broadside, b.bow, b.stern, b.bowZ, b.aftZ, b.halfWidth, b.sailWay];
  }),
  hullHelm: helmWay.HULL_HELM,
  turnTau: ai.TURN_TAU,
  toughness: [ships.SHIP_TOUGHNESS, ships.PLAYER_CREW_TOUGHNESS, ships.BARREL.burnPerSecond, ships.BARREL.burn],
};

// ── the naval wire ─────────────────────────────────────────────────────────────────────────────────────────────────
const R = rng(0x5ea);
const classIds = ships.SHIP_CLASSES.map((c) => c.id);
let EDGE = 0.1;
const someNum = (lo, hi) => (R.p(EDGE) ? R.pick([lo - 3.5, hi + 7, 0.5, -0.25, 2 ** 33 + 0.5]) : R.f(lo, hi));
const someInt = (lo, hi) => (R.p(EDGE) ? R.pick([lo - 2, hi + 3, 1.5, -1, 2 ** 32 + 5]) : R.i(lo, hi));
const maybe = (share, f) => (R.p(share) ? f() : undefined);
const vec3 = (r) => [R.f(-r, r), R.f(-30, 60), R.f(-r, r)];

function shipView() {
  const classId = R.p(EDGE / 2) ? 'nope' : R.pick(classIds);
  const hull = ships.SHIP_CLASSES.find((c) => c.id === classId)?.hull;
  return {
    n: someInt(0, 65535),
    classId,
    variant: someInt(0, hull === 1 ? 6 : 0),
    pos: R.p(0.05) ? [R.f(-9, 9), R.f(-9, 9)] : vec3(5000),
    yaw: someNum(-7, 7),
    speed: someNum(0, 40),
    sails: someNum(0, 1),
    hull: someNum(-0.2, 1.2),
    sail: someNum(-0.2, 1.2),
    crew: someNum(-0.2, 1.2),
    state: R.pick([...wire.WIRE_STATES, 'wrecked']),
    heel: someNum(-90, 90),
    seed: someInt(0, 2 ** 32 - 1),
    fire: R.p(0.3),
    runOut: maybe(0.8, () => someInt(0, 40)),
    gen: maybe(0.9, () => someInt(-5, 300)),
    region: maybe(0.8, () => someInt(-3, 75)),
    area: maybe(0.4, () => R.pick([R.i(0, 70), R.i(60, 467920), 100.5])),
    temper: maybe(0.7, () => R.pick([...wire.TEMPER_CODES, 'grumpy'])),
    mode: maybe(0.7, () => R.pick([...wire.MODE_CODES, 'lost'])),
    struckTo: maybe(0.4, () => someInt(-3, 70000)),
    deep: R.p(0.2),
  };
}
function volleyView() {
  return {
    id: someInt(0, 2 ** 32 - 1),
    shooter: someInt(-1, 65535),
    hull: someInt(0, 4),
    side: R.pick([...wire.SIDE_CODES, 'keel']),
    pos: R.p(0.05) ? undefined : vec3(5000),
    yaw: someNum(-7, 7),
    vel: maybe(0.9, () => [someNum(-40, 40), 0, someNum(-40, 40)]),
    elevation: someNum(-1.6, 1.6),
    seed: someInt(0, 2 ** 32 - 1),
    skill: maybe(0.8, () => someNum(0, 1)),
    age: maybe(0.8, () => someNum(0, 1500)),
    shot: maybe(0.5, () => R.pick([...shotKinds.SHOT_ORDER, 'nail'])),
  };
}
function caskView() {
  return {
    id: someInt(0, 2 ** 32 - 1),
    pos: R.p(0.05) ? undefined : vec3(5000),
    from: R.p(0.05) ? 'nope' : R.pick(classIds),
    lot: R.pick([...plunder.LOT_KEYS, plunder.SALVAGE_LOT, plunder.SALVAGE_LOT, 'Z']),
    deep: R.p(0.3),
  };
}
function navalView() {
  const list = (max, f) => Array.from({ length: R.i(0, max) }, f);
  return {
    ships: list(10, shipView),
    volleys: list(14, volleyView),
    barrels: list(10, () => ({ id: someInt(0, 2 ** 32 - 1), pos: vec3(5000), shooter: maybe(0.8, () => someInt(-1, 65535)) })),
    me: maybe(0.5, () => ({
      hull: someNum(-0.2, 1.2),
      crippled: R.p(0.3),
      boarders: maybe(0.7, () => R.p(0.5)),
      crew: maybe(0.8, () => someInt(0, 70000)),
      battle: R.p(0.5),
      boatHull: maybe(0.8, () => someInt(0, 5)),
    })),
    law: maybe(0.5, () =>
      Object.fromEntries([...ships.CROWNS.map((c) => c.name), 'Elsweyr'].filter(() => R.p(0.6)).map((n) => [n, someNum(-20, 150)])),
    ),
    traffic: maybe(0.6, () => R.pick([...director.DENSITY_KEYS, 'swarm'])),
    casks: list(30, caskView),
    spent: maybe(0.4, () => list(12, () => someInt(0, 2 ** 32 - 1))),
    gone: maybe(0.4, () => list(12, () => someInt(0, 2 ** 32 - 1))),
    laid: maybe(0.4, () => list(5, () => R.pick([...wire.SIDE_CODES, 'keel']))),
  };
}
const records = [];
for (let i = 0; i < 50; i++) {
  const view = asJson(i === 0 ? {} : navalView());
  records.push({ view, out: wire.navalWireRecord(view) });
}

const readOf = (raw) => {
  const r = wire.validNavalRecord(raw);
  return r ? { ...r, captains: [...r.captains] } : null;
};
const junk = () =>
  R.pick([null, 'x', [], {}, -1, 1.5, 2 ** 32, 70000, 0, 1, true, [1, 2], [[0, 0]], 'abcdef', 'abcde']);
function mutate(v, depth = 0) {
  if (Array.isArray(v)) {
    const c = [...v];
    if (!c.length || R.p(0.15)) return R.p(0.5) ? c.slice(0, -1) : [...c, junk()];
    const k = R.i(0, c.length - 1);
    c[k] = depth < 3 && R.p(0.6) ? mutate(c[k], depth + 1) : junk();
    return c;
  }
  if (v && typeof v === 'object') {
    const c = { ...v };
    const keys = Object.keys(c);
    if (!keys.length || R.p(0.15)) {
      c[R.pick(['s', 'v', 'b', 'p', 'n', 't', 'f', 'w', 'k', 'm', 'l', 'q', 'g', 'd', 'e', 'o', 'r', 'h', 'j'])] = junk();
      return c;
    }
    const k = R.pick(keys);
    if (R.p(0.1)) delete c[k];
    else c[k] = depth < 3 && R.p(0.7) ? mutate(c[k], depth + 1) : junk();
    return c;
  }
  return junk();
}
/** A word with every key a newer build adds, its entries well-formed or near it. */
function fullWord() {
  EDGE = 0;
  const base = wire.navalWireRecord(asJson(navalView())) ?? { s: [], v: [], b: [] };
  EDGE = 0.1;
  const ns = [...(base.s ?? []), ...(base.h ?? [])].map((s) => s[0]);
  const w = { ...base };
  if (R.p(0.5)) w.k = ns.map((n) => [n, R.i(0, 3), R.i(0, 7), R.pick([-1, R.i(0, 9)])]);
  if (R.p(0.5)) w.m = [R.i(0, 40), R.i(0, 1), R.i(0, 4)];
  if (R.p(0.5)) w.r = ns.slice(0, 2).map((n) => [n, R.pick([-1, R.i(62, 70)]), R.pick([-1, R.i(62, 9000)])]);
  if (R.p(0.4)) w.d = ns.slice(0, 1);
  if (R.p(0.4)) w.e = (base.f ?? []).map((f) => f[0]).slice(0, 2);
  if (R.p(0.4)) w.o = (base.v ?? []).map((v) => [v[0], R.i(0, 3)]);
  if (R.p(0.3)) w.g = R.i(0, 15);
  if (R.p(0.3)) w.t = R.i(0, 3);
  if (R.p(0.3)) w.s = (w.s ?? []).map((s) => (R.p(0.5) ? s.slice(0, R.pick([16, 17])) : s));
  if (R.p(0.3)) w.v = (w.v ?? []).map((v) => (R.p(0.5) ? v.slice(0, 13) : v));
  if (R.p(0.3)) w.b = (w.b ?? []).map((b) => (R.p(0.5) ? b.slice(0, 4) : b));
  if (R.p(0.2)) w.k = [...(w.k ?? []), ...(w.k ?? [])].slice(0, 8);
  return w;
}
const reads = [];
for (let i = 0; i < 100; i++) {
  let raw = fullWord();
  const m = R.pick([0, 0, 1, 1, 2]);
  for (let j = 0; j < m; j++) raw = mutate(raw);
  if (i < 4) raw = [null, [], 'nv', { s: null, v: null }][i];
  raw = asJson(raw);
  reads.push({ raw, out: readOf(raw) });
}

const hits = [];
for (let i = 0; i < 150; i++) {
  const blow = asJson({
    n: someInt(0, 70000),
    hull: maybe(0.8, () => someNum(0, 450)),
    sail: maybe(0.8, () => someNum(0, 450)),
    crew: maybe(0.8, () => someInt(0, 70)),
    fire: maybe(0.7, () => R.pick([true, false, 'barrel'])),
    zone: maybe(0.8, () => R.pick(['hull', 'rig', 'holed', 'keel'])),
    grapple: maybe(0.3, () => R.p(0.5)),
    cask: maybe(0.3, () => someInt(0, 2 ** 32 - 1)),
    answer: maybe(0.3, () => R.p(0.5)),
    ram: maybe(0.3, () => R.p(0.5)),
  });
  const to = `p${R.i(0, 99)}`;
  const data = wire.navalHitData(to, blow);
  let raw = data;
  if (R.p(0.6)) {
    const nv = { ...data.nv };
    for (let j = R.i(1, 2); j > 0; j--) {
      const k = R.pick(['n', 'h', 's', 'c', 'f', 'z', 'g', 'k', 'a', 'r']);
      nv[k] = R.p(0.5) ? junk() : R.pick([0, 1, 2, 400, 401, 60, 61]);
    }
    raw = { to, nv };
  }
  if (i < 3) raw = [null, { nv: [] }, { to: 'x' }][i];
  raw = asJson(raw);
  hits.push({ to, blow, out: data, raw, read: wire.validNavalHit(raw) });
}

const claims = [];
for (let i = 0; i < 200; i++) {
  const g = () => R.pick([0, 1, 2, 255, R.i(0, 300)]);
  const id = () => R.pick(['a', 'b', 'p10', 'p9', 'P1', 'p1', 'é', 'z', '']);
  const c = [g(), id(), g(), id()];
  claims.push({ c, out: host.claimBeats(...c) });
}

const camp = await import(src('systems/campEncounters.js'));
const rolls = [];
for (let i = 0; i < 150; i++) {
  const ids = ['p1', 'p10', 'p2', 'p9', 'a', 'Z', 'é'];
  const me = R.pick(ids);
  const feet = () => [R.f(-2500, 2500), R.f(-5, 5), R.f(-2500, 2500)];
  const peers = Array.from({ length: R.i(0, 6) }, () => ({ id: R.pick(ids), feet: feet() }));
  const mine = feet();
  const radius = R.pick([wire.NAVAL_SHARE_RADIUS, wire.NAVAL_SHARE_RADIUS * host.SHARE_HYSTERESIS, host.HARBOUR_STAND * 2]);
  rolls.push({ me, mine, peers, radius, out: camp.amGroupRollOwner(me, mine, peers, radius) });
}

// ── Come Sail Away's wire ──────────────────────────────────────────────────────────────────────────────────────────
const C = rng(0xc5a);
function csaBoat() {
  const q = [C.f(-1, 1), C.f(-1, 1), C.f(-1, 1), C.f(-1, 1)];
  return {
    hull: C.p(0.1) ? C.pick([-1, 5, 1.5]) : C.i(0, 4),
    variant: C.i(0, 9),
    position: C.p(0.05) ? [1, 2] : [C.f(-9000, 9000), C.f(-20, 40), C.f(-9000, 9000)],
    rotation: C.p(0.05) ? [0, 0, 1] : q,
    sails: C.p(0.1) ? C.pick([-1, 2 ** 17, 3.5]) : C.i(0, 65535),
    helm: C.p(0.5),
    light: C.p(0.5),
    velocity: C.p(0.5) ? [C.f(-40, 40), 0, C.p(0.05) ? 3e6 : C.f(-40, 40)] : undefined,
    turn: C.p(0.5) ? C.pick([C.f(-60, 60), 40000, -50000]) : undefined,
    uid: C.p(0.4) ? C.pick([C.i(1, 99999), 0, -4, 1.5]) : undefined,
  };
}
// a boat's marks: their own stream, so the boats' draws stay as they were
const M = rng(0x3a75);
const COLOURS = heraldry.HERALDRY_COLOURS.map((c) => c.key);
const NAMES = ['Sea Wolf', '  The   Gull ', 'x'.repeat(30), 'Ébène', 'Bad\tName', '', '   ', 'Lady 🐚 Luck', 'Piss Pot', 'Sh1t Boat',
  'Northern Star', 'Admiral Ass', 'Ma ry', '~!@#', 'Bastard Bay', 'Wave Runner'];
const someColour = () => (M.p(0.9) ? M.pick(COLOURS) : M.pick(['pink', 3, null, '']));
function someFlag() {
  if (M.p(0.1)) return M.pick([null, 3, 'flag', [], { field: 'azure', guild: 'yes' }]);
  const f = { field: someColour() };
  if (M.p(0.7)) f.shape = M.p(0.9) ? M.pick(shipFlag.FLAG_SHAPES) : 'kite';
  if (M.p(0.6)) f.division = M.p(0.9) ? M.pick(heraldry.HERALDRY_DIVISIONS) : 'wavy';
  if (M.p(0.6)) f.field2 = someColour();
  if (M.p(0.6)) f.border = someColour();
  if (M.p(0.7)) f.device = M.p(0.9) ? M.pick(heraldry.HERALDRY_DEVICES) : 'unicorn';
  if (M.p(0.5)) f.charge = someColour();
  if (M.p(0.3)) f.guild = M.pick([true, false, null, 1]);
  return f;
}
const somePaint = () => (M.p(0.85) ? M.i(0, 14) : M.pick([15, -1, 2.5, '3', null]));
function someLivery() {
  if (M.p(0.1)) return M.pick([null, 0, 7, [], 'red']);
  const l = {};
  for (const p of ['strake', 'accent', 'sail', 'stain']) if (M.p(0.6)) l[p] = somePaint();
  if (M.p(0.4)) {
    const c = {};
    if (M.p(0.8)) c.pattern = M.p(0.9) ? M.pick(sailCloth.SAIL_PATTERNS) : 'spots';
    if (M.p(0.7)) c.second = M.p(0.9) ? M.i(0, 14) : M.pick([15, -2, 1.5]);
    if (M.p(0.5)) c.arms = M.pick([true, false, 1]);
    l.cloth = M.p(0.9) ? c : M.pick([null, 4, []]);
  }
  return l;
}
function someFittings() {
  if (M.p(0.1)) return M.pick([null, 4, {}, [null, 3]]);
  return Array.from({ length: M.p(0.1) ? 30 : M.i(0, 6) }, () => ({
    m: M.p(0.9) ? M.pick(fittings.DECK_FITTINGS)[0] : M.pick([1, '41815', 41814]),
    x: M.p(0.95) ? M.f(-45, 45) : M.pick(['3', null]),
    z: M.f(-45, 45),
    ...(M.p(0.8) ? { yaw: M.pick([M.i(-40, 40), 2.5, '3', 1e20]) } : {}),
  }));
}
function marked(boat) {
  if (M.p(0.6)) boat.name = M.p(0.9) ? M.pick(NAMES) : M.pick([5, null]);
  if (M.p(0.5)) boat.flag = someFlag();
  if (M.p(0.5)) boat.livery = someLivery();
  if (M.p(0.4)) boat.fittings = someFittings();
  if (M.p(0.4)) boat.plaque = M.pick([true, true, 1, false]);
  if (M.p(0.4)) boat.figurehead = M.p(0.85) ? M.i(0, 8) : M.pick([9, -1, 1.5, '2', null]);
  return boat;
}
const csaRecords = [];
for (let i = 0; i < 60; i++) {
  const view = asJson(Array.from({ length: C.i(0, 10) }, csaBoat).map(marked));
  csaRecords.push({ view, out: csa.csaWireRecord(view) });
}
const csaReads = [];
for (let i = 0; i < 110; i++) {
  let raw = csa.csaWireRecord(asJson(Array.from({ length: C.i(1, 9) }, csaBoat).map(marked))) ?? { b: [] };
  // a mark's list cut short, or holding what no door takes
  if (M.p(0.1)) raw = { ...raw, [M.pick(['n', 'f', 'l', 'd', 'p', 'h'])]: M.pick([[], [1], 'x', null]) };
  if (M.p(0.15) && raw.b.length) {
    const k = M.pick(['n', 'f', 'l', 'd', 'p', 'h']);
    const bad = { n: ['Sh1t Boat', 'a'.repeat(100), 4, 'Gull'], f: [[0, 0, 0, -1, -1, 5, -1], [9, 0, 0, -1, -1, -1, -1], [0, 1, 1, 1, -1, -1, -1], 2],
      l: [0x10000 | 3, 0xff0000 | 1, 1 << 24, -3, 16], d: [[0, 10, 10, 3, 1], [99, 0, 0, 0], [-1, 0, 0, 0], [0, 1.5, 0, 0]], p: [1, 2, true], h: [9, 3, -1, 1.5] }[k];
    raw = { ...raw, [k]: raw.b.map(() => M.pick(bad)) };
  }
  if (C.p(0.15)) raw = { ...raw, cabin: C.pick([1, 1, 0, null, true]) };
  if (C.p(0.1)) raw = { ...raw, u: (raw.b ?? []).map(() => C.pick([0, 7, 7, 9])) };
  const m = C.i(0, 2);
  for (let j = 0; j < m; j++) raw = mutate(raw);
  raw = asJson(raw);
  csaReads.push({ raw, out: csa.validCsaRecord(raw) });
}

// ── the ballistics and the guns ────────────────────────────────────────────────────────────────────────────────────
const B = rng(0xba11);
const g = ball.SHOT_GRAVITY;
const ballistics = [];
for (let i = 0; i < 90; i++) {
  const p0 = [B.f(-500, 500), B.f(-5, 30), B.f(-500, 500)];
  const dir = B.p(0.05) ? [0, 1, 0] : [B.f(-1, 1), B.f(-1, 1), B.f(-1, 1)];
  const el = B.f(-0.3, 1.2),
    speed = B.f(0, 80),
    carry = B.p(0.5) ? [B.f(-10, 10), B.f(-1, 1), B.f(-10, 10)] : null;
  const v0 = ball.launchVelocity(dir, el, speed, carry);
  const t = B.f(-1, 12),
    h = B.f(-10, 30),
    range = B.pick([0, -5, B.f(1, 900)]),
    lo = B.f(-0.2, 0),
    hi = B.f(0.1, 1.2);
  const n = B.pick([0, 1, 3, 7, 2.5]);
  const m = Array.from({ length: 16 }, () => B.f(-3, 3));
  m[3] = m[7] = m[11] = 0;
  m[15] = 1;
  if (B.p(0.05)) m[0] = m[1] = m[2] = 0;
  const center = [B.f(-2, 2), B.f(-2, 2), B.f(-2, 2)],
    extent = [B.f(-3, 3), B.f(0, 3), B.f(0, 6)];
  const box = ball.orientedBox(m, center, extent);
  const a = [B.f(-8, 8), B.f(-8, 8), B.f(-8, 8)],
    b = B.p(0.1) ? [...a] : [B.f(-8, 8), B.f(-8, 8), B.f(-8, 8)];
  const radius = B.f(0, 0.5);
  const seed = B.i(0, 2 ** 32 - 1);
  const rand = ball.volleyRandom(seed);
  const ys = B.f(0, 3),
    ps = B.f(0, 2);
  const sc = ball.scatter(ball.flatUnit(dir) ?? [0, 0, 1], el, ys, ps, rand);
  const rayD = [B.f(-1, 1), B.pick([B.f(-1, 0.2), 0, -1e-7]), B.f(-1, 1)];
  ballistics.push(
    encAll({
      in: { p0, dir, el, speed, carry, t, h, range, lo, hi, n, m, center, extent, a, b, radius, seed, ys, ps, rayD },
      v0,
      pos: ball.shotPosition(p0, v0, t),
      vel: ball.shotVelocity(v0, t),
      tth: ball.timeToHeight(p0[1], v0[1], h),
      landing: ball.landing(p0, v0, h),
      rangeAt: ball.rangeAt(el, speed, p0[1]),
      elev: ball.elevationForRange(range, speed, p0[1], lo, hi),
      maxRange: ball.maxRange(speed, p0[1], hi),
      arc: ball.arcPoints(p0, v0, h, n),
      fall: ball.fallArc(p0, a, n),
      box,
      local: ball.toBoxLocal(box, a),
      entry: ball.segmentBoxEntry(a, b, box, radius),
      down: ball.segmentCrossesDown(a, b, h / 10),
      scatter: sc,
      flat: ball.flatUnit(dir),
      ray: ball.raySeaHit(p0, rayD, h),
    }),
  );
}

const guns = [];
const G = rng(0x6a5);
const LK = rng(0x10c); // the sea looks: their own stream, so the other cases keep their draws
for (let i = 0; i < 110; i++) {
  const yaw = G.f(-4, 4);
  const pose = {
    position: [G.f(-900, 900), G.f(-2, 3), G.f(-900, 900)],
    rotation: G.p(0.7) ? ai.quatOfYaw(yaw) : (() => {
      const q = [G.f(-0.2, 0.2), G.f(-1, 1), G.f(-0.2, 0.2), G.f(-1, 1)];
      const l = Math.hypot(...q);
      return q.map((x) => x / l);
    })(),
    velocity: G.p(0.6) ? [G.f(-9, 9), 0, G.f(-9, 9)] : undefined,
    hull: G.i(0, 5),
  };
  const side = G.pick(['starboard', 'port', 'bow', 'stern', 'keel']);
  const seaY = G.f(-1, 1);
  const lay = asJson({
    range: G.p(0.6) ? G.pick([G.f(-10, 900), 1, 0]) : undefined,
    target: G.p(0.3) ? [G.f(-900, 900), 0, G.f(-900, 900)] : undefined,
    targetY: G.p(0.3) ? G.f(-1, 12) : undefined,
    shot: G.p(0.5) ? G.pick([...shotKinds.SHOT_ORDER, 'nail']) : undefined,
    at: G.p(0.2) ? [G.f(-900, 900), G.f(0, 12), G.f(-900, 900)] : undefined,
  });
  const seaLook = !lay.at && LK.p(0.5)
    ? { origin: [pose.position[0] + LK.f(-20, 20), LK.pick([LK.f(-2, 30), 0.2, -5]), pose.position[2] + LK.f(-20, 20)],
        dir: LK.p(0.1) ? LK.pick([[0, 1, 0], [0, -1, 0], [0, 0, 0]]) : [LK.f(-1, 1), LK.f(-1, 0.4), LK.f(-1, 1)] }
    : null;
  if (seaLook) lay.look = seaLook;
  const look = lay.at ? { origin: [0, 0, 0], dir: [0, 0, 1], at: lay.at } : seaLook;
  const solution = gunnery.aimSolution(pose, side, look, seaY, lay);
  const seed = G.i(0, 2 ** 32 - 1),
    skill = G.f(-0.5, 1.5),
    carry = G.p(0.5) ? [G.f(-9, 9), G.f(-1, 1), G.f(-9, 9)] : null,
    weight = G.pick([1, 1.2, 1.4, -1, 0]);
  const launches = solution ? gunnery.volleyLaunches(solution, seed, { skill, carry, weight }) : [];
  guns.push(encAll({ pose: asJson(pose), side, seaY, lay, solution, seed, skill, carry, weight, launches }));
}
// a peer's volleys flown from their words (navalHost.js fireFromWord with no drawn copy of the shooter)
const flown = [];
for (const r of reads)
  for (const v of r.out?.volleys ?? []) {
    const pose = { position: v.pos, rotation: ai.quatOfYaw(v.yaw), velocity: v.vel, hull: v.hull };
    const solution = gunnery.aimSolution(pose, v.side, null, 0.2, { range: 1, shot: v.shot ?? null });
    let launches = [];
    if (solution && !solution.barrel) {
      const gg = ships.GUNS[solution.gun];
      solution.elevation = Math.min(Math.max(v.elevation, gg.minEl * ball.NAVAL_DEG), gg.maxEl * ball.NAVAL_DEG);
      const weight = ships.shipBatteryWeight(v.hull, v.side, v.shooter < 0);
      launches = gunnery.volleyLaunches(solution, v.seed, { skill: v.skill, carry: v.vel, weight });
      if (flown.length < 40) flown.push(encAll({ volley: v, weight, launches }));
    }
  }

// ── the helm ───────────────────────────────────────────────────────────────────────────────────────────────────────
const H = rng(0x4e1);
const isWater = (x, z) => (Math.floor(x / 40) * 7 + Math.floor(z / 40) * 3) % 11 !== 0;
const turnWayOf = (t) => (t ? (t.kind === 'tack' ? ['tack', t.rate] : ['wear']) : null);
const shipState = (s) => ({
  pos: s.pos,
  yaw: s.yaw,
  speed: s.speed,
  turnNow: s.turnNow,
  heel: s.heel,
  yawRate: s.yawRate,
  heelVel: s.heelVel,
  aground: s.aground,
  turnWay: turnWayOf(s.turnWay),
  avoidDir: s.avoid.dir,
  avoidAt: s.avoid.at,
});
const helms = [];
for (let i = 0; i < 25; i++) {
  const classId = H.pick(classIds);
  const ship = ai.createSeaShip({ id: i, seed: H.i(0, 1e9), classId, pos: [H.f(-400, 400), 0, H.f(-400, 400)], yaw: H.f(-4, 4) });
  ship.speed = H.f(0, 9);
  ship.sails = H.pick([0, 0.5, 1, H.f(0, 1)]);
  ship.sweeps = H.p(0.15) ? H.f(0.5, 2) : 0;
  ship.aground = H.p(0.1) ? H.f(0, 2) : 0;
  ship.avoid.heading = H.p(0.1) ? H.f(-3, 3) : null;
  ship.avoid.dir = H.pick([0, 0, 1, -1]);
  const ws = H.f(0.35, 1);
  ship.damage = { ...ship.damage, wayShare: () => ws };
  const start = encAll({
    classId,
    hull: ship.hull,
    clsSpeed: ship.cls.speed,
    clsTurn: ship.cls.turn,
    wayShare: ws,
    sails: ship.sails,
    sweeps: ship.sweeps,
    avoidHeading: ship.avoid.heading,
    ...shipState(ship),
  });
  const steps = [];
  let want = H.f(-4, 4);
  for (let k = 0; k < 24; k++) {
    if (H.p(0.1)) want = H.f(-4, 4);
    const dt = H.pick([1 / 60, 0.25, 0.5, 0, H.f(0, 0.3)]);
    const wind = H.p(0.1) ? null : [H.f(-3, 3), 0, H.f(-3, 3)];
    const power = H.pick([1, 1, 0.5, 0]);
    const lead = H.p(0.3) ? H.f(-0.05, 0.05) : 0;
    const op = H.pick(['helm', 'helm', 'helm', 'move', 'drift']);
    const land = !H.p(0.2);
    if (op === 'helm') ai.helm(ship, want, dt, { wind }, power, lead);
    else if (op === 'move') ai.moveShip(ship, dt * 10, land ? isWater : null);
    else ai.drift(ship, dt * 10, wind, isWater);
    steps.push(encAll({ op, want, dt, wind, power, lead, land, after: shipState(ship) }));
  }
  helms.push({ start, steps });
}
const helmLaws = [];
for (let i = 0; i < 100; i++) {
  const v = H.pick([H.f(-2, 20), 0, -0, 4.5]);
  const off = H.f(-Math.PI * 1.2, Math.PI * 1.2);
  const deg = H.f(-200, 200);
  const wind = H.p(0.1) ? [0, 0, 0] : [H.f(-3, 3), 0, H.f(-3, 3)];
  const yaw = H.f(-7, 7);
  const sv = [H.f(-1e3, 1e3), H.f(-9, 9), H.f(-1e3, 1e3)];
  const shown = [H.f(-1e3, 1e3), H.f(-9, 9), H.f(-1e3, 1e3)];
  const t = H.f(0, 3),
    turn = H.pick([0, H.f(-40, 40)]),
    dt = H.f(-0.1, 0.5),
    way = H.f(0, 15),
    a = H.f(-20, 20);
  helmLaws.push(
    encAll({
      in: { v, off, deg, wind, yaw, sv, shown, t, turn, dt, way, a },
      steerage: helmWay.steerage(v),
      windShare: helmWay.windShare(v),
      seaWind: helmWay.seaWind(v),
      pointOfSail: helmWay.pointOfSail(deg),
      windFactor: ai.windFactor(off),
      offRun: ai.offRunOf(yaw, wind),
      forward: ai.forwardOfYaw(a),
      wrap: mat4.wrapAngle(a),
      snap: peers.peerSnapM(sv),
      glide: peers.glideToward(shown, sv, dt, way),
      wayOver: peers.wayOver(sv, turn, t),
    }),
  );
}
const turnLaws = classIds.map((id) => {
  const s = ai.createSeaShip({ id: 0, seed: 1, classId: id, pos: [0, 0, 0] });
  return encAll([id, ai.maxTurnRate(s), ai.turnRadius(s), ai.hullLength(s.hull), [0, 2, 5, 9].map((v) => ai.turnRateAt(s, v))]);
});

// ── the damage shown, and a ball's ─────────────────────────────────────────────────────────────────────────────────
const D = rng(0xda3);
const damages = [];
for (let i = 0; i < 150; i++) {
  const gunKind = D.pick(Object.keys(ships.GUNS));
  const zone = D.pick(['hull', 'rig', 'holed']);
  const shot = D.pick([null, ...shotKinds.SHOT_ORDER]);
  const gun = shotKinds.shotGun(gunKind, ships.GUNS[gunKind], shot);
  const braced = D.p(0.3),
    roll = D.f(-0.2, 1.2),
    tough = D.pick([ships.SHIP_TOUGHNESS, ships.PLAYER_CREW_TOUGHNESS]),
    weight = D.pick([1, 1.2, 1.4, 0, -2]);
  const over = D.f(-1, 4),
    seed = D.i(0, 2 ** 32 - 1),
    k = D.f(-0.5, 1.5),
    under = D.f(-5, 30);
  damages.push(
    encAll({
      in: { gunKind, zone, shot, braced, roll, tough, weight, over, seed, k, under },
      gun: [gun.speed, gun.minEl, gun.maxEl, gun.reload, gun.yawSpread, gun.pitchSpread, gun.radius, gun.hull, gun.sail, gun.crew],
      load: gunnery.loadOf(gunKind, shot),
      zoneOf: damage.hitZone(over),
      sink: damage.sinkAngles(seed, k),
      depth: damage.sinkDepth(under, k),
      fire: [damage.fireOf('barrel'), damage.fireOf(true)],
      shotDamage: damage.shotDamage(gun, zone, { braced, roll, tough, weight }),
    }),
  );
}

// ── the boards ─────────────────────────────────────────────────────────────────────────────────────────────────────
const L = rng(0xb0a);
const name = () => LK.pick(['Ann', '', 'x'.repeat(64), 'y'.repeat(65), 'Ølaf', 5, null]);
const n = () => LK.pick([0, 3, -1, 2.5, 2 ** 53, 'x', null, 120]);
const boards = [];
for (let i = 0; i < 60; i++) {
  const wanted = Array.from({ length: LK.i(0, 14) }, () =>
    LK.p(0.1) ? LK.pick([null, 'x', []]) : { char: LK.pick(['c1', 'c'.repeat(41), 7]), name: name(), kills: n(), bounty: n() },
  );
  const board = LK.p(0.05) ? LK.pick([null, [], { wanted: 'x' }]) : { wanted, owed: n(), refund: n(), mine: n(), prizes: n(), back: n() };
  const rows = () => (LK.p(0.1) ? 'x' : Array.from({ length: LK.i(0, 12) }, () => (LK.p(0.1) ? null : { name: name(), n: n() })));
  const sb = LK.p(0.05)
    ? LK.pick([null, { season: 0 }, { season: 1.5 }])
    : {
        season: LK.pick([1, 3, 12]),
        ends: n(),
        deep: rows(),
        legends: rows(),
        mine: LK.p(0.2) ? 'x' : { deep: LK.p(0.5) ? { rank: LK.pick([1, 0, 4, 2.5]), n: n() } : null, legends: { rank: 2, n: n() } },
        last: LK.p(0.2) ? null : { deep: rows(), legends: rows() },
      };
  const gold = LK.pick([99, 100, 50000, 50001, 250.5, '500', null]);
  const rid = LK.pick(['abcdefgh', 'abc', 'a'.repeat(40), 'a'.repeat(41), 'abcd-fg_', 'abcd efg']);
  boards.push(
    asJson({
      board,
      read: bounty.readSeaBoard(board),
      season: sb,
      seasonRead: season.readSeaSeasonBoard(sb),
      gold,
      goldOk: bounty.seaBountyGoldOk(gold),
      rid,
      ridOk: bounty.SEA_BOUNTY_RID_RE.test(rid),
    }),
  );
}

// ── the sea serpent's body ────────────────────────────────────────────────────────────────────────────────────────
const S = rng(0x5e4);
const serp = await import(src('net/serpent/serpentBody.js'));
const serpents = [];
for (let i = 0; i < 24; i++) {
  const legs = [];
  let t0 = S.i(0, 5000);
  const first = { k: 0, at: t0, x: S.f(-300, 300), z: S.f(-300, 300), yw: S.f(-4, 4), v: S.f(0, 12) };
  legs.push(first);
  for (let k = S.i(0, 8); k > 0; k--) {
    t0 += S.i(0, 9000);
    const kind = S.pick([0, 1, 1]);
    const leg = serp.legFrom(legs, t0, kind, S.pick([S.f(0, 14), 1]), S.pick([S.f(10, 80), 0]), S.pick([1, -1]));
    if (S.p(0.15)) leg.j = 1;
    serp.onTimeline(legs, leg, serp.sameLeg);
  }
  const modes = [];
  let tm = S.i(0, 5000);
  for (let k = S.i(0, 5); k > 0; k--) {
    tm += S.i(0, 6000);
    serp.onTimeline(modes, { at: tm, m: S.i(0, 5) }, serp.sameMode);
  }
  const coil = S.p(0.4)
    ? { x: S.f(-200, 200), z: S.f(-200, 200), th: S.f(-4, 4), at: S.i(0, 20000), w: S.p(0.5) ? S.i(0, 21000) : undefined, off: S.p(0.4) ? S.i(15000, 30000) : 0 }
    : null;
  const b = asJson({ legs, modes, coil });
  const cases = [];
  for (let k = 0; k < 3; k++) {
    const t = S.i(-1000, 40000);
    const pts = serp.bodyAt(b, t);
    const x = S.f(-300, 300),
      z = S.f(-300, 300),
      seaY = S.f(-1, 1),
      stunned = S.p(0.2);
    const seg = S.i(0, serp.SEG_N - 1);
    cases.push(
      encAll({
        t,
        x,
        z,
        seaY,
        stunned,
        seg,
        pts,
        head: serp.headAt(b.legs, t),
        any: serp.anyExposed(pts),
        headUp: serp.headExposed(b, pts, t, stunned),
        nearest: serp.nearestExposed(pts, x, z),
        box: serp.segmentBox(pts, seg, seaY, (a, c) => [a * 2 - 5, c + 7]),
        mode: serp.modeAt(b.modes, t),
        legNext: serp.legFrom(b.legs, t, 1, 6, 40, -1),
      }),
    );
  }
  serpents.push({ body: encAll(b), cases });
}
const serpentRadii = encAll([serp.RADII, [-1, 0, 2, 9, 60, 140, 168, 200].map(serp.radiusAt)]);

// ── the sea's acts and their doors ────────────────────────────────────────────────────────────────────────────────
const kinds = await import(src('net/realm/actKinds.js'));
const A = rng(0xac7);
const seaKinds = ['chartRead', 'cacheRaise', 'jobTake', 'jobDone', 'jobDrop', 'seaMeet', 'seaShot', 'seaTake', 'seaCask', 'seaClaim', 'taskTake', 'taskStudy', 'taskHaul', 'taskDrop'];
const jobId = () => A.pick(['12,-34:5:1', '-99999,1:1234567:12', '1,2:3', '123456,1:1:1', '1,2:3:4\n', 'x', 5]);
const goodArgs = {
  chartRead: () => ({ u: A.pick(['0123456789abcdef', '0123456789ABCDEF', 'abc', 7]) }),
  cacheRaise: () => ({ s: A.pick([0, 2 ** 32 - 1, 2 ** 32, -1, 1.5, '5']) }),
  jobTake: () => ({ o: jobId(), t: A.pick(['12,-34', '-1,2', '123456,1', '1;2']), p: A.pick([5, 4, 1_000_000, 1_000_001, 7.5]) }),
  jobDone: () => ({ o: jobId() }),
  jobDrop: () => ({ o: jobId() }),
  seaMeet: () => ({ s: A.pick([3, -1]), c: A.pick([0, 63, 64]), x: A.pick([0, 8191, 8192, -8191, -8192]), y: A.pick([5, 1.5]), w: A.pick([0, 15, 16]) }),
  seaShot: () => ({
    s: A.pick([3, 2 ** 32]),
    u: A.pick([1, 0, 2 ** 53]),
    d: A.pick([0, 3, 4]),
    l: A.pick([0, 3, 4]),
    v: A.pick([9, -1]),
    z: A.pick([[0], [0, 1, 2], [], [3], Array(9).fill(1), 'x']),
    p: A.pick([[1, 2, 3, 4.5], [1, 2, 3], [1, 2, 3, 'x'], null]),
  }),
  seaTake: () => ({ s: A.pick([3, -3]) }),
  seaCask: () => ({ s: A.pick([3, 0.5]), n: A.pick([0, 3, 4]) }),
  seaClaim: () => ({ s: A.pick([3, 2 ** 32 - 1]), u: A.pick([1, 0, -1]) }),
  taskTake: () => ({ o: jobId(), k: A.pick([0, 3, 4]), p: A.pick([0, 1_000_001]), d: A.pick([1, 5, 0, 6]), x: A.pick([100_000, 100_001]), y: A.pick([-100_000, -100_001]), c: A.pick([-1, 63, -2]) }),
  taskStudy: () => ({ o: jobId(), s: A.pick([0, -1]) }),
  taskHaul: () => ({ o: jobId() }),
  taskDrop: () => ({ o: jobId() }),
};
const acts = [];
for (let i = 0; i < 500; i++) {
  const kind = A.pick(seaKinds);
  let a = goodArgs[kind]();
  if (A.p(0.15)) delete a[A.pick(Object.keys(a))];
  if (i < 3) a = [null, [], 'x'][i];
  a = asJson(a);
  const ok = !!kinds.ACT_KINDS[kind].ok(a && typeof a === 'object' && !Array.isArray(a) ? { ...a, i: '0123456789abcdef' } : a);
  acts.push({ kind, a, ok });
}

mkdirSync(out, { recursive: true });
const write = (file, body) => writeFileSync(join(out, file), JSON.stringify(body));
write('tables.json', tables);
write('wire.json', { records, reads, hits, claims, rolls, hysteresis: [host.SHARE_HYSTERESIS, host.HARBOUR_STAND] });
// the marks' doors on their own
const marks = [];
for (let i = 0; i < 160; i++) {
  const flag = someFlag(), liv = someLivery(), fit = someFittings();
  const hull = M.pick([undefined, 0, 1, 2, 3, 4]);
  const name = M.p(0.8) ? M.pick(NAMES) : M.pick(['A'.repeat(24) + ' B', ' a  b ']);
  const flagCode = M.p(0.3) ? Array.from({ length: M.p(0.9) ? 7 : 6 }, () => M.pick([-1, 0, 1, 3, 15, 39, 40, 63, 64, 2.5])) : shipFlag.flagCode(flag);
  const livCode = M.p(0.3) ? M.pick([M.i(0, (1 << 24) - 1), M.i(1, 0xffff), -1, 1 << 24, 1.5]) : livery.liveryCode(liv);
  const fitCode = M.p(0.3) ? Array.from({ length: M.pick([4, 8, 5]) }, () => M.pick([0, 1, 22, 23, -1, 400, -400, 3, 1.5])) : fittings.fittingsCode(fit);
  const fig = M.pick([0, 3, 8, 9, -1, 1.5, '2', null, undefined]);
  marks.push(asJson({
    flag, flagOut: shipFlag.shipFlagOf(flag), flagCode: shipFlag.flagCode(flag),
    code: flagCode, flagOfCode: shipFlag.flagOfCode(flagCode),
    livery: liv, hull, liveryOut: livery.liveryOf(liv, hull), liveryCode: livery.liveryCode(liv),
    lcode: livCode, liveryOfCode: livery.liveryOfCode(livCode),
    fittings: fit, fittingsOut: fittings.fittingsOf(fit), fittingsCode: fittings.fittingsCode(fit),
    fcode: fitCode, fittingsOfCode: fittings.fittingsOfCode(fitCode),
    fig, figOut: figurehead.figureheadOfCode(fig),
    name, nameOut: fleet.shipNameVerdict(name),
  }));
}
write('csa.json', { records: csaRecords, reads: csaReads, marks });
write('ballistics.json', ballistics);
// the look's reach and bearing on their own, across the pitches and heights the camera gives
const looks = [];
for (let i = 0; i < 400; i++) {
  const pitch = LK.pick([LK.f(-1.6, 1.6), LK.f(-0.1, 0.05), -Math.PI / 2, 0]);
  const h = LK.pick([LK.f(-2, 40), 0.5, 0, 1e-9]);
  const dir = [LK.f(-1, 1), LK.f(-1, 1), LK.f(-1, 1)];
  const q = [LK.f(-0.2, 0.2), LK.f(-1, 1), LK.f(-0.2, 0.2), LK.f(-1, 1)];
  const ql = Math.hypot(...q);
  const rotation = q.map((x) => x / ql);
  const bearing = gunnery.bearingOf(dir, rotation);
  looks.push(encAll({ pitch, h, reach: gunnery.lookReach(pitch, h), dir, rotation, bearing, side: gunnery.sideForBearing(bearing) }));
}
write('guns.json', { guns, flown, looks });
write('helm.json', { helms, laws: helmLaws, turns: turnLaws });
write('damage.json', damages);
write('boards.json', boards);
write('acts.json', acts);
write('serpent.json', { serpents, radii: serpentRadii });
