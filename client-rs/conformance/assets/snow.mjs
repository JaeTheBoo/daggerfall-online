// Dynamic Snow (systems/snowfall.js, snowfallRuntime.js, snowfall/snowGroundLaw.js): the laws' answers and masks, and
// traces of SnowfallRuntime over a stub world (crates/dfo-terrain/tests/snow.rs builds the same world). Synthetic
// inputs only: the mod's surface masks are not in ARENA2, so three made masks stand in for them.
import { fnv } from './_util.mjs';
import {
  snowfallSettings,
  SnowpackState,
  resolveSnowDepth,
  contextOf,
  SnowCoverage,
  SNOW_MASK_BYTES,
  encodeStaticSnow,
  staticSnowMultiplier,
  snapToGrid,
  rasterizeTrack,
  scrollMask,
  snowContactRamp,
  fullSnowMask,
  PersistentTrackField,
  rasterizeCorpse,
  outsideWeight,
  rectWeight,
  pathEdgeDistance,
  roadCorners,
  predictRoadTile,
  BasicRoadsTerrain,
} from '../../../src/systems/snowfall.js';
import { SnowfallRuntime, snowUniforms } from '../../../src/systems/snowfallRuntime.js';
import { snowGroundHeight, snowGroundNormal, snowGlobalOf } from '../../../src/systems/snowfall/snowGroundLaw.js';
import { seasonValue, dateFromClassicMinutes } from '../../../src/systems/gameDate.js';

const f32 = Math.fround;
const F64 = (a) => new Float64Array(a.flat(2));
const SIZE = 819.2;

/** The made surface masks: every fifth record snow from edge to edge, the rest an arithmetic pattern. */
export function madeMasks() {
  return [0, 1, 2].map((a) => {
    const m = new Uint8Array(SNOW_MASK_BYTES);
    for (let i = 0; i < m.length; i++) {
      const r = i >> 12;
      m[i] = r % 5 === a ? 255 : ((i * 37 + r * 101 + a * 59) ^ ((i >> 6) * 13)) & 255;
    }
    return m;
  });
}

/** A settings read over [key, value] pairs (a missing key is undefined). */
const reader = (pairs) => {
  const m = new Map(pairs);
  return (k) => m.get(k);
};
const SETTINGS_ON = [
  ['Enabled', true],
  ['Snowpack.SettlementMinimumDepth', 0.2],
  ['Snowpack.SettlementMaximumDepth', 0.4],
  ['Snowpack.WildernessMinimumDepth', 0.4],
  ['Snowpack.WildernessMaximumDepth', 0.8],
  ['Snowpack.SnowfallDepthStep', 0.1],
  ['Snowpack.SnowfallDepthHours', 3],
  ['Snowpack.MeltDepthStep', 0.1],
  ['Snowpack.MeltDepthHours', 72],
  ['Context.SettlementBoundaryFeather', 8],
  ['Context.LocationLoaderMaximumDepth', 0.1],
  ['Context.LocationLoaderBoundaryFeather', 4],
  ['Basic Roads.Enabled', true],
  ['Basic Roads.PathMaximumDepth', 0.1],
  ['Basic Roads.PathFeather', 1],
  ['Basic Roads.BermsEnabled', true],
  ['Basic Roads.BermRise', 0.05],
  ['Basic Roads.BermWidth', 2],
  ['Surface.SnowRadius', 32],
  ['Surface.MeshResolution', 0],
  ['Surface.MaskResolution', 0],
  ['Surface.RecenterDistance', 6],
  ['Surface.MaxSnowSlope', 55],
  ['Visual.TextureWorldSize', 4],
  ['Visual.CompressionDarkening', 0.18],
  ['Visual.ImpressionStrength', 1],
  ['Visual.ImpressionShoulderWidth', 0.5],
  ['Player.TrackWidth', 0.7],
  ['Player.RemainingSnow', 0.18],
  ['Player.StampSpacing', 0.25],
  ['NPC Tracks.Enabled', true],
  ['NPC Tracks.TrackWidth', 0.55],
  ['NPC Tracks.RemainingSnow', 0.28],
  ['NPC Tracks.StampSpacing', 0.5],
  ['Refill.PassiveRefillHours', 12],
  ['Refill.SnowfallRefillHours', 1.5],
  ['Distance Prototype.Enabled', true],
  ['Distance Prototype.DistantTracks', true],
];
const SETTINGS_ODD = [
  ['Enabled', true],
  ['General.ActivationOverride', '1'],
  ['Snowpack.DebugSnowDepthOverride', 3],
  ['Snowpack.SettlementMinimumDepth', 'x'],
  ['Snowpack.WildernessMaximumDepth', 0.05],
  ['Surface.SnowRadius', 99],
  ['Surface.MeshResolution', 7],
  ['Surface.MaskResolution', -2],
  ['Basic Roads.PathFeather', 'NaN'],
  ['Visual.CompressionDarkening', 1.7],
  ['Player.StampSpacing', ' 0.3 '],
];
const KEYS = [
  'enabled', 'activationOverride', 'debugSnowDepthOverride', 'settlementMinimumDepth', 'settlementMaximumDepth',
  'wildernessMinimumDepth', 'wildernessMaximumDepth', 'snowfallDepthStep', 'snowfallDepthHours', 'meltDepthStep',
  'meltDepthHours', 'settlementBoundaryFeather', 'locationLoaderIntegration', 'locationLoaderMaximumDepth',
  'locationLoaderBoundaryFeather', 'basicRoadsIntegration', 'pathMaximumDepth', 'pathBoundaryFeather',
  'roadBermsEnabled', 'roadBermRise', 'roadBermWidth', 'snowRadius', 'meshResolution', 'maskResolution',
  'recenterDistance', 'maxSnowSlope', 'textureWorldSize', 'compressionDarkening', 'trackImpressionStrength',
  'impressionShoulderWidth', 'playerTrackWidth', 'playerRemainingSnow', 'playerStampSpacing', 'npcTracksEnabled',
  'npcTrackWidth', 'npcRemainingSnow', 'npcStampSpacing', 'passiveRefillHours', 'snowfallRefillHours',
  'streamedBlanketPrototype', 'distantTracksEnabled',
];
const settingsRow = (s) => KEYS.map((k) => (typeof s[k] === 'boolean' ? (s[k] ? 1 : 0) : s[k]));

// ---- the stub world: a 3 x 3 block of loaded pixels round (mx0, my0), the player's at the scene origin ----

/** A pixel's made TileMap: Basic Roads' own paint of a road and a track network over an arithmetic ground. */
export function madeTileMap(mx, my) {
  const t = new Uint8Array(16384);
  const rect = { xMin: 40, xMax: 56, yMin: 40, yMax: 56 };
  const roads = 0x11 | ((mx + my) & 0x44),
    paths = 0x28;
  const rc = roadCorners(roads, roads),
    pc = roadCorners(paths, paths);
  for (let y = 0; y < 128; y++)
    for (let x = 0; x < 128; x++) {
      const v = x * 31 + y * 17 + mx * 7 + my * 11;
      let tile = ((v % 46) << 2) | ((v >> 3) & 3);
      const r = predictRoadTile(x, y, roads, rc, 2, true, rect);
      const p = predictRoadTile(x, y, paths, pc, 3, false, rect);
      if (r >= 0) tile = r & 255;
      else if (p >= 0) tile = p & 255;
      t[y * 128 + x] = tile;
    }
  return { tiles: t, net: { roads, roadCorners: rc, paths, pathCorners: pc }, rect };
}

/** The made ground: a tilted plane with a saddle, in each pixel's frame (arithmetic only). */
const heightAt = (mx, my, lx, lz) => 20 + (mx & 7) + 0.02 * lx + 0.015 * lz + 0.00001 * lx * lz - 0.00002 * lx * lx;
function normalAt(mx, my, lx, lz, out) {
  const dx = 0.02 + 0.00001 * lz - 0.00004 * lx,
    dz = 0.015 + 0.00001 * lx;
  const l = Math.sqrt(dx * dx + 1 + dz * dz);
  out[0] = -dx / l;
  out[1] = 1 / l;
  out[2] = -dz / l;
  return out;
}

export function stubWorld(mx0, my0, beyond) {
  const tiles = new Map();
  for (let dy = -1; dy <= 1; dy++)
    for (let dx = -1; dx <= 1; dx++) {
      const mx = mx0 + dx,
        my = my0 + dy;
      const made = madeTileMap(mx, my);
      let roads = null;
      if (dx === 0 || dy === 0) {
        const authored = new Uint8Array(16384);
        for (let z = 44; z < 52; z++) for (let x = 44; x < 52; x++) authored[z * 128 + x] = 1;
        const net = beyond ? { ...made.net, kindAt: (x, z, tile) => ((tile >> 2) === 46 || (x + z) % 3 === 0 ? 1 : 2) } : made.net;
        roads = new BasicRoadsTerrain(mx, my, made.tiles, authored, net, made.rect);
      }
      tiles.set(`${mx},${my}`, {
        mapX: mx,
        mapY: my,
        size: SIZE,
        tileMap: made.tiles,
        winterArchive: [103, 303, 403][(((mx + my) % 3) + 3) % 3],
        origin: (out = [0, 0, 0]) => {
          out[0] = (mx - mx0) * SIZE;
          out[1] = 0;
          out[2] = (my0 - my) * SIZE;
          return out;
        },
        height: (lx, lz) => heightAt(mx, my, lx, lz),
        normal: (lx, lz, out = [0, 0, 0]) => normalAt(mx, my, lx, lz, out),
        roads,
        stamp: 0,
      });
    }
  const tileAt = (px, py) => tiles.get(`${px},${py}`) ?? null;
  const order = [];
  order.push(tileAt(mx0, my0));
  for (let dy = -1; dy <= 1; dy++) for (let dx = -1; dx <= 1; dx++) if (dx || dy) order.push(tileAt(mx0 + dx, my0 + dy));
  const town = { minX: mx0 * SIZE + 300, minZ: (499 - my0) * SIZE + 380, maxX: mx0 * SIZE + 520, maxZ: (499 - my0) * SIZE + 600 };
  return {
    terrainAt: (x, z) => tileAt(mx0 + Math.floor(x / SIZE), my0 - Math.floor(z / SIZE)),
    terrainsNear: () => order,
    terrainsIn: (minX, minZ, maxX, maxZ) => {
      const out = [];
      const y0 = 499 - Math.floor(maxZ / SIZE),
        y1 = 499 - Math.floor(minZ / SIZE);
      for (let py = y0; py <= y1; py++)
        for (let px = Math.floor(minX / SIZE); px <= Math.floor(maxX / SIZE); px++) {
          const t = tileAt(px, py);
          if (t) out.push(t);
        }
      return out;
    },
    toGlobal: (x, z) => snowGlobalOf(mx0, my0, 0, 0, SIZE, x, z, [0, 0]),
    settlements: (minX, minZ, maxX, maxZ) =>
      town.maxX < minX || town.minX > maxX || town.maxZ < minZ || town.minZ > maxZ ? [] : [{ ...town }],
  };
}

// ---- the runtime's trace ----

const hashTier = (rt) => {
  const L = rt.local,
    M = rt.mid,
    F = rt.far,
    B = rt.blanket;
  const overlays = [...B.overlays.values()]
    .filter((o) => o.ready)
    .map((o) => `${o.t.mapX},${o.t.mapY}:${fnv(o.pos)}${fnv(o.nrm)}${fnv(o.ctx)}${fnv(o.statics)}${fnv(F64([o.minY, o.maxY]))}`);
  return {
    local: [L.pos, L.nrm, L.dynamic, L.statics, L.context].map(fnv).join(''),
    localState: fnv(F64([L.center, L.dynCenter, L.statCenter, L.baseY, L.meshCursor, L.statCursor, L.pending.length])),
    mid: [M.pos, M.nrm, M.ctxA, M.ctxB, M.ctxC, M.heights, M.bnrm, M.statics, M.context, M.history].map(fnv).join(''),
    midState: fnv(F64([M.center, M.localCenter, M.baseY, M.meshCursor, M.staticCursor, M.completed, M.cancelled])),
    far: fnv(F.pixels),
    farState: fnv(F64([F.center, F.rebuilds, F.lastChanged])),
    overlays,
    tracks: rt.tracks.count,
  };
};
const uniformsOf = (u) => [
  ...u.origin, ...u.depths, ...u.limits, ...u.dynMap, ...u.dynTexel, ...u.statMap, ...(u.farMap ?? [-1, -1, -1, -1]),
  ...u.flags, ...u.radius, ...u.inner, ...u.outer, u.boundaryFade, u.darkening,
];

/** The frame script both sides run: frame i of a walk east-north-east over the pixel, a foe and a townsperson beside. */
export function frameOf(i, mx0, my0) {
  const x = 409.6 + 0.25 * i,
    z = 300 + 0.1 * i;
  const levitating = i >= 100 && i < 110;
  const player = { x, y: heightAt(mx0, my0, x, z), z, grounded: !levitating, swimming: false, levitating };
  return {
    now: i * 0.05,
    inside: i >= 200 && i < 205,
    player,
    rawPlayer: player,
    winter: true,
    desert: false,
    snowing: i >= 150 && i < 250,
    gameSeconds: 1e8 + i * 30,
    npcs: [
      { id: 7, x: x + 5, z: z - 3 + 0.05 * i, active: true, grounded: true, radius: 0.5, citizen: false },
      { id: 9, x: x - 8 + 0.1 * i, z: z + 6, active: i < 260, grounded: false, radius: 0, citizen: true },
    ],
  };
}
export const FRAMES = 300;
export const SNAP_EVERY = 25;

function trace(mx0, my0, beyond, masks) {
  const world = stubWorld(mx0, my0, beyond);
  const coverage = new SnowCoverage(masks);
  const settings = snowfallSettings(reader(SETTINGS_ON));
  const rt = new SnowfallRuntime({ world, coverage, settings, frameBudgetMs: Infinity, clock: () => 0 });
  const [gx, gz] = world.toGlobal(420, 310);
  const alive = { v: true };
  const corpse = { id: 3, x: gx, z: gz, alive: () => alive.v };
  const snaps = [];
  for (let i = 0; i < FRAMES; i++) {
    const f = { ...frameOf(i, mx0, my0), corpses: [corpse] };
    if (i === 120) {
      const [hx, hz] = world.toGlobal(f.player.x + 2, f.player.z + 1);
      rt.enemyDied({ id: 11, x: hx, z: hz, alive: () => true });
    }
    if (i === 180) alive.v = false;
    const v = rt.frame(f);
    if (i % SNAP_EVERY === SNAP_EVERY - 1) {
      const season = seasonValue(dateFromClassicMinutes(Math.floor(f.gameSeconds / 60)));
      snaps.push({
        i,
        visible: [v.local, v.mid, v.blanket, v.far].map(Number),
        ...hashTier(rt),
        uniforms: fnv(F64([uniformsOf(rt.depthUniforms()), uniformsOf(rt.localUniforms()), uniformsOf(rt.midUniforms()), rt.blanketRise()])),
        season,
        status: rt.status(f, { climate: 226, ambient: [0.25, 0.5, 0.125], surface: true, uploads: i }),
      });
    }
  }
  const save = rt.writeSaveData({});
  const rt2 = new SnowfallRuntime({ world, coverage, settings, frameBudgetMs: Infinity, clock: () => 0 });
  const ok = rt2.restoreSaveData(save, 1e8);
  const pack = fnv(F64([save.SnowpackFormatVersion, save.SettlementDepth, save.WildernessDepth, save.PhaseProgressSeconds, +save.PhaseWasSnowing]));
  return { snaps, save: { formatVersion: save.FormatVersion, cellCount: save.CellCount, packedCells: save.PackedCells, snowpack: pack, ok, count: rt2.tracks.count } };
}

// ---- the laws on their own ----

function laws(masks) {
  const out = {};
  out.settingsOn = SETTINGS_ON;
  out.settingsOdd = SETTINGS_ODD;
  out.settings = [snowfallSettings(reader([])), snowfallSettings(reader(SETTINGS_ON)), snowfallSettings(reader(SETTINGS_ODD))].map((s) => fnv(F64(settingsRow(s))));
  const s = snowfallSettings(reader(SETTINGS_ON));
  // the snowpack over a season's turns, a snowfall and a thaw
  const sp = new SnowpackState();
  sp.configure(s, false);
  sp.resetClock(0);
  const pack = [];
  for (let i = 0; i < 400; i++) {
    const changed = sp.advance(i * 900, i % 150 < 120, i % 97 === 0, i % 40 < 18);
    pack.push([+changed, sp.settlementDepth, sp.wildernessDepth, sp.phaseProgressSeconds]);
  }
  out.snowpack = fnv(new Float64Array(pack.flat()));
  const rec = {};
  sp.write(rec);
  out.snowpackRecord = fnv(F64([rec.SnowpackFormatVersion, rec.SettlementDepth, rec.WildernessDepth, rec.PhaseProgressSeconds, +rec.PhaseWasSnowing]));
  // the depth law over a context grid
  const depths = [];
  for (let r = 0; r < 256; r += 15)
    for (let g = 0; g < 256; g += 51)
      for (let b = 0; b < 256; b += 85)
        for (let a = 0; a < 256; a += 85) depths.push(resolveSnowDepth(contextOf(r, g, b, a), f32(0.6), f32(0.3), f32(0.15), s));
  out.depths = fnv(new Float64Array(depths));
  // the coverage
  const cov = new SnowCoverage(masks);
  const samples = [],
    roads = [];
  for (const archive of [103, 303, 403, 302])
    for (let tile = 0; tile < 256; tile += 3)
      for (let k = 0; k < 9; k++) {
        const u = f32(k * 0.117 + 0.01),
          v = f32(1 - k * 0.093);
        samples.push(cov.sample(archive, tile, u, v) ?? -1);
        roads.push(cov.roadDistance(archive, tile, u, v));
      }
  out.coverage = fnv(new Float64Array(samples));
  out.roadDistance = fnv(new Float64Array(roads));
  out.full = [103, 303, 403].map((a) => fnv(cov.fullByTile(a)));
  // the static snow
  const stat = new Uint8Array(4 * 200),
    mult = [];
  for (let i = 0; i < 200; i++) {
    const m = staticSnowMultiplier(f32(i / 199), i * 0.45, 55);
    mult.push(m);
    encodeStaticSnow(m, f32((i * 7) % 200 / 199), stat, i * 4);
  }
  out.statics = fnv(stat);
  out.multipliers = fnv(new Float64Array(mult));
  out.snaps = fnv(F64([snapToGrid(13.37, -7.21, 0.5, 0.1, -0.2), snapToGrid(-1000.26, 2000.74, 10, 3, 4)]));
  // the track masks
  const res = 128;
  const m = fullSnowMask(res);
  const tr = [];
  for (let k = 0; k < 40; k++) {
    tr.push(
      rasterizeTrack(m, res, -32, -32, 0.5, 0.35, ((k * 7) % 21) - 10, ((k * 11) % 21) - 10, 15 - k * 0.6, -12 + k * 0.5, f32(0.7), f32(0.18 + k * 0.01)),
    );
  }
  out.trackChanged = tr;
  out.trackMask = fnv(m);
  const scratch = fullSnowMask(res);
  const scrolled = scrollMask(m, scratch, res, 7, -5);
  out.scrolled = scrolled ? fnv(scrolled) : null;
  const ramp = Uint8Array.from(m);
  snowContactRamp(ramp, res, res, 2.5);
  out.ramp = fnv(ramp);
  const cm = fullSnowMask(res);
  out.corpse = [rasterizeCorpse(cm, res, 3.3, -4.1, 1.5, 0.4), rasterizeCorpse(cm, res, 3.3, -4.1, 1.5, 0.9)];
  out.corpseMask = fnv(cm);
  // the persistent field: stamped, laid on a mask, refilled, saved and read back
  const toGlobal = (x, z) => [x + 100000.25, z + 350000.5];
  const field = new PersistentTrackField(toGlobal);
  for (let k = 0; k < 300; k++) {
    const x = ((k * 13) % 40) * 0.37 - 7,
      z = ((k * 17) % 50) * 0.29 - 7;
    field.stampSegment(x, z, x + 0.9 - (k % 3) * 0.6, z + 0.4, f32(0.7), f32(0.2 + (k % 5) * 0.1));
  }
  const fm = fullSnowMask(256);
  out.fieldCount = field.count;
  out.fieldApplied = field.applyToMask(fm, 256, 1.5, -2.25, 128);
  out.fieldMask = fnv(fm);
  field.refill(9);
  out.fieldAfterRefill = field.count;
  const rec2 = {};
  field.writeSaveData(rec2);
  out.fieldRecord = rec2;
  const back = new PersistentTrackField(toGlobal);
  out.fieldRestored = back.restoreSaveData(rec2);
  const fm2 = fullSnowMask(256);
  back.applyToMask(fm2, 256, 1.5, -2.25, 128);
  out.fieldRestoredMask = fnv(fm2);
  // context weights and roads
  const w = [];
  for (let k = -20; k < 60; k++) w.push(outsideWeight(k * 0.25, 8), outsideWeight(k * 0.25, 0));
  const rects = [{ minX: 0, minZ: 0, maxX: 10, maxZ: 20 }, { minX: 15, minZ: -5, maxX: 25, maxZ: 5 }];
  for (let x = -12; x < 40; x += 1.5) for (let z = -12; z < 30; z += 1.5) w.push(rectWeight(rects, x, z, 6));
  out.weights = fnv(new Uint8Array(w));
  const pe = [];
  for (let tile = 0; tile < 256; tile += 5) for (let k = 0; k < 11; k++) pe.push(pathEdgeDistance(tile, f32(k / 10), f32(1 - k / 13)));
  out.pathEdge = fnv(new Float64Array(pe));
  const preds = [];
  for (const [flags, ground, road] of [[0xff, 2, true], [0x55, 3, false], [0x0a, 0, true], [0xa0, 1, false]]) {
    const corners = roadCorners(flags, flags ^ 0x41);
    const p = new Int32Array(16384);
    for (let y = 0; y < 128; y++) for (let x = 0; x < 128; x++) p[y * 128 + x] = predictRoadTile(x, y, flags, corners, ground, road, { xMin: 50, xMax: 70, yMin: 60, yMax: 80 });
    preds.push(fnv(p));
  }
  out.predict = preds;
  for (const [key, mx, my, beyond] of [['roadsBay', 100, 200, false], ['roadsBeyond', 1300, -40, true]]) {
    const world = stubWorld(mx, my, beyond);
    const r = world.terrainAt(10, 10).roads;
    const sp2 = [];
    for (let k = 0; k < 400; k++) {
      const x = 20 + k * 0.23,
        z = 30 + ((k * 37) % 70) * 0.9;
      sp2.push(r.samplePath(x, z, 6.4, 1), r.sampleBerm(x, z, 6.4, 2, 303, cov));
    }
    out[key] = { kinds: fnv(r.kinds), roads: r.roadTiles, paths: r.pathTiles, samples: fnv(new Uint8Array(sp2)) };
  }
  // the ground law
  const samples129 = new Float32Array(129 * 129);
  for (let x = 0; x < 129; x++) for (let z = 0; z < 129; z++) samples129[x * 129 + z] = f32(0.1 + 0.001 * x + 0.0005 * z + 0.00001 * x * z);
  const normals = new Float32Array(129 * 129 * 3);
  for (let i = 0; i < 129 * 129; i++) {
    normals[i * 3] = f32(0.1 + (i % 7) * 0.01);
    normals[i * 3 + 1] = 0.9;
    normals[i * 3 + 2] = f32(-0.05 + (i % 11) * 0.005);
  }
  const g = [];
  for (const stride of [1, 2, 4]) {
    const n = (128 / stride + 1) ** 2;
    const bed = new Float32Array(n).map((_, i) => f32((i % 13) * 0.07));
    const p = { samples: samples129, _stride: stride, groundNormals: normals, _bed: stride === 2 ? { depths: bed } : null, deepWaters: null };
    for (let k = 0; k < 60; k++) {
      const lx = k * 13.7 - 5,
        lz = 819 - k * 11.3;
      g.push(snowGroundHeight(p, true, lx, lz), ...snowGroundNormal(p, lx, lz, [0, 0, 0]));
    }
  }
  out.ground = fnv(new Float64Array(g));
  return out;
}

export default function () {
  const masks = madeMasks();
  return {
    masks: masks.map(fnv),
    laws: laws(masks),
    bay: trace(100, 200, false, masks),
    beyond: trace(1300, -40, true, masks),
  };
}
