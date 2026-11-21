// The render track's flag-backs against the Rust (crates/dfo-rulesj town_walk_host, warden_town, spawn_stand,
// boot_start, atlas): src/scenes/townWalkHost.js townPace and paceAt, src/scenes/wagon/wagonWardenHost.js wardenTownIn,
// src/scenes/spawnStandHost.js spawnPastBayAt (through _locationToBuild past the Bay), src/scenes/bootStartHost.js
// farPixelOf and src/world/atlas/atlas.js createAtlas and fillAtlas. The hosts run on stub hosts: only their rule reads.
import { createTownWalk, paceAt } from '../../../src/scenes/townWalkHost.js';
import { wardenTownIn } from '../../../src/scenes/wagon/wagonWardenHost.js';
import { createSpawnStand } from '../../../src/scenes/spawnStandHost.js';
import { farPixelOf } from '../../../src/scenes/bootStartHost.js';
import { createAtlas, fillAtlas, PART_KINDS, ATLAS_VERSION, blockKindOf } from '../../../src/world/atlas/atlas.js';
import { rulesjCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesjCases();
const rng = mulberry32(53);

// ── townWalkHost: townPace on a town's grid ──
function town(seed, W, H, walled) {
  const r = mulberry32(seed);
  const w = new Array(W * H).fill(0).map(() => [15, 15, 12, 4][Math.floor(r() * 4)]);
  for (let k = 0; k < (W * H) / 30; k++) {
    const x0 = Math.floor(r() * W), y0 = Math.floor(r() * H), bw = 1 + Math.floor(r() * 4), bh = 1 + Math.floor(r() * 4);
    for (let y = y0; y < Math.min(H, y0 + bh); y++) for (let x = x0; x < Math.min(W, x0 + bw); x++) w[y * W + x] = 0;
  }
  if (walled) {
    const m = 3;
    for (let x = m; x < W - m; x++) w[m * W + x] = w[(H - 1 - m) * W + x] = 0;
    for (let y = m; y < H - m; y++) w[y * W + m] = w[y * W + W - 1 - m] = 0;
  }
  return { W, H, w };
}
const grids = [town(1, 12, 10, false), town(2, 30, 30, true), town(3, 40, 24, true), town(6, 20, 20, true)];
add('grids', [grids.map((g) => ({ width: g.W, height: g.H, weights: g.w }))], null);
for (const k of [[200, 300], [1200, -40]]) add('paceAt', k, paceAt(...k));
const BX = 100 * 32768, BZ = 200 * 32768;
grids.forEach((g, gi) => {
  const nav = {
    width: g.W, height: g.H, weightAt: (x, y) => g.w[y * g.W + x],
    worldToNav: (x, z) => [Math.floor(x / 1.6), Math.floor(z / 1.6)],
    inBounds: (x, y) => x >= 0 && y >= 0 && x < g.W && y < g.H,
  };
  for (const gated of [false, true]) {
    for (let i = 0; i < 40; i++) {
      const cx = Math.floor(rng() * (g.W + 4)) - 2, cy = Math.floor(rng() * (g.H + 4)) - 2;
      const n = { x: BX + (cx + 0.5) * 1.6, z: BZ + (cy + 0.5) * 1.6 };
      const px = Math.floor(n.x / 32768), py = 499 - Math.floor(n.z / 32768);
      const built = new Map([[`${px},${py}`, { population: { nav }, locOrigin: [0, 0, 0], cityGates: gated ? [{}] : [] }]]);
      const tw = createTownWalk({ built, state: { pixelTranslation: () => [0, 0, 0], localFromWorld: (x, z) => [x - BX, z - BZ] } });
      add('townPace', [gi, cx, cy, gated, paceAt(px, py)], tw.townPace(n));
    }
  }
});

// ── wagonWardenHost: wardenTownIn ──
{
  const size = 819.2;
  const built = [
    { px: 10, py: 20 },
    { px: 11, py: 20, wardenTown: 77, locOrigin: [100, 0, 200], population: { nav: { width: 64, height: 128 } } },
    { px: 12, py: 20, wardenTown: null, locOrigin: [0, 0, 0], population: { nav: { width: 64, height: 64 } } },
    { px: 13, py: 20, wardenTown: 0, locOrigin: [10, 0, 10], population: { nav: { width: 300, height: 300 } } },
    { px: 13, py: 20, wardenTown: 9, locOrigin: [0, 0, 0], population: { nav: { width: 500, height: 500 } } },
    { px: 14, py: 21, wardenTown: 5, population: { nav: { width: 64, height: 64 } } },
    { px: -3, py: 600, wardenTown: 8, locOrigin: [0, 0, 0], population: { nav: { width: 512, height: 512 } } },
  ];
  const translate = (px, py) => [px * size - 5000, 3, py * size - 9000];
  add('wardenBuilt', [built.map((p) => ({ px: p.px, py: p.py, town: p.wardenTown ?? null, origin: p.locOrigin ?? null, nav: p.population?.nav ?? null })), size], null);
  for (let i = 0; i < 160; i++) {
    const b = built[Math.floor(rng() * built.length)], t = translate(b.px, b.py);
    const x = t[0] + rng() * (size + 400) - 200, z = t[2] + rng() * (size + 400) - 200;
    const w = wardenTownIn(built, translate, size, x, z);
    add('wardenTownIn', [x, z], w === undefined ? 'undefined' : w === null ? null : { town: w.town, local: w.local, scene: w.toScene(1.5, -2) });
  }
}

// ── spawnStandHost: spawnPastBayAt ──
{
  const rows = [];
  for (const spawned of [false, true]) for (const wildHall of [false, true]) for (const inside of [false, true]) for (const expired of [false, true]) for (const net of [false, true]) {
    const key = '1200,40';
    const loc = spawned || wildHall ? { spawned, wildHall } : null;
    const index = new Map(loc ? [[key, loc]] : []);
    const forgot = [];
    const host = {
      _arenaTemplates: {}, _capitalBase: null, _countryTemplates: null, _insideSpawn: () => inside, _spawnGround: () => true,
      _spawnLedger: { expired: () => expired, forget: (k) => forgot.push(k) }, _spawnSalt: 1, etherSea: false, locationIndex: index,
      maps: {}, params: new URLSearchParams(''), terrainGen: { roads: () => (net ? {} : null) }, zoneHalls: {},
      capitalLocationAt: () => null, arenaLocationAt: () => null, countryLocationAt: () => null, lairLocationAt: () => null,
      _spawnClock: () => 0, _locIndexGen: 0,
    };
    const ret = createSpawnStand(host)._locationToBuild(1200, 40);
    rows.push([[spawned, wildHall, inside, expired, net], { kept: ret === loc && ret !== null, dropped: !index.has(key) && !!loc, gen: host._locIndexGen, forgot: forgot.length }]);
  }
  for (const [a, r] of rows) add('spawnPastBay', a, r);
}

// ── bootStartHost: farPixelOf ──
{
  const places = [
    { mapId: 11, px: 300, py: 200, name: 'Daggerfall', region: 17 },
    { mapId: 12, px: 1300, py: -20, name: 'Ald Ruhn', region: 61 },
    { mapId: 13, px: 1500, py: 40, name: 'Ald Ruhn', region: 61 },
    { mapId: 14, px: 1400, py: 40, name: 'Shadowkey', region: 61 },
    { mapId: 15, px: 900, py: 100, name: 'Shadowkey', region: 61 },
    { mapId: 16, px: -50, py: 700, name: 'Riften', region: 50 },
  ];
  const wp = {
    byMapId: (id) => places.find((p) => p.mapId === id) ?? null,
    at: (x, y) => places.find((p) => p.px === x && p.py === y) ?? null,
    all: () => places,
  };
  add('farPlaces', [places], null);
  for (const far of [
    { id: 11, region: 'x', loc: 'y' }, { id: 12, region: '', loc: '' }, { id: 99, region: 'Cybiades', loc: 'Ald Ruhn' },
    { id: null, region: 'Cybiades', loc: 'Ald Ruhn' }, { id: null, region: 'Cybiades', loc: 'Shadowkey' },
    { id: null, region: 'Satakalaam', loc: 'Riften' }, { id: null, region: 'Satakalaam', loc: 'Nowhere' }, { id: 0, region: 'Daggerfall', loc: 'Daggerfall' },
  ]) add('farPixelOf', [far.id, far.region, far.loc], farPixelOf(far, wp));
  add('farPixelOf', [null, 'Cybiades', 'Ald Ruhn', 'none'], farPixelOf({ id: null, region: 'Cybiades', loc: 'Ald Ruhn' }, null));
}

// ── atlas.js ──
{
  add('atlasConsts', [], { version: ATLAS_VERSION, kinds: PART_KINDS, kinds2: ['A.RMB', 'b.rdb', 'c.rmbx', 'D', 'X.Rdb'].map(blockKindOf) });
  const alias = { 'OLD.RMB': 'NEW.RMB', 'GONE.RMB': '', 'NULL.RDB': null, 'MISC': 'MISC' };
  const resolveBlock = (n) => (n in alias ? alias[n] : n);
  const places = [];
  const locs = [];
  for (let i = 0; i < 14; i++) {
    const place = { mapId: 1000 + (i % 11) * 7, name: `P${i}`, region: [3, 17, 61, 3, 70][i % 5], px: 10 * i - 30, py: 600 - i, kind: i % 3 };
    const names = ['A.RMB', 'B.RMB', 'OLD.RMB', 'GONE.RMB', 'NEW.RMB', 'MISC', '', 'C.RMB'];
    const dn = ['X.RDB', 'Y.RDB', 'NULL.RDB', 'MISC', 'Z.RDB'];
    const loc = i % 6 === 5 ? null : {
      exterior: i % 4 === 3 ? {} : {
        exteriorData: { width: 1 + (i % 3) + 0.7, height: 2, blockNames: Array.from({ length: (i % 4) + 1 }, (_, k) => names[(i + k * 3) % names.length]) },
        buildings: Array.from({ length: i % 5 }, (_, k) => (k === 2 ? null : { buildingType: (k * 37 + i) % 300, factionId: k * 9000 + i, quality: k === 1 ? undefined : k * 5 })),
        recordElement: { doors: Array.from({ length: i % 3 }, (_, k) => (k === 1 ? {} : { buildingDataIndex: k + i * 5000 })) },
      },
      hasDungeon: i % 2 === 0,
      dungeon: { blocks: Array.from({ length: i % 4 }, (_, k) => ({ blockName: dn[(i + k) % dn.length], x: k * 40000 - 3, z: -k * 2, isStartingBlock: k === 1 })) },
    };
    places.push(place);
    locs.push(loc);
  }
  const atlas = createAtlas({ resolveBlock });
  const located = new Map(places.map((p, i) => [p, locs[i]]));
  add('atlasFill', [places, locs], fillAtlas(atlas, places, (p) => located.get(p)));
  const dump = {};
  for (const k of PART_KINDS) dump[k] = [...atlas.parts(k)];
  add('atlasParts', [], dump);
  add('atlasWords', [], atlas.words());
  add('atlasProblems', [], atlas.problems());
  add('atlasCounts', [], atlas.counts());
  for (const r of [3, 17, 61, 70, 5]) add('atlasRegion', [r], atlas.inRegion(r).map((b) => b.id));
  for (const id of [1000, 1007, 1014, 1070, 4, -1]) add('atlasPlace', [id], atlas.place(id)?.id ?? null);
  for (const n of ['A.RMB', 'OLD.RMB', 'NEW.RMB', 'MISC', 'GONE.RMB', 'X.RDB', 'Q.RMB']) add('atlasUsersOf', [n], atlas.usersOf(n));
  add('atlasUnused', [['A.RMB', 'Q.RMB', 'X.RDB', 'W.RDB', 'NEW.RMB', 'MISC'], 'rmb'], atlas.unused(['A.RMB', 'Q.RMB', 'X.RDB', 'W.RDB', 'NEW.RMB', 'MISC'], 'rmb'));
  add('atlasUnused', [['A.RMB', 'Q.RMB', 'X.RDB', 'W.RDB'], 'rdb'], atlas.unused(['A.RMB', 'Q.RMB', 'X.RDB', 'W.RDB'], 'rdb'));
  let thrown = null;
  try { [...atlas.parts('nope')]; } catch (e) { thrown = e.message; }
  add('atlasBadKind', ['nope'], thrown);
}

console.log(`dfo-rulesj c_flagbacks: ${write('c_flagbacks.json')} cases`);
