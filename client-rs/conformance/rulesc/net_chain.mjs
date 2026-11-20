// The chain (net/chainLaw.js) against crates/dfo-rulesc/src/net/chain_law.rs: fixtures/rulesc/net_chain.json. Each
// plan is seeded: held units, tracks and the Stores' room over the materials the works name.
import * as C from '../../../src/net/chainLaw.js';
import { WORK_RECIPES } from '../../../src/net/professionLaw.js';
import { rulescCases, mulberry32 } from './cases.mjs';
import { netCases } from './net_kit.mjs';

const { add, write } = netCases(rulescCases);
add('CHAIN_WORKS', [], C.CHAIN_WORKS.map((r) => r.id));
const keys = [...new Set(WORK_RECIPES.flatMap((r) => [r.out, ...r.inputs.map((i) => i.key)]))].sort();
const outs = [...new Set(C.CHAIN_WORKS.map((r) => r.out))].sort();
const profs = [...new Set(WORK_RECIPES.flatMap((r) => [r.xp, r.more?.profession]).filter(Boolean))].sort();
for (const k of keys) add('producersOf', [k], C.producersOf(k).map((r) => r.id));
for (let seed = 1; seed <= 250; seed++) {
  const rnd = mulberry32(seed);
  const pick = (a) => a[Math.floor(rnd() * a.length)];
  const held = {};
  for (const k of keys) if (rnd() < 0.5) held[k] = Math.floor(rnd() * (rnd() < 0.2 ? 400 : 40));
  const tracks = {};
  for (const p of profs) if (rnd() < 0.7) tracks[p] = { rank: Math.floor(rnd() * 4) * 25, specs: rnd() < 0.5 ? { 50: pick(['tanner', 'timberwright', 'quartermaster', 'x']), 100: pick(['tanner', 'quartermaster', null]) } : {} };
  const room = {};
  for (const k of outs) if (rnd() < 0.3) room[k] = Math.floor(rnd() * 60);
  const inputs = Array.from({ length: 1 + Math.floor(rnd() * 3) }, () => ({ key: pick(rnd() < 0.8 ? outs : keys), n: Math.floor(rnd() * 30) + (rnd() < 0.1 ? 250 : 0) }));
  if (seed % 17 === 0) inputs.push({ key: 5, n: 3 }, { key: 'x', n: -1 }, { key: 'y', n: 1.5 });
  const opts = { track: (p) => tracks[p] ?? null, room: seed % 4 === 0 ? undefined : (k) => (k in room ? room[k] : Infinity) };
  add('chainPlan', [inputs, held, tracks, seed % 4 === 0 ? null : room], C.chainPlan(inputs, (k) => held[k] ?? 0, opts));
  add('chainNeeded', [inputs, held], C.chainNeeded(inputs, (k) => held[k] ?? 0));
  const refined = Array.from({ length: Math.floor(rnd() * 4) }, () => ({ id: pick([...WORK_RECIPES.map((r) => r.id), 'nope']), count: 1 + Math.floor(rnd() * 9), ...(rnd() < 0.5 ? { xp: Math.floor(rnd() * 90) } : {}), ...(rnd() < 0.3 ? { made: Math.floor(rnd() * 20) - 2 } : {}) }));
  add('refinedText', [refined, tracks], C.refinedText(refined, (k) => `N(${k})`, (p) => tracks[p] ?? null));
}
for (const s of [null, {}, { own: 100, bought: 2.7, gold: 3, loose: 4 }, { own: 6000 }, { own: '5' }]) add('storesRoom', [s], C.storesRoom(s));
for (const st of [null, 'nope', ...WORK_RECIPES.slice(0, 6).map((r) => r.id)]) for (const m of [null, '', 'iron'])
  add('chainStopText', [st, m], C.chainStopText(st, m, (k) => `N(${k})`));
add('chainWorks', [[{ id: 'a', count: 150 }, { id: 'a', count: 70 }, { id: 'b', count: 100 }, { id: 'a', count: 1 }]], C.chainWorks([{ id: 'a', count: 150 }, { id: 'a', count: 70 }, { id: 'b', count: 100 }, { id: 'a', count: 1 }]));
console.log(`net_chain: ${write('net_chain.json')} cases`);
