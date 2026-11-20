// The camera as pure math: the real JS classes and functions of src/player (cameraView, headBobber, cameraRecoiler,
// lookFilter, lockOn, travelCamera, seaZoom, walkMode, interactionMode) and the motor's render eye, driven over
// scripted and seeded random inputs. crates/dfo-motor/tests/camera.rs must land on the same bits.
//
// Each table row is `nIn` inputs and `nOut` outputs, all doubles: a bool is 1 or 0, and an absent value (null) is a 0
// presence column then a 0. `data` holds the inputs as base64 little-endian float64; `digests` one FNV-1a 64 per row
// over its outputs' little-endian bytes (a NaN as the canonical one), as base64 little-endian u64s. `first` repeats
// the first row as short numbers for a reader. Settings and module latches the JS reads itself are passed explicitly
// and recorded as inputs. MOTOR_FIXTURE_FULL=1 also writes the outputs to the git-ignored fixtures/camera-full/ (a
// soak's to <dir>/full.json), where the test names the first output that differs.
// CAMERA_SOAK=<dir> (with CAMERA_SOAK_N=<scale>) writes a longer random run there instead (not committed; the test
// reads it with CAMERA_FIXTURES=<dir>).
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { makeInView } from '../../src/player/cameraView.js';
import { HeadBobber } from '../../src/player/headBobber.js';
import { CameraRecoiler, recoilTimerStart, recoilRotationScalar } from '../../src/player/cameraRecoiler.js';
import * as LF from '../../src/player/lookFilter.js';
import { createLockOn } from '../../src/player/lockOn.js';
import * as TV from '../../src/player/travelCamera.js';
import { seaZoomReach, seaZoomStep } from '../../src/player/seaZoom.js';
import * as WM from '../../src/player/walkMode.js';
import * as IM from '../../src/player/interactionMode.js';
import { PlayerMotor } from '../../src/player/motor.js';
import { multiply, perspective, lookAt } from '../../src/world/mat4.js';
import { inputOf } from '../../src/net/gsWire.js';
import { colliderOfPlace } from '../../game-server/src/places.js';

const here = dirname(fileURLToPath(import.meta.url));
const SOAK = process.env.CAMERA_SOAK;
const N = SOAK ? Number(process.env.CAMERA_SOAK_N ?? 20) : 1;
const FULL = !!process.env.MOTOR_FIXTURE_FULL;

/** xorshift128 on 32-bit words. */
function rng(seed) {
  let a = 123456789 ^ seed, b = 362436069, c = 521288629, d = 88675123;
  return () => {
    const t = a ^ (a << 11);
    a = b; b = c; c = d;
    d = (d ^ (d >>> 19)) ^ (t ^ (t >>> 8));
    return (d >>> 0) / 4294967296;
  };
}
const r = rng(SOAK ? 777 : 41);
const pick = (a) => a[Math.floor(r() * a.length)];
const chance = (p) => r() < p;
const span = (lo, hi) => lo + (hi - lo) * r();
const opt = (v) => (v == null ? [0, 0] : [1, v]);
const bits = (...flags) => flags.reduce((s, v, i) => s | (v ? 1 << i : 0), 0);

const tables = [];
function table(name, nIn, nOut) {
  const rows = [];
  const t = { name, nIn, nOut, rows };
  tables.push(t);
  return (ins, outs) => {
    if (ins.length !== nIn || outs.length !== nOut) throw new Error(`${name}: ${ins.length}/${outs.length}`);
    rows.push([...ins, ...outs].map(Number));
  };
}
const f64s = (nums) => Buffer.from(new Float64Array(nums).buffer).toString('base64');
const word = new DataView(new ArrayBuffer(8));
/** FNV-1a 64 over doubles' little-endian bytes, a NaN as the canonical one; tests/camera.rs computes the same. */
function digest(nums) {
  let h = 0xcbf29ce484222325n;
  for (const x of nums) {
    word.setFloat64(0, Number.isNaN(x) ? NaN : x, true);
    for (let i = 0; i < 8; i++) h = ((h ^ BigInt(word.getUint8(i))) * 0x100000001b3n) & 0xffffffffffffffffn;
  }
  return h;
}
function u64s(list) {
  const out = Buffer.alloc(8 * list.length);
  list.forEach((v, i) => out.writeBigUInt64LE(v, 8 * i));
  return out.toString('base64');
}
const short = (x) => (Number.isFinite(x) ? Number(x.toPrecision(6)) : String(x));

// ---- Math.asin and Math.pow, which the Rust takes from the libm crate ----------------------------------------------
{
  const asin = table('asin', 1, 1);
  for (const x of [0, -0, 1, -1, 0.5, -0.5, 1e-9, 0.9999999, 1.0000001, NaN]) asin([x], [Math.asin(x)]);
  for (let i = 0; i < 200 * N; i++) {
    const x = chance(0.3) ? span(-1, 1) ** 3 : span(-1, 1);
    asin([x], [Math.asin(x)]);
  }
  const pow = table('pow', 2, 2);
  for (const [x, y] of [[1.18, 0], [1.18, -0], [1.5, 1], [1.5, -1], [1.5, 0.5], [1, NaN], [1, Infinity], [-1, -Infinity], [2, 1024], [0, -1], [-0, -3]]) pow([x, y], [Math.pow(x, y), x ** y]);
  for (let i = 0; i < 200 * N; i++) {
    const x = pick([1.18, 1.5, span(0, 4), span(0.9, 1.1)]);
    const y = pick([Math.round(span(-20, 20)), span(-20, 20), span(-3, 3) / 7, span(-300, 300)]);
    pow([x, y], [Math.pow(x, y), x ** y]);
  }
}

// ---- cameraView: mat4 multiply and the in-view gate ----------------------------------------------------------------
{
  const mul = table('multiply', 32, 16);
  const inView = table('in_view', 4, 1); // [the multiply row it reads, the point]
  for (let i = 0; i < 16 * N; i++) {
    const proj = perspective(span(0.6, 1.6), span(0.5, 2.5), span(0.01, 0.5), span(50, 5000));
    const eye = [span(-500, 500), span(-50, 200), span(-500, 500)];
    const yaw = span(-4, 4), pitch = span(-1.4, 1.4);
    const fwd = TV.forwardOf(yaw, pitch);
    const view = lookAt(eye, [eye[0] + fwd[0], eye[1] + fwd[1], eye[2] + fwd[2]], [0, 1, 0]);
    mul([...proj, ...view], [...multiply(proj, view)]);
    const gate = makeInView(proj, view, multiply);
    const right = TV.rightOf(yaw);
    for (let k = 0; k < 8; k++) {
      const d = span(-5, 60), a = span(-1.5, 1.5) * d, b = span(-1.2, 1.2) * d;
      const p = [0, 1, 2].map((j) => eye[j] + fwd[j] * d + right[j] * a + (j === 1 ? b : 0));
      inView([i, ...p], [gate(p)]);
    }
  }
}

// ---- headBobber ----------------------------------------------------------------------------------------------------
{
  const bob = table('bob', 6, 16);
  const STYLES = ['Crouching', 'Walking', 'Running', 'Horse', 'Swimming'];
  for (let c = 0; c < 3 * N; c++) {
    const hb = new HeadBobber();
    const cam = { yaw: span(-3, 3), pitch: span(-0.5, 0.5) };
    const s = { enabled: true, health: 1, paused: false, climbing: false, grounded: true, swimming: false, running: false, crouching: false, riding: false, levitating: false, moving: false, velocity: 0 };
    for (let i = 0; i < 60; i++) {
      for (const k of ['paused', 'climbing', 'swimming', 'running', 'crouching', 'riding', 'levitating']) if (chance(0.03)) s[k] = !s[k];
      if (chance(0.1)) s.moving = !s.moving;
      if (chance(0.06)) s.grounded = !s.grounded;
      if (chance(0.02)) s.enabled = !s.enabled;
      s.health = chance(0.05) ? span(0, 1) : 1;
      if (chance(0.15)) s.velocity = pick([0, 3, 6, span(0, 9)]);
      const dt = pick([1 / 60, 1 / 60, 1 / 144, 1 / 30, span(0.001, 0.05), 0, 0.25]);
      if (chance(0.2)) { cam.yaw += span(-0.05, 0.05); cam.pitch += span(-0.05, 0.05); }
      const ins = [dt, cam.yaw, cam.pitch, s.health, s.velocity,
        bits(s.enabled, s.paused, s.climbing, s.grounded, s.swimming, s.running, s.crouching, s.riding, s.levitating, s.moving)];
      const out = {};
      const off = hb.update(dt, cam, { ...s, out });
      bob(ins, [cam.yaw, cam.pitch, off[0], off[1], ...opt(out.bobTimer), hb.timer, hb.beginTransitionTimer, hb.endTransitionTimer,
        hb.isStopping, hb.readyToBounce, hb.bounceTimerDown, hb.bounceTimerUp, hb.nod[0], hb.nod[1], STYLES.indexOf(hb.style)]);
    }
  }
}

// ---- cameraRecoiler ------------------------------------------------------------------------------------------------
{
  const ts = table('recoil_timer_start', 1, 1);
  const sc = table('recoil_scalar', 4, 1);
  for (let i = 0; i < 40 * N; i++) {
    const p = pick([span(0, 1), span(0, 3), 0.02, 0.2, 0.4]);
    ts([p], [recoilTimerStart(p)]);
    const a = [pick([0, 1, 2, 3, 4, 5, -1]), pick([0, span(0, 100), span(0, 2)]), span(-5, 40), pick([5 * Math.PI, 7 * Math.PI, span(1, 30)])];
    sc(a, [recoilRotationScalar(...a)]);
  }
  const rec = table('recoil', 9, 10);
  for (let c = 0; c < 3 * N; c++) {
    const rc = new CameraRecoiler();
    const cam = { yaw: span(-3, 3), pitch: span(-0.5, 0.5) };
    let setting = pick([1, 2, 3, 4]);
    for (let i = 0; i < 60; i++) {
      if (chance(0.03)) setting = pick([0, 1, 2, 3, 4, 7]);
      const hit = chance(0.06);
      const hl = hit ? span(0, 60) : chance(0.05) ? span(0, 3) : 0;
      const hlp = hit ? pick([span(0, 0.6), 0.01, 0.02]) : chance(0.05) ? span(0, 0.05) : 0;
      const paused = chance(0.04), reset = chance(0.02), roll = r();
      const dt = pick([1 / 60, 1 / 144, 1 / 30, span(0.001, 0.05), 0]);
      if (chance(0.2)) cam.yaw += span(-0.05, 0.05);
      const ins = [dt, cam.yaw, cam.pitch, hl, hlp, paused, setting, roll, reset];
      if (reset) rc.reset();
      const ret = rc.update(dt, cam, { healthLost: hl, healthLostPercent: hlp, paused, setting, rolls: () => roll });
      rec(ins, [cam.yaw, cam.pitch, ret, rc.swaying, rc.swayAxis[0], rc.swayAxis[1], rc.timerStart, rc.timer, rc.applied[0], rc.applied[1]]);
    }
  }
}

// ---- lookFilter ----------------------------------------------------------------------------------------------------
{
  const frs = table('frame_rate_scaled_fraction', 2, 1);
  const fs = table('frame_smoothing', 2, 1);
  for (let i = 0; i < 40 * N; i++) {
    const f = pick([span(0, 1), 1, 1.2, 0, 0.1, span(-0.5, 2)]), s = pick([span(0, 1), 0.5, 0.9, 0.95, -0.1, 1]);
    const dt = pick([1 / 60, 1 / 144, 0, -0.01, span(0, 0.3), NaN]);
    frs([f, dt], [LF.frameRateScaledFraction(f, dt)]);
    fs([s, dt], [LF.frameSmoothing(s, dt)]);
  }
  const pf = table('pitch_floor', 2, 1);
  for (const d of [null, NaN, Infinity, -200, -90, 0, 18, 75, 90, 120, span(-100, 100), span(-100, 100)]) {
    LF.setPitchFloorProvider(() => d);
    pf(opt(d), [LF.pitchFloor()]);
  }
  LF.setPitchFloorProvider(null);
  const sw = table('swing_suppresses_look', 3, 1);
  for (const held of [false, true]) for (const bow of [false, true]) for (const mode of [0, 1, 2]) sw([held, bow, mode], [LF.swingSuppressesLook({ swingHeld: held, weaponIsBow: bow, swingMode: mode })]);

  const look = table('look', 13, 7);
  for (let c = 0; c < 3 * N; c++) {
    const f = new LF.LookFilter();
    const cam = { yaw: span(-3, 3), pitch: span(-1, 1) };
    LF.takeFrameLook();
    let smoothing = pick([0.5, 0, 0.9, 0.3]);
    let controller = false, floor = null;
    for (let i = 0; i < 60; i++) {
      if (chance(0.05)) smoothing = pick([0, 0.2, 0.5, 0.8, 0.9, 1.2, -0.3]);
      if (chance(0.05)) controller = !controller;
      if (chance(0.05)) floor = pick([null, 18, 40, -120, 100, NaN]);
      if (chance(0.05)) cam.pitch = span(-2, 2);
      const add = chance(0.5), turn = chance(0.1), settle = chance(0.05), center = chance(0.04);
      const ay = span(-0.1, 0.1), ap = span(-0.1, 0.1), ty = span(-0.5, 0.5), tp = span(-0.2, 0.2);
      const dt = pick([1 / 60, 1 / 144, 1 / 30, 0, span(0.001, 0.1)]);
      const ins = [cam.yaw, cam.pitch, ay, ap, ty, tp, dt, smoothing, bits(add, turn, settle, center, controller), ...opt(floor), 0, 0];
      if (add) f.add(ay, ap);
      if (turn) f.turn(ty, tp);
      if (settle) f.settle();
      if (center) f.centerPitch(cam);
      LF.setControllerLook(controller);
      LF.setPitchFloorProvider(floor == null ? null : () => floor);
      f.tick(dt, cam, { smoothing });
      const [fy, fp] = LF.takeFrameLook();
      look(ins.slice(0, 13), [cam.yaw, cam.pitch, f.residualYaw, f.residualPitch, f.turnYaw, fy, fp]);
    }
  }
  LF.setControllerLook(false);
  LF.setPitchFloorProvider(null);
}

// ---- lockOn --------------------------------------------------------------------------------------------------------
{
  const lock = table('lock_on', 24, 11);
  for (let c = 0; c < 3 * N; c++) {
    const lo = createLockOn();
    const filter = new LF.LookFilter();
    const cam = { yaw: span(-3, 3), pitch: span(-0.5, 0.5) };
    const eye = [span(-10, 10), span(0, 3), span(-10, 10)];
    const foes = [1, 2].map(() => ({ dead: false, ai: { feet: [eye[0] + span(-15, 15), span(-2, 4), eye[2] + span(-15, 15)], height: 1.8 } }));
    const smoothing = pick([0, 0.5, 0.9]);
    LF.takeFrameLook();
    for (let i = 0; i < 40; i++) {
      for (const f of foes) {
        if (chance(0.02)) f.dead = !f.dead;
        if (f.ai && chance(0.01)) f.ai = { ...f.ai, feet: null };
        else if (f.ai && !f.ai.feet && chance(0.3)) f.ai.feet = [eye[0] + span(-5, 5), 0, eye[2] + span(-5, 5)];
        if (chance(0.05) && f.ai) f.ai.height = pick([undefined, 1.8, 0.9, 3.2, null]);
        if (f.ai?.feet) { f.ai.feet[0] += span(-0.4, 0.4); f.ai.feet[2] += span(-0.4, 0.4); if (chance(0.03)) f.ai.feet[2] += 40; }
      }
      eye[0] += span(-0.1, 0.1); eye[2] += span(-0.1, 0.1);
      const op = pick([0, 0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6]);
      const dt = pick([1 / 60, 1 / 144, 1 / 30, 0.2, 0]);
      const foeIns = foes.flatMap((f) => [f.dead, ...opt(f.ai?.feet ? 1 : null).slice(0, 1), ...(f.ai?.feet ?? [0, 0, 0]), ...opt(f.ai?.height ?? null)]);
      const ins = [op, ...foeIns, ...eye, cam.yaw, cam.pitch, dt, smoothing, 0, 0];
      if (op === 1) lo.lock(foes[0]);
      else if (op === 2) lo.lock(foes[1]);
      else if (op === 3) lo.unlock();
      else if (op === 4) lo.toggle(foes[0]);
      else if (op === 5) lo.toggle(foes[1]);
      else if (op === 6) lo.lock(null);
      const chest = lo.tick(dt, cam, eye, filter);
      filter.tick(dt, cam, { smoothing });
      const [fy, fp] = LF.takeFrameLook();
      const id = lo.target === foes[0] ? 1 : lo.target === foes[1] ? 2 : 0;
      lock(ins.slice(0, 24), [...opt(chest ? 1 : null).slice(0, 1), ...(chest ?? [0, 0, 0]), id, cam.yaw, cam.pitch, filter.residualYaw, filter.residualPitch, fy, fp]);
    }
  }
}

// ---- travelCamera --------------------------------------------------------------------------------------------------
// The terrain under the view: none, rolling hills, a bowl steeper than the tilt (the view must steepen), and a wall
// of high ground with gaps of NaN and -Infinity. tests/camera.rs builds the same four.
const HEIGHTS = [
  null,
  (x, z) => 120 * Math.sin(x * 0.004) + 90 * Math.cos(z * 0.0031) + 40 * Math.sin((x + z) * 0.02),
  (x, z) => 1.4 * Math.hypot(x, z) - 10,
  (x, z) => (x < -50 ? NaN : x > 300 ? -Infinity : 2000 - 0.5 * z),
];
{
  const T = (name, nIn, nOut, n, gen, fn) => {
    const t = table(name, nIn, nOut);
    for (let i = 0; i < n * N; i++) {
      const a = gen();
      t(a, fn(...a));
    }
  };
  const ang = () => pick([span(-10, 10), span(-4, 4), Math.PI, -Math.PI, 0]);
  const tilt = () => pick([span(TV.TV_TILT_MIN, TV.TV_TILT_MAX), TV.TV_TILT_MIN, TV.TV_TILT_DEFAULT, span(0.2, 1.6)]);
  const focus = () => [span(-200, 200), span(-20, 80), span(-200, 200)];
  T('tv_own_grow', 1, 1, 20, () => [pick([span(0, 500), NaN, Infinity, -5, 16, 48])], (d) => [TV.tvOwnGrow(d)]);
  T('clear_steps', 1, 1, 20, () => [pick([span(0, 3000), NaN, 0, 200, 201])], (l) => [TV.clearSteps(l)]);
  T('angle_delta', 2, 1, 40, () => [ang(), ang()], (a, b) => [TV.angleDelta(a, b)]);
  T('ease_share', 2, 1, 30, () => [pick([span(0, 0.1), -0.1, 0]), pick([6, 10, span(0, 20)])], (d, k) => [TV.easeShare(d, k)]);
  T('smooth01', 1, 1, 20, () => [pick([span(-0.5, 1.5), NaN])], (t) => [TV.smooth01(t)]);
  T('ceiling_for', 2, 1, 20, () => opt(pick([null, NaN, span(0, 800), 150, 450, 0])), (p, v) => [TV.ceilingFor(p ? v : null)]);
  T('height_band', 1, 2, 20, () => [pick([span(0, 600), 40, 450, NaN])], (c) => TV.heightBand(c));
  T('forward_of', 2, 3, 20, () => [ang(), ang()], (y, p) => TV.forwardOf(y, p));
  T('right_of', 1, 3, 10, () => [ang()], (y) => TV.rightOf(y));
  T('eye_for', 6, 7, 20, () => [...focus(), ang(), tilt(), span(40, 450)], (x, y, z, yaw, t, h) => {
    const e = TV.eyeFor([x, y, z], yaw, t, h);
    return [...e.eye, ...e.fwd, e.back];
  });
  T('clear_view', 7, 3, 60, () => [...focus(), ang(), tilt(), span(40, 450), pick([0, 1, 2, 3])], (x, y, z, yaw, t, h, v) => {
    const v1 = TV.clearView([x, y, z], yaw, t, h, HEIGHTS[v]);
    return [v1.height, v1.tilt, TV.clearHeight([x, y, z], yaw, t, h, HEIGHTS[v])];
  });
  T('leaned_up', 3, 3, 20, () => [ang(), pick([tilt(), -0.3, 2]), pick([0.5, span(0, 1)])], (y, t, l) => TV.leanedUp(y, t, l));
  T('turn_heading', 3, 1, 30, () => [ang(), ang(), pick([1 / 60, 0.5, -1, 0])], (y, t, d) => [TV.turnHeading(y, t, d)]);
  T('keys_heading', 3, 2, 20, () => [ang(), pick([0, 1, -1, NaN, span(-1, 1)]), pick([0, 1, -1, span(-1, 1)])], (y, f, s) => opt(TV.keysHeading(y, f, s)));
  T('axes_toward', 4, 2, 20, () => [ang(), ang(), span(-1, 1), span(-1, 1)], (y, w, f, s) => {
    const a = TV.axesToward(y, w, f, s);
    return [a.forward, a.strafe];
  });
  T('zoom_target', 3, 1, 30, () => [span(100, 500), pick([1, -1, 3, -2, span(-3, 3)]), pick([450, 200, 90, span(0, 600)])], (t, n, c) => [TV.zoomTarget(t, n, c)]);
  T('orbit_by', 4, 2, 20, () => [ang(), tilt(), span(-300, 300), span(-300, 300)], (y, t, dx, dy) => {
    const c = TV.orbitBy({ ...TV.initialCamera([0, 0, 0], y), tilt: t }, dx, dy);
    return [c.yaw, c.tilt];
  });
  T('blend_view', 13, 6, 30, () => [...focus(), ...TV.forwardOf(ang(), span(-1.5, 1.5)), ...focus(), ...TV.forwardOf(ang(), span(-1.5, 1.5)), pick([span(-0.2, 1.2), 0, 1, 0.5])],
    (a, b, c, d, e, f, g, h, i, j, k, l, t) => {
      const v = TV.blendView({ eye: [a, b, c], fwd: [d, e, f] }, { eye: [g, h, i], fwd: [j, k, l] }, t);
      return [...v.eye, ...v.fwd];
    });
  T('angles_of', 3, 2, 20, () => pick([[span(-1, 1), span(-1.2, 1.2), span(-1, 1)], [0, 1.0000001, 0], [0, -1, 0]]), (x, y, z) => {
    const a = TV.anglesOf([x, y, z]);
    return [a.yaw, a.pitch];
  });

  // stepCamera over a journey: the feet walk, jump, and the player orbits and zooms. The camera handed in (after the
  // orbit and the zoom) is recorded too: the first frame of a run starts from it, and later frames check the chain.
  const step = table('step_camera', 20, 18);
  for (let c = 0; c < 4 * N; c++) {
    const v = c % 4;
    const feet = [span(-30, 30), span(0, 20), span(-30, 30)];
    let cam = TV.initialCamera(feet, span(-3, 3));
    if (chance(0.5)) delete cam.feet;
    let ceiling = pick([450, TV.ceilingFor(150), TV.ceilingFor(300)]);
    for (let i = 0; i < 40; i++) {
      feet[0] += span(-2, 2); feet[2] += span(-2, 2); feet[1] += span(-0.3, 0.3);
      if (chance(0.04)) feet[0] += 100;
      if (chance(0.05)) ceiling = pick([450, 90, 240, 40]);
      const dx = chance(0.2) ? span(-80, 80) : 0, dy = chance(0.2) ? span(-80, 80) : 0, notches = chance(0.15) ? pick([1, -1, 2, -3]) : 0;
      const dt = pick([1 / 60, 1 / 144, 1 / 30, 0.25, 0]);
      cam = TV.orbitBy(cam, dx, dy);
      if (notches) cam = { ...cam, heightTarget: TV.zoomTarget(cam.heightTarget, notches, ceiling) };
      const ins = [...feet, dt, ceiling, v, dx, dy, notches, cam.feet ? 1 : 0, ...cam.focus, cam.yaw, cam.tilt, cam.height,
        cam.heightTarget, ...(cam.feet ?? [0, 0, 0])];
      const s = TV.stepCamera(cam, { feet: [...feet], dt, ceiling, heightAt: HEIGHTS[v] });
      cam = s.camera;
      step(ins, [...cam.focus, cam.yaw, cam.tilt, cam.height, cam.heightTarget, ...s.eye, ...s.fwd, s.shownHeight, s.shownTilt, ...cam.feet]);
    }
  }
}

// ---- seaZoom -------------------------------------------------------------------------------------------------------
{
  const reach = table('sea_zoom_reach', 1, 1);
  for (const h of [0, -1, NaN, Infinity, 33, 70, span(0, 100)]) reach([h], [seaZoomReach(h)]);
  const st = table('sea_zoom_step', 4, 1);
  for (let i = 0; i < 40 * N; i++) {
    const a = [span(5, 300), pick([1, -1, 2, -2, 0, span(-3, 3)]), pick([11.4, 10]), pick([200, 420, 11.4])];
    st(a, [seaZoomStep(...a)]);
  }
}

// ---- walkMode and interactionMode ----------------------------------------------------------------------------------
{
  // walk mode's listener, driven through a stand-in addEventListener: [repeat, windowUp, action, on before] -> on
  const ACTS = [null, 'WalkMode', 'Run', 'Jump', ['Run', 'WalkMode']];
  const walk = table('walk_mode', 4, 1);
  let handler = null, windowUp = false;
  globalThis.addEventListener = (_t, h) => { handler = h; };
  globalThis.removeEventListener = () => { handler = null; };
  const unbind = WM.bindWalkMode((e) => e.acts, () => windowUp);
  for (let i = 0; i < 80 * N; i++) {
    const repeat = chance(0.1), a = Math.floor(r() * ACTS.length);
    windowUp = chance(0.1);
    if (chance(0.05)) WM.setWalkMode(chance(0.5));
    const before = WM.walkModeOn();
    handler({ repeat, acts: ACTS[a] });
    walk([repeat, windowUp, a, before], [WM.walkModeOn()]);
  }
  unbind();
  delete globalThis.addEventListener;
  delete globalThis.removeEventListener;
  WM.setWalkMode(false);
  // the mode: [op 0 set / 1 ask / 2 next, mode index] -> [set's answer, mode, its asks, next of it]
  const modes = table('interaction_mode', 2, 7);
  for (let i = 0; i < 60 * N; i++) {
    const op = Math.floor(r() * 3), m = IM.MODES[Math.floor(r() * 4)];
    const ok = op === 0 ? IM.setInteractionMode(m) : op === 1 ? IM.askInteractionMode(m) : true;
    modes([op, IM.MODES.indexOf(m)], [ok, IM.MODES.indexOf(IM.getInteractionMode()), ...IM.MODES.map(IM.interactionModeAsks),
      IM.MODES.indexOf(IM.nextInteractionMode())]);
  }
  IM.setInteractionMode('grab');
}

// ---- the motor's render eye, over synthetic motor states -----------------------------------------------------------
const ACTIONS = [null, 'crouch', 'stand', 'mount', 'dismount', 'sink', 'unsink'];
{
  const eyeT = table('eye', 33, 24);
  for (let c = 0; c < 3 * N; c++) {
    const m = new PlayerMotor({});
    const S = { riding: false, face: null };
    Object.defineProperty(m, 'riding', { get: () => S.riding, configurable: true });
    Object.defineProperty(m, 'climbFacing', { get: () => S.face, configurable: true });
    const p = [span(-50, 50), span(-5, 5), span(-50, 50)];
    for (let i = 0; i < 3; i++) m.pos[i] = m._prevPos[i] = p[i];
    let viewYaw = span(-3, 3);
    for (let i = 0; i < 30; i++) {
      for (let k = 0; k < 3; k++) m._prevPos[k] = m.pos[k];
      m.pos[0] += span(-0.2, 0.2); m.pos[2] += span(-0.2, 0.2);
      if (chance(0.15)) m.pos[1] += pick([0.25, -0.25, 0.5, 0.45, -0.6]);
      if (chance(0.04)) m.pos[0] += pick([3, 40]);
      if (chance(0.05)) m._spanStep = pick([undefined, 1 / 60, 0.5, 1 / 30]);
      m._alpha = pick([span(0, 1), 1, 0]);
      if (chance(0.1)) { m.heightAction = pick(ACTIONS); m.heightTimer = 0; m.heightTimerMax = pick([0.1, 0.25, 0.4]); m._camFrom = pick([1.7, 0.8, 2.51]); m._camTo = pick([0.5, 0.65, 1.7]); }
      m.heightTimer += span(0, 0.05);
      if (chance(0.05)) m.sunk = !m.sunk;
      if (chance(0.05)) S.riding = !S.riding;
      if (chance(0.05)) m.crouching = !m.crouching;
      if (chance(0.05)) m.jumping = !m.jumping;
      if (chance(0.05)) m.falling = !m.falling;
      if (chance(0.04)) m._pkMove = m._pkMove ? null : {};
      if (chance(0.02)) m._eyeSmoothing = !m._eyeSmoothing;
      if (chance(0.05)) m.standingHeightAdjustment = pick([0, -0.28]);
      if (chance(0.04)) { m._downFor = m._downLeft = span(0.3, 1.5); m._downDrop = span(0.3, 1); }
      m._downLeft = Math.max(0, m._downLeft - span(0, 0.05));
      if (chance(0.1)) m.bobOffset = [span(-0.05, 0.05), span(-0.17, 0.11), span(-0.05, 0.05)];
      if (chance(0.03)) m.drawFeet = m.drawFeet ? null : [span(-5, 5), span(0, 2), span(-5, 5)];
      if (chance(0.03)) m.drawYaw = m.drawYaw != null ? null : span(-3, 3);
      if (chance(0.08)) S.face = S.face != null ? null : span(-4, 4);
      if (chance(0.3)) viewYaw += span(-0.3, 0.3);
      const dt = pick([1 / 60, 1 / 144, 1 / 30, 0.25, 0]);
      const alt = pick([m._alpha, span(-0.2, 1.2), NaN, 0.5]);
      const ins = [m.pos[0], m.pos[1], m.pos[2], m._prevPos[0], m._prevPos[1], m._prevPos[2], m._alpha, ...opt(m._spanStep),
        ACTIONS.indexOf(m.heightAction), m.heightTimer, m.heightTimerMax, m._camFrom, m._camTo,
        bits(m.sunk, S.riding, m.crouching, m.jumping, m.falling, !!m._pkMove, m._eyeSmoothing),
        m.standingHeightAdjustment, m._downLeft, m._downFor, m._downDrop, ...m.bobOffset, ...opt(m.drawFeet ? 1 : null).slice(0, 1),
        ...(m.drawFeet ?? [0, 0, 0]), ...opt(m.drawYaw), ...opt(S.face), dt, viewYaw, alt];
      m._smoothEyeFeet(dt);
      m._stepBodyYaw(dt, viewYaw);
      const out = [...m.eye, ...m.eyeAt(), ...m.eyeAt(alt), ...m.feetAt(), ...m.bodyFeetAt(), m.bodyYawFor(viewYaw), m._eyeLevel(),
        m._downEye(), ...opt(m._eyeFeetY), ...opt(m._bodyYaw), ...opt(m._bodyYawOff)];
      eyeT(ins, out);
    }
  }
}

// ---- the render eye on a real motor update: a walk up and down a stair and a ramp, with jumps ----------------------
const quad = (t, a, b, c, d) => t.push(...a, ...b, ...c, ...a, ...c, ...d);
function solid(t, [x0, y0, z0], [x1, y1, z1]) {
  quad(t, [x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]);
  quad(t, [x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]);
  quad(t, [x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [x1, y0, z0]);
  quad(t, [x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]);
  quad(t, [x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]);
  quad(t, [x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]);
}
const stairs = [];
quad(stairs, [-10, 0, -10], [-10, 0, 12], [10, 0, 12], [10, 0, -10]);
for (let i = 0; i < 8; i++) solid(stairs, [-2, 0, 2 + 0.4 * i], [2, 0.25 * (i + 1), 2 + 0.4 * (i + 1)]);
solid(stairs, [-2, 0, 5.2], [2, 2, 9]);
const walkEye = table('motor_eye', 6, 10);
{
  const m = new PlayerMotor(colliderOfPlace({ buckets: [{ key: 'dungeon', tris: stairs }] }));
  for (let i = 0; i < 3; i++) m.pos[i] = m._prevPos[i] = [0, 0, -2][i];
  const segs = [[60, 1, 0, 0], [30, 0, 0, 0], [80, 1, 0, 1], [20, 0, 0, 16], [60, -1, 0, 0], [40, 1, 0.5, 128], [40, 1, 0, 128], [60, -1, 0, 1]];
  for (let k = 0; k < N; k++) {
    for (const [n, f, s, b] of segs) {
      for (let i = 0; i < n; i++) {
        const dt = pick([1 / 60, 1 / 144, 1 / 30, 1 / 240 + r() / 20]);
        const yaw = chance(0.9) ? 0 : span(-0.3, 0.3);
        m.update(dt, inputOf(f, s, b), yaw, 0);
        walkEye([dt, yaw, f, s, b, 0], [...m.eyeAt(), ...m.feetAt(), ...m.bodyFeetAt(), m._eyeFeetY]);
      }
    }
  }
}

// ---- the record ----------------------------------------------------------------------------------------------------
const out = SOAK ?? join(here, 'fixtures', 'camera');
mkdirSync(out, { recursive: true });
const json = {
  stairs: f64s(stairs),
  tables: tables.map((t) => ({
    name: t.name, nIn: t.nIn, nOut: t.nOut, rows: t.rows.length, first: t.rows[0]?.map(short) ?? [],
    data: f64s(t.rows.flatMap((r) => r.slice(0, t.nIn))),
    digests: u64s(t.rows.map((r) => digest(r.slice(t.nIn)))),
  })),
};
writeFileSync(join(out, 'camera.json'), JSON.stringify(json));
if (FULL) {
  const dir = SOAK ?? join(here, 'fixtures', 'camera-full');
  mkdirSync(dir, { recursive: true });
  const outs = Object.fromEntries(tables.map((t) => [t.name, f64s(t.rows.flatMap((r) => r.slice(t.nIn)))]));
  writeFileSync(join(dir, SOAK ? 'full.json' : 'camera.json'), JSON.stringify(outs));
}
console.log(`camera fixture: ${tables.length} tables, ${tables.reduce((n, t) => n + t.rows.length, 0)} rows`);
