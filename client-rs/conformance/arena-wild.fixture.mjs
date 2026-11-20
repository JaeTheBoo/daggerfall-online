// The wild zone's client rules as the JS answers them: the zone's mask and rings over synthetic shapes (in the Bay and
// past it), its halls and giants, the notice roll, the death record and its lines, the drop's answer applied, the safe
// streets and the ether's rings. crates/dfo-arena/tests/wild*.rs replays every case and must land on the same bits.
// Every non-integer number (and -0, NaN, Infinity) is written as {"f": "<IEEE hex>"}.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

import * as Z from '../../src/systems/wild/wildZone.js';
import * as A from '../../src/systems/wild/wildAlert.js';
import * as D from '../../src/systems/wild/wildDeath.js';
import * as L from '../../src/systems/wild/wildDropLaw.js';
import * as H from '../../src/systems/wild/wildDungeons.js';
import * as G from '../../src/systems/wild/wildGiants.js';
import * as GR from '../../src/systems/wild/wildGrace.js';
import * as RJ from '../../src/systems/wild/wildRejoin.js';
import * as E from '../../src/systems/wild/zoneEdge.js';
import * as S from '../../src/systems/wild/zoneSafe.js';
import * as ET from '../../src/systems/wild/etherWild.js';
import * as SL from '../../src/systems/wild/wildStoreLock.js';
import * as IN from '../../src/systems/wild/wildInsureLaw.js';
import { veilhaven, islesNear } from '../../src/world/ethericSea.js';
import { locationWorldRect } from '../../src/world/streamingWorld.js';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'arena-wild');
mkdirSync(out, { recursive: true });

const buf = new DataView(new ArrayBuffer(8));
const hex = (x) => {
  buf.setFloat64(0, x);
  return buf.getUint32(0).toString(16).padStart(8, '0') + buf.getUint32(4).toString(16).padStart(8, '0');
};
/** A value as JSON: a number that is not a safe integer (or is -0) as its bits. */
function enc(v) {
  if (typeof v === 'number')
    return Number.isSafeInteger(v) && !Object.is(v, -0) ? v : { f: hex(v) };
  if (Array.isArray(v) || ArrayBuffer.isView(v)) return Array.from(v, enc);
  if (v && typeof v === 'object') {
    const o = {};
    for (const [k, x] of Object.entries(v)) if (x !== undefined && typeof x !== 'function') o[k] = enc(x);
    return o;
  }
  return v === undefined ? null : v;
}
const write = (name, v) => writeFileSync(join(out, `${name}.json`), JSON.stringify(enc(v)));
const clone = (v) => JSON.parse(JSON.stringify(v));

/** xorshift32, seeded: the cases' own draws, and Math.random's stand-in. */
function rng(seed) {
  let s = seed >>> 0 || 1;
  return () => {
    s ^= s << 13;
    s >>>= 0;
    s ^= s >>> 17;
    s ^= s << 5;
    s >>>= 0;
    return s / 4294967296;
  };
}

// ── shapes: a list of circles [cx, cy, r, +1|-1], the last one holding a pixel deciding it ───────────────────────────
const shapeIn = (circles) => (x, y) => {
  let v = false;
  for (const [cx, cy, r, sign] of circles) if ((x - cx) * (x - cx) + (y - cy) * (y - cy) <= r * r) v = sign > 0;
  return v;
};
/** A synthetic world pixel's freedom: a hash of the pixel (negative pixels too). */
const freeAt = (x, y) => ((Math.imul(x, 73856093) ^ Math.imul(y, 19349663)) >>> 0) % 5 !== 0;
const heightAt = (x, y) => ((Math.imul(x, 2654435761) ^ Math.imul(y, 40503)) >>> 0) % 1000;

const MASKS = [
  // the Bay's own pixels, cell 1, no exact law: a ring with an enclosed lake (filled) and a notch
  { name: 'bay1', width: 34, height: 28, ox: 300, oy: 200, cell: 1, exact: false,
    circles: [[317, 214, 12, 1], [317, 214, 4, -1], [329, 214, 3, -1]] },
  // past the Bay (east, north of row 0): cell 4, the exact pixel law
  { name: 'east4', width: 40, height: 36, ox: 1600, oy: -400, cell: 4, exact: true,
    circles: [[1680, -330, 60, 1], [1700, -320, 14, -1], [1640, -280, 30, 1], [1735, -360, 5, -1]] },
  // past the Bay (west, negative x), cell 4 by the middles alone
  { name: 'west4', width: 30, height: 30, ox: -800, oy: 700, cell: 4, exact: false,
    circles: [[-740, 760, 50, 1], [-740, 760, 9, -1]] },
  // cell 2, exact, a wide near band
  { name: 'two', width: 36, height: 30, ox: 2000, oy: 3000, cell: 2, exact: true, nearPx: 9,
    circles: [[2036, 3030, 25, 1], [2050, 3020, 6, -1], [2010, 3040, 4, 1]] },
  // cell 8: past PIXEL_CELL_MAX, so no exact bits even with the law
  { name: 'eight', width: 16, height: 14, ox: 4096, oy: -2048, cell: 8, exact: true,
    circles: [[4160, -1990, 40, 1]] },
  // no zone at all
  { name: 'none', width: 10, height: 10, ox: 0, oy: 0, cell: 4, exact: true, circles: [[-500, -500, 3, 1]] },
  // a big one for the halls and giants: cell 4, past the Bay
  { name: 'big', width: 70, height: 64, ox: 5200, oy: 1000, cell: 4, exact: true,
    circles: [[5340, 1128, 125, 1], [5300, 1100, 12, -1], [5420, 1180, 20, -1]] },
];

function makeMask(m) {
  const pin = shapeIn(m.circles);
  const mid = Math.floor(m.cell / 2);
  const opts = { width: m.width, height: m.height, ox: m.ox, oy: m.oy, cell: m.cell,
    inZone: (cx, cy) => pin(m.ox + cx * m.cell + mid, m.oy + cy * m.cell + mid) };
  if (m.exact) opts.pixelIn = pin;
  if (m.nearPx !== undefined) opts.nearPx = m.nearPx;
  return Z.buildWildMask(opts);
}

function pointsOf(m, r) {
  const pts = [];
  const x0 = m.ox - 10, y0 = m.oy - 10, x1 = m.ox + m.width * m.cell + 10, y1 = m.oy + m.height * m.cell + 10;
  const step = Math.max(1, Math.floor((x1 - x0) / 23));
  for (let y = y0; y <= y1; y += step) for (let x = x0; x <= x1; x += step) pts.push([x, y]);
  for (let k = 0; k < 120; k++) pts.push([x0 + r() * (x1 - x0), y0 + r() * (y1 - y0)]);
  pts.push([NaN, m.oy], [m.ox, NaN], [Infinity, 0], [-Infinity, m.oy + 1], [m.ox - 0.5, m.oy - 0.5]);
  return pts;
}

{
  const r = rng(7);
  const cases = [];
  for (const m of MASKS) {
    const mask = makeMask(m);
    const pts = pointsOf(m, r);
    const c = {
      spec: m,
      mask: {
        inside: Array.from(mask.inside).join(''),
        near: Array.from(mask.near).join(''),
        depth: Array.from(mask.depth),
        maxDepth: mask.maxDepth,
        box: mask.box,
        bits: mask.bits ? Array.from(mask.bits) : null,
      },
      worldBox: Z.maskWorldBox(mask),
      points: pts,
      ringAt: pts.map(([x, y]) => Z.wildRingAt(x, y, mask)),
      inside: pts.map(([x, y]) => Z.wildInside(mask, x, y)),
      near: pts.map(([x, y]) => Z.wildNear(mask, x, y)),
      edge: Z.wildEdgeChains(mask),
      rings: [1, 2, 3, 4].map((k) => Z.wildRingChains(mask, k)),
      anchors: Z.wildRingAnchors(mask),
      depthRings: [0, 1, 2, 3, 7, 100, 65000, -1].map((d) => Z.ringOfDepth(mask, d)),
      journeys: [],
    };
    for (let k = 0; k < 40; k++) {
      const a = pts[Math.floor(r() * pts.length)], b = pts[Math.floor(r() * pts.length)];
      const now = Math.floor(r() * 4e6);
      const lastAt = [null, now - 30_000, now - 700_000, NaN, now][k % 5];
      const gold = [0, 2500, 9999, 20000, NaN][Math.floor(r() * 5)];
      const args = { from: { x: a[0], y: a[1] }, to: { x: b[0], y: b[1] }, now, lastAt, gold };
      c.journeys.push({ args, out: Z.wildJourney({ ...args, mask }) });
    }
    // two inside points, so the fees and the waits are reached
    const ins = pts.filter(([x, y]) => Z.wildInside(mask, x, y));
    for (let k = 0; k + 1 < ins.length && k < 24; k += 2) {
      const args = { from: { x: ins[k][0], y: ins[k][1] }, to: { x: ins[k + 1][0], y: ins[k + 1][1] }, now: 1e6,
        lastAt: [null, 1e6 - 61_000, 1e6 - 600_000][k % 3], gold: [0, 5000, 15000, 1e9][(k / 2) % 4] };
      c.journeys.push({ args, out: Z.wildJourney({ ...args, mask }) });
    }
    if (m.name === 'big' || m.name === 'east4') {
      c.halls = [];
      for (const day of [0, 1, 2, 19, 365]) for (const poolMax of [240, 12])
        c.halls.push({ day, poolMax, out: H.wildHallPicks(mask, freeAt, day, { poolMax }) });
      c.borderDist = Array.from(H.wildRingBorderDistance(mask));
      c.giants = [];
      for (const [k, now] of [0, 1, 1_234_567, 3_600_000 * 23.9, 86_400_000 * 3 + 777, 9e11, 1.7e12].entries()) {
        const dead = (g) => (g + k) % 5 === 0;
        c.giants.push({ now, withHeight: false, out: G.wildGiantsAt(mask, freeAt, now, dead) });
        c.giants.push({ now, withHeight: true, out: G.wildGiantsAt(mask, freeAt, now, dead, heightAt) });
      }
    }
    cases.push(c);
  }
  const ring = [-1, 0, 1, 2, 3, 4, 5, 2.7, NaN].map((k) => ({
    ring: k, loot: Z.wildRingLoot(k), name: Z.wildRingName(k), bonus: Z.wildRingBonus(k), fee: Z.wildTravelFee(k),
    text: Z.WILD_TEXT.ring(k), cross: [Z.WILD_TEXT.ringCross(k, true), Z.WILD_TEXT.ringCross(k, false)],
    lootOpts: [Z.wildLootOpts({}, k), Z.wildLootOpts({ lootDropMult: 3, lootQualityMult: 0.5 }, k)],
    ether: { name: ET.etherRingName(k), bonus: ET.etherRingBonus(k), ring: ET.ETHER_WILD_TEXT.ring(k),
      cross: [ET.ETHER_WILD_TEXT.ringCross(k, true), ET.ETHER_WILD_TEXT.ringCross(k, false)] },
  }));
  write('zone', { cases, ring });
}

// ── foes, piles ──────────────────────────────────────────────────────────────────────────────────────────────────────
{
  const foes = [];
  const ents = [
    {}, { maxHealth: 0 }, { maxHealth: 37, health: 5 }, { maxHealth: 120, healthMult: 1.5, damageScale: 2 },
    { maxHealth: 9.4, damageScale: -1 }, { maxHealth: 50, damageScale: NaN }, { wildFoe: true, maxHealth: 3 },
  ];
  for (const e of ents)
    for (const opts of [undefined, { own: false }, { ring: 1 }, { ring: 3, own: true }, { ring: 0 }, { ring: 9 }]) {
      const ent = { ...e };
      const ok = Z.applyWildFoe(ent, opts);
      foes.push({ e, opts: opts ?? null, ok, after: ent, loot: Z.wildFoeLoot(ent) });
    }
  const piles = [];
  const r = rng(99);
  for (const ring of [1, 2, 3, 4, 0]) for (let k = 0; k < 6; k++) {
    const seq = Array.from({ length: 3 }, () => r());
    let i = 0;
    const items = [{ a: 1 }];
    Z.wildPileMore(items, () => [{ b: k }, { c: ring }], ring, () => seq[i++]);
    piles.push({ ring, seq, used: i, n: items.length });
  }
  write('foes', { foes, piles });
}

// ── the party's truce ────────────────────────────────────────────────────────────────────────────────────────────────
{
  const tr = Z.createPartyTruce(1000);
  const steps = [];
  const frames = [[['a', 'b', 'c'], 0], [['a', 'c'], 10], [['c'], 500], [['c', 'b'], 600], [[], 900], [[], 1010],
    [['d'], 1500], [[], 1600], [[], 2599], [[], 2600], [['a'], 2700]];
  for (const [peers, now] of frames) {
    const gone = tr.frame(new Set(peers), now);
    steps.push({ peers, now, gone, holds: ['a', 'b', 'c', 'd', 'e'].map((id) => tr.holds(id, now + 1)) });
  }
  write('truce', { ms: 1000, steps });
}

// ── the death record and its lines ───────────────────────────────────────────────────────────────────────────────────
{
  const L1 = 275; // Letter_of_credit
  const seq = [
    { op: 'death', d: { killer: 'Vex', dropped: 3, served: 4 } },
    { op: 'death', d: { dropped: 1, served: 99 } },
    { op: 'hand', fell: { at: 1 }, name: 'Rook', now: 1000 },
    { op: 'death', d: { kill: true, claimed: 'Ebony Sword', held: true, insured: 2, letters: [{ templateIndex: L1, value: 1200 }, { templateIndex: L1, value: 3.5 }, { templateIndex: 9, value: 9 }] } },
    { op: 'death', d: { killer: '', claimed: 'Ring', insured: 1.9, burnt: 2, last: 1234.9 } },
    { op: 'death', d: { killer: 'Mo', shield: true, away: true } },
    { op: 'death', d: { dropped: -4 } },
    { op: 'death', d: null },
    { op: 'here', on: true, ring: 2, kind: 'ether' },
    { op: 'death', d: { letters: Object.assign([{ templateIndex: L1, value: 5000 }], { letters: { gold: 777.7 } }) } },
    { op: 'death', d: { kind: 'cyrodiil', dropped: 'x', burnt: 1, served: -3 } },
    { op: 'here', on: false },
    { op: 'death', d: null },
    { op: 'death', d: { away: true } },
    { op: 'death', d: { killer: 'Ann', claimed: 'Helm', last: 25000, letters: Object.assign([], { letters: { gold: 50 } }) } },
    { op: 'hand', fell: null, name: '', now: 5 },
    { op: 'death', d: { away: false, killer: 'Zed', dropped: 1 } },
  ];
  const now0 = Date.now;
  const steps = [];
  for (const s of seq) {
    if (s.op === 'death') Z.setWildDeath(s.d);
    else if (s.op === 'here') Z.setWildHere(s.on, s.ring, s.kind);
    else {
      Date.now = () => s.now;
      Z.wildDeathAtHand(s.fell, s.name);
      Date.now = now0;
    }
    const d = Z.wildDeath();
    steps.push({ step: clone(s.d === undefined ? s : { ...s, d: s.d, lettersGold: s.d?.letters?.letters?.gold }),
      death: d, killed: Z.wildDeathKill(), fell: Z.wildFallHeard() ?? null,
      slain: Z.wildDeathSlain(), lines: Z.wildDeathLines(), here: Z.wildHere(), ring: Z.wildRing(), kind: Z.wildZoneKind() });
  }
  Z.setWildDeath(null);
  Z.setWildHere(false);
  const texts = {};
  const T = Z.WILD_TEXT;
  for (const k of ['enter', 'leave', 'chip', 'chipTip', 'mapKey', 'deathHold', 'mine', 'taken', 'gone', 'dropLate', 'noFight',
    'truce', 'walkInto', 'unstuckOut', 'revenantOne', 'stranger', 'travelIn', 'travelOut']) texts[k] = T[k];
  const fns = {};
  for (const n of [0, 1, 2, 60, 1234, 1234567]) {
    fns[n] = {
      strangerNear: T.strangerNear(n), travelWait: T.travelWait(n), travelPoor: T.travelPoor(n), travelPaid: T.travelPaid(n),
      deathDrop: T.deathDrop(n), deathBurnt: T.deathBurnt(n), deathInsured: T.deathInsured(n), insuredSoon: T.insuredSoon(n),
      insureAct: T.insureAct(n), insureDone: T.insureDone(n), graceOn: T.graceOn(n), graceKept: T.graceKept(n),
      storeLocked: T.storeLocked(n), policyGold: T.policyGold(n), policyLetter: T.policyLetter(n), lastGold: T.lastGold(n),
      lastLetter: T.lastLetter(n), deathLettersTenth: T.deathLettersTenth(n), deathLetters: T.deathLetters(n, n * 3),
      deathLast: [T.deathLast('Ann', n), T.deathLast(null, n)],
      heldNote: [T.heldNote('Ann', 'Helm', n), T.heldNote(null, null, n)],
    };
  }
  const named = {};
  for (const nm of ['Ann', null, '']) {
    named[String(nm)] = {
      deathAway: T.deathAway(nm), deathSlain: T.deathSlain(nm), deathPvp: T.deathPvp(nm), deathClaim: T.deathClaim(nm, 'Helm'),
      deathClaim0: T.deathClaim(nm, null), deathHeld: T.deathHeld(nm, 'Helm'), deathHeld0: T.deathHeld(nm, ''),
      heldBack: T.heldBack(nm), heldTaken: T.heldTaken(nm, 'Helm'), heldTaken0: T.heldTaken(nm, null),
      remainsName: T.remainsName(nm), picked: T.picked(nm, 'Helm'), chosen: T.chosen(nm, 'Helm'), lostPiece: T.lostPiece(nm, 'Helm'),
      collected: T.collected(nm ?? 'Helm'),
    };
  }
  const misc = { deathKept: T.deathKept(), collectLate: T.collectLate(), burntLate: T.burntLate(), insuredLine: T.insuredLine(),
    insureInZone: T.insureInZone(), insureOffline: T.insureOffline(), deathShield: T.deathShield(), graceOff: T.graceOff() };
  const ether = {};
  for (const k of ['enter', 'leave', 'chipTip', 'deathHold', 'teleport', 'walkInto', 'quiet', 'truce', 'dropLate', 'burntLate',
    'unstuckOut', 'revenantOne']) ether[k] = ET.ETHER_WILD_TEXT[k]();
  const words = {};
  for (const kind of ['cyrodiil', 'ether', null, 'nope'])
    words[String(kind)] = {
      name: Z.zoneName(kind), rings: [1, 2, 3, 4, 7].map((r) => Z.zoneRingName(r, kind)),
      ...Object.fromEntries(['enter', 'leave', 'chipTip', 'deathHold', 'walkInto', 'quiet', 'truce', 'dropLate',
        'unstuckOut', 'revenantOne'].map((k) => [k, Z.zoneWord(k, kind) ?? null])),
    };
  const ways = ['north', 'north-north-east', 'south-west', 'west-north-west', 'up', '', null].map((p) => [p, ET.etherWayWord(p)]);
  const safe = { chip: S.ZONE_SAFE_TEXT.chip, enter: S.ZONE_SAFE_TEXT.enter, leave: S.ZONE_SAFE_TEXT.leave,
    bank: S.ZONE_SAFE_TEXT.bank, rule: S.ZONE_SAFE_TEXT.rule };
  write('death', { steps, texts, fns, named, misc, ether, words, ways, safe });
}

// ── the notice roll ──────────────────────────────────────────────────────────────────────────────────────────────────
{
  const chances = [];
  const r = rng(3);
  const dists = [0, -5, 1, 10, 24.9, 25.6, 100, 600, 1e9, NaN, Infinity];
  const reaches = [0, -1, 25.6, 600, 1500, NaN, 1e-9];
  const stealths = [0, 1, 50, 100, 255, -7, 3.9, 1e12];
  for (const d of dists) for (const re of reaches) for (const s of stealths) chances.push([d, re, s, A.noticeChance(d, re, s)]);
  for (let k = 0; k < 300; k++) {
    const d = r() * 800, re = r() * 1000, s = Math.floor(r() * 120);
    chances.push([d, re, s, A.noticeChance(d, re, s)]);
  }
  const rolls = [];
  const concs = [null, {}, { invisible: true }, { blending: true }, { shade: true }, { blending: true, shade: true }];
  for (let k = 0; k < 240; k++) {
    const seq = [r(), r()];
    let i = 0;
    const conc = concs[k % concs.length], sees = k % 7 === 0;
    const args = [r() * 700, 600, Math.floor(r() * 100)];
    const got = A.noticeRoll(...args, { seesThrough: sees, concealment: conc, rng: () => seq[i++] });
    rolls.push({ args, sees, conc, seq, used: i, got });
  }
  // the alert's clock over a run of frames
  const seq = Array.from({ length: 400 }, () => r());
  let i = 0;
  const al = A.createWildAlert({ rng: () => seq[i++] });
  const steps = [];
  for (let k = 0; k < 160; k++) {
    const key = ['a', 'b', 'c'][k % 3];
    const op = k % 23 === 5 ? 'alert' : k % 29 === 7 ? 'forget' : k % 31 === 3 ? 'checked' : k % 37 === 11 ? 'prune' : 'step';
    let res = null;
    const args = { distM: [100, 700, 300, 10, NaN][k % 5], reachM: 600, stealth: (k * 7) % 90, scaledDt: [1.5, 2, -1, 4][k % 4],
      now: k * 100, seesThrough: k % 11 === 0, concealment: k % 13 === 0 ? { blending: true } : null };
    if (op === 'step') res = al.step(key, args);
    else if (op === 'alert') al.alert(key, k);
    else if (op === 'forget') al.forget(key);
    else if (op === 'checked') al.checked(key);
    else al.prune((x) => x !== 'b');
    steps.push({ key, op, args, res, used: i,
      view: ['a', 'b', 'c'].map((x) => [al.alerted(x), al.alertedAt(x), al.unaware(x)]) });
  }
  write('alert', { chances, rolls, seq, steps });
}

// ── grace, rejoin, the zone's edge, the store lock, safe streets ─────────────────────────────────────────────────────
{
  let now = 0;
  const said = [];
  let me = 'me';
  const gr = GR.createWildGrace({ me: () => me, say: (s) => said.push(s), now: () => now });
  const grace = [];
  const ops = [
    ['heard', 100, { id: 'me', ms: 30_000 }], ['frame', 200, true], ['heard', 300, { id: 'x', ms: 5_000, n: 1 }],
    ['heard', 1000, { id: 'x', ms: 4_000, n: 1 }], ['heard', 3400, { id: 'x', ms: 2_500, n: 1 }], ['heard', 4000, { id: 'me', ms: 10_000 }],
    ['frame', 6000, true], ['heard', 7000, { id: 'y', ms: 1 }], ['frame', 7002, true], ['heard', 8000, { id: 'me', ms: 0 }],
    ['heard', 9000, { id: 'me', ms: 0 }], ['heard', 9100, { id: 'me', ms: 2_000 }], ['frame', 11_100, true],
    ['heard', 12_000, { id: 'z', ms: 9_000 }], ['frame', 12_500, false], ['heard', 13_000, { id: 'me', ms: 1500 }],
    ['frame', 13_100, false], ['heard', 20_000, { id: 'q', ms: -5 }], ['clear', 21_000], ['heard', 22_000, { id: 'me', ms: 999 }],
  ];
  for (const [op, at, arg] of ops) {
    now = at;
    said.length = 0;
    if (op === 'heard') gr.heard(arg);
    else if (op === 'frame') gr.frame(arg);
    else gr.clear();
    grace.push({ op, at, arg: arg ?? null, said: [...said], mine: gr.mine(), graced: ['me', 'x', 'y', 'z', 'q'].map((id) => gr.graced(id)) });
  }

  let t = 0;
  let presented = 0;
  const rj = RJ.createWildRejoin({ now: () => t, present: () => presented++, place: () => ({ dungeon: t > 5000 ? 'D1' : null, px: { x: 3, y: 4 } }) });
  const rejoin = [];
  const rops = [
    ['heard', 0, { ms: 5000, p: [1, 2, 3] }, true], ['heard', 1000, { ms: 5000 }, true], ['begin', 2000],
    ['heard', 60_000, { ms: 0 }, true], ['heard', 60_000, { ms: 12_345, aw: 1, n: 'Kil' }, false],
    ['heard', 60_000, { ms: 3_001, aw: 1, n: 'Kil', p: 'bad' }, true], ['begin', 70_000], ['heard', 200_000, { ms: 9000, aw: 1, n: '' }, true],
    ['begin', 260_000], ['body', 300_000], ['heard', 400_000, { ms: NaN }, true], ['heard', 400_000, null, true],
  ];
  Z.setWildDeath(null);
  for (const [op, at, word, alive] of rops) {
    t = at;
    let res = null;
    if (op === 'heard') res = rj.heard(word, { alive });
    else if (op === 'begin') res = rj.begin();
    else res = rj.bodyAt([1, 2, 3], 'room9');
    rejoin.push({ op, at, word: word ?? null, alive: alive ?? null, res, presented, death: Z.wildDeath() });
  }
  Z.setWildDeath(null);

  E.resetZoneEdge();
  const edge = [];
  const eops = [[false, [0, 0, 0], 0], [true, [10, 0, 10], 1000], [true, [11, 0, 10], 9000], [true, [11, 0, 10], 16_001],
    [false, [500, 0, 500], 17_000], [true, [600, 0, 600], 18_000], [false, [0, 0, 0], 19_000], [true, [0, 0, 0], 25_000],
    [false, ['x', 0, null], 30_000], [true, [30, 9, 50], 34_000], [true, [30, 9, 50], 49_000], [true, [30, 9, 50], 49_001]];
  for (const [h, p, at] of eops) edge.push({ here: h, pos: p, now: at, see: E.zoneEdgeSee(h, p, at) });

  const store = [];
  for (const [op, at] of [['ask', 0], ['blow', 1000], ['ask', 1000], ['ask', 30_500], ['ask', 60_999], ['ask', 61_000],
    ['blow', 50_000], ['ask', 61_000], ['blow', 10], ['ask', 109_999]]) {
    if (op === 'blow') SL.noteWildBlow(at);
    store.push({ op, at, out: op === 'ask' ? SL.wildStoreRefusal(at) : null });
  }

  const safeSaid = [];
  const safe = [];
  for (const [h, s, keep] of [[true, false], [true, true], [true, true], [false, true], [true, true, true], [true, false, true],
    [true, true], [false, false], [true, false]]) {
    safeSaid.length = 0;
    const got = S.zoneSafeFrame(h, s, (x) => safeSaid.push(x), keep);
    safe.push({ here: h, settled: s, keep: !!keep, got, said: [...safeSaid], safe: S.zoneSafe() });
  }
  write('frames', { grace, rejoin, edge, store, safe, rejoinKnownMs: RJ.WILD_REJOIN_KNOWN_MS });
}

// ── zone ports, landings, banks ──────────────────────────────────────────────────────────────────────────────────────
{
  const m = MASKS[1];
  const mask = makeMask(m);
  const mkLoc = (type, w, h, cust = false, ext = true) => ({
    mapTableData: { locationType: type },
    ...(ext ? { exterior: { exteriorData: { width: w, height: h, blockNames: [cust ? 'CUSTA.RMB' : 'TVRNAS00.RMB'] } } } : {}),
  });
  const kinds = [mkLoc(0, 4, 3), mkLoc(1, 1, 1, true), mkLoc(2, 2, 2), mkLoc(3, 2, 2), mkLoc(0, 1, 1, false, false), mkLoc(5, 1, 1)];
  const locs = new Map();
  const r = rng(11);
  const pts = pointsOf(m, r).filter(([x, y]) => Number.isFinite(x) && Number.isFinite(y)).map(([x, y]) => [Math.floor(x), Math.floor(y)]);
  for (const [k, [x, y]] of pts.entries()) if (k % 3 !== 0) locs.set(`${x},${y}`, kinds[k % kinds.length]);
  const locAt = (x, y) => locs.get(`${x},${y}`) ?? null;
  const locList = [...locs].map(([key, loc]) => {
    const [x, y] = key.split(',').map(Number);
    return { x, y, type: loc.mapTableData.locationType, ext: !!loc.exterior?.exteriorData,
      rect: loc.exterior?.exteriorData ? locationWorldRect(loc, x, y) : null };
  });
  const NP = 32768;
  const rectAt = (x, y) => locList.find((l) => l.x === x && l.y === y)?.rect ?? null;
  // a foot in the pixel: at its corner plus (dx, dz), or (odd draws) in the streets of its place, when it has one
  const feetAt = ([x, y], dx, dz) => {
    const rc = rectAt(x, y);
    if (rc && Math.floor(dx) % 2 === 1) return [(rc.minX + rc.maxX) / 2 + (dz % 9000) - 4500, 0, (rc.minZ + rc.maxZ) / 2 + (dx % 9000) - 4500];
    return [x * NP + dx, 0, (499 - y) * NP + dz];
  };
  const ports = [];
  for (let k = 0; k < 160; k++) {
    const a = pts[Math.floor(r() * pts.length)], b = pts[Math.floor(r() * pts.length)];
    const from = { x: a[0], y: a[1] }, to = { x: b[0], y: b[1] };
    const feet = k % 4 === 0 ? null : feetAt(a, r() * NP, r() * NP * (k % 5 === 0 ? 40 : 1));
    const mode = ['interior', 'exterior'][k % 2];
    const landing = k % 3 === 0 ? undefined : k % 7 === 0 ? null : feetAt(b, r() * NP * 2 - NP / 2, r() * NP);
    ports.push({ from, to, feet, mode, landing: landing === undefined ? 'none' : landing,
      out: S.zonePortFree(mask, from, to, feet, mode, locs, locAt, landing) });
  }
  const banks = pts.slice(0, 60).map(([x, y], k) => [k % 2 === 0, x, y, S.zoneBankOpen(k % 2 === 0, { x, y }, locAt)]);
  const landings = [null, {}, { nativeX: 5, nativeZ: 7 }, { nativeX: NaN, x: 1, z: 2 }, { x: 3, y: 4, z: 5 }, { x: 'a' }, { x: 1 }]
    .map((a) => [a, S.teleportLanding(a) ?? 'none']);
  const lands = [[NaN, 0, 0], [0, 0, NaN], ...pts.slice(0, 50).map((p, k) => feetAt(p, 101 + k * 1000, 100 + k * 377))].map((p) => [p, S.landsSettled(p, locAt)]);
  write('safe', { spec: m, locs: locList, ports, banks, landings, lands });
}

// ── the ether ────────────────────────────────────────────────────────────────────────────────────────────────────────
{
  const h = veilhaven();
  const r = rng(5);
  const pts = [];
  for (let k = 0; k < 220; k++) pts.push([64 + r() * 8100, -7700 + r() * 5100]);
  pts.push([h.px, h.py], [h.px + 12, h.py], [h.px - 12, h.py + 0.0001], [8127.5, h.py + 12], [8127.5, h.py + 13], [h.px - 5, -2689],
    [NaN, -3000], [100, Infinity], [8111.9, -5000], [8112, -5000], [64, -7680], [63.999, -7680], [5000, -2688]);
  const rings = pts.map(([x, y]) => [x, y, ET.etherInPeace(x, y), ET.etherWildRingAt(x, y)]);
  const ports = [];
  for (let k = 0; k < 40; k++) {
    const x = k < 2 ? h.px : 64 + r() * 8000, y = k < 2 ? h.py : -7600 + r() * 4800;
    const calls = [];
    const port = ET.etherRisePort.call(null, x, y);
    // the reaches it asks, replayed through the real sea for the Rust side
    const far = Math.hypot(h.px - x, h.py - y);
    for (let rr = ET.ETHER_RISE_PX; ; rr *= 2) {
      const reach = Math.min(rr, far + 1);
      calls.push({ reach, isles: islesNear(x, y, reach).map((i) => ({ px: i.px, py: i.py, kind: i.kind })) });
      if (calls.at(-1).isles.some((i) => i.kind === 'port' && Math.hypot(i.px - x, i.py - y) <= rr) || rr > far) break;
    }
    ports.push({ x, y, calls, port: { px: port.px, py: port.py }, site: ET.etherRiseSite(x, y) });
  }
  const mask = makeMask(MASKS[1]);
  const places = [];
  for (let k = 0; k < 80; k++) {
    const lon = Math.floor(r() * 300000) - 50000, lat = Math.floor(r() * 300000) - 50000;
    const ether = k % 3 === 0;
    const loc = k % 17 === 0 ? { mapTableData: { longitude: NaN, latitude: 1 } } : { ether, mapTableData: { longitude: lon, latitude: lat } };
    places.push({ loc, ring: ET.wildRingAtPlace(loc, mask) });
  }
  // points that land in the mask
  for (const [x, y] of [[1680, -330], [1640, -280], [1700, -320], [1601, -399]]) {
    const loc = { mapTableData: { longitude: x * 128 + 5, latitude: (499 - y) * 128 + 7 } };
    places.push({ loc, ring: ET.wildRingAtPlace(loc, mask) });
  }
  write('ether', { haven: { px: h.px, py: h.py }, rings, ports, places, maskSpec: MASKS[1] });
}

// ── the halls' foes, templates ───────────────────────────────────────────────────────────────────────────────────────
{
  const enemies = [];
  for (let k = 0; k < 60; k++) enemies.push(k % 13 === 0 ? null : { mobileType: [0, 5, 9, 11, 41, 42, 130, 255, 256, 44, 31, 1, 2, 3][k % 14] + (k > 30 ? k : 0), gender: 'male', id: k });
  const foes = [];
  for (const ring of [0, 1, 2, 3, 4, 7, NaN]) for (const seed of [0, 12345, -7, 4294967295].slice(0, ring === 4 ? 4 : 2)) foes.push({ ring, seed, out: H.wildHallFoes(enemies, ring, seed) });
  const tpls = [{ name: 'Old Cemetery' }, { name: 'X', mapTableData: { locationType: 12 } }, { mapTableData: { dungeonType: 18 } },
    { name: 'The Graveyard of Kings' }, { name: 'Castle' }, null, { name: 7 }].map((l) => [l, H.wildHallTemplateOk(l)]);
  const keeps = [0, 9, 14, 41, 128, 129, 200, 255, 256, 384, 33, 34].map((t) => [t, H.wildHallKeeps(t)]);
  write('halls', { enemies, foes, tpls, keeps });
}

// ── the drop's answer, the packs, the chunks, the rise ───────────────────────────────────────────────────────────────
{
  const it = (o) => ({ group: 'Weapons', templateIndex: 113, material: 0, ...o });
  const mkEntity = () => ({
    goldPieces: 5000,
    items: [it({ uid: 'aaaaaaaaaaaaaaaa', equipSlot: 3 }), it({ provenance: 'bbbbbbbbbbbbbbbb' }), it({ templateIndex: 120, material: 2 }),
      it({ templateIndex: 120, material: 2, stackCount: 3 }), { group: 'MiscItems', templateIndex: 275, uid: 'cccccccccccccccc', value: 900 },
      { group: 'Currency', templateIndex: 0, stackCount: 40 }],
    wagonItems: [{ group: 'Currency', templateIndex: 0, stackCount: 300 }, it({ uid: 'dddddddddddddddd' })],
  });
  const mkParty = () => [{ boat: 1, name: 'Ash', items: [it({ uid: 'eeeeeeeeeeeeeeee' }), { group: 'Currency', stackCount: 99 }] }, { boat: 1, name: 'NoItems' }, null];
  const mkRevs = () => [
    { id: 'r1', sworn: true, companion: { items: [it({ provenance: 'ffffffffffffffff' })], gear: { head: it({ templateIndex: 107, uid: '1111111111111111' }), hand: null, n: 5, body: it({ templateIndex: 108 }) } } },
    { id: 'r2', sworn: true, companion: { items: [it({})] } },
    { id: 'r3', sworn: true, defeated: true, companion: { items: [] } },
  ];
  const tooks = [
    [{ f: 'bag', u: 'aaaaaaaaaaaaaaaa' }, { f: 'bag', p: 'bbbbbbbbbbbbbbbb' }, { f: 'bag', g: 'Weapons', t: 120, m: 2, n: 3 }],
    [{ f: 'cart', u: 'dddddddddddddddd' }, { f: 'crew:1:Ash', u: 'eeeeeeeeeeeeeeee' }, { f: 'sworn:r1', p: 'ffffffffffffffff' }, { f: 'kit:r1', u: '1111111111111111' }],
    [{ f: 'kit:r1', g: 'Weapons', t: 108, m: 0, n: 1 }, { f: 'bag', u: 'zzzz' }, { f: 'nowhere', u: 'aaaaaaaaaaaaaaaa' }, null, { f: 'bag', g: 'Weapons', t: 120, m: 2, n: 1 }],
    'notalist',
  ];
  const golds = [
    { purse: 400, cart: 50, letters: { cccccccccccccccc: 90, nope: 5 }, packs: { 'crew:1:Ash': 10, 'kit:r1': 3 } },
    { purse: 9999999, cart: 9999, letters: { cccccccccccccccc: 2000 } },
    null,
    { purse: -5, cart: 'x', letters: { cccccccccccccccc: 'abc' } },
  ];
  const takes = [];
  for (const [k, took] of tooks.entries()) for (const gold of golds) {
    const ent = mkEntity(), party = mkParty(), revs = mkRevs();
    const packs = L.wildPacks(party, revs);
    const before = [];
    const o = L.wildTakeTook(ent, took, gold, (x) => before.push(clone(x)), packs);
    takes.push({ k, took, gold, out: { items: clone([...o]), letters: o.letters ?? null }, before, ent, party, revs,
      packs: packs.map((p) => ({ f: p.f, items: p.items })) });
  }
  const packsOf = [L.wildPacks(mkParty(), mkRevs()), L.wildPacks(null, [{ id: 'a', sworn: true, companion: { state: 'away', items: [] } }, { id: 'b', sworn: true, companion: { state: 'with', items: [1] } }]),
    L.wildPacks([{ items: 'no' }], 'no')].map((ps) => ps.map((p) => ({ f: p.f, items: p.items })));
  const sworn = [null, [], [null, { sworn: true }, { sworn: true, id: 2 }], [{ sworn: true, gone: true }, { sworn: false }, { sworn: 1, companion: { state: 'with' } }]].map((l) => [l, D.wildSwornAtSide(l)]);
  const tookOf = [
    [[it({ uid: 'aaaaaaaaaaaaaaaa', stackCount: 2.7 }), { group: 'Currency', stackCount: 50 }, { templateIndex: 3, provenance: 'pp', uid: 9 }, {}], ['bag', 'gold', 'cart', 'kit:x']],
  ].map(([t, f]) => L.wildTookOf(t, f));
  const anys = [[[], null], [[1], null], [[], { purse: 1 }], [[], { cart: 0, packs: { a: 0, b: 2 } }], [[], { letters: { x: 0 } }], [[], { letters: { x: 3 } }], [[], {}]]
    .map(([o, g]) => [o, g, D.wildTookAny(o, g)]);
  const recs = [it({ equipSlot: 1, questItem: false, acquired: 5, wagonEntry: 1, horseBond: 'x', horseFed: 2, appearance: 'y', keep: [1, { a: 2 }] }), { a: undefined, b: null }]
    .map((x) => [x, L.wildRecord(x)]);
  const canLose = (x) => L.wildCanLose(x);
  const offerItems = [];
  for (let k = 0; k < 24; k++)
    offerItems.push(it({ templateIndex: 100 + k, ...(k % 2 === 0 ? { equipSlot: k } : {}), ...(k % 5 === 0 ? { questItem: true } : {}), ...(k % 7 === 0 ? { group: 'Currency' } : {}) }));
  const offer = { items: offerItems, lose: offerItems.map(canLose), out: L.wornOffer(offerItems) };
  const r = rng(21);
  const chunkList = Array.from({ length: 50 }, (_, k) => ({ k, s: 'x'.repeat(Math.floor(r() * 60)), n: [1, 2.5, -3, null, true, 'é'][k % 6] }));
  const chunks = [[16, Infinity], [3, Infinity], [100, 400], [5, 120], [1, 1], [16, 10]].map(([size, bytes]) => ({ size, bytes, out: D.wildChunks(chunkList, size, bytes).map((c) => c.map((x) => x.k)) }));
  chunks.push({ size: 'default', bytes: Infinity, out: D.wildChunks(chunkList).map((c) => c.map((x) => x.k)) });
  const spots = [];
  for (let k = 0; k < 40; k++) {
    const centre = [r() * 100 - 50, r() * 10, r() * 100 - 50];
    const bodies = Array.from({ length: k % 6 }, () => [centre[0] + r() * 8 - 4, 0, centre[2] + r() * 8 - 4]);
    if (k % 9 === 0) bodies.push(null);
    const opts = { bodies, clear: (p, face) => (Math.floor(p[0]) + Math.floor(p[2]) + Math.floor(face)) % 3 !== 0, yaw: r() * 6 - 3,
      ...(k % 4 === 0 ? { room: 4, step: 3, reach: 9 } : {}), ...(k % 10 === 1 ? { clear: () => false } : {}) };
    spots.push({ centre, bodies, yaw: opts.yaw, room: opts.room ?? null, step: opts.step ?? null, reach: opts.reach ?? null, never: k % 10 === 1,
      out: D.wildSpawnSpot(centre, opts) });
  }
  const mask = makeMask(MASKS[1]);
  const hits = [];
  const kinds = ['city', 'temple', 'dungeon', 'home'];
  for (let k = 0; k < 80; k++) hits.push({ kind: kinds[k % 4], mapPixel: { x: Math.floor(1590 + r() * 180), y: Math.floor(-410 + r() * 160) } });
  const rises = [];
  for (const [x, y] of [[1680, -330], [1641, -281], [1500, -500], [1700, -320], [1601, -399], [1690, -300]])
    for (const [inDungeon, kill] of [[false, true], [true, true], [false, false], [true, false]])
      for (const m of [mask, null]) {
        const picks = D.wildRisePicks(m, { x, y }, { inDungeon, kill });
        rises.push({ px: { x, y }, inDungeon, kill, mask: !!m, out: picks.map((p) => hits.map((h) => !!p(h))) });
      }
  const insure = { keys: ['0123456789abcdef', '0123456789ABCDEF', 'abc', 12, null, '0123456789abcdef0', 'ffffffffffffffff'].map((k) => [k, IN.wildPolicyKeyOk(k)]) };
  write('drop', { chunkList, takes, packsOf, sworn, tookOf, anys, recs, offer, chunks, spots, hits, rises, maskSpec: MASKS[1], insure, fallWords: D.wildFallWords() });
}
console.log('arena-wild fixtures written to', out);
