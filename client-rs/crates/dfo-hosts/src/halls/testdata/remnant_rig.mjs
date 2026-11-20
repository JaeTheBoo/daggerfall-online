// Makes remnant_rig.json and remnant_fall.json from the JS (scenes/superDungeon/sdRemnantRig.js): fight states made
// here, never game data. Run from the repo root: node client-rs/crates/dfo-hosts/src/halls/testdata/remnant_rig.mjs
import { writeFileSync } from 'node:fs';
import {
  remnantRig,
  rigMatrices,
  arenaBase,
  handAt,
  sdGearsAt,
  sdGatherGearsAt,
  sdBeamDraws,
  dialFallMatrix,
  heartFallMatrix,
  dialHandMatrix,
  gearMatrix,
  beamReach,
} from '../../../../../../src/scenes/superDungeon/sdRemnantRig.js';

const out = new URL('./', import.meta.url);
const base = (o) => ({
  fi: 1,
  s: 0,
  ph: 1,
  h: 900,
  m: 1000,
  op: 0,
  ou: 0,
  rem: { x: 0, z: 8, yw: Math.PI, mv: null, atk: null },
  ec: null,
  clk: null,
  pu: 0,
  pa: 0,
  ends: 0,
  ended: 0,
  cx: null,
  su: 0,
  stunAt: 0,
  rk: 0,
  n: 2,
  fell: null,
  lost: 0,
  heardAt: 0,
  mk: null,
  ...o,
});
const walk = { x: 0, z: 8, tx: 6, tz: -4, v: 2.6, at: 9000 };
const atk = (a, at, more = {}) => ({ b: 0, i: a + 1, a, at, x: 0, z: 8, yw: 0.3, ...more });
const cases = [
  ['none', base({ fi: 0 }), [500], 500],
  ['wake', base({ op: 1000 }), [500, 1500, 2700], 1500],
  ['stomp', base({ rem: { x: 0, z: 8, yw: 1, mv: walk, atk: atk(0, 12000) } }), [8000, 9500, 10500, 11800, 12100, 13000], 11000],
  ['hand', base({ rem: { x: 1, z: 7, yw: 0.3, mv: null, atk: atk(1, 10000, { sw: -1 }) } }), [8500, 9900, 11000, 14100, 14500], 11500],
  ['handPillar', base({ rem: { x: 0, z: 0, yw: 0.79, mv: null, atk: atk(1, 10000, { x: 0, z: 0, yw: 0.785 }) } }), [12000], 12000],
  ['volleyGather', base({ rem: { x: 0, z: 8, yw: 0.4, mv: null, atk: atk(2, 10000, { tg: [[3, 4], [-5, 6]] }) } }), [8200, 9300, 10100], 8600],
  ['volleyFlight', base({ rem: { x: 0, z: 8, yw: 0.4, mv: null, atk: atk(2, 10000, { tg: [[3, 4], [-5, 6]] }) } }), [9500], 9500],
  ['reset', base({ rem: { x: 0, z: 8, yw: 0, mv: null, atk: atk(4, 10000) } }), [2500, 6000, 9990, 10300], 6000],
  ['stunned', base({ su: 20000 }), [12100, 15000, 19700], 15000],
  ['rising', base({ ou: 12000 }), [10000, 11500], 11500],
  ['slip', base({ h: 100, fi: 3 }), [1000, 2000, 3000, 4000, 5000, 6000, 7000], 3000],
  ['pulse', base({ clk: atk(3, 10000) }), [8000, 9900, 10300], 9900],
  ['end', base({ clk: atk(5, 10000) }), [8100, 9000], 9000],
  ['fell', base({ fell: { at: 9000, top: [], n: 1 } }), [9500, 12000], 9500],
  [
    'echoes',
    base({
      ph: 2,
      ec: [
        { x: -9, z: 2, yw: 0.2, mv: walk, atk: atk(2, 10000, { b: 1, tg: [[1, 2]] }), h: 50, m: 100, up: 3000, dn: 0 },
        { x: 9, z: 2, yw: 0.2, mv: null, atk: atk(1, 10000, { b: 2 }), h: 0, m: 100, up: 3000, dn: 5000 },
      ],
    }),
    [2000, 8500, 9500],
    9700,
  ],
  [
    'echoHand',
    base({ ec: [{ x: -9, z: 2, yw: 0.2, mv: null, atk: atk(1, 10000, { b: 1, x: -9, z: 2 }), h: 50, m: 100, up: 0, dn: 0 }] }),
    [11000],
    11000,
  ],
];
const flat = (a) => Array.from(a);
const json = cases.map(([name, s, ts, frameT]) => {
  const rows = [];
  for (const t of ts)
    for (let who = -1; who < (s.ec?.length ?? 0); who++) {
      const r = remnantRig(s, who, t);
      const parts = rigMatrices(arenaBase(1.5, -2, 0.7, 0.9), r, [0, 1, 2, 3, 4, 5].map(() => new Float64Array(16))).flatMap(flat);
      rows.push({
        who,
        t,
        state: r.state,
        rig: [...r.legs, ...r.trunk, ...r.arms[0], ...r.arms[1]],
        parts,
        hand: handAt(s, who, 0, t),
      });
    }
  return {
    name,
    s,
    rows,
    frameT,
    gears: flat(sdGearsAt(s, frameT)).flatMap((g) => [g.x, g.y, g.z, g.spin, g.who, g.k, g.yaw]),
    gather: flat(sdGatherGearsAt(s, frameT)).flatMap((g) => [g.who, g.h, g.k, g.spin, g.yaw]),
    beams: flat(sdBeamDraws(s, frameT)).flatMap((d) => [...d.a, ...d.b, ...d.f0, ...d.f1, d.w, d.alpha]),
  };
});
writeFileSync(new URL('remnant_rig.json', out), JSON.stringify(json));
const b = arenaBase(1.5, -2, 0.7, 1);
const fall = [0, 500, 1300, 2600, 3200, 4500, 6000].map((t) => ({
  t,
  dial: dialFallMatrix(b, { at: 1000 }, t, new Float64Array(16)) && flat(dialFallMatrix(b, { at: 1000 }, t, new Float64Array(16))),
  heart: heartFallMatrix(b, { at: 1000 }, t, new Float64Array(16)) && flat(heartFallMatrix(b, { at: 1000 }, t, new Float64Array(16))),
  hand: flat(dialHandMatrix(b, [t / 1000], new Float64Array(16))),
  gear: flat(gearMatrix(1, 2, 3, t / 300, new Float64Array(16), 0.4)),
  reach: beamReach(0, 0, t / 700, 34),
}));
writeFileSync(new URL('remnant_fall.json', out), JSON.stringify(fall));
