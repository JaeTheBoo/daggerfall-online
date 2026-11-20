// The drawn systems outside the scenes against the JS: src/systems/lightning.js, heatHaze.js, gatherBlow.js,
// frameClock.js, horse/mountFx.js, renderScale.js, seasonsIliacBay.js, veinCrack.js and uiPack.js. Reads no game
// data. Read by crates/dfo-hosts/tests/drawsys.rs and crates/dfo-ui/tests/ui_pack.rs.
import { fnv } from './_util.mjs';

const L = await import('../../../src/systems/lightning.js');
const H = await import('../../../src/systems/heatHaze.js');
const G = await import('../../../src/systems/gatherBlow.js');
const FC = await import('../../../src/systems/frameClock.js');
const M = await import('../../../src/systems/horse/mountFx.js');
const RS = await import('../../../src/systems/renderScale.js');
const S = await import('../../../src/systems/seasonsIliacBay.js');
const V = await import('../../../src/systems/veinCrack.js');
const U = await import('../../../src/systems/uiPack.js');
const SA = await import('../../../src/systems/seasonsIliacBayAssets.js');

function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const f32hash = (a) => fnv(new Float32Array(a));

function lightning() {
  const strikes = [];
  for (let seed = 0; seed < 40; seed++) {
    const s = L.strikeOf(seed * 7919 + 3, seed % 5 === 0 ? 'cg' : undefined);
    strikes.push({ seed: seed * 7919 + 3, force: seed % 5 === 0 ? 'cg' : null, kind: s.kind, strokes: s.strokes, flicker: [0, 0.01, 0.05, 0.1, 0.3, 0.7, 0.99].map((a) => L.flickerAt(s, a)) });
  }
  const paths = [];
  for (const [seed, top, g] of [
    [1, [0, 500, 0], 0],
    [77, [120, 800, -40], 12],
    [0xdeadbeef, [5, 60, 5], 30],
    [12345, [-300, 3000, 900], -50],
  ]) {
    const p = L.boltPath(seed, top, g);
    paths.push({ seed, top, ground: g, n: p.length, hash: f32hash(p), last: [...p.slice(0, 7)] });
  }
  const local = [3, 99, 4000000000, 17].flatMap((seed) => [false, true].map((far) => ({ seed, far, ...L.localStrike(seed, far ? 'roll' : 'thunder') })));
  const columns = [[[0, 10, 0], 3000, 40, 500, 1.7], [[100, 5, 100], -20000, 15000, 500, 1.7]].map(([eye, x, z, b, h]) => ({ eye, x, z, base: b, h, out: L.strikeColumn(eye, x, z, b, h) }));
  // the storm lights, frame by frame
  const lights = L.createStormLights();
  const frames = [];
  const script = [
    { seconds: 10, eye: [0, 2, 0], distant: [{ x: 900, z: 300, seed: 5, kind: 'cg', strength: 0.8 }], player: { strikes: 0, lastClipClass: 'thunder' }, shown: true },
    { seconds: 10.02, eye: [0, 2, 0], distant: [], player: { strikes: 1, lastClipClass: 'thunder' }, shown: true },
    { seconds: 10.05, eye: [1, 2, 0], distant: [{ x: -2000, z: 100, seed: 9, strength: 1, color: [1, 0.2, 0.1], flashColor: [1, 0, 0] }], player: { strikes: 2, lastClipClass: 'roll' }, shown: true },
    { seconds: 10.2, eye: [1, 2, 0], distant: [], player: { strikes: 3, lastClipClass: 'roll' }, shown: false },
    { seconds: 10.5, eye: [1, 2, 0], distant: [], player: null, shown: true, test: 800 },
    { seconds: 10.51, eye: [1, 2, 0], distant: [], player: null, shown: true, test: 800 },
    { seconds: 11.3, eye: [1, 2, 0], distant: [], player: { strikes: 4, lastClipClass: 'short' }, shown: true },
    { seconds: 11.31, eye: [1, 2, 0], distant: [], player: { strikes: 5, lastClipClass: 'short' }, shown: true },
  ];
  for (const fr of script) {
    const out = lights.frame({ ...fr, eyeHeight: 1.7 });
    frames.push({
      in: fr,
      bolts: out.bolts.map((b) => ({ n: b.segs.length, hash: f32hash(b.segs), bright: b.bright, color: b.color ?? null })),
      flash: out.flash,
    });
  }
  return { strikes, paths, local, columns, frames };
}

function haze() {
  const day = [0, 360, 361, 375, 389.9, 390, 600, 1050, 1065, 1079.5, 1080, 1440].map((m) => ({ m, s: H.daylightStrength(m), day: H.isDayMinute(m) }));
  const rules = [];
  for (const ext of [true, false])
    for (const c of [224, 225, 229, 230])
      for (const w of ['sunny', 'cloudy', 'rain'])
        for (const sub of [false, true]) rules.push({ ext, c, w, sub, ok: H.meetsRules(ext, c, true, w, sub) });
  const h = H.createHeatHaze();
  const settings = { ...H.heatHazeSettings(() => undefined), enabled: true, intensity: 1.5, distance: 400.4, ringHeight: 1006, noiseScale: 4.5, animationSpeed: 4, allowSubtropical: false };
  const trace = [];
  const frames = [
    { dt: 0.016, time: 0.016, exterior: true, climate: 224, weather: 'sunny', minuteOfDay: 700, foot: [1, 2, 3], grounded: true },
    { dt: 0.1, time: 0.1, exterior: true, climate: 224, weather: 'sunny', minuteOfDay: 700, foot: [1, 5, 3], grounded: false },
    { dt: 2, time: 0, exterior: true, climate: 224, weather: 'cloudy', minuteOfDay: 370, foot: [2, 5, 3], grounded: true },
    { dt: 30, time: 1, exterior: true, climate: 224, weather: 'sunny', minuteOfDay: 900, foot: [2, 5, 3], grounded: true },
    { dt: 0.016, time: 0.016, exterior: false, climate: 224, weather: 'sunny', minuteOfDay: 900, foot: [2, 5, 3], grounded: true },
    { dt: 0.5, time: 0.5, exterior: true, climate: 229, weather: 'sunny', minuteOfDay: 900, foot: [2, 5, 3], grounded: true, sub: true },
  ];
  for (const fr of frames) {
    const s = { ...settings, allowSubtropical: !!fr.sub };
    trace.push({ in: fr, out: h.tick({ ...fr, settings: s }) });
  }
  return { noise: fnv(H.hazeNoise()), day, rules, settings, trace };
}

function gather() {
  const feel = [];
  for (const kind of ['chop', 'mine', 'fish'])
    for (const clean of [false, true]) feel.push({ kind, clean, row: G.GATHER_BLOW_FEEL[kind]?.[clean ? 'clean' : 'plain'] ?? null });
  const sheds = [];
  const slope = (x, z) => 0.6 * x - 0.2 * z;
  for (const [seed, at, eye, n, floor, ground] of [
    [1, [0, 1, 0], [0, 1.7, 3], 3, 0, null],
    [2, [5, 2, 5], [5.000001, 1.7, 5], 7, 1.2, null],
    [3, [0, 1, 0], [2, 1.7, -1], 5, 0, 'slope'],
    [4, [0, -1, 0], [2, 1.7, 0], 4, 0, 'slope'],
  ]) {
    const chunks = G.shedChunks(at, eye, n, rng(seed), floor, ground ? slope : null);
    const steps = chunks.map((c0) => {
      const c = { ...c0, p: [...c0.p], v: [...c0.v] };
      const tr = [];
      for (const dt of [0.016, 0.05, 0.3, 0, 0.4, 1, 0.2, 0.5]) {
        const alive = G.stepChunk(c, dt);
        tr.push({ alive, p: [...c.p], t: c.t, rest: c.rest, sink: G.chunkSink(c, 0.1) });
      }
      return tr;
    });
    sheds.push({ seed, at, eye, n, floor, ground, chunks, steps });
  }
  const boxes = [[[0, 1, 0], 0, 0.1, 0], [[3, 5, 1], 1, 0.2, 0.3], [[0, 0, 0], 3, 0.1, 0.1]].map(([at, fl, h, w]) => ({ at, fl, h, w, out: G.chunkBox(at, fl, h, w) }));
  return { feel, sheds, boxes, counts: [G.chunksFor(true, false), G.chunksFor(false, true), G.chunksFor(false, false)] };
}

function clock() {
  FC._resetFrameClock();
  const ops = [];
  const out = [];
  const run = (op) => {
    ops.push(op);
    if (op[0] === 'b') FC.frameBegin(op[1], op[2]);
    else if (op[0] === 'e') FC.frameEnd(op[1]);
    else if (op[0] === 'a') FC.frameAbort();
    else if (op[0] === 'l') FC.lendFrame(op[1]);
    out.push({ cpu: FC.frameCpu(), interval: FC.frameInterval(), mark: FC.frameMark(), busy: FC.lastBusy(), begun: FC.framesBegun() });
  };
  let t = 0;
  for (let i = 0; i < 40; i++) {
    const period = i % 7 === 3 ? 33.3 : 16.7;
    t += period;
    run(['b', t, t + (i % 3)]);
    if (i % 5 === 2) run(['l', 4.5]);
    if (i % 11 === 6) run(['a']);
    else run(['e', t + 5 + (i % 4)]);
  }
  run(['e', t + 100]);
  const at = [t, t - 16.7, 33.4, 0].map((s) => ({ s, out: FC.frameSampleAt(s) }));
  return { ops, out, at };
}

function mount() {
  const bursts = [];
  const fx = M.createMountFx({ door: () => ({ burst: (key, feet, o) => (bursts.push({ key, feet: [...feet], ...o }), true) }) });
  const trace = [];
  const steps = [
    ['a', 'ember', [0, 0, 0], 0.5, 1, 0.2],
    ['a', 'ember', [0, 0, 1], 0.5, 1, 0.2],
    ['b', 'frost', [5, 0, 1], -1, 2, 0.25],
    ['a', 'ember', [0, 0, 2], 0.5, 2, 1.5],
    ['a', 'ember', [0, 0, 2], 0.5, 2, 0.05],
    ['b', null, [5, 0, 1], -1, 2, 0.25],
    ['c', 'glow', [1, 1, 1], NaN, 0, 0.95],
    ['c', 'glow', [1, NaN, 1], 0, 0, 0.95],
    ['a', 'ember', [0, 0, 2], 0.5, 0, 0.9],
  ];
  for (const [id, look, feet, yaw, pace, dt] of steps) {
    const n = bursts.length;
    const r = fx.step(id, look, feet, yaw, pace, dt, { mane: id !== 'b' });
    trace.push({ id, look, feet, yaw: Number.isFinite(yaw) ? yaw : null, pace, dt, r, burst: bursts.length > n ? bursts[n] : null, size: fx.size });
    if (id === 'b') {
      fx.sweep();
      trace[trace.length - 1].swept = fx.size;
    }
  }
  return { trace };
}

function seasons() {
  const names = ['I1.png', 'i2.PNG', 'TempF/I3.png', 'I 4 .png', 'I+5.png', 'I-6.png', 'I07.png', 'Ix.png', 'J1.png', 'I99999999999.png', '.I1', 'a\\I8.png', 'I 9.png', 'I'];
  const parse = names.map((n) => ({ n, r: S.parseRecordFromFilename(n, 'I') }));
  const forPrefix = S.filesForPrefix(names, 'i');
  const tex = (name, w = 32, h = 48) => ({ name, width: w, height: h });
  const sets = [
    ['I', 504, 4, [tex('I1.png'), tex('I2.png'), tex('I3.png', 64, 64)]],
    ['I', 504, 4, [tex('I1.png'), tex('I3.png')]],
    ['K', 505, 1, [tex('K1.png')]],
    ['K', 505, 3, []],
    ['D', 506, 3, [tex('D2.png', 10, 10), tex('D1.png'), tex('d2.png', 20, 20)]],
  ].map(([p, a, n, t]) => {
    const r = S.seasonalRecordSet(p, a, n, t);
    return { p, a, n, t, ok: r.ok, reason: r.reason ?? null, records: r.records?.map((x) => x.name) ?? null };
  });
  const sizes = [[32, 48], [1, 1], [255, 3]].map(([w, h]) => ({ w, h, out: S.seasonalBillboardSize(w, h) }));
  const managed = [-1, 0, 1, 2, 3].map((s) => ({ s, a: S.managedArchivesForSeason(s), p: [504, 505, 506, 507, 508, 509, 510, 511].map((a) => S.archivePrefix(s, a)) }));
  const paths = ['Seasons of the Iliac Bay/TempF/I1.png', 'mods\\tempf\\I2.PNG', 'x/HillsW/sub/F3.png', 'x/HillsW/readme.txt', 'Seasons of the Iliac Bay.dfmod', 'My SEASONS v2.DFMOD', 'dream.dfmod', 'I1.png', '', 'a//MountainsS//H1.png'];
  const keys = paths.map((p) => ({ p, k: SA.seasonsAssetKey(p) }));
  const stored = ['dfmod/seasons of the iliac bay.dfmod', 'dfmod/dream - mobs.dfmod', 'Seasons of the Iliac Bay/TempF/I1.png', 'Seasons of the Iliac Bay/TempF/i2.png', 'Seasons of the Iliac Bay/HillsS/E1.png', 'other/I1.png'];
  const kept = SA.setSeasonsSources(stored, null);
  SA.clearSeasonsSources();
  return { parse, forPrefix, sets, sizes, managed, keys, stored, kept };
}

// The helper's install over stub seams, synchronously awaited.
async function seasonHelper() {
  const log = [];
  let season = 0;
  const helper = new S.SeasonHelper({
    currentSeason: () => season,
    recordCount: (a) => (a === 508 ? 0 : a === 510 ? Promise.reject(new Error('x')) : 3),
    load: (p) => (p === 'D' ? [] : [1, 2].map((r) => ({ name: `${p}${r}.png`, width: 8 * r, height: 16 }))),
    refresh: () => log.push('refresh'),
    warn: (m) => log.push(m),
  });
  const steps = [];
  const look = () => [504, 505, 506, 507, 508, 509, 510].map((a) => [0, 1, 2].map((r) => helper.lookup(a, r)?.texture.name ?? null));
  const op = async (name, fn) => {
    const r = await fn();
    steps.push({ name, season, r: r ?? null, gen: helper.generation, look: look(), log: log.splice(0), manages: [504, 505, 506, 508].map((a) => helper.manages(a)) });
  };
  await op('apply', () => helper.apply(false));
  await op('again', () => helper.apply(false));
  season = 3;
  await op('month', () => helper.onNewMonth());
  await op('load', () => helper.onLoad());
  await op('tick', () => helper.tick());
  await op('tick2', () => helper.tick());
  season = 1;
  await op('travel', () => helper.onPostFastTravel());
  await op('terrains', () => helper.onUpdateTerrainsEnd());
  await op('terrains2', () => helper.onUpdateTerrainsEnd());
  season = 2;
  await op('summer', () => helper.apply(false));
  return steps;
}

function pack() {
  const files = U.UI_PACKS.grimoire.files;
  const ix = U.packIndex(U.UI_PACKS.grimoire);
  const dump = (m) => Object.fromEntries([...m].sort());
  return { files, img: dump(ix.img), cifRci: dump(ix.cifRci), colours: dump(ix.colours), fonts: dump(ix.fonts) };
}

export default async function () {
  return {
    lightning: lightning(),
    haze: haze(),
    gather: gather(),
    clock: clock(),
    mount: mount(),
    renderScale: ['1', '0.85', '0.750', '.5', '0.5', '0.67', '', null, 'x', '1.0'].map((v) => ({ v, out: RS.renderScaleOf(v) })),
    seasons: { ...seasons(), helper: await seasonHelper() },
    crack: ['', 'node:12:4', 'é', 'vein-🜂', 'a'.repeat(50)].map((k) => ({ k, seed: V.crackSeedOf(k), set: (() => { const b = {}; V.setBatchCrack(b, 1.4, 3.25); return b.crack; })() })),
    pack: pack(),
  };
}
