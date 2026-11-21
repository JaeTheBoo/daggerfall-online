// src/systems/dragon/dragonSite.js dragonSiteOf over a Bay scan and a theatre's square past the Bay, and
// createDragonSites' keeping and retry, against the Rust (crates/dfo-ruleso dragon_sites). Omens on the Bay, past it,
// and on cells across its edge.
const src = '../../../src/';
const { dragonSiteOf, createDragonSites } = await import(`${src}systems/dragon/dragonSite.js`);
const { dragonCellOf, DRAGON_CELL_PX } = await import(`${src}net/dragon/dragonLaw.js`);
const { worldPixelKey } = await import(`${src}world/worldWide/worldGrid.js`);
const { rulesoCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesoCases();
const rng = mulberry32(91);
const rint = (a, b) => a + Math.floor(rng() * (b - a + 1));
const inBay = (x, y) => x >= 0 && y >= 0 && x < 1000 && y < 500;

/** A Bay scan holding some pixels of the cell at (x0, y0) and some elsewhere; ids MapsFile's y * 1000 + x. */
function bayScan(x0, y0) {
  const byRegion = new Map(), townAt = {}, towns = [{ name: 'Daggerfall' }, { name: 'Wayrest' }, { name: '' }];
  for (const region of [17, 23]) {
    const ids = [];
    for (let i = rint(0, 6); i > 0; i--) {
      const x = rng() < 0.7 ? x0 + rint(0, DRAGON_CELL_PX - 1) : rint(0, 999), y = rng() < 0.7 ? y0 + rint(0, DRAGON_CELL_PX - 1) : rint(0, 499);
      if (!inBay(x, y)) continue;
      const id = y * 1000 + x;
      ids.push(id);
      if (rng() < 0.8) townAt[id] = rint(0, 3);
    }
    byRegion.set(region, ids);
  }
  return { byRegion, towns, townAt };
}
/** A theatre's square's ground: its pixels by world key, some with a town. */
function ground(x0, y0, side) {
  const byArea = new Map(), townOf = new Map(), towns = [{ name: 'Solitude' }, { name: 'Windhelm' }];
  for (const area of [70, 64]) {
    const keys = [];
    for (let i = rint(0, 5); i > 0; i--) {
      const k = worldPixelKey(x0 + rint(0, side - 1), y0 + rint(0, side - 1));
      keys.push(k);
      if (rng() < 0.6) townOf.set(k, rint(0, 2));
    }
    byArea.set(area, keys);
  }
  return { byArea, towns, townOf };
}
const bayJson = (s) => s && { byRegion: [...s.byRegion], towns: s.towns, townAt: s.townAt };
const groundJson = (g) => g && { theatre: 0, byArea: [...g.byArea], towns: g.towns, townOf: [...g.townOf] };

const omens = { bay: [], past: [], edge: [] };
for (let w = 1; omens.bay.length < 40 || omens.past.length < 40 || omens.edge.length < 15; w++) {
  const o = { w, s: (w * 2654435761) >>> 0 };
  const { cx, cy } = dragonCellOf(o), x0 = cx * DRAGON_CELL_PX, y0 = cy * DRAGON_CELL_PX, s = DRAGON_CELL_PX - 1;
  const on = [inBay(x0, y0), inBay(x0 + s, y0), inBay(x0, y0 + s), inBay(x0 + s, y0 + s)];
  const kind = on.every(Boolean) ? 'bay' : on.some(Boolean) ? 'edge' : 'past';
  if (omens[kind].length < 40) omens[kind].push(o);
  if (w > 2_000_000) break;
}
// an edge cell (half on the Bay) by hand as well, in case the seeds give few
for (const kind of Object.keys(omens)) {
  for (const o of omens[kind]) {
    const { cx, cy } = dragonCellOf(o), x0 = cx * DRAGON_CELL_PX, y0 = cy * DRAGON_CELL_PX;
    for (let v = 0; v < 3; v++) {
      const bay = rng() < 0.15 ? null : bayScan(x0, y0);
      const g = rng() < 0.15 ? null : ground(x0, y0, DRAGON_CELL_PX);
      let asked = null;
      const site = dragonSiteOf(o, { bayScan: () => bay, theatres: () => ({ groundIn: (a, b, c) => ((asked = [a, b, c]), g) }) });
      add('dragonSiteOf', [o, bayJson(bay), groundJson(g)], { site, asked });
    }
  }
}

// createDragonSites: a found site kept; a miss asked again after retryMs; a new watch asked at once. Each omen of the
// pool has its own Bay scan and square, answered while the step says its scan is whole.
for (let run = 0; run < 30; run++) {
  let now = 1000, bayOn = false, groundOn = false, pick = 0, asks = 0;
  const pool = [...omens.bay.slice(run, run + 2), ...omens.past.slice(run, run + 2), ...omens.edge.slice(run % 10, run % 10 + 1)];
  const scans = pool.map((o) => {
    const { cx, cy } = dragonCellOf(o), x0 = cx * DRAGON_CELL_PX, y0 = cy * DRAGON_CELL_PX;
    return { bay: bayScan(x0, y0), ground: ground(x0, y0, DRAGON_CELL_PX) };
  });
  const S = createDragonSites(
    { bayScan: () => (asks++, bayOn ? scans[pick].bay : null), theatres: () => ({ groundIn: () => (asks++, groundOn ? scans[pick].ground : null) }) },
    { now: () => now, retryMs: 5000 },
  );
  const steps = [], answers = [];
  for (let i = 0; i < 25; i++) {
    const op = { dt: [0, 1, 4999, 5000, 7000][rint(0, 4)], bayOn: rng() < 0.6, groundOn: rng() < 0.6, pick: rint(0, pool.length - 1) };
    now += op.dt; bayOn = op.bayOn; groundOn = op.groundOn; pick = op.pick;
    const before = asks;
    const got = S.of(pool[pick]);
    steps.push(op);
    answers.push({ got, asked: asks - before });
  }
  add('createDragonSites', [pool, scans.map((s) => ({ bay: bayJson(s.bay), ground: groundJson(s.ground) })), steps], answers);
}
console.log(`a_dragon: ${write('a_dragon.json')} cases`);
