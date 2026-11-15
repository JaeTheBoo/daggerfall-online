// The bench in first person (src/systems/horse/benchView.js, tools/sprite-forge/fpbench.py and fpreins.py --bench): a
// bench wagon's pair from the driver's seat, each hand's line forked to both horses, the fists over the lines.
//
//   - the forge's numbers: the kinds, the eye, the team, the lock, the lens, the canvases and the hands' move, each the
//     game's own; every file served, on its canvas
//   - the frames: both horses in every frame on the move, hard-edged, the coat maps on the coat, the stride's rise and
//     fall held, a turn swinging the pair, each hand's line reaching both horses
//   - the view: a turn from the front axle's steer, the picture slid by the look's turn from the wagon's heading, the
//     lines and the fists on its scale
//   - the draw: off the bench nothing; on it the kind's pair in my horses' look, in its shot, with its hands
//   - the pool and the gate: my bench team told; under the view my team's billboards, traces, lines and pole stand down
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { readPng } from '../../../tools/pngIO.mjs';
import { makeWorld } from '../../hccWorld.mjs';
import {
  BENCH_CANVAS, BENCH_HANDS, BENCH_KINDS, BENCH_LINES_CANVAS, FIST_POSES, RIDE_GAITS, RIDE_SIDES, benchCoatFile,
  benchFiles, benchFrameFile, benchFrameFiles, benchLineFile, benchLineFiles, rideShotKeys,
} from '../../../src/systems/horse/rideForge.js';
import {
  BENCH_FOCAL, BENCH_LOCK, benchPlace, benchRect, benchShown, benchTeam, benchTurnOf, createBenchView, noteBenchTeam,
} from '../../../src/systems/horse/benchView.js';
import { MEASURED, TEAM, buildBakedWagonParts, driverSeatFor, wagonGeometry } from '../../../src/world/wagonModels.js';
import { WAGON_KINDS, wagonHorsesOf } from '../../../src/systems/wagon/wagonKinds.js';
import { SEATED_EYE_HEIGHT, SEATED_HIP_HEIGHT } from '../../../src/player/seatPose.js';
import { createHorseCartPool } from '../../../src/scenes/horseCartPool.js';
import { TRANSPORT } from '../../../src/systems/horse/horseCartLaw.js';

const root = new URL('../../../', import.meta.url);
const rd = (p) => readFileSync(new URL(p, root), 'utf8');
const png = (file) => readPng(readFileSync(new URL(`public/${file}`, root)));
const close = (a, b, eps, msg) => assert.ok(Math.abs(a - b) < eps, `${msg}: ${a} vs ${b}`);
const flush = async () => { for (let i = 0; i < 8; i++) await new Promise((r) => setTimeout(r, 0)); };
const QUIET = { warn() {}, error() {}, info() {} };
const num = (src, re) => Number(src.match(re)[1]);

test('BENCH THE FORGE\'S NUMBERS ARE THE GAME\'S: the kinds driven from a bench with a pair, each bench and hitch and front axle, the seated eye over the bench, the team about the pole, the lock, the lens, the canvases and the hands\' move; every file served on its canvas (mutants: a kind\'s bench or hitch moved, the eye\'s rise, a canvas or the hands\' move apart)', () => {
  const bench = rd('tools/sprite-forge/fpbench.py'), reins = rd('tools/sprite-forge/fpreins.py'), ride = rd('tools/sprite-forge/fpride.py');
  const kinds = [...bench.matchAll(/'(\w+)': \{'bench': \(([\d.]+), ([\d.]+)\), 'hitch': ([\d.]+), 'axle': \(([\d.]+), ([\d.]+)\)\}/g)];
  assert.deepEqual(kinds.map((m) => m[1]), [...BENCH_KINDS], 'the forge\'s kinds');
  for (const [, kind, by, bz, hitch, ay, az] of kinds) {
    assert.ok(driverSeatFor(kind), `${kind}: driven from its bench`);
    assert.equal(wagonHorsesOf(kind), 2, `${kind}: a pair`);
    assert.deepEqual([+by, +bz], [MEASURED[kind].bench.y, MEASURED[kind].bench.z], `${kind}: its bench`);
    assert.equal(+hitch, WAGON_KINDS[kind].hitch, `${kind}: its hitch`);
    assert.deepEqual([+ay, +az], MEASURED[kind].frontAxle.slice(1), `${kind}: its kingpin`);
  }
  close(num(bench, /^EYE_OVER_BENCH = ([\d.]+)/m), SEATED_EYE_HEIGHT - SEATED_HIP_HEIGHT, 1e-9, 'the seated eye over the bench');
  const [side, yoke, tip] = bench.match(/^SIDE, YOKE_Y, POLE_TIP = ([\d.]+), ([\d.]+), ([\d.]+)/m).slice(1).map(Number);
  assert.deepEqual([side, yoke, tip], [TEAM.side, TEAM.yokeY, TEAM.poleTip], 'the pair about the pole');
  const tree = bench.match(/^TREE = \{'back': ([\d.]+), 'y': ([\d.]+), 'half': ([\d.]+)\}/m).slice(1).map(Number);
  assert.deepEqual(tree, [TEAM.tree.back, TEAM.tree.y, TEAM.tree.half], 'the trees');
  assert.equal(num(bench, /^LOCK = ([\d.]+)/m), BENCH_LOCK, 'the forged turn\'s lock');
  for (const kind of BENCH_KINDS) close(wagonGeometry(JSON.parse(rd(`src/assets/wagons/${kind}.json`))).bogie.steerLimit, BENCH_LOCK, 0.01, `${kind}: its front axle's lock`);
  assert.equal(num(ride, /^FOCAL = ([\d.]+)/m), BENCH_FOCAL, 'the forge\'s lens');
  assert.deepEqual(bench.match(/^CANVAS = \((\d+), (\d+)\)/m).slice(1).map(Number), [BENCH_CANVAS.width, BENCH_CANVAS.height]);
  assert.deepEqual(reins.match(/^BENCH_CANVAS = \((\d+), (\d+)\)/m).slice(1).map(Number), [BENCH_LINES_CANVAS.width, BENCH_LINES_CANVAS.height]);
  assert.deepEqual(reins.match(/^BENCH_HANDS = \((-?\d+), (-?\d+)\)/m).slice(1).map(Number), [BENCH_HANDS.x, BENCH_HANDS.y]);
  const keys = rideShotKeys();
  assert.equal(benchFiles().length, BENCH_KINDS.length * keys.length * 4, 'a frame, a coat map and two hands\' lines a shot');
  assert.equal(benchFrameFile('caravan', 'walk-1_tL'), 'art/ride/BENCH_caravan_walk-1_tL.png');
  assert.equal(benchCoatFile('openWagon', 'earR-0'), 'art/ride/BENCH_openWagon_earR-0_uv.png');
  assert.equal(benchLineFile('openWagon', 'gallop-3', 'L'), 'art/ride/BENCHREIN_openWagon_gallop-3_L.png');
  for (const file of benchFiles()) {
    assert.ok(existsSync(new URL(`public/${file}`, root)), file);
    const canvas = file.includes('BENCHREIN_') ? BENCH_LINES_CANVAS : BENCH_CANVAS;
    const p = png(file);
    assert.deepEqual([p.width, p.height], [canvas.width, canvas.height], file);
  }
  void buildBakedWagonParts;
});

/** The top row a picture's opaque texels reach in columns [x0, x1), and its opaque texels' middle column. */
const reach = (p, x0 = 0, x1 = p.width) => {
  let top = p.height, sum = 0, n = 0;
  for (let y = 0; y < p.height; y++) for (let x = x0; x < x1; x++) if (p.data[(y * p.width + x) * 4 + 3]) { top = Math.min(top, y); sum += x; n++; }
  return { top, mid: n ? sum / n : NaN, n };
};

test('BENCH THE FRAMES: hard-edged; both horses in every frame of the stand and the stride; each coat map drawn on its frame alone; the stride\'s rise and fall held to a few rows (it tossed the pair 25 a frame); a turn swings the pair its way; each hand\'s line reaches both horses (mutants: the bob unheld, the turn unswung, the coupling dropped)', () => {
  for (const kind of BENCH_KINDS) {
    const tops = { walk: [], gallop: [] };
    for (const key of rideShotKeys()) {
      const pic = png(benchFrameFile(kind, key)), map = png(benchCoatFile(kind, key));
      for (let i = 3; i < pic.data.length; i += 4) {
        assert.ok(pic.data[i] === 0 || pic.data[i] === 255, `${kind} ${key}: hard-edged`);
        if (map.data[i]) assert.equal(pic.data[i], 255, `${kind} ${key}: a coat texel where the pair is drawn`);
      }
      if (key.includes('_t')) continue;
      const near = reach(pic, 0, 200), off = reach(pic, 200);
      assert.ok(near.n > 2000 && off.n > 2000, `${kind} ${key}: both horses`);
      const gait = key.split('-')[0];
      if (gait in tops) tops[gait].push([near.top, off.top]);
      for (const side of RIDE_SIDES) {
        const line = png(benchLineFile(kind, key, side));
        assert.ok(reach(line, 0, 200).n > 0 && reach(line, 200).n > 0, `${kind} ${key} ${side}: its line to both horses`);
      }
    }
    for (const [gait, held] of [['walk', 3], ['gallop', 10]]) {
      assert.equal(tops[gait].length, RIDE_GAITS[gait]);
      for (const h of [0, 1]) {
        const rows = tops[gait].map((t) => t[h]);
        assert.ok(Math.max(...rows) - Math.min(...rows) <= held, `${kind} ${gait}: horse ${h}'s ears within ${held} rows (${rows})`);
      }
    }
    const mid = (key) => reach(png(benchFrameFile(kind, key))).mid;
    assert.ok(mid('walk-1_tL') < mid('walk-1') && mid('walk-1') < mid('walk-1_tR'), `${kind}: a turn swings the pair its way`);
  }
});

test('BENCH THE VIEW\'S LAW: a turn shown past half the lock, the steer rising to the right; the picture on the riding picture\'s law, slid aside as the look turns from the wagon\'s heading and gone past 70 degrees; the lines on their canvas at its foot, the fists moved in and down by BENCH_HANDS, the left the mirror (mutants: the slide\'s sign, the wrap, the fists unmoved)', () => {
  assert.deepEqual([0, 3, -3.4, 3.5, -6.85, 20].map(benchTurnOf), ['', '', '', 'R', 'L', 'R']);
  const canvas = { width: 1280, height: 800 }, art = { width: BENCH_CANVAS.width, height: BENCH_CANVAS.height };
  const at = benchRect(canvas, art, 0.4, 0.4, 0);
  assert.deepEqual(at, { x: 0, y: 800 - 576, w: 1280, h: 576 }, 'the screen\'s width, on its foot');
  const whole = benchRect(canvas, art, 0.4 + 2 * Math.PI, 0.4, 0);
  for (const k of ['x', 'y', 'w', 'h']) close(whole[k], at[k], 1e-6, `a whole turn is none (${k})`);
  close(benchRect(canvas, art, 0, 0, 30).y, at.y - 30, 1e-9, 'lifted over the large HUD');
  const right = benchRect(canvas, art, 0.3, 0, 0);
  close(right.x, -Math.tan(0.3) * BENCH_FOCAL * 4, 1e-9, 'looking right, the pair slides left as the world does');
  assert.equal(benchRect(canvas, art, -1.3, 0, 0), null, 'past 70 degrees, off the screen');
  const hands = { width: 390, height: 65, lines: BENCH_LINES_CANVAS };
  const R = benchPlace(at, art, hands, 'R'), L = benchPlace(at, art, hands, 'L');
  assert.deepEqual(R.rein, { x: 0, y: 800 - 96 * 4, w: 1280, h: 96 * 4 }, 'the lines on their canvas, on the foot');
  assert.deepEqual(L.rein, R.rein, 'the left\'s turned back over the same box');
  close(R.fist.x, 640 - 195 * 3.2 + BENCH_HANDS.x * 3.2, 1e-9, 'the right fist in toward the middle');
  close(L.fist.x, 640 - 195 * 3.2 - BENCH_HANDS.x * 3.2, 1e-9, 'the left the mirror');
  close(R.fist.y, 800 - 65 * 4 + BENCH_HANDS.y * 4, 1e-9, 'and down');
  assert.ok(BENCH_HANDS.x < 0 && BENCH_HANDS.y > 0);
});

/** A bench view on doors: each pair's frame named by its shot, each hand's line and fist by theirs. */
function benchDoors() {
  const quads = [], loads = [], handLoads = [], evicted = [];
  const renderer = { drawScreenQuad: (tex, rect, uv) => quads.push({ tex, rect, uv }), evictTexture: (rec) => evicted.push(rec) };
  const load = async (palette, r, look, opts) => {
    loads.push({ look, ...opts });
    const shots = Object.fromEntries(rideShotKeys().map((k) => [k, `${opts.bench}:${k}`]));
    const gaits = Object.fromEntries(Object.entries(RIDE_GAITS).map(([g, n]) => [g, Array.from({ length: n }, (_, k) => shots[`${g}-${k}`])]));
    return { forged: true, width: BENCH_CANVAS.width, height: BENCH_CANVAS.height, shots, gaits, records: [`rec:${opts.bench}`] };
  };
  const loadHands = async (palette, r, armour, opts) => {
    handLoads.push(opts);
    return {
      forged: true, width: 390, height: 65, lines: opts.lines, records: [],
      reins: Object.fromEntries(opts.reins.map(([name]) => [name, `line:${name}`])),
      fists: Object.fromEntries(RIDE_SIDES.flatMap((s) => FIST_POSES.map((p) => [`${p}_${s}`, `fist:${p}_${s}`]))),
    };
  };
  const view = createBenchView({ renderer, palette: {}, load, loadHands });
  return { view, quads, loads, handLoads, evicted };
}

test('BENCH THE DRAW: off the bench or the gate shut nothing is drawn and nothing loads; on it the kind\'s pair loads in my horses\' look, then its shot is drawn - still, the stride\'s frame, turned by the steer - with each hand\'s line and fist (the steering hand drawn in); another kind loads its own (mutants: the gate unread, the look unread, the turn from the yaw, the kind kept)', async () => {
  const { view, quads, loads, handLoads, evicted } = benchDoors();
  const canvas = { width: 1280, height: 800 };
  noteBenchTeam(null);
  assert.equal(view.draw(canvas, { on: true }), false);
  noteBenchTeam({ kind: 'caravan', yaw: 0, steer: 0 });
  assert.deepEqual(benchTeam(), { kind: 'caravan', yaw: 0, steer: 0 });
  assert.equal(view.draw(canvas, { on: false }), false, 'the gate shut: in third person, on the 3D lane');
  assert.equal(loads.length, 0, 'nothing asked');
  assert.equal(benchShown(), false);
  assert.equal(view.draw(canvas, { on: true, look: 5, standing: true }), false, 'loading: the world\'s team stands');
  assert.deepEqual(loads, [{ look: 5, bench: 'caravan' }]);
  await flush();
  assert.equal(view.draw(canvas, { dt: 0.016, on: true, look: 5, standing: true }), true);
  assert.equal(benchShown(), true, 'the world\'s team stands down');
  assert.equal(quads[0].tex, 'caravan:stand-0');
  assert.deepEqual(quads[0].rect, benchRect(canvas, BENCH_CANVAS, 0, 0));
  assert.deepEqual(handLoads[0].reins.map(([, f]) => f), benchLineFiles('caravan'), 'the caravan\'s lines');
  assert.equal(handLoads[0].lines, BENCH_LINES_CANVAS);
  await flush();
  noteBenchTeam({ kind: 'caravan', yaw: 0, steer: 5 });
  quads.length = 0;
  view.draw(canvas, { dt: 0.016, on: true, look: 5, frame: 2, walking: true });
  assert.deepEqual(quads.map((q) => q.tex), ['caravan:walk-2_tR', 'line:walk-2_tR_R', 'fist:steerIn_R', 'line:walk-2_tR_L', 'fist:steerOut_L']);
  assert.deepEqual(quads[2].rect, benchPlace(quads[0].rect, BENCH_CANVAS, { width: 390, height: 65, lines: BENCH_LINES_CANVAS }, 'R').fist);
  quads.length = 0;
  view.draw(canvas, { dt: 0.016, on: true, look: 5, yaw: 1.5 });
  assert.equal(quads.length, 0, 'looking away: nothing on the screen');
  assert.equal(benchShown(), true, 'and the world\'s team still stands down');
  noteBenchTeam({ kind: 'openWagon', yaw: 0, steer: 0 });
  assert.equal(view.draw(canvas, { on: true, look: 5 }), false, 'another kind: its own pair loads');
  assert.deepEqual(loads.at(-1), { look: 5, bench: 'openWagon' });
  await flush();
  assert.deepEqual(evicted, ['img_rec:caravan#clamp'], 'the caravan\'s pair let go, under the clamped key it was uploaded with');
  quads.length = 0;
  assert.equal(view.draw(canvas, { on: true, look: 5, standing: true }), true);
  assert.equal(quads[0].tex, 'openWagon:stand-0');
  noteBenchTeam(null);
  assert.equal(benchShown(), false, 'no team told: the view stands for none');
  view.draw(canvas, { on: false });
});

function fakeRenderer() {
  const r = { draws: [], meshes: [], batches: [] };
  r.createMesh = (model) => { const m = { model }; r.meshes.push(m); return m; };
  r.updateMeshVertices = () => {};
  r.destroyMesh = () => {};
  r.drawMesh = (gpu, m, remap, o) => r.draws.push({ gpu, o });
  r.uploadTexture = () => {};
  r.createBillboardBatch = () => { const b = { origin: [0, 0, 0] }; r.batches.push(b); return b; };
  r.destroyBillboardBatch = (b) => { r.batches = r.batches.filter((x) => x !== b); };
  return r;
}

test('BENCH THE POOL: driving a bench wagon the pool tells the bench my team - its kind, its heading, its front axle\'s steer - and none parked or on the Small Cart; while the bench\'s view shows, my team\'s billboards, its traces and lines and the pole stand down, and come back when it does not; the gate asks the bench, first person and the billboards (mutants: the team untold, the stand-down unread, the pole drawn under it)', async () => {
  const art = { horsePicture: () => ({ width: 1, height: 1, data: new Uint8Array(4) }) };   // our horse's pictures, built not fetched
  const bakeOf = (kind) => JSON.parse(rd(`src/assets/wagons/${kind}.json`));
  const worldOf = async (kind) => {
    const renderer = fakeRenderer();
    const pool = createHorseCartPool({ renderer, meshes: null, collider: () => null, now: () => 0, wagonKind: () => kind, bakedWagon: async (k) => bakeOf(k), log: QUIET, horses: () => 2, ...art });
    pool.partsOf(kind); await flush();
    pool.presentation.horseArt.ensureStationary(); await flush();
    const world = makeWorld({ presentation: { ...pool.presentation, horseArt: { ensureStationary: () => true, ensureWalk() {}, hasWalk: () => true } } });
    pool.attach(world.rt);
    world.step(2);
    world.rt.tryUseTransport(TRANSPORT.Cart);
    world.step(2);
    for (let i = 0; i < 40; i++) { world.w.pos[2] += 0.1; world.step(); }
    pool.frame(1 / 30, [0, 2, -5], 0);
    return { ...world, pool, renderer, parts: pool.partsOf(kind) };
  };
  const world = await worldOf('openWagon');
  const team = benchTeam();
  assert.equal(team.kind, 'openWagon');
  close(team.yaw, world.pool.driverSeat().yaw, 1e-12, 'its heading the seat\'s');
  assert.equal(team.steer, world.pool.shown().wagon.turn.steer);
  assert.equal(world.renderer.batches.length, 2, 'my pair\'s billboards');
  assert.equal(world.pool.harnessEnds('').length, 6, 'its traces and lines');
  const bogieDrawn = () => { world.renderer.draws.length = 0; world.pool.draw(world.renderer); return world.renderer.draws.some((d) => d.gpu === world.parts.gpu.bogie); };
  assert.ok(bogieDrawn(), 'the pole');
  const { view } = benchDoors();
  const canvas = { width: 1280, height: 800 };
  view.draw(canvas, { on: true }); await flush();
  assert.equal(view.draw(canvas, { on: true }), true);
  world.pool.frame(1 / 30, [0, 2, -5], 0);
  assert.equal(world.renderer.batches.length, 0, 'under the view: no billboard of mine');
  assert.deepEqual(world.pool.harnessEnds(''), [], 'nor traces and lines');
  assert.equal(world.pool.harness.has(''), false);
  assert.equal(bogieDrawn(), false, 'nor the pole');
  view.draw(canvas, { on: false });
  world.pool.frame(1 / 30, [0, 2, -5], 0);
  assert.equal(world.renderer.batches.length, 2, 'out of it: my pair again');
  assert.equal(world.pool.harnessEnds('').length, 6);
  assert.ok(bogieDrawn());
  world.w.mode = TRANSPORT.Foot; world.step(3); world.pool.frame(1 / 30, [0, 2, -5], 0);
  assert.equal(benchTeam(), null, 'parked: no bench team');
  await worldOf('cart');
  assert.equal(benchTeam(), null, 'the Small Cart: its driver rides');
  world.pool.setEnabled(false); world.pool.frame(1 / 30, [0, 2, -5], 0);
  assert.equal(benchTeam(), null, 'the switch off');
  const mv = await import('../../../src/player/mwView.js');
  mv.mwViewFrame({ fpEye: [0, 1.7, 0], feet: [0, 0, 0], yaw: 0, pitch: 0, dt: 0, riding: false, seated: true, stopped: true });
  assert.equal(mv.mwViewBenchFirstPerson(), true, 'on the bench, in the head, the billboards\' lane');
  mv.mwViewFrame({ fpEye: [0, 1.7, 0], feet: [0, 0, 0], yaw: 0, pitch: 0, dt: 0, riding: true });
  assert.equal(mv.mwViewBenchFirstPerson(), false, 'in the saddle');
  assert.match(rd('src/player/mountRig.js'), /if \(drawBench\(dt, r, ridePaused\)\) return r;[^\n]*\n[\s\S]*mwViewDrawSaddle\(/, 'the bench before the saddle\'s pictures');
});
