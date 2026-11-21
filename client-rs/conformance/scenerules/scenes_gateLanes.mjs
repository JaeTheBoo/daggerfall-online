// The gate lanes (gate/gate_lanes.rs): createTheatreGateScans read out of its source and run over a stand-in scanner
// (the real one is dfo-events' own, pinned there) - its caches, its generations, its idle warm - and createGateLanes'
// lanes and nearest gate over stand-in omens, past the Bay.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { gateLaneOf, GATE_LANES, GATE_LANE_SPAN } from '../../../src/net/gate/gateLaw.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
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

// the stand-in scanner: theatre t costs (t % 3) + 1 units, `more` asked after each but the last; ground unless t % 4 == 0
const log = [];
const scannerStub = ({ theatre }) => {
  let done = 0;
  return {
    step(more) {
      for (;;) {
        done++;
        log.push(['unit', theatre]);
        if (done >= (theatre % 3) + 1) return { theatre, areas: theatre % 4 === 0 ? [] : [theatre * 10] };
        if (more && !more()) return null;
      }
    },
  };
};
const ctx = {
  theatreGateScanner: scannerStub,
  theatreGateAreas: (s) => s.areas,
  findTheatreGateSite: (n, s) => ({ n, t: s.theatre }),
  gateLaneOf, GATE_LANES, BAY_THEATRE: 0, GATE_TOWN_MAX_PX: 4, inBay: () => false, COUNTRY_SOURCE: 'country',
  theatreAt: () => 0, areaAt: () => 0, SCAN_FORCED_SLICE_MS: 4, gateLaneOpen: () => true, console, _kept: null,
};
const createTheatreGateScans = make('createTheatreGateScans', ctx);

for (const idleOn of [false, true]) {
  const ops = [];
  let gen = 1, land = 1, theatres = [0, 3, 1, 4, 7, 12, 9], open = (t) => t !== 9, budget = 0;
  const queue = [];
  const places = { generation: () => gen, theatres: () => theatres, inTheatre: () => [], at: () => null, sources: () => [] };
  const idle = idleOn ? (fn) => queue.push(fn) : null;
  const S = createTheatreGateScans({ places, wet: () => false, land: () => land, open: (t) => open(t), idle, clock: () => 0 });
  const op = (o, f) => { log.length = 0; const r = f(); ops.push([o, [r === undefined ? null : r, [...log], queue.length]]); };
  const env = (g, l, ts) => { gen = g; land = l; if (ts) theatres = ts; ops.push([['env', g, l, theatres], null]); };
  const slice = (b) => op(['idle', b], () => { budget = b; const fn = queue.shift(); if (fn) fn({ didTimeout: false, timeRemaining: () => budget-- }); return null; });
  op(['theatres'], () => S.theatres());
  op(['theatres'], () => S.theatres());
  op(['siteOf', 2 * GATE_LANE_SPAN + 5], () => S.siteOf(2 * GATE_LANE_SPAN + 5));
  op(['siteOf', 7 * GATE_LANE_SPAN + 1], () => S.siteOf(7 * GATE_LANE_SPAN + 1));
  op(['siteOf', 42], () => S.siteOf(42));
  for (const b of [3, 4, 6, 3, 10, 50]) slice(b);
  op(['theatres'], () => S.theatres());
  op(['siteOf', 7 * GATE_LANE_SPAN + 1], () => S.siteOf(7 * GATE_LANE_SPAN + 1));
  op(['wholeScan', 9], () => S.wholeScan(9));
  op(['wholeScan', 3], () => S.wholeScan(3));
  op(['wholeScan', 5], () => S.wholeScan(5));
  env(2, 1);
  op(['wholeScan', 4], () => S.wholeScan(4));
  op(['theatres'], () => S.theatres());
  slice(100);
  op(['theatres'], () => S.theatres());
  env(2, 3, [1, 2, 4, 5]);
  op(['theatres'], () => S.theatres());
  slice(1);
  slice(100);
  op(['theatres'], () => S.theatres());
  op(['scanOf', 8], () => S.scanOf(8));
  c.add('scansScenario', [ops, idleOn], null);
}

// createGateLanes' lanes and nearest, over stand-in omens (each lane's current gate at a pixel, or none)
{
  const lanesSrc = fnSrc('createGateLanes');
  // eslint-disable-next-line no-new-func
  const createGateLanes = new Function('ctx', `with (ctx) { ${lanesSrc}; return createGateLanes; }`)({
    BAY_THEATRE: 0, gateLaneOf, gateLaneOpen: () => true,
    createGateOmen: ({ lane }) => ({ frame: () => null, current: () => ctx2.cur[lane] ?? null, mapMark: () => null, standing: () => ctx2.cur[lane] ?? null, sky: () => null, cageSite: () => null }),
  });
  const ctx2 = { cur: {} };
  for (const [ts, ok, here, cur] of [
    [null, true, null, { 0: { site: { px: 10, py: 10 } } }],
    [[3, 5], true, { x: 100, y: 100 }, { 0: { site: { px: 10, py: 10 } }, 3: { site: { px: 90, py: 95 } }, 5: { site: { px: 200, py: 200 } } }],
    [[3, 5], false, { x: 100, y: 100 }, { 0: { site: { px: 10, py: 10 } }, 3: { site: { px: 90, py: 95 } } }],
    [[3, 5], true, null, { 3: { site: { px: 90, py: 95 } }, 5: { site: { px: 9, py: 9 } } }],
    [[3, 5, 6], true, null, { 0: { site: { px: 1, py: 1 } }, 5: { site: { px: 9, py: 9 } } }],
    [[3, 5, 6], true, { x: 3000, y: 3000 }, { 0: { site: { px: 1, py: 1 } }, 5: { site: { px: 2999, py: 2990 } }, 6: { site: { px: 3001, py: 2991 } } }],
    [[3, 5], true, { x: 50, y: 50 }, { 0: { site: { px: NaN, py: 1 } }, 3: { site: { px: 49, py: 49 } } }],
    [[3, 5], true, { x: 50, y: 50 }, { 3: { site: {} }, 5: { site: { px: 49, py: 49 } } }],
    [[2, 9], true, { x: 50, y: 50 }, {}],
  ]) {
    ctx2.cur = cur;
    const L = createGateLanes({ omen: {}, bayGateSite: () => null, scans: ts ? { theatres: () => ts } : null, lanesOk: () => ok, here: () => here, open: (t) => t !== 6 });
    const lanes = L.lanes();
    const picks = lanes.map((l) => { const v = cur[l]; if (!v?.site) return null; const s = v.site; return [Number.isFinite(s.px) ? s.px : null, s.py ?? null]; });
    const near = L.standing();
    c.add('lanes', [ts, ok, here, picks], [lanes, near ? lanes.find((l) => cur[l] === near) : null]);
  }
}
console.log(`scenerules scenes_gateLanes: ${c.write('scenes_gateLanes.json')} cases`);
