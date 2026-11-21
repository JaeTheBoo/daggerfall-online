// The wild zone's PvP rules as the JS answers them: the flag, the villain meter and the watch's hunt, the flag's limits,
// the PvP kit and set, the relay's vitals ledgers, the body's pick, the referee's kin law, the fall receipts and the
// remains' fit. Every case is `{ fn, a, out }`; a number that is not a safe integer (or is -0) is written `{ $f: hex }`.
// crates/dfo-arena/tests/pvp.rs replays each case and must answer the same.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

import * as flag from '../../src/systems/wild/pvpFlag.js';
import * as villain from '../../src/systems/wild/villainLaw.js';
import * as hunt from '../../src/systems/wild/villainHunt.js';
import * as rules from '../../src/systems/wild/pvpRules.js';
import * as kit from '../../src/systems/wild/pvpKit.js';
import * as set from '../../src/systems/wild/pvpSet.js';
import * as vit from '../../src/net/wild/pvpVitals.js';
import { createWildFight } from '../../src/net/wild/wildFight.js';
import * as ref from '../../src/net/wild/wildRef.js';
import * as rec from '../../src/net/wild/wildReceipt.js';
import * as law from '../../src/net/wild/wildLaw.js';
import { remainsMine, createWildRemains } from '../../src/net/wild/wildRemains.js';
import { claimedCarryKg } from '../../src/systems/inventory.js';
import { wildSelf } from '../../src/net/wild/wildSelf.js';
import * as hud from '../../src/ui/pvpHud.js';
import { villainyLine } from '../../src/ui/pvpVillainBar.js';
import { createPvpFlagHost } from '../../src/scenes/pvpFlagHost.js';
import { createPvpRulesHost } from '../../src/scenes/pvpRulesHost.js';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'arena-pvp');

const buf = new DataView(new ArrayBuffer(8));
const hex = (x) => {
  if (Number.isNaN(x)) return '7ff8000000000000'; // a NaN's sign and payload are nothing JS can see
  buf.setFloat64(0, x);
  return buf.getUint32(0).toString(16).padStart(8, '0') + buf.getUint32(4).toString(16).padStart(8, '0');
};
/** A value as the fixture writes it: every number not a safe integer (or -0) as its IEEE bits. */
const enc = (v) => {
  if (typeof v === 'number') return Number.isSafeInteger(v) && !Object.is(v, -0) ? v : { $f: hex(v) };
  if (Array.isArray(v)) return v.map(enc);
  if (v && typeof v === 'object')
    return Object.fromEntries(
      Object.entries(v)
        .filter(([, x]) => x !== undefined && typeof x !== 'function')
        .map(([k, x]) => [k, enc(x)]),
    );
  return v === undefined ? null : v;
};

/** mulberry32: the inputs' own stream (the Rust side reads the inputs, it never draws them). */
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
const R = rng(0x9e1d);
const pick = (list) => list[Math.floor(R() * list.length)];
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));

const NUMS = [
  0, -0, 1, -1, 0.5, 1.5, 2.5, -2.5, 0.49999999999999994, 29, 30, 31, 44, 45, 46, 99, 100, 150, 199.5, 299.9, 300, 301,
  4999, 4999.5, 5000, 9999, 10000, 10001, 59999, 60000, 60001, 1e9, 1e21, NaN, Infinity, -Infinity,
];
const cases = [];
const add = (fn, a, o) => cases.push({ fn, a: enc(a), out: enc(o) });

// ── pvpFlag ──────────────────────────────────────────────────────────────────────────────────────────────────────────
for (let k = 0; k < 300; k++) {
  const q = {
    on: R() < 0.5,
    level: pick([1, 29, 30, 31, 29.5, NaN, -5, 100]),
    fightAt: pick([-Infinity, 0, 1000, 59_000, 60_000, 61_000, 1e12, NaN, 1e30]),
    now: pick([0, 1000, 60_000, 61_000, 120_001, 1e12, NaN]),
    red: R() < 0.3,
  };
  add('pvpFlagRefusal', q, flag.pvpFlagRefusal(q));
}
for (const fa of NUMS) for (const now of [0, 1, 60_000, 60_001, 1e9, NaN, Infinity]) {
  add('pvpFlagCanDrop', [fa, now], flag.pvpFlagCanDrop(fa, now));
  add('pvpAggroLeft', [fa, now], flag.pvpAggroLeft(fa, now));
}
for (const cl of [...NUMS, null]) add('pvpYoung', [cl], flag.pvpYoung(cl));

// ── villainLaw ───────────────────────────────────────────────────────────────────────────────────────────────────────
for (const n of [...NUMS, -7.9, 7.9, 12_345]) {
  add('villainClamp', [n], villain.villainClamp(n));
  add('isVillain', [n], villain.isVillain(n));
  add('villainRaidLowers', [n], villain.villainRaidLowers(n));
  for (const d of [0, 1, -1, 2.7, -2.7, 5000, -20000, NaN, Infinity]) add('villainAfter', [n, d], villain.villainAfter(n, d));
}
for (let k = 0; k < 300; k++) {
  const q = {
    killer: pick([null, 30, 40, 45, 50, 35.5, NaN, 1e300]),
    victim: pick([null, 30, 31, 35, 40, 45, -3]),
    flagged: R() < 0.6,
    defended: R() < 0.2,
  };
  add('villainKillPoints', q, villain.villainKillPoints(q));
  const kl = pick([30, 31, 45, NaN, Infinity]),
    ml = pick([28, 29, 30, 31, 44, 45, -Infinity, NaN]);
  add('villainMonsterLowers', [kl, ml], villain.villainMonsterLowers(kl, ml));
}
add('villainQuestLowers', [], villain.villainQuestLowers());

// ── villainHunt ──────────────────────────────────────────────────────────────────────────────────────────────────────
for (let k = 0; k < 300; k++) {
  const a = [
    pick([0, 1000, 5e5]),
    pick([0, 999, 30_000, 59_999, 60_000, 150_000, 1e6, NaN, -40_000]),
    int(0, 8),
    int(0, 7),
  ];
  a[1] += a[0];
  add('huntDue', a, hunt.huntDue(...a));
}
const SKILL_VALS = [0, 5, 37, 37.5, 100, -3, NaN, -0, 250];
for (let k = 0; k < 30; k++) {
  const skills = {},
    stats = {};
  for (let id = 0; id < 35; id++) skills[id] = pick(SKILL_VALS);
  for (const s of hunt.HUNT_BLOCK_STATS) stats[s] = pick([0, 40, 55.7, -12.5, NaN, 100]);
  const level = pick([1, 30, 31.9, 0, -4, NaN, 75]);
  const m = hunt.villainMirror({ level }, { skill: (_, id) => skills[id], stat: (_, s) => stats[s] });
  add('villainMirror', { level, skills: Object.values(skills), stats }, m);
  const entity = {
    ...(R() < 0.5 ? { skillOverrides: { 28: 12, 20: 99 } } : {}),
    ...(R() < 0.7 ? { stats: { agility: pick([0, 50, 60]), luck: 70, intelligence: 40 } } : {}),
  };
  add('mirrorOnto', { entity: structuredClone(entity), mirror: m }, hunt.mirrorOnto(entity, m));
}
for (const d of [...NUMS, 19, 20, 29, 30, 31, 10.1]) for (const h of [true, false])
  add('hunterTaken', [h, d], hunt.hunterTaken({ villainHunter: h }, d));
for (let k = 0; k < 64; k++) {
  const o = { meterRed: !!(k & 1), zone: !!(k & 2), outdoors: !!(k & 4), settled: !!(k & 8), alive: !!(k & 16) };
  add('villainHunted', o, hunt.villainHunted(o));
}
for (const s of [true, false]) for (const r of [true, false]) {
  add('peaceFor', [s, r], hunt.peaceFor(s, r));
  add('streetsStrike', [s, r], hunt.streetsStrike(s, r));
}

// ── pvpRules: the ward, the spared fall and the buffs the flag ends, as one stream ─────────────────────────────────
{
  const KINDS = [...rules.PVP_DISPEL_KINDS, 'curse', 'damageHealth', 'paralyze'];
  const effect = () =>
    R() < 0.08
      ? null
      : {
          kind: pick(KINDS),
          permanent: R() < 0.1,
          bundleDuel: R() < 0.1,
          bundleKit: R() < 0.1,
          heldItem: R() < 0.2,
          bundleSelfCast: R() < 0.4,
          bundleAlly: R() < 0.2,
        };
  const spell = () => {
    const effects = R() < 0.1 ? null : Array.from({ length: int(0, 3) }, () => (R() < 0.1 ? null : { type: pick([8, 9, 13, 14, 18, 20, 31, 35, 1, 2, 4, '14']) }));
    return { ...(R() < 0.15 ? { pvpKit: pick(['heal', null]) } : {}), rangeType: pick([0, 0, 1, 2, '0']), effects };
  };
  let limited = false;
  rules.setPvpLimitedSource(() => limited);
  for (let k = 0; k < 400; k++) {
    const r = R();
    let op;
    if (r < 0.03) {
      rules.setPvpLimitedSource(() => limited);
      op = { op: 'reset', out: null };
    } else if (r < 0.15) {
      limited = !limited;
      op = { op: 'limited', v: limited, out: null };
    } else if (r < 0.3) op = { op: 'barred', limited, out: rules.pvpLevitateBarred() };
    else if (r < 0.42) {
      const g = R() < 0.5,
        l = R() < 0.5;
      rules.notePvpGround(g, l);
      op = { op: 'ground', g, l, out: null };
    } else if (r < 0.5) op = { op: 'spared', out: rules.pvpFallSpared() };
    else if (r < 0.58) op = { op: 'takeSpare', out: rules.takePvpFallSpare() };
    else if (r < 0.66) op = { op: 'takeHeld', out: rules.takePvpHeldTaken() };
    else if (r < 0.82) {
      const list = R() < 0.05 ? undefined : Array.from({ length: int(0, 6) }, effect);
      const entity = { activeEffects: list && structuredClone(list) };
      const edge = R() < 0.4;
      const n = rules.stripPvpBuffs(entity, edge);
      op = { op: 'strip', list: list ?? null, edge, out: { n, kept: entity.activeEffects ?? null } };
    } else {
      const sp = spell();
      op = { op: 'refusal', sp, limited, out: rules.pvpSpellRefusal(sp, limited) };
    }
    op.state = { spared: rules.pvpFallSpared() };
    cases.push({ fn: 'rulesStep', a: enc(op), out: null });
  }
  add('rulesTexts', [], [rules.pvpRestText(), rules.pvpRideText(), rules.pvpDispelText()]);
}

// ── pvpRulesHost: the poll ───────────────────────────────────────────────────────────────────────────────────────────
{
  let on = false,
    inZone = true;
  const lines = [];
  const motor = { grounded: true, levitating: false, transportMode: 'Foot' };
  const entity = { activeEffects: [], items: [] };
  const host = createPvpRulesHost({ on: () => on, fightLeft: () => 0 }, motor, entity, (l) => lines.push(l), {
    zone: () => inZone,
    every: null,
  });
  for (let k = 0; k < 100; k++) {
    const r = R();
    if (r < 0.15) on = !on;
    else if (r < 0.2) inZone = !inZone;
    motor.grounded = R() < 0.7;
    motor.levitating = R() < 0.2;
    motor.transportMode = pick(['Foot', 'Foot', 'Horse', 'Cart', 'Ship', 'Dragon']);
    entity.activeEffects = Array.from({ length: int(0, 4) }, () => ({
      kind: pick(['shield', 'levitate', 'regenerate', 'curse', 'jumping']),
      heldItem: R() < 0.3,
      bundleSelfCast: R() < 0.5,
    }));
    const before = structuredClone(entity.activeEffects);
    lines.length = 0;
    host.tick();
    cases.push({
      fn: 'rulesTick',
      a: enc({ on, inZone, grounded: motor.grounded, levitating: motor.levitating, mode: motor.transportMode, list: before }),
      out: enc({ kept: entity.activeEffects, lines: [...lines], limited: host.limited(), spared: rules.pvpFallSpared() }),
    });
  }
}

// ── pvpKit ───────────────────────────────────────────────────────────────────────────────────────────────────────────
const RAW_SLOTS = [
  null,
  undefined,
  5,
  'damage',
  {},
  { id: 'damage' },
  { id: 'damage', pick: 3, icon: 7 },
  { id: 'damage', pick: 5, icon: 69 },
  { id: 'damage', pick: 2, icon: -1 },
  { id: 'damage', pick: '1', icon: 1.5 },
  { id: 'resist', pick: 4, icon: 0 },
  { id: 'resist', pick: 6 },
  { id: 'fortify', pick: 7, icon: 68 },
  { id: 'fortify', pick: 8 },
  { id: 'cure', icon: 49 },
  { id: 'cure', icon: 50, pick: 2 },
  { id: 'cure' },
  { id: 'heal', pick: 3 },
  { id: 'jump' },
  { id: 'speed', icon: 12 },
  { id: 'resurrect' },
  { id: 'regen', icon: 1 },
  { id: 'nope', icon: 3 },
  { id: 'shield', icon: 47 },
  { id: 'reflect' },
  { id: 'absorb', icon: 25 },
  [1, 2],
];
for (const raw of RAW_SLOTS) for (const i of [0, 1, 3, 7, 8, 13]) add('kitSlotOf', { raw: raw ?? null, i }, kit.kitSlotOf(raw, i));
for (const bar of [null, [], RAW_SLOTS.slice(0, 8), RAW_SLOTS.slice(8, 20), RAW_SLOTS, { 0: { id: 'heal' } }, 'x'])
  add('kitBarOf', [bar], kit.kitBarOf(bar));
for (const raw of RAW_SLOTS) add('kitSlotName', [raw ?? null], kit.kitSlotName(raw));
for (const id of [...kit.KIT_IDS, 'nope']) {
  for (const s of [...NUMS, 120, 250]) add('kitScale', [id, s], kit.kitScale(id, s));
  for (const m of [...NUMS, 37, 333, 1234]) add('kitCost', [id, m], kit.kitCost(id, m));
}
for (const n of [...NUMS, 255, 256, 7.5, 1e6]) for (const l of [1, 3, 30, 0, 2.9, NaN])
  add('kitMagnitude', [n, l], kit.kitMagnitude(n, l));
for (let k = 0; k < 100; k++) {
  const id = pick([...kit.KIT_IDS, 'nope']);
  const p = pick([0, 1, 2, 3, 4, 5, 6, 7]);
  const o = { skill: pick([0, 50, 100, 150, 233, 300, 400, NaN]), level: pick([1, 5, 30, 45, 0, NaN]), maxHealth: pick([0, 100, 250, 1234, 3000, NaN]) };
  add('kitEffects', { id, pick: p, ...o }, kit.kitEffects(id, p, o));
  add('kitSchool', { id, pick: p }, kit.kitSchool(id, p));
  const slot = pick(RAW_SLOTS);
  const so = { ...o, maxMagicka: pick([0, 50, 120, 333, NaN]) };
  add('kitSpell', { slot: slot ?? null, ...so }, kit.kitSpell(slot, so));
}
for (const v of [null, 'heal', 'nope', 'cure']) for (const active of [true, false]) {
  const sp = v === null ? null : { pvpKit: v };
  add('kitRefusal', { kit: v, active }, kit.kitRefusal(sp, active));
}

// ── pvpSet ───────────────────────────────────────────────────────────────────────────────────────────────────────────
const KIT_RAWS = RAW_SLOTS.filter((r) => r && typeof r === 'object' && !Array.isArray(r));
for (const raw of RAW_SLOTS) add('kitEntry', [raw ?? null], set.kitEntry(raw));
const madeList = () => Array.from({ length: int(0, 30) }, () => pick(KIT_RAWS));
for (let k = 0; k < 50; k++) {
  const raw = R() < 0.1 ? pick([null, 'x', {}]) : madeList();
  add('kitMadeOf', [raw], set.kitMadeOf(raw));
  const made = set.kitMadeOf(madeList());
  const slot = pick(KIT_RAWS);
  add('makeKit', [made, slot], set.makeKit(made, slot));
  const i = pick([0, 1, 5, 23, -1, 1.5, 40]);
  add('unmakeKit', [made, i], set.unmakeKit(made, i));
}
const ENTRIES = [
  null,
  { type: 'kit', kit: { id: 'heal' } },
  { type: 'kit', kit: { id: 'cure' } },
  { type: 'kit', kit: { id: 'damage', pick: 3 } },
  { type: 'kit', kit: null },
  { type: 'item', kind: 'potion', key: 'p:1', name: 'Potion' },
  { type: 'item', kind: 'potion', key: 'p:1' },
  { type: 'item', kind: 'potion', key: 'p:1', name: 12 },
  { type: 'item', kind: 'potion', key: 'p:1', name: true },
  { type: 'item', kind: 'potion', key: 'p:1', name: ['a', 1, null] },
  { type: 'item', kind: 'potion', key: 'p:1', name: { a: 1 } },
  { type: 'item', kind: 5, key: 'p:1' },
  { type: 'item', key: 'p:1' },
  { type: 'spell', index: 3 },
];
for (let k = 0; k < 35; k++) {
  const raw =
    R() < 0.15
      ? pick([null, { v: 1, set: [] }, { v: 2 }, { v: '2', set: [] }, { v: 2, set: 'x' }])
      : { v: 2, set: Array.from({ length: int(0, 20) }, () => pick(ENTRIES)), made: R() < 0.2 ? null : madeList() };
  add('pvpStoreOf', [raw], set.pvpStoreOf(raw));
  const v1 = R() < 0.2 ? null : Array.from({ length: int(0, 10) }, () => pick(RAW_SLOTS) ?? null);
  const main = Array.from({ length: int(0, 3) }, () => pick(ENTRIES));
  add('pvpStoreFromV1', [v1, main], set.pvpStoreFromV1(v1, main));
}
for (const id of [...kit.KIT_IDS, 'nope']) add('kitTag', [id], [set.kitTag(id), set.kitCostLine(id)]);
for (const n of [...NUMS, 1, 999, 1001, 59_000.5]) add('pvpSetLockLine', [n], set.pvpSetLockLine(n));
for (let k = 0; k < 150; k++) {
  const o = {
    kit: R() < 0.8,
    cost: pick([0, 5, 12, 40]),
    magicka: pick([0, 4.5, 12, 100]),
    last: R() < 0.3,
    castAt: pick([-Infinity, 0, 500, 1000, NaN]),
    recoverMs: pick([0, -5, 750, 1500, NaN]),
    now: pick([0, 600, 1200, 3000]),
    locked: R() < 0.3,
  };
  add('pvpSlotMarks', o, set.pvpSlotMarks(o));
}

// ── pvpVitals: the ledgers as one stream a fighter ───────────────────────────────────────────────────────────────────
/** The ledgers' digest: FNV-1a 64 over each number's little-endian bits (NaN canonical; a string its UTF-16 units), in
 *  a fixed order, its low 32 bits - or null for none. */
const vitalsSnap = (f) => {
  const v = f.vitals;
  if (!v) return null;
  const xs = [v.heard ? 1 : 0, v.mp, v.fp, v.credit, v.creditAt, v.at];
  for (const u of [1, 2, 3]) xs.push(v.potion[u] ?? NaN);
  xs.push(v.shieldTo, v.absorbTo, v.regenTo, v.castC, v.castAt, v.castTo.length);
  for (const t of v.castTo) for (let i = 0; i < t.length; i++) xs.push(t.charCodeAt(i));
  xs.push(v.shafts, v.shaftAt, v.fastK, v.fastAt);
  for (const k of Object.keys(v.swings).sort()) {
    for (let i = 0; i < k.length; i++) xs.push(k.charCodeAt(i));
    xs.push(v.swings[k][0], v.swings[k][1]);
  }
  let h = 0xcbf29ce484222325n;
  const b = new DataView(new ArrayBuffer(8));
  for (const x of xs) {
    b.setFloat64(0, Number.isNaN(x) ? NaN : x, true);
    for (let i = 0; i < 8; i++) h = ((h ^ BigInt(b.getUint8(i))) * 0x100000001b3n) & 0xffffffffffffffffn;
  }
  return (h & 0xffffffffn).toString(16).padStart(8, '0');
};
for (let run = 0; run < 8; run++) {
  const f = { max: pick([100, 250, 3000, 10_000]) };
  let now = pick([0, 1e6, 1.7e12]);
  const ops = [];
  for (let k = 0; k < 150; k++) {
    now += pick([0, 0, 16, 100, 249, 250, 450, 1000, 1499, 5001, 15_000, 60_001]);
    const r = R();
    let op;
    if (r < 0.14) {
      const report = { mp: pick([0, 5000, 10000, 12345.6, -5, NaN, 7777.5]), fp: pick([0, 3000, 10000, NaN]), use: R() < 0.15 ? null : Array.from({ length: int(0, 10) }, () => pick([1, 2, 3, 10, 11, 12, 13, 15, 16, 17, 20, 21, 9, 0, 1.5, '1'])) };
      const o = { flagged: R() < 0.7, fresh: R() < 0.8, cl: pick([null, 1, 30, 45, 60, 2.5]), resto: pick([0, 100, 200, 300, 400]) };
      vit.vitalsReport(f, report, now, o);
      op = { op: 'report', report, o, out: null };
    } else if (r < 0.22) op = { op: 'payMagicka', pct: pick([6, 8, 12, 25, 0]), out: null };
    else if (r < 0.28) op = { op: 'payFatigue', n: pick([5, 100, 0, 3000]), out: null };
    else if (r < 0.36) op = { op: 'shaftPaid', out: null };
    else if (r < 0.42) op = { op: 'bowFastCut', d: pick([0, 1, 10, 37, -3, 1.5]), w: pick([null, 129, 130, 131]), out: null };
    else if (r < 0.5) op = { op: 'swingPaid', to: pick(['a', 'b', 'c']), out: null };
    else if (r < 0.54) op = { op: 'creditHeal', hp: pick([0, 10, 55.5, -4, 5000]), out: null };
    else if (r < 0.58) op = { op: 'healCredit', out: null };
    else if (r < 0.61) op = { op: 'spendCredit', n: pick([0, 3, 77.7, -2]), out: null };
    else if (r < 0.64) op = { op: 'shieldPaid', out: null };
    else if (r < 0.7) op = { op: 'kitLanded', id: pick(['heal', 'shield', 'absorb', 'regen', 'jump']), hp: pick([null, 5, 40, 1e6]), resto: pick([0, 150, 300]), out: null };
    else if (r < 0.8) op = { op: 'castPaid', c: pick([null, 1, 2, 3, 2.5]), to: pick(['a', 'b']), out: null };
    else if (r < 0.84) op = { op: 'absorbLanded', out: null };
    else if (r < 0.92) op = { op: 'runPaid', m: pick([0, 1, 5, 20, -1, NaN]), ms: pick([0, 100, 500, 1000, 3000, -5]), out: null };
    else if (r < 0.96) op = { op: 'vitalsCarry', out: null };
    else op = { op: 'vitalsTake', c: pick([null, { mp: 3000, fp: 2000 }, { mp: NaN, fp: 1 }, { mp: 12000.4, fp: -3 }]), out: null };
    switch (op.op) {
      case 'payMagicka': op.out = vit.payMagicka(f, op.pct, now); break;
      case 'payFatigue': op.out = vit.payFatigue(f, op.n, now); break;
      case 'shaftPaid': op.out = vit.shaftPaid(f, now); break;
      case 'bowFastCut': op.out = vit.bowFastCut(f, op.d, now, op.w); break;
      case 'swingPaid': op.out = vit.swingPaid(f, op.to, now); break;
      case 'creditHeal': vit.creditHeal(f, op.hp, now); break;
      case 'healCredit': op.out = vit.healCredit(f, now); break;
      case 'spendCredit': vit.spendCredit(f, op.n, now); break;
      case 'shieldPaid': op.out = vit.shieldPaid(f, now); break;
      case 'kitLanded': vit.kitLanded(f, op.id, now, { hp: op.hp, resto: op.resto }); break;
      case 'castPaid': op.out = vit.castPaid(f, op.c, op.to, now); break;
      case 'absorbLanded': vit.absorbLanded(f, now); break;
      case 'runPaid': vit.runPaid(f, op.m, op.ms, now); break;
      case 'vitalsCarry': op.out = vit.vitalsCarry(f); break;
      case 'vitalsTake': vit.vitalsTake(f, op.c, now); break;
    }
    op.now = now;
    op.state = vitalsSnap(f);
    ops.push(op);
  }
  add('vitalsRun', { max: f.max, ops: ops.map(({ state, out, ...o }) => o) }, ops.map(({ state, out }) => ({ state, out })));
}
for (const cl of [...NUMS, null, 2, 44]) {
  add('healthCapAt', [cl, 3000], vit.healthCapAt(cl));
  add('healthCapAt', [cl, 1234.5], vit.healthCapAt(cl, 1234.5));
  add('potionHealAt', [cl], vit.potionHealAt(cl));
  add('kitHealShare', [cl], vit.kitHealShare(cl));
}

// ── wildFight: the body's pick, over a fake wire ─────────────────────────────────────────────────────────────────────
for (let run = 0; run < 3; run++) {
  let now = 1000,
    can = true,
    fair = true,
    sendMode = 'ok';
  const sent = [],
    bodies = [];
  const fight = createWildFight({
    send: (d, o) => {
      sent.push({ d: structuredClone(d), room: o?.room ?? null });
      if (sendMode === 'throw') throw new Error('socket');
      return sendMode === 'ok' ? true : sendMode === 'false' ? false : 1;
    },
    now: () => now,
    can: () => can,
    fair: () => fair,
    onBody: (from, b) => bodies.push({ from, b: structuredClone(b) }),
  });
  const PEERS = ['p1', 'p2', 'p3', 'p4'];
  const lastFell = {};
  let lastPeer = 'p1';
  const ITEM = () => pick([{ templateIndex: 5, material: 2 }, { templateIndex: 70000 }, { templateIndex: 3.5 }, { name: 'x' }, null, { templateIndex: 9, material: -1 }]);
  const ops = [];
  for (let k = 0; k < 150; k++) {
    now += pick([0, 0, 50, 100, 500, 2000, 4000, 10_001]);
    sent.length = 0;
    bodies.length = 0;
    const r = R();
    let op;
    if (r < 0.03) can = !can, (op = { op: 'can', v: can });
    else if (r < 0.06) fair = !fair, (op = { op: 'fair', v: fair });
    else if (r < 0.1) sendMode = pick(['ok', 'ok', 'false', 'throw', 'one']), (op = { op: 'send', v: sendMode });
    else if (r < 0.22) {
      op = { op: 'blow', to: pick(PEERS), kind: pick(['strike', 'spell', 'worn']), body: { d: pick([0, 12, 40]), by: 'me', k: 'x', n: 99 } };
      op.out = fight.blow(op.to, op.kind, op.body);
    } else if (r < 0.26) {
      op = { op: 'offerWorn', killer: pick(PEERS), s: 'abc', records: [ITEM()] };
      op.out = fight.offerWorn(op.killer, op.s, op.records);
    } else if (r < 0.42) {
      op = { op: 'fell', peer: pick(PEERS), r: pick(['r1', 'r2', 'r3']), room: pick([null, 'world:1,2']) };
      fight.fell(op.peer, op.r, op.room);
      lastFell[op.peer] = op.r;
      lastPeer = op.peer;
    } else if (r < 0.62) {
      const peer = R() < 0.7 ? lastPeer : pick(PEERS);
      op = { op: 'frame', peer, d: R() < 0.1 ? null : { k: pick(['worn', 'worn', 'pick']), s: R() < 0.7 ? (lastFell[peer] ?? 'r1') : pick(['r1', 'r2', 'r3']), items: R() < 0.1 ? 'x' : Array.from({ length: int(0, 4) }, ITEM) }, sub: pick([null, 'acct']) };
      fight.onFrame(op.peer, op.d, op.sub);
    } else if (r < 0.85) {
      const open = fight.bodies();
      op = { op: 'pick', peer: open.length && R() < 0.8 ? pick(open) : pick(PEERS), i: pick([0, 0, 1, 2, -1, 1.5, 5]) };
      op.out = fight.pick(op.peer, op.i);
    } else if (r < 0.9) op = { op: 'tick' }, fight.tick();
    else if (r < 0.92) op = { op: 'reset' }, fight.reset();
    else op = { op: 'look' };
    op.now = now;
    const look = { bodies: fight.bodies(), body: Object.fromEntries(PEERS.map((p) => [p, structuredClone(fight.body(p))])) };
    ops.push({ ...op, res: { out: op.out ?? null, sent: [...sent], bodies: [...bodies], look } });
  }
  add('fightRun', ops.map(({ res, out, ...o }) => o), ops.map((o) => o.res));
}

// ── wildRef: kin, guilds and the safe streets ────────────────────────────────────────────────────────────────────────
const MARKS = [null, undefined, '', 'g1', 'g2', 5];
for (const a of MARKS) for (const b of MARKS) add('sameGuild', [a ?? null, b ?? null], ref.sameGuild(a, b));
for (let k = 0; k < 300; k++) {
  const o = { party: R() < 0.2, duel: R() < 0.2, guilds: R() < 0.2 ? null : [pick(MARKS) ?? null, pick(MARKS) ?? null] };
  add('wildKin', o, ref.wildKin(o));
  const a = { streets: R() < 0.5, vi: pick([0, 4999, 5000, null, 10_000]) },
    t = { streets: R() < 0.5, vi: pick([0, 4999, 5000, null]) };
  add('wildStreetsBar', [a, t], ref.wildStreetsBar(a, t));
}
add('wildConsts', [], { WILD_REF: ref.WILD_REF, WILD_GRACE: ref.WILD_GRACE, WILD_BAR: ref.WILD_BAR, down: ref.WILD_DOWN_SAY_MIN_MS, prefix: ref.WILD_FALL_PREFIX });

// ── wildReceipt: the client's reads ──────────────────────────────────────────────────────────────────────────────────
const b64 = (s) => Buffer.from(s, 'utf8').toString('base64').replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
const b64bytes = (u8) => Buffer.from(u8).toString('base64').replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
const fall = () => ({ f: 'fallen_1', c: pick(['', 'r0123456789abcdef0123']), k: 'killer-2', r: 'a1b2c3d4e5f6', w: pick([-1, 0, 15]), i: 1_700_000_000, e: 1_700_003_600 });
const collect = () => ({ r: 'a1b2c3d4e5f6', k: 'killer-2', c: 'r0123456789abcdef0123', i: 1_700_000_000, e: 1_700_000_300 });
const wreck = () => ({ f: 'fallen_1', c: 'r0123456789abcdef0123', k: 'killer-2', kc: 'rfedcba9876543210fedc', r: 'a1b2c3d4e5f6', u: 77, b: 1, m: 'sea:3,4', i: 1_700_000_000, e: 1_700_003_600 });
const MUT = [
  (c) => c,
  (c) => ({ ...c, wt: [3, 4] }),
  (c) => ({ ...c, wt: [3, 65536] }),
  (c) => ({ ...c, wt: [3] }),
  (c) => ({ ...c, wt: null }),
  (c) => ({ ...c, m: 'world:1,2' }),
  (c) => ({ ...c, m: 'World:1,2' }),
  (c) => ({ ...c, m: 'abcdefghijklm:1' }),
  (c) => ({ ...c, m: 'sea:' }),
  (c) => ({ ...c, m: 'sea:a b' }),
  (c) => ({ ...c, m: 'sea:a:b:c' }),
  (c) => ({ ...c, kc: 'r0123456789abcdef0123' }),
  (c) => ({ ...c, kc: 'x' }),
  (c) => ({ ...c, g: 1 }),
  (c) => ({ ...c, g: 2 }),
  (c) => ({ ...c, g: 1.0 }),
  (c) => ({ ...c, vp: 500 }),
  (c) => ({ ...c, vp: 0 }),
  (c) => ({ ...c, vp: 10_001 }),
  (c) => ({ ...c, w: 16 }),
  (c) => ({ ...c, w: -2 }),
  (c) => ({ ...c, w: 1.5 }),
  (c) => ({ ...c, f: c.k }),
  (c) => ({ ...c, f: 'abc' }),
  (c) => ({ ...c, f: 'a'.repeat(41) }),
  (c) => ({ ...c, f: 'abc!' }),
  (c) => ({ ...c, r: 'A1B2C3D4E5F6' }),
  (c) => ({ ...c, c: 'r0123' }),
  (c) => ({ ...c, e: c.i }),
  (c) => ({ ...c, e: c.i + 3601 }),
  (c) => ({ ...c, e: c.i + 301 }),
  (c) => ({ ...c, i: 1.5 }),
  (c) => ({ ...c, s: 1 }),
  (c) => ({ ...c, n: null }),
  (c) => ({ ...c, u: 5 }),
  (c) => ({ ...c, b: 0 }),
  (c) => ({ ...c, b: 2 }),
  (c) => ({ ...c, u: 0 }),
  (c) => ({ ...c, u: 2147483648 }),
  (c) => ({ ...c, extra: 1.25, deep: { x: [1, 2.5] } }),
  (c) => ({ ...c, w: undefined }),
  (c) => [c],
];
const tokens = [];
for (const [V, make] of [['f1', fall], ['g1', collect], ['n1', wreck]])
  for (const [k, m] of MUT.entries())
    for (const sig of k ? ['', 'c2ln'] : ['', 'c2ln', 'ñ'.repeat(200), 'ñ'.repeat(400)]) tokens.push(`${V}.${b64(JSON.stringify(m(make())))}.${sig}`);
tokens.push(
  'f1..',
  'f1.e30.',
  'f1.e30',
  'f1.e30..',
  'f2.e30.',
  'f1.a.',
  'f1.YQ.',
  'f1.bnVsbA.',
  'f1.' + b64('﻿' + JSON.stringify(fall())) + '.',
  'f1.' + b64(' ' + JSON.stringify(fall()) + '\n') + '.',
  'f1.' + b64bytes(new Uint8Array([0xef, 0xbb, 0xbf, 0x7b, 0x7d])) + '.',
  'f1.' + b64bytes(new Uint8Array([0x7b, 0xff, 0x7d])) + '.',
  'f1.' + b64(JSON.stringify(fall())) + 'A.',
  'f1.' + b64(JSON.stringify(fall())) + '=.',
  'f1.' + 'A'.repeat(600) + '.',
  12,
  null,
);
for (const tok of tokens)
  add('readReceipts', [tok], [rec.readWildReceipt(tok), rec.readWildCollect(tok), rec.readSeaWreck(tok)]);
for (const c of [null, {}, { g: 1 }, { g: 0 }, { g: '1' }]) add('wildFallGraceS', [c], rec.wildFallGraceS(c));

// ── wildLaw and wildRemains: the drop fitted, the killer's piece, whose remains ─────────────────────────────────────
const ITEMS = [
  { name: 'Dagger', templateIndex: 3, stackCount: 1 },
  { name: 'Gold', stackCount: 1234, w: 0.1 },
  { name: 'ñandú – ☃ 🐉', v: [1, 2.5, -0, 1e21, 1e-7, 123456789012] },
  { name: 'x'.repeat(3000) },
  { name: 'y'.repeat(4080) },
  { name: 'z'.repeat(4100) },
  { q: '"quoted"\\\n\t\u0001\u001f\u007f' },
  null,
  [1, { a: null }],
  'str',
  17,
  true,
];
for (const it of ITEMS) add('recordFits', [it], law.recordFits(it));
add('remainsItems', ITEMS, null);
for (let k = 0; k < 120; k++) {
  const ix = Array.from({ length: int(0, 140) }, () => int(0, ITEMS.length - 1));
  const list = R() < 0.05 ? 'x' : ix.map((i) => ITEMS[i]);
  // the kept records are always the list's head: their count says them
  add('remainsFit', [typeof list === 'string' ? null : ix], law.remainsFit(list).length);
}
for (let k = 0; k < 200; k++) {
  const r = { wk: pick([null, '', 'k1', 'k2']), wi: pick([-1, 0, 3]) };
  const i = pick([-1, 0, 3, 4]);
  add('remainsNamedFor', [r, i], law.remainsNamedFor(r, i));
  const m = { r: 'r1', os: pick([null, '', 'a1', 'a2']), oid: pick([null, '', 'p1', 'p2']) };
  const q = [pick([null, '', 'a1']), pick([null, '', 'p1']), pick([null, '', 'r1', 'r2'])];
  add('remainsMine', [m, ...q], remainsMine(m, ...q));
}
for (const s of [null, {}, { acct: '' }, { acct: 'a1' }])
  for (const sess of [null, 'bad', '{"id":"s1"}', '{"id":"s1","secret":"k"}', '{"id":"","secret":"k"}', '{"secret":"k"}']) {
    let sid = null; // the session as accountClient.js storedSession hands it: its id, where it has a secret
    try {
      const v = JSON.parse(sess);
      if (typeof v?.secret === 'string' && v.secret) sid = v.id ?? null;
    } catch {}
    add('wildSelf', [s?.acct ?? null, sid], wildSelf(s, { getItem: () => sess }));
  }

// ── pvpHud and the villain bar ───────────────────────────────────────────────────────────────────────────────────────
for (const n of [...NUMS, 24_100, 999, 1001]) add('pvpLockSecs', [n], hud.pvpLockSecs(n));
for (const kind of [null, 'white', 'gold', 'red']) for (const left of [0, -1, 1, 12_345, 30_000, 59_999, 60_000, 90_000, NaN])
  for (const lock of [60_000, 0, 1000]) add('pvpRing', [kind, left, lock], hud.pvpRing(kind, left, lock));
for (let k = 0; k < 120; k++) {
  const g = { by: pick(['me', 'p1']), to: pick(['me', 'p2']), d: pick([0, 12, 7.5, -1]) };
  const me = pick(['me', null]);
  const names = { p1: pick([null, 'Ann']), p2: pick([null, 'Bo']), me: 'Me' };
  add('pvpHitLine', [g, me, names], hud.pvpHitLine(g, me, (id) => names[id] ?? null));
}
add('pvpHitsAdd', [['a', 'b', 'c'], 'n'], hud.pvpHitsAdd(['a', 'b', 'c'], 'n'));
add('pvpHitsAdd', [[], 'n'], hud.pvpHitsAdd([], 'n'));
add('hudTexts', [7], [hud.pvpCombatLabel(), hud.pvpSecsText(7), hud.pvpHitsTitle(), hud.pvpPortalLockText(7), hud.pvpRestLockText(7), hud.pvpLockOverText(), hud.pvpSlewText('Ann'), hud.pvpSlewText(null)]);
for (const n of [0, 1, 999, 1000, 4999, 5000, 9999, 10_000, 1_234_567, -1234]) add('villainyLine', [n], villainyLine(n));

// ── pvpFlagHost: the flag, the skulls and the lock, over a fake link ─────────────────────────────────────────────────
for (let run = 0; run < 3; run++) {
  let now = 1_000_000,
    inZone = true;
  const said = [],
    flags = [];
  const link = { id: 'me', wildOk: true, setWildFlag: (v) => flags.push(v) };
  const player = { level: pick([12, 30, 45]) };
  const level0 = player.level;
  const host = createPvpFlagHost(() => link, player, (l) => said.push(l), { say: (l) => said.push(`talk:${l}`) }, {
    doc: null,
    now: () => now,
    zone: () => inZone,
    keyActions: () => [],
    keyWord: () => 'Caps',
    windowUp: () => false,
  });
  const PEERS = ['me', 'p1', 'p2', 'p3'];
  const ops = [];
  for (let k = 0; k < 100; k++) {
    now += pick([0, 50, 1000, 10_000, 30_000, 59_999, 60_001]);
    said.length = 0;
    flags.length = 0;
    const r = R();
    let op;
    if (r < 0.04) op = { op: 'zone', v: (inZone = !inZone) };
    else if (r < 0.06) op = { op: 'level', v: (player.level = pick([12, 29.9, 30, 45])) };
    else if (r < 0.18) op = { op: 'toggle', out: host.toggle() };
    else if (r < 0.24) op = { op: 'leave', out: host.leave() };
    else if (r < 0.3) op = { op: 'beat', out: (host.beat(), null) };
    else if (r < 0.36) {
      const id = pick(PEERS),
        name = pick([null, '', 'Stranger', `N${id}`]);
      host.mask(null, null)({ id, name });
      op = { op: 'name', id, name };
    } else {
      const k2 = pick(['flag', 'flag', 'vil', 'bar', 'fell', 'hp', 'hp', 'hp', 'other']);
      const g =
        k2 === 'flag'
          ? { k: 'flag', id: pick(PEERS), f: pick([0, 1, 1]), ...(R() < 0.5 ? { a: pick([0, 5000, 60_000]) } : {}), ...(R() < 0.3 ? { v: 1 } : {}) }
          : k2 === 'vil'
            ? { k: 'vil', n: pick([0, 4999, 5000, 9000]) }
            : k2 === 'bar'
              ? { k: 'bar', id: pick(PEERS), h: pick([0, 50, 100]), ...(R() < 0.5 ? { s: 25 } : {}) }
              : k2 === 'fell'
                ? { k: 'fell', id: pick(PEERS), by: pick(PEERS) }
                : k2 === 'hp'
                  ? { k: 'hp', by: pick(PEERS), to: pick(PEERS), d: pick([0, 5, 12]), h: R() < 0.3 ? undefined : [[pick(PEERS), pick([0, 10, 99, 250]), pick([0, 100, 250])]] }
                  : { k: 'other' };
      op = { op: 'heard', g, out: host.heard(g) };
    }
    op.now = now;
    const look = {
      on: host.on(),
      fair: host.fair(),
      left: host.fightLeft(),
      villainy: host.villainy(),
      hits: [...host.hits()],
      mine: host.mySkull(),
      skulls: PEERS.map((p) => host.skullOf(p)),
      foes: PEERS.map((p) => host.foeOf(p)),
      flagOf: PEERS.map((p) => host.flagOf(p)),
      names: PEERS.map((p) => host.nameOf(p)),
    };
    ops.push({ ...op, res: { out: op.out ?? null, said: [...said], flags: [...flags], look } });
  }
  add('flagRun', { level: level0, ops: ops.map(({ res, out, ...o }) => o) }, ops.map((o) => o.res));
}

// ── wildRemains: the room's remains on my side, over a fake pool and pack that log every call ─────────────────────
{
  const RECS = [
    { name: 'Dagger', templateIndex: 9999, weightInKg: 1.5 },
    { name: 'Arrow', templateIndex: 9999, weightInKg: 0.1, stack: true, stackCount: 20 },
    { name: 'Gold Pieces', group: 'Currency', templateIndex: 276, stackCount: 300 },
    { name: 'Gold Pieces', group: 'Currency', templateIndex: 276, stackCount: 0 },
    { name: 'Potion', templateIndex: 9999, weightInKg: 0.5, stack: true, stackCount: 3 },
    { name: 'Bad', bad: true },
    { name: 'Helm', templateIndex: 9999, weightInKg: 2, stackCount: 1 },
    null,
  ];
  const desc = (it) => ({ n: it?.name ?? null, c: it?.stackCount ?? null, g: it?.group ?? null });
  for (let run = 0; run < 6; run++) {
    let now = 5000,
      me = pick([null, 'k1']),
      sendOk = true,
      purse = 100;
    const me0 = me;
    const deny = new Set();
    const log = [];
    const pack = [];
    const mkPool = (name) => ({
      name,
      piles: [],
      seedPile(items, feet, icon, a, b, o) {
        const pile = { items: [...items], feet, icon, o, dead: false };
        this.piles.push(pile);
        log.push(['seed', name, items.map(desc), feet, icon, o]);
        return pile;
      },
      removePile(p) {
        const i = this.piles.indexOf(p);
        if (i >= 0) this.piles.splice(i, 1);
        log.push(['remove', name, i]);
      },
    });
    const pools = { A: mkPool('A'), B: mkPool('B') };
    let cur = null;
    const intoPack = (it) => {
      const m = it.stack ? pack.find((x) => x !== it && x.name === it.name && x.stack) : null;
      if (m) m.stackCount = (m.stackCount ?? 1) + (it.stackCount ?? 1);
      else pack.push(it);
    };
    const book = createWildRemains({
      send: (d, room) => {
        log.push(['send', structuredClone(d), room ?? null]);
        return sendOk;
      },
      pool: () => null,
      toScene: (p) => [p[0] + 10, p[1], p[2] - 5],
      mine: (rec) => rec.os === 'meAcct',
      pack: () => pack,
      mint: (list) => list.map((r) => (r && typeof r === 'object' && !r.bad ? { ...r } : null)),
      addItem: (list, item) => {
        log.push(['add', desc(item)]);
        intoPack(item);
      },
      stacksWith: (a, b) => a.name === b.name && !!a.stack,
      unequip: (it) => log.push(['unequip', desc(it)]),
      unpurse: (n) => {
        const t = Math.min(n, purse);
        purse -= t;
        log.push(['unpurse', n, t]);
        return t;
      },
      canTake: (rec) => !deny.has(rec.r),
      say: (l) => log.push(['say', l]),
      now: () => now,
      nameOf: (it) => it.name ?? 'it',
      me: () => me,
      collect: (cr, at) => log.push(['collect', cr, at.r, at.i, structuredClone(at.rec ?? null)]),
    });
    const RIDS = ['r1', 'r2', 'r3'];
    const ROOMS = ['world:1,1', 'world:1,2'];
    const ops = [];
    for (let k = 0; k < 120; k++) {
      log.length = 0;
      const x = R();
      let op;
      if (x < 0.05) op = { op: 'time', v: pick([0, 100, 5000, 60_000, 700_000]) }, (now += op.v);
      else if (x < 0.08) op = { op: 'sendOk', v: (sendOk = R() < 0.7) };
      else if (x < 0.1) op = { op: 'me', v: (me = pick([null, 'k1', 'k2'])) };
      else if (x < 0.12) {
        const r = pick(RIDS);
        if (deny.has(r)) deny.delete(r);
        else deny.add(r);
        op = { op: 'deny', r };
      } else if (x < 0.17) {
        op = { op: 'rooms', v: R() < 0.1 ? [] : Array.from({ length: int(1, 2) }, () => pick([...ROOMS, null])) };
        book.setRooms(op.v);
      } else if (x < 0.2) {
        op = { op: 'pool', v: pick(['A', 'B', null]) };
        cur = op.v && pools[op.v];
        book.setPool(cur);
      } else if (x < 0.42) {
        const n = int(0, 5);
        const w = {
          k: 'ri', r: pick(RIDS), p: [int(0, 9), 1.5, int(0, 9)], nm: pick(['Ann', '', 'Bo']), os: pick([null, 'meAcct', 'x']),
          oid: pick([null, 'p1']), ttl: pick([600_000, 1000, 120_000]), off: pick([0, 0, 2, 16, 94]),
          items: Array.from({ length: n }, () => structuredClone(pick(RECS))), end: pick([0, 1]),
          ...(R() < 0.5 ? { wk: pick(['k1', 'k2', '']), wi: pick([0, 1, 2, -1, 1.5]) } : {}),
        };
        op = { op: 'word', w, from: R() < 0.5 ? undefined : pick([...ROOMS, null]) };
        if (op.from === undefined) book.onWord(w);
        else book.onWord(w, op.from);
      } else if (x < 0.62) {
        const kind = pick(['rm', 'rm', 'gone', 'got', 'no', 'cr', 'cr']);
        const w = { k: kind, r: pick(RIDS), i: pick([0, 1, 2, 3, -1]) };
        if (kind === 'rm') w.n = pick([1, 5, 20, 300]);
        if (kind === 'got') w.it = structuredClone(pick(RECS));
        if (kind === 'cr') w.cr = pick(['g1.a.b', 'g1.c.d']);
        op = { op: 'word', w, from: R() < 0.7 ? undefined : pick(ROOMS) };
        if (op.from === undefined) book.onWord(w);
        else book.onWord(w, op.from);
      } else if (x < 0.82) {
        const piles = cur?.piles ?? [];
        const pi = piles.length ? int(0, piles.length - 1) : -1;
        const pile = piles[pi];
        const j = pile && pile.items.length ? int(0, pile.items.length - 1) : -1;
        const it = pile?.items[j];
        const kind = pick(['all', 'part', 'kill']);
        op = { op: 'win', kind, pi, j, k: 0 };
        if (!it) op.kind = 'none';
        else if (kind === 'kill') pile.dead = true;
        else if (kind === 'part' && (it.stackCount ?? 1) > 1) {
          op.k = int(1, (it.stackCount ?? 1) - 1);
          it.stackCount -= op.k;
          intoPack({ ...it, stackCount: op.k });
        } else {
          op.kind = 'all';
          pile.items.splice(j, 1);
          if (it.group === 'Currency') purse += it.stackCount ?? 1;
          else intoPack(it);
        }
      } else if (x < 0.98) op = { op: 'tick' }, book.tick();
      else op = { op: 'clear' }, book.clear();
      const look = {
        pack: pack.map(desc),
        purse,
        piles: Object.values(pools).map((p) =>
          p.piles.map((pl) => ({ items: pl.items.map(desc), feet: pl.feet, label: pl.label ?? null, wild: pl.wild ?? null, dead: pl.dead })),
        ),
        list: book.list(),
        has: [...RIDS, 'r4'].map((r) => book.has(r)),
        hasMine: book.hasMine(),
        kg: claimedCarryKg({ items: pack }),
      };
      ops.push({ op, res: structuredClone({ log, look }) });
    }
    add('remainsRun', { me0, ops: ops.map((o) => o.op) }, ops.map((o) => o.res));
  }
}

mkdirSync(out, { recursive: true });
writeFileSync(join(out, 'cases.json'), JSON.stringify(cases));
console.log(`arena-pvp: ${cases.length} cases`);
