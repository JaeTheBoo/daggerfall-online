// The delve folds (src/net/delve/delveLaw.js foldDelveWord, foldDelveHit, foldDelveAct, and stepDelve under them): a
// party plays each kind of site over long sequences - its words, blows on the pieces and acts on the carried pieces,
// with odd words and strangers mixed in - and the events and the whole ledger are kept after every one.
import {
  DELVE_KIND_NAMES, newDelveLedger, foldDelveWord, foldDelveHit, foldDelveAct, delvePlates, plateAt, breakSpots,
  brazierSpots, siteHeart, weightSpots, weighPlates, DP,
} from '../../../src/net/delve/delveLaw.js';
import { lootCases } from './cases.mjs';

const c = lootCases();
const lcg = (s) => () => { s = (s * 1103515245 + 12345) % 2147483648; return s / 2147483648; };

function play(seed, kind, tier, len) {
  const R = lcg(seed);
  const pick = (a) => a[Math.floor(R() * a.length)];
  const int = (a, b) => a + Math.floor(R() * (b - a + 1));
  const site = { i: int(0, 40), kind, x: Math.round((R() - 0.5) * 4000) / 100, y: Math.round(R() * 300) / 100, z: Math.round((R() - 0.5) * 4000) / 100, r: 4 + int(0, 4), tier, vault: [1, 2, 3] };
  const own = 'acctA';
  const seed32 = int(0, 2 ** 32 - 1);
  let now = 50_000 + int(0, 1e6);
  let led = newDelveLedger(site, own, seed32, now);
  let dead = false;
  const start = JSON.parse(JSON.stringify(led, (k, v) => (v === -Infinity ? '#num:-Infinity' : v)));
  const party = ['acctA', 'acctB', 'acctC', 'acct_D'].slice(0, int(1, 4));
  const hb = {};
  const ops = [], out = [];
  let q = 0;
  const near = (p, m = 0.6) => [p[0] + (R() - 0.5) * m, p[1] + (R() - 0.5) * 0.4, p[2] + (R() - 0.5) * m];
  for (let i = 0; i < len; i++) {
    const r = R();
    now += r < 0.04 ? int(20_000, 80_000) : r < 0.1 ? int(5_000, 15_000) : int(50, 2_500);
    let acct = R() < 0.95 ? pick(party) : pick(['stranger1', `x${int(0, 30)}`]);
    const fresh = dead;
    if (dead) led = newDelveLedger(site, own, seed32, now);
    const ctxBase = { party: R() < 0.96, inWard: R() < 0.9, nowMs: now };
    const t = R();
    let op;
    if (t < 0.6) {
      const plates = delvePlates(site);
      let pose = [site.x, site.y, site.z];
      if (plates.length && R() < 0.8) {
        const want = led.order?.[led.next];
        pose = near(R() < 0.6 && want != null ? plates[want] : pick(plates));
      }
      const plate = plateAt(plates, pose[0], pose[1], pose[2]);
      hb[acct] = (hb[acct] ?? 0) + (R() < 0.3 ? int(0, 4) : 0);
      const w = pick([
        () => ({ lv: int(1, 60), o: R() < 0.7 ? 1 : 0, kw: led.w, kn: led.kn + int(0, 3), ...(R() < 0.25 ? { wc: led.w } : {}), ...(R() < 0.3 ? { cf: 1 } : {}), st: plate, hb: hb[acct] }),
        () => ({ lv: int(1, 60), o: 1, kw: led.w, kn: led.wz, wc: led.w, cf: 1, st: plate, hb: hb[acct] }),
        () => ({ lv: int(1, 60), o: R() < 0.5 ? 1 : 0, st: plate }),
        () => pick([{ lv: 'abc', kn: '5', kw: String(led.w), st: '1', hb: 2.5 }, { lv: -4, o: true, kn: 99, hb: -1 }, [], { lv: 1e12, kn: 1e20, kw: led.w, o: 1 }, null, 'word', 7]),
      ])();
      const ctx = { ...ctxBase, ...(R() < 0.9 ? { plate } : {}) };
      const name = pick(['Ann', 'Bo', 7, undefined]);
      op = { t: 'word', acct, name: name ?? null, w, ctx };
      out.push([foldDelveWord(led, acct, name, w, ctx), JSON.parse(JSON.stringify(led))]);
    } else if (t < 0.8) {
      const spots = breakSpots(site, led);
      const j = R() < 0.9 ? int(0, Math.max(0, spots.length - 1)) : pick([-1, 9, 1.5, '0']);
      const pose = spots[j] && R() < 0.85 ? near(spots[j], 3) : pick([[site.x + 20, site.y, site.z], null, [NaN, 0, 0], [site.x, site.y, site.z]]);
      if (R() < 0.7) q++;
      const hit = { j, d: R() < 0.9 ? int(1, 400) + R() : pick([0, -5, NaN, '30']), r: int(0, 2), ...(R() < 0.9 ? { q } : {}) };
      const ctx = { ...ctxBase, pose };
      op = { t: 'hit', acct, hit, ctx };
      out.push([foldDelveHit(led, site, acct, hit, ctx), JSON.parse(JSON.stringify(led))]);
    } else {
      const carrier = kind === 'brazier' ? (led.fl === 1 ? led.fc : '') : (led.wt.find((w) => w.s === 1)?.by ?? '');
      if (carrier && R() < 0.75) acct = carrier;
      const a = pick(['take', 'take', 'light', 'drop', 'set', 'set', 'jump']);
      const j = R() < 0.9 ? int(0, 3) : pick([-1, 7, 1.5]);
      let spot = [site.x, site.y, site.z];
      if (kind === 'brazier') spot = a === 'light' ? (brazierSpots(site, led.k)[j] ?? spot) : led.fl === 2 && R() < 0.6 ? led.fx : siteHeart(site);
      if (kind === 'weighing') spot = a === 'set' ? pick(weighPlates(site)) : led.wt[j]?.s === 3 ? [led.wt[j].x, led.wt[j].y, led.wt[j].z] : led.wt[j]?.s === 2 ? weighPlates(site)[led.wt[j].p] : (weightSpots(site)[j] ?? spot);
      const pose = R() < 0.9 ? near(spot, 1.5) : null;
      const act = R() < 0.95 ? { a, j } : pick([null, 'take', { a: 7 }]);
      const ctx = { ...ctxBase, pose };
      op = { t: 'act', acct, act, ctx };
      out.push([foldDelveAct(led, site, acct, act, ctx), JSON.parse(JSON.stringify(led))]);
    }
    if (fresh) op.fresh = true;
    const ev = out[out.length - 1][0];
    dead = led.p === DP.won || ev.some((e) => e.k === 'failed' || e.k === 'let');
    ops.push(op);
  }
  return { args: [site, own, seed32, start.bornAt, ops], answer: [start, out] };
}

for (const kind of DELVE_KIND_NAMES)
  for (const tier of ['regular', 'elite'])
    for (let s = 1; s <= 8; s++) {
      const { args, answer } = play(s * 104729 + kind.length * 31 + (tier === 'elite' ? 7 : 0), kind, tier, 140);
      c.add('delve.play', args, answer);
    }

console.log(`loot folds-delve: ${c.write('folds-delve.json')} cases`);
