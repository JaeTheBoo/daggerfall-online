// src/scenes/eventTheatres.js createEventTheatres and src/scenes/seasonHost.js laneSites (through the host's
// fissureClears), against the Rust (crates/dfo-ruleso event_theatres, lane_sites). The theatres are past the Bay: the
// season's fissures stand on world pixel keys of Skyrim's and Morrowind's districts.
import '../../../test/modsOff.js';
const src = '../../../src/';
const { createEventTheatres } = await import(`${src}scenes/eventTheatres.js`);
const { createSeasonHost } = await import(`${src}scenes/seasonHost.js`);
const { seasonStageAt } = await import(`${src}systems/pass/seasonWorld.js`);
const { passSeasonById } = await import(`${src}net/battlePassLaw.js`);
const { scanTheatreGate } = await import(`${src}systems/gate/theatreGateSite.js`);
const { districtOf, areaOfDistrict } = await import(`${src}world/worldWide/worldGrid.js`);
const { LOCATION_TYPES } = await import(`${src}formats/mapsFile.js`);
const { setArenaRoads, arenaRoadsVersion } = await import(`${src}world/arenaRoads.js`);
const { rulesoCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesoCases();
const rng = mulberry32(17);
const rint = (a, b) => a + Math.floor(rng() * (b - a + 1));

// ── createEventTheatres: scripted asks, idle moments and new stamps ──
for (let run = 0; run < 60; run++) {
  const idleOn = rng() < 0.7;
  const queue = [];
  const gen0 = rint(0, 2), land0 = rint(0, 2);
  let gen = gen0, land = land0, have = new Set([1, 3, 4, 8]);
  /** A scans object: `whole` whether it slices its walk (wholeScan), `fail` the theatres its scan throws for. */
  const mk = (id, whole) => {
    const o = {
      scanOf: (t) => { if (o.fail.has(t)) throw new Error('scan'); return have.has(t) ? `s${id}:${t}` : null; },
      fail: new Set(),
    };
    if (whole) o.wholeScan = (t) => { if (o.fail.has(t)) throw new Error('whole'); return have.has(t) && o.whole ? `s${id}:${t}` : null; };
    o.whole = true;
    return o;
  };
  const objs = [mk(0, rng() < 0.4), mk(1, rng() < 0.4)];
  let cur = 0;
  const T = createEventTheatres({ scans: () => (cur < 0 ? null : objs[cur]), generation: () => gen, land: () => land, idle: idleOn ? (fn) => queue.push(fn) : null });
  const steps = [], answers = [];
  for (let i = 0; i < 40; i++) {
    const r = rng();
    let op;
    if (r < 0.25) op = { op: 'scanOf', t: rint(-1, 9) };
    else if (r < 0.4) op = { op: 'ready', t: rint(0, 9) };
    else if (r < 0.55) op = { op: 'warmLanes' };
    else if (r < 0.75) op = { op: 'drain' };
    else if (r < 0.82) op = { op: 'stamp', gen: rint(0, 2), land: rint(0, 2) };
    else if (r < 0.87) op = { op: 'scans', cur: rint(-1, 1) };
    else if (r < 0.93) op = { op: 'have', t: rint(1, 8), on: rng() < 0.5 };
    else if (r < 0.97) op = { op: 'fail', t: rint(1, 8), on: rng() < 0.5 };
    else op = { op: 'whole', on: rng() < 0.5 };
    let got = null;
    try {
      if (op.op === 'scanOf') got = T.scanOf(op.t);
      else if (op.op === 'ready') got = T.ready(op.t);
      else if (op.op === 'warmLanes') got = T.warmLanes();
      else if (op.op === 'drain') { const fn = queue.shift(); if (fn) fn(); got = !!fn; }
      else if (op.op === 'stamp') { gen = op.gen; land = op.land; }
      else if (op.op === 'scans') cur = op.cur;
      else if (op.op === 'have') { if (op.on) have.add(op.t); else have.delete(op.t); }
      else if (op.op === 'fail') { for (const o of objs) if (op.on) o.fail.add(op.t); else o.fail.delete(op.t); }
      else for (const o of objs) o.whole = op.on;
    } catch { got = 'threw'; }
    steps.push(op);
    answers.push({ got, queued: queue.length });
  }
  add('eventTheatres', [idleOn, objs.map((o) => !!o.wholeScan), steps, gen0, land0], answers);
}

// ── laneSites through the season host's fissureClears ──
function theatreScan(t, ox, oy, n = 6, step = 30) {
  const areaAt = (x, y) => { const [cx, cy] = districtOf(x, y); return areaOfDistrict(t, cx, cy); };
  const towns = [];
  for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) towns.push({ name: `Town ${t}.${i}.${j}`, px: ox + i * step, py: oy + j * step, area: areaAt(ox + i * step, oy + j * step), type: LOCATION_TYPES.TownCity });
  const at = new Map(towns.map((p) => [`${p.px},${p.py}`, p]));
  return scanTheatreGate({ towns, placeAt: (x, y) => at.get(`${x},${y}`) ?? null, inTheatre: () => true, areaAt, wet: () => false, theatre: t });
}
const scanJson = (s) => ({ theatre: s.theatre, byArea: [...s.byArea].map(([a, l]) => [a, [...l]]), towns: s.towns, townOf: [...s.townOf] });
const S1 = passSeasonById('s1');
const SCANS = [theatreScan(3, 1440, -560), theatreScan(4, 2900, -100), theatreScan(3, 1500, -500, 5, 25)];
const realNow = Date.now;
add('laneScans', [SCANS.map(scanJson)], null);
for (let run = 0; run < 16; run++) {
  const w = { t: S1.stages[run % 3].fromMs + rint(0, 5) * 86_400_000 + 30 * 60_000, laidFrom: Infinity, build: 1, gen: 1, lanes: { 3: 0, 4: 1 } };
  Date.now = () => w.t;
  const host = createSeasonHost({
    renderer: null, state: { pixelTranslation: (px, py, out) => { out[0] = px * 1000; out[1] = 0; out[2] = py * 1000; return out; } },
    exteriorFoes: null, gateScanOf: () => null, warmGateScan: () => {}, surfaceAt: () => 0,
    player: { feetAt: () => null }, walkMode: true, playerSpawned: true, online: {}, collider: null, _sharedOffsetMs: 0, relayNowS: () => Math.floor(w.t / 1000),
    say() {}, chatNotice() {}, shake() {}, burst: () => true, struckAt: () => 1, take() {}, who: () => 'acct|char', storage: null, bindPass: false,
    maulApi: { claim: async () => ({ ok: false }) }, rid: () => '0000000000000001', wait: async () => {}, roads: null,
    audio: { buffers: new Map(), play3d() {} }, gamePaused: () => false, townTalk: { hudHidden: false },
    theatreScans: { scanOf: (lane) => (w.lanes[lane] === undefined ? null : SCANS[w.lanes[lane]]) },
    worldPlaces: { generation: () => w.gen }, landVersion: () => 1, idle: null,
    pastBayRoads: { landedIn: (x0) => x0 >= w.laidFrom, build: () => w.build },
  });
  const steps = [], answers = [];
  let last = '';
  for (let i = 0; i < 30; i++) {
    const r = rng();
    const op = { dt: [0, 1, 15, 16, 4000, 5000][rint(0, 5)] };
    if (r < 0.3) op.laidFrom = [Infinity, 1504, 1440, 2900, -Infinity][rint(0, 4)];
    else if (r < 0.38) op.build = rint(1, 3);
    else if (r < 0.43) op.roads = true;
    else if (r < 0.48) op.lanes = [{ 3: 0, 4: 1 }, { 3: 2 }, { 4: 1 }, {}][rint(0, 3)];
    else if (r < 0.52) op.gen = rint(1, 3);
    w.t += op.dt;
    if (op.laidFrom !== undefined) w.laidFrom = op.laidFrom;
    if (op.build !== undefined) w.build = op.build;
    if (op.roads) setArenaRoads(null);   // the roads' layer moves (world/arenaRoads.js arenaRoadsVersion)
    if (op.lanes) w.lanes = op.lanes;
    if (op.gen !== undefined) w.gen = op.gen;
    const at = seasonStageAt(w.t);
    const clears = host.fissureClears();
    steps.push({ ...op, laidFrom: op.laidFrom === undefined ? undefined : String(op.laidFrom), now: w.t, version: arenaRoadsVersion(), n: at?.n ?? null, stage: at?.stage ?? null });
    const list = clears.map((c) => [c.f, c.px, c.py, c.x, c.z]), was = JSON.stringify(list);
    answers.push(was === last ? 'same' : list);
    last = was;
  }
  host.destroyAll();
  add('laneSites', [steps], answers);
}
Date.now = realNow;
console.log(`b_lanes: ${write('b_lanes.json')} cases`);
