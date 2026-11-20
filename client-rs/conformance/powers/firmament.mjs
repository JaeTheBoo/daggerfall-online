// The Firmament's client rules (crates/dfo-powers firmament): the sky, its law, the tree in force, the powers and the
// book, recorded from the real modules as [name, args, answer] for crates/dfo-powers/tests/firmament.rs.
// Deterministic: every draw comes from a seeded mulberry32. A load hook lets the cases read three module-private
// seams (the online layer's extra, the pending player blow, the heal calls); the modules' own code runs unchanged.
import { register } from 'node:module';
import { powerCases } from './cases.mjs';

const HOOK = `
export async function load(url, ctx, next) {
  const r = await next(url, ctx);
  const src = () => String(r.source);
  if (url.endsWith('/src/systems/renownLayer.js'))
    return { ...r, source: src() + '\\nexport const __extraOf = (e) => _extras.get(e) ?? null;' };
  if (url.endsWith('/src/systems/sigil/sigilSetPowers.js'))
    return { ...r, source: src() + '\\nexport const __setPending = (v) => { _pending = v; };' };
  if (url.endsWith('/src/systems/playerHeal.js'))
    return {
      ...r,
      source:
        src().replace('export function healMine(', 'function __heal0(').replace('export function manaMine(', 'function __mana0(') +
        '\\nexport function healMine(e, a) { (globalThis.__heals ??= []).push(["hp", a]); return __heal0(e, a); }' +
        '\\nexport function manaMine(e, a) { (globalThis.__heals ??= []).push(["mp", a]); return __mana0(e, a); }',
    };
  return r;
}`;
register('data:text/javascript,' + encodeURIComponent(HOOK), import.meta.url);

const T = await import('../../../src/net/firmament/firmamentTree.js');
const L = await import('../../../src/net/firmament/firmamentLaw.js');
const LIVE = await import('../../../src/systems/firmamentLive.js');
const P = await import('../../../src/systems/firmamentPowers.js');
const B = await import('../../../src/net/firmament/firmamentBook.js');
const { setSigilDueling } = await import('../../../src/systems/sigil/sigil.js');
const { __setPending } = await import('../../../src/systems/sigil/sigilSetPowers.js');
const { __extraOf } = await import('../../../src/systems/renownLayer.js');
const { defineLiveMaxHealth, defineLiveMaxMagicka } = await import('../../../src/systems/chargen.js');
const { SKILLS, SKILL_KEYS, permanentSkillValue } = await import('../../../src/systems/skills.js');
const { hearActs } = await import('../../../src/systems/questlines/qlActs.js');
const { _resetPlayerHealForTests } = await import('../../../src/systems/playerHeal.js');
const { KNIGHT_CITY_WATCH } = await import('../../../src/characters/mobile/mobileTypes.js');
const SPELLCOST = await import('../../../src/systems/spellcost.js');
const { weaponSkillUsed } = await import('../../../src/characters/weapons.js');
const { foeGroup } = await import('../../../src/systems/loot/lootPowers.js');
const { setRenownLayer } = await import('../../../src/systems/renownLayer.js');

const { add, write } = powerCases();

function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const R = rng(20261120);
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const pick = (l) => l[Math.floor(R() * l.length)];
const chance = (p) => R() < p;
const plain = (o) => JSON.parse(JSON.stringify(o));
/** Trees the cases share, written once (`trees`) and named by index. */
const TABLE = [];
const SORTED = [...T.FIRM_NODES.keys()].sort();
const SIX = new Map(SORTED.map((k, i) => [k, i]));
/** A tree for the table: each sky key as its index in the sorted sky, any other key as itself. */
const REAL = [];
const TI = (t) => REAL.push(t) && TABLE.push({ start: t.start, keys: t.keys.map((k) => SIX.get(k) ?? k) }) - 1;

const KEYS = [...T.FIRM_NODES.keys()];
const NONSTART = KEYS.filter((k) => !L.isStart(k));
const ALL_CHANNELS = [
  ...Object.keys(L.STAT_DEFS),
  ...L.COMBAT_SKILLS.map((n) => `skill.${n}`),
  ...L.LIFE_SKILLS.map((n) => `skill.${n}`),
  ...L.FIRM_ELEMENTS.map((e) => `resist.${e}`),
  ...L.SCHOOLS.map((s) => `castCost.${s}`),
  ...L.GATHERING.map((p) => `yield.${p}`),
  ...[...L.GATHERING, ...L.CRAFTING].map((p) => `xp.${p}`),
  ...L.ACTS.map((p) => `act.${p}`),
  ...L.ATTRIBUTES.map((a) => `pct.${a}`),
  ...L.COMBAT_SKILLS.map((n) => `skillPct.${n}`),
  ...L.LIFE_SKILLS.map((n) => `skillPct.${n}`),
];
const BAD_CHANNELS = ['', 'nope', 'skill.', 'skill.Nope', 'resist.air', 'castCost.Nope', 'yield.smithing', 'xp.', 'act.mining', 'pct.', 'pct.Strength', 'skillPct.Nope', '.x', 'a.b.c', 'weaponDmg.x', 'Strength'];

/** A whole tree: a start and a random walk of allocatable stars. */
function randomTree(n = int(0, 40)) {
  const start = pick(T.START_KEYS);
  const t = { start, keys: [] };
  for (let i = 0; i < n; i++) {
    const cand = [];
    for (const k of [start, ...t.keys]) for (const nb of T.FIRM_ADJ.get(k) ?? []) if (L.allocatable(t, nb)) cand.push(nb);
    if (!cand.length) break;
    t.keys.push(pick(cand));
  }
  return t;
}
/** A tree reaching for named stars: the paths to a few notables and keystones, the sign's own most often. */
function richTree(targets = int(2, 7), start = pick(T.START_KEYS.slice(1))) {
  const t = { start, keys: [] };
  const own = start.slice(0, 2);
  const big = NONSTART.filter((k) => ['notable', 'keystone'].includes(T.FIRM_NODES.get(k).kind));
  for (let i = 0; i < targets; i++) {
    const pool = chance(0.7) ? big.filter((k) => k.startsWith(own)) : big;
    t.keys.push(...L.pathTo(t, pick(pool)));
  }
  return t;
}
/** A tree with faults: shuffled keys, strangers, starts, repeats. */
function messyTree() {
  const t = randomTree(int(0, 30));
  const keys = [...t.keys].sort(() => R() - 0.5);
  if (chance(0.3)) keys.push(pick(KEYS));
  if (chance(0.2)) keys.push('nope.1');
  if (chance(0.2) && keys.length) keys.push(keys[0]);
  if (chance(0.15)) keys.push(pick(T.START_KEYS));
  return { start: chance(0.1) ? null : chance(0.05) ? 'nope.start' : t.start, keys };
}
const skyOf = (tree) => {
  const c = L.treeStats(tree);
  return { stats: { ...c }, prices: { ...(c[L.PRICES] ?? {}) } };
};
const NUMS = [0, -0, 1, -1, 2.5, -2.5, 0.25, 0.05, 7, 15, 16, -16, 30, 31, 75, 100, 1e6, -1e6, NaN, Infinity, -Infinity, 0.1, 3.3];

// ─── the sky ────────────────────────────────────────────────────────

for (const [k, n] of T.FIRM_NODES) add('node', [k], n);
add('node', ['nope'], null);
add('node', [''], null);
add('edges', [], T.FIRM_EDGES);
for (const k of [...KEYS, 'nope']) add('adj', [k], [...(T.FIRM_ADJ.get(k) ?? [])]);
add('startKeys', [], [...T.START_KEYS]);
add('nodeCount', [], T.FIRM_NODES.size);
for (const id of ['sp', 'mg', 'sh', 'th', 'st', 'wr', 'rt', 'xx', '']) add('signById', [id], plain(T.signById(id)));
for (let i = 0; i < 200; i++) {
  const o = {};
  for (let j = int(0, 5); j > 0; j--) o[pick([...ALL_CHANNELS, 'hp', 'mp', 'armor', 'strength', 'skill.Axe', 'nope'])] = pick([1, 2, 3, 5, 9, -4, 0.5, 1.5, 2.5]);
  add('smallStats', [o], T.smallStats(o));
}

// ─── the law ────────────────────────────────────────────────────────

for (const v of [...NUMS, null, 50, 51, 49.9, 10]) add('starsFor', [v], L.starsFor(v));
for (let i = 0; i < 60; i++) {
  const ranks = Array.from({ length: int(0, 12) }, () => pick([0, 1, 7, 8, 50, 99, 100, 101, 250, -5, 3.7, NaN, null]));
  add('craftPointsFor', [ranks], L.craftPointsFor(ranks));
}
for (const k of [...ALL_CHANNELS, ...BAD_CHANNELS]) add('statDef', [k], L.statDef(k) ? { kind: L.statDef(k).kind, max: L.statDef(k).max, min: L.statDef(k).min } : null);
for (const k of [...ALL_CHANNELS, ...BAD_CHANNELS]) for (const v of [0, -0, 1, -1, 2.5, 7, -15, 0.25, 0.35, 12.5, NaN]) add('statWords', [k, v], L.statWords(k, v));
for (const b of [...NUMS, -5]) for (const p of [0, 1, 4, 15, -3, 2.5, NaN]) add('pctOf', [b, p], L.pctOf(b, p));

const SKILL_NAMES = [null, '', 'HandToHand', 'Archery', 'ShortBlade', 'LongBlade', 'Axe', 'BluntWeapon', 'Destruction'];
const GROUPS = [null, '', 'undead', 'daedra', 'animal', 'humanoid'];
const SCHOOL_LISTS = [[], ['Destruction'], ['Destruction', 'Destruction'], ['Destruction', 'Illusion'], ['Illusion'], ['Restoration'], ['Nope']];
for (let i = 0; i < 400; i++) {
  const tree = i % 7 === 0 ? { start: pick(['sh.start', 'rt.start', 'mg.start', 'st.start']), keys: [] } : randomTree(int(10, 80));
  if (i % 7 === 0) {
    // a keystone's price in the sky: walk to it
    const k = `${tree.start.slice(0, 2)}.k`;
    tree.keys = L.pathTo(tree, k);
    for (let j = int(0, 40); j > 0; j--) {
      const c = NONSTART.filter((x) => L.allocatable(tree, x));
      if (c.length) tree.keys.push(pick(c));
    }
  }
  const c = L.treeStats(tree);
  const ti = TI(tree);
  const blow = { skill: pick(SKILL_NAMES), group: pick(GROUPS), unaware: chance(0.5), wounded: chance(0.5) };
  add('blowPct', [ti, blow], L.blowPct(c, blow));
  const schools = pick(SCHOOL_LISTS);
  add('castCostPct', [ti, schools], L.castCostPct(c, schools));
}
for (let i = 0; i < 100; i++) {
  const sky = {};
  for (const k of ['weaponDmg', 'meleeDmg', 'shortDmg', 'bowDmg', 'undeadDmg', 'unawareDmg', 'rageDmg', 'castCost', 'castCost.Destruction']) if (chance(0.6)) sky[k] = int(-25, 45);
  const blow = { skill: pick(SKILL_NAMES), group: pick(GROUPS), unaware: chance(0.5), wounded: chance(0.5) };
  add('blowPctSky', [sky, blow], L.blowPct(sky, blow));
  const schools = pick(SCHOOL_LISTS);
  add('castCostPctSky', [sky, schools], L.castCostPct(sky, schools));
}

for (const k of [...T.START_KEYS, 'mg.s1', 'nope', '']) add('isStart', [k], L.isStart(k));
const trees = [];
for (let i = 0; i < 250; i++) trees.push(i % 3 === 0 ? messyTree() : randomTree());
trees.push({ start: null, keys: [] }, { start: 'wr.start', keys: [] }, { start: 'sp.start', keys: [] });
// every star of one sign's corner, and the whole sky
trees.push({ start: 'wr.start', keys: NONSTART.filter((k) => k.startsWith('wr.')) });
trees.push({ start: 'sp.start', keys: [...NONSTART] });
for (const t of trees) {
  const ti = TI(t);
  add('cleanKeys', [ti], L.cleanKeys(t.keys));
  add('firmCostOf', [ti], L.firmCostOf(t.keys));
  const stars = pick([0, 2, 10, 40, 98, NaN]),
    craft = pick([0, 5, 30, 125]);
  add('fits', [ti, stars, craft], L.fits(t.keys, stars, craft));
  add('pointsLeft', [ti, stars, craft], L.pointsLeft(t.keys, stars, craft));
  add('treeFault', [ti, stars, craft], L.treeFault(t, stars, craft));
  add('treeFault', [ti, 98, 125], L.treeFault(t, 98, 125));
  add('totals', [ti], L.totals(t));
  const parts = L.treeParts(t);
  add('treeParts', [ti], parts);
  add('treeStats', [ti], skyOf(t));
  add('cappedTotals', [ti], { ...L.capped(L.totals(t)) });
  add('overCapTotals', [ti], L.overCap(L.totals(t)));
  add('packTree', [ti], L.packTree(t));
  add('buildCode', [ti], L.buildCode(t));
  const code = L.buildCode(t);
  if (code) add('treeOfCode', [code], L.treeOfCode(code));
  if (t.keys.length) {
    const k = pick(t.keys);
    add('refundTakes', [ti, k], L.refundTakes(t, k));
  }
  add('refundTakes', [ti, 'nope'], L.refundTakes(t, 'nope'));
  for (let j = 0; j < 3; j++) {
    const target = pick([...KEYS, 'nope']);
    add('pathTo', [ti, target], L.pathTo(t, target));
  }
  const oi = int(0, TABLE.length - 1);
  add('treeDiff', [ti, oi], L.treeDiff(t, REAL[oi]));
}
// bad shapes for the law's trust boundary
for (const t of [null, 5, 'x', [], {}, { keys: 5 }, { keys: [] }, { start: null, keys: ['wr.s1'] }, { start: 5, keys: [] }, { start: 'wr.start', keys: [5] }, { start: 'wr.start', keys: ['wr.s1', null] }, { start: 'wr.start' }])
  for (const [s, c] of [[98, 125], [0, 0]]) add('treeFaultRaw', [t, s, c], L.treeFault(t, s, c));
for (const r of [...NUMS, null]) for (const n of [0, 1, 5, -3, 2.7, 4294967297, NaN]) add('refundSilver', [n, r], L.refundSilver(n, r));
for (const [k, v] of [['blowTaken', 3], ['blowTaken', -3], ['spellTaken', 0], ['weaponDmg', -1], ['weaponDmg', 1], ['hp', 0], ['xTaken', 1], ['Taken', -1]]) add('isPrice', [k, v], L.isPrice(k, v));
for (let i = 0; i < 80; i++) {
  const raw = {};
  for (let j = int(0, 8); j > 0; j--) raw[pick([...ALL_CHANNELS, ...BAD_CHANNELS])] = pick([0, -0, 5, 50, -50, 100, -100, 1e9, NaN, Infinity, 2.5]);
  add('capped', [raw], { ...L.capped(raw) });
  add('overCap', [raw], L.overCap(raw));
}
for (let i = 0; i < 40; i++) {
  const t = randomTree(int(20, 70));
  const c = L.treeStats(t);
  const ti = TI(t);
  add('yieldXp', [ti], [...L.GATHERING, ...L.CRAFTING, 'nope'].map((p) => [L.yieldPct(c, p), L.xpPct(c, p)]));
}
for (const q of [0, 1, 2, 5, 10, 2.9, -3, NaN, 1e6]) for (const p of [0, 5, 30, -30, -100, -99, 12.5, NaN]) for (const roll of [0, 0.3, 0.5, 0.99]) add('scaleQty', [q, p, roll], L.scaleQty(q, p, roll));
for (const x of [0, 1, 7, 100, 12345, -5, 2.5, NaN]) for (const p of [0, 5, 35, -30, -100, -200, NaN]) add('scaleXp', [x, p], L.scaleXp(x, p));
const ROWS = ['', 'wr.start', 'wr.start|', 'wr.start|wr.s1,wr.s2', 'wr.start|wr.s2', 'nope|wr.s1', 'wr.start|wr.s1,nope.1,wr.s1,mg.start', 'sp.start|wr.bt', '|wr.s1', 'mg.start|mg.s1,mg.s2,mg.g,mg.c1.0,mg.c1.1'];
for (const t of trees.slice(0, 60)) ROWS.push(L.packTree(t));
for (let i = 0; i < 40; i++) {
  // a row with a star gone from the sky: the stars past it drop too
  const t = randomTree(int(5, 40));
  const keys = t.keys.filter(() => chance(0.85));
  ROWS.push(`${t.start}|${keys.join(',')}`);
}
for (const s of ROWS) add('unpackTree', [s], L.unpackTree(s));
add('unpackTree', [5], L.unpackTree(5));
add('unpackTree', [null], L.unpackTree(null));
add('skyTag', [], L.SKY_TAG);
add('buildCode', [{ start: 'nope.start', keys: [] }], L.buildCode({ start: 'nope.start', keys: [] }));
add('buildCode', [{ start: null, keys: ['wr.s1'] }], L.buildCode({ start: null, keys: ['wr.s1'] }));
const CODES = ['', 'FIRM', 'FIRM-0000-', `FIRM-${L.SKY_TAG}-`, `FIRM-${L.SKY_TAG}-A`, `FIRM-${L.SKY_TAG}-B`, `FIRM-${L.SKY_TAG}-.`, `FIRM-${L.SKY_TAG}-..D`, `FIRM-${L.SKY_TAG}-.+.+.+.+B`, `FIRM-${L.SKY_TAG}-////`, `  FIRM-${L.SKY_TAG}-B  `, `FIRM-${L.SKY_TAG.toUpperCase()}-B`, `FIRM-${L.SKY_TAG}-${'+'.repeat(121)}`, `FIRM-${L.SKY_TAG}-${'+'.repeat(120)}`, `FIRM-${L.SKY_TAG}-BB`, `FIRM-${L.SKY_TAG}-.+.+.+.+.+.+.+.+.+.+.+.+.+.+.+.+.+.+.+.+.+.+B`];
for (let i = 0; i < 60; i++) {
  const code = L.buildCode(randomTree(int(0, 50)));
  const chars = [...code];
  const at = int(10, chars.length);
  chars.splice(at, chance(0.5) ? 1 : 0, pick(['A', 'B', '.', '+', '-', 'z', '9']));
  CODES.push(chars.join(''));
}
for (const c of CODES) add('treeOfCode', [c], L.treeOfCode(c));
add('treeOfCode', [null], L.treeOfCode(null));
for (const r of ['abcdefgh', 'abc', 'a'.repeat(40), 'a'.repeat(41), 'ab_cd-ef', 'abcdefg!', 'fabcdefghij0123456789']) add('ridRe', [r], L.FIRM_RID_RE.test(r));

// ─── the tree in force ──────────────────────────────────────────────

/** A scenario: setters then reads, each read recorded. */
function liveScenario(ops) {
  LIVE._resetFirmamentLiveForTests();
  let told = 0;
  LIVE.onFirmamentChange(() => told++);
  const out = [];
  for (const op of ops) {
    if (op[0] === 'tree') LIVE.setFirmamentTree(op[1]);
    else if (op[0] === 'online') LIVE.setFirmamentOnline(op[1]);
    else if (op[0] === 'scale') LIVE.setFirmamentMentorScale(op[1]);
    else if (op[0] === 'read') {
      const k = op[1];
      out.push({
        told,
        tree: plain(LIVE.firmamentTree()),
        inForce: LIVE.firmamentInForce(),
        scale: LIVE.firmamentMentorScale(),
        stats: { ...LIVE.firmamentStats() },
        statsAt: { ...LIVE.firmamentStatsAt(k) },
        stat: Object.fromEntries(['hp', 'carry', 'speed', 'pct.speed', 'act.herbalism', 'act.fishing', 'sailSpeed', 'nope'].map((s) => [s, LIVE.firmStat(s)])),
        act: [LIVE.firmActMult('herbalism'), LIVE.firmActMult('fishing'), LIVE.firmActMult('mining')],
        status: [[false, false], [true, false], [false, true], [true, true]].map(([read, dueling]) => LIVE.firmamentStatus({ read, dueling })),
      });
    }
  }
  return out;
}
const SCALES = [1, 0.5, 0.25, 0.75, 0.33, 0, -1, 1.5, NaN, Infinity, 0.999];
for (let i = 0; i < 120; i++) {
  const ops = [];
  for (let j = int(1, 8); j > 0; j--) {
    const r = R();
    if (r < 0.3) ops.push(['tree', chance(0.15) ? null : chance(0.1) ? { start: null, keys: ['wr.s1'] } : randomTree(int(0, 80))]);
    else if (r < 0.55) ops.push(['online', chance(0.6)]);
    else if (r < 0.75) ops.push(['scale', pick(SCALES)]);
    else ops.push(['read', pick(SCALES)]);
  }
  ops.push(['read', pick(SCALES)]);
  add('live', [plain(ops.map((o) => (o[0] === 'tree' && o[1] && o[1].start ? ['tree', TI(o[1])] : o)))], liveScenario(ops));
}
for (let i = 0; i < 60; i++) {
  const t = randomTree(int(10, 80));
  const sky = { ...L.treeStats(t) };
  const k = pick(SCALES);
  add('skyAtScale', [TI(t), k], { ...LIVE.skyAtScale(sky, k) });
}

// ─── the powers ─────────────────────────────────────────────────────

const ownEntity = (o = {}) => ({ isPlayer: true, ...o });
/** Sets the page's tree and the duel; answers the attacker entity a case reads. */
function setupFight(f) {
  LIVE._resetFirmamentLiveForTests();
  P._resetFirmamentPowersForTests();
  setSigilDueling(!!f.dueling);
  if (f.tree) {
    LIVE.setFirmamentTree(f.tree);
    LIVE.setFirmamentOnline(f.online !== false);
  }
  const e = f.served
    ? { isPlayer: true, peer: true, servedPlayer: true, servedSky: f.servedSky }
    : f.peer
      ? { isPlayer: true, peer: true }
      : ownEntity();
  if (f.scale !== 1) e._mentor = { powerScale: f.scale };
  return e;
}
/** A fight's setup as a case writes it: its trees by index. */
const fightArg = (f) => ({ ...f, skyTree: undefined, tree: f.tree ? TI(f.tree) : undefined, servedSky: f.served ? (f.skyTree ? TI(f.skyTree) : -1) : undefined });
function randomFight() {
  const r = R();
  const f = { dueling: chance(0.15), scale: pick([1, 1, 1, 0.5, 0.3, 1.2]) };
  if (r < 0.55) {
    f.tree = chance(0.6) ? richTree() : randomTree(int(8, 60));
    if (chance(0.25)) f.tree = { start: f.tree.start, keys: [...L.pathTo(f.tree, `${f.tree.start.slice(0, 2)}.k`), ...f.tree.keys] };
    f.online = chance(0.9);
  } else if (r < 0.9) {
    f.served = true;
    f.skyTree = chance(0.2) ? null : chance(0.6) ? richTree() : randomTree(int(8, 60));
    f.servedSky = f.skyTree ? { ...L.treeStats(f.skyTree) } : {};
  } else {
    f.peer = true;
    f.tree = randomTree(int(10, 60));
  }
  return f;
}
const ENTITY_STATS = () => Object.fromEntries(L.ATTRIBUTES.filter(() => chance(0.85)).map((a) => [a, pick([0, 30, 50, 77, 100, 120, null, -5])]));
for (let i = 0; i < 160; i++) {
  const f = randomFight();
  const e = setupFight(f);
  e.stats = ENTITY_STATS();
  e.skills = chance(0.1) ? int(0, 100) : Array.from({ length: 35 }, () => int(0, 110));
  if (chance(0.1)) e.skillOverrides = { 5: 99 };
  const perm = Object.fromEntries([...L.COMBAT_SKILLS, ...L.LIFE_SKILLS].map((n) => [n, permanentSkillValue(e, SKILLS[n])]));
  const quiet = chance(0.1);
  let m;
  if (quiet) {
    LIVE.setFirmamentOnline(LIVE.firmamentInForce() || !!f.tree);
    m = P.withoutFirmament(e, () => P.firmamentFold(e));
  } else m = P.firmamentFold(e);
  const skills = Object.fromEntries(Object.entries(m.skills).map(([id, v]) => [SKILL_KEYS[id], v]));
  add('fold', [plain(fightArg(f)), plain(e.stats), perm, quiet], plain({ ...m, skills }));
}

const WEAPONS = [null, ...[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17].map((templateIndex) => ({ templateIndex }))];
const TARGETS = [null, { isPlayer: true }, { warded: true }, { affinity: 'Human' }, ...[0, 1, 2, 5, 8, 12, 17, 20, 25, 30, 33, 37, 41].map((careerIndex) => ({ careerIndex }))];
for (let i = 0; i < 160; i++) {
  const f = randomFight();
  const e = setupFight(f);
  const seq = [];
  const out = [];
  for (let j = int(1, 12); j > 0; j--) {
    const w = int(0, 3);
    const wpn = w === 0 ? null : WEAPONS[1 + ((w * 5 + i) % 18)];
    const target = pick(TARGETS);
    const b = {
      weapon: w,
      skill: wpn ? (SKILL_KEYS[weaponSkillUsed(wpn.templateIndex)] ?? null) : 'HandToHand',
      group: foeGroup(target),
      target: target ? { isPlayer: !!target.isPlayer, warded: !!target.warded } : null,
      damage: pick([0, -1, 1, 3, 7, 12, 40, 2.5, NaN, 100, 333, 57]),
      unaware: chance(0.3),
      health: pick([10, 50, 100, NaN]),
      maxHealth: pick([100, 0, 30]),
      estimate: chance(0.15),
    };
    seq.push(b);
    e.health = b.health;
    e.maxHealth = b.maxHealth;
    out.push(P.firmamentBlow(wpn, b.damage, e, target, { unaware: b.unaware, estimate: b.estimate }));
  }
  add('blow', [plain(fightArg(f)), seq], out);
}

// the spell: power, pierce, speed, price; what lands on me; the evade; absorption
for (let i = 0; i < 160; i++) {
  const f = randomFight();
  if (i % 3 === 0 && !f.served) f.tree = richTree(int(4, 9), pick(['mg.start', 'th.start', 'rt.start', 'wr.start']));
  const e = setupFight(f);
  const effects = Array.from({ length: int(0, 3) }, () => ({ type: pick([-1, 0, 1, 2, 3, 4, 5, 6]) }));
  const spell = chance(0.1) ? null : { effects };
  const { effectSchool } = SPELLCOST;
  const schools = (spell?.effects ?? []).filter((x) => x && x.type > -1).map((x) => SKILL_KEYS[effectSchool(x)]).filter(Boolean);
  const sp = pick([0, 10, 25, 37, 100, 7.5, 250]);
  const seq = Array.from({ length: int(1, 10) }, () => ({ dmg: pick([0, -2, 1, 3, 9, 17, 40, 5.5, NaN, 120, 77]), blow: chance(0.5) }));
  const taken = [];
  for (const s of seq) {
    __setPending(s.blow ? { attacker: {} } : null);
    taken.push(P.firmamentDamage(e, s.dmg));
  }
  const rolls = Array.from({ length: 6 }, () => (chance(0.4) ? R() * 0.12 : R()));
  let at = 0;
  P._setFirmamentPowersRandForTests(() => rolls[at++ % rolls.length]);
  const evades = [];
  for (const pending of [true, false, true, true, true]) {
    __setPending(pending ? { attacker: {} } : null);
    evades.push(P.firmamentEvade(e));
  }
  __setPending(null);
  add('spell', [plain(fightArg(f)), schools, sp, seq, rolls], {
    power: P.firmamentSpellPower(e),
    pierce: P.firmamentSpellPierce(e),
    speed: P.firmamentCastSpeed(e),
    cost: P.firmamentCastCost(e, sp, spell),
    absorb: P.firmamentAbsorb(e),
    taken,
    evades,
    drawn: at,
  });
}

// the kill and the round: what is handed to healMine and manaMine
const DOOR = await import('../../../src/systems/playerDoor.js');
for (let i = 0; i < 200; i++) {
  const f = randomFight();
  f.served = false;
  f.peer = false;
  if (!f.tree || chance(0.5)) f.tree = richTree(int(4, 9));
  const e = setupFight(f);
  e.health = pick([0, 1, 40, 99, 100]);
  e.maxHealth = pick([100, 250]);
  e.magicka = pick([0, 10, 80, 100, NaN]);
  e.maxMagicka = pick([100, 80, 0]);
  DOOR.setPlayerDoor?.({ player: () => e });
  const foe = pick([null, { isPlayer: true }, { peer: true }, { mobileType: KNIGHT_CITY_WATCH }, { mobileType: 0 }, { team: 'PlayerAlly' }, { mobileTeam: 'PlayerAlly' }, {}]);
  const foeFlags = foe && { isPlayer: !!foe.isPlayer, peer: !!foe.peer, watch: foe.mobileType === KNIGHT_CITY_WATCH, ally: foe.team === 'PlayerAlly' || foe.mobileTeam === 'PlayerAlly' };
  globalThis.__heals = [];
  _resetPlayerHealForTests();
  P.firmamentKill(foe);
  const kill = globalThis.__heals;
  globalThis.__heals = [];
  const vit = { health: e.health, maxHealth: e.maxHealth, magicka: e.magicka, maxMagicka: e.maxMagicka };
  P.firmamentRound(e);
  add('killRound', [plain(fightArg(f)), foeFlags, vit], { kill, round: globalThis.__heals });
}

// the online layer: the extra laid on
for (let i = 0; i < 200; i++) {
  const f = randomFight();
  const e = setupFight(f);
  const sheet = {
    maxHealth: pick([undefined, 0, 40, 75, 200, 1000]),
    maxMagicka: pick([undefined, 0, 30, 90]),
    renownHp: pick([undefined, 0, 12, 40.7]),
    renownMp: pick([undefined, 0, 5]),
    level: pick([undefined, 1, 5, 20]),
    stats: chance(0.1) ? undefined : { endurance: pick([undefined, 0, 40, 75, 100]), intelligence: 50 },
  };
  if (chance(0.5)) sheet.career = { hitPointsPerLevel: pick([8, 15, 30]) };
  for (const k of Object.keys(sheet)) if (sheet[k] === undefined) delete sheet[k];
  Object.assign(e, structuredClone(sheet));
  defineLiveMaxHealth(e);
  defineLiveMaxMagicka(e);
  P.firmamentLayer(e);
  add('layer', [plain(fightArg(f)), plain(sheet)], plain(__extraOf(e) ?? { hp: 0, mp: 0, end: 0 }));
}

// ─── the book ───────────────────────────────────────────────────────

/** A book scenario: the ops in order, each door call parked until an `answer` op resolves the oldest. */
async function bookScenario(sc) {
  const log = [];
  const pending = [];
  const store = new Map(Object.entries(sc.store ?? {}));
  const storage = { getItem: (k) => (store.has(k) ? store.get(k) : null), setItem: (k, v) => store.set(k, String(v)) };
  let account = sc.account ?? null,
    character = sc.character ?? null;
  const call = (kind, args) =>
    new Promise((resolve) => {
      log.push(['ask', kind, ...args]);
      pending.push(resolve);
    });
  const door = {
    account: () => account,
    state: (who) => call('state', [who]),
    set: (who, tree, rid) => call('set', [who, tree, rid]),
  };
  if (sc.doorRespec !== false) door.respec = (who, rid, at, region) => call('respec', [who, rid, region]);
  let n = 0;
  const later = [];
  let wallet = null;
  const book = B.createFirmamentBook({
    door,
    storage: sc.noStore ? null : storage,
    character: () => character,
    rid: () => `rid${++n}xxxxx`,
    realm: sc.realm ? { act: (o) => o.call('AT') } : null,
    wallet: () => wallet,
    later: (fn, ms) => {
      log.push(['later', ms]);
      later.push(fn);
    },
  });
  book.onChange(() => log.push(['tell']));
  const flush = async () => {
    for (let i = 0; i < 4; i++) await new Promise((r) => setImmediate(r));
  };
  for (const [i, op] of sc.ops.entries()) {
    const done = (p) => p.then((r) => log.push(['done', i, r]));
    if (op[0] === 'read') done(book.read());
    else if (op[0] === 'commit') done(book.commit(op[1]));
    else if (op[0] === 'respec') {
      wallet = op[1] && { gold: () => op[1].gold, pay: () => null, region: () => op[1].region };
      done(book.respec());
    } else if (op[0] === 'canRespec') {
      wallet = op[1] && { gold: () => op[1].gold, pay: () => null, region: () => op[1].region };
      log.push(['can', book.canRespec()]);
    } else if (op[0] === 'answer') pending.shift()?.(op[1]);
    else if (op[0] === 'retry') later.shift()?.();
    else if (op[0] === 'character') character = op[1];
    else if (op[0] === 'account') account = op[1];
    await flush();
  }
  const st = book.state;
  return {
    log,
    state: plain({ ...st, left: book.left(), current: book.current() }),
    store: Object.fromEntries(store),
  };
}

const ANSWERS = () => {
  const tree = chance(0.2) ? '' : L.packTree(randomTree(int(0, 20)));
  return pick([
    { ok: true, data: { tree, renown: int(1, 50), stars: int(0, 98), craft: int(0, 125), ranks: { mining: 4 }, refund: { freeBelow: 10, perStar: 10 }, silver: pick([0, 20, undefined, '5']) } },
    { ok: true, data: { tree } },
    { ok: true, data: { tree, refund: { freeBelow: 0, perStar: 'x' }, ranks: [1, 2], renown: 2.5, stars: '7' } },
    { ok: true },
    { ok: false, error: 'offline' },
    { ok: false, error: 'server' },
    { ok: false, error: 'firm-rate' },
    { ok: false, error: 'firm-points' },
    { ok: false, error: 'firm-stale' },
    { ok: false, error: 'firm-closed', status: 403 },
    { ok: false, error: 'no-session' },
    { ok: false, status: 404 },
    { ok: false, error: 'maintenance', status: 503 },
  ]);
};
let counted = 0;
hearActs('firmament-conformance', (kind, n) => {
  if (kind === 'star-taken') counted += n;
});
for (let i = 0; i < 160; i++) {
  const ops = [];
  if (chance(0.15)) ops.push(['character', null]);
  for (let j = int(2, 18); j > 0; j--) {
    const r = R();
    if (r < 0.2) ops.push(['read']);
    else if (r < 0.4) ops.push(['commit', chance(0.1) ? { start: null, keys: [] } : randomTree(int(0, 15))]);
    else if (r < 0.47) ops.push(['respec', chance(0.15) ? null : { gold: pick([0, 9999, 10000, 50000, NaN]), region: pick([undefined, 3, 2.5, 61]) }]);
    else if (r < 0.5) ops.push(['canRespec', chance(0.15) ? null : { gold: pick([0, 10000, NaN]), region: 3 }]);
    else if (r < 0.88) ops.push(['answer', ANSWERS()]);
    else if (r < 0.94) ops.push(['retry']);
    else if (r < 0.97) ops.push(['character', pick(['c1', 'c2', null])]);
    else ops.push(['account', pick(['a1', 'a2', null])]);
  }
  for (let j = 0; j < 6; j++) ops.push(['answer', ANSWERS()]);
  if (i % 4 === 0) {
    // a sky in hand, then the respec: the read answered first
    ops.unshift(['read'], ['answer', { ok: true, data: { tree: L.packTree(richTree()), stars: 98, craft: 20 } }], ['respec', { gold: pick([10000, 50000, 9999]), region: pick([3, undefined]) }], ['answer', pick([{ ok: true }, { ok: true, data: { tree: '' } }, { ok: false, error: 'firm-gold' }, { ok: false }])]);
  }
  const kept = L.packTree(randomTree(int(0, 10)));
  const sc = {
    account: pick(['a1', null]),
    character: 'c1',
    realm: chance(0.7),
    doorRespec: chance(0.9),
    noStore: chance(0.05),
    store: pick([
      {},
      { [B.FIRM_KEPT_KEY]: JSON.stringify({ 'a1|c1': { rid: 'keptrid01', tree: kept }, '|c1': { rid: 'keptrid02', tree: kept } }) },
      { [B.FIRM_TAKEN_KEY]: JSON.stringify({ 'a1|c1': ['wr.s1', 'mg.s1', 5], '|c1': [] }) },
      { [B.FIRM_KEPT_KEY]: '{bad', [B.FIRM_TAKEN_KEY]: 'null' },
      { [B.FIRM_KEPT_KEY]: JSON.stringify({ 'a1|c1': { rid: '', tree: kept } }), [B.FIRM_TAKEN_KEY]: '{bad' },
    ]),
    ops,
  };
  counted = 0;
  const got = await bookScenario(sc);
  add('book', [sc], { ...got, counted });
}
for (const b of [[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], [35, 36, 255, 1, 2, 3, 71, 72, 200, 100, 9, 10, 11, 12, 13]]) add('mintRid', [b], B.mintFirmRid((u) => u.set(b)));

add('trees', [], TABLE);
console.log(`firmament: ${write('firmament.json')} cases`);
