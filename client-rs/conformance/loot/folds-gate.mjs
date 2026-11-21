// The gate's link fold (src/net/gate/gateLink.js foldGate, createGateLink): word sequences from the relay's own brain
// (newFight, stepBrain, stateOf - each frame through validGateOut, as the session hands it on) and from a forger that
// writes every kind with odd fields, folded by the link; the state, the link's callbacks and flags after every word.
import { webcrypto } from 'node:crypto';
import {
  COURTS, ATTACKS, BRAIN_TICK_MS, newFight, joinFight, stepBrain, stateOf,
} from '../../../src/net/gate/gateBrain.js';
import { judgeGate } from '../../../src/net/bossRef.js';
import { validGateOut } from '../../../src/net/wire.js';
import { createGateLink, foldGate, GATE_STATE_EMPTY, bossAt } from '../../../src/net/gate/gateLink.js';
import { mintReceipt } from '../../../src/net/gate/gateReceipt.js';
import { lootCases } from './cases.mjs';

const c = lootCases();
const lcg = (s) => () => { s = (s * 1103515245 + 12345) % 2147483648; return s / 2147483648; };

/** Runs a word list through a fresh link; answers each step's record. */
function drive(words) {
  let t = 0;
  const says = [];
  const link = createGateLink({
    now: () => t,
    say: (x) => says.push(['say', x]),
    onFell: (d, f) => says.push(['fell', d, f]),
    onReceipt: (r) => says.push(['rcpt', r]),
    onRefused: (m) => says.push(['refused', m]),
    watches: () => watches,
  });
  let watches = true;
  const rec = [];
  for (const op of words) {
    t = op.now;
    watches = op.watches;
    says.length = 0;
    if (op.leave) link.leave();
    else if (op.seat) link.seatFor(op.seat);
    else link.word(op.g);
    rec.push({
      s: link.state(), says: says.map((x) => [...x]), w: link.watching(), sv: link.served(),
      ...(op.ask ? { fa: op.ask.map((d) => link.fellAt(d)), rc: op.ask.map((d) => link.receipt(d)), rm: op.ask.map((d) => link.room(d)), wc: op.ask.map((d) => link.withCourt({ day: d, x: 1 })) } : {}),
    });
  }
  return rec;
}

// ---- the relay's own brain ----------------------------------------------------------------------------------------
const T0 = 1_000_000;
function brainRun(seed, day, boss, md, pt, n, ticks) {
  const rng = lcg(seed);
  const f = newFight(day, T0, T0 + 3_600_000, boss, md, pt);
  const where = {};
  for (let i = 0; i < n; i++) {
    joinFight(f, `s${i}x`, `F${i}`, 5 + i * 7, T0, true);
    where[`s${i}x`] = [3 + i, 3];
  }
  const bodies = () => Object.entries(where).map(([sub, p]) => ({ sub, id: `peer-${sub}`, x: p[0], z: p[1], dead: false }));
  const ops = [];
  let t = T0;
  const push = (raw, at) => ops.push({ g: validGateOut(raw), now: at, watches: true });
  push({ ...stateOf(f), me: 1, ...(seed % 2 ? { bb: 1 } : {}) }, t);
  for (let k = 0; k < ticks; k++) {
    if (rng() < 0.35) f.hp = Math.max(1, f.hp - f.max * 0.012 * rng());
    // fighters wander through the courts so his bounds and his host follow them
    for (const s of Object.keys(where)) {
      const C = COURTS[Math.min(COURTS.length - 1, Math.floor((k / ticks) * 4 + rng() * 1.2))];
      where[s] = [C[0] + (rng() - 0.5) * 14, C[1] + (rng() - 0.5) * 14];
    }
    for (const o of stepBrain(f, t, bodies(), rng)) push(o, t + Math.floor(rng() * 40));
    judgeGate(f, bodies(), t);
    if (k % 25 === 7) push(stateOf(f), t);
    t += BRAIN_TICK_MS;
    if (f.fell) break;
  }
  push(stateOf(f), t);
  push({ k: 'fell', d: day, at: t + 5, top: ['F0'], n }, t + 10);
  return ops.filter((o) => o.g);
}
const runs = [
  [1, 7, 'ruhn', null, null, 3, 900],
  [2, 8, 'ruhn', ['legion'], null, 4, 900],
  [3, 9, 'ruhn', ['burning', 'soulhungry'], ['sunder'], 5, 1400],
  [4, 10, 'ruhn', null, ['vanguard'], 4, 1400],
  [5, 11, 'ruhn', ['legion'], ['captive'], 3, 1200],
  [6, 12, 'ruhn', ['storm', 'echoing'], ['sunder', 'vanguard'], 6, 1400],
];
for (const r of runs) {
  const ops = brainRun(...r);
  // the sequence in pieces of at most 300 words, each piece starting from the state the last ended in
  c.add('gate.brain', [ops.slice(0, 600)], drive(ops.slice(0, 600)));
}

// ---- the forger ---------------------------------------------------------------------------------------------------
const recNow = Math.floor(Date.now() / 1000);
const receipts = [];
for (const d of [7, 8, 9]) receipts.push(await mintReceipt({ d, b: 'ruhn', s: `acct${d}`, c: 12345 + d, x: 'dealt' }, null, { subtle: webcrypto.subtle, nowS: 1_800_000_000 }));
void recNow;

function forged(seed, len) {
  const R = lcg(seed);
  const pick = (a) => a[Math.floor(R() * a.length)];
  const int = (a, b) => a + Math.floor(R() * (b - a + 1));
  const xz = () => Math.round((R() - 0.5) * 300 * 100) / 100;
  const ms = () => 2_000_000 + int(0, 900_000);
  const days = [7, 8, 9];
  const mv = () => (R() < 0.3 ? null : { x: xz(), z: xz(), tx: xz(), tz: xz(), v: pick([0, 0.5, 3, 7]), at: ms() });
  const tg = () => Array.from({ length: int(0, 3) }, () => [xz(), xz()]);
  const atkObj = () => {
    const t = tg();
    return { i: int(1, 9), a: pick([0, 1, 2, ATTACKS.cross.id, ATTACKS.wrath.id, ATTACKS.cross.id, 17, 31]), at: ms(), x: xz(), z: xz(), yw: R() * 6 - 3, tg: t.length ? t : [[COURTS[int(0, 5)][0], COURTS[int(0, 5)][1]]], ...(R() < 0.3 ? { pk: ['peerAAAA'] } : {}) };
  };
  const hp = () => int(0, 5000);
  const hostT = () => [int(1, 12), int(0, 7), int(0, 50), 50, xz(), xz(), xz(), xz(), pick([0, 2, 5]), pick([0, ms()]), pick([0, ms()]), xz(), xz()];
  const kinds = {
    st: () => {
      const m = 5000;
      const sd = R() < 0.3 ? { two: int(0, 1), m: 900, h: [int(0, 900), int(0, 900)], kn: [pick([0, ms()]), pick([0, ms()])], lo: [int(0, 1), int(0, 1)], rj: pick([0, ms()]), fl: { x: xz(), z: xz(), yw: 1, mv: mv(), atk: R() < 0.5 ? atkObj() : null, sh: 0, ct: int(0, 5), su: pick([0, ms()]) } } : undefined;
      const cx = R() < 0.4 ? { i: int(1, 5), m: 300, c: Array.from({ length: int(1, 4) }, () => [xz(), xz(), int(0, 300)]) } : undefined;
      const lg = R() < 0.4 ? Array.from({ length: int(0, 4) }, hostT) : undefined;
      return {
        k: 'st', d: pick(days), b: 'ruhn', ph: int(1, 3), h: int(0, m), m, x: xz(), z: xz(), yw: R() * 6 - 3, mv: mv(), atk: R() < 0.4 ? atkObj() : null,
        sh: int(0, 3) * 1000, wr: ms(), n: int(0, 9), fell: R() < 0.1 ? { at: ms(), top: ['A', 'B'], n: 3 } : null, wrath: R() < 0.1 ? ms() : null,
        md: pick([null, ['legion'], ['burning', 'colossal']]), xa: pick([[], [ms()], [null, ms()], [ms(), ms(), ms()]]), su: pick([0, ms()]), rk: pick([0, ms()]),
        pt: pick([undefined, ['sunder'], ['vanguard'], ['captive']]), vg: pick([undefined, [0, 1], [1, 3]]), op: pick([0, ms()]),
        cp: pick([undefined, [ms(), 3, 0, 0, 0], [ms(), 2, ms(), 4, ms()]]),
        ...(cx ? { cx } : {}), ...(lg ? { lg } : {}), ...(sd ? { sd } : {}), ...(R() < 0.3 ? { me: 1 } : {}), ...(R() < 0.3 ? { bb: 1 } : {}),
      };
    },
    mv: () => ({ k: 'mv', ...(mv() ?? { x: 1, z: 1, tx: 1, tz: 1, v: 0, at: ms() }), ...(R() < 0.25 ? { b: 1 } : {}) }),
    atk: () => ({ k: 'atk', ...atkObj(), ...(R() < 0.25 ? { b: 1 } : {}) }),
    hp: () => ({ k: 'hp', h: 10, m: 20 }),
    ph: () => ({ k: 'ph', n: int(2, 3), until: ms(), ...(R() < 0.3 ? { b: 1 } : {}) }),
    wrath: () => ({ k: 'wrath', at: ms() }),
    fell: () => ({ k: 'fell', at: ms(), top: ['Ann', 'Bo'], n: int(0, 6), ...(R() < 0.6 ? { d: pick(days) } : {}), ...(R() < 0.3 ? { dm: [{ n: 'Ann', l: 5, d: 100, x: 10, h: 3, b: 40, f: 0 }] } : {}) }),
    rcpt: () => ({ k: 'rcpt', r: R() < 0.8 ? pick(receipts) : 'r1.e30.' }),
    no: () => ({ k: 'no', m: pick(['the gate is closed', 'the gate is sealed', 'the gate is closing', 'the court is full', 'the court is full']) }),
    fed: () => ({ k: 'fed', ns: ['Ann'], h: hp(), m: 6000, at: ms() }),
    cx: () => ({ k: 'cx', i: int(1, 5), m: 300, c: Array.from({ length: int(1, 4) }, () => [xz(), xz()]) }),
    cxh: () => ({ k: 'cxh', i: int(1, 5), h: Array.from({ length: int(1, 5) }, () => int(0, 300)) }),
    cxb: () => ({ k: 'cxb', i: int(1, 5), c: int(0, 5), n: 'Bo', at: ms() }),
    stun: () => { const at = ms(); return { k: 'stun', at, until: at + 5000 }; },
    ad: () => ({ k: 'ad', w: int(0, 7), m: int(1, 90), a: Array.from({ length: int(1, 4) }, () => [int(1, 12), xz(), xz()]), at: ms() }),
    amv: () => ({ k: 'amv', m: Array.from({ length: int(1, 4) }, () => [int(1, 12), xz(), xz(), xz(), xz(), pick([0, 3]), ms()]) }),
    aatk: () => ({ k: 'aatk', a: Array.from({ length: int(1, 3) }, () => [int(1, 12), ms(), xz(), xz()]) }),
    ah: () => ({ k: 'ah', h: Array.from({ length: int(1, 3) }, () => [int(1, 12), int(0, 90)]) }),
    adie: () => ({ k: 'adie', is: Array.from({ length: int(1, 6) }, () => int(1, 12)), w: int(0, 3), ...(R() < 0.5 ? { n: 'Cy' } : {}), ...(R() < 0.3 ? { h: 10, m: 20 } : {}), at: ms() }),
    bd: () => ({ k: 'bd' }),
    vgw: () => ({ k: 'vgw', e: int(0, 5), s: int(0, 2), w: int(0, 3), ...(R() < 0.5 ? { x: int(0, 5) } : {}), at: ms() }),
    sdh: () => ({ k: 'sdh', h: [int(0, 900), int(0, 900)], m: 900 }),
    kn: () => ({ k: 'kn', b: int(0, 1), at: ms() }),
    kr: () => ({ k: 'kr', b: int(0, 1), h: int(0, 900), at: ms() }),
    rj: () => ({ k: 'rj', at: ms() }),
    tithe: () => ({ k: 'tithe', c: int(0, 2 ** 32 - 1), at: ms(), ...(R() < 0.5 ? { r: 'r1.abc.' } : {}) }),
    cpf: () => ({ k: 'cpf', at: ms() }),
    cpw: () => ({ k: 'cpw', i: int(1, 9), at: ms() }),
    go: () => ({ k: 'go', d: pick(days), c: int(0, 3) }),
    cf: () => ({ k: 'cf', d: pick(days), c: int(0, 3), at: ms(), top: ['Ann'], n: 2, ...(R() < 0.5 ? { cs: int(1, 4) } : {}) }),
    junk: () => pick([{ k: 'zz' }, { k: 'hp', h: 30, m: 20 }, { k: 'kn', b: 2, at: 1 }, null, { k: 'st', d: -1 }]),
  };
  const names = Object.keys(kinds);
  const ops = [];
  let now = 1000;
  for (let i = 0; i < len; i++) {
    const k = i === 0 || R() < 0.08 ? 'st' : pick(names);
    now += int(1, 900);
    const op = { g: validGateOut(kinds[k]()), now, watches: R() < 0.8 };
    if (R() < 0.02) op.leave = true;
    else if (R() < 0.03) op.seat = { day: pick(days), c: pick([0, 1, 2, -1, 1.5]) };
    if (i % 37 === 36) op.ask = [7, 8, 9, 10];
    ops.push(op);
  }
  return ops;
}
for (let s = 1; s <= 60; s++) c.add('gate.forged', [forged(s * 7919, 160)], drive(forged(s * 7919, 160)));

// foldGate alone, on words no validator saw (a word before any state, a crystal past the list, a half's word with no halves)
{
  const R = lcg(99);
  let s = GATE_STATE_EMPTY;
  const raw = [
    { k: 'hp', h: 5, m: 9 }, { k: 'st', d: 4, b: 'x', ph: 1, h: 9, m: 9, x: 0, z: 0, yw: 0, mv: null, atk: null, sh: 0, wr: 9, n: 1, fell: null, wrath: null, md: null, ct: 0, xa: [], cx: null, su: 0, rk: 0, op: 0 },
    { k: 'kn', b: 0, at: 50 }, { k: 'cxb', i: 1, c: 3, n: 'a', at: 3 }, { k: 'cx', i: 1, m: 9, c: [[1, 1]] }, { k: 'cxb', i: 1, c: 3, n: 'a', at: 3 },
    { k: 'cxb', i: 1, c: 0, n: 'a', at: 3 }, { k: 'cxh', i: 2, h: [1] }, { k: 'cxh', i: 1, h: [] }, { k: 'fell', d: 5, at: 9, top: [], n: 0 },
    { k: 'fell', at: 9, top: [], n: 0 }, { k: 'fell', at: 9, top: [], n: 0, dm: [1] }, { k: 'zz' }, { k: 'vgw', e: 1, s: 0, w: 2, x: 4, at: 77 },
    { k: 'adie', is: [1], w: 0, at: 5 }, { k: 'ad', w: 2, m: 5, a: [[1, 2, 3], [2, 70, -10]], at: 9 }, { k: 'adie', is: [1], w: 1, n: 'q', at: 99, h: 4, m: 9 },
  ];
  const rec = [], nows = [];
  for (const g of raw) {
    nows.push(100 + Math.floor(R() * 100));
    s = foldGate(s, g, nows[nows.length - 1], bossAt);
    rec.push(s);
  }
  c.add('gate.fold', [raw, nows], rec);
}

console.log(`loot folds-gate: ${c.write('folds-gate.json')} cases`);
