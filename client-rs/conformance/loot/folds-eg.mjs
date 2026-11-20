// The Elite Gate's link folds (src/net/eliteGates/egLink.js foldEg, foldFight, egBodyOf, egBodyPlace, egBodyHeight,
// createEgLink): a forger writes every word the hub and a breach's room say - calls and states of two breaches, stages,
// the company, the run, and the whole fight (bodies standing, walking, hurt, falling, blows, zones, beats, bridges) -
// each through validEgOut as the session hands it on, folded by the link; the state and the link after every word.
import { validEgOut } from '../../../src/net/wire.js';
import { createEgLink, foldEg, EG_STATE_EMPTY, egBodyOf, egBodyPlace, egBodyHeight } from '../../../src/net/eliteGates/egLink.js';
import { lootCases } from './cases.mjs';

const c = lootCases();
const lcg = (s) => () => { s = (s * 1103515245 + 12345) % 2147483648; return s / 2147483648; };

function forged(seed, len) {
  const R = lcg(seed);
  const pick = (a) => a[Math.floor(R() * a.length)];
  const int = (a, b) => a + Math.floor(R() * (b - a + 1));
  const xz = () => Math.round((R() - 0.5) * 600 * 100) / 100;
  const ms = () => 2_000_000 + int(0, 900_000);
  const BS = ['00112233aabbccdd', '0123456789abcdef'];
  const subs = ['subAAAA', 'subBBBB', 'subCCCC'];
  const halls = [1, 2, 3];
  const ids = () => int(1, 14);
  const body = (i = ids()) => {
    const role = int(0, 2), walking = R() < 0.5;
    return [i, role, int(0, 9), int(0, 3), xz(), xz(), int(0, 900), 900, pick([0, 1, 512, 512 | 8, 32, 4]), xz(), xz(), walking ? pick([0.5, 3, 7]) : 0, walking ? ms() : 0,
      Math.round(R() * 2000) / 100, Math.round(R() * 2000) / 100, int(0, 4), pick([0, ms()]), pick([0, 1250, 1400]), Math.round((R() * 12 - 6) * 100) / 100];
  };
  const stamp = () => pick([['d', xz(), xz(), 3], ['l', xz(), xz(), xz(), xz(), 2], ['c', xz(), xz(), 1, 6, 90], ['r', xz(), xz(), 2, 6]]);
  const blow = () => ({ i: ids(), o: ids(), s: [stamp()], at: ms(), wu: int(0, 3000), p: R(), b: int(0, 50), el: pick([null, 'fire']), nm: 'Cleave', ch: int(0, 1), pu: 0, sp: int(0, 2000), ...(R() < 0.3 ? { y: 3 } : {}) });
  const company = (full) => subs.slice(0, int(1, 3)).map((s, j) => (full ? [s, `N${j}`, j + 1, int(0, 1), int(0, 1), int(0, 1), 0, 0, int(0, 2), int(0, 1), int(0, 1)] : [s, `N${j}`, j + 1]));
  const site = () => ({ px: pick([100, 700, 2000]), py: pick([50, 400, 1300]), x: 10, y: 2, z: 30, yaw: 1 });
  const stage = () => ({ h: pick(halls), sg: pick(['wait', 'arrive', 'trial', 'closing', 'rest', 'end']), sa: ms(), su: pick([0, ms()]), cl: int(0, 9000), ca: pick([0, ms()]), hw: pick([0, ms()]), dn: pick([0, ms()]), ...(R() < 0.3 ? { tm: ms() } : {}) });
  const run = () => [pick(subs), int(0, 9), int(0, 900), int(0, 9), int(0, 3), [int(0, 9)], [[int(0, 20), int(1, 3)]], int(-1, 50), ...(R() < 0.5 ? [[int(1, 99)]] : [])];
  const kinds = {
    call: () => ({ k: 'call', b: pick(BS), o: 'Opener', os: pick(subs), seed: int(0, 2 ** 32 - 1), op: ms(), rh: int(0, 1), co: company(false), site: site(), ew: int(0, 9), wg: [int(0, 5)], sg: '' }),
    st: () => ({ k: 'st', b: pick(BS), seed: int(0, 2 ** 32 - 1), egv: int(1, 30), op: ms(), wk: pick([0, ms()]), ...stage(), co: company(true), rd: int(0, 5), rh: int(0, 1), dg: int(0, 99999), end: R() < 0.15 ? pick(['tear', 'wipe', 'home']) : null,
      dc: [[int(0, 31), int(1, 2)]], ...(R() < 0.5 ? { nx: [[int(0, 31), 1]] } : {}), pr: pick(['', 'hunt']), wg: [int(0, 31)], td: '', sr: ['ashen'], geo: int(0, 8), ms: [run()], ca2: '', mm: [], rp: int(0, 100), sp: int(0, 9), as: [], ds: R() < 0.5 ? [[subs[0], int(0, 99), int(0, 99)]] : [], ...(R() < 0.3 ? { bb: 1 } : {}), ...(R() < 0.5 ? { site: site() } : {}) }),
    sg: () => ({ k: 'sg', ...stage() }),
    co: () => ({ k: 'co', co: company(true) }),
    fall: () => ({ k: 'fall', s: pick(subs), n: 'Ann', at: ms(), fin: int(0, 1) }),
    rd: () => ({ k: 'rd', w: int(1, 9), h: pick(halls), at: ms(), cl: int(0, 9000), g: int(-50, 50), v: int(0, 1), cov: int(0, 1), ...(R() < 0.5 ? { dm: [[subs[0], 10, 500, 400, 30, 90, 0, 20]] } : {}) }),
    rcpt: () => ({ k: 'rcpt', r: 'e1.abc.' }),
    end: () => ({ k: 'end', why: pick(['tear', 'wipe', 'gone', 'last']), at: ms(), ...(R() < 0.5 ? { ds: [[subs[1], 4, 5]] } : {}), ...(R() < 0.4 ? { dm: [[subs[0], 10, 500, 400, 30, 90, 0, 20]] } : {}) }),
    no: () => ({ k: 'no', m: pick(['the breach is closed', 'the order is spent', 'you have fallen', 'the void is too old']) }),
    bd: () => ({ k: 'bd' }),
    clk: () => ({ k: 'clk', c: 5, now: ms() }),
    efs: () => { const b = Array.from({ length: int(0, 6) }, () => body()); return { k: 'efs', h: pick(halls), wk: pick([0, ms()]), b, ...(R() < 0.6 ? { r: b.map(() => Math.round(R() * 300) / 100) } : {}), bl: R() < 0.5 ? [blow()] : [], tx: R() < 0.5 ? [[ids(), pick(subs), 1, 500]] : [], mk: R() < 0.5 ? [[pick(subs), 2, ms(), 1]] : [], pg: { ring: 3, st: [1, 2] }, zs: R() < 0.5 ? [{ i: ids(), kind: 'burn', s: stamp(), from: ms(), until: ms(), p: 0.5, b: 3 }] : [] }; },
    ead: () => { const a = Array.from({ length: int(1, 4) }, () => body()); return { k: 'ead', a, ...(R() < 0.5 ? { r: a.map(() => 0.8) } : {}), at: ms() }; },
    emv: () => ({ k: 'emv', m: Array.from({ length: int(1, 5) }, () => [ids(), xz(), xz(), xz(), xz(), pick([0, 2, 6]), ms(), Math.round(R() * 900) / 100, Math.round(R() * 900) / 100, Math.round((R() * 12 - 6) * 100) / 100]) }),
    ehp: () => ({ k: 'ehp', h: Array.from({ length: int(1, 5) }, () => [ids(), int(0, 900)]) }),
    edie: () => ({ k: 'edie', is: Array.from({ length: int(1, 3) }, ids), w: int(0, 2), n: 'Bo', at: ms() }),
    efl: () => ({ k: 'efl', i: ids(), fl: pick([0, 512, 513, 8]) }),
    eb: () => ({ k: 'eb', ...blow() }),
    ecut: () => ({ k: 'ecut', i: ids(), ...(R() < 0.5 ? { at: ms() } : {}) }),
    tell: () => ({ k: 'tell', ...blow(), sh: int(1, 400) }),
    untell: () => ({ k: 'untell', i: ids() }),
    etx: () => ({ k: 'etx', t: [[ids(), ids(), 2, 300]] }),
    emk: () => ({ k: 'emk', m: [[pick(subs), 3, ms(), 2]] }),
    eph: () => ({ k: 'eph', i: ids(), ph: int(1, 3) }),
    efell: () => ({ k: 'efell', i: ids(), at: ms(), n: 'Lord' }),
    eob: () => ({ k: 'eob', i: ids(), st: int(0, 3), at: ms() }),
    ez: () => ({ k: 'ez', i: ids(), kind: pick(['burn', 'void', 'soul', 'haven']), s: stamp(), from: ms(), until: ms(), p: 0.3, b: 4 }),
    esay: () => ({ k: 'esay', w: pick(['wake', 'fury', 'phase']), n: 'Lord', t: '' }),
    egust: () => ({ k: 'egust', at: ms(), dx: 0.5, dz: -0.5, v: 3, ms: 400 }),
    edark: () => ({ k: 'edark', until: ms() }),
    erail: () => ({ k: 'erail', until: ms() }),
    ebridge: () => { const at = ms(); return { k: 'ebridge', h: pick(halls), g: int(0, 5), at, until: at + int(1, 9000), s: pick(subs), n: 'Ann' }; },
    offer: () => ({ k: 'offer', v: R() < 0.8 ? [int(0, 99), int(0, 99)] : [], n: int(0, 3) }),
    ask: () => ({ k: 'ask', q: pick(['vote:a', 'hall', 'rest']), o: [1, 2], until: ms() }),
    asked: () => ({ k: 'asked', q: pick(['vote:a', 'hall', 'rest']), r: int(-1, 3) }),
    tally: () => ({ k: 'tally', q: pick(['vote:a', 'hall']), v: [int(0, 3), int(0, 3)] }),
    egot: () => pick([{ k: 'egot', w: 'shard' }, { k: 'egot', w: 'page', p: 4 }]),
    run: () => ({ k: 'run', r: run() }),
    rise: () => ({ k: 'rise', s: pick(subs), p: 0.5, x: xz(), z: xz(), h: pick(halls), ...(R() < 0.5 ? { by: 'Bo' } : {}) }),
    eping: () => ({ k: 'eping', s: pick(subs), x: xz(), z: xz(), w: int(0, 2), wit: int(0, 1) }),
    eheal: () => ({ k: 'eheal', p: R() * 2 - 1, why: 'potion' }),
    pz: () => ({ k: 'pz', st: [1, 2, 3, 4, 5, 6], f: int(0, 9), lit: int(0, 6), ok: int(0, 1), x: 0, by: 'Ann' }),
    junk: () => pick([{ k: 'zz' }, null, { k: 'efl', i: 0, fl: 1 }, { k: 'down', s: subs[0], n: 'x', until: ms() }, { k: 'toll', q: 2, h: 1 }]),
  };
  const fightKinds = ['efs', 'ead', 'ead', 'emv', 'emv', 'ehp', 'ehp', 'edie', 'efl', 'eb', 'ecut', 'tell', 'untell', 'etx', 'emk', 'eph', 'efell', 'eob', 'ez', 'esay', 'egust', 'edark', 'erail', 'ebridge'];
  const names = Object.keys(kinds);
  const ops = [];
  let now = 2_000_000;
  for (let i = 0; i < len; i++) {
    const k = i === 0 ? 'call' : i === 1 ? 'st' : R() < 0.5 ? pick(fightKinds) : pick(names);
    now += int(1, 1500);
    const op = { g: validEgOut(kinds[k]()), now, ref: R() < 0.5 };
    if (R() < 0.02) op.clear = true;
    else if (R() < 0.01) op.forget = true;
    ops.push(op);
  }
  return ops;
}
function drive(ops) {
  let t = 0, ref = false;
  const says = [];
  const link = createEgLink({ now: () => t, say: (x) => says.push(['say', x]), onReceipt: (r) => says.push(['rcpt', r]), onRefused: () => ref });
  return ops.map((op) => {
    t = op.now;
    ref = op.ref;
    says.length = 0;
    if (op.clear) link.clear();
    else if (op.forget) link.forget();
    else link.word(op.g);
    const s = link.state();
    return { s, says: says.map((x) => [...x]), sv: link.served(), pl: s.fight.bodies.map((b) => [...egBodyPlace(b, t + 700), egBodyHeight(b, t + 700)]) };
  });
}
for (let s = 1; s <= 50; s++) {
  const ops = forged(s * 15485863, 200);
  c.add('eg.forged', [ops], drive(ops));
}

// foldEg alone on words no validator saw, and egBodyOf over a held body
{
  let s = EG_STATE_EMPTY;
  const raw = [
    { k: 'efl', i: 3, fl: 512 }, { k: 'st', b: 'x', h: 2, sg: 'trial', co: [['a', 'b', 1]], end: null }, { k: 'efs', h: 5, wk: 0, b: [[3, 0, 1, 0, 1, 1, 9, 9, 0, 1, 1, 0, 0]], bl: [], tx: [], mk: [], pg: {} },
    { k: 'emv', m: [[3, 4, 4, 9, 9, 2, 100]] }, { k: 'ehp', h: [[3, 4]] }, { k: 'efl', i: 3, fl: 512 }, { k: 'efl', i: 3, fl: 0 }, { k: 'sg', h: 5, sg: 'rest' },
    { k: 'offer', v: [1], n: 0 }, { k: 'end', why: 'tear', at: 9, ds: [] }, { k: 'call', b: 'y', seed: 3, op: 4, rh: 1 }, { k: 'rcpt' },
  ];
  const rec = [];
  for (const [j, w] of raw.entries()) { s = foldEg(s, w, 1000 + j); rec.push(s); }
  c.add('eg.fold', [raw], rec);
  const had = { born: 77, yaw: 1.5, fellAt: 4444, hurtAt: 9, mineAt: 10 };
  const rows = [
    [1, 0, 2, 0, 3, 4, 50, 90, 512, 9, 9, 0, 0, 1.5, 2, 2, 0, 1250, 0.4], [2, 0, 2, 0, 3, 4, 50, 90, 513, 9, 9, 4, 100, 1.5, 2, 2, 333, 0, NaN],
    [3, 2, 2, 0, 3, 4, 50, 90, 0, 9, 9, 4, 100], [4, 1, 2, 0, 3, 4, 50, 90, 0, 3, 4, 4, 100, 7, 7], [5, 0, 1, 0, 0, 0, 1, 1, 512, 0, 0, 0, 0],
  ];
  for (const t of rows)
    for (const h of [null, had])
      for (const r of [NaN, 0.75]) c.add('eg.bodyOf', [t, 5000, h, 0, r], egBodyOf(t, 5000, h, 0, r));
  for (const t of rows) {
    const b = egBodyOf(t, 5000, null, 0);
    for (const now of [0, 100, 500, 1000, 3000, 1e6]) c.add('eg.place', [b, now], [...egBodyPlace(b, now), egBodyHeight(b, now)]);
  }
}

console.log(`loot folds-eg: ${c.write('folds-eg.json')} cases`);
