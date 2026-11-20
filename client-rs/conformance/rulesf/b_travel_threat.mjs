// travelThreat.js against the Rust (crates/dfo-rulesf systems::travel::travel_threat). The near-enemy dial is unset
// here (no prefs), so foePaced floors at JOURNEY_FOE_PACE.
import * as tt from '../../../src/systems/travel/travelThreat.js';
import { rulesfCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesfCases();
add('consts', [], [tt.THREAT_WARN_S, tt.JOURNEY_FOE_PACE]);
const rnd = mulberry32(9);
const h = () => { const a = rnd() * 7; return rnd() < 0.15 ? null : { x: Math.cos(a), z: Math.sin(a) }; };
for (let i = 0; i < 300; i++) {
  const dx = rnd() * 2000 - 1000, dz = rnd() * 2000 - 1000, reach = rnd() < 0.1 ? 2000 : rnd() * 200;
  const hd = h();
  add('reach', [dx, dz, reach, hd], tt.metresToReach(dx, dz, reach, hd));
}
for (const n of [0, 0.4, 1, 1.9, 4.99, 5, 7, 12.5, 99, -3, Infinity, NaN]) add('step', [n], tt.threatStep(n));
for (const [c, w] of [[1, 10], [20, 10], [Infinity, 40], [3, 2], [0, 100]]) add('paced', [c, w], tt.foePaced(c, w));
for (let i = 0; i < 120; i++) {
  const n = Math.floor(rnd() * 5);
  const threats = Array.from({ length: n }, () => ({ dx: rnd() * 1600 - 800, dz: rnd() * 1600 - 800, reach: rnd() * 120,
    chasing: rnd() < 0.3, mps: rnd() < 0.5 ? rnd() * 6 - 1 : 0, holds: rnd() < 0.3 ? rnd() * 500 : 0 }));
  const hd = h(), speed = [0, -1, 1.3, 5, 40][Math.floor(rnd() * 5)], warn = rnd() < 0.5 ? tt.THREAT_WARN_S : rnd() * 3;
  const c = tt.threatCap({ threats, heading: hd, speedMps: speed, warnS: warn });
  const want = rnd() * 100;
  add('cap', [threats, hd, speed, warn, want], [c.cap, c.threat ? threats.indexOf(c.threat) : null, c.metres, c.held, tt.foeRate(c, want)]);
}
add('rate', [null, 30], tt.foeRate(null, 30));
console.log(`b_travel_threat: ${write('b_travel_threat.json')} cases`);
