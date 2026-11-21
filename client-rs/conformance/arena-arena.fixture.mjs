// The arena's rules (src/systems/arena/*.js and the rule parts of src/scenes/arena/ and src/ui/arena/) run over synthetic
// inputs; crates/dfo-arena/tests/arena_rules.rs and arena_text.rs replay each case and compare.
// Every number that is not a plain integer is written as its IEEE bits ({"$f": "<16 hex>"}), so the Rust side compares
// bit for bit. Math.random is never used: each die is wind.js seededRng (mulberry32), which the Rust side ports.
// Daggerfall's name generator is not the arena's: it is replaced (characters/nameHelper.js monsterName and
// characters/personNames.js personName) by a stub that writes its seed, bank and gender, which the Rust tests' NameDraw
// writes the same way - so a case checks which name the arena asks for, not the generator.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { register } from 'node:module';

const HOOKS = `
export async function load(url, ctx, next) {
  const r = await next(url, ctx);
  const stub = (src, name, call) =>
    src.replace('export function ' + name + '(', 'export function ' + name + '(...__a) { return ' + call + '; }\\nfunction __orig_' + name + '(');
  if (url.endsWith('/characters/nameHelper.js'))
    return { ...r, source: stub(String(r.source), 'monsterName', "globalThis.__nameStub('M', __a[2], __a[0])") };
  if (url.endsWith('/characters/personNames.js'))
    return { ...r, source: stub(String(r.source), 'personName', "globalThis.__nameStub('P', __a[0], __a[1])") };
  return r;
}`;
register('data:text/javascript,' + encodeURIComponent(HOOKS));

const S = '../../src/';
const { getSeed } = await import(S + 'formats/dfRandom.js');
globalThis.__nameStub = (k, bank, gender) => `${k}${getSeed()}:${bank}:${gender}`;

const { seededRng } = await import(S + 'systems/wind/wind.js');
const EX = await import(S + 'net/arena/arenaExhibition.js');
const { arenaHash } = EX;
const { enemyDisplayName } = await import(S + 'characters/enemy/enemyBasics.js');
const { dateFromClassicMinutes } = await import(S + 'systems/gameDate.js');
const { arenaSeasonOf, arenaSeasonDay } = await import(S + 'net/arena/arenaLaw.js');
const { ARENA_TEXT } = await import(S + 'systems/arena/arenaText.js');
const L = await import(S + 'systems/arena/arenaLadder.js');
const F = await import(S + 'systems/arena/arenaFighters.js');
const B = await import(S + 'systems/arena/arenaBout.js');
const C = await import(S + 'systems/arena/arenaCrowd.js');
const K = await import(S + 'systems/arena/arenaBook.js');
const G = await import(S + 'systems/arena/arenaLeague.js');
const H = await import(S + 'systems/arena/arenaHerald.js');
const R = await import(S + 'systems/arena/arenaReplay.js');
const D = await import(S + 'systems/arena/arenaBoard.js');
const Gr = await import(S + 'systems/arena/arenaGround.js');
const Q = await import(S + 'systems/arena/arenaQuiver.js');
const Sc = await import(S + 'systems/arena/arenaScore.js');
const So = await import(S + 'systems/arena/arenaSound.js');
const Mv = await import(S + 'systems/arena/arenaMove.js');
const Gate = await import(S + 'scenes/arena/arenaGate.js');
const On = await import(S + 'scenes/arena/arenaOnline.js');
const Hud = await import(S + 'ui/arena/arenaHud.js');

const here = dirname(fileURLToPath(import.meta.url));
const outDir = join(here, 'fixtures', 'arena-arena');
mkdirSync(outDir, { recursive: true });

// ---- numbers as bits ------------------------------------------------------------------------------------------------
if (process.env.ARENA_FIXTURE_TRACE) console.error('section 1', Math.round(performance.now()));
const buf = new DataView(new ArrayBuffer(8));
const bits = (x) => (buf.setFloat64(0, x), buf.getUint32(0).toString(16).padStart(8, '0') + buf.getUint32(4).toString(16).padStart(8, '0'));
/** A value as JSON with every non-integer number (and -0, NaN, the infinities) as its bits; undefined left out. */
function hx(v) {
  if (typeof v === 'number') return Number.isInteger(v) && !Object.is(v, -0) && Math.abs(v) <= 2 ** 53 ? v : { $f: bits(v) };
  if (Array.isArray(v)) return v.map((x) => (x === undefined || typeof x === 'function' ? null : hx(x)));
  if (v instanceof Set) return [...v].map(hx);
  if (v && typeof v === 'object') {
    const o = {};
    for (const [k, x] of Object.entries(v)) if (x !== undefined && typeof x !== 'function') o[k] = hx(x);
    return o;
  }
  return v === undefined ? null : v;
}
const files = {};
function rec(file, f, a, fn) {
  let out;
  try {
    out = fn();
  } catch (e) {
    out = { $throw: String(e?.message ?? e) };
  }
  (files[file] ??= []).push({ f, a: hx(a), out: hx(out) });
}
const clone = (x) => JSON.parse(JSON.stringify(x ?? null));

// ---- synthetic inputs -------------------------------------------------------------------------------------------------
if (process.env.ARENA_FIXTURE_TRACE) console.error('section 2', Math.round(performance.now()));
const die = seededRng(0xa5e1);
const pickOf = (list) => list[Math.floor(die() * list.length)];
const DAY = 1440, YEAR = 360 * DAY;
const MINUTES = [
  0, -0, -5, 59.9, 60, 8 * 60, 8 * 60 + 59, 9 * 60 + 30, 12 * 60 + 1, 13 * 60 + 30, 16 * 60 + 45, 20 * 60 + 2, 23 * 60 + 59,
  DAY + 13 * 60, 5 * DAY + 20 * 60 + 15, YEAR - 1, YEAR, YEAR + 9 * 60, 3 * YEAR + 100 * DAY + 13 * 60 + 5,
  12566016000 / 60 + 13 * 60, 12566016000 / 60 + YEAR * 2 + 17 * 60 + 30, 1e9, 1e12, NaN, Infinity, -Infinity, 123456.789,
];
for (let i = 0; i < 30; i++) MINUTES.push(Math.floor(die() * 40 * YEAR) + (i % 3 ? 0 : die()));
// a league rolls season by season up to now (each season's roster played out), so its cases stay within 3E 425
const BASE = 12566016000 / 60;
const LM = [0, -5, 59.9, 8 * 60, 13 * 60 + 30, 23 * 60 + 59, YEAR + 9 * 60, NaN, BASE + 13 * 60, BASE + 20 * DAY + 9 * 60 + 0.5,
  BASE + 2 * YEAR + 17 * 60 + 30, BASE + 3 * YEAR + 200 * DAY + 13 * 60, BASE + 5 * YEAR + 359 * DAY + 23 * 60 + 59];
const LADDERS = [
  null, undefined, 7, 'x', [], {},
  { tier: 3, won: 2, paid: 450, champs: [true, true, true], grand: false, record: { wins: 12, losses: 3, streak: 4, best: 6, purses: 1234 } },
  { tier: 9, won: 3, champs: Array(10).fill(true), grand: true, record: { wins: 50 } },
  { tier: 9, won: 0, champs: [true, true, true, true, true, true, true, true, true, false], grand: false },
  { tier: '4', won: '1', paid: '9.7', champs: 'no', grand: 'yes', record: { wins: -3, losses: 1e12, yields: NaN, falls: 2.5 } },
  { tier: 12, won: 7, champs: [1, 0, 'x', null, true], record: null },
  { tier: -1, won: -1 },
  { tier: 0, won: 3, champs: [] },
  { tier: 5, won: 3, champs: [true, true, true, true, true] },
  { v: 1, tier: 2, won: 1, paid: 0 },
];
for (let i = 0; i < 12; i++)
  LADDERS.push({
    tier: Math.floor(die() * 10),
    won: Math.floor(die() * 4),
    paid: Math.floor(die() * 5000),
    champs: Array.from({ length: 10 }, () => die() < 0.5),
    grand: die() < 0.2,
    record: { wins: Math.floor(die() * 90), losses: Math.floor(die() * 40), yields: 2, falls: 3, ringouts: 1, purses: Math.floor(die() * 9000), streak: Math.floor(die() * 6), best: Math.floor(die() * 9) },
  });

// ---- the ladder -------------------------------------------------------------------------------------------------------
if (process.env.ARENA_FIXTURE_TRACE) console.error('section 3', Math.round(performance.now()));
rec('ladder', 'newArenaLadder', [], () => L.newArenaLadder());
for (const raw of LADDERS) {
  rec('ladder', 'arenaLadderRestore', [raw ?? null], () => L.arenaLadderRestore(raw));
  rec('ladder', 'arenaLadderSnapshot', [raw ?? null], () => L.arenaLadderSnapshot(raw));
  const l = L.arenaLadderRestore(raw);
  rec('ladder', 'nextLadderBout', [raw ?? null], () => L.nextLadderBout(l));
  rec('ladder', 'ladderTitle', [raw ?? null], () => L.ladderTitle(l));
  rec('ladder', 'ladderTitles', [raw ?? null], () => L.ladderTitles(l));
  rec('ladder', 'practiceBout', [raw ?? null], () => L.practiceBout(l));
  for (const [won, how, purse] of [[true, 'fall', 120], [false, 'yield', 0], [true, 'judges', 99.5], [false, 'fall', NaN], [true, '', -4]])
    rec('ladder', 'ladderAfter', [raw ?? null, won, how, purse], () => L.ladderAfter(raw, { won, how, purse }));
  const champs = [
    { season: 412, name: 'Hjalti', home: 'Wayrest', banner: 'red' },
    { season: 413, name: 'Ysolde', home: 'Sentinel', banner: 'blue' },
    { season: 414, name: 'Nobody', home: 'Nowhere', banner: 'green' },
  ];
  rec('ladder', 'hallOfChampions', [raw ?? null, 'Aldric', champs], () => L.hallOfChampions(raw, 'Aldric', champs));
  rec('ladder', 'hallOfChampions', [raw ?? null, '', []], () => L.hallOfChampions(raw, '', []));
}
for (const gm of MINUTES) {
  rec('ladder', 'exhibitionFor', [gm], () => EX.exhibitionFor(gm));
  rec('ladder', 'nextExhibitionHour', [gm], () => L.nextExhibitionHour(gm));
}
for (const [n, salt] of [[0, 0], [1, 0], [7, 3], [-1, 9], [2 ** 31, 1], [123456789, 0x100], [3.7, 2.2], [NaN, NaN], [1e15, -5]])
  rec('ladder', 'arenaHash', [n, salt], () => arenaHash(n, salt));
for (const seed of [0, 1, 0xdeadbeef, -1, 2 ** 32 + 5, 3.9]) {
  const r = seededRng(seed);
  rec('ladder', 'seededRng', [seed], () => Array.from({ length: 8 }, r));
}
for (let m = 0; m < 300; m += 7) rec('ladder', 'enemyDisplayName', [m], () => enemyDisplayName(m) ?? null);
for (const name of ['Warrior', 'Mage', 'Nightblade', 'Knight', 'Barbarian', 'Rat', '', 'warrior', 'Battlemage', 'Spellsword'])
  rec('ladder', 'playerMobileOf', [name], () => R.playerMobileOf({ career: { name } }));
rec('ladder', 'playerMobileOf', [null], () => R.playerMobileOf(null));

// ---- fighters ---------------------------------------------------------------------------------------------------------
if (process.env.ARENA_FIXTURE_TRACE) console.error('section 4', Math.round(performance.now()));
const MOBILES = [0, 3, 6, 7, 14, 21, 24, 26, 28, 30, 32, 128, 130, 133, 135, 139, 142, 145, 999];
for (const seed of [0, 77, 0xffffffff, -9, 3.5]) for (let i = 0; i < 3; i++) for (const mob of MOBILES)
  rec('fighters', 'fighterIdentity', [seed, i, mob], () => F.fighterIdentity(seed, i, mob));
for (const [s, per] of [[2, [1, 1]], [2, [2, 3]], [3, [1, 1, 1]], [4, [2, 1, 3, 1]], [1, [1]], [2, [0, 2]], [6, [1, 1, 1, 1, 1, 1]]])
  rec('fighters', 'boutMarks', [s, per], () => F.boutMarks(s, per));
for (const m of [[3, 1], [-3, -1], [0, 0], [-0, 2], [2.5, -7.25]]) rec('fighters', 'boutGateOf', [m], () => F.boutGateOf(m));

// ---- the bout and its crowd, played -------------------------------------------------------------------------------------
if (process.env.ARENA_FIXTURE_TRACE) console.error('section 5', Math.round(performance.now()));
function boutSim(spec) {
  const r = seededRng(spec.seed);
  const out = [];
  let b;
  try {
    b = B.newBout(spec.init);
  } catch (e) {
    return { $throw: String(e.message) };
  }
  const c = C.newCrowd({ fighters: spec.init.fighters, beasts: spec.beasts, base: spec.base });
  const share = (id) => B.fighterShare(B.boutFighter(b, id));
  let last = spec.init.now;
  for (const op of spec.ops) {
    let ret = null;
    const [k, ...a] = op;
    if (k === 'tick') B.boutTick(b, a[0], r), (last = a[0]);
    else if (k === 'hit') ret = B.boutHit(b, a[0]);
    else if (k === 'miss') ret = B.boutMiss(b, { from: a[0], now: a[1] });
    else if (k === 'fell') ret = B.boutFell(b, a[0], a[1]);
    else if (k === 'yield') ret = B.boutYield(b, a[0], a[1]);
    else if (k === 'pos') ret = B.boutPos(b, a[0], a[1]);
    else if (k === 'health') ret = B.boutHealth(b, a[0], a[1]);
    else if (k === 'marks') ret = B.boutAtMarks(b, a[0], a[1]);
    else if (k === 'shout') ret = C.crowdShout(c, a[0], a[1], a[2]);
    const evs = B.takeBoutEvents(b);
    const heard = [];
    for (const e of evs) {
      heard.push(C.crowdHear(c, e, { share, title: !!spec.title, now: last }));
      heard.push(C.crowdBark(c, e, last, r));
    }
    C.crowdTick(c, 0.25);
    // written now: the bout and the crowd go on changing
    out.push(hx({
      ret: ret ?? null,
      evs,
      heard,
      b: { ...b, events: undefined },
      c,
      tl: B.boutTimeLeft(b, last),
      call: B.callMs(b),
      live: B.boutLive(b),
      before: B.boutBefore(b),
      over: B.boutOver(b),
      standing: B.standingSides(b),
      tallies: B.boutTallies(b),
      darling: C.darlingOf(c) ?? null,
      villain: C.villainOf(c) ?? null,
      hop: C.crowdHop(c, last),
      sides: [B.sideNames(b, 0), B.otherNames(b, 0), B.sideNames(b, 1)],
      hud: out.length % 4 ? null : Hud.arenaHudModel(b, c, last, spec.hud ?? {}),
      hudYou: out.length % 4 !== 1 ? null : Hud.arenaHudModel(b, c, last, { you: spec.init.fighters[0].id, stamina: 0.4567, bark: 'Hah!', teams: { [spec.init.fighters[0].id]: 'red', [spec.init.fighters[1].id]: 'green' } }),
      throws: C.verdictThrows(c, b.result?.winners ?? [], b.result?.losers ?? []),
      score: Sc.arenaScoreFor(b.phase, b.phaseAt, last),
    }));
  }
  return out;
}
function makeOps(seed, f) {
  const r = seededRng(seed);
  const ids = f.map((x) => x.id);
  const ops = [];
  let t = 1000;
  for (let i = 0; i < 30; i++) {
    t += Math.floor(r() * 900) + (r() < 0.1 ? 0.5 : 0);
    const id = ids[Math.floor(r() * ids.length)];
    const to = ids[Math.floor(r() * ids.length)];
    const x = r();
    if (x < 0.4) ops.push(['tick', t]);
    else if (x < 0.62) ops.push(['hit', { from: id, to, dmg: Math.floor(r() * 30), health: r() < 0.7 ? Math.floor(r() * 120) - 5 : undefined, crit: r() < 0.2, now: t }]);
    else if (x < 0.7) ops.push(['miss', id, t]);
    else if (x < 0.73) ops.push(['fell', id, t]);
    else if (x < 0.76) ops.push(['yield', id, t]);
    else if (x < 0.85) ops.push(['pos', id, r() < 0.1 ? null : [(r() - 0.5) * 40, (r() - 0.5) * 40]]);
    else if (x < 0.9) ops.push(['health', id, Math.floor(r() * 130) - 10]);
    else if (x < 0.96) ops.push(['marks', id, t]);
    else ops.push(['shout', r() < 0.5 ? 1 : -1, Math.floor(r() * 5), t]);
  }
  return ops;
}
const RING = { centre: [0, 0], radius: 12 };
const BOUTS = [
  { id: 'a', fighters: [{ id: 'you', side: 0, maxHealth: 100, ai: false, home: 'Daggerfall' }, { id: 'o1', name: 'Orc', side: 1, maxHealth: 80, temper: 0.9 }] },
  { id: 'b', kind: 'ladder', tier: 4, label: 'bout 2 of 3', fighters: [{ id: 'you', side: 0, maxHealth: 60, health: 30, ai: false }, { id: 'x', side: 1, maxHealth: 70, temper: 0.1, home: 'Sentinel', epithet: 'the Grim' }] },
  { id: 'c', kind: 'melee', fighters: [{ id: 'p', side: 0, maxHealth: 50 }, { id: 'q', side: 1, maxHealth: 55 }, { id: 'r', side: 2, maxHealth: 40, temper: 2 }] },
  { id: 'd', kind: 'champion', judgesFloor: 0.3, limitMs: 30000, fighters: [{ id: 'you', side: 0, maxHealth: 90, ai: false }, { id: 'e1', side: 1, maxHealth: 40 }, { id: 'e2', side: 1, maxHealth: 40 }] },
  { id: 'e', kind: 'grand', fighters: [{ id: 'one', side: 0, maxHealth: 20 }, { id: 'two', side: 0, maxHealth: 20 }] },
  { id: 'f', fighters: [{ id: 'solo', side: 0, maxHealth: 20 }] },
  { id: 'g', limitMs: 8000, judgesFloor: 7, fighters: [{ id: 'm', side: 0.5, maxHealth: 2.7, temper: -1 }, { id: 'n', side: 1, maxHealth: 0 }] },
];
let bi = 0;
for (const bo of BOUTS) {
  const init = { ring: RING, now: 1000, ...bo };
  for (const seed of [11]) {
    const spec = { init, seed, ops: makeOps(seed + bi, bo.fighters), beasts: bi === 2, base: bi === 3 ? 0.3 : 0, title: bi === 3, hud: bi === 1 ? { quiet: true } : { stands: { ready: bi % 2 === 0 } } };
    rec('bout', 'boutSim', [spec], () => boutSim(spec));
  }
  bi++;
}
for (const [t, h] of [[0.5, 0.1], [0.9, 0.5], [0, 0], [1, 1], [0.3, 0.14]]) {
  const r = seededRng(Math.floor(t * 1000));
  rec('bout', 'aiYields', [t, h, Math.floor(t * 1000)], () => Array.from({ length: 6 }, () => B.aiYields(t, h, r)));
}
const TALLY = (side, dealt, hits, misses, standing = true) => ({ side, dealt, hits, misses, standing });
for (const sides of [
  [TALLY(0, 10, 2, 1), TALLY(1, 10, 2, 1)],
  [TALLY(0, 10, 2, 1), TALLY(1, 12, 2, 1)],
  [TALLY(0, 10, 3, 1), TALLY(1, 10, 2, 1)],
  [TALLY(0, 10, 2, 0), TALLY(1, 10, 2, 5)],
  [TALLY(0, 0, 0, 0), TALLY(1, 0, 0, 0), TALLY(2, 0, 0, 1)],
  [TALLY(0, 5, 1, 1, false), TALLY(1, 3, 1, 1)],
  [],
])
  rec('bout', 'judgeBout', [sides], () => B.judgeBout(sides));
for (const [base, fav] of [[100, 0], [100, 1], [100, -1], [77, 0.33], [0, 0.5], [250, NaN], [99.5, 2], [1e6, -0.4]])
  rec('bout', 'boutPurse', [base, fav], () => B.boutPurse(base, fav));

// ---- the crowd's own -------------------------------------------------------------------------------------------------
if (process.env.ARENA_FIXTURE_TRACE) console.error('section 6', Math.round(performance.now()));
for (const m of [-1, -0.7, -0.4, -0.2, 0, 0.1, 0.3, 0.6, 0.95, 1, NaN, -0.35, 0.35, 0.65])
  rec('crowd', 'moodBand', [m], () => C.moodBand(m)), rec('crowd', 'crowdFlipFps', [m], () => C.crowdFlipFps(m));
for (const o of [{}, { kind: 'ladder', tier: 3 }, { kind: 'ladder', tier: 12 }, { kind: 'champion', tier: 9, champion: true }, { grand: true }, { kind: 'melee', tier: -2 }, { kind: 'exhibition', tier: 5, champion: true }])
  rec('crowd', 'crowdCount', [o.kind ?? 'exhibition', o.tier ?? 0, !!o.champion, !!o.grand], () => C.crowdCount(o));
for (const b of ['red', 'blue', 'green', '']) rec('crowd', 'crowdWash', [b], () => C.crowdWash(b));
for (const x of [-1, 0, -0, 3, NaN]) rec('crowd', 'crowdHalfOf', [x], () => C.crowdHalfOf(x));
for (const [fs, teams] of [
  [[{ id: 'a', side: 0 }, { id: 'b', side: 1 }], { a: 'red', b: 'blue' }],
  [[{ id: 'a', side: 0 }, { id: 'b', side: 1 }, { id: 'c', side: 1 }], { b: 'green', c: 'red' }],
  [[{ id: 'a', side: 2 }, { id: 'b', side: 0 }], { a: 'red', b: 'blue' }],
  [[], {}],
])
  rec('crowd', 'crowdHalves', [fs, teams], () => C.crowdHalves(fs, teams));
const seats = Array.from({ length: 40 }, (_, i) => ({ x: i * 0.5, y: i % 3, z: -i, best: i % 4 === 0 }));
for (const seed of [1, 99]) {
  const r = seededRng(seed);
  rec('crowd', 'seatPeople', [seats, seed], () => C.seatPeople(seats, r));
}
{
  const audio = {
    samplesOf: () => new Float32Array(64).map((_, i) => Math.sin(i)),
    registerSamples: () => true,
    plays: [],
    playOneShot(k, v, p) {
      this.plays.push(p === undefined ? [k, v] : [k, v, p]);
    },
  };
  const sound = So.createArenaSound(audio);
  const real = Math.random;
  for (const seed of [5, 6]) {
    const r = seededRng(seed);
    Math.random = r;
    const list = ['cheer', 'roar', 'boo', 'applause', 'gasp', 'groan', 'drums', 'drumsCall', 'bell', 'fanfare', 'title', 'gasp', 'nope'].map((s, i) => ({ s, v: (i + 1) / 9 }));
    for (const near of [1, 0.5, 0, NaN, 2]) {
      audio.plays = [];
      sound.cue(list, near);
      rec('crowd', 'cuePlays', [list, near, seed], () => audio.plays);
    }
    Math.random = real;
  }
  for (const [m, n] of [[0, 1], [1, 1], [-1, 0.5], [0.3, 2], [NaN, 1], [0.2, -1]]) rec('crowd', 'bedGain', [m, n], () => So.bedGain(m, n));
}

// ---- small laws ------------------------------------------------------------------------------------------------------
if (process.env.ARENA_FIXTURE_TRACE) console.error('section 7', Math.round(performance.now()));
for (const q of [
  { questName: null },
  { questName: 'A0C00Y00', inArenaLevel: true },
  { questName: Gr.ARENA_GROUND_QUESTS[0], inArenaLevel: true },
  { questName: Gr.ARENA_GROUND_QUESTS[0], feet: [1, 0, 1], centre: [0, 0, 0] },
  { questName: Gr.ARENA_GROUND_QUESTS[0], feet: [500, 0, 1], centre: [0, 0, 0] },
  { questName: Gr.ARENA_GROUND_QUESTS[Gr.ARENA_GROUND_QUESTS.length - 1], feet: [1, 0, 1], centre: null },
  { questName: Gr.ARENA_GROUND_QUESTS[0].toLowerCase(), feet: [1, 0, 1], centre: [0, 0, 0] },
])
  rec('small', 'keptOffArenaGround', [q.questName ?? null, q.feet ?? null, q.centre ?? null, !!q.inArenaLevel], () => Gr.keptOffArenaGround(q));
const ITEMS = [
  [],
  [{ templateIndex: 131, stackCount: 20 }, { templateIndex: 131, stackCount: 5 }, { templateIndex: 561, stackCount: 7 }],
  [{ templateIndex: 131 }, { templateIndex: 131, stackCount: -4 }, { templateIndex: 131, stackCount: 3, timeForItemToDisappear: 50 }, { templateIndex: 131, stackCount: 3, questItem: true }, { templateIndex: 9 }],
  [{ templateIndex: 561, stackCount: 2.5 }],
];
for (const items of ITEMS) {
  const mark = Q.markQuiver(items);
  rec('small', 'markQuiver', [items], () => mark.map((m) => ({ template: m.template, count: m.count, proto: items.findIndex((it) => JSON.stringify(it) === JSON.stringify(m.proto)) })));
  for (const [spent, loosed] of [[[], {}], [[[0, 10]], { 131: 4 }], [[[0, 25], [2, 7]], { 131: 99, 561: 3 }], [[[0, 1]], { 131: 0.5 }]]) {
    const after = clone(items);
    for (const [i, n] of spent) if (after[i]) after[i].stackCount = (after[i].stackCount ?? 1) - n;
    const l = new Map(Object.entries(loosed).map(([k, v]) => [Number(k), v]));
    rec('small', 'refundQuiver', [after, mark.map((m) => ({ template: m.template, count: m.count, proto: items.findIndex((it) => JSON.stringify(it) === JSON.stringify(m.proto)) })), loosed], () =>
      Q.refundQuiver(clone(after), mark, l),
    );
  }
}
for (const ph of [null, 'call', 'walk', 'count', 'fight', 'end', 'verdict', 'heal', 'done', 'odd'])
  for (const [va, now] of [[0, 100], [1000, 5000], [1000, 10001], [1000, 9999], [NaN, 3]])
    rec('small', 'arenaScoreFor', [ph, va, now], () => Sc.arenaScoreFor(ph, va, now));
for (const [mapId, oldKey] of [[0, 0], [1, 2], [0x7fffffff, 263425], [-5, -1], [123456789, 999999], [3.5, 2.25]])
  for (const n of [1, 2, 7, 15])
    rec('small', 'pick', [n, mapId, oldKey], () => Mv.arenaHouseFor({ mapId, oldKey, oldType: 99 }, Array.from({ length: n }, (_, i) => ({ buildingKey: 10 + i, buildingType: 99 })))?.buildingKey - 10);
const SUMS = [
  { buildingKey: 0x040301, buildingType: 17 },
  { buildingKey: 0x050101, buildingType: 17 },
  { buildingKey: 0x050102, buildingType: 18 },
  { buildingKey: 0x020101, buildingType: 5 },
  { buildingKey: 0x060201, buildingType: 20 },
  { buildingKey: 0x060202, buildingType: 21 },
  { buildingKey: -3, buildingType: 17 },
];
for (const [oldType, held] of [[17, []], [18, []], [18, [0x050102]], [5, [0x020101]], [99, [0x050101]], [17, [0x050101, 0x060201, 0x050102]]])
  for (const mapId of [1, 77777])
    rec('small', 'arenaHouseFor', [mapId, 0x040302, oldType, SUMS, held], () => Mv.arenaHouseFor({ mapId, oldKey: 0x040302, oldType }, SUMS, { held: new Set(held) }));
for (const t of [{ itemTemplateIndex: 247, time: 100 }, { itemTemplateIndex: 253, time: 0 }, { itemTemplateIndex: 269, time: 41 }, { itemTemplateIndex: 247.9, time: 'x' }, { itemTemplateIndex: 1, time: 5 }, { itemTemplateIndex: 247, time: -50 }, { itemTemplateIndex: 247, time: Infinity }])
  rec('small', 'droppedLightItem', [t.itemTemplateIndex, typeof t.time === 'number' ? t.time : NaN], () => Mv.droppedLightItem(t));

// ---- the book and the league -------------------------------------------------------------------------------------------
if (process.env.ARENA_FIXTURE_TRACE) console.error('section 8', Math.round(performance.now()));
const BOOKS = [
  null, {}, 'x',
  { owed: 120, won: 300, lost: 50, staked: 400, wagers: [{ hour: 100, side: 0, stake: 50, num: 7, den: 4, names: ['A', 'Z'], status: 'open' }, { hour: 90, side: 1, stake: 20, num: 1, den: 1, names: ['B'], status: 'won', paid: 40 }], seen: [{ hour: 100, side: 1 }, { hour: 80, side: null }] },
  { owed: -5, wagers: [{ hour: 'x' }, null, { hour: 50, side: 3, stake: 1e12, num: 0, den: 0, status: 'bogus' }], seen: 'no' },
];
const LEAGUES = [
  null, {}, 7,
  { since: 412, season: 412, team: 'red', joinedAt: 1000, points: { red: 5, blue: 3 }, laurel: 'blue', seasons: [{ season: 411, red: 9, blue: 4, given: 2 }], bouts: [{ at: 5, tier: 2, label: 'x', opp: 'Orc', won: true, how: 'fall', purse: 50, points: 1 }], book: BOOKS[3] },
  { team: 'blue', left: { banner: 'red', at: 12 }, season: 400, points: { red: 'x', blue: 1e12 } },
  { team: 'green', season: 'x', seasons: 'none', bouts: [null, 3] },
];
for (const raw of [{ season: -4, since: 2e6, joinedAt: 'x', left: 'red', laurel: { banner: 'red', season: 3 } }, { left: { banner: 'pink' }, points: [] }])
  rec('league', 'arenaLeagueRestore', [raw], () => G.arenaLeagueRestore(raw));
for (const raw of LEAGUES) {
  rec('league', 'arenaLeagueRestore', [raw ?? null], () => G.arenaLeagueRestore(raw));
  for (const gm of LM.filter((_, i) => i % 3 === 0 || raw === LEAGUES[3])) {
    const l = G.arenaLeagueRestore(raw);
    rec('league', 'rollLeague', [raw ?? null, gm], () => G.rollLeague(l, gm));
    rec('league', 'laurelWorn', [raw ?? null, gm], () => G.laurelWorn(l, gm));
    rec('league', 'laurelBanner', [raw ?? null, gm], () => G.laurelBanner(l, gm) ?? null);
    for (const banner of ['red', 'blue']) {
      rec('league', 'joinRefusal', [raw ?? null, banner, gm], () => G.joinRefusal(l, banner, gm));
      rec('league', 'joinBanner', [raw ?? null, banner, gm], () => G.joinBanner(l, banner, gm));
      rec('herald', 'recruiterChoice', [banner, raw ?? null, gm, gm > 100], () => H.recruiterChoice({ banner, league: l, gameMinutes: gm, window: gm > 100 }));
    }
    rec('league', 'quitBanner', [raw ?? null, gm], () => G.quitBanner(l, gm));
    rec('league', 'leagueStandings', [raw ?? null, gm], () => G.leagueStandings(l, gm));
  }
  for (const o of [
    { gameMinutes: 5000, tier: 3, label: 'bout 1 of 3', opp: 'Orc', won: true, how: 'fall', purse: 120 },
    { gameMinutes: 9e6, tier: 9, champion: true, won: true, purse: 2000, repeat: true },
    { gameMinutes: NaN, tier: 'x', won: false, grand: true, how: 'a very long how string' },
    { gameMinutes: 12566016000 / 60 + 50, tier: 1, won: true, grand: true, opp: 'x'.repeat(200) },
  ])
    rec('league', 'leagueAfterBout', [raw ?? null, o], () => G.leagueAfterBout(raw, o));
  rec('league', 'rosterGrandChampions', [raw ?? null, 12566016000 / 60 + 3 * YEAR], () => G.rosterGrandChampions(G.arenaLeagueRestore(raw), 12566016000 / 60 + 3 * YEAR));
  rec('league', 'rosterGrandChampions', [raw ?? null, 5 * YEAR + 10], () => G.rosterGrandChampions(G.arenaLeagueRestore(raw), 5 * YEAR + 10));
  rec('herald', 'quitAsk', ['red'], () => H.quitAsk('red'));
}
// a non-finite clock gives JS NaN and Infinity dates; the Rust date is whole numbers
for (const gm of MINUTES.filter(Number.isFinite)) {
  rec('league', 'dateFromClassicMinutes', [gm], () => { const d = dateFromClassicMinutes(gm); return { year: d.year, month: d.month, day: d.day }; });
  rec('league', 'seasonOf', [gm], () => G.seasonOf(gm));
  rec('league', 'seasonDayOf', [gm], () => G.seasonDayOf(gm));
}
for (const [s, d] of [[412, 0], [413, 359], [1, 1000], [412, 55.7]]) {
  rec('league', 'leagueRoster', [s, d], () => G.leagueRoster(s, d));
  rec('league', 'rosterTotals', [s, Math.floor(d)], () => G.rosterTotals(s, Math.floor(d)));
}
for (const s of [0, 1, 412, 999]) rec('league', 'seasonFinal', [s], () => G.seasonFinal(s));
for (const [t, tier, ch] of [[0.5, 0, false], [0.9, 9, true], [0, 5, false], [1, 3, true], [0.33, 7, false]])
  rec('league', 'rosterWinChance', [t, tier, ch], () => G.rosterWinChance(t, tier, ch));
for (const w of [true, false]) for (const ch of [true, false]) for (const gr of [true, false]) for (const rp of [true, false])
  rec('league', 'boutPoints', [w, ch, gr, rp], () => G.boutPoints({ won: w, champion: ch, grand: gr, repeat: rp }));

rec('book', 'newArenaBook', [], () => K.newArenaBook());
for (const raw of BOOKS) rec('book', 'bookRestore', [raw ?? null], () => K.bookRestore(raw));
for (const p of [0, 0.01, 0.1, 0.25, 0.33, 0.5, 0.6, 0.75, 0.9, 0.99, 1, NaN, -1])
  rec('book', 'priceFor', [p], () => K.priceFor(p) ?? null);
for (const pr of [null, [1, 1], [7, 4], [1, 3], [11, 10]]) rec('book', 'oddsText', [pr], () => K.oddsText(pr));
for (const [st, pr] of [[10, [1, 1]], [55, [7, 4]], [999, [1, 3]], [13, [11, 10]]]) rec('book', 'payoutFor', [st, pr], () => K.payoutFor(st, pr));
const EXES = MINUTES.map((gm) => [gm, EX.exhibitionFor(gm)]).filter((x) => x[1]);
for (const [exGm, ex] of EXES.slice(0, 4)) {
  rec('book', 'exhibitionOdds', [exGm], () => K.exhibitionOdds(ex));
  rec('book', 'exhibitionRecord', [exGm, 0], () => K.exhibitionRecord(ex, 0));
  rec('book', 'exhibitionRecord', [exGm, 1], () => K.exhibitionRecord(ex, 1));
  rec('book', 'houseOutcome', [exGm], () => K.houseOutcome(ex));
  for (const raw of BOOKS) {
    const book = K.bookRestore(raw);
    for (const [stake, gold, begun, side] of [[50, 100, false, 0], [5, 100, false, 1], [5000, 1e5, false, 0], [50, 10, false, 1], [50, 100, true, 0], [NaN, 100, false, null], [100, 100, false, 1]]) {
      rec('book', 'wagerRefusal', [raw ?? null, exGm, stake, gold, begun, side], () => K.wagerRefusal(book, ex, stake, { gold, begun, side }));
      rec('book', 'placeWager', [raw ?? null, exGm, side ?? 0, stake, gold, begun, exGm + 5], () => K.placeWager(raw, ex, side ?? 0, stake, { gold, begun, gameMinutes: exGm + 5 }));
    }
    for (const [gold, begun, atGate] of [[0, false, true], [500, false, true], [500, true, false]])
      rec('book', 'exhibitionCard', [raw ?? null, exGm, gold, begun, atGate], () => K.exhibitionCard({ book: raw }, ex, exGm, { gold, begun, atGate }));
  }
}
rec('book', 'wagerRefusal', [null, null, 50, 100, false, 0], () => K.wagerRefusal(K.newArenaBook(), null, 50, { gold: 100 }));
for (const raw of BOOKS) {
  const book = K.bookRestore(raw);
  for (const hour of [100, 90, 80, 5]) {
    rec('book', 'wagerOn', [raw ?? null, hour], () => K.wagerOn(book, hour) ?? null);
    rec('book', 'bookSaw', [raw ?? null, hour], () => K.bookSaw(book, hour));
    for (const side of [0, 1, null, 'x']) rec('book', 'bookVerdict', [raw ?? null, hour, side], () => K.bookVerdict(raw, hour, side));
  }
  for (const [gm, live] of [[100 * 60, null], [101 * 60, null], [101 * 60, 100], [5, null], [1e7, 3]])
    rec('book', 'settleBook', [raw ?? null, gm, live], () => K.settleBook(raw, gm, { liveHour: live }));
  rec('book', 'collectWinnings', [raw ?? null], () => K.collectWinnings(raw));
  rec('book', 'bookLines', [raw ?? null], () => K.bookLines({ book: raw }));
  for (const gm of LM.slice(0, 8))
    for (const [gold, begun, window] of [[0, false, true], [300, false, false], [300, true, true]])
      rec('book', 'bookmakerChoice', [raw ?? null, gm, gold, begun, window], () => K.bookmakerChoice({ league: { book: raw }, gameMinutes: gm, gold, begun, window }));
}
for (const w of [
  { hour: 100, side: 0, stake: 50, num: 7, den: 4, names: ['A', 'B'], status: 'open' },
  { hour: 9, side: 1, stake: 20, num: 1, den: 1, names: ['A', 'B'], status: 'won', paid: 40 },
  { hour: 9, side: 1, stake: 20, num: 1, den: 1, names: ['A', ''], status: 'lost' },
  { hour: 9, side: 1, stake: 20, num: 1, den: 1, status: 'draw' },
])
  rec('book', 'wagerLine', [K.bookRestore({ wagers: [w] }).wagers[0]], () => K.wagerLine(K.bookRestore({ wagers: [w] }).wagers[0]));
for (const [name, price, gold] of [['Orc', '7 to 4', 2000], ['X', 'evens', 30], ['Y', '1 to 3', 0], ['Z', 'evens', 99.5]])
  rec('book', 'stakeChoice', [name, price, gold], () => K.stakeChoice({ name, price, gold }));

// ---- the herald ------------------------------------------------------------------------------------------------------
if (process.env.ARENA_FIXTURE_TRACE) console.error('section 9', Math.round(performance.now()));
// JS greets with no line (undefined) on a NaN clock; the Rust lines are strings
for (const gm of LM.filter(Number.isFinite))
  for (const [raw, lraw, hs, win, rp, fought, cb] of [
    [null, null, 1, true, 0, false, null],
    [LADDERS[6], LEAGUES[3], 0.4, false, 3, false, ['Orc', 'Elf']],
    [LADDERS[7], LEAGUES[4], 0.5, true, 1, true, ['A', 'B']],
    [LADDERS[9], null, NaN, true, 0, true, null],
  ])
    rec('herald', 'heraldChoice', [gm, cb, raw, hs, win, lraw, rp, fought], () =>
      H.heraldChoice({ gameMinutes: gm, cityBout: cb ? { a: cb[0], b: cb[1] } : null, ladder: raw ? L.arenaLadderRestore(raw) : null, healthShare: hs, window: win, league: lraw ? G.arenaLeagueRestore(lraw) : null, replays: rp, fought }),
    );

// ---- the replay ------------------------------------------------------------------------------------------------------
if (process.env.ARENA_FIXTURE_TRACE) console.error('section 10', Math.round(performance.now()));
function replaySim(spec) {
  const r = seededRng(spec.seed);
  const Rr = R.newRecording({ t0: spec.t0, fighters: spec.fighters, next: spec.next, sides: spec.sides, at: spec.at });
  const steps = [];
  let t = spec.t0;
  const n = spec.fighters.length;
  const pos = spec.fighters.map((_, i) => [i * 2 - 1, 0, 0]);
  for (let k = 0; k < spec.ticks; k++) {
    t += Math.floor(r() * 300) + 20;
    for (const p of pos) {
      if (r() < 0.6) (p[0] += (r() - 0.5) * 2), (p[1] += (r() - 0.5) * 2), (p[2] += (r() - 0.5) * 1.5);
      if (r() < 0.02) p[0] += 30;
    }
    const poses = pos.map((p) => (r() < 0.1 ? null : [...p]));
    const health = pos.map(() => (r() < 0.5 ? null : [Math.floor(r() * 100), r() < 0.1 ? 0 : 100]));
    R.recordTick(Rr, t, poses, health);
    steps.push(['tick', t, poses, health]);
    if (r() < 0.3) {
      const id = spec.fighters[Math.floor(r() * n)].id;
      R.recordStrike(Rr, t, id);
      steps.push(['strike', t, id]);
    }
    if (r() < 0.2) {
      const e = { k: pickOf(['call', 'fight', 'hit', 'crit', 'yield', 'fall', 'verdict', 'count', 'nope']), at: t - 5, a: spec.fighters[Math.floor(r() * n)].id, b: r() < 0.5 ? spec.fighters[0].id : undefined, dmg: r() < 0.5 ? Math.floor(r() * 30) : undefined, n: r() < 0.3 ? 2 : undefined, side: r() < 0.3 ? (r() < 0.5 ? null : 1) : undefined, how: r() < 0.3 ? 'fall' : undefined };
      R.recordEvent(Rr, e);
      steps.push(['event', e]);
    }
  }
  const res = spec.result ? { side: spec.result[0], how: spec.result[1] } : null;
  const fin = R.finishRecording(Rr, res);
  steps.push(['finish', spec.result]);
  const out = { fin, poses: fin ? R.decodePoses(fin) : null, ok: R.replayOk(fin), bytes: fin ? R.replayBytes(fin) : 0, id: fin ? R.replayBoutId(fin) : null };
  if (fin) {
    const feed = R.replayFeed(fin, { t0: 5000, centre: [10, 0, -4], limitMs: 120000 });
    const words = [];
    for (let tt = 5000; tt <= 5000 + feed.end + 200; tt += 377) words.push(feed.due(tt));
    out.feed = { first: feed.first, st: feed.st, end: feed.end, words, yaw: [0, 1, 2].map((i) => feed.yawAt(i, 5000 + i * 999)) };
  }
  return { steps, out };
}
const RF = (id, i) => ({ id, name: i === 1 ? undefined : `F${i}`, side: i % 2, mobile: 128 + i, gender: i ? 'f' : 'm', home: 'Daggerfall', epithet: 'the X', health: 50, maxHealth: 100 });
for (const [seed, nf, ticks, next, sides, result] of [
  [1, 2, 40, { tier: 3, bout: 2, label: 'bout 2 of 3', tierName: 'Brawler' }, ['red', null], [0, 'fall']],
  [2, 3, 50, null, [null, 'blue'], [null, 'judges']],
  [3, 2, 0, null, [null, null], null],
  [4, 6, 60, { tier: 9, champion: true, grand: true, free: true, beasts: true }, ['red', 'blue'], [1, 'yield']],
  [5, 9, 16, null, [null, null], [0, 'ringout']],
])
{
  const spec = { seed, fighters: Array.from({ length: nf }, (_, i) => RF('id' + i, i)), ticks, next, sides, result, t0: 1000, at: 4242 };
  rec('replay', 'replaySim', [spec], () => replaySim(spec));
}
for (const s of ['', 'AAEC', 'AP8=', '/w==', 'aGVsbG8gd29ybGQ=', 'bad!', 'abc', 'YWJj', 'YQ==']) rec('replay', 'fromBase64', [s], () => { const b = R.fromBase64(s); return b ? [...b] : null; });
for (const bytes of [[], [0], [255, 254], [1, 2, 3], [104, 101, 108, 108, 111]]) rec('replay', 'toBase64', [bytes], () => R.toBase64(new Uint8Array(bytes)));
for (const i of [0, 1, 9, 10, 35, 36, 100]) rec('replay', 'replayId', [i], () => R.replayId(i));
for (const raw of [null, 5, [], [{}], [{ v: 1, at: 'x' }]]) rec('replay', 'arenaReplaysRestore', [raw], () => R.arenaReplaysRestore(raw));
for (const r of [null, {}, { v: 99 }, 'x']) rec('replay', 'replayOk', [r], () => R.replayOk(r));

// ---- the board -------------------------------------------------------------------------------------------------------
if (process.env.ARENA_FIXTURE_TRACE) console.error('section 11', Math.round(performance.now()));
const realNow = Date.now;
Date.now = () => 1_790_000_000_000;
for (const list of [[], [{ mobile: 128, level: 3 }], [{ mobile: 3 }, { mobile: 7, level: 12, elite: true }]]) rec('board', 'opponentLine', [list], () => D.opponentLine(list));
for (const gm of MINUTES) rec('board', 'arenaDate', [gm], () => D.arenaDate(gm));
for (const n of [-1, 0, 1, 5, 13, 26, 39, 40, 41, NaN, 2.5]) rec('board', 'ladderTitleOfReached', [n], () => D.ladderTitleOfReached(n) ?? null);
for (const s of [0, 1.7e9, 1_790_000_000, 2e9, -5]) rec('board', 'arenaSeason', [s], () => [arenaSeasonOf(s), arenaSeasonDay(s)]);
const { arenaLadderOf, ARENA_SEASON_EPOCH_S, ARENA_SEASON_S } = await import(S + 'net/arena/arenaLaw.js');
const atS = (n, d = 1) => ARENA_SEASON_EPOCH_S + (n - 1) * ARENA_SEASON_S + (d - 1) * 86400 + 3600;
const ROWS = (k, extra) => Array.from({ length: k }, (_, i) => ({ rank: i + 1, name: `R${i}`, banner: i % 3 ? (i % 2 ? 'red' : 'blue') : undefined, you: i === 2, ...extra(i) }));
/** The service's board (server-account/src/arena.js arenaBoardOf's shape). */
function boardOf(me = {}, o = {}) {
  return {
    season: 4, day: 12, endsAt: 0, champion: null,
    pvp: { rows: ROWS(4, (i) => ({ rating: 1100 - i * 30, wins: 9 - i, losses: i, draws: i % 2 })), pinned: { rank: 17, name: 'Me', rating: 990, wins: 1, losses: 3, draws: 0, you: true }, total: 40 },
    pve: { rows: ROWS(3, (i) => ({ reached: [40, 13, 2][i], losses: i })), pinned: null, total: 3 },
    fast: { rows: [{ rank: 1, name: 'Ivo', days: 9, at: atS(2, 30) }, { rank: 2, name: 'Ceryn', days: 21, at: atS(4, 3) }, { rank: 3, name: 'Old', days: 40 }], pinned: null, total: 3 },
    team: { standings: { red: 3, blue: 5 }, last: { season: 3, red: 9, blue: 4, winner: 'red' }, laurel: 'red', members: { red: 1, blue: 1 }, rosters: { red: { rows: ROWS(2, (i) => ({ points: 9 - i, wins: 3, title: i ? null : 'Champion' })), pinned: null, total: 2 }, blue: { rows: [], pinned: { rank: 5, name: 'Me', points: 1, you: true }, total: 5 } } },
    hall: [{ name: 'Ceryn', at: atS(4, 3), title: null, glyphs: [] }, { name: 'Ivo', at: atS(2, 30), title: null, glyphs: [] }, { name: 'Me', at: 0 }],
    me: {
      ladder: arenaLadderOf(Array.from({ length: 6 }, (_, k) => ({ tier: Math.floor(k / 4), bout: k % 4 })), { wins: 6, losses: 2, best: 4 }),
      pvp: { rating: 1016, wins: 1, losses: 0, draws: 0, bouts: 1 }, rank: 3, banner: 'red', points: 7, grand: false, champion: false,
      ...me,
    },
    ...o,
  };
}
const RECENT = [
  { at: atS(4, 12), kind: 'pvp', won: true, how: 'fall', rating: { before: 1000, after: 1016 }, rated: true, opponent: { name: 'Brann', title: null, glyphs: [] }, points: 2 },
  { at: atS(4, 11), kind: 'pve', tier: 1, step: 3, won: true, how: 'yield', points: 3 },
  { at: atS(4, 11), kind: 'pve', tier: 1, step: 1, won: false, how: 'judges', points: 0 },
  { at: atS(4, 10), kind: 'pvp', won: null, how: 'draw', rated: false, opponent: { name: 'Gwyn' }, points: 0 },
  { at: atS(4, 9), kind: 'pvp', won: true, how: 'forfeit', rating: { before: 990, after: 1000 }, opponent: { name: 'Hal' }, points: 2 },
  { at: atS(3, 50), kind: 'pve', tier: 9, step: 3, won: false, how: 'fall', points: 0 },
];
const ONLINE_BOARDS = [
  null,
  boardOf({ record: { pveWins: 31, pveLosses: 5, pvpWins: 12, pvpLosses: 7, pvpDraws: 2, best: 9 }, recent: RECENT }),
  boardOf({ banner: null, points: 0, grand: true, champion: true }, { season: 1, champion: { name: 'Ivo' }, team: { standings: { red: 4, blue: 4 }, last: null, laurel: null, rosters: {} } }),
  boardOf({ banner: 'blue', left: 'red', leftSeason: 4, ladder: arenaLadderOf(Array.from({ length: 40 }, (_, k) => ({ tier: Math.floor(k / 4), bout: k % 4 })), { wins: 40, losses: 0, best: 40 }) }, { season: 9, day: 56 }),
  { season: 2, day: 56, me: { left: 'blue', leftSeason: 2 }, team: { standings: { red: 1 } } },
];
const HALLS = [
  null,
  { status: 'open', queue: 'queued', band: 100, n: 4, live: [{ o: 'b1', a: { n: 'Ann', r: 1500, b: 'red' }, b: { name: 'Bo', rating: 1400, title: 'Champion' }, kind: 'pve', tier: 3, sp: 5 }, { o: 'b2', kind: 'ex', tier: 1 }, { o: 'b3', kind: 'pvp', u: 1, a: { n: 'X' }, b: null }] },
  { status: 'open', queue: 'queued', casual: true, n: 2, live: [] },
  { status: 'open', queue: 'offer', offer: { vs: { n: 'Cy', r: 1300 }, until: 1_790_000_005_000, casual: true }, live: [] },
  { status: 'open', queue: 'offer', offer: { vs: { n: 'Cy' }, until: 0 } },
  { status: 'open', queue: 'going', go: { vs: { n: 'Dee' } } },
  { status: 'closed' },
];
const SESSIONS = [
  null,
  { in: false, word: 'Wrong code.', back: 'QX7' },
  { in: true, code: 'ABCD', host: true },
  { in: true, code: 'ABCD', host: true, word: 'Picked.', state: { h: 1, me: 'u1', hm: 'u1', r: 'u2', b: null, o: null, ph: null, f: [], lo: 1, m: [['u1', 'Ann', 0, 1, 0, 'red'], ['u2', 'Bo', 0, 1, 0, ''], ['u3', 'Cy', 1, 0, 0, 'blue']], hist: [['Ann', 'Bo', 1, 'fall'], ['Bo', 'Cy', null, 'draw']] } },
  { in: true, code: 'Q', host: false, state: { h: 0, me: 'u2', hm: 'u1', r: 'u2', b: 'u3', o: 'x1', ph: 'fight', f: ['u2', 'u3'], m: [['u1', 'Ann', 0, 1], ['u2', 'Bo', 0, 1], ['u3', 'Cy', 0, 1]], hist: [] } },
  { in: true, code: 'Z', host: true, state: { h: 1, me: 'u1', hm: 'u1', r: 'u1', b: 'u2', o: 'x1', ph: 'verdict', f: ['u1', 'u2'], m: [['u1', 'Ann', 0, 1], ['u2', 'Bo', 0, 1]], hist: [['Ann', 'Bo', 2, 'yield']] } },
];
for (const board of ONLINE_BOARDS) {
  for (const banner of ['red', 'blue'])
    for (const [guest, window, wait] of [[false, true, null], [true, false, 'Doors shut.']])
      rec('scenes', 'recruiterChoiceOnline', [banner, board, guest, window, wait], () => Gate.recruiterChoiceOnline({ banner, board, guest, window, wait }));
  if (!board) continue;
  rec('board', 'teamPageOnline', [board], () => D.teamPageOnline(board));
  rec('board', 'hallBoardOnline', [board, 'Me'], () => D.hallBoardOnline(board, 'Me'));
  rec('board', 'hallLinesOnline', [board, 'Me'], () => D.hallLinesOnline(board, 'Me'));
  rec('board', 'boardsPageOnline', [board, 'Me'], () => D.boardsPageOnline(board, 'Me'));
  rec('board', 'arenaHeaderOnline', [board, 'Me'], () => D.arenaHeaderOnline({ board, name: 'Me' }));
  rec('board', 'recordsPageOnline', [board, LEAGUES[3], 5000], () => D.recordsPageOnline(board, { league: G.arenaLeagueRestore(LEAGUES[3]), gameMinutes: 5000 }));
}
for (const hall of HALLS)
  for (const [guest, busy, inSession] of [[false, false, false], [true, false, false], [false, true, true]])
    for (const me of [null, { pvp: { rating: 1234, wins: 1, losses: 2 } }])
      rec('board', 'onlineCards', [hall, me, guest, busy, inSession, 1_790_000_000_000], () => D.onlineCards({ hall, me, guest, busy, inSession, now: 1_790_000_000_000 }));
for (const v of SESSIONS)
  for (const [guest, busy, queued] of [[false, false, false], [true, true, true], [false, false, true]]) rec('board', 'sessionCard', [v, guest, busy, queued], () => D.sessionCard(v, { guest, busy, queued }));
rec('board', 'rulesPage', [], () => D.rulesPage());
for (const line of ['', 'Wait.']) {
  rec('board', 'ladderPageWaiting', [line], () => D.ladderPageWaiting(line));
  rec('board', 'ladderCardWaiting', [line], () => D.ladderCardWaiting(line));
}
const REPLAYS = [[], [{ v: 1 }]];
for (const gm of [LM[0], LM[4], LM[11]])
  for (const [raw, lraw, name] of [[null, null, ''], [LADDERS[6], LEAGUES[3], 'Aldric'], [LADDERS[7], LEAGUES[4], 'Me'], [LADDERS[9], LEAGUES[5], 'Z']]) {
    const ladder = L.arenaLadderRestore(raw), league = G.arenaLeagueRestore(lraw);
    rec('board', 'arenaHeader', [raw, lraw, gm, name], () => D.arenaHeader({ ladder, league, gameMinutes: gm, name }));
    if (gm === LM[0]) rec('board', 'ladderPage', [raw], () => D.ladderPage({ ladder }));
    rec('board', 'teamPage', [raw, lraw, gm, name], () => D.teamPage({ ladder, league, gameMinutes: gm, name }));
    rec('board', 'boardsPage', [raw, lraw, gm, name], () => D.boardsPage({ ladder, league, gameMinutes: gm, name }));
    rec('board', 'recordsPage', [raw, lraw, gm, REPLAYS[1], true], () => D.recordsPage({ ladder, league, gameMinutes: gm, replays: REPLAYS[1], atGate: true }));
    for (const [atGate, onSand, hs, gold, liveHour, begun] of [[false, false, 1, 0, null, false], [true, true, 0.3, 500, Math.floor(gm / 60), true], [true, false, 1, 50, null, false]])
      rec('board', 'boutsPage', [raw, lraw, gm, atGate, onSand, hs, gold, liveHour, begun], () =>
        D.boutsPage({ ladder, league, gameMinutes: gm, atGate, onSand: onSand ? { a: 'A', b: 'B' } : null, healthShare: hs, gold, liveHour, begun }),
      );
    rec('board', 'hallPlaques', [raw, lraw, gm, name, null, 10], () => D.hallPlaques({ ladder, league, gameMinutes: gm, name, max: 10 }));
    for (const online of gm !== LM[4] || raw !== LADDERS[6] ? [] : [null, { board: ONLINE_BOARDS[1], hall: HALLS[1], session: SESSIONS[3], now: 1_790_000_000_000, nowS: 1_790_000_000 }, { board: ONLINE_BOARDS[3], hall: HALLS[3], session: null, guest: true, busy: true, now: 1_790_000_000_000, nowS: 1_790_000_000 }, { board: null, hall: HALLS[2], away: "Seat elsewhere.", shutWhy: "Shut." }, { board: null, hall: HALLS[2], nowS: 1_790_000_000 }])
      rec('board', 'arenaBoard', [raw, lraw, gm, name, true, false, 1, 100, null, false, REPLAYS[0], online], () =>
        D.arenaBoard({ ladder, league, gameMinutes: gm, name, atGate: true, onSand: null, healthShare: 1, gold: 100, liveHour: null, begun: false, replays: REPLAYS[0], online }),
      );
  }
Date.now = realNow;

// ---- the scenes' own ---------------------------------------------------------------------------------------------------
if (process.env.ARENA_FIXTURE_TRACE) console.error('section 12', Math.round(performance.now()));
for (const [feet, herald] of [[[0, 0, 0], [10, 5, 10]], [[0, 0, 0], [60, 0, 0]], [[0, 0, 0], [60.0001, 0, 0]], [null, [0, 0, 0]], [[1, 2, 3], null]])
  rec('scenes', 'nearArenaGate', [feet, herald], () => Gate.nearArenaGate(feet, herald));
for (const k of ['melee', 'arrow', 'spell', '', 'x']) rec('scenes', 'hitKindOf', [k], () => On.hitKindOf(k));
for (const bytes of [[0, 1, 2, 3, 4, 5, 6, 7], [255, 16, 15, 0, 9, 10, 171, 205]])
  rec('scenes', 'newBoutId', [bytes], () => On.newBoutId(() => new Uint8Array(bytes)));
rec('scenes', 'arenaHudModel', [null], () => Hud.arenaHudModel(null, null, 0));

// ---- the text --------------------------------------------------------------------------------------------------------
if (process.env.ARENA_FIXTURE_TRACE) console.error('section 13', Math.round(performance.now()));
// The argument types each builder takes on the Rust side (i: integer, f: float, s: string, o: integer or null, n: string
// or null, b: bool); the samples below are run through the real builders.
const TEXT_ARGS = {"homeMove.refund":["f"],"homeMove.tenants":["i"],"homeMove.roomMoved":["i"],"herald.onNow":["s","s"],"herald.nextAt":["s"],"herald.ladderNext":["s","s"],"herald.title":["s"],"call.ladder":["s","s"],"call.champion":["s"],"call.fighter":["s","s"],"verdict.yield":["s","s"],"verdict.fall":["s","s"],"verdict.ringout":["s","s"],"verdict.judges":["s"],"verdict.grand":["s"],"verdict.tier":["s","s"],"verdict.forfeit":["s","s"],"purse.won":["i"],"purse.favoured":["i"],"purse.hated":["i"],"ladder.boutWon":["i"],"ladder.champOpen":["s"],"ladder.tierUp":["s"],"ladder.runLost":["s"],"ladder.points":["i","s"],"ammoBack":["i"],"chant":["s"],"hud.timeLeft":["i"],"boutLabel":["i"],"beast":["s","s"],"undercroft.hallGrand":["s"],"undercroft.hallTierName":["i","s"],"undercroft.hallTier":["s","s","s"],"undercroft.hallYours":["i"],"undercroft.hallTheir":["i","s","s"],"undercroft.plaqueTitle":["s"],"undercroft.plaqueLine":["s","s","s"],"replay.call":["s","s"],"teams.season":["i"],"teams.seasonDay":["i"],"teams.standing":["i","i"],"teams.leads":["s"],"teams.laurel":["s"],"teams.under":["s"],"teams.given":["i"],"recruiter.yours":["s"],"recruiter.theirs":["s"],"recruiter.wait":["s"],"recruiter.join":["s"],"recruiter.quit":["s"],"recruiter.askQuit":["s"],"recruiter.joined":["s"],"recruiter.quitDone":["s"],"book.bout":["s","s"],"book.priced":["s","s","s"],"book.standing":["s"],"book.owes":["i"],"book.collect":["i"],"book.back":["s","s","s"],"book.howMuch":["s","s"],"book.stake":["i","i"],"book.taken":["i","s","s"],"book.paid":["i"],"book.price":["i","i"],"book.wagerOn":["i","s","s"],"book.wonLine":["i"],"book.notLaid":["s"],"window.opponent":["s","i"],"window.seasonLine":["i","i"],"window.seasonShort":["i"],"window.recordLine":["i","i"],"window.wl":["i","i"],"window.gold":["i"],"window.pursesWon":["i"],"window.days":["i"],"window.cleared":["i","s"],"window.leading":["s"],"window.won":["s"],"window.owed":["i"],"window.exhibitionTitle":["s"],"window.opensAt":["s"],"window.ladderTitle":["s","s"],"window.purseLine":["i"],"window.back":["s"],"window.whyNotYet":["s"],"window.tierPurse":["i","i"],"window.titleGiven":["s"],"window.rosterHead":["s"],"window.pointsWord":["i"],"online.seasonLine":["i","i"],"online.seasonShort":["i"],"online.ratingChip":["s"],"online.rankChip":["s"],"online.liveLine":["i"],"online.liveLadder":["s"],"online.liveExhibition":["s"],"online.watching":["s"],"online.queuedLine":["s","s"],"online.offerLine":["s","s"],"online.offerClock":["i"],"online.goingLine":["s"],"online.ratingLine":["s","s","s"],"online.casualQueued":["s"],"online.privTitleIn":["s"],"online.privShare":["s"],"online.privPicks":["s","s"],"online.privOn":["s","s"],"online.privMembers":["i"],"online.privRejoin":["s"],"online.privResult":["s","s","o","s"],"online.privEntering":["s"],"online.privHereHost":["s"],"online.privHereJoined":["s","i"],"online.champion":["s"],"online.pvpCells":["s","s","s"],"online.reached":["i"],"online.pvpWon":["i","i"],"online.pvpLost":["i","i"],"online.pvpDraw":["i"],"online.points":["i","s"],"online.watchingLine":["s","s"],"online.hallTheir":["s"],"online.hallTheirAt":["s","i"],"online.boutWhen":["i","i"],"online.ratingMove":["s","f"]};
const SAMPLES = { i: [0, 1, 2, 12, 1500, -3], f: [0, 1, 2.5, -1.5, 1234567.25, 7], s: ['Alda', '', '12', 'The Red Banner'], o: [null, 0, 1, 2], n: [null, 'Alda', ''], b: [true, false] };
const textCases = [];
const walk = (v, p) => {
  if (typeof v === 'function') {
    const types = TEXT_ARGS[p.join('.')];
    if (!types) throw new Error('no arg types for ' + p.join('.'));
    for (let j = 0; j < 6; j++) {
      const a = types.map((t, i) => SAMPLES[t][(j + i * 2) % SAMPLES[t].length]);
      textCases.push({ p: p.join('.'), a, out: hx(v(...a) ?? null) });
    }
  } else if (typeof v === 'string' || Array.isArray(v)) textCases.push({ p: p.join('.'), out: hx(v) });
  else if (v && typeof v === 'object') for (const k of Object.keys(v)) walk(v[k], [...p, k]);
};
walk(ARENA_TEXT, []);
files.text = textCases;

let total = 0;
for (const [name, list] of Object.entries(files)) {
  writeFileSync(join(outDir, `${name}.json`), JSON.stringify(list));
  total += list.length;
}
console.log(`arena-arena: ${total} cases in ${Object.keys(files).length} files`);
