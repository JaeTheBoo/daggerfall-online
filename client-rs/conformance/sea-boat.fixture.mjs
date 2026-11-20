// The player's own boat at her helm as the JS runs it (crates/dfo-sea `boat`): Come Sail Away's runtime on the real
// hulls (test/csaScene.mjs, the vendored models), every frame's keys and seams drawn from a seeded stream, and what
// the runtime made of them. The Rust tests replay the same frames and must land on the same numbers, bit for bit.
//
// A load hook adds two probes and stills the Animators to a private copy of comeSailAway.js, so src/ is not changed: the nodes each read and
// the directions each collision sweep found, which the Rust step asks of its scene. A second hook stands in for the
// generated FIRST-VISIT pins a fresh worktree lacks.
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { register } from 'node:module';

const here = dirname(fileURLToPath(import.meta.url));
const out = join(here, 'fixtures', 'sea-boat');
const src = (p) => new URL(`../../src/${p}`, import.meta.url).href;

const HOOK = `export async function resolve(s, ctx, next) {
  if (s.endsWith('firstVisitPins.js')) return { url: 'data:text/javascript,export const FIRST_VISIT_PINS = {};', shortCircuit: true };
  return next(s, ctx);
}
export async function load(url, ctx, next) {
  const r = await next(url, ctx);
  if (!url.endsWith('systems/comeSailAway/comeSailAway.js')) return r;
  let s = String(r.source);
  const swap = (a, b) => { if (!s.includes(a)) throw new Error('probe anchor gone: ' + a); s = s.replace(a, b); };
  swap('readNodes(boat, val);', 'readNodes(boat, val); globalThis.__boatProbe?.(["n", [...boat.NodeTileMapIndices]]);');
  swap('sweep(vSub(val3, val2), false);', 'sweep(vSub(val3, val2), false); globalThis.__boatProbe?.(["c", state.collisionDirections.map((d) => [...d])]);');
  // the Animators are the drawing's, and read nothing the helm reads (a sail's Stowed is set, not animated): stilled, as
  // a rowing hull's rudder at a TurnAngle near nought (-9.3e-10) never came back from its step
  swap('lives.animate(state.AllBoats, dt());', 'void 0;');
  return { ...r, shortCircuit: true, source: s };
}`;
register('data:text/javascript,' + encodeURIComponent(HOOK));

const { scene } = await import(new URL('../../test/csaScene.mjs', import.meta.url).href);
const { BOAT_ACTIONS } = await import(src('systems/comeSailAway/comeSailAwayActions.js'));
const quat = await import(src('world/quat.js'));
const { quatEuler } = await import(src('world/unityAnimator.js'));
const csa = await import(src('systems/comeSailAway/comeSailAway.js'));
const { animatorOf } = await import(src('systems/comeSailAway/comeSailAwayBoat.js'));
const hulls = await import(src('systems/comeSailAway/comeSailAwayHulls.js'));
const laden = await import(src('systems/comeSailAway/ladenRest.js'));
const peace = await import(src('systems/comeSailAway/peaceWay.js'));
const helmWay = await import(src('systems/helmWay.js'));
const { isDayHour } = await import(src('systems/comeSailAway/comeSailAwayWaves.js'));

/** -0, NaN and the infinities as strings; every other number as itself. */
const enc = (x) => {
  if (typeof x !== 'number') return x;
  if (Number.isNaN(x)) return 'NaN';
  if (x === Infinity) return 'Inf';
  if (x === -Infinity) return '-Inf';
  if (Object.is(x, -0)) return '-0';
  return x;
};
const encAll = (v) =>
  Array.isArray(v)
    ? v.map(encAll)
    : v && typeof v === 'object'
      ? Object.fromEntries(Object.entries(v).map(([k, x]) => [k, encAll(x)]))
      : enc(v);

function rng(seed) {
  let a = seed >>> 0;
  const next = () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
  return {
    f: (lo, hi) => lo + (hi - lo) * next(),
    i: (lo, hi) => lo + Math.floor((hi - lo + 1) * next()),
    pick: (list) => list[Math.floor(next() * list.length)],
    p: (share) => next() < share,
  };
}
const R = rng(0xb0a7);

// ── the arithmetic, case by case ───────────────────────────────────────────────────────────────────────────────────
const vec = (r = 3) => [R.f(-r, r), R.f(-r, r), R.f(-r, r)];
const unitQ = () => { const q = [R.f(-1, 1), R.f(-1, 1), R.f(-1, 1), R.f(-1, 1)]; const l = Math.hypot(...q); return q.map((x) => x / l); };
const math = { acos: [], quat: [], vec: [], leaves: [] };
for (let i = 0; i < 100; i++) {
  const x = R.pick([R.f(-1, 1), R.f(-1.2, 1.2), R.f(0.99, 1), R.f(-1, -0.99), R.f(-0.5, 0.5), R.pick([1, -1, 0, -0, 0.5, -0.5, NaN])]);
  math.acos.push([x, Math.acos(x)]);
}
for (let i = 0; i < 40; i++) {
  const a = unitQ(), b = R.p(0.2) ? a.map((x) => x + R.f(-1e-4, 1e-4)) : unitQ(), v = vec(), t = R.f(-0.2, 1.2);
  const deg = R.f(-400, 400), axis = R.p(0.1) ? [0, 0, 0] : vec(), e = [R.f(-90, 90), R.f(-180, 180), R.f(-90, 90)], md = R.f(0, 90);
  math.quat.push({ a, b, v, t, deg, axis, e, md, mul: quat.quatMultiply(a, b), aa: quat.quatAngleAxis(deg, axis), rot: quat.quatRotate(a, v), slerp: quat.quatSlerp(a, b, t), euler: quatEuler(...e), ang: csa.quatAngleUnity(a, b), toward: csa.quatRotateTowards(a, b, md) });
}
for (let i = 0; i < 60; i++) {
  const a = R.p(0.05) ? [0, 0, 0] : vec(), b = R.p(0.1) ? a.map((x) => -x * R.f(0.5, 2)) : R.p(0.1) ? a.map((x) => x * 1.0000001) : vec(), n = R.p(0.05) ? [0, 0, 0] : vec();
  const rad = R.f(-0.5, 2), mag = R.f(-1, 3), d2 = [R.f(-2, 2), R.f(-2, 2)], t2 = [R.f(-2, 2), R.f(-2, 2)], s = R.f(-3, 3);
  math.vec.push({
    a, b, n, rad, mag, d2, t2, s,
    norm: csa.vNormalized(a), proj: csa.vProjectOnPlane(a, n), mt: csa.vMoveTowards(a, b, mag), mt2: csa.vMoveTowards(d2, t2, mag),
    mft: csa.mathfMoveTowards(a[0], b[0], mag), lerp: csa.mathfLerp(a[0], b[0], s), lerpU: csa.mathfLerpUnclamped(a[0], b[0], s),
    ang: csa.vAngle(a, b), sang: csa.vSignedAngle(a, b, n), rt: csa.vRotateTowards(a, b, rad, mag), eq: csa.vEquals(a, b),
  });
}
for (let i = 0; i < 60; i++) {
  const sw = R.f(-20, 20), cur = R.pick([R.f(-20, 20), 0, sw]), mod = R.pick([1, R.f(0, 1), 0]);
  const wanted = R.pick([0, R.f(0, 10)]), was = R.f(0, 10), dot = R.pick([R.f(-50, 100), wanted * was, wanted * was * 0.999]);
  const k = R.pick([undefined, null, NaN, 'x', R.f(0, 2), 1.15, Infinity, '1.1']);
  const hull = R.i(-1, 5), variant = R.i(-1, 8), msg = R.i(0, 499);
  const s = laden.swingStep(sw, cur, mod);
  math.leaves.push({
    sw, cur, mod, wanted, was, dot, k: k === undefined ? null : typeof k === 'string' ? Number(k) : k, hull, variant, msg,
    swing: [s.rest, s.toward], rests: laden.wayRests(wanted, was, dot), peace: peace.peaceShare(k),
    gain: helmWay.sailFreeGain({ hull, variant }), packed: hulls.packedHullWeight(hull), fromMsg: hulls.hullFromMessage(msg),
    variantOf: csa.variantFromMessage(msg), words: csa.cargoModWords(mod),
  });
}
const tables = { prices: hulls.HULL_PRICES, weights: hulls.HULL_WEIGHTS, packedMax: hulls.PACKED_WEIGHT_MAX };

// ── the helm, frame by frame ───────────────────────────────────────────────────────────────────────────────────────
const NO_WATER = csa.NO_WATER_LEVEL;
const sailKind = (b, s) => (b.SailsSquare.includes(s) ? 'square' : b.SailsLateen.includes(s) ? 'lateen' : b.SailsGaff.includes(s) ? 'gaff' : b.SailsStay.includes(s) ? 'stay' : 'other');
const boomKind = (n) => (n.name.includes('Square') ? 'square' : n.name.includes('Lateen') ? 'lateen' : n.name.includes('Gaff') ? 'gaff' : 'other');
function describe(b) {
  const under = (n, stop) => { const c = []; while (n && n !== b.MeshObject) { c.unshift(n); n = n.parent; } return c.filter((x) => x !== stop); };
  return {
    hull: b.hull, variant: b.variant, crewed: b.crewed,
    mods: [b.modifierMoveSpeedOar, b.modifierMoveAccelerationOar, b.modifierMoveSpeedSail, b.modifierMoveAccelerationSail, b.modifierTurnSpeedOar, b.modifierTurnAccelerationOar, b.modifierTurnSpeedSail, b.modifierTurnAccelerationSail, b.modifierAnimation, b.modifierRudder, b.modifierCargoThreshold],
    sails: b.Sails.map((s) => ({
      kind: sailKind(b, s), small: b.SailsSmall.includes(s), large: b.SailsLarge.includes(s), animator: animatorOf(s) != null,
      chain: under(s).map((n) => (b.Booms.includes(n) ? b.Booms.indexOf(n) : [...n.localRotation])),
    })),
    booms: b.Booms.map((m) => {
      let from = null;
      for (let i = 0; i < m.childCount; i++) {
        const c = m.getChild(i);
        if (!c.activeSelf) continue;
        if (animatorOf(c) != null) {
          from = b.Sails.indexOf(c);
          if (from < 0) throw new Error('a boom stowed by no sail of hers');
        }
        break;
      }
      return { kind: boomKind(m), above: under(m.parent).map((n) => [...n.localRotation]), from };
    }),
  };
}
// copies: the runtime mutates some of its arrays in place (collisionDirections), and the fixture is written at the end
const snapState = (rt) => {
  const s = rt.state;
  return structuredClone({
    sp: s.sailPosition, ot: s.oarThrottle, sw: s.sailWay, mvc: s.MoveVectorCurrent, mvt: s.MoveVectorTarget, wt: s.windVectorTarget, wc: s.windVectorCurrent,
    tt: s.TurnTarget, tc: s.TurnCurrent, vt: s.velocityTarget, vc: s.velocityCurrent, cv: s.CollisionVector, cd: s.collisionDirections,
    lp: s.lastBoatPosition, ld: s.lastBoatDirection, ic: s.inputCurrent, omt: s.oarModeTimer, cm: s.boatCargoMod, ct: s.cargoThreshold, lw: s.lastWeight,
    cur: s.currentVector, tsi: s.timeScaleIndex, ta: s.trimAngle, tas: s.trimAngleSquare, if: s.ironsFor, it: s.ironsTold, resp: rt.helmResponsive(),
    gale: s.gale ? [s.gale.wind, s.gale.turn] : null,
  });
};
const snapHull = (b) => structuredClone({
  pos: b.GameObject.position, rot: [...b.GameObject.localRotation], mesh: b.MeshObject.localRotation, nodes: [...b.NodeTileMapIndices],
  booms: b.Booms.map((m) => [...m.localRotation]), stowed: b.Sails.map((s) => animatorOf(s)?.GetBool('Stowed') ?? false), way: b.way,
});

const SAIL_KEYS = ['MoveForwards', 'MoveBackwards', BOAT_ACTIONS.sailUp, BOAT_ACTIONS.sailDown, BOAT_ACTIONS.toggleSail];
const HELD = ['MoveRight', 'MoveLeft', 'Run', BOAT_ACTIONS.trimRight, BOAT_ACTIONS.trimLeft, BOAT_ACTIONS.trimModifier];

function run(c) {
  const settings = {};
  if (c.waves) settings['Waves.Enable'] = true;
  if (R.p(0.3)) settings['SailingAssist.AutoTrimming'] = false;
  if (R.p(0.3)) settings['SailingAssist.AutoStowSquareSails'] = false;
  for (const k of ['OarMoveSpeed', 'SailMoveSpeed', 'OarMoveAcceleration', 'SailMoveAcceleration', 'OarTurnSpeed', 'SailTurnSpeed', 'OarTurnAcceleration', 'SailTurnAcceleration']) {
    if (R.p(0.15)) settings[`Handling.${k}`] = R.pick([0.5, 1.5, 2, 0.75]);
  }
  if (R.p(0.2)) settings['Cargo.CargoThreshold'] = R.pick([100, 250, 1000]);
  if (R.p(0.2)) settings['Cargo.PlayerWeight'] = false;
  if (R.p(0.2)) settings['Cargo.HorseItem'] = true;
  if (R.p(0.2)) settings['Cargo.CartItem'] = true;
  const s = scene({ settings, hour: R.i(0, 23) });
  // the land: blocks of tiles a few hulls' lengths about her (a tile is 6.4 m)
  const map = s.terrains[0].tileMap;
  for (let k = 0; k < c.land; k++) {
    const x0 = R.i(5, 30), z0 = R.i(20, 60), w = R.i(2, 12), h = R.i(2, 12);
    for (let z = z0; z < z0 + h; z++) for (let x = x0; x < x0 + w; x++) map[z * 128 + x] = 1 << 2;
  }
  const rocks = Array.from({ length: c.rocks }, () => [R.f(60, 140), 34, R.f(170, 300)]);
  const rockRoot = { name: 'Rock' };
  s.deps.sphereCastAll = (origin, radius, dir, reach) => rocks
    .filter((r) => Math.hypot(r[0] - origin[0], r[2] - origin[2]) <= reach + radius)
    .map((r) => ({ point: [...r], name: 'Rock', root: rockRoot, terrain: null, entity: null, start: Math.hypot(r[0] - origin[0], r[2] - origin[2]) < radius }));
  const load = { w: R.pick([0, 50, 400, 900]), fem: R.p(0.5), carried: R.f(0, 80), wagon: R.pick([0, 0, 300]), horse: R.p(0.3), cart: R.p(0.3) };
  const setLoad = (l) => {
    s.deps.cargoWeight = () => l.w;
    s.deps.entity.isFemale = () => l.fem;
    s.deps.entity.carriedWeight = () => l.carried;
    s.deps.entity.wagonWeight = () => l.wagon;
    s.deps.transport.hasHorse = () => l.horse;
    s.deps.transport.hasCart = () => l.cart;
  };
  setLoad(load);
  let fatigue = 0;
  s.deps.entity.decreaseFatigue = (n) => { fatigue += n; };
  const seam = { peace: null, ws: [1, 1], brake: 0, gale: null, drift: null, warp: null, refit: null, refused: null };
  s.deps.peaceWay = () => seam.peace ?? undefined;
  s.deps.wayScale = (sail) => seam.ws[sail ? 1 : 0];
  s.deps.brake = () => seam.brake;
  s.deps.gale = () => (seam.gale ? { wind: seam.gale[0], turn: seam.gale[1] } : null);
  s.deps.drift = () => seam.drift;
  s.deps.warp = () => (seam.warp ? { pos: seam.warp.pos, rotation: seam.warp.rot } : null);
  s.deps.refit = () => seam.refit;
  s.deps.sailRefused = () => seam.refused;
  s.deps.handling = () => (c.classic ? 'classic' : 'responsive');
  let dt = 0.25;
  s.deps.dt = () => dt;
  const probes = [];
  globalThis.__boatProbe = (p) => probes.push(p);

  const boat = s.place(c.hull, c.variant, [100, 34, 200], c.dir);
  const hull = describe(boat);
  s.helm(boat);
  const start = { state: snapState(s.rt), hull: snapHull(boat), probes: probes.splice(0) };
  const frames = [];
  for (let i = 0; i < c.frames; i++) {
    dt = R.pick([1 / 60, 1 / 30, 0.1, 0.25]);
    s.held.clear();
    for (const k of HELD) if (R.p(k === 'Run' ? 0.1 : 0.25)) s.held.add(k);
    const press = i < c.climb ? ['MoveForwards'] : R.p(0.04) ? [R.pick(SAIL_KEYS)] : [];
    s.deps.input.toggleAutorun = R.p(0.05);
    seam.peace = R.p(0.7) ? null : R.pick([1, 1.15, 1.3, NaN, 0.5]);
    seam.ws = R.p(0.7) ? [1, 1] : [R.f(-0.2, 1.2), R.f(-0.2, 1.2)];
    seam.brake = R.p(0.95) ? 0 : R.pick([5, 30, -1]);
    seam.gale = R.p(0.9) ? null : [R.f(0.5, 3), R.f(1, 3)];
    seam.drift = R.p(0.9) ? null : [R.f(-2, 2), 0, R.f(-2, 2)];
    seam.warp = R.p(0.99) ? null : { pos: [R.f(90, 110), R.f(190, 210)], rot: quat.quatAngleAxis(R.f(-180, 180), [0, 1, 0]).map((x) => x * R.f(0.9, 1.1)) };
    seam.refit = R.p(0.6) ? null : { speed: R.pick([1.2, 0.8, undefined, -1]), oars: R.pick([1.1, undefined]), turn: R.pick([1.3, undefined, 0]), cargo: R.pick([2, undefined]) };
    seam.refused = R.p(0.97) ? null : R.pick(['Your rig is shot away.', '']);
    const ev = [];
    if (R.p(0.04)) {
      const w = { weather: R.i(0, 6), hour: R.i(0, 23), y: R.pick([20, 300]), rf: R.f(1, 2), ri: R.i(-4, 3) };
      s.world.hour = w.hour;
      s.world.pixelY = w.y;
      s.rolls.float.push(w.rf);
      s.rolls.int.push(w.ri);
      s.rt.UpdateWind(w.weather);
      ev.push(['wind', w]);
    }
    if (R.p(0.03)) {
      const l = { ...load, w: R.pick([0, 200, 700, 1500]), carried: R.f(0, 200) };
      setLoad(l);
      const before = s.out.mid.length;
      s.rt.OnNewMagicRound();
      ev.push(['load', l, s.out.mid.slice(before).map((m) => m[0])]);
    }
    const t = s.world.time;
    const hud = s.out.hud.length;
    fatigue = 0;
    const neighbors = s.rt.state.currentNeighbors;
    s.frame({ press });
    frames.push({
      in: {
        dt, t, held: [...s.held], press, hz: (s.held.has('MoveRight') ? 1 : 0) - (s.held.has('MoveLeft') ? 1 : 0), ar: s.deps.input.toggleAutorun,
        peace: seam.peace, ws: seam.ws, brake: seam.brake, gale: seam.gale, drift: seam.drift, warp: seam.warp,
        refit: seam.refit ? [seam.refit.speed ?? NaN, seam.refit.oars ?? NaN, seam.refit.turn ?? NaN, seam.refit.cargo ?? NaN] : null,
        refused: seam.refused, night: !isDayHour(s.world.hour), block: s.deps.blockWaterLevel() !== NO_WATER,
        ...(neighbors ? { nb: structuredClone(neighbors), player: [...s.player.position] } : {}),
      },
      ev,
      probes: probes.splice(0),
      hud: s.out.hud.slice(hud),
      fatigue,
      // the whole state every sixth frame and the last; between, her pose and her way (a slip shows in what follows)
      ...(i % 6 === 5 || i === c.frames - 1
        ? { state: snapState(s.rt), hull: snapHull(boat), sailWay: s.rt.sailWayOf(boat), oarWay: s.rt.oarWayOf(boat) }
        : { pose: [...boat.GameObject.position, ...boat.GameObject.localRotation, ...s.rt.state.MoveVectorCurrent, s.rt.state.TurnCurrent] }),
    });
  }
  globalThis.__boatProbe = undefined;
  const set = {};
  for (const [k, v] of Object.entries({ 'Waves.Enable': false, ...settings })) set[k] = v;
  return { case: c, settings: set, load, hull, start, frames };
}

const cases = [];
const dirs = [[0, 0, 1], [1, 0, 0], [0, 0, -1], [-1, 0, 1], [0.3, 0, -1]];
let n = 0;
for (const hull of [0, 1, 2, 3, 4]) {
  for (const classic of [false, true]) {
    const reps = 2;
    for (let k = 0; k < reps; k++) {
      cases.push({ n: n++, hull, variant: hull === 1 ? R.i(0, 6) : 0, classic, dir: R.pick(dirs), waves: R.p(0.4), land: R.i(0, 4), rocks: R.i(0, 3), frames: 30, climb: R.i(0, 4) });
    }
  }
}
const runs = cases.map(run);

mkdirSync(out, { recursive: true });
const write = (file, body) => writeFileSync(join(out, file), JSON.stringify(encAll(body)));
write('math.json', { ...math, tables });
write('helm.json', runs);
console.log(`sea-boat: ${math.acos.length} acos, ${math.quat.length} quat, ${math.vec.length} vec, ${math.leaves.length} leaves; ${runs.length} helms, ${runs.reduce((a, r) => a + r.frames.length, 0)} frames`);
