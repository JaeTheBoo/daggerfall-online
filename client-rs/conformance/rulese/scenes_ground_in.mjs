// scenes/gate/gateLanes.js createTheatreGateScans' groundIn against the Rust: the function read out of its source and
// run over a stand-in registry and scanner (the real scanner is dfo-events' own, pinned there) - a square's towns, its
// inside, the eight squares kept, the generations, the countryside and the land, and the idle warm's slices.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { GATE_LANES, gateLaneOf } from '../../../src/net/gate/gateLaw.js';
import { ruleseCases } from './cases.mjs';

const { add, write } = ruleseCases();
const src = readFileSync(fileURLToPath(new URL('../../../src/scenes/gate/gateLanes.js', import.meta.url)), 'utf8');
const fnSrc = (name) => {
  const i = src.indexOf(`function ${name}(`);
  let d = 0;
  for (let j = src.indexOf('{', src.indexOf(') {', i)); j < src.length; j++) {
    if (src[j] === '{') d++;
    else if (src[j] === '}' && --d === 0) return src.slice(i, j + 1);
  }
  throw new Error(name);
};
// eslint-disable-next-line no-new-func
const make = (name, ctx) => new Function('ctx', `with (ctx) { ${fnSrc(name)}; return ${name}; }`)(ctx);

// the stand-in world, the Rust test's own: a place every pixel whose (x * 7 + y * 13) % 11 is 0, standing on its own
// pixel unless (x + y) % 3 is 0; the Bay x < 0 and y < 0; a pixel's theatre ((x >> 2) + (y >> 2)) mod 12; lane 5 shut
const placeAt = (x, y) => (((x * 7 + y * 13) % 11) + 11) % 11 === 0 ? { name: `t${x}_${y}`, px: ((x + y) % 3 + 3) % 3 === 0 ? x + 1 : x, py: y, area: 0, kind: 0 } : null;
const theatreAt = (x, y) => ((((x >> 2) + (y >> 2)) % 12) + 12) % 12;
const PROBE = [];
for (let y = -2; y < 14; y += 3) for (let x = -2; x < 14; x += 3) PROBE.push([x, y]);
const log = [];
// the stand-in scanner: (towns % 3) + 1 units, `more` asked after each but the last; its scan the towns' names and its
// inside over the probe pixels
const scannerStub = ({ towns, inTheatre, theatre }) => {
  let done = 0;
  const cost = (towns.length % 3) + 1;
  return {
    step(more) {
      for (;;) {
        done++;
        log.push('unit');
        if (done >= cost) return { theatre, towns: towns.map((p) => p.name), inside: PROBE.map(([x, y]) => inTheatre(x, y)) };
        if (more && !more()) return null;
      }
    },
  };
};
const ctx = {
  theatreGateScanner: scannerStub, theatreGateAreas: () => [], findTheatreGateSite: () => null,
  gateLaneOf, GATE_LANES, BAY_THEATRE: 0, GATE_TOWN_MAX_PX: 3, inBay: (x, y) => x < 0 && y < 0, COUNTRY_SOURCE: 'country',
  theatreAt, areaAt: () => 0, SCAN_FORCED_SLICE_MS: 4, gateLaneOpen: () => true, console, _kept: null,
};
const createTheatreGateScans = make('createTheatreGateScans', ctx);

for (const idleOn of [false, true]) {
  const ops = [],
    outs = [];
  let gen = 1, land = 0, country = false, budget = 0;
  const queue = [];
  const places = { generation: () => gen, theatres: () => [], inTheatre: () => [], at: placeAt, sources: () => (country ? ['towns', 'country'] : ['towns']) };
  const idle = idleOn ? (fn) => queue.push(fn) : null;
  const S = createTheatreGateScans({ places, wet: () => false, land: () => land, open: (t) => t !== 5, idle, clock: () => 0 });
  const op = (o, f) => { log.length = 0; const r = f(); ops.push(o);
    outs.push([r ?? null, log.length, queue.length]);
  };
  const env = (g, l, c) => { gen = g; land = l; country = c; ops.push(['env', g, l, c]);
    outs.push(null);
  };
  const slice = (b) => op(['idle', b], () => { budget = b; const fn = queue.shift(); if (fn) fn({ didTimeout: false, timeRemaining: () => budget-- }); return null; });
  const ask = (x0, y0, side) => op(['groundIn', x0, y0, side], () => S.groundIn(x0, y0, side));
  ask(0, 0, 8);
  env(1, 0, true);
  ask(0, 0, 8);
  env(1, 2, true);
  ask(0, 0, 8);
  for (const b of [3, 5, 20, 40, 40, 200]) slice(b);
  ask(0, 0, 8);
  ask(-4, -4, 6);
  ask(4, 0, 8);
  for (const b of [10, 300]) slice(b);
  ask(-4, -4, 6);
  ask(4, 0, 8);
  for (let k = 0; k < 10; k++) {
    ask(k * 2, k, 4);
    slice(400);
    ask(k * 2, k, 4);
  }
  ask(0, 0, 8);
  slice(400);
  ask(0, 0, 8);
  env(2, 2, true);
  ask(18, 9, 4);
  slice(2);
  env(3, 2, true);
  slice(400);
  ask(18, 9, 4);
  slice(400);
  ask(18, 9, 4);
  add('scenario', [idleOn, ops], outs);
}
add('GATE_LANES', [], GATE_LANES);
console.log(`rulese scenes_ground_in: ${write('scenes_ground_in.json')} cases`);
