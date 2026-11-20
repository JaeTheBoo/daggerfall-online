// A wind-up on the wire, the owner's half (src/ai/puppetBlows.js) against crates/dfo-rulesc/src/ai/puppet_blows.rs:
// fixtures/rulesc/ai_puppet_blows.json. Mutants of a brain state, each read at a few clocks and projections.
import * as P from '../../../src/ai/puppetBlows.js';
import { rulescCases } from './cases.mjs';
import { netCases, mutants } from './net_kit.mjs';

const { add, write } = netCases(rulescCases);
add('consts', [], [P.WIRE_KINDS, P.WIRE_IRON, P.WIRE_FEINT, P.WIRE_LANDED, P.WIRE_SIG, P.WIRE_LANDED_S, P.WIRE_LAND_MS]);
const proj = {
  same: (p) => p,
  moved: (p) => (Array.isArray(p) && p.every((x) => typeof x === 'number') ? p.map((x, i) => x + [1, 0, -2][i]) : null),
  none: () => null,
};
const blow = { kind: 'lunge', origin: [10.123, 2.5, -40.987], yaw: -0.00012, land: 12.4, guard: 'iron', feint: true, sig: true, n: 300, ahead: 6.789 };
// the record rides the wire: as JSON.stringify sends it (a NaN yaw is null there)
const wire = (o) => JSON.parse(JSON.stringify(o));
const samples = [
  { state: 'windup', blow, until: 0 },
  { state: 'engage', blow: null, landed: { at: 11.8, blow: { ...blow, kind: 'aimed', guard: 'poise', feint: false, sig: false, n: -3, ahead: undefined } } },
  { state: 'staggered', until: 13, blow: { ...blow, kind: 'pyre' } },
  { state: 'overreach', until: 12.1, puppet: false },
];
let n = 0;
for (const s of samples)
  for (const m of mutants(s, undefined, 2))
    for (const [now, pk] of [[12, 'same'], [12.3, 'moved'], [9.4, 'same'], [12, 'none']]) {
      if (n++ % 2) continue;
      let out;
      try {
        out = P.blowWire({ _tac: m }, now, proj[pk]);
      } catch {
        continue;
      }
      add('blowWire', [m, now, pk], wire(out));
      add('blowWireKey', [out], P.blowWireKey(out));
    }
add('blowWire', [{ state: 'windup', blow, puppet: true }, 12, 'same'], wire(P.blowWire({ _tac: { state: 'windup', blow, puppet: true } }, 12)));
add('blowWire', [null, 12, 'same'], wire(P.blowWire({}, 12)));
for (const r of [{}, { wk: 9, wn: 0, wy: -0, wo: [1, null, 2.5], wp: 0, ws: 2 }, { wk: 0, wo: [] }])
  add('blowWireKey', [r], P.blowWireKey(r));
console.log(`ai_puppet_blows: ${write('ai_puppet_blows.json')} cases`);
