// The lords' feats and the recap's tallies (net/eliteGates/egFeats.js, egTally.js) against
// crates/dfo-rulesc/src/net/elite_gates/eg_feats.rs and eg_tally.rs: fixtures/rulesc/net_eg_feats.json. The tallies
// are seeded scripts over one breach record; each case answers what each step said and the record at the end.
import * as FT from '../../../src/net/eliteGates/egFeats.js';
import * as TL from '../../../src/net/eliteGates/egTally.js';
import { EG_HERALD_TELL_MAX } from '../../../src/net/eliteGates/egHerald.js';
import { rulescCases, mulberry32 } from './cases.mjs';
import { netCases } from './net_kit.mjs';

const { add, write } = netCases(rulescCases);
add('consts', [], [FT.EG_FEAT_SWIFT_MS, FT.EG_FEAT_TWINS_MS, FT.EG_FEAT_BRIDGE, FT.EG_FEATS_ALL, FT.EG_FEAT_BANDS, EG_HERALD_TELL_MAX, TL.EG_TALLY_ROWS]);
const lords = [...Object.keys(FT.EG_FEAT_SIGNS), 'champion', 'nope'];
for (const l of lords) {
  add('signName', [l], FT.EG_FEAT_SIGNS[l]?.name ?? null);
  for (const k of [0, 1, 2, 3]) add('egFeatName', [l, k], FT.egFeatName(l, k));
}
for (let seed = 1; seed <= 300; seed++) {
  const rnd = mulberry32(seed);
  const pick = (a) => a[Math.floor(rnd() * a.length)];
  const maybe = (p, v) => (rnd() < p ? v : undefined);
  const said = {};
  for (const k of ['passed', 'failed', 'challengewon', 'bare', 'chaining', 'grounded', 'tetherbroken', 'eclipse', 'relit', 'landed'])
    if (rnd() < 0.5) said[k] = pick([0, 1, 2, 3, null, '2']);
  const body = (key) => ({ key, ...(rnd() < 0.7 ? { fellAt: pick([0, 1000, 2500, 4100, 5000]) } : {}), ...(rnd() < 0.5 ? { kneelUntil: pick([0, 5, null]) } : {}) });
  const F = {
    ...(rnd() < 0.8 ? { said } : {}),
    ...(rnd() < 0.5 ? { fellThisHall: pick([0, 1, 2, null]) } : {}),
    ...(rnd() < 0.6 ? { lordAt: pick([0, 1000, 50_000, 100_000]) } : {}),
    ...(rnd() < 0.6 ? { mem: { ...(rnd() < 0.6 ? { burnI: pick([-1, 0, 2, null]) } : {}), ...(rnd() < 0.5 ? { broke: { banner: pick([1, 3, 4, null]) } } : {}) } } : {}),
    ...(rnd() < 0.5 ? { cg: { [FT.EG_FEAT_BRIDGE]: pick([[], ['a'], 'x', 3]) } } : {}),
    ...(rnd() < 0.7 ? { bodies: Array.from({ length: Math.floor(rnd() * 3) + 1 }, () => body(pick(['twins', 'colossus', 'hound']))) } : {}),
  };
  const ctx = { covenant: maybe(0.5, pick([0, 1, 2])), now: pick([1000, 150_000, 200_000, 230_000]) };
  const lord = pick(lords);
  add('egFeatBits', [lord, seed % 31 === 0 ? null : F, ctx.covenant ?? null, ctx.now], FT.egFeatBits(lord, seed % 31 === 0 ? null : F, ctx));
  add('egTwinsTogether', [F], FT.egTwinsTogether(F));
  const held = Object.fromEntries(lords.filter(() => rnd() < 0.8).map((k) => [k, pick([7, 7, 7, 3, 15, '7', null])]));
  add('egBandMastered', [held, seed % 6], FT.egBandMastered(held, seed % 6));
}

const subs = ['a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j'];
for (let seed = 1; seed <= 160; seed++) {
  const rnd = mulberry32(1000 + seed);
  const pick = (a) => a[Math.floor(rnd() * a.length)];
  const n = 2 + Math.floor(rnd() * 9);
  const co = subs.slice(0, n).map((sub) => ({ sub }));
  const mem = {};
  for (const { sub } of co)
    if (rnd() < 0.95) mem[sub] = { in: rnd() < 0.85, alive: rnd() < 0.8, ...(rnd() < 0.1 ? { home: 1 } : {}), ...(rnd() < 0.05 ? { forsaken: 1 } : {}), lv: pick([1, 5, 20, 33.7, 0, null]), ...(rnd() < 0.2 ? { hb: pick([0, 40, 300]) } : {}), ...(rnd() < 0.2 ? { hbAt: 500 } : {}) };
  const B = { co, mem, F: rnd() < 0.2 ? null : {}, ...(rnd() < 0.05 ? { end: 1 } : {}) };
  const start = JSON.parse(JSON.stringify(B));
  const ops = [];
  const outs = [];
  let now = 1000;
  for (let k = 0; k < 25; k++) {
    const sub = pick([...subs.slice(0, n), 'zz']);
    now += Math.floor(rnd() * 3000);
    const op = pick(['wake', 'blow', 'blow', 'blow', 'fall', 'heal', 'heal']);
    if (op === 'wake') {
      const kind = pick(['court', 'court', 'hall']);
      ops.push([op, kind]);
      outs.push(TL.egTallyWake(B.F, kind) ?? null);
    } else if (op === 'blow') {
      const got = pick([0, -3, 12.5, 40, 300.25, 1e9, NaN]);
      const lord = rnd() < 0.5;
      ops.push([op, sub, got, lord]);
      outs.push(TL.egTallyBlow(B.mem[sub], B.F, sub, got, lord) ?? null);
    } else if (op === 'fall') {
      ops.push([op, sub]);
      outs.push(TL.egTallyFall(B.F, sub) ?? null);
    } else {
      const pairs = Array.from({ length: Math.floor(rnd() * 4) }, () => [pick([...subs.slice(0, n), '', sub]), pick([5, 60, 200.5, -1, 0, NaN])]);
      ops.push([op, sub, pairs, now]);
      outs.push(TL.egTallyHeal(B, sub, pairs, now));
    }
  }
  add('tallyScript', [start, ops], { outs, B, chart: TL.egChartOf(B), tallies: TL.egTalliesOf(B) });
}
for (const B of [null, {}, { co: [], mem: {} }, { F: { tl: {} }, co: [{ sub: 'a' }], mem: { a: { in: 1, alive: 1, lv: 3 } } }])
  add('chartAndTallies', [B], [TL.egChartOf(B), B?.co ? TL.egTalliesOf(B) : TL.egTalliesOf(B)]);
console.log(`net_eg_feats: ${write('net_eg_feats.json')} cases`);
